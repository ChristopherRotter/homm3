//! The game shell (E27): the main menu and every screen outside play, a game's begin and the
//! saves, as the adapters around the pure shell (`h3_view::shell`), and the `h3-client` command
//! line over them (`src/main.rs`), the player's program: `hommage` in its package (E22; what it
//! prints of itself goes by its file's name, `h3_battle_client::version::program`).
//!
//! The shell was `h3-battle-client`'s until E27's move into a crate of its own (E24 M5 T2b's
//! agreement with the map-client lane; the user, E24 M5 T0: the shell on top). It sits above the
//! battle client, whose adapters it draws and sounds with (the archives, the string catalogue,
//! the window's key table, the sound, the scenario screen's maps and the game's rules:
//! `h3_battle_client::maps`), so that it can call the map client's play
//! (`h3_map_client::play::play`), which hosts the battles through the battle client: Cargo
//! forbids the cycle the shell inside `h3-battle-client` would make. Nothing in the modules
//! changed with the move but their paths and the program's name in what they print.
//!
//! - [`shell`]: `h3-client shell`, the shell's frame headless by words, a capture recipe's
//!   steps replayed into frames, or in a window (E27 M2 T3a, T4).
//! - [`begin`]: the scenario screen's choices made into the engine's `GameSetup` (E27 M3 T6).
//! - [`save`] and [`saves`]: a saved game and its load (E27 M4 T3b), the load mode's list and
//!   `h3-client save`, the harness's made saves (M4 T4b1).
//! - [`first`]: the questions of a player's first start (E22 M4 T8), [`brought`]: the player's files of
//!   before it copied into the install; [`install`]: `h3-client install`, the same by command, and the installation a start reads (E22 M4); [`link`]:
//!   `h3-client register-link`, `unregister-link` and `open`, the `hommage://` links.
//! - `in_play`: the shell's dialogs play hosts over its map (E27 M5 T1b, decision 79): the system
//!   options (M5 T2b), Save's screen (T4a) and the game it writes (T4b).
//! - [`network`]: the Multiplayer dialog's stage 2 against a server and its hand-over to the
//!   network scenario screen (E24 M8 T7c), that screen on its connection (T7d) and its Begin into
//!   play (T7e).
//! - `replay_play`: a capture recipe's replay on into play (E27 M5 T1c1, decision 87): play in a
//!   window with no display, its waits the recipe's steps on the harness's clock.
//!
//! An adapter, not pure: it reads files and the archives, measures time, prints, runs threads and
//! drives the window and the audio device through `h3-sdl`. Left out of the coverage gate as the
//! battle client is (`clients/scripts/check.sh`); `h3shell.py drawn` and the harness exercise it,
//! beside its own tests.
#![forbid(unsafe_code)]
#![cfg_attr(
    test,
    allow(
        clippy::disallowed_methods,
        reason = "the tests write their own scratch folders (clients/clippy.toml)"
    )
)]

/// A line on standard error, after the program's name and a space: `say!("shell: no sound ({e})")`.
macro_rules! say {
    ($($words:tt)*) => {
        eprintln!("{} {}", h3_battle_client::version::program(), format_args!($($words)*))
    };
}

pub mod begin;
mod black;
pub mod brought;
pub mod first;
mod in_play;
pub mod install;
pub mod link;
pub mod network;
mod replay_play;
pub mod save;
pub mod saves;
pub mod shell;
