//! `h3` — headless runner and replay tool.
//!
//! ```text
//! h3 run --scenario <file> [--packs-dir packs] [--seed N] [--agent-seed N] [--max-steps N]
//!        [--checkpoint-every N] [--record <out.toml>]
//! h3 verify [--packs-dir packs] <replay.toml>...
//! h3 bench [--scenario <file>] [--packs-dir packs] [--games N] [--seed N] [--observe 0|1]
//! h3 bench-computer [--games N] [--seed N] [--max-steps N] [--heroes 0|1]
//!        [--sight all-seeing|fair] [--duel 0|1] [--packs-dir packs] [--packs base,ab,sod]
//!        [--profile base:faithful]
//! h3 adventure run|verify|bench …   (h3_cli::adventure::cli)
//! h3 ai bench …                      (h3_cli::ai, the AI lane's)
//! h3 rmg generate …                  (h3_cli::rmg, the rmg lane's)
//! ```
// The CLI is an adapter: it may use the clock (bench timing) and the environment.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::hint::black_box;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use h3_battle::{BattleState, Command, LegalCommands, NoopSink, apply, legal_commands};
use h3_cli::{CliError, RunOptions, load_scenario, run_random, verify_file};
use h3_content::{CreatureFlag, CreatureTypeId, Formation, HeroTypeId, SpellCategory, SpellId};
use h3_contracts::{Army, ArmyStack, BattleHero, BattleSetup, BattleSide, FortLevel, Moat, Siege};
use h3_kernel::{Rng, StreamId};
use h3_sim::rollout::{pick, step_command};
use h3_sim::{BattleEnv, OBSERVATION_LEN, random_rollout};

const USAGE: &str = "usage:
  h3 run --scenario <file> [--packs-dir packs] [--seed N] [--agent-seed N] [--max-steps N]
         [--checkpoint-every N] [--record <out.toml>]
  h3 verify [--packs-dir packs] <replay.toml>...
  h3 bench [--scenario <file>] [--packs-dir packs] [--games N] [--seed N] [--observe 0|1]
  h3 bench-computer [--games N] [--seed N] [--max-steps N] [--heroes 0|1]
                    [--sight all-seeing|fair] [--duel 0|1] [--packs-dir packs]
                    [--packs base,ab,sod] [--profile base:faithful]
  h3 adventure run|verify|bench …   (`h3 adventure` lists them)
  h3 ai bench …                      (`h3 ai` lists them)
  h3 rmg generate …                  (`h3 rmg` lists them)";

struct Args {
    positional: Vec<String>,
    options: Vec<(String, String)>,
}

impl Args {
    fn parse(raw: &[String]) -> Result<Self, String> {
        let mut positional = Vec::new();
        let mut options = Vec::new();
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
        match self.get(name) {
            Some(v) => v
                .parse()
                .map_err(|_| format!("--{name}: `{v}` is not a valid number")),
            None => Ok(default),
        }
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
}

fn run(args: &Args) -> Result<(), String> {
    args.check_known(&[
        "scenario",
        "packs-dir",
        "seed",
        "agent-seed",
        "max-steps",
        "checkpoint-every",
        "record",
    ])?;
    let scenario = PathBuf::from(args.get("scenario").ok_or("--scenario is required")?);
    let packs_dir = PathBuf::from(args.get("packs-dir").unwrap_or("packs"));
    let options = RunOptions {
        seed: args.num("seed", 1)?,
        agent_seed: args.num("agent-seed", 1)?,
        max_steps: args.num("max-steps", 1000)?,
        checkpoint_every: args.num("checkpoint-every", 25)?,
    };
    let (replay, text) = run_random(&scenario, &packs_dir, &options).map_err(|e| e.to_string())?;
    let winner = match replay.result {
        None => "none (step limit)",
        Some(r) => h3_cli::result_text(Some(r)),
    };
    println!("commands: {}", replay.commands.len());
    println!("winner:   {winner}");
    println!("hash:     {:#018x}", replay.final_hash);
    if let Some(out) = args.get("record") {
        std::fs::write(out, text).map_err(|e| format!("{out}: {e}"))?;
        println!("replay written to {out}");
    }
    Ok(())
}

fn verify(args: &Args) -> Result<(), String> {
    args.check_known(&["packs-dir"])?;
    if args.positional.is_empty() {
        return Err("verify needs at least one replay file".to_owned());
    }
    let packs_dir = PathBuf::from(args.get("packs-dir").unwrap_or("packs"));
    let mut failed = 0;
    for file in &args.positional {
        match verify_file(&PathBuf::from(file), &packs_dir) {
            Ok(v) => println!(
                "ok   {file}: {} ({} commands, final hash {:#018x})",
                v.scenario, v.commands, v.final_hash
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
    args.check_known(&["scenario", "packs-dir", "games", "seed", "observe"])?;
    let packs_dir = PathBuf::from(args.get("packs-dir").unwrap_or("packs"));
    let scenario = PathBuf::from(
        args.get("scenario")
            .unwrap_or("packs/synthetic/scenarios/full.toml"),
    );
    let games: u64 = args.num("games", 2000)?;
    let seed: u64 = args.num("seed", 1)?;
    let observe = args.num("observe", 0u8)? != 0;
    let (_, ruleset, setup) =
        load_scenario(&scenario, &packs_dir, seed).map_err(|e: CliError| e.to_string())?;
    let mut env =
        BattleEnv::new(Arc::new(ruleset), Arc::new(setup), seed, 0).map_err(|e| e.to_string())?;
    let mut out = vec![0.0f32; OBSERVATION_LEN];
    let start = Instant::now();
    let mut steps: u64 = 0;
    for g in 0..games {
        env.reset(seed.wrapping_add(g)).map_err(|e| e.to_string())?;
        steps += u64::from(if observe {
            observed_rollout(&mut env, g, 5_000, &mut out)
        } else {
            random_rollout(&mut env, g, 5_000).steps
        });
    }
    let secs = start.elapsed().as_secs_f64();
    println!("games: {games}, steps: {steps}, time: {secs:.3}s");
    println!(
        "size of BattleState: {} bytes, BattleEnv: {} bytes",
        size_of::<BattleState>(),
        size_of::<BattleEnv>()
    );
    println!(
        "steps/s (random legal agent incl. legal-command generation{}): {:.0}",
        if observe {
            ", observation encoded before each step"
        } else {
            ""
        },
        steps as f64 / secs
    );
    Ok(())
}

/// `h3 bench-computer`: the original's battle AI's cost per decision (ADR-0027 point 11, E23 T2b;
/// the gated workload `benches/battle/computer-decisions.toml` counts the instructions inside
/// `h3_battle_ai::choose`). `--games` battles of random armies of the harvested SoD creatures in
/// `base:faithful` (one to seven stacks of 1 to 200 creatures, no war machines and no heroes),
/// every difficulty in turn: on the open field the defender is the computer and the attacker
/// plays random legal commands that stay in the battle; every second battle is at a random town's
/// Fort, where both sides are the computer (the Cyclops's wall shot). Each battle stops after
/// `--max-steps`. With `--heroes 1` (the hero's budget, E23 T7) each side has a hero with every
/// combat spell at a mastery drawn per school (Basic to Expert), 500 mana, power and knowledge 10,
/// and the towns are Citadels with a damaging moat. With `--sight fair` the computer is the fair
/// system actor, `h3_battle_ai::choose_fair` (E26 T4: its cost per decision). With `--duel 1`
/// (E26 T4: its strength) each battle is played twice, both sides the computer, the fair actor
/// on the attacker's side and then on the defender's, the all-seeing one on the other; it
/// prints the fair side's wins, losses, draws and unfinished battles by its side. The packs are
/// `--packs` (pack ids, comma-separated; default `base,ab,sod`) from `--packs-dir` with
/// `--profile` (default `base:faithful`; E18's CT-32: an extension's packs too).
fn bench_computer(args: &Args) -> Result<(), String> {
    args.check_known(&[
        "games",
        "seed",
        "max-steps",
        "heroes",
        "sight",
        "duel",
        "packs-dir",
        "packs",
        "profile",
    ])?;
    let games: u64 = args.num("games", 40)?;
    let seed: u64 = args.num("seed", 1)?;
    let max_steps: u32 = args.num("max-steps", 300)?;
    let heroes = args.num::<u8>("heroes", 0)? == 1;
    let fair = match args.get("sight").unwrap_or("all-seeing") {
        "all-seeing" => false,
        "fair" => true,
        other => {
            return Err(format!(
                "--sight: `{other}` is neither `all-seeing` nor `fair`"
            ));
        }
    };
    let duel = args.num::<u8>("duel", 0)? == 1;
    // The fair side's battles by its side (attacker, defender): won, lost, drawn, unfinished.
    let mut tally = [[0u32; 4]; 2];
    let packs_dir = PathBuf::from(args.get("packs-dir").unwrap_or("packs"));
    let ids: Vec<String> = args
        .get("packs")
        .unwrap_or("base,ab,sod")
        .split(',')
        .map(str::to_owned)
        .collect();
    let profile = args.get("profile").unwrap_or("base:faithful");
    let r = h3_files::load_ruleset(&packs_dir, &ids, profile).map_err(|e| e.to_string())?;
    let pool: Vec<CreatureTypeId> = (0..r.creature_count())
        .filter_map(CreatureTypeId::from_index)
        .filter(|&c| {
            r.creature(c)
                .is_some_and(|t| !t.flags.contains(CreatureFlag::WarMachine))
        })
        .collect();
    let below = |rng: &mut Rng, n: usize| rng.below(u32::try_from(n).unwrap_or(1)) as usize;
    let army = |rng: &mut Rng| Army {
        stacks: (0..=rng.below(7))
            .map(|slot| ArmyStack {
                slot: u8::try_from(slot).unwrap_or(0),
                creature: pool[below(rng, pool.len())],
                count: 1 + rng.below(200),
            })
            .collect(),
    };
    let book: Vec<SpellId> = (0..r.spells().len())
        .filter_map(SpellId::from_index)
        .filter(|&s| {
            r.spell(s)
                .is_some_and(|s| s.category == SpellCategory::Combat)
        })
        .collect();
    let hero = |rng: &mut Rng| {
        let mut h = BattleHero::new(HeroTypeId::from_raw(0));
        (h.power, h.knowledge) = (10, 10);
        let levels: Vec<u8> = (0..4)
            .map(|_| 1 + u8::try_from(rng.below(3)).unwrap_or(0))
            .collect();
        h.magic.masteries = book
            .iter()
            .map(|&s| {
                let schools = r.spell(s).map(|s| s.schools.as_slice()).unwrap_or_default();
                let level = schools
                    .iter()
                    .filter_map(|school| levels.get(school.index()).copied())
                    .max()
                    .unwrap_or(1);
                (s, level)
            })
            .collect();
        h.magic.spell_book = Some(book.clone());
        (h.magic.mana, h.magic.max_mana) = (500, 500);
        h
    };
    let mut rng = Rng::from_seed(seed);
    let mut legal = LegalCommands::new();
    let (mut steps, mut decisions, mut time) = (0u64, 0u64, Duration::ZERO);
    let mut slowest = Duration::ZERO;
    for game in 0..games {
        let walled = game % 2 == 1;
        let siege = walled.then(|| Siege {
            faction: r.sieges()[below(&mut rng, r.sieges().len())].faction,
            fort: if heroes {
                FortLevel::Citadel
            } else {
                FortLevel::Fort
            },
            moat: if heroes { Moat::Damaging } else { Moat::Absent },
            structures: 0,
            escape_tunnel: false,
            bonuses: h3_contracts::TownBonuses::NONE,
        });
        let setup = BattleSetup {
            attacker: army(&mut rng),
            defender: army(&mut rng),
            siege,
            formations: [Formation::Loose, Formation::Loose],
            difficulty: u8::try_from(game % 5).unwrap_or(0),
            heroes: if heroes {
                [Some(hero(&mut rng)), Some(hero(&mut rng))]
            } else {
                [None, None]
            },
            ..BattleSetup::default()
        };
        if duel {
            for fair_side in BattleSide::BOTH {
                let mut state = BattleState::new(&r, &setup, seed.wrapping_add(game))
                    .map_err(|e| format!("game {game}: {e:?}"))?;
                let mut seat = Rng::from_seed(seed ^ game);
                for _ in 0..max_steps {
                    let Some(side) = state.side_to_act() else {
                        break;
                    };
                    let command = if side == fair_side {
                        h3_battle_ai::choose_fair(&state, &r, side, &mut seat)
                    } else {
                        h3_battle_ai::choose(&state, &r, side, &mut seat)
                    };
                    apply(&mut state, &r, side, command, &mut NoopSink)
                        .map_err(|e| format!("game {game}: {command:?}: {e:?}"))?;
                    steps += 1;
                }
                let outcome = match state.winner() {
                    Some(w) if w == fair_side => 0,
                    Some(_) => 1,
                    None if state.is_over() => 2,
                    None => 3,
                };
                tally[fair_side.index()][outcome] += 1;
            }
            continue;
        }
        let mut state = BattleState::new(&r, &setup, seed.wrapping_add(game))
            .map_err(|e| format!("game {game}: {e:?}"))?;
        let mut seat = Rng::from_seed(seed ^ game);
        for _ in 0..max_steps {
            let Some(side) = state.side_to_act() else {
                break;
            };
            let command = if walled || side == BattleSide::Defender {
                let start = Instant::now();
                let command = if fair {
                    h3_battle_ai::choose_fair(&state, &r, side, &mut seat)
                } else {
                    h3_battle_ai::choose(&state, &r, side, &mut seat)
                };
                let took = start.elapsed();
                time += took;
                slowest = slowest.max(took);
                decisions += 1;
                command
            } else {
                legal_commands(&state, &r, side, &mut legal);
                let staying: Vec<Command> = legal
                    .iter()
                    .copied()
                    .filter(|c| !c.leaves_battle())
                    .collect();
                staying[below(&mut rng, staying.len())]
            };
            apply(&mut state, &r, side, command, &mut NoopSink)
                .map_err(|e| format!("game {game}: {command:?}: {e:?}"))?;
            steps += 1;
        }
    }
    if duel {
        let [att, def] = tally;
        let won = att[0] + def[0];
        let finished = won + att[1] + def[1] + att[2] + def[2];
        println!(
            "games: {games}, steps: {steps}; the fair side as attacker won {}, lost {}, drew {}, unfinished {}; as defender won {}, lost {}, drew {}, unfinished {}; its win rate over the finished battles: {:.3}",
            att[0],
            att[1],
            att[2],
            att[3],
            def[0],
            def[1],
            def[2],
            def[3],
            f64::from(won) / f64::from(finished.max(1))
        );
        return Ok(());
    }
    let per = time.as_secs_f64() * 1e6 / decisions.max(1) as f64;
    println!(
        "games: {games}, steps: {steps}, decisions: {decisions}, time in choose: {:.3}s, {per:.2} µs per decision, the slowest {:.1} µs",
        time.as_secs_f64(),
        slowest.as_secs_f64() * 1e6
    );
    Ok(())
}

/// [`random_rollout`] with the flat observation of the side to act encoded before each step, as
/// an agent reads it (E04b T9b, the encoding's cost): the same agent stream, so the same steps.
fn observed_rollout(env: &mut BattleEnv, agent_seed: u64, max_steps: u32, out: &mut [f32]) -> u32 {
    let mut rng = Rng::for_stream(agent_seed, StreamId::AGENT);
    let mut legal = LegalCommands::new();
    let mut steps = 0;
    while let Some(side) = env.to_move() {
        if max_steps != 0 && steps >= max_steps {
            break;
        }
        // The buffer has the encoding's length.
        let _ = env.encode_observation(side, out);
        black_box(&*out);
        let command = pick(env, side, &mut rng, &mut legal);
        let _ = step_command(env, side, command);
        steps += 1;
    }
    steps
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = raw.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::FAILURE;
    };
    // The adventure's commands parse their own arguments (adventure-owned, E08 T9b).
    let result = if command == "adventure" {
        h3_cli::adventure::cli::main(rest)
    } else if command == "ai" {
        h3_cli::ai::main(rest)
    } else if command == "rmg" {
        h3_cli::rmg::main(rest)
    } else {
        Args::parse(rest).and_then(|args| match command.as_str() {
            "run" => run(&args),
            "verify" => verify(&args),
            "bench" => bench(&args),
            "bench-computer" => bench_computer(&args),
            _ => Err(format!("unknown command `{command}`\n{USAGE}")),
        })
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
