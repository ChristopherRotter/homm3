//! E30's census of the objective generator beside the original's (increment 2's exit (c)): both make
//! a map of each of the baseline's cases (the example `layouts`: the same template, settings and
//! seed), up to step 6's end or whole, and the layouts are judged by one preset. Port-only,
//! the SoD format.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example objective -- --players 2 --seeds 8 \
//!     [--every 1] [--profile base:faithful] [--preset sod:default] [--presets FILE] [--work 1] [--tries N] [--whole] \
//!     [--only original|objective] [--baseline docs/rules/surveys/E30-baseline.md]
//! ```
//!
//! `--every` takes each so-many-th case; the cases are those of `base:faithful`, whatever the
//! `--profile`; `--presets` reads the preset from another file of the
//! packs' format, so that values can be tried without a build; `--work` scales the preset's work, `--tries` replaces its
//! tries. It prints the cost and each objective's mean score in per cent (over the maps with
//! something to measure) by all, by size, by water and by template, a template marked where the
//! objective generator's cost is not under the original's, then exit (c)'s verdict. With `--whole`
//! the maps are made to the end: the runs a later step refuses, and the towns, mines and objects
//! placed. A layout counts in the scores though a later step refuses its map, so the original's
//! rows stay the baseline's: `--baseline` looks each of them up in that file (it holds the runs of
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
    Preset, RmgRuleset, Settings, StepState, Template, Trace, generate,
};

mod cases;

use cases::{Case, SIZES, WATERS, cases, shared_out};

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
    /// Which of [`GENERATORS`] run.
    run: [bool; 2],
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
        run: [true; 2],
        baseline: None,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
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
    sea: Option<u16>,
    made: Option<Made>,
}

/// A map's layout and what was said of it.
struct Made {
    layout: LayoutMeasure,
    lost: u8,
    missed: bool,
    /// What a step after the sixth refused.
    refused: Option<String>,
    /// A whole map's towns, mines and objects.
    content: Option<[usize; 3]>,
}

impl Made {
    fn new(layout: LayoutMeasure) -> Self {
        Self {
            layout,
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
        if step == 6 && self.original {
            self.made = LayoutMeasure::new(&state, self.sea).map(Made::new);
        }
    }

    fn try_kept(&mut self, report: &LayoutReport) {
        self.made = Some(Made {
            lost: report.lost,
            missed: !report.missed.is_empty(),
            ..Made::new(report.layout.clone())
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
    let mut trace = Census {
        original,
        whole,
        sea: objectives.sea_target(settings.water),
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

/// The means of a group of maps by one generator.
#[derive(Default, Clone)]
struct Tally {
    maps: u32,
    refused: u32,
    cost: f64,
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
        self.cost += 100.0 * f64::from(objectives.cost(&made.layout)) / f64::from(COST_WHOLE);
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

    fn cost(&self) -> f64 {
        self.cost / f64::from(self.maps.max(1))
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

/// Whether the objective generator's cost is under the original's, where both made maps.
fn beaten([original, objective]: &Pair) -> bool {
    objective.maps > 0 && original.maps > 0 && objective.cost() < original.cost()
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
            "\n| {first} | generator | maps | refused | tries lost | missed a bound | cost | with teleports | {names} | \
             worst of all |{}",
            more[0]
        );
        println!("|---|---|{}{}", "---:|".repeat(AIMS + 7), more[1]);
        for (name, pair) in rows {
            for (k, tally) in pair.iter().enumerate().filter(|(k, _)| self.run[*k]) {
                let mark = match k == 1 && self.run[0] && !beaten(pair) {
                    true => " **not under**",
                    false => "",
                };
                print!(
                    "| {name} | {} | {} | {} | {} | {} | {:.1}{mark} | {} |",
                    GENERATORS[k],
                    tally.maps,
                    tally.refused,
                    tally.lost,
                    tally.missed,
                    tally.cost(),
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

/// Exit (c): the cost under the original's for every template, and the teleports, the sizes and the
/// sea nearer their aims over all.
fn verdict(all: &Pair, templates: &BTreeMap<usize, Pair>, name: impl Fn(usize) -> String) {
    let above: Vec<String> = (templates.iter())
        .filter(|(_, pair)| !beaten(pair))
        .map(|(&k, [o, n])| format!("{} ({:.1} for {:.1})", name(k), n.cost(), o.cost()))
        .collect();
    println!(
        "\nExit (c): the cost under the original's for {} of {} templates, every water together{}",
        templates.len() - above.len(),
        templates.len(),
        match above.is_empty() {
            true => String::new(),
            false => format!("; not for {}", above.join(", ")),
        }
    );
    for aim in [
        LayoutObjective::Teleports,
        LayoutObjective::Size,
        LayoutObjective::WorstSize,
        LayoutObjective::Sea,
    ] {
        let [original, objective] = [&all[0], &all[1]].map(|t| t.mean(aim));
        println!(
            "- {} {objective:.1} for {original:.1}: {}",
            aim.name(),
            if objective < original {
                "nearer"
            } else {
                "NOT NEARER"
            }
        );
    }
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
        let mut o = preset.objectives(SIZES[case.size].0, case.levels == 1);
        o.work = (o.work as f64 * args.work) as u64;
        o.tries = args.tries.unwrap_or(o.tries);
        o
    };
    let all_cases = cases(&part, args.seeds, args.players);
    let taken: Vec<Case> = all_cases.into_iter().step_by(args.every).collect();
    let made = shared_out(&taken, |case| {
        let o = objectives(preset, case);
        [0, 1].map(|k| args.run[k].then(|| make(&core, &part, case, o, k == 0, args.whole)))
    });
    let mut all = Pair::default();
    let mut sizes: BTreeMap<(usize, usize), Pair> = BTreeMap::new();
    let mut waters: BTreeMap<(usize, usize), Pair> = BTreeMap::new();
    let mut templates: BTreeMap<usize, Pair> = BTreeMap::new();
    let mut halves: [BTreeMap<usize, Pair>; 2] = Default::default();
    let mut refused: BTreeMap<(usize, String), u32> = BTreeMap::new();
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
        for (k, made) in pair.iter().enumerate() {
            let why = match made {
                Some(Err(e)) => Some(e),
                Some(Ok(made)) => made.refused.as_ref(),
                None => None,
            };
            if let Some(why) = why {
                *refused.entry((k, why.clone())).or_default() += 1;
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
    for ((k, why), n) in refused {
        println!("- {} refused {n}: {why}", GENERATORS[k]);
    }
    let mut report = Report {
        run: args.run,
        whole: args.whole,
        baseline,
        looked: 0,
        lacks: Vec::new(),
    };
    let names = names(&part);
    report.table("", [("all".to_owned(), &all)].into_iter(), false);
    let rows = sizes
        .iter()
        .map(|(k, p)| (format!("{}, {}", SIZES[k.0].1, k.1 + 1), p));
    report.table("size, levels", rows, false);
    let rows = waters
        .iter()
        .map(|(k, p)| (format!("{}, {}", WATERS[k.0].1, k.1 + 1), p));
    report.table("water, levels", rows, true);
    for (half, first) in (halves.iter()).zip(["template, no water and normal", "template, islands"])
    {
        let rows = half.iter().map(|(&k, p)| (names[k].clone(), p));
        report.table(first, rows, true);
    }
    if args.run == [true; 2] {
        verdict(&all, &templates, |k| names[k].clone());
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
