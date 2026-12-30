//! An ally's hero that meets the waiting viewer's (E24 M8, the user's answers of 2026-12-29, design-m8
//! §8.69), over the loopback with three seats and drawn by the view's painter: its walk as it happens,
//! then the exchange; what the ally does there meanwhile, the exchange over before its walk is, a
//! second meeting, an attack after it, the connection lost while the walk shows; and the viewer's own
//! end by another's walk. All of it again at the viewer's own turn.

use std::path::Path;
use std::time::Duration;

use h3_map_view::clock::Linked;
use h3_map_view::live::Selected;
use h3_map_view::timeline::Action;
use h3_protocol::wire::game::{
    Answer, ArmyCommand, ArmyRef, ArmySlot, GameCommand, GameObservation, Manage, Pos as WirePos,
};

use super::attacks::{
    BLUE, PURPLE, RED, STRONG, WEAK, afresh, attacked, battle, seen, tiles, towns, walks,
};
use super::graft::{View, row};
use super::loser::in_turn;
use super::missed::aside;
use super::{CASTLE, MapFile, links, online_view, waited_on};
use h3_ui::message::Key;

use crate::hot_seat::tests::hero;
use crate::leaving::{self, Ending, Leaving};
use crate::play::{Kept, Viewed};
use crate::remote::tests::{rules as host_rules, uploaded_three};
use crate::remote::{Online, Remote};
use crate::window::Session;
use crate::window::met::{self, Met, Pass};

/// The map file `name` of `heroes` and `towns` on grass, Blue and Purple allies.
fn map(name: &str, heroes: &str, towns: &str) -> MapFile {
    let text = format!(
        "size = 36\nterrain = \"grass\"\nheroes = [{heroes}]\n{towns}\
         teams = [0, 1, 1, 2, 3, 4, 5, 6]\nteams_in_map = true\nview = [0, 0, 0]\n"
    );
    MapFile::with(name, &text, &[CASTLE])
}

/// Red's hero far from the others, Blue's in the west with three stacks, two of Purple's on its row.
fn allies() -> String {
    format!(
        "{{ at = [5, 9], class = 2, {STRONG} }}, \
         {{ at = [4, 5], owner = 1, map_army = [[0, 7], [2, 6], [4, 3]] }}, \
         {{ at = [8, 5], owner = 2, {WEAK} }}, {{ at = [12, 5], owner = 2, {WEAK} }}"
    )
}

/// `waiting` read on until `until` holds, the walks told grafted on.
fn told(
    (waiting, view): (&mut Viewed<'_, Remote>, &mut View<'_>),
    until: impl Fn(&Viewed<'_, Remote>) -> bool,
) {
    for _ in 0..2_000 {
        waiting.waited(1_000).unwrap();
        if until(waiting) {
            view.graft(waiting).unwrap();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the waiting view was not told");
}

/// The window's pass for a meeting; its lines.
fn pass(
    (waiting, view): (&mut Viewed<'_, Remote>, &mut View<'_>),
    met: &mut Option<Met>,
) -> (Pass, Vec<String>) {
    let mut lines = Vec::new();
    let of = (&mut view.painter, &mut view.replay, &mut view.start);
    let at = (view.t + 1, [400, 300], None);
    let did = met::pass(waiting, of, at, met, &mut lines);
    (did, lines)
}

/// The stacks of the hero `id` in `view`, by their counts.
fn counts(view: &GameObservation, id: u16) -> Vec<u32> {
    let hero = view.adventure.heroes.iter().find(|h| h.id == id).unwrap();
    let army = &hero.own.as_ref().unwrap().army;
    army.iter().map(|s| s.count).collect()
}

/// `giver` gives the stack of its hero `from`'s slot `slot` to the free slot `to` of the hero `ally`.
fn gives(giver: &mut dyn Session, (from, slot): (u16, u8), (ally, to): (u16, u8)) {
    let at = |hero, slot| ArmySlot {
        army: ArmyRef::Hero { hero },
        slot,
    };
    let command = ArmyCommand::Move {
        from: at(from, slot),
        to: at(ally, to),
    };
    let manage = Manage::Army { command };
    let played = giver.manage(3, GameCommand::Manage { manage }).unwrap();
    assert_eq!(played, None);
}

/// Purple's heroes by their column.
fn purple_s(view: &GameObservation, x: u16) -> u16 {
    let mut heroes = view.adventure.heroes.iter();
    heroes.find(|h| h.owner == 2 && h.pos.x == x).unwrap().id
}

/// The path from the tile west of the hero at (8, 5) round him to the one at (12, 5).
fn round() -> Vec<WirePos> {
    let mut path = row(7, 11, 4);
    path.extend(row(11, 12, 5));
    path
}

#[test]
fn an_ally_s_walk_shows_as_it_happens_then_the_exchange() {
    // Purple waits. Red's hero walks in its sight; Blue's, its ally's, comes to Purple's first hero and
    // gives him a stack at once: both walks, then the map on the hero, then the exchange
    // with the stack given. Blue closes it, walks on to the second hero: that walk, a click ends
    // it, the exchange. Blue closes it, walks home, ends its turn: at Purple's turn every walk.
    crate::script::tests::with_assets(|assets| {
        let file = map("met-three", &allies(), towns(true));
        let (red, [blue, purple], _host) = uploaded_three("met-three", &file.0);
        let (mut red, mut blue, mut purple) = (red, blue.seated(), purple.seated());
        seen(&mut blue, BLUE);
        seen(&mut purple, PURPLE);
        let rules = host_rules();
        let map: &Path = Path::new("game 1");
        let (mut a, mut b, mut c) = (Kept::default(), Kept::default(), Kept::default());
        let mut waiting = online_view(&mut purple, (map, &rules), (PURPLE, 2), &mut c);
        let mut view = View::new(assets, &waiting);
        view.show(200);
        let (first, second) = (hero(&red, RED).0, hero(&blue, BLUE).0);
        {
            let mut walker = online_view(&mut red, (map, &rules), (RED, 0), &mut a);
            assert_eq!(walker.walk(1, first, row(5, 7, 9)).unwrap(), None);
            walker.end_turn(2).unwrap();
        }
        in_turn(&mut blue, BLUE);
        let mut ally = online_view(&mut blue, (map, &rules), (BLUE, 1), &mut b);
        assert_eq!(ally.walk(1, second, row(4, 8, 5)).unwrap(), None);
        let mut met = None;
        told((&mut waiting, &mut view), |v| v.trade_due().is_some());
        assert_eq!(waiting.trade_due(), Some((1, true)));
        assert!(!met::told(&waiting, met.as_ref()));
        let own = purple_s(&waiting.view().unwrap(), 8);
        assert_eq!(counts(&waiting.view().unwrap(), own), [5, 5]);
        let (did, lines) = pass((&mut waiting, &mut view), &mut met);
        assert!(matches!(did, Pass::Said) && lines[0].ends_with("an ally's hero met the viewer's"));
        // Blue gives while they show.
        gives(&mut ally, (second, 1), (own, 4));
        assert!(met::told(&waiting, met.as_ref()));
        assert_eq!(view.replay.settled(view.t + 5), Ok(false));
        let before = [tiles(0, 5, 7, 9), tiles(1, 4, 7, 5)].concat();
        assert_eq!(aside(&mut view), before);
        view.show(view.t + 1);
        assert_eq!(view.replay.settled(view.t), Ok(true));
        let drawn = view.replay.at(view.t).unwrap().drawn;
        assert_eq!(drawn.kingdom.selected, Selected::Hero(0));
        assert_eq!((drawn.view.x, drawn.view.y), (8 - 9, 5 - 8));
        told((&mut waiting, &mut view), |v| {
            counts(&v.view().unwrap(), own).len() == 3
        });
        view.show(view.t + 2);
        let (did, _) = pass((&mut waiting, &mut view), &mut met);
        let Pass::Opens(opened) = did else {
            panic!("{did:?}");
        };
        assert!(met.is_none() && waiting.trade_due().is_none() && waiting.trade().is_some());
        // What the meeting changed is told the map from its opening on, not the screen's.
        assert_eq!(counts(&opened, own), [5, 5]);
        let closed = waiting.closing_view().unwrap();
        assert!(met::changed((&*opened, &closed), &waiting, &view.painter, None).is_some());
        assert!(met::changed((&closed, &closed), &waiting, &view.painter, None).is_none());
        afresh(assets, &mut view);
        // The second.
        assert_eq!(ally.answer(3, Answer::Close {}).unwrap(), None);
        assert_eq!(ally.walk(4, second, round()).unwrap(), None);
        told((&mut waiting, &mut view), |v| v.trade_due().is_some());
        assert_eq!(waiting.trade_due(), Some((2, true)));
        pass((&mut waiting, &mut view), &mut met);
        view.show(view.t + 150);
        assert!(view.replay.at(view.t).unwrap().drawn.aside);
        view.replay.give(view.t + 1, Action::Click([300, 300]));
        view.show(view.t + 3);
        let drawn = view.replay.at(view.t).unwrap().drawn;
        assert_eq!(drawn.kingdom.selected, Selected::Hero(1));
        assert!(drawn.waiting && !drawn.aside);
        assert_eq!(view.replay.settled(view.t), Ok(true));
        let (did, _) = pass((&mut waiting, &mut view), &mut met);
        assert!(matches!(did, Pass::Opens(_)));
        assert_eq!(ally.answer(5, Answer::Close {}).unwrap(), None);
        assert_eq!(ally.walk(6, second, row(11, 9, 4)).unwrap(), None);
        ally.end_turn(7).unwrap();
        waited_on(&mut waiting, 2_000);
        view.graft(&waiting).unwrap();
        let shown = walks(&mut view);
        assert_eq!(shown[..before.len()], before);
        assert_eq!(shown[shown.len() - 2..], tiles(1, 11, 9, 4));
        assert!(!view.replay.at(view.t).unwrap().drawn.waiting);
        assert!(waiting.trade_due().is_none());
        afresh(assets, &mut view);
    });
}

#[test]
fn an_exchange_over_before_its_walks_are_never_opens() {
    // Blue gives a stack, closes the exchange and walks on to Purple's second hero while the walk to the
    // first shows; Purple's connection lost and back meanwhile. The first walk whole, the map on the
    // first hero; the way to the second, its exchange, which changed what the first did too. Blue closes
    // that before Purple's window comes to it: nothing opens, the map told what changed. Then Blue ends,
    // Purple sees it all again; and Red, no ally, attacks: its walk, then the battle.
    crate::script::tests::with_assets(|assets| {
        let file = map("met-over", &allies(), towns(true));
        let (mut red, [blue, purple], host) = uploaded_three("met-over", &file.0);
        let (mut blue, mut purple) = (blue.seated(), purple.seated());
        seen(&mut blue, BLUE);
        seen(&mut purple, PURPLE);
        let rules = host_rules();
        let map: &Path = Path::new("game 1");
        let (mut a, mut b, mut c) = (Kept::default(), Kept::default(), Kept::default());
        let mut waiting = online_view(&mut purple, (map, &rules), (PURPLE, 2), &mut c);
        let mut view = View::new(assets, &waiting);
        view.show(200);
        red.play(RED, GameCommand::EndTurn {}).unwrap();
        in_turn(&mut blue, BLUE);
        let second = hero(&blue, BLUE).0;
        let mut ally = online_view(&mut blue, (map, &rules), (BLUE, 1), &mut b);
        assert_eq!(ally.walk(1, second, row(4, 8, 5)).unwrap(), None);
        let mut met = None;
        told((&mut waiting, &mut view), |v| v.trade_due().is_some());
        let own = [8, 12].map(|x| purple_s(&waiting.view().unwrap(), x));
        pass((&mut waiting, &mut view), &mut met);
        gives(&mut ally, (second, 1), (own[0], 4));
        assert_eq!(ally.answer(3, Answer::Close {}).unwrap(), None);
        // The connection cut, the seat re-taken: nothing told twice.
        host.cut(*host.seats().last().unwrap());
        let mut lost = Vec::new();
        for _ in 0..2_000 {
            waiting.waited(1_000).unwrap();
            lost.extend(links(&mut waiting));
            if lost.len() == 2 {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(lost, [Linked::Lost, Linked::Back]);
        assert_eq!(ally.walk(4, second, round()).unwrap(), None);
        for _ in 0..2_000 {
            waiting.waited(1_000).unwrap();
            if waiting.trade_due() == Some((2, true)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        view.graft(&waiting).unwrap();
        // The window told the map of the first meeting; the second told before the way to it shows.
        assert!(!met::told(&waiting, met.as_ref()));
        let (did, _) = pass((&mut waiting, &mut view), &mut met);
        assert!(matches!(did, Pass::Said));
        gives(&mut ally, (second, 0), (own[1], 4));
        assert_eq!(aside(&mut view), tiles(1, 4, 7, 5));
        view.show(view.t + 1);
        let drawn = view.replay.at(view.t).unwrap().drawn;
        assert_eq!(drawn.kingdom.selected, Selected::Hero(0));
        let way = tiles(1, 7, 11, 4);
        assert_eq!(aside(&mut view)[1..], way[1..]);
        assert_eq!(ally.answer(5, Answer::Close {}).unwrap(), None);
        for _ in 0..2_000 {
            waiting.waited(1_000).unwrap();
            if waiting.trade_due() == Some((2, false)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        view.graft(&waiting).unwrap();
        view.show(view.t + 2);
        // What both changed: the second's own views hold the first's stack already.
        let views = waiting.traded().unwrap().clone();
        assert_eq!(counts(&views[0], own[0]), [5, 5, 6]);
        let (did, lines) = pass((&mut waiting, &mut view), &mut met);
        assert!(matches!(did, Pass::Said), "{did:?}");
        assert!(
            lines[0].ends_with("could show: changed of the viewer's heroes"),
            "{lines:?}"
        );
        assert!(met.is_none() && waiting.trade_due().is_none());
        view.show(view.t + 2);
        assert_eq!(view.replay.settled(view.t), Ok(true));
        afresh(assets, &mut view);
        ally.end_turn(6).unwrap();
        // Purple's own turn: both of Blue's walks again; then Red's attack.
        waited_on(&mut waiting, 2_000);
        view.graft(&waiting).unwrap();
        let shown = walks(&mut view);
        assert_eq!(shown[..3], tiles(1, 4, 7, 5));
        assert_eq!(shown[4..], way[1..]);
        view.show(view.t + 10);
        let drawn = view.replay.at(view.t).unwrap().drawn;
        assert!(!drawn.waiting && !drawn.replaying);
        view.end_turn(&mut waiting);
        in_turn(&mut red, RED);
        let theirs = hero(&red, RED).0;
        let mut enemy = online_view(&mut red, (map, &rules), (RED, 0), &mut a);
        let path = [row(5, 7, 9), row_up(8, 8, 5)].concat();
        assert_eq!(enemy.walk(1, theirs, path).unwrap(), None);
        attacked(&mut waiting, &mut view);
        assert!(aside(&mut view).len() >= 3);
        battle((&mut waiting, &mut view), (&mut enemy, None), true);
        afresh(assets, &mut view);
    });
}

/// The tiles of the column `x` from the row `from` up to `to`.
fn row_up(x: u16, from: u16, to: u16) -> Vec<WirePos> {
    let rows = (to..=from).rev();
    rows.map(|y| WirePos { x, y, level: 0 }).collect()
}

#[test]
fn the_walk_that_ends_the_viewer_s_game_shows_then_its_box() {
    // Purple dismisses its only hero, its town without a garrison: Red's hero walks in, and Purple is
    // out of the game. The walk first, then the box, then the view left.
    crate::script::tests::with_assets(|assets| {
        let heroes = format!(
            "{{ at = [7, 11], {STRONG} }}, {{ at = [30, 30], owner = 1 }}, \
             {{ at = [14, 14], owner = 2 }}"
        );
        let towns = "towns = [{ at = [25, 20], faction = 0, owner = 0, buildings = \"fort\" }, \
             { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }, \
             { at = [12, 10], faction = 0, owner = 2, buildings = \"fort\" }]\n";
        let file = map("met-end", &heroes, towns);
        let (mut red, [blue, purple], _host) = uploaded_three("met-end", &file.0);
        let (mut blue, mut purple) = (blue.seated(), purple.seated());
        seen(&mut purple, PURPLE);
        let theirs = hero(&purple, PURPLE).0;
        let manage = Manage::Dismiss { hero: theirs };
        let plays = |seat: &mut Online, player, command| {
            in_turn(seat, player);
            assert_eq!(seat.play(player, command).unwrap(), None);
        };
        plays(&mut red, RED, GameCommand::EndTurn {});
        plays(&mut blue, BLUE, GameCommand::EndTurn {});
        plays(&mut purple, PURPLE, GameCommand::Manage { manage });
        let rules = host_rules();
        let map: &Path = Path::new("game 1");
        let (mut a, mut c) = (Kept::default(), super::end::kept(&purple));
        let mut waiting = online_view(&mut purple, (map, &rules), (PURPLE, 2), &mut c);
        let mut view = View::new(assets, &waiting);
        view.show(200);
        view.end_turn(&mut waiting);
        in_turn(&mut red, RED);
        let ours = hero(&red, RED).0;
        let mut enemy = online_view(&mut red, (map, &rules), (RED, 0), &mut a);
        let gate = WirePos {
            x: 10,
            y: 10,
            level: 0,
        };
        let path = [row(7, 10, 11), vec![gate]].concat();
        assert_eq!(enemy.walk(1, ours, path).unwrap(), None);
        for _ in 0..2_000 {
            waiting.waited(1_000).unwrap();
            if waiting.leaving().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        view.graft(&waiting).unwrap();
        let (mut ending, mut lines) = (Ending::default(), Vec::new());
        let mut ends =
            |view: &mut View<'_>, waiting: &mut Viewed<'_, Remote>, ending: &mut Ending| {
                let of = (&mut view.painter, &mut view.replay, &mut view.start);
                leaving::pass(waiting, of, (view.t + 1, view.t), ending, &mut lines).unwrap()
            };
        assert_eq!(
            ends(&mut view, &mut waiting, &mut ending),
            leaving::Pass::Said
        );
        let shown = aside(&mut view);
        assert_eq!(shown[..3], tiles(0, 7, 10, 11));
        view.show(view.t + 2);
        let drawn = view.replay.at(view.t).unwrap().drawn;
        assert!(drawn.message.is_some() && !drawn.aside);
        assert_eq!(
            ends(&mut view, &mut waiting, &mut ending),
            leaving::Pass::Ends
        );
        // Its OK, then the view is left.
        view.replay.give(view.t + 1, Action::BoxKey(Key::Ok));
        view.replay.give(view.t + 2, Action::BoxKeyUp(Key::Ok));
        view.show(view.t + 50);
        assert_eq!(
            ends(&mut view, &mut waiting, &mut ending),
            leaving::Pass::Left(Leaving::Eliminated)
        );
        afresh(assets, &mut view);
    });
}
