//! Tests of the game's end in the state (E10 T4; increment 1's design note `E10-design.md` §9 to
//! §13): the check's table (elimination, the seven days), its moments (after a command, at a
//! turn's end, at a human's turn start, never at the game's first turn), a defeated player's turn
//! and commands and the turn order passing it over, the verdict and every command refused after
//! the end. A defeated player's steps are `tests` of `state/end/defeat.rs`'s.

use h3_adventure::{AdventureCommand, ObjectSetup, TileMask};
use h3_battle::Command;

use super::*;
use crate::town::tests::{towns_rules, towns_setup};
use crate::{Goal, GoalKind, Loss, Victory};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const GREEN: PlayerId = PlayerId::new(2);

/// The end's events and the turns' among `events`: the days without a town, the defeats, the
/// game's end, the turns' starts and ends, the days' starts (a defeat's steps and the rest are
/// other tests').
fn ends(events: &[GameEvent]) -> Vec<GameEvent> {
    events
        .iter()
        .filter(|e| {
            matches!(
                e,
                GameEvent::LastTownLost { .. }
                    | GameEvent::DaysLeft { .. }
                    | GameEvent::PlayerDefeated { .. }
                    | GameEvent::GameOver { .. }
                    | GameEvent::TurnStarted { .. }
                    | GameEvent::TurnEnded { .. }
                    | GameEvent::DayStarted { .. }
            )
        })
        .cloned()
        .collect()
}

/// `actor`'s `command`, its events; a rejected command must leave the state and its hash as they
/// were and emit nothing.
fn play(
    state: &mut GameState,
    rules: &GameRuleset,
    actor: Actor,
    command: GameCommand,
) -> Result<Vec<GameEvent>, GameCommandError> {
    let (before, hash) = (state.clone(), state.state_hash());
    let mut events = Vec::new();
    let result = apply(state, rules, actor, command, &mut events);
    if result.is_err() {
        assert!(events.is_empty(), "a rejected command emitted events");
        assert_eq!(state, &before, "a rejected command changed the state");
        assert_eq!(state.state_hash(), hash);
    }
    result.map(|()| events)
}

/// `player`'s `EndTurn`, its events.
fn end_turn(state: &mut GameState, rules: &GameRuleset, player: PlayerId) -> Vec<GameEvent> {
    play(state, rules, Actor::Player(player), GameCommand::EndTurn).unwrap()
}

/// The check run directly, its events, the end told last as `apply` tells it.
fn check(state: &mut GameState, rules: &GameRuleset) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let over = state.is_over();
    state.check_end(rules, &mut events);
    // `apply` tells the end last (E10 decision 31).
    if let (false, Some(result)) = (over, state.result()) {
        events.push(GameEvent::GameOver { result });
    }
    events
}

/// [`setup`] with a third player, green, its hero on (0, 3); the players' human flags and teams.
fn three(humans: [bool; 3], teams: [u8; 3]) -> GameSetup {
    let mut setup = setup();
    setup.players.push(PlayerSetup {
        colour: 2,
        human: true,
        team: 2,
        start: Default::default(),
        bonus: None,
        handicap: Default::default(),
    });
    setup.heroes.push(GameHeroSetup {
        hero_type: Some(ORRIN),
        owner: GREEN,
        pos: Pos::new(0, 3, 0),
        army: HeroArmy::Starting,
        formation: Formation::Loose,
        details: HeroDetailsSetup::default(),
        patrol: None,
    });
    for (player, (human, team)) in setup.players.iter_mut().zip(humans.into_iter().zip(teams)) {
        player.human = human;
        player.team = team;
    }
    setup
}

/// A chart (a Cartographer's offer, `tests::decisions`: it opens at difficulty 0's 3 000 gold) on
/// (2, 0), entered from (1, 0).
fn chart(rules: &GameRuleset) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor: Pos::new(2, 0, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:chart"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Default::default(),
        owner: None,
    }
}

/// Red's hero (hero 0 on (0, 0)) onto the chart: its offer opens.
fn to_chart() -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: vec![Pos::new(1, 0, 0), Pos::new(2, 0, 0)],
    })
}

/// A defeat at the check on `day`.
const fn defeat(day: u32, why: DefeatReason) -> Option<Defeat> {
    Some(Defeat { day, why })
}

/// GAM-END-001, GAM-END-002, GAM-END-006: the check's table (design note §10) row by row, in
/// colour order: heroes without a town set the days to 7 and tell it; 1 to 7 change nothing; 0
/// defeats (`DaysOut`); no hero and no town defeats (`NoHeroNoTown`); a town clears the days. The
/// check is idempotent: a second one changes nothing and tells nothing.
// covers: GAM-END-001, GAM-END-002, GAM-END-006
#[test]
fn the_check_sets_counts_and_clears_the_days_and_defeats_a_player_with_nothing() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    assert_eq!(
        check(&mut state, &rules),
        [
            GameEvent::LastTownLost { player: RED },
            GameEvent::LastTownLost { player: BLUE },
        ]
    );
    assert_eq!(state.days_without_town(RED), Some(7));
    assert_eq!(state.days_without_town(BLUE), Some(7));
    // Each world keeps its viewer's days alone (GAM-END-002 shows it its own only).
    world::holds(&state, &rules);
    let world = state.world(&rules, RED, world::WORLD_SEED);
    assert_eq!(world.days_without_town(RED), Some(7));
    assert_eq!(world.days_without_town(BLUE), None);
    let (once, hash) = (state.clone(), state.state_hash());
    assert_eq!(check(&mut state, &rules), []);
    assert_eq!((&state, state.state_hash()), (&once, hash));
    for days in 1..=7 {
        state.set_days_without_town(BLUE, Some(days));
        let hash = state.state_hash();
        assert_eq!(check(&mut state, &rules), []);
        assert_eq!(state.state_hash(), hash);
        assert_eq!(state.days_without_town(BLUE), Some(days));
    }
    // Days at 0: defeated, red alone left (a human on another team): a conquest.
    state.set_days_without_town(BLUE, Some(0));
    let events = check(&mut state, &rules);
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    assert_eq!(
        ends(&events),
        [
            GameEvent::PlayerDefeated {
                player: BLUE,
                why: DefeatReason::DaysOut,
            },
            GameEvent::GameOver { result },
        ]
    );
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
    assert_eq!(state.defeated(BLUE), defeat(1, DefeatReason::DaysOut));
    assert_eq!(state.defeated(RED), None);
    assert_eq!(state.result(), Some(result));
    // No hero and no town: blue without its hero.
    let mut setup = setup();
    setup.heroes.truncate(1);
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    assert_eq!(state.defeated(BLUE), None);
    assert_eq!(
        ends(&check(&mut state, &rules)),
        [
            GameEvent::LastTownLost { player: RED },
            GameEvent::PlayerDefeated {
                player: BLUE,
                why: DefeatReason::NoHeroNoTown,
            },
            GameEvent::GameOver { result },
        ]
    );
    assert_eq!(state.defeated(BLUE), defeat(1, DefeatReason::NoHeroNoTown));
    // A town: the days cleared, nothing told.
    let rules = towns_rules();
    let mut state = GameState::new(&rules, &towns_setup(&rules), 7).unwrap();
    state.set_days_without_town(RED, Some(3));
    state.set_days_without_town(BLUE, Some(0));
    assert_eq!(check(&mut state, &rules), []);
    assert_eq!(state.days_without_town(RED), None);
    assert_eq!(state.days_without_town(BLUE), None);
    assert_eq!(state.result(), None);
}

/// GAM-END-002, GAM-END-006: a player starting with a hero and no town plays seven of its own
/// turns: its days set to 7 at its first End Turn's check (told to both players), lowered at each
/// of its turn ends, told at each of its next turn starts (6 to 1), and it is defeated at the
/// first check after its seventh turn's end: here the next human's turn start, where blue, alone
/// left, wins.
// covers: GAM-END-002, GAM-END-006, GAM-END-004
#[test]
fn a_player_without_a_town_is_defeated_after_seven_of_its_own_turns() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    assert_eq!(
        ends(&end_turn(&mut state, &rules, RED)),
        [
            GameEvent::TurnEnded { player: RED },
            GameEvent::LastTownLost { player: RED },
            GameEvent::LastTownLost { player: BLUE },
            GameEvent::TurnStarted { player: BLUE },
            GameEvent::DaysLeft {
                player: BLUE,
                days: 7,
            },
        ]
    );
    assert_eq!(state.days_without_town(RED), Some(6));
    for day in 2..=7 {
        let left = u8::try_from(8 - day).unwrap();
        assert_eq!(
            ends(&end_turn(&mut state, &rules, BLUE)),
            [
                GameEvent::TurnEnded { player: BLUE },
                GameEvent::DayStarted { day },
                GameEvent::TurnStarted { player: RED },
                GameEvent::DaysLeft {
                    player: RED,
                    days: left,
                },
            ]
        );
        if day == 7 {
            break;
        }
        assert_eq!(
            ends(&end_turn(&mut state, &rules, RED)),
            [
                GameEvent::TurnEnded { player: RED },
                GameEvent::TurnStarted { player: BLUE },
                GameEvent::DaysLeft {
                    player: BLUE,
                    days: left,
                },
            ]
        );
    }
    assert_eq!(state.defeated(RED), None);
    // Red's seventh turn ends at 1; blue's turn start (a human's) checks: red is out.
    let result = GameResult {
        winner: Some(1),
        why: EndReason::Conquest,
    };
    let events = end_turn(&mut state, &rules, RED);
    assert_eq!(
        ends(&events),
        [
            GameEvent::TurnEnded { player: RED },
            GameEvent::TurnStarted { player: BLUE },
            GameEvent::PlayerDefeated {
                player: RED,
                why: DefeatReason::DaysOut,
            },
            GameEvent::GameOver { result },
        ]
    );
    assert_eq!(state.defeated(RED), defeat(7, DefeatReason::DaysOut));
    assert_eq!(state.days_without_town(BLUE), Some(1));
    assert_eq!(state.result(), Some(result));
    assert!(!state.is_acting(BLUE));
}

/// GAM-END-006, GAM-END-005: a computer's turn start runs no check; its End Turn's does, and the
/// last human out ends the game, the one team left (computers only) its winner.
// covers: GAM-END-006, GAM-END-005
#[test]
fn a_computers_turn_start_checks_nothing_and_its_end_turn_ends_the_last_humans_game() {
    let rules = rules();
    let mut setup = setup();
    setup.players[1].human = false;
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    state.set_days_without_town(RED, Some(1));
    assert_eq!(
        ends(&end_turn(&mut state, &rules, RED)),
        [
            GameEvent::TurnEnded { player: RED },
            GameEvent::LastTownLost { player: BLUE },
            GameEvent::TurnStarted { player: BLUE },
            GameEvent::DaysLeft {
                player: BLUE,
                days: 7,
            },
        ]
    );
    assert_eq!(state.days_without_town(RED), Some(0));
    assert_eq!(state.defeated(RED), None);
    let result = GameResult {
        winner: Some(1),
        why: EndReason::NoHumanLeft,
    };
    assert_eq!(
        ends(&end_turn(&mut state, &rules, BLUE)),
        [
            GameEvent::TurnEnded { player: BLUE },
            GameEvent::PlayerDefeated {
                player: RED,
                why: DefeatReason::DaysOut,
            },
            GameEvent::GameOver { result },
        ]
    );
    // The game over, blue's count-down and the day's advance never came.
    assert_eq!(state.days_without_town(BLUE), Some(7));
    assert_eq!(state.day(), 1);
}

/// GAM-END-006 (A-57, `ADV-QUIRK-61`): the game's first turn start runs no check, a player with
/// nothing acts; its End Turn's check defeats it.
// covers: GAM-END-006, GAM-END-001
#[test]
fn the_games_first_turn_start_runs_no_check() {
    let rules = rules();
    let mut setup = setup();
    setup.heroes.remove(0);
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    assert!(state.is_acting(RED));
    assert_eq!(state.defeated(RED), None);
    assert_eq!(state.days_without_town(BLUE), None);
    let result = GameResult {
        winner: Some(1),
        why: EndReason::Conquest,
    };
    assert_eq!(
        ends(&end_turn(&mut state, &rules, RED)),
        [
            GameEvent::TurnEnded { player: RED },
            GameEvent::PlayerDefeated {
                player: RED,
                why: DefeatReason::NoHeroNoTown,
            },
            GameEvent::LastTownLost { player: BLUE },
            GameEvent::GameOver { result },
        ]
    );
}

/// GAM-END-006, GAM-END-002: the check after a command: a capture leaves blue without a town
/// (its days set and told, the command's last event); blue's capture of red's town clears them.
// covers: GAM-END-006, GAM-END-002
#[test]
fn a_town_lost_sets_the_days_at_the_captures_check_and_one_taken_clears_them() {
    let rules = towns_rules();
    let mut setup = towns_setup(&rules);
    setup.heroes[0].pos = Pos::new(3, 1, 0);
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    let step = |hero: u16, to: Pos| {
        GameCommand::Adventure(AdventureCommand::MoveHero {
            hero: HeroId::new(hero),
            path: vec![to],
        })
    };
    let events = play(
        &mut state,
        &rules,
        Actor::Player(RED),
        step(0, Pos::new(3, 0, 0)),
    )
    .unwrap();
    assert_eq!(state.adventure().owner(1), Some(RED));
    assert_eq!(
        events.last(),
        Some(&GameEvent::LastTownLost { player: BLUE })
    );
    assert_eq!(state.days_without_town(BLUE), Some(7));
    assert_eq!(state.days_without_town(RED), None);
    assert_eq!(
        ends(&end_turn(&mut state, &rules, RED)),
        [
            GameEvent::TurnEnded { player: RED },
            GameEvent::TurnStarted { player: BLUE },
            GameEvent::DaysLeft {
                player: BLUE,
                days: 7,
            },
        ]
    );
    let events = play(
        &mut state,
        &rules,
        Actor::Player(BLUE),
        step(1, Pos::new(1, 1, 0)),
    )
    .unwrap();
    assert_eq!(state.adventure().owner(0), Some(BLUE));
    assert_eq!(ends(&events), []);
    assert_eq!(state.days_without_town(BLUE), None);
    assert_eq!(state.days_without_town(RED), None);
}

/// GAM-END-001, GAM-END-003, GAM-END-006: no check while a battle is open (the attack's command);
/// the command that ends it is checked: red, which retreated its last hero in its own turn, is
/// defeated, its turn ended at once and the turn passed to blue in the same command. From then on
/// the turn order passes red over, its commands are not its turn's and a system command for it is
/// refused (`Defeated`).
// covers: GAM-END-001, GAM-END-003, GAM-END-006
#[test]
fn a_player_whose_last_hero_leaves_in_its_own_turn_is_out_and_the_turn_passes_on() {
    let rules = rules();
    let mut state = GameState::new(&rules, &three([true; 3], [0, 1, 2]), 7).unwrap();
    let attack = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: vec![Pos::new(1, 1, 0), Pos::new(2, 2, 0)],
    });
    let events = play(&mut state, &rules, Actor::Player(RED), attack).unwrap();
    assert!(state.battle(RED).is_some());
    assert_eq!(ends(&events), []);
    assert_eq!(state.days_without_town(BLUE), None);
    let events = loop {
        let battle = state.battle(RED).unwrap();
        let actor = battle.owner_to_act().map_or(Actor::System, Actor::Player);
        let command = if actor == Actor::Player(RED) {
            GameCommand::Battle(Command::Retreat)
        } else {
            let listed = legal_commands(&state, &rules, actor);
            (listed.iter())
                .rfind(|c| !matches!(c, GameCommand::Battle(c) if c.leaves_battle()))
                .unwrap()
                .clone()
        };
        let events = play(&mut state, &rules, actor, command).unwrap();
        if actor == Actor::Player(RED) {
            break events;
        }
    };
    assert_eq!(state.adventure().hero(HeroId::new(0)), None);
    assert_eq!(
        ends(&events),
        [
            GameEvent::PlayerDefeated {
                player: RED,
                why: DefeatReason::NoHeroNoTown,
            },
            GameEvent::TurnEnded { player: RED },
            GameEvent::LastTownLost { player: BLUE },
            GameEvent::LastTownLost { player: GREEN },
            GameEvent::TurnStarted { player: BLUE },
            GameEvent::DaysLeft {
                player: BLUE,
                days: 7,
            },
        ]
    );
    assert_eq!(state.defeated(RED), defeat(1, DefeatReason::NoHeroNoTown));
    assert_eq!((state.is_acting(RED), state.is_acting(BLUE)), (false, true));
    assert_eq!(state.turn_group(), [BLUE]);
    assert_eq!(state.result(), None);
    // Blue's level-up, if the battle gave one, answered first (it holds the game).
    while state.has_decision(BLUE) {
        let answer = GameCommand::System(SystemCommand::Answer { player: BLUE });
        play(&mut state, &rules, Actor::System, answer).unwrap();
    }
    // Red acts no more; the system's commands for it are refused as a defeated player's.
    let red = Actor::Player(RED);
    assert_eq!(
        play(&mut state, &rules, red, GameCommand::EndTurn),
        Err(GameCommandError::NotYourTurn(RED))
    );
    assert!(legal_commands(&state, &rules, red).is_empty());
    for system in [
        SystemCommand::EndTurn { player: RED },
        SystemCommand::Answer { player: RED },
        SystemCommand::Battle {
            player: RED,
            command: Command::Defend,
        },
    ] {
        let command = GameCommand::System(system);
        assert_eq!(
            play(&mut state, &rules, Actor::System, command),
            Err(GameCommandError::Defeated(RED))
        );
    }
    // The turn order passes red over: green, then blue on the next day.
    end_turn(&mut state, &rules, BLUE);
    assert_eq!(
        ends(&end_turn(&mut state, &rules, GREEN)),
        [
            GameEvent::TurnEnded { player: GREEN },
            GameEvent::DayStarted { day: 2 },
            GameEvent::TurnStarted { player: BLUE },
            GameEvent::DaysLeft {
                player: BLUE,
                days: 6,
            },
        ]
    );
    assert_eq!(state.turn_group(), [BLUE]);
}

/// GAM-END-003, GAM-END-006: an acting player defeated by the check after its own command (its
/// days out) loses its open decision (the chart's offer it opened) and its turn at once; the turn
/// passes to the next player not defeated.
// covers: GAM-END-003, GAM-END-006
#[test]
fn an_acting_player_defeated_by_its_commands_check_loses_its_decision_and_its_turn() {
    let rules = rules();
    let mut setup = three([true; 3], [0, 1, 2]);
    setup.difficulty = 0;
    setup.map.objects.push(chart(&rules));
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    state.set_days_without_town(RED, Some(0));
    let events = play(&mut state, &rules, Actor::Player(RED), to_chart()).unwrap();
    assert!((events.iter()).any(|e| matches!(e, GameEvent::OfferOpened { player: RED, .. })));
    assert_eq!(
        ends(&events),
        [
            GameEvent::PlayerDefeated {
                player: RED,
                why: DefeatReason::DaysOut,
            },
            GameEvent::TurnEnded { player: RED },
            GameEvent::LastTownLost { player: BLUE },
            GameEvent::LastTownLost { player: GREEN },
            GameEvent::TurnStarted { player: BLUE },
            GameEvent::DaysLeft {
                player: BLUE,
                days: 7,
            },
        ]
    );
    assert!(!state.has_decision(RED));
    assert_eq!(state.decision(RED), None);
    assert_eq!(state.held_rests(), 0);
    assert!(state.is_acting(BLUE));
}

/// GAM-END-004, GAM-END-005: the verdict. Two computers on two teams left after the last human's
/// defeat: no human left, no winner. A game built with no human plays to one team, which wins by
/// conquest; with two teams left it goes on. A game built with one team never ends by conquest:
/// it ends once nobody is left.
// covers: GAM-END-004, GAM-END-005
#[test]
fn the_verdict_ends_by_conquest_or_for_want_of_a_human() {
    let rules = rules();
    // Red, the only human, has nothing: blue and green, computers of two teams, are left.
    let mut setup = three([true, false, false], [0, 1, 2]);
    setup.heroes.remove(0);
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    let events = check(&mut state, &rules);
    let over = GameResult {
        winner: None,
        why: EndReason::NoHumanLeft,
    };
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result: over }));
    assert_eq!(state.result(), Some(over));
    // Built with no human: red out, blue and green go on; green out, blue's team wins.
    let mut setup = three([false; 3], [0, 1, 2]);
    setup.heroes.remove(0);
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    let events = check(&mut state, &rules);
    assert!(events.contains(&GameEvent::PlayerDefeated {
        player: RED,
        why: DefeatReason::NoHeroNoTown,
    }));
    assert_eq!(state.result(), None);
    state.set_days_without_town(GREEN, Some(0));
    let won = GameResult {
        winner: Some(1),
        why: EndReason::Conquest,
    };
    assert_eq!(
        ends(&check(&mut state, &rules)),
        [
            GameEvent::PlayerDefeated {
                player: GREEN,
                why: DefeatReason::DaysOut,
            },
            GameEvent::GameOver { result: won },
        ]
    );
    // Blue on red's team, blue's team out: the allies left win (a defeated ally is of the team).
    let mut setup = three([true; 3], [0, 0, 1]);
    setup.heroes.remove(2);
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    state.set_days_without_town(BLUE, Some(0));
    check(&mut state, &rules);
    assert_eq!(
        state.result(),
        Some(GameResult {
            winner: Some(0),
            why: EndReason::Conquest,
        })
    );
    // Built with one team: its first check is a conquest, blue out in it (E10 decision 27).
    let mut allied = super::setup();
    allied.players[1].team = 0;
    allied.heroes.truncate(1);
    let mut state = GameState::new(&rules, &allied, 7).unwrap();
    let events = check(&mut state, &rules);
    assert_eq!(state.defeated(BLUE), defeat(1, DefeatReason::NoHeroNoTown));
    let won = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result: won }));
    assert_eq!(state.result(), Some(won));
    // Nobody left: no human left, no winner.
    let mut state = GameState::new(&rules, &allied, 7).unwrap();
    state.set_days_without_town(RED, Some(0));
    assert_eq!(
        ends(&check(&mut state, &rules)),
        [
            GameEvent::PlayerDefeated {
                player: RED,
                why: DefeatReason::DaysOut,
            },
            GameEvent::TurnEnded { player: RED },
            GameEvent::PlayerDefeated {
                player: BLUE,
                why: DefeatReason::NoHeroNoTown,
            },
            GameEvent::GameOver { result: over },
        ]
    );
}

/// E10 decision 26, the fixtures' switch: a game made endless runs every check and keeps the
/// days (`LastTownLost`, the count-down), but defeats nobody (no hero and no town, the days out)
/// and gives no verdict, so it never ends; the switch is in the state's hash.
// covers: GAM-END-006
#[test]
fn an_endless_game_keeps_the_days_but_defeats_nobody_and_never_ends() {
    let rules = rules();
    let mut allied = setup();
    allied.players[1].team = 0;
    allied.heroes.truncate(1);
    let plain = GameState::new(&rules, &allied, 7).unwrap();
    let mut state = plain.clone().endless();
    assert!(state.is_endless() && !plain.is_endless());
    assert_ne!(state.state_hash(), plain.state_hash());
    assert_eq!(
        check(&mut state, &rules),
        [GameEvent::LastTownLost { player: RED }]
    );
    assert_eq!(state.days_without_town(RED), Some(7));
    state.set_days_without_town(RED, Some(0));
    assert!(check(&mut state, &rules).is_empty());
    assert_eq!((state.defeated(RED), state.defeated(BLUE)), (None, None));
    assert_eq!(state.result(), None);
    end_turn(&mut state, &rules, RED);
    assert!(state.is_acting(BLUE));
}

/// GAM-END-007: the check that ends the game drops every open decision (the chart's offer the
/// command opened) and ends every turn without `TurnEnded`; from then every command and system
/// command is refused (`GameOver`, the state and its hash unchanged), nothing is legal, the game
/// waits for nobody, and a check changes nothing.
// covers: GAM-END-007
#[test]
fn after_the_end_every_command_is_refused_and_nothing_is_legal() {
    let rules = rules();
    let mut setup = setup();
    setup.difficulty = 0;
    setup.map.objects.push(chart(&rules));
    let mut state = GameState::new(&rules, &setup, 7).unwrap();
    state.set_days_without_town(BLUE, Some(0));
    let events = play(&mut state, &rules, Actor::Player(RED), to_chart()).unwrap();
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    assert!((events.iter()).any(|e| matches!(e, GameEvent::OfferOpened { player: RED, .. })));
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
    assert!(!ends(&events).contains(&GameEvent::TurnEnded { player: RED }));
    assert!(state.is_over());
    assert!(!state.has_decision(RED));
    assert_eq!(state.held_rests(), 0);
    assert_eq!(state.waiting_for(), None);
    assert!(!state.is_acting(RED) && !state.is_acting(BLUE));
    let commands = [
        (Actor::Player(RED), GameCommand::EndTurn),
        (
            Actor::Player(RED),
            GameCommand::Answer(Answer::Offer(Consent::Accept)),
        ),
        (Actor::Player(RED), to_chart()),
        (Actor::Player(BLUE), GameCommand::EndTurn),
        (
            Actor::System,
            GameCommand::System(SystemCommand::EndTurn { player: RED }),
        ),
        (
            Actor::System,
            GameCommand::System(SystemCommand::Answer { player: BLUE }),
        ),
        (Actor::System, GameCommand::Battle(Command::Defend)),
        // E24 M8 T6c (GAM-BAT-017): a setting too.
        (Actor::Player(BLUE), GameCommand::QuickCombat { on: true }),
    ];
    for (actor, command) in commands {
        assert_eq!(
            play(&mut state, &rules, actor, command),
            Err(GameCommandError::GameOver)
        );
    }
    for actor in [Actor::Player(RED), Actor::Player(BLUE), Actor::System] {
        assert!(legal_commands(&state, &rules, actor).is_empty());
    }
    assert_eq!(default_answer(&state, &rules, RED), None);
    let (before, hash) = (state.clone(), state.state_hash());
    assert_eq!(check(&mut state, &rules), []);
    assert_eq!((&state, state.state_hash()), (&before, hash));
}

/// GAM-END-003: the turn order passes over a defeated player (set alone here): red's End Turn
/// starts green's turn, green's the next day's red's.
// covers: GAM-END-003
#[test]
fn the_turn_order_passes_over_a_defeated_player() {
    let rules = rules();
    let mut state = GameState::new(&rules, &three([true; 3], [0, 1, 2]), 7).unwrap();
    state.set_defeated(BLUE, defeat(1, DefeatReason::DaysOut));
    assert_eq!(
        ends(&end_turn(&mut state, &rules, RED)),
        [
            GameEvent::TurnEnded { player: RED },
            GameEvent::LastTownLost { player: RED },
            GameEvent::LastTownLost { player: GREEN },
            GameEvent::TurnStarted { player: GREEN },
            GameEvent::DaysLeft {
                player: GREEN,
                days: 7,
            },
        ]
    );
    assert!(!state.is_acting(BLUE));
    assert_eq!(
        ends(&end_turn(&mut state, &rules, GREEN)),
        [
            GameEvent::TurnEnded { player: GREEN },
            GameEvent::DayStarted { day: 2 },
            GameEvent::TurnStarted { player: RED },
            GameEvent::DaysLeft {
                player: RED,
                days: 6,
            },
        ]
    );
}

/// GAM-END-006, GAM-END-007: in a group whose players act together, a turn-start check that ends
/// the game (red's, a human's, finds blue's days out) starts no player after it.
// covers: GAM-END-006, GAM-END-007
#[test]
fn a_turn_start_check_that_ends_the_game_starts_nobody_after_it() {
    let rules = rules();
    let mut state = GameState::new(&rules, &setup(), 7).unwrap();
    state.set_schedule(&rules, vec![vec![RED, BLUE]]);
    state.set_days_without_town(RED, Some(5));
    state.set_days_without_town(BLUE, Some(1));
    end_turn(&mut state, &rules, RED);
    // Blue's turn end: its check finds 1, its count-down 0; day 2's start: red's check defeats it.
    let events = end_turn(&mut state, &rules, BLUE);
    assert_eq!(state.defeated(BLUE), defeat(2, DefeatReason::DaysOut));
    let won = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    assert_eq!(state.result(), Some(won));
    assert_eq!(events.last(), Some(&GameEvent::GameOver { result: won }));
    assert!(!events.contains(&GameEvent::TurnStarted { player: BLUE }));
    assert!(!state.is_acting(RED) && !state.is_acting(BLUE));
}

/// GAM-END-004, GAM-END-005: the result's and the defeat's encodings (the state's hash, the wire):
/// each reason its tag, a result without a winner apart from one with.
// covers: GAM-END-004, GAM-END-005
#[test]
fn the_end_s_encodings_tell_each_reason_and_winner_apart() {
    use h3_kernel::hash::hash_of;
    assert_eq!(
        [EndReason::Conquest.tag(), EndReason::NoHumanLeft.tag()],
        [0, 1]
    );
    assert_eq!(
        [
            DefeatReason::NoHeroNoTown.tag(),
            DefeatReason::DaysOut.tag()
        ],
        [0, 1]
    );
    let none = GameResult {
        winner: None,
        why: EndReason::NoHumanLeft,
    };
    let team = GameResult {
        winner: Some(0),
        why: EndReason::NoHumanLeft,
    };
    assert_ne!(hash_of(&none), hash_of(&team));
    let out = |why| Defeat { day: 3, why };
    assert_ne!(
        hash_of(&out(DefeatReason::NoHeroNoTown)),
        hash_of(&out(DefeatReason::DaysOut))
    );
}

/// The players of `teams` relabelled by first appearance, so that they are dense (each team below
/// the number of players, every team below the highest used held by a player).
fn dense(teams: [u8; 3]) -> [u8; 3] {
    let mut seen: Vec<u8> = Vec::new();
    teams.map(|team| {
        let label = seen.iter().position(|&t| t == team).unwrap_or_else(|| {
            seen.push(team);
            seen.len() - 1
        });
        u8::try_from(label).unwrap()
    })
}

/// A defeated player owns nothing and is in no loop over players (GAM-END-003; design note §17's
/// properties): no hero on the map or in a town, no town, no ownable object, not acting, waited
/// for by no decision, nothing legal, no tavern offer.
fn check_out(state: &GameState, rules: &GameRuleset, player: PlayerId) {
    let adventure = state.adventure();
    assert!(adventure.heroes().iter().all(|hero| hero.owner != player));
    assert!((adventure.town_heroes().iter()).all(|(_, hero)| hero.owner != player));
    let objects = adventure.map().objects().len();
    assert!((0..objects).all(|index| adventure.owner(index) != Some(player)));
    assert!(!state.is_acting(player));
    assert_ne!(state.waiting_for(), Some(player));
    assert!(legal_commands(state, rules, Actor::Player(player)).is_empty());
    let tavern = state.player_tavern(player).unwrap();
    assert_eq!(tavern.slots, [None, None]);
}

// covers: GAM-END-003, GAM-END-006, GAM-END-007, GAM-END-008, GAM-TEM-002
proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig {
        cases: 64,
        ..proptest::prelude::ProptestConfig::default()
    })]

    /// E10 increment 1's properties (design note §17) over random End Turns and hand-overs of
    /// three players, each human or not, on random teams: the check is idempotent (a second run
    /// changes nothing and tells nothing) in every state; a hand-over accepted tells
    /// `PlayerHandedOver` first and clears that player's flag alone (GAM-END-008); a defeated
    /// player owns nothing and is in no loop ([`check_out`]); the members of a team see the same
    /// tiles (GAM-TEM-002); after the end every command is refused (`GameOver`) and nothing is
    /// legal (GAM-END-007). A rejected command changes nothing (`play`).
    #[test]
    fn random_turns_and_hand_overs_keep_the_ends_invariants(
        humans in proptest::prelude::any::<[bool; 3]>(),
        teams in proptest::prelude::any::<[u8; 3]>(),
        seed in 0u64..64,
        moves in proptest::collection::vec((0u8..24, 0u8..4), 0..160),
    ) {
        let rules = rules();
        let teams = dense(teams.map(|t| t % 3));
        let mut state = GameState::new(&rules, &three(humans, teams), seed).unwrap();
        let players = [RED, BLUE, GREEN];
        for (kind, raw) in moves {
            let player = PlayerId::new(raw);
            let (actor, command) = match kind {
                0..=19 => (Actor::Player(player), GameCommand::EndTurn),
                20..=22 => (Actor::System, GameCommand::System(SystemCommand::EndTurn { player })),
                _ => (Actor::System, GameCommand::System(SystemCommand::HandOver { player })),
            };
            let (over, before) = (state.is_over(), state.clone());
            let result = play(&mut state, &rules, actor, command.clone());
            if over {
                proptest::prop_assert_eq!(&result, &Err(GameCommandError::GameOver));
                for actor in players.map(Actor::Player).into_iter().chain([Actor::System]) {
                    proptest::prop_assert!(legal_commands(&state, &rules, actor).is_empty());
                }
            }
            if let (Ok(events), GameCommand::System(SystemCommand::HandOver { player })) =
                (&result, &command)
            {
                proptest::prop_assert_eq!(
                    events.first(),
                    Some(&GameEvent::PlayerHandedOver { player: *player })
                );
                for other in players {
                    let human = before.human(other).unwrap() && other != *player;
                    proptest::prop_assert_eq!(state.human(other), Some(human));
                }
            }
            // The check twice: the second changes nothing and tells nothing.
            let mut once = state.clone();
            check(&mut once, &rules);
            let mut twice = once.clone();
            proptest::prop_assert_eq!(check(&mut twice, &rules), []);
            proptest::prop_assert_eq!(&twice, &once);
            proptest::prop_assert_eq!(twice.state_hash(), once.state_hash());
            for player in players {
                if state.defeated(player).is_some() {
                    check_out(&state, &rules, player);
                }
                for other in players {
                    if state.team(player) == state.team(other) {
                        let explored = |p| state.adventure().explored(p).unwrap();
                        proptest::prop_assert_eq!(explored(player), explored(other));
                    }
                }
            }
        }
    }
}

// covers: GAM-VIC-003, GAM-VIC-006, GAM-VIC-015, GAM-LOS-003
proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig {
        cases: 64,
        ..proptest::prelude::ProptestConfig::default()
    })]

    /// E10 increment 2's properties (design note §35; the audit, T12) over random End Turns and
    /// hand-overs of three players on random teams, with a resources goal (`kind` 0), the time's
    /// loss (1) or both (2), random amount, days and flags: a latch never outlives its
    /// command's check (every moment of an End Turn or a turn start is checked at once); a
    /// goal's end names its goal, a player not defeated whose team held a human at the test or
    /// a goal for computers too (GAM-VIC-003), its team the winner; the time's end no winner,
    /// past the days; a conquest only where the victory counts the standard; no loss of a town
    /// or a hero. A test changes nothing but its latch (`goals.rs`' `tested`), so the game
    /// otherwise plays as increment 1's properties say (above).
    #[test]
    fn random_turns_under_a_goal_or_the_time_end_by_the_verdict(
        humans in proptest::prelude::any::<[bool; 3]>(),
        teams in proptest::prelude::any::<[u8; 3]>(),
        seed in 0u64..64,
        (kind, amount, days, flags) in (0u8..3, 0u32..40_000, 1u16..10, 0u8..4),
        moves in proptest::collection::vec((0u8..24, 0u8..4), 0..120),
    ) {
        let rules = rules();
        let mut setup = three(humans, dense(teams.map(|t| t % 3)));
        let (standard_also, computers_too) = (flags & 1 != 0, flags & 2 != 0);
        if kind != 1 {
            setup.victory = Victory::Special {
                goal: Goal::Resources { resource: h3_content::ResourceId::from_raw(0), amount },
                standard_also,
                computers_too,
            };
        }
        if kind != 0 {
            setup.loss = Loss::Time { days };
        }
        let mut state = GameState::new(&rules, &setup, seed).unwrap();
        let players = [RED, BLUE, GREEN];
        for (what, raw) in moves {
            let player = PlayerId::new(raw);
            let (actor, command) = match what {
                0..=21 => (Actor::Player(player), GameCommand::EndTurn),
                _ => (Actor::System, GameCommand::System(SystemCommand::HandOver { player })),
            };
            let _ = play(&mut state, &rules, actor, command);
            let Some(result) = state.result() else {
                proptest::prop_assert_eq!(state.latches(), (None, None));
                continue;
            };
            match result.why {
                EndReason::Goal { goal, player } => {
                    proptest::prop_assert!(kind != 1);
                    proptest::prop_assert_eq!(goal, GoalKind::Resources);
                    proptest::prop_assert!(state.defeated(player).is_none());
                    let team = state.team(player);
                    let human = players
                        .into_iter()
                        .any(|p| state.team(p) == team && state.human(p) == Some(true));
                    proptest::prop_assert!(human || computers_too);
                    proptest::prop_assert_eq!(result.winner, team);
                }
                EndReason::TimeOut => {
                    proptest::prop_assert!(kind != 0);
                    proptest::prop_assert!(state.day() > u32::from(days));
                    proptest::prop_assert_eq!(result.winner, None);
                }
                EndReason::Conquest => proptest::prop_assert!(kind == 1 || standard_also),
                EndReason::Lost { .. } => proptest::prop_assert!(false, "{result:?}"),
                EndReason::NoHumanLeft => {}
            }
            break;
        }
    }
}
