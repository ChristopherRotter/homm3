//! When a walk's end asks for the terrain's music (E24 M7 T9, design-m7 §7.102; read): a click's
//! walk after its last tile's visit (`visit_and_update` at 0x4080E9, then 0x408153), a key's step
//! before it (0x40908D, then 0x4090A9) but after what runs inside the step (an event, a monster's
//! zone). Heard where a window's track plays over the map since (a town screen's).

use super::*;

use h3_ui::message::{Key, Style};

use super::battles::{battled, battling, fight};
use super::boats::boating;
use super::finds::{finding, picking};
use super::hosted::{music_lines, sounded_entry};
use super::turns::laid;

/// The terrain asked for over the town's track at `t`.
fn grass(t: u32) -> Vec<String> {
    vec![format!("{t} music-again Grass")]
}

/// A loop of `start` over all grass, a town's track playing over the map since its start.
fn towned(mut start: Start) -> Loop {
    let tiles = crate::sound::tests::tiles(36, |_, _| 2, |_, _| None);
    start.sound = Some(crate::sound::tests::sound(tiles));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.take_cues();
    l.sound.as_mut().unwrap().window_music("CstleTown");
    l
}

/// `l` run on past `from` to `until` with `actions`.
fn on(l: &mut Loop, from: u32, until: u32, actions: &BTreeMap<u32, Vec<Action>>) {
    for t in from + 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
}

/// Enter pressed at `t` and released at `t` + 60.
fn enter(t: u32) -> BTreeMap<u32, Vec<Action>> {
    BTreeMap::from([
        (t, vec![Action::BoxKey(Key::Ok)]),
        (t + 60, vec![Action::BoxKeyUp(Key::Ok)]),
    ])
}

/// A click's walk east (its path shown at 1, walked at 2) whose last tile holds `found`, by its
/// changes of a plain find's, run to 900.
fn clicked(change: impl FnOnce(&mut Found), told: bool) -> Loop {
    let mut start = sounded_entry(false);
    change(&mut start.finds[0]);
    let mut l = towned(start);
    if told {
        l.told.push(0);
    }
    let click = Action::Click(tile(21, 17));
    on(
        &mut l,
        0,
        900,
        &BTreeMap::from([(1, vec![click]), (2, vec![click])]),
    );
    l
}

/// A box of its own.
fn boxed(text: &str) -> (Arc<MessageBox>, Gain) {
    (laid(text, Style::Ok), Gain::default())
}

#[test]
fn a_click_s_walk_asks_once_its_visit_s_boxes_are_closed() {
    // The town's track plays on under the visit's boxes, the last one's close asks: a first
    // visit's two, a later visit's one, a visit's from beside (its object blocks the tile).
    let mut l = clicked(|f| f.first = vec![boxed("One."), boxed("Two.")], false);
    assert!(l.boxed.is_some() && music_lines(&mut l).is_empty());
    on(&mut l, 900, 1200, &enter(1000));
    assert!(l.boxed.is_some() && music_lines(&mut l).is_empty());
    on(&mut l, 1200, 1500, &enter(1300));
    assert!(l.boxed.is_none());
    assert_eq!(music_lines(&mut l), grass(1360));
    let mut l = clicked(|f| f.again = Some(laid("Again.", Style::Ok)), true);
    assert!(l.boxed.is_some() && music_lines(&mut l).is_empty());
    on(&mut l, 900, 1200, &enter(1000));
    assert_eq!(music_lines(&mut l), grass(1060));
    let beside = |f: &mut Found| {
        f.blocks = Some(0);
        f.first = vec![boxed("Beside.")];
    };
    let mut l = clicked(beside, false);
    assert!(l.boxed.is_some() && music_lines(&mut l).is_empty());
    on(&mut l, 900, 1200, &enter(1000));
    assert_eq!(music_lines(&mut l), grass(1060));
}

#[test]
fn a_click_s_walk_s_battle_begins_under_the_track_that_plays() {
    // No request before the battle; after it, back on the map, the terrain's for the result's
    // tune, whatever played before.
    let fought = |f: &mut Found| {
        f.blocks = Some(0);
        f.fight = Some(fight(0, AfterBattle::Stays));
    };
    let mut l = clicked(fought, false);
    assert!(l.switching.is_some() && music_lines(&mut l).is_empty());
    on(
        &mut l,
        900,
        2000,
        &BTreeMap::from([(1000, vec![Action::BattleClosed])]),
    );
    assert!(l.switching.is_none() && l.dissolving.is_none());
    let asked = music_lines(&mut l);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(asked[0].ends_with("music-again Grass"), "{asked:?}");
}

#[test]
fn a_walk_no_step_of_which_is_paid_asks_at_once() {
    let red = vec![arrow(18, 17, 37), arrow(19, 17, 26)];
    let mut l = towned(walking_start(2, vec![red]));
    for t in 1..=2 {
        l.run(t, &[Action::Click(tile(19, 17))]).unwrap();
    }
    assert_eq!(music_lines(&mut l), grass(2));
}

#[test]
fn a_key_s_step_asks_before_its_visit() {
    // An object's entrance (its box open at the step's end) and one visited from beside (a pile,
    // its dissolve): asked in the step's millisecond, nothing after the visit.
    for (start, actions, ms, _) in [finding("find-windmill"), picking("find-pile")] {
        let mut l = towned(start);
        on(&mut l, 0, 100, &actions);
        assert!(l.boxed.is_some() || l.dissolving.is_some());
        assert_eq!(music_lines(&mut l), grass(100));
        on(&mut l, 100, ms, &actions);
        assert!(l.boxed.is_none() && l.dissolving.is_none());
        assert!(music_lines(&mut l).is_empty());
    }
}

#[test]
fn a_key_s_step_asks_after_an_event_fired_inside_it() {
    // `find-event`'s three boxes, the last closed at 2260; without a town the scenario's warning
    // after them, its close.
    let (start, actions, ..) = picking("find-event");
    let mut l = towned(start.clone());
    on(&mut l, 0, 2259, &actions);
    assert!(music_lines(&mut l).is_empty());
    on(&mut l, 2259, 2300, &actions);
    assert_eq!(music_lines(&mut l), grass(2260));
    let mut start = start;
    start.kingdom.towns.clear();
    let mut l = towned(start);
    on(&mut l, 0, 2299, &actions);
    assert!(l.boxed.is_some() && music_lines(&mut l).is_empty());
    on(&mut l, 2299, 2400, &enter(2300));
    assert!(l.boxed.is_none());
    assert_eq!(music_lines(&mut l), grass(2360));
}

/// `battle-mine`'s key's step onto a monster's zone's tile (its offer told there), `answered`
/// before or not, run to 200.
fn zoned(answered: bool) -> Loop {
    let (mut start, actions, ..) = battling("battle-mine");
    let mut offer = battled("battle-mine");
    let question = offer.ask.as_mut().unwrap();
    question.attacker = Some(278);
    question.no = Some(Answer::default());
    start.finds = vec![offer];
    let mut l = towned(start);
    if answered {
        l.answered.push(0);
    }
    let step: BTreeMap<_, _> = actions.into_iter().filter(|(t, _)| *t < 200).collect();
    on(&mut l, 0, 200, &step);
    l
}

#[test]
fn a_key_s_step_asks_after_a_monster_s_zone_s_offer_inside_it() {
    let mut l = zoned(false);
    assert!(l.boxed.is_some() && music_lines(&mut l).is_empty());
    let id = h3_ui::message::NO;
    l.close_box(300, id).unwrap();
    assert!(l.boxed.is_none());
    assert_eq!(music_lines(&mut l), grass(300));
    // Answered before: nothing inside the step, asked at its end.
    let mut l = zoned(true);
    assert!(l.boxed.is_none());
    assert_eq!(music_lines(&mut l), grass(100));
}

#[test]
fn a_boat_boarded_or_left_is_the_step_s_visit() {
    // By a key asked at the step's end, before the boat's visit (the boarding's ends there too,
    // the landing's after its dissolve); by a click's walk at the visit's end.
    for (id, end) in [("board", 770), ("land", 250), ("land-walk", 1420)] {
        let (start, actions, ms, _) = boating(id);
        let mut l = towned(start);
        on(&mut l, 0, ms, &actions);
        assert_eq!(music_lines(&mut l), grass(end), "{id}");
    }
}
