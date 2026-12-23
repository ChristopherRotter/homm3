//! E30 T4c: how many of the objective generator's maps its gates pass at the first attempt, the second
//! and so on (RMG-AIM-029): the start's, the balance's bounds and the look's limit, each alone and
//! together. Port-only, the SoD format, the packs' whole template table.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example gates -- --rows FILE [--draw 1] [--seeds 1] [--players 2]
//!     [--every 1] [--threads 2]
//! cargo run --release -p h3-pack-rmg --example gates -- --read FILE[,FILE…] [--look 1000]
//!     [--bounds treasure,mines,towns,basics,rush,close,shut]
//! ```
//!
//! `--rows` makes every attempt of a case, by bounds and a limit of 0 that none passes, and adds a line
//! for each to FILE: an attempt's map is the same whatever refused the ones before it, so that
//! `--read` can put any gates before them afterwards. The same command again makes what is missing.
// An adapter's tool: threads, reported numbers in floating point, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, OpenOptions, read_to_string};
use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use h3_content::Ruleset;
use h3_pack_rmg::{DEFAULT_PRESET, ORIGINAL_PACKS, ORIGINAL_PRESETS, compile_with_core, presets};
use h3_rmg::{
    BalanceObjective, Fairness, Generator, NoTrace, Preset, Refusal, RmgRuleset, generate,
};

mod cases;

use cases::{Case, SIZES, WATERS, cases};

const AIMS: usize = BalanceObjective::ALL.len();
const ATTEMPTS: u8 = 4;

struct Args {
    rows: Option<String>,
    read: Vec<String>,
    draw: u64,
    seeds: u64,
    players: Option<u8>,
    every: usize,
    threads: usize,
    look: u32,
    bounds: Vec<u32>,
}

fn args() -> Result<Args, String> {
    let mut out = Args {
        rows: None,
        read: Vec::new(),
        draw: 1,
        seeds: 1,
        players: None,
        every: 1,
        threads: 2,
        look: 1_000,
        bounds: vec![10_000; AIMS],
    };
    let mut given = std::env::args().skip(1);
    while let Some(name) = given.next() {
        let value = given.next().ok_or(format!("{name}: no value"))?;
        let bad = |e| format!("{name} {value}: {e}");
        match name.as_str() {
            "--rows" => out.rows = Some(value),
            "--read" => out.read = value.split(',').map(str::to_owned).collect(),
            "--draw" => out.draw = value.parse().map_err(bad)?,
            "--seeds" => out.seeds = value.parse().map_err(bad)?,
            "--players" => out.players = Some(value.parse().map_err(bad)?),
            "--every" => out.every = value.parse().map_err(bad)?,
            "--threads" => out.threads = value.parse().map_err(bad)?,
            "--look" => out.look = value.parse().map_err(bad)?,
            "--bounds" => {
                let all = value.split(',').map(str::parse).collect::<Result<_, _>>();
                out.bounds = all.map_err(bad)?;
            }
            _ => return Err(format!("unknown argument {name}")),
        }
    }
    if out.rows.is_some() != out.read.is_empty() {
        return Err("either --rows or --read".to_owned());
    }
    if out.seeds == 0 || out.every == 0 || out.threads == 0 || out.bounds.len() != AIMS {
        return Err(format!("at least one seed, step and thread; {AIMS} bounds"));
    }
    Ok(out)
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

/// What each attempt's map got, a column each: `-` without a map or a start, else the look and the
/// scores.
fn row(core: &Ruleset, part: &RmgRuleset, preset: &Preset, case: &Case, seed: u32) -> String {
    let mut settings = case.settings();
    let mut objectives = preset.objectives(core.quirks(), settings.size, settings.two_levels);
    objectives.attempts = ATTEMPTS;
    // What an attempt's first map gets, whatever is tried on its layout.
    (objectives.redraws, objectives.recounts) = (0, 0);
    objectives.look = Some(0);
    objectives.fairness.bounds = [Some(0); AIMS];
    settings.generator = Generator::Objective(objectives);
    let mut of = vec!["-".to_owned(); ATTEMPTS.into()];
    let report = generate(core, part, &settings, seed, &mut NoTrace).ok();
    if let Some(report) = report.and_then(|map| map.finished) {
        let kept = (report.attempt, &report.refusals);
        let thrown = report.thrown.iter().map(|t| (t.number, &t.refusals));
        for (number, refusals) in thrown.chain([kept]) {
            let mut all = [0; 1 + AIMS];
            let whole = refusals.iter().all(|r| match r {
                Refusal::Failed(_) | Refusal::NoStart { .. } => false,
                Refusal::Look { look, .. } => {
                    all[0] = look.score;
                    true
                }
                Refusal::Unfair {
                    objective, score, ..
                } => {
                    all[1 + *objective as usize] = *score;
                    true
                }
            });
            if whole {
                of[usize::from(number)] = all.map(|score| score.to_string()).join(",");
            }
        }
    }
    of.join("\t")
}

fn make(args: &Args, path: &str) -> Result<(), String> {
    let (core, part) =
        compile_with_core(&ORIGINAL_PACKS, "base:faithful").map_err(|e| e.to_string())?;
    let known = presets(&ORIGINAL_PRESETS).map_err(|e| e.to_string())?;
    let preset = known.into_iter().find(|p| p.key == DEFAULT_PRESET);
    let preset = preset.ok_or("no default preset")?;
    let old = read_to_string(path).unwrap_or_default();
    let done: BTreeSet<String> = old
        .lines()
        .map(|l| l.split('\t').take(6).collect::<Vec<_>>().join("\t"))
        .collect();
    let all = cases(&part, args.seeds, args.players);
    let sets = all.chunks(args.seeds as usize).step_by(args.every);
    let todo: Vec<(Case, u32)> = (sets.flatten())
        .map(|c| (*c, c.again(&part, args.draw)))
        .filter(|(c, seed)| !done.contains(&key(c, *seed)))
        .collect();
    let file = OpenOptions::new().create(true).append(true).open(path);
    let file: Mutex<File> = Mutex::new(file.map_err(|e| format!("{path}: {e}"))?);
    let next = AtomicUsize::new(0);
    let worker = || {
        while let Some((case, seed)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
            let row = row(&core, &part, &preset, case, *seed);
            let mut file = file.lock().expect("no panic");
            writeln!(file, "{}\t{row}", key(case, *seed)).map_err(|e| e.to_string())?;
        }
        Ok::<(), String>(())
    };
    thread::scope(|scope| {
        let workers: Vec<_> = (0..args.threads).map(|_| scope.spawn(worker)).collect();
        (workers.into_iter()).try_for_each(|w| w.join().expect("no panic"))
    })?;
    println!("{} cases made, {path}", todo.len());
    Ok(())
}

/// A case's attempts: the look and the scores of each map; none without one.
type Tried = Vec<Option<[u32; 1 + AIMS]>>;

/// The attempts of the cases by what `--read` groups them by.
fn read(paths: &[String]) -> Result<Vec<(Vec<String>, Tried)>, String> {
    let mut out = Vec::new();
    for path in paths {
        let text = read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        for line in text.lines() {
            let c: Vec<String> = line.split('\t').map(str::to_owned).collect();
            let tried: Option<Tried> = (c.iter().skip(6))
                .map(|cell| {
                    if cell == "-" {
                        return Some(None);
                    }
                    let all: Vec<u32> = cell.split(',').map_while(|n| n.parse().ok()).collect();
                    all.try_into().ok().map(Some)
                })
                .collect();
            let tried = tried.ok_or(format!("{path}: `{line}`"))?;
            out.push((c, tried));
        }
    }
    Ok(out)
}

/// The share of the cases whose first map within `bounds` (the look's first) is that of each attempt,
/// those with none; of the maps kept, as `h3_rmg` keeps them, the mean total and look and how many are
/// shut (RMG-AIM-027).
fn rates(of: &[&Tried], bounds: &[u32]) -> String {
    let weights = Fairness::default().weights;
    let mut at = [0usize; ATTEMPTS as usize + 1];
    let (mut total, mut looks, mut kept, mut shut) = (0.0, 0.0, 0usize, 0usize);
    for tried in of {
        let excess = |map: &[u32; 1 + AIMS]| {
            let above = map.iter().zip(bounds).map(|(s, b)| s.saturating_sub(*b));
            above.sum::<u32>()
        };
        let maps = || {
            tried
                .iter()
                .enumerate()
                .filter_map(|(k, m)| Some((k, m.as_ref()?)))
        };
        let passed = maps().find(|(_, m)| excess(m) == 0);
        at[passed.map_or(ATTEMPTS.into(), |p| p.0)] += 1;
        // The first of the least is `min_by_key`'s.
        if let Some((_, map)) = passed.or_else(|| maps().min_by_key(|(_, m)| excess(m))) {
            let sum: u32 = map[1..].iter().zip(weights).map(|(s, w)| s * w).sum();
            total += f64::from(sum) / f64::from(weights.iter().sum::<u32>()) / 100.0;
            looks += f64::from(map[0]);
            shut += usize::from(map[AIMS] > 0);
            kept += 1;
        }
    }
    let share = |n: usize| format!("{:.1} %", 100.0 * n as f64 / of.len().max(1) as f64);
    let made: usize = (1..)
        .zip(&at)
        .map(|(k, n)| n * k.min(ATTEMPTS.into()))
        .sum();
    format!(
        "{} | {:.2} | {:.1} | {:.0} | {shut}",
        at.map(share).join(" | "),
        made as f64 / of.len().max(1) as f64,
        total / kept.max(1) as f64,
        looks / kept.max(1) as f64
    )
}

fn tables(args: &Args, all: &[(Vec<String>, Tried)]) {
    const FREE: u32 = 10_000;
    let open = [FREE; AIMS];
    let gates: [(&str, u32, &[u32]); 4] = [
        ("start", FREE, &open),
        ("start, look", args.look, &open),
        ("start, balance", FREE, &args.bounds),
        ("start, balance, look", args.look, &args.bounds),
    ];
    println!(
        "The first map every gate passes: attempt 1 to {ATTEMPTS}, none. The look's limit {}, the \
         balance's bounds {:?}.",
        args.look, args.bounds
    );
    for (name, column) in [
        ("all", None),
        ("size", Some(0)),
        ("water", Some(2)),
        ("players", Some(3)),
    ] {
        println!(
            "\n| {name} | cases | gates | 1 | 2 | 3 | 4 | none | maps made | balance kept | look kept | shut kept |"
        );
        println!("|---|---:|---|{}", "---:|".repeat(9));
        let mut groups: BTreeMap<(usize, String), Vec<&Tried>> = BTreeMap::new();
        for (key, tried) in all {
            let group = column.map_or("all".to_owned(), |c: usize| key[c].clone());
            // The sizes and the waters in their own order.
            let names = SIZES.map(|s| s.1).into_iter().chain(WATERS.map(|w| w.1));
            let at = names.into_iter().position(|n| n == group).unwrap_or(0);
            groups.entry((at, group)).or_default().push(tried);
        }
        for ((_, group), of) in groups {
            for (gate, look, bounds) in gates {
                let bounds: Vec<u32> = [look].into_iter().chain(bounds.iter().copied()).collect();
                println!(
                    "| {group} | {} | {gate} | {} |",
                    of.len(),
                    rates(&of, &bounds)
                );
            }
        }
    }
}

fn run() -> Result<(), String> {
    let args = args()?;
    match &args.rows {
        Some(path) => make(&args, path),
        None => read(&args.read).map(|all| tables(&args, &all)),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
