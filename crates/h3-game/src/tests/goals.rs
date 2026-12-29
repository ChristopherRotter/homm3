//! Tests of the scenario's tests at the turn's moments and the verdict (E10 T10b1a; increment 2's
//! design note `E10-design.md` §26 to §28, §30, §31): each goal of a state (0 to 4) is tested at
//! the outgoing player's turn's end, the resources goal and the time's loss also at a human's
//! turn start, each for the current player with its human test, a test met latching its player
//! and changing nothing else; the verdict reads the latches: the goal, the loss, the conquest
//! only with the standard flag (overriding the loss), then no human left.

use h3_content::ResourceId;
use h3_contracts::TownId;
use h3_heroes::{ArtifactInstance, wearing};
use h3_towns::{BuildingId, TownCommand, TownHeroChange};

use h3_kernel::hash::hash_of;

use super::*;
use crate::end::Ended;
use crate::state::Moment;
use crate::town::tests::{rules_with_adventure, town_pack, towns_core_pack, towns_setup};
use crate::{EndTown, GoalKind, HeroArtifactsSetup, LossKind};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const T0: TownId = TownId::new(0);
const T1: TownId = TownId::new(1);
const GOLD: ResourceId = ResourceId::from_raw(0);
const BOOK: ArtifactTypeId = ArtifactTypeId::from_raw(0);
const RING: ArtifactTypeId = ArtifactTypeId::from_raw(4);
/// The combination of the ring and the book (`t:set`, [`rules`]).
const SET: ArtifactTypeId = ArtifactTypeId::from_raw(5);
/// Red's town's entrance.
const ENTRANCE: Pos = Pos::new(1, 1, 0);
/// The town part's buildings ([`town_pack`]): the Town Hall (hall 2), the Capitol (hall 4), the
/// Fort (fort 1), the Castle (fort 3) and the Grail's building.
const TOWN_HALL: usize = 1;
const CAPITOL: usize = 3;
const FORT: usize = 4;
const CASTLE: usize = 6;
const GRAIL: usize = 9;

/// The towns' rules with a combination artifact, `t:set`, of the ring and the book.
fn rules() -> GameRuleset {
    let mut core = towns_core_pack(false);
    core.artifacts.push(ArtifactDef {
        parts: vec![key("t:ring"), key("t:book")],
        ..artifact("t:set", "t:ring_slot")
    });
    rules_with_adventure(core, &town_pack(false), |_| ())
}

/// [`towns_setup`] (red's town T0 and hero 0, blue's town T1 and hero 1, both human, two teams)
/// with `victory` and `loss`, then `edit`, built.
fn game(
    rules: &GameRuleset,
    victory: Victory,
    loss: Loss,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut setup = towns_setup(rules);
    (setup.victory, setup.loss) = (victory, loss);
    edit(&mut setup);
    GameState::new(rules, &setup, 3).unwrap_or_else(|e| panic!("{e:?}"))
}

fn special(goal: Goal, standard_also: bool, computers_too: bool) -> Victory {
    Victory::Special {
        goal,
        standard_also,
        computers_too,
    }
}

/// `moment`'s tests for `player`, the latches after: a test changes nothing but its latch.
fn tested(
    game: &mut GameState,
    rules: &GameRuleset,
    moment: Moment,
    player: PlayerId,
) -> (Option<PlayerId>, Option<PlayerId>) {
    let before = game.clone();
    game.moment(rules, moment, player);
    let latches = game.latches();
    let mut unlatched = game.clone();
    let (victory, loss) = before.latches();
    unlatched.set_latches(victory, loss);
    assert_eq!(unlatched, before, "a test changed more than its latch");
    latches
}

fn turn_end(game: &mut GameState, rules: &GameRuleset, player: PlayerId) -> Option<PlayerId> {
    tested(game, rules, Moment::TurnEnd, player).0
}

/// `player`'s command, its events.
fn play(
    game: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    command: GameCommand,
) -> Vec<GameEvent> {
    let mut events = Vec::new();
    apply(game, rules, Actor::Player(player), command, &mut events).unwrap();
    events
}

/// The check run directly, as after a command.
fn checked(game: &mut GameState, rules: &GameRuleset) -> Option<GameResult> {
    game.check_end(rules, &mut Vec::new());
    game.result()
}

fn build(game: &mut GameState, rules: &GameRuleset, town: TownId, building: usize) {
    let id = BuildingId::from_index(building).unwrap();
    (game.towns_mut()).build(town, id, rules.towns(), rules.core(), false);
}

fn held(artifact: ArtifactTypeId) -> ArtifactInstance {
    ArtifactInstance::from(artifact)
}

// covers: GAM-VIC-004, GAM-VIC-003
#[test]
fn the_artifact_goal_is_met_by_a_hero_holding_it_or_every_part_of_its_set() {
    let rules = rules();
    let goal = |artifact| special(Goal::Artifact(artifact), true, false);
    // Worn or in the backpack, by the current player's hero only.
    let mut worn = game(&rules, goal(RING), Loss::Standard, |setup| {
        setup.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
            worn: wearing(rules.core(), &[held(RING)]),
            backpack: vec![],
        });
    });
    assert_eq!(turn_end(&mut worn.clone(), &rules, BLUE), None);
    assert_eq!(turn_end(&mut worn, &rules, RED), Some(RED));
    let mut carried = game(&rules, goal(RING), Loss::Standard, |_| ());
    assert_eq!(turn_end(&mut carried.clone(), &rules, RED), None);
    carried.set_backpack(HeroId::new(0), vec![held(BOOK), held(RING)]);
    assert_eq!(turn_end(&mut carried, &rules, RED), Some(RED));
    // A combination: itself, or one hero holding every part; parts on two heroes are not.
    let second = |setup: &mut GameSetup| setup.heroes.push(bystander(RED, Pos::new(0, 3, 0)));
    let mut parts = game(&rules, goal(SET), Loss::Standard, second);
    parts.set_backpack(HeroId::new(0), vec![held(RING)]);
    parts.set_backpack(HeroId::new(2), vec![held(BOOK)]);
    assert_eq!(turn_end(&mut parts.clone(), &rules, RED), None);
    parts.set_backpack(HeroId::new(0), vec![held(RING), held(BOOK)]);
    assert_eq!(turn_end(&mut parts.clone(), &rules, RED), Some(RED));
    parts.set_backpack(HeroId::new(0), vec![held(SET)]);
    assert_eq!(turn_end(&mut parts, &rules, RED), Some(RED));
    // A garrison hero holds it too.
    let mut garrison = game(&rules, goal(RING), Loss::Standard, |setup| {
        setup.heroes[0].pos = ENTRANCE;
    });
    let enter = TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    };
    play(&mut garrison, &rules, RED, GameCommand::Town(enter));
    garrison.set_backpack(HeroId::new(0), vec![held(RING)]);
    assert!(garrison.adventure().town_hero(T0).is_some());
    assert_eq!(turn_end(&mut garrison, &rules, RED), Some(RED));
    // The human test (A-61 accepted, `ADV-QUIRK-65`): a computer's team counts only with the
    // flag; a computer with a human ally counts.
    let held_by = |human: bool, computers_too: bool, ally: bool| {
        let mut game = game(
            &rules,
            special(Goal::Artifact(RING), true, computers_too),
            Loss::Standard,
            |setup| {
                setup.players[0].human = human;
                if ally {
                    setup.players[1].team = 0;
                }
            },
        );
        game.set_backpack(HeroId::new(0), vec![held(RING)]);
        turn_end(&mut game, &rules, RED)
    };
    assert_eq!(held_by(false, false, false), None);
    assert_eq!(held_by(false, true, false), Some(RED));
    assert_eq!(held_by(false, false, true), Some(RED));
}

// covers: GAM-VIC-005
#[test]
fn the_creatures_goal_counts_each_army_once_a_garrison_hero_s_in_its_town() {
    let rules = rules();
    let creatures = |count| {
        special(
            Goal::Creatures {
                creature: IMP,
                count,
            },
            true,
            false,
        )
    };
    let three_imps = vec![ArmyStack {
        slot: 0,
        creature: IMP,
        count: 3,
    }];
    let counted = |count, enter: bool| {
        let mut game = game(&rules, creatures(count), Loss::Standard, |setup| {
            setup.heroes[0].pos = ENTRANCE;
        });
        let (adventure, _) = game.adventure_with_heroes();
        adventure.set_town_garrison(T0, three_imps.clone());
        if enter {
            let enter = TownCommand::Heroes {
                town: T0,
                change: TownHeroChange::Enter,
            };
            play(&mut game, &rules, RED, GameCommand::Town(enter));
            assert_eq!(game.adventure().upper_bar(T0)[0].count, 12);
        }
        turn_end(&mut game, &rules, RED)
    };
    // Red's hero's nine imps and the town's three; blue's army never counts for red.
    assert_eq!(counted(12, false), Some(RED));
    assert_eq!(counted(13, false), None);
    // In the garrison the hero's twelve count once, in the town's bar, as in the original (batch
    // GAM-2 row 1: the garrison hero leaves the hero list; A-60 refuted, E10 T11).
    assert_eq!(counted(12, true), Some(RED));
    assert_eq!(counted(13, true), None);
}

// covers: GAM-VIC-006, GAM-VIC-003
#[test]
fn the_resources_goal_is_tested_at_the_turns_end_and_a_humans_turn_start() {
    let rules = rules();
    let goal = special(
        Goal::Resources {
            resource: GOLD,
            amount: 1_000,
        },
        true,
        false,
    );
    let mut game = game(&rules, goal, Loss::Standard, |_| ());
    game.set_resource(BLUE, GOLD, 999);
    game.set_resource(RED, GOLD, 999);
    assert_eq!(turn_end(&mut game.clone(), &rules, RED), None);
    game.set_resource(RED, GOLD, 1_000);
    let start = tested(&mut game.clone(), &rules, Moment::HumanTurnStart, RED);
    assert_eq!(start, (Some(RED), None));
    assert_eq!(turn_end(&mut game.clone(), &rules, BLUE), None);
    // A defeated player tests nothing.
    game.set_defeated(
        RED,
        Some(Defeat {
            day: 1,
            why: DefeatReason::NoHeroNoTown,
        }),
    );
    assert_eq!(turn_end(&mut game, &rules, RED), None);
}

// covers: GAM-VIC-006, GAM-VIC-015
#[test]
fn a_goal_met_at_the_turns_end_ends_the_game_its_players_team_the_winner() {
    let rules = rules();
    let goal = special(
        Goal::Resources {
            resource: GOLD,
            amount: 1_000,
        },
        true,
        false,
    );
    let mut won = game(&rules, goal, Loss::Standard, |_| ());
    won.set_resource(RED, GOLD, 1_000);
    won.set_resource(BLUE, GOLD, 0);
    let events = play(&mut won, &rules, RED, GameCommand::EndTurn);
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Goal {
            goal: GoalKind::Resources,
            player: RED,
        },
    };
    assert_eq!(won.result(), Some(result));
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
    assert_eq!(won.latches(), (None, None));
    // Met during the other's turn, the human's turn start finds it, before its timed events.
    let mut started = game(&rules, goal, Loss::Standard, |_| ());
    started.set_resource(RED, GOLD, 0);
    started.set_resource(BLUE, GOLD, 0);
    play(&mut started, &rules, RED, GameCommand::EndTurn);
    assert_eq!(started.result(), None);
    started.set_resource(RED, GOLD, 5_000);
    let events = play(&mut started, &rules, BLUE, GameCommand::EndTurn);
    assert_eq!(started.result(), Some(result));
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
    // A computer's goal with the flag: its team wins, its turn start tests nothing.
    let computers = special(
        Goal::Resources {
            resource: GOLD,
            amount: 1_000,
        },
        true,
        true,
    );
    let mut lost = game(&rules, computers, Loss::Standard, |setup| {
        setup.players[1].human = false;
    });
    lost.set_resource(RED, GOLD, 0);
    lost.set_resource(BLUE, GOLD, 1_000);
    play(&mut lost, &rules, RED, GameCommand::EndTurn);
    assert_eq!(lost.result(), None);
    play(&mut lost, &rules, BLUE, GameCommand::EndTurn);
    let blue = EndReason::Goal {
        goal: GoalKind::Resources,
        player: BLUE,
    };
    assert_eq!(
        lost.result().map(|r| (r.winner, r.why)),
        Some((Some(1), blue))
    );
}

// covers: GAM-VIC-007
#[test]
fn the_upgrade_goal_is_met_by_the_towns_owner_with_its_hall_and_fort() {
    let rules = rules();
    let upgrade = |town, hall, fort| special(Goal::Upgrade { town, hall, fort }, true, false);
    // The Town Hall and the Castle in red's town.
    let mut game0 = game(&rules, upgrade(T0, 0, 2), Loss::Standard, |_| ());
    build(&mut game0, &rules, T0, TOWN_HALL);
    assert_eq!(turn_end(&mut game0.clone(), &rules, RED), None);
    build(&mut game0, &rules, T0, CASTLE);
    assert_eq!(turn_end(&mut game0, &rules, RED), Some(RED));
    // A code past the Capitol is never met.
    for (hall, fort) in [(3, 0), (0, 3)] {
        let mut never = game(&rules, upgrade(T0, hall, fort), Loss::Standard, |_| ());
        for building in [TOWN_HALL, 2, CAPITOL, FORT, 5, CASTLE] {
            build(&mut never, &rules, T0, building);
        }
        assert_eq!(turn_end(&mut never, &rules, RED), None);
    }
    // No human test: blue's town, red's turn's end, met by blue, a computer.
    let mut blues = game(&rules, upgrade(T1, 2, 0), Loss::Standard, |setup| {
        setup.players[1].human = false;
    });
    build(&mut blues, &rules, T1, CAPITOL);
    build(&mut blues, &rules, T1, FORT);
    assert_eq!(turn_end(&mut blues.clone(), &rules, RED), Some(BLUE));
    play(&mut blues, &rules, RED, GameCommand::EndTurn);
    let why = EndReason::Goal {
        goal: GoalKind::Upgrade,
        player: BLUE,
    };
    assert_eq!(
        blues.result().map(|r| (r.winner, r.why)),
        Some((Some(1), why))
    );
    // An unowned town is never met.
    let mut neutral = game(&rules, upgrade(T1, 2, 0), Loss::Standard, |setup| {
        setup.map.objects[1].owner = None;
    });
    build(&mut neutral, &rules, T1, CAPITOL);
    build(&mut neutral, &rules, T1, FORT);
    assert_eq!(turn_end(&mut neutral, &rules, RED), None);
}

// covers: GAM-VIC-008
#[test]
fn the_grail_goal_is_met_by_a_town_of_the_current_players_team() {
    let rules = rules();
    let grail = |town| special(Goal::Grail { town }, true, false);
    let mut any = game(&rules, grail(None), Loss::Standard, |_| ());
    assert_eq!(turn_end(&mut any.clone(), &rules, RED), None);
    build(&mut any, &rules, T0, GRAIL);
    assert_eq!(turn_end(&mut any.clone(), &rules, RED), Some(RED));
    assert_eq!(turn_end(&mut any, &rules, BLUE), None);
    let mut named = game(&rules, grail(Some(T1)), Loss::Standard, |_| ());
    build(&mut named, &rules, T0, GRAIL);
    assert_eq!(turn_end(&mut named, &rules, RED), None);
    // An ally's town: met by its owner at red's turn's end.
    let mut allied = game(&rules, grail(Some(T1)), Loss::Standard, |setup| {
        setup.players[1].team = 0;
    });
    build(&mut allied, &rules, T1, GRAIL);
    assert_eq!(turn_end(&mut allied, &rules, RED), Some(BLUE));
}

// covers: GAM-VIC-007, GAM-VIC-008
#[test]
fn the_town_goals_are_tested_at_a_build_the_grail_goal_at_the_grails_alone() {
    let rules = rules();
    let upgrade = special(
        Goal::Upgrade {
            town: T0,
            hall: 0,
            fort: 0,
        },
        true,
        false,
    );
    // The Fort stands; the Town Hall's build command meets the goal and ends the game at once.
    let mut game0 = game(&rules, upgrade, Loss::Standard, |_| ());
    build(&mut game0, &rules, T0, FORT);
    game0.set_resource(RED, GOLD, 100_000);
    let hall = BuildingId::from_index(TOWN_HALL).unwrap();
    let command = GameCommand::Town(TownCommand::Build {
        town: T0,
        building: hall,
    });
    play(&mut game0, &rules, RED, command);
    let why = EndReason::Goal {
        goal: GoalKind::Upgrade,
        player: RED,
    };
    assert_eq!(game0.result().map(|r| r.why), Some(why));
    // The Grail's goal: only the Grail's build, or the turn's end.
    let built = |building: usize| Moment::Built {
        town: T0,
        building: BuildingId::from_index(building).unwrap(),
    };
    let mut grail = game(
        &rules,
        special(Goal::Grail { town: None }, true, false),
        Loss::Standard,
        |_| (),
    );
    build(&mut grail, &rules, T0, GRAIL);
    assert_eq!(
        tested(&mut grail.clone(), &rules, built(TOWN_HALL), RED).0,
        None
    );
    assert_eq!(
        tested(&mut grail.clone(), &rules, Moment::Visit, RED).0,
        None
    );
    assert_eq!(tested(&mut grail, &rules, built(GRAIL), RED).0, Some(RED));
    // A build tests neither the state's other goals.
    let rich = special(
        Goal::Resources {
            resource: GOLD,
            amount: 1,
        },
        true,
        false,
    );
    let mut other = game(&rules, rich, Loss::Standard, |_| ());
    assert_eq!(tested(&mut other, &rules, built(TOWN_HALL), RED).0, None);
}

// covers: GAM-VIC-003
#[test]
fn a_human_turn_start_tests_only_the_resources_and_a_set_latch_stays() {
    let rules = rules();
    let mut game = game(
        &rules,
        special(Goal::Artifact(RING), true, false),
        Loss::Standard,
        |_| (),
    );
    game.set_backpack(HeroId::new(0), vec![held(RING)]);
    assert_eq!(
        tested(&mut game.clone(), &rules, Moment::HumanTurnStart, RED),
        (None, None)
    );
    game.set_latches(Some(BLUE), None);
    assert_eq!(turn_end(&mut game, &rules, RED), Some(BLUE));
}

// covers: GAM-LOS-003, GAM-VIC-015
#[test]
fn the_time_runs_out_at_a_humans_turn_start_past_the_days() {
    let rules = rules();
    let mut game1 = game(&rules, Victory::Standard, Loss::Time { days: 1 }, |_| ());
    assert_eq!(turn_end(&mut game1.clone(), &rules, RED), None);
    play(&mut game1, &rules, RED, GameCommand::EndTurn);
    assert_eq!(game1.result(), None);
    let events = play(&mut game1, &rules, BLUE, GameCommand::EndTurn);
    let result = GameResult {
        winner: None,
        why: EndReason::TimeOut,
    };
    assert_eq!((game1.day(), game1.result()), (2, Some(result)));
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
    // Days 0: the game's first turn tests nothing; blue's human turn start does.
    let mut game0 = game(&rules, Victory::Standard, Loss::Time { days: 0 }, |_| ());
    assert_eq!(game0.result(), None);
    play(&mut game0, &rules, RED, GameCommand::EndTurn);
    assert_eq!((game0.day(), game0.result()), (1, Some(result)));
}

// covers: GAM-VIC-015
#[test]
fn the_verdict_reads_the_goal_then_the_loss_then_the_conquest_with_the_standard() {
    let rules = rules();
    let defeated = Some(Defeat {
        day: 1,
        why: DefeatReason::NoHeroNoTown,
    });
    let resources = |standard_also| {
        special(
            Goal::Resources {
                resource: GOLD,
                amount: 50_000,
            },
            standard_also,
            false,
        )
    };
    // Red the only human: blue's computer team; a town or hero loss of red's stands.
    let computer = |setup: &mut GameSetup| setup.players[1].human = false;
    // The conquest only when the standard counts.
    for standard_also in [false, true] {
        let mut game = game(&rules, resources(standard_also), Loss::Standard, computer);
        game.set_defeated(BLUE, defeated);
        let result = checked(&mut game, &rules);
        assert_eq!(result.is_some(), standard_also);
        if let Some(result) = result {
            assert_eq!((result.winner, result.why), (Some(0), EndReason::Conquest));
        }
    }
    // A pending loss ends the game without a winner, unless the conquest overrides it.
    for conquest in [false, true] {
        let mut game = game(&rules, resources(true), Loss::Town(T0), computer);
        assert_eq!(game.loss(), Loss::Town(T0));
        game.set_latches(None, Some(RED));
        if conquest {
            game.set_defeated(BLUE, defeated);
        }
        let lost = EndReason::Lost {
            loss: LossKind::Town,
            player: RED,
        };
        let expected = if conquest {
            (Some(0), EndReason::Conquest)
        } else {
            (None, lost)
        };
        let result = checked(&mut game, &rules).unwrap();
        assert_eq!((result.winner, result.why), expected);
        assert_eq!(game.latches(), (None, None));
    }
    // A town's or hero's loss met by a team without a human is cleared.
    let mut cleared = game(&rules, resources(true), Loss::Town(T0), computer);
    cleared.set_latches(None, Some(BLUE));
    assert_eq!(checked(&mut cleared, &rules), None);
    assert_eq!(cleared.latches(), (None, None));
    let hero = game(
        &rules,
        resources(true),
        Loss::Hero(Some(HeroId::new(0))),
        computer,
    );
    for (player, ends) in [(BLUE, false), (RED, true)] {
        let mut game = hero.clone();
        game.set_latches(None, Some(player));
        let lost = EndReason::Lost {
            loss: LossKind::Hero,
            player: RED,
        };
        assert_eq!(
            checked(&mut game, &rules).map(|r| r.why),
            ends.then_some(lost)
        );
    }
    // The goal before the loss.
    let mut both = game(&rules, resources(true), Loss::Town(T0), computer);
    both.set_latches(Some(RED), Some(RED));
    let goal = EndReason::Goal {
        goal: GoalKind::Resources,
        player: RED,
    };
    assert_eq!(checked(&mut both, &rules).map(|r| r.why), Some(goal));
}

// covers: GAM-VIC-015
#[test]
fn a_hero_goal_counts_only_for_a_team_holding_a_human() {
    let rules = rules();
    let goal = special(Goal::Hero(Some(HeroId::new(1))), true, false);
    let game = game(&rules, goal, Loss::Standard, |setup| {
        setup.players[1].human = false;
    });
    assert!(matches!(
        game.victory(),
        Victory::Special {
            goal: Goal::Hero(Some(_)),
            ..
        }
    ));
    // An event's goal: no moment of the turn tests it.
    for moment in [Moment::TurnEnd, Moment::HumanTurnStart] {
        assert_eq!(tested(&mut game.clone(), &rules, moment, RED), (None, None));
    }
    // A-62 fixed (`ADV-QUIRK-66`): blue's computer team's latch is cleared, the game goes on.
    let mut blues = game.clone();
    blues.set_latches(Some(BLUE), None);
    assert_eq!(checked(&mut blues, &rules), None);
    assert_eq!(blues.latches(), (None, None));
    let mut reds = game;
    reds.set_latches(Some(RED), None);
    let why = EndReason::Goal {
        goal: GoalKind::Hero,
        player: RED,
    };
    assert_eq!(
        checked(&mut reds, &rules).map(|r| (r.winner, r.why)),
        Some((Some(0), why))
    );
}

// covers: GAM-VIC-015, GAM-END-004
#[test]
fn a_game_of_one_team_plays_on_when_the_standard_does_not_count() {
    let rules = rules();
    let one_team = |standard_also| {
        let goal = special(
            Goal::Resources {
                resource: GOLD,
                amount: 50_000,
            },
            standard_also,
            false,
        );
        game(&rules, goal, Loss::Time { days: 112 }, |setup| {
            setup.players[1].team = 0;
        })
    };
    let mut island = one_team(false);
    assert_eq!(checked(&mut island, &rules), None);
    play(&mut island, &rules, RED, GameCommand::EndTurn);
    assert_eq!(island.result(), None);
    let mut standard = one_team(true);
    let result = checked(&mut standard, &rules).unwrap();
    assert_eq!((result.winner, result.why), (Some(0), EndReason::Conquest));
}

// covers: GAM-VIC-015
#[test]
fn an_endless_game_latches_but_never_ends() {
    let rules = rules();
    let goal = special(
        Goal::Resources {
            resource: GOLD,
            amount: 1_000,
        },
        true,
        false,
    );
    let mut game = game(&rules, goal, Loss::Standard, |_| ()).endless();
    game.set_resource(RED, GOLD, 1_000);
    game.set_resource(BLUE, GOLD, 0);
    play(&mut game, &rules, RED, GameCommand::EndTurn);
    assert_eq!((game.result(), game.latches()), (None, (Some(RED), None)));
}

// covers: GAM-VIC-003
#[test]
fn a_standard_game_tests_nothing() {
    let rules = rules();
    let mut game = game(&rules, Victory::Standard, Loss::Standard, |_| ());
    game.set_resource(RED, GOLD, 1_000_000);
    let before = game.clone();
    let built = Moment::Built {
        town: T0,
        building: BuildingId::from_index(GRAIL).unwrap(),
    };
    let moments = [
        Moment::TurnEnd,
        Moment::HumanTurnStart,
        Moment::Visit,
        Moment::Event,
        built,
        Moment::DwellingOwner,
        Moment::MineOwner,
    ];
    assert!(!game.tests_visits());
    game.artifact_gained(rules.core(), RED);
    assert_eq!(game, before);
    for moment in moments {
        game.moment(&rules, moment, RED);
        // No block to write: a latch's write and its clearing change nothing either.
        game.set_latches(Some(RED), Some(RED));
        assert_eq!(game, before);
    }
}

// covers: GAM-VIC-015
#[test]
fn every_end_has_its_tag_codes_and_hash_and_the_state_keeps_it_packed() {
    let goals = [
        Goal::Artifact(RING),
        Goal::Creatures {
            creature: IMP,
            count: 1,
        },
        Goal::Resources {
            resource: GOLD,
            amount: 1,
        },
        Goal::Upgrade {
            town: T0,
            hall: 0,
            fort: 0,
        },
        Goal::Grail { town: None },
        Goal::Hero(None),
        Goal::Capture(T0),
        Goal::Monster(None),
        Goal::Dwellings,
        Goal::Mines,
        Goal::Transport {
            artifact: RING,
            town: T0,
        },
    ];
    let mut reasons = vec![
        EndReason::Conquest,
        EndReason::NoHumanLeft,
        EndReason::TimeOut,
    ];
    for (goal, code) in goals.into_iter().zip(0..) {
        let kind = goal.kind();
        assert_eq!(
            (kind.code(), GoalKind::from_code(kind.code())),
            (code, kind)
        );
        reasons
            .extend([RED, PlayerId::new(7)].map(|player| EndReason::Goal { goal: kind, player }));
    }
    for (loss, code) in [LossKind::Town, LossKind::Hero].into_iter().zip(0..) {
        assert_eq!((loss.code(), LossKind::from_code(code)), (code, loss));
        reasons.extend([BLUE, PlayerId::new(7)].map(|player| EndReason::Lost { loss, player }));
    }
    let tags: Vec<u8> = reasons[..5].iter().map(|why| why.tag()).collect();
    assert_eq!(tags, [0, 1, 4, 2, 2]);
    let lost = EndReason::Lost {
        loss: LossKind::Town,
        player: RED,
    };
    assert_eq!(lost.tag(), 3);
    // Every result packs and unpacks as it was, and hashes apart from every other.
    let mut hashes = Vec::new();
    for why in reasons {
        for winner in [None, Some(0), Some(7)] {
            let result = GameResult { winner, why };
            assert_eq!(Ended::new(result).result(), result);
            hashes.push(hash_of(&result));
        }
    }
    let count = hashes.len();
    hashes.sort_unstable();
    hashes.dedup();
    assert_eq!(hashes.len(), count);
}

/// The goals' and losses' game with blue a computer (E10 T10b2): an event's goal names blue's
/// piece (goals 5 and 6 drop a human's) and the town and hero losses stand only for a single human
/// team (D-89).
fn against_computer(rules: &GameRuleset, victory: Victory, loss: Loss) -> GameState {
    game(rules, victory, loss, |setup| setup.players[1].human = false)
}

/// The wandering monster of IMPs pushed as the static map's object 2 (after the towns' 0 and 1).
fn with_monster(rules: &GameRuleset, setup: &mut GameSetup) {
    setup.map.objects.push(h3_adventure::ObjectSetup {
        anchor: Pos::new(2, 3, 0),
        blocked: h3_adventure::TileMask::from_bits(1),
        visitable: h3_adventure::TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:monster"),
        amount: None,
        drawn: h3_adventure::TileMask::default(),
        monster: Some(h3_adventure::MonsterSetup {
            creature: Some(IMP),
            count: 5,
            disposition: 4,
            never_flees: true,
            no_growth: true,
            treasure: Vec::new(),
            artifact: None,
        }),
        guards: None,
        scenery: h3_adventure::Scenery::default(),
        class: 0,
        holds: h3_adventure::Holds::Nothing,
        owner: None,
    });
}

// covers: GAM-VIC-009, GAM-VIC-010, GAM-VIC-011, GAM-VIC-003
#[test]
fn the_event_goals_are_met_at_their_events_by_their_players() {
    let rules = rules();
    // Goal 5: blue's hero defeated, by the other side's owner, no human test (the verdict's).
    let hero = against_computer(
        &rules,
        special(Goal::Hero(Some(HeroId::new(1))), true, false),
        Loss::Standard,
    );
    let defeated = |hero, by| Moment::Defeated {
        hero: HeroId::new(hero),
        by,
    };
    assert_eq!(
        tested(&mut hero.clone(), &rules, defeated(1, RED), RED),
        (Some(RED), None)
    );
    assert_eq!(
        tested(&mut hero.clone(), &rules, defeated(1, BLUE), RED),
        (Some(BLUE), None)
    );
    assert_eq!(
        tested(&mut hero.clone(), &rules, defeated(0, BLUE), RED),
        (None, None)
    );
    let left = Moment::Left {
        hero: HeroId::new(1),
        owner: BLUE,
    };
    assert_eq!(tested(&mut hero.clone(), &rules, left, RED), (None, None));
    // Goal 6: blue's town captured, by the current player, with its human test.
    let capture = |computers_too| {
        let victory = special(Goal::Capture(T1), true, computers_too);
        against_computer(&rules, victory, Loss::Standard)
    };
    let captured = |town| Moment::Captured {
        town,
        from: Some(BLUE),
    };
    assert_eq!(
        tested(&mut capture(false), &rules, captured(T1), RED),
        (Some(RED), None)
    );
    assert_eq!(
        tested(&mut capture(false), &rules, captured(T0), RED),
        (None, None)
    );
    assert_eq!(
        tested(&mut capture(false), &rules, captured(T1), BLUE),
        (None, None)
    );
    assert_eq!(
        tested(&mut capture(true), &rules, captured(T1), BLUE),
        (Some(BLUE), None)
    );
    assert_eq!(
        tested(&mut capture(false), &rules, Moment::TurnEnd, RED),
        (None, None)
    );
    // Goal 7: the monster object gone, by the current player, no human test.
    let monster = game(
        &rules,
        special(Goal::Monster(Some(2)), true, false),
        Loss::Standard,
        |setup| {
            setup.players[1].human = false;
            with_monster(&rules, setup);
        },
    );
    let gone = |index| Moment::MonsterGone { index };
    assert_eq!(
        tested(&mut monster.clone(), &rules, gone(2), BLUE),
        (Some(BLUE), None)
    );
    assert_eq!(
        tested(&mut monster.clone(), &rules, gone(3), RED),
        (None, None)
    );
    assert_eq!(
        tested(&mut monster.clone(), &rules, Moment::Visit, RED),
        (None, None)
    );
}

// covers: GAM-VIC-014, GAM-VIC-003
#[test]
fn the_transport_goal_is_met_by_a_hero_carrying_it_into_its_own_town() {
    let rules = rules();
    let carried_by = |artifact, human: bool, computers_too: bool| {
        let victory = special(Goal::Transport { artifact, town: T0 }, true, computers_too);
        let mut game = game(&rules, victory, Loss::Standard, |setup| {
            setup.players[0].human = human;
        });
        game.set_backpack(HeroId::new(0), vec![held(RING), held(BOOK)]);
        game
    };
    let carried = |artifact, computers_too| carried_by(artifact, true, computers_too);
    let entered = |town, hero| Moment::Entered {
        town,
        hero: HeroId::new(hero),
    };
    assert_eq!(
        tested(&mut carried(RING, false), &rules, entered(T0, 0), RED),
        (Some(RED), None)
    );
    // Every part of a combination.
    assert_eq!(
        tested(&mut carried(SET, false), &rules, entered(T0, 0), RED),
        (Some(RED), None)
    );
    // Not another hero, not without it, not in another town, not in a town not its own.
    assert_eq!(
        tested(&mut carried(RING, false), &rules, entered(T0, 1), RED),
        (None, None)
    );
    let mut without = carried(RING, false);
    without.set_backpack(HeroId::new(0), vec![held(BOOK)]);
    assert_eq!(
        tested(&mut without, &rules, entered(T0, 0), RED),
        (None, None)
    );
    let elsewhere = |town| {
        let victory = special(
            Goal::Transport {
                artifact: RING,
                town,
            },
            true,
            false,
        );
        let mut game = game(&rules, victory, Loss::Standard, |_| ());
        game.set_backpack(HeroId::new(0), vec![held(RING)]);
        game
    };
    assert_eq!(
        tested(&mut elsewhere(T0), &rules, entered(T1, 0), RED),
        (None, None)
    );
    assert_eq!(
        tested(&mut elsewhere(T1), &rules, entered(T1, 0), RED),
        (None, None)
    );
    // The human test: a computer's team only with the flag.
    let computer = |computers_too| {
        let mut game = carried_by(RING, false, computers_too);
        tested(&mut game, &rules, entered(T0, 0), RED)
    };
    assert_eq!(computer(false), (None, None));
    assert_eq!(computer(true), (Some(RED), None));
    // Never at the turn's end.
    assert_eq!(
        tested(&mut carried(RING, false), &rules, Moment::TurnEnd, RED),
        (None, None)
    );
}

// covers: GAM-LOS-001, GAM-LOS-002
#[test]
fn the_town_and_hero_losses_are_met_at_their_events_for_the_former_owner() {
    let rules = rules();
    let town = against_computer(&rules, Victory::Standard, Loss::Town(T0));
    let captured = |town, from| Moment::Captured { town, from };
    assert_eq!(
        tested(&mut town.clone(), &rules, captured(T0, Some(RED)), BLUE),
        (None, Some(RED))
    );
    assert_eq!(
        tested(&mut town.clone(), &rules, captured(T0, None), BLUE),
        (None, None)
    );
    assert_eq!(
        tested(&mut town.clone(), &rules, captured(T1, Some(BLUE)), RED),
        (None, None)
    );
    let hero = against_computer(&rules, Victory::Standard, Loss::Hero(Some(HeroId::new(0))));
    let left = |hero, owner| Moment::Left {
        hero: HeroId::new(hero),
        owner,
    };
    assert_eq!(
        tested(&mut hero.clone(), &rules, left(0, RED), BLUE),
        (None, Some(RED))
    );
    assert_eq!(
        tested(&mut hero.clone(), &rules, left(1, BLUE), BLUE),
        (None, None)
    );
    let defeated = Moment::Defeated {
        hero: HeroId::new(0),
        by: BLUE,
    };
    assert_eq!(
        tested(&mut hero.clone(), &rules, defeated, BLUE),
        (None, None)
    );
    // The verdict: red's loss, no winner.
    let mut lost = hero;
    lost.moment(&rules, left(0, RED), BLUE);
    let why = EndReason::Lost {
        loss: LossKind::Hero,
        player: RED,
    };
    assert_eq!(
        checked(&mut lost, &rules).map(|r| (r.winner, r.why)),
        Some((None, why))
    );
}

// covers: GAM-VIC-009, GAM-LOS-002
#[test]
fn a_battles_moments_name_its_defeated_heroes_and_those_that_left() {
    let rules = rules();
    let (red, blue) = (HeroId::new(0), HeroId::new(1));
    let both = |game: &GameState| {
        let adventure = game.adventure();
        [red, blue].map(|id| adventure.hero(id).unwrap().clone())
    };
    let fought = against_computer(
        &rules,
        special(Goal::Hero(Some(blue)), true, false),
        Loss::Hero(Some(red)),
    );
    let [reds, blues] = both(&fought);
    let moments = |owners, heroes, left: &[h3_adventure::HeroOnMap]| {
        let mut after = fought.clone();
        after.battle_moments(&rules, (owners, heroes), left);
        after.latches()
    };
    let sides = [Some(RED), Some(BLUE)];
    let heroes = [Some(red), Some(blue)];
    // Red's attack won: blue's hero defeated by red.
    assert_eq!(
        moments(sides, heroes, core::slice::from_ref(&blues)),
        (Some(RED), None)
    );
    // Lost (or retreated, or surrendered): red's hero gone, defeated by blue.
    assert_eq!(
        moments(sides, heroes, core::slice::from_ref(&reds)),
        (None, Some(RED))
    );
    // Both lost.
    assert_eq!(
        moments(sides, heroes, &[reds.clone(), blues]),
        (Some(RED), Some(RED))
    );
    // No attacker's owner, no current player: nothing (the map's battles always have one).
    assert_eq!(
        moments([None, Some(BLUE)], heroes, core::slice::from_ref(&reds)),
        (None, None)
    );
    // A battle without a hero on the other side: no defeat, the loss all the same.
    assert_eq!(
        moments(
            [Some(RED), None],
            [Some(red), None],
            core::slice::from_ref(&reds)
        ),
        (None, Some(RED))
    );
    // A standard game tests nothing.
    let mut standard = game(&rules, Victory::Standard, Loss::Standard, |_| ());
    let before = standard.clone();
    standard.battle_moments(&rules, (sides, heroes), core::slice::from_ref(&reds));
    assert_eq!(standard, before);
}

// covers: GAM-END-007
#[test]
fn the_end_s_town_is_named_to_those_its_box_is_shown_to() {
    // E24 M8 T10: a captured town to every player, a lost one to its team, seen or not; none before
    // the end, nor for any other end.
    let rules = rules();
    let computer = |setup: &mut GameSetup| setup.players[1].human = false;
    let capture = special(Goal::Capture(T1), true, false);
    let gold = Goal::Resources {
        resource: GOLD,
        amount: 50_000,
    };
    let gold = special(gold, true, false);
    let hero = Loss::Hero(Some(HeroId::new(0)));
    let (goal, loss) = ((Some(RED), None), (None, Some(RED)));
    for (victory, lost, latches, named) in [
        (capture, Loss::Standard, goal, [Some(T1), Some(T1)]),
        (gold, Loss::Standard, goal, [None, None]),
        (gold, Loss::Town(T0), loss, [Some(T0), None]),
        (gold, hero, loss, [None, None]),
        (capture, Loss::Town(T0), (None, None), [None, None]),
    ] {
        let mut game = game(&rules, victory, lost, computer);
        assert_eq!(game.end_town(&rules, RED), None);
        game.set_latches(latches.0, latches.1);
        if latches == (None, None) {
            let why = DefeatReason::NoHeroNoTown;
            game.set_defeated(BLUE, Some(Defeat { day: 1, why }));
        }
        checked(&mut game, &rules).unwrap();
        for (player, town) in [RED, BLUE].into_iter().zip(named) {
            let name = town.map(|town| &game.towns().town_static(town).unwrap().name);
            let expected = name.map(|name| EndTown {
                name: name.text(rules.towns()).into(),
                listed: name.listed(),
            });
            assert_eq!(game.end_town(&rules, player), expected, "{latches:?}");
            let seen = observe(&game, &rules, Viewer::Player(player));
            assert_eq!(seen.end_town, expected);
        }
    }
}

// covers: GAM-VIC-010, GAM-LOS-001, GAM-LOS-002, GAM-VIC-015
#[test]
fn a_capture_tests_the_released_garrison_heros_loss_then_the_town() {
    let rules = rules();
    let red = HeroId::new(0);
    // Red's hero in its town's garrison without a stack (`TWN-QUIRK-11`), the town undefended.
    let garrisoned = |loss| {
        let mut game = game(&rules, Victory::Standard, loss, |setup| {
            setup.players[1].human = false;
            setup.heroes[0].pos = ENTRANCE;
        });
        let enter = TownCommand::Heroes {
            town: T0,
            change: TownHeroChange::Enter,
        };
        play(&mut game, &rules, RED, GameCommand::Town(enter));
        let (adventure, _) = game.adventure_with_heroes();
        adventure.end_battle(rules.core(), &[(red, Some(&[]))], &mut Vec::new());
        assert!(game.adventure().town_hero(T0).unwrap().army.is_empty());
        game
    };
    let capture = h3_adventure::AdventureOutcome {
        capture: Some(T0),
        ..Default::default()
    };
    let captured = |loss| {
        let mut game = garrisoned(loss);
        game.settle_outcome(&rules, BLUE, capture.clone(), &mut Vec::new());
        assert!(game.adventure().town_hero(T0).is_none());
        game.latches()
    };
    assert_eq!(captured(Loss::Hero(Some(red))), (None, Some(RED)));
    assert_eq!(captured(Loss::Town(T0)), (None, Some(RED)));
    assert_eq!(captured(Loss::Standard), (None, None));
    // Red's capture of blue's town meets the goal.
    let mut goal = against_computer(
        &rules,
        special(Goal::Capture(T1), true, false),
        Loss::Standard,
    );
    let outcome = h3_adventure::AdventureOutcome {
        capture: Some(T1),
        ..Default::default()
    };
    goal.settle_outcome(&rules, RED, outcome, &mut Vec::new());
    assert_eq!(goal.latches(), (Some(RED), None));
    let why = EndReason::Goal {
        goal: GoalKind::Capture,
        player: RED,
    };
    assert_eq!(
        checked(&mut goal, &rules).map(|r| (r.winner, r.why)),
        Some((Some(0), why))
    );
}

// covers: GAM-VIC-009
#[test]
fn a_battle_names_the_goals_hero_wanted_on_its_side() {
    let rules = rules();
    let (red, blue) = (HeroId::new(0), HeroId::new(1));
    let wanted = |victory| {
        let mut game = against_computer(&rules, victory, Loss::Standard);
        let adventure = game.adventure();
        let combatant = |id: HeroId| {
            let hero = adventure.hero(id).unwrap();
            h3_adventure::Combatant {
                hero: id,
                owner: hero.owner,
                army: hero.army.clone(),
                formation: hero.formation,
                tactics: hero.tactics,
            }
        };
        let start = h3_adventure::BattleStart {
            attacker: combatant(red),
            defender: h3_adventure::Defender::Hero(combatant(blue)),
            tile: adventure.hero(blue).unwrap().pos,
            terrain: TerrainId::from_raw(0),
            battlefield: None,
            background: 0,
            attacker_ground: None,
            town: None,
            newly: h3_adventure::Viewers::NONE,
        };
        game.start_battle(&rules, RED, start, &mut Vec::new());
        let state = game.battle(RED).unwrap().state();
        h3_contracts::BattleSide::BOTH
            .map(|side| h3_battle::computer::retreat_facts(state, side).wanted)
    };
    assert_eq!(
        wanted(special(Goal::Hero(Some(blue)), true, false)),
        [false, true]
    );
    assert_eq!(wanted(Victory::Standard), [false, false]);
}

// covers: GAM-LOS-002, GAM-MAN-003
#[test]
fn the_losss_hero_cannot_be_dismissed() {
    let rules = rules();
    let hero = HeroId::new(0);
    let dismiss = GameCommand::Manage(Manage::Dismiss { hero });
    let mut kept = against_computer(&rules, Victory::Standard, Loss::Hero(Some(hero)));
    assert!(
        !legal_management(&kept, &rules, Actor::Player(RED), hero)
            .contains(&Manage::Dismiss { hero })
    );
    let before = kept.clone();
    let refused = apply(
        &mut kept,
        &rules,
        Actor::Player(RED),
        dismiss.clone(),
        &mut Vec::new(),
    );
    assert_eq!(
        refused,
        Err(GameCommandError::Manage(ManageError::Critical))
    );
    assert_eq!(
        ManageError::Critical.to_string(),
        "the scenario is lost with the hero"
    );
    assert_eq!(kept, before);
    // Without the loss it may go.
    let mut free = against_computer(&rules, Victory::Standard, Loss::Standard);
    assert!(
        legal_management(&free, &rules, Actor::Player(RED), hero)
            .contains(&Manage::Dismiss { hero })
    );
    play(&mut free, &rules, RED, dismiss);
    assert!(free.adventure().hero(hero).is_none());
}
