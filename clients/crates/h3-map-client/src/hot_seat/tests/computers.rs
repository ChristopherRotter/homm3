//! The computers hosted in a game of this machine (E24 L2, `docs/epics/E24-design-last.md` §9.20 to
//! §9.23): their turns played by the engine's computer player, on a thread as in the call; the game
//! had back in the middle of one; what a save keeps; their attacks on the humans of a hot seat.

use h3_map_view::turn::Attacked;
use h3_sim::adventure::replay::Replay;

use super::*;
use crate::computers::{By, Computers, Variant};
use crate::play::tests::{CASTLE, attack};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// Red's hero and town, Blue's hero and two towns far off: Blue's turns have work and no battle.
const APART: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [5, 5] }, { at = [31, 12], owner = 1 }]\n\
    towns = [{ at = [5, 9], faction = 0, owner = 0, buildings = \"castle\" }, \
    { at = [31, 14], faction = 0, owner = 1, buildings = \"fort\" }, \
    { at = [31, 30], faction = 0, owner = 1, buildings = \"fort\" }]\n\
    view = [0, 0, 0]\n";

/// The game of the map `file` with `humans`, the others the computer player's in `variant`.
fn game(file: &MapFile, humans: &[u8], variant: Variant, rules: &GameRuleset) -> Game {
    let mut game = begin(&file.0, Some(humans), (4, UNLIMITED), rules).unwrap();
    game.computers = Computers::of(variant);
    game
}

/// `days` End Turns of Red's in `game`, its computers on threads where `threaded` (Red's loop asking
/// as the window's does), the game had back after each `pause`th message where given; its replay.
fn days(game: &Game, rules: &GameRuleset, days: u32, threaded: bool, pauses: bool) -> Replay {
    std::thread::scope(|scope| {
        let threads: Threads<'_> = Box::new(move |job| {
            scope.spawn(job);
        });
        let mut hot = HotSeat::start_on(game, rules, (threaded.then_some(threads), None)).unwrap();
        let mut away = false;
        for _ in 0..days {
            hot.end_turn().unwrap();
            while hot.turn().is_none() {
                away |= hot.host.away();
                assert!(hot.computer_acts());
                if pauses {
                    hot.here().unwrap();
                    assert!(!hot.host.away());
                }
                hot.listen().unwrap();
                std::thread::yield_now();
            }
        }
        // Where the call plays them they are over at its return.
        assert_eq!(away, threaded);
        hot.here().unwrap();
        hot.replay(game).unwrap()
    })
}

#[test]
fn the_computers_play_their_turns_the_same_on_a_thread_and_in_the_call() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("computers-apart", APART, &[CASTLE]);
    let mut replays = Vec::new();
    for variant in [Variant::Fair, Variant::Faithful] {
        let game = game(&file, &[0], variant, &rules);
        let called = days(&game, &rules, 4, false, false);
        let blues = (called.commands.iter())
            .filter(|(actor, _)| *actor == h3_game::Actor::Player(BLUE))
            .count();
        assert!(blues > 4, "more than its End Turns: {blues}");
        assert_eq!(called.final_day, 5);
        for pauses in [false, true] {
            let threaded = days(&game, &rules, 4, true, pauses);
            assert_eq!(threaded.commands, called.commands, "{variant:?} {pauses}");
            assert_eq!(threaded.final_hash, called.final_hash);
        }
        replays.push(called);
    }
    // With nobody each turn is its End Turn alone.
    let mut idle = game(&file, &[0], Variant::Fair, &rules);
    idle.computers = Computers::nobody();
    let idle = days(&idle, &rules, 4, false, false);
    assert_eq!(idle.commands.len(), 8);
    assert!(idle.final_hash != replays[0].final_hash);
}

/// `game` begun with Quick Combat on, its computers on `threads`, until Blue's first turn; its replay.
fn first<'r>(game: &Game, rules: &'r GameRuleset, threads: Option<Threads<'r>>) -> Replay {
    let mut hot = HotSeat::start_on(game, rules, (threads, Some(true))).unwrap();
    while hot.turn().is_none() {
        hot.listen().unwrap();
        std::thread::yield_now();
    }
    assert_eq!(hot.turn(), Some(BLUE));
    // Nothing is left to send as play begins.
    assert_eq!(hot.quick_combat(true), Ok((0, None)));
    hot.here().unwrap();
    hot.replay(game).unwrap()
}

#[test]
fn quick_combat_at_the_start_comes_before_a_computer_that_plays_first() {
    // The review's R-l2-1: Red's computer plays before the humans Blue and Tan (the engine's colour
    // order, GAM-TRN-001). The machine's Quick Combat comes first of all, whenever the computers'
    // thread runs: at once and to its end as it is begun, on its own, or in the call.
    let rules = h3_battle_client::maps::rules().unwrap();
    let map = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [31, 12] }, { at = [5, 5], owner = 1 }, { at = [5, 30], owner = 2 }]\n\
        towns = [{ at = [31, 14], faction = 0, owner = 0, buildings = \"castle\" }, \
        { at = [5, 9], faction = 0, owner = 1, buildings = \"fort\" }, \
        { at = [5, 34], faction = 0, owner = 2, buildings = \"fort\" }]\n\
        view = [0, 0, 0]\n";
    let file = MapFile::with("computers-first", map, &[CASTLE]);
    let game = game(&file, &[1, 2], Variant::Fair, &rules);
    let called = first(&game, &rules, None);
    let on = h3_game::GameCommand::QuickCombat { on: true };
    for (n, player) in [BLUE, PlayerId::new(2)].into_iter().enumerate() {
        let given = (h3_game::Actor::Player(player), on.clone());
        assert_eq!(called.commands[n], given);
    }
    let reds = &called.commands[2..];
    assert!(reds.len() > 1, "Red's computer has work: {reds:?}");
    assert!((reds.iter()).all(|(actor, _)| *actor == h3_game::Actor::Player(RED)));
    let at_once = first(&game, &rules, Some(Box::new(|job| job())));
    let threaded = std::thread::scope(|scope| {
        let threads: Threads<'_> = Box::new(move |job| {
            scope.spawn(job);
        });
        first(&game, &rules, Some(threads))
    });
    for replay in [at_once, threaded] {
        assert_eq!(replay.commands, called.commands);
        assert_eq!(replay.final_hash, called.final_hash);
    }
}

#[test]
fn a_game_saved_in_a_human_s_turn_goes_on_as_it_would_have() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("computers-saved", APART, &[CASTLE]);
    let game = game(&file, &[0], Variant::Fair, &rules);
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    for _ in 0..3 {
        hot.end_turn().unwrap();
    }
    let saved = hot.saved(&game).unwrap();
    assert_eq!(saved.computers.by, By::Computer(Variant::Fair));
    assert_eq!(saved.computers.memories.len(), 1);
    assert_eq!(saved.computers.memories[0].0, 1);
    let mut loaded = HotSeat::start(&saved, &rules).unwrap();
    assert_eq!(loaded.saved(&saved).unwrap(), saved);
    // A memory that does not read begins afresh: the game loads all the same.
    let mut odd = saved.clone();
    odd.computers.memories = vec![(1, vec![9, 9]), (7, Vec::new())];
    assert_eq!(HotSeat::start(&odd, &rules).unwrap().turn(), Some(RED));
    for _ in 0..3 {
        assert_eq!(hot.end_turn().unwrap(), Some(RED));
        assert_eq!(loaded.end_turn().unwrap(), Some(RED));
    }
    let (whole, again) = (hot.replay(&game).unwrap(), loaded.replay(&saved).unwrap());
    assert_eq!(whole.commands, again.commands);
    assert_eq!(whole.final_hash, again.final_hash);
}

#[test]
fn a_query_asked_while_the_computers_think_is_answered_after_them() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("computers-asked", APART, &[CASTLE]);
    let game = game(&file, &[0], Variant::Fair, &rules);
    std::thread::scope(|scope| {
        let threads: Threads<'_> = Box::new(move |job| {
            scope.spawn(job);
        });
        let mut hot = HotSeat::start_on(&game, &rules, (Some(threads), None)).unwrap();
        let (ours, _) = hero(&hot, RED);
        let moves = GameQuery::Moves { hero: ours };
        let before = hot.ask(RED, moves.clone()).unwrap();
        assert!(matches!(before, Some(Some(_))));
        hot.end_turn().unwrap();
        assert!(hot.host.away() && hot.deadline().is_none());
        assert!(hot.saved(&game).is_err() && hot.replay(&game).is_err());
        assert!(hot.drawn(&game).is_empty());
        let mut answer = hot.host.send(RED, moves.clone()).unwrap();
        assert_eq!(answer, None);
        while hot.host.away() {
            hot.listen().unwrap();
        }
        for (asked, told) in hot.host.answers() {
            assert_eq!(asked, moves);
            answer = Some(told);
        }
        assert!(matches!(answer, Some(Some(_))));
        // Play leaves in the middle of a turn: the thread ends with the scope.
        hot.end_turn().unwrap();
        assert!(hot.host.away());
    });
}

#[test]
fn a_computer_s_attack_waits_for_the_human_it_attacks() {
    // Blue's five Angels three tiles from Red's two stacks of sixty Pikemen: the battle is Red's to fight on
    // Blue's turn, on a thread as in the call; fought out, Blue's turn goes on to Red's next.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with(
        "computers-attack",
        &attack("[[0, 60], [0, 60]]", "[[12, 5]]"),
        &[CASTLE],
    );
    let game = game(&file, &[0], Variant::Fair, &rules);
    let mut hashes = Vec::new();
    for threaded in [false, true] {
        std::thread::scope(|scope| {
            let threads: Threads<'_> = Box::new(move |job| {
                scope.spawn(job);
            });
            let threads = threaded.then_some(threads);
            let mut hot = HotSeat::start_on(&game, &rules, (threads, None)).unwrap();
            assert_eq!(hot.end_turn().unwrap(), None);
            // (Its frames come before the game is back from the thread.)
            while hot.fighting().is_none() || hot.host.away() {
                hot.listen().unwrap();
            }
            assert_eq!(hot.fighters(), [None, Some(RED)]);
            assert!(hot.computer_acts() && !hot.host.away());
            assert_eq!(hot.waiting(None), Some(RED));
            assert_eq!(hot.fought_out().unwrap(), 1);
            while hot.turn().is_none() {
                hot.listen().unwrap();
            }
            assert_eq!(hot.turn(), Some(RED));
            assert_eq!(hot.seat(RED).unwrap().view.as_ref().unwrap().day, 2);
            hot.here().unwrap();
            hashes.push(hot.replay(&game).unwrap().final_hash);
        });
    }
    assert_eq!(hashes[0], hashes[1]);
}

/// The battles a view of `player` reads in its record from its start: the number it gives each, its
/// winner and whether a hero left with it.
fn defended(hot: &HotSeat<'_>, player: PlayerId, rules: &GameRuleset) -> Vec<(u32, Option<i32>)> {
    let (record, live) = hot.since(player, None).unwrap();
    let loaded = engine::live(record, rules, live).unwrap();
    let told = h3_map_view::art::told::ToldArt::of(&loaded.first().unwrap().adventure).unwrap();
    let played = engine::played(&loaded, engine::Art::Told(&told), rules, &[]).unwrap();
    let battles = played.defended.iter();
    battles.map(|d| (d.started, d.winner)).collect()
}

#[test]
fn a_hot_seat_s_other_humans_see_where_a_computer_attacks_one_of_them() {
    // Red, Blue and Tan: Tan's hero (the computer's) attacks Blue's after Blue's End Turn. Red's
    // record, which the engine tells nothing of the battle, holds its place for a view of Red's;
    // Blue's own its number.
    let map = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [30, 30] }, { at = [5, 5], owner = 1, class = 2, map_army = [[0, 60], [0, 60]] }, \
        { at = [8, 5], owner = 2, map_army = [[12, 5]] }]\n\
        towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }, \
        { at = [12, 20], faction = 0, owner = 2, buildings = \"fort\" }]\n\
        view = [0, 0, 0]\n";
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("computers-other", map, &[CASTLE]);
    let game = game(&file, &[0, 1], Variant::Fair, &rules);
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    assert_eq!(hot.end_turn().unwrap(), Some(BLUE));
    hot.end_turn().unwrap();
    assert_eq!(hot.fighting(), Some(BLUE));
    let (seen, own) = (defended(&hot, RED, &rules), defended(&hot, BLUE, &rules));
    let (&[(at, None)], &[(n, None)]) = (&seen[..], &own[..]) else {
        panic!("{seen:?} {own:?}");
    };
    assert_eq!(hot.fought_as(RED, at), (BLUE, n));
    assert_eq!(hot.fought_as(BLUE, n), (BLUE, n));
    assert_eq!(hot.attacked(RED, at), Some((BLUE, Attacked::Hero)));
    // No attack of that number: the viewer's own battle.
    assert_eq!(hot.fought_as(RED, at + 1_000), (RED, at + 1_000));
    assert_eq!(hot.attacked(RED, at + 1_000), None);
    assert_eq!(hot.battle_at(BLUE, n).unwrap().humans(), [false, true]);
    assert_eq!(hot.fought_out().unwrap(), 1);
    assert_eq!(hot.turn(), Some(RED));
    // Its end where it came.
    assert_eq!(defended(&hot, RED, &rules), [(at, Some(0))]);
    assert_eq!(defended(&hot, BLUE, &rules), [(n, Some(0))]);
    // The record kept is the session's own, without it.
    let record = hot.record(RED).unwrap();
    assert!(!record.contains("BattleStarted"));
}

#[test]
fn what_a_computer_attacks_is_named_as_the_original_s_box() {
    // `adventure_battle` 0x4AE1C5 to 0x4AE1ED: the town whoever defends it, but a visitor before a
    // garrison's hero (fought without the town), a hero, else a garrison.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("computers-named", APART, &[CASTLE]);
    let game = game(&file, &[0], Variant::Fair, &rules);
    let hot = HotSeat::start(&game, &rules).unwrap();
    let mut view = hot.seat(RED).unwrap().view.clone().unwrap();
    let town = view.towns.iter().find(|t| t.owner == Some(0)).unwrap();
    let (id, anchor) = (town.town, town.anchor);
    let door = WirePos {
        x: anchor.x - 2,
        ..anchor
    };
    let visitor = view.adventure.heroes[0].clone();
    let named = |view: &GameObservation, hero, tile| attacked(view, &([Some(9), hero], tile));
    assert_eq!(named(&view, None, door), Attacked::Town);
    assert_eq!(named(&view, Some(visitor.id), door), Attacked::Town);
    assert_eq!(named(&view, Some(visitor.id), anchor), Attacked::Hero);
    assert_eq!(named(&view, None, anchor), Attacked::Garrison);
    let own = visitor.own.clone().unwrap();
    let behind = h3_protocol::wire::game::GarrisonHero {
        town: id,
        id: visitor.id + 1,
        own,
    };
    view.adventure.garrison_heroes.push(behind);
    assert_eq!(named(&view, Some(visitor.id), door), Attacked::Hero);
    assert_eq!(named(&view, Some(visitor.id + 1), door), Attacked::Town);
}

#[test]
fn the_host_tells_that_a_computer_s_hero_goes_into_his_town() {
    // R-l6-1: Blue's hero stands at his town's entrance in Red's sight with nothing to do and goes into
    // the garrison, which Red does not see: told as a hero leaving the map (`HeroRemoved`), with the
    // host's word that the command moved him at a town.
    let rules = h3_battle_client::maps::rules().unwrap();
    let map = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [25, 15], class = 2, map_army = [[12, 60]] }, \
        { at = [29, 14], owner = 1, map_army = [[0, 1]] }]\n\
        towns = [{ at = [5, 9], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 14], faction = 0, owner = 1, buildings = \"fort\" }]\n\
        view = [0, 0, 0]\n";
    let file = MapFile::with("computers-garrison", map, &[CASTLE]);
    let game = game(&file, &[0], Variant::Fair, &rules);
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    for _ in 0..3 {
        hot.end_turn().unwrap();
    }
    let (record, live) = hot.since(RED, None).unwrap();
    let mut left = 0;
    for message in &record.messages {
        let ServerMessage::GameEvents { n, events } = message else {
            continue;
        };
        let removed = events.iter().any(|event| {
            matches!(
                event,
                GameEvent::Adventure {
                    event: AdventureEvent::HeroRemoved { .. }
                }
            )
        });
        let turn = live.turns.iter().find(|turn| turn.n == *n);
        left += u32::from(removed);
        assert!(!removed || turn.is_some_and(|turn| turn.garrison), "{n}");
    }
    assert!(left > 0, "Blue's hero never went in");
}
