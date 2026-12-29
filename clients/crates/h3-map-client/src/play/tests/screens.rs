//! A town screen open as its town list changes under it (E24 M8 T9's fixes of R4-2 and R4-6,
//! design-m8 §8.51): a town lost to another player on its turn.

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::compose::FORMAT;
use h3_map_view::reach::TownOpened;
use h3_protocol::wire::game::Pos as WirePos;
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::Event;

use super::online_view;
use super::town::with_drawn;
use crate::dialogs::{Closed, Dialog, Input};
use crate::hot_seat::tests::{hero, walk};
use crate::play::Kept;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::town_play::{Hosted, LIST_MOVED, asked_town};
use crate::window::{Ended, Session as _};

/// Red's three towns, the first with nobody in it, Blue's hero below its gate; both in reach of
/// each other's sight, Red's hero far off.
pub(super) const THREE_TOWNS: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [30, 30] }, { at = [6, 11], owner = 1 }]\n\
    towns = [{ at = [8, 10], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [20, 10], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [30, 20], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [8, 30], faction = 0, owner = 1, buildings = \"fort\" }]\n\
    view = [0, 0, 0]\n";

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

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
