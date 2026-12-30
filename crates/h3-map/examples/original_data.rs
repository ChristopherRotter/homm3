//! `h3-map`'s check against the original data (`cargo xtask verify --with-original-data`): reads
//! every map in `<install>/Maps`, imports it with the original packs (RoE to SoD) and validates
//! the setup. Fails when the reader rejects a map, when a map's static layer does not import and
//! validate, or when a map that imports fails validation; a map the current increment cannot
//! represent is counted by its reason (`Unsupported`). Prints what the input bounds were set from
//! (`docs/formats/h3m.md`, "Input bounds"), the import's counts ("Import") and the maps with a
//! tile that is the visitable tile of two or more objects (E08 T14a: which object a step there
//! visits, ADV-OBJ-003) and the typed objects of one type on one anchor (E08 T15a: what a player
//! sees names a typed object by its type and anchor, ADR-0016 point 6); since E08 T20a2a the
//! monsters' and the special grounds' counts, since E08 T21a the guarded piles' and since E08 T29
//! the level limits, the banned skills and the levels at load of the maps that import whole
//! (`docs/formats/h3m.md`, "Import"), since E08 T42 the Tutorial's hero's day's points
//! (checked), since E08 T62b2 the events: their flags and the tiles they lie on, and since E08 T72
//! the sea: the boats by type, the sea's pickups by type, the holes and Favorable Winds (a hero on
//! water is counted by its reason, `Unsupported::HeroOnWater`; a boat the setup refuses fails the
//! static layer's validation), and since E08 T83a increment 9's objects (their owners at load, the
//! abandoned mines' sets) and the timed events; the static layer is validated in a game of the
//! map's players (an owner must be one); since E08 T93b the dwellings (17, 20), the Refugee
//! Camps, the random dwellings typed by class and those tied to a town (left blockers), and the
//! RoE maps' dwellings under the base pack alone (checked: every RoE map's static layer imports
//! with it, each of its dwellings typed), and since E08 T94a the dwellings the game's build gives
//! (the random ones resolved, checked) and the maps it refuses for a random dwelling's tiles, and
//! since E08 T94b the weeks it gives: the dwellings' counts and guards and the Refugee Camps'
//! creatures and counts (checked); since E08 T96b2 each resolved random dwelling's entrance on the
//! map (checked) and the most dwellings, random dwellings and Refugee Camps on one map; since E08
//! T97b1 the typed dwellings entered from water. Since E08 T123b the creature banks (16 by
//! subclass, 24, 25, 84, 85), each checked to import as its type, by version, level and entrance,
//! their maps and the most on one map (checked against survey `E08-banks.md` §1).
//! Since E24 M8 T2b1 each map's picture layer (`h3_map::pictures`; checked: its objects pair
//! with the static layer's in order, at the same anchors) and the most templates on one map.
//! Since E09 T7a1 the towns, the players' starts, the random heroes, the heroes moved onto a
//! town's entrance (TWN-SET-010) and the pool's inputs of the maps that import; since E09 T7b1 the
//! random heroes are drawn. Since E09 T8a1 the towns are typed (their owners at load and
//! formations counted), and the static layer's game gives one town record per town (a random
//! town of no alignment). Since E09 T7b2b the main towns' heroes are built (TWN-SET-009; until
//! then a setup with one was counted as refused, `TWN-STUB-3`): counted by pick and draw, with a
//! spell book in a town with a Mage Guild built (the guild's spells at the start, `TWN-STUB-6`),
//! and on the maps of 36 tiles a side. Since E09 T9c each built town's siege facts (its fort
//! level, a moat; TWN-SIE-003) and hall level, and the owned towns' day's income (TWN-INC-001,
//! -002); since E09 T18a their spots and Shipyards (TWN-SET-011: a town without a spot has its
//! Shipyard forbidden and unbuilt, checked). Since E08 T103b the teleporters (43 to 45, 103, 111) by class, subclass and level, and
//! the maps with each class; each checked to import as its class and subclass's type (a monolith
//! of its class's way with its subclass as the channel: the import's tables against the shipped
//! maps, increment 11's design note §3 and §4). Since E08 T104 the channels and the gates' pairs
//! the game's build gives (ADV-TEL-002, design note §5; no shipped map refused for a teleporter
//! off its surface, A-42): the one-way channels by entrances and exits, the two-way ones by size,
//! the Whirlpools' tiles, every visitable tile listed once, every gate paired, and the pairs and
//! the gates not paired with their nearest checked against the survey's census (§1: 301 pairs, 18
//! gates on 8 maps). Since E08 T106c the rest of that census checked too (§1): the teleporters by
//! class, subclass and level, the maps with each class, the one-way channels by entrances and
//! exits, the two-way ones by size, the Whirlpools' tiles and the maps by their Whirlpools; and
//! each class's most on one map and the most channels of each way on one map (the teleporters XL
//! map's numbers, `e08-teleporters-144.h3m`). Since E09 T19c2 every game that builds is played by
//! `EndTurn` alone (exit criterion 6 of the town epic's increment 2, design §32): a week, or on to
//! the last first day of its owned towns' events that fire for their owner (a repeating one to its
//! second firing); the town events fired, by day, town and place, and the buildings they built
//! checked against the census's own walk of TWN-EVT-001 and -003 from the towns' records before
//! their events, the events counted by why they fire or not and their buildings by what became of
//! each; and the fixed towns' events in the survey's order (`E09-construction.md` §10) checked
//! against its census (57 built, 30 skipped as standing, 27 without a requirement). Since E09
//! T29a (the town epic's increment 3, design §47) every such game is also played by `EndTurn`
//! alone to day 29, each town's fourteen counts checked after every `EndTurn` against the
//! census's own walk of growth (TWN-GRO-001 to -006, TWN-EVT-004; design §41 to §46: the setup's
//! first creatures, each week's growth and bonus, the neutral garrison weeks read from the
//! garrisons, month 2's kind, the town events' builds and creatures), the owners' standing
//! Portals after each week against their dwellings (TWN-GRO-007), and what of the growth's sum
//! the towns read counted. Since E09 T40a (the town epic's increment 4, design §78) the map's
//! Taverns (95) and Dens of Thieves (97) by class, each typed as its kind (checked against the
//! survey's census: 93 on 47 maps, 227 on 107), and every such game played by `EndTurn` alone to
//! day 29 for the taverns: the start's fill and every week's checked against the census's own
//! walk of the draw (TWN-TAV-001, -002: each slot a type drawable then, slot 0 of its player's
//! faction's classes while one weighs, slot 1 avoiding slot 0's class, no type twice; each
//! hero its type's record with full spell points and a starting army), the pool after every
//! `EndTurn` (TWN-SET-005: the statuses against the slots, the map and the garrisons) and the
//! customised types' records at the build (GAM-HER-001: `Marshland Menace`'s 2 000 experience).
//! Since E09 T50 (the town epic's increment 5, design §97) the mage guilds: the spell sets as the
//! raw model gives them (the scenario's bans, each town's required and banned spells, the
//! import's lists checked against them by the packs' original ids), every built game's guilds
//! checked against the census's own walk of the draw and what it shows (TWN-GLD-002, -003, TD-25:
//! no excluded spell in a slot, no spell twice, the required spells first, a slot empty only with
//! nothing to draw) and each town's Aurora set (TWN-GLD-004), and every hero's spells at the start
//! (TD-10, TWN-GLD-005: the main towns' heroes learn what their guild shows up to Wisdom + 2, a
//! placed hero on an entrance nothing); the counts checked against the survey's census
//! (`E09-guild.md` §1, §10: 249 guilds standing, 142 owned; 33 main towns' heroes learning, 8
//! placed ones with a book on 5 maps; the 14 short towns of `Heroes of Might not Magic`).
//! Since E08 T132b (increment 14's design note §7) the trades and services (2, 7, 35, 99, 106, 213,
//! 221) by class, each checked to import at subclass 0 without a body as its class's type and
//! kind (221 the Trading Post) with one entrance on land (221's on snow), nothing held and no
//! owner, against the survey's census (`E08-trades.md` §1: 1 058 on 148 maps): the objects, the
//! maps by version, underground, the most on one map, the pictures, the War Machine Factories by
//! entrance and the maps by their Black Markets.
//! Since E08 T144b (increment 15's design note §17, exit criterion 1) the Prisons (62) and the
//! Market of Time (50): each Prison's body a hero's of no owner on land, no two prisoners of one
//! type on a map nor of a placed hero's, its customisations counted; each imported as its map's
//! prisoner and built into the store with its type, experience, army, skills and artifacts, its
//! level its experience's and its spell points full, on no tile, in no player's list, its type
//! the pool's prisoner's (ADV-PRI-001); the Market of Time typed `empty` (ADV-OBJ-008); against
//! the survey's census (`E08-spells.md` §1.1, §1.2: 89 on 41 maps, one Market of Time). Since
//! E12 T7 the Signs (91), each typed `base:sign` (ADV-OBJ-009), by version, underground, without
//! a text and on water, against the survey's census (`E12-objects.md` §3.3: 328 on 66 maps).
//! Since E12 T8c the Sanctuaries (80), each typed `base:sanctuary` (ADV-OBJ-010) and entered at
//! its anchor alone, by version, the maps by how many they hold, underground, and no placed hero
//! on one, against the survey's census (§3.3: 127 on 71 maps, 18 underground).
//! Since E12 T9 every object by the class rule's outcome (ADV-OBJ-012; E12's increment 1 design
//! note §10): typed, scenery, the heroes, the boats, the Grail, and nothing else, each outcome's
//! classes and objects against the survey's census (§3.3, the classes E09 T77b and E12 T7, T8c,
//! T19 typed since moved to the typed; E12's listed classes, an outcome until E12 T27, gone). Since
//! E12 T27 (E12's increment 3 design note §36; ADV-INF-012) the Covers of Darkness (15), the Eyes
//! (27) and the Huts of the Magi (37), typed, and the maps holding each, against the survey's
//! census (`E12-objects.md` §2.3: 105 on 50 maps, 173 on 46, 106 on 44).
//! Since E09 T84 (the town epic's increment 8, design §143, §156) travel and the Grail at the
//! start, against the survey's census (`E09-travel-grail.md` §1: 1 051 Obelisks on 127 maps, 21
//! Grail objects, 7 Grail victories, 80 fixed Infernos, 732 Holes): the Obelisks by edition,
//! level and map, the new game's numbering checked against the census's own by entrance tile;
//! the Grail objects by radius, the import's Grail and the new game's place checked (radius 0
//! its object's tile, else one of the census's candidates by §6's box and its own diggable test,
//! which the static map must give on every tile, and drawn again from known streams the census's
//! own k-th candidate; none without an object or an Obelisk); the
//! Grail victories, their ban of the Grail's building in every other town and the heroes placed
//! with the Grail; each town's Grail's building and an Inferno's Castle Gate, built and forbidden
//! as its bits say; Town Portal's bans and sources; the Holes (no Grail on one).
//!
//! `cargo run -p h3-map --example original_data -- original-data/install`
//!
//! The installation copy is only read. Without a `Maps` folder the check is skipped with a note.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::ExitCode;

use std::sync::Arc;

use h3_adventure::{
    DWELLING_LEVELS, Holds, MapSetup, MonolithWay, ObjectKind, ObjectTypeId, Pos, SetupError,
    land_table_points,
};
use h3_content::{
    AURORA_IGNORES_MAP_BANS, CreatureTypeId, Formation, HeroTypeId, Spell, SpellCategory, SpellId,
};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::{
    Actor, BuildingsSetup, DEFAULT_DIFFICULTY, FactionChoice, GameCommand, GameEvent,
    GamePrisonerSetup, GameRuleset, GameSetup, GameSetupError, GameState, GarrisonCreature, Goal,
    GoalView, HeroDetailsSetup, HeroStatus, Loss, LossView, PlayerSetup, PlayerTavern,
    TimedEventSetup, TownFaction, TownSetup, Victory, VictoryView, Viewer,
};
use h3_map::model::{Artifacts, Bits, Body, Object, Player, RawMap, SeerTask, Text, Version};
use h3_map::{ImportError, Limits, gunzip, import, import_map};
use h3_pack_adventure::{ORIGINAL_PACKS, compile};

/// The largest value of each bounded quantity over all maps, with the map it came from; how many
/// objects of each body kind the maps hold; how many tiles objects are visited from; each map
/// with stacked visitable tiles, with the classes on each such tile in map order; each map with
/// typed objects that share their type and anchor with an earlier one, with how many; the
/// monsters' and grounds' counts (E08 T20a2a); the dwellings the game's build gives (E08 T94a);
/// the dwellings' and the Refugee Camps' weeks it gives (E08 T94b); the teleporters (E08 T103b);
/// the channels and the gates' pairs the game's build gives (E08 T104).
#[derive(Default)]
struct Peaks(
    BTreeMap<&'static str, (usize, String)>,
    BTreeMap<&'static str, usize>,
    usize,
    BTreeMap<String, Vec<Vec<u32>>>,
    BTreeMap<String, usize>,
    BTreeMap<&'static str, usize>,
    Built,
    Weeks,
    Teleporters,
    ChannelCensus,
    TownEvents,
    Increment12,
    Growth,
    Increment13,
    Taverns,
    Increment14,
    Guilds,
    Increment15,
    TownTrades,
    HeroBuildings,
    E12Signs,
    E12Sanctuaries,
    E12Classes,
    TravelGrail,
    E12Quests,
);

/// The census of the channels the game's build gives (E08 T104, [`built_channels`]; ADV-TEL-002,
/// increment 11's design note §5, survey `docs/rules/surveys/E08-teleporters.md` §1): its counts,
/// the one-way channels by their entrances and exits, the two-way channels by their size, and each
/// map with gates not paired with their nearest gate on the other level, with how many.
#[derive(Default)]
struct ChannelCensus(
    BTreeMap<&'static str, usize>,
    BTreeMap<(usize, usize), usize>,
    BTreeMap<usize, usize>,
    BTreeMap<String, usize>,
);

/// The survey's census of the shipped maps' gates (§1, by the original's rule, §3.2): the pairs,
/// the gates not paired with their nearest and the maps holding them. [`main`] checks the build's
/// against them.
const SURVEY_GATES: (usize, usize, usize) = (301, 18, 8);

/// The survey's census of the shipped maps' teleporters (§1; E08 T106c): the objects by class and
/// subclass, on the surface and underground. [`teleporter_differences`] checks the census against
/// it and the other `SURVEY_*` tables.
const SURVEY_TELEPORTERS: [((u32, u32), [usize; 2]); 26] = [
    ((43, 0), [39, 9]),
    ((43, 1), [25, 19]),
    ((43, 2), [20, 6]),
    ((43, 3), [5, 0]),
    ((43, 4), [34, 0]),
    ((43, 5), [19, 0]),
    ((43, 6), [4, 6]),
    ((43, 7), [7, 0]),
    ((44, 0), [30, 6]),
    ((44, 1), [30, 19]),
    ((44, 2), [17, 7]),
    ((44, 3), [3, 0]),
    ((44, 4), [18, 2]),
    ((44, 5), [13, 0]),
    ((44, 6), [4, 2]),
    ((44, 7), [5, 1]),
    ((45, 0), [128, 44]),
    ((45, 1), [71, 37]),
    ((45, 2), [69, 31]),
    ((45, 3), [18, 2]),
    ((45, 4), [31, 3]),
    ((45, 5), [17, 3]),
    ((45, 6), [20, 6]),
    ((45, 7), [10, 5]),
    ((103, 0), [301, 301]),
    ((111, 0), [215, 9]),
];
/// The survey's maps holding each class (§1).
const SURVEY_MAPS: [(u32, usize); 5] = [(43, 59), (44, 59), (45, 98), (103, 98), (111, 62)];
/// The survey's one-way channels (a map's entrances and exits of one channel) by their entrances
/// and exits (§1: 111 channels).
const SURVEY_ONE_WAY: [((usize, usize), usize); 14] = [
    ((1, 1), 71),
    ((1, 2), 1),
    ((1, 5), 1),
    ((1, 7), 1),
    ((2, 1), 8),
    ((2, 2), 4),
    ((3, 1), 7),
    ((3, 2), 2),
    ((3, 3), 8),
    ((4, 1), 1),
    ((4, 4), 3),
    ((5, 1), 1),
    ((7, 1), 1),
    ((8, 3), 2),
];
/// The survey's two-way channels by size (§1: 219 channels).
const SURVEY_TWO_WAY: [(usize, usize); 6] = [(2, 185), (3, 19), (4, 11), (5, 2), (6, 1), (8, 1)];
/// The survey's Whirlpools' tiles (§1: every Whirlpool's six on water).
const SURVEY_WHIRLPOOL_TILES: usize = 1_344;
/// The survey's maps by how many Whirlpools they hold (§1: 62 maps).
const SURVEY_WHIRLPOOLS_PER_MAP: [(usize, usize); 8] = [
    (2, 35),
    (3, 8),
    (4, 5),
    (5, 5),
    (6, 4),
    (7, 1),
    (8, 2),
    (19, 2),
];

/// The census of the teleporters (E08 T103b, [`teleporters`]; survey
/// `docs/rules/surveys/E08-teleporters.md` §1): the objects by class and subclass, on the surface
/// and underground, the maps holding each class, and (E08 T106c) the maps by how many Whirlpools
/// they hold.
#[derive(Default)]
struct Teleporters(
    BTreeMap<(u32, u32), [usize; 2]>,
    BTreeMap<u32, usize>,
    BTreeMap<usize, usize>,
);

/// The census of increment 12's objects (E08 T113b, [`increment_12`]; survey
/// `docs/rules/surveys/E08-garrisons-bonuses.md` §1): the objects by class and subclass, on the
/// surface and underground; the maps holding each class and subclass (the key `(class, u32::MAX)`
/// for a class of the fifteen, `(0, 0)` for any garrison, `(0, 1)` for any of the fifteen); the
/// garrisons' counts by owner, army and removable flag; each class's most on one map.
#[derive(Default)]
struct Increment12(
    BTreeMap<(u32, u32), [usize; 2]>,
    BTreeMap<(u32, u32), usize>,
    BTreeMap<&'static str, usize>,
    BTreeMap<u32, usize>,
);

/// The survey's garrisons by class and subclass, neutral and owned (§1.1: 238 on 61 maps), with
/// the maps holding each.
const SURVEY_GARRISONS: [((u32, u32), [usize; 2], usize); 4] = [
    ((33, 0), [109, 31], 42),
    ((33, 1), [23, 5], 21),
    ((219, 0), [50, 3], 23),
    ((219, 1), [17, 0], 4),
];
/// The survey's garrisons underground, by class (§1.1).
const SURVEY_GARRISONS_UNDERGROUND: [(u32, usize); 2] = [(33, 40), (219, 5)];
/// The survey's garrisons' armies and flags (§1.1): the census's keys ([`increment_12`]) with the
/// counts.
const SURVEY_GARRISON_COUNTS: [(&str, usize); 6] = [
    ("neutral garrisons empty", 82),
    ("neutral garrisons armed", 117),
    ("owned garrisons empty", 12),
    ("owned garrisons armed", 27),
    ("neutral garrisons not removable", 7),
    ("owned garrisons not removable", 4),
];
/// The survey's largest garrison stack (§1.1).
const SURVEY_LARGEST_GARRISON_STACK: usize = 200;
/// The survey's bonus visitables by class (§1.2: 4 085 on 159 maps), each its type's key: the
/// objects on the surface and underground, the maps holding them and the most on one map.
const SURVEY_BONUSES: [(u32, &str, [usize; 2], usize, usize); 15] = [
    (11, "base:buoy", [199, 10], 56, 17),
    (14, "base:swan_pond", [174, 9], 73, 8),
    (28, "base:faerie_ring", [237, 18], 102, 12),
    (30, "base:fountain_of_fortune", [354, 31], 115, 11),
    (31, "base:fountain_of_youth", [253, 19], 101, 13),
    (38, "base:idol_of_fortune", [446, 117], 133, 15),
    (48, "base:magic_spring", [66, 4], 39, 8),
    (49, "base:magic_well", [768, 147], 145, 32),
    (52, "base:mermaids", [129, 4], 59, 9),
    (56, "base:oasis", [51, 4], 37, 4),
    (64, "base:rally_flag", [271, 60], 91, 19),
    (92, "base:sirens", [103, 4], 57, 9),
    (94, "base:stables", [128, 15], 65, 10),
    (96, "base:temple", [354, 55], 117, 22),
    (110, "base:watering_hole", [48, 7], 43, 4),
];
/// The survey's most garrisons of each class on one map (§1.1).
const SURVEY_GARRISONS_MOST: [(u32, usize); 2] = [(33, 16), (219, 11)];
/// The survey's maps holding a garrison, and a bonus visitable (§1.1, §1.2).
const SURVEY_INCREMENT_12_MAPS: (usize, usize) = (61, 159);

/// The census of increment 13's creature banks (E08 T123b, [`increment_13`]; survey
/// `docs/rules/surveys/E08-banks.md` §1): by class and subclass the objects on maps of each
/// version (RoE, AB, SoD), those underground, those entered from water and those of them beside
/// land (a land tile among the entrance's eight neighbours), and the maps holding them; then the
/// maps holding a bank, the maps holding one of class 16 and the most banks on one map.
#[derive(Default)]
struct Increment13(BTreeMap<(u32, u32), [usize; BANK_COUNTS]>, [usize; 3]);

/// How many counts [`Increment13`] keeps by class and subclass: the three versions' objects,
/// underground, from water, beside land, the maps.
const BANK_COUNTS: usize = 7;

/// The survey's banks by class and subclass (§1: 2 137 on 148 maps), each its type's key in the
/// `base` pack: the objects on maps of RoE, AB and SoD, underground, entered from water, of those beside land, and
/// the maps holding them.
const SURVEY_BANKS: [((u32, u32), &str, [usize; BANK_COUNTS]); 11] = [
    ((16, 0), "cyclops_stockpile", [32, 64, 72, 28, 0, 0, 90]),
    ((16, 1), "dwarven_treasury", [47, 99, 105, 57, 0, 0, 106]),
    ((16, 2), "griffin_conservatory", [39, 56, 33, 7, 0, 0, 62]),
    ((16, 3), "imp_cache", [36, 77, 80, 55, 0, 0, 100]),
    ((16, 4), "medusa_stores", [36, 73, 71, 63, 0, 0, 93]),
    ((16, 5), "naga_bank", [30, 53, 67, 26, 0, 0, 87]),
    ((16, 6), "dragon_fly_hive", [46, 52, 47, 25, 0, 0, 83]),
    ((24, 0), "derelict_ship", [24, 91, 55, 9, 170, 11, 58]),
    ((25, 0), "dragon_utopia", [8, 43, 23, 16, 0, 0, 55]),
    ((84, 0), "crypt", [51, 124, 102, 20, 0, 0, 97]),
    ((85, 0), "shipwreck", [63, 246, 92, 14, 401, 183, 69]),
];
/// The survey's maps holding a bank, those holding one of class 16, and the most banks on one map
/// (§1: *Thousand Islands* and its allied twin).
const SURVEY_INCREMENT_13: [usize; 3] = [148, 143, 106];

/// The census of increment 15's Prisons and Market of Time (E08 T144b, [`increment_15`] and
/// [`built_prisoners`]; survey `docs/rules/surveys/E08-spells.md` §1.1, §1.2): the Prisons by the
/// map's version (RoE, AB, SoD) and underground, the maps holding one, the most on one map with its
/// map; what breaks the survey's facts (a Prison on water, a body not a hero's or with an owner, two
/// prisoners of one type on a map, a prisoner of a placed hero's type); the bodies' customisations
/// by [`PRISONER_CUSTOM`]; the prisoners imported and built as their bodies say, and those that are
/// not; the Markets of Time by map and anchor, and those not typed `empty`.
#[derive(Default)]
struct Increment15 {
    prisons: [usize; 3],
    underground: usize,
    maps: usize,
    most: (usize, String),
    broken: BTreeMap<&'static str, usize>,
    custom: BTreeMap<&'static str, usize>,
    built: usize,
    unlike: Vec<String>,
    markets: Vec<(String, Pos)>,
}

/// The census of E12's Signs (E12 T7, [`signs`]; survey `docs/rules/surveys/E12-objects.md`
/// §3.3; ADV-OBJ-009): by the map's version, the maps holding one by version, those underground,
/// those without a text, and those whose entrance lies on water, by map and anchor.
#[derive(Default)]
struct E12Signs {
    signs: [usize; 3],
    maps: [usize; 3],
    underground: usize,
    untitled: usize,
    water: Vec<(String, Pos)>,
}

/// The census of E12's Sanctuaries (E12 T8c, [`sanctuaries`]; survey
/// `docs/rules/surveys/E12-objects.md` §3.3; ADV-OBJ-010): by the map's version, the maps holding
/// one by version, the maps by how many they hold (1 to 4), those underground, and the placed
/// heroes standing on one's entrance.
#[derive(Default)]
struct E12Sanctuaries {
    sanctuaries: [usize; 3],
    maps: [usize; 3],
    per_map: [usize; 4],
    underground: usize,
    heroes_on: usize,
}

/// The census of every object by the class rule's outcome (E12 T9, [`classes`]; ADV-OBJ-012): the
/// classes and the objects of each outcome in [`OUTCOMES`]' order; since E12 T27 each information
/// class's typed objects and the maps holding one ([`SURVEY_MAGI`]).
#[derive(Default)]
struct E12Classes {
    classes: [BTreeSet<u32>; OUTCOMES.len()],
    objects: [usize; OUTCOMES.len()],
    magi: BTreeMap<u32, (usize, usize)>,
}

/// The census of the quests the import gives (E12 T19, [`quests`]; ADV-QST-010, -012): the Seer's
/// Huts and the Quest Guards by version (RoE, AB, SoD) and the maps holding each, the huts without
/// a quest, the missions of each kind by its code (1 to 9) and the huts' rewards by theirs (0 to
/// 10), the defeat-a-monster missions whose target was found and those naming a random monster,
/// the deadlines set and the quest artifacts banned.
#[derive(Default)]
struct E12Quests {
    huts: [usize; 3],
    hut_maps: [usize; 3],
    empty_huts: usize,
    guards: [usize; 3],
    guard_maps: [usize; 3],
    hut_missions: [usize; 9],
    guard_missions: [usize; 9],
    rewards: [usize; 11],
    monsters_found: usize,
    random_monsters: usize,
    deadlines: usize,
    banned: usize,
}

/// The class rule's outcomes as the census counts them (E12 T9): an object out of the static
/// layer by its class, one in it by its import (E12's listed classes, an outcome until E12 T27,
/// typed since).
const OUTCOMES: [&str; 6] = [
    "typed",
    "scenery",
    "heroes",
    "boats",
    "the Grail",
    "any other",
];
/// E12's last listed classes, typed since E12 T27 (ADV-INF-012; `ADV-STUB-24` closed), with the
/// survey's objects of each and the maps holding one (`E12-objects.md` §0, §2.3; the Seer's Hut,
/// 265, and the Quest Guard, 114, typed since E12 T19).
const SURVEY_MAGI: [(u32, usize, usize); 3] = [(15, 105, 50), (27, 173, 46), (37, 106, 44)];
/// The survey's classes and objects by outcome (§3.3: typed 119 and 97 622 with the Obelisk, the
/// Sign, the Sanctuary, since E12 T19 the Seer's Hut and the Quest Guard and since E12 T27 the
/// Cover of Darkness, the Eye and the Hut of the Magi since typed: 1 051, 328, 127, 265, 114, 105,
/// 173 and 106 more; the Grail out of the layer since E09 T77b).
const SURVEY_CLASSES: ([usize; 6], [usize; 6]) =
    ([127, 37, 2, 1, 1, 0], [99_891, 278_559, 284, 118, 21, 0]);
/// The survey's quests (`E12-objects.md` §0, §1.3; E12 T19): the Seer's Huts by version (RoE,
/// AB, SoD) and their maps, the huts without a quest (RoE's three), the Quest Guards by version
/// and their maps; the missions by code (1 level, 2 primary skills, 3 a hero, 4 a monster, 5
/// artifacts, 6 creatures, 7 resources, 8 a hero type, 9 a player) of the huts and of the guards;
/// the rewards by code (0 nothing, 1 experience, 2 spell points, 3 morale, 4 luck, 5 a resource, 6
/// a primary skill, 7 a secondary skill, 8 an artifact, 9 a spell, 10 creatures); the
/// defeat-a-monster missions whose target is found and those naming a random monster; the
/// deadlines set.
const SURVEY_QUESTS: E12QuestCounts = (
    ([22, 115, 128], [9, 27, 30], 3),
    ([0, 72, 42], [0, 14, 17]),
    (
        [22, 28, 0, 33, 125, 26, 28, 0, 0],
        [29, 7, 0, 5, 15, 2, 48, 4, 4],
    ),
    [2, 45, 2, 2, 0, 48, 26, 2, 73, 6, 56],
    (38, 24, 0),
);
/// [`E12Quests`]' counts as [`SURVEY_QUESTS`] gives them.
type E12QuestCounts = (
    ([usize; 3], [usize; 3], usize),
    ([usize; 3], [usize; 3]),
    ([usize; 9], [usize; 9]),
    [usize; 11],
    (usize, usize, usize),
);

/// What [`Increment15`] counts of the prisoners' bodies (survey §1.1, "Customisations").
const PRISONER_CUSTOM: [&str; 11] = [
    "experience",
    "experience maps",
    "name",
    "portrait",
    "skills",
    "army",
    "artifacts",
    "artifacts with a book",
    "patrol",
    "spells or primary skills",
    "AB's spell byte the type's own",
];
/// The survey's census of the Prisons (§1.1): the objects on RoE, AB and SoD maps, underground,
/// the maps holding one, the most on one map, and [`PRISONER_CUSTOM`]'s counts.
const SURVEY_PRISONS: [usize; 3] = [25, 42, 22];
const SURVEY_PRISONS_UNDERGROUND: usize = 17;
const SURVEY_PRISON_MAPS: usize = 41;
const SURVEY_PRISONS_MOST: (usize, &str) = (30, "Pandora's Box .h3m");
const SURVEY_PRISONER_CUSTOM: [usize; 11] = [61, 28, 30, 6, 12, 45, 10, 6, 1, 0, 42];
/// The survey's one Market of Time (§1.2).
const SURVEY_MARKETS_OF_TIME: [(&str, (u16, u16, u8)); 1] = [("Titans Winter.h3m", (54, 102, 0))];
/// Object classes of increment 15's census.
const PRISON_CLASS: u32 = 62;
const MARKET_OF_TIME_CLASS: u32 = 50;
/// The Sign's class (E12 T7, ADV-OBJ-009).
const SIGN_CLASS: u32 = 91;
/// The survey's Signs by version (RoE, AB, SoD), the maps holding one by version, those
/// underground, those without a text, and the one on water (`E12-objects.md` §3.3).
const SURVEY_SIGNS: ([usize; 3], [usize; 3], usize, usize) = ([132, 120, 76], [21, 26, 19], 58, 4);
/// The Sanctuary's class (E12 T8c, ADV-OBJ-010).
const SANCTUARY_CLASS: u32 = 80;
/// The survey's Sanctuaries by version (RoE, AB, SoD), the maps holding one by version, the maps
/// holding 1 to 4, those underground and the placed heroes on one (`E12-objects.md` §3.3).
const SURVEY_SANCTUARIES: ([usize; 3], [usize; 3], [usize; 4], usize, usize) =
    ([39, 50, 38], [20, 28, 23], [41, 10, 14, 6], 18, 0);
const SURVEY_SIGNS_ON_WATER: [(&str, (u16, u16, u8)); 1] = [("Pandora's Box .h3m", (134, 104, 0))];
/// A Prison's body's owner: none.
const NO_OWNER: u8 = 0xFF;
/// AB's one spell byte for the hero type's own (`docs/formats/h3m.md`).
const TYPE_SPELL: u8 = 0xFE;
/// No patrol (`docs/formats/h3m.md`).
const NO_PATROL: u8 = 0xFF;
/// The worn position of the spell book (`ArtSlots.txt` order).
const BOOK_POSITION: usize = 17;

/// The census of increment 14's trades and services (E08 T132b, [`increment_14`]; survey
/// `docs/rules/surveys/E08-trades.md` §1): by class the counts of [`TRADE_COUNTS`], the most on one
/// map with the first map holding that many, and the pictures (the name in lower case without
/// `.def`, the masks); the maps holding one of the seven; the War Machine Factories by their
/// entrance (its column left of and row above the anchor); the maps by their Black Markets.
#[derive(Default)]
struct Increment14 {
    classes: BTreeMap<u32, [usize; TRADE_COUNTS]>,
    most: BTreeMap<u32, (usize, String)>,
    pictures: BTreeMap<u32, BTreeSet<Picture>>,
    maps: usize,
    factories: BTreeMap<(u8, u8), usize>,
    black_markets: BTreeMap<usize, usize>,
}

/// A picture of [`Increment14`]: its name in lower case without `.def`, its passable and visitable
/// masks.
type Picture = (String, [u8; 6], [u8; 6]);

/// How many counts [`Increment14`] keeps by class: the objects, the maps holding them, those maps
/// of RoE, AB and SoD, and the objects underground.
const TRADE_COUNTS: usize = 6;

/// The survey's trades and services by class (§1: 1 058 on 148 maps), each with its type's key:
/// [`TRADE_COUNTS`]'s counts, the most on one map and the first map (by name) holding that many,
/// the pictures' names and how many pictures (a name and its masks) there are.
type SurveyTrade = (
    u32,
    &'static str,
    [usize; TRADE_COUNTS],
    (usize, &'static str),
    &'static [&'static str],
    usize,
);
const SURVEY_TRADES: [SurveyTrade; 7] = [
    (
        2,
        "base:altar_of_sacrifice",
        [177, 88, 32, 28, 28, 44],
        (7, "Myth and Legend.h3m"),
        &["avxaltar"],
        1,
    ),
    (
        7,
        "base:black_market",
        [154, 105, 27, 44, 34, 31],
        (6, "Race for Ardintinny.h3m"),
        &["avxmktb0"],
        1,
    ),
    (
        35,
        "base:hill_fort",
        [146, 69, 21, 25, 23, 25],
        (11, "Myth and Legend.h3m"),
        &["avxhild0", "avxhilg0"],
        4,
    ),
    (
        99,
        "base:trading_post",
        [204, 87, 32, 32, 23, 24],
        (9, "Myth and Legend.h3m"),
        &["avxpost0", "avxpstr0"],
        2,
    ),
    (
        106,
        "base:war_machine_factory",
        [258, 104, 20, 41, 43, 32],
        (7, "Back For Revenge - Allied.h3m"),
        &["avgsieg0"],
        2,
    ),
    (
        213,
        "ab:freelancers_guild",
        [86, 40, 0, 20, 20, 14],
        (7, "Rediscovery.h3m"),
        &["avxfgld"],
        1,
    ),
    (
        221,
        "base:trading_post",
        [33, 27, 0, 10, 17, 1],
        (2, "Reclamation Allied.h3m"),
        &["avxpssn"],
        1,
    ),
];
/// The survey's maps holding one of the seven (§1).
const SURVEY_INCREMENT_14_MAPS: usize = 148;
/// The survey's War Machine Factories by their two masks (§1: they differ only in where the
/// entrance lies, on 3 and 255 objects), by the entrance's column left of and row above the
/// anchor: 255 west of it, as the game's `Objects.txt` line, 3 at it.
const SURVEY_FACTORY_ENTRANCES: [((u8, u8), usize); 2] = [((0, 0), 3), ((1, 0), 255)];
/// The survey's maps by their Black Markets (§1: one on 70 maps, two on 28, three on 2, four on 4,
/// six on 1).
const SURVEY_BLACK_MARKETS: [(usize, usize); 5] = [(1, 70), (2, 28), (3, 2), (4, 4), (6, 1)];

/// The census of the dwellings the game's build gives (E08 T94a, [`built_dwellings`]): its
/// counts, and the resolved random dwellings by faction (the core's index) and level.
#[derive(Default)]
struct Built(
    BTreeMap<&'static str, usize>,
    BTreeMap<usize, [usize; DWELLING_LEVELS]>,
);

/// The census of the dwellings' and the Refugee Camps' weeks the game's build gives (E08 T94b,
/// [`built_weeks`]): its counts, and the camps' draws by the drawn creature's level.
#[derive(Default)]
struct Weeks(BTreeMap<&'static str, usize>, [usize; DWELLING_LEVELS]);

/// A dwelling's guards of a creature of the part's guard level or more are this times its growth
/// (ADV-DWL-002; E08 T94b's census, [`built_weeks`]): the original's 3, checked against the pack.
const GUARD_FACTOR: u32 = 3;

/// The seed every game of the check is built with: the census of what the build draws (E08
/// T94a, [`built_dwellings`]) is that seed's.
const SEED: u64 = 0;

/// The maps refused for a hero on a tile a random dwelling could cover (E08 T94a,
/// `SetupError::RandomDwellingTile`).
const REFUSED_HERO: &str = "maps refused for a hero on a random dwelling's tile";

/// The maps refused for a boat on a tile a random dwelling could cover (E08 T94a,
/// `SetupError::Boat`, which the setup without its random dwellings does not give).
const REFUSED_BOAT: &str = "maps refused for a boat on a random dwelling's tile";

impl Peaks {
    fn note(&mut self, what: &'static str, value: usize, map: &str) {
        let entry = self.0.entry(what).or_insert((0, String::new()));
        if value > entry.0 {
            *entry = (value, map.to_owned());
        }
    }
}

fn main() -> ExitCode {
    let Some(install) = std::env::args().nth(1) else {
        eprintln!("usage: original_data <installation copy>");
        return ExitCode::FAILURE;
    };
    let dir = Path::new(&install).join("Maps");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        println!("h3-map: skipped ({} is not there)", dir.display());
        return ExitCode::SUCCESS;
    };
    let mut files: Vec<_> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("h3m") || e.eq_ignore_ascii_case("tut"))
        })
        .collect();
    files.sort();
    let (rules, base) = match (ruleset(ORIGINAL_PACKS.len()), ruleset(1)) {
        (Ok(rules), Ok(base)) => (rules, base),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("h3-map: {e}");
            return ExitCode::FAILURE;
        }
    };
    let mut imports = BTreeMap::<String, Vec<String>>::new();
    let limits = Limits::default();
    let mut versions = BTreeMap::<Version, usize>::new();
    let mut peaks = Peaks::default();
    let mut failures = 0;
    for path in &files {
        let name = path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        match check(path, &limits, &mut peaks, &name, (&rules, &base)) {
            Ok((version, outcome)) => {
                *versions.entry(version).or_default() += 1;
                imports.entry(outcome).or_default().push(name);
            }
            Err(e) => {
                println!("h3-map: {name}: {e}");
                failures += 1;
            }
        }
    }
    println!(
        "h3-map: {} of {} maps read ({versions:?})",
        files.len() - failures,
        files.len()
    );
    for (what, (value, map)) in &peaks.0 {
        println!("  largest {what}: {value} ({map})");
    }
    let kinds: Vec<String> = peaks.1.iter().map(|(k, n)| format!("{k} {n}")).collect();
    println!("  objects by body: {}", kinds.join(", "));
    let tiles: usize = peaks.3.values().map(Vec::len).sum();
    println!(
        "  maps with a tile visited from two or more objects: {} ({tiles} of {} visitable tiles)",
        peaks.3.len(),
        peaks.2
    );
    let mut stacks = BTreeMap::<&[u32], usize>::new();
    for classes in peaks.3.values().flatten() {
        *stacks.entry(classes).or_default() += 1;
    }
    for (classes, n) in &stacks {
        println!("    classes {classes:?} (map order): {n}");
    }
    for (map, tiles) in &peaks.3 {
        println!("    {map}: {}", tiles.len());
    }
    println!(
        "  typed objects of one type on one anchor (each after the first): {} in {} maps",
        peaks.4.values().sum::<usize>(),
        peaks.4.len()
    );
    for (map, twins) in &peaks.4 {
        println!("    {map}: {twins}");
    }
    for (what, n) in &peaks.5 {
        println!("  {what}: {n}");
    }
    let built = &mut peaks.6;
    for what in [REFUSED_HERO, REFUSED_BOAT] {
        built.0.entry(what).or_default();
    }
    println!("  dwellings built (seed {SEED}), checked:");
    for (what, n) in &built.0 {
        println!("    {what}: {n}");
    }
    let spread: Vec<String> = built
        .1
        .iter()
        .map(|(&faction, levels)| {
            let key = rules
                .core()
                .factions()
                .get(faction)
                .map_or("?", |f| f.key.as_str());
            format!("{key} {levels:?}")
        })
        .collect();
    println!(
        "    resolved by faction drawn, levels 1 to {DWELLING_LEVELS} (seed {SEED}): {}",
        spread.join(", ")
    );
    let weeks = &peaks.7;
    println!("  the dwellings' and the Refugee Camps' weeks built (seed {SEED}), checked:");
    for (what, n) in &weeks.0 {
        println!("    {what}: {n}");
    }
    println!(
        "    the camps' draws by creature level, 1 to {DWELLING_LEVELS} (seed {SEED}): {:?}",
        weeks.1
    );
    let teleporters = &peaks.8;
    println!("  teleporters, each typed as its class and subclass (checked):");
    for (class, maps) in &teleporters.1 {
        let of_class = || teleporters.0.range((*class, 0)..=(*class, u32::MAX));
        let subclasses: Vec<String> = of_class()
            .map(|((_, subclass), [above, below])| format!("{subclass}: {above} + {below}"))
            .collect();
        let objects: usize = of_class().map(|(_, levels)| levels[0] + levels[1]).sum();
        println!(
            "    class {class}: {objects} ({maps} maps); by subclass, surface + underground: {}",
            subclasses.join(", ")
        );
    }
    let per_map: Vec<String> = (teleporters.2.iter())
        .map(|(whirlpools, maps)| format!("{whirlpools} on {maps}"))
        .collect();
    println!("    maps by their Whirlpools: {}", per_map.join(", "));
    let channels = &peaks.9;
    println!("  the channels and the gates' pairs the game's build gives (checked):");
    for (what, n) in &channels.0 {
        println!("    {what}: {n}");
    }
    let one_way: Vec<String> = channels
        .1
        .iter()
        .map(|((entrances, exits), n)| format!("{entrances} → {exits}: {n}"))
        .collect();
    println!(
        "    one-way channels by entrances → exits: {}",
        one_way.join(", ")
    );
    let two_way: Vec<String> = channels
        .2
        .iter()
        .map(|(size, n)| format!("{size}: {n}"))
        .collect();
    println!("    two-way channels by size: {}", two_way.join(", "));
    let greedy: usize = channels.3.values().sum();
    println!(
        "    gates not paired with their nearest: {greedy} on {} maps",
        channels.3.len()
    );
    for (map, n) in &channels.3 {
        println!("      {map}: {n}");
    }
    let pairs = channels.0.get(PAIRS).copied().unwrap_or(0);
    if (pairs, greedy, channels.3.len()) != SURVEY_GATES {
        println!(
            "h3-map: the gates' pairs ({pairs}; {greedy} not with their nearest on {} maps) \
             are not the survey's census {SURVEY_GATES:?}",
            channels.3.len()
        );
        failures += 1;
    }
    // E08 T106c: the rest of the survey's census (§1).
    failures += teleporter_differences(&peaks);
    failures += increment_12_differences(&peaks.11);
    failures += increment_13_differences(&peaks.13);
    failures += town_event_differences(&peaks.10);
    failures += growth_differences(&peaks.12);
    failures += tavern_differences(&peaks.14);
    failures += increment_14_differences(&peaks.15);
    failures += guild_differences(&peaks.16);
    failures += increment_15_differences(&peaks.17);
    failures += trade_differences(&peaks.18);
    failures += hero_building_differences(&peaks.19);
    failures += sign_differences(&peaks.20);
    failures += sanctuary_differences(&peaks.21);
    failures += class_differences(&peaks.22);
    failures += travel_grail_differences(&peaks.23);
    failures += quest_differences(&peaks.24);
    // E09 T71a (survey `E09-hero-buildings.md` §1.7; TWN-SET-010, `TWN-QUIRK-25`): no shipped
    // map places a hero on another team's town's entrance, so the import refuses none for it.
    let t29 = format!(
        "not supported: {}",
        h3_map::Unsupported::HeroAtEnemyTown(0).reason()
    );
    if let Some(maps) = imports.get(&t29) {
        println!(
            "h3-map: refused as T-29's (survey §1.7: none): {}",
            maps.join(", ")
        );
        failures += 1;
    }
    for (what, census) in SURVEY_TEAMS
        .into_iter()
        .chain(SURVEY_CONDITIONS)
        .chain(SETTLED_CONDITIONS)
        .chain(FIRST_END_TURN)
        .chain(SURVEY_PATROLS)
    {
        let built = peaks.5.get(what).copied().unwrap_or(0);
        if built != census {
            println!("h3-map: {what}: {built}, the survey's census {census}");
            failures += 1;
        }
    }
    println!("h3-map: every static layer imports and validates; the import by outcome:");
    for (outcome, maps) in &imports {
        println!("  {outcome}: {}", maps.len());
        if outcome == IMPORTED {
            println!("    {}", maps.join(", "));
        }
    }
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The outcome of a map that imports and validates.
const IMPORTED: &str = "imported and valid";

/// The game's ruleset of the first `n` original packs, RoE to SoD: all three for the import, the
/// base pack alone for the RoE maps' check (E08 T93b, [`roe`]).
fn ruleset(n: usize) -> Result<GameRuleset, String> {
    let (core, part) = compile(&ORIGINAL_PACKS[..n], "base:faithful")
        .map_err(|e| format!("the original packs do not compile: {e:?}"))?;
    let packs = [
        h3_pack_battle::BASE_PACK,
        h3_pack_battle::AB_PACK,
        h3_pack_battle::SOD_PACK,
    ];
    let battle = h3_pack_battle::compile(&packs[..n], "base:faithful")
        .map_err(|e| format!("the original battle packs do not compile: {e:?}"))?;
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS[..n], "base:faithful")
        .map_err(|e| format!("the original town packs do not compile: {e:?}"))?;
    GameRuleset::new(
        Arc::new(core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(towns),
    )
    .map_err(|_| "the parts belong to another core".to_owned())
}

/// Reads one map and checks that its terrain codes are in range (a misaligned read shows there),
/// then imports it: its static layer must import and validate; the whole map imports and
/// validates, or the import reports what is not supported yet (the outcome). Since E08 T93b an RoE
/// map's static layer must also import with the base pack alone (`base`, [`roe`]).
fn check(
    path: &Path,
    limits: &Limits,
    peaks: &mut Peaks,
    name: &str,
    (rules, base): (&GameRuleset, &GameRuleset),
) -> Result<(Version, String), String> {
    let file = std::fs::read(path).map_err(|e| e.to_string())?;
    peaks.note("file", file.len(), name);
    let inflated = gunzip(&file, limits.max_map_bytes).map_err(|e| e.to_string())?;
    peaks.note("inflated map", inflated.len(), name);
    let map = h3_map::read(&file, limits).map_err(|e| e.to_string())?;
    if let Some((i, t)) = map
        .terrain
        .tiles
        .iter()
        .enumerate()
        .find(|(_, t)| t.terrain > 9 || t.river > 4 || t.road > 3)
    {
        return Err(format!("tile {i} has codes out of range: {t:?}"));
    }
    note(&map, peaks, name);
    let static_map = import_map(&map, rules).map_err(|e| format!("static layer: {e}"))?;
    // E24 M8 T2b1: the picture layer, its objects paired with the static layer's in order.
    let layer = h3_map::pictures(&map).map_err(|e| format!("pictures: {e}"))?;
    let anchors = |p: &h3_map::pictures::ObjectPicture| {
        (u16::from(p.anchor.x), u16::from(p.anchor.y), p.anchor.z)
    };
    if layer.objects.len() != static_map.objects.len()
        || layer
            .objects
            .iter()
            .zip(&static_map.objects)
            .any(|(p, o)| anchors(p) != (o.anchor.x, o.anchor.y, o.anchor.level))
    {
        return Err("pictures: the objects do not pair with the static layer's".into());
    }
    peaks.note("templates", layer.templates.len(), name);
    // The static layer alone, in a game of the map's players without heroes: its objects'
    // contents are drawn as a game's are (E08 T12b); since E08 T83a its owners are those players;
    // since E09 T8a1 one town record per town (`GameSetupError::TownCount`), since E09 T7b2a of
    // the first faction with a town record, which no player's start reads (a random town its
    // owner's start would: `GameSetupError::Choice`).
    let faction = rules
        .towns()
        .towns()
        .first()
        .map_or(TownFaction::Random { alignment: None }, |record| {
            TownFaction::Fixed(record.faction)
        });
    let town_records = static_map
        .objects
        .iter()
        .filter(|object| {
            object
                .object_type
                .and_then(|id| rules.adventure().object_type(id))
                .is_some_and(|ty| matches!(ty.kind, ObjectKind::Town { .. }))
        })
        .map(|_| TownSetup {
            faction,
            buildings: BuildingsSetup::Standard { fort: false },
            garrison: None,
            name: None,
            events: Vec::new(),
            required_spells: Vec::new(),
            banned_spells: Vec::new(),
        })
        .collect();
    let players = map
        .players
        .iter()
        .zip(0u8..)
        .filter(|(player, _)| player.human || player.computer)
        .zip(0u8..)
        .map(|((player, colour), index)| PlayerSetup {
            colour,
            human: player.human,
            // E10 T3a: the map's teams, else every colour its own (GAM-TEM-001).
            team: map
                .teams
                .as_ref()
                .map_or(index, |teams| teams.of_player[usize::from(colour)]),
            start: Default::default(),
            bonus: None,
            handicap: Default::default(),
        })
        .collect();
    // E08 T141a: one prisoner per Prison (ADV-PRI-001), each of another hero type with its
    // starting army: the layer's check, not the bodies' census (T144b's).
    let prisons = static_map_prisons(rules, &static_map);
    let setup = GameSetup {
        players,
        difficulty: DEFAULT_DIFFICULTY,
        map: static_map,
        heroes: Vec::new(),
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_spells: Vec::new(),
        banned_artifacts: Vec::new(),
        events: Vec::new(),
        towns: town_records,
        allowed_heroes: Vec::new(),
        hero_masks: Vec::new(),
        prisoners: static_prisoners(rules, prisons),
        custom_types: Vec::new(),
        hero_looks: Vec::new(),
        biographies: Vec::new(),
        roe: false,
        victory: Victory::Standard,
        loss: Loss::Standard,
        rumours: 0,
    };
    let built = GameState::new(rules, &setup, SEED)
        .map_err(|e| format!("static layer: {}", refusal(rules, &setup, e, &mut peaks.6)))?;
    // E08 T83b1: the state the game builds (ADV-SHY-001, ADV-MIN-003, ADV-OWN-002).
    for shipyard in built_economy(&built, rules, name, &mut peaks.5) {
        println!("h3-map: a Shipyard without a boat tile: {shipyard}");
    }
    // E08 T133a1: the Black Markets' stocks it draws (ADV-MKT-006).
    built_markets(&built, rules, (&[], MARKETS_STATIC), &mut peaks.5)?;
    // E08 T94a: the dwellings it builds, the random ones resolved (ADV-DWL-005).
    for dwelling in built_dwellings(&built, &map, &setup.map, rules, name, &mut peaks.6)? {
        println!("h3-map: a resolved dwelling's anchor past the right edge: {dwelling}");
    }
    // E08 T94b: the dwellings' and the camps' weeks it builds (ADV-DWL-002, ADV-RFG-001).
    built_weeks(&built, rules, name, &mut peaks.7)?;
    // E08 T104: the channels and the gates' pairs it builds (ADV-TEL-002); a map it refuses for
    // a teleporter off its surface (A-42) fails above.
    let (one_way, two_way) = built_channels(&built, rules, name, &mut peaks.9)?;
    peaks.note(ONE_WAY_CHANNELS, one_way, name);
    peaks.note(TWO_WAY_CHANNELS, two_way, name);
    most_dwellings(&map, &setup.map, peaks, name);
    let (visitable, stacked) = stacked(&map, &setup.map);
    peaks.2 += visitable;
    if !stacked.is_empty() {
        peaks.3.insert(name.to_owned(), stacked);
    }
    let (twins, unlike, other) = twins(&setup.map, rules);
    if twins > 0 {
        peaks.4.insert(name.to_owned(), twins);
    }
    // E08 T113b (decision 320, the server lane's question): a twin unlike the first, or of a kind
    // something names (not a ground, a ground of the sea or a hole), the setup refuses.
    *peaks.5.entry(TWINS_UNLIKE).or_default() += unlike;
    *peaks.5.entry(TWINS_NAMED).or_default() += other;
    census(&map, &setup.map, rules, &mut peaks.5);
    for (class, n) in teleporters(&map, &setup.map, rules, &mut peaks.8)? {
        peaks.note(most_of(class), n, name);
    }
    increment_12(&map, &setup.map, rules, &mut peaks.11)?;
    increment_13(&map, &setup.map, rules, &mut peaks.13)?;
    map_taverns(&map, &setup.map, rules, &mut peaks.14)?;
    increment_14(&map, &setup.map, (rules, name), &mut peaks.15)?;
    increment_15(&map, &setup.map, (rules, name), &mut peaks.17)?;
    signs(&map, &setup.map, (rules, name), &mut peaks.20)?;
    let heroes: Vec<Pos> = setup.heroes.iter().map(|h| h.pos).collect();
    sanctuaries(&map, (&setup.map, &heroes), rules, &mut peaks.21)?;
    classes(&map, &setup.map, rules, &mut peaks.22)?;
    if map.header.version == Version::RoE {
        let counts = &mut peaks.5;
        roe(&map, base, &mut |what, n| {
            *counts.entry(what).or_default() += n
        })?;
    }
    let outcome = match import(&map, rules) {
        Ok(setup) => {
            towns(&map, &setup, rules, &mut peaks.5);
            // E10 T10a1: the conditions the import gives (increment 2's exit criterion 1).
            imported_conditions(&setup, &mut peaks.5);
            let game = match GameState::new(rules, &setup, SEED) {
                // E09 T7a2: a map the setup's checks of the towns and the starts refuse, by the
                // check's name.
                Err(error) => match checked(error) {
                    Some(check) => {
                        let outcome = format!("imported; the setup's check {check} refuses it");
                        return Ok((map.header.version, outcome));
                    }
                    None => {
                        let why = refusal(rules, &setup, error, &mut peaks.6);
                        return Err(format!("imported, but invalid: {why}"));
                    }
                },
                Ok(game) => game,
            };
            built_towns(&setup, &game, rules, &mut peaks.5).map_err(|e| format!("{name}: {e}"))?;
            built_linked(&setup, &game, rules, name, &mut peaks.5)?;
            built_heroes(&setup, &game, rules, map.header.size, &mut peaks.5);
            // E10 T7: the teams the import and the build give (increment 1's exit criterion 1).
            built_teams(&map, &setup, &game, &mut peaks.5).map_err(|e| format!("teams: {e}"))?;
            // E12 T40: the patrols the import and the build give (GAM-HER-007).
            built_patrols(&map, &setup, &game, &mut peaks.5)
                .map_err(|e| format!("patrols: {e}"))?;
            // E10 T10a2: the conditions the build settles (increment 2's exit criterion 2).
            built_conditions(&setup, (&game, rules), &mut peaks.5)
                .map_err(|e| format!("conditions: {e}"))?;
            // E10 T10b1a: the first End Turn's tests and verdict (increment 2's exit criterion 4).
            first_end_turn(&game, rules, &mut peaks.5).map_err(|e| format!("verdict: {e}"))?;
            // E08 T144b: the prisoners in the store as their bodies say (ADV-PRI-001).
            built_prisoners(&map, &setup, &game, (rules, name), &mut peaks.17);
            // E12 T19: the quests the import gives (increment 2's exit criterion 1).
            quests(&map, &setup, rules, &mut peaks.24).map_err(|e| format!("quests: {e}"))?;
            // E09 T50: the spell sets as the map gives them, the guilds drawn and the start's
            // learning (increment 5's design §97, "The census").
            map_guilds(&map, &setup, (rules, name), &mut peaks.16)?;
            built_guilds(&setup, &game, rules, name, &mut peaks.16)
                .map_err(|e| format!("guilds: {e}"))?;
            // E09 T60a: the boat spots, the players' Marketplaces and the Artifact Merchants'
            // stock to day 29 (increment 6's design §117, "The census").
            built_trades(&setup, &game, rules, name, &mut peaks.18)
                .map_err(|e| format!("trades: {e}"))?;
            played_stock(&setup, played(&game), rules, name, &mut peaks.18)
                .map_err(|e| format!("the stock: {e}"))?;
            // E09 T71a: the buildings for heroes and the upgradable stacks at the start
            // (increment 7's design §136, "the census").
            built_hero_buildings(&setup, &game, rules, name, &mut peaks.19)
                .map_err(|e| format!("hero buildings: {e}"))?;
            // E09 T84: travel and the Grail at the start (increment 8's design §143, §156).
            travel_grail(&map, &setup, &game, (rules, name), &mut peaks.23)
                .map_err(|e| format!("travel and the Grail: {e}"))?;
            // E08 T133a1: the stocks again under the map's bans (GAM-SET-003).
            let banned = (&setup.banned_artifacts[..], MARKETS_IMPORTED);
            built_markets(&game, rules, banned, &mut peaks.5)?;
            // E08 T29: the placed heroes' levels at load (GAM-SET-002; survey
            // E08-progression.md §6.5: 9 heroes, 41 level-ups on the 5 maps that import whole).
            let levels: Vec<u8> = game.heroes().iter().map(|h| h.level).collect();
            let counts = &mut peaks.5;
            let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
            add(
                "heroes levelled at load",
                levels.iter().filter(|&&l| l > 1).count(),
            );
            let ups: usize = levels.iter().map(|&l| usize::from(l - 1)).sum();
            add("level-ups at load", ups);
            if name.eq_ignore_ascii_case("Tutorial.tut") {
                tutorial(&game, rules)?;
            }
            // E09 T29a: growth played by `EndTurn` alone to day 29 (increment 3's exit
            // criterion 11).
            played_growth(played(&game), rules, &mut peaks.12)
                .map_err(|e| format!("growth: {e}"))?;
            // E09 T40a: the taverns' fills played by `EndTurn` alone to day 29, the pool after
            // every one, the customised types' records (increment 4's design §78).
            played_taverns(&setup, played(&game), rules, &mut peaks.14)
                .map_err(|e| format!("taverns: {e}"))?;
            // E09 T19c2: the town events played by `EndTurn` alone (exit criterion 6).
            played_town_events(&setup, played(&game), rules, &mut peaks.10)
                .map_err(|e| format!("played: {e}"))?;
            IMPORTED.to_owned()
        }
        Err(ImportError::Unsupported(what)) => format!("not supported: {}", what.reason()),
        Err(e) => return Err(format!("import: {e}")),
    };
    Ok((map.header.version, outcome))
}

/// A game the census plays by `EndTurn` alone to day 29 (the stock, growth, the taverns, the
/// town events): endless (E10 decision 26), since the end is not this census's subject and a map
/// whose players start without a town would end before (E10 T4: the three shipped maps without a
/// starting town and one more stopped the stock's day-29 draws).
fn played(game: &GameState) -> GameState {
    game.clone().endless()
}

/// E09 T11: the random dwellings tied to a town in a game that builds (ADV-DWL-005): each the
/// table's dwelling of its town's faction as the build resolved it (a random town's drawn, or its
/// owner's), at a level of its range, counted by what gave the town its faction. Checked (an error
/// fails the map).
fn built_linked(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    name: &str,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    let adventure = game.adventure();
    for (index, object) in setup.map.objects.iter().enumerate() {
        let Holds::LinkedDwelling {
            town,
            levels: (low, high),
        } = object.holds
        else {
            continue;
        };
        let faction = game.towns().get(town).map(h3_towns::Town::faction);
        let row = faction.and_then(|faction| rules.adventure().random_dwelling(faction));
        let resolved = adventure
            .map()
            .objects()
            .get(index)
            .and_then(|o| o.object_type);
        let level = row.and_then(|row| {
            (low..=high).find(|&level| row.get(usize::from(level) - 1).copied() == resolved)
        });
        if level.is_none() {
            return Err(format!(
                "{name}: the random dwelling {index} is not its town {}'s table's at a level of \
                 its range",
                town.raw()
            ));
        }
        add("E09 built: random dwellings tied to a town resolved", 1);
        let owned = || {
            adventure
                .owner(adventure.map().towns()[town.index()])
                .is_some()
        };
        let by = match setup.towns.get(town.index()).map(|t| t.faction) {
            Some(TownFaction::Random { alignment: Some(_) }) => {
                "E09 built: tied to a random town by its alignment"
            }
            Some(TownFaction::Random { alignment: None }) if owned() => {
                "E09 built: tied to a random town by its owner"
            }
            Some(TownFaction::Random { alignment: None }) => {
                "E09 built: tied to a random town drawn uniformly"
            }
            _ => "E09 built: tied to a fixed town",
        };
        add(by, 1);
    }
    Ok(())
}

/// E09 T7b2a: the towns of a game that builds as the build resolved them (TWN-SET-002 to -004,
/// TWN-CAP-001): each random town by what gave its faction, the neutral towns' drawn garrisons,
/// the owned towns whose start reveals more than the part's radius; since E09 T18a their spots
/// and Shipyards ([`built_town_water`]).
fn built_towns(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    let adventure = game.adventure();
    let objects = adventure.map().towns();
    for ((town, &object), index) in setup.towns.iter().zip(objects).zip(0u16..) {
        let owner = adventure.owner(object);
        add("E09 built: towns", 1);
        if let TownFaction::Random { alignment } = town.faction {
            let by = match (alignment, owner) {
                (Some(_), _) => "E09 built: random towns by their alignment",
                (None, Some(_)) => "E09 built: random towns by their owner",
                (None, None) => "E09 built: random towns drawn uniformly",
            };
            add(by, 1);
        }
        if owner.is_none() && town.garrison.is_none() {
            add("E09 built: neutral towns with a drawn garrison", 1);
            let empty = adventure.town_garrison(object).is_some_and(<[_]>::is_empty);
            add(
                "E09 built: neutral towns with a drawn garrison, empty",
                usize::from(empty),
            );
        }
        if let Some(stored) = game.towns().get(TownId::new(index)) {
            built_town_facts(stored, owner.is_some(), rules.towns(), &mut add);
            built_town_water(town, stored, game, index, rules, &mut add)?;
        }
        let built = game
            .towns()
            .get(TownId::new(index))
            .and_then(|t| rules.towns().town(t.faction()).map(|r| (t.built(), r)));
        if let (Some(_), Some((built, record))) = (owner, built) {
            let grails: Vec<bool> = built
                .iter()
                .filter_map(|b| record.building(b))
                .filter(|b| b.roles.reveal.is_some())
                .map(|b| b.roles.grail)
                .collect();
            let all = grails.contains(&true);
            add(
                "E09 built: owned towns revealing a larger radius at the start",
                usize::from(!grails.is_empty() && !all),
            );
            add(
                "E09 built: owned towns revealing every tile at the start",
                usize::from(all),
            );
            add(
                "E09 built: owned towns revealing every tile, two levels",
                usize::from(all && setup.map.levels > 1),
            );
        }
    }
    Ok(())
}

/// E09 T18a (TWN-SET-011, design §28; survey `E09-towns.md` §5.3): a built town's spot and its
/// Shipyard: the towns with a spot, those of a faction with a Shipyard without one, the custom
/// sets that build a Shipyard and those that lose it for want of water. Checked (an error fails
/// the map): a town without a spot has its faction's Shipyard forbidden and never built, one with
/// a spot keeps a custom set's.
fn built_town_water(
    setup: &TownSetup,
    town: &h3_towns::Town,
    game: &GameState,
    index: u16,
    rules: &GameRuleset,
    add: &mut impl FnMut(&'static str, usize),
) -> Result<(), String> {
    let id = TownId::new(index);
    let spot = game.adventure().map().town_boat_spot(id);
    add("E09 built: towns with a spot", usize::from(spot.is_some()));
    let Some(record) = rules.towns().town(town.faction()) else {
        return Ok(());
    };
    let shipyards = (0..h3_towns::MAX_BUILDINGS)
        .filter_map(h3_towns::BuildingId::from_index)
        .filter(|&b| record.building(b).is_some_and(|b| b.roles.shipyard))
        .fold(h3_towns::BuildingSet::EMPTY, |set, b| set.with(b));
    if shipyards.is_empty() {
        return Ok(());
    }
    add("E09 built: towns of a faction with a Shipyard", 1);
    // Whether `set` holds a Shipyard.
    let meets = |set: h3_towns::BuildingSet| set.difference(shipyards) != set;
    let picked = match setup.buildings {
        BuildingsSetup::Custom { built, forbidden } => {
            meets(built.buildings(record)) && !meets(forbidden.buildings(record))
        }
        BuildingsSetup::Standard { .. } => false,
    };
    add(
        "E09 built: custom sets building a Shipyard",
        usize::from(picked),
    );
    let kept = meets(town.built());
    let forbidden = shipyards.difference(town.forbidden()).is_empty();
    if spot.is_none() {
        add("E09 built: towns of a faction with a Shipyard, no spot", 1);
        add(
            "E09 built: custom sets losing a built Shipyard, no spot",
            usize::from(picked),
        );
        if kept || !forbidden {
            return Err(format!(
                "town {index} has no spot but its Shipyard is not forbidden or still built"
            ));
        }
    } else if picked && !kept {
        return Err(format!(
            "town {index} has a spot {spot:?} but lost its custom set's Shipyard"
        ));
    }
    Ok(())
}

/// E09 T9c: a built town's facts for a battle at it (TWN-SIE-003: its fort level, a moat) and its
/// hall level (TWN-INC-001); for an owned one the day's income it pays from day 2 (TWN-INC-001,
/// -002): its gold, summed, and whether it pays another resource (a Resource Silo).
fn built_town_facts(
    town: &h3_towns::Town,
    owned: bool,
    part: &h3_towns::TownRuleset,
    add: &mut impl FnMut(&'static str, usize),
) {
    let siege = h3_towns::siege(town, part);
    add(
        match siege.fort {
            h3_contracts::FortLevel::None => "E09 built: towns by fort level: none",
            h3_contracts::FortLevel::Fort => "E09 built: towns by fort level: Fort",
            h3_contracts::FortLevel::Citadel => "E09 built: towns by fort level: Citadel",
            h3_contracts::FortLevel::Castle => "E09 built: towns by fort level: Castle",
        },
        1,
    );
    add(
        "E09 built: towns with a moat",
        usize::from(siege.moat != h3_towns::Moat::Absent),
    );
    add(
        match h3_towns::hall_level(town, part) {
            1 => "E09 built: towns by hall level: 1 (Village Hall)",
            2 => "E09 built: towns by hall level: 2 (Town Hall)",
            3 => "E09 built: towns by hall level: 3 (City Hall)",
            _ => "E09 built: towns by hall level: 4 (Capitol)",
        },
        1,
    );
    if owned {
        let income = h3_towns::daily_income(town, part);
        let gold = part.params().map(|p| p.gold);
        let paid = |id| {
            income
                .iter()
                .find(|&&(r, _)| Some(r) == id)
                .map_or(0, |&(_, n)| n)
        };
        add(
            "E09 built: owned towns' day's income, gold summed",
            usize::try_from(paid(gold)).unwrap_or(usize::MAX),
        );
        add(
            "E09 built: owned towns paying a resource other than gold",
            usize::from(income.iter().any(|&(r, _)| Some(r) != gold)),
        );
    }
}

/// The survey's census of the scenario's conditions (`E10-conditions.md` §2; E10 T10a1, increment
/// 2's exit criterion 1): the maps by victory (108 standard, 52 special by goal) and by loss (141
/// standard, 19 special), every hero and monster a condition names found on its tile (goal 5's
/// five, loss 1's two, goal 7's seven), the one Grail goal in any town and the special victories'
/// flags (23 with the standard also, 38 for computers too).
const SURVEY_CONDITIONS: [(&str, usize); 21] = [
    ("victory: standard", 108),
    ("victory: 0, an artifact", 5),
    ("victory: 1, creatures", 2),
    ("victory: 2, a resource", 1),
    ("victory: 3, a town's upgrade", 1),
    ("victory: 4, the Grail", 7),
    ("victory: 5, a hero", 5),
    ("victory: 6, a town's capture", 14),
    ("victory: 7, a monster", 7),
    ("victory: 8, the dwellings", 5),
    ("victory: 9, the mines", 4),
    ("victory: 10, a transport", 1),
    ("loss: standard", 141),
    ("loss: a town", 2),
    ("loss: a hero", 2),
    ("loss: the time", 15),
    (HEROES_FOUND, 7),
    (MONSTERS_FOUND, 7),
    (ANY_TOWN_GRAIL, 1),
    (STANDARD_ALSO, 23),
    (COMPUTERS_TOO, 38),
];

const HEROES_FOUND: &str = "conditions: a hero found on the condition's tile";
const MONSTERS_FOUND: &str = "conditions: a monster found on the condition's tile";
const ANY_TOWN_GRAIL: &str = "conditions: the Grail in any town";
const STANDARD_ALSO: &str = "conditions: a special victory with the standard also";
const COMPUTERS_TOO: &str = "conditions: a special victory for computers too";

/// E10 T10a1 (GAM-VIC-001): counts the import's victory and loss by kind ([`SURVEY_CONDITIONS`]),
/// each hero and monster a condition finds on its tile, the Grail goal in any town and the
/// special victories' flags.
fn imported_conditions(setup: &GameSetup, counts: &mut BTreeMap<&'static str, usize>) {
    let mut add = |what| *counts.entry(what).or_default() += 1;
    match setup.victory {
        Victory::Standard => add("victory: standard"),
        Victory::Special {
            goal,
            standard_also,
            computers_too,
        } => {
            add(match goal {
                Goal::Artifact(_) => "victory: 0, an artifact",
                Goal::Creatures { .. } => "victory: 1, creatures",
                Goal::Resources { .. } => "victory: 2, a resource",
                Goal::Upgrade { .. } => "victory: 3, a town's upgrade",
                Goal::Grail { .. } => "victory: 4, the Grail",
                Goal::Hero(_) => "victory: 5, a hero",
                Goal::Capture(_) => "victory: 6, a town's capture",
                Goal::Monster(_) => "victory: 7, a monster",
                Goal::Dwellings => "victory: 8, the dwellings",
                Goal::Mines => "victory: 9, the mines",
                Goal::Transport { .. } => "victory: 10, a transport",
            });
            match goal {
                Goal::Hero(Some(_)) => add(HEROES_FOUND),
                Goal::Monster(Some(_)) => add(MONSTERS_FOUND),
                Goal::Grail { town: None } => add(ANY_TOWN_GRAIL),
                _ => {}
            }
            if standard_also {
                add(STANDARD_ALSO);
            }
            if computers_too {
                add(COMPUTERS_TOO);
            }
        }
    }
    match setup.loss {
        Loss::Standard => add("loss: standard"),
        Loss::Town(_) => add("loss: a town"),
        Loss::Hero(hero) => {
            add("loss: a hero");
            if hero.is_some() {
                add(HEROES_FOUND);
            }
        }
        Loss::Time { .. } => add("loss: the time"),
    }
}

/// The settled conditions of the built games (E10 T10a2, GAM-VIC-001, -002, -016; increment 2's
/// exit criterion 2; survey `E10-conditions.md` §2, "The start's drops"): with every colour a
/// human may play human (the import's), no drop fires (goal 5's heroes all a computer-only
/// colour's, goal 6's towns neutral or a computer's, each map with a town or hero loss one human
/// colour); the standard flag set on goal 5's five maps besides the map's 23; the victory's
/// artifact of goals 0 and 10 drawn by no random artifact, bank or stock of the build on its six
/// maps; each settled hero a record of its type (Thousand Islands' drawn). Since E10 T10a2b
/// (increment 2's exit criterion 8): the first player's view names each settled hero by its
/// record's type and shows the settled victory's and loss's kinds.
const SETTLED_CONDITIONS: [(&str, usize); 7] = [
    (SETTLED_SPECIAL, 52),
    (SETTLED_LOSSES, 19),
    (SETTLED_DROPPED, 0),
    (SETTLED_STANDARD_ALSO, 28),
    (SETTLED_ARTIFACT_KEPT_OUT, 6),
    (SETTLED_HEROES, 7),
    (VIEWED_HEROES, 7),
];

const SETTLED_SPECIAL: &str = "settled: a special victory";
const SETTLED_LOSSES: &str = "settled: a special loss";
const SETTLED_DROPPED: &str = "settled: a goal or a loss dropped";
const SETTLED_STANDARD_ALSO: &str = "settled: a special victory with the standard also";
const SETTLED_ARTIFACT_KEPT_OUT: &str = "settled: the victory's artifact out of the build's draws";
const SETTLED_HEROES: &str = "settled: a goal's or a loss's hero with its type";
const VIEWED_HEROES: &str = "viewed: a goal's or a loss's hero by its record's type";

/// The first End Turn's census (E10 T10b1a, GAM-VIC-015; increment 2's exit criterion 4, design
/// note §31, §35): the games that end at it, and those of one team, which end by the conquest
/// only when their victory counts the standard (Island of Fire plays on).
const FIRST_END_TURN: [(&str, usize); 3] = [
    (FIRST_END_TURN_ENDS, 0),
    (ONE_TEAM_PLAYS_ON, 1),
    (ONE_TEAM_CONQUEST, 0),
];

const FIRST_END_TURN_ENDS: &str = "verdict: a game of teams over at its first End Turn";
const ONE_TEAM_PLAYS_ON: &str = "verdict: a game of one team on past its first End Turn";
const ONE_TEAM_CONQUEST: &str = "verdict: a game of one team won by the conquest at once";

/// E10 T10b1a: the first player's End Turn on the built game (its turn's end's tests and the
/// check after them): a game of one team is over by the conquest exactly when its victory counts
/// the standard; another's end is counted ([`FIRST_END_TURN`]).
fn first_end_turn(
    game: &GameState,
    rules: &GameRuleset,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let mut add = |what| *counts.entry(what).or_default() += 1;
    let mut played = game.clone();
    let player = played.turn_group()[0];
    let actor = Actor::Player(player);
    h3_game::apply(
        &mut played,
        rules,
        actor,
        GameCommand::EndTurn,
        &mut Vec::new(),
    )
    .map_err(|e| format!("End Turn refused: {e:?}"))?;
    let teams: Vec<_> = (0..=u8::MAX)
        .take(game.players())
        .map(|p| game.team(PlayerId::new(p)))
        .collect();
    let one_team = teams.iter().all(|&team| team == teams[0]);
    let standard = match game.victory() {
        Victory::Standard => true,
        Victory::Special { standard_also, .. } => standard_also,
    };
    match (one_team, played.result()) {
        (true, None) if !standard => add(ONE_TEAM_PLAYS_ON),
        (true, Some(result)) if standard && result.why == h3_game::EndReason::Conquest => {
            add(ONE_TEAM_CONQUEST);
        }
        (true, result) => return Err(format!("one team, the standard {standard}: {result:?}")),
        (false, Some(_)) => add(FIRST_END_TURN_ENDS),
        (false, None) => {}
    }
    Ok(())
}

/// E10 T10a2 (GAM-VIC-001, -002, -016): counts the built game's settled conditions
/// ([`SETTLED_CONDITIONS`]): a goal or a loss the build dropped, the standard flag, the victory's
/// artifact against every draw of the build, each settled hero's record; since E10 T10a2b the
/// first player's view of them.
fn built_conditions(
    setup: &GameSetup,
    (game, rules): (&GameState, &GameRuleset),
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let mut add = |what| *counts.entry(what).or_default() += 1;
    let mut heroes = Vec::new();
    match (setup.victory, game.victory()) {
        (Victory::Standard, Victory::Standard) => {}
        (Victory::Special { .. }, Victory::Standard) => add(SETTLED_DROPPED),
        (
            Victory::Special { goal, .. },
            Victory::Special {
                goal: settled,
                standard_also,
                ..
            },
        ) if goal == settled => {
            add(SETTLED_SPECIAL);
            if standard_also {
                add(SETTLED_STANDARD_ALSO);
            }
            match goal {
                Goal::Artifact(artifact) | Goal::Transport { artifact, .. } => {
                    let drawn = game.adventure().map().objects().iter().any(|object| {
                        object.resolved.stock().contains(&artifact)
                            || match &object.resolved {
                                h3_adventure::Resolved::Artifact(a) => *a == artifact,
                                h3_adventure::Resolved::Bank { artifacts, .. } => {
                                    artifacts.contains(&artifact)
                                }
                                _ => false,
                            }
                    });
                    if drawn {
                        return Err(format!("the victory's artifact {artifact:?} drawn"));
                    }
                    add(SETTLED_ARTIFACT_KEPT_OUT);
                }
                Goal::Hero(hero) => heroes.extend(hero),
                _ => {}
            }
        }
        other => return Err(format!("the victory settled as {other:?}")),
    }
    match (setup.loss, game.loss()) {
        (Loss::Standard, Loss::Standard) => {}
        (_, Loss::Standard) => add(SETTLED_DROPPED),
        (loss, settled) if loss == settled => {
            add(SETTLED_LOSSES);
            if let Loss::Hero(hero) = loss {
                heroes.extend(hero);
            }
        }
        other => return Err(format!("the loss settled as {other:?}")),
    }
    let mut types = Vec::new();
    for hero in heroes {
        let placed = setup.heroes.get(hero.index()).ok_or("no placed hero")?;
        let record = game.heroes().get(hero.index()).ok_or("no record")?;
        if placed.hero_type.is_some_and(|ty| ty != record.hero_type) {
            return Err(format!(
                "hero {hero:?}'s record is no {:?}",
                placed.hero_type
            ));
        }
        add(SETTLED_HEROES);
        types.push(Some(record.hero_type));
    }
    // E10 T10a2b: the view (GAM-VIC-001; increment 2's design note §25): the kinds as settled,
    // each hero by its record's type.
    let seen = h3_game::observe(game, rules, Viewer::Player(PlayerId::new(0))).conditions;
    let kinds = (
        matches!(seen.victory, VictoryView::Standard),
        matches!(seen.loss, LossView::Standard),
    );
    if kinds
        != (
            game.victory() == Victory::Standard,
            game.loss() == Loss::Standard,
        )
    {
        return Err(format!("the view {seen:?}"));
    }
    let viewed: Vec<_> = [
        match seen.victory {
            VictoryView::Special {
                goal: GoalView::Hero(hero_type),
                ..
            } => Some(hero_type),
            _ => None,
        },
        match seen.loss {
            LossView::Hero(hero_type) => Some(hero_type),
            _ => None,
        },
    ]
    .into_iter()
    .flatten()
    .collect();
    if viewed != types {
        return Err(format!(
            "the view's heroes {viewed:?}, the records' {types:?}"
        ));
    }
    for _ in &viewed {
        add(VIEWED_HEROES);
    }
    Ok(())
}

/// The maps that define teams and those that do not, as survey `E10-teams.md` §1 counts them
/// (E10 T7; increment 1's exit criterion 1): 51 and 109 of the 160.
const SURVEY_TEAMS: [(&str, usize); 2] = [(MAPS_WITH_TEAMS, 51), (MAPS_WITHOUT_TEAMS, 109)];

const MAPS_WITH_TEAMS: &str = "maps with teams, imported with them";
const MAPS_WITHOUT_TEAMS: &str = "maps without teams, each colour its own";

/// E10 T7 (GAM-TEM-001; increment 1's exit criterion 1): each player of the import's setup on the
/// map's team for its colour, else on its own index's; the built game's teams those, and two
/// players allied exactly when they share one. Counts the map by whether it defines teams
/// ([`SURVEY_TEAMS`]).
fn built_teams(
    map: &RawMap,
    setup: &GameSetup,
    game: &GameState,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let what = if map.teams.is_some() {
        MAPS_WITH_TEAMS
    } else {
        MAPS_WITHOUT_TEAMS
    };
    *counts.entry(what).or_default() += 1;
    let players: Vec<(PlayerId, &PlayerSetup)> =
        (0u8..).map(PlayerId::new).zip(&setup.players).collect();
    for &(id, player) in &players {
        let wanted = map.teams.as_ref().map_or(id.index(), |teams| {
            usize::from(teams.of_player[usize::from(player.colour)])
        });
        if usize::from(player.team) != wanted || game.team(id) != Some(player.team) {
            return Err(format!(
                "colour {} on team {} (the game's {:?}), the map's {wanted}",
                player.colour,
                player.team,
                game.team(id)
            ));
        }
        for &(other, theirs) in &players {
            if game.adventure().allied(id, other) != (player.team == theirs.team) {
                return Err(format!(
                    "colours {} and {}' alliance",
                    player.colour, theirs.colour
                ));
            }
        }
    }
    Ok(())
}

/// The heroes the shipped maps give a patrol (GAM-HER-007, E12 T40): 17 owned heroes on 10 maps, 6
/// of them of radius 0, and one prisoner (E12's increment 4 design note §60 counts 16 on 9: E12
/// T36b's census left the one `.tut` map out).
const SURVEY_PATROLS: [(&str, usize); 4] = [
    (PATROLS, 17),
    (PATROLS_STILL, 6),
    (PATROL_MAPS, 10),
    (PATROLS_HELD, 1),
];

const PATROLS: &str = "patrols: placed heroes with one, their colours the computer's alone";
const PATROLS_STILL: &str = "patrols: placed heroes of radius 0";
const PATROL_MAPS: &str = "patrols: maps with a placed hero with one";
const PATROLS_HELD: &str = "patrols: prisoners with one";

/// E12 T40 (GAM-HER-007): each hero's and prisoner's body's patrol kept by the built game: its
/// radius around the tile the hero stands on, none for `0xFF`; none but a computer-only colour's
/// (a prisoner's aside). Counts them ([`SURVEY_PATROLS`]).
fn built_patrols(
    raw: &RawMap,
    setup: &GameSetup,
    game: &GameState,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    let bodies = |classes: &'static [u32]| {
        raw.objects
            .iter()
            .filter(|object| class_of(raw, object).is_some_and(|class| classes.contains(&class)))
            .filter_map(|object| match &object.body {
                Body::Hero(body) => Some(body.patrol),
                _ => None,
            })
    };
    if bodies(&HERO_CLASSES).count() != setup.heroes.len() {
        return Err("a hero's body is no hero of the setup's".into());
    }
    let kept = |hero| game.adventure().patrol(hero);
    let mut patrolling = 0;
    for (index, (radius, hero)) in bodies(&HERO_CLASSES).zip(&setup.heroes).enumerate() {
        let id = HeroId::new(u16::try_from(index).unwrap_or(u16::MAX));
        let at = game.adventure().hero(id).map(|hero| hero.pos);
        let wanted = (radius != NO_PATROL).then_some(Some(radius));
        if kept(id).map(|p| (at == Some(p.centre)).then_some(p.radius)) != wanted {
            return Err(format!("{id:?}: {:?}, its byte {radius}", kept(id)));
        }
        if radius != NO_PATROL {
            if setup.players[hero.owner.index()].human {
                return Err(format!("{id:?} patrols for a colour a human may play"));
            }
            patrolling += 1;
            add(PATROLS_STILL, usize::from(radius == 0));
        }
    }
    add(PATROLS, patrolling);
    add(PATROL_MAPS, usize::from(patrolling > 0));
    for (index, radius) in bodies(&[PRISON_CLASS]).enumerate() {
        let held = kept(setup.prisoner_hero(index)).map(|p| p.radius);
        if held != (radius != NO_PATROL).then_some(radius) {
            return Err(format!("prisoner {index}: {held:?}, its byte {radius}"));
        }
        add(PATROLS_HELD, usize::from(held.is_some()));
    }
    Ok(())
}

/// E09 T7b2b: the main towns' heroes of a game that builds (TWN-SET-009), the heroes after the
/// setup's: by a human player's pick or drawn, those whose type starts with a spell book in a
/// main town with a Mage Guild built (the original teaches them the guild's spells at the start,
/// `TWN-STUB-6`), and those on a map of 36 tiles a side.
fn built_heroes(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    size: u32,
    counts: &mut BTreeMap<&'static str, usize>,
) {
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    let generated = game.heroes().iter().skip(setup.heroes.len());
    for (details, index) in generated.zip(setup.heroes.len()..) {
        let id = HeroId::new(u16::try_from(index).unwrap_or(u16::MAX));
        let Some(owner) = game.adventure().hero(id).map(|hero| hero.owner) else {
            continue;
        };
        let player = &setup.players[owner.index()];
        add("E09 built: main towns' heroes", 1);
        let picked = player.human && player.start.pick == Some(details.hero_type);
        add(
            "E09 built: main towns' heroes by a human pick",
            usize::from(picked),
        );
        add("E09 built: main towns' heroes drawn", usize::from(!picked));
        add(
            "E09 built: main towns' heroes on a map of 36 tiles a side",
            usize::from(size == 36),
        );
        let book = rules
            .core()
            .hero_type(details.hero_type)
            .is_some_and(|ty| ty.spell_book);
        let guild = player.start.main_town.and_then(|main| {
            let town = game.towns().get(main.town)?;
            let record = rules.towns().town(town.faction())?;
            Some(
                town.built()
                    .iter()
                    .filter_map(|b| record.building(b))
                    .any(|b| b.key.starts_with("mage_guild")),
            )
        });
        add(
            "E09 built: main towns' heroes with a spell book in a town with a Mage Guild",
            usize::from(book && guild == Some(true)),
        );
    }
}

/// The name of a setup's check of the towns and the starts that refuses a map (E09 T7a2), or of
/// the random heroes' draw (E09 T7b1), if `error` is one.
const fn checked(error: GameSetupError) -> Option<&'static str> {
    match error {
        GameSetupError::TownFaction(_) => Some("TownFaction (TWN-SET-002)"),
        GameSetupError::TownAlignment(_) => Some("TownAlignment (TWN-SET-002)"),
        GameSetupError::Choice(_) => Some("Choice (TWN-SET-001)"),
        GameSetupError::MainTown(_) => Some("MainTown (TWN-SET-001)"),
        GameSetupError::Pick(_) => Some("Pick (TWN-SET-006)"),
        GameSetupError::PickTaken(_) => Some("PickTaken (TWN-SET-006)"),
        GameSetupError::RandomHeroOwner(_) => Some("RandomHeroOwner (TWN-SET-008)"),
        GameSetupError::NoFreeHero(_) => Some("NoFreeHero (TWN-SET-007)"),
        _ => None,
    }
}

/// The factions' labels in the original packs' order (Castle 0 to Conflux 8).
const FACTIONS: [&str; 9] = [
    "E09 towns: class 98 castle",
    "E09 towns: class 98 rampart",
    "E09 towns: class 98 tower",
    "E09 towns: class 98 inferno",
    "E09 towns: class 98 necropolis",
    "E09 towns: class 98 dungeon",
    "E09 towns: class 98 stronghold",
    "E09 towns: class 98 fortress",
    "E09 towns: class 98 conflux",
];

/// E09 T7a1's census of a map that imports (`docs/formats/h3m.md`, "Import"): its towns by kind,
/// faction and alignment, their custom building sets (with a horde built, a Shipyard built and
/// that Shipyard without water on either tile two rows below the entrance and one column aside,
/// by the terrain alone: TWN-SET-011's case, the built game's census in [`built_town_water`]),
/// custom garrisons (with random stacks), names and events; the players'
/// starts (main towns, those generating a hero, the random-hero flag, the choices, an RoE map's
/// players with all eight bits); the random heroes (with a custom experience), the placed heroes
/// on a town's entrance (moved there, TWN-SET-010: no map places one there itself, survey §1.4)
/// and the pool's inputs.
fn towns(
    map: &RawMap,
    setup: &GameSetup,
    rules: &GameRuleset,
    counts: &mut BTreeMap<&'static str, usize>,
) {
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    let records = rules.towns();
    let hordes = |faction: h3_content::FactionId| {
        records.town(faction).map_or(Vec::new(), |record| {
            record
                .buildings
                .iter()
                .filter_map(|b| b.forbidden_with)
                .filter_map(|horde| record.building(horde).and_then(|b| b.slot))
                .collect::<Vec<u8>>()
        })
    };
    let shipyard = |faction: h3_content::FactionId| {
        records.town(faction).and_then(|record| {
            record
                .buildings
                .iter()
                .find(|b| b.key == "shipyard")
                .and_then(|b| b.slot)
        })
    };
    let factions: Vec<_> = (0..rules.core().factions().len())
        .filter_map(h3_content::FactionId::from_index)
        .collect();
    let side = setup.map.width;
    let water = |x: u16, y: u16, level: u8| {
        let index = (usize::from(level) * usize::from(side) + usize::from(y)) * usize::from(side)
            + usize::from(x);
        x < side
            && y < side
            && setup.map.tiles.get(index).is_some_and(|tile| {
                matches!(
                    rules.adventure().passage(tile.terrain),
                    Some(h3_adventure::Passage::Water(_))
                )
            })
    };
    // The towns' entrances: the anchor less two columns (survey finding 3).
    let entrances: Vec<(u16, u16, u8)> = map
        .objects
        .iter()
        .filter(|o| matches!(o.body, Body::Town(_)))
        .map(|o| {
            (
                u16::from(o.pos.x).saturating_sub(2),
                u16::from(o.pos.y),
                o.pos.z,
            )
        })
        .collect();
    // The towns' owners at the start (E09 T7b2a: a random town takes its owner's faction).
    let owners: Vec<_> = setup
        .map
        .objects
        .iter()
        .filter(|object| {
            object
                .object_type
                .and_then(|id| rules.adventure().object_type(id))
                .is_some_and(|ty| matches!(ty.kind, ObjectKind::Town { .. }))
        })
        .map(|object| object.owner)
        .collect();
    add("E09 maps that import", 1);
    for ((town, &(x, y, level)), owner) in setup.towns.iter().zip(&entrances).zip(&owners) {
        let candidates = match town.faction {
            TownFaction::Fixed(faction) => {
                add(
                    FACTIONS
                        .get(faction.index())
                        .copied()
                        .unwrap_or("E09 towns: class 98 other"),
                    1,
                );
                vec![faction]
            }
            TownFaction::Random { alignment } => {
                add(
                    if alignment.is_some() {
                        "E09 towns: class 77 aligned to a colour"
                    } else {
                        "E09 towns: class 77 without an alignment"
                    },
                    1,
                );
                add(
                    "E09 towns: class 77 without an alignment, owned at the start",
                    usize::from(alignment.is_none() && owner.is_some()),
                );
                factions.clone()
            }
        };
        if let BuildingsSetup::Custom { built, .. } = town.buildings {
            add("E09 towns: a custom building set", 1);
            let horde = candidates
                .iter()
                .any(|&f| hordes(f).iter().any(|&slot| built.contains(slot)));
            add(
                "E09 towns: a custom set with a horde built",
                usize::from(horde),
            );
            let yard = candidates
                .iter()
                .any(|&f| shipyard(f).is_some_and(|slot| built.contains(slot)));
            add(
                "E09 towns: a custom set with a Shipyard built",
                usize::from(yard),
            );
            // E09 T7b2a: a building that reveals at the start (TWN-CAP-001), the Grail's every
            // tile.
            let reveals = |grail: bool| {
                candidates.iter().any(|&f| {
                    records.town(f).is_some_and(|record| {
                        record.buildings.iter().any(|b| {
                            b.roles.reveal.is_some()
                                && b.roles.grail == grail
                                && b.slot.is_some_and(|slot| built.contains(slot))
                        })
                    })
                })
            };
            add(
                "E09 towns: a custom set with a building revealing a radius built",
                usize::from(reveals(false)),
            );
            add(
                "E09 towns: a custom set with a building revealing every tile built",
                usize::from(reveals(true)),
            );
            let wet = water(x.wrapping_sub(1), y + 2, level) || water(x + 1, y + 2, level);
            add(
                "E09 towns: a built Shipyard without water by the terrain (TWN-SET-011)",
                usize::from(yard && !wet),
            );
        }
        if let Some(garrison) = &town.garrison {
            add("E09 towns: a custom garrison", 1);
            let random = garrison
                .iter()
                .any(|s| matches!(s.creature, GarrisonCreature::Random { .. }));
            add(
                "E09 towns: a custom garrison with a random stack",
                usize::from(random),
            );
            add(
                "E09 towns: a custom garrison, empty",
                usize::from(garrison.is_empty()),
            );
        }
        add("E09 towns: named", usize::from(town.name.is_some()));
        add(
            "E09 towns: with events",
            usize::from(!town.events.is_empty()),
        );
    }
    for player in &setup.players {
        let start = &player.start;
        add("E09 players", 1);
        add(
            "E09 players: a main town",
            usize::from(start.main_town.is_some()),
        );
        add(
            "E09 players: a main town generating a hero",
            usize::from(start.main_town.is_some_and(|t| t.generates_hero)),
        );
        add(
            "E09 players: the random-hero flag",
            usize::from(start.random_hero),
        );
        add(
            match start.choice {
                Some(FactionChoice::Fixed(_)) => "E09 players: choice Fixed",
                Some(FactionChoice::Random) if start.factions.is_empty() => {
                    "E09 players: choice Random, no faction"
                }
                Some(FactionChoice::Random) => "E09 players: choice Random",
                None => "E09 players: no choice",
            },
            1,
        );
        let eight = map.header.version == Version::RoE
            && map.players[usize::from(player.colour)]
                .details
                .as_ref()
                .is_some_and(|d| d.allowed_towns & 0xFF == 0xFF);
        add(
            "E09 players: RoE format, all eight factions",
            usize::from(eight),
        );
    }
    for hero in &setup.heroes {
        let random = hero.hero_type.is_none();
        add("E09 heroes: random", usize::from(random));
        add(
            "E09 heroes: random, custom experience",
            usize::from(random && hero.details.experience.is_some()),
        );
        let (x, y, level) = (hero.pos.x, hero.pos.y, hero.pos.level);
        add(
            "E09 heroes: on a town's entrance (TWN-SET-010)",
            usize::from(entrances.contains(&(x, y, level))),
        );
    }
    let allowed = setup.allowed_heroes.len();
    add(
        match allowed {
            156 => "E09 pool: maps allowing 156 heroes",
            144..=155 => "E09 pool: maps allowing 144 to 155",
            128..=143 => "E09 pool: maps allowing 128 to 143",
            _ => "E09 pool: maps allowing fewer than 128",
        },
        1,
    );
    add(
        "E09 pool: maps with hero masks",
        usize::from(!setup.hero_masks.is_empty()),
    );
    add("E09 pool: hero masks", setup.hero_masks.len());
    add("E09 pool: prisoners", setup.prisoners.len());
}

/// The Tutorial's hero's day's points at the start (E08 T42, increment 5's exit criterion 1;
/// survey `E08-hero-movement.md` §5): red's hero, the map's first, has Expert Logistics and wears
/// Boots of Speed and Equestrian's Gloves, so its army's entry of the land table grows by 30 % and
/// 900 points (HER-ADV-003, ADV-MOV-001; 2 928 from its speed-4 army's 1 560), printed and checked.
fn tutorial(game: &GameState, rules: &GameRuleset) -> Result<(), String> {
    let Some(hero) = game.adventure().heroes().first() else {
        return Err("Tutorial.tut: no placed hero".to_owned());
    };
    let details = game
        .hero(hero.id)
        .ok_or("Tutorial.tut: the hero's details")?;
    let entry = land_table_points(rules.core(), rules.adventure(), Some(details), &hero.army);
    let expected = entry * 13 / 10 + 900;
    println!(
        "  Tutorial.tut's hero: {} day's points (its army's entry {entry} × 1.3 + 900)",
        hero.movement
    );
    if hero.movement == expected {
        Ok(())
    } else {
        Err(format!(
            "Tutorial.tut: the hero's day's points {} are not {expected}",
            hero.movement
        ))
    }
}

/// Counts the monsters' data the import reads or refuses and the special grounds (E08 T20a2a):
/// treasures with a resource below 0 (the import leaves such an amount out), dispositions
/// beyond savage, treasures with an artifact; grounds, those whose picture the import's table
/// lacks (they lie on one tile), and tiles two or more grounds lie on; (E08 T21a) the guarded
/// piles the import keeps, those whose guards ask first, and the piles with a guards record the
/// import reads as plain (no stack) or leaves unguarded (a random stack); since E08 T61b the
/// guarded objects by kind (T61a gave guards to artifacts, scrolls, boxes and events) and the
/// scenario's banned spells and artifacts (GAM-SET-003).
fn census(
    map: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    counts: &mut BTreeMap<&'static str, usize>,
) {
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    // E08 T61b: the banned spells and artifacts, and bits past the original's codes (the
    // import's tables: 70 hero spells before the abilities, 141 artifacts).
    let set = |bits: &Bits, from: usize| {
        (from..bits.bytes().len() * 8)
            .filter(|&code| bits.get(code))
            .count()
    };
    add(
        "maps banning spells",
        usize::from(set(&map.banned_spells, 0) > 0),
    );
    add("banned spells", set(&map.banned_spells, 0));
    add(
        "banned spells past the 70 hero spells",
        set(&map.banned_spells, 70),
    );
    add(
        "maps banning artifacts",
        usize::from(set(&map.banned_artifacts, 0) > 0),
    );
    add("banned artifacts", set(&map.banned_artifacts, 0));
    add(
        "banned artifacts past the 141 codes",
        set(&map.banned_artifacts, 141),
    );
    // E08 T29: the scenario's level limit and banned skills (survey E08-progression.md §6.2,
    // §6.3: none has a limit, 19 SoD maps ban skills, none past the 28 skills' codes).
    add(
        "maps with a level limit",
        usize::from(map.header.level_limit > 0),
    );
    let banned = map.banned_skills.bytes().iter().any(|&b| b != 0);
    add("maps banning skills", usize::from(banned));
    let past = (28..map.banned_skills.bytes().len() * 8).any(|code| map.banned_skills.get(code));
    add("maps banning a skill past the 28 codes", usize::from(past));
    for object in &map.objects {
        if let Body::Monster(m) = &object.body {
            add("monsters", 1);
            add(
                "monsters of a disposition beyond savage",
                usize::from(m.disposition > 4),
            );
            if let Some(t) = &m.treasure {
                add("monsters with a treasure", 1);
                add(
                    "monsters with a resource below 0 in their treasure",
                    usize::from(t.resources.iter().any(|&r| r < 0)),
                );
                add(
                    "monsters with an artifact in their treasure",
                    usize::from(t.artifact.is_some()),
                );
            }
        }
    }
    let records = map.objects.iter().filter(
        |o| matches!(&o.body, Body::Resource { message: Some(m), .. } if m.guards.is_some()),
    );
    add("piles with a guards record", records.count());
    for object in &setup.objects {
        let Some(guards) = &object.guards else {
            continue;
        };
        let kind = object
            .object_type
            .and_then(|id| rules.adventure().object_type(id))
            .map(|ty| &ty.kind);
        let (all, ask, two) = match kind {
            Some(ObjectKind::Pickup(_)) => (
                "guarded piles",
                "guarded piles that ask first",
                "guarded piles with two or more stacks",
            ),
            Some(ObjectKind::Artifact { .. }) => (
                "guarded artifacts",
                "guarded artifacts that ask first",
                "guarded artifacts with two or more stacks",
            ),
            Some(ObjectKind::Scroll) => (
                "guarded scrolls",
                "guarded scrolls that ask first",
                "guarded scrolls with two or more stacks",
            ),
            Some(ObjectKind::PandoraBox) => (
                "guarded boxes",
                "guarded boxes that ask first",
                "guarded boxes with two or more stacks",
            ),
            _ => (
                "guarded events",
                "guarded events that ask first",
                "guarded events with two or more stacks",
            ),
        };
        add(all, 1);
        add(ask, usize::from(guards.question));
        add(two, usize::from(guards.army.len() > 1));
    }
    events(setup, rules, &mut add);
    sea(setup, rules, &mut add);
    economy(map, setup, rules, &mut add);
    dwellings(map, setup, rules, &mut add);
    let mut lying = BTreeMap::<(u16, u16, u8), usize>::new();
    let ground = |object: &&h3_adventure::ObjectSetup| {
        matches!(
            object
                .object_type
                .and_then(|ty| rules.adventure().object_type(ty))
                .map(|ty| &ty.kind),
            Some(ObjectKind::Ground { .. })
        )
    };
    for object in setup.objects.iter().filter(ground) {
        add("special grounds", 1);
        add(
            "special grounds of a picture the import lacks",
            usize::from(object.drawn.bits() == 1),
        );
        for (column, row) in object.drawn.offsets() {
            if let (Some(x), Some(y)) = (
                object.anchor.x.checked_sub(u16::from(column)),
                object.anchor.y.checked_sub(u16::from(row)),
            ) {
                *lying.entry((x, y, object.anchor.level)).or_default() += 1;
            }
        }
    }
    add(
        "tiles two or more special grounds lie on",
        lying.values().filter(|&&n| n > 1).count(),
    );
}

/// Counts the teleporters (E08 T103b; ADV-TEL-001, ADV-OBJ-002, increment 11's design note §3 and
/// §4) into the census. Checked (an error fails the map): each object of classes 43 to 45, 103 and
/// 111 imports as its class and subclass's type, a monolith of its class's way (43 an entrance, 44
/// an exit, 45 two-way) with its subclass as the channel, 103 the Subterranean Gate, 111 the
/// Whirlpool. Returns the map's objects by class (E08 T106c: each class's most on one map, and the
/// maps by their Whirlpools in the census).
fn teleporters(
    raw: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    census: &mut Teleporters,
) -> Result<BTreeMap<u32, usize>, String> {
    let mut classes = BTreeMap::<u32, usize>::new();
    for ((placed, class), object) in placed(raw).zip(&setup.objects) {
        let way = match class {
            43 => Some(MonolithWay::Entrance),
            44 => Some(MonolithWay::Exit),
            45 => Some(MonolithWay::TwoWay),
            103 | 111 => None,
            _ => continue,
        };
        let subclass = usize::try_from(placed.template)
            .ok()
            .and_then(|i| raw.templates.get(i))
            .map_or(u32::MAX, |t| t.subclass);
        let kind = object
            .object_type
            .and_then(|id| rules.adventure().object_type(id))
            .map(|ty| &ty.kind);
        let typed = match kind {
            Some(ObjectKind::Monolith { channel, way: w }) => {
                way == Some(*w) && u32::from(*channel) == subclass
            }
            Some(ObjectKind::SubterraneanGate) => class == 103,
            Some(ObjectKind::Whirlpool { .. }) => class == 111,
            _ => false,
        };
        if !typed {
            return Err(format!(
                "a teleporter of class {class} subclass {subclass} at {:?} imports as {kind:?}",
                object.anchor
            ));
        }
        census.0.entry((class, subclass)).or_default()[usize::from(object.anchor.level > 0)] += 1;
        *classes.entry(class).or_default() += 1;
    }
    for &class in classes.keys() {
        *census.1.entry(class).or_default() += 1;
    }
    if let Some(&whirlpools) = classes.get(&111) {
        *census.2.entry(whirlpools).or_default() += 1;
    }
    Ok(classes)
}

/// Counts increment 12's objects (E08 T113b; ADV-GAR-001, ADV-BON-001, increment 12's design note
/// §4) into the census. Checked (an error fails the map): each object of classes 33 and 219
/// imports as its class and subclass's garrison (anti-magic for subclass 1, 219's the AB pack's
/// vertical ones) holding its troops and removable flag, an owned one its owner; each of the
/// fifteen bonus classes as its type, holding nothing.
fn increment_12(
    raw: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    census: &mut Increment12,
) -> Result<(), String> {
    let part = rules.adventure();
    let mut classes = BTreeMap::<(u32, u32), usize>::new();
    for ((placed, class), object) in placed(raw).zip(&setup.objects) {
        let bonus = SURVEY_BONUSES.iter().find(|b| b.0 == class);
        if !matches!(class, 33 | 219) && bonus.is_none() {
            continue;
        }
        let subclass = usize::try_from(placed.template)
            .ok()
            .and_then(|i| raw.templates.get(i))
            .map_or(u32::MAX, |t| t.subclass);
        let ty = object.object_type.and_then(|id| part.object_type(id));
        let key = ty.map_or("", |ty| ty.key.as_str());
        let expected = match (class, subclass, bonus) {
            (33, 0, _) => "base:garrison",
            (33, 1, _) => "base:anti_magic_garrison",
            (219, 0, _) => "ab:garrison_vertical",
            (219, 1, _) => "ab:anti_magic_garrison_vertical",
            (_, 0, Some(bonus)) => bonus.1,
            _ => "",
        };
        let fits = match (ty.map(|ty| &ty.kind), &object.holds) {
            (Some(ObjectKind::Garrison { anti_magic }), Holds::Garrison { .. }) => {
                *anti_magic == (subclass == 1)
            }
            (Some(_), Holds::Nothing) => bonus.is_some() && object.owner.is_none(),
            _ => false,
        };
        if key != expected || !fits {
            return Err(format!(
                "an object of class {class} subclass {subclass} at {:?} imports as {key:?} \
                 holding {:?}",
                object.anchor, object.holds
            ));
        }
        let level = usize::from(object.anchor.level > 0);
        census.0.entry((class, subclass)).or_default()[level] += 1;
        *classes.entry((class, subclass)).or_default() += 1;
        if let Holds::Garrison { army, removable } = &object.holds {
            let owner = if object.owner.is_some() {
                "owned"
            } else {
                "neutral"
            };
            let mut add = |what: &str| {
                let key = match (owner, what) {
                    ("owned", "empty") => "owned garrisons empty",
                    ("owned", "armed") => "owned garrisons armed",
                    ("owned", _) => "owned garrisons not removable",
                    (_, "empty") => "neutral garrisons empty",
                    (_, "armed") => "neutral garrisons armed",
                    _ => "neutral garrisons not removable",
                };
                *census.2.entry(key).or_default() += 1;
            };
            add(if army.is_empty() { "empty" } else { "armed" });
            if !removable {
                add("fixed");
            }
            let owned = usize::from(object.owner.is_some());
            *census.2.entry(GARRISON_OWNERS[owned]).or_default() += 1;
            let largest = army.iter().map(|s| s.count).max().unwrap_or(0);
            let peak = census.2.entry(LARGEST_GARRISON_STACK).or_default();
            *peak = (*peak).max(usize::try_from(largest).unwrap_or(usize::MAX));
            let by = match (class, subclass, owned) {
                (33, 0, 0) => "neutral 33.0",
                (33, 0, _) => "owned 33.0",
                (33, _, 0) => "neutral 33.1",
                (33, _, _) => "owned 33.1",
                (_, 0, 0) => "neutral 219.0",
                (_, 0, _) => "owned 219.0",
                (_, _, 0) => "neutral 219.1",
                _ => "owned 219.1",
            };
            *census.2.entry(by).or_default() += 1;
        }
    }
    let mut most = BTreeMap::<u32, usize>::new();
    for (&(class, subclass), &n) in &classes {
        *census.1.entry((class, subclass)).or_default() += 1;
        *most.entry(class).or_default() += n;
    }
    for (&class, &n) in &most {
        let peak = census.3.entry(class).or_default();
        *peak = (*peak).max(n);
    }
    if classes.keys().any(|&(class, _)| matches!(class, 33 | 219)) {
        *census.1.entry((0, 0)).or_default() += 1;
    }
    if classes.keys().any(|&(class, _)| !matches!(class, 33 | 219)) {
        *census.1.entry((0, 1)).or_default() += 1;
    }
    Ok(())
}

/// The census's keys of the garrisons by owner, neutral then owned ([`increment_12`]).
const GARRISON_OWNERS: [&str; 2] = ["neutral garrisons", "owned garrisons"];
/// The census's key of the largest garrison stack ([`increment_12`]).
const LARGEST_GARRISON_STACK: &str = "largest garrison stack";

/// Increment 12's census against the survey's (§1; E08 T113b): the garrisons by class, subclass,
/// owner and level, their maps, armies and flags; the bonus visitables by class and level, their
/// maps and each class's most on one map. Prints each difference and the census; returns how many
/// differences there are.
fn increment_12_differences(census: &Increment12) -> usize {
    let mut differences = 0;
    let mut differ = |what: &str, found: usize, survey: usize| {
        if found != survey {
            println!("h3-map: the census's {what} ({found}) is not the survey's ({survey})");
            differences += 1;
        }
    };
    let get = |key: &str| census.2.get(key).copied().unwrap_or(0);
    for ((class, subclass), [neutral, owned], maps) in SURVEY_GARRISONS {
        let both = census.0.get(&(class, subclass)).copied().unwrap_or([0; 2]);
        let what = format!("{class}.{subclass}");
        differ(
            &format!("{what} garrisons"),
            both[0] + both[1],
            neutral + owned,
        );
        differ(
            &format!("neutral {what} garrisons"),
            get(&format!("neutral {what}")),
            neutral,
        );
        differ(
            &format!("owned {what} garrisons"),
            get(&format!("owned {what}")),
            owned,
        );
        let found = census.1.get(&(class, subclass)).copied().unwrap_or(0);
        differ(&format!("maps with {what} garrisons"), found, maps);
    }
    for (class, underground) in SURVEY_GARRISONS_UNDERGROUND {
        let found = census
            .0
            .range((class, 0)..=(class, u32::MAX))
            .map(|(_, n)| n[1])
            .sum();
        differ(&format!("class {class} underground"), found, underground);
    }
    for (what, n) in SURVEY_GARRISON_COUNTS {
        differ(what, get(what), n);
    }
    differ(
        LARGEST_GARRISON_STACK,
        get(LARGEST_GARRISON_STACK),
        SURVEY_LARGEST_GARRISON_STACK,
    );
    for (class, most) in SURVEY_GARRISONS_MOST {
        let found = census.3.get(&class).copied().unwrap_or(0);
        differ(&format!("most of class {class} on one map"), found, most);
    }
    for (class, key, levels, maps, most) in SURVEY_BONUSES {
        let found = census.0.get(&(class, 0)).copied().unwrap_or([0; 2]);
        differ(&format!("{key} on the surface"), found[0], levels[0]);
        differ(&format!("{key} underground"), found[1], levels[1]);
        let on = census.1.get(&(class, 0)).copied().unwrap_or(0);
        differ(&format!("maps with {key}"), on, maps);
        let peak = census.3.get(&class).copied().unwrap_or(0);
        differ(&format!("most {key} on one map"), peak, most);
    }
    let maps = |key| census.1.get(&key).copied().unwrap_or(0);
    differ(
        "maps with a garrison",
        maps((0, 0)),
        SURVEY_INCREMENT_12_MAPS.0,
    );
    differ(
        "maps with a bonus visitable",
        maps((0, 1)),
        SURVEY_INCREMENT_12_MAPS.1,
    );
    let objects = |garrisons: bool| -> usize {
        census
            .0
            .iter()
            .filter(|((class, _), _)| matches!(class, 33 | 219) == garrisons)
            .map(|(_, n)| n[0] + n[1])
            .sum()
    };
    println!(
        "  increment 12 (checked): {} garrisons on {} maps, {} bonus visitables on {} maps; \
         garrisons {} neutral, {} owned, largest stack {}",
        objects(true),
        maps((0, 0)),
        objects(false),
        maps((0, 1)),
        get(GARRISON_OWNERS[0]),
        get(GARRISON_OWNERS[1]),
        get(LARGEST_GARRISON_STACK),
    );
    differences
}

/// Counts increment 13's creature banks (E08 T123b; increment 13's design note §3, survey
/// `E08-banks.md` §1), each checked to import as its class and subclass's type (class 16 by
/// subclass, 85, 24, 84 and 25 at subclass 0), a bank with one entrance, nothing held and no
/// owner; an error names the first that does not.
fn increment_13(
    raw: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    census: &mut Increment13,
) -> Result<(), String> {
    let part = rules.adventure();
    let version = match raw.header.version {
        Version::RoE => 0,
        Version::Ab => 1,
        Version::Sod => 2,
    };
    let water = |x: u16, y: u16, level: u8| {
        let index = (usize::from(level) * usize::from(setup.height) + usize::from(y))
            * usize::from(setup.width)
            + usize::from(x);
        x < setup.width
            && y < setup.height
            && setup.tiles.get(index).is_some_and(|t| {
                matches!(
                    part.passage(t.terrain),
                    Some(h3_adventure::Passage::Water(_))
                )
            })
    };
    let land =
        |x: u16, y: u16, level: u8| x < setup.width && y < setup.height && !water(x, y, level);
    let mut kinds = BTreeSet::<(u32, u32)>::new();
    let mut banks = 0;
    for ((placed, class), object) in placed(raw).zip(&setup.objects) {
        if !matches!(class, 16 | 24 | 25 | 84 | 85) {
            continue;
        }
        let subclass = usize::try_from(placed.template)
            .ok()
            .and_then(|i| raw.templates.get(i))
            .map_or(u32::MAX, |t| t.subclass);
        let ty = object.object_type.and_then(|id| part.object_type(id));
        let key = ty.map_or("", |ty| ty.key.as_str());
        let expected = SURVEY_BANKS
            .iter()
            .find(|b| b.0 == (class, subclass))
            .map(|b| b.1);
        let entrances: Vec<_> = object.visitable.offsets().collect();
        let fits = ty.is_some_and(|ty| matches!(ty.kind, ObjectKind::Bank(_)))
            && object.holds == Holds::Nothing
            && object.owner.is_none()
            && entrances.len() == 1;
        if key.strip_prefix("base:") != expected || !fits {
            return Err(format!(
                "an object of class {class} subclass {subclass} at {:?} imports as {key:?} \
                 holding {:?}",
                object.anchor, object.holds
            ));
        }
        let (column, row) = entrances[0];
        let a = object.anchor;
        let (x, y) = (a.x - u16::from(column), a.y - u16::from(row));
        let counts = census.0.entry((class, subclass)).or_default();
        counts[version] += 1;
        counts[3] += usize::from(a.level > 0);
        if water(x, y, a.level) {
            counts[4] += 1;
            let beside = (-1i32..=1).any(|dy| {
                (-1i32..=1).any(|dx| {
                    let nx = u16::try_from(i32::from(x) + dx).ok();
                    let ny = u16::try_from(i32::from(y) + dy).ok();
                    matches!((nx, ny), (Some(nx), Some(ny)) if land(nx, ny, a.level))
                })
            });
            counts[5] += usize::from(beside);
        }
        kinds.insert((class, subclass));
        banks += 1;
    }
    for kind in &kinds {
        census.0.entry(*kind).or_default()[6] += 1;
    }
    census.1[0] += usize::from(banks > 0);
    census.1[1] += usize::from(kinds.iter().any(|&(class, _)| class == 16));
    census.1[2] = census.1[2].max(banks);
    Ok(())
}

/// Increment 13's census against the survey's (§1; E08 T123b): the banks by class and subclass,
/// version, level and entrance, their maps, and the most on one map. Prints each difference and
/// the census; returns how many differences there are.
fn increment_13_differences(census: &Increment13) -> usize {
    const WHAT: [&str; BANK_COUNTS] = [
        "on RoE maps",
        "on AB maps",
        "on SoD maps",
        "underground",
        "entered from water",
        "entered from water beside land",
        "maps with",
    ];
    let mut differences = 0;
    let mut differ = |what: &str, found: usize, survey: usize| {
        if found != survey {
            println!("h3-map: the census's {what} ({found}) is not the survey's ({survey})");
            differences += 1;
        }
    };
    for ((class, subclass), key, counts) in SURVEY_BANKS {
        let found = census
            .0
            .get(&(class, subclass))
            .copied()
            .unwrap_or_default();
        for ((what, found), survey) in WHAT.iter().zip(found).zip(counts) {
            differ(&format!("{key} {what}"), found, survey);
        }
    }
    let others = census
        .0
        .keys()
        .filter(|kind| !SURVEY_BANKS.iter().any(|b| b.0 == **kind))
        .count();
    differ("other classes and subclasses of banks", others, 0);
    let [maps, class_16, most] = census.1;
    differ("maps with a bank", maps, SURVEY_INCREMENT_13[0]);
    differ(
        "maps with a bank of class 16",
        class_16,
        SURVEY_INCREMENT_13[1],
    );
    differ("most banks on one map", most, SURVEY_INCREMENT_13[2]);
    let banks: usize = census.0.values().map(|n| n[0] + n[1] + n[2]).sum();
    let from_water: usize = census.0.values().map(|n| n[4]).sum();
    println!(
        "  increment 13 (checked): {banks} creature banks of {} types on {maps} maps \
         ({class_16} with class 16), {from_water} entered from water, at most {most} on one map",
        census.0.len()
    );
    differences
}

/// Counts increment 14's trades and services (E08 T132b; increment 14's design note §7, survey
/// `E08-trades.md` §1), each checked to import at subclass 0 without a body as its class's type
/// and kind (the snow Trading Post, 221, the Trading Post), with one entrance on land (221's on
/// snow), nothing held and no owner; an error names the first that does not.
fn increment_14(
    raw: &RawMap,
    setup: &MapSetup,
    (rules, name): (&GameRuleset, &str),
    census: &mut Increment14,
) -> Result<(), String> {
    let part = rules.adventure();
    let snow = rules.core().terrain_by_key("base:snow");
    let version = match raw.header.version {
        Version::RoE => 2,
        Version::Ab => 3,
        Version::Sod => 4,
    };
    let mut on_map = BTreeMap::<u32, usize>::new();
    for ((placed, class), object) in placed(raw).zip(&setup.objects) {
        let Some(trade) = SURVEY_TRADES.iter().find(|t| t.0 == class) else {
            continue;
        };
        let template = usize::try_from(placed.template)
            .ok()
            .and_then(|i| raw.templates.get(i))
            .ok_or("an object without its template")?;
        let ty = object.object_type.and_then(|id| part.object_type(id));
        let key = ty.map_or("", |ty| ty.key.as_str());
        let of_its_kind = ty.is_some_and(|ty| match class {
            2 => matches!(ty.kind, ObjectKind::Altar(_)),
            35 => matches!(ty.kind, ObjectKind::HillFort(_)),
            106 => matches!(ty.kind, ObjectKind::WarMachineFactory(_)),
            _ => matches!(ty.kind, ObjectKind::Market(_)),
        });
        let entrances: Vec<_> = object.visitable.offsets().collect();
        let a = object.anchor;
        let terrain = entrances.first().and_then(|&(column, row)| {
            let (x, y) = (a.x - u16::from(column), a.y - u16::from(row));
            let index = (usize::from(a.level) * usize::from(setup.height) + usize::from(y))
                * usize::from(setup.width)
                + usize::from(x);
            setup.tiles.get(index).map(|t| t.terrain)
        });
        let on_land = terrain
            .is_some_and(|t| !matches!(part.passage(t), Some(h3_adventure::Passage::Water(_))));
        let fits = key == trade.1
            && of_its_kind
            && template.subclass == 0
            && placed.body == Body::None
            && object.holds == Holds::Nothing
            && object.owner.is_none()
            && entrances.len() == 1
            && on_land
            && (class != 221 || terrain == snow);
        if !fits {
            return Err(format!(
                "an object of class {class} subclass {} at {a:?} imports as {key:?} holding {:?} \
                 with the entrances {entrances:?} on {terrain:?}",
                template.subclass, object.holds
            ));
        }
        let counts = census.classes.entry(class).or_default();
        counts[0] += 1;
        counts[5] += usize::from(a.level > 0);
        let def = String::from_utf8_lossy(template.def.as_bytes()).to_lowercase();
        let def = def.strip_suffix(".def").unwrap_or(&def).to_owned();
        (census.pictures.entry(class).or_default()).insert((
            def,
            template.passable,
            template.visitable,
        ));
        if class == 106 {
            *census.factories.entry(entrances[0]).or_default() += 1;
        }
        *on_map.entry(class).or_default() += 1;
    }
    for (&class, &n) in &on_map {
        let counts = census.classes.entry(class).or_default();
        counts[1] += 1;
        counts[version] += 1;
        let most = census.most.entry(class).or_default();
        if n > most.0 {
            *most = (n, name.to_owned());
        }
    }
    census.maps += usize::from(!on_map.is_empty());
    if let Some(&n) = on_map.get(&7) {
        *census.black_markets.entry(n).or_default() += 1;
    }
    Ok(())
}

/// Increment 14's census against the survey's (§1; E08 T132b): the trades and services by class,
/// their maps by version, underground, the most on one map, their pictures; the maps holding one,
/// the factories by entrance and the maps by their Black Markets. Prints each difference and the
/// census; returns how many differences there are.
fn increment_14_differences(census: &Increment14) -> usize {
    const WHAT: [&str; TRADE_COUNTS] = [
        "objects",
        "maps with",
        "RoE maps with",
        "AB maps with",
        "SoD maps with",
        "underground",
    ];
    let mut differences = 0;
    let mut differ = |what: &str, found: &dyn core::fmt::Debug, survey: &dyn core::fmt::Debug| {
        let (found, survey) = (format!("{found:?}"), format!("{survey:?}"));
        if found != survey {
            println!("h3-map: the census's {what} ({found}) is not the survey's ({survey})");
            differences += 1;
        }
    };
    for (class, key, counts, most, names, pictures) in SURVEY_TRADES {
        let counted = census.classes.get(&class).copied().unwrap_or_default();
        for ((what, found), survey) in WHAT.iter().zip(counted).zip(counts) {
            differ(&format!("class {class} {what}"), &found, &survey);
        }
        let (n, map) = census.most.get(&class).cloned().unwrap_or_default();
        differ(
            &format!("class {class} most on one map"),
            &(n, map.as_str()),
            &most,
        );
        let found = census.pictures.get(&class).cloned().unwrap_or_default();
        let found_names: BTreeSet<&str> = found.iter().map(|p| p.0.as_str()).collect();
        let survey_names: BTreeSet<&str> = names.iter().copied().collect();
        differ(
            &format!("class {class} pictures' names"),
            &found_names,
            &survey_names,
        );
        differ(&format!("class {class} pictures"), &found.len(), &pictures);
        let [objects, maps, roe, ab, sod, underground] =
            census.classes.get(&class).copied().unwrap_or_default();
        println!(
            "  increment 14 (checked): class {class} {key}: {objects} on {maps} maps ({roe} RoE, \
             {ab} AB, {sod} SoD), {underground} underground, at most {n} on one map ({map}), {} \
             pictures of {found_names:?}",
            found.len(),
        );
    }
    let others = census
        .classes
        .keys()
        .filter(|class| !SURVEY_TRADES.iter().any(|t| t.0 == **class))
        .count();
    differ("other classes of trades", &others, &0);
    differ(
        "maps with a trade or service",
        &census.maps,
        &SURVEY_INCREMENT_14_MAPS,
    );
    let factories: Vec<((u8, u8), usize)> =
        census.factories.iter().map(|(&e, &n)| (e, n)).collect();
    differ(
        "War Machine Factories by entrance",
        &factories,
        &SURVEY_FACTORY_ENTRANCES,
    );
    let markets: Vec<(usize, usize)> = census.black_markets.iter().map(|(&k, &n)| (k, n)).collect();
    differ(
        "maps by their Black Markets",
        &markets,
        &SURVEY_BLACK_MARKETS,
    );
    let objects: usize = census.classes.values().map(|n| n[0]).sum();
    println!(
        "  increment 14 (checked): {objects} trades and services on {} maps, each at subclass 0 \
         without a body, one entrance on land; factories by entrance {factories:?}; maps by their \
         Black Markets {markets:?}",
        census.maps
    );
    differences
}

/// Increment 15's census of one map (E08 T144b; survey `E08-spells.md` §1.1, §1.2): its Prisons by
/// version and level, their entrances on land, their bodies (a hero's of no owner, no two of one
/// type, none of a placed hero's type) and customisations, and its Markets of Time, each typed as
/// its class's type and kind.
fn increment_15(
    raw: &RawMap,
    setup: &MapSetup,
    (rules, name): (&GameRuleset, &str),
    census: &mut Increment15,
) -> Result<(), String> {
    let part = rules.adventure();
    let version = match raw.header.version {
        Version::RoE => 0,
        Version::Ab => 1,
        Version::Sod => 2,
    };
    let placed_types: BTreeSet<u8> = raw
        .objects
        .iter()
        .filter_map(|o| match &o.body {
            Body::Hero(h) if !matches!(class_of(raw, o), Some(PRISON_CLASS)) => Some(h.hero_type),
            _ => None,
        })
        .collect();
    let (mut prisons, mut types) = (0, BTreeSet::new());
    let mut broken = |what| *census.broken.entry(what).or_default() += 1;
    let mut custom = BTreeMap::<&'static str, usize>::new();
    for ((placed, class), object) in placed(raw).zip(&setup.objects) {
        let ty = object.object_type.and_then(|id| part.object_type(id));
        let a = object.anchor;
        match class {
            MARKET_OF_TIME_CLASS => {
                if !ty.is_some_and(|ty| {
                    ty.key.as_str() == "base:market_of_time" && matches!(ty.kind, ObjectKind::Empty)
                }) {
                    return Err(format!("a Market of Time at {a:?} imports as {ty:?}"));
                }
                census.markets.push((name.to_owned(), a));
            }
            PRISON_CLASS => {
                if !ty.is_some_and(|ty| matches!(ty.kind, ObjectKind::Prison)) {
                    return Err(format!("a Prison at {a:?} imports as {ty:?}"));
                }
                prisons += 1;
                census.prisons[version] += 1;
                census.underground += usize::from(a.level > 0);
                let water = object.visitable.offsets().any(|(column, row)| {
                    let (x, y) = (a.x - u16::from(column), a.y - u16::from(row));
                    let index = (usize::from(a.level) * usize::from(setup.height) + usize::from(y))
                        * usize::from(setup.width)
                        + usize::from(x);
                    setup.tiles.get(index).is_some_and(|t| {
                        matches!(
                            part.passage(t.terrain),
                            Some(h3_adventure::Passage::Water(_))
                        )
                    })
                });
                if water {
                    broken("on water");
                }
                let Body::Hero(body) = &placed.body else {
                    broken("not a hero's body");
                    continue;
                };
                if body.owner != NO_OWNER {
                    broken("an owner");
                }
                if !types.insert(body.hero_type) {
                    broken("a type twice on a map");
                }
                if placed_types.contains(&body.hero_type) {
                    broken("a placed hero's type");
                }
                let mut count =
                    |what, yes: bool| *custom.entry(what).or_default() += usize::from(yes);
                // Before SoD a body's experience 0 is the type's default (`h3m.md`, "Import").
                count("experience", body.experience.is_some_and(|e| e > 0));
                count("name", body.name.is_some());
                count("portrait", body.portrait.is_some());
                count("skills", body.secondary_skills.is_some());
                count("army", body.army.is_some());
                let carries = |a: &Artifacts| {
                    a.worn.iter().flatten().count() + a.backpack.iter().flatten().count() > 0
                };
                count("artifacts", body.artifacts.as_ref().is_some_and(carries));
                let book = body
                    .artifacts
                    .as_ref()
                    .is_some_and(|a| a.worn.get(BOOK_POSITION).copied().flatten().is_some());
                count("artifacts with a book", book);
                count("patrol", body.patrol != NO_PATROL);
                count(
                    "spells or primary skills",
                    body.spells.is_some() || body.primary_skills.is_some(),
                );
                count(
                    "AB's spell byte the type's own",
                    body.spell == Some(TYPE_SPELL),
                );
                if body.formation != 0 {
                    broken("a tight formation");
                }
            }
            _ => {}
        }
    }
    if custom.get("experience").is_some_and(|&n| n > 0) {
        custom.insert("experience maps", 1);
    }
    for (what, n) in custom {
        *census.custom.entry(what).or_default() += n;
    }
    census.maps += usize::from(prisons > 0);
    if prisons > census.most.0 {
        census.most = (prisons, name.to_owned());
    }
    Ok(())
}

/// The class of an object's template.
fn class_of(raw: &RawMap, object: &Object) -> Option<u32> {
    let template = raw.templates.get(usize::try_from(object.template).ok()?)?;
    Some(template.class)
}

/// The prisoners a map's import and build give (E08 T144b; ADV-PRI-001, exit criterion 1): one
/// per Prison in the map's order; each built into the store as its Prison's prisoner with the
/// type, the experience, the army, the skills (at least, after its levels at load) and the
/// artifacts the import read from its body, its level its experience's and its spell points
/// full, on no tile and in no player's list, its type the pool's prisoner's.
fn built_prisoners(
    raw: &RawMap,
    setup: &GameSetup,
    game: &GameState,
    (rules, name): (&GameRuleset, &str),
    census: &mut Increment15,
) {
    let (core, part) = (rules.core(), rules.adventure());
    let bodies = placed(raw)
        .filter(|&(_, class)| class == PRISON_CLASS)
        .count();
    let built: Vec<_> = (game.adventure().map().objects().iter())
        .filter(|o| {
            o.object_type
                .and_then(|ty| part.object_type(ty))
                .is_some_and(|ty| matches!(ty.kind, ObjectKind::Prison))
        })
        .map(|o| o.resolved.prisoner())
        .collect();
    let mut unlike = |what: String| census.unlike.push(format!("{name}: {what}"));
    if setup.prisoners.len() != bodies || built.len() != bodies {
        unlike(format!(
            "{bodies} Prisons, {} prisoners imported, {} built",
            setup.prisoners.len(),
            built.len()
        ));
        return;
    }
    let players = u8::try_from(game.players()).unwrap_or(u8::MAX);
    let listed: BTreeSet<HeroId> = (0..players)
        .flat_map(|p| game.adventure().hero_list(PlayerId::new(p)))
        .collect();
    for (index, (prisoner, held)) in setup.prisoners.iter().zip(built).enumerate() {
        let Some((hero, army, _)) = held else {
            unlike(format!("Prison {index} holds no prisoner"));
            continue;
        };
        // E12 T19: the hero a quest names a prisoner by (ADV-QST-009).
        if setup.prisoner_hero(index) != hero {
            unlike(format!(
                "Prison {index}'s prisoner is not the setup's prisoner hero"
            ));
        }
        let Some(details) = game.hero(hero) else {
            unlike(format!("Prison {index}'s prisoner has no details"));
            continue;
        };
        let imported = &prisoner.details;
        let skills = imported.skills.iter().flatten().all(|&(skill, level)| {
            details
                .skills
                .iter()
                .any(|&(s, l)| s == skill && l >= level)
        });
        let artifacts = imported.artifacts.as_ref().is_none_or(|a| {
            let mut worn: Vec<_> = details.worn.iter().flatten().map(|i| i.artifact).collect();
            a.worn.iter().flatten().all(|i| {
                let found = worn.iter().position(|&w| w == i.artifact);
                found.map(|at| worn.swap_remove(at)).is_some()
            }) && a.backpack == details.backpack
        });
        let army_fits = match &prisoner.army {
            h3_game::HeroArmy::Custom(stacks) => army.len() == stacks.len(),
            _ => !army.is_empty(),
        };
        let checks = [
            details.hero_type == prisoner.hero_type,
            imported.experience.is_none_or(|e| details.experience == e),
            army_fits,
            skills,
            artifacts,
            (core.hero_params())
                .is_some_and(|p| details.level == h3_heroes::level_of(p, details.experience)),
            details.mana == h3_heroes::max_mana(details, core),
            game.adventure().hero(hero).is_none(),
            !listed.contains(&hero),
            game.hero_status(prisoner.hero_type) == Some(HeroStatus::Prisoner),
        ];
        if checks.iter().all(|&c| c) {
            census.built += 1;
        } else {
            unlike(format!(
                "Prison {index}'s prisoner {hero:?} is not its body's: {checks:?}"
            ));
        }
    }
}

/// Increment 15's census against the survey's (§1.1, §1.2; E08 T144b): the Prisons by version,
/// underground, their maps, the most on one map, the bodies' customisations, nothing broken, every
/// prisoner built as its body says; the one Market of Time. Prints each difference and the census;
/// returns how many differ.
fn increment_15_differences(census: &Increment15) -> usize {
    let mut differences = 0;
    let mut differ = |what: &str, found: &dyn core::fmt::Debug, survey: &dyn core::fmt::Debug| {
        let (found, survey) = (format!("{found:?}"), format!("{survey:?}"));
        if found != survey {
            println!("h3-map: the census's {what} ({found}) is not the survey's ({survey})");
            differences += 1;
        }
    };
    differ("Prisons by version", &census.prisons, &SURVEY_PRISONS);
    differ(
        "Prisons underground",
        &census.underground,
        &SURVEY_PRISONS_UNDERGROUND,
    );
    differ("maps with a Prison", &census.maps, &SURVEY_PRISON_MAPS);
    differ(
        "most Prisons on one map",
        &(census.most.0, census.most.1.as_str()),
        &SURVEY_PRISONS_MOST,
    );
    differ(
        "Prisons breaking the survey's facts",
        &census.broken,
        &BTreeMap::<&str, usize>::new(),
    );
    let custom: Vec<usize> = PRISONER_CUSTOM
        .iter()
        .map(|what| census.custom.get(what).copied().unwrap_or_default())
        .collect();
    differ(
        "prisoners' customisations",
        &custom,
        &SURVEY_PRISONER_CUSTOM,
    );
    let prisons: usize = census.prisons.iter().sum();
    differ("prisoners built as their bodies", &census.built, &prisons);
    for unlike in &census.unlike {
        println!("h3-map: {unlike}");
    }
    let markets: Vec<(&str, (u16, u16, u8))> = (census.markets.iter())
        .map(|(map, a)| (map.as_str(), (a.x, a.y, a.level)))
        .collect();
    differ("Markets of Time", &markets, &SURVEY_MARKETS_OF_TIME);
    println!(
        "h3-map: increment 15's census: {prisons} Prisons ({:?} by version, {} underground) on {} \
         maps, the most {} on {}; {} prisoners built as their bodies; customisations {:?}; the \
         Markets of Time {markets:?}",
        census.prisons,
        census.underground,
        census.maps,
        census.most.0,
        census.most.1,
        census.built,
        census.custom
    );
    differences
}

/// E12 increment 1's census of one map's Signs (E12 T7; survey `E12-objects.md` §3.3;
/// ADV-OBJ-009): each typed as the base pack's `sign` (a message that stays), counted by the
/// map's version, underground and without a text; those whose entrance lies on water by anchor.
fn signs(
    raw: &RawMap,
    setup: &MapSetup,
    (rules, name): (&GameRuleset, &str),
    census: &mut E12Signs,
) -> Result<(), String> {
    let part = rules.adventure();
    let version = match raw.header.version {
        Version::RoE => 0,
        Version::Ab => 1,
        Version::Sod => 2,
    };
    let mut found = false;
    for ((placed, class), object) in placed(raw).zip(&setup.objects) {
        if class != SIGN_CLASS {
            continue;
        }
        let ty = object.object_type.and_then(|id| part.object_type(id));
        let a = object.anchor;
        let sign = ObjectKind::Message { leaves: false };
        if !ty.is_some_and(|ty| ty.key.as_str() == "base:sign" && ty.kind == sign) {
            return Err(format!("a Sign at {a:?} imports as {ty:?}"));
        }
        found = true;
        census.signs[version] += 1;
        census.underground += usize::from(a.level > 0);
        if matches!(&placed.body, Body::Sign(text) if text.as_bytes().is_empty()) {
            census.untitled += 1;
        }
        let water = object.visitable.offsets().any(|(column, row)| {
            let (x, y) = (a.x - u16::from(column), a.y - u16::from(row));
            let index = (usize::from(a.level) * usize::from(setup.height) + usize::from(y))
                * usize::from(setup.width)
                + usize::from(x);
            setup.tiles.get(index).is_some_and(|t| {
                matches!(
                    part.passage(t.terrain),
                    Some(h3_adventure::Passage::Water(_))
                )
            })
        });
        if water {
            census.water.push((name.to_owned(), a));
        }
    }
    census.maps[version] += usize::from(found);
    Ok(())
}

/// E12's Signs against the survey's census (§3.3; E12 T7): prints a difference and the census;
/// returns how many differ.
fn sign_differences(census: &E12Signs) -> usize {
    let found = (
        census.signs,
        census.maps,
        census.underground,
        census.untitled,
    );
    let water: Vec<(&str, (u16, u16, u8))> = (census.water.iter())
        .map(|(map, a)| (map.as_str(), (a.x, a.y, a.level)))
        .collect();
    let mut differences = 0;
    if found != SURVEY_SIGNS {
        println!(
            "h3-map: the census's Signs ({found:?}: by version, maps by version, underground, \
             without a text) are not the survey's ({SURVEY_SIGNS:?})"
        );
        differences += 1;
    }
    if water != SURVEY_SIGNS_ON_WATER {
        println!(
            "h3-map: the census's Signs on water ({water:?}) are not the survey's \
             ({SURVEY_SIGNS_ON_WATER:?})"
        );
        differences += 1;
    }
    println!(
        "h3-map: E12's Signs (checked): {:?} by version on {:?} maps, {} underground, {} without \
         a text, each typed `base:sign`; on water {water:?}",
        census.signs, census.maps, census.underground, census.untitled
    );
    differences
}

/// E12 increment 1's census of one map's Sanctuaries (E12 T8c; survey `E12-objects.md` §3.3;
/// ADV-OBJ-010): each typed as the base pack's `sanctuary` and entered at its anchor alone,
/// counted by the map's version and underground; the map by how many it holds; a placed hero on
/// one's entrance counted.
fn sanctuaries(
    raw: &RawMap,
    (setup, heroes): (&MapSetup, &[Pos]),
    rules: &GameRuleset,
    census: &mut E12Sanctuaries,
) -> Result<(), String> {
    let part = rules.adventure();
    let version = match raw.header.version {
        Version::RoE => 0,
        Version::Ab => 1,
        Version::Sod => 2,
    };
    let mut found = 0;
    for ((_, class), object) in placed(raw).zip(&setup.objects) {
        if class != SANCTUARY_CLASS {
            continue;
        }
        let ty = object.object_type.and_then(|id| part.object_type(id));
        let a = object.anchor;
        if !ty.is_some_and(|ty| {
            ty.key.as_str() == "base:sanctuary" && ty.kind == ObjectKind::Sanctuary
        }) {
            return Err(format!("a Sanctuary at {a:?} imports as {ty:?}"));
        }
        if object.visitable.offsets().collect::<Vec<_>>() != [(0, 0)] {
            return Err(format!("a Sanctuary at {a:?} is not entered at its anchor"));
        }
        found += 1;
        census.sanctuaries[version] += 1;
        census.underground += usize::from(a.level > 0);
        census.heroes_on += heroes.iter().filter(|&&pos| pos == a).count();
    }
    if found > 0 {
        census.maps[version] += 1;
        let slot = census
            .per_map
            .get_mut(found - 1)
            .ok_or_else(|| format!("{found} Sanctuaries on one map"))?;
        *slot += 1;
    }
    Ok(())
}

/// E12's Sanctuaries against the survey's census (§3.3; E12 T8c): prints a difference and the
/// census; returns how many differ.
fn sanctuary_differences(census: &E12Sanctuaries) -> usize {
    let found = (
        census.sanctuaries,
        census.maps,
        census.per_map,
        census.underground,
        census.heroes_on,
    );
    let mut differences = 0;
    if found != SURVEY_SANCTUARIES {
        println!(
            "h3-map: the census's Sanctuaries ({found:?}: by version, maps by version, maps \
             holding 1 to 4, underground, heroes on one) are not the survey's \
             ({SURVEY_SANCTUARIES:?})"
        );
        differences += 1;
    }
    println!(
        "h3-map: E12's Sanctuaries (checked): {:?} by version on {:?} maps ({:?} holding 1 to \
         4), {} underground, each typed `base:sanctuary` and entered at its anchor; {} placed \
         heroes on one",
        census.sanctuaries, census.maps, census.per_map, census.underground, census.heroes_on
    );
    differences
}

/// Counts the map's objects by the class rule's outcome (E12 T9, ADV-OBJ-012): out of the static
/// layer by class (the heroes, the boats, the Grail; the hero placeholder is any other), in it by
/// the import's object, paired in order: typed when it has a type, else scenery or any other by
/// its class; since E12 T27 the information classes' typed objects and whether the map holds one.
fn classes(
    raw: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    census: &mut E12Classes,
) -> Result<(), String> {
    let part = rules.adventure();
    let mut layer = setup.objects.iter();
    let mut held = BTreeSet::new();
    for object in &raw.objects {
        let class = usize::try_from(object.template)
            .ok()
            .and_then(|t| raw.templates.get(t))
            .ok_or("an object without its template")?
            .class;
        let outcome = match class {
            34 | 70 => 2,
            BOAT => 3,
            GRAIL => 4,
            214 => 5,
            _ => {
                let placed = layer.next().ok_or("fewer static objects than placed")?;
                if placed.object_type.is_some() {
                    if SURVEY_MAGI.iter().any(|&(magi, ..)| magi == class) {
                        census.magi.entry(class).or_default().0 += 1;
                        held.insert(class);
                    }
                    0
                } else if part.scenery(class) {
                    1
                } else {
                    5
                }
            }
        };
        census.classes[outcome].insert(class);
        census.objects[outcome] += 1;
    }
    if layer.next().is_some() {
        return Err("more static objects than placed".into());
    }
    for class in held {
        census.magi.entry(class).or_default().1 += 1;
    }
    Ok(())
}

/// The class rule's census against the survey's (§0, §3.3; E12 T9): prints a difference and the
/// census; returns how many differ.
fn class_differences(census: &E12Classes) -> usize {
    let found = (census.classes.clone().map(|c| c.len()), census.objects);
    let magi: Vec<(u32, usize, usize)> = (census.magi.iter())
        .map(|(&c, &(n, maps))| (c, n, maps))
        .collect();
    let mut differences = 0;
    if found != SURVEY_CLASSES {
        println!(
            "h3-map: the census's classes and objects by the class rule's outcome ({found:?}; \
             {OUTCOMES:?}) are not the survey's ({SURVEY_CLASSES:?})"
        );
        differences += 1;
    }
    if magi != SURVEY_MAGI {
        println!(
            "h3-map: the census's Covers, Eyes and Huts of the Magi and their maps ({magi:?}) are \
             not the survey's ({SURVEY_MAGI:?})"
        );
        differences += 1;
    }
    println!("h3-map: every object by the class rule's outcome (checked):");
    for ((what, classes), objects) in OUTCOMES.iter().zip(&census.classes).zip(census.objects) {
        println!("    {what}: {objects} objects of {} classes", classes.len());
    }
    println!("    Covers, Eyes and Huts of the Magi (class, objects, maps): {magi:?}");
    differences
}

/// Counts the quests the import gives (E12 T19; ADV-QST-010, -012): each Seer's Hut and Quest
/// Guard typed `base:seer_hut` or `base:quest_guard`, holding its quest or nothing, by version;
/// each mission and reward by kind; a defeat-a-monster mission's target a wandering monster of the
/// static map, random or not; each artifacts mission's artifact banned.
fn quests(
    raw: &RawMap,
    setup: &GameSetup,
    rules: &GameRuleset,
    census: &mut E12Quests,
) -> Result<(), String> {
    use h3_adventure::Mission;
    let part = rules.adventure();
    let version = match raw.header.version {
        Version::RoE => 0,
        Version::Ab => 1,
        Version::Sod => 2,
    };
    let (mut huts, mut guards) = (0, 0);
    for ((_, class), object) in placed(raw).zip(&setup.map.objects) {
        let key = match class {
            83 => "base:seer_hut",
            215 => "base:quest_guard",
            _ => continue,
        };
        let ty = object.object_type.and_then(|id| part.object_type(id));
        let a = object.anchor;
        if !ty.is_some_and(|ty| ty.key.as_str() == key) {
            return Err(format!("class {class} at {a:?} imports as {ty:?}"));
        }
        let quest = match &object.holds {
            Holds::Quest(quest) => quest,
            Holds::Nothing if class == 83 => {
                census.empty_huts += 1;
                huts += 1;
                continue;
            }
            other => return Err(format!("class {class} at {a:?} holds {other:?}")),
        };
        let code = match &quest.mission {
            Mission::Level(_) => 0,
            Mission::Primary(_) => 1,
            Mission::DefeatHero(_) => 2,
            Mission::DefeatMonster(target) => {
                let found = target
                    .and_then(|index| usize::try_from(index).ok())
                    .and_then(|index| setup.map.objects.get(index))
                    .and_then(|o| o.monster.as_ref());
                if let Some(monster) = found {
                    census.monsters_found += 1;
                    census.random_monsters += usize::from(monster.creature.is_none());
                }
                3
            }
            Mission::Artifacts(artifacts) => {
                if let Some(free) = artifacts
                    .iter()
                    .find(|a| !setup.banned_artifacts.contains(a))
                {
                    return Err(format!("a quest's artifact {free:?} at {a:?} not banned"));
                }
                census.banned += artifacts.len();
                4
            }
            Mission::Creatures(_) => 5,
            Mission::Resources(_) => 6,
            Mission::Hero(_) => 7,
            Mission::Player(_) => 8,
        };
        census.deadlines += usize::from(quest.deadline.is_some());
        if class == 83 {
            huts += 1;
            census.hut_missions[code] += 1;
            let reward = quest.reward.as_ref().map_or(0, |record| {
                let hero = &record.hero;
                [
                    hero.experience != 0,
                    hero.mana != 0,
                    hero.morale != 0,
                    hero.luck != 0,
                    !record.resources.is_empty(),
                    hero.primary.iter().any(|&p| p > 0),
                    !hero.skills.is_empty(),
                    !hero.artifacts.is_empty(),
                    !hero.spells.is_empty(),
                    !record.creatures.is_empty(),
                ]
                .iter()
                .position(|&given| given)
                .map_or(0, |kind| kind + 1)
            });
            census.rewards[reward] += 1;
        } else {
            guards += 1;
            census.guard_missions[code] += 1;
        }
    }
    census.huts[version] += huts;
    census.hut_maps[version] += usize::from(huts > 0);
    census.guards[version] += guards;
    census.guard_maps[version] += usize::from(guards > 0);
    Ok(())
}

/// The quests against the survey's census (§0, §1.3; E12 T19): prints a difference and the census;
/// returns how many differ.
fn quest_differences(census: &E12Quests) -> usize {
    let found: E12QuestCounts = (
        (census.huts, census.hut_maps, census.empty_huts),
        (census.guards, census.guard_maps),
        (census.hut_missions, census.guard_missions),
        census.rewards,
        (
            census.monsters_found,
            census.random_monsters,
            census.deadlines,
        ),
    );
    let mut differences = 0;
    if found != SURVEY_QUESTS {
        println!(
            "h3-map: the census's quests ({found:?}) are not the survey's ({SURVEY_QUESTS:?})"
        );
        differences += 1;
    }
    println!(
        "h3-map: E12's quests (checked): Seer's Huts {:?} by version on {:?} maps ({} without a \
         quest), Quest Guards {:?} on {:?} maps, each typed; the huts' missions by code {:?}, the \
         guards' {:?}; the rewards by code {:?}; {} defeat-a-monster targets found ({} random \
         monsters), {} deadlines; {} quest artifacts asked, each banned",
        census.huts,
        census.hut_maps,
        census.empty_huts,
        census.guards,
        census.guard_maps,
        census.hut_missions,
        census.guard_missions,
        census.rewards,
        census.monsters_found,
        census.random_monsters,
        census.deadlines,
        census.banned
    );
    differences
}

/// The census's key for a teleporter class's most on one map (E08 T106c, [`teleporters`]).
fn most_of(class: u32) -> &'static str {
    match class {
        43 => "one-way entrances on one map",
        44 => "one-way exits on one map",
        45 => "two-way monoliths on one map",
        103 => "Subterranean Gates on one map",
        _ => "Whirlpools on one map",
    }
}

/// The census's keys for the most channels of each way on one map (E08 T106c,
/// [`built_channels`]).
const ONE_WAY_CHANNELS: &str = "one-way channels on one map";
const TWO_WAY_CHANNELS: &str = "two-way channels on one map";

/// The survey's most of each teleporter class on one map, and the most channels of each way on one
/// map (§1 as amended by E08 T106c; the teleporters XL map's numbers): the census's keys
/// ([`most_of`], [`ONE_WAY_CHANNELS`], [`TWO_WAY_CHANNELS`]) with the counts.
const SURVEY_MOST: [(&str, usize); 7] = [
    ("one-way entrances on one map", 8),
    ("one-way exits on one map", 8),
    ("two-way monoliths on one map", 17),
    ("Subterranean Gates on one map", 26),
    ("Whirlpools on one map", 19),
    (ONE_WAY_CHANNELS, 4),
    (TWO_WAY_CHANNELS, 6),
];

/// The teleporters' census against the survey's (§1; E08 T106c): the objects by class, subclass
/// and level ([`SURVEY_TELEPORTERS`]), the maps with each class, the one-way channels by entrances
/// and exits, the two-way ones by size, the Whirlpools' tiles, the maps by their Whirlpools and
/// each class's and way's most on one map. Prints each difference; returns how many there are.
fn teleporter_differences(peaks: &Peaks) -> usize {
    let mut differences = 0;
    let mut differ = |what: &str, census: String, survey: String| {
        if census != survey {
            println!("h3-map: the census's {what} ({census}) are not the survey's ({survey})");
            differences += 1;
        }
    };
    let (teleporters, channels) = (&peaks.8, &peaks.9);
    let listed = |pairs: Vec<String>| pairs.join(", ");
    differ(
        "teleporters by class and subclass",
        listed(
            teleporters
                .0
                .iter()
                .map(|(k, v)| format!("{k:?} {v:?}"))
                .collect(),
        ),
        listed(
            SURVEY_TELEPORTERS
                .iter()
                .map(|(k, v)| format!("{k:?} {v:?}"))
                .collect(),
        ),
    );
    differ(
        "maps by class",
        listed(
            teleporters
                .1
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect(),
        ),
        listed(
            SURVEY_MAPS
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect(),
        ),
    );
    differ(
        "one-way channels by entrances and exits",
        listed(
            channels
                .1
                .iter()
                .map(|(k, v)| format!("{k:?} {v}"))
                .collect(),
        ),
        listed(
            SURVEY_ONE_WAY
                .iter()
                .map(|(k, v)| format!("{k:?} {v}"))
                .collect(),
        ),
    );
    differ(
        "two-way channels by size",
        listed(channels.2.iter().map(|(k, v)| format!("{k} {v}")).collect()),
        listed(
            SURVEY_TWO_WAY
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect(),
        ),
    );
    differ(
        "Whirlpools' tiles",
        channels
            .0
            .get("Whirlpools' tiles listed")
            .copied()
            .unwrap_or(0)
            .to_string(),
        SURVEY_WHIRLPOOL_TILES.to_string(),
    );
    differ(
        "maps by their Whirlpools",
        listed(
            teleporters
                .2
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect(),
        ),
        listed(
            SURVEY_WHIRLPOOLS_PER_MAP
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect(),
        ),
    );
    let most = |what: &str| peaks.0.get(what).map_or(0, |(n, _)| *n);
    differ(
        "most on one map",
        listed(
            SURVEY_MOST
                .iter()
                .map(|(k, _)| format!("{k} {}", most(k)))
                .collect(),
        ),
        listed(
            SURVEY_MOST
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect(),
        ),
    );
    differences
}

/// The census's key for the gates' pairs ([`built_channels`]).
const PAIRS: &str = "gates' pairs";

/// Counts the channels and the gates' pairs the game's build gives (E08 T104; ADV-TEL-002,
/// increment 11's design note §5) into the census: the one-way channels by their entrances (from
/// the objects: an entrance is in no list) and exits, the two-way channels by size, the Whirlpools'
/// tiles, the gates' entries, pairs and those not paired with their nearest gate on another level
/// by the truncated distance (the greedy order, survey §1). Checked (an error fails the map): every
/// visitable tile of an exit, a two-way monolith, a gate and a Whirlpool is listed once (no
/// shipped entrance is another object's, none lies off the map: survey §1), every pair is mutual,
/// and every gate is paired (the shipped maps' gates are as many on each level as on the other).
/// Returns the map's one-way and two-way channels (E08 T106c: the most of each on one map).
fn built_channels(
    built: &GameState,
    rules: &GameRuleset,
    name: &str,
    census: &mut ChannelCensus,
) -> Result<(usize, usize), String> {
    let map = built.adventure().map();
    let channels = map.channels();
    let mut entrances = BTreeMap::<u8, usize>::new();
    let mut visitable = 0;
    for object in map.objects() {
        let kind = object
            .object_type
            .and_then(|id| rules.adventure().object_type(id))
            .map(|ty| &ty.kind);
        match kind {
            Some(ObjectKind::Monolith {
                channel,
                way: MonolithWay::Entrance,
            }) => *entrances.entry(*channel).or_default() += 1,
            Some(
                ObjectKind::Monolith { .. }
                | ObjectKind::SubterraneanGate
                | ObjectKind::Whirlpool { .. },
            ) => visitable += object.visitable.offsets().count(),
            _ => {}
        }
    }
    let exits: usize = channels.one_way_channels().map(|(_, e)| e.len()).sum();
    let members: usize = channels.two_way_channels().map(|(_, m)| m.len()).sum();
    let (whirlpools, gates) = (channels.whirlpools().len(), channels.gates().len());
    if exits + members + whirlpools + gates != visitable {
        return Err(format!(
            "the channels list {} entries of {visitable} visitable tiles",
            exits + members + whirlpools + gates
        ));
    }
    let numbers: BTreeSet<u8> = entrances
        .keys()
        .copied()
        .chain(channels.one_way_channels().map(|(channel, _)| channel))
        .collect();
    let one_way = numbers.len();
    for channel in numbers {
        let ends = (
            entrances.get(&channel).copied().unwrap_or(0),
            channels.exits(channel).len(),
        );
        *census.1.entry(ends).or_default() += 1;
    }
    for (_, members) in channels.two_way_channels() {
        *census.2.entry(members.len()).or_default() += 1;
    }
    let distance = |a: Pos, b: Pos| {
        let (dx, dy) = (u64::from(a.x.abs_diff(b.x)), u64::from(a.y.abs_diff(b.y)));
        (dx * dx + dy * dy).isqrt()
    };
    let mut greedy = 0;
    for gate in channels.gates() {
        let Some(pair) = gate.pair else {
            return Err(format!("the gate at {:?} has no pair", gate.tile));
        };
        if channels.gate_pair(pair) != Some(gate.tile) {
            return Err(format!("the gate at {:?}'s pair is not mutual", gate.tile));
        }
        let nearest = channels
            .gates()
            .iter()
            .filter(|other| other.tile.level != gate.tile.level)
            .map(|other| distance(gate.tile, other.tile))
            .min();
        greedy += usize::from(nearest < Some(distance(gate.tile, pair)));
    }
    if greedy > 0 {
        census.3.insert(name.to_owned(), greedy);
    }
    let counts = &mut census.0;
    let mut add = |what, n| *counts.entry(what).or_default() += n;
    add("one-way exits listed", exits);
    add("two-way members listed", members);
    add("Whirlpools' tiles listed", whirlpools);
    add("gates' entries listed", gates);
    add(PAIRS, gates / 2);
    add("maps with channels", usize::from(!channels.is_empty()));
    Ok((one_way, channels.two_way_channels().count()))
}

/// Counts the sea's objects (E08 T72, increment 8's design note §4): the boats and the maps with
/// boats, the boats by type, the sea's pickups by type, the holes, Favorable Winds and those of a
/// picture the import lacks (they lie on one tile).
fn sea(setup: &MapSetup, rules: &GameRuleset, add: &mut impl FnMut(&'static str, usize)) {
    add("boats", setup.boats.len());
    add("maps with boats", usize::from(!setup.boats.is_empty()));
    for boat in &setup.boats {
        add(
            ["boats of type 0", "boats of type 1", "boats of type 2"][usize::from(boat.kind)],
            1,
        );
    }
    for object in &setup.objects {
        let Some(ty) = object
            .object_type
            .and_then(|ty| rules.adventure().object_type(ty))
        else {
            continue;
        };
        match ty.key.as_str() {
            "base:flotsam" => add("sea pickups: Flotsam", 1),
            "base:sea_chest" => add("sea pickups: Sea Chests", 1),
            "base:shipwreck_survivor" => add("sea pickups: Shipwreck Survivors", 1),
            "base:ocean_bottle" => add("sea pickups: Ocean Bottles", 1),
            "base:hole" => add("holes", 1),
            "sod:favorable_winds" => {
                add("Favorable Winds", 1);
                add(
                    "Favorable Winds of a picture the import lacks",
                    usize::from(object.drawn.bits() == 1),
                );
            }
            _ => {}
        }
    }
}

/// Counts what the game's build gives increment 9's objects (E08 T83b1): the owned objects (each
/// reveals around its entrance at the start), the abandoned mines whose drawn resource is outside
/// their set or whose guards' count is outside 100 to 200 (none), the Shipyards without a boat
/// tile among the offsets, by name and entrance (survey `E08-economy.md` §1: Hoard's at (62, 38,
/// 0)), and the weekly objects whose first week does not fit their kind (none).
fn built_economy(
    game: &GameState,
    rules: &GameRuleset,
    name: &str,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Vec<String> {
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    let adventure = game.adventure();
    let map = adventure.map();
    let mut without = Vec::new();
    for &index in map.ownables() {
        let object = &map.objects()[index];
        add(
            "economy: objects owned at the start",
            usize::from(adventure.owner(index).is_some()),
        );
        let kind = object
            .object_type
            .and_then(|ty| rules.adventure().object_type(ty))
            .map(|ty| &ty.kind);
        match (kind, &object.holds, &object.resolved) {
            (_, Holds::Resources(set), resolved) => {
                let fits = resolved.mine().is_some_and(|(resource, guards)| {
                    set.contains(&resource) && (100..=200).contains(&guards)
                });
                add(
                    "economy: abandoned mines drawn outside their set or 100 to 200",
                    usize::from(!fits),
                );
            }
            (Some(ObjectKind::Shipyard { .. }), _, resolved) if resolved.boat_tile().is_none() => {
                add("economy: Shipyards without a boat tile", 1);
                without.push(format!("{name} {:?}", object.entrance(map)));
            }
            _ => {}
        }
    }
    add(
        "economy: weekly objects whose first week does not fit",
        usize::from(!adventure.check_weekly(rules.adventure())),
    );
    add(
        "economy: maps whose owners do not check",
        usize::from(!adventure.check_owners(rules.adventure())),
    );
    add(
        "economy: maps whose fractions and added objects do not check",
        usize::from(!adventure.check_added(rules.adventure())),
    );
    without
}

/// Counts the Black Markets' stocks the game's build draws (E08 T133a1; ADV-MKT-006, increment
/// 14's design note §9), on the static layer (no bans) and on the imported game (the map's bans),
/// under `names`: the stocks and the entries repeating another stock's on their map. Checked (an
/// error fails the map): each stock holds an artifact of each of its kind's classes in order
/// (none left out: no shipped map bans every artifact), none of `banned`, and a market without a
/// stock draws nothing.
fn built_markets(
    game: &GameState,
    rules: &GameRuleset,
    (banned, names): (&[h3_content::ArtifactTypeId], [&'static str; 2]),
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let map = game.adventure().map();
    let mut drawn = BTreeSet::new();
    let mut repeats = 0;
    for object in map.objects() {
        let kind = object
            .object_type
            .and_then(|ty| rules.adventure().object_type(ty))
            .map(|ty| &ty.kind);
        let Some(ObjectKind::Market(market)) = kind else {
            continue;
        };
        let stock = object.resolved.stock();
        if market.stock.is_empty() {
            if object.resolved != h3_adventure::Resolved::Nothing {
                return Err(format!(
                    "a market without a stock drew {:?}",
                    object.resolved
                ));
            }
            continue;
        }
        let classes: Vec<_> = stock
            .iter()
            .map(|a| rules.core().artifacts()[a.index()].class)
            .collect();
        if classes != market.stock {
            return Err(format!("a Black Market's stock of classes {classes:?}"));
        }
        if let Some(a) = stock.iter().find(|a| banned.contains(a)) {
            return Err(format!("a Black Market's stock holds the banned {a:?}"));
        }
        *counts.entry(names[0]).or_default() += 1;
        repeats += stock.iter().filter(|&&a| !drawn.insert(a)).count();
    }
    *counts.entry(names[1]).or_default() += repeats;
    Ok(())
}

/// [`built_markets`]' counts on the static layer.
const MARKETS_STATIC: [&str; 2] = [
    "markets: Black Market stocks drawn (static layer)",
    "markets: their entries repeating another stock's on their map (static layer)",
];

/// [`built_markets`]' counts on the imported game.
const MARKETS_IMPORTED: [&str; 2] = [
    "markets: Black Market stocks drawn (imported)",
    "markets: their entries repeating another stock's on their map (imported)",
];

/// Counts the dwellings the game's build gives (E08 T94a; ADV-DWL-005, increment 10's design note
/// §5), on the static map built with [`SEED`]: the dwellings (`StaticMap::dwellings`), placed by
/// the map or random dwellings resolved (their setup object holds a [`Holds::RandomDwelling`]),
/// the resolved ones by class (216 to 218) and by the faction and level drawn (the first faction
/// of the set whose table has the type at a level of the range), those whose anchor moved (the
/// Angel Portal's shift) and those whose moved anchor lies past the right edge (x the map's width;
/// returned by name and anchor), the Refugee Camps (`StaticMap::camps`) and the dwellings owned at
/// the start. Checked (an error fails the map): the dwellings and the camps are the built objects
/// of their kinds in object order; each typed object of 216 to 218 holds a set and a range and is
/// resolved, its type its set's tables' at a level of its range, its anchor moved right by the
/// type's shift, its entrance (the first tile it is visited from) on the map (E08 T96b2).
fn built_dwellings(
    game: &GameState,
    raw: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    name: &str,
    built: &mut Built,
) -> Result<Vec<String>, String> {
    let adventure = game.adventure();
    let map = adventure.map();
    let part = rules.adventure();
    let kind = |ty: Option<ObjectTypeId>| ty.and_then(|ty| part.object_type(ty)).map(|ty| &ty.kind);
    let objects = map.objects();
    let of_kind = |dwelling: bool| -> Vec<usize> {
        objects
            .iter()
            .map(|o| kind(o.object_type))
            .enumerate()
            .filter(|(_, kind)| match kind {
                Some(ObjectKind::Dwelling { .. }) => dwelling,
                Some(ObjectKind::RefugeeCamp { .. }) => !dwelling,
                _ => false,
            })
            .map(|(index, _)| index)
            .collect()
    };
    let classes: Vec<u32> = placed(raw).map(|(_, class)| class).collect();
    if objects.len() != setup.objects.len()
        || classes.len() != setup.objects.len()
        || of_kind(true) != map.dwellings()
        || of_kind(false) != map.camps()
    {
        return Err(format!(
            "{name}: the built dwellings or camps are not the objects of their kinds"
        ));
    }
    let (counts, spread) = (&mut built.0, &mut built.1);
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    add("maps built", 1);
    add("dwellings", map.dwellings().len());
    add("Refugee Camps", map.camps().len());
    let owned = |index| usize::from(adventure.owner(index).is_some());
    add(
        "dwellings owned at the start",
        map.dwellings().iter().map(|&index| owned(index)).sum(),
    );
    let mut edge = Vec::new();
    for ((index, object), &class) in setup.objects.iter().enumerate().zip(&classes) {
        let at = |why: &str| {
            format!(
                "{name}: the random dwelling at {:?} (object {index}) {why}",
                object.anchor
            )
        };
        // E09 T11: one tied to a town takes the town's faction, here the static layer's (the
        // first faction with a town record).
        let town_faction = |town| {
            game.towns()
                .get(town)
                .map(h3_towns::Town::faction)
                .into_iter()
                .collect()
        };
        let (factions, low, high): (Vec<_>, _, _) = match &object.holds {
            Holds::RandomDwelling {
                factions,
                levels: (low, high),
            } => (factions.clone(), low, high),
            Holds::LinkedDwelling {
                town,
                levels: (low, high),
            } => {
                add("random dwellings tied to a town resolved", 1);
                (town_faction(*town), low, high)
            }
            _ => {
                if (216..=218).contains(&class) && object.object_type.is_some() {
                    return Err(at("holds no set and range"));
                }
                add(
                    "dwellings placed by the map",
                    usize::from(map.dwelling_index(index).is_some()),
                );
                continue;
            }
        };
        let resolved = &objects[index];
        let Some(ObjectKind::Dwelling { shift, .. }) = kind(resolved.object_type) else {
            return Err(at("is not resolved"));
        };
        let drawn = factions.iter().find_map(|&faction| {
            let row = part.random_dwelling(faction)?;
            (*low..=*high)
                .find(|&level| {
                    let place = usize::from(level).checked_sub(1);
                    place.and_then(|place| row.get(place)) == resolved.object_type.as_ref()
                })
                .map(|level| (faction.index(), level))
        });
        let anchor = object.anchor;
        let moved = Pos::new(
            anchor.x.saturating_add(u16::from(*shift)),
            anchor.y,
            anchor.level,
        );
        let Some((faction, level)) = drawn.filter(|_| resolved.anchor == moved) else {
            return Err(at(
                "is not a type of its set's tables at a level of its range, its anchor moved by \
                 the type's shift",
            ));
        };
        // E08 T96b2 (increment 10's design note §14): visited from a tile of the map.
        if resolved.entrance(map).is_none() {
            return Err(at("has no entrance on the map"));
        }
        let class = match class {
            216 => "random dwellings of class 216 resolved",
            217 => "random dwellings of class 217 resolved",
            218 => "random dwellings of class 218 resolved",
            _ => return Err(at("is of another class")),
        };
        spread.entry(faction).or_default()[usize::from(level - 1)] += 1;
        add(class, 1);
        add("random dwellings resolved", 1);
        add("resolved ones owned at the start", owned(index));
        add(
            "resolved with the anchor moved (the Angel Portal's shift)",
            usize::from(*shift != 0),
        );
        let past = resolved.anchor.x == map.width();
        add(
            "resolved with the moved anchor past the right edge",
            usize::from(past),
        );
        if past {
            edge.push(format!("{name} {:?}", resolved.anchor));
        }
    }
    Ok(edge)
}

/// Notes the map's typed objects of increment 10's classes as peaks (E08 T96b2, the most on one
/// map that the dwellings XL holds, increment 10's design note §14): the dwellings of class 17 and
/// of class 20, the random dwellings of 216 to 218 (since E09 T11 those tied to a town typed too)
/// and the Refugee Camps.
fn most_dwellings(raw: &RawMap, setup: &MapSetup, peaks: &mut Peaks, name: &str) {
    let mut counts = [0; 4];
    for ((_, class), object) in placed(raw).zip(&setup.objects) {
        let slot = match class {
            17 => 0,
            20 => 1,
            216..=218 => 2,
            78 => 3,
            _ => continue,
        };
        counts[slot] += usize::from(object.object_type.is_some());
    }
    let what = [
        "dwellings of class 17 on a map",
        "dwellings of class 20 on a map",
        "random dwellings typed on a map",
        "Refugee Camps on a map",
    ];
    for (what, n) in what.into_iter().zip(counts) {
        peaks.note(what, n, name);
    }
}

/// Counts the dwellings' and the Refugee Camps' weeks the game's build gives (E08 T94b;
/// ADV-DWL-002, ADV-DWL-003, ADV-RFG-001, increment 10's design note §6, §9), on the state built
/// with [`SEED`]: the dwellings with guards, their guard stacks and creatures, the camps drawn and
/// their draws by the drawn creature's level. Checked (an error fails the map): the state's
/// dwellings' and camps' invariants hold (`check_dwellings`, `check_camps`); each dwelling's
/// counts are its kind's creatures' growths in creature order, its guards one stack for each of
/// its creatures of the part's guard level or more, in creature order from slot 0, of
/// [`GUARD_FACTOR`] times its growth, and so are the kind's derived full guards; each camp holds a
/// creature of its levels' random set, its count that creature's growth.
fn built_weeks(
    game: &GameState,
    rules: &GameRuleset,
    name: &str,
    weeks: &mut Weeks,
) -> Result<(), String> {
    let adventure = game.adventure();
    let map = adventure.map();
    let (core, part) = (rules.core(), rules.adventure());
    let objects = map.objects();
    let kind = |index: usize| {
        objects[index]
            .object_type
            .and_then(|ty| part.object_type(ty))
            .map(|ty| &ty.kind)
    };
    let at = |index: usize, what: &str, why: &str| {
        format!(
            "{name}: the {what} at {:?} (object {index}) {why}",
            objects[index].anchor
        )
    };
    let growth = |creature| core.creature(creature).map(|c| u32::from(c.growth));
    let Some(params) = part.params().dwellings() else {
        return Err(format!("{name}: the part has no dwellings' parameters"));
    };
    if !adventure.check_dwellings() || !adventure.check_camps(core, part) {
        return Err(format!(
            "{name}: the built dwellings' or camps' weeks break their invariants"
        ));
    }
    let (counts, by_level) = (&mut weeks.0, &mut weeks.1);
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    for &index in map.dwellings() {
        let Some(ObjectKind::Dwelling {
            creatures, guards, ..
        }) = kind(index)
        else {
            return Err(at(index, "dwelling", "is not of a dwelling's kind"));
        };
        let growths: Option<Vec<u32>> = creatures.iter().map(|&c| growth(c)).collect();
        if growths.as_deref() != adventure.dwelling_counts(index) {
            return Err(at(
                index,
                "dwelling",
                "does not hold its creatures' growths",
            ));
        }
        let full: Vec<(CreatureTypeId, u32)> = creatures
            .iter()
            .filter(|&&c| {
                core.creature(c)
                    .is_some_and(|c| c.level >= params.guard_level)
            })
            .map(|&c| (c, GUARD_FACTOR * growth(c).unwrap_or(0)))
            .collect();
        let stood: Vec<(u8, CreatureTypeId, u32)> = adventure
            .dwelling_guards(index)
            .iter()
            .map(|stack| (stack.slot, stack.creature, stack.count))
            .collect();
        let slotted: Vec<(u8, CreatureTypeId, u32)> = (0..)
            .zip(&full)
            .map(|(slot, &(creature, count))| (slot, creature, count))
            .collect();
        if *guards != full || stood != slotted {
            return Err(at(
                index,
                "dwelling",
                "is not guarded by a stack of 3 times the growth of each of its creatures of the \
                 guard level or more, in creature order",
            ));
        }
        add("dwellings with guards", usize::from(!full.is_empty()));
        add("dwellings' guard stacks", full.len());
        let guarding: u32 = full.iter().map(|&(_, count)| count).sum();
        add("dwellings' guards (creatures)", guarding as usize);
    }
    for &index in map.camps() {
        let Some(ObjectKind::RefugeeCamp { levels }) = kind(index) else {
            return Err(at(index, "Refugee Camp", "is not of a camp's kind"));
        };
        let drawn = adventure.camp(index).and_then(|(creature, count)| {
            let info = core.creature(creature)?;
            let place = usize::from(info.level).checked_sub(1)?;
            part.random_monsters(core, *levels)
                .any(|c| c == creature)
                .then_some((place, count == u32::from(info.growth)))
        });
        let Some((place, true)) = drawn else {
            return Err(at(
                index,
                "Refugee Camp",
                "holds no creature of its levels' random set, its growth the count",
            ));
        };
        let Some(level) = by_level.get_mut(place) else {
            return Err(at(
                index,
                "Refugee Camp",
                "holds a creature past the levels",
            ));
        };
        *level += 1;
        add("Refugee Camps drawn", 1);
    }
    Ok(())
}

/// Why the game refuses `setup` (E08 T94a): `error`, and when a random dwelling's tiles refuse it,
/// counted in `built` by the reason and named so: a hero on one
/// (`SetupError::RandomDwellingTile`), or a boat the same setup without its random dwellings does
/// not refuse (`SetupError::Boat`).
fn refusal(
    rules: &GameRuleset,
    setup: &GameSetup,
    error: GameSetupError,
    built: &mut Built,
) -> String {
    let why = match error {
        GameSetupError::Adventure(SetupError::RandomDwellingTile { .. }) => Some(REFUSED_HERO),
        GameSetupError::Adventure(SetupError::Boat(_)) => {
            let mut without = setup.clone();
            without
                .map
                .objects
                .retain(|o| !matches!(o.holds, Holds::RandomDwelling { .. }));
            (GameState::new(rules, &without, SEED).err() != Some(error)).then_some(REFUSED_BOAT)
        }
        _ => None,
    };
    match why {
        Some(why) => {
            *built.0.entry(why).or_default() += 1;
            format!("{error} ({why})")
        }
        None => error.to_string(),
    }
}

/// Counts increment 9's objects and the timed events (E08 T83a): the mines, those owned at
/// load, the abandoned mines by the size of their set, the Lighthouses and the Shipyards (owned
/// at load), the weekly objects by kind; the timed events, those for no player that plays and
/// those that repeat.
fn economy(
    map: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    add: &mut impl FnMut(&'static str, usize),
) {
    for object in &setup.objects {
        let Some(ty) = object
            .object_type
            .and_then(|ty| rules.adventure().object_type(ty))
        else {
            continue;
        };
        let owned = usize::from(object.owner.is_some());
        match &ty.kind {
            ObjectKind::Mine { .. } => {
                add("economy: mines", 1);
                add("economy: mines owned at load", owned);
            }
            ObjectKind::AbandonedMine { .. } => {
                add("economy: abandoned mines", 1);
                let size = match &object.holds {
                    Holds::Resources(set) => set.len(),
                    _ => 0,
                };
                let sizes = [
                    "economy: abandoned mines of 1 resource",
                    "economy: abandoned mines of 2 to 6 resources",
                    "economy: abandoned mines of all 7 resources",
                ];
                add(sizes[usize::from(size > 1) + usize::from(size > 6)], 1);
            }
            ObjectKind::Lighthouse { .. } => {
                add("economy: Lighthouses", 1);
                add("economy: Lighthouses owned at load", owned);
            }
            ObjectKind::Shipyard { .. } => {
                add("economy: Shipyards", 1);
                add("economy: Shipyards owned at load", owned);
            }
            ObjectKind::Windmill { .. } => add("economy: Windmills", 1),
            ObjectKind::WaterWheel { .. } => add("economy: Water Wheels", 1),
            ObjectKind::Garden { .. } => add("economy: Mystical Gardens", 1),
            // E09 T8a1: the towns typed, their owners at load and formations.
            ObjectKind::Town { .. } => {
                add("E09 towns: typed", 1);
                add("E09 towns: owned at load", owned);
                let tight = Holds::Town {
                    formation: Formation::Tight,
                };
                add(
                    "E09 towns: a tight formation",
                    usize::from(object.holds == tight),
                );
            }
            _ => {}
        }
    }
    let playing = map
        .players
        .iter()
        .zip(0..)
        .filter(|(player, _)| player.human || player.computer)
        .fold(0u8, |bits, (_, colour)| bits | 1 << colour);
    add("timed events", map.events.len());
    add(
        "timed events for no player that plays",
        map.events
            .iter()
            .filter(|e| e.players & playing == 0)
            .count(),
    );
    add(
        "timed events that repeat",
        map.events.iter().filter(|e| e.interval != 0).count(),
    );
}

/// Counts increment 10's dwellings (E08 T93b, increment 10's design note §3, §4): the dwellings
/// (17, 20) and the Refugee Camps (78) typed by class, the random dwellings (216 to 218) typed by
/// class, those with a faction set (the survey: 206), and those
/// tied to a town, holding it since E09 T11 (map import v20; ADV-STUB-13 before), with those tied
/// to a random town (the survey: about 1 397, all to random towns), and the identifiers more than
/// one town has (the import takes the last town's); since E08 T97b1 the typed ones entered from
/// water (imported since map import v19, ADV-OWN-002).
fn dwellings(
    map: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    add: &mut impl FnMut(&'static str, usize),
) {
    let random_towns: BTreeSet<u32> = placed(map)
        .filter(|&(_, class)| class == 77)
        .filter_map(|(object, _)| match &object.body {
            Body::Town(town) => town.identifier,
            _ => None,
        })
        .collect();
    let mut shared: BTreeMap<u32, usize> = BTreeMap::new();
    for (object, _) in placed(map).filter(|&(_, class)| matches!(class, 77 | 98)) {
        if let Body::Town(town) = &object.body
            && let Some(identifier) = town.identifier
        {
            *shared.entry(identifier).or_default() += 1;
        }
    }
    add(
        "towns: identifiers more than one town has (E09 T11)",
        shared.values().filter(|&&n| n > 1).count(),
    );
    for ((object, class), entry) in placed(map).zip(&setup.objects) {
        let typed = entry.object_type.is_some();
        let what = match class {
            17 => "dwellings: class 17 typed",
            20 => "dwellings: class 20 typed",
            78 => "dwellings: Refugee Camps (78) typed",
            216 => "dwellings: random dwellings of class 216 typed",
            217 => "dwellings: random dwellings of class 217 typed",
            218 => "dwellings: random dwellings of class 218 typed",
            _ => continue,
        };
        add(what, usize::from(typed));
        let afloat = entry.visitable.offsets().any(|(column, row)| {
            let (Some(x), Some(y)) = (
                entry.anchor.x.checked_sub(u16::from(column)),
                entry.anchor.y.checked_sub(u16::from(row)),
            ) else {
                return false;
            };
            let index = (usize::from(entry.anchor.level) * usize::from(setup.height)
                + usize::from(y))
                * usize::from(setup.width)
                + usize::from(x);
            setup.tiles.get(index).is_some_and(|t| {
                matches!(
                    rules.adventure().passage(t.terrain),
                    Some(h3_adventure::Passage::Water(_))
                )
            })
        });
        add(
            "dwellings: typed ones entered from water (E08 T97b1)",
            usize::from(typed && afloat),
        );
        let Body::RandomDwelling(body) = &object.body else {
            continue;
        };
        match (&body.faction, &entry.holds) {
            (Some((0, _)), _) => add("dwellings: random dwellings with a faction set", 1),
            (Some((town, _)), Holds::LinkedDwelling { .. }) => {
                add(
                    "dwellings: random dwellings tied to a town (holding it, E09 T11)",
                    1,
                );
                add(
                    "dwellings: random dwellings tied to a random town",
                    usize::from(random_towns.contains(town)),
                );
            }
            _ => {}
        }
    }
}

/// An RoE map's dwellings under the base pack alone (E08 T93b, increment 10's design note §3):
/// its static layer must import with the RoE ruleset (`base`), each of its dwellings (17, 20)
/// typed, so none takes a type AB added; the maps and the dwellings by class counted (the survey:
/// 49 RoE maps; of class 17 695 on 44, of class 20 14 on 10).
fn roe(
    map: &RawMap,
    base: &GameRuleset,
    add: &mut impl FnMut(&'static str, usize),
) -> Result<(), String> {
    let setup = import_map(map, base).map_err(|e| format!("under the base pack alone: {e}"))?;
    let (mut all, mut typed) = (0, 0);
    for ((_, class), entry) in placed(map).zip(&setup.objects) {
        let what = match class {
            17 => "dwellings: RoE maps' class 17 typed with the base pack alone",
            20 => "dwellings: RoE maps' class 20 typed with the base pack alone",
            _ => continue,
        };
        all += 1;
        let one = usize::from(entry.object_type.is_some());
        typed += one;
        add(what, one);
    }
    add("dwellings: RoE maps imported with the base pack alone", 1);
    add(
        "dwellings: RoE maps' dwellings (17, 20) typed with the base pack alone",
        typed,
    );
    if typed == all {
        Ok(())
    } else {
        Err(format!(
            "under the base pack alone: {} of its {all} dwellings (17, 20) untyped",
            all - typed
        ))
    }
}

/// Counts the events (E08 T62b2, ADV-OBJ-007): how many, those that fire for a computer, those
/// removed after they fire, those whose template has other than one visitable tile, and the
/// tiles they lie on that are another object's visitable or blocked tile, another event's, water,
/// or within one step of a monster's visitable tile on its level (a guard may stand there).
fn events(setup: &MapSetup, rules: &GameRuleset, add: &mut impl FnMut(&'static str, usize)) {
    let part = rules.adventure();
    let kind = |o: &h3_adventure::ObjectSetup| {
        o.object_type
            .and_then(|id| part.object_type(id))
            .map(|ty| &ty.kind)
    };
    let tiles = |o: &h3_adventure::ObjectSetup, mask: h3_adventure::TileMask| {
        let anchor = o.anchor;
        mask.offsets()
            .filter_map(move |(column, row)| {
                let x = anchor.x.checked_sub(u16::from(column))?;
                let y = anchor.y.checked_sub(u16::from(row))?;
                Some((anchor.level, y, x))
            })
            .collect::<Vec<_>>()
    };
    let is_event = |o: &h3_adventure::ObjectSetup| matches!(kind(o), Some(ObjectKind::Event));
    let mut visited = BTreeMap::<(u8, u16, u16), usize>::new();
    let mut blocked = BTreeMap::<(u8, u16, u16), usize>::new();
    let mut monsters = Vec::new();
    for o in &setup.objects {
        if is_event(o) {
            add(
                "events whose template blocks a tile",
                usize::from(o.blocked.bits() != 0),
            );
            continue;
        }
        for at in tiles(o, o.blocked) {
            *blocked.entry(at).or_default() += 1;
        }
        {
            for at in tiles(o, o.visitable) {
                *visited.entry(at).or_default() += 1;
                if o.monster.is_some() {
                    monsters.push(at);
                }
            }
        }
    }
    let mut lying = BTreeMap::<(u8, u16, u16), usize>::new();
    for o in setup.objects.iter().filter(|o| is_event(o)) {
        let Holds::Event(event) = &o.holds else {
            continue;
        };
        add("events", 1);
        add(
            "events that fire for a computer",
            usize::from(event.computer),
        );
        add("events removed after they fire", usize::from(event.remove));
        add("events with guards", usize::from(o.guards.is_some()));
        let on = tiles(o, o.visitable);
        add(
            "events with other than one visitable tile",
            usize::from(on.len() != 1),
        );
        for at in on {
            *lying.entry(at).or_default() += 1;
            add(
                "events on another object's visitable tile",
                usize::from(visited.contains_key(&at)),
            );
            add(
                "events on another object's blocked tile",
                usize::from(blocked.contains_key(&at)),
            );
            let (level, y, x) = at;
            let side = setup.width;
            let index = (usize::from(level) * usize::from(setup.height) + usize::from(y))
                * usize::from(side)
                + usize::from(x);
            let water = setup.tiles.get(index).is_some_and(|t| {
                matches!(
                    part.passage(t.terrain),
                    Some(h3_adventure::Passage::Water(_))
                )
            });
            add("events on water", usize::from(water));
            let near = monsters
                .iter()
                .any(|&(l, my, mx)| l == level && my.abs_diff(y) <= 1 && mx.abs_diff(x) <= 1);
            add("events within one step of a monster", usize::from(near));
        }
    }
    add(
        "tiles two or more events lie on",
        lying.values().filter(|&&n| n > 1).count(),
    );
}

/// The object classes the static layer leaves out (hero, random hero, hero placeholder), as
/// `h3_map::import_map` does.
const HERO_CLASSES: [u32; 3] = [34, 70, 214];

/// The boat's class: the setup lists boats apart (E08 T72).
const BOAT: u32 = 8;

/// The Grail object's class: the setup's Grail, no object (E09 T77b, map import v34).
const GRAIL: u32 = 36;

/// The map's objects the static layer places, in its order, with their classes: all but the
/// heroes, (since E08 T93b, which needs the order) the boats and (since E09 T77b) the Grail.
fn placed(map: &RawMap) -> impl Iterator<Item = (&Object, u32)> {
    map.objects
        .iter()
        .filter_map(|o| {
            let template = map.templates.get(usize::try_from(o.template).ok()?)?;
            Some((o, template.class))
        })
        .filter(|(_, class)| !HERO_CLASSES.contains(class) && *class != BOAT && *class != GRAIL)
}

/// How many tiles of the static layer objects are visited from, and each one that is the
/// visitable tile of two or more objects, with the objects' classes in map order.
fn stacked(map: &RawMap, setup: &MapSetup) -> (usize, Vec<Vec<u32>>) {
    let classes = placed(map).map(|(_, class)| class);
    let mut tiles = BTreeMap::<(u8, u16, u16), Vec<u32>>::new();
    for (object, class) in setup.objects.iter().zip(classes) {
        let anchor = object.anchor;
        for (column, row) in object.visitable.offsets() {
            let x = anchor.x.checked_sub(u16::from(column));
            let y = anchor.y.checked_sub(u16::from(row));
            if let (Some(x), Some(y)) = (x, y) {
                tiles.entry((anchor.level, y, x)).or_default().push(class);
            }
        }
    }
    let visitable = tiles.len();
    let stacked = tiles
        .into_values()
        .filter(|classes| classes.len() > 1)
        .collect();
    (visitable, stacked)
}

/// The census's keys of the twins unlike the first of their type and anchor, and of those of a
/// kind something names (E08 T113b, [`twins`]).
const TWINS_UNLIKE: &str = "typed objects of one type on one anchor unlike the first";
const TWINS_NAMED: &str =
    "typed objects of one type on one anchor not a ground, sea ground or hole";

/// How many typed objects of the static layer share their type and anchor with an earlier one (a
/// random resource counted by its random type, before the draw); since E08 T113b (decision 320)
/// also how many of them differ from the first in any field (masks, drawn tiles, holds), and how
/// many are of a kind other than the grounds, the grounds of the sea and the holes (which nothing
/// names: `SetupError::SharedAnchor` refuses the rest).
fn twins(setup: &MapSetup, rules: &GameRuleset) -> (usize, usize, usize) {
    let mut first = BTreeMap::<_, &h3_adventure::ObjectSetup>::new();
    let (mut twins, mut unlike, mut named) = (0, 0, 0);
    for object in &setup.objects {
        if let Some(object_type) = object.object_type {
            let anchor = object.anchor;
            let key = (object_type, anchor.level, anchor.y, anchor.x);
            match first.get(&key) {
                None => {
                    first.insert(key, object);
                }
                Some(earlier) => {
                    twins += 1;
                    unlike += usize::from(*earlier != object);
                    let ground = rules
                        .adventure()
                        .object_type(object_type)
                        .is_some_and(|ty| {
                            matches!(
                                ty.kind,
                                ObjectKind::Ground { .. }
                                    | ObjectKind::SeaGround
                                    | ObjectKind::Hole
                            )
                        });
                    named += usize::from(!ground);
                }
            }
        }
    }
    (twins, unlike, named)
}

fn note(map: &RawMap, peaks: &mut Peaks, name: &str) {
    let mut texts: Vec<&Text> = vec![&map.header.name, &map.header.description];
    for r in &map.rumors {
        texts.extend([&r.name, &r.text]);
    }
    for d in map
        .players
        .iter()
        .filter_map(|p: &Player| p.details.as_ref())
    {
        peaks.note("player heroes", d.heroes.len(), name);
        texts.extend(d.heroes.iter().map(|h| &h.name));
    }
    peaks.note("placeholders", map.placeholders.len(), name);
    peaks.note("disposed heroes", map.disposed_heroes.len(), name);
    peaks.note("rumors", map.rumors.len(), name);
    peaks.note("custom heroes", map.custom_heroes.len(), name);
    let hero =
        |peaks: &mut Peaks, skills: Option<&Vec<(u8, u8)>>, artifacts: Option<&Artifacts>| {
            peaks.note("secondary skills", skills.map_or(0, Vec::len), name);
            peaks.note("backpack", artifacts.map_or(0, |a| a.backpack.len()), name);
        };
    for h in &map.custom_heroes {
        hero(peaks, h.secondary_skills.as_ref(), h.artifacts.as_ref());
        texts.extend(h.biography.as_ref());
    }
    for o in &map.objects {
        *peaks.1.entry(kind(&o.body)).or_default() += 1;
        match &o.body {
            Body::Hero(h) => {
                hero(peaks, h.secondary_skills.as_ref(), h.artifacts.as_ref());
                texts.extend(h.name.iter().chain(h.biography.iter()));
            }
            Body::Event(e) => texts.extend(e.message.as_ref().map(|m| &m.text)),
            Body::Pandora { message, .. }
            | Body::Artifact(message)
            | Body::Scroll { message, .. }
            | Body::Resource { message, .. } => texts.extend(message.as_ref().map(|m| &m.text)),
            Body::Monster(m) => texts.extend(m.treasure.as_ref().map(|t| &t.text)),
            Body::Sign(t) => texts.push(t),
            Body::SeerHut(Some(SeerTask { quest, .. })) | Body::QuestGuard(Some(quest)) => {
                texts.extend([&quest.first_visit, &quest.next_visit, &quest.completed]);
            }
            Body::Town(t) => {
                peaks.note("town events", t.events.len(), name);
                texts.extend(t.name.iter());
                for e in &t.events {
                    texts.extend([&e.event.name, &e.event.message]);
                }
            }
            _ => {}
        }
    }
    for e in &map.events {
        texts.extend([&e.name, &e.message]);
    }
    peaks.note("templates", map.templates.len(), name);
    peaks.note("objects", map.objects.len(), name);
    peaks.note("timed events", map.events.len(), name);
    let longest = texts.iter().map(|t| t.as_bytes().len()).max().unwrap_or(0);
    peaks.note("string", longest, name);
}

/// The body's kind, for the summary.
const fn kind(body: &Body) -> &'static str {
    match body {
        Body::None => "none",
        Body::Event(_) => "event",
        Body::Hero(_) => "hero",
        Body::Monster(_) => "monster",
        Body::Sign(_) => "sign",
        Body::SeerHut(_) => "seer hut",
        Body::WitchHut(_) => "witch hut",
        Body::Scholar { .. } => "scholar",
        Body::Garrison { .. } => "garrison",
        Body::Artifact(_) => "artifact",
        Body::Scroll { .. } => "scroll",
        Body::Resource { .. } => "resource",
        Body::Town(_) => "town",
        Body::Mine { .. } => "mine",
        Body::AbandonedMine(_) => "abandoned mine",
        Body::Owned { .. } => "owned",
        Body::RandomDwelling(_) => "random dwelling",
        Body::Shrine { .. } => "shrine",
        Body::Pandora { .. } => "pandora",
        Body::Grail { .. } => "grail",
        Body::QuestGuard(_) => "quest guard",
        Body::HeroPlaceholder { .. } => "hero placeholder",
    }
}

/// The census of the town events played (E09 T19c2, [`played_town_events`]; exit criterion 6,
/// design §32): its counts, the maps by the days played, and the survey's order's counts
/// ([`survey_order`]).
#[derive(Default)]
struct TownEvents(
    BTreeMap<&'static str, usize>,
    BTreeMap<u32, usize>,
    BTreeMap<&'static str, usize>,
);

/// The survey's census of the town events' buildings in the fixed towns (survey
/// `E09-construction.md` §10: the reading's rules, the events in day order, no build of the
/// owner's between): built, skipped as standing, built without a requirement. [`main`] checks
/// [`survey_order`]'s against it.
const SURVEY_TOWN_EVENTS: (usize, usize, usize) = (57, 30, 27);

/// The days every map is played by `EndTurn` alone (E09 T19c2, [`played_town_events`]): its first
/// week and the week's step; a map whose owned towns' events fire later plays on to their last
/// first day, a repeating one's to its second firing.
const PLAYED_DAYS: u32 = 8;

/// What one firing of a town event does to its town's record (E09 T19c2, [`fire`]): the
/// event's buildings of the faction's record, each counted once by what became of it.
#[derive(Default)]
struct Fired {
    /// Its buildings built, in index order, each with whether a requirement was not ever built.
    built: Vec<(h3_towns::BuildingId, bool)>,
    /// Its buildings ever built before it fired, or built by an earlier one of its own.
    standing: usize,
    /// Its buildings another of its own supersedes (the Fort beside the Castle).
    superseded: usize,
    /// Its Shipyards in a town without water (TWN-SET-011).
    shipyards: usize,
}

/// Fires `event` on `town` as the game's turn start does (TWN-EVT-003: `h3_towns::event_buildings`
/// with the town's water, each building built through `h3_towns::built_with` unless standing by
/// its turn), the census's own walk of the rule, and returns the town after it with what each of
/// the event's buildings came to.
fn fire(
    town: &h3_towns::Town,
    part: &h3_towns::TownRuleset,
    event: &h3_towns::TownEvent,
    water: bool,
) -> Result<(h3_towns::Town, Fired), String> {
    let record = part
        .town(town.faction())
        .ok_or("a town of a faction without a record")?;
    let builds = h3_towns::event_buildings(town, part, event, water);
    let mut fired = Fired::default();
    let mut now = town.clone();
    for id in event.buildings.iter() {
        let building = record
            .building(id)
            .ok_or("an event's building off its record")?;
        if town.built().contains(id) {
            fired.standing += 1;
        } else if !builds.contains(id) {
            if building.roles.shipyard && !water {
                fired.shipyards += 1;
            } else {
                fired.superseded += 1;
            }
        } else if now.built().contains(id) {
            fired.standing += 1;
        } else {
            let missing = !building.requires.difference(now.built()).is_empty();
            let built = h3_towns::built_with(&now, part, id).ok_or("a build off the record")?;
            now = h3_towns::Town::new(now.faction(), built, now.forbidden());
            fired.built.push((id, missing));
        }
    }
    Ok((now, fired))
}

/// Adds a firing's counts to the census under `keys` (built, standing, superseded, Shipyards
/// without water, built without a requirement).
fn count_fired(fired: &Fired, keys: [&'static str; 5], add: &mut impl FnMut(&'static str, usize)) {
    add(keys[0], fired.built.len());
    add(keys[1], fired.standing);
    add(keys[2], fired.superseded);
    add(keys[3], fired.shipyards);
    add(
        keys[4],
        fired.built.iter().filter(|&&(_, missing)| missing).count(),
    );
}

/// The survey's order (survey `E09-construction.md` §10, T12b's census): every event of every
/// fixed town (a town of a fixed faction), owned or not and for whatever player, once each in day
/// order (its first day, then the town's list), from the town's record at the start, no build of
/// the owner's between; each of its buildings of the faction's record in index order (the
/// original's id order, `town_events_apply` 0x5BFEB0) built one by one unless ever built by its
/// turn, a building another of its own supersedes too (the Fort before the Castle), and counted
/// built without a requirement when one of its direct requirements is not ever built then (the
/// executable's lists: the part's closed `requires` less what those requirements require). The
/// counts that [`main`] checks against [`SURVEY_TOWN_EVENTS`]. Checked (an error fails the map):
/// after each event the town's ever-built set is the game's walk's ([`fire`], which builds the
/// superseding building alone and tests the closed requirements).
fn survey_order(
    town: &h3_towns::Town,
    events: &[h3_towns::TownEvent],
    part: &h3_towns::TownRuleset,
    water: bool,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Result<(), String> {
    let record = part
        .town(town.faction())
        .ok_or("a town of a faction without a record")?;
    // A building's direct requirements: its closed ones less what those require.
    let direct = |building: &h3_towns::Building| {
        let implied = (building.requires.iter())
            .filter_map(|id| record.building(id))
            .fold(h3_towns::BuildingSet::EMPTY, |set, r| set.union(r.requires));
        building.requires.difference(implied)
    };
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    let mut order: Vec<(u16, usize)> = (events.iter().enumerate())
        .map(|(place, event)| (event.first_day, place))
        .collect();
    order.sort_unstable();
    let mut now = town.clone();
    for (_, place) in order {
        let event = &events[place];
        let (walked, _) = fire(&now, part, event, water)?;
        for id in event.buildings.iter() {
            let building = record
                .building(id)
                .ok_or("an event's building off its record")?;
            if now.built().contains(id) {
                add("skipped as standing", 1);
                continue;
            }
            add("built", 1);
            let missing = !direct(building).difference(now.built()).is_empty();
            add("built without a requirement", usize::from(missing));
            let built = h3_towns::built_with(&now, part, id).ok_or("a build off the record")?;
            now = h3_towns::Town::new(now.faction(), built, now.forbidden());
        }
        if now.built() != walked.built() {
            return Err(format!(
                "a town event's buildings one by one differ from the game's walk: {:?}, {:?}",
                now.built(),
                walked.built()
            ));
        }
    }
    Ok(())
}

/// The town events a game fired by `EndTurn` alone (E09 T19c2; TWN-EVT-001 to -004, exit
/// criterion 6, design §32): the map played to [`PLAYED_DAYS`], or on to the last first day of
/// the events of its owned towns that name their owner and its kind (a repeating one to its
/// second firing); checked (an error fails the map) against the census's own walk of the rules
/// ([`fire`]) from the towns' records before their events (the game built again without them):
/// the events fired by day, town and place (day 1's of the first group inside the build,
/// `GameState::town_events_at_start`), the buildings built after the build by day, town, event
/// and building (`TownBuilt`), and the first group's towns' records after the build. Counts the
/// events by why they fire or not, the firings by what they carry, and their buildings by what
/// became of each; with [`survey_order`]'s counts of the fixed towns.
fn played_town_events(
    setup: &GameSetup,
    mut game: GameState,
    rules: &GameRuleset,
    census: &mut TownEvents,
) -> Result<(), String> {
    let part = rules.towns();
    let first = game.turn_group().to_vec();
    let towns = u16::try_from(game.towns().len()).map_err(|_| "too many towns")?;
    let has_events = setup.towns.iter().any(|town| !town.events.is_empty());
    // The towns before their day-1 events: the same game built without the towns' events (the
    // events move no draw, so every town takes the same faction; checked).
    let quiet = if has_events {
        let mut quiet = setup.clone();
        for town in &mut quiet.towns {
            town.events.clear();
        }
        Some(GameState::new(rules, &quiet, SEED).map_err(|e| format!("without events: {e:?}"))?)
    } else {
        None
    };
    // Each town with events: its record before them, its water, its owner and kind at the start.
    let mut starts = Vec::new();
    for (town, place) in (0..towns).map(TownId::new).zip(&setup.towns) {
        let (Some(quiet), Some(statics)) = (&quiet, game.towns().town_static(town)) else {
            continue;
        };
        if statics.events.is_empty() {
            continue;
        }
        let before = (quiet.towns().get(town).cloned()).ok_or("a town without a record")?;
        if Some(before.faction()) != game.towns().get(town).map(h3_towns::Town::faction) {
            return Err(format!(
                "town {}: another faction without events",
                town.raw()
            ));
        }
        let map = game.adventure().map();
        let water = map.town_boat_spot(town).is_some();
        let owner = map
            .town_object(town)
            .and_then(|o| game.adventure().owner(o));
        let fixed = matches!(place.faction, TownFaction::Fixed(_));
        if fixed {
            survey_order(&before, &statics.events, part, water, &mut census.2)?;
        }
        starts.push((town, before, statics.events.clone(), water, owner, fixed));
    }
    // The days played: the week, or on to the last first day of an event that fires.
    let mut days = PLAYED_DAYS;
    let counts = &mut census.0;
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    for (_, _, events, _, owner, _) in &starts {
        for event in events {
            add("town events", 1);
            let Some(owner) = *owner else {
                add(
                    "town events of a neutral town (none fires without a capture)",
                    1,
                );
                continue;
            };
            let human = game.human(owner).ok_or("an owner not in the game")?;
            let timing = timing(event);
            if !event.players.contains(&owner) {
                add("town events not naming their town's owner", 1);
            } else if !timing.fires(owner, human, u32::from(event.first_day)) {
                add("town events naming the owner, not its kind", 1);
            } else {
                add("town events that fire", 1);
                days = days.max(u32::from(event.first_day) + u32::from(event.interval));
            }
        }
    }
    // The census's walk of the rules over those days.
    let mut expected_fired = Vec::new();
    let mut expected_built = Vec::new();
    for (town, before, events, water, owner, fixed) in starts {
        let Some(owner) = owner else { continue };
        let human = game.human(owner).ok_or("an owner not in the game")?;
        let mut now = before;
        for day in 1..=days {
            for (event, place) in events.iter().zip(0u16..) {
                if !timing(event).fires(owner, human, day) {
                    continue;
                }
                expected_fired.push((day, town, place));
                add("firings", 1);
                add(
                    "firings giving or taking resources",
                    usize::from(!event.resources.is_empty()),
                );
                add(
                    "firings with buildings",
                    usize::from(!event.buildings.is_empty()),
                );
                let creatures = event.creatures.iter().any(|&n| n > 0);
                add("firings with creatures", usize::from(creatures));
                add(
                    "firings with a message alone",
                    usize::from(
                        event.resources.is_empty() && event.buildings.is_empty() && !creatures,
                    ),
                );
                let (after, fired) = fire(&now, part, event, water)?;
                let keys = if fixed {
                    [
                        "fixed towns: built",
                        "fixed towns: skipped as standing",
                        "fixed towns: superseded by another of the event's",
                        "fixed towns: Shipyards without water",
                        "fixed towns: built without a requirement",
                    ]
                } else {
                    [
                        "random towns: built",
                        "random towns: skipped as standing",
                        "random towns: superseded by another of the event's",
                        "random towns: Shipyards without water",
                        "random towns: built without a requirement",
                    ]
                };
                count_fired(&fired, keys, &mut add);
                let inside = day == 1 && first.contains(&owner);
                add(
                    "built inside the build (day 1, the first group)",
                    fired.built.len() * usize::from(inside),
                );
                if !inside {
                    let built = fired.built.iter().map(|&(id, _)| (day, town, place, id));
                    expected_built.extend(built);
                }
                now = after;
            }
            if day == 1 && first.contains(&owner) {
                let built = game.towns().get(town).map(h3_towns::Town::built);
                if built != Some(now.built()) {
                    return Err(format!(
                        "town {}: the build's day-1 events built otherwise",
                        town.raw()
                    ));
                }
            }
        }
    }
    // The play: `EndTurn` alone until the day after the last, the first group's events inside
    // the build, every other's told.
    let mut fired: Vec<(u32, TownId, u16)> = (first.iter())
        .flat_map(|&player| game.town_events_at_start(player))
        .map(|(town, place)| (1, town, place))
        .collect();
    let mut built = Vec::new();
    let mut sink = Vec::new();
    while game.day() <= days {
        let day = game.day();
        let player = (game.turn_group().iter().copied())
            .find(|&player| game.is_acting(player))
            .ok_or_else(|| format!("day {day}: no player acting"))?;
        let end = h3_game::apply(
            &mut game,
            rules,
            Actor::Player(player),
            GameCommand::EndTurn,
            &mut sink,
        );
        end.map_err(|e| format!("day {day}: EndTurn refused: {e:?}"))?;
        let day = game.day();
        for event in sink.drain(..) {
            match event {
                GameEvent::TownEventFired { town, event, .. } if day <= days => {
                    fired.push((day, town, event));
                }
                GameEvent::TownBuilt {
                    town,
                    building,
                    event: Some(place),
                    ..
                } if day <= days => {
                    built.push((day, town, place, building));
                }
                _ => {}
            }
        }
    }
    fired.sort_unstable();
    expected_fired.sort_unstable();
    built.sort_unstable();
    expected_built.sort_unstable();
    if fired != expected_fired {
        return Err(format!(
            "the town events fired {fired:?}, the rules' walk {expected_fired:?}"
        ));
    }
    if built != expected_built {
        return Err(format!(
            "the town events built {built:?}, the rules' walk {expected_built:?}"
        ));
    }
    add("maps played", 1);
    add("maps played with town events", usize::from(has_events));
    *census.1.entry(days).or_default() += 1;
    Ok(())
}

/// A town event's day test, the map's timed events' (GAM-CAL-004, TWN-EVT-001): the game's own
/// [`TimedEventSetup::fires`].
fn timing(event: &h3_towns::TownEvent) -> TimedEventSetup {
    TimedEventSetup {
        players: event.players.clone(),
        human: event.human,
        computer: event.computer,
        first_day: event.first_day,
        interval: event.interval,
        resources: Vec::new(),
        message: 0,
    }
}

/// Prints the census of the town events played (E09 T19c2, [`played_town_events`]) and checks
/// [`survey_order`]'s counts against the survey's ([`SURVEY_TOWN_EVENTS`]): the differences.
fn town_event_differences(census: &TownEvents) -> usize {
    println!(
        "  the town events played by EndTurn alone (seed {SEED}), checked against the rules' walk:"
    );
    for (what, n) in &census.0 {
        println!("    {what}: {n}");
    }
    let days: Vec<String> = (census.1.iter())
        .map(|(days, maps)| format!("{days} days {maps}"))
        .collect();
    println!("    maps by the days played: {}", days.join(", "));
    println!(
        "  the fixed towns' town events in the survey's order (every event once, day order, each \
         building one by one), checked:"
    );
    for (what, n) in &census.2 {
        println!("    {what}: {n}");
    }
    let get = |what| census.2.get(what).copied().unwrap_or(0);
    let order = (
        get("built"),
        get("skipped as standing"),
        get("built without a requirement"),
    );
    if order == SURVEY_TOWN_EVENTS {
        0
    } else {
        println!(
            "h3-map: the town events in the survey's order (built, skipped as standing, without a \
             requirement: {order:?}) are not the survey's census {SURVEY_TOWN_EVENTS:?}"
        );
        1
    }
}

/// The census of growth played (E09 T29a, [`played_growth`]; increment 3's exit criterion 11,
/// design §47): its counts, and the weeks' and months' kinds by name.
#[derive(Default)]
struct Growth(BTreeMap<&'static str, usize>, BTreeMap<String, usize>);

/// The days every map is played for growth (E09 T29a, [`played_growth`]): four weeks, then month
/// 2's first day (day 29) to its end.
const GROWTH_DAYS: u32 = 29;

/// The creature at a count index of `record` in a part of `lines` lines (E09 T91d1: index
/// `line − 1 + lines × step`; SoD's `level - 1` the level's base, `level - 1 + 7` its upgrade),
/// the census's own reading of the store's layout.
fn growth_creature(
    record: &h3_towns::TownRecord,
    lines: usize,
    index: usize,
) -> Option<CreatureTypeId> {
    let line = record.creatures.get(index % lines)?;
    line.step(u8::try_from(index / lines).ok()?)
}

/// The census's counts of a town, the store's capacity (E09 T91d1).
const TOWN_COUNTS: usize = h3_towns::MAX_CREATURE_INDEXES;

/// What a town's growth reads besides its record (TWN-GRO-001's inputs, design §41), the census's
/// own gathering from the game: its owner, the owner's highest share, the Legion of its visitor
/// and its garrison hero, the owner's dwellings by the index of their first creature.
struct GrowthIn {
    owned: bool,
    share_bp: u32,
    legion: [u32; h3_content::TOWN_GROWTH_LEVELS as usize],
    dwellings: [u32; TOWN_COUNTS],
}

/// `town`'s [`GrowthIn`] in `game`.
fn growth_in(
    game: &GameState,
    rules: &GameRuleset,
    town: TownId,
    record: &h3_towns::TownRecord,
) -> Result<GrowthIn, String> {
    let (adventure, core) = (game.adventure(), rules.core());
    let object = (adventure.map().town_object(town)).ok_or("a town without its object")?;
    let mut inputs = GrowthIn {
        owned: false,
        share_bp: 0,
        legion: [0; h3_content::TOWN_GROWTH_LEVELS as usize],
        dwellings: [0; TOWN_COUNTS],
    };
    let Some(owner) = adventure.owner(object) else {
        return Ok(inputs);
    };
    inputs.owned = true;
    let details = |id| {
        game.hero(id)
            .ok_or_else(|| format!("hero {id:?} without details"))
    };
    let garrisoned = (adventure.town_heroes().iter()).map(|(_, hero)| hero);
    for hero in adventure.heroes().iter().chain(garrisoned) {
        if hero.owner == owner {
            let share = h3_heroes::owner_town_growth(details(hero.id)?, core);
            inputs.share_bp = inputs.share_bp.max(u32::from(share));
        }
    }
    let held = (adventure.town_heroes().iter())
        .find(|(t, _)| *t == town)
        .map(|(_, hero)| hero.id);
    for hero in adventure.town_visitor(town).into_iter().chain(held) {
        let legion = h3_heroes::town_growth(details(hero)?, core);
        for (sum, &n) in inputs.legion.iter_mut().zip(&legion) {
            *sum += u32::from(n);
        }
    }
    let levels = usize::from(rules.towns().lines());
    for &dwelling in adventure.map().dwellings() {
        if adventure.owner(dwelling) != Some(owner) {
            continue;
        }
        let kind = (adventure.map().objects()[dwelling].object_type)
            .and_then(|ty| rules.adventure().object_type(ty))
            .map(|ty| &ty.kind);
        let Some(ObjectKind::Dwelling { creatures, .. }) = kind else {
            continue;
        };
        let Some(&first) = creatures.first() else {
            continue;
        };
        for (level, creatures) in record.creatures.iter().enumerate() {
            if creatures.base() == first {
                inputs.dwellings[level] += 1;
                if creatures.step(1).is_some() {
                    inputs.dwellings[level + levels] += 1;
                }
            } else if creatures.step(1) == Some(first) {
                inputs.dwellings[level + levels] += 1;
            }
        }
    }
    Ok(inputs)
}

/// A dwelling's growth at `index` (TWN-GRO-001, design §41), the census's own sum: none without
/// the index's dwelling ever built or at a base index whose upgraded dwelling is; the creature's
/// growth g, + g with a standing fort level 3, + g ÷ 2 with level 2; an owned town's share of
/// both and the Legion; the first ever-built horde of the index; the owner's dwellings; then + the
/// sum ÷ 2 with a Grail building ever built; at most `MAX_AVAILABLE`.
fn growth_at(
    town: &h3_towns::Town,
    record: &h3_towns::TownRecord,
    core: &h3_content::Ruleset,
    (index, lines): (usize, usize),
    inputs: &GrowthIn,
) -> u32 {
    let (level, upgraded) = (index % lines, index >= lines);
    let built: Vec<&h3_towns::Building> = (town.built().iter())
        .filter_map(|id| record.building(id))
        .collect();
    let dwelling = |upgraded| {
        built.iter().any(|b| {
            b.roles
                .dwelling
                .is_some_and(|d| usize::from(d.line) == level + 1 && (d.step != 0) == upgraded)
        })
    };
    let Some(creature) = growth_creature(record, lines, index) else {
        return 0;
    };
    if !dwelling(upgraded) || (!upgraded && dwelling(true)) {
        return 0;
    }
    let Some(info) = core.creature(creature) else {
        return 0;
    };
    let g = u32::from(info.growth);
    let standing = town.standing(record);
    let fort = (standing.iter())
        .filter_map(|id| record.building(id)?.roles.fort)
        .max()
        .unwrap_or(0);
    let castle = match fort {
        3 => g,
        2 => g / 2,
        _ => 0,
    };
    let mut sum = u64::from(g + castle);
    if inputs.owned {
        sum += u64::from(g + castle) * u64::from(inputs.share_bp) / 10_000;
        let legion = record.creatures[level].level;
        sum += u64::from(
            inputs
                .legion
                .get(usize::from(legion) - 1)
                .copied()
                .unwrap_or(0),
        );
    }
    let horde = (town.built().iter()).find(|&id| {
        record
            .building(id)
            .and_then(|b| b.roles.horde)
            .is_some_and(|h| usize::from(h.line) == level + 1 && (h.step != 0) == upgraded)
    });
    if horde.is_some() {
        sum += u64::from(info.horde_growth);
    }
    sum += u64::from(inputs.dwellings[index]);
    if built.iter().any(|b| b.roles.grail) {
        sum += sum / 2;
    }
    u32::try_from(sum.min(u64::from(h3_towns::MAX_AVAILABLE))).unwrap_or(0)
}

/// `count` plus `n`, at most `MAX_AVAILABLE` (`TWN-QUIRK-8`).
fn saturated(count: u16, n: u32) -> u16 {
    let max = u32::from(h3_towns::MAX_AVAILABLE);
    u16::try_from((u32::from(count) + n).min(max)).unwrap_or(h3_towns::MAX_AVAILABLE)
}

/// A dwelling's first creatures (TWN-GRO-005, design §46), the census's own walk: each building
/// of `built` (newly ever built, in index order) of role `dwelling`, base ones first: a base
/// dwelling sets its index's count to its creature's growth, an upgraded one its index's to the
/// base index's and the base's to 0.
fn first_creatures(
    counts: &mut [u16; TOWN_COUNTS],
    (record, levels): (&h3_towns::TownRecord, usize),
    core: &h3_content::Ruleset,
    built: h3_towns::BuildingSet,
) {
    for upgraded in [false, true] {
        for id in built.iter() {
            let Some(d) = record.building(id).and_then(|b| b.roles.dwelling) else {
                continue;
            };
            if (d.step != 0) != upgraded {
                continue;
            }
            let level = usize::from(d.line) - 1;
            if upgraded {
                counts[level + levels] = counts[level];
                counts[level] = 0;
            } else if let Some(info) =
                (record.creatures.get(level)).and_then(|c| core.creature(c.base()))
            {
                counts[level] = info.growth.min(h3_towns::MAX_AVAILABLE);
            }
        }
    }
}

/// The towns' counts a game keeps while played by `EndTurn` alone to [`GROWTH_DAYS`] (E09 T29a;
/// TWN-GRO-001 to -007, TWN-EVT-004; design §47's gates), checked after every `EndTurn` (an error
/// fails the map) against the census's own walk of design §41 to §46 from the counts at the
/// start: on a week's first day each town's growth ([`growth_at`], with [`growth_in`]) and the
/// week's bonus (`WeekStarted`'s kind; halved in a neutral town), then each neutral town's
/// garrison week (its level read from the garrison's change: the level's two counts lose what it
/// gained, which must be a creature's growth), then on a month's first day the month's
/// (`MonthStarted`'s kind: a creature's doubles, the Plague takes the growth and halves, by the
/// quirk flags); at each town event fired its buildings (the census's [`fire`]) with their first
/// creatures ([`first_creatures`]) and its creatures. Also checked: no count above the bound,
/// each owned town's standing Portal after a week a creature of its owner's dwellings at its
/// growth (none without dwellings), and the setup's first creatures of every town no day-1 event
/// fired in. The inputs are read after the step: nothing they read (the owners, the heroes and
/// their artifacts, the dwellings' owners) moves in a game played by `EndTurn` alone.
fn played_growth(
    mut game: GameState,
    rules: &GameRuleset,
    census: &mut Growth,
) -> Result<(), String> {
    let (part, core) = (rules.towns(), rules.core());
    let lines = usize::from(part.lines());
    let towns = u16::try_from(game.towns().len()).map_err(|_| "too many towns")?;
    let ids: Vec<TownId> = (0..towns).map(TownId::new).collect();
    let record = |town: &h3_towns::Town| {
        part.town(town.faction())
            .ok_or_else(|| "a town of a faction without a record".to_owned())
    };
    let get = |game: &GameState, id: TownId| {
        game.towns()
            .get(id)
            .cloned()
            .ok_or_else(|| format!("town {}: no record", id.raw()))
    };
    let counts = &mut census.0;
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    add("Portals holding a dwelling's creature", 0);
    add("Portals empty without a dwelling", 0);
    // The setup's first creatures (TWN-GRO-005), in the towns no day-1 event fired in.
    let started: BTreeSet<TownId> = (game.turn_group().to_vec().into_iter())
        .flat_map(|player| game.town_events_at_start(player))
        .map(|(town, _)| town)
        .collect();
    let mut now: Vec<h3_towns::Town> = Vec::new();
    for &id in &ids {
        let town = get(&game, id)?;
        let rec = record(&town)?;
        if !started.contains(&id) {
            let mut expected = [0; TOWN_COUNTS];
            first_creatures(&mut expected, (rec, lines), core, town.built());
            if &expected != town.counts() {
                return Err(format!(
                    "town {}: the setup's counts {:?}, the first creatures' walk {expected:?}",
                    id.raw(),
                    town.counts()
                ));
            }
            add("towns whose setup's first creatures are checked", 1);
        }
        now.push(town);
    }
    let mut predicted: Vec<[u16; TOWN_COUNTS]> = now.iter().map(|t| *t.counts()).collect();
    let mut sink = Vec::new();
    while game.day() <= GROWTH_DAYS {
        let day = game.day();
        let garrisons: Vec<Option<Vec<h3_contracts::ArmyStack>>> = (ids.iter())
            .map(|&id| {
                let object = game.adventure().map().town_object(id)?;
                game.adventure().owner(object).is_none().then(|| {
                    game.adventure()
                        .town_garrison(object)
                        .unwrap_or_default()
                        .to_vec()
                })
            })
            .collect();
        let player = (game.turn_group().iter().copied())
            .find(|&player| game.is_acting(player))
            .ok_or_else(|| format!("day {day}: no player acting"))?;
        let end = h3_game::apply(
            &mut game,
            rules,
            Actor::Player(player),
            GameCommand::EndTurn,
            &mut sink,
        );
        end.map_err(|e| format!("day {day}: EndTurn refused: {e:?}"))?;
        let mut week = h3_game::WeekKind::Normal;
        let mut week_started = false;
        for event in sink.drain(..) {
            match event {
                GameEvent::WeekStarted {
                    week: number, kind, ..
                } => {
                    (week, week_started) = (kind, true);
                    if number == 2 {
                        inputs_seen(&game, rules, &ids, &now, &mut add)?;
                    }
                    *census
                        .1
                        .entry(format!("week {}", week_name(&kind)))
                        .or_default() += 1;
                    let bonus = part
                        .params()
                        .map_or(0, |p| u32::from(p.week.creature_bonus));
                    for (i, &id) in ids.iter().enumerate() {
                        let rec = record(&now[i])?;
                        let inputs = growth_in(&game, rules, id, rec)?;
                        for (index, count) in predicted[i].iter_mut().enumerate() {
                            let g = growth_at(&now[i], rec, core, (index, lines), &inputs);
                            if g == 0 {
                                continue;
                            }
                            let creature = growth_creature(rec, lines, index);
                            let more = match kind {
                                h3_game::WeekKind::Creature(c) if creature == Some(c) => bonus,
                                h3_game::WeekKind::Of { creatures, bonus }
                                    if creatures.contains(&creature) =>
                                {
                                    u32::from(bonus)
                                }
                                _ => 0,
                            };
                            let gain = if inputs.owned {
                                g + more
                            } else {
                                (g + more) / 2
                            };
                            *count = saturated(*count, gain);
                        }
                        add("town weeks walked", 1);
                    }
                    // The neutral towns' garrison weeks (TWN-GRO-006), read from the garrisons.
                    for (i, &id) in ids.iter().enumerate() {
                        let Some(was) = &garrisons[i] else { continue };
                        let object = (game.adventure().map().town_object(id)).ok_or("no object")?;
                        let is = game.adventure().town_garrison(object).unwrap_or_default();
                        let rec = record(&now[i])?;
                        let total =
                            |army: &[h3_contracts::ArmyStack], c: &h3_towns::CreatureLine| {
                                (army.iter())
                                    .filter(|s| c.step_of(s.creature).is_some())
                                    .map(|s| s.count)
                                    .sum::<u32>()
                            };
                        let grown: Vec<(usize, u32)> = (rec.creatures.iter().enumerate())
                            .filter_map(|(level, c)| {
                                let (a, b) = (total(was, c), total(is, c));
                                (b > a).then_some((level, b - a))
                            })
                            .collect();
                        match grown[..] {
                            [] => add("neutral garrison weeks without growth", 1),
                            [(level, n)] => {
                                let c = &rec.creatures[level];
                                let growths = [Some(c.base()), c.step(1)].map(|c| {
                                    c.and_then(|c| core.creature(c))
                                        .map(|i| u32::from(i.growth))
                                });
                                if !growths.contains(&Some(n)) {
                                    return Err(format!(
                                        "day {}: town {}: the garrison grew {n} at level {}",
                                        game.day(),
                                        id.raw(),
                                        level + 1
                                    ));
                                }
                                for index in [level, level + lines] {
                                    let lost = u32::from(predicted[i][index]).saturating_sub(n);
                                    predicted[i][index] = u16::try_from(lost).unwrap_or(0);
                                }
                                add("neutral garrison weeks grown", 1);
                            }
                            _ => {
                                return Err(format!(
                                    "day {}: town {}: the garrison grew at levels {grown:?}",
                                    game.day(),
                                    id.raw()
                                ));
                            }
                        }
                    }
                }
                GameEvent::MonthStarted { kind, .. } => {
                    let name = match kind {
                        h3_game::MonthKind::Normal => "normal".to_owned(),
                        h3_game::MonthKind::Plague => "the Plague".to_owned(),
                        h3_game::MonthKind::Creature(c) => {
                            format!("a creature's ({})", creature_name(core, c))
                        }
                    };
                    *census.1.entry(format!("month {name}")).or_default() += 1;
                    let quirks = core.quirks();
                    let exact = quirks.is_enabled(h3_content::CREATURE_MONTH_EXACT);
                    let full = quirks.is_enabled(h3_content::NEUTRAL_PLAGUE_FULL_GROWTH);
                    let of = matches!(week, h3_game::WeekKind::Of { .. });
                    for (i, &id) in ids.iter().enumerate() {
                        let rec = record(&now[i])?;
                        let inputs = growth_in(&game, rules, id, rec)?;
                        for (index, held) in predicted[i].iter_mut().enumerate() {
                            let g = growth_at(&now[i], rec, core, (index, lines), &inputs);
                            if g == 0 {
                                continue;
                            }
                            let count = u32::from(*held);
                            let next = match kind {
                                h3_game::MonthKind::Creature(c) if !of => {
                                    let level = &rec.creatures[index % lines];
                                    let doubled = if exact {
                                        growth_creature(rec, lines, index) == Some(c)
                                    } else {
                                        level.step_of(c).is_some()
                                    };
                                    if doubled { count * 2 } else { count }
                                }
                                h3_game::MonthKind::Plague => {
                                    let lost = if inputs.owned || full { g } else { g / 2 };
                                    count.saturating_sub(lost) / 2
                                }
                                _ => count,
                            };
                            *held = saturated(0, next);
                        }
                        add("town months walked", 1);
                    }
                }
                GameEvent::TownEventFired { town, event, .. } => {
                    let i = usize::from(town.raw());
                    let statics = (game.towns().town_static(town)).ok_or("no town static")?;
                    let fired = (statics.events.get(usize::from(event))).ok_or("no event")?;
                    let water = game.adventure().map().town_boat_spot(town).is_some();
                    let (after, _) = fire(&now[i], part, fired, water)?;
                    let rec = record(&after)?;
                    let new = after.built().difference(now[i].built());
                    first_creatures(&mut predicted[i], (rec, lines), core, new);
                    add(
                        "first creatures of the town events' builds",
                        usize::from(!new.is_empty()),
                    );
                    let dwelling = |level: usize, upgraded: bool| {
                        (after.built().iter()).any(|id| {
                            (rec.building(id).and_then(|b| b.roles.dwelling)).is_some_and(|d| {
                                usize::from(d.line) == level + 1 && (d.step != 0) == upgraded
                            })
                        })
                    };
                    for (level, &n) in fired.creatures.iter().enumerate() {
                        if n == 0 || level >= rec.creatures.len() {
                            continue;
                        }
                        let index = if dwelling(level, true) {
                            level + lines
                        } else if dwelling(level, false) {
                            level
                        } else {
                            add("town events' creatures lost (no dwelling)", 1);
                            continue;
                        };
                        predicted[i][index] = saturated(predicted[i][index], u32::from(n));
                        add("town events' creatures added", 1);
                    }
                    now[i] = after;
                }
                _ => {}
            }
        }
        // The game's counts against the walk's, and the store's builds against the census's.
        for (i, &id) in ids.iter().enumerate() {
            let town = get(&game, id)?;
            if town.built() != now[i].built() {
                return Err(format!(
                    "day {}: town {}: built otherwise",
                    game.day(),
                    id.raw()
                ));
            }
            if town.counts() != &predicted[i] {
                return Err(format!(
                    "day {}: town {}: the counts {:?}, the walk's {:?}",
                    game.day(),
                    id.raw(),
                    town.counts(),
                    predicted[i]
                ));
            }
            now[i] = town;
        }
        if week_started {
            portals(&game, rules, &now, &mut add)?;
        }
    }
    let largest = predicted.iter().flatten().copied().max().unwrap_or(0);
    let peak = census.0.entry("the largest count on day 29").or_default();
    *peak = (*peak).max(usize::from(largest));
    census
        .0
        .entry("maps played to day 29")
        .and_modify(|n| *n += 1)
        .or_insert(1);
    *census.0.entry("towns walked").or_default() += ids.len();
    Ok(())
}

/// Counts, at week 2's start, what of a dwelling's growth (design §41) the towns read: a standing
/// fort level 2 or 3, an ever-built horde and Grail building, an owner's share, a Legion and the
/// owner's dwellings.
fn inputs_seen(
    game: &GameState,
    rules: &GameRuleset,
    ids: &[TownId],
    now: &[h3_towns::Town],
    add: &mut impl FnMut(&'static str, usize),
) -> Result<(), String> {
    let part = rules.towns();
    for (&id, town) in ids.iter().zip(now) {
        let record = part.town(town.faction()).ok_or("no record")?;
        let inputs = growth_in(game, rules, id, record)?;
        let roles: Vec<h3_towns::BuildingRoles> = (town.built().iter())
            .filter_map(|b| record.building(b).map(|b| b.roles))
            .collect();
        let fort = (town.standing(record).iter())
            .filter_map(|b| record.building(b)?.roles.fort)
            .max();
        add("towns read with their owner", usize::from(inputs.owned));
        add(
            "towns read with a Citadel or a Castle standing",
            usize::from(fort >= Some(2)),
        );
        add(
            "towns read with a horde ever built",
            usize::from(roles.iter().any(|r| r.horde.is_some())),
        );
        add(
            "towns read with a Grail building ever built",
            usize::from(roles.iter().any(|r| r.grail)),
        );
        add(
            "towns read with an owner's share",
            usize::from(inputs.share_bp > 0),
        );
        add(
            "towns read with a Legion",
            usize::from(inputs.legion.iter().any(|&n| n > 0)),
        );
        add(
            "towns read with the owner's dwellings",
            usize::from(inputs.dwellings.iter().any(|&n| n > 0)),
        );
    }
    Ok(())
}

/// Checks each owned town's standing Portal of Summoning after a week's start (TWN-GRO-007,
/// design §45): a creature of its owner's dwellings' (never a camp) at its growth, none when the
/// owner has no dwelling with creatures.
fn portals(
    game: &GameState,
    rules: &GameRuleset,
    now: &[h3_towns::Town],
    add: &mut impl FnMut(&'static str, usize),
) -> Result<(), String> {
    let (part, core, adventure) = (rules.towns(), rules.core(), game.adventure());
    for (i, town) in now.iter().enumerate() {
        let id = TownId::new(u16::try_from(i).map_err(|_| "too many towns")?);
        let record = part.town(town.faction()).ok_or("no record")?;
        let standing = town.standing(record);
        let portal = (standing.iter()).any(|b| record.building(b).is_some_and(|b| b.roles.portal));
        let owner = (adventure.map().town_object(id)).and_then(|o| adventure.owner(o));
        let (true, Some(owner)) = (portal, owner) else {
            continue;
        };
        let offer: Vec<CreatureTypeId> = (adventure.map().dwellings().iter())
            .filter(|&&d| adventure.owner(d) == Some(owner))
            .filter_map(|&d| {
                let ty = adventure.map().objects()[d].object_type?;
                match &rules.adventure().object_type(ty)?.kind {
                    ObjectKind::Dwelling { creatures, .. } => Some(creatures.clone()),
                    _ => None,
                }
            })
            .flatten()
            .collect();
        match town.portal() {
            None if offer.is_empty() => add("Portals empty without a dwelling", 1),
            Some(s)
                if offer.contains(&s.creature)
                    && core.creature(s.creature).map(|c| c.growth) == Some(s.count) =>
            {
                add("Portals holding a dwelling's creature", 1);
            }
            held => {
                return Err(format!(
                    "day {}: town {}: the Portal holds {held:?}, the offer {offer:?}",
                    game.day(),
                    id.raw()
                ));
            }
        }
    }
    Ok(())
}

/// A week's kind's name for the census (a creature by its key).
fn week_name(kind: &h3_game::WeekKind) -> &'static str {
    match kind {
        h3_game::WeekKind::Normal => "normal",
        h3_game::WeekKind::Creature(_) => "a creature's",
        h3_game::WeekKind::Of { .. } => "a building's",
    }
}

/// The census of the taverns (E09 T40a; increment 4's design §78, its exit criteria 1, 2, 7, 9
/// and 12): its counts ([`played_taverns`]), and the map's Taverns and Dens of Thieves by class,
/// each with its objects and the maps holding one ([`map_taverns`]).
#[derive(Default)]
struct Taverns(BTreeMap<&'static str, usize>, BTreeMap<u32, (usize, usize)>);

/// The survey's census of the map's Taverns (class 95) and Dens of Thieves (97): the objects and
/// the maps holding one (survey `E09-tavern.md` §0, E08 T97c's census; exit criterion 9).
const SURVEY_TAVERNS: [(u32, usize, usize); 2] = [(95, 93, 47), (97, 227, 107)];

/// E09 T40a: the map's Taverns (class 95) and Dens of Thieves (97), each imported as its kind
/// (`ObjectKind::Tavern`, `ObjectKind::DenOfThieves`; map import v26, design §66 and §74),
/// holding nothing and owned by no one; counted by class with the maps holding one. Checked (an
/// object that imports otherwise fails the map).
fn map_taverns(
    raw: &RawMap,
    setup: &MapSetup,
    rules: &GameRuleset,
    census: &mut Taverns,
) -> Result<(), String> {
    let part = rules.adventure();
    let mut on_map = BTreeMap::<u32, usize>::new();
    for ((_, class), object) in placed(raw).zip(&setup.objects) {
        if !matches!(class, 95 | 97) {
            continue;
        }
        let kind = (object.object_type)
            .and_then(|id| part.object_type(id))
            .map(|ty| &ty.kind);
        let typed = match class {
            95 => matches!(kind, Some(ObjectKind::Tavern)),
            _ => matches!(kind, Some(ObjectKind::DenOfThieves)),
        };
        if !typed || object.holds != Holds::Nothing || object.owner.is_some() {
            return Err(format!(
                "an object of class {class} at {:?} imports as {kind:?} holding {:?}",
                object.anchor, object.holds
            ));
        }
        *on_map.entry(class).or_default() += 1;
    }
    for (class, n) in on_map {
        let entry = census.1.entry(class).or_default();
        *entry = (entry.0 + n, entry.1 + 1);
    }
    Ok(())
}

/// E09 T40a (increment 4's design §78): a game that builds played by `EndTurn` alone to day
/// [`GROWTH_DAYS`], the start's fill and every week's checked by the census's own walk of the
/// draw ([`fills`]; TWN-TAV-001, -002), the pool after the start and after every `EndTurn`
/// ([`pool_holds`]; TWN-SET-005), and the customised types' records at the build
/// ([`customised`]; GAM-HER-001, TWN-SET-005).
fn played_taverns(
    setup: &GameSetup,
    mut game: GameState,
    rules: &GameRuleset,
    census: &mut Taverns,
) -> Result<(), String> {
    let counts = &mut census.0;
    let mut add = |what, n: usize| *counts.entry(what).or_default() += n;
    customised(setup, &game, &mut add)?;
    pool_holds(&game).map_err(|e| format!("day 1: {e}"))?;
    fills(setup, &game, rules, &mut add).map_err(|e| format!("the start's fill: {e}"))?;
    let mut sink = Vec::new();
    while game.day() <= GROWTH_DAYS {
        let day = game.day();
        let player = (game.turn_group().iter().copied())
            .find(|&player| game.is_acting(player))
            .ok_or_else(|| format!("day {day}: no player acting"))?;
        let end = h3_game::apply(
            &mut game,
            rules,
            Actor::Player(player),
            GameCommand::EndTurn,
            &mut sink,
        );
        end.map_err(|e| format!("day {day}: EndTurn refused: {e:?}"))?;
        let week = (sink.iter()).any(|event| matches!(event, GameEvent::WeekStarted { .. }));
        sink.clear();
        pool_holds(&game).map_err(|e| format!("day {}: {e}", game.day()))?;
        if week {
            fills(setup, &game, rules, &mut add)
                .map_err(|e| format!("day {}'s fill: {e}", game.day()))?;
        }
    }
    Ok(())
}

/// The census's own reading of the pool (TWN-SET-005; E09 T40a, decision 158's readers): no type
/// in two slots; a slot's type offered, with a record of that type, its hero neither on the map
/// nor in a garrison; a returning mark only on a slot that holds a hero; each type of a hero on
/// the map or in a garrison taken by its owner's colour, its record one of those heroes; every
/// other type (free, a prisoner's, out) neither held nor in a slot.
fn pool_holds(game: &GameState) -> Result<(), String> {
    let adventure = game.adventure();
    let mut held = BTreeMap::<HeroTypeId, Vec<(HeroId, u8)>>::new();
    let garrisons = adventure.town_heroes().iter().map(|(_, hero)| hero);
    for hero in adventure.heroes().iter().chain(garrisons) {
        let details = (game.hero(hero.id)).ok_or_else(|| format!("{:?}: no record", hero.id))?;
        let colour = (game.colour(hero.owner)).ok_or_else(|| format!("{:?}", hero.owner))?;
        let of_type = held.entry(details.hero_type).or_default();
        of_type.push((hero.id, colour));
    }
    let mut slots = BTreeMap::<HeroTypeId, usize>::new();
    for player in (0..=u8::MAX).map(PlayerId::new).take(game.players()) {
        let tavern = tavern_of(game, player)?;
        for (slot, (t, returning)) in tavern.slots.iter().zip(tavern.returning).enumerate() {
            let Some(t) = *t else {
                if returning {
                    return Err(format!(
                        "{player:?}'s empty slot {slot} is marked returning"
                    ));
                }
                continue;
            };
            *slots.entry(t).or_default() += 1;
            let record = game.hero_record(t).and_then(|id| game.hero(id));
            if record.is_none_or(|details| details.hero_type != t) {
                return Err(format!(
                    "{player:?}'s slot {slot}: {t:?} without its record"
                ));
            }
        }
    }
    let types = (0..usize::MAX).map_while(HeroTypeId::from_index);
    for t in types.take_while(|&t| game.hero_status(t).is_some()) {
        let status = game.hero_status(t).unwrap_or(HeroStatus::Out);
        let in_slots = slots.get(&t).copied().unwrap_or(0);
        let heroes = held.get(&t).map_or(&[][..], Vec::as_slice);
        let holds = match status {
            HeroStatus::Offered => in_slots == 1 && heroes.is_empty(),
            HeroStatus::Taken(colour) => {
                in_slots == 0
                    && heroes
                        .iter()
                        .any(|&(id, _)| game.hero_record(t) == Some(id))
                    && heroes.iter().all(|&(_, owner)| owner == colour)
            }
            HeroStatus::Free | HeroStatus::Prisoner | HeroStatus::Out => {
                in_slots == 0 && heroes.is_empty()
            }
        };
        if !holds {
            return Err(format!(
                "{t:?} {status:?}: in {in_slots} slots, heroes {heroes:?}, record {:?}",
                game.hero_record(t)
            ));
        }
    }
    Ok(())
}

/// `player`'s tavern part ([`GameState::player_tavern`]).
fn tavern_of(game: &GameState, player: PlayerId) -> Result<PlayerTavern, String> {
    (game.player_tavern(player).copied()).ok_or_else(|| format!("{player:?}: no tavern part"))
}

/// A fill (the start's or a week's after its release; TWN-TAV-001, -002, E09 T40a) by the
/// census's own walk: played by `EndTurn` alone, no hero returns, so every slot was drawn by
/// this fill, per player in player order, slot 0 then slot 1, slot 0 with the other empty. At
/// each draw the free types were those free now and those a slot of the player's from that one
/// on or of a later player holds; of them the colour's (the setup's masks; nothing hires here),
/// counted by class, each class with a count weighing its faction record's tavern weight (1
/// without a record), slot 1 avoiding slot 0's class while another class has a count, slot 0
/// only its faction's classes while one of them weighs. A slot holds a counted type of a class
/// that weighs, and is empty only when none weighs. Each slot's hero, as its owner sees it
/// (`GameObservation::tavern`): its type's record, its spell points full, a starting army of
/// its type (GAM-SET-001: the first stack, then later ones in order, each count in its bounds).
fn fills(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    add: &mut impl FnMut(&'static str, usize),
) -> Result<(), String> {
    let core = rules.core();
    let classes = core.hero_classes();
    let class = |t: HeroTypeId| core.hero_type(t).map_or(usize::MAX, |ty| ty.class.index());
    let mask = |t: HeroTypeId| {
        (setup.hero_masks.iter())
            .filter(|&&(id, _)| id == t)
            .fold(0xFF_u8, |mask, &(_, m)| mask & m)
    };
    let players: Vec<PlayerId> = (0..=u8::MAX)
        .map(PlayerId::new)
        .take(game.players())
        .collect();
    let taverns: Vec<PlayerTavern> = (players.iter())
        .map(|&p| tavern_of(game, p))
        .collect::<Result<_, _>>()?;
    let types = (0..usize::MAX).map_while(HeroTypeId::from_index);
    let free: BTreeSet<HeroTypeId> = (types.take_while(|&t| game.hero_status(t).is_some()))
        .filter(|&t| game.hero_status(t) == Some(HeroStatus::Free))
        .collect();
    let mut offered = BTreeSet::new();
    for (index, (&player, tavern)) in players.iter().zip(&taverns).enumerate() {
        let colour = game.colour(player).ok_or("a player without a colour")?;
        if tavern.returning != [false; 2] {
            return Err(format!("{player:?}: a returning mark without a return"));
        }
        let record = tavern.faction.and_then(|f| rules.towns().town(f));
        let own = |c: usize| {
            (tavern.faction).is_some_and(|f| classes.get(c).is_some_and(|k| k.faction == f))
        };
        let later = taverns[index + 1..]
            .iter()
            .flat_map(|t| t.slots.iter().flatten());
        let views = h3_game::observe(game, rules, Viewer::Player(player)).tavern;
        for (slot, view) in views.iter().enumerate() {
            let mut at = free.clone();
            at.extend(later.clone().copied());
            at.extend(tavern.slots[slot..].iter().flatten().copied());
            let mut counts = vec![0_u32; classes.len()];
            let takes = |t: &&HeroTypeId| {
                mask(**t)
                    .checked_shr(u32::from(colour))
                    .is_some_and(|m| m & 1 == 1)
            };
            for t in at.iter().filter(takes) {
                if let Some(n) = counts.get_mut(class(*t)) {
                    *n += 1;
                }
            }
            let mut weights: Vec<u32> = (counts.iter().enumerate())
                .map(|(c, &n)| match (n, record) {
                    (0, _) => 0,
                    (_, None) => 1,
                    (_, Some(r)) => u32::from(r.tavern.get(c).copied().unwrap_or(0)),
                })
                .collect();
            let avoid = (slot == 1).then(|| tavern.slots[0].map(class)).flatten();
            if let Some(a) = avoid
                && counts.iter().enumerate().any(|(c, &n)| c != a && n > 0)
                && let Some(w) = weights.get_mut(a)
            {
                *w = 0;
            }
            if slot == 0 && weights.iter().enumerate().any(|(c, &w)| own(c) && w > 0) {
                for (c, w) in weights.iter_mut().enumerate() {
                    if !own(c) {
                        *w = 0;
                    }
                }
                add("slot 0s drawn among the player's faction's classes", 1);
            }
            let Some(t) = tavern.slots[slot] else {
                if weights.iter().any(|&w| w > 0) {
                    return Err(format!(
                        "{player:?}'s slot {slot} empty with a type to draw"
                    ));
                }
                add("slots empty, no type to draw", 1);
                continue;
            };
            if !at.contains(&t) || !takes(&&t) || weights.get(class(t)).is_none_or(|&w| w == 0) {
                return Err(format!(
                    "{player:?}'s slot {slot}: {t:?} of class {} not drawable (weights {weights:?})",
                    class(t)
                ));
            }
            if !offered.insert(t) {
                return Err(format!("{t:?} offered twice"));
            }
            if slot == 1 && avoid == Some(class(t)) {
                add("slot 1s of slot 0's class (no other class free)", 1);
            }
            offer_shown(game, rules, (player, slot), t, view.as_ref())?;
            add("slots filled and checked", 1);
        }
    }
    add("fills checked", 1);
    Ok(())
}

/// A filled slot's hero as its owner sees it (TWN-TAV-002; GAM-SET-001, HER-MAN-001): `t`'s, its
/// record's, spell points full, a starting army of its type.
fn offer_shown(
    game: &GameState,
    rules: &GameRuleset,
    (player, slot): (PlayerId, usize),
    t: HeroTypeId,
    view: Option<&h3_game::TavernHeroView>,
) -> Result<(), String> {
    let core = rules.core();
    let at = || format!("{player:?}'s slot {slot} ({t:?})");
    let view = view.ok_or_else(|| format!("{}: not shown", at()))?;
    let details = game
        .hero(view.hero.id)
        .ok_or_else(|| format!("{}: no record", at()))?;
    let ty = core
        .hero_type(t)
        .ok_or_else(|| format!("{}: no type", at()))?;
    if view.hero.hero_type != t
        || game.hero_record(t) != Some(view.hero.id)
        || details.hero_type != t
    {
        return Err(format!("{}: shown as {:?}", at(), view.hero));
    }
    let most = h3_heroes::max_mana(details, core);
    if view.hero.mana != details.mana || details.mana != most {
        return Err(format!(
            "{}: spell points {} of {most}",
            at(),
            view.hero.mana
        ));
    }
    let slots = rules.adventure().params().army_slots();
    let in_bounds = |s: &h3_contracts::ArmyStack, start: &h3_content::StartingStack| {
        let [low, high] = start.count;
        s.creature == start.creature && (u32::from(low)..=u32::from(high)).contains(&s.count)
    };
    let shaped = match ty.army.split_first() {
        Some((first, rest)) if ty.army.len() <= usize::from(slots) => {
            let mut later = rest.iter();
            (view.army.iter().zip(0..)).all(|(s, i)| usize::from(s.slot) == i)
                && view.army.first().is_some_and(|s| in_bounds(s, first))
                && view.army[1..]
                    .iter()
                    .all(|s| later.any(|start| in_bounds(s, start)))
        }
        _ => view.army.is_empty(),
    };
    if !shaped {
        return Err(format!("{}: army {:?} for {:?}", at(), view.army, ty.army));
    }
    Ok(())
}

/// The customised types' records at the build (E09 T37b; GAM-HER-001, TWN-SET-005; exit
/// criterion 7): each customised type has a record of its type; one off the map (still free at
/// the build, or offered by the start's fill) has its entry's experience (gained under the level
/// limit: reached exactly, or the limit's level); counted by where it is and by level.
fn customised(
    setup: &GameSetup,
    game: &GameState,
    add: &mut impl FnMut(&'static str, usize),
) -> Result<(), String> {
    for (t, entry) in &setup.custom_types {
        let record = game.hero_record(*t);
        let details = record.and_then(|id| game.hero(id));
        let Some(details) = details.filter(|d| d.hero_type == *t) else {
            return Err(format!("customised {t:?}: no record of its type"));
        };
        add("customised types", 1);
        if game
            .hero_status(*t)
            .is_some_and(|s| matches!(s, HeroStatus::Taken(_)))
        {
            add("customised types on the map at the start", 1);
            continue;
        }
        if game.hero_status(*t) == Some(HeroStatus::Offered) {
            add("customised types offered at the start", 1);
        }
        if let Some(experience) = entry.experience {
            let limited = game.level_limit() > 0 && details.level >= game.level_limit();
            if details.experience != experience && !limited {
                return Err(format!(
                    "customised {t:?}: experience {} for {experience}",
                    details.experience
                ));
            }
            add("customised records off the map with their experience", 1);
            if details.level == 3 {
                add("customised records off the map at level 3", 1);
            }
        }
    }
    Ok(())
}

/// Prints the census of the taverns (E09 T40a, [`played_taverns`], [`map_taverns`]) and checks
/// the map's Taverns and Dens against the survey's ([`SURVEY_TAVERNS`]); the fills and the pool
/// are checked as each game plays.
fn tavern_differences(census: &Taverns) -> usize {
    println!(
        "  the taverns played by EndTurn alone to day {GROWTH_DAYS} (seed {SEED}): every fill \
         checked against the census's walk of TWN-TAV-001, the pool after every EndTurn:"
    );
    for (what, n) in &census.0 {
        println!("    {what}: {n}");
    }
    let mut differences = 0;
    for (class, objects, maps) in SURVEY_TAVERNS {
        let found = census.1.get(&class).copied().unwrap_or_default();
        println!(
            "    class {class}: {} on {} maps, each typed as its kind",
            found.0, found.1
        );
        if found != (objects, maps) {
            println!(
                "h3-map: the census's class {class} ({found:?}) is not the survey's \
                 ({objects}, {maps})"
            );
            differences += 1;
        }
    }
    differences
}

/// A creature's key, or its handle when the core lacks it.
fn creature_name(core: &h3_content::Ruleset, creature: CreatureTypeId) -> String {
    core.creature_key(creature)
        .map_or_else(|| format!("{creature:?}"), |key| key.as_str().to_owned())
}

/// Prints the census of growth played (E09 T29a, [`played_growth`]); every map's walk is checked
/// as it plays, so this reports no difference of its own.
fn growth_differences(census: &Growth) -> usize {
    println!(
        "  growth played by EndTurn alone to day {GROWTH_DAYS} (seed {SEED}), each town's counts \
         checked after every EndTurn against the census's walk of design §41 to §46:"
    );
    for (what, n) in &census.0 {
        println!("    {what}: {n}");
    }
    for (what, n) in &census.1 {
        println!("    {what}: {n}");
    }
    0
}

/// The census of the mage guilds (E09 T50; increment 5's design §97, "The census"; survey
/// `E09-guild.md` §1, §10): its counts, each with the maps where it counted
/// ([`map_guilds`], [`built_guilds`]), and the spells by the original's id ([`original_spells`],
/// read once).
#[derive(Default)]
struct Guilds(
    BTreeMap<&'static str, usize>,
    BTreeMap<&'static str, BTreeSet<String>>,
    BTreeMap<usize, SpellId>,
);

impl Guilds {
    /// `n` more of `what`, on `map` when `n` is above 0.
    fn add(&mut self, what: &'static str, n: usize, map: &str) {
        *self.0.entry(what).or_default() += n;
        if n > 0 {
            self.1.entry(what).or_default().insert(map.to_owned());
        }
    }
}

const SCENARIO_BANS: &str = "the scenario's spell bans, bits (SoD's header)";
const TOWNS_REQUIRING: &str = "towns requiring spells";
const REQUIRED_BITS: &str = "the towns' required spells, bits";
const TOWNS_BANNING: &str = "towns banning spells";
const BANNED_BITS: &str = "the towns' banned spells, bits";
const REQUIRED_BANNED: &str = "towns requiring a spell they ban";
const ODD_BITS: &str = "spell bits on 57 or past 69 (a town's or the scenario's)";
const GUILDS_STANDING: &str = "guilds standing at the start";
const GUILDS_OWNED: &str = "guilds standing at the start, owned";
const GUILDS_GAP: &str = "guilds standing without every level below their top";
const GUILD_TOPS: [&str; 5] = [
    "guilds standing at the start, top level 1",
    "guilds standing at the start, top level 2",
    "guilds standing at the start, top level 3",
    "guilds standing at the start, top level 4",
    "guilds standing at the start, top level 5",
];
const LIBRARIES: &str = "Libraries built at the start";
const LIBRARIES_FIVE: &str = "Libraries built at the start, neutral, a level-5 guild";
const AURORAS: &str = "Aurora Borealis built at the start (a Conflux's Grail)";
const AURORAS_GUILD: &str = "Aurora Borealis built at the start, with a guild";
const VORTICES: &str = "Mana Vortices standing at the start";
const SHORT: &str = "towns drawn short (an empty slot at a level its faction shows)";
const SHORT_EMPTY: &str = "towns drawn short, every slot empty";
const SHORT_BANNED: &str = "towns drawn short, every spell excluded";
const SHORT_FIXED: &str = "fixed towns drawn short";
const SLOTS_FILLED: &str = "guild slots drawn";
const SLOTS_EMPTY: &str = "guild slots left empty (nothing to draw)";
const REQUIRED_FIRST: &str = "required spells drawn first in their level, in spell order";
const REQUIRED_PAST: &str = "required spells past their level's slots";
const REQUIRED_SHOWN: &str = "required spells shown at the start";
const TD_25: &str = "required spells the town bans too, never drawn (TD-25)";
const REQUIRED_SCENARIO: &str = "required spells the scenario bans, never drawn";
const ON_ENTRANCE: &str = "heroes on a town's entrance at the start";
const MAIN_ON_ENTRANCE: &str = "main towns' heroes on a town's entrance";
const PLACED_ON_ENTRANCE: &str = "placed heroes on a town's entrance";
const GARRISON_HEROES: &str = "garrison heroes at the start";
const GUILD_VISITED: &str = "towns with a guild and a hero on the entrance";
const MAIN_IN_GUILD: &str = "main towns' heroes in a town with a guild";
const MAIN_BOOK: &str =
    "main towns' heroes with a spell book in a town with a guild (learn at the start, TD-10)";
const MAIN_LEARNED: &str = "main towns' heroes that learned at the start";
const SPELLS_LEARNED: &str = "spells the main towns' heroes learned at the start";
const PLACED_IN_GUILD: &str = "placed heroes in a town with a guild";
const PLACED_BOOK: &str =
    "placed heroes with a spell book in a town with a guild (learn nothing at the start)";
const PLACED_LATER: &str = "placed heroes with a book whom their first trigger would teach";
const WISDOM_BOUND: &str = "heroes with a book in a town with a guild whom Wisdom's bound stops";
const HEROES_CHECKED: &str = "heroes on the map whose spells were checked";

/// The survey's census (`E09-guild.md` §1, §10, seed 0 for the start's heroes): each count with
/// the maps where it counts, where the survey gives them. [`guild_differences`] checks against it.
const SURVEY_GUILDS: [(&str, usize, Option<usize>); 25] = [
    (SCENARIO_BANS, 210, Some(26)),
    (TOWNS_REQUIRING, 32, Some(10)),
    (REQUIRED_BITS, 34, None),
    (TOWNS_BANNING, 396, Some(65)),
    (BANNED_BITS, 1_779, None),
    (REQUIRED_BANNED, 1, Some(1)),
    (ODD_BITS, 0, None),
    (GUILDS_STANDING, 249, None),
    (GUILDS_OWNED, 142, None),
    (GUILDS_GAP, 0, None),
    (LIBRARIES_FIVE, 5, Some(5)),
    (SHORT, 14, Some(2)),
    (SHORT_BANNED, 12, Some(2)),
    (SHORT_FIXED, 0, None),
    (TD_25, 1, Some(1)),
    (REQUIRED_PAST, 0, None),
    (ON_ENTRANCE, 561, None),
    (MAIN_ON_ENTRANCE, 538, None),
    (PLACED_ON_ENTRANCE, 23, None),
    (GARRISON_HEROES, 0, None),
    (GUILD_VISITED, 74, None),
    (MAIN_IN_GUILD, 60, None),
    (MAIN_BOOK, 33, None),
    (PLACED_IN_GUILD, 14, None),
    (PLACED_BOOK, 8, Some(5)),
];

/// The original's hero spells, 0 to 69 (a town's sets hold 70 bits that count; 57 is Titan's
/// Lightning Bolt, granted by name only).
const HERO_SPELLS: usize = 70;

/// E09 T50: the map's spell sets as its raw model gives them (survey `E09-guild.md` §1): the
/// scenario's bans (SoD's header) and each town's required (AB, SoD) and banned spells, counted by
/// bits, towns and maps, with the towns requiring a spell they ban and the bits on Titan's
/// Lightning Bolt (57) or past the hero spells (69); the import's lists checked against them (bit
/// `i` the spell of the original's id `i`, [`original_spells`]; a town's past 69 not read, as the
/// format's: an error fails the map).
fn map_guilds(
    raw: &RawMap,
    setup: &GameSetup,
    (rules, name): (&GameRuleset, &str),
    census: &mut Guilds,
) -> Result<(), String> {
    let set = |bits: &Bits| -> BTreeSet<usize> {
        (0..bits.0.len() * 8).filter(|&i| bits.get(i)).collect()
    };
    if census.2.is_empty() {
        census.2 = original_spells(rules.core());
    }
    let table = &census.2;
    let spells = |codes: &BTreeSet<usize>, past: usize| -> BTreeSet<SpellId> {
        (codes.iter().filter(|&&code| code < past))
            .filter_map(|code| table.get(code).copied())
            .collect()
    };
    let odd = |codes: &BTreeSet<usize>| {
        (codes.iter())
            .filter(|&&code| code == 57 || code >= HERO_SPELLS)
            .count()
    };
    let listed = |list: &[SpellId]| list.iter().copied().collect::<BTreeSet<_>>();
    let scenario = set(&raw.banned_spells);
    if listed(&setup.banned_spells) != spells(&scenario, usize::MAX) {
        return Err(format!(
            "the scenario's bans {scenario:?} imported as {:?}",
            setup.banned_spells
        ));
    }
    let bodies = raw.objects.iter().filter_map(|object| match &object.body {
        Body::Town(body) => Some(body),
        _ => None,
    });
    let mut counts = vec![(SCENARIO_BANS, scenario.len()), (ODD_BITS, odd(&scenario))];
    for ((body, town), index) in bodies.zip(&setup.towns).zip(0..) {
        let required = body.required_spells.as_ref().map(set).unwrap_or_default();
        let banned = set(&body.banned_spells);
        let both = required.intersection(&banned).next().is_some();
        counts.extend([
            (TOWNS_REQUIRING, usize::from(!required.is_empty())),
            (REQUIRED_BITS, required.len()),
            (TOWNS_BANNING, usize::from(!banned.is_empty())),
            (BANNED_BITS, banned.len()),
            (REQUIRED_BANNED, usize::from(both)),
            (ODD_BITS, odd(&required) + odd(&banned)),
        ]);
        if listed(&town.required_spells) != spells(&required, HERO_SPELLS)
            || listed(&town.banned_spells) != spells(&banned, HERO_SPELLS)
        {
            return Err(format!(
                "town {index}'s spell sets {required:?} and {banned:?} imported as {:?} and {:?}",
                town.required_spells, town.banned_spells
            ));
        }
    }
    for (what, n) in counts {
        census.add(what, n, name);
    }
    Ok(())
}

/// The spells by the original's id, each the core's handle of its key: the census's own reading of
/// the original core packs' notes (`id = "…"  # original id N` in a `[[spell]]`, the pack's
/// namespace its `[pack]` id; E08 T18b), the source the import's table cites.
fn original_spells(core: &h3_content::Ruleset) -> BTreeMap<usize, SpellId> {
    let mut table = BTreeMap::new();
    for (source, _) in ORIGINAL_PACKS {
        let (mut section, mut pack) = ("", "");
        for line in source.lines() {
            if line.starts_with('[') {
                section = line.trim();
                continue;
            }
            let Some((id, note)) =
                (line.strip_prefix("id = \"")).and_then(|rest| rest.split_once('"'))
            else {
                continue;
            };
            match section {
                "[pack]" => pack = id,
                "[[spell]]" => {
                    let code = (note.trim().strip_prefix("# original id "))
                        .and_then(|n| n.trim().parse::<usize>().ok());
                    let spell = core.spell_by_key(&format!("{pack}:{id}"));
                    if let Some((code, spell)) = code.zip(spell) {
                        table.insert(code, spell);
                    }
                }
                _ => {}
            }
        }
    }
    table
}

/// A town's spells as its guild's draw reads them (TWN-GLD-002): its required and banned spells
/// (its setup's) and the scenario's bans.
struct DrawSets {
    required: BTreeSet<SpellId>,
    banned: BTreeSet<SpellId>,
    scenario: BTreeSet<SpellId>,
}

/// The core's spells with their handles, in spell order.
fn spells_of(core: &h3_content::Ruleset) -> impl Iterator<Item = (SpellId, &Spell)> {
    (0..).map_while(SpellId::from_index).zip(core.spells())
}

/// Whether a guild never holds `spell` (survey §3.1): a creature ability, or a spell granted by
/// name only (Titan's Lightning Bolt).
fn never_in_guild(spell: &Spell) -> bool {
    spell.category == SpellCategory::Ability || spell.granted_by_name_only
}

/// E09 T50 (increment 5's design §97, "The census"): every town's guild as the game's build drew
/// it ([`guild_drawn`]), what it shows at the start ([`guild_shown`]) and its Aurora set
/// ([`aurora_of`]), then the start's learning ([`start_learning`]); counted with the Aurora
/// Borealis and the Mana Vortices built. Checked (an error fails the map).
fn built_guilds(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    name: &str,
    census: &mut Guilds,
) -> Result<(), String> {
    let part = rules.towns();
    let params = part.params().ok_or("the town part has no parameters")?;
    let objects = game.adventure().map().towns();
    let scenario: BTreeSet<SpellId> = setup.banned_spells.iter().copied().collect();
    let mut taught = Vec::with_capacity(setup.towns.len());
    for ((town_setup, &object), index) in setup.towns.iter().zip(objects).zip(0u16..) {
        let id = TownId::new(index);
        let at = |e: String| format!("town {index}: {e}");
        let towns = game.towns();
        let (town, statics) = (towns.get(id).zip(towns.town_static(id)))
            .ok_or_else(|| at("not in the store".to_owned()))?;
        let record = (part.town(town.faction())).ok_or_else(|| at("no record".to_owned()))?;
        let sets = DrawSets {
            required: town_setup.required_spells.iter().copied().collect(),
            banned: town_setup.banned_spells.iter().copied().collect(),
            scenario: scenario.clone(),
        };
        let fixed = matches!(town_setup.faction, TownFaction::Fixed(_));
        let mut add = |what, n| census.add(what, n, name);
        guild_drawn(town, record, (params, rules.core()), &sets, fixed, &mut add).map_err(at)?;
        let owned = game.adventure().owner(object).is_some();
        let shown =
            guild_shown(town, record, (part, params), &sets, owned, &mut add).map_err(at)?;
        let aurora = aurora_of(rules.core(), &sets);
        if statics.aurora.iter().collect::<Vec<_>>() != aurora {
            return Err(at(format!(
                "Aurora set {:?}, the census's reading {aurora:?}",
                statics.aurora
            )));
        }
        let ever = |role: fn(&h3_towns::BuildingRoles) -> bool| {
            (town.built().iter())
                .filter_map(|b| record.building(b))
                .any(|b| role(&b.roles))
        };
        let (guild, borealis) = (ever(|r| r.guild.is_some()), ever(|r| r.aurora));
        let standing = (town.standing(record).iter())
            .filter_map(|b| record.building(b))
            .any(|b| b.roles.mana_vortex);
        add(AURORAS, usize::from(borealis));
        add(AURORAS_GUILD, usize::from(borealis && guild));
        add(VORTICES, usize::from(standing));
        // What the town teaches (TWN-GLD-004): nothing without a guild ever built; with the
        // Aurora Borealis its Aurora set; else what the guild shows.
        taught.push(match (guild, borealis) {
            (false, _) => None,
            (true, true) => Some(aurora),
            (true, false) => Some(shown),
        });
    }
    start_learning(setup, game, rules, &taught, name, census)
}

/// A town's guild slots by the census's own reading of TWN-GLD-002 (design §85, TD-25): at each
/// level 1 to 5 its candidates are the level's spells a guild may hold ([`never_in_guild`]) that
/// neither the town nor the scenario bans; its `guild_slots + 1` slots (at most
/// `MAX_GUILD_SLOTS`) hold first the candidates the town requires, in spell order, then distinct
/// candidates of a positive weight in the faction's record, until both run out, and the rest stay
/// empty; no spell twice in the guild. Counted: the slots drawn and left empty, the required
/// spells by what became of them, a town drawn short (an empty slot among those its faction's top
/// levels show, a Tower's Library counted: survey §1's short pools), with every slot empty and
/// with every spell excluded (no candidate at any level: the survey's 12; the neutral town of
/// each map keeps four, which its drawn faction may weigh 0).
fn guild_drawn(
    town: &h3_towns::Town,
    record: &h3_towns::TownRecord,
    (params, core): (&h3_towns::TownParams, &h3_content::Ruleset),
    sets: &DrawSets,
    fixed: bool,
    add: &mut impl FnMut(&'static str, usize),
) -> Result<(), String> {
    let roles = || record.buildings.iter().map(|b| &b.roles);
    let top = roles().filter_map(|r| r.guild).max().unwrap_or(0);
    let library = roles().any(|r| r.library);
    let (mut seen, mut short, mut any, mut open) = (BTreeSet::new(), false, false, false);
    for (level, &count) in (1..).zip(&params.guild_slots) {
        let count = usize::from(count);
        let drawn = (count + 1).min(h3_towns::MAX_GUILD_SLOTS);
        let candidates: Vec<SpellId> = spells_of(core)
            .filter(|&(id, spell)| {
                spell.level == level
                    && !never_in_guild(spell)
                    && !sets.banned.contains(&id)
                    && !sets.scenario.contains(&id)
            })
            .map(|(id, _)| id)
            .collect();
        let required: Vec<SpellId> = (candidates.iter().copied())
            .filter(|id| sets.required.contains(id))
            .collect();
        let weighted: BTreeSet<SpellId> = (candidates.iter().copied())
            .filter(|&id| !sets.required.contains(&id) && record.guild_weight(id) > 0)
            .collect();
        let filled = drawn.min(required.len() + weighted.len());
        let firsts = drawn.min(required.len());
        for (slot, spell) in town.guild().level(level).enumerate() {
            let at = || format!("level {level}'s slot {slot}");
            let Some(spell) = spell else {
                if slot < filled {
                    return Err(format!("{} empty with a spell to draw", at()));
                }
                continue;
            };
            let why = match core.spell(spell) {
                None => Some("not the core's"),
                Some(s) if never_in_guild(s) => Some("never in a guild"),
                Some(s) if s.level != level => Some("of another level"),
                _ if sets.banned.contains(&spell) => Some("the town bans it"),
                _ if sets.scenario.contains(&spell) => Some("the scenario bans it"),
                _ if !seen.insert(spell) => Some("twice in the guild"),
                _ if slot < firsts && required[slot] != spell => Some("not the required spell"),
                _ if slot >= firsts && (slot >= filled || !weighted.contains(&spell)) => {
                    Some("not drawable there")
                }
                _ => None,
            };
            if let Some(why) = why {
                return Err(format!("{}: {spell:?}, {why}", at()));
            }
        }
        add(SLOTS_FILLED, filled);
        add(SLOTS_EMPTY, drawn - filled);
        add(REQUIRED_FIRST, firsts);
        add(REQUIRED_PAST, required.len() - firsts);
        short |= level <= top && filled < count + usize::from(library);
        any |= filled > 0;
        open |= !candidates.is_empty();
    }
    let td_25 = sets.required.intersection(&sets.banned).count();
    add(TD_25, td_25);
    let scenario = sets.required.difference(&sets.banned);
    add(
        REQUIRED_SCENARIO,
        scenario.filter(|s| sets.scenario.contains(s)).count(),
    );
    add(SHORT, usize::from(short));
    add(SHORT_EMPTY, usize::from(short && !any));
    add(SHORT_BANNED, usize::from(short && !open));
    add(SHORT_FIXED, usize::from(short && fixed));
    Ok(())
}

/// What a town's guild shows at the start by the census's own reading of TWN-GLD-003 (design
/// §87): up to the highest level of a standing guild building, each level's first `guild_slots`
/// slots, one more with a Library ever built, cut at the first empty slot; checked against
/// `h3_towns::guild_level` and `shown`. Counted: the guilds standing (owned, by top level, one
/// without every level below its top), the Libraries, the required spells shown. The shown
/// spells, level after level.
fn guild_shown(
    town: &h3_towns::Town,
    record: &h3_towns::TownRecord,
    (part, params): (&h3_towns::TownRuleset, &h3_towns::TownParams),
    sets: &DrawSets,
    owned: bool,
    add: &mut impl FnMut(&'static str, usize),
) -> Result<Vec<SpellId>, String> {
    let roles = |set: h3_towns::BuildingSet| {
        (set.iter())
            .filter_map(|b| record.building(b))
            .map(|b| &b.roles)
    };
    let top = (roles(town.standing(record)).filter_map(|r| r.guild).max()).unwrap_or(0);
    let library = roles(town.built()).any(|r| r.library);
    let level_of = h3_towns::guild_level(town, part);
    if level_of != top {
        return Err(format!(
            "guild level {level_of}, the census's reading {top}"
        ));
    }
    let mut shown = Vec::new();
    for (level, &count) in (1..).zip(&params.guild_slots) {
        let count = if level <= top {
            usize::from(count) + usize::from(library)
        } else {
            0
        };
        let mine: Vec<SpellId> = (town.guild().level(level).take(count))
            .map_while(std::convert::identity)
            .collect();
        let engine: Vec<SpellId> = h3_towns::shown(town.guild(), town, part, level).collect();
        if mine != engine {
            return Err(format!(
                "level {level} shows {engine:?}, the census's reading {mine:?}"
            ));
        }
        shown.extend(mine);
    }
    if top > 0 {
        add(GUILDS_STANDING, 1);
        add(GUILDS_OWNED, usize::from(owned));
        add(GUILD_TOPS[usize::from(top.min(5)) - 1], 1);
        let levels: BTreeSet<u8> = roles(town.built()).filter_map(|r| r.guild).collect();
        add(
            GUILDS_GAP,
            usize::from((1..=top).any(|l| !levels.contains(&l))),
        );
    }
    add(LIBRARIES, usize::from(library));
    add(LIBRARIES_FIVE, usize::from(library && !owned && top == 5));
    let required = sets.required.iter().filter(|s| shown.contains(s)).count();
    add(REQUIRED_SHOWN, required);
    Ok(shown)
}

/// A town's Aurora set by the census's own reading of TWN-GLD-004's set (design §86,
/// `TWN-QUIRK-14`): every spell a guild may hold ([`never_in_guild`]) that the town does not ban,
/// less the scenario's bans when the core's `quirk.town.aurora_ignores_map_bans` is off; in spell
/// order.
fn aurora_of(core: &h3_content::Ruleset, sets: &DrawSets) -> Vec<SpellId> {
    let scenario = !core.quirks().is_enabled(AURORA_IGNORES_MAP_BANS);
    spells_of(core)
        .filter(|&(id, spell)| {
            !never_in_guild(spell)
                && !sets.banned.contains(&id)
                && !(scenario && sets.scenario.contains(&id))
        })
        .map(|(id, _)| id)
        .collect()
}

/// The start's learning by the census's own reading (TD-10; TWN-GLD-005, TWN-SET-009; design
/// §89, survey `E09-guild.md` §10, §12): the visitor and the garrison hero of each player's main
/// town that generates its hero learn what the town teaches (`taught`, by `TownId`: its Aurora set
/// with the Aurora Borealis, else what its guild shows, nothing without a guild), each spell a
/// worn spell book and its learnable level (HER-SPL-005: Wisdom + 2) allow that it does not know;
/// every other hero on the map, a placed one on a town's entrance too, keeps its spells as built
/// ([`initial_spells`]). Each hero's spells checked as a set (and none twice). Counted: the heroes
/// on an entrance by kind, those in a town with a guild and with a book, what the main towns'
/// learned, those Wisdom's bound stops and the placed heroes whom their first trigger would teach.
fn start_learning(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    taught: &[Option<Vec<SpellId>>],
    name: &str,
    census: &mut Guilds,
) -> Result<(), String> {
    let core = rules.core();
    let adventure = game.adventure();
    let mains: BTreeSet<TownId> = (setup.players.iter())
        .filter_map(|player| player.start.main_town)
        .filter(|main| main.generates_hero)
        .map(|main| main.town)
        .collect();
    let mut stands = BTreeMap::<HeroId, TownId>::new();
    for (index, teaches) in (0u16..).zip(taught) {
        let town = TownId::new(index);
        let visitor = adventure.town_visitor(town);
        let garrison = adventure.town_hero(town).map(|hero| hero.id);
        census.add(GARRISON_HEROES, usize::from(garrison.is_some()), name);
        let visited = visitor.is_some() && teaches.is_some();
        census.add(GUILD_VISITED, usize::from(visited), name);
        for hero in [visitor, garrison].into_iter().flatten() {
            stands.insert(hero, town);
        }
    }
    let level = |spell: SpellId| core.spell(spell).map_or(u8::MAX, |s| s.level);
    for hero in adventure.heroes() {
        let details = (game.hero(hero.id)).ok_or_else(|| format!("{:?}: no record", hero.id))?;
        let initial = initial_spells(setup, core, hero.id, details.hero_type);
        let placed = hero.id.index() < setup.heroes.len();
        let town = stands.get(&hero.id).copied();
        let teaches = town
            .and_then(|t| taught.get(t.index()))
            .and_then(Option::as_ref);
        let pick = |a, b| if placed { a } else { b };
        census.add(ON_ENTRANCE, usize::from(town.is_some()), name);
        let kind = pick(PLACED_ON_ENTRANCE, MAIN_ON_ENTRANCE);
        census.add(kind, usize::from(town.is_some()), name);
        let mut learns = Vec::new();
        if let Some(spells) = teaches {
            census.add(pick(PLACED_IN_GUILD, MAIN_IN_GUILD), 1, name);
            if h3_heroes::wears_spell_book(details, core) {
                census.add(pick(PLACED_BOOK, MAIN_BOOK), 1, name);
                let top = h3_heroes::learn_level(details, core);
                let fresh = || spells.iter().copied().filter(|s| !initial.contains(s));
                let bound = fresh().any(|s| level(s) > top);
                census.add(WISDOM_BOUND, usize::from(bound), name);
                learns = fresh().filter(|&s| level(s) <= top).collect();
            }
        }
        let mut expected: BTreeSet<SpellId> = initial.iter().copied().collect();
        if town.is_some_and(|t| mains.contains(&t)) {
            census.add(MAIN_LEARNED, usize::from(!learns.is_empty()), name);
            census.add(SPELLS_LEARNED, learns.len(), name);
            expected.extend(&learns);
        } else if placed {
            census.add(PLACED_LATER, usize::from(!learns.is_empty()), name);
        }
        let knows: BTreeSet<SpellId> = details.spells.iter().copied().collect();
        if knows.len() != details.spells.len() || knows != expected {
            return Err(format!(
                "{:?} ({}) knows {:?}, the census's reading {expected:?}",
                hero.id,
                pick("placed", "a main town's"),
                details.spells
            ));
        }
        census.add(HEROES_CHECKED, 1, name);
    }
    Ok(())
}

/// A hero's spells as the build gives them before any learning (GAM-HER-001; E09 T37b): its
/// setup's customisations (none for a main town's hero) over its type's map-wide entry, else its
/// type's.
fn initial_spells(
    setup: &GameSetup,
    core: &h3_content::Ruleset,
    hero: HeroId,
    hero_type: HeroTypeId,
) -> Vec<SpellId> {
    let own = (setup.heroes.get(hero.index()))
        .map_or_else(HeroDetailsSetup::default, |h| h.details.clone());
    let entry = (setup.custom_types.iter())
        .find(|(t, _)| *t == hero_type)
        .map(|(_, entry)| entry);
    let custom = entry.map_or_else(|| own.clone(), |entry| own.over(entry));
    custom.spells.unwrap_or_else(|| {
        core.hero_type(hero_type)
            .map_or_else(Vec::new, |ty| ty.spells.clone())
    })
}

/// Prints the census of the guilds (E09 T50, [`map_guilds`], [`built_guilds`]) and checks it
/// against the survey's ([`SURVEY_GUILDS`]: `E09-guild.md` §1, §10); every town's guild and every
/// hero's spells at the start are checked as each game builds.
fn guild_differences(census: &Guilds) -> usize {
    println!(
        "  the mage guilds (seed {SEED}): the spell sets as the maps give them, every town's \
         guild checked against the census's walk of TWN-GLD-002 and -003 and its Aurora set, \
         every hero's spells at the start against TD-10:"
    );
    let maps = |what: &str| census.1.get(what).map_or(0, BTreeSet::len);
    for (what, n) in &census.0 {
        println!("    {what}: {n} ({} maps)", maps(what));
    }
    for what in [SHORT, LIBRARIES, AURORAS, VORTICES, PLACED_BOOK, TD_25] {
        if let Some(on) = census.1.get(what) {
            let names: Vec<&str> = on.iter().map(String::as_str).collect();
            println!("      {what}: {}", names.join(", "));
        }
    }
    let mut differences = 0;
    for (what, expected, on) in SURVEY_GUILDS {
        let found = census.0.get(what).copied().unwrap_or(0);
        if found != expected || on.is_some_and(|on| on != maps(what)) {
            let survey = on.map_or_else(String::new, |on| format!(" on {on} maps"));
            println!(
                "h3-map: the census's {what} ({found} on {} maps) is not the survey's \
                 ({expected}{survey})",
                maps(what)
            );
            differences += 1;
        }
    }
    differences
}

/// E09 T60a (increment 6's design note §117, "The census"; exit criterion 11): the town's trades
/// in the built games, counted with the maps each count is on: the Artifact Merchants' stock at the
/// start and on day 29 ([`stock_checked`]), every town's boat spot and each playable player's
/// count of Marketplaces at the start ([`built_trades`]).
#[derive(Default)]
struct TownTrades(
    BTreeMap<&'static str, usize>,
    BTreeMap<&'static str, BTreeSet<String>>,
);

impl TownTrades {
    /// `n` more of `what`, on `map` when `n` is above 0.
    fn add(&mut self, what: &'static str, n: usize, map: &str) {
        *self.0.entry(what).or_default() += n;
        if n > 0 {
            self.1.entry(what).or_default().insert(map.to_owned());
        }
    }
}

const SPOTS_CASTLE: &str = "boat spots of fixed Castles";
const SPOTS_FORTRESS: &str = "boat spots of fixed Fortresses";
const SPOTS_NECROPOLIS: &str = "boat spots of fixed Necropolises";
const SPOTS_RANDOM: &str = "boat spots of random towns";
const SPOTS_OTHER: &str = "boat spots of the other fixed factions' towns";
const SPOTS_TAKEN: &str = "boat spots of towns able to build a Shipyard, taken at the start";
const SPOTS_TAKEN_OTHER: &str = "boat spots of towns without a Shipyard, taken at the start";
const SHIPYARDS: &str = "Shipyards standing at the start";
const PLAYERS: &str = "playable players";
const PLAYERS_OWNING: &str = "playable players owning a town at the start";
const COUNTS: [&str; 4] = [
    "players starting with no Marketplace",
    "players starting with 1 Marketplace",
    "players starting with 2 Marketplaces",
    "players starting with 3 or more Marketplaces",
];
const MARKETPLACES: &str = "Marketplaces standing at the start";
const MARKETPLACES_OWNED: &str = "Marketplaces standing at the start, owned";
const STOCKS: &str = "stocks drawn (the start's and day 29's)";
const ENTRIES: [&str; 3] = [
    "stock entries a treasure",
    "stock entries a minor",
    "stock entries a major",
];
const FALLBACK: &str = "stock entries of another class (the picker's fallback)";
const EMPTY: &str = "stock entries empty (TWN-QUIRK-21)";
const PLACED: &str = "the start's entries holding one of the map's placed artifacts";
const TWICE: &str = "stocks holding an artifact twice";
const KEPT: &str = "day 29's entries holding one of the start's seven";

/// Survey `E09-trades.md`'s census (§1.3, §1.4) and the stock's shape (TWN-STK-001, -002: three
/// treasures, three minors and a major a draw, no map banning a whole class), each count with the
/// maps it is on where the survey names them; [`trade_differences`] checks the built games'
/// against them. Two differ from the survey's text, which read the maps rather than the built
/// games (its notes since T60a): `Resource War` and its allied copy build player 0's Fortress's
/// Marketplace by a day-1 town event (689 and 46 players with none and one, not 691 and 44), and
/// `Myth and Legend` places a boat on its Rampart's spot (town 17, a town without a Shipyard). The
/// stock's other counts (the placed artifacts, the repeats, the start's seven again) are printed,
/// each entry checked by [`stock_checked`].
const SURVEY_TOWN_TRADES: [(&str, usize, Option<usize>); 21] = [
    (SPOTS_CASTLE, 18, None),
    (SPOTS_FORTRESS, 5, None),
    (SPOTS_NECROPOLIS, 0, None),
    (SPOTS_RANDOM, 27, None),
    (SPOTS_OTHER, 17, None),
    (SPOTS_TAKEN, 0, None),
    (SPOTS_TAKEN_OTHER, 1, Some(1)),
    (SHIPYARDS, 9, None),
    (PLAYERS, 744, None),
    (PLAYERS_OWNING, 741, None),
    (COUNTS[0], 689, None),
    (COUNTS[1], 46, None),
    (COUNTS[2], 9, Some(3)),
    (COUNTS[3], 0, None),
    (MARKETPLACES, 148, None),
    (MARKETPLACES_OWNED, 64, None),
    (STOCKS, 320, Some(160)),
    (ENTRIES[0], 960, Some(160)),
    (ENTRIES[1], 960, Some(160)),
    (ENTRIES[2], 320, Some(160)),
    (FALLBACK, 0, None),
];

/// Whether `town`'s built buildings hold its record's building of key `key` (the census's own
/// reading, apart from the part's roles).
fn town_holds(rules: &GameRuleset, town: &h3_towns::Town, key: &str) -> bool {
    (rules.towns().town(town.faction()))
        .and_then(|record| record.building_by_key(key))
        .is_some_and(|building| town.built().contains(building))
}

/// E09 T60a: a built game's boat spots and Marketplaces (TWN-SET-011, TWN-MKT-001; survey
/// `E09-trades.md` §1.3, §1.4): each town's spot by its setup's faction (a random town's as
/// random), a spot a boat or a hero stands on, the Shipyards standing; each playable player's
/// Marketplaces at the start by the census's reading of its own towns, which
/// `h3_towns::marketplaces` must give too, and the Marketplaces standing, owned or not. Checked (an
/// error fails the map): a Shipyard standing without a spot, the engine's count not the census's.
fn built_trades(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    name: &str,
    census: &mut TownTrades,
) -> Result<(), String> {
    let adventure = game.adventure();
    let map = adventure.map();
    for (town, index) in setup.towns.iter().zip(0u16..) {
        let id = TownId::new(index);
        let stored = (game.towns().get(id)).ok_or_else(|| format!("town {index}: no record"))?;
        let spot = map.town_boat_spot(id);
        let shipyard = town_holds(rules, stored, "shipyard");
        census.add(SHIPYARDS, usize::from(shipyard), name);
        let Some(spot) = spot else {
            if shipyard {
                return Err(format!("town {index}: a Shipyard standing without a spot"));
            }
            continue;
        };
        let what = match town.faction {
            TownFaction::Random { .. } => SPOTS_RANDOM,
            TownFaction::Fixed(faction) => match faction.index() {
                0 => SPOTS_CASTLE,
                4 => SPOTS_NECROPOLIS,
                7 => SPOTS_FORTRESS,
                _ => SPOTS_OTHER,
            },
        };
        census.add(what, 1, name);
        let taken = adventure.boats().any(|(_, boat)| boat.tile == spot)
            || adventure.heroes().iter().any(|hero| hero.pos == spot);
        let able = (rules.towns().town(stored.faction()))
            .is_some_and(|record| record.building_by_key("shipyard").is_some());
        let by = if able { SPOTS_TAKEN } else { SPOTS_TAKEN_OTHER };
        census.add(by, usize::from(taken), name);
    }
    for &object in map.towns() {
        let Some(town) = map.town_id(object).and_then(|id| game.towns().get(id)) else {
            continue;
        };
        let marketplace = usize::from(town_holds(rules, town, "marketplace"));
        census.add(MARKETPLACES, marketplace, name);
        let owned = adventure.owner(object).is_some();
        census.add(MARKETPLACES_OWNED, marketplace * usize::from(owned), name);
    }
    let players = u8::try_from(game.players()).map_err(|_| "too many players")?;
    for player in (0..players).map(PlayerId::new) {
        let own: Vec<TownId> = (map.towns().iter())
            .filter(|&&object| adventure.owner(object) == Some(player))
            .filter_map(|&object| map.town_id(object))
            .collect();
        let read = (own.iter())
            .filter_map(|&id| game.towns().get(id))
            .filter(|town| town_holds(rules, town, "marketplace"))
            .count();
        let engine = h3_towns::marketplaces(game.towns(), rules.towns(), own.iter().copied());
        if engine != read {
            return Err(format!(
                "player {}: the engine counts {engine} Marketplaces, the census {read}",
                player.raw()
            ));
        }
        census.add(PLAYERS, 1, name);
        census.add(PLAYERS_OWNING, usize::from(!own.is_empty()), name);
        census.add(COUNTS[read.min(3)], 1, name);
    }
    Ok(())
}

/// E09 T60a: a game's Artifact Merchants' stock (TWN-STK-001, -002; survey `E09-trades.md` §3.1),
/// read apart from the picker: an entry per class of the town part's `merchants_stock`, each an
/// artifact the setup does not ban (the engine's packs hold none of the original's disabled 141 to
/// 143), of its entry's class, or where the setup bans every artifact of that class one of the four
/// classes (the fallback, never a special), and empty only where it bans every artifact of the
/// four. Counted: the entries by class, the fallback's, the empty ones, the stocks holding an
/// artifact twice; at the start (`start` none) the entries holding one of the map's placed
/// artifacts, on day 29 those holding one of the start's seven (`start`). Checked (an error fails
/// the map), with each entry's class: an entry holding a placed artifact (`EndTurn` picks none
/// up), one an earlier entry
/// holds, or one of the start's seven only where its class's pool can have run out (the marks
/// restart from the bans only then, E09 decision 223): the class's allowed artifacts no more than
/// the map's placed ones of the class, the build's draws of the class (every object's resolved
/// artifacts, a bound from above: a Black Market's stock, a bank's, a random artifact's), the
/// start's entries of the class (day 29) and the class's entries drawn before it.
fn stock_checked(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    (name, start): (&str, Option<&[Option<h3_content::ArtifactTypeId>]>),
    census: &mut TownTrades,
) -> Result<(), String> {
    use h3_content::ArtifactClass;
    const FOUR: [ArtifactClass; 4] = [
        ArtifactClass::Treasure,
        ArtifactClass::Minor,
        ArtifactClass::Major,
        ArtifactClass::Relic,
    ];
    let core = rules.core();
    let classes = (rules.towns().params()).map_or(&[][..], |p| p.merchants_stock.as_slice());
    let stock = game.adventure().merchants_stock();
    if stock.len() != classes.len() {
        return Err(format!(
            "{} entries for {} classes",
            stock.len(),
            classes.len()
        ));
    }
    let banned = |id: h3_content::ArtifactTypeId| setup.banned_artifacts.contains(&id);
    let allowed = |class: ArtifactClass| {
        (core.artifacts().iter().enumerate())
            .filter(|(_, artifact)| artifact.class == class)
            .filter_map(|(index, _)| h3_content::ArtifactTypeId::from_index(index))
            .any(|id| !banned(id))
    };
    census.add(STOCKS, 1, name);
    let placed: Vec<h3_content::ArtifactTypeId> = (setup.map.objects.iter())
        .filter(|object| {
            (object.object_type)
                .and_then(|ty| rules.adventure().object_type(ty))
                .is_some_and(|ty| matches!(ty.kind, ObjectKind::Artifact { classes: None }))
        })
        .filter_map(|object| match &object.holds {
            Holds::Artifact(item) => Some(item.artifact),
            _ => None,
        })
        .collect();
    let mut drawn_by_build = Vec::new();
    for object in game.adventure().map().objects() {
        drawn_by_build.extend_from_slice(object.resolved.stock());
        match &object.resolved {
            h3_adventure::Resolved::Artifact(artifact) => drawn_by_build.push(*artifact),
            h3_adventure::Resolved::Bank { artifacts, .. } => drawn_by_build.extend(artifacts),
            _ => {}
        }
    }
    let of = |class: ArtifactClass, ids: &mut dyn Iterator<Item = h3_content::ArtifactTypeId>| {
        ids.filter(|&id| core.artifact(id).is_some_and(|a| a.class == class))
            .count()
    };
    let earlier = start.unwrap_or(&[]);
    for (at, (entry, &class)) in stock.iter().zip(classes).enumerate() {
        let Some(artifact) = *entry else {
            if FOUR.iter().any(|&c| allowed(c)) {
                return Err(format!("entry {at} empty with an artifact left: {stock:?}"));
            }
            census.add(EMPTY, 1, name);
            continue;
        };
        let drawn = core
            .artifact(artifact)
            .ok_or_else(|| format!("entry {at}: no artifact {artifact:?}"))?
            .class;
        if banned(artifact) {
            return Err(format!("entry {at}: a banned artifact {artifact:?}"));
        }
        if drawn == class {
            let by = ENTRIES.get(class as usize).copied().unwrap_or(FALLBACK);
            census.add(by, 1, name);
            let before: Vec<_> = stock[..at].iter().flatten().copied().collect();
            let again = before.contains(&artifact)
                || earlier.contains(&Some(artifact))
                || placed.contains(&artifact);
            let allowed_n = of(
                class,
                &mut (0..core.artifacts().len())
                    .filter_map(h3_content::ArtifactTypeId::from_index)
                    .filter(|&id| !banned(id)),
            );
            let given = of(class, &mut placed.iter().copied())
                + of(class, &mut drawn_by_build.iter().copied())
                + of(class, &mut earlier.iter().flatten().copied())
                + of(class, &mut before.iter().copied());
            if again && given < allowed_n {
                return Err(format!(
                    "entry {at}: {artifact:?} again with its class's pool not run out \
                     ({given} given of {allowed_n})"
                ));
            }
        } else if !allowed(class) && FOUR.contains(&drawn) {
            census.add(FALLBACK, 1, name);
        } else {
            return Err(format!(
                "entry {at}: {artifact:?} of {drawn:?} for {class:?}"
            ));
        }
    }
    let drawn: Vec<_> = stock.iter().flatten().collect();
    let twice = (drawn.iter().enumerate()).any(|(i, a)| drawn[..i].contains(a));
    census.add(TWICE, usize::from(twice), name);
    match start {
        None => {
            let n = drawn.iter().filter(|a| placed.contains(a)).count();
            census.add(PLACED, n, name);
        }
        Some(start) => {
            let n = drawn.iter().filter(|&&a| start.contains(&Some(*a))).count();
            census.add(KEPT, n, name);
        }
    }
    Ok(())
}

/// E09 T60a: the stock played by `EndTurn` alone to day 29 (TWN-STK-002; GAM-CAL-002): unchanged
/// after every turn's end but the one that starts the second month, which draws it anew
/// ([`stock_checked`] on day 29, against the start's seven). Checked (an error fails the map).
fn played_stock(
    setup: &GameSetup,
    mut game: GameState,
    rules: &GameRuleset,
    name: &str,
    census: &mut TownTrades,
) -> Result<(), String> {
    stock_checked(setup, &game, rules, (name, None), census)
        .map_err(|e| format!("the start's: {e}"))?;
    let start = game.adventure().merchants_stock().to_vec();
    let mut sink = Vec::new();
    while game.day() < GROWTH_DAYS {
        let day = game.day();
        let player = (game.turn_group().iter().copied())
            .find(|&player| game.is_acting(player))
            .ok_or_else(|| format!("day {day}: no player acting"))?;
        let before = game.adventure().merchants_stock().to_vec();
        let end = h3_game::apply(
            &mut game,
            rules,
            Actor::Player(player),
            GameCommand::EndTurn,
            &mut sink,
        );
        end.map_err(|e| format!("day {day}: EndTurn refused: {e:?}"))?;
        sink.clear();
        if game.day() == GROWTH_DAYS {
            stock_checked(setup, &game, rules, (name, Some(&start)), census)
                .map_err(|e| format!("day {GROWTH_DAYS}'s: {e}"))?;
        } else if game.adventure().merchants_stock() != &before[..] {
            return Err(format!("day {}: the stock changed", game.day()));
        }
    }
    Ok(())
}

/// E09 T60a: the town's trades' census printed and checked against the survey's
/// ([`SURVEY_TOWN_TRADES`]); the number of differences.
fn trade_differences(census: &TownTrades) -> usize {
    println!(
        "  the town's trades (seed {SEED}): the boat spots, the players' Marketplaces at the start \
         and the Artifact Merchants' stock at the start and on day {GROWTH_DAYS}, each checked:"
    );
    let maps = |what: &str| census.1.get(what).map_or(0, BTreeSet::len);
    for (what, n) in &census.0 {
        println!("    {what}: {n} ({} maps)", maps(what));
    }
    for what in [
        COUNTS[2],
        SPOTS_TAKEN_OTHER,
        PLACED,
        TWICE,
        KEPT,
        FALLBACK,
        EMPTY,
    ] {
        if let Some(on) = census.1.get(what) {
            let names: Vec<&str> = on.iter().map(String::as_str).collect();
            println!("      {what}: {}", names.join(", "));
        }
    }
    let mut differences = 0;
    for (what, expected, on) in SURVEY_TOWN_TRADES {
        let found = census.0.get(what).copied().unwrap_or(0);
        if found != expected || on.is_some_and(|on| on != maps(what)) {
            let survey = on.map_or_else(String::new, |on| format!(" on {on} maps"));
            println!(
                "h3-map: the census's {what} ({found} on {} maps) is not the survey's \
                 ({expected}{survey})",
                maps(what)
            );
            differences += 1;
        }
    }
    differences
}

/// E09 T71a (increment 7's design note §136, "the census"; exit criterion 12): the buildings for
/// heroes and the town's creature upgrade in the built games at the start, counted with the maps
/// each count is on ([`built_hero_buildings`]); its keys are the census's labels.
#[derive(Default)]
struct HeroBuildings(BTreeMap<String, usize>, BTreeMap<String, BTreeSet<String>>);

impl HeroBuildings {
    /// `n` more of `what`, on `map` when `n` is above 0.
    fn add(&mut self, what: impl Into<String>, n: usize, map: &str) {
        let what = what.into();
        if n > 0 {
            (self.1.entry(what.clone()).or_default()).insert(map.to_owned());
        }
        *self.0.entry(what).or_default() += n;
    }
}

/// Increment 7's twelve buildings (survey `E09-hero-buildings.md` §1.2) by their base pack keys,
/// with the census's names: the Castle's Stables and Lighthouse, the Rampart's Mystic Pond and
/// Treasury, the Tower's Lookout Tower and Wall of Knowledge, the Inferno's Order of Fire, the
/// Necropolis's Cover of Darkness and Necromancy Amplifier, the Stronghold's Academy of Battle
/// Scholars and Hall of Valhalla, the Fortress's Cage of Warlords.
const TWELVE: [(&str, &str); 12] = [
    ("stables", "the Stables"),
    ("lighthouse", "the Lighthouse"),
    ("mystic_pond", "the Mystic Pond"),
    ("treasury", "the Treasury"),
    ("lookout_tower", "the Lookout Tower"),
    ("wall_of_knowledge", "the Wall of Knowledge"),
    ("order_of_fire", "the Order of Fire"),
    ("cover_of_darkness", "the Cover of Darkness"),
    ("necromancy_amplifier", "the Necromancy Amplifier"),
    ("battle_scholar_academy", "the Academy of Battle Scholars"),
    ("hall_of_valhalla", "the Hall of Valhalla"),
    ("cage_of_warlords", "the Cage of Warlords"),
];

/// The five buildings a hero visits once (TWN-ONC-001), by key.
const ONCE: [&str; 5] = [
    "wall_of_knowledge",
    "order_of_fire",
    "battle_scholar_academy",
    "hall_of_valhalla",
    "cage_of_warlords",
];

const HB_TOWNS: &str = "towns with one of the twelve at the start";
const HB_TOWNS_NEUTRAL: &str = "towns with one of the twelve at the start, neutral";
const HB_HEROES_VISITED: &str =
    "heroes at the start in a town with the Stables or a building visited once";
const HB_HEROES_TWELVE: &str = "heroes at the start in a town with one of the twelve";
const HB_GARRISON_HEROES: &str = "garrison heroes at the start";
const HB_AFLOAT: &str = "heroes in a boat at the start";
const HB_ENTRANCE_OWN: &str = "heroes on a town's entrance at the start: their own player's";
const HB_ENTRANCE_ALLY: &str = "heroes on a town's entrance at the start: an ally's (T-29)";
const HB_ENTRANCE_ENEMY: &str = "heroes on a town's entrance at the start: another team's (T-29)";
const HB_ENTRANCE_NEUTRAL: &str = "heroes on a town's entrance at the start: a neutral town's";
const HB_UPGRADED: &str = "towns with an upgraded dwelling at the start";
const HB_UPGRADED_OWNED: &str = "towns with an upgraded dwelling at the start, owned";
const HB_UPGRADED_LEVELS: [[&str; 7]; 2] = [
    [
        "owned towns with the upgraded dwelling of level 1",
        "owned towns with the upgraded dwelling of level 2",
        "owned towns with the upgraded dwelling of level 3",
        "owned towns with the upgraded dwelling of level 4",
        "owned towns with the upgraded dwelling of level 5",
        "owned towns with the upgraded dwelling of level 6",
        "owned towns with the upgraded dwelling of level 7",
    ],
    [
        "neutral towns with the upgraded dwelling of level 1",
        "neutral towns with the upgraded dwelling of level 2",
        "neutral towns with the upgraded dwelling of level 3",
        "neutral towns with the upgraded dwelling of level 4",
        "neutral towns with the upgraded dwelling of level 5",
        "neutral towns with the upgraded dwelling of level 6",
        "neutral towns with the upgraded dwelling of level 7",
    ],
];
const HB_UPGRADABLE_OWNED: &str = "owned towns holding an upgradable stack at the start";
const HB_UPGRADABLE_NEUTRAL: &str = "neutral towns holding an upgradable stack at the start";
const HB_STACKS_VISITOR: &str = "upgradable stacks at the start: a visitor's";
const HB_STACKS_GARRISON: &str = "upgradable stacks at the start: a garrison's";
const HB_NECROPOLIS: &str = "Necropolis towns";
const HB_NECROPOLIS_OWNED: &str = "Necropolis towns, owned";
const HB_COVER_OWNED: &str = "owned Necropolis towns with the Cover at the start";
const HB_COVER_ABLE: &str = "owned Necropolis towns without the Cover, not forbidden";
const HB_CASTLE_SPOTS: &str = "Castle towns with a boat spot";
const HB_CASTLE_SPOTS_OWNED: &str = "Castle towns with a boat spot, owned";
const HB_CASTLE_SHIPYARDS: &str = "Castle towns with a Shipyard at the start";
const HB_CASTLE_SHIPYARDS_OWNED: &str = "Castle towns with a Shipyard at the start, owned";
const HB_FORTRESS_SHIPYARDS: &str = "Fortress towns with a Shipyard at the start";

/// Survey `E09-hero-buildings.md`'s census (§1.2 to §1.7; seed 0 where a random town, a main
/// town's hero or a random hero is involved), each count with the maps it is on where the survey
/// names them; [`hero_building_differences`] checks the built games' against them. Each of the
/// twelve's counts the survey's §1.2 gives: built at the start (and neutral), forbidden by the
/// map, built by a town event (and already standing). Three differ from the survey's text (its
/// notes since T71a): the twelve stand in **27** towns, not 26 (§1.2's own rows: Pandora's Box
/// #26, Valleys of War #3, the four Lookout towns and the three Cover towns each hold two, 36
/// less 9); the 13 neutral towns with an upgradable stack are on **12** maps, not 11 (§1.4); and
/// §1.6's "28 owned Necropolis towns that can build the Cover on 20 maps" are all 28 owned ones
/// (§1.1: 18 fixed, 10 random), on 27 maps, of which **27 on 26** can (Knee Deep in the Dead's
/// stands).
const SURVEY_HERO_BUILDINGS: [(&str, usize, Option<usize>); 76] = [
    ("the Stables: built at the start", 5, Some(4)),
    ("the Stables: built at the start, neutral", 5, Some(4)),
    ("the Stables: forbidden", 1, Some(1)),
    ("the Stables: built by a town event", 0, None),
    ("the Lighthouse: built at the start", 1, Some(1)),
    ("the Lighthouse: built at the start, neutral", 1, Some(1)),
    ("the Lighthouse: forbidden", 0, None),
    ("the Lighthouse: built by a town event", 0, None),
    ("the Mystic Pond: built at the start", 5, Some(5)),
    ("the Mystic Pond: built at the start, neutral", 5, Some(5)),
    ("the Mystic Pond: forbidden", 0, None),
    ("the Mystic Pond: built by a town event", 0, None),
    ("the Treasury: built at the start", 3, Some(3)),
    ("the Treasury: built at the start, neutral", 3, Some(3)),
    ("the Treasury: forbidden", 4, Some(1)),
    ("the Treasury: built by a town event", 0, None),
    ("the Lookout Tower: built at the start", 4, Some(4)),
    ("the Lookout Tower: built at the start, neutral", 4, Some(4)),
    ("the Lookout Tower: forbidden", 0, None),
    ("the Lookout Tower: built by a town event", 0, None),
    ("the Wall of Knowledge: built at the start", 5, Some(5)),
    (
        "the Wall of Knowledge: built at the start, neutral",
        5,
        Some(5),
    ),
    ("the Wall of Knowledge: forbidden", 0, None),
    ("the Wall of Knowledge: built by a town event", 0, None),
    ("the Order of Fire: built at the start", 1, Some(1)),
    ("the Order of Fire: built at the start, neutral", 1, Some(1)),
    ("the Order of Fire: forbidden", 0, None),
    ("the Order of Fire: built by a town event", 0, None),
    ("the Cover of Darkness: built at the start", 3, Some(3)),
    (
        "the Cover of Darkness: built at the start, neutral",
        2,
        Some(2),
    ),
    ("the Cover of Darkness: forbidden", 0, None),
    ("the Cover of Darkness: built by a town event", 2, Some(2)),
    (
        "the Cover of Darkness: built by a town event, already standing",
        2,
        Some(2),
    ),
    ("the Necromancy Amplifier: built at the start", 4, Some(4)),
    (
        "the Necromancy Amplifier: built at the start, neutral",
        2,
        Some(2),
    ),
    ("the Necromancy Amplifier: forbidden", 2, Some(2)),
    ("the Necromancy Amplifier: built by a town event", 0, None),
    (
        "the Academy of Battle Scholars: built at the start",
        1,
        Some(1),
    ),
    (
        "the Academy of Battle Scholars: built at the start, neutral",
        1,
        Some(1),
    ),
    ("the Academy of Battle Scholars: forbidden", 0, None),
    (
        "the Academy of Battle Scholars: built by a town event",
        0,
        None,
    ),
    ("the Hall of Valhalla: built at the start", 2, Some(2)),
    ("the Hall of Valhalla: built at the start, neutral", 0, None),
    ("the Hall of Valhalla: forbidden", 0, None),
    ("the Hall of Valhalla: built by a town event", 0, None),
    ("the Cage of Warlords: built at the start", 2, Some(2)),
    (
        "the Cage of Warlords: built at the start, neutral",
        1,
        Some(1),
    ),
    ("the Cage of Warlords: forbidden", 2, Some(2)),
    ("the Cage of Warlords: built by a town event", 0, None),
    (HB_TOWNS, 27, Some(18)),
    (HB_TOWNS_NEUTRAL, 22, None),
    (HB_HEROES_VISITED, 0, None),
    (HB_HEROES_TWELVE, 1, Some(1)),
    (HB_GARRISON_HEROES, 0, None),
    (HB_AFLOAT, 0, None),
    (HB_ENTRANCE_OWN, 561, None),
    (HB_ENTRANCE_ALLY, 0, None),
    (HB_ENTRANCE_ENEMY, 0, None),
    (HB_ENTRANCE_NEUTRAL, 0, None),
    (HB_UPGRADED, 93, Some(36)),
    (HB_UPGRADED_OWNED, 50, None),
    (HB_UPGRADABLE_OWNED, 13, Some(7)),
    (HB_UPGRADABLE_NEUTRAL, 13, Some(12)),
    (HB_STACKS_VISITOR, 24, None),
    (HB_STACKS_GARRISON, 20, None),
    (HB_NECROPOLIS, 75, Some(50)),
    (HB_NECROPOLIS_OWNED, 28, Some(27)),
    (HB_COVER_OWNED, 1, Some(1)),
    (HB_COVER_ABLE, 27, Some(26)),
    (HB_CASTLE_SPOTS, 24, None),
    (HB_CASTLE_SPOTS_OWNED, 12, None),
    (HB_CASTLE_SHIPYARDS, 7, None),
    (HB_CASTLE_SHIPYARDS_OWNED, 1, Some(1)),
    (HB_FORTRESS_SHIPYARDS, 2, None),
    ("the Cover of Darkness: forbidden, owned", 0, None),
    ("the Treasury: forbidden, owned", 4, Some(1)),
];

/// Survey §1.4's towns with an upgraded dwelling at the start by level, owned and neutral.
const SURVEY_UPGRADED_LEVELS: [[usize; 7]; 2] =
    [[48, 27, 24, 10, 4, 4, 4], [36, 37, 30, 24, 25, 16, 18]];

/// E09 T71a: a built game's buildings for heroes and upgradable stacks at the start (TWN-HBL-001,
/// TWN-ONC-001, TWN-STB-001, TWN-TRS-001, TWN-PND-001, TWN-LHT-001, TWN-COV-001, TWN-UPG-001,
/// TWN-SET-010; survey `E09-hero-buildings.md` §1.2 to §1.7): each of the twelve built at the
/// start (by the census's reading of its key), forbidden and built by a town event; the heroes in
/// such towns, in garrisons, in boats and on towns' entrances by the town's owner; the towns with
/// an upgraded dwelling by level and the stacks of their armies the town upgrades, by the
/// census's reading of the record (the faction's base creature of a level whose upgraded dwelling
/// stands, with an upgrade); the Necropolis towns with the Cover and those that may build it; the
/// Castle towns with a boat spot and a Shipyard. Checked (an error fails the map): the engine's
/// readings against the census's, `h3_towns::building_visit`'s Stables and building visited once,
/// `has_pond`, `treasury_gold`, `cover_radius`, `has_lighthouse` and each stack's
/// `town_upgrades` target.
fn built_hero_buildings(
    setup: &GameSetup,
    game: &GameState,
    rules: &GameRuleset,
    name: &str,
    census: &mut HeroBuildings,
) -> Result<(), String> {
    let adventure = game.adventure();
    let map = adventure.map();
    let part = rules.towns();
    census.add(HB_GARRISON_HEROES, adventure.town_heroes().len(), name);
    let afloat = adventure
        .heroes()
        .iter()
        .filter(|h| h.boat.is_some())
        .count();
    census.add(HB_AFLOAT, afloat, name);
    for index in 0..setup.towns.len() {
        let id = TownId::new(u16::try_from(index).map_err(|_| "too many towns")?);
        let town = (game.towns().get(id)).ok_or_else(|| format!("town {index}: no record"))?;
        let statics = (game.towns().town_static(id))
            .ok_or_else(|| format!("town {index}: no static part"))?;
        let object = (map.town_object(id)).ok_or_else(|| format!("town {index}: no object"))?;
        let record = (part.town(town.faction()))
            .ok_or_else(|| format!("town {index}: no record of its faction"))?;
        let owner = adventure.owner(object);
        let neutral = owner.is_none();
        let holds = |key: &str| town_holds(rules, town, key);
        let mut any = false;
        for (key, label) in TWELVE {
            let Some(building) = record.building_by_key(key) else {
                continue;
            };
            let built = town.built().contains(building);
            any |= built;
            census.add(
                format!("{label}: built at the start"),
                usize::from(built),
                name,
            );
            let what = format!("{label}: built at the start, neutral");
            census.add(what, usize::from(built && neutral), name);
            let forbidden = town.forbidden().contains(building);
            census.add(format!("{label}: forbidden"), usize::from(forbidden), name);
            let what = format!("{label}: forbidden, owned");
            census.add(what, usize::from(forbidden && !neutral), name);
            let events = (statics.events.iter())
                .filter(|event| event.buildings.contains(building))
                .count();
            census.add(format!("{label}: built by a town event"), events, name);
            let what = format!("{label}: built by a town event, already standing");
            census.add(what, events * usize::from(built), name);
        }
        census.add(HB_TOWNS, usize::from(any), name);
        census.add(HB_TOWNS_NEUTRAL, usize::from(any && neutral), name);
        // The engine's roles against the census's keys (TWN-HBL-001).
        let visit = h3_towns::building_visit(town, part);
        let once = ONCE.iter().any(|key| holds(key));
        let read = [
            ("the Stables' visit", visit.stables, holds("stables")),
            ("the visit once", visit.once.is_some(), once),
            (
                "the Pond",
                h3_towns::has_pond(town, part),
                holds("mystic_pond"),
            ),
            (
                "the Treasury",
                h3_towns::treasury_gold(town, part, 1_000) > 0,
                holds("treasury"),
            ),
            (
                "the Cover",
                h3_towns::cover_radius(town, part).is_some(),
                holds("cover_of_darkness"),
            ),
            (
                "the Lighthouse",
                h3_towns::has_lighthouse(town, part),
                holds("lighthouse"),
            ),
        ];
        if let Some((what, engine, _)) = read.iter().find(|(_, engine, own)| engine != own) {
            return Err(format!("town {index}: the engine reads {what} as {engine}"));
        }
        // The heroes in the town (survey §1.3) and on its entrance (§1.7, T-29).
        let visitor = adventure
            .town_visitor(id)
            .and_then(|hero| adventure.hero(hero));
        let garrison = adventure.town_hero(id);
        let heroes = usize::from(visitor.is_some()) + usize::from(garrison.is_some());
        let visited = holds("stables") || once;
        census.add(HB_HEROES_VISITED, heroes * usize::from(visited), name);
        census.add(HB_HEROES_TWELVE, heroes * usize::from(any), name);
        if let Some(entrance) = map.town_entrance(id) {
            for hero in adventure.heroes().iter().filter(|h| h.pos == entrance) {
                let what = match owner {
                    None => HB_ENTRANCE_NEUTRAL,
                    Some(owner) if owner == hero.owner => HB_ENTRANCE_OWN,
                    Some(owner) if adventure.allied(owner, hero.owner) => HB_ENTRANCE_ALLY,
                    Some(_) => HB_ENTRANCE_ENEMY,
                };
                census.add(what, 1, name);
            }
        }
        // The upgrade (survey §1.4; TWN-UPG-001): the census's reading of the record.
        let mut levels = [false; 7];
        for (at, building) in record.buildings.iter().enumerate() {
            let Some(dwelling) = building.roles.dwelling.filter(|d| d.step != 0) else {
                continue;
            };
            let id = (h3_towns::BuildingId::from_index(at)).ok_or("a building's index")?;
            if let Some(level) = (levels.get_mut(usize::from(dwelling.line) - 1))
                .filter(|_| town.built().contains(id))
            {
                *level = true;
            }
        }
        if levels.iter().any(|&level| level) {
            census.add(HB_UPGRADED, 1, name);
            census.add(HB_UPGRADED_OWNED, usize::from(!neutral), name);
            for (level, &built) in levels.iter().enumerate() {
                let what = HB_UPGRADED_LEVELS[usize::from(neutral)][level];
                census.add(what, usize::from(built), name);
            }
        }
        let upgrades = h3_towns::town_upgrades(town, part);
        let target = |creature: CreatureTypeId| {
            (record.creatures.iter().zip(levels))
                .find(|(level, built)| *built && level.base() == creature)
                .and_then(|(level, _)| level.step(1))
        };
        let armies = [
            (
                HB_STACKS_VISITOR,
                visitor.map_or(&[][..], |hero| &hero.army[..]),
            ),
            (
                HB_STACKS_GARRISON,
                adventure.town_garrison(object).unwrap_or_default(),
            ),
        ];
        let mut upgradable = false;
        for (what, army) in armies {
            for stack in army {
                let own = target(stack.creature);
                let engine = upgrades.target(stack.creature);
                if engine != own {
                    return Err(format!(
                        "town {index}: the engine upgrades {:?} into {engine:?}, the census {own:?}",
                        stack.creature
                    ));
                }
                census.add(what, usize::from(own.is_some()), name);
                upgradable |= own.is_some();
            }
        }
        let what = if neutral {
            HB_UPGRADABLE_NEUTRAL
        } else {
            HB_UPGRADABLE_OWNED
        };
        census.add(what, usize::from(upgradable), name);
        // The Cover's and the Lighthouse's towns (survey §1.6).
        // The original packs' order (Castle 0, Necropolis 4, Fortress 7), as [`built_trades`].
        let faction = town.faction().index();
        if faction == 4 {
            census.add(HB_NECROPOLIS, 1, name);
            census.add(HB_NECROPOLIS_OWNED, usize::from(!neutral), name);
            let cover = record.building_by_key("cover_of_darkness");
            let built = cover.is_some_and(|b| town.built().contains(b));
            let forbidden = cover.is_some_and(|b| town.forbidden().contains(b));
            census.add(HB_COVER_OWNED, usize::from(built && !neutral), name);
            let able = !built && !forbidden && !neutral;
            census.add(HB_COVER_ABLE, usize::from(able), name);
        }
        let shipyard = holds("shipyard");
        if faction == 0 {
            let spot = usize::from(map.town_boat_spot(id).is_some());
            census.add(HB_CASTLE_SPOTS, spot, name);
            census.add(HB_CASTLE_SPOTS_OWNED, spot * usize::from(!neutral), name);
            census.add(HB_CASTLE_SHIPYARDS, usize::from(shipyard), name);
            let owned = shipyard && !neutral;
            census.add(HB_CASTLE_SHIPYARDS_OWNED, usize::from(owned), name);
        }
        if faction == 7 {
            census.add(HB_FORTRESS_SHIPYARDS, usize::from(shipyard), name);
        }
    }
    Ok(())
}

/// E09 T71a: the buildings for heroes' census printed and checked against the survey's
/// ([`SURVEY_HERO_BUILDINGS`], [`SURVEY_UPGRADED_LEVELS`]); the number of differences.
fn hero_building_differences(census: &HeroBuildings) -> usize {
    println!(
        "  the buildings for heroes and the town's upgrade at the start (seed {SEED}), checked:"
    );
    let maps = |what: &str| census.1.get(what).map_or(0, BTreeSet::len);
    for (what, n) in &census.0 {
        println!("    {what}: {n} ({} maps)", maps(what));
    }
    for what in [
        HB_HEROES_TWELVE,
        HB_UPGRADABLE_OWNED,
        HB_UPGRADABLE_NEUTRAL,
        HB_COVER_OWNED,
    ] {
        if let Some(on) = census.1.get(what) {
            let names: Vec<&str> = on.iter().map(String::as_str).collect();
            println!("      {what}: {}", names.join(", "));
        }
    }
    let levels = (HB_UPGRADED_LEVELS.iter().flatten())
        .zip(SURVEY_UPGRADED_LEVELS.iter().flatten())
        .map(|(&what, &expected)| (what, expected, None));
    let mut differences = 0;
    for (what, expected, on) in SURVEY_HERO_BUILDINGS.into_iter().chain(levels) {
        let found = census.0.get(what).copied().unwrap_or(0);
        if found != expected || on.is_some_and(|on| on != maps(what)) {
            let survey = on.map_or_else(String::new, |on| format!(" on {on} maps"));
            println!(
                "h3-map: the census's {what} ({found} on {} maps) is not the survey's \
                 ({expected}{survey})",
                maps(what)
            );
            differences += 1;
        }
    }
    differences
}

/// E09 T84: increment 8's census (survey `E09-travel-grail.md` §1; the town epic's design §143,
/// §156): each count with the maps it is on (as [`HeroBuildings`]), and the Grail's candidates'
/// extremes, each with its map ([`TravelGrail::extreme`]).
#[derive(Default)]
struct TravelGrail(
    BTreeMap<String, usize>,
    BTreeMap<String, BTreeSet<String>>,
    BTreeMap<&'static str, (usize, String)>,
);

impl TravelGrail {
    /// `n` more of `what`, on `map` when `n` is above 0.
    fn add(&mut self, what: impl Into<String>, n: usize, map: &str) {
        let what = what.into();
        if n > 0 {
            (self.1.entry(what.clone()).or_default()).insert(map.to_owned());
        }
        *self.0.entry(what).or_default() += n;
    }

    /// `value` of `what` on `map`, kept when it is the fewest so far (with `most`, the most); on
    /// a tie the first map in the maps' order.
    fn extreme(&mut self, what: &'static str, (value, most): (usize, bool), map: &str) {
        let kept = (self.2.entry(what)).or_insert_with(|| (value, map.to_owned()));
        if (most && value > kept.0) || (!most && value < kept.0) {
            *kept = (value, map.to_owned());
        }
    }
}

/// The Obelisks' class (TWN-OBL-001; survey `E09-travel-grail.md` §1, §4).
const OBELISK: u32 = 57;

/// The original's cap on the numbered Obelisks (survey §4: `setup_obelisk_index` stops at 48).
const OBELISK_CAP: usize = 48;

/// The Holes' class (survey §1, §7): each picture one tile, the object's position (E08 T72's
/// reading of the eight holes' `.msk`, the import's `GROUND_PICTURES`).
const HOLE: u32 = 124;

/// The towns' classes: 77 a random town, 98 a town of its subclass's faction.
const TOWN_CLASSES: [u32; 2] = [77, 98];

/// The class of a town of a fixed faction.
const FIXED_TOWN: u32 = 98;

/// The Inferno's subclass of class 98 (the original packs' order, as [`FACTIONS`]).
const INFERNO: u32 = 3;

/// The factions' names in the original packs' order (Castle 0 to Conflux 8).
const FACTION_NAMES: [&str; 9] = [
    "Castle",
    "Rampart",
    "Tower",
    "Inferno",
    "Necropolis",
    "Dungeon",
    "Stronghold",
    "Fortress",
    "Conflux",
];

/// A town's building bits' slots (`docs/formats/h3m.md`; survey §1): every faction's Grail's
/// building 17, the Inferno's Castle Gate 19.
const GRAIL_SLOT: usize = 17;
const CASTLE_GATE_SLOT: usize = 19;

/// The Grail's original artifact id and Town Portal's original spell id.
const GRAIL_ID: u16 = 2;
const TOWN_PORTAL: u8 = 9;

/// The terrain codes a Grail never lies under: water and rock.
const NOT_DIGGABLE: [u8; 2] = [8, 9];

/// The Grail's box (survey §6, `grail_place` 0x4C0870): its first column and row (10, 9), its
/// last the width less 10 and less 9 (the width for both), and its radius round the map's
/// centre without a Grail object.
const GRAIL_FIRST: (usize, usize) = (10, 9);
const GRAIL_LAST: (usize, usize) = (10, 9);
const GRAIL_CENTRE_RADIUS: usize = 127;

const TG_OBELISKS: &str = "Obelisks";
const TG_OBELISKS_UNDER: &str = "Obelisks underground";
const TG_OBELISKS_NUMBERED: &str = "Obelisks numbered at the new game";
const TG_OBELISKS_NO_ENTRANCE: &str = "Obelisks visited from no tile of the map";
const TG_OBELISKS_ENTRANCES: &str = "Obelisks visited from two or more tiles";
const TG_OBELISK_BUCKETS: [&str; 6] = [
    "maps with 1 to 4 Obelisks",
    "maps with 5 to 9 Obelisks",
    "maps with 10 to 14 Obelisks",
    "maps with 15 to 25 Obelisks",
    "maps with 26 to 48 Obelisks",
    "maps with more Obelisks than the cap",
];
const TG_GRAILS: &str = "Grail objects";
const TG_GRAILS_UNDER: &str = "Grail objects underground";
const TG_DRAWN: &str = "maps with Obelisks and no Grail object (the Grail drawn)";
const TG_NEITHER: &str = "maps with neither Obelisks nor a Grail object (no Grail)";
const TG_OBJECT_ONLY: &str = "maps with a Grail object and no Obelisk";
const TG_BOTH: &str = "maps with a Grail object and Obelisks";
const TG_PLACED_ANCHOR: &str = "Grails placed at the Grail object's tile (radius 0)";
const TG_PLACED_OBJECT: &str = "Grails drawn round a Grail object";
const TG_PLACED_CENTRE: &str = "Grails drawn round the map's centre";
const TG_PLACED_OTHER: &str = "Grails drawn round a Grail object on the other level";
const TG_NO_CANDIDATE: &str = "maps whose Grail finds no candidate (T-37)";
const TG_NONE_ON_LEVEL: &str = "maps with the Grail drawn and a level without a candidate";
const TG_FEWEST_OBJECT: &str = "the fewest candidates round a Grail object with a radius";
const TG_MOST_OBJECT: &str = "the most candidates round a Grail object with a radius";
const TG_FEWEST_DRAWN: &str = "the fewest candidates on a level holding one, the Grail drawn";
const TG_MOST_DRAWN: &str = "the most candidates on a level, the Grail drawn";
const TG_HOLES: &str = "Holes";
const TG_GRAIL_VICTORY: &str = "Grail victories (goal 4)";
const TG_GRAIL_VICTORY_TOWN: &str = "Grail victories naming a town";
const TG_GRAIL_VICTORY_ANY: &str = "Grail victories in any town";
const TG_GRAIL_VICTORY_OBJECT: &str = "Grail victories with a Grail object";
const TG_GRAIL_VICTORY_DRAWN: &str = "Grail victories with the Grail drawn";
const TG_GRAIL_VICTORY_NONE: &str = "Grail victories without a Grail in the ground";
const TG_BANNED: &str = "towns whose Grail's building a Grail victory bans";
const TG_NAMED: &str = "towns a Grail victory names";
const TG_GRAIL_HEROES: &str = "heroes placed carrying the Grail";
const TG_GRAIL_HEROES_BUILT: &str = "heroes carrying the Grail at the start";
const TG_GRAIL_CUSTOM: &str = "customised hero types carrying the Grail";
const TG_GRAIL_ELSEWHERE: &str =
    "the Grail given otherwise (an artifact object, a seer, an event, a Pandora's box, goal 0)";
const TG_GRAIL_BUILT: &str = "the Grail's building built at the start";
const TG_GRAIL_FORBIDDEN: &str = "the Grail's building forbidden";
const TG_INFERNOS: &str = "fixed Inferno towns";
const TG_INFERNOS_OWNED: &str = "fixed Inferno towns, owned at the start";
const TG_INFERNOS_NEUTRAL: &str = "fixed Inferno towns, neutral";
const TG_INFERNO_MAPS: [&str; 3] = [
    "maps with one fixed Inferno",
    "maps with two fixed Infernos",
    "maps with three or more fixed Infernos",
];
const TG_GATES_BUILT: &str = "fixed Infernos' Castle Gate built at the start";
const TG_GATES_FORBIDDEN: &str = "fixed Infernos' Castle Gate forbidden";
const TG_RANDOM_TOWNS: &str = "random towns";
const TG_RANDOM_INFERNOS: &str = "random towns drawn as Infernos";
const TG_TP_MAPS: &str = "maps banning Town Portal";
const TG_TP_TOWNS_BANNED: &str = "towns whose guild may not offer Town Portal";
const TG_TP_TOWNS_REQUIRED: &str = "towns whose guild must offer Town Portal";
const TG_TP_SCROLLS: &str = "spell scrolls of Town Portal";
const TG_TP_PANDORAS: &str = "Pandora's boxes giving Town Portal";
const TG_TP_EVENTS: &str = "events giving Town Portal";
const TG_TP_SEERS: &str = "seers giving Town Portal";
const TG_TP_SHRINES: &str = "shrines of Town Portal";
const TG_TP_HEROES: &str = "heroes placed knowing Town Portal";
const TG_TP_CUSTOM: &str = "customised hero types knowing Town Portal";
const TG_TP_GUILDS: &str = "guilds showing Town Portal at the start";
const TG_TP_KNOWN: &str = "heroes knowing Town Portal at the start";
const TG_TRANSPORT: &str = "transport victories (goal 10)";

/// Survey `E09-travel-grail.md`'s census (§1; seed 0 where a random town or the Grail's draw is
/// involved), each count with the maps it is on where the survey gives them;
/// [`travel_grail_differences`] checks the built games' against them. Two differ from the
/// survey's text (its §1 note since T84): the maps by their Obelisks are 28, **63**, **22** and
/// **14** in its buckets, not 28, 59, 27 and 13 (no choice of the buckets' bounds gives the
/// text's: a slip of its tally; the 127 maps and 1 051 Obelisks hold); and **two** Grail objects
/// have the radius 2 (the text lists 20 radii for its 21 objects).
const SURVEY_TRAVEL_GRAIL: [(&str, usize, Option<usize>); 77] = [
    (TG_OBELISKS, 1_051, Some(127)),
    (TG_OBELISKS_UNDER, 166, None),
    ("maps with Obelisks: RoE", 39, Some(39)),
    ("maps with Obelisks: AB", 49, Some(49)),
    ("maps with Obelisks: SoD", 39, Some(39)),
    ("maps with 1 to 4 Obelisks", 28, Some(28)),
    ("maps with 5 to 9 Obelisks", 63, Some(63)),
    ("maps with 10 to 14 Obelisks", 22, Some(22)),
    ("maps with 15 to 25 Obelisks", 14, Some(14)),
    ("maps with 26 to 48 Obelisks", 0, None),
    ("maps with more Obelisks than the cap", 0, None),
    (TG_OBELISKS_NUMBERED, 1_051, Some(127)),
    (TG_OBELISKS_NO_ENTRANCE, 0, None),
    (TG_OBELISKS_ENTRANCES, 0, None),
    (TG_GRAILS, 21, Some(21)),
    ("Grail objects: RoE", 5, Some(5)),
    ("Grail objects: AB", 12, Some(12)),
    ("Grail objects: SoD", 4, Some(4)),
    (TG_GRAILS_UNDER, 1, Some(1)),
    ("Grail objects of radius 0", 4, Some(4)),
    ("Grail objects of radius 1", 1, Some(1)),
    ("Grail objects of radius 2", 2, Some(2)),
    ("Grail objects of radius 3", 3, Some(3)),
    ("Grail objects of radius 5", 2, Some(2)),
    ("Grail objects of radius 8", 3, Some(3)),
    ("Grail objects of radius 10", 1, Some(1)),
    ("Grail objects of radius 15", 3, Some(3)),
    ("Grail objects of radius 100", 2, Some(2)),
    (TG_DRAWN, 106, Some(106)),
    (TG_NEITHER, 33, Some(33)),
    (TG_OBJECT_ONLY, 0, None),
    (TG_BOTH, 21, Some(21)),
    (TG_PLACED_ANCHOR, 4, Some(4)),
    (TG_PLACED_OBJECT, 17, Some(17)),
    (TG_PLACED_CENTRE, 106, Some(106)),
    (TG_NO_CANDIDATE, 0, None),
    (TG_NONE_ON_LEVEL, 2, Some(2)),
    (TG_HOLES, 732, Some(115)),
    (TG_GRAIL_VICTORY, 7, Some(7)),
    (TG_GRAIL_VICTORY_TOWN, 6, Some(6)),
    (TG_GRAIL_VICTORY_ANY, 1, Some(1)),
    (TG_GRAIL_VICTORY_OBJECT, 1, Some(1)),
    (TG_GRAIL_VICTORY_DRAWN, 4, Some(4)),
    (TG_GRAIL_VICTORY_NONE, 2, Some(2)),
    (
        "Obelisks on a Grail victory's map: Rebellion.h3m",
        4,
        Some(1),
    ),
    (
        "Obelisks on a Grail victory's map: Search for the Grail.h3m",
        11,
        Some(1),
    ),
    (
        "Obelisks on a Grail victory's map: The Challenge.h3m",
        14,
        Some(1),
    ),
    (
        "Obelisks on a Grail victory's map: Xathras Prize.h3m",
        2,
        Some(1),
    ),
    (TG_NAMED, 6, Some(6)),
    (TG_GRAIL_HEROES, 2, Some(2)),
    (TG_GRAIL_HEROES_BUILT, 2, Some(2)),
    (TG_GRAIL_CUSTOM, 0, None),
    (TG_GRAIL_ELSEWHERE, 0, None),
    (TG_GRAIL_BUILT, 10, None),
    ("the Grail's building built at the start: Castle", 1, None),
    ("the Grail's building built at the start: Tower", 2, None),
    (
        "the Grail's building built at the start: a random town",
        7,
        None,
    ),
    (TG_GRAIL_FORBIDDEN, 10, None),
    ("the Grail's building forbidden: Castle", 3, None),
    ("the Grail's building forbidden: Rampart", 3, None),
    ("the Grail's building forbidden: Tower", 1, None),
    ("the Grail's building forbidden: Inferno", 1, None),
    ("the Grail's building forbidden: Necropolis", 1, None),
    ("the Grail's building forbidden: a random town", 1, None),
    (TG_INFERNOS, 80, Some(42)),
    (TG_INFERNOS_OWNED, 56, None),
    (TG_INFERNOS_NEUTRAL, 24, None),
    ("maps with one fixed Inferno", 26, Some(26)),
    ("maps with two fixed Infernos", 5, Some(5)),
    ("maps with three or more fixed Infernos", 11, Some(11)),
    (TG_GATES_BUILT, 5, None),
    (TG_GATES_FORBIDDEN, 0, None),
    (TG_RANDOM_TOWNS, 876, None),
    (TG_TP_MAPS, 6, Some(6)),
    ("maps banning Town Portal: SoD", 6, Some(6)),
    (TG_TP_TOWNS_BANNED, 55, None),
    (TG_TP_TOWNS_REQUIRED, 0, None),
];

/// The rest of the survey's §1 census for Town Portal and goal 10 (its counts), split off
/// [`SURVEY_TRAVEL_GRAIL`] to keep each table short.
const SURVEY_TRAVEL_SOURCES: [(&str, usize, Option<usize>); 8] = [
    (TG_TP_SCROLLS, 4, None),
    (TG_TP_PANDORAS, 2, None),
    (TG_TP_EVENTS, 1, None),
    (TG_TP_SEERS, 0, None),
    (TG_TP_SHRINES, 0, None),
    (TG_TP_HEROES, 0, None),
    (TG_TP_CUSTOM, 0, None),
    (TG_TRANSPORT, 1, Some(1)),
];

/// The maps the survey's §1 names for a count (the file names, sorted).
const SURVEY_TRAVEL_GRAIL_MAPS: [(&str, &[&str]); 11] = [
    (
        "Grail objects of radius 0",
        &[
            "South of Hell (Allies).h3m",
            "South of Hell.h3m",
            "The Mandate of Heaven.h3m",
            "Tutorial.tut",
        ],
    ),
    ("Grail objects of radius 1", &["The Gauntlet.h3m"]),
    (TG_GRAILS_UNDER, &["Hold the middle.h3m"]),
    (
        TG_NONE_ON_LEVEL,
        &["Darwin's Prize(Allies).h3m", "Island of Fire.h3m"],
    ),
    (
        TG_GRAIL_VICTORY,
        &[
            "Rebellion.h3m",
            "Sangraal's Thief Allied.h3m",
            "Sangraal's Thief.h3m",
            "Search for the Grail.h3m",
            "The Challenge.h3m",
            "Tutorial.tut",
            "Xathras Prize.h3m",
        ],
    ),
    (TG_GRAIL_VICTORY_ANY, &["Search for the Grail.h3m"]),
    (TG_GRAIL_VICTORY_OBJECT, &["Tutorial.tut"]),
    (
        TG_GRAIL_VICTORY_DRAWN,
        &[
            "Rebellion.h3m",
            "Search for the Grail.h3m",
            "The Challenge.h3m",
            "Xathras Prize.h3m",
        ],
    ),
    (
        TG_GRAIL_VICTORY_NONE,
        &["Sangraal's Thief Allied.h3m", "Sangraal's Thief.h3m"],
    ),
    (
        TG_GRAIL_HEROES,
        &["Sangraal's Thief Allied.h3m", "Sangraal's Thief.h3m"],
    ),
    (TG_TRANSPORT, &["Vial of Life.h3m"]),
];

/// The Grail's candidates' extremes the survey's §1 gives (survey §6's rule, the census's own
/// diggable test), each with its map (the most round an object's the census's: the survey names
/// none). One differs from the survey's text (its §1 note since T84): the fewest on a level
/// holding one with the Grail drawn are **7**, on Dead and Buried's underground (307 of its box's
/// 323 tiles rock), not 42 on Too Many Monsters, whose one level holds **43**: a random hero
/// stands on the 43rd, which §6 judges by what lies under it and the survey's approximation from
/// the templates' masks took for the hero's.
const SURVEY_GRAIL_CANDIDATES: [(&str, usize, Option<&str>); 3] = [
    (TG_FEWEST_OBJECT, 1, Some("The Gauntlet.h3m")),
    (TG_MOST_OBJECT, 2_346, Some("Back For Revenge - Allied.h3m")),
    (TG_FEWEST_DRAWN, 7, Some("Dead and Buried.h3m")),
];

/// The edition of a map, as the survey's §1 names them.
const fn edition(raw: &RawMap) -> &'static str {
    match raw.header.version {
        Version::RoE => "RoE",
        Version::Ab => "AB",
        Version::Sod => "SoD",
    }
}

/// The template of a map's object.
fn template_of<'a>(raw: &'a RawMap, object: &Object) -> Option<&'a h3_map::model::Template> {
    raw.templates.get(usize::try_from(object.template).ok()?)
}

/// The tiles of a map of side `size` that `object`'s template blocks or is visited from, each as
/// (column, row, blocked, visited): the file's bit `j` of byte `i` of each mask is the tile
/// `7 − j` columns left of and `5 − i` rows above the object's position (`docs/formats/h3m.md`),
/// a cleared passability bit blocked, a set visitability bit visited; tiles off the map left out.
fn covered(
    object: &Object,
    template: &h3_map::model::Template,
    size: usize,
) -> Vec<(usize, usize, bool, bool)> {
    let mut cells = Vec::new();
    let rows = template.passable.iter().zip(&template.visitable);
    for (i, (&passable, &visitable)) in rows.enumerate() {
        for j in 0..8 {
            let blocked = passable >> j & 1 == 0;
            let visited = visitable >> j & 1 == 1;
            let x = usize::from(object.pos.x).checked_sub(7 - j);
            let y = usize::from(object.pos.y).checked_sub(5 - i);
            if let (Some(x), Some(y), true) = (x, y, blocked || visited)
                && x < size
                && y < size
            {
                cells.push((x, y, blocked, visited));
            }
        }
    }
    cells
}

/// The random dwellings' classes (216 to 218), which the game's build resolves into a dwelling of
/// another template (ADV-DWL-005, E08 T94a).
const RANDOM_DWELLINGS: [u32; 3] = [216, 217, 218];

/// The census's own diggable test at the new game (survey §1, §6, §7; TWN-GRL-001), a flag per
/// tile in the terrain's order: neither water nor rock; no object of the static layer blocks it
/// or is visited from it (an event's tile among them); no Hole lies on it (its picture's one
/// tile, the Hole's position). A hero, a boat and the Grail object are no objects of the static
/// layer ([`placed`]): their tiles are judged by what lies under them. A random dwelling covers
/// the tiles of the dwelling the build resolved it into (`objects`, the built static map's, at
/// its index among the static layer's: its anchor and masks, which [`built_dwellings`] checks),
/// not its placeholder's template: the original resolves it in the map's read
/// (`random_dwellings_resolve` 0x502B60), before `grail_place` 0x4C0870.
fn diggable_tiles(raw: &RawMap, objects: &[h3_adventure::MapObject]) -> Vec<bool> {
    let size = raw.terrain.size;
    let mut grid: Vec<bool> = (raw.terrain.tiles.iter())
        .map(|tile| !NOT_DIGGABLE.contains(&tile.terrain))
        .collect();
    let mut clear = |x: usize, y: usize, z: usize| {
        if x < size
            && y < size
            && let Some(tile) = grid.get_mut((z * size + y) * size + x)
        {
            *tile = false;
        }
    };
    for (index, (object, class)) in placed(raw).enumerate() {
        let z = usize::from(object.pos.z);
        if RANDOM_DWELLINGS.contains(&class) {
            let Some(built) = objects.get(index) else {
                continue;
            };
            let (x, y) = (usize::from(built.anchor.x), usize::from(built.anchor.y));
            let mask =
                h3_adventure::TileMask::from_bits(built.blocked.bits() | built.visitable.bits());
            for (column, row) in mask.offsets() {
                if let (Some(x), Some(y)) = (
                    x.checked_sub(usize::from(column)),
                    y.checked_sub(usize::from(row)),
                ) {
                    clear(x, y, z);
                }
            }
            continue;
        }
        let template = template_of(raw, object);
        for (x, y, _, _) in template.map_or_else(Vec::new, |t| covered(object, t, size)) {
            clear(x, y, z);
        }
        if class == HOLE {
            clear(usize::from(object.pos.x), usize::from(object.pos.y), z);
        }
    }
    grid
}

/// The census's candidates for the Grail round `centre` (column, row, level) with `radius` on a
/// map of side `size` (survey §6): the box's tiles clipped to the margins ([`GRAIL_FIRST`],
/// [`GRAIL_LAST`]), column outer, row inner, that `grid` ([`diggable_tiles`]) finds diggable; a
/// level past the map's holds none.
fn grail_candidates(
    grid: &[bool],
    size: usize,
    (x, y, level): (usize, usize, usize),
    radius: usize,
) -> Vec<(usize, usize)> {
    let columns =
        x.saturating_sub(radius).max(GRAIL_FIRST.0)..=(x + radius).min(size - GRAIL_LAST.0);
    let rows = y.saturating_sub(radius).max(GRAIL_FIRST.1)..=(y + radius).min(size - GRAIL_LAST.1);
    columns
        .flat_map(|column| rows.clone().map(move |row| (column, row)))
        .filter(|&(column, row)| {
            (grid.get((level * size + row) * size + column)).is_some_and(|&diggable| diggable)
        })
        .collect()
}

/// E09 T84: a built game's travel and Grail (TWN-OBL-001, TWN-GRL-001, TWN-GRB-001, TWN-CGT-001,
/// TWN-TPT-001; survey `E09-travel-grail.md` §1; the town epic's design §143, §156): the
/// Obelisks ([`obelisk_census`]), the Grail objects, the Grail's place and the Holes
/// ([`grail_census`]), the towns' Grail's buildings, the ban, the Infernos and their guilds' Town
/// Portal ([`town_census`]), and what gives the Grail and Town Portal ([`source_census`]). An
/// error fails the map.
fn travel_grail(
    raw: &RawMap,
    setup: &GameSetup,
    game: &GameState,
    (rules, name): (&GameRuleset, &str),
    census: &mut TravelGrail,
) -> Result<(), String> {
    let cap = rules.adventure().params().obelisks();
    if cap.map(usize::from) != Some(OBELISK_CAP) {
        return Err(format!(
            "the part's Obelisks' cap {cap:?}, the original's {OBELISK_CAP}"
        ));
    }
    let obelisks = obelisk_census(raw, game, name, census)?;
    grail_census(raw, setup, game, (rules, name), obelisks, census)?;
    town_census(raw, setup, game, (rules, name), census)?;
    source_census(raw, setup, game, (rules, name), census)
}

/// E09 T84: the Obelisks (survey §1, §4; TWN-OBL-001) by edition, level and the maps' buckets.
/// Checked: the new game's numbering (`StaticMap::obelisks`) is the census's own: the class-57
/// objects by their entrance (the tile they are visited from) level, row, column, then the
/// map's order, the first [`OBELISK_CAP`], each by its index among the static layer's objects
/// ([`placed`]). The number of Obelisks on the map.
fn obelisk_census(
    raw: &RawMap,
    game: &GameState,
    name: &str,
    census: &mut TravelGrail,
) -> Result<usize, String> {
    let size = raw.terrain.size;
    let objects = game.adventure().map().objects();
    let mut keys = Vec::new();
    let mut count = 0;
    for (index, (object, class)) in placed(raw).enumerate() {
        if class != OBELISK {
            continue;
        }
        count += 1;
        let anchor = Pos::new(
            u16::from(object.pos.x),
            u16::from(object.pos.y),
            object.pos.z,
        );
        if objects.get(index).map(|o| o.anchor) != Some(anchor) {
            return Err(format!(
                "the Obelisk at {anchor:?} is not the static layer's {index}"
            ));
        }
        census.add(TG_OBELISKS, 1, name);
        census.add(TG_OBELISKS_UNDER, usize::from(object.pos.z > 0), name);
        let template = template_of(raw, object).ok_or("an Obelisk without its template")?;
        let entrances: Vec<(usize, usize)> = (covered(object, template, size).into_iter())
            .filter(|&(_, _, _, visited)| visited)
            .map(|(x, y, _, _)| (y, x))
            .collect();
        census.add(
            TG_OBELISKS_NO_ENTRANCE,
            usize::from(entrances.is_empty()),
            name,
        );
        census.add(
            TG_OBELISKS_ENTRANCES,
            usize::from(entrances.len() > 1),
            name,
        );
        if let Some(&(y, x)) = entrances.iter().min() {
            keys.push((object.pos.z, y, x, index));
        }
    }
    keys.sort_unstable();
    let own: Vec<usize> = keys.iter().take(OBELISK_CAP).map(|key| key.3).collect();
    let numbered = game.adventure().map().obelisks();
    if numbered != own.as_slice() {
        return Err(format!(
            "the new game numbers the Obelisks {numbered:?}, the census {own:?}"
        ));
    }
    census.add(TG_OBELISKS_NUMBERED, numbered.len(), name);
    if count > 0 {
        census.add(format!("maps with Obelisks: {}", edition(raw)), 1, name);
        let bucket = match count {
            1..=4 => 0,
            5..=9 => 1,
            10..=14 => 2,
            15..=25 => 3,
            26..=OBELISK_CAP => 4,
            _ => 5,
        };
        census.add(TG_OBELISK_BUCKETS[bucket], 1, name);
    }
    Ok(count)
}

/// E09 T84: the Grail objects (survey §1, §6; TWN-GRL-001, the import's `MapSetup::grail`) by
/// edition, level and radius, the maps by their Grail objects and Obelisks, the Grail victories
/// by their town and their Grail, and the Holes. Checked: the import's Grail is the last Grail
/// object's position with its radius's low byte; the new game's place ([`StaticMap::grail`], its
/// presence buried) is the object's tile for a radius of 0, else one of the census's candidates
/// ([`grail_candidates`]) round the object on its level, else on the other, or round the map's
/// centre on a level holding one when the map has Obelisks and no Grail object, and none with
/// neither; drawn again from known streams ([`GRAIL_REPLAYS`]), the engine's place is the
/// census's own draw (the level, then the k-th candidate) from a twin stream; the engine's static
/// map judges every tile as the census's own diggable test ([`diggable_tiles`]); every Hole's tile
/// is a hole in the static map and never the Grail's.
///
/// [`StaticMap::grail`]: h3_adventure::StaticMap::grail
fn grail_census(
    raw: &RawMap,
    setup: &GameSetup,
    game: &GameState,
    (rules, name): (&GameRuleset, &str),
    obelisks: usize,
    census: &mut TravelGrail,
) -> Result<(), String> {
    let (size, levels) = (raw.terrain.size, raw.terrain.levels);
    let mut grails = Vec::new();
    for object in (raw.objects.iter()).filter(|o| class_of(raw, o) == Some(GRAIL)) {
        let Body::Grail { radius } = object.body else {
            return Err("a Grail object without its radius".to_owned());
        };
        let radius = radius.to_le_bytes()[0];
        census.add(TG_GRAILS, 1, name);
        census.add(format!("Grail objects: {}", edition(raw)), 1, name);
        census.add(TG_GRAILS_UNDER, usize::from(object.pos.z > 0), name);
        census.add(format!("Grail objects of radius {radius}"), 1, name);
        grails.push((object.pos, radius));
    }
    let last = grails.last().copied();
    let imported = (setup.map.grail).map(|g| ((g.anchor.x, g.anchor.y, g.anchor.level), g.radius));
    let own = last.map(|(at, radius)| ((u16::from(at.x), u16::from(at.y), at.z), radius));
    if imported != own {
        return Err(format!(
            "the Grail imported as {imported:?}, the census {own:?}"
        ));
    }
    let kind = match (last.is_some(), obelisks > 0) {
        (false, true) => TG_DRAWN,
        (false, false) => TG_NEITHER,
        (true, false) => TG_OBJECT_ONLY,
        (true, true) => TG_BOTH,
    };
    census.add(kind, 1, name);
    if let h3_map::model::Victory::Special {
        goal: h3_map::model::VictoryGoal::BuildGrail { pos },
        ..
    } = raw.victory
    {
        census.add(TG_GRAIL_VICTORY, 1, name);
        let any = pos.x == NO_OWNER;
        census.add(TG_GRAIL_VICTORY_ANY, usize::from(any), name);
        census.add(TG_GRAIL_VICTORY_TOWN, usize::from(!any), name);
        let ground = match (last, obelisks > 0) {
            (Some(_), _) => TG_GRAIL_VICTORY_OBJECT,
            (None, true) => TG_GRAIL_VICTORY_DRAWN,
            (None, false) => TG_GRAIL_VICTORY_NONE,
        };
        census.add(ground, 1, name);
        let what = format!("Obelisks on a Grail victory's map: {name}");
        census.add(what, obelisks, name);
    }
    // The census's own diggable test against the engine's static map, tile by tile.
    let map = game.adventure().map();
    let part = rules.adventure();
    let grid = diggable_tiles(raw, map.objects());
    let tile_of = |index: usize| {
        let narrow = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        let level = u8::try_from(index / (size * size)).unwrap_or(u8::MAX);
        Pos::new(narrow(index % size), narrow(index / size % size), level)
    };
    for (index, &own) in grid.iter().enumerate() {
        let pos = tile_of(index);
        let engine = map.tile(pos).is_some_and(|tile| {
            matches!(
                part.passage(tile.terrain),
                Some(h3_adventure::Passage::Land(_))
            ) && !tile.blocked
                && !tile.visitable
                && !tile.hole
        }) && map.events_at(pos).is_empty();
        if engine != own {
            return Err(format!(
                "{pos:?}: the engine's static map reads it diggable {engine}, the census {own}"
            ));
        }
    }
    // The Holes (survey §1: decorations, never diggable, never the Grail's tile).
    let place = map.grail();
    for object in (raw.objects.iter()).filter(|o| class_of(raw, o) == Some(HOLE)) {
        census.add(TG_HOLES, 1, name);
        let at = Pos::new(
            u16::from(object.pos.x),
            u16::from(object.pos.y),
            object.pos.z,
        );
        let on_map = usize::from(object.pos.x) < size && usize::from(object.pos.y) < size;
        if on_map && (!map.tile(at).is_some_and(|tile| tile.hole) || place == Some(at)) {
            return Err(format!(
                "the Hole at {at:?}: no hole in the static map, or the Grail's"
            ));
        }
    }
    // The place (TWN-GRL-001).
    if place.is_some() != game.adventure().grail_buried() {
        return Err(format!("the Grail at {place:?} is not buried there"));
    }
    let (centre, radius) = match last {
        Some((at, 0)) => {
            let anchor = Pos::new(u16::from(at.x), u16::from(at.y), at.z);
            if place != Some(anchor) {
                return Err(format!(
                    "the Grail at {place:?}, not its object's {anchor:?}"
                ));
            }
            census.add(TG_PLACED_ANCHOR, 1, name);
            return Ok(());
        }
        Some((at, radius)) => (
            (usize::from(at.x), usize::from(at.y), usize::from(at.z)),
            usize::from(radius),
        ),
        None if obelisks == 0 => {
            return match place {
                None => Ok(()),
                Some(place) => Err(format!(
                    "a Grail at {place:?} without Obelisks or an object"
                )),
            };
        }
        None => ((size / 2, size / 2, 0), GRAIL_CENTRE_RADIUS),
    };
    let candidates =
        |level: usize| grail_candidates(&grid, size, (centre.0, centre.1, level), radius);
    // The levels the Grail may lie on: round an object its own, else the other (at most the
    // map's levels passes); drawn round the centre, any holding a candidate.
    let allowed: Vec<usize> = if last.is_some() {
        let passes = [centre.2, centre.2 ^ 1].into_iter().take(levels);
        let first = passes
            .map(|level| (level, candidates(level).len()))
            .find(|&(_, n)| n > 0);
        if let Some((level, n)) = first {
            census.extreme(TG_FEWEST_OBJECT, (n, false), name);
            census.extreme(TG_MOST_OBJECT, (n, true), name);
            census.add(TG_PLACED_OTHER, usize::from(level != centre.2), name);
        }
        first.map(|(level, _)| level).into_iter().collect()
    } else {
        let counts: Vec<usize> = (0..levels).map(|level| candidates(level).len()).collect();
        census.add(TG_NONE_ON_LEVEL, usize::from(counts.contains(&0)), name);
        for &n in counts.iter().filter(|&&n| n > 0) {
            census.extreme(TG_FEWEST_DRAWN, (n, false), name);
            census.extreme(TG_MOST_DRAWN, (n, true), name);
        }
        (0..levels).filter(|&level| counts[level] > 0).collect()
    };
    let at = place.map(|p| (usize::from(p.x), usize::from(p.y), usize::from(p.level)));
    match at {
        None if allowed.is_empty() => census.add(TG_NO_CANDIDATE, 1, name),
        Some((x, y, level)) if allowed.contains(&level) && candidates(level).contains(&(x, y)) => {
            let what = if last.is_some() {
                TG_PLACED_OBJECT
            } else {
                TG_PLACED_CENTRE
            };
            census.add(what, 1, name);
        }
        _ => {
            return Err(format!(
                "the Grail at {place:?}, not a candidate on the levels {allowed:?} round {centre:?} \
                 with the radius {radius}"
            ));
        }
    }
    // The draw replayed (§6's draws: the level of a map of two levels without a Grail object,
    // then the k-th candidate when there are several): the engine's place with a known stream
    // is the census's k-th candidate drawn from its twin, and both streams end alike.
    let mut replay = game.adventure().clone();
    for seed in GRAIL_REPLAYS {
        let mut engine = h3_kernel::Rng::from_seed(seed);
        let mut own = engine.clone();
        replay.place_grail(part, setup.map.grail, &mut engine);
        let below = |rng: &mut h3_kernel::Rng, n: usize| {
            usize::try_from(rng.below(u32::try_from(n).unwrap_or(u32::MAX))).unwrap_or(0)
        };
        let first = match last {
            None if levels > 1 => below(&mut own, levels),
            _ => centre.2,
        };
        let passes = [first, first ^ 1].into_iter().take(levels);
        let drawn = (passes.map(|level| (level, candidates(level))))
            .find(|(_, tiles)| !tiles.is_empty())
            .and_then(|(level, tiles)| {
                let k = if tiles.len() > 1 {
                    below(&mut own, tiles.len())
                } else {
                    0
                };
                let narrow = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
                let (x, y) = tiles.get(k).copied()?;
                Some(Pos::new(narrow(x), narrow(y), u8::try_from(level).ok()?))
            });
        let engine_place = replay.map().grail();
        if (drawn.is_some() && engine_place != drawn) || engine != own {
            return Err(format!(
                "the Grail drawn with the stream {seed} at {engine_place:?}, the census's draw \
                 {drawn:?} (the streams alike: {})",
                engine == own
            ));
        }
    }
    Ok(())
}

/// The seeds of the Grail's replayed draws ([`grail_census`]): with each the engine places the
/// Grail again from a stream of its own, which the census's own draw must follow.
const GRAIL_REPLAYS: [u64; 4] = [1, 2, 3, 4];

/// The index of `record`'s first building with a role `role` gives.
fn role_building(
    record: &h3_towns::TownRecord,
    role: fn(&h3_towns::BuildingRoles) -> bool,
) -> Option<h3_towns::BuildingId> {
    (record.buildings.iter())
        .position(|building| role(&building.roles))
        .and_then(h3_towns::BuildingId::from_index)
}

/// E09 T84: the towns (survey §1, §8.2; TWN-GRB-001, TWN-CGT-001): the Grail's building built
/// and forbidden by the map (slot [`GRAIL_SLOT`]) by faction, the towns a Grail victory names and
/// bans, the fixed Infernos by owner and map with their Castle Gate (slot
/// [`CASTLE_GATE_SLOT`]), the random towns, and the guilds that may not or must offer Town Portal.
/// Checked against the census's reading of each town's bits: the engine's Grail's building (by
/// its role `grail`) built as the map says and forbidden as the map says or the Grail victory's
/// ban (a victory naming a town by its entrance bans it in every other town, `TWN-STUB-2`
/// lifted), the hall then refusing it there as forbidden and offering it in the named town to a
/// hero with the Grail; the Castle Gate (by its role `castle_gate`) of every town with one built
/// and forbidden as the map says; no guild showing Town Portal where the town or the scenario
/// bans it.
fn town_census(
    raw: &RawMap,
    setup: &GameSetup,
    game: &GameState,
    (rules, name): (&GameRuleset, &str),
    census: &mut TravelGrail,
) -> Result<(), String> {
    let size = raw.terrain.size;
    let part = rules.towns();
    let map = game.adventure().map();
    let town_portal = (original_spells(rules.core())
        .get(&usize::from(TOWN_PORTAL))
        .copied())
    .ok_or("no Town Portal among the core's spells")?;
    let scenario_bans = raw.banned_spells.get(usize::from(TOWN_PORTAL));
    let towns: Vec<_> = (raw.objects.iter())
        .filter_map(|object| {
            let template = template_of(raw, object)?;
            match &object.body {
                Body::Town(body) if TOWN_CLASSES.contains(&template.class) => {
                    Some((object, template, &**body))
                }
                _ => None,
            }
        })
        .collect();
    // The town a Grail victory names: the one whose entrance is the condition's tile.
    let named_tile = match raw.victory {
        h3_map::model::Victory::Special {
            goal: h3_map::model::VictoryGoal::BuildGrail { pos },
            ..
        } if pos.x != NO_OWNER => Some(pos),
        _ => None,
    };
    let named = named_tile.and_then(|tile| {
        towns.iter().position(|(object, template, _)| {
            object.pos.z == tile.z
                && (covered(object, template, size).iter()).any(|&(x, y, _, visited)| {
                    visited && (x, y) == (usize::from(tile.x), usize::from(tile.y))
                })
        })
    });
    if named_tile.is_some() != named.is_some() {
        return Err(format!(
            "the Grail victory's tile {named_tile:?} names no town"
        ));
    }
    if let Victory::Special {
        goal: Goal::Grail { town },
        ..
    } = setup.victory
    {
        let own = named.and_then(|n| u16::try_from(n).ok()).map(TownId::new);
        if town != own {
            return Err(format!(
                "the Grail victory imported for {town:?}, the census {own:?}"
            ));
        }
    }
    let mut infernos = 0;
    for (index, &(object, template, body)) in towns.iter().enumerate() {
        let id = TownId::new(u16::try_from(index).map_err(|_| "too many towns")?);
        let at = |e: String| format!("town {index}: {e}");
        let town = (game.towns().get(id)).ok_or_else(|| at("no record".to_owned()))?;
        let record = (part.town(town.faction())).ok_or_else(|| at("no faction".to_owned()))?;
        let anchor = Pos::new(
            u16::from(object.pos.x),
            u16::from(object.pos.y),
            object.pos.z,
        );
        let placed_at = (map.town_object(id))
            .and_then(|o| map.objects().get(o))
            .map(|o| o.anchor);
        if placed_at != Some(anchor) {
            return Err(at(format!("placed at {placed_at:?}, the map's {anchor:?}")));
        }
        let (built, forbidden) = match body.buildings {
            h3_map::model::Buildings::Custom { built, forbidden } => (built, forbidden),
            h3_map::model::Buildings::Standard { .. } => ([0; 6], [0; 6]),
        };
        let bit = |bits: &[u8; 6], slot: usize| {
            bits.get(slot / 8).is_some_and(|b| b >> (slot % 8) & 1 == 1)
        };
        let fixed = template.class == FIXED_TOWN;
        let faction = if fixed {
            (usize::try_from(template.subclass).ok())
                .and_then(|f| FACTION_NAMES.get(f).copied())
                .unwrap_or("an unknown faction")
        } else {
            "a random town"
        };
        // The Grail's building (survey §1, §8.2).
        let (grail_built, grail_forbidden) = (bit(&built, GRAIL_SLOT), bit(&forbidden, GRAIL_SLOT));
        for (what, n) in [
            (TG_GRAIL_BUILT, grail_built),
            (TG_GRAIL_FORBIDDEN, grail_forbidden),
        ] {
            census.add(what, usize::from(n), name);
            census.add(format!("{what}: {faction}"), usize::from(n), name);
        }
        let banned = named.is_some_and(|n| n != index);
        census.add(TG_BANNED, usize::from(banned), name);
        census.add(TG_NAMED, usize::from(named == Some(index)), name);
        let grail = role_building(record, |roles| roles.grail)
            .ok_or_else(|| at("no Grail's building".to_owned()))?;
        let engine = (
            town.built().contains(grail),
            town.forbidden().contains(grail),
        );
        if engine != (grail_built, grail_forbidden || banned) {
            return Err(at(format!(
                "the Grail's building built and forbidden {engine:?}, the census {:?}",
                (grail_built, grail_forbidden || banned)
            )));
        }
        if named.is_some() {
            let offer = h3_towns::check_build(town, part, grail, false, true);
            let refused = matches!(offer, Err(h3_towns::TownCommandError::Forbidden));
            let offered = matches!(offer, Ok(_) | Err(h3_towns::TownCommandError::Built));
            if (banned && !refused) || (!banned && !offered) {
                return Err(at(format!(
                    "the hall's Grail's building {offer:?}, banned {banned}"
                )));
            }
        }
        // The Infernos and their Castle Gate (survey §1, §3).
        let (gate_built, gate_forbidden) = (
            bit(&built, CASTLE_GATE_SLOT),
            bit(&forbidden, CASTLE_GATE_SLOT),
        );
        if fixed && template.subclass == INFERNO {
            infernos += 1;
            let owned = body.owner != NO_OWNER;
            census.add(TG_INFERNOS, 1, name);
            census.add(TG_INFERNOS_OWNED, usize::from(owned), name);
            census.add(TG_INFERNOS_NEUTRAL, usize::from(!owned), name);
            census.add(TG_GATES_BUILT, usize::from(gate_built), name);
            census.add(TG_GATES_FORBIDDEN, usize::from(gate_forbidden), name);
        }
        if !fixed {
            census.add(TG_RANDOM_TOWNS, 1, name);
            let inferno = town.faction().index() == INFERNO as usize;
            census.add(TG_RANDOM_INFERNOS, usize::from(inferno), name);
        }
        if let Some(gate) = role_building(record, |roles| roles.castle_gate) {
            let engine = (town.built().contains(gate), town.forbidden().contains(gate));
            if engine != (gate_built, gate_forbidden) {
                return Err(at(format!(
                    "the Castle Gate built and forbidden {engine:?}, the census {:?}",
                    (gate_built, gate_forbidden)
                )));
            }
        }
        // Town Portal in the guild (survey §1).
        let banned_portal = body.banned_spells.get(usize::from(TOWN_PORTAL));
        let required =
            (body.required_spells.as_ref()).is_some_and(|bits| bits.get(usize::from(TOWN_PORTAL)));
        census.add(TG_TP_TOWNS_BANNED, usize::from(banned_portal), name);
        census.add(TG_TP_TOWNS_REQUIRED, usize::from(required), name);
        let shows = town.guild().all().any(|spell| spell == Some(town_portal));
        if shows && (banned_portal || scenario_bans) {
            return Err(at(
                "its guild shows Town Portal, which the map bans".to_owned()
            ));
        }
        census.add(TG_TP_GUILDS, usize::from(shows), name);
    }
    if infernos > 0 {
        census.add(TG_INFERNO_MAPS[infernos.min(3) - 1], 1, name);
    }
    Ok(())
}

/// E09 T84: what gives the Grail and Town Portal (survey §1; HER-ART-004, TWN-GRB-001,
/// TWN-TPT-001): the heroes placed carrying the Grail (any hero body: a hero, a random hero, a
/// prisoner) or knowing Town Portal, the customised hero types doing either, the scrolls,
/// Pandora's boxes, events, seers and shrines of Town Portal, any other source of the Grail
/// (an artifact object, a seer, an event, a Pandora's box, an acquire-the-Grail goal), the maps
/// banning Town Portal and the transport victories (goal 10). Checked: the game's store holds as
/// many heroes carrying the Grail at the start as the map places (`h3_heroes::grail_place`), the
/// setup's scenario bans hold Town Portal exactly where the map bans it, and a transport victory
/// imports as one.
fn source_census(
    raw: &RawMap,
    setup: &GameSetup,
    game: &GameState,
    (rules, name): (&GameRuleset, &str),
    census: &mut TravelGrail,
) -> Result<(), String> {
    let carries = |artifacts: &Option<Artifacts>| {
        (artifacts.as_ref()).is_some_and(|a| {
            (a.worn.iter().chain(&a.backpack)).any(|&artifact| artifact == Some(GRAIL_ID))
        })
    };
    let knows = |spells: &Option<Bits>| {
        (spells.as_ref()).is_some_and(|bits| bits.get(usize::from(TOWN_PORTAL)))
    };
    let gives = |rewards: &h3_map::model::Rewards| {
        (
            rewards.spells.contains(&TOWN_PORTAL),
            rewards.artifacts.contains(&GRAIL_ID),
        )
    };
    let mut carriers = 0;
    for object in &raw.objects {
        let (portal, grail) = match &object.body {
            Body::Hero(hero) => {
                let grail = carries(&hero.artifacts);
                carriers += usize::from(grail);
                census.add(TG_GRAIL_HEROES, usize::from(grail), name);
                let portal = knows(&hero.spells) || hero.spell == Some(TOWN_PORTAL);
                census.add(TG_TP_HEROES, usize::from(portal), name);
                continue;
            }
            Body::Scroll { spell, .. } => {
                census.add(
                    TG_TP_SCROLLS,
                    usize::from(*spell == u32::from(TOWN_PORTAL)),
                    name,
                );
                continue;
            }
            Body::Shrine { spell } => {
                census.add(
                    TG_TP_SHRINES,
                    usize::from(*spell == u32::from(TOWN_PORTAL)),
                    name,
                );
                continue;
            }
            Body::Pandora { rewards, .. } => (TG_TP_PANDORAS, gives(rewards)),
            Body::Event(event) => (TG_TP_EVENTS, gives(&event.rewards)),
            Body::SeerHut(Some(task)) => (
                TG_TP_SEERS,
                (
                    task.reward == h3_map::model::Reward::Spell(TOWN_PORTAL),
                    task.reward == h3_map::model::Reward::Artifact(GRAIL_ID),
                ),
            ),
            Body::Artifact(_) => {
                let grail = (template_of(raw, object))
                    .is_some_and(|t| t.class == 5 && t.subclass == u32::from(GRAIL_ID));
                ("", (false, grail))
            }
            _ => continue,
        };
        let (what, (spell, artifact)) = (portal, grail);
        if !what.is_empty() {
            census.add(what, usize::from(spell), name);
        }
        census.add(TG_GRAIL_ELSEWHERE, usize::from(artifact), name);
    }
    for hero in &raw.custom_heroes {
        census.add(TG_GRAIL_CUSTOM, usize::from(carries(&hero.artifacts)), name);
        census.add(TG_TP_CUSTOM, usize::from(knows(&hero.spells)), name);
    }
    let goal = match raw.victory {
        h3_map::model::Victory::Special { goal, .. } => Some(goal),
        h3_map::model::Victory::Standard => None,
    };
    let acquire = matches!(
        goal,
        Some(h3_map::model::VictoryGoal::AcquireArtifact { artifact: GRAIL_ID })
    );
    census.add(TG_GRAIL_ELSEWHERE, usize::from(acquire), name);
    let transport = matches!(
        goal,
        Some(h3_map::model::VictoryGoal::TransportArtifact { .. })
    );
    census.add(TG_TRANSPORT, usize::from(transport), name);
    let imported = matches!(
        setup.victory,
        Victory::Special {
            goal: Goal::Transport { .. },
            ..
        }
    );
    if transport != imported {
        return Err(format!(
            "a transport victory {transport}, imported as one {imported}"
        ));
    }
    // The scenario's ban (SoD's header).
    let town_portal = (original_spells(rules.core())
        .get(&usize::from(TOWN_PORTAL))
        .copied())
    .ok_or("no Town Portal among the core's spells")?;
    let banned = raw.banned_spells.get(usize::from(TOWN_PORTAL));
    census.add(TG_TP_MAPS, usize::from(banned), name);
    census.add(
        format!("{TG_TP_MAPS}: {}", edition(raw)),
        usize::from(banned),
        name,
    );
    if setup.banned_spells.contains(&town_portal) != banned {
        return Err(format!(
            "Town Portal banned by the map {banned}, not by the setup"
        ));
    }
    // The game's heroes at the start.
    let core = rules.core();
    let with_grail = (game.heroes().iter())
        .filter(|hero| h3_heroes::grail_place(hero, core).is_some())
        .count();
    census.add(TG_GRAIL_HEROES_BUILT, with_grail, name);
    if with_grail != carriers {
        return Err(format!(
            "{with_grail} heroes carry the Grail at the start, the map places {carriers}"
        ));
    }
    let knowing = (game.heroes().iter())
        .filter(|hero| hero.spells.contains(&town_portal))
        .count();
    census.add(TG_TP_KNOWN, knowing, name);
    Ok(())
}

/// E09 T84: increment 8's census printed and checked against the survey's
/// ([`SURVEY_TRAVEL_GRAIL`], [`SURVEY_TRAVEL_SOURCES`], [`SURVEY_TRAVEL_GRAIL_MAPS`],
/// [`SURVEY_GRAIL_CANDIDATES`]); the number of differences.
fn travel_grail_differences(census: &TravelGrail) -> usize {
    println!("  increment 8's travel and Grail (seed {SEED}), checked:");
    let maps = |what: &str| census.1.get(what).map_or(0, BTreeSet::len);
    for (what, n) in &census.0 {
        println!("    {what}: {n} ({} maps)", maps(what));
    }
    for (what, (n, map)) in &census.2 {
        println!("    {what}: {n} ({map})");
    }
    let mut differences = 0;
    for (what, expected, on) in SURVEY_TRAVEL_GRAIL.into_iter().chain(SURVEY_TRAVEL_SOURCES) {
        let found = census.0.get(what).copied().unwrap_or(0);
        if found != expected || on.is_some_and(|on| on != maps(what)) {
            let survey = on.map_or_else(String::new, |on| format!(" on {on} maps"));
            println!(
                "h3-map: the census's {what} ({found} on {} maps) is not the survey's \
                 ({expected}{survey})",
                maps(what)
            );
            differences += 1;
        }
    }
    for (what, expected) in SURVEY_TRAVEL_GRAIL_MAPS {
        let found: Vec<&str> = (census.1.get(what).into_iter().flatten())
            .map(String::as_str)
            .collect();
        if found != expected {
            println!("h3-map: the census's {what} on {found:?}, the survey's {expected:?}");
            differences += 1;
        }
    }
    for (what, expected, on) in SURVEY_GRAIL_CANDIDATES {
        let found = census.2.get(what);
        let same =
            found.is_some_and(|(n, map)| *n == expected && on.is_none_or(|on| on == map.as_str()));
        if !same {
            println!("h3-map: the census's {what} {found:?}, the survey's {expected} ({on:?})");
            differences += 1;
        }
    }
    differences
}

/// How many Prisons the static layer holds (E08 T141a).
fn static_map_prisons(rules: &GameRuleset, map: &MapSetup) -> usize {
    map.objects
        .iter()
        .filter_map(|o| o.object_type)
        .filter_map(|t| rules.adventure().object_type(t))
        .filter(|t| matches!(t.kind, ObjectKind::Prison))
        .count()
}

/// `n` prisoners for the static layer's check (E08 T141a): the first `n` hero types in order,
/// each with its starting army.
fn static_prisoners(rules: &GameRuleset, n: usize) -> Vec<GamePrisonerSetup> {
    (0..n)
        .filter_map(HeroTypeId::from_index)
        .filter(|&t| rules.core().hero_type(t).is_some())
        .map(GamePrisonerSetup::of_type)
        .collect()
}
