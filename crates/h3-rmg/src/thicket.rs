//! What an objective map's obstacles are asked besides the original's rules (E30 increment 5). Step
//! 6's plan says of every cell whether step 13 grows an obstacle from it or keeps it free, but for
//! those it leaves to chance: an obstacle grown beside may cover them or not.
//!
//! - **The passages hold** ([`hold`], RMG-AIM-060): before step 13 the cells left to chance over
//!   which a guard between zones could be walked round are given obstacles, and those that alone
//!   lead to a place are kept free.
//! - **The search** ([`Search`], RMG-AIM-061): on the finished map obstacles that stand where the
//!   plan leaves it to chance are moved until the strategic balance is fairer.

use alloc::vec;
use alloc::vec::Vec;

use crate::balance::{NEVER, Passages};
use crate::cells::Cells;
use crate::generate::GeneratedMap;
use crate::objects::{BORDER_GUARDS, Objects};
use crate::obstacles::PlanMark;
use crate::plan::Connected;
use crate::settings::COLOURS;
use crate::teams::Colours;

mod hold;
mod search;

#[cfg(feature = "lab")]
pub use hold::why::WayRound;
#[cfg(feature = "lab")]
pub(crate) use hold::why::why;
pub(crate) use hold::{Held, hold};
pub use search::Sought;
pub(crate) use search::seek;

/// The plan of an objective map's obstacles as step 13 found it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thicket {
    /// Per cell of the map, in its order ([`crate::Cells::cells`]), what the plan leaves it to;
    /// none where nothing may be built.
    pub marks: Vec<Option<PlanMark>>,
    /// The cells left to chance that were given obstacles so that the passages hold.
    pub walled: u32,
    /// Those kept free so that every place stays reached.
    pub kept: u32,
    /// What the search over the finished map's obstacles did; none if none was asked for or its map
    /// was not kept.
    pub sought: Option<Sought>,
    /// The objects placed before the first obstacle.
    pub(crate) placed: usize,
    /// Of the ways kept free those that lead round a guard, and how many guards are walked round for no
    /// such reason (feature `lab`).
    #[cfg(feature = "lab")]
    pub round: (Vec<WayRound>, u32),
}

/// The starts' ways to a map's places, and how they pass the guards between zones.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ways {
    /// The pairs of a start and a place that the plan's own ways join.
    pub planned: u32,
    /// Those for which a guard of a passage, or any of them, has to be passed on every way of the
    /// plan's own, but not on the finished map.
    pub round: u32,
    /// Those not joined on the finished map: an obstacle cut them off.
    pub cut: u32,
    /// The pairs that only cells left to chance join.
    pub chance: u32,
}

impl Ways {
    /// The ways on the finished map `map` beside those of its plan `marks`, [`Thicket::marks`] or
    /// what they were before the passages were made to hold, for heroes who buy `boats` or none.
    // rule: RMG-AIM-060
    pub fn of(map: &GeneratedMap, marks: &[Option<PlanMark>], boats: bool) -> Self {
        let pace = Passages::pace(boats);
        let unkept = |m: &Option<PlanMark>| matches!(m, Some(PlanMark::Obstacle | PlanMark::Loose));
        let unkept = marks.iter().enumerate().filter(|(_, m)| unkept(m));
        let unkept: Vec<usize> = unkept.map(|(i, _)| i).collect();
        let starts = starts(&map.colours, &map.cells);
        // Per start and place: joined on the map as it is and by the plan's own ways alone, past a
        // guard.
        let fronts = |guards: &[usize]| -> Vec<[u32; 2]> {
            let now = Passages::new(&map.cells, &map.objects, guards, &pace);
            let mut plan = now.clone();
            plan.close(&unkept, true);
            let views = [now, plan];
            let mut out = Vec::new();
            for &start in &starts {
                let [now, plan] = views.each_ref().map(|view| view.flood(start));
                for object in 0..map.objects.placed().len() {
                    let visitors = views[0].visitors(&map.objects, object);
                    out.push([&now, &plan].map(|front| Passages::least(front, &visitors)));
                }
            }
            out
        };
        let mut out = Self::default();
        let free = fronts(&[]);
        let mut round = vec![false; free.len()];
        // Each guard alone, then all of them: where two ways lead past one each, none of the two has
        // to be passed, but one has.
        let all = guards(&map.connected, &map.objects);
        for guards in all.chunks(1).chain([&all[..]]) {
            for (round, [now, plan]) in round.iter_mut().zip(fronts(guards)) {
                *round |= now < plan && plan != NEVER;
            }
        }
        for ([now, plan], round) in free.into_iter().zip(round) {
            let [now, plan] = [now, plan].map(|front| front != NEVER);
            out.planned += u32::from(plan);
            out.round += u32::from(round);
            out.cut += u32::from(plan && !now);
            out.chance += u32::from(now && !plan);
        }
        out
    }
}

/// What holds the passages: the monsters between two zones and the Border Guards.
pub(crate) fn guards(connected: &Connected, objects: &Objects) -> Vec<usize> {
    let all = objects.placed().iter().enumerate();
    let borders = all
        .filter(|(_, o)| o.class == BORDER_GUARDS)
        .map(|(k, _)| k);
    let monsters = connected.monsters.iter().map(|m| m.object);
    monsters.chain(borders).collect()
}

/// The cells the heroes of the colours that play set out from.
pub(crate) fn starts(colours: &Colours, cells: &Cells) -> Vec<usize> {
    let start = |colour| {
        let [x, y, z] = colours.start(colour)?;
        cells.index(x, y, z)
    };
    (0..COLOURS).filter_map(start).collect()
}

#[cfg(test)]
mod tests;
