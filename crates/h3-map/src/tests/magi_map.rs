//! The magi map committed under `fixtures/maps/` (E12 T27b; E12's increment 3 design note §37 to
//! §40, §49): the writer's Eyes of the Magi on both levels, a Hut of the Magi and a Cover of
//! Darkness, typed by the import (ADV-INF-012), with three teams: Red and Blue allied, Tan, Green.
//! On the map Red's Orrin reads the Eye near his start (ADV-INF-001), visits the Hut, which
//! reveals the disk around every Eye of both levels for his team, Blue's too (ADV-INF-002), and
//! on day 2 visits the Cover, after Tan's Rashka has walked away from Blue's Adela: Tan loses the
//! disk and with it the sight of Adela (ADV-INF-003, the views of §40). Written by
//! [`crate::writer`]; the golden replays `magi-eye-s1`, `magi-hut-s1` and `magi-cover-s1` play it
//! (`crates/h3-cli/tests/adventure_replays.rs`). The test checks that the committed file reads to
//! the map written here, imports the three kinds where they are written, and plays the replays'
//! commands with their events and views. It rewrites the file when `H3_WRITE_FIXTURES` is set (a
//! change invalidates the replays that name the map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::sea_map::hero;
use crate::model::RawMap;
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{
    AdventureCommand, AdventureEvent, AdventureEventKind, ObjectTypeId, Pos, Viewers,
};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{Actor, GameCommand, GameEvent, GameState, Viewer, apply, reveal};

/// The committed file's name.
const NAME: &str = "e12-magi-36.h3m";

/// The map's side.
const SIDE: u8 = 36;

/// The game's `Objects.txt` lines: the Eye of the Magi (its anchor blocked and entered, not from
/// above), the Hut of the Magi and the Cover of Darkness (each entered on its anchor's west
/// neighbour, which its mask blocks).
const EYE: &str = "AVXeyem0.def 011111111111111111111111111111111111111111111111 \
                   100000000000000000000000000000000000000000000000 111111111 011111111 \
                   27 0 0 0";
const HUT: &str = "AVXhutm0.def 101111111111111111111111111111111111111111111111 \
                   010000000000000000000000000000000000000000000000 111111111 011111111 \
                   37 0 0 0";
const COVER: &str = "AVXcovr0.def 001111111111111111111111111111111111111111111111 \
                     010000000000000000000000000000000000000000000000 111111111 011111111 \
                     15 0 0 0";

/// The teams: Red and Blue the first, Tan the second, Green and the colours nobody plays the
/// third.
const TEAMS: w::Teams = w::Teams {
    count: 3,
    of_player: [0, 0, 1, 2, 2, 2, 2, 2],
};

/// The players by colour: Red, Blue, Tan, Green.
const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const TAN: PlayerId = PlayerId::new(2);
const GREEN: PlayerId = PlayerId::new(3);

/// The heroes' tiles, owners and types by hero id (the map's order): Red's Orrin, Blue's Adela,
/// Tan's Rashka (four tiles east of Adela: each sees the other at the start), Green's Alamar.
const HEROES: [((u8, u8), u8, u8); 4] = [
    ((4, 4), 0, 0),
    ((14, 12), 1, 9),
    ((18, 12), 2, 49),
    ((30, 24), 3, 88),
];
/// The Hut's anchor; its entrance is the tile west of it.
const HUT_TILE: (u8, u8) = (8, 4);
/// The Cover's anchor; its entrance is the tile west of it.
const COVER_TILE: (u8, u8) = (8, 2);
/// The Eyes' entrances (their anchors) by level, in the map's order: two on the surface (one
/// inside Orrin's start disk), one underground.
const EYES: [(u8, u8, u8); 3] = [(4, 8, 0), (30, 30, 0), (20, 8, 1)];
/// The Hut's radius around each Eye, the Cover's around its entrance (the base pack's), a hero's
/// scouting radius without Scouting (ADV-FOG-001; none of the four heroes has the skill).
const HUT_RADIUS: u32 = 10;
const COVER_RADIUS: u32 = 20;
const SCOUTING: u32 = 5;

/// The map: SoD, 36 × 36 of grass over an underground of subterranean ground, no towns.
///
/// - Red and Blue (team 0), Tan (team 1) and Green (team 2), all human, each without a town.
/// - The heroes of [`HEROES`], each with its type's army.
/// - The Hut of the Magi on (8, 4) and the Cover of Darkness on (8, 2), entered on (7, 4) and
///   (7, 2); the Eyes of the Magi of [`EYES`].
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for player in &mut players[..4] {
        *player = Some(w::Player {
            human: true,
            computer: true,
            towns: 1,
        });
    }
    let plain = |tile, line| {
        w::MapObject::Plain(w::Plain {
            tile,
            template: w::ObjectTemplate::from_objects_txt(line).unwrap(),
        })
    };
    let mut objects: Vec<w::MapObject> = (HEROES.iter())
        .map(|&(tile, owner, hero_type)| w::MapObject::Hero(hero(tile, owner, hero_type)))
        .collect();
    objects.push(plain(HUT_TILE, HUT));
    objects.push(plain(COVER_TILE, COVER));
    let eyes = |level| {
        (EYES.iter())
            .filter(move |&&(_, _, l)| l == level)
            .map(|&(x, y, _)| plain((x, y), EYE))
    };
    objects.extend(eyes(0));
    w::Map {
        name: "Magi".into(),
        description: "E12 T27b: Eyes and a Hut of the Magi, a Cover of Darkness, three teams"
            .into(),
        size: SIDE,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects,
        underground: Some(w::Underground {
            terrain: w::Terrain::Subterranean,
            patches: Vec::new(),
            objects: eyes(1).collect(),
        }),
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: Some(TEAMS),
    }
}

fn at((x, y): (u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), 0)
}

/// The tile west of `tile`: an object's entrance.
fn west((x, y): (u8, u8)) -> (u8, u8) {
    (x - 1, y)
}

fn eye((x, y, level): (u8, u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), level)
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

/// The game on the committed map, seed 1 (the replays').
fn game() -> GameState {
    let setup = import(&committed(), &FAITHFUL).unwrap();
    GameState::new(&FAITHFUL, &setup, 1).unwrap()
}

fn object_type(key: &str) -> ObjectTypeId {
    FAITHFUL.adventure().object_type_by_key(key).unwrap()
}

// covers: ADV-INF-012, GAM-TEM-001
#[test]
fn the_magi_map_is_committed_as_written_and_imports_the_three_kinds() {
    let committed = committed();
    assert_eq!(committed.teams, Some(TEAMS));
    let setup = import(&committed, &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let players: Vec<_> = (setup.players.iter())
        .map(|p| (p.colour, p.human, p.team))
        .collect();
    assert_eq!(
        players,
        [(0, true, 0), (1, true, 0), (2, true, 1), (3, true, 2)]
    );
    // The objects in the map's order: the Hut, the Cover, the surface's Eyes, the underground's.
    let part = FAITHFUL.adventure();
    let typed: Vec<_> = (setup.map.objects.iter())
        .map(|o| {
            let ty = o.object_type.and_then(|t| part.object_type(t));
            (ty.map(|ty| ty.key.as_str()), o.anchor)
        })
        .collect();
    let mut expected = vec![
        (Some("base:hut_of_the_magi"), at(HUT_TILE)),
        (Some("base:cover_of_darkness"), at(COVER_TILE)),
    ];
    expected.extend(EYES.map(|e| (Some("base:eye_of_the_magi"), eye(e))));
    assert_eq!(typed, expected);
    let state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    let eyes: Vec<Pos> = state.adventure().magi_eyes(part).collect();
    assert_eq!(eyes, EYES.map(eye));
    // The start's sight: Orrin's disk holds the first Eye; Tan sees Adela and Blue sees Rashka.
    let adventure = state.adventure();
    assert!(adventure.is_explored(RED, eye(EYES[0])));
    assert!(!adventure.is_explored(RED, eye(EYES[1])));
    assert!(adventure.is_explored(TAN, at(HEROES[1].0)));
    assert!(adventure.is_explored(BLUE, at(HEROES[2].0)));
}

fn played(state: &mut GameState, player: PlayerId, command: GameCommand) -> Vec<GameEvent> {
    let mut events = Vec::new();
    apply(
        state,
        &FAITHFUL,
        Actor::Player(player),
        command,
        &mut events,
    )
    .unwrap();
    events
}

/// `player` moves `hero` along `path` (surface tiles): the events.
fn moved(state: &mut GameState, player: PlayerId, hero: u16, path: &[(u8, u8)]) -> Vec<GameEvent> {
    let command = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: path.iter().map(|&tile| at(tile)).collect(),
    });
    played(state, player, command)
}

fn revisited(state: &mut GameState, player: PlayerId, hero: u16) -> Vec<GameEvent> {
    let command = GameCommand::Adventure(AdventureCommand::Revisit {
        hero: HeroId::new(hero),
    });
    played(state, player, command)
}

/// The adventure events of `events` the shape `kind` picks, with their viewers.
fn told(
    events: &[GameEvent],
    kind: impl Fn(&AdventureEventKind) -> bool,
) -> Vec<(AdventureEventKind, Viewers)> {
    (events.iter())
        .filter_map(|event| match event {
            GameEvent::Adventure(AdventureEvent { kind: k, seen_by }) if kind(k) => {
                Some((*k, *seen_by))
            }
            _ => None,
        })
        .collect()
}

/// Every tile of both levels, in tile order.
fn tiles() -> impl Iterator<Item = Pos> {
    let side = u16::from(SIDE);
    (0..2).flat_map(move |level| {
        (0..side).flat_map(move |y| (0..side).map(move |x| Pos::new(x, y, level)))
    })
}

/// Whether `pos` is on `center`'s level within the disk of `radius` around it (ADV-FOG-002's,
/// r² + r).
fn in_disc(pos: Pos, center: Pos, radius: u32) -> bool {
    let (dx, dy) = (
        u32::from(pos.x.abs_diff(center.x)),
        u32::from(pos.y.abs_diff(center.y)),
    );
    pos.level == center.level && dx * dx + dy * dy <= radius * radius + radius
}

/// The tiles `player`'s team has explored, in tile order.
fn explored(state: &GameState, player: PlayerId) -> Vec<bool> {
    tiles()
        .map(|pos| state.adventure().is_explored(player, pos))
        .collect()
}

// covers: ADV-INF-001
#[test]
fn the_eye_s_replay_reads_it_to_its_visitor_s_owner_alone() {
    let mut state = game();
    let read = AdventureEventKind::MessageRead {
        hero: HeroId::new(0),
        object_type: object_type("base:eye_of_the_magi"),
        anchor: eye(EYES[0]),
    };
    let messages = |e: &AdventureEventKind| matches!(e, AdventureEventKind::MessageRead { .. });
    // `magi-eye-s1`: Orrin walks south and onto the Eye from the west (not from above), ends
    // there, told the message alone; a revisit tells it again and changes nothing.
    let path = [(4, 5), (4, 6), (4, 7), (3, 8), (4, 8)];
    let events = moved(&mut state, RED, 0, &path);
    assert_eq!(told(&events, messages), [(read, Viewers::NONE.with(RED))]);
    assert_eq!(
        state.adventure().hero(HeroId::new(0)).unwrap().pos,
        eye(EYES[0])
    );
    let before = state.adventure().clone();
    let events = revisited(&mut state, RED, 0);
    assert_eq!(told(&events, messages), [(read, Viewers::NONE.with(RED))]);
    assert_eq!(state.adventure(), &before);
}

// covers: ADV-INF-002
#[test]
fn the_hut_s_replay_reveals_every_eye_s_disk_to_the_visitor_s_team() {
    let mut state = game();
    let (red, tan, green) = (
        explored(&state, RED),
        explored(&state, TAN),
        explored(&state, GREEN),
    );
    let reveals = |e: &AdventureEventKind| matches!(e, AdventureEventKind::TilesRevealed { .. });
    let hut = object_type("base:hut_of_the_magi");
    // `magi-hut-s1`: Orrin walks east onto the Hut's entrance; his steps reveal around them,
    // then the visit the three disks, both levels, for Red's team (Blue's too), told to Red alone
    // with the disks' new tiles; Tan and Green nothing.
    let steps = [(4, 4), (5, 4), (6, 4), west(HUT_TILE)];
    let events = moved(&mut state, RED, 0, &[(5, 4), (6, 4), west(HUT_TILE)]);
    assert_eq!(
        state.adventure().hero(HeroId::new(0)).unwrap().pos,
        at(west(HUT_TILE))
    );
    let now = explored(&state, RED);
    let mut count = 0;
    for ((pos, &was), &is) in tiles().zip(&red).zip(&now) {
        let walked = steps.iter().any(|&s| in_disc(pos, at(s), SCOUTING));
        let disc = EYES.iter().any(|&e| in_disc(pos, eye(e), HUT_RADIUS));
        assert_eq!(is, was || walked || disc, "{pos:?}");
        count += u32::from(is && !was && !walked);
    }
    assert!(count > 0);
    let shown = AdventureEventKind::TilesRevealed {
        object_type: hut,
        count,
    };
    assert_eq!(told(&events, reveals), [(shown, Viewers::NONE.with(RED))]);
    assert_eq!(explored(&state, BLUE), now);
    assert_eq!(
        (explored(&state, TAN), explored(&state, GREEN)),
        (tan, green)
    );
    // A revisit reveals nothing new: the event comes with 0.
    let events = revisited(&mut state, RED, 0);
    let none = AdventureEventKind::TilesRevealed {
        object_type: hut,
        count: 0,
    };
    assert_eq!(told(&events, reveals), [(none, Viewers::NONE.with(RED))]);
}

// covers: ADV-INF-003
#[test]
fn the_cover_s_replay_hides_its_disk_from_the_enemy_that_saw_blue_s_hero() {
    let mut state = game();
    let adela = HeroId::new(1);
    // `magi-cover-s1`: day 1, Rashka walks east in two legs (no reach into tiles Tan has not
    // explored), out of sight of Adela; the others end their turns.
    for player in [RED, BLUE] {
        played(&mut state, player, GameCommand::EndTurn);
    }
    moved(
        &mut state,
        TAN,
        2,
        &[(19, 12), (20, 12), (21, 12), (22, 12), (23, 12)],
    );
    moved(
        &mut state,
        TAN,
        2,
        &[(24, 12), (25, 12), (26, 12), (27, 12)],
    );
    for player in [TAN, GREEN] {
        played(&mut state, player, GameCommand::EndTurn);
    }
    let since = state.adventure().explored(TAN).unwrap().clone();
    assert!(since.get(at(HEROES[1].0)));
    let (red, tan, green) = (
        explored(&state, RED),
        explored(&state, TAN),
        explored(&state, GREEN),
    );
    let blue = state.adventure().explored(BLUE).unwrap().clone();
    // Day 2: Orrin walks onto the Cover's entrance. Tan loses the disk but around Rashka, told to
    // Tan alone; Red's team keeps every tile and Green (whose tiles lie outside the disk) too.
    let events = moved(&mut state, RED, 0, &[(5, 3), (6, 3), west(COVER_TILE)]);
    let center = at(west(COVER_TILE));
    assert_eq!(state.adventure().hero(HeroId::new(0)).unwrap().pos, center);
    let rashka = state.adventure().hero(HeroId::new(2)).unwrap().pos;
    assert_eq!(rashka, at((27, 12)));
    let mut lost = 0;
    for ((pos, &was), is) in tiles().zip(&tan).zip(explored(&state, TAN)) {
        let seen = in_disc(pos, rashka, SCOUTING);
        assert_eq!(
            is,
            was && (!in_disc(pos, center, COVER_RADIUS) || seen),
            "{pos:?}"
        );
        lost += u32::from(was && !is);
    }
    assert!(lost > 0);
    let now = explored(&state, RED);
    assert!(red.iter().zip(&now).all(|(&was, &is)| is || !was));
    assert_eq!(explored(&state, GREEN), green);
    let hides = |e: &AdventureEventKind| matches!(e, AdventureEventKind::TilesHidden { .. });
    let hidden = AdventureEventKind::TilesHidden { count: lost };
    assert_eq!(told(&events, hides), [(hidden, Viewers::NONE.with(TAN))]);
    // The server's reveal tells Tan it lost Adela, and Blue nothing.
    let seen = reveal(&state, &FAITHFUL, Viewer::Player(TAN), &since);
    assert_eq!(seen.adventure.lost.heroes, [adela]);
    let seen = reveal(&state, &FAITHFUL, Viewer::Player(BLUE), &blue);
    assert!(seen.adventure.lost.heroes.is_empty());
}
