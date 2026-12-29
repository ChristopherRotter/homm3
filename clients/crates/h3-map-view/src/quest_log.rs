//! The quest log's texts (E24 L9, `docs/epics/E24-design-last.md` §9.91): what `h3_ui::quest_log`
//! lists of the engine's quest log ([`rows`]: `GameObservation::quests`, the viewer's own, or an ally's
//! as its garrison hero is told at a visit, `AllySeen::Held`; ADV-QST-011) and of the quests a recording's
//! memory holds ([`text`] on the map hint's [`Quest`]).
//!
//! The original's row (`quest_log_item_text` 0x52E270: `seer_hut_log_text` 0x574070,
//! `quest_guard_log_text` 0x572D60): the "log" record of the quest's type in SeerHut.txt, in the
//! column of its variant, with the quest's list (its vtable +0x18, [`contents::quest_list`]) and a
//! hut's seer's name. A type whose record is empty is in no log (0x52E513, 0x52E5D9: belonging to a
//! player, type 9, whose record 46 is empty), nor lights the button (`quest_log_state` 0x4039B0). The
//! order is the engine's: the huts, then the guards.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{HeroLooks, QuestLogEntry, QuestMission};
use h3_ui::text::{Args, Catalogue};

use crate::engine::Creatures;
use crate::hover::contents::{self, Mission, Quest};

/// The catalogue's keys the log shows texts by (`clients/text/keys.toml`; the hint's `map.quest.*`,
/// `map.hint.comma` and `map.hint.and` and the families of [`contents::KEYS`] besides).
pub const KEYS: [&str; 9] = [
    "map.quest-log.1",
    "map.quest-log.2",
    "map.quest-log.3",
    "map.quest-log.4",
    "map.quest-log.5",
    "map.quest-log.6",
    "map.quest-log.7",
    "map.quest-log.8",
    "map.quest-log.9",
];

/// A quest's row: a Seer's Hut's with its seer (by its place among the names), a Quest Guard's
/// without; empty for a type that has no log text, which no log lists. The heroes the map names by
/// their types in `names`.
#[must_use]
pub fn text(
    names: &BTreeMap<u8, String>,
    texts: &Catalogue,
    quest: &Quest,
    seer: Option<u8>,
) -> String {
    let what = contents::quest_list(names, texts, &quest.mission);
    let mut args = Args::new()
        .context(&contents::quest_context(quest, seer.is_some()))
        .text("what", &what);
    if let Some(seer) = seer {
        args = args.text("name", &contents::seer_name(texts, seer));
    }
    let key = format!("map.quest-log.{}", quest.mission.kind());
    texts.known(&key, &args).unwrap_or_default()
}

/// Whether the engine's quest log `log` holds a quest the original's lists: its button's state (the
/// type's record not empty, as the original's files have it: every type but 9).
#[must_use]
pub fn lists(log: &[QuestLogEntry]) -> bool {
    log.iter()
        .any(|entry| !matches!(entry.mission, QuestMission::Player { .. }))
}

/// `mission` as the original's quest holds it, by its numbers: the engine's hero, artifact and
/// resource handles are the original's, a creature's its own (`creatures`); a hero's own name told
/// apart by `own`.
fn mission(mission: &QuestMission, creatures: &Creatures, own: bool) -> Mission {
    let hero = |hero_type: u16| u8::try_from(hero_type).ok().map(|id| (id, own));
    let creature = |handle: u16| u32::from(creatures.number(handle));
    match mission {
        QuestMission::Level { level } => Mission::Level(*level),
        QuestMission::Primary { primary } => {
            Mission::Skills(primary.map(|skill| i8::try_from(skill).unwrap_or(i8::MAX)))
        }
        QuestMission::DefeatHero { hero_type } => Mission::DefeatHero(hero_type.and_then(hero)),
        // A monster the map's identifier does not name: no creature (the original's empty text).
        QuestMission::DefeatMonster { monster } => {
            Mission::DefeatMonster(monster.map_or(u32::MAX, |monster| creature(monster.creature)))
        }
        QuestMission::Artifacts { artifacts } => {
            Mission::Artifacts(artifacts.iter().map(|&id| u32::from(id)).collect())
        }
        QuestMission::Creatures { creatures: stacks } => Mission::Creatures(
            (stacks.iter())
                .map(|stack| (creature(stack.creature), stack.count))
                .collect(),
        ),
        QuestMission::Resources { resources } => {
            let mut amounts = [0; 7];
            for amount in resources {
                if let Some(at) = amounts.get_mut(usize::from(amount.resource)) {
                    *at = i32::try_from(amount.amount).unwrap_or(i32::MAX);
                }
            }
            Mission::Resources(amounts)
        }
        QuestMission::Hero { hero_type } => Mission::BeHero(hero(*hero_type)),
        QuestMission::Player { player } => Mission::BePlayer(*player),
    }
}

/// The hero type `entry`'s mission names, if one.
const fn named(entry: &QuestLogEntry) -> Option<u16> {
    match entry.mission {
        QuestMission::DefeatHero { hero_type } => hero_type,
        QuestMission::Hero { hero_type } => Some(hero_type),
        _ => None,
    }
}

/// The own name of the hero `entry`'s mission names, with its type, where the map's `looks` give it
/// one (GAM-HER-006): a hero without a look of its own is told without its id, its type's look
/// alone.
pub(crate) fn own_name(entry: &QuestLogEntry, looks: &HeroLooks) -> Option<(u8, String)> {
    let hero_type = named(entry)?;
    let look = looks.of(entry.hero.unwrap_or(u16::MAX), hero_type);
    u8::try_from(hero_type).ok().zip(look.name)
}

/// `entry`'s quest as the original holds it, by its numbers.
pub(crate) fn quest(entry: &QuestLogEntry, looks: &HeroLooks, creatures: &Creatures) -> Quest {
    let own = own_name(entry, looks).is_some();
    Quest {
        variant: entry.variant,
        mission: mission(&entry.mission, creatures, own),
    }
}

/// The rows of the engine's quest log `log`, in its order, its heroes named by the map's `looks`
/// (GAM-HER-006) where they name them; those without a log text left out.
#[must_use]
pub fn rows(
    texts: &Catalogue,
    log: &[QuestLogEntry],
    looks: &HeroLooks,
    creatures: &Creatures,
) -> Vec<String> {
    log.iter()
        .map(|entry| {
            let names: BTreeMap<u8, String> = own_name(entry, looks).into_iter().collect();
            text(&names, texts, &quest(entry, looks, creatures), entry.seer)
        })
        .filter(|row| !row.is_empty())
        .collect()
}

#[cfg(test)]
pub(crate) mod tests;
