use std::path::{Path, PathBuf};

use h3_game::DEFAULT_DIFFICULTY;
use h3_sim::adventure::replay::RecordOptions;

use super::*;
use crate::adventure::{DEFAULT_PROFILE, RunOptions, run_random};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|&w| w.to_owned()).collect()
}

/// A fresh scratch directory of this test process.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("h3-rmg-cli-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `kept.txt`'s fields of a corpus case (the oracle's map: `template=`, `bytes=`).
fn kept(case: &str, field: &str) -> String {
    let text = std::fs::read_to_string(root().join("clients/capture/rmg/kept.txt")).unwrap();
    let line = text
        .lines()
        .find(|l| l.split(' ').next() == Some(case))
        .unwrap();
    let start = line.find(&format!(" {field}=")).unwrap() + field.len() + 2;
    let value = line[start..].split(' ').next().unwrap();
    value.trim_matches('"').to_owned()
}

/// The corpus case `s1-2p`'s choices as `generate`'s options (E14 T7c2: its whole map the
/// oracle's), the packs and the output in `dir`.
fn s1_2p(dir: &Path) -> Vec<String> {
    let packs = root().join("packs");
    let out = dir.join("s1-2p.h3m");
    let mut args = strings(&["--out", "", "--packs-dir", ""]);
    args[1] = out.display().to_string();
    args[3] = packs.display().to_string();
    args.extend(strings(&[
        "--seed",
        "1000000000",
        "--size",
        "s",
        "--levels",
        "1",
        "--humans",
        "0",
        "--players",
        "2",
        "--teams",
        "0",
        "--computers",
        "0",
        "--computer-teams",
        "0",
        "--water",
        "normal",
        "--monsters",
        "normal",
        "--format",
        "sod",
    ]));
    args
}

fn generated(args: &[String]) -> Result<Generated, String> {
    let args = Args::parse(args)?;
    let (_, options) = generate_options(&args)?;
    generate(&options)
}

/// A corpus case's choices and seed give the oracle's map (its template and length, `kept.txt`;
/// `h3-pack-rmg`'s phase oracle tests compare the whole bytes on the same path), its provenance
/// names the settings as options that give the same map again, and `h3 adventure run` plays the
/// file written (decision 35: the game reads the bytes as any map file).
#[test]
fn a_corpus_case_is_written_as_the_oracles_map_and_played() {
    let dir = scratch("s1-2p");
    let args = s1_2p(&dir);
    let map = generated(&args).unwrap();
    assert_eq!(map.template, kept("s1-2p", "template"));
    assert_eq!(map.bytes.to_string(), kept("s1-2p", "bytes"));
    let lines: Vec<&str> = map.provenance.lines().collect();
    assert_eq!(lines.len(), 6);
    assert_eq!(lines[0], "template:   3SB0b");
    assert!(
        lines[1].starts_with("generator:  2 (rmg part 0x"),
        "{}",
        lines[1]
    );
    assert!(
        lines[1].contains(", hash version 8; core 0x"),
        "{}",
        lines[1]
    );
    assert_eq!(lines[2], "profile:    base:faithful");
    assert_eq!(
        lines[3],
        "settings:   --size s --levels 1 --humans 0 --towns \
         random,random,random,random,random,random,random,random --players 2 --teams 2 \
         --computers 0 --computer-teams 0 --water normal --monsters normal --format sod"
    );
    assert_eq!(lines[4], "seed:       1000000000");
    assert_eq!(lines[5], "bytes:      26057 (uncompressed)");
    // The settings line's options with the seed give the same map.
    let mut again: Vec<String> = s1_2p(&dir)[..4].to_vec();
    again.extend(
        lines[3]["settings:".len()..]
            .split_whitespace()
            .map(str::to_owned),
    );
    again.extend(strings(&["--seed", "1000000000"]));
    assert_eq!(generated(&again).unwrap(), map);
    // Written and played: the command writes the file, the adventure's runner reads, imports and
    // plays it for two days.
    main(&[&strings(&["generate"])[..], &args[..]].concat()).unwrap();
    assert_eq!(std::fs::read(dir.join("s1-2p.h3m")).unwrap(), map.file);
    let options = RunOptions {
        map: "s1-2p.h3m".to_owned(),
        profile: DEFAULT_PROFILE.to_owned(),
        difficulty: DEFAULT_DIFFICULTY,
        record: RecordOptions {
            seed: 1,
            agent_seed: 2,
            max_days: 2,
            max_steps: 0,
            checkpoint_every: 0,
            endless: false,
        },
    };
    let (replay, _) = run_random(&root().join("packs"), &dir, &options).unwrap();
    assert!(!replay.commands.is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The tab's Random choices are drawn from `--choices-seed` (the seed by default; RMG-SET-001):
/// the same options give the same map, the resolved settings in the provenance; water's Random is
/// drawn by the generation and named on a line of its own.
#[test]
fn random_choices_are_drawn_from_the_choices_seed() {
    let packs = root().join("packs").display().to_string();
    let args = |choices_seed: &str| {
        strings(&[
            "--out",
            "unused.h3m",
            "--packs-dir",
            &packs,
            "--size",
            "s",
            "--players",
            "random",
            "--computers",
            "random",
            "--monsters",
            "random",
            "--water",
            "random",
            "--seed",
            "7",
            "--choices-seed",
            choices_seed,
        ])
    };
    let first = generated(&args("7")).unwrap();
    assert_eq!(generated(&args("7")).unwrap(), first);
    // `--choices-seed` defaults to the seed.
    let mut defaulted = args("7");
    defaulted.truncate(defaulted.len() - 2);
    assert_eq!(generated(&defaulted).unwrap(), first);
    let settings = first.settings;
    assert!((1..=8).contains(&settings.players));
    assert_eq!(settings.water, Water::Random);
    assert!(
        first
            .provenance
            .lines()
            .any(|l| l.starts_with("water:      ") && l.ends_with(" (drawn)")),
        "{}",
        first.provenance
    );
    // Another stream may resolve other counts; each run is checked as the first.
    let other = generated(&args("8")).unwrap();
    assert!((1..=8).contains(&other.settings.players));
}

/// Every argument error and refusal is a message, nothing written.
#[test]
fn bad_arguments_are_refused_with_a_message() {
    let dir = scratch("bad");
    let base = s1_2p(&dir);
    let with = |extra: &[&str]| {
        let mut args = base.clone();
        args.extend(strings(extra));
        match generated(&args) {
            Ok(map) => panic!("{extra:?} generated {}", map.template),
            Err(e) => e,
        }
    };
    assert_eq!(main(&[]), Err(USAGE.to_owned()));
    assert_eq!(
        main(&strings(&["draw"])),
        Err(format!("unknown rmg command `draw`\n{USAGE}"))
    );
    assert_eq!(
        main(&strings(&["generate", "out.h3m"])),
        Err("unexpected argument `out.h3m`".to_owned())
    );
    assert_eq!(
        main(&strings(&["generate", "--out"])),
        Err("--out needs a value".to_owned())
    );
    assert_eq!(
        main(&strings(&["generate", "--size", "s"])),
        Err("--out is required".to_owned())
    );
    assert_eq!(with(&["--template", "x"]), "unknown option --template");
    for (option, value, text) in [
        ("--seed", "-1", "--seed: `-1` is not a number in range"),
        ("--size", "huge", "--size: `huge` is not s, m, l or xl"),
        ("--levels", "3", "--levels: `3` is not 1 or 2"),
        ("--humans", "8", "--humans: `8` is not a colour 0 to 7"),
        (
            "--towns",
            "9",
            "--towns: `9` is neither a town type 0 to 8 nor `random`",
        ),
        (
            "--towns",
            "0,0,0,0,0,0,0,0,0",
            "--towns: 9 entries for 8 colours",
        ),
        (
            "--players",
            "many",
            "--players: `many` is neither a count nor `random`",
        ),
        (
            "--water",
            "lots",
            "--water: `lots` is not none, normal, islands or random",
        ),
        (
            "--monsters",
            "mean",
            "--monsters: `mean` is not weak, normal, strong or random",
        ),
        ("--format", "hota", "--format: `hota` is not roe, ab or sod"),
        ("--packs", "../x", "invalid pack id `../x`"),
    ] {
        assert_eq!(with(&[option, value]), text);
    }
    assert!(with(&["--players", "0"]).starts_with("the choices: "));
    assert!(with(&["--packs", "nosuch"]).contains("core.toml"));
    assert!(with(&["--profile", "base:nosuch"]).contains("packs"));
    // The generation's refusal: `base` alone has no generator's tables.
    assert_eq!(
        with(&["--packs", "base"]),
        "the generation: the rmg part has no generator's tables"
    );
    // The output's directory missing: the write's error.
    let mut args = strings(&["generate"]);
    args.extend(base.clone());
    args[2] = dir.join("no/such/dir.h3m").display().to_string();
    assert!(main(&args).unwrap_err().contains("dir.h3m"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A colour list and town types as given; `--humans none` marks none.
#[test]
fn humans_and_towns_are_read_by_colour() {
    let args = Args::parse(&strings(&[
        "--humans",
        "1,3",
        "--towns",
        "random,8,0",
        "--levels",
        "2",
    ]))
    .unwrap();
    let c = choices(&args).unwrap();
    assert_eq!(
        c.humans,
        [false, true, false, true, false, false, false, false]
    );
    assert_eq!(c.towns[..3], [None, Some(8), Some(0)]);
    assert!(c.towns[3..].iter().all(Option::is_none));
    assert!(c.two_levels);
    let none = choices(&Args::parse(&strings(&["--humans", "none"])).unwrap()).unwrap();
    assert_eq!(none.humans, [false; 8]);
    assert_eq!(none.size, MapSize::Medium);
    assert_eq!(none.format, MapFormat::SoD);
}

/// `bench` (E14 T7e, the lane's bench workload): `generate`'s options but `--out`, and `--maps`;
/// the k-th map is `generate`'s with the seed and the choices seed plus k, nothing written.
#[test]
fn bench_generates_the_maps_of_the_following_seeds() {
    let dir = scratch("bench");
    let mut args = s1_2p(&dir);
    args.drain(..2);
    let options = options(&Args::parse(&args).unwrap()).unwrap();
    let report = bench::run(&options, 2).unwrap();
    let lines: Vec<&str> = report.lines().collect();
    assert_eq!(lines.len(), 3, "{report}");
    for (k, line) in (0..).zip(&lines[..2]) {
        let mut next = options.clone();
        next.seed += k;
        next.choices_seed += k;
        let map = generate(&next).unwrap();
        let head = format!("seed {}: {} (2 players), ", next.seed, map.template);
        assert!(line.starts_with(&head), "{line}");
    }
    assert!(lines[2].starts_with("maps: 2, generation "), "{report}");
    assert!(!dir.join("s1-2p.h3m").exists());
    let mut once = strings(&["bench", "--maps", "1"]);
    once.extend(args);
    assert_eq!(main(&once), Ok(()));
    for (extra, error) in [
        (&["--out", "x.h3m"][..], "unknown option --out"),
        (&["--maps", "x"][..], "--maps: `x` is not a number in range"),
        (&["--size", "x"][..], "--size: `x` is not s, m, l or xl"),
    ] {
        let mut bad = strings(&["bench"]);
        bad.extend(strings(extra));
        assert_eq!(main(&bad), Err(error.to_owned()));
    }
    let mut missing = options;
    missing.packs_dir = dir.join("none");
    assert!(bench::run(&missing, 1).unwrap_err().contains("core.toml"));
}
