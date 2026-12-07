//! The env's Castle Gate (E09 T79b, action encoding v29; TWN-CGT-001, the town epic's design note
//! §154) on the town map ([`gate_env`]): red's main town, its random town and the neutral Inferno
//! (made red's) are Infernos with the gate, red and blue one team. Red's main town's visitor, its
//! starting hero, may go to the random town, whose entrance is free (the Inferno's holds blue's
//! hero): its slot's entry, [`CASTLE_GATE_BASE`] plus the slot, is the one gate entry legal, that
//! entrance alone in its tile mask ([`check_gate`]); its action decodes to the listed gate, encodes
//! back and steps the hero onto that entrance, free. The gate of blue's hero at red's Inferno,
//! listed for red with `TWN-QUIRK-29`'s flag on (`faithful`), has no entry (the command's, not the
//! env's). Another slot, a tile that is no town's entrance, a building other than 0 and the
//! neutral seat name nothing; a town's entrance that is no destination names the gate `apply`
//! refuses, changing nothing.

use h3_contracts::TownId;
use h3_towns::{BuildingsSetup, SlotSet, TownCommandError, TownFaction};

use super::towns::{entrances, town_setup};
use super::*;

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The Castle Gate's slot in the Inferno's record (`packs/base/towns.toml`; the original's
/// building 22).
const GATE_SLOT: u8 = 19;

/// Red's main town, its random town and the neutral Inferno of the town map.
const MAIN: TownId = TownId::new(0);
const OTHER: TownId = TownId::new(1);
const INFERNO: TownId = TownId::new(2);

/// The town map at difficulty 1, endless, red and blue one team: [`MAIN`], [`OTHER`] and
/// [`INFERNO`] Infernos of red's with the gate alone built, blue's first hero on [`INFERNO`]'s
/// entrance.
fn gate_env() -> AdventureEnv {
    let rules = &*FAITHFUL;
    let inferno = rules.core().faction_by_key("base:inferno").unwrap();
    let plain = town_setup(rules, 1);
    let probe = AdventureEnv::new(rules.clone(), plain.clone(), 173, 21)
        .unwrap()
        .endless();
    let gates = entrances(probe.state());
    let object = probe
        .state()
        .adventure()
        .map()
        .town_object(INFERNO)
        .unwrap();
    let mut setup = (*plain).clone();
    for town in [MAIN, OTHER, INFERNO] {
        let town = &mut setup.towns[town.index()];
        town.faction = TownFaction::Fixed(inferno);
        town.buildings = BuildingsSetup::Custom {
            built: SlotSet::EMPTY.with(GATE_SLOT),
            forbidden: SlotSet::EMPTY,
        };
    }
    setup.map.objects[object].owner = Some(RED);
    setup.players[1].team = setup.players[0].team;
    let blue = setup.heroes.iter_mut().find(|hero| hero.owner == BLUE);
    blue.unwrap().pos = gates[INFERNO.index()];
    AdventureEnv::new(rules.clone(), Arc::new(setup), 173, 21)
        .unwrap()
        .endless()
}

/// A [`CASTLE_GATE_BASE`] entry's `tiles` for `player` agree with the listed `commands` (E09
/// T79b): the entrances of the destinations of the listed gates whose visitor is the hero in the
/// entry's slot (the player's: an ally's visitor holds none of its slots), each decoding to its
/// gate, which encodes back to the action.
pub(super) fn check_gate(
    env: &AdventureEnv,
    (player, entry): (PlayerId, usize),
    commands: &[GameCommand],
    tiles: &[bool],
) -> Result<(), TestCaseError> {
    let (state, rules) = (env.state(), env.rules());
    let hero = hero_in_slot(state, player, entry - CASTLE_GATE_BASE);
    let mut expected: Vec<(u32, &GameCommand)> = commands
        .iter()
        .filter_map(|command| match command {
            GameCommand::Town(TownCommand::CastleGate { town, target })
                if hero.is_some() && state.adventure().town_visitor(*town) == hero =>
            {
                Some((town_tile(state, *target).unwrap(), command))
            }
            _ => None,
        })
        .collect();
    expected.sort_unstable_by_key(|&(tile, _)| tile);
    let masked: Vec<u32> = (0u32..)
        .zip(tiles)
        .filter(|&(_, &t)| t)
        .map(|(i, _)| i)
        .collect();
    let listed: Vec<u32> = expected.iter().map(|&(tile, _)| tile).collect();
    prop_assert_eq!(masked, listed, "entry {}", entry);
    for (tile, command) in expected {
        let action = Action::map(entry, tile);
        let decoded = action::decode(state, rules, player, action);
        prop_assert_eq!(decoded.as_ref(), Some(command), "entry {}", entry);
        prop_assert_eq!(action::encode(state, rules, player, command), Some(action));
    }
    Ok(())
}

// covers: TWN-CGT-001
#[test]
fn a_gate_action_names_its_hero_by_the_slot_and_the_destination_by_its_entrance() {
    let mut env = gate_env();
    let (state, rules) = (env.state(), env.rules());
    let adventure = state.adventure();
    let hero = adventure.town_visitor(MAIN).unwrap();
    let ally = adventure.town_visitor(INFERNO).unwrap();
    assert_eq!(adventure.hero(hero).unwrap().owner, RED);
    assert_eq!(adventure.hero(ally).unwrap().owner, BLUE);
    let commands = legal_commands(state, rules, Actor::Player(RED));
    let listed: Vec<&GameCommand> = commands
        .iter()
        .filter(|command| matches!(command, GameCommand::Town(TownCommand::CastleGate { .. })))
        .collect();
    let gate = |town, target| GameCommand::Town(TownCommand::CastleGate { town, target });
    // Red's own visitor to the free town; blue's at red's Inferno too (TWN-QUIRK-29's flag on).
    assert_eq!(listed, [&gate(MAIN, OTHER), &gate(INFERNO, OTHER)]);
    let slot = (0..HERO_SLOTS)
        .find(|&slot| hero_in_slot(state, RED, slot) == Some(hero))
        .unwrap();
    let to = town_tile(state, OTHER).unwrap();
    let action = Action::castle_gate(slot, to);
    assert_eq!(
        action::encode(state, rules, RED, &gate(MAIN, OTHER)),
        Some(action)
    );
    assert_eq!(
        action::decode(state, rules, RED, action),
        Some(gate(MAIN, OTHER))
    );
    assert!(legal_by_masks(&env, Seat::Player(RED), action));
    // Of the eight entries the visitor's alone, the destination's entrance its one tile; the
    // ally's visitor's gate has no entry.
    let mut entries = [false; ENTRY_COUNT];
    env.legal_mask(RED, &mut entries);
    let legal: Vec<usize> = (CASTLE_GATE_BASE..ENTRY_COUNT)
        .filter(|&entry| entries[entry])
        .collect();
    assert_eq!(legal, [CASTLE_GATE_BASE + slot]);
    let mut tiles = Vec::new();
    for entry in CASTLE_GATE_BASE..ENTRY_COUNT {
        env.tile_mask(RED, entry, &mut tiles);
        check_gate(&env, (RED, entry), &commands, &tiles).unwrap();
    }
    env.tile_mask(RED, CASTLE_GATE_BASE + slot, &mut tiles);
    assert_eq!(tiles.iter().filter(|&&t| t).count(), 1);
    assert!(tiles[to as usize]);
    assert_eq!(
        action::encode(state, rules, RED, &gate(INFERNO, OTHER)),
        None
    );
    // A town without a visitor has no gate entry either.
    assert_eq!(action::encode(state, rules, RED, &gate(OTHER, MAIN)), None);
    // Nothing else names a gate: a hero visiting no town, an empty slot, a tile that is no town's
    // entrance, a building other than 0, the neutral seat.
    let roamer = (0..HERO_SLOTS)
        .find(|&s| hero_in_slot(state, RED, s).is_some_and(|h| h != hero))
        .unwrap();
    let count = u32::try_from(env.tile_count()).unwrap();
    let elsewhere = (0..count)
        .find(|&t| {
            state
                .adventure()
                .map()
                .town_at(tile_pos(state, t).unwrap())
                .is_none()
        })
        .unwrap();
    for none in [
        Action::castle_gate(roamer, to),
        Action::castle_gate(HERO_SLOTS - 1, to),
        Action::castle_gate(slot, elsewhere),
        Action::Adventure(MapAction {
            entry: CASTLE_GATE_BASE + slot,
            tile: to,
            building: 1,
        }),
    ] {
        assert_eq!(action::decode(state, rules, RED, none), None, "{none:?}");
    }
    assert_eq!(action::decode(state, rules, Seat::Neutral, action), None);
    env.tile_mask(Seat::Neutral, CASTLE_GATE_BASE + slot, &mut tiles);
    assert!(!tiles.contains(&true));
    // A town's entrance that is no destination (the Inferno's, held by blue's hero) names the gate
    // `apply` refuses, changing nothing.
    let held = Action::castle_gate(slot, town_tile(state, INFERNO).unwrap());
    let hash = env.state_hash();
    assert_eq!(
        env.step(RED, held),
        Err(StepError::Rejected(GameCommandError::Town(
            TownCommandError::Target
        )))
    );
    assert_eq!(env.state_hash(), hash);
    // The step: onto the destination's entrance, free.
    let points = env.state().adventure().hero(hero).unwrap().movement;
    env.step(RED, action).unwrap();
    let adventure = env.state().adventure();
    let moved = adventure.hero(hero).unwrap();
    let entrance = entrances(env.state())[OTHER.index()];
    assert_eq!((moved.pos, moved.movement), (entrance, points));
    assert_eq!(adventure.town_visitor(OTHER), Some(hero));
}
