//! The game's end in random play on the plans' maps (E10 T6b; increment 1's design note
//! `E10-design.md` §17's properties): the plans' games by the rules (never endless, so players
//! without a town are counted down and out, and battles take players' last heroes), their players
//! on random teams, with the host's hand-overs and (E12 T9b) take-overs among the steps. After every
//! step the end's oracles: the end's events told once each, the hand-over's (`PlayerHandedOver`) as
//! GAM-END-008 says and the take-over's (`PlayerTakenOver`) as GAM-END-009 says, a
//! defeated player owning nothing and in no loop over players, a team's members seeing the same
//! tiles; after the end every command refused (GAM-END-007). The check's idempotence is
//! `h3_game`'s (`tests::end`, where the check is reachable); the other oracles of random play skip
//! a command whose check defeated a player or ended the game (`play.rs`' `end_told`).

use std::collections::BTreeSet;

use h3_contracts::PlayerId;
use h3_game::{
    Actor, DefeatReason, GameCommand, GameCommandError, GameEvent, GameRuleset, GameState,
    SystemCommand, apply, legal_commands,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use super::encode::encode;
use super::play::{FAITHFUL, Step, lay_out, options, plan, resolve, steps};
use crate::{Limits, import, parse};

/// A move of random play: a step of the acting player's ([`Step`]) or the host's hand-over or
/// take-over (E12 T9b) of a player (its number modulo the players and one more).
#[derive(Debug, Clone)]
enum Move {
    Step(Step),
    HandOver(u8),
    TakeOver(u8),
}

/// Random play's steps ([`steps`]) with up to five of the host's hand-overs and take-overs among
/// them.
fn moves() -> impl Strategy<Value = Vec<Move>> {
    let hosts = vec((any::<Index>(), any::<bool>(), any::<u8>()), 0..6);
    (steps(), hosts).prop_map(|(steps, hosts)| {
        let mut moves: Vec<Move> = steps.into_iter().map(Move::Step).collect();
        for (at, take, player) in hosts {
            let host = if take {
                Move::TakeOver(player)
            } else {
                Move::HandOver(player)
            };
            moves.insert(at.index(moves.len() + 1), host);
        }
        moves
    })
}

/// The host's hand-over's or take-over's player and whether it is a take-over.
const fn host(command: &GameCommand) -> Option<(PlayerId, bool)> {
    match command {
        GameCommand::System(SystemCommand::HandOver { player }) => Some((*player, false)),
        GameCommand::System(SystemCommand::TakeOver { player }) => Some((*player, true)),
        _ => None,
    }
}

/// `teams` relabelled by first appearance (dense: each below the players' number, every team below
/// the highest used held by a player).
fn dense(teams: &[u8]) -> Vec<u8> {
    let mut seen: Vec<u8> = Vec::new();
    teams
        .iter()
        .map(|&team| {
            let label = seen.iter().position(|&t| t == team).unwrap_or_else(|| {
                seen.push(team);
                seen.len() - 1
            });
            u8::try_from(label).unwrap()
        })
        .collect()
}

/// The players of `state`.
fn players(state: &GameState) -> Vec<PlayerId> {
    (0..=u8::MAX)
        .take(state.players())
        .map(PlayerId::new)
        .collect()
}

/// A defeated player owns nothing and is in no loop over players (GAM-END-003): no hero on the
/// map or in a town, no object (a town, a mine, a dwelling, a garrison…), not acting, waited for by
/// no decision, nothing legal, no tavern offer; its treasury as it was before the command (no
/// income, no transfer).
fn check_out(
    (before, after): (&GameState, &GameState),
    rules: &GameRuleset,
    player: PlayerId,
) -> Result<(), TestCaseError> {
    let adventure = after.adventure();
    prop_assert!(adventure.heroes().iter().all(|hero| hero.owner != player));
    prop_assert!((adventure.town_heroes().iter()).all(|(_, hero)| hero.owner != player));
    let objects = adventure.map().objects().len();
    prop_assert!((0..objects).all(|index| adventure.owner(index) != Some(player)));
    prop_assert!(!after.is_acting(player));
    prop_assert_ne!(after.waiting_for(), Some(player));
    prop_assert!(legal_commands(after, rules, Actor::Player(player)).is_empty());
    prop_assert_eq!(after.player_tavern(player).unwrap().slots, [None, None]);
    if before.defeated(player).is_some() {
        prop_assert_eq!(after.treasury(player), before.treasury(player));
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

    /// Random play to the end with hand-overs and take-overs on random teams (the module's
    /// oracles): a rejected command changes nothing; each `PlayerDefeated` told once, by the
    /// command whose check defeated its player, and `GameOver` once, the last event of the command
    /// that ended the game (E10 decision 31: an `EndTurn` whose turn start's check ended it too); a
    /// hand-over tells `PlayerHandedOver` first and clears that player's flag alone, or is refused
    /// for a stranger, a defeated player, a computer or after the end; both leave another player's
    /// open level-up as it is (E24 M8); a take-over tells
    /// `PlayerTakenOver` first (alone once the game's first check has run, but for a defeat by the
    /// days without a town due since the last turn's end) and sets that player's flag alone, or is refused for a stranger, a defeated player, a human or after the end (E12
    /// T9b); a defeated player
    /// owns nothing and is in no loop; allies see the same tiles; after the end every command the
    /// game listed before it, and every player's `EndTurn`, is refused (`GameOver`).
    // covers: GAM-END-003, GAM-END-007, GAM-END-008, GAM-END-009, GAM-TEM-002
    #[test]
    fn random_play_to_the_end_keeps_the_ends_invariants(
        plan in plan(),
        teams in any::<[u8; 8]>(),
        seed in any::<u64>(),
        moves in moves(),
    ) {
        let rules = &*FAITHFUL;
        let m = parse(&encode(&lay_out(&plan)), &Limits::default()).unwrap();
        let mut setup = import(&m, rules).unwrap();
        setup.difficulty = m.header.difficulty;
        let count = setup.players.len();
        let teams = dense(&teams.map(|t| t % 3)[..count]);
        for (player, team) in setup.players.iter_mut().zip(teams) {
            player.team = team;
        }
        let mut state = GameState::new(rules, &setup, seed).unwrap();
        let everyone = players(&state);
        let (mut told, mut over) = (BTreeSet::new(), false);
        // Whether a command was accepted: every accepted command checks the end (an `EndTurn`
        // at its turn's end), so the game's first check has run.
        let mut checked = false;
        let mut listed: Vec<GameCommand> = Vec::new();
        for step in &moves {
            let (actor, command) = match step {
                Move::HandOver(raw) | Move::TakeOver(raw) => {
                    let player = PlayerId::new(raw % (u8::try_from(count).unwrap() + 1));
                    let host = if matches!(step, Move::TakeOver(_)) {
                        SystemCommand::TakeOver { player }
                    } else {
                        SystemCommand::HandOver { player }
                    };
                    (Actor::System, GameCommand::System(host))
                }
                Move::Step(_) if state.is_over() => {
                    // After the end: every command listed before it, every player's End Turn.
                    for command in &listed {
                        for actor in everyone.iter().copied().map(Actor::Player) {
                            let mut events = Vec::new();
                            let hash = state.state_hash();
                            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
                            prop_assert_eq!(result, Err(GameCommandError::GameOver));
                            prop_assert!(events.is_empty() && state.state_hash() == hash);
                        }
                    }
                    (Actor::Player(PlayerId::new(0)), GameCommand::EndTurn)
                }
                Move::Step(step) => {
                    let legal = options(&state, rules);
                    let resolved = resolve(&state, rules, &legal, step);
                    listed = legal;
                    resolved
                }
            };
            let before = state.clone();
            let mut events = Vec::new();
            let result = apply(&mut state, rules, actor, command.clone(), &mut events);
            if let Err(error) = result {
                prop_assert_eq!(&state, &before);
                prop_assert!(events.is_empty());
                if before.is_over() {
                    prop_assert_eq!(error, GameCommandError::GameOver);
                }
                if let Some((player, take)) = host(&command) {
                    // GAM-END-008's (GAM-END-009's) order: the end, the player; a level-up holding
                    // the game refuses neither (E24 M8; E10 T7's CI met a stranger's under one).
                    let expected = if before.is_over() {
                        GameCommandError::GameOver
                    } else if before.human(player).is_none() {
                        GameCommandError::UnknownPlayer(player)
                    } else if before.defeated(player).is_some() {
                        GameCommandError::Defeated(player)
                    } else if take {
                        prop_assert_eq!(before.human(player), Some(true));
                        GameCommandError::Human(player)
                    } else {
                        prop_assert_eq!(before.human(player), Some(false));
                        GameCommandError::NotHuman(player)
                    };
                    prop_assert_eq!(error, expected);
                }
                continue;
            }
            prop_assert!(!before.is_over(), "{:?} accepted after the end", command);
            let first_check = !checked;
            checked = true;
            if let Some((player, take)) = host(&command) {
                let told = if take {
                    // E12 T9b: once the game's first check has run, no check ends the game or
                    // tells anything for a new human (CI's seed: a take-over as the game's first
                    // command runs that check, a one-team game's conquest).
                    // E12 T36b (two CI seeds): but a player whose days without a town ran out at
                    // its last turn's end, defeated at the next check, any command's (GAM-END-006:
                    // the next player a computer, whose turn start runs none).
                    let due = |p: PlayerId| {
                        before.defeated(p).is_none() && before.days_without_town(p) == Some(0)
                    };
                    match events.get(1) {
                        None => {}
                        Some(_) if first_check => {}
                        Some(&GameEvent::PlayerDefeated { player, why: DefeatReason::DaysOut })
                            if due(player) => {}
                        Some(_) => prop_assert!(false, "{:?}", events),
                    }
                    GameEvent::PlayerTakenOver { player }
                } else {
                    GameEvent::PlayerHandedOver { player }
                };
                prop_assert_eq!(events.first(), Some(&told));
                for &other in &everyone {
                    let was = before.human(other) == Some(true);
                    let human = if other == player { take } else { was };
                    prop_assert_eq!(state.human(other), Some(human));
                }
                // A level-up stays its owner's to answer (E24 M8), while it is in the game.
                let holder = before.waiting_for().filter(|_| !state.is_over());
                if let Some(owner) = holder.filter(|&owner| state.defeated(owner).is_none()) {
                    prop_assert_eq!(state.waiting_for(), Some(owner));
                    prop_assert_eq!(state.level_up(owner), before.level_up(owner));
                }
            }
            let handed = (events.iter()).any(|e| matches!(e, GameEvent::PlayerHandedOver { .. }));
            let taken = (events.iter()).any(|e| matches!(e, GameEvent::PlayerTakenOver { .. }));
            let (hand_over, take_over) = match host(&command) {
                Some((_, take)) => (!take, take),
                None => (false, false),
            };
            prop_assert!(!handed || hand_over, "a hand-over's event told by another command");
            prop_assert!(!taken || take_over, "a take-over's event told by another command");
            // The end's events: each defeat told once, by the command that made it.
            for &player in &everyone {
                let defeated = (events.iter())
                    .filter(|e| matches!(e, GameEvent::PlayerDefeated { player: p, .. } if *p == player))
                    .count();
                let new = before.defeated(player).is_none() && state.defeated(player).is_some();
                prop_assert_eq!(defeated, usize::from(new), "{:?}'s defeat", player);
                if new {
                    prop_assert!(told.insert(player));
                }
                if state.defeated(player).is_some() {
                    check_out((&before, &state), rules, player)?;
                }
                for &other in &everyone {
                    if state.team(player) == state.team(other) {
                        let explored = |p| state.adventure().explored(p).unwrap();
                        prop_assert_eq!(explored(player), explored(other));
                    }
                }
            }
            let ended = (events.iter())
                .filter(|e| matches!(e, GameEvent::GameOver { .. }))
                .count();
            prop_assert_eq!(ended, usize::from(state.is_over() && !over));
            if ended == 1 {
                // `GameOver` last, whatever the command (E10 decision 31).
                let result = state.result().unwrap();
                prop_assert_eq!(events.last(), Some(&GameEvent::GameOver { result }));
                over = true;
            }
        }
    }
}
