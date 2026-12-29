//! The whole game's setup (ADR-0015 point 4, E08 T6a): plain owned data a game is built and
//! validated from. A map is imported into it (`h3-map`); `h3-game` checks its own part (the
//! players, the heroes' types and starting armies) and hands the adventure context its setup,
//! which the context validates with the checks its commands use.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use h3_adventure::{
    AdventureParams, AdventureSetup, Bans, HeroSetup, MapSetup, Patrol, Pos, PrisonerSetup, Seat,
    SetupError,
};
use h3_content::{
    ArtifactTypeId, CreatureTypeId, Formation, HeroEffect, HeroType, HeroTypeId, ResourceId,
    Ruleset, SkillId, SpellId, StartingStack,
};
use h3_contracts::{ArmyStack, HeroId, HeroSex, PlayerId, TownId};
use h3_heroes::{ArtifactInstance, ArtifactPlace, DetailsError, HeroDetails, OfferLevels};
use h3_kernel::Rng;
use h3_towns::{Town, TownSetup, TownStatic};

use crate::looks::HeroLook;
use crate::town::{self, HeroPool, PlayerStart};
use crate::{GameRuleset, GameState, Loss, Victory, conditions};

/// A player of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerSetup {
    /// The player's colour in the original's order (0 red to 7 pink): what a map's ownership
    /// and conditions name it by. Players act in colour order (sequential play).
    pub colour: u8,
    /// Whether the player counts as human (GAM-BAT-010, E08 T54): a map's import sets it from the
    /// map's player kinds (a colour a human may play is human, a computer-only colour is not;
    /// ADV-Q27's answer), and whoever seats the players (an env, the server) may change it before
    /// the game is built. Read by the battles from the map alone (`BattleSetup.human`): the
    /// original lets a side without a human player off one bad-morale freeze in four
    /// (BAT-MOR-004, BAT-QUIRK-27). It does not decide who sends a player's commands.
    pub human: bool,
    /// Its team (GAM-TEM-001, E10 T3a; E10 design note §1): a map's import sets it from the map's
    /// teams, else the player's index (every colour its own team, E10 decision 2). The players of
    /// one team are allies (ADR-0016 point 4, ADR-0017 point 6) and share one explored layer
    /// (GAM-TEM-002); no team changes during play (no diplomacy). The teams must be dense: each
    /// below the number of players, every team below the highest one used held by a player
    /// (`h3_adventure::SetupError::Team`, through [`GameSetupError::Adventure`]).
    pub team: u8,
    /// Its start (E09 T7a1, design note `E09-design.md` §13): its factions, choice, pick, main
    /// town and random-hero flag; the default for a setup without towns.
    pub start: PlayerStart,
    /// Its starting bonus's choice (GAM-BON-001 to -004; E10 T15a, increment 3's design note §40):
    /// `None` for none, the default (E10 decision 58: a map holds none, the import leaves it).
    /// Whoever seats the players chooses it; every value is accepted (an Artifact without a hero
    /// gives nothing, `ADV-QUIRK-70`).
    pub bonus: Option<BonusChoice>,
    /// Its handicap (GAM-HCP-001; E10 T15a): [`Handicap::None`] by default; any seat's.
    pub handicap: Handicap,
}

/// A player's starting bonus choice (GAM-BON-001 to -004; E10 T15a, increment 3's design note
/// §40), in the original's code order (the record's +0x6C, 0 to 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BonusChoice {
    /// A treasure on the player's first hero (GAM-BON-004).
    Artifact,
    /// Gold (GAM-BON-002).
    Gold,
    /// The player's faction's resource (GAM-BON-003).
    Resource,
    /// Drawn when the game is built (GAM-BON-001): any of the three with a first hero, gold or
    /// resource without one.
    Random,
}

/// A player's handicap (GAM-HCP-001; E10 T15a), in the original's order (+0x78, 0 to 2): the
/// share of its starting amounts, and from T15b of its day's income, it keeps (the adventure
/// part's `[params.start]` shares, the original's 85 and 70 percent).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Handicap {
    /// None.
    #[default]
    None,
    /// Mild.
    Mild,
    /// Severe.
    Severe,
}

/// The kind a map gives a computer player (GAM-SET-005; E31 T7f6, AI-Q104): the map editor's AI
/// tactic without its Random, in the order of the kinds' numbers
/// ([`h3_adventure::AdventureState::kind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputerKind {
    /// Kind 0.
    Warrior,
    /// Kind 1.
    Builder,
    /// Kind 2: the larger movement bonus (ADV-MOV-014).
    Explorer,
}

impl ComputerKind {
    /// The kind's number, below [`h3_adventure::COMPUTER_KINDS`].
    pub const fn number(self) -> u8 {
        self as u8
    }
}

/// A player's starting bonus as the game gave it (E10 T15a, increment 3's design note §46): the
/// choice, a `Random` one drawn. Public: the original's scenario information shows every
/// colour's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bonus {
    /// The Artifact: a treasure on the first hero, or nothing without one (`ADV-QUIRK-70`).
    Artifact,
    /// Gold.
    Gold,
    /// The faction's resource, or nothing without a faction.
    Resource,
}

/// The treasure a player's starting bonus gave (GAM-BON-004; [`crate::GameState::bonus_artifact`],
/// E24 M6 T9): where the build put it (HER-ART-001: the hero's first free position that takes it,
/// else its backpack's end).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BonusArtifact {
    /// The player's first hero.
    pub hero: HeroId,
    /// The artifact.
    pub artifact: ArtifactTypeId,
    /// Its place there at the start.
    pub place: ArtifactPlace,
}

/// Where a hero's army comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeroArmy {
    /// The stacks the setup gives.
    Custom(Vec<ArmyStack>),
    /// The hero type's starting army, drawn when the game is built (E08 T6b): a random
    /// placeholder of the setup (ADR-0015 point 4).
    Starting,
}

/// A hero on the map as the game's setup places it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameHeroSetup {
    /// The hero type; `None` for a random hero (the map's class 70, E09 T7a1), whose type the game
    /// draws when it is built (TWN-SET-008, E09 T7b1).
    pub hero_type: Option<HeroTypeId>,
    /// The player owning it.
    pub owner: PlayerId,
    /// The tile it stands on.
    pub pos: Pos,
    /// Its army.
    pub army: HeroArmy,
    /// Its army's formation in battle (BAT-SET-001; the map's flag).
    pub formation: Formation,
    /// What the setup customises of its details (GAM-HER-001).
    pub details: HeroDetailsSetup,
    /// Its patrol (GAM-HER-007, E12 T40), the map's radius around [`Self::pos`]; none for most.
    pub patrol: Option<Patrol>,
}

/// A prisoner as the game's setup gives it (ADV-PRI-001, GAM-SET-001; E08 T141a, increment 15's
/// design note §7, §15): a Prison's hero (the map's class 62 with its body, read as a placed
/// hero's), off the map until a visit frees it. The game builds it as a placed hero (its army, its
/// details with their levels at load, its spell points) into the store, in no player's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamePrisonerSetup {
    /// The hero type: fixed (the map has no random prisoner).
    pub hero_type: HeroTypeId,
    /// Its army, as a placed hero's ([`HeroArmy::Starting`] drawn when the game is built).
    pub army: HeroArmy,
    /// Its army's formation in battle (the map's flag).
    pub formation: Formation,
    /// What the setup customises of its details (GAM-HER-001), as a placed hero's.
    pub details: HeroDetailsSetup,
    /// Its patrol (GAM-HER-007, E12 T40), the map's radius around its Prison's entrance, kept when
    /// it is freed; none for most.
    pub patrol: Option<Patrol>,
}

impl GamePrisonerSetup {
    /// A prisoner of `hero_type` with nothing customised: its type's starting army, the loose
    /// formation, every default detail, no patrol.
    pub fn of_type(hero_type: HeroTypeId) -> Self {
        Self {
            hero_type,
            army: HeroArmy::Starting,
            formation: Formation::Loose,
            details: HeroDetailsSetup::default(),
            patrol: None,
        }
    }
}

/// What a setup customises of a hero's details (GAM-HER-001, E08 T18b): each field the map's, or
/// `None` for the default the game builds when the game is built.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeroDetailsSetup {
    /// Experience; `None`: 40 to 90, drawn from the setup stream (a placeholder). A custom
    /// experience is gained when the game is built, from level 1 and experience 0 under the
    /// scenario's level limit, with the levels it gives (GAM-SET-002, E08 T29).
    pub experience: Option<u32>,
    /// Base primary skills (attack, defense, power, knowledge); `None`: the class's.
    pub primary: Option<[u8; 4]>,
    /// Secondary skills with their levels; `None`: the hero type's.
    pub skills: Option<Vec<(SkillId, u8)>>,
    /// Worn artifacts by position and the backpack; `None`: the spell book if the hero type starts
    /// with one.
    pub artifacts: Option<HeroArtifactsSetup>,
    /// Learned spells; `None`: the hero type's.
    pub spells: Option<Vec<SpellId>>,
    /// The hero's sex (an AB or SoD map's; E08 T54); `None`: the hero type's own. Only a battle's
    /// viewers read it (GAM-BAT-012: the hero's picture).
    pub sex: Option<HeroSex>,
    /// The hero's own name and portrait (a placed hero's or a prisoner's body, AB and SoD; E24 M6
    /// T3a, GAM-HER-006); each `None`: the hero type's, or its disposed hero's
    /// ([`GameSetup::hero_looks`]). Only viewers read it.
    pub look: HeroLook,
    /// The hero's own biography (a placed hero's or a prisoner's body, AB and SoD; E24 L5,
    /// GAM-HER-008), an empty one the map's too; `None`: its type's entry's
    /// ([`GameSetup::biographies`]), else the client's. Only viewers read it.
    pub biography: Option<String>,
}

impl HeroDetailsSetup {
    /// These customisations over `entry`, a customised type's map-wide one (E09 T37b, design note
    /// `E09-design.md` §70; the original's `load_hero_body` 0x502374 to 0x5023E7 writes a body's
    /// set fields over its type's record): each field these leave `None` takes `entry`'s. So a
    /// hero merged twice is merged once (an imported placed hero's).
    #[must_use]
    pub fn over(&self, entry: &Self) -> Self {
        Self {
            experience: self.experience.or(entry.experience),
            primary: self.primary.or(entry.primary),
            skills: self.skills.clone().or_else(|| entry.skills.clone()),
            artifacts: self.artifacts.clone().or_else(|| entry.artifacts.clone()),
            spells: self.spells.clone().or_else(|| entry.spells.clone()),
            sex: self.sex.or(entry.sex),
            look: self.look.over(&entry.look),
            biography: self.biography.clone().or_else(|| entry.biography.clone()),
        }
    }
}

/// A hero's artifacts as a setup gives them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HeroArtifactsSetup {
    /// Worn artifacts by position (E08 T49a; [`h3_heroes::positions`], one entry per position;
    /// a map's import keeps the map's positions). [`h3_heroes::wearing`] places a list.
    pub worn: Vec<Option<ArtifactInstance>>,
    /// The backpack, in order.
    pub backpack: Vec<ArtifactInstance>,
}

/// The difficulty a map's import sets: 1, normal in the original packs. The game's difficulty is
/// chosen when a game starts; a map's header holds only the map's rating (survey `E08-objects.md`
/// §7.2; E08 decision 16).
pub const DEFAULT_DIFFICULTY: u8 = 1;

/// Everything a game is built from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSetup {
    /// The players in colour order; a player's [`PlayerId`] is its index here.
    pub players: Vec<PlayerSetup>,
    /// The game's difficulty: a row of the ruleset's starting resources, from 0 (easy; 4 is
    /// impossible in the original packs). Each player starts with its seat's row: the human row
    /// when it counts as human, the computer row otherwise (GAM-RES-002; E10 T15a).
    pub difficulty: u8,
    /// The static map.
    pub map: MapSetup,
    /// The heroes on the map; a hero's [`HeroId`] is its index here (the game's store of heroes).
    /// Since E09 T7b2b the main towns' heroes the game generates follow them, in player order
    /// (TWN-SET-009).
    pub heroes: Vec<GameHeroSetup>,
    /// The scenario's level limit (HER-EXP-003; the map header's byte, AB and SoD): no hero gains
    /// experience beyond its threshold; 0 none, as is a limit above the ruleset's highest level
    /// (`ADV-QUIRK-12`). E08 T29.
    pub level_limit: u8,
    /// The secondary skills the scenario bans (HER-LVL-003; the map's set, SoD): no level offers
    /// them. Each must be the ruleset's; their order and repeats do not matter. E08 T29.
    pub banned_skills: Vec<SkillId>,
    /// The spells the scenario bans (GAM-SET-003; the map's set, SoD): no draw when the game is
    /// built gives them (a Shrine's, a Scholar's, the Pyramid's). Each must be the ruleset's; their
    /// order and repeats do not matter. E08 T61b.
    pub banned_spells: Vec<SpellId>,
    /// The artifacts the scenario bans (GAM-SET-003; the map's set, AB and SoD): no draw when the
    /// game is built gives them (a random artifact's, a chest's, a find's). Each must be the
    /// ruleset's; their order and repeats do not matter. E08 T61b.
    pub banned_artifacts: Vec<ArtifactTypeId>,
    /// The map's timed events in the map's order (GAM-CAL-004, E08 T83a; increment 9's design
    /// note §4): checked when the game is built, fired at their players' turn start from T85b.
    /// At most 65 536 (an event's [`TimedEventSetup::message`] is a `u16`).
    pub events: Vec<TimedEventSetup>,
    /// The towns as the map gives them, by `TownId` (the map's classes 77 and 98 in object order;
    /// E09 T7a1, design note `E09-design.md` §5 and §13); built with the game since E09 T7b2a
    /// (their factions, garrisons and buildings) and T7b2b (the main towns' heroes).
    pub towns: Vec<TownSetup>,
    /// The hero types the map allows in the pool (E09 T7a1; the pool: E09 T7b1, TWN-SET-005).
    pub allowed_heroes: Vec<HeroTypeId>,
    /// The hero types the map restricts to some colours, each with its colour mask (bit `c` for
    /// colour `c`; SoD's disposed heroes; E09 T7a1): the pool's masks (TWN-SET-005).
    pub hero_masks: Vec<(HeroTypeId, u8)>,
    /// The prisoners (the map's class 62; E09 T7a1 their types, since E08 T141a their bodies,
    /// map import v29), one per Prison of the static map in object order: each type taken in the
    /// pool as a prisoner's (TWN-SET-005), each hero built into the store after the build's
    /// heroes (GAM-SET-001) and held by its Prison (ADV-PRI-001). A type is no placed hero's and
    /// no other prisoner's ([`GameSetupError::PrisonerType`]).
    pub prisoners: Vec<GamePrisonerSetup>,
    /// The hero types the map customises map-wide, each with its entry (SoD's customised types,
    /// `map_custom_heroes_read` 0x4C2CE0; E09 T37b, design note `E09-design.md` §70, decisions
    /// 137, 138): every hero the build makes of such a type takes the entry under its own
    /// customisations ([`HeroDetailsSetup::over`]: a placed hero, whose import merged it already;
    /// a random hero by its drawn type; a main town's hero, TWN-SET-009), and the build makes a
    /// record for each such type still free after them, which the taverns offer as it is
    /// (GAM-HER-001, TWN-SET-005). Each type must be the ruleset's and named once; the order does
    /// not matter.
    pub custom_types: Vec<(HeroTypeId, HeroDetailsSetup)>,
    /// The map's disposed heroes' looks by hero type (SoD; E24 M6 T3a, GAM-HER-006), in the map's
    /// order: each hero of such a type takes the look under its own
    /// ([`HeroDetailsSetup::look`]), whenever it joins the game. Only viewers read them: an empty
    /// look or a type no hero has is kept and never shown; a type's first entry counts.
    pub hero_looks: Vec<(HeroTypeId, HeroLook)>,
    /// The biographies the map's customised hero types have (SoD's map-wide entries; E24 L5,
    /// GAM-HER-008), in the map's order: each hero of such a type takes it under its own
    /// ([`HeroDetailsSetup::biography`]). Only viewers read them; a type's first entry counts.
    pub biographies: Vec<(HeroTypeId, String)>,
    /// Whether the map is a Restoration of Erathia one (the h3m's format; E09 T26a2, design note
    /// `E09-design.md` §42): a creature's week then names only the town records' creatures that
    /// RoE has (TWN-GRO-002, [`h3_towns::TownRecord::roe`]). Read by nothing else.
    pub roe: bool,
    /// The scenario's victory condition (GAM-VIC-001, E10 T10a1; increment 2's design note
    /// `E10-design.md` §22): a map's import gives the map's (map import v32), a hand-built setup
    /// [`Victory::Standard`]. Checked when the game is built ([`GameSetupError::Condition`]),
    /// its artifact of goals 0 and 10 out of the build's draws (GAM-VIC-016), settled and kept by
    /// the state since E10 T10a2 ([`GameState::victory`], GAM-VIC-002), tested from T10b1.
    pub victory: Victory,
    /// The scenario's loss condition (GAM-VIC-001, E10 T10a1): as [`Self::victory`], a hand-built
    /// setup [`Loss::Standard`]; settled and kept by the state since E10 T10a2
    /// ([`GameState::loss`]).
    pub loss: Loss,
    /// The map's own tavern rumours, by count (GAM-RUM-002; E24 M6 T6c1a, design note
    /// `E24-design-m6.md` §6.33; map import v41): a map's rumour is told by its index in the map's
    /// list, its text the client's (as a timed event's message). 0 for a hand-built setup.
    pub rumours: u16,
}

/// A timed event as the map gives it (GAM-CAL-004, E08 T83a; survey `E08-economy.md` §11): on its
/// days, at the turn start of each of its players that is human or computer as it says, its
/// resources to that player's treasury, never below 0 (T85b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedEventSetup {
    /// The players it fires for: players of the game, in id order, each once (the map's colours
    /// that play; a colour nobody plays is left out, so an event may fire for none).
    pub players: Vec<PlayerId>,
    /// Whether it fires for a human player (the map's flag; before SoD always).
    pub human: bool,
    /// Whether it fires for a player that is not human.
    pub computer: bool,
    /// The first day it fires, from 1 (the file's day + 1, `map_timed_events` 0x4FC2E0).
    pub first_day: u16,
    /// It fires again every this many days; 0 once.
    pub interval: u16,
    /// What it gives (a negative amount takes): distinct resources of the ruleset, none 0.
    pub resources: Vec<(ResourceId, i32)>,
    /// Its index in the map's list, which names its message (the text is the client's).
    pub message: u16,
}

impl TimedEventSetup {
    /// Whether it fires on `day` at the turn start of `player`, human or not (GAM-CAL-004; survey
    /// `E08-economy.md` §11, `map_timed_events` 0x4CD910): `player` is one of its players, its
    /// flag for the player's kind is set, and `day` is its first day or, with an interval, a
    /// multiple of it after the first day.
    // rule: GAM-CAL-004
    pub fn fires(&self, player: PlayerId, human: bool, day: u32) -> bool {
        Timing {
            players: &self.players,
            human: self.human,
            computer: self.computer,
            first_day: self.first_day,
            interval: self.interval,
        }
        .fires(player, human, day)
    }
}

/// When a timed event fires, the map's and a town's alike (GAM-CAL-004; TWN-EVT-001, E09 T18c:
/// the original's town events take the map's test, survey `E09-construction.md` §8.2, so the day's
/// rule is written once): its players, its flags by kind, its first day and its interval.
pub(crate) struct Timing<'a> {
    /// The players it fires for.
    pub(crate) players: &'a [PlayerId],
    /// Whether it fires for a human player.
    pub(crate) human: bool,
    /// Whether it fires for a player that is not human.
    pub(crate) computer: bool,
    /// The first day it fires, from 1.
    pub(crate) first_day: u16,
    /// It fires again every this many days; 0 once.
    pub(crate) interval: u16,
}

impl Timing<'_> {
    /// Whether it fires on `day` at the turn start of `player`, human or not: `player` is one of
    /// its players, its flag for the player's kind is set, and `day` is its first day or, with an
    /// interval, a multiple of it after the first day.
    // rule: GAM-CAL-004, TWN-EVT-001
    pub(crate) fn fires(&self, player: PlayerId, human: bool, day: u32) -> bool {
        let first = u32::from(self.first_day);
        // An interval of 0 makes only the first day a multiple (`is_multiple_of(0)` is `== 0`).
        (if human { self.human } else { self.computer })
            && self.players.contains(&player)
            && day >= first
            && (day - first).is_multiple_of(u32::from(self.interval))
    }
}

/// What [`GameSetup::adventure_setup`] prepares for [`GameState::new`]: the adventure's setup,
/// the heroes' details by id, the hero pool, each town's record and static part by `TownId` and
/// the main towns' heroes (TWN-SET-009), whose ids follow the setup's heroes'.
pub(crate) type Prepared = (
    AdventureSetup,
    Vec<HeroDetails>,
    HeroPool,
    Vec<(Town, TownStatic)>,
    Vec<HeroDetailsSetup>,
);

/// Why a [`GameSetup`] cannot start a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameSetupError {
    /// The ruleset has no starting resources for the difficulty.
    Difficulty(u8),
    /// More players than a [`PlayerId`] can name; the number.
    Players(usize),
    /// The players' colours are not strictly increasing or reach past the ruleset's players;
    /// the index of the first offending player.
    Colour(usize),
    /// More heroes than a [`HeroId`] can name; the number (since E09 T7b2b the setup's heroes
    /// and one per main town that generates a hero, TWN-SET-009; since E09 T37b also one per
    /// customised type, the most records the build makes of them).
    Heroes(usize),
    /// The hero's type is not part of the ruleset.
    UnknownHeroType(HeroId),
    /// The hero takes its type's starting army, which has no stacks or more stacks than the
    /// army's slots (the core checks each stack's counts).
    StartingArmy(HeroId),
    /// The hero's details break a rule of the hero model (`h3_heroes::validate`).
    Hero(HeroId, DetailsError),
    /// A customised type's entry ([`GameSetup::custom_types`]) breaks a rule of the hero model on
    /// its own, at experience 0 (E09 T37b): the first such entry's type and the rule.
    CustomDetails(HeroTypeId, DetailsError),
    /// A banned skill is not the ruleset's (E08 T29).
    BannedSkill(SkillId),
    /// A banned spell is not the ruleset's (E08 T61b).
    BannedSpell(SpellId),
    /// A banned artifact is not the ruleset's (E08 T61b).
    BannedArtifact(ArtifactTypeId),
    /// A spell the town's setup requires or bans is not the ruleset's or is a creature ability
    /// (TWN-SET-012, E09 T47a2): the first such town in `TownId` order, its required spells
    /// before its banned ones, and the spell.
    TownSpell(TownId, SpellId),
    /// More timed events than a `u16` names; the number (E08 T83a).
    Events(usize),
    /// The timed event at this index names a player twice, out of order or not of the game,
    /// a resource twice, not the ruleset's or of 0, or a first day of 0 (GAM-CAL-004, E08 T83a).
    Event(usize),
    /// The setup's towns do not give one per town of the static map, the objects whose type is of
    /// kind `Town` (E09 T8a1, the town epic's design note §13); their number.
    TownCount(usize),
    /// The town's faction is fixed and has no town record in the town part (TWN-SET-002, E09
    /// T7a2), or since E09 T7b2a the town is random and no faction has a town record (a random
    /// town takes a faction with one: its aligned colour's, its owner's or, neutral, one drawn
    /// among them).
    TownFaction(TownId),
    /// A random dwelling is tied to this town (E09 T11, ADV-DWL-005), which may take a faction
    /// without a random dwelling table in the adventure part: a fixed town its own, a random town
    /// any with a town record (whichever the build resolves or draws), so whether the setup is
    /// valid does not depend on a draw. The first such town in object order of the dwellings.
    LinkedTown(TownId),
    /// The random town is aligned to a colour no player has (TWN-SET-002, E09 T7a2): refused,
    /// though the original falls through to the town's owner (no shipped map has one).
    TownAlignment(TownId),
    /// The player's factions hold one without a town record, or its choice is a fixed faction
    /// outside them, random among none, or missing while its start needs a faction: a main town,
    /// the random-hero flag, a random hero of its own, a random town aligned to its colour
    /// (TWN-SET-001, E09 T7a2) or, since E09 T7b2a, a random town it owns at the start, which
    /// takes its faction (TWN-SET-002).
    Choice(PlayerId),
    /// The player's main town is not one of the setup's towns (TWN-SET-001, E09 T7a2), or since
    /// E09 T8a1 another player's town at the start (a neutral one is the player's main town since
    /// E14 T7d1, RMG-QUIRK-23), or since E09 T7b2b it generates a hero and no tile of the map
    /// visits it (TWN-SET-009: the hero has no entrance to stand on).
    MainTown(PlayerId),
    /// The player's pick is not in its offer ([`GameSetup::offer`]; TWN-SET-006, E09 T7a2).
    Pick(PlayerId),
    /// The player's pick is an earlier player's too (TWN-SET-006, E09 T7a2).
    PickTaken(PlayerId),
    /// The random hero's owner is no player of the game (TWN-SET-008, E09 T7a2).
    RandomHeroOwner(HeroId),
    /// The draw finds no free hero type this player's colour may take for its random hero
    /// (TWN-SET-007, `TWN-QUIRK-4`; E09 T7b1) or, since E09 T7b2b, its main town's hero
    /// (TWN-SET-009).
    NoFreeHero(PlayerId),
    /// A customised type ([`GameSetup::custom_types`]) is not the ruleset's, or the setup names
    /// it twice (E09 T37b); the first such entry's type.
    CustomType(HeroTypeId),
    /// The prisoner at this index ([`GameSetup::prisoners`]) is of a type the ruleset does not
    /// have, a placed hero's or an earlier prisoner's (E08 T141a: each type has one hero; none
    /// of the shipped maps has such a prisoner, survey `E08-spells.md` §1.1).
    PrisonerType(usize),
    /// The scenario's victory or loss names what the game does not have (GAM-VIC-001, E10
    /// T10a1): an artifact, a creature or a resource not the ruleset's, a town past the setup's
    /// towns, a hero past its placed heroes or a monster that is no wandering monster of its static
    /// map (increment 2's design note §24).
    Condition,
    /// The adventure context rejects its part.
    Adventure(SetupError),
}

impl fmt::Display for GameSetupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Difficulty(d) => write!(f, "the ruleset has no difficulty {d}"),
            Self::Players(n) => write!(f, "{n} players are too many"),
            Self::Colour(player) => write!(f, "player {player}'s colour is out of order"),
            Self::Heroes(n) => write!(f, "{n} heroes are too many"),
            Self::UnknownHeroType(hero) => {
                write!(f, "hero {} has an unknown hero type", hero.raw())
            }
            Self::StartingArmy(hero) => {
                write!(
                    f,
                    "hero {}'s starting army does not fit an army",
                    hero.raw()
                )
            }
            Self::Hero(hero, error) => write!(f, "hero {}: {error}", hero.raw()),
            Self::CustomDetails(hero_type, error) => {
                write!(f, "customised hero type {}: {error}", hero_type.raw())
            }
            Self::BannedSkill(skill) => {
                write!(f, "banned skill {} is not the ruleset's", skill.raw())
            }
            Self::BannedSpell(spell) => {
                write!(f, "banned spell {} is not the ruleset's", spell.raw())
            }
            Self::BannedArtifact(artifact) => {
                write!(f, "banned artifact {} is not the ruleset's", artifact.raw())
            }
            Self::TownSpell(town, spell) => write!(
                f,
                "town {}'s spell {} is not a hero spell of the ruleset",
                town.raw(),
                spell.raw()
            ),
            Self::Events(n) => write!(f, "{n} timed events are too many"),
            Self::Event(event) => write!(f, "timed event {event} is invalid"),
            Self::TownCount(n) => write!(f, "{n} towns do not give one per town of the map"),
            Self::TownFaction(town) => {
                write!(f, "town {}'s faction has no town record", town.raw())
            }
            Self::LinkedTown(town) => write!(
                f,
                "town {}'s random dwellings may take a faction without a table",
                town.raw()
            ),
            Self::TownAlignment(town) => {
                write!(f, "town {} is aligned to no player's colour", town.raw())
            }
            Self::Choice(player) => {
                write!(f, "player {}'s faction choice is invalid", player.index())
            }
            Self::MainTown(player) => {
                write!(
                    f,
                    "player {}'s main town is not a town of its own",
                    player.index()
                )
            }
            Self::Pick(player) => write!(f, "player {}'s pick is not offered", player.index()),
            Self::PickTaken(player) => {
                write!(f, "player {}'s pick is an earlier player's", player.index())
            }
            Self::RandomHeroOwner(hero) => {
                write!(f, "random hero {}'s owner is no player", hero.raw())
            }
            Self::NoFreeHero(player) => {
                write!(f, "player {} draws a hero with none free", player.index())
            }
            Self::CustomType(hero_type) => write!(
                f,
                "customised hero type {} is unknown or named twice",
                hero_type.raw()
            ),
            Self::Condition => {
                write!(
                    f,
                    "the scenario's conditions name what the game does not have"
                )
            }
            Self::PrisonerType(index) => {
                write!(f, "prisoner {index}'s hero type is unknown or taken")
            }
            Self::Adventure(error) => write!(f, "adventure: {error}"),
        }
    }
}

impl core::error::Error for GameSetupError {}

impl GameSetup {
    /// Checks the setup: the game's part (a difficulty the ruleset has, players in colour order
    /// within the ruleset's players, banned skills, then spells and artifacts of the ruleset (E08
    /// T29, T61b), since E10 T10a1 the scenario's conditions, the customised types (E09 T37b), the timed events (E08 T83a), the towns and the players' starts (E09 T7a2: since
    /// E09 T8a1 one town record per town of the static map, then a fixed town's faction with a
    /// town record, a random town's alignment to a player's colour, each player's faction choice,
    /// main town (since E09 T8a1 one it owns; since E09 T7b2b with an entrance on the map when it
    /// generates a hero), pick from its offer and a pick of no earlier player, a random hero's
    /// owner), the placed heroes' known hero types, a free type for each random hero's draw (E09
    /// T7b1, TWN-SET-007) and since E09 T7b2b for each main town's hero (TWN-SET-009), starting
    /// armies that can be drawn, the heroes' details by the hero model, E08 T18b), then the
    /// adventure context's part with its own checks (a main town's hero on an entrance a placed
    /// hero already stands on: `SetupError::HeroTile`, `TWN-QUIRK-6`). It builds the game as
    /// [`GameState::new`] does, with the seed 0 (since E09 T37b after the customised types'
    /// entries: each the ruleset's type, named once, valid on its own at experience 0): whether a
    /// setup is valid does not depend on the seed, since every starting army it can draw is valid when its hero type's army has a first
    /// stack and no more stacks than the army's slots (the core checks each stack's counts), and
    /// neither a drawn experience nor a war machine's artifact (worn only where its slot is free)
    /// makes the details invalid, nor do the levels at load (the details are checked at
    /// experience 0 before a custom experience is gained under the bound, and every level the
    /// hero model gives keeps them valid, GAM-SET-002). **Two exceptions, both from the heroes'
    /// draws** (E09 T7b1; since E09 T7b2b the main towns' heroes' too): [`GameSetupError::NoFreeHero`]
    /// when a colour mask ([`GameSetup::hero_masks`]) leaves out a drawing player's colour
    /// (without one every draw takes one free type whatever it draws, so the number of drawn
    /// heroes against the free types decides; with one, an earlier draw may take the last free
    /// type a later player's colour may take, or leave it), and [`GameSetupError::StartingArmy`]
    /// for a random hero with the starting army, or a main town's hero, when the pool holds a type
    /// without a valid one (no original hero type). A setup valid with the seed 0 may then fail with another. The towns'
    /// draws (E09 T7b2a: a random town's faction, a neutral town's garrison and buildings) keep
    /// it valid with the original packs; a town part whose neutral garrison gives more stacks than
    /// the army's slots, or counts past a stack's most, would make the adventure's
    /// `SetupError::Garrison` depend on them.
    ///
    /// # Errors
    ///
    /// The first [`GameSetupError`] found, in that order.
    pub fn validate(&self, rules: &GameRuleset) -> Result<(), GameSetupError> {
        GameState::new(rules, self, 0).map(drop)
    }

    /// How many heroes the build makes beside the placed ones: one per player whose main town
    /// generates one (TWN-SET-009, E09 T7b2b).
    fn generated_heroes(&self) -> usize {
        self.players
            .iter()
            .filter(|player| player.start.main_town.is_some_and(|t| t.generates_hero))
            .count()
    }

    /// The hero the build makes of the prisoner at `index` ([`Self::prisoners`]; GAM-SET-001,
    /// E08 T141a): the prisoners' heroes come after the placed heroes and the heroes the main
    /// towns generate, in the prisoners' order (`HeroId`s past `u16::MAX` held there, as the
    /// build's, which refuses so many heroes). A quest's defeat-a-hero mission names a prisoner by
    /// it (ADV-QST-009, E12 T19).
    pub fn prisoner_hero(&self, index: usize) -> HeroId {
        let place = self.heroes.len() + self.generated_heroes() + index;
        HeroId::new(u16::try_from(place).unwrap_or(u16::MAX))
    }

    /// `hero_type`'s map-wide entry, if the setup customises it ([`Self::custom_types`]; E09
    /// T37b): the first entry naming it.
    pub(crate) fn custom_type(&self, hero_type: HeroTypeId) -> Option<&HeroDetailsSetup> {
        self.custom_types
            .iter()
            .find(|(id, _)| *id == hero_type)
            .map(|(_, entry)| entry)
    }

    /// The adventure context's setup, the heroes' details, the hero pool, the towns' records by
    /// `TownId` and the main towns' heroes: the pool, the players' random factions and the random
    /// heroes' types drawn first from `draws` (TWN-SET-005, TWN-SET-001, TWN-SET-007, TWN-SET-008:
    /// [`town::draw_heroes`], E09 T7b1), then the random towns' factions (TWN-SET-002:
    /// [`town::draw_towns`], E09 T7b2a), then each main town's hero's type in player order
    /// (TWN-SET-009: [`town::main_town_heroes`], E09 T7b2b; their ids after the setup's heroes),
    /// then each town's garrison and buildings in `TownId` order (TWN-SET-004, TWN-SET-003:
    /// [`town::build_towns`]; the garrisons and, since E09 T11, the towns' factions into the
    /// adventure's setup, for its random dwellings tied to a town), then each starting army in
    /// hero id order, then each default experience in hero id order (GAM-HER-001), the main towns'
    /// heroes last in both and since E09 T37b the customised types' records after them (no
    /// starting army; [`town::custom_records`]); a hero with a custom experience at experience 0,
    /// which [`GameState::new`] gives it with its levels (GAM-SET-002). Each hero's details are its
    /// own customisations over its type's map-wide entry ([`HeroDetailsSetup::over`]), the last
    /// part each store hero's as built, by hero id.
    pub(crate) fn adventure_setup(
        &self,
        rules: &GameRuleset,
        draws: &mut Rng,
    ) -> Result<Prepared, GameSetupError> {
        let count = self.players.len();
        let players = u8::try_from(count).map_err(|_| GameSetupError::Players(count))?;
        let params = rules.adventure().params();
        for (index, player) in self.players.iter().enumerate() {
            let after_previous = index
                .checked_sub(1)
                .is_none_or(|previous| self.players[previous].colour < player.colour);
            if !(after_previous && player.colour < params.max_players()) {
                return Err(GameSetupError::Colour(index));
            }
        }
        if let Some(&skill) = self
            .banned_skills
            .iter()
            .find(|&&skill| rules.core().skill(skill).is_none())
        {
            return Err(GameSetupError::BannedSkill(skill));
        }
        // rule: GAM-SET-003
        if let Some(&spell) = self
            .banned_spells
            .iter()
            .find(|&&spell| rules.core().spell(spell).is_none())
        {
            return Err(GameSetupError::BannedSpell(spell));
        }
        if let Some(&artifact) = self
            .banned_artifacts
            .iter()
            .find(|&&artifact| rules.core().artifact(artifact).is_none())
        {
            return Err(GameSetupError::BannedArtifact(artifact));
        }
        // E10 T10a1: the scenario's conditions name what the game has (GAM-VIC-001).
        conditions::check(self, rules)?;
        // rule: TWN-SET-012
        // E09 T47a2: each town's required and banned spells a hero spell of the ruleset's.
        if let Some(refused) = town::town_spell_refused(self, rules) {
            return Err(refused);
        }
        // rule: GAM-HER-001
        // E09 T37b: each customised type the ruleset's and named once, its entry valid on its own
        // at experience 0 (no draw); a hero that takes it has each field its own or the entry's
        // (the hero model checks field by field), so the heroes' draws decide nothing here.
        let mut named = Vec::with_capacity(self.custom_types.len());
        for (type_id, entry) in &self.custom_types {
            let hero_type = rules
                .core()
                .hero_type(*type_id)
                .filter(|_| !named.contains(type_id))
                .ok_or(GameSetupError::CustomType(*type_id))?;
            named.push(*type_id);
            let probe = HeroDetailsSetup {
                experience: Some(0),
                ..entry.clone()
            };
            let built = hero_details(rules.core(), &probe, (*type_id, hero_type), &[], draws);
            h3_heroes::validate(&built, rules.core())
                .map_err(|error| GameSetupError::CustomDetails(*type_id, error))?;
        }
        if self.events.len() > usize::from(u16::MAX) + 1 {
            return Err(GameSetupError::Events(self.events.len()));
        }
        // rule: GAM-CAL-004
        if let Some(index) = self
            .events
            .iter()
            .position(|event| !check_event(rules.core(), count, event))
        {
            return Err(GameSetupError::Event(index));
        }
        // E08 T141a: each prisoner's type the ruleset's and no placed hero's or earlier
        // prisoner's, before any draw.
        let mut prisoner_types = Vec::with_capacity(self.prisoners.len());
        for (index, prisoner) in self.prisoners.iter().enumerate() {
            let t = prisoner.hero_type;
            let hero_type = rules.core().hero_type(t).filter(|_| {
                !self.heroes.iter().any(|hero| hero.hero_type == Some(t))
                    && !self.prisoners[..index].iter().any(|p| p.hero_type == t)
            });
            let Some(hero_type) = hero_type else {
                return Err(GameSetupError::PrisonerType(index));
            };
            prisoner_types.push((t, hero_type));
        }
        // E09 T7b2b: one hero more per main town that generates one (TWN-SET-009); E09 T37b: at
        // most one record per customised type; E08 T141a: one per prisoner.
        let generating = self.generated_heroes();
        let count = self.heroes.len() + generating + self.prisoners.len() + self.custom_types.len();
        if count > usize::from(u16::MAX) + 1 {
            return Err(GameSetupError::Heroes(count));
        }
        let (owners, entrances) = town::check_starts(self, rules)?;
        let mut drawn = town::draw_heroes(self, rules, &owners, draws)?;
        let factions = town::draw_towns(self, rules, &owners, &drawn.factions, draws);
        let generated = town::main_town_heroes(self, rules, &entrances, &mut drawn, draws)?;
        // E09 T37a: each type's record and each player's faction kept (design note §61).
        drawn.pool.record_heroes(&drawn.types);
        drawn.pool.set_factions(&drawn.factions);
        // E09 T37b: a record for each customised type still free (decision 138).
        let records = town::custom_records(self, rules.core(), &drawn.pool);
        let (garrisons, towns): (Vec<_>, Vec<_>) =
            town::build_towns(self, rules, &owners, &factions, draws)
                .into_iter()
                .map(|built| (built.garrison, (built.town, built.town_static)))
                .unzip();
        let all = || self.heroes.iter().chain(&generated);
        let mut heroes = Vec::with_capacity(count);
        let mut machines = Vec::with_capacity(count);
        for ((hero, &(type_id, hero_type)), index) in all().zip(&drawn.types).zip(0..=u16::MAX) {
            let id = HeroId::new(index);
            let (army, given) = match &hero.army {
                HeroArmy::Custom(stacks) => (stacks.clone(), Vec::new()),
                HeroArmy::Starting => starting_army(hero_type, params, draws)
                    .ok_or(GameSetupError::StartingArmy(id))?,
            };
            heroes.push(HeroSetup {
                id,
                owner: hero.owner,
                pos: hero.pos,
                army,
                formation: hero.formation,
                patrol: hero.patrol,
            });
            machines.push(((type_id, hero_type), given));
        }
        // rule: GAM-SET-001
        // E08 T141a (increment 15's design note §15): the prisoners after the build's heroes, each
        // built as a placed hero (its army now, its details below), in no player's list.
        let first_prisoner = heroes.len();
        let mut prisoners = Vec::with_capacity(self.prisoners.len());
        let held = self.prisoners.iter().zip(prisoner_types);
        for ((prisoner, (type_id, hero_type)), index) in held.zip(first_prisoner..) {
            let id = HeroId::new(u16::try_from(index).unwrap_or(u16::MAX));
            let (army, given) = match &prisoner.army {
                HeroArmy::Custom(stacks) => (stacks.clone(), Vec::new()),
                HeroArmy::Starting => starting_army(hero_type, params, draws)
                    .ok_or(GameSetupError::StartingArmy(id))?,
            };
            prisoners.push(PrisonerSetup {
                id,
                army,
                formation: prisoner.formation,
                patrol: prisoner.patrol,
            });
            machines.push(((type_id, hero_type), given));
        }
        let mut details = Vec::with_capacity(count);
        let mut customs = Vec::with_capacity(count);
        // E08 T141a: the prisoners' details after the build's heroes', as a placed hero's.
        let own = all()
            .map(|hero| &hero.details)
            .chain(self.prisoners.iter().map(|prisoner| &prisoner.details));
        for ((own, (hero_type, given)), index) in own.zip(machines).zip(0..=u16::MAX) {
            // rule: GAM-HER-001
            // E09 T37b: its own customisations over its type's map-wide entry (decision 137).
            let custom = self
                .custom_type(hero_type.0)
                .map_or_else(|| own.clone(), |entry| own.over(entry));
            let built = hero_details(rules.core(), &custom, hero_type, &given, draws);
            h3_heroes::validate(&built, rules.core())
                .map_err(|error| GameSetupError::Hero(HeroId::new(index), error))?;
            details.push(built);
            customs.push(custom);
        }
        // E08 T141a: each prisoner its type's record (TWN-SET-005: the type stays a prisoner's).
        for (prisoner, setup) in prisoners.iter().zip(&self.prisoners) {
            drawn.pool.set_record(setup.hero_type, prisoner.id);
        }
        // rule: GAM-SET-004
        // E08 T141a (decision 413): the heroes in the order they join their owners' lists, as the
        // original's start (`placed_heroes_setup` 0x4CAE10 by type, its placed heroes appended at
        // 0x4CAF25; then `main_town_heroes` 0x4CA040 in player order): the placed heroes by hero
        // type (a random one by its drawn type; the id breaks a tie no import makes), then the main
        // towns' heroes.
        let types: Vec<HeroTypeId> = drawn.types.iter().map(|&(id, _)| id).collect();
        let _ = h3_kernel::order::sort_by_unique_key(&mut heroes[..self.heroes.len()], |hero| {
            (types.get(usize::from(hero.id.raw())).copied(), hero.id)
        });
        // E09 T37b: the customised types' records after them, each its entry (checked above) with
        // a drawn default experience when it has none, so valid; no army (a fill gives it).
        for ((type_id, hero_type), entry) in records {
            let id = HeroId::new(u16::try_from(details.len()).unwrap_or(u16::MAX));
            details.push(hero_details(
                rules.core(),
                entry,
                (type_id, hero_type),
                &[],
                draws,
            ));
            drawn.pool.set_record(type_id, id);
            customs.push(entry.clone());
        }
        let setup = AdventureSetup {
            players,
            map: self.map.clone(),
            heroes,
            prisoners,
            difficulty: self.difficulty,
            bans: Bans {
                skills: self.banned_skills.clone(),
                spells: self.banned_spells.clone(),
                // rule: GAM-VIC-016
                // E10 T10a2: the victory's artifact of goals 0 and 10 too, whatever the list.
                artifacts: self
                    .banned_artifacts
                    .iter()
                    .copied()
                    .chain(conditions::victory_artifact(self.victory))
                    .collect(),
            },
            // E08 T62b2: what an event tests (ADV-OBJ-007).
            seats: self
                .players
                .iter()
                .map(|player| Seat {
                    colour: player.colour,
                    human: player.human,
                    team: player.team,
                })
                .collect(),
            // E09 T8a1: one garrison per town, by `TownId` (the setup's towns are the static
            // map's, `TownCount`); since E09 T7b2a each town's as built (TWN-SET-004).
            garrisons,
            // E09 T11: each town's faction from step 2, which a random dwelling tied to a town
            // takes (ADV-DWL-005). After the checks every town has one ([`town::draw_towns`]);
            // were one missing, none is given and the adventure refuses the count.
            town_factions: factions
                .iter()
                .copied()
                .collect::<Option<Vec<_>>>()
                .unwrap_or_default(),
        };
        Ok((setup, details, drawn.pool, towns, customs))
    }
}

/// Whether a timed event fits the game (GAM-CAL-004, E08 T83a): its players those of the game in
/// id order, each once; its resources distinct and the ruleset's, none 0; its first day from 1.
fn check_event(core: &Ruleset, players: usize, event: &TimedEventSetup) -> bool {
    let players_fit = event.players.windows(2).all(|pair| pair[0] < pair[1])
        && event.players.iter().all(|player| player.index() < players);
    let mut seen = Vec::with_capacity(event.resources.len());
    let resources_fit = event.resources.iter().all(|&(resource, amount)| {
        let fresh = !seen.contains(&resource);
        seen.push(resource);
        fresh && amount != 0 && usize::from(resource.raw()) < core.resources().len()
    });
    players_fit && resources_fit && event.first_day >= 1
}

/// The lowest default experience, and the width of its draw (GAM-HER-001: 40 to 90).
pub(crate) const DEFAULT_EXPERIENCE: (u32, u32) = (40, 50);

/// A hero's details when the game is built (GAM-HER-001): the setup's customisations, else the
/// defaults (survey `E08-battles.md` §6.2): level 1; an experience of 40 + a draw of 0 to 50
/// from the setup stream, or 0 with a custom experience, which the levels at load give later
/// (GAM-SET-002, E08 T29); the class's primary skills; the hero type's secondary skills and
/// spells; worn, the spell book when the type starts with one (the first artifact type with the
/// `spell_book` effect, at its first position); then, custom artifacts or not, the Catapult's
/// artifact ([`catapult_artifact`], E24 M6 T3b3) and the artifact of each war machine its
/// starting army gave (GAM-SET-001), each at the first position that takes it, where one does (no
/// worn artifact takes that slot); the maximum spell points (HER-MAN-001).
// rule: GAM-HER-001
pub(crate) fn hero_details(
    core: &Ruleset,
    custom: &HeroDetailsSetup,
    (type_id, hero_type): (HeroTypeId, &HeroType),
    machines: &[CreatureTypeId],
    draws: &mut Rng,
) -> HeroDetails {
    // E24 M6 T3b3 (MCL-Q204): every record's Catapult, a map's own artifacts' too (the original's
    // `hero_reset` 0x4D896D puts artifact 3 at position 16 of every record, `load_hero_body`
    // 0x502612 into a map body's position 16 whatever the map gives there).
    let catapult = catapult_artifact(core);
    let (worn, backpack) = custom.artifacts.as_ref().map_or_else(
        || {
            let book = core
                .artifacts()
                .iter()
                .position(|a| a.effects.contains(&HeroEffect::SpellBook))
                .and_then(ArtifactTypeId::from_index)
                .filter(|_| hero_type.spell_book);
            let items: Vec<ArtifactInstance> =
                book.into_iter().chain(catapult).map(Into::into).collect();
            (h3_heroes::wearing(core, &items), Vec::new())
        },
        |a| (a.worn.clone(), a.backpack.clone()),
    );
    let mut details = HeroDetails {
        hero_type: type_id,
        level: 1,
        experience: custom.experience.map_or_else(
            || {
                let (low, width) = DEFAULT_EXPERIENCE;
                low + draws.range_inclusive(0, width)
            },
            |_| 0,
        ),
        offered: OfferLevels::default(),
        primary: custom.primary.unwrap_or_else(|| {
            core.hero_class(hero_type.class)
                .map_or([0; 4], |class| class.primary)
        }),
        skills: custom
            .skills
            .clone()
            .unwrap_or_else(|| hero_type.skills.clone()),
        worn,
        backpack,
        spells: custom
            .spells
            .clone()
            .unwrap_or_else(|| hero_type.spells.clone()),
        mana: 0,
        // None at a map's start (HER-ADV-008): a map holds no hero's bonuses.
    };
    if custom.artifacts.is_some() {
        catapult
            .into_iter()
            .for_each(|id| wear_artifact(&mut details, core, id));
    }
    wear_machines(&mut details, core, machines);
    details.mana = h3_heroes::max_mana(&details, core);
    details
}

/// The Catapult's artifact: the first artifact type that places a war machine with the
/// `catapult` flag ([`h3_heroes::catapult`]), as [`wear_machines`] takes a machine's first. Every
/// hero wears it (GAM-HER-001, E24 M6 T3b3), as the original's every hero wears the Catapult; the
/// battle sets the siege's up itself (BAT-SIE-009, HER-WAR-001). The packs' is artifact 3, so the
/// search stops there.
fn catapult_artifact(core: &Ruleset) -> Option<ArtifactTypeId> {
    core.artifacts()
        .iter()
        .position(|a| a.war_machine.is_some_and(|m| h3_heroes::catapult(core, m)))
        .and_then(ArtifactTypeId::from_index)
}

/// The artifact of each war machine in `machines` (a starting army's, GAM-SET-001) worn at the
/// first position that takes it, where one does (GAM-HER-001; a worn one's slot takes no second:
/// nothing). Since E09 T37a a tavern hero's fill too (TWN-TAV-002).
pub(crate) fn wear_machines(
    details: &mut HeroDetails,
    core: &Ruleset,
    machines: &[CreatureTypeId],
) {
    for &machine in machines {
        let artifact = core
            .artifacts()
            .iter()
            .position(|a| a.war_machine == Some(machine))
            .and_then(ArtifactTypeId::from_index);
        artifact
            .into_iter()
            .for_each(|id| wear_artifact(details, core, id));
    }
}

/// `artifact` worn at the first position that takes it, where one does (a worn one's slot takes
/// no second: nothing).
fn wear_artifact(details: &mut HeroDetails, core: &Ruleset, artifact: ArtifactTypeId) {
    let at = h3_heroes::first_position(details, core, artifact);
    at.and_then(|at| details.worn.get_mut(at.0))
        .into_iter()
        .for_each(|place| *place = Some(ArtifactInstance::from(artifact)));
}

/// A hero type's starting army drawn from `draws` ([`draw_starting_army`], GAM-SET-001) with the
/// war machines it gave; `None` for a type without a first stack or with more starting slots than
/// an army has (the setup refuses it, [`GameSetupError::StartingArmy`]). Since E09 T37a a tavern
/// hero's fill too (TWN-TAV-002).
pub(crate) fn starting_army(
    hero_type: &HeroType,
    params: &AdventureParams,
    draws: &mut Rng,
) -> Option<(Vec<ArmyStack>, Vec<CreatureTypeId>)> {
    let first = hero_type
        .army
        .split_first()
        .filter(|_| hero_type.army.len() <= usize::from(params.army_slots()))?;
    Some(draw_starting_army(
        first,
        hero_type,
        params.starting_stack_chances(),
        draws,
    ))
}

/// Draws a hero's starting army from its type's starting slots (GAM-SET-001): the first slot's
/// stack always; each later slot with its chance, a roll of 1 to 100 at most the chance, slots
/// past the chances never. The given stacks take the army's slots from 0 in order, each with a
/// count drawn between its bounds. The original's starting slots are the first stack, the war
/// machines, then the other stacks (its hero table has every war machine in the second of three
/// slots; the packs keep the war machines apart, `HeroType::war_machines`). A war machine's slot
/// is rolled like the others but gives no stack: the given war machines are returned, and the
/// hero wears their artifacts (GAM-HER-001, E08 T18b). Draws in the original's order
/// (0x4C9730): the first count, then per later slot its roll and, when given, its count.
// rule: GAM-SET-001
fn draw_starting_army(
    (first, rest): (&StartingStack, &[StartingStack]),
    hero_type: &HeroType,
    chances: &[u8],
    rng: &mut Rng,
) -> (Vec<ArmyStack>, Vec<CreatureTypeId>) {
    let mut army = vec![draw_stack(0, first, rng)];
    let mut machines = Vec::new();
    let later = hero_type
        .war_machines
        .iter()
        .map(|&machine| Err(machine))
        .chain(rest.iter().map(Ok));
    for (slot, &chance) in later.zip(chances) {
        if rng.range_inclusive(1, 100) > u32::from(chance) {
            continue;
        }
        match slot {
            Ok(stack) => {
                let next = u8::try_from(army.len()).unwrap_or(u8::MAX);
                army.push(draw_stack(next, stack, rng));
            }
            Err(machine) => machines.push(machine),
        }
    }
    (army, machines)
}

/// One stack of a starting army in army slot `slot`, its count drawn between its bounds.
fn draw_stack(slot: u8, stack: &StartingStack, rng: &mut Rng) -> ArmyStack {
    let [low, high] = stack.count;
    ArmyStack {
        slot,
        creature: stack.creature,
        count: rng.range_inclusive(u32::from(low), u32::from(high)),
    }
}
