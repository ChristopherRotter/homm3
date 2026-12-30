//! The adventure map client (E24; ADR-0020 point 2, ADR-0024): the adapters around the map
//! viewer's pure library (`h3_map_view`) and the `h3-map-view` command line's commands. Until E24
//! M5 T2a these modules were `h3-map-view`'s binary; they became this library so that another host
//! (the game shell, E24 M5: the user's decision at M5 T0, "the shell on top") can run the map in
//! its own window, the binary `h3-map-view` (`src/bin/h3-map-view/`) now one host of them. Nothing
//! in them changed with the move.
//!
//! - **Play's entry** (E24 M5 T2b, the API agreed for the client lane): [`play::play`], the game the
//!   shell began played in the shell's window with its sound lent, how play ended handed back;
//!   since T3a hosted in-process with a seat per player ([`hot_seat`]), since E24 M8 T1b over its
//!   host apart ([`host`]: the calls a server's connection answers too); since E27 M5 T1b the
//!   host's dialogs hosted over the running map (`dialogs`, its types re-exported by [`play`]).
//! - **The commands:** [`gate`] (the map's real-asset gate), [`render`] (a still of the adventure
//!   screen), [`sequences`] (the recorded sequences replayed), [`records`] (a whole game's record
//!   played headless), [`situation`] (a situation's map written), [`window`] (the map in a window:
//!   the loop, the keys, the mouse, the frames), [`play`] (a game begun on a map file and played
//!   as the shell will play it; since E24 M5 T7a headless by a script too, [`script`]),
//!   [`creature`] (the creature dialog, E24 M6 T1b1), [`town`] (the town screen's view at a
//!   recorded still, E24 M7 T2a).
//! - **Their parts:** `paint` (a map set up to play and its drawing), `audio` and `sounds` (the
//!   map's sound and its files), `battles` (a record's battles hosted through `h3-battle-client`),
//!   `texts` (the texts the panels show), `files` (the files the commands read).
//!
//! An adapter, not pure: it reads files and the archives, measures time, prints, runs threads and
//! drives the window and the audio device through `h3-sdl`. Left out of the coverage gate as the
//! binaries are (`clients/scripts/check.sh`); `h3-map-view window --check`, `drawn` and the
//! harness exercise it, beside its own tests.
#![cfg_attr(
    test,
    allow(
        clippy::disallowed_methods,
        reason = "the tests write their own scratch folders (clients/clippy.toml)"
    )
)]

pub mod altar;
mod altar_play;
pub mod army;
mod army_play;
mod audio;
mod battles;
pub mod book;
mod book_play;
mod cast_play;
pub mod computers;
pub mod connect;
pub mod creature;
mod creature_steps;
mod decoded;
mod dialogs;
mod files;
mod gain_play;
pub mod gate;
pub mod hall;
pub mod held;
pub mod hero;
mod hero_play;
mod hidden;
pub mod hill_fort;
mod hill_fort_play;
pub mod host;
pub mod hot_seat;
pub mod leaving;
mod lines;
pub mod market;
mod market_play;
pub mod meeting;
mod meeting_play;
mod options_play;
mod others_play;
pub mod overview;
mod overview_play;
mod page_turn;
mod paint;
pub mod play;
pub mod popup_play;
mod purse;
mod puzzle_play;
pub mod quest_log;
mod quest_play;
pub mod records;
pub mod recruit;
mod recruit_play;
pub mod remote;
pub mod render;
pub mod saved;
pub mod screens;
mod screens_play;
pub mod script;
pub mod sequences;
pub mod setup;
mod shipyard_play;
pub mod situation;
pub mod soak;
mod sounds;
pub mod split;
pub mod start_gain;
pub mod tavern;
mod tavern_play;
mod texts;
mod thieves_play;
pub mod thieves_window;
pub mod town;
pub mod town_frames;
mod town_play;
mod town_screen;
pub mod town_window;
pub mod university;
mod university_play;
pub mod window;
pub mod world;
mod world_play;

pub use files::check_data;
