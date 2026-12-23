//! A network game's saves as its session knows them (E24 M8, v167; `docs/epics/E24-design-m8.md`
//! §8.63): who may save and when, and what a join tells of it. The save itself is `h3-server`'s.

use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use h3_contracts::PlayerId;

use super::game_seats::{MAP, OPTIONS, join, send, to, token};
use super::game_session::duel;
use crate::map::game::manifest;
use crate::session::ConnId;
use crate::session::game::GameSession;
use crate::wire::game::GameReject;
use crate::wire::{ClientMessage, Refusal, ServerMessage};

/// The connections: the seats' and one without a seat.
const RED: ConnId = ConnId(1);
const BLUE: ConnId = ConnId(2);
const NONE: ConnId = ConnId(3);

/// The duel hosted for connections, saves kept or not.
fn session(saves: bool) -> GameSession<'static> {
    let (rules, setup) = duel();
    let session = GameSession::new(rules, &setup, 3, manifest(rules, MAP), OPTIONS, token).unwrap();
    session.named(vec!["Ann".to_string()], saves)
}

/// [`GameSession::may_save`] of `conn` as `name`, its request numbered 7: the player, and what was
/// told whom.
fn asks(
    s: &mut GameSession<'_>,
    conn: ConnId,
    name: &str,
) -> (Option<PlayerId>, Vec<(ConnId, ServerMessage)>) {
    let mut out = Vec::new();
    let player = s.may_save(conn, (7, name), &mut out);
    let told = [RED, BLUE, NONE].into_iter();
    let told = told.flat_map(|c| to(&out, c).into_iter().map(move |m| (c, m)));
    (player, told.collect())
}

fn rejected(n: u32, code: GameReject) -> ServerMessage {
    ServerMessage::GameRejected { n, seq: 7, code }
}

const fn refused(reason: Refusal) -> ServerMessage {
    ServerMessage::Refused { reason }
}

#[test]
fn any_seat_of_the_running_game_may_save_and_nobody_else_hears_it() {
    let mut s = session(true);
    let told = send(&mut s, RED, join(0, None));
    // The names by index, an unknown one empty, and whether it may be saved.
    let Some(ServerMessage::GameJoined { names, saves, .. }) = to(&told, RED).into_iter().next()
    else {
        panic!("not joined");
    };
    assert_eq!(
        (names, saves),
        (vec!["Ann".to_string(), String::new()], true)
    );
    // Before the start.
    let not_started = |n| rejected(n, GameReject::NotStarted {});
    let (player, told) = asks(&mut s, RED, "Friday");
    assert_eq!(player, None);
    assert_eq!(told.len(), 1);
    assert_eq!(
        (told[0].0, told[0].1 == not_started(2)),
        (RED, true),
        "{told:?}"
    );
    send(&mut s, BLUE, join(1, None));
    let before = (s.state().state_hash(), s.drain_entries().count());
    assert!(before.1 > 0);
    // In its turn and while it waits; a connection without a seat never.
    for (conn, player) in [(RED, 0), (BLUE, 1)] {
        assert_eq!(
            asks(&mut s, conn, "Friday"),
            (Some(PlayerId::new(player)), vec![])
        );
    }
    let unseated = rejected(0, GameReject::NotSeated {});
    assert_eq!(asks(&mut s, NONE, "Friday"), (None, vec![(NONE, unseated)]));
    for name in ["", "a\nb"] {
        let bad = (None, vec![(RED, refused(Refusal::BadName))]);
        assert_eq!(asks(&mut s, RED, name), bad);
    }
    assert_eq!(asks(&mut s, RED, &"x".repeat(61)).0, None);
    // Its own save alone is told it, numbered as asked or, the automatic one, not; one whose seat
    // nobody holds to nobody.
    let summary = super::wire::saved();
    let named = || (("9-1-1".to_string(), "ab".to_string()), summary.clone());
    let told = |s: &GameSession<'_>, seq| {
        let mut out = Vec::new();
        s.tell_saved(PlayerId::new(1), seq, named(), &mut out);
        (to(&out, RED), to(&out, BLUE))
    };
    for seq in [Some(7), None] {
        let (save, key) = named().0;
        let saved = ServerMessage::GameSaved {
            seq,
            save,
            key,
            summary: std::boxed::Box::new(summary.clone()),
        };
        assert_eq!(told(&s, seq), (vec![], vec![saved]));
    }
    s.disconnected(BLUE);
    assert_eq!(told(&s, None), (vec![], vec![]));
    // Nothing changed, no entry.
    assert_eq!(
        (s.state().state_hash(), s.drain_entries().count()),
        (before.0, 0)
    );
}

#[test]
fn a_game_without_saves_says_so_and_a_session_alone_makes_none() {
    let mut s = session(false);
    send(&mut s, RED, join(0, None));
    send(&mut s, BLUE, join(1, None));
    let off = (None, vec![(BLUE, refused(Refusal::SavesOff))]);
    assert_eq!(asks(&mut s, BLUE, "Friday"), off);
    // The save is the host's to make: asked of the session itself, none is made.
    let save = || ClientMessage::SaveGame {
        seq: 7,
        name: "Friday".to_string(),
    };
    assert_eq!(
        to(&send(&mut s, BLUE, save()), BLUE),
        [refused(Refusal::SavesOff)]
    );
    let mut s = session(true);
    send(&mut s, RED, join(0, None));
    send(&mut s, BLUE, join(1, None));
    assert_eq!(
        to(&send(&mut s, RED, save()), RED),
        [refused(Refusal::SaveFailed)]
    );
}
