//! Tests of the town's name at the new game (TWN-NAM-001; E09 T88, the town epic's design note
//! §162): a map's name kept, an unnamed town's drawn from its record's list as the setup stream's
//! last draws, after the Grail's place, so a game with lists is the same game but for its names.
//! The draw's own rules are `h3_towns`' `name` tests'.

use alloc::string::String;
use alloc::vec::Vec;

use h3_contracts::{PlayerId, TownId};
use h3_towns::{TownName, TownPack};

use super::growth::rules_with;
use super::{faction, towns_setup};
use crate::{GameState, Viewer, observe};

const LIST: [&str; 3] = ["Ashby", "Brill", "Crag"];

/// The town part's record with [`LIST`].
fn listed(pack: &mut TownPack) {
    pack.towns[0].names = LIST.map(String::from).to_vec();
}

// covers: TWN-NAM-001
#[test]
fn the_new_game_names_the_unnamed_towns_last() {
    let rules = rules_with([1, 0, 0], |_| {}, listed);
    let plain = rules_with([1, 0, 0], |_| {}, |_| {});
    let castle = faction(&rules, "t:town");
    let ids = [TownId::new(0), TownId::new(1)];
    for seed in 0..4 {
        let game = GameState::new(&rules, &towns_setup(&rules), seed).unwrap();
        let other = GameState::new(&plain, &towns_setup(&plain), seed).unwrap();
        // Two unnamed towns of one faction: two different names of its list.
        let names: Vec<TownName> = ids
            .map(|id| game.towns().town_static(id).unwrap().name.clone())
            .to_vec();
        let places: Vec<(_, u8)> = names.iter().map(|n| n.listed().unwrap()).collect();
        assert!(
            places
                .iter()
                .all(|&(record, index)| record == castle && index < 3)
        );
        assert_ne!(places[0], places[1]);
        // The part without lists names nothing.
        assert!(
            ids.iter()
                .all(|&id| other.towns().town_static(id).unwrap().name == TownName::None)
        );
        // The same game but for its names: no other draw moved.
        for id in ids {
            assert_eq!(game.towns().get(id), other.towns().get(id));
        }
        assert_eq!(game.heroes(), other.heroes());
        assert_eq!(game.adventure().heroes(), other.adventure().heroes());
        assert_ne!(game.state_hash(), other.state_hash());
        // Every viewer sees the same name, its text the part's, its place the state's.
        for player in [0, 1] {
            let view = observe(&game, &rules, Viewer::Player(PlayerId::new(player)));
            for town in &view.towns {
                let (record, index) = places[town.town.index()];
                assert_eq!(town.name, LIST[usize::from(index)]);
                assert_eq!(town.listed, Some((record, index)));
            }
        }
    }
    // A map's name is kept and draws nothing: the other town's name is the same draw's.
    let mut named = towns_setup(&rules);
    named.towns[0].name = Some("Haven".into());
    let game = GameState::new(&rules, &named, 0).unwrap();
    let first = GameState::new(&rules, &towns_setup(&rules), 0).unwrap();
    let name = |game: &GameState, id: u16| {
        let id = TownId::new(id);
        game.towns().town_static(id).unwrap().name.clone()
    };
    assert_eq!(name(&game, 0), TownName::Map("Haven".into()));
    assert_eq!(name(&game, 1), name(&first, 0));
    let view = observe(&game, &rules, Viewer::Player(PlayerId::new(0)));
    assert_eq!(view.towns[0].name, "Haven");
    assert_eq!(view.towns[0].listed, None);
}
