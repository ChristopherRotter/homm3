//! Visions' reach (ADV-INF-005; E12 T29a, increment 3's design note §43, E12 decisions 20 and
//! 70): which tiles a hero sees by Visions, the one model the town and garrison popups
//! (TWN-VEW-003, ADV-GAR-006, from E12 T29b) and the hero popups (ADV-INF-006, from E12 T31) read
//! through `h3_game`'s `visions` module. Read in the original's `hero_visions_level` 0x4E5DE0 and
//! `hero_visions_reach` 0x4E5E10 (read whole at E09 T8c2); VCMI and the wiki agree (survey
//! `E12-objects.md` §2.4).
//!
//! A module of its own, its functions on [`VisionsReach`] (*agent's call*): a method of
//! `AdventureState` would land in the `state` codegen unit beside the reach loops (the lane's
//! trap, E08 T124b1, E10 T3b2).

use alloc::sync::Arc;

use h3_content::Ruleset;
use h3_heroes::HeroDetails;

use crate::movement::details_of;
use crate::ruleset::{AdventureRuleset, AdventureSpell};
use crate::setup::Pos;
use crate::state::{AdventureState, HeroOnMap};

/// The top mastery, Expert: the level a Visions creature raises a hero's to (`hero_visions_level`
/// 0x4E5DE0; the spell table's effect column's last).
const EXPERT: u8 = 3;

/// The tiles a hero sees by Visions (ADV-INF-005): those on the hero's map level whose squared
/// distance from its tile is **strictly below** the squared radius, the radius Visions' core
/// effect at the hero's level times its Power, at least `[params.spells]`' `visions_min_radius`.
/// The level decides what a popup shows of a held tile (from E12 T29b and T31: the best level
/// among the viewer's heroes that hold it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisionsReach {
    /// The hero's tile, the reach's centre.
    pub pos: Pos,
    /// The hero's Visions level, 0 (None) to 3 (Expert) ([`Self::level_of`]).
    pub level: u8,
    /// The square of the radius.
    pub square: u64,
}

impl VisionsReach {
    /// `hero`'s Visions level (ADV-INF-005; `hero_visions_level` 0x4E5DE0): the level its cast of
    /// the day set ([`crate::DaySpells::visions`], ADV-INF-004), raised to Expert by a stack of one
    /// of the part's Visions creatures in its army ([`AdventureRuleset::visions_creatures`]:
    /// AB's Rogue); none without either.
    // rule: ADV-INF-005
    pub fn level_of(
        state: &AdventureState,
        part: &AdventureRuleset,
        hero: &HeroOnMap,
    ) -> Option<u8> {
        let creatures = part.visions_creatures();
        let raised = hero
            .army
            .iter()
            .any(|stack| creatures.contains(&stack.creature))
            .then_some(EXPERT);
        // `None` orders below every level.
        state.day_spells(hero.id).visions.max(raised)
    }

    /// `hero`'s reach by Visions (ADV-INF-005; `hero_visions_reach` 0x4E5E10), none without a
    /// level ([`Self::level_of`]): the radius the effect of the core spell the part binds to
    /// [`AdventureSpell::Visions`] at the level (the original's 1, 1, 2, 3, read, never copied)
    /// times the hero's Power in `heroes` (`h3_heroes::power`, HER-ADV-001: held to the packs'
    /// bounds, the original's 1 to 99 at 0x4E5E42; 0 for a hero without details), at least
    /// `[params.spells]`' `visions_min_radius` (the original's 3, at 0x4E5E6F). A part that gives a
    /// hero a level binds Visions and gives the parameters (the compile's `VisionsUnbound` and
    /// the cast's binding).
    // rule: ADV-INF-005
    pub fn of(
        (core, part): (&Ruleset, &AdventureRuleset),
        state: &AdventureState,
        heroes: &[Arc<HeroDetails>],
        hero: &HeroOnMap,
    ) -> Option<Self> {
        let level = Self::level_of(state, part, hero)?;
        let least = part.params().spells().map_or(0, |p| p.visions_min_radius);
        part.spells()
            .iter()
            .find(|&&(_, effect)| effect == AdventureSpell::Visions)
            .and_then(|&(spell, _)| core.spell(spell))
            .and_then(|spell| spell.effect.get(usize::from(level)).copied())
            .map(|effect| {
                let power = details_of(heroes, hero.id).map_or(0, |d| h3_heroes::power(d, core));
                let radius = (u64::from(effect) * u64::from(power)).max(u64::from(least));
                Self {
                    pos: hero.pos,
                    level,
                    square: radius * radius,
                }
            })
    }

    /// Whether the reach holds `at` (ADV-INF-005; `hero_visions_reach` 0x4E5E10): on the hero's
    /// map level, its squared distance from the hero's tile strictly below the squared radius.
    // rule: ADV-INF-005
    pub fn holds(self, at: Pos) -> bool {
        let dx = u64::from(self.pos.x.abs_diff(at.x));
        let dy = u64::from(self.pos.y.abs_diff(at.y));
        self.pos.level == at.level && dx * dx + dy * dy < self.square
    }
}

#[cfg(test)]
mod tests;
