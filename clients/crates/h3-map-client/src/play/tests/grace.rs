//! A server's timers wait for the view's screens (E24 M8, `docs/epics/E24-design-m8.md` §8.68; the
//! user, 2026-12-29), over the loopback: each side's in a battle between players, told as the battle's
//! screen takes its input, over a lost connection too; the turn's after it, once the map is back; a
//! level-up's as its dialog opens; the turn's while an asked ally's exchange screen is not open.

use std::path::PathBuf;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_map_view::clock::Linked;
use h3_protocol::session::game::{Allowance, Began, Clock, GameEntry};
use h3_protocol::wire::game::{Decision, GameCommand, Manage, Pos as WirePos};

use super::{
    CASTLE, MapFile, PEASANTS, attack, fought_online, links, online_view, peasants, trade,
};
use crate::hot_seat::tests::{hero, strike};
use crate::play::{Kept, Viewed};
use crate::remote::tests::{
    Loopback, rules as host_rules, uploaded_clocked, uploaded_three_clocked,
};
use crate::remote::{Online, Remote};
use crate::window::{Begun, Session as _, SideClock};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// A minute's turns and level-ups, half a minute a side in a battle between players, each of which
/// waits 15 s for its screen but the turn at its start.
const CLOCK: Clock = Clock {
    turn_ms: Some(60_000),
    begin_ms: None,
    screen_ms: Some(Clock::BEGIN_MS),
    level_up_ms: Some(60_000),
    battle: Some(Allowance {
        base_ms: 30_000,
        increment_ms: 0,
    }),
};

/// `player`'s seat read until its first view is told, its clock read at the view's 1 s.
fn kept(seat: &mut Online, player: PlayerId) -> Kept {
    for _ in 0..500 {
        seat.listen().unwrap();
        if seat.seat(player).is_some_and(|s| s.view.is_some()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Kept {
        clocked: (seat.seat(player).unwrap().clocked(), 1_000),
        ..Kept::default()
    }
}

/// The words in `host`'s journal, in order.
fn words(host: &Loopback) -> Vec<(PlayerId, Began)> {
    let begun = |entry: GameEntry| match entry {
        GameEntry::Begun(player, began) => Some((player, began)),
        _ => None,
    };
    host.journal(1).into_iter().filter_map(begun).collect()
}

/// `step` until `until` holds.
fn until(mut step: impl FnMut(), mut until: impl FnMut() -> bool) {
    for _ in 0..1_000 {
        step();
        if until() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("it never came");
}

/// A pass of the battle `seat` in `viewed` at its `now`: its side's clock.
fn passed(viewed: &mut Viewed<'_, Remote>, seat: &mut GameSeat, now: u64) -> SideClock {
    assert_eq!(viewed.serve(seat).unwrap(), Vec::<String>::new());
    seat.poll(0).unwrap();
    let attacker = seat.seat() == h3_protocol::wire::Seat::Attacker;
    viewed.side_clock(now, attacker).unwrap()
}

const fn side(left: u32, running: bool) -> SideClock {
    SideClock {
        base: 30_000,
        left,
        running,
    }
}

#[test]
fn each_side_s_time_and_the_turn_s_after_the_battle_wait_for_the_screens() {
    // Red's two Angels, first to act, attack Blue's twenty Pikemen.
    let file = MapFile::with("grace-duel", &attack("[[12, 2]]", "[[0, 20]]"), &[CASTLE]);
    let (mut online, blue, host) = uploaded_clocked("grace-duel", &file.0, CLOCK);
    host.elapse(1, 0);
    let (mut blue, rules, map) = (blue.seated(), host_rules(), PathBuf::from("game 1"));
    let (mut kept_red, mut kept_blue) = (kept(&mut online, RED), kept(&mut blue, BLUE));
    let ours = hero(&online, RED);
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept_red);
    let mut defender = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
    let (mut red_seat, mut blue_seat) = super::duel::met(&mut red, &mut defender, ours, &host);
    // Neither screen there: the battle's time stands in both windows, the turn's too.
    host.elapse(1, 19_000);
    for _ in 0..10 {
        assert_eq!(passed(&mut red, &mut red_seat, 40_000), side(30_000, false));
        let theirs = passed(&mut defender, &mut blue_seat, 40_000);
        assert_eq!(theirs, side(30_000, false));
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(red.turn_held() && red.turn_left(40_000) == Some(51_000));
    // Blue's screen begins as its connection is lost: said once it is back; its side is not to act.
    host.cut(*host.seats().last().unwrap());
    let mut lost = Vec::new();
    until(
        || {
            passed(&mut defender, &mut blue_seat, 40_000);
            lost.extend(links(&mut defender));
            if lost == [Linked::Lost] && !blue_seat.over() {
                blue_seat.begin();
            }
        },
        || words(&host).contains(&(BLUE, Began::Battle)),
    );
    assert_eq!(passed(&mut red, &mut red_seat, 40_000), side(30_000, false));
    // Red's: its half minute runs from there in both windows.
    red_seat.begin();
    until(
        || assert!(passed(&mut red, &mut red_seat, 40_000).left == 30_000),
        || words(&host).len() == 2,
    );
    let mut time = side(30_000, false);
    for _ in 0..1_000 {
        time = passed(&mut red, &mut red_seat, 40_000);
        if time.running {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(time, side(30_000, true));
    assert_eq!(passed(&mut red, &mut red_seat, 41_000), side(29_000, true));
    assert_eq!(words(&host), [(BLUE, Began::Battle), (RED, Began::Battle)]);
    // Fought to its end.
    for _ in 0..4_000 {
        let sides = [(&mut red, &mut red_seat), (&mut defender, &mut blue_seat)];
        for (view, seat) in sides {
            assert_eq!(view.serve(seat).unwrap(), Vec::<String>::new());
            seat.poll(0).unwrap();
            if let Some((legal, _)) = seat.turn() {
                let command = strike(legal);
                seat.send(command).unwrap();
            }
        }
        if red_seat.over() && blue_seat.over() {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(red_seat.over() && blue_seat.over());
    // The result window open, the host's clock runs on: nothing of the turn's 51 s.
    host.elapse(1, 25_000);
    assert!(red.returned(50_000).unwrap());
    assert_eq!(red.battle_ran(50_000), Some(0));
    assert!(red.turn_held() && red.turn_left(60_000) == Some(51_000));
    // The map back: said once for all the passes, the timer runs from there.
    for _ in 0..3 {
        red.begun(Begun::Map);
    }
    until(
        || assert!(red.tick(60_000).unwrap()),
        || words(&host).contains(&(RED, Began::Turn)),
    );
    for _ in 0..1_000 {
        assert!(red.tick(60_000).unwrap());
        if !red.turn_held() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(!red.turn_held());
    assert_eq!(red.turn_left(61_000), Some(50_000));
    red.begun(Begun::Map);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(words(&host).len(), 3);
    // The defender's battle was on Red's turn: its own turn's start later that day is no battle's end.
    assert_eq!((red.kept.fought, defender.kept.fought), (Some(1), None));
}

#[test]
fn a_level_up_s_time_starts_as_its_dialog_opens() {
    let map = peasants("[[13, 20]]", 1_000);
    let file = MapFile::with("grace-level", &map, &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_clocked("grace-level", &file.0, CLOCK);
    host.elapse(1, 0);
    let (rules, map) = (host_rules(), PathBuf::from("game 1"));
    let (ours, at) = hero(&online, RED);
    let mut kept = kept(&mut online, RED);
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(red.tick(1_000).unwrap());
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(red.walk(1_000, ours, vec![north]).unwrap(), None);
    let mut seat = red.shown_battle(1_000).unwrap();
    // A battle against monsters has no time of its own: its word begins nothing.
    seat.begin();
    fought_online(&mut red, &mut seat, 2_000);
    assert!(red.returned(2_000).unwrap());
    let Some(Decision::LevelUp { level_up }) = red.decision() else {
        panic!("no level-up");
    };
    // The result window and the walk's end still show: its minute stands.
    host.elapse(1, 9_000);
    assert!(red.tick(10_000).unwrap());
    let stands = red.level_clock(20_000).unwrap();
    assert_eq!((stands.left, stands.running), (60_000, false));
    red.begun(Begun::Map);
    assert_eq!(words(&host), []);
    // The dialog open.
    for _ in 0..3 {
        red.begun(Begun::LevelUp);
    }
    for _ in 0..1_000 {
        assert!(red.tick(20_000).unwrap());
        if red.level_clock(20_000).unwrap().running {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let runs = red.level_clock(21_000).unwrap();
    assert_eq!((runs.left, runs.running), (59_000, true));
    assert_eq!(words(&host), [(RED, Began::LevelUp)]);
    assert!(red.level_open(Some(level_up.hero), level_up.level));
}

#[test]
fn the_turn_s_time_stands_while_an_asked_ally_has_no_exchange_screen() {
    let file = MapFile::with("grace-trade", trade::ALLY, &[CASTLE]);
    let (mut online, [blue, _tan], host) = uploaded_three_clocked("grace-trade", &file.0, CLOCK);
    host.elapse(1, 0);
    let (mut blue, rules, map) = (blue.seated(), host_rules(), PathBuf::from("game 1"));
    let (mut kept_red, mut kept_blue) = (kept(&mut online, RED), kept(&mut blue, BLUE));
    let (knight, at) = hero(&online, RED);
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept_red);
    let mut other = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
    let step = vec![WirePos { x: at.x + 1, ..at }];
    assert_eq!(red.walk(1_000, knight, step).unwrap(), None);
    // Red asks Blue, who watches the walks missed: Red's time stands, 10 s of it.
    let pass = GameCommand::Manage {
        manage: Manage::Pass {},
    };
    assert_eq!(red.command(1_000, pass).unwrap(), None);
    host.elapse(1, 10_000);
    assert!(red.tick(11_000).unwrap());
    assert_eq!(red.turn_left(12_000), Some(60_000));
    for _ in 0..1_000 {
        other.waited(2_000).unwrap();
        if other.trade_due().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    // Blue's exchange screen opens.
    other.trade_shown(true);
    until(
        || assert!(red.tick(12_000).unwrap()),
        || words(&host) == [(BLUE, Began::Meeting)],
    );
    for _ in 0..1_000 {
        assert!(red.tick(12_000).unwrap());
        if red.turn_left(13_000) == Some(59_000) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("Red's time never ran");
}
