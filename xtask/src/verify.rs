//! `cargo xtask verify`: the single quality gate (docs/05-testing.md, ADR-0010).
//!
//! - `--scope <lane>` is the lane's fast local loop (lanes.toml): lint, test and cover only the
//!   lane's crates, run the lane's own gates (golden replays, C ABI smoke test, its benchmark
//!   workloads) and `check-lane`, and skip what belongs to shared paths (`deny`). A scoped run
//!   never counts as green; CI runs the full verify on every pull request (once per code state).
//! - `--summary` prints one line per gate and the end of the first failure's output; the full
//!   output goes to `<target>/verify/verify.log`. Each gate then runs in a child process
//!   (`cargo xtask verify-step`), so that everything it prints lands in the log.
//! - `--only <step>[,<step>…]` runs only the named gates, in the verify's order, and exits 0 when
//!   they pass: a part of the verify. CI runs the full verify as parallel jobs of `--only` lists
//!   that together name every gate once (`.github/workflows/ci.yml`; a test below keeps them so).

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

use crate::lanes::Config;
use crate::util::{cargo, has_cargo_subcommand, rel, run_cmd, workspace_root};

/// How a gate ended when it did not fail.
#[derive(Debug, PartialEq, Eq)]
pub enum Status {
    /// The gate ran and passed.
    Passed,
    /// The gate cannot run on this platform (e.g. valgrind on Windows); the reason is printed.
    /// Only for platform limitations, never for missing tools that could be installed.
    NotApplicable(String),
}

/// The lane a scoped run is restricted to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneScope {
    pub lane: String,
    /// The lanes the scope covers: the lane, then its `verify_with` lanes (`lanes.toml`), whose
    /// crates, replays and workloads it runs too.
    pub lanes: Vec<String>,
    /// Workspace packages the covered lanes own.
    pub packages: Vec<String>,
    /// Whether the lane owns golden replays of its own under `fixtures/replays/` (a sub-path of
    /// the replay crate's owner, such as the adventure's `fixtures/replays/adventure/`).
    pub replays: bool,
}

/// How a gate behaves under `--scope <lane>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InScope {
    /// Runs as in a full verify (fast, repository-wide checks).
    Whole,
    /// Runs on the lane's packages; skipped when the lane has none.
    Packages,
    /// Runs when the lane owns this package (the gate exercises it).
    Owner(&'static str),
    /// Runs when the lane owns the replay crate `h3-cli` or golden replays of its own.
    Replays,
    /// Runs on the lane's benchmark workloads; skipped when it has none.
    Workloads,
    /// Skipped: the gate guards shared paths only.
    Shared,
    /// Runs only in a scoped verify (CI runs it before the verify).
    ScopedOnly,
}

/// One gate of the verify pipeline.
struct Step {
    name: &'static str,
    /// Slow steps are skipped by `--quick`.
    slow: bool,
    in_scope: InScope,
    action: fn(Option<&LaneScope>) -> Result<Status, String>,
}

const fn step(
    name: &'static str,
    slow: bool,
    in_scope: InScope,
    action: fn(Option<&LaneScope>) -> Result<Status, String>,
) -> Step {
    Step {
        name,
        slow,
        in_scope,
        action,
    }
}

fn passed(r: Result<(), String>) -> Result<Status, String> {
    r.map(|()| Status::Passed)
}

/// The gates, in order (docs/05-testing.md "Gates").
const STEPS: &[Step] = &[
    step("fmt", false, InScope::Whole, |_| passed(fmt())),
    step("clippy", false, InScope::Packages, |s| passed(clippy(s))),
    step("deny", false, InScope::Shared, |_| passed(deny())),
    step("check-arch", false, InScope::Whole, |_| {
        passed(crate::arch::run(&[]))
    }),
    step("check-rules", false, InScope::Whole, |_| {
        passed(crate::rules::run(&[]))
    }),
    step("check-stubs", false, InScope::Whole, |_| {
        passed(crate::stubs::run(&[]))
    }),
    step("check-docs", false, InScope::Whole, |_| {
        passed(crate::docs::run(&[]))
    }),
    step("check-exe-map", false, InScope::Whole, |_| {
        passed(crate::exemap::run(&[]))
    }),
    step("clients-lock", false, InScope::Whole, |_| {
        passed(clients_lock())
    }),
    step(
        "check-packaging",
        false,
        InScope::Owner("h3-server"),
        |_| crate::packaging::status(),
    ),
    step("check-lane", false, InScope::ScopedOnly, |s| {
        passed(crate::lanes::check(s.map(|s| s.lane.as_str()), None, false))
    }),
    step("test", false, InScope::Packages, |s| passed(test(s))),
    step("coverage", true, InScope::Packages, |s| {
        passed(crate::coverage::gate(s.map(|s| s.packages.as_slice())))
    }),
    step("determinism", true, InScope::Replays, |_| {
        passed(crate::determinism::run(&[]))
    }),
    step("ffi-smoke", false, InScope::Owner("h3-ffi"), |_| {
        crate::determinism::ffi_smoke_status()
    }),
    step("bench-check", true, InScope::Workloads, |s| {
        crate::bench::check(
            false,
            s.map_or(crate::bench::Selection::All, |s| {
                crate::bench::Selection::Lanes(&s.lanes)
            }),
        )
    }),
    step("doc-drift", false, InScope::Whole, |_| {
        crate::drift::status()
    }),
];

/// `-p <package>` for each package of the scope, or `--workspace`.
fn package_args(scope: Option<&LaneScope>) -> Vec<String> {
    match scope {
        None => vec!["--workspace".to_owned()],
        Some(s) => s
            .packages
            .iter()
            .flat_map(|p| ["-p".to_owned(), p.clone()])
            .collect(),
    }
}

fn fmt() -> Result<(), String> {
    let mut cmd = cargo();
    cmd.args(["fmt", "--all", "--", "--check"]);
    run_cmd(cmd)
}

/// The crate whose example `lab` builds only with its feature [`LAB_FEATURE`].
const LAB_CRATE: &str = "h3-pack-rmg";
/// The objective map generator's lab (ADR-0032 point 10): off by default, so no other gate builds
/// it, and turned on by a command line only, never by a manifest: cargo would unify it into play's
/// build.
const LAB_FEATURE: &str = "h3-pack-rmg/lab";

/// The arguments of the gate's `cargo clippy` runs: the scope's packages with their default
/// features, then the lab with its own, where the scope holds its crate.
fn clippy_runs(scope: Option<&LaneScope>) -> Vec<Vec<String>> {
    let run = |packages: Vec<String>, features: &[&str]| {
        let mut args = vec!["clippy".to_owned()];
        args.extend(packages);
        args.push("--all-targets".to_owned());
        args.extend(features.iter().map(|f| (*f).to_owned()));
        args.extend(["--", "-D", "warnings"].map(str::to_owned));
        args
    };
    let mut runs = vec![run(package_args(scope), &[])];
    if scope.is_none_or(|s| s.packages.iter().any(|p| p == LAB_CRATE)) {
        let packages = ["-p", "h3-rmg", "-p", LAB_CRATE].map(str::to_owned);
        runs.push(run(packages.to_vec(), &["--features", LAB_FEATURE]));
    }
    runs
}

fn clippy(scope: Option<&LaneScope>) -> Result<(), String> {
    for args in clippy_runs(scope) {
        let mut cmd = cargo();
        cmd.args(args);
        run_cmd(cmd)?;
    }
    Ok(())
}

fn deny() -> Result<(), String> {
    if !has_cargo_subcommand("deny") {
        return Err(
            "cargo-deny is not installed: `cargo install cargo-deny --locked` \
                    (or pass `--skip deny`, which makes this run not count as green)"
                .to_owned(),
        );
    }
    let mut cmd = cargo();
    cmd.args(["deny", "--all-features", "check"]);
    run_cmd(cmd)
}

/// The client workspace's own lockfile is current (`clients/README.md`): an engine crate the
/// client builds (a path dependency, `.github/workflows/clients.yml`) that changes its
/// dependencies changes `clients/Cargo.lock` too, in the same pull request (a common path,
/// `lanes.toml`). `cargo update --workspace --locked` resolves the workspace's own packages with
/// the registry's index only: no download, no build; it fails when the lockfile would change.
fn clients_lock() -> Result<(), String> {
    let manifest = workspace_root().join("clients").join("Cargo.toml");
    let mut cmd = cargo();
    cmd.args([
        "update",
        "--workspace",
        "--locked",
        "--quiet",
        "--manifest-path",
    ])
    .arg(&manifest);
    run_cmd(cmd).map_err(|e| {
        format!(
            "{e}\n`clients/Cargo.lock` is stale: an engine crate the client workspace builds \
             changed its dependencies. Update it in the same pull request (a common path): \
             `cargo update --workspace --manifest-path clients/Cargo.toml`"
        )
    })
}

fn test(scope: Option<&LaneScope>) -> Result<(), String> {
    let mut cmd = cargo();
    cmd.arg("test")
        .args(package_args(scope))
        .args(["--all-targets", "--quiet"]);
    run_cmd(cmd)?;
    // Doc tests are not part of --all-targets.
    let mut doc = cargo();
    doc.arg("test")
        .args(package_args(scope))
        .args(["--doc", "--quiet"]);
    run_cmd(doc)
}

/// The `test` gate when `coverage` runs in the same verify: its instrumented run is a run of every
/// test of its packages (`crate::coverage::covered_packages`: the logic crates and the adapters
/// marked `coverage_tests`; a failing test fails it), so `test` runs only what coverage leaves
/// out: every other package's tests (in a full verify `xtask`'s too), uninstrumented, and the doc
/// tests.
const TEST_REST: &str = "test-rest";

/// The profile of `test-rest`'s packages but the replay crate (`Cargo.toml`).
const FAST_TEST: &str = "fast-test";

fn test_rest(scope: Option<&LaneScope>) -> Result<(), String> {
    let covered = crate::coverage::covered_packages(scope.map(|s| s.packages.as_slice()))?;
    let tested: Vec<String> = match scope {
        Some(s) => s.packages.clone(),
        None => crate::arch::load_packages()?
            .into_iter()
            .map(|p| p.name)
            .collect(),
    };
    let rest: Vec<&String> = tested.iter().filter(|p| !covered.contains(p)).collect();
    // The replay crate in the dev profile: its debug run of the golden replays is determinism's
    // debug leg (ADR-0003 §5). The rest at opt-level 1 (`Cargo.toml`'s `fast-test`).
    let (replay, fast): (Vec<&String>, Vec<&String>) =
        rest.into_iter().partition(|p| *p == REPLAY_CRATE);
    for (packages, profile) in [(replay, "dev"), (fast, FAST_TEST)] {
        if packages.is_empty() {
            continue;
        }
        let mut cmd = cargo();
        cmd.args(["test", "--profile", profile]);
        for p in packages {
            cmd.args(["-p", p]);
        }
        cmd.args(["--all-targets", "--quiet"]);
        run_cmd(cmd)?;
    }
    let mut doc = cargo();
    doc.arg("test")
        .args(package_args(scope))
        .args(["--doc", "--quiet"]);
    run_cmd(doc)
}

/// The `determinism` gate when the verify has run the golden replays in a debug build already
/// (in `test`): only its release and `target-cpu=native` runs.
const DETERMINISM_OPTIMIZED: &str = "determinism-optimized";

#[derive(Debug, PartialEq, Eq, Default)]
struct Options {
    quick: bool,
    summary: bool,
    scope: Option<String>,
    skip: Vec<String>,
    /// `--only <step>[,<step>…]`: run only these gates (never together with `--skip`).
    only: Vec<String>,
    /// `--with-original-data [path]`: also re-harvest from the user's installation copy and
    /// require the committed packs to match (local only, never CI; E02 T5).
    original_data: Option<String>,
}

/// Default location of the installation copy (gitignored, ADR-0009).
const DEFAULT_ORIGINAL_DATA: &str = "original-data/install";

/// Name of the `--with-original-data` step.
const ORIGINAL_DATA: &str = "original-data";

/// Re-harvests from `install` and compares with the committed packs (read-only on `install`).
fn harvest_check(install: &str) -> Result<(), String> {
    let mut cmd = cargo();
    cmd.args([
        "run",
        "--quiet",
        "-p",
        "h3-harvest",
        "--",
        "--install",
        install,
        "--out",
        "packs",
        "--check",
    ]);
    run_cmd(cmd)
}

/// Name of the example a crate provides to check itself against the original data.
const ORIGINAL_DATA_EXAMPLE: &str = "original_data";

/// Crates (by directory name, sorted) that carry `examples/original_data.rs`: their checks against
/// the original data, such as `h3-map` reading every shipped map (E08 T3).
fn original_data_examples(root: &Path) -> Vec<String> {
    let mut crates: Vec<String> = fs::read_dir(root.join("crates"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            e.path()
                .join("examples")
                .join(format!("{ORIGINAL_DATA_EXAMPLE}.rs"))
                .is_file()
        })
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    crates.sort();
    crates
}

/// The crates of `crates` whose `original_data` example a run checks: all of them in a full
/// verify, under `--scope <lane>` only the scope's packages (the rmg lane's note, E14 T5b:
/// `h3-sim`'s example plays the computer player on every shipped map, about an hour in a debug
/// build, the ai lane's cost alone).
fn scoped_examples(crates: Vec<String>, scope: Option<&LaneScope>) -> Vec<String> {
    crates
        .into_iter()
        .filter(|name| scope.is_none_or(|s| s.packages.iter().any(|p| p == name)))
        .collect()
}

/// Runs each crate's `original_data` example in scope ([`scoped_examples`]) with the installation
/// copy as its one argument (read-only on `install`); a crate's example fails the gate with a
/// non-zero exit.
fn crate_checks(root: &Path, install: &str, scope: Option<&LaneScope>) -> Result<(), String> {
    for name in scoped_examples(original_data_examples(root), scope) {
        let mut cmd = cargo();
        cmd.args([
            "run",
            "--quiet",
            "-p",
            &name,
            "--example",
            ORIGINAL_DATA_EXAMPLE,
            "--",
            install,
        ]);
        run_cmd(cmd)?;
    }
    Ok(())
}

/// The executable the code-reading tool reads (docs/exe/README.md).
const EXE: &str = "original-data/install/Heroes3.exe";

/// `scripts/exe.py check`: the address map's function starts, sizes and H3API tags against the
/// staged executable, which `check-exe-map` (no executable in CI) cannot check. The tool's exit
/// code 1 means the map disagrees and fails the gate; without the executable, or where the tool
/// cannot run (no Python 3.11 with capstone and pefile: exit code 3), the check is skipped with
/// a note, since `--with-original-data` is also the user's local Windows run.
fn exe_check(root: &Path) -> Result<(), String> {
    if !root.join(EXE).is_file() {
        println!("exe check: skipped ({EXE} is not staged)");
        return Ok(());
    }
    let interpreters: &[&str] = if cfg!(windows) {
        &["python", "python3"]
    } else {
        &["python3", "python"]
    };
    for python in interpreters {
        let status = Command::new(python)
            .current_dir(root)
            .args(["-I", "scripts/exe.py", "check"])
            .status();
        match status {
            Err(_) => continue,
            Ok(s) if s.success() => return Ok(()),
            Ok(s) if s.code() == Some(1) => {
                return Err(format!(
                    "scripts/exe.py check: the map disagrees with {EXE}"
                ));
            }
            Ok(s) => {
                println!("exe check: skipped ({python} scripts/exe.py check ended with {s})");
                return Ok(());
            }
        }
    }
    println!("exe check: skipped (no python3 or python on PATH)");
    Ok(())
}

/// The error for a step name that is not one: it lists the steps.
fn unknown_step(step: &str) -> String {
    let mut names: Vec<_> = STEPS.iter().map(|s| s.name).collect();
    names.push(ORIGINAL_DATA);
    format!("unknown step `{step}`; steps: {}", names.join(", "))
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--quick" => options.quick = true,
            "--summary" => options.summary = true,
            "--scope" => {
                options.scope = Some(iter.next().ok_or("--scope needs a lane")?.clone());
            }
            "--with-original-data" => {
                let path = match iter.as_slice().first() {
                    Some(next) if !next.starts_with("--") => {
                        iter.next();
                        next.clone()
                    }
                    _ => DEFAULT_ORIGINAL_DATA.to_owned(),
                };
                options.original_data = Some(path);
            }
            "--skip" => {
                let step = iter.next().ok_or("--skip needs a step name")?;
                if !STEPS.iter().any(|s| s.name == step) {
                    return Err(unknown_step(step));
                }
                options.skip.push(step.clone());
            }
            "--only" => {
                let list = iter.next().ok_or("--only needs a list of step names")?;
                for step in list.split(',') {
                    if step != ORIGINAL_DATA && !STEPS.iter().any(|s| s.name == step) {
                        return Err(unknown_step(step));
                    }
                    options.only.push(step.to_owned());
                }
            }
            other => return Err(format!("unknown verify option `{other}`")),
        }
    }
    if !options.only.is_empty() && !options.skip.is_empty() {
        return Err("`--only` and `--skip` exclude each other".to_owned());
    }
    if options.original_data.is_none() && options.only.iter().any(|s| s == ORIGINAL_DATA) {
        return Err(format!(
            "`--only {ORIGINAL_DATA}` needs `--with-original-data [path]`"
        ));
    }
    Ok(options)
}

/// Whether a step of the table runs in a verify (`scoped`: under `--scope`): every step but the
/// scoped-only `check-lane` in a full verify.
fn in_verify(step: &Step, scoped: bool) -> bool {
    scoped || step.in_scope != InScope::ScopedOnly
}

/// The steps a verify with `options` lists, in the table's order: those `--only` names, if given,
/// and `original-data` last with `--with-original-data`.
fn step_names(options: &Options, scoped: bool) -> Vec<&'static str> {
    let named = |name: &str| options.only.is_empty() || options.only.iter().any(|s| s == name);
    let mut names: Vec<&str> = STEPS
        .iter()
        .filter(|s| in_verify(s, scoped) && named(s.name))
        .map(|s| s.name)
        .collect();
    if options.original_data.is_some() && named(ORIGINAL_DATA) {
        names.push(ORIGINAL_DATA);
    }
    names
}

/// Error text used to signal "passed with skipped steps" (exit code 2, see main.rs).
pub const NOT_GREEN: &str = "verify incomplete: steps were skipped or the run was scoped";

/// Exit code of `verify-step` for a gate that is not applicable on this platform.
pub const EXIT_NOT_APPLICABLE: u8 = 3;
/// Prefix of the reason line `verify-step` prints for a gate that is not applicable.
const NOT_APPLICABLE_LINE: &str = "verify-step: N/A: ";

enum Outcome {
    Passed,
    NotApplicable(String),
    Failed(String),
    Skipped(String),
}

/// The lane scope for `lane`: its packages from `cargo metadata` and lanes.toml.
pub fn lane_scope(lane: &str) -> Result<LaneScope, String> {
    let root = workspace_root();
    let config = Config::load(&root)?;
    if config.lane(lane).is_none() {
        return Err(format!(
            "unknown lane `{lane}`; lanes: {}",
            config.lane_names().join(", ")
        ));
    }
    let packages: Vec<(String, String)> = crate::arch::load_packages()?
        .into_iter()
        .map(|p| (p.name, rel(&root, &p.dir)))
        .collect();
    let lanes = config.verified_lanes(lane);
    let owned = lanes
        .iter()
        .flat_map(|l| config.lane_packages(l, &packages))
        .map(str::to_owned)
        .collect();
    let replays = lanes.iter().filter_map(|l| config.lane(l)).any(|l| {
        l.paths
            .iter()
            .any(|p| p.starts_with(REPLAY_FIXTURES) && has_files(&root.join(p)))
    });
    Ok(LaneScope {
        lane: lane.to_owned(),
        lanes,
        packages: owned,
        replays,
    })
}

/// The crate whose test re-runs the golden replays (`crate::determinism`).
const REPLAY_CRATE: &str = "h3-cli";
/// Where golden replays live; a lane may own a folder below it (lanes.toml).
const REPLAY_FIXTURES: &str = "fixtures/replays/";

/// Whether `dir` is a directory with at least one entry.
fn has_files(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some())
}

/// Why a gate does not run under `scope`, if it does not.
fn out_of_scope(step: &Step, scope: Option<&LaneScope>) -> Option<String> {
    let s = scope?;
    match step.in_scope {
        InScope::Whole | InScope::ScopedOnly => None,
        InScope::Packages if s.packages.is_empty() => {
            Some(format!("lane `{}` has no crates yet", s.lane))
        }
        InScope::Packages => None,
        InScope::Owner(package) if s.packages.iter().any(|p| p == package) => None,
        InScope::Owner(package) => Some(format!("`{package}` is not lane `{}`'s", s.lane)),
        InScope::Replays if s.replays || s.packages.iter().any(|p| p == REPLAY_CRATE) => None,
        InScope::Replays => Some(format!("lane `{}` has no golden replays yet", s.lane)),
        InScope::Workloads => {
            let has = crate::bench::load(&workspace_root())
                .is_ok_and(|entries| entries.iter().any(|e| s.lanes.contains(&e.lane)));
            (!has).then(|| format!("lane `{}` has no benchmark workload", s.lane))
        }
        InScope::Shared => Some("shared paths only; CI runs it".to_owned()),
    }
}

/// Runs one gate in this process.
fn run_step(
    name: &str,
    scope: Option<&LaneScope>,
    install: Option<&str>,
) -> Result<Status, String> {
    if name == TEST_REST {
        return passed(test_rest(scope));
    }
    if name == DETERMINISM_OPTIMIZED {
        return passed(crate::determinism::run_optimized());
    }
    if name == ORIGINAL_DATA {
        let install = install.unwrap_or(DEFAULT_ORIGINAL_DATA);
        return harvest_check(install)
            .and_then(|()| exe_check(&workspace_root()))
            .and_then(|()| crate_checks(&workspace_root(), install, scope))
            .map(|()| Status::Passed);
    }
    let step = STEPS
        .iter()
        .find(|s| s.name == name)
        .ok_or_else(|| format!("unknown step `{name}`"))?;
    (step.action)(scope)
}

/// `cargo xtask verify-step <step> [--scope <lane>] [--install <path>]`: one gate, for
/// `verify --summary`. Exit code 0 passed, 1 failed, [`EXIT_NOT_APPLICABLE`] not applicable.
pub fn run_one(args: &[String]) -> Result<Status, String> {
    let mut iter = args.iter();
    let name = iter.next().ok_or("verify-step needs a step name")?.clone();
    let mut scope = None;
    let mut install = None;
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--scope" => scope = Some(lane_scope(iter.next().ok_or("--scope needs a lane")?)?),
            "--install" => install = Some(iter.next().ok_or("--install needs a path")?.clone()),
            other => return Err(format!("unknown verify-step option `{other}`")),
        }
    }
    let status = run_step(&name, scope.as_ref(), install.as_deref())?;
    if let Status::NotApplicable(why) = &status {
        println!("{NOT_APPLICABLE_LINE}{why}");
    }
    Ok(status)
}

/// The log of a `--summary` run.
fn summary_log() -> Result<PathBuf, String> {
    let dir = crate::util::target_dir()?.join("verify");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(dir.join("verify.log"))
}

/// Runs one gate as a child process whose output is appended to `log`.
fn run_logged(
    log: &PathBuf,
    name: &str,
    scope: Option<&LaneScope>,
    install: Option<&str>,
) -> Result<Outcome, String> {
    let mut file = OpenOptions::new()
        .append(true)
        .open(log)
        .map_err(|e| format!("{}: {e}", log.display()))?;
    let start = file.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
    let header = format!("\n==> {name}\n");
    std::io::Write::write_all(&mut file, header.as_bytes()).map_err(|e| e.to_string())?;
    let exe = std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?;
    let mut cmd = Command::new(exe);
    cmd.current_dir(workspace_root())
        .args(["verify-step", name]);
    if let Some(s) = scope {
        cmd.args(["--scope", &s.lane]);
    }
    if let Some(path) = install {
        cmd.args(["--install", path]);
    }
    let out = file.try_clone().map_err(|e| e.to_string())?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    let status = cmd
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .status()
        .map_err(|e| format!("could not start verify-step {name}: {e}"))?;
    let mut section = String::new();
    let mut reader = File::open(log).map_err(|e| e.to_string())?;
    reader
        .seek(SeekFrom::Start(start))
        .map_err(|e| e.to_string())?;
    reader
        .read_to_string(&mut section)
        .map_err(|e| e.to_string())?;
    Ok(match status.code() {
        Some(0) => Outcome::Passed,
        Some(code) if code == i32::from(EXIT_NOT_APPLICABLE) => Outcome::NotApplicable(
            section
                .lines()
                .find_map(|l| l.strip_prefix(NOT_APPLICABLE_LINE))
                .unwrap_or("not applicable")
                .to_owned(),
        ),
        _ => Outcome::Failed(section),
    })
}

/// The last `n` lines of `text`.
fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// The one-line reason of a failed gate's output: its `error:` line, else its last line.
fn failure_line(section: &str) -> String {
    section
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix("error: "))
        .or_else(|| section.lines().rev().find(|l| !l.trim().is_empty()))
        .unwrap_or("failed")
        .to_owned()
}

/// Which variant of `test` and `determinism` a verify runs, so that each test runs once in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Plan {
    /// `test` runs only what coverage leaves out ([`TEST_REST`]).
    test_rest: bool,
    /// `determinism` runs only its release legs ([`DETERMINISM_OPTIMIZED`]).
    determinism_optimized: bool,
}

impl Plan {
    /// `test_runs`: the `test` gate is not skipped; `coverage_tests`: the `coverage` gate runs and
    /// runs the tests (it has logic crates to measure); `replay_crate`: the tested packages
    /// include the replay crate, whose debug test run is determinism's debug leg. That run is
    /// always `test`'s: coverage never runs the replay crate (an adapter, not `coverage_tests`).
    fn new(test_runs: bool, coverage_tests: bool, replay_crate: bool) -> Self {
        Plan {
            test_rest: coverage_tests,
            determinism_optimized: replay_crate && test_runs,
        }
    }

    /// The step `name` runs as.
    fn variant(self, name: &str) -> &str {
        match name {
            "test" if self.test_rest => TEST_REST,
            "determinism" if self.determinism_optimized => DETERMINISM_OPTIMIZED,
            _ => name,
        }
    }

    fn note(variant: &str) -> &'static str {
        if variant == TEST_REST {
            "the packages coverage does not run and the doc tests; coverage runs the rest"
        } else {
            "release and target-cpu=native; the debug run was test's"
        }
    }
}

pub fn run_steps(args: &[String]) -> Result<(), String> {
    let options = parse(args)?;
    let scope = options.scope.as_deref().map(lane_scope).transpose()?;
    let log = if options.summary {
        let path = summary_log()?;
        File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("verify --summary: full log in {}", path.display());
        Some(path)
    } else {
        None
    };
    if let Some(s) = &scope {
        println!(
            "verify scoped to lane `{}` (crates: {})",
            s.lane,
            if s.packages.is_empty() {
                "none yet".to_owned()
            } else {
                s.packages.join(", ")
            }
        );
    }
    let names = step_names(&options, scope.is_some());
    if names.is_empty() {
        return Err(format!(
            "`--only` selects no step of this run (`check-lane` runs only with `--scope`): {}",
            options.only.join(",")
        ));
    }
    // Why a step of the full verify does not run, `--only` apart: the plan of `test` and
    // `determinism` reads it, since the parts of a verify that `--only` splits into (CI's jobs)
    // together run each test once, as one verify does ("Each code state once").
    let planned_skip = |name: &str| {
        let step = STEPS.iter().find(|s| s.name == name);
        if options.skip.iter().any(|s| s == name) {
            Some("--skip".to_owned())
        } else if options.quick && step.is_some_and(|s| s.slow) {
            Some("--quick".to_owned())
        } else {
            step.and_then(|s| out_of_scope(s, scope.as_ref()))
                .map(|why| format!("--scope: {why}"))
        }
    };
    let skip_reason = |name: &str| {
        if names.contains(&name) {
            planned_skip(name)
        } else {
            Some("--only".to_owned())
        }
    };
    let plan = Plan::new(
        planned_skip("test").is_none(),
        planned_skip("coverage").is_none()
            && crate::coverage::runs_tests(scope.as_ref().map(|s| s.packages.as_slice()))?,
        scope
            .as_ref()
            .is_none_or(|s| s.packages.iter().any(|p| p == REPLAY_CRATE)),
    );
    let mut results = Vec::new();
    let mut first_failure: Option<(&str, String)> = None;
    for &name in &names {
        let skipped = skip_reason(name);
        let run_name = plan.variant(name);
        let start = Instant::now();
        let outcome = if let Some(why) = skipped {
            Outcome::Skipped(why)
        } else if let Some(log) = &log {
            if run_name != name {
                println!("  ...   {name}: {}", Plan::note(run_name));
            }
            run_logged(
                log,
                run_name,
                scope.as_ref(),
                options.original_data.as_deref(),
            )?
        } else {
            println!("\n==> {name}");
            if run_name != name {
                println!("{name}: {}", Plan::note(run_name));
            }
            let result = run_step(run_name, scope.as_ref(), options.original_data.as_deref());
            println!("<== {name} ({:.1}s)", start.elapsed().as_secs_f64());
            match result {
                Ok(Status::Passed) => Outcome::Passed,
                Ok(Status::NotApplicable(why)) => Outcome::NotApplicable(why),
                Err(e) => Outcome::Failed(e),
            }
        };
        if log.is_some() {
            let secs = start.elapsed().as_secs_f64();
            match &outcome {
                Outcome::Passed => println!("  PASS  {name} ({secs:.1}s)"),
                Outcome::NotApplicable(why) => println!("  N/A   {name}: {why}"),
                Outcome::Failed(section) => {
                    println!("  FAIL  {name} ({secs:.1}s): {}", failure_line(section));
                }
                Outcome::Skipped(why) => println!("  SKIP  {name} ({why})"),
            }
        }
        if let (Outcome::Failed(text), None) = (&outcome, &first_failure) {
            first_failure = Some((name, text.clone()));
        }
        results.push((name, outcome));
    }

    let failed = results
        .iter()
        .filter(|(_, o)| matches!(o, Outcome::Failed(_)))
        .count();
    let skipped = results
        .iter()
        .filter(|(_, o)| matches!(o, Outcome::Skipped(_)))
        .count();
    if let Some(log) = &log {
        if let Some((name, section)) = &first_failure {
            println!(
                "\nfirst failure: {name} (end of its output; all of it in {}):",
                log.display()
            );
            println!("{}", tail(section, 25));
        }
    } else {
        println!("\nverify summary:");
        for (name, outcome) in &results {
            match outcome {
                Outcome::Passed => println!("  PASS  {name}"),
                Outcome::NotApplicable(why) => println!("  N/A   {name}: {why}"),
                Outcome::Failed(e) => println!("  FAIL  {name}: {e}"),
                Outcome::Skipped(why) => println!("  SKIP  {name} ({why})"),
            }
        }
    }
    if failed > 0 {
        return Err(format!("{failed} verify step(s) failed"));
    }
    if skipped > 0 || scope.is_some() {
        if let Some(s) = &scope {
            println!(
                "\nverify passed for lane `{}` with {skipped} skipped step(s): a scoped run is NOT \
                 a green verify (CI runs the full one).",
                s.lane
            );
        } else {
            println!("\nverify passed with {skipped} skipped step(s): this is NOT a green verify.");
        }
        // Exit code 2: nothing failed, but the run does not count as green.
        return Err(NOT_GREEN.to_owned());
    }
    if !options.only.is_empty() {
        println!(
            "\nverify passed the {} step(s) `--only` names: a part of the verify, green only \
             together with the others (CI's jobs run them all).",
            results.len()
        );
        return Ok(());
    }
    println!("\nverify is green.");
    Ok(())
}

pub fn run(args: &[String]) -> Result<(), String> {
    run_steps(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::test_support::TempDir;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn each_test_runs_once_in_a_verify() {
        // A full verify: coverage runs its packages' tests, test the rest, the replay crate in the
        // dev profile, whose debug run of the replays is determinism's.
        let full = Plan::new(true, true, true);
        assert_eq!(full.variant("test"), TEST_REST);
        assert_eq!(full.variant("determinism"), DETERMINISM_OPTIMIZED);
        assert_eq!(full.variant("clippy"), "clippy");
        // Coverage skipped: test runs whole, and its debug run is determinism's.
        let no_coverage = Plan::new(true, false, true);
        assert_eq!(no_coverage.variant("test"), "test");
        assert_eq!(no_coverage.variant("determinism"), DETERMINISM_OPTIMIZED);
        // A lane whose tested packages leave out the replay crate keeps the debug leg.
        let without_replays = Plan::new(true, true, false);
        assert_eq!(without_replays.variant("determinism"), "determinism");
        // Test skipped: coverage leaves the replay crate out, so determinism runs whole.
        let coverage_alone = Plan::new(false, true, true);
        assert_eq!(coverage_alone.variant("determinism"), "determinism");
        // Neither test nor coverage runs: determinism runs whole.
        let untested = Plan::new(false, false, true);
        assert_eq!(untested.variant("test"), "test");
        assert_eq!(untested.variant("determinism"), "determinism");
    }

    #[test]
    fn finds_the_crates_with_an_original_data_example() {
        let dir = TempDir::new("original-data-examples");
        dir.write("crates/h3-b/examples/original_data.rs", "fn main() {}\n");
        dir.write("crates/h3-a/examples/original_data.rs", "fn main() {}\n");
        dir.write("crates/h3-c/examples/other.rs", "fn main() {}\n");
        dir.write("crates/h3-d/src/lib.rs", "");
        assert_eq!(original_data_examples(dir.path()), ["h3-a", "h3-b"]);
        let empty = TempDir::new("original-data-examples-none");
        assert!(original_data_examples(empty.path()).is_empty());
        assert_eq!(
            crate_checks(empty.path(), "original-data/install", None),
            Ok(())
        );
    }

    #[test]
    fn a_scoped_run_checks_only_its_own_crates_examples() {
        let crates = || vec!["h3-map".to_owned(), "h3-sim".to_owned()];
        assert_eq!(scoped_examples(crates(), None), ["h3-map", "h3-sim"]);
        let scope = |packages: &[&str]| LaneScope {
            lane: "rmg".to_owned(),
            lanes: vec!["rmg".to_owned()],
            packages: packages.iter().map(|p| (*p).to_owned()).collect(),
            replays: false,
        };
        let rmg = scope(&["h3-rmg", "h3-map"]);
        assert_eq!(scoped_examples(crates(), Some(&rmg)), ["h3-map"]);
        let docs = scope(&[]);
        assert!(scoped_examples(crates(), Some(&docs)).is_empty());
    }

    #[test]
    fn exe_check_is_skipped_without_the_executable() {
        let dir = TempDir::new("exe-check");
        dir.write("scripts/exe.py", "import sys\nsys.exit(1)\n");
        assert_eq!(exe_check(dir.path()), Ok(()));
    }

    #[test]
    fn parses_quick_skip_summary_and_scope() {
        let options = parse(&strings(&[
            "--quick",
            "--skip",
            "deny",
            "--summary",
            "--scope",
            "battle",
        ]))
        .unwrap();
        assert_eq!(
            options,
            Options {
                quick: true,
                summary: true,
                scope: Some("battle".to_owned()),
                skip: vec!["deny".to_owned()],
                only: Vec::new(),
                original_data: None,
            }
        );
    }

    #[test]
    fn parses_only() {
        let options = parse(&strings(&["--only", "test,fmt", "--only", "coverage"])).unwrap();
        assert_eq!(options.only, strings(&["test", "fmt", "coverage"]));
        // The verify's order, whatever the list's.
        assert_eq!(step_names(&options, false), ["fmt", "test", "coverage"]);
        assert_eq!(
            step_names(&Options::default(), false).len(),
            STEPS.len() - 1
        );
        // `check-lane` runs only in a scoped verify, `original-data` only with its option.
        let lane = parse(&strings(&["--only", "check-lane,fmt"])).unwrap();
        assert_eq!(step_names(&lane, false), ["fmt"]);
        assert_eq!(step_names(&lane, true), ["fmt", "check-lane"]);
        let data = parse(&strings(&[
            "--with-original-data",
            "--only",
            "original-data",
        ]))
        .unwrap();
        assert_eq!(step_names(&data, false), [ORIGINAL_DATA]);
        let data_less = parse(&strings(&["--with-original-data", "--only", "fmt"])).unwrap();
        assert_eq!(step_names(&data_less, false), ["fmt"]);
        assert!(run_steps(&strings(&["--only", "check-lane"])).is_err());
    }

    #[test]
    fn rejects_bad_only_lists() {
        let unknown = parse(&strings(&["--only", "fmt,nope"])).unwrap_err();
        assert!(unknown.contains("`nope`") && unknown.contains("bench-check"));
        assert!(parse(&strings(&["--only", "fmt,"])).is_err());
        assert!(parse(&strings(&["--only"])).is_err());
        assert!(parse(&strings(&["--only", "fmt", "--skip", "deny"])).is_err());
        assert!(parse(&strings(&["--skip", "deny", "--only", "fmt"])).is_err());
        assert!(parse(&strings(&["--only", "original-data"])).is_err());
    }

    /// CI runs the full verify as parallel jobs (`.github/workflows/ci.yml`): their
    /// `cargo xtask verify --only <list>` lines together name every step of a full verify exactly
    /// once. `check-lane` (scoped only; CI runs `cargo xtask check-lane` before) and
    /// `original-data` (local only) are not steps of it.
    #[test]
    fn ci_jobs_run_every_step_once() {
        let ci = fs::read_to_string(workspace_root().join(".github/workflows/ci.yml")).unwrap();
        const COMMAND: &str = "cargo xtask verify --only ";
        let listed: Vec<&str> = ci
            .lines()
            .filter(|l| !l.trim_start().starts_with('#'))
            .filter_map(|l| l.split_once(COMMAND))
            .flat_map(|(_, rest)| rest.split_whitespace().next().unwrap_or("").split(','))
            .collect();
        let full: Vec<&str> = STEPS
            .iter()
            .filter(|s| in_verify(s, false))
            .map(|s| s.name)
            .collect();
        for name in &full {
            let count = listed.iter().filter(|l| *l == name).count();
            assert_eq!(
                count, 1,
                "ci.yml's `--only` lists name `{name}` {count} times"
            );
        }
        for name in &listed {
            assert!(
                full.contains(name),
                "ci.yml's `--only` lists name `{name}`, no step of a full verify"
            );
        }
    }

    #[test]
    fn parses_with_original_data() {
        let default = parse(&strings(&["--with-original-data", "--quick"])).unwrap();
        assert_eq!(
            default.original_data.as_deref(),
            Some(DEFAULT_ORIGINAL_DATA)
        );
        assert!(default.quick);
        let path = parse(&strings(&["--with-original-data", "D:/H3"])).unwrap();
        assert_eq!(path.original_data.as_deref(), Some("D:/H3"));
    }

    #[test]
    fn rejects_unknown_step_and_option() {
        assert!(parse(&strings(&["--skip", "nope"])).is_err());
        assert!(parse(&strings(&["--skip"])).is_err());
        assert!(parse(&strings(&["--scope"])).is_err());
        assert!(parse(&strings(&["--frobnicate"])).is_err());
        assert!(run_one(&strings(&[])).is_err());
        assert!(run_one(&strings(&["nope"])).is_err());
        assert!(run_one(&strings(&["fmt", "--what"])).is_err());
    }

    #[test]
    fn scopes_steps() {
        let step = |name| STEPS.iter().find(|s| s.name == name).unwrap();
        let battle = LaneScope {
            lane: "battle".to_owned(),
            lanes: vec!["battle".to_owned()],
            packages: vec!["h3-cli".to_owned(), "h3-battle".to_owned()],
            replays: false,
        };
        let client = LaneScope {
            lane: "client".to_owned(),
            lanes: vec!["client".to_owned()],
            packages: Vec::new(),
            replays: false,
        };
        let adventure = |replays| LaneScope {
            lane: "adventure".to_owned(),
            lanes: vec!["adventure".to_owned()],
            packages: vec!["h3-adventure".to_owned()],
            replays,
        };
        assert_eq!(out_of_scope(step("fmt"), Some(&client)), None);
        assert_eq!(
            out_of_scope(step("clients-lock"), Some(&adventure(true))),
            None
        );
        assert_eq!(out_of_scope(step("test"), None), None);
        assert_eq!(out_of_scope(step("test"), Some(&battle)), None);
        assert!(out_of_scope(step("test"), Some(&client)).is_some());
        assert_eq!(out_of_scope(step("determinism"), Some(&battle)), None);
        assert!(out_of_scope(step("determinism"), Some(&adventure(false))).is_some());
        assert_eq!(
            out_of_scope(step("determinism"), Some(&adventure(true))),
            None
        );
        assert!(out_of_scope(step("ffi-smoke"), Some(&battle)).is_some());
        assert!(out_of_scope(step("deny"), Some(&battle)).is_some());
        assert_eq!(out_of_scope(step("check-lane"), Some(&client)), None);
        assert_eq!(out_of_scope(step("bench-check"), Some(&battle)), None);
        assert!(out_of_scope(step("bench-check"), Some(&client)).is_some());
        // A lane without workloads of its own measures its `verify_with` lanes'.
        let town = LaneScope {
            lane: "town".to_owned(),
            lanes: vec!["town".to_owned(), "battle".to_owned()],
            packages: Vec::new(),
            replays: false,
        };
        assert_eq!(out_of_scope(step("bench-check"), Some(&town)), None);
        assert_eq!(
            package_args(Some(&battle)),
            strings(&["-p", "h3-cli", "-p", "h3-battle"])
        );
        assert_eq!(package_args(None), strings(&["--workspace"]));
    }

    #[test]
    fn clippy_builds_the_lab_where_the_scope_holds_it() {
        let lab = strings(&[
            "clippy",
            "-p",
            "h3-rmg",
            "-p",
            "h3-pack-rmg",
            "--all-targets",
            "--features",
            "h3-pack-rmg/lab",
            "--",
            "-D",
            "warnings",
        ]);
        let workspace = strings(&[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ]);
        assert_eq!(clippy_runs(None), [workspace, lab.clone()]);
        let rmg = clippy_runs(Some(&lane_scope("rmg").unwrap()));
        assert_eq!(rmg.len(), 2);
        assert!(!rmg[0].iter().any(|a| a == "--features"));
        assert_eq!(rmg[1], lab);
        assert_eq!(clippy_runs(Some(&lane_scope("battle").unwrap())).len(), 1);
    }

    #[test]
    fn lane_scopes_come_from_lanes_toml() {
        let battle = lane_scope("battle").unwrap();
        assert!(battle.packages.iter().any(|p| p == "h3-battle"));
        assert!(
            !battle
                .packages
                .iter()
                .any(|p| p == "h3-kernel" || p == "xtask")
        );
        assert!(lane_scope("client").unwrap().packages.is_empty());
        assert!(lane_scope("map-client").unwrap().packages.is_empty());
        // The town lane's scope covers the adventure lane's crates and replays (`verify_with`).
        let town = lane_scope("town").unwrap();
        assert_eq!(town.lanes, vec!["town", "adventure"]);
        assert!(town.packages.iter().any(|p| p == "h3-adventure"));
        assert!(town.replays);
        let adventure = lane_scope("adventure").unwrap();
        assert!(adventure.packages.iter().any(|p| p == "h3-game"));
        assert!(!adventure.packages.iter().any(|p| p == "h3-sim"));
        assert!(!battle.replays);
        assert!(!has_files(
            &workspace_root().join("fixtures/no-such-folder")
        ));
        assert!(has_files(&workspace_root().join("fixtures/replays")));
        assert!(lane_scope("nope").is_err());
    }

    #[test]
    fn summarises_failures() {
        let section = "==> test\ncompiling\nerror: `cargo test` failed\n";
        assert_eq!(failure_line(section), "`cargo test` failed");
        assert_eq!(failure_line("a\nlast line\n\n"), "last line");
        assert_eq!(failure_line(""), "failed");
        assert_eq!(tail("1\n2\n3", 2), "2\n3");
        assert_eq!(tail("1", 5), "1");
    }
}
