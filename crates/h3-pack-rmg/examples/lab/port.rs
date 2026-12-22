//! The variant `port`: the engine's own objective generator (E30 T2d) through [`h3_rmg::generate`],
//! at the lab's weights, work and tries, beside the lab's variants. With a style of the borders they
//! are repaired on the kept layout alone: the engine's probe draws its maps without the lab. Its
//! search tells no model's word and no factor: those columns are 0 for it.

use std::time::Instant;

use h3_content::Ruleset;
use h3_rmg::{
    GenerateError, Generator, LabCell, LabPartition, LabSite, LayoutObjective, LayoutReport,
    Objectives, Placement, Probe, RmgRuleset, Settings, StepState, Trace, generate,
};

use crate::borders::{Borders, Style};
use crate::cases::{Case, water};
use crate::{Outcome, Plan, Sea, Whole, integer, mix, rim};

/// The trace that keeps the kept try's measure and the time the layouts took.
struct Watch {
    mark: Instant,
    ms: f64,
    /// Per try begun level 0's share of water at its step 6's end, and its rim.
    seas: Vec<[f64; 2]>,
    kept: Option<LayoutReport>,
    borders: Borders,
    /// What the borders' seeds are made of, beside the try's number.
    seed: u64,
    stop: Option<u8>,
}

impl Trace for Watch {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn try_begins(&mut self, number: u8, _layout: &[Placement], _probe: &mut dyn Probe) {
        self.ms += self.mark.elapsed().as_secs_f64() * 1e3;
        self.seas.push([0.0; 2]);
        let seed = mix(u64::from(number) << 40 | self.seed);
        self.borders = Borders::new(self.borders.style, self.borders.tuning, seed);
    }

    fn try_kept(&mut self, report: &LayoutReport) {
        self.kept = Some(report.clone());
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if let (6, Some(last)) = (step, self.seas.last_mut()) {
            *last = [water(&state), rim(&state)];
        }
        self.mark = Instant::now();
    }

    fn stop_after(&self) -> Option<u8> {
        self.stop
    }

    fn redraws(&self) -> bool {
        self.borders.redraws()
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
}

/// `case`'s map by the port, `work` site pairs over the plan's tries.
pub fn run(
    core: &Ruleset,
    part: &RmgRuleset,
    case: &Case,
    style: Style,
    plan: Plan,
    work: u64,
) -> Result<Outcome, String> {
    let mut objectives = integer::objectives();
    // In quarters of the lab's weights: the mean of the others does not change.
    objectives.weights = objectives.weights.map(|w| 4 * w);
    objectives.weights[LayoutObjective::Starts as usize] = (4.0 * plan.tuning.search.fair) as u16;
    let settings = Settings {
        generator: Generator::Objective(Objectives {
            work,
            tries: plan.tries as u8,
            ..objectives
        }),
        ..case.settings()
    };
    let mut watch = Watch {
        mark: Instant::now(),
        ms: 0.0,
        seas: Vec::new(),
        kept: None,
        borders: Borders::new(style, plan.borders, 0),
        seed: plan.salt << 48 | u64::from(case.seed),
        stop: (!plan.whole).then_some(6),
    };
    // Its draws hang on the map's seed alone: another run takes another seed of the case.
    let seed = match plan.salt {
        0 => case.seed,
        salt => case.again(part, salt),
    };
    let whole = match generate(core, part, &settings, seed, &mut watch) {
        Err(GenerateError::Stopped { .. }) => None,
        end => Some(Whole::of(&end.map_err(|e| e.to_string())?)),
    };
    let kept = watch.kept.expect("a try is kept before the stop");
    let [share, rim] = watch.seas[usize::from(kept.number)];
    Ok(Outcome {
        ms: watch.ms,
        expected: Default::default(),
        sea: Sea {
            share,
            rim,
            target: case.sea().map(|t| f64::from(t) / 1e4),
            model: 0.0,
            factor: 0.0,
        },
        layout: kept.layout,
        drawn: None,
        symmetry: None,
        fair: None,
        look: Vec::new(),
        contacts: Vec::new(),
        strays: 0,
        work: [0; 3],
        picture: None,
        whole,
    })
}
