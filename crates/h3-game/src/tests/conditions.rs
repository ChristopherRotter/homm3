//! Tests of the scenario's conditions in the setup (E10 T10a1; GAM-VIC-001; increment 2's design
//! note `E10-design.md` §22, §24): the setup's check accepts every goal and loss naming what the
//! game has and refuses one naming an artifact, creature or resource not the ruleset's, a town
//! past the setup's, a hero past its placed heroes or a monster that is no wandering monster;
//! the build refuses such a setup before anything is drawn.

use h3_adventure::{MonsterSetup, ObjectSetup, Scenery, TileMask};
use h3_content::ResourceId;
use h3_contracts::TownId;

use super::*;
use crate::conditions::check;
use crate::town::tests::{towns_rules, towns_setup};

const GOLD: ResourceId = ResourceId::from_raw(0);
const BOOK: ArtifactTypeId = ArtifactTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// [`towns_setup`] (two towns, red's hero 0 and blue's hero 1, the towns' objects 0 and 1) with a
/// wandering monster as the static map's object 2.
fn with_monster(rules: &GameRuleset) -> GameSetup {
    let mut setup = towns_setup(rules);
    setup.map.objects.push(ObjectSetup {
        anchor: Pos::new(2, 3, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:monster"),
        amount: None,
        drawn: TileMask::default(),
        monster: Some(MonsterSetup {
            creature: Some(GOG),
            count: 5,
            disposition: 5,
            never_flees: false,
            no_growth: false,
            treasure: Vec::new(),
            artifact: None,
        }),
        guards: None,
        scenery: Scenery::default(),
        holds: h3_adventure::Holds::Nothing,
        owner: None,
    });
    setup
}

fn special(goal: Goal) -> Victory {
    Victory::Special {
        goal,
        standard_also: true,
        computers_too: false,
    }
}

// covers: GAM-VIC-001
#[test]
fn every_goal_and_loss_naming_what_the_game_has_passes_the_setups_check() {
    let rules = towns_rules();
    let mut setup = with_monster(&rules);
    let (town, other) = (TownId::new(0), TownId::new(1));
    for goal in [
        Goal::Artifact(BOOK),
        Goal::Creatures {
            creature: GOG,
            count: 500,
        },
        Goal::Resources {
            resource: GOLD,
            amount: 75_000,
        },
        Goal::Upgrade {
            town,
            hall: 2,
            fort: 2,
        },
        Goal::Grail { town: None },
        Goal::Grail { town: Some(other) },
        Goal::Hero(Some(1)),
        Goal::Hero(None),
        Goal::Capture(other),
        Goal::Monster(Some(2)),
        Goal::Monster(None),
        Goal::Dwellings,
        Goal::Mines,
        Goal::Transport {
            artifact: BOOK,
            town,
        },
    ] {
        setup.victory = special(goal);
        assert_eq!(check(&setup, &rules), Ok(()), "{goal:?}");
    }
    setup.victory = Victory::Standard;
    for loss in [
        Loss::Standard,
        Loss::Town(town),
        Loss::Hero(Some(0)),
        Loss::Hero(None),
        Loss::Time { days: 84 },
    ] {
        setup.loss = loss;
        assert_eq!(check(&setup, &rules), Ok(()), "{loss:?}");
    }
    // The setup's conditions do not change the game built so far (the settling is T10a2's).
    setup.victory = special(Goal::Capture(other));
    setup.loss = Loss::Time { days: 84 };
    let built = GameState::new(&rules, &setup, 3).unwrap();
    let standard = GameState::new(&rules, &with_monster(&rules), 3).unwrap();
    assert_eq!(built.state_hash(), standard.state_hash());
}

// covers: GAM-VIC-001
#[test]
fn a_condition_naming_what_the_game_lacks_is_refused() {
    let rules = towns_rules();
    let base = with_monster(&rules);
    let (missing_town, missing_hero) = (TownId::new(2), Some(2));
    for goal in [
        Goal::Artifact(ArtifactTypeId::from_raw(999)),
        Goal::Creatures {
            creature: CreatureTypeId::from_raw(999),
            count: 1,
        },
        Goal::Resources {
            resource: ResourceId::from_raw(1),
            amount: 1,
        },
        Goal::Upgrade {
            town: missing_town,
            hall: 0,
            fort: 0,
        },
        Goal::Grail {
            town: Some(missing_town),
        },
        Goal::Hero(missing_hero),
        Goal::Capture(missing_town),
        // A town's object, and an index past the objects.
        Goal::Monster(Some(0)),
        Goal::Monster(Some(3)),
        Goal::Transport {
            artifact: ArtifactTypeId::from_raw(999),
            town: TownId::new(0),
        },
        Goal::Transport {
            artifact: BOOK,
            town: missing_town,
        },
    ] {
        let setup = GameSetup {
            victory: special(goal),
            ..base.clone()
        };
        assert_eq!(
            check(&setup, &rules),
            Err(GameSetupError::Condition),
            "{goal:?}"
        );
    }
    for loss in [Loss::Town(missing_town), Loss::Hero(missing_hero)] {
        let setup = GameSetup {
            loss,
            ..base.clone()
        };
        assert_eq!(
            check(&setup, &rules),
            Err(GameSetupError::Condition),
            "{loss:?}"
        );
    }
    // The build refuses it, after the banned sets and before the towns and the draws.
    let setup = GameSetup {
        loss: Loss::Town(missing_town),
        ..base
    };
    assert_eq!(
        GameState::new(&rules, &setup, 0).map(drop),
        Err(GameSetupError::Condition)
    );
    assert_eq!(setup.validate(&rules), Err(GameSetupError::Condition));
    assert_eq!(
        GameSetupError::Condition.to_string(),
        "the scenario's conditions name what the game does not have"
    );
}
