//! The objects that give what they hold, or tell that they hold nothing (E24 L1,
//! `docs/epics/E24-design-last.md` §9.11): the Water Wheel, the Mystical Garden, the Lean-to, the
//! Wagon, the Corpse, the Campfire, the Flotsam, the Sea Chest, the Shipwreck Survivor, a Spell
//! Scroll and a treasure chest's artifact ([`Gift`]), the Scholar's lesson ([`Lesson`]). Each one's
//! box is its handler's of the original (`visit_object` 0x4A84F0's cases): its text by what the
//! visit gave and its pictures, an artifact's (type 8, a scroll's type 9) before the resources'.
//! What a visit gave is the engine's telling in play and in a record ([`crate::engine::visits`]); a
//! recording's the entrance's word as the original's memory holds it ([`Gift::of`],
//! [`Lesson::of`]: the comparisons' facts alone).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::{Args, Catalogue};

use super::{ARTIFACT, GOLD, PRIMARY, SECONDARY, SPELL, Told, signed};

#[cfg(test)]
mod tests;

/// The Campfire's class (`visit_campfire` 0x4A1120).
pub const CAMPFIRE: u32 = 12;
/// The Corpse's (`visit_corpse` 0x4A5480).
pub const CORPSE: u32 = 22;
/// The Flotsam's (`visit_flotsam` 0x4A2230).
pub const FLOTSAM: u32 = 29;
/// The Lean-to's (`visit_lean_to` 0x4A31A0).
pub const LEAN_TO: u32 = 39;
/// The Mystical Garden's (`visit_garden` 0x4A3BC0).
pub const MYSTICAL_GARDEN: u32 = 55;
/// The Scholar's (`visit_scholar` 0x4A4DC0).
pub const SCHOLAR: u32 = 81;
/// The Sea Chest's (`visit_sea_chest` 0x4A5030).
pub const SEA_CHEST: u32 = 82;
/// The Shipwreck Survivor's (`visit_shipwreck_survivor` 0x4A52A0).
pub const SURVIVOR: u32 = 86;
/// A Spell Scroll's (`visit_spell_scroll` 0x4A5EA0).
pub const SCROLL: u32 = 93;
/// A treasure chest's (`visit_treasure_chest` 0x4A6520: its artifact's box alone, its gold a
/// choice).
pub const CHEST: u32 = 101;
/// The Wagon's (`visit_wagon` 0x4A69B0).
pub const WAGON: u32 = 105;
/// The Water Wheel's (`visit_water_wheel` 0x4A7DE0).
pub const WATER_WHEEL: u32 = 109;

/// The classes a [`Gift`] is.
pub const CLASSES: [u32; 11] = [
    CAMPFIRE,
    CORPSE,
    FLOTSAM,
    LEAN_TO,
    MYSTICAL_GARDEN,
    SEA_CHEST,
    SURVIVOR,
    SCROLL,
    CHEST,
    WAGON,
    WATER_WHEEL,
];

/// The boxes' texts (`clients/text/keys.toml`), and the artifact's or scroll's a full backpack
/// refuses.
pub const KEYS: [&str; 28] = [
    "map.find.water-wheel",
    "map.find.water-wheel-empty",
    "map.find.mystical-garden",
    "map.find.mystical-garden-empty",
    "map.find.lean-to",
    "map.find.lean-to-empty",
    "map.find.wagon",
    "map.find.wagon-artifact",
    "map.find.wagon-empty",
    "map.find.campfire",
    "map.find.flotsam-empty",
    "map.find.flotsam-wood",
    "map.find.flotsam-some",
    "map.find.flotsam-much",
    "map.find.sea-chest-empty",
    "map.find.sea-chest-artifact",
    "map.find.sea-chest",
    "map.find.survivor",
    "map.find.survivor-full",
    "map.find.scroll",
    "map.find.chest-artifact",
    "map.find.scholar",
    "map.find.corpse",
    CORPSE_TEXT,
    "map.find.corpse-gold",
    CORPSE_GOLD_TEXT,
    "map.find.corpse-empty",
    BACKPACK,
];

/// An artifact's or a Spell Scroll's visit by a hero whose backpack is full (ADVEVENT 2:
/// `visit_artifact` 0x49F7FC, `visit_spell_scroll` 0x4A5EBC): nothing taken.
pub const BACKPACK: &str = "map.find.backpack-full";

/// The Corpse's texts its boxes are written around (0x4A54E3's `two_words_format`, 0x4A554E's
/// "%s."): ADVEVENT 37 before the artifact's name, GENRLTXT 47 alone.
const CORPSE_TEXT: &str = "map.find.corpse-text";
const CORPSE_GOLD_TEXT: &str = "map.find.corpse-gold-text";

/// Wood's and gold's places among the resources.
const WOOD: usize = 0;
const GOLD_AT: usize = 6;
/// The gold of the Flotsam's lesser find (`visit_flotsam`'s case 2, 0x4A22C8: 5 wood and 200 gold;
/// case 3, 0x4A2313: 10 and 500), each with a text of its own.
const SOME_GOLD: i32 = 200;

/// What a visit to one of [`CLASSES`] gave: the box's facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gift {
    /// The object's class.
    pub class: u32,
    /// The artifact given (a Spell Scroll's: its spell).
    pub item: Option<u16>,
    /// The resources given, in the resource bar's order.
    pub resources: [i32; 7],
}

impl Gift {
    /// Nothing given by an object of `class`.
    #[must_use]
    pub const fn none(class: u32) -> Self {
        Self {
            class,
            item: None,
            resources: [0; 7],
        }
    }

    /// Whether it gave nothing: the object was empty, or a survivor's artifact had no room.
    #[must_use]
    pub fn nothing(&self) -> bool {
        self.item.is_none() && self.resources == [0; 7]
    }

    /// Whether its object is taken off the map with the visit (the pickups' tail, `remove_map_object`
    /// 0x4AABB0 and the dissolve); the others stay, emptied.
    #[must_use]
    pub const fn taken(&self) -> bool {
        matches!(
            self.class,
            CAMPFIRE | FLOTSAM | SEA_CHEST | SURVIVOR | SCROLL | CHEST
        )
    }

    /// What an object of `class` gives by its entrance's `word` (a recording's fact: the handlers'
    /// bits, the class's constants above; the backpack with room: [`Gift::full`]). None for another class, a treasure chest's gold (its choice's) and a
    /// guarded scroll.
    #[must_use]
    pub fn of(class: u32, word: u32) -> Option<Self> {
        let item = |from, width| u16::try_from(signed(word, from, width)).ok();
        let bits = |from: u32, width: u32| {
            i32::try_from((word >> from) & ((1 << width) - 1)).unwrap_or_default()
        };
        let has = |bit: u32| word >> bit & 1 == 1;
        let mut gift = Self::none(class);
        let mut give = |resource: i32, amount: i32| {
            let place = usize::try_from(resource).ok();
            if let Some(have) = place.and_then(|r| gift.resources.get_mut(r)) {
                *have = amount;
            }
        };
        match class {
            WATER_WHEEL => give(6, 500 * bits(0, 5)),
            MYSTICAL_GARDEN if has(10) => match signed(word, 6, 4) {
                6 => give(6, 500),
                resource => give(resource, 5),
            },
            LEAN_TO => give(bits(10, 4), bits(6, 4)),
            WAGON if has(13) && !has(14) => give(signed(word, 25, 4), bits(0, 5)),
            WAGON if has(13) => gift.item = item(15, 10),
            CAMPFIRE => {
                give(bits(0, 4), bits(4, 16));
                give(6, 100 * bits(4, 16));
            }
            FLOTSAM => match word {
                1 => give(0, 5),
                2 => {
                    give(0, 5);
                    give(6, SOME_GOLD);
                }
                3 => {
                    give(0, 10);
                    give(6, 500);
                }
                _ => {}
            },
            SEA_CHEST => match bits(0, 3) {
                1 => give(6, 1500),
                2 => {
                    give(6, 1000);
                    gift.item = item(3, 10);
                }
                _ => {}
            },
            SURVIVOR => gift.item = u16::try_from(word).ok(),
            SCROLL => gift.item = Some(u16::try_from(word).ok()?),
            CHEST if has(10) => gift.item = item(0, 10),
            CHEST => return None,
            CORPSE if has(16) => gift.item = item(6, 10),
            MYSTICAL_GARDEN | WAGON | CORPSE => {}
            _ => return None,
        }
        Some(gift)
    }

    /// What it gives a hero whose backpack is full in place of its artifact (a recording's fact, the
    /// handlers' own turns): a Corpse 1 000 gold (0x4A5586), a Sea Chest its 1 500 (0x4A5063), a
    /// survivor nothing (0x4A5340); a Wagon its resource, which its word holds beside the artifact
    /// (0x4A6AC7: [`Gift::of`] reads one alone, so none here).
    #[must_use]
    pub fn full(self) -> Self {
        let Some(_) = self.item else {
            return self;
        };
        let gold = match self.class {
            CORPSE => 1000,
            SEA_CHEST => 1500,
            _ => 0,
        };
        let mut gift = Self::none(self.class);
        gift.resources[GOLD_AT] = gold;
        gift
    }

    /// The object as the visit leaves it: emptied; one taken as it was.
    #[must_use]
    pub const fn visited(&self) -> Self {
        if self.taken() {
            *self
        } else {
            Self::none(self.class)
        }
    }

    /// The box's text's key: by the artifact given, else by the resources, else the empty one's.
    fn key(&self) -> &'static str {
        let [wood, gold] = [WOOD, GOLD_AT].map(|r| self.resources[r]);
        let given = self.resources != [0; 7];
        match (self.class, self.item.is_some()) {
            (WATER_WHEEL, _) if given => "map.find.water-wheel",
            (WATER_WHEEL, _) => "map.find.water-wheel-empty",
            (MYSTICAL_GARDEN, _) if given => "map.find.mystical-garden",
            (MYSTICAL_GARDEN, _) => "map.find.mystical-garden-empty",
            (LEAN_TO, _) if given => "map.find.lean-to",
            (LEAN_TO, _) => "map.find.lean-to-empty",
            (WAGON, true) => "map.find.wagon-artifact",
            (WAGON, false) if given => "map.find.wagon",
            (WAGON, false) => "map.find.wagon-empty",
            (CAMPFIRE, _) => "map.find.campfire",
            (FLOTSAM, _) if gold > SOME_GOLD => "map.find.flotsam-much",
            (FLOTSAM, _) if gold > 0 => "map.find.flotsam-some",
            (FLOTSAM, _) if wood > 0 => "map.find.flotsam-wood",
            (FLOTSAM, _) => "map.find.flotsam-empty",
            (SEA_CHEST, true) => "map.find.sea-chest-artifact",
            (SEA_CHEST, false) if given => "map.find.sea-chest",
            (SEA_CHEST, false) => "map.find.sea-chest-empty",
            (SURVIVOR, true) => "map.find.survivor",
            (SURVIVOR, false) => "map.find.survivor-full",
            (SCROLL, _) => "map.find.scroll",
            (CORPSE, true) => "map.find.corpse",
            (CORPSE, false) if given => "map.find.corpse-gold",
            (CORPSE, false) => "map.find.corpse-empty",
            _ => "map.find.chest-artifact",
        }
    }

    /// The box: its text through `texts`, naming the artifact or the scroll's spell, and its
    /// pictures: the artifact's (type 8; a scroll's spell's, 9), then the resources' with their
    /// amounts (types 0 to 5), the gold last (type 6; a Sea Chest's beside its artifact type 36,
    /// 0x4A50D4), a Campfire's first (0x4A1161; recorded, `find-pickups`).
    #[must_use]
    pub fn told(&self, texts: &Catalogue) -> Told {
        let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
        let (family, kind) = if self.class == SCROLL {
            ("spell", SPELL)
        } else {
            ("artifact", ARTIFACT)
        };
        let name = (self.item).map_or_else(String::new, |item| named(format!("{family}.{item}")));
        let plain = |key: &str| texts.text(key, &Args::new());
        let around = match (self.class, self.item) {
            (CORPSE, Some(_)) => plain(CORPSE_TEXT),
            (CORPSE, None) => plain(CORPSE_GOLD_TEXT),
            _ => String::new(),
        };
        let args = Args::new().text("item", &name).text("text", &around);
        let text = texts.text(self.key(), &args);
        let mut pictures: Vec<(u32, i32)> = (self.item)
            .map(|item| (kind, i32::from(item)))
            .into_iter()
            .collect();
        for (resource, &amount) in (0..).zip(&self.resources) {
            if amount != 0 {
                let beside = self.class == SEA_CHEST && self.item.is_some();
                pictures.push((if beside { GOLD } else { resource }, amount));
            }
        }
        if self.class == CAMPFIRE {
            pictures.reverse();
        }
        Told { text, pictures }
    }
}

/// What the Scholar taught (`visit_scholar` 0x4A4DC0): its box ADVEVENT 115 with the lesson's
/// picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lesson {
    /// A primary skill raised by one (0 Attack to 3 Knowledge; type 31 on).
    Primary {
        /// The skill.
        skill: u8,
    },
    /// A secondary skill learned or raised, at the level it reached (type 20).
    Secondary {
        /// The skill.
        skill: u16,
        /// Its level: 1 Basic to 3 Expert.
        level: u8,
    },
    /// A spell learned (type 9).
    Spell {
        /// The spell.
        spell: u16,
    },
}

impl Lesson {
    /// The lesson a Scholar's entrance's `word` holds (a recording's fact: its kind in bits 0 to 2,
    /// the primary skill 3 to 5, the secondary 6 to 12, the spell 13 to 22), taken by a hero that
    /// can take it, a secondary skill new to it; none for another kind.
    #[must_use]
    pub fn of(word: u32) -> Option<Self> {
        let bits = |from: u32, width: u32| signed(word, from, width);
        Some(match bits(0, 3) {
            0 => Self::Primary {
                skill: u8::try_from(bits(3, 3)).ok()?,
            },
            1 => Self::Secondary {
                skill: u16::try_from(bits(6, 7)).ok()?,
                level: 1,
            },
            2 => Self::Spell {
                spell: u16::try_from(bits(13, 10)).ok()?,
            },
            _ => return None,
        })
    }

    /// Its box.
    #[must_use]
    pub fn told(&self, texts: &Catalogue) -> Told {
        let picture = match *self {
            Self::Primary { skill } => (*PRIMARY.start() + u32::from(skill), 1),
            Self::Secondary { skill, level } => {
                (SECONDARY, 3 * i32::from(skill) + i32::from(level) + 2)
            }
            Self::Spell { spell } => (SPELL, i32::from(spell)),
        };
        Told {
            text: texts.text("map.find.scholar", &Args::new()),
            pictures: [picture].into(),
        }
    }
}
