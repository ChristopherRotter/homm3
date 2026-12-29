//! What a battle on the map tells beside its result (E24 L4, `docs/epics/E24-design-last.md` §9.42):
//! the warning before an event's guards ([`warning`]), Necromancy's raised creatures after a won
//! one ([`raised`]), a beaten monster's treasure ([`Treasure`]) and the prize of an artifact's or a
//! scroll's guards ([`prize`]). Each box is its handler's of the original; its facts are the
//! engine's ([`crate::engine::visits`]).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};

use super::gifts::BACKPACK;
use super::{ARTIFACT, CREATURE, Gain, SPELL, Told};
use crate::live::Stack;

#[cfg(test)]
mod tests;

/// Necromancy's raised creatures (`adventure_battle` 0x4AE570: GENRLTXT 147 for one with its
/// creature's name, 146 for more with their number and plural).
const RAISED: &str = "map.find.raised";
/// The prize of an artifact's or a scroll's guards beaten (ADVEVENT 8: `visit_guarded_artifact`
/// 0x49F540, `visit_guarded_scroll` 0x4A5B7B), not the plain pickup's text.
const PRIZE: &str = "map.find.prize";
/// An event's guards without a text of the map's (ADVEVENT 16: `event_fire` 0x4A0F4A).
const WARNING: &str = "map.find.event-guards";

/// The boxes' texts (`clients/text/keys.toml`).
pub const KEYS: [&str; 3] = [RAISED, PRIZE, WARNING];

/// The box of the creatures `raised` in the winner's army: its picture theirs with their number
/// (type 21).
#[must_use]
pub fn raised(raised: Stack, texts: &Catalogue) -> Told {
    let count = i64::from(raised.count);
    let name = texts
        .known(
            &format!("creature.{}", raised.creature),
            &Args::new().count(count),
        )
        .unwrap_or_default();
    let args = Args::new()
        .count(count)
        .number("amount", count)
        .text("creature", &name);
    Told {
        text: texts.text(RAISED, &args),
        pictures: alloc::vec![(CREATURE, (raised.count << 16) | i32::from(raised.creature))],
    }
}

/// The box of the `artifact` (with a scroll's `spell`) its beaten guards leave: its picture's type 8,
/// a scroll's spell's 9.
#[must_use]
pub fn prize((artifact, spell): (u16, Option<u16>), texts: &Catalogue) -> Told {
    let (key, picture) = match spell {
        Some(spell) => (format!("spell.{spell}"), (SPELL, i32::from(spell))),
        None => (
            format!("artifact.{artifact}"),
            (ARTIFACT, i32::from(artifact)),
        ),
    };
    let name = texts.known(&key, &Args::new()).unwrap_or_default();
    Told {
        text: texts.text(PRIZE, &Args::new().text("item", &name)),
        pictures: alloc::vec![picture],
    }
}

/// The box before an event's guards' battle: the map's `text`, else the game's warning.
#[must_use]
pub fn warning(text: &str, texts: &Catalogue) -> Told {
    Told {
        text: if text.is_empty() {
            texts.text(WARNING, &Args::new())
        } else {
            String::from(text)
        },
        pictures: Vec::new(),
    }
}

/// A beaten monster's treasure (`monster_treasure` 0x4A6B30): its artifact, or a full backpack that
/// loses it, then each resource.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Treasure {
    /// The artifact the hero took.
    pub artifact: Option<u16>,
    /// An artifact the hero's full backpack had no room for.
    pub lost: bool,
    /// The resources.
    pub resources: [i32; 7],
}

impl Treasure {
    /// Its boxes, one after another: the artifact's picture alone (or ADVEVENT 2), then each
    /// resource's with its amount, no text (0x4A6BD5, 0x4A6C34); each with what the panels show as
    /// it opens, and what they show after the last: a resource is given as its own box closes
    /// (`give_resource` at 0x4A6C45).
    #[must_use]
    pub fn told(&self, texts: &Catalogue) -> (Vec<(Told, Gain)>, Gain) {
        let mut boxes = Vec::new();
        let picture = |picture| Told {
            text: String::new(),
            pictures: alloc::vec![picture],
        };
        if let Some(artifact) = self.artifact {
            boxes.push((picture((ARTIFACT, i32::from(artifact))), Gain::default()));
        } else if self.lost {
            let told = Told {
                text: texts.text(BACKPACK, &Args::new()),
                pictures: Vec::new(),
            };
            boxes.push((told, Gain::default()));
        }
        let mut given = Gain::default();
        for (k, &amount) in self.resources.iter().enumerate() {
            if amount == 0 {
                continue;
            }
            let shows = core::mem::take(&mut given);
            let kind = u32::try_from(k).unwrap_or(u32::MAX);
            boxes.push((picture((kind, amount)), shows));
            given.resources[k] = amount;
        }
        (boxes, given)
    }
}
