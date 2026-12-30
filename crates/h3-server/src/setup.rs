//! The games in setup (E24 M8 T7b1; `docs/epics/E24-design-m8.md` §8.42): the original's network
//! scenario screen held by the server. Each one runs on its own OS thread, as a game's (ADR-0018
//! point 3), around the pure core `h3_protocol::setup::Setup`: the connections bound to it pass
//! their messages over its inbox and hear its frames through their queues ([`Bound`]), and it tells
//! the lobby what it lists of it (`Registry::report_setup`). No game state: never journaled, never
//! ranked, no spectators.
//!
//! Its end: no slot left (the last one's `Leave` or dropped connection) or `[limits] setup_ms`
//! without Begin, and it leaves the lobby, the connections still bound told `Goodbye { Abandoned }`;
//! a drain or the server's stop, `Goodbye { Shutdown }` (a restart has none).
//!
//! **Begin** (T7b2b, §8.44): the host's request is judged by the core ([`ToGame::Begin`]), its map
//! uploaded by its connection's task and judged here ([`ToGame::File`]): refused, the setup goes
//! on; accepted, this thread turns into the whole game's ([`whole::Prepared::run`]) under the same
//! id and inbox, with its connections already bound: their queues, the messages each passed and
//! their accounts, kept in one [`Bound`]. A slot without a colour hears `Goodbye { NoColour }`.
//! While the file is judged the setup's other messages wait in the inbox.
//!
//! **The load mode** (E24 M8, the second look; §8.63): the host's selection is looked up among the
//! server's saves ([`Prepared::select`]), and its Load makes the loaded game on this thread
//! ([`Prepared::load`]: the save's lines re-run), which then becomes its as at a Begin; a save that
//! does not load leaves the setup as it was. The registry hears of which games its host's list holds
//! saves ([`Prepared::loads`]; the third look, §8.70), so that a game nobody is in and the lobby that
//! goes on from it are not listed side by side.
//!
//! *Provisional* (T7b1): a drain ends a game in setup as a waiting game (it would begin a game the
//! draining server takes no more); `setup_ms` counted from the thread's start.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use h3_protocol::codec;
use h3_protocol::session::{ConnId, Outbound};
use h3_protocol::setup::Setup;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Refusal, ServerMessage};
use tokio::sync::mpsc;
use tokio::time::Instant;

use crate::game::{Frame, Hosting, Outbox, ToGame, close_all, shut_down, turn_away};
use crate::registry::{self, Shared, lock};
use crate::upload::File;
use crate::whole;
use crate::whole::begin::Choices;
use crate::whole::loading;

/// The connections bound to a game in setup's thread (E24 M8 T7b1): what Begin hands the whole
/// game (T7b2b), its connections already bound; none for a game that starts otherwise.
#[derive(Debug, Default)]
pub(crate) struct Bound {
    /// Each connection's queue of frames from the game.
    pub outboxes: BTreeMap<ConnId, Outbox>,
    /// How many messages each connection passed the game (E16 M2 T5b: a refused join's frame
    /// names its number).
    pub passed: BTreeMap<ConnId, u64>,
    /// The account each connection is logged in as (E16 M3 T3), for the seats it takes at Begin.
    pub logins: BTreeMap<ConnId, String>,
}

impl Bound {
    /// The connection `conn` is gone: its queue, its count and its account.
    fn forget(&mut self, conn: ConnId) {
        self.outboxes.remove(&conn);
        self.passed.remove(&conn);
        self.logins.remove(&conn);
    }
}

/// A game in setup ready for its thread: its id, its core, and how long it may last without Begin.
#[derive(Debug)]
pub(crate) struct Prepared {
    game: u32,
    setup: Setup,
    lifetime: Duration,
    /// The save the host selected in the load mode (E24 M8, the second look): its id and key.
    save: Option<(String, String)>,
    /// The games whose saves its host opened with their keys (E24 M8, the third look).
    opened: BTreeSet<u32>,
}

/// A whole game a setup became, and each coloured slot's connection with its player.
type Seated = (whole::Prepared, Vec<(ConnId, u8)>);

impl Prepared {
    /// The game in setup `game` of `setup`, ending `setup_ms` milliseconds after its thread starts
    /// unless it begins.
    pub(crate) const fn new(game: u32, setup: Setup, setup_ms: u64) -> Self {
        Self {
            game,
            setup,
            lifetime: Duration::from_millis(setup_ms),
            save: None,
            opened: BTreeSet::new(),
        }
    }

    /// The setup's loop until it ends: one event at a time through the core, its frames queued
    /// after it ([`deliver`]); then the lobby hears what it lists, and a drain or a stop its full
    /// inbox missed is taken (M2 T5e's review). The whole game it became, if it began; `None`
    /// once it left the lobby.
    fn serve(
        &mut self,
        inbox: &mut mpsc::Receiver<ToGame>,
        registry: &Shared,
        bound: &mut Bound,
    ) -> Option<Seated> {
        let game = self.game;
        let timer = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build();
        let timer = match timer {
            Ok(timer) => timer,
            Err(e) => {
                say!("setup {game}: no timer ({e}): it ends");
                shut_down(game, (&BTreeMap::new(), false, None), registry, inbox);
                return None;
            }
        };
        let due = Instant::now() + self.lifetime;
        let mut reported = self.setup.info();
        loop {
            // The timer is made inside its runtime.
            let next = timer.block_on(async { tokio::time::timeout_at(due, inbox.recv()).await });
            let event = match next {
                Ok(Some(event)) => event,
                // Its senders gone: never while the registry lists it.
                Ok(None) => break,
                Err(_) => {
                    say!("setup {game}: not begun in time");
                    abandon(game, (&bound.outboxes, &[]), registry, inbox);
                    return None;
                }
            };
            let mut out = Vec::new();
            let mut left = None;
            match event {
                // Nothing changes for the setup until the connection's join.
                ToGame::Open { conn, to, login } => {
                    bound.outboxes.insert(conn, to);
                    if let Some(login) = login {
                        bound.logins.insert(conn, login);
                    }
                    continue;
                }
                ToGame::Message { conn, message } => {
                    let k = bound.passed.entry(conn).or_default();
                    *k += 1;
                    let k = *k;
                    match message {
                        ClientMessage::SetupSelectSave { entry, save, key } => {
                            let asked = (conn, entry);
                            if let Err(reason) = self.select(asked, (save, key), registry, &mut out)
                            {
                                out.push(refused(conn, reason));
                            }
                        }
                        ClientMessage::SetupLoad {} => match self.setup.load(conn, &mut out) {
                            Ok(()) => {
                                // Told before the game is made: the guests wait.
                                deliver(&mut self.setup, bound, std::mem::take(&mut out), None);
                                match self.load(registry) {
                                    Ok(seated) => {
                                        dismiss(bound, &seated.1);
                                        return Some(seated);
                                    }
                                    Err(reason) => self.setup.resume(Some(reason), &mut out),
                                }
                            }
                            Err(reason) => out.push(refused(conn, reason)),
                        },
                        message => {
                            let lists = matches!(message, ClientMessage::SetupMaps { .. });
                            self.setup.handle(conn, message, &mut out);
                            if lists {
                                self.loads(registry);
                            }
                        }
                    }
                    left = (!self.setup.holds(conn)).then_some((conn, k));
                }
                ToGame::Closed { conn } => {
                    bound.forget(conn);
                    self.setup.disconnected(conn, &mut out);
                }
                // A task that is gone hears nothing: its connection's `Closed` follows.
                ToGame::Begin { conn, file, asked } => {
                    let _ = asked.send(self.setup.begin(conn, file, &mut out));
                }
                // The host's that began it: one that left meanwhile ended its Begin.
                ToGame::File { conn, file } if self.setup.begins(conn) => {
                    match file.map(|file| self.begin(file, registry)) {
                        Some(Ok(seated)) => {
                            dismiss(bound, &seated.1);
                            return Some(seated);
                        }
                        Some(Err(reason)) => self.setup.resume(Some(reason), &mut out),
                        None => self.setup.resume(None, &mut out),
                    }
                }
                // Its clock is its own.
                ToGame::File { .. } | ToGame::Tick => {}
                ToGame::Drain | ToGame::Stop => {
                    shut_down(game, (&bound.outboxes, false, None), registry, inbox);
                    return None;
                }
            }
            let closed: Vec<ConnId> = out.iter().filter(|o| o.close).map(|o| o.to).collect();
            deliver(&mut self.setup, bound, out, left);
            if self.setup.ended() {
                say!("setup {game}: its last slot left");
                abandon(game, (&bound.outboxes, &closed), registry, inbox);
                return None;
            }
            let now = self.setup.info();
            let signal = {
                let mut registry = lock(registry);
                if now != reported {
                    registry.report_setup(game, now.clone());
                    reported = now;
                }
                registry.signal()
            };
            if signal.is_some() {
                shut_down(game, (&bound.outboxes, false, None), registry, inbox);
                return None;
            }
        }
        lock(registry).leave(game);
        None
    }

    /// The save `save`, its id and key, selected by connection `conn` for the list's entry `entry`
    /// (E24 M8, the second look; `SetupSelectSave`): looked up and told to every slot, or why not, the
    /// selection as it was.
    fn select(
        &mut self,
        (conn, entry): (ConnId, u32),
        save: (String, String),
        registry: &Shared,
        out: &mut Vec<Outbound>,
    ) -> Result<(), Refusal> {
        self.setup.may_select_save(conn, entry)?;
        let with = registry::restorer(registry);
        let (mark, path) = with.stores.saves.find(&save.0, &save.1)?;
        let heroes = loading::selectable(&with, (mark.game, &path));
        let heroes = heroes.map_err(loading::unreadable(self.game))?;
        self.setup.select_save(entry, (mark.summary, heroes), out);
        self.save = Some(save);
        if self.opened.insert(mark.game) {
            self.loads(registry);
        }
        Ok(())
    }

    /// The registry told of which games the lobby holds saves: those of its host's list this server
    /// keeps (what the list says of one its host alone was told: [`Saves::listed`]), and those
    /// selected with their keys, an automatic save among them whose list's entry is older than the
    /// save. So the list of games does not change with what the host looks through.
    ///
    /// [`Saves::listed`]: crate::saves::Saves::listed
    fn loads(&self, registry: &Shared) {
        let saves = lock(registry).saves();
        let mut games = saves.listed(&self.setup.saves());
        games.extend(&self.opened);
        lock(registry).loading(self.game, games);
    }

    /// The whole game that goes on from the selected save with the setup's slots (E24 M8, the second
    /// look; `registry::load_setup`), or why not, the setup going on.
    fn load(&self, registry: &Shared) -> Result<Seated, Refusal> {
        let begun = self.setup.begun()?;
        let (id, key) = self.save.as_ref().ok_or(Refusal::NoSelection)?;
        let saves = lock(registry).saves();
        let (mark, path) = saves.find(id, key)?;
        let info = self.setup.info();
        let of = (self.game, &info);
        let seated = registry::load_setup(registry, of, (&mark, &path), &begun)?;
        saves.loaded(id);
        say!("setup {} begun from save {id}", self.game);
        Ok(seated)
    }

    /// The whole game the setup becomes with its host's uploaded `file` (E24 M8 T7b2b), or why it
    /// does not begin: the conditions again, the file accepted as the map the guests saw with the
    /// setup's choices (`registry::begin_host_map`, within the upload's place), the lobby's entry
    /// turned (`registry::begin_setup`); each held colour its slot's, every other the computer's.
    fn begin(&self, file: File, registry: &Shared) -> Result<Seated, Refusal> {
        let begun = self.setup.begun()?;
        let slot = |colour: u8| begun.seats.iter().find(|&&(_, held)| held == Some(colour));
        let choices = Choices {
            humans: std::array::from_fn(|c| u8::try_from(c).is_ok_and(|c| slot(c).is_some())),
            summary: begun.summary.clone(),
            records: begun.records,
            difficulty: begun.difficulty,
            duration: begun.duration,
        };
        let map = registry::begin_host_map(registry, &begun.rules, (file.bytes, &choices));
        drop(file.place);
        let map = map.map_err(|refused| refused.refusal())?;
        // The map's players by index, each with its colour.
        let players = || (0..=u8::MAX).zip(map.offer.setup.players.iter().map(|p| p.colour));
        let computers: Vec<u8> = (players().filter(|&(_, colour)| slot(colour).is_none()))
            .map(|(player, _)| player)
            .collect();
        let seated = |&(conn, held): &(ConnId, Option<u8>)| {
            let (player, _) = players().find(|&(_, colour)| held == Some(colour))?;
            Some((conn, player))
        };
        let seats = begun.seats.iter().filter_map(seated).collect();
        let named = |(_, colour): (u8, u8)| begun.names.get(usize::from(colour)).cloned();
        let names = players().map(|player| named(player).unwrap_or_default());
        let names = names.collect();
        let game = registry::begin_setup(registry, self.game, (&map, &computers), names)?;
        say!("setup {} begun", self.game);
        Ok((game, seats))
    }
}

impl Hosting for Prepared {
    /// The game in setup's thread: its loop until it ends ([`Prepared::serve`]), then the whole
    /// game's it became.
    fn host(mut self, mut inbox: mpsc::Receiver<ToGame>, registry: &Shared) {
        let mut bound = Bound::default();
        if let Some((game, seats)) = self.serve(&mut inbox, registry, &mut bound) {
            game.run(inbox, registry, (bound, seats));
        }
    }
}

/// The setup began with `seats`: every other connection bound to it hears its slot held no colour,
/// its last frame, and is the game's no more.
fn dismiss(bound: &mut Bound, seats: &[(ConnId, u8)]) {
    let seated: Vec<ConnId> = seats.iter().map(|&(conn, _)| conn).collect();
    close_all(&bound.outboxes, &seated, GoodbyeReason::NoColour);
    let bare = bound.outboxes.keys().filter(|conn| !seated.contains(conn));
    for conn in bare.copied().collect::<Vec<_>>() {
        bound.forget(conn);
    }
}

/// `Refused` for `reason` to connection `to`.
fn refused(to: ConnId, reason: Refusal) -> Outbound {
    Outbound {
        to,
        frame: codec::encode_text(&ServerMessage::Refused { reason }),
        close: false,
    }
}

/// The game in setup `game` ends without Begin: every connection in `outboxes` but those in
/// `closed` hears it is abandoned, it leaves the lobby, and the connections on their way hear it
/// too.
fn abandon(
    game: u32,
    (outboxes, closed): (&BTreeMap<ConnId, Outbox>, &[ConnId]),
    registry: &Shared,
    inbox: &mut mpsc::Receiver<ToGame>,
) {
    close_all(outboxes, closed, GoodbyeReason::Abandoned);
    lock(registry).leave(game);
    turn_away(inbox, GoodbyeReason::Abandoned);
}

/// Queues the frames of `out` for their connections, the last frame to the connection `left`
/// names marked with its count ([`Frame::left`], E16 M2 T5b), each marked `held` while its
/// connection holds a slot. A queue full in frames or in bytes (E16 M2 T5c) drops its connection:
/// its slot leaves as a dropped connection's, and the frames that tells the others are queued in
/// turn.
fn deliver(
    setup: &mut Setup,
    bound: &mut Bound,
    mut out: Vec<Outbound>,
    left: Option<(ConnId, u64)>,
) {
    let mut last = left.and_then(|(conn, k)| Some((out.iter().rposition(|o| o.to == conn)?, k)));
    while !out.is_empty() {
        let mut dropped = Vec::new();
        for (i, outbound) in out.drain(..).enumerate() {
            let Some(to) = bound.outboxes.get(&outbound.to) else {
                continue;
            };
            let frame = Frame {
                text: outbound.frame,
                close: outbound.close,
                left: last.filter(|&(at, _)| at == i).map(|(_, k)| k),
                held: setup.holds(outbound.to),
            };
            if !to.offer(frame) {
                dropped.push(outbound.to);
            }
        }
        last = None;
        for conn in dropped {
            bound.forget(conn);
            setup.disconnected(conn, &mut out);
        }
    }
}
