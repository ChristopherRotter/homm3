//! The moves map committed under `fixtures/maps/` (E12 T39; increment 4's design note
//! `E12-design.md` §56, §68): Red's flyer and the computer Blue's, each beside a monster on its
//! way, for a flight stopped there (`FlyTo`, ADV-MOV-016). Written by [`crate::writer`];
//! the golden replay `moves-flight-s1` plays it (`crates/h3-cli/tests/adventure_replays.rs`), its
//! Blue turn the one the original's computer player gives here where its hero drew a high fight
//! factor (CPU-SIM-014; with a low one it goes round the Gnolls). The tests check that the
//! committed file reads to the map written here and imports as written, and play Blue's turn. They
//! rewrite the file when `H3_WRITE_FIXTURES` is set (a change invalidates the replays that name
//! the map by content hash, ADV-Q2). §68's patrolling hero has a map of its own
//! (`patrols_map.rs`).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::sea_map::{hero, plain, template, wearing};
use crate::model::RawMap;
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{AdventureCommand, Pos};
use h3_contracts::{HeroId, PlayerId};
use h3_game::computer::{Memory, choose};
use h3_game::{Actor, GameCommand, GameState, NoopSink, apply};
use h3_kernel::{Rng, StreamId};

/// The committed file's name.
const NAME: &str = "e12-moves-36.h3m";

/// The game's `Objects.txt` lines of a Gnoll and a treasure chest.
const GNOLLS: &str = "AVWgnll0.def 011111111111111111111111111111111111111111111111 \
                      100000000000000000000000000000000000000000000000 111111111 000000001 \
                      54 98 2 0";
const CHEST: &str = "AVTchst0.def 011111111111111111111111111111111111111111111111 \
                     100000000000000000000000000000000000000000000000 111111111 011111111 \
                     101 0 5 0";

/// Angel Wings (`ARTRAITS.TXT` order) and its slot, the shoulders (`ArtSlots.txt` order).
const WINGS: u16 = 72;
const SHOULDERS: usize = 1;

/// The heroes' tiles, owners and types by hero id (the map's order), each wearing the wings:
/// Red's Tyris, Blue's Adela.
const HEROES: [((u8, u8), u8, u8); 2] = [((3, 4), 0, 6), ((28, 20), 1, 9)];
/// The Gnolls' tiles and counts: each guards the row its flyer goes along. Blue's are few enough
/// for its Adela to beat: the computer's search makes a tile a stop where a guard it could beat
/// stands, and only flies over one that a stronger guard holds (`entrance_guarded`). What the
/// fight costs it, by its fight factor (CPU-SIM-014), decides between the corridor and the way round.
const GNOLLS_AT: [((u8, u8), u16); 2] = [((7, 5), 200), ((24, 21), 10)];
/// The rock (corners), which no flight crosses: a wall down column 14 between the two players'
/// halves, and the walls that make Adela's way a corridor along row 20 past the Gnolls in the
/// south one.
const ROCK: [((u8, u8), (u8, u8)); 4] = [
    ((14, 0), (14, 35)),
    ((20, 19), (27, 19)),
    ((20, 21), (23, 21)),
    ((25, 21), (27, 21)),
];
/// The treasure chest beyond Blue's Gnolls, Blue's nearest object.
const CHEST_TILE: (u8, u8) = (20, 20);

/// The map: SoD, 36 × 36 of grass with [`ROCK`], no underground, no towns.
///
/// - Red (human) and Blue (the computer's alone), each without a town.
/// - Red's Tyris (hero 0) on (3, 4), Blue's Adela (hero 1) on (28, 20), each its type's army and
///   Angel Wings.
/// - Savage Gnolls that never flee, 200 on (7, 5) and 10 on (24, 21); a treasure chest on
///   (20, 20).
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for (player, human) in players.iter_mut().zip([true, false]) {
        *player = Some(w::Player {
            human,
            computer: true,
            towns: 1,
        });
    }
    let mut objects: Vec<w::MapObject> = HEROES
        .iter()
        .map(|&(tile, owner, hero_type)| {
            let mut h = hero(tile, owner, hero_type);
            wearing(&mut h, SHOULDERS, WINGS, Vec::new());
            w::MapObject::Hero(h)
        })
        .collect();
    for (tile, count) in GNOLLS_AT {
        objects.push(w::MapObject::Monster(w::Monster {
            tile,
            template: template(GNOLLS),
            count,
            disposition: 4,
            never_flees: true,
            fixed_count: true,
            treasure: None,
        }));
    }
    objects.push(plain(CHEST, CHEST_TILE));
    w::Map {
        name: "Moves".into(),
        description: "E12 T39: flights that stop beside a monster".into(),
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

fn at((x, y): (u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), 0)
}

fn committed() -> RawMap {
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
    committed
}

// covers: ADV-MOV-016, CPU-WLK-003, CPU-SIM-014
#[test]
fn both_flyers_stop_beside_the_gnolls_on_their_way_and_fly_on() {
    let rules = &*FAITHFUL;
    let setup = import(&committed(), rules).unwrap();
    setup.validate(rules).unwrap();
    let placed: Vec<_> = (setup.heroes.iter())
        .map(|h| (h.pos, h.owner.index()))
        .collect();
    let expected = HEROES.map(|(tile, owner, _)| (at(tile), usize::from(owner)));
    assert_eq!(placed, expected);
    let mut state = GameState::new(rules, &setup, 1).unwrap();
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    assert_eq!(
        (state.human(red), state.human(blue)),
        (Some(true), Some(false))
    );
    let guarded = |state: &GameState, pos| {
        let guard = state.adventure().guard_of(rules.adventure(), pos);
        guard.is_some()
    };
    let stands = |state: &GameState, hero| state.adventure().hero(hero).map(|h| h.pos);
    // Red's turn, the replay's: along the row past the 200 Gnolls as far as it sees, stopped
    // beside them, then on.
    let row: Vec<Pos> = (4..=10).map(|x| at((x, 4))).collect();
    let hero = HeroId::new(0);
    let flight = AdventureCommand::FlyTo {
        hero,
        path: row[..5].to_vec(),
        stop: 2,
    };
    let on = AdventureCommand::MoveHero {
        hero,
        path: row[3..].to_vec(),
    };
    for (command, tile) in [
        (GameCommand::Adventure(flight), row[2]),
        (GameCommand::Adventure(on), row[6]),
        (GameCommand::EndTurn, row[6]),
    ] {
        let actor = Actor::Player(red);
        apply(&mut state, rules, actor, command, &mut NoopSink).unwrap();
        assert_eq!(
            (stands(&state, hero), state.has_decision(red)),
            (Some(tile), false)
        );
    }
    assert!(guarded(&state, row[2]) && !guarded(&state, row[6]));
    // Blue's whole turn by the computer player: nothing refused and no battle, and it takes the
    // chest. Adela fights at 0.48 to 0.80 (a Cleric's 0.80 times her two draws, CPU-SIM-014). The
    // policy's stream 6 draws her 100 and 102 (0.78): the Gnolls cost her less than the way round,
    // so she stops beside them by flights alone, on each of their three tiles, and goes on. Stream
    // 1's lower one makes them dearer: she goes round by the row north of the wall, past no guard.
    let played = |seed| {
        let mut state = state.clone();
        let mut memory = Memory::default();
        let mut stream = Rng::for_stream(seed, StreamId::AGENT);
        let mut stops = 0;
        while let Some(command) = choose(&state, rules, blue, &mut memory, &mut stream) {
            let actor = Actor::Player(blue);
            apply(&mut state, rules, actor, command.clone(), &mut NoopSink).unwrap();
            assert!(state.battle(blue).is_none());
            if let GameCommand::Adventure(AdventureCommand::FlyTo { hero, path, stop }) = command {
                let tile = path[usize::try_from(stop).unwrap()];
                assert_eq!((hero, stands(&state, hero)), (HeroId::new(1), Some(tile)));
                assert!(guarded(&state, tile));
                stops += 1;
            }
        }
        // The objects: the Gnolls' two, then the chest, gone.
        let gone = [0, 1, 2].map(|index| state.adventure().is_removed(index));
        assert_eq!(gone, [false, false, true]);
        stops
    };
    assert_eq!([6, 1].map(played), [3, 0]);
}
