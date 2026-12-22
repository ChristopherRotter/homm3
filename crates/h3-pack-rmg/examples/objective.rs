//! E30's objective generator over the baseline's cases (the example `layouts`), each map made to
//! the end: how many of the tries a ported step refuses, how many runs, and what the kept layouts
//! cost by the preset. Port-only, `base:faithful`, the SoD format.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example objective -- \
//!     [--every 1] [--players 2] [--seeds 1] [--preset sod:default] [--tries 4]
//! ```
//!
//! `--every` takes each so-many-th case, `--tries` overrides the preset's. The cases depend on
//! their index alone, so a run repeats; the threads only share them out.
// An adapter's tool: threads, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::process::ExitCode;

use h3_content::Ruleset;
use h3_pack_rmg::{DEFAULT_PRESET, ORIGINAL_PACKS, ORIGINAL_PRESETS, compile_with_core, presets};
use h3_rmg::{
    COST_WHOLE, GenerateError, Generator, LayoutReport, NoTrace, Preset, RmgRuleset, Settings,
    generate,
};

mod cases;

use cases::{Case, SIZES, cases, shared_out};

struct Args {
    every: usize,
    players: Option<u8>,
    seeds: u64,
    preset: String,
    tries: Option<u8>,
}

fn args() -> Option<Args> {
    let mut out = Args {
        every: 1,
        players: None,
        seeds: 1,
        preset: DEFAULT_PRESET.to_owned(),
        tries: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next()?;
        match arg.as_str() {
            "--every" => out.every = value.parse().ok().filter(|&n| n > 0)?,
            "--players" => out.players = Some(value.parse().ok()?),
            "--seeds" => out.seeds = value.parse().ok()?,
            "--preset" => out.preset = value,
            "--tries" => out.tries = Some(value.parse().ok()?),
            _ => return None,
        }
    }
    Some(out)
}

fn run(
    core: &Ruleset,
    part: &RmgRuleset,
    preset: &Preset,
    tries: Option<u8>,
    case: &Case,
) -> Result<LayoutReport, GenerateError> {
    let settings = case.settings();
    let mut objectives = preset.objectives(settings.size, settings.two_levels);
    objectives.tries = tries.unwrap_or(objectives.tries);
    let settings = Settings {
        generator: Generator::Objective(objectives),
        ..settings
    };
    let map = generate(core, part, &settings, case.seed, &mut NoTrace)?;
    Ok(map.report.expect("the objective generator reports"))
}

/// A group of maps.
#[derive(Default)]
struct Tally {
    maps: u32,
    refused: u32,
    lost: u32,
    cost: f64,
    missed: u32,
}

fn main() -> ExitCode {
    let Some(args) = args() else {
        eprintln!("usage: see the example's head");
        return ExitCode::FAILURE;
    };
    let packs = compile_with_core(&ORIGINAL_PACKS, "base:faithful");
    let (core, part) = packs.expect("the packs compile");
    let known = presets(&ORIGINAL_PRESETS).expect("the presets parse");
    let Some(preset) = known.iter().find(|p| p.key == args.preset) else {
        eprintln!("no preset `{}`", args.preset);
        return ExitCode::FAILURE;
    };
    let all = cases(&part, args.seeds, args.players);
    let taken: Vec<Case> = all.into_iter().step_by(args.every).collect();
    let made = shared_out(&taken, |case| run(&core, &part, preset, args.tries, case));
    let mut sizes: BTreeMap<(usize, usize), Tally> = BTreeMap::new();
    let mut refused: BTreeMap<String, u32> = BTreeMap::new();
    for (case, made) in taken.iter().zip(made) {
        for key in [(case.size, case.levels), (SIZES.len(), 0)] {
            let t = sizes.entry(key).or_default();
            match &made {
                Ok(report) => {
                    t.maps += 1;
                    t.lost += u32::from(report.lost);
                    t.cost += 100.0 * f64::from(report.cost) / f64::from(COST_WHOLE);
                    t.missed += u32::from(!report.missed.is_empty());
                }
                Err(_) => t.refused += 1,
            }
        }
        if let Err(e) = made {
            *refused.entry(e.to_string()).or_default() += 1;
        }
    }
    println!("{} cases by `{}`", taken.len(), preset.key);
    for (why, n) in refused {
        println!("- {n} refused: {why}");
    }
    println!(
        "\n| size, levels | maps | refused | tries lost a map | cost % | with a missed bound |"
    );
    println!("|---|{}", "---:|".repeat(5));
    for ((size, levels), t) in sizes {
        let name = SIZES.get(size).map_or("all".to_owned(), |(_, name)| {
            format!("{name}, {}", levels + 1)
        });
        let maps = f64::from(t.maps.max(1));
        println!(
            "| {name} | {} | {} | {:.2} | {:.1} | {} |",
            t.maps,
            t.refused,
            f64::from(t.lost) / maps,
            t.cost / maps,
            t.missed
        );
    }
    ExitCode::SUCCESS
}
