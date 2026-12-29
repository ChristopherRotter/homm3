//! The server's configuration file (TOML; ADR-0018 points 2 and 9; E16 M2 T1's sections). Relative
//! paths are taken from the file's directory.
//!
//! ```toml
//! [server]                           # every field optional, defaults below
//! bind = "127.0.0.1:7878"            # loopback by default; the internet only behind a TLS proxy
//! data = "data"                      # journals, replays (below); the server's user only
//! checkpoint_every = 25              # a state hash in the journal every this many commands
//! whole_checkpoint_every = 250       # the same in a whole game's journal (E16 M5 T23b)
//! public_url = "wss://example.org"   # the server's id, which logins sign: what clients dial
//! anonymous = true                   # whether a game may be joined or created without a login
//! trusted_proxies = ["127.0.0.1"]    # reverse proxies whose X-Forwarded-For names the client:
//!                                    # addresses, or private networks ("172.18.0.0/16"; E22 M3)
//! addresses = ["ws://192.168.1.5:7878"]  # the server's other addresses (E16 M6 T1), at most 7
//! name = "Ann's arena"               # the card's name (E16 M6 T2); the server's id by default
//! description = "Ranked duels."      # the card's description (none by default)
//! operator = "ann@example.org"       # how the operator is reached (none by default)
//!
//! [discovery]                        # the card and the peers' (E16 M6 T2–T4); defaults below
//! card_ms = 86400000                 # a card holds this long after it is signed
//! counts = true                      # the card names the open connections, games and players
//! refresh_ms = 3600000               # the peers' cards are fetched at start and this often
//! timeout_ms = 10000                 # a peer's card not fetched within it waits a round
//! depth = 2                          # the cards relayed: the peers' (1), the ones they relay (2)…
//! cards = 200                        # the most cards relayed, the nearer first
//!
//! [[peer]]                           # a server vouched for (E16 M6 T3); none by default
//! key = "3b6a27bcceb6a42d62a3a8d02a6f0d73653215771de243a63ac048a18b59da29"   # its public key
//! address = "wss://h3.example.net"   # where its card is fetched: wss:// (TLS) or ws:// (a LAN)
//!
//! [content]
//! packs = "../packs"                 # the packs directory
//!
//! [limits]                           # every field optional, defaults below
//! max_frame = 4096                   # bytes per client message
//! messages_per_second = 20           # per connection
//! messages_per_address = 40          # per second, across one address's connections
//! connections = 64                   # in total
//! connections_per_address = 8
//! idle_timeout_ms = 300000           # no message within it closes the connection
//! ping_every_ms = 15000              # a WebSocket ping to each connection (0: none)
//! ping_timeout_ms = 30000            # nothing heard within it, not even a pong, closes it
//! hello_timeout_ms = 10000           # no hello within it closes the connection
//! lobby_timeout_ms = 60000           # in no game for this long closes the connection
//! lobby_listing_ms = 3600000         # one that asks for the games again and again: after this long
//! lines_per_second = 3               # chat lines passed on, per connection, once its burst is spent
//! lines_burst = 10                   # chat lines passed on at once, per connection
//! outbound_queue = 256               # frames waiting for a slow client; full drops it
//! outbound_bytes = 2097152           # bytes waiting for a slow client; full drops it
//! record_bytes = 524288              # a viewer's record: its latest messages within this
//! replays_kept = 10000               # finished games' replays kept, listed and closed each
//! replay_maps_bytes = 1073741824     # the hosts' maps kept beside them, listed and closed each;
//!                                    # beyond, the oldest replays lose theirs
//! games = 16                         # games not over, in total
//! games_per_address = 2              # games not over, created from one address
//! whole_empty_ms = 120000            # a whole game nobody is in stops, then only loads (0: never)
//! saves_per_seat = 20                # named saves of one seat in one whole game (E24 M8)
//! saves_per_address = 200            # saves of the games created from one address
//! saves = 2000                       # saves in total
//! saves_bytes = 1073741824           # the ended and stopped games kept for their saves
//! saved_game_ms = 15552000000        # a save goes so long after it was made or loaded (0: never)
//! failed_logins_per_address = 10     # a minute; beyond, the address's logins close
//! account_changes_per_address = 20   # an hour: registrations, re-keys, renames, preferences
//! commands_per_game = 10000          # a game that reaches it without an end is void
//! commands_per_turn = 1000           # a whole game's seat: its map commands in one of its turns,
//!                                    # and its Quick Combat settings in one day
//! commands_per_battle = 4000         # a whole game's seat: its commands in one of its battles
//! system_commands_per_battle = 10000 # the server's in one battle of a whole game; reached: void
//! whole_grace_ms = 300000            # a whole game's seat away longer is the computer's (0: never)
//! ended_game_ms = 600000             # an ended whole game stays for a seat away at its end (0: no)
//! host_map_file_bytes = 1048576      # a host's map file (E24 M8 T2c1), at most `h3_map::Limits`';
//!                                    # its fetch, base64 in one frame, within outbound_bytes
//! host_map_bytes = 4194304           # a host's map inflated, at most `h3_map::Limits`' (16 MiB)
//! host_map_uploads = 4               # hosts' maps uploading at once (E24 M8 T2c2a), in total
//! host_map_uploads_per_address = 1   # and from one address
//! host_map_upload_rate = 1048576     # bytes a second read of one upload (its pieces: no message
//!                                    # rate), each piece a whole max_frame; a file of
//!                                    # host_map_file_bytes within the time below
//! host_map_upload_ms = 60000         # an upload not finished within it ends
//! host_map_piece_ms = 10000          # an upload that brings no piece within it ends
//! setup_list_entries = 512           # a game in setup's host's list of maps (E24 M8 T7b1)
//! setup_durations = 11               # its turn durations (`turndur.txt`'s records)
//! setup_ms = 14400000                # a game in setup not begun within it ends
//!
//! [[offer]]                          # what a client may create a game from; at least one
//! id = "duel"                        # as `CreateGame` names it
//! scenario = "../packs/synthetic/scenarios/duel.toml"
//! profile = "synthetic:faithful"     # optional: overrides the scenario's profile
//! ranking = ["synthetic"]            # optional: overrides the scenario's ranking of its packs
//! bots = ["defender"]                # the seats the server's bot plays (none by default)
//! [offer.options]                    # optional: overrides the scenario's game options (E16 M7
//! "option.synthetic.growth" = "fast" # T4), by key; every option left out at its default
//!
//! [[map]]                            # a map a client may create a whole game from (E16 M5 T9a)
//! id = "duel-map"                    # as `CreateMapGame` names it; distinct from the offers'
//! file = "maps/duel.h3m"             # the map file
//! hash = "0x5918efa3271a85e0"        # its content hash: the server refuses to start on another
//! packs = ["base", "ab", "sod"]      # the packs enabled
//! profile = "base:faithful"
//! ranking = []                       # optional (E16 M7 T4): pack ids, the later applied last,
//!                                    # between packs that do not depend on each other
//! difficulty = 1                     # optional: 0 easy to 4 impossible; normal (1) by default
//! name = "Duel"                      # optional: the lobby's name; the map file's by default
//! computer = "fair"                  # optional: who plays its unowned battle sides (E16 M5 T10):
//!                                    # "fair" (by default) or "all-seeing"
//! turn_minutes = 4                   # optional: a turn's duration (E16 M5 T17), one of the
//!                                    # original's 1 2 4 6 8 10 15 20 25 30; unlimited by default;
//!                                    # it starts as its player's screen begins the turn, 15 s
//!                                    # after the turn at most (E24 M8 T10), as every timer
//!                                    # below as its player's screen begins what it times
//! level_up_ms = 60000                # optional: a level-up's time while it holds the game (0:
//!                                    # the game waits for it); 60 s by default
//! battle_ms = 180000                 # optional: each side's time in a battle between two
//!                                    # players' sides, under a limited turn; no limit without
//!                                    # it or with 0 (a ranked server sets one, E24 M8)
//! battle_increment_ms = 10000        # optional: what a side gains after each battle command
//!                                    # under that limit; 10 s by default
//! seeds = [0, 0]                     # optional, tests and kits only (E24 M8 T4b): the game's
//!                                    # and its computer's seeds in place of the OS's, so that
//!                                    # its games repeat; the server warns at its start
//! [map.options]                      # optional: the game options by key (E16 M7 T4), every
//! "option.sod.example" = true        # option left out at its default
//!
//! [[host_rules]]                     # a ruleset hosts' maps may play on (E24 M8 T2c1; ADR-0018
//! id = "custom"                      # point 11); none by default: hosts' maps refused. Its id is
//! packs = ["base", "ab", "sod"]      # distinct from the offers' and the maps'; its other fields
//! profile = "base:faithful"          # are a [[map]]'s but `file`, `hash` and `name` (the host's
//! difficulty = 1                     # map is the file), `seeds` among them
//!
//! [[ladder]]                         # a ranked game configuration (E16 M4); none by default
//! id = "arena"                       # a-z 0-9 _ -, at most 32: its results log's file name
//! name = "Arena"                     # shown to clients, as a display name
//! scenarios = ["../packs/synthetic/scenarios/duel.toml"]   # the pool, on one ruleset
//! profile = "synthetic:faithful"     # optional: overrides the scenarios' profile
//! accept_ms = 30000                  # both players accept a match within it
//! grace_ms = 300000                  # a player away longer at once forfeits
//! grace_total_ms = 600000            # a player away longer in a game forfeits
//! pauses = 0                         # pauses each player may propose in a game
//! pause_ms = 0                       # the longest pause
//! spectators = true                  # whether its games take spectators
//! bot_after_ms = 60000               # a player waiting this long without a match plays a bot
//!
//! [[ladder.bot]]                     # one of the server's bots on the ladder (E16 M4 T5)
//! login = "randy"                    # its account's login name, never logged in
//! display = "Randy"                  # its display name
//! kind = "random"                    # which bot plays (the only one so far)
//! ```
//!
//! The data directory holds `games/<game>.journal` for every game that is not over (its seed and
//! its seats' tokens: the operator's copy of them; E16 M2 T2), `whole/<game>.journal` for every
//! whole game (E16 M5 T9a: the same, a whole game's entries), `maps/<hash>.h3m` for the hosts'
//! maps their games were created from (E24 M8 T2c1: by content hash, 16 hex digits), `replays/`
//! for the finished games and `void/` for the journals a start could not restore, `players.log`, the accounts (E16 M3
//! T2a), `ladders/<id>.log`, each ladder's results (E16 M4 T1), and `lock`, which a running server
//! holds (E16 M3 T2b: one server, or the operator's `rebind`, at a time). It must be readable by the server's user only: on Unix the server creates
//! the directories owner-only and its files owner-read-write.
//!
//! Provisional (E16 M1 and M2 reviews): the format and the defaults.

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use h3_content::{OptionValue, RulesetSetup};
use h3_pack_battle::OptionEntry;
use h3_protocol::card;
use h3_protocol::codec::DEFAULT_MAX_CLIENT_FRAME;
use h3_protocol::session::game::{Allowance, Clock, CommandBounds};
use serde::Deserialize;

pub use crate::proxies::TrustedProxy;
use crate::{Error, address};

/// A seat the server's bot plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BotSeat {
    /// The attacker's seat.
    Attacker,
    /// The defender's seat.
    Defender,
}

/// Which of the server's bots plays a bot account's seats (E16 M4 T5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BotKind {
    /// The sim's random agent.
    #[default]
    Random,
}

/// The computer that plays a whole game's unowned battle sides (E16 M5 T10; provisional): the
/// original's battle AI, fair or all-seeing (`h3_protocol::wire::game::Computer`); since E31 T6f2
/// (AI-Q90) also the computer player of the colours handed over to it, in the same kind's variant
/// (fair: `h3_game::computer::choose_fair`; all-seeing: the faithful `choose`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Computer {
    /// On its side's world (`h3_battle_ai::choose_fair`; a colour's player's world,
    /// `choose_fair`).
    #[default]
    Fair,
    /// On the whole battle (`h3_battle_ai::choose`; the whole game, the faithful `choose`).
    AllSeeing,
}

/// One `[[ladder.bot]]` (E16 M4 T5): an account of the server's, which never logs in, whose seats
/// its bot plays. It waits in the ladder's queue at all times, for a player who waited the
/// ladder's `bot_after_ms` without a match.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LadderBot {
    /// The account's login name.
    pub login: String,
    /// Its display name, unique as any account's.
    pub display: String,
    /// Which bot plays.
    #[serde(default)]
    pub kind: BotKind,
}

/// The server's configuration.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Where it listens and keeps its files.
    #[serde(default)]
    pub server: Server,
    /// Where the content comes from.
    pub content: Content,
    /// The bounds (ADR-0018 point 9).
    #[serde(default)]
    pub limits: Limits,
    /// The server's card (E16 M6 T2) and its peers' (E16 M6 T3).
    #[serde(default)]
    pub discovery: Discovery,
    /// The servers the operator vouches for (E16 M6 T3; ADR-0021 point 3), in the order its card
    /// names them and relays their cards.
    #[serde(rename = "peer", default)]
    pub peers: Vec<Peer>,
    /// What a client may create a game from.
    #[serde(rename = "offer", default)]
    pub offers: Vec<Offer>,
    /// The maps a client may create a whole game from (E16 M5 T9a).
    #[serde(rename = "map", default)]
    pub maps: Vec<MapOffer>,
    /// The rulesets a host's own map may be played on (E24 M8 T2c1; ADR-0018 point 11): none,
    /// hosts' maps are refused.
    #[serde(rename = "host_rules", default)]
    pub host_rules: Vec<HostRules>,
    /// The ranked game configurations (E16 M4 T1; ADR-0019 point 4).
    #[serde(rename = "ladder", default)]
    pub ladders: Vec<Ladder>,
}

/// The port of the default address to listen on.
pub(crate) const PORT: u16 = 7878;

/// The `[server]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Server {
    /// The address to listen on.
    pub bind: String,
    /// The data directory: the games' journals, the replays, the void journals.
    pub data: PathBuf,
    /// A state hash in the journal after every this many commands (0: none).
    pub checkpoint_every: u32,
    /// A state hash in a whole game's journal after every this many commands (0: none; E16 M5
    /// T23b, SRV-Q37, *provisional*): fewer than a battle's, as a hash of a large map costs about
    /// 25 µs, the most of a long journal's re-run at a seat's bound (`E16-design.md` §15). A game
    /// keeps its own from its creation (its journal's first line).
    pub whole_checkpoint_every: u32,
    /// Whether every game runs a shadow instance that checks its battle after every command
    /// (E16 M2 T3, `E16-design.md` §8).
    pub shadow_instance: bool,
    /// The server's id (E16 M3 T2a; ADR-0019 point 1): the address its clients dial (`ws://` or
    /// `wss://`), which a login signs; without one, `ws://` and the address it listens on.
    pub public_url: Option<String>,
    /// The server's other addresses (E16 M6 T1; ADR-0021 point 1), as `public_url`'s: a client that
    /// dialed one of them gets it as the server's id in the welcome, and its login signs it (a LAN
    /// address beside the public one, a second name). None by default.
    #[serde(deserialize_with = "bracketed")]
    pub addresses: Vec<String>,
    /// Whether a connection may join or create a game without logging in (E16 M3 T2a), with seat
    /// tokens as in M2.
    pub anonymous: bool,
    /// The reverse proxies in front of the server (E16 M3 T4b), addresses or private networks (E22
    /// M3): a connection from one of them counts as the client its handshake's `X-Forwarded-For`
    /// names. None by default.
    #[serde(deserialize_with = "bracketed")]
    pub trusted_proxies: Vec<TrustedProxy>,
    /// The server's name on its card (E16 M6 T2): one line of at most 64 bytes; the server's id
    /// by default, its first 64 bytes.
    pub name: Option<String>,
    /// What the server is about, on its card (E16 M6 T2): at most 1024 bytes, lines ending in
    /// `\n`. None by default.
    pub description: String,
    /// How its operator is reached, on its card (E16 M6 T2): one line of at most 256 bytes. None
    /// by default.
    pub operator: String,
    /// A test's maps counted as shipped (E24 M8 T2c3a), by content hash, beside the committed
    /// table's. Never in a server's build.
    #[cfg(test)]
    #[serde(skip)]
    pub test_shipped: Vec<u64>,
}

impl Server {
    /// The addresses its clients dial, as configured, each with its setting's name.
    pub(crate) fn dialed(&self) -> impl Iterator<Item = (&'static str, &String)> {
        (self.public_url.iter().map(|url| ("public_url", url)))
            .chain(self.addresses.iter().map(|url| ("addresses", url)))
    }
}

/// A list of `T`, which a single one without its brackets is not: the error shows them.
fn bracketed<'de, D, T>(from: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Bracketed<T>(std::marker::PhantomData<T>);

    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Bracketed<T> {
        type Value = Vec<T>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a list in brackets, as [\"127.0.0.1\"]")
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
            Vec::deserialize(serde::de::value::SeqAccessDeserializer::new(seq))
        }
    }

    from.deserialize_seq(Bracketed(std::marker::PhantomData))
}

impl Default for Server {
    fn default() -> Self {
        Self {
            bind: format!("127.0.0.1:{PORT}"),
            data: PathBuf::from("data"),
            checkpoint_every: 25,
            whole_checkpoint_every: 250,
            shadow_instance: false,
            public_url: None,
            addresses: Vec::new(),
            anonymous: true,
            trusted_proxies: Vec::new(),
            name: None,
            description: String::new(),
            operator: String::new(),
            #[cfg(test)]
            test_shipped: Vec::new(),
        }
    }
}

/// The `[discovery]` section (E16 M6 T2–T4; ADR-0021): the server's card and its peers'.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Discovery {
    /// How long a card holds after it is signed, in milliseconds: 10 minutes to 30 days.
    pub card_ms: u64,
    /// Whether the card names the open connections, the games that wait or run and each ladder's
    /// players (the accounts on its current season's leaderboard).
    pub counts: bool,
    /// How often the peers' cards are fetched, from one round's start to the next's (E16 M6 T3),
    /// in milliseconds: a minute to a day.
    pub refresh_ms: u64,
    /// How long one peer's fetch may take (E16 M6 T3), in milliseconds: a second to two minutes.
    pub timeout_ms: u64,
    /// How far the cards relayed reach (E16 M6 T4), in hops of vouching: 1, the peers' own cards;
    /// 2, also the cards the peers relay of their own peers; each further hop one more. 1 to 4.
    pub depth: usize,
    /// The most cards relayed (E16 M6 T4), the nearer hops first: 1 to 1000. A fetch reads at most
    /// as many of the cards a peer relays.
    pub cards: usize,
}

impl Default for Discovery {
    fn default() -> Self {
        Self {
            card_ms: 86_400_000,
            counts: true,
            refresh_ms: 3_600_000,
            timeout_ms: 10_000,
            depth: 2,
            cards: 200,
        }
    }
}

/// The shortest and the longest time a card may hold (`[discovery] card_ms`).
const CARD_MS: std::ops::RangeInclusive<u64> = 600_000..=2_592_000_000;

/// The shortest and the longest time between rounds of fetches (`[discovery] refresh_ms`).
const REFRESH_MS: std::ops::RangeInclusive<u64> = 60_000..=86_400_000;

/// The shortest and the longest time a fetch may take (`[discovery] timeout_ms`).
const TIMEOUT_MS: std::ops::RangeInclusive<u64> = 1_000..=120_000;

/// The fewest and the most hops of vouching the cards relayed reach (`[discovery] depth`).
const DEPTH: std::ops::RangeInclusive<usize> = 1..=4;

/// The fewest and the most cards relayed (`[discovery] cards`).
const CARDS: std::ops::RangeInclusive<usize> = 1..=1000;

/// One `[[peer]]` (E16 M6 T3; ADR-0021 point 3): a server the operator vouches for. The server
/// fetches its card at `address` as a client would, checks that the key `key` answers there and
/// signed the card, and relays it; its own card names the peer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Peer {
    /// Its public key, 64 lowercase hex digits (its card's `key`).
    pub key: String,
    /// Where its card is fetched: `wss://…` through the TLS client, `ws://…` on a LAN. Its welcome
    /// names this address as its id, as its own `public_url` or one of its `addresses`.
    pub address: String,
}

/// The `[content]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    /// The packs directory.
    pub packs: PathBuf,
}

/// One `[[offer]]`: a game configuration a client may create a game from.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// The offer's id, as `CreateGame` names it.
    pub id: String,
    /// The scenario file (as `h3 run` takes it).
    pub scenario: PathBuf,
    /// A profile instead of the scenario's.
    #[serde(default)]
    pub profile: Option<String>,
    /// The packs' ranking instead of the scenario's (E16 M7 T4; ADR-0031 point 2): pack ids, the
    /// later applied last.
    #[serde(default)]
    pub ranking: Option<Vec<String>>,
    /// Game options instead of the scenario's, by key (E16 M7 T4; ADR-0031 point 5): every
    /// option it leaves out at its default.
    #[serde(default)]
    pub options: Option<BTreeMap<String, OptionEntry>>,
    /// The seats the server's bot plays.
    #[serde(default)]
    pub bots: Vec<BotSeat>,
}

impl Offer {
    /// The ruleset setup of its games (E16 M7 T4): the scenario's `setup` with what the offer
    /// chooses instead.
    pub fn setup(&self, setup: RulesetSetup) -> RulesetSetup {
        let profile = (self.profile.as_deref()).unwrap_or_else(|| setup.profile());
        let ranking = (self.ranking.as_deref()).unwrap_or_else(|| setup.ranking());
        let options = (self.options.as_ref()).map_or_else(|| setup.options().to_vec(), values);
        RulesetSetup::new(profile)
            .with_ranking(ranking.iter().cloned())
            .with_options(options)
    }
}

/// A configuration's options table as (key, value), in key order.
fn values(entries: &BTreeMap<String, OptionEntry>) -> Vec<(String, OptionValue)> {
    (entries.iter())
        .map(|(key, entry)| (key.clone(), entry.into()))
        .collect()
}

/// One `[[map]]` (E16 M5 T9a): a map a client may create a whole game from, every player of
/// the map a seat.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapOffer {
    /// The offer's id, as `CreateMapGame` names it.
    pub id: String,
    /// The map file.
    pub file: PathBuf,
    /// The file's content hash as 16 hex digits after `0x` (an adventure replay's `[map] hash`).
    pub hash: String,
    /// The packs enabled (their order is no ranking: `ranking` is).
    pub packs: Vec<String>,
    /// The profile.
    pub profile: String,
    /// The packs' ranking (E16 M7 T4; ADR-0031 point 2): pack ids, the later applied last; none
    /// by default (the order by dependencies and pack id).
    #[serde(default)]
    pub ranking: Vec<String>,
    /// The game options, by key (E16 M7 T4; ADR-0031 point 5): every option it leaves out at its
    /// default.
    #[serde(default)]
    pub options: BTreeMap<String, OptionEntry>,
    /// The game's difficulty (`h3_game::GameSetup::difficulty`).
    #[serde(default = "normal")]
    pub difficulty: u8,
    /// The lobby's name for it; the map file's own by default.
    #[serde(default)]
    pub name: Option<String>,
    /// Who plays its games' unowned battle sides (E16 M5 T10): the fair computer by default.
    #[serde(default)]
    pub computer: Computer,
    /// A turn's duration in minutes (E16 M5 T17; SRV-Q31): one of the original's ten
    /// ([`TURN_MINUTES`]); unlimited, the original's eleventh, without.
    #[serde(default)]
    pub turn_minutes: Option<u8>,
    /// A level-up's time while it holds the game, in milliseconds (E16 M5 T17); 0: the game waits
    /// for it.
    #[serde(default = "level_up_ms")]
    pub level_up_ms: u32,
    /// Each side's time at the start of a battle between two players' sides under a limited
    /// turn duration, in milliseconds (E16 M5 T17; SRV-Q32, Fischer's base); 0, the default since
    /// E24 M8 (the user, 2026-12-22): such a battle has no limit.
    #[serde(default)]
    pub battle_ms: u32,
    /// The time a side gains after each of its battle commands under that limit, in milliseconds
    /// (Fischer's increment).
    #[serde(default = "battle_increment_ms")]
    pub battle_increment_ms: u32,
    /// The operator's seeds for the offer's games in place of the OS's (E16 M5 T13 a test's; an
    /// operator's since E24 M8 T4b, the user's choice, for test and kit servers): the game's and
    /// its computer's at each hosting, so that a script's game plays alike on every run and its
    /// battles against the computer repeat. Every such game is then known to whoever knows the
    /// configuration: none by default, and the server warns at its start (ADR-0018 point 8 as
    /// amended).
    #[serde(default)]
    pub seeds: Option<(u64, u64)>,
    /// Whether its games may be saved and loaded (E24 M8, design-m8 §8.63), each seat's automatic
    /// save among them. `false`: a game nobody is in is over (a way back is an abuse in a duel).
    #[serde(default = "yes")]
    pub saves: bool,
    /// A test's clock in place of the configured one (E16 M5 T17): times of a test's length.
    #[cfg(test)]
    #[serde(skip)]
    pub test_clock: Option<Clock>,
}

/// The turn durations a `[[map]]` may name, in minutes (E16 M5 T17): the original's
/// (`turn_duration_texts`, `docs/epics/E16-timer-survey.md`) but unlimited.
pub const TURN_MINUTES: [u8; 10] = [1, 2, 4, 6, 8, 10, 15, 20, 25, 30];

/// The record of `turndur.txt` a turn of `turn_ms` milliseconds is (E24 M8 T9: a game in setup's
/// first duration, its rules'): the longest of [`TURN_MINUTES`] within it, the first at least; the
/// last, unlimited, for none.
pub(crate) fn turn_record(turn_ms: Option<u32>) -> u8 {
    let within = |ms: u32| {
        let fits = |&minutes: &u8| u32::from(minutes) * 60_000 <= ms;
        TURN_MINUTES.iter().rposition(fits).unwrap_or(0)
    };
    u8::try_from(turn_ms.map_or(TURN_MINUTES.len(), within)).unwrap_or(u8::MAX)
}

/// One `[[host_rules]]` (E24 M8 T2c1; ADR-0018 point 11 as amended at E24 M8 T2): a ruleset a
/// host's own map may be played on, as the host names it, and how its games are set up and timed.
/// A `[[map]]` but its file: the host provides the map. *Provisional*: the difficulty and the
/// clock are the operator's until the network scenario screen (E24 M8 T7) lets the host choose.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HostRules {
    /// The rules' id, as a host names them; distinct from the offers' and the maps'.
    pub id: String,
    /// The packs enabled (their order is no ranking: `ranking` is).
    pub packs: Vec<String>,
    /// The profile.
    pub profile: String,
    /// The packs' ranking: pack ids, the later applied last.
    #[serde(default)]
    pub ranking: Vec<String>,
    /// The game options, by key: every option it leaves out at its default.
    #[serde(default)]
    pub options: BTreeMap<String, OptionEntry>,
    /// The games' difficulty (`h3_game::GameSetup::difficulty`).
    #[serde(default = "normal")]
    pub difficulty: u8,
    /// Who plays its games' unowned battle sides: the fair computer by default.
    #[serde(default)]
    pub computer: Computer,
    /// A turn's duration in minutes: one of [`TURN_MINUTES`]; unlimited without.
    #[serde(default)]
    pub turn_minutes: Option<u8>,
    /// A level-up's time while it holds the game, in milliseconds; 0: the game waits for it.
    #[serde(default = "level_up_ms")]
    pub level_up_ms: u32,
    /// Each side's time at the start of a battle between two players' sides, in milliseconds; 0,
    /// the default: no limit.
    #[serde(default)]
    pub battle_ms: u32,
    /// The time a side gains after each of its battle commands under that limit, in milliseconds.
    #[serde(default = "battle_increment_ms")]
    pub battle_increment_ms: u32,
    /// The operator's seeds, as a `[[map]]`'s (E24 M8 T4b): its hosts' games alike on every run.
    #[serde(default)]
    pub seeds: Option<(u64, u64)>,
    /// Whether its games may be saved and loaded, as a `[[map]]`'s (E24 M8).
    #[serde(default = "yes")]
    pub saves: bool,
    /// A test's clock, as a `[[map]]`'s.
    #[cfg(test)]
    #[serde(skip)]
    pub test_clock: Option<Clock>,
}

impl HostRules {
    /// The `[[map]]` a host's map stored at `file` with the content hash `hash` is under these
    /// rules: their id, the map's own name.
    pub fn offer(&self, file: PathBuf, hash: u64) -> MapOffer {
        MapOffer {
            id: self.id.clone(),
            file,
            hash: format!("{hash:#018x}"),
            packs: self.packs.clone(),
            profile: self.profile.clone(),
            ranking: self.ranking.clone(),
            options: self.options.clone(),
            difficulty: self.difficulty,
            name: None,
            computer: self.computer,
            turn_minutes: self.turn_minutes,
            level_up_ms: self.level_up_ms,
            battle_ms: self.battle_ms,
            battle_increment_ms: self.battle_increment_ms,
            seeds: self.seeds,
            saves: self.saves,
            #[cfg(test)]
            test_clock: self.test_clock,
        }
    }
}

impl MapOffer {
    /// The ruleset setup of its games (E16 M7 T4): its profile, ranking and options.
    pub fn setup(&self) -> RulesetSetup {
        RulesetSetup::new(self.profile.as_str())
            .with_ranking(self.ranking.iter().cloned())
            .with_options(values(&self.options))
    }

    /// How the offer's games are timed (E16 M5 T17).
    pub fn clock(&self) -> Clock {
        #[cfg(test)]
        if let Some(clock) = self.test_clock {
            return clock;
        }
        Clock {
            turn_ms: (self.turn_minutes).map(|minutes| u64::from(minutes) * 60_000),
            begin_ms: self.turn_minutes.map(|_| Clock::BEGIN_MS),
            screen_ms: Some(Clock::BEGIN_MS),
            level_up_ms: Some(u64::from(self.level_up_ms)).filter(|&ms| ms > 0),
            battle: (self.battle_ms > 0).then(|| Allowance {
                base_ms: u64::from(self.battle_ms),
                increment_ms: u64::from(self.battle_increment_ms),
            }),
        }
    }
}

/// The difficulty a `[[map]]` that names none plays at: normal.
const fn normal() -> u8 {
    h3_game::DEFAULT_DIFFICULTY
}

/// A `[[map]]`'s level-up time by default: the session's (SRV-Q31, kept by SRV-Q33).
const fn level_up_ms() -> u32 {
    // 60 s: within 32 bits.
    Clock::DEFAULT_LEVEL_UP_MS as u32
}

/// A `[[map]]`'s battle increment by default, where it limits its battles: ten seconds (SRV-Q32).
const fn battle_increment_ms() -> u32 {
    10_000
}

/// A `[[map]]`'s and `[[host_rules]]`' `saves` by default: their games may be saved (E24 M8).
const fn yes() -> bool {
    true
}

/// One `[[ladder]]` (E16 M4 T1; ADR-0019 points 4–6; `E16-design.md` §11): a ranked game
/// configuration, its scenario pool on one ruleset and the bounds of its games.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Ladder {
    /// The ladder's id: its results log's file name.
    pub id: String,
    /// What clients see of it: a display name's characters.
    pub name: String,
    /// The scenario pool (files as `h3 run` takes them), on one ruleset.
    pub scenarios: Vec<PathBuf>,
    /// A profile instead of the scenarios'.
    pub profile: Option<String>,
    /// Both players accept a match within it (E16 M4 T2).
    pub accept_ms: u64,
    /// A player away longer than this at once forfeits (E16 M4 T3a; the user, SRV-Q19).
    pub grace_ms: u64,
    /// A player away longer than this in all in one game forfeits (E16 M4 T3a).
    pub grace_total_ms: u64,
    /// The pauses each player may propose in a game (E16 M4 T6; 0: none).
    pub pauses: u32,
    /// The longest pause (E16 M4 T6).
    pub pause_ms: u64,
    /// Whether its games take spectators (with `[limits] spectators_per_game`).
    pub spectators: bool,
    /// Its bots (E16 M4 T5; none by default).
    #[serde(rename = "bot")]
    pub bots: Vec<LadderBot>,
    /// How long a player waits without a match before it plays a bot (E16 M4 T5).
    pub bot_after_ms: u64,
}

impl Default for Ladder {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            scenarios: Vec::new(),
            profile: None,
            accept_ms: 30_000,
            grace_ms: 300_000,
            grace_total_ms: 600_000,
            pauses: 0,
            pause_ms: 0,
            spectators: true,
            bots: Vec::new(),
            bot_after_ms: 60_000,
        }
    }
}

impl Ladder {
    /// Its id names a file (`a–z 0–9 _ -`, 1 to 32), its name is a display name, it has a pool,
    /// and its bounds hold.
    fn check(&self) -> Result<(), Error> {
        let fail = |why: String| Err(Error(format!("ladder `{}`: {why}", self.id)));
        let id = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-';
        if !(1..=32).contains(&self.id.len()) || !self.id.bytes().all(id) {
            return fail(String::from("its id is not 1 to 32 of a-z 0-9 _ -"));
        }
        if !h3_protocol::account::is_display_name(&self.name) {
            return fail(format!("name = {:?}: not a display name", self.name));
        }
        if self.scenarios.is_empty() {
            return fail(String::from("no scenarios"));
        }
        let bounds = [
            ("accept_ms", self.accept_ms, 1_000, 3_600_000),
            ("grace_ms", self.grace_ms, 1_000, YEAR_MS),
            ("grace_total_ms", self.grace_total_ms, 1_000, YEAR_MS),
            ("pauses", u64::from(self.pauses), 0, 100),
            ("pause_ms", self.pause_ms, 0, YEAR_MS),
            ("bot_after_ms", self.bot_after_ms, 0, YEAR_MS),
        ];
        for (name, value, min, max) in bounds {
            if !(min..=max).contains(&value) {
                return fail(format!("{name} = {value}: outside {min}..={max}"));
            }
        }
        if self.pauses > 0 && self.pause_ms == 0 {
            return fail(String::from("pauses without pause_ms"));
        }
        // Its bots' names follow an account's rules, each bot once (E16 M4 T5).
        for (i, bot) in self.bots.iter().enumerate() {
            if !h3_protocol::account::is_login_name(&bot.login)
                || !h3_protocol::account::is_display_name(&bot.display)
            {
                return fail(format!("bot `{}`: not a name", bot.login));
            }
            if self.bots[..i].iter().any(|b| b.login == bot.login) {
                return fail(format!("bot `{}`: listed twice", bot.login));
            }
        }
        Ok(())
    }
}

/// A year in milliseconds: the longest deadline of an abandoned game.
const YEAR_MS: u64 = 365 * 24 * 3_600_000;

/// The most bytes one command adds to a replay's frame (E16 M3 T4a): its line in the replay's
/// text (at most 48 bytes: `"A cast 65535 stack 65535 stack 65535",` indented) and a checkpoint's
/// (at most 32), each doubled for the escapes of the frame's JSON.
const REPLAY_BYTES_PER_COMMAND: usize = 160;

/// The most bytes of a replay's frame besides its commands: the message, the header, the setup.
const REPLAY_HEAD_BYTES: usize = 64 << 10;

/// The bounds of the server (ADR-0018 point 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Limits {
    /// The largest client message, in bytes.
    pub max_frame: usize,
    /// Messages per second per connection; more closes it. WebSocket pings count too.
    pub messages_per_second: u32,
    /// Messages per second across the connections of one address (E16 M2 T5b); the message
    /// beyond it closes its connection.
    pub messages_per_address: u32,
    /// Connections in total.
    pub connections: usize,
    /// Connections per remote address.
    pub connections_per_address: usize,
    /// No message within this many milliseconds closes a connection.
    pub idle_timeout_ms: u64,
    /// A WebSocket ping to each connection every this many milliseconds (SRV-Q20; 0: none, and
    /// no `ping_timeout_ms` either).
    pub ping_every_ms: u64,
    /// A connection the server heard nothing from, not even a pong, for this many milliseconds
    /// is closed (SRV-Q20): a client gone without a close is noticed within it, not after the idle
    /// timeout. Longer than `ping_every_ms`.
    pub ping_timeout_ms: u64,
    /// No hello within this many milliseconds of the handshake closes a connection (E16 M2 T5b).
    pub hello_timeout_ms: u64,
    /// A connection in no game for this many milliseconds after its hello, or after it left one
    /// (a refused join), is closed (E16 M2 T5b).
    pub lobby_timeout_ms: u64,
    /// The longest a connection in no game that keeps asking for the server's games (`ListGames`,
    /// each asked before its `lobby_timeout_ms`) stays (E24 M8 T9: the original's stage 2, which
    /// asks once a second for as long as its player looks; *provisional*, an hour): it holds one
    /// of its address's `connections_per_address` meanwhile, as one that dials again would.
    pub lobby_listing_ms: u64,
    /// The chat lines the server passes on from one connection in a second (E24 M8 T9;
    /// *provisional*, 3) once [`Limits::lines_burst`] is spent: one beyond is `TooManyLines` and
    /// goes nowhere, the connection stays.
    pub lines_per_second: u32,
    /// The chat lines it passes on at once from a connection that said none for a while (E24 M8,
    /// the second look; *provisional*, 10): what a person types in quick succession, each line
    /// given back by `lines_per_second`.
    pub lines_burst: u32,
    /// Frames waiting for a connection; a full queue drops it.
    pub outbound_queue: usize,
    /// Bytes waiting for a connection (E16 M2 T5c); a queue that would hold more drops it.
    pub outbound_bytes: usize,
    /// The most a viewer's record holds, in bytes (E16 M2 T5c): its oldest messages go first.
    pub record_bytes: usize,
    /// Finished games' replays kept in the archive (E16 M2 T5d), the listed and the closed ones
    /// each: beyond, the oldest go.
    pub replays_kept: usize,
    /// The bytes of the hosts' maps kept beside those replays, in each part (E24 M8 T9,
    /// *provisional*, 1 GiB; a map up to `host_map_file_bytes`): beyond, the oldest replays lose
    /// theirs and stay.
    pub replay_maps_bytes: u64,
    /// Games not over, in total.
    pub games: usize,
    /// Games not over, created from one address.
    pub games_per_address: usize,
    /// Spectators watching one game at once (E16 M2 T4; 0: none).
    pub spectators_per_game: usize,
    /// A running battle none of whose seats is held for this many milliseconds pauses (E16 M2 T5a;
    /// 0: never).
    pub empty_game_ms: u64,
    /// A paused battle nobody resumes within this many milliseconds is void (E16 M2 T5a; 0: never).
    pub paused_game_ms: u64,
    /// A running whole game none of whose seats is held for this many milliseconds stops (E24 M8,
    /// design-m8 §8.63; *provisional*, two minutes; 0: never): it goes on only by being loaded from
    /// its seats' automatic saves; under rules without saves it is over. Its clock stands
    /// meanwhile. The server's own absence counts: a start after a longer one stops every whole
    /// game at once.
    pub whole_empty_ms: u64,
    /// Named saves of one seat in one whole game (E24 M8; *provisional*).
    pub saves_per_seat: usize,
    /// Saves of the whole games created from one address (E24 M8; *provisional*): the named ones,
    /// and the automatic ones of the games that stopped, of which the oldest go for a new one's.
    pub saves_per_address: usize,
    /// Saves in total (E24 M8; *provisional*), counted alike.
    pub saves: usize,
    /// The bytes of the ended and stopped games kept for their saves (E24 M8; *provisional*): their
    /// journals and their hosts' maps.
    pub saves_bytes: u64,
    /// A save is kept this many milliseconds since it was made or last loaded (E24 M8;
    /// *provisional*, half a year; 0: for ever).
    pub saved_game_ms: u64,
    /// Failed logins a minute from one address (E16 M3 T2a): a login beyond them, and any login
    /// from the address until the minute is over, closes its connection.
    pub failed_logins_per_address: u32,
    /// Requests from one address an hour that may write the player log (E16 M3's review): a
    /// registration, a re-key, a rename, a listing preference; the one beyond closes its
    /// connection.
    pub account_changes_per_address: u32,
    /// Commands one game may hold (E16 M3 T4a): a game that reaches them without an end is void.
    /// It bounds a game's journal, its memory and its replay, which must fit `outbound_bytes`.
    pub commands_per_game: u32,
    /// A whole game's seat's map commands in one of its turns (E16 M5 T18): beyond them they are
    /// rejected, but the seat may still end its turn, answer its decisions and fight its battles.
    /// With the turn timer it bounds what one player's free commands add to the game's journal.
    /// Since E24 M8 T6c it bounds a seat's Quick Combat settings in one day of the game too
    /// (sent at any time, out of its turn too).
    pub commands_per_turn: u32,
    /// A whole game's seat's commands in one of its battles (E16 M5 T18): beyond them the
    /// server's computer plays its side for the rest of the battle.
    pub commands_per_battle: u32,
    /// The server's own commands in one battle of a whole game (E16 M5 T20, SRV-Q35): an unowned
    /// side's and those it plays for players past their clocks or bounds. A battle still open when
    /// they reach it voids its game, as `commands_per_game` voids a battle: a battle both of
    /// whose sides the computer plays has no other end the server can force. They count the
    /// computer's answers to a seat's commands too: keep it well above `commands_per_battle`.
    pub system_commands_per_battle: u32,
    /// A whole game's seat away this many milliseconds in one stretch, while the game runs and
    /// another seat is held, is handed to the computer (E16 M7 T3, SRV-Q39 (a); 0: never;
    /// *provisional* default, five minutes, a ranked battle's `grace_ms`).
    pub whole_grace_ms: u64,
    /// An ended whole game stays this many milliseconds for a seat whose player was in the game at
    /// its end and away (E24 M8 T8b, design-m8 §8.50; 0: not at all; *provisional*, ten minutes),
    /// though every connection left it: the seat's join tells it how the game ended, its record and
    /// its replay with it. The server keeps at most `games` ended games so, `games_per_address` of
    /// one address, the oldest; a restart keeps none.
    pub ended_game_ms: u64,
    /// The largest map file a host may provide, compressed, in bytes (E24 M8 T2c1; ADR-0018
    /// point 11): at most `h3_map::Limits`' (4 MiB). After its game the file goes back whole in one
    /// frame, base64 (E24 M8 T2c3b, the user's choice at its cut), which must fit `outbound_bytes`
    /// (`h3_protocol::upload::map_file_frame`): 1 MiB by default (*provisional*; the largest real
    /// map seen, a HotA map, is 480 KB, the base game's 123 KB).
    pub host_map_file_bytes: usize,
    /// The largest map a host may provide, inflated, in bytes: at most `h3_map::Limits`' (16 MiB). 4
    /// MiB by default (E24 M8 T9, *provisional*): eight times the largest shipped map (525 124
    /// bytes, `docs/formats/h3m.md`), as a game keeps the map's texts and pictures for its life.
    pub host_map_bytes: usize,
    /// Hosts' maps uploading at once, in total (E24 M8 T2c2a): each holds its file in memory until
    /// its game is created or it is refused, and its acceptance (the parse, the import, the
    /// game's start) runs on a thread of its own.
    pub host_map_uploads: usize,
    /// Hosts' maps uploading at once from one address (E24 M8 T2c2a).
    pub host_map_uploads_per_address: usize,
    /// The bytes of a host's map the server reads of one upload a second (E24 M8 T2c2a): an
    /// upload's pieces are outside the message rates (the user, at T2c2's cut), and its connection's
    /// next message is read only when its pieces so far are within this pace, each counted as a
    /// whole `max_frame` (E24 M8 T9: what a short one costs the server too). A file of
    /// `host_map_file_bytes` in full pieces must fit `host_map_upload_ms` at it.
    pub host_map_upload_rate: u64,
    /// An upload not finished within this many milliseconds of its opening ends (E24 M8 T2c2a).
    pub host_map_upload_ms: u64,
    /// An upload that brings no piece within this many milliseconds of the last one's reading, or of
    /// its opening, ends (E24 M8 T9, *provisional*): an open one keeps its place from the others.
    pub host_map_piece_ms: u64,
    /// The most entries of a game in setup's host's list of maps (E24 M8 T7b1, design-m8 §8.42;
    /// *provisional*, 512): each a summary within the frame bound, the list held in memory and
    /// sent whole to each joiner.
    pub setup_list_entries: usize,
    /// The turn durations a game in setup's host may choose among (E24 M8 T7b1: `turndur.txt`'s
    /// records, 11 in the original: one to thirty minutes, then unlimited, its first).
    pub setup_durations: u8,
    /// A game in setup not begun within this many milliseconds of its opening ends, its slots told
    /// `Goodbye { Abandoned }` (E24 M8 T7b1; *provisional*, four hours).
    pub setup_ms: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_frame: DEFAULT_MAX_CLIENT_FRAME,
            messages_per_second: 20,
            messages_per_address: 40,
            connections: 64,
            connections_per_address: 8,
            idle_timeout_ms: 300_000,
            ping_every_ms: 15_000,
            ping_timeout_ms: 30_000,
            hello_timeout_ms: 10_000,
            lobby_timeout_ms: 60_000,
            lobby_listing_ms: 3_600_000,
            lines_per_second: 3,
            lines_burst: 10,
            outbound_queue: 256,
            outbound_bytes: 2 << 20,
            record_bytes: 512 << 10,
            replays_kept: 10_000,
            replay_maps_bytes: 1 << 30,
            games: 16,
            games_per_address: 2,
            spectators_per_game: 8,
            empty_game_ms: 1_800_000,
            paused_game_ms: 259_200_000,
            whole_empty_ms: 120_000,
            saves_per_seat: 20,
            saves_per_address: 200,
            saves: 2_000,
            saves_bytes: 1 << 30,
            saved_game_ms: 15_552_000_000,
            failed_logins_per_address: 10,
            account_changes_per_address: 20,
            commands_per_game: 10_000,
            commands_per_turn: CommandBounds::DEFAULT.per_turn,
            commands_per_battle: CommandBounds::DEFAULT.per_battle,
            system_commands_per_battle: CommandBounds::DEFAULT.system_per_battle,
            whole_grace_ms: 300_000,
            ended_game_ms: 600_000,
            host_map_file_bytes: 1 << 20,
            host_map_bytes: 4 << 20,
            host_map_uploads: 4,
            host_map_uploads_per_address: 1,
            host_map_upload_rate: 1 << 20,
            host_map_upload_ms: 60_000,
            host_map_piece_ms: 10_000,
            setup_list_entries: 512,
            setup_durations: 11,
            setup_ms: 4 * 3_600_000,
        }
    }
}

impl Limits {
    /// Checks every bound against its range: none is 0 but the spectators and the deadlines of
    /// abandoned games (0: none), a frame holds a hello, and the timeouts, the deadlines and the
    /// queue stay where the clock's and the channel's arithmetic hold; a game is a thread; a
    /// fetched record, and the replay of a game of `commands_per_game` commands, fit in the
    /// outbound queue.
    fn check(&self) -> Result<(), Error> {
        let wide = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        let map = h3_map::Limits::default();
        let bounds = [
            ("max_frame", wide(self.max_frame), 256, 1 << 20),
            (
                "messages_per_second",
                u64::from(self.messages_per_second),
                1,
                u64::MAX,
            ),
            (
                "messages_per_address",
                u64::from(self.messages_per_address),
                1,
                u64::MAX,
            ),
            ("connections", wide(self.connections), 1, u64::MAX),
            (
                "connections_per_address",
                wide(self.connections_per_address),
                1,
                u64::MAX,
            ),
            ("idle_timeout_ms", self.idle_timeout_ms, 100, 86_400_000),
            ("ping_every_ms", self.ping_every_ms, 0, 86_400_000),
            ("ping_timeout_ms", self.ping_timeout_ms, 100, 86_400_000),
            ("hello_timeout_ms", self.hello_timeout_ms, 100, 86_400_000),
            ("lobby_timeout_ms", self.lobby_timeout_ms, 100, 86_400_000),
            ("lobby_listing_ms", self.lobby_listing_ms, 100, 86_400_000),
            (
                "lines_per_second",
                u64::from(self.lines_per_second),
                1,
                u64::MAX,
            ),
            ("lines_burst", u64::from(self.lines_burst), 1, 1_000),
            ("outbound_queue", wide(self.outbound_queue), 1, 1 << 20),
            (
                "outbound_bytes",
                wide(self.outbound_bytes),
                64 << 10,
                1 << 30,
            ),
            ("record_bytes", wide(self.record_bytes), 4 << 10, 256 << 20),
            ("replays_kept", wide(self.replays_kept), 1, 10_000_000),
            ("replay_maps_bytes", self.replay_maps_bytes, 0, 1 << 50),
            ("games", wide(self.games), 1, 4096),
            ("games_per_address", wide(self.games_per_address), 1, 4096),
            (
                "spectators_per_game",
                wide(self.spectators_per_game),
                0,
                1024,
            ),
            ("empty_game_ms", self.empty_game_ms, 0, YEAR_MS),
            ("paused_game_ms", self.paused_game_ms, 0, YEAR_MS),
            ("whole_empty_ms", self.whole_empty_ms, 0, YEAR_MS),
            ("saves_per_seat", wide(self.saves_per_seat), 1, 1_000),
            (
                "saves_per_address",
                wide(self.saves_per_address),
                1,
                1 << 20,
            ),
            ("saves", wide(self.saves), 1, 1 << 20),
            ("saves_bytes", self.saves_bytes, 1, 1 << 40),
            ("saved_game_ms", self.saved_game_ms, 0, 100 * YEAR_MS),
            ("whole_grace_ms", self.whole_grace_ms, 0, YEAR_MS),
            ("ended_game_ms", self.ended_game_ms, 0, 86_400_000),
            (
                "failed_logins_per_address",
                u64::from(self.failed_logins_per_address),
                1,
                u64::MAX,
            ),
            (
                "account_changes_per_address",
                u64::from(self.account_changes_per_address),
                1,
                u64::MAX,
            ),
            (
                "commands_per_game",
                u64::from(self.commands_per_game),
                1,
                1_000_000,
            ),
            (
                "commands_per_turn",
                u64::from(self.commands_per_turn),
                1,
                1_000_000,
            ),
            (
                "commands_per_battle",
                u64::from(self.commands_per_battle),
                1,
                1_000_000,
            ),
            (
                "system_commands_per_battle",
                u64::from(self.system_commands_per_battle),
                1,
                1_000_000,
            ),
            (
                "host_map_file_bytes",
                wide(self.host_map_file_bytes),
                1,
                wide(map.max_file_bytes),
            ),
            (
                "host_map_bytes",
                wide(self.host_map_bytes),
                1,
                wide(map.max_map_bytes),
            ),
            ("host_map_uploads", wide(self.host_map_uploads), 1, 4096),
            (
                "host_map_uploads_per_address",
                wide(self.host_map_uploads_per_address),
                1,
                4096,
            ),
            (
                "host_map_upload_rate",
                self.host_map_upload_rate,
                4096,
                1 << 30,
            ),
            (
                "host_map_upload_ms",
                self.host_map_upload_ms,
                1000,
                86_400_000,
            ),
            (
                "host_map_piece_ms",
                self.host_map_piece_ms,
                1000,
                86_400_000,
            ),
            ("setup_list_entries", wide(self.setup_list_entries), 1, 4096),
            ("setup_durations", u64::from(self.setup_durations), 1, 255),
            ("setup_ms", self.setup_ms, 1000, 86_400_000),
        ];
        for (name, value, min, max) in bounds {
            if !(min..=max).contains(&value) {
                return Err(Error(format!(
                    "limits.{name} = {value}: outside {min}..={max}"
                )));
            }
        }
        // Between two pings a live client says nothing (SRV-Q20).
        if self.ping_every_ms > 0 && self.ping_timeout_ms <= self.ping_every_ms {
            return Err(Error(format!(
                "limits.ping_timeout_ms = {}: it must be longer than ping_every_ms = {}",
                self.ping_timeout_ms, self.ping_every_ms
            )));
        }
        // A fetched record's frame escapes its text once more, at most doubling it.
        if self.record_bytes.saturating_mul(2) >= self.outbound_bytes {
            return Err(Error(format!(
                "limits.record_bytes = {}: a record must fit twice in outbound_bytes = {}",
                self.record_bytes, self.outbound_bytes
            )));
        }
        // The largest host's map uploads within its time at the pace (E24 M8 T2c2a).
        // In full pieces, each a whole frame (E24 M8 T9): the frame's bound holds one.
        let piece = h3_protocol::upload::piece_bytes(self.max_frame);
        let frames = self.host_map_file_bytes.div_ceil(piece);
        let pace_ms = wide(frames.saturating_mul(self.max_frame)).saturating_mul(1000)
            / self.host_map_upload_rate;
        if pace_ms > self.host_map_upload_ms {
            return Err(Error(format!(
                "limits.host_map_upload_ms = {}: a file of host_map_file_bytes = {} takes {pace_ms} \
                 ms at host_map_upload_rate = {}",
                self.host_map_upload_ms, self.host_map_file_bytes, self.host_map_upload_rate
            )));
        }
        // A host's map goes back whole in one frame after its game (E24 M8 T2c3b).
        let map_frame = h3_protocol::upload::map_file_frame(self.host_map_file_bytes);
        if map_frame > self.outbound_bytes {
            return Err(Error(format!(
                "limits.host_map_file_bytes = {}: its fetch (a frame of up to {map_frame} bytes) \
                 must fit in outbound_bytes = {}",
                self.host_map_file_bytes, self.outbound_bytes
            )));
        }
        let commands = usize::try_from(self.commands_per_game).unwrap_or(usize::MAX);
        let replay = commands
            .saturating_mul(REPLAY_BYTES_PER_COMMAND)
            .saturating_add(REPLAY_HEAD_BYTES);
        if replay > self.outbound_bytes {
            return Err(Error(format!(
                "limits.commands_per_game = {}: its replay (up to {replay} bytes) must fit in \
                 outbound_bytes = {}",
                self.commands_per_game, self.outbound_bytes
            )));
        }
        Ok(())
    }
}

impl Limits {
    /// The bounds on a whole game's seats' commands (E16 M5 T18) and the server's in a battle
    /// (T20).
    pub const fn commands(&self) -> CommandBounds {
        CommandBounds {
            per_turn: self.commands_per_turn,
            per_battle: self.commands_per_battle,
            system_per_battle: self.system_commands_per_battle,
        }
    }

    /// The bounds a host's map is read within (E24 M8 T2c1): `h3_map::Limits`' with the file's
    /// and the inflated map's sizes the server's.
    pub fn host_map(&self) -> h3_map::Limits {
        h3_map::Limits {
            max_file_bytes: self.host_map_file_bytes,
            max_map_bytes: self.host_map_bytes,
            ..h3_map::Limits::default()
        }
    }

    /// How many saves of whole games are kept, and how long (E24 M8).
    pub(crate) fn saves(&self) -> crate::saves::Bounds {
        crate::saves::Bounds {
            per_seat: self.saves_per_seat,
            per_address: self.saves_per_address,
            all: self.saves,
            bytes: self.saves_bytes,
            kept: crate::game::deadline(self.saved_game_ms),
        }
    }

    /// A whole game's grace for a seat away (E16 M7 T3): none for `whole_grace_ms = 0`.
    pub const fn whole_grace(&self) -> Option<u64> {
        if self.whole_grace_ms == 0 {
            None
        } else {
            Some(self.whole_grace_ms)
        }
    }
}

impl Config {
    /// Parses a configuration; relative paths are taken from `base`.
    pub fn parse(text: &str, base: &Path) -> Result<Self, Error> {
        let mut config: Self = toml::from_str(text).map_err(|e| Error(e.to_string()))?;
        config.limits.check()?;
        config.check_server()?;
        config.check_peers()?;
        config.check_offers()?;
        config.check_ladders()?;
        config.server.data = base.join(&config.server.data);
        config.content.packs = base.join(&config.content.packs);
        for offer in &mut config.offers {
            offer.scenario = base.join(&offer.scenario);
        }
        for map in &mut config.maps {
            map.file = base.join(&map.file);
        }
        for ladder in &mut config.ladders {
            for scenario in &mut ladder.scenarios {
                *scenario = base.join(&*scenario);
            }
        }
        Ok(config)
    }

    /// A public URL, and each of the other addresses, is a WebSocket address: `ws://` or `wss://`,
    /// then at most 200 visible ASCII characters (`h3_protocol::card::is_address`), and one a
    /// client can dial ([`address::check`]); a card names at most 8 addresses, the server's id
    /// among them. The card's texts keep the card's bounds (E16 M6 T2), and `[discovery] card_ms`
    /// its range.
    fn check_server(&self) -> Result<(), Error> {
        for (key, url) in self.server.dialed() {
            address::check(url).map_err(|why| Error(format!("server.{key} = {url:?}: {why}")))?;
        }
        if self.server.addresses.len() >= card::MAX_ADDRESSES {
            return Err(Error(format!(
                "server.addresses: at most {} besides the server's id",
                card::MAX_ADDRESSES - 1
            )));
        }
        let line = |text: &str| !text.chars().any(char::is_control);
        let name = self.server.name.as_deref();
        if name.is_some_and(|name| name.is_empty() || name.len() > card::MAX_TEXT || !line(name)) {
            return Err(Error(format!(
                "server.name: one line of 1 to {} bytes",
                card::MAX_TEXT
            )));
        }
        let description = &self.server.description;
        let lines = description.chars().all(|c| c == '\n' || !c.is_control());
        if description.len() > card::MAX_DESCRIPTION || !lines {
            return Err(Error(format!(
                "server.description: at most {} bytes, lines ending in \\n",
                card::MAX_DESCRIPTION
            )));
        }
        let operator = &self.server.operator;
        if operator.len() > card::MAX_OPERATOR || !line(operator) {
            return Err(Error(format!(
                "server.operator: one line of at most {} bytes",
                card::MAX_OPERATOR
            )));
        }
        if !CARD_MS.contains(&self.discovery.card_ms) {
            return Err(Error(format!(
                "discovery.card_ms = {}: from {} to {}",
                self.discovery.card_ms,
                CARD_MS.start(),
                CARD_MS.end()
            )));
        }
        Ok(())
    }

    /// At most as many peers as a card names (E16 M6 T3), each with an Ed25519 key in hex and a
    /// WebSocket address, no key or address twice; `[discovery] refresh_ms`, `timeout_ms`, `depth`
    /// and `cards` in their ranges. That no peer has the server's own key is the start's check.
    fn check_peers(&self) -> Result<(), Error> {
        use crate::accounts::{Authenticator, Ed25519};
        if self.peers.len() > card::MAX_PEERS {
            return Err(Error(format!("at most {} [[peer]]", card::MAX_PEERS)));
        }
        for (i, peer) in self.peers.iter().enumerate() {
            let key = h3_protocol::account::from_hex(&peer.key);
            if !key.is_some_and(|key| Ed25519.accepts(&key)) {
                return Err(Error(format!(
                    "peer {i}: key = {:?}: not an Ed25519 public key in 64 lowercase hex digits",
                    peer.key
                )));
            }
            if !card::is_address(&peer.address) {
                return Err(Error(format!(
                    "peer {i}: address = {:?}: not a ws:// or wss:// address",
                    peer.address
                )));
            }
            let before = &self.peers[..i];
            if before
                .iter()
                .any(|p| p.key == peer.key || p.address == peer.address)
            {
                return Err(Error(format!("peer {i}: its key or its address is taken")));
            }
        }
        let discovery = &self.discovery;
        within("refresh_ms", discovery.refresh_ms, REFRESH_MS)?;
        within("timeout_ms", discovery.timeout_ms, TIMEOUT_MS)?;
        within("depth", discovery.depth, DEPTH)?;
        within("cards", discovery.cards, CARDS)
    }

    /// At least one offer, map or host rules; ids present and distinct, a map's from every
    /// offer's too, host rules' from both (E24 M8 T2c1); a player's seat in each offer; a map's
    /// and host rules' turn one of the original's (E16 M5 T17).
    fn check_offers(&self) -> Result<(), Error> {
        if self.offers.is_empty() && self.maps.is_empty() && self.host_rules.is_empty() {
            return Err(Error(String::from(
                "no [[offer]], no [[map]] and no [[host_rules]]: a server offers a game",
            )));
        }
        for (i, rules) in self.host_rules.iter().enumerate() {
            let taken = self.host_rules[..i].iter().any(|r| r.id == rules.id)
                || self.maps.iter().any(|m| m.id == rules.id)
                || self.offers.iter().any(|o| o.id == rules.id);
            if rules.id.is_empty() || taken {
                return Err(Error(format!("host_rules {i}: its id is empty or taken")));
            }
            timed(&rules.id, rules.turn_minutes)?;
        }
        for (i, map) in self.maps.iter().enumerate() {
            let taken = self.maps[..i].iter().any(|m| m.id == map.id)
                || self.offers.iter().any(|o| o.id == map.id);
            if map.id.is_empty() || taken {
                return Err(Error(format!("map {i}: its id is empty or taken")));
            }
            timed(&map.id, map.turn_minutes)?;
        }
        for (i, offer) in self.offers.iter().enumerate() {
            if offer.id.is_empty() || self.offers[..i].iter().any(|o| o.id == offer.id) {
                return Err(Error(format!("offer {i}: its id is empty or taken")));
            }
            if offer.bots.contains(&BotSeat::Attacker) && offer.bots.contains(&BotSeat::Defender) {
                return Err(Error(format!(
                    "offer `{}`: bots play both seats: a hosted game needs a player",
                    offer.id
                )));
            }
        }
        Ok(())
    }

    /// Each ladder checked; ids distinct (E16 M4 T1); no offer named as a ladder's pool names its
    /// scenarios (`<ladder>.<n>`, E16 M4 T2); a bot on several ladders the same account on each
    /// (E16 M4 T5).
    fn check_ladders(&self) -> Result<(), Error> {
        for (i, ladder) in self.ladders.iter().enumerate() {
            ladder.check()?;
            if self.ladders[..i].iter().any(|l| l.id == ladder.id) {
                return Err(Error(format!("ladder `{}`: its id is taken", ladder.id)));
            }
            let before = self.ladders[..i].iter().flat_map(|l| &l.bots);
            let other =
                |bot: &LadderBot| before.clone().any(|b| b.login == bot.login && *b != *bot);
            if let Some(bot) = ladder.bots.iter().find(|bot| other(bot)) {
                return Err(Error(format!(
                    "ladder `{}`: bot `{}` differs from its entry on another ladder",
                    ladder.id, bot.login
                )));
            }
            let prefix = format!("{}.", ladder.id);
            if let Some(offer) = self.offers.iter().find(|o| o.id.starts_with(&prefix)) {
                return Err(Error(format!(
                    "offer `{}`: ladder `{}` names its pool's scenarios so",
                    offer.id, ladder.id
                )));
            }
        }
        Ok(())
    }

    /// Reads and parses a configuration file.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let text =
            fs::read_to_string(path).map_err(|e| Error(format!("{}: {e}", path.display())))?;
        let base = path.parent().unwrap_or(Path::new("."));
        Self::parse(&text, base).map_err(|e| Error(format!("{}: {e}", path.display())))
    }
}

/// Whether `[discovery] <key> = value` is in `range`, or why not.
fn within<T: PartialOrd + fmt::Display>(
    key: &str,
    value: T,
    range: std::ops::RangeInclusive<T>,
) -> Result<(), Error> {
    if range.contains(&value) {
        return Ok(());
    }
    Err(Error(format!(
        "discovery.{key} = {value}: from {} to {}",
        range.start(),
        range.end()
    )))
}

/// Whether a `[[map]]`'s or a `[[host_rules]]`' timing holds (E16 M5 T17): a turn of one of the
/// original's durations.
fn timed(id: &str, turn_minutes: Option<u8>) -> Result<(), Error> {
    if let Some(minutes) = turn_minutes
        && !TURN_MINUTES.contains(&minutes)
    {
        return Err(Error(format!(
            "map `{id}`: a turn of {minutes} minutes: the original's are {TURN_MINUTES:?}"
        )));
    }
    Ok(())
}
