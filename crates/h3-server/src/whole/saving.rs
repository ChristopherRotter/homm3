//! A whole game's saves as its thread makes them (E24 M8, the second look;
//! `docs/epics/E24-design-m8.md` §8.63; `crate::saves` keeps them): when a seat's automatic save is
//! due ([`Turns`]), a save at the game's present moment ([`Prepared::save`]) and what a list shows
//! of it ([`Prepared::summary`]).
//!
//! - **The moment** is between two steps of the thread: the time counted and every entry in the
//!   journal, synced, so its length and the state's hash say it. The time counted ends the running
//!   timers' stretch alone; nothing of the game changes; the save is told its seat alone, that a named
//!   one was made every seat (`GameSession::tell_saved`).
//! - **A game that began under `saves = false`** makes none, whatever a client asks.

use std::io;

use h3_contracts::PlayerId;
use h3_game::{BonusChoice, FactionChoice, Handicap, PlayerSetup};
use h3_protocol::codec;
use h3_protocol::session::game::GameSession;
use h3_protocol::session::{ConnId, Outbound};
use h3_protocol::wire::save::{AUTOSAVE, SavedGame, SavedSeat};
use h3_protocol::wire::setup::{MapSummary, SLOTS, SetupBonus, SetupRecord};
use h3_protocol::wire::{Refusal, ServerMessage, WireU64};

use super::Prepared;
use crate::card::wall_ms;
use crate::config;
use crate::game::token;
use crate::journal::Writer;
use crate::saves::{Moment, Of};

/// A seat's `SaveGame` the session let through.
#[derive(Debug)]
pub(super) struct Asked {
    /// Its connection.
    pub conn: ConnId,
    /// Its player.
    pub player: PlayerId,
    /// The request's number.
    pub seq: u32,
    /// The save's name.
    pub name: String,
}

/// The players' turns as the thread last saw them, each the day its turn runs on: whose ended since
/// has its automatic save made there, as the original's machine writes its `AUTOSAVE` at its own
/// turn's end (`next_player_turn` 0x4C70B1).
#[derive(Debug)]
pub(super) struct Turns(Vec<Option<u32>>);

impl Turns {
    /// The turns of `session` now; none for a game that has not started, whose start is then the
    /// first save of every seat.
    pub(super) fn of(session: &GameSession<'_>) -> Option<Self> {
        session.started().then(|| Self(running(session)))
    }

    /// The human players whose automatic saves are due after a step of `session`, `turns` as they
    /// were before it: all once it started, then each whose turn ended. None in a game that is over
    /// or void.
    pub(super) fn due(turns: &mut Option<Self>, session: &GameSession<'_>) -> Vec<PlayerId> {
        let Some(now) = Self::of(session).filter(|_| !session.over() && !session.void()) else {
            return Vec::new();
        };
        let before = turns.replace(now);
        let now = turns.iter().flat_map(|turns| &turns.0);
        let ended = now.enumerate().filter(|&(index, now)| {
            let before = before.as_ref().map(|turns| turns.0[index]);
            before.is_none_or(|before| before.is_some() && before != *now)
        });
        let ended: Vec<usize> = ended.map(|(index, _)| index).collect();
        playing(session)
            .filter(|player| ended.contains(&player.index()))
            .collect()
    }
}

/// Each player's running turn, by its day.
fn running(session: &GameSession<'_>) -> Vec<Option<u32>> {
    let state = session.state();
    let acting = |player| state.is_acting(player).then(|| state.day());
    (0..=u8::MAX)
        .take(state.players())
        .map(|index| acting(PlayerId::new(index)))
        .collect()
}

/// The humans still playing in `session`: the players of a save of it.
pub(super) fn playing<'a>(session: &'a GameSession<'_>) -> impl Iterator<Item = PlayerId> + 'a {
    let state = session.state();
    let players = (0..=u8::MAX).take(state.players()).map(PlayerId::new);
    players.filter(|&player| state.human(player) == Some(true) && state.defeated(player).is_none())
}

impl Prepared {
    /// Saves the game as it stands: the automatic saves of `due`, then the named ones `asked`, each
    /// told its seat's connection (`GameSaved`) or refused it (`TooManySaves`, `SaveFailed`). Why
    /// the journal does not write, otherwise: the game then stops.
    pub(super) fn save(
        &self,
        (session, journal): (&mut GameSession<'_>, &mut Writer),
        (due, asked): (Vec<PlayerId>, Vec<Asked>),
        out: &mut Vec<Outbound>,
    ) -> io::Result<()> {
        if due.is_empty() && asked.is_empty() {
            return Ok(());
        }
        let moment = moment(session, journal)?;
        for player in due {
            // Its key is the seat's token: its client has it, whatever became of its file.
            let key = self.tokens[player.index()].clone();
            let summary = self.summary(session, AUTOSAVE);
            let of = self.of(player);
            let made = (self.stores.saves).make(of, (None, &key), moment, &summary);
            // A failure is in the log: the seat's save before stays, and the game goes on.
            if let Ok(id) = made {
                session.tell_saved(player, None, ((id, key), summary), out);
            }
        }
        for asked in asked {
            let summary = self.summary(session, &asked.name);
            let (of, name) = (self.of(asked.player), Some(asked.name.as_str()));
            let made = token().map_err(|_| Refusal::SaveFailed).and_then(|key| {
                let saves = &self.stores.saves;
                let id = saves.make(of, (name, &key), moment, &summary)?;
                Ok((id, key))
            });
            match made {
                Ok(save) => {
                    let seq = Some(asked.seq);
                    session.tell_saved(asked.player, seq, (save, summary), out);
                }
                Err(reason) => out.push(Outbound {
                    to: asked.conn,
                    frame: codec::encode_text(&ServerMessage::Refused { reason }),
                    close: false,
                }),
            }
        }
        Ok(())
    }

    /// Whose save it is: `player`'s seat of this game.
    fn of(&self, player: PlayerId) -> Of {
        Of {
            game: self.game,
            player: player.raw(),
            origin: self.origin,
        }
    }

    /// What a list shows of the game as it stands in `session`, saved as `name`: its map, its
    /// difficulty and duration, and each colour's player as it stands, its town, hero and bonus as
    /// it began with them. A Random one stays Random: the summary goes to a seat in the middle of
    /// the game, which must not learn another's draw.
    fn summary(&self, session: &GameSession<'_>, name: &str) -> MapSummary {
        let state = session.state();
        let mut seats: [SavedSeat; SLOTS] = Default::default();
        for (index, setup) in (0..=u8::MAX).zip(&self.setup.players) {
            let player = PlayerId::new(index);
            let human = state.human(player) == Some(true);
            let name = self.names.get(usize::from(index)).filter(|_| human);
            if let Some(seat) = seats.get_mut(usize::from(setup.colour)) {
                *seat = SavedSeat {
                    human,
                    lost: state.defeated(player).is_some(),
                    name: name.cloned().unwrap_or_default(),
                    record: record(setup),
                };
            }
        }
        let began = self.setup.players.iter().filter(|p| p.human).count();
        let turn = self.options.clock.turn_ms;
        let turn = turn.map(|ms| u32::try_from(ms).unwrap_or(u32::MAX));
        MapSummary {
            save: Some(Box::new(SavedGame {
                name: name.to_owned(),
                game: self.game,
                made_ms: WireU64(wall_ms()),
                began: u8::try_from(began).unwrap_or(u8::MAX),
                difficulty: self.setup.difficulty,
                duration: config::turn_record(turn),
                seats,
            })),
            ..self.offer.listed.0.clone()
        }
    }
}

/// The game's present moment: the time counted and its entries in the journal, synced.
pub(super) fn moment(session: &mut GameSession<'_>, journal: &mut Writer) -> io::Result<Moment> {
    session.flush_time();
    journal.append_game(session.drain_entries())?;
    Ok(Moment {
        bytes: journal.len(),
        hash: session.state().state_hash(),
    })
}

/// What `setup`'s player began with, as a row of the setup's screen (`begin::Choices::seat`'s
/// reverse).
fn record(setup: &PlayerSetup) -> SetupRecord {
    let town = match setup.start.choice {
        Some(FactionChoice::Fixed(faction)) => u8::try_from(faction.index()).ok(),
        Some(FactionChoice::Random) | None => None,
    };
    let hero = setup.start.pick;
    SetupRecord {
        town,
        hero: hero.and_then(|hero| u8::try_from(hero.index()).ok()),
        bonus: match setup.bonus {
            Some(BonusChoice::Artifact) => SetupBonus::Artifact,
            Some(BonusChoice::Gold) => SetupBonus::Gold,
            Some(BonusChoice::Resource) => SetupBonus::Resource,
            Some(BonusChoice::Random) | None => SetupBonus::Random,
        },
        handicap: match setup.handicap {
            Handicap::None => 0,
            Handicap::Mild => 1,
            Handicap::Severe => 2,
        },
    }
}
