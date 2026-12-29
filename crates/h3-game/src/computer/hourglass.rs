//! A computer player's turn as its hourglass shows it to the others (CPU-TRN-008; E24 L6, MCL-Q43
//! (a)): how much of its heroes' movement is used up, by the level of the glass alone. Who drives
//! the computer reads it ([`Hourglass`]) and tells the level; the points stay hidden (ADR-0016
//! point 6). No part of the state, of the memory or of a choice.

use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId};

use super::Memory;
use crate::{GameRuleset, GameState};

/// The glass's highest level: its picture's frames less one (`HourGlas.def`'s 10).
pub const HOURGLASS_LEVELS: u8 = 9;

/// What the glass counts beside the heroes' movement (0x4537BE).
const BASE: u32 = 1000;

/// One hero's points as the glass counts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Left {
    hero: HeroId,
    /// As the policy reads them (CPU-WLK-011).
    points: u32,
    /// As the state holds them.
    held: u32,
}

/// The hourglass of one turn of a computer player (`status_other_turn_step` 0x4536F0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hourglass {
    value: u32,
    left: Vec<Left>,
}

impl Hourglass {
    /// `player`'s as its turn starts in `state`: its value 1 000 and the day's maximum of each of
    /// its heroes on the map as it stands now (`hero_max_movement` 0x4E4D90 of the player's list,
    /// which holds no garrison's hero), all of their points left.
    // rule: CPU-TRN-008
    pub fn new(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Self {
        let adventure = state.adventure();
        let maximum = |hero| {
            adventure
                .day_maximum_of(rules.core(), rules.adventure(), state.heroes(), hero)
                .unwrap_or(0)
        };
        let owned = (adventure.heroes().iter()).filter(|hero| hero.owner == player);
        let value = owned.fold(BASE, |sum, hero| sum.saturating_add(maximum(hero.id)));
        let mut glass = Self {
            value,
            left: Vec::new(),
        };
        glass.read(state, player, None);
        glass
    }

    /// `player`'s heroes' points as they stand in `state`, less what its `memory` set aside (a
    /// hero the turn is done with has none: CPU-WLK-011).
    // rule: CPU-TRN-008
    pub fn read(&mut self, state: &GameState, player: PlayerId, memory: Option<&Memory>) {
        let day = state.day();
        let heroes = state.adventure().heroes().iter();
        self.left = heroes
            .filter(|hero| hero.owner == player)
            .map(|hero| Left {
                hero: hero.id,
                points: memory.map_or(hero.movement, |memory| memory.points_on(day, hero)),
                held: hero.movement,
            })
            .collect();
    }

    /// `hero` made a step that left it `held` points (`HeroStepped`'s, before the command's end
    /// changes the state).
    pub fn stepped(&mut self, hero: HeroId, held: u32) {
        if let Some(left) = self.left.iter_mut().find(|left| left.hero == hero) {
            left.points = left.points.saturating_sub(left.held.saturating_sub(held));
            left.held = held;
        }
    }

    /// The level the glass rises to, 0 to [`HOURGLASS_LEVELS`]: the share of the value used up, the
    /// points left at most the value (0x45389E, 0x4538B0).
    // rule: CPU-TRN-008
    pub fn level(&self) -> u8 {
        let left = (self.left.iter()).fold(0_u32, |sum, left| sum.saturating_add(left.points));
        let used = u64::from(self.value.saturating_sub(left));
        let level = used * u64::from(HOURGLASS_LEVELS) / u64::from(self.value.max(1));
        u8::try_from(level).unwrap_or(HOURGLASS_LEVELS)
    }
}
