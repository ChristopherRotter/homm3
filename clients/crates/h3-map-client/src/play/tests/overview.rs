//! The Kingdom Overview in play (E24 L10, `docs/epics/E24-design-last.md` §9.105): the window over a
//! hot seat's session and a server's, its commands the engine's, its page and rows kept, a town's
//! picture its close for that town's screen, on another player's turn nothing changed; on the
//! installation, nothing without it.

use h3_contracts::PlayerId;
use h3_map_view::overview::{Memory, Open, Page, id};
use h3_map_view::reach::{TownAsked, TownOpened};
use h3_protocol::wire::game::{Pos as WirePos, TownCommand, TownHeroChange};
use h3_render::Bugs;
use h3_sdl::{Event, Key};

use super::end::{kept as kept_of, seen};
use super::hosted::{BEGAN, kingdom};
use super::screens::THREE_TOWNS;
use super::town::{Drawn, point, told, with_drawn, with_game};
use super::{Kept, online_view};
use crate::dialogs::Input;
use crate::hot_seat::UNLIMITED;
use crate::hot_seat::tests::{hero, walk};
use crate::overview_play::{Fixed, Left, Overview};
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::town_play::asked_town;
use crate::window::{Ended, Session};

const FEW: &str = include_str!("../../../../../map/overview/overview-few.toml");
const FULL: &str = include_str!("../../../../../map/overview/overview-full.toml");
/// Blue's Knight on the entrance of its ally Red's Castle.
const ALLY: &str = include_str!("../../../../../map/town/situations/castle-ally.toml");
const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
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
    let entrance = window.model().kingdom().towns[0].entrance;
    let Some(Left::Town(left)) = window.left() else {
        panic!("{:?}", window.lines);
    };
    assert_eq!(left.place, 0);
    let door = left.door.map(|p| [p.x, p.y, p.z].map(i32::from));
    assert!(door.is_some() && door == entrance);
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
        assert!(after < gold, "{:?}", window.lines);
        assert!(
            told(&window.lines, "Hire { answer: Buy"),
            "{:?}",
            window.lines
        );
        // Closed by its error, at once.
        window.shut("the connection dropped", SHOWN);
        assert_eq!(window.left(), Some(Left::Map));
        assert_eq!(window.memory().page, Page::Towns);
        let again = Overview::open(s, kingdom(drawn), window.memory(), SHOWN).unwrap();
        assert_eq!(again.memory(), window.memory());
    });
}

#[test]
fn play_shows_the_kingdom_without_the_original_s_slips() {
    // The user, 2026-12-29 (MCL-Q573 to Q575, Q578, Q579, each (b)): the profile of the window's host
    // decides, the fixed one play's: an Elemental Conflux and a Golem Factory under their own
    // pictures (80, 81), the bar with the keys' rows, so its lower arrow at the last rows moves
    // nothing. The original's profile, the recordings': as one creature's dwellings, the rows back
    // to the second. The rest of each is the model's (`h3-map-view`'s tests/overview.rs).
    with_game(FULL, "overview-slips", UNLIMITED, |drawn, s| {
        assert_eq!(s.tick(BEGAN), Ok(true));
        for bugs in [Bugs::Fixed, Bugs::Original] {
            let fixed = Fixed {
                bugs,
                ..kingdom(drawn)
            };
            let mut window = opened(s, fixed, Memory::default());
            let ours = bugs == Bugs::Fixed;
            let flags = &window.model().kingdom().flags;
            for own in [80, 81] {
                assert_eq!(flags.iter().any(|f| f.frame == own), ours, "{bugs:?} {own}");
            }
            let last = window.model().kingdom().heroes.len() - 4;
            assert!(last > 1);
            key(&mut window, s, Key::End);
            assert_eq!(window.memory().tops[0], last);
            click_at(&mut window, s, (12, 478));
            assert_eq!(
                window.memory().tops[0],
                if ours { last } else { 1 },
                "{bugs:?}"
            );
        }
    });
}

/// Red's two towns, a hero of Estates on the first one's entrance, one on the second's, one afar.
const GARRISONED: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [6, 10], class = 0, map_army = [[0, 20], [4, 6]], map_secondary = [[13, 3]] }, \
    { at = [18, 10], class = 1 }, { at = [30, 30], class = 2 }, { at = [33, 33], owner = 1 }]\n\
    towns = [{ at = [8, 10], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [20, 10], faction = 0, owner = 0, buildings = \"fort\" }]\n\
    view = [0, 0, 0]\n";

/// The place in the hero screen's list of the overview's `k`-th hero.
fn listed(k: usize) -> (i32, i32) {
    (699, 110 + 54 * i32::try_from(k).unwrap())
}

/// A left click at `at`.
fn click_at(window: &mut Overview<'_>, s: &mut dyn Session, at: (i32, i32)) {
    window.input(s, &point(at), SHOWN);
    for down in [true, false] {
        window.input(s, &Input::Event(Event::Click { down, at }, None), SHOWN);
    }
}

#[test]
fn a_garrison_hero_s_screen_dismisses_it_with_its_army_and_no_visitor_of_its_list() {
    // 0x51F55B: its screen opens with Dismiss. Of its list a hero on a town's entrance has none
    // (R-l10-4, the tile of each hero shown: 0x4E1A6B), one afar has. Dismissed, its army is gone
    // with it from the town's row (R-l10-1), and the day's gold stays what it was as the window
    // opened (R-l10-5), its Estates lost at the next opening.
    with_game(GARRISONED, "overview-garrison", UNLIMITED, |drawn, s| {
        assert_eq!(s.tick(BEGAN), Ok(true));
        let enter = TownCommand::Heroes {
            town: 0,
            change: TownHeroChange::Enter {},
        };
        assert_eq!(s.town(BEGAN, enter), Ok(None));
        let visitors = crate::hero_play::visitors(&s.view().unwrap(), drawn.map);
        assert_eq!(visitors.len(), 1);
        let memory = Memory {
            page: Page::Towns,
            tops: [0; 2],
        };
        let fixed = Fixed {
            visitors: &visitors,
            ..kingdom(drawn)
        };
        let mut window = opened(s, fixed, memory);
        let row = |window: &Overview<'_>| window.model().kingdom().towns[0].clone();
        let held = row(&window);
        assert!(held.heroes[0].is_some());
        assert_eq!(held.armies[0].iter().flatten().count(), 2);
        let income = window.model().kingdom().income.unwrap();
        // Each hero of the list: Dismiss, and the question's Escape.
        let heroes: Vec<u16> = (window.model().kingdom().heroes.iter())
            .map(|h| h.screen.hero)
            .collect();
        assert_eq!(heroes.len(), 2);
        click(&mut window, s, Open::row_item(0, id::GARRISON_HERO));
        for (k, hero) in heroes.iter().enumerate() {
            click_at(&mut window, s, listed(k));
            let bare = picture(&mut window);
            key(&mut window, s, Key::D);
            let asks = picture(&mut window) != bare;
            assert_eq!(asks, !visitors.contains(hero), "{hero}: {:?}", window.lines);
            if asks {
                key(&mut window, s, Key::Escape);
            }
        }
        key(&mut window, s, Key::Escape);
        window.tick(s, SHOWN);
        // Its own screen's: gone, with its stacks.
        click(&mut window, s, Open::row_item(0, id::GARRISON_HERO));
        key(&mut window, s, Key::D);
        key(&mut window, s, Key::Return);
        window.tick(s, SHOWN);
        settle(&mut window, s);
        assert!(told(&window.lines, "ismiss"), "{:?}", window.lines);
        let left = row(&window);
        assert_eq!(left.heroes[0], None, "{:?}", window.lines);
        assert_eq!(left.armies[0].iter().flatten().count(), 0);
        assert_eq!(window.model().kingdom().heroes.len(), 2);
        assert_eq!(window.model().kingdom().income, Some(income));
        let again = opened(s, fixed, memory);
        assert_eq!(again.model().kingdom().income, Some(income - 500));
    });
}

#[test]
fn the_day_s_gold_of_a_server_is_the_opening_s() {
    // R-l10-5 (0x51ECA2, the original's one call): asked as the window opens, taken once it comes,
    // never asked again, whatever is changed: Red's two heroes' Estates, one dismissed.
    with_game(GARRISONED, "overview-income", UNLIMITED, |drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, blue, _host) = uploaded_pair("overview-income", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let s: &mut dyn Session = &mut served;
        let manifest = s.record().unwrap().0.header.manifest;
        let enter = TownCommand::Heroes {
            town: 0,
            change: TownHeroChange::Enter {},
        };
        assert_eq!(s.town(BEGAN, enter), Ok(None));
        let fixed = Fixed {
            manifest: &manifest,
            ..kingdom(drawn)
        };
        let memory = Memory {
            page: Page::Towns,
            tops: [0; 2],
        };
        let mut window = Overview::open(s, fixed, memory, BEGAN).unwrap();
        settle(&mut window, s);
        let income = window.model().kingdom().income.unwrap();
        click(&mut window, s, Open::row_item(0, id::GARRISON_HERO));
        key(&mut window, s, Key::D);
        key(&mut window, s, Key::Return);
        settle(&mut window, s);
        let row = &window.model().kingdom().towns[0];
        assert_eq!(row.heroes[0], None, "{:?}", window.lines);
        assert_eq!(row.armies[0].iter().flatten().count(), 0);
        assert_eq!(window.model().kingdom().income, Some(income));
        let again = opened(s, fixed, memory);
        assert_eq!(again.model().kingdom().income, Some(income - 500));
        drop(blue);
    });
}

#[test]
fn a_town_lost_on_another_s_turn_leaves_the_window_and_each_picture_opens_its_own() {
    // R-l10-3: Red's kingdom open on Blue's turn, whose hero walks into the first, empty town: the
    // rows are the two left at the next pass, without an answer. The first row's picture closes the
    // window for that town, by its entrance: the map's list still holds the lost one at its place
    // (`chosen.towns`, the loop's own test), the session's finds it first.
    with_drawn(THREE_TOWNS, "overview-lost", |drawn, file| {
        let (mut online, blue, _host) = uploaded_pair("overview-lost", &file.0, None);
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = std::path::PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        assert_eq!(red.end_turn(0).unwrap(), Ended::Waits);
        let fixed = Fixed {
            waiting: true,
            ..kingdom(drawn)
        };
        let memory = Memory {
            page: Page::Towns,
            tops: [0; 2],
        };
        let mut window = opened(&mut red, fixed, memory);
        let towns = |window: &Overview<'_>| -> Vec<(u16, Option<[i32; 3]>)> {
            let towns = &window.model().kingdom().towns;
            towns.iter().map(|t| (t.town, t.entrance)).collect()
        };
        let before = towns(&window);
        assert_eq!(before.len(), 3);
        for _ in 0..1_000 {
            blue.listen().unwrap();
            if blue.turn() == Some(BLUE) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let (theirs, at) = hero(&blue, BLUE);
        let gate = WirePos { y: at.y - 1, ..at };
        assert_eq!(blue.play(BLUE, walk(theirs, vec![gate])).unwrap(), None);
        for _ in 0..1_000 {
            red.passed(SHOWN).unwrap();
            window.tick(&mut red, SHOWN);
            if towns(&window).len() == 2 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(towns(&window), before[1..]);
        click(&mut window, &mut red, Open::row_item(0, id::TOWN));
        window.tick(&mut red, SHOWN + 150);
        let Some(Left::Town(left)) = window.left() else {
            panic!("{:?}", window.lines);
        };
        assert_eq!(
            left.door.map(|p| [p.x, p.y, p.z].map(i32::from)),
            before[1].1
        );
        // What the loop asks of the host with it: the town itself, whatever the map's places.
        let asked = |door| {
            let asked = TownAsked {
                at: 0,
                opened: TownOpened::Listed(1),
                door,
                waiting: true,
            };
            asked_town(&red.view().unwrap(), &asked, &drawn.sources(&[]))
        };
        assert_eq!(asked(left.door), Some(TownOpened::Listed(0)));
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
