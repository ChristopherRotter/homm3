//! The computer's answers to its search's Castle Gate (E31 T6c2a, AI-Q79; CPU-PLN-010): what
//! `pathfinder_castle_gate` 0x56A850 reads of the game itself and the adventure keeps no record of
//! (`h3_adventure::search`'s `castle_gate` and `gate_purse` asks, CPU-PTH-008): each town's gate
//! and the searching hero's owner's purse for the gates its walk buys.
//!
//! The answers are read once per search, on its first ask (the search asks at every passage
//! through a town of the hero's team and once per other own town of each), never per ask from the
//! town state (`TRAPS.md`, the search's town travel).

use alloc::vec::Vec;
use core::cell::Cell;

use h3_adventure::search::{GatePurse, GateTown};
use h3_adventure::{ComputerSearch, Pos, SearchAsks, SearchStart};
use h3_content::ResourceId;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_towns::{BuildingId, Town};

use super::super::build;
use super::super::objects;
use super::super::towns::Asked;
use super::boxed::boxed;
use crate::{GameRuleset, GameState};

#[cfg(test)]
pub(in crate::computer) mod tests;

/// The purse's covers at most (0x56A8ED: 2, the source's gate and a destination's).
const MOST_COVERS: i32 = 2;

/// Each town's Castle Gate by `TownId` as one search reads it, and the gate's cost.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::computer) struct Gates {
    /// The towns' gates in `TownId` order; none for a town whose faction has no gate (the
    /// original's faction test against 3; the engine's building of role `castle_gate`,
    /// TWN-CGT-001).
    towns: Vec<Option<GateTown>>,
    /// The gate's cost by resource as the original reads it (`building_cost` 0x5C1080 of
    /// building 22, `build::cost_of`): the first gated town's, every gate's the same in the
    /// original (the Inferno's alone); none without a gated town.
    cost: Vec<i32>,
}

impl Gates {
    /// The gates as the threat fold's searches read them (mode 3: CPU-STA-004's reach and the
    /// danger map, CPU-WLK-010): each town's gate built (its building of role `castle_gate` ever
    /// built, town `+0x158`: `h3_towns::castle_gate_built`), else closed. In mode 3 the search
    /// covers no purchase (0x56A8E5), so a gate never built passes nothing, buyable or not: the
    /// buy test is not read there.
    // rule: CPU-PLN-010
    pub(in crate::computer) fn built(state: &GameState, rules: &GameRuleset) -> Self {
        Self::read(state, rules, |_, _, _| GateTown::Closed)
    }

    /// The gates as `player`'s planning reads them (modes 4 and 5): built as [`Self::built`];
    /// else buyable where `town_can_buy` 0x5C0D20 of building 22 says yes (the policy's buy test,
    /// as the visit's: the town not marked, its day's mark or the second day the policy keeps in
    /// `kept`, CPU-TWN-011; the building in the hall's offer of `player`'s own town with its
    /// requirements built, `build::buildable_now`), else closed. An ally's town is never
    /// buyable: the engine's build refuses another player's town, so no player's treasury pays
    /// another's jump (`TWN-QUIRK-39`, exploit-fix; the original's `town_can_buy` reads no
    /// owner).
    // rule: CPU-PLN-010
    pub(in crate::computer) fn of(
        state: &GameState,
        rules: &GameRuleset,
        player: PlayerId,
        kept: &[TownId],
    ) -> Self {
        Self::read(state, rules, |id, town, gate| {
            let buyable = !build::marked(state, kept, id)
                && build::buildable_now(state, rules, player, (id, town)).contains(gate);
            if buyable {
                GateTown::Buyable
            } else {
                GateTown::Closed
            }
        })
    }

    /// These gates with each of `towns` closed (E31 T6g, AI-Q93: the towns the hero left by a
    /// free jump this turn on the fixed side, so that its jumps end; the original's jump costs 100
    /// points, which ends them).
    // rule: CPU-PLN-010
    pub(in crate::computer) fn closing(mut self, towns: impl Iterator<Item = TownId>) -> Self {
        for town in towns {
            if let Some(gate) = self.towns.get_mut(town.index()).and_then(Option::as_mut) {
                *gate = GateTown::Closed;
            }
        }
        self
    }

    /// The towns' gates, `unbuilt` answering for a gate never built (the town, its record and
    /// the gate's building), with the first gated town's cost.
    fn read(
        state: &GameState,
        rules: &GameRuleset,
        unbuilt: impl Fn(TownId, &Town, BuildingId) -> GateTown,
    ) -> Self {
        let (core, part) = (rules.core(), rules.towns());
        let mut cost = Vec::new();
        let store = state.towns();
        let towns = (0..=u16::MAX)
            .map(TownId::new)
            .map_while(|id| store.get(id).map(|town| (id, town)))
            .map(|(id, town)| {
                let record = part.town(town.faction());
                let gate = record.and_then(|record| {
                    let found = record.buildings.iter().enumerate();
                    found
                        .filter(|(_, b)| b.roles.castle_gate)
                        .find_map(|(at, b)| BuildingId::from_index(at).map(|id| (id, b)))
                });
                gate.map(|(gate, building)| {
                    if cost.is_empty() {
                        cost = build::cost_of((core, part), town.faction(), building);
                    }
                    if h3_towns::castle_gate_built(town, part) {
                        GateTown::Built
                    } else {
                        unbuilt(id, town, gate)
                    }
                })
            })
            .collect();
        Self { towns, cost }
    }

    /// `town`'s gate; none for a town without one, or not in the store.
    pub(in crate::computer) fn town(&self, town: TownId) -> Option<GateTown> {
        self.towns.get(town.index()).copied().flatten()
    }

    /// The purse of the searching hero's owner (`pathfinder_castle_gate` 0x56A850 at
    /// 0x56A8ED..0x56A93C; mode 4 alone): the times its treasury (player `+0x9C`, the state's)
    /// covers the gate's cost, from 2, for each resource whose cost is above 0 in order the lesser
    /// of the count and the amount over that cost (a signed 32-bit division), stopping at 0; and
    /// the cost's worth to it (`ai_resources_value` 0x526C70, `objects::resources_value`).
    // rule: CPU-PLN-010
    pub(in crate::computer) fn purse(&self, asked: Asked<'_, '_>) -> GatePurse {
        let player = asked.hero.hero.on_map.owner;
        let held = super::super::trades::treasury(asked.hero.state, player);
        let mut covers = MOST_COVERS;
        let amounts = held.iter().copied().chain(core::iter::repeat(0));
        for (&cost, amount) in self.cost.iter().zip(amounts) {
            if cost <= 0 {
                continue;
            }
            covers = amount.wrapping_div(cost).min(covers);
            if covers == 0 {
                break;
            }
        }
        let amounts: Vec<(ResourceId, i32)> = (0..=u16::MAX)
            .map(ResourceId::from_raw)
            .zip(self.cost.iter().copied())
            .collect();
        GatePurse {
            covers,
            value: objects::resources_value(asked, &amounts),
        }
    }
}

/// The asks of the threat fold's searches (mode 3: CPU-STA-004's reach of each enemy hero, the
/// danger map's, CPU-WLK-010): no danger, no fight answer (mode 3 asks none: 0, as
/// `h3_adventure::NoAsks`), no boat marks, the built gates ([`Gates::built`]); the hero lifted off
/// its tile meanwhile: none in the fold, the hero whose danger map it is ([`super::danger_map`]:
/// the original lifts it just before, CPU-WLK-015).
pub(in crate::computer) struct Threat<'g> {
    /// The built gates.
    gates: &'g Gates,
    /// The hero lifted off its tile, if one is.
    lifted: Option<HeroId>,
    /// Whether the search asked of a passage it may go through: a teleporter, a built gate.
    passed: Cell<bool>,
}

impl<'g> Threat<'g> {
    /// The asks with the built gates `gates` and the hero lifted off its tile, if one is.
    pub(in crate::computer) const fn new(gates: &'g Gates, lifted: Option<HeroId>) -> Self {
        Self {
            gates,
            lifted,
            passed: Cell::new(false),
        }
    }

    /// The enemy hero's search from `start` with these asks (`AdventureState::computer_search`),
    /// read in a box around it where nothing it does leaves the box ([`boxed`]).
    pub(in crate::computer) fn search(
        &self,
        state: &GameState,
        rules: &GameRuleset,
        start: &SearchStart,
    ) -> Option<ComputerSearch> {
        let (core, part) = (rules.core(), rules.adventure());
        let adventure = state.adventure();
        let map = adventure.map();
        let search = |start: &SearchStart| {
            self.passed.set(false);
            adventure.computer_search(core, part, state.heroes(), start, self)
        };
        boxed((map.width(), map.height()), start, search, || {
            self.passed.get()
        })
    }
}

impl SearchAsks for Threat<'_> {
    fn fight_answer(&self, _pos: Pos) -> i32 {
        0
    }

    // rule: CPU-PLN-010
    fn castle_gate(&self, town: TownId) -> Option<GateTown> {
        let gate = self.gates.town(town);
        if gate == Some(GateTown::Built) {
            self.passed.set(true);
        }
        gate
    }

    /// None is closed; the ask itself tells that the search goes through one.
    fn teleporter_closed(&self, _pos: Pos) -> bool {
        self.passed.set(true);
        false
    }

    // rule: CPU-WLK-015
    fn lifted(&self) -> Option<HeroId> {
        self.lifted
    }
}
