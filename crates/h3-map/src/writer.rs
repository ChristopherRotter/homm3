//! Writer for the subset of the SoD map format (`.h3m`, version `0x1C`) that staged experiments
//! need (E04a T2, OPEN-QUESTIONS Q28): a base terrain with rectangles of other terrains and
//! straight east-west roads (E08 T10a), an underground level below it (E08 T22a1), players
//! without a main town, heroes with custom armies, skills, artifacts, spells and primary skills
//! (or their hero type's own), wandering monsters, resource piles (E08 T16b; guarded since E08
//! T22a1), special grounds (E04c T3) and towns of a fixed faction (E04c T5b).
//!
//! Layout notes are in `docs/formats/h3m.md`. The field order follows VCMI 1.7.5's map reader
//! (`lib/mapping/MapFormatH3M.cpp`, `MapReaderH3M.cpp`, `ObjectTemplate::readMap`; GPL-2.0-or-later,
//! the order and sizes were ported, no code), and was checked by parsing SoD maps shipped with the
//! game. The output is a whole map file: [`write`] produces the uncompressed bytes, [`gzip`]
//! wraps them the way the game stores maps.
//!
//! Every value is validated before anything is written; [`write`] never panics. The writer moved
//! here from `h3-formats` with the content split (R01a, ADR-0015 point 3).
//!
//! Since E24 M1 T3a, [`write_with`] also writes [`Extras`] for the map client's drawing
//! situations: tiles as given (terrain, river and road pictures and their flags) and objects of
//! any template with the editor's body.
//!
//! Since E08 T56 (batch E7's maps) it writes the objects that hand a visiting hero something,
//! with their bodies ([`RewardObject`]: artifacts with their guards, Spell Scrolls, Shrines,
//! Witch Huts, Pandora's Boxes and events), a monster's [`Treasure`], increment 7's objects
//! without a body as [`Plain`] objects, and, through [`write_in`], a map in the RoE format
//! ([`Format::RoE`], version `0x0E`).
//!
//! Since E08 T67 (batch E8's maps, survey `docs/rules/surveys/E08-sea.md` §5) it writes the sea's
//! objects: empty boats, Flotsam, the Sea Chest, the Shipwreck Survivor and holes as [`Plain`]
//! objects, an Ocean Bottle (or a sign) with its text ([`RewardBody::Sign`]); Favorable Winds is a
//! special ground ([`GROUND_OBJECTS`]), and a hero or a monster may stand on water.
//!
//! Since E08 T78 (batch E9's maps, increment 9's design note §4) it writes the ownable objects
//! with their bodies ([`OwnedObject`]: the seven mines, the Lighthouse and the Shipyard with their
//! owners, the abandoned mine with the resources it may draw), the weekly objects (the Windmill,
//! the Water Wheel, the Mystical Garden) as [`Plain`] objects and the map's timed events
//! ([`TimedEvent`]).
//!
//! Since E08 T89a (batch E10's maps, increment 10's design note §16) it writes the dwellings (17,
//! 20) with their owners and the random dwellings (216 to 218) with their faction sets and levels
//! ([`OwnedBody::RandomDwelling`]), the Refugee Camp (78) as a [`Plain`] object and the map's
//! teams ([`Map::teams`]).
//!
//! Since E08 T109a (batch E12's maps, increment 12's design note §18) it writes the garrisons
//! (33, AB's 219; subclass 1 the anti-magic garrison) with their owners, armies and removable
//! flags ([`OwnedBody::Garrison`]) and the fifteen bonus visitables ([`BONUS_OBJECTS`]) as
//! [`Plain`] objects.
//!
//! Since E08 T119 (batch E13's maps, increment 13's design note §19) it writes the creature banks
//! ([`BANK_OBJECTS`]: class 16 by subclass, the Derelict Ship, Dragon Utopia, the Crypt and the
//! Shipwreck) as [`Plain`] objects, without a body as the game's maps.
//!
//! Since E09 T34 (batch TWN-4's maps, increment 4's design note `docs/epics/E09-design.md` §78)
//! it writes the adventure map's Tavern ([`TAVERN_OBJECT`]) and the Den of Thieves
//! ([`DEN_OF_THIEVES_OBJECT`]) as [`Plain`] objects, without a body as the game's maps.
//!
//! Since E08 T128 (batch E14's maps, increment 14's design note §7, §20) it writes the trades and
//! services ([`TRADE_OBJECTS`]: the Altar of Sacrifice, the Black Market, the Hill Fort, the
//! Trading Posts, the War Machine Factory and the Freelancer's Guild; the guild and the snow post
//! not in the RoE format) as [`Plain`] objects without a body, and the map's banned artifacts
//! ([`Map::banned_artifacts`]).
//!
//! Since E08 T138 (batch E15's maps, increment 15's design note `docs/epics/E08-design.md` §7,
//! §19) it writes the Prison ([`Prison`]: class 62 with its prisoner's body, a placed hero's
//! without an owner; the prisoner's type left out of the map's allowed heroes, as the editor's
//! maps) and the Market of Time ([`MARKET_OF_TIME_OBJECT`], [`ObjectTemplate::market_of_time`]) as
//! a [`Plain`] object. A hero's worn Spell Scroll holds no spell in the format (a slot holds an
//! artifact's code alone): a scroll to wear comes from the map, a Spell Scroll object picked up.
//!
//! Since E09 T9a (the town map, design note `docs/epics/E09-design.md` §18) it writes a town of
//! any kind ([`AnyTown`]: random towns with their alignments, a player's main town in the header,
//! a name, random garrison stacks) and random heroes ([`RandomHero`]); since E09 T19a (design
//! note §32) a town's events ([`TownEvent`]).
//!
//! Since E14 T7b (the rmg lane's `cross-lane` change, survey
//! `docs/rules/surveys/E14-generator.md` §3.3.3) [`write_laid_out`] writes a map as the original
//! random map generator lays it out ([`Layout`]): one object list in the given order with the
//! given identifiers, the template table as given, a Seer's Hut's reward, the banned artifacts as
//! a set, a colour's main town whatever its owner and an unused colour's allowed towns. Since E14
//! T7b W2 (survey item 6) it writes the RoE and AB layouts too ([`Format::RoE`], [`Format::Ab`]):
//! the header and every body by the reader's version branches (`parse`), towns, main towns and
//! extra objects in RoE.

mod economy;
mod extras;
mod layout;
mod rewards;
mod town;

use std::fmt;

pub use economy::{
    ABANDONED_MINE_OBJECT, ABANDONED_MINE_SUBCLASS, ANTI_MAGIC_GARRISON_SUBCLASS, DWELLING_OBJECT,
    GARRISON_OBJECT, HIGHEST_LEVEL_CODE, LIGHTHOUSE_OBJECT, MINE_OBJECT, MULTI_DWELLING_OBJECT,
    OwnedBody, OwnedObject, RANDOM_DWELLING_BY_FACTION_OBJECT, RANDOM_DWELLING_BY_LEVEL_OBJECT,
    RANDOM_DWELLING_OBJECT, REFUGEE_CAMP_OBJECT, SHIPYARD_OBJECT, TimedEvent,
    VERTICAL_GARRISON_OBJECT,
};
pub use extras::{AnyObject, Extras, GivenTile, QuestTexts, RiverKind};
pub use layout::{GivenMainTown, Layout, ObjectRef, Slot};
pub use rewards::{
    ARTIFACT_OBJECT, EVENT_OBJECT, Event, Message, PANDORA_OBJECT, RANDOM_ARTIFACT_OBJECTS,
    RewardBody, RewardObject, SCROLL_OBJECT, SHRINE_OBJECTS, SIGN_OBJECTS, SPELL_COUNT, Treasure,
    WITCH_HUT_OBJECT, WITCH_HUT_SKILLS,
};
pub use town::{
    AnyTown, MainTown, RANDOM_HERO_OBJECT, RANDOM_TOWN_OBJECT, RandomHero, TownEvent, TownSpells,
    random_stack,
};

use crate::gzip::crc32;
use crate::model::Version;
pub use crate::model::{Loss, Pos, Teams, Victory, VictoryGoal};

/// Why a map could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteError {
    /// A value is outside the range the format or the map allows.
    OutOfRange {
        /// What was being written.
        what: &'static str,
        /// The offending value.
        value: u64,
    },
    /// An `Objects.txt` template line is malformed.
    Template(&'static str),
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange { what, value } => write!(f, "{what} out of range: {value}"),
            Self::Template(message) => write!(f, "Objects.txt template: {message}"),
        }
    }
}

impl std::error::Error for WriteError {}

/// The format a map is written in (E08 T56).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Format {
    /// The Restoration of Erathia's (version `0x0E`): no level limit, banned lists, custom hero
    /// types or hero spells and primary skills, one-byte artifact and creature codes, 128 hero
    /// types, 18 artifact slots, 8 factions (no Conflux town), no Witch Hut skills (batch E7's
    /// row E7-7, A-21); since E14 T7b W2 towns without an identifier, required spells or an
    /// alignment, a main town that generates its hero (no generate-hero or type byte), a Seer's
    /// Hut whose quest is one artifact.
    RoE,
    /// Armageddon's Blade's (version `0x15`; E14 T7b W2, survey
    /// `docs/rules/surveys/E14-generator.md` §3.3.3 item 6): RoE's with a level limit, 156 hero
    /// types, two-byte artifact and creature codes, 129 artifacts (17 banned bytes), 145
    /// creatures, 9 factions, the bodies' identifiers, quests, a hero's biography, sex and one
    /// spell byte, a town's required spells, a garrison's removable flag and a Witch Hut's
    /// skills; without SoD's town choice, disposed heroes, banned spells and skills, customised
    /// hero types, hero spells and primary skills, fifth miscellaneous slot, town alignment and
    /// timed events' human flag.
    Ab,
    /// The Shadow of Death's (version `0x1C`).
    #[default]
    Sod,
}

impl Format {
    /// The reader's version of the format.
    const fn version(self) -> Version {
        match self {
            Self::RoE => Version::RoE,
            Self::Ab => Version::Ab,
            Self::Sod => Version::Sod,
        }
    }

    /// Whether the format holds what Armageddon's Blade added (AB and SoD).
    const fn at_least_ab(self) -> bool {
        !matches!(self, Self::RoE)
    }
}

/// The codes a map of a format may name, and the checks of them (E08 T56).
pub(super) struct Codes {
    /// The format.
    pub(super) format: Format,
    /// Hero types.
    heroes: usize,
    /// Artifacts.
    artifacts: usize,
    /// Creatures.
    creatures: u16,
    /// A hero's artifact slots.
    slots: usize,
    /// A Conflux town held in RoE ([`Layout::roe_conflux`], E14 T7e).
    roe_conflux: bool,
}

impl Codes {
    fn of(format: Format) -> Self {
        let v = format.version();
        Self {
            format,
            heroes: v.hero_types(),
            artifacts: v.artifacts(),
            creatures: match format {
                Format::RoE => ROE_CREATURE_COUNT,
                Format::Ab | Format::Sod => CREATURE_COUNT,
            },
            slots: v.artifact_slots(),
            roe_conflux: false,
        }
    }

    pub(super) fn artifact(&self, code: impl Into<u32>) -> Result<(), WriteError> {
        let code = code.into();
        if usize::try_from(code).is_ok_and(|c| c < self.artifacts) {
            Ok(())
        } else {
            Err(out_of_range("artifact", code))
        }
    }

    /// A creature the map may name.
    pub(super) fn creature(&self, creature: u16) -> Result<(), WriteError> {
        if creature < self.creatures {
            Ok(())
        } else {
            Err(out_of_range("creature", creature))
        }
    }

    /// A stack names a creature the map may name and holds one or more.
    pub(super) fn stack(&self, creature: u16, count: u16) -> Result<(), WriteError> {
        self.creature(creature)?;
        if count == 0 {
            return Err(out_of_range("stack size", count));
        }
        Ok(())
    }

    pub(super) fn army(&self, army: &[Option<(u16, u16)>; ARMY_SLOTS]) -> Result<(), WriteError> {
        army.iter()
            .flatten()
            .try_for_each(|&(creature, count)| self.stack(creature, count))
    }

    pub(super) fn skill(&self, skill: u8, level: u8) -> Result<(), WriteError> {
        if skill >= SKILL_COUNT {
            return Err(out_of_range("secondary skill", skill));
        }
        if !(1..=3).contains(&level) {
            return Err(out_of_range("secondary skill level", level));
        }
        Ok(())
    }

    /// Refuses, in a format before Armageddon's Blade (RoE), what AB added (E14 T7b W2: the
    /// reader's `v == Version::RoE` branches).
    fn since_ab(&self, what: &'static str, value: impl TryInto<u64>) -> Result<(), WriteError> {
        if self.format.at_least_ab() {
            Ok(())
        } else {
            Err(out_of_range(what, value))
        }
    }

    /// Refuses, in a format before The Shadow of Death (RoE and AB), what SoD added (E14 T7b W2:
    /// the reader's `v == Version::Sod` branches).
    fn since_sod(&self, what: &'static str, value: impl TryInto<u64>) -> Result<(), WriteError> {
        if self.format == Format::Sod {
            Ok(())
        } else {
            Err(out_of_range(what, value))
        }
    }
}

/// Format version of The Shadow of Death maps.
pub const SOD_FORMAT: u32 = 0x1C;
/// Creatures an RoE map may name: Pikeman 0 to Diamond Golem 117 (VCMI 1.7.5
/// `MapFeaturesH3M::getFeaturesROE`, `creaturesCount`; an RoE code is one byte).
pub const ROE_CREATURE_COUNT: u16 = 118;
/// Number of heroes in a SoD map's tables.
pub const HERO_COUNT: u8 = 156;
/// Number of hero classes.
pub const HERO_CLASS_COUNT: u8 = 18;
/// Number of artifacts in a SoD map's tables.
pub const ARTIFACT_COUNT: u16 = 144;
/// Number of creatures a SoD map may name, and an AB map (E14 T7b W2: VCMI 1.7.5
/// `MapFeaturesH3M::getFeaturesAB`, `creaturesCount`: AB added the Conflux's and the neutrals).
pub const CREATURE_COUNT: u16 = 145;
/// Number of secondary skills.
pub const SKILL_COUNT: u8 = 28;
/// Artifact slots of a SoD hero (`ArtSlots.txt`: head … war machines, spell book, misc 5).
pub const ARTIFACT_SLOTS: usize = 19;
/// Army slots of a hero.
pub const ARMY_SLOTS: usize = 7;
/// Players of a map.
pub const PLAYERS: usize = 8;

/// Object class of a hero on the map.
const OBJECT_HERO: u32 = 34;
/// The owner byte of an object no player owns: a prison's (E08 T138).
const NO_OWNER: u8 = 0xff;
/// Object class of a prison (E08 T138): its body is a hero's, its owner none (`0xFF`).
pub const PRISON_OBJECT: u32 = 62;
/// Object class of the Market of Time (E08 T138: batch E15's E15-3; survey
/// `docs/rules/surveys/E08-spells.md` §1.2, §3), among [`PLAIN_OBJECTS`], subclass 0, no body.
/// `Objects.txt` lists no template for it: [`ObjectTemplate::market_of_time`] is the one map that
/// holds one's (`Titans Winter`, RoE).
pub const MARKET_OF_TIME_OBJECT: u32 = 50;
/// Object classes whose body is a wandering monster (monster, random monsters).
const MONSTER_OBJECTS: [u32; 5] = [54, 71, 162, 163, 164];
/// Object class of a resource pile (subclass = resource, `RESTYPES.TXT` order: wood, mercury,
/// ore, sulfur, crystal, gems, gold).
const PILE_OBJECT: u32 = 79;
/// Resources a pile may hold.
const RESOURCE_COUNT: u32 = 7;
/// Object classes of the special grounds, whose objects have no body (E04c T3): Cursed Ground
/// (21, SoD 223), Magic Plains (46, SoD 230), Clover Field (222), Evil Fog (224), Favorable Winds
/// (225), Fiery Fields (226), Holy Ground (227), Lucid Pools (228), Magic Clouds (229),
/// Rocklands (231); `Objects.txt` lists their pictures.
pub const GROUND_OBJECTS: [u32; 12] = [21, 46, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231];
/// Object classes of the objects without a body the writer places, their template alone: the
/// Cartographers (13; subclass 0 water, 1 land, 2 subterranean), entered and not visited from
/// above (`packs/base/adventure.toml`; E08 T32a: batch E4's attack on a hero standing on one);
/// since E08 T36a the trees, obstacles that only block (Oak Trees 135, Pine Trees 137, Trees
/// 155), and the Border Gates (212; subclass the key's colour, 0 light blue … 7 black), visited
/// from the tile before (batch E5's flights over a tree line and a gate); since E08 T56 increment
/// 7's (batch E7): the Corpse (22), the Pyramid (63), the Learning Stone (100), the Treasure
/// Chest (101), the University (104), the Wagon (105) and the Warrior's Tomb (108); since E08 T67
/// increment 8's (batch E8; survey `docs/rules/surveys/E08-sea.md` §5, CLT-Q5): an empty boat (8;
/// subclass the boat's type 0 to 2, `AVXboat0` to `AVXboat2`, its one visitable tile on water),
/// Flotsam (29), the Sea Chest (82), the Shipwreck Survivor (86) and holes (124). A hero stands
/// in no boat a map writes: one placed on water has none (survey §2), so a hero "in a boat" is a
/// hero beside an empty boat that boards it in the game. Since E08 T78 increment 9's weekly
/// objects (batch E9; survey `docs/rules/surveys/E08-economy.md` §9): the Mystical Garden (55),
/// the Water Wheel (109) and the Windmill (112). Since E08 T89a increment 10's Refugee Camp (78;
/// batch E10, survey `docs/rules/surveys/E08-dwellings.md` §7: no body). Since E08 T99a increment
/// 11's teleporters (batch E11; survey `docs/rules/surveys/E08-teleporters.md` §2, no body): the
/// Monoliths One Way Entrance (43), One Way Exit (44) and Two-Way (45), their subclass the channel
/// (0 to 2 in every version, 3 to 7 in SoD); the Subterranean Gate (103) and the Whirlpool (111),
/// subclass 0, its six tiles all blocked and visitable, on water. Since E08 T109a increment 12's
/// bonus visitables ([`BONUS_OBJECTS`]). Since E08 T109b increment 7's School of War (107; no
/// body, batch E12's E12-17: a refused visit's kind mark, decision 313). Since E08 T119 increment
/// 13's creature banks ([`BANK_OBJECTS`]). Since E09 T34 increment 4's Tavern (95) and Den of
/// Thieves (97; batch TWN-4, survey `docs/rules/surveys/E09-tavern.md` §3, §6: no body, subclass
/// 0). Since E08 T128 increment 14's trades and services ([`TRADE_OBJECTS`]). Since E08 T138 the
/// Market of Time ([`MARKET_OF_TIME_OBJECT`], subclass 0). Since E09 T75 increment 8's Grail
/// ([`GRAIL_OBJECT`], subclass 0, written with its radius 0) and Obelisk ([`OBELISK_OBJECT`], no
/// body; batch TWN-8, survey `docs/rules/surveys/E09-travel-grail.md` §4, §6). Since E12 T8c the
/// Sanctuary ([`SANCTUARY_OBJECT`], subclass 0). Since E12 T10 the Eye of the Magi (27) and the
/// Hut of the Magi (37), subclass 0, no body, for batch MOB-1; since E12 T27 the Cover of Darkness
/// (15), no body. On either level (a level's objects, [`Underground::objects`]).
pub const PLAIN_OBJECTS: [u32; 63] = [
    2, 7, 8, 11, 13, 14, 15, 16, 22, 24, 25, 27, 28, 29, 30, 31, 35, 36, 37, 38, 43, 44, 45, 48,
    49, 50, 52, 55, 56, 57, 63, 64, 78, 80, 82, 84, 85, 86, 92, 94, 95, 96, 97, 99, 100, 101, 103,
    104, 105, 106, 107, 108, 109, 110, 111, 112, 124, 135, 137, 155, 212, 213, 221,
];
/// Object class of the Sanctuary (E12 T8c; E12's increment 1 design note §2, ADV-OBJ-010), among
/// [`PLAIN_OBJECTS`], subclass 0, no body: two blocked tiles, the right one its entrance, entered
/// from beside or below; another player's hero standing on it is never met (ADV-OBJ-011).
pub const SANCTUARY_OBJECT: u32 = 80;
/// Object class of the Grail (E09 T75: batch TWN-8; survey `docs/rules/surveys/E09-travel-grail.md`
/// §6), among [`PLAIN_OBJECTS`], subclass 0: the writer gives it the body's radius 0, so the game
/// buries the Grail on the object's tile with no draw (`grail_place` 0x4C0870).
pub const GRAIL_OBJECT: u32 = 36;
/// Object class of the Obelisk (E09 T75: batch TWN-8; survey §4), among [`PLAIN_OBJECTS`], no body:
/// the game numbers the obelisks at the new game by their entrances (level, row, column).
pub const OBELISK_OBJECT: u32 = 57;
/// Object classes of increment 14's trades and services (E08 T128: batch E14; survey
/// `docs/rules/surveys/E08-trades.md` §1, increment 14's design note §7), among
/// [`PLAIN_OBJECTS`], each subclass 0 with no body: the Altar of Sacrifice (2), the Black Market
/// (7), the Hill Fort (35), the Trading Post (99, and 221 on snow), the War Machine Factory (106)
/// and the Freelancer's Guild (213). Every template has one visitable tile on its bottom row,
/// which it also blocks; the hero stands on it (the original's class lists, not the mask).
/// [`AB_TRADE_OBJECTS`] are refused in the RoE format.
pub const TRADE_OBJECTS: [u32; 7] = [2, 7, 35, 99, 106, 213, 221];
/// The trades of [`TRADE_OBJECTS`] that Armageddon's Blade added (E08 T128; survey
/// `E08-trades.md` §1: none on an RoE map): the Freelancer's Guild (213) and the snow Trading Post
/// (221). The writer refuses them in [`Format::RoE`].
pub const AB_TRADE_OBJECTS: [u32; 2] = [213, 221];
/// Object class of the adventure map's Tavern (E09 T34; among [`PLAIN_OBJECTS`], no body): a
/// human hires its player's two tavern offers there onto the Tavern's visitable tile (survey
/// `docs/rules/surveys/E09-tavern.md` §3).
pub const TAVERN_OBJECT: u32 = 95;
/// Object class of the Den of Thieves (E09 T34; among [`PLAIN_OBJECTS`], no body): its visit
/// opens the Thieves' Guild with everything shown (survey `E09-tavern.md` §6).
pub const DEN_OF_THIEVES_OBJECT: u32 = 97;
/// Object classes of the creature banks (E08 T119: batch E13; survey
/// `docs/rules/surveys/E08-banks.md` §1, no body in RoE, AB or SoD), among [`PLAIN_OBJECTS`]: the
/// seven banks of class 16 by subclass ([`BANK_SUBCLASSES`]: the Cyclops Stockpile 0, the Dwarven
/// Treasury 1, the Griffin Conservatory 2, the Imp Cache 3, the Medusa Stores 4, the Naga Bank 5,
/// the Dragon Fly Hive 6), the Derelict Ship (24), Dragon Utopia (25), the Crypt (84) and the
/// Shipwreck (85), each subclass 0. Every template has one visitable tile, which it also blocks;
/// the two ships stand on water.
pub const BANK_OBJECTS: [u32; 5] = [16, 24, 25, 84, 85];
/// Object class of the seven creature banks told apart by subclass (E08 T119).
pub const CREATURE_BANK_OBJECT: u32 = 16;
/// How many subclasses [`CREATURE_BANK_OBJECT`] has: the game indexes its kinds' table by the
/// subclass without a test (survey `E08-banks.md` §3), so the writer refuses a higher one.
pub const BANK_SUBCLASSES: u32 = 7;
/// Object classes of the fifteen bonus visitables (E08 T109a: batch E12; survey
/// `docs/rules/surveys/E08-garrisons-bonuses.md` §1.2, no body, subclass 0), among
/// [`PLAIN_OBJECTS`]: the Buoy (11), the Swan Pond (14), the Faerie Ring (28), the Fountain of
/// Fortune (30), the Fountain of Youth (31), the Idol of Fortune (38), the Magic Spring (48; two
/// entrances), the Magic Well (49), the Mermaids (52), the Oasis (56; two entrances), the Rally
/// Flag (64), the Sirens (92), the Stables (94), the Temple (96) and the Watering Hole (110; four
/// entrances). The Buoy, the Mermaids and the Sirens stand on water.
pub const BONUS_OBJECTS: [u32; 15] = [11, 14, 28, 30, 31, 38, 48, 49, 52, 56, 64, 92, 94, 96, 110];
/// Object class of a one-way monolith's entrance (E08 T99a; subclass the channel).
pub const MONOLITH_ONE_WAY_ENTRANCE_OBJECT: u32 = 43;
/// Object class of a one-way monolith's exit (E08 T99a; subclass the channel).
pub const MONOLITH_ONE_WAY_EXIT_OBJECT: u32 = 44;
/// Object class of a two-way monolith (E08 T99a; subclass the channel).
pub const MONOLITH_TWO_WAY_OBJECT: u32 = 45;
/// Object class of a Subterranean Gate (E08 T99a; subclass 0).
pub const SUBTERRANEAN_GATE_OBJECT: u32 = 103;
/// Object class of a Whirlpool (E08 T99a; subclass 0).
pub const WHIRLPOOL_OBJECT: u32 = 111;
/// Object class of an empty boat (subclass its type 0 to 2; E08 T67).
pub const BOAT_OBJECT: u32 = 8;
/// Object class of a town of a fixed faction (subclass = faction, `TOWNTYPE.TXT` order: Castle 0
/// … Conflux 8; E04c T5b).
pub const TOWN_OBJECT: u32 = 98;
/// Factions a town may have.
pub const FACTION_COUNT: u32 = 9;
/// Buildings a map's town lists (bits 0–40 of its six bytes; `docs/formats/h3m.md`, "Town
/// buildings").
pub const MAP_BUILDINGS: u8 = 41;
/// The largest fixed amount a pile may hold: the original keeps it in 19 bits, and setup refuses
/// more (`h3_adventure::MAX_PICKUP_AMOUNT`, mirrored here: the writer does not depend on the
/// adventure crate). Gold counts in hundreds.
const MAX_PILE_AMOUNT: u32 = 0x7_FFFF;
/// Longest string we write (the game reads a `u32` length; this keeps files sane).
const MAX_STRING: usize = 30_000;
/// Hero types banned from the random pool by default in SoD maps (the RoE Lord Haart, 4, and the
/// campaign heroes 145–155), as in the editor's default (observed in the game's own SoD maps);
/// AB's the same (E14 T7b W2: these 20 bytes in 35 of the game's 55 AB maps and 28 of its 56 SoD
/// maps).
const DEFAULT_ALLOWED_HEROES: [u8; 20] = [
    0xef, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0x01, 0x00,
];
/// An RoE map's allowed heroes: all 128 (E08 T56).
const ROE_ALLOWED_HEROES: [u8; 16] = [0xff; 16];
/// Artifacts banned from random generation by default (127–143: Vial of Dragon Blood,
/// Armageddon's Blade, the combination artifacts and the three unused ones), as in the game's
/// own SoD maps.
const DEFAULT_BANNED_ARTIFACTS: [u8; 18] = [
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0xff, 0xff,
];
/// An AB map's banned artifacts by default (E14 T7b W2): the Vial of Dragon Blood (127) and
/// Armageddon's Blade (128) in AB's 17 bytes, as in 47 of the game's 55 AB maps.
const AB_BANNED_ARTIFACTS: [u8; 17] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x01];
/// An AB hero body's spell byte for the hero type's own spells (E14 T7b W2, `docs/formats/h3m.md`:
/// `0xFF` none, `0xFE` the type's own, else that spell beside them): every one of the 164 heroes,
/// prisons and random heroes in the game's 55 AB maps.
const AB_TYPE_SPELLS: u8 = 0xfe;

/// Terrain types in map files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Terrain {
    /// Dirt.
    Dirt = 0,
    /// Sand.
    Sand = 1,
    /// Grass.
    Grass = 2,
    /// Snow.
    Snow = 3,
    /// Swamp.
    Swamp = 4,
    /// Rough.
    Rough = 5,
    /// Subterranean.
    Subterranean = 6,
    /// Lava.
    Lava = 7,
    /// Water.
    Water = 8,
    /// Rock (impassable).
    Rock = 9,
}

impl Terrain {
    /// The first of eight interior tile pictures ("view" in map files) of this terrain: a tile
    /// whose eight neighbours have its terrain shows one of them. Observed in the installation's
    /// maps (E08 T10a, every interior tile of 164 counted, four of them the user's own): dirt
    /// 21–44, sand 0–23, the six other land terrains 49–72, water 21–32, rock 0–7; the first eight
    /// of each range are by far the most common. Between two terrains the writer puts interior
    /// pictures too, which the game draws with a hard edge.
    const fn interior_view(self) -> u8 {
        match self {
            Self::Dirt | Self::Water => 21,
            Self::Sand | Self::Rock => 0,
            Self::Grass
            | Self::Snow
            | Self::Swamp
            | Self::Rough
            | Self::Subterranean
            | Self::Lava => 49,
        }
    }
}

/// An object template ("def"): picture, footprint and object class, as stored in a map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTemplate {
    /// Picture file name.
    pub def: String,
    /// Passability bits (1 = passable), 6 rows of 8, map-file bit order.
    pub passable: [u8; 6],
    /// Visitability bits (1 = visitable), same order.
    pub visitable: [u8; 6],
    /// Terrains the object may stand on (bit per terrain).
    pub terrains: u16,
    /// Editor menu terrains (bit per terrain).
    pub menu: u16,
    /// Object class (34 hero, 54 monster, …).
    pub class: u32,
    /// Object subclass (hero class, creature id, …).
    pub subclass: u32,
    /// Editor group.
    pub group: u8,
    /// Drawing priority.
    pub priority: u8,
}

impl ObjectTemplate {
    /// Parses one template line of the game's `Objects.txt` (`def`, two 48-character masks, two
    /// 9-character terrain masks, class, subclass, group, priority, separated by spaces).
    ///
    /// # Errors
    /// [`WriteError::Template`] if the line is malformed.
    pub fn from_objects_txt(line: &str) -> Result<Self, WriteError> {
        let bad = WriteError::Template;
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [
            def,
            block,
            visit,
            land,
            menu,
            class,
            subclass,
            group,
            priority,
        ] = fields[..]
        else {
            return Err(bad("an Objects.txt template needs 9 fields"));
        };
        let number = |s: &str| s.parse::<u32>().map_err(|_| bad("bad number in template"));
        let small = |s: &str| s.parse::<u8>().map_err(|_| bad("bad number in template"));
        Ok(Self {
            def: def.to_owned(),
            passable: mask_from_text(block).ok_or(bad("bad passability mask"))?,
            visitable: mask_from_text(visit).ok_or(bad("bad visitability mask"))?,
            terrains: terrain_mask_from_text(land).ok_or(bad("bad terrain mask"))?,
            menu: terrain_mask_from_text(menu).ok_or(bad("bad terrain mask"))?,
            class: number(class)?,
            subclass: number(subclass)?,
            group: small(group)?,
            priority: small(priority)?,
        })
    }

    /// The map editor's template for a hero of `class` (as in the game's own SoD maps): picture
    /// `ahNN_e.def`, one blocked and visitable tile one column left of the object's position.
    pub fn hero(class: u8) -> Self {
        Self {
            def: format!("ah{class:02}_e.def"),
            passable: [0xff, 0xff, 0xff, 0xff, 0xff, 0xbf],
            visitable: [0, 0, 0, 0, 0, 0x40],
            terrains: 0xff,
            menu: 0xff,
            class: OBJECT_HERO,
            subclass: u32::from(class),
            group: 3,
            priority: 0,
        }
    }

    /// The prison's template (E08 T138), `Objects.txt`'s one class-62 line (`AVXprsn0.def`): it
    /// blocks the object's position and the tile west of it and is visited at the position, the
    /// prison's entrance, where the freed hero appears (survey `docs/rules/surveys/E08-spells.md`
    /// §2.2); every terrain but in the editor's menus water.
    pub fn prison() -> Self {
        Self {
            def: "AVXprsn0.def".into(),
            passable: [0xff, 0xff, 0xff, 0xff, 0xff, 0x3f],
            visitable: [0, 0, 0, 0, 0, 0x80],
            terrains: 0x1ff,
            menu: 0xff,
            class: PRISON_OBJECT,
            subclass: 0,
            group: 0,
            priority: 0,
        }
    }

    /// The Market of Time's template (E08 T138), as the one shipped map that holds one writes it
    /// (`Titans Winter`, RoE: `AVXmktt0.def`; `Objects.txt` has no line for class 50): it blocks
    /// the object's position and the tile west of it and is entered at the position.
    pub fn market_of_time() -> Self {
        Self {
            def: "AVXmktt0.def".into(),
            passable: [0xff, 0xff, 0xff, 0xff, 0xff, 0x3f],
            visitable: [0, 0, 0, 0, 0, 0x80],
            terrains: 0x1ff,
            menu: 0xff,
            class: MARKET_OF_TIME_OBJECT,
            subclass: 0,
            group: 0,
            priority: 0,
        }
    }

    fn write(&self, out: &mut Out) -> Result<(), WriteError> {
        out.string(&self.def)?;
        out.bytes(&self.passable);
        out.bytes(&self.visitable);
        out.u16(self.terrains);
        out.u16(self.menu);
        out.u32(self.class);
        out.u32(self.subclass);
        out.u8(self.group);
        out.u8(self.priority);
        out.bytes(&[0; 16]);
        Ok(())
    }
}

/// `Objects.txt` masks are 48 characters, the anchor first: character `8r + c` is the tile `c`
/// columns left of and `r` rows above the bottom right corner (`docs/formats/h3m.md`, "Template
/// masks"); map files store them as 6 bytes whose bit `j` of byte `i` is character `47 − (8i + j)`
/// (VCMI `ObjectTemplate::readTxt` and `readMap` agree on this mapping).
fn mask_from_text(text: &str) -> Option<[u8; 6]> {
    let chars = text.as_bytes();
    if chars.len() != 48 || !chars.iter().all(|c| matches!(c, b'0' | b'1')) {
        return None;
    }
    let mut mask = [0u8; 6];
    for (k, byte) in mask.iter_mut().enumerate() {
        for bit in 0..8 {
            if chars[47 - (8 * k + bit)] == b'1' {
                *byte |= 1 << bit;
            }
        }
    }
    Some(mask)
}

/// A 9-character terrain mask, terrain 0 last (binary, most significant terrain first).
fn terrain_mask_from_text(text: &str) -> Option<u16> {
    if text.len() != 9 {
        return None;
    }
    u16::from_str_radix(text, 2).ok()
}

/// A player's slot in the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// A human may play it.
    pub human: bool,
    /// The computer may play it.
    pub computer: bool,
    /// Allowed towns (bit per town, Castle = bit 0, Conflux = bit 8).
    pub towns: u16,
}

/// A hero's artifacts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroArtifacts {
    /// Worn artifacts by slot (`ArtSlots.txt` order: 13–16 are the war machines Ballista, Ammo
    /// Cart, First Aid Tent, Catapult; 17 is the spell book; 18 is misc 5).
    pub worn: [Option<u16>; ARTIFACT_SLOTS],
    /// Backpack.
    pub backpack: Vec<u16>,
}

/// A hero placed on the map. Every `Option` is "use the hero type's default".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hero {
    /// Tile the hero stands on, of any terrain: the original gives a hero placed on water no boat
    /// (E08 T67: batch E8's row E8-5, survey `docs/rules/surveys/E08-sea.md` §2, D-44).
    pub tile: (u8, u8),
    /// Owning player (0 = red … 7 = pink).
    pub owner: u8,
    /// Hero type (0–155, `HOTRAITS.TXT` order).
    pub hero_type: u8,
    /// The hero type's class (0–17); decides the map picture.
    pub class: u8,
    /// Custom name.
    pub name: Option<String>,
    /// Experience.
    pub experience: Option<u32>,
    /// Secondary skills (skill id, level 1–3), at most 8.
    pub skills: Option<Vec<(u8, u8)>>,
    /// Army (creature id, count) per slot.
    pub army: Option<[Option<(u16, u16)>; ARMY_SLOTS]>,
    /// Tight formation.
    pub tight_formation: bool,
    /// Artifacts.
    pub artifacts: Option<HeroArtifacts>,
    /// Spells in the spell book (bit per spell id, 70 spells).
    pub spells: Option<[u8; 9]>,
    /// Attack, defense, power, knowledge.
    pub primary: Option<[u8; 4]>,
}

/// A prison with its prisoner (E08 T138: batch E15; increment 15's design note
/// `docs/epics/E08-design.md` §7), template [`ObjectTemplate::prison`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prison {
    /// The object's position, the prison's entrance (the template blocks it and the tile west
    /// of it).
    pub tile: (u8, u8),
    /// The prisoner: its type and body as a placed hero's (experience, skills, army, artifacts,
    /// spells, primary skills, name; every `Option` the hero type's). Its `tile`, `owner`,
    /// `class` are not written: a prison holds no owner (`0xFF`) and has one picture.
    pub prisoner: Hero,
}

/// A wandering monster placed on the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monster {
    /// Tile the monster stands on, of any terrain: on water it guards its water neighbours (E08
    /// T67: batch E8's row E8-13).
    pub tile: (u8, u8),
    /// Template (class 54 and the creature id as subclass for a fixed creature).
    pub template: ObjectTemplate,
    /// Number of creatures (0 = random).
    pub count: u16,
    /// Disposition: 0 compliant, 1 friendly, 2 aggressive, 3 hostile, 4 savage.
    pub disposition: u8,
    /// Never flees.
    pub never_flees: bool,
    /// Does not grow.
    pub fixed_count: bool,
    /// The message and treasure it gives when beaten (E08 T56: batch E7's row E7-6); `None`:
    /// none.
    pub treasure: Option<Treasure>,
}

/// A resource pile placed on the map (E08 T16b), with or without guards (E08 T22a1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pile {
    /// Tile the pile stands on.
    pub tile: (u8, u8),
    /// Template (class 79 and the resource as subclass, from `Objects.txt`).
    pub template: ObjectTemplate,
    /// Amount as the map stores it (0 = drawn when the game starts; `docs/formats/h3m.md`).
    pub amount: u32,
    /// The guards; `None`: no message and no guards.
    pub guards: Option<Guards>,
}

/// A pile's guards (E08 T22a1; ADV-PIK-004): the format keeps them in the pile's message
/// (`docs/formats/h3m.md`, "Shared parts of the bodies").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guards {
    /// The stacks (creature id, count) by slot; at least one.
    pub army: [Option<(u16, u16)>; ARMY_SLOTS],
    /// The message's text: the game shows it and asks before the battle (the engine's offer to
    /// fight); empty, the guards fight at once.
    pub question: String,
}

/// A map's underground level (E08 T22a1): a base terrain, rectangles of other terrains and the
/// objects on it, as the surface's; no roads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Underground {
    /// Terrain of every tile no patch covers.
    pub terrain: Terrain,
    /// Rectangles of other terrains; a later patch covers an earlier one.
    pub patches: Vec<Patch>,
    /// Objects on the level, written after the surface's.
    pub objects: Vec<MapObject>,
}

/// A special ground placed on the map (E04c T3): an object without a body, which heroes and
/// monsters stand on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ground {
    /// The object's position: the bottom-right tile of its picture (the picture covers the tiles
    /// to the left and above, as its `.msk` says).
    pub tile: (u8, u8),
    /// Template (a class of [`GROUND_OBJECTS`], from `Objects.txt`).
    pub template: ObjectTemplate,
}

/// An object without a body placed on the map (E08 T32a, T36a): its template alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plain {
    /// The object's position: the bottom-right tile of its picture (its masks say which tiles it
    /// blocks and where it is visited).
    pub tile: (u8, u8),
    /// Template (a class of [`PLAIN_OBJECTS`], from `Objects.txt`).
    pub template: ObjectTemplate,
}

/// A town of a fixed faction placed on the map (E04c T5b: siege experiments), without a name,
/// events or required and banned spells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Town {
    /// The object's position: the bottom-right tile of its picture. Its entrance, the one visitable
    /// tile, is two columns left of it on its row (the towns' templates in `Objects.txt`); a hero
    /// on the entrance is the town's visiting hero.
    pub tile: (u8, u8),
    /// Template (class [`TOWN_OBJECT`] and the faction as subclass, from `Objects.txt`).
    pub template: ObjectTemplate,
    /// Owning player (0 = red … 7 = pink), `None` for a neutral town.
    pub owner: Option<u8>,
    /// Garrison (creature id, count) per slot; `None` = the editor's default.
    pub garrison: Option<[Option<(u16, u16)>; ARMY_SLOTS]>,
    /// The garrison's tight formation.
    pub tight_formation: bool,
    /// Buildings.
    pub buildings: TownBuildings,
}

/// A town's buildings as a map stores them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TownBuildings {
    /// The editor's standard set, with or without a Fort.
    Standard {
        /// A Fort is built.
        fort: bool,
    },
    /// Chosen buildings: a bit per building in the map's order (bit `j` of byte `i` is building
    /// `8i + j`, below [`MAP_BUILDINGS`]; `docs/formats/h3m.md`, "Town buildings").
    Custom {
        /// Built.
        built: [u8; 6],
        /// Forbidden.
        forbidden: [u8; 6],
    },
}

/// An object placed on the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapObject {
    /// A hero.
    Hero(Hero),
    /// A wandering monster.
    Monster(Monster),
    /// A resource pile.
    Pile(Pile),
    /// A special ground.
    Ground(Ground),
    /// An object without a body (E08 T32a): a Cartographer, a tree, a Border Gate; since E08 T56
    /// increment 7's (a chest, a Corpse, the Pyramid, …), since E08 T67 increment 8's (a boat,
    /// the sea's pickups but the Ocean Bottle, a hole).
    Plain(Plain),
    /// A town of a fixed faction (E04c T5b).
    Town(Town),
    /// A town of any kind (E09 T9a): random, a main town, a name, random garrison stacks.
    AnyTown(AnyTown),
    /// A random hero (E09 T9a).
    RandomHero(RandomHero),
    /// An object that hands a visiting hero something, with its body (E08 T56; since E08 T67 an
    /// Ocean Bottle's or a sign's message).
    Reward(RewardObject),
    /// An ownable object with its body (E08 T78): a mine, an abandoned mine, a Lighthouse, a
    /// Shipyard; since E08 T89a a dwelling, since E08 T109a a garrison.
    Owned(OwnedObject),
    /// A prison with its prisoner (E08 T138).
    Prison(Prison),
}

/// A rectangle of tiles with a terrain of its own (E08 T10a: movement experiments).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patch {
    /// Terrain of the rectangle's tiles.
    pub terrain: Terrain,
    /// Top left tile (column, row).
    pub from: (u8, u8),
    /// Bottom right tile (column, row), inclusive.
    pub to: (u8, u8),
}

impl Patch {
    fn covers(&self, x: u8, y: u8) -> bool {
        (self.from.0..=self.to.0).contains(&x) && (self.from.1..=self.to.1).contains(&y)
    }
}

/// Road kinds in map files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoadKind {
    /// Dirt road.
    Dirt = 1,
    /// Gravel road.
    Gravel = 2,
    /// Cobblestone road.
    Cobblestone = 3,
}

/// A straight road from west to east on one row, at least two tiles long (E08 T10a: movement
/// experiments). Its tile pictures are the ones the game's own maps give such a road (counted
/// over 164 maps, four of them the user's own): 15 at the west end, 12 and 13 between, 15
/// mirrored at the east end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Road {
    /// Kind of road.
    pub kind: RoadKind,
    /// Row.
    pub row: u8,
    /// West end's column.
    pub from: u8,
    /// East end's column (inclusive), east of `from`.
    pub to: u8,
}

impl Road {
    /// The road's picture and mirror flags on the column `x` of its row, if it covers it.
    fn picture(&self, x: u8) -> Option<(u8, u8)> {
        match x {
            _ if x == self.from => Some((15, 0)),
            _ if x == self.to => Some((15, ROAD_MIRRORED)),
            _ if (self.from..self.to).contains(&x) => Some((12 + (x - self.from + 1) % 2, 0)),
            _ => None,
        }
    }
}

/// A tile's flag that mirrors its road picture left to right.
const ROAD_MIRRORED: u8 = 0x10;
/// A land tile's flag: water lies on one of its eight neighbours (E04c T3: every land tile next
/// to water in the game's own maps has it and no other tile does; the game reads the coast, the
/// shore battlefield's tiles, from it, batch 3b).
const COASTAL: u8 = 0x40;

/// A map: a base terrain, rectangles of other terrains, roads and objects on the surface, and
/// an underground level if it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
    /// Name shown in the scenario list.
    pub name: String,
    /// Description shown in the scenario list.
    pub description: String,
    /// Width and height (36, 72, 108 or 144).
    pub size: u8,
    /// Terrain of every tile no patch covers.
    pub terrain: Terrain,
    /// Rectangles of other terrains; a later patch covers an earlier one.
    pub patches: Vec<Patch>,
    /// Roads; no two cover the same tile.
    pub roads: Vec<Road>,
    /// Players (index = colour); `None` = nobody plays this colour.
    pub players: [Option<Player>; PLAYERS],
    /// Objects on the surface.
    pub objects: Vec<MapObject>,
    /// The underground level (E08 T22a1); `None`: the map has one level.
    pub underground: Option<Underground>,
    /// The scenario's level limit (E08 T32a; 0: none): no hero gains a level past it (HER-EXP-003;
    /// the engine counts a limit above 74 as none, A-8).
    pub level_limit: u8,
    /// The secondary skills the map bans, by their codes (0 Pathfinding … 27 First Aid, below
    /// [`SKILL_COUNT`]; E08 T36b): no level-up offers one the hero does not know (HER-LVL-003).
    pub banned_skills: Vec<u8>,
    /// The artifacts the map bans besides the editor's default ones (127 to 143; AB's 127 and
    /// 128, E14 T7b W2), by their codes below the format's artifact count (E08 T128: batch E14's
    /// E14-3; GAM-SET-003): no Black Market draws one (survey `docs/rules/surveys/E08-trades.md`
    /// §7.1). None in an RoE map, which holds no banned artifacts.
    pub banned_artifacts: Vec<u16>,
    /// The spells the map bans, by their codes below [`SPELL_COUNT`] (E09 T44: batch TWN-5's
    /// TWN-5-2; GAM-SET-003): no guild draws one (survey `docs/rules/surveys/E09-guild.md` §3.1).
    /// None in an RoE map, which holds no banned spells.
    pub banned_spells: Vec<u8>,
    /// The map's timed events (E08 T78), in the list's order: the order the game fires them in
    /// on a day (GAM-CAL-004, survey `docs/rules/surveys/E08-economy.md` §11).
    pub events: Vec<TimedEvent>,
    /// The map's alliances (E08 T89a: batch E10's row E10-6); `None`: no teams, every player on
    /// its own. The count is at least 1 and at most [`PLAYERS`], each colour's team below it.
    pub teams: Option<Teams>,
}

impl Map {
    /// Every object with its level (0 the surface, 1 the underground), the surface's first: the
    /// order they are written in.
    fn placed(&self) -> impl Iterator<Item = (u8, &MapObject)> {
        let below = self.underground.iter().flat_map(|u| &u.objects);
        self.objects
            .iter()
            .map(|o| (0, o))
            .chain(below.map(|o| (1, o)))
    }
}

/// Writes `map` as an uncompressed SoD map.
///
/// # Errors
/// [`WriteError::OutOfRange`] if a value does not fit the format or the map (tile outside the
/// map, unknown hero, too many skills, an owner without a playable player, …).
pub fn write(map: &Map) -> Result<Vec<u8>, WriteError> {
    write_with(map, &Extras::default())
}

/// Writes `map` as an uncompressed map in `format` (E08 T56: batch E7's RoE map; E14 T7b W2: an AB
/// map); in [`Format::Sod`] the bytes are [`write()`]'s.
///
/// # Errors
/// As [`write()`]; in [`Format::RoE`] also what an RoE map cannot hold: a level limit, banned
/// skills, artifacts or spells, a Conflux town, a town's required spells or alignment, a main
/// town that does not generate its hero, a random hero, a hero type, artifact or creature past
/// RoE's, a hero's spells, primary skills or fifth miscellaneous artifact, a Witch Hut's skills,
/// a town choice past the eight factions, an [`AB_TRADE_OBJECTS`] class, AB's objects (a random
/// dwelling, a vertical garrison, SoD's abandoned mine class) and a garrison not removable; in
/// [`Format::Ab`] what an AB map cannot hold: banned skills or spells, a hero's spells, primary
/// skills or fifth miscellaneous artifact, a town's alignment, an event (the map's or a town's)
/// without human players, an artifact past AB's 129.
pub fn write_in(map: &Map, format: Format) -> Result<Vec<u8>, WriteError> {
    write_all(map, &Extras::default(), format)
}

/// Writes `map` with `extras` as an uncompressed SoD map (E24 M1 T3a): the given tiles in place
/// of what the map gives them, the objects of any template after the map's own. Without extras
/// the bytes are [`write()`]'s.
///
/// # Errors
/// As [`write()`]; also a given tile off the map or given twice, an object's level or position
/// off the map (past the edges by more than its template can reach), a hero class, an owner
/// for a class without one or without a playable player; a quest of an object neither a Seer's
/// Hut nor a Quest Guard, or a quest's list longer than 255 (E24 M3 T6a2b), its texts without a
/// quest, in an RoE map or past the format's (E24 L9b).
pub fn write_with(map: &Map, extras: &Extras) -> Result<Vec<u8>, WriteError> {
    write_all(map, extras, Format::Sod)
}

fn write_all(map: &Map, extras: &Extras, format: Format) -> Result<Vec<u8>, WriteError> {
    write_laid_out(map, extras, &Layout::default(), format)
}

/// Writes `map` with `extras` as an uncompressed map in `format`, laid out as `layout` says (E14
/// T7b, survey `docs/rules/surveys/E14-generator.md` §3.3.3): the objects in its order with its
/// identifiers, its template table, its Seer's Huts' rewards, its banned artifacts, its main
/// towns and its unused colours' allowed towns. With [`Layout::default`] the bytes are
/// [`write_with`]'s (in [`Format::Sod`]) and [`write_in`]'s (without extras).
///
/// # Errors
/// As [`write_with`] and [`write_in`]; also an object list that does not name every placed and
/// extra object exactly once, an object whose template is in no entry of a given table, a reward
/// of an object without a quest or not a Seer's Hut, or with a code the format cannot hold, a
/// banned artifact past the format's count or a set given with [`Map::banned_artifacts`], a main
/// town for a colour nobody plays or with a main town of its own, of an object not a town or
/// with its entrance off the map, an unused colour's allowed towns for a colour that plays; in
/// [`Format::RoE`] also a banned artifact, allowed towns past eight factions, a given main town
/// that does not generate its hero, a Seer's Hut's quest not one artifact and a quest's artifact
/// or creature past RoE's (E14 T7b W2: an extra object is written in the format's layout).
pub fn write_laid_out(
    map: &Map,
    extras: &Extras,
    layout: &Layout,
    format: Format,
) -> Result<Vec<u8>, WriteError> {
    write_with_conditions(map, extras, layout, format, Conditions::default())
}

/// The scenario's conditions a map's header holds (E10 T10b1a, decision 47 pulled them from
/// T10c; increment 2's design note §35): the victory and the loss as the reader reads them
/// (`docs/formats/h3m.md`), the standard ones by default. Their tiles are written as given: the
/// import refuses one that names no town, hero or monster (GAM-VIC-001). Apart from [`Extras`]
/// and [`Layout`], which other lanes build field by field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Conditions {
    /// The victory.
    pub victory: Victory,
    /// The loss beside the standard one.
    pub loss: Loss,
}

/// [`write_laid_out`] with the scenario's `conditions` in the header (E10 T10b1a): with the
/// standard ones, its bytes.
///
/// # Errors
/// As [`write_laid_out`]; also a victory naming an artifact or creature code past the format's,
/// a transported artifact past it, a resource past the seven, or a negative count or amount.
pub fn write_with_conditions(
    map: &Map,
    extras: &Extras,
    layout: &Layout,
    format: Format,
    conditions: Conditions,
) -> Result<Vec<u8>, WriteError> {
    let codes = Codes {
        roe_conflux: layout.roe_conflux,
        ..Codes::of(format)
    };
    validate(map, &codes)?;
    extras::validate(map, extras, &codes)?;
    let plan = layout::plan(map, extras, layout, &codes)?;
    let ab = format.at_least_ab();
    let sod = format == Format::Sod;
    let mut out = Out(Vec::new(), format);
    out.u32(format.version().code());
    out.bool(map.players.iter().any(Option::is_some));
    out.u32(u32::from(map.size));
    out.bool(map.underground.is_some());
    out.string(&map.name)?;
    out.string(&map.description)?;
    out.u8(1); // difficulty: normal
    if ab {
        out.u8(map.level_limit);
    }
    for (colour, player) in map.players.iter().enumerate() {
        let given = PlayerLayout {
            main_town: plan.main_towns[colour].as_ref(),
            unused_towns: layout.unused_towns[colour],
        };
        write_colour(&mut out, map, colour, player.as_ref(), given)?;
    }
    write_victory(&mut out, &codes, conditions.victory)?;
    write_loss(&mut out, conditions.loss);
    match &map.teams {
        None => out.u8(0),
        Some(teams) => {
            out.u8(teams.count);
            out.bytes(&teams.of_player);
        }
    }
    if ab {
        out.bytes(&without_prisoners(map, DEFAULT_ALLOWED_HEROES));
        out.u32(0); // no campaign hero placeholders
    } else {
        out.bytes(&without_prisoners(map, ROE_ALLOWED_HEROES));
    }
    if sod {
        out.u8(0); // no disposed heroes
    }
    out.bytes(&[0; 31]); // map options (unused)
    if ab {
        // A given set replaces the editor's default (the map's own are then none, checked); the
        // format's bytes (AB 17, SoD 18) hold its artifacts' bits.
        let mut banned = match (layout.banned_artifacts.is_some(), format) {
            (false, Format::Sod) => DEFAULT_BANNED_ARTIFACTS.to_vec(),
            (false, _) => AB_BANNED_ARTIFACTS.to_vec(),
            (true, _) => vec![0; codes.artifacts.div_ceil(8)],
        };
        let given = layout.banned_artifacts.iter().flatten();
        for &code in map.banned_artifacts.iter().chain(given) {
            banned[usize::from(code / 8)] |= 1 << (code % 8);
        }
        out.bytes(&banned);
    }
    if sod {
        out.bytes(&town::spell_bits(&map.banned_spells));
        let mut banned = [0u8; SKILL_COUNT.div_ceil(8) as usize];
        for &code in &map.banned_skills {
            banned[usize::from(code / 8)] |= 1 << (code % 8);
        }
        out.bytes(&banned);
    }
    out.u32(0); // no rumors
    if sod {
        // No customised hero type but those given a biography: its text alone, the type's sex.
        for code in 0..HERO_COUNT {
            let biography = extras.biographies.get(&code);
            out.bool(biography.is_some());
            if let Some(text) = biography {
                out.bytes(&[0; 3]); // no experience, skills or artifacts
                out.bool(true);
                out.string(text)?;
                out.u8(0xff);
                out.bytes(&[0; 2]); // no spells or primary skills
            }
        }
    }
    let surface = Level {
        base: map.terrain,
        patches: &map.patches,
        roads: &map.roads,
        given: &extras::given_tiles(map, extras, 0),
    };
    write_terrain(&mut out, map.size, &surface);
    if let Some(underground) = &map.underground {
        let below = Level {
            base: underground.terrain,
            patches: &underground.patches,
            roads: &[],
            given: &extras::given_tiles(map, extras, 1),
        };
        write_terrain(&mut out, map.size, &below);
    }
    out.u32(len32(plan.templates.len()));
    for template in plan.templates.iter() {
        template.write(&mut out)?;
    }
    out.u32(len32(plan.objects.len()));
    for entry in &plan.objects {
        let identifier = entry.identifier;
        match entry.object {
            layout::Written::Placed(level, object) => {
                let (x, y) = position(object);
                out.bytes(&[x, y, level]);
                out.u32(entry.template);
                out.bytes(&[0; 5]);
                write_placed(&mut out, object, identifier)?;
            }
            layout::Written::Extra(index, object) => {
                let (x, y) = object.tile;
                out.bytes(&[x, y, object.level]);
                out.u32(entry.template);
                out.bytes(&[0; 5]);
                let texts = extras.quest_texts.get(&index);
                let quest = extras.quests.get(&index).map(|mission| (mission, texts));
                let reward = layout.rewards.get(&index);
                extras::write_empty_body(&mut out, object, identifier, quest, reward)?;
            }
        }
    }
    economy::write_events(&mut out, &map.events)?;
    Ok(out.0)
}

/// A placed object's body; `identifier` where it has one.
fn write_placed(out: &mut Out, object: &MapObject, identifier: u32) -> Result<(), WriteError> {
    match object {
        MapObject::Hero(hero) => write_hero(out, hero, identifier)?,
        MapObject::Monster(monster) => write_monster(out, monster, identifier)?,
        MapObject::Pile(pile) => write_pile(out, pile)?,
        // The Grail's radius 0 (E09 T75): the Grail lies on the object's tile.
        MapObject::Plain(plain) if plain.template.class == GRAIL_OBJECT => out.u32(0),
        MapObject::Ground(_) | MapObject::Plain(_) => {} // no body
        MapObject::Town(town) => write_town(out, town, identifier),
        MapObject::AnyTown(town) => town::write_body(out, town, identifier)?,
        MapObject::RandomHero(hero) => town::write_hero(out, hero, identifier)?,
        MapObject::Reward(reward) => rewards::write_body(out, &reward.body)?,
        MapObject::Owned(owned) => economy::write_body(out, owned.body),
        MapObject::Prison(prison) => {
            let prisoner = Hero {
                owner: NO_OWNER,
                ..prison.prisoner.clone()
            };
            write_hero(out, &prisoner, identifier)?;
        }
    }
    Ok(())
}

/// Wraps `data` in a gzip stream (RFC 1952), the way the game stores maps.
pub fn gzip(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
    out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec(data, 9));
    out.extend_from_slice(&crc32(data).to_le_bytes());
    // ISIZE is the length modulo 2^32 (RFC 1952 §2.3.1).
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out
}

fn out_of_range(what: &'static str, value: impl TryInto<u64>) -> WriteError {
    WriteError::OutOfRange {
        what,
        value: value.try_into().unwrap_or(u64::MAX),
    }
}

fn validate(map: &Map, codes: &Codes) -> Result<(), WriteError> {
    if ![36, 72, 108, 144].contains(&map.size) {
        return Err(out_of_range("map size", map.size));
    }
    if let Some(&code) = map.banned_skills.iter().find(|&&code| code >= SKILL_COUNT) {
        return Err(out_of_range("banned skill", code));
    }
    if map.level_limit != 0 {
        codes.since_ab("level limit in an RoE map", map.level_limit)?;
    }
    if let Some(&code) = map.banned_skills.first() {
        codes.since_sod("banned skill in an RoE map", code)?;
    }
    if let Some(&code) = map
        .banned_artifacts
        .iter()
        .find(|&&code| usize::from(code) >= codes.artifacts)
    {
        return Err(out_of_range("banned artifact", code));
    }
    if let Some(&code) = map.banned_artifacts.first() {
        codes.since_ab("banned artifact in an RoE map", code)?;
    }
    if let Some(&code) = map.banned_spells.iter().find(|&&code| code >= SPELL_COUNT) {
        return Err(out_of_range("banned spell", code));
    }
    if let Some(&code) = map.banned_spells.first() {
        codes.since_sod("banned spell in an RoE map", code)?;
    }
    for player in map.players.iter().flatten() {
        if player.towns >> 8 != 0 {
            codes.since_ab("allowed towns in an RoE map (eight factions)", player.towns)?;
        }
    }
    let below = map.underground.iter().flat_map(|u| &u.patches);
    for patch in map.patches.iter().chain(below) {
        if patch.from.0 > patch.to.0 || patch.from.1 > patch.to.1 {
            return Err(out_of_range("patch corners (from after to)", patch.from.0));
        }
        if patch.to.0 >= map.size || patch.to.1 >= map.size {
            return Err(out_of_range(
                "patch tile",
                u64::from(patch.to.0) << 8 | u64::from(patch.to.1),
            ));
        }
    }
    for (index, road) in map.roads.iter().enumerate() {
        if road.from >= road.to || road.to >= map.size || road.row >= map.size {
            return Err(out_of_range("road (west end, east end, row)", road.to));
        }
        let overlaps =
            |other: &Road| other.row == road.row && other.from <= road.to && road.from <= other.to;
        if map.roads[..index].iter().any(overlaps) {
            return Err(out_of_range("road over another road (row)", road.row));
        }
    }
    for (_, object) in map.placed() {
        let (x, y) = match object {
            MapObject::Hero(hero) => hero.tile,
            MapObject::Monster(monster) => monster.tile,
            MapObject::Pile(pile) => pile.tile,
            MapObject::Ground(ground) => ground.tile,
            MapObject::Plain(plain) => plain.tile,
            MapObject::Town(town) => town.tile,
            MapObject::AnyTown(town) => town.tile,
            MapObject::RandomHero(hero) => hero.tile,
            MapObject::Reward(reward) => reward.tile,
            MapObject::Owned(owned) => owned.tile,
            MapObject::Prison(prison) => prison.tile,
        };
        if x >= map.size || y >= map.size {
            return Err(out_of_range(
                "object tile",
                u64::from(x) << 8 | u64::from(y),
            ));
        }
        match object {
            MapObject::Hero(hero) => validate_hero(map, hero, codes)?,
            MapObject::Monster(monster) => validate_monster(monster, codes)?,
            MapObject::Pile(pile) => validate_pile(pile, codes)?,
            MapObject::Ground(ground) => validate_ground(ground)?,
            MapObject::Plain(plain) => validate_plain(plain, codes)?,
            MapObject::Town(town) => validate_town(map, town, codes)?,
            MapObject::AnyTown(town) => town::validate(map, town, codes)?,
            MapObject::RandomHero(hero) => town::validate_hero(map, hero, codes)?,
            MapObject::Reward(reward) => rewards::validate(reward, codes)?,
            MapObject::Owned(owned) => economy::validate(map, owned, codes)?,
            MapObject::Prison(prison) => validate_body(&prison.prisoner, codes)?,
        }
    }
    town::validate_main_towns(map)?;
    for event in &map.events {
        economy::validate_event(event, codes)?;
    }
    if let Some(teams) = &map.teams {
        if teams.count == 0 || usize::from(teams.count) > PLAYERS {
            return Err(out_of_range("team count", teams.count));
        }
        if let Some(&team) = teams.of_player.iter().find(|&&t| t >= teams.count) {
            return Err(out_of_range("team (past the count)", team));
        }
    }
    Ok(())
}

fn validate_hero(map: &Map, hero: &Hero, codes: &Codes) -> Result<(), WriteError> {
    if map
        .players
        .get(usize::from(hero.owner))
        .and_then(Option::as_ref)
        .is_none()
    {
        return Err(out_of_range("hero owner (no playable player)", hero.owner));
    }
    if hero.class >= HERO_CLASS_COUNT {
        return Err(out_of_range("hero class", hero.class));
    }
    // The hero's object position is one column right of its tile.
    if hero.tile.0.checked_add(1).is_none_or(|x| x >= map.size) {
        return Err(out_of_range("hero tile (last column)", hero.tile.0));
    }
    validate_body(hero, codes)
}

/// A hero's body, a placed hero's or a prisoner's (E08 T138): its type, the RoE refusals, the
/// skills, the army and the artifacts.
fn validate_body(hero: &Hero, codes: &Codes) -> Result<(), WriteError> {
    if usize::from(hero.hero_type) >= codes.heroes {
        return Err(out_of_range("hero type", hero.hero_type));
    }
    if hero.spells.is_some() {
        codes.since_sod("hero spells in an RoE map", hero.hero_type)?;
    }
    if hero.primary.is_some() {
        codes.since_sod("hero primary skills in an RoE map", hero.hero_type)?;
    }
    if let Some(skills) = &hero.skills {
        if skills.len() > 8 {
            return Err(out_of_range("secondary skill count", skills.len()));
        }
        for &(skill, level) in skills {
            codes.skill(skill, level)?;
        }
    }
    if let Some(army) = &hero.army {
        codes.army(army)?;
    }
    if let Some(artifacts) = &hero.artifacts {
        if let Some(&artifact) = artifacts.worn[codes.slots..].iter().flatten().next() {
            codes.since_sod("artifact at misc 5 in an RoE map", artifact)?;
        }
        let worn = artifacts.worn.iter().flatten();
        for &artifact in worn.chain(&artifacts.backpack) {
            codes.artifact(artifact)?;
        }
        if artifacts.backpack.len() > 64 {
            return Err(out_of_range("backpack size", artifacts.backpack.len()));
        }
    }
    Ok(())
}

fn validate_monster(monster: &Monster, codes: &Codes) -> Result<(), WriteError> {
    if !MONSTER_OBJECTS.contains(&monster.template.class) {
        return Err(out_of_range("monster object class", monster.template.class));
    }
    if monster.disposition > 4 {
        return Err(out_of_range("monster disposition", monster.disposition));
    }
    if monster.template.class == MONSTER_OBJECTS[0]
        && u16::try_from(monster.template.subclass).map_or(true, |c| c >= codes.creatures)
    {
        return Err(out_of_range("creature", monster.template.subclass));
    }
    monster
        .treasure
        .as_ref()
        .map_or(Ok(()), |t| rewards::validate_treasure(t, codes))
}

fn validate_pile(pile: &Pile, codes: &Codes) -> Result<(), WriteError> {
    if pile.template.class != PILE_OBJECT {
        return Err(out_of_range("pile object class", pile.template.class));
    }
    if pile.template.subclass >= RESOURCE_COUNT {
        return Err(out_of_range("pile resource", pile.template.subclass));
    }
    if pile.amount > MAX_PILE_AMOUNT {
        return Err(out_of_range("pile amount", pile.amount));
    }
    if let Some(guards) = &pile.guards {
        if guards.army.iter().all(Option::is_none) {
            return Err(out_of_range("pile guards (no stack)", 0u8));
        }
        codes.army(&guards.army)?;
    }
    Ok(())
}

fn validate_ground(ground: &Ground) -> Result<(), WriteError> {
    if GROUND_OBJECTS.contains(&ground.template.class) {
        Ok(())
    } else {
        Err(out_of_range("ground object class", ground.template.class))
    }
}

fn validate_plain(plain: &Plain, codes: &Codes) -> Result<(), WriteError> {
    let template = &plain.template;
    if !PLAIN_OBJECTS.contains(&template.class) {
        Err(out_of_range("plain object class", template.class))
    } else if template.class == CREATURE_BANK_OBJECT && template.subclass >= BANK_SUBCLASSES {
        Err(out_of_range("creature bank subclass", template.subclass))
    } else if template.class == MARKET_OF_TIME_OBJECT && template.subclass != 0 {
        Err(out_of_range("Market of Time subclass", template.subclass))
    } else if template.class == SANCTUARY_OBJECT && template.subclass != 0 {
        Err(out_of_range("Sanctuary subclass", template.subclass))
    } else if template.class == GRAIL_OBJECT && template.subclass != 0 {
        // Subclass 1000 and above reads with no body (the reader's `Body::Grail`).
        Err(out_of_range("Grail subclass", template.subclass))
    } else if AB_TRADE_OBJECTS.contains(&template.class) {
        codes.since_ab("an AB trade in an RoE map", template.class)
    } else {
        Ok(())
    }
}

fn validate_town(map: &Map, town: &Town, codes: &Codes) -> Result<(), WriteError> {
    if town.template.class != TOWN_OBJECT {
        return Err(out_of_range("town object class", town.template.class));
    }
    town::validate(map, &AnyTown::from(town), codes)
}

/// A colour's header record as the writer's own layout writes it.
#[cfg(test)]
fn write_player(
    out: &mut Out,
    map: &Map,
    colour: usize,
    player: Option<&Player>,
) -> Result<(), WriteError> {
    write_colour(out, map, colour, player, PlayerLayout::default())
}

/// What a [`Layout`] gives a colour's header record (E14 T7b): its main town and, for a colour
/// nobody plays, its allowed towns (checked).
#[derive(Default, Clone, Copy)]
struct PlayerLayout<'a> {
    /// The main town in place of the colour's own.
    main_town: Option<&'a town::HeaderTown>,
    /// The allowed towns of a colour nobody plays.
    unused_towns: u16,
}

/// The scenario's victory record (E10 T10b1a; `docs/formats/h3m.md`, the reader's `victory`):
/// `0xFF` for the standard one, else the goal's code, the two flags and the goal's fields, an
/// artifact or creature code one byte in RoE and two from AB on, a transported artifact one byte
/// in every version, a tile as its three bytes.
///
/// # Errors
/// [`WriteError::OutOfRange`] for an artifact or creature code past the format's, a transported
/// artifact past 255, a resource past the seven, or a negative count or amount.
fn write_victory(out: &mut Out, codes: &Codes, victory: Victory) -> Result<(), WriteError> {
    let Victory::Special {
        allow_standard,
        applies_to_ai,
        goal,
    } = victory
    else {
        out.u8(0xff);
        return Ok(());
    };
    let amount = |what, value: i32| {
        u32::try_from(value)
            .map(|_| ())
            .map_err(|_| out_of_range(what, value.unsigned_abs()))
    };
    match goal {
        VictoryGoal::AcquireArtifact { artifact } => codes.artifact(artifact)?,
        VictoryGoal::AccumulateCreatures { creature, count } => {
            codes.creature(creature)?;
            amount("victory creature count", count)?;
        }
        VictoryGoal::AccumulateResources {
            resource,
            amount: value,
        } => {
            if u32::from(resource) >= RESOURCE_COUNT {
                return Err(out_of_range("victory resource", resource));
            }
            amount("victory resource amount", value)?;
        }
        VictoryGoal::TransportArtifact { artifact, .. } => codes.artifact(artifact)?,
        VictoryGoal::UpgradeTown { .. }
        | VictoryGoal::BuildGrail { .. }
        | VictoryGoal::DefeatHero { .. }
        | VictoryGoal::CaptureTown { .. }
        | VictoryGoal::DefeatMonster { .. }
        | VictoryGoal::FlagDwellings
        | VictoryGoal::FlagMines => {}
    }
    let pos = |out: &mut Out, pos: Pos| out.bytes(&[pos.x, pos.y, pos.z]);
    let code = match goal {
        VictoryGoal::AcquireArtifact { .. } => 0,
        VictoryGoal::AccumulateCreatures { .. } => 1,
        VictoryGoal::AccumulateResources { .. } => 2,
        VictoryGoal::UpgradeTown { .. } => 3,
        VictoryGoal::BuildGrail { .. } => 4,
        VictoryGoal::DefeatHero { .. } => 5,
        VictoryGoal::CaptureTown { .. } => 6,
        VictoryGoal::DefeatMonster { .. } => 7,
        VictoryGoal::FlagDwellings => 8,
        VictoryGoal::FlagMines => 9,
        VictoryGoal::TransportArtifact { .. } => 10,
    };
    out.u8(code);
    out.bool(allow_standard);
    out.bool(applies_to_ai);
    match goal {
        VictoryGoal::AcquireArtifact { artifact } => out.code(Some(artifact)),
        VictoryGoal::AccumulateCreatures { creature, count } => {
            out.code(Some(creature));
            out.bytes(&count.to_le_bytes());
        }
        VictoryGoal::AccumulateResources { resource, amount } => {
            out.u8(resource);
            out.bytes(&amount.to_le_bytes());
        }
        VictoryGoal::UpgradeTown {
            pos: at,
            hall,
            castle,
        } => {
            pos(out, at);
            out.u8(hall);
            out.u8(castle);
        }
        VictoryGoal::BuildGrail { pos: at }
        | VictoryGoal::DefeatHero { pos: at }
        | VictoryGoal::CaptureTown { pos: at }
        | VictoryGoal::DefeatMonster { pos: at } => pos(out, at),
        VictoryGoal::FlagDwellings | VictoryGoal::FlagMines => {}
        VictoryGoal::TransportArtifact { artifact, pos: at } => {
            out.u8(artifact);
            pos(out, at);
        }
    }
    Ok(())
}

/// The scenario's loss record (E10 T10b1a; the reader's `loss`): `0xFF` for the standard one,
/// else its code and a tile's three bytes or the days.
fn write_loss(out: &mut Out, loss: Loss) {
    match loss {
        Loss::Standard => out.u8(0xff),
        Loss::LoseTown { pos } | Loss::LoseHero { pos } => {
            out.u8(u8::from(matches!(loss, Loss::LoseHero { .. })));
            out.bytes(&[pos.x, pos.y, pos.z]);
        }
        Loss::TimeExpires { days } => {
            out.u8(2);
            out.u16(days);
        }
    }
}

/// A colour's header record.
fn write_colour(
    out: &mut Out,
    map: &Map,
    colour: usize,
    player: Option<&Player>,
    given: PlayerLayout<'_>,
) -> Result<(), WriteError> {
    let ab = out.1.at_least_ab();
    let sod = out.1 == Format::Sod;
    let Some(player) = player else {
        // Nobody plays this colour: the game skips 13 bytes (AB: 12, RoE: 6); the editor writes
        // the fields of an empty player there (no town, no main hero), the generator its allowed
        // towns where they are for a player (E14 T7b; RoE's one byte, checked).
        let [low, high] = given.unused_towns.to_le_bytes();
        match out.1 {
            Format::RoE => out.bytes(&[0, 0, 0, low, 0, 0, 0, 0xff]),
            Format::Ab => out.bytes(&[0, 0, 0, low, high, 0, 0, 0, 0xff, 0, 0, 0, 0, 0]),
            Format::Sod => out.bytes(&[0, 0, 0, 0, low, high, 0, 0, 0, 0xff, 0, 0, 0, 0, 0]),
        }
        return Ok(());
    };
    out.bool(player.human);
    out.bool(player.computer);
    out.u8(0); // AI tactic: random
    if sod {
        out.u8(0); // town choice not offered
    }
    if ab {
        out.u16(player.towns);
    } else {
        // Eight factions in one byte (checked).
        out.u8(player.towns.to_le_bytes()[0]);
    }
    out.bool(false); // town not random
    let colour_code = u8::try_from(colour).unwrap_or(u8::MAX);
    town::write_main_town(out, map, colour_code, given.main_town);
    let heroes: Vec<u8> = map
        .placed()
        .filter_map(|(_, object)| match object {
            MapObject::Hero(hero) if usize::from(hero.owner) == colour => Some(hero.hero_type),
            _ => None,
        })
        .collect();
    out.bool(false); // no random hero
    match heroes.first() {
        Some(&main) => {
            out.u8(main);
            out.u8(0xff); // portrait of the hero type
            out.string("")?; // name of the hero type
        }
        None => out.u8(0xff),
    }
    if ab {
        out.u8(0); // unknown, always 0 in the game's maps
        out.u32(len32(heroes.len()));
        for hero in heroes {
            out.u8(hero);
            out.string("")?;
        }
    }
    Ok(())
}

/// What one level's tiles are made of.
struct Level<'a> {
    /// The terrain of every tile nothing else covers.
    base: Terrain,
    /// Rectangles of other terrains; a later one covers an earlier one.
    patches: &'a [Patch],
    /// Roads.
    roads: &'a [Road],
    /// Tiles as given (E24 M1 T3a), by tile row by row: over all the rest.
    given: &'a [Option<GivenTile>],
}

/// One level's tiles, row by row: its base terrain, the patches over it, the roads on it, the
/// tiles given as they are.
fn write_terrain(out: &mut Out, side: u8, level: &Level<'_>) {
    let size = usize::from(side);
    let given = |x: u8, y: u8| level.given[usize::from(y) * size + usize::from(x)];
    let terrain_at = |x: u8, y: u8| match given(x, y) {
        Some(tile) => tile.terrain,
        None => level
            .patches
            .iter()
            .rev()
            .find(|patch| patch.covers(x, y))
            .map_or(level.base, |patch| patch.terrain),
    };
    let coastal = |x: u8, y: u8| {
        let near = |c: u8| c.saturating_sub(1)..=c.saturating_add(1).min(side - 1);
        near(y).any(|ny| near(x).any(|nx| terrain_at(nx, ny) == Terrain::Water))
    };
    for (index, (y, x)) in (0..side)
        .flat_map(|y| (0..side).map(move |x| (y, x)))
        .enumerate()
    {
        if let Some(tile) = given(x, y) {
            out.bytes(&extras::tile_bytes(&tile));
            continue;
        }
        let terrain = terrain_at(x, y);
        // A deterministic spread over the eight interior pictures (the editor picks randomly).
        let variant = ((index * 7 + index / size * 3) % 8) as u8;
        let road = level
            .roads
            .iter()
            .filter(|road| road.row == y)
            .find_map(|road| Some((road.kind as u8, road.picture(x)?)));
        let (kind, (picture, mut flags)) = road.unwrap_or((0, (0, 0)));
        if terrain != Terrain::Water && coastal(x, y) {
            flags |= COASTAL;
        }
        out.bytes(&[
            terrain as u8,
            terrain.interior_view() + variant,
            0,
            0,
            kind,
            picture,
            flags,
        ]);
    }
}

fn object_template(object: &MapObject) -> ObjectTemplate {
    match object {
        MapObject::Hero(hero) => ObjectTemplate::hero(hero.class),
        MapObject::Monster(monster) => monster.template.clone(),
        MapObject::Pile(pile) => pile.template.clone(),
        MapObject::Ground(ground) => ground.template.clone(),
        MapObject::Plain(plain) => plain.template.clone(),
        MapObject::Town(town) => town.template.clone(),
        MapObject::AnyTown(town) => town.template.clone(),
        MapObject::RandomHero(_) => ObjectTemplate::random_hero(),
        MapObject::Reward(reward) => reward.template.clone(),
        MapObject::Owned(owned) => owned.template.clone(),
        MapObject::Prison(_) => ObjectTemplate::prison(),
    }
}

/// Distinct templates in order of first use: the map's objects', then the extra objects'.
fn templates(map: &Map, extras: &Extras) -> Vec<ObjectTemplate> {
    let mut templates: Vec<ObjectTemplate> = Vec::new();
    let extra = extras.objects.iter().map(|o| o.template.clone());
    for template in map.placed().map(|(_, o)| object_template(o)).chain(extra) {
        if !templates.contains(&template) {
            templates.push(template);
        }
    }
    templates
}

/// The object's position in the file: the bottom-right corner of its picture. A hero's picture
/// has the hero one column left of that corner (template `ahNN_e.def`).
fn position(object: &MapObject) -> (u8, u8) {
    match object {
        MapObject::Hero(hero) => (hero.tile.0.saturating_add(1), hero.tile.1),
        MapObject::Monster(monster) => monster.tile,
        MapObject::Pile(pile) => pile.tile,
        MapObject::Ground(ground) => ground.tile,
        MapObject::Plain(plain) => plain.tile,
        MapObject::Town(town) => town.tile,
        MapObject::AnyTown(town) => town.tile,
        MapObject::RandomHero(hero) => (hero.tile.0.saturating_add(1), hero.tile.1),
        MapObject::Reward(reward) => reward.tile,
        MapObject::Owned(owned) => owned.tile,
        MapObject::Prison(prison) => prison.tile,
    }
}

/// A hero's body; RoE's has no identifier, always an experience (0 for the hero type's own), one
/// byte per code, 18 artifact slots and nothing after the patrol but the unused bytes (spells and
/// primary skills were refused). AB's (E14 T7b W2) has RoE's experience and 18 slots, two-byte
/// codes, the identifier, the biography and sex after the patrol and one spell byte (the type's
/// own, [`AB_TYPE_SPELLS`]) where SoD has its spells and primary skills (refused).
fn write_hero(out: &mut Out, hero: &Hero, identifier: u32) -> Result<(), WriteError> {
    let ab = out.1.at_least_ab();
    let sod = out.1 == Format::Sod;
    if ab {
        out.u32(identifier);
    }
    out.u8(hero.owner);
    out.u8(hero.hero_type);
    out.bool(hero.name.is_some());
    if let Some(name) = &hero.name {
        out.string(name)?;
    }
    if sod {
        out.bool(hero.experience.is_some());
    }
    if let Some(experience) = hero.experience.or((!sod).then_some(0)) {
        out.u32(experience);
    }
    out.bool(false); // no custom portrait
    out.bool(hero.skills.is_some());
    if let Some(skills) = &hero.skills {
        out.u32(len32(skills.len()));
        for &(skill, level) in skills {
            out.bytes(&[skill, level]);
        }
    }
    out.bool(hero.army.is_some());
    if let Some(army) = &hero.army {
        write_army(out, army);
    }
    out.bool(hero.tight_formation);
    out.bool(hero.artifacts.is_some());
    if let Some(artifacts) = &hero.artifacts {
        let slots = Codes::of(out.1).slots;
        for &slot in &artifacts.worn[..slots] {
            out.code(slot);
        }
        out.u16(u16::try_from(artifacts.backpack.len()).unwrap_or(u16::MAX));
        for &artifact in &artifacts.backpack {
            out.code(Some(artifact));
        }
    }
    out.u8(0xff); // no patrol
    if ab {
        out.bool(false); // no custom biography
        out.u8(0xff); // sex of the hero type
    }
    if out.1 == Format::Ab {
        out.u8(AB_TYPE_SPELLS);
    }
    if sod {
        out.bool(hero.spells.is_some());
        if let Some(spells) = &hero.spells {
            out.bytes(spells);
        }
        out.bool(hero.primary.is_some());
        if let Some(primary) = &hero.primary {
            out.bytes(primary);
        }
    }
    out.bytes(&[0; 16]);
    Ok(())
}

/// A monster's body; RoE's has no identifier.
fn write_monster(out: &mut Out, monster: &Monster, identifier: u32) -> Result<(), WriteError> {
    if out.1.at_least_ab() {
        out.u32(identifier);
    }
    out.u16(monster.count);
    out.u8(monster.disposition);
    rewards::write_treasure(out, monster.treasure.as_ref())?;
    out.bool(monster.never_flees);
    out.bool(monster.fixed_count);
    out.bytes(&[0, 0]);
    Ok(())
}

/// A pile's body (`docs/formats/h3m.md`, classes 76 and 79): the message (unguarded: none;
/// guarded: its text, the guards' flag and army, 4 unused bytes), the amount and 4 unused bytes.
fn write_pile(out: &mut Out, pile: &Pile) -> Result<(), WriteError> {
    out.bool(pile.guards.is_some());
    if let Some(guards) = &pile.guards {
        out.string(&guards.question)?;
        out.bool(true);
        write_army(out, &guards.army);
        out.bytes(&[0; 4]);
    }
    out.u32(pile.amount);
    out.bytes(&[0; 4]);
    Ok(())
}

/// An army's seven slots, the format's "none" code for an empty one.
fn write_army(out: &mut Out, army: &[Option<(u16, u16)>; ARMY_SLOTS]) {
    out.army(army);
}

/// A town of a fixed faction's body (`docs/formats/h3m.md`, classes 77 and 98): no name, no
/// required or banned spells, no events, the alignment of its owner.
fn write_town(out: &mut Out, town: &Town, identifier: u32) {
    town::write_unnamed(out, town, identifier);
}

/// The size in tiles (width, height) of a special ground's picture, as the import takes it (E08
/// T138: the experiments' check of a hero's ground): its `.msk`'s, else 1 × 1.
pub fn ground_size(template: &ObjectTemplate) -> (u8, u8) {
    crate::import::codes::ground_size(template.def.as_bytes())
}

/// The allowed heroes without the prisoners' types (E08 T138): the editor clears a prisoner's
/// type in its map's pool (survey `docs/rules/surveys/E08-spells.md` §1: no shipped map allows a
/// prisoner's type).
fn without_prisoners<const N: usize>(map: &Map, mut allowed: [u8; N]) -> [u8; N] {
    for (_, object) in map.placed() {
        if let MapObject::Prison(prison) = object {
            let code = usize::from(prison.prisoner.hero_type);
            if let Some(byte) = allowed.get_mut(code / 8) {
                *byte &= !(1 << (code % 8));
            }
        }
    }
    allowed
}

fn len32(len: usize) -> u32 {
    u32::try_from(len).unwrap_or(u32::MAX)
}

/// Little-endian output buffer and the format it writes.
#[derive(Default)]
struct Out(Vec<u8>, Format);

impl Out {
    /// An artifact or creature code: one byte in RoE (`0xFF` none), two from AB on (`0xFFFF`
    /// none). The codes were checked to fit.
    fn code(&mut self, code: Option<u16>) {
        match self.1 {
            Format::RoE => self.u8(code.map_or(0xff, |c| c.to_le_bytes()[0])),
            Format::Ab | Format::Sod => self.u16(code.unwrap_or(0xffff)),
        }
    }
    /// An army's seven slots: a code and a count each.
    fn army(&mut self, army: &[Option<(u16, u16)>; ARMY_SLOTS]) {
        for slot in army {
            self.code(slot.map(|(creature, _)| creature));
            self.u16(slot.map_or(0, |(_, count)| count));
        }
    }
    fn u8(&mut self, value: u8) {
        self.0.push(value);
    }
    fn bool(&mut self, value: bool) {
        self.0.push(u8::from(value));
    }
    fn u16(&mut self, value: u16) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }
    fn u32(&mut self, value: u32) {
        self.0.extend_from_slice(&value.to_le_bytes());
    }
    fn bytes(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
    /// A length-prefixed Windows-1252 string; characters outside Latin-1 are rejected.
    fn string(&mut self, text: &str) -> Result<(), WriteError> {
        let mut encoded = Vec::with_capacity(text.len());
        for c in text.chars() {
            let code = u32::from(c);
            // Latin-1 code points map to the same bytes in Windows-1252 except 0x80–0x9F,
            // which we do not need.
            if code > 0xff || (0x80..0xa0).contains(&code) {
                return Err(out_of_range("character in a map string", code));
            }
            encoded.push(code as u8);
        }
        if encoded.len() > MAX_STRING {
            return Err(out_of_range("map string length", encoded.len()));
        }
        self.u32(len32(encoded.len()));
        self.bytes(&encoded);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limits, parse};

    const PIKEMAN: &str = "AvWPike.def 011111111111111111111111111111111111111111111111 \
                           100000000000000000000000000000000000000000000000 111111111 000000100 \
                           54 0 2 0";

    pub(super) fn smoke_like_map() -> Map {
        let mut players: [Option<Player>; PLAYERS] = Default::default();
        players[0] = Some(Player {
            human: true,
            computer: true,
            towns: 1,
        });
        players[1] = Some(Player {
            human: false,
            computer: true,
            towns: 1 << 6,
        });
        let mut worn = [None; ARTIFACT_SLOTS];
        worn[3] = Some(7);
        worn[13] = Some(4);
        Map {
            name: "Test".into(),
            description: "A test map".into(),
            size: 36,
            terrain: Terrain::Grass,
            patches: vec![Patch {
                terrain: Terrain::Swamp,
                from: (2, 3),
                to: (4, 3),
            }],
            roads: vec![Road {
                kind: RoadKind::Gravel,
                row: 5,
                from: 1,
                to: 4,
            }],
            players,
            objects: vec![
                MapObject::Hero(Hero {
                    tile: (10, 10),
                    owner: 0,
                    hero_type: 0,
                    class: 0,
                    name: Some("Red".into()),
                    experience: Some(0),
                    skills: Some(vec![(1, 2), (23, 1)]),
                    army: Some([Some((2, 20)), Some((0, 10)), None, None, None, None, None]),
                    tight_formation: false,
                    artifacts: Some(HeroArtifacts {
                        worn,
                        backpack: vec![],
                    }),
                    spells: None,
                    primary: Some([5, 4, 1, 1]),
                }),
                MapObject::Monster(Monster {
                    tile: (20, 20),
                    template: ObjectTemplate::from_objects_txt(PIKEMAN).unwrap(),
                    count: 10,
                    disposition: 4,
                    never_flees: true,
                    fixed_count: true,
                    treasure: None,
                }),
            ],
            underground: None,
            level_limit: 0,
            banned_skills: Vec::new(),
            banned_artifacts: Vec::new(),
            banned_spells: Vec::new(),
            events: Vec::new(),
            teams: None,
        }
    }

    /// A level of 36 × 36 tiles without given tiles, as `write` writes it.
    fn terrain_bytes(base: Terrain, patches: &[Patch], roads: &[Road]) -> Vec<u8> {
        let mut out = Out::default();
        let level = Level {
            base,
            patches,
            roads,
            given: &[None; 36 * 36],
        };
        write_terrain(&mut out, 36, &level);
        out.0
    }

    #[test]
    fn a_ground_needs_a_ground_class_and_writes_no_body() {
        let template = ObjectTemplate::from_objects_txt(
            "AVXcg5.def 111111111111111111111111111111111111111111111111 \
             000000000000000000000000000000000000000000000000 111111111 011111111 223 0 0 1",
        )
        .unwrap();
        let mut map = smoke_like_map();
        map.objects = vec![MapObject::Ground(Ground {
            tile: (5, 5),
            template: template.clone(),
        })];
        let bytes = write(&map).unwrap();
        // The objects end the file but for the events' count: one object at its position, template
        // 0, five unused bytes and no body.
        let tail = [1, 0, 0, 0, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(&bytes[bytes.len() - tail.len()..], &tail[..]);
        map.objects = vec![MapObject::Ground(Ground {
            tile: (5, 5),
            template: ObjectTemplate {
                class: 79,
                ..template
            },
        })];
        assert_eq!(
            write(&map),
            Err(WriteError::OutOfRange {
                what: "ground object class",
                value: 79
            })
        );
    }

    #[test]
    fn a_plain_object_needs_a_plain_class_and_writes_no_body() {
        let template = ObjectTemplate::from_objects_txt(
            "AVXmaps0.def 001111111111111111111111111111111111111111111111 \
             010000000000000000000000000000000000000000000000 111111111 010111111 13 1 0 0",
        )
        .unwrap();
        let mut map = smoke_like_map();
        map.level_limit = 7;
        map.objects = vec![MapObject::Plain(Plain {
            tile: (5, 5),
            template: template.clone(),
        })];
        let bytes = write(&map).unwrap();
        let tail = [1, 0, 0, 0, 5, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(&bytes[bytes.len() - tail.len()..], &tail[..]);
        // The header: the format, whether anyone plays, the size, the levels, two strings, then
        // the difficulty (normal) and the level limit.
        let at = 10 + 4 + map.name.len() + 4 + map.description.len();
        assert_eq!(bytes[at..at + 2], [1, 7]);
        // E08 T36a: a tree and a Border Gate, the game's lines, without a body as well; since
        // E12 T10 the Eye of the Magi and the Hut of the Magi.
        for line in [
            "AVLtr3d0.def 011111111111111111111111111111111111111111111111 \
             000000000000000000000000000000000000000000000000 111111111 000010101 155 0 0 0",
            "avxbgt00.def 000111111111111111111111111111111111111111111111 \
             010000000000000000000000000000000000000000000000 111111111 011111111 212 0 0 0",
            "AVXeyem0.def 011111111111111111111111111111111111111111111111 \
             100000000000000000000000000000000000000000000000 111111111 011111111 27 0 0 0",
            "AVXhutm0.def 101111111111111111111111111111111111111111111111 \
             010000000000000000000000000000000000000000000000 111111111 011111111 37 0 0 0",
        ] {
            map.objects = vec![MapObject::Plain(Plain {
                tile: (5, 5),
                template: ObjectTemplate::from_objects_txt(line).unwrap(),
            })];
            let bytes = write(&map).unwrap();
            assert_eq!(&bytes[bytes.len() - tail.len()..], &tail[..]);
        }
        map.objects = vec![MapObject::Plain(Plain {
            tile: (5, 5),
            template: ObjectTemplate {
                class: 222,
                ..template
            },
        })];
        assert_eq!(
            write(&map),
            Err(WriteError::OutOfRange {
                what: "plain object class",
                value: 222
            })
        );
    }

    #[test]
    fn templates_from_objects_txt_match_the_game_s_maps() {
        let template = ObjectTemplate::from_objects_txt(PIKEMAN).unwrap();
        // The same masks as the random-monster template in the game's own SoD maps.
        assert_eq!(template.passable, [0xff, 0xff, 0xff, 0xff, 0xff, 0x7f]);
        assert_eq!(template.visitable, [0, 0, 0, 0, 0, 0x80]);
        assert_eq!((template.terrains, template.menu), (0x1ff, 4));
        assert_eq!(
            (template.class, template.subclass, template.group),
            (54, 0, 2)
        );
        assert!(ObjectTemplate::from_objects_txt("x.def 0 1").is_err());
        let bad_mask = PIKEMAN.replace("011111111111", "211111111111");
        assert!(ObjectTemplate::from_objects_txt(&bad_mask).is_err());
        assert!(ObjectTemplate::from_objects_txt(&PIKEMAN.replace(" 54 ", " x ")).is_err());
        assert!(ObjectTemplate::from_objects_txt(&PIKEMAN.replace("111111111", "11")).is_err());
    }

    #[test]
    fn header_terrain_and_objects_are_laid_out_in_order() {
        let map = smoke_like_map();
        let bytes = write(&map).unwrap();
        assert_eq!(&bytes[..4], &SOD_FORMAT.to_le_bytes());
        assert_eq!(&bytes[4..10], &[1, 36, 0, 0, 0, 0]);
        // The whole file: header strings, 8 players, 156 hero flags, 36 × 36 tiles, templates…
        let tiles = 7 * 36 * 36;
        assert!(bytes.len() > tiles + 156);
        // The file ends with the event count.
        assert_eq!(&bytes[bytes.len() - 4..], &[0, 0, 0, 0]);
        // Hero object: position one column right of its tile.
        let hero_template = ObjectTemplate::hero(0);
        assert_eq!(hero_template.def, "ah00_e.def");
        assert_eq!(position(&map.objects[0]), (11, 10));
        assert_eq!(templates(&map, &Extras::default()).len(), 2);
    }

    #[test]
    fn patches_cover_the_base_terrain_with_interior_pictures() {
        let mut map = smoke_like_map();
        map.patches.push(Patch {
            terrain: Terrain::Sand,
            from: (4, 3),
            to: (35, 35),
        });
        assert!(write(&map).is_ok());
        let bytes = terrain_bytes(map.terrain, &map.patches, &map.roads);
        assert_eq!(bytes.len(), 7 * 36 * 36);
        let tile = |x: usize, y: usize| &bytes[7 * (y * 36 + x)..][..7];
        // Grass, then the swamp patch, then the later sand patch over the swamp's last tile.
        for (x, y, terrain, first) in [
            (0, 0, Terrain::Grass, 49),
            (1, 3, Terrain::Grass, 49),
            (2, 3, Terrain::Swamp, 49),
            (3, 3, Terrain::Swamp, 49),
            (4, 3, Terrain::Sand, 0),
            (4, 2, Terrain::Grass, 49),
            (35, 35, Terrain::Sand, 0),
        ] {
            let t = tile(x, y);
            assert_eq!(t[0], terrain as u8, "terrain of ({x}, {y})");
            assert!((first..first + 8).contains(&t[1]), "picture of ({x}, {y})");
            assert_eq!(&t[2..], &[0; 5]);
        }
        // The gravel road on row 5: 15, 12, 13, 15 mirrored; nothing beside it.
        for (x, road) in [
            (0, [0, 0, 0]),
            (1, [2, 15, 0]),
            (2, [2, 12, 0]),
            (3, [2, 13, 0]),
            (4, [2, 15, ROAD_MIRRORED]),
            (5, [0, 0, 0]),
        ] {
            assert_eq!(
                &tile(x, 5)[2..],
                &[0, 0, road[0], road[1], road[2]],
                "road at {x}"
            );
        }
        for (terrain, first) in [
            (Terrain::Dirt, 21),
            (Terrain::Water, 21),
            (Terrain::Rock, 0),
            (Terrain::Snow, 49),
            (Terrain::Rough, 49),
            (Terrain::Subterranean, 49),
            (Terrain::Lava, 49),
        ] {
            assert_eq!(terrain.interior_view(), first);
        }
    }

    /// The conditions' record (E10 T10b1a): every goal with its flags and every loss reads back
    /// as written in each format; the standard ones write the bytes [`write`] wrote before.
    #[test]
    fn the_conditions_round_trip_in_every_format() {
        let mut map = smoke_like_map();
        map.objects.clear();
        let layout = Layout::default();
        let standard = Conditions::default();
        let bytes = write_with_conditions(&map, &Extras::default(), &layout, Format::Sod, standard);
        assert_eq!(bytes.unwrap(), write(&map).unwrap());
        let pos = Pos { x: 9, y: 4, z: 0 };
        let any = Pos {
            x: 0xff,
            y: 0xff,
            z: 0xff,
        };
        let goals = [
            VictoryGoal::AcquireArtifact { artifact: 7 },
            VictoryGoal::AccumulateCreatures {
                creature: 13,
                count: 300,
            },
            VictoryGoal::AccumulateResources {
                resource: 6,
                amount: 75_000,
            },
            VictoryGoal::UpgradeTown {
                pos,
                hall: 2,
                castle: 1,
            },
            VictoryGoal::BuildGrail { pos: any },
            VictoryGoal::DefeatHero { pos },
            VictoryGoal::CaptureTown { pos },
            VictoryGoal::DefeatMonster { pos },
            VictoryGoal::FlagDwellings,
            VictoryGoal::FlagMines,
            VictoryGoal::TransportArtifact { artifact: 5, pos },
        ];
        let losses = [
            Loss::Standard,
            Loss::LoseTown { pos },
            Loss::LoseHero { pos },
            Loss::TimeExpires { days: 84 },
        ];
        for format in [Format::RoE, Format::Ab, Format::Sod] {
            for (i, goal) in goals.into_iter().enumerate() {
                let conditions = Conditions {
                    victory: Victory::Special {
                        allow_standard: i % 2 == 0,
                        applies_to_ai: i % 3 == 0,
                        goal,
                    },
                    loss: losses[i % losses.len()],
                };
                let extras = Extras::default();
                let bytes = write_with_conditions(&map, &extras, &layout, format, conditions);
                let raw = parse(&bytes.unwrap(), &Limits::default()).unwrap();
                assert_eq!(
                    (raw.victory, raw.loss),
                    (conditions.victory, conditions.loss),
                    "{goal:?}"
                );
            }
        }
    }

    /// A condition naming a code the format cannot hold, a resource past the seven or a negative
    /// count or amount is refused (E10 T10b1a).
    #[test]
    fn a_condition_the_format_cannot_hold_is_refused() {
        let mut map = smoke_like_map();
        map.objects.clear();
        let pos = Pos { x: 1, y: 1, z: 0 };
        let refused = |goal, format| {
            let conditions = Conditions {
                victory: Victory::Special {
                    allow_standard: true,
                    applies_to_ai: false,
                    goal,
                },
                loss: Loss::Standard,
            };
            let (extras, layout) = (Extras::default(), Layout::default());
            let written = write_with_conditions(&map, &extras, &layout, format, conditions);
            let error = written.unwrap_err();
            let WriteError::OutOfRange { what, .. } = error else {
                panic!("{error:?}");
            };
            what
        };
        let artifact = VictoryGoal::AcquireArtifact { artifact: 200 };
        assert_eq!(refused(artifact, Format::RoE), "artifact");
        let creature = VictoryGoal::AccumulateCreatures {
            creature: 200,
            count: 1,
        };
        assert_eq!(refused(creature, Format::RoE), "creature");
        let count = VictoryGoal::AccumulateCreatures {
            creature: 1,
            count: -1,
        };
        assert_eq!(refused(count, Format::Sod), "victory creature count");
        let resource = VictoryGoal::AccumulateResources {
            resource: 7,
            amount: 1,
        };
        assert_eq!(refused(resource, Format::Sod), "victory resource");
        let amount = VictoryGoal::AccumulateResources {
            resource: 0,
            amount: -5,
        };
        assert_eq!(refused(amount, Format::Sod), "victory resource amount");
        let carried = VictoryGoal::TransportArtifact { artifact: 200, pos };
        assert_eq!(refused(carried, Format::RoE), "artifact");
    }

    #[test]
    fn invalid_maps_are_rejected() {
        let mut map = smoke_like_map();
        map.size = 40;
        assert!(write(&map).is_err());
        // E08 T36b: a banned skill's code below the 28 skills.
        let mut map = smoke_like_map();
        map.banned_skills = vec![27, SKILL_COUNT];
        assert_eq!(
            write(&map),
            Err(WriteError::OutOfRange {
                what: "banned skill",
                value: 28
            })
        );
        for road in [(1, 1, 5), (4, 4, 5), (1, 36, 5), (1, 4, 36)] {
            let mut map = smoke_like_map();
            (map.roads[0].from, map.roads[0].to, map.roads[0].row) = road;
            assert!(write(&map).is_err(), "{road:?}");
        }
        let mut map = smoke_like_map();
        map.roads.push(Road {
            kind: RoadKind::Dirt,
            row: 5,
            from: 4,
            to: 6,
        });
        assert!(write(&map).is_err());
        map.roads[1].from = 5;
        assert!(write(&map).is_ok());
        let mut map = smoke_like_map();
        map.patches[0].from = (5, 3);
        assert!(write(&map).is_err());
        let mut map = smoke_like_map();
        map.patches[0].from = (2, 4);
        assert!(write(&map).is_err());
        let mut map = smoke_like_map();
        map.patches[0].to = (36, 3);
        assert!(write(&map).is_err());
        let mut map = smoke_like_map();
        map.patches[0].to = (4, 36);
        assert!(write(&map).is_err());
        let base = smoke_like_map();
        let with_hero = |f: &dyn Fn(&mut Hero)| {
            let mut map = base.clone();
            if let MapObject::Hero(hero) = &mut map.objects[0] {
                f(hero);
            }
            write(&map)
        };
        assert!(with_hero(&|h| h.owner = 2).is_err());
        assert!(with_hero(&|h| h.hero_type = 156).is_err());
        assert!(with_hero(&|h| h.class = 18).is_err());
        assert!(with_hero(&|h| h.tile = (35, 1)).is_err());
        assert!(with_hero(&|h| h.tile = (36, 1)).is_err());
        assert!(with_hero(&|h| h.skills = Some(vec![(1, 1); 9])).is_err());
        assert!(with_hero(&|h| h.skills = Some(vec![(28, 1)])).is_err());
        assert!(with_hero(&|h| h.skills = Some(vec![(1, 4)])).is_err());
        assert!(with_hero(&|h| h.army = Some([Some((145, 1)); ARMY_SLOTS])).is_err());
        assert!(with_hero(&|h| h.army = Some([Some((1, 0)); ARMY_SLOTS])).is_err());
        assert!(with_hero(&|h| h.name = Some("Ω".into())).is_err());
        assert!(with_hero(&|h| h.name = Some("x".repeat(MAX_STRING + 1))).is_err());
        assert!(
            with_hero(&|h| {
                h.artifacts = Some(HeroArtifacts {
                    worn: [None; ARTIFACT_SLOTS],
                    backpack: vec![144],
                })
            })
            .is_err()
        );
        assert!(
            with_hero(&|h| {
                h.artifacts = Some(HeroArtifacts {
                    worn: [None; ARTIFACT_SLOTS],
                    backpack: vec![1; 65],
                })
            })
            .is_err()
        );
        let mut map = base.clone();
        if let MapObject::Monster(monster) = &mut map.objects[1] {
            monster.disposition = 5;
        }
        assert!(write(&map).is_err());
        let mut map = base.clone();
        if let MapObject::Monster(monster) = &mut map.objects[1] {
            monster.template.class = 34;
        }
        assert!(write(&map).is_err());
        let mut map = base;
        if let MapObject::Monster(monster) = &mut map.objects[1] {
            monster.tile = (36, 0);
        }
        assert!(write(&map).is_err());
    }

    const STRONGHOLD: &str = "AVCstrx0.def 000001110000011110001111111111111111111111111111 \
                              001000000000000000000000000000000000000000000000 011111111 \
                              011111111 98 6 1 0";

    #[test]
    fn towns_are_written_with_the_editor_s_body_and_checked() {
        let town = Town {
            tile: (12, 9),
            template: ObjectTemplate::from_objects_txt(STRONGHOLD).unwrap(),
            owner: Some(0),
            garrison: Some([Some((1, 25)), None, None, None, None, None, None]),
            tight_formation: true,
            buildings: TownBuildings::Custom {
                built: [0x58, 0, 0x04, 0, 0, 0x01],
                forbidden: [0; 6],
            },
        };
        let mut map = smoke_like_map();
        map.objects.push(MapObject::Town(town.clone()));
        let out = write(&map).unwrap();
        let mut body = vec![];
        body.extend_from_slice(&3u32.to_le_bytes()); // the third object's identifier
        body.extend_from_slice(&[0, 0, 1]); // red, no name, a garrison
        body.extend_from_slice(&[1, 0, 25, 0]);
        body.extend_from_slice(&[0xff, 0xff, 0, 0].repeat(6));
        body.extend_from_slice(&[1, 1, 0x58, 0, 0x04, 0, 0, 0x01]); // tight, custom, built
        body.extend_from_slice(&[0; 6 + 9 + 9 + 4]); // forbidden, spells, events
        body.extend_from_slice(&[0xff, 0, 0, 0, 0, 0, 0, 0]); // alignment, 3 unused, no events
        assert!(out.ends_with(&body));
        // A neutral town with the standard buildings and a fort, its default garrison.
        let mut map = smoke_like_map();
        map.objects.push(MapObject::Town(Town {
            owner: None,
            garrison: None,
            tight_formation: false,
            buildings: TownBuildings::Standard { fort: true },
            ..town.clone()
        }));
        let out = write(&map).unwrap();
        let mut body = 3u32.to_le_bytes().to_vec();
        body.extend_from_slice(&[0xff, 0, 0, 0, 0, 1]);
        body.extend_from_slice(&[0; 9 + 9 + 4]);
        body.extend_from_slice(&[0xff, 0, 0, 0, 0, 0, 0, 0]);
        assert!(out.ends_with(&body));
        let with_town = |f: &dyn Fn(&mut Town)| {
            let mut town = town.clone();
            f(&mut town);
            let mut map = smoke_like_map();
            map.objects.push(MapObject::Town(town));
            write(&map).map(|_| ())
        };
        let fails = |f: &dyn Fn(&mut Town), what: &str| match with_town(f) {
            Err(WriteError::OutOfRange { what: w, .. }) => assert_eq!(w, what),
            other => panic!("{what}: {other:?}"),
        };
        fails(&|t| t.template.class = 77, "town object class");
        fails(&|t| t.template.subclass = 9, "town faction");
        fails(&|t| t.owner = Some(2), "town owner (no playable player)");
        fails(&|t| t.owner = Some(8), "town owner (no playable player)");
        fails(
            &|t| t.garrison = Some([Some((145, 1)); ARMY_SLOTS]),
            "creature",
        );
        fails(
            &|t| t.garrison = Some([Some((1, 0)); ARMY_SLOTS]),
            "stack size",
        );
        let bit = |built: [u8; 6], forbidden: [u8; 6]| {
            move |t: &mut Town| t.buildings = TownBuildings::Custom { built, forbidden }
        };
        fails(&bit([0, 0, 0, 0, 0, 0x02], [0; 6]), "town building (bit)");
        fails(&bit([0; 6], [0, 0, 0, 0, 0, 0x80]), "town building (bit)");
        fails(&|t| t.tile = (36, 9), "object tile");
        assert_eq!(
            with_town(&bit([0xff, 0xff, 0xff, 0xff, 0xff, 0x01], [0; 6])),
            Ok(())
        );
    }

    const WOOD: &str = "AVTwood0.def 011111111111111111111111111111111111111111111111 \
                        100000000000000000000000000000000000000000000000 111111111 000000001 \
                        79 0 5 0";

    #[test]
    fn piles_are_written_with_the_original_s_body() {
        let mut map = smoke_like_map();
        let template = ObjectTemplate::from_objects_txt(WOOD).unwrap();
        map.objects.push(MapObject::Pile(Pile {
            tile: (7, 9),
            template: template.clone(),
            amount: 0x0006_0304,
            guards: None,
        }));
        let bytes = write(&map).unwrap();
        let templates = templates(&map, &Extras::default());
        assert_eq!(templates.len(), 3);
        assert_eq!(templates[2], template);
        assert_eq!(position(&map.objects[2]), (7, 9));
        // The last object: its position, template index, 5 zero bytes, then the body (no message,
        // the amount, 4 unused bytes), and the event count.
        let tail = &bytes[bytes.len() - 25..];
        assert_eq!(&tail[..7], &[7, 9, 0, 2, 0, 0, 0]);
        assert_eq!(&tail[7..12], &[0; 5]);
        assert_eq!(&tail[12..21], &[0, 4, 3, 6, 0, 0, 0, 0, 0]);
        assert_eq!(&tail[21..], &[0; 4]);
        let with_pile = |f: &dyn Fn(&mut Pile)| {
            let mut map = map.clone();
            if let MapObject::Pile(pile) = &mut map.objects[2] {
                f(pile);
            }
            write(&map)
        };
        assert!(with_pile(&|p| p.template.subclass = 6).is_ok());
        assert!(with_pile(&|p| p.template.subclass = 7).is_err());
        assert!(with_pile(&|p| p.template.class = 76).is_err());
        assert!(with_pile(&|p| p.tile = (36, 0)).is_err());
        assert!(with_pile(&|p| p.amount = MAX_PILE_AMOUNT).is_ok());
        assert!(with_pile(&|p| p.amount = MAX_PILE_AMOUNT + 1).is_err());
    }

    #[test]
    fn guarded_piles_carry_their_guards_in_the_message() {
        let mut map = smoke_like_map();
        let mut army = [None; ARMY_SLOTS];
        army[2] = Some((0, 12));
        map.objects.push(MapObject::Pile(Pile {
            tile: (7, 9),
            template: ObjectTemplate::from_objects_txt(WOOD).unwrap(),
            amount: 5,
            guards: Some(Guards {
                army,
                question: "Q?".into(),
            }),
        }));
        let bytes = write(&map).unwrap();
        // The body after the object's 12 bytes: the message flag, its text, the guards' flag and
        // army, 4 unused bytes; the amount and 4 unused bytes; then the event count.
        let body = &bytes[bytes.len() - 4 - 48..bytes.len() - 4];
        assert_eq!(&body[..7], &[1, 2, 0, 0, 0, b'Q', b'?']);
        assert_eq!(body[7], 1);
        let mut stacks = Vec::new();
        for slot in body[8..36].chunks(4) {
            stacks.push((
                u16::from_le_bytes([slot[0], slot[1]]),
                u16::from_le_bytes([slot[2], slot[3]]),
            ));
        }
        let empty = (0xffff, 0);
        assert_eq!(stacks, [empty, empty, (0, 12), empty, empty, empty, empty]);
        assert_eq!(&body[36..], &[0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0]);
        let with_guards = |f: &dyn Fn(&mut Guards)| {
            let mut map = map.clone();
            if let Some(MapObject::Pile(Pile {
                guards: Some(guards),
                ..
            })) = map.objects.last_mut()
            {
                f(guards);
            }
            write(&map)
        };
        // No question: an empty text, the guards fight at once.
        let at_once = with_guards(&|g| g.question.clear()).unwrap();
        assert_eq!(at_once.len(), bytes.len() - 2);
        assert!(with_guards(&|g| g.army = [None; ARMY_SLOTS]).is_err());
        assert!(with_guards(&|g| g.army[0] = Some((CREATURE_COUNT, 1))).is_err());
        assert!(with_guards(&|g| g.army[0] = Some((1, 0))).is_err());
        assert!(with_guards(&|g| g.question = "\u{100}".into()).is_err());
    }

    #[test]
    fn the_underground_follows_the_surface() {
        let mut map = smoke_like_map();
        let one_level = write(&map).unwrap();
        let MapObject::Hero(mut below) = map.objects[0].clone() else {
            panic!("the smoke map's first object is a hero")
        };
        below.tile = (3, 4);
        below.hero_type = 1;
        map.underground = Some(Underground {
            terrain: Terrain::Subterranean,
            patches: vec![Patch {
                terrain: Terrain::Rock,
                from: (0, 0),
                to: (35, 1),
            }],
            objects: vec![MapObject::Hero(below.clone())],
        });
        let bytes = write(&map).unwrap();
        // The header's flag, the second level's tiles after the first's, the hero's object.
        assert_eq!(&bytes[4..10], &[1, 36, 0, 0, 0, 1]);
        let mut out = Out::default();
        write_hero(&mut out, &below, 3).unwrap();
        // The second level's tiles, Red's second hero in its list (type and an empty name), the
        // hero's object (12 bytes and its body).
        assert_eq!(
            bytes.len(),
            one_level.len() + 7 * 36 * 36 + 5 + 12 + out.0.len()
        );
        let find = |level: &[u8]| bytes.windows(level.len()).position(|w| w == level).unwrap();
        let surface = terrain_bytes(map.terrain, &map.patches, &map.roads);
        let u = map.underground.as_ref().unwrap();
        let below = terrain_bytes(u.terrain, &u.patches, &[]);
        assert_eq!(find(&below), find(&surface) + 7 * 36 * 36);
        assert_eq!((below[0], below[7 * 36 * 2]), (9, 6));
        // Red's heroes: the surface's, then the underground's.
        let mut out = Out::default();
        write_player(&mut out, &map, 0, map.players[0].as_ref()).unwrap();
        assert_eq!(
            &out.0[out.0.len() - 14..],
            &[2, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0]
        );
        assert_eq!(
            map.placed().map(|(level, _)| level).collect::<Vec<_>>(),
            [0, 0, 1]
        );
        let with_level = |f: &dyn Fn(&mut Underground)| {
            let mut map = map.clone();
            f(map.underground.as_mut().unwrap());
            write(&map)
        };
        assert!(with_level(&|u| u.patches[0].to = (36, 1)).is_err());
        assert!(with_level(&|u| u.patches[0].from = (1, 2)).is_err());
        assert!(
            with_level(&|u| {
                if let MapObject::Hero(h) = &mut u.objects[0] {
                    h.tile = (35, 4);
                }
            })
            .is_err()
        );
        assert!(with_level(&|u| u.objects.clear()).is_ok());
    }

    #[test]
    fn gzip_round_trips_and_carries_the_crc() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        let data = write(&smoke_like_map()).unwrap();
        let packed = gzip(&data);
        assert_eq!(&packed[..3], &[0x1f, 0x8b, 8]);
        let body = &packed[10..packed.len() - 8];
        let unpacked = miniz_oxide::inflate::decompress_to_vec(body).unwrap();
        assert_eq!(unpacked, data);
        let tail = &packed[packed.len() - 8..];
        assert_eq!(&tail[..4], &crc32(&data).to_le_bytes());
        assert_eq!(&tail[4..], &(data.len() as u32).to_le_bytes());
    }
}
