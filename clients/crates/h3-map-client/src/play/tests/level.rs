//! A level-up's own time over the wire and the wait for another's (E24 M8 T6b3, design-m8 §8.38):
//! the viewer's level-up's clock read as the window reads it (its warnings by the turn timer's
//! schedule from its time), its run-out the server's default, the turn's timer held through it and
//! placed by the server's time left after; the attacker waiting for the defender's level-up, its
//! commands held, its turn's timer held.

use std::path::PathBuf;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_map_view::clock::{DuelSaid, DuelWarnings, Warning};
use h3_protocol::session::game::Clock;
use h3_protocol::wire::game::{Decision, Pos as WirePos};

use super::{CASTLE, MapFile, PEASANTS, fought_online, online_view, peasants, played_now};
use crate::hot_seat::tests::{hero, strike};
use crate::play::{Kept, Viewed};
use crate::remote::tests::{rules as host_rules, uploaded_clocked};
use crate::window::{Ended, Session as _};

/// The host's clock of these tests: a minute's turns and a minute's level-ups.
const CLOCK: Clock = Clock {
    turn_ms: Some(60_000),
    begin_ms: None,
    screen_ms: None,
    level_up_ms: Some(60_000),
    ..Clock::UNLIMITED
};

/// `viewed`'s own level-up's clock read at each of `times` as the window reads it, its warnings
/// polled (made at the first reading from its base): the warnings said.
fn level_warnings(
    viewed: &mut Viewed<'_, crate::remote::Remote>,
    warnings: &mut Option<DuelWarnings>,
    times: &[u64],
) -> Vec<DuelSaid> {
    let mut said = Vec::new();
    for &now in times {
        let clock = viewed.level_clock(now).unwrap();
        assert_eq!((clock.base, clock.running), (60_000, true));
        let w = warnings.get_or_insert_with(|| DuelWarnings::new(clock.base));
        said.extend(w.poll(clock.left, clock.running));
    }
    said
}

/// `viewed` ticked at `now` until its level-up's decision is gone (the server's default took it).
fn answered_by_default(viewed: &mut Viewed<'_, crate::remote::Remote>, now: u64, level: u8) {
    for _ in 0..500 {
        // Its turn runs on whatever pieces the server's frames came in.
        assert!(viewed.tick(now).unwrap());
        if !viewed.level_open(None, level) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!viewed.level_open(None, level));
}

/// The warnings of a minute's clock read as [`level_warnings`] reads them at 30.5 s, 50.5 s and
/// 58.5 s of it: "30 seconds", "9 seconds", "1 second".
const WARNED: [DuelSaid; 3] = [
    DuelSaid::Warning(Warning::Seconds(30)),
    DuelSaid::Warning(Warning::Seconds(9)),
    DuelSaid::Warning(Warning::Seconds(1)),
];

#[test]
fn the_own_level_up_s_time_warns_and_runs_out_the_turn_s_timer_held() {
    // E24 M8 T6b3 (design-m8 §8.38): Red's timed view (a minute's turns and level-ups) fights the
    // thousand Peasants at the host's 9 s to 49 s (T6a's battle: the turn's timer runs on through
    // it, 11 s left at its end). Its level-up holds the game: the turn's timer held with its 11 s,
    // the level-up's minute read as the window reads it warns "30 seconds", then "9 seconds" and
    // "1 second" as the view counts it down; the host's clock past it, the server's default
    // answers it (the computer's choice): the decision gone, the record's level-up taken with an
    // offer; the turn's timer runs again with its 11 s whole. The seat's record is the server's.
    let file = MapFile::with(
        "online-level-out",
        &peasants("[[13, 20]]", 1_000),
        &[PEASANTS],
    );
    let (mut online, _blue, host) = uploaded_clocked("online-level-out", &file.0, CLOCK);
    host.elapse(1, 0);
    let rules = host_rules();
    let (map, red) = (PathBuf::from("game 1"), PlayerId::new(0));
    let (ours, at) = hero(&online, red);
    let mut kept = Kept {
        clocked: (online.seat(red).unwrap().clocked(), 1_000),
        ..Kept::default()
    };
    let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    assert!(!viewed.turn_held() && viewed.level_clock(1_000).is_none());
    let north = WirePos { y: at.y - 1, ..at };
    host.elapse(1, 9_000);
    assert_eq!(viewed.walk(10_000, ours, vec![north]).unwrap(), None);
    let mut seat = viewed.shown_battle(10_000).unwrap();
    host.elapse(1, 49_000);
    fought_online(&mut viewed, &mut seat, 50_000);
    assert!(seat.over());
    assert!(viewed.returned(50_000).unwrap());
    assert_eq!(viewed.battle_ran(50_000), Some(40_000));
    let Some(Decision::LevelUp { level_up }) = viewed.decision() else {
        panic!("no level-up");
    };
    let (hero, level) = (level_up.hero, level_up.level);
    assert!(viewed.level_open(Some(hero), level) && !viewed.level_open(None, level + 1));
    // Another hero's of the same level is none of it (E24 M7's review, item 3).
    assert!(!viewed.level_open(Some(hero + 1), level));
    // The turn's timer held through the level-up, its 11 s kept.
    assert!(viewed.turn_held() && !viewed.level_wait());
    assert_eq!(viewed.turn_left(80_000), Some(11_000));
    // Its minute's warnings as the view counts it down from its reading at 50 s.
    let mut warnings = None;
    let times = [50_000, 80_500, 100_500, 108_500, 109_500];
    assert_eq!(level_warnings(&mut viewed, &mut warnings, &times), WARNED);
    // The host's clock past it: the server's default answers it.
    host.elapse(1, 109_000);
    answered_by_default(&mut viewed, 110_000, level_up.level);
    assert_eq!(viewed.decision(), None);
    assert_eq!(viewed.level_clock(110_000), None);
    let levels = played_now(&viewed).levels;
    assert!(
        levels
            .iter()
            .any(|l| l.up.level == level_up.level && l.chosen.is_some())
    );
    // The turn's timer runs again with its 11 s.
    assert!(!viewed.turn_held());
    assert_eq!(viewed.turn_left(110_000), Some(11_000));
    assert_eq!(viewed.turn_left(111_000), Some(10_000));
    assert_eq!(viewed.end_turn(111_000).unwrap(), Ended::Waits);
    let mut lines = Vec::new();
    crate::connect::checked(&mut online, &mut lines).unwrap();
    assert!(
        lines[0].starts_with("the seat's record: the server's, messages 1 to "),
        "{lines:?}"
    );
}

/// Red's hero on (5, 5) with `red`, Blue's two tiles east with `blue` and `experience`, both
/// human, each with a town far off.
fn duel_map(red: &str, blue: &str, experience: u32) -> String {
    format!(
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{{ at = [5, 5], class = 2, map_army = {red} }}, \
         {{ at = [7, 5], owner = 1, map_army = {blue}, experience = {experience} }}]\n\
         towns = [{{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }}, \
         {{ at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }}]\n\
         view = [0, 0, 0]\n"
    )
}

/// A host pass of `viewed`'s battle `seat`: the session's pass, the seat polled and, where it
/// `plays`, its turn struck.
fn pass(viewed: &mut Viewed<'_, crate::remote::Remote>, seat: &mut GameSeat, plays: bool) {
    let refused = viewed.serve(seat).unwrap();
    assert!(refused.is_empty(), "{refused:?}");
    seat.poll(0).unwrap();
    if plays && let Some((legal, _)) = seat.turn() {
        let command = strike(legal);
        seat.send(command).unwrap();
    }
}

#[test]
fn the_attacker_waits_through_the_defender_s_level_up_run_out() {
    // E24 M8 T6b3 (design-m8 §8.38): Red's Peasant attacks Blue's Angel (999 experience) after two
    // steps at the host's 9 s, both seats human, a minute's turns and level-ups. Blue's Angel
    // strikes first and wins: Blue's level-up (the Peasant's and the beaten hero's experience)
    // holds the game in Red's turn. Blue's waiting view (T6b2's defender) asks it with its time:
    // its warnings as the view counts it down; it idles, the host's clock past its minute: the
    // server's default answers it. Meanwhile Red's view waits for it: its turn shown (not passed),
    // no command of its sent (End Turn refused in the view), its turn's timer held with the 51 s
    // it had at the battle; after it Red's timer runs again with its 51 s and End Turn is taken.
    // Both records are the server's.
    let map = duel_map("[[0, 1]]", "[[12, 1]]", 999);
    let file = MapFile::with("online-wait", &map, &[CASTLE]);
    let (mut online, blue, host) = uploaded_clocked("online-wait", &file.0, CLOCK);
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
    let path = (1..=2).map(|dx| WirePos { x: at.x + dx, ..at }).collect();
    assert_eq!(red.walk(10_000, ours, path).unwrap(), None);
    let mut red_seat = red.shown_battle(10_000).unwrap();
    for _ in 0..1_000 {
        assert_ne!(defender.waited(10_000).unwrap(), Ended::Again);
        if defender.hot.fighting() == Some(blue_p) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut blue_seat = defender.shown_battle(10_000).unwrap();
    for _ in 0..2_000 {
        pass(&mut red, &mut red_seat, false);
        pass(&mut defender, &mut blue_seat, true);
        if red_seat.over() && blue_seat.over() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(red_seat.over() && blue_seat.over());
    // Red's turn held, not passed: the game waits for Blue's level-up.
    assert!(red.returned(11_000).unwrap());
    assert!(red.level_wait() && red.turn_held() && red.tick(11_000).unwrap());
    assert_eq!(red.level_clock(11_000), None);
    assert_eq!(red.turn_left(40_000), Some(51_000));
    let refused = Ended::Refused("the game waits for another player's level-up".into());
    assert_eq!(red.end_turn(12_000).unwrap(), refused);
    // Blue's waiting view asks its level-up with its time.
    assert!(defender.returned(11_000).unwrap());
    let Some(Decision::LevelUp { level_up }) = defender.decision() else {
        panic!("no level-up of Blue's");
    };
    assert!(!defender.turn_held() && !defender.level_wait());
    let mut warnings = None;
    let times = [11_000, 41_500, 61_500, 69_500, 70_500];
    assert_eq!(level_warnings(&mut defender, &mut warnings, &times), WARNED);
    // The host's clock past its minute: the server's default answers it.
    host.elapse(1, 70_000);
    answered_by_default(&mut defender, 71_000, level_up.level);
    assert_eq!(defender.level_clock(71_000), None);
    // Red's wait over: its timer runs again with its 51 s, End Turn taken.
    for _ in 0..500 {
        assert!(red.tick(71_000).unwrap());
        if !red.level_wait() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(!red.level_wait() && !red.turn_held());
    assert_eq!(red.turn_left(71_000), Some(51_000));
    assert_eq!(red.end_turn(72_000).unwrap(), Ended::Waits);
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
