//! A view that waits through the computers' turns of a game on this machine (E24 L2,
//! `docs/epics/E24-design-last.md` §9.22, §9.23): grafted on as a server's is, a computer's attack
//! on the viewer or on another human of the hot seat fought in it, left at another human's turn.

use h3_battle_client::battle::Remote as _;
use h3_map_view::turn::Attacked;

use super::*;
use crate::computers::Variant;
use crate::hot_seat::tests::{fight, strike};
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

#[test]
fn a_single_game_s_view_waits_through_the_computers_turns() {
    let file = MapFile::with(
        "view-computers",
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [5, 5] }, { at = [31, 12], owner = 1 }]\n\
         towns = [{ at = [5, 9], faction = 0, owner = 0, buildings = \"castle\", garrison = [[12, 50]] }, \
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
    // Blue's ten Archangels against Red's fifty Pikemen, Red the game's one human: no box (the
    // original's, `covered_view_new_week` 0x4CA843), Red's side played by hand, the view waiting on
    // to Red's next turn.
    let file = MapFile::with(
        "view-attacked",
        &attack("[[0, 50], [0, 50]]", "[[13, 10]]"),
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
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{ at = [5, 5], class = 2, map_army = [[0, 50]] }, { at = [30, 30], owner = 1 }, \
         { at = [8, 5], owner = 2, map_army = [[13, 10]] }]\n\
         towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
         { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }, \
         { at = [12, 20], faction = 0, owner = 2, buildings = \"fort\" }]\nview = [0, 0, 0]\n",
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
        let (record, _) = blues.record().unwrap();
        let began = record.messages.iter().find_map(|m| match m {
            h3_protocol::wire::ServerMessage::GameEvents { n, events } => (events.iter())
                .any(|e| matches!(e, GameEvent::BattleStarted { .. }))
                .then_some(*n),
            _ => None,
        });
        let began = began.unwrap();
        let attack = blues.attacked(began).unwrap();
        assert_eq!(
            (
                attack.colour,
                attack.name.as_deref(),
                attack.kind,
                attack.own
            ),
            (0, Some("Ann"), Attacked::Hero, false)
        );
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
