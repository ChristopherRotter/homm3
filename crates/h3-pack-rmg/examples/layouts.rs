//! E30 T1b's baseline: phase 1's objectives (`h3_rmg::LayoutMeasure`, RMG-AIM-001 to -012) on the
//! original's own layouts, and the original's time per map size. Port-only, `base:faithful`, the
//! SoD format, the packs' whole template table.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example layouts -- [--seeds 4] [--players 2]
//! cargo run --release -p h3-pack-rmg --example layouts -- --time 12
//! ```
//!
//! The first form generates, up to step 6's end, `--seeds` maps per template × size × levels ×
//! water that keeps it (a seed is sought whose draw takes the template, so every template weighs
//! the same whatever its luck in the original's draw), with `--players` human or computer players
//! or, without it, each seed a count of 2 to 8 the template is kept for (with computer-only
//! players beside them where it is kept for none without). It prints the tables of
//! `docs/rules/surveys/E30-baseline.md`: the objectives' mean scores in per cent by water and
//! levels and by template, level 0's share of water, the connections made by each way against whether their zones meet, the
//! growth of a zone's land with its base size, the runs refused. The cases depend on their index
//! alone; the threads only share them out.
//!
//! The second form times whole generations (one thread, the original's draw of the template):
//! `--time` maps per size and levels, the median and the greatest, and the part up to step 6.
// An adapter's tool: threads and the wall-clock time, reported, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Instant;

use h3_content::Ruleset;
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{
    GenerateError, LayoutMeasure, LayoutObjective, RmgRuleset, StepState, Trace, Way, generate,
};

mod cases;

use cases::{Case, SIZES, WATERS, cases, mix, settings, shared_out, water};

const AIMS: usize = LayoutObjective::ALL.len();

/// The trace that measures step 6's end and stops there.
#[derive(Default)]
struct Measure {
    template: usize,
    bases: Vec<i32>,
    layout: Option<LayoutMeasure>,
    /// The sea's target, level 0's share of water.
    target: Option<u16>,
    sea: f64,
}

impl Trace for Measure {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            self.template = state.template.index;
            self.bases = state.template.zones.iter().map(|z| z.base_size).collect();
            self.layout = LayoutMeasure::new(&state, self.target);
            self.sea = water(&state);
        }
    }

    fn stop_after(&self) -> Option<u8> {
        Some(6)
    }
}

type Outcome = Result<Measure, String>;

fn measure(core: &Ruleset, part: &RmgRuleset, case: &Case) -> Outcome {
    let s = case.settings();
    let mut trace = Measure {
        target: case.sea(),
        ..Measure::default()
    };
    match generate(core, part, &s, case.seed, &mut trace) {
        Err(GenerateError::Stopped { .. }) => {
            assert_eq!(trace.template, case.template, "the template sought");
            Ok(trace)
        }
        Err(e) => Err(format!("{e}")),
        Ok(_) => Err("not stopped".to_owned()),
    }
}

/// The scores of a group of maps.
#[derive(Default, Clone)]
struct Tally {
    maps: u32,
    sums: [f64; AIMS],
    /// Per objective the maps with something to measure and those above 0.
    of: [u32; AIMS],
    hit: [u32; AIMS],
    /// The greatest worst size's error.
    worst: f64,
}

impl Tally {
    fn add(&mut self, layout: &LayoutMeasure) {
        self.maps += 1;
        for (k, m) in layout.measured.iter().enumerate() {
            if m.of > 0 {
                self.of[k] += 1;
                self.sums[k] += f64::from(m.score()) / 100.0;
                self.hit[k] += u32::from(m.value > 0);
            }
        }
        let worst = layout.get(LayoutObjective::WorstSize).score();
        self.worst = self.worst.max(f64::from(worst) / 100.0);
    }

    fn mean(&self, k: usize) -> String {
        match self.of[k] {
            0 => "–".to_owned(),
            n => format!("{:.1}", self.sums[k] / f64::from(n)),
        }
    }

    fn row(&self) -> String {
        let means: Vec<String> = (0..AIMS).map(|k| self.mean(k)).collect();
        let hit = 100.0 * f64::from(self.hit[0]) / f64::from(self.of[0].max(1));
        format!(
            "{} | {hit:.0} | {} | {:.0}",
            self.maps,
            means.join(" | "),
            self.worst
        )
    }
}

fn header(first: &str) {
    let names: Vec<&str> = LayoutObjective::ALL.map(LayoutObjective::name).to_vec();
    println!(
        "\n| {first} | maps | with teleports | {} | worst of all |",
        names.join(" | ")
    );
    println!("|---|{}", "---:|".repeat(AIMS + 3));
}

/// Least squares of ln(land) on ln(base) within each map's level.
#[derive(Default)]
struct Growth {
    xx: f64,
    xy: f64,
}

impl Growth {
    fn add(&mut self, m: &Measure, layout: &LayoutMeasure) {
        for level in 0..2 {
            let points: Vec<(f64, f64)> = layout
                .zones
                .iter()
                .filter(|z| z.level == level && z.land > 0 && m.bases[z.zone] > 0)
                .map(|z| (f64::from(m.bases[z.zone]).ln(), f64::from(z.land).ln()))
                .collect();
            let n = points.len() as f64;
            let (mx, my) = points
                .iter()
                .fold((0.0, 0.0), |(x, y), p| (x + p.0 / n, y + p.1 / n));
            for (x, y) in points {
                self.xx += (x - mx) * (x - mx);
                self.xy += (x - mx) * (y - my);
            }
        }
    }
}

fn baseline(core: &Ruleset, part: &RmgRuleset, seeds: u64, players: Option<u8>) {
    let cases = cases(part, seeds, players);
    let outcomes = shared_out(&cases, |case| measure(core, part, case));
    let mut refused: BTreeMap<String, u32> = BTreeMap::new();
    let mut settings: BTreeMap<(usize, usize), Tally> = BTreeMap::new();
    let mut templates: BTreeMap<(usize, bool), Tally> = BTreeMap::new();
    // (islands, across, meets) -> connections by land, shipyard, gates, monoliths, broken alone.
    let mut ways: BTreeMap<(bool, bool, bool), [u32; 6]> = BTreeMap::new();
    let mut growth = [Growth::default(), Growth::default()];
    let mut seas: BTreeMap<(usize, usize), Vec<f64>> = BTreeMap::new();
    for (case, outcome) in cases.iter().zip(outcomes) {
        let (m, layout) = match &outcome {
            Ok(m) => (m, m.layout.as_ref().expect("measured")),
            Err(e) => {
                *refused.entry(e.clone()).or_default() += 1;
                continue;
            }
        };
        let islands = case.water == 2;
        settings
            .entry((case.water, case.levels))
            .or_default()
            .add(layout);
        templates
            .entry((case.template, islands))
            .or_default()
            .add(layout);
        growth[usize::from(islands)].add(m, layout);
        if case.sea().is_some() {
            let of = seas.entry((case.water, case.levels)).or_default();
            of.push(100.0 * m.sea);
        }
        for c in &layout.connections {
            let row = ways.entry((islands, c.across, c.meets)).or_default();
            row[0] += 1;
            for (k, way) in [Way::Land, Way::Shipyard, Way::Gates].iter().enumerate() {
                row[k + 1] += u32::from(c.ways.contains(way));
            }
            row[4] += u32::from(c.teleported());
            row[5] += u32::from(c.unmade());
        }
    }
    println!("{} cases, {seeds} seeds each", cases.len());
    for (why, n) in &refused {
        println!("- refused {n}: {why}");
    }
    header("water, levels");
    for ((water, levels), t) in &settings {
        println!("| {}, {} | {} |", WATERS[*water].1, levels + 1, t.row());
    }
    println!(
        "\n| the sea: water, levels | mean % | least | quarter | median | three quarters | greatest | maps under 1 % |"
    );
    println!("|---|{}", "---:|".repeat(7));
    for ((water, levels), shares) in &mut seas {
        shares.sort_by(f64::total_cmp);
        let n = shares.len();
        let mean = shares.iter().sum::<f64>() / n as f64;
        let at = [0, n / 4, n / 2, 3 * n / 4, n - 1].map(|k| format!("{:.1}", shares[k]));
        let dry = shares.iter().filter(|s| **s < 1.0).count();
        println!(
            "| {}, {} | {mean:.1} | {} | {:.0} |",
            WATERS[*water].1,
            levels + 1,
            at.join(" | "),
            100.0 * dry as f64 / n as f64
        );
    }
    for islands in [false, true] {
        header(if islands {
            "template, islands"
        } else {
            "template, no water and normal"
        });
        for ((template, _), t) in templates.iter().filter(|(k, _)| k.1 == islands) {
            let name = part.templates()[*template].name.replace('\n', " ");
            println!("| {name} | {} |", t.row());
        }
    }
    println!(
        "\n| water | levels | zones meet | connections | land | shipyard | gates | teleport | unmade |"
    );
    println!("|---|---|---|{}", "---:|".repeat(6));
    for ((islands, across, meets), row) in &ways {
        let part = |k: usize| format!("{:.1} %", 100.0 * f64::from(row[k]) / f64::from(row[0]));
        println!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            if *islands { "islands" } else { "no, normal" },
            if *across { "two" } else { "one" },
            if *meets { "yes" } else { "no" },
            row[0],
            part(1),
            part(2),
            part(3),
            part(4),
            part(5)
        );
    }
    println!(
        "\nland ~ base^p: p = {:.2} (no water and normal), {:.2} (islands)",
        growth[0].xy / growth[0].xx,
        growth[1].xy / growth[1].xx
    );
}

/// The trace that notes the time of step 6's end.
struct Clock {
    start: Instant,
    layout: f64,
}

impl Trace for Clock {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn step_end(&mut self, step: u8, _state: StepState<'_>) {
        if step == 6 {
            self.layout = self.start.elapsed().as_secs_f64() * 1e3;
        }
    }
}

fn times(core: &Ruleset, part: &RmgRuleset, maps: usize) {
    println!("| size, levels | maps | median ms | greatest ms | median ms to step 6 |");
    println!("|---|---:|---:|---:|---:|");
    for (k, (size, name)) in SIZES.iter().enumerate() {
        for two_levels in [false, true] {
            let mut whole = Vec::new();
            let mut layout = Vec::new();
            let mut tried = 0u64;
            while whole.len() < maps && tried < 10 * maps as u64 {
                let id = mix((k as u64) << 40 | u64::from(two_levels) << 32 | tried);
                tried += 1;
                let water = WATERS[(tried % 2) as usize].0;
                let players = 2 + (id >> 40) as u8 % 7;
                let s = settings(*size, two_levels, water, (players, 0));
                let mut clock = Clock {
                    start: Instant::now(),
                    layout: 0.0,
                };
                if generate(core, part, &s, id as u32 & 0x7FFF_FFFF, &mut clock).is_ok() {
                    whole.push(clock.start.elapsed().as_secs_f64() * 1e3);
                    layout.push(clock.layout);
                }
            }
            whole.sort_by(f64::total_cmp);
            layout.sort_by(f64::total_cmp);
            if let (Some(most), true) = (whole.last(), !whole.is_empty()) {
                println!(
                    "| {name}, {} | {} | {:.0} | {most:.0} | {:.0} |",
                    1 + usize::from(two_levels),
                    whole.len(),
                    whole[whole.len() / 2],
                    layout[layout.len() / 2]
                );
            }
        }
    }
}

fn main() -> ExitCode {
    let (mut seeds, mut players, mut time) = (4u64, None, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().and_then(|v| v.parse::<u64>().ok());
        match (arg.as_str(), value) {
            ("--seeds", Some(v)) => seeds = v,
            ("--players", Some(v @ 2..=8)) => players = Some(v as u8),
            ("--time", Some(v)) => time = Some(v as usize),
            _ => {
                eprintln!("usage: layouts [--seeds N] [--players 2..8] | --time N");
                return ExitCode::FAILURE;
            }
        }
    }
    let (core, part) = match compile_with_core(&ORIGINAL_PACKS, "base:faithful") {
        Ok(rules) => rules,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    match time {
        Some(maps) => times(&core, &part, maps),
        None => baseline(&core, &part, seeds, players),
    }
    ExitCode::SUCCESS
}
