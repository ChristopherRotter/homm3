//! The Castle Gate's move (TWN-CGT-001; E09 T79a, the town epic's design note §145; survey
//! `E09-travel-grail.md` §3, the original's `town_castle_gate` 0x5D8480 with `hero_relocate`
//! 0x41D930): the source town's visitor onto the destination's entrance. The town part checks the
//! gates (`h3_towns::check_castle_gate`, `h3_towns::castle_gate_built`); the game checks the owners,
//! the visitor and the destination's entrance, then makes the learning and the visit
//! (`h3_game`'s `town/gate.rs`).

use alloc::sync::Arc;

use h3_content::Ruleset;
use h3_contracts::{HeroId, TownId};
use h3_heroes::HeroDetails;

use crate::command::Sink;
use crate::ruleset::AdventureRuleset;
use crate::state::AdventureState;

impl AdventureState {
    /// The Castle Gate's move of `hero` to `target`'s entrance (TWN-CGT-001; design §145): a
    /// teleporter's **arrival** (`Self::arrival`: no guard test, no visit at the exit, the tiles
    /// within the hero's scouting radius of the entrance explored by its owner's team, told as
    /// [`crate::AdventureEventKind::HeroTeleported`]), so that the hero is the target's visitor
    /// (ADR-0016 point 3: the hero on its entrance); **free**: its movement points and the day's
    /// maximum kept, as Town Portal's arrival without its points (TWN-TPT-003). The game checked
    /// the move for this state (the hero the source's visitor, the target's entrance free); a
    /// hero the map lacks or a town without an entrance changes nothing.
    // rule: TWN-CGT-001
    pub fn castle_gate<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (hero, target): (HeroId, TownId),
        sink: &mut S,
    ) {
        let from = self.hero(hero).map(|on| (on.owner, on.pos));
        let to = self.map().town_entrance(target);
        if let Some(((owner, from), to)) = from.zip(to) {
            self.arrival(rules, (owner, hero), (from, to), sink);
        }
    }
}

#[cfg(test)]
mod tests;
