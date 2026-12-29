use h3_map_view::reach::Stand;
use h3_protocol::wire::game::{Pos, WaysWriter};

use super::*;

fn wanted(at: u32, walks: usize) -> WaysAsked {
    WaysAsked {
        at,
        stand: Stand {
            hero: 1,
            walks,
            turns: 0,
            answers: 0,
            battles: 0,
        },
    }
}

const HEROES: &[(u16, usize)] = &[(40, 0), (41, 1)];

/// A step east tomorrow.
fn east() -> Ways {
    let mut writer = WaysWriter::new();
    writer.step(0, (2, 1, true));
    writer.done(Pos {
        x: 6,
        y: 5,
        level: 0,
    })
}

fn pass(a: &mut Asking, asked: Option<WaysAsked>, t: u32, answer: Answer) -> Pass {
    let ask = |hero| {
        assert_eq!(hero, 41);
        answer
    };
    a.pass(asked, (HEROES, &[0; 64]), t, ask).unwrap()
}

/// What was given: from when on, for the stand after how many walks, the days to the tile east.
fn at(pass: Pass) -> (u32, usize, Option<u32>) {
    let Pass::Given(given) = pass else {
        panic!("{pass:?}");
    };
    let to = h3_map::model::Pos { x: 7, y: 5, z: 0 };
    let days = given.ways.and_then(|ways| ways.days(to).flatten());
    (given.asked.at, given.asked.stand.walks, days)
}

#[test]
fn a_hot_seat_s_answer_is_of_the_question_s_millisecond() {
    let mut a = Asking::default();
    assert_eq!(pass(&mut a, None, 9, Err("none asked".into())), Pass::Quiet);
    let given = pass(&mut a, Some(wanted(8, 0)), 9, Ok(Some(Some(east()))));
    assert_eq!(at(given), (8, 0, Some(1)));
    // One of the view's first frame, from 1 on; one the game tells none for.
    let given = pass(&mut a, Some(wanted(0, 0)), 9, Ok(Some(None)));
    assert_eq!(at(given), (1, 0, None));
    // A hero the view does not have is not asked for.
    let mut other = wanted(3, 0);
    other.stand.hero = 5;
    let given = pass(&mut a, Some(other), 9, Err("asked".into()));
    assert_eq!(at(given), (3, 0, None));
}

#[test]
fn a_server_is_asked_once_and_answers_when_it_does() {
    let mut a = Asking::default();
    let first = Some(wanted(10, 0));
    assert_eq!(pass(&mut a, first, 10, Ok(None)), Pass::Waits);
    // The loop run again without its question meanwhile: the one out goes on.
    assert_eq!(pass(&mut a, None, 40, Ok(None)), Pass::Waits);
    let given = pass(&mut a, first, 90, Ok(Some(Some(east()))));
    assert_eq!(at(given), (90, 0, Some(1)));
    // A walk while one is out: that one is of a stand no more, the next asked at once.
    assert_eq!(
        pass(&mut a, Some(wanted(100, 1)), 100, Ok(None)),
        Pass::Waits
    );
    let given = pass(&mut a, Some(wanted(130, 2)), 131, Ok(Some(None)));
    assert_eq!(at(given), (130, 2, None));
}

#[test]
fn ways_that_do_not_read_end_play_with_their_reason() {
    let broken = Ways {
        steps: "?".into(),
        ..east()
    };
    let e = Asking::default()
        .pass(Some(wanted(4, 0)), (HEROES, &[]), 4, |_| {
            Ok(Some(Some(broken)))
        })
        .unwrap_err();
    assert!(e.contains("do not read"), "{e}");
}
