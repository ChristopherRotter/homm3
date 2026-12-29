//! The level-ups a town event's Academy brings at a turn's start (E24 L11's review, R-l11-3;
//! design-last §9.118): each right after its box, before the boxes after it.

use super::*;

use h3_ui::message::{Key, Style};

use super::hosted::town_start;
use super::opened::asking;
use super::seats::{opening, seated};
use super::turns::{laid, turning};
use crate::finds::HeroShown;
use crate::levels::Offer;
use crate::live::Status;
use crate::reach::Hosted;
use crate::replay::Replay;

/// The Academy's box and the building's.
const ACADEMY: &str = "The hero learns.";
const BUILT: &str = "An Academy is built.";

fn events() -> Events {
    [ACADEMY, BUILT]
        .map(|text| (laid(text, Style::Ok), [0; 7]))
        .to_vec()
}

fn told() -> Vec<Arc<MessageBox>> {
    vec![laid(ACADEMY, Style::Ok)]
}

fn level() -> LevelBox {
    LevelBox {
        level: 2,
        dialog: laid("Level 2.", Style::Ok),
        offers: vec![Offer { skill: 0, level: 1 }, Offer { skill: 1, level: 1 }],
        primary: 1,
        chosen: None,
        hosted: true,
    }
}

/// The box over the map now.
fn open(replay: &mut Replay, t: u32) -> Option<Arc<MessageBox>> {
    replay.at(t).unwrap().drawn.message.clone()
}

/// The box closed with Return pressed at `t` and let go the millisecond after.
fn close(replay: &mut Replay, t: u32) {
    replay.give(t, Action::BoxKey(Key::Ok));
    replay.give(t + 1, Action::BoxKeyUp(Key::Ok));
    replay.at(t + 1).unwrap();
}

/// `replay`, whose Academy's box closed at `t`, through the level-up of the hero `key` and the
/// building's box: nothing of the start's boxes open at the end.
fn levels(replay: &mut Replay, t: u32, key: usize, shown: Option<HeroShown>) {
    assert_eq!(replay.learnt_asked(), Some(t));
    replay.open_find(t, &asking(vec![level()]), key);
    replay.at(t).unwrap();
    assert_eq!(
        (replay.level_open(), replay.learnt_asked()),
        (Some((key, 2)), None)
    );
    replay.give(t + 1, Action::Offer(1));
    close(replay, t + 2);
    let asked = replay.level_asked().unwrap();
    assert_eq!((asked.hero, asked.level, asked.offer), (key, 2, 1));
    replay.add_level(&asked, &[], shown);
    assert_eq!(open(replay, t + 3), Some(laid(BUILT, Style::Ok)));
    assert_eq!((replay.level_open(), replay.learnt_asked()), (None, None));
    close(replay, t + 4);
    assert_eq!(open(replay, t + 5), None);
}

#[test]
fn an_academy_s_level_up_opens_before_the_buildings_box() {
    // `town_visit_buildings` 0x5BDC46 and 0x5BDC63, before `town_events_apply`'s box 0x5C0090.
    let mut start = town_start();
    start.opening = events();
    start.host = Some(Hosted {
        learning: told(),
        ..Hosted::default()
    });
    let replay = || Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    // The viewer's own hero's: its status by the engine's facts from its close on.
    let mut own = replay();
    let shown = HeroShown {
        skills: [4, 3, 2, 1],
        morale: 1,
        luck: 2,
    };
    close(&mut own, 1);
    levels(&mut own, 2, 0, Some(shown));
    let status = own.map().chosen_hero(0).unwrap().status.clone();
    assert_eq!((status.skills, status.luck), ([4, 3, 2, 1], 2));
    // An ally's: none of the viewer's panels'.
    let mut ally = replay();
    let before = ally.at(0).unwrap().drawn.kingdom.clone();
    close(&mut ally, 1);
    levels(&mut ally, 2, usize::MAX - 7, None);
    assert_eq!(ally.at(8).unwrap().drawn.kingdom.heroes, before.heroes);
    // None held open (too little for a level): the building's box in the same millisecond.
    let mut none = replay();
    close(&mut none, 1);
    assert_eq!(none.learnt_asked(), Some(2));
    none.none_learnt(2);
    assert_eq!(open(&mut none, 2), Some(laid(BUILT, Style::Ok)));
    assert_eq!(none.learnt_asked(), None);
    // The building's own box asks nothing.
    close(&mut none, 3);
    assert_eq!((open(&mut none, 4), none.learnt_asked()), (None, None));
}

#[test]
fn a_hot_seat_s_opens_among_its_start_s_boxes() {
    let (start, ..) = seated("seat-hand-over");
    let mut start = opening(start, events());
    start.host = Some(Hosted::default());
    let mut replay = Replay::new(rules(Bugs::Original), &start, BTreeMap::new()).unwrap();
    // Told before the start opens them.
    replay.learning(&told());
    close(&mut replay, 1);
    assert_eq!(open(&mut replay, 2), Some(laid(ACADEMY, Style::Ok)));
    close(&mut replay, 3);
    levels(&mut replay, 4, usize::MAX - 7, None);
}

#[test]
fn one_before_the_start_s_redraw_holds_the_start() {
    // A single game's or a server's later day (`Told::Before`): the start waits for the last box.
    let (mut start, mut actions, ..) = turning("turn-day");
    start.turns[0].before = Some(Before {
        events: vec![(laid(ACADEMY, Style::Ok), [0; 7])],
        ..Before::default()
    });
    for (t, action) in [
        (300, Action::BoxKey(Key::Ok)),
        (360, Action::BoxKeyUp(Key::Ok)),
    ] {
        actions.entry(t).or_default().push(action);
    }
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=359 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        if t == 100 {
            l.learning(&told());
        }
    }
    assert!(l.boxed.is_some() && l.starting.is_some());
    let mut asking = l.clone();
    asking.run(360, &actions[&360]).unwrap();
    assert_eq!(asking.learnt_asked(), Some(360));
    assert!(asking.starting.is_some() && !asking.free(360));
    l.none_learnt(360);
    l.run(360, &actions[&360]).unwrap();
    assert!(l.learnt_asked().is_none() && l.starting.is_none() && l.boxed.is_none());
    assert!(matches!(
        l.state(360).drawn.kingdom.status,
        Some(Status::Date(_))
    ));
}
