//! A computer's turn as the machine that plays it shows it (E24 L6, design-last §9.60 to §9.62): the
//! hourglass by its level, the heroes whose turn comes, what leaves the map in sight.

use super::computers::computing;
use super::*;
use crate::live::{Boat, Facing, LiveHero, TurnStatus};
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

/// Another player's hero of `hero`'s type in `start`, standing on `at`.
fn found(start: &Start, hero: usize, at: Pos) -> SeenHero {
    let facts = start.hover.as_ref().unwrap().facts();
    SeenHero {
        hero: LiveHero {
            at,
            class: 3,
            owner: 1,
            facing: Facing::Right,
            boat: None,
        },
        id: facts.heroes[hero].0,
        own_name: false,
    }
}

#[test]
fn a_hero_found_in_the_fog_he_went_into_walks_on_as_one() {
    // R-l6-2: a hero of the start's goes into the fog, is found there on the viewer's turn (or gone
    // from there) and walks on in sight the next day: one hero of his type stands, on his new tile and
    // under the mouse, however the walk names him.
    let (mut start, actions) = seen();
    start.move_reminder = false;
    let walk = &mut start.turns[0].walks[0];
    let (hero, last) = (walk.hero, walk.steps.len() - 1);
    walk.out = vec![last];
    let end = walk.steps[last].at;
    let next = Hero {
        at: Pos {
            x: end.x,
            y: end.y - 1,
            ..end
        },
        facing: Direction::North,
    };
    for there in [true, false] {
        // Found where he went; or seen again only as he comes into sight there.
        let look = found(&start, hero, end);
        let mut start = start.clone();
        let mut again = start.turns[0].clone();
        again.walks[0] = Steps {
            came: Some(look),
            steps: vec![next],
            out: Vec::new(),
            ..again.walks[0].clone()
        };
        let own = start.turns.last().unwrap().clone();
        start.turns.extend([again, own]);
        let mut l = run(&start, &actions, 1_700);
        assert!(l.ai.is_none() && l.strayed == [hero]);
        let near: Vec<Pos> = (0..9)
            .map(|i| Pos {
                x: end.x + i % 3 - 1,
                y: end.y + i / 3 - 1,
                ..end
            })
            .collect();
        assert!(l.hide(&near) && l.left.is_empty());
        assert!(l.explore(&near));
        assert_eq!(l.left, [hero]);
        if there {
            l.see(&look);
        }
        l.run(1_701, &[Action::Key(Hotkey::EndTurn)]).unwrap();
        l.run(1_702, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
        assert!(l.ai.is_some());
        for t in 1_703..=2_100 {
            l.run(t, &[]).unwrap();
        }
        assert!(l.ai.is_none());
        let facts = l.hover.as_ref().unwrap().facts().heroes.clone();
        let standing: Vec<Pos> = (0..l.heroes.len())
            .filter(|i| !l.left.contains(i) && facts[*i].0 == look.id)
            .map(|i| l.heroes[i].at)
            .collect();
        assert_eq!(standing, [next.at], "{there}");
        assert_eq!(l.drawn().left, l.left);
    }
}

#[test]
fn a_hero_who_goes_into_a_town_is_gone_with_no_dissolve() {
    // R-l6-1: told of the map with the command (`played::hides`), at once and without a sound; the turn
    // over in its last step's millisecond.
    let (mut start, actions) = seen();
    start.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        36,
        |_, _| 2,
        |_, _| None,
    )));
    let hero = start.turns[0].walks[0].hero;
    let look = found(&start, hero, start.heroes[hero].at);
    let over = |start: &Start| {
        let l = run(start, &actions, 1_661);
        (l.ai.is_none(), l.left.clone(), l.dissolving.is_some())
    };
    let walk = &mut start.turns[0].walks[0];
    walk.ends = vec![End {
        after: walk.steps.len(),
        seen: true,
        told: Sighted {
            lost: vec![look.id],
            ..Sighted::default()
        },
        ..End::default()
    }];
    assert_eq!(over(&start), (true, vec![hero], false));
    // One lost in a battle there dissolves.
    let end = &mut start.turns[0].walks[0].ends[0];
    (end.told, end.lost) = (Sighted::default(), vec![hero]);
    assert_eq!(over(&start), (false, vec![hero], true));
}

#[test]
fn the_hourglass_waits_empty_until_its_host_tells_of_points_used() {
    // R-l6-3: the computer thinks before its first command is told: the sand runs, the glass stays
    // empty; a record's turn, which nobody tells of, as before.
    let (mut start, actions) = seen();
    start.turns.truncate(1);
    start.turns[0].open = true;
    start.turns[0].walks.clear();
    start.host = Some(Hosted::default());
    // Its turn from 160 on, a step each 50 ms.
    let l = run(&start, &actions, 420);
    assert_eq!(glass(&l), (0, 5));
}

#[test]
fn one_panel_serves_the_computers_turns_and_its_step_changes_the_crest() {
    // `MCL-STUB-224` lifted (0x415F3E; the step 0x4536F0): the next computer's turn builds no panel; at
    // its next step the crest is its own, the glass empty, and the sand goes on. In a server's game
    // each turn's panel is built anew (message 1016).
    let (mut start, actions) = seen();
    start.host = Some(Hosted::default());
    let mut next = start.turns[0].clone();
    next.turn.player = 2;
    if let Status::Turn(status) = &mut next.turn.status {
        status.crest = 2;
    }
    start.turns[0].walks[0].glass = vec![(0, 0), (3, 6)];
    next.walks[0].glass = vec![(0, 0)];
    start.turns.insert(1, next);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut panels: Vec<[u32; 3]> = Vec::new();
    let mut t = 0;
    while !(l.ai.is_none() && l.next_turn == 3) {
        t += 1;
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        if let Some(Status::Turn(TurnStatus {
            crest, sand, glass, ..
        })) = l.drawn().kingdom.status
            && l.ai.is_some()
            && panels.last() != Some(&[crest, sand, glass])
        {
            panels.push([crest, sand, glass]);
        }
        assert!(t < 9_000, "the turns never end");
    }
    let turned = panels.iter().position(|p| p[0] == 2).unwrap();
    let ([_, sand, full], [_, on, empty]) = (panels[turned - 1], panels[turned]);
    let frames = l.rules.other.sand;
    assert!(sand > 0 && full == 6, "{panels:?}");
    assert_eq!((on, empty), ((sand + 1) % frames, 0));
    // A server's.
    let mut elsewhere = start.clone();
    elsewhere.host = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    elsewhere.turns[1].open = true;
    elsewhere.turns.truncate(2);
    let l = run(&elsewhere, &actions, 200);
    let ai = l.ai.as_ref().unwrap();
    assert_eq!(
        (ai.status.crest, ai.status.sand, ai.status.glass),
        (2, 0, 0)
    );
}

#[test]
fn the_objects_step_as_a_turn_ends_only_where_the_viewer_saw_a_step_in_it() {
    // R-l6-8 (recorded, `game-ai-boat`'s day 3): a pile taken from beside by a hero who took no step:
    // its dissolve over, the turn ends with no step of the objects, the deadline passed moved on.
    let (mut start, actions) = seen();
    let walk = &mut start.turns[0].walks[0];
    let beside = Pos { x: 21, y: 24, z: 0 };
    walk.ends = vec![End {
        after: 0,
        taken: vec![(beside, 0, Fade::Killfade)],
        seen: true,
        ..End::default()
    }];
    walk.steps.clear();
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let mut before = l.steps;
    let mut t = 0;
    loop {
        t += 1;
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        if t > 160 && l.ai.is_none() {
            break;
        }
        before = l.steps;
        assert!(t < 2_000, "the turn never ends");
    }
    assert!(t > 600, "its dissolve took its time: {t} ms");
    assert_eq!((l.steps, l.frame_at), (before, t + 180));
}

#[test]
fn a_hero_chosen_at_once_takes_the_steps_told_later() {
    // R-l6-4's second part: where a turn is taken at once (a server's view's), a hero chosen with no
    // step yet: the steps a graft tells move him, not the hero who walked before him.
    let (mut start, _) = seen();
    start.host = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    start.turns.truncate(1);
    start.turns[0].open = true;
    let hero = start.turns[0].walks[0].hero;
    let other = (0..start.heroes.len()).find(|&i| i != hero).unwrap();
    let step = start.turns[0].walks[0].steps[0];
    let told = Steps {
        steps: vec![step],
        ..start.turns[0].walks[0].clone()
    };
    let first = Steps {
        hero: other,
        ..told.clone()
    };
    let still = Steps {
        steps: Vec::new(),
        ..told.clone()
    };
    start.turns[0].walks = vec![first.clone(), still];
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.run(1, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    l.run(2, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    assert!(l.ai.is_some() && l.drawn.waiting);
    assert_eq!(l.index, Some(hero));
    let mut grown = start.turns[0].clone();
    grown.walks = vec![first, told];
    l.grow_turns(3, &[grown]);
    l.run(3, &[]).unwrap();
    assert_eq!(l.heroes[hero].at, step.at);
}
