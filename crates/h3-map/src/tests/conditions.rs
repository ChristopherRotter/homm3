//! Tests of the scenario's conditions' import (E10 T10a1, map import v32; GAM-VIC-001; increment
//! 2's design note `E10-design.md` §23): each goal and loss with its codes the ruleset's and its
//! tile resolved (a town by its entrance, a hero by the placed hero on it after TWN-SET-010's
//! move, a monster by the wandering monster anchored on it), the flags carried, and the refusals
//! (a town condition naming no town, a negative count or amount, an unknown resource).

use h3_content::ResourceId;
use h3_contracts::{HeroId, TownId};
use h3_game::{Goal, Loss, Victory};

use super::import::{SOD, object, template};
use super::towns::{hero_body, town_body, town_map};
use crate::import::codes;
use crate::model::{self, Body, MonsterBody, Pos, RawMap, Version, VictoryGoal};
use crate::{ImportError, import};

/// The town map (a town anchored at (6, 4), its entrance (4, 4), red's) with a second town
/// anchored at (6, 7) (entrance (4, 7)); red's placed hero standing on (2, 1) (object at (3, 1));
/// a random hero right of the second town's entrance, moved onto it; a wandering monster (class
/// 54) anchored at (1, 6), the static map's object 2 (the heroes are not its objects).
fn conditions_map() -> RawMap {
    let mut m = town_map(Version::Sod);
    m.templates.push(template(54, &[(0, 0)], &[(0, 0)]));
    m.objects.push(object(6, 7, 1, town_body(0xFF)));
    m.objects.push(object(3, 1, 2, hero_body(0, 0)));
    m.objects.push(object(6, 7, 3, hero_body(0, 0xFF)));
    m.objects.push(object(
        1,
        6,
        5,
        Body::Monster(MonsterBody {
            identifier: None,
            count: 10,
            disposition: 3,
            treasure: None,
            never_flees: false,
            no_growth: false,
        }),
    ));
    m
}

fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

/// The victory `goal` imports with the map's two flags (standard also, computers too) set apart.
fn victory(goal: VictoryGoal) -> Result<Victory, ImportError> {
    let mut m = conditions_map();
    m.victory = model::Victory::Special {
        allow_standard: true,
        applies_to_ai: false,
        goal,
    };
    import(&m, &SOD).map(|setup| setup.victory)
}

fn goal(goal: VictoryGoal) -> Goal {
    match victory(goal) {
        Ok(Victory::Special {
            goal,
            standard_also: true,
            computers_too: false,
        }) => goal,
        other => panic!("{other:?}"),
    }
}

fn loss(loss: model::Loss) -> Result<Loss, ImportError> {
    let mut m = conditions_map();
    m.loss = loss;
    import(&m, &SOD).map(|setup| setup.loss)
}

// covers: GAM-VIC-001
#[test]
fn the_standard_conditions_import_as_such() {
    let setup = import(&conditions_map(), &SOD).unwrap();
    assert_eq!(
        (setup.victory, setup.loss),
        (Victory::Standard, Loss::Standard)
    );
    // The map as the tests below build it: the monster is the static map's object 2, the heroes
    // on (2, 1) and (4, 7).
    assert!(setup.map.objects[2].monster.is_some());
    let tiles: Vec<_> = setup.heroes.iter().map(|hero| hero.pos).collect();
    assert_eq!(
        tiles,
        [
            h3_adventure::Pos::new(2, 1, 0),
            h3_adventure::Pos::new(4, 7, 0)
        ]
    );
    setup.validate(&SOD).unwrap();
}

// covers: GAM-VIC-001
#[test]
fn each_goal_imports_with_its_codes_and_tiles_resolved() {
    let core = SOD.core();
    let artifact = |code: usize| core.artifact_by_key(codes::ARTIFACTS[code]).unwrap();
    let gold = core
        .resources()
        .iter()
        .position(|r| r.key.as_str() == "base:gold")
        .and_then(ResourceId::from_index)
        .unwrap();
    let (first, second) = (TownId::new(0), TownId::new(1));
    assert_eq!(
        goal(VictoryGoal::AcquireArtifact { artifact: 92 }),
        Goal::Artifact(artifact(92))
    );
    assert_eq!(
        goal(VictoryGoal::AccumulateCreatures {
            creature: 13,
            count: 500,
        }),
        Goal::Creatures {
            creature: core.creature_by_key("base:archangel").unwrap(),
            count: 500,
        }
    );
    assert_eq!(
        goal(VictoryGoal::AccumulateResources {
            resource: 6,
            amount: 75_000,
        }),
        Goal::Resources {
            resource: gold,
            amount: 75_000,
        }
    );
    assert_eq!(
        goal(VictoryGoal::UpgradeTown {
            pos: at(4, 7),
            hall: 2,
            castle: 1,
        }),
        Goal::Upgrade {
            town: second,
            hall: 2,
            fort: 1,
        }
    );
    // The Grail in a town, or any town (the editor's 0xFF bytes).
    assert_eq!(
        goal(VictoryGoal::BuildGrail { pos: at(4, 4) }),
        Goal::Grail { town: Some(first) }
    );
    let any = Pos {
        x: 0xFF,
        y: 0xFF,
        z: 0xFF,
    };
    assert_eq!(
        goal(VictoryGoal::BuildGrail { pos: any }),
        Goal::Grail { town: None }
    );
    // A hero by the tile it stands on, the random hero by the entrance it was moved onto (Wings
    // of War's, TWN-SET-010), none where no placed hero stands.
    assert_eq!(
        goal(VictoryGoal::DefeatHero { pos: at(2, 1) }),
        Goal::Hero(Some(HeroId::new(0)))
    );
    assert_eq!(
        goal(VictoryGoal::DefeatHero { pos: at(4, 7) }),
        Goal::Hero(Some(HeroId::new(1)))
    );
    assert_eq!(
        goal(VictoryGoal::DefeatHero { pos: at(5, 7) }),
        Goal::Hero(None)
    );
    assert_eq!(
        goal(VictoryGoal::CaptureTown { pos: at(4, 4) }),
        Goal::Capture(first)
    );
    // A monster by its anchor; none on a tile without one or on another object's anchor.
    assert_eq!(
        goal(VictoryGoal::DefeatMonster { pos: at(1, 6) }),
        Goal::Monster(Some(2))
    );
    assert_eq!(
        goal(VictoryGoal::DefeatMonster { pos: at(6, 4) }),
        Goal::Monster(None)
    );
    assert_eq!(goal(VictoryGoal::FlagDwellings), Goal::Dwellings);
    assert_eq!(goal(VictoryGoal::FlagMines), Goal::Mines);
    assert_eq!(
        goal(VictoryGoal::TransportArtifact {
            artifact: 96,
            pos: at(4, 4),
        }),
        Goal::Transport {
            artifact: artifact(96),
            town: first,
        }
    );
    // The flags as the file gives them.
    let mut m = conditions_map();
    m.victory = model::Victory::Special {
        allow_standard: false,
        applies_to_ai: true,
        goal: VictoryGoal::FlagMines,
    };
    let setup = import(&m, &SOD).unwrap();
    assert_eq!(
        setup.victory,
        Victory::Special {
            goal: Goal::Mines,
            standard_also: false,
            computers_too: true,
        }
    );
    setup.validate(&SOD).unwrap();
}

// covers: GAM-VIC-001
#[test]
fn each_loss_imports_with_its_tile_resolved() {
    assert_eq!(
        loss(model::Loss::LoseTown { pos: at(4, 7) }),
        Ok(Loss::Town(TownId::new(1)))
    );
    assert_eq!(
        loss(model::Loss::LoseHero { pos: at(2, 1) }),
        Ok(Loss::Hero(Some(HeroId::new(0))))
    );
    assert_eq!(
        loss(model::Loss::LoseHero { pos: at(3, 1) }),
        Ok(Loss::Hero(None))
    );
    assert_eq!(
        loss(model::Loss::TimeExpires { days: 84 }),
        Ok(Loss::Time { days: 84 })
    );
}

// covers: GAM-VIC-001
#[test]
fn a_town_condition_naming_no_town_and_a_negative_amount_are_refused() {
    // The town's anchor and a free tile are no entrance.
    for pos in [at(6, 4), at(0, 0)] {
        for goal in [
            VictoryGoal::UpgradeTown {
                pos,
                hall: 0,
                castle: 0,
            },
            VictoryGoal::BuildGrail { pos },
            VictoryGoal::CaptureTown { pos },
            VictoryGoal::TransportArtifact { artifact: 5, pos },
        ] {
            assert_eq!(victory(goal), Err(ImportError::VictoryTown), "{goal:?}");
        }
        assert_eq!(
            loss(model::Loss::LoseTown { pos }),
            Err(ImportError::LossTown)
        );
    }
    assert_eq!(
        victory(VictoryGoal::AccumulateCreatures {
            creature: 13,
            count: -1,
        }),
        Err(ImportError::VictoryAmount)
    );
    assert_eq!(
        victory(VictoryGoal::AccumulateResources {
            resource: 0,
            amount: -1,
        }),
        Err(ImportError::VictoryAmount)
    );
    // Codes the format does not define, or content the ruleset lacks.
    assert_eq!(
        victory(VictoryGoal::AccumulateResources {
            resource: 7,
            amount: 1,
        }),
        Err(ImportError::UnknownCode {
            what: "resource",
            code: 7
        })
    );
    assert_eq!(
        victory(VictoryGoal::AccumulateCreatures {
            creature: 122,
            count: 1,
        }),
        Err(ImportError::UnknownCode {
            what: "creature",
            code: 122
        })
    );
    assert_eq!(
        victory(VictoryGoal::AcquireArtifact { artifact: 999 }),
        Err(ImportError::UnknownCode {
            what: "artifact",
            code: 999
        })
    );
    assert_eq!(
        victory(VictoryGoal::TransportArtifact {
            artifact: 250,
            pos: at(4, 4),
        }),
        Err(ImportError::UnknownCode {
            what: "artifact",
            code: 250
        })
    );
    for (error, text) in [
        (
            ImportError::VictoryTown,
            "the victory condition's town is no town's entrance",
        ),
        (
            ImportError::VictoryAmount,
            "the victory condition's count or amount is negative",
        ),
        (
            ImportError::LossTown,
            "the loss condition's town is no town's entrance",
        ),
    ] {
        assert_eq!(error.to_string(), text);
    }
}
