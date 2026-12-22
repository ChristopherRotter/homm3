//! E30's float lab (decision 4): a variant lays the zones out, the ported steps 2 to 6 run on its
//! layout, phase 1's objectives score the outcome beside the original's own on the same cases.
//! Port-only, `base:faithful`, the SoD format.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --features lab --example lab -- \
//!     [--seeds 1] [--players 2] [--every 1] [--from 0] \
//!     [--variants original,input,hybrid,warm,port] [--work 1.0] [--tries 1] \
//!     [--tune border=6,hot=0.03] [--templates] [--whole] [--mixed] [--wet]
//! cargo run --release -p h3-pack-rmg --features lab --example lab -- --svg DIR --case 100 ...
//! cargo run --release -p h3-pack-rmg --features lab --example lab -- --integer [--every 1] [--work 1.0]
//! ```
//!
//! The cases are the baseline's (the example `layouts`); `--every` takes each so-many-th,
//! starting at the case `--from` (`--seeds 2 --every 2 --from 1`: second seeds alone). `--work`
//! scales the variants' work (1.0: about the original's own time per map size, decision 6's
//! budget). `--tries` splits that work into so many layouts and keeps the one whose map, measured at
//! step 6's end, costs least. `--templates` adds the table by template, `--whole` the kept layouts' whole
//! maps (what the later steps place on them). `--mixed` keeps to the
//! templates whose zones differ in base size, `--wet` to the maps with water. `--svg` draws one case, a
//! file per variant. `--integer` compares the port's model with the lab's ([`integer`]). `--tune
//! kinds=0.45` draws per map with normal water whether it is meant to have a sea ([`Tuning::kinds`]). A
//! variant's draws hang on the case alone, so a run repeats.
// An adapter's tool: threads and the wall-clock time, reported, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Instant;

use h3_content::Ruleset;
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{
    GenerateError, LabInput, LayoutMeasure, LayoutObjective, RmgRuleset, StepState, Trace, WORST,
    Water, ZoneGenerator, generate,
};

#[path = "../cases/mod.rs"]
mod cases;
mod input;
mod integer;
mod model;
mod port;
mod refine;
mod svg;

use cases::{Case, SIZES, WATER_LAND, WATERS, cases, mix, shared_out, water};
use model::{Cutter, Expected, Layout, Problem, Rng, Tuning, expected, meetings};

const AIMS: usize = LayoutObjective::ALL.len();

/// The provisional weights of the one number the variants are compared by, per objective of
/// [`LayoutObjective::ALL`]; an objective with nothing to measure leaves the mean.
const WEIGHTS: [(LayoutObjective, f64); 8] = [
    (LayoutObjective::Teleports, 4.0),
    (LayoutObjective::Unmade, 4.0),
    (LayoutObjective::Size, 2.0),
    (LayoutObjective::WorstSize, 1.0),
    (LayoutObjective::Spread, 1.0),
    (LayoutObjective::Levels, 1.0),
    (LayoutObjective::NoZone, 1.0),
    (LayoutObjective::Sea, 1.0),
];

/// The sea's target of a case, a share of level 0: its water's, or with [`Tuning::kinds`] and normal
/// water one of two kinds drawn from its seed, a sea of [`Tuning::much`] or none (0).
fn target(case: &Case, tuning: &Tuning) -> Option<f64> {
    let one = f64::from(case.sea()?) / f64::from(WORST);
    if tuning.kinds <= 0.0 || WATERS[case.water].0 != Water::Normal {
        return Some(one);
    }
    let draw = Rng(mix(u64::from(case.seed) ^ 0x5EA)).unit();
    Some(if draw < tuning.kinds {
        tuning.much
    } else {
        0.0
    })
}

/// The share of level 0's outermost cells that are water with land on the next cell inwards.
fn rim(state: &StepState<'_>) -> f64 {
    let (w, h, _) = state.cells.size();
    let wet = |[x, y]: [i32; 2]| {
        state
            .cells
            .get(x, y, 0)
            .is_some_and(|c| c.land() == WATER_LAND)
    };
    let across = (0..w).flat_map(|x| [([x, 0], [x, 1]), ([x, h - 1], [x, h - 2])]);
    let down = (0..h).flat_map(|y| [([0, y], [1, y]), ([w - 1, y], [w - 2, y])]);
    let rim = across
        .chain(down)
        .filter(|&(edge, next)| wet(edge) && !wet(next));
    rim.count() as f64 / f64::from(2 * (w + h))
}

/// The one number, the sea at the weight `sea`; `dry` is the sea's error of a map meant to have
/// none, which the objective does not measure.
fn cost(layout: &LayoutMeasure, sea: f64, dry: Option<f64>) -> f64 {
    let (mut sum, mut of) = (0.0, 0.0);
    for (objective, weight) in WEIGHTS {
        let weight = if objective == LayoutObjective::Sea {
            sea
        } else {
            weight
        };
        let m = layout.get(objective);
        if m.of > 0 {
            sum += weight * f64::from(m.score()) / 100.0;
            of += weight;
        }
    }
    if let Some(error) = dry {
        sum += sea * 100.0 * error;
        of += sea;
    }
    sum / of
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Variant {
    /// Step 1's own layout.
    Original,
    /// The input's approach ([`input`]).
    Input,
    /// The input's stage 1, then the annealing on the objectives ([`refine`]).
    Hybrid,
    /// Step 1's own layout, then the annealing on the objectives.
    Warm,
    /// The engine's objective generator ([`port`]).
    Port,
}

const VARIANTS: [(&str, Variant); 5] = [
    ("original", Variant::Original),
    ("input", Variant::Input),
    ("hybrid", Variant::Hybrid),
    ("warm", Variant::Warm),
    ("port", Variant::Port),
];

/// The trace that lays the zones out by a variant and measures step 6's end.
struct Lab<'a> {
    variant: Variant,
    tuning: Tuning,
    /// The site pairs a variant may look at.
    work: u64,
    seed: u64,
    title: Option<&'a str>,
    /// The sea's target ([`target`]).
    target: Option<f64>,
    ms: f64,
    expected: (Expected, Vec<[bool; 2]>),
    layout: Option<LayoutMeasure>,
    /// Level 0's share of water, its rim ([`rim`]), and the factor of the zones' sizes.
    water: f64,
    rim: f64,
    factor: f64,
    picture: Option<String>,
    /// The step the run stops after.
    stop: Option<u8>,
}

impl Trace for Lab<'_> {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(&mut self, input: LabInput<'_>, zones: &mut [ZoneGenerator]) {
        let start = Instant::now();
        let mut problem = Problem::new(&input, zones, self.tuning);
        problem.sea = self.target;
        let layout = match self.variant {
            Variant::Original | Variant::Port => {
                self.expected = expect(problem, zones);
                return;
            }
            Variant::Input => input::lay_out(&problem, self.work, self.seed),
            Variant::Hybrid => {
                let first = (self.work as f64 * self.tuning.split) as u64;
                let from = input::connected(&problem, first, self.seed);
                refine::refine(&problem, from, self.work - first, self.seed)
            }
            Variant::Warm => {
                let from = Layout::of(zones, &problem);
                refine::refine(&problem, from, self.work, self.seed)
            }
        };
        self.ms = start.elapsed().as_secs_f64() * 1e3;
        layout.write(&problem, zones);
        self.factor = layout.factor;
        self.expected = expect(problem, zones);
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            // A map meant dry has no target the objective could take.
            let aim = self.target.filter(|t| *t > 0.0);
            let aim = aim.map(|t| (t * f64::from(WORST)).round() as u16);
            self.layout = LayoutMeasure::new(&state, aim);
            self.water = water(&state);
            self.rim = rim(&state);
            let dry = self.sea().dry(&self.tuning);
            if let (Some(title), Some(layout)) = (self.title, &self.layout) {
                let title = format!("{title}, cost {:.1}", cost(layout, self.tuning.sea, dry));
                self.picture = Some(svg::draw(&state, layout, &title));
            }
        }
    }

    fn stop_after(&self) -> Option<u8> {
        self.stop
    }
}

impl Lab<'_> {
    fn sea(&self) -> Sea {
        Sea {
            share: self.water,
            rim: self.rim,
            target: self.target,
            model: self.expected.0.water,
            factor: self.factor,
        }
    }
}

/// The model's word on what step 1's zone generators hold: their sizes, whoever laid them out.
fn expect(mut problem: Problem, zones: &[ZoneGenerator]) -> (Expected, Vec<[bool; 2]>) {
    problem.size = zones.iter().map(|g| f64::from(g.size)).collect();
    let layout = Layout {
        factor: 1.0,
        ..Layout::of(zones, &problem)
    };
    let mut cells = Vec::new();
    Cutter::default().cells(&problem, &layout, None, &mut cells);
    (
        expected(&problem, &layout, &cells),
        meetings(&problem, &layout, &cells),
    )
}

/// The original's median time per map, in ms, by size and levels (`E30-baseline.md` section 5):
/// what decision 6's budget leaves a layout.
const ORIGINAL_MS: [[f64; 2]; 4] = [[22.0, 36.0], [125.0, 159.0], [265.0, 380.0], [515.0, 689.0]];
/// The site pairs a layout looks at per ms, about, on the baseline's machine.
const PAIRS_PER_MS: f64 = 100_000.0;

struct Outcome {
    ms: f64,
    expected: (Expected, Vec<[bool; 2]>),
    layout: LayoutMeasure,
    sea: Sea,
    picture: Option<String>,
    whole: Option<Whole>,
}

/// What the later steps place on a layout.
#[derive(Clone, Copy)]
struct Whole {
    towns: usize,
    mines: usize,
    objects: usize,
}

/// How a variant works.
#[derive(Clone, Copy)]
struct Plan {
    /// A share of the budget, and into how many tries it is split.
    work: f64,
    tries: u64,
    tuning: Tuning,
    whole: bool,
}

/// A case's map by `variant`: of the plan's tries the one of the least cost.
fn run(
    core: &Ruleset,
    part: &RmgRuleset,
    case: &Case,
    variant: Variant,
    plan: Plan,
    title: Option<&str>,
) -> Result<Outcome, String> {
    let work = plan.work * ORIGINAL_MS[case.size][case.levels] * PAIRS_PER_MS;
    if variant == Variant::Port {
        return port::run(core, part, case, plan, work as u64);
    }
    let mut best: Result<(u64, Outcome), String> = Err("no try".to_owned());
    let mut ms = 0.0;
    // The original's next tries are other seeds' maps of the same template and settings.
    let seed = |k| match (variant, k) {
        (Variant::Original, 1..) => case.again(part, k),
        _ => case.seed,
    };
    let lab = |k: u64, stop| Lab {
        variant,
        tuning: plan.tuning,
        work: (work / plan.tries as f64) as u64,
        seed: mix(k << 40 | u64::from(case.seed) << 8 | variant as u64),
        title,
        target: target(case, &plan.tuning),
        ms: 0.0,
        expected: Default::default(),
        layout: None,
        water: 0.0,
        rim: 0.0,
        factor: 1.0,
        picture: None,
        stop,
    };
    let value = |o: &Outcome| cost(&o.layout, plan.tuning.sea, o.sea.dry(&plan.tuning));
    for k in 0..plan.tries {
        let mut lab = lab(k, Some(6));
        let start = Instant::now();
        let end = generate(core, part, &case.settings(), seed(k), &mut lab);
        // The steps of one map are the original's own time.
        ms += match k {
            0 => lab.ms,
            _ => start.elapsed().as_secs_f64() * 1e3,
        };
        let outcome = match end {
            Err(GenerateError::Stopped { .. }) => Ok(Outcome {
                ms: 0.0,
                sea: lab.sea(),
                expected: lab.expected,
                layout: lab.layout.expect("measured at step 6"),
                picture: lab.picture,
                whole: None,
            }),
            Err(e) => Err(e.to_string()),
            Ok(_) => Err("not stopped".to_owned()),
        };
        let better = match (&outcome, &best) {
            (Ok(new), Ok((_, old))) => value(new) < value(old),
            (new, old) => new.is_ok() || old.is_err(),
        };
        if better {
            best = outcome.map(|o| (k, o));
        }
    }
    let (k, best) = best?;
    let whole = if plan.whole {
        let map = generate(core, part, &case.settings(), seed(k), &mut lab(k, None))
            .map_err(|e| e.to_string())?;
        Some(Whole {
            towns: map.placed.towns.len(),
            mines: map.mined.mines.len(),
            objects: map.objects.placed().len(),
        })
    } else {
        None
    };
    Ok(Outcome { ms, whole, ..best })
}

/// The share of water under which a map counts as one without a sea.
const DRY: f64 = 0.01;
/// The share under which it counts as one with a small sea, and over which with a large one.
const LITTLE: f64 = 0.15;
const MUCH: f64 = 0.3;

/// A map's sea: level 0's share of water, its target, the model's estimate, and the factor of the
/// zones' sizes that made it.
#[derive(Clone, Copy)]
struct Sea {
    share: f64,
    rim: f64,
    target: Option<f64>,
    model: f64,
    factor: f64,
}

impl Sea {
    fn error(&self, tuning: &Tuning) -> f64 {
        (self.target).map_or(0.0, |target| tuning.sea_error(self.share, target))
    }

    /// The error of a map meant to have no sea.
    fn dry(&self, tuning: &Tuning) -> Option<f64> {
        (self.target == Some(0.0)).then(|| self.error(tuning))
    }
}

/// The means of a group of maps.
#[derive(Default, Clone)]
struct Tally {
    maps: u32,
    refused: u32,
    /// The cost, and the cost without the sea.
    cost: f64,
    dry: f64,
    /// The sea's errors, each map's against its own target.
    wrong: f64,
    ms: Vec<f64>,
    sums: [f64; AIMS],
    of: [u32; AIMS],
    /// The maps with a teleport.
    hit: u32,
    /// The model's expectations, summed.
    expected: [f64; 8],
    /// By the model's word (one level or two, the zones apart or meeting): the connections,
    /// those whose zones meet on the map, those by monoliths.
    ways: [[u32; 3]; 4],
    sea: Vec<Sea>,
    /// The least zone's land and target, in cells, then a whole map's towns, mines and objects.
    least: [f64; 2],
    whole: [f64; 3],
}

impl Tally {
    fn add(&mut self, o: &Outcome, tuning: &Tuning) {
        self.maps += 1;
        self.cost += cost(&o.layout, tuning.sea, o.sea.dry(tuning));
        self.wrong += o.sea.error(tuning);
        self.ms.push(o.ms);
        self.sea.push(o.sea);
        self.dry += cost(&o.layout, 0.0, None);
        for (k, m) in o.layout.measured.iter().enumerate() {
            if m.of > 0 {
                self.of[k] += 1;
                self.sums[k] += f64::from(m.score()) / 100.0;
            }
        }
        let (e, meetings) = &o.expected;
        for (c, &[across, meet]) in o.layout.connections.iter().zip(meetings) {
            let row = &mut self.ways[usize::from(across) * 2 + usize::from(meet)];
            row[0] += 1;
            row[1] += u32::from(c.meets);
            row[2] += u32::from(c.teleported());
        }
        let e = [
            e.miss, e.size, e.worst, e.spread, e.levels, e.no_zone, e.sea, e.risk,
        ];
        for (sum, v) in self.expected.iter_mut().zip(e) {
            *sum += 100.0 * v;
        }
        let least = (o.layout.zones.iter()).min_by_key(|z| (z.target, z.zone));
        let least = least.map_or([0, 0], |z| [z.land, z.target]).map(f64::from);
        let whole = (o.whole).map_or([0; 3], |w| [w.towns, w.mines, w.objects]);
        (0..2).for_each(|k| self.least[k] += least[k]);
        (0..3).for_each(|k| self.whole[k] += whole[k] as f64);
        self.hit += u32::from(o.layout.get(LayoutObjective::Teleports).value > 0);
    }

    fn row(&mut self) -> String {
        let maps = f64::from(self.maps.max(1));
        let [cost, dry] = [self.cost, self.dry].map(|c| c / maps);
        let mut out = format!("{} | {} | {cost:.1} | {dry:.1}", self.maps, self.refused);
        self.ms.sort_by(f64::total_cmp);
        let ms = self.ms.get(self.ms.len() / 2).copied().unwrap_or(0.0);
        out += &format!(" | {ms:.0} | {:.0}", 100.0 * f64::from(self.hit) / maps);
        for k in 0..AIMS {
            out += &match self.of[k] {
                0 => " | –".to_owned(),
                n => format!(" | {:.1}", self.sums[k] / f64::from(n)),
            };
        }
        out
    }

    /// Level 0's water in per cent, its distance to the target, the model's estimate against it, the
    /// maps next to dry, and the factor of the zones' sizes on the others: it does nothing for a sea
    /// that no factor makes.
    fn sea_row(&self) -> String {
        // An empty sum is -0.
        let mean = |of: &[f64]| (of.iter().sum::<f64>() + 0.0) / of.len().max(1) as f64;
        let quarters = |of: &[f64]| {
            let mut all = of.to_vec();
            all.sort_by(f64::total_cmp);
            [0, 1, 2, 3, 4].map(|k| {
                let at = (k * all.len() / 4).min(all.len().saturating_sub(1));
                all.get(at).copied().unwrap_or(0.0)
            })
        };
        let each = |of: &dyn Fn(&Sea) -> f64| self.sea.iter().map(of).collect::<Vec<f64>>();
        let share = each(&|s| s.share);
        let mut shares = vec![mean(&share)];
        shares.extend(quarters(&share));
        shares.push(mean(&each(&|s| (s.share - s.target.unwrap_or(0.0)).abs())));
        shares.push(mean(&each(&|s| s.model - s.share)));
        shares.push(mean(&each(&|s| (s.model - s.share).abs())));
        let wet = self.sea.iter().filter(|s| s.share >= DRY);
        let factor: Vec<f64> = wet.clone().map(|s| s.factor).collect();
        let rim = 100.0 * mean(&wet.map(|s| s.rim).collect::<Vec<f64>>());
        let mut factors = vec![mean(&factor)];
        factors.extend(&quarters(&factor)[1..4]);
        let shares: Vec<_> = shares.iter().map(|v| format!("{:.1}", 100.0 * v)).collect();
        let factors: Vec<_> = factors.iter().map(|v| format!("{v:.2}")).collect();
        let dry = self.sea.len() - factor.len();
        let count = |of: &dyn Fn(f64) -> bool| self.sea.iter().filter(|s| of(s.share)).count();
        let little = count(&|share| (DRY..LITTLE).contains(&share));
        let much = count(&|share| share > MUCH);
        let error = 100.0 * self.wrong / self.sea.len().max(1) as f64;
        format!(
            "{} | {error:.1} | {dry} | {little} | {much} | {rim:.0} | {}",
            shares.join(" | "),
            factors.join(" | ")
        )
    }

    /// The zone of the least target, and the whole maps' content.
    fn content(&self) -> String {
        let maps = f64::from(self.maps.max(1));
        let means = (self.least.iter().chain(&self.whole)).map(|v| format!("{:.1}", v / maps));
        means.collect::<Vec<_>>().join(" | ")
    }
}

fn sea_header(first: &str) {
    println!(
        "\n| {first} | variant | sea: mean % | least | quarter | median | three quarters | greatest | off the target | the model: over by | off by | error | maps under 1 % | 1 to 15 % | over 30 % | the others' rim % of the edge | their factor: mean | quarter | median | three quarters |"
    );
    println!("|---|---|{}", "---:|".repeat(18));
}

fn header(first: &str) {
    let names: Vec<&str> = LayoutObjective::ALL.map(LayoutObjective::name).to_vec();
    println!(
        "\n| {first} | variant | maps | refused | cost | without the sea | ms | with teleports | {} |",
        names.join(" | ")
    );
    println!("|---|---|{}", "---:|".repeat(AIMS + 6));
}

struct Args {
    seeds: u64,
    players: Option<u8>,
    every: usize,
    from: usize,
    variants: Vec<(&'static str, Variant)>,
    plan: Plan,
    templates: bool,
    mixed: bool,
    wet: bool,
    svg: Option<(String, usize)>,
    integer: bool,
    integer_moves: Option<u32>,
}

fn args() -> Option<Args> {
    let mut out = Args {
        seeds: 1,
        players: None,
        every: 1,
        from: 0,
        variants: VARIANTS.to_vec(),
        plan: Plan {
            work: 1.0,
            tries: 1,
            tuning: Tuning::default(),
            whole: false,
        },
        templates: false,
        mixed: false,
        wet: false,
        svg: None,
        integer: false,
        integer_moves: None,
    };
    let (mut dir, mut case) = (None, None);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--templates" {
            out.templates = true;
            continue;
        }
        if arg == "--mixed" {
            out.mixed = true;
            continue;
        }
        if arg == "--integer" {
            out.integer = true;
            continue;
        }
        if arg == "--wet" {
            out.wet = true;
            continue;
        }
        if arg == "--whole" {
            out.plan.whole = true;
            continue;
        }
        let value = args.next()?;
        match arg.as_str() {
            "--seeds" => out.seeds = value.parse().ok()?,
            "--players" => out.players = Some(value.parse().ok().filter(|p| (2..=8).contains(p))?),
            "--every" => out.every = value.parse().ok().filter(|&n| n > 0)?,
            "--from" => out.from = value.parse().ok()?,
            "--work" => out.plan.work = value.parse().ok()?,
            "--tries" => out.plan.tries = value.parse().ok().filter(|&n| n > 0)?,
            "--variants" => {
                out.variants = (value.split(','))
                    .map(|v| VARIANTS.into_iter().find(|(name, _)| *name == v))
                    .collect::<Option<_>>()?;
            }
            "--tune" => {
                for pair in value.split(',') {
                    let (name, v) = pair.split_once('=')?;
                    out.plan.tuning.set(name, v.parse().ok()?)?;
                }
            }
            "--integer-moves" => out.integer_moves = Some(value.parse().ok()?),
            "--svg" => dir = Some(value),
            "--case" => case = Some(value.parse().ok()?),
            _ => return None,
        }
    }
    out.svg = match (dir, case) {
        (Some(dir), Some(case)) => Some((dir, case)),
        (None, None) => None,
        _ => return None,
    };
    Some(out)
}

fn name(part: &RmgRuleset, case: &Case) -> String {
    let template = part.templates()[case.template].name.replace('\n', " ");
    let (size, water) = (SIZES[case.size].1, WATERS[case.water].1);
    format!("{template}, {size}{}, {water}", case.levels + 1)
}

fn main() -> ExitCode {
    let Some(args) = args() else {
        eprintln!("usage: see the example's head");
        return ExitCode::FAILURE;
    };
    let (core, part) = match compile_with_core(&ORIGINAL_PACKS, "base:faithful") {
        Ok(rules) => rules,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let cases = cases(&part, args.seeds, args.players);
    if let Some((dir, k)) = &args.svg {
        let Some(case) = cases.get(*k) else {
            eprintln!("{} cases", cases.len());
            return ExitCode::FAILURE;
        };
        for (variant_name, variant) in &args.variants {
            let title = format!("{}, seed {}: {variant_name}", name(&part, case), case.seed);
            let out = run(&core, &part, case, *variant, args.plan, Some(&title));
            match out.map(|o| o.picture.expect("asked for")) {
                Ok(picture) => {
                    let path = format!("{dir}/{k}-{variant_name}.svg");
                    std::fs::write(&path, picture).expect("written");
                    println!("{path}");
                }
                Err(e) => println!("{title}: {e}"),
            }
        }
        return ExitCode::SUCCESS;
    }
    let mixed = |case: &Case| {
        let zones = &part.templates()[case.template].zones;
        zones.iter().any(|z| z.base_size != zones[0].base_size)
    };
    let taken: Vec<(usize, Case)> = (cases.into_iter().enumerate())
        .filter(|(_, case)| (!args.mixed || mixed(case)) && (!args.wet || case.sea().is_some()))
        .skip(args.from)
        .step_by(args.every)
        .collect();
    if args.integer {
        integer::report(&core, &part, &taken, args.plan.work);
        return ExitCode::SUCCESS;
    }
    if let Some(moves) = args.integer_moves {
        let integers = args.variants[0].1 == Variant::Original;
        integer::moves(&core, &part, &taken, moves, integers);
        return ExitCode::SUCCESS;
    }
    let mut all: BTreeMap<usize, Tally> = BTreeMap::new();
    let mut settings: BTreeMap<(usize, usize, usize), Tally> = BTreeMap::new();
    let mut sizes: BTreeMap<(usize, usize, usize), Tally> = BTreeMap::new();
    let mut waters: BTreeMap<(usize, usize, usize), Tally> = BTreeMap::new();
    let mut kinds: BTreeMap<(bool, usize, usize), Tally> = BTreeMap::new();
    let mut templates: BTreeMap<(usize, usize), Tally> = BTreeMap::new();
    let mut refused: BTreeMap<(usize, String), Vec<usize>> = BTreeMap::new();
    let outcomes = shared_out(&taken, |(_, case)| {
        (args.variants.iter())
            .map(|(_, v)| run(&core, &part, case, *v, args.plan, None))
            .collect::<Vec<_>>()
    });
    for ((k, case), row) in taken.iter().zip(outcomes) {
        for (v, outcome) in row.into_iter().enumerate() {
            let tallies = [
                all.entry(v).or_default(),
                settings.entry((case.water, case.levels, v)).or_default(),
                sizes.entry((case.size, case.levels, v)).or_default(),
                waters.entry((case.water, case.size, v)).or_default(),
                templates.entry((case.template, v)).or_default(),
            ];
            match &outcome {
                Ok(o) => {
                    let tuning = &args.plan.tuning;
                    tallies.into_iter().for_each(|t| t.add(o, tuning));
                    if WATERS[case.water].0 == Water::Normal {
                        let meant = (o.sea.target == Some(0.0), case.levels, v);
                        kinds.entry(meant).or_default().add(o, tuning);
                    }
                }
                Err(e) => {
                    tallies.into_iter().for_each(|t| t.refused += 1);
                    refused.entry((v, e.clone())).or_default().push(*k);
                }
            }
        }
    }
    println!(
        "{} cases, work {}, {} tries, {:?}",
        taken.len(),
        args.plan.work,
        args.plan.tries,
        args.plan.tuning
    );
    for ((v, why), cases) in &refused {
        let some: Vec<String> = cases.iter().take(5).map(usize::to_string).collect();
        println!(
            "- {} refused {}: {why} (cases {} …)",
            args.variants[*v].0,
            cases.len(),
            some.join(", ")
        );
    }
    let variant = |v: &usize| args.variants[*v].0;
    println!(
        "\n| the model's word | miss | size | worst | spread | levels | no_zone | sea | risk |"
    );
    println!("|---|{}", "---:|".repeat(8));
    for (v, t) in &all {
        let means = t
            .expected
            .map(|s| format!("{:.1}", s / f64::from(t.maps.max(1))));
        println!("| {} | {} |", variant(v), means.join(" | "));
    }
    println!("\n| connections by the model | levels, meet | all | meet on the map | teleport |");
    println!("|---|---|{}", "---:|".repeat(3));
    for (v, t) in &all {
        for (k, [n, meet, teleport]) in t.ways.iter().enumerate() {
            let part = |m: u32| 100.0 * f64::from(m) / f64::from((*n).max(1));
            let row = ["one, no", "one, yes", "two, no", "two, yes"][k];
            println!(
                "| {} | {row} | {n} | {:.1} % | {:.1} % |",
                variant(v),
                part(*meet),
                part(*teleport)
            );
        }
    }
    let wet = |water: usize| WATERS[water].0 != Water::None;
    sea_header("water, levels");
    for ((water, levels, v), t) in settings.iter().filter(|(k, _)| wet(k.0)) {
        let (name, of) = (WATERS[*water].1, levels + 1);
        println!("| {name}, {of} | {} | {} |", variant(v), t.sea_row());
    }
    sea_header("water, size");
    for ((water, size, v), t) in waters.iter().filter(|(k, _)| wet(k.0)) {
        let (name, of) = (WATERS[*water].1, SIZES[*size].1);
        println!("| {name}, {of} | {} | {} |", variant(v), t.sea_row());
    }
    if args.plan.tuning.kinds > 0.0 {
        sea_header("normal, meant, levels");
        for ((dry, levels, v), t) in &kinds {
            let (name, of) = (if *dry { "dry" } else { "a sea" }, levels + 1);
            println!(
                "| normal, {name}, {of} | {} | {} |",
                variant(v),
                t.sea_row()
            );
        }
    }
    header("all");
    for (v, t) in &mut all {
        println!("| all | {} | {} |", variant(v), t.row());
    }
    header("water, levels");
    for ((water, levels, v), t) in &mut settings {
        println!(
            "| {}, {} | {} | {} |",
            WATERS[*water].1,
            levels + 1,
            variant(v),
            t.row()
        );
    }
    header("size, levels");
    for ((size, levels, v), t) in &mut sizes {
        println!(
            "| {}, {} | {} | {} |",
            SIZES[*size].1,
            levels + 1,
            variant(v),
            t.row()
        );
    }
    if args.templates {
        header("template");
        for ((template, v), t) in &mut templates {
            let name = part.templates()[*template].name.replace('\n', " ");
            println!("| {name} | {} | {} |", variant(v), t.row());
        }
    }
    if args.plan.whole {
        println!(
            "\n| template | variant | maps | refused | least zone | its target | towns | mines | objects |"
        );
        println!("|---|---|{}", "---:|".repeat(7));
        for (v, t) in &all {
            println!(
                "| all | {} | {} | {} | {} |",
                variant(v),
                t.maps,
                t.refused,
                t.content()
            );
        }
        for ((template, v), t) in &templates {
            let name = part.templates()[*template].name.replace('\n', " ");
            println!(
                "| {name} | {} | {} | {} | {} |",
                variant(v),
                t.maps,
                t.refused,
                t.content()
            );
        }
    }
    ExitCode::SUCCESS
}
