//! What a running game's seats are told of each other's connections and of the host's role (E24
//! M8 T8b, `docs/epics/E24-design-m8.md` §8.50, step b7; MCL-Q150 (a)): a seat away told once to
//! every other held seat with what is left of its grace, one back told so, a joiner told those away;
//! nothing of it numbered, recorded or journaled, nothing to a spectator, nothing of a player handed
//! over or defeated, nothing outside the running game; the host's role passed on by the same
//! commands a restore re-runs; and the seats an ended game still waits for.

use std::string::String;
use std::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameSetup};
use h3_sim::adventure::replay::Replay;

use super::game_fold::one;
use super::game_seats::{MAP, OPTIONS, end_turn, join, send, to, token};
use super::game_session::duel;
use crate::map::game::{command, manifest};
use crate::session::game::{GameEntry, GameOptions, GameSession, Spectators};
use crate::session::{ConnId, Outbound};
use crate::wire::game::GameEvent;
use crate::wire::{ClientMessage, GoodbyeReason, ServerMessage};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// Player `player`'s connection.
pub(super) const fn conn(player: u8) -> ConnId {
    ConnId(700 + player as u64)
}

/// Player `player`'s next one.
const fn again(player: u8) -> ConnId {
    ConnId(710 + player as u64)
}

const fn away(player: u8, grace_ms: Option<u32>) -> ServerMessage {
    ServerMessage::SeatAway { player, grace_ms }
}

const fn back(player: u8) -> ServerMessage {
    ServerMessage::SeatBack { player }
}

const fn hosts(player: u8) -> ServerMessage {
    ServerMessage::GameHost { player }
}

/// The teams map with its three players human and each its own team: red's hero two tiles west of
/// blue's (the replay's first command attacks it), tan (player 2) with one hero and no town.
pub(super) fn three() -> (GameRuleset, GameSetup, Replay) {
    let (rules, mut setup, replay) = one("teams-conquest-s1");
    for (team, player) in (0..).zip(&mut setup.players) {
        (player.human, player.team) = (true, team);
    }
    assert_eq!((setup.players.len(), setup.heroes.len()), (3, 3));
    (rules, setup, replay)
}

/// [`three`] with tan holding nothing: the check at the first End Turn defeats it (GAM-END-001).
pub(super) fn doomed() -> (GameRuleset, GameSetup, Replay) {
    let (rules, mut setup, replay) = three();
    setup.heroes.truncate(2);
    (rules, setup, replay)
}

/// The game of `setup` for connections as `options` say, under `grace`, its clock read at 0, each
/// seat held, taken in the order `seats` (the first the host's); its entries drained.
pub(super) fn hosted<'r>(
    (rules, setup): (&'r GameRuleset, &GameSetup),
    options: GameOptions,
    grace: Option<u64>,
    seats: &[u8],
) -> GameSession<'r> {
    let mut s = GameSession::new(rules, setup, 1, manifest(rules, MAP), options, token).unwrap();
    s.hand_over_after(grace);
    s.elapse(0, &mut Vec::new());
    for &player in seats {
        // Before the start nothing is told of anyone.
        assert_eq!(tell(&mut s), []);
        send(&mut s, conn(player), join(player, None));
    }
    assert!(s.started());
    assert_eq!(tell(&mut s), []);
    s
}

/// The game `entries` hold, hosted again as [`hosted`] does.
fn reopened<'r>(
    (rules, setup): (&'r GameRuleset, &GameSetup),
    grace: Option<u64>,
    entries: &[GameEntry],
) -> GameSession<'r> {
    let manifest = manifest(rules, MAP);
    let mut s = GameSession::reopen(rules, setup, 1, manifest, OPTIONS, token, entries).unwrap();
    s.hand_over_after(grace);
    s.elapse(0, &mut Vec::new());
    s
}

/// What the session tells of the seats now.
fn tell(s: &mut GameSession<'_>) -> Vec<Outbound> {
    let mut out = Vec::new();
    s.tell_presence(&mut out);
    out
}

/// `conn` sends `message`; the step's frames with what is told of the seats after them.
fn step(s: &mut GameSession<'_>, conn: ConnId, message: ClientMessage) -> Vec<Outbound> {
    let mut out = send(s, conn, message);
    s.tell_presence(&mut out);
    out
}

/// A join of `player`'s seat again, by its token, on its next connection.
fn returns(s: &mut GameSession<'_>, player: u8) -> Vec<Outbound> {
    let token = token(PlayerId::new(player));
    step(s, again(player), join(player, Some(&token)))
}

/// What `out` tells `conn` of the seats.
fn of_seats(out: &[Outbound], conn: ConnId) -> Vec<ServerMessage> {
    let told = to(out, conn).into_iter().filter(|m| {
        matches!(
            m,
            ServerMessage::SeatAway { .. }
                | ServerMessage::SeatBack { .. }
                | ServerMessage::GameHost { .. }
        )
    });
    told.collect()
}

/// Whether `out` tells `conn` an event `is` takes.
fn hears(out: &[Outbound], conn: ConnId, is: impl Fn(&GameEvent) -> bool) -> bool {
    (to(out, conn).iter())
        .any(|m| matches!(m, ServerMessage::GameEvents { events, .. } if events.iter().any(&is)))
}

/// `player`'s record.
fn record(s: &GameSession<'_>, player: PlayerId) -> String {
    s.record(player).unwrap()
}

#[test]
fn a_seat_away_and_one_back_are_told_once_to_the_others_and_kept_nowhere() {
    let (rules, setup, _) = three();
    let mut s = hosted((&rules, &setup), OPTIONS, Some(300_000), &[0, 1, 2]);
    s.drain_entries().for_each(drop);
    let (hash, red, tan) = (s.state().state_hash(), record(&s, RED), PlayerId::new(2));
    let tans = record(&s, tan);
    // Blue's connection is gone: red and tan are told, each once.
    s.disconnected(conn(1));
    let out = tell(&mut s);
    assert_eq!(out.len(), 2);
    for player in [0, 2] {
        assert_eq!(to(&out, conn(player)), [away(1, Some(300_000))]);
    }
    assert!(out.iter().all(|o| !o.close));
    assert_eq!(tell(&mut s), []);
    // Tan too, by its own `Leave`, later: red alone is left to tell.
    s.elapse(100_000, &mut Vec::new());
    let out = step(&mut s, conn(2), ClientMessage::Leave {});
    assert_eq!(of_seats(&out, conn(0)), [away(2, Some(300_000))]);
    assert_eq!(of_seats(&out, conn(2)), []);
    assert_eq!((record(&s, RED), record(&s, tan)), (red.clone(), tans));
    // Blue is back: told who is away and what is left of its grace, after its `GameJoined` and
    // its view; red that it is back, tan's absence not again.
    s.elapse(150_000, &mut Vec::new());
    let out = returns(&mut s, 1);
    let told = to(&out, again(1));
    assert!(matches!(
        told[0],
        ServerMessage::GameJoined { player: 1, .. }
    ));
    assert_eq!(told.last(), Some(&away(2, Some(250_000))));
    assert_eq!(of_seats(&out, again(1)), [away(2, Some(250_000))]);
    assert_eq!(of_seats(&out, conn(0)), [back(1)]);
    // Tan too: both others are told, blue as one told of it at its join.
    let out = returns(&mut s, 2);
    for conn in [conn(0), again(1)] {
        assert_eq!(of_seats(&out, conn), [back(2)]);
    }
    assert_eq!(of_seats(&out, again(2)), []);
    assert_eq!(tell(&mut s), []);
    // No number, no line of a record, no change of the game; the journal holds the stretches alone.
    assert_eq!((s.state().state_hash(), record(&s, RED)), (hash, red));
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    let stretches = |e: &GameEntry| {
        matches!(
            e,
            GameEntry::Elapsed(_) | GameEntry::Absent(..) | GameEntry::Back(_)
        )
    };
    assert!(entries.iter().all(stretches), "{entries:?}");
}

#[test]
fn a_seat_without_a_grace_is_away_without_a_time_and_a_long_grace_is_held_to_the_wires() {
    let (rules, setup) = duel();
    for (grace, told) in [
        (None, None),
        (Some(7), Some(7)),
        (Some(u64::MAX), Some(u32::MAX)),
    ] {
        let mut setup = setup.clone();
        setup.players[1].human = true;
        let mut s = hosted((rules, &setup), OPTIONS, grace, &[0, 1]);
        s.disconnected(conn(1));
        assert_eq!(to(&tell(&mut s), conn(0)), [away(1, told)]);
    }
}

#[test]
fn a_seat_taken_over_from_its_own_connection_was_never_away() {
    let (rules, setup, _) = three();
    let mut s = hosted((&rules, &setup), OPTIONS, None, &[0, 1, 2]);
    s.disconnected(conn(2));
    tell(&mut s);
    // Blue's next connection takes the seat its first one still holds.
    let out = returns(&mut s, 1);
    let replaced = ServerMessage::Goodbye {
        reason: GoodbyeReason::Replaced,
    };
    assert_eq!(to(&out, conn(1)), [replaced]);
    assert_eq!(of_seats(&out, conn(0)), []);
    // It is told those away, whatever the first one was told.
    assert_eq!(of_seats(&out, again(1)), [away(2, None)]);
}

#[test]
fn a_seat_that_drops_and_joins_often_tells_each_once_and_leaves_nothing_behind() {
    let (rules, setup, _) = three();
    let mut s = hosted((&rules, &setup), OPTIONS, Some(300_000), &[0, 1, 2]);
    s.drain_entries().for_each(drop);
    let red = record(&s, RED);
    let mut holds = conn(1);
    for _ in 0..50 {
        s.disconnected(holds);
        let out = tell(&mut s);
        assert_eq!(out.len(), 2);
        assert_eq!(to(&out, conn(0)), [away(1, Some(300_000))]);
        let out = returns(&mut s, 1);
        assert_eq!(of_seats(&out, conn(0)), [back(1)]);
        assert_eq!(of_seats(&out, again(1)), []);
        holds = again(1);
    }
    assert_eq!(record(&s, RED), red);
    assert_eq!(s.drain_entries().count(), 0);
}

#[test]
fn a_hand_over_and_a_defeat_end_an_absence_by_their_own_events() {
    let (rules, setup, _) = doomed();
    let mut s = hosted((&rules, &setup), OPTIONS, Some(10_000), &[0, 1, 2]);
    // Both away, both told.
    s.disconnected(conn(1));
    s.disconnected(conn(2));
    let told = to(&tell(&mut s), conn(0));
    assert_eq!(told, [away(1, Some(10_000)), away(2, Some(10_000))]);
    // Tan is defeated while it is away: its event, no coming back, now or at its join.
    let out = step(&mut s, conn(0), end_turn(1));
    let beaten = |e: &GameEvent| matches!(e, GameEvent::PlayerDefeated { player: 2, .. });
    assert!(hears(&out, conn(0), beaten));
    assert_eq!(of_seats(&out, conn(0)), []);
    let out = returns(&mut s, 2);
    assert_eq!(of_seats(&out, conn(0)), []);
    assert_eq!(of_seats(&out, again(2)), [away(1, Some(10_000))]);
    // Nor is it away once it leaves again.
    s.disconnected(again(2));
    assert_eq!(tell(&mut s), []);
    // Blue's grace runs out: handed over, told by its event alone.
    let mut frames = Vec::new();
    s.elapse(10_000, &mut frames);
    let mut out = Vec::new();
    s.route(frames, &mut out);
    s.tell_presence(&mut out);
    let handed = |e: &GameEvent| *e == GameEvent::PlayerHandedOver { player: 1 };
    assert!(hears(&out, conn(0), handed));
    assert_eq!(of_seats(&out, conn(0)), []);
    assert_eq!(tell(&mut s), []);
}

#[test]
fn a_drop_in_a_battle_is_told_as_any_and_the_battle_waits() {
    let (rules, setup, replay) = three();
    let mut s = hosted((&rules, &setup), OPTIONS, Some(300_000), &[0, 1, 2]);
    let attack = ClientMessage::GameCommand {
        seq: 1,
        command: command(&replay.commands[0].1),
    };
    send(&mut s, conn(0), attack);
    let battle = |s: &GameSession<'_>| s.state().battle(RED).map(|b| b.owners());
    assert_eq!(battle(&s), Some([Some(RED), Some(BLUE)]));
    // The defender's connection is gone: the attacker and the third player are told alike.
    s.disconnected(conn(1));
    let out = tell(&mut s);
    for player in [0, 2] {
        assert_eq!(to(&out, conn(player)), [away(1, Some(300_000))]);
    }
    assert_eq!(battle(&s), Some([Some(RED), Some(BLUE)]));
    // It comes back into the battle.
    let out = returns(&mut s, 1);
    assert_eq!(of_seats(&out, conn(0)), [back(1)]);
    let joined = to(&out, again(1));
    assert!(
        matches!(&joined[1], ServerMessage::GameSnapshot { observation, .. } if observation.battle.is_some())
    );
}

#[test]
fn nothing_is_told_of_the_seats_while_the_game_is_paused_or_over_or_to_a_spectator() {
    let options = GameOptions {
        spectators: Spectators {
            limit: 1,
            open: true,
        },
        ..OPTIONS
    };
    let watcher = ConnId(750);
    let (rules, setup, _) = three();
    let mut s = hosted((&rules, &setup), options, None, &[0, 1, 2]);
    send(&mut s, watcher, ClientMessage::GameWatch { game: 9 });
    s.disconnected(conn(1));
    let out = tell(&mut s);
    assert_eq!((out.len(), to(&out, watcher).len()), (2, 0));
    // The host pauses: every connection leaves, nobody is told anything; the join that resumes
    // the game is told who is away.
    let out = step(&mut s, conn(0), ClientMessage::Pause { seq: 1 });
    assert!(s.paused());
    for conn in [conn(0), conn(2)] {
        assert_eq!(of_seats(&out, conn), []);
    }
    let out = returns(&mut s, 0);
    assert_eq!(of_seats(&out, again(0)), [away(1, None), away(2, None)]);
    // In-process the host holds every seat.
    let mut frames = Vec::new();
    let manifest = manifest(&rules, MAP);
    let mut own = GameSession::start(&rules, &setup, 1, manifest, OPTIONS, &mut frames).unwrap();
    assert_eq!(tell(&mut own), []);
}

#[test]
fn a_restored_game_tells_its_first_seat_the_others_away_with_their_graces_left() {
    let (rules, setup, _) = three();
    let game = (&rules, &setup);
    let mut s = hosted(game, OPTIONS, Some(300_000), &[0, 1, 2]);
    s.disconnected(conn(1));
    s.elapse(100_000, &mut Vec::new());
    s.flush_time();
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    // Restored, nobody there: nobody to tell. Red comes first: blue's stretch goes on, tan's
    // begins.
    let mut r = reopened(game, Some(300_000), &journal);
    assert_eq!(tell(&mut r), []);
    let out = returns(&mut r, 0);
    let told = [away(1, Some(200_000)), away(2, Some(300_000))];
    assert_eq!(of_seats(&out, again(0)), told);
    let out = returns(&mut r, 1);
    assert_eq!(of_seats(&out, again(0)), [back(1)]);
    assert_eq!(of_seats(&out, again(1)), [away(2, Some(300_000))]);
}

#[test]
fn the_hosts_role_passes_on_with_its_player_and_a_restore_has_it() {
    let (rules, setup, _) = three();
    let game = (&rules, &setup);
    let pause = |seq| ClientMessage::Pause { seq };
    let mut s = hosted(game, OPTIONS, None, &[0, 1, 2]);
    // Another seat's pause is an ask.
    let asks = |out: &[Outbound]| {
        (to(out, conn(0)).iter()).any(|m| matches!(m, ServerMessage::GamePauseAsked { .. }))
    };
    assert!(asks(&step(&mut s, conn(1), pause(1))) && !s.paused());
    // The host resigns while the next player is away: tan is told the role is blue's, after the
    // hand-over; the one who leaves nothing.
    s.disconnected(conn(1));
    tell(&mut s);
    let out = step(&mut s, conn(0), ClientMessage::Resign { seq: 2 });
    assert_eq!(of_seats(&out, conn(2)), [hosts(1)]);
    assert_eq!(to(&out, conn(2)).last(), Some(&hosts(1)));
    assert_eq!(of_seats(&out, conn(0)), []);
    assert_eq!(tell(&mut s), []);
    // Blue hears it at its join; tan's pause is an ask still, blue's pauses.
    let out = returns(&mut s, 1);
    assert_eq!(of_seats(&out, again(1)), [hosts(1)]);
    assert_eq!(of_seats(&out, conn(2)), [back(1)]);
    step(&mut s, conn(2), pause(3));
    assert!(!s.paused());
    let journal: Vec<GameEntry> = s.drain_entries().collect();
    step(&mut s, again(1), pause(4));
    assert!(s.paused());
    // Restored from the journal, which names no host: blue's again.
    let mut r = reopened(game, None, &journal);
    let out = returns(&mut r, 1);
    assert_eq!(of_seats(&out, again(1)), [away(2, None), hosts(1)]);
    step(&mut r, again(1), pause(5));
    assert!(r.paused());
}

#[test]
fn a_defeated_hosts_role_passes_on_past_the_last_player_to_the_first() {
    // Tan's seat was taken first: it hosts; the first End Turn's check defeats it.
    let (rules, setup, _) = doomed();
    let mut s = hosted((&rules, &setup), OPTIONS, None, &[2, 0, 1]);
    let out = step(&mut s, conn(0), end_turn(1));
    assert!(!s.over());
    for player in 0..3 {
        assert_eq!(of_seats(&out, conn(player)), [hosts(0)]);
    }
    // Red's defeat or hand-over in turn: the only one left hosts.
    let out = step(&mut s, conn(0), ClientMessage::Resign { seq: 2 });
    assert_eq!(of_seats(&out, conn(1)), [hosts(1)]);
    // The last human's ends the game: nobody is left to host it, and nothing is told.
    let out = step(&mut s, conn(1), ClientMessage::Resign { seq: 1 });
    assert!(s.over());
    assert_eq!(of_seats(&out, conn(2)), []);
    // An endless game goes on without a human: its role stays where it was.
    let manifest = manifest(&rules, MAP);
    let mut e =
        GameSession::reopen_endless(&rules, &setup, 1, manifest, OPTIONS, token, &[]).unwrap();
    for player in 0..3 {
        send(&mut e, conn(player), join(player, None));
    }
    for player in [0, 1] {
        let out = step(&mut e, conn(player), ClientMessage::Resign { seq: 1 });
        assert_eq!(of_seats(&out, conn(2)), [hosts(player + 1)]);
    }
    step(&mut e, conn(2), ClientMessage::Resign { seq: 1 });
    assert!(!e.over() && !e.seated());
}

#[test]
fn an_ended_game_awaits_the_seats_that_were_away_at_their_end() {
    // Red's only command ends the game while blue is away.
    let (rules, mut setup, replay) = one("goal-pickup-s1");
    setup.players[1].human = true;
    let goal = ClientMessage::GameCommand {
        seq: 1,
        command: command(&replay.commands[0].1),
    };
    let mut s = hosted((&rules, &setup), OPTIONS, None, &[0, 1]);
    s.disconnected(conn(1));
    assert_eq!(of_seats(&tell(&mut s), conn(0)), [away(1, None)]);
    assert!(!s.awaited());
    let out = step(&mut s, conn(0), goal.clone());
    assert!(s.over() && s.awaited());
    // After the end nothing is told of the seats: not red's leaving, not blue's coming.
    s.disconnected(conn(0));
    assert_eq!((of_seats(&out, conn(0)).len(), tell(&mut s).len()), (0, 0));
    assert!(s.awaited());
    // Blue's late join is answered as any: the game as it ended, its record with the end.
    let out = returns(&mut s, 1);
    let told = to(&out, again(1));
    assert!(matches!(
        told[0],
        ServerMessage::GameJoined { player: 1, .. }
    ));
    assert!(matches!(told[1], ServerMessage::GameSnapshot { .. }));
    assert!(record(&s, BLUE).contains("GameOver"));
    assert!(!s.awaited());
    s.disconnected(again(1));
    assert!(!s.awaited());
    // Everyone there at the end: nobody is awaited, whoever leaves after it.
    let mut s = hosted((&rules, &setup), OPTIONS, None, &[0, 1]);
    send(&mut s, conn(0), goal);
    s.disconnected(conn(1));
    assert!(s.over() && !s.awaited());
}

#[test]
fn a_defeated_player_is_awaited_only_if_it_was_away_at_its_defeat_and_a_handed_over_one_never() {
    let (rules, setup, _) = doomed();
    for (gone, awaited) in [(true, true), (false, false)] {
        let mut s = hosted((&rules, &setup), OPTIONS, None, &[0, 1, 2]);
        if gone {
            s.disconnected(conn(2));
        }
        send(&mut s, conn(0), end_turn(1));
        assert!(s.state().defeated(PlayerId::new(2)).is_some());
        s.disconnected(conn(2));
        // Red and blue resign: the last human's hand-over ends the game.
        for player in [0, 1] {
            send(&mut s, conn(player), ClientMessage::Resign { seq: 9 });
        }
        assert!(s.over());
        assert_eq!(s.awaited(), awaited);
    }
}
