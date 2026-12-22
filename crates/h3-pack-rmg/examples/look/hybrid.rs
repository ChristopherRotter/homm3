//! E30's lab layout `hybrid` (T1c) for the look: the best of four tries at half the original's time,
//! as the lab's own tables take it (`examples/lab/main.rs`).

use h3_content::Ruleset;
use h3_rmg::{
    LabInput, LayoutMeasure, LayoutObjective, RmgRuleset, StepState, Trace, ZoneGenerator, generate,
};

use crate::cases::{Case, mix};
use crate::model::{Problem, Tuning};
use crate::{input, refine};

/// The lab's `ORIGINAL_MS`, `PAIRS_PER_MS`, `--work` and `--tries` of T1c's tables.
const ORIGINAL_MS: [[f64; 2]; 4] = [[22.0, 36.0], [125.0, 159.0], [265.0, 380.0], [515.0, 689.0]];
const PAIRS_PER_MS: f64 = 100_000.0;
const WORK: f64 = 0.5;
const TRIES: u64 = 4;
/// The lab's `hybrid` among its variants (its seeds take the number).
const VARIANT: u64 = 2;

/// The lab's weights (RMG-Q5 decision 10's default preset).
const WEIGHTS: [(LayoutObjective, f64); 7] = [
    (LayoutObjective::Teleports, 4.0),
    (LayoutObjective::Unmade, 4.0),
    (LayoutObjective::Size, 2.0),
    (LayoutObjective::WorstSize, 1.0),
    (LayoutObjective::Spread, 1.0),
    (LayoutObjective::Levels, 1.0),
    (LayoutObjective::NoZone, 1.0),
];

fn cost(layout: &LayoutMeasure) -> f64 {
    let of = (WEIGHTS.iter()).filter(|(o, _)| layout.get(*o).of > 0);
    let (sum, all) = of.fold((0.0, 0.0), |(s, a), (o, w)| {
        (s + w * f64::from(layout.get(*o).score()), a + w)
    });
    sum / all
}

type Zones = Vec<([i32; 3], i32)>;

struct Try {
    size: f64,
    work: u64,
    seed: u64,
    zones: Zones,
    measured: Option<LayoutMeasure>,
}

impl Trace for Try {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(&mut self, input: LabInput<'_>, zones: &mut [ZoneGenerator]) {
        let tuning = Tuning {
            size: self.size,
            ..Tuning::default()
        };
        let problem = Problem::new(&input, zones, tuning);
        let first = (self.work as f64 * tuning.split) as u64;
        let from = input::connected(&problem, first, self.seed);
        let layout = refine::refine(&problem, from, self.work - first, self.seed);
        layout.write(&problem, zones);
        self.zones = zones.iter().map(|g| (g.position, g.size)).collect();
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            self.measured = LayoutMeasure::new(&state);
        }
    }

    fn stop_after(&self) -> Option<u8> {
        Some(6)
    }
}

/// The zones' positions and sizes of the least cost at the size factor `size`, and their factor.
pub fn best(core: &Ruleset, part: &RmgRuleset, case: &Case, size: f64) -> Option<(Zones, f64)> {
    let work = WORK * ORIGINAL_MS[case.size][case.levels] * PAIRS_PER_MS / TRIES as f64;
    let tries = (0..TRIES).filter_map(|k| {
        let mut t = Try {
            size,
            work: work as u64,
            seed: mix(k << 40 | u64::from(case.seed) << 8 | VARIANT),
            zones: Vec::new(),
            measured: None,
        };
        let _ = generate(core, part, &case.settings(), case.seed, &mut t);
        Some((cost(t.measured.as_ref()?), (t.zones, t.size)))
    });
    tries.min_by(|a, b| a.0.total_cmp(&b.0)).map(|t| t.1)
}
