//! The connection's life in the shell (E24 M8 T7c, `docs/epics/E24-design-m8.md` §8.46,
//! *provisional*): the Multiplayer dialog's stage 2 against a server, over the setup's polled link
//! (`h3_map_client::setup`, T7b3), and the hand-over of the game in setup it entered to the
//! network scenario screen (T7d).
//!
//! **The hand-over** ([`Entered`]): Host and Join end the Multiplayer dialog
//! (`h3_view::shell::Ended::Network`) with the shell on `Screen::Scenario(Game::New,
//! Kind::Network)`, the link inside a game in setup. That screen owns the link from then on and
//! polls it each pass; Back drops the hand-over, which closes the connection (the server frees the
//! slot, as the original's `network_close` leaves its session), and the shell shows New Game's
//! menu, as the original's does.

use h3_map_client::setup::{Event, Link};

pub mod setup;

/// A game in setup this client is in, as stage 2 hands it to the network scenario screen.
#[derive(Debug)]
pub struct Entered {
    /// The connection, in the setup (`Stage::Setup`): its last state ([`Link::view`]) and the
    /// host's list ([`Link::list`]) as far as they came.
    pub link: Link,
    /// Whether this client opened the game (else it joined). The host's role may move later:
    /// [`Link::is_host`] says who has it now.
    pub host: bool,
    /// The game's id on the server.
    pub game: u32,
    /// The player's name, as the server took it.
    pub player: String,
    /// The server's address as dialed (`ws://…` or `wss://…`).
    pub address: String,
    /// What came with the entry and stage 2 did not look at, in order.
    kept: Vec<Event>,
}

impl Entered {
    /// The hand-over of `link` in the game `game`, `kept` what came after the entry.
    #[must_use]
    pub const fn new(
        link: Link,
        host: bool,
        game: u32,
        player: String,
        address: String,
        kept: Vec<Event>,
    ) -> Self {
        Self {
            link,
            host,
            game,
            player,
            address,
            kept,
        }
    }

    /// What came since the last call, in order, nothing waited for: first what came with the
    /// entry, then the link's ([`Link::poll`]). The screen calls this, not the link's own poll.
    pub fn poll(&mut self) -> Vec<Event> {
        let mut events = std::mem::take(&mut self.kept);
        events.extend(self.link.poll());
        events
    }
}
