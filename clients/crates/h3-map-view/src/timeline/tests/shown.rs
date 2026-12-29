//! A computer's turn as the machine that plays it shows it (E24 L6, design-last §9.60 to §9.62): the
//! hourglass by its level, the heroes whose turn comes, what leaves the map in sight.

use super::computers::computing;
use super::*;
use crate::live::Boat;
use crate::reach::Hosted;

/// `ai-walk`'s start, its computer's walk told by a record as seen, and its input.
fn seen() -> (Start, BTreeMap<u32, Vec<Action>>) {
    let (mut start, actions, ..) = computing("ai-walk");
    start.turns[0].walks[0].seen = Some(true);
    (start, actions)
}

/// The loop of `start` run with `actions` to `until`.
fn run(start: &Start, actions: &BTreeMap<u32, Vec<Action>>, until: u32) -> Loop {
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

/// The hourglass's glass and sand in the computer's turn of `l`.
fn glass(l: &Loop) -> (u32, u32) {
    let ai = l.ai.as_ref().unwrap();
    (ai.status.glass, ai.status.sand)
}

#[test]
fn the_hourglass_rises_to_the_level_its_host_tells() {
    // MCL-Q43 (a): a step every 100 ms from 160, the panel stepped at each one's start past its 50 ms:
    // the glass up a frame a step while below the level told so far, never down; the sand round.
    let (mut start, actions) = seen();
    start.turns[0].walks[0].glass = vec![(0, 3), (5, 6), (8, 5)];
    let at = |t| glass(&run(&start, &actions, t));
    assert_eq!(at(160), (0, 0), "built at the turn's start");
    assert_eq!(at(260), (1, 1));
    assert_eq!(at(460), (3, 3));
    assert_eq!(at(560), (3, 4), "the level reached");
    assert_eq!(at(660), (4, 5), "the level after five steps");
    assert_eq!(at(860), (6, 7));
    assert_eq!(at(1360), (6, 2), "never down");
    // None told (a record's): by the kingdom's points as before.
    let (mut start, actions) = seen();
    start.turns[0].walks[0].glass.clear();
    let before = glass(&run(&start, &actions, 1360));
    assert!(before.0 != 6, "{before:?}");
}

#[test]
fn the_hourglass_runs_while_the_computer_of_this_machine_thinks() {
    // The planning steps the panel (0x42E301 and the others): the turn open after its walk (1660), its
    // host told a level since; every 50 ms. Not in a record (no host), nor where the computer is
    // played elsewhere (a server's view).
    let (mut start, actions) = seen();
    start.turns.truncate(1);
    start.turns[0].open = true;
    start.turns[0].walks[0].glass = vec![(0, 0), (15, 2)];
    let thinks = |host: Option<Hosted>, t| {
        let mut start = start.clone();
        start.host = host;
        glass(&run(&start, &actions, t))
    };
    let here = Some(Hosted::default());
    let (_, sand) = thinks(here.clone(), 1_660);
    assert_eq!(
        thinks(here.clone(), 1_709),
        (thinks(here.clone(), 1_660).0, sand)
    );
    let later = thinks(here, 1_900);
    assert_eq!(later.0, 2);
    assert_ne!(later.1, sand);
    assert_eq!(thinks(None, 1_900), thinks(None, 1_660));
    let elsewhere = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    assert_eq!(thinks(elsewhere, 1_900), (0, 0));
}

#[test]
fn a_hero_whose_turn_comes_is_shown_whether_he_walks_or_not() {
    // MCL-Q45 (a): the computer's hero stands still: the view on him (his tile less the middle,
    // unclamped), a draw kept for the window in the millisecond the turn takes; then the next day.
    let (start, actions) = seen();
    let hero = start.turns[0].walks[0].hero;
    let still = |seen| Steps {
        steps: Vec::new(),
        unseen: Vec::new(),
        out: Vec::new(),
        sea: Vec::new(),
        ends: Vec::new(),
        seen: Some(seen),
        ..start.turns[0].walks[0].clone()
    };
    let shown = |start: &Start| {
        let l = run(start, &actions, 160);
        assert!(l.ai.is_none(), "the turn is over in that millisecond");
        let on_him = l.centred(start.heroes[hero].at);
        l.within.iter().filter(|s| s.view == on_him).count()
    };
    let mut one = start.clone();
    one.turns[0].walks = vec![still(true)];
    assert_eq!(shown(&one), 1);
    // One the viewer does not see, and under Blackout Computer: no view of him.
    let mut hidden = start.clone();
    hidden.turns[0].walks = vec![still(false)];
    assert_eq!(shown(&hidden), 0);
    one.computer.blackout = true;
    assert_eq!(shown(&one), 0);
}

#[test]
fn what_a_computer_s_move_takes_off_the_map_dissolves_one_after_another() {
    // Design-last §9.60: a hero beaten in sight first (`MCL-STUB-88` lifted: `battle_aftermath`), then
    // the command's flags, then the monster its hero beat (`monster_fight`), each `killfade.82M` and
    // eight steps of 65 ms, from the walk's end (1660).
    let (mut start, actions) = seen();
    start.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        36,
        |_, _| 2,
        |_, _| None,
    )));
    let walk = &mut start.turns[0].walks[0];
    let beside = Pos { x: 21, y: 24, z: 0 };
    walk.ends = vec![End {
        after: walk.steps.len(),
        taken: vec![(beside, 0, Fade::Killfade)],
        flags: vec![(3, 1)],
        lost: vec![0],
        seen: true,
        ..End::default()
    }];
    let hero = walk.hero;
    let at = |start: &Start, t| run(start, &actions, t);
    let l = at(&start, 1_661);
    assert!(l.dissolving.is_some());
    assert_eq!((l.drawn.left.as_slice(), l.drawn.gone.len()), (&[0][..], 0));
    assert!(!l.owners.contains(&(3, Some(1))), "the flag after it");
    let l = at(&start, 2_181);
    assert!(l.dissolving.is_some() && l.owners.contains(&(3, Some(1))));
    assert_eq!(*l.drawn.gone, [0]);
    let l = at(&start, 2_710);
    assert!(l.dissolving.is_none() && l.ai.is_none());
    // The walking hero himself: gone, the turn on after it.
    let mut own = start.clone();
    let end = &mut own.turns[0].walks[0].ends[0];
    (end.lost, end.taken) = (vec![hero], Vec::new());
    let l = at(&own, 1_661);
    assert!(l.dissolving.is_some() && l.hero.is_none());
    assert_eq!(l.drawn.left, [hero]);
    let l = at(&own, 2_200);
    assert!(l.ai.is_none() && l.drawn.left == [hero]);
    // Out of the viewer's sight, and under Blackout Computer, at once.
    let mut hidden = start.clone();
    hidden.turns[0].walks[0].ends[0].seen = false;
    let mut black = start;
    black.computer.blackout = true;
    for (start, over) in [(hidden, 1_661), (black, 161)] {
        let l = at(&start, over);
        assert!(l.dissolving.is_none() && l.ai.is_none());
        assert_eq!((l.drawn.left.as_slice(), l.drawn.gone.len()), (&[0][..], 1));
    }
}

#[test]
fn a_hero_gone_into_the_fog_is_not_where_he_was_once_that_is_explored() {
    // MCL-Q44 (a): the computer's hero steps out of the viewer's sight with its walk's last step and
    // stands there, under the shroud. What it does after is not told: once a tile it stands on or
    // beside is explored it is off the map (one still there comes with what was explored).
    let (mut start, actions) = seen();
    let walk = &mut start.turns[0].walks[0];
    let (hero, last) = (walk.hero, walk.steps.len() - 1);
    walk.out = vec![last];
    let mut l = run(&start, &actions, 1_700);
    let at = l.heroes[hero].at;
    assert_eq!((l.strayed.as_slice(), l.ai.is_none()), (&[hero][..], true));
    let near: Vec<Pos> = (0..9)
        .map(|i| Pos {
            x: at.x + i % 3 - 1,
            y: at.y + i / 3 - 1,
            z: at.z,
        })
        .collect();
    assert!(l.hide(&near));
    // Far from it nothing changes; the hero walking now is never taken off.
    let far = Pos { x: 0, y: 0, z: 0 };
    l.hide(&[far]);
    assert!(l.explore(&[far]));
    l.index = Some(hero);
    assert!(l.explore(&near[..1]));
    assert_eq!((l.strayed.as_slice(), l.left.len()), (&[hero][..], 0));
    l.index = None;
    assert!(l.explore(&near[1..2]));
    assert_eq!((l.strayed.len(), l.left.as_slice()), (0, &[hero][..]));
    // A step back into the viewer's sight ends it.
    start.turns[0].walks[0].out = vec![last - 1];
    assert!(run(&start, &actions, 1_700).strayed.is_empty());
}

#[test]
fn a_hero_comes_out_of_the_fog_in_the_boat_he_is_told_in() {
    // R3-6 since E24 L6: a computer's hero boarded out of the viewer's sight; the step that brings him
    // back is one the viewer sees, in his boat from its first frame to the walk's end.
    let (mut start, actions) = seen();
    start.boats.sailed = vec![None; start.heroes.len()];
    let walk = &mut start.turns[0].walks[0];
    let hero = walk.hero;
    walk.sea = vec![(0, Sea::Seen(Some(2)))];
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut walked = 0;
    for t in 1..=1_700 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        // Between two tiles.
        if l.ai.is_some() && l.walk.offset != [0, 0] {
            walked += 1;
            let boat = Some(Boat { kind: 2, colour: 1 });
            let shown = (l.index, l.drawn().boats.sailed[hero]);
            assert_eq!(shown, (Some(hero), boat), "{t} ms");
        }
    }
    assert!(walked > 100, "{walked} ms on its way");
}
