//! The objective generator's attempts (E30 increment 4, RMG-AIM-029): an attempt is a whole run,
//! steps 1 to 15, and the fairest map its layout gives ([`fairest`], [`recount`]). That is judged by the
//! [`GATES`]; one a gate refuses is thrown away and made again, [`Objectives::attempts`] times in all at
//! most. If none passes, the least bad is kept and its report says what it misses ([`FinishedReport`]).
//! As many starts shut in twice running end the run early: that is the template's with these players, not
//! the draws' ([`FinishedReport::shut`]).
//!
//! Attempt 0 draws what a run without gates draws. The later ones keep what was drawn for the map:
//! the template, the water, whether it is meant to have a sea. Drawn again, those would come as often as
//! the gates let them pass, not as often as they are meant to. All else is drawn anew, from a stream of
//! the seed and the attempt's number alone, so an attempt does not depend on how many follow it.
//!
//! The original's maps are never gated.

use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;
use h3_kernel::{Rng, StreamId};

use crate::balance::{BalanceMeasure, BalanceObjective, Fairness};
use crate::cells::Cells;
use crate::generate::{Frame, GenerateError, GeneratedMap, Stream, Trace, finish};
use crate::look::{LookMeasure, LookScore, LookTable};
use crate::objectives::Objectives;
use crate::part::{Zone, ZoneKind};
use crate::placement::PlacementInput;
use crate::redraws::{Redrawn, fairest, recount, redraw};
use crate::settings::{COLOURS, SettingsError};
use crate::template::KeptTemplate;
use crate::thicket::seek;
use crate::towns::{Town, asks_for_own_town};
use crate::tries::best_of_tries;

/// The most attempts a run may ask for: each is a whole run, so that settings from outside cannot ask
/// for an endless one (ADR-0008).
pub const MAX_ATTEMPTS: u8 = 8;

/// The number the search over the kept map's obstacles draws by in an attempt's place: no
/// attempt's.
const SEARCH: u8 = u8::MAX;

/// Why a finished map is not taken as it is, or why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// A step could not go on: the attempt has no map.
    Failed(GenerateError),
    /// So many of the players asked for have no main town of their own: nobody can play them.
    NoStart {
        /// How many.
        players: u8,
    },
    /// The balance is above a bound ([`crate::Fairness::bounds`]).
    Unfair {
        /// The objective.
        objective: BalanceObjective,
        /// Its bound, in ten-thousandths.
        bound: u16,
        /// Its score, in ten-thousandths: above the bound.
        score: u32,
    },
    /// The map looks less like the original's than the run's limit asks (RMG-AIM-049).
    Look {
        /// The limit, [`Objectives::look`].
        limit: u16,
        /// The look, above it.
        look: LookScore,
    },
}

impl Refusal {
    /// How far the map is from being taken, in ten-thousandths; none if no map is better than this
    /// one.
    pub fn excess(&self) -> Option<u32> {
        match self {
            Self::Failed(_) | Self::NoStart { .. } => None,
            Self::Unfair { bound, score, .. } => Some(score.saturating_sub(u32::from(*bound))),
            Self::Look { limit, look } => Some(look.score.saturating_sub(u32::from(*limit))),
        }
    }

    /// The generation's error if every attempt ends so; none for a map that can be kept.
    fn error(self) -> Option<GenerateError> {
        match self {
            Self::Failed(error) => Some(error),
            Self::NoStart { players } => Some(GenerateError::NoStart { players }),
            Self::Unfair { .. } | Self::Look { .. } => None,
        }
    }
}

/// An attempt that was thrown away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thrown {
    /// Its number, from 0.
    pub number: u8,
    /// Why.
    pub refusals: Vec<Refusal>,
}

/// A finished map's balance, as its generation judged it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceReport {
    /// The scores, and what each start gets.
    pub measure: BalanceMeasure,
    /// Their mean under the weights ([`BalanceMeasure::total`]).
    pub total: u32,
}

/// What a generation says of the finished map it kept, beside its layout's
/// [`crate::LayoutReport`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FinishedReport {
    /// The kept attempt's number, from 0.
    pub attempt: u8,
    /// What the gates hold against the kept map: nothing, unless they refused every attempt.
    pub refusals: Vec<Refusal>,
    /// The other attempts made, in their order.
    pub thrown: Vec<Thrown>,
    /// The kept map's balance.
    pub balance: Option<BalanceReport>,
    /// How far the kept map is from the original's look; none without a limit to hold it to
    /// ([`Objectives::look`]).
    pub look: Option<LookScore>,
    /// Every map made on the kept attempt's layout, by its number: 0 the attempt's first, then its
    /// redraws (RMG-AIM-030), each before any recount.
    pub redraws: Vec<Redrawn>,
    /// The kept one's number.
    pub redraw: u8,
    /// How many of its recounts made the kept map fairer and were kept (RMG-AIM-031).
    pub recounts: u16,
}

impl FinishedReport {
    /// The refusals' excess in all ([`Refusal::excess`]): 0 for a map every gate passed, none for
    /// one that is not to be kept.
    pub fn excess(&self) -> Option<u32> {
        let each = self.refusals.iter().map(Refusal::excess);
        each.sum()
    }

    /// The share of starts shut in, where the map is refused for it. Of 812 cases seven had the same twice
    /// running; six of those had it on all four attempts (`docs/epics/E30-log-fair.md`).
    fn shut(&self) -> Option<u32> {
        self.refusals.iter().find_map(|refusal| match refusal {
            Refusal::Unfair {
                objective: BalanceObjective::Shut,
                score,
                ..
            } => Some(*score),
            _ => None,
        })
    }
}

impl BalanceReport {
    /// What `fairness` says of a map measured so.
    pub(crate) fn new(measure: BalanceMeasure, fairness: &Fairness) -> Self {
        Self {
            total: measure.total(&fairness.weights),
            measure,
        }
    }
}

/// What finished maps are judged by.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bar<'a> {
    /// The run's objectives, the limits among them.
    pub(crate) objectives: &'a Objectives,
    /// The original's maps the look is compared with.
    look: Option<&'a LookTable>,
    /// The gates, in their order. After one whose refusal leaves nothing to keep the others are not
    /// asked.
    gates: &'a [Gate],
}

impl Bar<'_> {
    /// `map` as the gates find it.
    pub(crate) fn judge(&self, map: GeneratedMap) -> Judged {
        let mut report = FinishedReport::default();
        for gate in self.gates {
            gate(&map, self, &mut report);
            if report.excess().is_none() {
                break;
            }
        }
        Judged { map, report }
    }
}

/// A finished map and what the gates say of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Judged {
    pub(crate) map: GeneratedMap,
    pub(crate) report: FinishedReport,
}

/// A gate: judges a finished map and writes into the map's report what it measured and, if it refuses
/// the map, why.
type Gate = fn(&GeneratedMap, &Bar<'_>, &mut FinishedReport);

/// The gates of every run.
const GATES: [Gate; 3] = [start, balance, look];

/// Whether `colour` plays `map` from a main town of its own. The header names the first town of a
/// colour's start zone, a neutral one where the zone has no other.
fn starts(map: &GeneratedMap, colour: usize) -> bool {
    let at = map.colours.start(colour);
    let cell = at.and_then(|[x, y, z]| map.cells.index(x, y, z));
    cell.is_some_and(|cell| {
        let on = map.cells.objects_of(cell);
        let own = |t: &Town| usize::try_from(t.owner) == Ok(colour);
        let mut towns = map.placed.towns.iter();
        towns.any(|t| own(t) && on.contains(&(t.object as u32)))
    })
}

/// Refuses a map on which a player asked for has no main town of its own. A start zone's town may
/// find no place; the original goes on without it.
fn start(map: &GeneratedMap, _: &Bar<'_>, report: &mut FinishedReport) {
    let asked = map.settings.players + map.settings.computers;
    let started = (0..COLOURS).filter(|&colour| starts(map, colour));
    let players = asked.saturating_sub(started.count() as u8);
    if players > 0 {
        report.refusals.push(Refusal::NoStart { players });
    }
}

/// Measures the balance and refuses a map above one of its bounds.
fn balance(map: &GeneratedMap, bar: &Bar<'_>, report: &mut FinishedReport) {
    let fairness = &bar.objectives.fairness;
    let measure = BalanceMeasure::new(map, fairness);
    report.refusals.extend(unfair(&measure, fairness));
    report.balance = Some(BalanceReport::new(measure, fairness));
}

/// `fairness`' bounds that `measure` is above.
pub(crate) fn unfair(
    measure: &BalanceMeasure,
    fairness: &Fairness,
) -> impl Iterator<Item = Refusal> {
    let all = BalanceObjective::ALL.into_iter().zip(fairness.bounds);
    all.filter_map(|(objective, bound)| {
        let (bound, score) = (bound?, measure.get(objective));
        (score > u32::from(bound)).then_some(Refusal::Unfair {
            objective,
            bound,
            score,
        })
    })
}

/// Refuses a map farther from the look of the original's than the limit.
// rule: RMG-AIM-049
fn look(map: &GeneratedMap, bar: &Bar<'_>, report: &mut FinishedReport) {
    let Some((limit, table)) = bar.objectives.look.zip(bar.look) else {
        return;
    };
    let look = table.score(&LookMeasure::new(map));
    report.look = Some(look);
    if look.score > u32::from(limit) {
        report.refusals.push(Refusal::Look { limit, look });
    }
}

/// Whose draws a stream gives: an attempt's, of its layout and the map made with it, or those of one of
/// its redraws or recounts.
#[derive(Debug, Clone, Copy, Default)]
struct Part {
    /// The attempt, from 0.
    attempt: u8,
    /// Its redraw, from 1; 0: none.
    redraw: u8,
    /// Its recount, from 1; 0: none.
    recount: u16,
}

impl Part {
    /// Its stream: the map's layout stream, and for all but the first attempt's own that of a seed no
    /// map has, the numbers above the seed's 32 bits. So none depends on how many of a kind are made.
    fn luck(self, seed: u32) -> Rng {
        let numbers =
            u32::from(self.recount) << 16 | u32::from(self.redraw) << 8 | u32::from(self.attempt);
        let seed = u64::from(numbers) << 32 | u64::from(seed);
        Rng::for_stream(seed, StreamId::MAP_LAYOUT)
    }

    /// The original's stream as its own first number seeds it.
    fn rand(self, seed: u32) -> CrtRand {
        CrtRand::new(self.luck(seed).next_u32())
    }
}

/// The players at a position no start zone of `zones` has (RMG-QUIRK-24), or none that asks for a town
/// of theirs: no map gives them a start. A template with such a player is not drawn, and one asked for is
/// not made.
// rule: RMG-AIM-029
pub fn unseated(zones: &[Zone], positions: &[Option<u8>; COLOURS]) -> u8 {
    let starts = |zone: &&Zone| matches!(zone.kind, ZoneKind::HumanStart | ZoneKind::ComputerStart);
    let none = (1..).zip(positions).filter(|(position, colour)| {
        let mut starts = zones.iter().filter(starts);
        let seats = |zone: &Zone| zone.ownership == *position && asks_for_own_town(zone);
        colour.is_some() && !starts.any(seats)
    });
    none.count() as u8
}

/// Makes the objective map of `frame` for `template` on the empty map `cells`: the best of its
/// attempts ([`best`]). `stream` stands where the frame's draws end.
///
/// # Errors
///
/// [`best`]'s; [`GenerateError::NoStart`] before any attempt where none could help ([`unseated`]).
// rule: RMG-AIM-029
pub(crate) fn attempts<T: Trace>(
    stream: Stream<'_, T>,
    frame: &Frame<'_>,
    objectives: &Objectives,
    template: &KeptTemplate,
    cells: &Cells,
) -> Result<GeneratedMap, GenerateError> {
    let players = unseated(&template.zones, frame.positions);
    if players > 0 {
        return Err(GenerateError::NoStart { players });
    }
    let Stream { mut rand, trace } = stream;
    let mut layouts = Part::default().luck(frame.seed);
    // What the kind asks of the map: no town types, which are each attempt's own.
    let map = PlacementInput {
        zones: &template.zones,
        connections: &template.connections,
        town_types: &[],
        positions: frame.positions,
        side: frame.run.size.side(),
        levels: 1 + i32::from(frame.run.two_levels),
        water: frame.run.water,
        partition_units: false,
    };
    let objectives = &objectives.meant(&map, &mut layouts);
    let bar = Bar {
        objectives,
        look: frame.part.look(),
        gates: &GATES,
    };
    let map = best(&bar, |attempt| {
        let part = Part {
            attempt,
            ..Part::default()
        };
        if attempt > 0 {
            layouts = part.luck(frame.seed);
            rand = CrtRand::new(layouts.next_u32());
        }
        trace.attempt_begins(attempt);
        let mut stream = Stream::from(rand, &mut *trace);
        let kept = best_of_tries(
            &mut stream,
            frame,
            objectives,
            template,
            cells,
            &mut layouts,
        )?;
        let (rand, report) = (stream.rand, kept.report);
        let mut first = Some(kept.laid);
        let mut one = fairest(&bar, |number| {
            if let Some(laid) = first.take() {
                let stream = Stream::from(rand, &mut *trace);
                return finish(stream, frame, laid, Some(report.clone()));
            }
            trace.redraw_begins(number);
            let redraw_of = Part {
                redraw: number,
                ..part
            };
            let stream = Stream::from(redraw_of.rand(frame.seed), &mut *trace);
            redraw(stream, frame, objectives, &kept.painted, &report)
        })?;
        recount(&mut one, objectives, |recount| {
            Part { recount, ..part }.rand(frame.seed)
        });
        Ok(one)
    })?;
    Ok(sought(map, &bar, frame))
}

/// The kept map `map` with its obstacles moved until it is fairer (RMG-AIM-061),
/// [`Objectives::moves`] times at most; as it was if that takes it farther beyond the look's limit.
fn sought(map: GeneratedMap, bar: &Bar<'_>, frame: &Frame<'_>) -> GeneratedMap {
    if bar.objectives.moves == 0 {
        return map;
    }
    let mut moved = map.clone();
    seek(
        &mut moved,
        bar.objectives,
        &frame.obstacles(),
        &mut Part {
            attempt: SEARCH,
            ..Part::default()
        }
        .luck(frame.seed),
    );
    let mut report = FinishedReport {
        refusals: Vec::new(),
        balance: None,
        look: None,
        ..map.finished.clone().unwrap_or_default()
    };
    balance(&moved, bar, &mut report);
    look(&moved, bar, &mut report);
    let beyond = |report: &FinishedReport| -> Option<u32> {
        let looks = report.refusals.iter();
        let looks = looks.filter(|r| matches!(r, Refusal::Look { .. }));
        looks.map(Refusal::excess).sum()
    };
    if beyond(&report) > map.finished.as_ref().and_then(beyond) {
        return map;
    }
    moved.finished = Some(report);
    moved
}

/// The first of the maps `make` makes, by their attempts' numbers, that every gate passes; after
/// [`Objectives::attempts`] of them, or two running with as many starts shut in, the one with the least
/// excess, the earlier of equals.
///
/// # Errors
///
/// The first attempt's if none left a map to keep: its step's error or [`GenerateError::NoStart`].
/// [`GenerateError::Stopped`] at once: the trace stops the run, no attempt fails by it.
fn best(
    bar: &Bar<'_>,
    mut make: impl FnMut(u8) -> Result<Judged, GenerateError>,
) -> Result<GeneratedMap, GenerateError> {
    let mut kept: Option<(GeneratedMap, FinishedReport, u32)> = None;
    let mut thrown = Vec::new();
    let mut shut = None;
    for number in 0..bar.objectives.attempts {
        let Judged { map, mut report } = match make(number) {
            Ok(judged) => judged,
            Err(stopped @ GenerateError::Stopped { .. }) => return Err(stopped),
            Err(error) => {
                let refusals = alloc::vec![Refusal::Failed(error)];
                thrown.push(Thrown { number, refusals });
                continue;
            }
        };
        report.attempt = number;
        let before = core::mem::replace(&mut shut, report.shut());
        let done = report.refusals.is_empty() || shut.is_some() && shut == before;
        let least = kept.as_ref().map(|k| k.2);
        let other = match report.excess() {
            Some(excess) if least.is_none_or(|least| excess < least) => {
                kept.replace((map, report, excess)).map(|k| k.1)
            }
            _ => Some(report),
        };
        // One that is no longer the least bad goes back among those before it.
        if let Some(other) = other {
            let number = other.attempt;
            let at = thrown.partition_point(|t: &Thrown| t.number < number);
            let refusals = other.refusals;
            thrown.insert(at, Thrown { number, refusals });
        }
        if done {
            break;
        }
    }
    if let Some((mut map, report, _)) = kept {
        map.finished = Some(FinishedReport { thrown, ..report });
        return Ok(map);
    }
    // Without an attempt, which `Settings::check` refuses, its error.
    let none = GenerateError::Settings(SettingsError::Attempts(0));
    let mut errors = (thrown.into_iter().flat_map(|t| t.refusals)).filter_map(Refusal::error);
    Err(errors.next().unwrap_or(none))
}

#[cfg(test)]
pub(crate) mod tests;
