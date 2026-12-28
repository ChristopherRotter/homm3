//! The places a hero can choose for its goal (E13 T2; ADR-0034 point 2): every place its search
//! reaches that the port's candidates could be (CPU-PLN-003), whatever the port thinks it worth and
//! whoever claims it, with the port's own numbers. Nothing here changes a choice of the port.

use alloc::vec::Vec;

use h3_adventure::{ComputerSearch, Pos};

use super::super::objects::{self, Asking};
use super::{CAP, Candidate, Planner, entrance, from_neighbour, place};

/// The most places a question lists: with the port's own choice and the stay 128 rows.
pub(in crate::computer) const MOST_PLACES: usize = 126;

/// A place a hero can choose for its goal, with the numbers the fair computer player reads of it on
/// its player's world ([`crate::GameState::world`]): nothing its player may not know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Goal {
    /// Its tile: an object's, a town's or a hero's entrance, a tile that uncovers fog, or the
    /// player's Grail target.
    pub pos: Pos,
    /// What it is worth to the hero (`ai_object_value` 0x528040, CPU-OBJ-001; a tile that uncovers
    /// fog and the Grail target as CPU-PLN-003 and -009 value them): 0 or below when it is worth
    /// nothing.
    pub value: i32,
    /// The movement points to it. A dig on the Grail target counts the day it takes.
    pub cost: u32,
    /// The days until the hero is there: 0 today, else the turns' ends before it.
    pub days: u32,
    /// The danger there from the other players' heroes (the turn's danger map, CPU-PLN-001): 0
    /// none, below 0 some.
    pub danger: i32,
    /// What the monsters on the way and at the place are worth to the hero as it answers their
    /// fights (`ai_fight_answer` 0x52BD10): 0 none.
    pub fight: i32,
}

impl Planner<'_> {
    /// The hero's search for its goals: the planning's own ([`Self::search`]) at the budget its
    /// doubling ends at (32 000, or the patrol's bound), with the fight answers of `asking`.
    pub(in crate::computer) fn goal_search(
        &self,
        asking: Asking<'_, '_>,
    ) -> Option<ComputerSearch> {
        self.search(self.bound().unwrap_or(CAP), asking)
    }

    /// The places of `search` the hero can choose, by cost, then tile, the first
    /// [`MOST_PLACES`], and how many more there were: each entrance and each tile that uncovers
    /// fog ([`Self::frontier`]) but the hero's own, inside its patrol if it has one, and the
    /// player's Grail target ([`Self::grail`]), on the hero's own tile too, where it digs. Before
    /// them the numbers of `own`, the port's choice.
    pub(in crate::computer) fn goals(
        &self,
        (search, asking): (&ComputerSearch, Asking<'_, '_>),
        own: Option<Pos>,
    ) -> (Option<Goal>, Vec<Goal>, u32) {
        let (state, rules) = (self.state, self.rules);
        let hero = self.on_map();
        let patrol = self.patrol();
        let grail = self.grail(search, |_, _| false);
        let target = grail.and_then(|grail| grail.pos);
        let mut places: Vec<(u32, Pos)> = search
            .reached()
            .filter(|node| node.pos != hero.pos && Some(node.pos) != target)
            .filter(|node| {
                entrance(objects::at(state, rules, node.pos).as_ref()) || self.frontier(node.pos)
            })
            .filter(|node| patrol.is_none_or(|patrol| patrol.allows(hero.pos.level, node.pos)))
            .map(|node| (u32::from(node.cost), node.pos))
            .collect();
        places.extend(grail.zip(target).map(|(grail, pos)| (cost_of(&grail), pos)));
        // Each tile is reached once, so no two are alike.
        let _ = h3_kernel::order::sort_by_unique_key(&mut places, |&place| place);
        let more = places.len().saturating_sub(MOST_PLACES);
        places.truncate(MOST_PLACES);
        let owns_town = self.owns_town();
        let goal = |pos| self.goal((search, asking), (grail, owns_town), pos);
        let places = places.into_iter().map(|(_, pos)| goal(pos)).collect();
        (
            own.map(goal),
            places,
            u32::try_from(more).unwrap_or(u32::MAX),
        )
    }

    /// The numbers of the place `pos` of `search`: the Grail target's of `grail`. The danger and
    /// the fights read where the port's score reads them (CPU-PLN-005): for what is visited from
    /// beside it, at the place it is visited from.
    fn goal(
        &self,
        (search, asking): (&ComputerSearch, Asking<'_, '_>),
        (grail, owns_town): (Option<Candidate>, bool),
        pos: Pos,
    ) -> Goal {
        let node = place(search, pos);
        let beside = from_neighbour(self.rules, self.at(pos).as_ref());
        let read = if beside {
            place(search, node.from)
        } else {
            node
        };
        // The movement objects lower the candidate's cost for the port's rate; the goal's stays the
        // walk's.
        let mut rated = i32::from(node.cost2);
        let grail = grail.filter(|grail| grail.pos == Some(pos));
        let value = match grail {
            Some(grail) => grail.value,
            None if self.frontier(pos) => self.fog_value(owns_town),
            None => objects::value(asking, pos, &mut rated),
        };
        let guard = self.unmet(pos, &node).filter(|_| !beside);
        let fight = guard.map_or(0, |guard| objects::value(asking, guard, &mut rated));
        let cost = grail.map_or(u32::from(node.cost), |grail| cost_of(&grail));
        let hero = self.on_map();
        Goal {
            pos,
            value,
            cost,
            days: (cost.saturating_sub(hero.movement)).div_ceil(hero.max_movement.max(1)),
            danger: read.danger,
            fight: read.key.wrapping_add(fight),
        }
    }
}

/// The Grail step's cost (CPU-PLN-009), never below 0.
fn cost_of(grail: &Candidate) -> u32 {
    u32::try_from(grail.cost).unwrap_or(0)
}
