//! E30 increment 4's baseline: phase 2's strategic balance (`h3_rmg::BalanceMeasure`, RMG-AIM-020
//! to -028) on the original's own finished maps, what of it is the template's and what the seed's
//! luck, and what a choice among several maps buys. Port-only, `base:faithful`, the SoD format,
//! the packs' whole template table.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example balance -- [--seeds 8] [--players 2] [--every 1]
//! ```
//!
//! A *set* is one template with one size, levels, water and players: `--seeds` maps, every one of
//! the template's own draw, so that they differ by their luck alone. One set per template × size
//! × levels × water that keeps it (`--every` n: each n-th of them), with `--players` players or,
//! without it, a count of 2 to 8 the template is kept for, in turn from set to set. It prints the
//! tables of `docs/rules/surveys/E30-balance.md` and, apart, what a measure costs. The cases depend on their index alone; the
//! threads only share them out.
// An adapter's tool: threads, reported numbers in floating point, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Instant;

use h3_content::Ruleset;
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{
    BalanceMeasure, BalanceObjective, Fairness, GeneratedMap, NEVER, NoTrace, Pace, Prize,
    RmgRuleset, StartMeasure, Travels, generate,
};

mod cases;

use cases::{Case, SIZES, WATERS, cases, mix, shared_out};

const AIMS: usize = BalanceObjective::ALL.len();

/// The objectives that compare the starts, the first of them all.
const COMPARED: usize = 5;

/// The candidates looked at beside the objectives, for the table of what moves together.
const CANDIDATES: [&str; 9] = [
    "treasure, 1 week",
    "treasure, 2 weeks",
    "mines, 1 week",
    "mines, 2 weeks",
    "land first reached",
    "land in reach",
    "own zone's treasure",
    "own zone's land",
    "breakout",
];

/// The judges beside the proposed one: what of the verdict hangs on a guess.
const JUDGES: [&str; 6] = [
    "armies half as strong",
    "armies twice as strong",
    "horizon 2 weeks",
    "horizon 8 weeks",
    "contest half a day",
    "contest 3 days",
];

/// The bit of a cell no object blocks (`Cell::tile_data`) and the first land type no hero walks.
const FREE: u32 = 1 << 25;
const WATER: u32 = 8;

fn judge(k: usize) -> Fairness {
    let mut f = Fairness::default();
    match k {
        0 => f.pace.beats = f.pace.beats.map(|b| b / 2),
        1 => f.pace.beats = f.pace.beats.map(|b| b * 2),
        2 => f.horizon = 14,
        3 => f.horizon = 56,
        4 => {
            // Half a day: the measure's days of half the points, twice as many of them but for
            // the contest's. Of travels already flooded, whose prices the day does not touch.
            f.pace.day /= 2;
            f.horizon *= 2;
            f.basics *= 2;
            f.apart *= 2;
        }
        _ => f.contest = 3,
    }
    f
}

/// A map measured.
struct Map {
    set: usize,
    case: Case,
    name: String,
    measure: BalanceMeasure,
    total: f64,
    candidates: [f64; CANDIDATES.len()],
    judges: [f64; JUDGES.len()],
    /// The total and `shut` when no boat sails.
    ashore: [f64; 2],
    /// The total with the starts in two teams by turns, from four starts on.
    allied: Option<f64>,
    /// The mines, treasures and towns no start ever visits, and all of them.
    lost: [usize; 2],
    /// The days to the nearest enemy's town, and to the later start's first wood and ore; none
    /// where there is no way.
    days: [Option<f64>; 2],
    /// The players asked for that have no start.
    missing: usize,
    /// The seconds the generation took, and one measure.
    seconds: [f64; 2],
}

fn percent(score: u32) -> f64 {
    f64::from(score) / 100.0
}

fn score(map: &GeneratedMap, fairness: &Fairness) -> (Travels, BalanceMeasure, f64) {
    let travels = Travels::new(map, &fairness.pace);
    let measure = BalanceMeasure::of(&travels, fairness);
    let total = percent(measure.total(&fairness.weights));
    (travels, measure, total)
}

/// 1 − the least / the greatest, in per cent.
fn error(of: &[f64]) -> f64 {
    let most = of.iter().copied().fold(0.0, f64::max);
    let least = of.iter().copied().fold(f64::INFINITY, f64::min);
    if most > 0.0 {
        100.0 * (1.0 - least / most)
    } else {
        0.0
    }
}

/// The candidates' imbalance on `map`.
fn candidates(map: &GeneratedMap, travels: &Travels) -> [f64; CANDIDATES.len()] {
    let fair = Fairness::default();
    let week = 7 * fair.pace.day;
    let within = |horizon: u32| BalanceMeasure::of(travels, &Fairness { horizon, ..fair });
    let (one, two) = (within(7), within(14));
    let cells = map.cells.cells();
    let walked = |i: usize| cells[i].tile_data & FREE != 0 && cells[i].land() < WATER;
    let starts = travels.starts.len();
    let mut first = vec![0.0; starts];
    for i in (0..cells.len()).filter(|&i| walked(i)) {
        let soonest = travels.times.iter().map(|t| t[i]).min().unwrap_or(NEVER);
        if soonest < 4 * week {
            let firsts = travels.times.iter().filter(|t| t[i] == soonest).count();
            for (sum, times) in first.iter_mut().zip(&travels.times) {
                *sum += f64::from(u8::from(times[i] == soonest)) / firsts as f64;
            }
        }
    }
    let per = |what: &dyn Fn(usize) -> f64| error(&(0..starts).map(what).collect::<Vec<_>>());
    let zone = |k: usize| travels.starts[k].zone;
    let land = |k: usize, own: bool, reached: u32| {
        (0..cells.len())
            .filter(|&i| walked(i) && travels.times[k][i] <= reached)
            .filter(|&i| !own || cells[i].zone_byte() == zone(k))
            .count() as f64
    };
    [
        percent(one.scores[0]),
        percent(two.scores[0]),
        percent(one.scores[1]),
        percent(two.scores[1]),
        error(&first),
        per(&|k| land(k, false, 2 * week)),
        per(&|k| {
            let own = travels.sites.iter();
            let own = own.filter(|s| cells[s.cell].zone_byte() == zone(k));
            own.map(|s| match s.prize {
                Prize::Treasure(value) => f64::from(value),
                _ => 0.0,
            })
            .sum()
        }),
        per(&|k| land(k, true, NEVER)),
        per(&|k| {
            let out = (0..cells.len())
                .filter(|&i| walked(i) && cells[i].zone_byte() != zone(k))
                .map(|i| travels.times[k][i])
                .min();
            f64::from(out.unwrap_or(NEVER).min(4 * week))
        }),
    ]
}

fn measure(core: &Ruleset, part: &RmgRuleset, set: usize, case: &Case) -> Result<Map, String> {
    let clock = Instant::now();
    let map = generate(core, part, &case.settings(), case.seed, &mut NoTrace)
        .map_err(|e| format!("{e}"))?;
    let generated = clock.elapsed().as_secs_f64();
    assert_eq!(map.template.index, case.template, "the template sought");
    let fair = Fairness::default();
    let clock = Instant::now();
    let (travels, measure, total) = score(&map, &fair);
    let seconds = [generated, clock.elapsed().as_secs_f64()];
    let judges = std::array::from_fn(|k| match k {
        0 | 1 => score(&map, &judge(k)).2,
        k => percent(BalanceMeasure::of(&travels, &judge(k)).total(&fair.weights)),
    });
    let dry = Fairness {
        pace: Pace {
            boats: false,
            ..fair.pace
        },
        ..fair
    };
    let (_, ashore, ashore_total) = score(&map, &dry);
    let allied = (travels.starts.len() >= 4).then(|| {
        let mut allied = travels.clone();
        for (k, s) in allied.starts.iter_mut().enumerate() {
            s.side = k % 2;
        }
        percent(BalanceMeasure::of(&allied, &fair).total(&fair.weights))
    });
    let days = |time: u32| (time != NEVER).then(|| f64::from(time) / f64::from(fair.pace.day));
    let starts = 0..travels.starts.len();
    let nearest = starts.clone().map(|k| travels.enemy(k)).min();
    let mine = |k: usize, kind: u32| {
        let mines = travels
            .sites
            .iter()
            .filter(|s| s.prize == Prize::Mine(kind));
        mines.map(|s| s.times[k]).min().unwrap_or(NEVER)
    };
    let basics = starts.map(|k| mine(k, 0).max(mine(k, 2))).max();
    let never = travels.sites.iter();
    let never = never.filter(|s| s.times.iter().all(|&t| t == NEVER));
    Ok(Map {
        set,
        case: *case,
        name: map
            .template_name
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        total,
        candidates: candidates(&map, &travels),
        judges,
        ashore: [ashore_total, percent(ashore.get(BalanceObjective::Shut))],
        allied,
        lost: [never.count(), travels.sites.len()],
        days: [nearest, basics].map(|t| days(t.unwrap_or(NEVER))),
        missing: travels.players - travels.starts.len(),
        seconds,
        measure,
    })
}

fn mean(of: impl IntoIterator<Item = f64>) -> f64 {
    let (sum, n) = of
        .into_iter()
        .fold((0.0, 0u32), |(sum, n), x| (sum + x, n + 1));
    sum / f64::from(n.max(1))
}

/// The `share` quantile.
fn quantile(of: &[f64], share: f64) -> f64 {
    let mut sorted = of.to_vec();
    sorted.sort_by(f64::total_cmp);
    let at = share * (sorted.len().max(1) - 1) as f64;
    sorted.get(at.round() as usize).copied().unwrap_or(0.0)
}

/// Each number's rank, equal ones their mean.
fn ranks(of: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..of.len()).collect();
    order.sort_by(|&a, &b| of[a].total_cmp(&of[b]).then(a.cmp(&b)));
    let mut out = vec![0.0; of.len()];
    let mut i = 0;
    while i < order.len() {
        let same = order[i..].iter().take_while(|&&k| of[k] == of[order[i]]);
        let n = same.count();
        for &k in &order[i..i + n] {
            out[k] = i as f64 + (n - 1) as f64 / 2.0;
        }
        i += n;
    }
    out
}

/// Spearman's rank correlation.
fn together(a: &[f64], b: &[f64]) -> f64 {
    let (a, b) = (ranks(a), ranks(b));
    let (ma, mb) = (mean(a.iter().copied()), mean(b.iter().copied()));
    let sum = |f: &dyn Fn(f64, f64) -> f64| -> f64 {
        a.iter().zip(&b).map(|(&x, &y)| f(x - ma, y - mb)).sum()
    };
    let spread = (sum(&|x, _| x * x) * sum(&|_, y| y * y)).sqrt();
    if spread > 0.0 {
        sum(&|x, y| x * y) / spread
    } else {
        0.0
    }
}

fn amount(s: &StartMeasure, objective: usize) -> f64 {
    [s.treasure, s.mines, s.towns, s.basics, s.enemy][objective] as f64
}

/// How unequal a set's start zones are on average over its maps in `objective`, in per cent, and
/// how unequal they would be if only luck told them apart: the same with each map's starts
/// shuffled, the mean of `SHUFFLES`. None when the maps do not have the same start zones.
fn nature(maps: &[&Map], objective: usize) -> Option<[f64; 2]> {
    const SHUFFLES: u64 = 64;
    let zones = |m: &Map| {
        let mut zones: Vec<u8> = m.measure.starts.iter().map(|s| s.start.zone).collect();
        zones.sort_unstable();
        zones
    };
    let all = zones(maps.first()?);
    if maps.iter().any(|m| zones(m) != all) {
        return None;
    }
    // Per map each zone's share.
    let shares: Vec<Vec<f64>> = maps
        .iter()
        .map(|m| {
            let of = |zone: &u8| {
                let start = m.measure.starts.iter().find(|s| s.start.zone == *zone);
                start.map_or(0.0, |s| amount(s, objective))
            };
            let amounts: Vec<f64> = all.iter().map(of).collect();
            let sum: f64 = amounts.iter().sum();
            amounts.iter().map(|a| a / sum.max(1.0)).collect()
        })
        .collect();
    let unequal = |shuffle: Option<u64>| {
        let mut means = vec![0.0; all.len()];
        for (k, map) in shares.iter().enumerate() {
            let mut order: Vec<usize> = (0..map.len()).collect();
            if let Some(s) = shuffle {
                order.sort_by_key(|&i| (mix(s << 32 | (k as u64) << 8 | i as u64), i));
            }
            for (sum, &i) in means.iter_mut().zip(&order) {
                *sum += map[i];
            }
        }
        error(&means)
    };
    let luck = mean((0..SHUFFLES).map(|s| unequal(Some(s))));
    Some([unequal(None), luck])
}

/// The rows of `maps` grouped by `key`: the maps, the total with its 10th and 90th percentile,
/// each objective's mean.
fn scores<K: Ord>(first: &str, maps: &[&Map], key: impl Fn(&Map) -> (K, String)) {
    let names: Vec<&str> = BalanceObjective::ALL.map(BalanceObjective::name).to_vec();
    println!(
        "\n| {first} | maps | total | p10 | p90 | {} |",
        names.join(" | ")
    );
    println!("|---|{}", "---:|".repeat(AIMS + 4));
    let mut groups: BTreeMap<K, (String, Vec<&Map>)> = BTreeMap::new();
    for &m in maps {
        let (k, name) = key(m);
        groups.entry(k).or_insert((name, Vec::new())).1.push(m);
    }
    for (name, of) in groups.values() {
        let totals: Vec<f64> = of.iter().map(|m| m.total).collect();
        let means: Vec<String> = (0..AIMS)
            .map(|k| {
                format!(
                    "{:.0}",
                    mean(of.iter().map(|m| percent(m.measure.scores[k])))
                )
            })
            .collect();
        println!(
            "| {name} | {} | {:.1} | {:.0} | {:.0} | {} |",
            of.len(),
            mean(totals.iter().copied()),
            quantile(&totals, 0.1),
            quantile(&totals, 0.9),
            means.join(" | ")
        );
    }
}

/// The index of the least of `of`, the first of equals.
fn least(of: impl Iterator<Item = f64>) -> usize {
    let mut best = (0, f64::INFINITY);
    for (k, x) in of.enumerate() {
        if x < best.1 {
            best = (k, x);
        }
    }
    best.0
}

fn templates(sets: &[Vec<&Map>]) {
    println!(
        "\n| template | sets | by nature | mean | best of the set | treasure | mines | towns | basics | rush | shut |"
    );
    println!("|---|{}", "---:|".repeat(10));
    let weights = Fairness::default().weights;
    let mut groups: BTreeMap<usize, Vec<&Vec<&Map>>> = BTreeMap::new();
    for set in sets {
        groups.entry(set[0].case.template).or_default().push(set);
    }
    let mut rows: Vec<(f64, String)> = Vec::new();
    for of in groups.values() {
        let all = mean(of.iter().flat_map(|s| s.iter().map(|m| m.total)));
        let best = mean(
            of.iter()
                .map(|s| s.iter().map(|m| m.total).fold(100.0, f64::min)),
        );
        let maps = of.iter().flat_map(|s| s.iter());
        let shut = mean(maps.map(|m| percent(m.measure.get(BalanceObjective::Shut))));
        // What is left of the zones' inequality past luck's, by the objectives' weights.
        let (mut beyond, mut weight) = (0.0, 0.0);
        let excess: Vec<String> = (0..COMPARED)
            .map(|k| {
                let natures: Vec<[f64; 2]> = of.iter().filter_map(|s| nature(s, k)).collect();
                if !natures.is_empty() {
                    let by = f64::from(weights[k]);
                    beyond += by * mean(natures.iter().map(|n| n[0] - n[1]));
                    weight += by;
                }
                let of = |i: usize| mean(natures.iter().map(|n| n[i]));
                match natures.len() {
                    0 => "–".to_owned(),
                    _ => format!("{:.0} / {:.0}", of(0), of(1)),
                }
            })
            .collect();
        let beyond = beyond / f64::max(weight, 1.0);
        let by_nature = match weight {
            0.0 => "–".to_owned(),
            _ => format!("{beyond:.1}"),
        };
        rows.push((
            -beyond,
            format!(
                "| {} | {} | {by_nature} | {all:.1} | {best:.1} | {} | {shut:.0} |",
                of[0][0].name,
                of.len(),
                excess.join(" | ")
            ),
        ));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    for (_, row) in rows {
        println!("{row}");
    }
}

fn correlations(maps: &[&Map]) {
    let mut columns: Vec<(&str, Vec<f64>)> = (0..COMPARED)
        .map(|k| {
            let of = maps.iter().map(|m| percent(m.measure.scores[k]));
            (BalanceObjective::ALL[k].name(), of.collect())
        })
        .collect();
    let kept = columns.clone();
    for (k, &name) in CANDIDATES.iter().enumerate() {
        columns.push((name, maps.iter().map(|m| m.candidates[k]).collect()));
    }
    let names: Vec<&str> = kept.iter().map(|c| c.0).collect();
    println!("\n| | mean | {} |", names.join(" | "));
    println!("|---|{}", "---:|".repeat(kept.len() + 1));
    for (name, a) in &columns {
        let row: Vec<String> = kept
            .iter()
            .map(|(_, b)| format!("{:.2}", together(a, b)))
            .collect();
        let average = mean(a.iter().copied());
        println!("| {name} | {average:.0} | {} |", row.join(" | "));
    }
}

/// What the best of a set's first `k` maps is worth.
fn choices(sets: &[Vec<&Map>], seeds: usize) {
    let names: Vec<&str> = BalanceObjective::ALL.map(BalanceObjective::name).to_vec();
    println!("\n| the best of | total | {} |", names.join(" | "));
    println!("|---|{}", "---:|".repeat(AIMS + 1));
    for k in [1, 2, 4, 8, 16, 32].into_iter().filter(|&k| k <= seeds) {
        // Every run of k maps of the set, so that each map counts as often.
        let picked: Vec<&Map> = sets
            .iter()
            .flat_map(|s| s.chunks(k))
            .map(|of| of[least(of.iter().map(|m| m.total))])
            .collect();
        let row: Vec<String> = (0..AIMS)
            .map(|o| {
                let of = picked.iter().map(|m| percent(m.measure.scores[o]));
                format!("{:.1}", mean(of))
            })
            .collect();
        let total = mean(picked.iter().map(|m| m.total));
        println!("| {k} | {total:.1} | {} |", row.join(" | "));
    }
}

fn sensitivity(maps: &[&Map], sets: &[Vec<&Map>]) {
    println!(
        "\n| judge | mean | rank correlation | the default's best of the set | its own best |"
    );
    println!("|---|---:|---:|---:|---:|");
    let totals: Vec<f64> = maps.iter().map(|m| m.total).collect();
    for (k, name) in JUDGES.iter().enumerate() {
        let theirs: Vec<f64> = maps.iter().map(|m| m.judges[k]).collect();
        let chosen = |by: &dyn Fn(&Map) -> f64| {
            mean(
                sets.iter()
                    .map(|s| s[least(s.iter().map(|m| by(m)))].judges[k]),
            )
        };
        println!(
            "| {name} | {:.1} | {:.2} | {:.1} | {:.1} |",
            mean(theirs.iter().copied()),
            together(&totals, &theirs),
            chosen(&|m| m.total),
            chosen(&|m| m.judges[k])
        );
    }
}

/// How much of each score's variance lies between the sets (the template, its settings, the
/// players), how much between the seeds of one.
fn variances(sets: &[Vec<&Map>]) {
    println!("\n| | mean | sd between sets | sd within a set | the seed's share of the variance |");
    println!("|---|---:|---:|---:|---:|");
    let row = |name: &str, of: &dyn Fn(&Map) -> f64| {
        let square = |x: f64| x * x;
        let average = |s: &Vec<&Map>| mean(s.iter().map(|m| of(m)));
        let all = mean(sets.iter().map(average));
        let within = mean(sets.iter().map(|s| {
            let own = average(s);
            let n = s.len() as f64;
            s.iter().map(|m| square(of(m) - own)).sum::<f64>() / (n - 1.0).max(1.0)
        }));
        // The means' own spread holds a part of the luck.
        let n = sets.first().map_or(1, Vec::len) as f64;
        let means = mean(sets.iter().map(|s| square(average(s) - all)));
        let between = (means - within / n).max(0.0);
        println!(
            "| {name} | {all:.1} | {:.1} | {:.1} | {:.0} % |",
            between.sqrt(),
            within.sqrt(),
            100.0 * within / (within + between).max(f64::MIN_POSITIVE)
        );
    };
    row("total", &|m| m.total);
    for objective in BalanceObjective::ALL {
        row(objective.name(), &|m| percent(m.measure.get(objective)));
    }
}

/// The plain times behind the scores, in days.
fn days(maps: &[&Map]) {
    println!(
        "\n| size | nearest enemies: median | p10 | p90 | no way | last start's wood and ore: median | p90 | no way |"
    );
    println!("|---|{}", "---:|".repeat(7));
    for (size, (_, name)) in SIZES.iter().enumerate() {
        let of: Vec<&&Map> = maps.iter().filter(|m| m.case.size == size).collect();
        let column = |k: usize| {
            let known: Vec<f64> = of.iter().filter_map(|m| m.days[k]).collect();
            let none = 100.0 * (of.len() - known.len()) as f64 / of.len().max(1) as f64;
            (known, none)
        };
        let ((enemies, none), (basics, without)) = (column(0), column(1));
        println!(
            "| {name} | {:.1} | {:.1} | {:.1} | {none:.1} % | {:.1} | {:.1} | {without:.1} % |",
            quantile(&enemies, 0.5),
            quantile(&enemies, 0.1),
            quantile(&enemies, 0.9),
            quantile(&basics, 0.5),
            quantile(&basics, 0.9),
        );
    }
}

fn water(maps: &[&Map]) {
    println!(
        "\n| water | maps | total | without boats | shut | shut without boats | places nobody reaches |"
    );
    println!("|---|{}", "---:|".repeat(6));
    for (w, (_, name)) in WATERS.iter().enumerate() {
        let of: Vec<&&Map> = maps.iter().filter(|m| m.case.water == w).collect();
        let [lost, all] = [0, 1].map(|i| of.iter().map(|m| m.lost[i]).sum::<usize>());
        println!(
            "| {name} | {} | {:.1} | {:.1} | {:.1} | {:.1} | {:.2} % |",
            of.len(),
            mean(of.iter().map(|m| m.total)),
            mean(of.iter().map(|m| m.ashore[0])),
            mean(of.iter().map(|m| percent(m.measure.scores[AIMS - 1]))),
            mean(of.iter().map(|m| m.ashore[1])),
            100.0 * lost as f64 / all.max(1) as f64
        );
    }
}

struct Args {
    seeds: u64,
    players: Option<u8>,
    every: usize,
}

fn args() -> Result<Args, String> {
    let mut out = Args {
        seeds: 8,
        players: None,
        every: 1,
    };
    let mut given = std::env::args().skip(1);
    while let Some(name) = given.next() {
        let value = given.next().ok_or(format!("{name}: no value"))?;
        let bad = |e| format!("{name} {value}: {e}");
        match name.as_str() {
            "--seeds" => out.seeds = value.parse().map_err(bad)?,
            "--players" => out.players = Some(value.parse().map_err(bad)?),
            "--every" => out.every = value.parse().map_err(bad)?,
            _ => return Err(format!("unknown argument {name}")),
        }
    }
    if out.seeds == 0 || out.every == 0 {
        return Err("at least one seed and one step".to_owned());
    }
    Ok(out)
}

/// The sets: one case per template and settings, the player counts in turn.
fn sets(part: &RmgRuleset, args: &Args) -> Vec<(usize, Case)> {
    const COUNTS: u64 = 7;
    let all = cases(part, COUNTS, args.players);
    let first = all.chunks(COUNTS as usize).enumerate().step_by(args.every);
    first
        .flat_map(|(set, of)| {
            let case = of[set % of.len()];
            (0..args.seeds).map(move |k| {
                let seed = case.again(part, k);
                (set, Case { seed, ..case })
            })
        })
        .collect()
}

fn main() -> ExitCode {
    let args = match args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let (core, part) = compile_with_core(&ORIGINAL_PACKS, "base:faithful").expect("the packs");
    let cases = sets(&part, &args);
    let results = shared_out(&cases, |(set, case)| measure(&core, &part, *set, case));
    let mut refused: BTreeMap<String, u32> = BTreeMap::new();
    let mut maps: Vec<Map> = Vec::new();
    for result in results {
        match result {
            Ok(map) => maps.push(map),
            Err(e) => *refused.entry(e).or_default() += 1,
        }
    }
    let maps: Vec<&Map> = maps.iter().collect();
    let mut groups: BTreeMap<usize, Vec<&Map>> = BTreeMap::new();
    for &m in &maps {
        groups.entry(m.set).or_default().push(m);
    }
    // A set with a refused map is left out where sets are compared.
    let whole: Vec<Vec<&Map>> = groups
        .into_values()
        .filter(|s| s.len() as u64 == args.seeds)
        .collect();
    println!(
        "{} maps, {} whole sets of {}",
        maps.len(),
        whole.len(),
        args.seeds
    );
    for (e, n) in &refused {
        println!("refused: {n} × {e}");
    }
    println!("\n## By players");
    scores("players", &maps, |m| {
        let n = m.measure.starts.len();
        (n, format!("{n}"))
    });
    println!("\n## By size");
    scores("size", &maps, |m| {
        (m.case.size, SIZES[m.case.size].1.to_owned())
    });
    println!("\n## By water and levels");
    scores("water, levels", &maps, |m| {
        let (w, l) = (m.case.water, m.case.levels);
        ((w, l), format!("{}, {}", WATERS[w].1, l + 1))
    });
    println!("\n## By template: the zones' mean inequality over a set / what luck alone gives");
    templates(&whole);
    println!("\n## Template or seed");
    variances(&whole);
    println!("\n## In days");
    days(&maps);
    println!("\n## What moves together");
    correlations(&maps);
    println!("\n## The best of several");
    choices(&whole, args.seeds as usize);
    println!("\n## Other judges");
    sensitivity(&maps, &whole);
    println!("\n## Water");
    water(&maps);
    let missing: Vec<&&Map> = maps.iter().filter(|m| m.missing > 0).collect();
    let mut named: BTreeMap<&str, usize> = BTreeMap::new();
    for map in &missing {
        *named.entry(&map.name).or_default() += 1;
    }
    println!(
        "\nA player without a start: {} maps, {named:?}",
        missing.len()
    );
    let [made, measured] = [0, 1].map(|k| maps.iter().map(|m| m.seconds[k]).sum::<f64>());
    eprintln!(
        "one measure takes {:.1} % of the generation's time",
        100.0 * measured / made
    );
    let allied: Vec<(f64, f64)> = maps
        .iter()
        .filter_map(|m| m.allied.map(|a| (m.total, a)))
        .collect();
    println!(
        "\nTwo teams, starts by turns, from four starts on ({} maps): {:.1} against {:.1} each alone",
        allied.len(),
        mean(allied.iter().map(|a| a.1)),
        mean(allied.iter().map(|a| a.0))
    );
    ExitCode::SUCCESS
}
