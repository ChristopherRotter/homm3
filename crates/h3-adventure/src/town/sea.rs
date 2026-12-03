//! The towns' sea points (TWN-LHT-001; E09 T68c, the town epic's design note §127 and §121 calls
//! 3 and 4; survey `E09-hero-buildings.md` §5, the original's `hero_max_land_movement` 0x4E4A81 to
//! 0x4E4B03): what the towns' Lighthouses add to a player's heroes' sea maximum, after its own map
//! Lighthouses ([`AdventureState::lighthouse_points`]). The game counts the towns that count for
//! each player (by `TWN-QUIRK-24`'s profile) when the count can change (the new game, a build, a
//! capture) and sets them here, in the town lane's block of the state (the merchants'; a field of
//! their own cost every fork); the adventure reads them where it reads the map's, at a turn's
//! start in a boat and at a boarding, so a build changes no hero already at sea.

use alloc::sync::Arc;

use h3_contracts::PlayerId;
use h3_kernel::StateHasher;

use crate::ruleset::{AdventureRuleset, MAX_PLAYERS, ObjectKind};
use crate::state::AdventureState;

/// Each player's entry, by player id; the entries past the players are 0.
pub(crate) type TownSea = [u32; MAX_PLAYERS as usize];

/// The sea points one town's Lighthouse adds (TWN-LHT-001; the town epic's design note §121 call
/// 3: the original reads one global for the map's and the town's, `movement_lighthouse` 0x698B0C,
/// MOVEMENT.TXT's "Lighthouse" row): the first object type of kind [`ObjectKind::Lighthouse`] in
/// the part's order, its sea points; 0 for a part without one, whose towns' Lighthouses add
/// nothing.
pub(crate) fn town_lighthouse(part: &AdventureRuleset) -> u32 {
    part.object_types()
        .iter()
        .find_map(|ty| match ty.kind {
            ObjectKind::Lighthouse { sea_points } => Some(sea_points),
            _ => None,
        })
        .unwrap_or(0)
}

impl AdventureState {
    /// The sea points the towns' Lighthouses add to each of `player`'s heroes' day's sea points
    /// (TWN-LHT-001, E09 T68c; [`Self::set_town_lighthouses`]), as the game last set them; 0 for
    /// a player past the players or before any was set.
    // rule: TWN-LHT-001
    pub fn town_sea_points(&self, player: PlayerId) -> u32 {
        self.merchants()
            .sea
            .get(usize::from(player.raw()))
            .copied()
            .unwrap_or(0)
    }

    /// Sets each player's towns' sea points from `counts`, by player id, the number of towns with
    /// a standing Lighthouse that count for that player's heroes (TWN-LHT-001, E09 T68c; the town
    /// epic's design note §127: `faithful` every such town of the map for every player,
    /// `TWN-QUIRK-24`; `strict-fixed` the player's own; the game counts them): each count times
    /// the part's town Lighthouse's points ([`town_lighthouse`]), saturating, kept in the town
    /// lane's block of the state (the merchants', so that a fork pays nothing more). The entries
    /// past the players are dropped, so a state has one representation (the derived equality
    /// reads it); an unchanged count writes nothing. Nothing is told: the points act at the
    /// next maximum computed, as the map's.
    // rule: TWN-LHT-001
    pub fn set_town_lighthouses(&mut self, part: &AdventureRuleset, counts: TownSea) {
        let each = town_lighthouse(part);
        let players = usize::from(self.players());
        let mut sea: TownSea = [0; MAX_PLAYERS as usize];
        for ((points, count), _) in sea.iter_mut().zip(counts).zip(0..players) {
            *points = count.saturating_mul(each);
        }
        // An unchanged count (most builds and captures) keeps the block the forks share; a change
        // copies a fork's shared block first.
        if self.merchants().sea != sea {
            Arc::make_mut(self.merchants_mut()).sea = sea;
        }
    }

    /// Hashes the towns' sea points (the adventure state hash v32, E09 T68c): each player's as it
    /// stands, in player order.
    pub(crate) fn hash_town_sea(&self, h: &mut StateHasher) {
        for player in 0..self.players() {
            h.write_u32(self.town_sea_points(PlayerId::new(player)));
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec;
    use std::vec::Vec;

    use h3_contracts::HeroId;
    use h3_kernel::hash::hash_of;

    use super::*;
    use crate::ruleset::{AdventurePack, ObjectKindDef, ObjectTypeDef, Visit};
    use crate::setup::Pos;
    use crate::testing::{
        PIKEMAN, draws, hero_at, key, movement_rules, movement_rules_with, world,
    };

    const RED: PlayerId = PlayerId::new(0);
    const BLUE: PlayerId = PlayerId::new(1);
    const SAILOR: HeroId = HeroId::new(1);

    /// [`movement_rules_with`] with two Lighthouse types, `t:lighthouse` (500 sea points) first,
    /// then `t:beacon` (900).
    fn rules() -> (h3_content::Ruleset, AdventureRuleset) {
        movement_rules_with(
            true,
            16,
            |_| {},
            |part: &mut AdventurePack| {
                let ty = |k: &str, sea_points| ObjectTypeDef {
                    key: key(k),
                    name: "Lighthouse".into(),
                    visit: Visit::Enter,
                    from_above: false,
                    kind_mark: false,
                    kind: ObjectKindDef::Lighthouse { sea_points },
                };
                part.object_types
                    .extend([ty("t:lighthouse", 500), ty("t:beacon", 900)]);
            },
        )
    }

    /// A 16 × 8 map: grass but for the sea on columns 4 to 15, an empty boat at (5, 2); red's
    /// hero 1 aboard it, blue's hero 2 on land at (1, 6); started.
    fn at_sea(rules: &(h3_content::Ruleset, AdventureRuleset)) -> AdventureState {
        let mut rows = vec!["gggg~~~~~~~~~~~~"; 8];
        rows[2] = "gggg~b~~~~~~~~~~";
        let heroes = vec![
            hero_at(1, 0, Pos::new(3, 2, 0), &[PIKEMAN]),
            hero_at(2, 1, Pos::new(1, 6, 0), &[PIKEMAN]),
        ];
        let setup = world(&rows, 1, heroes);
        let mut state = AdventureState::new(&rules.0, &rules.1, &setup, &mut draws()).unwrap();
        state.start_game(&rules.0, &rules.1, &[], &[]);
        state.put_aboard(SAILOR, 0);
        state
    }

    fn counts(of: &[(usize, u32)]) -> TownSea {
        let mut counts = [0; MAX_PLAYERS as usize];
        for &(player, count) in of {
            counts[player] = count;
        }
        counts
    }

    // covers: TWN-LHT-001
    #[test]
    fn the_town_s_lighthouse_is_the_part_s_first_and_none_without_one() {
        assert_eq!(town_lighthouse(&rules().1), 500);
        assert_eq!(town_lighthouse(&movement_rules(true).1), 0);
    }

    // covers: TWN-LHT-001, ADV-MOV-002
    #[test]
    fn the_towns_sea_points_join_the_sea_maximum_at_the_next_turn_start() {
        let rules = rules();
        let mut state = at_sea(&rules);
        state.start_turn(&rules.0, &rules.1, &[], RED);
        let base = state.hero(SAILOR).unwrap().max_movement;
        assert_eq!(base, 1500);
        state.start_turn(&rules.0, &rules.1, &[], BLUE);
        let land = state.hero(HeroId::new(2)).unwrap().max_movement;
        assert_eq!(state.town_sea_points(RED), 0);
        // Two towns count for red, one for blue; the entries past the two players are dropped.
        state.set_town_lighthouses(&rules.1, counts(&[(0, 2), (1, 1), (5, 9)]));
        assert_eq!(
            [RED, BLUE, PlayerId::new(5)].map(|p| state.town_sea_points(p)),
            [1000, 500, 0]
        );
        // Nothing changes for a hero already at sea until its next turn start (as the map's).
        assert_eq!(state.hero(SAILOR).unwrap().max_movement, base);
        assert_eq!(state.lighthouse_points(&rules.1, RED), 1000);
        state.start_turn(&rules.0, &rules.1, &[], RED);
        let hero = state.hero(SAILOR).unwrap();
        assert_eq!((hero.movement, hero.max_movement), (2500, 2500));
        assert_eq!(
            state.day_maximum_of(&rules.0, &rules.1, &[], SAILOR),
            Some(2500)
        );
        // A hero on land takes none.
        state.start_turn(&rules.0, &rules.1, &[], BLUE);
        let blue = state.hero(HeroId::new(2)).unwrap();
        assert_eq!((blue.movement, blue.max_movement), (land, land));
        // Saturating.
        state.set_town_lighthouses(&rules.1, counts(&[(0, u32::MAX)]));
        assert_eq!(state.town_sea_points(RED), u32::MAX);
        assert_eq!(state.lighthouse_points(&rules.1, RED), u32::MAX);
    }

    // covers: TWN-LHT-001
    #[test]
    fn the_hash_reads_each_player_s_and_every_0_is_the_state_never_set() {
        let rules = rules();
        let fresh = at_sea(&rules);
        let mut state = fresh.clone();
        state.set_town_lighthouses(&rules.1, counts(&[(1, 1)]));
        assert_ne!(state, fresh);
        let blue = hash_of(&state);
        assert_ne!(blue, hash_of(&fresh));
        // The same points for another player hash apart.
        let mut red = fresh.clone();
        red.set_town_lighthouses(&rules.1, counts(&[(0, 1)]));
        assert_ne!(hash_of(&red), blue);
        // Every player's 0 (an entry past the players dropped): the state as never set.
        state.set_town_lighthouses(&rules.1, counts(&[(7, 4)]));
        assert_eq!(state, fresh);
        assert_eq!(hash_of(&state), hash_of(&fresh));
        let unused: Vec<u32> = (0..MAX_PLAYERS)
            .map(|p| state.town_sea_points(PlayerId::new(p)))
            .collect();
        assert_eq!(unused, [0; MAX_PLAYERS as usize]);
    }
}
