//! The host's ways (E24 M8, design-m8 §8.62): the engine's route as a click shows it, and the ways
//! known at a millisecond.

use alloc::vec;

use h3_protocol::wire::game::Pos as WirePos;

use super::*;

/// `path_arrow_frames`' straight east (2 into 2) and east into south-east (2 into 3).
fn table() -> Vec<u8> {
    let mut table = vec![0; 64];
    table[2 + 8 * 2] = 10;
    table[2 + 8 * 3] = 19;
    table
}

fn route(steps: &[u8], days: &[u32]) -> Route {
    Route {
        origin: WirePos {
            x: 13,
            y: 12,
            level: 0,
        },
        steps: steps.to_vec(),
        days: days.to_vec(),
    }
}

fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

#[test]
fn a_later_day_s_steps_are_red_and_the_last_one_s_day_the_cursor_s() {
    let way = Way::of(&route(&[2, 2, 3], &[0, 1, 2]), &table()).unwrap();
    let arrow = |x, y, arrow| Arrow {
        at: at(x, y),
        arrow,
    };
    let red = GREEN;
    assert_eq!(
        way.arrows,
        [
            arrow(14, 12, 12),
            arrow(15, 12, 21 + red),
            arrow(16, 13, 1 + red)
        ]
    );
    assert_eq!(way.days, 2);
}

#[test]
fn a_route_that_does_not_read_is_no_way() {
    // Days missing, no step, a tile past the map's 256 columns.
    assert_eq!(Way::of(&route(&[2], &[]), &table()), None);
    assert_eq!(Way::of(&route(&[], &[]), &table()), None);
    let mut far = route(&[2], &[0]);
    far.origin.x = 255;
    assert_eq!(Way::of(&far, &table()), None);
    far.origin.x = 256;
    assert_eq!(Way::of(&far, &table()), None);
    // Its hero's alone, one step west of there back on it.
    far.steps = vec![6];
    assert_eq!(Way::of(&far, &table()), None);
    // An arrow the table lacks.
    assert_eq!(Way::of(&route(&[2, 2], &[0, 0]), &[]), None);
}

fn stand(walks: usize) -> Stand {
    Stand {
        hero: 0,
        walks,
        turns: 0,
        answers: 0,
        battles: 0,
    }
}

fn given(at: u32, walks: usize, to: Pos, days: Option<u32>) -> WayGiven {
    let stand = stand(walks);
    let way = days.map(|days| {
        Arc::new(Way {
            arrows: Vec::new(),
            days,
        })
    });
    WayGiven {
        asked: WayAsked { at, stand, to },
        way,
    }
}

#[test]
fn a_way_is_known_from_its_millisecond_on_where_the_hero_stood() {
    let mut ways = Ways::default();
    ways.give(given(5, 0, at(3, 3), Some(1)));
    ways.give(given(9, 0, at(4, 4), None));
    // One told late takes its place by its time.
    ways.give(given(7, 0, at(5, 5), Some(2)));
    let days = |now, walks, to| {
        ways.known(now, stand(walks), to)
            .map(|way| way.map(|w| w.days))
    };
    assert_eq!(days(4, 0, at(3, 3)), None);
    assert_eq!(days(5, 0, at(3, 3)), Some(Some(1)));
    assert_eq!(days(9, 0, at(3, 3)), Some(Some(1)));
    assert_eq!(
        (days(8, 0, at(4, 4)), days(9, 0, at(4, 4))),
        (None, Some(None))
    );
    assert_eq!(days(9, 0, at(5, 5)), Some(Some(2)));
    assert_eq!(days(9, 1, at(3, 3)), None);
    assert!(ways.came(7) && !ways.came(8));
}

#[test]
fn two_stands_in_one_millisecond_each_know_their_way() {
    // A window's close asks before its answer and after it (E24 M7's join: each way given unsaid the
    // other's, and the view asked for ever); from the next millisecond on the last one's alone.
    let mut ways = Ways::default();
    ways.give(given(11, 1, at(3, 3), Some(3)));
    ways.give(given(11, 2, at(3, 3), Some(4)));
    let known = |now, walks| ways.known(now, stand(walks), at(3, 3));
    let days = |now, walks| known(now, walks).flatten().map(|w| w.days);
    assert_eq!((days(11, 1), days(11, 2)), (Some(3), Some(4)));
    assert_eq!((days(12, 1), days(12, 2)), (None, Some(4)));
    assert_eq!(known(11, 0), None);
}

#[test]
fn the_oldest_ways_are_forgotten() {
    let mut ways = Ways::default();
    for t in 0..=u32::try_from(KEPT).unwrap() {
        ways.give(given(t, 0, at(0, 0), Some(t)));
    }
    assert_eq!(ways.0.len(), KEPT / 2 + 1);
    assert_eq!(ways.0[0].asked.at, 256);
}
