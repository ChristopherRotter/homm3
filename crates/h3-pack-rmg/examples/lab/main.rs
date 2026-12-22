//! E30's float lab (decision 4): a variant lays the zones out, the ported steps 2 to 6 run on its
//! layout, phase 1's objectives score the outcome beside the original's own on the same cases.
//! Port-only, `base:faithful`, the SoD format.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --features lab --example lab -- \
//!     [--seeds 1] [--players 2] [--every 1] [--from 0] \
//!     [--variants original,input,hybrid,warm,drawn,symmetric,aimed,power,port] \
//!     [--work 1.0] [--tries 1] [--tune border=6,hot=0.03] [--templates] [--whole] \
//!     [--mixed] [--wet] [--only NAME;NAME] [--salt 0] [--charge] [--fast] [--rows] [--dump FILE] \
//!     [--judge REFERENCE,SCALE] [--obstacles WAYS --draws 1 --gaps moves=300 --rd steps=3000 --pictures DIR]
//! cargo run --release -p h3-pack-rmg --features lab --example lab -- --svg DIR --case 100 ...
//! cargo run --release -p h3-pack-rmg --features lab --example lab -- --integer [--every 1] [--work 1.0]
//! ```
//!
//! The cases are the baseline's (the example `layouts`); `--every` takes each so-many-th,
//! starting at the case `--from` (`--seeds 2 --every 2 --from 1`: second seeds alone). `--work`
//! scales the variants' work (1.0: about the original's own time per map size, decision 6's
//! budget). `--tries` splits that work into so many layouts and keeps the one whose map, measured at
//! step 6's end, costs least; with `--charge` the tries after the first pay for their steps 3 to 6 out
//! of that work. `--templates` adds the table by template, `--whole` the kept layouts' whole
//! maps (what the later steps place on them). `--mixed` keeps to the
//! templates whose zones differ in base size, `--wet` to the maps with water, `--only` to the templates
//! named (two of one name are both taken). `--svg` draws one case, a
//! file per variant. `hybrid+repair` is a variant with increment 3's borders ([`borders`]), any of
//! their names after a `+`; what they tune takes a `b.` (`--tune b.contact=8`), what `aimed` tunes
//! an `a.`. `--integer` compares the port's model with the lab's ([`integer`]). `--tune
//! kinds=0.45` draws per map with normal water whether it is meant to have a sea ([`Tuning::kinds`]). A
//! variant's draws hang on the case and `--salt` alone, so a run repeats. `--fast` stops a map after step
//! 2 and takes its measure from there ([`drawn`]): some times faster, nearly the same numbers, for
//! tuning; it adds how alike the players are served ([`fair`]), by the motion of the map the variant
//! `symmetric` keeps ([`symmetry`]). `--dump` writes the maps one by one ([`dump`]), `--rows` a line per
//! map to the standard error as soon as it is done, so a long run that is stopped keeps what it had.
//! `--judge` finishes the maps and judges them by phase 2's measures too, the look and the balance
//! ([`judge`]); its two files are `look measure`'s: `--seeds 4` and `--again 1`. The reference has the
//! cases' own first four seeds, so take the fifth: `--seeds 5 --from 4`, `--every` a multiple of 5.
//! `--obstacles` redraws the first variant's obstacles, a line per map ([`obstacles`]).
// An adapter's tool: threads and the wall-clock time, reported, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Instant;

use h3_content::Ruleset;
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{
    GenerateError, GeneratedMap, LabCell, LabInput, LabPartition, LabSite, LayoutMeasure,
    LayoutObjective, RmgRuleset, StepState, Trace, WORST, Water, Way, ZoneGenerator, generate,
};

mod aimed;
mod borders;
#[path = "../look/canvas.rs"]
#[allow(dead_code)] // The look's, for the judge, which reads no map files.
mod canvas;
#[path = "../cases/mod.rs"]
mod cases;
#[path = "../look/borders.rs"]
mod course;
mod drawn;
mod dump;
mod embed;
mod fair;
mod fast;
mod gaps;
mod input;
mod integer;
mod judge;
mod model;
mod objects;
mod obstacles;
mod options;
mod outline;
#[path = "../look/picture.rs"]
mod picture;
mod port;
mod power;
#[path = "../look/record.rs"]
#[allow(dead_code)]
mod record;
mod refine;
mod repair;
#[path = "../look/score.rs"]
#[allow(dead_code)]
mod score;
mod search;
#[path = "../look/shape.rs"]
mod shape;
#[path = "../look/stats.rs"]
mod stats;
mod svg;
mod symmetry;
mod turing;

use borders::{Borders, Contact, Style};
use cases::{Case, SIZES, WATER_LAND, WATERS, cases, mix, shared_out, water};
use drawn::Drawn;
use fair::Fair;
use judge::{Judge, Judged};
use model::{Cutter, Expected, Layout, Problem, Rng, Tuning, expected, meetings};
use outline::Look;

/// Water's terrain, as a zone generator holds it.
const WATER: i32 = 8;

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
    /// `hybrid` from several starts, then a descent on the maps step 2 draws ([`search`]).
    Drawn,
    /// The same among the layouts that treat the players alike ([`symmetry`]), where the
    /// template's graph has any.
    Symmetric,
    /// `hybrid`'s search for a layout to be repaired ([`aimed`]).
    Aimed,
    /// The same over power diagrams.
    Power,
    /// The engine's objective generator ([`port`]).
    Port,
}

impl Variant {
    /// Its number in a run's seed. The two pairs share theirs: they were numbered apart on two
    /// branches, and their records' figures repeat only so.
    fn stream(self) -> u64 {
        match self {
            Self::Drawn | Self::Aimed => 4,
            Self::Symmetric | Self::Power => 5,
            other => other as u64,
        }
    }
}

const VARIANTS: [(&str, Variant); 9] = [
    ("original", Variant::Original),
    ("input", Variant::Input),
    ("hybrid", Variant::Hybrid),
    ("warm", Variant::Warm),
    ("drawn", Variant::Drawn),
    ("symmetric", Variant::Symmetric),
    ("aimed", Variant::Aimed),
    ("power", Variant::Power),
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
    /// The map step 2 draws, for the dump alone.
    drawn: Option<(Drawn, Expected)>,
    dumped: bool,
    /// The motions of the map a symmetric layout keeps.
    symmetry: Option<String>,
    fair: Option<Fair>,
    layout: Option<LayoutMeasure>,
    /// Level 0's share of water, its rim ([`rim`]), and the factor of the zones' sizes.
    water: f64,
    rim: f64,
    factor: f64,
    picture: Option<String>,
    /// The step the run stops after.
    stop: Option<u8>,
    borders: Borders,
    aim: aimed::Tuning,
    strays: usize,
    look: Vec<Look>,
    /// The try, and the case's layouts so far, by variant and try: the borders do not change them.
    of_try: u64,
    laid: &'a Laid,
}

/// The layouts a case has so far, with their symmetries, by variant, try and what of the borders
/// the search saw.
type Laid = RefCell<BTreeMap<(u8, u64, Style), (Layout, Option<String>)>>;

impl<'a> Lab<'a> {
    /// The trace for a case's try `k` by a variant, which may look at `work` site pairs.
    fn new(
        case: &Case,
        (variant, style): (Variant, Style),
        plan: Plan,
        (k, work): (u64, u64),
        stop: Option<u8>,
        title: Option<&'a str>,
        laid: &'a Laid,
    ) -> Self {
        Lab {
            variant,
            tuning: plan.tuning,
            work,
            seed: mix(plan.salt << 48 | k << 40 | u64::from(case.seed) << 8 | variant.stream()),
            title,
            target: target(case, &plan.tuning),
            ms: 0.0,
            expected: Default::default(),
            drawn: None,
            dumped: plan.dumped,
            symmetry: None,
            fair: None,
            layout: None,
            water: 0.0,
            rim: 0.0,
            factor: 1.0,
            picture: None,
            stop,
            borders: Borders::new(
                style,
                plan.borders,
                mix(plan.salt << 48 | k << 40 | u64::from(case.seed)),
            ),
            aim: plan.aim,
            strays: 0,
            look: Vec::new(),
            of_try: k,
            laid,
        }
    }
}

impl Lab<'_> {
    /// The zones laid out by the variant.
    fn place(&mut self, input: &LabInput<'_>, zones: &mut [ZoneGenerator]) {
        let start = Instant::now();
        let mut problem = Problem::new(input, zones, self.tuning);
        problem.sea = self.target;
        let seen = (self.tuning.search.seen > 0.0).then_some(self.borders.style);
        let key = (self.variant as u8, self.of_try, seen.unwrap_or_default());
        let laid = self.laid.borrow().get(&key).cloned();
        let layout = match self.variant {
            _ if laid.is_some() => {
                let (layout, symmetry) = laid.expect("just seen");
                self.symmetry = symmetry;
                layout
            }
            Variant::Original | Variant::Port => {
                self.expected = expect(problem, zones);
                return;
            }
            Variant::Aimed => aimed::lay_out(&problem, &self.aim, self.work, self.seed),
            Variant::Power => aimed::weighted(&problem, &self.aim, self.work, self.seed),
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
            Variant::Drawn | Variant::Symmetric => {
                let alike = self.variant == Variant::Symmetric;
                let (work, seed) = (self.work, self.seed);
                let start = (input, &*zones, &self.borders);
                let (layout, symmetry) = search::lay_out(&problem, start, alike, work, seed);
                self.symmetry = symmetry.map(|s| s.name());
                layout
            }
        };
        self.ms = start.elapsed().as_secs_f64() * 1e3;
        let kept = (layout.clone(), self.symmetry.clone());
        self.laid.borrow_mut().insert(key, kept);
        layout.write(&problem, zones);
        self.factor = layout.factor;
        self.expected = expect(problem, zones);
    }
}

impl Trace for Lab<'_> {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(&mut self, input: LabInput<'_>, zones: &mut [ZoneGenerator]) {
        self.place(&input, zones);
        if self.dumped {
            let problem = Problem::new(&input, zones, self.tuning);
            let layout = Layout::of(zones, &problem);
            let mut borders = self.borders.again();
            self.drawn = (input.probe.draw(zones, &mut borders)).map(|(cells, _)| {
                let drawn = Drawn::new(&problem, &cells);
                let e = drawn.expected(&problem, &layout);
                self.fair = fair::fair(&problem, &drawn);
                (drawn, e)
            });
        }
    }

    fn redraws(&self) -> bool {
        true
    }

    fn sites(&mut self, input: LabPartition<'_>, sites: &[LabSite]) -> Vec<i64> {
        self.borders.sites(&input, sites)
    }

    fn bend(&mut self, zones: (usize, Option<usize>), ends: [[i32; 2]; 2]) -> i32 {
        self.borders.bend(zones, ends)
    }

    fn redraw(&mut self, input: LabPartition<'_>, cells: &mut [LabCell]) {
        self.borders.redraw(&input, cells);
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            self.look = outline::outlines(&state);
            self.strays = strays(&state);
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

/// The connections of water zones (step 2's) that step 6 made by monoliths.
fn strays(state: &StepState<'_>) -> usize {
    let of = |k: usize| state.zones.get(k).is_some_and(|g| g.terrain == WATER);
    let ways = state.connected.map_or(&[][..], |c| &c.ways);
    let all = state.template.connections.iter().zip(ways);
    let stray = |w: &Way| matches!(w, Way::Monoliths | Way::BrokenMonoliths);
    all.filter(|(c, w)| c.zones.iter().any(|&k| of(k)) && w.iter().any(stray))
        .count()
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

/// What steps 3 to 6 cost, about, in million site pairs, by water, size and levels: a try after the
/// first runs them once more (callgrind's instructions on two cases each, 135 of them a pair).
const STEPS_PAIRS: [[[f64; 2]; 4]; 3] = [
    [[0.21, 0.38], [0.71, 1.64], [2.0, 4.5], [4.7, 8.0]],
    [[0.22, 0.37], [0.86, 1.68], [3.3, 4.7], [5.1, 11.1]],
    [[0.34, 0.58], [2.3, 1.9], [4.4, 6.6], [21.4, 17.0]],
];

struct Outcome {
    ms: f64,
    expected: (Expected, Vec<[bool; 2]>),
    drawn: Option<(Drawn, Expected)>,
    symmetry: Option<String>,
    fair: Option<Fair>,
    layout: LayoutMeasure,
    sea: Sea,
    picture: Option<String>,
    whole: Option<Whole>,
    look: Vec<Look>,
    contacts: Vec<Contact>,
    /// Step 2's connections of the water zones that monoliths made.
    strays: usize,
    /// The cells the borders looked at and moved, the site pairs they looked at.
    work: [u64; 3],
}

/// What the later steps place on a layout.
#[derive(Clone, Copy)]
struct Whole {
    towns: usize,
    mines: usize,
    objects: usize,
    judged: Option<Judged>,
}

impl Whole {
    fn of(map: &GeneratedMap, case: &Case, judge: Option<&Judge>) -> Self {
        Self {
            towns: map.placed.towns.len(),
            mines: map.mined.mines.len(),
            objects: map.objects.placed().len(),
            judged: judge.map(|j| j.judge(case, map)),
        }
    }
}

/// How a variant works.
#[derive(Clone, Copy)]
struct Plan {
    /// A share of the budget, and into how many tries it is split.
    work: f64,
    tries: u64,
    tuning: Tuning,
    borders: borders::Tuning,
    aim: aimed::Tuning,
    whole: bool,
    /// What the whole maps are judged by.
    judge: Option<&'static Judge>,
    /// Stop after step 2, measure there.
    fast: bool,
    /// The tries after the first pay for their steps 3 to 6 out of the work.
    charged: bool,
    /// Another run of the same cases.
    salt: u64,
    dumped: bool,
}

/// A case's map by `variant`: of the plan's tries the one of the least cost.
fn run(
    core: &Ruleset,
    part: &RmgRuleset,
    case: &Case,
    (variant, style): (Variant, Style),
    plan: Plan,
    title: Option<&str>,
    laid: &Laid,
) -> Result<Outcome, String> {
    let mut work = plan.work * ORIGINAL_MS[case.size][case.levels] * PAIRS_PER_MS;
    if variant == Variant::Port {
        return port::run(core, part, case, style, plan, title, work as u64);
    }
    if plan.charged {
        let steps = 1e6 * STEPS_PAIRS[case.water][case.size][case.levels];
        work = (work - steps * (plan.tries - 1) as f64).max(0.0);
    }
    let mut best: Result<(u64, Outcome), String> = Err("no try".to_owned());
    let mut ms = 0.0;
    // The original's next tries are other seeds' maps of the same template and settings.
    let seed = |k| match (variant, k) {
        (Variant::Original, 1..) => case.again(part, k),
        _ => case.seed,
    };
    let lab = |k: u64, stop| {
        let work = (work / plan.tries as f64) as u64;
        Lab::new(case, (variant, style), plan, (k, work), stop, title, laid)
    };
    let value = |o: &Outcome| o.cost(&plan.tuning);
    for k in 0..plan.tries {
        let mut lab = lab(k, Some(if plan.fast { 2 } else { 6 }));
        let start = Instant::now();
        let end = generate(core, part, &case.settings(), seed(k), &mut lab);
        // The steps of one map are the original's own time.
        ms += match k {
            0 => lab.ms,
            _ => start.elapsed().as_secs_f64() * 1e3,
        };
        let outcome = match end {
            Err(GenerateError::Stopped { .. }) if plan.fast && lab.drawn.is_none() => {
                Err("step 2 refuses the layout".to_owned())
            }
            Err(GenerateError::Stopped { .. }) => Ok(Outcome {
                ms: 0.0,
                layout: lab.layout.take().unwrap_or_else(|| {
                    let drawn = &lab.drawn.as_ref().expect("dumped").1;
                    drawn.measure(case.levels, case.sea().is_some())
                }),
                sea: match &lab.drawn {
                    Some((_, e)) if plan.fast => Sea {
                        share: e.water,
                        ..lab.sea()
                    },
                    _ => lab.sea(),
                },
                expected: lab.expected,
                drawn: lab.drawn,
                symmetry: lab.symmetry,
                fair: lab.fair,
                picture: lab.picture,
                whole: None,
                look: lab.look,
                contacts: lab.borders.contacts,
                work: [lab.borders.looked, lab.borders.moved, lab.borders.pairs],
                strays: lab.strays,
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
        Some(Whole::of(&map, case, plan.judge))
    } else {
        None
    };
    Ok(Outcome { ms, whole, ..best })
}

impl Outcome {
    fn cost(&self, tuning: &Tuning) -> f64 {
        cost(&self.layout, tuning.sea, self.sea.dry(tuning))
    }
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

/// A map's line of `--rows`, by tabs: the case, its settings, the variant, the cost, the objectives in
/// per cent, the sea's share and target, the borders' work and strays, the whole map's towns, mines and
/// objects, the outlines' look by level, the judged map's look and balance; or why it was refused.
fn line(
    (k, case): (usize, &Case),
    variant: &str,
    out: &Result<Outcome, String>,
    tuning: &Tuning,
) -> String {
    let mut all = vec![
        k.to_string(),
        case.template.to_string(),
        format!("{},{},{}", case.size, case.levels, case.water),
        variant.to_owned(),
    ];
    match out {
        Ok(o) => {
            all.push(format!("{:.3}", o.cost(tuning)));
            all.extend(o.layout.measured.iter().map(|m| match m.of {
                0 => "-".to_owned(),
                _ => format!("{:.2}", f64::from(m.score()) / 100.0),
            }));
            all.push(format!(
                "{:.4} {:.4}",
                o.sea.share,
                o.sea.target.unwrap_or(0.0)
            ));
            all.push(format!("{:?} {}", o.work, o.strays));
            let whole = o.whole.map(|w| [w.towns, w.mines, w.objects]);
            all.push(format!("{whole:?}"));
            all.push(format!("{:?}", o.look));
            if let Some(j) = o.whole.and_then(|w| w.judged) {
                all.push(format!("{:.0} {:.2}", j.look, j.balance));
            }
        }
        Err(why) => all.push(format!("refused: {why}")),
    }
    all.join("\t")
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
    /// Per map its borders' look, then their work, summed, and by the common border or ground (in eighths of
    /// what is asked for) the connections and those by monoliths, on one level and on two.
    looks: Vec<Vec<Look>>,
    work: [f64; 3],
    strays: f64,
    contacts: [[[u32; 2]; BUCKETS]; 2],
    /// The least zone's land and target, in cells, then a whole map's towns, mines and objects.
    least: [f64; 2],
    whole: [f64; 3],
}

/// The upper ends of the buckets of [`Tally::contacts`], cell sides and cells.
const BUCKETS: usize = 9;
const UPTO: [[i64; BUCKETS]; 2] = [
    [0, 1, 2, 4, 6, 8, 12, 20, i64::MAX],
    [0, 10, 25, 50, 75, 100, 150, 250, i64::MAX],
];

impl Tally {
    fn add(&mut self, o: &Outcome, tuning: &Tuning) {
        self.maps += 1;
        self.looks.push(o.look.clone());
        self.strays += o.strays as f64;
        (0..3).for_each(|k| self.work[k] += o.work[k] as f64);
        for (c, &(across, common)) in o.layout.connections.iter().zip(&o.contacts) {
            let across = usize::from(across);
            let k = UPTO[across]
                .iter()
                .position(|&u| common <= u)
                .expect("the last holds all");
            let row = &mut self.contacts[across][k];
            row[0] += 1;
            row[1] += u32::from(c.teleported());
        }
        self.cost += o.cost(tuning);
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
    variants: Vec<(String, (Variant, Style))>,
    plan: Plan,
    templates: bool,
    mixed: bool,
    only: Option<Vec<String>>,
    wet: bool,
    rows: bool,
    svg: Option<(String, usize)>,
    dump: Option<String>,
    integer: bool,
    integer_moves: Option<u32>,
    objects: Option<objects::Plan>,
    pictures: Option<String>,
    obstacles: Option<obstacles::Ask>,
}

fn args() -> Option<Args> {
    let mut out = Args {
        seeds: 1,
        players: None,
        every: 1,
        from: 0,
        variants: (VARIANTS.iter())
            .map(|&(name, v)| (name.to_owned(), (v, Style::default())))
            .collect(),
        plan: Plan {
            work: 1.0,
            tries: 1,
            tuning: Tuning::default(),
            borders: borders::Tuning::default(),
            aim: aimed::Tuning::default(),
            whole: false,
            judge: None,
            fast: false,
            charged: false,
            salt: 0,
            dumped: false,
        },
        templates: false,
        mixed: false,
        only: None,
        wet: false,
        rows: false,
        svg: None,
        dump: None,
        integer: false,
        integer_moves: None,
        objects: None,
        pictures: None,
        obstacles: None,
    };
    let (mut dir, mut case) = (None, None);
    let (mut ways, mut draws) = (None, 1);
    let (mut gaps, mut rd) = (String::new(), String::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--templates" {
            out.templates = true;
            continue;
        }
        if arg == "--fast" {
            (out.plan.fast, out.plan.dumped) = (true, true);
            continue;
        }
        if arg == "--charge" {
            out.plan.charged = true;
            continue;
        }
        if arg == "--mixed" {
            out.mixed = true;
            continue;
        }
        if arg == "--rows" {
            out.rows = true;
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
            "--pictures" => out.pictures = Some(value),
            "--objects" => out.objects = Some(objects::Plan::new(&value)?),
            "--seeds" => out.seeds = value.parse().ok()?,
            "--players" => out.players = Some(value.parse().ok().filter(|p| (2..=8).contains(p))?),
            "--every" => out.every = value.parse().ok().filter(|&n| n > 0)?,
            "--from" => out.from = value.parse().ok()?,
            "--work" => out.plan.work = value.parse().ok()?,
            "--tries" => out.plan.tries = value.parse().ok().filter(|&n| n > 0)?,
            "--variants" => {
                out.variants = (value.split(','))
                    .map(|v| {
                        let mut names = v.split('+');
                        let first = names.next()?;
                        let (_, variant) = VARIANTS.into_iter().find(|(name, _)| *name == first)?;
                        let style = names.try_fold(Style::default(), Style::with)?;
                        Some((v.to_owned(), (variant, style)))
                    })
                    .collect::<Option<_>>()?;
            }
            "--tune" => {
                for pair in value.split(',') {
                    let (name, v) = pair.split_once('=')?;
                    let v = v.parse().ok()?;
                    match name.split_once('.') {
                        Some(("b", name)) => out.plan.borders.set(name, v)?,
                        Some(("a", name)) => out.plan.aim.set(name, v)?,
                        _ => out.plan.tuning.set(name, v)?,
                    }
                }
            }
            "--only" => out.only = Some(value.split(';').map(str::to_owned).collect()),
            "--salt" => out.plan.salt = value.parse().ok()?,
            "--judge" => {
                // The plan is copied from map to map; the judge lives as long as the run.
                out.plan.judge = Some(Box::leak(Box::new(Judge::new(&value)?)));
                out.plan.whole = true;
            }
            "--dump" => {
                out.plan.dumped = true;
                out.dump = Some(value);
            }
            "--integer-moves" => out.integer_moves = Some(value.parse().ok()?),
            "--obstacles" => ways = Some(value),
            "--gaps" => gaps = value,
            "--rd" => rd = value,
            "--draws" => draws = value.parse().ok()?,
            "--svg" => dir = Some(value),
            "--case" => case = Some(value.parse().ok()?),
            _ => return None,
        }
    }
    if let Some(ways) = ways {
        out.plan.judge?;
        let ask = obstacles::Ask::parse(&ways, draws, &gaps, &rd)?;
        out.obstacles = Some(obstacles::Ask {
            pictures: out.pictures.clone(),
            ..ask
        });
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

/// The borders' look, the surface's by water and the underground's: the means over the maps, in
/// brackets how many of the original's own standard deviations off the original's.
fn looks(
    variants: &[(String, (Variant, Style))],
    settings: &BTreeMap<(usize, usize, usize), Tally>,
) {
    println!("\n| level | look | {} |", outline::NAMES.join(" | "));
    println!("|---|---|{}", "---:|".repeat(outline::NAMES.len()));
    let of = |group: usize, v: usize, name: &str| {
        let all: Vec<f64> = (settings.iter())
            .filter(|((w, _, u), _)| (group == WATERS.len() || *w == group) && *u == v)
            .flat_map(|(_, t)| &t.looks)
            .filter_map(|levels| levels.get(usize::from(group == WATERS.len())))
            .filter_map(|l| l.get(name).copied())
            .collect();
        let n = all.len() as f64;
        let mean = all.iter().sum::<f64>() / n;
        let spread = all.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        (!all.is_empty()).then_some((mean, spread.sqrt()))
    };
    let original = variants.iter().position(|v| v.0 == "original");
    let groups = WATERS.iter().map(|w| w.1).chain(["underground"]);
    for (group, level) in groups.enumerate() {
        for (v, named) in variants.iter().enumerate() {
            let row = outline::NAMES.map(|name| {
                let Some((mean, _)) = of(group, v, name) else {
                    return "–".to_owned();
                };
                match original
                    .filter(|&o| o != v)
                    .and_then(|o| of(group, o, name))
                {
                    Some((by, sd)) if sd > 0.0 => {
                        format!("{mean:.2} ({:+.1})", (mean - by) / sd)
                    }
                    _ => format!("{mean:.2}"),
                }
            });
            println!("| {level} | {} | {} |", named.0, row.join(" | "));
        }
    }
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
        let laid = Laid::default();
        for (variant_name, variant) in &args.variants {
            let title = format!("{}, seed {}: {variant_name}", name(&part, case), case.seed);
            let out = run(&core, &part, case, *variant, args.plan, Some(&title), &laid);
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
    let named = |case: &Case| {
        let name = part.templates()[case.template].name.replace('\n', " ");
        (args.only.as_ref()).is_none_or(|only| only.iter().any(|o| o == name.trim()))
    };
    let taken: Vec<(usize, Case)> = (cases.into_iter().enumerate())
        .filter(|(_, case)| named(case))
        .filter(|(_, case)| (!args.mixed || mixed(case)) && (!args.wet || case.sea().is_some()))
        .skip(args.from)
        .step_by(args.every)
        .collect();
    if args.integer {
        integer::report(&core, &part, &taken, args.plan.work);
        return ExitCode::SUCCESS;
    }
    if let Some(objects) = &args.objects {
        let pictures = args.pictures.as_deref();
        let all = (&core, &part);
        objects::report(all, &taken, &args.variants, args.plan, objects, pictures);
        return ExitCode::SUCCESS;
    }
    if let Some(moves) = args.integer_moves {
        let integers = args.variants[0].1.0 == Variant::Original;
        integer::moves(&core, &part, &taken, moves, integers);
        return ExitCode::SUCCESS;
    }
    if let Some(judge) = args.plan.judge {
        let known = judge.known(taken.iter().map(|(_, case)| case));
        if known > 0 {
            eprintln!("{known} of the cases are in the reference of the look: take other seeds");
        }
    }
    if let Some(ask) = &args.obstacles {
        obstacles::report((&core, &part), &taken, args.variants[0].1, args.plan, ask);
        return ExitCode::SUCCESS;
    }
    let mut all: BTreeMap<usize, Tally> = BTreeMap::new();
    let mut strands: BTreeMap<usize, Vec<(f64, usize)>> = BTreeMap::new();
    let mut settings: BTreeMap<(usize, usize, usize), Tally> = BTreeMap::new();
    let mut sizes: BTreeMap<(usize, usize, usize), Tally> = BTreeMap::new();
    let mut waters: BTreeMap<(usize, usize, usize), Tally> = BTreeMap::new();
    let mut kinds: BTreeMap<(bool, usize, usize), Tally> = BTreeMap::new();
    let mut templates: BTreeMap<(usize, usize), Tally> = BTreeMap::new();
    let mut refused: BTreeMap<(usize, String), Vec<usize>> = BTreeMap::new();
    let outcomes = shared_out(&taken, |(k, case)| {
        let laid = Laid::default();
        (args.variants.iter())
            .map(|(name, v)| {
                let out = run(&core, &part, case, *v, args.plan, None, &laid);
                if args.rows {
                    eprintln!("{}", line((*k, case), name, &out, &args.plan.tuning));
                }
                out
            })
            .collect::<Vec<_>>()
    });
    let mut dumped = String::new();
    let mut fairness = fair::Table::default();
    let mut judged = judge::Table::default();
    for ((k, case), row) in taken.iter().zip(outcomes) {
        let motion = |o: &Result<Outcome, String>| o.as_ref().ok()?.symmetry.clone();
        let motion = row.iter().find_map(motion).unwrap_or("none".to_owned());
        let of = |o: &Result<Outcome, String>| {
            let o = o.as_ref().ok()?;
            Some((o.cost(&args.plan.tuning), o.whole?.judged?))
        };
        judged.add(case, row.iter().map(of).collect());
        for (v, outcome) in row.into_iter().enumerate() {
            if let (Some(_), Ok(o)) = (&args.dump, &outcome) {
                let head = format!("{k}\t{}\t{}", args.variants[v].0, name(&part, case));
                let (model, drawn) = (&o.expected, o.drawn.as_ref());
                dumped += &dump::lines(
                    &head,
                    o.cost(&args.plan.tuning),
                    o.ms,
                    &o.layout,
                    model,
                    drawn,
                );
                dumped += &dump::fair(&head, o.symmetry.as_deref(), o.fair);
            }
            if args.plan.dumped {
                let made = outcome.as_ref().ok();
                let cost = made.map_or(0.0, |o| o.cost(&args.plan.tuning));
                fairness.add(&motion, v, cost, made.is_none(), made.and_then(|o| o.fair));
            }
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
                    let on = |l: &Look| l.get(outline::STRANDS).copied();
                    let most = o.look.iter().filter_map(on).fold(0.0, f64::max);
                    strands.entry(v).or_default().push((most, *k));
                }
                Err(e) => {
                    tallies.into_iter().for_each(|t| t.refused += 1);
                    refused.entry((v, e.clone())).or_default().push(*k);
                }
            }
        }
    }
    if let Some(path) = &args.dump {
        std::fs::write(path, dumped).expect("written");
    }
    println!(
        "{} cases, work {}, {} tries, {:?}, {:?}, {:?}",
        taken.len(),
        args.plan.work,
        args.plan.tries,
        args.plan.tuning,
        args.plan.borders,
        args.plan.aim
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
    let variant = |v: &usize| args.variants[*v].0.as_str();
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
    println!("\n| borders | cells looked at | moved | site pairs | strays |");
    println!("|---|{}", "---:|".repeat(4));
    for (v, t) in &all {
        let maps = f64::from(t.maps.max(1));
        let work: Vec<String> = t.work.iter().map(|w| format!("{:.0}", w / maps)).collect();
        let (v, work, strays) = (variant(v), work.join(" | "), t.strays / maps);
        println!("| {v} | {work} | {strays:.2} |");
    }
    looks(&args.variants, &settings);
    println!("\nThe cases with the most strands (their zones' cells in %):");
    for (v, all) in &mut strands {
        all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let some = all.iter().take(8).map(|(s, k)| format!("{k} ({s:.1})"));
        println!("- {}: {}", variant(v), some.collect::<Vec<_>>().join(", "));
    }
    println!("\n| by their common border or ground: connections (by monoliths in %) |");
    for (v, t) in &all {
        for (across, row) in t.contacts.iter().enumerate() {
            let cells = row.iter().zip(UPTO[across]).map(|([n, t], upto)| {
                let share = 100.0 * f64::from(*t) / f64::from((*n).max(1));
                match upto {
                    i64::MAX => format!("more: {n} ({share:.0})"),
                    _ => format!("{upto}: {n} ({share:.0})"),
                }
            });
            let cells = cells.collect::<Vec<_>>().join(" | ");
            println!("| {}, {} | {cells} |", variant(v), ["one", "two"][across]);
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
    if args.plan.dumped {
        fairness.print(variant);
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
    if args.plan.judge.is_some() {
        let names: Vec<&str> = args.variants.iter().map(|v| v.0.as_str()).collect();
        judged.print(&names);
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
