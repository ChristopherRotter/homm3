//! A decision open as a server's seat's view opens (E24 M8 T10, MCL-Q172 (b), design-m8 §8.57): its
//! box over the map at the view's start.

use super::*;

use h3_ui::message::Style;

use super::hosted::{entry, town_start};
use super::turns::laid;
use super::waiting::{waiting, waiting_start};
use crate::levels::Offer;
use crate::reach::Hosted;

/// A hosted level-up's dialog to level 2 with two offers.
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

/// A find on no walk of the view's: a question the host answers, or `levels` alone.
pub(super) fn asking(levels: Vec<LevelBox>) -> Found {
    let ask = levels.is_empty().then(|| Question {
        asked: laid("A School?", Style::OkCancel),
        chooses: false,
        yes: None,
        no: None,
        attacker: None,
        second: None,
        hosted: Some(0),
        window: false,
        shipyard: None,
    });
    Found {
        ask,
        levels,
        town: None,
        ..entry(crate::engine::OPENED)
    }
}

#[test]
fn a_question_or_a_level_up_opens_over_the_map_at_the_view_s_start() {
    for levels in [Vec::new(), vec![level()]] {
        let mut start = town_start();
        let level = !levels.is_empty();
        start.finds = vec![asking(levels)];
        start.host = Some(Hosted {
            opens: vec![(1, 0, 0)],
            ..Hosted::default()
        });
        let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
        assert!(!l.boxed());
        l.run(1, &[]).unwrap();
        assert!(l.boxed());
        assert_eq!(l.level_open().is_some(), level);
        // Once: closed, none again.
        l.boxed = None;
        l.drawn.message = None;
        l.run(2, &[]).unwrap();
        assert!(!l.boxed());
    }
}

#[test]
fn one_told_later_opens_once_nothing_holds_the_map() {
    // The engine's next decision after the level-up: told at 5 while a box shows, opened after it.
    let start = town_start();
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.at(4).unwrap();
    replay.say_box(3, laid("Said.", Style::Ok), (Some(10), [0; 7]));
    replay.open_find(5, &asking(Vec::new()), 0);
    let asked = |replay: &mut crate::replay::Replay, t| {
        replay.at(t).unwrap();
        matches!(
            replay.map().boxed.as_ref().map(|b| &b.told),
            Some(Told::Asked(..))
        )
    };
    assert!(!asked(&mut replay, 6));
    assert!(asked(&mut replay, 40));
}

#[test]
fn a_defender_s_level_up_open_in_another_s_turn_holds_it() {
    let mut start = waiting_start();
    start.finds = vec![asking(vec![level()])];
    start.host.as_mut().unwrap().opens = vec![(3, 0, 1)];
    let mut l = waiting(&start);
    l.run(3, &[]).unwrap();
    assert_eq!(l.level_open(), Some((1, 2)));
    assert!(l.ai.is_some());
    // Answered: the turn goes on, nothing of the viewer's own turn's visit.
    l.host = l.host.take().map(|host| {
        let mut host = Hosted::clone(&host);
        host.levels.push(((1, 2), Vec::new()));
        Arc::new(host)
    });
    l.run(10, &[Action::Offer(1)]).unwrap();
    l.run(11, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(12, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    assert!(!l.boxed() && l.ai.is_some());
    assert_eq!(l.level_asked(), None);
}

#[test]
fn another_hero_s_level_up_is_none_of_the_viewer_s_panels() {
    // E24 M7's review, item 3: told at 5 in the viewer's own turn for a hero that is not the
    // selected one (a town's garrison hero's, another human's: its key none of the map's
    // heroes'): the map not idle until it opened, its dialog, then the map as it was.
    let key = usize::MAX - 7;
    let start = town_start();
    let mut replay =
        crate::replay::Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.at(4).unwrap();
    assert!(replay.settled(4).unwrap());
    let before = replay.at(4).unwrap().drawn.kingdom.clone();
    replay.open_find(9, &asking(vec![level()]), key);
    assert!(!replay.settled(6).unwrap());
    replay.at(10).unwrap();
    assert_eq!(replay.level_open(), Some((key, 2)));
    replay.give(12, Action::Offer(1));
    replay.give(14, Action::BoxKey(Key::Ok));
    replay.give(16, Action::BoxKeyUp(Key::Ok));
    replay.at(20).unwrap();
    let asked = replay.level_asked().unwrap();
    assert_eq!((asked.hero, asked.level, asked.offer), (key, 2, 1));
    replay.add_level(&asked, &[], None);
    assert_eq!(replay.at(30).unwrap().drawn.kingdom, before);
    assert_eq!((replay.level_open(), replay.level_asked()), (None, None));
    assert!(replay.settled(30).unwrap());
    // A find of no level at all opens nothing.
    let mut none = asking(vec![level()]);
    none.levels.clear();
    replay.open_find(35, &none, key);
    replay.at(400).unwrap();
    assert!(replay.settled(400).unwrap() && !replay.map().boxed());
}
