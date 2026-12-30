//! A view that waits through the computers' turns of a game on this machine (E24 L2,
//! `docs/epics/E24-design-last.md` §9.22, §9.23): grafted on as a server's is, a computer's attack
//! on the viewer or on another human of the hot seat fought in it, left at another human's turn.

use h3_battle_client::battle::Remote as _;
use h3_map_view::replay::Replay;
use h3_map_view::timeline::{Action, Rules, Start};
use h3_map_view::turn::Attacked;
use h3_ui::message::Key;

use super::*;
use crate::computers::Variant;
use crate::gain_play::Gains;
use crate::hot_seat::tests::{fight, hero, strike};
use crate::window::Session as _;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// `then` with the game of the map `file` begun for `humans`, its computers fair and on threads.
fn hosted(file: &MapFile, humans: &[u8], then: impl FnOnce(&mut HotSeat<'_>, &Game, &GameRuleset)) {
    let rules = h3_battle_client::maps::rules().unwrap();
    let mut game = begin(&file.0, Some(humans), (4, hot_seat::UNLIMITED), &rules).unwrap();
    game.computers = Computers::of(Variant::Fair);
    std::thread::scope(|scope| {
        let threads: Threads<'_> = Box::new(move |job| {
            scope.spawn(job);
        });
        let mut hot = HotSeat::start_on(&game, &rules, (Some(threads), None)).unwrap();
        then(&mut hot, &game, &rules);
    });
}

/// `viewed` waiting until it answers something else than [`Ended::Waits`] or [`Ended::Grew`], or its
/// session holds a battle: what it answered last, and whether more was told meanwhile.
fn waited(viewed: &mut Viewed<'_, Local<'_>>, now: u64) -> (Ended, bool) {
    let mut grew = false;
    loop {
        match viewed.waited(now).unwrap() {
            Ended::Grew => grew = true,
            Ended::Waits if viewed.hot.fighting().is_none() => std::thread::yield_now(),
            other => return (other, grew),
        }
        if viewed.hot.fighting().is_some() {
            return (Ended::Waits, grew);
        }
    }
}

/// A pass of the battle's `seat` through its view, none of its commands refused.
fn served(viewed: &mut Viewed<'_, Local<'_>>, seat: &mut GameSeat) -> Vec<GameReject> {
    let refused = viewed.serve(seat).unwrap();
    assert!(refused.is_empty(), "{refused:?}");
    Vec::new()
}

/// Red's hero with `red` and Tan's, the computer's, with `tan` three tiles east of it; Blue's far off;
/// each with a town far off.
fn seats(red: &str, tan: &str) -> String {
    format!(
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{{ at = [5, 5], class = 2, map_army = {red} }}, {{ at = [30, 30], owner = 1 }}, \
         {{ at = [8, 5], owner = 2, map_army = {tan} }}]\n\
         towns = [{{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }}, \
         {{ at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }}, \
         {{ at = [12, 20], faction = 0, owner = 2, buildings = \"fort\" }}]\nview = [0, 0, 0]\n"
    )
}

/// [`seats`]' with ten Angels for the computer's hero or, `alone`, [`attack`]'s with thirteen; Red's with
/// fifteen and two parts of the Wizard's Well (138), the computer's the third, the Mystic Orb of Mana
/// (75): it attacks them and loses. (Which attack was tried, 2026-12-29: [`attack`]'s with ten and
/// [`seats`]' with one human stay away; no worn part changes it.)
fn parts(alone: bool) -> String {
    let (map, theirs) = if alone {
        (attack("OWN", "THEIRS"), 13)
    } else {
        (seats("OWN", "THEIRS"), 10)
    };
    map.replace(
        "map_army = OWN",
        "map_army = [[12, 15]], worn = [[9, 73], [10, 74]]",
    )
    .replace(
        "map_army = THEIRS",
        &format!("map_army = [[12, {theirs}]], worn = [[9, 75]]"),
    )
}

/// The number `viewed`'s record gives the first battle in it.
fn began(viewed: &Viewed<'_, Local<'_>>) -> u32 {
    let (record, _) = viewed.record().unwrap();
    let starts = |events: &[GameEvent]| {
        let started = |e: &GameEvent| matches!(e, GameEvent::BattleStarted { .. });
        events.iter().any(started)
    };
    let began = record.messages.iter().find_map(|m| match m {
        ServerMessage::GameEvents { n, events } if starts(events) => Some(*n),
        _ => None,
    });
    began.unwrap()
}

#[test]
fn a_single_game_s_view_waits_through_the_computers_turns() {
    let file = MapFile::with(
        "view-computers",
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [5, 5] }, { at = [31, 12], owner = 1 }]\n\
         towns = [{ at = [5, 9], faction = 0, owner = 0, buildings = \"castle\" }, \
         { at = [31, 14], faction = 0, owner = 1, buildings = \"fort\" }]\nview = [0, 0, 0]\n",
        &[CASTLE],
    );
    hosted(&file, &[0], |hot, game, rules| {
        let mut kept = Kept::default();
        let mut viewed = viewed(hot, (game, rules), RED, None, &mut kept);
        for day in 1..4 {
            assert_eq!(viewed.end_turn(day * 100).unwrap(), Ended::Waits);
            assert!(viewed.waits() && viewed.tick(day * 100).unwrap());
            // The game's clock stands meanwhile: no computer's turn is cut.
            assert!(viewed.kept.since.is_some());
            assert_eq!(waited(&mut viewed, day * 100).0, Ended::Again);
            assert!(!viewed.waits());
        }
        // Save and the system options have the game back first.
        assert_eq!(viewed.end_turn(1_000).unwrap(), Ended::Waits);
        assert!(viewed.save(1_000).is_err(), "no dialogs are lent");
        assert!(!viewed.hot.host().away());
        assert_eq!(waited(&mut viewed, 1_000).0, Ended::Again);
        let view = viewed.view().unwrap();
        assert_eq!(view.day, 5);
    });
}

#[test]
fn a_computer_s_attack_on_the_viewer_is_fought_in_its_view_which_waits_on() {
    // Blue's five Angels against Red's two stacks of sixty Pikemen, Red the game's one human: no box (the
    // original's, `covered_view_new_week` 0x4CA843), Red's side played by hand, the view waiting on
    // to Red's next turn.
    let file = MapFile::with(
        "view-attacked",
        &attack("[[0, 60], [0, 60]]", "[[12, 5]]"),
        &[CASTLE],
    );
    hosted(&file, &[0], |hot, game, rules| {
        let mut kept = Kept::default();
        let mut viewed = viewed(hot, (game, rules), RED, None, &mut kept);
        assert_eq!(viewed.end_turn(100).unwrap(), Ended::Waits);
        let (ended, grew) = waited(&mut viewed, 100);
        assert_eq!((ended, grew), (Ended::Waits, true));
        let began = viewed.hot.began(RED).unwrap();
        assert_eq!(viewed.attacked(began), None);
        assert_eq!(window::viewing(&viewed, began), None);
        let mut seat = viewed.battle(200, began).unwrap();
        assert_eq!(seat.humans(), [false, true]);
        fight(&mut seat, |s| served(&mut viewed, s), strike);
        assert!(!viewed.fight_over() || seat.over());
        // The computer's turn goes on after it: nothing is the viewer's to do.
        assert!(viewed.returned(300).unwrap() || viewed.waits());
        assert_eq!(viewed.held_level(), None);
        assert_eq!(waited(&mut viewed, 300).0, Ended::Again);
    });
}

#[test]
fn a_hot_seat_s_view_shows_the_computers_after_it_and_is_left_at_the_next_human_s_turn() {
    // Red, Blue and Tan, the computer's, who plays after Blue: Red's End Turn passes to Blue at once,
    // Blue's view waits through Tan's turn, whose hero attacks Red's; Red fights in Blue's view.
    let file = MapFile::with(
        "view-seats",
        &seats("[[0, 60], [0, 60]]", "[[12, 5]]"),
        &[CASTLE],
    );
    hosted(&file, &[0, 1], |hot, game, rules| {
        let seated = Seated {
            names: vec![(0, Some("Ann".into())), (1, None)],
            timed: false,
            computers: false,
            framed: None,
        };
        let mut kept = Kept::default();
        let mut reds = viewed(hot, (game, rules), RED, None, &mut kept);
        reds.seated = Some(seated.clone());
        assert_eq!(reds.end_turn(100).unwrap(), Ended::Left);
        let mut blues = viewed(hot, (game, rules), BLUE, None, &mut kept);
        blues.seated = Some(seated);
        assert_eq!(blues.end_turn(200).unwrap(), Ended::Waits);
        assert_eq!(waited(&mut blues, 200).0, Ended::Waits);
        assert_eq!(blues.hot.fighting(), Some(RED));
        // The box names Ann and her hero; the battle is Red's, by Blue's record's number.
        let began = began(&blues);
        let attack = blues.attacked(began).unwrap();
        assert_eq!(
            (attack.colour, attack.name.as_deref(), attack.kind),
            (0, Some("Ann"), Attacked::Hero)
        );
        // It shows in the highest human's colours, whoever fights it (R-l2-4); no other battle does.
        assert_eq!(window::viewing(&blues, began), Some(1));
        assert_eq!(window::viewing(&blues, began + 1), None);
        assert!(blues.opening(began).is_some());
        let mut seat = blues.battle(300, began).unwrap();
        fight(&mut seat, |s| served(&mut blues, s), strike);
        assert!(blues.fight_over());
        blues.returned(400).unwrap();
        assert!(blues.waits());
        assert_eq!(waited(&mut blues, 400).0, Ended::Passed);
        // Asked again until the view showed it all.
        assert_eq!(blues.waited(400).unwrap(), Ended::Passed);
        blues.leave();
        assert!(blues.left.is_some());
        assert_eq!(hot.turn(), Some(RED));
        // Red's own next view reads its battle's end too.
        let reds = viewed(hot, (game, rules), RED, None, &mut kept);
        assert_eq!(reds.attacked(began), None, "a game of one human");
    });
}

/// `viewed`'s hero walked along the tiles `path` as the window walks him (L7): each step taken as it is
/// asked for.
fn strides(viewed: &mut Viewed<'_, Local<'_>>, path: &[(u16, u16)]) {
    let (ours, at) = hero(viewed.hot, viewed.player);
    let path = path.iter().map(|&(x, y)| WirePos { x, y, ..at }).collect();
    assert_eq!(viewed.walk_off(50, (ours, path), 150).unwrap(), None);
    let mut read = viewed.last_told();
    while matches!(viewed.stride(read, Some(false)).unwrap(), Strode::On(_)) {
        read = viewed.last_told();
    }
}

/// The number of the last of `viewed`'s messages that tells of Tan's turn's start.
fn tans_turn(viewed: &Viewed<'_, Local<'_>>) -> u32 {
    let (record, _) = viewed.record().unwrap();
    let begins = |events: &[GameEvent]| events.contains(&GameEvent::TurnStarted { player: 2 });
    let began = record.messages.iter().rev().find_map(|m| match m {
        ServerMessage::GameEvents { n, events } if begins(events) => Some(*n),
        _ => None,
    });
    began.unwrap()
}

#[test]
fn a_computer_s_attack_on_another_human_is_handed_over_whoever_walked_before_it() {
    // R-join-1: a step of a walk that the other human does not see is told him by no message, so the
    // two records no longer count alike. Red's walk and back, then Blue's, each out of the other's sight:
    // Tan's attack on Red still comes into Blue's view in Tan's turn, under Quick Combat too, and
    // nothing of it is left held.
    let file = MapFile::with(
        "view-walked",
        &seats("[[0, 60], [0, 60]]", "[[12, 5]]"),
        &[CASTLE],
    );
    let reds_way: [&[(u16, u16)]; 2] = [&[(5, 6), (5, 7), (5, 8)], &[(5, 7), (5, 6), (5, 5)]];
    let blues_way: [&[(u16, u16)]; 2] = [&[(30, 31), (30, 32)], &[(30, 31), (30, 30)]];
    for (walks, hidden) in [
        ([true, false], false),
        ([false, true], false),
        ([true, true], true),
    ] {
        hosted(&file, &[0, 1], |hot, game, rules| {
            if hidden {
                hot.quick_combat(true).unwrap();
            }
            let mut kept = Kept::default();
            let mut reds = viewed(hot, (game, rules), RED, None, &mut kept);
            for way in reds_way.iter().filter(|_| walks[0]) {
                strides(&mut reds, way);
            }
            reds.end_turn(100).unwrap();
            let mut blues = viewed(hot, (game, rules), BLUE, None, &mut kept);
            // (A hot seat's names: an attack's box is one's alone.)
            blues.seated = Some(Seated {
                names: vec![(0, None), (1, None)],
                timed: false,
                computers: false,
                framed: None,
            });
            for way in blues_way.iter().filter(|_| walks[1]) {
                strides(&mut blues, way);
            }
            assert_eq!(blues.end_turn(200).unwrap(), Ended::Waits);
            assert_eq!(waited(&mut blues, 200).0, Ended::Waits);
            assert_eq!(blues.hot.fighting(), Some(RED), "{walks:?}");
            let began = began(&blues);
            assert!(began > tans_turn(&blues), "{walks:?}: in Tan's turn");
            assert_eq!(blues.attacked(began).map(|a| a.colour), Some(0));
            assert_eq!(blues.hot.fought_as(BLUE, began).0, RED);
            if hidden {
                for _ in 0..10_000 {
                    if blues.fight_over() {
                        break;
                    }
                    if blues.hidden_question().is_some() {
                        blues.answer_hidden(false).unwrap();
                    }
                    blues.waited(300).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(1));
                }
            } else {
                let mut seat = blues.battle(300, began).unwrap();
                fight(&mut seat, |s| served(&mut blues, s), strike);
            }
            assert!(blues.fight_over());
            // Its end in the same record, once.
            let (record, _) = blues.record().unwrap();
            let ends = record.messages.iter().filter(|m| {
                let ended = |e: &GameEvent| matches!(e, GameEvent::BattleEnded { .. });
                matches!(m, ServerMessage::GameEvents { events, .. } if events.iter().any(ended))
            });
            assert_eq!(ends.count(), 1);
            blues.returned(400).unwrap();
            assert_eq!(blues.hot.began(RED), None, "nothing held");
            assert_eq!(waited(&mut blues, 400).0, Ended::Passed);
        });
    }
}

#[test]
fn a_hidden_battle_of_two_humans_asks_the_one_whose_side_is_to_act() {
    // R-join-3: Quick Combat on for both, Red attacks Blue's lone Angel, whose retreat test says yes
    // (put in by hand, its turn first): the question is Blue's though Red's turn runs, its text of
    // Blue's record, its answer his; either answer has the battle go on to its end.
    let file = MapFile::with("view-two", &attack("[[0, 200]]", "[[12, 1]]"), &[CASTLE]);
    let rules = h3_battle_client::maps::rules().unwrap();
    for ok in [false, true] {
        let game = begin(&file.0, Some(&[0, 1]), (4, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        hot.host_mut().says_yes(|player| player == BLUE);
        hot.quick_combat(true).unwrap();
        let mut kept = Kept::default();
        let mut reds = viewed(&mut hot, (&game, &rules), RED, None, &mut kept);
        strides(&mut reds, &[(6, 5), (7, 5), (8, 5)]);
        assert!(reds.hot.unseen(RED));
        let began = began(&reds);
        assert!(reds.hidden_question().is_some());
        assert_eq!(reds.hot.hidden_asks(RED), Some(BLUE));
        let (record, n) = reds.asked_in(began).unwrap();
        assert_eq!(record.header.player, 1);
        let battle = crate::hidden::battle_of(&record.header, &record.messages, n).unwrap();
        let own = battle.record.first_snapshot().unwrap();
        assert_eq!(own.viewer, h3_protocol::wire::Side::Defender);
        reds.answer_hidden(ok).unwrap();
        assert!(reds.fight_over() && reds.hidden_question().is_none());
        assert_eq!(reds.hot.hidden_asks(RED), None);
        // (Nobody asked: the viewer's own record.)
        assert_eq!(reds.asked_in(began).unwrap().0.header.player, 0);
        let result = battle_result(&reds);
        let retreat = h3_protocol::wire::Outcome::Retreat {
            side: h3_protocol::wire::Side::Defender,
        };
        assert_eq!(result == retreat, ok, "{result:?}");
        assert!(reds.returned(300).unwrap());
    }
}

/// How the first battle of `viewed`'s record ended.
fn battle_result(viewed: &Viewed<'_, Local<'_>>) -> h3_protocol::wire::Outcome {
    let (record, _) = viewed.record().unwrap();
    let mut events = record.messages.iter().filter_map(|m| match m {
        ServerMessage::GameEvents { events, .. } => Some(events),
        _ => None,
    });
    let ended = events.find_map(|events| {
        events.iter().find_map(|e| match e {
            GameEvent::BattleEnded { result, .. } => Some(*result),
            _ => None,
        })
    });
    ended.unwrap()
}

#[test]
fn another_human_s_level_up_after_a_computer_s_attack_is_asked_in_the_view_shown() {
    // Tan's ten Angels attack Red's fifteen on Blue's view (the computer values a human's army low):
    // Red wins and levels up, its offers Red's to answer there, in Red's colours; then Tan's turn is
    // over and the view is left.
    let map = seats("[[12, 15]]", "[[12, 10]]");
    let file = MapFile::with("view-level", &map, &[CASTLE]);
    hosted(&file, &[0, 1], |hot, game, rules| {
        let mut kept = Kept::default();
        let mut reds = viewed(hot, (game, rules), RED, None, &mut kept);
        reds.end_turn(100).unwrap();
        let mut blues = viewed(hot, (game, rules), BLUE, None, &mut kept);
        assert_eq!(blues.end_turn(200).unwrap(), Ended::Waits);
        assert_eq!(waited(&mut blues, 200).0, Ended::Waits);
        let mut seat = blues.battle(300, began(&blues)).unwrap();
        fight(&mut seat, |s| served(&mut blues, s), strike);
        blues.returned(400).unwrap();
        let mut asked = 0;
        while let Some((_, colour)) = blues.held_level() {
            assert_eq!(colour, 0);
            // The computer waits for it, the battle's end told meanwhile.
            for _ in 0..20 {
                let ended = blues.waited(500).unwrap();
                assert!(matches!(ended, Ended::Waits | Ended::Grew), "{ended:?}");
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            assert!(blues.held_level().is_some());
            // Nothing of the computers' to do until Red answers: the table stays here (R-l2-8: each pass
            // sent it to a thread again).
            while blues.hot.host().away() {
                blues.waited(500).unwrap();
            }
            blues.waited(500).unwrap();
            assert!(!blues.hot.host().away());
            let offer = Answer::LevelUp {
                offer: h3_protocol::wire::game::SkillOffer::First,
            };
            assert_eq!(blues.answer(500, offer).unwrap(), None);
            asked += 1;
        }
        assert!(asked > 0, "Red's hero levels up");
        assert_eq!(waited(&mut blues, 600).0, Ended::Passed);
    });
}

#[test]
fn a_computer_s_attack_under_quick_combat_is_fought_by_the_host() {
    // Red's Quick Combat on: Blue's attack is a hidden battle, both sides the host's, its question (if
    // it asks one) Red's; its end told, the view waits on to Red's next turn.
    let map = attack("[[0, 60], [0, 60]]", "[[12, 5]]");
    let file = MapFile::with("view-hidden", &map, &[CASTLE]);
    hosted(&file, &[0], |hot, game, rules| {
        assert_eq!(hot.quick_combat(true).unwrap(), (1, None));
        let mut kept = Kept::default();
        let mut viewed = viewed(hot, (game, rules), RED, None, &mut kept);
        assert_eq!(viewed.end_turn(100).unwrap(), Ended::Waits);
        assert_eq!(waited(&mut viewed, 100).0, Ended::Waits);
        assert!(viewed.hot.unseen(RED));
        for _ in 0..10_000 {
            if viewed.fight_over() {
                break;
            }
            if viewed.hidden_question().is_some() {
                viewed.answer_hidden(false).unwrap();
            }
            viewed.waited(200).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(viewed.fight_over());
        viewed.returned(300).unwrap();
        // (The turn may have come while the battle was read.)
        let turns = viewed.turns();
        if viewed.waits() {
            assert_eq!(waited(&mut viewed, 300).0, Ended::Again);
        }
        assert!(!viewed.waits() && viewed.turns() >= turns);
        assert_eq!(viewed.view().unwrap().day, 2);
    });
}

#[test]
fn a_hidden_attack_on_another_human_is_laid_out_from_that_human_s_record() {
    // E24 L2 (the review's R-l2-2): Quick Combat on, Red and Blue the humans; Tan's Angels attack Red's
    // hero while Blue's view waits. Blue's record has the battle's start and its end alone; the
    // result window's snapshots are in Red's, which the session gives by its own number.
    let map = seats("[[0, 60], [0, 60]]", "[[12, 5]]");
    let file = MapFile::with("view-hidden-other", &map, &[CASTLE]);
    hosted(&file, &[0, 1], |hot, game, rules| {
        assert_eq!(hot.quick_combat(true).unwrap(), (2, None));
        let mut kept = Kept::default();
        let mut reds = viewed(hot, (game, rules), RED, None, &mut kept);
        reds.end_turn(100).unwrap();
        let mut blues = viewed(hot, (game, rules), BLUE, None, &mut kept);
        assert_eq!(blues.end_turn(200).unwrap(), Ended::Waits);
        assert_eq!(waited(&mut blues, 200).0, Ended::Waits);
        assert!(blues.hot.fighting() == Some(RED) && blues.hot.unseen(RED));
        for _ in 0..10_000 {
            if blues.fight_over() {
                break;
            }
            if blues.hidden_question().is_some() {
                blues.answer_hidden(false).unwrap();
            }
            blues.waited(300).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(blues.fight_over());
        let battle = began(&blues);
        // Blue's next turn come before the map reached the attack (E24's soak): Red's battle still, once
        // the map hands it over; nobody's after its return.
        blues.waits = false;
        assert!(!blues.fight_over());
        assert!(blues.hidden_battle(350, battle) && blues.fight_over());
        let (own, _) = blues.record().unwrap();
        assert!(crate::hidden::battle_of(&own.header, &own.messages, battle).is_none());
        let fought = crate::hidden::fought_in(&blues, battle).unwrap().unwrap();
        assert!(fought.record.first_snapshot().is_some());
        assert!(fought.at.ended.is_some());
        blues.returned(400).unwrap();
        assert!(blues.hot.fighting().is_none() && blues.kept.handed.is_none());
    });
}

#[test]
fn an_attack_from_beside_sends_no_view_to_what_it_attacks_on_this_machine() {
    // E24 L2 (the review's R-l2-7): Blue's Angels stand beside Red's hero and attack with no step in
    // sight. A record's battle told so has the view go to the attacked hero, which a network game's
    // machine selects (`network_battle` 0x4ACF06); a game of this machine selects nothing, the view on
    // the attacker, chosen without a step (E24 L6).
    let map = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [5, 5], class = 2, map_army = [[0, 60], [0, 60]] }, \
         { at = [6, 5], owner = 1, map_army = [[12, 5]] }]\n\
         towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
         { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\nview = [0, 0, 0]\n";
    let file = MapFile::with("view-beside", map, &[CASTLE]);
    hosted(&file, &[0], |hot, game, rules| {
        let mut kept = Kept::default();
        let mut viewed = viewed(hot, (game, rules), RED, None, &mut kept);
        assert_eq!(viewed.end_turn(100).unwrap(), Ended::Waits);
        assert_eq!(waited(&mut viewed, 100).0, Ended::Waits);
        let began = viewed.hot.began(RED).unwrap();
        // Laid out as the window lays it (on the installation; skipped without it).
        crate::script::tests::with_assets(|assets| {
            let (record, live) = viewed.record().unwrap();
            let (mut setup, heroes) =
                crate::paint::for_live(assets, (record, rules, live), "Red".into()).unwrap();
            let (record, live) = viewed.record().unwrap();
            let mut turns = crate::paint::live_turns(
                &mut setup.painter,
                (record, rules, live),
                (&heroes, true),
                "Red".into(),
            )
            .unwrap();
            let laid = |turns: &[h3_map_view::timeline::NextTurn]| {
                let walks = turns.iter().flat_map(|n| &n.walks);
                let mut attacks = walks.filter(|w| !w.defends.is_empty());
                let attack = attacks.next().unwrap();
                assert!(attack.steps.is_empty() && !attack.bare());
                attack.defends[0].clone()
            };
            let told = laid(&turns);
            assert_eq!((told.battle, told.at.is_some()), (began, true));
            window::attacks_told(&mut setup.painter, &mut turns, &viewed).unwrap();
            let told = laid(&turns);
            assert_eq!((told.battle, told.at, told.told), (began, None, None));
        });
        let mut seat = viewed.battle(200, began).unwrap();
        fight(&mut seat, |s| served(&mut viewed, s), strike);
        viewed.returned(300).unwrap();
    });
}

#[test]
fn a_combination_agreed_to_in_a_computer_s_turn_is_assembled_as_its_player_s_begins() {
    // E24 L2 (the review's R-l2-6): a computer's hero attacks Red's and loses; its Mystic Orb
    // completes the Wizard's Well, asked of Red whoever's view shows the battle. The engine takes the
    // assembly in Red's own turn alone: played as it begins, in this view or in Red's next one.
    let rejoins = |viewed: &mut Viewed<'_, Local<'_>>, own: u16| {
        let (mut gains, mut lines) = (Gains::default(), Vec::new());
        assert_eq!(viewed.spoils(), [(own, 138)]);
        assert_eq!(viewed.spoils(), []);
        gains.start(own, 138);
        gains.assemble(viewed, (1_000, &mut lines)).unwrap();
        let view = viewed.view().unwrap();
        let details = h3_map_view::gained::details(&view, own).unwrap();
        let worn: Vec<u16> = (details.worn.iter().flatten().map(|a| a.artifact)).collect();
        assert!(worn.contains(&138) && !worn.contains(&75), "{lines:?}");
    };
    for alone in [true, false] {
        let file = MapFile::with("view-spoils", &parts(alone), &[CASTLE]);
        let humans: &[u8] = if alone { &[0] } else { &[0, 1] };
        hosted(&file, humans, |hot, game, rules| {
            let (own, _) = hero(hot, RED);
            let mut kept = Kept::default();
            let mut viewed = viewed(hot, (game, rules), RED, None, &mut kept);
            let first = viewed.end_turn(100).unwrap();
            assert_eq!(first == Ended::Waits, alone);
            if !alone {
                viewed = super::viewed(viewed.hot, (game, rules), BLUE, None, viewed.kept);
                assert_eq!(viewed.end_turn(200).unwrap(), Ended::Waits);
            }
            assert_eq!(waited(&mut viewed, 200).0, Ended::Waits);
            let began = began(&viewed);
            let mut seat = viewed.battle(300, began).unwrap();
            fight(&mut seat, |s| served(&mut viewed, s), strike);
            served(&mut viewed, &mut seat);
            let view = viewed.hot.seat(RED).unwrap().view.as_ref().unwrap();
            let won = h3_map_view::gained::details(view, own).is_some();
            assert!(won, "Red's hero wins (alone: {alone})");
            assert_eq!(seat.assembly(), Some(138), "alone: {alone}");
            seat.assembly_answered(true);
            served(&mut viewed, &mut seat);
            assert!(viewed.hot.seat(RED).unwrap().combinations.contains(&138));
            viewed.returned(400).unwrap();
            // Red's hero levels up: asked first, in the view shown. No assembly meanwhile.
            for _ in 0..40 {
                let held = viewed.held_level().is_some();
                if !held && viewed.view().unwrap().decision.is_none() {
                    break;
                }
                let offer = h3_protocol::wire::game::SkillOffer::First;
                let answer = Answer::LevelUp { offer };
                assert_eq!(viewed.answer(500, answer).unwrap(), None);
            }
            assert_eq!(viewed.spoils(), []);
            let ended = waited(&mut viewed, 600).0;
            if alone {
                assert_eq!(ended, Ended::Again);
                rejoins(&mut viewed, own);
                return;
            }
            assert_eq!((ended, viewed.spoils()), (Ended::Passed, Vec::new()));
            viewed.leave();
            let mut reds = super::viewed(viewed.hot, (game, rules), RED, None, viewed.kept);
            rejoins(&mut reds, own);
        });
    }
}

#[test]
fn the_host_shows_each_human_the_computers_turns_it_sees() {
    // E24 L6 (design-last §9.61): Tan's hero beside Red's, Blue's far off. The hourglass's levels and
    // the heroes whose turn comes go with the messages of the computer's commands: Tan's hero by its
    // id to Red, whose view holds it, to Blue as one it does not see.
    let map = seats("[[12, 15]]", "[[0, 1]]");
    let file = MapFile::with("view-shown", &map, &[CASTLE]);
    hosted(&file, &[0, 1], |hot, game, rules| {
        // (A computer's seat has no view: its hero as Red sees it.)
        let view = hot.seat(RED).unwrap().view.as_ref().unwrap();
        let tans = view.adventure.heroes.iter().find(|h| h.owner == 2);
        let tans = tans.unwrap().id;
        let mut kept = Kept::default();
        let mut reds = viewed(hot, (game, rules), RED, None, &mut kept);
        reds.end_turn(100).unwrap();
        let mut blues = viewed(hot, (game, rules), BLUE, None, &mut kept);
        assert_eq!(blues.end_turn(200).unwrap(), Ended::Waits);
        assert_eq!(waited(&mut blues, 200).0, Ended::Passed);
        for (player, seen) in [(RED, true), (BLUE, false)] {
            let (record, live) = hot.since(player, None).unwrap();
            assert!(!live.turns.is_empty());
            let told: Vec<u32> = (record.messages.iter())
                .filter_map(|m| match m {
                    ServerMessage::GameEvents { n, .. } => Some(*n),
                    _ => None,
                })
                .collect();
            assert!(live.turns.iter().all(|turn| told.contains(&turn.n)));
            assert!(live.turns.is_sorted_by_key(|turn| turn.n));
            let chosen: Vec<Option<u16>> = (live.turns.iter())
                .flat_map(|turn| turn.chosen.clone())
                .collect();
            assert_eq!(chosen.first(), Some(&seen.then_some(tans)), "{chosen:?}");
            // One hero: 1 000 of the value used up from the start, 9 once its points are.
            let steps = live.turns.iter().flat_map(|turn| &turn.steps);
            // Only the tiles its own record tells: none to Blue, who sees no step.
            let entered: Vec<(u16, u16)> = (record.messages.iter())
                .filter_map(|m| match m {
                    ServerMessage::GameEvents { events, .. } => Some(events),
                    _ => None,
                })
                .flatten()
                .filter_map(|e| match e {
                    GameEvent::Adventure {
                        event:
                            h3_protocol::wire::game::AdventureEvent::HeroStepped {
                                to: Some(to), ..
                            },
                    } => Some((to.x, to.y)),
                    _ => None,
                })
                .collect();
            assert!((steps.clone()).all(|&(at, _)| entered.contains(&(at.x.into(), at.y.into()))));
            assert!(seen || steps.clone().count() == 0);
            let levels: Vec<u8> = (live.turns.iter().filter_map(|turn| turn.glass))
                .chain(steps.map(|&(_, level)| level))
                .collect();
            assert!(live.turns[0].glass.is_some_and(|level| level > 0));
            assert!(levels.iter().all(|level| *level <= 9), "{levels:?}");
        }
    });
}

#[test]
fn a_hot_seat_that_opens_on_a_computer_s_turn_is_covered_first() {
    // E24 L6: Red's computer plays before the humans Blue and Tan (`MCL-QUIRK-126`), its thread held
    // back here, so that Blue's view opens on its turn: "Blue's turn" over no map first, since another
    // human may sit there; then Red's turn, Blue's own after it with no second cover. Red's hero far
    // from theirs: a battle would hold its turn for its human.
    let map = "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [31, 12] }, { at = [5, 5], owner = 1 }, { at = [5, 30], owner = 2 }]\n\
         towns = [{ at = [31, 14], faction = 0, owner = 0, buildings = \"castle\" }, \
         { at = [5, 9], faction = 0, owner = 1, buildings = \"fort\" }, \
         { at = [5, 34], faction = 0, owner = 2, buildings = \"fort\" }]\nview = [0, 0, 0]\n";
    let file = MapFile::with("view-covered", map, &[CASTLE]);
    let rules = h3_battle_client::maps::rules().unwrap();
    let mut game = begin(&file.0, Some(&[1, 2]), (4, hot_seat::UNLIMITED), &rules).unwrap();
    game.computers = Computers::of(Variant::Fair);
    let held = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let jobs = std::rc::Rc::clone(&held);
    let threads: Threads<'_> = Box::new(move |job| jobs.borrow_mut().push(job));
    let mut hot = HotSeat::start_on(&game, &rules, (Some(threads), None)).unwrap();
    assert!(hot.turn().is_none() && hot.computer_acts());
    assert_eq!(hot.waiting(None), Some(BLUE));
    let seated = Seated {
        names: vec![(1, None), (2, None)],
        timed: false,
        computers: false,
        framed: None,
    };
    let mut kept = Kept::default();
    let mut viewed = viewed(&mut hot, (&game, &rules), BLUE, None, &mut kept);
    viewed.waits = true;
    crate::script::tests::with_assets(|assets| {
        let (record, live) = viewed.record().unwrap();
        let (mut setup, heroes) =
            crate::paint::for_live(assets, (record, &rules, live), "Blue".into()).unwrap();
        (setup.painter.play_seat(&mut setup.start, &seated)).unwrap();
        let [cover, theirs] = &setup.start.turns[..] else {
            panic!("the cover and Red's turn: {:?}", setup.start.turns.len());
        };
        assert!(cover.cover.as_ref().is_some_and(|c| c.replay));
        assert_eq!((cover.turn.player, theirs.turn.player), (1, 0));
        assert!(theirs.open && theirs.cover.is_none());
        let known = setup.start.turns.len() - 1;
        let shown = |start: &Start, t| {
            let rules = Rules::new(assets.tables, assets.layout, assets.bugs);
            let actions = BTreeMap::from([
                (100, vec![Action::BoxKey(Key::Ok)]),
                (101, vec![Action::BoxKeyUp(Key::Ok)]),
            ]);
            let mut replay = Replay::new(rules, start, actions).unwrap();
            replay.at(t).unwrap().drawn
        };
        let opening = shown(&setup.start, 90);
        assert!(opening.cover.is_some() && opening.message.is_some());
        let after = shown(&setup.start, 6_000);
        assert!(after.cover.is_none() && after.message.is_none());
        // Red's turn over, Blue's own told: uncovered.
        let mut last = Ended::Waits;
        for _ in 0..1_000 {
            let jobs = held.take();
            jobs.into_iter().for_each(|job| job());
            last = viewed.waited(6_000).unwrap();
            if last == Ended::Again {
                break;
            }
        }
        assert!(last == Ended::Again && !viewed.waits, "{last:?}");
        let (record, live) = viewed.record().unwrap();
        let told = (record, &rules, live);
        let mut turns =
            crate::paint::live_turns(&mut setup.painter, told, (&heroes, false), "Blue".into())
                .unwrap();
        let asked = crate::paint::covered_first(&setup.start.turns);
        crate::paint::seat_turns(&mut turns, known - 1, (&seated, asked));
        let own = turns.last().unwrap();
        assert_eq!(
            (asked, own.turn.player, own.cover.is_none()),
            (true, 1, true)
        );
    });
}
