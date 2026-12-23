//! An ally's town's screen from afar (E24 M8, MCL-Q195, design-m8 §8.57): opened from the map with
//! no hero of the viewer's in the town, in a hot seat and at a server's seat; read alone, no command
//! sent; ended when the ally loses the town. On the installation's archives (skipped without them).

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::compose::FORMAT;
use h3_map_view::reach::TownOpened;
use h3_map_view::town::sequence::{Ask, Input as Asked};
use h3_protocol::wire::game::{Pos as WirePos, TownScreen};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::Key;

use super::town::{Drawn, click, key, told, with_drawn};
use super::{online_view, red_view};
use crate::dialogs::{Attended, Closed, Dialog};
use crate::hot_seat::tests::{hero, walk};
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::{Kept, begin};
use crate::remote::tests::{rules as host_rules, uploaded_three};
use crate::town_play::{Chain, Facts, Halls, Hosted, LIST_MOVED, opened_town};
use crate::town_screen::Kit;
use crate::window::{Ended, Session};

/// Blue's Necropolis Elmgrave with every building it can have, by water (`necropolis-all`'s), Blue
/// Red's ally, Tan their enemy; Red's hero and its Castle far off.
const AFAR: &str = r#"
size = 36
terrain = "grass"
patches = [{ terrain = "water", from = [12, 22], to = [26, 28] }]
explored = "start"
view = [8, 12, 0]
heroes = [{ at = [5, 5] }, { at = [33, 5], owner = 1 }, { at = [33, 33], owner = 2 }]
towns = [
    { at = [8, 32], faction = 0, owner = 0, buildings = "fort", name = "Ashford" },
    { at = [20, 20], faction = 4, owner = 1, buildings = "capitol", name = "Elmgrave", garrison = [[56, 12]], bits = [
        6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
        30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40] },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
select = { hero = [5, 5] }
"#;

/// The mouse's point.
const AT: (u64, [i32; 2]) = (0, [233, 470]);

/// The screen's facts, kit and halls of the town of the colour `owner` opened on the map in `s`'s
/// view with the answers `screens`, and the town.
fn opened_on_map<'d>(
    drawn: &'d Drawn<'_>,
    s: &dyn Session,
    (owner, screens): (u8, &[(u16, TownScreen)]),
) -> (Chain<Facts>, Kit<'d>, Halls, u16) {
    let view = s.view().unwrap();
    let town = (view.towns.iter().find(|t| t.owner == Some(owner))).unwrap();
    let anchor = (town.anchor.x, town.anchor.y);
    let object = (drawn.map.objects.iter())
        .position(|o| (u16::from(o.anchor.x), u16::from(o.anchor.y)) == anchor)
        .unwrap();
    let opened = TownOpened::Map(object);
    let sources = drawn.sources(screens);
    assert_eq!(opened_town(&view, opened, &sources), Some(town.town));
    let facts = Facts::of(&view, opened, &sources, 0).unwrap();
    let mut kit = Kit::new(
        drawn.town.clone(),
        (drawn.layout, drawn.tables, drawn.texts),
        drawn.archives,
    )
    .unwrap();
    let halls = Halls::of(&facts, drawn.rules, &mut kit).unwrap();
    (Chain::new(facts), kit, halls, town.town)
}

/// A point of the screen where a click asks what `wanted` takes.
fn spot(town: &Hosted<'_, '_>, wanted: impl Fn(&Ask) -> bool) -> (i32, i32) {
    let points = (0..560)
        .step_by(4)
        .flat_map(|y| (0..800).step_by(4).map(move |x| (x, y)));
    let asks = |&(x, y): &(i32, i32)| {
        let ask = town.screen().ask(Asked::Click([x, y]));
        ask.is_some_and(|ask| wanted(&ask))
    };
    points.into_iter().find(asks).unwrap()
}

#[test]
fn an_ally_s_town_opens_from_afar_and_is_read_alone_in_a_hot_seat() {
    with_drawn(AFAR, "afar", |drawn, file| {
        let game = begin(&file.0, None, (4, UNLIMITED), drawn.rules).unwrap();
        let mut hot = HotSeat::start(&game, drawn.rules).unwrap();
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, drawn.rules), &mut kept);
        let before = viewed.view().unwrap();
        let blue = before.towns.iter().find(|t| t.owner == Some(1)).unwrap();
        let screen = viewed.town_screen(blue.town).unwrap().unwrap().unwrap();
        assert!(screen.upgrades.is_empty() && screen.merchants.is_none());
        let screens = [(blue.town, screen)];
        let (chain, kit, halls, id) = opened_on_map(drawn, &viewed, (1, &screens));
        let given = (&mut viewed as &mut dyn Session, drawn.fixed(&halls));
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        let mut screen = Screen::new(800, 600, FORMAT).unwrap();
        let mut now = 400;
        town.tick(now);
        town.draw(&mut screen).unwrap();
        assert!(town.screen().reads());
        let mut lines = town.report();
        assert!(told(&lines, "the town screen opened: Elmgrave"));
        // Each window a click opens (`within` the fort for a row's), what is told of it, Escape
        // closing it: what the original shows whoever opens it, nothing the viewer may use.
        let dwelling = |ask: &Ask| matches!(ask, Ask::Hire(_));
        let mut opens = |town: &mut Hosted<'_, '_>, wanted: &dyn Fn(&Ask) -> bool, text: &str| {
            now += 200;
            let at = spot(town, wanted);
            click(town, now, at);
            now += 200;
            town.tick(now);
            town.draw(&mut screen).unwrap();
            let told_now = town.report();
            assert!(told(&told_now, text), "{text}: {told_now:?}");
            lines.extend(told_now);
        };
        let mut escapes = Vec::new();
        let hall = format!("the hall of town {id}: buildable [], paid []");
        opens(&mut town, &|ask| matches!(ask, Ask::Hall), &hall);
        escape(&mut town, &mut escapes);
        opens(&mut town, &dwelling, "dialog opened in an ally's town");
        escape(&mut town, &mut escapes);
        let fort = format!("the fort of town {id}: the rows' counts [Some(");
        opens(&mut town, &|ask| matches!(ask, Ask::Fort), &fort);
        opens(&mut town, &dwelling, "dialog opened in an ally's town");
        escape(&mut town, &mut escapes);
        escape(&mut town, &mut escapes);
        let guild = "the book's offer None";
        opens(&mut town, &|ask| matches!(ask, Ask::Guild), guild);
        escape(&mut town, &mut escapes);
        opens(&mut town, &|ask| matches!(ask, Ask::Tavern), "rumour Some");
        escape(&mut town, &mut escapes);
        let shipyard = "the Shipyard's dialog opened";
        opens(&mut town, &|ask| matches!(ask, Ask::Shipyard), shipyard);
        // Enter presses Build: disabled.
        key(&mut town, 60_000, Key::Return);
        assert!(town.over_shown());
        escape(&mut town, &mut escapes);
        let transformer = |ask: &Ask| matches!(ask, Ask::Transformer(_));
        opens(&mut town, &transformer, "the Transformer: targets");
        lines.extend(escapes);
        assert!(told(&lines, "Recruit refused"), "{lines:?}");
        for sent in [" taken", " refused:", "the session's error", "not modelled"] {
            assert!(!told(&lines, sent), "{sent}: {lines:?}");
        }
        drop(town);
        assert_eq!(viewed.view().unwrap(), before);
    });
}

/// Escape at `town`, what it tells added to `lines`.
fn escape(town: &mut Hosted<'_, '_>, lines: &mut Vec<String>) {
    let now = u64::from(town.screen().now()) + 200;
    key(town, now, Key::Escape);
    town.tick(now + 200);
    lines.extend(town.report());
    assert_eq!(town.closed(), None);
}

/// Red's town and Tan's empty one, Blue's hero below its gate, Red and Tan one team against Blue.
const THREE: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [30, 30] }, { at = [6, 11], owner = 1 }, { at = [33, 5], owner = 2 }]\n\
    towns = [{ at = [30, 20], faction = 0, owner = 0, buildings = \"fort\" }, \
    { at = [8, 10], faction = 0, owner = 2, buildings = \"fort\" }, \
    { at = [8, 30], faction = 0, owner = 1, buildings = \"fort\" }]\n\
    teams = [0, 1, 0, 2, 3, 4, 5, 6]\nteams_in_map = true\nview = [0, 0, 0]\n";

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

#[test]
fn an_ally_s_town_opens_from_afar_at_a_server_s_seat_until_it_is_lost() {
    with_drawn(THREE, "online-afar", |drawn, file| {
        let (mut online, others, _host) = uploaded_three("online-afar", &file.0);
        let [blue, _tan] = others;
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut red = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        // Of the enemy's town the view tells no buildings, of the ally's all but the Vortex's flag.
        let view = red.view().unwrap();
        let shown = |owner| {
            let town = view.towns.iter().find(|t| t.owner == Some(owner));
            town.and_then(|t| t.buildings.as_ref())
        };
        assert!(shown(1).is_none() && shown(2).is_some_and(|b| !b.vortex));
        assert_eq!(red.end_turn(0).unwrap(), Ended::Waits);
        let (chain, kit, halls, id) = opened_on_map(drawn, &red, (2, &[]));
        let fixed = crate::town_play::Fixed {
            waiting: true,
            ..drawn.fixed(&halls)
        };
        let given = (&mut red as &mut dyn Session, fixed);
        let mut town = Hosted::open(&chain, kit, given, AT, (true, Bugs::Original), &[]).unwrap();
        let mut screen = Screen::new(800, 600, FORMAT).unwrap();
        // The screen's facts asked of the server, told to the ally.
        let (mut now, mut lines) = (200, Vec::new());
        let mut pass = |town: &mut Hosted<'_, '_>, lines: &mut Vec<String>| {
            // The host's pass: the session listens.
            assert_eq!(town.passed(now), Ok(None));
            town.tick(now);
            town.draw(&mut screen).unwrap();
            lines.extend(town.report());
            now += 50;
            std::thread::sleep(Duration::from_millis(5));
        };
        let answer = format!("town {id}'s screen: ship false");
        for _ in 0..1_000 {
            pass(&mut town, &mut lines);
            if told(&lines, &answer) {
                break;
            }
        }
        assert!(told(&lines, &answer), "{lines:?}");
        assert_eq!(town.closed(), None);
        // Blue walks into it: the team's no more, the screen ends.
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
        for _ in 0..1_000 {
            pass(&mut town, &mut lines);
            if town.closed().is_some() {
                break;
            }
        }
        assert_eq!(town.closed(), Some(Closed::Return), "{lines:?}");
        assert!(told(&lines, LIST_MOVED), "{lines:?}");
        drop(town);
        let view = red.view().unwrap();
        let lost = view.towns.iter().find(|t| t.town == id).unwrap();
        assert_eq!((lost.owner, &lost.buildings), (Some(1), &None));
        assert_eq!(red.town_screen(id).unwrap().flatten(), None);
    });
}
