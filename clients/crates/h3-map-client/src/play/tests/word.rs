//! A server's turn's time waits for the view's word that it begins the turn (E24 M8 T10,
//! design-m8 §8.56; MCL-Q168 (b)): said as the view's turn's timer starts, once more after a
//! re-join, never for a turn that passed on.

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;

use super::super::{Ended, Kept};
use super::online_view;
use crate::remote::tests::{rules as host_rules, waiting_pair};
use crate::window::Session as _;

const RED: PlayerId = PlayerId::new(0);

#[test]
fn a_server_s_turn_s_time_starts_as_the_view_begins_it() {
    let (mut online, _blue, host) = waiting_pair("word");
    host.elapse(1, 0);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept {
        clocked: (online.seat(RED).unwrap().clocked(), 1_000),
        ..Kept::default()
    };
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    // The host waits: the whole minute, however long the view shows what came before; no hold.
    let clock = |viewed: &super::super::Viewed<'_, crate::remote::Remote>| {
        viewed.hot.seat(RED).and_then(|s| s.clock).unwrap()
    };
    assert!(clock(&viewed).begins && !viewed.turn_held());
    host.elapse(1, 9_000);
    assert!(viewed.tick(10_000).unwrap());
    assert_eq!(viewed.turn_left(10_000), Some(60_000));
    assert_eq!(viewed.clock(), Some((60_000, Some(60_000))));
    // The view begins the turn: the host's timer runs from there, counted down as told.
    viewed.started(10_000);
    let runs = |viewed: &mut super::super::Viewed<'_, crate::remote::Remote>, now: u64| {
        for _ in 0..500 {
            assert!(viewed.tick(now).unwrap());
            if !clock(viewed).begins {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("the turn's time never began");
    };
    runs(&mut viewed, 10_100);
    assert_eq!(viewed.turn_left(11_100), Some(59_000));
    host.elapse(1, 68_999);
    assert!(viewed.tick(70_000).unwrap());
    assert_eq!(viewed.end_turn(70_000).unwrap(), Ended::Waits);
    // A turn that passed on has no word to begin.
    let words = || {
        let begun = |e: &&h3_protocol::session::game::GameEntry| {
            matches!(e, h3_protocol::session::game::GameEntry::Begun(..))
        };
        host.journal(1).iter().filter(begun).count()
    };
    assert_eq!(words(), 1);
    viewed.started(71_000);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(words(), 1);
}
