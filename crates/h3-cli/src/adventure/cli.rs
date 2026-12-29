//! `h3 adventure …`: the adventure's commands (E08 T9b). The binary hands them everything after
//! `adventure`; they parse their own arguments, so the battle's commands stay as they are.
//!
//! ```text
//! h3 adventure run --map <file.h3m> [--packs-dir packs] [--root .] [--profile base:faithful]
//!                  [--difficulty 1] [--seed N] [--agent-seed N] [--days N] [--max-steps N]
//!                  [--checkpoint-every N] [--script <commands.txt|replay.toml>] [--endless]
//!                  [--humans <colours>] [--record <out.toml>]
//! h3 adventure verify [--packs-dir packs] [--root .] <replay.toml>...
//! h3 adventure bench --map <file.h3m> [--workload play|reach|fork|manage|day-start|siege]
//!                    [--packs-dir packs] [--root .] [--profile base:faithful] [--difficulty 1]
//!                    [--games N] [--days N] [--seed N] [--forks N] [--observe 0|1] [--masks 0|1]
//!                    [--battle 0|1] [--meeting 0|1] [--dwelling 0|1] [--spring 0|1] [--queries N]
//!                    [--endless]
//! ```
//!
//! `--root` is the directory map paths are relative to (the repository's root for the fixtures);
//! a replay records the path as given. `--difficulty` is the game's (E08 T14b: a row of the
//! rules' starting resources, 0 easy to 4 impossible in the original packs; default 1, normal, as
//! a map's import sets it), checked by the game's build like the rest of the setup; a replay
//! records it and `verify` plays at it. `--script` (E08 T52) plays its commands in place of the
//! random agents (a text file of one command per line, as a replay writes them, or a replay
//! file's commands: re-recording it), without the agents' options; the scripted golden replays
//! of a meeting and an army dialog are recorded so. `--humans` (E24 L12, with `--script` alone) names
//! the humans' colours by index (`0`, `0,1`): every other player is a computer in the game, its
//! commands the script's as any player's. `--endless` (E10 T4, decision 26: the
//! fixtures' switch, a flag without a value) makes the game endless: it defeats nobody and never
//! ends, and the replay records it (`endless = true`), which `verify` honours; the E08 fixture
//! maps, whose players start without a town, play long games so. Without it a game ends by the
//! rules (E10 T6b: the random agents' games are the env's, which stop at the game's end), and so
//! do the bench's games (its workloads on the fixture maps carry the flag; `build` makes its games
//! endless after their count).

use std::path::PathBuf;

use h3_game::DEFAULT_DIFFICULTY;
use h3_sim::adventure::replay::{RecordOptions, Replay};

use super::bench::{BenchOptions, Workload};
use super::{
    DEFAULT_PROFILE, RunOptions, ScriptOptions, read_script, read_script_choices, run_random,
    run_script, verify_file,
};

/// The adventure commands' usage.
pub const USAGE: &str = "usage:
  h3 adventure run --map <file.h3m> [--packs-dir packs] [--root .] [--profile base:faithful]
                   [--difficulty 1] [--seed N] [--agent-seed N] [--days N] [--max-steps N]
                   [--checkpoint-every N] [--script <commands.txt|replay.toml>] [--endless]
                   [--humans <colours>] [--record <out.toml>]
  h3 adventure verify [--packs-dir packs] [--root .] <replay.toml>...
  h3 adventure bench --map <file.h3m> [--workload play|reach|fork|manage|day-start|siege]
                     [--packs-dir packs] [--root .] [--profile base:faithful] [--difficulty 1]
                     [--games N] [--days N] [--seed N] [--forks N] [--observe 0|1] [--masks 0|1]
                     [--battle 0|1] [--meeting 0|1] [--dwelling 0|1] [--spring 0|1] [--queries N]
                     [--endless]";

/// The options that take no value: flags, set by their name alone.
const FLAGS: [&str; 1] = ["endless"];

/// Parsed arguments: `--name value` options, `--flag` flags ([`FLAGS`]) and positional words.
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
                let value = if FLAGS.contains(&name) {
                    String::new()
                } else {
                    it.next()
                        .ok_or_else(|| format!("--{name} needs a value"))?
                        .clone()
                };
                options.push((name.to_owned(), value));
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

    /// Whether the flag `name` ([`FLAGS`]) was given.
    fn flag(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    fn num<T: std::str::FromStr>(&self, name: &str, default: T) -> Result<T, String> {
        self.get(name).map_or(Ok(default), |v| {
            v.parse()
                .map_err(|_| format!("--{name}: `{v}` is not a valid number"))
        })
    }

    fn check_known(&self, known: &[&str]) -> Result<(), String> {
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
}

/// Runs `h3 adventure <command> …` with everything after `adventure`.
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
        "run" => run(&args),
        "verify" => verify(&args),
        "bench" => bench(&args),
        _ => Err(format!("unknown adventure command `{command}`\n{USAGE}")),
    }
}

fn run(args: &Args) -> Result<(), String> {
    args.check_known(&[
        "map",
        "packs-dir",
        "root",
        "profile",
        "difficulty",
        "seed",
        "agent-seed",
        "days",
        "max-steps",
        "checkpoint-every",
        "script",
        "record",
        "endless",
        "humans",
    ])?;
    if let Some(script) = args.get("script") {
        return run_scripted(args, script);
    }
    if args.get("humans").is_some() {
        return Err("--humans is a script's: not without --script".to_owned());
    }
    let options = RunOptions {
        map: args.get("map").ok_or("--map is required")?.to_owned(),
        profile: args.get("profile").unwrap_or(DEFAULT_PROFILE).to_owned(),
        difficulty: args.num("difficulty", DEFAULT_DIFFICULTY)?,
        record: RecordOptions {
            seed: args.num("seed", 1)?,
            agent_seed: args.num("agent-seed", 1)?,
            max_days: args.num("days", 28)?,
            max_steps: args.num("max-steps", 0)?,
            checkpoint_every: args.num("checkpoint-every", 25)?,
            endless: args.flag("endless"),
        },
    };
    if options.record.max_days == 0 && options.record.max_steps == 0 {
        return Err("a game ends only by a limit: give --days or --max-steps".to_owned());
    }
    let (replay, text) = run_random(
        &args.path("packs-dir", "packs"),
        &args.path("root", "."),
        &options,
    )
    .map_err(|e| e.to_string())?;
    report(&replay, &text, args.get("record"))
}

/// `run --script` (E08 T52): the script's commands, recorded as the random game's are.
fn run_scripted(args: &Args, script: &str) -> Result<(), String> {
    if let Some(name) = ["agent-seed", "days", "max-steps"]
        .into_iter()
        .find(|&name| args.get(name).is_some())
    {
        return Err(format!("--{name} is the random agents': not with --script"));
    }
    let commands = read_script(&PathBuf::from(script)).map_err(|e| e.to_string())?;
    let players = read_script_choices(&PathBuf::from(script)).map_err(|e| e.to_string())?;
    let options = ScriptOptions {
        map: args.get("map").ok_or("--map is required")?.to_owned(),
        profile: args.get("profile").unwrap_or(DEFAULT_PROFILE).to_owned(),
        difficulty: args.num("difficulty", DEFAULT_DIFFICULTY)?,
        seed: args.num("seed", 1)?,
        checkpoint_every: args.num("checkpoint-every", 25)?,
        endless: args.flag("endless"),
        players,
        humans: args.get("humans").map(colours).transpose()?,
    };
    let (replay, text) = run_script(
        &args.path("packs-dir", "packs"),
        &args.path("root", "."),
        &options,
        commands,
    )
    .map_err(|e| e.to_string())?;
    report(&replay, &text, args.get("record"))
}

/// The colours `list` names by index (`0,1`), each of the eight whether it does.
fn colours(list: &str) -> Result<[bool; 8], String> {
    let mut named = [false; 8];
    for colour in list.split(',') {
        let index = colour.parse::<usize>().ok();
        *index
            .and_then(|index| named.get_mut(index))
            .ok_or_else(|| format!("--humans: `{colour}` is not a colour 0 to 7"))? = true;
    }
    Ok(named)
}

/// Prints what a recorded game played and writes its replay to `record`, if given.
fn report(replay: &Replay, text: &str, record: Option<&str>) -> Result<(), String> {
    println!("commands: {}", replay.commands.len());
    println!("day:      {}", replay.final_day);
    println!("hash:     {:#018x}", replay.final_hash);
    if let Some(out) = record {
        std::fs::write(out, text).map_err(|e| format!("{out}: {e}"))?;
        println!("replay written to {out}");
    }
    Ok(())
}

fn verify(args: &Args) -> Result<(), String> {
    args.check_known(&["packs-dir", "root"])?;
    if args.positional.is_empty() {
        return Err("verify needs at least one replay file".to_owned());
    }
    let (packs_dir, root) = (args.path("packs-dir", "packs"), args.path("root", "."));
    let mut failed = 0;
    for file in &args.positional {
        match verify_file(&PathBuf::from(file), &packs_dir, &root) {
            Ok(v) => println!(
                "ok   {file}: {} ({} commands, day {}, final hash {:#018x})",
                v.map, v.commands, v.day, v.final_hash
            ),
            Err(e) => {
                failed += 1;
                println!("FAIL {file}: {e}");
            }
        }
    }
    if failed == 0 {
        Ok(())
    } else {
        Err(format!("{failed} replay(s) failed to verify"))
    }
}

fn bench(args: &Args) -> Result<(), String> {
    args.check_known(&[
        "map",
        "workload",
        "packs-dir",
        "root",
        "profile",
        "difficulty",
        "games",
        "days",
        "seed",
        "forks",
        "observe",
        "masks",
        "battle",
        "meeting",
        "dwelling",
        "spring",
        "queries",
        "endless",
    ])?;
    let workload = match args.get("workload").unwrap_or("play") {
        "play" => Workload::Play,
        "reach" => Workload::Reach,
        "fork" => Workload::Fork,
        "manage" => Workload::Manage,
        "day-start" => Workload::DayStart,
        "siege" => Workload::Siege,
        "build" => Workload::Build,
        "legal" => Workload::Legal,
        other => {
            return Err(format!(
                "--workload: `{other}` is not play, reach, fork, manage, day-start, siege, build \
                 or legal"
            ));
        }
    };
    let options = BenchOptions {
        map: args.get("map").ok_or("--map is required")?.to_owned(),
        profile: args.get("profile").unwrap_or(DEFAULT_PROFILE).to_owned(),
        difficulty: args.num("difficulty", DEFAULT_DIFFICULTY)?,
        workload,
        games: args.num("games", 10)?,
        days: args.num("days", 28)?,
        seed: args.num("seed", 1)?,
        forks: args.num("forks", 10_000)?,
        observe: args.num("observe", 0u8)? != 0,
        masks: args.num("masks", 0u8)? != 0,
        battle: args.num("battle", 0u8)? != 0,
        meeting: args.num("meeting", 0u8)? != 0,
        dwelling: args.num("dwelling", 0u8)? != 0,
        spring: args.num("spring", 0u8)? != 0,
        queries: args.num("queries", 1_000)?,
        endless: args.flag("endless"),
    };
    if options.days == 0 {
        return Err("a game may not end: --days must be above 0".to_owned());
    }
    let r = super::bench::run(
        &args.path("packs-dir", "packs"),
        &args.path("root", "."),
        &options,
    )
    .map_err(|e| e.to_string())?;
    let what = match workload {
        Workload::Play => "steps",
        Workload::Reach => "queries",
        Workload::Fork => "forks",
        Workload::Manage => "listings",
        Workload::DayStart => "day starts",
        Workload::Siege => "sieges",
        Workload::Build => "builds",
        Workload::Legal => "listings",
    };
    let counted = if workload == Workload::Play {
        String::new()
    } else {
        format!(", {what}: {}", r.operations)
    };
    println!(
        "games: {}, steps: {}{counted}, time: {:.3}s",
        options.games, r.steps, r.seconds
    );
    if workload == Workload::Fork {
        println!(
            "forks with a battle open: {} of {} games",
            r.battles, options.games
        );
        println!(
            "forks with the visits block: {} of {} games",
            r.visits, options.games
        );
        println!(
            "forks with the dwellings' week block: {} of {} games",
            r.dwellings, options.games
        );
        println!(
            "forks with a Spring emptied: {} of {} games",
            r.springs, options.games
        );
        println!("heroes in boats at the forks: {}", r.afloat);
    }
    if workload == Workload::DayStart {
        println!(
            "creature months started: {} of {} games, monsters added: {}",
            r.creature_months, options.games, r.added
        );
    }
    if workload == Workload::Siege {
        println!(
            "sieges opened: {} of {} games, a visitor defending: {}",
            r.operations, options.games, r.visitors
        );
    }
    if workload == Workload::Legal {
        println!("builds listed: {}", r.builds);
    }
    if workload == Workload::Manage || options.meeting {
        println!("a meeting open: {} of {} games", r.meetings, options.games);
    }
    println!(
        "size of GameState: {} bytes, AdventureEnv: {} bytes",
        size_of::<h3_game::GameState>(),
        size_of::<h3_sim::adventure::AdventureEnv>()
    );
    let per_second = r.operations as f64 / r.seconds;
    println!(
        "{what}/s: {per_second:.0} ({:.2} µs each){}{}",
        1e6 / per_second,
        if options.observe {
            ", observation before each step"
        } else {
            ""
        },
        if options.masks {
            ", masks before each step"
        } else {
            ""
        },
    );
    Ok(())
}
