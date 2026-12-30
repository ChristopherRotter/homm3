//! The adventure options, the puzzle map, the scenario information and the dig (E24 L8, design-last
//! §9.80 to §9.84): asked of play's host, what each close does, the dig's boxes, its sound's wait and
//! its end, an Obelisk's puzzle map in its visit, the sounds.

use super::*;

use alloc::string::String;

use h3_ui::message::{Key, Style};

use crate::adventure_options::{Choice, Enabled};
use crate::live::Cast;
use crate::reach::Stand;
use crate::replay::Replay;
use crate::sound::{Cue, Sound};
use crate::timeline::Told;
use crate::timeline::screens::{
    Dig, DigAsked, Dug, Leave, Screen, ScreenAsked, ScreensHost, Shortcut, Shut,
};

use super::casts::casting;
use super::played::closing;
use super::turns::laid;
use super::waiting::{waiting, waiting_start};

/// `cast-fly`'s map live, all four the host's, with sound.
fn hosted() -> Start {
    let (mut start, ..) = casting("cast-fly");
    start.live = true;
    start.host = Some(Hosted {
        worlds: true,
        screens: all(),
        ..Hosted::default()
    });
    start.casts.clear();
    start.cast_boxes.clear();
    start.cast_gates.clear();
    let tiles = crate::sound::tests::tiles(72, |_, _| 2, |_, _| Some(3));
    start.sound = Some(crate::sound::tests::sound(tiles));
    start
}

fn all() -> ScreensHost {
    ScreensHost {
        options: true,
        puzzles: true,
        scenarios: true,
        digs: true,
        ..ScreensHost::default()
    }
}

/// The options' button's key down and up at `t`.
fn options(l: &mut Loop, t: u32) {
    let keys = [
        Action::Key(Hotkey::Adventure),
        Action::KeyUp(Hotkey::Adventure),
    ];
    l.run(t, &keys).unwrap();
}

fn cues(l: &mut Loop) -> Vec<Cue> {
    let cues = l.sound.as_mut().map(Sound::take).unwrap_or_default();
    cues.into_iter().map(|(_, cue)| cue).collect()
}

const MINE: Enabled = Enabled {
    dig: true,
    replay: false,
};

#[test]
fn the_options_put_the_hero_down_and_their_ok_lifts_it_again() {
    let start = hosted();
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.lifted = true;
    options(&mut l, 5);
    let asked = ScreenAsked {
        at: 5,
        screen: Screen::Options(MINE),
    };
    assert_eq!(l.screen_asked(), Some(asked));
    assert!(!l.lifted && !l.under_dialog(5) && l.under_dialog(6));
    // The map still under it; another's close leaves it asked.
    l.run(6, &[]).unwrap();
    l.close_screen(3, Shut::Puzzle, None);
    assert_eq!(l.screen_asked(), Some(asked));
    l.view.x += 3;
    l.close_screen(5, Shut::Options(None), Some(closing(20)));
    assert_eq!(l.screen_asked(), None);
    l.run(20, &[]).unwrap();
    // OK: the hero lifted as it was, the view on it.
    assert!(l.lifted && !l.screens.lifts);
    assert_eq!(l.view, l.centred(l.hero.unwrap().at));
    // One that stood stays standing, the view where it was.
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.lifted = false;
    options(&mut l, 5);
    l.view.x += 3;
    let view = l.view;
    l.close_screen(5, Shut::Options(None), Some(closing(20)));
    l.run(20, &[]).unwrap();
    assert!(!l.lifted && l.view == view);
}

#[test]
fn a_run_again_keeps_what_the_host_closed() {
    let start = hosted();
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.give(5, Action::Shortcut(Shortcut::Scenario));
    assert!(replay.at(10).is_ok());
    let asked = replay.screen_asked().unwrap();
    assert_eq!((asked.at, asked.screen), (5, Screen::Scenario));
    // Not opened: nothing asked any more.
    replay.close_screen(5, Shut::Scenario, None);
    assert_eq!(replay.screen_asked(), None);
    replay.give(30, Action::Shortcut(Shortcut::Puzzle));
    assert!(replay.at(40).is_ok());
    replay.close_screen(30, Shut::Puzzle, Some(closing(50)));
    assert!(replay.at(60).is_ok());
    assert_eq!(replay.screen_asked(), None);
    // The dig's answer the same way.
    replay.give(70, Action::Shortcut(Shortcut::Dig));
    assert!(replay.at(75).is_ok());
    let asked = replay.dig_asked().unwrap();
    assert_eq!(asked.at, 70);
    replay.add_dig(&asked, &Arc::new(Dig::default()));
    assert!(replay.at(80).is_ok());
    assert_eq!(replay.dig_asked(), None);
    // Heard over the view of the world.
    replay.puzzle_over_world(90, true);
    replay.puzzle_over_world(95, false);
    assert!(replay.at(100).is_ok());
    // One the host closed at that millisecond already is not asked again (a loop started afresh).
    let mut again = start;
    if let Some(host) = &mut again.host {
        host.closed.push(5);
    }
    let mut l = Loop::start(rules(Bugs::Fixed), &again).unwrap();
    l.run(5, &[Action::Shortcut(Shortcut::Puzzle)]).unwrap();
    assert_eq!(l.screen_asked(), None);
}

#[test]
fn the_puzzle_map_silences_the_map_and_its_close_draws_it_again() {
    let start = hosted();
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.lifted = true;
    l.run(1, &[]).unwrap();
    let _ = cues(&mut l);
    let sound = l.rules.puzzle.clone();
    assert_eq!(sound, "Obelisk.wav");
    l.run(5, &[Action::Shortcut(Shortcut::Puzzle)]).unwrap();
    assert_eq!(l.screen_asked().map(|a| a.screen), Some(Screen::Puzzle));
    let given = cues(&mut l);
    assert!(given.contains(&Cue::Fade) && given.contains(&Cue::effect(sound.clone())));
    // P lifts nothing after it: the hero stands.
    l.close_screen(5, Shut::Puzzle, Some(closing(20)));
    l.run(20, &[]).unwrap();
    assert!(!l.lifted && l.cursor.shown && l.pointer == closing(20).point);
    let given = cues(&mut l);
    assert_eq!(given.first(), Some(&Cue::EffectEnd(sound.clone())));
    assert!(given.iter().any(|c| matches!(c, Cue::Music(_))));
    // By the options' button the hero is lifted again after it.
    l.lifted = true;
    options(&mut l, 30);
    let chosen = Shut::Options(Some(Choice::Puzzle));
    l.close_screen(30, chosen, Some(closing(40)));
    l.run(40, &[]).unwrap();
    assert_eq!(
        l.screen_asked(),
        Some(ScreenAsked {
            at: 40,
            screen: Screen::Puzzle
        })
    );
    l.close_screen(40, Shut::Puzzle, Some(closing(60)));
    l.run(60, &[]).unwrap();
    assert!(l.lifted);
    // Over the view of the world its sounds alone: no surroundings at its close.
    let _ = cues(&mut l);
    l.puzzle_over_world(70, true);
    l.puzzle_over_world(75, false);
    for t in 70..=75 {
        l.run(t, &[]).unwrap();
    }
    let given = cues(&mut l);
    assert_eq!(given.iter().filter(|c| **c == Cue::Fade).count(), 1);
    assert!(given.contains(&Cue::EffectEnd(sound)));
    assert!(!given.iter().any(|c| matches!(c, Cue::Loop { .. })));
    // Without sound nothing is asked of one.
    l.sound = None;
    l.puzzle_over_world(80, true);
    l.run(80, &[Action::Shortcut(Shortcut::Puzzle)]).unwrap();
    l.close_screen(80, Shut::Puzzle, Some(closing(90)));
    l.run(90, &[]).unwrap();
    assert_eq!(l.screen_asked(), None);
}

#[test]
fn the_options_open_the_other_windows_after_their_own() {
    let start = hosted();
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.lifted = true;
    let choose = |l: &mut Loop, t: u32, choice: Choice| {
        options(l, t);
        let shut = Shut::Options(Some(choice));
        l.close_screen(t, shut, Some(closing(t + 5)));
        l.run(t + 5, &[]).unwrap();
    };
    choose(&mut l, 10, Choice::Scenario);
    assert_eq!(l.screen_asked().map(|a| a.screen), Some(Screen::Scenario));
    assert!(!l.lifted);
    l.close_screen(15, Shut::Scenario, Some(closing(20)));
    l.run(20, &[]).unwrap();
    assert!(l.lifted && l.screen_asked().is_none());
    // The view of the world, closed as V's.
    choose(&mut l, 30, Choice::World);
    assert_eq!(l.world_asked(), Some(35));
    assert!(!l.lifted);
    l.add_cast(Cast::world(40), None, None);
    l.close_world(35, Some(closing(40)));
    l.run(40, &[]).unwrap();
    assert!(l.lifted && !l.screens.lifts);
    // Nothing of the others' to show again: the hero lifted at once.
    choose(&mut l, 50, Choice::Replay);
    assert!(l.lifted);
    choose(&mut l, 60, Choice::Dig);
    assert_eq!(l.dig_asked().map(|a| a.at), Some(65));
}

/// `dig` answered to the dig asked at `t` by D.
fn dug(l: &mut Loop, t: u32, dig: Dig) {
    l.run(t, &[Action::Shortcut(Shortcut::Dig)]).unwrap();
    let asked = l.dig_asked().unwrap();
    let host = l.host.clone().unwrap();
    let stand: Stand = l.stand_of(l.index.unwrap(), &host);
    assert_eq!(asked, DigAsked { at: t, stand });
    l.add_dig(&asked, Arc::new(dig));
    assert_eq!(l.dig_asked(), None);
    l.dig(t).unwrap();
}

/// The box open closed by its OK at `t`.
fn ok(l: &mut Loop, t: u32) {
    let keys = [Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)];
    l.run(t, &keys).unwrap();
}

#[test]
fn a_dig_refused_tells_why_and_changes_nothing() {
    let start = hosted();
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.lifted = false;
    let (points, answers) = (l.kingdom.heroes[0].points, l.answers_taken);
    let refused = |lifts| Dig {
        boxes: vec![laid("NO.", Style::Ok)],
        lifts,
        dug: None,
    };
    // Too few points: the hero not even lifted.
    dug(&mut l, 5, refused(false));
    assert!(l.boxed.is_some() && !l.lifted);
    ok(&mut l, 6);
    assert!(l.boxed.is_none() && !l.lifted && l.screens.dug.is_none());
    // On no ground to dig: lifted, the view not moved.
    l.view.x += 3;
    let view = l.view;
    dug(&mut l, 10, refused(true));
    assert!(matches!(
        l.boxed.as_ref().map(|b| &b.told),
        Some(Told::Dig(0))
    ));
    ok(&mut l, 11);
    assert!(l.lifted && l.view == view);
    assert_eq!(l.kingdom.heroes[0].points, points);
    assert_eq!(l.answers_taken, answers + 2);
    // One without words: nothing.
    dug(&mut l, 20, Dig::default());
    assert!(l.boxed.is_none() && l.screens.dug.is_none());
    // A box's close without its dig is the idle step's alone.
    l.dig_box(21, 0).unwrap();
}

#[test]
fn a_dig_taken_shows_the_hole_its_boxes_and_waits_for_its_sound() {
    let mut start = hosted();
    // Play's: whether the hero can still move is the engine's word.
    start.moves = Some(Vec::new());
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.lifted = true;
    l.run(1, &[]).unwrap();
    let _ = cues(&mut l);
    let hole = Added {
        object: 77,
        at: l.hero.unwrap().at,
        class: 124,
        subclass: 0,
    };
    let taken = |found, sample| Dig {
        boxes: vec![laid("DUG.", Style::Ok); if found { 2 } else { 1 }],
        lifts: true,
        dug: Some(Dug {
            seen: Sighted {
                added: vec![hole],
                ..Sighted::default()
            },
            found,
            sample,
            points: 0,
            can_move: false,
        }),
    };
    dug(&mut l, 5, taken(true, Some(500)));
    let names: Vec<String> = l.rules.dig.to_vec();
    assert_eq!(names, ["DIGSOUND.wav", "UltimateArtifact.wav"]);
    let given = cues(&mut l);
    for name in &names {
        assert!(given.contains(&Cue::effect(name.clone())));
    }
    assert!(l.drawn.added.contains(&77));
    // The find's two boxes, then the digging's sound's rest.
    ok(&mut l, 6);
    assert!(matches!(
        l.boxed.as_ref().map(|b| &b.told),
        Some(Told::Dig(1))
    ));
    ok(&mut l, 7);
    assert!(l.boxed.is_none() && l.sounding.is_some());
    assert_ne!(l.kingdom.heroes[0].points, 0);
    for t in 8..=505 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.sounding.is_none() && l.screens.dug.is_none());
    let hero = &l.kingdom.heroes[0];
    assert_eq!((hero.points, hero.movable), (0, false));
    // Another with nothing there and no sound: one box, its end at once.
    let _ = cues(&mut l);
    l.kingdom.heroes[0].points = 100;
    dug(&mut l, 600, taken(false, None));
    assert!(!cues(&mut l).contains(&Cue::effect(names[1].clone())));
    ok(&mut l, 601);
    assert!(l.boxed.is_none() && l.sounding.is_none());
    assert_eq!(l.kingdom.heroes[0].points, 0);
    // Without sound, and leaving points: the path and the lists stay.
    l.sound = None;
    let mut able = taken(true, None);
    if let Some(dug) = &mut able.dug {
        (dug.points, dug.can_move) = (50, true);
    }
    dug(&mut l, 700, able);
    ok(&mut l, 701);
    ok(&mut l, 702);
    assert_eq!(l.kingdom.heroes[0].points, 50);
    // An end without its dig draws the status window alone.
    l.dug(703, Vec::new()).unwrap();
}

#[test]
fn an_obelisk_s_first_visit_shows_the_puzzle_map_before_its_end() {
    let (mut start, ..) = finds::finding("find-shrine");
    start.live = true;
    let find = Found {
        puzzle: true,
        ..start.finds[0].clone()
    };
    let run = |puzzles: bool| {
        let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
        l.host = Some(Arc::new(Hosted {
            screens: ScreensHost {
                puzzles,
                ..ScreensHost::default()
            },
            ..Hosted::default()
        }));
        l.finds = Arc::new(vec![find.clone()]);
        l.open_box(Arc::clone(&find.first[0].0), Told::Found(0, 0));
        ok(&mut l, 5);
        l
    };
    let mut l = run(true);
    let asked = ScreenAsked {
        at: 5,
        screen: Screen::Puzzle,
    };
    assert_eq!((l.screen_asked(), l.entered), (Some(asked), Some((5, 0))));
    l.close_screen(5, Shut::Puzzle, Some(closing(9)));
    l.run(9, &[]).unwrap();
    assert!(l.entered.is_none() && l.screen_asked().is_none() && l.boxed.is_none());
    // A host that takes none: the box alone.
    let l = run(false);
    assert!(l.entered.is_none() && l.screen_asked().is_none());
}

#[test]
fn the_game_is_left_for_another_by_a_question_s_ok() {
    // E24 L11 (`MCL-STUB-184` lifted; `adventure_key_down` 0x409359 and 0x4093C9): N and L, a
    // question each, the OK alone leaves; Escape goes on.
    let mut start = hosted();
    let laid = ["New?", "Load?"].map(|text| laid(text, Style::OkCancel));
    start.host = Some(Hosted {
        screens: ScreensHost {
            leaves: Some(laid.clone()),
            ..ScreensHost::default()
        },
        ..Hosted::default()
    });
    for (leave, question) in [Leave::New, Leave::Load].into_iter().zip(laid) {
        let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
        let mut asked = |t: u32, key: Key| {
            replay.give(t, Action::Shortcut(Shortcut::Leave(leave)));
            let open = replay.at(t).unwrap().drawn.message.clone();
            assert_eq!((open.as_ref(), replay.left_for()), (Some(&question), None));
            replay.give(t + 1, Action::BoxKey(key));
            replay.give(t + 2, Action::BoxKeyUp(key));
            assert!(replay.at(t + 2).unwrap().drawn.message.is_none());
            replay.left_for()
        };
        assert_eq!(asked(5, Key::Cancel), None);
        assert_eq!(asked(10, Key::Ok), Some((12, leave)));
    }
    // A multiplayer game has no questions: the keys do nothing.
    start.host = Some(Hosted::default());
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.run(5, &[Action::Shortcut(Shortcut::Leave(Leave::New))])
        .unwrap();
    assert!(l.boxed.is_none() && l.left_for().is_none());
}

#[test]
fn a_host_without_them_shows_a_notice_or_nothing() {
    let mut start = hosted();
    let notice = laid("NOTICE.", Style::Ok);
    start.host = Some(Hosted {
        notices: vec![(Notice::Adventure, notice)],
        ..Hosted::default()
    });
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    options(&mut l, 5);
    assert!(l.boxed.is_some() && l.screen_asked().is_none());
    ok(&mut l, 6);
    for key in [Shortcut::Puzzle, Shortcut::Scenario, Shortcut::Dig] {
        l.run(7, &[Action::Shortcut(key)]).unwrap();
    }
    assert!(l.screen_asked().is_none() && l.dig_asked().is_none() && l.boxed.is_none());
    // A recording's refused.
    let (start, ..) = casting("cast-fly");
    let refused = Err(Unplayable::Command(panels::id::ADVENTURE));
    for key in [
        Shortcut::Puzzle,
        Shortcut::Scenario,
        Shortcut::Leave(Leave::Load),
    ] {
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        assert_eq!(l.run(1, &[Action::Shortcut(key)]), refused);
        assert!(Action::Shortcut(key).ends_walk());
    }
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    options_refused(&mut l, &refused);
    // Nor what its options ask of a host without it.
    let mut start = start;
    start.host = Some(Hosted {
        screens: ScreensHost {
            options: true,
            ..ScreensHost::default()
        },
        ..Hosted::default()
    });
    for choice in [Choice::Puzzle, Choice::Scenario, Choice::Dig] {
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        options(&mut l, 5);
        l.close_screen(5, Shut::Options(Some(choice)), Some(closing(9)));
        for t in 6..9 {
            l.run(t, &[]).unwrap();
        }
        assert_eq!(l.run(9, &[]), refused, "{choice:?}");
    }
}

fn options_refused(l: &mut Loop, refused: &Result<(), Unplayable>) {
    let keys = [
        Action::Key(Hotkey::Adventure),
        Action::KeyUp(Hotkey::Adventure),
    ];
    assert_eq!(&l.run(1, &keys), refused);
}

#[test]
fn on_another_player_s_turn_the_windows_open_and_nobody_digs() {
    let mut start = waiting_start();
    if let Some(host) = &mut start.host {
        host.screens = all();
    }
    let mut l = waiting(&start);
    options(&mut l, 3);
    assert_eq!(
        l.screen_asked().map(|a| a.screen),
        Some(Screen::Options(Enabled::default()))
    );
    l.close_screen(3, Shut::Options(Some(Choice::Dig)), Some(closing(5)));
    l.run(4, &[]).unwrap();
    let status = l.kingdom.status.clone();
    l.run(5, &[]).unwrap();
    assert_eq!(l.dig_asked(), None);
    l.run(6, &[Action::Shortcut(Shortcut::Puzzle)]).unwrap();
    assert_eq!(l.screen_asked().map(|a| a.at), Some(6));
    l.close_screen(6, Shut::Puzzle, Some(closing(9)));
    for t in 7..=9 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.screen_asked().is_none() && l.drawn.waiting);
    assert_eq!(l.kingdom.status, status);
}
