//! The quest log in play (E24 L9, `docs/epics/E24-design-last.md` §9.93): over the map, the hero
//! screen and the meeting, on the recordings' situations, what the viewer's heroes visited in the
//! engine; the button's state with the session's view. On the installation's archives (skipped
//! without them).

use h3_render::Bugs;
use h3_sdl::{Event, Key};

use super::hosted::{BEGAN, EAST, UP, drawn, hero, meeting, pass, walked};
use super::town::{Drawn, Late, Plan, click, key, point, told, with_game};
use crate::dialogs::{Attended, Closed, Dialog as _, Input};
use crate::hot_seat::UNLIMITED;
use crate::quest_play;
use crate::window::Session;

const FEW: &str = include_str!("../../../../../map/quest-log/quests-few.toml");
const PAIR: &str = include_str!("../../../../../map/quest-log/quests-pair.toml");
const NONE: &str = include_str!("../../../../../map/quest-log/quests-none.toml");

/// The log's OK, its bar's lower arrow and its first row on the screen.
const OK: (i32, i32) = (545, 518);
const ARROW: (i32, i32) = (548, 479);
const ROW: (i32, i32) = (400, 160);

fn fixed<'s>(drawn: &'s Drawn<'s>) -> quest_play::Fixed<'s> {
    quest_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        catalogue: drawn.texts,
        bugs: Bugs::Fixed,
    }
}

fn button(window: &mut dyn Attended, (at, down): ((i32, i32), bool)) {
    window.input(&point(at), BEGAN);
    window.input(&Input::Event(Event::Click { down, at }, None), BEGAN);
}

#[test]
fn the_viewer_s_visited_quest_is_listed_over_the_map_until_its_ok() {
    with_game(FEW, "quests-map", UNLIMITED, |drawn_with, s| {
        // The button's state as the session tells it (`Session::log_lit`).
        assert_eq!(s.log_lit(), Some(false));
        walked(s, UP);
        assert_eq!(s.log_lit(), Some(true));
        let plan = Plan::default();
        let mut late = Late {
            inner: s,
            plan: &plan,
        };
        for close in [Some(OK), None] {
            let mut window = quest_play::Hosted::open(&mut late, fixed(drawn_with)).unwrap();
            assert_eq!(window.report(), ["the quest log opened: 1 quests"]);
            assert!(window.changed());
            drawn(&mut window);
            assert!(!window.changed());
            // A row, a right press, Escape and a character do nothing; the bar's arrow is drawn.
            click(&mut window, BEGAN, ROW);
            key(&mut window, BEGAN, Key::Escape);
            key(&mut window, BEGAN, Key::RightButton);
            assert!(!window.changed() && window.sounds().is_empty());
            button(&mut window, (ARROW, true));
            assert!(window.changed());
            button(&mut window, (ARROW, false));
            drawn(&mut window);
            pass(&mut window, BEGAN + 50);
            assert_eq!(window.closed(), None);
            match close {
                Some(at) => click(&mut window, BEGAN + 60, at),
                None => key(&mut window, BEGAN + 60, Key::Return),
            }
            assert_eq!(window.sounds().len(), 1);
            assert_eq!(window.closed(), Some(Closed::Return));
            assert_eq!(window.report(), ["the quest log closed: its OK"]);
            // Nothing once closed.
            click(&mut window, BEGAN + 70, OK);
            assert!(window.report().is_empty());
        }
        assert!(plan.sent.borrow().is_empty());
    });
}

/// `text`'s game with the window `opens` over the session after the viewer's hero's `step`.
fn over(
    (text, name): (&str, &str),
    step: Option<[i32; 2]>,
    opens: impl for<'s> Fn(&'s Drawn<'s>, &'s mut dyn Session, u16) -> Box<dyn Attended + 's>,
    test: impl FnOnce(&mut dyn Attended),
) {
    with_game(text, name, UNLIMITED, |drawn_with, s| {
        let hero = walked(s, step);
        let mut window = opens(drawn_with, s, hero);
        test(&mut *window);
    });
}

#[test]
fn the_hero_screen_s_and_the_meeting_s_quest_logs_close_onto_them() {
    // The hero screen's button (item 128 at (315, 430), 52 x 36, from its corner (64, 7)): a visited
    // quest, then an empty log.
    let games = [
        ((FEW, "quests-hero"), UP, "opened Quests (1)"),
        ((NONE, "quests-none"), None, "opened Quests (0)"),
    ];
    for (game, step, named) in games {
        over(
            game,
            step,
            |drawn, s, id| hero(drawn, s, id).unwrap(),
            |window| {
                window.report();
                click(window, BEGAN, (405, 455));
                assert!(told(&window.report(), named), "{named}");
                drawn(window);
                key(window, BEGAN + 10, Key::Escape);
                click(window, BEGAN + 20, OK);
                assert_eq!(window.closed(), None);
                key(window, BEGAN + 30, Key::Return);
                assert_eq!(window.closed(), Some(Closed::Return));
            },
        );
    }
    // The meeting's first hero's (item 85); no quest visited there.
    over(
        (PAIR, "quests-meeting"),
        EAST,
        |drawn, s, id| meeting(drawn, s, id).unwrap(),
        |window| {
            window.report();
            let log = (0..800)
                .step_by(8)
                .flat_map(|x| (0..600).step_by(8).map(move |y| (x, y)))
                .find(|&at| {
                    click(window, BEGAN, at);
                    told(&window.report(), "the meeting opened Quests (0)")
                });
            assert!(log.is_some());
            drawn(window);
            click(window, BEGAN + 20, OK);
            assert_eq!(window.closed(), None);
        },
    );
}
