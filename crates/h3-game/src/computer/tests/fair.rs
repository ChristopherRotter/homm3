//! The fair variant (E31 T6f1; [`choose_fair`], ADR-0030 point 14, CPU-TRN-007): the port on its
//! player's world with the human's fog. **One projection, one command:** two games that show the
//! player one projection give one command and one memory, and leave its stream alike (the game and
//! its own world; the game with another player's hidden facts moved). **Accepted:** every command
//! applies to the game. **No world outside its turn:** another player's turn, or another player's
//! level-up holding the game, gives none and draws nothing.

use h3_content::ResourceId;
use h3_kernel::StreamId;

use super::*;
use crate::tests::world::WORLD_SEED;

/// The games that show `player` the projection `state` shows it: its own world, and `state` with
/// the other player's treasury moved.
fn twins(state: &GameState, rules: &GameRuleset, player: PlayerId) -> [GameState; 2] {
    let other = if player == RED { BLUE } else { RED };
    let mut moved = state.clone();
    moved.set_resource(other, ResourceId::from_raw(0), 777);
    [state.world(rules, player, WORLD_SEED), moved]
}

/// [`choose_fair`] of `player` on `state`, checked on its [`twins`] with copies of the memory and
/// the stream: the same command, memory and stream.
fn fair(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (memory, rng): (&mut Memory, &mut Rng),
) -> Option<GameCommand> {
    let (before, drawn) = (memory.clone(), rng.clone());
    let command = choose_fair(state, rules, player, memory, rng);
    for twin in twins(state, rules, player) {
        let (mut again, mut other) = (before.clone(), drawn.clone());
        assert_eq!(
            choose_fair(&twin, rules, player, &mut again, &mut other),
            command
        );
        assert_eq!((&again, &other), (&*memory, &*rng));
    }
    command
}

/// The planning fixture's 12 × 12 town game (`plan::tests::wide_town`): red's hero on (0, 0)
/// beside its town, blue's on (11, 11), most of the map unexplored.
fn wide() -> (GameRuleset, GameState) {
    let rules = towns::tests::rules_sized(40, 12);
    let state = towns::tests::game(&rules, 0, |s| {
        let grass = s.map.tiles[0];
        s.map.width = 12;
        s.map.height = 12;
        s.map.tiles = vec![grass; 144];
        s.heroes[0].pos = Pos::new(0, 0, 0);
        s.heroes[1].pos = Pos::new(11, 11, 0);
    });
    (rules, state)
}

/// `player`'s whole fair turn on `state` with `memory` and `rng`, each command checked by [`fair`]
/// and applied: its commands, the last `EndTurn`.
fn fair_turn(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (memory, rng): (&mut Memory, &mut Rng),
) -> Vec<GameCommand> {
    let mut commands = Vec::new();
    while let Some(command) = fair(state, rules, player, (&mut *memory, &mut *rng)) {
        run(state, rules, player, command.clone());
        commands.push(command.clone());
        assert!(commands.len() < 64, "{commands:?}");
        if command == GameCommand::EndTurn {
            break;
        }
    }
    assert_eq!(commands.last(), Some(&GameCommand::EndTurn));
    commands
}

// covers: CPU-TRN-007
#[test]
fn a_variant_chooses_as_its_entry() {
    type Entry =
        fn(&GameState, &GameRuleset, PlayerId, &mut Memory, &mut Rng) -> Option<GameCommand>;
    let (rules, state) = wide();
    assert_eq!(Variant::default(), Variant::Faithful);
    for (variant, entry) in [
        (Variant::Faithful, choose as Entry),
        (Variant::Fair, choose_fair),
    ] {
        let (mut memory, mut rng) = (Memory::new(), stream());
        let (mut again, mut other) = (Memory::new(), stream());
        let command = variant.choose(&state, &rules, RED, &mut memory, &mut rng);
        assert!(command.is_some(), "{variant:?}");
        assert_eq!(command, entry(&state, &rules, RED, &mut again, &mut other));
        assert_eq!((&memory, &rng), (&again, &other), "{variant:?}");
    }
}

// covers: CPU-TRN-007
#[test]
fn fair_turns_apply_command_by_command_and_one_projection_gives_one_command() {
    let (rules, mut state) = wide();
    let (mut red, mut blue) = (Memory::new(), Memory::new());
    let (mut red_rng, mut blue_rng) = (stream(), Rng::for_stream(9, StreamId::seat(1)));
    for day in 1..=3 {
        assert_eq!((state.day(), state.turn_group()), (day, &[RED][..]));
        let commands = fair_turn(&mut state, &rules, RED, (&mut red, &mut red_rng));
        // Red's hero walks on day 1 (as the faithful's, to its town's entrance first).
        if day == 1 {
            assert!(commands.len() > 1, "{commands:?}");
        }
        // Blue's turn: red's memory holds today's turn without an errand; no world, no draw.
        assert_eq!(state.turn_group(), [BLUE]);
        let (kept, at) = (red.clone(), red_rng.clone());
        assert_eq!(fair(&state, &rules, RED, (&mut red, &mut red_rng)), None);
        assert_eq!((&red, &red_rng), (&kept, &at));
        fair_turn(&mut state, &rules, BLUE, (&mut blue, &mut blue_rng));
    }
}
