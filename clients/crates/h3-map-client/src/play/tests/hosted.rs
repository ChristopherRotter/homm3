//! Every window play hosts over the map, through the parts they share (E24 M6 T8, design-m6
//! §6.50): each opened as `crate::window` opens it, over [`Late`], the town screen's tests' session
//! over play's `Viewed` that answers late, refuses or fails as its [`Plan`] says. A window that
//! joins them is a line of [`WINDOWS`]; what a session does to any of them is tested once: the
//! turn's time run out, the connection dropped, a refused answer, a late one, no second closing
//! answer. On the installation's archives (skipped without them).

use h3_contracts::PlayerId;
use h3_protocol::wire::game::{Answer, Consent, Decision, Pos as WirePos};
use h3_sdl::{Event, Key};

use super::town::{Drawn, Late, Plan, click, key, open_first, point, told, with_game};
use super::{Ended, Kept, online_view};
use crate::dialogs::{Attended, Closed, Dialog as _, Input, attend};
use crate::hot_seat::UNLIMITED;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::before::close_open;
use crate::window::{Session, settled};
use crate::{
    army_play, book_play, hero_play, market_play, meeting_play, recruit_play, tavern_play,
    thieves_play, town_play, university_play,
};
use h3_render::Bugs;

const GARRISON: &str = include_str!("../../../../../map/army/garrison-own.toml");
const ARCHERS: &str = include_str!("../../../../../map/recruit/recruit-archers.toml");
const PAIR: &str = include_str!("../../../../../map/meeting/meeting-pair.toml");
const WIZARD: &str = include_str!("../../../../../map/university/university-wizard.toml");
const TAVERN: &str = include_str!("../../../../../map/tavern/tavern-red.toml");
const POST: &str = include_str!("../../../../../map/market/market-post.toml");
/// A Black Market in a game of two humans (`POST`'s has a third).
const BLACK: &str = include_str!("../../../../../map/market/market-black.toml");
const CASTER: &str = include_str!("../../../../../map/book/book-caster.toml");
const CARRIED: &str = include_str!("../../../../../map/hero/hero-carried-part.toml");

/// The timer's index of one-minute turns, and the host's milliseconds of its first reading and of
/// one past the turn's end.
const MINUTE: u8 = 0;
const BEGAN: u64 = 1_000;
const OVER: u64 = 61_500;

/// How a window opens over the session `s`, as `crate::window` opens it, for the viewer's hero.
type Opens =
    for<'s> fn(&'s Drawn<'s>, &'s mut dyn Session, u16) -> Result<Box<dyn Attended + 's>, String>;

/// A window: its name, its situation, the step the viewer's hero takes to its object (none: a
/// screen of the viewer's own opening) and how it opens.
struct Hosts {
    name: &'static str,
    text: &'static str,
    step: Option<[i32; 2]>,
    opens: Opens,
}

/// Up onto the object, and east onto the other hero.
const UP: Option<[i32; 2]> = Some([0, -1]);
const EAST: Option<[i32; 2]> = Some([1, 0]);

const WINDOWS: [Hosts; 10] = [
    Hosts {
        name: "army",
        text: GARRISON,
        step: UP,
        opens: army,
    },
    Hosts {
        name: "recruit",
        text: ARCHERS,
        step: UP,
        opens: recruit,
    },
    Hosts {
        name: "meeting",
        text: PAIR,
        step: EAST,
        opens: meeting,
    },
    Hosts {
        name: "university",
        text: WIZARD,
        step: UP,
        opens: university,
    },
    Hosts {
        name: "tavern",
        text: TAVERN,
        step: UP,
        opens: tavern,
    },
    Hosts {
        name: "market",
        text: POST,
        step: UP,
        opens: market,
    },
    Hosts {
        name: "black",
        text: BLACK,
        step: UP,
        opens: market,
    },
    Hosts {
        name: "book",
        text: CASTER,
        step: None,
        opens: book,
    },
    Hosts {
        name: "hero",
        text: CARRIED,
        step: None,
        opens: hero,
    },
    Hosts {
        name: "guild",
        text: TAVERN,
        step: UP,
        opens: guild,
    },
];

/// What the hero screen is laid out with, without Dismiss.
fn screen<'a>(drawn: &'a Drawn<'a>) -> hero_play::Fixed<'a> {
    hero_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables: drawn.battle,
        art: drawn.tables,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        visitors: &[],
        sod: true,
        no_dismiss: true,
        player: 0,
        bugs: Bugs::Fixed,
        waiting: false,
        keys: drawn.keys,
    }
}

fn army<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = army_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables: drawn.battle,
        catalogue: drawn.texts,
        portraits: &drawn.tables.status.portraits,
        manifest: drawn.manifest,
        hero: None,
        player: 0,
        bugs: Bugs::Fixed,
        screen: Some(screen(drawn)),
    };
    army_play::Hosted::open(s, fixed).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn recruit<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = recruit_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables: drawn.battle,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        player: 0,
        bugs: Bugs::Fixed,
    };
    recruit_play::Hosted::open(s, fixed, BEGAN).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn meeting<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    meeting_play::Hosted::open(s, screen(drawn)).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn university<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = university_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        catalogue: drawn.texts,
        player: 0,
        bugs: Bugs::Fixed,
    };
    university_play::Hosted::open(s, fixed).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn tavern<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = tavern_play::Fixed {
        layout: drawn.layout,
        town: &drawn.town.1,
        archives: drawn.archives,
        tables: drawn.battle,
        art: drawn.tables,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        videos: Vec::new(),
        sod: true,
        place: tavern_play::Place::Map,
        player: 0,
        bugs: Bugs::Fixed,
    };
    tavern_play::Hosted::open(s, fixed, BEGAN).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn market<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = market_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables: drawn.battle,
        art: drawn.tables,
        manifest: drawn.manifest,
        catalogue: drawn.texts,
        player: 0,
        bugs: Bugs::Fixed,
    };
    market_play::Hosted::open(s, fixed).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn book<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    book_play::Hosted::open(s, screen(drawn), hero).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn hero<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    hero_play::Hosted::open(s, screen(drawn), hero).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn guild<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = thieves_play::Fixed {
        layout: drawn.layout,
        town: &drawn.town.1,
        archives: drawn.archives,
        tables: drawn.battle,
        art: drawn.tables,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        sod: true,
        player: 0,
        bugs: Bugs::Fixed,
    };
    let told = s.thieves_guild()?.flatten().ok_or("no guild")?;
    thieves_play::Hosted::open(s, fixed, &told).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

/// The viewer's first hero walked by `step` at the session's first reading and its object's first
/// question accepted (a dwelling's before its hire): the hero.
fn entered(s: &mut dyn Session, step: Option<[i32; 2]>) -> u16 {
    assert_eq!(s.tick(BEGAN), Ok(true));
    let view = s.view().unwrap();
    let hero = view.hero_list[0];
    let at = view.adventure.heroes.iter().find(|h| h.id == hero);
    let at = at.unwrap().pos;
    if let Some([dx, dy]) = step {
        let on = |v: u16, d: i32| u16::try_from(i32::from(v) + d).unwrap();
        let to = WirePos {
            x: on(at.x, dx),
            y: on(at.y, dy),
            ..at
        };
        assert_eq!(s.walk(BEGAN, hero, vec![to]), Ok(None));
    }
    if matches!(s.decision(), Some(Decision::Offer { .. })) {
        let consent = Consent::Accept;
        assert_eq!(s.answer(BEGAN, Answer::Offer { consent }), Ok(None));
    }
    hero
}

/// `hosts`' window opened in a game of turns timed by `timer` over a session planned by a new
/// [`Plan`], given to `test`.
fn with_window(hosts: &Hosts, timer: u8, test: impl FnOnce(&mut dyn Attended, &Plan)) {
    let file = format!("hosted-{}-{timer}", hosts.name);
    with_game(hosts.text, &file, timer, |drawn, s| {
        let hero = entered(s, hosts.step);
        let plan = Plan::default();
        let mut late = Late {
            inner: s,
            plan: &plan,
        };
        let mut window = (hosts.opens)(drawn, &mut late, hero).unwrap();
        test(&mut *window, &plan);
    });
}

/// A pass of the host over `window` at `now`: its own, then the session's (`dialogs::host`).
fn pass(window: &mut dyn Attended, now: u64) {
    window.tick(now);
    attend(window, now);
}

/// `window` drawn over a frame, whatever shows over it.
fn drawn(window: &mut dyn Attended) {
    let format = h3_map_view::compose::FORMAT;
    let mut frame = h3_render::screen::Screen::new(800, 600, format).unwrap();
    window.draw(&mut frame).unwrap();
}

#[test]
fn every_window_closes_as_the_turn_s_time_runs_out() {
    // R7-4, R3-2, R1-3, R5-2, R6-3: the window stays through the turn's passes; at the first past
    // its end it closes by itself with its cancel, told, nothing sent; no input after it is taken,
    // and the decision it was opened on is the session's closed one: no closing answer after it.
    for hosts in &WINDOWS {
        let name = hosts.name;
        with_game(
            hosts.text,
            &format!("over-{name}"),
            MINUTE,
            |drawn_with, s| {
                let hero = entered(s, hosts.step);
                let was = s.decision();
                assert_eq!(was.is_some(), hosts.step.is_some(), "{name}");
                let plan = Plan::default();
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                drawn(&mut *window);
                for now in [BEGAN + 100, 30_000, 60_900] {
                    pass(&mut *window, now);
                    assert_eq!(window.closed(), None, "{name} at {now}");
                }
                window.report();
                pass(&mut *window, OVER);
                assert_eq!(window.closed(), Some(Closed::Return), "{name}");
                let lines = window.report();
                assert!(
                    told(&lines, "closed: the turn is over"),
                    "{name}: {lines:?}"
                );
                key(&mut *window, OVER + 10, Key::Return);
                pass(&mut *window, OVER + 20);
                assert!(window.report().is_empty(), "{name}");
                assert!(plan.sent.borrow().is_empty(), "{name}: {:?}", plan.sent);
                drop(window);
                assert_eq!(s.decision(), None, "{name}");
                assert_eq!(settled(was.as_ref(), None), was.is_some(), "{name}");
            },
        );
    }
}

#[test]
fn every_window_closes_as_the_connection_drops() {
    // The session's error under a window closes it, told; play ends on it at the main loop's next
    // reading.
    for hosts in &WINDOWS {
        with_window(hosts, UNLIMITED, |window, plan| {
            pass(window, BEGAN + 100);
            assert_eq!(window.closed(), None, "{}", hosts.name);
            window.report();
            plan.error.set(true);
            pass(window, BEGAN + 200);
            assert_eq!(window.closed(), Some(Closed::Return), "{}", hosts.name);
            let lines = window.report();
            let why = "closed: the test's connection dropped";
            assert!(told(&lines, why), "{}: {lines:?}", hosts.name);
        });
    }
}

#[test]
fn the_town_screen_ends_as_the_turn_s_time_runs_out() {
    // Its cancel as on a kept message (E24 M8 T5b2c3c), the town faded out: closed after it.
    let ship = super::SHIP_PLAY;
    with_game(ship, "over-town", MINUTE, |drawn, s| {
        assert_eq!(s.tick(BEGAN), Ok(true));
        open_first(drawn, s);
        let (chain, kit, halls) = drawn.opened(s, &[]);
        let given = (s, drawn.fixed(&halls));
        let at = (BEGAN, [233, 470]);
        let opened = town_play::Hosted::open(&chain, kit, given, at, (true, Bugs::Fixed), &[]);
        let mut town = opened.unwrap();
        for now in [BEGAN + 400, 60_900] {
            pass(&mut town, now);
        }
        assert_eq!(town.closed(), None);
        town.report();
        pass(&mut town, OVER);
        let lines = town.report();
        assert!(
            told(&lines, "the turn is over: the screen ends"),
            "{lines:?}"
        );
        assert_eq!(town.closed(), None);
        pass(&mut town, OVER + 100);
        assert!(!told(&town.report(), "the screen ends"));
        pass(&mut town, OVER + 1_000);
        assert_eq!(town.closed(), Some(Closed::Return));
    });
}

/// The right button (`down`: pressed) where the mouse was left.
fn right(window: &mut dyn Attended, down: bool) {
    let key = Key::RightButton;
    let event = if down {
        Event::Key(key)
    } else {
        Event::KeyUp(key)
    };
    window.input(&Input::Event(event, None), BEGAN + 60);
}

/// The key `k` of `window` pressed (`down`) or released.
fn key_at(window: &mut dyn Attended, k: Key, down: bool) {
    let event = if down { Event::Key(k) } else { Event::KeyUp(k) };
    window.input(&Input::Event(event, None), BEGAN + 60);
}

/// The first point of `window` (each 12 pixels) where a right press holds a popup, which is held
/// then; none where it holds none (a question a press asks is closed again).
fn popup(window: &mut dyn Attended) -> Option<(i32, i32)> {
    let mut points = (6..600)
        .step_by(12)
        .flat_map(|y| (6..800).step_by(12).map(move |x| (x, y)));
    points.find(|&at| {
        window.input(&point(at), BEGAN + 50);
        right(window, true);
        if window.hides_cursor() {
            return true;
        }
        right(window, false);
        if window.boxed() {
            key(window, BEGAN + 60, Key::Escape);
        }
        false
    })
}

/// The windows whose situations give a right press nothing to hold (a Trading Post's screens have
/// no popup).
const NO_POPUP: [&str; 1] = ["market"];

#[test]
fn a_held_popup_hides_the_cursor_until_the_right_button_s_release_or_the_left_button() {
    // R6-1, R7-6, R5-4, R6-5 (`popup_run_held` 0x602A40): each window's own popup, its pictures
    // decoded; the cursor hidden while it is held; the right button's release ends it, and so does
    // a left press or a left release, its click dropped: the window stays and nothing is sent.
    for hosts in &WINDOWS {
        let name = hosts.name;
        with_window(hosts, UNLIMITED, |window, plan| {
            assert!(!window.hides_cursor(), "{name}");
            let Some(at) = popup(window) else {
                assert!(NO_POPUP.contains(&name), "{name}: no popup");
                return;
            };
            drawn(window);
            right(window, false);
            assert!(!window.hides_cursor(), "{name}: the right button's release");
            for down in [true, false] {
                right(window, true);
                assert!(window.hides_cursor(), "{name}");
                window.input(&Input::Event(Event::Click { down, at }, None), BEGAN + 70);
                assert!(!window.hides_cursor(), "{name}: the left button, {down}");
                right(window, false);
                window.input(
                    &Input::Event(Event::Click { down: false, at }, None),
                    BEGAN + 80,
                );
                assert!(!window.hides_cursor() && !window.boxed(), "{name}");
                assert_eq!(window.closed(), None, "{name}: {:?}", window.report());
                drawn(window);
            }
            assert_eq!(sent(plan), 0, "{name}: {:?}", plan.sent);
        });
    }
}

#[test]
fn a_key_let_go_under_a_held_popup_clicks_nothing_and_blocks_nothing() {
    // R5-1: the key of a window's own button down (the Tavern's Recruit by Enter), a popup held,
    // the key let go under it: no click, and the window takes the next key as before. The spell
    // book closes at a key's down, a market takes no right press while a key holds its button.
    for hosts in &WINDOWS {
        let name = hosts.name;
        if name == "book" || name == "black" || NO_POPUP.contains(&name) {
            continue;
        }
        with_window(hosts, UNLIMITED, |window, plan| {
            popup(window).unwrap();
            right(window, false);
            for k in [Key::Return, Key::Escape] {
                key_at(window, k, true);
                right(window, true);
                assert!(window.hides_cursor(), "{name} {k:?}");
                key_at(window, k, false);
                right(window, false);
                assert_eq!(window.closed(), None, "{name} {k:?}: {:?}", window.report());
                drawn(window);
            }
            assert_eq!(sent(plan), 0, "{name}: {:?}", plan.sent);
            // Its own close: Escape's, or Enter's where Escape has none.
            key(window, BEGAN + 100, Key::Escape);
            if window.closed().is_none() {
                key(window, BEGAN + 110, Key::Return);
            }
            assert_eq!(window.closed(), Some(Closed::Return), "{name}");
        });
    }
}

/// A point of the window.
type At = (i32, i32);

/// Points at scale 1 ([`At`]): the hero screen's slot 0 and Exit, the creature dialog's Dismiss over it (the
/// same place over the army dialog); the army dialog's lower first, second and last slots and its
/// portrait; the meeting's left army's first slot, the right one's empty fourth, the left portrait.
const HERO_SLOT: At = (108, 524);
const HERO_EXIT: At = (700, 541);
const DISMISS: At = (162, 273);
const ARMY_SLOTS: [At; 3] = [(246, 356), (246 + 62, 356), (246 + 62 * 5, 356)];
const ARMY_PORTRAIT: At = (182, 356);
const MEETING_SLOTS: [At; 2] = [(85, 147), (503 + 36 * 3, 147)];
const MEETING_PORTRAIT: At = (286, 45);

#[test]
fn a_creature_dialog_s_dismiss_draws_its_question_and_dismisses_the_stack() {
    // R2-1: the question's box was decoded by no answer, and its first frame ended play. A stack of
    // several viewed and dismissed on the hero screen, over the army dialog and over a meeting's
    // portrait's hero screen, every frame drawn.
    let hero = Hosts {
        name: "hero-three",
        text: PAIR,
        step: None,
        opens: hero,
    };
    let runs: [(&Hosts, Option<At>, At); 3] = [
        (&hero, None, HERO_SLOT),
        (window("army"), None, ARMY_SLOTS[0]),
        (window("meeting"), Some(MEETING_PORTRAIT), HERO_SLOT),
    ];
    for (hosts, portrait, slot) in runs {
        let name = hosts.name;
        with_window(hosts, UNLIMITED, |window, plan| {
            for at in portrait.into_iter().chain([slot, slot, DISMISS]) {
                click(window, BEGAN + 100, at);
                drawn(window);
            }
            assert!(window.boxed(), "{name}: {:?}", window.report());
            key(window, BEGAN + 200, Key::Return);
            drawn(window);
            assert!(!window.boxed(), "{name}");
            assert_eq!(window.closed(), None, "{name}: {:?}", window.report());
            let sent = plan.sent.borrow();
            assert!(
                sent.len() == 1 && sent[0].contains("Dismiss"),
                "{name}: {sent:?}"
            );
        });
    }
}

#[test]
fn shift_and_the_mouse_are_the_same_hands_across_a_portrait_s_hero_screen() {
    // R3-7, R1-6: Shift let go over the hero screen moves the stack whole after it; pressed there
    // and kept, it splits.
    let runs = [
        ("army", ARMY_PORTRAIT, [ARMY_SLOTS[0], ARMY_SLOTS[2]]),
        ("meeting", MEETING_PORTRAIT, MEETING_SLOTS),
    ];
    for (name, portrait, [from, to]) in runs {
        for splits in [false, true] {
            with_window(window(name), UNLIMITED, |window, plan| {
                key_at(window, Key::LeftShift, !splits);
                click(window, BEGAN + 100, portrait);
                key_at(window, Key::LeftShift, splits);
                click(window, BEGAN + 200, HERO_EXIT);
                assert_eq!(window.closed(), None, "{name}: {:?}", window.report());
                click(window, BEGAN + 300, from);
                click(window, BEGAN + 400, to);
                drawn(window);
                assert_eq!(window.types(), splits, "{name}: {:?}", window.report());
                assert_eq!(sent(plan), usize::from(!splits), "{name}: {:?}", plan.sent);
            });
        }
    }
}

#[test]
fn a_portrait_s_hero_screen_opens_with_the_mouse_where_it_is() {
    // R3-7: the right button pressed over the hero screen before any move is at the mouse, over
    // the hero's third skill there (it was taken at the screen's corner, where nothing is).
    let skilled = "map_secondary = [[6, 2], [1, 3], [7, 1]], map_army";
    let text = GARRISON.replacen("map_army", skilled, 1);
    with_game(&text, "hands-mouse", UNLIMITED, |drawn_with, s| {
        let hero = entered(s, UP);
        let mut window = army(drawn_with, s, hero).unwrap();
        click(&mut *window, BEGAN + 100, ARMY_PORTRAIT);
        right(&mut *window, true);
        assert!(window.hides_cursor(), "{:?}", window.report());
        drawn(&mut *window);
    });
}

#[test]
fn ctrl_splits_in_the_army_dialog_alone() {
    // R1-5: the garrison's dialog's split argument is Shift's or Ctrl's (0x5D05F0), the meeting's
    // Shift's alone.
    let runs = [
        ("army", [ARMY_SLOTS[0], ARMY_SLOTS[2]], true),
        ("meeting", MEETING_SLOTS, false),
    ];
    for (name, [from, to], splits) in runs {
        with_window(window(name), UNLIMITED, |window, plan| {
            key_at(window, Key::RightCtrl, true);
            click(window, BEGAN + 100, from);
            click(window, BEGAN + 200, to);
            assert_eq!(window.types(), splits, "{name}: {:?}", window.report());
            assert_eq!(sent(plan), usize::from(!splits), "{name}");
        });
    }
}

#[test]
fn a_refused_swap_holds_nothing_and_shows_every_artifact_where_it_is() {
    // R2-8: the Cleric's carried Necklace of Ocean Guidance dropped on the neck where the Necklace
    // of Swiftness is worn (the Admiral's Hat's question, its No), the move refused as when the
    // turn's time ran out before it: nothing on the cursor, the engine's hero shown; the same press
    // again picks the necklace up again.
    let second: Opens = |drawn, s, _| {
        let hero = s.view().unwrap().hero_list[1];
        hero_play::Hosted::open(s, screen(drawn), hero)
            .map(|d| Box::new(d) as Box<dyn Attended + '_>)
    };
    let hosts = Hosts {
        name: "hero-second",
        text: CARRIED,
        step: None,
        opens: second,
    };
    with_window(&hosts, UNLIMITED, |window, plan| {
        let (carried, neck, no) = ((424, 386), (530, 101), (440, 414));
        click(window, BEGAN + 100, carried);
        let held = window.artifact();
        assert!(held.is_some(), "{:?}", window.report());
        plan.refused.set(Some(|_| true));
        click(window, BEGAN + 200, neck);
        if window.boxed() {
            click(window, BEGAN + 250, no);
        }
        let lines = window.report();
        assert!(
            told(&lines, "refused: the test's host refuses it"),
            "{lines:?}"
        );
        assert_eq!(window.artifact(), None, "{lines:?}");
        drawn(window);
        click(window, BEGAN + 300, carried);
        assert_eq!(window.artifact(), held, "{:?}", window.report());
    });
}

/// `WINDOWS`' window `name`.
fn window(name: &str) -> &'static Hosts {
    WINDOWS.iter().find(|w| w.name == name).unwrap()
}

/// How many answers and commands were sent, refused or not.
fn sent(plan: &Plan) -> usize {
    plan.sent.borrow().len()
}

#[test]
fn an_artifact_held_at_the_turn_s_end_stays_with_its_hero() {
    // R7-4: the helm picked up off the Knight at the meeting, the necklace off the backpack on the
    // hero screen, held as the time runs out: nothing is sent, and the engine has each where it
    // was; over the meeting a portrait's hero screen goes with it.
    let held = |name: &str, at: (i32, i32), portrait: Option<(i32, i32)>| {
        let hosts = window(name);
        with_game(
            hosts.text,
            &format!("held-{name}"),
            MINUTE,
            |drawn_with, s| {
                let hero = entered(s, hosts.step);
                let of = |s: &dyn Session| {
                    let view = s.view().unwrap();
                    let info = view.heroes.iter().find(|h| h.id == hero).unwrap();
                    let details = info.details.clone().unwrap();
                    (details.worn, details.backpack)
                };
                let before = of(s);
                let plan = Plan::default();
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                if let Some(portrait) = portrait {
                    click(&mut *window, BEGAN + 100, portrait);
                    drawn(&mut *window);
                }
                click(&mut *window, BEGAN + 200, at);
                assert!(window.artifact().is_some(), "{name}: {:?}", window.report());
                drawn(&mut *window);
                pass(&mut *window, OVER);
                assert_eq!(window.closed(), Some(Closed::Return), "{name}");
                let lines = window.report();
                assert!(
                    told(&lines, "closed: the turn is over"),
                    "{name}: {lines:?}"
                );
                assert_eq!(sent(&plan), 0, "{name}");
                drop(window);
                assert_eq!(of(s), before, "{name}");
            },
        );
    };
    held("meeting", (196, 202), None);
    held("hero", (424, 386), None);
    held("meeting", (424, 386), Some((286, 45)));
}

#[test]
fn a_session_that_reads_no_held_artifact_keeps_its_screens_open() {
    // R3-1, R2-2: without `Session::artifact_moves` (a server's, MCL-STUB-106) a press on a worn or
    // carried artifact takes nothing, and the meeting and the hero screen stay.
    for (name, at) in [("meeting", (196, 202)), ("hero", (424, 386))] {
        let hosts = window(name);
        with_game(
            hosts.text,
            &format!("unheld-{name}"),
            UNLIMITED,
            |drawn_with, s| {
                let hero = entered(s, hosts.step);
                let plan = Plan::default();
                plan.unheld.set(true);
                let mut late = Late {
                    inner: s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                click(&mut *window, BEGAN + 100, at);
                pass(&mut *window, BEGAN + 200);
                assert_eq!(window.closed(), None, "{name}: {:?}", window.report());
                assert_eq!(window.artifact(), None, "{name}");
            },
        );
    }
}

#[test]
fn a_refused_answer_keeps_the_window_and_its_ok_answers_once() {
    // R6-6, R1-7, R5-6: each window's purchase refused by the host: told, the window still open and
    // its decision too; then its own close: one answer more, taken, and no decision left, so that
    // the host's window sends no second one.
    let click_at = |at: (i32, i32)| {
        [
            point(at),
            Input::Event(Event::Click { down: true, at }, None),
            Input::Event(Event::Click { down: false, at }, None),
        ]
    };
    let keys = |k: Key| {
        [
            Input::Event(Event::Key(k), None),
            Input::Event(Event::KeyUp(k), None),
        ]
    };
    // The market's wood for gold at Max, the University's first slot the class can learn (a refused
    // one's box closed by Enter), the Tavern's first offer, the recruit dialog's Max and Recruit;
    // each given until an answer is sent.
    let buys: [(&str, Vec<Input>); 4] = [
        (
            "market",
            [(174, 218), (545, 376), (360, 539), (438, 539)]
                .into_iter()
                .flat_map(click_at)
                .collect(),
        ),
        (
            "university",
            [243, 347, 450, 554]
                .into_iter()
                .flat_map(|x| {
                    let bought = click_at((x, 362)).into_iter().chain(click_at((347, 422)));
                    bought.chain(keys(Key::Return))
                })
                .collect(),
        ),
        ("tavern", keys(Key::Return).to_vec()),
        (
            "recruit",
            keys(Key::M).into_iter().chain(keys(Key::Return)).collect(),
        ),
    ];
    for (name, inputs) in buys {
        let hosts = window(name);
        with_game(
            hosts.text,
            &format!("refused-{name}"),
            UNLIMITED,
            |drawn_with, s| {
                let hero = entered(s, hosts.step);
                let was = s.decision();
                let plan = Plan::default();
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                plan.answers_refused.set(true);
                for input in &inputs {
                    window.input(input, BEGAN + 100);
                    if sent(&plan) > 0 {
                        break;
                    }
                }
                pass(&mut *window, BEGAN + 150);
                let lines = window.report();
                assert_eq!(sent(&plan), 1, "{name}: {lines:?}");
                assert!(
                    told(&lines, "refused: the test's host refuses it"),
                    "{name}"
                );
                assert_eq!(window.closed(), None, "{name}: {lines:?}");
                drawn(&mut *window);
                plan.answers_refused.set(false);
                key(&mut *window, BEGAN + 200, Key::Escape);
                assert_eq!(window.closed(), Some(Closed::Return), "{name}");
                assert_eq!(sent(&plan), 2, "{name}: {:?}", plan.sent);
                // Nothing after its close is answered.
                key(&mut *window, BEGAN + 300, Key::Escape);
                assert_eq!(sent(&plan), 2, "{name}");
                drop(window);
                assert!(was.is_some() && s.decision().is_none(), "{name}");
                assert!(settled(was.as_ref(), None) && !settled(was.as_ref(), was.as_ref()));
            },
        );
    }
}

#[test]
fn a_refused_move_keeps_the_window_and_the_engine_s_army() {
    // R3-8, R1-7: a stack moved in the army dialog and at the meeting, refused by the host: told,
    // the window still open and the army as the engine has it.
    let moves = [
        ("army", (246, 356), (246 + 62 * 5, 356)),
        ("meeting", (85, 147), (503 + 36 * 3, 147)),
    ];
    for (name, from, to) in moves {
        let hosts = window(name);
        with_game(
            hosts.text,
            &format!("moved-{name}"),
            UNLIMITED,
            |drawn_with, s| {
                let hero = entered(s, hosts.step);
                let before = s.army(hero);
                let plan = Plan::default();
                plan.refused.set(Some(|_| true));
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                click(&mut *window, BEGAN + 100, from);
                click(&mut *window, BEGAN + 200, to);
                pass(&mut *window, BEGAN + 250);
                let lines = window.report();
                assert_eq!(sent(&plan), 1, "{name}: {lines:?}");
                assert!(
                    told(&lines, "refused: the test's host refuses it"),
                    "{name}"
                );
                assert_eq!(window.closed(), None, "{name}");
                drawn(&mut *window);
                drop(window);
                assert_eq!(s.army(hero), before, "{name}");
            },
        );
    }
}

#[test]
fn a_late_answer_opens_the_window_and_the_turn_s_end_closes_it_before() {
    // R5-6: the Tavern's rumour and the book's facts late twice (a server's): nothing shows, the
    // host waits; the pass after them opens it. Late past the turn's end: closed unopened, the
    // decision the session's.
    for (name, opened) in [
        ("tavern", "the tavern dialog opened"),
        ("book", "the spell book opened"),
    ] {
        let hosts = window(name);
        with_game(
            hosts.text,
            &format!("late-{name}"),
            MINUTE,
            |drawn_with, s| {
                let hero = entered(s, hosts.step);
                let plan = Plan::default();
                plan.queries.set(2);
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                assert!(window.waits(), "{name}");
                drawn(&mut *window);
                pass(&mut *window, BEGAN + 50);
                assert!(!told(&window.report(), opened), "{name}");
                pass(&mut *window, BEGAN + 100);
                assert!(told(&window.report(), opened), "{name}");
                assert!(!window.waits(), "{name}");
                drawn(&mut *window);
                drop(window);
                plan.queries.set(u32::MAX);
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                pass(&mut *window, OVER);
                assert_eq!(window.closed(), Some(Closed::Return), "{name}");
                assert!(!window.waits(), "{name}");
                assert_eq!(sent(&plan), 0, "{name}");
            },
        );
    }
}

#[test]
fn a_decision_open_as_a_view_begins_is_closed() {
    // R7-5: a market's window open as the view is set up (its seat re-taken): the engine refuses
    // End Turn until it is closed; closed with its leave, told, the turn's change taken. A refused
    // one told once; with none open nothing.
    with_game(POST, "left-open", UNLIMITED, |_, s| {
        entered(s, UP);
        let refused = s.end_turn(BEGAN + 100).unwrap();
        assert!(matches!(refused, Ended::Refused(_)), "{refused:?}");
        let mut lines = Vec::new();
        let plan = Plan::default();
        plan.answers_refused.set(true);
        let mut late = Late {
            inner: &mut *s,
            plan: &plan,
        };
        assert!(!close_open(&mut late, BEGAN + 150, &mut lines).unwrap());
        assert_eq!(lines.len(), 1);
        assert!(!told(&lines, "answered with its default"), "{lines:?}");
        lines.clear();
        assert!(close_open(s, BEGAN + 200, &mut lines).unwrap());
        assert_eq!(lines.len(), 1);
        assert!(told(&lines, "answered with its default"), "{lines:?}");
        assert_eq!(s.decision(), None);
        assert!(!close_open(s, BEGAN + 250, &mut lines).unwrap());
        assert_eq!(lines.len(), 1);
        let ended = s.end_turn(BEGAN + 300).unwrap();
        assert!(!matches!(ended, Ended::Refused(_)), "{ended:?}");
    });
}

/// Red's seat.
const RED: PlayerId = PlayerId::new(0);

#[test]
fn a_window_over_a_server_s_view_keeps_its_seat_alive_and_closes_at_its_turn_s_end() {
    // R7-4 (b), R6-3: a Black Market's window over a server's timed view: each pass reads the
    // seat's frames, its keep-alive sent (a quiet seat was closed by the server's idle timeout);
    // the server ends the turn at its minute: the window closed, its decision the server's.
    with_game(BLACK, "served", UNLIMITED, |drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, _blue, host) = uploaded_pair("served", &map, Some(60_000));
        host.elapse(1, 0);
        let rules = host_rules();
        let mut kept = Kept {
            clocked: (online.seat(RED).unwrap().clocked(), BEGAN),
            ..Kept::default()
        };
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let drawn = Drawn {
            manifest: &manifest,
            ..*drawn
        };
        let hero = entered(&mut viewed, UP);
        let was = viewed.decision();
        assert!(matches!(was, Some(Decision::Market { .. })), "{was:?}");
        let quiet = std::time::Duration::ZERO;
        viewed.hot.host().keep_alive_after(quiet);
        let before = host.pings();
        let mut window = market(&drawn, &mut viewed, hero).unwrap();
        let wait = || std::thread::sleep(std::time::Duration::from_millis(10));
        let alive = (0..200).any(|_| {
            pass(&mut *window, BEGAN + 100);
            wait();
            host.pings() > before
        });
        assert!(alive);
        assert_eq!(window.closed(), None, "{:?}", window.report());
        host.elapse(1, 61_000);
        for _ in 0..500 {
            pass(&mut *window, OVER);
            if window.closed().is_some() {
                break;
            }
            wait();
        }
        assert_eq!(window.closed(), Some(Closed::Return));
        let lines = window.report();
        assert!(told(&lines, "closed: the turn is over"), "{lines:?}");
        drop(window);
        assert_eq!(viewed.decision(), None);
    });
}

#[test]
fn a_seat_re_taken_with_a_window_s_decision_open_plays_on() {
    // R7-5: Red's client gone with a Black Market's window open, its seat re-taken by a client
    // that keeps nothing: the decision is open in its first view, which asks it nowhere: closed as
    // the view begins, and End Turn is taken.
    with_game(BLACK, "re-taken", UNLIMITED, |_, s| {
        let map = s.map().to_path_buf();
        let (mut online, _blue, host) = uploaded_pair("re-taken", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        entered(&mut viewed, UP);
        assert!(viewed.decision().is_some());
        drop(viewed);
        drop(online);
        let mut online = host.retaken("re-taken-again", 0);
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        assert!(viewed.decision().is_some());
        let mut lines = Vec::new();
        assert!(close_open(&mut viewed, BEGAN, &mut lines).unwrap());
        assert!(told(&lines, "answered with its default"), "{lines:?}");
        assert_eq!(viewed.decision(), None);
        assert_eq!(viewed.end_turn(BEGAN + 100).unwrap(), Ended::Waits);
    });
}
