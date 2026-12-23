//! E30's maps with normal water by map size (T3c, decision 15): how many are dry, how much sea the
//! others have, and what a rule for it is worth: how many maps are beyond the look's limit, what their
//! layouts cost without the sea, their balance. The original's maps or a preset's, by a profile's rules.
//! Port-only, the SoD format.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example seas -- [--original | --presets FILE] [--draw 0]
//!     [--seeds 1] [--every 1] [--players 2] [--sizes S,M,L,XL] [--look 1000]
//!     [--attempts 1] [--profile base:faithful] [--water normal] [--as-normal] [--rows FILE]
//! ```
//!
//! `--presets` reads the default preset from another file of the packs' format, so that a rule can be
//! tried without a build; `--draw k` takes the `k`-th other seed of every case, and two runs with the
//! same draw make the same cases. With `--attempts` over 1 a preset's maps beyond its own limit are made
//! again, and those still beyond `--look` failed every time. `--as-normal` tries on maps with islands the
//! chance and the range the preset gives maps with normal water, which its format has none of for them.
//! `--rows` writes a line for every map: size, levels, players, template, seed, level 0's share of water,
//! the look, the cost without the sea, the balance's total, its measures `close` and `shut`, the attempts
//! made and what the first one was refused for, `-` for nothing. The cases depend on their index alone, so
//! a run repeats; the threads only share them out.
// An adapter's tool: threads and files, reported numbers in floating point, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::process::ExitCode;

use h3_content::Ruleset;
use h3_pack_rmg::{DEFAULT_PRESET, ORIGINAL_PACKS, ORIGINAL_PRESETS, compile_with_core, presets};
use h3_rmg::{
    BalanceMeasure, BalanceObjective, COST_WHOLE, Generator, LayoutMeasure, LayoutObjective,
    LookMeasure, Preset, Refusal, RmgRuleset, StepState, Trace, generate,
};

mod cases;

use cases::{Case, SIZES, WATER_LAND, WATERS, cases, mix, shared_out};

/// Under this share of water a map is dry.
const DRY: f64 = 0.01;

struct Args {
    original: bool,
    presets: Option<String>,
    draw: u64,
    seeds: u64,
    every: usize,
    players: Option<u8>,
    sizes: Vec<String>,
    look: u32,
    attempts: u8,
    profile: String,
    water: usize,
    as_normal: bool,
    rows: Option<String>,
}

fn args() -> Option<Args> {
    let mut out = Args {
        original: false,
        presets: None,
        draw: 0,
        seeds: 1,
        every: 1,
        players: None,
        sizes: SIZES.iter().map(|s| s.1.to_owned()).collect(),
        look: 1_000,
        attempts: 1,
        profile: "base:faithful".to_owned(),
        water: WATERS.iter().position(|w| w.1 == "normal")?,
        as_normal: false,
        rows: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--original" {
            out.original = true;
            continue;
        }
        if arg == "--as-normal" {
            out.as_normal = true;
            continue;
        }
        let value = args.next()?;
        match arg.as_str() {
            "--presets" => out.presets = Some(value),
            "--draw" => out.draw = value.parse().ok()?,
            "--seeds" => out.seeds = value.parse().ok()?,
            "--every" => out.every = value.parse().ok().filter(|&n| n > 0)?,
            "--players" => out.players = Some(value.parse().ok().filter(|p| (2..=8).contains(p))?),
            "--sizes" => out.sizes = value.split(',').map(str::to_owned).collect(),
            "--look" => out.look = value.parse().ok()?,
            "--attempts" => out.attempts = value.parse().ok()?,
            "--profile" => out.profile = value,
            "--water" => out.water = WATERS.iter().position(|w| w.1 == value)?,
            "--rows" => out.rows = Some(value),
            _ => return None,
        }
    }
    (!out.original || out.presets.is_none()).then_some(out)
}

/// The original's layout at step 6's end.
#[derive(Default)]
struct Layout(Option<LayoutMeasure>);

impl Trace for Layout {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            self.0 = LayoutMeasure::new(&state, None);
        }
    }
}

/// A finished map.
struct Made {
    share: f64,
    look: u32,
    /// Per cent: its layout's cost without the sea, its balance, the starts too close and shut in.
    cost: f64,
    balance: f64,
    close: f64,
    shut: f64,
    attempts: usize,
    /// What the first attempt was refused for.
    first: &'static str,
}

/// The reason a map was not taken as it was.
fn reason(of: &[Refusal]) -> &'static str {
    match of.first() {
        None => "-",
        Some(Refusal::Failed(_)) => "failed",
        Some(Refusal::NoStart { .. }) => "start",
        Some(Refusal::Unfair { .. }) => "unfair",
        Some(Refusal::Look { .. }) => "look",
    }
}

/// `case`'s map with `seed`, by the original's generator or `preset`; none where a step refuses it.
fn make(
    (core, part): (&Ruleset, &RmgRuleset),
    preset: &Preset,
    args: &Args,
    case: &Case,
    seed: u32,
) -> Option<Made> {
    let mut settings = case.settings();
    let mut objectives = preset.objectives(core.quirks(), settings.size, settings.two_levels);
    objectives.attempts = args.attempts;
    if args.as_normal {
        let [least, most] = [objectives.sea_least, objectives.sea[0]].map(u64::from);
        let sea = mix(u64::from(seed)) % 10_000 < u64::from(objectives.sea_chance);
        let drawn = least + mix(!u64::from(seed)) % (most.saturating_sub(least) + 1);
        objectives.sea[1] = if sea { drawn as u16 } else { 0 };
    }
    if !args.original {
        settings.generator = Generator::Objective(objectives);
    }
    let mut layout = Layout::default();
    let map = generate(core, part, &settings, seed, &mut layout).ok()?;
    let layout = map.report.as_ref().map(|r| r.layout.clone()).or(layout.0)?;
    objectives.weights[LayoutObjective::Sea as usize] = 0;
    let cost = objectives.report(layout, 0).cost;
    let level = &map.cells.cells()[..(settings.size.side() * settings.size.side()) as usize];
    let water = level.iter().filter(|c| c.land() == WATER_LAND).count();
    let fairness = &objectives.fairness;
    let balance = BalanceMeasure::new(&map, fairness);
    let of = |o| f64::from(balance.get(o)) / 100.0;
    let finished = map.finished.as_ref();
    let first = finished.map_or(&[][..], |f| match f.thrown.first() {
        Some(t) if t.number == 0 => &t.refusals,
        _ => &f.refusals,
    });
    Some(Made {
        share: water as f64 / level.len() as f64,
        look: part.look()?.score(&LookMeasure::new(&map)).score,
        cost: 100.0 * f64::from(cost) / f64::from(COST_WHOLE),
        balance: f64::from(balance.total(&fairness.weights)) / 100.0,
        close: of(BalanceObjective::Close),
        shut: of(BalanceObjective::Shut),
        attempts: finished.map_or(1, |f| 1 + f.thrown.len()),
        first: reason(first),
    })
}

fn mean(of: impl Iterator<Item = f64> + Clone) -> f64 {
    of.clone().sum::<f64>() / of.count().max(1) as f64
}

fn table(look: u32, made: &[(Case, Option<Made>)]) {
    println!(
        "| size, levels | maps | refused | under 1 % | 1 to 15 % | 15 to 30 % | over 30 % | a sea's tenth | quarter | \
         median | three quarters | nine tenths | look over {look} | the dry | the wet | cost without the \
         sea | balance |"
    );
    println!("|---|{}", "---:|".repeat(16));
    let mut groups: BTreeMap<(usize, usize), Vec<&Option<Made>>> = BTreeMap::new();
    for (case, map) in made {
        for group in [(case.size, case.levels), (case.size, 2), (SIZES.len(), 2)] {
            groups.entry(group).or_default().push(map);
        }
    }
    for ((size, levels), of) in groups {
        let maps = || of.iter().filter_map(|m| m.as_ref());
        let count = |has: &dyn Fn(&Made) -> bool| maps().filter(|m| has(m)).count();
        let part = |n: usize, of: usize| match of {
            0 => "–".to_owned(),
            _ => format!("{:.0} %", 100.0 * n as f64 / of as f64),
        };
        let n = maps().count();
        let within = |least: f64, most: f64| part(count(&|m| (least..most).contains(&m.share)), n);
        let mut seas: Vec<f64> = maps().map(|m| m.share).filter(|&s| s >= DRY).collect();
        seas.sort_by(f64::total_cmp);
        let at = |tenth: f64| match seas.len() {
            0 => "–".to_owned(),
            n => format!(
                "{:.0}",
                100.0 * seas[((n as f64 * tenth) as usize).min(n - 1)]
            ),
        };
        let odd = |dry: bool| count(&|m| m.look > look && (m.share < DRY) == dry);
        println!(
            "| {}{} | {n} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.2} | {:.1} |",
            SIZES.get(size).map_or("all", |s| s.1),
            ["", ", 1", ", 2"][(levels + 1) % 3],
            of.len() - n,
            within(0.0, DRY),
            within(DRY, 0.15),
            within(0.15, 0.3),
            within(0.3, 2.0),
            [0.1, 0.25, 0.5, 0.75, 0.9].map(at).join(" | "),
            part(odd(true) + odd(false), n),
            part(odd(true), n - seas.len()),
            part(odd(false), seas.len()),
            mean(maps().map(|m| m.cost)),
            mean(maps().map(|m| m.balance)),
        );
    }
}

fn run(args: &Args) -> Result<(), String> {
    let (core, part) =
        compile_with_core(&ORIGINAL_PACKS, &args.profile).map_err(|e| e.to_string())?;
    let read = |path| std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"));
    let file = args.presets.as_ref().map(read).transpose()?;
    let own = [(ORIGINAL_PRESETS[2].0, file.as_deref().unwrap_or_default())];
    let known = match file {
        Some(_) => presets(&own),
        None => presets(&ORIGINAL_PRESETS),
    };
    let known = known.map_err(|e| e.to_string())?;
    let preset = known.iter().find(|p| p.key == DEFAULT_PRESET);
    let preset = preset.ok_or("no default preset")?;
    let of_water = cases(&part, args.seeds, args.players)
        .into_iter()
        .filter(|c| c.water == args.water && args.sizes.iter().any(|s| s == SIZES[c.size].1));
    let all: Vec<Case> = of_water.step_by(args.every).collect();
    let made = shared_out(&all, |case| {
        let seed = match args.draw {
            0 => case.seed,
            draw => case.again(&part, draw),
        };
        (seed, make((&core, &part), preset, args, case, seed))
    });
    let mut rows = String::new();
    let mut maps = Vec::new();
    for (case, (seed, map)) in all.into_iter().zip(made) {
        let of = |m: &Made| {
            format!(
                "{:.4} {} {:.3} {:.1} {:.1} {:.1} {} {}",
                m.share, m.look, m.cost, m.balance, m.close, m.shut, m.attempts, m.first
            )
        };
        rows.push_str(&format!(
            "{} {} {} {} {seed} {}\n",
            SIZES[case.size].1,
            1 + case.levels,
            case.players.0 + case.players.1,
            case.template,
            map.as_ref().map_or("-".to_owned(), of)
        ));
        maps.push((case, map));
    }
    if let Some(path) = &args.rows {
        std::fs::write(path, rows).map_err(|e| format!("{path}: {e}"))?;
    }
    table(args.look, &maps);
    Ok(())
}

fn main() -> ExitCode {
    let Some(args) = args() else {
        eprintln!("see the arguments in the example's docs");
        return ExitCode::from(2);
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
