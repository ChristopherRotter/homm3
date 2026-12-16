//! Town Portal (E09 T78; the town epic's design note §144; TWN-TPT-001 to -003): the adventure's
//! tests and effect of the cast, read in the original's `hero_relocate_spell` 0x41D360 (survey
//! `E09-travel-grail.md` §2, read whole, its second look confirming every claim). The game
//! checks the spell book's points, the ground and an anti-magic garrison first (GAM-SPL-001), and
//! after the arrival makes the garrison hero's learning (the traveller learns at its next visit,
//! MCL-Q219) and goal 10's moment. Nothing is drawn. Since E09 T92c the original computer's jump
//! in its own form (TWN-TPT-004, `TWN-QUIRK-38`, under AI-QUIRK-1's flag; the game chooses the
//! form): [`AdventureState::check_computer_portal`], [`AdventureState::computer_portal_targets`],
//! [`AdventureState::computer_portal`].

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
        self.towns_where(move |owner| self.allied(owner, player))
    }

    /// The towns `player` owns with their entrances, in town order (TWN-TPT-004: the original
    /// computer's jump goes to its owner's own towns alone, `pathfinder_town_portal` 0x56B0EA's
    /// player's town list, `TownId` order as the search's).
    fn own_towns(&self, player: PlayerId) -> impl Iterator<Item = (TownId, Pos)> + '_ {
        self.towns_where(move |owner| owner == player)
    }

    /// The towns whose owner `owns` accepts (never a neutral one), with their entrances, in town
    /// order.
    fn towns_where<'s>(
        &'s self,
        owns: impl Fn(PlayerId) -> bool + 's,
    ) -> impl Iterator<Item = (TownId, Pos)> + 's {
        let map = &self.map;
        (0..=u16::MAX)
            .map(TownId::new)
            .zip(map.towns())
            .filter(move |&(_, &index)| self.owner(index).is_some_and(&owns))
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

    /// The original computer's Town Portal's tests for `player`'s hero `hero` (TWN-TPT-004,
    /// `TWN-QUIRK-38`; the walk's `hero_relocate` 0x41D930 at 0x4304EF, its plan's
    /// `pathfinder_town_portal` 0x56B050), the cast's mastery `mastery` on the hero's tile and its
    /// target `target` as the game checked their shape (TWN-TPT-002: a target from Advanced). Its
    /// destination, the town and its entrance, when they pass; in order, each refusal free:
    ///
    /// 1. the hero one of `player`'s on the map ([`CastError::NotYourHero`]);
    /// 2. a town `player` owns ([`CastError::NoTown`]; an ally's town is none, 0x56B0EA);
    /// 3. the hero in no boat ([`CastError::InBoat`]: the plan jumps from no boat node, 0x56B0A8,
    ///    and a relocation would leave the boat; the human's test kept);
    /// 4. from Advanced the target the entrance of a town `player` owns, on either level
    ///    ([`CastError::NotDestination`]); below Advanced the town `player` owns whose entrance is
    ///    on the hero's level and nearest its tile by dx² + dy², the first in town order on a tie
    ///    (0x56B18F..0x56B23E; [`CastError::NoTown`] for none on the level);
    /// 5. no hero on that entrance, **the caster included** ([`CastError::Occupied`]: the plan's
    ///    town without a visitor, 0x56B0EA and 0x56B251; below Advanced no other town tried).
    ///
    /// **No points minimum** (the walk takes the points at least 0, 0x430520..0x430539) and no
    /// ground test (the game's: Cursed Ground and an anti-magic garrison refuse no such jump).
    ///
    /// # Errors
    ///
    /// The [`CastError`] of the first test the jump fails.
    // rule: TWN-TPT-004
    pub fn check_computer_portal(
        &self,
        (player, hero): (PlayerId, HeroId),
        (mastery, target): (u8, Option<Pos>),
    ) -> Result<(TownId, Pos), CastError> {
        let on = self.computer_ready((player, hero))?;
        let mut towns = self.own_towns(player);
        let found = if AdventureSpell::TownPortal.targets_at(mastery) {
            towns
                .find(|&(_, entrance)| Some(entrance) == target)
                .ok_or(CastError::NotDestination)
        } else {
            let from = on.pos;
            let distance = |entrance: Pos| {
                let (dx, dy) = (entrance.x.abs_diff(from.x), entrance.y.abs_diff(from.y));
                u64::from(dx) * u64::from(dx) + u64::from(dy) * u64::from(dy)
            };
            // The key ends in the unique `TownId`.
            towns
                .filter(|&(_, entrance)| entrance.level == from.level)
                .min_by_key(|&(town, entrance)| (distance(entrance), town))
                .ok_or(CastError::NoTown)
        };
        let destination = found?;
        if self.heroes.iter().any(|other| other.pos == destination.1) {
            return Err(CastError::Occupied);
        }
        Ok(destination)
    }

    /// [`Self::check_computer_portal`]'s tests of the hero (shared with
    /// [`Self::computer_portal_targets`]): the hero `player`'s on the map, a town `player` owns,
    /// the hero in no boat; the hero when they pass.
    fn computer_ready(&self, (player, hero): (PlayerId, HeroId)) -> Result<&HeroOnMap, CastError> {
        let on = self
            .hero(hero)
            .filter(|on| on.owner == player)
            .ok_or(CastError::NotYourHero(hero))?;
        if self.own_towns(player).next().is_none() {
            return Err(CastError::NoTown);
        }
        if on.boat.is_some() {
            return Err(CastError::InBoat);
        }
        Ok(on)
    }

    /// The destinations of the original computer's Town Portal from Advanced for `player`'s hero
    /// `hero` (TWN-TPT-004; the game's listing in that form): when [`Self::check_computer_portal`]'s
    /// tests of the hero pass, the entrance of each town `player` owns on which no hero stands (the
    /// caster included), in town order (the plan's, 0x56B0EA..0x56B184), each given to `found`;
    /// exactly the targets that check accepts from Advanced.
    // rule: TWN-TPT-004
    pub fn computer_portal_targets(
        &self,
        (player, hero): (PlayerId, HeroId),
        found: impl FnMut(Pos),
    ) {
        if self.computer_ready((player, hero)).is_ok() {
            self.own_towns(player)
                .map(|(_, entrance)| entrance)
                .filter(|&entrance| self.heroes.iter().all(|other| other.pos != entrance))
                .for_each(found);
        }
    }

    /// The original computer's Town Portal jump of `hero` onto the entrance `to` that
    /// [`Self::check_computer_portal`] found (TWN-TPT-004; `ai_hero_walk` 0x4304DD..0x430539):
    /// a teleporter's **arrival** ([`Self::arrival`]: no guard, no visit, the reveal by its
    /// scouting radius for its owner's team, told as [`crate::AdventureEventKind::HeroTeleported`])
    /// with `hero_relocate` 0x41D930's, so that the hero is the town's visitor; then its movement
    /// points less `points` (the game's: `[params.spells]`' `portal_points` at the mastery on the
    /// **destination's** tile, 0x43051B), at least 0 (no minimum), the day's maximum untouched.
    /// Nothing is told of the points here (the command's `MovementChanged`); no learning, no visit
    /// and no goal test anywhere (those are the human's cast's, TWN-TPT-003). A hero the map lacks
    /// changes nothing.
    // rule: TWN-TPT-004
    pub fn computer_portal<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (hero, to, points): (HeroId, Pos, u32),
        sink: &mut S,
    ) {
        if let Some((owner, from)) = self.hero(hero).map(|on| (on.owner, on.pos)) {
            self.arrival(rules, (owner, hero), (from, to), sink);
            (self.hero_mut(hero).into_iter())
                .for_each(|on| on.movement = on.movement.saturating_sub(points));
        }
    }
}
