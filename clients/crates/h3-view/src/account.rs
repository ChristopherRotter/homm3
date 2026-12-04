//! What morale's and luck's descriptions tell of a stack's sources, from the wire's lists of a
//! hero's effects and an army's creatures: the part both creature dialogs share (E24 M6 T1b1,
//! moved here from the battle client's `stats` with the user's consent of 2026-12-04,
//! `cross-lane`, the battle's behaviour unchanged): the battle's (`h3_battle_client::stats`, E17
//! M6 T2a2b2 to T3c3, `docs/epics/E17-design.md` §12.4, §12.9, §12.10) and the adventure map's
//! (`h3_map_view::creature`, `docs/epics/E24-design-m6.md` §6.1). Each fills an
//! [`h3_ui::stats::Account`] from what it has: a hero's morale or luck list ([`hero_list`], the
//! owner's Grail building [`with_grail`]) and the artifact whose cap reaches the stacks
//! ([`cap_artifact`]) from its effects (`wire::MoraleLuck`, CLT-Q40's carry) by their handles'
//! keys ([`KeyTables`]), the Angelic Alliance's join ([`joined`]), and an army's alignments,
//! undead and the creatures the lines name ([`Member`], [`alignments`], [`undead`],
//! [`first_of`], [`minimum`]).

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::{Affects, KeyTables, MoraleLuck, Source};
use h3_ui::stats::{Building, HeroList};
use h3_ui::text::{Args, Catalogue};

/// Which of a hero's lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Morale's.
    Morale,
    /// Luck's.
    Luck,
}

/// The creatures morale's and luck's descriptions name (their original ids; E17 design §12.4):
/// the Angels and Archangels in the army (the Archangels first), the other army's Bone and Ghost
/// Dragons and Devils and Arch Devils (the upgrades first), the Minotaurs' and the Halflings'
/// minimums.
pub const ANGELS: [u32; 2] = [13, 12];
/// See [`ANGELS`].
pub const DRAGONS: [u32; 2] = [69, 68];
/// See [`ANGELS`].
pub const DEVILS: [u32; 2] = [55, 54];
/// See [`ANGELS`].
pub const MINOTAURS: [u32; 2] = [78, 79];
/// See [`ANGELS`].
pub const HALFLINGS: [u32; 1] = [138];

/// The artifacts that cap morale or luck, by their keys' names in the packs, with their original
/// ids: the Spirit of Oppression and the Hourglass of the Evil Hour.
const CAP_ARTIFACTS: [(&str, u32); 2] = [
    ("spirit_of_oppression", 84),
    ("hourglass_of_the_evil_hour", 85),
];

/// The artifacts the hero's lists name (E17 design §12.9), by their keys' names in the packs,
/// with their original ids.
const LISTED_ARTIFACTS: [(&str, u32); 8] = [
    ("still_eye_of_the_dragon", 45),
    ("clover_of_fortune", 46),
    ("cards_of_prophecy", 47),
    ("ladybird_of_luck", 48),
    ("badge_of_courage", 49),
    ("crest_of_valor", 50),
    ("glyph_of_gallantry", 51),
    ("pendant_of_courage", 108),
];

/// A creature of the army whose sources a description lists, as its caller reads it from the
/// rules, the asset tables and the catalogue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Member {
    /// Its original id (none: the asset tables lack it).
    pub original: Option<u32>,
    /// Its plural, its name for more than one (the creature table's +0x18; none: its handle has no
    /// key).
    pub plural: Option<String>,
    /// What the rules tell of it (none: they lack it).
    pub ruled: Option<Ruled>,
}

/// What the rules tell of an army's creature.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ruled {
    /// Its faction's index (none: a neutral creature).
    pub faction: Option<usize>,
    /// Undead (its flag 0x40000).
    pub undead: bool,
}

/// The alignments of `army` (`army_alignment_count` 0x44ABB0): the factions of the creatures the
/// rules know, the neutral ones one, the factions `joined` counting as one (the Angelic Alliance's
/// join, E17 M6 T3c2, design §12.10: [`joined`]). *Provisional* (the reviewer's R2-7): in a map of
/// kind 0 (`[game]+0x1F698`, RoE) the executable takes the four elementals (112 to 115) as
/// neutral here; the engine carries no map kind, so the client follows its faction.
#[must_use]
pub fn alignments(army: &[Member], joined: &[usize]) -> u32 {
    let alignments: BTreeSet<Option<usize>> = army
        .iter()
        .filter_map(|m| m.ruled)
        .map(|r| {
            r.faction.map(|f| {
                if joined.contains(&f) {
                    joined.iter().copied().min().unwrap_or(f)
                } else {
                    f
                }
            })
        })
        .collect();
    u32::try_from(alignments.len()).unwrap_or(u32::MAX)
}

/// Whether `army` holds an undead creature the rules know.
#[must_use]
pub fn undead(army: &[Member]) -> bool {
    army.iter().filter_map(|m| m.ruled).any(|r| r.undead)
}

/// The plural of the first of `kinds` (original ids, in their order) that `army` holds.
#[must_use]
pub fn first_of(army: &[Member], kinds: &[u32]) -> Option<String> {
    kinds.iter().find_map(|&kind| {
        army.iter()
            .find(|m| m.original == Some(kind))
            .and_then(|m| m.plural.clone())
    })
}

/// A creature's minimum's line's name (the Minotaurs' morale, the Halflings' luck): `member`'s
/// plural when it is one of `kinds`.
#[must_use]
pub fn minimum(member: &Member, kinds: &[u32]) -> Option<String> {
    member
        .original
        .filter(|o| kinds.contains(o))
        .and(member.plural.clone())
}

/// The factions a hero's `effects` join into one alignment (an `AlignmentGroup`, the Angelic
/// Alliance's; E17 M6 T3c2, design §12.10), by their indices.
#[must_use]
pub fn joined(effects: &[MoraleLuck]) -> Vec<usize> {
    effects
        .iter()
        .filter_map(|e| match e {
            MoraleLuck::AlignmentGroup { factions, .. } => Some(factions),
            _ => None,
        })
        .flatten()
        .map(|&f| usize::from(f))
        .collect()
}

/// The name of the artifact whose cap on `kind` reaches the stacks whose sources the description
/// lists (either hero's: the Hourglass of the Evil Hour's `LuckAtMost`, the Spirit of
/// Oppression's `MoraleAtMost`; E17 M6 T3c2, design §12.10), `lists` each hero's effects with
/// whether those stacks are its own: its name from `catalogue` by its original id (ARTRAITS), its
/// handle's key from `keys`.
#[must_use]
pub fn cap_artifact(
    lists: &[(&[MoraleLuck], bool)],
    keys: &KeyTables,
    catalogue: &Catalogue,
    kind: Kind,
) -> Option<String> {
    for &(effects, own) in lists {
        for effect in effects {
            let (affects, source) = match (effect, kind) {
                (
                    MoraleLuck::MoraleAtMost {
                        affects, source, ..
                    },
                    Kind::Morale,
                )
                | (
                    MoraleLuck::LuckAtMost {
                        affects, source, ..
                    },
                    Kind::Luck,
                ) => (affects, source),
                _ => continue,
            };
            let reaches = match affects {
                Affects::Both => true,
                Affects::Own => own,
                Affects::Enemy => !own,
            };
            if !reaches {
                continue;
            }
            let original = match source {
                Source::Artifact { artifact } => keys
                    .artifacts
                    .get(usize::from(*artifact))
                    .and_then(|k| k.rsplit(':').next())
                    .and_then(|name| CAP_ARTIFACTS.iter().find(|(key, _)| *key == name))
                    .map(|&(_, id)| id),
                _ => None,
            };
            if let Some(id) = original {
                return Some(catalogue.text(&format!("artifact.{id}"), &Args::new()));
            }
        }
    }
    None
}

/// A hero's morale or luck list (`kind`; E17 M6 T3c1, design §12.9) from its `effects` (CLT-Q40's
/// carry): its changes that reach its own stacks summed, the listed artifacts and the skill
/// (Leadership, Luck) they name by their handles' keys in `keys`; empty without effects.
#[must_use]
pub fn hero_list(effects: &[MoraleLuck], keys: &KeyTables, kind: Kind) -> HeroList {
    let name = |keys: &[String], handle: u16| {
        keys.get(usize::from(handle))
            .and_then(|k| k.rsplit(':').next())
            .map(String::from)
    };
    let skill_name = match kind {
        Kind::Morale => "leadership",
        Kind::Luck => "luck",
    };
    let mut list = HeroList::default();
    for effect in effects {
        let (amount, affects, source) = match (effect, kind) {
            (
                &MoraleLuck::Morale {
                    amount,
                    affects,
                    source,
                },
                Kind::Morale,
            )
            | (
                &MoraleLuck::Luck {
                    amount,
                    affects,
                    source,
                },
                Kind::Luck,
            ) => (amount, affects, source),
            _ => continue,
        };
        if !matches!(affects, Affects::Own | Affects::Both) {
            continue;
        }
        list.total += i32::from(amount);
        match source {
            Source::Skill { skill, level } => {
                if name(&keys.skills, skill).as_deref() == Some(skill_name) {
                    list.skill = level;
                }
            }
            Source::Artifact { artifact } => {
                let original = name(&keys.artifacts, artifact).and_then(|n| {
                    LISTED_ARTIFACTS
                        .iter()
                        .find(|(key, _)| *key == n)
                        .map(|&(_, id)| id)
                });
                if let Some(id) = original.filter(|id| !list.artifacts.contains(id)) {
                    list.artifacts.push(id);
                }
            }
            _ => {}
        }
    }
    list
}

/// `list` with the owner's Grail building (E17 M6 T3c2, design §12.9) its hero's `effects` name:
/// a `Source::Building` (the first town of its owner with the Grail's building standing, as the
/// engine names it) that is a Castle's Colossus for morale or a Rampart's Spirit Guardian for luck
/// (`kind`), by its key in its faction's town record (`building`: a faction handle and a building
/// index to the key; E17 M6 T3c3); its +2 is in `list.total` already.
#[must_use]
pub fn with_grail<'a>(
    mut list: HeroList,
    effects: &[MoraleLuck],
    building: &dyn Fn(u16, u8) -> Option<&'a str>,
    kind: Kind,
) -> HeroList {
    for effect in effects {
        let source = match (effect, kind) {
            (MoraleLuck::Morale { source, .. }, Kind::Morale)
            | (MoraleLuck::Luck { source, .. }, Kind::Luck) => source,
            _ => continue,
        };
        let Source::Building { faction, index } = *source else {
            continue;
        };
        list.grail = match (building(faction, index), kind) {
            (Some("colossus"), Kind::Morale) => Some(Building::Colossus),
            (Some("spirit_guardian"), Kind::Luck) => Some(Building::SpiritGuardian),
            _ => list.grail,
        };
    }
    list
}

#[cfg(test)]
mod tests;
