//! The whole game's clock (E16 M5 T16; SRV-Q31, SRV-Q32), sans I/O: the host passes in its clock
//! ([`super::GameSession::elapse`]), the session never reads one. Its timers, in milliseconds of
//! the host's clock:
//!
//! - **A turn's timer** per player, the map offer's turn duration ([`Clock::turn_ms`], one of the
//!   original's eleven), started afresh at each of the player's turns. It starts once the
//!   player's screen begins the turn (E24 M8 T10, MCL-Q168 (b), the original's): it waits for the
//!   seat's word ([`super::GameSession`]'s `TurnBegun`) or its first accepted command of the turn,
//!   at most [`Clock::begin_ms`], which count as a timer does; none in a game without it (the
//!   in-process host's, one begun before). It runs while the game runs
//!   (started, a seat held: nobody's time counts in a game nobody is in), the player's turn is running, no level-up holds the game and the
//!   player does not fight another player's side; a battle against a monster or a neutral
//!   garrison does not stop it. At its end the server ends the turn: each open decision answered by its default,
//!   a battle played out by the computer for the player's side, then the turn ended, every step
//!   the system actor's command (`h3_game::SystemCommand`), journaled.
//! - **The level-up's time** ([`Clock::level_up_ms`]): while a level-up holds the game
//!   (`h3_game::GameState::waiting_for`), every other timer stops and the owner's time runs,
//!   started afresh at each command the hold admits (each answers a level-up; not at what passes
//!   it, a setting or a colour's change of hands); at its end the system answers it by its default.
//! - **The chess clocks** of a battle between two players' sides (both sides owned: two heroes,
//!   or a hero and a player's garrison without one, E16 M5 T19), only where the offer sets them
//!   ([`Clock::battle`]; the user, 2026-12-22, E24 M8: such a battle has no limit by default, the
//!   original's) and under a limited turn duration (the user, SRV-Q32: Fischer's): each side
//!   starts at [`Allowance::base_ms`] and gains [`Allowance::increment_ms`] after each of its
//!   accepted battle commands (those its seat gave: none that the host played for it in a hidden
//!   battle, E24 M8 T9, R6-8); only the side to act's runs; a side whose clock runs out is the
//!   computer's for the rest of the battle (no increment revives it). The attacker's turn timer
//!   stops through every such battle, limited or not, and resumes after it with what it had left
//!   (SRV-Q32).
//!
//! **Each of them waits for its player's screen** (E24 M8, v170, the user's rule of 2026-12-29,
//! "timers give a grace period before they start"; `docs/epics/E24-design-m8.md` §8.68; at most
//! [`Clock::screen_ms`], counted only while the timer it holds would else run; none in a game begun
//! before): a side's chess clock until its player's screen has begun the battle, once per side
//! and battle; a level-up's time until its dialog opened; the turn's timer again after a battle
//! between players, until the map is back; and the turn's timer while an ally asked in a trade (the
//! action passed to it, GAM-TEM-005) has no exchange screen yet, at most as long for all the
//! meetings of a turn together, so that a team's silence buys a turn no more than one wait. The
//! seat says it ([`Began`]), its first accepted command there too; a wait that ends without the
//! word lets the timer run.
//!
//! **The journal.** The time the running timers counted is an entry
//! ([`super::GameEntry::Elapsed`]), journaled before the next entry that may change what runs (a
//! command), at a timer's end, and at the latest after [`ELAPSED_EVERY_MS`]: a restore
//! re-runs it with the commands, so the running turn keeps its time left; the server's downtime
//! never counts (the host's clock restarts with the session, its first reading counting nothing),
//! and a crash gives the running timers back at most the time not journaled yet.
//!
//! Provisional (the 2b review list): the default, [`ELAPSED_EVERY_MS`], a timer told only to its
//! player, the increment after every battle command (a hero's cast too), a duel's clocks stopped
//! while a level-up holds the game, the level-up's time restarted at each admitted command.

use alloc::vec::Vec;

use h3_battle::BattleSide;
use h3_contracts::{HeroId, PlayerId};
use h3_game::{GameState, OpenBattle};

use super::{BattleKey, own_battle, players};
use crate::wire::game::{Duel, GameClock, Timer};

/// How a game's clock runs (E16 M5 T16), in milliseconds of the host's clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    /// A turn's duration, the map offer's (one of the original's eleven); `None`: unlimited, no
    /// turn timer and no chess clock (the game waits for its players).
    pub turn_ms: Option<u64>,
    /// How long a turn's timer waits at most for its player's word that its screen begins the turn
    /// (E24 M8 T10, MCL-Q168 (b)); `None`: it starts with the turn.
    pub begin_ms: Option<u64>,
    /// How long every other timer waits at most for its player's screen (E24 M8, v170; the
    /// module's): a side's in a battle between two players' sides, a level-up's, the turn's after
    /// such a battle and, in all of a turn's meetings together, for an asked ally's; `None`: each
    /// starts at the server (an in-process host's game, one begun before).
    pub screen_ms: Option<u64>,
    /// The time a level-up's owner has while it holds the game, an offer's setting; `None`: the
    /// game waits for it.
    pub level_up_ms: Option<u64>,
    /// Each side's allowance in a battle between two players' sides, under a limited turn
    /// duration; `None`: such a battle has no limit (E24 M8), a side that does not move holds the
    /// other as an unlimited turn does.
    pub battle: Option<Allowance>,
}

impl Clock {
    /// No timer at all: the game waits for its players (an in-process host's, a replay's).
    pub const UNLIMITED: Self = Self {
        turn_ms: None,
        begin_ms: None,
        screen_ms: None,
        level_up_ms: None,
        battle: None,
    };

    /// How long a server's turn's timer waits for its player's word (E24 M8 T10, MCL-Q168 (b), the
    /// user's bound: the original's boxes' own 15 s): a seat that is away or never says it begins
    /// its time then, so that keeping still wins at most this much a turn. The other timers' waits'
    /// too ([`Self::screen_ms`]).
    pub const BEGIN_MS: u64 = 15_000;

    /// A level-up's time by default (SRV-Q31; kept after T15's survey, SRV-Q33: the original's
    /// dialog has the turn's time, 15 s in its last 15 s).
    pub const DEFAULT_LEVEL_UP_MS: u64 = 60_000;
}

/// A side's chess clock in a battle between two players' sides (SRV-Q32, Fischer's).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Allowance {
    /// The time each side starts the battle with.
    pub base_ms: u64,
    /// The time a side gains after each of its accepted battle commands.
    pub increment_ms: u64,
}

/// The most time the running timers count before it is journaled (provisional): a crash gives
/// them back at most this much.
pub const ELAPSED_EVERY_MS: u64 = 15_000;

/// What a seat's screen has begun, for the timer that waits for it (E24 M8 T10, v170).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Began {
    /// Its player's turn: the map, with what came before it shown (a turn's start, or again after a
    /// battle against another player's side).
    Turn,
    /// Its player's open battle against another player's side.
    Battle,
    /// The exchange screen of the open trade another player's hero began with its own.
    Meeting,
    /// The dialog of its player's level-up the game waits for.
    LevelUp,
}

/// A player's turn timer: the turn it times (by its day: a player acts once a day), the time it
/// used, and what is left of its wait for the player's word (E24 M8 T10; none: it began).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct TurnTimer {
    day: Option<u32>,
    used: u64,
    begins: u64,
    /// What is left of the turn's waits for allies' exchange screens (v170).
    meets: u64,
    /// The open trade the player's hero began: its heroes, whether the ally's screen has begun it.
    trade: Option<([HeroId; 2], bool)>,
    /// Whether the player fights another player's side: the timer waits again after it.
    fights: bool,
}

/// A battle's chess clocks, by side, each with what is left of its wait for its player's screen
/// (v170; none: it began).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DuelClocks {
    key: BattleKey,
    left: [u64; 2],
    begins: [u64; 2],
}

/// The game's timers (the module's).
#[derive(Debug, Clone)]
pub(super) struct Timers {
    clock: Clock,
    /// By player index.
    turns: Vec<TurnTimer>,
    /// The time the level-up the game waits for used.
    hold: u64,
    /// What is left of its wait for its dialog (v170).
    hold_begins: u64,
    /// The open battles between two players' sides that have a limit.
    duels: Vec<DuelClocks>,
    /// The host's clock the timers stand at: none before its first reading.
    pub(super) at: Option<u64>,
    /// The time counted since the last `Elapsed` entry.
    pub(super) pending: u64,
}

/// A timer that runs.
#[derive(Debug, Clone, Copy)]
enum Running {
    Turn(usize),
    /// A turn's timer's wait for its player's word (E24 M8 T10).
    Begins(usize),
    /// Its wait for the exchange screen of an asked ally's (v170).
    Meets(usize),
    Hold,
    /// The level-up's wait for its dialog (v170).
    HoldBegins,
    Duel(usize, BattleSide),
    /// The side's wait for its player's screen (v170).
    DuelBegins(usize, BattleSide),
}

impl Timers {
    /// The timers of `players` players under `clock`, none started.
    pub(super) fn new(clock: Clock, players: usize) -> Self {
        Self {
            clock,
            turns: alloc::vec![TurnTimer::default(); players],
            hold: 0,
            hold_begins: 0,
            duels: Vec::new(),
            at: None,
            pending: 0,
        }
    }

    /// Follows the game after a change (its build, an accepted command): a turn started afresh
    /// for each player whose turn began, the level-up's time afresh (each command the hold
    /// admits answers a level-up, but a `setting` or a colour's change of hands, which pass it and
    /// answer nothing: E24 M8 T9, R6-3), a duel's clocks for each battle between players opened,
    /// closed ones dropped, and the increment of the side `commanded` (the side of a battle command,
    /// before it) unless its clock ran out. A command of the player `by` but a `setting` begins its turn's timer (E24 M8
    /// T10): its screen shows the turn, whatever it said; not that of a turn it began itself (the
    /// next day's, after an End Turn). So does one of an asked ally in its trade and the side's
    /// `commanded` in its battle (v170), and each wait starts with what it waits for.
    pub(super) fn sync(
        &mut self,
        state: &GameState,
        by: Option<PlayerId>,
        (commanded, setting): (Option<(BattleKey, BattleSide)>, bool),
    ) {
        if let Some(player) = by.filter(|_| !setting) {
            self.begin(state, player, Began::Turn);
            self.begin(state, player, Began::Meeting);
        }
        let day = state.day();
        let screen = self.clock.screen_ms.unwrap_or_default();
        for (player, timer) in players().zip(&mut self.turns) {
            if state.is_acting(player) && timer.day != Some(day) {
                *timer = TurnTimer {
                    day: Some(day),
                    begins: self.clock.begin_ms.unwrap_or_default(),
                    meets: screen,
                    ..TurnTimer::default()
                };
            }
            // Its own trade (v170): a new one's ally has not begun it.
            let own = state.trade(player).filter(|t| t.players[0] == player);
            timer.trade = own.map(|trade| {
                let known = timer.trade.filter(|(heroes, _)| *heroes == trade.heroes);
                known.unwrap_or((trade.heroes, false))
            });
            // Back from a battle against another player's side (v170): it waits for the map.
            let fights = in_duel(state, player);
            if timer.fights && !fights {
                timer.begins = screen;
            }
            timer.fights = fights;
        }
        // After a command the hold admitted, a new level-up's (or none).
        if !setting {
            self.hold = 0;
            self.hold_begins = screen;
        }
        let Some(allowance) = self.clock.battle.filter(|_| self.clock.turn_ms.is_some()) else {
            return;
        };
        let open = duels(state);
        self.duels
            .retain(|d| open.iter().any(|(key, _)| *key == d.key));
        for (key, _) in open {
            if !self.duels.iter().any(|d| d.key == key) {
                self.duels.push(DuelClocks {
                    key,
                    left: [allowance.base_ms; 2],
                    begins: [screen; 2],
                });
            }
        }
        if let Some((key, side)) = commanded
            && let Some(duel) = self.duels.iter_mut().find(|d| d.key == key)
        {
            duel.begins[side.index()] = 0;
            let left = &mut duel.left[side.index()];
            if *left > 0 {
                *left = left.saturating_add(allowance.increment_ms);
            }
        }
    }

    /// Every timer from its start in `state`, as a loaded game's (E24 M8, v168; the original's turn
    /// timer after a load, 0x4EFE85): the running turns' whole time, their waits for their players'
    /// words, a held level-up's, the open battles' clocks.
    pub(super) fn afresh(&mut self, state: &GameState) {
        *self = Self::new(self.clock, self.turns.len());
        self.sync(state, None, (None, false));
    }

    /// The timer in `state` that waits for what `player`'s screen `began` waits no longer (E24 M8
    /// T10, v170); whether there is one (a player outside the game has none, nor one without such a
    /// battle, trade or level-up).
    pub(super) fn begin(&mut self, state: &GameState, player: PlayerId, began: Began) -> bool {
        match began {
            Began::Turn => {
                let timer = self.turns.get_mut(player.index());
                timer.map(|timer| timer.begins = 0).is_some()
            }
            Began::Battle => {
                let own = own_battle(state, player).map(|own| (BattleKey::of(own), own.1));
                let duel = own.and_then(|(key, side)| {
                    let duel = self.duels.iter_mut().find(|d| d.key == key);
                    duel.map(|duel| &mut duel.begins[side.index()])
                });
                duel.map(|begins| *begins = 0).is_some()
            }
            Began::Meeting => {
                let asked = state.trade(player).filter(|t| t.players[1] == player);
                let timer = asked.and_then(|t| self.turns.get_mut(t.players[0].index()));
                let trade = timer.and_then(|timer| timer.trade.as_mut());
                trade.map(|(_, begun)| *begun = true).is_some()
            }
            Began::LevelUp => {
                let own = state.waiting_for() == Some(player);
                if own {
                    self.hold_begins = 0;
                }
                own
            }
        }
    }

    /// Whether a timer in `state` waits for `player`'s word that its screen `began` so (E24 M8 T10,
    /// v170), running now or not yet.
    pub(super) fn waits(&self, state: &GameState, player: PlayerId, began: Began) -> bool {
        match began {
            Began::Turn => {
                self.turn_left(state, player).is_some() && self.turns[player.index()].begins > 0
            }
            Began::Battle => own_battle(state, player).is_some_and(|own| {
                let duel = self.duels.iter().find(|d| d.key == BattleKey::of(own));
                duel.is_some_and(|d| d.begins[own.1.index()] > 0)
            }),
            Began::Meeting => {
                let asked = state.trade(player).filter(|t| t.players[1] == player);
                asked.is_some_and(|t| {
                    let timer = &self.turns[t.players[0].index()];
                    timer.meets > 0 && timer.trade.is_some_and(|(_, begun)| !begun)
                })
            }
            Began::LevelUp => state.waiting_for() == Some(player) && self.hold_begins > 0,
        }
    }

    /// Whether `player`'s turn's timer waits for the exchange screen of the ally it asked (v170):
    /// its trade's action passed to the ally, whose screen has not begun it.
    fn meets(&self, state: &GameState, player: PlayerId) -> bool {
        let own = state.trade(player).filter(|t| t.players[0] == player);
        own.is_some_and(|t| t.visited && self.waits(state, t.players[1], Began::Meeting))
    }

    /// The timers that run in `state` while the game runs, each with its time left (more than
    /// none).
    fn running(&self, state: &GameState) -> Vec<(Running, u64)> {
        let mut running = Vec::new();
        if state.waiting_for().is_some() {
            if let Some(left) = self.hold_left().filter(|left| *left > 0) {
                running.push(match self.hold_begins {
                    0 => (Running::Hold, left),
                    begins => (Running::HoldBegins, begins),
                });
            }
            return running;
        }
        for (index, player) in players().take(self.turns.len()).enumerate() {
            if let Some(left) = self.turn_left(state, player)
                && left > 0
                && !in_duel(state, player)
            {
                let timer = &self.turns[index];
                running.push(match timer.begins {
                    0 if self.meets(state, player) => (Running::Meets(index), timer.meets),
                    0 => (Running::Turn(index), left),
                    begins => (Running::Begins(index), begins),
                });
            }
        }
        let duels = self.duels.iter().enumerate().filter_map(|(index, duel)| {
            let side = battle(state, duel.key).and_then(|b| b.state().side_to_act());
            let side = side.filter(|side| duel.left[side.index()] > 0);
            side.map(|side| match duel.begins[side.index()] {
                0 => (Running::Duel(index, side), duel.left[side.index()]),
                begins => (Running::DuelBegins(index, side), begins),
            })
        });
        running.extend(duels);
        running
    }

    /// The time to the next end of a timer that runs in `state` while the game runs; none if
    /// none runs.
    pub(super) fn next_end(&self, state: &GameState) -> Option<u64> {
        self.running(state).into_iter().map(|(_, left)| left).min()
    }

    /// The timers that run in `state` count `ms` (the game runs).
    pub(super) fn advance(&mut self, ms: u64, state: &GameState) {
        for (timer, _) in self.running(state) {
            match timer {
                Running::Turn(index) => {
                    let used = &mut self.turns[index].used;
                    *used = used.saturating_add(ms);
                }
                Running::Begins(index) => {
                    let begins = &mut self.turns[index].begins;
                    *begins = begins.saturating_sub(ms);
                }
                Running::Meets(index) => {
                    let meets = &mut self.turns[index].meets;
                    *meets = meets.saturating_sub(ms);
                }
                Running::Hold => self.hold = self.hold.saturating_add(ms),
                Running::HoldBegins => self.hold_begins = self.hold_begins.saturating_sub(ms),
                Running::Duel(index, side) => {
                    let left = &mut self.duels[index].left[side.index()];
                    *left = left.saturating_sub(ms);
                }
                Running::DuelBegins(index, side) => {
                    let begins = &mut self.duels[index].begins[side.index()];
                    *begins = begins.saturating_sub(ms);
                }
            }
        }
    }

    /// `player`'s turn's time left, while its turn runs under a limited duration.
    fn turn_left(&self, state: &GameState, player: PlayerId) -> Option<u64> {
        let limit = self.clock.turn_ms?;
        // A player of the game.
        let timer = self.turns[player.index()];
        (state.is_acting(player) && timer.day == Some(state.day()))
            .then(|| limit.saturating_sub(timer.used))
    }

    /// The level-up's time left, if the game limits it (meaningful while it waits for one).
    fn hold_left(&self) -> Option<u64> {
        let limit = self.clock.level_up_ms?;
        Some(limit.saturating_sub(self.hold))
    }

    /// Whether `player`'s turn ran out while it runs: the system ends it.
    pub(super) fn turn_out(&self, state: &GameState, player: PlayerId) -> bool {
        self.turn_left(state, player) == Some(0)
    }

    /// Whether the level-up's time ran out: the system answers it.
    pub(super) fn hold_out(&self) -> bool {
        self.hold_left() == Some(0)
    }

    /// Whether the side of `battle` ran out of its chess clock: the computer's for the rest of
    /// the battle.
    pub(super) fn side_out(&self, battle: &OpenBattle, side: BattleSide) -> bool {
        let key = BattleKey::of((battle, side));
        (self.duels.iter()).any(|d| d.key == key && d.left[side.index()] == 0)
    }

    /// What `player` may see of the clock in `state`, its running timers shown running if the
    /// game runs (`live`).
    pub(super) fn view(&self, state: &GameState, player: PlayerId, live: bool) -> GameClock {
        let waiting = state.waiting_for();
        let timer = |left: u64, running: bool| Timer {
            left_ms: u32::try_from(left).unwrap_or(u32::MAX),
            running: live && running && left > 0,
        };
        let fights = in_duel(state, player);
        let begins = !fights && self.waits(state, player, Began::Turn);
        let turn = self.turn_left(state, player).map(|left| {
            let runs = waiting.is_none() && !fights && !begins && !self.meets(state, player);
            timer(left, runs)
        });
        let battle = own_battle(state, player).and_then(|own| {
            let key = BattleKey::of(own);
            let duel = self.duels.iter().find(|d| d.key == key)?;
            let to_act = own.0.state().side_to_act();
            let begins = to_act
                .is_some_and(|side| duel.begins[side.index()] > 0 && duel.left[side.index()] > 0);
            let side = |side: BattleSide| {
                let runs = waiting.is_none() && to_act == Some(side) && !begins;
                timer(duel.left[side.index()], runs)
            };
            Some(Duel {
                attacker: side(BattleSide::Attacker),
                defender: side(BattleSide::Defender),
                begins,
            })
        });
        let level_up = (waiting == Some(player))
            .then(|| {
                self.hold_left()
                    .map(|left| timer(left, self.hold_begins == 0))
            })
            .flatten();
        GameClock {
            turn,
            begins,
            battle,
            level_up,
            waits: waiting.is_some_and(|owner| owner != player),
        }
    }
}

/// Whether the clock `new` at `now` is `old` as told at `then`: the same timers, each running or
/// stopped alike, a running one ending at the same time, a stopped one with the same time left.
pub(super) fn same(old: &GameClock, then: u64, new: &GameClock, now: u64) -> bool {
    let timer = |old: Option<Timer>, new: Option<Timer>| match (old, new) {
        (None, None) => true,
        (Some(old), Some(new)) => {
            old.running == new.running
                && if new.running {
                    then.saturating_add(old.left_ms.into())
                        == now.saturating_add(new.left_ms.into())
                } else {
                    old.left_ms == new.left_ms
                }
        }
        _ => false,
    };
    let duel = |old: Option<Duel>| old.map(|d| [Some(d.attacker), Some(d.defender)]);
    let (old_duel, new_duel) = (duel(old.battle), duel(new.battle));
    let begins = |clock: &GameClock| (clock.begins, clock.battle.map(|d| d.begins));
    old.waits == new.waits
        && begins(old) == begins(new)
        && timer(old.turn, new.turn)
        && timer(old.level_up, new.level_up)
        && old_duel.is_some() == new_duel.is_some()
        && (old_duel.unwrap_or_default().into_iter())
            .zip(new_duel.unwrap_or_default())
            .all(|(old, new)| timer(old, new))
}

/// The open battles between two players' sides, each by its key, in the players' order.
fn duels(state: &GameState) -> Vec<(BattleKey, &OpenBattle)> {
    let mut duels: Vec<(BattleKey, &OpenBattle)> = Vec::new();
    for player in players().take(state.players()) {
        if let Some(own) = own_battle(state, player).filter(|(b, _)| is_duel(b)) {
            let key = BattleKey::of(own);
            if !duels.iter().any(|(k, _)| *k == key) {
                duels.push((key, own.0));
            }
        }
    }
    duels
}

/// The open battle known by `key`.
fn battle(state: &GameState, key: BattleKey) -> Option<&OpenBattle> {
    duels(state)
        .into_iter()
        .find_map(|(k, battle)| (k == key).then_some(battle))
}

/// Whether `battle` is between two players' sides.
fn is_duel(battle: &OpenBattle) -> bool {
    battle.owners().iter().all(Option::is_some)
}

/// Whether `player`'s battle is against another player's side.
fn in_duel(state: &GameState, player: PlayerId) -> bool {
    state.battle(player).is_some_and(is_duel)
}
