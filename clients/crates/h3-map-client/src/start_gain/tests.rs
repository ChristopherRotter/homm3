//! The start's bonus's combination (`super`) on a map of its own, its engine games begun with the
//! repository's packs (no original data): who completes one, who is asked, the command's options.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use h3_contracts::PlayerId;
use h3_game::BonusChoice;

use h3_protocol::wire::game::ArtifactPlace;

use super::{Completed, Options, completed, of_play, still};
use crate::hot_seat::{self, HotSeat};
use crate::play::begin;
use crate::play::tests::{CASTLE, MapFile};

/// Red's hero and Blue's each wearing the Ring of Life and the Vial of Lifeblood of the
/// Elixir of Life (131), Red's second hero the Skull Helmet; every treasure but the Ring of Vitality
/// (94) banned.
const START: &str = include_str!("../../../../map/start/start.toml");

#[test]
fn a_start_s_artifact_that_completes_a_combination_is_asked_of_every_human() {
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
    // Each is asked, and neither again by a hero screen.
    let whole = |hero| Completed { hero, whole: 131 };
    let asked = of_play(&given, &rules, &mut hot);
    let both = [red, blue].map(|player| (player, whole(hero(&hot, player))));
    assert_eq!(asked, BTreeMap::from(both));
    for player in [red, blue] {
        let memory = &hot.seat(player).unwrap().combinations;
        assert_eq!(*memory, BTreeSet::from([131]));
    }
    // Another bonus or none completes nothing, nor does a game that went on ask.
    for bonus in [None, Some(BonusChoice::Gold)] {
        let other = game(bonus);
        let mut hot = HotSeat::start(&other, &rules).unwrap();
        assert!(of_play(&other, &rules, &mut hot).is_empty());
    }
    // Nor does a loaded game ask again, saved before its first command (a No's).
    let mut loaded = game(Some(BonusChoice::Artifact));
    loaded.loaded = true;
    let mut again = HotSeat::start(&loaded, &rules).unwrap();
    assert!(of_play(&loaded, &rules, &mut again).is_empty());
    // Nothing is asked once a part is gone (or the hero is), or not worn.
    let view = hot.first_told(red).unwrap().clone();
    let reds = both[0].1;
    assert!(still(&view, rules.core(), reds));
    assert!(!still(&view, rules.core(), whole(u16::MAX)));
    let mut bare = view.clone();
    let own = bare.heroes.iter_mut().find(|h| h.id == reds.hero).unwrap();
    for worn in &mut own.details.as_mut().unwrap().worn {
        if worn.as_ref().is_some_and(|worn| worn.artifact == 95) {
            *worn = None;
        }
    }
    assert!(!still(&bare, rules.core(), reds));
    // Carried, not worn: nothing is equipped.
    let mut view = hot.first_told(red).unwrap().clone();
    if let Some(given) = &mut view.bonus_artifact {
        given.place = ArtifactPlace::Backpack { index: 0 };
    }
    assert_eq!(completed(&view, rules.core()), None);
    // Red the computer's: Blue alone is asked.
    let mut other = game(Some(BonusChoice::Artifact));
    other.setup.players[0].human = false;
    let mut hot = HotSeat::start(&other, &rules).unwrap();
    let asked = of_play(&other, &rules, &mut hot);
    assert_eq!(asked, BTreeMap::from([(blue, whole(hero(&hot, blue)))]));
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
