//! The computer's town travel in its search (E31 T6c1, AI-Q78): the Castle Gate from a town of
//! the hero's team (`pathfinder_castle_gate` 0x56A850, CPU-PTH-008) and mode 4's Town Portal from
//! the start (`pathfinder_town_portal` 0x56B050, CPU-PTH-009), each a copy of a node relaxed onto
//! the entrance (town `+5` to `+7`) of a town of the hero's owner. What the adventure keeps no
//! record of is the caller's: a town's gate and the owner's purse ([`SearchAsks::castle_gate`],
//! [`SearchAsks::gate_purse`]), the spell ([`SearchJumps::portal`]).

use h3_contracts::TownId;

use super::marks::{BOAT, CASTLE_GATE, TOWN_PORTAL};
use super::{
    Frame, GatePurse, GateTown, Search, SearchAsks, SearchJumps, SearchMode, SearchNode,
    SearchPortal,
};
use crate::setup::Pos;

impl<A: SearchAsks> Search<'_, A> {
    /// The town whose entrance (its gate, town `+5` to `+7`) is `pos` (`town_at_entrance`
    /// 0x4BB870: the first in the towns' order).
    pub(super) fn town_at(&self, pos: Pos) -> Option<TownId> {
        self.towns_ids()
            .find(|&(town, _)| self.map.town_entrance(town) == Some(pos))
            .map(|(town, _)| town)
    }

    /// Every town by its `TownId` with its object index, in `TownId` order.
    fn towns_ids(&self) -> impl Iterator<Item = (TownId, usize)> + '_ {
        (0..=u16::MAX)
            .map(TownId::new)
            .zip(self.map.towns().iter().copied())
    }

    /// The searching hero's owner's towns (player `+0x3E`, `+0x40`), in the engine's order of a
    /// player's towns, `TownId`'s.
    fn own_towns(&self) -> impl Iterator<Item = TownId> + '_ {
        self.towns_ids()
            .filter(|&(_, index)| self.state.owner(index) == Some(self.owner))
            .map(|(town, _)| town)
    }

    /// `pathfinder_castle_gate` 0x56A850 from `node` on the entrance of `town` (CPU-PTH-008),
    /// asked from mode [`SearchMode::Threat`]: the start's town (`pathfinder_run` at 0x56B94C) or
    /// a town on the path that no guard stops (`pathfinder_town_case` 0x56AEDB, at 0x56AF17).
    ///
    /// Nothing unless the town's owner is of the searching hero's team (game `+0x1F879`: an
    /// ally's town too; a neutral one never) and the caller gives the town a gate
    /// ([`SearchAsks::castle_gate`], the original's faction test). In mode [`SearchMode::Plan`]
    /// the purse's covers ([`SearchAsks::gate_purse`]), in any other none (0x56A8E5). A town whose
    /// gate was never built needs it [`GateTown::Buyable`] and a cover, which it uses up, its
    /// value then taken off every copy's key (0x56A947..0x56A995); else nothing. Then each other
    /// town of the hero's owner in turn (0x56A998..0x56AABF) with a gate and no visitor (town
    /// `+0x10`, [`AdventureState::town_visitor`](crate::AdventureState::town_visitor)): one never
    /// built needs it buyable and a cover left (tested, not used up), its value off its copy's
    /// key too, else it is passed (0x56AA16..0x56AA3B); a copy of `node` on its entrance marked
    /// [`CASTLE_GATE`] (0x56AA7E) is relaxed from `node` in direction 0 at no price (the walk
    /// spends 100: survey §5.5 #58), with `node`'s key less those values and `node`'s guard
    /// (0x56AA83..0x56AAAA). The cost is the source town's (`building_cost` 0x5C1080), every
    /// gate's the same.
    // rule: CPU-PTH-008
    #[inline(never)]
    pub(super) fn castle_gate(&self, frame: &mut Frame, town: TownId, node: &SearchNode) {
        let team = (self.map.town_object(town))
            .and_then(|index| self.state.owner(index))
            .is_some_and(|owner| self.state.allied(owner, self.owner));
        let Some(gate) = team.then(|| self.asks.castle_gate(town)).flatten() else {
            return;
        };
        let purse = if self.start.mode == SearchMode::Plan {
            self.asks.gate_purse()
        } else {
            GatePurse::default()
        };
        let Some((covers, bought)) = Self::gate_bought(gate, purse) else {
            return;
        };
        let destinations = self
            .own_towns()
            .filter(|&other| other != town)
            .filter_map(|other| self.asks.castle_gate(other).map(|gate| (other, gate)))
            .filter(|&(other, _)| self.state.town_visitor(other).is_none())
            .filter_map(|(other, gate)| {
                let lowered = match gate {
                    GateTown::Built => Some(0),
                    GateTown::Buyable => (covers != 0).then_some(purse.value),
                    GateTown::Closed => None,
                };
                lowered.zip(self.map.town_entrance(other))
            });
        for (lowered, entrance) in destinations {
            let mut copy = SearchNode {
                pos: entrance,
                marks: node.marks | CASTLE_GATE,
                ..*node
            };
            let key = node.key.wrapping_sub(lowered).wrapping_add(bought);
            self.relax(frame, node, &mut copy, (0, 0), (key, node.guard, false));
        }
    }

    /// The source's gate in `pathfinder_castle_gate` 0x56A850 (0x56A947..0x56A995): the covers
    /// left and the change of the copies' keys, nothing for a gate the hero cannot pass: built,
    /// the covers kept and no change; buyable with a cover, one cover used and the value off.
    fn gate_bought(gate: GateTown, purse: GatePurse) -> Option<(i32, i32)> {
        match gate {
            GateTown::Built => Some((purse.covers, 0)),
            GateTown::Buyable if purse.covers != 0 => {
                Some((purse.covers.wrapping_sub(1), purse.value.wrapping_neg()))
            }
            GateTown::Buyable | GateTown::Closed => None,
        }
    }

    /// `pathfinder_town_portal` 0x56B050 from the start node `start` (CPU-PTH-009), in mode
    /// [`SearchMode::Plan`] alone (`pathfinder_run` at 0x56BA01).
    ///
    /// Nothing without the caller's portal ([`SearchJumps::portal`]: the spell available and its
    /// cost plus 20 within the spell points, 0x56B074..0x56B09F) or from a boat node (0x56B0A8).
    /// From Advanced ([`SearchPortal::mastery`] at least 2, 0x56B0E1) each town of the hero's owner
    /// without a visitor, in the owner's order (0x56B0EA..0x56B184); below it the owner's town
    /// on the start's level nearest the start (the squared distance of the columns and rows, the
    /// first on ties: 0x56B18F..0x56B23E), none when it has a visitor (0x56B251). Per town a copy
    /// of the start node on its entrance marked [`TOWN_PORTAL`] (0x56B363), its second cost
    /// 50 × (|dx| + |dy| + |dz| × (width + height) / 2 + 4) more (16 bits, 0x56B36D..0x56B3F4),
    /// relaxed from the start in direction 0 at the portal's price ([`SearchPortal::price`]) with
    /// the key 0 and the start's guard (0x56B3F8..0x56B410).
    // rule: CPU-PTH-009
    #[inline(never)]
    pub(super) fn town_portal(&self, frame: &mut Frame, start: &SearchNode) {
        let SearchJumps { portal, .. } = self.cast;
        let Some(portal) = portal.filter(|_| start.marks & BOAT == 0) else {
            return;
        };
        let free = |&(town, _): &(TownId, Pos)| self.state.town_visitor(town).is_none();
        let towns = self
            .own_towns()
            .filter_map(|town| self.map.town_entrance(town).map(|at| (town, at)));
        if portal.mastery >= 2 {
            for (_, at) in towns.filter(free) {
                self.portal_to(frame, start, at, portal);
            }
        } else {
            let from = start.pos;
            let mut nearest: Option<((TownId, Pos), i32)> = None;
            for (town, at) in towns.filter(|&(_, at)| at.level == from.level) {
                let dx = i32::from(at.x) - i32::from(from.x);
                let dy = i32::from(at.y) - i32::from(from.y);
                let distance = dx * dx + dy * dy;
                if nearest.is_none_or(|(_, best)| distance < best) {
                    nearest = Some(((town, at), distance));
                }
            }
            if let Some(((_, at), _)) = nearest.filter(|(town, _)| free(town)) {
                self.portal_to(frame, start, at, portal);
            }
        }
    }

    /// The Town Portal's copy of `start` onto the entrance `at` (0x56B2DF..0x56B416).
    fn portal_to(&self, frame: &mut Frame, start: &SearchNode, at: Pos, portal: SearchPortal) {
        let from = start.pos;
        let across = |a: u16, b: u16| (i32::from(a) - i32::from(b)).abs();
        let span = i32::from(self.map.width()) + i32::from(self.map.height());
        let levels = across(u16::from(at.level), u16::from(from.level)) * span / 2;
        let tiles = across(at.x, from.x) + levels + across(at.y, from.y) + 4;
        let mut copy = SearchNode {
            pos: at,
            marks: start.marks | TOWN_PORTAL,
            cost2: start.cost2.wrapping_add((tiles * 50) as u16),
            ..*start
        };
        let step = (0, portal.price);
        self.relax(frame, start, &mut copy, step, (0, start.guard, false));
    }
}
