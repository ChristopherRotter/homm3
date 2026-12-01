//! The teams map committed under `fixtures/maps/` (E10 T6b; increment 1's design note
//! `E10-design.md` §17): an allied hot seat. Red and Blue, both human, are one team, Tan, the
//! computer's, the other; Red and Blue each hold a town, Tan a hero alone. Red's Orrin stands two
//! tiles west of Blue's Adela, so a step east meets her (GAM-TEM-003), and a walk south takes him
//! where neither has looked, which Blue then sees too (GAM-TEM-002); Tan, without a town, is out
//! after seven of its own turns (GAM-END-002), which leaves one team with its humans: the
//! conquest (GAM-END-004). Written by [`crate::writer`] as the town map (`towns_map.rs`); the
//! golden replay `teams-conquest-s1` plays it (`crates/h3-cli/tests/adventure_replays.rs`). The
//! test checks that the committed file reads to the map written here, imports with its teams,
//! towns and heroes, and that the replay's first commands meet Adela, give her a stack and show
//! Red's walk to Blue. It rewrites the file when `H3_WRITE_FIXTURES` is set (a change invalidates
//! the replays that name the map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::towns_map::{at, town, with_army};
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{AdventureCommand, ArmyCommand, ArmyRef, ArmySlot};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{
    Actor, Answer, Defeat, DefeatReason, EndReason, GameCommand, GameEvent, GameResult, GameState,
    Manage, apply,
};

/// The committed file's name.
const NAME: &str = "e10-teams-36.h3m";

/// Faction codes (`TOWNTYPE.TXT`, the writer's subclasses).
const CASTLE: u32 = 0;
const RAMPART: u32 = 1;
const INFERNO: u32 = 3;

/// Creature codes: Halberdiers, Archangels.
const HALBERDIER: u16 = 1;
const ARCHANGEL: u16 = 13;

/// The teams: Red and Blue the first, Tan and the colours nobody plays the second.
const TEAMS: w::Teams = w::Teams {
    count: 2,
    of_player: [0, 0, 1, 1, 1, 1, 1, 1],
};

/// The heroes' tiles by hero id (the map's order): Red's Orrin, Blue's Adela, Tan's hero.
pub(super) const HEROES: [(u8, u8); 3] = [(7, 10), (9, 10), (30, 30)];
/// The towns' positions (each entered two columns left of it): Red's Castle, Blue's Rampart.
const TOWNS: [(u8, u8); 2] = [(9, 5), (31, 5)];

/// The map: SoD, 36 × 36 of grass, no underground, no sea.
///
/// - Red (human, Castle) and Blue (human, Rampart) on team 0, Tan (the computer's, Inferno) on
///   team 1.
/// - Red's Orrin (hero 0) on (7, 10) with ten Archangels and five Halberdiers; Blue's Adela
///   (hero 1) on (9, 10) with three Archangels, her other slots empty; Tan's hero (hero 2) on
///   (30, 30), his type's army.
/// - Red's Castle on (9, 5), Blue's Rampart on (31, 5), each with the standard buildings and a
///   Fort; no main town, no hero generated. Tan holds no town.
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for (colour, faction, human) in [(0, CASTLE, true), (1, RAMPART, true), (2, INFERNO, false)] {
        players[colour] = Some(w::Player {
            human,
            computer: true,
            towns: 1 << faction,
        });
    }
    let [orrin, adela, calh] = HEROES;
    let mut objects = vec![
        w::MapObject::Hero(with_army(orrin, 0, 0, &[(ARCHANGEL, 10), (HALBERDIER, 5)])),
        w::MapObject::Hero(with_army(adela, 1, 9, &[(ARCHANGEL, 3)])),
        w::MapObject::Hero(with_army(calh, 2, 48, &[])),
    ];
    let [red, blue] = TOWNS;
    objects.push(w::MapObject::AnyTown(town(red, Some(CASTLE), Some(0))));
    objects.push(w::MapObject::AnyTown(town(blue, Some(RAMPART), Some(1))));
    w::Map {
        name: "Teams".into(),
        description: "E10 T6b: Red and Blue allied humans, Tan the computer's without a town"
            .into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects,
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: Some(TEAMS),
    }
}

// covers: GAM-TEM-001, GAM-TEM-002, GAM-TEM-003, GAM-END-002, GAM-END-004
#[test]
fn the_teams_map_is_committed_as_written() {
    let bytes = w::write(&map()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/maps")
        .join(NAME);
    if std::env::var_os("H3_WRITE_FIXTURES").is_some() {
        std::fs::write(&path, w::gzip(&bytes)).unwrap();
    }
    let file = std::fs::read(&path).unwrap();
    let written = read(&w::gzip(&bytes), &Limits::default()).unwrap();
    let committed = read(&file, &Limits::default()).unwrap();
    assert!(
        committed == written,
        "{NAME} is not the map written here: H3_WRITE_FIXTURES=1 rewrites it"
    );
    assert_eq!(committed.teams, Some(TEAMS));
    let setup = import(&committed, &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let (red, blue, tan) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let players: Vec<_> = (setup.players.iter())
        .map(|p| (p.colour, p.human, p.team))
        .collect();
    assert_eq!(players, [(0, true, 0), (1, true, 0), (2, false, 1)]);
    let heroes: Vec<_> = (setup.heroes.iter()).map(|h| (h.pos, h.owner)).collect();
    assert_eq!(
        heroes,
        [
            (at(HEROES[0]), red),
            (at(HEROES[1]), blue),
            (at(HEROES[2]), tan)
        ]
    );
    let mut state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    let adventure = state.adventure();
    let owners: Vec<_> = (adventure.map().towns().iter())
        .map(|&index| adventure.owner(index))
        .collect();
    assert_eq!(owners, [Some(red), Some(blue)]);
    assert!(adventure.allied(red, blue) && !adventure.allied(red, tan));
    // The replay's first commands: Orrin's step toward Adela meets her (GAM-TEM-003), his
    // Halberdiers go into her empty slot 1, the meeting closes, and his walk south explores what
    // neither had, for both (GAM-TEM-002).
    let (orrin, adela) = (HeroId::new(0), HeroId::new(1));
    let path = |tiles: &[(u8, u8)]| tiles.iter().map(|&tile| at(tile)).collect::<Vec<_>>();
    let play = |state: &mut GameState, command: GameCommand| {
        let mut events = Vec::new();
        apply(state, &FAITHFUL, Actor::Player(red), command, &mut events).unwrap();
        events
    };
    let met = play(
        &mut state,
        GameCommand::Adventure(AdventureCommand::MoveHero {
            hero: orrin,
            path: path(&[(8, 10), (9, 10)]),
        }),
    );
    assert!(
        met.iter()
            .any(|e| matches!(e, GameEvent::MeetingOpened { .. })),
        "{met:?}"
    );
    let slot = |hero, slot| ArmySlot {
        army: ArmyRef::Hero(hero),
        slot,
    };
    play(
        &mut state,
        GameCommand::Manage(Manage::Army(ArmyCommand::Move {
            from: slot(orrin, 1),
            to: slot(adela, 1),
        })),
    );
    play(&mut state, GameCommand::Answer(Answer::Close));
    let stacks = |state: &GameState, hero| {
        let hero = state.adventure().hero(hero).unwrap();
        hero.army.len()
    };
    assert_eq!((stacks(&state, orrin), stacks(&state, adela)), (1, 2));
    let before = state.adventure().explored(blue).unwrap().clone();
    let south: Vec<(u8, u8)> = (11..=15).map(|y| (8, y)).collect();
    play(
        &mut state,
        GameCommand::Adventure(AdventureCommand::MoveHero {
            hero: orrin,
            path: path(&south),
        }),
    );
    let adventure = state.adventure();
    assert_eq!(adventure.hero(orrin).unwrap().pos, at((8, 15)));
    let after = adventure.explored(blue).unwrap();
    assert!(after != &before, "Red's walk is Blue's too");
    assert_eq!(adventure.explored(red), adventure.explored(blue));
    // Then every player ends its turns: Tan, without a town, is out at the first check after its
    // seventh End Turn, Red's day-8 turn start (a human's), which leaves Red and Blue's team: the
    // conquest (GAM-END-002, -004), at the replay's last command.
    let mut ends = 0;
    while !state.is_over() {
        let player = PlayerId::new(ends % 3);
        let mut events = Vec::new();
        let actor = Actor::Player(player);
        apply(
            &mut state,
            &FAITHFUL,
            actor,
            GameCommand::EndTurn,
            &mut events,
        )
        .unwrap();
        ends += 1;
    }
    assert_eq!((ends, state.day()), (21, 8));
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    assert_eq!(state.result(), Some(result));
    let defeat = Defeat {
        day: 8,
        why: DefeatReason::DaysOut,
    };
    assert_eq!(state.defeated(tan), Some(defeat));
    assert_eq!((state.defeated(red), state.defeated(blue)), (None, None));
}
