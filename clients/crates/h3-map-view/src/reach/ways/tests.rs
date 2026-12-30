//! The host's ways (E24 M8, design-m8 §8.62, §8.70): the engine's as a click shows them, and which are
//! known at a millisecond.

use alloc::vec;

use h3_protocol::wire::game::{Pos as WirePos, WaysWriter};

use super::*;

/// `path_arrow_frames`' straight east (2 into 2) and east into south-east (2 into 3).
fn table() -> Vec<u8> {
    let mut table = vec![0; 64];
    table[2 + 8 * 2] = 10;
    table[2 + 8 * 3] = 19;
    table
}

/// The ways from (13, 12): `steps`, each after the one at a place, its direction, its days more and
/// whether a way ends there.
fn told(steps: &[(usize, (u8, u32, bool))]) -> Told {
    let mut writer = WaysWriter::new();
    for &(from, step) in steps {
        writer.step(from, step);
    }
    writer.done(WirePos {
        x: 13,
        y: 12,
        level: 1,
    })
}

const fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 1 }
}

#[test]
fn a_later_day_s_steps_are_red_and_the_last_one_s_day_the_cursor_s() {
    // East today, east tomorrow, then south-east or east a day later; a way of its own to the first.
    let steps = [
        (0, (2, 0, true)),
        (1, (2, 1, false)),
        (2, (2, 1, true)),
        (2, (3, 1, true)),
    ];
    let field = Field::of(&told(&steps), &table()).unwrap();
    let arrow = |x, y, arrow| Arrow {
        at: at(x, y),
        arrow,
    };
    let red = GREEN;
    let way = field.way(at(16, 13)).unwrap().unwrap();
    assert_eq!(
        way.arrows,
        [
            arrow(14, 12, 12),
            arrow(15, 12, 21 + red),
            arrow(16, 13, 1 + red)
        ]
    );
    assert_eq!((way.days, field.days(at(16, 13))), (2, Some(Some(2))));
    let near = field.way(at(14, 12)).unwrap().unwrap();
    assert_eq!((near.arrows, near.days), (vec![arrow(14, 12, 1)], 0));
    // A tile passed alone, one not reached, one of the other level.
    let surface = Pos { z: 0, ..at(14, 12) };
    for to in [at(15, 12), at(13, 12), surface] {
        assert_eq!(
            (field.days(to), field.way(to)),
            (Some(None), Some(None)),
            "{to:?}"
        );
    }
    // A trace of some: those as they were, reached or not, of the others nothing; its steps theirs.
    let looked = [at(16, 13), at(15, 12)];
    let trace = field.trace(looked.iter().map(|to| (to.x, to.y)).collect());
    for to in looked {
        assert_eq!(
            (trace.days(to), trace.way(to)),
            (field.days(to), field.way(to))
        );
    }
    for to in [at(14, 12), at(16, 12), at(13, 12)] {
        assert_eq!((trace.days(to), trace.way(to)), (None, None), "{to:?}");
    }
    assert_eq!((field.steps.len(), trace.steps.len()), (4, 3));
}

#[test]
fn ways_that_do_not_read_are_none() {
    let mut ways = told(&[(0, (2, 0, true))]);
    ways.steps.push('!');
    assert_eq!(Field::of(&ways, &table()), None);
    // Past the map's 256 columns: a step's tile, the hero's own.
    let far = |x, direction| {
        let mut ways = told(&[(0, (direction, 0, true))]);
        ways.origin.x = x;
        Field::of(&ways, &table())
    };
    assert_eq!(far(255, 2), None);
    assert_eq!(far(256, 6), None);
    // An arrow the table lacks: no way there.
    let east = told(&[(0, (2, 0, false)), (1, (2, 0, true))]);
    assert_eq!(Field::of(&east, &[]).unwrap().way(at(15, 12)), Some(None));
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

/// The ways from the stand after `walks` walks known from `at` on, one way east that many `days` off.
fn given(at: u32, walks: usize, days: Option<u32>) -> WaysGiven {
    let field = |days| Field::of(&told(&[(0, (2, days, true))]), &table()).unwrap();
    WaysGiven {
        asked: WaysAsked {
            at,
            stand: stand(walks),
        },
        ways: days.map(|days| Arc::new(field(days))),
    }
}

/// What is known then: the days of the one way, none too where the game told none or a trace does not
/// know of it.
fn days(ways: &Ways, now: u32, walks: usize) -> Option<Option<u32>> {
    let known = ways.known(now, stand(walks));
    known.map(|ways| ways.and_then(|ways| ways.days(at(14, 12)).flatten()))
}

/// The one way looked at from the stands after so many walks.
fn looks(walks: &[usize]) -> Looks {
    let mut looks = Looks::default();
    for &walks in walks {
        for _ in 0..2 {
            looks.add(stand(walks), (14, 12));
        }
    }
    looks
}

#[test]
fn a_stand_s_ways_are_known_from_their_millisecond_on() {
    let (mut ways, mut looks) = (Ways::default(), looks(&[0, 2]));
    ways.give(given(5, 0, Some(1)), &mut looks);
    ways.give(given(9, 1, None), &mut looks);
    // Told late they take their place by their time.
    ways.give(given(7, 2, Some(2)), &mut looks);
    assert_eq!(
        (days(&ways, 4, 0), days(&ways, 5, 0)),
        (None, Some(Some(1)))
    );
    assert_eq!((days(&ways, 8, 1), days(&ways, 9, 1)), (None, Some(None)));
    assert_eq!(days(&ways, 9, 0), Some(Some(1)));
    assert_eq!(days(&ways, 7, 2), Some(Some(2)));
    assert_eq!(days(&ways, 9, 3), None);
    assert!(ways.came(7) && !ways.came(8));
    // Told again: as it was, nothing of it forgotten.
    let before = ways.clone();
    ways.give(given(12, 0, Some(5)), &mut looks);
    assert_eq!(ways, before);
    assert!(ways.told(stand(1)) && !ways.told(stand(3)));
}

#[test]
fn two_stands_in_one_millisecond_each_know_their_ways() {
    // A window's close asks before its answer and after it (E24 M7's join).
    let (mut ways, mut looks) = (Ways::default(), looks(&[1, 2]));
    ways.give(given(11, 1, Some(3)), &mut looks);
    ways.give(given(11, 2, Some(4)), &mut looks);
    for now in [11, 12] {
        assert_eq!(days(&ways, now, 1), Some(Some(3)));
        assert_eq!(days(&ways, now, 2), Some(Some(4)));
    }
    assert_eq!(days(&ways, 11, 0), None);
}

#[test]
fn of_each_hero_the_last_stand_s_ways_alone_are_whole() {
    let (mut ways, mut looks) = (Ways::default(), looks(&[1]));
    let mut other = given(1, 7, Some(9));
    other.asked.stand.hero = 3;
    ways.give(other.clone(), &mut looks);
    for walks in 0..5 {
        let t = u32::try_from(walks).unwrap() + 2;
        ways.give(given(t, walks, Some(t)), &mut looks);
        let whole = ways.0.iter().filter(|w| {
            let field = w.ways.as_ref().unwrap();
            field.traced.is_none()
        });
        assert_eq!(whole.count(), 2, "one a hero");
        assert!(!ways.traced(stand(walks)) && !ways.traced(other.asked.stand));
        assert_eq!(days(&ways, 9, walks), Some(Some(t)));
    }
    // What was looked at of one before, and nothing else.
    assert!((0..4).all(|walks| ways.traced(stand(walks))));
    assert_eq!(
        (days(&ways, 9, 1), days(&ways, 9, 2)),
        (Some(Some(3)), Some(None))
    );
    let steps = |k: usize| ways.0[k].ways.as_ref().unwrap().steps.len();
    assert_eq!([1, 2, 3].map(steps), [0, 1, 0]);
    assert_eq!(looks, Looks::default());
}
