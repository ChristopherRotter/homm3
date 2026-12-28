//! The viewer's scene model (E17, ADR-0020 points 2 and 8): `h3-protocol` messages and a time in,
//! what is on screen at that time out, as a draw list for `h3-render`. [`record`] reads a record
//! (and [`game_record`] a whole game's, each battle it shows the player as a record of its own),
//! [`anim`] plays its commands at the original's timing, [`scene`] makes the draw list of a
//! snapshot at a time ([`hero`]: the heroes and their flags), [`batch`] holds a checkpoint's decoded assets,
//! [`compose`] draws the list into a frame; [`tables`] and [`layout`] are the asset tables and
//! the screen layouts, made of the dialog items of the common crate (`h3_ui::ui`), [`panel`] the
//! battle's panel of them ([`auto`]: when Auto Combat plays its turns), [`message`] the message box laid out as them (`h3_ui::message` since E24 M6 T1a) and [`result`] the
//! battle's result window ([`eagle_eye`]: the message after it), [`stats`] a stack's stats dialog (`h3_ui::stats` since E24 M6 T1a; [`account`] what its morale's and luck's descriptions tell of the sources, the battle's and the map's: E24 M6 T1b1), [`book`] the hero's spell book (`h3_ui::book` since E24 M6 T5a), [`turret`] a siege turret's info, [`clip`] the clip it plays, [`tactics`] the hexes the tactics phase shades, [`shades`] the grid and the shadows; [`keys`] is what the battle window's keys do (through the common
//! table, `h3_ui::keys`); [`mouse`] is what the
//! mouse shows over the battle (the cursor's kind, the status line's hint, the stack it marks;
//! [`army_info`] the info windows its move shows);
//! [`sound`] is what a battle's opening plays; [`battle_log`] the battle log's lines composed from
//! the string catalogue (`h3_ui::text`), [`battle_chat`] the chat over the battlefield; [`remote`] is the client's side of a game on a server
//! (the welcome's checks, the join, the record it grows), its I/O the binary's. [`shell`] is the
//! game shell's frame (E27 M2 T3a): the screens outside play and the menu loop between them, with
//! its headless driver's words, what its built screens show and a capture recipe's steps on its
//! own clock (T4). What both viewers share is the common crate `h3-ui`'s
//! (E24 M3 T1a: the clock in the window, the game's mouse cursor, the dialog items, the string
//! catalogue, the key table, the music). The adapters (the real-asset gate, the headless renderer,
//! the window through `h3-sdl`) are the binary's modules, not this library.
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

pub mod account;
pub mod anim;
pub mod army_info;
pub mod auto;
pub mod batch;
pub mod battle_chat;
pub mod battle_log;
pub mod book;
pub mod captured;
pub mod clip;
pub mod clip_sound;
pub mod compose;
pub mod eagle_eye;
pub mod game_record;
pub mod hero;
pub mod hero_info;
pub mod keys;
pub mod layout;
pub mod message;
pub mod mouse;
pub mod options;
pub mod page_turn;
pub mod panel;
pub mod ray;
pub mod record;
pub mod remote;
pub mod result;
pub mod scene;
pub mod shades;
pub mod shell;
pub mod siege;
pub mod sound;
pub mod stats;
pub mod tables;
pub mod tactics;
pub mod turret;
