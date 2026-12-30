//! A right press on the adventure screen (E24 L3, `docs/epics/E24-design-last.md` §9.32) laid out
//! by `crate::popup_play` in a hot seat's view and over a server alike: each press at its point of
//! the screen, asked as the loop asks it, on the viewer's own turn and on another player's. What a
//! seat's popup tells is the view's and the engine's for that seat alone. On the installation's
//! archives (skipped without them).

use std::collections::BTreeMap;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map_view::popup::text::Help;
use h3_map_view::popup::{PopupAsked, PopupOf, Stand, TileOf, TownOf};
use h3_map_view::replay::Replay;
use h3_map_view::status::id;
use h3_map_view::timeline::{Action, Loop, Rules, Start};
use h3_protocol::wire::game::{AdventureCommand, GameCommand, Pos};
use h3_ui::message::{self, MessageBox};

use super::end::{kept as kept_of, seen};
use super::graft::{View, row, waited_for};
use super::hosted::{BEGAN, UP, walked};
use super::town::{Drawn, with_game};
use super::{Kept, online_view};
use crate::hot_seat::UNLIMITED;
use crate::hot_seat::tests::{hero, walk};
use crate::paint::{self, Assets, Painter, Setup};
use crate::popup_play;
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::Session;

/// About Red's hero an Abandoned Mine and a Crypt with their guards, a garrison and a town of Red's
/// and of Blue's.
const PRESSES: &str = include_str!("../../../../../map/situations/game-right-press.toml");
/// Red's hero amid five Seer's Huts, the one north of him not visited yet (E24 L9's).
const HUTS: &str = include_str!("../../../../../map/quest-log/quests-few.toml");
const RED: PlayerId = PlayerId::new(0);

/// A view's adventure screen, pressed.
pub(super) struct Pressed<'a> {
    painter: Painter<'a>,
    start: Start,
    at: Loop,
}

impl<'a> Pressed<'a> {
    /// `viewed`'s view, as the window begins it.
    pub(super) fn new(assets: &'a Assets<'a>, viewed: &dyn Session) -> Self {
        let (record, live) = viewed.record().unwrap();
        let label = "a view".to_owned();
        let (setup, _) = paint::for_live(assets, (record, viewed.rules(), live), label).unwrap();
        let Setup { painter, start, .. } = setup;
        let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
        let at = Loop::start(rules, &start).unwrap();
        Self { painter, start, at }
    }

    /// What a right press at `point` asks.
    fn of(&self, point: [i32; 2]) -> Option<(Stand, PopupOf)> {
        self.at.popup_of(point)
    }

    /// The popup `asked` of `s` laid out, and whether it waited for the server.
    pub(super) fn laid(
        &mut self,
        s: &mut dyn Session,
        fixed: popup_play::Fixed<'_>,
        asked: &PopupAsked,
    ) -> (Result<MessageBox, String>, bool) {
        for pass in 0..500 {
            let texts = (&mut self.painter, self.start.hover.as_deref());
            if let Some(laid) = popup_play::lay(s, fixed, texts, asked, None).unwrap() {
                return (laid, pass > 0);
            }
            s.tick(BEGAN).unwrap();
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("no answer to {asked:?}");
    }
}

/// The game of the situation `text`'s map (written as `name`), Red's view given to `test` with what
/// the adventure screen and the windows are drawn with; nothing without the installation.
pub(super) fn with_pressed(
    text: &str,
    name: &str,
    test: impl FnOnce(&Assets<'_>, &Drawn<'_>, &mut dyn Session),
) {
    crate::script::tests::with_assets(|assets| {
        with_game(text, name, UNLIMITED, |drawn, s| test(assets, drawn, s));
    });
}

/// What a popup is laid out of on `drawn`'s map.
pub(super) fn fixed<'a>(drawn: &'a Drawn<'_>) -> popup_play::Fixed<'a> {
    popup_play::Fixed {
        layout: drawn.layout,
        tables: drawn.battle,
        art: drawn.tables,
        catalogue: drawn.texts,
        manifest: drawn.manifest,
        picks: None,
    }
}

/// The middle of the view's cell of the tile `(x, y)`, the view's corner at (6, 8): the first hero
/// of Red's list, at (15, 16), in its middle.
const fn cell(x: i32, y: i32) -> [i32; 2] {
    [32 * (x - 6) + 16, 32 * (y - 8) + 16]
}

/// The lines of a text's box.
fn line(laid: &MessageBox) -> String {
    laid.shown.texts[&message::TEXT].clone()
}

/// Whether a quick view's army tells its numbers.
fn numbered(laid: &MessageBox) -> bool {
    let told = |id: u16| laid.shown.texts.get(&id).cloned().unwrap_or_default();
    (0..7)
        .map(|n| told(id::COUNTS + n))
        .any(|text| !text.is_empty() && text.chars().all(|c| c.is_ascii_digit() || c == 'k'))
}

#[test]
fn every_right_press_tells_the_same_in_the_hot_seat_and_over_a_server() {
    with_pressed(PRESSES, "right-presses", |assets, drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, blue, _host) = uploaded_pair("right-presses", &map, None);
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let manifest = served.record().unwrap().0.header.manifest;
        let drawn = &Drawn {
            manifest: &manifest,
            ..*drawn
        };
        let fixed = fixed(drawn);
        // The mine, the crypt, the ground beside the hero, the dark; Blue's town and Red's, the
        // garrisons; the town list's first row, End Turn, the date, the status window.
        let points = [
            cell(9, 12),
            cell(13, 18),
            cell(10, 15),
            cell(20, 22),
            cell(16, 12),
            cell(6, 20),
            cell(12, 10),
            cell(16, 18),
            [771, 228],
            [711, 372],
            [700, 586],
            [700, 480],
        ];
        let told = |s: &mut dyn Session| {
            let mut pressed = Pressed::new(assets, s);
            points.map(|point| {
                let (stand, of) = pressed.of(point).unwrap_or_else(|| panic!("{point:?}"));
                let asked = PopupAsked {
                    at: 0,
                    stand,
                    selected: None,
                    of,
                };
                let (laid, waited) = pressed.laid(s, fixed, &asked);
                let laid = laid.unwrap_or_else(|why| panic!("{point:?} {of:?}: {why}"));
                (of, laid, waited)
            })
        };
        let here = told(s);
        let there = told(&mut served);
        // Each of the two games drew its towns' names by its own seed.
        let nameless = |laid: &MessageBox| {
            let mut laid = laid.clone();
            laid.shown.texts.remove(&id::NAME);
            laid
        };
        for (n, ((of, laid, waited), (of_served, served, late))) in
            here.iter().zip(&there).enumerate()
        {
            assert_eq!(of, of_served, "press {n}");
            match of {
                PopupOf::Town(_) => assert_eq!(nameless(laid), nameless(served), "press {n}"),
                _ => assert_eq!(laid, served, "press {n}"),
            }
            assert!(!waited);
            // The engine is asked of a tile that lies there and is seen alone.
            assert_eq!(
                *late,
                matches!(of, PopupOf::Tile(TileOf::Tile(..))),
                "{of:?}"
            );
        }
        let texts = drawn.texts;
        let plain = |key: &str| texts.text(key, &h3_ui::text::Args::new());
        // The mine's guards by their word, never their number; the ground can be dug.
        let mine = line(&here[0].1);
        assert!(mine.contains(&plain("creature.70_other")), "{mine}");
        assert!(!mine.contains(|c: char| c.is_ascii_digit()), "{mine}");
        let ground = line(&here[2].1);
        assert!(ground.ends_with(&plain("map.popup.diggable")), "{ground}");
        assert_eq!(here[3].0, PopupOf::Tile(TileOf::Unexplored));
        assert_eq!(line(&here[3].1), plain("map.popup.unexplored"));
        for town in [4, 5] {
            assert!(matches!(here[town].0, PopupOf::Town(TownOf::Map(_))));
        }
        // Red's own garrison tells its numbers, Blue's its words alone or less.
        assert!(numbered(&here[6].1) && !numbered(&here[7].1));
        assert!(numbered(&here[5].1) && !numbered(&here[4].1));
        assert!(matches!(
            here[8].0,
            PopupOf::Town(TownOf::Listed(0, Some(_)))
        ));
        assert_eq!(here[8].1.shown, here[5].1.shown);
        assert!(matches!(here[9].0, PopupOf::Help(Help::Item(_))));
        assert_eq!(here[11].0, PopupOf::Help(Help::StatusWindow));

        // Blue's seat, whose turn it is not: its own town whole; Red's garrison, which its town sees,
        // without a number; Red's town, which it never saw, is not even on its map.
        let mut blue = blue.seated();
        seen(&mut blue);
        let mut kept_blue = kept_of(&blue);
        let seat = (PlayerId::new(1), 1);
        let mut other = online_view(&mut blue, (&map, &rules), seat, &mut kept_blue);
        let mut pressed = Pressed::new(assets, &other);
        let own = PopupAsked {
            at: 0,
            stand: Stand::Row(228),
            selected: None,
            of: PopupOf::Town(TownOf::Listed(0, None)),
        };
        let laid = pressed.laid(&mut other, fixed, &own).0.unwrap();
        assert!(numbered(&laid));
        // By the places in its own map: each seat's holds what that seat was told of alone.
        let object = |pressed: &Pressed<'_>, at: [u8; 2]| {
            let mut objects = pressed.painter.art().objects.iter();
            objects.position(|o| [o.anchor.x, o.anchor.y] == at)
        };
        let red_s = PopupAsked {
            of: PopupOf::Garrison(object(&pressed, [13, 10]).unwrap()),
            ..own
        };
        let laid = pressed.laid(&mut other, fixed, &red_s).0.unwrap();
        assert!(!numbered(&laid), "{laid:?}");
        assert_eq!(object(&pressed, [8, 20]), None);
    });
}

/// R-l3-2: over a server, a look whose button was let go before its answer came tells the next press on
/// the same tile nothing: Blue has dug there since.
#[test]
fn a_released_press_s_answer_is_not_the_next_one_s() {
    let near = PRESSES.replace("at = [30, 30]", "at = [11, 16]");
    with_pressed(&near, "right-press-late", |assets, drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, blue, _host) = uploaded_pair("right-press-late", &map, None);
        let mut blue = blue.seated();
        let rules = host_rules();
        let mut kept = Kept::default();
        assert_eq!(online.play(RED, GameCommand::EndTurn {}).unwrap(), None);
        let mut served = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        let mut pressed = Pressed::new(assets, &served);
        let (stand, PopupOf::Tile(TileOf::Tile(ground, _))) = pressed.of(cell(10, 15)).unwrap()
        else {
            panic!("no ground");
        };
        let asked = |at| PopupAsked {
            at,
            stand,
            selected: None,
            of: PopupOf::Tile(TileOf::Tile(ground, [11, 16, 0])),
        };
        let manifest = served.record().unwrap().0.header.manifest;
        let drawn = &Drawn {
            manifest: &manifest,
            ..*drawn
        };
        let mut looks = popup_play::Looks::default();
        // The press, let go before the answer.
        let first = asked(500);
        looks.pass(&mut served, Some(&first));
        let texts = (&mut pressed.painter, pressed.start.hover.as_deref());
        let laid = popup_play::lay(&mut served, fixed(drawn), texts, &first, None);
        assert!(laid.unwrap().is_none());
        looks.pass(&mut served, None);
        // Blue digs where its hero stands.
        let theirs = PlayerId::new(1);
        while blue.turn() != Some(theirs) {
            blue.listen().unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        let dig = GameCommand::Adventure {
            command: AdventureCommand::Dig {
                hero: hero(&blue, theirs).0,
            },
        };
        assert_eq!(blue.play(theirs, dig).unwrap(), None);
        // The next press asks again, and is told the tile as it is now.
        let next = asked(9_000);
        looks.pass(&mut served, Some(&next));
        let texts = (&mut pressed.painter, pressed.start.hover.as_deref());
        let laid = popup_play::lay(&mut served, fixed(drawn), texts, &next, None);
        assert!(laid.unwrap().is_none(), "an old answer");
        let laid = pressed.laid(&mut served, fixed(drawn), &next).0.unwrap();
        let text = line(&laid);
        let dug = drawn
            .texts
            .text("map.popup.diggable", &h3_ui::text::Args::new());
        assert!(!text.ends_with(&dug), "{text}");
    });
}

/// R-l3-5: a popup tells the map as the screen shows it (the original's one state, which another
/// machine's messages change one after another as it shows them, `network_map_message` 0x482010): under
/// a held popup the others' turn stands still, so Red's town that Blue's hero has taken meanwhile is
/// told as before the walk; Blue's once the button is let go.
#[test]
fn a_town_s_popup_is_the_town_the_screen_shows() {
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2 }, { at = [7, 10], owner = 1 }]\n\
        towns = [{ at = [14, 9], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n\
        view = [0, 0, 0]\n";
    with_pressed(text, "right-press-taken", |assets, drawn, s| {
        let map = s.map().to_path_buf();
        let (mut online, blue, _host) = uploaded_pair("right-press-taken", &map, None);
        let mut blue = blue.seated();
        let rules = host_rules();
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        assert!(viewed.tick(0).unwrap());
        let manifest = viewed.record().unwrap().0.header.manifest;
        let drawn = &Drawn {
            manifest: &manifest,
            ..*drawn
        };
        let mut view = View::new(assets, &viewed);
        view.start.host.get_or_insert_default().popups = true;
        let shows = Rules::new(assets.tables, assets.layout, assets.bugs);
        view.replay = Replay::new(shows, &view.start, BTreeMap::new()).unwrap();
        view.show(200);
        view.end_turn(&mut viewed);
        waited_for(&mut viewed, |p| p.others.last().is_some_and(|o| o.open));
        view.graft(&viewed).unwrap();
        view.show(view.t + 200);
        // The town list's first row held.
        for action in [Action::Pointer([771, 228]), Action::RightPress] {
            view.replay.give(view.t + 1, action);
        }
        view.show(view.t + 2);
        let asked = view.replay.popup_asked().unwrap();
        let PopupOf::Town(TownOf::Listed(0, Some(door))) = asked.of else {
            panic!("{asked:?}");
        };
        let told = |view: &mut View<'_>, viewed: &mut dyn Session| {
            let behind = view.replay.behind();
            let texts = (&mut view.painter, view.start.hover.as_deref());
            let laid = popup_play::lay(viewed, fixed(drawn), texts, &asked, behind);
            (behind.is_some(), laid.unwrap().unwrap().unwrap())
        };
        let before = told(&mut view, &mut viewed);
        assert!(!before.0);
        let theirs = PlayerId::new(1);
        while blue.turn() != Some(theirs) {
            blue.listen().unwrap();
            std::thread::sleep(Duration::from_millis(5));
        }
        let gate = Pos {
            x: door.x.into(),
            y: door.y.into(),
            level: door.z,
        };
        let (hero, at) = hero(&blue, theirs);
        let mut path = row(at.x, gate.x, at.y);
        path.push(gate);
        assert_eq!(blue.play(theirs, walk(hero, path)).unwrap(), None);
        waited_for(&mut viewed, |p| {
            p.others.last().is_some_and(|o| !o.walks.is_empty())
        });
        let owned = |s: &dyn Session| {
            let towns = s.view().unwrap().towns;
            towns.iter().filter(|t| t.owner == Some(0)).count()
        };
        assert_eq!(owned(&viewed), 1);
        view.graft(&viewed).unwrap();
        view.show(view.t + 3_000);
        let held = told(&mut view, &mut viewed);
        assert_eq!(held, (true, before.1.clone()));
        // The next pass asks the same (R-l12-7: its view is the one kept).
        assert_eq!(told(&mut view, &mut viewed), held);
        view.replay.give(view.t + 1, Action::RightRelease);
        view.show(view.t + 3_000);
        let after = told(&mut view, &mut viewed);
        assert!(!after.0 && after.1 != before.1);
    });
}

/// A Seer's Hut's popup before and after its visit (E24 L3 with L9's facts): its name, then its
/// seer's and what it asks, as the quest log has them.
#[test]
fn a_hut_s_popup_tells_its_seer_and_its_quest_once_visited() {
    with_pressed(HUTS, "right-press-huts", |assets, drawn, s| {
        let told = |s: &mut dyn Session| {
            let mut pressed = Pressed::new(assets, s);
            let cells = (0..17).flat_map(|y| (0..18).map(move |x| [32 * x + 16, 32 * y + 16]));
            let hut = |(_, of): &(Stand, PopupOf)| matches!(of, PopupOf::Tile(TileOf::Tile(tile, [10, 9, 0])) if tile.class == 83);
            let (stand, of) = cells.filter_map(|at| pressed.of(at)).find(hut).unwrap();
            let asked = PopupAsked {
                at: 0,
                stand,
                selected: None,
                of,
            };
            line(&pressed.laid(s, fixed(drawn), &asked).0.unwrap())
        };
        let plain = |key: &str| drawn.texts.text(key, &h3_ui::text::Args::new());
        assert_eq!(told(s), plain("object.83"));
        walked(s, UP);
        let view = s.view().unwrap();
        let [quest] = &view.quests[..] else {
            panic!("{:?}", view.quests);
        };
        let seer = plain(&format!("seer-name.{}", quest.seer.unwrap()));
        let text = told(s);
        let (name, asks) = text.split_once("\n\n").unwrap();
        assert!(name.contains(&seer), "{text}");
        assert!(!asks.is_empty(), "{text}");
    });
}
