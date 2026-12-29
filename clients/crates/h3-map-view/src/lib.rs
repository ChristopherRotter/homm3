//! The adventure map's viewer (E24; ADR-0020): what the view of a map shows, drawn as the
//! original draws it. Two inputs (`docs/epics/E24-map-client.md`, "How the viewer sees a map"):
//! the **static art** of a map, read from the raw `.h3m` ([`art`]: every tile's pictures, every
//! template's DEF and masks, every object's anchor), and its **live part** ([`live`]: which
//! objects stand, what a random object became, the owners, the heroes and boats, the tiles the
//! viewer has explored, the moment). [`tables`] are the map's asset tables
//! (`clients/map/assets/`), [`layout`] the adventure screen's layout (`clients/map/layouts/`),
//! [`check`] what the real-asset gate checks of the archives' entries they name. [`objects`] are
//! the tiles' draw lists of objects, from the templates' `.msk` shapes, [`record`] the object
//! each tile records of them. [`scene`] is
//! what the screen shows at a view and a moment, as a draw list in the original's order, the
//! adventure screen's panels in it as [`panels`] gives them (E24 M3 T2a), the minimap as
//! [`minimap`] does (M3 T3a), the hero and town lists as [`lists`] does (M3 T4a), the status
//! window as [`status`] does (M3 T5b1);
//! [`batch`] the assets it needs, decoded; [`compose`] draws it into a frame in the original's
//! screen format with the view's drawers ([`draw`]) and the compositor's (`h3-render`), a frame
//! kept drawing only what changed, [`damage`] what changed between frames (E24 M3 T2b2).
//! [`situation`] is a still of the capture set: a map built with the writer, its view and the
//! tiles left unexplored. [`timeline`] is the map over time (E24 M2 T2): the original's loop on a
//! clock of milliseconds, its redraws, palette steps, scroll and cursor; [`sequence`] the recorded
//! sequences it replays; [`turn`] the turn's end and the next day's texts (E24 M4 T1a), [`finds`]
//! the finds told and a turn without a town's boxes (E24 M4 T2a2), [`asks`] the questions a
//! visit asks (E24 M4 T2b2), [`levels`] a level-up's dialog and choice (E24 M4 T2c), [`reach`]
//! the engine's reach and walks a live view asks of the hot seat's host (E24 M5 T4a), [`notice`]
//! the screens' notice in play (E24 M5 T4c), [`creature`] the creature dialog of an own hero's
//! stack and its Dismiss's question (E24 M6 T1b1), [`town`] the town screen's view: its table by
//! faction, a town's pieces and their frames at a frame step (E24 M7 T2a). For the
//! window (E24 M2 T4a): [`replay`] runs the timeline forward as its clock (`h3_ui::clock`) needs, [`keys`] are the window's commands (the table of what
//! each key does: `h3_ui::keys`); [`sound`] the map's sound as cues (M2 T5), its music the
//! original's music
//! thread (`h3_ui::music`, M2 T6a2). What both viewers share is the common crate `h3-ui`'s (E24
//! M3 T1a: the clock, the cursor, the dialog items, the string catalogue, the key table, the
//! music). The adapters (the gate,
//! `render`, `situation`, `sequences`, `records`, `window`) are `h3-map-client`'s, the
//! `h3-map-view` binary's library since E24 M5 T2a, not this library.
//!
//! Pure: no I/O, clock, threads or globals, `no_std` + `alloc`; time is an input. The header below
//! is checked by `tests/purity.rs`.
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

pub mod adventure_options;
pub mod altar;
pub mod army;
pub mod art;
pub mod asks;
pub mod batch;
pub mod battle_chat;
pub mod book;
pub mod casts;
pub mod check;
pub mod clock;
pub mod compose;
pub mod creature;
pub mod damage;
pub mod director;
pub mod draw;
pub mod ending;
pub mod engine;
pub mod finds;
pub mod gained;
pub mod garrison;
pub mod hero;
pub mod hill_fort;
pub mod hover;
pub mod keys;
pub mod layout;
pub mod levels;
pub mod lists;
pub mod live;
pub mod market;
pub mod meeting;
pub mod minimap;
pub mod notice;
pub mod objects;
pub mod overview;
pub mod panels;
pub mod picks;
pub mod popup;
pub mod puzzle;
pub mod quest_log;
pub mod quest_visit;
pub mod reach;
pub mod record;
pub mod recruit;
pub mod replay;
pub mod scenario_information;
pub mod scene;
pub mod scholar;
pub mod sequence;
pub mod shipyard;
pub mod situation;
pub mod sound;
pub mod spells;
pub mod split;
pub mod status;
pub mod tables;
pub mod tavern;
pub mod timeline;
pub mod town;
pub mod turn;
pub mod university;
mod waits;
pub mod world;

/// The spell book's page turns (E24 M6 T9), in `h3-view` since 2026-12-28: the battle's book plays
/// them too.
pub use h3_view::page_turn;
