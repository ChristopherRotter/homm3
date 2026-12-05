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
    ComputerSearch, DIRECTION_MASK, NoAsks, SearchFog, SearchJumps, SearchMode, SearchNode,
    SearchStart,
};
use crate::ruleset::AdventureRuleset;
use crate::setup::Pos;
use crate::state::AdventureState;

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
    /// `(cost − points − 1) / max + 1` with `max` the hero's day maximum. Not capped (the cursor's
    /// frame caps it at 3).
    pub day: u32,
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
    /// (`pathfinder_build_path` 0x56A0D0). None when `to` is the hero's tile or off the map. A
    /// query: nothing written, nothing drawn; `MoveHero` checks every step it is given.
    // rule: ADV-MOV-012
    pub fn route(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        (hero, to): (HeroId, Pos),
    ) -> Option<Route> {
        let (found, (origin, points, max)) = self.mouse_search(core, part, heroes, (hero, to))?;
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
                        day: if cost <= points {
                            0
                        } else {
                            (cost - points - 1) / max + 1
                        },
                    }
                })
                .collect(),
        })
    }

    /// The mouse's search of [`Self::route`] (mode [`SearchMode::Mouse`]) as it ends: every node it
    /// reached, with the hero's tile, its points left and its day's maximum (at least 1); none
    /// when the hero is not on the map, or `to` is its tile or off the map.
    // rule: ADV-MOV-012
    pub(super) fn mouse_search(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        (hero, to): (HeroId, Pos),
    ) -> Option<(ComputerSearch, (Pos, u32, u32))> {
        let on = self.hero(hero)?;
        let map = self.map();
        if to == on.pos || to.x >= map.width() || to.y >= map.height() || to.level >= map.levels() {
            return None;
        }
        let quirks = core.quirks();
        let start = SearchStart {
            player: on.owner,
            hero,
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
        search.until = Some(to);
        search.slips = quirks.is_enabled(ROUTE_SLIPS);
        if !search.slips {
            frame.limit = usize::MAX;
        }
        search.run(&mut frame);
        let found = ComputerSearch {
            bounds: frame.bounds,
            cells: frame.cells,
            reached: frame.reached,
            short: frame.short,
        };
        Some((found, (on.pos, on.movement, on.max_movement.max(1))))
    }
}
