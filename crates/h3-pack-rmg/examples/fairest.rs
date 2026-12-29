//! E30 T6: what the objective generator's redraws and recounts win (RMG-AIM-030, -031): the default
//! preset's maps by several numbers of both, of the same cases. Port-only, the SoD format, the packs'
//! whole template table.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example fairest -- --rows FILE [--ways 0+0,0+30,1+30]
//!     [--players 2] [--seeds 1] [--from 0] [--every 1] [--sizes S,M2] [--attempts 4]
//!     [--profile base:faithful] [--threads 2]
//! cargo run --release -p h3-pack-rmg --example fairest -- --read FILE[,FILE…] [--by size|players]
//! ```
//!
//! A way is its redraws, `+`, its recounts, with `@N` behind them N site pairs for the layout, with `*N`
//! at the end N attempts of its own; or a preset, `sod:fair`, as it is. The cases are the lab's by the
//! same options, `--sizes` leaving some of them (`2`: two levels). `--rows` adds a line to FILE for each
//! map as it is done; the same command again makes what is missing. `--read` prints per way the balance
//! by the preset's armies and by others, its scores, the look, the layout's cost, and how the attempts
//! went.
// An adapter's tool: threads, reported numbers in floating point, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{OpenOptions, read_to_string};
use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use h3_content::{Quirks, Ruleset};
use h3_pack_rmg::{DEFAULT_PRESET, ORIGINAL_PACKS, ORIGINAL_PRESETS, compile_with_core, presets};
use h3_rmg::{
    BalanceMeasure, COST_WHOLE, GeneratedMap, Generator, LayoutObjective, LookMeasure, Monster,
    NEVER, NoTrace, Preset, Prize, Redrawn, Refusal, RmgRuleset, Travels, generate,
    guard_creatures,
};

mod cases;

use cases::{Case, SIZES, WATERS, cases};

/// The armies otherwise than the preset has them, in per cent of what they beat.
const ARMIES: [u32; 4] = [70, 85, 120, 140];

struct Args {
    rows: Option<String>,
    read: Vec<String>,
    by: Option<usize>,
    ways: Vec<String>,
    players: Option<u8>,
    seeds: u64,
    from: usize,
    every: usize,
    sizes: Vec<String>,
    attempts: Option<u8>,
    profile: String,
    threads: usize,
}

fn args() -> Result<Args, String> {
    let mut out = Args {
        rows: None,
        read: Vec::new(),
        by: None,
        ways: ["0+0", "0+30", "1+30"].map(str::to_owned).to_vec(),
        players: None,
        seeds: 1,
        from: 0,
        every: 1,
        sizes: Vec::new(),
        attempts: None,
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
            "--by" => {
                let column = ["size", "players"].iter().position(|by| *by == value);
                out.by = Some(1 + column.ok_or(format!("{name}: size or players"))?);
            }
            "--ways" => out.ways = value.split(',').map(str::to_owned).collect(),
            "--players" => out.players = Some(value.parse().map_err(bad)?),
            "--seeds" => out.seeds = value.parse().map_err(bad)?,
            "--from" => out.from = value.parse().map_err(bad)?,
            "--every" => out.every = value.parse().map_err(bad)?,
            "--sizes" => out.sizes = value.split(',').map(str::to_owned).collect(),
            "--attempts" => out.attempts = Some(value.parse().map_err(bad)?),
            "--threads" => out.threads = value.parse().map_err(bad)?,
            "--profile" => out.profile = value,
            _ => return Err(format!("unknown argument {name}")),
        }
    }
    if out.rows.is_some() != out.read.is_empty() {
        return Err("either --rows or --read".to_owned());
    }
    if out.seeds == 0 || out.every == 0 || out.threads == 0 {
        return Err("at least one seed, step and thread".to_owned());
    }
    Ok(out)
}

/// A way's redraws and recounts, its layout's work and its attempts if they are its own.
struct Way {
    redraws: u8,
    recounts: u16,
    work: Option<u64>,
    attempts: Option<u8>,
}

fn way(text: &str) -> Option<Way> {
    let (tries, attempts) = match text.split_once('*') {
        Some((tries, attempts)) => (tries, Some(attempts.parse().ok()?)),
        None => (text, None),
    };
    let (tries, work) = match tries.split_once('@') {
        Some((tries, work)) => (tries, Some(work.parse().ok()?)),
        None => (tries, None),
    };
    let (redraws, recounts) = tries.split_once('+')?;
    Some(Way {
        redraws: redraws.parse().ok()?,
        recounts: recounts.parse().ok()?,
        work,
        attempts,
    })
}

/// A map in a word: its balance, `L` and its look if the look's gate refuses it, `S` without a start,
/// `F` without a map.
fn brief(refusals: &[Refusal], balance: Option<u32>) -> String {
    let mut out = balance.map_or_else(String::new, |b| b.to_string());
    for refusal in refusals {
        match refusal {
            Refusal::Failed(_) => out.push('F'),
            Refusal::NoStart { .. } => out.push('S'),
            Refusal::Unfair { .. } => out.push('U'),
            Refusal::Look { look, .. } => out += &format!("L{}", look.score),
        }
    }
    out
}

/// The balance by other armies, their mean.
fn by_others(map: &GeneratedMap, preset: &Preset) -> f64 {
    let total = |percent: u32| {
        let mut fairness = preset
            .objectives(Quirks::default(), map.settings.size, false)
            .fairness;
        for beats in &mut fairness.pace.beats {
            *beats = *beats * percent / 100;
        }
        let measure = BalanceMeasure::new(map, &fairness);
        f64::from(measure.total(&fairness.weights))
    };
    ARMIES.into_iter().map(total).sum::<f64>() / ARMIES.len() as f64
}

/// What the template promised the zones, as `map` holds it: per zone its towns, its mines, the worth of
/// its treasures; behind them the guards that are none the original gives a guard of their value, all
/// guards, and the places no start reaches, all places.
fn held(map: &GeneratedMap, core: &Ruleset, preset: &Preset) -> String {
    let mut zones = vec![[0i64; 3]; map.zones.len()];
    for town in &map.placed.towns {
        zones[town.zone][0] += 1;
    }
    let fairness = preset
        .objectives(Quirks::default(), map.settings.size, false)
        .fairness;
    let sites = Travels::new(map, &fairness.pace).sites;
    for site in &sites {
        let zone = usize::from(map.cells.cells()[site.cell].zone_byte());
        match (site.prize, zones.get_mut(zone)) {
            (Prize::Mine(_), Some(zone)) => zone[1] += 1,
            (Prize::Treasure(value), Some(zone)) => zone[2] += i64::from(value),
            _ => {}
        }
    }
    let lost = sites.iter().filter(|s| s.times.iter().all(|&t| t == NEVER));
    let creatures = guard_creatures(core);
    let lists = [
        &map.connected.monsters,
        &map.mined.monsters,
        &map.treasured.monsters,
    ];
    let all: Vec<&Monster> = lists.into_iter().flatten().collect();
    let wrong = all.iter().filter(|g| {
        let c = &creatures[map.objects.placed()[g.object].subclass as usize];
        let worth = (g.value + c.ai_value / 2) / c.ai_value;
        let least = c.ai_value * ((c.counts[0] + c.counts[1]) / 2);
        g.value < least || g.value > 100 * c.ai_value || (g.count - worth).abs() > worth / 4
    });
    let zones = zones.iter().map(|[t, m, v]| format!("{t}/{m}/{v}"));
    format!(
        "{} {} {} {} {}",
        zones.collect::<Vec<_>>().join(","),
        wrong.count(),
        all.len(),
        lost.count(),
        sites.len()
    )
}

/// The columns of a map: its balance, by other armies, its seven scores, its look, its layout's cost,
/// the share of its teleports and of its unmade connections, the attempts before it, all maps of its
/// layout, which is kept, the recounts kept, what is held of the template's promises.
fn row(map: &GeneratedMap, core: &Ruleset, part: &RmgRuleset, preset: &Preset) -> Option<String> {
    let (report, layout) = (map.finished.as_ref()?, map.report.as_ref()?);
    let balance = report.balance.as_ref()?;
    let look = part.look()?.score(&LookMeasure::new(map)).score;
    let scores = balance.measure.scores.map(|s| s.to_string()).join(" ");
    let of = |o: LayoutObjective| layout.layout.get(o).score();
    let thrown = report.thrown.iter().map(|t| brief(&t.refusals, None));
    let redraws = report.redraws.iter();
    let redraws = redraws.map(|r: &Redrawn| brief(&r.refusals, r.balance));
    Some(format!(
        "{}\t{:.0}\t{scores}\t{look}\t{}\t{} {}\t{}\t{}\t{}\t{}\t{}",
        balance.total,
        by_others(map, preset),
        layout.cost / (COST_WHOLE / 10_000),
        of(LayoutObjective::Teleports),
        of(LayoutObjective::Unmade),
        thrown.collect::<Vec<_>>().join(","),
        redraws.collect::<Vec<_>>().join(","),
        report.redraw,
        report.recounts,
        held(map, core, preset),
    ))
}

fn make(args: &Args, path: &str) -> Result<(), String> {
    let (core, part): (Ruleset, RmgRuleset) =
        compile_with_core(&ORIGINAL_PACKS, &args.profile).map_err(|e| e.to_string())?;
    let known = presets(&ORIGINAL_PRESETS).map_err(|e| e.to_string())?;
    let preset = known.iter().find(|p| p.key == DEFAULT_PRESET);
    let preset = preset.ok_or("no default preset")?;
    let old = read_to_string(path).unwrap_or_default();
    let done: BTreeSet<(&str, &str)> = (old.lines())
        .filter_map(|l| {
            let mut columns = l.split('\t');
            Some((columns.next()?, columns.nth(3)?))
        })
        .collect();
    let all = cases(&part, args.seeds, args.players);
    let mut todo: Vec<(usize, Case, &str)> = Vec::new();
    for (k, case) in (all.iter().enumerate()).skip(args.from).step_by(args.every) {
        let size = format!("{}{}", SIZES[case.size].1, ["", "2"][case.levels]);
        if !args.sizes.is_empty() && !args.sizes.contains(&size) {
            continue;
        }
        for name in &args.ways {
            if way(name).is_none() && known.iter().all(|p| p.key != *name) {
                return Err(format!("--ways {name}: not redraws+recounts nor a preset"));
            }
            if !done.contains(&(k.to_string().as_str(), name.as_str())) {
                todo.push((k, *case, name));
            }
        }
    }
    let file = OpenOptions::new().create(true).append(true).open(path);
    let file = Mutex::new(file.map_err(|e| format!("{path}: {e}"))?);
    let next = AtomicUsize::new(0);
    let worker = || {
        while let Some((k, case, name)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
            let mut settings = case.settings();
            let of = known.iter().find(|p| p.key == *name).unwrap_or(preset);
            let mut objectives = of.objectives(core.quirks(), settings.size, settings.two_levels);
            if let Some(own) = way(name) {
                (objectives.redraws, objectives.recounts) = (own.redraws, own.recounts);
                objectives.work = own.work.unwrap_or(objectives.work);
                let attempts = own.attempts.or(args.attempts);
                objectives.attempts = attempts.unwrap_or(objectives.attempts);
            }
            settings.generator = Generator::Objective(objectives);
            let map = generate(&core, &part, &settings, case.seed, &mut NoTrace);
            let row = match &map {
                Ok(map) => row(map, &core, &part, preset).unwrap_or_else(|| "-".to_owned()),
                Err(error) => format!("- {error}"),
            };
            let (players, computers) = case.players;
            let mut file = file.lock().expect("no panic");
            writeln!(
                file,
                "{k}\t{}{}\t{}\t{}, {}\t{name}\t{row}",
                SIZES[case.size].1,
                1 + case.levels,
                players + computers,
                part.templates()[case.template].name.replace('\n', " "),
                WATERS[case.water].1,
            )
            .map_err(|e| e.to_string())?;
        }
        Ok::<(), String>(())
    };
    thread::scope(|scope| {
        let workers: Vec<_> = (0..args.threads).map(|_| scope.spawn(worker)).collect();
        (workers.into_iter()).try_for_each(|w| w.join().expect("no panic"))
    })?;
    println!("{} maps made, {path}", todo.len());
    Ok(())
}

/// A way's line of the table over `rows`, a map's columns each.
fn line(rows: &[&Vec<String>]) -> String {
    let made: Vec<&&Vec<String>> = rows.iter().filter(|c| c.len() > 12).collect();
    let maps = made.len().max(1) as f64;
    let number = |text: &str| text.parse::<f64>().unwrap_or(0.0);
    let mean = |k: usize| made.iter().map(|c| number(&c[k])).sum::<f64>() / maps;
    let within = |k: usize, i: usize| {
        let of = |c: &&&Vec<String>| number(c[k].split(' ').nth(i).unwrap_or("0"));
        made.iter().map(of).sum::<f64>() / maps / 100.0
    };
    let mut looks: Vec<f64> = made.iter().map(|c| number(&c[8])).collect();
    looks.sort_by(f64::total_cmp);
    let odd = looks.iter().filter(|&&l| l > 1_000.0).count() as f64;
    let first = |c: &&&Vec<String>| number(c[12].split(['L', 'S', 'F', 'U', ',']).next().unwrap());
    let attempts = made.iter().map(|c| match c[11].as_str() {
        "" => 1.0,
        thrown => 1.0 + thrown.split(',').count() as f64,
    });
    let scores: Vec<String> = (0..7).map(|k| format!("{:.0}", within(7, k))).collect();
    format!(
        "{} | {} | {:.1} | {:.1} | {} | {:.0} | {:.1} | {:.2} | {:.1} {:.1} | {:.2} | {:.1} | {:.1}",
        rows.len(),
        rows.len() - made.len(),
        mean(5) / 100.0,
        mean(6) / 100.0,
        scores.join(" "),
        looks.get(looks.len() / 2).copied().unwrap_or(0.0),
        100.0 * odd / maps,
        mean(9) / 100.0,
        within(10, 0),
        within(10, 1),
        attempts.sum::<f64>() / maps,
        made.iter().map(first).sum::<f64>() / maps / 100.0,
        mean(14),
    )
}

fn read(args: &Args) -> Result<(), String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    for path in &args.read {
        let text = read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let columns = |line: &str| line.split('\t').map(str::to_owned).collect();
        rows.extend(
            text.lines()
                .map(columns)
                .filter(|c: &Vec<String>| c.len() > 5),
        );
    }
    // The cases of every way alone, so that all lines are of the same.
    let ways: BTreeSet<&String> = rows.iter().map(|c| &c[4]).collect();
    let mut of: BTreeMap<(&String, &String), usize> = BTreeMap::new();
    for c in &rows {
        *of.entry((&c[0], &c[2])).or_default() += 1;
    }
    let mut groups: BTreeMap<(String, &String), Vec<&Vec<String>>> = BTreeMap::new();
    for c in rows.iter().filter(|c| of[&(&c[0], &c[2])] >= ways.len()) {
        let group = args.by.map_or("all".to_owned(), |k| c[k].clone());
        groups.entry((group, &c[4])).or_default().push(c);
    }
    println!(
        "| of | way | maps | none | balance % | other armies | treasure mines towns basics rush close \
         shut | look | above 1 000 % | layout's cost | teleports unmade % | attempts | first map | \
         recounts kept |"
    );
    println!("|---|---|{}", "---:|".repeat(12));
    for ((group, name), rows) in groups {
        println!("| {group} | {name} | {} |", line(&rows));
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args = args()?;
    match &args.rows {
        Some(path) => make(&args, path),
        None => read(&args),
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
