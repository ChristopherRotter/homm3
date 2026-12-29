//! Every window play hosts over the map, through the parts they share (E24 M6 T8, design-m6
//! §6.50): each opened as `crate::window` opens it, over [`Late`], the town screen's tests' session
//! over play's `Viewed` that answers late, refuses or fails as its [`Plan`] says. A window that
//! joins them is a line of [`WINDOWS`]; what a session does to any of them is tested once: the
//! turn's time run out, the connection dropped, a refused answer, a late one, no second closing
//! answer. On the installation's archives (skipped without them).

use h3_contracts::PlayerId;
use h3_protocol::wire::game::{
    Answer, Artifact, Consent, Decision, HeroInfo, Pos as WirePos, TownCommand,
};
use h3_sdl::{Event, Key};

use super::end::{kept as kept_of, seen};
use super::town::{Drawn, Late, Plan, click, key, open_first, point, told, with_game};
use super::{Ended, Kept, online_view};
use crate::dialogs::{Attended, Closed, Dialog as _, Input, attend};
use crate::hot_seat::UNLIMITED;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::before::close_open;
use crate::window::{Session, settled};
use crate::{
    altar, altar_play, army_play, book_play, files, hero_play, hill_fort_play, market_play,
    meeting_play, options_play, overview_play, popup_play, puzzle_play, quest_play, recruit_play,
    tavern_play, thieves_play, town_play, university_play, world_play,
};
use h3_map_view::adventure_options::Enabled;
use h3_map_view::batch::Batch;
use h3_map_view::popup::{PopupAsked, PopupOf};
use h3_render::Bugs;

const GARRISON: &str = include_str!("../../../../../map/army/garrison-own.toml");
const ARCHERS: &str = include_str!("../../../../../map/recruit/recruit-archers.toml");
const PAIR: &str = include_str!("../../../../../map/meeting/meeting-pair.toml");
const WIZARD: &str = include_str!("../../../../../map/university/university-wizard.toml");
const TAVERN: &str = include_str!("../../../../../map/tavern/tavern-red.toml");
const POST: &str = include_str!("../../../../../map/market/market-post.toml");
/// A Black Market in a game of two humans (`POST`'s has a third).
const BLACK: &str = include_str!("../../../../../map/market/market-black.toml");
/// A town's own market (its Artifact Merchants').
const MERCHANTS: &str = include_str!("../../../../../map/market/market-merchants.toml");
const FORT: &str = include_str!("../../../../../map/hill-fort/fort-mixed.toml");
const ALTAR: &str = include_str!("../../../../../map/altar/altar-both.toml");
const CASTER: &str = include_str!("../../../../../map/book/book-caster.toml");
const CARRIED: &str = include_str!("../../../../../map/hero/hero-carried-part.toml");
const KINGDOM: &str = include_str!("../../../../../map/overview/overview-few.toml");
const POPUPS: &str = include_str!("../../../../../map/situations/game-popup.toml");

/// The timer's index of one-minute turns, and the host's milliseconds of its first reading and of
/// one past the turn's end.
const MINUTE: u8 = 0;
pub(super) const BEGAN: u64 = 1_000;
const OVER: u64 = 61_500;

/// How a window opens over the session `s`, as `crate::window` opens it, for the viewer's hero.
type Opens =
    for<'s> fn(&'s Drawn<'s>, &'s mut dyn Session, u16) -> Result<Box<dyn Attended + 's>, String>;

/// A window: its name, its situation, the step the viewer's hero takes to its object (none: a
/// screen of the viewer's own opening) and how it opens.
pub(super) struct Hosts {
    pub(super) name: &'static str,
    pub(super) text: &'static str,
    pub(super) step: Option<[i32; 2]>,
    opens: Opens,
}

/// Up onto the object, and east onto the other hero.
pub(super) const UP: Option<[i32; 2]> = Some([0, -1]);
pub(super) const EAST: Option<[i32; 2]> = Some([1, 0]);

pub(super) const WINDOWS: [Hosts; 17] = [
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
    Hosts {
        name: "hill-fort",
        text: FORT,
        step: UP,
        opens: hill_fort,
    },
    Hosts {
        name: "altar",
        text: ALTAR,
        step: UP,
        opens: sacrifices,
    },
    Hosts {
        name: "world",
        text: CASTER,
        step: None,
        opens: world,
    },
    Hosts {
        name: "overview",
        text: KINGDOM,
        step: None,
        opens: overview,
    },
    Hosts {
        name: "options",
        text: CASTER,
        step: None,
        opens: options,
    },
    Hosts {
        name: "puzzle",
        text: CASTER,
        step: None,
        opens: puzzle,
    },
    Hosts {
        name: "quests",
        text: CASTER,
        step: None,
        opens: quests,
    },
];

/// What the hero screen is laid out with, without Dismiss.
pub(super) fn screen<'a>(drawn: &'a Drawn<'a>) -> hero_play::Fixed<'a> {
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

pub(super) fn army<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = army_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables: drawn.battle,
        art: drawn.tables,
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

pub(super) fn meeting<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    meeting_play::Hosted::open(s, screen(drawn), None)
        .map(|d| Box::new(d) as Box<dyn Attended + 's>)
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

pub(super) fn hero<'s>(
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

fn hill_fort<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = hill_fort_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables: drawn.battle,
        portraits: &drawn.tables.status.portraits,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        player: 0,
        bugs: Bugs::Fixed,
    };
    hill_fort_play::Hosted::open(s, fixed).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn sacrifices<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let laying = altar::Laying {
        layout: drawn.layout,
        archives: drawn.archives,
        tables: drawn.battle,
        art: drawn.tables,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        player: 0,
        bugs: Bugs::Fixed,
    };
    altar_play::Hosted::open(s, laying, (true, drawn.keys))
        .map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

/// What the Kingdom Overview is laid out with (E24 L10).
pub(super) fn kingdom<'a>(drawn: &'a Drawn<'a>) -> overview_play::Fixed<'a> {
    overview_play::Fixed {
        layout: drawn.layout,
        town: drawn.town,
        archives: drawn.archives,
        tables: drawn.battle,
        art: drawn.tables,
        map: drawn.map,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        picks: None,
        sod: true,
        player: 0,
        bugs: Bugs::Fixed,
        waiting: false,
        keys: drawn.keys,
    }
}

fn overview<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = options_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        catalogue: drawn.texts,
        player: 0,
        bugs: Bugs::Fixed,
    };
    let enabled = Enabled {
        dig: true,
        replay: false,
    };
    options_play::Hosted::open(s, fixed, enabled, None)
        .map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

/// The puzzle map of a map with an Obelisk whose first piece is uncovered (E24 L8), its tables the
/// test's (leaked, as [`world`]'s).
fn puzzle<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    // Its fade in over as the tests begin: until then it takes no input and hides the cursor.
    let memory = h3_map_view::overview::Memory::default();
    let mut window = overview_play::Hosted::open(s, kingdom(drawn), memory, 0)?;
    window.tick(BEGAN);
    Ok(Box::new(window))
}

/// The adventure options (E24 L8).
fn options<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = options_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        catalogue: drawn.texts,
        player: 0,
        bugs: Bugs::Fixed,
    };
    let enabled = Enabled {
        dig: true,
        replay: false,
    };
    options_play::Hosted::open(s, fixed, enabled, None)
        .map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

/// The puzzle map of a map with an Obelisk whose first piece is uncovered (E24 L8), its tables the
/// test's (leaked, as [`world`]'s).
fn puzzle<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let mut tables = files::load_tables(&files::default_map())?;
    tables.texts = drawn.texts.clone();
    let tables: &'static h3_map_view::tables::Tables = Box::leak(Box::new(tables));
    let fixed = puzzle_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables,
        factions: &drawn.manifest.keys.factions,
        player: 0,
        bugs: Bugs::Fixed,
    };
    let under = h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
    let told = puzzle_play::tests::told(1);
    let at = (h3_map_view::live::Moment::default(), BEGAN);
    puzzle_play::Hosted::open(s, fixed, &told, (Batch::default(), &under), at)
        .map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

fn quests<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let fixed = quest_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        catalogue: drawn.texts,
        bugs: Bugs::Fixed,
    };
    quest_play::Hosted::open(s, fixed).map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

/// The view of the world over a map of its own (`crate::world_play::tests`), its tables the test's
/// (leaked: they outlive the window).
fn world<'s>(
    drawn: &'s Drawn<'s>,
    s: &'s mut dyn Session,
    _hero: u16,
) -> Result<Box<dyn Attended + 's>, String> {
    let mut tables = files::load_tables(&files::default_map())?;
    tables.texts = drawn.texts.clone();
    let tables: &'static h3_map_view::tables::Tables = Box::leak(Box::new(tables));
    let kept = world_play::tests::kept(drawn.archives, tables, drawn.layout);
    let fixed = world_play::Fixed {
        layout: drawn.layout,
        archives: drawn.archives,
        tables,
        factions: &[],
        bugs: Bugs::Fixed,
    };
    let format = h3_map_view::compose::FORMAT;
    let under = h3_render::screen::Screen::new(800, 600, format).unwrap();
    let view = (h3_map_view::scene::ViewAt::default(), &under);
    world_play::Hosted::open(s, fixed, kept, None, view, BEGAN)
        .map(|d| Box::new(d) as Box<dyn Attended + 's>)
}

/// The viewer's first hero walked by `step` at the session's first reading and its object's first
/// question accepted (a dwelling's before its hire): the hero.
fn entered(s: &mut dyn Session, step: Option<[i32; 2]>) -> u16 {
    let hero = walked(s, step);
    if matches!(s.decision(), Some(Decision::Offer { .. })) {
        let consent = Consent::Accept;
        assert_eq!(s.answer(BEGAN, Answer::Offer { consent }), Ok(None));
    }
    hero
}

/// The viewer's first hero walked by `step` at the session's first reading: the hero.
pub(super) fn walked(s: &mut dyn Session, step: Option<[i32; 2]>) -> u16 {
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
    hero
}

/// `hosts`' window opened in a game of turns timed by `timer` over a session planned by a new
/// [`Plan`], given to `test`.
fn with_window(hosts: &Hosts, timer: u8, test: impl FnOnce(&mut dyn Attended, &Plan)) {
    // A file of its own: tests that open the same window run beside each other.
    static FILES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = FILES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = format!("hosted-{}-{timer}-{n}", hosts.name);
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
pub(super) fn pass(window: &mut dyn Attended, now: u64) {
    window.tick(now);
    attend(window, now);
}

/// `window` drawn over a frame, whatever shows over it.
pub(super) fn drawn(window: &mut dyn Attended) {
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

/// How `window` closed: past its fade out where it has one (the Kingdom Overview's).
fn gone(window: &mut dyn Attended) -> Option<Closed> {
    if window.closed().is_none() && window.hides_cursor() {
        window.tick(BEGAN + 500);
    }
    window.closed()
}

/// The windows whose situations give a right press nothing to hold (a Trading Post's screens, the
/// view of the world and the quest log have no popup).
const NO_POPUP: [&str; 3] = ["market", "world", "quests"];

#[test]
fn the_adventure_options_say_what_the_map_does_next() {
    let options = WINDOWS.iter().find(|w| w.name == "options").unwrap();
    with_window(options, UNLIMITED, |window, _| {
        options_play::tests::played(window);
    });
}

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
    // book closes at a key's down, a market and the Altar take no right press while a key holds a
    // button.
    for hosts in &WINDOWS {
        let name = hosts.name;
        if ["book", "black", "altar"].contains(&name) || NO_POPUP.contains(&name) {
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
            if gone(window).is_none() {
                key(window, BEGAN + 110, Key::Return);
            }
            assert_eq!(gone(window), Some(Closed::Return), "{name}");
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
/// A worn helm and weapon on the hero screen, and the visitor's helm at the meeting.
const HELM: At = (530, 51);
const WEAPON: At = (404, 90);
const MEETING_HELM: At = (196, 202);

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

/// Three of Red's heroes: [`PAIR`]'s two and a Cleric with two stacks and a helm.
fn trio() -> String {
    let third = "    { at = [14, 14], class = 1, experience = 100, map_army = [[0, 3], [2, 2]], \
                 worn = [[0, 19]] },\n    { at = [32, 32]";
    let text = PAIR.replacen("    { at = [32, 32]", third, 1);
    assert_ne!(text, PAIR);
    text
}

/// The hero screen's kingdom's list's row `k`.
const fn row(k: i32) -> At {
    (699, 110 + 54 * k)
}

#[test]
fn a_hero_the_meeting_does_not_hold_takes_its_changes_there() {
    // E24 M6 T9 (design §6.60): over the meeting a portrait's hero screen lists the whole kingdom,
    // and the third hero's row takes its moves as the meeting's two do (0x4DE358, 0x4DE369); no
    // row while a stack is selected or an artifact held.
    let text = trio();
    with_game(&text, "trio", UNLIMITED, |drawn_with, s| {
        let hero = entered(s, EAST);
        let view = s.view().unwrap();
        let Some(Decision::Meeting { heroes }) = view.decision else {
            panic!("{:?}", view.decision)
        };
        let place = |id: u16| view.hero_list.iter().position(|&h| h == id).unwrap();
        let third = (0..3).find(|&k| !heroes.contains(&view.hero_list[k]));
        let third = i32::try_from(third.unwrap()).unwrap();
        let first = i32::try_from(place(heroes[0])).unwrap();
        let plan = Plan::default();
        let mut late = Late {
            inner: s,
            plan: &plan,
        };
        let mut window = meeting(drawn_with, &mut late, hero).unwrap();
        click(&mut *window, BEGAN + 100, MEETING_PORTRAIT);
        click(&mut *window, BEGAN + 110, row(third));
        let shows = format!(
            "the hero screen shows hero {}",
            view.hero_list[usize::try_from(third).unwrap()]
        );
        let lines = window.report();
        assert!(told(&lines, &shows), "{lines:?}");
        drawn(&mut *window);
        // Its first stack onto its fourth slot (another row's press meanwhile nothing), its helm
        // picked up (the same) and put back, the formation's and the tactics' keys.
        click(&mut *window, BEGAN + 120, HERO_SLOT);
        click(&mut *window, BEGAN + 125, row(first));
        click(&mut *window, BEGAN + 130, (108 + 66 * 3, 524));
        assert_eq!(sent(&plan), 1, "{:?} {:?}", plan.sent, window.report());
        click(&mut *window, BEGAN + 140, HELM);
        assert!(window.artifact().is_some());
        click(&mut *window, BEGAN + 143, row(first));
        assert!(window.artifact().is_some());
        click(&mut *window, BEGAN + 146, HELM);
        assert_eq!(window.artifact(), None);
        key(&mut *window, BEGAN + 150, Key::T);
        key(&mut *window, BEGAN + 160, Key::L);
        assert_eq!(sent(&plan), 3, "{:?}", plan.sent);
        // Every one the third hero's, taken.
        let lines = window.report();
        assert!(!told(&lines, "refused"), "{lines:?}");
        // Its stack's creature dialog held as before.
        window.input(&point((108 + 66 * 3, 524)), BEGAN + 170);
        right(&mut *window, true);
        assert!(window.hides_cursor());
        right(&mut *window, false);
        // The visitor's row again: its helm goes onto the cursor, its formation is the engine's.
        click(&mut *window, BEGAN + 180, row(first));
        click(&mut *window, BEGAN + 190, HELM);
        assert!(window.artifact().is_some(), "{:?}", window.report());
        click(&mut *window, BEGAN + 200, HELM);
        assert_eq!(window.artifact(), None);
        key(&mut *window, BEGAN + 210, Key::T);
        assert_eq!(sent(&plan), 4, "{:?}", plan.sent);
        drawn(&mut *window);
        assert_eq!(window.closed(), None);
    });
}

#[test]
fn before_sod_a_set_worn_whole_asks_nothing() {
    // R2-4: a hero wearing both parts of the Admiral's Hat: on SoD's map a right press on one asks
    // the assembly (a box, modal), before SoD it holds the part's description; at the meeting too.
    let whole = "worn = [[0, 123], [2, 71]]";
    let alone = CARRIED.replacen("worn = [[0, 123]], backpack = [71]", whole, 1);
    let pair = PAIR.replacen("worn = [[0, 19], [3, 7], [6, 94]]", whole, 1);
    assert!(alone != CARRIED && pair != PAIR);
    let runs: [(&str, &str, At, Option<[i32; 2]>); 2] = [
        ("hero", &alone, HELM, None),
        ("meeting", &pair, MEETING_HELM, EAST),
    ];
    for (name, text, helm, step) in runs {
        for sod in [true, false] {
            with_game(
                text,
                &format!("era-{name}-{sod}"),
                UNLIMITED,
                |drawn_with, s| {
                    let hero = entered(s, step);
                    let fixed = hero_play::Fixed {
                        sod,
                        ..screen(drawn_with)
                    };
                    let mut window: Box<dyn Attended + '_> = match step {
                        None => Box::new(hero_play::Hosted::open(s, fixed, hero).unwrap()),
                        Some(_) => Box::new(meeting_play::Hosted::open(s, fixed, None).unwrap()),
                    };
                    window.input(&point(helm), BEGAN + 50);
                    right(&mut *window, true);
                    let shows = (window.boxed(), window.hides_cursor());
                    assert_eq!(shows, (sod, !sod), "{name}: {:?}", window.report());
                    drawn(&mut *window);
                },
            );
        }
    }
}

#[test]
fn a_creature_dialog_over_a_window_steps_and_sets_the_default_cursor() {
    // R2-6: the creature dialog run modally over the hero screen, the army dialog, the meeting and
    // a portrait's hero screen: its creature steps on the host's clock, 100 ms after the first
    // pass and so on, the cursor the dialog's (frame 1 over an item, 0 off it); neither steps nor
    // wakes the host once its Dismiss asks or it closed.
    let hero = Hosts {
        name: "hero-steps",
        text: PAIR,
        step: None,
        opens: hero,
    };
    let runs: [(&Hosts, Option<At>, At); 4] = [
        (&hero, None, HERO_SLOT),
        (window("army"), None, ARMY_SLOTS[0]),
        (window("meeting"), None, MEETING_SLOTS[0]),
        (window("meeting"), Some(MEETING_PORTRAIT), HERO_SLOT),
    ];
    for (hosts, portrait, slot) in runs {
        let name = hosts.name;
        with_window(hosts, UNLIMITED, |window, _| {
            if let Some(at) = portrait {
                click(window, BEGAN + 100, at);
            }
            click(window, BEGAN + 110, slot);
            pass(window, BEGAN + 110);
            assert_eq!(
                (window.due(), window.cursor_frame()),
                (None, None),
                "{name}"
            );
            click(window, BEGAN + 120, slot);
            pass(window, BEGAN + 120);
            assert_eq!(
                window.due(),
                Some(BEGAN + 220),
                "{name}: {:?}",
                window.report()
            );
            window.input(&point((400, 300)), BEGAN + 130);
            assert!(window.cursor_frame().is_some(), "{name}");
            window.input(&point((2, 2)), BEGAN + 130);
            assert_eq!(window.cursor_frame(), Some(0), "{name}");
            let still = pixels(window);
            pass(window, BEGAN + 219);
            assert!(!window.changed(), "{name}");
            pass(window, BEGAN + 220);
            assert!(window.changed(), "{name}");
            assert_ne!(pixels(window), still, "{name}: the creature stands");
            assert_eq!(window.due(), Some(BEGAN + 320), "{name}");
            // A pass come late: the next step from it.
            pass(window, BEGAN + 1_000);
            assert_eq!(window.due(), Some(BEGAN + 1_000), "{name}");
            click(window, BEGAN + 1_010, DISMISS);
            assert!(window.boxed(), "{name}");
            pass(window, BEGAN + 1_500);
            drawn(window);
            assert_eq!(window.due(), None, "{name}");
            pass(window, BEGAN + 1_600);
            assert!(!window.changed(), "{name}");
            key(window, BEGAN + 1_700, Key::Escape);
            assert!(!window.boxed(), "{name}");
            pass(window, BEGAN + 1_700);
            assert_eq!(window.due(), Some(BEGAN + 1_700), "{name}");
            key(window, BEGAN + 1_710, Key::Return);
            pass(window, BEGAN + 1_710);
            assert_eq!(
                (window.due(), window.cursor_frame()),
                (None, None),
                "{name}"
            );
        });
    }
}

#[test]
fn a_card_s_creature_dialog_steps_its_creature_and_the_cards_go_on_after_it() {
    // E24 M6 T9 (`creature_dialog_run` 0x5F47F0 over `creature_type_dialog_create` 0x5F4210): the
    // Archers' Tower's card pressed (its creature's dialog modal): its creature steps 100 ms on
    // and every 100 ms, the cards from that deadline once it closed; held it stands, and the
    // cards' deadline waits for its release.
    const CARD: (i32, i32) = (386, 146);
    with_window(window("recruit"), UNLIMITED, |window, _| {
        assert_eq!(window.cursor_frame(), Some(0));
        assert_eq!(window.due(), Some(BEGAN + 100));
        pass(window, BEGAN + 100);
        assert_eq!(window.due(), Some(BEGAN + 200));
        click(window, BEGAN + 130, CARD);
        drawn(window);
        assert_eq!(window.due(), Some(BEGAN + 230), "{:?}", window.report());
        window.input(&point((200, 60)), BEGAN + 140);
        assert_eq!(window.cursor_frame(), Some(1));
        let still = pixels(window);
        pass(window, BEGAN + 229);
        assert!(!window.changed());
        pass(window, BEGAN + 230);
        assert!(window.changed());
        assert_ne!(pixels(window), still, "the creature stands");
        assert_eq!(window.due(), Some(BEGAN + 330));
        // Its OK: the cards at the deadline it left, its cursor's frame kept.
        key(window, BEGAN + 250, Key::Return);
        assert_eq!(window.due(), Some(BEGAN + 330));
        assert_eq!(window.cursor_frame(), Some(1));
        let still = pixels(window);
        pass(window, BEGAN + 330);
        assert_ne!(pixels(window), still, "the cards stand");
        // Held: it stands and wakes nobody; at its release the cards step at once.
        window.input(&point(CARD), BEGAN + 340);
        right(window, true);
        assert_eq!((window.due(), window.hides_cursor()), (None, true));
        let still = pixels(window);
        pass(window, BEGAN + 900);
        assert_eq!(pixels(window), still, "the held creature steps");
        right(window, false);
        assert_eq!(window.due(), Some(BEGAN + 430));
        assert!(window.closed().is_none(), "{:?}", window.report());
    });
}

#[test]
fn a_description_is_held_over_every_window_s_creature_dialog() {
    // E24 M6 T9 (`MCL-STUB-126`; `creature_dialog_proc` 0x5F4850, `popup_run_held` 0x602A40): over
    // the creature dialog each window runs a right press holds the description of the item under
    // the mouse: no cursor, the creature standing and waking nobody, the keys dropped, until the
    // right button's release or a left press, which is taken; the dialog then as before.
    let hero = Hosts {
        name: "hero-described",
        text: PAIR,
        step: None,
        opens: hero,
    };
    let runs: [(&Hosts, &[At]); 6] = [
        (window("army"), &[ARMY_SLOTS[0]; 2]),
        (&hero, &[HERO_SLOT; 2]),
        (window("meeting"), &[MEETING_SLOTS[0]; 2]),
        (window("recruit"), &[(386, 146)]),
        (window("hill-fort"), &[(511, 218)]),
        (window("altar"), &[(642, 440), (174, 144), (174, 144)]),
    ];
    for (hosts, clicks) in runs {
        let name = hosts.name;
        with_window(hosts, UNLIMITED, |window, plan| {
            for (&at, now) in clicks.iter().zip(BEGAN + 100..) {
                click(window, now, at);
            }
            pass(window, BEGAN + 110);
            let due = window.due();
            assert!(due.is_some(), "{name}: {:?}", window.report());
            let at = popup(window).unwrap_or_else(|| panic!("{name}: no description"));
            assert_eq!(window.due(), None, "{name}");
            let still = pixels(window);
            pass(window, BEGAN + 1_000);
            key(window, BEGAN + 1_000, Key::Return);
            assert!(!window.changed(), "{name}: the creature steps");
            assert!(pixels(window) == still && window.hides_cursor(), "{name}");
            right(window, false);
            assert_eq!(
                (window.hides_cursor(), window.due()),
                (false, due),
                "{name}"
            );
            assert!(pixels(window) != still, "{name}: the description stays");
            pass(window, BEGAN + 1_000);
            assert_eq!(window.due(), Some(BEGAN + 1_000), "{name}");
            right(window, true);
            assert!(window.hides_cursor(), "{name}");
            click(window, BEGAN + 1_010, at);
            assert!(!window.hides_cursor(), "{name}");
            assert!(window.cursor_frame().is_some(), "{name}: the dialog closed");
            key(window, BEGAN + 1_020, Key::Return);
            assert_eq!(window.closed(), None, "{name}: {:?}", window.report());
            assert_eq!(sent(plan), 0, "{name}: {:?}", plan.sent);
        });
    }
}

#[test]
fn the_altar_s_spell_book_opens_the_hero_s_over_the_window() {
    // E24 M6 T9 (`MCL-STUB-115`; `altar_worn_click` 0x5632A0, design-m6 §6.64): the worn Spell
    // Book's click opens the hero's book as the hero screen's does: its cursor, its boxes, its keys,
    // nothing cast; Enter closes it alone; its memory the session's, the next book on its bookmark.
    let altar = Hosts {
        name: "altar-book",
        text: include_str!("../../../../../map/altar/altar-book.toml"),
        step: UP,
        opens: sacrifices,
    };
    let book = (368, 325);
    with_window(&altar, UNLIMITED, |window, plan| {
        window.input(&point(book), BEGAN + 90);
        let alone = pixels(window);
        click(window, BEGAN + 100, book);
        let lines = window.report();
        assert!(
            told(&lines, "spell book opened: adventure 15 0"),
            "{lines:?}"
        );
        assert!(pixels(window) != alone && !window.boxed() && !window.waits());
        // Fly's place: the book's cursor; its text held by the right button.
        window.input(&point((332, 315)), BEGAN + 110);
        assert_eq!(window.cursor_frame(), Some(1));
        right(window, true);
        assert!(window.hides_cursor());
        right(window, false);
        // Its left press tells the text too: nothing is cast.
        click(window, BEGAN + 120, (332, 315));
        assert!(window.boxed());
        key(window, BEGAN + 130, Key::Return);
        assert!(!window.boxed());
        // The combat bookmark, then Enter: the book closed, the window open.
        click(window, BEGAN + 140, (327, 429));
        key(window, BEGAN + 150, Key::Return);
        assert!(told(&window.report(), "spell book closed"));
        assert_eq!((window.closed(), window.cursor_frame()), (None, None));
        assert!(window.changed() && pixels(window) == alone);
        click(window, BEGAN + 160, book);
        let lines = window.report();
        assert!(told(&lines, "spell book opened: combat"), "{lines:?}");
        // The session's error closes both.
        plan.error.set(true);
        pass(window, BEGAN + 200);
        assert_eq!(window.closed(), Some(Closed::Return));
        let lines = window.report();
        assert!(told(&lines, "spell book closed: ") && told(&lines, "Altar's window closed: "));
    });
}

#[test]
fn the_altar_s_spell_book_lists_what_the_hero_wears_in_the_window() {
    // E24 M6 T9 (`MCL-STUB-115` lifted; recorded: `book-tome`): the Tome of Earth Magic laid on the
    // altar, its spells gone from the book; worn again, there again. Nothing is sent.
    let altar = Hosts {
        name: "altar-book-tome",
        text: include_str!("../../../../../map/altar/altar-book.toml"),
        step: UP,
        opens: sacrifices,
    };
    let (tome, place, book) = ((141, 157), (438, 76), (368, 325));
    with_window(&altar, UNLIMITED, |window, plan| {
        let combat = |window: &mut dyn Attended| {
            click(window, BEGAN + 100, book);
            click(window, BEGAN + 110, (327, 429));
            let shown = pixels(window);
            let lines = window.report();
            key(window, BEGAN + 120, Key::Return);
            assert!(told(&window.report(), "spell book closed"), "{lines:?}");
            shown
        };
        let whole = combat(window);
        assert!(combat(window) == whole);
        click(window, BEGAN + 200, tome);
        assert_eq!(window.artifact(), Some(89), "{:?}", window.report());
        click(window, BEGAN + 210, place);
        assert_eq!(window.artifact(), None);
        assert!(combat(window) != whole);
        click(window, BEGAN + 220, place);
        click(window, BEGAN + 230, tome);
        assert!(combat(window) == whole);
        assert_eq!(sent(plan), 0, "{:?}", plan.sent);
    });
}

#[test]
fn a_button_the_left_button_holds_clicks_at_the_right_one_s_release_in_every_window() {
    // E24 M6 T9 (design-m6 §6.63; `def_button_message` 0x45632D to 0x45644B, CLT-Q72 (a)): each
    // window's closing button found from the bottom right by its press sample, held by the left button
    // and let go by the right one: the window closes. The spell book has no such button.
    for hosts in WINDOWS.iter().filter(|h| h.name != "book") {
        let name = hosts.name;
        with_window(hosts, UNLIMITED, |window, _| {
            let mut points = (6..600)
                .step_by(12)
                .rev()
                .flat_map(|y| (6..800).step_by(12).rev().map(move |x| (x, y)));
            let closes = points.find(|&at| {
                window.input(&point(at), BEGAN + 50);
                window.sounds();
                let press = Event::Click { down: true, at };
                window.input(&Input::Event(press, None), BEGAN + 60);
                if window.sounds().is_empty() {
                    let release = Event::Click { down: false, at };
                    window.input(&Input::Event(release, None), BEGAN + 60);
                } else {
                    assert_eq!(window.closed(), None, "{name}: closed by the press");
                    right(window, false);
                }
                // What opened over the window (a box, a creature's dialog, the Tavern's Thieves'
                // Guild): closed.
                let over = window.boxed()
                    || window.cursor_frame().is_some()
                    || told(&window.report(), "Guild opened");
                if window.closed().is_none() && over {
                    key(window, BEGAN + 60, Key::Return);
                }
                gone(window).is_some()
            });
            assert!(closes.is_some(), "{name}: {:?}", window.report());
        });
    }
}

#[test]
fn a_hire_that_leaves_its_dialog_open_tells_the_map_the_army_at_once() {
    // E24 M6 T9 (`recruit_dialog_proc` 0x550CDE): a Golem Factory's purchase: the visitor's army
    // told the map once, the dialog open; none at its opening, a selection or its close.
    let golems = Hosts {
        name: "golems",
        text: include_str!("../../../../../map/recruit/recruit-golems.toml"),
        step: UP,
        opens: recruit,
    };
    with_window(&golems, UNLIMITED, |window, _| {
        assert!(window.enlisted().is_none());
        key(window, BEGAN + 100, Key::M);
        assert!(window.enlisted().is_none());
        key(window, BEGAN + 200, Key::Return);
        let told = window.enlisted().expect("the army");
        assert!(told.slotted && told.shown.is_some());
        assert_eq!(told.army.iter().flatten().count(), 2, "{told:?}");
        assert_eq!((told.resources, told.emptied), ([0; 7], 0));
        assert!(window.closed().is_none(), "{:?}", window.report());
        assert!(window.enlisted().is_none());
        key(window, BEGAN + 300, Key::Escape);
        assert!(window.enlisted().is_none());
        assert_eq!(window.closed(), Some(Closed::Return));
    });
    // A source of one creature closes with its purchase: the close shows it.
    with_window(window("recruit"), UNLIMITED, |window, _| {
        key(window, BEGAN + 100, Key::M);
        key(window, BEGAN + 200, Key::Return);
        assert_eq!(window.closed(), Some(Closed::Return));
        assert!(window.enlisted().is_none());
    });
}

/// `window` drawn over a frame: its pixels.
fn pixels(window: &mut dyn Attended) -> Vec<u16> {
    let format = h3_map_view::compose::FORMAT;
    let mut frame = h3_render::screen::Screen::new(800, 600, format).unwrap();
    window.draw(&mut frame).unwrap();
    frame.pixels().to_vec()
}

#[test]
fn a_creature_dialog_counts_no_artifact_held_on_the_cursor() {
    // R2-7: the Knight's Centaur's Axe (attack) picked up: its stack's creature dialog tells the
    // attack without it, as the hero's own after the axe went into the backpack.
    with_game(PAIR, "axe", UNLIMITED, |drawn_with, s| {
        let hero = entered(s, None);
        let texts = |screen: &hero_play::HeroScreen<'_>| {
            let Some(h3_map_view::hero::Child::Held(held)) = screen.child() else {
                panic!("no creature dialog held")
            };
            held.shown.texts.clone()
        };
        let view = |screen: &mut hero_play::HeroScreen<'_>, s: &mut dyn Session, now: u64| {
            let right = Key::RightButton;
            screen.input(s, &point(HERO_SLOT), now);
            screen.input(s, &Input::Event(Event::Key(right), None), now);
            let texts = texts(screen);
            screen.input(s, &Input::Event(Event::KeyUp(right), None), now);
            texts
        };
        let press = |screen: &mut hero_play::HeroScreen<'_>, s: &mut dyn Session, at, now| {
            screen.input(s, &point(at), now);
            for down in [true, false] {
                screen.input(s, &Input::Event(Event::Click { at, down }, None), now);
            }
        };
        let mut open = hero_play::HeroScreen::open(&*s, screen(drawn_with), hero).unwrap();
        let worn = view(&mut open, s, BEGAN + 100);
        press(&mut open, s, WEAPON, BEGAN + 200);
        assert_eq!(open.artifact(), Some(7), "{:?}", open.report());
        let held = view(&mut open, s, BEGAN + 300);
        assert_ne!(held, worn);
        // Dropped into the backpack: the engine's hero without it, the same numbers.
        press(&mut open, s, (424, 386), BEGAN + 400);
        assert_eq!(open.artifact(), None, "{:?}", open.report());
        assert_eq!(view(&mut open, s, BEGAN + 500), held);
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

/// Each of the viewer's heroes' worn artifacts by position and its backpack.
type Wears = Vec<(Vec<Option<Artifact>>, Vec<Artifact>)>;

/// The viewer's heroes' artifacts as the session `s` has them.
fn artifacts(s: &dyn Session) -> Wears {
    let view = s.view().unwrap();
    let details = |id: &u16| {
        let info = view.heroes.iter().find(|h| h.id == *id).unwrap();
        let details = info.details.clone().unwrap();
        (details.worn, details.backpack)
    };
    view.hero_list.iter().map(details).collect()
}

#[test]
fn an_artifact_held_as_a_window_closes_stays_where_it_was_picked_up() {
    // MCL-Q211 (b) and the user's rule of 2026-12-22 (design §6.57): nothing of a held artifact is
    // applied before its drop. At the window's own close and at the turn's end no move is sent and
    // both heroes have what they had, the meeting's visitor as well; the original gives it to the
    // hero screen's first free position and to the meeting's visitor. A drop whose combination is
    // still asked is not made either. An input come with the turn's end is not the screen's.
    let (carried, neck, ranger) = ((424, 386), (530, 101), (628, 202));
    let runs: [(&str, &[At]); 5] = [
        ("hero", &[carried]),
        ("hero", &[carried, neck]),
        ("meeting", &[MEETING_HELM]),
        ("meeting", &[MEETING_HELM, ranger, ranger]),
        ("meeting", &[MEETING_PORTRAIT, carried]),
    ];
    for (place, (name, clicks)) in runs.into_iter().enumerate() {
        for ends in ["key", "time", "input"] {
            let asks = clicks == [carried, neck];
            if asks && ends == "key" {
                continue;
            }
            let hosts = window(name);
            let timer = if ends == "key" { UNLIMITED } else { MINUTE };
            let file = format!("held-{place}-{ends}");
            with_game(hosts.text, &file, timer, |drawn_with, s| {
                let hero = entered(s, hosts.step);
                let before = artifacts(s);
                let plan = Plan::default();
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = (hosts.opens)(drawn_with, &mut late, hero).unwrap();
                for (&at, now) in clicks.iter().zip(BEGAN + 100..) {
                    click(&mut *window, now, at);
                    drawn(&mut *window);
                }
                assert_eq!(window.boxed(), asks, "{place}");
                assert!(
                    asks || window.artifact().is_some(),
                    "{place}: {:?}",
                    window.report()
                );
                match ends {
                    "key" => {
                        // The portrait's hero screen first, then the meeting.
                        if clicks[0] == MEETING_PORTRAIT {
                            key(&mut *window, BEGAN + 300, Key::Return);
                            assert_eq!(window.closed(), None);
                        }
                        key(&mut *window, BEGAN + 400, Key::Return);
                    }
                    "time" => pass(&mut *window, OVER),
                    _ => {
                        click(&mut *window, OVER, carried);
                        pass(&mut *window, OVER);
                    }
                }
                assert_eq!(window.closed(), Some(Closed::Return), "{place} {ends}");
                // The visitor's helm given to the other and picked up there again.
                let given = clicks.len() == 3;
                assert_eq!(
                    sent(&plan),
                    usize::from(given),
                    "{place} {ends}: {:?}",
                    window.report()
                );
                drop(window);
                let mut want = before.clone();
                if given {
                    want[1].0[0] = want[0].0[0].take();
                }
                assert_eq!(artifacts(s), want, "{place} {ends}");
            });
        }
    }
}

#[test]
fn a_listed_hero_s_artifact_held_over_the_meeting_stays_with_it() {
    // MCL-Q211 (b) where §6.57 and §6.60 meet: over the meeting the third hero of the list's
    // helm on the cursor as its screen closes, as the turn's time runs out or as a key ends it:
    // with that hero, nothing sent; the meeting goes on with its own two.
    let text = trio();
    for ends in ["key", "time"] {
        let timer = if ends == "key" { UNLIMITED } else { MINUTE };
        with_game(&text, &format!("trio-{ends}"), timer, |drawn_with, s| {
            let hero = entered(s, EAST);
            let view = s.view().unwrap();
            let Some(Decision::Meeting { heroes }) = view.decision else {
                panic!("{:?}", view.decision)
            };
            let third = (0..3).find(|&k| !heroes.contains(&view.hero_list[k]));
            let before = artifacts(s);
            let plan = Plan::default();
            let mut late = Late {
                inner: &mut *s,
                plan: &plan,
            };
            let mut window = meeting(drawn_with, &mut late, hero).unwrap();
            click(&mut *window, BEGAN + 100, MEETING_PORTRAIT);
            click(
                &mut *window,
                BEGAN + 110,
                row(i32::try_from(third.unwrap()).unwrap()),
            );
            click(&mut *window, BEGAN + 120, HELM);
            assert_eq!(window.artifact(), Some(19), "{:?}", window.report());
            drawn(&mut *window);
            if ends == "key" {
                key(&mut *window, BEGAN + 130, Key::Return);
                assert_eq!((window.closed(), window.artifact()), (None, None));
                // The meeting's own two as before: the visitor's helm picked up and kept.
                click(&mut *window, BEGAN + 140, MEETING_HELM);
                assert!(window.artifact().is_some(), "{:?}", window.report());
                key(&mut *window, BEGAN + 150, Key::Return);
            } else {
                pass(&mut *window, OVER);
            }
            assert_eq!(window.closed(), Some(Closed::Return), "{ends}");
            assert_eq!(sent(&plan), 0, "{ends}: {:?}", plan.sent);
            drop(window);
            assert_eq!(artifacts(s), before, "{ends}");
        });
    }
}

#[test]
fn a_held_artifact_over_a_server_goes_by_its_reads_and_stays_at_the_turn_s_end() {
    // §6.57 over §6.61: the held artifact's reads asked of a server (`GameQuery::Held`), the two
    // moves onto a combination that does not fit back with them (`Held::lifts`); then the hero
    // screen over the meeting with one on its cursor as the server ends the turn: where it was.
    let swap = include_str!("../../../../../map/meeting/meeting-swap.toml");
    with_game(swap, "served-swap", UNLIMITED, |drawn_with, s| {
        let map = s.map().to_path_buf();
        let (mut online, _blue, host) = uploaded_pair("served-swap", &map, Some(60_000));
        host.elapse(1, 0);
        let rules = host_rules();
        let mut kept = Kept {
            clocked: (online.seat(RED).unwrap().clocked(), BEGAN),
            ..Kept::default()
        };
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = viewed.record().unwrap().0.header.manifest;
        let drawn_with = Drawn {
            manifest: &manifest,
            ..*drawn_with
        };
        let hero = entered(&mut viewed, EAST);
        let before = artifacts(&viewed);
        let mut window = meeting(&drawn_with, &mut viewed, hero).unwrap();
        click(&mut *window, BEGAN + 100, (70, 241));
        let held = window.artifact();
        assert_eq!(held, Some(7), "{:?}", window.report());
        drawn(&mut *window);
        click(&mut *window, BEGAN + 200, (502, 241));
        assert_eq!(window.artifact(), Some(129), "{:?}", window.report());
        // Back at once: the Alliance onto its own hero's hand again, the axe on the cursor.
        click(&mut *window, BEGAN + 300, (502, 241));
        assert_eq!(window.artifact(), Some(7), "{:?}", window.report());
        click(&mut *window, BEGAN + 400, (70, 241));
        assert_eq!(window.artifact(), None, "{:?}", window.report());
        let lines = window.report();
        assert!(!told(&lines, "refused"), "{lines:?}");
        // The visitor's hero screen over it, its helm held as the turn ends.
        click(&mut *window, BEGAN + 500, MEETING_PORTRAIT);
        click(&mut *window, BEGAN + 600, HELM);
        assert_eq!(window.artifact(), Some(19), "{:?}", window.report());
        host.elapse(1, 61_000);
        for _ in 0..500 {
            pass(&mut *window, OVER);
            if window.closed().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(window.closed(), Some(Closed::Return));
        drop(window);
        assert_eq!(artifacts(&viewed), before);
    });
}

#[test]
fn a_worn_artifact_goes_onto_a_combination_its_hero_cannot_take_back() {
    // E24 M6 T9 (`swap_worn_click` 0x5AF7E3 to 0x5AF951): the Knight's axe onto the Cleric's
    // Angelic Alliance, for which the Knight's helm leaves no room: two moves, the Alliance on the
    // cursor, kept by OK in the backpack it was lifted into (MCL-Q211 (b)): the Cleric's, or the
    // Knight's where the Cleric's is full; with both full in hand alone, nothing sent, and by OK all
    // of it where it was (§6.68). The first move refused, the second is not sent.
    let swap = include_str!("../../../../../map/meeting/meeting-swap.toml");
    let full = |text: &str, held: &str| {
        let most = format!("backpack = [{}]", ["8"; 64].join(", "));
        let changed = text.replace(held, &most);
        assert_ne!(changed, text);
        changed
    };
    let one = full(swap, "backpack = [8]");
    let both = full(&one, "backpack = [20]");
    let (axe, alliance_at) = ((70, 241), (502, 241));
    // Each hero's worn and carried artifacts counted: the visitor's, the visited's.
    let counts = |s: &dyn Session| {
        let count = |(worn, bag): (Vec<Option<Artifact>>, Vec<Artifact>)| {
            (worn.into_iter().flatten().count(), bag.len())
        };
        artifacts(s).into_iter().map(count).collect::<Vec<_>>()
    };
    let runs: [(&str, String, bool, usize); 4] = [
        ("swap", swap.to_owned(), false, 2),
        ("swap-refused", swap.to_owned(), true, 1),
        ("swap-full", one, false, 2),
        ("swap-both", both, false, 0),
    ];
    for (name, text, refused, sends) in runs {
        with_game(&text, name, UNLIMITED, |drawn_with, s| {
            let hero = entered(s, EAST);
            let before = counts(s);
            let plan = Plan::default();
            let mut late = Late {
                inner: &mut *s,
                plan: &plan,
            };
            let mut window = meeting(drawn_with, &mut late, hero).unwrap();
            click(&mut *window, BEGAN + 100, axe);
            assert!(window.artifact().is_some(), "{name}: {:?}", window.report());
            drawn(&mut *window);
            plan.refused.set(refused.then_some(|_| true));
            click(&mut *window, BEGAN + 200, alliance_at);
            plan.refused.set(None);
            drawn(&mut *window);
            assert_eq!(sent(&plan), sends, "{name}: {:?}", window.report());
            let holds = (!refused).then_some(129);
            assert_eq!(window.artifact(), holds, "{name}");
            key(&mut *window, BEGAN + 300, Key::Return);
            assert_eq!(window.closed(), Some(Closed::Return), "{name}");
            drop(window);
            let mut want = before.clone();
            if sends == 2 {
                // The axe the Cleric's in the Alliance's place, the Alliance carried.
                want[0].0 -= 1;
                want[usize::from(name == "swap")].1 += 1;
            }
            assert_eq!(counts(s), want, "{name}: {:?}", plan.sent);
        });
    }
}

#[test]
fn a_session_that_reads_no_held_artifact_keeps_its_screens_open() {
    // R3-1, R2-2: without `Session::artifact_moves` a press on a worn or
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
    // one's box closed by Enter), the Tavern's first offer, the recruit dialog's Max and Recruit,
    // the Hill Fort's All, the Altar's Sacrifice of the axe worn; each given until an answer is sent.
    let buys: [(&str, Vec<Input>); 6] = [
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
        ("hill-fort", keys(Key::A).to_vec()),
        (
            "altar",
            [(139, 82), (436, 75), (401, 539)]
                .into_iter()
                .flat_map(click_at)
                .collect(),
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

/// A situation of the windows' folders, its text included.
macro_rules! situation {
    ($path:literal) => {
        ($path, include_str!(concat!("../../../../../map/", $path)))
    };
}

/// How many games each situation of [`no_input_of_a_window_is_refused_by_the_engine`] is played
/// in (four at T9, none refused), and how many inputs each is given at most.
const MONKEYS: (u32, u32) = (1, 250);

/// A state of a window: how it opens, the hero's step to it, its situation's name and text.
type State = (Opens, Option<[i32; 2]>, (&'static str, &'static str));

#[test]
fn no_input_of_a_window_is_refused_by_the_engine() {
    // E24 M6 T9 (design-m6 §6.57): what the engine refuses no window offers, as the original's
    // never does (a button disabled, a box, a press that does nothing). Clicks, right presses,
    // Shift's clicks and keys at places drawn by a seed, over each window in the states its
    // recordings hold: no report tells a refusal.
    let runs: [State; 43] = [
        (army, UP, situation!("army/army-guards.toml")),
        (army, UP, situation!("army/army-last.toml")),
        (army, EAST, situation!("army/army-one.toml")),
        (army, EAST, situation!("army/army-room.toml")),
        (army, UP, situation!("army/garrison-ally.toml")),
        (army, UP, situation!("army/garrison-fixed.toml")),
        (army, UP, situation!("army/garrison-own.toml")),
        (meeting, EAST, situation!("meeting/meeting-ally.toml")),
        // Red's first hero there is the one to the east.
        (
            meeting,
            Some([-1, 0]),
            situation!("meeting/meeting-full.toml"),
        ),
        (meeting, EAST, situation!("meeting/meeting-locks.toml")),
        (meeting, EAST, situation!("meeting/meeting-pair.toml")),
        (meeting, EAST, situation!("meeting/meeting-parts.toml")),
        (meeting, EAST, situation!("meeting/meeting-swap.toml")),
        (hero, None, situation!("hero/hero-army.toml")),
        (hero, None, situation!("hero/hero-artifacts.toml")),
        (hero, None, situation!("hero/hero-carried-part.toml")),
        (hero, None, situation!("hero/hero-pack-worn.toml")),
        (hero, None, situation!("hero/hero-parts.toml")),
        (hero, None, situation!("meeting/meeting-full.toml")),
        (hero, None, situation!("meeting/meeting-locks.toml")),
        (recruit, UP, situation!("recruit/recruit-archers.toml")),
        (recruit, UP, situation!("recruit/recruit-angels.toml")),
        (recruit, UP, situation!("recruit/recruit-camp.toml")),
        (recruit, UP, situation!("recruit/recruit-factory.toml")),
        (recruit, UP, situation!("recruit/recruit-full.toml")),
        (recruit, UP, situation!("recruit/recruit-golems.toml")),
        (recruit, UP, situation!("recruit/recruit-poor.toml")),
        (
            university,
            UP,
            situation!("university/university-full.toml"),
        ),
        (
            university,
            UP,
            situation!("university/university-poor.toml"),
        ),
        (
            university,
            UP,
            situation!("university/university-wizard.toml"),
        ),
        (tavern, UP, situation!("tavern/tavern-full.toml")),
        (tavern, UP, situation!("tavern/tavern-poor.toml")),
        (tavern, UP, situation!("tavern/tavern-red.toml")),
        (market, UP, situation!("market/market-black.toml")),
        (market, UP, situation!("market/market-guild.toml")),
        (market, UP, situation!("market/market-lone.toml")),
        (market, UP, situation!("market/market-poor.toml")),
        (market, UP, situation!("market/market-post.toml")),
        (hill_fort, UP, situation!("hill-fort/fort-dear.toml")),
        (hill_fort, UP, situation!("hill-fort/fort-mixed.toml")),
        (sacrifices, UP, situation!("altar/altar-both.toml")),
        (sacrifices, UP, situation!("altar/altar-full.toml")),
        (sacrifices, UP, situation!("altar/altar-lone.toml")),
    ];
    let mut refused: Vec<String> = Vec::new();
    for (opens, step, (name, text)) in runs {
        for game in 0..MONKEYS.0 {
            let file = format!("monkey-{}-{game}", name.replace(['/', '.'], "-"));
            let mut seed = game.wrapping_mul(7_919).wrapping_add(1);
            let mut draw = |n: u32| {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                (seed >> 16) % n
            };
            with_game(text, &file, UNLIMITED, |drawn_with, s| {
                let hero = entered(s, step);
                let mut window = match opens(drawn_with, s, hero) {
                    Ok(window) => window,
                    Err(why) => panic!("{name}: {why}"),
                };
                let mut given: Vec<String> = Vec::new();
                for (_, now) in (0..MONKEYS.1).zip((BEGAN + 100..).step_by(10)) {
                    let mut at = || {
                        let [x, y] = [800, 600].map(|n| i32::try_from(draw(n)).unwrap());
                        (x, y)
                    };
                    let at = at();
                    let kind = draw(20);
                    given.push(format!("{kind}@{at:?}"));
                    match kind {
                        0..13 => click(&mut *window, now, at),
                        13..15 => {
                            window.input(&point(at), now);
                            right(&mut *window, true);
                            right(&mut *window, false);
                        }
                        15..17 => {
                            key_at(&mut *window, Key::LeftShift, true);
                            click(&mut *window, now, at);
                            key_at(&mut *window, Key::LeftShift, false);
                        }
                        // A box's answer, and the windows' own keys (no close of a window's).
                        _ if window.boxed() => {
                            let k = [Key::Return, Key::Escape][usize::from(kind == 19)];
                            key(&mut *window, now, k);
                        }
                        17 => key(&mut *window, now, Key::D),
                        18 => key(&mut *window, now, Key::M),
                        _ => window.input(&Input::Typed('3'), now),
                    }
                    pass(&mut *window, now + 5);
                    let lines = window.report();
                    if told(&lines, "refused") {
                        let last = given.len().saturating_sub(4);
                        refused.push(format!("{name} {game}: {lines:?} by {:?}", &given[last..]));
                    }
                    if window.closed().is_some() {
                        break;
                    }
                }
            });
        }
    }
    // A map Tavern's own line tells Recruit disabled as it opens.
    refused.retain(|line| !line.contains("Recruit refused"));
    assert!(refused.is_empty(), "{refused:#?}");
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
fn only_a_town_s_window_open_as_a_view_begins_is_closed() {
    // R7-5: a market's window open as the view is set up (its seat re-taken): the engine refuses
    // End Turn until it is closed. A visit's is the view's to ask (E24 M8 T10), never answered here
    // (E24 M7's review, item 3: no choice is made for the player); a town's own closed with its
    // leave, told, the turn's change taken, a refused one told once, with none open nothing.
    with_game(POST, "left-open", UNLIMITED, |_, s| {
        entered(s, UP);
        let mut lines = Vec::new();
        assert!(!close_open(s, BEGAN + 150, &mut lines).unwrap());
        assert!(lines.is_empty() && s.decision().is_some());
    });
    with_game(MERCHANTS, "left-open-town", UNLIMITED, |_, s| {
        let town = s.view().unwrap().towns[0].town;
        assert_eq!(s.town(BEGAN, TownCommand::Market { town }), Ok(None));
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
fn a_right_press_and_the_plain_view_of_the_world_over_a_server_show_the_seat_s_own() {
    // E24 M6 T9 (design §6.58): Red's Visions cast in process and over a server alike; each
    // popup of a monster in its reach (asked of the server, none laid out before its answer), of
    // both players' heroes and the view V opens are the same in both; Blue's seat, whose turn it
    // is not, is shown its own hero whole and Red's as an enemy's.
    with_game(POPUPS, "served-popups", UNLIMITED, |drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, blue, _host) = uploaded_pair("served-popups", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = served.record().unwrap().0.header.manifest;
        let drawn = &Drawn {
            manifest: &manifest,
            ..*drawn
        };
        let fixed = popup_play::Fixed {
            layout: drawn.layout,
            tables: drawn.battle,
            art: drawn.tables,
            catalogue: drawn.texts,
            manifest: &manifest,
        };
        let monster = |x, y, creature, count| PopupOf::Monster {
            tile: [x, y, 0],
            creature,
            count,
        };
        let core = drawn.rules.core();
        let visions = core.spell_by_key("base:visions").unwrap().raw();
        // Red's hero that knows Visions, and Blue's, by their records' indices.
        let view = served.view().unwrap();
        let index = |known: &dyn Fn(&HeroInfo) -> bool| {
            let hero = view.heroes.iter().find(|h| known(h)).unwrap();
            u8::try_from(hero.hero_type).unwrap()
        };
        let knows = |h: &HeroInfo| {
            let known = h.details.as_ref().map(|d| d.spells.contains(&visions));
            known == Some(true)
        };
        let red = index(&knows);
        let blue_s = index(&|h| !view.hero_list.contains(&h.id));
        let presses = [
            monster(8, 14, 0, 1),
            monster(16, 15, 0, 5),
            PopupOf::Hero(red),
            PopupOf::Hero(blue_s),
        ];
        let asks = |of| PopupAsked {
            at: 0,
            cell: [5, 5],
            selected: Some(red),
            of,
        };
        // A popup as laid out, and whether it waited for the server.
        let laid = |s: &mut dyn Session, of| {
            for pass in 0..500 {
                if let Some(laid) = popup_play::lay(s, fixed, &asks(of)).unwrap() {
                    return (laid, pass > 0);
                }
                s.tick(BEGAN).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            panic!("no answer to {of:?}");
        };
        let shown_by = |s: &mut dyn Session| {
            let hero = h3_map_view::hero::of_type(&s.view().unwrap(), red).unwrap();
            let before = laid(s, presses[0]).0.unwrap();
            let cast = s.cast(BEGAN, hero, visions, None).unwrap();
            assert!(cast.is_ok(), "{cast:?}");
            let (popups, waited): (Vec<_>, Vec<_>) =
                presses.map(|of| laid(s, of)).into_iter().unzip();
            assert_ne!(
                popups[0].as_ref().unwrap(),
                &before,
                "Visions tell its number"
            );
            let mut window = world(drawn, s, hero).unwrap();
            assert_eq!(waited[2..], [false, false]);
            (popups, pixels(&mut *window))
        };
        let shown = shown_by(&mut served);
        assert!(shown == shown_by(s), "the server's and the process's");
        let mut blue = blue.seated();
        seen(&mut blue);
        let mut kept_blue = kept_of(&blue);
        let mut other = online_view(
            &mut blue,
            (&map, &rules),
            (PlayerId::new(1), 1),
            &mut kept_blue,
        );
        let of_red = laid(&mut other, presses[2]).0;
        assert_ne!(of_red.unwrap(), shown.0[2].clone().unwrap());
        assert!(laid(&mut other, presses[1]).0.is_ok());
    });
}

#[test]
fn a_seat_re_taken_with_a_window_s_decision_open_plays_on() {
    // R7-5: Red's client gone with its town's market open, its seat re-taken by a client that keeps
    // nothing: the decision is open in its first view, which asks it nowhere: closed as the view
    // begins, and End Turn is taken.
    with_game(MERCHANTS, "re-taken", UNLIMITED, |_, s| {
        let map = s.map().to_path_buf();
        let (mut online, _blue, host) = uploaded_pair("re-taken", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let town = viewed.view().unwrap().towns[0].town;
        assert_eq!(viewed.town(BEGAN, TownCommand::Market { town }), Ok(None));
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

/// The Knight's clover (46) and cards (47), the Cleric's Statue of Legion (133), which takes every
/// misc position, and both backpacks full: the hero's worn artifacts change places by the hand alone
/// (E24 M6 T9, design §6.68).
const HAND: &str = include_str!("../../../../../map/meeting/meeting-hand.toml");

/// The place of the misc position `n` (0 the first) of the hero on `side` in the meeting's window.
fn misc(side: i32, n: usize) -> At {
    let at = h3_map_view::hero::POSITION_AT;
    // The right hand's is known ([`AXE_AT`]).
    let ([x, y], [hand_x, hand_y]) = (at[9 + n], at[3]);
    let (axe_x, axe_y) = AXE_AT;
    (axe_x + x - hand_x + 432 * side, axe_y + y - hand_y)
}

/// The visitor's right hand in the meeting's window.
const AXE_AT: At = (70, 241);

/// The hand's presses, the clover's hero on side `of`: the clover up, onto the Statue, that onto the
/// cards, those beside the clover; what each leaves on the cursor.
fn presses(of: i32) -> [(At, Option<u32>); 4] {
    [
        (misc(of, 0), Some(46)),
        (misc(1 - of, 0), Some(133)),
        (misc(of, 1), Some(47)),
        (misc(1 - of, 1), None),
    ]
}

/// The first `n` of [`presses`] of side `of` on `window`, a frame drawn after each.
fn pressed(window: &mut dyn Attended, of: i32, n: usize) {
    for ((at, holds), now) in presses(of).into_iter().zip(BEGAN + 100..).take(n) {
        click(window, now, at);
        drawn(window);
        assert_eq!(window.artifact(), holds, "{at:?}: {:?}", window.report());
    }
}

/// `before` with the hand's presses made: the Knight wears the Statue alone, the Cleric the clover
/// and the cards.
fn exchanged(before: &Wears) -> Wears {
    let mut want = before.clone();
    let [knight, cleric] = &mut want[..] else {
        panic!("not two heroes: {before:?}");
    };
    let (clover, statue, cards) = (knight.0[9].take(), cleric.0[9].take(), knight.0[10].take());
    (cleric.0[9], knight.0[10], cleric.0[10]) = (clover, statue, cards);
    want
}

#[test]
fn a_third_artifact_changes_places_by_one_command_with_both_backpacks_full() {
    // HER-ART-009, MCL-Q264: the original's cursor holds each in turn (`swap_worn_click` 0x5AF91C);
    // nothing is sent before the last has its place, then one command, taken or refused whole.
    for refused in [false, true] {
        with_game(HAND, "hand-three", UNLIMITED, |drawn_with, s| {
            let hero = entered(s, EAST);
            let before = artifacts(s);
            let plan = Plan::default();
            let mut late = Late {
                inner: &mut *s,
                plan: &plan,
            };
            let mut window = meeting(drawn_with, &mut late, hero).unwrap();
            pressed(&mut *window, 0, 3);
            assert_eq!(sent(&plan), 0);
            plan.refused.set(refused.then_some(|_| true));
            click(&mut *window, BEGAN + 200, misc(1, 1));
            drawn(&mut *window);
            plan.refused.set(None);
            assert_eq!((window.artifact(), sent(&plan)), (None, 1));
            key(&mut *window, BEGAN + 300, Key::Return);
            assert_eq!(window.closed(), Some(Closed::Return));
            assert_eq!(sent(&plan), 1);
            drop(window);
            let want = if refused { before } else { exchanged(&before) };
            assert_eq!(artifacts(s), want, "{refused}");
        });
    }
}

#[test]
fn what_is_in_hand_as_the_meeting_closes_was_never_moved() {
    // MCL-Q211 (b): after one drop or two, at every close nothing was sent and each is where it was;
    // the drops undone one by one too.
    for n in [2, 3] {
        for ends in ["key", "time", "input", "undone"] {
            let timer = if ends == "time" || ends == "input" {
                MINUTE
            } else {
                UNLIMITED
            };
            with_game(HAND, &format!("hand-{n}-{ends}"), timer, |drawn_with, s| {
                let hero = entered(s, EAST);
                let before = artifacts(s);
                let plan = Plan::default();
                let mut late = Late {
                    inner: &mut *s,
                    plan: &plan,
                };
                let mut window = meeting(drawn_with, &mut late, hero).unwrap();
                pressed(&mut *window, 0, n);
                match ends {
                    "key" => key(&mut *window, BEGAN + 300, Key::Return),
                    "time" => pass(&mut *window, OVER),
                    "input" => {
                        click(&mut *window, OVER, misc(1, 1));
                        pass(&mut *window, OVER);
                    }
                    _ => {
                        for (k, (at, _)) in (0..).zip(presses(0).into_iter().take(n).rev()) {
                            click(&mut *window, BEGAN + 300 + k, at);
                        }
                        assert_eq!(window.artifact(), None);
                        key(&mut *window, BEGAN + 400, Key::Return);
                    }
                }
                assert_eq!(window.closed(), Some(Closed::Return), "{n} {ends}");
                // (The last drop come with the turn's end is refused whole.)
                let late = usize::from((n, ends) == (3, "input"));
                assert_eq!(sent(&plan), late, "{n} {ends}: {:?}", window.report());
                drop(window);
                assert_eq!(artifacts(s), before, "{n} {ends}");
            });
        }
    }
}

#[test]
fn the_original_s_close_gives_the_visitor_what_is_in_hand_by_the_same_command() {
    // `swap_manager_close` 0x5AED20, in the original's profile: the cards in hand go to the
    // visitor's first position that takes them, all the steps with them. Where it has none and its
    // backpack is full the engine refuses all of it (the original loses the artifact).
    for of in [0, 1] {
        let mut text = HAND.to_owned();
        if of == 1 {
            let (two, one) = ("worn = [[9, 46], [10, 47]]", "worn = [[9, 133]]");
            text = text
                .replace(two, "worn = []")
                .replace(one, two)
                .replace("worn = []", one);
        }
        with_game(
            &text,
            &format!("hand-original-{of}"),
            UNLIMITED,
            |drawn_with, s| {
                entered(s, EAST);
                let before = artifacts(s);
                let original = hero_play::Fixed {
                    bugs: Bugs::Original,
                    ..screen(drawn_with)
                };
                let mut window = meeting_play::Hosted::open(s, original, None).unwrap();
                pressed(&mut window, of, 3);
                key(&mut window, BEGAN + 300, Key::Return);
                assert_eq!(window.closed(), Some(Closed::Return));
                let lines = window.report();
                drop(window);
                assert_eq!(told(&lines, "refused"), of == 0, "{lines:?}");
                let want = if of == 0 {
                    before
                } else {
                    let mut mirrored = before;
                    mirrored.reverse();
                    let mut want = exchanged(&mirrored);
                    want.reverse();
                    want
                };
                assert_eq!(artifacts(s), want, "{of}");
            },
        );
    }
}

#[test]
fn what_is_in_hand_over_a_server_ends_with_the_turn_and_the_connection() {
    // As the hot seat's: the reads asked of the server with the steps, the one command at the last;
    // the server's end of the turn and a lost connection leave each artifact where it was.
    for ends in ["made", "time", "lost"] {
        with_game(HAND, "served-hand", UNLIMITED, |drawn_with, s| {
            let map = s.map().to_path_buf();
            let name = format!("served-hand-{ends}");
            let (mut online, _blue, host) = uploaded_pair(&name, &map, Some(60_000));
            host.elapse(1, 0);
            let rules = host_rules();
            let mut kept = Kept {
                clocked: (online.seat(RED).unwrap().clocked(), BEGAN),
                ..Kept::default()
            };
            let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
            let manifest = viewed.record().unwrap().0.header.manifest;
            let drawn_with = Drawn {
                manifest: &manifest,
                ..*drawn_with
            };
            let hero = entered(&mut viewed, EAST);
            let before = artifacts(&viewed);
            let mut window = meeting(&drawn_with, &mut viewed, hero).unwrap();
            pressed(&mut *window, 0, if ends == "made" { 4 } else { 3 });
            let mut want = before.clone();
            match ends {
                "made" => {
                    let lines = window.report();
                    assert!(!told(&lines, "refused"), "{lines:?}");
                    key(&mut *window, BEGAN + 300, Key::Return);
                    want = exchanged(&before);
                }
                "time" => host.elapse(1, 61_000),
                _ => {
                    host.faults(|f| f.deaf = true);
                    host.cut(host.seats()[0]);
                    // A drop while the seat is away is refused, nothing in hand any more.
                    for now in 0..200 {
                        pass(&mut *window, BEGAN + 300 + now);
                        std::thread::sleep(std::time::Duration::from_millis(2));
                    }
                    click(&mut *window, BEGAN + 600, misc(1, 1));
                    assert_eq!(window.artifact(), None, "{:?}", window.report());
                    host.faults(|f| f.deaf = false);
                    host.elapse(1, 61_000);
                }
            }
            for _ in 0..1_000 {
                if window.closed().is_some() {
                    break;
                }
                pass(&mut *window, OVER);
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            assert_eq!(
                window.closed(),
                Some(Closed::Return),
                "{ends}: {:?}",
                window.report()
            );
            drop(window);
            assert_eq!(artifacts(&viewed), want, "{ends}");
        });
    }
}
