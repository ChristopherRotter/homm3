//! Experiment specs (E04a T2, OPEN-QUESTIONS Q28; `docs/experiments/README.md`).
//!
//! A spec lists *encounters*: a hero of the user's (or a second human player's) next to the
//! opponent it fights, with a procedure and the values to record; or, for the adventure map's
//! experiments (E08 T10a), heroes placed on chosen tiles of a map with rectangles of other
//! terrains, some of them as their hero type makes them. [`build`] compiles a spec into a
//! SoD map (written with [`h3_map::writer`]) and a results template the user fills in. Names
//! resolve against the original tables of the user's installation ([`Tables`]), so a spec reads
//! like the game ("Archangel", "Basic Armorer") and a typo fails at build time instead of in the
//! game. From E08 T16b the map's description and the template's top carry the spec's [`stamp`],
//! so a map left from an earlier build of the spec shows itself before it is played. From E08 T56
//! (batch E7) a map holds the objects that hand a visiting hero something (artifacts, Spell
//! Scrolls, Shrines, Witch Huts, Pandora's Boxes and events, in grids of copies), a monster's
//! treasure and a hero's backpack filled to 64, and may be written in the RoE format. From E08
//! T78 (batch E9) it holds the ownable objects with their owners and the map's timed events; from
//! E08 T89a (batch E10) the dwellings, the random dwellings with their factions and levels, the
//! Refugee Camp and the map's teams; from E08 T99a (batch E11) the teleporters on either level;
//! from E08 T109a (batch E12) the garrisons with their armies and removable flags and the fifteen
//! bonus visitables; from E08 T138 (batch E15) the prisons with their prisoners, the Market of
//! Time, a hero's ground checked and tiles a player must not have explored at the start.

pub mod tables;

use std::collections::BTreeMap;
use std::fmt::Write as _;

use h3_map::model::{Mission, Rewards, Stack};
use h3_map::writer::{
    ABANDONED_MINE_OBJECT, ABANDONED_MINE_SUBCLASS, ARMY_SLOTS, ARTIFACT_OBJECT, ARTIFACT_SLOTS,
    AnyObject, AnyTown, BOAT_OBJECT, Conditions, EVENT_OBJECT, Event, Extras, Format,
    GARRISON_OBJECT, Ground, Guards, Hero, HeroArtifacts, Loss, MINE_OBJECT, MainTown, Map,
    MapObject, Message, Monster, ObjectTemplate, OwnedBody, OwnedObject, PANDORA_OBJECT, PLAYERS,
    Patch, Pile, Plain, Player, Pos, Prison, RANDOM_ARTIFACT_OBJECTS,
    RANDOM_DWELLING_BY_FACTION_OBJECT, RANDOM_DWELLING_BY_LEVEL_OBJECT, RANDOM_DWELLING_OBJECT,
    RewardBody, RewardObject, Road, RoadKind, SCROLL_OBJECT, SHRINE_OBJECTS, SIGN_OBJECTS,
    SUBTERRANEAN_GATE_OBJECT, TOWN_OBJECT, Teams, Terrain, TimedEvent, Town, TownBuildings,
    TownSpells, Treasure, Underground, VERTICAL_GARRISON_OBJECT, Victory, VictoryGoal,
    WHIRLPOOL_OBJECT, WITCH_HUT_OBJECT,
};
use serde::Deserialize;

pub use tables::{RESOURCES, Tables};

/// Heroes a player may have on the map.
pub const MAX_HEROES_PER_PLAYER: usize = 8;
/// Horizontal distance between encounters on the map.
const COLUMN_STEP: u8 = 6;
/// Vertical distance between encounters on the map.
const ROW_STEP: u8 = 5;
/// First encounter column and row.
const ORIGIN: u8 = 3;
/// Scouting's skill id (`SSTRAITS.TXT`'s fourth row).
const SCOUTING: u8 = 3;
/// The Tower's faction (the town object's subclass, [`FACTIONS`]).
const TOWER: u32 = 2;
/// The Ocean Bottle's object class (E08 T67).
const OCEAN_BOTTLE: u32 = SIGN_OBJECTS[0];
/// Slot names of a hero's artifacts, in map slot order.
pub const SLOT_NAMES: [&str; ARTIFACT_SLOTS] = [
    "head",
    "shoulders",
    "neck",
    "right hand",
    "left hand",
    "torso",
    "right ring",
    "left ring",
    "feet",
    "misc 1",
    "misc 2",
    "misc 3",
    "misc 4",
    "war machine 1",
    "war machine 2",
    "war machine 3",
    "war machine 4",
    "spell book",
    "misc 5",
];
/// Faction names of towns (`TOWNTYPE.TXT` order: the town object's subclass).
pub const FACTIONS: [&str; 9] = [
    "castle",
    "rampart",
    "tower",
    "inferno",
    "necropolis",
    "dungeon",
    "stronghold",
    "fortress",
    "conflux",
];
/// A town's buildings by name and their bit in the map (`docs/formats/h3m.md`, "Town
/// buildings"): every faction's. The bit order is VCMI 1.7.5's (`config/gameConfig.json`,
/// `mapFormat.restorationOfErathia.buildingsCommon`; GPL-2.0-or-later, the table ported); the map
/// has no bit for the Village Hall, which every town has.
// Derived from VCMI config/gameConfig.json @ 1.7.5, GPL-2.0-or-later, (c) VCMI authors
const BUILDINGS: [(&str, u8); 36] = [
    ("town hall", 0),
    ("city hall", 1),
    ("capitol", 2),
    ("fort", 3),
    ("citadel", 4),
    ("castle", 5),
    ("tavern", 6),
    ("blacksmith", 7),
    ("marketplace", 8),
    ("resource silo", 9),
    ("mage guild 1", 11),
    ("mage guild 2", 12),
    ("mage guild 3", 13),
    ("mage guild 4", 14),
    ("mage guild 5", 15),
    ("shipyard", 16),
    ("grail", 17),
    ("dwelling 1", 22),
    ("upgraded dwelling 1", 23),
    ("horde 1", 24),
    ("dwelling 2", 25),
    ("upgraded dwelling 2", 26),
    ("horde 2", 27),
    ("dwelling 3", 28),
    ("upgraded dwelling 3", 29),
    ("horde 3", 30),
    ("dwelling 4", 31),
    ("upgraded dwelling 4", 32),
    ("horde 4", 33),
    ("dwelling 5", 34),
    ("upgraded dwelling 5", 35),
    ("horde 5", 36),
    ("dwelling 6", 37),
    ("upgraded dwelling 6", 38),
    ("dwelling 7", 39),
    ("upgraded dwelling 7", 40),
];
/// The special buildings by faction and their bits (VCMI 1.7.5, the same file's
/// `mapFormat.restorationOfErathia.buildings`; Conflux's are not listed there: its two since E09
/// T54, batch TWN-6, the harvested AB pack's `slot`s, `packs/ab/towns.toml`).
const SPECIAL_BUILDINGS: [(&str, &str, u8); 29] = [
    ("castle", "lighthouse", 18),
    ("castle", "brotherhood of the sword", 19),
    ("castle", "stables", 20),
    ("rampart", "mystic pond", 18),
    ("rampart", "fountain of fortune", 19),
    ("rampart", "treasury", 20),
    ("tower", "artifact merchants", 10),
    ("tower", "library", 18),
    ("tower", "wall of knowledge", 19),
    ("tower", "lookout tower", 20),
    ("inferno", "brimstone stormclouds", 18),
    ("inferno", "castle gate", 19),
    ("inferno", "order of fire", 20),
    ("necropolis", "cover of darkness", 18),
    ("necropolis", "necromancy amplifier", 19),
    ("necropolis", "skeleton transformer", 20),
    ("dungeon", "artifact merchants", 10),
    ("dungeon", "mana vortex", 18),
    ("dungeon", "portal of summoning", 19),
    ("dungeon", "battle scholar academy", 20),
    ("stronghold", "escape tunnel", 18),
    ("stronghold", "freelancers guild", 19),
    ("stronghold", "ballista yard", 20),
    ("stronghold", "hall of valhalla", 21),
    ("fortress", "glyphs of fear", 18),
    ("fortress", "blood obelisk", 19),
    ("fortress", "cage of warlords", 20),
    ("conflux", "artifact merchants", 10),
    ("conflux", "magic university", 18),
];
/// Skill level names, 1-based.
const LEVELS: [&str; 3] = ["Basic", "Advanced", "Expert"];
/// Spells a map's hero may have in its spell book (bit per spell id in the map; `SPTRAITS.TXT`
/// ids below this).
pub const MAP_SPELLS: usize = 70;
/// The slot of the Spell Book in [`SLOT_NAMES`].
const SPELL_BOOK_SLOT: &str = "spell book";
/// A wandering monster's dispositions, the map's value in order (`docs/formats/h3m.md`, the
/// monster body; E08 T22a1).
pub const DISPOSITIONS: [&str; 5] = ["compliant", "friendly", "aggressive", "hostile", "savage"];
/// The game's difficulties as the scenario list names them, Easy (0) to Impossible (4) (E08
/// T22a1: the difficulty a batch is played on).
pub const DIFFICULTIES: [&str; 5] = ["easy", "normal", "hard", "expert", "impossible"];
/// The starting bonuses as the scenario screen's advanced options name them, in the original's
/// code order (E10 T15c: batch GAM-3; `[[map.start]]`'s `bonus`).
pub const BONUSES: [&str; 4] = ["artifact", "gold", "resource", "random"];
/// The handicaps, none to severe (E10 T15c: batch GAM-3; `[[map.start]]`'s `handicap`).
pub const HANDICAPS: [&str; 3] = ["none", "mild", "severe"];
/// A random artifact's classes (E08 T56), the object classes 65 to 69 in order.
pub const RANDOM_ARTIFACTS: [&str; 5] = ["any", "treasure", "minor", "major", "relic"];
/// Player colours by colour index (an event's players, E08 T56).
pub const COLOURS: [&str; PLAYERS] = [
    "red", "blue", "tan", "green", "orange", "purple", "teal", "pink",
];
/// A full backpack: the most artifacts a hero carries there (E08 T56: batch E7's full backpacks).
pub const BACKPACK: usize = 64;

/// A whole spec file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// The map.
    pub map: MapSpec,
    /// The encounters, in the order they are laid out and listed.
    #[serde(default)]
    pub encounter: Vec<Encounter>,
    /// The spec text's [`stamp`], set by [`parse`] (never read from the file).
    #[serde(skip)]
    pub stamp: String,
}

/// Map-wide settings.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapSpec {
    /// Name in the scenario list.
    pub name: String,
    /// Description in the scenario list.
    pub description: String,
    /// Width and height (36, 72, 108, 144).
    #[serde(default = "default_size")]
    pub size: u8,
    /// Terrain of the whole map (also the battlefield): dirt, sand, grass, snow, swamp, rough,
    /// subterranean, lava.
    pub terrain: String,
    /// General instructions at the top of the template (how to start the map, saving, …).
    #[serde(default)]
    pub instructions: Vec<String>,
    /// Rectangles of other terrains (`[[map.patch]]`, E08 T10a); a later one covers an earlier.
    #[serde(default)]
    pub patch: Vec<PatchSpec>,
    /// Straight roads from west to east (`[[map.road]]`, E08 T10a).
    #[serde(default)]
    pub road: Vec<RoadSpec>,
    /// Rows of resource piles (`[[map.pile]]`, E08 T16b).
    #[serde(default)]
    pub pile: Vec<PileSpec>,
    /// Special grounds (`[[map.ground]]`, E04c T3): Cursed Ground, Magic Plains, Clover Field, ….
    #[serde(default)]
    pub ground: Vec<GroundSpec>,
    /// The difficulty the batch is played on ([`DIFFICULTIES`]; E08 T22a1): the template says
    /// to choose it in the scenario list (the map does not hold it). None: the template is silent.
    #[serde(default)]
    pub difficulty: Option<String>,
    /// The underground level (`[map.underground]`, E08 T22a1); none: the map has one level.
    #[serde(default)]
    pub underground: Option<UndergroundSpec>,
    /// Objects without a body (`[[map.object]]`, E08 T32a): the Cartographers; since E08 T36a
    /// the trees and the Border Gates; later increments' (the list at [`ObjectSpec::picture`]),
    /// since E08 T109a the fifteen bonus visitables, since E08 T119 the creature banks, since E09
    /// T34 the Tavern and the Den of Thieves, since E08 T128 the trades and services, since E12
    /// T10 the Eye of the Magi and the Hut of the Magi.
    #[serde(default)]
    pub object: Vec<ObjectSpec>,
    /// The scenario's level limit (E08 T32a; 0, the default: none).
    #[serde(default)]
    pub level_limit: u8,
    /// The secondary skills the map bans, by `SSTRAITS.TXT` name (E08 T36b; none, the default):
    /// no level-up offers one the hero does not know (batch E5e's forced offers).
    #[serde(default)]
    pub banned_skills: Vec<String>,
    /// The artifacts the map bans besides the editor's default ones (127 to 143), by
    /// `ARTRAITS.TXT` name (E08 T128: batch E14's E14-3; none, the default): no Black Market
    /// draws one (survey `docs/rules/surveys/E08-trades.md` §7.1). An RoE map holds none.
    #[serde(default)]
    pub banned_artifacts: Vec<String>,
    /// The spells the map bans, by `SPTRAITS.TXT` name (E09 T44: batch TWN-5's TWN-5-2; none, the
    /// default): no guild draws one (survey `docs/rules/surveys/E09-guild.md` §3.1). Hero spells
    /// only; an RoE map holds none.
    #[serde(default)]
    pub banned_spells: Vec<String>,
    /// Towns that are no encounter's opponent (`[[map.town]]`, E23 T7): a player's own town
    /// elsewhere on the map (batch 4b: the Tavern the computer's retreat test asks for).
    #[serde(default)]
    pub town: Vec<MapTownSpec>,
    /// The map's format (E08 T56): "sod" (the default) or "roe" (batch E7's row E7-7: an RoE
    /// map's Witch Huts). An RoE map holds no level limit, banned skills or artifacts, towns, AB's
    /// trades (the Freelancer's Guild, the snow Trading Post), hero spells or primary skills (its
    /// heroes take `defaults`, or since E08 T128 their own army, experience, skills and artifacts
    /// with no `primary` and no `spells`: their types'), and RoE's codes only.
    #[serde(default)]
    pub format: Option<String>,
    /// Artifacts and random artifacts (`[[map.artifact]]`, E08 T56), on the surface.
    #[serde(default)]
    pub artifact: Vec<ArtifactSpec>,
    /// Spell Scrolls (`[[map.scroll]]`, E08 T56).
    #[serde(default)]
    pub scroll: Vec<ScrollSpec>,
    /// Shrines (`[[map.shrine]]`, E08 T56).
    #[serde(default)]
    pub shrine: Vec<ShrineSpec>,
    /// Witch Huts (`[[map.hut]]`, E08 T56).
    #[serde(default)]
    pub hut: Vec<HutSpec>,
    /// Seer's Huts with a quest (`[[map.seer]]`, E12 T10: batch MOB-1's rows 1 and 2), written
    /// after the map's other objects ([`extras`]). An RoE map holds none.
    #[serde(default)]
    pub seer: Vec<SeerSpec>,
    /// Pandora's Boxes (`[[map.pandora]]`, E08 T56).
    #[serde(default)]
    pub pandora: Vec<PandoraSpec>,
    /// Events (`[[map.event]]`, E08 T56).
    #[serde(default)]
    pub event: Vec<EventSpec>,
    /// Ocean Bottles (`[[map.bottle]]`, E08 T67: batch E8's row E8-9).
    #[serde(default)]
    pub bottle: Vec<BottleSpec>,
    /// Ownable objects (`[[map.ownable]]`, E08 T78: batch E9): mines, abandoned mines,
    /// Lighthouses and Shipyards with their owners; since E08 T89a the dwellings, since E08 T109a
    /// the garrisons.
    #[serde(default)]
    pub ownable: Vec<OwnableSpec>,
    /// Wandering monsters of no encounter (`[[map.monster]]`, E08 T78: batch E9's growing
    /// monsters).
    #[serde(default)]
    pub monster: Vec<MonsterSpec>,
    /// The map's timed events (`[[map.timed_event]]`, E08 T78: batch E9's row E9-11), in the order
    /// the game fires them on a day.
    #[serde(default)]
    pub timed_event: Vec<TimedEventSpec>,
    /// The map's alliances (E08 T89a: batch E10's row E10-6), each the colours of one team
    /// (`teams = [["red", "blue"]]`), every colour in one at most, each a colour that plays; a
    /// playing colour in none plays alone. None (the default): no teams.
    #[serde(default)]
    pub teams: Vec<Vec<String>>,
    /// The prisons with their prisoners (`[[map.prison]]`, E08 T138: batch E15's E15-1, E15-2).
    #[serde(default)]
    pub prison: Vec<PrisonSpec>,
    /// Rectangles of tiles a player has not explored when the game starts (`[[map.hidden]]`,
    /// E08 T138: batch E15's rows on the fog), checked when the map is built.
    #[serde(default)]
    pub hidden: Vec<HiddenSpec>,
    /// The scenario's special victory (`[map.victory]`, E10 T10c: batch GAM-2, E10 decision 42);
    /// none (the default): the standard victory.
    #[serde(default)]
    pub victory: Option<VictorySpec>,
    /// The scenario's special loss (`[map.loss]`, E10 T10c); none (the default): the standard
    /// loss alone.
    #[serde(default)]
    pub loss: Option<LossSpec>,
    /// The colours' starting options (`[[map.start]]`, E10 T15c: batch GAM-3, E10 decision 61),
    /// which the template asks to choose before the start; none (the default): the template is
    /// silent.
    #[serde(default)]
    pub start: Vec<StartSpec>,
}

/// A colour's starting options (E10 T15c; GAM-BON-001 to -004, GAM-HCP-001): its starting bonus
/// and its handicap, chosen in the scenario screen's advanced options (a handicap in a hot seat
/// only). The map does not hold them: the template names them, and an engine's half sets them in
/// its setup (`h3_game::PlayerSetup::bonus`, `handicap`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartSpec {
    /// The colour ([`COLOURS`]): one that plays, named once.
    pub colour: String,
    /// The bonus ([`BONUSES`]); none: the template leaves it (the original's default, Random).
    #[serde(default)]
    pub bonus: Option<String>,
    /// The handicap ([`HANDICAPS`]); none: the template leaves it (none).
    #[serde(default)]
    pub handicap: Option<String>,
}

/// The scenario's special victory (E10 T10c; the format's codes 0 to 10, survey
/// `docs/rules/surveys/E10-conditions.md` §1.1): the goal and the fields it takes, each other
/// field refused. A tile is written as given and the game resolves it (GAM-VIC-001): a town's
/// is its entrance, a hero's and a monster's its own tile.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VictorySpec {
    /// [`GOALS`]: "artifact" (`artifact`), "creatures" (`creature`, `amount`), "resources"
    /// (`resource`, `amount`), "upgrade" (`at`, `hall`, `castle`), "grail" (`at`, none: any
    /// town), "hero" (`at`), "town" (`at`), "monster" (`at`), "dwellings", "mines" or
    /// "transport" (`artifact`, `at`).
    pub goal: String,
    /// The artifact by `ARTRAITS.TXT` name.
    #[serde(default)]
    pub artifact: Option<String>,
    /// The creature by name.
    #[serde(default)]
    pub creature: Option<String>,
    /// The resource by name ([`RESOURCES`]).
    #[serde(default)]
    pub resource: Option<String>,
    /// How many creatures or how much of the resource, at least 1.
    #[serde(default)]
    pub amount: Option<u32>,
    /// The tile, `[column, row]`.
    #[serde(default)]
    pub at: Option<[u8; 2]>,
    /// The tile's level: 0 the surface (the default), 1 the underground.
    #[serde(default)]
    pub level: u8,
    /// The upgrade's hall: "town hall" (the default), "city hall" or "capitol".
    #[serde(default)]
    pub hall: Option<String>,
    /// The upgrade's castle: "fort" (the default), "citadel" or "castle".
    #[serde(default)]
    pub castle: Option<String>,
    /// The standard victory counts too (the editor's "Allow normal victory"; false, the
    /// default).
    #[serde(default)]
    pub standard: bool,
    /// The goal counts for the computers too (the editor's "Applies to computer"; false, the
    /// default).
    #[serde(default)]
    pub computers: bool,
}

/// The special victories' goals by the format's code ([`VictorySpec::goal`]).
pub const GOALS: [&str; 11] = [
    "artifact",
    "creatures",
    "resources",
    "upgrade",
    "grail",
    "hero",
    "town",
    "monster",
    "dwellings",
    "mines",
    "transport",
];

/// The scenario's special loss (E10 T10c; the format's codes 0 to 2): "town" or "hero" at its
/// tile (a town's entrance, a hero's tile), or "time" after `days`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LossSpec {
    /// "town" (`at`), "hero" (`at`) or "time" (`days`).
    pub kind: String,
    /// The tile, `[column, row]`.
    #[serde(default)]
    pub at: Option<[u8; 2]>,
    /// The tile's level: 0 the surface (the default), 1 the underground.
    #[serde(default)]
    pub level: u8,
    /// The days, at least 1: lost on the first day past them.
    #[serde(default)]
    pub days: Option<u16>,
}

/// A prison with its prisoner (E08 T138: batch E15; survey `docs/rules/surveys/E08-spells.md`
/// §2). The prison stands on `at`, its entrance, where the freed hero appears; it also blocks the
/// tile west of it. The prisoner is a hero's spec whose `owner` and `at` are not taken (a prison
/// has no owner); its name is its hero type's unless given; its type is used as a placed hero's
/// (no other hero of the map takes it) and leaves the map's pool, but it counts in no player's
/// heroes.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrisonSpec {
    /// The prison's position and entrance, `[column, row]`.
    pub at: [u8; 2],
    /// The level: 0 the surface (the default), 1 the underground.
    #[serde(default)]
    pub level: u8,
    /// The prisoner.
    pub prisoner: HeroSpec,
}

/// A rectangle of tiles that `player` must not have explored at the game's start (E08 T138:
/// batch E15's E15-8, E15-10, E15-13, E15-14; increment 15's design note §19, "hidden tiles by
/// design"). The build checks the original's start reveal (ADV-FOG-002's disk `dx² + dy² ≤ r² +
/// r`): around each of the player's heroes with its scouting radius (5, plus its Scouting's level
/// and 1 for each of a worn Speculum and Spyglass, ADV-FOG-001; a hero with its type's skills or
/// artifacts counts as Expert Scouting with both, 10), each of its towns' entrances (5; a Tower's
/// 20: it may hold a Lookout Tower) and every tile its other owned objects cover (3; E08 T80). No
/// prisoner reveals.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiddenSpec {
    /// The north-west corner, `[column, row]`.
    pub from: [u8; 2],
    /// The south-east corner, `[column, row]` (the default: `from`, one tile).
    #[serde(default)]
    pub to: Option<[u8; 2]>,
    /// The level: 0 the surface (the default), 1 the underground.
    #[serde(default)]
    pub level: u8,
    /// "red" (the default), "blue" or "tan".
    #[serde(default = "red")]
    pub player: String,
}

/// Where copies of an object stand (E08 T56): the first on `at`, then `columns` × `rows` of them
/// `step` apart, columns eastwards and rows southwards (one copy by default).
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    /// The number of copies in a row.
    #[serde(default = "one")]
    pub columns: u8,
    /// The number of rows.
    #[serde(default = "one")]
    pub rows: u8,
    /// The distance between two copies, `[columns, rows]`.
    #[serde(default = "unit")]
    pub step: [u8; 2],
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            columns: 1,
            rows: 1,
            step: unit(),
        }
    }
}

fn one() -> u8 {
    1
}

fn unit() -> [u8; 2] {
    [1, 1]
}

/// An artifact (class 5) or a random artifact (65–69) and its message record (E08 T56).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactSpec {
    /// The artifact by `ARTRAITS.TXT` name; none for a random one.
    #[serde(default)]
    pub artifact: Option<String>,
    /// A random artifact's class instead ([`RANDOM_ARTIFACTS`]).
    #[serde(default)]
    pub random: Option<String>,
    /// The (first) object's position: the picture's bottom-right tile, its visitable tile.
    pub at: [u8; 2],
    /// More copies (`grid = { columns = 10, rows = 4, step = [2, 2] }`).
    #[serde(default)]
    pub grid: Grid,
    /// The message's text: with guards, the question before their battle (none or empty: the
    /// game's own, which differs by class: an artifact's guards ask a question naming them, D-29,
    /// a scroll's fight at once; survey `E08-rewards.md` §3.2, §4); without, the text shown when
    /// it is taken.
    #[serde(default)]
    pub text: Option<String>,
    /// Guards as (creature, count), at most seven stacks.
    #[serde(default)]
    pub guards: Vec<(String, u16)>,
}

/// A Spell Scroll (class 93) and its message record (E08 T56).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScrollSpec {
    /// The spell by `SPTRAITS.TXT` name.
    pub spell: String,
    /// The (first) object's position.
    pub at: [u8; 2],
    /// More copies.
    #[serde(default)]
    pub grid: Grid,
    /// As [`ArtifactSpec::text`].
    #[serde(default)]
    pub text: Option<String>,
    /// As [`ArtifactSpec::guards`].
    #[serde(default)]
    pub guards: Vec<(String, u16)>,
}

/// A Shrine of the first, second or third circle (classes 88–90; E08 T56).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShrineSpec {
    /// The circle, 1–3.
    pub level: u8,
    /// The spell by `SPTRAITS.TXT` name; none: drawn when the game starts.
    #[serde(default)]
    pub spell: Option<String>,
    /// The (first) object's position: the picture's bottom-right tile (the Shrine is visited
    /// from it).
    pub at: [u8; 2],
    /// More copies.
    #[serde(default)]
    pub grid: Grid,
}

/// A Witch Hut (class 113; E08 T56).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HutSpec {
    /// The skills it may teach by `SSTRAITS.TXT` name; none: the editor's (all but Leadership and
    /// Necromancy; an RoE map stores none).
    #[serde(default)]
    pub skills: Option<Vec<String>>,
    /// The (first) object's position: the picture's bottom-right tile (the hut is visited from
    /// the tile west of it).
    pub at: [u8; 2],
    /// More copies.
    #[serde(default)]
    pub grid: Grid,
}

/// A Seer's Hut (class 83) with its quest (E12 T10: batch MOB-1's MOB-1-1 and MOB-1-2): bring
/// artifacts or bring creatures, written as the writer's extras write one ([`Extras::quests`]: no
/// deadline, no texts, the reward nothing). Exactly one of `artifacts` and `creatures`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeerSpec {
    /// The picture's name in `Objects.txt` (`AVXseer0` or `AVXseer0.def`, any case), which names
    /// the subclass: `AVXseer0` (0, the default), `AVXseey0` (1) or `AVXseeb0` (2).
    #[serde(default = "seer_picture")]
    pub picture: String,
    /// The object's position: the picture's bottom-right tile (the hut is the tile west of it,
    /// which it blocks and the hero visits, as a Witch Hut).
    pub at: [u8; 2],
    /// The level: 0 the surface (the default), 1 the underground (needs
    /// [`MapSpec::underground`]).
    #[serde(default)]
    pub level: u8,
    /// The mission "bring artifacts": the artifacts by `ARTRAITS.TXT` name (`--list artifacts`),
    /// one at least.
    #[serde(default)]
    pub artifacts: Option<Vec<String>>,
    /// The mission "bring creatures": stacks as `[name, count]` (`--list creatures`), 1 to 7 of
    /// one creature at least.
    #[serde(default)]
    pub creatures: Option<Vec<(String, u16)>>,
}

fn seer_picture() -> String {
    "AVXseer0".into()
}

/// Pandora's Box (class 6) with its message and reward records (E08 T56).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PandoraSpec {
    /// The (first) object's position.
    pub at: [u8; 2],
    /// More copies.
    #[serde(default)]
    pub grid: Grid,
    /// As [`ArtifactSpec::text`]: without guards, the text shown when it opens.
    #[serde(default)]
    pub text: Option<String>,
    /// As [`ArtifactSpec::guards`].
    #[serde(default)]
    pub guards: Vec<(String, u16)>,
    /// What it gives.
    #[serde(default)]
    pub gives: GivesSpec,
}

/// An event (class 26) with its message and reward records (E08 T56).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventSpec {
    /// The (first) object's position.
    pub at: [u8; 2],
    /// More copies.
    #[serde(default)]
    pub grid: Grid,
    /// As [`ArtifactSpec::text`]: without guards, the text shown when it fires.
    #[serde(default)]
    pub text: Option<String>,
    /// As [`ArtifactSpec::guards`].
    #[serde(default)]
    pub guards: Vec<(String, u16)>,
    /// What it gives.
    #[serde(default)]
    pub gives: GivesSpec,
    /// The colours it fires for ([`COLOURS`]).
    pub players: Vec<String>,
    /// A computer player's hero fires it too.
    #[serde(default)]
    pub computer: bool,
    /// It is removed after it fired (true, the default); false: it fires at every entry.
    #[serde(default = "yes")]
    pub removed: bool,
}

fn yes() -> bool {
    true
}

/// An Ocean Bottle (class 59) with its text (E08 T67).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BottleSpec {
    /// The (first) object's position: its one tile, blocked and visited from a neighbour.
    pub at: [u8; 2],
    /// More copies.
    #[serde(default)]
    pub grid: Grid,
    /// The text shown at the visit; empty (the default) leaves it to the game (survey
    /// `docs/rules/surveys/E08-sea.md` §8.5: a default text by the bottle's column).
    #[serde(default)]
    pub text: String,
}

/// An ownable object by its picture (E08 T78: batch E9; increment 9's design note §4), on the
/// surface: a mine, an abandoned mine, a Lighthouse or a Shipyard; since E08 T89a (batch E10;
/// increment 10's design note §16) a dwelling and a random dwelling. No hero, monster, pile or town
/// may stand on a tile it blocks or is visited from. The file holds no guards for a mine: an
/// abandoned mine's Troglodytes are drawn when the game starts, other guards are left in play
/// (Leave Guards; survey `docs/rules/surveys/E08-economy.md` §2.1, §3.3, §3.4); nor for a dwelling,
/// whose guards the game sets (survey `docs/rules/surveys/E08-dwellings.md` §2.2). Since E08 T109a
/// (batch E12; increment 12's design note §18) a garrison with its army and removable flag
/// (survey `docs/rules/surveys/E08-garrisons-bonuses.md` §1.1, §2), which the game's battles and
/// exchanges read: its entrance, the middle of its three tiles, is where a hero visits it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnableSpec {
    /// The picture's name in `Objects.txt` (`AVMsawg0` or `AVMsawg0.def`, any case), which names
    /// the class and subclass ([`Tables::ownables`]): a mine's (class 53) subclass is its
    /// resource, 7 the abandoned mine (also SoD's class 220); a Lighthouse (42), a Shipyard (87);
    /// a dwelling of one creature (17, its subclass the type: `AVGpike0` the Guardhouse) or of
    /// several (20: `AVGelem0` the Elemental Conflux, `AVGgolm0` the Golem Factory); a random
    /// dwelling (216 `avrcgen0`), one of a level (217 `avrcgen1` level 1 … `avrcgen7` level 7) or
    /// one of a faction (218 `avrcgn00` Castle … `avrcgn08` Conflux); since E08 T109a a garrison:
    /// horizontal (33) `AVCgar10`, its anti-magic one `AVCgar20` (its tile and the two west of it,
    /// the middle one its entrance), vertical (AB's 219) `AVCvgr`, its anti-magic one `avcvgarm`
    /// (its tile and the two above it, the middle one its entrance).
    pub picture: String,
    /// The object's position, `[column, row]`: the picture's bottom-right tile.
    pub at: [u8; 2],
    /// "red", "blue", "tan" or "neutral" (the default); an abandoned mine is neutral.
    #[serde(default = "neutral")]
    pub owner: String,
    /// An abandoned mine's resources by name ([`RESOURCES`]), at least one: the game draws one of
    /// them when the map loads (survey §3.4). Only for an abandoned mine.
    #[serde(default)]
    pub resources: Vec<String>,
    /// A random dwelling's factions by name ([`FACTIONS`]), at least one: what it may become when
    /// the game starts. Only for 216 and 217 (218's is its picture's); never tied to a town.
    #[serde(default)]
    pub factions: Vec<String>,
    /// A random dwelling's lowest and highest level, 1 to 7 as the game counts them (the file's
    /// codes 0 to 6), the lowest first. Only for 216 and 218 (217's is its picture's).
    #[serde(default)]
    pub levels: Option<[u8; 2]>,
    /// A garrison's army as (creature, count), at most seven stacks, each of one or more
    /// creatures, in slot order (E08 T109a); none (the default) leaves it empty. Only for a
    /// garrison.
    #[serde(default)]
    pub army: Vec<(String, u16)>,
    /// Whether a garrison's army may be taken out (E08 T109a; the map editor's "removable units");
    /// none: yes, the editor's default. `false` needs the SoD format (an RoE map stores no such
    /// flag: every RoE garrison is removable). Only for a garrison.
    #[serde(default)]
    pub removable: Option<bool>,
}

fn neutral() -> String {
    "neutral".into()
}

/// A wandering monster that is no encounter's opponent (E08 T78: batch E9's rows E9-9 and E9-10,
/// the weekly growth).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MonsterSpec {
    /// The creature by name.
    pub creature: String,
    /// The number of creatures, at least one.
    pub count: u16,
    /// Its tile, `[column, row]`, of any terrain.
    pub at: [u8; 2],
    /// The level: 0 the surface (the default), 1 the underground.
    #[serde(default)]
    pub level: u8,
    /// It grows every week (survey §10.1); false (the default, as every encounter's monster): the
    /// map's "does not grow" flag is set.
    #[serde(default)]
    pub grows: bool,
    /// As [`Opponent::disposition`]; none: savage, it never joins.
    #[serde(default)]
    pub disposition: Option<String>,
    /// As [`Opponent::flees`].
    #[serde(default)]
    pub flees: bool,
}

/// A timed event of the map (E08 T78: batch E9's row E9-11; survey
/// `docs/rules/surveys/E08-economy.md` §11): on its days, at its players' turn start, it gives or
/// takes resources.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimedEventSpec {
    /// The editor's name (the game never shows it); empty by default.
    #[serde(default)]
    pub name: String,
    /// The text the game shows when it fires; empty by default.
    #[serde(default)]
    pub message: String,
    /// The game's day it first fires on, 1 or later (the file stores the day before).
    pub day: u16,
    /// It fires again every `interval` days; 0 (the default): once.
    #[serde(default)]
    pub interval: u16,
    /// The colours it fires for ([`COLOURS`]).
    pub players: Vec<String>,
    /// It fires for a human player (true, the default).
    #[serde(default = "yes")]
    pub human: bool,
    /// It fires for a computer player.
    #[serde(default)]
    pub computer: bool,
    /// Resources by name ([`RESOURCES`]); negative takes.
    #[serde(default)]
    pub resources: BTreeMap<String, i32>,
}

/// A reward record: what a box or an event gives (E08 T56; negative resources, mana, morale or
/// luck take).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GivesSpec {
    /// Experience.
    #[serde(default)]
    pub experience: u32,
    /// Spell points.
    #[serde(default)]
    pub mana: i32,
    /// Morale, −3 to 3.
    #[serde(default)]
    pub morale: i8,
    /// Luck, −3 to 3.
    #[serde(default)]
    pub luck: i8,
    /// Resources by name ([`RESOURCES`]).
    #[serde(default)]
    pub resources: BTreeMap<String, i32>,
    /// Attack, defense, power, knowledge.
    #[serde(default)]
    pub primary: [u8; 4],
    /// Secondary skills as (name, level 1–3).
    #[serde(default)]
    pub skills: Vec<(String, u8)>,
    /// Artifacts by name.
    #[serde(default)]
    pub artifacts: Vec<String>,
    /// Spells by name.
    #[serde(default)]
    pub spells: Vec<String>,
    /// Creatures as (creature, count).
    #[serde(default)]
    pub creatures: Vec<(String, u16)>,
}

/// A wandering monster's message and treasure (E08 T56: batch E7's row E7-6).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TreasureSpec {
    /// The text shown when it is beaten.
    #[serde(default)]
    pub text: String,
    /// Resources by name ([`RESOURCES`]).
    #[serde(default)]
    pub resources: BTreeMap<String, i32>,
    /// The artifact by name.
    #[serde(default)]
    pub artifact: Option<String>,
}

/// A town of the map that no encounter fights (E23 T7): its entrance tile and the town as an
/// opponent's ([`TownSpec`]), without a visiting hero.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapTownSpec {
    /// The entrance tile (the picture covers 5 columns west of it, 2 east and 5 rows north).
    pub entrance: [u8; 2],
    /// Faction ([`FACTIONS`]).
    pub faction: String,
    /// "blue" (the default), "tan", "neutral" or (E08 T78) "red".
    #[serde(default = "blue")]
    pub owner: String,
    /// Built buildings by name, as a [`TownSpec`]'s.
    #[serde(default)]
    pub buildings: Option<Vec<String>>,
    /// The editor's standard set with a Fort, as a [`TownSpec`]'s (E09 T3a).
    #[serde(default)]
    pub fort: bool,
    /// Garrison as (creature, count), at most seven stacks, as a [`TownSpec`]'s: absent the
    /// map's default, `[]` an explicitly empty custom one (E09 T3a).
    #[serde(default)]
    pub garrison: Option<Vec<(String, u16)>>,
    /// The spells the town requires, by `SPTRAITS.TXT` name (E09 T44, batch TWN-5): a guild slot
    /// of a spell's level takes the first not excluded (survey `E09-guild.md` §3.2). Hero spells.
    #[serde(default)]
    pub required_spells: Vec<String>,
    /// The spells the town bans, by `SPTRAITS.TXT` name (E09 T44): kept out of its guild and of a
    /// Conflux's Aurora Borealis (survey §3.2, §5). Hero spells.
    #[serde(default)]
    pub banned_spells: Vec<String>,
    /// Its owner's main town (E09 T44, batch TWN-5's TWN-5-4): the header names it, and the
    /// owner's allowed towns are its faction alone. At most one per player; not a neutral town.
    #[serde(default)]
    pub main: bool,
    /// The game generates the owner's starting hero at it (the editor's flag; only a main town):
    /// a hero of the town's faction, drawn by the game unless the player picks one.
    #[serde(default)]
    pub generates_hero: bool,
    /// The level (E09 T75, batch TWN-8's Town Portal to a town underground): 0 the surface (the
    /// default), 1 the underground (`[map.underground]`).
    #[serde(default)]
    pub level: u8,
}

/// The underground level: its own terrain and rectangles; encounters and piles with `level = 1`
/// stand on it (no roads or grounds there).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UndergroundSpec {
    /// Terrain of the level, as [`MapSpec::terrain`].
    pub terrain: String,
    /// Rectangles of other terrains (`[[map.underground.patch]]`); a later one covers an earlier.
    #[serde(default)]
    pub patch: Vec<PatchSpec>,
}

/// A special ground: one of its pictures, placed with its bottom-right tile on `at`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundSpec {
    /// The picture's name in `Objects.txt` (`AVXcf0` or `AVXcf0.def`, any case), which names the
    /// class (Clover Field 222, the SoD Cursed Ground 223, …).
    pub picture: String,
    /// The object's position, `[column, row]`: the picture's bottom-right tile. The picture covers
    /// its width to the left and its height upwards (its `.msk`: the `0` pictures 6 x 4, the SoD
    /// pictures `AVXcg5` and `AVXmp5` 3 x 3).
    pub at: [u8; 2],
}

/// An object without a body (E08 T32a, T36a; since E08 T56 increment 7's: the Corpse, the
/// Pyramid, the Learning Stone, the Treasure Chest, the University, the Wagon, the Warrior's
/// Tomb; since E08 T89a the Refugee Camp `AVGrefg0`; since E08 T99a increment 11's teleporters):
/// one of its pictures, placed with its bottom-right tile on `at`, on its `level`. No hero,
/// monster, pile or town may stand on a tile it blocks or is visited from: a hero comes to it in
/// play. One exception (E08 T99a, batch E11): an empty boat may lie on a Whirlpool's tile, written
/// after the Whirlpool (the game takes a tile's last object, as for two grounds), one boat a tile.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjectSpec {
    /// The picture's name in `Objects.txt` (`AVXmaps0` or `AVXmaps0.def`, any case), which names
    /// the class and subclass ([`h3_map::writer::PLAIN_OBJECTS`]: the Cartographers, water
    /// `AVXmapw0`, land `AVXmaps0`, subterranean `AVXmapu0`; the trees, `AVLtr3d0` one tile among
    /// them; the Border Gates `AVXbgt00` light blue … `AVXbgt70` black; the boats `AVXboat0` to
    /// `AVXboat2`; since E08 T99a the monoliths by channel, one-way entrances `AVXmn1b0` (0),
    /// `AVXmn1r0`, `AVXmn1y0`, `AVXmn4i0` … `AVXmn8i0` (7), exits `AVXmx1b0`, `AVXmx1r0`,
    /// `AVXmx1y0`, `AVXmn4o0` … `AVXmn8o0`, two-way `AVXmn2g0`, `AVXmn2o0`, `AVXmn2p0`, `AVXmn4b0` …
    /// `AVXmn8b0`, channels 3 to 7 SoD's; the Subterranean Gate `AvTCave`, the Whirlpool
    /// `AVXwhrl0`; since E08 T109a the fifteen bonus visitables
    /// ([`h3_map::writer::BONUS_OBJECTS`]; survey `docs/rules/surveys/E08-garrisons-bonuses.md`
    /// §1.2): the Swan Pond `AVSclvd0`, `AVSclvg0` or `AVSclvs0`, the Faerie Ring `AVSring0`, the
    /// Fountain of Fortune `AVSfntn0`, the Fountain of Youth `AVXfyth0`, the Idol of Fortune
    /// `AVSidol0`, the Magic Spring `AVXmags0` (entered on `at` and the tile west of it), the
    /// Magic Well `AVXwelg0`, `AVXwelr0` or `AVXwlsn0`, the Oasis `AVXosis0` (the same two), the
    /// Rally Flag `AVXrlly0`, the Stables `AVXstbl0`, the Temple `AVStmpl0`, the Watering Hole
    /// `AVXwtrh0` (`at` and the three west of it); on water the Buoy `AVSbuoy0`, the Mermaids
    /// `AVXmerm0` and the Sirens `AVXsirn0`; since E08 T109b increment 7's School of War
    /// `AVSwar20`, 4 × 3, entered at the tile west of `at`; since E08 T119 the creature banks
    /// ([`h3_map::writer::BANK_OBJECTS`]; survey `docs/rules/surveys/E08-banks.md` §1), each with
    /// one entrance, which its picture also blocks: the Cyclops Stockpile `AVXbnk10`, the Dwarven
    /// Treasury `AVXbnk20`, the Griffin Conservatory `AVXbnk30` and the Imp Cache `AVXbnk40`
    /// (these two entered at `at`), the Medusa Stores `AVXbnk50`, the Naga Bank `AVXbnk60`, the
    /// Dragon Fly Hive `AVXbnk70`, the Crypt `AVXgyds0`, `AVXgyne0` or `AVXgysn0` (by the second
    /// terrain mask sand; dirt, grass, swamp; snow), Dragon Utopia `AVSutop0` (6 × 3), the others entered at the tile west of
    /// `at`; on water the Derelict Ship `AVAdlic0` and the Shipwreck `AVAwrek0`, visited at the
    /// tile west of `at`, or `AVAwre20`, at `at`; since E09 T34 increment 4's Tavern `AVXtvrn0`
    /// ([`h3_map::writer::TAVERN_OBJECT`], entered at the tile west of `at`) and Den of Thieves
    /// `AVXdend0` ([`h3_map::writer::DEN_OF_THIEVES_OBJECT`], entered at `at`), each blocking
    /// `at` and the tile west of it; since E08 T128 increment 14's trades and services
    /// ([`h3_map::writer::TRADE_OBJECTS`]; survey `docs/rules/surveys/E08-trades.md` §1), each
    /// blocking `at` and the tile west of it and with one entrance among them, which the hero
    /// stands on: entered at `at` the Altar of Sacrifice `AvXAltar`, the Black Market `AVXmktb0`,
    /// the Hill Fort `AVXhild0` or `AVXhilg0` (the editor's dirt or grass picture) and the Trading
    /// Post `AVXpost0` (dirt and grass), `AVXpstr0` (rough) or `AVXpsSn` (snow, class 221); at the
    /// tile west of `at` the War Machine Factory `AVGsieg0` and the Freelancer's Guild `avxfgld`
    /// (which also blocks the second tile west); the guild and the snow post are AB's, refused in
    /// the RoE format; since E12 T10 the Eye of the Magi `AVXeyem0`, entered at `at`, and the Hut
    /// of the Magi `AVXhutm0`, at the tile west of `at` (batch MOB-1). No picture's terrains are
    /// checked).
    pub picture: String,
    /// The object's position, `[column, row]`: the picture's bottom-right tile (the land
    /// Cartographer covers it and the tile west of it, its entrance; a Border Gate it and the two
    /// west of it, the middle one its entrance; a monolith of channels 0 to 3 it, of 4 to 7 it and
    /// the tile west of it, its entrance; a gate three tiles ending on it and the middle one above
    /// them, its entrance the tile west of `at`; a Whirlpool the 3 × 2 tiles ending on it, all six
    /// entered).
    pub at: [u8; 2],
    /// More copies (E08 T56).
    #[serde(default)]
    pub grid: Grid,
    /// The level: 0 the surface (the default), 1 the underground (E08 T99a; needs
    /// [`MapSpec::underground`]).
    #[serde(default)]
    pub level: u8,
    /// A Subterranean Gate's pair by the original's rule (E08 T99a, batch E11's E11-8 and E11-9;
    /// survey `E08-teleporters.md` §3.2), checked when the map is built: the `at` of the gate on
    /// the other level it is paired with, or `"none"`. The original walks the gates' entrances by
    /// level, row and column and gives each unpaired one the unpaired later one on another level
    /// with the least truncated distance `⌊√(dx² + dy²)⌋` between the entrances, the first in the
    /// walk on a tie. One copy only.
    #[serde(default)]
    pub pair: Option<PairSpec>,
    /// The same pair by VCMI's rule (D-56): the least squared distance, the first in the same
    /// order on a tie, checked when given.
    #[serde(default)]
    pub vcmi_pair: Option<PairSpec>,
    /// For an empty boat on a Whirlpool's tile (E08 T99a, batch E11's E11-16 and E11-17): `true`
    /// checks that the tile is the one VCMI takes for the Whirlpool's visitable tile (the
    /// visitable tile nearest the anchor: its row first, then its column; D-57), `false` that it
    /// is another. One copy only.
    #[serde(default)]
    pub vcmi_tile: Option<bool>,
}

/// A Subterranean Gate's expected pair ([`ObjectSpec::pair`]): the other gate's `at`, or `"none"`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum PairSpec {
    /// The paired gate's position, `[column, row]` on the other level.
    Gate([u8; 2]),
    /// `"none"`: the gate has no pair.
    Word(String),
}

/// Resource piles of one resource on one row, one per tile from `from` to `to`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PileSpec {
    /// The resource ([`RESOURCES`]: wood, mercury, ore, sulfur, crystal, gems, gold).
    pub resource: String,
    /// Row.
    pub row: u8,
    /// West end's column.
    pub from: u8,
    /// East end's column (inclusive; `from` for a single pile).
    pub to: u8,
    /// The amount as the map stores it; 0 (the default) is drawn when the game starts.
    #[serde(default)]
    pub amount: u32,
    /// The level: 0 the surface (the default), 1 the underground (E08 T22a1).
    #[serde(default)]
    pub level: u8,
    /// Guards of every pile of the row as (creature, count), at most seven stacks (E08 T22a1;
    /// ADV-PIK-004); none: unguarded.
    #[serde(default)]
    pub guards: Vec<(String, u16)>,
    /// The question the game shows before the guards' battle (the map's message; needs guards).
    /// None: the guards fight at once.
    #[serde(default)]
    pub question: Option<String>,
}

/// A road on one row.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RoadSpec {
    /// "dirt", "gravel" or "cobblestone".
    pub kind: String,
    /// Row.
    pub row: u8,
    /// West end's column.
    pub from: u8,
    /// East end's column, east of `from`.
    pub to: u8,
}

/// A rectangle of the map with a terrain of its own.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchSpec {
    /// Terrain, as in [`MapSpec::terrain`].
    pub terrain: String,
    /// Top left tile, `[column, row]`.
    pub from: [u8; 2],
    /// Bottom right tile, inclusive.
    pub to: [u8; 2],
}

fn default_size() -> u8 {
    36
}

/// One staged battle (or an inspection without a battle).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Encounter {
    /// Short id, also the hero's name in the game unless the hero has its own.
    pub id: String,
    /// What it settles.
    pub title: String,
    /// Question and dispute ids (OPEN-QUESTIONS, surveys).
    #[serde(default)]
    pub questions: Vec<String>,
    /// The hero the user plays.
    pub hero: HeroSpec,
    /// What the hero fights (none for an inspection).
    #[serde(default)]
    pub opponent: Option<Opponent>,
    /// The level of the encounter's heroes and opponent: 0 the surface (the default), 1 the
    /// underground (E08 T22a1; needs [`MapSpec::underground`]).
    #[serde(default)]
    pub level: u8,
    /// More heroes of the encounter, each on its own tile (`at`); their names are their hero
    /// types' unless given (E08 T10a: inspections of many heroes).
    #[serde(default)]
    pub also: Vec<HeroSpec>,
    /// Steps for the user, in order.
    #[serde(default)]
    pub procedure: Vec<String>,
    /// What the user writes down.
    #[serde(default)]
    pub record: Vec<Record>,
    /// Expected values per hypothesis; for the agent who evaluates the results, never shown in
    /// the template.
    #[serde(default)]
    pub predictions: Option<String>,
}

/// A hero on the map.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeroSpec {
    /// Hero type by name (or id, for names that occur twice).
    #[serde(rename = "type")]
    pub hero_type: NameOrId,
    /// The specialty the spec expects, as [`Tables::specialty_text`] words it; checked so that a
    /// hero with an interfering specialty is not picked by mistake.
    pub specialty: String,
    /// "red" or "blue".
    #[serde(default = "red")]
    pub owner: String,
    /// The hero's tile, `[column, row]` (default: the encounter's place in the grid, one column
    /// further east for the opponent; required for [`Encounter::also`]).
    #[serde(default)]
    pub at: Option<[u8; 2]>,
    /// Everything but owner, tile and name is the hero type's own, as the map editor places a
    /// hero (E08 T10a): army, experience, primary and secondary skills, artifacts and spells.
    /// The spec then lists none of them.
    #[serde(default)]
    pub defaults: bool,
    /// Name in the game (default: the encounter id).
    #[serde(default)]
    pub name: Option<String>,
    /// Experience (0 = level 1).
    #[serde(default)]
    pub experience: u32,
    /// Attack, defense, power, knowledge (required unless [`HeroSpec::defaults`]; none on an RoE
    /// map, E08 T128: the hero type's).
    #[serde(default)]
    pub primary: Option<[u8; 4]>,
    /// Secondary skills as (name, level 1–3); replaces the hero type's.
    #[serde(default)]
    pub skills: Vec<(String, u8)>,
    /// Army as (creature, count), one to seven stacks (none with [`HeroSpec::defaults`]).
    #[serde(default)]
    pub army: Vec<(String, u16)>,
    /// The army's slots, one for each of [`HeroSpec::army`]'s stacks in its order (E08 T119:
    /// batch E13's E13-3, a bank battle placing the stacks by their ordinal among the filled
    /// slots), each below 7 and distinct; none (the default): slots 0 onwards.
    #[serde(default)]
    pub slots: Vec<u8>,
    /// Worn artifacts by slot name ([`SLOT_NAMES`]); replaces the hero type's (so no spell book
    /// unless listed).
    #[serde(default)]
    pub artifacts: BTreeMap<String, String>,
    /// Artifacts in the backpack by name, not worn (E04b batch 2f: a Spell Book carried but not
    /// worn).
    #[serde(default)]
    pub backpack: Vec<String>,
    /// Spells in the spell book by `SPTRAITS.TXT` name; replaces the hero type's and needs a
    /// worn `spell book`. The hero starts with full mana (10 × knowledge without Intelligence).
    #[serde(default)]
    pub spells: Vec<String>,
    /// An artifact that fills the backpack after [`HeroSpec::backpack`] up to [`BACKPACK`]
    /// (E08 T56: batch E7's full backpacks).
    #[serde(default)]
    pub fill_backpack: Option<String>,
    /// Tight formation.
    #[serde(default)]
    pub tight: bool,
    /// The special ground the hero stands on when the map starts, checked when it is built (E08
    /// T138: batch E15's E15-4, E15-5): a name of [`GROUND_NAMES`] ("cursed ground", "magic
    /// plains", …) for the last of the spec's grounds whose picture covers the hero's tile, or
    /// "none". Absent: not checked.
    #[serde(default)]
    pub ground: Option<String>,
}

/// The special grounds' names by object class ([`h3_map::writer::GROUND_OBJECTS`]): what
/// [`HeroSpec::ground`] names.
pub const GROUND_NAMES: [(u32, &str); 12] = [
    (21, "cursed ground"),
    (46, "magic plains"),
    (222, "clover field"),
    (223, "cursed ground"),
    (224, "evil fog"),
    (225, "favorable winds"),
    (226, "fiery fields"),
    (227, "holy ground"),
    (228, "lucid pools"),
    (229, "magic clouds"),
    (230, "magic plains"),
    (231, "rocklands"),
];

fn red() -> String {
    "red".into()
}

/// A hero type by name or by id.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum NameOrId {
    /// `HOTRAITS.TXT` name.
    Name(String),
    /// Hero type id.
    Id(u8),
}

/// The opponent: a wandering monster, a hero of the second player, or a town (E04c T5b) with or
/// without a visiting hero.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opponent {
    /// Creature of a wandering monster.
    #[serde(default)]
    pub monster: Option<String>,
    /// Number of creatures of the monster.
    #[serde(default)]
    pub count: Option<u16>,
    /// The monster's disposition ([`DISPOSITIONS`]; E08 T22a1); none: savage, it never joins.
    #[serde(default)]
    pub disposition: Option<String>,
    /// The monster may flee from a much stronger hero (E08 T22a1); false (the default): it never
    /// flees.
    #[serde(default)]
    pub flees: bool,
    /// A hero (owner "blue" by default for opponents); with a town, its visiting hero, on the
    /// town's entrance.
    #[serde(default)]
    pub hero: Option<HeroSpec>,
    /// A town whose entrance is the tile north of the encounter's hero (E04c T5b: sieges).
    #[serde(default)]
    pub town: Option<TownSpec>,
    /// A monster's message and treasure, given when it is beaten (E08 T56).
    #[serde(default)]
    pub treasure: Option<TreasureSpec>,
    /// A monster's tile, `[column, row]`, of any terrain (E08 T67: batch E8's monster on water,
    /// row E8-13); default: one column east of the encounter's hero. A hero opponent takes its
    /// own [`HeroSpec::at`].
    #[serde(default)]
    pub at: Option<[u8; 2]>,
}

/// A town of the opponent's (E04c T5b). Its picture covers 8 columns and 6 rows up to two columns
/// east of its entrance and the entrance's row; its blocked tiles are the 5 columns around the
/// entrance on the entrance's row and the row above, and 3 on the row above those.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TownSpec {
    /// Faction ([`FACTIONS`]: castle, rampart, …, conflux).
    pub faction: String,
    /// "blue" (the default) or "neutral" (no visiting hero then).
    #[serde(default = "blue")]
    pub owner: String,
    /// Built buildings by name ([`BUILDINGS`], the faction's special buildings); the Village Hall
    /// is always built. Absent: the editor's standard set, without a Fort unless [`Self::fort`].
    #[serde(default)]
    pub buildings: Option<Vec<String>>,
    /// The editor's standard set with a Fort (E09 T3a, batch TWN-1's row 1: the map's has-fort
    /// flag); only without `buildings`, which name a Fort themselves.
    #[serde(default)]
    pub fort: bool,
    /// Garrison as (creature, count), at most seven stacks. Absent: the map's default (an owned
    /// town's empty, a neutral town's drawn at the start); `[]` (E09 T3a, batch TWN-1's row 2):
    /// a custom garrison with no stack.
    #[serde(default)]
    pub garrison: Option<Vec<(String, u16)>>,
    /// The garrison's tight formation.
    #[serde(default)]
    pub tight: bool,
}

fn blue() -> String {
    "blue".into()
}

/// Something to write down: a single value or a table.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// A single value ("Ballista shots in round 1").
    #[serde(default)]
    pub field: Option<String>,
    /// Column headings of a table.
    #[serde(default)]
    pub table: Option<Vec<String>>,
    /// Empty rows of the table.
    #[serde(default)]
    pub rows: Option<u8>,
    /// Rows with their first column filled in, one per label, after the empty ones (E08 T10a:
    /// a row per hero).
    #[serde(default)]
    pub labels: Vec<String>,
}

/// Parses a spec and sets its [`stamp`].
///
/// # Errors
/// TOML syntax or unknown fields.
pub fn parse(text: &str) -> Result<Spec, String> {
    let mut spec: Spec = toml::from_str(text).map_err(|e| e.to_string())?;
    spec.stamp = stamp(text);
    Ok(spec)
}

/// The spec's stamp (E08 decision 18): 8 hex digits of the CRC-32 of its text with Windows line
/// endings made Unix ones, so a checkout with either gives the same stamp. [`build`] puts it at
/// the start of the map's description (shown in the game's scenario list) and at the top of the
/// results template: a map from another build of the spec shows a different stamp.
pub fn stamp(text: &str) -> String {
    format!(
        "{:08x}",
        h3_map::crc32(text.replace("\r\n", "\n").as_bytes())
    )
}

/// Compiles a spec into a map and its results template. `map_file` is the map's file name as the
/// template mentions it.
///
/// # Errors
/// Unknown names, values outside the game's ranges, too many encounters or heroes.
pub fn build(spec: &Spec, tables: &Tables, map_file: &str) -> Result<(Map, String), String> {
    build_only(spec, tables, map_file, None)
}

/// [`build`], with only the encounter `only` on the map when given (the others still checked and
/// in the template, their places left empty): the map for one battle, which the capture harness
/// starts with its only hero (`docs/experiments/README.md`, "Agents running a batch").
///
/// # Errors
/// As [`build`]; and an `only` that names no encounter.
pub fn build_only(
    spec: &Spec,
    tables: &Tables,
    map_file: &str,
    only: Option<&str>,
) -> Result<(Map, String), String> {
    if let Some(id) = only.filter(|id| !spec.encounter.iter().any(|e| e.id == *id)) {
        return Err(format!("no encounter `{id}`"));
    }
    let size = spec.map.size;
    if ![36, 72, 108, 144].contains(&size) {
        return Err(format!("map size {size} (36, 72, 108 or 144)"));
    }
    // An RoE map's heroes take their types' primary skills and spells (E08 T128).
    let roe = map_format(spec)? == Format::RoE;
    let base = terrain(&spec.map.terrain)?;
    let patches = level_patches(&spec.map.patch, size)?;
    let below = spec
        .map
        .underground
        .as_ref()
        .map(|u| Ok::<_, String>((terrain(&u.terrain)?, level_patches(&u.patch, size)?)))
        .transpose()?;
    let levels = 1 + u8::from(below.is_some());
    let difficulty = spec
        .map
        .difficulty
        .as_deref()
        .map(|d| {
            DIFFICULTIES
                .iter()
                .position(|n| n.eq_ignore_ascii_case(d.trim()))
                .map(|i| capitalized(DIFFICULTIES[i]))
                .ok_or_else(|| format!("unknown difficulty `{d}`"))
        })
        .transpose()?;
    let roads = spec
        .map
        .road
        .iter()
        .map(|r| {
            let kind = match r.kind.as_str() {
                "dirt" => RoadKind::Dirt,
                "gravel" => RoadKind::Gravel,
                "cobblestone" => RoadKind::Cobblestone,
                other => return Err(format!("unknown road `{other}`")),
            };
            if r.from >= r.to || r.to >= size || r.row >= size {
                return Err(format!(
                    "road on row {} from {} to {}: one tile or less, or off the map",
                    r.row, r.from, r.to
                ));
            }
            Ok(Road {
                kind,
                row: r.row,
                from: r.from,
                to: r.to,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let columns = (size - 2 * ORIGIN) / COLUMN_STEP + 1;
    let capacity = usize::from(columns) * usize::from((size - 2 * ORIGIN) / ROW_STEP + 1);
    if spec.encounter.len() > capacity {
        return Err(format!(
            "{} encounters, a {size} map holds {capacity}",
            spec.encounter.len()
        ));
    }
    // The grounds first: the objects after them are drawn above them.
    let mut objects = spec
        .map
        .ground
        .iter()
        .map(|g| Ok((0, ground(g, tables, size)?)))
        .collect::<Result<Vec<_>, String>>()?;
    let mut plains = Vec::new();
    for o in &spec.map.object {
        if o.level >= levels {
            return Err(format!(
                "object `{}` at {:?} on level {}: no such level (`[map.underground]` adds level 1)",
                o.picture, o.at, o.level
            ));
        }
        let placed = plain(o, tables, size)?;
        objects.extend(
            placed
                .iter()
                .map(|p| (o.level, MapObject::Plain(p.clone()))),
        );
        plains.push((o, placed));
    }
    // Batch E11's teleporters (E08 T99a): the boats on Whirlpools' tiles, kept out of the test
    // of two objects on a tile below; the gates' pairs and the boats' tiles checked.
    let boats_on_whirlpools = teleporters(&plains)?;
    // The objects that hand a visiting hero something (E08 T56), on the surface.
    objects.extend(
        reward_objects(&spec.map, tables)?
            .into_iter()
            .map(|r| (0, r)),
    );
    // Increment 9's ownable objects (E08 T78), on the surface.
    let mut owners_per_player = [0usize; PLAYERS];
    for o in &spec.map.ownable {
        let owned = ownable(o, tables, size)?;
        if let OwnedBody::Owner(Some(owner))
        | OwnedBody::RandomDwelling {
            owner: Some(owner), ..
        }
        | OwnedBody::Garrison {
            owner: Some(owner), ..
        } = owned.body
        {
            owners_per_player[usize::from(owner)] += 1;
        }
        objects.push((0, MapObject::Owned(owned)));
    }
    // The grounds' names and tiles, in the spec's order (E08 T138: a hero's ground checked).
    let ground_tiles: Vec<(&str, Vec<(u8, u8)>)> = objects
        .iter()
        .filter_map(|(_, o)| match o {
            MapObject::Ground(g) => Some(g),
            _ => None,
        })
        .map(|g| (ground_name(g.template.class), ground_cover(g)))
        .collect();
    let mut used_types = Vec::new();
    let mut heroes_per_player = [0usize; PLAYERS];
    let mut towns_per_player = [0usize; PLAYERS];
    let mut main_factions = [None; PLAYERS];
    let mut text = String::new();
    let _ = writeln!(text, "# {} — results\n", spec.map.name);
    let _ = writeln!(
        text,
        "Map file: `{map_file}`. Fill in the blanks below and keep this file; an agent records the \
         results (`docs/experiments/README.md`).\n"
    );
    let _ = writeln!(
        text,
        "**Stamp `{}`.** The map's description in the scenario list starts with \"Stamp {}.\": \
         compare the two before you play. If they differ, the map is not this template's build: \
         do not play it, ask for the map again.\n",
        spec.stamp, spec.stamp
    );
    if let Some(difficulty) = &difficulty {
        let _ = writeln!(
            text,
            "**Difficulty: {difficulty}.** Choose it in the scenario list before you start.\n"
        );
    }
    // E10 T10c: the scenario's conditions, checked here so that a bad one fails the build.
    conditions(spec, tables)?;
    if let Some(line) = conditions_text(spec) {
        let _ = writeln!(text, "{line}");
    }
    if let Some(line) = start_text(&spec.map.start)? {
        let _ = writeln!(text, "{line}");
    }
    if !spec.map.teams.is_empty() {
        let teams: Vec<String> = spec.map.teams.iter().map(|t| t.join(" and ")).collect();
        let _ = writeln!(
            text,
            "**Teams: {}.** The map makes them allies; any other player plays alone.\n",
            teams.join("; ")
        );
    }
    for (i, step) in spec.map.instructions.iter().enumerate() {
        let _ = writeln!(text, "{}. {step}", i + 1);
    }
    for (index, enc) in spec.encounter.iter().enumerate() {
        let index = u8::try_from(index).map_err(|_| "too many encounters".to_owned())?;
        let first_object = objects.len();
        let mut placed_town = None;
        let x = ORIGIN + (index % columns) * COLUMN_STEP;
        let y = ORIGIN + (index / columns) * ROW_STEP;
        let ctx = |e: String| format!("encounter {}: {e}", enc.id);
        let level = enc.level;
        if level >= levels {
            return Err(ctx(format!(
                "level {level}: no such level (`[map.underground]` adds level 1)"
            )));
        }
        let mut add_hero = |h: &HeroSpec, tile: (u8, u8), name: Option<&str>, owner: &str| {
            let tile = h.at.map_or(tile, |[x, y]| (x, y));
            let hero = hero(h, tables, tile, name, owner, roe).map_err(ctx)?;
            if let Some(expected) = &h.ground {
                let under = ground_under(&ground_tiles, level, hero.tile);
                if !under.eq_ignore_ascii_case(expected.trim()) {
                    return Err(ctx(format!(
                        "the hero at {:?} stands on {under}, the spec expects `{expected}`",
                        hero.tile
                    )));
                }
            }
            if used_types.contains(&hero.hero_type) {
                return Err(ctx(format!(
                    "hero type {} is used twice",
                    tables.heroes[usize::from(hero.hero_type)]
                )));
            }
            used_types.push(hero.hero_type);
            let n = &mut heroes_per_player[usize::from(hero.owner)];
            *n += 1;
            if *n > MAX_HEROES_PER_PLAYER {
                return Err(ctx(format!(
                    "more than {MAX_HEROES_PER_PLAYER} heroes for one player"
                )));
            }
            let summary = hero_summary(h, &hero, tables);
            objects.push((level, MapObject::Hero(hero)));
            Ok(summary)
        };
        let own = add_hero(&enc.hero, (x, y), Some(&enc.id), "red")?;
        let (x, y) = enc.hero.at.map_or((x, y), |[x, y]| (x, y));
        // The encounter's other heroes before its opponent, so that the opponent's arm is the
        // closure's last use (a monster is pushed beside it).
        let mut more = Vec::new();
        for h in &enc.also {
            if h.at.is_none() {
                return Err(ctx("a hero under `also` needs `at`".into()));
            }
            more.push(add_hero(h, (x, y), h.name.as_deref(), "red")?);
        }
        let against = match &enc.opponent {
            None => None,
            Some(Opponent {
                monster: Some(creature),
                count: Some(count),
                disposition,
                flees,
                hero: None,
                town: None,
                treasure,
                at,
            }) => {
                let id = lookup(&tables.creatures, creature, "creature").map_err(ctx)?;
                let template = tables
                    .monsters
                    .iter()
                    .find(|(c, _)| *c == id as u32)
                    .map(|(_, t)| t.clone())
                    .ok_or_else(|| ctx(format!("no wandering-monster template for {creature}")))?;
                if *count == 0 {
                    return Err(ctx("a monster needs at least one creature".into()));
                }
                let disposition = disposition
                    .as_deref()
                    .map(|d| {
                        DISPOSITIONS
                            .iter()
                            .position(|n| n.eq_ignore_ascii_case(d.trim()))
                            .ok_or_else(|| ctx(format!("unknown disposition `{d}`")))
                    })
                    .transpose()?;
                let tile = at.map_or((x.saturating_add(1), y), |[x, y]| (x, y));
                if tile.0 >= size || tile.1 >= size {
                    return Err(ctx(format!("the monster at {tile:?}: off the map")));
                }
                // Savage unless given: it never joins.
                let kind = disposition.map_or(4, |d| d as u8);
                let treasure = treasure
                    .as_ref()
                    .map(|t| treasure_of(t, tables))
                    .transpose()
                    .map_err(ctx)?;
                let given = treasure.as_ref().map_or(String::new(), |t| {
                    let artifact = t.artifact.map_or("no artifact".to_owned(), |a| {
                        tables.artifacts[usize::from(a)].name.clone()
                    });
                    format!(", its treasure {artifact}")
                });
                objects.push((
                    level,
                    monster(template, tile, *count, kind, *flees, treasure),
                ));
                let named = disposition.map_or(String::new(), |d| format!(", {}", DISPOSITIONS[d]));
                let flight = if *flees { "may flee" } else { "never flees" };
                Some(format!(
                    "{count} {creature} (wandering monster{named}, {flight}{given})"
                ))
            }
            Some(Opponent {
                monster: None,
                count: None,
                disposition: None,
                flees: false,
                hero: Some(h),
                town: None,
                treasure: None,
                at: None,
            }) => Some(add_hero(
                h,
                (x.saturating_add(1), y),
                Some(&enc.id),
                "blue",
            )?),
            Some(Opponent {
                monster: None,
                count: None,
                disposition: None,
                flees: false,
                hero,
                town: Some(t),
                treasure: None,
                at: None,
            }) => {
                let entrance = (x, y.saturating_sub(1));
                if t.owner == "red" {
                    return Err(ctx(
                        "a town's owner is blue, tan or neutral, not `red`".into()
                    ));
                }
                let (town, mut summary) = town_object(t, tables, entrance, size).map_err(ctx)?;
                if let Some(owner) = town.owner {
                    towns_per_player[usize::from(owner)] += 1;
                }
                let neutral = town.owner.is_none();
                let tan = town.owner == Some(2);
                placed_town = Some(town);
                if let Some(h) = hero {
                    if neutral {
                        return Err(ctx("a neutral town has no visiting hero".into()));
                    }
                    if h.at.is_some() {
                        return Err(ctx("a town's hero stands on its entrance: no `at`".into()));
                    }
                    if tan != (h.owner == "tan") {
                        return Err(ctx("a town's visiting hero is its owner's".into()));
                    }
                    let visiting = add_hero(h, entrance, Some(&enc.id), "blue")?;
                    summary = format!("{summary}; visiting hero: {visiting}");
                }
                Some(summary)
            }
            Some(_) => {
                return Err(ctx(
                    "an opponent is `monster` + `count`, `hero`, or `town` with or without `hero` \
                     (`disposition`, `flees`, `treasure` and `at` with a monster only)"
                        .into(),
                ));
            }
        };
        // The town before its visiting hero, the encounter's last object.
        if let Some(town) = placed_town {
            let visiting = enc.opponent.as_ref().is_some_and(|o| o.hero.is_some());
            objects.insert(
                objects.len() - usize::from(visiting),
                (level, MapObject::Town(town)),
            );
        }
        encounter_text(&mut text, enc, &own, against.as_deref(), &more);
        if only.is_some_and(|id| id != enc.id) {
            objects.truncate(first_object);
        }
    }
    for p in &spec.map.pile {
        if p.level >= levels {
            return Err(format!(
                "piles on row {} at level {}: no such level (`[map.underground]` adds level 1)",
                p.row, p.level
            ));
        }
        objects.extend(piles(p, tables, size)?.into_iter().map(|o| (p.level, o)));
    }
    for t in &spec.map.town {
        let [x, y] = t.entrance;
        if t.level >= levels {
            return Err(format!(
                "the town at {:?} on level {}: no such level (`[map.underground]` adds level 1)",
                t.entrance, t.level
            ));
        }
        let as_opponent = TownSpec {
            faction: t.faction.clone(),
            owner: t.owner.clone(),
            buildings: t.buildings.clone(),
            fort: t.fort,
            garrison: t.garrison.clone(),
            tight: false,
        };
        let (town, _) = town_object(&as_opponent, tables, (x, y), size)
            .map_err(|e| format!("the town at {:?}: {e}", t.entrance))?;
        if let Some(owner) = town.owner {
            towns_per_player[usize::from(owner)] += 1;
        }
        objects.push((t.level, map_town(t, town, tables, &mut main_factions)?));
    }
    for m in &spec.map.monster {
        if m.level >= levels {
            return Err(format!(
                "the monster at {:?} on level {}: no such level (`[map.underground]` adds level 1)",
                m.at, m.level
            ));
        }
        objects.push((m.level, map_monster(m, tables, size)?));
    }
    // The prisons (E08 T138), after every placed hero: a prisoner's type is used as theirs.
    for p in &spec.map.prison {
        let ctx = |e: String| format!("the prison at {:?}: {e}", p.at);
        if p.level >= levels {
            return Err(ctx(format!(
                "level {}: no such level (`[map.underground]` adds level 1)",
                p.level
            )));
        }
        let [x, y] = p.at;
        if x == 0 || x >= size || y >= size {
            return Err(ctx(
                "off the map (it also covers the tile west of `at`)".into()
            ));
        }
        let h = &p.prisoner;
        if h.at.is_some() || h.owner != "red" {
            return Err(ctx("a prisoner has no `owner` and no `at`".into()));
        }
        if h.ground.is_some() {
            return Err(ctx("a prisoner stands on no ground: no `ground`".into()));
        }
        let prisoner = hero(h, tables, (x, y), None, "red", roe).map_err(ctx)?;
        if used_types.contains(&prisoner.hero_type) {
            return Err(ctx(format!(
                "hero type {} is used twice",
                tables.heroes[usize::from(prisoner.hero_type)]
            )));
        }
        used_types.push(prisoner.hero_type);
        let summary = hero_summary(h, &prisoner, tables).replacen("Red hero", "prisoner", 1);
        if !text.ends_with("\n\n") {
            text.push('\n');
        }
        let below = if p.level == 1 { " underground" } else { "" };
        let _ = writeln!(text, "- A prison at {:?}{below}, its {summary}.", p.at);
        objects.push((
            p.level,
            MapObject::Prison(Prison {
                tile: (x, y),
                prisoner,
            }),
        ));
    }
    // The Seer's Huts (E12 T10), the writer's extras: a line each, in one list.
    let seers = extras(spec, tables)?;
    if !seers.objects.is_empty() && !text.ends_with("\n\n") {
        text.push('\n');
    }
    for (s, seer) in spec.map.seer.iter().zip(&seers.objects) {
        let below = if seer.level == 1 { " underground" } else { "" };
        let wanted: Vec<String> = match (&s.artifacts, &s.creatures) {
            (Some(names), _) => names.clone(),
            (_, stacks) => stacks
                .iter()
                .flatten()
                .map(|(name, count)| format!("{count} {name}"))
                .collect(),
        };
        let _ = writeln!(
            text,
            "- A Seer's Hut at {:?}{below}, its quest: bring {}.",
            s.at,
            wanted.join(", ")
        );
    }
    // Heroes and monsters stand on grounds; two grounds may overlap (the game takes the last). A
    // plain object counts with every tile it covers. A spec makes no town of any kind and no
    // random hero (the town lane's writer objects, E09 T9a).
    let mut tiles: Vec<(u8, (u8, u8))> = objects
        .iter()
        .flat_map(|(level, o)| match o {
            MapObject::Hero(h) => vec![(*level, h.tile)],
            MapObject::Monster(m) => vec![(*level, m.tile)],
            MapObject::Pile(p) => vec![(*level, p.tile)],
            MapObject::Town(t) => vec![(*level, t.tile)],
            MapObject::Plain(p)
                if p.template.class == BOAT_OBJECT
                    && boats_on_whirlpools.contains(&(*level, p.tile)) =>
            {
                vec![]
            }
            MapObject::Plain(p) => covered(&p.template, p.tile)
                .into_iter()
                .map(|tile| (*level, tile))
                .collect(),
            MapObject::Reward(r) => covered(&r.template, r.tile)
                .into_iter()
                .map(|tile| (*level, tile))
                .collect(),
            MapObject::Owned(o) => covered(&o.template, o.tile)
                .into_iter()
                .map(|tile| (*level, tile))
                .collect(),
            MapObject::Prison(p) => covered(&ObjectTemplate::prison(), p.tile)
                .into_iter()
                .map(|tile| (*level, tile))
                .collect(),
            // E09 T44: a map town with spells or as a main town (`map_town`).
            MapObject::AnyTown(t) => vec![(*level, t.tile)],
            MapObject::Ground(_) | MapObject::RandomHero(_) => vec![],
        })
        .chain(seers.objects.iter().flat_map(|o| {
            covered(&o.template, o.tile)
                .into_iter()
                .map(|tile| (o.level, tile))
        }))
        .collect();
    tiles.sort_unstable();
    if let Some(w) = tiles.windows(2).find(|w| w[0] == w[1]) {
        let below = if w[0].0 == 1 { " underground" } else { "" };
        return Err(format!("two objects on the tile {:?}{below}", w[0].1));
    }
    let mut players: [Option<Player>; PLAYERS] = Default::default();
    // Both players may be human, so the map can be played in hot seat; the allowed towns are the
    // smoke map's (proven in the game).
    players[0] = Some(Player {
        human: true,
        computer: true,
        towns: 1,
    });
    let holds = |p: usize| towns_per_player[p] > 0 || owners_per_player[p] > 0;
    if heroes_per_player[1] > 0 || holds(1) {
        players[1] = Some(Player {
            human: true,
            computer: true,
            towns: 1 << 6,
        });
    }
    // Tan, the computer's only (E23 T7, batch 4b): hot seat makes the named players human, Red
    // and Blue, and leaves Tan to the computer.
    if heroes_per_player[2] > 0 || holds(2) {
        players[2] = Some(Player {
            human: false,
            computer: true,
            towns: 1 << 7,
        });
    }
    if heroes_per_player.iter().skip(3).any(|&n| n > 0) {
        return Err("owners are red, blue or tan".into());
    }
    let banned_skills = spec
        .map
        .banned_skills
        .iter()
        .map(|name| Ok(lookup(&tables.skills, name, "skill")? as u8))
        .collect::<Result<Vec<u8>, String>>()?;
    let banned_artifacts = spec
        .map
        .banned_artifacts
        .iter()
        .map(|name| artifact_id(tables, name))
        .collect::<Result<Vec<u16>, String>>()?;
    let banned_spells = spell_ids(tables, &spec.map.banned_spells)?;
    // E09 T44: a main town's owner may choose its faction only (the starting hero is of it).
    for (player, faction) in players.iter_mut().zip(main_factions) {
        if let (Some(player), Some(faction)) = (player, faction) {
            player.towns = 1 << faction;
        }
    }
    let teams = teams(&spec.map.teams, &players)?;
    starts_play(&spec.map.start, &players)?;
    for h in &spec.map.hidden {
        hidden(h, &objects, tables, levels, size)?;
    }
    let map = Map {
        name: spec.map.name.clone(),
        description: format!("Stamp {}. {}", spec.stamp, spec.map.description),
        size,
        terrain: base,
        patches,
        roads,
        players,
        objects: on_level(&mut objects, 0),
        underground: below.map(|(terrain, patches)| Underground {
            terrain,
            patches,
            objects: on_level(&mut objects, 1),
        }),
        level_limit: spec.map.level_limit,
        banned_skills,
        banned_artifacts,
        banned_spells,
        events: timed_events(&spec.map.timed_event)?,
        teams,
    };
    Ok((map, text))
}

/// The upgrade goal's halls and castles by the format's code ([`VictorySpec::hall`],
/// [`VictorySpec::castle`]).
const HALLS: [&str; 3] = ["town hall", "city hall", "capitol"];
const CASTLES: [&str; 3] = ["fort", "citadel", "castle"];

/// The scenario's conditions of `spec` (`[map.victory]`, `[map.loss]`; E10 T10c, batch GAM-2,
/// E10 decision 42) as the writer takes them ([`h3_map::writer::write_with_conditions`]): the
/// standard ones where the spec gives none. A tile is written as given (the game resolves it,
/// GAM-VIC-001); the Grail's goal without a tile names any town.
///
/// # Errors
/// An unknown goal, loss, hall or castle; a name the tables do not hold; a field the goal or the
/// loss needs missing, or one it does not take; an amount or days of 0; a tile off the map or on
/// an underground level the map does not have.
pub fn conditions(spec: &Spec, tables: &Tables) -> Result<Conditions, String> {
    let levels = 1 + u8::from(spec.map.underground.is_some());
    let at = |what: &str, at: Option<[u8; 2]>, level: u8| {
        let [x, y] = at.ok_or_else(|| format!("{what}: no `at`"))?;
        if x >= spec.map.size || y >= spec.map.size || level >= levels {
            return Err(format!("{what} at {:?}: off the map", [x, y]));
        }
        Ok(Pos { x, y, z: level })
    };
    let victory = match &spec.map.victory {
        None => Victory::Standard,
        Some(v) => {
            let what = format!("victory `{}`", v.goal);
            let code = (GOALS
                .iter()
                .position(|g| g.eq_ignore_ascii_case(v.goal.trim())))
            .ok_or_else(|| format!("unknown {what}"))?;
            let takes: &[&str] = match code {
                0 => &["artifact"],
                1 => &["creature", "amount"],
                2 => &["resource", "amount"],
                3 => &["at", "hall", "castle"],
                4..=7 => &["at"],
                8 | 9 => &[],
                _ => &["artifact", "at"],
            };
            let given = [
                ("artifact", v.artifact.is_some()),
                ("creature", v.creature.is_some()),
                ("resource", v.resource.is_some()),
                ("amount", v.amount.is_some()),
                ("at", v.at.is_some()),
                ("hall", v.hall.is_some()),
                ("castle", v.castle.is_some()),
            ];
            if let Some((field, _)) = given.iter().find(|(f, g)| *g && !takes.contains(f)) {
                return Err(format!("{what} takes no `{field}`"));
            }
            let named = |field: &Option<String>, name: &str| {
                field.clone().ok_or_else(|| format!("{what}: no `{name}`"))
            };
            let amount = || match v.amount {
                Some(amount @ 1..) => i32::try_from(amount).map_err(|_| format!("{what}: amount")),
                _ => Err(format!("{what}: an `amount` of at least 1")),
            };
            let level = |list: [&str; 3], given: &Option<String>| match given {
                None => Ok(0),
                Some(name) => lookup(&list.map(String::from), name, "level")
                    .map(|code| code as u8)
                    .map_err(|e| format!("{what}: {e}")),
            };
            let tile = || at(&what, v.at, v.level);
            let goal = match code {
                0 => VictoryGoal::AcquireArtifact {
                    artifact: artifact_id(tables, &named(&v.artifact, "artifact")?)?,
                },
                1 => VictoryGoal::AccumulateCreatures {
                    creature: lookup(
                        &tables.creatures,
                        &named(&v.creature, "creature")?,
                        "creature",
                    )? as u16,
                    count: amount()?,
                },
                2 => VictoryGoal::AccumulateResources {
                    resource: lookup(
                        &RESOURCES.map(String::from),
                        &named(&v.resource, "resource")?,
                        "resource",
                    )? as u8,
                    amount: amount()?,
                },
                3 => VictoryGoal::UpgradeTown {
                    pos: tile()?,
                    hall: level(HALLS, &v.hall)?,
                    castle: level(CASTLES, &v.castle)?,
                },
                4 => VictoryGoal::BuildGrail {
                    pos: match v.at {
                        None => Pos {
                            x: 0xFF,
                            y: 0xFF,
                            z: 0xFF,
                        },
                        Some(_) => tile()?,
                    },
                },
                5 => VictoryGoal::DefeatHero { pos: tile()? },
                6 => VictoryGoal::CaptureTown { pos: tile()? },
                7 => VictoryGoal::DefeatMonster { pos: tile()? },
                8 => VictoryGoal::FlagDwellings,
                9 => VictoryGoal::FlagMines,
                _ => VictoryGoal::TransportArtifact {
                    artifact: u8::try_from(artifact_id(tables, &named(&v.artifact, "artifact")?)?)
                        .map_err(|_| {
                            format!("{what}: an artifact the format's byte cannot hold")
                        })?,
                    pos: tile()?,
                },
            };
            Victory::Special {
                allow_standard: v.standard,
                applies_to_ai: v.computers,
                goal,
            }
        }
    };
    let loss = match &spec.map.loss {
        None => Loss::Standard,
        Some(l) => {
            let what = format!("loss `{}`", l.kind);
            let tile = || at(&what, l.at, l.level);
            let kind = l.kind.trim().to_ascii_lowercase();
            if (kind == "time") != l.at.is_none() || (kind == "time") != l.days.is_some() {
                return Err(format!(
                    "{what}: a town or a hero takes `at`, the time `days`"
                ));
            }
            match (kind.as_str(), l.days) {
                ("town", _) => Loss::LoseTown { pos: tile()? },
                ("hero", _) => Loss::LoseHero { pos: tile()? },
                ("time", Some(days @ 1..)) => Loss::TimeExpires { days },
                ("time", _) => return Err(format!("{what}: `days` of at least 1")),
                _ => return Err(format!("unknown {what} (town, hero or time)")),
            }
        }
    };
    Ok(Conditions { victory, loss })
}

/// The template's line for the scenario's conditions (E10 T10c): what the scenario information
/// should show, so that a player checks it before playing.
fn conditions_text(spec: &Spec) -> Option<String> {
    let victory = spec.map.victory.as_ref().map(|v| {
        let also = match (v.standard, v.computers) {
            (true, true) => " (the standard victory too; computers too)",
            (true, false) => " (the standard victory too)",
            (false, true) => " (computers too)",
            (false, false) => "",
        };
        let tile = v.at.map_or_else(String::new, |at| format!(" at {at:?}"));
        format!("victory `{}`{tile}{also}", v.goal)
    });
    let loss = spec.map.loss.as_ref().map(|l| match (l.at, l.days) {
        (Some(at), _) => format!("loss `{}` at {at:?}", l.kind),
        (None, Some(days)) => format!("loss `{}` after {days} days", l.kind),
        (None, None) => format!("loss `{}`", l.kind),
    });
    let parts: Vec<String> = victory.into_iter().chain(loss).collect();
    (!parts.is_empty()).then(|| {
        format!(
            "**Conditions: {}.** Check them in the scenario information before you start.\n",
            parts.join("; ")
        )
    })
}

/// The template's line of the colours' starting options (E10 T15c), none without any: each
/// colour's bonus and handicap as the advanced options name them. Checked here: a known colour,
/// named once, with a known bonus or handicap, at least one of them.
fn start_text(starts: &[StartSpec]) -> Result<Option<String>, String> {
    let word = |names: &[&str], what: &str, given: &Option<String>| {
        given
            .as_deref()
            .map(|g| {
                names
                    .iter()
                    .find(|n| n.eq_ignore_ascii_case(g.trim()))
                    .map(|n| capitalized(n))
                    .ok_or_else(|| format!("start: unknown {what} `{g}`"))
            })
            .transpose()
    };
    let mut named = [false; PLAYERS];
    let mut rows = Vec::new();
    for start in starts {
        let c = colour_index(&start.colour)
            .ok_or_else(|| format!("start: unknown colour `{}`", start.colour))?;
        if core::mem::replace(&mut named[c], true) {
            return Err(format!("start: {} named twice", start.colour));
        }
        let bonus = word(&BONUSES, "bonus", &start.bonus)?;
        let handicap = word(&HANDICAPS, "handicap", &start.handicap)?;
        let parts: Vec<String> = [
            bonus.map(|b| format!("bonus {b}")),
            handicap.map(|h| format!("handicap {h}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        if parts.is_empty() {
            return Err(format!(
                "start: {} chooses no bonus or handicap",
                start.colour
            ));
        }
        rows.push(format!("{}: {}", capitalized(COLOURS[c]), parts.join(", ")));
    }
    Ok((!rows.is_empty()).then(|| {
        format!(
            "**Starting options: {}.** Choose them in the scenario screen's advanced options \
             before you start (a handicap only in a hot seat).\n",
            rows.join("; ")
        )
    }))
}

/// The index of the colour `name` in [`COLOURS`].
fn colour_index(name: &str) -> Option<usize> {
    COLOURS.iter().position(|c| c == &name)
}

/// Checks that each colour with starting options plays (E10 T15c).
fn starts_play(starts: &[StartSpec], players: &[Option<Player>; PLAYERS]) -> Result<(), String> {
    for start in starts {
        if colour_index(&start.colour).is_some_and(|c| players[c].is_none()) {
            return Err(format!(
                "start: {} does not play (no hero, town or object)",
                start.colour
            ));
        }
    }
    Ok(())
}

/// The map's teams (E08 T89a): the spec's in its order, then each playing colour in none on a
/// team of its own; a colour nobody plays on the first.
fn teams(
    spec: &[Vec<String>],
    players: &[Option<Player>; PLAYERS],
) -> Result<Option<Teams>, String> {
    if spec.is_empty() {
        return Ok(None);
    }
    let mut of_player = [None; PLAYERS];
    for (team, colours) in spec.iter().enumerate() {
        if colours.is_empty() {
            return Err(format!("team {} has no colour", team + 1));
        }
        for colour in colours {
            let c = COLOURS
                .iter()
                .position(|c| c == colour)
                .ok_or_else(|| format!("teams: unknown colour `{colour}`"))?;
            if players[c].is_none() {
                return Err(format!(
                    "teams: {colour} does not play (no hero, town or object)"
                ));
            }
            if of_player[c].replace(team as u8).is_some() {
                return Err(format!("teams: {colour} is on two teams"));
            }
        }
    }
    let mut count = spec.len() as u8;
    for (c, player) in players.iter().enumerate() {
        if player.is_some() && of_player[c].is_none() {
            of_player[c] = Some(count);
            count += 1;
        }
    }
    Ok(Some(Teams {
        count,
        of_player: of_player.map(|t| t.unwrap_or(0)),
    }))
}

/// The objects of `level`, taken out of `objects` in their order.
fn on_level(objects: &mut Vec<(u8, MapObject)>, level: u8) -> Vec<MapObject> {
    let (here, rest) = std::mem::take(objects)
        .into_iter()
        .partition::<Vec<_>, _>(|(l, _)| *l == level);
    *objects = rest;
    here.into_iter().map(|(_, o)| o).collect()
}

/// Rectangles of other terrains on one level.
fn level_patches(specs: &[PatchSpec], size: u8) -> Result<Vec<Patch>, String> {
    specs
        .iter()
        .map(|p| {
            let [fx, fy] = p.from;
            let [tx, ty] = p.to;
            if fx > tx || fy > ty || tx >= size || ty >= size {
                return Err(format!(
                    "patch from {:?} to {:?}: corners out of order or off the map",
                    p.from, p.to
                ));
            }
            Ok(Patch {
                terrain: patch_terrain(&p.terrain)?,
                from: (fx, fy),
                to: (tx, ty),
            })
        })
        .collect()
}

/// A name with its first letter upper case.
fn capitalized(name: &str) -> String {
    let mut name = name.to_owned();
    name[..1].make_ascii_uppercase();
    name
}

/// A row of piles, west to east.
fn piles(p: &PileSpec, tables: &Tables, size: u8) -> Result<Vec<MapObject>, String> {
    let resource = RESOURCES
        .iter()
        .position(|r| *r == p.resource)
        .ok_or_else(|| format!("unknown resource `{}`", p.resource))?;
    let template = tables
        .piles
        .iter()
        .find(|(r, _)| *r == resource as u32)
        .map(|(_, t)| t.clone())
        .ok_or_else(|| format!("no resource-pile template for {}", p.resource))?;
    if p.from > p.to || p.to >= size || p.row >= size {
        return Err(format!(
            "piles on row {} from {} to {}: out of order or off the map",
            p.row, p.from, p.to
        ));
    }
    let row = |e: String| format!("piles on row {}: {e}", p.row);
    let guards = if p.guards.is_empty() {
        if p.question.is_some() {
            return Err(row("a question needs guards".into()));
        }
        None
    } else {
        if p.guards.len() > ARMY_SLOTS {
            return Err(row(format!(
                "{} guard stacks (1–{ARMY_SLOTS})",
                p.guards.len()
            )));
        }
        let mut army = [None; ARMY_SLOTS];
        for (slot, (name, count)) in p.guards.iter().enumerate() {
            if *count == 0 {
                return Err(row(format!("an empty guard stack of {name}")));
            }
            army[slot] = Some((
                lookup(&tables.creatures, name, "creature").map_err(row)? as u16,
                *count,
            ));
        }
        Some(Guards {
            army,
            question: p.question.clone().unwrap_or_default(),
        })
    };
    Ok((p.from..=p.to)
        .map(|x| {
            MapObject::Pile(Pile {
                tile: (x, p.row),
                template: template.clone(),
                amount: p.amount,
                guards: guards.clone(),
            })
        })
        .collect())
}

/// A special ground by its picture's name.
fn ground(g: &GroundSpec, tables: &Tables, size: u8) -> Result<MapObject, String> {
    let name = g.picture.to_ascii_lowercase();
    let name = name.strip_suffix(".def").unwrap_or(&name);
    let template = tables
        .grounds
        .iter()
        .find(|t| t.def.to_ascii_lowercase().strip_suffix(".def") == Some(name))
        .cloned()
        .ok_or_else(|| format!("no special-ground picture `{}`", g.picture))?;
    let [x, y] = g.at;
    if x >= size || y >= size {
        return Err(format!("ground `{}` at {:?}: off the map", g.picture, g.at));
    }
    Ok(MapObject::Ground(Ground {
        tile: (x, y),
        template,
    }))
}

/// A visitable object without a body by its picture's name (E08 T32a), with its copies.
fn plain(o: &ObjectSpec, tables: &Tables, size: u8) -> Result<Vec<Plain>, String> {
    let name = o.picture.to_ascii_lowercase();
    let name = name.strip_suffix(".def").unwrap_or(&name);
    let template = tables
        .plains
        .iter()
        .find(|t| t.def.to_ascii_lowercase().strip_suffix(".def") == Some(name))
        .cloned()
        .ok_or_else(|| format!("no plain-object picture `{}`", o.picture))?;
    let [x, y] = o.at;
    if x >= size || y >= size {
        return Err(format!("object `{}` at {:?}: off the map", o.picture, o.at));
    }
    let tiles =
        grid_tiles(o.at, o.grid, size).map_err(|e| format!("object `{}`: {e}", o.picture))?;
    Ok(tiles
        .into_iter()
        .map(|tile| Plain {
            tile,
            template: template.clone(),
        })
        .collect())
}

/// A tile on a level: (level, (column, row)).
type LevelTile = (u8, (u8, u8));

/// Batch E11's checks of the teleporters (E08 T99a; survey `docs/rules/surveys/E08-teleporters.md`
/// §3.2, §12): each [`ObjectSpec::pair`] and [`ObjectSpec::vcmi_pair`] against the gates' pairs by
/// the two rules, each empty boat on a Whirlpool's tile (written after it, one a tile) and its
/// [`ObjectSpec::vcmi_tile`]. The boats on Whirlpools' tiles as (level, the boat's `at`).
fn teleporters(plains: &[(&ObjectSpec, Vec<Plain>)]) -> Result<Vec<LevelTile>, String> {
    let name = |o: &ObjectSpec| format!("object `{}` at {:?}", o.picture, o.at);
    for (o, placed) in plains {
        let class = placed[0].template.class;
        let pairs = o.pair.is_some() || o.vcmi_pair.is_some();
        if pairs && class != SUBTERRANEAN_GATE_OBJECT {
            return Err(format!("{}: `pair` is a Subterranean Gate's", name(o)));
        }
        if o.vcmi_tile.is_some() && class != BOAT_OBJECT {
            return Err(format!("{}: `vcmi_tile` is a boat's", name(o)));
        }
        if (pairs || o.vcmi_tile.is_some()) && placed.len() > 1 {
            return Err(format!("{}: `pair` and `vcmi_tile` take one copy", name(o)));
        }
    }
    // The Whirlpools' tiles, each with the Whirlpool's index in `plains` and VCMI's tile.
    let mut whirlpools = Vec::new();
    for (index, (o, placed)) in plains.iter().enumerate() {
        for p in placed
            .iter()
            .filter(|p| p.template.class == WHIRLPOOL_OBJECT)
        {
            let vcmi = visitable(&p.template, p.tile).first().copied();
            for tile in covered(&p.template, p.tile) {
                whirlpools.push(((o.level, tile), index, vcmi));
            }
        }
    }
    let mut on_whirlpools = Vec::new();
    let mut boat_tiles = Vec::new();
    for (index, (o, placed)) in plains.iter().enumerate() {
        for p in placed.iter().filter(|p| p.template.class == BOAT_OBJECT) {
            let tile = covered(&p.template, p.tile).first().copied();
            let found = whirlpools
                .iter()
                .find(|(at, ..)| Some(*at) == tile.map(|t| (o.level, t)));
            let Some(&((_, tile), whirlpool, vcmi)) = found else {
                if o.vcmi_tile.is_some() {
                    return Err(format!("{}: on no Whirlpool's tile", name(o)));
                }
                continue;
            };
            if whirlpool > index {
                return Err(format!(
                    "{}: the boat on a Whirlpool's tile comes after the Whirlpool",
                    name(o)
                ));
            }
            if boat_tiles.contains(&(o.level, tile)) {
                return Err(format!("two boats on the Whirlpool's tile {tile:?}"));
            }
            if let Some(want) = o.vcmi_tile
                && want != (vcmi == Some(tile))
            {
                return Err(format!(
                    "{}: its tile {tile:?} is {}VCMI's tile of the Whirlpool ({vcmi:?})",
                    name(o),
                    if want { "not " } else { "" }
                ));
            }
            boat_tiles.push((o.level, tile));
            on_whirlpools.push((o.level, p.tile));
        }
    }
    // The gates in the original's walk (level, row, column of the entrance), which is VCMI's
    // order too (`visitablePos`'s comparison: level, row, column).
    let mut gates: Vec<((u8, u8, u8), usize)> = Vec::new();
    for (index, (o, placed)) in plains.iter().enumerate() {
        for p in placed
            .iter()
            .filter(|p| p.template.class == SUBTERRANEAN_GATE_OBJECT)
        {
            let &[(x, y)] = &visitable(&p.template, p.tile)[..] else {
                return Err(format!("{}: a gate without one entrance", name(o)));
            };
            gates.push(((o.level, y, x), index));
        }
    }
    gates.sort_unstable();
    let entrances: Vec<(u8, u8, u8)> = gates.iter().map(|(at, _)| *at).collect();
    let original = gate_pairs(&entrances, |a, b| a != b, |d| d.isqrt());
    let vcmi = gate_pairs(&entrances, |a, b| a < b, |d| d);
    for (i, &(_, index)) in gates.iter().enumerate() {
        let o = plains[index].0;
        let at_of = |pair: Option<usize>| pair.map(|j| plains[gates[j].1].0.at);
        for (want, got, rule) in [
            (&o.pair, at_of(original[i]), "the original's"),
            (&o.vcmi_pair, at_of(vcmi[i]), "VCMI's"),
        ] {
            let want = match want {
                None => continue,
                Some(PairSpec::Gate(at)) => Some(*at),
                Some(PairSpec::Word(w)) if w == "none" => None,
                Some(PairSpec::Word(w)) => {
                    return Err(format!(
                        "{}: pair `{w}` (a gate's `at` or \"none\")",
                        name(o)
                    ));
                }
            };
            if want != got {
                let distances: Vec<String> = gates
                    .iter()
                    .filter(|((level, ..), _)| *level != o.level)
                    .map(|&((_, y, x), j)| {
                        let (_, oy, ox) = entrances[i];
                        let d = u32::from(x.abs_diff(ox)).pow(2) + u32::from(y.abs_diff(oy)).pow(2);
                        format!("{:?} {} ({d})", plains[j].0.at, d.isqrt())
                    })
                    .collect();
                return Err(format!(
                    "{}: by {rule} rule its pair is {got:?}, not {want:?} (the other level's gates, \
                     truncated and squared distances: {})",
                    name(o),
                    distances.join(", ")
                ));
            }
        }
    }
    Ok(on_whirlpools)
}

/// The gates' pairs (survey `E08-teleporters.md` §3.2): in the walk's order each unpaired gate
/// `i` takes the unpaired later gate `j` that `takes(i, j)` allows (on another level: the
/// original's; on a deeper one: VCMI's, the same for two levels) with the least `measure` of the
/// squared distance between their entrances, the first on a tie; `None` for a gate left over.
fn gate_pairs(
    gates: &[(u8, u8, u8)],
    takes: impl Fn(u8, u8) -> bool,
    measure: impl Fn(u32) -> u32,
) -> Vec<Option<usize>> {
    let mut pair = vec![None; gates.len()];
    for i in 0..gates.len() {
        if pair[i].is_some() {
            continue;
        }
        let (level, y, x) = gates[i];
        let best = (i + 1..gates.len())
            .filter(|&j| pair[j].is_none() && takes(level, gates[j].0))
            .map(|j| {
                let (_, yj, xj) = gates[j];
                let squared = u32::from(x.abs_diff(xj)).pow(2) + u32::from(y.abs_diff(yj)).pow(2);
                (measure(squared), j)
            })
            .min();
        if let Some((_, j)) = best {
            pair[i] = Some(j);
            pair[j] = Some(i);
        }
    }
    pair
}

/// The tiles a template is visited from with its anchor on `anchor`, nearest the anchor first:
/// its row first, then its columns leftward, then the rows above (VCMI's `getVisitableOffset`
/// takes the first), the ones off the map left out.
fn visitable(template: &ObjectTemplate, anchor: (u8, u8)) -> Vec<(u8, u8)> {
    let mut tiles = Vec::new();
    for up in 0..6u8 {
        for left in 0..8u8 {
            if template.visitable[usize::from(5 - up)] & (1 << (7 - left)) != 0
                && let (Some(x), Some(y)) = (anchor.0.checked_sub(left), anchor.1.checked_sub(up))
            {
                tiles.push((x, y));
            }
        }
    }
    tiles
}

/// The tiles a template covers with its anchor on `anchor`: those it blocks or is visited from
/// (bit `j` of mask byte `i` is the tile `7 - j` columns left of and `5 - i` rows above the
/// anchor; `docs/formats/h3m.md`), the ones off the map left out.
fn covered(template: &ObjectTemplate, anchor: (u8, u8)) -> Vec<(u8, u8)> {
    let mut tiles = Vec::new();
    let rows = template.passable.iter().zip(&template.visitable).zip(0u8..);
    for ((&passable, &visitable), i) in rows {
        for j in 0..8u8 {
            let bit = 1 << j;
            let open = passable & bit != 0 && visitable & bit == 0;
            let tile = anchor.0.checked_sub(7 - j).zip(anchor.1.checked_sub(5 - i));
            tiles.extend(tile.filter(|_| !open));
        }
    }
    tiles
}

/// A special ground's name by its class ([`GROUND_NAMES`]).
fn ground_name(class: u32) -> &'static str {
    GROUND_NAMES
        .iter()
        .find(|&&(c, _)| c == class)
        .map_or("an unnamed ground", |&(_, name)| name)
}

/// The tiles a special ground's picture covers: its size's (the import's,
/// [`h3_map::writer::ground_size`]) to the left of and above its position.
fn ground_cover(g: &Ground) -> Vec<(u8, u8)> {
    let (width, height) = h3_map::writer::ground_size(&g.template);
    let (x, y) = g.tile;
    (0..height)
        .flat_map(|dy| (0..width).map(move |dx| (dx, dy)))
        .filter_map(|(dx, dy)| x.checked_sub(dx).zip(y.checked_sub(dy)))
        .collect()
}

/// The name of the last ground covering `tile` on `level` (every ground lies on the surface), or
/// "none".
fn ground_under(
    grounds: &[(&'static str, Vec<(u8, u8)>)],
    level: u8,
    tile: (u8, u8),
) -> &'static str {
    grounds
        .iter()
        .rev()
        .find(|(_, tiles)| level == 0 && tiles.contains(&tile))
        .map_or("none", |&(name, _)| name)
}

/// Checks that no start reveal of `h.player`'s explores a tile of the rectangle ([`HiddenSpec`]).
fn hidden(
    h: &HiddenSpec,
    objects: &[(u8, MapObject)],
    tables: &Tables,
    levels: u8,
    size: u8,
) -> Result<(), String> {
    let player = match h.player.as_str() {
        "red" => 0,
        "blue" => 1,
        "tan" => 2,
        other => return Err(format!("hidden tiles of `{other}` (red, blue or tan)")),
    };
    let to = h.to.unwrap_or(h.from);
    let ([x0, y0], [x1, y1]) = (h.from, to);
    if x0 > x1 || y0 > y1 || x1 >= size || y1 >= size || h.level >= levels {
        return Err(format!(
            "hidden tiles from {:?} to {to:?} on level {}: off the map or the corners swapped",
            h.from, h.level
        ));
    }
    let code = |name: &str| {
        let i = tables.artifacts.iter().position(|a| a.name == name);
        i.and_then(|i| u16::try_from(i).ok())
    };
    let (speculum, spyglass) = (code("Speculum"), code("Spyglass"));
    // Each reveal: its centres, its radius and what reveals.
    type Reveal = (Vec<(u8, u8)>, u32, String);
    let mut reveals: Vec<Reveal> = Vec::new();
    for (_, object) in objects.iter().filter(|(l, _)| *l == h.level) {
        match object {
            MapObject::Hero(hero) if hero.owner == player => {
                let radius = hero.skills.as_ref().zip(hero.artifacts.as_ref()).map_or(
                    10,
                    |(skills, artifacts)| {
                        let scouting = skills
                            .iter()
                            .find(|&&(skill, _)| skill == SCOUTING)
                            .map_or(0, |&(_, level)| u32::from(level));
                        let worn = |a: Option<u16>| {
                            u32::from(a.is_some_and(|a| artifacts.worn.contains(&Some(a))))
                        };
                        5 + scouting + worn(speculum) + worn(spyglass)
                    },
                );
                let name = hero
                    .name
                    .clone()
                    .unwrap_or_else(|| tables.heroes[usize::from(hero.hero_type)].clone());
                reveals.push((vec![hero.tile], radius, format!("the hero {name}")));
            }
            MapObject::Town(Town {
                tile,
                template,
                owner: Some(owner),
                ..
            })
            | MapObject::AnyTown(AnyTown {
                tile,
                template,
                owner: Some(owner),
                ..
            }) if *owner == player => {
                let tower = template.class == TOWN_OBJECT && template.subclass == TOWER;
                let entrance = (tile.0.saturating_sub(2), tile.1);
                let radius = if tower { 20 } else { 5 };
                reveals.push((vec![entrance], radius, format!("the town at {entrance:?}")));
            }
            MapObject::Owned(o) if owned_by(o.body) == Some(player) => {
                reveals.push((
                    covered(&o.template, o.tile),
                    3,
                    format!("the object at {:?}", o.tile),
                ));
            }
            _ => {}
        }
    }
    for y in y0..=y1 {
        for x in x0..=x1 {
            for (centres, r, what) in &reveals {
                let seen = centres.iter().any(|&(cx, cy)| {
                    let (dx, dy) = (u32::from(x.abs_diff(cx)), u32::from(y.abs_diff(cy)));
                    dx * dx + dy * dy <= r * r + r
                });
                if seen {
                    return Err(format!(
                        "the hidden tile {:?} on level {}: {what} explores it at the start                          (radius {r})",
                        (x, y),
                        h.level
                    ));
                }
            }
        }
    }
    Ok(())
}

/// An owned object's owner (E08 T138).
fn owned_by(body: OwnedBody) -> Option<u8> {
    match body {
        OwnedBody::Owner(owner)
        | OwnedBody::RandomDwelling { owner, .. }
        | OwnedBody::Garrison { owner, .. } => owner,
        _ => None,
    }
}

/// A town with its entrance on `entrance`, and the line that describes it in the template.
fn town_object(
    t: &TownSpec,
    tables: &Tables,
    entrance: (u8, u8),
    size: u8,
) -> Result<(Town, String), String> {
    let faction = FACTIONS
        .iter()
        .position(|f| f.eq_ignore_ascii_case(t.faction.trim()))
        .ok_or_else(|| format!("unknown faction `{}`", t.faction))?;
    let template = tables
        .towns
        .iter()
        .find(|(f, _)| *f == faction as u32)
        .map(|(_, template)| template.clone())
        .ok_or_else(|| format!("no town template for {}", t.faction))?;
    let owner = match t.owner.as_str() {
        // A map town's only (E08 T78: batch E9b's players keep a town past the seventh day).
        "red" => Some(0),
        "blue" => Some(1),
        "tan" => Some(2),
        "neutral" => None,
        other => {
            return Err(format!(
                "a town's owner is red, blue, tan or neutral, not `{other}`"
            ));
        }
    };
    // The picture (8 columns, 6 rows) ends two columns east of the entrance, on its row.
    let tile = (entrance.0.saturating_add(2), entrance.1);
    if entrance.0 < 5 || entrance.1 < 5 || tile.0 >= size {
        return Err(format!(
            "a town with its entrance on {entrance:?} does not fit the map (its picture needs 5 \
             columns west of the entrance, 2 east and 5 rows north): give the hero `at`"
        ));
    }
    let buildings = match &t.buildings {
        None => TownBuildings::Standard { fort: t.fort },
        Some(_) if t.fort => {
            return Err(
                "`fort = true` is the standard set's Fort: name \"fort\" in `buildings` instead"
                    .into(),
            );
        }
        Some(names) => {
            let mut built = [0u8; 6];
            for name in names {
                let bit = building_bit(FACTIONS[faction], name)?;
                built[usize::from(bit / 8)] |= 1 << (bit % 8);
            }
            TownBuildings::Custom {
                built,
                forbidden: [0; 6],
            }
        }
    };
    let stacks = t.garrison.as_deref().unwrap_or_default();
    if stacks.len() > ARMY_SLOTS {
        return Err(format!("a garrison of {} stacks", stacks.len()));
    }
    let mut garrison = [None; ARMY_SLOTS];
    for (slot, (name, count)) in stacks.iter().enumerate() {
        let creature = lookup(&tables.creatures, name, "creature")?;
        if *count == 0 {
            return Err(format!("an empty garrison stack of {name}"));
        }
        garrison[slot] = Some((creature as u16, *count));
    }
    let owner_name = match owner {
        Some(0) => "Red",
        Some(1) => "Blue",
        Some(_) => "Tan (the computer's)",
        None => "Neutral",
    };
    let mut faction_name = FACTIONS[faction].to_owned();
    faction_name[..1].make_ascii_uppercase();
    let built = t.buildings.as_ref().map_or_else(
        || {
            let fort = if t.fort { "with" } else { "without" };
            format!("the standard buildings {fort} a fort")
        },
        |names| format!("Village Hall, {}", names.join(", ")),
    );
    let defenders = match &t.garrison {
        None => "the default garrison".to_owned(),
        Some(stacks) if stacks.is_empty() => "an empty custom garrison".to_owned(),
        Some(stacks) => {
            let stacks: Vec<String> = stacks.iter().map(|(c, n)| format!("{n} {c}")).collect();
            format!("garrison {}", stacks.join(", "))
        }
    };
    let summary = format!("{owner_name} {faction_name} town ({built}); {defenders}");
    let town = Town {
        tile,
        template,
        owner,
        garrison: t.garrison.is_some().then_some(garrison),
        tight_formation: t.tight,
        buildings,
    };
    Ok((town, summary))
}

/// A building's bit in the map, by its name or the faction's special building.
fn building_bit(faction: &str, name: &str) -> Result<u8, String> {
    let name = name.trim().to_ascii_lowercase();
    BUILDINGS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|&(_, bit)| bit)
        .or_else(|| {
            SPECIAL_BUILDINGS
                .iter()
                .find(|(f, n, _)| *f == faction && *n == name)
                .map(|&(_, _, bit)| bit)
        })
        .ok_or_else(|| format!("unknown building `{name}` for a {faction} town"))
}

fn terrain(name: &str) -> Result<Terrain, String> {
    Ok(match name {
        "dirt" => Terrain::Dirt,
        "sand" => Terrain::Sand,
        "grass" => Terrain::Grass,
        "snow" => Terrain::Snow,
        "swamp" => Terrain::Swamp,
        "rough" => Terrain::Rough,
        "subterranean" => Terrain::Subterranean,
        "lava" => Terrain::Lava,
        other => return Err(format!("unknown terrain `{other}`")),
    })
}

/// A patch's terrain: a land terrain, water (E04c T3: the coast; the map's own terrain is land)
/// or rock (E08 T22a1: the underground's walls).
fn patch_terrain(name: &str) -> Result<Terrain, String> {
    match name {
        "water" => Ok(Terrain::Water),
        "rock" => Ok(Terrain::Rock),
        _ => terrain(name),
    }
}

/// Index of a unique name in a list (ASCII case ignored).
fn lookup(list: &[String], name: &str, what: &str) -> Result<usize, String> {
    let mut hits = list
        .iter()
        .enumerate()
        .filter(|(_, n)| n.eq_ignore_ascii_case(name.trim()));
    match (hits.next(), hits.next()) {
        (Some((i, _)), None) => Ok(i),
        (Some(_), Some(_)) => Err(format!("{what} `{name}` is ambiguous; use its id")),
        (None, _) => Err(format!("unknown {what} `{name}`")),
    }
}

/// A hero of the map; on an RoE map (`roe`, E08 T128: batch E14's E14-14) without primary skills
/// or spells, which the format cannot hold: the hero type's are its own.
fn hero(
    h: &HeroSpec,
    tables: &Tables,
    tile: (u8, u8),
    name: Option<&str>,
    default_owner: &str,
    roe: bool,
) -> Result<Hero, String> {
    let hero_type = match &h.hero_type {
        NameOrId::Name(n) => lookup(&tables.heroes, n, "hero")?,
        NameOrId::Id(id) => usize::from(*id),
    };
    let class = *tables
        .hero_classes
        .get(hero_type)
        .ok_or_else(|| format!("unknown hero type {hero_type}"))?;
    let specialty = tables.specialty_text(hero_type);
    if specialty != h.specialty {
        return Err(format!(
            "{} has the specialty `{specialty}`, the spec expects `{}`",
            tables.heroes[hero_type], h.specialty
        ));
    }
    let owner = match (h.owner.as_str(), default_owner) {
        ("red", "blue") => 1, // an opponent hero always belongs to the second player
        ("red", _) => 0,
        ("blue", _) => 1,
        // A computer player's hero (E23 T7, batch 4b): the map lets no human play Tan.
        ("tan", _) => 2,
        (other, _) => return Err(format!("owner `{other}` (red, blue or tan)")),
    };
    let name = h.name.as_deref().or(name).map(str::to_owned);
    if h.defaults {
        let listed = h.primary.is_some()
            || h.experience != 0
            || !h.skills.is_empty()
            || !h.army.is_empty()
            || !h.slots.is_empty()
            || !h.artifacts.is_empty()
            || !h.backpack.is_empty()
            || h.fill_backpack.is_some()
            || !h.spells.is_empty();
        if listed {
            return Err("a hero with `defaults` lists no army, experience, skills, \
                        artifacts or spells"
                .into());
        }
        return Ok(Hero {
            tile,
            owner,
            hero_type: hero_type as u8,
            class,
            name,
            experience: None,
            skills: None,
            army: None,
            tight_formation: h.tight,
            artifacts: None,
            spells: None,
            primary: None,
        });
    }
    let primary = match (h.primary, roe) {
        (Some(_), true) => {
            return Err(
                "an RoE map holds no primary skills: its heroes take their types' \
                        (no `primary`)"
                    .into(),
            );
        }
        (None, true) => None,
        (Some(primary), false) => Some(primary),
        (None, false) => {
            return Err("`primary` is required unless the hero has `defaults`".into());
        }
    };
    if roe && !h.spells.is_empty() {
        return Err("an RoE map holds no hero spells".into());
    }
    if h.skills.len() > 8 {
        return Err("at most 8 secondary skills".into());
    }
    let skills = h
        .skills
        .iter()
        .map(|(name, level)| {
            if !(1..=3).contains(level) {
                return Err(format!("skill level {level} (1–3)"));
            }
            Ok((lookup(&tables.skills, name, "skill")? as u8, *level))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if h.army.is_empty() || h.army.len() > ARMY_SLOTS {
        return Err(format!("{} army stacks (1–{ARMY_SLOTS})", h.army.len()));
    }
    let slots: Vec<usize> = if h.slots.is_empty() {
        (0..h.army.len()).collect()
    } else if h.slots.len() != h.army.len() {
        return Err(format!(
            "{} slots for {} army stacks",
            h.slots.len(),
            h.army.len()
        ));
    } else {
        h.slots.iter().map(|&s| usize::from(s)).collect()
    };
    let mut army = [None; ARMY_SLOTS];
    for (&slot, (name, count)) in slots.iter().zip(&h.army) {
        if *count == 0 {
            return Err(format!("empty stack of {name}"));
        }
        let place = army
            .get_mut(slot)
            .ok_or_else(|| format!("army slot {slot} (0–{})", ARMY_SLOTS - 1))?;
        if place.is_some() {
            return Err(format!("two stacks in army slot {slot}"));
        }
        *place = Some((lookup(&tables.creatures, name, "creature")? as u16, *count));
    }
    let mut worn = [None; ARTIFACT_SLOTS];
    for (slot_name, artifact) in &h.artifacts {
        let slot = SLOT_NAMES
            .iter()
            .position(|s| s == slot_name)
            .ok_or_else(|| format!("unknown slot `{slot_name}`"))?;
        let names: Vec<String> = tables.artifacts.iter().map(|a| a.name.clone()).collect();
        let id = lookup(&names, artifact, "artifact")?;
        if !tables.artifacts[id].slots[slot] {
            return Err(format!("{artifact} cannot be worn in `{slot_name}`"));
        }
        worn[slot] = Some(id as u16);
    }
    let mut backpack = h
        .backpack
        .iter()
        .map(|artifact| artifact_id(tables, artifact))
        .collect::<Result<Vec<_>, String>>()?;
    if backpack.len() > BACKPACK {
        return Err(format!(
            "{} artifacts in the backpack (at most {BACKPACK})",
            backpack.len()
        ));
    }
    if let Some(fill) = &h.fill_backpack {
        let id = artifact_id(tables, fill)?;
        backpack.resize(BACKPACK, id);
    }
    if !h.spells.is_empty() && !h.artifacts.contains_key(SPELL_BOOK_SLOT) {
        return Err(format!("spells need a worn `{SPELL_BOOK_SLOT}`"));
    }
    let mut spells = [0u8; 9];
    for name in &h.spells {
        let id = lookup(&tables.spells, name, "spell")?;
        if id >= MAP_SPELLS {
            return Err(format!("{name} is not a hero spell"));
        }
        spells[id / 8] |= 1 << (id % 8);
    }
    Ok(Hero {
        tile,
        owner,
        hero_type: hero_type as u8,
        class,
        name,
        experience: Some(h.experience),
        skills: Some(skills),
        army: Some(army),
        tight_formation: h.tight,
        artifacts: Some(HeroArtifacts { worn, backpack }),
        spells: (!roe).then_some(spells),
        primary,
    })
}

fn monster(
    template: ObjectTemplate,
    tile: (u8, u8),
    count: u16,
    disposition: u8,
    flees: bool,
    treasure: Option<Treasure>,
) -> MapObject {
    MapObject::Monster(Monster {
        tile,
        template,
        count,
        disposition,
        never_flees: !flees,
        fixed_count: true,
        treasure,
    })
}

/// An ownable object by its picture (E08 T78; since E08 T89a the dwellings and random dwellings,
/// since E08 T109a the garrisons).
fn ownable(o: &OwnableSpec, tables: &Tables, size: u8) -> Result<OwnedObject, String> {
    let ctx = |e: String| format!("the ownable `{}` at {:?}: {e}", o.picture, o.at);
    let name = o.picture.to_ascii_lowercase();
    let name = name.strip_suffix(".def").unwrap_or(&name);
    let template = tables
        .ownables
        .iter()
        .find(|t| t.def.to_ascii_lowercase().strip_suffix(".def") == Some(name))
        .cloned()
        .ok_or_else(|| ctx("no such picture of an ownable object".into()))?;
    let [x, y] = o.at;
    if x >= size || y >= size {
        return Err(ctx("off the map".into()));
    }
    let abandoned = template.subclass == ABANDONED_MINE_SUBCLASS
        && matches!(template.class, MINE_OBJECT | ABANDONED_MINE_OBJECT);
    let class = template.class;
    let random = (RANDOM_DWELLING_OBJECT..=RANDOM_DWELLING_BY_FACTION_OBJECT).contains(&class);
    if !random && (!o.factions.is_empty() || o.levels.is_some()) {
        return Err(ctx("`factions` and `levels` are a random dwelling's".into()));
    }
    let garrison = matches!(class, GARRISON_OBJECT | VERTICAL_GARRISON_OBJECT);
    if !garrison && (!o.army.is_empty() || o.removable.is_some()) {
        return Err(ctx("`army` and `removable` are a garrison's".into()));
    }
    let owner = || -> Result<Option<u8>, String> {
        Ok(match o.owner.as_str() {
            "neutral" => None,
            colour => Some(
                ["red", "blue", "tan"]
                    .iter()
                    .position(|c| *c == colour)
                    .ok_or_else(|| ctx(format!("owner `{colour}` (red, blue, tan or neutral)")))?
                    as u8,
            ),
        })
    };
    let body = if abandoned {
        if o.owner != "neutral" {
            return Err(ctx("an abandoned mine has no owner".into()));
        }
        if o.resources.is_empty() {
            return Err(ctx(
                "an abandoned mine needs `resources`, at least one".into()
            ));
        }
        let mut set = 0u8;
        for name in &o.resources {
            let r = RESOURCES
                .iter()
                .position(|r| r == name)
                .ok_or_else(|| ctx(format!("unknown resource `{name}`")))?;
            set |= 1 << r;
        }
        OwnedBody::Resources(set)
    } else if !o.resources.is_empty() {
        return Err(ctx("`resources` is an abandoned mine's".into()));
    } else if garrison {
        // E08 T109a: an empty army is the editor's empty garrison (82 of the shipped neutral
        // ones); the writer refuses AB's 219 and a garrison not removable in an RoE map.
        OwnedBody::Garrison {
            owner: owner()?,
            army: army_of(&o.army, tables).map_err(|e| ctx(format!("army: {e}")))?,
            removable: o.removable.unwrap_or(true),
        }
    } else if random {
        let factions = if class == RANDOM_DWELLING_BY_FACTION_OBJECT {
            if !o.factions.is_empty() {
                return Err(ctx("a dwelling of one faction takes no `factions`".into()));
            }
            None
        } else {
            if o.factions.is_empty() {
                return Err(ctx(
                    "a random dwelling needs `factions`, at least one".into()
                ));
            }
            let mut set = 0u16;
            for name in &o.factions {
                let faction = FACTIONS
                    .iter()
                    .position(|f| f.eq_ignore_ascii_case(name.trim()))
                    .ok_or_else(|| ctx(format!("unknown faction `{name}`")))?;
                set |= 1 << faction;
            }
            Some(set)
        };
        let levels = if class == RANDOM_DWELLING_BY_LEVEL_OBJECT {
            if o.levels.is_some() {
                return Err(ctx("a dwelling of one level takes no `levels`".into()));
            }
            None
        } else {
            let [lowest, highest] = o
                .levels
                .ok_or_else(|| ctx("a random dwelling needs `levels`".into()))?;
            if lowest == 0 || lowest > highest || highest > 7 {
                return Err(ctx(format!(
                    "levels [{lowest}, {highest}]: 1 to 7, the lowest first"
                )));
            }
            Some((lowest - 1, highest - 1))
        };
        OwnedBody::RandomDwelling {
            owner: owner()?,
            factions,
            levels,
        }
    } else {
        OwnedBody::Owner(owner()?)
    };
    Ok(OwnedObject {
        tile: (x, y),
        template,
        body,
    })
}

/// A wandering monster of no encounter (E08 T78).
fn map_monster(m: &MonsterSpec, tables: &Tables, size: u8) -> Result<MapObject, String> {
    let ctx = |e: String| format!("the monster at {:?}: {e}", m.at);
    let id = lookup(&tables.creatures, &m.creature, "creature").map_err(ctx)?;
    let template = tables
        .monsters
        .iter()
        .find(|(c, _)| *c == id as u32)
        .map(|(_, t)| t.clone())
        .ok_or_else(|| ctx(format!("no wandering-monster template for {}", m.creature)))?;
    if m.count == 0 {
        return Err(ctx("a monster needs at least one creature".into()));
    }
    let disposition = m
        .disposition
        .as_deref()
        .map(|d| {
            DISPOSITIONS
                .iter()
                .position(|n| n.eq_ignore_ascii_case(d.trim()))
                .ok_or_else(|| ctx(format!("unknown disposition `{d}`")))
        })
        .transpose()?;
    let [x, y] = m.at;
    if x >= size || y >= size {
        return Err(ctx("off the map".into()));
    }
    Ok(MapObject::Monster(Monster {
        tile: (x, y),
        template,
        count: m.count,
        // Savage unless given: it never joins.
        disposition: disposition.map_or(4, |d| d as u8),
        never_flees: !m.flees,
        fixed_count: !m.grows,
        treasure: None,
    }))
}

/// The map's timed events in the spec's order (E08 T78).
fn timed_events(specs: &[TimedEventSpec]) -> Result<Vec<TimedEvent>, String> {
    specs
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let ctx = |err: String| format!("timed event {} (`{}`): {err}", i + 1, e.name);
            if e.day == 0 {
                return Err(ctx("`day` is the game's day, 1 or later".into()));
            }
            if e.players.is_empty() {
                return Err(ctx("no `players`".into()));
            }
            let mut players = 0u8;
            for colour in &e.players {
                let c = COLOURS
                    .iter()
                    .position(|c| c.eq_ignore_ascii_case(colour.trim()))
                    .ok_or_else(|| ctx(format!("unknown colour `{colour}`")))?;
                players |= 1 << c;
            }
            Ok(TimedEvent {
                name: e.name.clone(),
                message: e.message.clone(),
                resources: resources(&e.resources).map_err(ctx)?,
                players,
                human: e.human,
                computer: e.computer,
                first_day: e.day - 1,
                interval: e.interval,
            })
        })
        .collect()
}

/// A monster's treasure (E08 T56).
fn treasure_of(t: &TreasureSpec, tables: &Tables) -> Result<Treasure, String> {
    Ok(Treasure {
        text: t.text.clone(),
        resources: resources(&t.resources)?,
        artifact: t
            .artifact
            .as_deref()
            .map(|a| artifact_id(tables, a))
            .transpose()?,
    })
}

/// Seven amounts in [`RESOURCES`] order from a table of names.
fn resources(by_name: &BTreeMap<String, i32>) -> Result<[i32; 7], String> {
    let mut amounts = [0; 7];
    for (name, &amount) in by_name {
        let r = RESOURCES
            .iter()
            .position(|r| r == name)
            .ok_or_else(|| format!("unknown resource `{name}`"))?;
        amounts[r] = amount;
    }
    Ok(amounts)
}

fn artifact_id(tables: &Tables, name: &str) -> Result<u16, String> {
    let names: Vec<String> = tables.artifacts.iter().map(|a| a.name.clone()).collect();
    Ok(lookup(&names, name, "artifact")? as u16)
}

fn spell_id(tables: &Tables, name: &str) -> Result<u8, String> {
    let id = lookup(&tables.spells, name, "spell")?;
    if id >= MAP_SPELLS {
        return Err(format!("{name} is not a hero spell"));
    }
    Ok(id as u8)
}

fn spell_ids(tables: &Tables, names: &[String]) -> Result<Vec<u8>, String> {
    names.iter().map(|name| spell_id(tables, name)).collect()
}

/// A map town as written (E09 T44, batch TWN-5): a town of any kind when it has spells or is
/// its owner's main town (the town lane's writer object; the same bytes as `town` with neither),
/// else `town`; a main town's faction noted for its owner (`main_factions`).
fn map_town(
    t: &MapTownSpec,
    town: Town,
    tables: &Tables,
    main_factions: &mut [Option<u32>; PLAYERS],
) -> Result<MapObject, String> {
    let at = |e: String| format!("the town at {:?}: {e}", t.entrance);
    let spells = TownSpells {
        required: spell_ids(tables, &t.required_spells).map_err(at)?,
        banned: spell_ids(tables, &t.banned_spells).map_err(at)?,
    };
    if t.generates_hero && !t.main {
        return Err(at(
            "`generates_hero` is a main town's (`main = true`)".into()
        ));
    }
    let main = if t.main {
        let Some(owner) = town.owner else {
            return Err(at("a neutral town is no player's main town".into()));
        };
        let noted = &mut main_factions[usize::from(owner)];
        if noted.is_some() {
            return Err(at(format!("a second main town of {}", t.owner)));
        }
        *noted = Some(town.template.subclass);
        Some(MainTown {
            generates_hero: t.generates_hero,
        })
    } else {
        None
    };
    if main.is_none() && spells == TownSpells::default() {
        return Ok(MapObject::Town(town));
    }
    Ok(MapObject::AnyTown(AnyTown {
        main,
        spells,
        ..AnyTown::from(&town)
    }))
}

/// An army of at most seven stacks of one or more creatures.
fn army_of(
    stacks: &[(String, u16)],
    tables: &Tables,
) -> Result<[Option<(u16, u16)>; ARMY_SLOTS], String> {
    if stacks.len() > ARMY_SLOTS {
        return Err(format!("{} stacks (1–{ARMY_SLOTS})", stacks.len()));
    }
    let mut army = [None; ARMY_SLOTS];
    for (slot, (name, count)) in stacks.iter().enumerate() {
        if *count == 0 {
            return Err(format!("an empty stack of {name}"));
        }
        army[slot] = Some((lookup(&tables.creatures, name, "creature")? as u16, *count));
    }
    Ok(army)
}

/// A message record from a text and guards: none without either (E08 T56).
fn message_of(
    text: Option<&String>,
    guards: &[(String, u16)],
    tables: &Tables,
) -> Result<Option<Message>, String> {
    if text.is_none() && guards.is_empty() {
        return Ok(None);
    }
    let guards = if guards.is_empty() {
        None
    } else {
        Some(army_of(guards, tables).map_err(|e| format!("guards: {e}"))?)
    };
    Ok(Some(Message {
        text: text.cloned().unwrap_or_default(),
        guards,
    }))
}

/// A reward record (E08 T56).
fn rewards_of(g: &GivesSpec, tables: &Tables) -> Result<Rewards, String> {
    let skills = g
        .skills
        .iter()
        .map(|(name, level)| {
            if !(1..=3).contains(level) {
                return Err(format!("skill level {level} (1–3)"));
            }
            Ok((lookup(&tables.skills, name, "skill")? as u8, *level))
        })
        .collect::<Result<_, String>>()?;
    let creatures = g
        .creatures
        .iter()
        .map(|(name, count)| {
            if *count == 0 {
                return Err(format!("an empty stack of {name}"));
            }
            Ok(Stack {
                creature: lookup(&tables.creatures, name, "creature")? as u16,
                count: *count,
            })
        })
        .collect::<Result<_, String>>()?;
    Ok(Rewards {
        experience: g.experience,
        mana: g.mana,
        morale: g.morale,
        luck: g.luck,
        resources: resources(&g.resources)?,
        primary: g.primary,
        skills,
        artifacts: g
            .artifacts
            .iter()
            .map(|a| artifact_id(tables, a))
            .collect::<Result<_, _>>()?,
        spells: g
            .spells
            .iter()
            .map(|s| spell_id(tables, s))
            .collect::<Result<_, _>>()?,
        creatures,
    })
}

/// The tiles of a grid's copies, the first on `at` (E08 T56).
fn grid_tiles(at: [u8; 2], grid: Grid, size: u8) -> Result<Vec<(u8, u8)>, String> {
    if grid.columns == 0 || grid.rows == 0 {
        return Err(format!("a grid at {at:?} of no copies"));
    }
    let mut tiles = Vec::new();
    for row in 0..grid.rows {
        for column in 0..grid.columns {
            let x = u16::from(at[0]) + u16::from(column) * u16::from(grid.step[0]);
            let y = u16::from(at[1]) + u16::from(row) * u16::from(grid.step[1]);
            match (u8::try_from(x), u8::try_from(y)) {
                (Ok(x), Ok(y)) if x < size && y < size => tiles.push((x, y)),
                _ => {
                    return Err(format!(
                        "a grid at {at:?}: the copy at ({x}, {y}) is off the map"
                    ));
                }
            }
        }
    }
    Ok(tiles)
}

/// The template of a reward class and subclass (E08 T56).
fn reward_template(tables: &Tables, class: u32, subclass: u32) -> Result<ObjectTemplate, String> {
    tables
        .rewards
        .iter()
        .find(|t| t.class == class && t.subclass == subclass)
        .cloned()
        .ok_or_else(|| format!("no template of class {class}, subclass {subclass}"))
}

/// The map's objects that hand a visiting hero something (E08 T56), in the spec's order of kinds:
/// artifacts, scrolls, shrines, huts, boxes, events, bottles (E08 T67).
fn reward_objects(map: &MapSpec, tables: &Tables) -> Result<Vec<MapObject>, String> {
    let mut objects = Vec::new();
    let mut place = |at: [u8; 2], grid: Grid, template: ObjectTemplate, body: RewardBody| {
        for tile in grid_tiles(at, grid, map.size)? {
            objects.push(MapObject::Reward(RewardObject {
                tile,
                template: template.clone(),
                body: body.clone(),
            }));
        }
        Ok::<_, String>(())
    };
    for a in &map.artifact {
        let ctx = |e: String| format!("the artifact at {:?}: {e}", a.at);
        let (class, subclass) = match (&a.artifact, &a.random) {
            (Some(name), None) => (
                ARTIFACT_OBJECT,
                u32::from(artifact_id(tables, name).map_err(ctx)?),
            ),
            (None, Some(kind)) => {
                let i = RANDOM_ARTIFACTS
                    .iter()
                    .position(|k| k.eq_ignore_ascii_case(kind.trim()))
                    .ok_or_else(|| ctx(format!("unknown random artifact `{kind}`")))?;
                (RANDOM_ARTIFACT_OBJECTS[i], 0)
            }
            _ => return Err(ctx("either `artifact` or `random`".into())),
        };
        let template = reward_template(tables, class, subclass).map_err(ctx)?;
        let message = message_of(a.text.as_ref(), &a.guards, tables).map_err(ctx)?;
        place(a.at, a.grid, template, RewardBody::Artifact(message)).map_err(ctx)?;
    }
    for sc in &map.scroll {
        let ctx = |e: String| format!("the scroll at {:?}: {e}", sc.at);
        let spell = spell_id(tables, &sc.spell).map_err(ctx)?;
        let message = message_of(sc.text.as_ref(), &sc.guards, tables).map_err(ctx)?;
        let template = reward_template(tables, SCROLL_OBJECT, 0).map_err(ctx)?;
        place(
            sc.at,
            sc.grid,
            template,
            RewardBody::Scroll { message, spell },
        )
        .map_err(ctx)?;
    }
    for sh in &map.shrine {
        let ctx = |e: String| format!("the shrine at {:?}: {e}", sh.at);
        let class = match sh.level {
            1..=3 => SHRINE_OBJECTS[usize::from(sh.level - 1)],
            other => return Err(ctx(format!("level {other} (1–3)"))),
        };
        let spell = sh
            .spell
            .as_deref()
            .map(|s| spell_id(tables, s))
            .transpose()
            .map_err(ctx)?;
        let template = reward_template(tables, class, 0).map_err(ctx)?;
        place(sh.at, sh.grid, template, RewardBody::Shrine(spell)).map_err(ctx)?;
    }
    for h in &map.hut {
        let ctx = |e: String| format!("the witch hut at {:?}: {e}", h.at);
        let skills = h
            .skills
            .as_ref()
            .map(|names| {
                let mut mask = [0u8; 4];
                for name in names {
                    let id = lookup(&tables.skills, name, "skill")?;
                    mask[id / 8] |= 1 << (id % 8);
                }
                Ok::<_, String>(mask)
            })
            .transpose()
            .map_err(ctx)?;
        let template = reward_template(tables, WITCH_HUT_OBJECT, 0).map_err(ctx)?;
        place(h.at, h.grid, template, RewardBody::WitchHut(skills)).map_err(ctx)?;
    }
    for b in &map.pandora {
        let ctx = |e: String| format!("the box at {:?}: {e}", b.at);
        let message = message_of(b.text.as_ref(), &b.guards, tables).map_err(ctx)?;
        let rewards = rewards_of(&b.gives, tables).map_err(ctx)?;
        let template = reward_template(tables, PANDORA_OBJECT, 0).map_err(ctx)?;
        place(
            b.at,
            b.grid,
            template,
            RewardBody::Pandora { message, rewards },
        )
        .map_err(ctx)?;
    }
    for e in &map.event {
        let ctx = |err: String| format!("the event at {:?}: {err}", e.at);
        let mut players = 0u8;
        for colour in &e.players {
            let i = COLOURS
                .iter()
                .position(|c| c.eq_ignore_ascii_case(colour.trim()))
                .ok_or_else(|| ctx(format!("unknown colour `{colour}`")))?;
            players |= 1 << i;
        }
        let event = Event {
            message: message_of(e.text.as_ref(), &e.guards, tables).map_err(ctx)?,
            rewards: rewards_of(&e.gives, tables).map_err(ctx)?,
            players,
            computer: e.computer,
            removed_after_visit: e.removed,
        };
        let template = reward_template(tables, EVENT_OBJECT, 0).map_err(ctx)?;
        place(e.at, e.grid, template, RewardBody::Event(event)).map_err(ctx)?;
    }
    for b in &map.bottle {
        let ctx = |err: String| format!("the bottle at {:?}: {err}", b.at);
        let template = reward_template(tables, OCEAN_BOTTLE, 0).map_err(ctx)?;
        place(b.at, b.grid, template, RewardBody::Sign(b.text.clone())).map_err(ctx)?;
    }
    Ok(objects)
}

/// The format the spec's map is written in (E08 T56).
///
/// # Errors
/// A format other than "sod" or "roe".
pub fn map_format(spec: &Spec) -> Result<Format, String> {
    match spec.map.format.as_deref().map(str::trim) {
        None => Ok(Format::Sod),
        Some(f) if f.eq_ignore_ascii_case("sod") => Ok(Format::Sod),
        Some(f) if f.eq_ignore_ascii_case("roe") => Ok(Format::RoE),
        Some(other) => Err(format!("unknown map format `{other}` (sod or roe)")),
    }
}

/// The objects of `spec` the writer takes as extras ([`h3_map::writer::write_with_conditions`];
/// E12 T10): the Seer's Huts (`[[map.seer]]`) with their quests, in the spec's order, written
/// after the map's other objects.
///
/// # Errors
/// A seer in an RoE map, on no level or off the map; an unknown picture, artifact or creature;
/// both missions or neither, an empty one, more than 7 stacks or an empty stack.
pub fn extras(spec: &Spec, tables: &Tables) -> Result<Extras, String> {
    let roe = map_format(spec)? == Format::RoE;
    let levels = 1 + u8::from(spec.map.underground.is_some());
    let size = spec.map.size;
    let mut extras = Extras::default();
    for s in &spec.map.seer {
        let ctx = |e: String| format!("the Seer's Hut at {:?}: {e}", s.at);
        if roe {
            return Err(ctx(
                "an RoE map stores one artifact as a seer's quest: SoD maps only".into(),
            ));
        }
        if s.level >= levels {
            return Err(ctx(format!(
                "level {}: no such level (`[map.underground]` adds level 1)",
                s.level
            )));
        }
        let [x, y] = s.at;
        if x == 0 || x >= size || y >= size {
            return Err(ctx("off the map (the hut is the tile west of `at`)".into()));
        }
        let name = s.picture.to_ascii_lowercase();
        let name = name.strip_suffix(".def").unwrap_or(&name);
        let template = tables
            .seers
            .iter()
            .find(|t| t.def.to_ascii_lowercase().strip_suffix(".def") == Some(name))
            .cloned()
            .ok_or_else(|| ctx(format!("no Seer's Hut picture `{}`", s.picture)))?;
        let mission = match (&s.artifacts, &s.creatures) {
            (Some(names), None) if !names.is_empty() => Mission::Artifacts(
                names
                    .iter()
                    .map(|n| artifact_id(tables, n))
                    .collect::<Result<_, _>>()
                    .map_err(ctx)?,
            ),
            (None, Some(stacks)) if !stacks.is_empty() => {
                if stacks.len() > ARMY_SLOTS {
                    return Err(ctx(format!("{} stacks (1–{ARMY_SLOTS})", stacks.len())));
                }
                let stacks = stacks.iter().map(|(name, count)| {
                    if *count == 0 {
                        return Err(format!("an empty stack of {name}"));
                    }
                    Ok(Stack {
                        creature: lookup(&tables.creatures, name, "creature")? as u16,
                        count: *count,
                    })
                });
                Mission::Army(stacks.collect::<Result<_, _>>().map_err(ctx)?)
            }
            _ => {
                return Err(ctx(
                    "a quest is `artifacts` or `creatures`, exactly one, not empty".into(),
                ));
            }
        };
        extras.quests.insert(extras.objects.len(), mission);
        extras.objects.push(AnyObject {
            level: s.level,
            tile: (x, y),
            template,
            owner: None,
        });
    }
    Ok(extras)
}

/// One line describing a hero as the user should see it in the game.
fn hero_summary(h: &HeroSpec, hero: &Hero, tables: &Tables) -> String {
    let owner = ["Red", "Blue", "Tan (the computer)"][usize::from(hero.owner.min(2))];
    let name = hero
        .name
        .as_deref()
        .unwrap_or(&tables.heroes[usize::from(hero.hero_type)]);
    if h.defaults {
        return format!(
            "{owner} hero **{name}** ({}, specialty {}): everything its hero type's own (army, \
             skills, artifacts, spells)",
            tables.heroes[usize::from(hero.hero_type)],
            h.specialty,
        );
    }
    let primary = h.primary.map_or_else(
        || "its hero type's primary skills".to_owned(),
        |[a, d, p, k]| format!("attack {a}, defense {d}, power {p}, knowledge {k}"),
    );
    let skills = if h.skills.is_empty() {
        "no skills".to_owned()
    } else {
        h.skills
            .iter()
            .map(|(s, l)| format!("{} {s}", LEVELS[usize::from(*l) - 1]))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut army = h
        .army
        .iter()
        .map(|(c, n)| format!("{n} {c}"))
        .collect::<Vec<_>>()
        .join(", ");
    if !h.slots.is_empty() {
        let slots: Vec<String> = h.slots.iter().map(u8::to_string).collect();
        let _ = write!(army, " (slots {})", slots.join(", "));
    }
    let mut artifacts = h
        .artifacts
        .iter()
        .map(|(slot, a)| format!("{a} ({slot})"))
        .collect::<Vec<_>>()
        .join(", ");
    let filled = h
        .fill_backpack
        .iter()
        .map(|a| format!("the backpack filled to {BACKPACK} with {a}"));
    let carried = h
        .backpack
        .iter()
        .map(|a| format!("{a} (backpack)"))
        .chain(filled);
    artifacts = (!artifacts.is_empty())
        .then_some(artifacts)
        .into_iter()
        .chain(carried)
        .collect::<Vec<_>>()
        .join(", ");
    if artifacts.is_empty() {
        artifacts = "no artifacts".into();
    }
    let spells = if h.spells.is_empty() {
        "no spells".to_owned()
    } else {
        format!("spells {}", h.spells.join(", "))
    };
    let level = if h.experience == 0 {
        String::new()
    } else {
        format!(", {} experience", h.experience)
    };
    format!(
        "{owner} hero **{}** ({}, specialty {}{level}): {primary}; {skills}; {artifacts}; \
         {spells}; army {army}",
        name,
        tables.heroes[usize::from(hero.hero_type)],
        h.specialty,
    )
}

fn encounter_text(
    out: &mut String,
    enc: &Encounter,
    own: &str,
    against: Option<&str>,
    more: &[String],
) {
    let questions = if enc.questions.is_empty() {
        String::new()
    } else {
        format!(" ({})", enc.questions.join(", "))
    };
    if !out.ends_with("\n\n") {
        out.push('\n');
    }
    let _ = writeln!(out, "## {} — {}{questions}\n", enc.id, enc.title);
    let _ = writeln!(out, "- {own}");
    if let Some(against) = against {
        let _ = writeln!(out, "- Opponent: {against}");
    }
    if enc.level == 1 {
        let _ = writeln!(out, "- On the underground level.");
    }
    for hero in more {
        let _ = writeln!(out, "- {hero}");
    }
    let _ = writeln!(out);
    for (i, step) in enc.procedure.iter().enumerate() {
        let _ = writeln!(out, "{}. {step}", i + 1);
    }
    if enc.record.is_empty() {
        return;
    }
    let _ = writeln!(out, "\n**Record**\n");
    for r in &enc.record {
        if let Some(field) = &r.field {
            let _ = writeln!(out, "- {field}: ");
        }
        if let Some(columns) = &r.table {
            if !out.ends_with("\n\n") {
                out.push('\n');
            }
            let _ = writeln!(out, "| {} |", columns.join(" | "));
            let _ = writeln!(out, "|{}", "---|".repeat(columns.len()));
            let empty = if r.labels.is_empty() { 1 } else { 0 };
            for _ in 0..r.rows.unwrap_or(empty) {
                let _ = writeln!(out, "|{}", "   |".repeat(columns.len()));
            }
            for label in &r.labels {
                let rest = "   |".repeat(columns.len().saturating_sub(1));
                let _ = writeln!(out, "| {label} |{rest}");
            }
            let _ = writeln!(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tables::{Artifact, Specialty};

    fn tables() -> Tables {
        let mut slots = [false; ARTIFACT_SLOTS];
        slots[13] = true;
        let mut book = [false; ARTIFACT_SLOTS];
        book[17] = true;
        Tables {
            creatures: vec!["Pikeman".into(), "Archangel".into()],
            heroes: vec![
                "Orrin".into(),
                "Sylvia".into(),
                "Twin".into(),
                "Twin".into(),
            ],
            hero_classes: vec![0, 0, 1, 1],
            specialties: vec![
                Specialty { kind: 0, id: 0 },
                Specialty { kind: 2, id: 6 },
                Specialty { kind: 1, id: 1 },
                Specialty { kind: 3, id: 9 },
            ],
            skills: vec!["Archery".into(), "Armorer".into()],
            artifacts: vec![
                Artifact {
                    name: "Ballista".into(),
                    slots,
                },
                Artifact {
                    name: "Spell Book".into(),
                    slots: book,
                },
            ],
            spells: (0..=MAP_SPELLS).map(|i| format!("Spell {i}")).collect(),
            monsters: vec![(
                0,
                ObjectTemplate::from_objects_txt(
                    "AvWPike.def 011111111111111111111111111111111111111111111111 \
                     100000000000000000000000000000000000000000000000 111111111 000000100 54 0 2 0",
                )
                .expect("template"),
            )],
            // Wood and gold piles (E08 T16b); no gems template, to see the error.
            piles: [(0, "AVTwood0.def"), (6, "AVTgold0.def")]
                .map(|(id, def)| {
                    let line = format!(
                        "{def} 011111111111111111111111111111111111111111111111 \
                         100000000000000000000000000000000000000000000000 111111111 000000001 \
                         79 {id} 5 0"
                    );
                    (
                        id,
                        ObjectTemplate::from_objects_txt(&line).expect("template"),
                    )
                })
                .to_vec(),
            // A Clover Field; Favorable Winds' 3 × 3 picture (E08 T67).
            grounds: [
                "AVXcf0.def 111111111111111111111111111111111111111111111111 \
                 000000000000000000000000000000000000000000000000 111111111 011111111 222 0 0 1",
                "AVXfw5.def 111111111111111111111111111111111111111111111111 \
                 000000000000000000000000000000000000000000000000 100000000 100000000 225 0 0 1",
            ]
            .map(|line| ObjectTemplate::from_objects_txt(line).expect("template"))
            .to_vec(),
            // The land Cartographer (E08 T32a), a tree and the light blue Border Gate (E08 T36a),
            // the game's lines.
            plains: [
                "AVXmaps0.def 001111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 010111111 13 1 0 0",
                "AVLtr3d0.def 011111111111111111111111111111111111111111111111 \
                 000000000000000000000000000000000000000000000000 111111111 000010101 155 0 0 0",
                "avxbgt00.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 212 0 0 0",
                // The Treasure Chest (E08 T56).
                "AVTchst0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 101 0 5 0",
                // A boat and Flotsam (E08 T67).
                "AVXboat1.def 101111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 100000000 100000000 8 1 0 0",
                "AVAflot0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 100000000 100000000 29 0 0 0",
                // A Windmill (E08 T78).
                "AVMwndd0.def 101111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 112 0 0 0",
                // A Refugee Camp (E08 T89a).
                "AVGrefg0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 78 0 0 0",
                // The teleporters (E08 T99a): a one-way entrance and exit of channel 0, a two-way
                // monolith of channel 7, the gate, the Whirlpool.
                "AVXmn1b0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 011111111 011111111 43 0 0 0",
                "AVXmx1b0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 011111111 011111111 44 0 0 0",
                "AVXmn8b0.def 001111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 011111111 011111111 45 7 0 0",
                "AvTCave.def 000111111011111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 011111111 011111111 103 0 0 0",
                "AVXwhrl0.def 000111110001111111111111111111111111111111111111 \
                 111000001110000000000000000000000000000000000000 100000000 100000000 111 0 0 1",
                // Three bonus visitables (E08 T109a): the Magic Spring, the Watering Hole, the
                // Sirens.
                "AVXmags0.def 001111111111111111111111111111111111111111111111 \
                 110000000000000000000000000000000000000000000000 111111111 000100000 48 0 0 0",
                "AVXwtrh0.def 000011111111111111111111111111111111111111111111 \
                 111100000000000000000000000000000000000000000000 111111111 000100000 110 0 0 0",
                "AVXsirn0.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 100000000 100000000 92 0 0 0",
                // Four creature banks (E08 T119): the Griffin Conservatory (entered at its
                // anchor), the Crypt, Dragon Utopia, the Shipwreck.
                "AVXbnk30.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 16 2 0 0",
                "AVXgyne0.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 000010101 84 0 0 0",
                "AVSutop0.def 100011111000001100001111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 25 0 0 0",
                "AVAwrek0.def 001111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 100000000 100000000 85 0 0 0",
                // The Tavern and the Den of Thieves (E09 T34).
                "AVXtvrn0.def 001111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 95 0 0 0",
                "AVXdend0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 97 0 0 0",
                // The trades and services (E08 T128), the game's lines: the Altar, the Black
                // Market, the Hill Fort's two, the Trading Post's three, the War Machine
                // Factory, the Freelancer's Guild.
                "AvXAltar.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 2 0 0 0",
                "AVXmktb0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 7 0 0 0",
                "AVXhild0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000001 35 0 0 0",
                "AVXhilg0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000100 35 0 0 0",
                "AVXpost0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000101 99 0 0 0",
                "AVXpstr0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000100000 99 0 0 0",
                "AVXpsSn.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000001000 221 0 0 0",
                "AVGsieg0.def 001111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 106 0 0 0",
                "avxfgld.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 213 0 0 0",
                // E09 T75: the Grail and an Obelisk (batch TWN-8).
                "AVZgrail.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 011111111 000000001 36 0 4 0",
                "AvXOblG.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000001 57 0 0 0",
                // E12 T10: the Eye of the Magi and the Hut of the Magi (batch MOB-1).
                "AVXeyem0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 27 0 0 0",
                "AVXhutm0.def 101111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 37 0 0 0",
            ]
            .map(|line| ObjectTemplate::from_objects_txt(line).expect("template"))
            .to_vec(),
            // E12 T10: two Seer's Huts, the game's lines; no `AVXseey0`, to see the error.
            seers: [
                "AVXseer0.def 101111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 83 0 0 0",
                "AVXseeb0.def 101111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 83 2 0 0",
            ]
            .map(|line| ObjectTemplate::from_objects_txt(line).expect("template"))
            .to_vec(),
            // A Stronghold (E04c T5b), the game's line; no Castle template, to see the error.
            towns: vec![(
                6,
                ObjectTemplate::from_objects_txt(
                    "AVCstrx0.def 000001110000011110001111111111111111111111111111 \
                     001000000000000000000000000000000000000000000000 011111111 011111111 98 6 1 0",
                )
                .expect("template"),
            )],
            // E08 T56: the game's lines of an artifact (as the fixture's Ballista), a random
            // artifact, a scroll, a first-circle Shrine, a Witch Hut, a box and an event; no
            // second-circle Shrine, to see the error.
            rewards: [
                "AVA0000.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000001 5 0 4 0",
                "AVArand.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000001 65 0 4 0",
                "AVA0001.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000001 93 0 4 0",
                "AVXl1sh0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 88 0 0 0",
                "AVSwtch0.def 101111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 113 0 0 0",
                "AVA0128.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 000000001 6 0 4 0",
                "AVZevnt0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 111111111 26 0 0 0",
                // The Ocean Bottle (E08 T67).
                "AVXbttl0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 100000000 100000000 59 0 0 0",
            ]
            .map(|line| ObjectTemplate::from_objects_txt(line).expect("template"))
            .to_vec(),
            // E08 T78: the game's lines of a grass sawmill, a crystal cavern, the abandoned mine
            // and SoD's grass one, a Lighthouse and a Shipyard.
            ownables: [
                "AVMsawg0.def 000011110011111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 000010100 53 0 0 0",
                "AVMcrys0.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 000000100 53 4 0 0",
                "AVXabnd0.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 000000001 53 7 0 0",
                "AVXamGr.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 000000100 220 7 0 0",
                "AVXlths0.def 011111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 010111111 42 0 0 0",
                "AVXshyd0.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 011111111 011111111 87 0 0 0",
                // E08 T89a: a Guardhouse, the Golem Factory, a random dwelling, one of level 3
                // and one of Inferno's.
                "AVGpike0.def 001111111011111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 17 56 0 0",
                "AVGgolm0.def 001111111111111111111111111111111111111111111111 \
                 100000000000000000000000000000000000000000000000 111111111 011111111 20 1 0 0",
                "avrcgen0.def 001111110011111111111111111111111111111111111111 \
                 110000000000000000000000000000000000000000000000 111111111 011111111 216 0 0 0",
                "avrcgen3.def 001111110011111111111111111111111111111111111111 \
                 110000000000000000000000000000000000000000000000 111111111 011111111 217 2 0 0",
                "avrcgn03.def 001111110011111111111111111111111111111111111111 \
                 110000000000000000000000000000000000000000000000 111111111 011111111 218 3 0 0",
                // E08 T109a: a horizontal garrison and AB's vertical anti-magic one.
                "AVCgar10.def 000111111111111111111111111111111111111111111111 \
                 010000000000000000000000000000000000000000000000 111111111 011111111 33 0 0 0",
                "avcvgarm.def 011111110111111101111111111111111111111111111111 \
                 000000001000000000000000000000000000000000000000 111111111 011111111 219 1 0 0",
            ]
            .map(|line| ObjectTemplate::from_objects_txt(line).expect("template"))
            .to_vec(),
        }
    }

    const SIEGE: &str = r#"
        [map]
        name = "Siege"
        description = "d"
        terrain = "rough"

        [[encounter]]
        id = "S1"
        title = "A siege"
        [encounter.hero]
        type = "Sylvia"
        specialty = "resource gold"
        at = [10, 10]
        primary = [1, 1, 1, 1]
        army = [["Archangel", 2]]
        [encounter.opponent.town]
        faction = "Stronghold"
        buildings = ["fort", "citadel", "tavern", "Escape Tunnel"]
        garrison = [["Pikeman", 10], ["Archangel", 1]]
        tight = true
        [encounter.opponent.hero]
        type = "Orrin"
        specialty = "skill Archery"
        primary = [0, 0, 0, 0]
        army = [["Pikeman", 1]]
    "#;

    #[test]
    fn a_town_stands_north_of_the_hero_with_its_visitor_on_the_entrance() {
        let spec = parse(SIEGE).expect("spec");
        let (map, text) = build(&spec, &tables(), "t.h3m").expect("build");
        let [
            MapObject::Hero(attacker),
            MapObject::Town(town),
            MapObject::Hero(visitor),
        ] = &map.objects[..]
        else {
            panic!("not a hero, a town and its visitor: {:?}", map.objects);
        };
        assert_eq!((attacker.tile, attacker.owner), ((10, 10), 0));
        // The entrance two columns west of the town's position, north of the attacker.
        assert_eq!(
            (town.tile, town.owner, town.template.subclass),
            ((12, 9), Some(1), 6)
        );
        assert_eq!((visitor.tile, visitor.owner), ((10, 9), 1));
        // Fort 3, Citadel 4, Tavern 6, the Escape Tunnel 18 (the Stronghold's).
        assert_eq!(
            town.buildings,
            TownBuildings::Custom {
                built: [0b0101_1000, 0, 0b0000_0100, 0, 0, 0],
                forbidden: [0; 6]
            }
        );
        assert_eq!(
            town.garrison.map(|g| g[..2].to_vec()),
            Some(vec![Some((0, 10)), Some((1, 1))])
        );
        assert!(town.tight_formation && map.players[1].is_some());
        assert!(text.contains(
            "- Opponent: Blue Stronghold town (Village Hall, fort, citadel, tavern, Escape Tunnel); \
             garrison 10 Pikeman, 1 Archangel; visiting hero: Blue hero **S1**"
        ));
        // A neutral town with the standard buildings and the default garrison, and no Blue player.
        let neutral = SIEGE
            .replace(
                "faction = \"Stronghold\"",
                "faction = \"stronghold\"\nowner = \"neutral\"",
            )
            .replace(
                "buildings = [\"fort\", \"citadel\", \"tavern\", \"Escape Tunnel\"]\n",
                "",
            )
            .replace("garrison = [[\"Pikeman\", 10], [\"Archangel\", 1]]\n", "");
        let neutral = &neutral[..neutral.find("[encounter.opponent.hero]").expect("hero")];
        let (map, text) = build(&parse(neutral).expect("spec"), &tables(), "t.h3m").expect("build");
        let MapObject::Town(town) = &map.objects[1] else {
            panic!("not a town: {:?}", map.objects[1]);
        };
        assert_eq!(
            (town.owner, town.garrison, town.buildings),
            (None, None, TownBuildings::Standard { fort: false })
        );
        assert!(map.players[1].is_none());
        assert!(text.contains(
            "Neutral Stronghold town (the standard buildings without a fort); the default garrison"
        ));
    }

    #[test]
    fn tan_is_the_computer_s_player() {
        // E23 T7 (batch 4b): a town and its visiting hero of Tan, which no human may play.
        let tan = SIEGE.replace("tight = true\n", "tight = true\n        owner = \"tan\"\n");
        let tan = tan.replace(
            "specialty = \"skill Archery\"\n",
            "specialty = \"skill Archery\"\n        owner = \"tan\"\n",
        );
        let (map, text) = build(&parse(&tan).expect("spec"), &tables(), "t.h3m").expect("build");
        let [_, MapObject::Town(town), MapObject::Hero(visitor)] = &map.objects[..] else {
            panic!("not a hero, a town and its visitor: {:?}", map.objects);
        };
        assert_eq!((town.owner, visitor.owner), (Some(2), 2));
        let player = map.players[2].as_ref().expect("Tan");
        assert!(!player.human && player.computer && map.players[1].is_none());
        assert!(text.contains("Tan (the computer's) Stronghold town"));
        assert!(text.contains("visiting hero: Tan (the computer) hero **S1**"));
        // A town's visitor is its owner's.
        let mixed = SIEGE.replace("tight = true\n", "tight = true\n        owner = \"tan\"\n");
        let error = build(&parse(&mixed).expect("spec"), &tables(), "t.h3m").expect_err("mixed");
        assert!(
            error.contains("a town's visiting hero is its owner's"),
            "{error}"
        );
        let green = SIEGE.replace(
            "specialty = \"skill Archery\"\n",
            "specialty = \"skill Archery\"\n        owner = \"green\"\n",
        );
        let error = build(&parse(&green).expect("spec"), &tables(), "t.h3m").expect_err("green");
        assert!(
            error.contains("owner `green` (red, blue or tan)"),
            "{error}"
        );
    }

    #[test]
    fn a_map_town_belongs_to_its_owner_and_no_encounter() {
        // E23 T7 (batch 4b): Tan's own Tavern town far from the battle.
        let spec = SIEGE.replace(
            "[[encounter]]",
            "[[map.town]]\n        entrance = [24, 20]\n        faction = \"stronghold\"\n        \
             owner = \"tan\"\n        buildings = [\"tavern\"]\n\n        [[encounter]]",
        );
        let (map, _) = build(&parse(&spec).expect("spec"), &tables(), "t.h3m").expect("build");
        let MapObject::Town(town) = map.objects.last().expect("objects") else {
            panic!("not a town: {:?}", map.objects.last());
        };
        assert_eq!((town.tile, town.owner), ((26, 20), Some(2)));
        assert!(
            map.players[2]
                .as_ref()
                .is_some_and(|p| p.computer && !p.human)
        );
        let bad = spec.replace("entrance = [24, 20]", "entrance = [2, 20]");
        let error = build(&parse(&bad).expect("spec"), &tables(), "t.h3m").expect_err("bad");
        assert!(error.starts_with("the town at [2, 20]: "), "{error}");
        // E08 T78: a map town may be Red's (batch E9b), not an unknown colour.
        let red = spec.replace("owner = \"tan\"", "owner = \"red\"");
        let (map, _) = build(&parse(&red).expect("spec"), &tables(), "t.h3m").expect("build");
        let MapObject::Town(town) = map.objects.last().expect("objects") else {
            panic!("not a town");
        };
        assert_eq!(town.owner, Some(0));
        let pink = spec.replace("owner = \"tan\"", "owner = \"pink\"");
        let error = build(&parse(&pink).expect("spec"), &tables(), "t.h3m").expect_err("pink");
        assert!(
            error.contains("red, blue, tan or neutral, not `pink`"),
            "{error}"
        );
        // E09 T75 (batch TWN-8's Town Portal): a map town on the underground, which the map has.
        let below = spec.replace(
            "faction = \"stronghold\"",
            "faction = \"stronghold\"\n        level = 1",
        );
        let error = build(&parse(&below).expect("spec"), &tables(), "t.h3m").expect_err("level");
        assert!(
            error.starts_with("the town at [24, 20] on level 1: no such level"),
            "{error}"
        );
        let below = below.replace(
            "[[map.town]]",
            "[map.underground]\n        terrain = \"subterranean\"\n\n        [[map.town]]",
        );
        let (map, _) = build(&parse(&below).expect("spec"), &tables(), "t.h3m").expect("build");
        let level = map.underground.expect("level 1");
        assert!(
            matches!(level.objects.last(), Some(MapObject::Town(t)) if t.tile == (26, 20)),
            "{:?}",
            level.objects.last()
        );
    }

    /// E09 T75 (batch TWN-8): the Grail and an Obelisk placed by their pictures (any case, with
    /// or without `.def`), the Obelisk on the underground; the writer gives the Grail its radius 0.
    #[test]
    fn the_grail_and_an_obelisk_are_placed_by_their_pictures() {
        let spec = SIEGE.replace(
            "[[encounter]]",
            "[map.underground]\n        terrain = \"subterranean\"\n\n        \
             [[map.object]]\n        picture = \"avzgrail\"\n        at = [20, 4]\n\n        \
             [[map.object]]\n        picture = \"AvXOblG.def\"\n        at = [24, 4]\n        \
             level = 1\n\n        [[encounter]]",
        );
        let (map, _) = build(&parse(&spec).expect("spec"), &tables(), "g.h3m").expect("build");
        let plain = |o: &MapObject| match o {
            MapObject::Plain(p) => Some((p.tile, p.template.class)),
            _ => None,
        };
        let grail: Vec<_> = map.objects.iter().filter_map(plain).collect();
        assert_eq!(grail, [((20, 4), 36)]);
        let below = map.underground.as_ref().expect("level 1");
        let obelisk: Vec<_> = below.objects.iter().filter_map(plain).collect();
        assert_eq!(obelisk, [((24, 4), 57)]);
        assert!(h3_map::writer::write(&map).is_ok());
    }

    /// E09 T44 (batch TWN-5): a map town's required and banned spells, a main town that
    /// generates its owner's hero (the owner's allowed towns its faction alone) and the map's
    /// banned spells, read back from the bytes; the refused ones.
    #[test]
    fn a_conflux_town_may_have_its_merchants_and_university() {
        // E09 T54 (batch TWN-6's TWN-6-7): the AB pack's slots, not in VCMI's table.
        assert_eq!(building_bit("conflux", "Magic University"), Ok(18));
        assert_eq!(building_bit("conflux", "artifact merchants"), Ok(10));
        assert_eq!(building_bit("tower", "artifact merchants"), Ok(10));
        let err = building_bit("castle", "magic university").expect_err("the Conflux's only");
        assert!(
            err.contains("unknown building `magic university` for a castle town"),
            "{err}"
        );
    }

    #[test]
    fn a_map_town_may_have_spells_and_be_its_owner_s_main_town() {
        let town = "[[map.town]]\n        entrance = [24, 20]\n        faction = \"stronghold\"\n        \
                    owner = \"red\"\n        main = true\n        generates_hero = true\n        \
                    required_spells = [\"Spell 3\"]\n        \
                    banned_spells = [\"Spell 3\", \"Spell 9\"]\n\n        [[encounter]]";
        let spec = SIEGE
            .replace(
                "terrain = \"rough\"\n",
                "terrain = \"rough\"\n        banned_spells = [\"Spell 69\"]\n",
            )
            .replace("[[encounter]]", town);
        let build_spec = |text: &str| build(&parse(text).expect("spec"), &tables(), "t.h3m");
        let (map, _) = build_spec(&spec).expect("build");
        let Some(MapObject::AnyTown(any)) = map.objects.last() else {
            panic!("not a town of any kind: {:?}", map.objects.last());
        };
        assert_eq!(
            (any.tile, any.owner, any.main),
            (
                (26, 20),
                Some(0),
                Some(MainTown {
                    generates_hero: true
                })
            )
        );
        assert_eq!(
            any.spells,
            TownSpells {
                required: vec![3],
                banned: vec![3, 9],
            }
        );
        assert_eq!(map.banned_spells, [69]);
        assert_eq!(map.players[0].as_ref().map(|p| p.towns), Some(1 << 6));
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        let main = raw.players[0].details.as_ref().and_then(|d| d.main_town);
        assert_eq!(
            main.map(|m| (m.generate_hero, m.town_type)),
            Some((true, 6))
        );
        assert!(raw.banned_spells.get(69) && !raw.banned_spells.get(68));
        let Some(h3_map::model::Body::Town(body)) = raw.objects.last().map(|o| &o.body) else {
            panic!("a town's body");
        };
        let required = body.required_spells.as_ref().expect("an SoD map's");
        assert!(required.get(3) && !required.get(9));
        assert!(body.banned_spells.get(3) && body.banned_spells.get(9));
        // Spells alone: a town of any kind that is no main town; the owner's towns as before.
        let plain = spec.replace("main = true\n        generates_hero = true\n        ", "");
        let (map, _) = build_spec(&plain).expect("build");
        let Some(MapObject::AnyTown(any)) = map.objects.last() else {
            panic!("not a town of any kind");
        };
        assert_eq!(any.main, None);
        assert_eq!(map.players[0].as_ref().map(|p| p.towns), Some(1));
        let refused = |from: &str, to: &str, error: &str| {
            let text = spec.replace(from, to);
            let got = build_spec(&text).expect_err(error);
            assert!(got.contains(error), "{error}: {got}");
        };
        refused(
            "main = true\n",
            "",
            "the town at [24, 20]: `generates_hero` is a main town's",
        );
        refused(
            "owner = \"red\"\n        main",
            "owner = \"neutral\"\n        main",
            "a neutral town is no player's main town",
        );
        refused(
            "[\"Spell 3\", \"Spell 9\"]",
            "[\"Spell 99\"]",
            "the town at [24, 20]: unknown spell `Spell 99`",
        );
        refused(
            "required_spells = [\"Spell 3\"]",
            "required_spells = [\"Spell 70\"]",
            "Spell 70 is not a hero spell",
        );
        refused(
            "[\"Spell 69\"]",
            "[\"Spell 70\"]",
            "Spell 70 is not a hero spell",
        );
        let second = town
            .replace("[24, 20]", "[24, 28]")
            .replace("banned_spells", "x");
        refused(
            "[[encounter]]",
            &second.replace("x = [\"Spell 3\", \"Spell 9\"]\n\n        ", ""),
            "the town at [24, 28]: a second main town of red",
        );
    }

    /// E09 T3a (batch TWN-1's rows 1 and 2): the standard set with a Fort and an explicitly
    /// empty custom garrison, for a map town and an encounter's town, read back from the bytes.
    #[test]
    fn a_town_may_have_the_standard_set_with_a_fort_and_an_empty_custom_garrison() {
        let spec = SIEGE
            .replace(
                "[[encounter]]",
                "[[map.town]]\n        entrance = [24, 20]\n        faction = \"stronghold\"\n        \
                 owner = \"neutral\"\n        fort = true\n        garrison = []\n\n        \
                 [[map.town]]\n        entrance = [24, 28]\n        faction = \"stronghold\"\n        \
                 owner = \"red\"\n\n        [[encounter]]",
            )
            .replace(
                "buildings = [\"fort\", \"citadel\", \"tavern\", \"Escape Tunnel\"]\n",
                "fort = true\n",
            )
            .replace(
                "garrison = [[\"Pikeman\", 10], [\"Archangel\", 1]]",
                "garrison = []",
            );
        let (map, text) = build(&parse(&spec).expect("spec"), &tables(), "t.h3m").expect("build");
        let towns: Vec<&Town> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Town(t) => Some(t),
                _ => None,
            })
            .collect();
        let empty = Some([None; ARMY_SLOTS]);
        let fort = TownBuildings::Standard { fort: true };
        let standard = TownBuildings::Standard { fort: false };
        assert_eq!(
            towns
                .iter()
                .map(|t| (t.tile, t.owner, t.garrison, t.buildings))
                .collect::<Vec<_>>(),
            [
                ((12, 9), Some(1), empty, fort),
                ((26, 20), None, empty, fort),
                ((26, 28), Some(0), None, standard),
            ]
        );
        assert!(text.contains(
            "- Opponent: Blue Stronghold town (the standard buildings with a fort); an empty \
             custom garrison; visiting hero"
        ));
        // Through the map's bytes: a custom garrison of seven empty slots, the has-fort flag.
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        let read: Vec<(u8, Option<h3_map::model::Army>, h3_map::model::Buildings)> = raw
            .objects
            .iter()
            .filter_map(|o| match &o.body {
                h3_map::model::Body::Town(t) => {
                    Some((t.owner, t.garrison.clone(), t.buildings.clone()))
                }
                _ => None,
            })
            .collect();
        let none = Some(vec![None; ARMY_SLOTS]);
        let fort = h3_map::model::Buildings::Standard { fort: true };
        assert_eq!(
            read,
            [
                (1, none.clone(), fort.clone()),
                (0xFF, none, fort),
                (0, None, h3_map::model::Buildings::Standard { fort: false }),
            ]
        );
        // The Fort of a custom set is a building's name.
        let both = SIEGE.replace("tight = true", "tight = true\nfort = true");
        let err = build(&parse(&both).expect("spec"), &tables(), "t.h3m").unwrap_err();
        assert!(
            err.contains("name \"fort\" in `buildings` instead"),
            "{err}"
        );
    }

    #[test]
    fn rejects_mistakes_in_a_town() {
        let hero_part = SIEGE.find("[encounter.opponent.hero]").expect("hero");
        for (from, to, error) in [
            (
                "faction = \"Stronghold\"",
                "faction = \"Castle\"",
                "no town template for Castle",
            ),
            (
                "faction = \"Stronghold\"",
                "faction = \"Elves\"",
                "unknown faction `Elves`",
            ),
            (
                "tight = true",
                "tight = true\nowner = \"red\"",
                "a town's owner is blue, tan or neutral, not `red`",
            ),
            (
                "\"Escape Tunnel\"",
                "\"Blood Obelisk\"",
                "unknown building `blood obelisk` for a stronghold town",
            ),
            (
                "[\"Pikeman\", 10]",
                "[\"Pikeman\", 0]",
                "an empty garrison stack of Pikeman",
            ),
            (
                "[\"Pikeman\", 10]",
                "[\"Imp\", 1]",
                "unknown creature `Imp`",
            ),
            ("at = [10, 10]", "at = [4, 10]", "does not fit the map"),
            ("at = [10, 10]", "at = [10, 5]", "does not fit the map"),
            ("at = [10, 10]", "at = [34, 10]", "does not fit the map"),
            (
                "tight = true",
                "tight = true\nowner = \"neutral\"",
                "a neutral town has no visiting hero",
            ),
            (
                "type = \"Orrin\"",
                "type = \"Orrin\"\nat = [1, 1]",
                "a town's hero stands on its entrance: no `at`",
            ),
            (
                "[encounter.opponent.town]",
                "[encounter.opponent]\nmonster = \"Pikeman\"\ncount = 1\n[encounter.opponent.town]",
                "an opponent is `monster` + `count`, `hero`, or `town`",
            ),
        ] {
            let text = SIEGE.replace(from, to);
            let err = build(&parse(&text).expect("spec"), &tables(), "t.h3m").unwrap_err();
            assert!(err.contains(error), "{from} -> {to}: {err}");
        }
        let eight = format!(
            "{}garrison = [{}]\n{}",
            &SIEGE[..SIEGE.find("garrison").expect("garrison")],
            ["[\"Pikeman\", 1]"; 8].join(", "),
            &SIEGE[SIEGE.find("tight").expect("tight")..hero_part],
        );
        let err = build(&parse(&eight).expect("spec"), &tables(), "t.h3m").unwrap_err();
        assert!(err.contains("a garrison of 8 stacks"), "{err}");
    }

    const SPEC: &str = r#"
        [map]
        name = "Test"
        description = "d"
        terrain = "dirt"
        instructions = ["Start it."]

        [[encounter]]
        id = "R1"
        title = "A test"
        questions = ["Q23"]
        procedure = ["Attack."]
        predictions = "secret"
        [encounter.hero]
        type = "Sylvia"
        specialty = "resource gold"
        primary = [4, 0, 1, 1]
        skills = [["Armorer", 1]]
        army = [["Archangel", 2]]
        artifacts = { "war machine 1" = "Ballista" }
        [encounter.opponent]
        monster = "Pikeman"
        count = 10
        [[encounter.record]]
        table = ["stack", "damage"]
        rows = 2
        [[encounter.record]]
        field = "anything odd"

        [[encounter]]
        id = "B1"
        title = "Second"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        primary = [0, 0, 0, 0]
        army = [["Pikeman", 1]]
        backpack = ["Spell Book"]
        [encounter.opponent.hero]
        type = 2
        specialty = "creature Archangel"
        primary = [1, 2, 3, 4]
        army = [["Pikeman", 5]]

        [[encounter]]
        id = "M1"
        title = "Magic"
        [encounter.hero]
        type = 3
        specialty = "spell Spell 9"
        primary = [0, 0, 1, 2]
        army = [["Pikeman", 1]]
        artifacts = { "spell book" = "Spell Book" }
        spells = ["Spell 0", "Spell 9", "Spell 69"]
    "#;

    #[test]
    fn grounds_come_first_and_only_keeps_one_encounter_in_its_place() {
        let text = SPEC.replace(
            "instructions = [\"Start it.\"]",
            "instructions = [\"Start it.\"]\n[[map.ground]]\npicture = \"avxCF0.def\"\nat = [6, 4]\n\
             [[map.ground]]\npicture = \"AVXcf0\"\nat = [12, 4]",
        );
        let spec = parse(&text).expect("spec");
        let (map, template) = build(&spec, &tables(), "t.h3m").expect("build");
        let tiles: Vec<_> = map.objects[..2]
            .iter()
            .map(|o| match o {
                MapObject::Ground(g) => (g.tile, g.template.class),
                other => panic!("not a ground: {other:?}"),
            })
            .collect();
        assert_eq!(tiles, [((6, 4), 222), ((12, 4), 222)]);
        assert_eq!(map.objects.len(), 7);
        // Only B1: the grounds, then its hero and its opponent where the whole map has them; the
        // template still lists every encounter.
        let (one, same) = build_only(&spec, &tables(), "t.h3m", Some("B1")).expect("only");
        assert_eq!(same, template);
        assert_eq!(one.objects[..2], map.objects[..2]);
        assert_eq!(one.objects[2..], map.objects[4..6]);
        assert!(one.players[1].is_some());
        let err = build_only(&spec, &tables(), "t.h3m", Some("X")).unwrap_err();
        assert_eq!(err, "no encounter `X`");
        for (picture, at, error) in [
            ("AVXzz0", "[1, 1]", "no special-ground picture `AVXzz0`"),
            (
                "AVXcf0",
                "[36, 1]",
                "ground `AVXcf0` at [36, 1]: off the map",
            ),
            (
                "AVXcf0",
                "[1, 36]",
                "ground `AVXcf0` at [1, 36]: off the map",
            ),
        ] {
            let bad = SPEC.replace(
                "instructions = [\"Start it.\"]",
                &format!("[[map.ground]]\npicture = \"{picture}\"\nat = {at}"),
            );
            let spec = parse(&bad).expect("spec");
            assert_eq!(build(&spec, &tables(), "t.h3m").unwrap_err(), error);
        }
    }

    #[test]
    fn the_level_limit_and_a_plain_object_are_written() {
        let with = |extra: &str| {
            let text = SPEC.replace(
                "instructions = [\"Start it.\"]",
                &format!("instructions = [\"Start it.\"]\n{extra}"),
            );
            build(&parse(&text).expect("spec"), &tables(), "t.h3m")
        };
        let (map, _) =
            with("level_limit = 5\n[[map.object]]\npicture = \"avxMAPS0.def\"\nat = [20, 20]")
                .expect("build");
        assert_eq!(map.level_limit, 5);
        let MapObject::Plain(plain) = &map.objects[0] else {
            panic!("not a plain object: {:?}", map.objects[0])
        };
        let template = &plain.template;
        assert_eq!(
            (plain.tile, template.class, template.subclass),
            ((20, 20), 13, 1)
        );
        // It covers its tile and its entrance west of it; the map's edge leaves tiles out.
        assert_eq!(covered(template, (20, 20)), [(19, 20), (20, 20)]);
        assert_eq!(covered(template, (0, 0)), [(0, 0)]);
        let (map, _) = build(&parse(SPEC).expect("spec"), &tables(), "t.h3m").expect("build");
        assert_eq!((map.level_limit, map.banned_skills.len()), (0, 0));
        // E08 T36b: banned skills by name, any case, as their codes.
        let (map, _) = with("banned_skills = [\"archery\", \"Armorer\"]").expect("build");
        assert_eq!(map.banned_skills, [0, 1]);
        assert_eq!(
            with("banned_skills = [\"Juggling\"]").unwrap_err(),
            "unknown skill `Juggling`"
        );
        for (picture, at, error) in [
            ("AVXzz0", "[1, 1]", "no plain-object picture `AVXzz0`"),
            (
                "AVXmaps0",
                "[36, 1]",
                "object `AVXmaps0` at [36, 1]: off the map",
            ),
            (
                "AVXmaps0",
                "[1, 36]",
                "object `AVXmaps0` at [1, 36]: off the map",
            ),
            // R1's hero stands on (3, 3), the Cartographer's entrance.
            ("AVXmaps0", "[4, 3]", "two objects on the tile (3, 3)"),
            // ... and on a tree, or on a Border Gate's blocked side.
            ("AVLtr3d0", "[3, 3]", "two objects on the tile (3, 3)"),
            ("AVXbgt00", "[5, 3]", "two objects on the tile (3, 3)"),
        ] {
            let object = format!("[[map.object]]\npicture = \"{picture}\"\nat = {at}");
            assert_eq!(with(&object).unwrap_err(), error);
        }
        // E08 T36a: a tree blocks its tile; a Border Gate its tile and the two west of it, the
        // middle one its entrance, the key's colour its subclass.
        let (map, _) = with(
            "[[map.object]]\npicture = \"AVLtr3d0\"\nat = [20, 20]\n\
             [[map.object]]\npicture = \"avxBGT00.def\"\nat = [24, 22]",
        )
        .expect("build");
        let [MapObject::Plain(tree), MapObject::Plain(gate), ..] = &map.objects[..] else {
            panic!("not two plain objects: {:?}", map.objects)
        };
        assert_eq!((tree.template.class, tree.tile), (155, (20, 20)));
        assert_eq!(covered(&tree.template, tree.tile), [(20, 20)]);
        assert_eq!(
            (gate.template.class, gate.template.subclass, gate.tile),
            (212, 0, (24, 22))
        );
        assert_eq!(
            covered(&gate.template, gate.tile),
            [(22, 22), (23, 22), (24, 22)]
        );
        assert_eq!(gate.template.visitable[5], 0x40);
    }

    #[test]
    fn builds_map_and_template() {
        let spec = parse(SPEC).expect("spec");
        let (map, text) = build(&spec, &tables(), "t.h3m").expect("build");
        assert_eq!(map.objects.len(), 5);
        let MapObject::Hero(h) = &map.objects[0] else {
            panic!("hero first")
        };
        assert_eq!((h.hero_type, h.owner, h.tile), (1, 0, (3, 3)));
        assert_eq!(h.skills, Some(vec![(1, 1)]));
        assert_eq!(h.army.expect("army")[0], Some((1, 2)));
        assert_eq!(h.artifacts.as_ref().expect("artifacts").worn[13], Some(0));
        assert_eq!(h.spells, Some([0; 9]));
        let MapObject::Monster(m) = &map.objects[1] else {
            panic!("monster second")
        };
        assert_eq!((m.tile, m.count), ((4, 3), 10));
        let MapObject::Hero(blue) = &map.objects[3] else {
            panic!("blue hero")
        };
        assert_eq!((blue.owner, blue.hero_type, blue.tile), (1, 2, (10, 3)));
        let MapObject::Hero(orrin) = &map.objects[2] else {
            panic!("B1's hero third")
        };
        let carried = orrin.artifacts.as_ref().expect("artifacts");
        let book = tables()
            .artifacts
            .iter()
            .position(|a| a.name == "Spell Book")
            .expect("book") as u16;
        assert_eq!(
            (carried.worn, carried.backpack.clone()),
            ([None; ARTIFACT_SLOTS], vec![book])
        );
        assert!(text.contains("; Spell Book (backpack); no spells;"));
        assert!(map.players[1].is_some());
        let MapObject::Hero(mage) = &map.objects[4] else {
            panic!("spell caster")
        };
        assert_eq!(mage.spells, Some([0b1, 0b10, 0, 0, 0, 0, 0, 0, 0b10_0000]));
        assert!(text.contains("Spell Book (spell book); spells Spell 0, Spell 9, Spell 69;"));
        assert!(text.contains("; no spells;"));
        assert!(text.contains("## R1 — A test (Q23)"));
        assert!(text.contains("| stack | damage |"));
        assert!(text.contains("- anything odd: "));
        assert!(text.contains("; Basic Armorer;"));
        assert!(!text.contains("secret"));
        h3_map::writer::write(&map).expect("writable");
    }

    /// The stamp (E08 T16b, decision 18): CRC-32 of the text with CRLF made LF, in the map's
    /// description and at the template's top.
    #[test]
    fn the_stamp_marks_the_map_and_the_template() {
        assert_eq!(stamp("123456789"), "cbf43926");
        assert_eq!(stamp("a\r\nb\r\n"), stamp("a\nb\n"));
        assert_ne!(stamp("a\nb\n"), stamp("a\nc\n"));
        let spec = parse(SPEC).expect("spec");
        assert_eq!(spec.stamp, stamp(SPEC));
        let (map, text) = build(&spec, &tables(), "t.h3m").expect("build");
        assert_eq!(map.description, format!("Stamp {}. d", spec.stamp));
        assert!(text.contains(&format!(
            "**Stamp `{0}`.** The map's description in the scenario list starts with \"Stamp {0}.\"",
            spec.stamp
        )));
        // A Windows checkout of the same spec: the same stamp, map and template.
        let windows = parse(&SPEC.replace('\n', "\r\n")).expect("spec");
        assert_eq!(windows.stamp, spec.stamp);
        let (map2, text2) = build(&windows, &tables(), "t.h3m").expect("build");
        assert_eq!((map2, text2), (map, text));
        // Any other change of the text changes it; the file cannot set it.
        assert_ne!(
            parse(&SPEC.replace("Attack.", "Attack!"))
                .expect("spec")
                .stamp,
            spec.stamp
        );
        let set = SPEC.replacen("[map]", "stamp = \"0\"\n[map]", 1);
        assert!(parse(&set).expect_err("stamp key").contains("stamp"));
    }

    #[test]
    fn rejects_mistakes() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            let spec = parse(&SPEC.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "t.h3m").expect_err(to)
        };
        assert!(fails("resource gold", "resource gems").contains("specialty"));
        assert!(fails("\"Archangel\", 2", "\"Angel\", 2").contains("unknown creature"));
        assert!(fails("[\"Armorer\", 1]", "[\"Armorer\", 4]").contains("skill level"));
        assert!(fails("\"war machine 1\"", "\"head\"").contains("cannot be worn"));
        assert!(fails("type = 2", "type = \"Twin\"").contains("ambiguous"));
        assert!(fails("type = 2", "type = \"Sylvia\"").contains("specialty"));
        assert!(fails("terrain = \"dirt\"", "terrain = \"water\"").contains("terrain"));
        assert!(fails("count = 10", "count = 0").contains("at least one"));
        assert!(fails("\"Spell 69\"", "\"Spell 70\"").contains("not a hero spell"));
        assert!(fails("\"Spell 69\"", "\"Spell 99\"").contains("unknown spell"));
        assert!(fails("backpack = [\"Spell Book\"]", "backpack = [\"Tome\"]").contains("unknown"));
        let no_book = fails("artifacts = { \"spell book\" = \"Spell Book\" }", "");
        assert!(no_book.contains("need a worn"));
    }

    /// The adventure map's shape (E08 T10a): patches, chosen tiles, more heroes, defaults.
    const WALKS: &str = r#"
        [map]
        name = "Walks"
        description = "d"
        size = 72
        terrain = "grass"
        [[map.patch]]
        terrain = "swamp"
        from = [20, 0]
        to = [32, 71]
        [[map.patch]]
        terrain = "sand"
        from = [20, 0]
        to = [20, 0]
        [[map.patch]]
        terrain = "water"
        from = [60, 60]
        to = [61, 60]
        [[map.road]]
        kind = "gravel"
        row = 30
        from = 17
        to = 19
        [[map.pile]]
        resource = "wood"
        row = 50
        from = 10
        to = 12
        [[map.pile]]
        resource = "gold"
        row = 52
        from = 20
        to = 20
        amount = 7

        [[encounter]]
        id = "W1"
        title = "Walk into the swamp"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [19, 30]
        primary = [0, 0, 1, 1]
        army = [["Pikeman", 1]]
        [encounter.opponent.hero]
        type = "Sylvia"
        specialty = "resource gold"
        primary = [0, 0, 1, 1]
        army = [["Pikeman", 1]]
        [[encounter.also]]
        type = 2
        specialty = "creature Archangel"
        owner = "blue"
        at = [40, 8]
        defaults = true
        [[encounter.also]]
        type = 3
        specialty = "spell Spell 9"
        at = [42, 8]
        name = "Named"
        defaults = true
        [[encounter.record]]
        table = ["hero", "load 1", "load 2"]
        labels = ["Twin", "Named"]
    "#;

    #[test]
    fn builds_patches_chosen_tiles_and_heroes_of_their_type() {
        let spec = parse(WALKS).expect("spec");
        let (map, text) = build(&spec, &tables(), "w.h3m").expect("build");
        assert_eq!(map.size, 72);
        assert_eq!(
            map.patches,
            [
                Patch {
                    terrain: Terrain::Swamp,
                    from: (20, 0),
                    to: (32, 71)
                },
                Patch {
                    terrain: Terrain::Sand,
                    from: (20, 0),
                    to: (20, 0)
                },
                Patch {
                    terrain: Terrain::Water,
                    from: (60, 60),
                    to: (61, 60)
                }
            ]
        );
        assert_eq!(
            map.roads,
            [Road {
                kind: RoadKind::Gravel,
                row: 30,
                from: 17,
                to: 19
            }]
        );
        // The piles come last, row by row from west to east.
        let piles: Vec<(u8, u8, u32, u32)> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Pile(p) => Some((p.tile.0, p.tile.1, p.template.subclass, p.amount)),
                _ => None,
            })
            .collect();
        assert_eq!(
            piles,
            [
                (10, 50, 0, 0),
                (11, 50, 0, 0),
                (12, 50, 0, 0),
                (20, 52, 6, 7)
            ]
        );
        assert!(matches!(map.objects[4], MapObject::Pile(_)));
        let heroes: Vec<&Hero> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Hero(h) => Some(h),
                MapObject::Monster(_) => panic!("no monsters"),
                MapObject::Pile(_)
                | MapObject::Ground(_)
                | MapObject::Plain(_)
                | MapObject::Town(_)
                | MapObject::AnyTown(_)
                | MapObject::RandomHero(_)
                | MapObject::Reward(_)
                | MapObject::Owned(_)
                | MapObject::Prison(_) => None,
            })
            .collect();
        // The encounter's hero, its `also` heroes, then the opponent beside the hero.
        let tiles: Vec<_> = heroes.iter().map(|h| (h.tile, h.owner)).collect();
        assert_eq!(
            tiles,
            [((19, 30), 0), ((40, 8), 1), ((42, 8), 0), ((20, 30), 1)]
        );
        let typed = heroes[1];
        assert_eq!(typed.name, None);
        assert_eq!((typed.experience, typed.skills.as_ref()), (None, None));
        assert_eq!((typed.army, typed.artifacts.as_ref()), (None, None));
        assert_eq!((typed.spells, typed.primary), (None, None));
        assert_eq!(heroes[2].name.as_deref(), Some("Named"));
        assert_eq!(heroes[3].name.as_deref(), Some("W1"));
        assert!(text.contains(
            "- Blue hero **Twin** (Twin, specialty creature Archangel): everything its hero \
             type's own (army, skills, artifacts, spells)"
        ));
        assert!(text.contains("- Red hero **Named** (Twin, specialty spell Spell 9): everything"));
        assert!(text.contains("- Opponent: Blue hero **W1** (Sylvia,"));
        assert!(text.contains(
            "| hero | load 1 | load 2 |\n|---|---|---|\n| Twin |   |   |\n| Named |   |   |\n"
        ));
        h3_map::writer::write(&map).expect("writable");
    }

    #[test]
    fn rejects_mistakes_in_the_adventure_shape() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            let spec = parse(&WALKS.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "w.h3m").expect_err(to)
        };
        assert!(fails("to = [32, 71]", "to = [32, 72]").contains("off the map"));
        assert!(fails("to = [32, 71]", "to = [72, 71]").contains("off the map"));
        assert!(fails("to = [32, 71]", "to = [19, 71]").contains("out of order"));
        assert!(fails("from = [20, 0]", "from = [20, 72]").contains("out of order"));
        // Water may be a patch (the coast), not the map's own terrain.
        assert!(fails("\"swamp\"", "\"ice\"").contains("unknown terrain"));
        assert!(fails("\"grass\"", "\"water\"").contains("unknown terrain"));
        assert!(fails("\"gravel\"", "\"paved\"").contains("unknown road"));
        for (from, to) in [
            ("from = 17", "from = 19"),
            ("to = 19", "to = 72"),
            ("row = 30", "row = 72"),
        ] {
            assert!(fails(from, to).contains("one tile or less, or off the map"));
        }
        assert!(fails("at = [40, 8]\n", "").contains("needs `at`"));
        assert!(fails("at = [40, 8]", "at = [19, 30]").contains("two objects"));
        assert!(fails("at = [40, 8]", "at = [20, 30]").contains("two objects"));
        for listed in [
            "primary = [1, 1, 1, 1]",
            "experience = 1",
            "skills = [[\"Archery\", 1]]",
            "army = [[\"Pikeman\", 1]]",
            "artifacts = { \"war machine 1\" = \"Ballista\" }",
            "backpack = [\"Ballista\"]",
            "spells = [\"Spell 1\"]",
        ] {
            let with = format!("defaults = true\n{listed}");
            assert!(fails("defaults = true", &with).contains("lists no army"));
        }
        let no_primary = fails("primary = [0, 0, 1, 1]\n", "");
        assert!(no_primary.contains("`primary` is required"));
        assert!(fails("army = [[\"Pikeman\", 1]]", "").contains("0 army stacks"));
        assert!(fails("\"wood\"", "\"timber\"").contains("unknown resource `timber`"));
        assert!(fails("\"gold\"", "\"gems\"").contains("no resource-pile template for gems"));
        for (from, to) in [
            ("from = 10\n        to = 12", "from = 13\n        to = 12"),
            ("to = 12", "to = 72"),
            ("row = 50", "row = 72"),
        ] {
            assert!(
                fails(from, to).contains("out of order or off the map"),
                "{to}"
            );
        }
        assert!(fails("row = 52", "row = 30").contains("two objects"));
    }

    /// E08 T22a1 (batch E3's shape): the difficulty, an underground level, monsters of any
    /// disposition that may flee, guarded piles.
    const BELOW: &str = r#"
        [map]
        name = "Below"
        description = "d"
        terrain = "grass"
        difficulty = "Easy"
        [map.underground]
        terrain = "subterranean"
        [[map.underground.patch]]
        terrain = "rock"
        from = [0, 0]
        to = [35, 1]

        [[map.pile]]
        resource = "wood"
        row = 20
        from = 10
        to = 11
        amount = 5
        guards = [["Pikeman", 12], ["Archangel", 1]]
        question = "Fight?"

        [[map.pile]]
        resource = "gold"
        row = 22
        from = 10
        to = 10
        level = 1
        guards = [["Pikeman", 3]]

        [[encounter]]
        id = "J"
        title = "Join or flee"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        primary = [0, 0, 0, 0]
        army = [["Pikeman", 56]]
        [encounter.opponent]
        monster = "Pikeman"
        count = 10
        disposition = "friendly"
        flees = true

        [[encounter]]
        id = "U"
        title = "Below"
        level = 1
        [encounter.hero]
        type = "Sylvia"
        specialty = "resource gold"
        at = [11, 27]
        primary = [0, 0, 0, 0]
        army = [["Pikeman", 1]]
        [encounter.opponent]
        monster = "Pikeman"
        count = 30
    "#;

    #[test]
    fn builds_the_underground_monsters_of_any_disposition_and_guarded_piles() {
        let spec = parse(BELOW).expect("spec");
        let (map, text) = build(&spec, &tables(), "b.h3m").expect("build");
        h3_map::writer::write(&map).expect("writes");
        let below = map.underground.as_ref().expect("underground");
        assert_eq!(below.terrain, Terrain::Subterranean);
        assert_eq!(
            below.patches,
            [Patch {
                terrain: Terrain::Rock,
                from: (0, 0),
                to: (35, 1),
            }]
        );
        let monsters = |objects: &[MapObject]| -> Vec<(u8, u8, u16, u8, bool)> {
            objects
                .iter()
                .filter_map(|o| match o {
                    MapObject::Monster(m) => {
                        Some((m.tile.0, m.tile.1, m.count, m.disposition, m.never_flees))
                    }
                    _ => None,
                })
                .collect()
        };
        let piles = |objects: &[MapObject]| -> Vec<((u8, u8), Option<Guards>)> {
            objects
                .iter()
                .filter_map(|o| match o {
                    MapObject::Pile(p) => Some((p.tile, p.guards.clone())),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(monsters(&map.objects), [(4, 3, 10, 1, false)]);
        assert_eq!(monsters(&below.objects), [(12, 27, 30, 4, true)]);
        let mut army = [None; ARMY_SLOTS];
        army[0] = Some((0, 12));
        army[1] = Some((1, 1));
        let asks = Guards {
            army,
            question: "Fight?".into(),
        };
        assert_eq!(
            piles(&map.objects),
            [((10, 20), Some(asks.clone())), ((11, 20), Some(asks))]
        );
        let mut army = [None; ARMY_SLOTS];
        army[0] = Some((0, 3));
        let at_once = Guards {
            army,
            question: String::new(),
        };
        assert_eq!(piles(&below.objects), [((10, 22), Some(at_once))]);
        let heroes: Vec<(u8, u8)> = below
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Hero(h) => Some(h.tile),
                _ => None,
            })
            .collect();
        assert_eq!(heroes, [(11, 27)]);
        assert!(text.contains("**Difficulty: Easy.** Choose it in the scenario list"));
        assert!(text.contains("Opponent: 10 Pikeman (wandering monster, friendly, may flee)"));
        assert!(text.contains("Opponent: 30 Pikeman (wandering monster, never flees)"));
        let underground = text.find("- On the underground level.").expect("the level");
        assert!(underground > text.find("## U").expect("U"));
        // `only` keeps the level of the one encounter.
        let (only, _) = build_only(&spec, &tables(), "b.h3m", Some("U")).expect("only");
        assert_eq!(monsters(&only.objects), []);
        let only_below = only.underground.expect("underground");
        assert_eq!(monsters(&only_below.objects), [(12, 27, 30, 4, true)]);
        // A one-level spec writes no underground.
        let (one, _) = build(&parse(WALKS).expect("spec"), &tables(), "w.h3m").expect("build");
        assert!(one.underground.is_none());
    }

    #[test]
    fn rejects_mistakes_in_the_underground_monsters_and_guards() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            let spec = parse(&BELOW.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "b.h3m").expect_err(to)
        };
        assert!(fails("\"Easy\"", "\"medium\"").contains("unknown difficulty `medium`"));
        let one_level = BELOW.replacen("[map.underground]", "[map.unused]", 1);
        assert!(parse(&one_level).is_err());
        let no_level = |text: &str| {
            let start = text.find("        [map.underground]").expect("level");
            let end = text.find("        [[map.pile]]").expect("piles");
            format!("{}{}", &text[..start], &text[end..])
        };
        let spec = parse(&no_level(BELOW)).expect("spec");
        let err = build(&spec, &t, "b.h3m").expect_err("no level");
        assert!(err.contains("encounter U: level 1: no such level"), "{err}");
        let surface_encounter =
            BELOW.replacen("level = 1\n        [encounter.hero]", "[encounter.hero]", 1);
        let spec = parse(&no_level(&surface_encounter)).expect("spec");
        let err = build(&spec, &t, "b.h3m").expect_err("no level");
        assert!(
            err.contains("piles on row 22 at level 1: no such level"),
            "{err}"
        );
        assert!(
            fails(
                "level = 1\n        [encounter.hero]",
                "level = 2\n        [encounter.hero]"
            )
            .contains("no such level")
        );
        assert!(
            fails("terrain = \"subterranean\"", "terrain = \"rock\"").contains("unknown terrain")
        );
        assert!(fails("to = [35, 1]", "to = [36, 1]").contains("off the map"));
        assert!(fails("\"friendly\"", "\"shy\"").contains("unknown disposition `shy`"));
        let guards = "guards = [[\"Pikeman\", 3]]";
        assert!(fails(guards, "question = \"?\"").contains("a question needs guards"));
        let eight = format!("guards = [{}]", ["[\"Pikeman\", 1]"; 8].join(", "));
        assert!(fails(guards, &eight).contains("8 guard stacks (1–7)"));
        assert!(fails(guards, "guards = [[\"Pikeman\", 0]]").contains("an empty guard stack"));
        assert!(fails(guards, "guards = [[\"Imp\", 1]]").contains("unknown creature `Imp`"));
        // Two objects on one tile of the underground; the same tile on the surface is free.
        assert!(
            fails(
                "row = 22\n        from = 10\n        to = 10",
                "row = 27\n        from = 11\n        to = 11",
            )
            .contains("on the tile (11, 27) underground")
        );
        let spec = parse(&BELOW.replacen("level = 1\n        guards", "guards", 1)).expect("spec");
        let (map, _) = build(&spec, &t, "b.h3m").expect("the surface's tile");
        assert_eq!(map.underground.expect("level").objects.len(), 2);
        // A disposition or flight is a monster's.
        let hero = "[encounter.opponent]\n        monster = \"Pikeman\"\n        count = 30";
        let blue = "[encounter.opponent]\n        flees = true\n        [encounter.opponent.hero]\n        \
                    type = \"Twin\"\n        specialty = \"x\"\n        primary = [0, 0, 0, 0]\n        \
                    army = [[\"Pikeman\", 1]]";
        assert!(fails(hero, blue).contains("with a monster only"));
    }

    const REWARDS: &str = r#"
        [map]
        name = "Rewards"
        description = "d"
        terrain = "grass"

        [[map.object]]
        picture = "AVTchst0"
        at = [20, 20]
        grid = { columns = 3, rows = 2, step = [2, 3] }

        [[map.artifact]]
        artifact = "Ballista"
        at = [10, 10]
        guards = [["Pikeman", 10]]

        [[map.artifact]]
        random = "Any"
        at = [12, 10]
        grid = { columns = 2 }
        text = "A gift"

        [[map.scroll]]
        spell = "Spell 15"
        at = [15, 10]

        [[map.shrine]]
        level = 1
        at = [17, 10]

        [[map.shrine]]
        level = 1
        spell = "Spell 3"
        at = [19, 10]

        [[map.hut]]
        at = [22, 10]

        [[map.hut]]
        skills = ["Archery"]
        at = [25, 10]

        [[map.pandora]]
        at = [10, 14]
        text = "Open?"
        [map.pandora.gives]
        experience = 1000
        mana = 500
        morale = 1
        luck = -1
        resources = { gold = 500, wood = 2 }
        primary = [1, 0, 0, 2]
        skills = [["Armorer", 2]]
        artifacts = ["Ballista"]
        spells = ["Spell 15"]
        creatures = [["Archangel", 2]]

        [[map.event]]
        at = [12, 14]
        players = ["red", "Blue"]
        removed = false
        guards = [["Pikeman", 3]]
        text = "Fight?"
        gives = { resources = { gold = 100 } }

        [[encounter]]
        id = "R"
        title = "A full backpack beats a monster with a treasure"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [3, 3]
        primary = [0, 0, 0, 0]
        army = [["Pikeman", 56]]
        backpack = ["Spell Book"]
        fill_backpack = "Ballista"
        [encounter.opponent]
        monster = "Pikeman"
        count = 10
        treasure = { text = "Loot", resources = { gold = 1000 }, artifact = "Ballista" }
    "#;

    /// E08 T56: batch E7's objects, a monster's treasure and a full backpack.
    #[test]
    fn builds_reward_objects_treasures_and_full_backpacks() {
        let spec = parse(REWARDS).expect("spec");
        assert_eq!(map_format(&spec), Ok(Format::Sod));
        let (map, text) = build(&spec, &tables(), "r.h3m").expect("build");
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(raw.objects.len(), map.objects.len());
        let chests: Vec<(u8, u8)> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Plain(p) if p.template.class == 101 => Some(p.tile),
                _ => None,
            })
            .collect();
        assert_eq!(
            chests,
            [(20, 20), (22, 20), (24, 20), (20, 23), (22, 23), (24, 23)]
        );
        let rewards: Vec<(u32, (u8, u8), &RewardBody)> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Reward(r) => Some((r.template.class, r.tile, &r.body)),
                _ => None,
            })
            .collect();
        let classes: Vec<_> = rewards.iter().map(|(c, tile, _)| (*c, *tile)).collect();
        assert_eq!(
            classes,
            [
                (5, (10, 10)),
                (65, (12, 10)),
                (65, (13, 10)),
                (93, (15, 10)),
                (88, (17, 10)),
                (88, (19, 10)),
                (113, (22, 10)),
                (113, (25, 10)),
                (6, (10, 14)),
                (26, (12, 14)),
            ]
        );
        let mut guards = [None; ARMY_SLOTS];
        guards[0] = Some((0, 10));
        assert_eq!(
            *rewards[0].2,
            RewardBody::Artifact(Some(Message {
                text: String::new(),
                guards: Some(guards),
            }))
        );
        assert_eq!(
            *rewards[1].2,
            RewardBody::Artifact(Some(Message {
                text: "A gift".into(),
                guards: None,
            }))
        );
        assert_eq!(
            *rewards[3].2,
            RewardBody::Scroll {
                message: None,
                spell: 15
            }
        );
        assert_eq!(*rewards[4].2, RewardBody::Shrine(None));
        assert_eq!(*rewards[5].2, RewardBody::Shrine(Some(3)));
        assert_eq!(*rewards[6].2, RewardBody::WitchHut(None));
        assert_eq!(*rewards[7].2, RewardBody::WitchHut(Some([1, 0, 0, 0])));
        let RewardBody::Pandora {
            message,
            rewards: given,
        } = rewards[8].2
        else {
            panic!("not a box: {:?}", rewards[8].2)
        };
        assert_eq!(message.as_ref().map(|m| m.text.as_str()), Some("Open?"));
        assert_eq!(
            *given,
            Rewards {
                experience: 1000,
                mana: 500,
                morale: 1,
                luck: -1,
                resources: [2, 0, 0, 0, 0, 0, 500],
                primary: [1, 0, 0, 2],
                skills: vec![(1, 2)],
                artifacts: vec![0],
                spells: vec![15],
                creatures: vec![Stack {
                    creature: 1,
                    count: 2
                }],
            }
        );
        let RewardBody::Event(event) = rewards[9].2 else {
            panic!("not an event: {:?}", rewards[9].2)
        };
        assert_eq!(
            (event.players, event.computer, event.removed_after_visit),
            (0b11, false, false)
        );
        assert_eq!(event.rewards.resources[6], 100);
        let mut guards = [None; ARMY_SLOTS];
        guards[0] = Some((0, 3));
        assert_eq!(event.message.as_ref().and_then(|m| m.guards), Some(guards));
        let hero = map.objects.iter().find_map(|o| match o {
            MapObject::Hero(h) => Some(h),
            _ => None,
        });
        let backpack = &hero
            .and_then(|h| h.artifacts.as_ref())
            .expect("artifacts")
            .backpack;
        assert_eq!(backpack.len(), BACKPACK);
        assert_eq!((backpack[0], backpack[1], backpack[63]), (1, 0, 0));
        let treasure = map.objects.iter().find_map(|o| match o {
            MapObject::Monster(m) => m.treasure.clone(),
            _ => None,
        });
        assert_eq!(
            treasure,
            Some(Treasure {
                text: "Loot".into(),
                resources: [0, 0, 0, 0, 0, 0, 1000],
                artifact: Some(0),
            })
        );
        assert!(text.contains("Spell Book (backpack), the backpack filled to 64 with Ballista"));
        assert!(text.contains("never flees, its treasure Ballista)"));
    }

    #[test]
    fn rejects_mistakes_in_reward_objects() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            assert!(REWARDS.contains(from), "{from}");
            let spec = parse(&REWARDS.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "r.h3m").expect_err(to)
        };
        let both = "artifact = \"Ballista\"\n        random = \"any\"";
        assert!(fails("artifact = \"Ballista\"", both).contains("either `artifact` or `random`"));
        assert!(fails("random = \"Any\"", "random = \"rare\"").contains("unknown random artifact"));
        assert!(
            fails("random = \"Any\"", "random = \"minor\"").contains("no template of class 67")
        );
        assert!(fails("spell = \"Spell 15\"", "spell = \"Spell 70\"").contains("not a hero spell"));
        let shrine = "level = 1\n        at = [17, 10]";
        assert!(fails(shrine, "level = 4\n        at = [17, 10]").contains("level 4 (1–3)"));
        assert!(
            fails(shrine, "level = 2\n        at = [17, 10]").contains("no template of class 89")
        );
        assert!(fails("skills = [\"Archery\"]", "skills = [\"Flying\"]").contains("unknown skill"));
        assert!(fails("[\"red\", \"Blue\"]", "[\"white\"]").contains("unknown colour `white`"));
        assert!(fails("{ columns = 2 }", "{ columns = 0 }").contains("of no copies"));
        assert!(fails("{ columns = 2 }", "{ columns = 30 }").contains("is off the map"));
        assert!(fails("step = [2, 3]", "step = [2, 16]").contains("is off the map"));
        assert!(fails("step = [2, 3]", "step = [0, 3]").contains("two objects on the tile"));
        assert!(fails("wood = 2", "mithril = 2").contains("unknown resource `mithril`"));
        assert!(fails("[\"Armorer\", 2]", "[\"Armorer\", 4]").contains("skill level 4"));
        assert!(fails("[\"Archangel\", 2]", "[\"Archangel\", 0]").contains("empty stack"));
        assert!(fails("[\"Archangel\", 2]", "[\"Seraph\", 1]").contains("unknown creature"));
        assert!(
            fails("artifacts = [\"Ballista\"]", "artifacts = [\"Orb\"]")
                .contains("unknown artifact")
        );
        let eight = format!("guards = [{}]", ["[\"Pikeman\", 1]"; 8].join(", "));
        assert!(fails("guards = [[\"Pikeman\", 3]]", &eight).contains("guards: 8 stacks (1–7)"));
        assert!(
            fails("guards = [[\"Pikeman\", 3]]", "guards = [[\"Pikeman\", 0]]")
                .contains("guards: an empty stack of Pikeman")
        );
        assert!(
            fails("artifact = \"Ballista\" }", "artifact = \"Orb\" }")
                .contains("encounter R: unknown artifact")
        );
        let full = format!("backpack = [{}]", ["\"Ballista\""; 65].join(", "));
        assert!(
            fails("backpack = [\"Spell Book\"]", &full).contains("65 artifacts in the backpack")
        );
        assert!(
            fails("fill_backpack = \"Ballista\"", "fill_backpack = \"Orb\"")
                .contains("unknown artifact")
        );
        assert!(
            fails(
                "terrain = \"grass\"",
                "terrain = \"grass\"\n        format = \"hota\""
            )
            .contains("unknown map format `hota`")
        );
        let defaults = REWARDS.replacen(
            "primary = [0, 0, 0, 0]\n        army = [[\"Pikeman\", 56]]\n        backpack = [\"Spell Book\"]\n",
            "defaults = true\n",
            1,
        );
        let spec = parse(&defaults).expect("spec");
        assert!(
            build(&spec, &t, "r.h3m")
                .expect_err("defaults")
                .contains("lists no army")
        );
        assert!(
            fails("monster = \"Pikeman\"\n        count = 10\n", "")
                .contains("`treasure` and `at` with a monster only")
        );
    }

    /// E08 T56: an RoE map (batch E7's row E7-7): its Witch Huts without skills, a hero of its
    /// type's own; what RoE cannot hold fails when it is written.
    #[test]
    fn builds_an_roe_map() {
        let text = r#"
            [map]
            name = "RoE"
            description = "d"
            terrain = "grass"
            format = " RoE "
            [[map.hut]]
            at = [10, 10]
            grid = { columns = 4, rows = 2, step = [3, 2] }
            [[encounter]]
            id = "H"
            title = "Huts"
            [encounter.hero]
            type = "Orrin"
            specialty = "skill Archery"
            defaults = true
        "#;
        let spec = parse(text).expect("spec");
        assert_eq!(map_format(&spec), Ok(Format::RoE));
        let (map, _) = build(&spec, &tables(), "roe.h3m").expect("build");
        let bytes = h3_map::writer::write_in(&map, Format::RoE).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(raw.header.version, h3_map::model::Version::RoE);
        assert_eq!(raw.objects.len(), 9);
        let banned = text.replacen(
            "format",
            "banned_skills = [\"Archery\"]\n            format",
            1,
        );
        let spec = parse(&banned).expect("spec");
        let (map, _) = build(&spec, &tables(), "roe.h3m").expect("build");
        assert!(h3_map::writer::write_in(&map, Format::RoE).is_err());
        let sod = text.replacen(" RoE ", "sod", 1);
        assert_eq!(map_format(&parse(&sod).expect("spec")), Ok(Format::Sod));
        // E08 T128 (batch E14's E14-14): an RoE hero's own army, experience, skills and
        // artifacts, its type's primary skills and spells (none written); `primary` or `spells`
        // refused there.
        let own = text.replacen(
            "defaults = true",
            "experience = 1500\n            skills = [[\"Archery\", 2]]\n            \
             army = [[\"Archangel\", 2]]\n            artifacts = { \"war machine 1\" = \"Ballista\" }",
            1,
        );
        let (map, text_out) =
            build(&parse(&own).expect("spec"), &tables(), "roe.h3m").expect("build");
        let hero = map
            .objects
            .iter()
            .find_map(|o| match o {
                MapObject::Hero(h) => Some(h),
                _ => None,
            })
            .expect("the hero");
        assert_eq!(
            (hero.primary, hero.spells, hero.experience),
            (None, None, Some(1500))
        );
        assert_eq!(hero.army.expect("army")[0], Some((1, 2)));
        assert!(
            text_out.contains("its hero type's primary skills; Advanced Archery"),
            "{text_out}"
        );
        let raw = h3_map::parse(
            &h3_map::writer::write_in(&map, Format::RoE).expect("writes"),
            &h3_map::Limits::default(),
        )
        .expect("reads back");
        assert_eq!(raw.objects.len(), 9);
        for (extra, error) in [
            (
                "primary = [1, 1, 1, 1]",
                "an RoE map holds no primary skills",
            ),
            ("spells = [\"Spell 0\"]", "an RoE map holds no hero spells"),
        ] {
            let spec =
                parse(&own.replacen("experience", &format!("{extra}\n            experience"), 1))
                    .expect("spec");
            let err = build(&spec, &tables(), "roe.h3m").expect_err(extra);
            assert!(err.contains(error), "{extra}: {err}");
        }
    }

    /// Batch E11's objects (E08 T99a): two levels, water on both; a one-way entrance on the
    /// surface and its exit below; a two-way monolith of channel 7 on both; a gate G above at
    /// (10, 10), its entrance (9, 10), and two below, Uf at (14, 9) (its entrance (13, 9), 17
    /// squared, truncated 4) first in the walk and Un at (6, 10) (its entrance (5, 10), 16
    /// squared, truncated 4); a Whirlpool at (30, 20) (28 to 30 × 19 and 20) with a boat on its
    /// anchor, VCMI's tile, and one on (28, 19).
    const TELEPORTERS: &str = r#"
        [map]
        name = "Teleporters"
        description = "d"
        terrain = "grass"

        [[map.patch]]
        terrain = "water"
        from = [20, 0]
        to = [35, 35]

        [map.underground]
        terrain = "subterranean"

        [[map.underground.patch]]
        terrain = "water"
        from = [20, 0]
        to = [35, 35]

        [[map.object]]
        picture = "AVXmn1b0"
        at = [4, 4]

        [[map.object]]
        picture = "AVXmx1b0"
        at = [4, 4]
        level = 1

        [[map.object]]
        picture = "AVXmn8b0"
        at = [8, 4]
        grid = { columns = 1, rows = 2, step = [1, 4] }

        [[map.object]]
        picture = "AVXmn8b0"
        at = [8, 4]
        level = 1

        [[map.object]]
        picture = "AvTCave"
        at = [10, 10]
        pair = [14, 9]
        vcmi_pair = [6, 10]

        [[map.object]]
        picture = "AvTCave"
        at = [14, 9]
        level = 1
        pair = [10, 10]
        vcmi_pair = "none"

        [[map.object]]
        picture = "AvTCave"
        at = [6, 10]
        level = 1
        pair = "none"
        vcmi_pair = [10, 10]

        [[map.object]]
        picture = "AVXwhrl0"
        at = [30, 20]

        [[map.object]]
        picture = "AVXboat1"
        at = [31, 20]
        vcmi_tile = true

        [[map.object]]
        picture = "AVXboat1"
        at = [29, 19]
        vcmi_tile = false

        [[encounter]]
        id = "T1"
        title = "Teleporters"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [16, 20]
        primary = [1, 1, 1, 1]
        skills = [["Armorer", 2]]
        army = [["Pikeman", 10]]
    "#;

    #[test]
    fn builds_the_teleporters() {
        let spec = parse(TELEPORTERS).expect("spec");
        let (map, _) = build(&spec, &tables(), "t.h3m").expect("build");
        let plains = |objects: &[MapObject]| -> Vec<(u32, u32, (u8, u8))> {
            objects
                .iter()
                .filter_map(|o| match o {
                    MapObject::Plain(p) => Some((p.template.class, p.template.subclass, p.tile)),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(
            plains(&map.objects),
            [
                (43, 0, (4, 4)),
                (45, 7, (8, 4)),
                (45, 7, (8, 8)),
                (103, 0, (10, 10)),
                (111, 0, (30, 20)),
                (8, 1, (31, 20)),
                (8, 1, (29, 19)),
            ]
        );
        let below = map.underground.as_ref().expect("two levels");
        assert_eq!(
            plains(&below.objects),
            [
                (44, 0, (4, 4)),
                (45, 7, (8, 4)),
                (103, 0, (14, 9)),
                (103, 0, (6, 10)),
            ]
        );
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(raw.objects.len(), map.objects.len() + below.objects.len());
    }

    #[test]
    fn gate_pairs_and_whirlpool_tiles_follow_the_rules() {
        // The original's walk pairs G with Uf, the first at the truncated minimum; VCMI with Un,
        // the least squared distance.
        let gates = [(0, 10, 9), (1, 9, 13), (1, 10, 5)];
        assert_eq!(
            gate_pairs(&gates, |a, b| a != b, |d| d.isqrt()),
            [Some(1), Some(0), None]
        );
        assert_eq!(
            gate_pairs(&gates, |a, b| a < b, |d| d),
            [Some(2), None, Some(0)]
        );
        // Two gates on one level and none below: no pair.
        assert_eq!(
            gate_pairs(&[(0, 1, 1), (0, 1, 5)], |a, b| a != b, |d| d),
            [None, None]
        );
        // A Whirlpool's tiles nearest its anchor first: its row leftward, then the row above.
        let whirlpool = &tables().plains[12];
        assert_eq!(whirlpool.class, WHIRLPOOL_OBJECT);
        assert_eq!(
            visitable(whirlpool, (30, 20)),
            [(30, 20), (29, 20), (28, 20), (30, 19), (29, 19), (28, 19)]
        );
        // Off the map's top and left edge, the tiles there left out.
        assert_eq!(visitable(whirlpool, (0, 0)), [(0, 0)]);
    }

    #[test]
    fn rejects_mistakes_in_the_teleporters() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            assert!(TELEPORTERS.contains(from), "{from}");
            let spec = parse(&TELEPORTERS.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "t.h3m").expect_err(to)
        };
        // The pairs as the rules give them.
        let g = "pair = [14, 9]\n        vcmi_pair = [6, 10]";
        assert_eq!(
            fails(g, "pair = [6, 10]"),
            "object `AvTCave` at [10, 10]: by the original's rule its pair is Some([14, 9]), not \
             Some([6, 10]) (the other level's gates, truncated and squared distances: [14, 9] 4 \
             (17), [6, 10] 4 (16))"
        );
        assert!(
            fails(g, "pair = [14, 9]\n        vcmi_pair = [14, 9]")
                .contains("by VCMI's rule its pair is Some([6, 10]), not Some([14, 9])")
        );
        assert!(
            fails("1\n        pair = \"none\"", "1\n        pair = [10, 10]").contains(
                "at [6, 10]: by the original's rule its pair is None, not Some([10, 10])"
            )
        );
        assert!(
            fails("1\n        pair = \"none\"", "1\n        pair = \"no\"")
                .contains("pair `no` (a gate's `at` or \"none\")")
        );
        // The fields on the objects they fit, one copy each.
        let entrance = "picture = \"AVXmn1b0\"\n        at = [4, 4]";
        assert_eq!(
            fails(entrance, &format!("{entrance}\n        pair = \"none\"")),
            "object `AVXmn1b0` at [4, 4]: `pair` is a Subterranean Gate's"
        );
        assert_eq!(
            fails(entrance, &format!("{entrance}\n        vcmi_tile = true")),
            "object `AVXmn1b0` at [4, 4]: `vcmi_tile` is a boat's"
        );
        assert_eq!(
            fails(
                g,
                &format!("{g}\n        grid = {{ columns = 2, step = [1, 1] }}")
            ),
            "object `AvTCave` at [10, 10]: `pair` and `vcmi_tile` take one copy"
        );
        // The boats: VCMI's tile or not, after their Whirlpool, one a tile, on a Whirlpool when
        // `vcmi_tile` says so.
        assert_eq!(
            fails("vcmi_tile = true", "vcmi_tile = false"),
            "object `AVXboat1` at [31, 20]: its tile (30, 20) is VCMI's tile of the Whirlpool \
             (Some((30, 20)))"
        );
        assert_eq!(
            fails("vcmi_tile = false", "vcmi_tile = true"),
            "object `AVXboat1` at [29, 19]: its tile (28, 19) is not VCMI's tile of the Whirlpool \
             (Some((30, 20)))"
        );
        assert_eq!(
            fails("at = [29, 19]", "at = [31, 20]"),
            "two boats on the Whirlpool's tile (30, 20)"
        );
        assert_eq!(
            fails("at = [29, 19]", "at = [33, 19]"),
            "object `AVXboat1` at [33, 19]: on no Whirlpool's tile"
        );
        let whirlpool = "[[map.object]]\n        picture = \"AVXwhrl0\"\n        at = [30, 20]\n";
        let late = TELEPORTERS.replacen(whirlpool, "", 1) + whirlpool;
        assert_eq!(
            build(&parse(&late).expect("spec"), &t, "t.h3m").unwrap_err(),
            "object `AVXboat1` at [31, 20]: the boat on a Whirlpool's tile comes after the \
             Whirlpool"
        );
        // A boat on a Whirlpool's tile without `vcmi_tile` is fine; a boat elsewhere on another
        // object's tile is not.
        let plain = TELEPORTERS.replacen("        vcmi_tile = true\n", "", 1);
        assert!(build(&parse(&plain).expect("spec"), &t, "t.h3m").is_ok());
        assert_eq!(
            fails("at = [29, 19]\n        vcmi_tile = false", "at = [5, 4]"),
            "two objects on the tile (4, 4)"
        );
        // The levels.
        assert_eq!(
            fails(
                "level = 1\n        pair = \"none\"",
                "level = 2\n        pair = \"none\""
            ),
            "object `AvTCave` at [6, 10] on level 2: no such level (`[map.underground]` adds level \
             1)"
        );
        // A gate whose template has no single entrance.
        let mut odd = tables();
        odd.plains[11].visitable = [0; 6];
        assert_eq!(
            build(&parse(TELEPORTERS).expect("spec"), &odd, "t.h3m").unwrap_err(),
            "object `AvTCave` at [10, 10]: a gate without one entrance"
        );
    }

    /// Batch E8's objects (E08 T67): water, a boat, Flotsam in a grid, Favorable Winds, two
    /// bottles and a monster on water, beside a hero on the shore.
    const SEA: &str = r#"
        [map]
        name = "Sea"
        description = "d"
        terrain = "grass"

        [[map.patch]]
        terrain = "water"
        from = [12, 0]
        to = [35, 35]

        [[map.ground]]
        picture = "AVXfw5"
        at = [26, 18]

        [[map.object]]
        picture = "avxboat1.def"
        at = [13, 3]

        [[map.object]]
        picture = "AVAflot0"
        at = [16, 8]
        grid = { columns = 3, step = [2, 1] }

        [[map.bottle]]
        at = [16, 12]
        text = "Ahoy"

        [[map.bottle]]
        at = [18, 12]
        grid = { columns = 2, step = [1, 1] }

        [[encounter]]
        id = "W1"
        title = "A boat and a monster on water"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [11, 3]
        primary = [1, 1, 1, 1]
        skills = [["Armorer", 2]]
        army = [["Pikeman", 10]]
        [encounter.opponent]
        monster = "Pikeman"
        count = 20
        at = [14, 5]
    "#;

    #[test]
    fn builds_the_sea_s_objects() {
        let spec = parse(SEA).expect("spec");
        let (map, _) = build(&spec, &tables(), "s.h3m").expect("build");
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(raw.objects.len(), map.objects.len());
        let placed: Vec<(u32, u32, (u8, u8))> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Ground(g) => Some((g.template.class, 0, g.tile)),
                MapObject::Plain(p) => Some((p.template.class, p.template.subclass, p.tile)),
                MapObject::Reward(r) => Some((r.template.class, 0, r.tile)),
                MapObject::Monster(m) => Some((m.template.class, 0, m.tile)),
                _ => None,
            })
            .collect();
        assert_eq!(
            placed,
            [
                (225, 0, (26, 18)),
                (8, 1, (13, 3)),
                (29, 0, (16, 8)),
                (29, 0, (18, 8)),
                (29, 0, (20, 8)),
                (59, 0, (16, 12)),
                (59, 0, (18, 12)),
                (59, 0, (19, 12)),
                (54, 0, (14, 5)),
            ]
        );
        let texts: Vec<&RewardBody> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Reward(r) => Some(&r.body),
                _ => None,
            })
            .collect();
        assert_eq!(
            texts,
            [
                &RewardBody::Sign("Ahoy".into()),
                &RewardBody::Sign(String::new()),
                &RewardBody::Sign(String::new()),
            ]
        );
    }

    #[test]
    fn rejects_mistakes_in_the_sea_s_objects() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            assert!(SEA.contains(from), "{from}");
            let spec = parse(&SEA.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "s.h3m").expect_err(to)
        };
        assert!(fails("at = [14, 5]", "at = [36, 5]").contains("the monster at (36, 5): off"));
        // A boat's blocked tile under the monster.
        assert!(fails("at = [14, 5]", "at = [12, 3]").contains("two objects on the tile (12, 3)"));
        assert!(fails("at = [18, 12]", "at = [35, 12]").contains("the bottle at [35, 12]"));
        assert!(fails("picture = \"avxboat1.def\"", "picture = \"avxboat2\"").contains("avxboat2"));
        // `at` belongs to a monster: a hero opponent takes its own.
        let hero = "monster = \"Pikeman\"\n        count = 20";
        let as_hero = "[encounter.opponent.hero]\n        type = \"Sylvia\"";
        assert!(SEA.contains(hero));
        let spec = SEA
            .replacen(hero, "", 1)
            .replacen("        at = [14, 5]\n", "", 1)
            + "        at = [14, 5]\n        "
            + as_hero
            + "\n        specialty = \"resource gold\"\n        defaults = true\n";
        let err = build(&parse(&spec).expect("spec"), &t, "s.h3m").expect_err("hero with at");
        assert!(err.contains("`at` with a monster only"), "{err}");
    }

    /// Increment 9's objects (E08 T78): a Red sawmill, a Blue crystal cavern (Blue has no hero),
    /// two abandoned mines, a Lighthouse and a Shipyard, a Windmill, two monsters (one growing)
    /// and three timed events.
    const ECONOMY: &str = r#"
        [map]
        name = "Economy"
        description = "d"
        terrain = "grass"

        [[map.ownable]]
        picture = "AVMsawg0"
        at = [8, 4]
        owner = "red"

        [[map.ownable]]
        picture = "avmcrys0.def"
        at = [14, 4]
        owner = "blue"

        [[map.ownable]]
        picture = "AVXabnd0"
        at = [8, 10]
        resources = ["wood", "gold"]

        [[map.ownable]]
        picture = "AVXamGr"
        at = [14, 10]
        resources = ["crystal"]

        [[map.ownable]]
        picture = "AVXlths0"
        at = [20, 10]
        owner = "red"

        [[map.ownable]]
        picture = "AVXshyd0"
        at = [26, 10]

        [[map.object]]
        picture = "AVMwndd0"
        at = [8, 16]

        [[map.monster]]
        creature = "Pikeman"
        count = 43
        at = [20, 20]
        grows = true

        [[map.monster]]
        creature = "Pikeman"
        count = 43
        at = [24, 20]

        [[map.timed_event]]
        name = "Take"
        day = 1
        players = ["red"]
        resources = { gold = -99999 }

        [[map.timed_event]]
        message = "Gift"
        day = 1
        players = ["red", "blue"]
        resources = { gold = 300, wood = 1 }

        [[map.timed_event]]
        day = 2
        interval = 2
        players = ["red"]
        human = false
        computer = true
        resources = { gold = -500 }

        [[encounter]]
        id = "E1"
        title = "The visits"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [4, 30]
        primary = [1, 1, 1, 1]
        skills = [["Armorer", 1]]
        army = [["Pikeman", 10]]
    "#;

    #[test]
    fn builds_increment_9_s_objects() {
        let spec = parse(ECONOMY).expect("spec");
        let (map, _) = build(&spec, &tables(), "e.h3m").expect("build");
        // Blue plays: it owns the crystal cavern.
        assert!(map.players[1].is_some() && map.players[2].is_none());
        let owned: Vec<(u32, u32, (u8, u8), OwnedBody)> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Owned(o) => {
                    Some((o.template.class, o.template.subclass, o.tile, o.body))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            owned,
            [
                (53, 0, (8, 4), OwnedBody::Owner(Some(0))),
                (53, 4, (14, 4), OwnedBody::Owner(Some(1))),
                (53, 7, (8, 10), OwnedBody::Resources(0b100_0001)),
                (220, 7, (14, 10), OwnedBody::Resources(0b1_0000)),
                (42, 0, (20, 10), OwnedBody::Owner(Some(0))),
                (87, 0, (26, 10), OwnedBody::Owner(None)),
            ]
        );
        let monsters: Vec<((u8, u8), u16, bool, u8)> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Monster(m) => Some((m.tile, m.count, m.fixed_count, m.disposition)),
                _ => None,
            })
            .collect();
        assert_eq!(
            monsters,
            [((20, 20), 43, false, 4), ((24, 20), 43, true, 4)]
        );
        assert!(
            map.objects
                .iter()
                .any(|o| matches!(o, MapObject::Plain(p) if p.template.class == 112))
        );
        let gold = |g| [0, 0, 0, 0, 0, 0, g];
        assert_eq!(
            map.events,
            [
                TimedEvent {
                    name: "Take".into(),
                    message: String::new(),
                    resources: gold(-99_999),
                    players: 1,
                    human: true,
                    computer: false,
                    first_day: 0,
                    interval: 0,
                },
                TimedEvent {
                    name: String::new(),
                    message: "Gift".into(),
                    resources: [1, 0, 0, 0, 0, 0, 300],
                    players: 0b11,
                    human: true,
                    computer: false,
                    first_day: 0,
                    interval: 0,
                },
                TimedEvent {
                    name: String::new(),
                    message: String::new(),
                    resources: gold(-500),
                    players: 1,
                    human: false,
                    computer: true,
                    first_day: 1,
                    interval: 2,
                },
            ]
        );
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(raw.objects.len(), map.objects.len());
        assert_eq!(raw.events.len(), 3);
    }

    #[test]
    fn rejects_mistakes_in_increment_9_s_objects() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            assert!(ECONOMY.contains(from), "{from}");
            let spec = parse(&ECONOMY.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "e.h3m").expect_err(to)
        };
        assert!(
            fails("picture = \"AVXshyd0\"", "picture = \"AVXshyd9\"")
                .contains("the ownable `AVXshyd9` at [26, 10]: no such picture")
        );
        assert!(fails("at = [26, 10]", "at = [36, 10]").contains("off the map"));
        assert!(fails("owner = \"red\"", "owner = \"pink\"").contains("owner `pink`"));
        assert!(
            fails("resources = [\"crystal\"]", "resources = []")
                .contains("an abandoned mine needs `resources`")
        );
        assert!(
            fails("resources = [\"crystal\"]", "resources = [\"mithril\"]")
                .contains("unknown resource `mithril`")
        );
        assert!(
            fails(
                "resources = [\"crystal\"]",
                "resources = [\"gold\"]\n        owner = \"red\""
            )
            .contains("an abandoned mine has no owner")
        );
        assert!(
            fails(
                "owner = \"blue\"",
                "owner = \"blue\"\n        resources = [\"gold\"]"
            )
            .contains("`resources` is an abandoned mine's")
        );
        // A hero on the sawmill's entrance (one column west of its position, the bottom row).
        assert!(fails("at = [4, 30]", "at = [7, 4]").contains("two objects on the tile (7, 4)"));
        assert!(
            fails(
                "count = 43\n        at = [20, 20]",
                "count = 0\n        at = [20, 20]"
            )
            .contains("the monster at [20, 20]: a monster needs at least one creature")
        );
        assert!(fails("creature = \"Pikeman\"", "creature = \"Imp\"").contains("Imp"));
        assert!(
            fails("creature = \"Pikeman\"", "creature = \"Archangel\"")
                .contains("no wandering-monster template for Archangel")
        );
        assert!(fails("at = [24, 20]", "at = [24, 36]").contains("the monster at [24, 36]: off"));
        assert!(
            fails("at = [24, 20]", "at = [24, 20]\n        level = 1").contains("no such level")
        );
        assert!(
            fails(
                "at = [24, 20]",
                "at = [24, 20]\n        disposition = \"shy\""
            )
            .contains("unknown disposition `shy`")
        );
        assert!(
            fails("day = 2", "day = 0").contains("timed event 3 (``): `day` is the game's day")
        );
        assert!(
            fails("players = [\"red\", \"blue\"]", "players = [\"mauve\"]")
                .contains("unknown colour `mauve`")
        );
        assert!(fails("players = [\"red\", \"blue\"]", "players = []").contains("no `players`"));
        assert!(
            fails("gold = -99999", "jewels = 1")
                .contains("timed event 1 (`Take`): unknown resource")
        );
    }

    /// Increment 10's objects (E08 T89a): a Red Guardhouse, a neutral Golem Factory, a random
    /// dwelling of Castle's and the Tower's level 7, a Tan one of level 3 of the Tower's, a Blue
    /// one of Inferno's levels 1 to 3 and a Refugee Camp; Red and Blue allied.
    const DWELLINGS: &str = r#"
        [map]
        name = "Dwellings"
        description = "d"
        terrain = "grass"
        teams = [["red", "blue"]]

        [[map.ownable]]
        picture = "AVGpike0"
        at = [8, 4]
        owner = "red"

        [[map.ownable]]
        picture = "avggolm0.def"
        at = [14, 4]

        [[map.ownable]]
        picture = "avrcgen0"
        at = [20, 4]
        factions = ["castle", "Tower"]
        levels = [7, 7]

        [[map.ownable]]
        picture = "avrcgen3"
        at = [8, 10]
        owner = "tan"
        factions = ["tower"]

        [[map.ownable]]
        picture = "avrcgn03"
        at = [14, 10]
        owner = "blue"
        levels = [1, 3]

        [[map.object]]
        picture = "AVGrefg0"
        at = [20, 10]

        [[encounter]]
        id = "E1"
        title = "The visits"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [4, 30]
        primary = [1, 1, 1, 1]
        skills = [["Armorer", 1]]
        army = [["Pikeman", 10], ["Archangel", 1], ["Pikeman", 2], ["Pikeman", 3], ["Pikeman", 4], ["Archangel", 2], ["Pikeman", 5]]
    "#;

    #[test]
    fn builds_increment_10_s_objects_and_the_teams() {
        let spec = parse(DWELLINGS).expect("spec");
        let (map, text) = build(&spec, &tables(), "d.h3m").expect("build");
        // Blue and Tan play: they own a random dwelling each.
        assert!(map.players[1].is_some() && map.players[2].is_some());
        let owned: Vec<(u32, u32, (u8, u8), OwnedBody)> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Owned(o) => {
                    Some((o.template.class, o.template.subclass, o.tile, o.body))
                }
                _ => None,
            })
            .collect();
        let random = |owner, factions, levels| OwnedBody::RandomDwelling {
            owner,
            factions,
            levels,
        };
        assert_eq!(
            owned,
            [
                (17, 56, (8, 4), OwnedBody::Owner(Some(0))),
                (20, 1, (14, 4), OwnedBody::Owner(None)),
                (216, 0, (20, 4), random(None, Some(0b101), Some((6, 6)))),
                (217, 2, (8, 10), random(Some(2), Some(0b100), None)),
                (218, 3, (14, 10), random(Some(1), None, Some((0, 2)))),
            ]
        );
        assert!(
            map.objects
                .iter()
                .any(|o| matches!(o, MapObject::Plain(p) if p.template.class == 78))
        );
        // Red and Blue on the first team, Tan on its own.
        assert_eq!(
            map.teams,
            Some(Teams {
                count: 2,
                of_player: [0, 0, 1, 0, 0, 0, 0, 0],
            })
        );
        assert!(text.contains("**Teams: red and blue.**"), "{text}");
        // A hero's full army: seven stacks, a creature in several.
        let army = map.objects.iter().find_map(|o| match o {
            MapObject::Hero(h) => h.army,
            _ => None,
        });
        assert_eq!(
            army.expect("army"),
            [
                Some((0, 10)),
                Some((1, 1)),
                Some((0, 2)),
                Some((0, 3)),
                Some((0, 4)),
                Some((1, 2)),
                Some((0, 5)),
            ]
        );
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(raw.objects.len(), map.objects.len());
        assert_eq!(raw.teams, map.teams);
        // No teams: none written.
        let spec =
            parse(&DWELLINGS.replacen("teams = [[\"red\", \"blue\"]]", "", 1)).expect("spec");
        let (map, text) = build(&spec, &tables(), "d.h3m").expect("build");
        assert_eq!(map.teams, None);
        assert!(!text.contains("Teams"));
        assert!(!text.contains("Starting options"));
    }

    /// The colours' starting options (E10 T15c: batch GAM-3): the template's line, the map
    /// unchanged, and the mistakes refused.
    #[test]
    fn the_colours_starting_options_reach_the_template_only() {
        let starts = "teams = [[\"red\", \"blue\"]]\n\n        [[map.start]]\n        \
                      colour = \"red\"\n        bonus = \"Gold\"\n        handicap = \"mild\"\n\n        \
                      [[map.start]]\n        colour = \"blue\"\n        handicap = \"severe\"\n\n        \
                      [[map.start]]\n        colour = \"tan\"\n        bonus = \"random\"";
        let spec =
            parse(&DWELLINGS.replacen("teams = [[\"red\", \"blue\"]]", starts, 1)).expect("spec");
        let (map, text) = build(&spec, &tables(), "d.h3m").expect("build");
        assert!(
            text.contains(
                "**Starting options: Red: bonus Gold, handicap Mild; Blue: handicap Severe; Tan: \
                 bonus Random.** Choose them in the scenario screen's advanced options before you \
                 start (a handicap only in a hot seat)."
            ),
            "{text}"
        );
        // The map as without them but for its stamp (the spec's text differs).
        let (mut plain, _) =
            build(&parse(DWELLINGS).expect("spec"), &tables(), "d.h3m").expect("build");
        plain.description.clone_from(&map.description);
        assert_eq!(
            h3_map::writer::write(&map).expect("writes"),
            h3_map::writer::write(&plain).expect("writes")
        );
        let t = tables();
        let fails = |entry: &str| {
            let with = format!("teams = [[\"red\", \"blue\"]]\n\n        [[map.start]]\n{entry}");
            let spec = parse(&DWELLINGS.replacen("teams = [[\"red\", \"blue\"]]", &with, 1))
                .expect("spec");
            build(&spec, &t, "d.h3m").expect_err(entry)
        };
        for (entry, err) in [
            (
                "colour = \"mauve\"\nbonus = \"gold\"",
                "start: unknown colour `mauve`",
            ),
            (
                "colour = \"green\"\nbonus = \"gold\"",
                "start: green does not play",
            ),
            (
                "colour = \"red\"\nbonus = \"crystal\"",
                "start: unknown bonus `crystal`",
            ),
            (
                "colour = \"red\"\nhandicap = \"hard\"",
                "start: unknown handicap `hard`",
            ),
            (
                "colour = \"red\"",
                "start: red chooses no bonus or handicap",
            ),
            (
                "colour = \"red\"\nbonus = \"gold\"\n[[map.start]]\ncolour = \"red\"\nhandicap = \"none\"",
                "start: red named twice",
            ),
        ] {
            let got = fails(entry);
            assert!(got.contains(err), "{entry}: {got}");
        }
    }

    #[test]
    fn rejects_mistakes_in_increment_10_s_objects() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            assert!(DWELLINGS.contains(from), "{from}");
            let spec = parse(&DWELLINGS.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "d.h3m").expect_err(to)
        };
        let err = fails("picture = \"avrcgen3\"", "picture = \"avrcgen9\"");
        assert!(
            err.contains("the ownable `avrcgen9` at [8, 10]: no such picture"),
            "{err}"
        );
        let err = fails("owner = \"tan\"", "owner = \"teal\"");
        assert!(err.contains("owner `teal`"), "{err}");
        // `factions` and `levels` are a random dwelling's, each where its class has them.
        let err = fails(
            "owner = \"red\"",
            "owner = \"red\"\n        levels = [1, 1]",
        );
        assert!(
            err.contains("`factions` and `levels` are a random dwelling's"),
            "{err}"
        );
        let err = fails("factions = [\"tower\"]", "factions = []");
        assert!(err.contains("a random dwelling needs `factions`"), "{err}");
        let err = fails("factions = [\"tower\"]", "factions = [\"forge\"]");
        assert!(err.contains("unknown faction `forge`"), "{err}");
        let err = fails(
            "levels = [1, 3]",
            "levels = [1, 3]\n        factions = [\"castle\"]",
        );
        assert!(
            err.contains("a dwelling of one faction takes no `factions`"),
            "{err}"
        );
        let err = fails(
            "factions = [\"tower\"]",
            "factions = [\"tower\"]\n        levels = [3, 3]",
        );
        assert!(
            err.contains("a dwelling of one level takes no `levels`"),
            "{err}"
        );
        let err = fails("levels = [7, 7]", "");
        assert!(err.contains("a random dwelling needs `levels`"), "{err}");
        for levels in ["[0, 3]", "[3, 1]", "[1, 8]"] {
            let err = fails("levels = [1, 3]", &format!("levels = {levels}"));
            assert!(err.contains("1 to 7, the lowest first"), "{err}");
        }
        let err = fails(
            "factions = [\"tower\"]",
            "factions = [\"tower\"]\n        resources = [\"gold\"]",
        );
        assert!(err.contains("`resources` is an abandoned mine's"), "{err}");
        // Teams: known colours that play, each on one team, no empty team.
        let teams = "teams = [[\"red\", \"blue\"]]";
        let err = fails(teams, "teams = [[\"red\", \"mauve\"]]");
        assert!(err.contains("teams: unknown colour `mauve`"), "{err}");
        let err = fails(teams, "teams = [[\"red\", \"green\"]]");
        assert!(err.contains("teams: green does not play"), "{err}");
        let err = fails(teams, "teams = [[\"red\", \"blue\"], [\"blue\"]]");
        assert!(err.contains("teams: blue is on two teams"), "{err}");
        let err = fails(teams, "teams = [[\"red\", \"blue\"], []]");
        assert!(err.contains("team 2 has no colour"), "{err}");
    }

    const GARRISONS: &str = r#"
        [map]
        name = "Garrisons"
        description = "d"
        terrain = "grass"

        [[map.patch]]
        terrain = "water"
        from = [30, 0]
        to = [35, 35]

        [[map.ownable]]
        picture = "AVCgar10"
        at = [8, 4]
        owner = "red"
        army = [["Pikeman", 10], ["Archangel", 1]]
        removable = false

        [[map.ownable]]
        picture = "avcvgarm.def"
        at = [14, 10]
        owner = "blue"

        [[map.object]]
        picture = "AVXmags0"
        at = [20, 4]

        [[map.object]]
        picture = "avxwtrh0.def"
        at = [24, 10]

        [[map.object]]
        picture = "AVXsirn0"
        at = [33, 10]

        [[encounter]]
        id = "E1"
        title = "The garrisons"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [4, 30]
        primary = [1, 1, 1, 1]
        army = [["Pikeman", 10]]
    "#;

    #[test]
    fn builds_increment_12_s_objects() {
        let spec = parse(GARRISONS).expect("spec");
        let (map, _) = build(&spec, &tables(), "g.h3m").expect("build");
        // Blue plays: it owns the vertical garrison.
        assert!(map.players[1].is_some() && map.players[2].is_none());
        let owned: Vec<(u32, u32, (u8, u8), OwnedBody)> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Owned(o) => {
                    Some((o.template.class, o.template.subclass, o.tile, o.body))
                }
                _ => None,
            })
            .collect();
        let mut army = [None; ARMY_SLOTS];
        army[..2].copy_from_slice(&[Some((0, 10)), Some((1, 1))]);
        assert_eq!(
            owned,
            [
                (
                    33,
                    0,
                    (8, 4),
                    OwnedBody::Garrison {
                        owner: Some(0),
                        army,
                        removable: false
                    }
                ),
                (
                    219,
                    1,
                    (14, 10),
                    OwnedBody::Garrison {
                        owner: Some(1),
                        army: [None; ARMY_SLOTS],
                        removable: true
                    }
                ),
            ]
        );
        let plains: Vec<(u32, (u8, u8))> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Plain(p) => Some((p.template.class, p.tile)),
                _ => None,
            })
            .collect();
        assert_eq!(plains, [(48, (20, 4)), (110, (24, 10)), (92, (33, 10))]);
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        let bodies: Vec<&h3_map::model::Body> = raw
            .objects
            .iter()
            .map(|o| &o.body)
            .filter(|b| matches!(b, h3_map::model::Body::Garrison { .. }))
            .collect();
        assert_eq!(bodies.len(), 2);
        // An RoE map holds neither garrison: the writer refuses one not removable (the first
        // here) and AB's vertical one.
        let roe = h3_map::writer::write_in(&map, Format::RoE).expect_err("RoE");
        assert!(
            roe.to_string()
                .starts_with("a garrison not removable in an RoE map"),
            "{roe}"
        );
    }

    #[test]
    fn rejects_mistakes_in_increment_12_s_objects() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            assert!(GARRISONS.contains(from), "{from}");
            let spec = parse(&GARRISONS.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "g.h3m").expect_err(to)
        };
        let err = fails("picture = \"AVCgar10\"", "picture = \"AVXlths0\"");
        assert!(
            err.contains(
                "the ownable `AVXlths0` at [8, 4]: `army` and `removable` are a garrison's"
            ),
            "{err}"
        );
        let err = fails("[\"Archangel\", 1]", "[\"Archdevil\", 1]");
        assert!(err.contains("army: unknown creature `Archdevil`"), "{err}");
        let err = fails("[\"Archangel\", 1]", "[\"Archangel\", 0]");
        assert!(err.contains("army: an empty stack of Archangel"), "{err}");
        let err = fails("[\"Archangel\", 1]", &["[\"Pikeman\", 1]"; 7].join(", "));
        assert!(err.contains("army: 8 stacks (1–7)"), "{err}");
        let err = fails("owner = \"red\"", "owner = \"teal\"");
        assert!(err.contains("owner `teal`"), "{err}");
        // A hero on a garrison's entrance (the tile west of its anchor), a bonus visitable on
        // another's tile.
        let err = fails("at = [4, 30]", "at = [7, 4]");
        assert!(err.contains("two objects on the tile (7, 4)"), "{err}");
        let err = fails("at = [24, 10]", "at = [21, 4]");
        assert!(err.contains("two objects on the tile"), "{err}");
    }
    const BANKS: &str = r#"
        [map]
        name = "Banks"
        description = "d"
        terrain = "grass"

        [[map.patch]]
        terrain = "water"
        from = [30, 0]
        to = [35, 35]

        [[map.object]]
        picture = "AVXbnk30"
        at = [8, 4]
        grid = { columns = 2, step = [4, 1] }

        [[map.object]]
        picture = "avxgyne0.def"
        at = [8, 10]

        [[map.object]]
        picture = "AVSutop0"
        at = [20, 10]

        [[map.object]]
        picture = "AVAwrek0"
        at = [33, 10]

        [[map.object]]
        picture = "AVXboat1"
        at = [33, 14]

        [[encounter]]
        id = "E1"
        title = "The banks"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [4, 30]
        primary = [1, 1, 1, 1]
        skills = [["Archery", 3]]
        army = [["Pikeman", 10], ["Archangel", 1]]
        slots = [2, 6]
        artifacts = { "war machine 1" = "Ballista" }
    "#;

    #[test]
    fn builds_increment_13_s_objects() {
        // E08 T119 (batch E13): the banks by picture, two Griffin Conservatories in a grid, a
        // boat near the Shipwreck; the hero with a skill, a war machine and its stacks in slots 2
        // and 6.
        let spec = parse(BANKS).expect("spec");
        let (map, text) = build(&spec, &tables(), "b.h3m").expect("build");
        let hero = map
            .objects
            .iter()
            .find_map(|o| match o {
                MapObject::Hero(h) => Some(h),
                _ => None,
            })
            .expect("the hero");
        let mut army = [None; ARMY_SLOTS];
        army[2] = Some((0, 10));
        army[6] = Some((1, 1));
        assert_eq!(hero.army, Some(army));
        assert!(
            text.contains("10 Pikeman, 1 Archangel (slots 2, 6)"),
            "{text}"
        );
        let plains: Vec<(u32, u32, (u8, u8))> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Plain(p) => Some((p.template.class, p.template.subclass, p.tile)),
                _ => None,
            })
            .collect();
        assert_eq!(
            plains,
            [
                (16, 2, (8, 4)),
                (16, 2, (12, 4)),
                (84, 0, (8, 10)),
                (25, 0, (20, 10)),
                (85, 0, (33, 10)),
                (8, 1, (33, 14)),
            ]
        );
        assert!(
            plains[..5]
                .iter()
                .all(|p| h3_map::writer::BANK_OBJECTS.contains(&p.0))
        );
        // Written and read back without a body (`h3-map`'s banks test writes RoE's too).
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        let banks: Vec<&h3_map::model::Object> = raw
            .objects
            .iter()
            .filter(|o| {
                let t = &raw.templates[usize::try_from(o.template).unwrap()];
                h3_map::writer::BANK_OBJECTS.contains(&t.class)
            })
            .collect();
        assert_eq!(banks.len(), 5);
        assert!(banks.iter().all(|o| o.body == h3_map::model::Body::None));
    }

    #[test]
    fn builds_the_tavern_and_the_den() {
        // E09 T34 (batch TWN-4): the map's Tavern and Den of Thieves by picture, a hero on each
        // entrance refused (the Tavern's west of `at`, the Den's at `at`), written without a body.
        let spec = BANKS.replacen(
            "[[map.object]]\n        picture = \"AVXboat1\"",
            "[[map.object]]\n        picture = \"AVXtvrn0\"\n        at = [26, 20]\n\n        \
             [[map.object]]\n        picture = \"avxdend0.def\"\n        at = [26, 24]\n\n        \
             [[map.object]]\n        picture = \"AVXboat1\"",
            1,
        );
        let (map, _) = build(&parse(&spec).expect("spec"), &tables(), "t.h3m").expect("build");
        let found: Vec<(u32, (u8, u8))> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Plain(p) => Some((p.template.class, p.tile)),
                _ => None,
            })
            .filter(|(class, _)| [95, 97].contains(class))
            .collect();
        assert_eq!(found, [(95, (26, 20)), (97, (26, 24))]);
        for at in ["at = [25, 20]", "at = [26, 24]", "at = [25, 24]"] {
            let err = build(
                &parse(&spec.replacen("at = [4, 30]", at, 1)).expect("spec"),
                &tables(),
                "t.h3m",
            )
            .expect_err(at);
            assert!(err.contains("two objects on the tile"), "{at}: {err}");
        }
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(
            raw.objects
                .iter()
                .filter(|o| {
                    let t = &raw.templates[usize::try_from(o.template).unwrap()];
                    [95, 97].contains(&t.class) && o.body == h3_map::model::Body::None
                })
                .count(),
            2
        );
    }

    /// The trades and services (E08 T128: batch E14), their nine pictures on rows 20 and 24 of
    /// [`BANKS`]'s map, and a ban.
    fn trades() -> String {
        let pictures = [
            ("AvXAltar", [8, 20]),
            ("avxmktb0.def", [12, 20]),
            ("AVXhild0", [16, 20]),
            ("AVXhilg0", [20, 20]),
            ("AVXpost0", [24, 20]),
            ("AVXpstr0", [8, 24]),
            ("AVXpsSn", [12, 24]),
            ("AVGsieg0", [16, 24]),
            ("avxfgld", [21, 24]),
        ];
        let objects: String = pictures
            .iter()
            .map(|(picture, at)| {
                format!("[[map.object]]\n        picture = \"{picture}\"\n        at = {at:?}\n\n        ")
            })
            .collect();
        BANKS
            .replacen(
                "terrain = \"grass\"\n",
                "terrain = \"grass\"\n        banned_artifacts = [\"ballista\"]\n",
                1,
            )
            .replacen(
                "[[map.object]]\n        picture = \"AVXboat1\"",
                &format!("{objects}[[map.object]]\n        picture = \"AVXboat1\""),
                1,
            )
    }

    #[test]
    fn builds_increment_14_s_objects() {
        // E08 T128 (batch E14): the seven classes' nine pictures by name, any case, each at its
        // tile without a body; a hero on an entrance or a blocked tile refused (the Altar's at
        // `at`, the factory's west of it, the guild's two west); the map's ban by name, written
        // beside the editor's default bans; refused in RoE, as an unknown artifact.
        let spec = trades();
        let (map, _) = build(&parse(&spec).expect("spec"), &tables(), "t.h3m").expect("build");
        let found: Vec<(u32, (u8, u8))> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Plain(p) => Some((p.template.class, p.tile)),
                _ => None,
            })
            .filter(|(class, _)| h3_map::writer::TRADE_OBJECTS.contains(class))
            .collect();
        assert_eq!(
            found,
            [
                (2, (8, 20)),
                (7, (12, 20)),
                (35, (16, 20)),
                (35, (20, 20)),
                (99, (24, 20)),
                (99, (8, 24)),
                (221, (12, 24)),
                (106, (16, 24)),
                (213, (21, 24)),
            ]
        );
        assert_eq!(map.banned_artifacts, [0]);
        for at in [
            "at = [8, 20]",
            "at = [7, 20]",
            "at = [15, 24]",
            "at = [19, 24]",
        ] {
            let err = build(
                &parse(&spec.replacen("at = [4, 30]", at, 1)).expect("spec"),
                &tables(),
                "t.h3m",
            )
            .expect_err(at);
            assert!(err.contains("two objects on the tile"), "{at}: {err}");
        }
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert_eq!(
            raw.objects
                .iter()
                .filter(|o| {
                    let t = &raw.templates[usize::try_from(o.template).unwrap()];
                    h3_map::writer::TRADE_OBJECTS.contains(&t.class)
                        && o.body == h3_map::model::Body::None
                })
                .count(),
            9
        );
        let banned: Vec<usize> = (0..144).filter(|&a| raw.banned_artifacts.get(a)).collect();
        assert_eq!(banned, [0].into_iter().chain(127..144).collect::<Vec<_>>());
        let roe = h3_map::writer::write_in(&map, Format::RoE).expect_err("RoE");
        assert!(
            roe.to_string().starts_with("banned artifact in an RoE map"),
            "{roe}"
        );
        let err = build(
            &parse(&spec.replacen("[\"ballista\"]", "[\"Tome\"]", 1)).expect("spec"),
            &tables(),
            "t.h3m",
        )
        .expect_err("unknown");
        assert_eq!(err, "unknown artifact `Tome`");
    }

    #[test]
    fn rejects_mistakes_in_increment_13_s_objects() {
        let t = tables();
        let fails = |from: &str, to: &str| {
            assert!(BANKS.contains(from), "{from}");
            let spec = parse(&BANKS.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "b.h3m").expect_err(to)
        };
        // A hero on a bank's entrance: the Griffin Conservatory's anchor, the Crypt's west
        // neighbour, Dragon Utopia's; a bank on another's blocked tile; a picture not in the
        // tables.
        for at in ["at = [8, 4]", "at = [7, 10]", "at = [19, 10]"] {
            let err = fails("at = [4, 30]", at);
            assert!(err.contains("two objects on the tile"), "{at}: {err}");
        }
        let err = fails("at = [20, 10]", "at = [9, 10]");
        assert!(err.contains("two objects on the tile"), "{err}");
        let err = fails("picture = \"AVSutop0\"", "picture = \"AVXbnk10\"");
        assert!(err.contains("AVXbnk10"), "{err}");
        // The army's slots: one each, below 7, distinct; none with `defaults`.
        let err = fails("slots = [2, 6]", "slots = [2]");
        assert!(err.contains("1 slots for 2 army stacks"), "{err}");
        let err = fails("slots = [2, 6]", "slots = [2, 7]");
        assert!(err.contains("army slot 7 (0–6)"), "{err}");
        let err = fails("slots = [2, 6]", "slots = [6, 6]");
        assert!(err.contains("two stacks in army slot 6"), "{err}");
        let defaults = BANKS.replace(
            "primary = [1, 1, 1, 1]\n        skills = [[\"Archery\", 3]]\n        army = [[\"Pikeman\", 10], [\"Archangel\", 1]]\n",
            "defaults = true\n",
        );
        let spec =
            parse(&defaults.replace("artifacts = { \"war machine 1\" = \"Ballista\" }\n", ""))
                .expect("spec");
        let err = build(&spec, &t, "b.h3m").expect_err("slots with defaults");
        assert!(err.contains("lists no army"), "{err}");
    }

    const PRISONS: &str = r#"
        [map]
        name = "Prisons"
        description = "d"
        terrain = "grass"

        [[map.ground]]
        picture = "AVXfw5"
        at = [6, 6]

        [[map.object]]
        picture = "avxmktt0"
        at = [20, 10]

        [[map.prison]]
        at = [10, 10]
        [map.prison.prisoner]
        type = "Sylvia"
        specialty = "resource gold"
        experience = 5000
        primary = [1, 2, 3, 4]
        army = [["Pikeman", 3]]

        [[map.hidden]]
        from = [10, 10]
        to = [25, 25]

        [[encounter]]
        id = "E1"
        title = "The prison"
        [encounter.hero]
        type = "Orrin"
        specialty = "skill Archery"
        at = [5, 5]
        primary = [1, 1, 1, 1]
        army = [["Pikeman", 10]]
        ground = "Favorable Winds"
    "#;

    #[test]
    fn builds_increment_15_s_objects() {
        // E08 T138 (batch E15): a prison with its prisoner's body, no owner, its type used; the
        // Market of Time by its picture; the hero's ground checked; the hidden tiles checked
        // against the start's reveals (the prisoner reveals nothing).
        let mut t = tables();
        t.plains.push(ObjectTemplate::market_of_time());
        let (map, text) = build(&parse(PRISONS).expect("spec"), &t, "p.h3m").expect("build");
        let prisons: Vec<&Prison> = map
            .objects
            .iter()
            .filter_map(|o| match o {
                MapObject::Prison(p) => Some(p),
                _ => None,
            })
            .collect();
        assert_eq!(prisons.len(), 1);
        let prisoner = &prisons[0].prisoner;
        assert_eq!(prisons[0].tile, (10, 10));
        assert_eq!((prisoner.hero_type, prisoner.experience), (1, Some(5000)));
        assert_eq!(prisoner.primary, Some([1, 2, 3, 4]));
        assert_eq!(prisoner.army.unwrap()[0], Some((0, 3)));
        assert!(
            text.contains("- A prison at [10, 10], its prisoner **Sylvia**"),
            "{text}"
        );
        let market = map.objects.iter().any(|o| {
            matches!(o, MapObject::Plain(p)
                if p.template.class == h3_map::writer::MARKET_OF_TIME_OBJECT && p.tile == (20, 10))
        });
        assert!(market);
        // Red's one hero: the prisoner is in no player's list.
        let bytes = h3_map::writer::write(&map).expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        assert!(!raw.allowed_heroes.get(1));
        let fails = |from: &str, to: &str| {
            let spec = parse(&PRISONS.replacen(from, to, 1)).expect("spec");
            build(&spec, &t, "p.h3m").expect_err(to)
        };
        let err = fails("ground = \"Favorable Winds\"", "ground = \"none\"");
        assert!(err.contains("stands on favorable winds"), "{err}");
        let err = fails("ground = \"Favorable Winds\"", "ground = \"x\"");
        assert!(err.contains("the spec expects `x`"), "{err}");
        let err = fails(
            "type = \"Sylvia\"\n        specialty = \"resource gold\"",
            "type = \"Orrin\"\n        specialty = \"skill Archery\"",
        );
        assert!(err.contains("hero type Orrin is used twice"), "{err}");
        let err = fails(
            "experience = 5000",
            "experience = 5000\n        at = [1, 1]",
        );
        assert!(err.contains("no `owner` and no `at`"), "{err}");
        let err = fails(
            "at = [5, 5]\n        primary = [1, 1, 1, 1]\n        army = [[\"Pikeman\", 10]]\n        \
             ground = \"Favorable Winds\"",
            "at = [9, 10]\n        primary = [1, 1, 1, 1]\n        army = [[\"Pikeman\", 10]]",
        );
        assert!(err.contains("two objects on the tile (9, 10)"), "{err}");
        let err = fails(
            "at = [10, 10]\n        [map.prison.prisoner]",
            "at = [0, 10]\n        [map.prison.prisoner]",
        );
        assert!(err.contains("off the map"), "{err}");
        // The reveal's disk, radius 5 around (5, 5): (10, 5) and (8, 9) are in it (25 ≤ 30), (11, 5)
        // and (9, 9) not (36, 32).
        for (tile, seen) in [
            ("[10, 5]", true),
            ("[11, 5]", false),
            ("[9, 9]", false),
            ("[8, 9]", true),
        ] {
            let spec = PRISONS.replacen("from = [10, 10]", &format!("from = {tile}"), 1);
            let built = build(&parse(&spec).expect("spec"), &t, "p.h3m");
            assert_eq!(built.is_err(), seen, "{tile}: {:?}", built.err());
        }
        let err = fails("to = [25, 25]", "to = [36, 25]");
        assert!(err.contains("off the map or the corners swapped"), "{err}");
        let err = fails("to = [25, 25]", "to = [25, 25]\n        player = \"pink\"");
        assert!(err.contains("(red, blue or tan)"), "{err}");
    }

    /// E10 T10c (batch GAM-2, E10 decision 42): `[map.victory]` and `[map.loss]` written into the
    /// header as the reader reads them, each goal with its fields, the Grail's without a tile for
    /// any town, the template's line; none: the standard ones and no line.
    #[test]
    fn writes_the_scenarios_conditions() {
        let t = tables();
        let with = |victory: &str, loss: &str| {
            let text = DWELLINGS.replacen(
                "teams = [[\"red\", \"blue\"]]",
                &format!("teams = [[\"red\", \"blue\"]]\n{victory}\n{loss}"),
                1,
            );
            parse(&text).expect("spec")
        };
        let read = |spec: &Spec| {
            let (map, text) = build(spec, &t, "d.h3m").expect("build");
            let conditions = conditions(spec, &t).expect("conditions");
            let bytes = h3_map::writer::write_with_conditions(
                &map,
                &Extras::default(),
                &h3_map::writer::Layout::default(),
                Format::Sod,
                conditions,
            )
            .expect("writes");
            let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
            ((raw.victory, raw.loss), text)
        };
        let special = |goal| Victory::Special {
            allow_standard: false,
            applies_to_ai: false,
            goal,
        };
        let pos = |x, y| Pos { x, y, z: 0 };
        let goals = [
            (
                "goal = \"artifact\"\nartifact = \"Spell Book\"",
                VictoryGoal::AcquireArtifact { artifact: 1 },
            ),
            (
                "goal = \"creatures\"\ncreature = \"Archangel\"\namount = 5",
                VictoryGoal::AccumulateCreatures {
                    creature: 1,
                    count: 5,
                },
            ),
            (
                "goal = \"Resources\"\nresource = \"gold\"\namount = 20000",
                VictoryGoal::AccumulateResources {
                    resource: 6,
                    amount: 20_000,
                },
            ),
            (
                "goal = \"upgrade\"\nat = [8, 4]\nhall = \"capitol\"\ncastle = \"citadel\"",
                VictoryGoal::UpgradeTown {
                    pos: pos(8, 4),
                    hall: 2,
                    castle: 1,
                },
            ),
            (
                "goal = \"upgrade\"\nat = [8, 4]",
                VictoryGoal::UpgradeTown {
                    pos: pos(8, 4),
                    hall: 0,
                    castle: 0,
                },
            ),
            (
                "goal = \"grail\"",
                VictoryGoal::BuildGrail {
                    pos: Pos {
                        x: 0xFF,
                        y: 0xFF,
                        z: 0xFF,
                    },
                },
            ),
            (
                "goal = \"grail\"\nat = [8, 4]",
                VictoryGoal::BuildGrail { pos: pos(8, 4) },
            ),
            (
                "goal = \"hero\"\nat = [4, 30]",
                VictoryGoal::DefeatHero { pos: pos(4, 30) },
            ),
            (
                "goal = \"town\"\nat = [8, 4]",
                VictoryGoal::CaptureTown { pos: pos(8, 4) },
            ),
            (
                "goal = \"monster\"\nat = [9, 9]",
                VictoryGoal::DefeatMonster { pos: pos(9, 9) },
            ),
            ("goal = \"dwellings\"", VictoryGoal::FlagDwellings),
            ("goal = \"mines\"", VictoryGoal::FlagMines),
            (
                "goal = \"transport\"\nartifact = \"Ballista\"\nat = [8, 4]",
                VictoryGoal::TransportArtifact {
                    artifact: 0,
                    pos: pos(8, 4),
                },
            ),
        ];
        for (goal, expected) in goals {
            let spec = with(&format!("[map.victory]\n{goal}"), "");
            assert_eq!(read(&spec).0, (special(expected), Loss::Standard), "{goal}");
        }
        let losses = [
            (
                "kind = \"town\"\nat = [8, 4]",
                Loss::LoseTown { pos: pos(8, 4) },
            ),
            (
                "kind = \"Hero\"\nat = [4, 30]",
                Loss::LoseHero { pos: pos(4, 30) },
            ),
            ("kind = \"time\"\ndays = 84", Loss::TimeExpires { days: 84 }),
        ];
        for (loss, expected) in losses {
            let spec = with("", &format!("[map.loss]\n{loss}"));
            assert_eq!(read(&spec).0, (Victory::Standard, expected), "{loss}");
        }
        // Both, the flags and the template's line.
        let spec = with(
            "[map.victory]\ngoal = \"mines\"\nstandard = true\ncomputers = true",
            "[map.loss]\nkind = \"time\"\ndays = 7",
        );
        let ((victory, loss), text) = read(&spec);
        assert_eq!(
            victory,
            Victory::Special {
                allow_standard: true,
                applies_to_ai: true,
                goal: VictoryGoal::FlagMines,
            }
        );
        assert_eq!(loss, Loss::TimeExpires { days: 7 });
        assert!(
            text.contains(
                "**Conditions: victory `mines` (the standard victory too; computers too); loss \
                 `time` after 7 days.**"
            ),
            "{text}"
        );
        let line = |victory: &str, loss: &str| {
            let spec = with(victory, loss);
            let text = read(&spec).1;
            text.lines()
                .find(|l| l.starts_with("**Conditions"))
                .map(String::from)
        };
        assert_eq!(
            line(
                "[map.victory]\ngoal = \"town\"\nat = [8, 4]\nstandard = true",
                ""
            )
            .as_deref(),
            Some(
                "**Conditions: victory `town` at [8, 4] (the standard victory too).** Check them \
                 in the scenario information before you start."
            )
        );
        assert_eq!(
            line(
                "[map.victory]\ngoal = \"mines\"\ncomputers = true",
                "[map.loss]\nkind = \"hero\"\nat = [4, 30]"
            )
            .as_deref(),
            Some(
                "**Conditions: victory `mines` (computers too); loss `hero` at [4, 30].** Check \
                 them in the scenario information before you start."
            )
        );
        // None: the standard ones, no line.
        assert_eq!(
            read(&with("", "")),
            ((Victory::Standard, Loss::Standard), read(&with("", "")).1)
        );
        assert_eq!(line("", ""), None);
    }

    #[test]
    fn rejects_mistakes_in_the_scenarios_conditions() {
        let t = tables();
        let fails = |victory: &str, loss: &str| {
            let text = DWELLINGS.replacen(
                "teams = [[\"red\", \"blue\"]]",
                &format!("{victory}\n{loss}"),
                1,
            );
            let spec = parse(&text).expect("spec");
            let err = conditions(&spec, &t).expect_err(victory);
            assert_eq!(build(&spec, &t, "d.h3m").expect_err(victory), err);
            err
        };
        let victory = |goal: &str| fails(&format!("[map.victory]\n{goal}"), "");
        let loss = |kind: &str| fails("", &format!("[map.loss]\n{kind}"));
        let cases = [
            (victory("goal = \"riches\""), "unknown victory `riches`"),
            (
                victory("goal = \"mines\"\nat = [1, 1]"),
                "victory `mines` takes no `at`",
            ),
            (
                victory("goal = \"artifact\"\nresource = \"gold\""),
                "victory `artifact` takes no `resource`",
            ),
            (
                victory("goal = \"artifact\""),
                "victory `artifact`: no `artifact`",
            ),
            (
                victory("goal = \"artifact\"\nartifact = \"Grail\""),
                "unknown artifact `Grail`",
            ),
            (
                victory("goal = \"creatures\"\ncreature = \"Pikeman\""),
                "victory `creatures`: an `amount` of at least 1",
            ),
            (
                victory("goal = \"resources\"\nresource = \"gold\"\namount = 0"),
                "victory `resources`: an `amount` of at least 1",
            ),
            (
                victory("goal = \"resources\"\nresource = \"gold\"\namount = 3000000000"),
                "victory `resources`: amount",
            ),
            (
                victory("goal = \"resources\"\nresource = \"jewels\"\namount = 1"),
                "unknown resource `jewels`",
            ),
            (
                victory("goal = \"creatures\"\namount = 1"),
                "victory `creatures`: no `creature`",
            ),
            (
                victory("goal = \"resources\"\namount = 1"),
                "victory `resources`: no `resource`",
            ),
            (victory("goal = \"hero\""), "victory `hero`: no `at`"),
            (
                victory("goal = \"town\"\nat = [36, 4]"),
                "victory `town` at [36, 4]: off the map",
            ),
            (
                victory("goal = \"town\"\nat = [4, 36]"),
                "victory `town` at [4, 36]: off the map",
            ),
            (
                victory("goal = \"monster\"\nat = [4, 4]\nlevel = 1"),
                "victory `monster` at [4, 4]: off the map",
            ),
            (
                victory("goal = \"upgrade\"\nat = [8, 4]\nhall = \"palace\""),
                "victory `upgrade`: unknown level `palace`",
            ),
            (
                victory("goal = \"transport\"\nartifact = \"Spell Book\""),
                "victory `transport`: no `at`",
            ),
            (
                loss("kind = \"town\""),
                "loss `town`: a town or a hero takes `at`",
            ),
            (
                loss("kind = \"time\"\nat = [1, 1]\ndays = 3"),
                "loss `time`: a town or a hero takes `at`",
            ),
            (
                loss("kind = \"hero\"\nat = [1, 1]\ndays = 3"),
                "the time `days`",
            ),
            (
                loss("kind = \"time\"\ndays = 0"),
                "loss `time`: `days` of at least 1",
            ),
            (
                loss("kind = \"river\"\nat = [1, 1]"),
                "unknown loss `river` (town, hero or time)",
            ),
            (
                loss("kind = \"hero\"\nat = [40, 1]"),
                "loss `hero` at [40, 1]: off the map",
            ),
        ];
        for (err, expected) in cases {
            assert!(err.contains(expected), "{err} / {expected}");
        }
    }

    /// E12 T10 (batch MOB-1): two Seer's Huts with their quests, the writer's extras (bring
    /// artifacts, bring creatures), an Eye of the Magi and a Hut of the Magi without a body, read
    /// back as written; the template's lines.
    #[test]
    fn writes_seers_huts_and_the_magi_s_objects() {
        let objects = r#"
            [[map.seer]]
            at = [20, 20]
            artifacts = ["Ballista", "spell book"]
            [[map.seer]]
            picture = "avxseeb0.def"
            at = [24, 20]
            creatures = [["Pikeman", 10], ["Archangel", 1]]
            [[map.object]]
            picture = "AVXeyem0"
            at = [20, 24]
            [[map.object]]
            picture = "AVXhutm0"
            at = [24, 24]
        "#;
        let text = SPEC.replacen(
            "instructions = [\"Start it.\"]",
            &format!("instructions = [\"Start it.\"]\n{objects}"),
            1,
        );
        let t = tables();
        let spec = parse(&text).expect("spec");
        let (map, template) = build(&spec, &t, "s.h3m").expect("build");
        assert!(
            template.contains(
                "- A Seer's Hut at [20, 20], its quest: bring Ballista, spell book.\n\
             - A Seer's Hut at [24, 20], its quest: bring 10 Pikeman, 1 Archangel.\n"
            ),
            "{template}"
        );
        let seers = extras(&spec, &t).expect("extras");
        let missions = [
            Mission::Artifacts(vec![0, 1]),
            Mission::Army(vec![
                Stack {
                    creature: 0,
                    count: 10,
                },
                Stack {
                    creature: 1,
                    count: 1,
                },
            ]),
        ];
        assert_eq!(
            seers.quests,
            BTreeMap::from([(0, missions[0].clone()), (1, missions[1].clone())])
        );
        // The hut is the tile west of its position.
        assert_eq!(covered(&seers.objects[0].template, (20, 20)), [(19, 20)]);
        let bytes = h3_map::writer::write_with_conditions(
            &map,
            &seers,
            &h3_map::writer::Layout::default(),
            Format::Sod,
            conditions(&spec, &t).expect("conditions"),
        )
        .expect("writes");
        let raw = h3_map::parse(&bytes, &h3_map::Limits::default()).expect("reads back");
        let read: Vec<_> = raw
            .objects
            .iter()
            .map(|o| {
                let template = &raw.templates[o.template as usize];
                (
                    (template.class, template.subclass),
                    (o.pos.x, o.pos.y),
                    &o.body,
                )
            })
            .filter(|((class, _), _, _)| [27, 37, 83].contains(class))
            .collect();
        let magi: Vec<_> = read
            .iter()
            .take(2)
            .map(|(c, at, b)| (*c, *at, *b))
            .collect();
        assert_eq!(
            magi,
            [
                ((27, 0), (20, 24), &h3_map::model::Body::None),
                ((37, 0), (24, 24), &h3_map::model::Body::None),
            ]
        );
        for ((class, at, body), (subclass, tile, mission)) in read[2..]
            .iter()
            .zip([(0, (20, 20), &missions[0]), (2, (24, 20), &missions[1])])
        {
            assert_eq!((*class, *at), ((83, subclass), tile));
            let h3_map::model::Body::SeerHut(Some(task)) = body else {
                panic!("a seer's hut with a quest: {body:?}")
            };
            assert_eq!(
                (&task.quest.mission, task.reward),
                (mission, h3_map::model::Reward::Nothing)
            );
        }
        // No seer: no extras, as before.
        assert_eq!(
            extras(&parse(SPEC).expect("spec"), &t),
            Ok(Extras::default())
        );
    }

    /// E12 T10: a seer's quest is one mission of one thing at least, of known names, on a level
    /// and on the map, in an SoD map; a seer's hut on another object is refused.
    #[test]
    fn refuses_bad_seers() {
        let t = tables();
        let fails = |seer: &str, more: &str| {
            let text = SPEC.replacen(
                "instructions = [\"Start it.\"]",
                &format!("instructions = [\"Start it.\"]\n{more}\n[[map.seer]]\n{seer}"),
                1,
            );
            let spec = parse(&text).expect("spec");
            extras(&spec, &t)
                .and_then(|_| build(&spec, &t, "s.h3m"))
                .unwrap_err()
        };
        let at = "at = [20, 20]\n";
        let cases = [
            (
                format!("{at}artifacts = [\"Ballista\"]"),
                "format = \"roe\"",
                "the Seer's Hut at [20, 20]: an RoE map stores one artifact as a seer's quest: SoD \
                 maps only",
            ),
            (
                format!("{at}artifacts = [\"Ballista\"]\ncreatures = [[\"Pikeman\", 1]]"),
                "",
                "the Seer's Hut at [20, 20]: a quest is `artifacts` or `creatures`, exactly one, \
                 not empty",
            ),
            (at.to_owned(), "", "a quest is `artifacts` or `creatures`"),
            (
                format!("{at}artifacts = []"),
                "",
                "a quest is `artifacts` or `creatures`",
            ),
            (
                format!("{at}creatures = []"),
                "",
                "a quest is `artifacts` or `creatures`",
            ),
            (
                format!("{at}artifacts = [\"Grail\"]"),
                "",
                "unknown artifact `Grail`",
            ),
            (
                format!("{at}creatures = [[\"Imp\", 1]]"),
                "",
                "unknown creature `Imp`",
            ),
            (
                format!("{at}creatures = [[\"Pikeman\", 0]]"),
                "",
                "an empty stack of Pikeman",
            ),
            (
                format!("{at}creatures = [{}]", ["[\"Pikeman\", 1]"; 8].join(", ")),
                "",
                "8 stacks (1–7)",
            ),
            (
                format!("{at}picture = \"AVXseey0\"\nartifacts = [\"Ballista\"]"),
                "",
                "no Seer's Hut picture `AVXseey0`",
            ),
            (
                format!("{at}level = 1\nartifacts = [\"Ballista\"]"),
                "",
                "level 1: no such level",
            ),
            (
                "at = [0, 20]\nartifacts = [\"Ballista\"]".to_owned(),
                "",
                "the Seer's Hut at [0, 20]: off the map (the hut is the tile west of `at`)",
            ),
            (
                "at = [36, 20]\nartifacts = [\"Ballista\"]".to_owned(),
                "",
                "off the map",
            ),
            (
                "at = [20, 36]\nartifacts = [\"Ballista\"]".to_owned(),
                "",
                "off the map",
            ),
            (
                format!("{at}artifacts = [\"Ballista\"]"),
                "[[map.object]]\npicture = \"AVXeyem0\"\nat = [19, 20]",
                "two objects on the tile (19, 20)",
            ),
        ];
        for (seer, more, expected) in cases {
            let err = fails(&seer, more);
            assert!(err.contains(expected), "{err} / {expected}");
        }
    }
}
