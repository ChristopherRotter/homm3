//! The battle client (E17; ADR-0020 point 2, ADR-0024): the adapters around the pure scene model
//! (`h3_view`) and the `h3-view` command line's commands. Until E17 M7 T3a1 these modules were
//! `h3-view`'s binary; they became this library so that another host (the adventure map's viewer,
//! E24 M4 T5) can run a battle in its own window, the binary `h3-view` (`src/bin/h3-view/`) now
//! one host of them. Nothing in them changed with the move.
//!
//! - **The window's battle:** [`window`] (`h3-view window`: the loop, the keys, the mouse, the
//!   frames), [`battle`] (a battle ready to draw at any time, grown as it is played), [`live`] (a
//!   battle fought here), [`online`], [`net`], [`connect`] and [`account`] (a seat on a server),
//!   [`game_seat`] (a whole game's battle played live through its host's game),
//!   [`pointer`], [`spellbook`], [`boxes`], [`results`], [`stats`] (what the mouse, the spell
//!   book, the message boxes, the result window and the stats dialog do), [`audio`] and
//!   [`sounds`] (the sound), [`motion`] and [`aims`] (the stage's numbers, a cast's aim),
//!   [`videos`] (the result window's clips), [`log`] (the battle log's lines), [`bot`] (the fixed
//!   bot).
//! - **The other commands' adapters:** [`gate`] (the real-asset gate), [`render`] (the headless
//!   renderer), [`sequences`] (the harness's sequences), [`scenario`] (a scenario file and its
//!   packs), [`sprite`], [`text`], [`video`], [`assets`] (the asset tables and layouts read).
//! - **The player's files and folders** (E22 M4): [`folder`] (the player's own), [`install`] (the
//!   installation), [`copy`] (the copy of it in the program's folder), [`package`] (that folder),
//!   [`update`] (an older install's files replaced), and [`writes`], through which all of it is written.
//! - **What the game shell takes from here** (E27): [`maps`] (the scenario screen's maps and the
//!   game's rules, which the map client's play reads too). The shell itself (its screens, a
//!   game's begin, the saves) moved to the crate `h3-client` on top of this one and of
//!   `h3-map-client` (E24 M5 T2b's agreement; E27, the shell's own crate), whose binary is the
//!   player's program.
//!
//! An adapter, not pure: it reads files and the archives, measures time, prints, runs threads and
//! drives the window and the audio device through `h3-sdl`. Left out of the coverage gate as the
//! binaries are (`clients/scripts/check.sh`); `h3-view window --check`, `drawn` and the harness
//! exercise it, beside its own tests.
#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::disallowed_methods,
        reason = "the tests write their own scratch folders (clients/clippy.toml)"
    )
)]

pub mod account;
pub mod aims;
pub mod assets;
pub mod audio;
pub mod battle;
pub mod bot;
pub mod boxes;
#[cfg(test)]
mod clicks;
pub mod connect;
pub mod copy;
pub mod folder;
pub mod game_seat;
pub mod gate;
pub mod install;
pub mod live;
pub mod lods;
pub mod log;
pub mod maps;
pub mod motion;
pub mod net;
pub mod online;
pub mod package;
pub mod pointer;
pub mod render;
pub mod results;
pub mod scenario;
pub mod sequences;
pub mod sounds;
pub mod spellbook;
pub mod sprite;
pub mod stats;
pub mod switches;
pub mod text;
pub mod tracks;
pub mod update;
pub mod version;
pub mod video;
pub mod videos;
pub mod window;
mod work;
pub mod writes;
