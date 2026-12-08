//! The positions of a hero's worn artifacts (E08 T49a; ADR-0013 point 1, HER-ART-001): one per
//! position of the ruleset's artifact slots, in the slots' order and each slot's count; the
//! locks of the worn combinations counted per slot; the first position that takes an artifact
//! (HER-CHG-002); a list of artifacts placed at their first positions ([`wearing`]); since E08
//! T49b an artifact equipped at a position with the Spell Book Titan's Thunder adds ([`equip`],
//! HER-ART-007).

use alloc::vec;
use alloc::vec::Vec;

use h3_content::{ArtifactSlotId, ArtifactType, ArtifactTypeId, HeroEffect, Ruleset};

use crate::details::{ArtifactInstance, HeroDetails};

/// A position of a hero's worn artifacts: an index into [`positions`] and
/// [`HeroDetails::worn`]. SoD has 19: head 0, shoulders 1, neck 2, right hand 3, left hand 4,
/// torso 5, rings 6 and 7, feet 8, misc 9 to 13, war machines 14 to 17, spell book 18 (the
/// original numbers its fifth misc position 18, after the book; no walk tells the two orders
/// apart, ADR-0013 point 1). Before SoD the fourth misc position is the last misc (12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position(pub usize);

impl core::fmt::Display for Position {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Each position's slot (HER-ART-001): the ruleset's artifact slots in their order, each its
/// `count` times. [`HeroDetails::worn`] has one entry per position.
pub fn positions(ruleset: &Ruleset) -> Vec<ArtifactSlotId> {
    position_slots(ruleset).collect()
}

/// [`positions`] without collecting them (E09 T37a: a search for a free position allocated the
/// list at every call).
fn position_slots(ruleset: &Ruleset) -> impl Iterator<Item = ArtifactSlotId> + '_ {
    (0_u16..)
        .zip(ruleset.artifact_slots())
        .flat_map(|(raw, slot)| {
            core::iter::repeat_n(ArtifactSlotId::from_raw(raw), usize::from(slot.count))
        })
}

/// The first position that takes `artifact` (HER-CHG-002): the lowest empty position of its slot
/// when, with it there, no slot's free positions less the worn combinations' locks go below zero
/// (HER-ART-001). None for an artifact without a slot (the Grail), one the ruleset does not know,
/// or one that does not fit. The original's `hero_equip_artifact` (0x4E2A00) with position −1.
pub fn first_position(
    details: &HeroDetails,
    ruleset: &Ruleset,
    artifact: ArtifactTypeId,
) -> Option<Position> {
    ruleset
        .artifact(artifact)
        .and_then(|a| first_free(&details.worn, ruleset, a))
}

/// [`first_position`] in a list of positions.
pub(crate) fn first_free(
    worn: &[Option<ArtifactInstance>],
    ruleset: &Ruleset,
    artifact: &ArtifactType,
) -> Option<Position> {
    // rule: HER-CHG-002
    let free = position_slots(ruleset)
        .zip(worn)
        .position(|(slot, item)| artifact.slot == Some(slot) && item.is_none());
    let worn = worn
        .iter()
        .flatten()
        .filter_map(|item| ruleset.artifact(item.artifact));
    // Without locks (no combination worn or placed) each artifact holds a position of its own
    // slot, so a free one fits: the slots' count matters only with locks (E24 M6 T3b3: every
    // record's Catapult placed without the count's allocation).
    let locked = !artifact.locks.is_empty() || worn.clone().any(|a| !a.locks.is_empty());
    free.filter(|_| !locked || full_slot(ruleset, worn.chain(core::iter::once(artifact))).is_none())
        .map(Position)
}

/// Whether position `at` takes `artifact` (HER-ART-001): the position is empty and of the
/// artifact's slot, and with the artifact there no slot's free positions less the worn
/// combinations' locks go below zero. The original's `hero_can_place_artifact` (0x4E2550) at a
/// given position; a map's import places each worn entry only where its position takes it, as
/// the original's loader (`placed_hero_setup`, 0x4D8D63) and VCMI's do.
pub fn takes(
    worn: &[Option<ArtifactInstance>],
    ruleset: &Ruleset,
    artifact: ArtifactTypeId,
    at: Position,
) -> bool {
    ruleset
        .artifact(artifact)
        .is_some_and(|a| fits(worn, ruleset, a, at))
}

/// [`takes`] for a known artifact type.
pub(crate) fn fits(
    worn: &[Option<ArtifactInstance>],
    ruleset: &Ruleset,
    artifact: &ArtifactType,
    at: Position,
) -> bool {
    let slot = position_slots(ruleset).nth(at.0);
    let empty = worn.get(at.0).is_some_and(Option::is_none);
    let worn = worn
        .iter()
        .flatten()
        .filter_map(|item| ruleset.artifact(item.artifact));
    empty
        && artifact.slot.is_some_and(|s| slot == Some(s))
        && full_slot(ruleset, worn.chain(core::iter::once(artifact))).is_none()
}

/// Equips `item` at `at` when the position takes it ([`takes`]), with the Spell Book an artifact
/// with the `gives_spell_book` effect adds (HER-ART-007): the ruleset's first artifact with the
/// `spell_book` effect at its first position, when one takes it (the empty spell book
/// position). Whether `item` was equipped. The original's `hero_equip_artifact` (0x4E2A00) at a
/// position, which equips a Spell Book at the empty book position with Titan's Thunder
/// (0x4E2A64); a map's import equips entry by entry through it (E08 T49b). A worn
/// [`crate::HeroChange::PlaceArtifact`] or [`crate::HeroChange::AddArtifact`] equips the same way.
pub fn equip(
    worn: &mut [Option<ArtifactInstance>],
    ruleset: &Ruleset,
    item: ArtifactInstance,
    at: Position,
) -> bool {
    let fits = takes(worn, ruleset, item.artifact, at);
    if fits {
        worn.get_mut(at.0)
            .into_iter()
            .for_each(|place| *place = Some(item));
        give_book(worn, ruleset, item.artifact);
    }
    fits
}

/// The Spell Book equipping `artifact` adds (HER-ART-007; [`equip`]): with the
/// `gives_spell_book` effect, the ruleset's first artifact with the `spell_book` effect at its
/// first position when one takes it; nothing otherwise. Nothing takes it back: the book stays
/// when the artifact leaves (the original's `hero_remove_artifact` gives nothing back).
fn give_book(worn: &mut [Option<ArtifactInstance>], ruleset: &Ruleset, artifact: ArtifactTypeId) {
    // rule: HER-ART-007
    let has = |a: &ArtifactType, wanted: fn(&h3_content::CompiledHeroEffect) -> bool| {
        a.effects.iter().any(wanted)
    };
    let gives = ruleset
        .artifact(artifact)
        .is_some_and(|a| has(a, |e| matches!(e, HeroEffect::GivesSpellBook)));
    let book = (0_u16..)
        .zip(ruleset.artifacts())
        .filter(|_| gives)
        .find(|(_, a)| has(a, |e| matches!(e, HeroEffect::SpellBook)));
    let at = book.and_then(|(raw, a)| first_free(worn, ruleset, a).map(|at| (raw, at)));
    if let Some((raw, at)) = at {
        worn.get_mut(at.0)
            .into_iter()
            .for_each(|place| *place = Some(ArtifactTypeId::from_raw(raw).into()));
    }
}

/// The positions of a hero wearing `items` (E08 T49a): each placed in list order at the first
/// position that takes it ([`first_position`]); one that none takes is left out. For callers
/// that list artifacts (tests, experiments, generated heroes); a caller that needs a given
/// placement, or an invalid one, writes the positions itself. Validate what it builds. It places
/// without equipping: Titan's Thunder adds no Spell Book here ([`equip`] does, HER-ART-007).
pub fn wearing(ruleset: &Ruleset, items: &[ArtifactInstance]) -> Vec<Option<ArtifactInstance>> {
    let mut worn = vec![None; positions(ruleset).len()];
    for &item in items {
        let at = ruleset
            .artifact(item.artifact)
            .and_then(|artifact| first_free(&worn, ruleset, artifact));
        at.and_then(|at| worn.get_mut(at.0))
            .into_iter()
            .for_each(|place| *place = Some(item));
    }
    worn
}

/// The first slot whose positions the artifacts and their locks need more of than it has
/// (HER-ART-001: each artifact takes a position of its slot and one more of each slot in its
/// `locks`), if any.
pub(crate) fn full_slot<'a>(
    ruleset: &Ruleset,
    worn: impl Iterator<Item = &'a ArtifactType>,
) -> Option<ArtifactSlotId> {
    let slots = ruleset.artifact_slots();
    let mut used = vec![0_u16; slots.len()];
    for artifact in worn {
        // The compiler resolved every slot and lock against the ruleset's slots.
        for s in artifact
            .slot
            .into_iter()
            .chain(artifact.locks.iter().copied())
        {
            used.get_mut(s.index())
                .into_iter()
                .for_each(|n| *n = n.saturating_add(1));
        }
    }
    (0_u16..)
        .zip(used.iter().zip(slots))
        .find(|(_, (n, slot))| **n > u16::from(slot.count))
        .map(|(raw, _)| ArtifactSlotId::from_raw(raw))
}
