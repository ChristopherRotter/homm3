//! What another player's machine tells over a window that is open (E24 M6 T9, `crate::dialogs`'
//! `over`), over a server: Red's gifts at the Trading Post while Blue, waiting, has its town screen
//! open. On the installation's archives (skipped without them).

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::ending::Fact;
use h3_render::screen::Screen;
use h3_sdl::Key;

use super::end::{POST_MAP, kept, seen, sent};
use super::online_view;
use super::town::{key, with_drawn};
use crate::dialogs::{Dialog as _, Over, attend};
use crate::hot_seat::tests::hero;
use crate::paint::{self, Painter};
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::town_play::{Fixed, Hosted};
use crate::window::Session as _;

/// A pass of the host over `over` at `now` (`dialogs::host`).
fn pass(over: &mut Over<'_>, painter: &mut Painter<'_>, now: u64) {
    over.tick(now);
    over.tell(painter, now, true).unwrap();
    attend(over, now);
}

/// `over`'s frame at its last pass: with the box told over it, and its bottom rows, the town's
/// resource bar.
fn frame(over: &mut Over<'_>, painter: &mut Painter<'_>) -> (Screen, Vec<u16>) {
    let mut screen = Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
    over.draw(&mut screen).unwrap();
    let bar = screen.pixels()[800 * 578..].to_vec();
    if let Some(message) = over.message() {
        painter.box_onto(&mut screen, message).unwrap();
    }
    (screen, bar)
}

#[test]
fn a_gift_is_told_over_the_town_screen_at_once_over_a_server() {
    crate::script::tests::with_assets(|assets| {
        with_drawn(POST_MAP, "gift-over", |drawn, file| {
            let map = PathBuf::from("game 1");
            let rules = host_rules();
            let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
            let (mut online, blue, _host) = uploaded_pair("gift-over", &file.0, None);
            let mut blue = blue.seated();
            seen(&mut blue);
            let (ours, at) = hero(&online, red_p);
            let (mut kept_red, mut kept_blue) = (kept(&online), kept(&blue));
            let mut red = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept_red);
            let mut other = online_view(&mut blue, (&map, &rules), (blue_p, 1), &mut kept_blue);
            assert!(red.tick(0).unwrap() && other.tick(0).unwrap());
            let mut painter = {
                let (record, live) = other.record().unwrap();
                let told = (record, &rules, live);
                (paint::for_live(assets, told, "Blue's view".to_owned()).unwrap())
                    .0
                    .painter
            };
            let before = other.view().unwrap().treasury.clone();
            let (chain, kit, halls) = drawn.opened(&other, &[]);
            let fixed = Fixed {
                colour: 1,
                waiting: true,
                ..drawn.fixed(&halls)
            };
            let given = (&mut other as &mut dyn crate::window::Session, fixed);
            let looks = (true, h3_render::Bugs::Original);
            let mut town = Hosted::open(&chain, kit, given, (0, [400, 300]), looks, &[]).unwrap();
            let mut over = Over::new(&mut town);
            // The screen's own facts first (a server's, asked at its passes).
            for now in (1..200).map(|k| k * 10) {
                pass(&mut over, &mut painter, now);
                std::thread::sleep(Duration::from_millis(2));
            }
            assert!(over.message().is_none());
            sent(&mut red, ours, at);
            let mut now = 2_000;
            let mut plain = None;
            while over.message().is_none() {
                over.tick(now);
                plain = Some(frame(&mut over, &mut painter));
                over.tell(&mut painter, now, true).unwrap();
                attend(&mut over, now);
                now += 1;
                assert!(now < 3_000, "nothing told");
                std::thread::sleep(Duration::from_millis(5));
            }
            let gift = |resource, amount| Fact::Sent {
                from: 0,
                gifts: vec![(resource, amount)],
            };
            let line = |fact: &Fact| format!("told over it: {fact:?}");
            assert_eq!(over.lines(), [line(&gift(6, 500))]);
            assert_eq!(over.closed(), None);
            let (plain, bar) = plain.unwrap();
            let (boxed, under) = frame(&mut over, &mut painter);
            assert!(plain.pixels() != boxed.pixels() && under == bar);
            // The second waits for the first's close, by its time; Enter closes it.
            let until = over.due().unwrap();
            pass(&mut over, &mut painter, until - 1);
            assert_eq!(over.lines(), Vec::<String>::new());
            assert_eq!(over.enlisted(), None);
            pass(&mut over, &mut painter, until);
            // The first's gold for the map's bar once it closed.
            let gain = over.enlisted().unwrap();
            assert_eq!(gain.resources, [0, 0, 0, 0, 0, 0, 500]);
            assert_eq!(over.lines(), [line(&gift(0, 2))]);
            key(&mut over, until + 5, Key::Return);
            assert!(over.message().is_none());
            // The town's resource bar with what came.
            pass(&mut over, &mut painter, until + 10);
            let (_, after) = frame(&mut over, &mut painter);
            assert!(after != bar);
            assert_eq!(over.closed(), None);
            drop(over);
            drop(town);
            let now = other.view().unwrap().treasury;
            assert_eq!((now[6] - before[6], now[0] - before[0]), (500, 2));
            assert_eq!(other.told(false), []);
        });
    });
}
