//! The town context (ADR-0028, E09): every town's own record (its faction, the buildings built and
//! forbidden, its map events, its name), its setup at the game's build, the store of towns by
//! `h3_contracts::TownId`, the rules and derivations over a town (the hall and the day's income,
//! the fort level, the siege's facts, the reveal radius, the Tavern, the Capitol's limit), its
//! ruleset part and that part's compiler.
//! The town on the map (its tiles and entrance, owner, garrison and visiting hero) is the
//! adventure's; `h3-game` composes the two, and no domain crate depends on this one (ADR-0028
//! points 1, 2 and 6).
//!
//! So far: the ruleset part ([`TownRuleset`], its compiler and canonical hash; E09 T5a1), the
//! buildings' ids and sets, a town's record ([`Town`], [`TownStatic`]) and the store of towns
//! ([`Towns`]) with its canonical hash (E09 T6a), the derivations over a town and the part (E09
//! T6b): the hall and the day's income ([`hall_level`], [`daily_income`]; E09 T68a the Treasury's
//! gold, [`treasury_gold`]), the siege's facts
//! ([`fort_level`], [`siege`], [`siege_obstacles`], [`defender_bonus`]), the reveal, the Tavern
//! and the Capitol's limit with the store's first write ([`reveal`], [`has_tavern`],
//! [`Towns::apply_capitol_limit`]), and the two version constants; the town's setup at the
//! game's build (E09 T6c): what the map gives ([`TownSetup`]) and the functions the game calls
//! with the setup stream ([`town_buildings_setup`], [`town_garrison`], [`town_setup`]).
//! Increment 2 (construction, E09 design Part D): the day's mark ([`Town::built_today`]), what a
//! build does ([`built_with`]) and the store's writes of a build, a day's start and a capture
//! ([`Towns::build`], [`Towns::start_day`], [`Towns::captured`]) with the town's public facts
//! ([`TownFacts`]; E09 T17a), the hall's offer and tests ([`buildable`], [`possible`],
//! [`check_build`]), the town command ([`TownCommand`], [`TownCommandError`]) and a town event's
//! buildings ([`event_buildings`]; E09 T17b). Increment 3 (growth, E09 design Part E): a
//! dwelling's growth ([`growth`] with the game's [`GrowthInputs`]; E09 T25a), the week's kind and
//! growth and the month's ([`WeekKind`], [`week_growth`], [`MonthGrowth`], [`month`]; E09 T25b1),
//! a neutral town's garrison week and the Portal's draw ([`garrison_week`], [`summon`]; E09
//! T25b2); recruitment ([`recruit_source`], [`recruiting`], [`recruit_stock`], [`check_recruit`], [`recruit`];
//! E09 T27); the town's two bars ([`TownHeroChange`]; E09 T28a). Increment 4 (the Tavern, E09
//! design Part F): the tavern weights and the hire's price in the part (E09 T36), a hire's town
//! half ([`check_hire`]; E09 T38a1). Increment 5 (the mage guild, E09 design Part G): the guild
//! weights, roles and parameters in the part (E09 T46), the guild's draw, what it shows and the
//! Aurora set ([`draw_guild`], [`guild_level`], [`shown`], [`aurora_set`]; E09 T47a1), what a hero
//! learns there ([`teaches`]; E09 T48a), the spell points a town gives ([`refills`], [`vortex`];
//! E09 T49a1). Increment 7: the Lighthouse's towns ([`has_lighthouse`]; E09 T68c), the Necromancy's
//! towns part ([`necromancy_points`]; E09 T69a), the creature upgrade ([`town_upgrades`],
//! [`upgrade_price`]; E09 T70; a specialty's target, [`upgrade_targets`], E09 T92d). Increment 8: the puzzle map's arithmetic, the count, the ranks
//! and their pieces, the view's origin and its shown tiles ([`PuzzleParams::uncovered`],
//! [`PuzzleParams::ranks`], [`Puzzle::pieces`], [`PuzzleParams::origin`],
//! [`PuzzleParams::shown`]; E09 T81a). Increment 9: the town's name, drawn at the game's build
//! ([`TownName`], [`Towns::draw_names`]; E09 T88).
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

mod build;
mod building;
mod capture;
mod command;
mod cover;
mod derive;
#[cfg(test)]
mod fixture;
mod garrison;
mod growth;
mod guild;
mod income;
mod lighthouse;
mod market;
mod name;
mod necromancy;
mod owner;
mod pond;
mod portal;
mod puzzle;
mod record;
mod recruit;
mod ruleset;
mod service;
mod setup;
mod siege;
mod store;
mod tavern;
mod upgrade;
mod view;
mod visit;
mod week;
mod world;

pub use build::{buildable, built_with, check_build, event_buildings, possible};
pub use building::{BuildingId, BuildingSet, MAX_BUILDINGS};
pub use capture::{capitol_limit, reveal};
pub use command::{TownArmy, TownCommand, TownCommandError, TownHeroChange};
pub use cover::{cover_radius, sight_radius};
pub use garrison::{GarrisonWeek, garrison_week};
pub use growth::{GrowthInputs, added_creatures, event_creatures, growth};
pub use guild::{
    GuildOffers, GuildSets, GuildSlots, MAX_GUILD_SLOTS, SpellSet, aurora_set, check_spell_book,
    draw_guild, guild_level, guild_offers, has_aurora, opening_gives, refills, shown, shown_slots,
    teaches, vortex,
};
/// The moat's kind a town record gives (the battle's contract type, ADR-0023 point 2).
pub use h3_contracts::Moat;
/// The primary skill a building's [`VisitPrimary`] gives (the hero model's, `h3-heroes`).
pub use h3_heroes::PrimarySkill;
pub use income::{daily_income, hall_level, treasury_gold};
pub use lighthouse::has_lighthouse;
pub use market::{TownMarket, check_market, marketplaces};
pub use name::TownName;
pub use necromancy::necromancy_points;
pub use owner::{OwnerBonuses, owner_bonuses};
pub use pond::{PondDraw, draw_pond, has_pond};
pub use portal::{has_portal, summon};
pub use record::{MAX_AVAILABLE, Summoned, Town, TownEvent, TownStatic};
pub use recruit::{
    RecruitError, RecruitSource, check_recruit, recruit, recruit_source, recruit_stock, recruiting,
};
pub use ruleset::{
    Building, BuildingDef, BuildingRoles, CreatureLine, CreatureLineDef, DefenderBonus, Dwelling,
    GarrisonRow, GarrisonWeekParams, Horde, MAX_BUILDING_SLOTS, MAX_CREATURE_INDEXES, MAX_LINES,
    MAX_MERCHANTS_STOCK, MAX_NECROMANCY_BASIS_POINTS, MAX_OWNER_BONUS, MAX_PUZZLE_PIECES,
    MAX_PUZZLE_TILES, MAX_STEPS, MAX_TOWN_NAMES, Puzzle, PuzzleParams, PuzzlePiece, Reveal,
    TownCompileError, TownDef, TownOverride, TownPack, TownParams, TownParamsDef, TownPatch,
    TownRecord, TownRuleset, VisitPrimary, WeekParams,
};
pub use service::{
    BoatSale, ServiceOffers, TransformerSale, UniversitySale, WarMachineSale, castle_gate_built,
    check_boat, check_castle_gate, check_transformer, check_university, check_war_machine,
    serves_garrison, service_offers, war_machine_buildings,
};
pub use setup::{
    BuildingsSetup, BuiltTown, GarrisonCreature, GarrisonStack, SlotSet, TownEventSetup,
    TownFaction, TownSetup, TownSetupError, town_buildings_setup, town_garrison, town_setup,
    without_water,
};
pub use siege::{defender_bonus, fort_level, siege, siege_obstacles};
pub use store::{MAX_TOWNS, TownFacts, Towns};
pub use tavern::check_hire;
pub use upgrade::{TownUpgrades, town_upgrades, upgrade_price, upgrade_targets};
pub use view::{Counts, has_tavern};
pub use visit::{BuildingVisit, VisitGain, building_visit};
pub use week::{
    MonthGrowth, WeekKind, building_week, draw_week, month, week_creatures, week_growth,
};
pub use world::TownShown;

/// Version of the store of towns' canonical hash encoding, which the game state hash folds in
/// (ADR-0028 points 4 and 9; `docs/08-work-process.md`, "Versions"; owned by the town lane). Bump
/// it with any change to what the hash covers. v1 (E09 T6a; the constant since T4b): the first
/// encoding, the town count, each town's faction, ever-built and forbidden buildings, then each
/// town's static part (its name, its events), in `TownId` order ([`Towns`]' `hash_into`). v2
/// (E09 T17a): each town's day's mark after its forbidden set ([`Town::built_today`]; E09 design
/// §26). v3 (E09 T25a): each town's fourteen available counts and its Portal after its mark
/// ([`Town::available`], [`Town::portal`]; E09 design §40). v4 (E09 T47a2): each town's guild
/// slots and Mana Vortex flag after its Portal, each static part's Aurora set after its events
/// ([`Town::guild`], [`Town::vortex`], [`TownStatic::aurora`]; E09 design §86). v5 (E09 T68b):
/// each town's Mystic Pond's week after its Mana Vortex flag ([`Town::pond`]; E09 design §126).
/// v6 (E09 T88): each static part's name as a [`TownName`]: 0 none, 1 and the map's text, 2 and
/// the list's faction and index (TWN-NAM-001; E09 design §162). v7 (E24 L5, the map-client
/// sub-lane's, `cross-lane`; TWN-CAP-004): each town's place among the towns taken after its
/// Mystic Pond's week ([`Town::taken`]).
pub const TOWN_STATE_HASH_VERSION: u32 = 7;

/// Version of the town ruleset part's canonical hash encoding (ADR-0028 points 5 and 9; owned by
/// the town lane). v1 (E09 T5a1; the constant since T4b): the first encoding, the parameters and
/// the factions' town records ([`TownRuleset`]'s `hash_into`). v2 (E09 T5b2a): each building's
/// automatic set (`auto_with`, the hordes' upgrade). v3 (E09 T8c2): Visions' factor, least
/// radius and creatures in the parameters (TWN-VEW-003). v4 (E09 T16a): each building's
/// requirements (the closure) and cost, and the role `shipyard` (E09 design §24). v5 (E09 T25a): the
/// roles `horde`, `portal` and `week_of`, each record's `roe`, the week's and the garrison week's
/// parameters (E09 design §38). v6 (E09 T28a): the most heroes on the map in the parameters
/// (TWN-ROW-003, design §53). v7 (E09 T36): the hire's price in the parameters and each record's
/// tavern weights (TWN-TAV-001, -003; design §60). v8 (E09 T39b1): the Thieves' Guild's resource
/// rows in the parameters (TWN-TAV-008, design §73). v9 (E09 T46): the mage guild's slots, the
/// spell book's price and the Vortex's factor in the parameters, each record's guild weights and
/// the roles `guild`, `library`, `aurora` and `mana_vortex` (TWN-GLD-001, design §83). v10 (E09
/// T56): the trades' parameters (the merchants' stock, the boat's price and type, the University's
/// skills and price, the Transformer's targets and dragons), the roles `marketplace`,
/// `artifact_merchants`, `freelancers`, `university` and `transformer` and each building's war
/// machine (TWN-TRD-001, design §102). v11 (E09 T66): the Mystic Pond's parameters, the roles
/// `visit_primary`, `visit_experience`, `stables`, `lighthouse`, `treasury`, `pond`, `cover` and
/// `necromancy` (TWN-HBL-001, design §122) and each building's original id (AI-Q46, E09
/// decision 257). v12 (E09 T77a): the puzzle's parameters, each record's puzzle and the roles
/// `castle_gate`, `owner_morale` and `owner_luck` (TWN-HBL-002, design §142). v13 (E31 T5h,
/// `cross-lane`, AI-Q74): each record's puzzle's covered tiles (TWN-HBL-002, CPU-STA-009). v14
/// (E09 T88): the Castle Gate's computer points in the parameters (TWN-CGT-002, design §166) and
/// each record's names (TWN-NAM-001, design §162). v15 (E12 T29b, `cross-lane`, E12 decisions 20
/// and 64): without Visions' factor, least radius and creatures, the adventure part's since E12
/// T28a (ADV-INF-005; E12's increment 3 design note §43).
pub const TOWN_RULESET_HASH_VERSION: u32 = 15;
