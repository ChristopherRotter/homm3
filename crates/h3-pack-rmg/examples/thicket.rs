//! E30 increment 5: what the obstacles' two steps do to the objective generator's maps
//! (`docs/epics/E30-log-thicket.md`): the passages that hold (RMG-AIM-060) and the search over the
//! finished map's obstacles (RMG-AIM-061), beside the redraws and recounts of increment 6. Port-only,
//! the SoD format, the packs' whole template table.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example thicket -- --rows FILE [--sets original,0+0+0,-+-+300]
//!     [--draw 0] [--seeds 1] [--players 2] [--every 60] [--from 0] [--threads 2]
//!     [--preset sod:default] [--profile base:faithful]
//! cargo run --release -p h3-pack-rmg --example thicket -- --read FILE[,FILE…] [--by size|water|players]
//! ```
//!
//! `--rows` makes the maps of every case (`cases`) by each of the sets and adds a line for each to
//! FILE as it is done; the same command again makes only what is missing. A set is `original` or the
//! preset with `REDRAWS+RECOUNTS+MOVES` over its own: `-` the preset's, one number, or eight with `/`
//! between them (S on one level, S on two, M …). With `open:` before it the passages are left to
//! chance. A FILE is of one preset and one rules profile. `--draw` takes other seeds of the same
//! cases: 0 the surveys' own. `--read` prints the tables, of the cases every set made: the balance's
//! total also by armies half and twice as strong as the preset has them, and by the mean of the four
//! others `examples/fairest.rs` asks, each against the first set.
//!
//! With `--features lab` it also says of each map made whose passages do not hold whether every such
//! way is forced.
// An adapter's tool: threads, reported numbers in floating point, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{OpenOptions, read_to_string};
use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use h3_content::Ruleset;
use h3_pack_rmg::{DEFAULT_PRESET, ORIGINAL_PACKS, ORIGINAL_PRESETS, compile_with_core, presets};
use h3_rmg::{
    BalanceMeasure, BalanceObjective, Fairness, FinishedReport, GeneratedMap, Generator,
    LookMeasure, Objectives, PlanMark, Preset, RmgRuleset, Settings, StepState, Trace, Ways,
    generate,
};

mod cases;

use cases::{Case, SIZES, WATERS, cases};

const AIMS: usize = BalanceObjective::ALL.len();
/// A row's first column of the total by other armies: half as strong, twice, the mean of [`ARMIES`].
const OTHERS: usize = 13 + AIMS;
/// The armies otherwise than the preset has them, in per cent of what they beat.
const ARMIES: [u32; 4] = [70, 85, 120, 140];

struct Args {
    rows: Option<String>,
    read: Vec<String>,
    sets: Vec<String>,
    by: String,
    draw: u64,
    seeds: u64,
    players: Option<u8>,
    every: usize,
    from: usize,
    threads: usize,
    preset: String,
    profile: String,
}

fn args() -> Result<Args, String> {
    let list = |s: &str| s.split(',').map(str::to_owned).collect::<Vec<_>>();
    let mut out = Args {
        rows: None,
        read: Vec::new(),
        sets: list("original,0+0+0,-+-+0,-+-+300"),
        by: "size".to_owned(),
        draw: 0,
        seeds: 1,
        players: None,
        every: 1,
        from: 0,
        threads: 2,
        preset: DEFAULT_PRESET.to_owned(),
        profile: "base:faithful".to_owned(),
    };
    let mut given = std::env::args().skip(1);
    while let Some(name) = given.next() {
        let value = given.next().ok_or(format!("{name}: no value"))?;
        let bad = |e| format!("{name} {value}: {e}");
        match name.as_str() {
            "--rows" => out.rows = Some(value),
            "--read" => out.read = list(&value),
            "--sets" => out.sets = list(&value),
            "--by" => out.by = value,
            "--preset" => out.preset = value,
            "--profile" => out.profile = value,
            "--draw" => out.draw = value.parse().map_err(bad)?,
            "--seeds" => out.seeds = value.parse().map_err(bad)?,
            "--players" => out.players = Some(value.parse().map_err(bad)?),
            "--every" => out.every = value.parse().map_err(bad)?,
            "--from" => out.from = value.parse().map_err(bad)?,
            "--threads" => out.threads = value.parse().map_err(bad)?,
            _ => return Err(format!("unknown argument {name}")),
        }
    }
    if out.rows.is_some() != out.read.is_empty() {
        return Err("either --rows or --read".to_owned());
    }
    if out.seeds == 0 || out.every == 0 || out.threads == 0 {
        return Err("at least one seed, one step and one thread".to_owned());
    }
    Ok(out)
}

/// Changes the preset's values `o` of a map of the size `size`, 0 to 7 (S on one level, S on two, M …),
/// as `set` names it.
fn change(o: &mut Objectives, set: &str, size: usize) -> Result<(), String> {
    let tries = set.strip_prefix("open:");
    o.passages_hold &= tries.is_none();
    let bad = || format!("no set `{set}`");
    let tries: Vec<&str> = tries.unwrap_or(set).split('+').collect();
    let [redraws, recounts, moves] = tries[..] else {
        return Err(bad());
    };
    let of = |text: &str, preset: u16| {
        let each: Vec<&str> = text.split('/').collect();
        match (each[0], each.len()) {
            ("-", 1) => Ok(preset),
            (one, 1) => one.parse().map_err(|_| bad()),
            (_, 8) => each[size].parse().map_err(|_| bad()),
            _ => Err(bad()),
        }
    };
    o.redraws = of(redraws, o.redraws.into())?
        .try_into()
        .map_err(|_| bad())?;
    (o.recounts, o.moves) = (of(recounts, o.recounts)?, of(moves, o.moves)?);
    Ok(())
}

/// The plan step 12 leaves of each attempt's every map: the first, then its redraws.
#[derive(Default)]
struct Plan(Vec<Vec<Vec<Option<PlanMark>>>>);

impl Trace for Plan {
    fn draw(&mut self, _: u32, _: u32) {}

    fn attempt_begins(&mut self, _: u8) {
        self.0.push(vec![Vec::new()]);
    }

    fn redraw_begins(&mut self, _: u8) {
        self.0.last_mut().expect("an attempt").push(Vec::new());
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 12 {
            // The original's has no attempts.
            if self.0.is_empty() {
                self.0.push(vec![Vec::new()]);
            }
            let map = self.0.last_mut().and_then(|maps| maps.last_mut());
            *map.expect("one") = state.cells.cells().iter().map(PlanMark::of).collect();
        }
    }
}

/// What a row says of a map besides its case: the kept attempt, the players without a start, the
/// total, the scores, the look, the ways, the cells walled and kept, what the search did, the total by
/// other armies than `own` has.
fn row(part: &RmgRuleset, map: &GeneratedMap, plan: &Plan, own: &Fairness) -> String {
    let fairness = Fairness::default();
    let measure = match map.finished.as_ref().and_then(|r| r.balance.as_ref()) {
        Some(balance) => balance.measure.clone(),
        None => BalanceMeasure::new(map, &fairness),
    };
    let players = usize::from(map.settings.players + map.settings.computers);
    let look = part.look().expect("the packs have one");
    let look = look.score(&LookMeasure::new(map)).score;
    let kept = |r: &FinishedReport| (usize::from(r.attempt), usize::from(r.redraw));
    let (attempt, redraw) = map.finished.as_ref().map_or((0, 0), kept);
    let ways = Ways::of(map, &plan.0[attempt][redraw], true);
    let (walled, kept) = map.thicket.as_ref().map_or((0, 0), |t| (t.walled, t.kept));
    let mut out = vec![
        attempt as u32,
        (players - measure.starts.len()) as u32,
        measure.total(&fairness.weights),
    ];
    out.extend(measure.scores);
    out.extend([look, ways.planned, ways.round, ways.cut, ways.chance]);
    let sought = map
        .thicket
        .as_ref()
        .and_then(|t| t.sought)
        .unwrap_or_default();
    out.extend([
        walled,
        kept,
        sought.taken.into(),
        sought.opened,
        sought.closed,
    ]);
    let total = |percent: u32| {
        let mut fairness = *own;
        for beats in &mut fairness.pace.beats {
            *beats = *beats * percent / 100;
        }
        BalanceMeasure::new(map, &fairness).total(&fairness.weights)
    };
    let four: u32 = ARMIES.into_iter().map(total).sum();
    out.extend([total(50), total(200), four / ARMIES.len() as u32]);
    let out: Vec<String> = out.iter().map(u32::to_string).collect();
    out.join("\t")
}

fn made(
    core: &Ruleset,
    part: &RmgRuleset,
    preset: &Preset,
    (case, seed): (&Case, u32),
    set: &str,
) -> Result<String, String> {
    let mut settings = case.settings();
    let mut o = preset.objectives(core.quirks(), settings.size, settings.two_levels);
    let own = o.fairness;
    if set != "original" {
        change(&mut o, set, 2 * case.size + case.levels)?;
        settings = Settings {
            generator: Generator::Objective(o),
            ..settings
        };
    }
    let mut plan = Plan::default();
    Ok(match generate(core, part, &settings, seed, &mut plan) {
        Ok(map) => {
            #[cfg(feature = "lab")]
            why(&map, &format!("{set}\t{}", key(case, seed)));
            format!("ok\t{}", row(part, &map, &plan, &own))
        }
        Err(error) => format!("none\t{error}"),
    })
}

/// Says of a map with ways kept that lead round a guard whether each is forced: every other way to
/// its place leads round one too. Then the guards walked round for no such reason.
#[cfg(feature = "lab")]
fn why(map: &GeneratedMap, key: &str) {
    let Some((ways, other)) = map.thicket.as_ref().map(|t| &t.round) else {
        return;
    };
    let forced = ways.iter().filter(|way| way.forced).count();
    if !ways.is_empty() || *other > 0 {
        let left = ways.len() - forced;
        println!("why\t{key}\tforced {forced}\tnot shown {left}\tother {other}\t{ways:?}");
    }
}

/// A case's columns.
fn key(case: &Case, seed: u32) -> String {
    let (players, computers) = case.players;
    format!(
        "{}\t{}\t{}\t{}\t{}\t{seed}",
        SIZES[case.size].1,
        1 + case.levels,
        WATERS[case.water].1,
        players + computers,
        case.template
    )
}

fn make(args: &Args, path: &str) -> Result<(), String> {
    let compiled = compile_with_core(&ORIGINAL_PACKS, &args.profile);
    let (core, part) = compiled.map_err(|e| e.to_string())?;
    let known = presets(&ORIGINAL_PRESETS).map_err(|e| e.to_string())?;
    let preset = known.into_iter().find(|p| p.key == args.preset);
    let preset = preset.ok_or(format!("no preset {}", args.preset))?;
    // The rows there are; a line half written is made again.
    let old = read_to_string(path).unwrap_or_default();
    let done: BTreeSet<String> = old
        .split_inclusive('\n')
        .filter(|l| l.ends_with('\n'))
        .map(|l| l.split('\t').take(7).collect::<Vec<_>>().join("\t"))
        .collect();
    let all = cases(&part, args.seeds, args.players);
    let sets = all.chunks(args.seeds as usize);
    let mut todo = Vec::new();
    for case in sets.skip(args.from).step_by(args.every).flatten() {
        let seed = match args.draw {
            0 => case.seed,
            k => case.again(&part, k),
        };
        for set in &args.sets {
            if !done.contains(&format!("{set}\t{}", key(case, seed))) {
                todo.push((case, seed, set));
            }
        }
    }
    let file = OpenOptions::new().create(true).append(true).open(path);
    let file = Mutex::new(file.map_err(|e| format!("{path}: {e}"))?);
    let next = AtomicUsize::new(0);
    thread::scope(|scope| {
        let work = || {
            while let Some((case, seed, set)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                let row = made(&core, &part, &preset, (case, *seed), set)?;
                let text = format!("{set}\t{}\t{row}\n", key(case, *seed));
                let mut file = file.lock().expect("no panic");
                file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
            }
            Ok::<(), String>(())
        };
        let workers: Vec<_> = (0..args.threads).map(|_| scope.spawn(work)).collect();
        let mut ends = workers.into_iter().map(|w| w.join().expect("no panic"));
        ends.try_for_each(|end| end)
    })?;
    println!("{} maps made, {path}", todo.len());
    Ok(())
}

fn mean(of: &[f64]) -> f64 {
    of.iter().sum::<f64>() / of.len().max(1) as f64
}

/// The mean and its standard error.
fn shown(of: &[f64]) -> String {
    let (m, n) = (mean(of), of.len().max(2) as f64);
    let spread: f64 = of.iter().map(|x| (x - m) * (x - m)).sum();
    format!("{m:+.2} ± {:.2}", (spread / (n - 1.0) / n).sqrt())
}

/// A case's numbers by its set.
type Rows = BTreeMap<String, BTreeMap<String, Vec<f64>>>;

fn table(first: &str, sets: &[String], rows: &Rows, group: impl Fn(&str) -> Option<String>) {
    let names = BalanceObjective::ALL.map(BalanceObjective::name);
    println!(
        "\n| {first} | set | maps | total | against {} | {} | half the armies | twice | others | look, median | above 1,000 | maps with a way round | ways round | cut | walled | kept | moves | opened | closed |",
        sets[0],
        names.join(" | ")
    );
    println!("|---|---|{}", "---:|".repeat(16 + AIMS));
    let mut groups: BTreeMap<String, Vec<&BTreeMap<String, Vec<f64>>>> = BTreeMap::new();
    for (key, of) in rows {
        // Every player asked for has a start on all of them.
        let whole = |s| of.get(s).is_some_and(|r: &Vec<f64>| r[1] == 0.0);
        if let (true, Some(name)) = (sets.iter().all(whole), group(key)) {
            groups.entry(name).or_default().push(of);
        }
    }
    for (name, of) in &groups {
        for set in sets {
            // A row made before the search has no columns of it.
            let at = |r: &BTreeMap<String, Vec<f64>>, k: usize| r[set].get(k).copied();
            let column =
                |k: usize| (of.iter().map(|r| at(r, k).unwrap_or(0.0))).collect::<Vec<f64>>();
            let hundredth = |k: usize| column(k).iter().map(|v| v / 100.0).collect::<Vec<_>>();
            let apart = |k: usize| {
                let each = of
                    .iter()
                    .filter_map(|r| Some((at(r, k)?, r[&sets[0]].get(k)?)));
                shown(
                    &each
                        .map(|(v, first)| (v - first) / 100.0)
                        .collect::<Vec<_>>(),
                )
            };
            let by_others: Vec<String> = (OTHERS..OTHERS + 3)
                .map(|k| format!("{:.2} ({})", mean(&hundredth(k)), apart(k)))
                .collect();
            let each: Vec<String> = (0..AIMS)
                .map(|k| format!("{:.1}", mean(&hundredth(3 + k))))
                .collect();
            let look = 3 + AIMS;
            let mut looks = column(look);
            looks.sort_by(f64::total_cmp);
            let share = |of: &[f64], is: fn(f64) -> bool| {
                let some = of.iter().filter(|&&v| is(v)).count();
                format!("{:.1} %", 100.0 * some as f64 / of.len() as f64)
            };
            // Of the ways the plan has: the mean of the maps' shares.
            let part = |k: usize| {
                let each = of.iter().map(|r| {
                    let r = &r[set];
                    100.0 * r[look + k] / r[look + 1].max(1.0)
                });
                format!("{:.2} %", mean(&each.collect::<Vec<_>>()))
            };
            println!(
                "| {name} | {set} | {} | {:.2} | {} | {} | {} | {:.0} | {} | {} | {} | {} | {:.1} | {:.2} | {:.1} | {:.1} | {:.1} |",
                of.len(),
                mean(&hundredth(2)),
                apart(2),
                each.join(" | "),
                by_others.join(" | "),
                looks[looks.len() / 2],
                share(&looks, |v| v > 1_000.0),
                share(&column(look + 2), |v| v > 0.0),
                part(2),
                part(3),
                mean(&column(look + 5)),
                mean(&column(look + 6)),
                mean(&column(look + 7)),
                mean(&column(look + 8)),
                mean(&column(look + 9)),
            );
        }
    }
}

fn read(args: &Args) -> Result<(), String> {
    let mut rows = Rows::new();
    for path in &args.read {
        let text = read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            let of = rows.entry(c[1..7].join("\t")).or_default();
            if c[7] == "ok" {
                let numbers = c[8..].iter().map(|v| v.parse::<f64>());
                let numbers: Result<Vec<f64>, _> = numbers.collect();
                let numbers = numbers.map_err(|e| format!("{path}: `{line}`: {e}"))?;
                of.insert(c[0].to_owned(), numbers);
            } else {
                println!("{}: {}", c[..7].join(" "), c[8]);
            }
        }
    }
    let place = ["size", "levels", "water", "players"];
    let k = place.iter().position(|p| *p == args.by);
    let k = k.ok_or(format!("--by {}", args.by))?;
    table(&args.by, &args.sets, &rows, |key| {
        let c: Vec<&str> = key.split('\t').collect();
        let at = SIZES.iter().position(|s| s.1 == c[0]).unwrap_or(0);
        Some(match k {
            0 => format!("{at} {}{}", c[0], if c[1] == "2" { "2" } else { "" }),
            _ => c[k].to_owned(),
        })
    });
    table("all", &args.sets, &rows, |_| Some("all".to_owned()));
    Ok(())
}

fn main() -> ExitCode {
    let done = args().and_then(|args| match &args.rows {
        Some(path) => make(&args, path),
        None => read(&args),
    });
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("thicket: {error}");
            ExitCode::FAILURE
        }
    }
}
