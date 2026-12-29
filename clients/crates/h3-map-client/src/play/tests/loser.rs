//! The beaten hero's leave in every player's view (E24 M8, the second look, design-m8 §8.54): a
//! hero who fell, fled or surrendered dissolves on the map of the machines that fought
//! (`adventure_battle` 0x4AE6B4 the attacker, 0x4AE7E2 the defender: `hero_loss_effect` whatever
//! ended the battle), and is gone at once on another human's (`network_map_message` 0x4821B7).

use std::path::{Path, PathBuf};
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_game::GameRuleset;
use h3_map_view::engine::Played;
use h3_map_view::timeline::{Action, AfterBattle, Found};
use h3_protocol::wire::Command;
use h3_protocol::wire::game::{GameCommand, TownCommand};
use h3_ui::clock::Clock;
use h3_ui::message::Key;

use super::graft::{View, row, waited_for};
use super::{CASTLE, MapFile, begin, online_view, viewed};
use crate::hot_seat::HotSeat;
use crate::hot_seat::tests::{hero, strike};
use crate::paint::{self, Assets};
use crate::play::{Kept, Viewed};
use crate::remote::Online;
use crate::remote::tests::{rules as host_rules, uploaded_pair, uploaded_three};
use crate::window::Session;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// How a side loses its battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Leaves {
    Fell,
    Fled,
    Surrendered,
}

const WAYS: [Leaves; 3] = [Leaves::Fell, Leaves::Fled, Leaves::Surrendered];

/// Red's hero on (5, 5), Blue's on (`from`, 5), each with a town; the side that `loses` with two
/// stacks of five Pikemen, the other with twenty Archangels, a kill short of a level where it `rises`; a
/// third human's hero and town for `three`.
fn map(from: u16, loses: PlayerId, (rises, three): (bool, bool)) -> String {
    let army = |p| match p == loses {
        true => "[[0, 5], [0, 5]]",
        false if rises => "[[13, 20]], experience = 999",
        false => "[[13, 20]]",
    };
    let third = if three {
        ", { at = [7, 8], owner = 2, map_army = [[0, 1]] }"
    } else {
        ""
    };
    let its_town = if three {
        ", { at = [31, 31], faction = 0, owner = 2, buildings = \"fort\" }"
    } else {
        ""
    };
    format!(
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{{ at = [5, 5], class = 2, map_army = {} }}, \
         {{ at = [{from}, 5], owner = 1, map_army = {} }}{third}]\n\
         towns = [{{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }}, \
         {{ at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }}{its_town}]\n\
         view = [0, 0, 0]\n",
        army(RED),
        army(BLUE)
    )
}

/// `online` read on until `player`'s turn runs in it.
pub(super) fn in_turn(online: &mut Online, player: PlayerId) {
    for _ in 0..1_000 {
        online.listen().unwrap();
        if online.turn() == Some(player) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("no turn of {player:?}");
}

/// The command by which the side to act `loses` so, or fights. (The Archangels act first, reach any
/// hex and kill; a side that is to fall defends.)
fn command(legal: &[Command], loses: bool, leaves: Leaves) -> Command {
    match leaves {
        Leaves::Fled if loses => Command::Retreat {},
        Leaves::Surrendered if loses => Command::Surrender {},
        Leaves::Fell if loses => Command::Defend {},
        _ => strike(legal),
    }
}

/// The battle of both `sides`, each a view and its seat, the first the attacker's, fought until one
/// `loses` as it `leaves`.
pub(super) fn fought(
    sides: &mut [(&mut dyn Session, &mut GameSeat); 2],
    (attacker_loses, leaves): (bool, Leaves),
) {
    for _ in 0..4_000 {
        for (k, (view, seat)) in sides.iter_mut().enumerate() {
            assert_eq!(view.serve(seat).unwrap(), Vec::<String>::new());
            seat.poll(0).unwrap();
            if let Some((legal, _)) = seat.turn() {
                let command = command(legal, attacker_loses == (k == 0), leaves);
                seat.send(command).unwrap();
            }
        }
        if sides.iter().all(|(_, seat)| seat.over()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("the battle did not end");
}

/// The view shown on by `ms`: the milliseconds of its frames of a dissolve.
fn dissolved(view: &mut View<'_>, ms: u32) -> Vec<u32> {
    let until = view.t + ms;
    let mut at = Vec::new();
    while let Some(change) = view.replay.after(view.t, until - view.t).unwrap() {
        (view.painter)
            .screen(&change.drawn, change.buttons, change.cursor)
            .unwrap();
        if let Some(dissolve) = &change.drawn.dissolve {
            // The hero stands in what dissolves and not in what it dissolves into.
            assert_eq!(
                (dissolve.before.left.len(), change.drawn.left.len()),
                (0, 1)
            );
            at.push(change.t);
        }
        view.t = change.t;
    }
    view.t = until;
    at
}

/// The steps of a dissolve that a window shows whose every pass takes `ms`, from where the view stands:
/// what the window's loop does of it.
fn late_window(view: &View<'_>, ms: u64) -> usize {
    let mut replay = view.replay.clone();
    let mut clock = Clock::new(0, view.t);
    let mut next = replay.after(view.t, 3_500).unwrap();
    let mut steps = 0;
    for pass in 1..=(3_500 / ms).max(20) {
        let now = pass * ms * 1_000_000;
        let ms = clock.ms(now);
        let Some(due) = next.take_if(|c| c.t <= ms) else {
            continue;
        };
        let mut shown = replay.at(ms).unwrap();
        if let Some(step) = replay.dissolving(due.t, ms).unwrap() {
            if step.t < shown.t {
                clock.seek(now, step.t);
            }
            shown = step;
        }
        steps += usize::from(shown.drawn.dissolve.is_some());
        next = replay.after(shown.t, 3_500).unwrap();
    }
    steps
}

/// What the attacker's machine shows after the battle `battle`: its find's, the loser's leave.
fn after(
    (assets, rules): (&Assets<'_>, &GameRuleset),
    view: &dyn Session,
    battle: u32,
) -> AfterBattle {
    let label = "the attacker's view".to_owned();
    let (record, live) = view.record().unwrap();
    let mut setup = paint::for_live(assets, (record, rules, live), label.clone())
        .unwrap()
        .0;
    let (record, live) = view.record().unwrap();
    let (_, finds): (_, Vec<Found>) = paint::live_walks(
        &mut setup.painter,
        (record, rules, live),
        (setup.start.hover.as_deref(), &[]),
        label,
    )
    .unwrap();
    let mut fights = finds.iter().filter_map(|f| f.fight.as_ref());
    fights.find(|f| f.battle == battle).unwrap().after
}

/// What the attacker's machine shows of the one who loses.
fn left_by(attacker_loses: bool) -> AfterBattle {
    if attacker_loses {
        AfterBattle::Lost
    } else {
        AfterBattle::Beaten
    }
}

#[test]
fn the_loser_dissolves_on_both_fighters_maps_however_it_lost() {
    // The user's find: Red surrendered, and Blue, who waited and won, saw Red's hero gone. Here Red
    // waits and Blue attacks: each side losing in each way; the attacker in the waiting view's sight
    // from its start, come into it since, or beside from the start, no step before its attack; the turn
    // over before the result is closed, the hero who fled or surrendered hired back in it; the winner's
    // level-up first.
    for leaves in WAYS {
        for (loses, from, late, rises) in [
            (BLUE, 8, false, false),
            (BLUE, 8, true, false),
            (BLUE, 14, true, false),
            (RED, 8, false, false),
            (BLUE, 8, false, true),
            (BLUE, 14, false, true),
            (BLUE, 6, false, false),
            (BLUE, 6, true, false),
            (RED, 6, false, false),
        ] {
            loser_dissolves(leaves, loses, (from, late, rises));
        }
    }
}

/// Blue's `hero`, who left its battle alive, hired back in its town's tavern.
fn hired_back(view: &mut dyn Session, hero: u16) {
    let towns = view.view().unwrap().towns;
    let town = towns.iter().find(|t| t.owner == Some(1)).unwrap().town;
    let hires = [0, 1].map(|slot| {
        let command = TownCommand::Hire { town, slot };
        view.manage(3, GameCommand::Town { command }).unwrap()
    });
    let back = view.view().unwrap().heroes.iter().any(|h| h.id == hero);
    assert!(back, "{hires:?}");
}

/// [`the_loser_dissolves_on_both_fighters_maps_however_it_lost`]'s one battle.
fn loser_dissolves(leaves: Leaves, loses: PlayerId, (from, late, rises): (u16, bool, bool)) {
    crate::script::tests::with_assets(|assets| {
        let case = format!("{loses:?} {leaves:?}, from {from}, late {late}, rises {rises}");
        let name = format!(
            "online-loser-{leaves:?}-{}-{from}-{late}-{rises}",
            loses.raw()
        );
        let file = MapFile::with(&name, &map(from, loses, (rises, false)), &[CASTLE]);
        let (mut online, blue, _host) = uploaded_pair(&name, &file.0, None);
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let (mut kept, mut kept_blue) = (Kept::default(), Kept::default());
        let mut waiting = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
        assert!(waiting.tick(0).unwrap());
        let mut view = View::new(assets, &waiting);
        view.show(200);
        view.end_turn(&mut waiting);
        waited_for(&mut waiting, |p| p.others.last().is_some_and(|o| o.open));
        view.graft(&waiting).unwrap();
        in_turn(&mut blue, BLUE);
        let own = hero(&blue, BLUE).0;
        let mut attacker = online_view(&mut blue, (&map, &rules), (BLUE, 1), &mut kept_blue);
        if from > 9 {
            // As far as its hero has explored, into Red's sight, first.
            assert_eq!(attacker.walk(1, own, row(from, 9, 5)).unwrap(), None);
        }
        let path = row(from.min(9), 5, 5);
        assert_eq!(attacker.walk(1, own, path).unwrap(), None);
        waited_for(&mut waiting, |p| !p.defended.is_empty());
        for _ in 0..1_000 {
            waiting.waited(1_000).unwrap();
            if waiting.hot.fighting() == Some(RED) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        view.graft(&waiting).unwrap();
        for _ in 0..200 {
            if view.replay.battle_asked().is_some() {
                break;
            }
            view.show(view.t + 50);
        }
        let asked = view.replay.battle_asked().unwrap();
        let mut theirs = attacker.shown_battle(1).unwrap();
        let mut ours = waiting.shown_battle(1).unwrap();
        let sides = &mut [
            (&mut attacker as &mut dyn Session, &mut theirs),
            (&mut waiting, &mut ours),
        ];
        fought(sides, (loses == BLUE, leaves));
        attacker.returned(2).unwrap();
        let theirs = battle_of(&attacker);
        let shown = after((assets, &rules), &attacker, theirs);
        assert_eq!(shown, left_by(loses == BLUE), "{case}");
        if late {
            if loses == BLUE && leaves != Leaves::Fell {
                hired_back(&mut attacker, own);
            }
            attacker.end_turn(4).unwrap();
        }
        waiting.returned(1_000).unwrap();
        // As the window lays it out.
        let (record, live) = waiting.record().unwrap();
        let read = (record, &rules, live);
        let label = "Red's view".to_owned();
        let end = paint::live_defended(&mut view.painter, read, asked.battle, label);
        let end = end.unwrap().unwrap();
        let winner = i32::from(loses == BLUE);
        assert_eq!((end.winner, end.lost.len()), (winner, 1), "{case}");
        view.start.add_defended(&end);
        view.replay.add_defended(&end);
        view.start.add_battle(asked.battle, None, None);
        view.replay.add_battle(asked, None, None);
        view.replay.give(asked.at, Action::BattleClosed);
        view.t = asked.at;
        // What the session told since comes at the window's next pass, the map still fading in.
        assert!(dissolved(&mut view, 20).is_empty());
        waiting.waited(1_000).unwrap();
        view.graft(&waiting).unwrap();
        let mut from = asked.at + 250;
        if rises {
            // The level-up's box over the map, the loser still on it; its OK, the session's answer.
            assert!(dissolved(&mut view, 1_000).is_empty(), "{case}");
            view.replay.give(view.t + 10, Action::Offer(0));
            view.replay.give(view.t + 20, Action::BoxKey(Key::Ok));
            view.replay.give(view.t + 30, Action::BoxKeyUp(Key::Ok));
            assert!(dissolved(&mut view, 40).is_empty(), "{case}");
            let level = view.replay.level_asked().unwrap();
            let offer = h3_protocol::wire::game::SkillOffer::First;
            let answer = h3_protocol::wire::game::Answer::LevelUp { offer };
            assert_eq!(waiting.answer(2_000, answer).unwrap(), None);
            view.replay.add_level(&level, &[], None);
            from = level.at;
            view.t = from - 1;
        }
        for ms in [15, 300, 900] {
            assert_eq!(late_window(&view, ms), 8, "{case}, passes of {ms} ms");
        }
        let steps = dissolved(&mut view, 3_500);
        assert_eq!(steps.len(), 8, "{case}: {steps:?}");
        assert_eq!(steps[0], from, "{case}");
    });
}

/// The record's number of the last battle `view`'s walks began.
fn battle_of(view: &dyn Session) -> u32 {
    let (record, _) = view.record().unwrap();
    let mut started = record.messages.iter().filter_map(|m| match m {
        h3_protocol::wire::ServerMessage::GameEvents { n, events, .. } => (events.iter())
            .any(|e| matches!(e, h3_protocol::wire::game::GameEvent::BattleStarted { .. }))
            .then_some(*n),
        _ => None,
    });
    started.next_back().unwrap()
}

#[test]
fn the_loser_dissolves_in_a_hot_seat_however_it_lost() {
    // The attacker's map alone is shown, both humans at it.
    let rules = h3_battle_client::maps::rules().unwrap();
    for leaves in WAYS {
        for loses in [RED, BLUE] {
            crate::script::tests::with_assets(|assets| {
                let name = format!("hot-loser-{leaves:?}-{}", loses.raw());
                let file = MapFile::with(&name, &map(6, loses, (false, false)), &[CASTLE]);
                let game = begin(&file.0, None, (4, 10), &rules).unwrap();
                let mut hot = HotSeat::start(&game, &rules).unwrap();
                let ours = hero(&hot, RED).0;
                let mut kept = Kept::default();
                let mut attacker = viewed(&mut hot, (&game, &rules), RED, None, &mut kept);
                assert_eq!(attacker.walk(1, ours, row(5, 6, 5)).unwrap(), None);
                let mut seat = attacker.shown_battle(1).unwrap();
                for _ in 0..4_000 {
                    assert_eq!(attacker.serve(&mut seat).unwrap(), Vec::<String>::new());
                    seat.poll(0).unwrap();
                    if seat.over() {
                        break;
                    }
                    let attacks = seat.acting() == h3_protocol::wire::Seat::Attacker;
                    if let Some((legal, _)) = seat.turn() {
                        let command = command(legal, attacks == (loses == RED), leaves);
                        seat.send(command).unwrap();
                    }
                }
                assert!(seat.over());
                attacker.returned(2).unwrap();
                let shown = after((assets, &rules), &attacker, battle_of(&attacker));
                assert_eq!(shown, left_by(loses == RED), "{loses:?} {leaves:?}");
            });
        }
    }
}

#[test]
fn the_loser_is_gone_at_once_on_a_third_human_s_map() {
    // Purple waits and sees the two: the loser stands while they fight and is gone after it, no
    // frame of a dissolve (`network_map_message` 0x4821B7: `hero_leave_game`, the view drawn).
    for leaves in WAYS {
        for loses in [RED, BLUE] {
            crate::script::tests::with_assets(|assets| {
                third_sees(assets, leaves, loses);
            });
        }
    }
}

/// [`the_loser_is_gone_at_once_on_a_third_human_s_map`]'s one battle.
fn third_sees(assets: &Assets<'_>, leaves: Leaves, loses: PlayerId) {
    let case = format!("{loses:?} {leaves:?}");
    let name = format!("online-third-{leaves:?}-{}", loses.raw());
    let file = MapFile::with(&name, &map(8, loses, (false, true)), &[CASTLE]);
    let (mut online, [blue, purple], _host) = uploaded_three(&name, &file.0);
    let (mut blue, mut purple) = (blue.seated(), purple.seated());
    let rules = host_rules();
    let map: &Path = Path::new("game 1");
    let (mut a, mut b, mut c) = (Kept::default(), Kept::default(), Kept::default());
    let third = PlayerId::new(2);
    for (seat, player) in [(&mut blue, BLUE), (&mut purple, third)] {
        for _ in 0..500 {
            seat.listen().unwrap();
            if seat.seat(player).is_some_and(|s| s.view.is_some()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    let ours = hero(&online, RED).0;
    let mut attacker = online_view(&mut online, (map, &rules), (RED, 0), &mut a);
    let mut defender = online_view(&mut blue, (map, &rules), (BLUE, 1), &mut b);
    let mut waiting: Viewed<'_, _> = online_view(&mut purple, (map, &rules), (third, 2), &mut c);
    let mut view = View::new(assets, &waiting);
    view.show(200);
    let gone = |view: &mut View<'_>| view.replay.at(view.t).unwrap().drawn.left.len();
    assert_eq!(attacker.walk(1, ours, row(5, 8, 5)).unwrap(), None);
    let last = |p: &Played| p.others.last().is_some_and(|o| !o.walks.is_empty());
    waited_for(&mut waiting, last);
    view.graft(&waiting).unwrap();
    view.show(view.t + 3_000);
    assert_eq!(gone(&mut view), 0, "{case}");
    for _ in 0..1_000 {
        defender.waited(1).unwrap();
        if defender.hot.fighting() == Some(BLUE) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut ours = attacker.shown_battle(1).unwrap();
    let mut theirs = defender.shown_battle(1).unwrap();
    let sides = &mut [
        (&mut attacker as &mut dyn Session, &mut ours),
        (&mut defender, &mut theirs),
    ];
    fought(sides, (loses == RED, leaves));
    for _ in 0..1_000 {
        waiting.waited(1_000).unwrap();
        view.graft(&waiting).unwrap();
        while let Some(change) = view.replay.after(view.t, 20).unwrap() {
            assert!(change.drawn.dissolve.is_none(), "{case}");
            view.t = change.t;
        }
        view.t += 20;
        if gone(&mut view) > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(gone(&mut view), 1, "{case}: the loser still stands");
}
