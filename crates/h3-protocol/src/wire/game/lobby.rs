//! What the lobby shows of the whole game (E16 M5 T9a, v47): the server's map offers and its
//! hosted whole games, beside a battle's offers and games in `ServerMessage::Games`; the rules for
//! hosts' maps since v119 (E24 M8 T2c2b).
//!
//! Provisional (the 2a review list): the shapes; a map named by its operator's configuration or
//! its file's header; the players by colour; no spectators (2c); the computer named by the offer
//! alone (T10); its clock in the offer (T17).

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{MapIdentity, OfferClock};
use crate::wire::setup::BegunSetup;
use crate::wire::{GameOption, PackRef, Phase, WireU64};

/// A map a whole game may be created from (`CreateMapGame`): the map, its rules and its seats.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapOffer {
    /// The offer's id, as `CreateMapGame` names it.
    pub id: String,
    /// The map's name.
    pub name: String,
    /// Its side in tiles (maps are square).
    pub size: u16,
    /// Its levels: 1, or 2 with the underground.
    pub levels: u8,
    /// Its players, each a seat, by index (`GameJoin`'s `player`): each one's colour in the
    /// original's order (0 red to 7 pink).
    pub players: Vec<u8>,
    /// Who may play each of them, by index (v163, E24 M8 T10; MCL-Q100): the map's own word. A
    /// colour no human may play is the computer's in every game, its seat no one's; a creator
    /// names no colour the computer's that only a human may play.
    pub kinds: Vec<SeatKind>,
    /// The game's difficulty (0 easy to 4 impossible in the original packs).
    pub difficulty: u8,
    /// The packs, in load order.
    pub packs: Vec<PackRef>,
    /// The profile's key.
    pub profile: String,
    /// The game options off their defaults (the manifest's; E16 M7 T4).
    pub options: Vec<GameOption>,
    /// The core ruleset's content hash (the manifest's).
    pub ruleset_hash: WireU64,
    /// The map's file.
    pub map: MapIdentity,
    /// The computer that plays its games' unowned battle sides (E16 M5 T10, v49) and, since E31
    /// T6f2, the colours handed over to it ([`Computer`]).
    pub computer: Computer,
    /// How its games are timed (E16 M5 T17, v60).
    pub clock: OfferClock,
    /// Whether its games may be saved (E24 M8, v167).
    pub saves: bool,
}

/// Who a map lets play a colour (E24 M8 T10, v163; the original's `scenario_players_init`
/// 0x584C40 offers a colour's seat by it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SeatKind {
    /// A human or the computer.
    Any,
    /// A human alone.
    Human,
    /// The computer alone.
    Computer,
}

/// Rules a host's own map may be played on (E24 M8 T2c2b, v119; ADR-0018 point 11 as amended at
/// E24 M8 T2): one of the server's rules for hosts' maps, as `UploadMap`'s `rules` names it, with
/// what a [`MapOffer`] names of its rules, its games' setup and their clock, but the map, which the
/// host provides (its name, size, levels and players are the file's). None listed: the server takes
/// no host's map. A game of one is never ranked.
///
/// *Provisional* (E24 M8 T2c2b): the difficulty and the clock are the operator's until the network
/// scenario screen (E24 M8 T7) lets the host choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostRules {
    /// The rules' id, as `UploadMap` names it.
    pub id: String,
    /// The game's difficulty (0 easy to 4 impossible in the original packs).
    pub difficulty: u8,
    /// The packs, in load order.
    pub packs: Vec<PackRef>,
    /// The profile's key.
    pub profile: String,
    /// The game options off their defaults (the manifest's).
    pub options: Vec<GameOption>,
    /// The core ruleset's content hash (the manifest's).
    pub ruleset_hash: WireU64,
    /// The computer that plays its games' unowned battle sides and handed-over colours.
    pub computer: Computer,
    /// How its games are timed.
    pub clock: OfferClock,
    /// Whether its games may be saved, and loaded (E24 M8, v167).
    pub saves: bool,
}

/// The server's computer that plays a whole game's unowned battle sides (E16 M5 T10): a
/// wandering monster's, a guarded object's guards; the original's battle AI (ADR-0027), its
/// commands the system actor's (`h3_game::Actor::System`), journaled as such. Since E31 T6f2
/// (AI-Q90) it also names the computer player of the colours handed over to the computer (their
/// turns, decisions and battles): the fair variant for `Fair` (`h3_game::computer::choose_fair`),
/// the faithful original for `AllSeeing` (`choose`); the wire is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Computer {
    /// On its side's world of the battle: it reads only what its side may know
    /// (`h3_battle_ai::choose_fair`; ADR-0027 point 4 as amended). An offer's default.
    Fair,
    /// On the whole battle, as a trusted host reads it (`h3_battle_ai::choose`): an offer's
    /// option.
    AllSeeing,
}

/// A seat of a whole game that belongs to an account, with the account's display name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatedPlayer {
    /// The player: its index among the map's players.
    pub player: u8,
    /// The account's display name.
    pub display: String,
}

/// One hosted whole game in the lobby's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapGameInfo {
    /// The game's id, as `GameJoin` names it.
    pub game: u32,
    /// The map offer it was created from.
    pub offer: String,
    /// How it is timed: its own clock, the offer's at its creation (E16 M5 T19, v63), which a
    /// restart keeps whatever the offer's is now.
    pub clock: OfferClock,
    /// Where it is: waiting until every seat is held at once, then running, or paused by its
    /// host.
    pub phase: Phase,
    /// The players whose seats a newcomer may take without a token: those never taken.
    pub open: Vec<u8>,
    /// The seats that belong to accounts, with their display names; a seat an anonymous player
    /// holds is not named.
    pub seated: Vec<SeatedPlayer>,
    /// Whether it takes spectators (E16 M5 T22a, v66; SRV-Q36), who see every player's view:
    /// its creator's setting, on a server that takes them at all; listed before anyone joins, so
    /// taking a seat agrees to it. A game watched by as many as the server allows refuses more.
    pub spectators: bool,
    /// The game in setup it was (E24 M8 T9, v152), for its row in the original's list, closed: a
    /// restart keeps it. None for a game created otherwise.
    pub setup: Option<BegunSetup>,
}
