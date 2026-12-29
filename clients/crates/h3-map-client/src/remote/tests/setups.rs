//! Games in setup on the loopback host (E24 M8 T7b3, `docs/epics/E24-design-m8.md` §8.45) and the
//! link's way through them: the server's own core (`h3_protocol::setup::Setup`) judges every
//! request, the lobby around it as `h3-server`'s (`registry::open_setup`, `net::begin_setup`,
//! `setup::Prepared`), Begin's game made of the setup's state as its `whole::begin` makes it. The
//! host counts a connection's messages as the server does ([`Setups::rate`]).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use h3_battle_client::maps;
use h3_content::{FactionId, HeroTypeId};
use h3_contracts::PlayerId;
use h3_game::{BonusChoice, FactionChoice, GameSetup, Handicap};
use h3_protocol::session::ConnId;
use h3_protocol::session::game::{
    Clock, CommandBounds, GameEntry, GameOptions, GameSession, Spectators,
};
use h3_protocol::setup::{Begun, Bounds, Setup, is_name, is_player_name};
use h3_protocol::upload;
use h3_protocol::wire::game::MapIdentity;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Refusal, ServerMessage, WireU64};

use super::saves::continued;
use super::{RULES, Shared, play, reply};
use crate::host::{TURN_MINUTES, map_pictures};
use crate::remote::Sent;
use crate::setup::{self, SetupBonus};

mod connect;
mod link;

/// The host's games in setup.
#[derive(Default)]
pub(super) struct Setups {
    games: BTreeMap<u32, Setup>,
    /// The setup each connection holds a slot of.
    held: BTreeMap<u64, u32>,
    /// The hosts' files on their way: the setup, the size and what came.
    files: BTreeMap<u64, (usize, Vec<u8>)>,
    /// The most games in setup, any number unless a test bounds them.
    pub most: Option<usize>,
    /// A connection's messages a second, unbounded unless a test asks; what each sent in its second.
    pub rate: Option<u32>,
    /// The games begun from one.
    begun: BTreeMap<u32, setup::BegunSetup>,
    counted: BTreeMap<u64, (Sent, u32)>,
    /// Said before the answer to each `SetupBegin`: a test's message under way.
    pub before_ready: Vec<ServerMessage>,
    /// The next `SetupBegin`'s upload ends without its file (`UploadExpired`).
    pub expires: bool,
    /// The saves the server keeps (E24 M8, design-m8 §8.63).
    pub saves: Vec<Kept>,
}

/// A save the stand-in keeps: its id and key, its own summary, the map's file its game began on and
/// the journal's lines its state is made of, which the loaded game goes on from.
#[derive(Clone)]
pub(super) struct Kept {
    pub id: String,
    pub key: String,
    pub summary: setup::MapSummary,
    pub file: Vec<u8>,
    pub lines: Vec<GameEntry>,
}

impl Setups {
    /// The games in setup open.
    pub(super) fn open(&self) -> usize {
        self.games.len()
    }

    /// The row of the setup the game `game` was.
    pub(super) fn begun(&self, game: u32) -> Option<setup::BegunSetup> {
        self.begun.get(&game).cloned()
    }

    /// The lobby's rows.
    pub(super) fn listed(&self) -> Vec<setup::SetupInfo> {
        self.games.values().map(Setup::info).collect()
    }
}

type Out = Vec<(u64, String, bool)>;

/// Connection `n`'s `message` if it is a setup's or the lobby's of one; given back else.
pub(super) fn lobby(
    shared: &mut Shared,
    n: u64,
    message: ClientMessage,
    out: &mut Out,
) -> Option<ClientMessage> {
    let refused = |reason| reply(n, &ServerMessage::Refused { reason });
    if let (Some(rate), false) = (
        shared.setups.rate,
        matches!(message, ClientMessage::MapPiece { .. }),
    ) {
        let counted = shared.setups.counted.entry(n);
        let (since, count) = counted.or_insert((Sent::now(), 0));
        if since.elapsed() >= Duration::from_secs(1) {
            (*since, *count) = (Sent::now(), 0);
        }
        *count += 1;
        if *count > rate {
            let reason = GoodbyeReason::RateLimited;
            let (to, frame, _) = reply(n, &ServerMessage::Goodbye { reason });
            out.push((to, frame, true));
            return None;
        }
    }
    let held = shared.setups.held.get(&n).copied();
    match message {
        ClientMessage::OpenSetup {
            seq,
            rules,
            name,
            player,
            load,
        } => {
            let open = shared.setups.open();
            let reason = if held.is_some() || shared.seated.contains_key(&n) {
                Some(Refusal::AlreadyJoined)
            } else if rules != RULES {
                Some(Refusal::NoSuchRules)
            } else if !is_name(&name) || !is_player_name(&player) {
                Some(Refusal::BadName)
            } else if shared.setups.most.is_some_and(|most| open >= most) {
                Some(Refusal::TooManyGames)
            } else {
                None
            };
            if let Some(reason) = reason {
                out.push(refused(reason));
                return None;
            }
            let game = u32::try_from(shared.games.len() + open).unwrap() + 1;
            let bounds = Bounds {
                list_entries: 512,
                durations: 11,
            };
            let setup = Setup::new((game, name, rules), (1, 10), bounds);
            let setup = if load { setup.loading() } else { setup };
            shared.setups.games.insert(game, setup);
            shared.setups.held.insert(n, game);
            out.push(reply(n, &ServerMessage::SetupOpened { seq, game }));
            heard(
                shared,
                (n, game),
                ClientMessage::JoinSetup { game, player },
                out,
            );
        }
        ClientMessage::JoinSetup { game, .. } => {
            if held.is_some() {
                out.push(refused(Refusal::AlreadyJoined));
            } else if shared.setups.games.contains_key(&game) {
                heard(shared, (n, game), message, out);
            } else {
                out.push(refused(Refusal::NoSuchGame));
            }
        }
        ClientMessage::SetupSelectSave {
            entry,
            ref save,
            ref key,
        } if held.is_some() => {
            let setup = shared.setups.games.get_mut(&held.unwrap()).unwrap();
            if let Err(reason) = setup.may_select_save(ConnId(n), entry) {
                out.push(refused(reason));
                return None;
            }
            let kept = shared.setups.saves.iter();
            let Some(kept) = { kept }.find(|kept| kept.id == *save && kept.key == *key) else {
                out.push(refused(Refusal::NoSuchSave));
                return None;
            };
            let raw = h3_map::read(&kept.file, &h3_map::Limits::default()).unwrap();
            let map = maps::entry(String::new(), &raw, shared.rules);
            let found = (kept.summary.clone(), setup::heroes(&map.heroes));
            let mut told = Vec::new();
            setup.select_save(entry, found, &mut told);
            out.extend(told.into_iter().map(|o| (o.to.0, o.frame, o.close)));
        }
        ClientMessage::SetupLoad {} if held.is_some() => {
            let game = held.unwrap();
            let setup = shared.setups.games.get_mut(&game).unwrap();
            let mut told = Vec::new();
            let begins = setup.load(ConnId(n), &mut told);
            out.extend(told.into_iter().map(|o| (o.to.0, o.frame, o.close)));
            if let Err(reason) = begins {
                out.push(refused(reason));
                return None;
            }
            let begun = shared.setups.games[&game].begun().unwrap();
            let kept = shared.setups.saves.iter();
            let kept = { kept }.find(|kept| kept.summary == begun.summary);
            // (A save of another version: a file that reads as no map.)
            let Kept { file, lines, .. } = kept.unwrap().clone();
            if begin(shared, game, (&file, lines), out).is_err() {
                resume(shared, game, Refusal::SaveUnreadable, out);
            }
        }
        ClientMessage::SetupBegin { seq, size } => {
            let Some(game) = held else {
                out.push(refused(Refusal::NoSuchGame));
                return None;
            };
            let setup = shared.setups.games.get_mut(&game).unwrap();
            let mut told = Vec::new();
            for message in shared.setups.before_ready.drain(..) {
                out.push(reply(n, &message));
            }
            match setup.begin(ConnId(n), Ok(()), &mut told) {
                Err(reason) => out.push(refused(reason)),
                Ok(()) => {
                    let size = usize::try_from(size).unwrap();
                    shared.setups.files.insert(n, (size, Vec::new()));
                    let piece = u32::try_from(upload::piece_bytes(4096)).unwrap();
                    out.push(reply(n, &ServerMessage::UploadReady { seq, piece }));
                    out.extend(told.into_iter().map(|o| (o.to.0, o.frame, o.close)));
                    if std::mem::take(&mut shared.setups.expires) {
                        shared.setups.files.remove(&n);
                        resume(shared, game, Refusal::UploadExpired, out);
                    }
                }
            }
        }
        ClientMessage::MapPiece { ref data, .. } => {
            let Some((size, file)) = shared.setups.files.get_mut(&n) else {
                return Some(message);
            };
            file.extend(upload::decode(data).unwrap());
            if file.len() >= *size {
                let (_, file) = shared.setups.files.remove(&n).unwrap();
                let game = held.unwrap();
                if let Err(reason) = begin(shared, game, (&file, Vec::new()), out) {
                    resume(shared, game, reason, out);
                }
            }
        }
        message => match held {
            // The connection's own and the lobby's.
            Some(game) if !matches!(message, ClientMessage::ListGames { .. }) => {
                heard(shared, (n, game), message, out);
            }
            _ => return Some(message),
        },
    }
    None
}

/// Connection `n`'s `message` heard by the setup `game`; what it leaves behind.
fn heard(shared: &mut Shared, (n, game): (u64, u32), message: ClientMessage, out: &mut Out) {
    let setup = shared.setups.games.get_mut(&game).unwrap();
    let mut told = Vec::new();
    setup.handle(ConnId(n), message, &mut told);
    if setup.holds(ConnId(n)) {
        shared.setups.held.insert(n, game);
    } else {
        shared.setups.held.remove(&n);
    }
    if setup.ended() {
        shared.setups.games.remove(&game);
    }
    out.extend(told.into_iter().map(|o| (o.to.0, o.frame, o.close)));
}

/// The setup `game` goes on, its host told why it does not begin.
fn resume(shared: &mut Shared, game: u32, reason: Refusal, out: &mut Out) {
    let mut told = Vec::new();
    let setup = shared.setups.games.get_mut(&game).unwrap();
    setup.resume(Some(reason), &mut told);
    out.extend(told.into_iter().map(|o| (o.to.0, o.frame, o.close)));
}

/// Connection `n` closed: its slot leaves.
pub(super) fn gone(shared: &mut Shared, n: u64) {
    shared.setups.files.remove(&n);
    let Some(game) = shared.setups.held.remove(&n) else {
        return;
    };
    let Some(setup) = shared.setups.games.get_mut(&game) else {
        return;
    };
    let mut told = Vec::new();
    setup.disconnected(ConnId(n), &mut told);
    if setup.ended() {
        shared.setups.games.remove(&game);
    }
    for o in told {
        if let Some((_, queue)) = shared.gates.get(&o.to.0) {
            let _ = queue.send((o.frame, o.close));
        }
    }
}

/// The setup `game` begun with its host's `file`, as the server's `setup::Prepared::begin` and
/// `whole::begin`: the map the guests saw, the choices over its import, each coloured slot seated,
/// the others told goodbye; a save's gone on from its `lines` ([`continued`]).
fn begin(
    shared: &mut Shared,
    game: u32,
    (file, lines): (&[u8], Vec<GameEntry>),
    out: &mut Out,
) -> Result<(), Refusal> {
    let begun = shared.setups.games[&game].begun()?;
    let rules = shared.rules;
    let raw = h3_map::read(file, &h3_map::Limits::default()).map_err(|_| Refusal::MapUnreadable)?;
    // (A save's summary is the server's own.)
    let shown = setup::summary(&maps::entry(String::new(), &raw, rules));
    if begun.summary.save.is_none() && shown != begun.summary {
        return Err(Refusal::OtherMap);
    }
    let mut setup = h3_map::import(&raw, rules).map_err(|_| Refusal::MapUnimportable)?;
    seat(&begun, &mut setup);
    let identity = MapIdentity {
        content_hash: WireU64(h3_sim::adventure::replay::map_content_hash(file)),
        import_version: h3_map::MAP_IMPORT_VERSION,
    };
    let minutes = TURN_MINUTES[usize::from(begun.duration)];
    let options = GameOptions {
        game,
        checkpoint_every: 0,
        record_bytes: shared.record_bytes,
        clock: Clock {
            turn_ms: (minutes != 0).then(|| u64::from(minutes) * 60_000),
            ..shared.clock
        },
        commands: CommandBounds::NONE,
        spectators: Spectators::NONE,
    };
    let manifest = h3_protocol::map::game::manifest(rules, identity);
    let token = |p: PlayerId| format!("token-{game}-{}", p.raw());
    let new = || {
        let session = GameSession::new(rules, &setup, 7, manifest.clone(), options, token);
        let named = |session: GameSession<'static>| {
            let named = session.named(shared.saves.names.clone(), shared.saves.on);
            let pictures = Arc::new(map_pictures(&raw).unwrap());
            named.pictured(pictures).unwrap()
        };
        session.map(named).map_err(|_| Refusal::MapCannotStart)
    };
    let mut session = new()?;
    let mut journal = Vec::new();
    if begun.summary.save.is_some() {
        let humans = (0_u8..).map(PlayerId::new).zip(&setup.players);
        let humans = humans.filter(|(_, p)| p.human).map(|(id, _)| id);
        let humans: Vec<PlayerId> = humans.collect();
        (session, journal) = continued(|| new().unwrap(), lines, &humans);
    }
    let row = shared.setups.games[&game].info();
    let row = setup::BegunSetup {
        name: row.name,
        host: row.host,
        slots: row.slots,
    };
    shared.setups.begun.insert(game, row);
    let colours: Vec<u8> = setup.players.iter().map(|p| p.colour).collect();
    shared.setups.games.remove(&game);
    shared.games.insert(game, session);
    (shared.played).insert(game, (file.to_vec(), setup, journal));
    for &(ConnId(n), colour) in &begun.seats {
        shared.setups.held.remove(&n);
        let player = colours.iter().position(|&c| Some(c) == colour);
        let Some(player) = player else {
            let reason = GoodbyeReason::NoColour;
            let (to, frame, _) = reply(n, &ServerMessage::Goodbye { reason });
            out.push((to, frame, true));
            continue;
        };
        shared.seated.insert(n, game);
        let player = u8::try_from(player).unwrap();
        let token = None;
        let join = ClientMessage::GameJoin {
            game,
            player,
            token,
        };
        play(shared, (n, game), join, out);
    }
    Ok(())
}

/// The choices of `begun` over the import `setup`.
fn seat(begun: &Begun, setup: &mut GameSetup) {
    setup.difficulty = begun.difficulty;
    for player in &mut setup.players {
        let record = begun.records[usize::from(player.colour)];
        player.human = (begun.seats.iter()).any(|&(_, colour)| colour == Some(player.colour));
        let town = record.town.map(usize::from).and_then(FactionId::from_index);
        if let Some(faction) = town {
            player.start.choice = Some(FactionChoice::Fixed(faction));
        }
        let hero = record.hero.filter(|_| player.human).map(usize::from);
        player.start.pick = hero.and_then(HeroTypeId::from_index);
        player.bonus = Some(match record.bonus {
            SetupBonus::Random => BonusChoice::Random,
            SetupBonus::Artifact => BonusChoice::Artifact,
            SetupBonus::Gold => BonusChoice::Gold,
            SetupBonus::Resource => BonusChoice::Resource,
        });
        player.handicap = match record.handicap {
            0 => Handicap::None,
            1 => Handicap::Mild,
            _ => Handicap::Severe,
        };
    }
}
