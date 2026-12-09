//! Tests of the Grail buildings' morale and luck for every hero of their town's owner (E09 T83b;
//! the town epic's design note §150; TWN-GRB-002): the largest over the owner's towns, once
//! however many, labelled with the first such town's building, in the battle hero, the hero's
//! facts and their inputs; an enemy's or an ally's town gives nothing. On the learning tests'
//! game (`learn.rs`): T0 on (1, 1), red's, and T1 on (3, 0), blue's; red's hero on T0's
//! entrance; the town pack's Grail's building `b9` given `owner_morale` 2 and `owner_luck` 1.

use alloc::vec::Vec;

use h3_contracts::{BattleEffect, EffectSource, HeroId, PlayerId, TownId};
use h3_towns::BuildingId;

use super::command::{RED, T0, T1};
use super::learn::{BLUE_HERO, RED_HERO, game, rules_with, setup};
use crate::{FactsInputs, GameRuleset, GameSetup, GameState, own_facts};

/// The town pack's Grail's building.
const GRAIL: usize = 9;

/// The learning tests' rules with the Grail's building giving its owner's heroes +2 morale and +1
/// luck.
fn rules() -> GameRuleset {
    rules_with(
        |_| {},
        |buildings| {
            buildings[GRAIL].roles.owner_morale = Some(2);
            buildings[GRAIL].roles.owner_luck = Some(1);
        },
        |_| {},
    )
}

/// `town`'s Grail's building built (no command: the game's build, as a town event's).
fn build_grail(rules: &GameRuleset, game: &mut GameState, town: TownId) {
    let grail = BuildingId::from_index(GRAIL).unwrap();
    game.towns_mut()
        .build(town, grail, rules.towns(), rules.core(), false);
}

/// The morale and luck effects of `hero`'s battle hero a building gives, as (morale, amount,
/// town's faction, building index).
fn from_buildings(rules: &GameRuleset, game: &GameState, hero: HeroId) -> Vec<(bool, i8, u8)> {
    let effects = game.battle_hero(rules, hero).unwrap().effects;
    effects
        .iter()
        .filter_map(|effect| match *effect {
            BattleEffect::Morale {
                amount,
                source: EffectSource::Building { index, .. },
                ..
            } => Some((true, amount, index)),
            BattleEffect::Luck {
                amount,
                source: EffectSource::Building { index, .. },
                ..
            } => Some((false, amount, index)),
            _ => None,
        })
        .collect()
}

/// `player`'s hero `hero`'s own morale and luck in its facts.
fn facts(rules: &GameRuleset, game: &GameState, player: PlayerId, hero: HeroId) -> (i8, i8) {
    let all = own_facts(game, rules, player);
    let (_, facts) = all.iter().find(|(id, _)| *id == hero).unwrap();
    (facts.morale, facts.luck)
}

fn game_of(rules: &GameRuleset, edit: impl FnOnce(&mut GameSetup)) -> GameState {
    let mut setup = setup(rules, &[]);
    edit(&mut setup);
    game(rules, &setup)
}

// covers: TWN-GRB-002
#[test]
fn the_owners_grail_building_gives_every_hero_of_its_morale_and_luck() {
    let rules = rules();
    let mut game = game_of(&rules, |_| ());
    assert!(from_buildings(&rules, &game, RED_HERO).is_empty());
    let before = facts(&rules, &game, RED, RED_HERO);
    let inputs = FactsInputs::of(&game, &rules, RED);
    assert!(inputs.is_of(&game, &rules, RED));
    build_grail(&rules, &mut game, T0);
    // Red's hero: +2 morale and +1 luck, each its building's; the facts' own morale and luck with
    // them, and their inputs no longer what they were (the session derives them again).
    let built = u8::try_from(GRAIL).unwrap();
    assert_eq!(
        from_buildings(&rules, &game, RED_HERO),
        [(true, 2, built), (false, 1, built)]
    );
    assert_eq!(
        facts(&rules, &game, RED, RED_HERO),
        (before.0 + 2, before.1 + 1)
    );
    assert!(!inputs.is_of(&game, &rules, RED));
    assert!(FactsInputs::of(&game, &rules, RED).is_of(&game, &rules, RED));
    // An enemy's town gives blue's hero nothing; a hero of no player nothing.
    assert!(from_buildings(&rules, &game, BLUE_HERO).is_empty());
    let nobody = crate::town::grail::owner_bonuses(&game, rules.towns(), None);
    assert_eq!(nobody, (None, None));
    // Blue's own Grail's building gives blue's hero its own.
    build_grail(&rules, &mut game, T1);
    assert_eq!(
        from_buildings(&rules, &game, BLUE_HERO),
        [(true, 2, built), (false, 1, built)]
    );
}

// covers: TWN-GRB-002
#[test]
fn two_such_towns_give_once_and_an_allys_gives_nothing() {
    let rules = rules();
    // Both towns red's: once, the first town's (T0 in `TownId` order).
    let mut both = game_of(&rules, |setup| {
        setup.map.objects[1].owner = Some(RED);
    });
    build_grail(&rules, &mut both, T1);
    let one = from_buildings(&rules, &both, RED_HERO);
    assert_eq!(one.len(), 2);
    build_grail(&rules, &mut both, T0);
    assert_eq!(from_buildings(&rules, &both, RED_HERO), one);
    // Blue red's ally: its town's Grail's building gives red's hero nothing.
    let mut allied = game_of(&rules, |setup| {
        setup.players[1].team = 0;
    });
    build_grail(&rules, &mut allied, T1);
    assert!(from_buildings(&rules, &allied, RED_HERO).is_empty());
    assert_eq!(from_buildings(&rules, &allied, BLUE_HERO).len(), 2);
}
