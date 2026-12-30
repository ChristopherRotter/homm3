//! A battle's end on the map in its one order (E24 L4, `docs/epics/E24-design-last.md` §9.40): the
//! level-ups, the raised creatures' box, who leaves, the handler's rest and the visit that goes on
//! after a guard's.

use super::*;

use h3_ui::message::Style;

use super::battles::{
    AT, BATTLE, OBJECT, as_record, battled, defended, fight, first_town, hidden, humans,
    record_walk, run_start,
};
use super::timeouts::{clock, expired_at};
use super::turns::laid;
use super::visits::told;
use crate::engine::follow;

/// The key's step north at 100 onto the find, then Enter at each of `closes`.
fn north(closes: &[u32]) -> BTreeMap<u32, Vec<Action>> {
    let mut actions = BTreeMap::from([
        (100, vec![Action::Step(Direction::North)]),
        (160, vec![Action::Up]),
    ]);
    for &t in closes {
        actions.insert(t, vec![Action::BoxKey(Key::Ok)]);
        actions.insert(t + 10, vec![Action::BoxKeyUp(Key::Ok)]);
    }
    actions
}

/// A level-up with no offer.
fn level(level: u8) -> LevelBox {
    LevelBox {
        level,
        dialog: laid(&format!("Level {level}."), Style::Ok),
        offers: Vec::new(),
        primary: 0,
        chosen: None,
        hosted: false,
    }
}

/// The sounds played once from the loop's cues, each with its millisecond.
fn sounds(l: &mut Loop) -> Vec<(u32, String)> {
    (l.take_cues().into_iter())
        .filter_map(|(t, cue)| match cue {
            Cue::Effect { name, .. } => Some((t, name)),
            Cue::EffectEnd(name) => Some((t, format!("end {name}"))),
            _ => None,
        })
        .collect()
}

/// The open box's text, none open.
fn open_text(l: &Loop) -> Option<String> {
    let open = l.boxed.as_ref()?;
    let texts = [
        "Raised.",
        "Treasure.",
        "Level 2.",
        "Learned.",
        "Taken.",
        "Mine?",
        "Victory.",
        "Beware.",
    ];
    texts
        .iter()
        .find(|t| {
            let laid = [Style::Ok, Style::OkCancel].map(|style| laid(t, style));
            laid.iter().any(|l| **l == open.open.message)
        })
        .map(|t| (*t).to_string())
}

/// `battle-won`'s record: the Peasants fought at once with `fight` and level-ups `levels`.
fn won(fight: Fight, levels: Vec<LevelBox>) -> Start {
    let mut start = as_record("battle-won", vec![record_walk(AT, Some(BATTLE))]);
    start.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        36,
        |_, _| 2,
        |_, _| None,
    )));
    start.finds[0].walk = Some(0);
    start.finds[0].fight = Some(fight);
    start.finds[0].levels = levels;
    start
}

#[test]
fn a_won_battle_tells_its_levels_its_raised_and_its_treasure_before_the_monster_goes() {
    // `adventure_battle` 0x4AE324, 0x4AE50E, then `monster_fight` 0x4A6CBC: the winner's level-up at
    // the map's return, then a pickup's sound with the raised creatures' box, ended at its close
    // (0x4AE674), then the treasure's box, then `killfade.82M` with the dissolve.
    let rest = Answer {
        boxes: vec![(laid("Treasure.", Style::Ok), Gain::default())],
        ..Answer::default()
    };
    let start = won(
        Fight {
            wake: Wake {
                raised: Some(laid("Raised.", Style::Ok)),
                rest: Some(Box::new(rest)),
                ..Wake::default()
            },
            ..fight(0, AfterBattle::Taken)
        },
        vec![level(2)],
    );
    let actions = north(&[500, 1_000, 1_200, 1_400]);
    let at = |t| open_text(&run_start(&start, &actions, t));
    let back = 510 + 250;
    assert_eq!(at(back), Some("Level 2.".into()));
    assert_eq!(at(1_010), Some("Raised.".into()));
    assert_eq!(at(1_210), Some("Treasure.".into()));
    let mut l = run_start(&start, &actions, 1_410);
    assert!(l.boxed.is_none() && l.drawn().gone.contains(&OBJECT));
    let heard = sounds(&mut l);
    let pickup = &rules(Bugs::Original).finds.pickups[0];
    let of = |t: u32| -> Vec<&str> {
        let at = heard.iter().filter(|(s, _)| *s == t);
        at.map(|(_, name)| name.as_str()).collect()
    };
    assert_eq!(of(1_010), [pickup.as_str()]);
    assert_eq!(of(1_210), [format!("end {pickup}")]);
    assert_eq!(of(1_410), [rules(Bugs::Original).finds.killfade.as_str()]);
    // The same with no sound of the loop's.
    let mut silent = start.clone();
    silent.sound = None;
    let l = run_start(&silent, &actions, 1_210);
    assert_eq!(open_text(&l), Some("Treasure.".into()));
}

#[test]
fn an_event_warns_before_its_guards_battle_and_rewards_after_it() {
    // `event_fire` 0x4A0ED0: its box, the battle, its rewards' boxes with their level-ups after the
    // winner's own; a reward without a box ends the visit.
    let zone = Pos { x: 5, y: 4, z: 0 };
    let rest = Answer {
        boxes: vec![(laid("Learned.", Style::Ok), Gain::default())],
        levels: vec![level(2)],
        ..Answer::default()
    };
    let mut start = as_record("battle-won", vec![record_walk(zone, Some(BATTLE))]);
    start.finds = vec![Found {
        first: vec![(laid("Beware.", Style::Ok), Gain::default())],
        blocks: None,
        fight: Some(Fight {
            wake: Wake {
                rest: Some(Box::new(rest)),
                ..Wake::default()
            },
            ..fight(0, AfterBattle::Boxes)
        }),
        walk: Some(0),
        gain: Gain {
            mana: 0,
            morale: [1; 2],
            ..Gain::default()
        },
        ..battled("battle-won")
    }];
    let actions = north(&[1_000, 1_500, 2_000, 2_300]);
    let at = |t| {
        let l = run_start(&start, &actions, t);
        (open_text(&l), l.switched(BATTLE))
    };
    assert_eq!(at(900), (Some("Beware.".into()), false));
    assert_eq!(at(1_400), (None, true));
    assert_eq!(at(1_510 + 250), (Some("Learned.".into()), true));
    assert_eq!(at(2_010), (Some("Level 2.".into()), true));
    assert_eq!(at(2_310), (None, true));
    // One that gives nothing with its warning.
    let mut bare = start.clone();
    bare.finds[0].gain = Gain::default();
    let l = run_start(&bare, &actions, 1_400);
    assert!(l.boxed.is_none() && l.switched(BATTLE));
}

#[test]
fn a_draw_takes_the_selected_hero_then_the_defending_one() {
    // `adventure_battle` 0x4AE860: `battle_aftermath` for the attacker, then for the defender, each
    // with `killfade.82M` and its dissolve; the next choice before the second (recorded,
    // `after-draw`), made again after it, sleep's button lit by the visit's end.
    let (mut start, actions, ..) = humans("seat-human-hero");
    let drawn = Found {
        fight: Some(Fight {
            defender: Some(Defender::Hero),
            ..fight(-1, AfterBattle::Draw)
        }),
        ..defended("seat-human-hero")
    };
    start.finds = vec![drawn];
    start.chosen.towns = vec![Some(first_town())];
    start.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        36,
        |_, _| 2,
        |_, _| None,
    )));
    let mut l = run_start(&start, &actions, 1_310);
    assert!(l.hero.is_none() && l.left.len() == 1 && l.dissolving.is_some());
    let first = l.left.clone();
    for t in 1_311..=1_830 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.left[..1], first[..]);
    assert!(l.left.len() == 2 && l.dissolving.is_some());
    // The second stands on the minimap until its dissolve's end.
    let before = l.dissolving.as_ref().map(|d| d.before.left.clone());
    assert_eq!(before, Some(first));
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert!(!l.buttons().sleep && !l.cursor().shown);
    for t in 1_831..=2_350 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.dissolving.is_none() && l.cursor().shown && l.buttons().sleep);
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    // In play disabled (MCL-QUIRK-116).
    let mut fixed = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    for t in 1..=2_350 {
        let given = actions.get(&t).map_or(&[][..], Vec::as_slice);
        fixed.run(t, given).unwrap();
    }
    assert_eq!(fixed.kingdom.selected, Selected::Town(0));
    assert!(fixed.cursor().shown && !fixed.buttons().sleep);
    let killfade = rules(Bugs::Original).finds.killfade.clone();
    let faded: Vec<u32> = (sounds(&mut l).into_iter())
        .filter(|(_, name)| *name == killfade)
        .map(|(t, _)| t)
        .collect();
    assert_eq!(faded, [1_310, 1_830]);
    // A town's garrison hero, on no tile of the map: nothing after the attacker's.
    let mut start = start.clone();
    start.finds[0].at = Pos { x: 1, y: 1, z: 0 };
    let mut l = run_start(&start, &BTreeMap::new(), 0);
    let l = &mut l;
    let drawn = start.finds[0].fight.clone().unwrap();
    l.switching = Some(Switching {
        phase: Phase::Map,
        start: 1,
        before: Arc::new(l.drawn().clone()),
        find: 0,
        fight: drawn,
        rest: None,
        hidden: Hidden::default(),
        answered: 0,
    });
    let switching = l.switching.take().unwrap();
    l.after_battle(2, switching).unwrap();
    for t in 3..=522 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.dissolving.is_none() && l.left.len() == 1);
}

/// A guard on an entrance and the visit that goes on after it (E24 L4, §9.41): the Peasants met
/// where the walk east ended, then the find `after`.
fn guarded(guard: Found, after: Found) -> Start {
    let east = Pos { x: 6, y: 5, z: 0 };
    let mut start = as_record("battle-won", vec![record_walk(east, None)]);
    let after = Found {
        at: east,
        walk: Some(follow(0)),
        ..after
    };
    let guard = Found {
        at: east,
        blocks: None,
        walk: Some(0),
        ..guard
    };
    start.finds = vec![guard, after];
    start
}

#[test]
fn the_entrance_s_visit_goes_on_after_its_guard_s() {
    // `after_step_guard_check` 0x480090, then `visit_and_update` (ADV-MON-006): a guard fought, one
    // that joins and one let go, each taken off, then the object's box.
    let step = |closes: &[u32]| {
        let mut actions = north(closes);
        actions.insert(100, vec![Action::Step(Direction::East)]);
        actions
    };
    let fought = Found {
        fight: Some(Fight {
            object: Some(OBJECT),
            ..fight(0, AfterBattle::Taken)
        }),
        ..battled("battle-won")
    };
    let start = guarded(fought, told(0, "Taken.", Gain::default()));
    let actions = step(&[600]);
    let at = |t| open_text(&run_start(&start, &actions, t));
    // The battle closed at 610, the map whole 250 ms on, the dissolve's 520 after it.
    assert_eq!(at(610 + 250 + 519), None);
    assert_eq!(at(610 + 250 + 520), Some("Taken.".into()));
    // An answer: joined or let go, taken with `killfade.82M`.
    let asked = Found {
        fight: None,
        ask: Some(Question {
            asked: laid("Mine?", Style::OkCancel),
            chooses: false,
            yes: Some(Answer {
                taken: Some((OBJECT, Fade::Killfade)),
                ..Answer::default()
            }),
            no: None,
            attacker: Some(278),
            second: None,
            hosted: None,
            window: false,
            shipyard: None,
        }),
        ..battled("battle-won")
    };
    let start = guarded(asked, told(0, "Taken.", Gain::default()));
    let actions = step(&[600]);
    let l = run_start(&start, &actions, 610 + 520);
    assert_eq!(open_text(&l), Some("Taken.".into()));
    assert!(l.drawn().gone.contains(&OBJECT));
    // One that shows no box (a flag alone): the visit's end.
    let bare = Found {
        first: Vec::new(),
        flag: Some((OBJECT, 3)),
        ..told(0, "", Gain::default())
    };
    let mut start = start.clone();
    start.finds[1] = Found {
        at: start.finds[0].at,
        walk: Some(follow(0)),
        ..bare
    };
    let l = run_start(&start, &actions, 610 + 520);
    assert!(l.boxed.is_none() && l.idle());
    assert_eq!(l.owners.to_vec(), [(OBJECT, Some(3))]);
    assert!(!l.finds[1].guards() && l.finds[0].guards());
}

#[test]
fn a_hidden_battle_s_boxes_come_after_its_window() {
    // `battle_end` 0x477951, 0x47795D: Eagle Eye's and the captured artifacts' boxes after the
    // result window, each with a pickup's sound; the questions of its spoils before it, after the
    // ones the battle asked.
    let mut boxes = hidden(0, [Some(false), None], Some(0));
    let spoils = boxes.asks.pop().unwrap();
    boxes.after = vec![laid("Learned.", Style::Ok), laid("Taken.", Style::Ok)];
    let mut army = [None; 7];
    army[0] = Some(Stack {
        creature: 2,
        count: 4,
    });
    let start = won(
        Fight {
            hidden: Some(boxes.clone()),
            army: Some(army),
            mana: Some(3),
            wake: Wake {
                gain: Gain {
                    skills: [2, 0, 0, 0],
                    ..Gain::default()
                },
                ..Wake::default()
            },
            ..fight(0, AfterBattle::Taken)
        },
        Vec::new(),
    );
    let actions = north(&[300, 400, 500, 600]);
    let at = |t| open_text(&run_start(&start, &actions, t));
    assert_eq!(at(310), Some("Victory.".into()));
    assert_eq!(at(410), Some("Learned.".into()));
    assert_eq!(at(510), Some("Taken.".into()));
    // No message the session kept closes any of them (R-join-9: play's report told that one did).
    let told = |t| run_start(&start, &actions, t).box_told();
    assert_eq!(
        [290, 310, 410, 510, 610].map(told),
        [true, true, true, true, false]
    );
    // The result window stands under them.
    let under = |t| run_start(&start, &actions, t).drawn().under.is_some();
    assert_eq!([310, 410, 510, 610].map(under), [false, true, true, false]);
    // The hero with what the battle left it at the map's return, not before.
    let left = |l: &Loop| match &l.kingdom.status {
        Some(Status::Hero(hero)) => (hero.army == army, hero.mana == Some(3), hero.skills[0]),
        other => panic!("the hero's window: {other:?}"),
    };
    let attack = left(&run_start(&start, &actions, 1)).2;
    let before = (false, false, attack);
    assert_eq!(left(&run_start(&start, &actions, 510)), before);
    let mut l = run_start(&start, &actions, 610);
    assert_eq!(left(&l), (true, true, attack + 2));
    // The mouse: the busy cursor at a question, the battle's pointer over the result, a box's own.
    let set = rules(Bugs::Original);
    let cursor = |t| {
        let l = run_start(&start, &actions, t);
        [l.cursor().kind, l.cursor().frame]
    };
    assert_eq!(cursor(290), [DEFAULT_CURSOR, set.busy]);
    assert_eq!(cursor(310), [BATTLE_CURSOR, set.battle_cursor]);
    assert_eq!(cursor(410), [DEFAULT_CURSOR, 0]);
    // The palettes' period under them.
    let cycled = |t| run_start(&start, &actions, t).ticks;
    assert_eq!([290, 310, 420, 530].map(cycled), [2, 3, 4, 5]);
    assert!(l.drawn().gone.contains(&OBJECT));
    let pickups = &rules(Bugs::Original).finds.pickups;
    let heard = sounds(&mut l);
    for t in [410, 510] {
        assert!(
            heard
                .iter()
                .any(|(at, name)| *at == t && pickups.contains(name))
        );
    }
    // Live: the host's questions, then those the battle's end gave with its result.
    let mut l = run_start(&start, &BTreeMap::new(), 0);
    l.host = Some(Arc::new(Hosted {
        hidden: vec![(BATTLE, boxes.asks[0].clone())],
        ..Hosted::default()
    }));
    let given = Hidden {
        asks: vec![spoils.clone()],
        ..boxes
    };
    let mut hosted = fight(0, AfterBattle::Taken);
    hosted.hidden = Some(given.clone());
    l.hidden_out(1, (0, Due::None), hosted.clone(), None);
    let asks = |l: &Loop| l.switching.as_ref().map(|s| s.hidden.asks.len());
    assert_eq!(asks(&l), Some(2));
    // Given while the battle's boxes are up.
    hosted.hidden = Some(Hidden::default());
    l.switching = None;
    l.hidden_out(1, (0, Due::None), hosted.clone(), None);
    assert_eq!(asks(&l), Some(1));
    let fought = Fought {
        fight: Fight {
            hidden: Some(given),
            ..hosted
        },
        answer: None,
        levels: Vec::new(),
    };
    l.add_battle(BATTLE, Some(&fought), None);
    let taken = l
        .switching
        .as_ref()
        .map(|s| (s.hidden.asks.len(), s.hidden.after.len()));
    assert_eq!(taken, Some((2, 2)));
}

#[test]
fn a_walk_s_fight_s_rest_is_given_again_after_the_levels() {
    // Live, the engine's reward comes after the winner's levels (GAM-DEC-007): the find's fight, the
    // switch under way and the rest waiting take it; another battle's nothing.
    let rest = |text: &str| Answer {
        boxes: vec![(laid(text, Style::Ok), Gain::default())],
        ..Answer::default()
    };
    let hosting = |answer: &Answer| Fight {
        wake: Wake {
            rest: Some(Box::new(answer.clone())),
            ..Wake::default()
        },
        ..fight(0, AfterBattle::Boxes)
    };
    let stale = rest("Beware.");
    let mut start = won(hosting(&stale), Vec::new());
    start.host = Some(Hosted::default());
    let mut l = run_start(&start, &BTreeMap::new(), 0);
    let held = |l: &Loop| {
        let own = l.finds[0].fight.as_ref().and_then(|f| f.wake.rest.clone());
        let under = l.switching.as_ref().and_then(|s| s.fight.wake.rest.clone());
        [own, under].map(|r| r.map(|r| *r))
    };
    l.switching = Some(Switching {
        phase: Phase::Battle,
        start: 1,
        before: Arc::new(l.drawn().clone()),
        find: 0,
        fight: hosting(&stale),
        rest: None,
        hidden: Hidden::default(),
        answered: 0,
    });
    l.add_rest(9, &rest("Taken."));
    assert_eq!(held(&l), [Some(stale.clone()), Some(stale)]);
    let given = rest("Taken.");
    l.add_rest(BATTLE, &given);
    start.add_rest(BATTLE, &given);
    assert_eq!(held(&l), [Some(given.clone()), Some(given.clone())]);
    let own = start.finds[0]
        .fight
        .as_ref()
        .and_then(|f| f.wake.rest.as_deref());
    assert_eq!(own, Some(&given));
    // The finds of what goes on after it, the host's too.
    let known = l.finds.len();
    l.add_finds(&[told(1, "Taken.", Gain::default())]);
    assert_eq!(l.finds.len(), known + 1);
}

#[test]
fn a_lost_hero_s_next_choice_is_made_once_or_twice_by_what_it_lost_to() {
    // R-l4-2: `monster_battle` 0x4AC917 and `bank_battle_reward` 0x4ABEEA choose again after
    // `adventure_battle`'s own choice, so of two towns the second is shown (recorded, `after-lost`); every
    // other object's guards' battle chooses once. A draw's garrison hero, on no tile, chooses as it leaves.
    for class in [16, 24, 25, 54, 63, 84, 85] {
        assert!(chooses_twice(class, None), "{class}");
    }
    assert!(chooses_twice(53, None) && !chooses_twice(53, Some(1)));
    for class in [5, 6, 26, 79, 93, 17, 98] {
        assert!(!chooses_twice(class, None), "{class}");
    }
    let (mut start, actions, ..) = humans("seat-human-hero");
    let town = start.kingdom.towns[0];
    start.kingdom.towns.push(town);
    start.chosen.towns = vec![Some(first_town()), Some(first_town())];
    let chosen = |fight: Fight, away: bool| {
        let mut start = start.clone();
        start.finds[0].fight = Some(fight);
        // (The switch under way: the walk found its battle.)
        let mut l = run_start(&start, &actions, 600);
        if away {
            Arc::make_mut(&mut l.finds)[0].at = Pos { x: 1, y: 1, z: 0 };
        }
        for t in 601..=1_310 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        // The gold a surrender paid is the engine's by then: the bar with the visit's end (R-l4-5).
        let bar = [9, 0, 0, 0, 0, 0, 0];
        l.host = Some(Arc::new(Hosted {
            treasury: vec![(1_000, bar)],
            ..Hosted::default()
        }));
        for t in 1_311..=1_830 {
            l.run(t, &[]).unwrap();
        }
        assert_eq!(l.drawn().kingdom.resources, bar);
        l.kingdom.selected
    };
    let lost = |again: bool| Fight {
        wake: Wake {
            again,
            ..Wake::default()
        },
        ..fight(1, AfterBattle::Lost)
    };
    assert_eq!(chosen(lost(false), false), Selected::Town(0));
    assert_eq!(chosen(lost(true), false), Selected::Town(1));
    let drawn = Fight {
        defender: Some(Defender::Hero),
        ..fight(-1, AfterBattle::Draw)
    };
    assert_eq!(chosen(drawn, true), Selected::Town(1));
}

#[test]
fn the_time_run_out_under_a_battle_s_box_ends_what_it_held() {
    // R-l4-7: the raised creatures' box gone with the turn: nothing of the battle left to a later
    // level-up. The boxes of a hidden battle stay (the original's timer stands through the battle:
    // 0x4AD4AC to 0x4AE942), each told once, the expiry's box after them.
    let hosted = |mut start: Start| {
        start.clock = Some(clock(true));
        start
    };
    let raised = hosted(won(
        Fight {
            wake: Wake {
                raised: Some(laid("Raised.", Style::Ok)),
                gain: Gain {
                    skills: [2, 0, 0, 0],
                    ..Gain::default()
                },
                ..Wake::default()
            },
            ..fight(0, AfterBattle::Taken)
        },
        Vec::new(),
    ));
    let attack = |l: &Loop| match &l.kingdom.status {
        Some(Status::Hero(hero)) => hero.skills[0],
        other => panic!("the hero's window: {other:?}"),
    };
    let [before, l] = expired_at(&raised, &north(&[500]), 900);
    assert_eq!(open_text(&before), Some("Raised.".into()));
    assert!(l.boxed.as_ref().is_some_and(|b| b.told == Told::Expired));
    assert!(l.chosen_again.is_none() && l.raised_sound.is_none());
    assert_eq!(attack(&l), attack(&before) + 2);
    let mut boxes = hidden(0, [None, None], Some(0));
    boxes.asks.clear();
    boxes.after = vec![laid("Learned.", Style::Ok)];
    let over = hosted(won(
        Fight {
            hidden: Some(boxes),
            ..fight(0, AfterBattle::Taken)
        },
        Vec::new(),
    ));
    let [_, mut l] = expired_at(&over, &north(&[300]), 500);
    let keys = north(&[600]);
    let (mut shown, mut t) = (Vec::new(), 501);
    while l.boxed.as_ref().is_none_or(|b| b.told != Told::Expired) {
        assert!(t < 2_500, "no expiry's box");
        shown.extend(open_text(&l).filter(|text| shown.last() != Some(text)));
        l.run(t, keys.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        t += 1;
    }
    assert_eq!(shown, ["Learned."]);
    assert!(l.switching.is_none() && l.drawn().under.is_none());
    // A question of a battle not over stays the host's.
    let asked = hosted(won(
        Fight {
            hidden: Some(hidden(0, [None, None], None)),
            ..fight(0, AfterBattle::Taken)
        },
        Vec::new(),
    ));
    let [before, l] = expired_at(&asked, &north(&[]), 400);
    assert!(matches!(
        before.boxed,
        Some(Boxed {
            told: Told::Hidden(0),
            ..
        })
    ));
    assert!(l.switching.is_some());
}

#[test]
fn a_key_of_the_guard_s_dissolve_is_none_of_the_next_visit_s_box() {
    // R-l4-13: a box empties the input as it opens (`message_box` 0x4F6570).
    let fought = Found {
        fight: Some(Fight {
            object: Some(OBJECT),
            ..fight(0, AfterBattle::Taken)
        }),
        ..battled("battle-won")
    };
    let start = guarded(fought, told(0, "Taken.", Gain::default()));
    let mut actions = north(&[600]);
    actions.insert(100, vec![Action::Step(Direction::East)]);
    actions.insert(1_000, vec![Action::BoxKey(Key::Ok)]);
    let l = run_start(&start, &actions, 610 + 250 + 520);
    assert_eq!(open_text(&l), Some("Taken.".into()), "its OK as laid out");
}
