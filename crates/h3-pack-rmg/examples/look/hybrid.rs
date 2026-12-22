//! E30's lab layout `hybrid` (T1c; its sea T2a's) for the look: the best of four tries at half the
//! original's time, as the lab's own tables take it (`examples/lab/main.rs`).

use h3_content::Ruleset;
use h3_rmg::{
    LabInput, LabProbe, LayoutMeasure, LayoutObjective, RmgRuleset, StepState, Trace, WORST, Water,
    ZoneGenerator, generate,
};

use crate::cases::{Case, WATERS, mix, water};
use crate::model::{Problem, Rng, Tuning};
use crate::{input, refine};

/// The lab's `ORIGINAL_MS`, `PAIRS_PER_MS`, `--work` and `--tries` of their tables.
const ORIGINAL_MS: [[f64; 2]; 4] = [[22.0, 36.0], [125.0, 159.0], [265.0, 380.0], [515.0, 689.0]];
const PAIRS_PER_MS: f64 = 100_000.0;
const WORK: f64 = 0.5;
const TRIES: u64 = 4;
/// The lab's `hybrid` among its variants (its seeds take the number).
const VARIANT: u64 = 2;

/// The lab's weights (RMG-Q5 decision 10's default preset).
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

/// The lab's one number; `dry` is the sea's error of a map meant to have none.
fn cost(layout: &LayoutMeasure, rule: Rule, dry: Option<f64>) -> f64 {
    let left_out = |o| matches!(rule, Rule::Fixed(_)) && o == LayoutObjective::Sea;
    let of = (WEIGHTS.iter()).filter(|(o, _)| layout.get(*o).of > 0 && !left_out(*o));
    let (sum, all) = of.fold((0.0, 0.0), |(s, a), (o, w)| {
        (s + w * f64::from(layout.get(*o).score()), a + w)
    });
    match dry {
        Some(error) => (sum + f64::from(WORST) * error) / (all + 1.0),
        None => sum / all,
    }
}

/// How the common factor of the zones' size words is found.
#[derive(Clone, Copy)]
pub enum Rule {
    /// Given, the sea no objective: as T1c left it.
    Fixed(f64),
    /// Searched for the sea objective (T2a) from here on: from 1 up to the lab's own most, from less
    /// up to there.
    Sea(f64),
    /// The same from 1, but a map with normal water is meant to have a sea at this chance, a large
    /// one, and else none.
    Kinds(f64),
    /// The same with the sizes of a map meant dry so small that step 2 keeps no water point.
    Bare(f64),
}

impl Rule {
    fn tuning(self) -> Tuning {
        let lab = Tuning::default();
        match self {
            Self::Fixed(size) => Tuning {
                size,
                scale: 0.0,
                sea: 0.0,
                ..lab
            },
            Self::Sea(size) => Tuning {
                size,
                most: if size < 1.0 { size } else { lab.most },
                ..lab
            },
            Self::Kinds(kinds) => Tuning { kinds, ..lab },
            Self::Bare(kinds) => Tuning {
                kinds,
                bare: 1.0,
                ..lab
            },
        }
    }

    /// The lab's `target`: the sea a case's map is meant to have, a share of level 0.
    fn target(self, case: &Case) -> Option<f64> {
        let one = f64::from(case.sea()?) / f64::from(WORST);
        let Tuning { kinds, much, .. } = self.tuning();
        if kinds <= 0.0 || WATERS[case.water].0 != Water::Normal {
            return Some(one);
        }
        let draw = Rng(mix(u64::from(case.seed) ^ 0x5EA)).unit();
        Some(if draw < kinds { much } else { 0.0 })
    }
}

type Zones = Vec<([i32; 3], i32)>;

struct Try {
    target: Option<f64>,
    /// The sea's error of a map meant dry, which the objective does not measure.
    dry: Option<f64>,
    factor: f64,
    rule: Rule,
    work: u64,
    seed: u64,
    zones: Zones,
    measured: Option<LayoutMeasure>,
}

impl Trace for Try {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(
        &mut self,
        input: LabInput<'_>,
        zones: &mut [ZoneGenerator],
        _probe: &mut LabProbe<'_>,
    ) {
        let tuning = self.rule.tuning();
        let mut problem = Problem::new(&input, zones, tuning);
        problem.sea = self.target;
        let first = (self.work as f64 * tuning.split) as u64;
        let from = input::connected(&problem, first, self.seed);
        let layout = refine::refine(&problem, from, self.work - first, self.seed);
        layout.write(&problem, zones);
        self.factor = layout.factor;
        self.zones = zones.iter().map(|g| (g.position, g.size)).collect();
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            let aim = self.target.filter(|t| *t > 0.0);
            let aim = aim.map(|t| (t * f64::from(WORST)).round() as u16);
            self.measured = LayoutMeasure::new(&state, aim);
            let error = |t| self.rule.tuning().sea_error(water(&state), t);
            self.dry = self.target.filter(|t| *t == 0.0).map(error);
        }
    }

    fn stop_after(&self) -> Option<u8> {
        Some(6)
    }
}

/// The zones' positions and sizes of the least cost by `rule`, and their factor.
pub fn best(core: &Ruleset, part: &RmgRuleset, case: &Case, rule: Rule) -> Option<(Zones, f64)> {
    let work = WORK * ORIGINAL_MS[case.size][case.levels] * PAIRS_PER_MS / TRIES as f64;
    let tries = (0..TRIES).filter_map(|k| {
        let mut t = Try {
            target: rule.target(case),
            dry: None,
            factor: 1.0,
            rule,
            work: work as u64,
            seed: mix(k << 40 | u64::from(case.seed) << 8 | VARIANT),
            zones: Vec::new(),
            measured: None,
        };
        let _ = generate(core, part, &case.settings(), case.seed, &mut t);
        Some((cost(t.measured.as_ref()?, rule, t.dry), (t.zones, t.factor)))
    });
    tries.min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
}
