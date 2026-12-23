//! The start's bonus's combination (`super`) on a map of its own, its engine games begun with the
//! repository's packs (no original data): who completes one, who is asked, the command's options.

use std::collections::BTreeSet;
use std::path::PathBuf;

use h3_contracts::PlayerId;
use h3_game::BonusChoice;

use h3_protocol::wire::game::ArtifactPlace;

use super::{Completed, Options, answered, completed, of_play};
use crate::gain_play::Assemblies;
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
    for player in [red, blue] {
        let view = hot.first_told(player).unwrap();
        let whole = Completed {
            hero: hero(&hot, player),
            whole: 131,
        };
        assert_eq!(completed(view, rules.core()), Some(whole));
        // The Ring of Vitality is told its owner alone.
        assert_eq!(view.bonus_artifact.map(|given| given.artifact), Some(94));
    }
    // Red alone is asked; the other human's is remembered, as Red's own.
    let asked = of_play(&given, &rules, &mut hot).unwrap();
    assert_eq!((asked.hero, asked.whole), (hero(&hot, red), 131));
    for player in [red, blue] {
        let memory = &hot.seat(player).unwrap().combinations;
        assert_eq!(*memory, BTreeSet::from([131]));
    }
    assert!(asks_at_start(&given, &rules));
    // Another bonus or none completes nothing.
    for bonus in [None, Some(BonusChoice::Gold)] {
        let other = game(bonus);
        let mut hot = HotSeat::start(&other, &rules).unwrap();
        assert_eq!(of_play(&other, &rules, &mut hot), None);
        assert!(!asks_at_start(&other, &rules));
    }
    // Carried, not worn: nothing is equipped.
    let mut view = hot.first_told(red).unwrap().clone();
    if let Some(given) = &mut view.bonus_artifact {
        given.place = ArtifactPlace::Backpack { index: 0 };
    }
    assert_eq!(completed(&view, rules.core()), None);
    // Red the computer's: Blue is asked.
    let mut other = game(Some(BonusChoice::Artifact));
    other.setup.players[0].human = false;
    let mut hot = HotSeat::start(&other, &rules).unwrap();
    let asked = of_play(&other, &rules, &mut hot).unwrap();
    assert_eq!(asked.hero, hero(&hot, blue));
}

#[test]
fn an_answer_is_told_and_its_yes_alone_kept() {
    let asked = Completed {
        hero: 3,
        whole: 131,
    };
    let mut lines = Vec::new();
    for (answer, quits, kept) in [
        (Ok(None), true, false),
        (Ok(Some(false)), false, false),
        (Err("no font".to_owned()), false, false),
        (Ok(Some(true)), false, true),
    ] {
        let mut assembly = Assemblies::default();
        assert_eq!(answered(answer, asked, &mut assembly, &mut lines), quits);
        assert_eq!(!assembly.is_empty(), kept);
    }
    let told = [
        "the start's combination 131 answered no",
        "the start's combination: no font",
        "the start's combination 131 answered yes",
    ];
    assert_eq!(lines, told);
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
