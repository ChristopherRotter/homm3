//! What both viewers share (E24 M3 T1a; the user's decision at E24 M3 T0, 2026-10-28): the battle
//! viewer's (`h3-view`, the client lane's) and the adventure map's (`h3-map-view`, the map client
//! lane's), common to both lanes as the client foundation is. [`clock`] is a viewer's clock in the
//! window, [`cursor`] the game's mouse cursor with [`sprite`], the decoded DEF it draws; [`ui`] the
//! dialog items a screen is made of and their draw items, [`paint`] their drawers (E24 M3 T2a);
//! [`edit`] a dialog's edit field (its text, caret and keys), [`chat`] a chat's edit over it (E24
//! M8: the map's keys and the battle's line), [`input`] a dialog's press, hold and release of its buttons, boxes and bars, one implementation
//! for the battle's dialogs and the shell's (E27 M2 T3a, decision 20), [`press`] the DEF buttons'
//! press sample the map's dialog models report (E24 M7 T8b); [`text`] the string
//! catalogue and its language packs; [`keys`] the table of what each key does, generic over a viewer's commands;
//! [`music`] the original's music thread for a window's music stream; [`message`] the message box
//! (E24 M4 T1a; since E24 M6 T1a both viewers' one, `h3_view::message` its re-export);
//! [`scrollbar`] a dialog's scroll bar (E27 M3 T1b1: the scenario list's); [`stats`] the creature
//! dialog (E17 M6 T2a1 to T2b1, moved from `h3_view::stats` at E24 M6 T1a: the battle's and, with
//! its Dismiss and Upgrade, the map's); [`book`] the hero's spell book (E17 M5 T3a, moved from
//! `h3_view::book` at E24 M6 T5a: the battle's and, with its adventure spells, the map's);
//! [`shipyard`] a Shipyard's boat dialog (E24 M6 T6a: the map's and, from a town's Shipyard, the
//! town screen's); [`university`] a University's dialog (E24 M6 T6b: the map's and a Conflux's
//! Magic University's); [`hill_fort`] a Hill Fort's window (E24 M6 T6e). What is one viewer's alone
//! (the battle's hexes and layouts, the map's tiles) stays in that viewer.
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

pub mod book;
pub mod chat;
pub mod clock;
pub mod cursor;
pub mod edit;
pub mod hill_fort;
pub mod input;
pub mod keys;
pub mod market;
pub mod message;
pub mod music;
pub mod paint;
pub mod press;
pub mod quest_log;
pub mod recruit;
pub mod scrollbar;
pub mod shipyard;
pub mod split;
pub mod sprite;
pub mod stats;
pub mod tavern;
pub mod text;
pub mod town_gate;
pub mod ui;
pub mod university;
