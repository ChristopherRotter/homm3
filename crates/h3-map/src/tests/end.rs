//! The game's end in random play on the plans' maps (E10 T6b; increment 1's design note
//! `E10-design.md` §17's properties): the plans' games by the rules (never endless, so players
//! without a town are counted down and out, and battles take players' last heroes), their players
//! on random teams, with the host's hand-overs among the steps. After every step the end's oracles:
//! the end's events told once each and the hand-over's (`PlayerHandedOver`) as GAM-END-008 says, a
//! defeated player owning nothing and in no loop over players, a team's members seeing the same
//! tiles; after the end every command refused (GAM-END-007). The check's idempotence is
//! `h3_game`'s (`tests::end`, where the check is reachable); the other oracles of random play skip
//! a command whose check defeated a player or ended the game (`play.rs`' `end_told`).

use std::collections::BTreeSet;

use h3_adventure::AdventureEventKind;
use h3_contracts::PlayerId;
use h3_game::{
    Actor, GameCommand, GameCommandError, GameEvent, GameRuleset, GameState, SystemCommand, apply,
    legal_commands,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use super::encode::encode;
use super::play::{FAITHFUL, Step, lay_out, options, plan, resolve, steps};
use crate::{Limits, import, parse};

/// A move of random play: a step of the acting player's ([`Step`]) or the host's hand-over of a
/// player (its number modulo the players and one more).
#[derive(Debug, Clone)]
enum Move {
    Step(Step),
    HandOver(u8),
}

/// Random play's steps ([`steps`]) with up to three hand-overs among them.
fn moves() -> impl Strategy<Value = Vec<Move>> {
    (steps(), vec((any::<Index>(), any::<u8>()), 0..4)).prop_map(|(steps, hand_overs)| {
        let mut moves: Vec<Move> = steps.into_iter().map(Move::Step).collect();
        for (at, player) in hand_overs {
            moves.insert(at.index(moves.len() + 1), Move::HandOver(player));
        }
        moves
    })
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

/// Whether `event` is one of [`apply`]'s tells of what a command changed (a hero's movement, its
/// battle bonuses and marks, an ally's view of its army).
fn tell(event: &GameEvent) -> bool {
    match event {
        GameEvent::Adventure(event) => matches!(
            event.kind,
            AdventureEventKind::MovementChanged { .. }
                | AdventureEventKind::BonusChanged { .. }
                | AdventureEventKind::OnceMarkChanged { .. }
                | AdventureEventKind::TimedMarkChanged { .. }
        ),
        GameEvent::HeroStackSeen { .. } => true,
        _ => false,
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 24, ..ProptestConfig::default() })]

    /// Random play to the end with hand-overs on random teams (the module's oracles): a rejected
    /// command changes nothing; each `PlayerDefeated` told once, by the command whose check
    /// defeated its player, and `GameOver` once, the last event of the command that ended the
    /// game (after an `EndTurn`, whose turn start's check ended it, only the command's tells of
    /// the turn start's changes follow); a hand-over tells `PlayerHandedOver` first and clears that player's flag alone, or is
    /// refused for a stranger, a defeated player, a computer or after the end; a defeated player
    /// owns nothing and is in no loop; allies see the same tiles; after the end every command the
    /// game listed before it, and every player's `EndTurn`, is refused (`GameOver`).
    // covers: GAM-END-003, GAM-END-007, GAM-END-008, GAM-TEM-002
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
        let mut listed: Vec<GameCommand> = Vec::new();
        for step in &moves {
            let (actor, command) = match step {
                Move::HandOver(raw) => {
                    let player = PlayerId::new(raw % (u8::try_from(count).unwrap() + 1));
                    let hand_over = SystemCommand::HandOver { player };
                    (Actor::System, GameCommand::System(hand_over))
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
                if let GameCommand::System(SystemCommand::HandOver { player }) = command {
                    let expected = if before.is_over() {
                        GameCommandError::GameOver
                    } else if before.human(player).is_none() {
                        GameCommandError::UnknownPlayer(player)
                    } else if before.defeated(player).is_some() {
                        GameCommandError::Defeated(player)
                    } else {
                        prop_assert_eq!(before.human(player), Some(false));
                        GameCommandError::NotHuman(player)
                    };
                    prop_assert_eq!(error, expected);
                }
                continue;
            }
            prop_assert!(!before.is_over(), "{:?} accepted after the end", command);
            if let GameCommand::System(SystemCommand::HandOver { player }) = command {
                prop_assert_eq!(events.first(), Some(&GameEvent::PlayerHandedOver { player }));
                for &other in &everyone {
                    let human = before.human(other) == Some(true) && other != player;
                    prop_assert_eq!(state.human(other), Some(human));
                }
            }
            let handed = (events.iter()).any(|e| matches!(e, GameEvent::PlayerHandedOver { .. }));
            let hand_over = matches!(command, GameCommand::System(SystemCommand::HandOver { .. }));
            prop_assert!(!handed || hand_over, "a hand-over's event told by another command");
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
                // `GameOver` last; after an `EndTurn` (its turn start's check ended the game) only
                // the command's tells of what the turn start changed may follow (`apply`'s).
                let result = state.result().unwrap();
                let at = (events.iter())
                    .position(|e| *e == GameEvent::GameOver { result })
                    .unwrap();
                let end_turn = matches!(
                    command,
                    GameCommand::EndTurn | GameCommand::System(SystemCommand::EndTurn { .. })
                );
                for event in &events[at + 1..] {
                    prop_assert!(end_turn && tell(event), "{:?} after the end", event);
                }
                over = true;
            }
        }
    }
}
