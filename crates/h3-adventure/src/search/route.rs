//! A hero's route to a tile past today's reach (F4, MCL-Q88; ADV-MOV-012): the original's mouse
//! search, `movement_calculations_mouse` 0x4194A0 into `pathfinder_run` 0x56B440 in mode 0
//! ([`SearchMode::Mouse`]), and the path `pathfinder_build_path` 0x56A0D0 builds from it, each step
//! with the day the original's cursor counts for it (0x40E98F).

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::iter::successors;

use h3_content::{FLIGHT_READS_HIDDEN, ROUTE_SLIPS, Ruleset};
use h3_contracts::HeroId;
use h3_heroes::HeroDetails;

use super::marks::{DIRECTION_SHIFT, FROM_PLACE};
use super::{
    ComputerSearch, DIRECTION_MASK, Frame, NoAsks, SearchFog, SearchJumps, SearchMode, SearchNode,
    SearchStart, Watch,
};
use crate::movement::{day_maximum, details_of};
use crate::ruleset::{AdventureRuleset, Weekday};
use crate::setup::Pos;
use crate::state::{AdventureState, HeroOnMap};

/// The bound the mouse's run passes (0x41954D: 59 999), no node first reached at a cost above it.
const BOUND: u32 = 59_999;

/// A hero's route to a tile ([`AdventureState::route`]): its steps from the hero's tile, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    /// The hero's tile, where the route starts.
    pub origin: Pos,
    /// The steps, the first from the hero's tile, the last onto the destination.
    pub steps: Vec<RouteStep>,
}

/// A step of a [`Route`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteStep {
    /// The tile the step enters.
    pub pos: Pos,
    /// The direction it is entered by, `crate::movement::DIRECTIONS`' index (clockwise from
    /// north).
    pub direction: u8,
    /// The day it falls on, 0 today: the original's cursor count over its node (0x40E98F), 0
    /// while the path's cost up to it is within the hero's points left, else
    /// `(cost − points − 1) / max + 1` with `max` the hero's day maximum as kept since its turn's
    /// start (`ADV-QUIRK-71` on; without it [`DayMaxima`]'s count). Not capped (the cursor's
    /// frame caps it at 3).
    pub day: u32,
}

/// The day maxima a route's days are counted over (ADV-MOV-012; E12 T4b, ERA 2.200's two fixes
/// of the count): `week` a day to the week's end, the `left` days after today, `after` a day
/// past it. With `ADV-QUIRK-71` on the original's cursor (0x40E9A5): the hero's day maximum as
/// kept since its turn's start (`+0x49`, refreshed in the original only when the hero screen
/// closes), every day, no week's end; off, the hero's day maximum on its surface as it stands
/// (its army, its details, its owner's Lighthouses and its week marks, the search's own new
/// days') to the week's end, and after it without the week marks (the Stables' points end with
/// the week, `new_day_week_events` 0x4C8780).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DayMaxima {
    /// A day's maximum to the week's end, at least 1.
    pub(super) week: u32,
    /// The days of the week after today.
    pub(super) left: u32,
    /// A day's maximum past the week's end, at least 1.
    pub(super) after: u32,
}

impl DayMaxima {
    /// The original's count: `kept` (at least 1) every day.
    pub(super) const fn kept(kept: u32) -> Self {
        Self {
            week: kept,
            left: u32::MAX,
            after: kept,
        }
    }

    /// The day of a step whose path from the hero costs `cost`, `points` left today: 0 within
    /// them, else the days of `week` points the rest takes to the week's end, then those of
    /// `after` points.
    // rule: ADV-MOV-012
    pub(super) const fn day(self, cost: u32, points: u32) -> u32 {
        if cost <= points {
            return 0;
        }
        let rest = cost - points;
        let within = self.week.saturating_mul(self.left);
        if rest <= within {
            (rest - 1) / self.week + 1
        } else {
            self.left + (rest - within - 1) / self.after + 1
        }
    }
}

impl AdventureState {
    /// `hero`'s route to `to` (F4, MCL-Q88; ADV-MOV-012), if it is on the map and the search
    /// reaches `to` as a place: the original's mouse search (`movement_calculations_mouse`
    /// 0x4194A0) from the hero's tile with its points left, in a boat when it is in one, mode 0,
    /// bound 59 999, a fresh run (the mouse's resumed runs, manager `+0x50`, carry the hover's
    /// history), stopped once `to`'s place is reached ([`SearchMode::Mouse`]); its slips by
    /// `ADV-QUIRK-71` ([`ROUTE_SLIPS`]), the hidden tiles by `ADV-QUIRK-15` as the reach reads
    /// them ([`FLIGHT_READS_HIDDEN`]: on, the original's human branch, [`SearchFog::Human`]; off,
    /// the compromise, [`SearchFog::Assumed`]). The path is `to`'s place node's chain back to the
    /// hero over each node's source, of the kind its [`super::marks::FROM_PLACE`] says
    /// (`pathfinder_build_path` 0x56A0D0). None when `to` is the hero's tile or off the map. Each
    /// step's day by [`DayMaxima`] (`ADV-QUIRK-71`), `weekday` today's (the game's calendar,
    /// GAM-CAL-002). A query: nothing written, nothing drawn; `MoveHero` checks every step it is
    /// given.
    // rule: ADV-MOV-012
    pub fn route(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        (hero, to): (HeroId, Pos),
        weekday: Weekday,
    ) -> Option<Route> {
        let on = self.hero(hero)?;
        let found = self.mouse_search(core, part, heroes, (hero, to))?;
        let (origin, points) = (on.pos, on.movement);
        let maxima = self.route_maxima(core, part, heroes, on, weekday);
        // The chain from the destination's place back to the start, the one node whose source is
        // its own tile, each node's source of the kind its `FROM_PLACE` says: every step costs
        // more than nothing in mode 0, so the chain never returns to a node.
        let mut nodes: Vec<SearchNode> = successors(found.node(to), |node| {
            found.slot(node.from, node.marks & FROM_PLACE != 0)
        })
        .take_while(|node| node.from != node.pos)
        .collect();
        nodes.reverse();
        // An unreached destination has no chain.
        (!nodes.is_empty()).then(|| Route {
            origin,
            steps: nodes
                .iter()
                .map(|node| {
                    let cost = u32::from(node.cost);
                    RouteStep {
                        pos: node.pos,
                        direction: ((node.marks & DIRECTION_MASK) >> DIRECTION_SHIFT) as u8,
                        day: maxima.day(cost, points),
                    }
                })
                .collect(),
        })
    }

    /// [`DayMaxima`] for the hero `on` on `weekday`: with `ADV-QUIRK-71` the maximum kept since its
    /// turn's start; without it its day's maximum on
    /// its surface as it stands (as [`Self::day_maximum_of`]: its owner's Lighthouses, its week
    /// marks) to the week's end, the part's calendar's days after `weekday`, and the maximum
    /// without its week marks after it.
    // rule: ADV-MOV-012
    pub(super) fn route_maxima(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        on: &HeroOnMap,
        weekday: Weekday,
    ) -> DayMaxima {
        if core.quirks().is_enabled(ROUTE_SLIPS) {
            return DayMaxima::kept(on.max_movement.max(1));
        }
        let lighthouses = self.lighthouse_points(part, on.owner);
        let details = details_of(heroes, on.id);
        let marks = self.visit_marks(on.id).week_land_points(part);
        let computer = self.computer_points(core, part, on.owner);
        let week = day_maximum(core, part, details, on, (lighthouses, marks, computer));
        let after = day_maximum(core, part, details, on, (lighthouses, 0, computer));
        let days = part.params().calendar().week_days.get();
        DayMaxima {
            week: week.max(1),
            left: u32::from(days.saturating_sub(weekday.get())),
            after: after.max(1),
        }
    }

    /// The mouse's search of [`Self::route`] (mode [`SearchMode::Mouse`]) as it ends: every node it
    /// reached; none when the hero is not on the map, or `to` is its tile or off the map.
    // rule: ADV-MOV-012
    pub(super) fn mouse_search(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        (hero, to): (HeroId, Pos),
    ) -> Option<ComputerSearch> {
        let on = self.hero(hero)?;
        let map = self.map();
        if to == on.pos || to.x >= map.width() || to.y >= map.height() || to.level >= map.levels() {
            return None;
        }
        let frame = self.mouse_run((core, part), heroes, (on, Some(to)), &mut ());
        Some(ComputerSearch {
            bounds: frame.bounds,
            cells: frame.cells,
            reached: frame.reached,
            short: frame.short,
        })
    }

    /// The run of the mouse's search of the hero `on`, stopped at `until`, with none run to its end,
    /// `watch` seeing it: the frame it leaves.
    // rule: ADV-MOV-012
    pub(super) fn mouse_run(
        &self,
        (core, part): (&Ruleset, &AdventureRuleset),
        heroes: &[Arc<HeroDetails>],
        (on, until): (&HeroOnMap, Option<Pos>),
        watch: &mut impl Watch,
    ) -> Frame {
        let quirks = core.quirks();
        let start = SearchStart {
            player: on.owner,
            hero: on.id,
            from: on.pos,
            boat: on.boat.is_some(),
            bound: BOUND,
            points: on.movement,
            mode: SearchMode::Mouse,
            fog: if quirks.is_enabled(FLIGHT_READS_HIDDEN) {
                SearchFog::Human
            } else {
                SearchFog::Assumed
            },
            window: None,
            jumps: SearchJumps::default(),
            open: false,
        };
        let (mut search, mut frame) = self.prepare(core, part, heroes, (&start, on), &NoAsks);
        search.until = until;
        search.slips = quirks.is_enabled(ROUTE_SLIPS);
        if !search.slips {
            frame.limit = usize::MAX;
        }
        search.run_mouse(&mut frame, watch);
        frame
    }
}
