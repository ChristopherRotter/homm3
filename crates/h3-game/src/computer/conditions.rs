//! The scenario's conditions as the computer's values read them (E31 T5a; survey
//! `docs/rules/surveys/E31-computer-player.md` §2; CPU-SIM-013): the settled special goal and
//! loss ([`GameState::victory`], [`GameState::loss`], the build's drops applied) and the
//! original's test of whether the victory counts for a player (`victory_condition_applies`
//! 0x5F15A0, [`counts`]). The values add their 5 000 000 ([`MUST`]) where they read them: the
//! fight estimate (`super::fight`), the artifact's value (`super::artifacts`), the dwelling's, the
//! capture's and the town's (`super::towns`), the build's Citadel, Castle and halls
//! (`super::build`), the mine's, the Lighthouse's, the monster's (`super::objects`). The
//! original's goal names its town, hero or monster by a tile or a type; the engine's by its id,
//! the same object (E10 design note §24).

use h3_adventure::ObjectKind;
use h3_contracts::PlayerId;

use crate::conditions::{Goal, Loss, Victory};
use crate::{GameRuleset, GameState};

/// A condition's must (0x4C4B40 at each site: 5 000 000), or its share over the objects it
/// names.
pub(super) const MUST: i32 = 5_000_000;

/// The settled special goal, none under the standard victory (the original's kind byte
/// `game` +0x1F89C, −1 for none).
pub(super) fn goal(state: &GameState) -> Option<Goal> {
    match state.victory() {
        Victory::Special { goal, .. } => Some(goal),
        Victory::Standard => None,
    }
}

/// The settled special loss, none for the standard one or the time's (`game` +0x1F8E8: the
/// values read its kinds 0 and 1 only).
pub(super) fn loss(state: &GameState) -> Option<Loss> {
    match state.loss() {
        loss @ (Loss::Town(_) | Loss::Hero(_)) => Some(loss),
        Loss::Standard | Loss::Time { .. } => None,
    }
}

/// Whether the special victory counts for `player` (`victory_condition_applies` 0x5F15A0;
/// CPU-SIM-013): the goal's computers-too flag set, or a player of `player`'s team human (each
/// player's `human` as it stands, `player_id_is_human` 0x4CE940); false under the standard
/// victory. Only the fight estimate's hero (goal 5), the dwellings (goal 8) and the transport
/// (goal 10) read it; the other values test the goal's kind alone.
// rule: CPU-SIM-013
pub(super) fn counts(state: &GameState, player: PlayerId) -> bool {
    match state.victory() {
        Victory::Special {
            computers_too: true,
            ..
        } => true,
        Victory::Special { .. } => {
            let adventure = state.adventure();
            (0..=u8::MAX)
                .take(state.players())
                .map(PlayerId::new)
                .any(|p| adventure.allied(p, player) && state.human(p) == Some(true))
        }
        Victory::Standard => false,
    }
}

/// The map's ownable objects of a kind `pick` takes, every one, explored or not (the original's
/// lists: the dwellings' records, `game` +0x4E39C, classes 17 and 20; the mines' vector,
/// +0x4E38C, with the abandoned mines and the Lighthouses: [`mine_list`]), as the goals to flag
/// them count them (GAM-VIC-012, -013).
pub(super) fn ownables(
    state: &GameState,
    rules: &GameRuleset,
    pick: impl Fn(&ObjectKind) -> bool,
) -> usize {
    let (adventure, part) = (state.adventure(), rules.adventure());
    (adventure.map().ownables().iter())
        .filter(|&&index| {
            (adventure.object(index))
                .and_then(|object| object.object_type)
                .and_then(|id| part.object_type(id))
                .is_some_and(|ty| pick(&ty.kind))
        })
        .count()
}

/// Whether the original's mines' vector holds an object of `kind`: a mine, an abandoned mine or a
/// Lighthouse (D-85, GAM-VIC-013).
pub(super) const fn mine_list(kind: &ObjectKind) -> bool {
    matches!(
        kind,
        ObjectKind::Mine { .. } | ObjectKind::AbandonedMine { .. } | ObjectKind::Lighthouse { .. }
    )
}

/// The must's share over `count` objects, unsigned (`div`); 0 over none (the original's division
/// by 0 is never met: the valued object is one of them).
pub(super) fn share(count: usize) -> i32 {
    let count = u32::try_from(count).unwrap_or(u32::MAX);
    let must = u32::from_ne_bytes(MUST.to_ne_bytes());
    must.checked_div(count)
        .map_or(0, |v| i32::from_ne_bytes(v.to_ne_bytes()))
}

#[cfg(test)]
mod tests;
