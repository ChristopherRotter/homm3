//! Object types (ADR-0016 point 4, E08 T12a): what the import maps the original's classes to. A
//! type names its kind, a closed enum with typed parameters, and two visit properties; the packs
//! define the types (`adventure.toml`, `[[object_type]]`) and this module compiles them into the
//! ruleset part. The rules that read a kind come with the tasks that build them (pickups T13, the
//! Cartographer T14, the observatories, tents and guards T15a, the gates T15b); the setup draws
//! random contents (T12b). Since T20a2a the wandering monsters and the special grounds, which no
//! visit reads yet.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use core::num::NonZeroU32;

use h3_content::{
    ArtifactClass, ArtifactTypeId, ContentKey, CreatureFlag, CreatureTypeId, FactionId, ResourceId,
    Ruleset, SkillId, TerrainId,
};
use h3_kernel::{CanonicalHash, Handle, StateHasher};

use super::banks::{Bank, BankDef, check_bank, compile_bank};
use super::rewards::{
    Chest, ChestDef, Find, FindDef, Gift, GiftDef, Pyramid, PyramidDef, Resources, check_pyramid,
    compile_artifact_classes, compile_chest, compile_find, compile_gift, compile_pyramid,
    compile_resources, hash_classes, hash_resources,
};
use super::trades::{
    Altar, AltarDef, HillFort, Market, WarMachineFactory, WarMachineFactoryDef, compile_altar,
    compile_factory, compile_hill_fort, compile_market,
};
use super::{
    AdventureCompileError, DWELLING_LEVELS, DwellingParams, RandomDwellingDef, check_namespace,
    insert_unique,
};
use crate::setup::TileMask;

/// The most creatures a dwelling offers (E08 T93a, increment 10's design note §1): the original's
/// four (the Elemental Conflux's Air, Fire, Earth and Water; the Golem Factory's four golems).
pub(crate) const MAX_DWELLING_CREATURES: usize = 4;

/// The key colours of Keymaster's tents, border guards and border gates (survey `E08-objects.md`
/// §6: eight tents' colours, VCMI 1.7.5 `config/objects/moddables.json`); a key is one of them.
pub const KEY_COLOURS: u8 = 8;

/// The days a bonus names its morale and luck for (E08 T113a, increment 12's design note §2): the
/// original's week (`date` +0x1F63E, 1 to 7); a part's week has no more.
pub const BONUS_DAYS: usize = 7;

/// The largest amount of a pickup before its type's multiplier: a map's fixed amount and a random
/// amount's bounds. The original keeps a pile's amount in the low 19 bits of its tile's word (the
/// setup tests `& 0x7FFFF`, 0x4C1AE4; survey `E08-objects.md` §1); the shipped maps' largest is
/// 1 000.
pub const MAX_PICKUP_AMOUNT: u32 = 0x7_FFFF;

/// The largest single gain or price: a treasury's cap, 2³¹ − 1 (ADR-0017 point 1). A pickup's
/// largest amount times its multiplier stays within it.
pub const MAX_GAIN: u32 = 0x7FFF_FFFF;

/// How a hero visits an object's visitable tile (ADR-0016 point 4, ADV-OBJ-002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visit {
    /// A step onto the visitable tile enters it, visits the object and ends the move.
    Enter,
    /// A step toward the visitable tile visits the object from the tile the hero stands on.
    Neighbour,
}

/// What a pickup holds, as its type draws it when the game is built (ADR-0016 point 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pickup {
    /// One resource: the map's amount, or one drawn between the bounds, times the multiplier (a
    /// resource pile, ADV-PIK-001).
    Resource {
        /// The resource.
        resource: ResourceId,
        /// The bounds of a drawn amount, inclusive.
        amount: [u32; 2],
        /// What an amount is multiplied by (gold counts in hundreds).
        multiplier: NonZeroU32,
    },
    /// Becomes one of these types, each a [`Pickup::Resource`], with equal chances; the map's
    /// amount carries over (a random resource, ADV-PIK-002).
    OneOf(Vec<ObjectTypeId>),
    /// An amount drawn between the bounds, then one of the resources: that many of it, and the
    /// amount times the multiplier of the paired resource (a campfire, ADV-PIK-003).
    Paired {
        /// The bounds of the amount, inclusive.
        amount: [u32; 2],
        /// The resources one is drawn from, with equal chances.
        resources: Vec<ResourceId>,
        /// The resource given beside it.
        paired: ResourceId,
        /// What the amount is multiplied by for the paired resource.
        multiplier: NonZeroU32,
    },
}

/// An object type's behaviour: a closed set of kinds with typed parameters (ADR-0016 point 4),
/// growing by variants with their rules. A class without a type is a blocker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectKind {
    /// Resources gained, then the object leaves the map.
    Pickup(Pickup),
    /// Reveals every tile of these terrains on every level for a price, once per player and type
    /// (a Cartographer, ADV-VIS-001).
    RevealTerrain {
        /// The terrains, in the core's order.
        terrains: Vec<TerrainId>,
        /// The price, by resource in the core's order; each amount at least 1.
        price: Vec<(ResourceId, u32)>,
    },
    /// Reveals the tiles within the radius of the visited tile, every visit (the Redwood
    /// Observatory, the Pillar of Fire; ADV-VIS-002).
    RevealArea {
        /// The radius.
        radius: u8,
    },
    /// Gives its visitor's owner the key of its colour (ADV-VIS-003).
    KeyTent {
        /// The key colour, below [`KEY_COLOURS`].
        key: u8,
    },
    /// Leaves the map for everyone when a holder of its key accepts to pass (ADV-VIS-004).
    KeyGuard {
        /// The key colour, below [`KEY_COLOURS`].
        key: u8,
    },
    /// Lets the heroes of its key's holders pass (ADV-VIS-005).
    KeyGate {
        /// The key colour, below [`KEY_COLOURS`].
        key: u8,
    },
    /// A wandering monster (ADV-MON-001, E08 T20a2a): its creature the map's or, with levels,
    /// drawn when the game is built among the creatures of those levels (ADV-MON-003). Its visit
    /// is its answer to the hero (ADV-MON-007, E08 T20b1).
    Monster {
        /// The creature levels, inclusive, a random monster's creature is drawn from; none for
        /// a monster whose creature the map names.
        levels: Option<[u8; 2]>,
    },
    /// A special ground (ADV-GRD-001, E08 T20a2a): a battle on a tile it lies on is fought on
    /// this battlefield; never visited.
    Ground {
        /// The battlefield (a battle part's key, checked when the game bundles the parts).
        battlefield: ContentKey,
        /// Whether a step from a tile it lies on, as the tile's top ground, costs no army the
        /// native price (Cursed Ground, ADV-MOV-004, E08 T40).
        no_native: bool,
    },
    /// A treasure chest (ADV-PIK-005, E08 T61a): gold or an artifact, drawn when the game is
    /// built.
    Chest(Chest),
    /// An artifact as a pickup (ADV-PIK-006, ADV-PIK-007, E08 T61a): the map's artifact, or one
    /// drawn among these classes when the game is built (a random artifact, ADV-OBJ-006).
    Artifact {
        /// The classes of a random artifact; none for a placed one, whose artifact the map names.
        classes: Option<Vec<ArtifactClass>>,
    },
    /// A Spell Scroll as a pickup, its spell the map's (ADV-PIK-008, E08 T61a).
    Scroll,
    /// A once-per-hero gift (ADV-TCH-001 to -003, E08 T61a).
    Gift(Gift),
    /// A Shrine (ADV-TCH-004, E08 T61a): a spell of this level, the map's or drawn.
    Shrine {
        /// The spell's level.
        level: u8,
    },
    /// A Witch Hut (ADV-TCH-005, E08 T61a): a skill drawn among the map's mask; an RoE map has
    /// none, and its huts draw among these skills by the profile (A-21, `ADV-QUIRK-21`).
    WitchHut {
        /// The skills under `faithful`: the original's fixed mask 0xEFBF (14 skills).
        roe: Vec<SkillId>,
        /// The skills under `strict-fixed`: every skill but Leadership and Necromancy.
        roe_fixed: Vec<SkillId>,
    },
    /// A Scholar (ADV-TCH-006, E08 T61a): its gift the map's or drawn.
    Scholar,
    /// A University (ADV-TCH-007, E08 T61a): skills drawn when the game is built, each sold at
    /// the price.
    University {
        /// How many skills it offers.
        offers: u8,
        /// The price of each.
        price: Resources,
    },
    /// A find, emptied by its first visit (ADV-PIK-009 to -012, E08 T61a).
    Find(Find),
    /// Pandora's Box (ADV-PIK-013, E08 T61a): the map's reward record behind a question.
    PandoraBox,
    /// An event (ADV-OBJ-007, E08 T61a): the map's reward record, fired by a step onto its tile;
    /// never visited through [`ObjectKind::effect`] (increment 7's design note §12).
    Event,
    /// The Pyramid (ADV-TCH-008, E08 T61a).
    Pyramid(Pyramid),
    /// A message (E08 T72, increment 8's design note §5: the Ocean Bottle, ADV-PIK-017): its visit
    /// tells the visitor's owner which object's message it read (the map's text is the client's;
    /// E08 T74a).
    Message {
        /// It leaves the map at its visit (the Ocean Bottle; the Sign, a later increment's, stays).
        leaves: bool,
    },
    /// A ground of the sea (E08 T72, increment 8's design note §5: Favorable Winds): lies on its
    /// picture's tiles, never visited, no battlefield; a boat's step from a tile it tops costs the
    /// part's `sea_ground` share of its price (ADV-SEA-004, T73).
    SeaGround,
    /// A hole (E08 T72, increment 8's design note §5): lies on its picture's tiles, never visited,
    /// blocks nothing; no landing onto a tile it lies on (ADV-SEA-003, T73).
    Hole,
    /// A mine (E08 T83a, increment 9's design note §5; ADV-OWN-001, ADV-MIN-002): ownable,
    /// entered; its owner gains `daily` of `resource` a day (GAM-RES-003). Its visit since E08
    /// T84a ([`Effect::Mine`]).
    Mine {
        /// The resource it produces.
        resource: ResourceId,
        /// Its amount a day.
        daily: u32,
        /// The terrain a battle on its entrance is fought on, whatever lies under it (the
        /// subterranean for the original's crystal and gold mines, GAM-BAT-001); none: the tile's.
        battle_terrain: Option<TerrainId>,
    },
    /// An abandoned mine (E08 T83a; ADV-MIN-003): a mine whose resource is drawn when the game is
    /// built among the map's set, guarded by `count` of `guards`, drawn then too; its daily amount
    /// the drawn resource's [`ObjectKind::Mine`]'s (the part holds exactly one for each resource,
    /// [`super::AdventureRuleset::mine_daily`]).
    AbandonedMine {
        /// The guards' creature (the original's Troglodytes).
        guards: CreatureTypeId,
        /// The bounds of the guards' count, inclusive (100 to 200).
        count: [u32; 2],
        /// As a mine's.
        battle_terrain: Option<TerrainId>,
    },
    /// A Lighthouse (E08 T83a; ADV-OWN-005): ownable, entered; each one a player owns adds its
    /// points to the day's sea points of that player's heroes (HER-ADV-009).
    Lighthouse {
        /// The sea points it adds (500).
        sea_points: u32,
    },
    /// A Shipyard (E08 T83a; ADV-SHY-001 to -003): ownable, entered; it builds a boat of its type
    /// for the price on its boat tile, the first of its offsets from the entrance that is free
    /// water when the game is built.
    Shipyard {
        /// The boat's price, by resource in the core's order.
        price: Resources,
        /// The built boat's type (a boat's kind, appearance only: [`crate::BoatSetup::kind`]).
        boat_type: u8,
        /// The (column, row) offsets from the entrance, tried in order, on its level.
        offsets: Vec<(i8, i8)>,
    },
    /// A Windmill (E08 T83a; ADV-WEK-001): a weekly object; each week one of its resources and an
    /// amount between the bounds, both drawn.
    Windmill {
        /// The resources one is drawn from, in the core's order.
        resources: Vec<ResourceId>,
        /// The bounds of the drawn amount, inclusive.
        amount: [u32; 2],
    },
    /// A Water Wheel (E08 T83a; ADV-WEK-002): a weekly object; `first` of its resource in the
    /// first week, `later` in every later one.
    WaterWheel {
        /// Its resource (the original's gold).
        resource: ResourceId,
        /// The first week's amount (500).
        first: u32,
        /// A later week's amount (1 000).
        later: u32,
    },
    /// A Mystical Garden (E08 T83a; ADV-WEK-003): a weekly object; each week one of its gifts,
    /// drawn with equal chances.
    Garden {
        /// The gifts (5 gems, 500 gold), in the pack's order.
        gifts: Vec<(ResourceId, u32)>,
    },
    /// A dwelling (E08 T93a, increment 10's design note §1; ADV-DWL-001, ADR-0016 point 1, the
    /// original's classes 17 and 20): ownable, entered; its owner's heroes recruit its creatures
    /// (T95). Its footprint is the template a random dwelling that becomes it takes (§5); a
    /// placed dwelling keeps the map's.
    Dwelling {
        /// Its creatures, one to four, distinct, none a war machine, in the pack's order (the
        /// original's record order: the dialog's and the guards' slot order).
        creatures: Vec<CreatureTypeId>,
        /// Its template's impassable cells (the entrance among them), as the import makes a
        /// map's template's (`h3-map`'s `footprint`).
        blocked: TileMask,
        /// Its template's entrances, at least one.
        visitable: TileMask,
        /// Its full guards, derived when the part compiles (§2): for each of its creatures of the
        /// parameters' `guard_level` or more, in creature order, a stack of `guard_factor` times
        /// its growth (a Dragon Cliffs 3 Green Dragons; every level-1 to -4 dwelling none).
        guards: Vec<(CreatureTypeId, u32)>,
        /// The run of bottom-row cells from the anchor leftwards that are neither blocked nor
        /// visitable, stopping at the first that is (§2; the original's 0x502CD0 to 0x502D44: of
        /// the 82 only the Angel Portal's is 1).
        shift: u8,
    },
    /// A random dwelling (E08 T93a, increment 10's design note §1; ADV-DWL-005, the original's
    /// 216 to 218): ownable, entered; it becomes the dwelling of its level in its faction's table
    /// ([`super::AdventureRuleset::random_dwelling`]), level and faction as the map says (§5).
    RandomDwelling,
    /// A Refugee Camp (E08 T93a, increment 10's design note §1; ADV-RFG-001, the original's 78):
    /// entered, owned by nobody; its creature is drawn among the random monsters of its levels
    /// (ADV-MON-003's set), its count that creature's growth.
    RefugeeCamp {
        /// The levels, inclusive, `1 <= low <= high <= DWELLING_LEVELS`.
        levels: [u8; 2],
    },
    /// A town (E09 T8a1, the town epic's design note §8; ADR-0016's amendment point 4, the
    /// original's classes 77 and 98): ownable, entered; its faction, buildings and the rest of its
    /// record are the town context's (`h3-towns`), its garrison the army on its object
    /// ([`crate::AdventureState::town_garrison`]), its place among the static map's towns its
    /// `TownId` ([`crate::StaticMap::town_id`]). Its step since E09 T8a2 ([`Effect::Town`]): an
    /// ally's town entered, another player's or a neutral one captured when undefended
    /// (TWN-VIS-001); since E09 T8b2a besieged from the tile before when its garrison defends it,
    /// since T8b2b when a visitor of another team does (TWN-SIE-001, TWN-SIE-002). Since E09 T18a
    /// its spot, a Shipyard's boat tile for the town (TWN-SET-011; [`crate::StaticMap::town_boat_spot`]):
    /// the first of `boat_offsets` that is free water when the game is built (ADV-SHY-001's
    /// step), without which its record's Shipyard is forbidden.
    Town {
        /// The (column, row) offsets from the entrance, tried in order, on its level (the
        /// original's two, `town_buildings_setup` 0x5C08C0); none: the town never has a spot.
        boat_offsets: Vec<(i8, i8)>,
    },
    /// A monolith (E08 T103a, increment 11's design note §1; ADV-TEL-001, the original's classes
    /// 43 to 45 by subclass): entered, a teleporter. Its exits are its channel's monoliths of the
    /// way it leads to, when the game is built (ADV-TEL-002, T104): an entrance's the channel's
    /// exits, a two-way monolith's the channel's other two-way ones, an exit's none (it leads
    /// nowhere). A one-way and a two-way channel of one number are distinct.
    Monolith {
        /// Its channel's number (the original's subclass, its picture's colour).
        channel: u8,
        /// Its way.
        way: MonolithWay,
    },
    /// A Subterranean Gate (E08 T103a, increment 11's design note §1; ADV-TEL-001, the original's
    /// class 103): entered, a teleporter; its exit is the gate it is paired with when the game is
    /// built (ADV-TEL-002, T104). Not the border gate ([`Self::KeyGate`]).
    SubterraneanGate,
    /// A Whirlpool (E08 T103a, increment 11's design note §1; ADV-TEL-001, the original's class
    /// 111): entered by a boat, a teleporter; its exits are the other Whirlpools' tiles (ADV-TEL-002,
    /// T104), and before the jump an unprotected visitor's weakest stack keeps its count divided
    /// by the divisor (ADV-TEL-006, its visit since T105a2).
    Whirlpool {
        /// What the weakest stack's count is divided by, rounded down, a lone stack keeping at
        /// least one (the original's 2); at least 2.
        divisor: u32,
    },
    /// A garrison (E08 T113a, increment 12's design note §1; ADV-GAR-001, the original's classes
    /// 33 and 219 by subclass): ownable, entered; its army, its removable flag and its owner the
    /// map's. Its visit: the battle and the capture since E08 T114a1 (ADV-GAR-002), the exchange
    /// since T114a2 (ADV-GAR-003).
    Garrison {
        /// Whether a battle on its entrance is fought without magic (the original's subclass 1;
        /// ADV-GAR-005).
        anti_magic: bool,
    },
    /// A bonus visitable of the ten whose gain is a battle bonus and movement (E08 T113a,
    /// increment 12's design note §2; ADV-BON-001: the Buoy, the Swan Pond, the Faerie Ring, the
    /// Fountain of Youth, the Idol of Fortune, the Mermaids, the Oasis, the Rally Flag, the Temple,
    /// the Watering Hole): once until the hero's next battle, under its mark, the day's morale and
    /// luck, then its movement. Its visit: ADV-BON-002, -004 (E08 T115b).
    Bonus {
        /// The battle bonus's once-mark (part C §12.2: the original's bit order from 2; any
        /// number, kinds of one mark sharing it).
        mark: u8,
        /// The morale and the luck it gives, by the day of the week from 1 (the original's date
        /// +0x1F63E), each pair (morale, luck).
        days: [(i8, i8); BONUS_DAYS],
        /// The movement added to the points left and to the day's maximum (0 none).
        points: u32,
        /// Whether the points left are set to 0, the maximum kept (the Swan Pond); never with
        /// `points`.
        drain: bool,
    },
    /// A Fountain of Fortune (E08 T113a, increment 12's design note §2; ADV-BON-001, the
    /// original's class 30): once until the hero's next battle, under its mark, the luck of the
    /// fountain's value, drawn among `values` with equal chances when the game is built and at
    /// each week's start (ADV-BON-003, T115b).
    FountainOfFortune {
        /// The once-mark.
        mark: u8,
        /// The values a draw picks among, in the pack's order: at least one, distinct, none 0.
        values: Vec<i8>,
    },
    /// A Magic Well (E08 T113a, increment 12's design note §2; ADV-BON-001, the original's class
    /// 49): the spell points to the hero's maximum, once a day per hero for every Well of its
    /// type: its day mark is the type (part C §12.4; ADV-BON-006, T115b).
    MagicWell,
    /// A Magic Spring (E08 T113a, increment 12's design note §2; ADV-BON-001, the original's class
    /// 48): the spell points to twice the hero's maximum, per entrance, each entrance refilled once
    /// a week (D-62; ADV-BON-007, T115b).
    MagicSpring,
    /// The Stables (E08 T113a, increment 12's design note §2; ADV-BON-001, the original's class
    /// 94): at a week's first visit `points` to the points left and the day's maximum and to every
    /// day's land points until the week ends (its week mark is the type, part C §12.4); at every
    /// visit every slot of `from` made `to` when the army holds `from` (D-63; ADV-BON-005, T115b).
    Stables {
        /// The movement of the week's first visit and of each day's land points until the week
        /// ends; at least 1.
        points: u32,
        /// The creature upgraded (the original's Cavaliers).
        from: CreatureTypeId,
        /// What it becomes (the original's Champions), not `from`.
        to: CreatureTypeId,
    },
    /// The Sirens (E08 T113a, increment 12's design note §2, §9; ADV-BON-001, the original's
    /// class 92): under its mark, each stack above one creature keeps `keep` of its count, the
    /// lost hit points the visitor's experience (ADV-BON-008, T115b).
    Sirens {
        /// The once-mark; it gives no battle bonus.
        mark: u8,
        /// The part of a stack's count kept, as (numerator, denominator): the denominator from 1,
        /// the numerator at most it (the original's 0.7 as 7 / 10, design note §9).
        keep: (u32, u32),
    },
    /// A creature bank (E08 T123a, increment 13's design note §1; ADV-BNK-001, the original's
    /// class 16 by subclass 0 to 6, the Shipwreck 85, the Derelict Ship 24, the Crypt 84 and
    /// Dragon Utopia 25): its question, its levels, a looted search's bonus, the deck and the
    /// coast. Drawn when the game is built since T124b1 (ADV-BNK-002); visited, fought and
    /// rewarded from T124b2 (ADV-BNK-003 to -005).
    Bank(Bank),
    /// The adventure map's Tavern (ADV-VIS-007; E09 T39a, the town epic's design note §66; the
    /// original's class 95): visited from a neighbour, no owner, no mark, no parameter, no draw;
    /// its visit opens the tavern decision for the visitor's owner (GAM-DEC-010), whose hire
    /// places the hero on its visitable tile.
    Tavern,
    /// The Den of Thieves (ADV-VIS-008; E09 T39a, the town epic's design note §74; the original's
    /// class 97): entered, no owner, no mark, no parameter, no draw; every visit the same, the
    /// Thieves' Guild at everything for the visitor's owner (E09 T39b2: the outcome's
    /// `thieves_guild`, which the game tells as `ThievesGuildSeen`).
    DenOfThieves,
    /// A market (E08 T132a2, increment 14's design note §1; ADV-MKT-001, the original's Trading
    /// Posts 99 and 221, Freelancer's Guild 213 and Black Market 7): entered, its screens, its
    /// count of Marketplaces and a Black Market's stock classes; its rates the part's
    /// `[params.market]` (ADV-MKT-002). Drawn and visited from T133.
    Market(Market),
    /// An Altar of Sacrifice (E08 T132a2, increment 14's design note §3; ADV-ALT-001 to -003,
    /// the original's class 2): entered, its values; the factions' screens are the part's
    /// ([`super::AdventureRuleset::altar_screens`]). Visited from T134a.
    Altar(Altar),
    /// A Hill Fort (E08 T132a2, increment 14's design note §4; ADV-HFT-001, -002, the original's
    /// class 35): entered, its gold percents by level. Visited from T134b1.
    HillFort(HillFort),
    /// A War Machine Factory (E08 T132a2, increment 14's design note §5; ADV-WMF-001, the
    /// original's class 106): entered, its machines. Visited from T134b2 (its hire question and
    /// dialog).
    WarMachineFactory(WarMachineFactory),
    /// A Prison (ADV-PRI-001 to -003; E08 T141a, increment 15's design note §1; the original's
    /// class 62): visited from a neighbour, every time, by every player; no parameter. The
    /// object holds its prisoner's `HeroId`, drawn when the game is built
    /// ([`crate::Resolved::Prisoner`]); its visit names the prisoner and the game decides
    /// ([`crate::AdventureOutcome::prison`]).
    Prison,
    /// An object entered and never visited (ADV-OBJ-008; E08 T141a, increment 15's design note
    /// §2; the Market of Time, the original's class 50): a step onto its entrance ends the move
    /// there at the step's price, as every entrance's, and nothing happens: no mark, no event.
    /// Since E34 M2 T2c3c also visited from a neighbour (HotA's objects whose visits are not built).
    Empty,
    /// An Obelisk (TWN-OBL-001; E09 T77b, the town epic's design note §142, §146; the original's
    /// class 57): entered (on neither of the original's class lists), owned by nobody, no
    /// parameter (the cap is the parameters' `obelisks`). The static map numbers the first
    /// `obelisks` by their entrances at the new game; a visit marks the visitor's team
    /// (`Effect::Obelisk`, E09 T80a).
    Obelisk,
    /// A Sanctuary (ADV-OBJ-010, ADV-OBJ-011; E12 T8a, E12's increment 1 design note §2 to §4;
    /// the original's class 80): entered, not visited from above, owned by nobody, no parameter.
    /// Every visit tells its visitor's owner its message (`Effect::Sanctuary`); a hero standing on
    /// its entrance is met by no hero of another owner (`AdventureState::refuge`).
    Sanctuary,
    /// A Seer's Hut (ADV-QST-001; E12 T14a, E12's increment 2 design note §18; the original's
    /// class 83): entered, not visited from above, owned by nobody, no parameter. The object holds
    /// its quest and its reward ([`crate::Holds::Quest`]), the state what the quest stands at;
    /// it never leaves the map. Its visit since E12 T15a ([`Effect::Quest`], ADV-QST-004).
    SeerHut,
    /// A Quest Guard (ADV-QST-001; E12 T14a, E12's increment 2 design note §18; the original's
    /// class 215): visited from a neighbouring tile and from above, owned by nobody, no
    /// parameter; it blocks as a border guard until its quest is completed. The object holds its
    /// quest ([`crate::Holds::Quest`], never a reward). Its visit since E12 T15b
    /// ([`Effect::Quest`], ADV-QST-004): its completion takes it off the map for everyone, its
    /// passage (ADV-QST-007).
    QuestGuard,
    /// An Eye of the Magi (ADV-INF-012; E12 T24a, E12's increment 3 design note §36; the
    /// original's class 27): entered, not visited from above, owned by nobody, no parameter. Its
    /// own kind and not a message's, because rules read it beyond its visit: the Hut of the Magi's
    /// targets (§38) and the computer's value (§41). Its visit since E12 T24b (ADV-INF-001): its
    /// message read by the visitor's owner, as the Sign's ([`Effect::Message`]).
    EyeOfTheMagi,
    /// A Hut of the Magi (ADV-INF-012; E12 T24a, §36; the original's class 37): entered, not
    /// visited from above, owned by nobody. Its visit since E12 T24b (ADV-INF-002,
    /// [`Effect::RevealEyes`]) reveals the tiles within `radius` of every Eye of the Magi for the
    /// visitor's team.
    HutOfTheMagi {
        /// The radius around each Eye, at least 1 (the original's 10, the argument at 0x4A933B).
        radius: u8,
    },
    /// A Cover of Darkness (ADV-INF-012; E12 T24a, §36; the original's class 15): entered, not
    /// visited from above, owned by nobody. Its visit since E12 T25 (ADV-INF-003,
    /// [`Effect::Hide`]) hides the tiles within `radius` of it from every other team. Not the town
    /// part's Necropolis `cover` (TWN-HBL-001): its own data.
    CoverOfDarkness {
        /// The radius, at least 1 (the original's 20, the argument at 0x4A1570).
        radius: u8,
    },
}

/// How long a hero holds a timed mark (E08 T115a; increment 12's design note §12.4): the
/// adventure's day step drops the day's, its week step the week's (ADV-BON-005, -006).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkLifetime {
    /// Until the next day's start (the Magic Well's).
    Day,
    /// Until the next week's start (the Stables').
    Week,
}

/// A monolith's way (E08 T103a, increment 11's design note §1; ADV-TEL-001): which of the
/// original's three classes it is, so which monoliths of its channel are its exits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonolithWay {
    /// A one-way entrance (class 43): its exits are its channel's [`Self::Exit`] monoliths.
    Entrance,
    /// A one-way exit (class 44): it leads nowhere.
    Exit,
    /// A two-way monolith (class 45): its exits are its channel's other two-way monoliths.
    TwoWay,
}

/// What a visit of an object does, for the kinds whose visit is built ([`ObjectKind::effect`]):
/// the kind's parameters a visit reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Effect<'k> {
    /// Its contents gained, then it leaves the map (a pickup, ADV-PIK-001 to ADV-PIK-003).
    Pickup,
    /// An offer of its terrains' reveal for this price, once per player and type (a
    /// Cartographer, ADV-VIS-001).
    Chart(&'k [(ResourceId, u32)]),
    /// The tiles within this radius of the visited tile revealed (an observatory, ADV-VIS-002).
    Reveal(u8),
    /// The tiles within this radius of every Eye of the Magi on the map revealed for the
    /// visitor's team (a Hut of the Magi, ADV-INF-002; E12 T24b).
    RevealEyes(u8),
    /// A message read, then the tiles within this radius of the visited tile hidden from every
    /// team but the visitor's, which the game applies with every player's re-reveal (a Cover of
    /// Darkness, ADV-INF-003; E12 T25).
    Hide(u8),
    /// This key for the visitor's owner (a Keymaster's tent, ADV-VIS-003).
    Tent(u8),
    /// For a holder of this key, an offer to pass (a border guard, ADV-VIS-004).
    Guard(u8),
    /// For a holder of this key, a tile like any other, crossed without a visit; for another
    /// player, a visit that does nothing (a border gate, ADV-VIS-005).
    Gate(u8),
    /// The monster's answer to the hero (a wandering monster, ADV-MON-007, E08 T20b1).
    Monster,
    /// Its gold or artifact (a treasure chest, ADV-PIK-005, E08 T62a).
    Chest(&'k Chest),
    /// Its artifact, picked up (an artifact or a Spell Scroll, ADV-PIK-006 to -008, E08 T62a).
    Artifact,
    /// Its gift, once per hero (ADV-TCH-001 to -003, E08 T62a).
    Gift(&'k Gift),
    /// Its spell (a Shrine, ADV-TCH-004, E08 T62a).
    Shrine,
    /// Its skill (a Witch Hut, ADV-TCH-005, E08 T62a).
    WitchHut,
    /// Its gift, then it leaves the map (a Scholar, ADV-TCH-006, E08 T62a).
    Scholar,
    /// Its skills, each for this price (a University, ADV-TCH-007, E08 T62a).
    University(&'k Resources),
    /// Its contents, once (a find, ADV-PIK-009 to -012, E08 T62a); one that leaves then leaves
    /// the map (the sea's, ADV-PIK-014 to -016, E08 T74a).
    Find(&'k Find),
    /// Its message read by the visitor's owner, then, when it leaves, it leaves the map (the
    /// Ocean Bottle, ADV-PIK-017, E08 T74a).
    Message(bool),
    /// Its question, then its guards or its reward record (Pandora's Box, ADV-PIK-013, E08
    /// T62b1).
    PandoraBox,
    /// Its question by its kind's, its team's marks, then its guards or its reward (a creature
    /// bank, ADV-BNK-003 to -005, E08 T124b2; increment 13's design note §6 to §8).
    Bank(&'k Bank),
    /// Its question at every visit, then its guards or a looted one's luck (the Pyramid,
    /// ADV-TCH-008, E08 T62b1).
    Pyramid,
    /// Its owner's Leave Guards dialog, nothing for an ally's, else its guards asked then fought,
    /// then its flag (a mine or an abandoned mine, ADV-OWN-001, ADV-MIN-002, E08 T84a).
    Mine,
    /// Its flag, nothing for an own or an ally's (a Lighthouse, ADV-OWN-001, ADV-OWN-005, E08
    /// T84b1).
    Lighthouse,
    /// Its visited marks for the visitor's team, then this week's contents once for whoever comes
    /// first (a Windmill, a Water Wheel, a Mystical Garden: ADV-WEK-001 to -003, ADV-VIS-006
    /// amended, E08 T84b1; the Garden's the team's too since T84b2, `ADV-QUIRK-35`).
    Weekly,
    /// Its flag, nothing for an own or an ally's, then its boat offer for this price, or why it
    /// makes none (a Shipyard, ADV-OWN-001, ADV-SHY-002, E08 T84b2).
    Shipyard(&'k Resources),
    /// Its guards while they stand (T95a2), else its flag, nothing for an own or an ally's, then
    /// the hire question naming these creatures, in the kind's order (a dwelling, ADV-DWL-004,
    /// ADV-OWN-001, E08 T95a1).
    Dwelling(&'k [CreatureTypeId]),
    /// The hire question naming its week's creature, or, none left, that it is deserted (a
    /// Refugee Camp, ADV-RFG-001, E08 T95a1).
    Camp,
    /// Entered by a hero of its owner's team, entered and captured when another player's or
    /// neutral and undefended ([`crate::AdventureOutcome::capture`]); besieged from the tile
    /// before when its garrison or a visitor of another team defends it
    /// ([`crate::AdventureOutcome::battle`], E09 T8b2a, T8b2b; a town, TWN-VIS-001, E09 T8a2).
    Town,
    /// The jump to an exit drawn among this channel's tiles of the way it leads to, or, for a
    /// one-way exit, that it leads nowhere (a monolith, ADV-TEL-003, ADV-TEL-004, E08 T105a1).
    Monolith {
        /// Its channel's number.
        channel: u8,
        /// Its way.
        way: MonolithWay,
    },
    /// The jump to its pair, or that it leads nowhere (a Subterranean Gate, ADV-TEL-005, E08
    /// T105a1).
    SubterraneanGate,
    /// An unprotected visitor's weakest stack keeping its count divided by this divisor, then the
    /// jump to another Whirlpool's tile drawn among them, with the hero's boat (a Whirlpool,
    /// ADV-TEL-006, E08 T105a2).
    Whirlpool(u32),
    /// For a hero of its owner's team, a tile crossed without a visit, visited where the move ends
    /// (its exchange); for any other, its army fought at once while it holds one, then its flag
    /// (a garrison, ADV-GAR-002, ADV-GAR-004, E08 T114a1).
    Garrison,
    /// Under this once-mark the day's morale and luck from this week of pairs, then these points
    /// to the points left and the day's maximum, or with `drain` the points left emptied (a bonus
    /// visitable, ADV-BON-002, ADV-BON-004, E08 T115b).
    Bonus {
        /// The once-mark.
        mark: u8,
        /// The pairs by the day of the week.
        days: &'k [(i8, i8); BONUS_DAYS],
        /// The points added (0 none).
        points: u32,
        /// Whether the points left are emptied.
        drain: bool,
    },
    /// Its knowledge for the visitor's team, then under this once-mark the fountain's value as
    /// luck (a Fountain of Fortune, ADV-BON-003, E08 T115b).
    Fortune(u8),
    /// The spell points to the hero's maximum once a day (a Magic Well, ADV-BON-006, E08 T115b).
    Well,
    /// The spell points to twice the maximum, once a week per entrance (a Magic Spring,
    /// ADV-BON-007, E08 T115b).
    Spring,
    /// At a week's first visit these points; at every visit `from` made `to` (the Stables,
    /// ADV-BON-005, E08 T115b).
    Stables {
        /// The points of the week's first visit.
        points: u32,
        /// The creature upgraded.
        from: CreatureTypeId,
        /// What it becomes.
        to: CreatureTypeId,
    },
    /// Under this once-mark each stack above one creature keeps this part of its count (the
    /// Sirens, ADV-BON-008, E08 T115b).
    Sirens {
        /// The once-mark.
        mark: u8,
        /// The part kept, (numerator, denominator).
        keep: (u32, u32),
    },
    /// The tavern decision for the visitor's owner (the map's Tavern, ADV-VIS-007, E09 T39a).
    Tavern,
    /// The Thieves' Guild at everything for the visitor's owner (the Den of Thieves, ADV-VIS-008,
    /// E09 T39a; its view from T39b).
    DenOfThieves,
    /// The market's window for the visitor's owner (a Trading Post, the Freelancer's Guild, a
    /// Black Market: ADV-MKT-001, E08 T133a2).
    Market,
    /// The team's kind mark, then the Altar's window for the visitor's owner (ADV-ALT-001,
    /// ADV-BON-009; E08 T134a).
    Altar,
    /// The team's kind mark, then the Hill Fort's window for the visitor's owner (ADV-HFT-001,
    /// ADV-BON-009; E08 T134b1).
    HillFort,
    /// The hire question naming its machines in order, whose yes opens the hire dialog of them
    /// (a War Machine Factory, ADV-WMF-001, ADV-HIR-002; E08 T134b2).
    Factory(&'k WarMachineFactory),
    /// The prisoner named to the game (a Prison, ADV-PRI-002; E08 T141a).
    Prison,
    /// Nothing (an object entered and never visited, the Market of Time, ADV-OBJ-008; E08 T141a).
    Empty,
    /// Its message read by the visitor's owner, as the Sign's (a Sanctuary, ADV-OBJ-010; E12 T8a,
    /// E12's increment 1 design note §2: an effect of its own, so that the computer's search
    /// tells its entrance apart).
    Sanctuary,
    /// Its mark for the visitor's team at a first visit, told to the team either way (an Obelisk,
    /// TWN-OBL-001; E09 T80a, the town epic's design note §146).
    Obelisk,
    /// Its quest's text, check and question (ADV-QST-004; E12's increment 2 design note §21): a
    /// Seer's Hut's since E12 T15a, a Quest Guard's since T15b (the visit tells them apart by
    /// the object's kind; the computer's search, which reads its classes from the effects, sees
    /// the guard's entrance as any other's until E12 T18, §26).
    Quest,
}

impl ObjectKind {
    /// What a visit of this kind does, if its visit is built (ADR-0016 point 4; ADV-OBJ-003):
    /// the one place a task that builds a kind's visit extends. A step onto the visitable tile of
    /// an object whose visit is not built is rejected (`Visit`). E08 T13b: the pickups; T14a and
    /// T14b: the Cartographer, entered, with its offer; T15a: the observatories, the tents and the
    /// guards with their offer; T15b: the gates, which are not visited by their key's holders;
    /// T20b1: the wandering monsters, whose visit is their answer; T62a: the chests, artifacts,
    /// scrolls, gifts, Shrines, Witch Huts, Scholars, Universities and finds; T62b1: Pandora's
    /// Box and the Pyramid; T74a: the sea's finds, which leave, and the message; T84a: the mines
    /// and the abandoned mines; T84b1: the Lighthouses and the weekly objects; T84b2: the
    /// Shipyards; T95a1: the dwellings and the Refugee Camps; E09 T8a2: the towns; E08 T105a1:
    /// the monoliths and the Subterranean Gates, whose visit is the jump; T105a2: the Whirlpool,
    /// whose visit is its loss and the jump; T114a1: the garrisons; T115b: the fifteen bonus
    /// visitables; E09 T39a: the map's Tavern and the Den of Thieves; E08 T133a2: the markets;
    /// T134a: the Altars; T134b1: the Hill Forts; T134b2: the War Machine Factories; T141a: the
    /// Prison and the Market of Time (entered, nothing happens); E12 T8a: the Sanctuary; E12
    /// T15a: the Seer's Hut; T15b: the Quest Guard; T24b: the Eye of the Magi (a message) and the
    /// Hut of the Magi. Who reaches a kind's visit is the
    /// passage's: on water only a boat (ADV-PIK-018, D-46).
    pub(crate) fn effect(&self) -> Option<Effect<'_>> {
        match self {
            Self::Pickup(_) => Some(Effect::Pickup),
            Self::RevealTerrain { price, .. } => Some(Effect::Chart(price)),
            Self::RevealArea { radius } => Some(Effect::Reveal(*radius)),
            Self::KeyTent { key } => Some(Effect::Tent(*key)),
            Self::KeyGuard { key } => Some(Effect::Guard(*key)),
            Self::KeyGate { key } => Some(Effect::Gate(*key)),
            Self::Monster { .. } => Some(Effect::Monster),
            Self::Chest(chest) => Some(Effect::Chest(chest)),
            Self::Artifact { .. } | Self::Scroll => Some(Effect::Artifact),
            Self::Gift(gift) => Some(Effect::Gift(gift)),
            Self::Shrine { .. } => Some(Effect::Shrine),
            Self::WitchHut { .. } => Some(Effect::WitchHut),
            Self::Scholar => Some(Effect::Scholar),
            Self::University { price, .. } => Some(Effect::University(price)),
            Self::Find(find) => Some(Effect::Find(find)),
            Self::PandoraBox => Some(Effect::PandoraBox),
            Self::Pyramid(_) => Some(Effect::Pyramid),
            Self::Message { leaves } => Some(Effect::Message(*leaves)),
            Self::Mine { .. } | Self::AbandonedMine { .. } => Some(Effect::Mine),
            Self::Lighthouse { .. } => Some(Effect::Lighthouse),
            Self::Windmill { .. } | Self::WaterWheel { .. } | Self::Garden { .. } => {
                Some(Effect::Weekly)
            }
            Self::Shipyard { price, .. } => Some(Effect::Shipyard(price)),
            Self::Dwelling { creatures, .. } => Some(Effect::Dwelling(creatures)),
            Self::RefugeeCamp { .. } => Some(Effect::Camp),
            Self::Town { .. } => Some(Effect::Town),
            Self::Monolith { channel, way } => Some(Effect::Monolith {
                channel: *channel,
                way: *way,
            }),
            Self::SubterraneanGate => Some(Effect::SubterraneanGate),
            Self::Whirlpool { divisor } => Some(Effect::Whirlpool(*divisor)),
            Self::Garrison { .. } => Some(Effect::Garrison),
            Self::Bonus {
                mark,
                days,
                points,
                drain,
            } => Some(Effect::Bonus {
                mark: *mark,
                days,
                points: *points,
                drain: *drain,
            }),
            Self::FountainOfFortune { mark, .. } => Some(Effect::Fortune(*mark)),
            Self::MagicWell => Some(Effect::Well),
            Self::MagicSpring => Some(Effect::Spring),
            Self::Stables { points, from, to } => Some(Effect::Stables {
                points: *points,
                from: *from,
                to: *to,
            }),
            Self::Sirens { mark, keep } => Some(Effect::Sirens {
                mark: *mark,
                keep: *keep,
            }),
            Self::Bank(bank) => Some(Effect::Bank(bank)),
            // E09 T39a (the town epic's design note §66, §74).
            Self::Tavern => Some(Effect::Tavern),
            Self::DenOfThieves => Some(Effect::DenOfThieves),
            // E08 T61a: typed; an event is fired by a step, never visited (T62b2). E08 T72: the
            // grounds of the sea and the holes are never visited. E08 T83a: increment 9's seven
            // kinds are typed; the mines' visits came with T84a, the Lighthouses' and the weekly
            // objects' with T84b1, the Shipyards' with T84b2. E08 T93a: increment 10's three
            // kinds are typed; the dwellings' and the camps' visits came with T95a1. A random
            // dwelling becomes a dwelling when the game is built (ADV-DWL-005); one its draw
            // found no dwelling for stays random and is never visited. E09 T8a1: the town is
            // typed; its step came with E09 T8a2. E08 T103a: increment 11's three kinds are
            // typed; the monoliths' and the gates' jump came with T105a1 (increment 11's design
            // note §7), the Whirlpool's with T105a2 (its loss first, note §8). E08 T113a:
            // increment 12's seven kinds are typed; the garrisons' visits came with T114a1, the
            // bonus visitables' with T115b (increment 12's design note §8, §9). E08 T123a: the
            // creature banks are typed, drawn since T124b1, visited since T124b2 (increment 13's
            // design note §6).
            // E08 T132a2: increment 14's four kinds are typed; the markets' visit came with
            // T133a2, the Altar's with T134a, the Hill Fort's with T134b1, the factory's with
            // T134b2.
            Self::Market(_) => Some(Effect::Market),
            Self::Altar(_) => Some(Effect::Altar),
            Self::HillFort(_) => Some(Effect::HillFort),
            Self::WarMachineFactory(factory) => Some(Effect::Factory(factory)),
            // E08 T141a (increment 15's design note §1, §2).
            Self::Prison => Some(Effect::Prison),
            Self::Empty => Some(Effect::Empty),
            // E12 T8a (E12's increment 1 design note §2).
            Self::Sanctuary => Some(Effect::Sanctuary),
            // E09 T80a (the town epic's design note §146): typed since T77b.
            Self::Obelisk => Some(Effect::Obelisk),
            // E12 T14a (E12's increment 2 design note §18): the quests' kinds are typed; the Seer's
            // Hut's visit came with T15a (§21), the Quest Guard's with T15b.
            Self::SeerHut | Self::QuestGuard => Some(Effect::Quest),
            // E12 T24a (E12's increment 3 design note §36): the information objects' kinds are
            // typed; the Eye's visit came with T24b, a message's (§37: the Sign's, read and kept),
            // and the Hut's (§38); the Cover's with T25 (§39). No map holds one before the import
            // types them (T27, §51's hazard).
            Self::EyeOfTheMagi => Some(Effect::Message(false)),
            Self::HutOfTheMagi { radius } => Some(Effect::RevealEyes(*radius)),
            Self::CoverOfDarkness { radius } => Some(Effect::Hide(*radius)),
            Self::Ground { .. }
            | Self::Event
            | Self::SeaGround
            | Self::Hole
            | Self::RandomDwelling => None,
        }
    }

    /// How long a hero holds the timed mark a visit of this kind sets (E08 T115a; increment 12's
    /// design note §12.4, decision 307: each kind names its lifetime, the mark is the object
    /// type): the Magic Well's a day, the Stables' a week; none for every other kind.
    pub const fn timed_mark(&self) -> Option<MarkLifetime> {
        match self {
            Self::MagicWell => Some(MarkLifetime::Day),
            Self::Stables { .. } => Some(MarkLifetime::Week),
            _ => None,
        }
    }

    /// What a week mark of this kind adds to each day's land points until the week ends (E08
    /// T115a; increment 12's design note §12.4, ADV-BON-005): the Stables' points; 0 for every
    /// other kind.
    pub(crate) const fn week_points(&self) -> u32 {
        match self {
            Self::Stables { points, .. } => *points,
            _ => 0,
        }
    }

    /// The terrains and price of a [`Self::RevealTerrain`] (a Cartographer, ADV-VIS-001); none
    /// for every other kind.
    pub(crate) fn reveal_terrain(&self) -> Option<TerrainReveal<'_>> {
        match self {
            Self::RevealTerrain { terrains, price } => Some((terrains, price)),
            _ => None,
        }
    }

    /// Whether a player may own an object of this kind (E08 T83a; ADR-0016 point 1): a mine, an
    /// abandoned mine, a Lighthouse, a Shipyard; since E08 T93a a dwelling and a random dwelling
    /// (not a Refugee Camp, increment 10's design note §1); since E09 T8a1 a town; since E08
    /// T113a a garrison (increment 12's design note §1).
    pub const fn ownable(&self) -> bool {
        matches!(
            self,
            Self::Mine { .. }
                | Self::AbandonedMine { .. }
                | Self::Lighthouse { .. }
                | Self::Shipyard { .. }
                | Self::Dwelling { .. }
                | Self::RandomDwelling
                | Self::Town { .. }
                | Self::Garrison { .. }
        )
    }

    /// Whether an object of this kind is a weekly one (E08 T83a; ADV-WEK-001 to -003): a
    /// Windmill, a Water Wheel, a Mystical Garden.
    pub const fn weekly(&self) -> bool {
        matches!(
            self,
            Self::Windmill { .. } | Self::WaterWheel { .. } | Self::Garden { .. }
        )
    }

    /// A dwelling's footprint, its blocked and visitable cells, and its shift (E08 T94a: what a
    /// random dwelling that becomes it takes, increment 10's design note §5; ADV-DWL-005); none
    /// for every other kind.
    pub(crate) const fn dwelling_footprint(&self) -> Option<(TileMask, TileMask, u8)> {
        match self {
            Self::Dwelling {
                blocked,
                visitable,
                shift,
                ..
            } => Some((*blocked, *visitable, *shift)),
            _ => None,
        }
    }

    /// The terrain a battle on the entrance of a mine of this kind is fought on, whatever lies
    /// under it (GAM-BAT-001 amended, E08 T84a: the original's crystal, gold and abandoned mines'
    /// subterranean); none for a mine without one and for every other kind.
    pub(crate) const fn battle_terrain(&self) -> Option<TerrainId> {
        match self {
            Self::Mine { battle_terrain, .. } | Self::AbandonedMine { battle_terrain, .. } => {
                *battle_terrain
            }
            _ => None,
        }
    }
}

/// A Cartographer's terrains and price ([`ObjectKind::reveal_terrain`]).
pub(crate) type TerrainReveal<'a> = (&'a [TerrainId], &'a [(ResourceId, u32)]);

/// A compiled object type (ADV-OBJ-002).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectType {
    /// Key.
    pub key: ContentKey,
    /// Display name.
    pub name: String,
    /// How it is visited.
    pub visit: Visit,
    /// Whether it may be visited from the three tiles above its visitable tile; when not, a
    /// walking hero also leaves that tile toward none of them (ADV-OBJ-004).
    pub from_above: bool,
    /// Whether its visit sets the visitor's team's kind mark (E08 T113a, increment 12's design
    /// note §3; ADV-BON-009): the original's `kinds_visited` (game +0x4E344 + k), which the map
    /// hint reads; the visits set it from T115b.
    pub kind_mark: bool,
    /// Its behaviour.
    pub kind: ObjectKind,
}

impl ObjectType {
    /// Whether a map may fix this type's amount: a resource pile's or a random resource's.
    pub const fn takes_amount(&self) -> bool {
        matches!(
            self.kind,
            ObjectKind::Pickup(Pickup::Resource { .. } | Pickup::OneOf(_))
        )
    }
}

/// Handle of an object type in an [`super::AdventureRuleset`].
pub type ObjectTypeId = Handle<ObjectType>;

/// A pickup as a pack defines it: [`Pickup`] with keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickupDef {
    /// [`Pickup::Resource`].
    Resource {
        /// A core resource.
        resource: ContentKey,
        /// The bounds of a drawn amount, from 1 to [`MAX_PICKUP_AMOUNT`].
        amount: [u32; 2],
        /// The multiplier; [`MAX_PICKUP_AMOUNT`] times it stays within [`MAX_GAIN`].
        multiplier: NonZeroU32,
    },
    /// [`Pickup::OneOf`]: types of resource pickups, distinct, at least one.
    OneOf(Vec<ContentKey>),
    /// [`Pickup::Paired`].
    Paired {
        /// The bounds of the amount, as for a resource.
        amount: [u32; 2],
        /// Distinct core resources, at least one.
        resources: Vec<ContentKey>,
        /// A core resource.
        paired: ContentKey,
        /// The multiplier, as for a resource.
        multiplier: NonZeroU32,
    },
}

/// An object kind as a pack defines it: [`ObjectKind`] with keys.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObjectKindDef {
    /// [`ObjectKind::Pickup`].
    Pickup(PickupDef),
    /// [`ObjectKind::RevealTerrain`]: distinct core terrains, at least one; a price of distinct
    /// resources, each amount from 1 to [`MAX_GAIN`].
    RevealTerrain {
        /// The terrains.
        terrains: Vec<ContentKey>,
        /// The price.
        price: Vec<(ContentKey, u32)>,
    },
    /// [`ObjectKind::RevealArea`]: a radius of at least 1.
    RevealArea {
        /// The radius.
        radius: u8,
    },
    /// [`ObjectKind::KeyTent`].
    KeyTent {
        /// The key colour.
        key: u8,
    },
    /// [`ObjectKind::KeyGuard`].
    KeyGuard {
        /// The key colour.
        key: u8,
    },
    /// [`ObjectKind::KeyGate`]: its type visited from above (its key's holders cross it).
    KeyGate {
        /// The key colour.
        key: u8,
    },
    /// [`ObjectKind::Monster`]: its type visited from a neighbour; levels from 1, low to high.
    Monster {
        /// The levels of a random monster's creature.
        levels: Option<[u8; 2]>,
    },
    /// [`ObjectKind::Ground`]: a battlefield key of the pack's dependency closure.
    Ground {
        /// The battlefield.
        battlefield: ContentKey,
        /// Whether it takes the native price away (E08 T40).
        no_native: bool,
    },
    /// [`ObjectKind::Chest`].
    Chest(ChestDef),
    /// [`ObjectKind::Artifact`]: a random artifact's classes distinct, at least one, never
    /// Special.
    Artifact {
        /// The classes.
        classes: Option<Vec<ArtifactClass>>,
    },
    /// [`ObjectKind::Scroll`].
    Scroll,
    /// [`ObjectKind::Gift`].
    Gift(GiftDef),
    /// [`ObjectKind::Shrine`]: a level from 1.
    Shrine {
        /// The level.
        level: u8,
    },
    /// [`ObjectKind::WitchHut`]: core skills, each list distinct.
    WitchHut {
        /// Under `faithful`.
        roe: Vec<ContentKey>,
        /// Under `strict-fixed`.
        roe_fixed: Vec<ContentKey>,
    },
    /// [`ObjectKind::Scholar`].
    Scholar,
    /// [`ObjectKind::University`]: offers from 1; a price of distinct core resources, each
    /// amount from 1 to [`MAX_GAIN`].
    University {
        /// The offers.
        offers: u8,
        /// The price.
        price: Vec<(ContentKey, u32)>,
    },
    /// [`ObjectKind::Find`].
    Find(FindDef),
    /// [`ObjectKind::PandoraBox`].
    PandoraBox,
    /// [`ObjectKind::Event`].
    Event,
    /// [`ObjectKind::Pyramid`].
    Pyramid(PyramidDef),
    /// [`ObjectKind::Message`] (E08 T72).
    Message {
        /// Whether it leaves at its visit.
        leaves: bool,
    },
    /// [`ObjectKind::SeaGround`] (E08 T72).
    SeaGround,
    /// [`ObjectKind::Hole`] (E08 T72).
    Hole,
    /// [`ObjectKind::Mine`] (E08 T83a): a core resource, a daily amount from 1 to [`MAX_GAIN`],
    /// a core terrain; its type entered.
    Mine {
        /// The resource.
        resource: ContentKey,
        /// The amount a day.
        daily: u32,
        /// The battle's terrain.
        battle_terrain: Option<ContentKey>,
    },
    /// [`ObjectKind::AbandonedMine`] (E08 T83a): a core creature, not a war machine; the count
    /// from 1, low to high, at most the parameters' `max_stack_count`; its type entered.
    AbandonedMine {
        /// The guards' creature.
        guards: ContentKey,
        /// The bounds of the count.
        count: [u32; 2],
        /// The battle's terrain.
        battle_terrain: Option<ContentKey>,
    },
    /// [`ObjectKind::Lighthouse`] (E08 T83a): points from 1; its type entered.
    Lighthouse {
        /// The sea points.
        sea_points: u32,
    },
    /// [`ObjectKind::Shipyard`] (E08 T83a): a price as a University's, offsets distinct, at
    /// least one, none (0, 0); its type entered.
    Shipyard {
        /// The price.
        price: Vec<(ContentKey, u32)>,
        /// The boat's type.
        boat_type: u8,
        /// The offsets.
        offsets: Vec<(i8, i8)>,
    },
    /// [`ObjectKind::Windmill`] (E08 T83a): distinct core resources, at least one; the amount
    /// from 1, low to high, at most [`MAX_GAIN`].
    Windmill {
        /// The resources.
        resources: Vec<ContentKey>,
        /// The bounds of the amount.
        amount: [u32; 2],
    },
    /// [`ObjectKind::WaterWheel`] (E08 T83a): a core resource, both amounts from 1 to
    /// [`MAX_GAIN`].
    WaterWheel {
        /// The resource.
        resource: ContentKey,
        /// The first week's amount.
        first: u32,
        /// A later week's amount.
        later: u32,
    },
    /// [`ObjectKind::Garden`] (E08 T83a): at least one gift, each a core resource and an amount
    /// from 1 to [`MAX_GAIN`].
    Garden {
        /// The gifts.
        gifts: Vec<(ContentKey, u32)>,
    },
    /// [`ObjectKind::Dwelling`] (E08 T93a): one to four distinct core creatures, none a war
    /// machine, each with a growth from 1; the cells as (columns left, rows up) of the anchor
    /// within [`TileMask`]'s block, each list distinct, at least one visitable (the two may
    /// overlap, as the import's masks of a template do); its type entered. Its guards and shift
    /// are derived.
    Dwelling {
        /// The creatures.
        creatures: Vec<ContentKey>,
        /// The blocked cells.
        blocked: Vec<(u8, u8)>,
        /// The visitable cells.
        visitable: Vec<(u8, u8)>,
    },
    /// [`ObjectKind::RandomDwelling`] (E08 T93a): its type entered.
    RandomDwelling,
    /// [`ObjectKind::RefugeeCamp`] (E08 T93a): levels `1 <= low <= high <= DWELLING_LEVELS`, a
    /// creature of them that may be drawn; its type entered.
    RefugeeCamp {
        /// The levels of its creature.
        levels: [u8; 2],
    },
    /// [`ObjectKind::Town`] (E09 T8a1): its type entered, as every ownable one's; since E09 T18a
    /// its boat offsets distinct, none (0, 0), perhaps none at all (a town with no spot).
    Town {
        /// The boat offsets.
        boat_offsets: Vec<(i8, i8)>,
    },
    /// [`ObjectKind::Monolith`] (E08 T103a): any channel number; its type entered, as every
    /// teleporter's.
    Monolith {
        /// The channel's number.
        channel: u8,
        /// The way.
        way: MonolithWay,
    },
    /// [`ObjectKind::SubterraneanGate`] (E08 T103a): its type entered.
    SubterraneanGate,
    /// [`ObjectKind::Whirlpool`] (E08 T103a): a divisor from 2; its type entered.
    Whirlpool {
        /// The divisor.
        divisor: u32,
    },
    /// [`ObjectKind::Garrison`] (E08 T113a): its type entered, as every ownable one's.
    Garrison {
        /// Whether it is an anti-magic garrison.
        anti_magic: bool,
    },
    /// [`ObjectKind::Bonus`] (E08 T113a): `points` and `drain` not both.
    Bonus {
        /// The once-mark.
        mark: u8,
        /// The (morale, luck) by the day of the week from 1.
        days: [(i8, i8); BONUS_DAYS],
        /// The movement added.
        points: u32,
        /// Whether the points left are set to 0.
        drain: bool,
    },
    /// [`ObjectKind::FountainOfFortune`] (E08 T113a): values distinct, at least one, none 0.
    FountainOfFortune {
        /// The once-mark.
        mark: u8,
        /// The values.
        values: Vec<i8>,
    },
    /// [`ObjectKind::MagicWell`] (E08 T113a).
    MagicWell,
    /// [`ObjectKind::MagicSpring`] (E08 T113a).
    MagicSpring,
    /// [`ObjectKind::Stables`] (E08 T113a): points from 1; two distinct core creatures, neither
    /// a war machine.
    Stables {
        /// The week's movement.
        points: u32,
        /// The creature upgraded.
        from: ContentKey,
        /// What it becomes.
        to: ContentKey,
    },
    /// [`ObjectKind::Sirens`] (E08 T113a): the keep's denominator from 1, its numerator at most
    /// the denominator.
    Sirens {
        /// The once-mark.
        mark: u8,
        /// The part kept, (numerator, denominator).
        keep: (u32, u32),
    },
    /// [`ObjectKind::Bank`] (E08 T123a): its checks [`BankDef`]'s; `coast` only on a type
    /// visited from a neighbour.
    Bank(BankDef),
    /// [`ObjectKind::Tavern`] (E09 T39a): its type visited from a neighbour.
    Tavern,
    /// [`ObjectKind::DenOfThieves`] (E09 T39a): its type entered.
    DenOfThieves,
    /// [`ObjectKind::Market`] (E08 T132a2): its checks [`Market`]'s (no key); its type entered.
    Market(Market),
    /// [`ObjectKind::Altar`] (E08 T132a2): its type entered.
    Altar(AltarDef),
    /// [`ObjectKind::HillFort`] (E08 T132a2): its type entered.
    HillFort(HillFort),
    /// [`ObjectKind::WarMachineFactory`] (E08 T132a2): its type entered.
    WarMachineFactory(WarMachineFactoryDef),
    /// [`ObjectKind::Prison`] (E08 T141a): its type visited from a neighbour.
    Prison,
    /// [`ObjectKind::Empty`] (E08 T141a).
    Empty,
    /// [`ObjectKind::Obelisk`] (E09 T77b): its type entered.
    Obelisk,
    /// [`ObjectKind::Sanctuary`] (E12 T8a): its type entered and not visited from above.
    Sanctuary,
    /// [`ObjectKind::SeerHut`] (E12 T14a): its type entered and not visited from above.
    SeerHut,
    /// [`ObjectKind::QuestGuard`] (E12 T14a): its type visited from a neighbour and from above.
    QuestGuard,
    /// [`ObjectKind::EyeOfTheMagi`] (E12 T24a): its type entered and not visited from above.
    EyeOfTheMagi,
    /// [`ObjectKind::HutOfTheMagi`] (E12 T24a): its type entered and not visited from above; a
    /// radius of at least 1.
    HutOfTheMagi {
        /// The radius around each Eye.
        radius: u8,
    },
    /// [`ObjectKind::CoverOfDarkness`] (E12 T24a): its type entered and not visited from above;
    /// a radius of at least 1.
    CoverOfDarkness {
        /// The radius.
        radius: u8,
    },
}

/// An object type as a pack defines it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTypeDef {
    /// Key, in the pack's namespace.
    pub key: ContentKey,
    /// Display name.
    pub name: String,
    /// How it is visited.
    pub visit: Visit,
    /// Whether it may be visited from above.
    pub from_above: bool,
    /// Whether its visit sets the team's kind mark (E08 T113a).
    pub kind_mark: bool,
    /// Its behaviour.
    pub kind: ObjectKindDef,
}

/// A change to an object type of the overriding pack's dependency closure (`[[object_type_override]]`;
/// E34 M2 T2d3: HotA's names and numbers of the game's objects). `None` fields stay as they are; how
/// the object is visited always does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTypeOverride {
    /// Key of the object type to change (`pack:name`).
    pub target: ContentKey,
    /// New display name.
    pub name: Option<String>,
    /// New behaviour, whole.
    pub kind: Option<ObjectKindDef>,
}

/// The object types being compiled, by handle and by key.
#[derive(Debug, Default)]
pub(super) struct ObjectTables {
    pub(super) types: Vec<ObjectType>,
    pub(super) index: BTreeMap<String, ObjectTypeId>,
}

/// What a pack's definitions may reference: the core, the pack and its dependency closure.
pub(super) struct Scope<'a> {
    pub(super) core: &'a Ruleset,
    pub(super) pack: &'a str,
    pub(super) closure: &'a BTreeSet<String>,
}

impl Scope<'_> {
    /// Rejects a key outside the pack's dependency closure.
    pub(super) fn reach(&self, key: &ContentKey) -> Result<(), AdventureCompileError> {
        if self.closure.contains(key.pack()) {
            Ok(())
        } else {
            Err(AdventureCompileError::ReferenceOutsideDependencies {
                key: String::from(key.as_str()),
                pack: String::from(self.pack),
            })
        }
    }

    pub(super) fn resource(&self, key: &ContentKey) -> Result<ResourceId, AdventureCompileError> {
        self.reach(key)?;
        self.core
            .resources()
            .iter()
            .position(|r| r.key == *key)
            .and_then(ResourceId::from_index)
            .ok_or_else(|| AdventureCompileError::UnknownResource(String::from(key.as_str())))
    }

    fn terrain(&self, key: &ContentKey) -> Result<TerrainId, AdventureCompileError> {
        self.reach(key)?;
        self.core
            .terrain_by_key(key.as_str())
            .ok_or_else(|| AdventureCompileError::UnknownTerrain(String::from(key.as_str())))
    }

    pub(super) fn creature(
        &self,
        key: &ContentKey,
    ) -> Result<CreatureTypeId, AdventureCompileError> {
        self.reach(key)?;
        self.core
            .creature_by_key(key.as_str())
            .ok_or_else(|| AdventureCompileError::UnknownCreature(String::from(key.as_str())))
    }

    pub(super) fn artifact(
        &self,
        key: &ContentKey,
    ) -> Result<ArtifactTypeId, AdventureCompileError> {
        self.reach(key)?;
        self.core
            .artifact_by_key(key.as_str())
            .ok_or_else(|| AdventureCompileError::UnknownArtifact(String::from(key.as_str())))
    }

    /// Whether the creature is a war machine.
    pub(super) fn war_machine(&self, creature: CreatureTypeId) -> bool {
        self.core
            .creature(creature)
            .is_some_and(|c| c.flags.contains(CreatureFlag::WarMachine))
    }

    fn skill(&self, key: &ContentKey) -> Result<SkillId, AdventureCompileError> {
        self.reach(key)?;
        self.core
            .skill_by_key(key.as_str())
            .ok_or_else(|| AdventureCompileError::UnknownSkill(String::from(key.as_str())))
    }

    /// Distinct skills, in the list's order.
    fn skills(
        &self,
        keys: &[ContentKey],
    ) -> Result<Result<Vec<SkillId>, &'static str>, AdventureCompileError> {
        let list = keys
            .iter()
            .map(|key| self.skill(key))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(
            if list.iter().collect::<BTreeSet<_>>().len() == list.len() {
                Ok(list)
            } else {
                Err("skills name a skill twice")
            },
        )
    }
}

/// Adds one pack's object types: first every key (a type may name a later type of its own pack),
/// then each kind.
pub(super) fn compile_object_types(
    core: &Ruleset,
    pack: &str,
    closure: &BTreeSet<String>,
    defs: &[ObjectTypeDef],
    tables: &mut ObjectTables,
) -> Result<(), AdventureCompileError> {
    for (offset, def) in defs.iter().enumerate() {
        check_namespace(&def.key, pack)?;
        let handle = ObjectTypeId::from_index(tables.types.len() + offset)
            .ok_or(AdventureCompileError::TooManyEntries("object_type"))?;
        insert_unique(&mut tables.index, &def.key, handle)?;
    }
    let scope = Scope {
        core,
        pack,
        closure,
    };
    for def in defs {
        let invalid = |reason| AdventureCompileError::InvalidObjectType {
            key: String::from(def.key.as_str()),
            reason,
        };
        let kind = compile_kind(&scope, &tables.index, &def.kind)?.map_err(invalid)?;
        check_visit(&kind, def.visit, def.from_above).map_err(invalid)?;
        tables.types.push(ObjectType {
            key: def.key.clone(),
            name: def.name.clone(),
            visit: def.visit,
            from_above: def.from_above,
            kind_mark: def.kind_mark,
            kind,
        });
    }
    Ok(())
}

/// Checks that an object of this kind is visited as the original's: entered or from a neighbour,
/// from above or not.
fn check_visit(kind: &ObjectKind, visit: Visit, from_above: bool) -> Result<(), &'static str> {
    // Its key's holders cross a gate (ADV-VIS-005), so a walking hero also leaves its tile
    // upward: the original's class 212 is on the "visitable from above" list (survey
    // `E08-objects.md` §2.3), and the reachable-tiles query tests ADV-OBJ-004 on a path's
    // first tile only.
    if matches!(kind, ObjectKind::KeyGate { .. }) && !from_above {
        return Err("a key gate is not visited from above");
    }
    // A guard or a gate blocks the players without its key: an entered one would let such a
    // hero stand on it and walk on past it (survey `E08-objects.md` §2.1: classes 9 and 212
    // are visited from a neighbour; the review of E08 T15).
    if matches!(
        kind,
        ObjectKind::KeyGuard { .. } | ObjectKind::KeyGate { .. }
    ) && visit != Visit::Neighbour
    {
        return Err("a key guard or gate is not visited from a neighbour");
    }
    // A monster is attacked from the tile beside it, which the hero keeps (survey
    // `E08-battles.md` §2.3: class 54 is on the original's list of objects visited from a
    // neighbour, as VCMI's `CGCreature` is blocking-visitable).
    if matches!(kind, ObjectKind::Monster { .. }) && visit != Visit::Neighbour {
        return Err("a monster is not visited from a neighbour");
    }
    // An ownable object is entered (E08 T83a; survey `E08-economy.md` §2.6, §3.2): its
    // visitor stands on the entrance, where its guards' battle is fought and from which a
    // Shipyard's offsets count.
    if kind.ownable() && visit != Visit::Enter {
        return Err("an ownable object is not entered");
    }
    // A Refugee Camp is entered too (E08 T93a, increment 10's design note §1: class 78 is on
    // neither of the original's lists).
    // rule: ADV-RFG-001
    if matches!(kind, ObjectKind::RefugeeCamp { .. }) && visit != Visit::Enter {
        return Err("a refugee camp is not entered");
    }
    // A teleporter is entered (E08 T103a, increment 11's design note §1: none of classes 43
    // to 45, 103 and 111 is in the original's `object_classes_not_entered` 0x63AA58): its
    // visitor steps onto the entrance, from which it jumps.
    // rule: ADV-TEL-001
    if matches!(
        kind,
        ObjectKind::Monolith { .. } | ObjectKind::SubterraneanGate | ObjectKind::Whirlpool { .. }
    ) && visit != Visit::Enter
    {
        return Err("a teleporter is not entered");
    }
    // A bank's coast is a water entrance reached from the land beside it (E08 T123a,
    // increment 13's design note §1, §9: the Shipwreck, class 85, the one bank on the
    // original's `object_classes_not_entered` 0x63AA58).
    // rule: ADV-BNK-001
    if matches!(&kind, ObjectKind::Bank(bank) if bank.coast) && visit != Visit::Neighbour {
        return Err("a bank's coast is not a neighbour-visited one's");
    }
    // The map's Tavern is visited from a neighbour (class 95 is on the original's
    // `object_classes_not_entered` 0x63AA58), the Den of Thieves entered (class 97 is on
    // neither list; E09 T39a, the town epic's design note §66, §74).
    // rule: ADV-VIS-007, ADV-VIS-008
    if matches!(kind, ObjectKind::Tavern) && visit != Visit::Neighbour {
        return Err("a tavern is not visited from a neighbour");
    }
    if matches!(kind, ObjectKind::DenOfThieves) && visit != Visit::Enter {
        return Err("a den of thieves is not entered");
    }
    // The seven trade classes are entered (E08 T132a2, increment 14's design note §0's
    // correction: none of 2, 7, 35, 99, 106, 213 and 221 is in the original's
    // `object_classes_not_entered` 0x63AA58).
    // rule: ADV-MKT-001
    if matches!(
        kind,
        ObjectKind::Market(_)
            | ObjectKind::Altar(_)
            | ObjectKind::HillFort(_)
            | ObjectKind::WarMachineFactory(_)
    ) && visit != Visit::Enter
    {
        return Err("a trade or service is not entered");
    }
    // A Prison is visited from a neighbour (class 62 is on the original's
    // `object_classes_not_entered` 0x63AA58: the prisoner stands on the entrance; E08 T141a,
    // increment 15's design note §1; batch E15's E15-1). An object without an effect is
    // entered (the Market of Time) or, since E34 M2 T2c3c, visited from a neighbour (objects of
    // HotA's whose visits are not built).
    // rule: ADV-PRI-001
    if matches!(kind, ObjectKind::Prison) && visit != Visit::Neighbour {
        return Err("a prison is not visited from a neighbour");
    }
    // An Obelisk is entered (class 57 is on neither of the original's lists; survey
    // `E09-travel-grail.md` §4, the town epic's design note §146).
    // rule: TWN-HBL-002
    if matches!(kind, ObjectKind::Obelisk) && visit != Visit::Enter {
        return Err("an obelisk is not entered");
    }
    // A Sanctuary is entered and not visited from above (class 80 is on neither
    // `object_classes_not_entered` 0x63AA58 nor `object_classes_from_above` 0x63AB00; E12's
    // increment 1 design note §2): its passage's refusal comes after the step's test from
    // above (§4).
    // rule: ADV-OBJ-010
    if matches!(kind, ObjectKind::Sanctuary) && (visit != Visit::Enter || from_above) {
        return Err("a sanctuary is not entered or is visited from above");
    }
    // A Seer's Hut is entered and not visited from above (class 83 is on neither
    // `object_classes_not_entered` 0x63AA58 nor `object_classes_from_above` 0x63AB00), a
    // Quest Guard visited from a neighbour and from above (class 215 is on both; E12's
    // increment 2 design note, Part E's reading): its visitor stands beside it, as a border
    // guard's, until it leaves the map.
    // rule: ADV-QST-001
    if matches!(kind, ObjectKind::SeerHut) && (visit != Visit::Enter || from_above) {
        return Err("a seer's hut is not entered or is visited from above");
    }
    if matches!(kind, ObjectKind::QuestGuard) && (visit != Visit::Neighbour || !from_above) {
        return Err("a quest guard is not visited from a neighbour and from above");
    }
    // An Eye of the Magi, a Hut of the Magi and a Cover of Darkness are entered and not
    // visited from above (classes 27, 37 and 15 are on neither `object_classes_not_entered`
    // 0x63AA58 nor `object_classes_from_above` 0x63AB00; E12's increment 3 design note §36).
    // rule: ADV-INF-012
    if matches!(
        kind,
        ObjectKind::EyeOfTheMagi
            | ObjectKind::HutOfTheMagi { .. }
            | ObjectKind::CoverOfDarkness { .. }
    ) && (visit != Visit::Enter || from_above)
    {
        return Err("an information object is not entered or is visited from above");
    }
    Ok(())
}

/// Applies one pack's changes to object types of its closure, its own included, after its types:
/// a name, or a whole kind, checked as a type's own (E34 M2 T2d3).
pub(super) fn override_object_types(
    core: &Ruleset,
    pack: &str,
    closure: &BTreeSet<String>,
    overrides: &[ObjectTypeOverride],
    tables: &mut ObjectTables,
) -> Result<(), AdventureCompileError> {
    let scope = Scope {
        core,
        pack,
        closure,
    };
    for o in overrides {
        let key = o.target.as_str();
        let invalid = |reason| AdventureCompileError::InvalidObjectType {
            key: String::from(key),
            reason,
        };
        scope.reach(&o.target)?;
        let kind = o.kind.as_ref();
        let kind = kind
            .map(|k| compile_kind(&scope, &tables.index, k))
            .transpose()?;
        let kind = kind.transpose().map_err(invalid)?;
        let types = &mut tables.types;
        let handle = tables.index.get(key);
        let Some(ty) = handle.and_then(|h| types.get_mut(usize::from(h.raw()))) else {
            return Err(AdventureCompileError::UnknownObjectType(String::from(key)));
        };
        if let Some(kind) = kind {
            check_visit(&kind, ty.visit, ty.from_above).map_err(invalid)?;
            ty.kind = kind;
        }
        if let Some(name) = &o.name {
            ty.name.clone_from(name);
        }
    }
    Ok(())
}

/// Checks that an Obelisk has its cap (E09 T77b; TWN-OBL-001): a part with a type of kind
/// [`ObjectKind::Obelisk`] needs the parameters' `obelisks`.
pub(super) fn check_obelisks(
    types: &[ObjectType],
    cap: Option<u8>,
) -> Result<(), AdventureCompileError> {
    match types
        .iter()
        .find(|ty| matches!(ty.kind, ObjectKind::Obelisk))
    {
        Some(ty) if cap.is_none() => Err(AdventureCompileError::InvalidObjectType {
            key: String::from(ty.key.as_str()),
            reason: "an obelisk without the parameters' obelisks",
        }),
        _ => Ok(()),
    }
}

/// Checks, once every pack is in, that each [`Pickup::OneOf`] names resource pickups only, that
/// each random monster has a creature to draw ([`random_monsters`]) and that a Pyramid's second
/// creature leaves its first a slot of the army's (E08 T61a); since E08 T83a that no two mines
/// produce one resource, that with an abandoned mine every core resource has its mine (its daily
/// amount, [`super::AdventureRuleset::mine_daily`]) and that its guards fit a stack; since E08
/// T93a that a Refugee Camp has a creature to draw, as a random monster; since E08 T113a that a
/// week has no day a bonus's days do not name (its seven, increment 12's design note §2); since
/// E08 T123a that a creature bank's guards fit a stack and, split, the army
/// ([`super::banks::check_bank`]).
// rule: ADV-MIN-001
pub(super) fn check_object_types(
    core: &Ruleset,
    types: &[ObjectType],
    excluded: &BTreeSet<CreatureTypeId>,
    army_slots: u8,
    max_stack_count: u32,
    week_days: u8,
) -> Result<(), AdventureCompileError> {
    let invalid = |ty: &ObjectType, reason| AdventureCompileError::InvalidObjectType {
        key: String::from(ty.key.as_str()),
        reason,
    };
    // rule: ADV-BON-001
    if let Some(ty) = types
        .iter()
        .find(|ty| matches!(ty.kind, ObjectKind::Bonus { .. }))
        && usize::from(week_days) > BONUS_DAYS
    {
        return Err(invalid(ty, "a bonus's days are fewer than the week's"));
    }
    let mut mines = BTreeSet::new();
    for ty in types {
        if let ObjectKind::Mine { resource, .. } = &ty.kind
            && !mines.insert(*resource)
        {
            return Err(invalid(ty, "a second mine produces its resource"));
        }
    }
    for ty in types {
        if let ObjectKind::AbandonedMine { count, .. } = &ty.kind {
            if mines.len() != core.resources().len() {
                return Err(invalid(ty, "a core resource has no mine"));
            }
            if count[1] > max_stack_count {
                return Err(invalid(
                    ty,
                    "an abandoned mine's count is above max_stack_count",
                ));
            }
        }
    }
    for ty in types {
        if let ObjectKind::Pyramid(pyramid) = &ty.kind {
            check_pyramid(pyramid, army_slots).map_err(|reason| {
                AdventureCompileError::InvalidObjectType {
                    key: String::from(ty.key.as_str()),
                    reason,
                }
            })?;
        }
        // rule: ADV-BNK-001
        if let ObjectKind::Bank(bank) = &ty.kind {
            check_bank(bank, army_slots, max_stack_count).map_err(|reason| invalid(ty, reason))?;
        }
        if let ObjectKind::Monster {
            levels: Some(levels),
        }
        | ObjectKind::RefugeeCamp { levels } = &ty.kind
            && random_monsters(core, excluded, *levels).next().is_none()
        {
            return Err(AdventureCompileError::InvalidObjectType {
                key: String::from(ty.key.as_str()),
                reason: "no creature of its levels may be drawn",
            });
        }
        if let ObjectKind::Pickup(Pickup::OneOf(choices)) = &ty.kind {
            let resource = |id: &ObjectTypeId| {
                types
                    .get(usize::from(id.raw()))
                    .is_some_and(|t| matches!(t.kind, ObjectKind::Pickup(Pickup::Resource { .. })))
            };
            if !choices.iter().all(resource) {
                return Err(AdventureCompileError::InvalidObjectType {
                    key: String::from(ty.key.as_str()),
                    reason: "one_of names a type that is not a resource pickup",
                });
            }
        }
    }
    Ok(())
}

/// Derives each dwelling's full guards once the parameters are in (E08 T93a, increment 10's design
/// note §2; ADV-DWL-001): for each of its creatures of `guard_level` or more, in creature order,
/// one stack of `guard_factor` times its growth (the original's `army_add_stack` into an empty
/// army, slots 0 up). A dwelling needs the dwellings' parameters; each stack within
/// `max_stack_count` (the abandoned mine's bound), the stacks within an army's slots.
pub(super) fn derive_dwelling_guards(
    core: &Ruleset,
    types: &mut [ObjectType],
    params: Option<DwellingParams>,
    army_slots: u8,
    max_stack_count: u32,
) -> Result<(), AdventureCompileError> {
    for ty in types {
        let ObjectKind::Dwelling {
            creatures, guards, ..
        } = &mut ty.kind
        else {
            continue;
        };
        let invalid = |reason| AdventureCompileError::InvalidObjectType {
            key: String::from(ty.key.as_str()),
            reason,
        };
        let Some(params) = params else {
            return Err(invalid("a dwelling without [params.dwellings]"));
        };
        let derived = creatures
            .iter()
            .filter_map(|&creature| {
                core.creature(creature)
                    .filter(|info| info.level >= params.guard_level)
                    .map(|info| {
                        let count = u32::from(params.guard_factor.get()) * u32::from(info.growth);
                        (creature, count)
                    })
            })
            .collect::<Vec<_>>();
        if derived.iter().any(|&(_, count)| count > max_stack_count) {
            return Err(invalid("a dwelling's guards are above max_stack_count"));
        }
        if derived.len() > usize::from(army_slots) {
            return Err(invalid(
                "a dwelling's guards need more slots than an army has",
            ));
        }
        *guards = derived;
    }
    Ok(())
}

/// One faction's random dwelling table (E08 T93a, increment 10's design note §2; ADV-DWL-005): a
/// core faction of the pack's closure without a table yet, and for each level n from 1 a type of
/// the closure that is a dwelling with a creature of that faction and level that is no creature's
/// upgrade (the original's `town_creatures[faction × 14 + level]`, the unupgraded one).
pub(super) fn compile_random_dwelling(
    scope: &Scope<'_>,
    objects: &ObjectTables,
    def: &RandomDwellingDef,
    tables: &mut BTreeMap<FactionId, [ObjectTypeId; DWELLING_LEVELS]>,
) -> Result<(), AdventureCompileError> {
    // rule: ADV-DWL-005
    let core = scope.core;
    let name = || String::from(def.faction.as_str());
    scope.reach(&def.faction)?;
    let faction = core
        .faction_by_key(def.faction.as_str())
        .ok_or_else(|| AdventureCompileError::UnknownFaction(name()))?;
    if tables.contains_key(&faction) {
        return Err(AdventureCompileError::DuplicateRandomDwelling(name()));
    }
    let upgrades = (0..core.creature_count())
        .filter_map(CreatureTypeId::from_index)
        .filter_map(|id| core.creature(id))
        .flat_map(|info| info.upgrades.iter().copied())
        .collect::<BTreeSet<_>>();
    let mut row = [ObjectTypeId::default(); DWELLING_LEVELS];
    for ((slot, key), level) in row.iter_mut().zip(&def.dwellings).zip(1_u8..) {
        scope.reach(key)?;
        let id =
            objects.index.get(key.as_str()).copied().ok_or_else(|| {
                AdventureCompileError::UnknownObjectType(String::from(key.as_str()))
            })?;
        let invalid = |reason| AdventureCompileError::RandomDwelling {
            faction: name(),
            level,
            reason,
        };
        let Some(ObjectKind::Dwelling { creatures, .. }) =
            objects.types.get(usize::from(id.raw())).map(|ty| &ty.kind)
        else {
            return Err(invalid("its type is not a dwelling"));
        };
        let fits = |&creature: &CreatureTypeId| {
            !upgrades.contains(&creature)
                && core
                    .creature(creature)
                    .is_some_and(|info| info.faction == Some(faction) && info.level == level)
        };
        if !creatures.iter().any(fits) {
            return Err(invalid(
                "its dwelling has no creature of the faction and level that is no upgrade",
            ));
        }
        *slot = id;
    }
    tables.insert(faction, row);
    Ok(())
}

/// The creatures a random monster of these levels is drawn from (ADV-MON-003), in the core's
/// order: each creature whose level lies between them, inclusive, neither a war machine nor
/// excluded by a pack (`not_random_monsters`; the original draws among the creature ids 0 to 144
/// without the expansions' six, 132 to 137, survey `E08-battles.md` §1.4).
pub(crate) fn random_monsters<'a>(
    core: &'a Ruleset,
    excluded: &'a BTreeSet<CreatureTypeId>,
    [low, high]: [u8; 2],
) -> impl Iterator<Item = CreatureTypeId> + 'a {
    (0..core.creature_count())
        .filter_map(CreatureTypeId::from_index)
        .filter(move |&id| {
            core.creature(id).is_some_and(|c| {
                (low..=high).contains(&c.level) && !c.flags.contains(CreatureFlag::WarMachine)
            }) && !excluded.contains(&id)
        })
}

/// A kind with its references resolved: an unknown reference is an error of its own; an invalid
/// parameter is the inner error's reason.
fn compile_kind(
    scope: &Scope<'_>,
    index: &BTreeMap<String, ObjectTypeId>,
    def: &ObjectKindDef,
) -> Result<Result<ObjectKind, &'static str>, AdventureCompileError> {
    Ok(match def {
        ObjectKindDef::Pickup(PickupDef::Resource {
            resource,
            amount,
            multiplier,
        }) => {
            let resource = scope.resource(resource)?;
            check_amount(*amount, *multiplier).map(|()| {
                ObjectKind::Pickup(Pickup::Resource {
                    resource,
                    amount: *amount,
                    multiplier: *multiplier,
                })
            })
        }
        ObjectKindDef::Pickup(PickupDef::OneOf(keys)) => {
            let mut choices = Vec::with_capacity(keys.len());
            for key in keys {
                scope.reach(key)?;
                let id = index.get(key.as_str()).copied().ok_or_else(|| {
                    AdventureCompileError::UnknownObjectType(String::from(key.as_str()))
                })?;
                choices.push(id);
            }
            let distinct = choices.iter().collect::<BTreeSet<_>>().len() == choices.len();
            match (choices.is_empty(), distinct) {
                (true, _) => Err("one_of is empty"),
                (false, false) => Err("one_of names a type twice"),
                (false, true) => Ok(ObjectKind::Pickup(Pickup::OneOf(choices))),
            }
        }
        ObjectKindDef::Pickup(PickupDef::Paired {
            amount,
            resources,
            paired,
            multiplier,
        }) => {
            let list = resources
                .iter()
                .map(|r| scope.resource(r))
                .collect::<Result<Vec<_>, _>>()?;
            let paired = scope.resource(paired)?;
            let distinct = list.iter().collect::<BTreeSet<_>>().len() == list.len();
            match (
                check_amount(*amount, *multiplier),
                list.is_empty(),
                distinct,
            ) {
                (Err(reason), _, _) => Err(reason),
                (Ok(()), true, _) => Err("resources is empty"),
                (Ok(()), false, false) => Err("resources names a resource twice"),
                (Ok(()), false, true) => Ok(ObjectKind::Pickup(Pickup::Paired {
                    amount: *amount,
                    resources: list,
                    paired,
                    multiplier: *multiplier,
                })),
            }
        }
        ObjectKindDef::RevealTerrain { terrains, price } => {
            let mut set = BTreeSet::new();
            for key in terrains {
                set.insert(scope.terrain(key)?);
            }
            let mut costs = BTreeMap::new();
            for (key, amount) in price {
                costs.insert(scope.resource(key)?, *amount);
            }
            if terrains.is_empty() {
                Err("terrains is empty")
            } else if set.len() != terrains.len() {
                Err("terrains names a terrain twice")
            } else if costs.len() != price.len() {
                Err("price names a resource twice")
            } else if costs.values().any(|&a| !(1..=MAX_GAIN).contains(&a)) {
                Err("a price is 0 or above MAX_GAIN")
            } else {
                Ok(ObjectKind::RevealTerrain {
                    terrains: set.into_iter().collect(),
                    price: costs.into_iter().collect(),
                })
            }
        }
        ObjectKindDef::RevealArea { radius } => {
            radius_of(*radius).map(|radius| ObjectKind::RevealArea { radius })
        }
        ObjectKindDef::KeyTent { key } => check_key(*key).map(|key| ObjectKind::KeyTent { key }),
        ObjectKindDef::KeyGuard { key } => check_key(*key).map(|key| ObjectKind::KeyGuard { key }),
        ObjectKindDef::KeyGate { key } => check_key(*key).map(|key| ObjectKind::KeyGate { key }),
        ObjectKindDef::Monster { levels } => match levels {
            Some([low, high]) if !(1 <= *low && low <= high) => {
                Err("levels is not 1 <= low <= high")
            }
            _ => Ok(ObjectKind::Monster { levels: *levels }),
        },
        ObjectKindDef::Ground {
            battlefield,
            no_native,
        } => {
            scope.reach(battlefield)?;
            Ok(ObjectKind::Ground {
                battlefield: battlefield.clone(),
                no_native: *no_native,
            })
        }
        ObjectKindDef::Chest(def) => compile_chest(scope, def)?.map(ObjectKind::Chest),
        ObjectKindDef::Artifact { classes } => compile_artifact_classes(classes.as_ref())
            .map(|classes| ObjectKind::Artifact { classes }),
        ObjectKindDef::Scroll => Ok(ObjectKind::Scroll),
        ObjectKindDef::Gift(def) => compile_gift(scope, def)?.map(ObjectKind::Gift),
        ObjectKindDef::Shrine { level } => {
            if *level == 0 {
                Err("a Shrine's level is 0")
            } else {
                Ok(ObjectKind::Shrine { level: *level })
            }
        }
        ObjectKindDef::WitchHut { roe, roe_fixed } => {
            match (scope.skills(roe)?, scope.skills(roe_fixed)?) {
                (Ok(roe), Ok(roe_fixed)) => Ok(ObjectKind::WitchHut { roe, roe_fixed }),
                (Err(reason), _) | (_, Err(reason)) => Err(reason),
            }
        }
        ObjectKindDef::Scholar => Ok(ObjectKind::Scholar),
        ObjectKindDef::University { offers, price } => {
            match (compile_resources(scope, price)?, *offers) {
                (Err(reason), _) => Err(reason),
                (Ok(_), 0) => Err("a University offers nothing"),
                (Ok(price), offers) => Ok(ObjectKind::University { offers, price }),
            }
        }
        ObjectKindDef::Find(def) => compile_find(scope, def)?.map(ObjectKind::Find),
        ObjectKindDef::PandoraBox => Ok(ObjectKind::PandoraBox),
        ObjectKindDef::Event => Ok(ObjectKind::Event),
        ObjectKindDef::Pyramid(def) => compile_pyramid(scope, def)?.map(ObjectKind::Pyramid),
        ObjectKindDef::Message { leaves } => Ok(ObjectKind::Message { leaves: *leaves }),
        ObjectKindDef::SeaGround => Ok(ObjectKind::SeaGround),
        ObjectKindDef::Hole => Ok(ObjectKind::Hole),
        ObjectKindDef::Mine {
            resource,
            daily,
            battle_terrain,
        } => {
            let resource = scope.resource(resource)?;
            let battle_terrain = battle_terrain
                .as_ref()
                .map(|t| scope.terrain(t))
                .transpose()?;
            check_gain(*daily, "a mine's daily amount is 0 or above MAX_GAIN").map(|daily| {
                ObjectKind::Mine {
                    resource,
                    daily,
                    battle_terrain,
                }
            })
        }
        ObjectKindDef::AbandonedMine {
            guards,
            count,
            battle_terrain,
        } => {
            let guards = scope.creature(guards)?;
            let battle_terrain = battle_terrain
                .as_ref()
                .map(|t| scope.terrain(t))
                .transpose()?;
            if scope.war_machine(guards) {
                Err("an abandoned mine's guards are a war machine")
            } else if !(1 <= count[0] && count[0] <= count[1]) {
                Err("an abandoned mine's count is not 1 <= low <= high")
            } else {
                Ok(ObjectKind::AbandonedMine {
                    guards,
                    count: *count,
                    battle_terrain,
                })
            }
        }
        ObjectKindDef::Lighthouse { sea_points } => {
            if *sea_points == 0 {
                Err("a Lighthouse's sea points are 0")
            } else {
                Ok(ObjectKind::Lighthouse {
                    sea_points: *sea_points,
                })
            }
        }
        ObjectKindDef::Shipyard {
            price,
            boat_type,
            offsets,
        } => {
            let distinct = offsets.iter().collect::<BTreeSet<_>>().len() == offsets.len();
            match compile_resources(scope, price)? {
                Err(reason) => Err(reason),
                Ok(_) if offsets.is_empty() => Err("a Shipyard has no offsets"),
                Ok(_) if !distinct => Err("a Shipyard names an offset twice"),
                Ok(_) if offsets.contains(&(0, 0)) => Err("a Shipyard's offset is its entrance"),
                Ok(price) => Ok(ObjectKind::Shipyard {
                    price,
                    boat_type: *boat_type,
                    offsets: offsets.clone(),
                }),
            }
        }
        ObjectKindDef::Windmill { resources, amount } => {
            let list = resources
                .iter()
                .map(|r| scope.resource(r))
                .collect::<Result<BTreeSet<_>, _>>()?;
            if resources.is_empty() {
                Err("a Windmill's resources are empty")
            } else if list.len() != resources.len() {
                Err("a Windmill names a resource twice")
            } else if !(1 <= amount[0] && amount[0] <= amount[1] && amount[1] <= MAX_GAIN) {
                Err("a Windmill's amount is not 1 <= low <= high <= MAX_GAIN")
            } else {
                Ok(ObjectKind::Windmill {
                    resources: list.into_iter().collect(),
                    amount: *amount,
                })
            }
        }
        ObjectKindDef::WaterWheel {
            resource,
            first,
            later,
        } => {
            let resource = scope.resource(resource)?;
            let reason = "a Water Wheel's amount is 0 or above MAX_GAIN";
            check_gain(*first, reason).and_then(|first| {
                check_gain(*later, reason).map(|later| ObjectKind::WaterWheel {
                    resource,
                    first,
                    later,
                })
            })
        }
        ObjectKindDef::Garden { gifts } => {
            let mut list = Vec::with_capacity(gifts.len());
            for (resource, amount) in gifts {
                list.push((scope.resource(resource)?, *amount));
            }
            if list.is_empty() {
                Err("a Garden has no gifts")
            } else if list.iter().any(|&(_, a)| !(1..=MAX_GAIN).contains(&a)) {
                Err("a Garden's gift is 0 or above MAX_GAIN")
            } else {
                Ok(ObjectKind::Garden { gifts: list })
            }
        }
        ObjectKindDef::Dwelling {
            creatures,
            blocked,
            visitable,
        } => {
            let list = creatures
                .iter()
                .map(|c| scope.creature(c))
                .collect::<Result<Vec<_>, _>>()?;
            compile_dwelling(scope, list, blocked, visitable)
        }
        ObjectKindDef::RandomDwelling => Ok(ObjectKind::RandomDwelling),
        ObjectKindDef::Town { boat_offsets } => {
            let distinct = boat_offsets.iter().collect::<BTreeSet<_>>().len() == boat_offsets.len();
            if !distinct {
                Err("a town names a boat offset twice")
            } else if boat_offsets.contains(&(0, 0)) {
                Err("a town's boat offset is its entrance")
            } else {
                Ok(ObjectKind::Town {
                    boat_offsets: boat_offsets.clone(),
                })
            }
        }
        ObjectKindDef::RefugeeCamp { levels } => {
            let [low, high] = *levels;
            if 1 <= low && low <= high && usize::from(high) <= DWELLING_LEVELS {
                Ok(ObjectKind::RefugeeCamp { levels: *levels })
            } else {
                Err("a refugee camp's levels are not 1 <= low <= high <= DWELLING_LEVELS")
            }
        }
        ObjectKindDef::Monolith { channel, way } => Ok(ObjectKind::Monolith {
            channel: *channel,
            way: *way,
        }),
        ObjectKindDef::SubterraneanGate => Ok(ObjectKind::SubterraneanGate),
        ObjectKindDef::Whirlpool { divisor } => {
            if *divisor >= 2 {
                Ok(ObjectKind::Whirlpool { divisor: *divisor })
            } else {
                Err("a whirlpool's divisor is below 2")
            }
        }
        // rule: ADV-GAR-001
        ObjectKindDef::Garrison { anti_magic } => Ok(ObjectKind::Garrison {
            anti_magic: *anti_magic,
        }),
        // rule: ADV-BON-001
        ObjectKindDef::Bonus {
            mark,
            days,
            points,
            drain,
        } => {
            if *drain && *points > 0 {
                Err("a bonus both adds points and drains them")
            } else {
                Ok(ObjectKind::Bonus {
                    mark: *mark,
                    days: *days,
                    points: *points,
                    drain: *drain,
                })
            }
        }
        ObjectKindDef::FountainOfFortune { mark, values } => {
            let distinct = values.iter().collect::<BTreeSet<_>>().len() == values.len();
            if values.is_empty() {
                Err("a fountain of fortune has no values")
            } else if values.contains(&0) {
                Err("a fountain of fortune's value is 0")
            } else if !distinct {
                Err("a fountain of fortune names a value twice")
            } else {
                Ok(ObjectKind::FountainOfFortune {
                    mark: *mark,
                    values: values.clone(),
                })
            }
        }
        ObjectKindDef::MagicWell => Ok(ObjectKind::MagicWell),
        ObjectKindDef::MagicSpring => Ok(ObjectKind::MagicSpring),
        ObjectKindDef::Stables { points, from, to } => {
            let (from, to) = (scope.creature(from)?, scope.creature(to)?);
            if *points == 0 {
                Err("a Stables' points are 0")
            } else if from == to {
                Err("a Stables upgrades a creature to itself")
            } else if scope.war_machine(from) || scope.war_machine(to) {
                Err("a Stables' creature is a war machine")
            } else {
                Ok(ObjectKind::Stables {
                    points: *points,
                    from,
                    to,
                })
            }
        }
        ObjectKindDef::Sirens { mark, keep } => {
            let (numerator, denominator) = *keep;
            if denominator == 0 || numerator > denominator {
                Err("a Sirens' keep is not numerator <= denominator, denominator from 1")
            } else {
                Ok(ObjectKind::Sirens {
                    mark: *mark,
                    keep: *keep,
                })
            }
        }
        ObjectKindDef::Bank(def) => compile_bank(scope, def)?.map(ObjectKind::Bank),
        // rule: ADV-VIS-007, ADV-VIS-008
        ObjectKindDef::Tavern => Ok(ObjectKind::Tavern),
        ObjectKindDef::DenOfThieves => Ok(ObjectKind::DenOfThieves),
        ObjectKindDef::Market(def) => compile_market(def).map(ObjectKind::Market),
        ObjectKindDef::Altar(def) => compile_altar(scope, def)?.map(ObjectKind::Altar),
        ObjectKindDef::HillFort(def) => compile_hill_fort(def).map(ObjectKind::HillFort),
        ObjectKindDef::Prison => Ok(ObjectKind::Prison),
        ObjectKindDef::Empty => Ok(ObjectKind::Empty),
        ObjectKindDef::Obelisk => Ok(ObjectKind::Obelisk),
        ObjectKindDef::Sanctuary => Ok(ObjectKind::Sanctuary),
        ObjectKindDef::SeerHut => Ok(ObjectKind::SeerHut),
        ObjectKindDef::QuestGuard => Ok(ObjectKind::QuestGuard),
        // rule: ADV-INF-012
        ObjectKindDef::EyeOfTheMagi => Ok(ObjectKind::EyeOfTheMagi),
        ObjectKindDef::HutOfTheMagi { radius } => {
            radius_of(*radius).map(|radius| ObjectKind::HutOfTheMagi { radius })
        }
        ObjectKindDef::CoverOfDarkness { radius } => {
            radius_of(*radius).map(|radius| ObjectKind::CoverOfDarkness { radius })
        }
        ObjectKindDef::WarMachineFactory(def) => {
            compile_factory(scope, def)?.map(ObjectKind::WarMachineFactory)
        }
    })
}

/// A dwelling's kind (E08 T93a, increment 10's design note §1, §2), its guards left empty for
/// [`derive_dwelling_guards`]: one to four distinct creatures, none a war machine, each with a
/// growth; its cells within the block, each list distinct, at least one visitable; its shift
/// the free run of the bottom row from the anchor leftwards.
fn compile_dwelling(
    scope: &Scope<'_>,
    creatures: Vec<CreatureTypeId>,
    blocked: &[(u8, u8)],
    visitable: &[(u8, u8)],
) -> Result<ObjectKind, &'static str> {
    // rule: ADV-DWL-001
    let distinct = creatures.iter().collect::<BTreeSet<_>>().len() == creatures.len();
    let growth = |c| scope.core.creature(c).map_or(0, |info| info.growth);
    if !(1..=MAX_DWELLING_CREATURES).contains(&creatures.len()) {
        return Err("a dwelling's creatures are not 1 to 4");
    }
    if !distinct {
        return Err("a dwelling names a creature twice");
    }
    if creatures.iter().any(|&c| scope.war_machine(c)) {
        return Err("a dwelling's creature is a war machine");
    }
    if creatures.iter().any(|&c| growth(c) == 0) {
        return Err("a dwelling's creature has no growth");
    }
    let blocked = cells(blocked)?;
    let visitable = cells(visitable)?;
    if visitable == TileMask::default() {
        return Err("a dwelling has no visitable cell");
    }
    let shift = (0..TileMask::COLUMNS)
        .take_while(|&column| !blocked.contains(column, 0) && !visitable.contains(column, 0))
        .last()
        .map_or(0, |column| column + 1);
    Ok(ObjectKind::Dwelling {
        creatures,
        blocked,
        visitable,
        guards: Vec::new(),
        shift,
    })
}

/// A dwelling's cells as a mask (E08 T93a): each within the block, none twice.
fn cells(list: &[(u8, u8)]) -> Result<TileMask, &'static str> {
    let mut bits = 0_u64;
    for &(column, row) in list {
        if column >= TileMask::COLUMNS || row >= TileMask::ROWS {
            return Err("a dwelling's cell is outside the 8 by 6 block");
        }
        let bit = 1_u64 << (u32::from(row) * u32::from(TileMask::COLUMNS) + u32::from(column));
        if bits & bit != 0 {
            return Err("a dwelling names a cell twice");
        }
        bits |= bit;
    }
    Ok(TileMask::from_bits(bits))
}

/// An amount from 1 to [`MAX_GAIN`] (E08 T83a), else `reason`.
fn check_gain(amount: u32, reason: &'static str) -> Result<u32, &'static str> {
    if (1..=MAX_GAIN).contains(&amount) {
        Ok(amount)
    } else {
        Err(reason)
    }
}

/// An amount's bounds: from 1 to [`MAX_PICKUP_AMOUNT`], in order; the largest amount times the
/// multiplier within [`MAX_GAIN`].
fn check_amount([low, high]: [u32; 2], multiplier: NonZeroU32) -> Result<(), &'static str> {
    if !(1 <= low && low <= high && high <= MAX_PICKUP_AMOUNT) {
        Err("amount is not 1 <= low <= high <= MAX_PICKUP_AMOUNT")
    } else if MAX_PICKUP_AMOUNT
        .checked_mul(multiplier.get())
        .is_none_or(|g| g > MAX_GAIN)
    {
        Err("MAX_PICKUP_AMOUNT times the multiplier is above MAX_GAIN")
    } else {
        Ok(())
    }
}

/// A radius of at least 1 (an observatory's, a Hut of the Magi's, a Cover of Darkness's).
fn radius_of(radius: u8) -> Result<u8, &'static str> {
    if radius == 0 {
        Err("radius is 0")
    } else {
        Ok(radius)
    }
}

fn check_key(key: u8) -> Result<u8, &'static str> {
    if key < KEY_COLOURS {
        Ok(key)
    } else {
        Err("key is not below KEY_COLOURS")
    }
}

impl CanonicalHash for ObjectType {
    /// Key, name, visit (0 enter, 1 neighbour), from above, since part v20 the kind mark, then
    /// the kind: its tag (0 pickup,
    /// 1 reveal terrain, 2 reveal area, 3 key tent, 4 key guard, 5 key gate; since part v7 6
    /// monster, 7 ground; since part v12 8 chest, 9 artifact, 10 scroll, 11 gift, 12 Shrine,
    /// 13 Witch Hut, 14 Scholar, 15 University, 16 find, 17 Pandora's Box, 18 event, 19 Pyramid;
    /// since part v13 20 message, 21 ground of the sea, 22 hole; since part v14 23 mine, 24
    /// abandoned mine, 25 Lighthouse, 26 Shipyard, 27 Windmill, 28 Water Wheel, 29 Garden; since
    /// part v16 30 dwelling, 31 random dwelling, 32 Refugee Camp; since part v17 33 town; since
    /// part v18 34 monolith, 35 Subterranean Gate, 36 Whirlpool; since part v20 37 garrison, 38
    /// bonus, 39 Fountain of Fortune, 40 Magic Well, 41 Magic Spring, 42 Stables, 43 Sirens; since
    /// part v21 44 creature bank; since part v22 45 Tavern, 46 Den of Thieves; since part v23 47
    /// market, 48 Altar of Sacrifice, 49 Hill Fort, 50 War Machine Factory; since part v25 51
    /// Prison, 52 empty; since part v29 53 Obelisk; since part v30 54 Sanctuary; since part v32
    /// 55 Seer's Hut, 56 Quest Guard; since part v34 57 Eye of the Magi, 58 Hut of the Magi, 59
    /// Cover of Darkness) and parameters (a pickup's own tag, 0 resource, 1 one of, 2
    /// paired, then its fields in order; a monster's levels as 0 for none, else 1, low, high; a
    /// ground's battlefield key, since part v10 whether it takes the native price away; an
    /// artifact's classes as 0 for none, else 1 and the classes; a Witch Hut's two skill lists; a
    /// University's offers and price; a
    /// message's whether it leaves; a mine's and an abandoned mine's battle terrain as 0 for none,
    /// else 1 and the terrain; a Shipyard's price, boat type and offsets as length and each column
    /// and row; since part v19 a town's boat offsets as a Shipyard's; a Garden's gifts as a price; a dwelling's creatures as length and handles, its
    /// blocked and visitable masks' bits, its guards as length and each creature and count, its
    /// shift; a Refugee Camp's low and high level; a monolith's channel and way as 0 entrance,
    /// 1 exit, 2 two-way; a Whirlpool's divisor; a garrison's anti-magic flag; a bonus's mark, its
    /// seven days' morale and luck, its points and drain; a Fountain of Fortune's mark and values
    /// as length and each; a Stables' points and creatures; a Sirens' mark and keep as numerator
    /// and denominator; a creature bank's as [`Bank`]'s hash says; a market's, an Altar's and a
    /// factory's as their hashes say; a Hill Fort's seven percents; a Hut of the Magi's and a
    /// Cover of Darkness's radius; the others' fields in order).
    fn hash_into(&self, h: &mut StateHasher) {
        self.key.as_str().hash_into(h);
        self.name.as_str().hash_into(h);
        h.write_u8(match self.visit {
            Visit::Enter => 0,
            Visit::Neighbour => 1,
        });
        h.write_u8(u8::from(self.from_above));
        h.write_bool(self.kind_mark);
        match &self.kind {
            ObjectKind::Pickup(pickup) => {
                h.write_u8(0);
                pickup.hash_into(h);
            }
            ObjectKind::RevealTerrain { terrains, price } => {
                h.write_u8(1);
                terrains.hash_into(h);
                h.write_len(price.len());
                for (resource, amount) in price {
                    resource.hash_into(h);
                    h.write_u32(*amount);
                }
            }
            ObjectKind::RevealArea { radius } => {
                h.write_u8(2);
                h.write_u8(*radius);
            }
            ObjectKind::KeyTent { key } => {
                h.write_u8(3);
                h.write_u8(*key);
            }
            ObjectKind::KeyGuard { key } => {
                h.write_u8(4);
                h.write_u8(*key);
            }
            ObjectKind::KeyGate { key } => {
                h.write_u8(5);
                h.write_u8(*key);
            }
            ObjectKind::Monster { levels } => {
                h.write_u8(6);
                match levels {
                    None => h.write_u8(0),
                    Some([low, high]) => {
                        h.write_u8(1);
                        h.write_u8(*low);
                        h.write_u8(*high);
                    }
                }
            }
            ObjectKind::Ground {
                battlefield,
                no_native,
            } => {
                h.write_u8(7);
                battlefield.as_str().hash_into(h);
                h.write_bool(*no_native);
            }
            ObjectKind::Chest(chest) => {
                h.write_u8(8);
                chest.hash_into(h);
            }
            ObjectKind::Artifact { classes } => {
                h.write_u8(9);
                match classes {
                    None => h.write_u8(0),
                    Some(classes) => {
                        h.write_u8(1);
                        hash_classes(classes, h);
                    }
                }
            }
            ObjectKind::Scroll => h.write_u8(10),
            ObjectKind::Gift(gift) => {
                h.write_u8(11);
                gift.hash_into(h);
            }
            ObjectKind::Shrine { level } => {
                h.write_u8(12);
                h.write_u8(*level);
            }
            ObjectKind::WitchHut { roe, roe_fixed } => {
                h.write_u8(13);
                roe.hash_into(h);
                roe_fixed.hash_into(h);
            }
            ObjectKind::Scholar => h.write_u8(14),
            ObjectKind::University { offers, price } => {
                h.write_u8(15);
                h.write_u8(*offers);
                hash_resources(price, h);
            }
            ObjectKind::Find(find) => {
                h.write_u8(16);
                find.hash_into(h);
            }
            ObjectKind::PandoraBox => h.write_u8(17),
            ObjectKind::Event => h.write_u8(18),
            ObjectKind::Pyramid(pyramid) => {
                h.write_u8(19);
                pyramid.hash_into(h);
            }
            ObjectKind::Message { leaves } => {
                h.write_u8(20);
                h.write_bool(*leaves);
            }
            ObjectKind::SeaGround => h.write_u8(21),
            ObjectKind::Hole => h.write_u8(22),
            ObjectKind::Mine {
                resource,
                daily,
                battle_terrain,
            } => {
                h.write_u8(23);
                resource.hash_into(h);
                h.write_u32(*daily);
                hash_terrain(*battle_terrain, h);
            }
            ObjectKind::AbandonedMine {
                guards,
                count,
                battle_terrain,
            } => {
                h.write_u8(24);
                guards.hash_into(h);
                h.write_u32(count[0]);
                h.write_u32(count[1]);
                hash_terrain(*battle_terrain, h);
            }
            ObjectKind::Lighthouse { sea_points } => {
                h.write_u8(25);
                h.write_u32(*sea_points);
            }
            ObjectKind::Shipyard {
                price,
                boat_type,
                offsets,
            } => {
                h.write_u8(26);
                hash_resources(price, h);
                h.write_u8(*boat_type);
                h.write_len(offsets.len());
                for &(column, row) in offsets {
                    h.write_i32(i32::from(column));
                    h.write_i32(i32::from(row));
                }
            }
            ObjectKind::Windmill { resources, amount } => {
                h.write_u8(27);
                resources.hash_into(h);
                h.write_u32(amount[0]);
                h.write_u32(amount[1]);
            }
            ObjectKind::WaterWheel {
                resource,
                first,
                later,
            } => {
                h.write_u8(28);
                resource.hash_into(h);
                h.write_u32(*first);
                h.write_u32(*later);
            }
            ObjectKind::Garden { gifts } => {
                h.write_u8(29);
                hash_resources(gifts, h);
            }
            ObjectKind::Dwelling {
                creatures,
                blocked,
                visitable,
                guards,
                shift,
            } => {
                h.write_u8(30);
                creatures.hash_into(h);
                h.write_u64(blocked.bits());
                h.write_u64(visitable.bits());
                h.write_len(guards.len());
                for (creature, count) in guards {
                    creature.hash_into(h);
                    h.write_u32(*count);
                }
                h.write_u8(*shift);
            }
            ObjectKind::RandomDwelling => h.write_u8(31),
            ObjectKind::RefugeeCamp {
                levels: [low, high],
            } => {
                h.write_u8(32);
                h.write_u8(*low);
                h.write_u8(*high);
            }
            ObjectKind::Town { boat_offsets } => {
                h.write_u8(33);
                h.write_len(boat_offsets.len());
                for &(column, row) in boat_offsets {
                    h.write_i32(i32::from(column));
                    h.write_i32(i32::from(row));
                }
            }
            ObjectKind::Monolith { channel, way } => {
                h.write_u8(34);
                h.write_u8(*channel);
                h.write_u8(match way {
                    MonolithWay::Entrance => 0,
                    MonolithWay::Exit => 1,
                    MonolithWay::TwoWay => 2,
                });
            }
            ObjectKind::SubterraneanGate => h.write_u8(35),
            ObjectKind::Whirlpool { divisor } => {
                h.write_u8(36);
                h.write_u32(*divisor);
            }
            ObjectKind::Garrison { anti_magic } => {
                h.write_u8(37);
                h.write_bool(*anti_magic);
            }
            ObjectKind::Bonus {
                mark,
                days,
                points,
                drain,
            } => {
                h.write_u8(38);
                h.write_u8(*mark);
                for &(morale, luck) in days {
                    h.write_i32(i32::from(morale));
                    h.write_i32(i32::from(luck));
                }
                h.write_u32(*points);
                h.write_bool(*drain);
            }
            ObjectKind::FountainOfFortune { mark, values } => {
                h.write_u8(39);
                h.write_u8(*mark);
                h.write_len(values.len());
                for &value in values {
                    h.write_i32(i32::from(value));
                }
            }
            ObjectKind::MagicWell => h.write_u8(40),
            ObjectKind::MagicSpring => h.write_u8(41),
            ObjectKind::Stables { points, from, to } => {
                h.write_u8(42);
                h.write_u32(*points);
                from.hash_into(h);
                to.hash_into(h);
            }
            ObjectKind::Sirens {
                mark,
                keep: (numerator, denominator),
            } => {
                h.write_u8(43);
                h.write_u8(*mark);
                h.write_u32(*numerator);
                h.write_u32(*denominator);
            }
            ObjectKind::Bank(bank) => {
                h.write_u8(44);
                bank.hash_into(h);
            }
            ObjectKind::Tavern => h.write_u8(45),
            ObjectKind::DenOfThieves => h.write_u8(46),
            ObjectKind::Market(market) => {
                h.write_u8(47);
                market.hash_into(h);
            }
            ObjectKind::Altar(altar) => {
                h.write_u8(48);
                altar.hash_into(h);
            }
            ObjectKind::HillFort(fort) => {
                h.write_u8(49);
                fort.gold.iter().for_each(|&p| h.write_u8(p));
            }
            ObjectKind::WarMachineFactory(factory) => {
                h.write_u8(50);
                factory.hash_into(h);
            }
            ObjectKind::Prison => h.write_u8(51),
            ObjectKind::Empty => h.write_u8(52),
            ObjectKind::Obelisk => h.write_u8(53),
            ObjectKind::Sanctuary => h.write_u8(54),
            ObjectKind::SeerHut => h.write_u8(55),
            ObjectKind::QuestGuard => h.write_u8(56),
            ObjectKind::EyeOfTheMagi => h.write_u8(57),
            ObjectKind::HutOfTheMagi { radius } => {
                h.write_u8(58);
                h.write_u8(*radius);
            }
            ObjectKind::CoverOfDarkness { radius } => {
                h.write_u8(59);
                h.write_u8(*radius);
            }
        }
    }
}

/// A battle terrain as 0 for none, else 1 and the terrain (E08 T83a).
fn hash_terrain(terrain: Option<TerrainId>, h: &mut StateHasher) {
    match terrain {
        None => h.write_u8(0),
        Some(terrain) => {
            h.write_u8(1);
            terrain.hash_into(h);
        }
    }
}

impl CanonicalHash for Pickup {
    fn hash_into(&self, h: &mut StateHasher) {
        match self {
            Self::Resource {
                resource,
                amount,
                multiplier,
            } => {
                h.write_u8(0);
                resource.hash_into(h);
                h.write_u32(amount[0]);
                h.write_u32(amount[1]);
                h.write_u32(multiplier.get());
            }
            Self::OneOf(choices) => {
                h.write_u8(1);
                choices.hash_into(h);
            }
            Self::Paired {
                amount,
                resources,
                paired,
                multiplier,
            } => {
                h.write_u8(2);
                h.write_u32(amount[0]);
                h.write_u32(amount[1]);
                resources.hash_into(h);
                paired.hash_into(h);
                h.write_u32(multiplier.get());
            }
        }
    }
}
