//! The start's bonus's combination (`super`) on a map of its own, its engine games begun with the
//! repository's packs (no original data): who completes one, who is asked, the command's options.

use std::collections::BTreeSet;
use std::path::PathBuf;

use h3_contracts::PlayerId;
use h3_game::BonusChoice;

use super::{Completed, Options, completed, of_play};
use crate::hot_seat::{self, HotSeat};
use crate::play::tests::{CASTLE, MapFile};
use crate::play::{asks_at_start, begin};

/// Red's hero and Blue's each wearing the Ring of Life and the Vial of Lifeblood of the
/// Elixir of Life (131), Red's second hero the Skull Helmet; every treasure but the Ring of Vitality
/// (94) banned.
const START: &str = include_str!("../../../../map/start/start.toml");

#[test]
fn a_start_s_artifact_that_completes_a_combination_is_asked_of_the_first_human() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::with("start-gain", START, &[CASTLE]);
    let game = |bonus: Option<BonusChoice>| {
        let mut game = begin(&file.0, None, (1, hot_seat::UNLIMITED), &rules).unwrap();
        for player in &mut game.setup.players {
            player.bonus = bonus;
        }
        game
    };
    let [red, blue] = [0, 1].map(PlayerId::new);
    let given = game(Some(BonusChoice::Artifact));
    let hero =
        |hot: &HotSeat<'_>, player| hot.seat(player).unwrap().view.as_ref().unwrap().hero_list[0];
    let mut hot = HotSeat::start(&given, &rules).unwrap();
    let of = |player, hero| Completed {
        player,
        hero,
        whole: 131,
    };
    let (reds, blues) = (of(red, hero(&hot, red)), of(blue, hero(&hot, blue)));
    let all = completed((&given.setup, given.seed), &rules).unwrap();
    assert_eq!(all, [reds, blues]);
    // Red alone is asked; the other human's is remembered, as Red's own.
    assert_eq!(of_play(&given, &rules, &mut hot).unwrap(), [reds]);
    for player in [red, blue] {
        let memory = &hot.seat(player).unwrap().combinations;
        assert_eq!(*memory, BTreeSet::from([131]));
    }
    assert!(asks_at_start(&given, &rules));
    // Another bonus or none completes nothing.
    for bonus in [None, Some(BonusChoice::Gold)] {
        let other = game(bonus);
        assert_eq!(completed((&other.setup, other.seed), &rules).unwrap(), []);
        let mut hot = HotSeat::start(&other, &rules).unwrap();
        assert_eq!(of_play(&other, &rules, &mut hot).unwrap(), []);
        assert!(!asks_at_start(&other, &rules));
    }
    // Red the computer's: Blue is asked.
    let mut other = game(Some(BonusChoice::Artifact));
    other.setup.players[0].human = false;
    let mut hot = HotSeat::start(&other, &rules).unwrap();
    let asked = of_play(&other, &rules, &mut hot).unwrap();
    assert_eq!(asked.iter().map(|a| a.player).collect::<Vec<_>>(), [blue]);
}

#[test]
fn the_command_takes_a_situation_and_its_answer() {
    let parse = |line: &str| {
        let args: Vec<String> = line.split_whitespace().map(String::from).collect();
        Options::parse(&args)
    };
    let o = parse("a.toml --out b.png --held --install i --map m --packs p").unwrap();
    assert_eq!(
        (o.file, o.out),
        (PathBuf::from("a.toml"), PathBuf::from("b.png"))
    );
    assert!(o.held && o.answer.is_none());
    assert_eq!(
        parse("a.toml --out b.png --answer yes").unwrap().answer,
        Some(true)
    );
    assert_eq!(
        parse("a.toml --out b.png --answer no").unwrap().answer,
        Some(false)
    );
    for bad in [
        "--out b.png",
        "a.toml",
        "a.toml --out",
        "a.toml --answer maybe",
        "a.toml --step up",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}
