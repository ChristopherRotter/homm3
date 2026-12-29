//! What a beaten hero's artifacts complete (`crate::gain_play::Spoils`, design-m6 §6.48): asked by
//! the battle of the viewer whose hero won, its yes the engine's assembly after the return; another
//! human's hero's remembered alone.

use std::collections::BTreeSet;

use h3_battle_client::battle::Remote as _;
use h3_contracts::PlayerId;
use h3_protocol::wire::game::{AdventureCommand, GameCommand, Pos as WirePos};

use super::{CASTLE, MapFile, red_view};
use crate::gain_play::Gains;
use crate::hot_seat::tests::{hero, strike};
use crate::hot_seat::{self, HotSeat};
use crate::play::{Kept, begin};
use crate::window::Session as _;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// Red's hero beside Blue's, each with a town; the one of `wins` with twenty Archangels and two parts
/// of the Elixir of Life (131), the other with a Pikeman and its third part (the Ring of Life, 95).
fn map(wins: PlayerId) -> String {
    let side = |p| {
        if p == wins {
            "map_army = [[13, 20]], worn = [[6, 94], [9, 96]]"
        } else {
            "map_army = [[0, 1]], worn = [[6, 95]]"
        }
    };
    format!(
        "size = 36\nterrain = \"grass\"\n\
         heroes = [{{ at = [5, 5], class = 2, {} }}, {{ at = [6, 5], owner = 1, {} }}]\n\
         towns = [{{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }}, \
         {{ at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }}]\n\
         view = [0, 0, 0]\n",
        side(RED),
        side(BLUE)
    )
}

#[test]
fn a_beaten_hero_s_part_asks_the_winner_s_assembly_over_the_battle() {
    let rules = h3_battle_client::maps::rules().unwrap();
    for (wins, says) in [(RED, true), (RED, false), (BLUE, true)] {
        let file = MapFile::with("spoils", &map(wins), &[CASTLE]);
        let game = begin(&file.0, None, (1, hot_seat::UNLIMITED), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (own, at) = hero(&hot, RED);
        let attack = GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: own,
                path: vec![WirePos { x: at.x + 1, ..at }],
            },
        };
        assert_eq!(hot.play(RED, attack).unwrap(), None);
        let mut kept = Kept::default();
        let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
        let mut seat = viewed.shown_battle(0).unwrap();
        for _ in 0..200 {
            assert_eq!(viewed.serve(&mut seat).unwrap(), Vec::<String>::new());
            seat.poll(0).unwrap();
            if seat.over() {
                break;
            }
            assert_eq!(seat.assembly(), None);
            if let Some((legal, _)) = seat.turn() {
                let command = strike(legal);
                seat.send(command).unwrap();
            }
        }
        assert!(seat.over());
        assert_eq!(seat.captured(), [95], "{wins:?}");
        let remembered = |viewed: &crate::play::Viewed<'_, _>, player| {
            viewed.hot.seat(player).unwrap().combinations.clone()
        };
        assert_eq!(remembered(&viewed, wins), BTreeSet::from([131]));
        // Asked of the viewer alone, once.
        let asks = wins == RED;
        assert_eq!(seat.assembly(), asks.then_some(131));
        seat.assembly_answered(says);
        viewed.serve(&mut seat).unwrap();
        assert_eq!(seat.assembly(), None);
        let yes = viewed.spoils();
        assert_eq!(yes.len(), usize::from(asks && says));
        assert!(viewed.spoils().is_empty());
        if !asks {
            continue;
        }
        assert!(viewed.notes().iter().any(|l| l.contains("combination 131")));
        viewed.returned(1).unwrap();
        let (mut gains, mut lines) = (Gains::default(), Vec::new());
        for (hero, whole) in yes {
            assert_eq!((hero, whole), (own, 131));
            gains.start(hero, whole);
        }
        gains.assemble(&mut viewed, (2, &mut lines)).unwrap();
        // The winner's level-up holds the game: assembled once it is answered.
        for _ in 0..40 {
            if viewed.view().unwrap().decision.is_none() {
                break;
            }
            let offer = h3_protocol::wire::game::SkillOffer::First;
            let answer = h3_protocol::wire::game::Answer::LevelUp { offer };
            assert_eq!(viewed.answer(3, answer).unwrap(), None);
        }
        gains.assemble(&mut viewed, (4, &mut lines)).unwrap();
        let view = viewed.view().unwrap();
        let details = h3_map_view::gained::details(&view, own).unwrap();
        let worn: Vec<u16> = (details.worn.iter().flatten().map(|a| a.artifact)).collect();
        assert_eq!(
            (worn.contains(&131), worn.contains(&95)),
            (says, !says),
            "{lines:?}"
        );
    }
}

#[test]
fn a_hidden_battle_s_yes_waits_for_the_winner_s_own_turn() {
    // R-l4-3: a hidden battle in a computer's turn, the viewer's hero or another human's of the hot seat
    // attacked: asked by its owner's view and memory, its yes the engine's in his own turn.
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("spoils-hidden", &map(RED), &[CASTLE]);
    let game = begin(&file.0, None, (1, hot_seat::UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let (reds, blues) = (hero(&hot, RED).0, hero(&hot, BLUE).0);
    let mut kept = Kept::default();
    let mut viewed = red_view(&mut hot, (&file.0, &rules), &mut kept);
    for (own, wears) in [(reds, 94), (blues, 95)] {
        let (details, asked) = viewed.winner(own).unwrap();
        let worn = details.worn.iter().flatten();
        assert!(worn.into_iter().any(|a| a.artifact == wears) && asked.is_empty());
    }
    assert_eq!(viewed.winner(9_999), None);
    viewed.winner_asked(blues, BTreeSet::from([131]));
    let asked = |viewed: &crate::play::Viewed<'_, _>, player| {
        viewed.hot.seat(player).unwrap().combinations.clone()
    };
    assert_eq!(asked(&viewed, RED), BTreeSet::new());
    assert_eq!(asked(&viewed, BLUE), BTreeSet::from([131]));
    viewed.winner_assembles(reds, 131);
    viewed.winner_assembles(blues, 131);
    viewed.waits = true;
    assert_eq!(viewed.spoils(), []);
    viewed.waits = false;
    assert_eq!(viewed.spoils(), [(reds, 131)]);
    assert_eq!(viewed.kept.spoils.take(BLUE), [(blues, 131)]);
}
