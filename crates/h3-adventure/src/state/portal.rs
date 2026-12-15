//! Town Portal (E09 T78; the town epic's design note §144; TWN-TPT-001 to -003): the adventure's
//! tests and effect of the cast, read in the original's `hero_relocate_spell` 0x41D360 (survey
//! `E09-travel-grail.md` §2, read whole, its second look confirming every claim). The game
//! checks the spell book's points, the ground and an anti-magic garrison first (GAM-SPL-001), and
//! after the arrival makes the garrison hero's learning (the traveller learns at its next visit,
//! MCL-Q219) and goal 10's moment. Nothing is drawn.

use alloc::sync::Arc;

use h3_content::Ruleset;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;

use super::spells::{Cast, CastError};
use super::{AdventureState, HeroOnMap};
use crate::command::Sink;
use crate::ruleset::{AdventureRuleset, AdventureSpell};
use crate::setup::Pos;

/// The movement points Town Portal requires and spends at `cast`'s mastery (TWN-TPT-001,
/// TWN-TPT-003): `[params.spells]`' `portal_points`, the original's 300, 300, 300 and 200
/// (`town_portal_points_test` 0x41D3CF, 0x41D86C).
fn portal_points(part: &AdventureRuleset, cast: Cast) -> u32 {
    part.params().spells().map_or(0, |params| {
        params.portal_points[usize::from(cast.mastery.min(3))]
    })
}

impl AdventureState {
    /// The towns of `player`'s team with their entrances, in town order (TWN-TPT-001; the
    /// original's game town list, `town_gate_dialog_add` 0x5C2400 without a sort): each town a
    /// player of its team owns (its own and its allies', never a neutral one) that is visited from
    /// a tile ([`crate::StaticMap::town_entrance`]; every town of a map is).
    fn team_towns(&self, player: PlayerId) -> impl Iterator<Item = (TownId, Pos)> + '_ {
        let map = &self.map;
        (0..=u16::MAX)
            .map(TownId::new)
            .zip(map.towns())
            .filter(move |&(_, &index)| {
                self.owner(index)
                    .is_some_and(|owner| self.allied(owner, player))
            })
            .filter_map(|(town, _)| map.town_entrance(town).map(|entrance| (town, entrance)))
    }

    /// Whether a hero other than `caster`, in a boat or not, stands on `pos` (a town's garrison
    /// hero stands on none). The caster is no obstacle to its own town (MCL-Q218, the user's
    /// (a)): opening the spell book lifts it off the map (`adventure_cast_open` 0x41C2F0), and
    /// hiding a hero clears its town's visitor (`hero_hide` 0x4D76E0 at 0x4D77A5) before the
    /// cast's visitor test (`hero_relocate_spell` 0x41D7A1).
    fn heroed(&self, pos: Pos, caster: HeroId) -> bool {
        self.heroes
            .iter()
            .any(|hero| hero.pos == pos && hero.id != caster)
    }

    /// Town Portal's tests for `player`'s hero `on` (TWN-TPT-001, TWN-TPT-002; the town epic's
    /// design note §144), in the original's order (survey §2.1; each refusal free): the hero's
    /// ([`Self::portal_ready`]), then the destination ([`Self::portal_destination`]). Its
    /// destination when it passes.
    ///
    /// # Errors
    ///
    /// The [`CastError`] of the first test the cast fails.
    pub(super) fn check_portal(
        &self,
        part: &AdventureRuleset,
        (player, on): (PlayerId, &HeroOnMap),
        cast: Cast,
    ) -> Result<(TownId, Pos), CastError> {
        self.portal_ready(part, (player, on), cast)?;
        self.portal_destination((player, on), cast)
    }

    /// [`Self::check_portal`]'s tests of the hero (shared with [`Self::portal_targets`]): refused
    /// with fewer movement points than `[params.spells]`' `portal_points` at the mastery
    /// ([`CastError::NoPoints`], GENRLTXT 126), then without a town of its owner's team
    /// ([`CastError::NoTown`], 125), then in a boat ([`CastError::InBoat`], 136).
    // rule: TWN-TPT-001
    pub(super) fn portal_ready(
        &self,
        part: &AdventureRuleset,
        (player, on): (PlayerId, &HeroOnMap),
        cast: Cast,
    ) -> Result<(), CastError> {
        if on.movement < portal_points(part, cast) {
            return Err(CastError::NoPoints);
        }
        if self.team_towns(player).next().is_none() {
            return Err(CastError::NoTown);
        }
        if on.boat.is_some() {
            return Err(CastError::InBoat);
        }
        Ok(())
    }

    /// Town Portal's destination for `player`'s hero `on` (TWN-TPT-002; survey §2.2; TD-40), by
    /// the cast's mastery ([`AdventureSpell::targets_at`]):
    ///
    /// - **from Advanced** the town of the team whose entrance is the cast's target
    ///   ([`CastError::NotDestination`] for a target that is none), refused when a hero other than
    ///   the caster stands on that entrance ([`CastError::Occupied`]: the original's dialog does
    ///   not list it; a garrison hero is no obstacle);
    /// - **below Advanced** the town of the team whose entrance is nearest the hero's tile by
    ///   dx² + dy², **the level ignored** (towns on both levels compete), the first in town order
    ///   on a tie (the original's strict `<`, `town_portal_nearest_town` 0x41D626), refused when a
    ///   hero other than the caster stands on its entrance ([`CastError::Occupied`], GENRLTXT 124;
    ///   no fallback to the next town).
    ///
    /// The caster is no obstacle ([`Self::heroed`], MCL-Q218): a hero in a town of its team is its
    /// own nearest town's visitor (distance 0), so below Advanced its cast lands on that same
    /// entrance, and from Advanced that town is a destination as any other.
    // rule: TWN-TPT-002
    fn portal_destination(
        &self,
        (player, on): (PlayerId, &HeroOnMap),
        cast: Cast,
    ) -> Result<(TownId, Pos), CastError> {
        let mut towns = self.team_towns(player);
        let found = if AdventureSpell::TownPortal.targets_at(cast.mastery) {
            towns
                .find(|&(_, entrance)| Some(entrance) == cast.target)
                .ok_or(CastError::NotDestination)
        } else {
            let distance = |entrance: Pos| {
                let (dx, dy) = (entrance.x.abs_diff(on.pos.x), entrance.y.abs_diff(on.pos.y));
                u64::from(dx) * u64::from(dx) + u64::from(dy) * u64::from(dy)
            };
            // The key ends in the unique `TownId`. The team has a town (`portal_ready`).
            towns
                .min_by_key(|&(town, entrance)| (distance(entrance), town))
                .ok_or(CastError::NoTown)
        };
        let destination = found?;
        if self.heroed(destination.1, on.id) {
            return Err(CastError::Occupied);
        }
        Ok(destination)
    }

    /// The destinations of Town Portal's `cast` from Advanced for `player`'s hero `on`
    /// (TWN-TPT-002; the game's listing, `legal_cast_targets`): when the hero's tests pass
    /// ([`Self::portal_ready`]), the entrance of each town of the team on which no hero but the
    /// caster stands (MCL-Q218: the caster's own town listed), in town order (the original's
    /// dialog's rows), each given to `found`; exactly the targets [`Self::check_cast`] accepts at
    /// that mastery.
    pub(super) fn portal_targets(
        &self,
        part: &AdventureRuleset,
        (player, on): (PlayerId, &HeroOnMap),
        cast: Cast,
        found: impl FnMut(Pos),
    ) {
        if self.portal_ready(part, (player, on), cast).is_ok() {
            self.team_towns(player)
                .map(|(_, entrance)| entrance)
                .filter(|&entrance| !self.heroed(entrance, on.id))
                .for_each(found);
        }
    }

    /// Town Portal's effect for `player`'s hero `hero`, its cast accepted by
    /// [`Self::check_cast`] (TWN-TPT-003; survey §2.3, §2.4; TD-37): **the arrival** of a
    /// teleporter on the destination's entrance ([`Self::arrival`]: no guard, no visit, the reveal
    /// by its scouting radius for its owner, told as
    /// [`crate::AdventureEventKind::HeroTeleported`]; from its own tile when the caster stood on
    /// that entrance, MCL-Q218, a `HeroTeleported` with from = to), so that the hero is the
    /// town's visitor (ADR-0016 point 3: the hero on its entrance); then its movement points less
    /// `[params.spells]`' `portal_points` at the mastery, at least 0, the day's maximum untouched.
    /// No town visit (no building visited, no learning here: the game's, after the cast).
    // rule: TWN-TPT-003
    pub(super) fn town_portal<S: Sink>(
        &mut self,
        (core, part, heroes): (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (player, hero): (PlayerId, HeroId),
        cast: Cast,
        sink: &mut S,
    ) {
        // `check_cast` found the hero on the map and its destination.
        let index = self.heroes.partition_point(|h| h.id < hero);
        let from = self.heroes[index].pos;
        let to = self
            .portal_destination((player, &self.heroes[index]), cast)
            .map_or(from, |(_, entrance)| entrance);
        self.arrival((core, part, heroes), (player, hero), (from, to), sink);
        let on = &mut self.heroes[index];
        on.movement = on.movement.saturating_sub(portal_points(part, cast));
    }
}
