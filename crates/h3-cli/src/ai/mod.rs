//! `h3 ai …`: the AI lane's commands (E05, ADR-0025). The binary hands them everything after
//! `ai`; they parse their own arguments.
//!
//! ```text
//! h3 ai bench [--scenario <file>] [--packs-dir packs] [--envs 64] [--threads 0] [--calls 1000]
//!             [--seed 1] [--max-steps 0] [--encounters default|<six weights, a,b,c,d,e,f>]
//!             [--preview false|true]
//! h3 ai census <maps folder or file>... [--out <file>]
//! h3 ai computer [--map fixtures/maps/e09-towns-36.h3m] [--games 4] [--days 28] [--seed 1]
//!                [--difficulty 1] [--checked false|true] [--worlds false|true]
//!                [--variant fair|faithful]
//! h3 ai trace --map <h3m> [--days 3] [--seed 1] [--difficulty 1] [--out <file>]
//! h3 ai sweep <maps folder or file>... [--days 28] [--profiles base:faithful,base:strict-fixed]
//!             [--difficulties 0,1,2,3,4] [--seed 1] [--threads <cores>] [--out target/sweep]
//!             [--checked false|true] [--hang-s 1800] [--battle-rounds 100]
//!             [--variant fair|faithful]
//! h3 ai sweep --summary [--out target/sweep]
//! h3 ai duel [<maps folder or file>...] [--maps 20] [--seed 0] [--days 112] [--threads <cores>]
//!            [--out target/duel] [--packs-dir packs] [--hang-s 1800] [--battle-rounds 100]
//! h3 ai duel --summary true [--out target/duel]
//! h3 ai eval [--set report-v1|neutral-v1|v0]
//!            [--policies random,aggressor,greedy,system,system-all-seeing]
//!            [--max-steps 2000] [--episodes <per kind, 500 | v0: 1000>] [--json <file>]
//!            v0 only: [--envs 100] [--seed <s>] [--encounters default|<six weights, a,b,c,d,e,f>]
//! ```

// The bench times itself with the wall clock (an adapter).
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

pub mod bench;
pub mod ceiling;
pub mod census;
pub mod computer;
pub mod duel;
pub mod eval;
pub mod games;
pub mod rating;
pub mod sweep;
pub mod trace;

use std::path::PathBuf;

use bench::BenchOptions;
use h3_sim::EncounterTable;
use h3_sim::computer::Variant;

/// The AI commands' usage.
pub const USAGE: &str = "usage:
  h3 ai bench [--scenario <file>] [--packs-dir packs] [--envs 64] [--threads 0] [--calls 1000]
              [--seed 1] [--max-steps 0] [--encounters default|<six weights, a,b,c,d,e,f>]
              [--preview false|true]
  h3 ai census <maps folder or file>... [--out <file>]
  h3 ai computer [--map fixtures/maps/e09-towns-36.h3m] [--games 4] [--days 28] [--seed 1]
                 [--difficulty 1] [--checked false|true] [--worlds false|true]
                 [--variant fair|faithful]
              (--worlds: each computer's command's player's world built and timed, E31 T6e4b2;
              --variant: the computer player, the fair one by default, the game's own, or the
              faithful original, E31 T6f2, T7e)
  h3 ai trace --map <h3m> [--days 3] [--seed 1] [--difficulty 1] [--out <file>]
              (E31 T2k: the computer's trace, always the faithful original's, JSON lines;
              clients/capture/h3trace.py diffs it)
  h3 ai sweep <maps folder or file>... [--days 28]
              [--profiles base:faithful,base:strict-fixed] [--difficulties 0,1,2,3,4] [--seed 1]
              [--threads <cores>] [--out target/sweep] [--checked false|true] [--hang-s 1800]
              [--battle-rounds 100] [--variant fair|faithful]
              (E31 T5e1: the computer on every map, resumable; its summary <out>/summary.md;
              one variant a folder, T6f2, the fair one by default, T7e)
  h3 ai sweep --summary [--out target/sweep]
  h3 ai duel [<maps folder or file>...] [--maps 20] [--seed 0] [--days 112] [--threads <cores>]
             [--out target/duel] [--packs-dir packs] [--hang-s 1800] [--battle-rounds 100]
             (E31 T7b2: the fair computer player against the faithful one, colours swapped, on
             --maps generated small maps (twenty in a row are even over the settings) and on the
             small two-player maps among the files named; resumable; its summary <out>/summary.md)
  h3 ai duel --summary true [--out target/duel]
  h3 ai ceiling [--set report-v1|neutral-v1] [--episodes <per kind, 100>]
                [--opponents system,system-all-seeing] [--budget 8] [--worlds side|true]
                [--max-steps 2000] [--seed 0] [--threads <cores>] [--out <games file>]
                [--json <file>] [--leave-out <kind:env:side>,...]
                [--commands <recorded games> [--confirm 32]] (set, episodes, opponent and
                step limit then the recording's)
  h3 ai eval [--set report-v1|neutral-v1|v0]
             [--policies random,aggressor,greedy,system,system-all-seeing]
             [--max-steps 2000] [--episodes <per kind, 500 | v0: 1000>] [--json <file>]
             v0 only: [--envs 100] [--seed <s>] [--encounters default|<six weights, a,b,c,d,e,f>]";

/// Parsed arguments: `--name value` options and positional words.
struct Args {
    positional: Vec<String>,
    options: Vec<(String, String)>,
}

impl Args {
    fn parse(raw: &[String]) -> Result<Self, String> {
        let (mut positional, mut options) = (Vec::new(), Vec::new());
        let mut it = raw.iter();
        while let Some(a) = it.next() {
            if let Some(name) = a.strip_prefix("--") {
                let value = it.next().ok_or_else(|| format!("--{name} needs a value"))?;
                options.push((name.to_owned(), value.clone()));
            } else {
                positional.push(a.clone());
            }
        }
        Ok(Self {
            positional,
            options,
        })
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    fn num<T: std::str::FromStr>(&self, name: &str, default: T) -> Result<T, String> {
        self.get(name).map_or(Ok(default), |v| {
            v.parse()
                .map_err(|_| format!("--{name}: `{v}` is not a valid number"))
        })
    }

    fn check(&self, known: &[&str]) -> Result<(), String> {
        if let Some(word) = self.positional.first() {
            return Err(format!("unexpected argument `{word}`"));
        }
        self.check_options(known)
    }

    /// The options alone, for a command that takes words.
    fn check_options(&self, known: &[&str]) -> Result<(), String> {
        match self
            .options
            .iter()
            .find(|(n, _)| !known.contains(&n.as_str()))
        {
            Some((n, _)) => Err(format!("unknown option --{n}")),
            None => Ok(()),
        }
    }

    fn path(&self, name: &str, default: &str) -> PathBuf {
        PathBuf::from(self.get(name).unwrap_or(default))
    }

    /// `--variant`: the computer player's variant by its name ([`variant_name`]; E31 T6f2), the
    /// game's own by default (`Variant`'s default: the fair one since E31 T7e, AI-Q22).
    fn variant(&self) -> Result<Variant, String> {
        match self.get("variant") {
            None => Ok(Variant::default()),
            Some(name) => [Variant::Fair, Variant::Faithful]
                .into_iter()
                .find(|&variant| variant_name(variant) == name)
                .ok_or_else(|| format!("--variant: `{name}` is neither fair nor faithful")),
        }
    }
}

/// The name of the computer player's `variant` (E31 T6f2): `--variant`'s word, a sweep result's
/// `variant`.
pub const fn variant_name(variant: Variant) -> &'static str {
    match variant {
        Variant::Faithful => "faithful",
        Variant::Fair => "fair",
    }
}

/// Runs `h3 ai <command> …` with everything after `ai`.
///
/// # Errors
///
/// A message for the user.
pub fn main(raw: &[String]) -> Result<(), String> {
    let Some((command, rest)) = raw.split_first() else {
        return Err(USAGE.to_owned());
    };
    let args = Args::parse(rest)?;
    match command.as_str() {
        "bench" => bench(&args),
        "census" => census(&args),
        "ceiling" => ceiling(&args),
        "computer" => computer(&args),
        "trace" => trace(&args),
        "sweep" => sweep(&args),
        "duel" => duel(&args),
        "eval" => eval(&args),
        _ => Err(format!("unknown ai command `{command}`\n{USAGE}")),
    }
}

fn bench(args: &Args) -> Result<(), String> {
    args.check(&[
        "scenario",
        "packs-dir",
        "envs",
        "threads",
        "calls",
        "seed",
        "max-steps",
        "encounters",
        "preview",
    ])?;
    let options = BenchOptions {
        scenario: args.path("scenario", "packs/synthetic/scenarios/full.toml"),
        packs_dir: args.path("packs-dir", "packs"),
        envs: args.num("envs", 64)?,
        threads: args.num("threads", 0)?,
        calls: args.num("calls", 1000)?,
        seed: args.num("seed", 1)?,
        max_steps: args.num("max-steps", 0)?,
        encounters: args.get("encounters").map(encounter_weights).transpose()?,
        preview: args.num("preview", false)?,
    };
    let report = bench::run(&options)?;
    println!(
        "envs: {}, threads: {}, calls: {}, steps: {}, episodes: {}, refused: {}",
        options.envs, options.threads, options.calls, report.steps, report.episodes, report.refused
    );
    println!(
        "time: {:.3}s, of it in BattleBatch::step: {:.3}s",
        report.secs, report.step_secs
    );
    println!(
        "steps/s inside BattleBatch::step (observations, entry masks{} written): {:.0}",
        if options.preview { ", previews" } else { "" },
        report.steps as f64 / report.step_secs
    );
    println!(
        "steps/s with the head calls and the random choice: {:.0}",
        report.steps as f64 / report.secs
    );
    Ok(())
}

/// `h3 ai trace`: the engine's side of a computer player's trace (E31 T2k; `trace`'s
/// documentation): the map's human seats only end their turns, the computer seats play with their
/// record on; JSON lines to `--out` or the standard output.
fn trace(args: &Args) -> Result<(), String> {
    args.check(&["map", "days", "seed", "difficulty", "out"])?;
    let map = args
        .get("map")
        .ok_or_else(|| format!("--map is required\n{USAGE}"))?;
    let options = trace::TraceOptions {
        map: PathBuf::from(map),
        days: args.num("days", 3)?,
        seed: args.num("seed", 1)?,
        difficulty: args.num("difficulty", 1)?,
    };
    let lines = trace::run(&options)?;
    match args.get("out") {
        Some(path) => std::fs::write(path, lines).map_err(|e| format!("{path}: {e}")),
        None => {
            print!("{lines}");
            Ok(())
        }
    }
}

/// `h3 ai sweep`: the original's computer player over the shipped maps (E31 T5e1; `sweep`'s
/// documentation), then the summary of every result under `--out`, printed and written to
/// `<out>/summary.md`; with `--summary` the summary alone.
fn sweep(args: &Args) -> Result<(), String> {
    let known = [
        "days",
        "profiles",
        "difficulties",
        "seed",
        "threads",
        "out",
        "checked",
        "hang-s",
        "battle-rounds",
        "summary",
        "variant",
    ];
    args.check_options(&known)?;
    let out = args.path("out", "target/sweep");
    if !args.num("summary", false)? {
        if args.positional.is_empty() {
            return Err(format!("sweep needs a maps folder or file\n{USAGE}"));
        }
        let paths: Vec<PathBuf> = args.positional.iter().map(PathBuf::from).collect();
        let list = |name: &str, default: &str| -> Vec<String> {
            (args.get(name).unwrap_or(default).split(','))
                .map(|word| word.trim().to_owned())
                .filter(|word| !word.is_empty())
                .collect()
        };
        let difficulties = (list("difficulties", "0,1,2,3,4").iter())
            .map(|d| match d.parse::<u8>() {
                Ok(d) if d <= 4 => Ok(d),
                _ => Err(format!("--difficulties: `{d}` is not 0 to 4")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let options = sweep::SweepOptions {
            maps: sweep::map_files(&paths)?,
            days: args.num("days", 28)?,
            profiles: list("profiles", &sweep::PROFILES.join(",")),
            difficulties,
            seed: args.num("seed", 1)?,
            threads: args.num("threads", cores)?,
            out: out.clone(),
            checked: args.num("checked", false)?,
            hang_s: args.num("hang-s", 1800)?,
            battle_rounds: args.num("battle-rounds", 100)?,
            variant: args.variant()?,
        };
        let report = sweep::run(&options)?;
        eprintln!(
            "sweep: {} games played, {} had their result already",
            report.played, report.skipped
        );
    }
    let text = sweep::summary(&sweep::results(&out)?);
    let file = out.join("summary.md");
    std::fs::write(&file, &text).map_err(|e| format!("{}: {e}", file.display()))?;
    print!("{text}");
    Ok(())
}

/// `h3 ai duel`: the fair computer player against the faithful one (E31 T7b2; `duel`'s
/// documentation), then the summary of every result under `--out`, printed and written to
/// `<out>/summary.md`; with `--summary true` the summary alone.
fn duel(args: &Args) -> Result<(), String> {
    args.check_options(&[
        "maps",
        "seed",
        "days",
        "threads",
        "out",
        "packs-dir",
        "hang-s",
        "battle-rounds",
        "summary",
    ])?;
    let out = args.path("out", "target/duel");
    if !args.num("summary", false)? {
        let paths: Vec<PathBuf> = args.positional.iter().map(PathBuf::from).collect();
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let report = duel::run(&duel::DuelOptions {
            shipped: sweep::map_files(&paths)?,
            maps: args.num("maps", 20)?,
            seed: args.num("seed", 0)?,
            days: args.num("days", 112)?,
            threads: args.num("threads", cores)?,
            out: out.clone(),
            packs_dir: args.path("packs-dir", "packs"),
            hang_s: args.num("hang-s", 1800)?,
            battle_rounds: args.num("battle-rounds", 100)?,
        })?;
        eprintln!(
            "duel: {} games played, {} had their result already",
            report.played, report.skipped
        );
    }
    let text = duel::summary(&duel::results(&out)?);
    let file = out.join("summary.md");
    std::fs::write(&file, &text).map_err(|e| format!("{}: {e}", file.display()))?;
    print!("{text}");
    Ok(())
}

/// `h3 ai computer`: the original's computer player playing a map's games (E31 T2a; the gated
/// workload `computer-turns-towns-36`).
fn computer(args: &Args) -> Result<(), String> {
    args.check(&[
        "map",
        "games",
        "days",
        "seed",
        "difficulty",
        "checked",
        "worlds",
        "variant",
    ])?;
    let options = computer::ComputerOptions {
        map: args.path("map", "fixtures/maps/e09-towns-36.h3m"),
        games: args.num("games", 4)?,
        days: args.num("days", 28)?,
        seed: args.num("seed", 1)?,
        difficulty: args.num("difficulty", 1)?,
        checked: args.num("checked", false)?,
        worlds: args.num("worlds", false)?,
        variant: args.variant()?,
    };
    let report = computer::run(&options)?;
    let played = &report.played;
    println!(
        "games: {}, days: {}, turns: {}, commands: {} (answers {}, battle commands {}; garrison \
         moves Enter {}, Leave {}, Swap {}), the longest turn: {} commands",
        options.games,
        options.days,
        played.turns,
        played.commands,
        played.answers,
        played.battle_commands,
        played.garrison_moves[0],
        played.garrison_moves[1],
        played.garrison_moves[2],
        played.longest_turn
    );
    println!("time: {:.3}s", report.secs);
    if options.worlds {
        println!(
            "worlds: {}, {:.3}s ({:.3} ms a world)",
            report.worlds,
            report.world_secs,
            1000.0 * report.world_secs / report.worlds.max(1) as f64
        );
    }
    Ok(())
}

/// `h3 ai eval`: the engine's policies against each other on a held-out set of encounters (E05
/// T7; the sets E06 T3a; the neutral set, every policy attacking the system actor, E06 T7c).
fn eval(args: &Args) -> Result<(), String> {
    args.check(&[
        "set",
        "policies",
        "episodes",
        "envs",
        "seed",
        "max-steps",
        "encounters",
        "json",
    ])?;
    let set = args.get("set").unwrap_or("report-v1");
    let fixed = || match ["envs", "seed", "encounters"]
        .into_iter()
        .find(|name| args.get(name).is_some())
    {
        Some(name) => Err(format!(
            "--{name}: the set {set} fixes its episodes (only --set v0 takes it)"
        )),
        None => args.num("episodes", eval::REPORT_V1_ENVS),
    };
    let mut defender = None;
    let strata = match set {
        "report-v1" => eval::Stratum::report_v1(fixed()?)?,
        "neutral-v1" => {
            let (name, policy) = eval::NEUTRAL_DEFENDER;
            defender = Some((name.to_owned(), policy));
            eval::Stratum::neutral_v1(fixed()?)?
        }
        "v0" => {
            let seed = match args.get("seed") {
                None => eval::EVAL_SEED,
                Some(v) => v
                    .strip_prefix("0x")
                    .map_or_else(|| v.parse(), |hex| u64::from_str_radix(hex, 16))
                    .map_err(|_| format!("--seed: `{v}` is not a number"))?,
            };
            let weights = encounter_weights(args.get("encounters").unwrap_or("default"))?;
            eval::Stratum::v0(
                args.num("episodes", 1000)?,
                args.num("envs", 100)?,
                seed,
                weights,
            )
        }
        _ => {
            return Err(format!(
                "--set: unknown set `{set}` (report-v1, neutral-v1, v0)"
            ));
        }
    };
    let options = eval::EvalOptions {
        set: set.to_owned(),
        policies: eval::policies(args.get("policies").unwrap_or(eval::DEFAULT_POLICIES))?,
        defender,
        strata,
        max_steps: args.num("max-steps", 2000)?,
    };
    if options.max_steps == 0 {
        // Two deterministic bots may repeat themselves forever (E05 T9b).
        return Err("--max-steps: eval needs a step limit (not 0)".to_owned());
    }
    let sampler = bench::sampler()?;
    let start = std::time::Instant::now();
    let report = eval::run(&sampler, &options)?;
    print!("{}", report.to_text());
    println!("{:.1}s", start.elapsed().as_secs_f64());
    match args.get("json") {
        Some(path) => std::fs::write(path, report.to_json()).map_err(|e| format!("{path}: {e}")),
        None => Ok(()),
    }
}

/// `h3 ai ceiling` (E25 T42): the rollout-improved fair actor against the system actors
/// (`ceiling`'s documentation).
fn ceiling(args: &Args) -> Result<(), String> {
    args.check(&[
        "set",
        "episodes",
        "opponents",
        "budget",
        "worlds",
        "max-steps",
        "seed",
        "threads",
        "out",
        "json",
        "commands",
        "confirm",
        "leave-out",
    ])?;
    // A replay's set, episodes, opponent and step limit default to its recording's (E25 T44).
    let commands = args
        .get("commands")
        .map(|path| ceiling::Recorded::read(std::path::Path::new(path)))
        .transpose()?;
    let recorded = commands.as_ref().map(|c| &c.record);
    let set = args
        .get("set")
        .or(recorded.map(|r| r.set.as_str()))
        .unwrap_or("report-v1")
        .to_owned();
    let default = match recorded {
        Some(r) => r.opponent.as_str(),
        None if set == "neutral-v1" => eval::NEUTRAL_DEFENDER.0,
        None => "system,system-all-seeing",
    };
    let opponents = args
        .get("opponents")
        .unwrap_or(default)
        .split(',')
        .map(|name| name.trim().to_owned())
        .collect();
    let seed: u64 = args.num("seed", 0)?;
    if i64::try_from(seed).is_err() {
        return Err("--seed: at most 2^63 - 1 (the games file is TOML)".to_owned());
    }
    let settings = ceiling::Settings {
        set,
        episodes: args.num("episodes", recorded.map_or(100, |r| r.episodes))?,
        opponents,
        budget: args.num("budget", 8)?,
        worlds: ceiling::Worlds::parse(args.get("worlds").unwrap_or("side"))?,
        max_steps: args.num("max-steps", recorded.map_or(2000, |r| r.max_steps))?,
        seed,
        identity: String::new(),
        commands: commands
            .as_ref()
            .map_or(String::new(), ceiling::Recorded::name),
        confirm: args.num("confirm", if commands.is_some() { 32 } else { 0 })?,
    };
    if settings.max_steps == 0 {
        return Err("--max-steps: ceiling needs a step limit (not 0)".to_owned());
    }
    let threads = match args.num("threads", 0)? {
        0 => std::thread::available_parallelism().map_or(1, std::num::NonZero::get),
        n => n,
    };
    // The files' folders now, not after hours of games.
    for path in ["out", "json"]
        .into_iter()
        .filter_map(|name| args.get(name))
    {
        if let Some(dir) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{path}: {e}"))?;
        }
    }
    let options = ceiling::CeilingOptions {
        settings,
        threads,
        out: args.get("out").map(PathBuf::from),
        commands,
        leave_out: args.get("leave-out").map_or(Vec::new(), |v| {
            v.split(',').map(|k| k.trim().to_owned()).collect()
        }),
    };
    let sampler = bench::sampler()?;
    let report = ceiling::run(&sampler, &options, &mut |line| eprintln!("{line}"))?;
    print!("{}", report.to_text());
    match args.get("json") {
        Some(path) => std::fs::write(path, report.to_json()).map_err(|e| format!("{path}: {e}")),
        None => Ok(()),
    }
}

/// `--encounters`: `default` (the distribution's own weights) or six weights `a,b,c,d,e,f` (the
/// kinds of `h3_sim::Kind::ALL`, in order).
fn encounter_weights(value: &str) -> Result<[u32; 6], String> {
    if value == "default" {
        return Ok(EncounterTable::v1().kinds.map(|k| k.weight));
    }
    let weights = value
        .split(',')
        .map(|w| w.trim().parse::<u32>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| format!("--encounters: `{value}` is not six weights"))?;
    weights
        .try_into()
        .map_err(|_| format!("--encounters: `{value}` is not six weights"))
}

/// `h3 ai census`: the census of the maps given (a folder's `.h3m` files, or files), as TOML on
/// standard output or into `--out`; the maps it skipped and why on standard error.
fn census(args: &Args) -> Result<(), String> {
    if let Some((n, _)) = args.options.iter().find(|(n, _)| n != "out") {
        return Err(format!("unknown option --{n}"));
    }
    if args.positional.is_empty() {
        return Err(format!("census needs a maps folder or file\n{USAGE}"));
    }
    let paths: Vec<PathBuf> = args.positional.iter().map(PathBuf::from).collect();
    let files = census::map_files(&paths)?;
    let rules = census::original_rules()?;
    let (counted, skipped) = census::run(&files, &rules)?;
    for s in &skipped {
        eprintln!("skipped {}: {}", s.path.display(), s.reason);
    }
    eprintln!(
        "census: {} of {} maps counted",
        counted.census.maps,
        files.len()
    );
    let text = census::to_toml(&counted)?;
    match args.get("out") {
        Some(out) => std::fs::write(out, text).map_err(|e| format!("{out}: {e}")),
        None => {
            print!("{text}");
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests;
