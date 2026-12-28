//! A player's quest log with what the game alone knows of it (ADV-QST-011; E12 T17, E24 L9): the
//! adventure's entries ([`h3_adventure::AdventureState::quest_log`]), each whose mission names a
//! hero the map gives a look of its own told with that hero's id. The original's log names the
//! hero by its record's name (`quest_hero_text` 0x56E240, `quest_be_hero_text` 0x572060: the
//! record's +0x23), the map's own when it has one; the looks are in every player's view already
//! ([`crate::GameObservation::hero_looks`]), by id, so the id is told only where a look has it
//! (as the Thieves' Guild's best hero, TWN-TAV-009).

use alloc::vec::Vec;

use h3_adventure::{MissionView, QuestLogEntry};
use h3_contracts::{HeroId, PlayerId};

use crate::{GameRuleset, GameState};

/// `player`'s quest log ([`crate::GameObservation::quests`]).
// rule: ADV-QST-011
pub fn quest_log(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<QuestLogEntry> {
    let mut log = (state.adventure()).quest_log(rules.adventure(), state.heroes(), player);
    let own = &state.hero_looks().heroes;
    for entry in &mut log {
        let named = match &entry.mission {
            MissionView::DefeatHero(hero_type) => *hero_type,
            MissionView::Hero(hero_type) => Some(*hero_type),
            _ => None,
        };
        entry.hero = named.and_then(|hero_type| {
            (state.heroes().iter().zip(0..=u16::MAX))
                .find(|(details, _)| details.hero_type == hero_type)
                .map(|(_, id)| HeroId::new(id))
                .filter(|id| own.iter().any(|(hero, _)| hero == id))
        });
    }
    log
}
