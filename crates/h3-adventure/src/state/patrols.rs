//! The placed heroes' and the prisoners' patrols (GAM-HER-007; E12 T40, E12's increment 4 design
//! note §61): the map's data, which the static map keeps by hero beside the seats' kinds. A patrol
//! never changes: the original writes it as a scenario starts (`hero_reset` 0x4D8720,
//! `placed_hero_setup` 0x4D8B30, a campaign's `carried_hero_setup` 0x486590), at a load and with a
//! record's copy, never in play, so a hero beaten and hired again, by whoever hires it, still has
//! its old one (A-78, `ADV-QUIRK-93`). Its `HeroId` stays its own through both, so the state holds
//! nothing more. No rule reads it ([`Patrol`]).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_contracts::HeroId;
use h3_kernel::{CanonicalHash, StateHasher};

use super::AdventureState;
use crate::setup::{HeroSetup, Patrol, PrisonerSetup};

/// The patrols of a static map by hero id, sorted; empty for most maps.
pub(super) type Patrols = Vec<(HeroId, Patrol)>;

impl AdventureState {
    /// `hero`'s patrol (GAM-HER-007), wherever the hero is: on the map, in a town's garrison, in a
    /// Prison or off the map in the game's pool; none for a hero without one, and in a player's
    /// world for every hero but its own (`world.rs`). Trusted: a viewer is told its own heroes'
    /// alone ([`crate::OwnHeroView::patrol`]).
    pub fn patrol(&self, hero: HeroId) -> Option<Patrol> {
        let patrols = &self.map.patrols;
        patrols
            .binary_search_by_key(&hero, |&(id, _)| id)
            .ok()
            .map(|at| patrols[at].1)
    }
}

/// The setup's patrols, by hero id: the placed heroes' and the prisoners' (whose ids the state's
/// build then checks distinct).
// rule: GAM-HER-007
pub(super) fn of_setup(heroes: &[HeroSetup], prisoners: &[PrisonerSetup]) -> Patrols {
    let placed = heroes.iter().map(|hero| (hero.id, hero.patrol));
    let held = prisoners.iter().map(|hero| (hero.id, hero.patrol));
    let patrols: BTreeMap<HeroId, Patrol> = placed
        .chain(held)
        .filter_map(|(hero, patrol)| patrol.map(|patrol| (hero, patrol)))
        .collect();
    patrols.into_iter().collect()
}

/// Writes the patrols last into the static map's content hash, nothing at all for a map without
/// one: their number, then each hero, its centre and its radius.
pub(super) fn hash_into(patrols: &[(HeroId, Patrol)], h: &mut StateHasher) {
    if patrols.is_empty() {
        return;
    }
    h.write_len(patrols.len());
    for (hero, patrol) in patrols {
        h.write_u16(hero.raw());
        patrol.centre.hash_into(h);
        h.write_u8(patrol.radius);
    }
}
