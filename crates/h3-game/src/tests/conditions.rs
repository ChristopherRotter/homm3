//! Tests of the scenario's conditions in the setup (E10 T10a1; GAM-VIC-001; increment 2's design
//! note `E10-design.md` §22, §24): the setup's check accepts every goal and loss naming what the
//! game has and refuses one naming an artifact, creature or resource not the ruleset's, a town
//! past the setup's, a hero past its placed heroes or a monster that is no wandering monster;
//! the build refuses such a setup before anything is drawn. Since E10 T10a2 (§24, §25) the build
//! settles them (the standard flag, the drops, the victory's artifact out of the draws) and the
//! state keeps and hashes them with their latches; since T10a2b every viewer sees them, a hero by
//! its type and a goal's monster by nothing.

use h3_adventure::{Holds, MonsterSetup, ObjectSetup, Scenery, TileMask};
use h3_content::{HeroTypeId, ResourceId};
use h3_contracts::TownId;
use h3_kernel::hash::hash_of;

use super::markets::market_rules;
use super::rewards::reward_at;
use super::*;
use crate::conditions::{Conditions, check, victory_artifact, view};
use crate::town::tests::{towns_rules, towns_setup};
use crate::{ConditionsView, GoalView, LossView, VictoryView};

const GOLD: ResourceId = ResourceId::from_raw(0);
pub(super) const BOOK: ArtifactTypeId = ArtifactTypeId::from_raw(0);
pub(super) const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// [`towns_setup`] (two towns, red's hero 0 and blue's hero 1, the towns' objects 0 and 1) with a
/// wandering monster as the static map's object 2.
pub(super) fn with_monster(rules: &GameRuleset) -> GameSetup {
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
        class: 0,
        holds: Holds::Nothing,
        owner: None,
    });
    setup
}

pub(super) fn special(goal: Goal) -> Victory {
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
        Goal::Hero(Some(HeroId::new(1))),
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
        Loss::Hero(Some(HeroId::new(0))),
        Loss::Hero(None),
        Loss::Time { days: 84 },
    ] {
        setup.loss = loss;
        assert_eq!(check(&setup, &rules), Ok(()), "{loss:?}");
    }
    // Since E10 T10a2 the state keeps them (a capture of a town no human's team owns: blue a
    // computer) and its hash covers them.
    setup.players[1].human = false;
    setup.victory = special(Goal::Capture(other));
    setup.loss = Loss::Time { days: 84 };
    let built = GameState::new(&rules, &setup, 3).unwrap();
    assert_eq!((built.victory(), built.loss()), (setup.victory, setup.loss));
    let mut standard = with_monster(&rules);
    standard.players[1].human = false;
    let standard = GameState::new(&rules, &standard, 3).unwrap();
    assert_eq!(
        (standard.victory(), standard.loss()),
        (Victory::Standard, Loss::Standard)
    );
    assert_ne!(built.state_hash(), standard.state_hash());
}

// covers: GAM-VIC-001
#[test]
fn a_condition_naming_what_the_game_lacks_is_refused() {
    let rules = towns_rules();
    let base = with_monster(&rules);
    let (missing_town, missing_hero) = (TownId::new(2), Some(HeroId::new(2)));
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

/// The victory and the loss [`GameState::new`] settles `setup`'s to (E10 T10a2).
fn settled(rules: &GameRuleset, setup: &GameSetup) -> (Victory, Loss) {
    let state = GameState::new(rules, setup, 5).unwrap();
    (state.victory(), state.loss())
}

/// [`with_monster`] with red's and blue's human flags and teams.
fn seated(rules: &GameRuleset, red: (bool, u8), blue: (bool, u8)) -> GameSetup {
    let mut setup = with_monster(rules);
    (setup.players[0].human, setup.players[0].team) = red;
    (setup.players[1].human, setup.players[1].team) = blue;
    setup
}

// covers: GAM-VIC-002
#[test]
fn the_build_rewrites_the_standard_flag_of_goals_0_4_5_and_10() {
    let rules = towns_rules();
    let flag = |setup: &GameSetup, goal: Goal, standard_also: bool| {
        let setup = GameSetup {
            victory: Victory::Special {
                goal,
                standard_also,
                computers_too: true,
            },
            ..setup.clone()
        };
        match settled(&rules, &setup).0 {
            Victory::Special {
                goal: kept,
                standard_also,
                computers_too: true,
            } if kept == goal => standard_also,
            other => panic!("{goal:?}: {other:?}"),
        }
    };
    // Two players (blue a computer, so goal 5's hero is kept): goals 0, 4 and 10 set it, goal 5
    // sets it, the others keep the map's.
    let two = seated(&rules, (true, 0), (false, 1));
    let town = TownId::new(0);
    for goal in [
        Goal::Artifact(BOOK),
        Goal::Grail { town: None },
        Goal::Transport {
            artifact: BOOK,
            town,
        },
        Goal::Hero(Some(HeroId::new(1))),
    ] {
        assert!(flag(&two, goal, false), "{goal:?}");
        assert!(flag(&two, goal, true), "{goal:?}");
    }
    for goal in [Goal::Dwellings, Goal::Mines, Goal::Monster(Some(2))] {
        assert!(!flag(&two, goal, false), "{goal:?}");
        assert!(flag(&two, goal, true), "{goal:?}");
    }
    // One player alone (D-87, the original's): goals 0, 4 and 10 clear it.
    let mut one = setup();
    one.players.truncate(1);
    one.heroes.truncate(1);
    for goal in [Goal::Artifact(BOOK), Goal::Grail { town: None }] {
        assert!(!flag(&one, goal, true), "{goal:?}");
    }
    assert!(!flag(&one, Goal::Mines, false));
    assert!(flag(&one, Goal::Mines, true));
}

// covers: GAM-VIC-001
#[test]
fn the_build_drops_the_goals_and_losses_the_original_drops() {
    let rules = towns_rules();
    let (red_town, blue_town) = (TownId::new(0), TownId::new(1));
    let (red_hero, blue_hero) = (Some(HeroId::new(0)), Some(HeroId::new(1)));
    let victory = |setup: &GameSetup, goal| {
        let setup = GameSetup {
            victory: special(goal),
            ..setup.clone()
        };
        settled(&rules, &setup).0 == special(goal)
    };
    let loss = |setup: &GameSetup, loss| {
        let setup = GameSetup {
            loss,
            ..setup.clone()
        };
        settled(&rules, &setup).1 == loss
    };
    let humans = seated(&rules, (true, 0), (true, 1));
    let computer = seated(&rules, (true, 0), (false, 1));
    // Red and blue allied (blue a computer on red's team), and both humans on one team.
    let allied = seated(&rules, (true, 0), (false, 0));
    let one_team = seated(&rules, (true, 0), (true, 0));
    // A-59 fixed (`ADV-QUIRK-63`): red human on team 1, blue a computer on team 0. The original
    // compares red's team 1 with blue's colour 1 and drops goal 5; the owner's team holds no human.
    let crossed = seated(&rules, (true, 1), (false, 0));

    // Goal 5: dropped for no hero or a hero whose owner's team holds a human.
    assert!(!victory(&computer, Goal::Hero(None)));
    assert!(!victory(&humans, Goal::Hero(blue_hero)));
    assert!(!victory(&allied, Goal::Hero(blue_hero)));
    assert!(!victory(&computer, Goal::Hero(red_hero)));
    assert!(victory(&computer, Goal::Hero(blue_hero)));
    assert!(victory(&crossed, Goal::Hero(blue_hero)));
    // Goal 7: dropped when the tile names no monster.
    assert!(!victory(&humans, Goal::Monster(None)));
    assert!(victory(&humans, Goal::Monster(Some(2))));
    // Goal 6: dropped when the town's owner's team holds a human.
    assert!(!victory(&humans, Goal::Capture(blue_town)));
    assert!(!victory(&allied, Goal::Capture(blue_town)));
    assert!(victory(&computer, Goal::Capture(blue_town)));
    // The other goals are never dropped.
    assert!(victory(&humans, Goal::Mines));

    // Loss 1: dropped for no hero, two human teams or an owner's team without a human.
    assert!(!loss(&computer, Loss::Hero(None)));
    assert!(!loss(&humans, Loss::Hero(red_hero)));
    assert!(!loss(&computer, Loss::Hero(blue_hero)));
    assert!(loss(&computer, Loss::Hero(red_hero)));
    assert!(loss(&allied, Loss::Hero(blue_hero)));
    assert!(loss(&one_team, Loss::Hero(blue_hero)));
    // Loss 0: dropped for two human teams or an owner's team without a human.
    assert!(!loss(&humans, Loss::Town(red_town)));
    assert!(!loss(&computer, Loss::Town(blue_town)));
    assert!(loss(&computer, Loss::Town(red_town)));
    assert!(loss(&one_team, Loss::Town(blue_town)));
    // The time is never dropped.
    assert!(loss(&humans, Loss::Time { days: 112 }));
}

// covers: GAM-VIC-001
#[test]
fn an_unowned_town_drops_the_town_loss_and_keeps_the_capture() {
    let rules = towns_rules();
    let mut setup = seated(&rules, (true, 0), (false, 1));
    setup.map.objects[1].owner = None;
    setup.victory = special(Goal::Capture(TownId::new(1)));
    setup.loss = Loss::Town(TownId::new(1));
    assert_eq!(settled(&rules, &setup), (setup.victory, Loss::Standard));
}

// covers: GAM-VIC-016
#[test]
fn no_draw_of_the_build_gives_the_victorys_artifact() {
    let rules = market_rules();
    let ring = rules.core().artifact_by_key("t:ring").unwrap();
    // A Black Market stocking a treasure: the ring, the core's only one.
    let stock = |victory: Victory, banned: &[ArtifactTypeId]| {
        let mut setup = setup();
        setup.map.objects = vec![reward_at(&rules, "t:black", Holds::Nothing)];
        setup.victory = victory;
        setup.banned_artifacts = banned.to_vec();
        let state = GameState::new(&rules, &setup, 7).unwrap();
        let stock = state.adventure().map().objects()[0].resolved.stock();
        stock.to_vec()
    };
    assert_eq!(stock(Victory::Standard, &[]), [ring]);
    let goal = special(Goal::Artifact(ring));
    assert!(!stock(goal, &[]).contains(&ring));
    assert_eq!(stock(goal, &[ring]), stock(goal, &[]));
    assert_eq!(stock(Victory::Standard, &[ring]), stock(goal, &[]));
    // Goals 0 and 10 name one; the others none.
    let town = TownId::new(0);
    let transport = special(Goal::Transport {
        artifact: ring,
        town,
    });
    assert_eq!(victory_artifact(transport), Some(ring));
    assert_eq!(victory_artifact(goal), Some(ring));
    assert_eq!(victory_artifact(special(Goal::Mines)), None);
    assert_eq!(victory_artifact(Victory::Standard), None);
}

// covers: GAM-VIC-001
#[test]
fn every_settled_condition_and_latch_hashes_apart() {
    let town = TownId::new(1);
    let hero = HeroId::new(1);
    let goals = [
        Goal::Artifact(BOOK),
        Goal::Creatures {
            creature: GOG,
            count: 500,
        },
        Goal::Resources {
            resource: GOLD,
            amount: 500,
        },
        Goal::Upgrade {
            town,
            hall: 1,
            fort: 2,
        },
        Goal::Grail { town: None },
        Goal::Grail { town: Some(town) },
        Goal::Hero(None),
        Goal::Hero(Some(hero)),
        Goal::Capture(town),
        Goal::Monster(None),
        Goal::Monster(Some(1)),
        Goal::Dwellings,
        Goal::Mines,
        Goal::Transport {
            artifact: BOOK,
            town,
        },
    ];
    let mut victories = vec![Victory::Standard];
    for goal in goals {
        for (standard_also, computers_too) in [(false, false), (true, false), (false, true)] {
            victories.push(Victory::Special {
                goal,
                standard_also,
                computers_too,
            });
        }
    }
    let losses = [
        Loss::Standard,
        Loss::Town(town),
        Loss::Hero(None),
        Loss::Hero(Some(hero)),
        Loss::Time { days: 1 },
    ];
    let latches = [None, Some(PlayerId::new(0)), Some(PlayerId::new(1))];
    let mut hashes = Vec::new();
    for victory in victories {
        hashes.push(hash_of(&Conditions {
            victory,
            ..Conditions::default()
        }));
    }
    for loss in losses.into_iter().skip(1) {
        hashes.push(hash_of(&Conditions {
            loss,
            ..Conditions::default()
        }));
    }
    for (victory_met, loss_met) in latches.into_iter().flat_map(|v| latches.map(|l| (v, l))) {
        if (victory_met, loss_met) != (None, None) {
            hashes.push(hash_of(&Conditions {
                victory_met,
                loss_met,
                ..Conditions::default()
            }));
        }
    }
    let count = hashes.len();
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), count);
}

// covers: GAM-VIC-001
#[test]
fn the_view_names_every_goal_and_loss_as_settled_a_hero_by_its_type_a_monster_by_nothing() {
    let town = TownId::new(1);
    let hero = HeroId::new(1);
    let ninth = HeroTypeId::from_raw(9);
    // Hero 1 is of type 9; no other hero has a type.
    let hero_type = |h: HeroId| (h == hero).then_some(ninth);
    let goals = [
        (Goal::Artifact(BOOK), GoalView::Artifact(BOOK)),
        (
            Goal::Creatures {
                creature: GOG,
                count: 500,
            },
            GoalView::Creatures {
                creature: GOG,
                count: 500,
            },
        ),
        (
            Goal::Resources {
                resource: GOLD,
                amount: 50,
            },
            GoalView::Resources {
                resource: GOLD,
                amount: 50,
            },
        ),
        (
            Goal::Upgrade {
                town,
                hall: 2,
                fort: 1,
            },
            GoalView::Upgrade {
                town,
                hall: 2,
                fort: 1,
            },
        ),
        (Goal::Grail { town: None }, GoalView::Grail { town: None }),
        (
            Goal::Grail { town: Some(town) },
            GoalView::Grail { town: Some(town) },
        ),
        (Goal::Hero(Some(hero)), GoalView::Hero(Some(ninth))),
        (Goal::Hero(None), GoalView::Hero(None)),
        (Goal::Capture(town), GoalView::Capture(town)),
        (Goal::Monster(Some(2)), GoalView::Monster),
        (Goal::Monster(None), GoalView::Monster),
        (Goal::Dwellings, GoalView::Dwellings),
        (Goal::Mines, GoalView::Mines),
        (
            Goal::Transport {
                artifact: BOOK,
                town,
            },
            GoalView::Transport {
                artifact: BOOK,
                town,
            },
        ),
    ];
    for (goal, seen) in goals {
        for (standard_also, computers_too) in [(true, false), (false, true)] {
            let victory = Victory::Special {
                goal,
                standard_also,
                computers_too,
            };
            assert_eq!(
                view(victory, Loss::Standard, hero_type),
                ConditionsView {
                    victory: VictoryView::Special {
                        goal: seen,
                        standard_also,
                        computers_too,
                    },
                    loss: LossView::Standard,
                },
                "{goal:?}"
            );
        }
    }
    let losses = [
        (Loss::Standard, LossView::Standard),
        (Loss::Town(town), LossView::Town(town)),
        (Loss::Hero(Some(hero)), LossView::Hero(Some(ninth))),
        (Loss::Hero(None), LossView::Hero(None)),
        (Loss::Time { days: 60 }, LossView::Time { days: 60 }),
    ];
    for (loss, seen) in losses {
        assert_eq!(
            view(Victory::Standard, loss, hero_type),
            ConditionsView {
                victory: VictoryView::Standard,
                loss: seen,
            },
            "{loss:?}"
        );
    }
}

// covers: GAM-VIC-001
#[test]
fn every_viewer_sees_the_settled_conditions_the_heroes_by_their_types() {
    let rules = towns_rules();
    let observed = |setup: &GameSetup| {
        let state = GameState::new(&rules, setup, 5).unwrap();
        world::holds(&state, &rules);
        let types = [0, 1].map(|h| state.hero(HeroId::new(h)).map(|d| d.hero_type));
        let views = [0, 1].map(|p| observe(&state, &rules, Viewer::Player(PlayerId::new(p))));
        assert_eq!(views[0].conditions, views[1].conditions);
        (views[0].conditions, types)
    };
    // The standard ones by default.
    let standard = observed(&towns_setup(&rules)).0;
    assert_eq!(standard, ConditionsView::default());
    // Red human, blue a computer: blue's hero is the goal (its standard flag set by the build,
    // GAM-VIC-002), red's the loss; both kept, each named by its type.
    let setup = GameSetup {
        victory: Victory::Special {
            goal: Goal::Hero(Some(HeroId::new(1))),
            standard_also: false,
            computers_too: true,
        },
        loss: Loss::Hero(Some(HeroId::new(0))),
        ..seated(&rules, (true, 0), (false, 1))
    };
    let (seen, [red, blue]) = observed(&setup);
    assert!(red.is_some() && blue.is_some());
    assert_eq!(
        seen,
        ConditionsView {
            victory: VictoryView::Special {
                goal: GoalView::Hero(blue),
                standard_also: true,
                computers_too: true,
            },
            loss: LossView::Hero(red),
        }
    );
    // A goal's monster by nothing; the days.
    let setup = GameSetup {
        victory: special(Goal::Monster(Some(2))),
        loss: Loss::Time { days: 30 },
        ..seated(&rules, (true, 0), (false, 1))
    };
    assert_eq!(
        observed(&setup).0,
        ConditionsView {
            victory: VictoryView::Special {
                goal: GoalView::Monster,
                standard_also: true,
                computers_too: false,
            },
            loss: LossView::Time { days: 30 },
        }
    );
}
