//! The dig (TWN-DIG-001; E09 T82, the town epic's design note §149, decisions 283 to 285; survey
//! `E09-travel-grail.md` §7, the original's `adventure_dig` 0x40EE90): a hero with all its day's
//! points, room in its backpack, on land and on a diggable tile digs there; a Hole lies on the
//! tile from then on (an object added in play, as a creature month's monster), the Grail goes to
//! the hero if it lies buried there, and the hero's points are 0 (the day's maximum kept, so one
//! dig a hero a day). Each refusal is free and changes nothing, in the original's order (the
//! points, the backpack, the boat, the tile).
//!
//! `TWN-QUIRK-33` (fixed by construction, decision 285): the engine has no hero screen, so no
//! artifact moved there changes the points or the day's maximum; a hero that has not moved digs
//! after any artifact moves (row TWN-8-5 recorded, not followed).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{ArtifactInstance, HeroChange, HeroDetails};

use crate::command::{
    AdventureCommandError, AdventureEvent, AdventureEventKind, AdventureOutcome, HeroGains, Sink,
    Viewers,
};
use crate::movement::details_of;
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};
use crate::setup::{Holds, Pos, Scenery, TileMask};
use crate::state::{AdventureState, MapObject, Resolved, enterable_terrain};

type Rules<'a> = (&'a Ruleset, &'a AdventureRuleset, &'a [Arc<HeroDetails>]);

impl AdventureState {
    /// `Dig` (TWN-DIG-001): `player`'s hero `id` digs on its tile ([`Self::check_dig`]); a Hole of
    /// the part's first Hole type lies on it from now on (an object added in play; none for a part
    /// without one), the Grail lies there no more if it did (the outcome gives the core's Grail
    /// artifact to the hero, [`HeroChange::AddArtifact`]: the backpack, HER-CHG-002), and the
    /// hero's points are 0, its day's maximum kept. Tells [`AdventureEventKind::Dug`]. The game
    /// sets the Grail's finder (GAM-SCO-001) and tests the artifact moment as it gives the
    /// artifact.
    ///
    /// # Errors
    ///
    /// [`Self::check_dig`]'s; the state is unchanged.
    // rule: TWN-DIG-001
    pub(crate) fn dig<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        (player, id): (PlayerId, HeroId),
        sink: &mut S,
    ) -> Result<AdventureOutcome, AdventureCommandError> {
        let at = self.check_dig((core, part, heroes), (player, id))?;
        let hole_type = hole_type(part);
        let hole = hole(hole_type, at);
        let seen_by = self.object_viewers(core, &hole);
        if hole_type.is_some() {
            self.add_object(hole);
        }
        let grail = core
            .grail_artifact()
            .filter(|_| self.grail_buried() && self.map().grail() == Some(at));
        if grail.is_some() {
            Arc::make_mut(self.merchants_mut()).grail = false;
        }
        // The hero `check_dig` found.
        self.hero_mut(id)
            .into_iter()
            .for_each(|hero| hero.movement = 0);
        let team = (0..self.players())
            .map(PlayerId::new)
            .filter(|&other| self.allied(other, player))
            .fold(Viewers::NONE, Viewers::with);
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::Dug {
                hero: id,
                hole: hole_type,
                at,
                found: Some(grail.is_some()),
                team,
            },
            seen_by,
        });
        Ok(AdventureOutcome {
            hero: grail.map(|artifact| {
                HeroGains::changes(
                    id,
                    Vec::from([HeroChange::AddArtifact(ArtifactInstance::from(artifact))]),
                )
            }),
            ..AdventureOutcome::default()
        })
    }

    /// The tile `player`'s hero `id` digs on if it may dig now (TWN-DIG-001), in the original's
    /// order: the hero is the player's and on the map; it has all its day's points (its points
    /// left equal its day's maximum); its backpack holds fewer artifacts than the core's
    /// [`h3_content::HeroParams::backpack`] (whether or not the Grail lies there); it is not in a
    /// boat; its tile is [`Self::diggable`].
    ///
    /// # Errors
    ///
    /// [`AdventureCommandError::NotYourHero`], [`AdventureCommandError::NotFullDay`],
    /// [`AdventureCommandError::BackpackFull`] (also for a hero without details or a core without
    /// hero parameters), [`AdventureCommandError::Water`], [`AdventureCommandError::NotDiggable`].
    // rule: TWN-DIG-001
    pub fn check_dig(
        &self,
        (core, part, heroes): Rules<'_>,
        (player, id): (PlayerId, HeroId),
    ) -> Result<Pos, AdventureCommandError> {
        let hero = self
            .hero(id)
            .filter(|hero| hero.owner == player)
            .ok_or(AdventureCommandError::NotYourHero(id))?;
        if hero.movement != hero.max_movement {
            return Err(AdventureCommandError::NotFullDay);
        }
        let room = details_of(heroes, id)
            .zip(core.hero_params())
            .is_some_and(|(details, params)| details.backpack.len() < usize::from(params.backpack));
        if !room {
            return Err(AdventureCommandError::BackpackFull);
        }
        if hero.boat.is_some() {
            return Err(AdventureCommandError::Water);
        }
        if !self.diggable(part, hero.pos) {
            return Err(AdventureCommandError::NotDiggable);
        }
        Ok(hero.pos)
    }

    /// `player`'s heroes whose `Dig` [`Self::apply`] accepts now ([`Self::check_dig`]'s tests on
    /// each hero record, the cheap ones first and the core's room read once), in the order of
    /// their ids (TWN-DIG-001; `h3_game::legal_commands`' `Dig`s, a listing's: `bench-check`).
    pub fn diggers<'a>(
        &'a self,
        (core, part, heroes): Rules<'a>,
        player: PlayerId,
    ) -> impl Iterator<Item = HeroId> + 'a {
        let room = core
            .hero_params()
            .map_or(0, |params| usize::from(params.backpack));
        self.heroes()
            .iter()
            .filter(move |hero| {
                hero.owner == player
                    && hero.movement == hero.max_movement
                    && hero.boat.is_none()
                    && details_of(heroes, hero.id).is_some_and(|d| d.backpack.len() < room)
                    && self.diggable(part, hero.pos)
            })
            .map(|hero| hero.id)
    }

    /// Whether the tile at `pos` can be dug as it stands now (TWN-DIG-001; the original's
    /// `tile_diggable` 0x4FCCF0, the Grail's place's test at the new game, TWN-GRL-001, with what
    /// play changed): land, so neither water nor rock; no object still on the map blocks it or is
    /// visited from it; no event still on the map lies on it; no Hole lies on it, the map's or one
    /// dug since ([`crate::StaticTile::hole`] of the tile as it stands now). A hero or a boat
    /// leaves the tile as what lies under it. No road or river test. A tile off the map is not.
    /// A tile no object covered at the build and none added in play covers is the static map's
    /// (no live tile computed), and one without an event's mark has no event (a listing's test,
    /// `bench-check`).
    // rule: TWN-DIG-001
    #[inline]
    pub fn diggable(&self, part: &AdventureRuleset, pos: Pos) -> bool {
        let Some(&tile) = self.map().tile(pos) else {
            return false;
        };
        let covered = tile.blocked
            || tile.visitable
            || self.added_tiles().is_some_and(|added| added.get(pos));
        let tile = if covered { self.live(pos, tile) } else { tile };
        enterable_terrain(part, &tile)
            && !tile.blocked
            && !tile.visitable
            && !tile.hole
            && (self.map().events_at(pos).is_empty() || self.event_at(pos).is_none())
    }
}

/// The part's first object type of the Hole kind (`base:hole`, the original's class 124): the
/// type of a dug Hole (TWN-DIG-001; the map's Holes' kind and rules: never visited, no landing
/// onto it, ADV-SEA-003). None in a part without one.
fn hole_type(part: &AdventureRuleset) -> Option<ObjectTypeId> {
    part.object_types()
        .iter()
        .position(|ty| matches!(ty.kind, ObjectKind::Hole))
        .and_then(|index| u16::try_from(index).ok())
        .map(ObjectTypeId::from_raw)
}

/// A dug Hole of `object_type` at `anchor`: its one tile drawn (every Hole 1 × 1, E08 T72),
/// neither blocked nor visited from.
fn hole(object_type: Option<ObjectTypeId>, anchor: Pos) -> MapObject {
    MapObject {
        anchor,
        blocked: TileMask::default(),
        visitable: TileMask::default(),
        object_type,
        contents: Vec::new(),
        drawn: TileMask::from_bits(1),
        monster: None,
        guards: None,
        scenery: Scenery::Other,
        holds: Holds::Nothing,
        resolved: Resolved::Nothing,
    }
}

#[cfg(test)]
mod tests;
