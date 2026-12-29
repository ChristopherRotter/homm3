//! Tests of the scenario information's facts (E24 L8; GAM-SCN-001; `crate::scenario`): each player
//! as the game was begun, whatever became of it since, and what the conditions' texts name.

use h3_contracts::{FortLevel, TownId};

use super::conditions::{BOOK, GOG, special, with_monster};
use super::*;
use crate::scenario::direction;
use crate::town::tests::towns_rules;
use crate::{NamedMonster, ScenarioView, scenario};

/// The facts of `setup`'s game with the victory's `goal` and the `loss`.
fn told(rules: &GameRuleset, setup: &GameSetup, goal: Goal, loss: Loss) -> ScenarioView {
    let setup = GameSetup {
        victory: special(goal),
        loss,
        ..setup.clone()
    };
    scenario(&GameState::new(rules, &setup, 1).unwrap(), rules)
}

// covers: GAM-SCN-001
#[test]
fn every_player_is_told_as_the_game_was_begun() {
    let rules = towns_rules();
    let setup = with_monster(&rules);
    let state = GameState::new(&rules, &setup, 1).unwrap();
    let view = scenario(&state, &rules);
    assert_eq!((view.players.len(), view.difficulty), (2, setup.difficulty));
    for (index, begun) in (0..=u8::MAX).zip(&view.players) {
        let player = PlayerId::new(index);
        let hero = HeroId::new(u16::from(index));
        let hero_type = state.hero(hero).unwrap().hero_type;
        assert_eq!(begun.hero, Some((hero, hero_type)));
        assert_eq!(begun.hero, state.first_hero(player));
        assert_eq!(
            begun.faction,
            state.player_tavern(player).and_then(|t| t.faction)
        );
    }
    // The standard conditions name nothing.
    assert_eq!((view.victory_town, view.loss_town), (None, None));
    assert_eq!((view.victory_hero, view.loss_hero), (None, None));
    assert_eq!(view.monster, None);
    // No player past the game's; a player's world, which nobody asks, keeps none.
    assert_eq!(state.first_hero(PlayerId::new(2)), None);
    let red = PlayerId::new(0);
    assert_eq!(state.world(&rules, red, 1).first_hero(red), None);
    // A player without a hero.
    let mut lone = setup;
    lone.heroes.truncate(1);
    let state = GameState::new(&rules, &lone, 1).unwrap();
    assert_eq!(scenario(&state, &rules).players[1].hero, None);
}

// covers: GAM-SCN-001
#[test]
fn the_conditions_name_their_town_hero_or_monster() {
    let rules = towns_rules();
    let mut setup = with_monster(&rules);
    setup.towns[1].name = Some("Steadwick".into());
    // Blue a computer: the build drops the capture of a human's town (GAM-VIC-002).
    setup.players[1].human = false;
    let (red, blue) = (TownId::new(0), TownId::new(1));
    let named = |goal| {
        let view = told(&rules, &setup, goal, Loss::Standard);
        view.victory_town.map(|t| (t.town, t.name, t.listed))
    };
    let steadwick = Some((blue, "Steadwick".into(), None));
    let upgrade = Goal::Upgrade {
        town: blue,
        hall: 2,
        fort: 2,
    };
    let transport = Goal::Transport {
        artifact: BOOK,
        town: blue,
    };
    let grail = |town| Goal::Grail { town };
    for goal in [Goal::Capture(blue), upgrade, transport, grail(Some(blue))] {
        assert_eq!(named(goal), steadwick, "{goal:?}");
    }
    for goal in [grail(None), Goal::Mines, Goal::Artifact(BOOK)] {
        assert_eq!(named(goal), None, "{goal:?}");
    }
    // The loss's, beside the victory's.
    let view = told(&rules, &setup, Goal::Capture(blue), Loss::Town(red));
    assert_eq!(view.loss_town.map(|t| t.town), Some(red));
    assert_eq!((view.victory_hero, view.loss_hero), (None, None));
    // The heroes by their ids, met or not: their looks are every player's (GAM-HER-006).
    let (his, hers) = (HeroId::new(1), HeroId::new(0));
    let view = told(
        &rules,
        &setup,
        Goal::Hero(Some(his)),
        Loss::Hero(Some(hers)),
    );
    assert_eq!((view.victory_hero, view.loss_hero), (Some(his), Some(hers)));
    assert_eq!((view.victory_town, view.loss_town), (None, None));
    // A castle or a town, as it stands now.
    let state = GameState::new(
        &rules,
        &GameSetup {
            victory: special(Goal::Capture(blue)),
            ..setup.clone()
        },
        1,
    )
    .unwrap();
    let record = state.towns().get(blue).unwrap();
    let level = h3_towns::fort_level(record, rules.towns());
    let fortified = scenario(&state, &rules).victory_town.unwrap().fortified;
    assert_eq!(fortified, level != FortLevel::None);
    // The monster by its creature and where it stands, never its tile.
    let view = told(&rules, &setup, Goal::Monster(Some(2)), Loss::Standard);
    let side = setup.map.width;
    assert_eq!(
        view.monster,
        Some(NamedMonster {
            creature: GOG,
            direction: direction(Pos::new(2, 3, 0), side),
            underground: false,
        })
    );
    assert_eq!(view.victory_town, None);
}

// covers: GAM-SCN-001
#[test]
fn a_direction_is_the_original_s_thirds() {
    let of = |x, y| direction(Pos::new(x, y, 0), 36);
    // The west and the east columns by their rows; the middle column is the middle throughout.
    assert_eq!([of(0, 0), of(11, 11), of(11, 12)], [7, 7, 6]);
    assert_eq!([of(5, 23), of(5, 24), of(0, 35)], [6, 5, 5]);
    assert_eq!([of(24, 11), of(24, 12), of(24, 24)], [1, 2, 3]);
    assert_eq!([of(12, 0), of(23, 12), of(18, 35)], [8, 8, 8]);
}
