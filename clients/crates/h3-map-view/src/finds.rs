//! The finds told (E24 M4 T2a2, *provisional*; `docs/epics/E24-design.md` §5.3): what a visit
//! with nothing to answer shows a human, an OK box (`message_box` 0x4F6570, `h3_ui::message::told`)
//! with its text and up to three pictures. [`picture`] is a picture slot's DEF, frame and caption
//! by its type and subtype (`message_box_picture` 0x4F4EB0, read whole); [`Find`] a find's facts
//! as the viewer knows them and [`Find::told`] its box's text and pictures through the string
//! catalogue (ADVEVENT's records, ARTEVENT's, RANDSIGN's, GENRLTXT's and the names' families);
//! [`town_lost`] and [`days_left`] the turn's two boxes of a player without a town (GENRLTXT 7,
//! ArrayTxt 128 and 129, the player's crest). Part B: a pile's kind 6 ([`Find::found`],
//! `status_resource_set` 0x416060), an artifact's plain pickup, the Magic Well's boxes, and
//! [`rewards`], an event's boxes of up to eight pictures (`grant_rewards` 0x49FA90).
//!
//! *Provisional* (the viewer has no engine): a find's facts are what the viewer knows of the map
//! at the sequence's 0 ([`Find::of`]: the object's class and subclass, its entrance word and its
//! marks from the live part's `[hover]` facts, a sign's text from the map), and the visit's
//! results are not applied but for the find itself ([`Find::visited`]: told again it tells the
//! visited box) and what the panels show ([`Gain`]). What the facts do not hold is taken as a new
//! game's hero has it: a Witch Hut's skill and a Shrine's spell not known unless the live part's
//! contents say so, fewer than eight skills, a Spell Book carried and Wisdom enough, the Learning
//! Stone's experience without the Learning skill ([`FindArt::experience`]); an event's skills
//! each learned, its spells each new, its artifacts each with room in the backpack, its creatures
//! each with a slot.
//!
//! *Not built:* a picture of a town's building (types 22 to 30, `town_building_name`), the
//! finds' results on the kingdom but those the panels show (the experience, the skills and
//! spells, the artifacts: the engine's), a level-up, Pandora's Box (its question: T2b), an
//! event's guards and an event with a text and no reward (`event_fire` 0x4A0ED0 not read past
//! `grant_rewards`).
//!
//! Since E24 M5 T9c1 (design §5.43) the Mercenary Camp's, the Marletto Tower's and the Garden of
//! Revelation's boxes as the Star Axis' ([`Find::Primary`]), the Library of Enlightenment's
//! (admitted, visited, refused by the selected hero's standing: the live part's `[hover]`
//! `standing`) and an Idol of Fortune's (its pictures by the day of the week, the live part's
//! date at 0).
//!
//! A flag raised (E24 M4 T2d1, design §5.6, *provisional*): a mine's and a Lighthouse's visit
//! by a hero not of their owner's team ([`Find::flag_of`]: no guards) tells its box (MINEEVNT's
//! record of the mine's resource with the resource's daily income, ADVEVENT 69), then the object
//! is the visitor's ([`Find::flagged`]: nothing told again). *Not built:* an abandoned mine
//! without guards (its record by the resource or 7 not read: it stays the question's,
//! `crate::asks`), a mine's or a Lighthouse's owner's own visit (the Leave Guards dialog, M5's),
//! the reveal of radius 3 around the entrance (nothing new shows: the step revealed the hero's
//! scouting radius) and the scenario's test after it.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_map::model::Rewards;
use h3_protocol::wire::game::HeroFacts;
use h3_ui::text::{Args, Catalogue};
use serde::Deserialize;

use crate::hover::{Content, Visit};
use crate::live::{FoundStatus, Stack};

pub mod gifts;
pub mod plain;
pub mod spoils;

use gifts::{Gift, Lesson};
use plain::Plain;

/// The pictures' DEFs by type and the finds' numbers (the tables' `[map.finds]`; design §5.3,
/// `message_box_picture` 0x4F4EB0).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindArt {
    /// The resources' (types 0 to 7, 18 and 19: `resour82.def`, the frame the type).
    pub resources: String,
    /// The artifacts' (type 8: `artifact.def`, the frame the artifact).
    pub artifacts: String,
    /// The spells' (type 9: `spellscr.def`, the frame the spell).
    pub spells: String,
    /// The players' crests (type 10: `crest58.def`, the frame the colour).
    pub crests: String,
    /// The luck's (types 11 to 13: `ilck82.def`, frames 4, 3, 2).
    pub luck: String,
    /// The morale's (types 14 to 16: `imrl82.def`, frames 4, 3, 2).
    pub morale: String,
    /// The primary skills', the experience's and the spell points' (types 17, 31 to 35:
    /// `pskill.def`, frames 4, type − 31 and 5).
    pub skills: String,
    /// The secondary skills' (type 20: `secsk82.def`, the frame the subtype).
    pub secondary: String,
    /// The creatures' portraits (type 21: `twcrport.def`, the frame the creature + 2).
    pub creatures: String,
    /// Type 36's (`resource.def`, frame 6).
    pub gold: String,
    /// A town's buildings' (types 22 to 30, the town's faction's: `town_hall_icon_defs` 0x67F578,
    /// the hall's DEFs; the frame the building; E24 M7 T6c3, design-m7 §7.47).
    pub halls: Vec<String>,
    /// The Learning Stone's experience (`visit_learning_stone` 0x4A6330: 1 000 times the hero's
    /// Learning, `hero_learning`; *provisional*: the viewer knows no hero's skills, so 1 000).
    pub experience: i32,
    /// How long a pile's kind 6 is asked for, ms (`status_resource_set` 0x416060: 5 000; E24 M4
    /// T2a2 part B).
    pub found_ms: u32,
    /// An object taken (`visit_resource_pile` 0x4A4BE0, `artifact_pickup_remove` 0x49E170): the
    /// rectangle dissolved (192, 160, 224 × 224: the view's middle seven tiles) and the time of
    /// each of its eight steps (65 ms, `screen_dissolve` 0x602DC0's argument).
    pub dissolve: [i32; 4],
    /// The dissolve's step, ms.
    pub dissolve_ms: u32,
    /// The pickup's sounds (`pickup01` to `pickup07`, `pickup_sound_format`: the game's
    /// `random_between(1, 7)` at 0x4A4D18; the viewer's own choice, [`pickup`]).
    pub pickups: Vec<String>,
    /// A monster's removal's sound (`killfade.82M`: `hero_loss_effect` 0x4ACBB0 with 0; E24 M4
    /// T2b2 part A2, `crate::asks::Fade`).
    pub killfade: String,
    /// The artifacts' primary skills, each `[artifact, attack, defense, power, knowledge]` (the
    /// packs' `primary_skills` effects; an artifact picked up taken as worn): what the hero's
    /// window shows at a pickup's end in the test tooling alone (a situation's find, `Ask::of`,
    /// a record played without a host). Play takes the engine's facts after the pickup instead
    /// (E24 M6 T3a, MCL-Q65: [`Gain::shown`]).
    pub artifact_skills: Vec<[i32; 5]>,
    /// Each resource's mine's daily income, in the resource bar's order (`mine_daily_income`
    /// 0x678288: 2, 1, 2, 1, 1, 1, 1 000; E24 M4 T2d1): a mine's box shows it as its picture's
    /// caption (GENRLTXT 4).
    pub mine_income: [i32; 7],
}

impl FindArt {
    /// The primary skills artifact `artifact` gives (none: not in the table).
    #[must_use]
    pub fn skills_of(&self, artifact: u16) -> [i8; 4] {
        self.artifact_skills
            .iter()
            .find(|row| row[0] == i32::from(artifact))
            .map_or([0; 4], |row| {
                [row[1], row[2], row[3], row[4]].map(|v| i8::try_from(v).unwrap_or(0))
            })
    }
}

/// The pickup's sound of the `n`th object taken (*provisional*, a review item: the game rolls
/// `random_between(1, 7)` at 0x4A4D18; the viewer, with no generator of the game's, takes them in
/// turn from the first, so a run is the same each time). None without sounds.
#[must_use]
pub fn pickup(art: &FindArt, n: usize) -> Option<&str> {
    n.checked_rem(art.pickups.len())
        .and_then(|i| art.pickups.get(i))
        .map(String::as_str)
}

/// A Den of Thieves' box (`visit_object`'s case 97, ADVEVENT 142; E24 M7 T6b4, design-m7
/// §7.44): before the Thieves' Guild's window.
pub const DEN: &str = "map.find.den";

/// An Obelisk's boxes (`visit_object` 0x4A9872; E24 L8, design-last §9.82): the player's first
/// visit's (ADVEVENT 96), before its puzzle map, and a later one's (97).
pub const OBELISK: [&str; 2] = ["map.find.obelisk", "map.find.obelisk-visited"];

/// The string catalogue's keys the finds and the turn's boxes show (`clients/text/keys.toml`);
/// the names are the families `resource`, `artifact`, `artifact-event`, `spell`, `player-colour`,
/// `skill-level`, `secondary-skill`, `primary-skill`, `creature`, `hero`, `sign`'s and (E24 M4
/// T2d1) `mine-event`'s, a mine's box (MINEEVNT's records); since E24 M4 T5b2 a mine's guards
/// beaten (ADVEVENT 85); since E24 M5 T4c the observatories' (ADVEVENT 98, 99); since E24 M5 T6e2
/// a creature bank's win (ADVEVENT 34, 45, the word for creatures; the hints' list words and a
/// quest's count are `crate::hover::contents`' keys); since E24 M5 T9c2 the luck, morale and
/// movement objects' ([`BONUSES`], the Fountain of Fortune's); since E24 M5 T9c3 the Magic
/// Spring's, the Sirens' and the Stables'; since E24 M7 T6b4 a Den of Thieves' ([`DEN`]);
/// since E24 L8 an Obelisk's ([`OBELISK`]).
pub const KEYS: [&str; 98] = [
    "map.find.per-day",
    "map.find.level",
    "map.find.count",
    "map.find.plus",
    "map.find.spell-points",
    "map.find.windmill",
    "map.find.windmill-empty",
    "map.find.stone",
    "map.find.stone-visited",
    "map.find.axis",
    "map.find.axis-visited",
    "map.find.camp",
    "map.find.camp-visited",
    "map.find.marletto",
    "map.find.marletto-visited",
    "map.find.garden",
    "map.find.garden-visited",
    "map.find.library",
    "map.find.library-visited",
    "map.find.library-refused",
    "map.find.arena-visited",
    "map.find.school-visited",
    "map.find.war-visited",
    "map.find.maps-bought",
    "map.find.idol",
    "map.find.idol-visited",
    "map.find.buoy",
    "map.find.buoy-visited",
    "map.find.swan-pond",
    "map.find.swan-pond-visited",
    "map.find.faerie-ring",
    "map.find.faerie-ring-visited",
    "map.find.fortune",
    "map.find.fortune-visited",
    "map.find.youth",
    "map.find.youth-visited",
    "map.find.mermaids",
    "map.find.mermaids-visited",
    "map.find.oasis",
    "map.find.oasis-visited",
    "map.find.rally-flag",
    "map.find.rally-flag-visited",
    "map.find.watering-hole",
    "map.find.watering-hole-visited",
    "map.find.temple",
    "map.find.temple-visited",
    "map.find.witch-hut",
    "map.find.witch-hut-known",
    "map.find.witch-hut-full",
    "map.find.witch-hut-empty",
    "map.find.shrine",
    "map.find.shrine-1",
    "map.find.shrine-2",
    "map.find.shrine-3",
    "map.find.shrine-known",
    "map.find.shrine-no-book",
    "map.find.shrine-wisdom",
    "map.find.pile",
    "map.find.well",
    "map.find.well-again",
    "map.find.well-full",
    "map.find.spring",
    "map.find.spring-emptied",
    "map.find.spring-full",
    "map.find.sirens",
    "map.find.sirens-visited",
    "map.find.sirens-none",
    "map.find.stables-none",
    "map.find.stables",
    "map.find.stables-upgrade",
    "map.find.stables-both",
    "map.find.reward-experience",
    "map.find.reward-mana-lost",
    "map.find.reward-mana",
    "map.find.reward-morale-lost",
    "map.find.reward-morale",
    "map.find.reward-luck-lost",
    "map.find.reward-luck",
    "map.find.reward-treasure-lost",
    "map.find.reward-treasure",
    "map.find.reward-spell",
    "map.find.reward-spells",
    "map.find.reward-creature",
    "map.find.reward-creatures",
    "map.find.lighthouse",
    "map.find.mine-guards",
    "map.find.observatory",
    "map.find.pillar",
    "map.find.deserted",
    "map.find.bank-won",
    "map.find.bank-artifact",
    DEN,
    OBELISK[0],
    OBELISK[1],
    "word.creature",
    "map.turn.town-lost",
    "map.turn.days-left",
    "map.turn.last-day",
];

/// The picture types (`message_box_picture`'s switch): the resources' first and last, the
/// artifact, the spell, the crest, the luck's and the morale's, the experience, the secondary
/// skill, the creature, the town's buildings', the primary skills', the spell points, type 36.
pub(crate) const RESOURCES: core::ops::RangeInclusive<u32> = 0..=6;
/// An artifact's picture (its subtype the artifact: E24 M7 T5c2, the spell book's offer).
pub const ARTIFACT: u32 = 8;
/// A spell's picture (its subtype the spell: E24 M7 T5c2, the guild's boxes).
pub const SPELL: u32 = 9;
/// A player's crest (type 10).
pub const CREST: u32 = 10;
pub(crate) const LUCK: core::ops::RangeInclusive<u32> = 11..=13;
pub(crate) const MORALE: core::ops::RangeInclusive<u32> = 14..=16;
pub(crate) const EXPERIENCE: u32 = 17;
/// A secondary skill's picture (type 20, its subtype three times the skill's number plus its level and
/// 2; the Scholar's box's: E24 M6 T8).
pub const SECONDARY: u32 = 20;
/// A creature's portrait (type 21: `twcrport.def`; the town screen's growth box, E24 M7 T2c2a).
pub const CREATURE: u32 = 21;
/// A town's buildings' types, 22 + the faction (E24 M7 T6c3).
const HALLS: core::ops::RangeInclusive<u32> = 22..=30;
pub(crate) const PRIMARY: core::ops::RangeInclusive<u32> = 31..=34;
pub(crate) const SPELL_POINTS: u32 = 35;
pub(crate) const GOLD: u32 = 36;
/// Good luck, the Idol of Fortune's (type 11).
const GOOD_LUCK: u32 = 11;
/// Bad luck, a Fountain of Fortune's at a value below 1 (type 13, E24 M5 T9c2).
const BAD_LUCK: u32 = 13;
/// Good morale, the Temple's (type 14; twice on the week's seventh day, E24 M5 T9c2).
const GOOD_MORALE: u32 = 14;
/// Attack, the first primary skill's picture (type 31; Defense 32, Spell Power 33, Knowledge 34).
const ATTACK: u32 = 31;
/// The last creature a type 21's caption names (150).
const LAST_CREATURE: i32 = 150;
/// The subtype below which a resource's caption is its amount + 100 000 (−100 000).
const BELOW: i32 = -100_000;

/// A picture as a box shows it (a slot of 0x4F4EB0): its DEF, frame and caption.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The DEF.
    pub def: String,
    /// Its frame of group 0.
    pub frame: u32,
    /// The caption under it (empty: none).
    pub caption: String,
}

/// The picture of `kind` and `subtype` (`message_box_picture` 0x4F4EB0, read whole; design
/// §5.3): its DEF from `art`, its frame and caption through `texts`; since E24 M7 T6c3 a town's
/// building (22 + the faction, the subtype the building: its hall's DEF, its name the caption,
/// `crate::town::hall::name`; design-m7 §7.47); none for a type past 36.
#[must_use]
pub fn picture(art: &FindArt, texts: &Catalogue, kind: u32, subtype: i32) -> Option<Shown> {
    let shown = |def: &str, frame: u32, caption: String| {
        Some(Shown {
            def: String::from(def),
            frame,
            caption,
        })
    };
    let plain = |key: &str| texts.text(key, &Args::new());
    let named = |key: String| texts.known(&key, &Args::new()).unwrap_or_default();
    let frame = u32::try_from(subtype).unwrap_or(0);
    match kind {
        k if RESOURCES.contains(&k) => shown(&art.resources, k, amount(texts, subtype)),
        7 | 18 | 19 => shown(&art.resources, kind, String::new()),
        ARTIFACT => shown(&art.artifacts, frame, named(format!("artifact.{subtype}"))),
        SPELL => shown(&art.spells, frame, named(format!("spell.{subtype}"))),
        CREST => shown(&art.crests, frame, colour(texts, subtype)),
        k if LUCK.contains(&k) => shown(&art.luck, 15 - k, String::new()),
        k if MORALE.contains(&k) => shown(&art.morale, 18 - k, String::new()),
        EXPERIENCE => {
            let caption = match subtype {
                -1 => plain("map.find.level"),
                0 => String::new(),
                n => decimal(texts, n),
            };
            shown(&art.skills, 4, caption)
        }
        SECONDARY => {
            // The level by the subtype mod 3, a space, the skill by the subtype / 3 − 1.
            let level = named(format!("skill-level.{}", subtype.rem_euclid(3)));
            let skill = named(format!("secondary-skill.{}", subtype / 3 - 1));
            shown(&art.secondary, frame, format!("{level} {skill}"))
        }
        CREATURE => {
            let (creature, count) = (subtype & 0xFFFF, subtype >> 16);
            let frame = u32::try_from(creature + 2).unwrap_or(0);
            let caption = if (0..=LAST_CREATURE).contains(&creature) {
                let key = format!("creature.{creature}");
                let name = texts
                    .known(&key, &Args::new().count(if count == 1 { 1 } else { 2 }))
                    .unwrap_or_default();
                if count == 0 {
                    name
                } else {
                    count_name(texts, count, &name)
                }
            } else {
                String::new()
            };
            shown(&art.creatures, frame, caption)
        }
        k if PRIMARY.contains(&k) => {
            let name = named(format!("primary-skill.{}", k - 31));
            let caption = match subtype {
                0 => String::new(),
                // *Provisional* (no recording): the count the low word's.
                n if n >> 16 == 1 => count_name(texts, n & 0xFFFF, &name),
                n => {
                    let args = Args::new()
                        .number("amount", i64::from(n))
                        .text("name", &name);
                    texts.text("map.find.plus", &args)
                }
            };
            shown(&art.skills, k - 31, caption)
        }
        SPELL_POINTS => shown(
            &art.skills,
            5,
            count_name(texts, subtype, &plain("map.find.spell-points")),
        ),
        GOLD => shown(&art.gold, 6, amount(texts, subtype)),
        k if HALLS.contains(&k) => {
            let ((def, _), faction) =
                (art.halls.iter().zip(HALLS).zip(0u8..)).find(|&((_, kind), _)| kind == k)?;
            let building = u8::try_from(subtype).ok()?;
            shown(
                def,
                frame,
                crate::town::hall::name(faction, building, texts),
            )
        }
        _ => None,
    }
}

/// A number by the executable's `%d` (`decimal_format` 0x660A1C: the resource bar's key).
fn decimal(texts: &Catalogue, n: i32) -> String {
    texts.text(
        "map.resources.amount",
        &Args::new().number("amount", i64::from(n)),
    )
}

/// A resource's caption (types 0 to 6 and 36): above 0 the amount, 0 none, below −100 000 the
/// subtype + 100 000, else GENRLTXT 4 (a mine's "%d/day") with its negation.
fn amount(texts: &Catalogue, subtype: i32) -> String {
    match subtype {
        0 => String::new(),
        n if n > 0 => decimal(texts, n),
        n if n < BELOW => decimal(texts, n - BELOW),
        n => texts.text(
            "map.find.per-day",
            &Args::new().number("amount", -i64::from(n)),
        ),
    }
}

/// `count_name_format` 0x6778A4 ("%d %s") with `count` and `name`.
fn count_name(texts: &Catalogue, count: i32, name: &str) -> String {
    let args = Args::new()
        .number("amount", i64::from(count))
        .text("name", name);
    texts.text("map.find.count", &args)
}

/// The colour `colour`'s name (`player_colour_names` 0x6A7DF8: PlColors.txt's, its first letter
/// upper-cased as recorded, `turn-no-town`'s "Red"); none past the eight.
pub(crate) fn colour(texts: &Catalogue, colour: i32) -> String {
    let name = texts
        .known(&format!("player-colour.{colour}"), &Args::new())
        .unwrap_or_default();
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        let mut out = String::from(first.to_ascii_uppercase());
        out.push_str(chars.as_str());
        out
    })
}

/// A Shrine's refusal (`visit_shrine` 0x4A5610): the text appended, no picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The hero knows the spell (ADVEVENT 174).
    Known,
    /// No Spell Book (ADVEVENT 131).
    NoBook,
    /// The spell's level above the hero's Wisdom + 2 (ADVEVENT 130).
    Wisdom,
}

/// Where a visit's handler shows both lists and the whole screen itself (E24 M5's follow-up,
/// design §5.55: `hero_list_update` with −1, 1, 1, every item of the dialog drawn, the chat's
/// edit 38 over the status bar among them, so the hint hidden), besides `visit_and_update`
/// 0x4AAAA0's redraws after every human's visit, which draw both lists and show neither
/// ([`Find::lists`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lists {
    /// Nowhere: the lists drawn after the visit and not shown (`hero_list_update` and
    /// `town_list_update` with −1, 1, 0).
    Kept,
    /// Before its first box (the Stables' movement).
    Before,
    /// After its last box (a movement object's, a spring's or a well's).
    After,
}

/// A find's facts as the viewer knows them (design §5.3's table; *provisional*: [`Find::of`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Find {
    /// A Windmill (112): its resource and amount (`visit_windmill` 0x4A7FC0: the entrance word's
    /// bits 0 to 3, signed, and 13 to 16); an amount of 0 is empty.
    Windmill {
        /// The resource.
        resource: i32,
        /// The amount.
        amount: i32,
    },
    /// A Learning Stone (100), visited by the hero or not.
    Stone {
        /// Visited.
        visited: bool,
    },
    /// A primary-skill object (E24 M5 T9c1, design §5.43: `visit_marletto_tower` 0x4A2050, the
    /// Garden's, the Mercenary Camp's and the Star Axis' the same code with their fields): its
    /// skill (0 Attack, the Mercenary Camp's; 1 Defense, the Marletto Tower's; 2 Spell Power, the
    /// Star Axis'; 3 Knowledge, the Garden of Revelation's: [`PRIMARY_CLASSES`]), visited by the
    /// hero or not.
    Primary {
        /// The skill.
        skill: u8,
        /// Visited.
        visited: bool,
    },
    /// The Library of Enlightenment (41, E24 M5 T9c1: `visit_library_of_enlightenment`
    /// 0x4A3280): visited by the hero (tested first), else refused (its level plus twice its
    /// Diplomacy's below [`LIBRARY_STANDING`], 0x4A32E5) or admitted.
    Library {
        /// Visited.
        visited: bool,
        /// Refused.
        refused: bool,
    },
    /// An object that asks its once-per-hero question, visited by the hero already (E24 L5, design
    /// §9.51, MCL-Q42 (a)): the Arena (4: `visit_arena` 0x49E7D0, ADVEVENT 1), a School of Magic
    /// (47: 0x4A33E0, 72) or of War (107: 0x4A7A40, 159), the Tree of Knowledge (102: 0x4A6710,
    /// 147): its box alone, an OK's without a picture, before every other test of the visit.
    Asked {
        /// The box's key ([`Find::asked`]).
        key: &'static str,
    },
    /// An Idol of Fortune (38, E24 M5 T9c1: `visit_idol_of_fortune` 0x4A12F0): visited (its luck's
    /// or its morale's mark held), else what it gives by the day of the week: its luck on odd
    /// days, its morale on even ones, both on the seventh ([`Find::on_day`]).
    Idol {
        /// Visited.
        visited: bool,
        /// It gives luck.
        luck: bool,
        /// It gives morale.
        morale: bool,
    },
    /// A Temple (96), visited by the hero or not; on the week's seventh day ([`Find::on_day`]: its
    /// morale +2, two morale pictures, `visit_temple` 0x4A626A; E24 M5 T9c2) or another.
    Temple {
        /// Visited.
        visited: bool,
        /// The week's seventh day.
        seventh: bool,
    },
    /// A luck, morale or movement object of `class` ([`BONUSES`]: the Buoy, the Swan Pond, the
    /// Faerie Ring, the Fountain of Youth, the Mermaids, the Oasis, the Rally Flag, the Watering
    /// Hole; E24 M5 T9c2, design §5.44: `visit_object`'s cases 11, 14, 28 and 52 inline,
    /// `visit_fountain_of_youth` 0x4A25F0, `visit_oasis` 0x4A3CA0, `visit_rally_flag` 0x4A44C0,
    /// `visit_watering_hole` 0x4A7EA0), visited (its mark held) or not.
    Bonus {
        /// The class.
        class: u32,
        /// Visited.
        visited: bool,
    },
    /// A Fountain of Fortune (30, E24 M5 T9c2: `visit_fountain_of_fortune` 0x4A2480): visited (one
    /// of its four marks held), else the luck it gives (its entrance word's bits 13 to 16, signed:
    /// the load's draw and each week's), its picture the good luck's above 0, else the bad
    /// luck's (0x4A24CF).
    Fortune {
        /// Visited.
        visited: bool,
        /// The luck.
        luck: i8,
    },
    /// A Magic Spring (48, E24 M5 T9c3, design §5.45: `visit_magic_spring` 0x4A3590): its
    /// entrance emptied this week (the entrance word's bit 6 clear, tested first: ADVEVENT 75),
    /// else the hero's spell points at twice their maximum or above (76), else doubled (74: the
    /// points it gives, [`Find::spell_points`]); no picture in any.
    Spring {
        /// The entrance emptied.
        emptied: bool,
        /// The hero's spell points at twice their maximum or above.
        full: bool,
        /// The spell points it gives: twice the maximum less the hero's.
        mana: i32,
    },
    /// The Sirens (92, E24 M5 T9c3: `visit_sirens` 0x4A5980): visited (the hero's mark held,
    /// tested first: ADVEVENT 133), else the experience the creatures drowned give (132 with
    /// it; 0: none lost, 134; [`Find::army`]), its slots that lost as they are after; no
    /// picture in any.
    Sirens {
        /// Visited.
        visited: bool,
        /// The experience.
        experience: i32,
        /// The slots that lost, each as it is after the visit.
        army: [Option<Stack>; 7],
    },
    /// The Stables (94, E24 M5 T9c3: `visit_stables` 0x4A60A0): the movement given (no week
    /// mark held) and the Cavaliers upgraded to Champions (a Cavalier slot, at every visit),
    /// each slot upgraded as it is after; ADVEVENT 136 neither, 137 the movement, 138 the
    /// upgrade, 139 both, the last two with the Champions' picture.
    Stables {
        /// The movement given.
        moves: bool,
        /// The Cavaliers upgraded.
        upgrades: bool,
        /// The slots upgraded, each as it is after the visit.
        army: [Option<Stack>; 7],
    },
    /// A Witch Hut (113): its skill (`visit_witch_hut` 0x4A8080: the word's bits 13 to 19,
    /// signed; none for −1), whether the hero has it (ADVEVENT 172, 0x4A814F) and whether it has
    /// eight skills (173, 0x4A8183).
    WitchHut {
        /// The skill.
        skill: Option<u8>,
        /// The hero has it.
        known: bool,
        /// The hero has eight skills (*provisional*: the facts do not tell, so never).
        full: bool,
    },
    /// A Shrine (88 to 90): its level (1 to 3, `visit_object`'s text by the class), its spell
    /// (`visit_shrine` 0x4A5610: the word's bits 13 to 22, signed) and the hero's refusal.
    Shrine {
        /// The level.
        level: u8,
        /// The spell.
        spell: u16,
        /// The refusal, none: learned.
        refusal: Option<Refusal>,
    },
    /// A sign (91): the map's text, none for the default (`sign_default_texts` 0x696C74, RANDSIGN's
    /// record by its column mod 25: 0x4AA056).
    Sign {
        /// The map's text.
        text: Option<String>,
        /// Its column.
        column: i32,
    },
    /// A resource pile (79, E24 M4 T2a2 part B): its resource (the subclass) and the amount the
    /// visit gives (`visit_resource_pile` 0x4A4BE0: the entrance word, gold's times 100). No box:
    /// kind 6 ([`Find::found`]), then taken off the map.
    Pile {
        /// The resource.
        resource: i32,
        /// The amount.
        amount: i32,
    },
    /// An artifact's plain pickup (5, `visit_artifact` 0x49F7E0's case 0: no guards, no
    /// message): the artifact (the subclass), its box, then taken off the map.
    Artifact {
        /// The artifact.
        artifact: u16,
    },
    /// A Magic Well (49, `visit_magic_well` 0x4A3730; the bonuses' survey §10.2): the hero's day
    /// mark (78), else its spell points at their maximum (79) or below (77), each alone.
    Well {
        /// The hero drank today.
        visited: bool,
        /// The hero's spell points at their maximum or above.
        full: bool,
        /// The spell points it gives: the maximum less the hero's (E24 L1).
        mana: i32,
    },
    /// A mine (53, E24 M4 T2d1, design §5.6: `visit_mine` 0x4A39A0) not of the visitor's team
    /// and without guards: its resource (its record's +1, the live part's contents), told by
    /// MINEEVNT's record of it with the resource's picture at minus its daily income; then the
    /// visitor's (`set_mine_owner` 0x4C66E0).
    Mine {
        /// The resource (0 to 6).
        resource: u8,
    },
    /// A Lighthouse (42, E24 M4 T2d1: `visit_object`'s case 42, 0x4A9479) not of the visitor's
    /// team: ADVEVENT 69 without a picture; then the visitor's.
    Lighthouse,
    /// The Redwood Observatory (58) or the Pillar of Fire (60) (E24 M5 T4c, design §5.29: play's,
    /// from the record's `TilesRevealed`; `visit_object`'s cases 0x4A9992 and 0x4A9A12): ADVEVENT
    /// 98 or 99 without a picture, at every visit, then the tiles of radius 20 revealed
    /// (`reveal_disk` at 0x4A9AC6: once its box closed, E24 M8, design-m8 §8.62).
    Observatory {
        /// The Pillar of Fire's (60).
        fire: bool,
    },
    /// A Refugee Camp (78) with no creature left (E24 M6 T8, R1-4, design-m6 §6.53: play's and a
    /// record's, from its `ObjectEmpty`; `visit_refugee_camp` 0x4A4600): ADVEVENT 44 with the
    /// object's name, no picture.
    Deserted,
    /// What an object of [`gifts::CLASSES`] gave, or that it held nothing (E24 L1).
    Gift(Gift),
    /// What a Scholar taught (E24 L1).
    Lesson(Lesson),
    /// An artifact or a Spell Scroll a full backpack leaves where it is (E24 L1:
    /// [`gifts::BACKPACK`]).
    Backpack,
    /// A box of its text alone (E24 L1: [`plain`]).
    Plain(Plain),
}

/// What a find's visit changes that the panels show (E24 M4 T2a2, *provisional*: the engine's
/// in time; recorded at the box's close, `find-windmill`'s resource bar, `find-axis`'s and
/// `find-temple`'s status window, `find-event`'s; a pile's at once, `find-pile`'s): the
/// resources the kingdom gains, the hero's primary skills' gains, its morale's on another day and
/// on the week's seventh, its luck's, its spell points' and the creatures joining it; since E24 M4
/// T2c the experience it gains, which no panel shows but whose levels' dialogs follow the visit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gain {
    /// The resources, in the resource bar's order.
    pub resources: [i32; 7],
    /// Attack, defense, power and knowledge.
    pub skills: [i8; 4],
    /// The morale on the week's first six days and on its seventh (`visit_temple` 0x4A6200).
    pub morale: [i8; 2],
    /// The luck.
    pub luck: i8,
    /// The spell points.
    pub mana: i32,
    /// The creatures joining the hero's army (each the slot of its kind, else the first empty
    /// one; *provisional*: one without room is dropped, `army_dialog_with` not built); since E24
    /// M5 T4c ([`Gain::slotted`]) the slots as the record tells them.
    pub army: [Option<Stack>; 7],
    /// The experience (E24 M4 T2c, design §5.5: the levels it reaches, `hero_level_up` 0x4DA720,
    /// each its dialog after the visit's boxes).
    pub experience: i32,
    /// [`Gain::army`] is by slot, each stack the one its slot holds now (E24 M5 T4c, design §5.29,
    /// *provisional*: play's, the record's `StackChanged`); else each a stack joining by the
    /// client's rule.
    pub slotted: bool,
    /// With [`Gain::slotted`], the slots told emptied, a bit each from slot 0 (E24 M6 T1c2: the
    /// record's `StackChanged` with no stack; play's army dialog's moves, the hero's army as the
    /// engine projects it after its close).
    pub emptied: u8,
    /// Play's (E24 M6 T3a, MCL-Q65; *provisional*): the hero's primary skills, morale and luck as
    /// the engine's facts give them after the reply that told this gain (the seat's `HeroFacts`,
    /// since E24 M8 T3c its `GameFacts`), which the status window takes in
    /// place of its own sums once the reply's gains and level-ups are shown
    /// (`crate::timeline::Loop`); none: a record's or a recording's, whose sums stand.
    pub shown: Option<HeroShown>,
}

/// A hero's primary skills, morale and luck as its status window draws them (E24 M6 T3a,
/// MCL-Q65): play's, from the engine's facts ([`HeroShown::of`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeroShown {
    /// Attack, defense, power and knowledge.
    pub skills: [i8; 4],
    /// The morale, −3 to 3.
    pub morale: i8,
    /// The luck, −3 to 3.
    pub luck: i8,
}

impl HeroShown {
    /// The window's of a hero's facts (`HeroFacts`: its primary skills with its artifacts', its
    /// own morale and luck unclamped): the skills as stored (a byte past 127 held there), the
    /// morale and luck held to −3..3 as the status window and the hero screen draw them
    /// (`H3Hero::GetMoraleBonus` 0x4E39B0, `GetLuckBonus` 0x4E36C0's clamp).
    #[must_use]
    pub fn of(facts: &HeroFacts) -> Self {
        Self {
            skills: facts.primary.map(|v| i8::try_from(v).unwrap_or(i8::MAX)),
            morale: facts.morale.clamp(-3, 3),
            luck: facts.luck.clamp(-3, 3),
        }
    }
}

/// A box's text and pictures (type and subtype each).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The text.
    pub text: String,
    /// The pictures, in order.
    pub pictures: Vec<(u32, i32)>,
}

/// The classes a find told is (an artifact, a Magic Well, a Star Axis, a resource pile, a
/// Shrine's three, a sign, the Temple, the Learning Stone, a Windmill, a Witch Hut; since E24 M5
/// T9c1 the Marletto Tower, the Garden of Revelation, the Idol of Fortune, the Library of
/// Enlightenment and the Mercenary Camp; since T9c2 the luck, morale and movement objects,
/// [`BONUSES`] and the Fountain of Fortune; since T9c3 the Magic Spring, the Sirens and the
/// Stables; since E24 L1 [`gifts::CLASSES`], the Scholar, a Prison, a one-way monolith's exit
/// and a Subterranean Gate without a pair).
pub const CLASSES: [u32; 44] = [
    5, 11, 12, 14, 22, 23, 28, 29, 30, 31, 32, 38, 39, 41, 44, 48, 49, 51, 52, 55, 56, 61, 62, 64,
    79, 81, 82, 86, 88, 89, 90, 91, 92, 93, 94, 96, 100, 101, 103, 105, 109, 110, 112, 113,
];

/// The heroes a player has on the map at most (`visit_prison` 0x4A3F70).
const MOST_HEROES: usize = 8;

/// A luck, morale or movement object's box ([`Find::Bonus`], E24 M5 T9c2, design §5.44): its
/// class, its box's key and its visited box's (ADVEVENT's), and the morale and luck its visit
/// gives (the handlers' adds: the panels' [`Gain`]; its points the timeline's). The box shows
/// the morale's picture (14) when it gives morale, then the luck's (11) when it gives luck (the
/// Rally Flag's two: 0x4A452C), each subtype 0; the visited box none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BonusObject {
    /// The class.
    pub class: u32,
    /// The box's key.
    pub key: &'static str,
    /// The visited box's key.
    pub visited: &'static str,
    /// The morale it gives.
    pub morale: i8,
    /// The luck it gives.
    pub luck: i8,
}

/// The luck, morale and movement objects ([`Find::Bonus`], E24 M5 T9c2), by class: the Buoy
/// (ADVEVENT 21, 22), the Swan Pond (29, 30: luck +2, the points left 0), the Faerie Ring (49,
/// 50), the Fountain of Youth (57, 58: +400 points), the Mermaids (83, 82), the Oasis (95, 94:
/// +800 points), the Rally Flag (111, 110: +400 points), the Watering Hole (166, 167: +400
/// points), each `(class, box, visited box, morale, luck)` ([`BonusObject`]). The Fountain of
/// Fortune is [`Find::Fortune`]; the Temple and the Idol their own.
pub const BONUSES: [(u32, &str, &str, i8, i8); 8] = [
    (11, "map.find.buoy", "map.find.buoy-visited", 1, 0),
    (14, "map.find.swan-pond", "map.find.swan-pond-visited", 0, 2),
    (
        28,
        "map.find.faerie-ring",
        "map.find.faerie-ring-visited",
        0,
        1,
    ),
    (31, "map.find.youth", "map.find.youth-visited", 1, 0),
    (52, "map.find.mermaids", "map.find.mermaids-visited", 0, 1),
    (56, "map.find.oasis", "map.find.oasis-visited", 1, 0),
    (
        64,
        "map.find.rally-flag",
        "map.find.rally-flag-visited",
        1,
        1,
    ),
    (
        110,
        "map.find.watering-hole",
        "map.find.watering-hole-visited",
        1,
        0,
    ),
];

/// The Fountain of Fortune's class (30, E24 M5 T9c2).
const FORTUNE: u32 = 30;

/// The Magic Spring's, the Sirens' and the Stables' classes (48, 92, 94; E24 M5 T9c3).
const SPRING: u32 = 48;
const SIRENS: u32 = 92;
const STABLES: u32 = 94;
/// A Magic Spring's entrance holds water this week: its word's bit 6 (`setup_magic_spring`
/// 0x4C17C9 sets it, `visit_magic_spring` 0x4A36FD clears it).
const SPRING_FULL: u32 = 1 << 6;
/// The Cavalier and the Champion (10, 11): the Stables' upgrade (`army_replace_type(10, 11)` at
/// 0x4A6101), the Champions' picture its boxes show (type 21, subtype 11).
const CAVALIER: u16 = 10;
const CHAMPION: u16 = 11;
/// The Sirens' share kept, the double nearest 0.7 (0x63E688, `sirens_losses` 0x527EC0): its
/// mantissa with its leading bit, the value this times 2^−53.
const SIRENS_KEEP: u128 = 0x16_6666_6666_6666;

/// The primary-skill objects' classes by their skill (E24 M5 T9c1, [`Find::Primary`]): the
/// Mercenary Camp (51), the Marletto Tower (23), the Star Axis (61), the Garden of Revelation
/// (32).
pub const PRIMARY_CLASSES: [u32; 4] = [51, 23, 61, 32];

/// The primary-skill objects' boxes by their skill, given and visited (ADVEVENT 80 and 81, 39
/// and 40, 100 and 101, 59 and 60).
const PRIMARY_KEYS: [(&str, &str); 4] = [
    ("map.find.camp", "map.find.camp-visited"),
    ("map.find.marletto", "map.find.marletto-visited"),
    ("map.find.axis", "map.find.axis-visited"),
    ("map.find.garden", "map.find.garden-visited"),
];

/// The Library of Enlightenment's admission: a hero's level plus twice its Diplomacy's level
/// from this (`visit_library_of_enlightenment` 0x4A32E5's `cmp eax, 0xa`).
pub const LIBRARY_STANDING: i32 = 10;

/// The Library of Enlightenment's class (41).
const LIBRARY: u32 = 41;
/// The Idol of Fortune's class (38).
const IDOL: u32 = 38;

/// An event's class (26): told by [`rewards`].
pub const EVENT: u32 = 26;

/// The classes whose visit raises the visitor's flag and tells it (E24 M4 T2d1, design §5.6:
/// [`Find::flag_of`]): a Lighthouse, a mine.
pub const FLAGS: [u32; 2] = [LIGHTHOUSE, MINE];
const LIGHTHOUSE: u32 = 42;
const MINE: u32 = 53;

/// The abandoned mine's subclass (7).
const ABANDONED: u32 = 7;

/// Gold, the resource a pile's word gives in hundreds (6).
const GOLD_PILE: i32 = 6;

/// `width` bits of `word` from bit `from`, signed.
fn signed(word: u32, from: u32, width: u32) -> i32 {
    let bits = i32::try_from((word >> from) & ((1 << width) - 1)).unwrap_or(0);
    let top = 1 << (width - 1);
    if bits & top == 0 {
        bits
    } else {
        bits - 2 * top
    }
}

impl Find {
    /// The visited box of an object of `class` that asks its once-per-hero question
    /// ([`Find::Asked`]); none for another class.
    #[must_use]
    pub const fn asked(class: u32) -> Option<Self> {
        let key = match class {
            4 => "map.find.arena-visited",
            13 => "map.find.maps-bought",
            47 => "map.find.school-visited",
            102 => "map.ask.tree-visited",
            107 => "map.find.war-visited",
            _ => return None,
        };
        Some(Self::Asked { key })
    }

    /// The find of an object of `class` and `subclass` (*provisional*: the viewer's facts at the
    /// sequence's 0): its entrance `word` (the live part's `[hover]` words: a Windmill's resource,
    /// a Witch Hut's skill, a Shrine's spell, a pile's amount), the hero's mark `visit` (a Stone's,
    /// an Axis's, a Temple's, a Well's), the `content` known (a Witch Hut's skill or a Shrine's
    /// spell the selected hero has), a sign's map `text` (empty: none) and its `column`. None for
    /// another class, or a word the find needs and the facts do not give. A Well's hero is below
    /// its maximum ([`Find::full`] says otherwise); since E24 M5 T9c1 an Idol of Fortune's day the
    /// week's first ([`Find::on_day`] says otherwise) and the Library's hero admitted
    /// ([`Find::standing`] says otherwise); since E24 M5 T9c2 a Temple's day too, a Fountain of
    /// Fortune's luck its word's; since E24 M5 T9c3 a Magic Spring's entrance emptied by its
    /// word, its hero below its maximum ([`Find::spell_points`] says otherwise), the Sirens'
    /// and the Stables' hero with no creature ([`Find::army`] says otherwise).
    #[must_use]
    pub fn of(
        [class, subclass]: [u32; 2],
        word: Option<u32>,
        visit: Option<Visit>,
        content: Option<&Content>,
        (text, column): (Option<&str>, i32),
    ) -> Option<Self> {
        let visited = visit.and_then(|v| v.visited) == Some(true);
        // A Tree's mark is told with its price ([`Content::Tree`]).
        let tree = matches!(
            content,
            Some(Content::Tree {
                visited: Some(true),
                ..
            })
        );
        if let Some(asked) = Self::asked(class).filter(|_| visited || tree) {
            return Some(asked);
        }
        if let Some(skill) = Self::primary(class) {
            return Some(Self::Primary { skill, visited });
        }
        if Self::bonus(class).is_some() {
            return Some(Self::Bonus { class, visited });
        }
        Some(match class {
            112 => {
                let word = word?;
                Self::Windmill {
                    resource: signed(word, 0, 4),
                    amount: i32::try_from((word >> 13) & 0xF).unwrap_or(0),
                }
            }
            100 => Self::Stone { visited },
            96 => Self::Temple {
                visited,
                seventh: false,
            },
            FORTUNE => Self::Fortune {
                visited,
                luck: i8::try_from(signed(word?, 13, 4)).unwrap_or(0),
            },
            LIBRARY => Self::Library {
                visited,
                refused: false,
            },
            IDOL => Self::Idol {
                visited,
                luck: true,
                morale: false,
            },
            113 => {
                let skill = u8::try_from(signed(word?, 13, 7)).ok();
                let known = match content {
                    Some(Content::WitchHut {
                        skill: Some((s, has)),
                        ..
                    }) => Some(*s) == skill && *has,
                    _ => false,
                };
                Self::WitchHut {
                    skill,
                    known,
                    full: false,
                }
            }
            88..=90 => {
                let spell = u16::try_from(signed(word?, 13, 10)).ok()?;
                let known = matches!(
                    content,
                    Some(Content::Shrine { spell: Some((s, true)), .. }) if *s == spell
                );
                Self::Shrine {
                    level: u8::try_from(class - 87).unwrap_or(1),
                    spell,
                    refusal: known.then_some(Refusal::Known),
                }
            }
            91 => Self::Sign {
                text: text.filter(|t| !t.is_empty()).map(String::from),
                column,
            },
            79 => {
                let resource = i32::try_from(subclass).ok()?;
                let word = i32::try_from(word?).ok()?;
                let amount = if resource == GOLD_PILE {
                    word.saturating_mul(100)
                } else {
                    word
                };
                Self::Pile { resource, amount }
            }
            5 => Self::Artifact {
                artifact: u16::try_from(subclass).ok()?,
            },
            49 => Self::Well {
                visited,
                full: false,
                mana: 0,
            },
            // E24 M5 T9c3: each entrance its own word (`setup_magic_spring` 0x4C17C9).
            SPRING => Self::Spring {
                emptied: word? & SPRING_FULL == 0,
                full: false,
                mana: 0,
            },
            SIRENS => Self::Sirens {
                visited,
                experience: 0,
                army: [None; 7],
            },
            // The week mark tested (0x4A60B0), then the army at every visit.
            STABLES => Self::Stables {
                moves: !visited,
                upgrades: false,
                army: [None; 7],
            },
            gifts::SCHOLAR => Self::Lesson(Lesson::of(word?)?),
            // A hero with room for its prisoner ([`Find::crowded`] says otherwise).
            plain::PRISON => Self::Plain(Plain::Freed),
            plain::EXIT => Self::Plain(Plain::Exit),
            // One with a pair leaps: a recording's `[[leap]]` ([`crate::timeline::Took`]).
            plain::GATE => Self::Plain(Plain::Gate),
            _ => Self::Gift(Gift::of(class, word?)?),
        })
    }

    /// The find of an object of `class` and `subclass` whose visit raises the visitor's flag (E24
    /// M4 T2d1, design §5.6; [`FLAGS`]), its owner `ours` when of the visitor's team: a mine of
    /// the live part's `content` without guards (`visit_mine` 0x4A39A0), a Lighthouse. None for
    /// another class, an owner of the visitor's team (nothing told: the Leave Guards dialog of a
    /// human's own mine is M5's), a mine with guards (its question: `crate::asks`) or without
    /// its contents, and (*provisional*, not read) an abandoned mine's.
    #[must_use]
    pub fn flag_of(
        [class, subclass]: [u32; 2],
        content: Option<&Content>,
        ours: bool,
    ) -> Option<Self> {
        if ours {
            return None;
        }
        match (class, content) {
            (LIGHTHOUSE, _) => Some(Self::Lighthouse),
            (MINE, Some(Content::Mine { resource, guards }))
                if guards.is_empty() && subclass != ABANDONED =>
            {
                Some(Self::Mine {
                    resource: *resource,
                })
            }
            _ => None,
        }
    }

    /// Whether the visit makes the object the visitor's (E24 M4 T2d1: a mine, a Lighthouse):
    /// nothing is told at a later visit.
    #[must_use]
    pub const fn flagged(&self) -> bool {
        matches!(self, Self::Mine { .. } | Self::Lighthouse)
    }

    /// The skill of a primary-skill object of `class` (E24 M5 T9c1, [`PRIMARY_CLASSES`]); none for
    /// another class.
    #[must_use]
    pub fn primary(class: u32) -> Option<u8> {
        PRIMARY_CLASSES
            .iter()
            .position(|&c| c == class)
            .and_then(|skill| u8::try_from(skill).ok())
    }

    /// The luck, morale or movement object of `class` (E24 M5 T9c2, [`BONUSES`]); none for
    /// another class.
    #[must_use]
    pub fn bonus(class: u32) -> Option<BonusObject> {
        BONUSES
            .iter()
            .find(|b| b.0 == class)
            .map(|&(class, key, visited, morale, luck)| BonusObject {
                class,
                key,
                visited,
                morale,
                luck,
            })
    }

    /// An Idol of Fortune's find on the week's `day` (1 to 7, the game's +0x1F63E; E24 M5 T9c1):
    /// its luck on odd days, its morale on even ones, both on the seventh (0x4A131C, 0x4A1382);
    /// since E24 M5 T9c2 a Temple's on the seventh day or another; any other find as it is.
    #[must_use]
    pub fn on_day(self, day: u16) -> Self {
        match self {
            Self::Idol { visited, .. } => Self::Idol {
                visited,
                luck: day == 7 || day % 2 == 1,
                morale: day == 7 || day.is_multiple_of(2),
            },
            Self::Temple { visited, .. } => Self::Temple {
                visited,
                seventh: day == 7,
            },
            other => other,
        }
    }

    /// The Library of Enlightenment's find for a hero whose level plus twice its Diplomacy's
    /// level is `standing` (E24 M5 T9c1: the live part's `[hover]` facts; none known, admitted):
    /// refused below [`LIBRARY_STANDING`]; any other find as it is.
    #[must_use]
    pub fn standing(self, standing: Option<i32>) -> Self {
        match self {
            Self::Library { visited, .. } => Self::Library {
                visited,
                refused: standing.is_some_and(|s| s < LIBRARY_STANDING),
            },
            other => other,
        }
    }

    /// A Magic Spring's find for a hero whose spell points and maximum are `held` (E24 M5 T9c3:
    /// the live part's, the maximum [`max_mana`]'s; none known: below it): at twice the maximum
    /// or above full (`visit_magic_spring` 0x4A3690's `jl`), else the points that bring them
    /// there; any other find as it is.
    #[must_use]
    pub fn spell_points(self, held: Option<(i32, i32)>) -> Self {
        match (self, held) {
            (Self::Spring { emptied, .. }, Some((mana, most))) => {
                let twice = most.saturating_mul(2);
                Self::Spring {
                    emptied,
                    full: mana >= twice,
                    mana: twice.saturating_sub(mana).max(0),
                }
            }
            // A Magic Well's (`visit_magic_well` 0x4A3730): at the maximum or above full, else the
            // points that bring them there (E24 L1).
            (Self::Well { visited, .. }, Some((mana, most))) => Self::Well {
                visited,
                full: mana >= most,
                mana: most.saturating_sub(mana).max(0),
            },
            (other, _) => other,
        }
    }

    /// A Shrine's or a Witch Hut's find that refuses the hero as the live part's `[hover]` facts tell
    /// (E24 L1, [`crate::hover::Facts::refused`]: 1 no Spell Book worn, 2 a spell above its Wisdom, 3
    /// eight skills known); none told, and any other find, as it is.
    #[must_use]
    pub fn refused(self, reason: Option<u8>) -> Self {
        match (self, reason) {
            (Self::Shrine { level, spell, .. }, Some(reason @ (1 | 2))) => Self::Shrine {
                level,
                spell,
                refusal: Some(if reason == 1 {
                    Refusal::NoBook
                } else {
                    Refusal::Wisdom
                }),
            },
            (Self::WitchHut { skill, known, .. }, Some(3)) => Self::WitchHut {
                skill,
                known,
                full: true,
            },
            (find, _) => find,
        }
    }

    /// A Prison's find of a kingdom of `heroes` heroes on the map (E24 L1; `visit_prison` 0x4A3F70:
    /// eight or more, the prisoner stays); any other find as it is.
    #[must_use]
    pub fn crowded(self, heroes: usize) -> Self {
        match self {
            Self::Plain(Plain::Freed) if heroes >= MOST_HEROES => Self::Plain(Plain::Crowded),
            find => find,
        }
    }

    /// The find of a hero whose backpack is `full` (E24 L1; `hero_backpack_count` 0x4D90C0 at 64 or
    /// more, tested first by each handler): an artifact and a Spell Scroll left where they are
    /// ([`Find::Backpack`]), a [`Gift`]'s artifact turned as its handler turns it
    /// ([`Gift::full`]); any other find as it is.
    #[must_use]
    pub fn backpack(self, full: bool) -> Self {
        match self {
            Self::Artifact { .. } if full => Self::Backpack,
            Self::Gift(gift) if full && gift.class == gifts::SCROLL => Self::Backpack,
            Self::Gift(gift) if full => Self::Gift(gift.full()),
            find => find,
        }
    }

    /// The Sirens' or the Stables' find for a hero whose army is `army` (E24 M5 T9c3: the live
    /// part's status window), each creature's hit points `health`'s by its number: the Sirens'
    /// slots of more than one creature each keeping [`sirens_keep`], the experience the lost
    /// creatures' hit points summed (`sirens_losses` 0x527EC0; *provisional*: times the hero's
    /// Learning, which the viewer does not know, so 1; the sum's f32 exact below 2^24); the
    /// Stables' Cavalier slots made Champions (`army_count_type`, `army_replace_type` at
    /// 0x4A60F2). A visited Sirens and any other find as it is.
    #[must_use]
    pub fn army(self, army: &[Option<Stack>; 7], health: &[i32]) -> Self {
        match self {
            Self::Sirens { visited: false, .. } => {
                let mut after = [None; 7];
                let mut experience = 0_i32;
                for (now, stack) in after.iter_mut().zip(army) {
                    let Some(stack) = stack.filter(|s| s.count > 1) else {
                        continue;
                    };
                    // More than one keeps fewer (trunc(0.7 × count) < count).
                    let kept = sirens_keep(stack.count);
                    let lost = stack.count.saturating_sub(kept);
                    let hit_points = health
                        .get(usize::from(stack.creature))
                        .copied()
                        .unwrap_or(0);
                    experience = experience.saturating_add(lost.saturating_mul(hit_points));
                    *now = Some(Stack {
                        creature: stack.creature,
                        count: kept,
                    });
                }
                Self::Sirens {
                    visited: false,
                    experience,
                    army: after,
                }
            }
            Self::Stables { moves, .. } => {
                let mut after = [None; 7];
                for (now, stack) in after.iter_mut().zip(army) {
                    if let Some(stack) = stack.filter(|s| s.creature == CAVALIER && s.count > 0) {
                        *now = Some(Stack {
                            creature: CHAMPION,
                            count: stack.count,
                        });
                    }
                }
                Self::Stables {
                    moves,
                    upgrades: after.iter().any(Option::is_some),
                    army: after,
                }
            }
            other => other,
        }
    }

    /// The find as its visit leaves it (*provisional*, the engine's in time): a Windmill emptied,
    /// the marks set, the skill and the spell known, a Well drunk from when below its maximum (a
    /// full hero takes no mark), the Library refused as it was (no mark); a sign, a pile and an
    /// artifact as they were (the last two taken off the map); since E24 M5 T9c3 a Magic
    /// Spring's entrance emptied by a drink (a full hero's or an emptied one as it was), the
    /// Sirens visited, the Stables' week mark held with no Cavalier left.
    #[must_use]
    pub fn visited(&self) -> Self {
        match self {
            Self::Windmill { resource, .. } => Self::Windmill {
                resource: *resource,
                amount: 0,
            },
            Self::Stone { .. } => Self::Stone { visited: true },
            Self::Primary { skill, .. } => Self::Primary {
                skill: *skill,
                visited: true,
            },
            Self::Library { refused: false, .. } => Self::Library {
                visited: true,
                refused: false,
            },
            Self::Idol { luck, morale, .. } => Self::Idol {
                visited: true,
                luck: *luck,
                morale: *morale,
            },
            Self::Temple { seventh, .. } => Self::Temple {
                visited: true,
                seventh: *seventh,
            },
            Self::Bonus { class, .. } => Self::Bonus {
                class: *class,
                visited: true,
            },
            Self::Fortune { luck, .. } => Self::Fortune {
                visited: true,
                luck: *luck,
            },
            // A drink empties the entrance; a full hero leaves it full (E24 M5 T9c3).
            Self::Spring {
                emptied: false,
                full: false,
                ..
            } => Self::Spring {
                emptied: true,
                full: false,
                mana: 0,
            },
            Self::Sirens { .. } => Self::Sirens {
                visited: true,
                experience: 0,
                army: [None; 7],
            },
            // The week's mark held, no Cavalier left.
            Self::Stables { .. } => Self::Stables {
                moves: false,
                upgrades: false,
                army: [None; 7],
            },
            Self::WitchHut { skill, full, .. } => Self::WitchHut {
                skill: *skill,
                known: skill.is_some(),
                full: *full,
            },
            Self::Shrine {
                level,
                spell,
                refusal,
            } => Self::Shrine {
                level: *level,
                spell: *spell,
                refusal: refusal.or(Some(Refusal::Known)),
            },
            Self::Well {
                visited: false,
                full: false,
                ..
            } => Self::Well {
                visited: true,
                full: true,
                mana: 0,
            },
            Self::Sign { .. }
            | Self::Pile { .. }
            | Self::Artifact { .. }
            | Self::Well { .. }
            | Self::Spring { .. }
            | Self::Mine { .. }
            | Self::Lighthouse
            | Self::Observatory { .. }
            | Self::Deserted
            | Self::Asked { .. }
            | Self::Lesson(_)
            | Self::Backpack
            | Self::Plain(_)
            | Self::Library { .. } => self.clone(),
            Self::Gift(gift) => Self::Gift(gift.visited()),
        }
    }

    /// Whether the visit takes the object off the map (a pile, an artifact: the hero stays beside
    /// it, the object dissolves; `visit_resource_pile` 0x4A4BE0, `artifact_pickup_remove`
    /// 0x49E170).
    #[must_use]
    pub const fn taken(&self) -> bool {
        match self {
            Self::Pile { .. } | Self::Artifact { .. } | Self::Lesson(_) => true,
            Self::Gift(gift) => gift.taken(),
            Self::Plain(plain) => plain.taken(),
            _ => false,
        }
    }

    /// Where its handler shows both lists and the whole screen itself ([`Lists`]; E24 M5's
    /// follow-up, design §5.55): a first visit's movement after its box (the Fountain of Youth
    /// 0x4A26F7, the Oasis 0x4A3DB0, the Rally Flag 0x4A45DD, the Watering Hole 0x4A7FA5), the
    /// Magic Spring's and the Magic Well's spell points after theirs (0x4A3710 after 74 and 76,
    /// 0x4A3894 after 77 and 79: not after the emptied Spring's 75 or the Well's 78), the
    /// Stables' movement before theirs (0x4A60E7); a human's each.
    #[must_use]
    pub const fn lists(&self) -> Lists {
        match *self {
            Self::Bonus {
                class: 31 | 56 | 64 | 110,
                visited: false,
            }
            | Self::Spring { emptied: false, .. }
            | Self::Well { visited: false, .. } => Lists::After,
            Self::Stables { moves: true, .. } => Lists::Before,
            _ => Lists::Kept,
        }
    }

    /// What the visit gives that the panels show ([`Gain`]): a Windmill's resource, a
    /// primary-skill object's skill (since E24 M5 T9c1 the Library's four, an Idol's luck or
    /// morale; since T9c2 a luck, morale or movement object's, a Fountain of Fortune's luck), a
    /// Temple's morale, a pile's resource, an artifact's primary skills
    /// (`art`'s; since E24 M5 T9c3 a Magic Spring's spell points, the Sirens' experience and
    /// losses, the Stables' Champions); since E24 M4 T2c the Learning Stone's experience (`art`'s, its levels after its
    /// box: `visit_learning_stone` 0x4A6330); since E24 L1 a [`Gift`]'s, a [`Lesson`]'s primary
    /// skill and the Well's spell points; nothing visited, nothing else.
    #[must_use]
    pub fn gain(&self, art: &FindArt) -> Gain {
        let resources = |resource: i32, amount: i32| {
            let mut resources = [0; 7];
            if let Some(r) = usize::try_from(resource)
                .ok()
                .and_then(|r| resources.get_mut(r))
            {
                *r = amount;
            }
            Gain {
                resources,
                ..Gain::default()
            }
        };
        match self {
            Self::Windmill { resource, amount } | Self::Pile { resource, amount } => {
                resources(*resource, *amount)
            }
            Self::Primary {
                skill,
                visited: false,
            } => Gain {
                skills: core::array::from_fn(|s| i8::from(s == usize::from(*skill))),
                ..Gain::default()
            },
            Self::Library {
                visited: false,
                refused: false,
            } => Gain {
                skills: [2; 4],
                ..Gain::default()
            },
            Self::Idol {
                visited: false,
                luck,
                morale,
            } => Gain {
                morale: [i8::from(*morale); 2],
                luck: i8::from(*luck),
                ..Gain::default()
            },
            Self::Temple { visited: false, .. } => Gain {
                morale: [1, 2],
                ..Gain::default()
            },
            Self::Bonus {
                class,
                visited: false,
            } => Self::bonus(*class).map_or_else(Gain::default, |b| Gain {
                morale: [b.morale; 2],
                luck: b.luck,
                ..Gain::default()
            }),
            Self::Fortune {
                visited: false,
                luck,
            } => Gain {
                luck: *luck,
                ..Gain::default()
            },
            // E24 M5 T9c3: the spell points after the Spring's box (0x4A36F9), the Sirens' losses
            // and experience, the Stables' Champions (the status window after the box,
            // `visit_and_update` 0x4AAAA0).
            Self::Spring {
                emptied: false,
                full: false,
                mana,
            } => Gain {
                mana: *mana,
                ..Gain::default()
            },
            Self::Sirens {
                visited: false,
                experience,
                army,
            } => Gain {
                experience: *experience,
                army: *army,
                slotted: true,
                ..Gain::default()
            },
            Self::Stables { army, .. } => Gain {
                army: *army,
                slotted: true,
                ..Gain::default()
            },
            Self::Artifact { artifact } => Gain {
                skills: art.skills_of(*artifact),
                ..Gain::default()
            },
            // E24 L1: a scroll's item its spell, no artifact of the table.
            Self::Gift(gift) => Gain {
                resources: gift.resources,
                skills: (gift.item)
                    .filter(|_| gift.class != gifts::SCROLL)
                    .map_or([0; 4], |item| art.skills_of(item)),
                ..Gain::default()
            },
            Self::Lesson(Lesson::Primary { skill }) => Gain {
                skills: core::array::from_fn(|s| i8::from(s == usize::from(*skill))),
                ..Gain::default()
            },
            Self::Well {
                visited: false,
                full: false,
                mana,
            } => Gain {
                mana: *mana,
                ..Gain::default()
            },
            Self::Stone { visited: false } => Gain {
                experience: art.experience,
                ..Gain::default()
            },
            _ => Gain::default(),
        }
    }

    /// Kind 6 a pile's visit asks (`status_resource_set` 0x416060, design §5.3): its resource,
    /// its amount and ADVEVENT 113 with the resource's name, its first letter lower-cased
    /// (`resource_names`, `c_sprintf`); none for another find.
    #[must_use]
    pub fn found(&self, texts: &Catalogue) -> Option<FoundStatus> {
        let Self::Pile { resource, amount } = self else {
            return None;
        };
        let name = texts
            .known(&format!("resource.{resource}"), &Args::new())
            .unwrap_or_default();
        let mut chars = name.chars();
        let lowered = chars.next().map_or_else(String::new, |first| {
            let mut out = String::from(first.to_ascii_lowercase());
            out.push_str(chars.as_str());
            out
        });
        let text = texts.text("map.find.pile", &Args::new().text("resource", &lowered));
        Some(FoundStatus {
            resource: *resource,
            amount: *amount,
            text,
        })
    }

    /// The box the visit shows (design §5.3's table): its text through `texts` and its pictures,
    /// the Learning Stone's experience `art`'s; none for a pile (kind 6, [`Find::found`]).
    #[must_use]
    pub fn told(&self, art: &FindArt, texts: &Catalogue) -> Option<Told> {
        let plain = |key: &str| texts.text(key, &Args::new());
        let alone = |key: &str| Told {
            text: plain(key),
            pictures: Vec::new(),
        };
        let with = |key: &str, picture: (u32, i32)| Told {
            text: plain(key),
            pictures: vec![picture],
        };
        Some(match self {
            Self::Windmill { resource, amount } if *amount > 0 && *resource >= 0 => with(
                "map.find.windmill",
                (u32::try_from(*resource).unwrap_or(0), *amount),
            ),
            Self::Windmill { .. } => alone("map.find.windmill-empty"),
            Self::Stone { visited: true } => alone("map.find.stone-visited"),
            Self::Stone { visited: false } => with("map.find.stone", (EXPERIENCE, art.experience)),
            Self::Primary {
                skill,
                visited: true,
            } => alone(primary_keys(*skill).1),
            Self::Primary {
                skill,
                visited: false,
            } => with(primary_keys(*skill).0, (ATTACK + u32::from(*skill), 1)),
            // Visited tested first (0x4A3294), then the level (0x4A32E5); no picture in any.
            Self::Library { visited: true, .. } => alone("map.find.library-visited"),
            Self::Library { refused: true, .. } => alone("map.find.library-refused"),
            Self::Library { .. } => alone("map.find.library"),
            Self::Asked { key } => alone(key),
            Self::Idol { visited: true, .. } => alone("map.find.idol-visited"),
            // The luck's picture first, then the morale's (0x4A133C's pushes).
            Self::Idol { luck, morale, .. } => Told {
                text: plain("map.find.idol"),
                pictures: [(*luck, (GOOD_LUCK, 0)), (*morale, (GOOD_MORALE, 0))]
                    .into_iter()
                    .filter_map(|(given, picture)| given.then_some(picture))
                    .collect(),
            },
            Self::Temple { visited: true, .. } => alone("map.find.temple-visited"),
            // The morale's picture, twice on the seventh day (0x4A6292's pushes; E24 M5 T9c2).
            Self::Temple { seventh, .. } => Told {
                text: plain("map.find.temple"),
                pictures: vec![(GOOD_MORALE, 0); if *seventh { 2 } else { 1 }],
            },
            // E24 M5 T9c2: the morale's picture, then the luck's; visited alone.
            Self::Bonus { class, visited } => {
                let b = Self::bonus(*class)?;
                if *visited {
                    alone(b.visited)
                } else {
                    Told {
                        text: plain(b.key),
                        pictures: [(b.morale, GOOD_MORALE), (b.luck, GOOD_LUCK)]
                            .into_iter()
                            .filter(|&(given, _)| given > 0)
                            .map(|(_, kind)| (kind, 0))
                            .collect(),
                    }
                }
            }
            Self::Fortune { visited: true, .. } => alone("map.find.fortune-visited"),
            // The good luck's picture above 0, else the bad luck's (0x4A24CF's `jle`).
            Self::Fortune { luck, .. } => with(
                "map.find.fortune",
                (if *luck > 0 { GOOD_LUCK } else { BAD_LUCK }, 0),
            ),
            // E24 M5 T9c3: emptied tested first (0x4A3603), then the points (0x4A3692); no picture.
            Self::Spring { emptied: true, .. } => alone("map.find.spring-emptied"),
            Self::Spring { full: true, .. } => alone("map.find.spring-full"),
            Self::Spring { .. } => alone("map.find.spring"),
            // Visited tested first (0x4A5987), then the experience (0x4A59E2); no picture.
            Self::Sirens { visited: true, .. } => alone("map.find.sirens-visited"),
            Self::Sirens { experience, .. } if *experience != 0 => Told {
                text: texts.text(
                    "map.find.sirens",
                    &Args::new().number("experience", i64::from(*experience)),
                ),
                pictures: Vec::new(),
            },
            Self::Sirens { .. } => alone("map.find.sirens-none"),
            // By the movement and the upgrade (0x4A6120's table): the Champions' picture with an
            // upgrade (0x4A61A5's pushes: type 21, subtype 11).
            Self::Stables {
                moves, upgrades, ..
            } => match (moves, upgrades) {
                (false, false) => alone("map.find.stables-none"),
                (true, false) => alone("map.find.stables"),
                (false, true) => with("map.find.stables-upgrade", (CREATURE, i32::from(CHAMPION))),
                (true, true) => with("map.find.stables-both", (CREATURE, i32::from(CHAMPION))),
            },
            Self::WitchHut { skill: None, .. } => alone("map.find.witch-hut-empty"),
            Self::WitchHut {
                skill: Some(skill),
                known,
                full,
            } => {
                let name = texts
                    .known(&format!("secondary-skill.{skill}"), &Args::new())
                    .unwrap_or_default();
                let args = Args::new().text("skill", &name);
                // Known is tested first (0x4A814F), then the eight skills (0x4A8183).
                let refused = match (known, full) {
                    (true, _) => Some("map.find.witch-hut-known"),
                    (false, true) => Some("map.find.witch-hut-full"),
                    (false, false) => None,
                };
                match refused {
                    Some(key) => Told {
                        text: texts.text(key, &args),
                        pictures: Vec::new(),
                    },
                    None => Told {
                        text: texts.text("map.find.witch-hut", &args),
                        pictures: vec![(SECONDARY, 3 * i32::from(*skill) + 3)],
                    },
                }
            }
            Self::Shrine {
                level,
                spell,
                refusal,
            } => {
                let name = texts
                    .known(&format!("spell.{spell}"), &Args::new())
                    .unwrap_or_default();
                let args = Args::new()
                    .text("text", &plain(&format!("map.find.shrine-{level}")))
                    .text("spell", &name);
                let mut text = texts.text("map.find.shrine", &args);
                match refusal {
                    Some(r) => {
                        text.push_str(&plain(match r {
                            Refusal::Known => "map.find.shrine-known",
                            Refusal::NoBook => "map.find.shrine-no-book",
                            Refusal::Wisdom => "map.find.shrine-wisdom",
                        }));
                        Told {
                            text,
                            pictures: Vec::new(),
                        }
                    }
                    None => Told {
                        text,
                        pictures: vec![(SPELL, i32::from(*spell))],
                    },
                }
            }
            Self::Sign { text, column } => Told {
                text: text
                    .clone()
                    .unwrap_or_else(|| plain(&format!("sign.{}", column.rem_euclid(SIGNS)))),
                pictures: Vec::new(),
            },
            Self::Pile { .. } => return None,
            // `artifact_pickup_texts` by the artifact (ARTEVENT's record, `artifact-event`).
            Self::Artifact { artifact } => Told {
                text: texts
                    .known(&format!("artifact-event.{artifact}"), &Args::new())
                    .unwrap_or_default(),
                pictures: vec![(ARTIFACT, i32::from(*artifact))],
            },
            Self::Well { visited: true, .. } => alone("map.find.well-again"),
            Self::Well { full: true, .. } => alone("map.find.well-full"),
            Self::Well { .. } => alone("map.find.well"),
            // MINEEVNT's record by the resource (`mine_event_texts` 0x6A5E20), the resource's
            // picture at minus its income: GENRLTXT 4's "%d/day" (`flag-mine`'s "2/day").
            Self::Mine { resource } => Told {
                text: texts
                    .known(&format!("mine-event.{resource}"), &Args::new())
                    .unwrap_or_default(),
                pictures: vec![(
                    u32::from(*resource),
                    art.mine_income
                        .get(usize::from(*resource))
                        .map_or(0, |income| income.saturating_neg()),
                )],
            },
            Self::Lighthouse => alone("map.find.lighthouse"),
            Self::Observatory { fire: false } => alone("map.find.observatory"),
            Self::Observatory { fire: true } => alone("map.find.pillar"),
            Self::Gift(gift) => gift.told(texts),
            Self::Lesson(lesson) => lesson.told(texts),
            Self::Backpack => alone(gifts::BACKPACK),
            Self::Plain(plain) => alone(plain.key()),
            Self::Deserted => {
                let camp = format!("object.{}", crate::asks::CAMP);
                let name = texts.known(&camp, &Args::new()).unwrap_or_default();
                Told {
                    text: texts.text("map.find.deserted", &Args::new().text("camp", &name)),
                    pictures: Vec::new(),
                }
            }
        })
    }
}

/// The box and the visited box of a primary-skill object of `skill` (E24 M5 T9c1,
/// [`PRIMARY_KEYS`]); none for another skill.
fn primary_keys(skill: u8) -> (&'static str, &'static str) {
    PRIMARY_KEYS
        .get(usize::from(skill))
        .copied()
        .unwrap_or_default()
}

/// A hero's spell points' maximum by its Knowledge `knowledge` (the bonuses' survey §10.3,
/// HER-MAN-001: 10 times the Knowledge clamped to 1 to 99; *provisional*: Intelligence's factor
/// not known, so 1).
#[must_use]
pub fn max_mana(knowledge: i8) -> i32 {
    10 * i32::from(knowledge.clamp(1, 99))
}

/// What a stack of `count` creatures keeps at the Sirens (E24 M5 T9c3: `sirens_losses`
/// 0x527EC0): the product of the count and [`SIRENS_KEEP`] rounded to the nearest double (the
/// x87's 53 bits there, ties to even), truncated, so 90 keeps 62 and 170 keeps 118; one creature
/// or none keeps itself.
#[must_use]
pub fn sirens_keep(count: i32) -> i32 {
    let Ok(n) = u128::try_from(count) else {
        return count;
    };
    if n <= 1 {
        return count;
    }
    // The exact product is `exact` times 2^−53; its nearest double keeps 53 significant bits.
    let exact = n * SIRENS_KEEP;
    // Two creatures or more: the product holds 54 bits or more, so at least one is rounded off.
    let shift = (u128::BITS - exact.leading_zeros())
        .saturating_sub(53)
        .max(1);
    let (high, low) = (exact >> shift, exact & ((1 << shift) - 1));
    let half = 1 << (shift - 1);
    let up = low > half || (low == half && high & 1 == 1);
    i32::try_from(((high + u128::from(up)) << shift) >> 53).unwrap_or(count)
}

/// One of an event's boxes (`grant_rewards` 0x49FA90's, shown by `message_box_pictures` 0x4F7690:
/// up to eight pictures; design §5.3): its text and pictures, and what the panels show as it
/// opens (the resources given before their box).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reward {
    /// The box's text and pictures.
    pub told: Told,
    /// What shows as it opens.
    pub shows: Gain,
}

/// The most pictures a box of [`rewards`] holds (`sub_4A0B00`'s 8).
const REWARD_SLOTS: usize = 8;

/// The boxes `grant_rewards` builds (design §5.3, the reading of 2026-11-17): the box's text the
/// map's at first, a part's own when empty as its first picture is pushed; a box shown when a
/// group ends holding a picture, or when it holds eight, its text then emptied.
struct Granted<'a> {
    texts: &'a Catalogue,
    hero: &'a str,
    text: String,
    pictures: Vec<(u32, i32)>,
    shows: Gain,
    boxes: Vec<Reward>,
}

impl Granted<'_> {
    /// The catalogue's text `key` with the hero's name.
    fn said(&self, key: &str) -> String {
        self.texts.text(key, &Args::new().text("hero", self.hero))
    }

    /// A part's picture pushed, the box's text the part's `text` when empty; a box of eight shown.
    fn push(&mut self, text: String, picture: (u32, i32)) {
        if self.text.is_empty() {
            self.text = text;
        }
        self.pictures.push(picture);
        if self.pictures.len() >= REWARD_SLOTS {
            self.flush();
        }
    }

    /// The box shown when it holds a picture, then emptied with its text.
    fn flush(&mut self) {
        if self.pictures.is_empty() {
            return;
        }
        self.boxes.push(Reward {
            told: Told {
                text: core::mem::take(&mut self.text),
                pictures: core::mem::take(&mut self.pictures),
            },
            shows: core::mem::take(&mut self.shows),
        });
    }
}

/// An event's boxes for the hero named `hero` (`grant_rewards` 0x49FA90, the human's path; design
/// §5.3): its parts in order, each a picture and a text (ADVEVENT 175 to 188 by the part): the
/// experience (17), the primary skills (31 + the skill), the secondary skills (20), the spell
/// points (35), the morale (14, 16) and the luck (11, 13); the resources (each type, a loss below
/// −100 000); the artifacts (8); the spells (9: two in a box tell 188, even over the map's
/// text); the creatures (21: 185 for one, 186 for more) — the map's `text` in the first box
/// alone, one no part shows in a box without a picture; and what the panels show after the last
/// box closes (*provisional*: the skills each
/// learned, the spells each new, the artifacts each with room; since E24 M4 T2c the experience,
/// given last with its levels: `hero_gain_experience`).
#[must_use]
pub fn rewards(
    rewards: &Rewards,
    texts: &Catalogue,
    hero: &str,
    text: &str,
) -> (Vec<Reward>, Gain) {
    let mut g = Granted {
        texts,
        hero,
        text: String::from(text),
        pictures: Vec::new(),
        shows: Gain::default(),
        boxes: Vec::new(),
    };
    let learns = g.said("map.find.reward-experience");
    let experience = i32::try_from(rewards.experience).unwrap_or(i32::MAX);
    if experience > 0 {
        g.push(learns.clone(), (EXPERIENCE, experience));
    }
    for (skill, &value) in (0u32..).zip(&rewards.primary) {
        if value > 0 {
            g.push(learns.clone(), (PRIMARY.start() + skill, i32::from(value)));
        }
    }
    for &(skill, level) in &rewards.skills {
        let subtype = 3 * i32::from(skill) + 2 + i32::from(level);
        g.push(learns.clone(), (SECONDARY, subtype));
    }
    if rewards.mana != 0 {
        let key = if rewards.mana < 0 {
            "map.find.reward-mana-lost"
        } else {
            "map.find.reward-mana"
        };
        let said = g.said(key);
        g.push(said, (SPELL_POINTS, rewards.mana));
    }
    for (value, [bad, good], [lost, gained]) in [
        (
            rewards.morale,
            [*MORALE.end(), *MORALE.start()],
            ["map.find.reward-morale-lost", "map.find.reward-morale"],
        ),
        (
            rewards.luck,
            [*LUCK.end(), *LUCK.start()],
            ["map.find.reward-luck-lost", "map.find.reward-luck"],
        ),
    ] {
        if value != 0 {
            let (kind, key) = if value < 0 {
                (bad, lost)
            } else {
                (good, gained)
            };
            let said = g.said(key);
            g.push(said, (kind, i32::from(value)));
        }
    }
    g.flush();
    // The resources' box shows them as it opens (the resource bar's redraw, `find-event`'s 1060).
    g.shows.resources = rewards.resources;
    for (kind, &amount) in (0u32..).zip(&rewards.resources) {
        if amount == 0 {
            continue;
        }
        let (subtype, key) = if amount < 0 {
            (
                amount.saturating_add(BELOW),
                "map.find.reward-treasure-lost",
            )
        } else {
            (amount, "map.find.reward-treasure")
        };
        let said = g.said(key);
        g.push(said, (kind, subtype));
    }
    g.flush();
    let treasure = g.said("map.find.reward-treasure");
    for &artifact in &rewards.artifacts {
        g.push(treasure.clone(), (ARTIFACT, i32::from(artifact)));
    }
    g.flush();
    let (one, more) = (
        g.said("map.find.reward-spell"),
        g.said("map.find.reward-spells"),
    );
    for &spell in &rewards.spells {
        // A box holding a picture already tells 188, whatever its text (0x4A05C4).
        if !g.pictures.is_empty() {
            g.text.clone_from(&more);
        }
        g.push(one.clone(), (SPELL, i32::from(spell)));
    }
    g.flush();
    let mut army: [Option<Stack>; 7] = [None; 7];
    for (stack, slot) in rewards.creatures.iter().zip(&mut army) {
        let creature = i32::from(stack.creature);
        let count = i32::from(stack.count);
        let name = |plural: bool| {
            (0..=LAST_CREATURE)
                .contains(&creature)
                .then(|| {
                    let args = Args::new().count(if plural { 2 } else { 1 });
                    texts.known(&format!("creature.{creature}"), &args)
                })
                .flatten()
                .unwrap_or_default()
        };
        let said = if count == 1 {
            let args = Args::new()
                .text("creature", &name(false))
                .text("hero", hero);
            texts.text("map.find.reward-creature", &args)
        } else {
            let args = Args::new()
                .text("creatures", &name(true))
                .text("hero", hero);
            texts.text("map.find.reward-creatures", &args)
        };
        g.push(said, (CREATURE, (count << 16) | creature));
        *slot = Some(Stack {
            creature: stack.creature,
            count,
        });
    }
    g.flush();
    // A text no part's box showed in one of its own (E24 M8 T9, read: 0x4A09FD, the last box's
    // test is its text's, not its pictures'): an event's of a text alone.
    if !g.text.is_empty() {
        g.boxes.push(Reward {
            told: Told {
                text: core::mem::take(&mut g.text),
                pictures: Vec::new(),
            },
            shows: core::mem::take(&mut g.shows),
        });
    }
    let gain = Gain {
        experience: i32::try_from(rewards.experience).unwrap_or(i32::MAX),
        skills: rewards.primary.map(|v| i8::try_from(v).unwrap_or(i8::MAX)),
        morale: [rewards.morale; 2],
        luck: rewards.luck,
        mana: rewards.mana,
        army,
        ..Gain::default()
    };
    (g.boxes, gain)
}

/// A creature bank's win told (E24 M5 T6e2, design §5.37, *provisional*: `bank_battle_reward`
/// 0x4ABDC0's message, the banks' survey §6; its list's four helpers not read): ADVEVENT 34 with
/// the guards named (the strongest guard's name, which nothing the view holds gives: MCL-Q85, the
/// word for creatures meanwhile) and the reward listed, the creatures (`%d %s` as a quest's count,
/// one's singular), each artifact (ADVEVENT 45 with its name), each resource gained (`%d %s`, its
/// name), joined by ", " and GENRLTXT 142 before the last as the hints' lists; its pictures the
/// creatures' (21), the artifacts' (8) and the resources' in that order. What the panels show at
/// its close: the resources and the creatures joined by slot, as [`rewards`] gives them.
#[must_use]
pub fn bank_won(rewards: &Rewards, texts: &Catalogue) -> (Told, Gain) {
    let mut items: Vec<String> = Vec::new();
    let mut pictures = Vec::new();
    let mut army: [Option<Stack>; 7] = [None; 7];
    for (stack, slot) in rewards.creatures.iter().zip(&mut army) {
        let (creature, count) = (i32::from(stack.creature), i32::from(stack.count));
        let named = texts
            .known(
                &format!("creature.{creature}"),
                &Args::new().count(count.into()),
            )
            .unwrap_or_default();
        let args = Args::new()
            .number("amount", i64::from(count))
            .text("name", &named);
        items.push(texts.text("map.quest.count", &args));
        pictures.push((CREATURE, (count << 16) | creature));
        *slot = Some(Stack {
            creature: stack.creature,
            count,
        });
    }
    for &artifact in &rewards.artifacts {
        let named = texts
            .known(&format!("artifact.{artifact}"), &Args::new())
            .unwrap_or_default();
        let args = Args::new().text("artifact", &named);
        items.push(texts.text("map.find.bank-artifact", &args));
        pictures.push((ARTIFACT, i32::from(artifact)));
    }
    for (kind, &amount) in (0u32..).zip(&rewards.resources) {
        if amount > 0 {
            let named = texts
                .known(&format!("resource.{kind}"), &Args::new())
                .unwrap_or_default();
            let args = Args::new()
                .number("amount", i64::from(amount))
                .text("name", &named);
            items.push(texts.text("map.quest.count", &args));
            pictures.push((kind, amount));
        }
    }
    let mut listed = String::new();
    let last = items.len().saturating_sub(1);
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            let joint = if i == last {
                "map.hint.and"
            } else {
                "map.hint.comma"
            };
            listed.push_str(&texts.text(joint, &Args::new()));
        }
        listed.push_str(item);
    }
    let guards = texts.text("word.creature", &Args::new().count(2));
    let args = Args::new().text("guards", &guards).text("reward", &listed);
    let told = Told {
        text: texts.text("map.find.bank-won", &args),
        pictures,
    };
    let gain = Gain {
        resources: rewards.resources,
        army,
        ..Gain::default()
    };
    (told, gain)
}

/// The default signs' texts (RANDSIGN's 25 records, `sign_default_texts` 0x696C74).
const SIGNS: i32 = 25;

/// The player's name the turn's boxes open with (CLT-Q100 (b), as the client's shell names a
/// single scenario's player: the client's player name, the colour's when empty; the viewer has no
/// setting, so the colour's name): the original's empty name with `original` (`--bugs original`,
/// the comparisons').
fn player_name(texts: &Catalogue, player: u8, original: bool) -> String {
    if original {
        String::new()
    } else {
        colour(texts, i32::from(player))
    }
}

/// The box at a turn's end of `player` with heroes but no town (`scenario_condition_met`
/// 0x4F2CE0: GENRLTXT 7 with the player's name, the crest), its name the original's empty one
/// with `original`.
#[must_use]
pub fn town_lost(texts: &Catalogue, player: u8, original: bool) -> Told {
    let args = Args::new().text("player", &player_name(texts, player, original));
    Told {
        text: texts.text("map.turn.town-lost", &args),
        pictures: vec![(CREST, i32::from(player))],
    }
}

/// The box at a turn's start of `player` with `days` left to take a town (`player_turn_start`
/// 0x4CC7D0, the player's +0x3D at 0 or more: ArrayTxt 128 with the days, 129 on the last;
/// *provisional*: the last is one day left, not read), the crest.
#[must_use]
pub fn days_left(texts: &Catalogue, player: u8, days: i32, original: bool) -> Told {
    days_named(texts, (player, &player_name(texts, player, original)), days)
}

/// The box of [`days_left`] for the player of the colour `player` named `name` (E24 M8 T8b: a hot
/// seat's typed name).
#[must_use]
pub fn days_named(texts: &Catalogue, (player, name): (u8, &str), days: i32) -> Told {
    let text = if days > 1 {
        let args = Args::new()
            .text("player", name)
            .number("days", i64::from(days));
        texts.text("map.turn.days-left", &args)
    } else {
        texts.text("map.turn.last-day", &Args::new().text("player", name))
    };
    Told {
        text,
        pictures: vec![(CREST, i32::from(player))],
    }
}

#[cfg(test)]
mod tests;
