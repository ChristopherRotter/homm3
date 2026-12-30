//! The whole game (ADR-0017, E08), the first application crate: the game's setup and state,
//! players, turn groups and the calendar, an RNG stream per player, pending decisions, command
//! routing to the contexts and the projections across them, behind one entry point
//! (`apply`, `legal_commands`, `observe`, `project`). It depends on the domain contexts it
//! wires (`h3-adventure` from increment 1; `h3-heroes` and `h3-battle` from increment 3); no
//! domain crate depends on it (ADR-0015 point 1).
//!
//! So far: the game's rules ([`GameRuleset`]) and setup ([`GameSetup`]) with its validation
//! (E08 T6a); the state ([`GameState`]) with the starting armies' draw, the players' streams,
//! sequential turns, the calendar, and [`apply`] with `EndTurn` (T6b); the adventure's commands
//! (`MoveHero`, T7b); [`observe`] and [`project`] for a player [`Viewer`] (T8b1);
//! [`legal_commands`] and, per hero, [`legal_moves`] (T8b2a); each player's treasury with the
//! starting resources of the game's difficulty (T13a) and the gains of visits (T13b); pending
//! decisions, the Cartographer's offer, and their answers ([`Answer`], T14b); the border guard's
//! offer, whose acceptance checks that it still stands (T15a); battles (T19a); the heroes'
//! progression (T29) and the level-ups as decisions ([`Answer::LevelUp`],
//! [`default_answer`]; T30); the management commands ([`Manage`]) with their per-hero listing
//! ([`legal_management`], [`split_range`]) and the tactics flag in battle (T51a); the meetings
//! with Scholar and the army dialogs as decisions, during which the management commands name
//! two armies ([`GameState::meeting`], [`GameState::army_dialog`]; T51b); the answers typed by
//! the decision's kind, the choices (a treasure chest's, the Arena's, a School's) and the
//! University as decisions ([`GameState::choice`], [`GameState::university`]; T63a); for a
//! server keeping each viewer's view by its events (SRV-Q26, SRV-Q27; the adventure lane's
//! inbox work of 2026-11-11), what a viewer newly sees since an explored grid of its own
//! ([`reveal`]), the heroes' movement changes told last, and each battle as it ended to the sink
//! ([`Sink::battle_ended`]); the system actor's own commands for a player whose time ran out
//! ([`SystemCommand`], E16 M5 T14); an own hero's facts on the map, its stacks' numbers, morale
//! and luck with it ([`facts`], [`hero_facts`], E24 M6 T1b1).
//!
//! Logic crate: pure, deterministic, `no_std` + `alloc` (ADR-0003, ADR-0005). The lint header
//! below is required and checked by `cargo xtask check-arch`.
#![no_std]
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::float_arithmetic,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::exit
)]
#![warn(missing_docs)]

extern crate alloc;

mod command;
pub mod computer;
mod conditions;
mod defended;
mod end;
pub mod facts;
mod garrisons;
mod glance;
mod held;
mod legal;
mod looks;
mod manage;
mod observe;
mod ruleset;
mod rumour;
mod scenario;
mod setup;
mod start;
mod state;
mod system;
mod town;
mod treasury;
pub mod visions;

#[cfg(test)]
mod tests;

pub use command::{
    Actor, AltarAnswer, Answer, ArenaChoice, ChestChoice, Consent, GameCommand, GameCommandError,
    GameEvent, HillFortAnswer, HireAnswer, MapCastError, MarketAnswer, NoopSink, SchoolChoice,
    Sink, SkillOffer, TavernAnswer, UniversityAnswer, VisitRest, apply,
};
/// The scenario's conditions as the setup gives them (E10 T10a1; GAM-VIC-001): what a
/// [`GameSetup`]'s `victory` and `loss` hold; since T10a2b their view
/// ([`GameObservation::conditions`]).
pub use conditions::{
    ConditionsView, Goal, GoalKind, GoalView, Loss, LossKind, LossView, Victory, VictoryView,
};
pub use defended::defended;
pub use end::{Defeat, DefeatReason, EndReason, EndTown, GameResult, Score};
pub use facts::{
    FactsInputs, HeroFacts, StackFacts, facts_from, hero_facts, hero_facts_of, own_facts,
};
pub use garrisons::MapGarrisonView;
pub use glance::{HeroQuickView, QUICK_TOP, QuickFacts, shown_stacks};
/// A map Tavern's visit (E09 T39a; `h3_adventure`'s type): what [`GameState::tavern`] gives.
pub use h3_adventure::TavernVisit;
/// An Altar of Sacrifice's visit, its places, its refusals and what its window offers (E08 T134a;
/// `h3_adventure`'s types): what [`GameState::altar`], [`AltarAnswer`],
/// [`GameCommandError::Altar`] and [`DecisionView::Altar`] carry.
pub use h3_adventure::{
    ALTAR_BACKPACK_PLACES, ALTAR_SLOTS, ALTAR_WORN_PLACES, AltarArtifact, AltarError, AltarOffers,
    AltarPlaces, AltarScreens, AltarStack, AltarVisit,
};
/// What [`reveal`] answers of the adventure map and the grid it reads (SRV-Q26 (a);
/// `h3_adventure`'s types): a server keeps each viewer's last explored grid.
pub use h3_adventure::{AdventureReveal, BitGrid, RevealedTile};
/// The army commands a [`Manage::Army`] carries (E08 T51a; `h3_adventure`'s, ADR-0016 point 3).
pub use h3_adventure::{ArmyCommand, ArmyCommandError, ArmyRef, ArmySlot};
/// A market's visit, its place, its refusals, what its window offers and its screens (E08 T133b;
/// the place since E09 T58a1, the artifact sale's offers since E09 T58b; `h3_adventure`'s types):
/// what [`GameState::market`], [`GameCommandError::Market`] and [`DecisionView::Market`] carry.
pub use h3_adventure::{
    ArtifactSaleOffer, Lot, MarketError, MarketOffers, MarketPlace, MarketScreen, MarketVisit,
    SaleOffer, StockEntry, TradeOffer,
};
/// A choice's and a University's views (E08 T63a; `h3_adventure`'s types): what
/// [`DecisionView::Choice`] and [`DecisionView::University`] show.
pub use h3_adventure::{Choice, ChoiceKind, UniversityPlace, UniversityVisit};
/// What Visions shows of a wandering monster (E12 T31, ADV-INF-006; `h3_adventure`'s types): what
/// [`monster_glance`] answers.
pub use h3_adventure::{GlanceAnswer, MonsterGlance};
/// What a right press on a tile tells beside the view (E24 L3, ADV-INF-009; `h3_adventure`'s types):
/// what [`tile_glance`] answers.
pub use h3_adventure::{GuardKind, TileGlance};
/// A Hill Fort's visit, its rows and its refusals (E08 T134b1; `h3_adventure`'s types): what
/// [`GameState::hill_fort`], [`GameCommandError::HillFort`] and [`DecisionView::HillFort`] carry.
pub use h3_adventure::{HillFortError, HillFortRow, HillFortVisit};
/// A hire dialog, its army, source and refusals (E08 T95b; `h3_adventure`'s types): what
/// [`GameState::hire_dialog`], [`GameEvent::HireOpened`], [`DecisionView::Hire`] and
/// [`GameCommandError::Hire`] carry.
pub use h3_adventure::{HireDialog, HireError, HireSource, HireTarget};
/// A University's slot state for a hero (`h3_heroes`' derivation, HER-CHG-004), which
/// [`DecisionView::University`] shows (E08 T63a).
pub use h3_heroes::SlotState;
/// The hero changes a battle's outcome applies, which [`GameEvent::HeroChanged`] carries (E08
/// T19a2a; `h3_heroes`' types).
pub use h3_heroes::{ArtifactPlace, HeldStep, HeroChange};
/// A hero's movement levels from its details ([`GameState::hero`]): whether it flies or walks on
/// water (E08 T42, for the adventure's benchmarks; `h3_heroes`' derivation, HER-ADV-005).
pub use h3_heroes::{Movement, movement};
/// The worn artifacts' positions (E08 T49a, ADR-0013 point 1): a [`HeroArtifactsSetup`]'s are
/// `h3_heroes`' (the map's import equips a map's entries where they are taken, since E08 T49b
/// with Titan's Thunder's Spell Book; `wearing` places a list).
pub use h3_heroes::{Position, equip, positions, takes, wearing};
/// The week's kind (TWN-GRO-002, E09 T26a2; the town crate's type, design note `E09-design.md`
/// §42): [`GameState::week`], [`GameEvent::WeekStarted`]'s and [`GameObservation::week`].
pub use h3_towns::WeekKind;
/// The town context's command and its refusals (E09 T18b1; `h3_towns`' types): what
/// [`GameCommand::Town`], [`GameCommandError::Town`] and [`GameEvent::TownBuilt`] carry, and a
/// [`TownBuildingsView`]'s sets (E09 T18b2a); since E09 T59b2 the army a transformation names.
pub use h3_towns::{
    BuildingId, BuildingSet, TownArmy, TownCommand, TownCommandError, TownHeroChange,
};
/// A town's setup as the map gives it (E09 T7a1; `h3_towns`' types): what a [`GameSetup`]'s towns
/// hold, re-exported so that a map's import builds them through this crate.
pub use h3_towns::{
    BuildingsSetup, GarrisonCreature, GarrisonStack, SlotSet, TownEventSetup, TownFaction,
    TownSetup,
};
/// What a Portal of Summoning holds and a town's counts by creature index (E09 T26b; `h3_towns`'
/// types): a [`TownBuildingsView`]'s `portal` and `available` (since E09 T91e by the part's
/// length, design §169; a [`TownScreenView`]'s too); since E09 T47b its `guild`'s slots; since E09
/// T68b its `pond`'s week.
pub use h3_towns::{Counts, GuildSlots, PondDraw, Summoned};
pub use held::{
    HeldArtifact, HeldLift, HeldRefusal, TradeHeld, book_with, held_artifact, trade_held,
};
pub use legal::{
    cast_target_refusal, default_answer, hire_range, legal_cast_targets, legal_commands,
    legal_management, legal_moves, legal_route, legal_town_management, legal_ways, monster_glance,
    split_range, tile_glance,
};
pub use looks::{Biographies, HeroLook, HeroLooks, biography};
pub use manage::{MOST_HELD_STEPS, Manage, ManageError, MeetingPart};
pub use observe::{
    AltarView, DecisionView, GameObservation, GameReveal, GuardsSeen, HeroInfo, HillFortRowView,
    HillFortState, HillFortView, HireCreature, HireSeen, HireView, LevelUpView, MarketSeen,
    MarketView, PlayerView, Viewer, decision, observe, project, reveal,
};
pub use ruleset::{GameRuleset, RulesetMismatch};
pub use rumour::{LeaderStatistic, Region, Rumour, rumour};
pub use scenario::{BegunView, NamedMonster, NamedTown, ScenarioView, scenario};
pub use setup::{
    Bonus, BonusArtifact, BonusChoice, ComputerKind, DEFAULT_DIFFICULTY, GameHeroSetup,
    GamePrisonerSetup, GameSetup, GameSetupError, Handicap, HeroArmy, HeroArtifactsSetup,
    HeroDetailsSetup, PlayerSetup, TimedEventSetup,
};
pub use state::{BookSpell, GameState, MonthKind, OpenBattle, Trade};
pub use system::SystemCommand;
pub use town::hire::{HiredPart, TavernError};
pub use town::market::MerchantsView;
pub use town::offer::TownOffer;
pub use town::pool::{HeroStatus, PlayerTavern};
pub use town::puzzle::{
    ObeliskCount, PuzzleOrigin, PuzzleTile, PuzzleView, puzzle, puzzle_opened, puzzle_origin,
};
pub use town::screen::{
    AllyHeroView, AllyScreen, AllySeen, GrowthInputs, TownScreenView, town_screen,
};
pub use town::tavern::{TAVERN_BACKPACK_SHOWN, TavernHero, TavernHeroView, TavernPart};
pub use town::thieves::{
    DEN_LEVEL, GUILD_LEVELS, GuildHero, GuildPart, GuildPlayer, GuildRanking, GuildRow, PlayerKind,
    ThievesGuildView, thieves_guild,
};
pub use town::upgrade::UpgradeOffer;
pub use town::view::{
    GarrisonStackView, GarrisonView, OWNER_LEVEL, TAVERN_LEVELS, TownBuildingsView, TownOwnerView,
    TownView,
};
pub use town::{FactionChoice, FactionSet, MainTown, PlayerStart};

/// Version of the game state's canonical hash encoding (`docs/08-work-process.md`, "Versions";
/// owned by the adventure lane). Bump it with any change to what the hash covers. v1 (E08 T6b):
/// the first encoding ([`GameState`]'s `CanonicalHash`). v2 (E08 T13a): each player's treasury.
/// v3 (E08 T14b): the pending decisions. v4 (E08 T15a): an offer's kind. v5 (E08 T18b): the
/// store of heroes. v6 (E08 T19a): the battles among the decisions. v7 (E08 T20b1): the
/// wandering monsters' offer kinds and whether a guard's visit waits for an offer's answer. v8
/// (E08 T21a): a guarded pile's offer to fight. v9 (E08 T27): a hero's offers' levels. v10 (E08
/// T29): the heroes' progression (the scenario's level limit and banned skills, the level seeds).
/// v11 (E08 T30): the level-ups among the decisions. v12 (E08 T49a): a hero's worn artifacts by
/// position. v13 (E08 T51b): the meetings and the army dialogs among the decisions. v14 (E08
/// T54): whether each player counts as human, each hero's sex the map gave. v15 (E08 T60a): a
/// hero's battle bonuses. v16 (E08 T62a): a gift's price and a find's question among the offer
/// kinds. v17 (E08 T62b1): Pandora's Box's and the Pyramid's questions among the offer kinds.
/// v18 (E08 T63a): the choices (a chest's, the Arena's, a School's) and the Universities among
/// the decisions. v19 (E08 T63b): the rests (GAM-DEC-007), the guard's wait no longer in a
/// decision. v20 (E08 T72): the adventure's boats, each hero's boat and day's maximum (the
/// adventure state hash v16). v21 (E08 T84a): an army dialog's holder (a join's group or a
/// mine's guards, the Leave Guards dialog). v22 (E08 T85b): the month's kind and the map's
/// timed events. v23 (E09 T7b1): the hero pool (TWN-SET-005: each hero type's status and colour
/// mask), after the store of heroes. v24 (E09 T7b2a): the store of towns (`h3_towns::Towns`'
/// encoding, the town state hash), after the hero pool. v25 (E08 T95b): the hire dialogs among the
/// decisions (GAM-DEC-008: the owner, the target, the source). v26 (E09 T17a): the store of
/// towns' encoding v2, each town's day's mark (`h3_towns::Town::built_today`, E09 design §26).
/// v27 (E08 T105b1): the held jump after a battle at a teleporter's exit among the rests (its
/// tag 4, then the exit; increment 11's design note §13, which planned v26 before E09 T17a). v28
/// (E09 T25a): the store of towns' encoding v3, each town's available creatures and Portal
/// (`h3_towns::Town::available`, `portal`; E09 design §40). v29 (E08 T114a2): a map garrison's
/// exchange among the decisions (GAM-DEC-009: its tag 8, the owner, the hero, the garrison's index,
/// type and anchor; increment 12's design note §13 and §17). v30 (E09
/// T26a2): the week's kind (`h3_towns::WeekKind`) and whether the map is RoE's after the month's
/// kind, the towns' stream after the game's (TWN-GRO-002; E09 design §42). v31 (E08 T115a): the
/// store of heroes' details without the battle bonuses (the hero on the map's since, in the
/// adventure state hash v23; increment 12's design note §12.7). v32 (E09 T27): a hire
/// dialog's town target and sources (its target's tag 1, the garrison's town; its source's tag 1,
/// a town's index, and tag 2, its Portal; TWN-REC-001, -002, E09 design §49). v33 (E09 T37a): the
/// taverns' stream after the towns'; the hero pool's offered status, each type's record and away
/// record, each player's faction and two tavern slots with their returning marks (TWN-TAV-002,
/// E09 design §61). v34 (E09 T39a): a map Tavern's decision among the decisions (GAM-DEC-010: its
/// tag 9, the owner, the hero, the Tavern's type and anchor, its visitable tile). v35 (E08 T133b):
/// a market's decision among the decisions (GAM-DEC-011: its tag 10, the owner, the hero, the
/// market's object index, type and anchor). v36 (E08 T134a): an Altar of Sacrifice's decision
/// among the decisions (GAM-DEC-012: its tag 11, the owner, the hero, the Altar's object index,
/// type and anchor). v37 (E08 T134b1): a Hill Fort's decision among the decisions (GAM-DEC-013:
/// its tag 12, the owner, the hero, the Hill Fort's object index, type and anchor). v38 (E09
/// T47a2): the store of towns' encoding v4, each town's guild slots and Mana Vortex flag and each
/// static part's Aurora set (`h3_towns::Town::guild`, `vortex`, `TownStatic::aurora`; E09 design
/// §86); the towns' stream's first draws the guilds' at the build (E09 decision 179). v39 (E08
/// T141a, increment 15's design note §15): the store holds each prisoner's details after the
/// build's heroes and before the customised types' records, its type's record its own; the
/// encoding is unchanged, the build's (and the setup stream's draws after the build's heroes')
/// are not. v40 (E09 T58a1, the town lane's, `cross-lane`; GAM-DEC-011 amended): a market's
/// decision writes its hero as an option (0 for none, else 1 and the hero) and its place's tag
/// before the place's fields (0: a map object's index, type and anchor; 1: a town's id). v41 (E10
/// T3a, E10 design note §2): each player's team after its human flag (GAM-TEM-001). v42 (E09
/// T59b1, the town lane's, `cross-lane`; GAM-DEC-006 amended): a University's decision writes its
/// place's tag before the place's fields (0: a map object's type and anchor; 1: a town's id). v43
/// (E10 T4, design note §8): each player's defeat and days without a town after its acting flag,
/// the game's result after the players (GAM-END-001 to -007). v44 (E10 T10a2, design note §24,
/// §25): the scenario's conditions as the build settled them and their two latches after the
/// fixtures' switch (GAM-VIC-001, -002); the build's draws leave out the victory's artifact of
/// goals 0 and 10 (GAM-VIC-016). v45 (E09 T68b, the town lane's, `cross-lane`; merged after v44,
/// which it had taken): the store of towns' encoding v5, each town's Mystic Pond's week
/// (`h3_towns::Town::pond`, TWN-PND-001; E09 design §126); the towns' stream's week draws the Ponds'
/// after the Vortex flags. v46 (F5, ADR-0017 point 13): a walk in progress among the decisions
/// (GAM-DEC-014: its tag 13, the owner, the steps taken, then the plan: the hero, its start, the
/// path, each step's points and stop flag, the points at the end, the end's tag and fields;
/// `h3_adventure::WalkPlan`'s encoding). v47 (E24 M6 T3a, the map-client sub-lane's,
/// `cross-lane`; GAM-HER-006): the heroes' looks the map gives after the heroes' sexes in the
/// progression's encoding (the disposed heroes' by type, each hero's own by id). v48 (E24 M6 T3b3,
/// the map-client sub-lane's, `cross-lane`; GAM-HER-001 amended, MCL-Q204): every hero record
/// wears the Catapult at its position from the build or its tavern draw on; the encoding is
/// unchanged, the store of heroes' content is not. v49 (E09 T88, the town lane's, `cross-lane`;
/// TWN-NAM-001): the store of towns' encoding v6, each town's name as the map's text or its place
/// in a record's list, an unnamed town's drawn at the build (the setup stream's last draws, after
/// the Grail's place; E09 design §162). v50 (E24 M8 T6c, the map-client lane's, `cross-lane`;
/// GAM-BAT-017, GAM-BAT-015 amended): each player's Quick Combat setting after its acting flag;
/// the encoding of the battles is unchanged, their content is not (a hidden battle's mark, a human
/// side's retreat facts). v51 (E24 M6 T6c1a, the map-client sub-lane's, `cross-lane`;
/// design note `E24-design-m6.md` §6.33; GAM-RUM-001, -002): the hero pool's
/// encoding ends with the tavern's rumour's block (0 none, else 1, the rumours' stream, the rumour's
/// tag and what it names, the text rows' and the map's rumours' used flags). v52 (E24 L5, the
/// map-client sub-lane's, `cross-lane`; GAM-CAL-005): the names of the month and the week (each 0
/// for none, else 1 and the name) after whether the map is RoE's.
pub const GAME_STATE_HASH_VERSION: u32 = 52;
