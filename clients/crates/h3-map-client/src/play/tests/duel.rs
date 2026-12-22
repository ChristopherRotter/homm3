//! Two humans' battle over the wire in both views (E24 M8 T6b2, design-m8 §8.37): the attacker's
//! turn's timer stopped through it, the defender's box-less battle on another human's walk, each
//! side's chess clock read as the window reads it (its warnings and its run-out).

use std::path::PathBuf;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_map_view::clock::{DuelSaid, DuelWarnings, Warning};
use h3_protocol::wire::Seat;
use h3_protocol::wire::game::Pos as WirePos;

use super::{CASTLE, MapFile, attack, online_view, played_now, waited_on};
use crate::hot_seat::tests::{hero, strike};
use crate::play::{Kept, Viewed};
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::{Ended, Session as _, SideClock};

/// A host pass of `viewed`'s battle `seat` at the view's `now` as the window makes it (E24 M8
/// T6b2): the session's pass, the side's clock read and its warnings polled (made at the first
/// reading from the allowance's base), the seat polled and, where it `plays`, its turn struck.
fn duel_pass(
    viewed: &mut Viewed<'_, crate::remote::Remote>,
    seat: &mut GameSeat,
    now: u64,
    (warnings, plays): (&mut Option<DuelWarnings>, bool),
) -> (Option<SideClock>, Option<DuelSaid>) {
    let refused = viewed.serve(seat).unwrap();
    assert!(refused.is_empty(), "{refused:?}");
    let side = viewed.side_clock(now, seat.seat() == Seat::Attacker);
    let said = side.and_then(|c| {
        let w = warnings.get_or_insert_with(|| DuelWarnings::new(c.base));
        w.poll(c.left, c.running)
    });
    seat.poll(0).unwrap();
    if plays && let Some((legal, _)) = seat.turn() {
        let command = strike(legal);
        seat.send(command).unwrap();
    }
    (side, said)
}

#[test]
fn two_humans_battle_in_both_views_the_idle_side_warned_then_played_out() {
    // E24 M8 T6b2 (design-m8 §8.37): Red's two Angels walk two steps east at the host's 9 s and
    // attack Blue's twenty Pikemen, both seats human, the turns a minute. Red's turn's timer stops
    // with the battle (51 s left, SRV-Q32); Blue's waiting view holds the battle on Red's walk (no
    // box, no cover). Red plays at once, Blue idles: Blue's clock (three minutes) warns by the turn
    // timer's schedule as Blue's view counts it down between the server's tellings, then the host's
    // clock runs it out: the server's computer plays Blue's side, Blue's view says so once. Red
    // wins; its turn's timer resumed with its 51 s whole, nothing of the battle's taken. Blue's
    // record ends the defended battle with its hero off; Blue's view waits on to its turn. Both
    // records are the server's.
    let file = MapFile::with("online-duel", &attack("[[12, 2]]", "[[0, 20]]"), &[CASTLE]);
    let (mut online, blue, host) = uploaded_pair("online-duel", &file.0, Some(60_000));
    host.elapse(1, 0);
    let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
    let mut blue = blue.seated();
    for _ in 0..500 {
        blue.listen().unwrap();
        if blue.seat(blue_p).and_then(|s| s.view.as_ref()).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (ours, at) = hero(&online, red_p);
    let mut kept_red = Kept {
        clocked: (online.seat(red_p).unwrap().clocked(), 1_000),
        ..Kept::default()
    };
    let mut kept_blue = Kept {
        clocked: (blue.seat(blue_p).unwrap().clocked(), 1_000),
        ..Kept::default()
    };
    let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
    let mut defender = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
    assert!(red.tick(1_000).unwrap());
    assert!(defender.waits() && defender.tick(1_000).unwrap());
    host.elapse(1, 9_000);
    let path = (1..=3).map(|dx| WirePos { x: at.x + dx, ..at }).collect();
    assert_eq!(red.walk(10_000, ours, path).unwrap(), None);
    // The battle's clocks told: Red's turn's timer stopped with what it had left.
    for _ in 0..500 {
        assert!(red.tick(10_000).unwrap());
        if red.hot.seat(red_p).and_then(|s| s.clock?.battle).is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(red.turn_left(30_000), Some(51_000));
    let mut red_seat = red.shown_battle(10_000).unwrap();
    assert_eq!(red_seat.seat(), Seat::Attacker);
    // Blue's waiting view holds the battle on Red's walk, after its two steps.
    for _ in 0..1_000 {
        assert_ne!(defender.waited(10_000).unwrap(), Ended::Again);
        if defender.hot.fighting() == Some(blue_p) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let played = played_now(&defender);
    let defended = played.defended.last().unwrap().clone();
    assert_eq!((defended.player, defended.winner), (0, None));
    let other = played
        .others
        .iter()
        .find(|o| o.turn == defended.turn)
        .unwrap();
    let walk = &other.walks[defended.walk.unwrap()];
    assert!(other.open && defended.moves == walk.ends.len() && defended.moves > 0);
    let mut blue_seat = defender.shown_battle(10_000).unwrap();
    assert_eq!(blue_seat.seat(), Seat::Defender);
    // Red's first command at once: Red's clock stopped with its increment, Blue's running, its
    // turn shown.
    let (mut red_warned, mut blue_warned) = (None, None);
    let (mut red_said, mut blue_said) = (Vec::new(), Vec::new());
    let mut clocks = (None, None);
    for _ in 0..2_000 {
        let (r, said) = duel_pass(&mut red, &mut red_seat, 10_000, (&mut red_warned, true));
        red_said.extend(said);
        let (b, said) = duel_pass(
            &mut defender,
            &mut blue_seat,
            10_000,
            (&mut blue_warned, false),
        );
        blue_said.extend(said);
        clocks = (r, b);
        // Blue's turn shown (its targets come): the human's to play.
        let shown = blue_seat.turn().is_some();
        if r.is_some_and(|c| !c.running) && b.is_some_and(|c| c.running) && shown {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let side = |left, running| {
        Some(SideClock {
            base: 180_000,
            left,
            running,
        })
    };
    assert_eq!(clocks, (side(190_000, false), side(180_000, true)));
    // Blue idle: its view counts its clock down by its own clock between the server's tellings.
    for now in [11_000, 56_000, 146_000, 181_000, 188_500, 190_000] {
        let (_, said) = duel_pass(
            &mut defender,
            &mut blue_seat,
            now,
            (&mut blue_warned, false),
        );
        blue_said.extend(said);
    }
    let seconds = |s| DuelSaid::Warning(Warning::Seconds(s));
    let warned = [
        DuelSaid::Warning(Warning::Minutes(22)),
        seconds(44),
        seconds(9),
        seconds(1),
    ];
    assert_eq!(blue_said, warned);
    // The host's clock past Blue's three minutes: the server's computer plays Blue's side.
    host.elapse(1, 190_000);
    for _ in 0..4_000 {
        let (_, said) = duel_pass(&mut red, &mut red_seat, 200_000, (&mut red_warned, true));
        red_said.extend(said);
        let (b, said) = duel_pass(
            &mut defender,
            &mut blue_seat,
            200_000,
            (&mut blue_warned, false),
        );
        blue_said.extend(said);
        if said.is_some() {
            assert_eq!(b, side(0, false));
        }
        if red_seat.over() && blue_seat.over() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(red_seat.over() && blue_seat.over());
    assert_eq!(red_said, []);
    assert_eq!(blue_said[..warned.len()], warned);
    assert_eq!(blue_said[warned.len()..], [DuelSaid::Out]);
    // Red's turn runs on, its timer resumed with its 51 s whole.
    assert!(red.returned(200_000).unwrap());
    assert_eq!(red.battle_ran(200_000), Some(0));
    assert_eq!(red.turn_left(200_000), Some(51_000));
    assert_eq!(red.side_clock(200_000, true), None);
    // Blue's view waits on: no turn's time; its record ends the battle with its hero off.
    assert!(!defender.returned(200_000).unwrap());
    assert_eq!(defender.battle_ran(200_000), None);
    let played = played_now(&defender);
    let ended = played
        .defended
        .iter()
        .find(|d| d.started == defended.started)
        .unwrap();
    assert_eq!((ended.winner, ended.lost.len()), (Some(0), 1));
    // Red's End Turn: Blue's view waits on to its turn.
    assert_eq!(red.end_turn(201_000).unwrap(), Ended::Waits);
    waited_on(&mut defender, 202_000);
    drop((red, defender));
    for seat in [&mut online, &mut blue] {
        let mut lines = Vec::new();
        crate::connect::checked(seat, &mut lines).unwrap();
        assert!(
            lines[0].starts_with("the seat's record: the server's, messages 1 to "),
            "{lines:?}"
        );
    }
}
