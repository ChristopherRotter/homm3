//! An attack on a server's waiting view (E24 M8, design-m8 §8.69), over the loopback and drawn by the
//! view's painter: the attacker's walk as it happens, the battle, all of it again at the viewer's own
//! turn; by a human, two of them, the server's computer; twice in a turn; a siege; the connection lost
//! while the walk shows.

use std::path::Path;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_map_view::clock::Linked;
use h3_map_view::live::Selected;
use h3_map_view::timeline::{Action, Loop, Rules};
use h3_protocol::session::game::{Allowance, Clock};
use h3_protocol::wire::game::{Answer, Decision, Pos as WirePos, SkillOffer};

use super::graft::{View, row};
use super::loser::{Leaves, fought, in_turn};
use super::missed::{aside, shown_again};
use super::{CASTLE, MapFile, links, online_view, waited_on};
use crate::hot_seat::tests::{hero, strike};
use crate::paint::{self, Assets};
use crate::play::{Kept, Viewed};
use crate::remote::tests::{
    rules as host_rules, uploaded_alone, uploaded_clocked, uploaded_pair, uploaded_three,
};
use crate::remote::{Online, Remote};
use crate::window::Session;

pub(super) const RED: PlayerId = PlayerId::new(0);
pub(super) const BLUE: PlayerId = PlayerId::new(1);
pub(super) const PURPLE: PlayerId = PlayerId::new(2);

/// Twenty Archangels, who beat anybody here at once, and two stacks who lose to them.
pub(super) const STRONG: &str = "map_army = [[13, 20]]";
pub(super) const WEAK: &str = "map_army = [[0, 5], [0, 5]]";

/// Each player's town far off, a third's for `three`.
pub(super) fn towns(three: bool) -> &'static str {
    if three {
        "towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
         { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }, \
         { at = [31, 24], faction = 0, owner = 2, buildings = \"fort\" }]\n"
    } else {
        "towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
         { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n"
    }
}

/// The map file `name` of `heroes` on grass.
fn map(name: &str, heroes: &str, towns: &str) -> MapFile {
    let text =
        format!("size = 36\nterrain = \"grass\"\nheroes = [{heroes}]\n{towns}view = [0, 0, 0]\n");
    MapFile::with(name, &text, &[CASTLE])
}

/// The tiles `view` shows walked again, with their player's crest, from now on to the viewer's own
/// turn.
pub(super) fn walks(view: &mut View<'_>) -> Vec<(u32, (u8, u8))> {
    let shown = shown_again(view);
    assert!(shown.iter().all(|w| w.centred));
    shown.iter().map(|w| (w.crest, w.tile)).collect()
}

/// `waiting` read on until a battle against it is open and its view knows, the walks told grafted on.
pub(super) fn attacked(waiting: &mut Viewed<'_, Remote>, view: &mut View<'_>) {
    for _ in 0..2_000 {
        waiting.waited(1_000).unwrap();
        if waiting.hot.fighting() == Some(waiting.player) {
            view.graft(waiting).unwrap();
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("nobody attacks");
}

/// `attacker`'s battle opened at its machine, its first command played: before the other's view opens
/// it.
fn struck(attacker: &mut Viewed<'_, Remote>) -> GameSeat {
    let mut seat = attacker.shown_battle(1).unwrap();
    let mut sent = false;
    for _ in 0..2_000 {
        assert_eq!(attacker.serve(&mut seat).unwrap(), Vec::<String>::new());
        seat.poll(0).unwrap();
        if sent && seat.turn().is_none() {
            return seat;
        }
        if !sent && let Some((legal, _)) = seat.turn() {
            let command = strike(legal);
            seat.send(command).unwrap();
            sent = true;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("the first command is not played");
}

/// The battle `view` hands over from where it stands: fought by both views' seats (`theirs` the
/// attacker's where it opened already) until the defender or the attacker loses, its end laid out as
/// the window lays it, the map back. What is selected on the map as it is handed over.
pub(super) fn battle(
    (waiting, view): (&mut Viewed<'_, Remote>, &mut View<'_>),
    (attacker, theirs): (&mut Viewed<'_, Remote>, Option<GameSeat>),
    defender_loses: bool,
) -> Selected {
    for _ in 0..40 {
        if view.replay.battle_asked().is_some() {
            break;
        }
        view.show(view.t + 10);
    }
    let asked = view.replay.battle_asked().unwrap();
    let selected = view.replay.at(view.t).unwrap().drawn.kingdom.selected;
    let mut theirs = theirs.unwrap_or_else(|| attacker.shown_battle(1).unwrap());
    let mut ours = waiting.shown_battle(1).unwrap();
    let sides = &mut [
        (&mut *attacker as &mut dyn Session, &mut theirs),
        (&mut *waiting, &mut ours),
    ];
    fought(sides, (!defender_loses, Leaves::Fell));
    attacker.returned(2).unwrap();
    while let Some(Decision::LevelUp { .. }) = attacker.decision() {
        let offer = SkillOffer::First;
        let answer = Answer::LevelUp { offer };
        assert_eq!(attacker.answer(3, answer).unwrap(), None);
        attacker.tick(3).unwrap();
    }
    closed((waiting, view), asked);
    selected
}

/// The battle `asked` over for `waiting`: its end given to its view.
fn closed(
    (waiting, view): (&mut Viewed<'_, Remote>, &mut View<'_>),
    asked: h3_map_view::reach::BattleAsked,
) {
    waiting.returned(1_000).unwrap();
    let (record, live) = waiting.record().unwrap();
    let read = (record, waiting.rules(), live);
    let label = "the view".to_owned();
    let end = paint::live_defended(&mut view.painter, read, asked.battle, label);
    let end = end.unwrap().unwrap();
    view.start.add_defended(&end);
    view.replay.add_defended(&end);
    view.start.add_battle(asked.battle, None, None);
    view.replay.add_battle(asked, None, None);
    view.replay.give(asked.at, Action::BattleClosed);
    view.t = asked.at;
}

/// The view run afresh from its start with the host's facts shows the same (the window's check).
pub(super) fn afresh(assets: &Assets<'_>, view: &mut View<'_>) {
    let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
    let mut fresh = Loop::start(rules, &view.start).unwrap();
    let actions = view.replay.actions().clone();
    for t in 1..=view.t {
        let given = actions.get(&t).map_or(&[][..], Vec::as_slice);
        fresh.run(t, given).unwrap();
    }
    assert_eq!(*fresh.drawn(), view.replay.at(view.t).unwrap().drawn);
}

/// `player`'s seat read on until its first view is told.
pub(super) fn seen(seat: &mut Online, player: PlayerId) {
    for _ in 0..500 {
        seat.listen().unwrap();
        if seat.seat(player).is_some_and(|s| s.view.is_some()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("no view of {player:?}");
}

/// The tiles of the row `y` as [`walks`] tells them, walked by the player of `crest`.
pub(super) fn tiles(crest: u32, from: u8, to: u8, y: u8) -> Vec<(u32, (u8, u8))> {
    let row = row(from.into(), to.into(), y.into());
    row.iter()
        .map(|p| (crest, (u8::try_from(p.x).unwrap(), y)))
        .collect()
}

#[test]
fn a_viewer_attacked_twice_sees_every_walk_as_it_happens_and_all_of_it_at_its_turn() {
    // Purple waits. Red's hero walks past in its sight; Blue's comes and attacks one of Purple's heroes:
    // both walks as they are told, then the battle. It walks on and attacks the other: that walk, the
    // second. It walks home and ends its turn: at Purple's turn every walk, from the map as it was, each
    // beaten hero fading out where it fell.
    crate::script::tests::with_assets(|assets| {
        let heroes = format!(
            "{{ at = [5, 9], class = 2, map_army = [[0, 1]] }}, \
             {{ at = [4, 5], owner = 1, {STRONG} }}, \
             {{ at = [8, 5], owner = 2, {WEAK} }}, {{ at = [12, 5], owner = 2, {WEAK} }}"
        );
        let file = map("before-three", &heroes, towns(true));
        let (red, [blue, purple], _host) = uploaded_three("before-three", &file.0);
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
        let mut attacker = online_view(&mut blue, (map, &rules), (BLUE, 1), &mut b);
        assert_eq!(attacker.walk(1, second, row(4, 8, 5)).unwrap(), None);
        attacked(&mut waiting, &mut view);
        let before = [tiles(0, 5, 7, 9), tiles(1, 4, 7, 5)].concat();
        assert!(view.replay.called().is_none());
        assert_eq!(aside(&mut view), before);
        assert_eq!(view.replay.called().unwrap().0, view.t);
        let mut both = (&mut waiting, &mut view);
        let selected = battle((both.0, both.1), (&mut attacker, None), true);
        assert_eq!(selected, Selected::Hero(0));
        afresh(assets, both.1);
        assert_eq!(attacker.walk(4, second, row(7, 12, 5)).unwrap(), None);
        // (The first battle's fade and its loser's leave shown.)
        both.1.show(both.1.t + 2_000);
        attacked(both.0, both.1);
        assert_eq!(aside(both.1), tiles(1, 7, 11, 5));
        battle((both.0, both.1), (&mut attacker, None), true);
        assert_eq!(attacker.walk(5, second, row(11, 9, 5)).unwrap(), None);
        attacker.end_turn(6).unwrap();
        waited_on(both.0, 2_000);
        both.1.show(both.1.t + 2_000);
        both.1.graft(both.0).unwrap();
        both = (both.0, both.1);
        let mut again = both.1.replay.clone();
        let from = both.1.t;
        let whole = [before, tiles(1, 7, 11, 5), tiles(1, 11, 9, 5)].concat();
        assert_eq!(walks(both.1), whole);
        let mut fell: Vec<(usize, usize)> = Vec::new();
        for t in from..both.1.t {
            let drawn = again.at(t).unwrap().drawn;
            if let Some(fading) = drawn.fading {
                let fade = (fading.heroes[0], drawn.left.len());
                if fell.last() != Some(&fade) {
                    fell.push(fade);
                }
            }
        }
        assert!(fell.len() == 2 && fell[0].0 != fell[1].0, "{fell:?}");
        assert_eq!([fell[0].1, fell[1].1], [1, 2]);
        assert!(!both.1.replay.at(both.1.t).unwrap().drawn.waiting);
        afresh(assets, both.1);
    });
}

#[test]
fn a_click_lays_the_attacker_s_walk_and_its_defeat_shows_again() {
    // Blue's hero beaten by Red's, who waited, its walk ended by a click in its middle: at Red's turn the
    // walk whole and the attacker's fade.
    crate::script::tests::with_assets(|assets| {
        let heroes =
            format!("{{ at = [8, 5], class = 2, {STRONG} }}, {{ at = [4, 5], owner = 1, {WEAK} }}");
        let file = map("before-won", &heroes, towns(false));
        let (mut online, blue, _host) = uploaded_pair("before-won", &file.0, None);
        let mut blue = blue.seated();
        let rules = host_rules();
        let map: &Path = Path::new("game 1");
        let (mut a, mut b) = (Kept::default(), Kept::default());
        let mut waiting = online_view(&mut online, (map, &rules), (RED, 0), &mut a);
        assert!(waiting.tick(0).unwrap());
        let mut view = View::new(assets, &waiting);
        view.show(200);
        view.end_turn(&mut waiting);
        in_turn(&mut blue, BLUE);
        let theirs = hero(&blue, BLUE).0;
        let mut attacker = online_view(&mut blue, (map, &rules), (BLUE, 1), &mut b);
        assert_eq!(attacker.walk(1, theirs, row(4, 8, 5)).unwrap(), None);
        attacked(&mut waiting, &mut view);
        view.show(view.t + 150);
        assert!(view.replay.at(view.t).unwrap().drawn.aside);
        view.replay.give(view.t + 1, Action::Click([300, 300]));
        view.show(view.t + 2);
        assert!(!view.replay.at(view.t).unwrap().drawn.aside);
        assert_eq!(view.replay.called().unwrap().0, view.t);
        battle((&mut waiting, &mut view), (&mut attacker, None), false);
        attacker.end_turn(5).unwrap();
        waited_on(&mut waiting, 2_000);
        view.show(view.t + 2_000);
        view.graft(&waiting).unwrap();
        let begins = view.t;
        let mut again = view.replay.clone();
        assert_eq!(walks(&mut view), tiles(1, 4, 7, 5));
        let last = again.at(view.t - 1).unwrap().drawn;
        assert!(last.replaying && last.fading.is_some());
        assert!(again.at(begins + 1).unwrap().drawn.left.is_empty());
        assert!(!view.replay.at(view.t).unwrap().drawn.waiting);
        afresh(assets, &mut view);
    });
}

#[test]
fn a_siege_shows_the_whole_walk_and_selects_the_town_in_a_battle_of_limited_time() {
    // Red's hero comes to Blue's town by three steps and takes it from its garrison. A side has 2 s in a
    // battle, which stand 15 s for its player's screen (design-m8 §8.68): every step shows as it
    // happens, also those after them, Blue's time running; the town's flag at Blue's turn at its place.
    crate::script::tests::with_assets(|assets| {
        let heroes = format!("{{ at = [7, 11], {STRONG} }}, {{ at = [14, 14], owner = 1 }}");
        let towns = "towns = [{ at = [25, 20], faction = 0, owner = 0, buildings = \"fort\" }, \
             { at = [12, 10], faction = 0, owner = 1, buildings = \"fort\", garrison = [[0, 5], [0, 5]] }]\n";
        let file = map("before-siege", &heroes, towns);
        let clock = Clock {
            turn_ms: Some(60_000),
            screen_ms: Some(Clock::BEGIN_MS),
            battle: Some(Allowance {
                base_ms: 2_000,
                increment_ms: 0,
            }),
            ..Clock::UNLIMITED
        };
        let (mut online, blue, host) = uploaded_clocked("before-siege", &file.0, clock);
        host.elapse(1, 0);
        let mut blue = blue.seated();
        seen(&mut blue, BLUE);
        let rules = host_rules();
        let map: &Path = Path::new("game 1");
        let (mut a, mut b) = (Kept::default(), Kept::default());
        let mut waiting = online_view(&mut blue, (map, &rules), (BLUE, 1), &mut b);
        let mut view = View::new(assets, &waiting);
        view.show(200);
        let ours = hero(&online, RED).0;
        let mut attacker = online_view(&mut online, (map, &rules), (RED, 0), &mut a);
        let gate = WirePos {
            x: 10,
            y: 10,
            level: 0,
        };
        let path = [row(7, 10, 11), vec![gate]].concat();
        assert_eq!(attacker.walk(1, ours, path).unwrap(), None);
        attacked(&mut waiting, &mut view);
        // Red's first blow falls while they show; Blue's battle has it, from its start.
        let theirs = struck(&mut attacker);
        // Blue's time stands while its walks show; after 15 s it runs under them.
        let mut time = |running| {
            for _ in 0..1_000 {
                waiting.waited(1_000).unwrap();
                let side = waiting.side_clock(1_000, false).unwrap();
                assert_eq!((side.base, side.left), (2_000, 2_000));
                if side.running == running {
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            panic!("Blue's time runs: not {running}");
        };
        host.elapse(1, 14_999);
        time(false);
        assert!(view.replay.at(view.t + 1).unwrap().drawn.aside);
        host.elapse(1, 15_000);
        time(true);
        view.graft(&waiting).unwrap();
        let shown = aside(&mut view);
        assert_eq!(shown[..3], tiles(0, 7, 10, 11));
        let selected = battle(
            (&mut waiting, &mut view),
            (&mut attacker, Some(theirs)),
            true,
        );
        assert_eq!(selected, Selected::Town(0));
        attacker.end_turn(5).unwrap();
        waited_on(&mut waiting, 2_000);
        view.show(view.t + 2_000);
        view.graft(&waiting).unwrap();
        let taken = |view: &mut View<'_>, t: u32| {
            let owners = view.replay.at(t).unwrap().drawn.owners;
            owners.iter().any(|(_, owner)| *owner == Some(0))
        };
        let begins = view.t + 1;
        assert!(!taken(&mut view, begins));
        assert_eq!(walks(&mut view), shown);
        let t = view.t;
        assert!(taken(&mut view, t) && !view.replay.at(t).unwrap().drawn.waiting);
        afresh(assets, &mut view);
    });
}

#[test]
fn the_server_s_computer_s_walk_shows_over_a_lost_connection() {
    // The server's computer walks to Red's hero and attacks: its steps as they are told, the connection
    // lost and back while they show; the battle fought through the seat; at Red's turn every step, those
    // it took after it too.
    crate::script::tests::with_assets(|assets| {
        let heroes = "{ at = [5, 5], class = 2, map_army = [[0, 50]] }, \
             { at = [8, 5], owner = 1, map_army = [[12, 5]] }";
        let file = map("before-computer", heroes, towns(false));
        let (mut online, host) = uploaded_alone("before-computer", &file.0);
        let rules = host_rules();
        let map: &Path = Path::new("game 1");
        let mut kept = Kept::default();
        let mut waiting = online_view(&mut online, (map, &rules), (RED, 0), &mut kept);
        assert!(waiting.tick(0).unwrap());
        let mut view = View::new(assets, &waiting);
        view.show(200);
        view.end_turn(&mut waiting);
        attacked(&mut waiting, &mut view);
        // (Told as the End Turn asked for it, two milliseconds before the last shown.)
        view.t -= 2;
        assert!(view.replay.at(view.t + 1).unwrap().drawn.aside);
        // The steps told in sight.
        let told = |view: &View<'_>| {
            let walks = view.start.turns.iter().flat_map(|n| &n.walks);
            walks.map(|w| w.steps.len() - w.unseen.len()).sum::<usize>()
        };
        let before = told(&view);
        // The connection cut, the seat re-taken: nothing told twice, the walks go on.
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
        view.graft(&waiting).unwrap();
        assert_eq!(told(&view), before);
        let shown = aside(&mut view);
        assert!(before >= 2 && shown.len() == before, "{shown:?} {before}");
        let asked = (0..40).find_map(|_| {
            view.show(view.t + 10);
            view.replay.battle_asked()
        });
        let mut seat = waiting.shown_battle(2_000).unwrap();
        super::fought_online(&mut waiting, &mut seat, 2_000);
        assert!(seat.over());
        closed((&mut waiting, &mut view), asked.unwrap());
        waited_on(&mut waiting, 4_000);
        view.show(view.t + 2_000);
        view.graft(&waiting).unwrap();
        let whole = told(&view);
        let again = walks(&mut view);
        assert!(whole > before && again.len() == whole, "{whole}");
        assert_eq!(again[..before], shown);
        assert!(!view.replay.at(view.t).unwrap().drawn.waiting);
        afresh(assets, &mut view);
    });
}
