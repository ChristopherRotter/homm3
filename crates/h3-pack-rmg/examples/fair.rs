//! E30 T4c: how fair the objective generator's maps are beside the original's (`h3_rmg::BalanceMeasure`,
//! RMG-AIM-020 to -028), how often a player has no start in either, and what the attempts
//! (RMG-AIM-029) do about it. Port-only, the SoD format, the packs' whole template table.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example fair -- --rows FILE [--draw 1] [--seeds 2] [--players 2]
//!     [--every 1] [--profile base:faithful] [--threads 2]
//! cargo run --release -p h3-pack-rmg --example fair -- --read FILE[,FILE…]
//! ```
//!
//! `--rows` makes the maps and adds a line for each to FILE as it is done, so that a run that is stopped
//! costs what it was at; the same command again makes only what is missing. A case (`cases`) is one
//! template with one size, levels, water and players; each of its seeds is a pair of maps, the
//! original's and the default preset's, of the same template, since both draw it alike. `--draw` takes
//! other seeds of the same cases: 0 the surveys' own. `--read` prints the tables.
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
    BalanceMeasure, BalanceObjective, Fairness, GeneratedMap, Generator, NoTrace, Preset, Refusal,
    RmgRuleset, Settings, generate,
};

mod cases;

use cases::{Case, SIZES, WATERS, cases};

const AIMS: usize = BalanceObjective::ALL.len();

/// The generators, as the rows name them.
const MAKERS: [&str; 2] = ["original", "custom"];

struct Args {
    rows: Option<String>,
    read: Vec<String>,
    draw: u64,
    seeds: u64,
    players: Option<u8>,
    every: usize,
    profile: String,
    threads: usize,
}

fn args() -> Result<Args, String> {
    let mut out = Args {
        rows: None,
        read: Vec::new(),
        draw: 1,
        seeds: 2,
        players: None,
        every: 1,
        profile: "base:faithful".to_owned(),
        threads: 2,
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
            "--profile" => out.profile = value,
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

/// What a row says of a map besides its case: `ok` with the kept attempt, the attempts without a start
/// before it, those a step refused, the players without a start (the original's), the total, the
/// scores; or `none` with the error.
fn row(map: Result<GeneratedMap, String>, players: usize) -> String {
    let map = match map {
        Ok(map) => map,
        Err(error) => return format!("none\t{error}"),
    };
    let fairness = Fairness::of(map.settings.size);
    let (measure, attempt, short, failed) = match map.finished {
        Some(report) => {
            let of = |is: fn(&Refusal) -> bool| {
                let all = report.thrown.iter().flat_map(|t| &t.refusals);
                all.filter(|r| is(r)).count()
            };
            let short = of(|r| matches!(r, Refusal::NoStart { .. }));
            let failed = of(|r| matches!(r, Refusal::Failed(_)));
            let balance = report.balance.expect("a map kept is measured");
            (balance.measure, report.attempt, short, failed)
        }
        None => (BalanceMeasure::new(&map, &fairness), 0, 0, 0),
    };
    let missing = players - measure.starts.len();
    let scores: Vec<String> = measure.scores.iter().map(u32::to_string).collect();
    format!(
        "ok\t{attempt}\t{short}\t{failed}\t{missing}\t{}\t{}",
        measure.total(&fairness.weights),
        scores.join("\t")
    )
}

fn maps(core: &Ruleset, part: &RmgRuleset, preset: &Preset, case: &Case, seed: u32) -> [String; 2] {
    let base = case.settings();
    let players = usize::from(base.players + base.computers);
    let custom = Settings {
        generator: Generator::Objective(preset.objectives(
            core.quirks(),
            base.size,
            base.two_levels,
        )),
        ..base
    };
    [base, custom].map(|settings| {
        let map = generate(core, part, &settings, seed, &mut NoTrace);
        row(map.map_err(|e| e.to_string()), players)
    })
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
    let (core, part) =
        compile_with_core(&ORIGINAL_PACKS, &args.profile).map_err(|e| e.to_string())?;
    let known = presets(&ORIGINAL_PRESETS).map_err(|e| e.to_string())?;
    let preset = known.into_iter().find(|p| p.key == DEFAULT_PRESET);
    let preset = preset.ok_or("no default preset")?;
    // The rows there are; a line half written is made again.
    let old = read_to_string(path).unwrap_or_default();
    let mut lines: BTreeMap<String, usize> = BTreeMap::new();
    for line in old.split_inclusive('\n').filter(|l| l.ends_with('\n')) {
        let columns: Vec<&str> = line.split('\t').collect();
        *lines.entry(columns[1..7].join("\t")).or_default() += 1;
    }
    let all = cases(&part, args.seeds, args.players);
    // Every n-th template and settings, all their seeds.
    let sets = all.chunks(args.seeds as usize).step_by(args.every);
    let todo: Vec<(Case, u32)> = sets
        .flatten()
        .map(|c| match args.draw {
            0 => (*c, c.seed),
            k => (*c, c.again(&part, k)),
        })
        .filter(|(c, seed)| lines.get(&key(c, *seed)).copied().unwrap_or(0) < 2)
        .collect();
    let file = OpenOptions::new().create(true).append(true).open(path);
    let file: Mutex<File> = Mutex::new(file.map_err(|e| format!("{path}: {e}"))?);
    let next = AtomicUsize::new(0);
    let written = thread::scope(|scope| {
        let workers: Vec<_> = (0..args.threads)
            .map(|_| {
                scope.spawn(|| {
                    while let Some((case, seed)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let rows = maps(&core, &part, &preset, case, *seed);
                        let key = key(case, *seed);
                        let text: String = (MAKERS.iter().zip(&rows))
                            .map(|(maker, row)| format!("{maker}\t{key}\t{row}\n"))
                            .collect();
                        let mut file = file.lock().expect("no panic");
                        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
                    }
                    Ok::<(), String>(())
                })
            })
            .collect();
        workers
            .into_iter()
            .try_for_each(|w| w.join().expect("no panic"))
    });
    written?;
    println!("{} pairs made, {path}", todo.len());
    Ok(())
}

/// A row read back.
#[derive(Clone)]
struct Row {
    size: usize,
    levels: usize,
    water: usize,
    players: usize,
    template: usize,
    /// The kept attempt; none without a map.
    kept: Option<Kept>,
    error: String,
}

#[derive(Clone)]
struct Kept {
    attempt: usize,
    short: usize,
    failed: usize,
    missing: usize,
    total: f64,
    scores: Vec<f64>,
}

fn read(paths: &[String]) -> Result<Vec<[Row; 2]>, String> {
    let mut pairs: BTreeMap<String, [Option<Row>; 2]> = BTreeMap::new();
    for path in paths {
        let text = read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        for line in text.lines() {
            let c: Vec<&str> = line.split('\t').collect();
            let number = |k: usize| -> Result<usize, String> {
                let value = c.get(k).ok_or(format!("{path}: `{line}`"))?;
                value.parse().map_err(|e| format!("{path}: `{line}`: {e}"))
            };
            let at = |names: &[&str], k: usize| names.iter().position(|n| *n == c[k]).unwrap_or(0);
            let share = |k: usize| number(k).map(|v| v as f64 / 100.0);
            let kept = if c[7] == "ok" {
                Some(Kept {
                    attempt: number(8)?,
                    short: number(9)?,
                    failed: number(10)?,
                    missing: number(11)?,
                    total: share(12)?,
                    scores: (13..13 + AIMS).map(share).collect::<Result<_, _>>()?,
                })
            } else {
                None
            };
            let row = Row {
                size: at(&SIZES.map(|s| s.1), 1),
                levels: number(2)?,
                water: at(&WATERS.map(|w| w.1), 3),
                players: number(4)?,
                template: number(5)?,
                error: if kept.is_none() {
                    c[8].to_owned()
                } else {
                    String::new()
                },
                kept,
            };
            let maker = at(&MAKERS, 0);
            pairs.entry(c[1..7].join("\t")).or_default()[maker] = Some(row);
        }
    }
    let whole = pairs.into_values().filter_map(|[a, b]| Some([a?, b?]));
    Ok(whole.collect())
}

fn mean(of: &[f64]) -> f64 {
    of.iter().sum::<f64>() / of.len().max(1) as f64
}

/// The standard error of `of`'s mean.
fn deviation(of: &[f64]) -> f64 {
    let m = mean(of);
    let n = of.len().max(2) as f64;
    (of.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0) / n).sqrt()
}

/// The pairs grouped by `key`, both maps made and every player of the original's there: the totals,
/// their difference with its standard error, each measure in both.
fn table(first: &str, pairs: &[[Row; 2]], key: impl Fn(&Row) -> (usize, String)) {
    let names = BalanceObjective::ALL.map(BalanceObjective::name);
    println!(
        "\n| {first} | pairs | original | custom | difference | {} |",
        names.join(" | ")
    );
    println!("|---|{}", "---:|".repeat(4 + AIMS));
    let mut groups: BTreeMap<usize, (String, Vec<[&Kept; 2]>)> = BTreeMap::new();
    for [a, b] in pairs {
        let (Some(original), Some(custom)) = (&a.kept, &b.kept) else {
            continue;
        };
        if original.missing > 0 {
            continue;
        }
        let (k, name) = key(a);
        let group = groups.entry(k).or_insert((name, Vec::new()));
        group.1.push([original, custom]);
    }
    for (name, of) in groups.values() {
        let totals = |i: usize| of.iter().map(|p| p[i].total).collect::<Vec<_>>();
        let apart: Vec<f64> = of.iter().map(|p| p[1].total - p[0].total).collect();
        let each: Vec<String> = (0..AIMS)
            .map(|k| {
                let of = |i: usize| mean(&of.iter().map(|p| p[i].scores[k]).collect::<Vec<_>>());
                format!("{:.1} / {:.1}", of(0), of(1))
            })
            .collect();
        println!(
            "| {name} | {} | {:.1} | {:.1} | {:+.1} ± {:.1} | {} |",
            of.len(),
            mean(&totals(0)),
            mean(&totals(1)),
            mean(&apart),
            deviation(&apart),
            each.join(" | ")
        );
    }
}

/// How often a player has no start: on the original's maps, on the custom generator's first attempts,
/// after them all.
fn starts(first: &str, pairs: &[[Row; 2]], key: impl Fn(&Row) -> (usize, String)) {
    println!(
        "\n| {first} | pairs | original: no start | custom: first attempt without a start | a step refused it | made again | the most attempts | no map |"
    );
    println!("|---|{}", "---:|".repeat(7));
    let mut groups: BTreeMap<usize, (String, Vec<&[Row; 2]>)> = BTreeMap::new();
    for pair in pairs {
        let (k, name) = key(&pair[0]);
        groups.entry(k).or_insert((name, Vec::new())).1.push(pair);
    }
    for (name, of) in groups.values() {
        let original = of.iter().filter_map(|p| p[0].kept.as_ref());
        let missing = original.filter(|k| k.missing > 0).count();
        let custom: Vec<&Kept> = of.iter().filter_map(|p| p[1].kept.as_ref()).collect();
        let never = |text: &str| of.iter().filter(|p| p[1].error.starts_with(text)).count();
        let no_start = never("no start");
        let none = of.len() - custom.len();
        let first_short = custom.iter().filter(|k| k.short > 0).count() + no_start;
        let failed = custom.iter().filter(|k| k.failed > 0).count() + none - no_start;
        let again = custom.iter().filter(|k| k.attempt > 0).count();
        let most = custom.iter().map(|k| k.attempt + 1).max().unwrap_or(0);
        println!(
            "| {name} | {} | {missing} | {first_short} | {failed} | {again} | {most} | {none} |",
            of.len()
        );
    }
}

fn tables(pairs: &[[Row; 2]], part: &RmgRuleset) {
    let all = |_: &Row| (0, "all".to_owned());
    let size = |r: &Row| (r.size, SIZES[r.size].1.to_owned());
    let water = |r: &Row| (r.water, WATERS[r.water].1.to_owned());
    let players = |r: &Row| (r.players, r.players.to_string());
    println!("Each measure: original / custom. Per cent, 0 fair.");
    table("all", pairs, all);
    table("water", pairs, water);
    table("size", pairs, size);
    table("levels", pairs, |r| (r.levels, r.levels.to_string()));
    table("players", pairs, players);
    starts("all", pairs, all);
    starts("water", pairs, water);
    starts("size", pairs, size);
    starts("players", pairs, players);
    let short = |p: &&[Row; 2]| {
        let original = p[0].kept.as_ref().is_some_and(|k| k.missing > 0);
        let custom = p[1].kept.as_ref().is_some_and(|k| k.attempt > 0);
        original || custom || p.iter().any(|r| r.kept.is_none())
    };
    let of: Vec<[Row; 2]> = pairs.iter().filter(short).cloned().collect();
    let templates: BTreeSet<usize> = of.iter().map(|p| p[0].template).collect();
    let kept: Vec<[Row; 2]> = pairs
        .iter()
        .filter(|p| templates.contains(&p[0].template))
        .cloned()
        .collect();
    starts("template", &kept, |r| {
        let name = &part.templates()[r.template].name;
        let words: Vec<&str> = name.split_whitespace().collect();
        (
            r.template,
            format!("{} (index {})", words.join(" "), r.template),
        )
    });
    let mut errors: BTreeMap<(usize, &str), usize> = BTreeMap::new();
    for pair in pairs {
        for (maker, row) in pair.iter().enumerate().filter(|(_, r)| r.kept.is_none()) {
            *errors.entry((maker, &row.error)).or_default() += 1;
        }
    }
    println!();
    for ((maker, error), n) in errors {
        println!("{}: {n} without a map: {error}", MAKERS[maker]);
    }
}

fn run() -> Result<(), String> {
    let args = args()?;
    if let Some(path) = &args.rows {
        return make(&args, path);
    }
    let (_, part) = compile_with_core(&ORIGINAL_PACKS, &args.profile).map_err(|e| e.to_string())?;
    tables(&read(&args.read)?, &part);
    Ok(())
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
