//! A seat that leaves its game (E24 M8 T8b, `docs/epics/E24-design-m8.md` §8.50 step b1), on the
//! loopback host: resigned, paused, left with its token good, by its calls and by a headless
//! session's flags, its token kept in a file and taken from it.

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_protocol::wire::game::GameReject;
use h3_protocol::wire::{GoodbyeReason, ServerMessage};

use super::{
    Ask, Dial, Game, Loopback, OFFER, Online, Pausing, Remote, SILENCE, host, hosted_pair, hosts,
    lock, options, scratch, spawned,
};
use crate::host::Host as _;
use crate::leaving::{Seat, Seats};
use crate::remote::{Gone, Presence};

/// `seat`'s frames read until `player` is a human in its view no more (a few seconds at most).
fn handed_over(seat: &mut Online, player: PlayerId) {
    let me = seat.host().player();
    for _ in 0..500 {
        seat.listen().unwrap();
        let view = seat.seat(me).and_then(|s| s.view.as_ref());
        if view.is_some_and(|v| !v.players[player.index()].human) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("player {} is still a human", player.raw());
}

#[test]
fn a_seat_resigned_is_the_computer_s_at_once_and_dialed_no_more() {
    let (mut red, blue, _shared) = hosted_pair("resign", None);
    let mut blue = blue.seated();
    assert_eq!(red.host().resign().unwrap(), None);
    assert_eq!(red.gone(), Some(&Gone::HandedOver));
    // What came with it is told the seat first, then the seat's end.
    assert!(red.listen().is_err());
    let own = red.seat(PlayerId::new(0)).and_then(|s| s.view.as_ref());
    assert!(!own.unwrap().players[0].human);
    assert!(red.host().resign().is_err() && red.host().pause().is_err());
    red.host().part();
    assert_eq!(red.gone(), Some(&Gone::HandedOver));
    // The other seat is told, and plays on.
    handed_over(&mut blue, PlayerId::new(0));
    assert_eq!(blue.gone(), None);
}

#[test]
fn a_pause_is_the_host_s_and_another_seat_s_an_ask() {
    let (mut red, blue, _shared) = hosted_pair("pause", None);
    let mut blue = blue.seated();
    assert_eq!(blue.host().pause().unwrap(), Pausing::Asked);
    // Asked again before the first ask was told the seat: its own answer.
    let again = Pausing::Refused(GameReject::AlreadyAsked {});
    assert_eq!(blue.host().pause().unwrap(), again);
    blue.listen().unwrap();
    // The host's own: every seat told goodbye, none dialed again (a join would resume the game).
    assert_eq!(red.host().pause().unwrap(), Pausing::Paused);
    assert_eq!(red.gone(), Some(&Gone::Paused));
    assert!(red.listen().is_err());
    for _ in 0..500 {
        if blue.listen().is_err() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(blue.gone(), Some(&Gone::Paused));
}

/// What `seat` is told of the others' seats until something comes (a few seconds at most).
fn attended(seat: &mut Online) -> Vec<Presence> {
    for _ in 0..500 {
        seat.listen().unwrap();
        let told = seat.host().presence();
        if !told.is_empty() {
            return told;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the seat was told nothing");
}

#[test]
fn a_seat_is_told_the_other_s_away_and_back_and_the_host_once() {
    // Step b7's half (v157): without a grace, then with one; a re-join is told it anew.
    let (mut red, blue, shared) = hosted_pair("away", None);
    let blue_p = PlayerId::new(1);
    let token = blue.token().map(str::to_owned);
    let address = blue.address().to_owned();
    let pins = scratch("away-again").join("pins.txt");
    let dial = |ask, player, token| Dial {
        address: &address,
        ask,
        player,
        computers: &[],
        token,
        name: "tester",
        pins: &pins,
    };
    let ask = Ask::Join(1);
    let away = |grace_ms| Presence::Away {
        player: blue_p,
        grace_ms,
    };
    blue.part();
    assert_eq!(attended(&mut red), [away(None)]);
    let blue = Remote::join(&dial(&ask, 1, token.as_deref()), &mut Vec::new()).unwrap();
    assert_eq!(attended(&mut red), [Presence::Back(blue_p)]);
    assert_eq!(blue.presence(), []);
    let mut held = lock(&shared);
    held.games
        .get_mut(&1)
        .unwrap()
        .hand_over_after(Some(300_000));
    drop(held);
    blue.part();
    assert_eq!(attended(&mut red), [away(Some(300_000))]);
    let again = red.host().token().map(str::to_owned);
    let dial = dial(&ask, 0, again.as_deref());
    red.rejoin(&dial, &mut Vec::new()).unwrap();
    assert_eq!(attended(&mut red), [away(Some(300_000))]);
    // The host's role once, however often it is told.
    let hosts = |player| ServerMessage::GameHost { player };
    for message in [hosts(1), hosts(1), hosts(0)] {
        red.host().attend(&message);
    }
    let told = [1, 0].map(|p| Presence::Host(PlayerId::new(p)));
    assert_eq!(red.host().presence(), told);
}

#[test]
fn a_seat_that_left_is_taken_again_by_its_token() {
    let (address, shared) = host();
    let pins = scratch("left").join("pins.txt");
    let ask = Ask::Offer(OFFER.to_owned());
    let dial = Dial {
        address: &address,
        ask: &ask,
        player: 0,
        computers: &[1],
        token: None,
        name: "tester",
        pins: &pins,
    };
    let red = Remote::join(&dial, &mut Vec::new()).unwrap();
    let token = red.token().map(str::to_owned);
    red.part();
    assert_eq!(red.gone(), Some(&Gone::Closed(GoodbyeReason::Left)));
    assert!(!red.down() && red.news().is_empty());
    let host = Loopback(shared);
    let emptied = || {
        for _ in 0..500 {
            if host.seats().is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(host.seats().is_empty());
    };
    emptied();
    let ask = Ask::Join(1);
    let dial = Dial {
        ask: &ask,
        token: token.as_deref(),
        computers: &[],
        ..dial
    };
    let again = Remote::join(&dial, &mut Vec::new()).unwrap();
    assert_eq!(
        (again.player(), again.address()),
        (PlayerId::new(0), &*address)
    );
    assert!(again.wait(SILENCE).unwrap());
    // Left again with nothing waited for (E24 M8, the shell's after play): gone at once here, the
    // server told all the same.
    again.part_at_once();
    assert_eq!(again.gone(), Some(&Gone::Closed(GoodbyeReason::Left)));
    emptied();
    again.part_at_once();
}

#[test]
fn a_headless_seat_leaves_and_comes_back_by_the_token_kept_then_resigns() {
    let (address, shared) = host();
    let dir = scratch("sessions");
    // Blue's seat leaves on day 2, its token kept; Red plays on to day 4.
    let red = spawned(options(&address, Game::Offer(OFFER.to_owned()), 0, &dir, 3));
    hosts(&shared, 1);
    let mut away = options(&address, Game::Join(1), 1, &dir, 9);
    away.leave = Some(2);
    let (done, lines) = spawned(away.clone()).join().unwrap();
    let done = done.unwrap();
    assert!(lines.contains(&"day 2: left".to_owned()), "{lines:?}");
    assert_eq!(done.day, 2);
    let seats = Seats::at(dir.join("seats-1.toml"));
    let kept = seats.token(&address, 1, 1).unwrap();
    assert_eq!(kept, done.token);
    assert!(kept.is_some());
    // The token's file is read without `--token`; at its next turn it resigns.
    away.leave = None;
    away.resign = Some(2);
    away.record = Some(dir.join("blue.jsonl"));
    let (done, lines) = spawned(away.clone()).join().unwrap();
    assert!(lines.contains(&"day 2: resigned".to_owned()), "{lines:?}");
    assert!(PathBuf::from(away.record.as_ref().unwrap()).exists());
    assert_eq!(done.unwrap().turns, 0);
    assert_eq!(seats.read().unwrap(), []);
    // The host's computer has no turn here: Red's days go on.
    let (red, lines) = red.join().unwrap();
    assert!(red.is_ok(), "{red:?}: {lines:?}");
    // A token of a game the server knows no more is forgotten, the join then tried as a new one.
    let stray = Seat {
        address: address.clone(),
        game: 7,
        player: 1,
        token: "none".to_owned(),
        name: "tester".to_owned(),
    };
    seats.keep(stray).unwrap();
    away.game = Game::Join(7);
    let (done, lines) = spawned(away).join().unwrap();
    assert_eq!(done.unwrap_err(), "refused: NoSuchGame");
    let told = "the seat's token kept takes nothing: refused: NoSuchGame";
    assert!(lines.contains(&told.to_owned()), "{lines:?}");
    assert_eq!(seats.read().unwrap(), []);
}
