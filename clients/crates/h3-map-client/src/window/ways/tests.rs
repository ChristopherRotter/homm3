use h3_map::model::Pos;
use h3_map_view::reach::Stand;

use super::*;

fn wanted(at: u32, walks: usize, x: u8) -> WayAsked {
    WayAsked {
        at,
        stand: Stand {
            hero: 1,
            walks,
            turns: 0,
            answers: 0,
            battles: 0,
        },
        to: Pos { x, y: 5, z: 0 },
    }
}

const HEROES: &[(u16, usize)] = &[(40, 0), (41, 1)];

/// A step east tomorrow.
fn route() -> Route {
    Route {
        origin: WirePos {
            x: 6,
            y: 5,
            level: 0,
        },
        steps: vec![2],
        days: vec![1],
    }
}

fn pass(r: &mut Routing, asked: Option<WayAsked>, clocks: (u32, u64), answer: Answer) -> Pass {
    let ask = |hero, to: WirePos| {
        assert_eq!((hero, to.y), (41, 5));
        answer
    };
    r.pass(asked, (HEROES, &[0; 64]), clocks, ask).unwrap()
}

fn at(pass: Pass) -> (u32, u8, Option<u32>) {
    let Pass::Given(given) = pass else {
        panic!("{pass:?}");
    };
    (given.asked.at, given.asked.to.x, given.way.map(|w| w.days))
}

#[test]
fn a_hot_seat_s_answer_is_of_the_question_s_millisecond() {
    let mut r = Routing::default();
    assert_eq!(
        pass(&mut r, None, (9, 9), Err("none asked".into())),
        Pass::Quiet
    );
    for ms in [8, 9] {
        let answer = Ok(Some(Some(route())));
        let given = pass(&mut r, Some(wanted(ms, 0, 7)), (9, 9), answer);
        assert_eq!(at(given), (ms, 7, Some(1)));
    }
    // One of the view's first frame, from 1 on; one that reaches nothing.
    let given = pass(&mut r, Some(wanted(0, 0, 7)), (9, 9), Ok(Some(None)));
    assert_eq!(at(given), (1, 7, None));
    // A hero the view does not have is not asked for.
    let mut other = wanted(3, 0, 7);
    other.stand.hero = 5;
    let given = pass(&mut r, Some(other), (9, 9), Err("asked".into()));
    assert_eq!(at(given), (3, 7, None));
}

#[test]
fn a_server_is_asked_one_way_at_a_time_and_answers_when_it_does() {
    let mut r = Routing::default();
    let first = Some(wanted(10, 0, 7));
    assert_eq!(pass(&mut r, first, (10, 1_000), Ok(None)), Pass::Waits);
    // The mouse on another tile meanwhile: the first's answer all the same, at its own time.
    let other = Some(wanted(30, 0, 8));
    assert_eq!(pass(&mut r, other, (40, 1_030), Ok(None)), Pass::Waits);
    let given = pass(&mut r, other, (90, 1_080), Ok(Some(Some(route()))));
    assert_eq!(at(given), (90, 7, Some(1)));
    // Then the other, not at once after it.
    let soon = Err("soon".into());
    assert_eq!(pass(&mut r, other, (91, 1_081), soon), Pass::Waits);
    assert_eq!(pass(&mut r, other, (210, 1_200), Ok(None)), Pass::Waits);
    // A walk since: what is out is of a stand no more.
    let walked = Some(wanted(400, 1, 8));
    let given = pass(&mut r, walked, (400, 1_600), Ok(Some(None)));
    assert_eq!(at(given), (400, 8, None));
}

#[test]
fn a_route_that_does_not_read_ends_play_with_its_reason() {
    let broken = Route {
        days: Vec::new(),
        ..route()
    };
    let e = Routing::default()
        .pass(Some(wanted(4, 0, 7)), (HEROES, &[]), (4, 4), |_, _| {
            Ok(Some(Some(broken)))
        })
        .unwrap_err();
    assert!(e.contains("does not read"), "{e}");
}
