//! E30's census of the objective generator beside the original's (phase 1's close, decision 17): both make
//! a map of each of the baseline's cases (the example `layouts`: the same template, settings and
//! seed), up to step 6's end or whole, and the layouts are judged by one preset. Port-only,
//! the SoD format.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example objective -- --players 2 --seeds 8 \
//!     [--every 1] [--profile base:faithful] [--preset sod:default] [--presets FILE] [--work 1] [--tries N] [--whole] \
//!     [--only original|objective] [--water none|normal|islands] [--rows] [--baseline docs/rules/surveys/E30-baseline.md]
//! ```
//!
//! `--every` takes each so-many-th case; the cases are those of `base:faithful`, whatever the
//! `--profile`, `--water` those of one water, before `--every` counts; `--presets` reads the preset from another file of the
//! packs' format, so that values can be tried without a build; `--work` scales the preset's work, `--tries` replaces its
//! tries. It prints the cost and each objective's mean score in per cent (over the maps with
//! something to measure) by all, by size, by water and by template, marked where the objective
//! generator's cost, or the cost without the sea, is not under the original's; how much sea the maps
//! with water got, by what they were meant to have; then decision 17's verdict. The original's
//! layouts are measured against its own mean seas ([`SEA_TARGETS`], the baseline's), the objective
//! generator's against what each was meant to have, so the two compare by the cost without the sea. The
//! verdict has a third comparison, the hardest: the original's sea against the nearer of what the
//! preset would have asked of the map (dry or the target, with normal water). With `--whole`
//! the maps are made to the end: the runs a later step refuses, and the towns, mines and objects
//! placed. A layout counts in the scores though a later step refuses its map, so the original's
//! rows stay the baseline's. `--rows` prints a line per map to the standard error: the case, the
//! generator, level 0's share of water and the target it was meant to have, the zones' sizes over their
//! bases, the most on level 0 and what the map's size alone gives, the cost with and without the sea.
//! `--baseline` looks each of them up in that file (it holds the runs of
//! `--players 2 --seeds 8`).
//!
//! The cases depend on their index alone, so a run repeats; the threads only share them out.
// An adapter's tool: threads and a file read, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::process::ExitCode;

use h3_content::Ruleset;
use h3_pack_rmg::{DEFAULT_PRESET, ORIGINAL_PACKS, ORIGINAL_PRESETS, compile_with_core, presets};
use h3_rmg::{
    COST_WHOLE, GenerateError, Generator, LayoutMeasure, LayoutObjective, LayoutReport, Objectives,
    Placement, Preset, Probe, RmgRuleset, SEA_TARGETS, Settings, StepState, Template, Trace,
    generate, sea_target,
};

mod cases;

use cases::{Case, SIZES, WATER_LAND, WATERS, cases, shared_out, water};

const AIMS: usize = LayoutObjective::ALL.len();
/// The generators compared, in the rows' order.
const GENERATORS: [&str; 2] = ["original", "objective"];

struct Args {
    every: usize,
    players: Option<u8>,
    seeds: u64,
    preset: String,
    /// The rules' profile.
    profile: String,
    /// A presets' file in place of the packs' own.
    presets: Option<String>,
    work: f64,
    tries: Option<u8>,
    whole: bool,
    rows: bool,
    /// Which of [`GENERATORS`] run.
    run: [bool; 2],
    /// The one water whose cases run.
    water: Option<usize>,
    baseline: Option<String>,
}

fn args() -> Option<Args> {
    let mut out = Args {
        every: 1,
        players: None,
        seeds: 1,
        preset: DEFAULT_PRESET.to_owned(),
        profile: "base:faithful".to_owned(),
        presets: None,
        work: 1.0,
        tries: None,
        whole: false,
        rows: false,
        run: [true; 2],
        water: None,
        baseline: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--rows" {
            out.rows = true;
            continue;
        }
        if arg == "--whole" {
            out.whole = true;
            continue;
        }
        let value = args.next()?;
        match arg.as_str() {
            "--every" => out.every = value.parse().ok().filter(|&n| n > 0)?,
            "--players" => out.players = Some(value.parse().ok().filter(|p| (2..=8).contains(p))?),
            "--seeds" => out.seeds = value.parse().ok()?,
            "--preset" => out.preset = value,
            "--profile" => out.profile = value,
            "--presets" => out.presets = Some(value),
            "--work" => out.work = value.parse().ok().filter(|&w| w >= 0.0)?,
            "--tries" => out.tries = Some(value.parse().ok()?),
            "--only" => {
                out.run = GENERATORS.map(|g| g == value);
                out.run.contains(&true).then_some(())?;
            }
            "--water" => out.water = Some(WATERS.iter().position(|w| w.1 == value)?),
            "--baseline" => out.baseline = Some(value),
            _ => return None,
        }
    }
    Some(out)
}

/// The trace that takes the layout: the original's measured at step 6's end, the objective
/// generator's from the report of the try it kept.
struct Census {
    original: bool,
    whole: bool,
    /// The sea the original's layout is measured against, and what the preset may ask of the map.
    sea: Option<u16>,
    kinds: Vec<Option<u16>>,
    /// Per try begun what its map's sea came to; the original's is the first.
    shares: Vec<Sea>,
    made: Option<Made>,
}

/// A map's sea: level 0's share of water, and what decides it, the zones' sizes over their bases, the
/// most on level 0, then what the map's size gives them all at the factor 1.
#[derive(Clone, Copy, Default)]
struct Sea {
    share: f64,
    ratio: [f64; 2],
}

impl Sea {
    fn new(state: &StepState<'_>) -> Self {
        let (w, h, levels) = state.cells.size();
        let area = f64::from(w * h * levels) / std::f64::consts::PI;
        let (mut most, mut sum) = (0.0_f64, 0.0);
        // Step 2's water zones are none of the template's.
        for g in state
            .zones
            .iter()
            .filter(|g| g.terrain != WATER_LAND as i32)
        {
            let base = f64::from(state.template.zones[g.zone].base_size.max(1));
            sum += base * base;
            if g.position[2] == 0 {
                most = most.max(f64::from(g.size) / base);
            }
        }
        Self {
            share: water(state),
            ratio: [most, (area / sum).sqrt()],
        }
    }
}

/// A map's layout and what was said of it.
struct Made {
    layout: LayoutMeasure,
    /// The original's against the nearer sea the preset may ask for; else as `layout`.
    near: LayoutMeasure,
    sea: Sea,
    /// The sea it was meant to have.
    meant: Option<u16>,
    lost: u8,
    missed: bool,
    /// What a step after the sixth refused.
    refused: Option<String>,
    /// A whole map's towns, mines and objects.
    content: Option<[usize; 3]>,
}

impl Made {
    fn new(layout: LayoutMeasure, sea: Sea, meant: Option<u16>) -> Self {
        Self {
            near: layout.clone(),
            layout,
            sea,
            meant,
            lost: 0,
            missed: false,
            refused: None,
            content: None,
        }
    }
}

impl Trace for Census {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step != 6 {
            return;
        }
        let sea = Sea::new(&state);
        if self.original {
            let near = (self.kinds.iter())
                .filter_map(|&kind| LayoutMeasure::new(&state, kind))
                .min_by_key(|l| l.get(LayoutObjective::Sea).score());
            self.made = LayoutMeasure::new(&state, self.sea).map(|layout| Made {
                near: near.unwrap_or_else(|| layout.clone()),
                ..Made::new(layout, sea, self.sea)
            });
        } else if let Some(last) = self.shares.last_mut() {
            *last = sea;
        }
    }

    fn try_begins(&mut self, _number: u8, _layout: &[Placement], _probe: &mut dyn Probe) {
        self.shares.push(Sea::default());
    }

    fn try_kept(&mut self, report: &LayoutReport) {
        let sea = self.shares[usize::from(report.number)];
        self.made = Some(Made {
            lost: report.lost,
            missed: !report.missed.is_empty(),
            ..Made::new(report.layout.clone(), sea, report.sea)
        });
    }

    fn stop_after(&self) -> Option<u8> {
        (!self.whole).then_some(6)
    }
}

/// `case`'s map by one of the [`GENERATORS`]; a step up to the sixth's refusal if no layout came
/// of it.
fn make(
    core: &Ruleset,
    part: &RmgRuleset,
    case: &Case,
    objectives: Objectives,
    original: bool,
    whole: bool,
) -> Result<Made, String> {
    let settings = case.settings();
    let asked = sea_target(settings.water, objectives.sea);
    let mut trace = Census {
        original,
        whole,
        sea: sea_target(settings.water, SEA_TARGETS),
        // With normal water a map may be meant dry instead.
        kinds: match case.water {
            1 => vec![Some(0), asked],
            _ => vec![asked],
        },
        shares: Vec::new(),
        made: None,
    };
    let settings = Settings {
        generator: if original {
            Generator::Original
        } else {
            Generator::Objective(objectives)
        },
        ..settings
    };
    let end = generate(core, part, &settings, case.seed, &mut trace);
    let made = trace.made;
    match end {
        Ok(map) => Ok(Made {
            content: Some([
                map.placed.towns.len(),
                map.mined.mines.len(),
                map.objects.placed().len(),
            ]),
            ..made.expect("measured at step 6")
        }),
        Err(GenerateError::Stopped { .. }) => Ok(made.expect("measured at step 6")),
        Err(e) => made
            .map(|made| Made {
                refused: Some(e.to_string()),
                ..made
            })
            .ok_or(e.to_string()),
    }
}

/// A map's cost in per cent, with the sea left out, and with the original's nearer sea.
fn costs(made: &Made, objectives: &Objectives) -> [f64; COSTS] {
    let mut others = *objectives;
    others.weights[LayoutObjective::Sea as usize] = 0;
    let of = [
        (objectives, &made.layout),
        (&others, &made.layout),
        (objectives, &made.near),
    ];
    of.map(|(o, layout)| 100.0 * f64::from(o.cost(layout)) / f64::from(COST_WHOLE))
}

/// The costs of [`costs`].
const COSTS: usize = 3;

/// A line of `--rows`.
fn row(case: &Case, made: &Made, objectives: &Objectives, generator: &str) {
    let [cost, dry, _] = costs(made, objectives);
    eprintln!(
        "{} {} {} {} {} {generator} {:.4} {} {:.3} {:.3} {cost:.3} {dry:.3}",
        case.template,
        case.size,
        case.levels,
        case.water,
        case.seed,
        made.sea.share,
        made.meant.map_or(-1.0, |m| f64::from(m) / 1e4),
        made.sea.ratio[0],
        made.sea.ratio[1],
    );
}

/// The means of a group of maps by one generator.
#[derive(Default, Clone)]
struct Tally {
    maps: u32,
    refused: u32,
    /// The sums of [`costs`].
    costs: [f64; COSTS],
    /// The nearer sea's scores.
    near: f64,
    /// Level 0's shares of water, in per cent.
    shares: Vec<f64>,
    lost: u32,
    missed: u32,
    sums: [f64; AIMS],
    /// Per objective the maps with something to measure.
    of: [u32; AIMS],
    /// The maps with a teleport, and those that could have one.
    hit: [u32; 2],
    /// The greatest worst size's error.
    worst: f64,
    /// The maps refused after step 6, the whole ones and their content.
    later: u32,
    whole: u32,
    content: [usize; 3],
}

impl Tally {
    fn add(&mut self, made: &Result<Made, String>, objectives: &Objectives) {
        let Ok(made) = made else {
            self.refused += 1;
            return;
        };
        self.maps += 1;
        let costs = costs(made, objectives);
        (self.costs.iter_mut().zip(costs)).for_each(|(sum, cost)| *sum += cost);
        self.near += f64::from(made.near.get(LayoutObjective::Sea).score()) / 100.0;
        self.shares.push(100.0 * made.sea.share);
        self.lost += u32::from(made.lost);
        self.missed += u32::from(made.missed);
        for (k, m) in made.layout.measured.iter().enumerate() {
            if m.of > 0 {
                self.of[k] += 1;
                self.sums[k] += f64::from(m.score()) / 100.0;
            }
        }
        let teleports = made.layout.get(LayoutObjective::Teleports);
        self.hit[0] += u32::from(teleports.of > 0 && teleports.value > 0);
        self.hit[1] += u32::from(teleports.of > 0);
        let worst = made.layout.get(LayoutObjective::WorstSize).score();
        self.worst = self.worst.max(f64::from(worst) / 100.0);
        self.later += u32::from(made.refused.is_some());
        if let Some(content) = made.content {
            self.whole += 1;
            (self.content.iter_mut().zip(content)).for_each(|(sum, n)| *sum += n);
        }
    }

    fn costs(&self) -> [f64; COSTS] {
        self.costs.map(|sum| sum / f64::from(self.maps.max(1)))
    }

    fn mean(&self, aim: LayoutObjective) -> f64 {
        let k = aim as usize;
        self.sums[k] / f64::from(self.of[k].max(1))
    }

    /// The columns `docs/rules/surveys/E30-baseline.md` has: from "with teleports" on.
    fn scores(&self) -> String {
        let hit = 100.0 * f64::from(self.hit[0]) / f64::from(self.hit[1].max(1));
        let mut out = format!("{hit:.0}");
        for aim in LayoutObjective::ALL {
            out += &match self.of[aim as usize] {
                0 => " | –".to_owned(),
                _ => format!(" | {:.1}", self.mean(aim)),
            };
        }
        out + &format!(" | {:.0}", self.worst)
    }
}

/// The two generators' tallies of a group.
type Pair = [Tally; 2];

/// Per cost whether the objective generator's is under the original's, where both made maps.
fn beaten([original, objective]: &Pair) -> [bool; COSTS] {
    let (theirs, ours) = (original.costs(), objective.costs());
    std::array::from_fn(|k| objective.maps > 0 && original.maps > 0 && ours[k] < theirs[k])
}

/// How much sea the maps of a group got.
fn seas(rows: &BTreeMap<(usize, usize, Option<u16>), Pair>, run: [bool; 2]) {
    println!(
        "\n| water, levels, meant to have | generator | maps | under 1 % | 1 to 15 % | 15 to 30 % | \
         over 30 % | mean % | off the target | cost | cost without the sea |\n|---|---|{}",
        "---:|".repeat(9)
    );
    for (&(water, levels, meant), pair) in rows {
        let meant = match meant {
            None => "either".to_owned(),
            Some(0) => "none".to_owned(),
            Some(target) => format!("{} %", f64::from(target) / 100.0),
        };
        for (name, t) in GENERATORS
            .iter()
            .zip(pair)
            .enumerate()
            .filter(|(k, (_, t))| run[*k] && t.maps > 0)
            .map(|(_, row)| row)
        {
            let maps = f64::from(t.maps);
            let [cost, dry, _] = t.costs();
            let part = |from: f64, to: f64| {
                let n = t.shares.iter().filter(|&&s| s >= from && s < to).count();
                format!("{n} ({:.0} %)", 100.0 * n as f64 / maps)
            };
            println!(
                "| {}, {}, {meant} | {name} | {} | {} | {} | {} | {} | {:.1} | {:.1} | {:.1} | {:.1} |",
                WATERS[water].1,
                levels + 1,
                t.maps,
                part(0.0, 1.0),
                part(1.0, 15.0),
                part(15.0, 30.0),
                part(30.0, 101.0),
                t.shares.iter().sum::<f64>() / maps,
                t.mean(LayoutObjective::Sea),
                cost,
                dry,
            );
        }
    }
}

struct Report {
    run: [bool; 2],
    whole: bool,
    baseline: Option<String>,
    /// The original's rows looked up in the baseline, and those it lacks.
    looked: u32,
    lacks: Vec<String>,
}

impl Report {
    /// A table of groups by name; `known` those the baseline has a table of.
    fn table<'a>(
        &mut self,
        first: &str,
        rows: impl Iterator<Item = (String, &'a Pair)>,
        known: bool,
    ) {
        let names = LayoutObjective::ALL.map(LayoutObjective::name).join(" | ");
        let more = [
            " refused later | towns | mines | objects |",
            "---:|---:|---:|---:|",
        ];
        let more = more.map(|m| if self.whole { m } else { "" });
        println!(
            "\n| {first} | generator | maps | refused | tries lost | missed a bound | cost | without the sea | with teleports | {names} | \
             worst of all |{}",
            more[0]
        );
        println!("|---|---|{}{}", "---:|".repeat(AIMS + 8), more[1]);
        for (name, pair) in rows {
            for (k, tally) in pair.iter().enumerate().filter(|(k, _)| self.run[*k]) {
                let mark = beaten(pair).map(|under| match k == 1 && self.run[0] && !under {
                    true => " **not under**",
                    false => "",
                });
                let costs = tally.costs();
                print!(
                    "| {name} | {} | {} | {} | {} | {} | {:.1}{} | {:.1}{} | {} |",
                    GENERATORS[k],
                    tally.maps,
                    tally.refused,
                    tally.lost,
                    tally.missed,
                    costs[0],
                    mark[0],
                    costs[1],
                    mark[1],
                    tally.scores()
                );
                if self.whole {
                    let maps = f64::from(tally.whole.max(1));
                    let means = tally.content.map(|n| format!("{:.1}", n as f64 / maps));
                    print!(" {} | {} |", tally.later, means.join(" | "));
                }
                println!();
            }
            // As the baseline names it: a template by its name alone.
            let name = name.split('#').next().unwrap_or_default();
            if let (true, true, Some(text)) = (known, self.run[0], &self.baseline) {
                let row = format!("| {name} | {} | {} |", pair[0].maps, pair[0].scores());
                self.looked += 1;
                if !text.lines().any(|l| l == row) {
                    self.lacks.push(row);
                }
            }
        }
    }
}

/// Decision 17: the cost at most 4 % and under the original's for every template, every weighted
/// objective nearer its aim over all. The two with a sea compare fairly by the last two costs alone.
fn verdict(
    all: &Pair,
    templates: &BTreeMap<usize, Pair>,
    weights: &[u16; AIMS],
    name: impl Fn(usize) -> String,
) {
    let (theirs, ours) = (all[0].costs(), all[1].costs());
    println!("\nDecision 17:");
    let named = [
        "the cost",
        "the cost without the sea",
        "the cost, the original's sea against the nearer the preset asks for",
    ];
    for (k, what) in named.into_iter().enumerate() {
        let above: Vec<String> = (templates.iter())
            .filter(|(_, pair)| !beaten(pair)[k])
            .map(|(&t, [o, n])| {
                let [n, o] = [n, o].map(|t| t.costs()[k]);
                format!("{} ({n:.1} for {o:.1})", name(t))
            })
            .collect();
        println!(
            "- {what}: {:.2} for {:.2}, {} 4 %; under the original's for {} of {} templates{}",
            ours[k],
            theirs[k],
            if ours[k] <= 4.0 { "at most" } else { "ABOVE" },
            templates.len() - above.len(),
            templates.len(),
            match above.is_empty() {
                true => String::new(),
                false => format!("; not for {}", above.join(", ")),
            }
        );
    }
    let nearer = |ours: f64, theirs: f64| match ours < theirs {
        true => "nearer",
        false => "NOT NEARER",
    };
    for aim in (LayoutObjective::ALL.into_iter()).filter(|&aim| weights[aim as usize] > 0) {
        let [original, objective] = [&all[0], &all[1]].map(|t| t.mean(aim));
        println!(
            "- {} {objective:.2} for {original:.2}: {}",
            aim.name(),
            nearer(objective, original)
        );
    }
    let sea = LayoutObjective::Sea;
    let near = all[0].near / f64::from(all[0].of[sea as usize].max(1));
    let ours = all[1].mean(sea);
    println!(
        "- sea, the original's against the nearer {ours:.2} for {near:.2}: {}",
        nearer(ours, near)
    );
}

/// Per template its name, numbered where several share it.
fn names(part: &RmgRuleset) -> Vec<String> {
    let name = |t: &Template| t.name.split_whitespace().collect::<Vec<_>>().join(" ");
    let all: Vec<String> = part.templates().iter().map(name).collect();
    (all.iter().enumerate())
        .map(|(k, name)| {
            let of = |list: &[String]| list.iter().filter(|n| *n == name).count();
            match of(&all) {
                1 => name.clone(),
                _ => format!("{name}#{}", of(&all[..=k])),
            }
        })
        .collect()
}

fn main() -> ExitCode {
    let Some(args) = args() else {
        eprintln!("usage: see the example's head");
        return ExitCode::FAILURE;
    };
    let packs = compile_with_core(&ORIGINAL_PACKS, &args.profile);
    let (core, part) = packs.expect("the packs compile");
    let known = match &args.presets {
        None => presets(&ORIGINAL_PRESETS).map_err(|e| e.to_string()),
        Some(file) => std::fs::read_to_string(file)
            .map_err(|e| e.to_string())
            .and_then(|text| {
                // In place of the one pack's that has any.
                let of = |own: &'static str| if own.is_empty() { own } else { text.as_str() };
                let packs = ORIGINAL_PRESETS.map(|(core, own)| (core, of(own)));
                presets(&packs).map_err(|e| e.to_string())
            }),
    };
    let known = match known {
        Ok(known) => known,
        Err(e) => {
            eprintln!("the presets: {e}");
            return ExitCode::FAILURE;
        }
    };
    let Some(preset) = known.iter().find(|p| p.key == args.preset) else {
        eprintln!("no preset `{}`", args.preset);
        return ExitCode::FAILURE;
    };
    let baseline = match args.baseline.as_ref().map(std::fs::read_to_string) {
        None => None,
        Some(Ok(text)) => Some(text),
        Some(Err(e)) => {
            eprintln!("--baseline: {e}");
            return ExitCode::FAILURE;
        }
    };
    let objectives = |preset: &Preset, case: &Case| {
        let mut o = preset.objectives(core.quirks(), SIZES[case.size].0, case.levels == 1);
        o.work = (o.work as f64 * args.work) as u64;
        o.tries = args.tries.unwrap_or(o.tries);
        o
    };
    let all_cases = cases(&part, args.seeds, args.players);
    let of_water = |c: &Case| args.water.is_none_or(|w| w == c.water);
    let taken = all_cases.into_iter().filter(of_water);
    let taken: Vec<Case> = taken.step_by(args.every).collect();
    let made = shared_out(&taken, |case| {
        let o = objectives(preset, case);
        [0, 1].map(|k| args.run[k].then(|| make(&core, &part, case, o, k == 0, args.whole)))
    });
    let mut all = Pair::default();
    let mut sizes: BTreeMap<(usize, usize), Pair> = BTreeMap::new();
    let mut waters: BTreeMap<(usize, usize), Pair> = BTreeMap::new();
    let mut templates: BTreeMap<usize, Pair> = BTreeMap::new();
    let mut halves: [BTreeMap<usize, Pair>; 2] = Default::default();
    // By water, levels and what the map was meant to have (none: all of them).
    let mut meant: BTreeMap<(usize, usize, Option<u16>), Pair> = BTreeMap::new();
    let mut refused: BTreeMap<(usize, String), Vec<&Case>> = BTreeMap::new();
    for (case, pair) in taken.iter().zip(&made) {
        let o = objectives(preset, case);
        let half = &mut halves[usize::from(case.water == 2)];
        let groups = [
            &mut all,
            sizes.entry((case.size, case.levels)).or_default(),
            waters.entry((case.water, case.levels)).or_default(),
            templates.entry(case.template).or_default(),
            half.entry(case.template).or_default(),
        ];
        for group in groups {
            for (tally, made) in group.iter_mut().zip(pair) {
                if let Some(made) = made {
                    tally.add(made, &o);
                }
            }
        }
        for (k, made) in pair.iter().enumerate().filter(|_| case.water > 0) {
            let Some(made) = made else { continue };
            if let (Ok(made), true) = (made, args.rows) {
                row(case, made, &o, GENERATORS[k]);
            }
            let target = made.as_ref().ok().and_then(|m| m.meant);
            let group = |meant| (case.water, case.levels, meant);
            meant.entry(group(None)).or_default()[k].add(made, &o);
            if k == 1 && target.is_some() {
                meant.entry(group(target)).or_default()[k].add(made, &o);
            }
        }
        for (k, made) in pair.iter().enumerate() {
            let why = match made {
                Some(Err(e)) => Some(e),
                Some(Ok(made)) => made.refused.as_ref(),
                None => None,
            };
            if let Some(why) = why {
                refused.entry((k, why.clone())).or_default().push(case);
            }
        }
    }
    println!(
        "{} cases by `{}`, its work times {}, {} tries",
        taken.len(),
        preset.key,
        args.work,
        args.tries.unwrap_or(preset.tries)
    );
    let names = names(&part);
    for ((k, why), cases) in refused {
        let first = cases[0];
        println!(
            "- {} refused {}: {why}; the first {}, {}, {} levels, {} water, seed {}",
            GENERATORS[k],
            cases.len(),
            names[first.template],
            SIZES[first.size].1,
            first.levels + 1,
            WATERS[first.water].1,
            first.seed,
        );
    }
    let mut report = Report {
        run: args.run,
        whole: args.whole,
        baseline,
        looked: 0,
        lacks: Vec::new(),
    };
    report.table("", [("all".to_owned(), &all)].into_iter(), false);
    let rows = sizes
        .iter()
        .map(|(k, p)| (format!("{}, {}", SIZES[k.0].1, k.1 + 1), p));
    report.table("size, levels", rows, false);
    let rows = waters
        .iter()
        .map(|(k, p)| (format!("{}, {}", WATERS[k.0].1, k.1 + 1), p));
    report.table("water, levels", rows, true);
    if !meant.is_empty() {
        seas(&meant, args.run);
    }
    for (half, first) in (halves.iter()).zip(["template, no water and normal", "template, islands"])
    {
        let rows = half.iter().map(|(&k, p)| (names[k].clone(), p));
        report.table(first, rows, true);
    }
    if args.run == [true; 2] {
        verdict(&all, &templates, &preset.weights, |k| names[k].clone());
    }
    if args.baseline.is_some() {
        println!(
            "\nThe original's rows in the baseline: {} of {}",
            report.looked - report.lacks.len() as u32,
            report.looked
        );
        for row in report.lacks {
            println!("- not there: {row}");
        }
    }
    ExitCode::SUCCESS
}
