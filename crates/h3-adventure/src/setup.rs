//! The adventure context's setup (ADR-0015 point 4, E08 T5a): plain owned data an adventure state
//! is built and validated from, as a battle is from `BattleSetup`. A map is imported into it
//! (`h3-map`) through `h3-game`'s whole-game setup; tests build it in code. A setup satisfies
//! every invariant commands keep, checked by the same functions the commands use (one check per
//! invariant), so a map cannot start a state that play could not reach (`docs/06-security.md`,
//! "Untrusted files").

use alloc::vec::Vec;
use core::fmt;

use alloc::boxed::Box;

use h3_content::{
    ArtifactTypeId, CreatureTypeId, FactionId, Formation, HeroTypeId, ResourceId, SkillId, SpellId,
    TerrainId,
};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::{ArtifactInstance, HeroReward, ScholarGift};

use crate::ruleset::{ObjectTypeId, RiverId, RoadId};

/// A tile's coordinates: the column and row from the top left, and the level (0 the surface,
/// 1 the underground).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pos {
    /// Column.
    pub x: u16,
    /// Row.
    pub y: u16,
    /// Level.
    pub level: u8,
}

impl Pos {
    /// The tile at column `x`, row `y` of level `level`.
    pub const fn new(x: u16, y: u16, level: u8) -> Self {
        Self { x, y, level }
    }
}

/// What a tile holds that never changes after setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TileSetup {
    /// The terrain (a core terrain; how it is crossed is the adventure part's).
    pub terrain: TerrainId,
    /// The road on the tile, if any.
    pub road: Option<RoadId>,
    /// The river on the tile, if any.
    pub river: Option<RiverId>,
    /// Whether the tile is land on the coast: the map file's flag (`docs/formats/h3m.md`), which
    /// the game reads for a battle there (GAM-BAT-001, E08 T19a: the coast's terrain and
    /// battlefield; survey `E04c-battlefields.md` §4).
    pub coast: bool,
}

/// A set of tiles relative to an object's anchor, its bottom right tile (ADV-OBJ-001): the bit
/// `8 × row + column` stands for the tile `column` columns left of and `row` rows above the
/// anchor, in a block of [`TileMask::COLUMNS`] by [`TileMask::ROWS`] tiles, the original's
/// object template (the bit is the mask's character in `Objects.txt`, anchor first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TileMask(u64);

impl TileMask {
    /// Columns of the block.
    pub const COLUMNS: u8 = 8;
    /// Rows of the block.
    pub const ROWS: u8 = 6;
    /// The bits a mask may hold.
    const ALL: u64 = (1 << (Self::COLUMNS as u32 * Self::ROWS as u32)) - 1;

    /// The mask of these bits; bits beyond the block are dropped.
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits & Self::ALL)
    }

    /// The bits.
    pub const fn bits(self) -> u64 {
        self.0
    }

    /// Whether the tile `column` columns left of and `row` rows above the anchor is in the mask.
    pub const fn contains(self, column: u8, row: u8) -> bool {
        column < Self::COLUMNS
            && row < Self::ROWS
            && self.0 >> (row as u32 * Self::COLUMNS as u32 + column as u32) & 1 == 1
    }

    /// The tiles of the mask as `(column, row)` offsets from the anchor, row by row.
    pub fn offsets(self) -> impl Iterator<Item = (u8, u8)> {
        (0..Self::ROWS)
            .flat_map(|row| (0..Self::COLUMNS).map(move |column| (column, row)))
            .filter(move |&(column, row)| self.contains(column, row))
    }
}

/// An object on the map as the setup places it. Its anchor may lie past the map's right or bottom
/// edge (the map editor lets objects stick out); the tiles of its footprint off the map are
/// ignored (ADV-OBJ-001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSetup {
    /// The object's bottom right tile, which its masks are relative to.
    pub anchor: Pos,
    /// The tiles no hero enters (ADV-OBJ-001).
    pub blocked: TileMask,
    /// The tiles a hero visits it from (ADV-OBJ-001).
    pub visitable: TileMask,
    /// Its object type (ADV-OBJ-002); none for a blocker, which blocks its blocked and its
    /// visitable tiles and is never visited (ADR-0016 point 4).
    pub object_type: Option<ObjectTypeId>,
    /// The amount the map fixes for a pickup whose type takes one
    /// ([`crate::ObjectType::takes_amount`]), before the type's multiplier: from 1 to
    /// [`crate::MAX_PICKUP_AMOUNT`]. None draws it when the game is built.
    pub amount: Option<u32>,
    /// The tiles its picture is drawn on beyond its blocked and visitable ones (E08 T20a2a): a
    /// special ground's, its picture's width to the left and height upwards, the tiles it lies on
    /// (ADV-GRD-001); empty for every other object, whose pictures no rule reads.
    pub drawn: TileMask,
    /// A wandering monster's data, exactly for an object whose type is a monster (ADV-MON-001,
    /// E08 T20a2a).
    pub monster: Option<MonsterSetup>,
    /// A guarded pile's guards (ADV-PIK-004, E08 T21a): only for a pile, a random one included; a
    /// pile without guards has none (the map's empty guards record is a plain pile).
    pub guards: Option<Guards>,
    /// What it is among a battle's surroundings (GAM-BAT-011, E08 T54): the map's class, for the
    /// battlefield picture's variant ([`crate::AdventureState::background`]).
    pub scenery: Scenery,
    /// The original's class of it once its map is loaded and its random objects are drawn, 0 where
    /// the setup gives none: a random dwelling's is settled by its draw ([`DWELLING_CLASS`]). No
    /// rule of the game reads it, only the computer player's Grail target (CPU-STA-009).
    pub class: u16,
    /// What the map puts in an object of increment 7's kinds (E08 T61a; increment 7's design note
    /// §7): exactly the shape its type's kind takes ([`Holds`]), nothing for every other object.
    pub holds: Holds,
    /// Its owner at the start (ADV-OWN-002, E08 T83a; increment 9's design note §4): only on an
    /// ownable object ([`crate::ObjectKind::ownable`]), a player of the game; none is neutral.
    /// The state's owners come with T83b.
    pub owner: Option<PlayerId>,
}

/// What the map puts in an object of increment 7's kinds (E08 T61a; increment 7's design note §7 in
/// `E08-log.md`), checked against its type's kind when the game is built; what
/// the build draws comes beside it (T61b).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Holds {
    /// Nothing: every other kind, and the kinds whose contents are drawn (a chest, a random
    /// artifact, a gift, a University, a find, the Pyramid).
    #[default]
    Nothing,
    /// A placed artifact's (ADV-PIK-006: the template's subclass, no spell) or a Spell Scroll's
    /// (ADV-PIK-008: the Spell Scroll with the map's spell), as a hero would hold it
    /// (`h3_heroes::validate_artifact`).
    Artifact(ArtifactInstance),
    /// A Shrine's spell (ADV-TCH-004): a hero spell of the ruleset; none drawn when the game is
    /// built.
    Spell(Option<SpellId>),
    /// A Witch Hut's skills, the map's mask (ADV-TCH-005): distinct skills of the ruleset; none
    /// on an RoE map, whose huts take their type's skills by the profile (A-21).
    Skills(Option<Vec<SkillId>>),
    /// A Scholar's gift (ADV-TCH-006): a skill or hero spell of the ruleset; none drawn when the
    /// game is built.
    Gift(Option<ScholarGift>),
    /// Pandora's Box's rewards (ADV-PIK-013).
    Record(Box<RewardRecord>),
    /// An event (ADV-OBJ-007).
    Event(Box<EventSetup>),
    /// An abandoned mine's resources, the map's set it draws its resource among when the game is
    /// built (ADV-MIN-003, E08 T83a): distinct resources of the ruleset, at least one, in the
    /// core's order.
    Resources(Vec<ResourceId>),
    /// A random dwelling's faction set and level range (ADV-DWL-005, E08 T93b; increment 10's
    /// design note §5), which it resolves among when the game is built: distinct core factions in
    /// the core's order, each with a `[[random_dwelling]]` table
    /// ([`crate::AdventureRuleset::random_dwelling`]), and the lowest and highest level, 1-based
    /// and inclusive, `1 <= lowest <= highest <=` [`crate::DWELLING_LEVELS`].
    RandomDwelling {
        /// The factions it may become one of.
        factions: Vec<FactionId>,
        /// The lowest and the highest level it may take.
        levels: (u8, u8),
    },
    /// A random dwelling tied to a town (ADV-DWL-005, E09 T11; classes 216 and 217 whose identifier
    /// a town of the map has): the town whose faction it takes when the game is built
    /// ([`AdventureSetup::town_factions`], the original's `random_dwellings_resolve` 0x502B60), a
    /// town of the static map by its `TownId`, and its level range as
    /// [`Holds::RandomDwelling`]'s; it then draws its level and becomes that faction's dwelling
    /// as a random dwelling with a set does.
    LinkedDwelling {
        /// The town whose faction it takes.
        town: TownId,
        /// The lowest and the highest level it may take.
        levels: (u8, u8),
    },
    /// A town's (E09 T8a1, the town epic's design note §8): its garrison's formation in battle,
    /// the map's byte, which a battle reads when the garrison defends alone (*agent's call*).
    Town {
        /// The garrison's formation.
        formation: Formation,
    },
    /// A map garrison's (ADV-GAR-001, E08 T113b; increment 12's design note §4, §5): its army as
    /// the map gives it, stacks by slot (a count of 0 an empty slot, so none at all is an empty
    /// garrison), valid as an army's but for none at all, no war machine; and whether its troops
    /// may be taken out (the map's byte from AB on, true on an RoE map; the original keeps it
    /// through a capture, survey `E08-garrisons-bonuses.md` §5). Its army as it stands is what
    /// its last battle left, else this one (`AdventureState::garrison_army`, E08 T114a1); its
    /// owner is the object's ([`ObjectSetup::owner`]).
    Garrison {
        /// The troops.
        army: Vec<ArmyStack>,
        /// Whether the troops may be taken out.
        removable: bool,
    },
    /// A Seer's Hut's or a Quest Guard's quest (ADV-QST-001; E12 T14a, E12's increment 2 design
    /// note §18): its mission, its deadline and a hut's reward, valid as [`QuestSetup`] says. An
    /// object of either kind holding [`Holds::Nothing`] has no quest: a hut tells its empty
    /// message (an RoE hut without an artifact, a hut whose quest the map gives none), a guard
    /// never leaves (E12 T15).
    Quest(Box<QuestSetup>),
}

/// A quest as the map gives it (ADV-QST-001; E12 T14a, E12's increment 2 design note §18, ADR-0016
/// point 1's static part): what its object holds ([`Holds::Quest`]); what the quest stands at in
/// play (still held, the players whose heroes visited it, a defeat mission's record) is the
/// state's. The map's three texts (the first visit's, the next visits', the completion's) are the
/// map's (`h3_map::texts`), not the engine's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestSetup {
    /// What the visiting hero must meet (ADV-QST-002).
    pub mission: Mission,
    /// The last day on which the quest may be completed, counted from 1 (ADV-QST-006: the
    /// calendar's day above it, it has expired; 0 has expired at the start); none has no deadline
    /// (every shipped map's).
    pub deadline: Option<u32>,
    /// A Seer's Hut's reward (ADV-QST-005, §22): a reward record of exactly one part
    /// ([`RewardRecord::parts`]), valid as a Pandora's Box's; none for a reward of nothing, and
    /// always none for a Quest Guard.
    pub reward: Option<RewardRecord>,
}

/// A quest's mission (ADV-QST-002; E12 T14a, E12's increment 2 design note §19): the format's codes
/// 1 to 9, each as the setup holds it. A list holds no duplicate and every amount fits the
/// original's signed reads (E12 decision 47: the import refuses the other forms). A list may be
/// empty, as the format's count allows: the original's artifacts and creatures checks then never
/// pass (0x56F800 and 0x570760 ask for a non-empty list), a resources check always does. The
/// check on a visiting hero is [`QuestSetup::met`] (E12 T14b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mission {
    /// 1: the hero's level at least this, at most `i32::MAX`.
    Level(u32),
    /// 2: the hero's primary skills as shown at least these, in [`h3_heroes::PrimarySkill`]
    /// order, each at most 127.
    Primary([u8; 4]),
    /// 3: a hero defeated: the setup's placed hero by its `HeroId` (as the scenario's goal 5, its
    /// index among the game's heroes: the record the build places or draws, whose type the
    /// defeats match), none when the map's identifier names no placed hero (a quest nothing
    /// meets, E12 decision 47). Checked at the build (ADV-QST-009, E12 T14b, §24).
    DefeatHero(Option<HeroId>),
    /// 4: a monster defeated: a wandering monster of the static map by its object index (a random
    /// monster's object, whose creature the build draws in place), none when the map's identifier
    /// names none (as [`Self::DefeatHero`]'s; checked at the build, ADV-QST-009).
    DefeatMonster(Option<u32>),
    /// 5: these artifacts held, each worn or in the backpack: distinct types of the ruleset a hero
    /// may hold without a spell (never the Spell Scroll), none a war machine.
    Artifacts(Vec<ArtifactTypeId>),
    /// 6: these creatures in the hero's army, each type's count at least the listed one: distinct
    /// creatures of the ruleset, none a war machine, each count from 1 to `i32::MAX`.
    Creatures(Vec<(CreatureTypeId, u32)>),
    /// 7: the owner's resources at least these: distinct resources of the ruleset in the core's
    /// order, each amount from 1 to `i32::MAX`.
    Resources(Vec<(ResourceId, u32)>),
    /// 8: a hero of this type, the ruleset's.
    Hero(HeroTypeId),
    /// 9: a hero of this player, one of the game's.
    Player(PlayerId),
}

/// A reward record (ADV-RWD-001, E08 T61a; survey `E08-rewards.md` §7.1, increment 7's design note
/// §7): what a Pandora's Box or an event gives, as the map stores it, every part optional. One per
/// object, with no bound on their number (A-19 not reproduced, E08 decision 133).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RewardRecord {
    /// The hero's half (HER-CHG-003; `h3_heroes::grant`): its skills of the ruleset at Basic to
    /// Expert, its artifacts and hero spells the ruleset's.
    pub hero: HeroReward,
    /// The resources: distinct resources of the ruleset, each amount not 0 (negative a loss).
    pub resources: Vec<(ResourceId, i32)>,
    /// The creatures, stacks by slot: valid as an army's but for none at all (no war machine;
    /// the import refuses more stacks than an army's slots, A-24).
    pub creatures: Vec<ArmyStack>,
}

impl RewardRecord {
    /// How many parts it gives (E12 T14a; a Seer's reward holds exactly one, E12's increment 2
    /// design note §22): the experience and the spell points, the morale and the luck each one
    /// part when not 0, each primary skill above 0, each secondary skill, artifact, spell,
    /// resource and stack one.
    pub fn parts(&self) -> usize {
        let hero = &self.hero;
        let some = |given: bool| usize::from(given);
        some(hero.experience != 0)
            + hero.primary.iter().filter(|&&value| value > 0).count()
            + hero.skills.len()
            + some(hero.mana != 0)
            + some(hero.morale != 0)
            + some(hero.luck != 0)
            + hero.artifacts.len()
            + hero.spells.len()
            + self.resources.len()
            + self.creatures.len()
    }
}

/// An event as the map gives it (ADV-OBJ-007, E08 T61a; survey `E08-rewards.md` §7.3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EventSetup {
    /// What it gives.
    pub record: RewardRecord,
    /// The colours it fires for, a bit per colour (bit 0 red).
    pub colours: u8,
    /// Whether it fires for a player that is not human too (the map's computer flag).
    pub computer: bool,
    /// Whether it leaves the map after it fires.
    pub remove: bool,
}

/// The original's class of a dwelling of one creature.
pub(crate) const DWELLING_CLASS: u16 = 17;

/// The original's class of a dwelling of several creatures (the Elemental Conflux, the Golem
/// Factory).
pub(crate) const DWELLINGS_CLASS: u16 = 20;

/// The original's class of a wandering monster.
pub(crate) const MONSTER_CLASS: u16 = 54;

/// The original's class of a town.
pub(crate) const TOWN_CLASS: u16 = 98;

/// The original's class of a dug Hole.
pub(crate) const HOLE_CLASS: u16 = 124;

/// What an object is among a battle's surroundings, by its class on the map (GAM-BAT-011, E08
/// T54): the original records one object per tile (0x505610) and picks the battlefield picture's
/// variant by the trees, mountains and dead vegetation the tiles around a battle record
/// (0x41ADB0). No rule but that picture reads it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Scenery {
    /// Any other class.
    #[default]
    Other,
    /// An ownable class (the original's 0x40FCA0: creature generators, a garrison, a lighthouse,
    /// a mine, a shipyard, a town or a random one): a tile it blocks records it before any other
    /// object blocking the tile.
    Ownable,
    /// A tree-like decoration (brush, bushes, oaks, pines, willows, yucca trees, trees).
    Tree,
    /// A mountain-like decoration (a hill, a mound, a mountain, an outcropping, a volcanic vent, a
    /// volcano).
    Mountain,
    /// Dead vegetation.
    DeadVegetation,
}

/// A guarded pile's guards as the map gives them (ADV-PIK-004, E08 T21a): the stacks that defend
/// it, unsplit, and whether its message asks the visitor first (the message's text is
/// presentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guards {
    /// The stacks by slot: at least one, in distinct slots below the army slots, each with
    /// creatures, of a creature the ruleset knows and no war machine (as a hero's army,
    /// [`ArmyError`]).
    pub army: Vec<ArmyStack>,
    /// The visit asks first (the message has a text): declined, nothing happens; else the visit
    /// is the battle at once.
    pub question: bool,
}

/// A wandering monster's data as the map gives it (ADV-MON-001, E08 T20a2a).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonsterSetup {
    /// The creature; none for a random monster, whose type's levels draw it when the game is built
    /// (ADV-MON-003). Never a war machine.
    pub creature: Option<CreatureTypeId>,
    /// The count, at most [`crate::MAX_MONSTER_COUNT`]; 0 draws it from the creature's
    /// adventure-map range when the game is built (ADV-MON-004).
    pub count: u32,
    /// The disposition, a row of the monsters' aggression parameters, from which the aggression
    /// is drawn when the game is built (ADV-MON-002).
    pub disposition: u8,
    /// It never flees (read by its answer, E08 T20b).
    pub never_flees: bool,
    /// It does not grow (kept for the week's growth, a later increment).
    pub no_growth: bool,
    /// What its owner's player gains when the monster is beaten or joins (E08 T20b): distinct
    /// resources, each amount from 1 to [`crate::MAX_GAIN`].
    pub treasure: Vec<(ResourceId, u32)>,
    /// The artifact its treasure holds (ADV-MON-011, E08 T61a): one a hero may hold, without a
    /// spell (`h3_heroes::validate_artifact`).
    pub artifact: Option<ArtifactTypeId>,
}

/// The static map as the setup gives it: what never changes after setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapSetup {
    /// Columns.
    pub width: u16,
    /// Rows.
    pub height: u16,
    /// Levels (1, or 2 with an underground).
    pub levels: u8,
    /// Every tile, level by level, row by row from the top, column by column from the left.
    pub tiles: Vec<TileSetup>,
    /// The objects, in the map's order.
    pub objects: Vec<ObjectSetup>,
    /// The empty boats, in the map's order: their indexes (ADV-SEA-001, E08 T72). Boats are no
    /// objects (ADR-0016 point 1: they move); the state keeps them apart from the static map.
    pub boats: Vec<BoatSetup>,
    /// The map's Grail object, if it has one (TWN-GRL-001; E09 T77b, the town epic's design note
    /// §143): no object of the static map, the input of the Grail's place, which the new game
    /// draws from E09 T80 (§148). None: the place is drawn round the map's centre, or there is
    /// no Grail.
    pub grail: Option<GrailSetup>,
}

/// The map's Grail object as the setup gives it (TWN-GRL-001; E09 T77b, the town epic's design
/// note §143; the original's `grail_object_read` 0x5030B3): its anchor, the tile the Grail lies
/// under with a radius of 0, and the low byte of the file's radius, the box of the place's
/// candidates round it (§148).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrailSetup {
    /// The object's anchor.
    pub anchor: Pos,
    /// The low byte of the file's radius.
    pub radius: u8,
}

/// An empty boat as the setup places it (ADV-SEA-001, E08 T72; ADR-0016 point 1): the map's boat
/// (class 8), which the state gives the original's facing 2, no owner, no captain and nobody
/// aboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoatSetup {
    /// The water tile it lies on: its template's visitable tile.
    pub tile: Pos,
    /// Its type, appearance only (the boat's pictures and a hero's flag on it): the template's
    /// subclass, 0 to 2 in the original (`AVXboat0` to `AVXboat2`).
    pub kind: u8,
}

/// A placed hero's or a prisoner's patrol (GAM-HER-007; E12 T40, E12's increment 4 design note
/// §61): the map's radius around the tile the hero stands on when the game is built (a
/// prisoner's its Prison's entrance). A fact of the map: nothing in a game changes it, a defeat
/// and a hire included (A-78, `ADV-QUIRK-93`), and no rule of the engine reads it: no command is
/// refused or left out for it. The original computer's planning alone keeps to it
/// (`hero_patrol_allows` 0x4E56E0; `h3_game::computer`), and its owner sees it
/// ([`crate::OwnHeroView::patrol`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patrol {
    /// The hero's tile when the game is built. Its level is where the hero started, not a bound:
    /// the original keeps the column and the row alone (+0x44, +0x45), and a patrolling hero that
    /// took a gate keeps to the same columns and rows of its new level ([`Self::allows`]).
    pub centre: Pos,
    /// The radius in tiles, columns plus rows: 0 for a hero that never leaves its tile, at most
    /// 127 from a map (the original's signed byte +0x46, below 0 for none).
    pub radius: u8,
}

impl Patrol {
    /// The distance of `pos` from the centre, columns plus rows, whatever its level.
    #[must_use]
    pub fn distance(self, pos: Pos) -> u32 {
        u32::from(self.centre.x.abs_diff(pos.x)) + u32::from(self.centre.y.abs_diff(pos.y))
    }

    /// Whether `pos` lies inside the patrol of a hero that stands on `level` now
    /// (`hero_patrol_allows` 0x4E56E0): on that level and at most the radius from the centre.
    #[must_use]
    pub fn allows(self, level: u8, pos: Pos) -> bool {
        pos.level == level && self.distance(pos) <= u32::from(self.radius)
    }
}

/// A hero on the map as the setup places it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroSetup {
    /// The hero (its index in `h3-game`'s store of heroes).
    pub id: HeroId,
    /// The player owning it.
    pub owner: PlayerId,
    /// The tile it stands on.
    pub pos: Pos,
    /// Its army: one or more stacks in distinct slots.
    pub army: Vec<ArmyStack>,
    /// Its army's formation in battle (ADR-0016 point 1, E08 T18b).
    pub formation: Formation,
    /// Its patrol (GAM-HER-007, E12 T40); none for most.
    pub patrol: Option<Patrol>,
}

/// A prisoner as the setup gives it (ADV-PRI-001; E08 T141a, increment 15's design note §8, §9):
/// a hero of the game's store held by a Prison of the static map, off the map until a visit frees
/// it, with the army and formation it is freed with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrisonerSetup {
    /// The hero (its index in `h3-game`'s store of heroes).
    pub id: HeroId,
    /// Its army: one or more stacks in distinct slots.
    pub army: Vec<ArmyStack>,
    /// Its army's formation in battle.
    pub formation: Formation,
    /// Its patrol (GAM-HER-007, E12 T40), which it keeps when a visit frees it; none for most.
    pub patrol: Option<Patrol>,
}

/// Everything the adventure context is built from (ADR-0015 point 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdventureSetup {
    /// How many players the game has; players are `PlayerId` 0 to `players - 1`.
    pub players: u8,
    /// The static map.
    pub map: MapSetup,
    /// The heroes on the map (ids must be distinct), in the order they join their owners' lists
    /// (GAM-SET-004; E08 T141a, decision 413): each player's list starts with its heroes in this
    /// order ([`crate::AdventureState::hero_list`]).
    pub heroes: Vec<HeroSetup>,
    /// The prisoners (ADV-PRI-001; E08 T141a), one per Prison of the static map in object order:
    /// each Prison holds its prisoner ([`crate::Resolved::Prisoner`]). Their ids are distinct
    /// from each other and from the heroes'.
    pub prisoners: Vec<PrisonerSetup>,
    /// The game's difficulty, from 0 (easy; E08 T20a2a): a static input the monsters' answer
    /// reads (ADV-MON-007, E08 T20b). The game checks it against its starting resources.
    pub difficulty: u8,
    /// The scenario's bans, which only the build's draws read (GAM-SET-003, E08 T61b).
    pub bans: Bans,
    /// Each player's seat, by player id (E08 T62b2): what an event's colours and computer flag
    /// test (ADV-OBJ-007). The game gives its players' (`PlayerSetup`); one per player.
    pub seats: Vec<Seat>,
    /// Each town's garrison at the start, by `TownId` (E09 T8a1, the town epic's design note §8):
    /// one per town of the static map ([`crate::StaticMap::towns`]), its stacks in distinct slots
    /// as a hero's army's, or none at all for a town without a garrison; the game gives the
    /// resolved garrisons of its towns' records. The state writes each on its town's object
    /// ([`crate::AdventureState::town_garrison`]).
    pub garrisons: Vec<Vec<ArmyStack>>,
    /// Each town's faction at the start, by `TownId` (E09 T11): one per town of the static map,
    /// the game's resolved factions of its towns (a random town's drawn), which a random dwelling
    /// tied to a town takes ([`Holds::LinkedDwelling`]). Each faction a linked dwelling reads has
    /// a `[[random_dwelling]]` table ([`crate::AdventureRuleset::random_dwelling`]).
    pub town_factions: Vec<FactionId>,
}

/// The kinds a computer player is drawn among at the build (GAM-SET-005, E31 T5h): 0 to 2, the
/// original's `random_between(0, 2)` into its player record's +0x34 (`new_game_heroes` 0x4C0214).
/// Only the day's movement bonus reads a kind (ADV-MOV-014).
pub const COMPUTER_KINDS: u8 = 3;

/// A human player's kind (GAM-SET-005, E31 T5h): the original's 3 at a human's record (0x4C01D3),
/// one past the computers' ([`COMPUTER_KINDS`]). A seat human at the build keeps it when the game
/// hands it to the computer.
pub const HUMAN_KIND: u8 = COMPUTER_KINDS;

/// A player's seat as an event tests it (ADV-OBJ-007, E08 T62b2): the game's player's colour and
/// whether it counts as human (GAM-BAT-010, E08 T54); since E10 T3a also its team (GAM-TEM-001).
/// Since E31 T5h the day's movement bonus reads it too (ADV-MOV-014), beside the player's kind,
/// which the game's build sets ([`crate::AdventureState::set_kind`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Seat {
    /// The colour in the original's order (0 red to 7 pink); an event fires for a colour below 8
    /// only.
    pub colour: u8,
    /// Whether the player counts as human: one that does not fires an event only with the event's
    /// computer flag and gets a computer's movement bonus (ADV-MOV-014). Since E31 T5h the game's
    /// hand-over and take-over change it in the state ([`crate::AdventureState::set_human`],
    /// GAM-END-008, -009), as the original reads its player record's flag at each test.
    pub human: bool,
    /// Its team (GAM-TEM-001, E10 T3a; E10 design note §1, §2): the players of one team are
    /// allies ([`crate::AdventureState::allied`]) and share one explored layer (GAM-TEM-002). The
    /// teams are dense: each below the number of players, every team below the highest one used
    /// held by a player ([`SetupError::Team`]).
    pub team: u8,
}

/// The scenario's bans as the build's draws read them (GAM-SET-003, E08 T61b; increment 7's design
/// note §9 in `E08-log.md`): no draw gives a banned skill, spell or artifact. The game checks
/// each against the ruleset; their order and repeats do not matter, and one the ruleset lacks
/// bans nothing. The original's game bans every spell with the flag 0x2000 besides the map's
/// (`new_game_bans`; Titan's Lightning Bolt), which the draws leave out as
/// `h3_content::Spell::granted_by_name_only`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bans {
    /// The banned secondary skills (HER-LVL-003's too).
    pub skills: Vec<SkillId>,
    /// The banned spells.
    pub spells: Vec<SpellId>,
    /// The banned artifacts.
    pub artifacts: Vec<ArtifactTypeId>,
}

/// Why a hero may not stand on a tile (ADV-MAP-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StandError {
    /// The tile is outside the map.
    Outside,
    /// The tile's terrain is not walked: water (without a boat) or rock.
    Terrain,
    /// An object blocks the tile and no object is visited from it.
    Blocked,
    /// Another hero stands there.
    Occupied,
    /// The tile's object is visited from a neighbouring tile, so no hero stands on it (a setup's
    /// check only: a move's step toward such a tile visits it, ADV-OBJ-003; E08 T14a).
    Visited,
}

impl fmt::Display for StandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Outside => "the tile is outside the map",
            Self::Terrain => "the terrain is not walked on land",
            Self::Blocked => "an object blocks the tile",
            Self::Occupied => "another hero stands there",
            Self::Visited => "the tile's object is visited from a neighbouring tile",
        })
    }
}

impl core::error::Error for StandError {}

/// Why a hero's army is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmyError {
    /// The army has no stacks.
    Empty,
    /// A slot is beyond the ruleset's army slots.
    SlotOutOfRange(u8),
    /// Two stacks share a slot.
    DuplicateSlot(u8),
    /// A stack has no creatures.
    EmptyStack(u8),
    /// A stack's creature type is not part of the ruleset.
    UnknownCreature(u8),
    /// A stack has more creatures than a stack holds (ADV-ARM-007, E08 T50).
    TooManyCreatures(u8),
}

impl fmt::Display for ArmyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("the army has no stacks"),
            Self::SlotOutOfRange(slot) => write!(f, "slot {slot} is out of range"),
            Self::DuplicateSlot(slot) => write!(f, "slot {slot} is used twice"),
            Self::EmptyStack(slot) => write!(f, "slot {slot} has no creatures"),
            Self::UnknownCreature(slot) => write!(f, "slot {slot} has an unknown creature type"),
            Self::TooManyCreatures(slot) => {
                write!(f, "slot {slot} has more creatures than a stack holds")
            }
        }
    }
}

impl core::error::Error for ArmyError {}

/// Why an [`AdventureSetup`] cannot start a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupError {
    /// The map's width, height or levels are 0 or beyond the ruleset's bounds.
    MapSize {
        /// Columns.
        width: u16,
        /// Rows.
        height: u16,
        /// Levels.
        levels: u8,
    },
    /// The tile list does not hold one entry per tile; the number of entries.
    TileCount(usize),
    /// The tile at this index has a terrain the ruleset does not know.
    UnknownTerrain(usize),
    /// The tile at this index has a road the ruleset does not know.
    UnknownRoad(usize),
    /// The tile at this index has a river the ruleset does not know.
    UnknownRiver(usize),
    /// No players, or more than the ruleset allows.
    Players(u8),
    /// The seats do not give one per player (E08 T62b2); their number.
    Seats(usize),
    /// The seats' teams are not dense (E10 T3a): a team at or past the number of players, or one
    /// below the highest used that no seat holds; that team.
    Team(u8),
    /// The object at this index is anchored on a level the map does not have.
    ObjectLevel(usize),
    /// The object at this index has an object type the ruleset does not know.
    UnknownObjectType(usize),
    /// The object at this index has an amount its type does not take, or one outside 1 to
    /// [`crate::MAX_PICKUP_AMOUNT`].
    ObjectAmount(usize),
    /// The object at this index has the type and anchor of an earlier typed object (a player
    /// names a typed object by both): a ground, a ground of the sea or a hole only when it differs
    /// from the earlier one in more than the tiles it lies on (E08 T113b, decision 322; nothing
    /// names one, and the shipped maps hold nine such pairs of two pictures).
    SharedAnchor(usize),
    /// The object at this index is a monster without valid monster data, or has monster data and
    /// is no monster (ADV-MON-001): a creature missing for a fixed monster, given for a random
    /// one, unknown or a war machine; a count above [`crate::MAX_MONSTER_COUNT`]; a disposition
    /// the monsters' parameters lack (or no such parameters); a treasure naming an unknown
    /// resource or one twice, or an amount outside 1 to [`crate::MAX_GAIN`].
    Monster(usize),
    /// The object at this index has guards and is no pile, artifact, scroll, Pandora's Box or
    /// event (E08 T61a), or its guards are invalid (ADV-PIK-004): no stack, a slot beyond the army
    /// slots or used twice, a stack without creatures or with more than a stack holds, an unknown
    /// creature or a war machine.
    Guards(usize),
    /// What the object at this index holds does not fit its type's kind, or is invalid (E08
    /// T61a; [`Holds`]).
    Holds(usize),
    /// The object at this index has an owner but is not ownable, or its owner is not a player of
    /// the game (ADV-OWN-002, E08 T83a).
    ObjectOwner(usize),
    /// More objects than the state tracks (32 × 65 535); the number.
    Objects(usize),
    /// More towns than a `TownId` names (65 536; E09 T8a1); the number.
    Towns(usize),
    /// The garrisons do not give one per town of the static map (E09 T8a1); their number.
    Garrisons(usize),
    /// The towns' factions do not give one per town of the static map (E09 T11); their number.
    TownFactions(usize),
    /// The town's garrison has stacks and is not a valid army (E09 T8a1).
    Garrison {
        /// The town.
        town: TownId,
        /// Why.
        error: ArmyError,
    },
    /// Two heroes share this id.
    DuplicateHero(HeroId),
    /// The hero's owner is not a player of the game.
    UnknownOwner(HeroId),
    /// The hero stands on a tile the random dwelling at this index could cover, whatever it
    /// draws when the game is built (ADV-DWL-005, E08 T94a; increment 10's design note §5): one
    /// of its visitable tiles, or a tile an outcome of its set and range covers from its anchor
    /// moved by the outcome's shift. Checked before the hero's tile, so whether a setup is valid
    /// does not depend on the draw.
    RandomDwellingTile {
        /// The hero.
        hero: HeroId,
        /// The random dwelling's index among the setup's objects.
        object: usize,
    },
    /// The hero stands where no hero may (ADV-MAP-001).
    HeroTile {
        /// The hero.
        hero: HeroId,
        /// Why.
        error: StandError,
    },
    /// The setup gives this many prisoners, not one per Prison of the static map (E08 T141a).
    Prisoners(usize),
    /// The hero's army is invalid (since E08 T141a a prisoner's too).
    Army {
        /// The hero.
        hero: HeroId,
        /// Why.
        error: ArmyError,
    },
    /// The boat at this index lies off the map or off water, on a tile an object blocks or is
    /// visited from, on an earlier boat's tile or under a hero (ADV-SEA-001, E08 T72, decision
    /// 164: no bound on the number of boats beyond one a tile).
    Boat(usize),
    /// The object at this index is a teleporter with a visitable tile off its surface (A-42,
    /// `ADV-QUIRK-44`, E08 T104; ADV-TEL-001): a monolith's or a Subterranean Gate's on water or
    /// rock, a Whirlpool's on land or rock. Checked when the game is built, after the objects'
    /// types are final.
    TeleporterSurface(usize),
}

impl fmt::Display for SetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MapSize {
                width,
                height,
                levels,
            } => write!(
                f,
                "a map of {width} × {height} tiles on {levels} levels is outside the bounds"
            ),
            Self::TileCount(found) => write!(f, "{found} tiles do not fill the map"),
            Self::UnknownTerrain(tile) => write!(f, "tile {tile} has an unknown terrain"),
            Self::UnknownRoad(tile) => write!(f, "tile {tile} has an unknown road"),
            Self::UnknownRiver(tile) => write!(f, "tile {tile} has an unknown river"),
            Self::Players(n) => write!(f, "{n} players are outside the bounds"),
            Self::Seats(n) => write!(f, "{n} seats do not give one per player"),
            Self::Team(team) => write!(f, "team {team} leaves the teams not dense"),
            Self::ObjectLevel(object) => {
                write!(f, "object {object} is anchored on a missing level")
            }
            Self::UnknownObjectType(object) => {
                write!(f, "object {object} has an unknown object type")
            }
            Self::ObjectAmount(object) => {
                write!(f, "object {object} has an amount its type does not take")
            }
            Self::SharedAnchor(object) => {
                write!(
                    f,
                    "object {object} shares its type and anchor with an earlier one"
                )
            }
            Self::Monster(object) => write!(f, "object {object} has invalid monster data"),
            Self::Guards(object) => write!(f, "object {object} has invalid guards"),
            Self::Holds(object) => {
                write!(f, "object {object} holds what its type does not take")
            }
            Self::ObjectOwner(object) => {
                write!(f, "object {object} has an owner it may not have")
            }
            Self::Objects(n) => write!(f, "{n} objects are too many"),
            Self::Towns(n) => write!(f, "{n} towns are too many"),
            Self::Garrisons(n) => write!(f, "{n} garrisons do not give one per town"),
            Self::TownFactions(n) => write!(f, "{n} town factions do not give one per town"),
            Self::Garrison { town, error } => {
                write!(f, "town {}'s garrison: {error}", town.raw())
            }
            Self::DuplicateHero(hero) => write!(f, "hero {} is placed twice", hero.raw()),
            Self::UnknownOwner(hero) => {
                write!(f, "hero {}'s owner is not a player", hero.raw())
            }
            Self::RandomDwellingTile { hero, object } => write!(
                f,
                "hero {} stands where random dwelling {object} could lie",
                hero.raw()
            ),
            Self::HeroTile { hero, error } => write!(f, "hero {}: {error}", hero.raw()),
            Self::Prisoners(n) => write!(f, "{n} prisoners do not give one per prison"),
            Self::Army { hero, error } => write!(f, "hero {}'s army: {error}", hero.raw()),
            Self::Boat(boat) => write!(f, "boat {boat} lies where no boat may"),
            Self::TeleporterSurface(object) => {
                write!(
                    f,
                    "teleporter {object} has a visitable tile off its surface"
                )
            }
        }
    }
}

impl core::error::Error for SetupError {}
