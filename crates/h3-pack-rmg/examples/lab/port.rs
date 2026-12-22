//! The variant `port`: the engine's own objective generator (E30 T2d) through [`h3_rmg::generate`],
//! at the lab's weights, work and tries, beside the lab's variants. Its search tells no model's
//! word, no factor and no rim: those columns are 0 for it.

use std::time::Instant;

use h3_content::Ruleset;
use h3_rmg::{
    GenerateError, Generator, LayoutReport, Objectives, Placement, Probe, RmgRuleset, Settings,
    StepState, Trace, generate,
};

use crate::cases::{Case, water};
use crate::{Outcome, Plan, Sea, integer};

/// The trace that keeps the kept try's measure and the time the layouts took.
struct Watch {
    mark: Instant,
    ms: f64,
    /// Per try begun level 0's share of water at its step 6's end.
    water: Vec<f64>,
    kept: Option<LayoutReport>,
}

impl Trace for Watch {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn try_begins(&mut self, _number: u8, _layout: &[Placement], _probe: &mut dyn Probe) {
        self.ms += self.mark.elapsed().as_secs_f64() * 1e3;
        self.water.push(0.0);
    }

    fn try_kept(&mut self, report: &LayoutReport) {
        self.kept = Some(report.clone());
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if let (6, Some(last)) = (step, self.water.last_mut()) {
            *last = water(&state);
        }
        self.mark = Instant::now();
    }

    fn stop_after(&self) -> Option<u8> {
        Some(6)
    }
}

/// `case`'s map by the port, `work` site pairs over the plan's tries.
pub fn run(
    core: &Ruleset,
    part: &RmgRuleset,
    case: &Case,
    plan: Plan,
    work: u64,
) -> Result<Outcome, String> {
    let settings = Settings {
        generator: Generator::Objective(Objectives {
            work,
            tries: plan.tries as u8,
            ..integer::objectives()
        }),
        ..case.settings()
    };
    let mut watch = Watch {
        mark: Instant::now(),
        ms: 0.0,
        water: Vec::new(),
        kept: None,
    };
    match generate(core, part, &settings, case.seed, &mut watch) {
        Err(GenerateError::Stopped { .. }) => {}
        end => return Err(end.map_or_else(|e| e.to_string(), |_| "not stopped".to_owned())),
    }
    let kept = watch.kept.expect("a try is kept before the stop");
    Ok(Outcome {
        ms: watch.ms,
        expected: Default::default(),
        sea: Sea {
            share: watch.water[usize::from(kept.number)],
            rim: 0.0,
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
        whole: None,
    })
}
