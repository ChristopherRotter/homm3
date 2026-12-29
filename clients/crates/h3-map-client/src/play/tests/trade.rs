//! A network game's meeting of two humans' heroes (E24 M6 T9, design-m6 §6.61; GAM-TEM-005) as both
//! players' windows show it over a server: told the visited hero's player on the other's turn,
//! moved by the one that acts and seen by the other at once, the action handed over and back, both
//! kinds of OK, an artifact held as it closes. On the installation's archives (skipped without
//! them).

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_protocol::wire::game::Pos as WirePos;

use super::end::{kept, seen};
use super::hosted::{drawn, pass, screen};
use super::online_view;
use super::town::{click, key, told, with_drawn};
use crate::dialogs::{Attended, Closed, Dialog as _, Input};
use crate::hero_play::Fixed;
use crate::hot_seat::tests::hero;
use crate::meeting_play::Hosted;
use crate::remote::tests::{rules as host_rules, uploaded_three};
use crate::window::talk::over_the_meeting;
use crate::window::{KeptMessage, Session as _};
use h3_map_view::clock::{ChatLine, Line, Said};
use h3_sdl::Key;

/// Red's Knight beside Blue's Ranger, an ally's; a third player's hero and town far off.
pub(super) const ALLY: &str = "size = 36\nterrain = \"grass\"\nheroes = [{ at = [10, 10], class = 0, \
    map_army = [[0, 10], [2, 6]], worn = [[3, 7]], backpack = [62, 37] }, { at = [11, 10], \
    owner = 1, class = 2, map_army = [[0, 4], [14, 5]], worn = [[9, 60]], backpack = [20, 8] }, \
    { at = [30, 30], owner = 2, class = 9 }]\ntowns = [{ at = [31, 12], faction = 0, owner = 2, \
    buildings = \"fort\" }]\nteams = [0, 0, 1, 2, 3, 4, 5, 6]\nteams_in_map = true\n\
    view = [0, 0, 0]\n";

/// Where the screen's parts are: a side's army slot and backpack place, the button and OK.
const fn army(side: i32, slot: i32) -> (i32, i32) {
    (85 + 418 * side + 36 * slot, 147)
}
const fn carried(side: i32, k: i32) -> (i32, i32) {
    (90 + 432 * side + 46 * k, 537)
}
/// The visitor's right hand, its axe.
const AXE: (i32, i32) = (70, 241);
const PASS: (i32, i32) = (400, 213);
const OK: (i32, i32) = (764, 582);

/// Passes of both windows until `until` holds.
fn passes(
    windows: &mut [&mut Hosted<'_, '_>; 2],
    now: u64,
    until: impl Fn(&[&mut Hosted<'_, '_>; 2]) -> bool,
) {
    for _ in 0..1_000 {
        for window in windows.iter_mut() {
            pass(&mut **window, now);
        }
        if until(windows) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let lines: Vec<Vec<String>> = windows.iter_mut().map(|w| w.report()).collect();
    panic!("the windows were not told: {lines:?}");
}

#[test]
fn a_trade_is_open_in_both_players_windows_over_a_server() {
    with_drawn(ALLY, "trade", |drawn_with, file| {
        let map = PathBuf::from("game 1");
        let rules = host_rules();
        let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
        let (mut online, [blue, _tan], _host) = uploaded_three("trade", &file.0);
        let mut blue = blue.seated();
        seen(&mut blue);
        let (knight, at) = hero(&online, red_p);
        let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
        let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
        let mut other = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
        assert!(red.tick(0).unwrap() && other.tick(0).unwrap());
        assert!(other.trade().is_none() && other.trade_due().is_none());
        let step = vec![WirePos { x: at.x + 1, ..at }];
        assert_eq!(red.walk(1, knight, step).unwrap(), None);
        assert!(red.trade().is_some() && red.trade_due().is_none());
        // Blue is told it as it waits: what it has open closes for it, then the meeting shows.
        for _ in 0..1_000 {
            other.waited(2).unwrap();
            if other.trade_due().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(other.kept(2).unwrap(), Some(KeptMessage::Trade));
        assert_eq!(KeptMessage::Trade.told(), "an ally's hero met the viewer's");
        other.trade_shown(true);
        assert_eq!(other.kept(2).unwrap(), None);
        // Shut by a message it would show again.
        other.trade_shown(false);
        assert_eq!(other.trade_due(), Some((1, true)));
        other.trade_shown(true);
        let waiting = Fixed {
            waiting: true,
            player: 1,
            ..screen(drawn_with)
        };
        let mut left = Hosted::open(&mut red, screen(drawn_with), None).unwrap();
        let mut right = Hosted::open(&mut other, waiting, None).unwrap();
        for window in [&mut left, &mut right] {
            drawn(window);
            assert!(window.waits());
        }
        let shown = |window: &Hosted<'_, '_>, side: usize| window.shown().heroes[side].clone();
        let trade = |window: &Hosted<'_, '_>| window.shown().trade.unwrap();
        assert_eq!((trade(&left).acts, trade(&right).acts), (true, false));
        // Blue without the action moves nothing.
        click(&mut right, 3, army(1, 0));
        click(&mut right, 3, army(0, 4));
        click(&mut right, 3, PASS);
        assert_eq!(shown(&right, 0).army[4], None);
        // Red's axe on the cursor: gone from its hero on blue's screen, its Attack too (MCL-STUB-149
        // lifted, `swap_network_sync` 0x5AFBF0); put back, it is there again. Nothing is moved.
        let axe = |window: &Hosted<'_, '_>| {
            let red = shown(window, 0);
            (red.artifacts.contains(&Some(7)), red.primary[0])
        };
        let (_, attack) = axe(&right);
        for (held, want) in [(true, (false, attack - 2)), (false, (true, attack))] {
            click(&mut left, 3, AXE);
            assert_eq!(left.artifact(), held.then_some(7), "{:?}", left.report());
            passes(&mut [&mut left, &mut right], 3, |[_, right]| {
                axe(right) == want
            });
            assert_eq!((axe(&left), right.artifact()), (want, None));
            drawn(&mut right);
        }
        assert!(told(&left.report(), "holds"));
        // Red picks an artifact up over the server and gives it: blue sees it gone, the next one in
        // its place, then on its own hero.
        click(&mut left, 3, carried(0, 0));
        assert_eq!(left.artifact(), Some(62), "{:?}", left.report());
        drawn(&mut left);
        passes(&mut [&mut left, &mut right], 3, |[_, right]| {
            shown(right, 0).backpack == [37]
        });
        click(&mut left, 3, carried(1, 2));
        assert_eq!(shown(&left, 1).backpack, [20, 8, 62]);
        passes(&mut [&mut left, &mut right], 4, |[_, right]| {
            shown(right, 1).backpack == [20, 8, 62]
        });
        assert_eq!(shown(&right, 0).backpack, [37]);
        // Red's next one on the cursor as it passes the action: it stays red's hero's.
        click(&mut left, 5, carried(0, 0));
        assert_eq!(left.artifact(), Some(37));
        passes(&mut [&mut left, &mut right], 5, |[_, right]| {
            shown(right, 0).backpack.is_empty()
        });
        click(&mut left, 5, PASS);
        assert_eq!((left.artifact(), trade(&left).acts), (None, false));
        passes(&mut [&mut left, &mut right], 6, |[_, right]| {
            trade(right).acts
        });
        assert_eq!(shown(&right, 0).backpack, [37]);
        drawn(&mut right);
        // Blue gives a stack; red, who waits, moves nothing.
        click(&mut right, 7, army(1, 0));
        click(&mut right, 7, army(0, 4));
        assert_eq!(
            shown(&right, 0).army[4],
            Some((0, 4)),
            "{:?}",
            right.report()
        );
        click(&mut left, 7, army(0, 0));
        click(&mut left, 7, army(0, 5));
        passes(&mut [&mut left, &mut right], 8, |[left, _]| {
            shown(left, 0).army[4] == Some((0, 4))
        });
        assert_eq!(shown(&left, 0).army[5], None);
        // Blue's OK with an artifact on its cursor: its own screen closes, the action red's again,
        // the artifact where it was.
        click(&mut right, 9, carried(1, 0));
        assert_eq!(right.artifact(), Some(20));
        passes(&mut [&mut left, &mut right], 9, |[left, _]| {
            shown(left, 1).backpack == [8, 62]
        });
        click(&mut right, 9, OK);
        assert_eq!(right.closed(), Some(Closed::Return));
        assert!(told(&right.report(), "the meeting's action given back"));
        passes(&mut [&mut left, &mut right], 10, |[left, _]| {
            trade(left).acts
        });
        assert_eq!(
            (left.closed(), shown(&left, 1).backpack),
            (None, vec![20, 8, 62])
        );
        drop(right);
        // Red's OK ends it, an artifact on its cursor too.
        click(&mut left, 11, carried(0, 0));
        click(&mut left, 11, OK);
        assert_eq!(left.closed(), Some(Closed::Return));
        drop(left);
        assert_eq!(
            red.answer(12, h3_protocol::wire::game::Answer::Close {}),
            Ok(None)
        );
        assert!(red.trade().is_none());
        for _ in 0..1_000 {
            other.waited(13).unwrap();
            if other.trade().is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(other.trade().is_none());
    });
}

// E24 M6 T9 (design-m6 §6.61): `chat_edit_key` 0x4021F0, `swap_chat_send` 0x5AE370,
// `swap_manager_proc` 0x5B06C1.
#[test]
fn a_line_typed_in_a_trade_shows_in_both_players_windows() {
    with_drawn(ALLY, "trade-chat", |drawn_with, file| {
        let map = PathBuf::from("game 1");
        let rules = host_rules();
        let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
        let (mut online, [blue, _tan], _host) = uploaded_three("trade-chat", &file.0);
        let mut blue = blue.seated();
        seen(&mut blue);
        let (knight, at) = hero(&online, red_p);
        let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
        let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
        let mut other = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
        assert!(red.tick(0).unwrap() && other.tick(0).unwrap());
        let step = vec![WirePos { x: at.x + 1, ..at }];
        assert_eq!(red.walk(1, knight, step).unwrap(), None);
        for _ in 0..1_000 {
            other.waited(2).unwrap();
            if other.trade_due().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        other.trade_shown(true);
        // The map's line shows once another comes (the original's; `chat_draw` at a change alone).
        let line = |text: &str| {
            Said::Player(Line {
                from: 0,
                to: None,
                whisper: false,
                text: text.into(),
            })
        };
        let before = [ChatLine {
            said: line("before"),
            drawn: Some(100),
        }];
        let texts = (drawn_with.texts, &drawn_with.tables.clock, None);
        let first = over_the_meeting(&red, texts, (&before, 1_000), 3);
        let second = over_the_meeting(&other, texts, (&[], 1_000), 3);
        let waiting = Fixed {
            waiting: true,
            player: 1,
            ..screen(drawn_with)
        };
        let mut left = Hosted::open(&mut red, screen(drawn_with), Some(first)).unwrap();
        let mut right = Hosted::open(&mut other, waiting, Some(second)).unwrap();
        pass(&mut left, 4);
        assert_eq!((left.said(), left.types()), ("", false));
        // Tab opens the edit, the letters go into it, Enter sends it and does not close the screen.
        let typed = |window: &mut Hosted<'_, '_>, text: &str| {
            key(window, 5, Key::Tab);
            assert!(window.types());
            for c in text.chars() {
                window.input(&Input::Typed(c), 5);
            }
            drawn(window);
        };
        typed(&mut left, "hello");
        key(&mut left, 5, Key::Return);
        assert_eq!((left.closed(), left.types()), (None, false));
        let shows = |window: &Hosted<'_, '_>, text: &str| window.said().ends_with(text);
        assert!(
            shows(&left, "hello") && left.said().contains("before\n"),
            "{}",
            left.said()
        );
        passes(&mut [&mut left, &mut right], 6, |[_, right]| {
            shows(right, "hello")
        });
        drawn(&mut right);
        // Escape empties it; F1 whispers to red.
        typed(&mut right, "not this");
        key(&mut right, 7, Key::Escape);
        assert_eq!((right.closed(), right.types()), (None, false));
        typed(&mut right, "psst");
        key(&mut right, 7, Key::F1);
        passes(&mut [&mut left, &mut right], 8, |[left, _]| {
            shows(left, "psst")
        });
        assert!(!left.said().contains("not this"));
        // A line too long is cut at the edit's width, one character past its line.
        typed(&mut right, &"m".repeat(126));
        key(&mut right, 9, Key::Return);
        let long = right.said().matches('m').count();
        assert!((40..126).contains(&long), "{long}");
        // The map's chat goes on as the screen leaves it.
        let lines = left.chat_left().unwrap();
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], before[0]);
        assert!(
            lines
                .iter()
                .all(|line| line.drawn.is_some_and(|t| t < 1_100))
        );
        assert!(told(&left.report(), "a line in the chat: "));
    });
}

#[test]
fn a_trade_s_end_closes_the_visited_player_s_window() {
    with_drawn(ALLY, "trade-end", |drawn_with, file| {
        let map = PathBuf::from("game 1");
        let rules = host_rules();
        let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
        let (mut online, [blue, _tan], _host) = uploaded_three("trade-end", &file.0);
        let mut blue = blue.seated();
        seen(&mut blue);
        let (knight, at) = hero(&online, red_p);
        let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
        let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
        let mut other = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
        assert!(red.tick(0).unwrap() && other.tick(0).unwrap());
        let step = vec![WirePos { x: at.x + 1, ..at }];
        assert_eq!(red.walk(1, knight, step).unwrap(), None);
        for _ in 0..1_000 {
            other.waited(2).unwrap();
            if other.trade_due().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        other.trade_shown(true);
        let waiting = Fixed {
            waiting: true,
            player: 1,
            ..screen(drawn_with)
        };
        let mut right = Hosted::open(&mut other, waiting, None).unwrap();
        assert_eq!(
            red.answer(3, h3_protocol::wire::game::Answer::Close {}),
            Ok(None)
        );
        for _ in 0..1_000 {
            pass(&mut right, 4);
            if right.closed().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(right.closed(), Some(Closed::Return));
        assert!(told(&right.report(), "closed: the trade is over"));
        let window: &mut dyn Attended = &mut right;
        window.tick(5);
        assert!(window.report().is_empty());
    });
}
