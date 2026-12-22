//! The screens and dialogs open as the session moves on under them (E24 M8 T9's fixes of R4-2,
//! R4-4 and R4-5, design-m8 §8.51): the viewer's own turn's time run out, a town lost to another
//! player.

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::compose::FORMAT;
use h3_map_view::reach::TownOpened;
use h3_protocol::wire::game::{GameCommand, Pos as WirePos};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::Event;

use super::town::with_drawn;
use super::{MapFile, Staying, TWO, online_view, viewed};
use crate::dialogs::{Closed, Dialog, Input};
use crate::hot_seat::tests::{hero, walk};
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::{Kept, begin};
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::town_play::{Hosted, LIST_MOVED, asked_town};
use crate::window::{Ended, KeptMessage, Session as _};

/// Red's three towns, the first with nobody in it, Blue's hero below its gate; both in reach of
/// each other's sight, Red's hero far off.
const THREE_TOWNS: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [30, 30] }, { at = [6, 11], owner = 1 }]\n\
    towns = [{ at = [8, 10], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [20, 10], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [30, 20], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [8, 30], faction = 0, owner = 1, buildings = \"fort\" }]\n\
    view = [0, 0, 0]\n";

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// `dialog` ticked every 5 ms from the host's `now` until it closes: its report's lines.
fn until_closed(dialog: &mut dyn Dialog, mut now: u64) -> Vec<String> {
    let mut screen = Screen::new(800, 600, FORMAT).unwrap();
    for _ in 0..1_000 {
        dialog.tick(now);
        dialog.draw(&mut screen).unwrap();
        if dialog.closed().is_some() {
            return dialog.report();
        }
        now += 50;
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("open after five seconds: {:?}", dialog.report());
}

#[test]
fn a_town_lost_under_a_waiting_town_screen_ends_it() {
    // E24 M8 T9 (R4-2): Red's third town's screen open on Blue's turn; Blue's hero walks into the
    // first, empty one (no battle: no message kept). The screen, whose places are its opening's
    // three towns, ends with its cancel, told; the second town's slot pressed meanwhile opens
    // nothing past the shorter list. After it a slot is asked by its town's entrance (R4-6): the
    // second town's is the list's first now, the lost one's none. On the installation; skipped
    // without it.
    with_drawn(THREE_TOWNS, "online-town-lost", |drawn, file| {
        let (mut online, blue, _host) = uploaded_pair("online-town-lost", &file.0, None);
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        assert_eq!(red.towns().unwrap().len(), 3);
        assert_eq!(red.end_turn(0).unwrap(), Ended::Waits);
        let (chain, kit, halls) = drawn.opened_at(&red, 2, &[]);
        let doors: Vec<_> = chain.item.list.iter().map(|l| l.entrance).collect();
        assert_eq!(doors[0], Some([6, 10, 0]));
        let fixed = crate::town_play::Fixed {
            waiting: true,
            ..drawn.fixed(&halls)
        };
        let mut town = Hosted::open(
            &chain,
            kit,
            (&mut red, fixed),
            (0, [400, 300]),
            (true, Bugs::Original),
            &[],
        )
        .unwrap();
        let mut screen = Screen::new(800, 600, FORMAT).unwrap();
        for now in [200, 400, 1_000] {
            town.tick(now);
            town.draw(&mut screen).unwrap();
        }
        assert_eq!(town.closed(), None);
        for _ in 0..1_000 {
            blue.listen().unwrap();
            if blue.turn() == Some(BLUE) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let (theirs, at) = hero(&blue, BLUE);
        let gate = WirePos { y: at.y - 1, ..at };
        assert_eq!(blue.play(BLUE, walk(theirs, vec![gate])).unwrap(), None);
        // The list's second slot pressed at each pass.
        let mut now = 1_050;
        let mut lines = Vec::new();
        for _ in 0..1_000 {
            for down in [true, false] {
                let at = (770, 470);
                town.input(&Input::Event(Event::Click { down, at }, None), now);
            }
            town.tick(now);
            town.draw(&mut screen).unwrap();
            lines.extend(town.report());
            if town.closed().is_some() {
                break;
            }
            now += 50;
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(town.closed(), Some(Closed::Return), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains(LIST_MOVED)), "{lines:?}");
        drop(town);
        assert_eq!(red.towns().unwrap().len(), 2);
        let view = red.view().unwrap();
        let asked = |door: Option<[i32; 3]>, place| {
            let asked = h3_map_view::reach::TownAsked {
                at: 0,
                opened: TownOpened::Listed(place),
                door: door.map(|[x, y, z]| h3_map::model::Pos {
                    x: u8::try_from(x).unwrap(),
                    y: u8::try_from(y).unwrap(),
                    z: u8::try_from(z).unwrap(),
                }),
                waiting: true,
            };
            asked_town(&view, &asked, &drawn.sources(&[]))
        };
        assert_eq!(asked(doors[1], 1), Some(TownOpened::Listed(0)));
        assert_eq!(asked(doors[0], 0), None);
        assert_eq!(asked(None, 1), Some(TownOpened::Listed(1)));
    });
}

#[test]
fn the_viewer_s_turn_s_time_run_out_ends_its_town_screen() {
    // E24 M8 T9 (R4-4): Red's town screen open in its own minute; the server ends the turn at its
    // time: the screen ends with its cancel (0x5D32C7), told, and the view's turn is over, its
    // expiry's box the main loop's to show. On the installation; skipped without it.
    with_drawn(THREE_TOWNS, "online-town-time", |drawn, file| {
        let (mut online, _blue, host) = uploaded_pair("online-town-time", &file.0, Some(60_000));
        host.elapse(1, 0);
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        assert_eq!(red.kept(0).unwrap(), None);
        let (chain, kit, halls) = drawn.opened_at(&red, 0, &[]);
        let mut town = Hosted::open(
            &chain,
            kit,
            (&mut red, drawn.fixed(&halls)),
            (0, [400, 300]),
            (true, Bugs::Original),
            &[],
        )
        .unwrap();
        for now in [200, 1_000] {
            town.tick(now);
        }
        assert_eq!(town.closed(), None);
        host.elapse(1, 60_001);
        let lines = until_closed(&mut town, 1_050);
        let told = KeptMessage::Time.told();
        assert!(lines.iter().any(|l| l.contains(told)), "{lines:?}");
        drop(town);
        assert!(!red.waits() && !red.tick(9_000).unwrap());
        assert_eq!(red.kept(9_000).unwrap(), Some(KeptMessage::Time));
    });
}

#[test]
fn the_viewer_s_turn_s_time_run_out_closes_the_host_s_dialog() {
    // E24 M8 T9 (R4-4): the system options open in the viewer's own minute. Over a server they
    // close once the frames tell its end, a hot seat's as its clock ends it, where the view stood
    // kept (it is set up again from there); Blue's turn over since, over a server, the viewer's
    // next turn come.
    let file = MapFile::new("dialog-time", TWO);
    let (mut online, blue, host) = uploaded_pair("dialog-time", &file.0, Some(60_000));
    host.elapse(1, 0);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut dialogs = Staying::default();
    let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    red.dialogs = Some(&mut dialogs);
    {
        let mut dialog = red.system_options(10).unwrap();
        dialog.tick(10);
        assert_eq!(dialog.closed(), None);
        host.elapse(1, 60_001);
        let lines = until_closed(dialog.as_mut(), 20);
        assert_eq!(dialog.closed(), Some(Closed::Return));
        assert_eq!(lines, ["the host's dialog closed: the turn's time ran out"]);
    }
    let mut blue = blue.seated();
    for _ in 0..1_000 {
        blue.listen().unwrap();
        if blue.turn() == Some(BLUE) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(blue.play(BLUE, GameCommand::EndTurn {}).unwrap(), None);
    let mut told = None;
    for _ in 0..1_000 {
        told = red.kept(30).unwrap();
        if told == Some(KeptMessage::Turn) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(told, Some(KeptMessage::Turn));

    let rules = h3_battle_client::maps::rules().unwrap();
    let game = begin(&file.0, Some(&[0][..]), (4, 0), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut kept = Kept::default();
    let mut view = viewed(&mut hot, (&game, &rules), RED, Some(60_000), &mut kept);
    assert!(view.tick(1_000).unwrap());
    let mut dialogs = Staying::default();
    view.dialogs = Some(&mut dialogs);
    {
        let mut dialog = view.system_options(2_000).unwrap();
        dialog.tick(60_990);
        assert_eq!(dialog.closed(), None);
        dialog.tick(61_000);
        assert_eq!(dialog.closed(), Some(Closed::Return));
    }
    assert!(!view.tick(61_000).unwrap());
    view.leave(Vec::new());
    assert_eq!(view.left.take().unwrap().view.day, 1);
    // Untimed: never.
    let game = begin(&file.0, Some(&[0][..]), (4, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let mut kept = Kept::default();
    let mut view = viewed(&mut hot, (&game, &rules), RED, None, &mut kept);
    let mut dialogs = Staying::default();
    view.dialogs = Some(&mut dialogs);
    let mut dialog = view.system_options(2_000).unwrap();
    dialog.tick(9_000_000);
    assert_eq!(dialog.closed(), None);
}
