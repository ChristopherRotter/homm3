//! The arrows a Castle Gate leaves on the map (E24 L11's review, R-l11-1 and R-l11-5; design-last
//! §9.118): whose they are, and Move Hero while the way from the hero's tile is not told yet.

use super::*;

use super::goals::{at, given, run, tell};
use super::hosted::{gate_after, town_closed_with, town_start};
use crate::reach::{Hosted, Reach, Stand, TownAfter, Way, WayAsked, WayGiven};

/// The first hero's record and its destination, the end of the arrows shown.
const A: u8 = 16;
const END: Pos = Pos { x: 5, y: 3, z: 0 };

/// The hero of record `id` sent to (7, 5) by the gate alone, the first one's arrows left on the map
/// as they were, the destinations `goals`; the host answers ways, its reach from there to `tiles`.
fn sent(id: u8, goals: &[(u8, Pos)], tiles: &[Pos]) -> (Loop, Stand) {
    let mut start = town_start();
    start.host = Some(Hosted {
        goals: goals.to_vec(),
        ..Hosted::default()
    });
    let there = Stand {
        hero: usize::from(id != A),
        walks: 0,
        turns: 0,
        answers: 1,
        battles: 0,
    };
    let key = |p: &Pos| (i32::from(p.x), i32::from(p.y));
    let reach = Reach {
        paths: tiles.iter().map(|&to| vec![by(), last(to)]).collect(),
        costs: (tiles.iter().map(|p| (key(p), 200)))
            .chain([((6, 4), 100)])
            .collect(),
        ..Reach::default()
    };
    let unshown = TownAfter {
        unshown: true,
        ..gate_after(id)
    };
    let reaches = vec![(there, Arc::new(reach))];
    let mut l = town_closed_with(&start, unshown, Some([7, 5, 0]), reaches);
    l.host.as_mut().map(Arc::make_mut).unwrap().routes = true;
    assert!(l.strayed() && l.walk_asked().is_none());
    (l, there)
}

/// The arrow on the way from (7, 5), and the last one, on `at`.
fn by() -> Arrow {
    one(at(6, 4), 10)
}

fn last(at: Pos) -> Arrow {
    one(at, 1)
}

fn one(at: Pos, arrow: u16) -> Arrow {
    Arrow { at, arrow }
}

fn path(to: Pos) -> Vec<(Direction, Arrow)> {
    in_order(at(7, 5), &[by(), last(to)]).unwrap()
}

#[test]
fn another_hero_s_arrows_are_no_destination_of_the_one_sent() {
    // 0x40A9AE to 0x40A9CE compare the tile clicked with the selected hero's own +0x35 and +0x39:
    // the arrows are the first hero's, the second sent. Their end clicked is its first click.
    let (sent_, _) = sent(20, &[(A, END)], &[END]);
    assert_eq!(sent_.index, Some(1));
    let mut l = sent_.clone();
    l.show_path(21, END, path(END));
    assert!(!l.strayed() && l.walk_asked().is_none());
    assert_eq!(l.goals(), [(A, END), (20, END)]);
    // Move Hero without a destination: nothing (`hero_move_loop` 0x407C22 to 0x407C30).
    let mut l = sent_;
    l.command(21, panels::id::MOVE_HERO).unwrap();
    assert!(l.strayed() && l.walk_asked().is_none());
    // Its own destination clicked, the arrows ending elsewhere: walked.
    let own = at(5, 4);
    let (mut l, _) = sent(20, &[(A, END), (20, own)], &[own]);
    l.show_path(21, own, path(own));
    assert!(!l.strayed() && l.walk_asked().is_some());
}

#[test]
fn move_hero_walks_once_the_way_from_the_gate_is_told() {
    let way = |t: u32, stand: Stand, way: Option<Arc<Way>>| WayGiven {
        asked: WayAsked {
            at: t,
            stand,
            to: END,
        },
        ..given(t, 0, END, way)
    };
    let told = Arc::new(Way {
        arrows: vec![by(), last(END)],
        days: 1,
    });
    // Not told yet (a server's game): asked, the arrows as they were; walked as it comes.
    let (asking, there) = sent(A, &[(A, END)], &[]);
    let mut l = asking.clone();
    l.command(21, panels::id::MOVE_HERO).unwrap();
    assert_eq!(l.way_asked().map(|a| (a.stand, a.to)), Some((there, END)));
    assert!(l.strayed() && l.walk_asked().is_none());
    tell(&mut l, way(40, there, Some(told)));
    run(&mut l, 21, 39);
    assert!(l.strayed() && l.walk_asked().is_none());
    run(&mut l, 40, 40);
    assert!(!l.strayed() && l.walk_asked().is_some());
    // None leads there from the gate: the arrows and the destination gone.
    let mut l = asking;
    tell(&mut l, way(21, there, None));
    l.command(21, panels::id::MOVE_HERO).unwrap();
    assert!(l.path.is_empty() && l.goals().is_empty() && l.walk_asked().is_none());
}
