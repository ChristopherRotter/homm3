//! The Kingdom Overview in play (E24 L10, `docs/epics/E24-design-last.md` §9.105): the window over a
//! hot seat's session and a server's, its commands the engine's, its page and rows kept, a town's
//! picture its close for that town's screen, on another player's turn nothing changed; on the
//! installation, nothing without it.

use h3_contracts::PlayerId;
use h3_map_view::overview::{Memory, Open, Page, id};
use h3_sdl::{Event, Key};

use super::end::{kept as kept_of, seen};
use super::hosted::{BEGAN, kingdom};
use super::town::{Drawn, point, told, with_game};
use super::{Kept, online_view};
use crate::dialogs::Input;
use crate::hot_seat::UNLIMITED;
use crate::overview_play::{Fixed, Left, Overview};
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::Session;

const FEW: &str = include_str!("../../../../../map/overview/overview-few.toml");
const FULL: &str = include_str!("../../../../../map/overview/overview-full.toml");
/// Blue's Knight on the entrance of its ally Red's Castle.
const ALLY: &str = include_str!("../../../../../map/town/situations/castle-ally.toml");
const RED: PlayerId = PlayerId::new(0);
/// Past the window's fades.
const SHOWN: u64 = BEGAN + 1_000;
/// The creature dialog's Dismiss.
const DISMISS: u16 = h3_ui::stats::DISMISS;

/// The window opened over `s`, its answers waited for (a server's), past its fades.
fn opened<'a>(s: &mut dyn Session, fixed: Fixed<'a>, memory: Memory) -> Overview<'a> {
    let mut window = Overview::open(s, fixed, memory, BEGAN).unwrap();
    settle(&mut window, s);
    window
}

/// The host's passes until a server's answers came.
fn settle(window: &mut Overview<'_>, s: &mut dyn Session) {
    for _ in 0..40 {
        s.tick(BEGAN).unwrap();
        window.tick(s, SHOWN);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// The window's picture.
fn picture(window: &mut Overview<'_>) -> Vec<u16> {
    let format = h3_map_view::compose::FORMAT;
    let mut screen = h3_render::screen::Screen::new(800, 600, format).unwrap();
    window.paint(&mut screen).unwrap();
    screen.pixels().to_vec()
}

/// A left click on item `id` of what shows topmost.
fn click(window: &mut Overview<'_>, s: &mut dyn Session, id: u16) {
    let [x, y] = window.model().centre(id).unwrap();
    window.input(s, &point((x, y)), SHOWN);
    for down in [true, false] {
        let event = Event::Click { down, at: (x, y) };
        window.input(s, &Input::Event(event, None), SHOWN);
    }
}

fn key(window: &mut Overview<'_>, s: &mut dyn Session, key: Key) {
    window.input(s, &Input::Event(Event::Key(key), None), SHOWN);
    window.input(s, &Input::Event(Event::KeyUp(key), None), SHOWN);
}

/// The place of the row of the viewer's hero with more than one stack.
fn row_of_two(window: &Overview<'_>) -> usize {
    let heroes = &window.model().kingdom().heroes;
    (heroes.iter())
        .position(|h| h.screen.army.iter().flatten().count() > 1)
        .unwrap()
}

/// The heroes' page and the towns', a stack dismissed, the hire of the Portal's creature opened and
/// closed: each picture.
fn played(drawn: &Drawn<'_>, s: &mut dyn Session) -> Vec<Vec<u16>> {
    assert_eq!(s.tick(BEGAN), Ok(true));
    let mut window = opened(s, kingdom(drawn), Memory::default());
    let mut shown = vec![picture(&mut window)];
    let row = row_of_two(&window);
    click(&mut window, s, Open::row_item(row, id::ARMY + 1));
    shown.push(picture(&mut window));
    click(&mut window, s, DISMISS);
    key(&mut window, s, Key::Return);
    settle(&mut window, s);
    assert!(told(&window.lines, "taken"), "{:?}", window.lines);
    assert!(window.acted);
    let army = &window.model().kingdom().heroes[row].screen.army;
    assert_eq!(army.iter().flatten().count(), 1);
    shown.push(picture(&mut window));
    key(&mut window, s, Key::T);
    settle(&mut window, s);
    let towns = &window.model().kingdom().towns;
    assert!(towns[0].portal.is_some(), "{towns:?}");
    shown.push(picture(&mut window));
    click(&mut window, s, Open::row_item(0, id::PORTAL));
    settle(&mut window, s);
    key(&mut window, s, Key::Escape);
    settle(&mut window, s);
    assert_eq!(s.decision(), None, "{:?}", window.lines);
    shown.push(picture(&mut window));
    // A town's picture: closed for its screen once faded out.
    click(&mut window, s, Open::row_item(0, id::TOWN));
    assert_eq!(window.left(), None);
    window.tick(s, SHOWN + 150);
    assert_eq!(window.left(), Some(Left::Town(0)));
    assert_eq!(window.memory().page, Page::Towns);
    shown
}

#[test]
fn it_shows_and_does_the_same_in_a_hot_seat_and_over_a_server() {
    with_game(FEW, "overview-served", UNLIMITED, |drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, blue, _host) = uploaded_pair("overview-served", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = served.record().unwrap().0.header.manifest;
        let of_server = Drawn {
            manifest: &manifest,
            ..*drawn
        };
        let shown = played(&of_server, &mut served);
        assert!(shown == played(drawn, s), "the server's and the process's");
        drop(served);
        // Blue's seat on Red's turn: its own kingdom (a hero, no town), nothing changed from it.
        let mut blue = blue.seated();
        seen(&mut blue);
        let mut kept_blue = kept_of(&blue);
        let whose = (PlayerId::new(1), 1);
        let mut other = online_view(&mut blue, (&map, &rules), whose, &mut kept_blue);
        let fixed = Fixed {
            player: 1,
            waiting: true,
            ..kingdom(&of_server)
        };
        let mut window = Overview::open(&mut other, fixed, Memory::default(), BEGAN).unwrap();
        for _ in 0..40 {
            window.tick(&mut other, SHOWN);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let kingdom = window.model().kingdom();
        assert_eq!((kingdom.heroes.len(), kingdom.towns.len()), (1, 0));
        assert_eq!(kingdom.player, 1);
        assert!(kingdom.income.is_some());
        click(&mut window, &mut other, Open::row_item(0, id::ARMY));
        assert!(window.model().child().is_some());
        click(&mut window, &mut other, DISMISS);
        key(&mut window, &mut other, Key::Return);
        assert!(window.model().child().is_none(), "its OK closes it");
        assert!(!window.acted, "{:?}", window.lines);
        key(&mut window, &mut other, Key::Return);
        window.tick(&mut other, SHOWN + 150);
        assert_eq!(window.left(), Some(Left::Map));
    });
}

#[test]
fn what_it_opens_shows_over_it_and_its_page_is_kept() {
    with_game(FULL, "overview-over", UNLIMITED, |drawn, s| {
        assert_eq!(s.tick(BEGAN), Ok(true));
        let mut window = opened(s, kingdom(drawn), Memory::default());
        let bare = picture(&mut window);
        // The hero's screen over it, and back.
        click(&mut window, s, Open::row_item(0, id::PORTRAIT));
        let over = picture(&mut window);
        assert!(over != bare);
        key(&mut window, s, Key::Escape);
        window.tick(s, SHOWN);
        let [x, y] = window.model().centre(id::EXIT).unwrap();
        window.input(s, &point((x, y)), SHOWN);
        assert!(told(&window.lines, "hero screen"), "{:?}", window.lines);
        // The Warlock's book from its misc page's ninth position.
        let heroes = &window.model().kingdom().heroes;
        let book = heroes
            .iter()
            .position(|h| h.screen.artifacts[17] == Some(0));
        let book = book.unwrap();
        key(&mut window, s, Key::End);
        let row = book - window.memory().tops[0];
        click(&mut window, s, Open::row_item(row, id::MISC));
        let [x, y] = (window.model().centre(Open::row_item(row, id::WORN + 8))).unwrap();
        window.input(s, &point((x, y)), SHOWN);
        let misc = picture(&mut window);
        click(&mut window, s, Open::row_item(row, id::WORN + 8));
        assert!(picture(&mut window) != misc);
        key(&mut window, s, Key::Escape);
        window.tick(s, SHOWN);
        assert!(picture(&mut window) == misc, "{:?}", window.lines);
        // The hire of the first town's first dwelling, one bought.
        key(&mut window, s, Key::T);
        let gold = window.model().kingdom().resources[6];
        click(&mut window, s, Open::row_item(0, id::SOLD));
        key(&mut window, s, Key::M);
        key(&mut window, s, Key::Return);
        window.tick(s, SHOWN);
        window.tick(s, SHOWN);
        let after = window.model().kingdom().resources[6];
        assert!(after <= gold, "{:?}", window.lines);
        assert!(told(&window.lines, "Recruit"), "{:?}", window.lines);
        // Closed by its error, at once.
        window.shut("the connection dropped", SHOWN);
        assert_eq!(window.left(), Some(Left::Map));
        assert_eq!(window.memory().page, Page::Towns);
        let again = Overview::open(s, kingdom(drawn), window.memory(), SHOWN).unwrap();
        assert_eq!(again.memory(), window.memory());
    });
}

#[test]
fn an_ally_s_visitor_s_portrait_opens_its_hero_screen_which_changes_nothing() {
    // 0x51F523 tests no owner, where the town's own screen opens none (TWN-VEW-009).
    with_game(ALLY, "overview-ally", UNLIMITED, |drawn, s| {
        assert_eq!(s.tick(BEGAN), Ok(true));
        let memory = Memory {
            page: Page::Towns,
            tops: [0; 2],
        };
        let mut window = opened(s, kingdom(drawn), memory);
        let town = &window.model().kingdom().towns[0];
        let visitor = town.heroes[1].clone().unwrap();
        assert!(!visitor.own);
        assert_eq!(town.armies[1].iter().flatten().count(), 2);
        let bare = picture(&mut window);
        click(&mut window, s, Open::row_item(0, id::VISITOR));
        assert!(
            !told(&window.lines, "the hero screen:"),
            "{:?}",
            window.lines
        );
        let over = picture(&mut window);
        assert!(over != bare);
        // Its stack pressed twice: its dialog, whose Dismiss takes nothing.
        let before = s.view();
        for _ in 0..2 {
            for down in [true, false] {
                let at = (108, 524);
                window.input(s, &point(at), SHOWN);
                window.input(s, &Input::Event(Event::Click { down, at }, None), SHOWN);
            }
        }
        assert_ne!(picture(&mut window), over);
        assert!(!told(&window.lines, "taken"), "{:?}", window.lines);
        assert_eq!(s.view(), before);
    });
}
