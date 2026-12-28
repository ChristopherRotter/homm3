//! The objective generator's tries (E30, ADR-0032 points 2, 3 and 5): the zones' town types drawn
//! once, then so many layouts, each taken through the ported steps 2 to 6 from the same state of
//! the original's stream, its borders repaired on the way ([`Repair`]), and measured there; the run
//! goes on from the state the best one left, so nothing runs twice.

use alloc::vec::Vec;

use h3_kernel::Rng;
use h3_kernel::rng::CrtRand;

use crate::cells::Cells;
use crate::generate::{Frame, GenerateError, Laid, Painted, Stream, Trace};
use crate::layout::{place_at, unplaced};
use crate::objective::LayoutMeasure;
use crate::objectives::{LayoutReport, Objectives};
use crate::placement::{PlacementInput, place};
use crate::probe::StepTwo;
use crate::repair::Repair;
use crate::settings::SettingsError;
use crate::template::KeptTemplate;

/// The try a run goes on from.
pub(crate) struct Kept {
    pub(crate) laid: Laid,
    pub(crate) report: LayoutReport,
    /// Its layout before anything stood on it, at its step 3's end.
    pub(crate) painted: Painted,
    /// The original's stream after its step 6.
    rand: CrtRand,
}

/// What `objectives` say of the layout of try `number` as the map has it after step 6, `sea` the sea it
/// is meant to have.
pub(crate) fn measured(
    frame: &Frame<'_>,
    objectives: &Objectives,
    laid: &Laid,
    sea: Option<u16>,
    number: u8,
) -> LayoutReport {
    // Never without a measure: step 6 has made its connections.
    let layout = LayoutMeasure::new(&laid.state(frame.positions), sea).unwrap_or_default();
    objectives.report(layout, number)
}

/// Makes `objectives`' tries for `template` on the empty map `cells` and keeps the best: the least
/// excess over the bounds, then the least cost, then the least number. The stream is left where the
/// kept try left it. Each try's own `Rng` is seeded by its number's draw from the attempt's `layouts`,
/// so what it draws does not depend on how many tries follow it; what sea the map is meant to have,
/// `objectives` say already ([`Objectives::meant`]).
///
/// # Errors
///
/// The first try's error if a ported step refuses every one; [`GenerateError::Stopped`] if the
/// trace stops the run before step 6.
// rule: RMG-ZON-001, RMG-ZON-007, RMG-ZON-008
pub(crate) fn best_of_tries<T: Trace>(
    stream: &mut Stream<'_, T>,
    frame: &Frame<'_>,
    objectives: &Objectives,
    template: &KeptTemplate,
    cells: &Cells,
    layouts: &mut Rng,
) -> Result<Kept, GenerateError> {
    let input = frame.layout_input(template);
    let zones = unplaced(stream, &input);
    let town_types: Vec<i32> = zones.iter().map(|g| g.town_type).collect();
    let step_2 = frame.partition_input();
    let placement = PlacementInput {
        zones: input.zones,
        connections: input.connections,
        positions: input.positions,
        town_types: &town_types,
        side: input.side,
        levels: input.levels,
        water: input.water,
        partition_units: step_2.partition_units,
    };
    let start = stream.rand;
    let mut probe = StepTwo::new(&input, step_2, &zones, start);
    let work = objectives.work / u64::from(objectives.tries.max(1));
    let sea = objectives.sea_target(input.water);
    let mut kept: Option<Kept> = None;
    // Without a try, which `Settings::check` refuses, its error.
    let mut first = GenerateError::Settings(SettingsError::Tries(0));
    let mut lost = 0;
    for number in 0..objectives.tries {
        stream.rand = start;
        let mut rng = Rng::from_seed(layouts.next_u64());
        let layout = place(&placement, objectives, work, &mut probe, &mut rng);
        stream.trace.try_begins(number, &layout, &mut probe);
        let mut gens = Vec::new();
        place_at(stream, &input, &zones, &layout, &mut gens);
        let repair = Repair {
            seed: rng.next_u64(),
            sea,
            gate_room: objectives.gate_room,
        };
        let (template, cells) = (template.clone(), cells.clone());
        let painted = frame.to_step_3(stream, template, gens, cells, Some(&repair));
        let laid = painted.and_then(|painted| {
            let laid = frame.to_step_6(stream, painted.clone())?;
            Ok((painted, laid))
        });
        match laid {
            Ok((painted, laid)) => {
                let report = measured(frame, objectives, &laid, sea, number);
                if (kept.as_ref()).is_none_or(|k| report.better_than(&k.report)) {
                    kept = Some(Kept {
                        laid,
                        report,
                        painted,
                        rand: stream.rand,
                    });
                }
            }
            Err(stopped @ GenerateError::Stopped { .. }) => return Err(stopped),
            Err(refused) => {
                if lost == 0 {
                    first = refused;
                }
                lost += 1;
            }
        }
    }
    let mut kept = kept.ok_or(first)?;
    (kept.report.lost, kept.report.sea) = (lost, sea);
    stream.rand = kept.rand;
    stream.trace.try_kept(&kept.report);
    Ok(kept)
}
