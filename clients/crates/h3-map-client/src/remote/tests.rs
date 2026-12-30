//! A seat of a whole game over loopback (E24 M8 T4a): a host of whole games over a real
//! WebSocket on threads, as `h3-server` hosts them (`h3-protocol`'s `Connection` for each
//! connection, a `GameSession` for each game, sans-I/O both), with a lobby of its own: the duel
//! map of the golden adventure replays offered (`duel-map`) and taken from a host under the rules
//! `host`, in pieces of [`PIECE`] bytes; every player of a map a human's seat, as the server's.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ed25519_dalek::{Signer as _, SigningKey};
use h3_game::GameRuleset;
use h3_game::{Actor, GameSetup};
use h3_protocol::account::{KEY_BYTES, SIGNATURE_BYTES};
use h3_protocol::codec::{self, DEFAULT_MAX_CLIENT_FRAME};
use h3_protocol::connection::{Connection as Gate, Host as Welcome, Received, Signer};
use h3_protocol::map::game::manifest;
use h3_protocol::session::game::{
    Clock, CommandBounds, GameEntry, GameOptions, GameSession, Spectators,
};
use h3_protocol::session::{ConnId, Outbound};
use h3_protocol::wire::game::{
    Answer, ChestChoice, Computer, GameEvent, GameQuestion, MapIdentity, SeatKind,
};
use h3_protocol::wire::{GameOption, PackRef, Phase, Refusal, WireU64};
use tungstenite::Message;

use super::*;

mod auto;
pub(crate) mod faults;
mod leave;
mod lost;
pub(crate) mod saves;
mod setups;
use crate::connect::{self, Done, Game, Options};
use crate::host::map_pictures;

/// The offer's id.
const OFFER: &str = "duel-map";

/// The rules for hosts' maps' id.
const RULES: &str = "host";

/// The most bytes of the file a piece carries (the server's are near its frame bound): the duel
/// map's 1 646 come in four.
const PIECE: u32 = 512;

/// The duel map's path in the repository.
const DUEL: &str = "fixtures/maps/e08-duel-36.h3m";

/// The host's key, which signs its welcomes.
#[derive(Debug)]
struct Key(SigningKey);

impl Signer for Key {
    fn key(&self) -> [u8; KEY_BYTES] {
        self.0.verifying_key().to_bytes()
    }

    fn sign(&self, message: &[u8]) -> [u8; SIGNATURE_BYTES] {
        self.0.sign(message).to_bytes()
    }
}

/// A connection's open upload.
struct Upload {
    seq: u32,
    size: usize,
    player: u8,
    computers: Vec<u8>,
    bytes: Vec<u8>,
}

/// What the host's connections share: the rules, the games by id, each connection's gate and
/// queue, the game each connection's seat is of, each connection's open upload.
struct Shared {
    /// Its address (E24 M6 T8: [`Loopback::retaken`]).
    address: String,
    rules: &'static GameRuleset,
    games: BTreeMap<u32, GameSession<'static>>,
    /// Each game's map file and setup, and its journal's entries so far (E24 M8 T4c: the game
    /// re-run in-process as `h3-server record` runs a replay, [`recorded`]).
    played: BTreeMap<u32, (Vec<u8>, GameSetup, Vec<GameEntry>)>,
    /// The bound of each player's record (E24 M8 T4c; `[limits] record_bytes`), unbounded unless
    /// a test cuts it.
    record_bytes: usize,
    /// The clock its games are created with (E24 M8 T5c1), unlimited unless a test times them;
    /// the lobby's list shows it for the offer, the rules and each game.
    clock: Clock,
    gates: BTreeMap<u64, (Gate, Sender<(String, bool)>)>,
    seated: BTreeMap<u64, u32>,
    uploads: BTreeMap<u64, Upload>,
    /// The protocol's `Ping`s heard, by connection (E24 M8 T5c's check: a seat's keep-alive).
    pings: BTreeMap<u64, u32>,
    /// Whether the games created take the host's computer for their battles' unowned sides (E24
    /// M8 T6a: a battle against a map's monsters), as the server's; none unless a test asks.
    computer: bool,
    /// Whether that computer asks Auto Combat's question of a human's side (E24 M8 T6c,
    /// [`Asker`]).
    asking: bool,
    /// What it does to its connections besides (E24 M8 T8a).
    faults: faults::Faults,
    /// The games in setup (E24 M8 T7b3: [`setups`]).
    setups: setups::Setups,
    /// The saves of its games (E24 M8, design-m8 §8.63), as a test asks.
    saves: saves::Saves,
}

/// The host's computer for the battles' unowned sides (E24 M8 T6a), as the server's
/// `ComputerBot`: the original's battle AI, all-seeing, from a stream of its own.
#[derive(Debug)]
struct BattleAi(h3_kernel::Rng);

impl h3_protocol::session::Bot for BattleAi {
    fn command(
        &mut self,
        state: &h3_battle::BattleState,
        ruleset: &h3_content_battle::BattleRuleset,
        side: h3_battle::BattleSide,
        _legal: &h3_battle::LegalCommands,
    ) -> h3_battle::Command {
        h3_battle_ai::choose(state, ruleset, side, &mut self.0)
    }
}

/// The host's computer asking Auto Combat's question (E24 M8 T6c: the server's yes put in by a
/// test's bot): the battle AI's choice, but for a human's side its retreat test's yes while the
/// battle may ask, the question's OK the offer of 100 gold, the offer's OK the Surrender and its
/// Cancel the Retreat; else the stack's Defend.
#[derive(Debug)]
struct Asker(BattleAi);

impl h3_protocol::session::Bot for Asker {
    fn command(
        &mut self,
        state: &h3_battle::BattleState,
        ruleset: &h3_content_battle::BattleRuleset,
        side: h3_battle::BattleSide,
        legal: &h3_battle::LegalCommands,
    ) -> h3_battle::Command {
        self.0.command(state, ruleset, side, legal)
    }

    fn human(
        &mut self,
        _state: &h3_battle::BattleState,
        _ruleset: &h3_content_battle::BattleRuleset,
        _: (h3_battle::BattleSide, h3_contracts::RetreatFacts),
        _legal: &h3_battle::LegalCommands,
        asking: h3_protocol::session::Asking,
    ) -> Result<h3_battle::Command, GameQuestion> {
        use h3_protocol::session::Asking;
        match asking {
            Asking::Turn { may_ask: true, .. } => Err(GameQuestion::Retreat {}),
            Asking::Answer {
                asked: GameQuestion::Retreat {},
                ok: true,
            } => Err(GameQuestion::Offer { price: 100 }),
            Asking::Answer {
                asked: GameQuestion::Offer { .. },
                ok,
            } => Ok(if ok {
                h3_battle::Command::Surrender
            } else {
                h3_battle::Command::Retreat
            }),
            // Else the stack defends: never a leaving the human did not answer for.
            _ => Ok(h3_battle::Command::Defend),
        }
    }
}

/// The repository's root.
fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// The packs' rules the golden replays are played under (`h3-server`'s offer's).
pub(crate) fn rules() -> GameRuleset {
    let ids = ["base", "ab", "sod"].map(String::from);
    h3_files::adventure::load_rules(&repo().join("packs"), &ids, "base:faithful").unwrap()
}

/// A fresh directory for one test's files.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("h3-map-connect-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A host of whole games: its address (`ws://127.0.0.1:…`) and what its connections share.
fn host() -> (String, Arc<Mutex<Shared>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("ws://127.0.0.1:{}", listener.local_addr().unwrap().port());
    let shared = Arc::new(Mutex::new(Shared {
        address: address.clone(),
        rules: Box::leak(Box::new(rules())),
        games: BTreeMap::new(),
        played: BTreeMap::new(),
        record_bytes: usize::MAX,
        clock: Clock::UNLIMITED,
        gates: BTreeMap::new(),
        seated: BTreeMap::new(),
        uploads: BTreeMap::new(),
        pings: BTreeMap::new(),
        computer: false,
        asking: false,
        faults: faults::Faults::default(),
        setups: setups::Setups::default(),
        saves: saves::Saves::default(),
    }));
    let key = Arc::new(Key(SigningKey::from_bytes(&[42; 32])));
    let (id, all) = (address.clone(), shared.clone());
    std::thread::Builder::new()
        .spawn(move || {
            for (n, stream) in (1..).zip(listener.incoming()) {
                let (shared, key, id) = (all.clone(), key.clone(), id.clone());
                std::thread::Builder::new()
                    .spawn(move || connection(stream.unwrap(), n, &shared, (&key, &id)))
                    .unwrap();
            }
        })
        .unwrap();
    (address, shared)
}

/// One connection numbered `n`, until either side closes it.
fn connection(stream: TcpStream, n: u64, shared: &Mutex<Shared>, (key, id): (&Key, &str)) {
    // Deaf (E24 M8 T8a): the stream dropped, no handshake.
    {
        let faults = &mut lock(shared).faults;
        if faults.deaf {
            return;
        }
        faults.dials += 1;
    }
    let mut times = faults::Times::new();
    let handle = stream.try_clone().unwrap();
    let Ok(mut socket) = tungstenite::accept(stream) else {
        return;
    };
    handle
        .set_read_timeout(Some(Duration::from_millis(2)))
        .unwrap();
    let (queue, queued) = mpsc::channel();
    let challenge = [u8::try_from(n % 256).unwrap(); 32];
    let gate = Gate::new(DEFAULT_MAX_CLIENT_FRAME, challenge, true);
    lock(shared).gates.insert(n, (gate, queue));
    let welcome = Welcome {
        program: "loopback host",
        id,
        addresses: &[],
        signer: key,
    };
    // The faults (E24 M8 T8a): whether the connection goes on.
    let cut = || {
        let _ = handle.shutdown(std::net::Shutdown::Both);
        gone(shared, n);
    };
    loop {
        let act = times.look(&mut lock(shared).faults, n);
        match act {
            faults::Act::Nothing => {}
            faults::Act::Ping => {
                let _ = socket.send(Message::Ping(Vec::new().into()));
            }
            faults::Act::Hush => {
                std::thread::sleep(Duration::from_millis(2));
                continue;
            }
            faults::Act::Cut => return cut(),
            faults::Act::Goodbye(reason) => {
                let _ = socket.send(faults::goodbye(reason));
                let _ = socket.close(None);
                let _ = socket.flush();
                return gone(shared, n);
            }
        }
        while let Ok((frame, close)) = queued.try_recv() {
            let late = faults::late(&lock(shared).faults, &frame);
            late.into_iter().for_each(std::thread::sleep);
            if socket.send(Message::text(frame)).is_err() {
                return gone(shared, n);
            }
            if close {
                let _ = socket.close(None);
                let _ = socket.flush();
                return gone(shared, n);
            }
        }
        match socket.read() {
            Ok(Message::Text(text)) => {
                let act = times.message(&mut lock(shared).faults, n, text.as_str());
                match act {
                    faults::Act::Cut => return cut(),
                    faults::Act::Goodbye(reason) => {
                        let _ = socket.send(faults::goodbye(reason));
                        let _ = socket.close(None);
                        let _ = socket.flush();
                        return gone(shared, n);
                    }
                    _ => {}
                }
                receive(&mut lock(shared), n, text.as_bytes(), &welcome);
                let after = faults::cut_after(&mut lock(shared).faults, n, text.as_str());
                if after == Some(faults::Cut::Restart) {
                    let mut shared = lock(shared);
                    let game = shared.seated[&n];
                    faults::restarted(&mut shared, game);
                }
                if after.is_some() {
                    return cut();
                }
            }
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => return gone(shared, n),
        }
    }
}

/// A game's frames `out` sent to their connections.
fn routed(shared: &Shared, out: Vec<Outbound>) {
    for o in out {
        if let Some((_, queue)) = shared.gates.get(&o.to.0) {
            let _ = queue.send((o.frame, o.close));
        }
    }
}

/// Connection `n` closed.
fn gone(shared: &Mutex<Shared>, n: u64) {
    let mut shared = lock(shared);
    shared.gates.remove(&n);
    if let Some(game) = shared.seated.remove(&n)
        && let Some(session) = shared.games.get_mut(&game)
    {
        session.disconnected(ConnId(n));
        let mut told = Vec::new();
        session.tell_presence(&mut told);
        session.tell_held(&mut told);
        routed(&shared, told);
    }
    setups::gone(&mut shared, n);
}

/// The client's `frame` on connection `n`, as the server's host takes it.
fn receive(shared: &mut Shared, n: u64, frame: &[u8], welcome: &Welcome<'_>) {
    if frame.starts_with(br#"{"Ping""#) {
        *shared.pings.entry(n).or_default() += 1;
    }
    let Some((gate, _)) = shared.gates.get_mut(&n) else {
        return;
    };
    let mut out = Vec::new();
    match gate.receive(frame, welcome) {
        Received::Reply { frame, close } => out.push((n, frame, close)),
        Received::Game(message) => lobby(shared, n, message, &mut out),
        Received::Account(_) => {}
    }
    for (to, frame, close) in out {
        if let Some((_, queue)) = shared.gates.get(&to) {
            let _ = queue.send((frame, close));
        }
    }
}

/// A frame of `message` for connection `n`.
fn reply(n: u64, message: &ServerMessage) -> (u64, String, bool) {
    (n, codec::encode_text(message), false)
}

/// The lobby's and the games' answer to connection `n`'s `message`.
fn lobby(shared: &mut Shared, n: u64, message: ClientMessage, out: &mut Vec<(u64, String, bool)>) {
    let refused = |reason| reply(n, &ServerMessage::Refused { reason });
    // E24 M8 T7b3: a game in setup's.
    let Some(message) = setups::lobby(shared, n, message, out) else {
        return;
    };
    match message {
        // E24 M8 T5c1: the offer, the rules and the games, each with its clock.
        ClientMessage::ListGames { seq } => out.push(reply(n, &games(shared, seq))),
        ClientMessage::CreateMapGame {
            seq,
            offer,
            player,
            computers,
            ..
        } => {
            if offer != OFFER {
                return out.push(refused(Refusal::NoSuchOffer));
            }
            let bytes = std::fs::read(repo().join(DUEL)).unwrap();
            create(shared, (n, seq), &bytes, (player, &computers), out);
        }
        ClientMessage::UploadMap {
            seq,
            rules,
            size,
            player,
            computers,
            ..
        } => {
            if rules != RULES {
                return out.push(refused(Refusal::NoSuchRules));
            }
            let size = usize::try_from(size).unwrap();
            let bytes = Vec::new();
            (shared.uploads).insert(
                n,
                Upload {
                    seq,
                    size,
                    player,
                    computers,
                    bytes,
                },
            );
            out.push(reply(n, &ServerMessage::UploadReady { seq, piece: PIECE }));
        }
        ClientMessage::MapPiece { data, .. } => {
            let Some(upload) = shared.uploads.get_mut(&n) else {
                return out.push(refused(Refusal::NoUpload));
            };
            upload.bytes.extend(upload::decode(&data).unwrap());
            if upload.bytes.len() >= upload.size {
                let upload = shared.uploads.remove(&n).unwrap();
                let seats = (upload.player, &upload.computers[..]);
                create(shared, (n, upload.seq), &upload.bytes, seats, out);
            }
        }
        ClientMessage::GameJoin { game, .. } => {
            if !shared.games.contains_key(&game) {
                return out.push(refused(Refusal::NoSuchGame));
            }
            shared.seated.insert(n, game);
            play(shared, (n, game), message, out);
            // A line of player 0's right behind the join (E24 M8 T8a).
            if let Some(text) = shared.faults.greets.clone() {
                let said = ServerMessage::Said {
                    from: 0,
                    whisper: false,
                    text,
                };
                out.push(reply(n, &said));
            }
        }
        message => {
            if let Some(message) = saves::lobby(shared, n, message, out)
                && let Some(&game) = shared.seated.get(&n)
            {
                play(shared, (n, game), message, out);
            }
        }
    }
}

/// Connection `n`'s `message` to its game `game`.
fn play(
    shared: &mut Shared,
    (n, game): (u64, u32),
    message: ClientMessage,
    out: &mut Vec<(u64, String, bool)>,
) {
    let mut sent = Vec::new();
    if let Some(session) = shared.games.get_mut(&game) {
        session.handle(ConnId(n), message, &mut sent);
        session.tell_presence(&mut sent);
        session.tell_held(&mut sent);
        let entries = session.drain_entries();
        if let Some((_, _, journal)) = shared.played.get_mut(&game) {
            journal.extend(entries);
        }
    }
    out.extend(sent.into_iter().map(|o| (o.to.0, o.frame, o.close)));
}

/// A game of the map file `bytes` created for connection `n`'s ask `seq`, its seat of `player`
/// taken, as the server's lobby creates one: every player a human's seat but the `computers`
/// (E24 M8 T4b; no host's computer here: the session ends their turns).
fn create(
    shared: &mut Shared,
    (n, seq): (u64, u32),
    bytes: &[u8],
    (player, computers): (u8, &[u8]),
    out: &mut Vec<(u64, String, bool)>,
) {
    let game = u32::try_from(shared.games.len() + shared.setups.open()).unwrap() + 1;
    let raw = h3_map::read(bytes, &h3_map::Limits::default()).unwrap();
    let mut setup = h3_map::import(&raw, shared.rules).unwrap();
    for player in &mut setup.players {
        player.human = true;
    }
    for &computer in computers {
        setup.players[usize::from(computer)].human = false;
    }
    let mut session = hosted(shared, game, (bytes, &setup));
    computer_of(shared, &mut session);
    shared.games.insert(game, session);
    (shared.played).insert(game, (bytes.to_vec(), setup, Vec::new()));
    out.push(reply(n, &ServerMessage::GameCreated { seq, game }));
    shared.seated.insert(n, game);
    let join = ClientMessage::GameJoin {
        game,
        player,
        token: None,
    };
    play(shared, (n, game), join, out);
}

/// Game `game` of the map file `.0` and its setup `.1` as the host hosts it, nothing of it run.
fn hosted(shared: &Shared, game: u32, (bytes, setup): (&[u8], &GameSetup)) -> GameSession<'static> {
    let rules = shared.rules;
    let raw = h3_map::read(bytes, &h3_map::Limits::default()).unwrap();
    let identity = MapIdentity {
        content_hash: WireU64(h3_sim::adventure::replay::map_content_hash(bytes)),
        import_version: h3_map::MAP_IMPORT_VERSION,
    };
    let options = GameOptions {
        game,
        checkpoint_every: 0,
        record_bytes: shared.record_bytes,
        clock: shared.clock,
        commands: shared.faults.bounds.unwrap_or(CommandBounds::NONE),
        spectators: Spectators::NONE,
    };
    let token = |p: PlayerId| format!("token-{game}-{}", p.raw());
    GameSession::new(rules, setup, 7, manifest(rules, identity), options, token)
        .unwrap()
        .named(shared.saves.names.clone(), shared.saves.on)
        .pictured(Arc::new(map_pictures(&raw).unwrap()))
        .unwrap()
}

/// `session` given the host's computer where a test asks for it.
fn computer_of(shared: &Shared, session: &mut GameSession<'static>) {
    if !shared.computer {
        return;
    }
    let rng = h3_kernel::Rng::for_stream(7, h3_kernel::StreamId::AGENT);
    // The handed-over colours' computer player the faithful one, as before E31 T6f2.
    let faithful = h3_game::computer::Variant::Faithful;
    let bot: Box<dyn h3_protocol::session::Bot + Send> = if shared.asking {
        Box::new(Asker(BattleAi(rng)))
    } else {
        Box::new(BattleAi(rng))
    };
    session.computer(bot, 7, faithful, &mut Vec::new());
}

/// The lobby's list numbered `seq` (E24 M8 T5c1): the offer, the rules for hosts' maps and each
/// game, each with the host's clock (what else they hold the client does not read).
fn games(shared: &Shared, seq: u32) -> ServerMessage {
    let clock = shared.clock;
    let clock = OfferClock {
        turn_ms: clock.turn_ms.map(|ms| u32::try_from(ms).unwrap()),
        level_up_ms: clock.level_up_ms.map(|ms| u32::try_from(ms).unwrap()),
        battle_ms: (clock.battle).map(|b| u32::try_from(b.base_ms).unwrap()),
        increment_ms: (clock.battle).map_or(0, |b| u32::try_from(b.increment_ms).unwrap()),
    };
    let packs = vec![PackRef {
        id: "base".to_owned(),
        version: "0".to_owned(),
    }];
    let map = MapIdentity {
        content_hash: WireU64(0),
        import_version: h3_map::MAP_IMPORT_VERSION,
    };
    let offer = MapOffer {
        id: OFFER.to_owned(),
        name: "Duel".to_owned(),
        size: 36,
        levels: 1,
        players: vec![0, 1],
        kinds: vec![SeatKind::Any; 2],
        difficulty: 1,
        packs: packs.clone(),
        profile: "base:faithful".to_owned(),
        options: Vec::new(),
        ruleset_hash: WireU64(0),
        map,
        computer: Computer::Fair,
        clock,
        saves: true,
    };
    let rules = HostRules {
        id: RULES.to_owned(),
        difficulty: 1,
        packs,
        profile: "base:faithful".to_owned(),
        options: Vec::new(),
        ruleset_hash: WireU64(0),
        computer: Computer::Fair,
        clock,
        saves: true,
    };
    let map_games = (shared.games.keys())
        .map(|&game| MapGameInfo {
            game,
            offer: OFFER.to_owned(),
            clock,
            phase: Phase::Running,
            open: Vec::new(),
            seated: Vec::new(),
            spectators: false,
            setup: shared.setups.begun(game),
        })
        .collect();
    ServerMessage::Games {
        seq,
        offers: Vec::new(),
        games: Vec::new(),
        maps: vec![offer],
        host_rules: vec![rules],
        map_games,
        setups: shared.setups.listed(),
    }
}

/// Game `game`'s players' records as `h3-server record` writes them (E24 M8 T4c,
/// `h3_server::record::record_replay`): the game re-run in-process from its map, setup and seed
/// with every accepted command its journal holds, each player's numbered by a counter of its own
/// from 1, the system actor's apart; unbounded records, no clock.
fn recorded(shared: &Mutex<Shared>, game: u32) -> Vec<String> {
    let shared = lock(shared);
    let rules = shared.rules;
    let (bytes, setup, journal) = &shared.played[&game];
    let raw = h3_map::read(bytes, &h3_map::Limits::default()).unwrap();
    let identity = MapIdentity {
        content_hash: WireU64(h3_sim::adventure::replay::map_content_hash(bytes)),
        import_version: h3_map::MAP_IMPORT_VERSION,
    };
    let options = GameOptions {
        game,
        checkpoint_every: 0,
        record_bytes: usize::MAX,
        clock: Clock::UNLIMITED,
        commands: CommandBounds::NONE,
        spectators: Spectators::NONE,
    };
    let mut out = Vec::new();
    let mut session =
        GameSession::prepare(rules, setup, 7, manifest(rules, identity), options, false)
            .unwrap()
            .pictured(Arc::new(map_pictures(&raw).unwrap()))
            .unwrap()
            .launch(&mut out);
    let players = session.state().players();
    let mut seqs = vec![0_u32; players];
    for entry in journal {
        let (actor, command) = match entry {
            GameEntry::Command(actor, command) => (*actor, command),
            GameEntry::Numbered(player, _, command) => (Actor::Player(*player), command),
            _ => continue,
        };
        let wire = h3_protocol::map::game::command(command);
        match actor {
            Actor::Player(player) => {
                let seq = &mut seqs[player.index()];
                *seq += 1;
                session.play(player, *seq, wire, &mut out).unwrap();
            }
            Actor::System => session.system(wire, &mut out).unwrap(),
        }
    }
    (0..players)
        .map(|p| {
            session
                .record(PlayerId::new(u8::try_from(p).unwrap()))
                .unwrap()
        })
        .collect()
}

/// The options of a session at `address` of `game` as `player`, its pins in `dir`, to day `days`.
fn options(address: &str, game: Game, player: u8, dir: &Path, days: u32) -> Options {
    Options {
        address: address.to_owned(),
        game,
        player,
        token: None,
        name: "tester".to_owned(),
        pins: dir.join("pins.txt"),
        packs: repo().join("packs"),
        days: Some(days),
        computers: Vec::new(),
        script: None,
        drop: None,
        drop_battle: None,
        lose: None,
        record: None,
        quick_combat: None,
        window: None,
        resign: None,
        leave: None,
        seats: dir.join(format!("seats-{player}.toml")),
        saves: None,
        save: None,
    }
}

/// Waits until the host holds game `game`.
fn hosts(shared: &Mutex<Shared>, game: u32) {
    for _ in 0..2_000 {
        if lock(shared).games.contains_key(&game) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("no game {game}");
}

/// A session of `options` on a thread of its own: its end and its lines.
fn spawned(options: Options) -> std::thread::JoinHandle<(Result<Done, String>, Vec<String>)> {
    std::thread::Builder::new()
        .spawn(move || {
            let mut lines = Vec::new();
            let done = connect::session(&options, &mut lines);
            (done, lines)
        })
        .unwrap()
}

#[test]
fn two_seats_play_a_host_s_map_uploaded_in_pieces_to_its_day_limit() {
    let (address, shared) = host();
    let dir = scratch("upload");
    let upload = Game::Upload {
        map: repo().join(DUEL),
        rules: RULES.to_owned(),
    };
    let creator = spawned(options(&address, upload, 0, &dir, 2));
    hosts(&shared, 1);
    let mut lines = Vec::new();
    let joiner = connect::session(&options(&address, Game::Join(1), 1, &dir, 2), &mut lines);
    let (created, created_lines) = creator.join().unwrap();
    let (created, joined) = (created.unwrap(), joiner.unwrap());
    for done in [&created, &joined] {
        // Each ended its turns of days 1 and 2, then saw day 3 begin.
        assert_eq!(
            (done.game, done.content, done.turns, done.day),
            (1, Content::Same, 2, 3)
        );
    }
    assert_eq!(created.player, PlayerId::new(0));
    assert_eq!(created.token.as_deref(), Some("token-1-0"));
    assert_eq!(joined.token.as_deref(), Some("token-1-1"));
    let size = std::fs::metadata(repo().join(DUEL)).unwrap().len();
    let expected = [
        "welcomed by loopback host".to_owned(),
        "the game's turns: unlimited".to_owned(),
        format!("uploaded the map: {size} bytes in pieces of {PIECE}"),
        "created game 1".to_owned(),
        "joined game 1 as player 0".to_owned(),
        "the seat's token: token-1-0".to_owned(),
        "content: Same".to_owned(),
        "day 1: ended its turn".to_owned(),
        "day 2: ended its turn".to_owned(),
        "day 3: past the day limit 2".to_owned(),
        "the seat's record: the server's, messages 1 to 10".to_owned(),
    ];
    // The first contact pinned the key; the joiner found it pinned.
    assert!(created_lines[0].starts_with("pinned the server's key "));
    assert_eq!(created_lines[1..], expected);
    assert_eq!(
        lines[1..3],
        ["the game's turns: unlimited", "joined game 1 as player 1"]
    );
    assert!(lines.iter().all(|l| !l.starts_with("pinned")));
    // The pin holds the host's key.
    let pins = read_pins(&dir.join("pins.txt")).unwrap();
    let key = Key(SigningKey::from_bytes(&[42; 32])).key();
    assert_eq!(pins.key(&address), Some(key));
    // E24 M8 T4c: each seat's record is what `h3-server record` writes of the game's commands.
    let records = recorded(&shared, 1);
    assert_eq!(
        (created.record.as_str(), joined.record.as_str()),
        (&*records[0], &*records[1])
    );
}

#[test]
fn an_offer_s_game_is_created_and_a_join_of_none_or_of_a_taken_seat_refused() {
    let (address, shared) = host();
    let dir = scratch("offer");
    let offer = Game::Offer(OFFER.to_owned());
    let creator = spawned(options(&address, offer, 1, &dir, 1));
    hosts(&shared, 1);
    // Another seat's join of the same seat, and a join of a game the host does not hold.
    let mut lines = Vec::new();
    let taken = connect::session(&options(&address, Game::Join(1), 1, &dir, 1), &mut lines);
    assert_eq!(taken, Err("refused: SeatTaken".to_owned()));
    let none = connect::session(&options(&address, Game::Join(9), 0, &dir, 1), &mut lines);
    assert_eq!(none, Err("refused: NoSuchGame".to_owned()));
    let unknown = Game::Offer("nothing".to_owned());
    let refused = connect::session(&options(&address, unknown, 0, &dir, 1), &mut lines);
    assert_eq!(refused, Err("refused: NoSuchOffer".to_owned()));
    let rules = Game::Upload {
        map: repo().join(DUEL),
        rules: "other".to_owned(),
    };
    let refused = connect::session(&options(&address, rules, 0, &dir, 1), &mut lines);
    assert_eq!(refused, Err("refused: NoSuchRules".to_owned()));
    let joined = connect::session(&options(&address, Game::Join(1), 0, &dir, 1), &mut lines);
    let (created, _) = creator.join().unwrap();
    let (created, joined) = (created.unwrap(), joined.unwrap());
    assert_eq!(
        (created.player, created.turns, created.day),
        (PlayerId::new(1), 1, 2)
    );
    assert_eq!(
        (joined.player, joined.turns, joined.day),
        (PlayerId::new(0), 1, 2)
    );
}

#[test]
fn a_seat_s_calls_go_over_the_wire_its_query_answered_its_rejection_told() {
    let (address, shared) = host();
    let dir = scratch("calls");
    let ask = Ask::Offer(OFFER.to_owned());
    let dial = |ask: &Ask, player| {
        let dial = Dial {
            address: &address,
            ask,
            player,
            computers: &[],
            token: None,
            name: "tester",
            pins: &dir.join("pins.txt"),
        };
        Remote::join(&dial, &mut Vec::new()).unwrap()
    };
    let red = dial(&ask, 0);
    hosts(&shared, 1);
    let blue = dial(&Ask::Join(1), 1);
    assert_eq!(
        (red.game(), red.player(), blue.player()),
        (1, PlayerId::new(0), PlayerId::new(1))
    );
    assert_eq!(red.manifest().packs[0].id, "base");
    // Blue's command out of its turn: rejected, the rejection told after its snapshot.
    let mut blue = blue;
    let mut told = Vec::new();
    let played = blue.play(PlayerId::new(1), None, GameCommand::EndTurn {}, &mut told);
    assert!(matches!(played, Ok(Err(_))), "{played:?}");
    assert!(
        matches!(told.first(), Some(Told::Frame(p, ServerMessage::GameSnapshot { .. }, _)) if p.raw() == 1)
    );
    assert!(matches!(
        told.last(),
        Some(Told::Frame(_, ServerMessage::GameRejected { .. }, _))
    ));
    // Not this seat's player; a battle seat's number (E24 M8 T4b: sent in the seat's sequence,
    // its answer the battle seat's number again); Auto Combat; no deadline, no held artifact.
    let other = blue.play(PlayerId::new(0), None, GameCommand::EndTurn {}, &mut told);
    assert_eq!(other, Err("player 0 is not this seat's".to_owned()));
    let numbered = blue.play(
        PlayerId::new(1),
        Some(1),
        GameCommand::EndTurn {},
        &mut told,
    );
    assert!(matches!(numbered, Ok(Err(_))), "{numbered:?}");
    let Some(Told::Frame(_, ServerMessage::GameRejected { seq, .. }, _)) = told.last() else {
        panic!("{told:?}")
    };
    assert_eq!(
        (*seq, blue.seat_number(*seq), blue.seat_number(1)),
        (2, 1, 1)
    );
    let turn = Auto::Turn {
        cast: false,
        may_ask: true,
    };
    // Auto Combat over the wire (E24 M8 T6c): a server without a computer refuses it, the
    // refusal taking the seat's next number, the battle seat's own kept for it.
    assert_eq!(
        blue.auto(PlayerId::new(1), Some(1), turn, &mut told),
        Ok(AutoPlayed::Refused(GameReject::NotHost {}))
    );
    assert_eq!((blue.seq.get(), blue.seat_number(3)), (3, 1));
    assert!(blue.auto(PlayerId::new(0), None, turn, &mut told).is_err());
    assert_eq!(blue.deadline(), None);
    assert!(blue.elapse(0, &mut told).is_ok());
    // Red's seat: its turn runs; its hero's moves answered over the wire, nothing for Blue's.
    let mut online = red.seated();
    while online.turn() != Some(PlayerId::new(0)) {
        online.host().wait(SILENCE).unwrap();
        online.listen().unwrap();
    }
    let view = online
        .seat(PlayerId::new(0))
        .and_then(|s| s.view.clone())
        .unwrap();
    let hero = view.hero_list[0];
    let moves = online.query(PlayerId::new(0), GameQuery::Moves { hero });
    assert!(matches!(moves, Some(GameAnswer::Moves { hero: h, moves: Some(_) }) if h == hero));
    assert_eq!(
        online.query(PlayerId::new(1), GameQuery::Moves { hero }),
        None
    );
    // No battle of Red's: no targets.
    let targets = online.query(PlayerId::new(0), GameQuery::BattleTargets);
    let none = GameAnswer::BattleTargets {
        spells: Vec::new(),
        creature: Vec::new(),
    };
    assert_eq!(targets, Some(none));
    // Its End Turn: accepted once its events came; Blue's turn then.
    let ended = online
        .play(PlayerId::new(0), GameCommand::EndTurn {})
        .unwrap();
    assert_eq!(ended, None);
    let started = blue_turn(&mut blue);
    assert!(started, "Blue's turn starts after Red's End Turn");
}

#[test]
fn a_game_whose_other_colour_is_the_computer_s_starts_with_its_creator_alone() {
    // E24 M8 T4b (v132): Blue named the computer's at the creation: no seat of anyone's, so the
    // creator's join starts the game; Blue's turns pass (the host's session ends them here).
    let (address, _shared) = host();
    let dir = scratch("computer");
    let mut created = options(&address, Game::Offer(OFFER.to_owned()), 0, &dir, 2);
    created.computers = vec![1];
    let mut lines = Vec::new();
    let done = connect::session(&created, &mut lines).unwrap();
    assert_eq!((done.turns, done.day, done.played), (2, 3, None));
    let mut lines = Vec::new();
    let blue = connect::session(&options(&address, Game::Join(1), 1, &dir, 2), &mut lines);
    assert_eq!(blue, Err("refused: HandedOver".to_owned()));
}

#[test]
fn two_humans_fight_their_battle_over_the_wire_each_by_its_script() {
    // E24 M8 T4b: Red's hero attacks Blue's (`AMBUSH`), each client playing its own lines of one
    // script: Red's walk begins the battle; Blue's line waits for it and for its Archangels' turn,
    // Red's for its Peasants'; Red retreats. Each battle command numbered by its connection, its
    // answer found by the battle seat; then each End Turn in its turn, the plain player after.
    use crate::hot_seat::tests::hero;
    use crate::play::tests::{AMBUSH, MapFile};
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::new("connect-ambush", AMBUSH);
    let game = crate::play::begin(&file.0, None, (4, crate::hot_seat::UNLIMITED), &rules).unwrap();
    let hot = crate::hot_seat::HotSeat::start(&game, &rules).unwrap();
    let (red, at) = hero(&hot, PlayerId::new(0));
    drop(hot);
    let (address, shared) = host();
    let dir = scratch("battle");
    let script = dir.join("ambush.txt");
    let text = format!(
        "0 to {red} {},{},{}\n1 battle defend\n0 battle retreat\n0 end-turn\n1 end-turn\n",
        at.x + 1,
        at.y,
        at.level
    );
    std::fs::write(&script, text).unwrap();
    let upload = Game::Upload {
        map: file.0.clone(),
        rules: RULES.to_owned(),
    };
    let mut created = options(&address, upload, 0, &dir, 1);
    created.script = Some(script.clone());
    let creator = spawned(created);
    hosts(&shared, 1);
    let mut joined = options(&address, Game::Join(1), 1, &dir, 1);
    joined.script = Some(script);
    let mut blue_lines = Vec::new();
    let blue = connect::session(&joined, &mut blue_lines);
    let (red, red_lines) = creator.join().unwrap();
    let (red, blue) = (red.unwrap(), blue.unwrap());
    let (red_record, blue_record) = (red.record.clone(), blue.record.clone());
    let (red, blue) = (red.played.unwrap(), blue.played.unwrap());
    // Over the wire a battle's end names no turn (what came by then is the network's pace).
    let ends = "the battle ends: the attacker retreats";
    assert_eq!(
        red.lines[1..3],
        [
            "line 1 (colour 0): accepted; a battle begins",
            "line 3 (colour 0): battle: accepted",
        ],
        "{red_lines:?}"
    );
    assert_eq!(red.lines[3], ends, "{red_lines:?}");
    assert_eq!(
        red.lines[4..],
        [
            "line 4 (colour 0): End Turn; no human's turn runs",
            "3 lines: 3 commands accepted, 0 refused, 1 battles; day 1",
        ]
    );
    assert_eq!(blue.lines[1], "line 2 (colour 1): battle: accepted");
    assert_eq!(blue.lines[2], ends, "{blue_lines:?}");
    assert_eq!(
        blue.lines[3..],
        [
            "line 5 (colour 1): End Turn; no human's turn runs",
            // The day's last player: its End Turn's events begin day 2.
            "2 lines: 2 commands accepted, 0 refused, 1 battles; day 2",
        ]
    );
    // Then each played on as the plain player to the day limit.
    for lines in [&red_lines, &blue_lines] {
        assert_eq!(lines[lines.len() - 2], "day 2: past the day limit 1");
    }
    // E24 M8 T4c: the scripts' walks asked moves and the battle seats their targets, which take
    // no number: each seat's record, its battle's commands among them, is `h3-server record`'s.
    let records = recorded(&shared, 1);
    assert_eq!(
        (red_record.as_str(), blue_record.as_str()),
        (&*records[0], &*records[1])
    );
}

#[test]
fn a_battle_without_its_lines_is_fought_by_each_side_s_plain_player() {
    // E24 M8 T4b: Red's script walks into Blue's hero, twenty Archers a side, and has no battle
    // line: before its End Turn Red's plain player fights its side; Blue, without a script, fights
    // its own as the plain player, then ends its turn.
    use crate::hot_seat::tests::hero;
    use crate::play::tests::MapFile;
    let archers = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [3, 3], map_army = [[2, 20]] }, { at = [30, 5] }, \
        { at = [4, 3], owner = 1, map_army = [[2, 20]] }, { at = [32, 32], owner = 1 }]\n\
        view = [0, 0, 0]\n";
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::new("connect-plain", archers);
    let game = crate::play::begin(&file.0, None, (4, crate::hot_seat::UNLIMITED), &rules).unwrap();
    let hot = crate::hot_seat::HotSeat::start(&game, &rules).unwrap();
    let (red, at) = hero(&hot, PlayerId::new(0));
    drop(hot);
    let (address, shared) = host();
    let dir = scratch("plain");
    let script = dir.join("walk.txt");
    let walk = format!(
        "0 to {red} {},{},{}\n0 end-turn\n",
        at.x + 1,
        at.y,
        at.level
    );
    std::fs::write(&script, walk).unwrap();
    let upload = Game::Upload {
        map: file.0.clone(),
        rules: RULES.to_owned(),
    };
    let mut created = options(&address, upload, 0, &dir, 1);
    created.script = Some(script);
    let creator = spawned(created);
    hosts(&shared, 1);
    let mut blue_lines = Vec::new();
    let blue = connect::session(
        &options(&address, Game::Join(1), 1, &dir, 1),
        &mut blue_lines,
    );
    let (red, red_lines) = creator.join().unwrap();
    let (red, blue) = (red.unwrap(), blue.unwrap());
    let plain = |lines: &[String], colour: u8| {
        let mine = format!("plain (colour {colour}): battle: accepted");
        lines.iter().filter(|l| **l == mine).count()
    };
    assert!(plain(&red_lines, 0) > 0, "{red_lines:?}");
    assert!(plain(&blue_lines, 1) > 0, "{blue_lines:?}");
    for lines in [&red_lines, &blue_lines] {
        let ends = lines.iter().filter(|l| l.starts_with("the battle ends: "));
        assert_eq!(ends.count(), 1, "{lines:?}");
        assert_eq!(lines[lines.len() - 2], "day 2: past the day limit 1");
        assert!(
            lines
                .last()
                .unwrap()
                .starts_with("the seat's record: the server's, messages 1 ")
        );
    }
    let red = red.played.unwrap();
    assert_eq!((red.battles, red.refused), (1, 0));
    assert_eq!((blue.played, blue.turns), (None, 1));
}

#[test]
fn a_seat_dropped_re_joins_by_its_token_and_keeps_its_record_whole() {
    // E24 M8 T4c: Blue drops its connection once its view shows day 2 and re-takes its seat by
    // its token at once: what it missed comes from its record, the fresh snapshot folded; both
    // play on to the day limit, and each seat's record is the server's, byte for byte.
    let (address, shared) = host();
    let dir = scratch("drop");
    let upload = Game::Upload {
        map: repo().join(DUEL),
        rules: RULES.to_owned(),
    };
    let creator = spawned(options(&address, upload, 0, &dir, 3));
    hosts(&shared, 1);
    let mut joined = options(&address, Game::Join(1), 1, &dir, 3);
    joined.drop = Some(2);
    joined.record = Some(dir.join("blue.jsonl"));
    let mut lines = Vec::new();
    let blue = connect::session(&joined, &mut lines);
    let (red, red_lines) = creator.join().unwrap();
    let (red, blue) = (red.unwrap(), blue.unwrap());
    for done in [&red, &blue] {
        assert_eq!((done.turns, done.day), (3, 4), "{red_lines:?} {lines:?}");
    }
    let at = lines
        .iter()
        .position(|l| l == "day 2: dropped the connection");
    let at = at.unwrap_or_else(|| panic!("{lines:?}"));
    assert_eq!(lines[at + 1], "welcomed by loopback host");
    assert_eq!(lines[at + 2], "the game's turns: unlimited");
    assert_eq!(lines[at + 3], "joined game 1 as player 1");
    assert!(
        lines[at + 4].starts_with("re-joined after message "),
        "{lines:?}"
    );
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("the seat's record: the server's, messages 1 ")
    );
    // The whole records: the server's, and the file written.
    let server = |p: u8| lock(&shared).games[&1].record(PlayerId::new(p)).unwrap();
    assert_eq!(
        (red.record.clone(), blue.record.clone()),
        (server(0), server(1))
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("blue.jsonl")).unwrap(),
        blue.record
    );
    // Red never dropped: its record is `h3-server record`'s too; Blue's holds its re-join's
    // snapshot besides, which no replay has.
    let records = recorded(&shared, 1);
    assert_eq!(red.record, records[0]);
    let snapshots = |r: &str| r.matches("\"GameSnapshot\"").count();
    assert_eq!(snapshots(&blue.record), snapshots(&records[1]) + 1);
}

#[test]
fn a_fresh_client_re_takes_a_seat_whose_record_was_cut_from_its_snapshot() {
    // E24 M8 T4c: the server's records bounded (a fresh snapshot past half the bound); Blue's
    // first client ends at its day limit, a second one re-takes the seat by its token, keeping
    // nothing: it folds the record from its first snapshot, past the gap, and plays on.
    let (address, shared) = host();
    lock(&shared).record_bytes = 4 << 10;
    let dir = scratch("cut");
    let upload = Game::Upload {
        map: repo().join(DUEL),
        rules: RULES.to_owned(),
    };
    let creator = spawned(options(&address, upload, 0, &dir, 3));
    hosts(&shared, 1);
    let mut lines = Vec::new();
    let first = connect::session(&options(&address, Game::Join(1), 1, &dir, 1), &mut lines);
    assert_eq!(first.unwrap().day, 2, "{lines:?}");
    let mut again = options(&address, Game::Join(1), 1, &dir, 3);
    again.token = Some("token-1-1".to_owned());
    let mut lines = Vec::new();
    let second = connect::session(&again, &mut lines);
    let (red, red_lines) = creator.join().unwrap();
    let (red, second) = (red.unwrap(), second.unwrap());
    assert_eq!((red.day, second.day), (4, 4), "{red_lines:?} {lines:?}");
    assert_eq!(lines[2], "joined game 1 as player 1", "{lines:?}");
    // Its record begins at the snapshot the server's was cut to.
    let (header, messages) = h3_protocol::record::read_game(&second.record).unwrap();
    assert!(header.first > 1, "{lines:?}");
    assert!(matches!(messages[0], ServerMessage::GameSnapshot { n, .. } if n == header.first));
    for lines in [&red_lines, &lines] {
        assert!(
            lines
                .last()
                .unwrap()
                .starts_with("the seat's record: the server's, messages ")
        );
    }
}

#[test]
fn a_seat_reads_its_game_s_clock_from_the_lobby() {
    // E24 M8 T5c1 (design-m8 §8.31): a timed host's offer and game listed with their minute, the
    // creator's and the joiner's alike; Red's turn's timer told at its start, standing there.
    let (online, blue) = timed_pair("clock", Some(60_000));
    let red = online.host();
    assert_eq!(
        (red.turn_ms(), blue.turn_ms()),
        (Some(60_000), Some(60_000))
    );
    assert_eq!(red.clock().map(|c| c.battle_ms), Some(None));
    let seat = online.seat(PlayerId::new(0)).unwrap();
    let turn = seat.clock.and_then(|c| c.turn);
    assert_eq!(turn.map(|t| (t.left_ms, t.running)), Some((60_000, true)));
    // An unlimited host's.
    let (online, _) = seated_pair("unlimited");
    assert_eq!(online.host().turn_ms(), None);
    assert!(online.host().clock().is_some());
}

#[test]
fn the_ask_s_clock_is_the_rules_the_offer_s_or_the_game_s() {
    let clock = |turn: u32| OfferClock {
        turn_ms: Some(turn),
        level_up_ms: None,
        battle_ms: None,
        increment_ms: 0,
    };
    let ServerMessage::Games {
        mut maps,
        mut host_rules,
        mut map_games,
        ..
    } = games(&lock(&host().1), 1)
    else {
        unreachable!()
    };
    maps[0].clock = clock(60_000);
    host_rules[0].clock = clock(120_000);
    map_games.push(MapGameInfo {
        game: 3,
        offer: OFFER.to_owned(),
        clock: clock(240_000),
        phase: Phase::Running,
        open: Vec::new(),
        seated: Vec::new(),
        spectators: false,
        setup: None,
    });
    let turn = |ask: &Ask| listed(ask, &maps, &host_rules, &map_games).and_then(|c| c.turn_ms);
    let upload = Ask::Upload {
        map: Vec::new(),
        rules: RULES.to_owned(),
    };
    assert_eq!(turn(&upload), Some(120_000));
    assert_eq!(turn(&Ask::Offer(OFFER.to_owned())), Some(60_000));
    assert_eq!(turn(&Ask::Join(3)), Some(240_000));
    assert_eq!(listed(&Ask::Join(4), &maps, &host_rules, &map_games), None);
    assert_eq!(turns(None), "not listed");
    assert_eq!(turns(Some(clock(60_000))), "60000 ms each");
}

/// Whether Blue's frames tell its turn's start.
pub(crate) fn blue_turn(blue: &mut Remote) -> bool {
    let mut told = Vec::new();
    for _ in 0..200 {
        blue.wait(SILENCE).unwrap();
        blue.settle(&mut told).unwrap();
        let started = told.iter().any(|t| match t {
            Told::Frame(_, ServerMessage::GameEvents { events, .. }, _) => events
                .iter()
                .any(|e| matches!(e, GameEvent::TurnStarted { player: 1 })),
            _ => false,
        });
        if started {
            return true;
        }
    }
    false
}

/// Red's seat of an offer's game on a loopback host, in its first turn, and Blue's connection
/// (E24 M8 T5a: play's tests take them too); the pins in the scratch directory `name`.
pub(crate) fn seated_pair(name: &str) -> (Online, Remote) {
    timed_pair(name, None)
}

/// [`seated_pair`]'s with turns of `turn_ms` (E24 M8 T5c1; none unlimited): the host's clock is
/// never read, so each turn's timer stands at its start.
pub(crate) fn timed_pair(name: &str, turn_ms: Option<u64>) -> (Online, Remote) {
    let (online, blue, _) = hosted_pair(name, turn_ms);
    (online, blue)
}

/// [`timed_pair`]'s with what the host's connections share (E24 M8 T5c's check).
fn hosted_pair(name: &str, turn_ms: Option<u64>) -> (Online, Remote, Arc<Mutex<Shared>>) {
    let clock = Clock {
        turn_ms,
        ..Clock::UNLIMITED
    };
    paired(name, (clock, false, false), &Ask::Offer(OFFER.to_owned()))
}

/// [`timed_pair`]'s of a minute's turns whose time waits for its player's word, 15 s at most (E24
/// M8 T10), with its host.
pub(crate) fn waiting_pair(name: &str) -> (Online, Remote, Loopback) {
    let clock = Clock {
        turn_ms: Some(60_000),
        begin_ms: Some(Clock::BEGIN_MS),
        ..Clock::UNLIMITED
    };
    let ask = Ask::Offer(OFFER.to_owned());
    let (online, blue, shared) = paired(name, (clock, false, false), &ask);
    (online, blue, Loopback(shared))
}

/// [`timed_pair`]'s of a game of the map file `map` Red uploads (E24 M8 T6a: Red's battle
/// against a map's monsters), with its host.
pub(crate) fn uploaded_pair(
    name: &str,
    map: &Path,
    turn_ms: Option<u64>,
) -> (Online, Remote, Loopback) {
    let clock = Clock {
        turn_ms,
        ..Clock::UNLIMITED
    };
    uploaded_clocked(name, map, clock)
}

/// [`uploaded_pair`]'s with the host's whole `clock` (E24 M8 T6b3: a level-up's time).
pub(crate) fn uploaded_clocked(name: &str, map: &Path, clock: Clock) -> (Online, Remote, Loopback) {
    uploaded_with(name, map, (clock, false))
}

/// [`uploaded_pair`]'s, untimed, its computer asking Auto Combat's question of a human's side
/// (E24 M8 T6c, [`Asker`]).
pub(crate) fn uploaded_asking(name: &str, map: &Path) -> (Online, Remote, Loopback) {
    uploaded_with(name, map, (Clock::UNLIMITED, true))
}

/// [`uploaded_clocked`]'s, its computer [`Asker`] where `asking`.
fn uploaded_with(
    name: &str,
    map: &Path,
    (clock, asking): (Clock, bool),
) -> (Online, Remote, Loopback) {
    let ask = Ask::Upload {
        map: std::fs::read(map).unwrap(),
        rules: RULES.to_owned(),
    };
    let (online, blue, shared) = paired(name, (clock, true, asking), &ask);
    (online, blue, Loopback(shared))
}

/// The seats of three humans in a game of the map file `map` Red uploads (E24 M8 T8b), untimed,
/// in Red's first turn: Red's told it, the other two's as they joined.
pub(crate) fn uploaded_three(name: &str, map: &Path) -> (Online, [Remote; 2], Loopback) {
    uploaded_three_clocked(name, map, Clock::UNLIMITED)
}

/// [`uploaded_three`]'s with the host's `clock`.
pub(crate) fn uploaded_three_clocked(
    name: &str,
    map: &Path,
    clock: Clock,
) -> (Online, [Remote; 2], Loopback) {
    let (address, shared) = host();
    lock(&shared).computer = true;
    lock(&shared).clock = clock;
    let pins = scratch(name).join("pins.txt");
    let upload = Ask::Upload {
        map: std::fs::read(map).unwrap(),
        rules: RULES.to_owned(),
    };
    let dial = |ask: &Ask, player| {
        let dial = Dial {
            address: &address,
            ask,
            player,
            computers: &[],
            token: None,
            name: "tester",
            pins: &pins,
        };
        Remote::join(&dial, &mut Vec::new()).unwrap()
    };
    let red = dial(&upload, 0);
    hosts(&shared, 1);
    let others = [1, 2].map(|player| dial(&Ask::Join(1), player));
    let mut online = red.seated();
    while online.turn() != Some(PlayerId::new(0)) {
        online.host().wait(SILENCE).unwrap();
        online.listen().unwrap();
    }
    (online, others, Loopback(shared))
}

/// Red's seat of a game of the map file `map` Red uploads with Blue the computer's, in Red's first
/// turn, and its host (E24 M8 T6b1: the server's computer attacking Red's waiting seat): the
/// host's computer plays Blue's turns and decisions (`h3_game::computer::choose`, as the server's
/// whole game) and the battles' unowned sides; the turns untimed.
pub(crate) fn uploaded_alone(name: &str, map: &Path) -> (Online, Loopback) {
    uploaded_alone_clocked(name, map, Clock::UNLIMITED)
}

/// [`uploaded_alone`]'s with the host's `clock` (E24 M8 T6b3: a level-up's time).
pub(crate) fn uploaded_alone_clocked(name: &str, map: &Path, clock: Clock) -> (Online, Loopback) {
    let ask = Ask::Upload {
        map: std::fs::read(map).unwrap(),
        rules: RULES.to_owned(),
    };
    let (address, shared) = host();
    lock(&shared).computer = true;
    lock(&shared).clock = clock;
    let pins = scratch(name).join("pins.txt");
    let dial = Dial {
        address: &address,
        ask: &ask,
        player: 0,
        computers: &[1],
        token: None,
        name: "tester",
        pins: &pins,
    };
    let mut online = Remote::join(&dial, &mut Vec::new()).unwrap().seated();
    while online.turn() != Some(PlayerId::new(0)) {
        online.host().wait(SILENCE).unwrap();
        online.listen().unwrap();
    }
    (online, Loopback(shared))
}

/// The loopback host of a test's pair (E24 M8 T6a).
pub(crate) struct Loopback(Arc<Mutex<Shared>>);

impl Loopback {
    /// The protocol's `Ping`s its connections heard so far (E24 M6 T8: the keep-alive under a
    /// hosted window).
    pub(crate) fn pings(&self) -> u32 {
        lock(&self.0).pings.values().sum()
    }

    /// `player`'s seat of game 1 re-taken by its token over a connection of its own that keeps
    /// nothing, in its turn (E24 M6 T8: a client begun again).
    pub(crate) fn retaken(&self, name: &str, player: u8) -> Online {
        let address = lock(&self.0).address.clone();
        let pins = scratch(name).join("pins.txt");
        let token = format!("token-1-{player}");
        let dial = Dial {
            address: &address,
            ask: &Ask::Join(1),
            player,
            computers: &[],
            token: Some(&token),
            name: "tester",
            pins: &pins,
        };
        let mut online = Remote::join(&dial, &mut Vec::new()).unwrap().seated();
        while online.turn() != Some(PlayerId::new(player)) {
            online.host().wait(SILENCE).unwrap();
            online.listen().unwrap();
        }
        online
    }

    /// Game `game`'s journal so far (E24 M8 T6c: whose commands the host played).
    pub(crate) fn journal(&self, game: u32) -> Vec<GameEntry> {
        let shared = lock(&self.0);
        shared
            .played
            .get(&game)
            .map(|p| p.2.clone())
            .unwrap_or_default()
    }

    /// Game `game`'s clock read at the host's `now` (ms), its frames sent to the seats'
    /// connections, its journal kept (E24 M8 T6a: the host reads no clock of its own; the first
    /// reading counts nothing).
    pub(crate) fn elapse(&self, game: u32, now: u64) {
        let mut shared = lock(&self.0);
        let mut sent = Vec::new();
        let mut out = Vec::new();
        if let Some(session) = shared.games.get_mut(&game) {
            session.elapse(now, &mut sent);
            session.route(sent, &mut out);
            session.tell_presence(&mut out);
            session.tell_held(&mut out);
            let entries: Vec<_> = session.drain_entries().collect();
            if let Some((_, _, journal)) = shared.played.get_mut(&game) {
                journal.extend(entries);
            }
        }
        routed(&shared, out);
    }
}

/// A pair of seats of the game `ask` creates, as [`hosted_pair`]'s, on the host's `clock`,
/// the host's computer playing its battles' unowned sides where `computer`.
fn paired(
    name: &str,
    (clock, computer, asking): (Clock, bool, bool),
    ask: &Ask,
) -> (Online, Remote, Arc<Mutex<Shared>>) {
    let (address, shared) = host();
    lock(&shared).clock = clock;
    lock(&shared).computer = computer;
    lock(&shared).asking = asking;
    paired_on(name, (address, shared), ask)
}

/// [`paired`]'s on the host `(address, shared)`, set as its test needs.
fn paired_on(
    name: &str,
    (address, shared): (String, Arc<Mutex<Shared>>),
    ask: &Ask,
) -> (Online, Remote, Arc<Mutex<Shared>>) {
    let dir = scratch(name);
    let pins = dir.join("pins.txt");
    let dial = |ask: &Ask, player| {
        let dial = Dial {
            address: &address,
            ask,
            player,
            computers: &[],
            token: None,
            name: "tester",
            pins: &pins,
        };
        Remote::join(&dial, &mut Vec::new()).unwrap()
    };
    let red = dial(ask, 0);
    hosts(&shared, 1);
    let blue = dial(&Ask::Join(1), 1);
    let mut online = red.seated();
    while online.turn() != Some(PlayerId::new(0)) {
        online.host().wait(SILENCE).unwrap();
        online.listen().unwrap();
    }
    (online, blue, shared)
}

/// `player`'s `query` asked of `online` without waiting until its answer comes (a few seconds at
/// most): the asks that found none, and the answer.
pub(crate) fn answered(
    online: &mut Online,
    player: PlayerId,
    query: GameQuery,
) -> (u32, Option<GameAnswer>) {
    for misses in 0..500 {
        if let Some(answer) = online.ask(player, query.clone()).unwrap() {
            return (misses, answer);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("no answer to {query:?}");
}

#[test]
fn a_seat_s_queries_go_without_waiting_and_their_answers_come_in_order() {
    let (mut online, _blue) = seated_pair("asked");
    let red = PlayerId::new(0);
    let view = online.seat(red).and_then(|s| s.view.clone()).unwrap();
    let hero = view.hero_list[0];
    let moves = || GameQuery::Moves { hero };
    let offer = || GameQuery::TownOffer { town: 0 };
    // Sent, not waited for: none yet; asked again, not sent again (its answer may be here already).
    assert_eq!(online.ask(red, moves()).unwrap(), None);
    assert_eq!(online.ask(red, offer()).unwrap(), None);
    let early = online.ask(red, moves()).unwrap();
    // A query waited for between them takes its own answer; theirs, read past it, kept in order.
    let waited = online.query(red, GameQuery::Moves { hero: hero + 1 });
    assert!(matches!(waited, Some(GameAnswer::Moves { hero: h, .. }) if h == hero + 1));
    let given = online.ask(red, offer()).unwrap();
    assert!(
        matches!(given, Some(Some(GameAnswer::TownOffer { town: 0, .. }))),
        "{given:?}"
    );
    let given = early.or_else(|| online.ask(red, moves()).unwrap());
    assert!(
        matches!(given, Some(Some(GameAnswer::Moves { hero: h, moves: Some(_) })) if h == hero),
        "{given:?}"
    );
    // Not this seat's player: refused.
    assert!(online.ask(PlayerId::new(1), moves()).is_err());
    // Asked again, then the seat's command: the answer telling the turn before it is dropped, a
    // new ask sent (out of its turn now: no moves).
    assert_eq!(online.ask(red, moves()).unwrap(), None);
    let ended = online.play(red, GameCommand::EndTurn {}).unwrap();
    assert_eq!(ended, None);
    let (misses, given) = answered(&mut online, red, moves());
    assert!(misses > 0, "a new ask after the command, sent");
    assert!(
        matches!(given, Some(GameAnswer::Moves { moves: None, .. })),
        "{given:?}"
    );
}

/// The lines `remote` heard, read on until one came (a few seconds at most).
fn hear(remote: &mut Remote) -> Vec<Heard> {
    let mut told = Vec::new();
    for _ in 0..200 {
        let heard = remote.heard();
        if !heard.is_empty() {
            return heard;
        }
        remote.wait(SILENCE).unwrap();
        remote.settle(&mut told).unwrap();
    }
    Vec::new()
}

#[test]
fn a_chat_line_goes_to_the_other_seat_and_a_whisper_to_its_player_alone() {
    // E24 M8 T5b2c4a (protocol v140): Red's line comes to Blue, Blue's whisper to Red; neither
    // hears its own, nor is a line told the seat as a frame.
    let (mut online, mut blue) = seated_pair("chat");
    let (red, other) = (PlayerId::new(0), PlayerId::new(1));
    online.host().say(None, "Well met.").unwrap();
    let line = |from, whisper, text: &str| Heard {
        from,
        whisper,
        text: text.to_owned(),
    };
    assert_eq!(hear(&mut blue), [line(red, false, "Well met.")]);
    blue.say(Some(red), "Ally?").unwrap();
    let mut heard = Vec::new();
    for _ in 0..200 {
        heard = online.host().heard();
        if !heard.is_empty() {
            break;
        }
        online.host().wait(SILENCE).unwrap();
        online.listen().unwrap();
    }
    assert_eq!(heard, [line(other, true, "Ally?")]);
    // No line, a whisper to its own player: refused here, nothing sent.
    let long = "x".repeat(127);
    for text in ["", long.as_str(), "a\nb"] {
        assert!(blue.say(None, text).is_err(), "{text:?}");
    }
    assert_eq!(
        blue.say(Some(other), "me"),
        Err("a whisper to the seat's own player".to_owned())
    );
    assert_eq!(
        (blue.heard(), online.host().heard()),
        (Vec::new(), Vec::new())
    );
}

#[test]
fn a_headless_seat_s_report_tells_the_lines_it_heard() {
    // E24 M8 T5c3: what a headless seat heard of a window's chat, the runner's expectation; Red's
    // line read by Blue's connection, then a whisper, a line each in the order heard.
    let (online, mut blue) = seated_pair("heard");
    online.host().say(None, "hello").unwrap();
    let mut heard = hear(&mut blue);
    heard.push(Heard {
        from: PlayerId::new(2),
        whisper: true,
        text: "Ally?".to_owned(),
    });
    let mut lines = vec!["day 1: ended its turn".to_owned()];
    connect::tell_heard(heard, &mut lines);
    assert_eq!(
        lines,
        [
            "day 1: ended its turn",
            "heard from player 0: hello",
            "whispered by player 2: Ally?"
        ]
    );
}

#[test]
fn the_chat_s_ping_comes_back_as_the_server_s_round_trip() {
    // E24 M8 T5b2c4b (MCL-Q106 (b)): the connection's own Ping, its Pong read by a later call;
    // through play's hosting (`Hosting::ping`, `Hosting::heard`) as the window asks it.
    let (mut online, mut blue) = seated_pair("ping");
    assert_eq!(
        crate::play::Hosting::heard(&mut online),
        (Vec::new(), Vec::new())
    );
    crate::play::Hosting::ping(&mut online).unwrap();
    let mut pinged = Vec::new();
    for _ in 0..200 {
        let (lines, pings) = crate::play::Hosting::heard(&mut online);
        assert!(lines.is_empty());
        pinged = pings;
        if !pinged.is_empty() {
            break;
        }
        online.host().wait(SILENCE).unwrap();
        online.listen().unwrap();
    }
    assert_eq!(pinged.len(), 1);
    assert!(pinged[0] < 30_000);
    // A line through play's hosting reaches the other seat.
    crate::play::Hosting::say(&mut online, None, "Well met.").unwrap();
    assert_eq!(
        hear(&mut blue),
        [Heard {
            from: PlayerId::new(0),
            whisper: false,
            text: "Well met.".to_owned()
        }]
    );
    // A pong of another nonce is not the chat's.
    assert!(blue.pinged().is_empty());
}

#[test]
fn a_quiet_seat_keeps_its_connection_alive() {
    // E24 M8 T5c's check (design-m8 §8.33): a seat that sent nothing for its interval sends the
    // protocol's Ping at its next drain (a window's pass, a headless listen), then nothing until
    // it was quiet that long again; the keep-alive's Pong is no round trip of the chat's. Without
    // it a human idle in a window was closed `IdleTimeout` by the server after 300 s.
    let (mut online, _blue, shared) = hosted_pair("keep-alive", None);
    let pings = |shared: &Mutex<Shared>| lock(shared).pings.values().sum::<u32>();
    // The pings heard come to `n` within a second.
    let heard = |shared: &Mutex<Shared>, n| {
        (0..200).any(|_| {
            std::thread::sleep(Duration::from_millis(5));
            pings(shared) == n
        })
    };
    online.listen().unwrap();
    assert_eq!(pings(&shared), 0, "the seat spoke a moment ago");
    // Quiet for its interval: one keep-alive, the next drain none.
    online.host().keep_alive_after(Duration::from_millis(30));
    std::thread::sleep(Duration::from_millis(40));
    online.listen().unwrap();
    online.host().keep_alive_after(Duration::from_secs(3600));
    online.listen().unwrap();
    assert!(heard(&shared, 1), "one keep-alive");
    // Its Pong read, by the drain above already or by one of these: no round trip of the chat's.
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(5));
        online.listen().unwrap();
    }
    assert_eq!(
        crate::play::Hosting::heard(&mut online).1,
        Vec::<u32>::new()
    );
    // Quiet again: another.
    online.host().keep_alive_after(Duration::from_millis(30));
    std::thread::sleep(Duration::from_millis(40));
    online.listen().unwrap();
    online.host().keep_alive_after(Duration::from_secs(3600));
    assert!(heard(&shared, 2), "a second keep-alive");
    // A message of the seat's own ends its quiet.
    crate::play::Hosting::say(&mut online, None, "here").unwrap();
    online.host().keep_alive_after(Duration::from_secs(1));
    online.listen().unwrap();
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(pings(&shared), 2, "the line was sent a moment ago");
}

#[test]
fn the_content_check_compiles_the_manifest_s_packs() {
    let rules = rules();
    let identity = MapIdentity {
        content_hash: WireU64(0),
        import_version: 0,
    };
    let game = manifest(&rules, identity);
    let packs = repo().join("packs");
    assert_eq!(content(&packs, &game), Content::Same);
    let mut other = game.clone();
    other.town_ruleset_hash = WireU64(1);
    assert_eq!(content(&packs, &other), Content::Different);
    let mut missing = game.clone();
    missing.packs[0].id = "nowhere".to_owned();
    assert_eq!(content(&packs, &missing), Content::Absent);
    let mut options = game;
    options.options = vec![
        GameOption {
            key: "option.base.nothing".to_owned(),
            value: OptionValue::Bool(true),
        },
        GameOption {
            key: "option.base.none".to_owned(),
            value: OptionValue::Choice("a".to_owned()),
        },
        GameOption {
            key: "option.base.no".to_owned(),
            value: OptionValue::Int(1),
        },
    ];
    // Unknown options do not compile: not the game's content here.
    assert_eq!(content(&packs, &options), Content::Absent);
}

#[test]
fn the_plain_player_answers_its_decision_first_then_ends_its_turn() {
    let mut seat = Seat::new(PlayerId::new(0), 0, true, None);
    assert_eq!(connect::plain(&seat), None);
    seat.legal = Some(vec![GameCommand::EndTurn {}]);
    assert_eq!(connect::plain(&seat), Some(GameCommand::EndTurn {}));
    let answer = GameCommand::Answer {
        answer: Answer::Chest {
            choice: ChestChoice::Gold,
        },
    };
    seat.legal = Some(vec![GameCommand::EndTurn {}, answer.clone()]);
    assert_eq!(connect::plain(&seat), Some(answer));
}

#[test]
fn the_options_parse_one_game_and_a_player() {
    let args = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
    let parsed = Options::parse(&args(
        "ws://h:1 --upload m.h3m --rules r --player 2 --days 8",
    ));
    let parsed = parsed.unwrap();
    assert_eq!(
        parsed.game,
        Game::Upload {
            map: PathBuf::from("m.h3m"),
            rules: "r".to_owned()
        }
    );
    assert_eq!((parsed.player, parsed.days), (2, Some(8)));
    let parsed = Options::parse(&args("ws://h:1 --offer o --player 0 --token t --name n")).unwrap();
    assert_eq!(
        (parsed.game, parsed.token.as_deref(), parsed.name.as_str()),
        (Game::Offer("o".to_owned()), Some("t"), "n")
    );
    let parsed = Options::parse(&args("ws://h:1 --game 3 --player 1 --pins p --packs k")).unwrap();
    assert_eq!(
        (parsed.game, parsed.pins, parsed.packs),
        (Game::Join(3), PathBuf::from("p"), PathBuf::from("k"))
    );
    assert_eq!((parsed.computers, parsed.script), (vec![], None));
    // E24 M8 T4b: the computer's colours and a script.
    let line = "ws://h:1 --offer o --player 0 --computer 2 --computer 1 --script s.txt";
    let parsed = Options::parse(&args(line)).unwrap();
    assert_eq!(
        (parsed.computers, parsed.script),
        (vec![2, 1], Some(PathBuf::from("s.txt")))
    );
    // E24 M8 T4c: the drop's day and the record's file.
    let parsed = Options::parse(&args(
        "ws://h:1 --game 1 --player 1 --drop 4 --record r.jsonl",
    ));
    let parsed = parsed.unwrap();
    assert_eq!(
        (parsed.drop, parsed.record),
        (Some(4), Some(PathBuf::from("r.jsonl")))
    );
    // E24 M8 T8a: the day its connection is closed under it.
    let parsed = Options::parse(&args("ws://h:1 --game 1 --player 1 --lose 3"));
    assert_eq!(parsed.unwrap().lose, Some(3));
    // E24 M8 T5a: the window and its flags.
    let parsed = Options::parse(&args(
        "ws://h:1 --game 1 --player 1 --window --install i --map m --keys k --scale 2 --mute \
         --bugs original --measure 30 --drawn-cursor --record r",
    ));
    let window = parsed.unwrap().window.unwrap();
    assert_eq!(
        (
            window.folders.install,
            window.folders.map,
            window.folders.keys,
            window.folders.bugs
        ),
        (
            PathBuf::from("i"),
            PathBuf::from("m"),
            Some(PathBuf::from("k")),
            h3_render::Bugs::Original
        )
    );
    assert_eq!(
        (window.scale, window.mute, window.run, window.drawn_cursor),
        (Some(2), true, Some((30, false)), true)
    );
    let parsed = Options::parse(&args("ws://h:1 --game 1 --player 1 --window --check 5"));
    let window = parsed.unwrap().window.unwrap();
    assert_eq!((window.run, window.pressed), (Some((5, true)), false));
    // E24 M8 T6a: an unattended run's battles pressed, never outside one.
    let parsed = Options::parse(&args(
        "ws://h:1 --game 1 --player 1 --window --check 5 --pressed",
    ));
    assert!(parsed.unwrap().window.unwrap().pressed);
    let parsed = Options::parse(&args("ws://h:1 --game 1 --player 1 --window --pressed"));
    assert!(parsed.unwrap_err().contains("--pressed needs --check"));
    // A window's seat drops and re-takes its seat too (E24 M8 T5c2).
    let parsed = Options::parse(&args("ws://h:1 --game 1 --player 1 --window --drop 2"));
    let parsed = parsed.unwrap();
    assert_eq!((parsed.drop, parsed.window.is_some()), (Some(2), true));
    // E24 M8 T6c: the machine's Quick Combat on at a day (a window's or not).
    let parsed = Options::parse(&args(
        "ws://h:1 --game 1 --player 1 --window --quick-combat 2",
    ));
    let parsed = parsed.unwrap();
    assert_eq!(
        (parsed.quick_combat, parsed.window.is_some()),
        (Some(2), true)
    );
    let parsed = Options::parse(&args("ws://h:1 --game 1 --player 1")).unwrap();
    assert_eq!(parsed.window, None);
    // E24 M8 T8b: the seat's leaving, and its tokens' file, beside the pins by default.
    assert_eq!((parsed.resign, parsed.leave), (None, None));
    let pins = h3_battle_client::folder::file("pins.txt").unwrap();
    assert_eq!(parsed.seats, pins.with_file_name("seats.toml"));
    let line = "ws://h:1 --game 1 --player 1 --resign 3 --leave 4 --pins d/p.txt";
    let parsed = Options::parse(&args(line)).unwrap();
    assert_eq!((parsed.resign, parsed.leave), (Some(3), Some(4)));
    assert_eq!(parsed.seats, PathBuf::from("d/seats.toml"));
    let line = "ws://h:1 --game 1 --player 1 --seats s.toml";
    let parsed = Options::parse(&args(line)).unwrap();
    assert_eq!(parsed.seats, PathBuf::from("s.toml"));
    for bad in [
        "ws://h:1 --game 1 --player 1 --mute",
        "ws://h:1 --game 1 --player 1 --check 5",
        "ws://h:1 --game 1 --player 1 --window --days 8",
        "ws://h:1 --game 1 --player 1 --window --script s",
        "ws://h:1 --game 1 --player 1 --window --resign 2",
        "ws://h:1 --game 1 --player 1 --window --leave 2",
        "ws://h:1 --game 1 --player 1 --window --bugs none",
        "ws://h:1 --game 1 --player 1 --window --scale x",
    ] {
        assert!(Options::parse(&args(bad)).is_err(), "{bad}");
    }
    for bad in [
        "ws://h:1 --offer o --player 0 --drop",
        "ws://h:1 --offer o --player 0 --drop x",
        "ws://h:1 --player 0",
        "ws://h:1 --upload m --player 0",
        "ws://h:1 --offer o --game 1 --player 0",
        "ws://h:1 --offer o",
        "ws://h:1 --offer o --player 8",
        "ws://h:1 --offer o --player 0 --computer 8",
        "ws://h:1 --offer o --player 0 --script",
        "ws://h:1 --offer o --player 0 --days x",
        "ws://h:1 --offer o --player 0 --what",
        "ws://h:1 extra --offer o --player 0",
        "--offer o --player 0",
        "ws://h:1 --offer",
    ] {
        assert!(Options::parse(&args(bad)).is_err(), "{bad}");
    }
}
