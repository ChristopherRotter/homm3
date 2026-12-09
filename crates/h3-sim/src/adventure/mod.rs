//! The adventure environment (ADR-0017 point 8, E08 T9a; `docs/07-simulation-and-ai.md`): a game
//! on an adventure map as reinforcement learning drives it, through `h3-game` as a player does
//! (turns, days and each player's view), with the adventure lane's own action encoding. This
//! sub-path is the adventure lane's until the AI lane takes `h3-sim` (E05).
//!
//! * [`AdventureEnv`]: built from a game setup and a seed with a day limit, its games ending by
//!   the rules (E10 T6b: a step's result and defeats, [`StepResult`]) or endless (the fixtures'
//!   switch, [`AdventureEnv::endless`]); reset (a seed), the
//!   seats to move ([`Seat`]: the players and, for a battle's unowned side, the neutral seat as
//!   the system actor, E08 T20b3a), step, masks, fork, state hash, a player's observation
//!   (`h3_game`'s view as it is: a flat encoding waits for E13's macro-actions) and the neutral
//!   seat's (its battle).
//! * [`action`]: the factorized action in two phases (encoding v21: v3 E08 T19b1, v4 T30's
//!   level-up answers, v7 T95b's hire dialog, v8 T105b2's revisits, v9 E09 T19c1's town builds,
//!   v21 E08 T144a2's casts on the map; the module lists every version): on the map an entry, a
//!   destination tile and a building, with masks built from the reachable-tiles query, the legal
//!   commands, the open decision's answers and the casts' targets query (provisional until E13's
//!   macro-actions); in a battle the battle lane's encoding for the side the player owns.
//! * [`rollout`]: the uniformly random legal agent, the battle's random agent in its battles and
//!   the neutral seat's.
//! * [`replay`]: the adventure replay model (T9b): the rules' identity, the map by content hash,
//!   the seed, the game commands with their actors (battle commands since format v3, a level-up's
//!   answers since v5) and state hashes.

pub mod action;
pub mod env;
pub mod replay;
pub mod rollout;

pub use action::{
    ACCEPT, ACTION_ENCODING_VERSION, ALTAR_ARTIFACTS, ALTAR_CREATURES, ARMY_SLOTS, Action, BUILD,
    BUILD_BOAT, BUILDING_COUNT, BUY_BASE, BuildingMask, CAST_BASE, CAST_SPELLS, CASTLE_GATE_BASE,
    DECLINE, DIG_BASE, END_TURN, ENTRY_COUNT, EntryMask, FIRST, HERO_SLOTS, HILL_FORT_ALL,
    HILL_FORT_UPGRADE, HIRE_BASE, HIRE_SLOTS, MARKET_BUY, MARKET_PAIRS, MARKET_RESOURCES,
    MARKET_SELL, MARKET_SELL_ARTIFACT, MARKET_STOCK, MARKET_TRADE, MOVE_BASE, MapAction, Phase,
    RECRUIT, REVISIT_BASE, SALE_BACKPACK, SALE_WORN, SECOND, SPELL_BOOK, Seat, TAVERN_HIRE,
    TAVERN_SLOTS, TOWN_ARMIES, TOWN_BOAT, TOWN_HERO_MOVES, TOWN_HEROES, TOWN_MARKET, TOWN_OPEN,
    TOWN_STUDENTS, TOWN_TRANSFORM, TOWN_UNIVERSITY, TOWN_UPGRADE, UNIVERSITY_SLOTS, WAR_MACHINE,
    WAR_MACHINES, answer_entry, market_pair, trade_entry,
};
pub use env::{AdventureEnv, Fault, Journal, Players, SeatsError, StepError, StepResult};
pub use rollout::{RolloutResult, random_rollout};

#[cfg(test)]
mod tests;
