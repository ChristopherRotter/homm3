//! The start map committed under `fixtures/maps/` (E10 T15c; increment 3's design note
//! `E10-design.md` §50): the map of the starting bonus's and the handicap's golden replays
//! `start-*` (`crates/h3-cli/tests/adventure_replays.rs`), each choosing them in its
//! `[[players]]`. Red (human, Castle) holds a Castle, a Sawmill and an Ore Pit and two heroes,
//! Valeska placed before Orrin, the list's first by type (GAM-BON-004: the bonus's treasure goes
//! to the first placed); Blue (human, any faction: a Random choice) a random town and no hero
//! (GAM-BON-001: Random draws gold or resource; GAM-BON-003: the resource of the faction the
//! build draws; the Artifact gives nothing, `ADV-QUIRK-70`); Tan (the computer's, Tower) a
//! Tower, a Sawmill, an Ore Pit and a Crystal Cavern and no hero (GAM-DIF-001, -002: the
//! computer's factors on its income). Written by [`crate::writer`] as the teams map
//! (`teams_map.rs`). The test checks that the committed file reads to the map written here,
//! imports with its players, starts, heroes and mines' owners, and that the build gives the
//! bonuses as the replays rely on. It rewrites the file when `H3_WRITE_FIXTURES` is set (a change
//! invalidates the replays that name the map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::economy_map::lines::MINES;
use super::economy_map::owned;
use super::play::FAITHFUL;
use super::towns_map::{at, town, with_army};
use crate::writer as w;
use crate::{Limits, import, read};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{Actor, Bonus, BonusChoice, FactionChoice, GameCommand, GameSetup, GameState, apply};

/// The committed file's name.
const NAME: &str = "e10-start-36.h3m";

/// Faction codes (`TOWNTYPE.TXT`, the writer's subclasses).
const CASTLE: u32 = 0;
const TOWER: u32 = 2;
/// Every faction allowed (the nine bits): Blue's choice is Random.
const ANY: u16 = 0x1FF;

/// The heroes' tiles by hero id (the map's order): Red's Valeska (type 1), then Red's Orrin
/// (type 0, the first of Red's list by type).
const HEROES: [(u8, u8); 2] = [(7, 10), (7, 13)];
/// The towns' positions (each entered two columns left of it): Red's Castle, Blue's random town,
/// Tan's Tower.
const TOWNS: [(u8, u8); 3] = [(9, 5), (31, 5), (31, 30)];
/// The mines owned at load: subclass (0 the Sawmill, 2 the Ore Pit, 4 the Crystal Cavern), owner
/// and position.
const OWNED_MINES: [(usize, u8, (u8, u8)); 5] = [
    (0, 0, (9, 20)),
    (2, 0, (15, 20)),
    (0, 2, (21, 24)),
    (2, 2, (15, 28)),
    (4, 2, (21, 32)),
];

/// The map: SoD, 36 × 36 of grass, no underground, no sea.
///
/// - Red (human, Castle), Blue (human, any faction) and Tan (the computer's, Tower), each on a
///   team of its own (no teams).
/// - Red's Valeska (hero 0, type 1) on (7, 10) and Orrin (hero 1, type 0) on (7, 13), each with
///   its type's army.
/// - Red's Castle on (9, 5), Blue's random town on (31, 5), Tan's Tower on (31, 30), each with
///   the standard buildings and a Fort; no main town, no hero generated.
/// - Red's Sawmill on (9, 20) and Ore Pit on (15, 20); Tan's Sawmill on (21, 24), Ore Pit on
///   (15, 28) and Crystal Cavern on (21, 32).
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for (colour, towns, human) in [
        (0, 1 << CASTLE, true),
        (1, ANY, true),
        (2, 1 << TOWER, false),
    ] {
        players[colour] = Some(w::Player {
            human,
            computer: true,
            towns,
        });
    }
    let [valeska, orrin] = HEROES;
    let mut objects = vec![
        w::MapObject::Hero(with_army(valeska, 0, 1, &[])),
        w::MapObject::Hero(with_army(orrin, 0, 0, &[])),
    ];
    let [red, blue, tan] = TOWNS;
    objects.push(w::MapObject::AnyTown(town(red, Some(CASTLE), Some(0))));
    objects.push(w::MapObject::AnyTown(town(blue, None, Some(1))));
    objects.push(w::MapObject::AnyTown(town(tan, Some(TOWER), Some(2))));
    for (subclass, owner, tile) in OWNED_MINES {
        objects.push(owned(
            MINES[subclass],
            tile,
            w::OwnedBody::Owner(Some(owner)),
        ));
    }
    w::Map {
        name: "Start".into(),
        description: "E10 T15c: the starting bonus and the handicap; Tan the computer's".into(),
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
        teams: None,
    }
}

/// The committed map's import.
fn committed() -> GameSetup {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/maps")
        .join(NAME);
    let raw = read(&std::fs::read(path).unwrap(), &Limits::default()).unwrap();
    import(&raw, &FAITHFUL).unwrap()
}

/// Every artifact `hero` holds in `state`, worn and in the backpack, counted.
fn held(state: &GameState, hero: u16) -> usize {
    let details = state.hero(HeroId::new(hero)).unwrap();
    details.worn.iter().flatten().count() + details.backpack.len()
}

/// `setup` with each player's bonus `bonuses[i]`.
fn choosing(setup: &GameSetup, bonuses: [Option<BonusChoice>; 3]) -> GameSetup {
    let mut setup = setup.clone();
    for (player, bonus) in setup.players.iter_mut().zip(bonuses) {
        player.bonus = bonus;
    }
    setup
}

// covers: GAM-BON-001, GAM-BON-003, GAM-BON-004
#[test]
fn the_start_map_is_committed_as_written() {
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
    let setup = import(&committed, &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let (red, blue, tan) = (PlayerId::new(0), PlayerId::new(1), PlayerId::new(2));
    let players: Vec<_> = (setup.players.iter())
        .map(|p| {
            let random = matches!(p.start.choice, Some(FactionChoice::Random));
            (p.colour, p.human, random, p.bonus)
        })
        .collect();
    assert_eq!(
        players,
        [
            (0, true, false, None),
            (1, true, true, None),
            (2, false, false, None)
        ]
    );
    let heroes: Vec<_> = (setup.heroes.iter()).map(|h| (h.pos, h.owner)).collect();
    assert_eq!(heroes, [(at(HEROES[0]), red), (at(HEROES[1]), red)]);
    let plain = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    let adventure = plain.adventure();
    let owners: Vec<_> = (adventure.map().towns().iter())
        .map(|&index| adventure.owner(index))
        .collect();
    assert_eq!(owners, [Some(red), Some(blue), Some(tan)]);
    // The towns', then the mines' owners, in the map's order.
    let owned: Vec<_> = (setup.map.objects.iter())
        .filter_map(|object| object.owner)
        .collect();
    assert_eq!(owned, [red, blue, tan, red, red, tan, tan, tan]);
    // Red's Artifact on Valeska, placed first, not Orrin, its list's first (GAM-BON-004); Blue's
    // Resource of its faction drawn at the build, its gold as without (GAM-BON-003); Tan's
    // Artifact without a hero gives nothing (`ADV-QUIRK-70`).
    let artifact = Some(BonusChoice::Artifact);
    let state = GameState::new(
        &FAITHFUL,
        &choosing(&setup, [artifact, Some(BonusChoice::Resource), artifact]),
        1,
    )
    .unwrap();
    assert_eq!(
        (held(&state, 0), held(&state, 1)),
        (held(&plain, 0) + 1, held(&plain, 1))
    );
    let (treasury, before) = (state.treasury(blue).unwrap(), plain.treasury(blue).unwrap());
    assert_eq!(treasury[6], before[6]);
    assert!(treasury[..6].iter().zip(before).any(|(now, was)| now > was));
    assert_eq!(state.bonus(tan), Some(Bonus::Artifact));
    assert_eq!(state.treasury(tan), plain.treasury(tan));
    // Blue's Random, without a hero, never the Artifact (GAM-BON-001).
    let random = choosing(&setup, [None, Some(BonusChoice::Random), None]);
    for seed in 0..16 {
        let state = GameState::new(&FAITHFUL, &random, seed).unwrap();
        assert!(matches!(
            state.bonus(blue),
            Some(Bonus::Gold | Bonus::Resource)
        ));
    }
}

/// Tan's week on each difficulty, as the `start-computer-*` replays play it (GAM-DIF-001, -002;
/// increment 3's design note §47): its Tower's 500 gold a day times 3/4, 1, 5/4 or 3/2, and its
/// mines' wood, ore and crystal (2, 2 and 1 a day) raised on Expert and Impossible only, wood and
/// ore by the week's quarter, each by its sevenths, spread over the days of the week.
// covers: GAM-DIF-001, GAM-DIF-002
#[test]
fn the_computers_week_on_each_difficulty() {
    let tan = PlayerId::new(2);
    for (difficulty, gold, week) in [
        (0, 375, [14, 14, 7]),
        (1, 500, [14, 14, 7]),
        (3, 625, [20, 20, 8]),
        (4, 750, [21, 21, 9]),
    ] {
        let mut setup = committed();
        setup.difficulty = difficulty;
        let mut state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
        let start = state.treasury(tan).unwrap().to_vec();
        for _ in 0..7 {
            let before = state.treasury(tan).unwrap()[6];
            for player in 0..3 {
                let actor = Actor::Player(PlayerId::new(player));
                apply(
                    &mut state,
                    &FAITHFUL,
                    actor,
                    GameCommand::EndTurn,
                    &mut Vec::new(),
                )
                .unwrap();
            }
            let after = state.treasury(tan).unwrap()[6];
            assert_eq!(after - before, gold, "difficulty {difficulty}");
        }
        let end = state.treasury(tan).unwrap();
        let gained = [0, 2, 4].map(|i| end[i] - start[i]);
        assert_eq!(gained, week, "difficulty {difficulty}");
    }
}
