//! A view that waits through the computers' turns of a game on this machine (E24 L2,
//! `docs/epics/E24-design-last.md` §9.22, §9.23): grafted on as a server's is, a computer's attack
//! on the viewer or on another human of the hot seat fought in it, left at another human's turn.

use h3_battle_client::battle::Remote as _;
use h3_map_view::turn::Attacked;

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
        let mut hot = HotSeat::start_on(&game, &rules, Some(threads)).unwrap();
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

/// [`seats`]': Red's hero with fifteen Angels and two parts of the Wizard's Well (138), Tan's with
/// thirteen and its third part, the Mystic Orb of Mana (75): it attacks them, a human's army worth less to it
/// than it is, and loses. (Mana alone: no part that its estimate of the battle reads.)
fn parts() -> String {
    seats("OWN", "THEIRS")
        .replace(
            "map_army = OWN",
            "map_army = [[12, 15]], worn = [[9, 73], [10, 74]]",
        )
        .replace(
            "map_army = THEIRS",
            "map_army = [[12, 13]], worn = [[9, 75]]",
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
        let (own, _) = blues.record().unwrap();
        assert!(crate::hidden::battle_of(&own.header, &own.messages, battle).is_none());
        let fought = crate::hidden::fought_in(&blues, battle).unwrap().unwrap();
        assert!(fought.record.first_snapshot().is_some());
        assert!(fought.at.ended.is_some());
        blues.returned(400).unwrap();
    });
}

#[test]
fn an_attack_from_beside_sends_no_view_to_what_it_attacks_on_this_machine() {
    // E24 L2 (the review's R-l2-7): Blue's Angels stand beside Red's hero and attack with no step in
    // sight. The record's walk of no hero has the view go to the attacked hero, which a network game's
    // machine selects (`network_battle` 0x4ACF06); a game of this machine selects nothing.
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
                let mut attacks = walks.filter(|w| w.bare()).flat_map(|w| w.defends.clone());
                attacks.next().unwrap()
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
        let file = MapFile::with("view-spoils", &parts(), &[CASTLE]);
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
fn zz_which_armies_the_computer_attacks() {
    // Temporary (E24 L2, R-l2-6): taken out again. Which of these a computer's hero attacks.
    let mut lines = Vec::new();
    let armies = [
        ("[[12, 15]]", "[[12, 10]]"),
        ("[[12, 15]]", "[[12, 13]]"),
        ("[[0, 60], [0, 60]]", "[[12, 5]]"),
        ("[[12, 5]]", "[[12, 13]]"),
    ];
    let parts = [
        ("", ""),
        (", worn = [[9, 73], [10, 74]]", ""),
        ("", ", worn = [[9, 75]]"),
    ];
    let both = (", worn = [[9, 73], [10, 74]]", ", worn = [[9, 75]]");
    let bare = (", worn = []", ", worn = []");
    for (red, theirs) in armies {
        for (own, its) in parts.into_iter().chain([both, bare]) {
            for (place, humans) in [
                ("attack", &[0_u8][..]),
                ("seats", &[0][..]),
                ("seats", &[0, 1][..]),
            ] {
                let map = match place {
                    "attack" => attack("OWN", "THEIRS"),
                    _ => seats("OWN", "THEIRS"),
                };
                let map = map
                    .replace("map_army = OWN", &format!("map_army = {red}{own}"))
                    .replace("map_army = THEIRS", &format!("map_army = {theirs}{its}"));
                let file = MapFile::with("view-which", &map, &[CASTLE]);
                hosted(&file, humans, |hot, game, rules| {
                    let mut kept = Kept::default();
                    let mut viewed = viewed(hot, (game, rules), RED, None, &mut kept);
                    viewed.end_turn(100).unwrap();
                    if humans.len() > 1 {
                        viewed = super::viewed(viewed.hot, (game, rules), BLUE, None, viewed.kept);
                        viewed.end_turn(200).unwrap();
                    }
                    let ended = waited(&mut viewed, 200).0;
                    let fights = viewed.hot.fighting().is_some();
                    let at = |player: u8| {
                        let view = viewed
                            .hot
                            .seat(PlayerId::new(player))
                            .and_then(|s| s.view.clone());
                        view.map(|v| {
                            v.adventure
                                .heroes
                                .iter()
                                .map(|h| (h.id, h.owner, h.pos.x, h.pos.y))
                                .collect::<Vec<_>>()
                        })
                    };
                    lines.push(format!(
                        "{place} humans {humans:?} {red}{own} v {theirs}{its}: {} ({ended:?}) {:?}",
                        if fights { "ATTACKS" } else { "declines" },
                        at(0),
                    ));
                });
            }
        }
    }
    panic!("the matrix:\n{}", lines.join("\n"));
}
