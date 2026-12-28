//! The patrols map committed under `fixtures/maps/` (E12 T40; increment 4's design note
//! `E12-design.md` §61, §68; GAM-HER-007): the computer Blue's three heroes, one with a patrol of
//! radius 3, one of radius 0 and one without, each beside gold it wants, and a Prison beside Red's
//! hero whose prisoner has a patrol of its own. Written by [`crate::writer`], which writes no
//! patrol: the bytes are set in the map read back ([`built`]). The golden replay
//! `patrols-turns-s1` plays it (`crates/h3-cli/tests/adventure_replays.rs`), its Blue turns those
//! the original's computer player gives here. The tests check that the committed file reads to the
//! map built here and imports its patrols, and play the replay's two days, with the patrols and
//! without. They rewrite the file when `H3_WRITE_FIXTURES` is set (a change invalidates the
//! replays that name the map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::encode::encode;
use super::play::FAITHFUL;
use super::sea_map::{hero, template};
use crate::model::{Body, RawMap};
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{AdventureCommand, Patrol, Pos};
use h3_contracts::{HeroId, PlayerId};
use h3_game::computer::{Memory, choose};
use h3_game::{Actor, GameCommand, GameEvent, GameState, HiredPart, apply};
use h3_kernel::{Rng, StreamId};

/// The committed file's name.
const NAME: &str = "e12-patrols-36.h3m";

/// The game's `Objects.txt` lines of the gold and the wood pile.
const GOLD: &str = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
                    100000000000000000000000000000000000000000000000 111111111 000000001 \
                    79 6 5 0";
const WOOD: &str = "AVTwood0.def 011111111111111111111111111111111111111111111111 \
                    100000000000000000000000000000000000000000000000 111111111 000000001 \
                    79 0 5 0";

/// The heroes' tiles, owners and types by hero id (the map's order): Red's Orrin, then Blue's
/// Adela, Ufretin and Arlach.
const HEROES: [((u8, u8), u8, u8); 4] = [
    ((4, 4), 0, 0),
    ((24, 6), 1, 9),
    ((24, 20), 1, 17),
    ((24, 30), 1, 81),
];
/// Their patrol radii: Adela keeps within 3 tiles, Ufretin never moves, the others are free.
const RADII: [Option<u8>; 4] = [None, Some(3), Some(0), None];
/// The Prison's tile, its entrance (it blocks the tile west of it too), and its prisoner's type
/// and radius: Valeska.
const PRISON: ((u8, u8), u8, u8) = ((8, 4), 1, 2);
/// The rock (corners), which nobody crosses: a wall down column 14 between Red's part and Blue's,
/// and two across Blue's, a part for each of its heroes.
const ROCK: [((u8, u8), (u8, u8)); 3] = [
    ((14, 0), (14, 35)),
    ((15, 13), (35, 13)),
    ((15, 25), (35, 25)),
];
/// The piles by object index: the wood inside Adela's patrol, the gold one step outside it, the
/// gold beside Ufretin and the gold in Arlach's part.
const PILES: [((u8, u8), &str); 4] = [
    ((22, 6), WOOD),
    ((24, 10), GOLD),
    ((25, 20), GOLD),
    ((27, 30), GOLD),
];

/// The map before its patrols: SoD, 36 × 36 of grass with [`ROCK`], no underground, no towns.
///
/// - Red (human) and Blue (the computer's alone), each without a town.
/// - [`HEROES`], [`PRISON`] and [`PILES`]; each hero and the prisoner its type's army.
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for (player, human) in players.iter_mut().zip([true, false]) {
        *player = Some(w::Player {
            human,
            computer: true,
            towns: 1,
        });
    }
    let mut objects: Vec<w::MapObject> = (HEROES.iter())
        .map(|&(tile, owner, hero_type)| w::MapObject::Hero(hero(tile, owner, hero_type)))
        .collect();
    let (tile, prisoner, _) = PRISON;
    objects.push(w::MapObject::Prison(w::Prison {
        tile,
        prisoner: hero(tile, 0xFF, prisoner),
    }));
    objects.extend(PILES.map(|(tile, line)| {
        w::MapObject::Pile(w::Pile {
            tile,
            template: template(line),
            amount: 5,
            guards: None,
        })
    }));
    w::Map {
        name: "Patrols".into(),
        description: "E12 T40: heroes with a patrol".into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: ROCK
            .map(|(from, to)| w::Patch {
                terrain: w::Terrain::Rock,
                from,
                to,
            })
            .to_vec(),
        roads: Vec::new(),
        players,
        objects,
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    }
}

/// The map as built here: the writer's, read back, with its heroes' and its prisoner's patrols.
fn built() -> RawMap {
    let bytes = w::gzip(&w::write(&map()).unwrap());
    let mut raw = read(&bytes, &Limits::default()).unwrap();
    let mut radii = RADII.into_iter().chain([Some(PRISON.2)]);
    for object in &mut raw.objects {
        if let Body::Hero(hero) = &mut object.body {
            hero.patrol = radii.next().unwrap().unwrap_or(u8::MAX);
        }
    }
    assert_eq!(radii.next(), None);
    raw
}

/// The committed map, read.
fn committed() -> RawMap {
    let raw = built();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/maps")
        .join(NAME);
    if std::env::var_os("H3_WRITE_FIXTURES").is_some() {
        std::fs::write(&path, w::gzip(&encode(&raw))).unwrap();
    }
    let committed = read(&std::fs::read(&path).unwrap(), &Limits::default()).unwrap();
    assert!(
        committed == raw,
        "{NAME} is not the map built here: H3_WRITE_FIXTURES=1 rewrites it"
    );
    committed
}

fn at((x, y): (u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), 0)
}

/// The two players and Blue's heroes by [`HEROES`]' order.
const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const ADELA: HeroId = HeroId::new(1);
const UFRETIN: HeroId = HeroId::new(2);
const ARLACH: HeroId = HeroId::new(3);
/// The hero the Prison holds: the prisoners' ids follow the placed heroes'.
const VALESKA: HeroId = HeroId::new(4);

/// `player`'s `command`, applied; its events.
fn step(state: &mut GameState, player: PlayerId, command: &GameCommand) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let result = apply(
        state,
        &FAITHFUL,
        Actor::Player(player),
        command.clone(),
        &mut events,
    );
    assert_eq!(result, Ok(()), "{command:?}");
    events
}

fn stands(state: &GameState, hero: HeroId) -> Pos {
    state.adventure().hero(hero).unwrap().pos
}

/// Blue's whole turn by the original's computer player, nothing refused and no battle: the heroes
/// that moved, in turn, each once per run of moves.
fn blue_turn(state: &mut GameState, memory: &mut Memory, stream: &mut Rng) -> Vec<HeroId> {
    let mut movers = Vec::new();
    while let Some(command) = choose(state, &FAITHFUL, BLUE, memory, stream) {
        println!("{command:?}");
        step(state, BLUE, &command);
        assert!(state.battle(BLUE).is_none());
        if let GameCommand::Adventure(AdventureCommand::MoveHero { hero, .. }) = command
            && movers.last() != Some(&hero)
        {
            movers.push(hero);
        }
    }
    movers
}

/// Which of [`PILES`] were taken (the Prison is the map's object 0).
fn taken(state: &GameState) -> [bool; 4] {
    [1, 2, 3, 4].map(|index| state.adventure().is_removed(index))
}

// covers: GAM-HER-007
#[test]
fn the_patrols_map_is_committed_as_built_and_imports_its_patrols() {
    let setup = import(&committed(), &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let placed: Vec<_> = (setup.heroes.iter())
        .map(|h| (h.pos, h.owner, h.patrol))
        .collect();
    let patrol = |tile, radius| Patrol {
        centre: at(tile),
        radius,
    };
    let expected: Vec<_> = (HEROES.into_iter().zip(RADII))
        .map(|((tile, owner, _), radius)| {
            let patrol = radius.map(|radius| patrol(tile, radius));
            (at(tile), PlayerId::new(owner), patrol)
        })
        .collect();
    assert_eq!(placed, expected);
    let held: Vec<_> = setup.prisoners.iter().map(|h| h.patrol).collect();
    assert_eq!(held, [Some(patrol(PRISON.0, PRISON.2))]);
    let state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    assert_eq!(
        (state.human(RED), state.human(BLUE)),
        (Some(true), Some(false))
    );
}

// covers: GAM-HER-007, CPU-TRN-003, CPU-PLN-002, CPU-WLK-011
#[test]
fn blue_keeps_its_patrols_and_red_s_freed_hero_walks_out_of_its_own() {
    let setup = import(&committed(), &FAITHFUL).unwrap();
    let mut state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    let (mut memory, mut stream) = (Memory::default(), Rng::for_stream(1, StreamId::AGENT));
    let walk = |hero, path: &[(u8, u8)]| {
        GameCommand::Adventure(AdventureCommand::MoveHero {
            hero,
            path: path.iter().copied().map(at).collect(),
        })
    };
    // Red's Orrin frees Valeska, whose patrol her new owner is told with her other parts.
    let freed = step(
        &mut state,
        RED,
        &walk(HeroId::new(0), &[(5, 5), (6, 5), (7, 5), (8, 4)]),
    );
    let told: Vec<_> = (freed.iter())
        .filter_map(|event| match event {
            GameEvent::HiredPartSeen {
                hero,
                part: HiredPart::Patrol(patrol),
                ..
            } => Some((*hero, *patrol)),
            _ => None,
        })
        .collect();
    let patrol = Patrol {
        centre: at(PRISON.0),
        radius: PRISON.2,
    };
    assert_eq!(told, [(VALESKA, patrol)]);
    step(&mut state, RED, &GameCommand::EndTurn);
    // Blue's first day: the hero without a patrol first; Ufretin never.
    let movers = blue_turn(&mut state, &mut memory, &mut stream);
    assert_eq!(movers, [ARLACH, ADELA]);
    // A human's hero is held by no patrol: hers walks out of it.
    let out: Vec<_> = (9..=12).map(|x| (x, 5)).collect();
    step(&mut state, RED, &walk(VALESKA, &out));
    let own = state.adventure().patrol(VALESKA).unwrap();
    assert!(own == patrol && !own.allows(0, stands(&state, VALESKA)));
    step(&mut state, RED, &GameCommand::EndTurn);
    blue_turn(&mut state, &mut memory, &mut stream);
    // The wood inside Adela's patrol taken, the gold one step outside it and the gold beside
    // Ufretin left.
    assert_eq!(taken(&state), [true, false, false, true]);
    let adela = state.adventure().patrol(ADELA).unwrap();
    assert!(adela.allows(0, stands(&state, ADELA)));
    assert_eq!(stands(&state, UFRETIN), at(HEROES[2].0));
}

/// The same map without its patrols: every pile taken.
// covers: GAM-HER-007
#[test]
fn without_their_patrols_blue_s_heroes_take_every_pile() {
    let mut raw = committed();
    for object in &mut raw.objects {
        if let Body::Hero(hero) = &mut object.body {
            hero.patrol = u8::MAX;
        }
    }
    let setup = import(&raw, &FAITHFUL).unwrap();
    let mut state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    let (mut memory, mut stream) = (Memory::default(), Rng::for_stream(1, StreamId::AGENT));
    for _ in 0..2 {
        step(&mut state, RED, &GameCommand::EndTurn);
        blue_turn(&mut state, &mut memory, &mut stream);
    }
    assert_eq!(taken(&state), [true; 4]);
}
