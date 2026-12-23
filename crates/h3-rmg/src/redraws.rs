//! What an attempt does to make its map fairer (E30 increment 6), its layout paid for:
//!
//! - **redraws** (RMG-AIM-030): steps 4 to 15 once more on the same layout, from other draws, so
//!   towns, mines, treasure, guards, obstacles and roads as the original would as soon have made
//!   them. The fairest map is kept ([`fairest`]);
//! - **recounts** (RMG-AIM-031): on that map some guards' counts drawn again as the original draws
//!   them, each time from the fairest so far ([`recount`]). Nothing moves, so it looks the same.
//!
//! Neither touches what the template promises: every map is the ported steps' own, every count one the
//! original gives a guard of that value. Only finished maps are compared, since what the balance says
//! before the obstacles and roads stand does not foretell it (`docs/epics/E30-log-objects.md`).

use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use crate::attempts::{BalanceReport, Bar, Judged, Refusal, unfair};
use crate::balance::BalanceMeasure;
use crate::generate::{
    Frame, GenerateError, GeneratedMap, NoTrace, Painted, Stream, Trace, finish,
};
use crate::guards::{Monster, drawn_count};
use crate::objectives::{LayoutReport, Objectives};
use crate::tries::measured;

/// A recount draws the count of one guard in so many again. Fewer guards change less than the map
/// needs, more undo what the recounts before won (`docs/epics/E30-log-objects.md`).
const PART: u32 = 6;

/// How many redraws more a layout gets, one by one, while the gates refuse all of its maps. Where one was
/// refused the next passed in 10 of 20 cases and the one after in 4 of 10, each for two fifths of what a new
/// attempt costs, which passes in 6 of 10; further ones hardly did (`docs/epics/E30-log-fairest.md`).
pub(crate) const RESCUES: u8 = 2;

/// A map made on a layout, as the gates found it before any recount.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redrawn {
    /// What they hold against it.
    pub refusals: Vec<Refusal>,
    /// Its balance's total; none without a map or a start for every player.
    pub balance: Option<u32>,
}

impl Judged {
    /// What the maps of one layout are compared by, the least the best: how far the gates' refusals
    /// are from being none, a map not to be kept after all others; the layout's excess over its own
    /// bounds, which step 6 has a part in; the balance.
    fn rank(&self) -> (u32, u32, u32) {
        let (map, report) = (&self.map, &self.report);
        (
            report.excess().unwrap_or(u32::MAX),
            map.report.as_ref().map_or(0, LayoutReport::excess),
            report.balance.as_ref().map_or(0, |b| b.total),
        )
    }
}

/// The best of the maps `make` makes on one layout, by their numbers: 0 the attempt's first, then
/// [`Objectives::redraws`] more, all of them made. One a gate refuses loses to any that passes, the
/// fairer wins, the earlier of equals. If they are all refused, up to [`RESCUES`] more follow until one
/// passes: the layout is paid for, a new attempt's is not. Without redraws there are none of these.
///
/// # Errors
///
/// The first map's if a step refuses every one; [`GenerateError::Stopped`] at once.
// rule: RMG-AIM-030
pub(crate) fn fairest(
    bar: &Bar<'_>,
    mut make: impl FnMut(u8) -> Result<GeneratedMap, GenerateError>,
) -> Result<Judged, GenerateError> {
    let mut made = Vec::new();
    let mut judged = |number| {
        let one = make(number).map(|map| bar.judge(map));
        made.push(match &one {
            Ok(Judged { report, .. }) => Redrawn {
                refusals: report.refusals.clone(),
                balance: report.balance.as_ref().map(|b| b.total),
            },
            Err(error) => Redrawn {
                refusals: vec![Refusal::Failed(error.clone())],
                balance: None,
            },
        });
        one
    };
    let (mut best, mut kept) = (judged(0), 0);
    let redraws = bar.objectives.redraws;
    for number in 1..=bar.objectives.most_redraws() {
        let done = match &best {
            Err(GenerateError::Stopped { .. }) => true,
            Ok(best) => number > redraws && best.report.refusals.is_empty(),
            Err(_) => false,
        };
        if done {
            break;
        }
        let one = judged(number);
        let better = match (&one, &best) {
            (Ok(one), Ok(best)) => one.rank() < best.rank(),
            // The trace stops the run, whatever was made before.
            (Err(GenerateError::Stopped { .. }), _) => true,
            (one, _) => one.is_ok(),
        };
        if better {
            (best, kept) = (one, number);
        }
    }
    let mut best = best?;
    (best.report.redraws, best.report.redraw) = (made, kept);
    Ok(best)
}

/// The map of the layout `painted` drawn anew, its towns to its teams, by the original's `stream`.
/// Step 6 makes the connections of the layout anew too: what `first` says of the layout is measured
/// again.
///
/// # Errors
///
/// A step's own, as [`crate::generate`]'s.
// rule: RMG-AIM-030
pub(crate) fn redraw<T: Trace>(
    mut stream: Stream<'_, T>,
    frame: &Frame<'_>,
    objectives: &Objectives,
    painted: &Painted,
    first: &LayoutReport,
) -> Result<GeneratedMap, GenerateError> {
    let laid = frame.to_step_6(&mut stream, painted.clone())?;
    let report = LayoutReport {
        lost: first.lost,
        sea: first.sea,
        ..measured(frame, objectives, &laid, first.sea, first.number)
    };
    finish(stream, frame, laid, Some(report))
}

/// The guard monsters of `map`, in placing order.
fn guards(map: &GeneratedMap) -> impl Iterator<Item = &Monster> {
    let placed = map.connected.monsters.iter().chain(&map.mined.monsters);
    placed.chain(&map.treasured.monsters)
}

/// The counts of `map`'s guards ([`guards`]) with one in [`PART`] of them drawn again by `rand`, for the
/// value the guard was made for as the original draws it (RMG-CON-021).
fn recounted(map: &GeneratedMap, rand: CrtRand) -> Vec<i32> {
    // No draw of the original's: no trace is told.
    let mut trace = NoTrace;
    let mut stream = Stream::from(rand, &mut trace);
    let count = |m: &Monster| {
        if !stream.rand.rand().is_multiple_of(PART) {
            return m.count;
        }
        let creature = map.objects.placed().get(m.object);
        let creature = creature.map_or(u32::MAX, |o| o.subclass);
        let ai = map.generators.worth(creature, 1).cast_signed();
        drawn_count(&mut stream, m.value, ai).unwrap_or(m.count)
    };
    guards(map).map(count).collect()
}

/// Gives `map`'s guards ([`guards`]) the counts `counts`.
fn count(map: &mut GeneratedMap, counts: &[i32]) {
    let placed = map.connected.monsters.iter_mut();
    let placed = placed.chain(&mut map.mined.monsters);
    let placed = placed.chain(&mut map.treasured.monsters);
    placed.zip(counts).for_each(|(m, &count)| m.count = count);
}

/// Counts some of `one`'s guards again [`Objectives::recounts`] times, each time by the stream `rand` has
/// for its number from 1 on and from the fairest counts so far, and keeps what makes the map fairer:
/// less above the balance's bounds, then a smaller total. A map without a start for every player stays
/// as it is.
// rule: RMG-AIM-031
pub(crate) fn recount(one: &mut Judged, objectives: &Objectives, rand: impl Fn(u16) -> CrtRand) {
    let fairness = &objectives.fairness;
    let Judged { map, report } = one;
    let Some(mut best) = report.balance.take() else {
        return;
    };
    let rank = |b: &BalanceReport| -> (u32, u32) {
        let above = unfair(&b.measure, fairness).filter_map(|r| r.excess());
        (above.sum(), b.total)
    };
    for number in 1..=objectives.recounts {
        let was: Vec<i32> = guards(map).map(|m| m.count).collect();
        let now = recounted(map, rand(number));
        if now == was {
            continue;
        }
        count(map, &now);
        let balance = BalanceReport::new(BalanceMeasure::new(map, fairness), fairness);
        if rank(&balance) < rank(&best) {
            best = balance;
            report.recounts += 1;
        } else {
            count(map, &was);
        }
    }
    // In the gates' order: the bounds' refusals before the look's.
    let other = |r: &Refusal| !matches!(r, Refusal::Unfair { .. });
    report.refusals.retain(other);
    report.refusals.splice(..0, unfair(&best.measure, fairness));
    report.balance = Some(best);
}

#[cfg(test)]
mod tests;
