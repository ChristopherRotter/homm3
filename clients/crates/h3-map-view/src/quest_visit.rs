//! What a quest object's visit tells (E24 L9b, `docs/epics/E24-design-last.md` §9.96): a Seer's Hut's (83,
//! `seer_hut_visit` 0x573670) and a Quest Guard's (215, `quest_guard_visit` 0x572B60) boxes from the
//! engine's words ([`Says`]) and the quest as the viewer's log holds it.
//!
//! The text is the map's own where the session tells one, else SeerHut.txt's record of the quest's type
//! in the column of its variant ([`FIRST`], [`NEXT`], [`DONE`]): a level by its number, else the
//! quest's list ([`contents::quest_list`]; a monster's with the region it stands in, 0x56EF20). The
//! progress text's list and pictures name what the hero does not bring alone, as the engine tells
//! it (`missing`), none where it names none. Where the engine's own rule alone refuses a quest (the last
//! creature kept, a reward the hero could not be given) the client's own words name it ([`refused`],
//! MCL-Q567 (b); the original has none). The days left follow a proposal's (`0x56D310`) and a
//! progress text's without a list (0x56D240), after a space.
//!
//! The pictures by the type (`message_box_picture` 0x4F4EB0's types): a level's experience, the
//! primary skills with their values, the artifacts, the creatures with their counts, a monster's
//! creature, the resources; none for a hero or a colour. The question shows the reward's
//! ([`reward`], 0x573754 to 0x573FC8), a guard's none.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{HeroLooks, QuestLogEntry, QuestMission, QuestRefusal, Reward};
use h3_render::Bugs;
use h3_ui::text::{Args, Catalogue};

use crate::engine::Creatures;
use crate::finds::Told;
use crate::hover::contents::{self, Mission, Quest};
use crate::quest_log;

/// The catalogue's keys of the visits' texts (`clients/text/keys.toml`; the lists' and the seers' names are
/// [`contents::KEYS`]', the regions the family `rumour-region`).
pub const KEYS: [&str; 31] = [
    "map.quest-first.1",
    "map.quest-first.2",
    "map.quest-first.3",
    "map.quest-first.4",
    "map.quest-first.5",
    "map.quest-first.6",
    "map.quest-first.7",
    "map.quest-first.8",
    "map.quest-first.9",
    "map.quest-next.1",
    "map.quest-next.2",
    "map.quest-next.3",
    "map.quest-next.4",
    "map.quest-next.5",
    "map.quest-next.6",
    "map.quest-next.7",
    "map.quest-next.8",
    "map.quest-next.9",
    "map.quest-done.1",
    "map.quest-done.2",
    "map.quest-done.3",
    "map.quest-done.4",
    "map.quest-done.5",
    "map.quest-done.6",
    "map.quest-done.7",
    "map.quest-done.8",
    "map.quest-done.9",
    "map.quest.empty",
    "map.quest.expired",
    "map.quest.days",
    "map.quest.underground",
];

/// The client's own keys of [`refused`]'s texts (`clients/text/map/keys.toml`): the last creature kept, an
/// artifact, a secondary skill and a spell the hero could not be given.
pub const OWN_KEYS: [&str; 4] = [
    "map.quest-refused.creature",
    "map.quest-refused.artifact",
    "map.quest-refused.skill",
    "map.quest-refused.spell",
];

/// The records' keys, the quest's type after them: the proposal's, the progress text's and the
/// completion's question's.
const FIRST: &str = "map.quest-first";
/// The progress text's.
const NEXT: &str = "map.quest-next";
/// The question's.
const DONE: &str = "map.quest-done";

/// A hut's empty messages (`crt_rand` % 3, 0x57396B): the viewer, with no generator of the game's,
/// takes them in turn, as the pickups' sounds ([`crate::finds::pickup`]).
pub const EMPTIES: usize = 3;

/// The picture types the boxes show (`message_box_picture` 0x4F4EB0).
mod kind {
    pub const ARTIFACT: u32 = 8;
    pub const SPELL: u32 = 9;
    pub const LUCK: u32 = 11;
    pub const MORALE: u32 = 14;
    pub const EXPERIENCE: u32 = 17;
    pub const SECONDARY: u32 = 20;
    pub const CREATURE: u32 = 21;
    pub const ATTACK: u32 = 31;
    pub const SPELL_POINTS: u32 = 35;
}

/// A primary skill's picture's caption is its value and name, not a gain (0x56DBBC).
const VALUE: i32 = 1 << 16;

/// What a visit tells, as the engine words it (`QuestText`, `OfferKind::Quest`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Says {
    /// A quest's proposal, a player's first visit's.
    Proposal,
    /// Its progress, a later visit's: the list's entries the hero does not bring, a bit each.
    Progress {
        /// The bits, the first entry's the lowest.
        missing: u32,
    },
    /// Its completion's question.
    Question,
}

/// A quest as its boxes name it: of the viewer's log ([`Asked::of`]) or, in a recording, of the
/// live part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The hero the map names by its type, where it names one.
    pub names: BTreeMap<u8, String>,
    /// The quest by the original's numbers.
    pub quest: Quest,
    /// A hut's seer's name's place; none for a guard.
    pub seer: Option<u8>,
    /// The last day it can be completed.
    pub deadline: Option<u32>,
    /// Where the monster to defeat stood as the map gave it (column, row, level); none for another
    /// quest or a monster the map does not name.
    pub monster: Option<[u16; 3]>,
}

impl Asked {
    /// The quest of the log's `entry`, its hero by the map's `looks`, its creatures by `creatures`.
    #[must_use]
    pub fn of(entry: &QuestLogEntry, looks: &HeroLooks, creatures: &Creatures) -> Self {
        let names = quest_log::own_name(entry, looks).into_iter().collect();
        let quest = quest_log::quest(entry, looks, creatures);
        let monster = match &entry.mission {
            QuestMission::DefeatMonster { monster } => monster.as_ref().map(|monster| {
                let at = monster.anchor;
                [at.x, at.y, u16::from(at.level)]
            }),
            _ => None,
        };
        Self {
            names,
            quest,
            seer: entry.seer,
            deadline: entry.deadline,
            monster,
        }
    }

    /// The context its texts go by: its side and its variant.
    fn context(&self) -> String {
        contents::quest_context(&self.quest, self.seer.is_some())
    }
}

/// Where the quest is told: the map's size (columns, rows) and the day, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// The map's columns and rows.
    pub size: [u16; 2],
    /// The day (`(month * 4 + week - 5) * 7 + day`).
    pub day: u32,
}

/// The box of `says` for the quest `asked`, `own` the map's own text, the original's slip in the days
/// left by `bugs`. The question without its reward's picture ([`reward`]).
#[must_use]
pub fn told(
    texts: &Catalogue,
    asked: &Asked,
    says: Says,
    own: Option<&str>,
    (place, bugs): (Place, Bugs),
) -> Told {
    let mission = &asked.quest.mission;
    let shown = match says {
        Says::Progress { missing } if missing != 0 => lacking(mission, missing),
        _ => mission.clone(),
    };
    let key = match says {
        Says::Proposal => FIRST,
        Says::Progress { .. } => NEXT,
        Says::Question => DONE,
    };
    let mut text = own.map_or_else(
        || default_text(texts, key, (asked, &shown), place.size),
        String::from,
    );
    let slip = own.is_none() && bugs == Bugs::Original;
    if let Some(last) = last_day(says, &shown, asked.deadline, slip) {
        let days = last - i64::from(place.day);
        let args = Args::new().context(&asked.context()).number("days", days);
        text.push(' ');
        text.push_str(&texts.text("map.quest.days", &args));
    }
    let pictures = match says {
        Says::Question => Vec::new(),
        _ => pictures(&shown),
    };
    Told { text, pictures }
}

/// The last day the days left are counted to where the box of `says` names them: a proposal's but of
/// resources (0x571B42), a progress text's but of artifacts, creatures and resources (0x56FADA, 0x570ABF,
/// 0x571A2E: the text alone), never the question's. Without a deadline none; but with the `slip` of
/// the original the default progress text of the primary skills counts them all the same (0x56DC82
/// tests no deadline: to the day -1; MCL-QUIRK-141, mended in the client: MCL-Q566 (b)).
fn last_day(says: Says, shown: &Mission, deadline: Option<u32>, slip: bool) -> Option<i64> {
    let named = match (says, shown) {
        (Says::Proposal, Mission::Resources(_)) | (Says::Question, _) => false,
        (Says::Proposal, _) => true,
        (Says::Progress { .. }, Mission::Skills(_)) if slip => {
            return Some(deadline.map_or(-1, i64::from));
        }
        (Says::Progress { .. }, shown) => !lists(shown) || matches!(shown, Mission::Skills(_)),
    };
    deadline.filter(|_| named).map(i64::from)
}

/// Whether the original shows `mission`'s boxes as a list's (`message_box_pictures` 0x4F7690: up to eight
/// pictures a box, the text on the first), not as a single picture's.
#[must_use]
pub const fn lists(mission: &Mission) -> bool {
    matches!(
        mission,
        Mission::Skills(_) | Mission::Artifacts(_) | Mission::Creatures(_) | Mission::Resources(_)
    )
}

/// A Seer's Hut's empty message (no quest, a completed or an expired one), the `n`th told.
#[must_use]
pub fn empty(texts: &Catalogue, seer: Option<u8>, n: usize) -> String {
    let name = seer.map_or_else(String::new, |seer| contents::seer_name(texts, seer));
    let args = Args::new()
        .context(&format!("seer-{}", n % EMPTIES + 1))
        .text("name", &name);
    texts.text("map.quest.empty", &args)
}

/// A Quest Guard's text past its quest's deadline, by the quest's `variant`.
#[must_use]
pub fn expired(texts: &Catalogue, variant: u8) -> String {
    let context = format!("guard-{}", variant.saturating_add(1));
    texts.text("map.quest.expired", &Args::new().context(&context))
}

/// Why the engine refuses a quest whose mission the hero brings (`why`), in the client's own words: the
/// last creature it would take, else what the hero has no room for or cannot learn of its `reward`.
#[must_use]
pub fn refused(texts: &Catalogue, why: QuestRefusal, reward: Option<&Reward>) -> String {
    let [creature, artifact, skill, spell] = OWN_KEYS;
    let holds = |of: fn(&Reward) -> bool| reward.is_some_and(of);
    let key = match why {
        QuestRefusal::LastCreature => creature,
        QuestRefusal::Reward if holds(|reward| !reward.artifacts.is_empty()) => artifact,
        QuestRefusal::Reward if holds(|reward| !reward.skills.is_empty()) => skill,
        QuestRefusal::Reward => spell,
    };
    texts.text(key, &Args::new())
}

/// SeerHut.txt's text of `key` for the quest, its list `shown`: nothing for a hero or a monster the
/// map does not name (0x56EF5D: no text is built).
fn default_text(
    texts: &Catalogue,
    key: &str,
    (asked, shown): (&Asked, &Mission),
    size: [u16; 2],
) -> String {
    let names = &asked.names;
    let mut args = Args::new().context(&asked.context());
    args = match shown {
        Mission::Level(level) => args.number("level", i64::from(*level)),
        Mission::DefeatHero(None) | Mission::BeHero(None) => return String::new(),
        Mission::BePlayer(colour) => {
            args.text("what", &contents::flag(texts, *colour).to_ascii_lowercase())
        }
        Mission::DefeatMonster(_) => {
            let Some(at) = asked.monster else {
                return String::new();
            };
            args.text("what", &contents::quest_list(names, texts, shown))
                .text("region", &region(texts, at, size))
        }
        list => args.text("what", &contents::quest_list(names, texts, list)),
    };
    texts.text(&format!("{key}.{}", shown.kind()), &args)
}

/// The region of a map of `size` the tile `at` (column, row, level) lies in (0x56EFFD to 0x56F285):
/// its third across and down, "northern" clockwise to "northwestern", then "central"; below the
/// ground named so.
fn region(texts: &Catalogue, [x, y, level]: [u16; 3], size: [u16; 2]) -> String {
    const NAMES: [[u32; 3]; 3] = [[7, 0, 1], [6, 8, 2], [5, 4, 3]];
    // The thirds as the original's: below a third, up to two thirds, past them.
    let third = |at: u16, size: u16| {
        let (at, size) = (u32::from(at), u32::from(size));
        usize::from(at >= size / 3) + usize::from(at > size * 2 / 3)
    };
    let name = NAMES[third(y, size[1])][third(x, size[0])];
    let key = format!("rumour-region.{name}");
    let mut text = texts.known(&key, &Args::new()).unwrap_or_default();
    if level != 0 {
        text.push_str(&texts.text("map.quest.underground", &Args::new()));
    }
    text
}

/// `mission` with the entries of its list named in `missing` alone (the engine's bits, in the list's
/// order as the log tells it; an entry past them not missing).
fn lacking(mission: &Mission, missing: u32) -> Mission {
    fn kept<T: Clone>(list: &[T], lacks: impl Fn(usize) -> bool) -> Vec<T> {
        (list.iter().enumerate())
            .filter(|&(at, _)| lacks(at))
            .map(|(_, entry)| entry.clone())
            .collect()
    }
    let lacks = |at: usize| {
        let bits = u32::try_from(at)
            .ok()
            .and_then(|at| missing.checked_shr(at));
        bits.is_some_and(|bits| bits & 1 != 0)
    };
    match mission {
        Mission::Skills(skills) => {
            let mut left = *skills;
            for (at, skill) in left.iter_mut().enumerate() {
                *skill = if lacks(at) { *skill } else { 0 };
            }
            Mission::Skills(left)
        }
        Mission::Artifacts(artifacts) => Mission::Artifacts(kept(artifacts, lacks)),
        Mission::Creatures(creatures) => Mission::Creatures(kept(creatures, lacks)),
        // The log's list holds the amounts above 0 alone, in the resources' order.
        Mission::Resources(amounts) => {
            let mut left = [0; 7];
            let listed = (0..amounts.len()).filter(|&at| amounts[at] > 0);
            for (entry, at) in listed.enumerate() {
                if lacks(entry) {
                    left[at] = amounts[at];
                }
            }
            Mission::Resources(left)
        }
        other => other.clone(),
    }
}

/// The pictures of a quest's `mission` (type and subtype each).
fn pictures(mission: &Mission) -> Vec<(u32, i32)> {
    let int = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
    let stack = |creature: u32, count: u32| {
        let number = i32::from(u16::try_from(creature).unwrap_or(u16::MAX).cast_signed());
        (
            kind::CREATURE,
            (int(count & 0x7FFF) << 16) | (number & 0xFFFF),
        )
    };
    match mission {
        Mission::Level(level) => Vec::from([(kind::EXPERIENCE, int(*level))]),
        Mission::Skills(skills) => (kind::ATTACK..)
            .zip(skills)
            .filter(|&(_, &value)| value > 0)
            .map(|(kind, &value)| (kind, i32::from(value) | VALUE))
            .collect(),
        Mission::DefeatMonster(creature) => {
            // None for a monster the map does not name (no box's picture: a creature of -1).
            let known = (*creature != u32::MAX).then(|| stack(*creature, 0));
            known.into_iter().collect()
        }
        Mission::Artifacts(artifacts) => artifacts
            .iter()
            .map(|&id| (kind::ARTIFACT, int(id)))
            .collect(),
        Mission::Creatures(creatures) => creatures
            .iter()
            .map(|&(creature, count)| stack(creature, count))
            .collect(),
        Mission::Resources(amounts) => (0..)
            .zip(amounts)
            .filter(|&(_, &amount)| amount > 0)
            .map(|(resource, &amount)| (resource, amount))
            .collect(),
        Mission::DefeatHero(_) | Mission::BeHero(_) | Mission::BePlayer(_) => Vec::new(),
    }
}

/// The picture of a Seer's Hut's `reward`, a record of one part (0x573744's switch, `seer_reward_value`'s
/// numbers 0x573F10), `experience` what the hero gains of it; none for a reward of nothing.
/// `creature` numbers a creature as the original does.
#[must_use]
pub fn reward(
    reward: &Reward,
    experience: u32,
    creature: impl Fn(u16) -> u16,
) -> Option<(u32, i32)> {
    let int = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
    let id = |handles: &[u16]| handles.first().map(|&handle| i32::from(handle));
    if reward.experience != 0 {
        return Some((kind::EXPERIENCE, int(experience)));
    }
    if reward.mana != 0 {
        return Some((kind::SPELL_POINTS, reward.mana));
    }
    if reward.morale != 0 {
        return Some((kind::MORALE, i32::from(reward.morale)));
    }
    if reward.luck != 0 {
        return Some((kind::LUCK, i32::from(reward.luck)));
    }
    if let Some(change) = reward.resources.first() {
        return Some((u32::from(change.resource), change.amount));
    }
    if let Some((kind, &value)) = (kind::ATTACK..)
        .zip(&reward.primary)
        .find(|&(_, &v)| v != 0)
    {
        return Some((kind, i32::from(value)));
    }
    if let Some(skill) = reward.skills.first() {
        let subtype = 3 * i32::from(skill.skill) + i32::from(skill.level) + 2;
        return Some((kind::SECONDARY, subtype));
    }
    if let Some(artifact) = id(&reward.artifacts) {
        return Some((kind::ARTIFACT, artifact));
    }
    if let Some(spell) = id(&reward.spells) {
        return Some((kind::SPELL, spell));
    }
    reward.creatures.first().map(|stack| {
        let count = int(stack.count & 0x7FFF);
        (
            kind::CREATURE,
            (count << 16) | i32::from(creature(stack.creature)),
        )
    })
}

#[cfg(test)]
mod tests;
