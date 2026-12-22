//! The variant `port`: the engine's own objective generator (E30 T2d, its borders' repair T3a) through
//! [`h3_rmg::generate`], at the lab's weights, work and tries, beside the lab's variants. It repairs its
//! borders itself, so it takes no style. Its search tells no model's word and no factor: those columns
//! are 0 for it.

use std::time::Instant;

use h3_content::Ruleset;
use h3_rmg::{
    GenerateError, Generator, LayoutMeasure, LayoutObjective, LayoutReport, Measured, Objectives,
    Placement, Probe, RmgRuleset, Settings, StepState, Trace, generate,
};

use crate::borders::Style;
use crate::cases::{Case, water};
use crate::outline::{self, Look};
use crate::{Outcome, Plan, Sea, Whole, integer, rim, strays, svg};

/// The trace that keeps the kept try's measure and the time the layouts took.
struct Watch<'a> {
    mark: Instant,
    ms: f64,
    /// Per try begun what its step 6 left.
    seen: Vec<Seen>,
    kept: Option<LayoutReport>,
    stop: Option<u8>,
    title: Option<&'a str>,
}

/// A try's map at its step 6's end, as the lab's variants keep it.
#[derive(Default)]
struct Seen {
    share: f64,
    rim: f64,
    look: Vec<Look>,
    strays: usize,
    picture: Option<String>,
}

impl Trace for Watch<'_> {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn try_begins(&mut self, _number: u8, _layout: &[Placement], _probe: &mut dyn Probe) {
        self.ms += self.mark.elapsed().as_secs_f64() * 1e3;
        self.seen.push(Seen::default());
    }

    fn try_kept(&mut self, report: &LayoutReport) {
        self.kept = Some(report.clone());
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if let (6, Some(last)) = (step, self.seen.last_mut()) {
            let layout = LayoutMeasure::new(&state, None);
            *last = Seen {
                share: water(&state),
                rim: rim(&state),
                look: outline::outlines(&state),
                strays: strays(&state),
                picture: (self.title.zip(layout)).map(|(t, l)| svg::draw(&state, &l, t)),
            };
        }
        self.mark = Instant::now();
    }

    fn stop_after(&self) -> Option<u8> {
        self.stop
    }
}

/// `case`'s map by the port, `work` site pairs over the plan's tries.
pub fn run(
    core: &Ruleset,
    part: &RmgRuleset,
    case: &Case,
    style: Style,
    plan: Plan,
    title: Option<&str>,
    work: u64,
) -> Result<Outcome, String> {
    if style != Style::default() {
        return Err("`port` repairs its borders itself: no style".into());
    }
    let mut objectives = integer::objectives(&plan.tuning);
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
        seen: Vec::new(),
        kept: None,
        title,
        stop: (!plan.whole).then_some(6),
    };
    // Its draws hang on the map's seed alone: another run takes another seed of the case.
    let seed = match plan.salt {
        0 => case.seed,
        salt => case.again(part, salt),
    };
    let whole = match generate(core, part, &settings, seed, &mut watch) {
        Err(GenerateError::Stopped { .. }) => None,
        end => Some(Whole::of(
            &end.map_err(|e| e.to_string())?,
            case,
            plan.judge,
        )),
    };
    let mut kept = watch.kept.expect("a try is kept before the stop");
    if kept.sea == Some(0) {
        // The lab weighs a dry map's sea itself ([`crate::Tuning::dry`]).
        kept.layout.measured[LayoutObjective::Sea as usize] = Measured::default();
    }
    let seen = watch.seen.swap_remove(usize::from(kept.number));
    Ok(Outcome {
        ms: watch.ms,
        expected: Default::default(),
        sea: Sea {
            share: seen.share,
            rim: seen.rim,
            target: kept.sea.map(|t| f64::from(t) / 1e4),
            model: 0.0,
            factor: 0.0,
        },
        layout: kept.layout,
        drawn: None,
        symmetry: None,
        fair: None,
        look: seen.look,
        contacts: Vec::new(),
        strays: seen.strays,
        work: [0; 3],
        picture: seen.picture,
        whole,
    })
}
