//! The fair variant (E31 T6f1; [`choose_fair`], ADR-0030 point 14, CPU-TRN-007): the port on its
//! player's world with the human's fog. **One projection, one command:** two games that show the
//! player one projection give one command and one memory, and leave its stream alike (the game and
//! its own world; the game with another player's hidden facts moved). **Accepted:** every command
//! applies to the game. **No world outside its turn:** another player's turn, or another player's
//! level-up holding the game, gives none and draws nothing.

use h3_adventure::{Holds, ObjectSetup, TileMask};
use h3_content::{ResourceId, TerrainId};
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
/// beside its town, blue's on (11, 11) behind rock (red's hero explores the map and would beat it),
/// most of the map unexplored.
fn wide() -> (GameRuleset, GameState) {
    let rules = towns::tests::rules_sized(40, 12);
    let state = towns::tests::game(&rules, 0, |s| {
        let grass = s.map.tiles[0];
        s.map.width = 12;
        s.map.height = 12;
        s.map.tiles = vec![grass; 144];
        s.heroes[0].pos = Pos::new(0, 0, 0);
        s.heroes[1].pos = Pos::new(11, 11, 0);
        for (x, y) in [(10, 10), (11, 10), (10, 11)] {
            s.map.tiles[y * 12 + x].terrain = TerrainId::from_raw(1);
        }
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
    let explored = |state: &GameState| {
        let tiles = (0..144).map(|at| Pos::new(at % 12, at / 12, 0));
        let seen = |&pos: &Pos| state.adventure().is_explored(RED, pos);
        tiles.filter(seen).count()
    };
    let start = explored(&state);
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
    // Its hero went where the map was dark (E31 T7c), as the original's computer does.
    assert!(
        explored(&state) > start + 36,
        "{start} {}",
        explored(&state)
    );
}

// covers: CPU-TRN-007
#[test]
fn a_fair_hero_walks_into_a_teleporter_to_see_where_it_leads() {
    // E31 T7c: red's hero and town shut in by rock, a one-way monolith the only way out; its exit
    // lies in the dark, so red's world shows none (the faithful player's state does). Blue's hero
    // behind rock as in [`wide`].
    let (rules, _) = wide();
    let mut state = towns::tests::game(&rules, 0, |s| {
        let grass = s.map.tiles[0];
        s.map.width = 12;
        s.map.height = 12;
        s.map.tiles = vec![grass; 144];
        let wall = (0..12).map(|y| (6, y));
        for (x, y) in wall.chain([(10, 10), (11, 10), (10, 11)]) {
            s.map.tiles[y * 12 + x].terrain = TerrainId::from_raw(1);
        }
        s.heroes[0].pos = Pos::new(0, 0, 0);
        s.heroes[1].pos = Pos::new(11, 11, 0);
        for (k, x) in [("t:entrance", 4), ("t:exit", 9)] {
            s.map.objects.push(ObjectSetup {
                object_type: rules.adventure().object_type_by_key(k),
                holds: Holds::Nothing,
                ..garrison(&rules, Pos::new(x, 3, 0), None)
            });
        }
    });
    let crossed = |state: &GameState| {
        let mut red = state.adventure().heroes().iter().filter(|h| h.owner == RED);
        red.any(|hero| hero.pos.x > 6)
    };
    let (mut memory, mut rng) = (Memory::new(), stream());
    for _ in 0..3 {
        if crossed(&state) {
            break;
        }
        fair_turn(&mut state, &rules, RED, (&mut memory, &mut rng));
        run(&mut state, &rules, BLUE, GameCommand::EndTurn);
    }
    assert!(crossed(&state));
}

/// An empty map garrison of the test part's `t:garrison` at `anchor`, `owner`'s or neutral,
/// entered there.
fn garrison(rules: &GameRuleset, anchor: Pos, owner: Option<PlayerId>) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        anchor,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:garrison"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: Holds::Garrison {
            army: vec![],
            removable: true,
        },
        owner,
    }
}

/// The index of the object anchored at `anchor` in `state`.
fn object_at(state: &GameState, anchor: Pos) -> u32 {
    let at = (0..)
        .map_while(|at| {
            state
                .adventure()
                .object(at)
                .map(|object| (at, object.anchor))
        })
        .find(|&(_, object)| object == anchor)
        .map(|(at, _)| at)
        .unwrap();
    u32::try_from(at).unwrap()
}

// covers: CPU-TRN-007
#[test]
fn a_fair_command_names_a_map_garrison_by_the_games_index() {
    // E31 T6g's sweep: the world numbers its objects anew, so red's garrison beside its hero has a
    // lower index in red's world when a neutral one red never saw comes before it; the command chosen
    // on the world names it by the game's index, each army command's slots alike.
    let (rules, _) = wide();
    let (far, near) = (Pos::new(11, 1, 0), Pos::new(2, 0, 0));
    let state = towns::tests::game(&rules, 0, |s| {
        let grass = s.map.tiles[0];
        s.map.width = 12;
        s.map.height = 12;
        s.map.tiles = vec![grass; 144];
        s.heroes[0].pos = Pos::new(0, 0, 0);
        s.heroes[1].pos = Pos::new(11, 11, 0);
        s.map.objects.push(garrison(&rules, far, None));
        s.map.objects.push(garrison(&rules, near, Some(RED)));
    });
    let world = state.world(&rules, RED, WORLD_SEED);
    let (game_at, world_at) = (object_at(&state, near), object_at(&world, near));
    assert!(world_at < game_at, "{world_at} {game_at}");
    let garrison = |at| ArmySlot {
        army: ArmyRef::MapGarrison(at),
        slot: 0,
    };
    let hero = ArmySlot {
        army: ArmyRef::Hero(HeroId::new(0)),
        slot: 1,
    };
    let army = |command| GameCommand::Manage(Manage::Army(command));
    for (chosen, played) in [
        (
            ArmyCommand::Move {
                from: hero,
                to: garrison(world_at),
            },
            ArmyCommand::Move {
                from: hero,
                to: garrison(game_at),
            },
        ),
        (
            ArmyCommand::Split {
                from: garrison(world_at),
                to: hero,
                count: 1,
            },
            ArmyCommand::Split {
                from: garrison(game_at),
                to: hero,
                count: 1,
            },
        ),
        (
            ArmyCommand::Dismiss {
                at: garrison(world_at),
            },
            ArmyCommand::Dismiss {
                at: garrison(game_at),
            },
        ),
    ] {
        assert_eq!(in_game(army(chosen), &state, &world), army(played));
    }
    assert_eq!(
        in_game(GameCommand::EndTurn, &state, &world),
        GameCommand::EndTurn
    );
}
