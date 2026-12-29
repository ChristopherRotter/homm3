//! A walk of the viewer's streamed step by step in play (E24's last task, L7, `MCL-STUB-24` lifted;
//! `docs/epics/E24-design-last.md` §9.73): on this machine each step taken as it is asked, the turn's
//! clock standing meanwhile; over a server by its clock, looked for and stopped without a wait.

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{GameCommand, Pos as WirePos};

use super::{MapFile, online_view, viewed};
use crate::host::Host;
use crate::hot_seat::tests::hero;
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::{Hosting, Kept, Strode, Viewed, begin};
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::Session as _;

/// Red's hero with a clear way east, Blue's out of its sight.
const TWO: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [5, 5], class = 2 }, { at = [30, 30], owner = 1 }]\n\
    view = [0, 0, 0]\n";

/// The tiles east of `at` up to the column `x`.
fn east(at: WirePos, x: u16) -> Vec<WirePos> {
    (at.x + 1..=x).map(|x| WirePos { x, ..at }).collect()
}

fn column<H: Host>(viewed: &Viewed<'_, H>) -> u16
where
    crate::hot_seat::Seats<H>: Hosting,
{
    hero(viewed.hot, viewed.player).1.x
}

#[test]
fn a_walk_on_this_machine_takes_each_step_as_it_is_asked() {
    let file = MapFile::new("walks-here", TWO);
    let rules = h3_battle_client::maps::rules().unwrap();
    let red = PlayerId::new(0);
    // Its turn a minute long, or unlimited.
    for duration in [0, UNLIMITED] {
        let game = begin(&file.0, None, (0, duration), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, at) = hero(&hot, red);
        let mut kept = Kept::default();
        let limit = (duration != UNLIMITED).then_some(60_000);
        let mut viewed = viewed(&mut hot, (&game, &rules), red, limit, &mut kept);
        assert!(viewed.tick(0).unwrap());
        let refused = viewed.walk_off(100, (ours, east(at, 10)), 150).unwrap();
        assert_eq!((refused, column(&viewed)), (None, 6));
        // Nothing of it comes by itself, whatever the clock.
        let read = viewed.last_told();
        assert_eq!(viewed.stride(read, None).unwrap(), Strode::Waits);
        assert!(viewed.tick(70_000).unwrap());
        assert_eq!((viewed.last_told(), column(&viewed)), (read, 6));
        // Asked: one step, whole.
        let Strode::On(told) = viewed.stride(read, Some(false)).unwrap() else {
            panic!("a step");
        };
        assert_eq!(column(&viewed), 7);
        assert!(matches!(told.last(), Some(ServerMessage::GameTurn { .. })));
        // Its stop: over where it stands.
        let read = viewed.last_told();
        assert_eq!(viewed.stride(read, Some(true)).unwrap(), Strode::Over);
        assert_eq!((column(&viewed), viewed.decision()), (7, None));
        // The turn whose time ran out in it ends after it, as the original's loop reads no clock.
        assert_eq!(viewed.tick(70_010).unwrap(), limit.is_none());
        if limit.is_some() {
            continue;
        }
        // On from there, to its end.
        let way = east(hero(viewed.hot, red).1, 9);
        assert_eq!(viewed.walk_off(70_100, (ours, way), 20).unwrap(), None);
        let read = viewed.last_told();
        assert_eq!(viewed.stride(read, Some(false)).unwrap(), Strode::Over);
        assert_eq!(column(&viewed), 9);
        // One step is the whole move: nothing to stop.
        let way = east(hero(viewed.hot, red).1, 10);
        assert_eq!(viewed.walk_off(70_200, (ours, way), 150).unwrap(), None);
        assert_eq!((column(&viewed), viewed.decision()), (10, None));
        // A step no walk waits for is refused.
        assert!(viewed.stride(read, Some(false)).is_err());
    }
}

/// `viewed`'s walk looked for until something is told past `read`.
fn looked(viewed: &mut Viewed<'_, crate::remote::Remote>, read: u32) -> Strode {
    for _ in 0..1_000 {
        let strode = viewed.stride(read, None).unwrap();
        if strode != Strode::Waits {
            return strode;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("nothing told");
}

#[test]
fn a_server_steps_a_walk_on_its_clock_and_its_stop_is_not_waited_for() {
    let file = MapFile::new("walks-there", TWO);
    let (mut online, _blue, host) = uploaded_pair("walks-there", &file.0, None);
    let red = PlayerId::new(0);
    let (ours, at) = hero(&online, red);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    host.elapse(1, 0);
    let refused = viewed.walk_off(0, (ours, east(at, 11)), 150).unwrap();
    assert_eq!((refused, column(&viewed)), (None, 6));
    // Not before its pace.
    let read = viewed.last_told();
    host.elapse(1, 149);
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(viewed.stride(read, None).unwrap(), Strode::Waits);
    host.elapse(1, 150);
    assert!(matches!(looked(&mut viewed, read), Strode::On(_)));
    assert_eq!(column(&viewed), 7);
    // A step taken before the stop reached the server is walked: told, then the stop's end.
    let read = viewed.last_told();
    host.elapse(1, 300);
    let first = viewed.stride(read, Some(true)).unwrap();
    let mut strode = first;
    let mut read = read;
    while strode != Strode::Over {
        if matches!(strode, Strode::On(_)) {
            read = viewed.last_told();
        }
        strode = looked(&mut viewed, read);
    }
    assert_eq!((column(&viewed), viewed.decision()), (8, None));
    host.elapse(1, 10_000);
    std::thread::sleep(Duration::from_millis(30));
    // A stop come late is refused, nothing changed: the seat plays on.
    let read = viewed.last_told();
    viewed.stride(read, Some(true)).unwrap();
    let way = east(hero(viewed.hot, red).1, 9);
    assert_eq!(viewed.walk_off(20_000, (ours, way), 150).unwrap(), None);
    assert_eq!(column(&viewed), 9);
    let refused = viewed.hot.play(red, GameCommand::EndTurn {}).unwrap();
    assert_eq!(refused, None);
}

#[test]
fn a_server_s_turn_that_runs_out_in_a_walk_ends_it_where_the_hero_stands() {
    let file = MapFile::new("walks-late", TWO);
    let (mut online, _blue, host) = uploaded_pair("walks-late", &file.0, Some(60_000));
    let red = PlayerId::new(0);
    let (ours, at) = hero(&online, red);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    host.elapse(1, 0);
    host.elapse(1, 59_800);
    let refused = viewed.walk_off(59_800, (ours, east(at, 11)), 150).unwrap();
    assert_eq!(refused, None);
    let read = viewed.last_told();
    host.elapse(1, 59_950);
    assert!(matches!(looked(&mut viewed, read), Strode::On(_)));
    let read = viewed.last_told();
    host.elapse(1, 60_100);
    assert_eq!(looked(&mut viewed, read), Strode::Over);
    assert_eq!((column(&viewed), viewed.decision()), (7, None));
    // Its turn is over: the view's.
    assert!(!viewed.tick(60_110).unwrap());
}
