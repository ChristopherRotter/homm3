//! The Grail in a player's world (E31 T6e4b2, AI-Q88; `state/world/grail.rs`): its place where the
//! viewer's puzzle lays the view, its presence from what the viewer is shown as its own, the
//! finder the viewer's alone; the properties ([`holds`]) and the pairs over them, on the town
//! fixture's game with a puzzle of 5 × 5 tiles on a map of digits.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::num::{NonZeroU8, NonZeroU16};

use h3_adventure::TileView;
use h3_adventure::{
    AdventureCommand, GrailSetup, Holds, ObjectKindDef, ObjectSetup, ObjectTypeDef, Pos, Scenery,
    TileMask, TileSetup, Visit,
};
use h3_content::{ArtifactClass, ArtifactDef, TerrainId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::ArtifactInstance;
use h3_towns::{BuildingId, Puzzle, PuzzleParams, PuzzlePiece, TownCommand, TownHeroChange};

use super::key;
use super::world::{WORLD_SEED, holds};
use crate::town::tests::{rules_with_adventure, town_pack, towns_core_pack, towns_setup};
use crate::{
    Actor, GameCommand, GameEvent, GameRuleset, GameSetup, GameState, PuzzleOrigin, PuzzleTile,
    Viewer, apply, observe, puzzle,
};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// A map of 10 × 10 (0 grass, 1 rock, 2 water): the computer's Grail fixture's.
const MAP: [&str; 10] = [
    "0000000012",
    "0000002102",
    "0002000000",
    "0011000021",
    "0120010110",
    "1011121022",
    "0010120212",
    "0200000211",
    "1201102001",
    "1011011100",
];

/// The Grail's place on [`MAP`]: the view's origin (1, 2), its right three columns the map's 3 to
/// 5 of the rows 2 to 6.
const GRAIL: Pos = Pos::new(5, 3, 0);

/// A piece of the puzzle: the view's columns from pixel `x`, `width` wide, its height.
fn piece(x: u16, width: u16) -> PuzzlePiece {
    PuzzlePiece {
        x,
        y: 0,
        width,
        height: 160,
    }
}

/// An object type `k`, entered, of the kind `kind`.
fn object_type(k: &str, kind: ObjectKindDef) -> ObjectTypeDef {
    ObjectTypeDef {
        key: key(k),
        name: k.into(),
        visit: Visit::Enter,
        from_above: false,
        kind_mark: false,
        kind,
    }
}

/// The town fixture's rules with a Grail artifact, an Obelisk type and the cap of 48 Obelisks,
/// maps up to 16 tiles, and a puzzle of 5 × 5 tiles of 32 with the Grail at (2, 2) in it: piece 0
/// over its two left columns, piece 1 over the three others; rank 0 uncovers piece 1.
fn rules() -> GameRuleset {
    let mut core = towns_core_pack(false);
    core.artifacts.push(ArtifactDef {
        key: key("t:grail"),
        name: "Grail".into(),
        class: ArtifactClass::Relic,
        cost: Vec::new(),
        slot: None,
        war_machine: None,
        needs_skill: None,
        effects: Vec::new(),
        parts: Vec::new(),
        grail: true,
    });
    let mut towns = town_pack(false);
    towns.params.as_mut().unwrap().puzzle = PuzzleParams {
        pieces: 2,
        tile: 32,
        view: [160, 160],
        grail: [2, 2],
    };
    for town in &mut towns.towns {
        town.puzzle = Puzzle {
            order: vec![1, 0],
            pieces: vec![piece(0, 64), piece(64, 96)],
            covers: Vec::new(),
            touches: Vec::new(),
        };
    }
    rules_with_adventure(core, &towns, |adventure| {
        adventure
            .object_types
            .push(object_type("t:obelisk", ObjectKindDef::Obelisk));
        let params = adventure.params.as_mut().unwrap();
        params.obelisks = NonZeroU8::new(48);
        params.max_map_size = NonZeroU16::new(16).unwrap();
    })
}

/// An Obelisk on `at`, entered there.
fn obelisk(rules: &GameRuleset, at: (u16, u16)) -> ObjectSetup {
    ObjectSetup {
        anchor: Pos::new(at.0, at.1, 0),
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("t:obelisk"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        scenery: Scenery::Other,
        class: 0,
        holds: Holds::Nothing,
        owner: None,
    }
}

/// The town fixture's game on `map` (red's town on (1, 1), blue's on (3, 0); red's hero on
/// (0, 0), blue's on (2, 2)) with Obelisks on `obelisks` and the Grail on `grail`.
fn game(rules: &GameRuleset, map: &[&str], obelisks: &[(u16, u16)], grail: Pos) -> GameState {
    let setup = setup(rules, map, obelisks, grail);
    GameState::new(rules, &setup, 3).unwrap_or_else(|e| panic!("{e:?}"))
}

/// [`game`]'s setup.
fn setup(rules: &GameRuleset, map: &[&str], obelisks: &[(u16, u16)], grail: Pos) -> GameSetup {
    let mut setup: GameSetup = towns_setup(rules);
    let tile = setup.map.tiles[0];
    setup.map.width = u16::try_from(map[0].len()).unwrap();
    setup.map.height = u16::try_from(map.len()).unwrap();
    setup.map.tiles = (map.iter().flat_map(|row| row.bytes()))
        .map(|digit| TileSetup {
            terrain: TerrainId::from_raw(u16::from(digit - b'0')),
            ..tile
        })
        .collect();
    (setup.map.objects).extend(obelisks.iter().map(|&at| obelisk(rules, at)));
    setup.map.grail = Some(GrailSetup {
        anchor: grail,
        radius: 0,
    });
    setup
}

/// Red's hero onto the Obelisk on (0, 2), from (0, 0) by (1, 2).
fn visit(rules: &GameRuleset, game: &mut GameState) {
    walk(rules, game, &[(0, 1), (1, 2), (0, 2)]);
}

/// Red's hero along `path`.
fn walk(rules: &GameRuleset, game: &mut GameState, path: &[(u16, u16)]) {
    let step = AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: path.iter().map(|&(x, y)| Pos::new(x, y, 0)).collect(),
    };
    run(rules, game, GameCommand::Adventure(step));
}

/// Red's `command`.
fn run(rules: &GameRuleset, game: &mut GameState, command: GameCommand) {
    let mut events: Vec<GameEvent> = Vec::new();
    apply(game, rules, Actor::Player(RED), command, &mut events).unwrap();
}

/// [`game`] on `map` with the Obelisks on (0, 2) and (9, 9), red's hero then onto the first.
fn visited(rules: &GameRuleset, map: &[&str], grail: Pos) -> GameState {
    let mut game = game(rules, map, &[(0, 2), (9, 9)], grail);
    visit(rules, &mut game);
    game
}

/// `viewer`'s world's Grail: its place and whether it lies buried there; [`holds`] checked.
fn world_grail(rules: &GameRuleset, game: &GameState, viewer: PlayerId) -> (Option<Pos>, bool) {
    holds(game, rules);
    let world = game.world(rules, viewer, WORLD_SEED);
    let adventure = world.adventure();
    (adventure.map().grail(), adventure.grail_buried())
}

/// Two games that `viewer` sees alike give it one world.
fn one_world(rules: &GameRuleset, games: [&GameState; 2], viewer: PlayerId) {
    let seen = |game: &GameState| observe(game, rules, Viewer::Player(viewer));
    let worlds = games.map(|game| game.world(rules, viewer, WORLD_SEED));
    assert_eq!(seen(games[0]), seen(games[1]));
    assert_ne!(
        games[0].adventure().map().grail(),
        games[1].adventure().map().grail()
    );
    assert_eq!(worlds[0], worlds[1]);
}

/// A map of `side` × `side` tiles of grass alone.
fn grass(side: usize) -> Vec<String> {
    vec![String::from("0").repeat(side); side]
}

// covers: TWN-PUZ-002, TWN-GRL-001
#[test]
fn a_worlds_grail_lies_on_the_first_tile_that_lays_the_view_where_its_puzzle_lies() {
    let rules = rules();
    // Red's piece (the view's right three columns) fits [`MAP`] as red sees it at one place alone,
    // the game's (1, 2), which (2, 3), (5, 3) and (5, 5) lay the view at: the first of them.
    let game = visited(&rules, &MAP, GRAIL);
    let params = rules.towns().params().unwrap().puzzle;
    let (column, row) = params.origin((GRAIL.x, GRAIL.y));
    assert_eq!((column, row), (1, 2));
    let first = Pos::new(2, 3, 0);
    assert_eq!(params.origin((2, 3)), (column, row));
    assert_eq!(world_grail(&rules, &game, RED), (Some(first), true));
    // The Grail on another of them shows red the same: one world.
    for other in [Pos::new(2, 3, 0), Pos::new(5, 5, 0)] {
        one_world(&rules, [&game, &visited(&rules, &MAP, other)], RED);
    }
    // Blue holds no piece: every tile fits, every view shows nothing, the first tile.
    assert_eq!(
        world_grail(&rules, &game, BLUE),
        (Some(Pos::new(0, 0, 0)), true)
    );
    // A Grail whose view reaches past the map's right edge: the piece shows tiles off the map,
    // which lie off it wherever the world's Grail lays the view.
    let mut tiles = (0..10).flat_map(|y| (0..10).map(move |x| (x, y)));
    let (x, y) = tiles.rfind(|&at| params.origin(at).0 + 4 > 9).unwrap();
    let edge = visited(&rules, &MAP, Pos::new(x, y, 0));
    let view = puzzle(&edge, &rules, RED).unwrap();
    assert!(view.tiles.contains(&PuzzleTile::Outside));
    let (place, buried) = world_grail(&rules, &edge, RED);
    let place = place.unwrap();
    assert!(buried && params.origin((place.x, place.y)).0 + 4 > 9);
}

// covers: TWN-PUZ-002, TWN-GRL-001
#[test]
fn before_a_piece_the_worlds_grail_lies_on_the_first_tile() {
    let rules = rules();
    let unvisited = game_at(&rules, GRAIL);
    assert_eq!(
        world_grail(&rules, &unvisited, RED),
        (Some(Pos::new(0, 0, 0)), true)
    );
    one_world(
        &rules,
        [&unvisited, &game_at(&rules, Pos::new(7, 8, 0))],
        RED,
    );
    // No Obelisk: no view, no Grail in the world.
    let bare = game_on(&rules, &[]);
    assert_eq!(world_grail(&rules, &bare, RED), (None, false));
}

/// [`game`] on [`MAP`] with the Obelisks on (0, 2) and (9, 9) and the Grail on `grail`.
fn game_at(rules: &GameRuleset, grail: Pos) -> GameState {
    game(rules, &MAP, &[(0, 2), (9, 9)], grail)
}

/// [`game`] on [`MAP`] with the Obelisks on `obelisks` and the Grail on [`GRAIL`].
fn game_on(rules: &GameRuleset, obelisks: &[(u16, u16)]) -> GameState {
    game(rules, &MAP, obelisks, GRAIL)
}

// covers: TWN-PUZ-002
#[test]
fn where_the_view_fits_several_places_the_worlds_grail_lies_where_it_shows_nothing_known() {
    let rules = rules();
    // Grass alone, 16 × 16: red's piece fits wherever it lies on the map; the first tile whose
    // view shows only tiles red knows nothing of.
    let map = grass(16);
    let map: Vec<&str> = map.iter().map(String::as_str).collect();
    let wide = visited(&rules, &map, GRAIL);
    let (place, buried) = world_grail(&rules, &wide, RED);
    let place = place.unwrap();
    assert!(buried);
    let params = rules.towns().params().unwrap().puzzle;
    let (column, row) = params.origin((place.x, place.y));
    let origin = PuzzleOrigin {
        column,
        row,
        level: 0,
    };
    let seen = observe(&wide, &rules, Viewer::Player(RED));
    let view = puzzle(&wide, &rules, RED).unwrap();
    let shown = (view.tiles.iter().enumerate()).filter(|(_, tile)| **tile != PuzzleTile::Covered);
    for (at, _) in shown {
        let (x, y) = origin.tile(at, 5).unwrap();
        let tile = seen.adventure.tile(Pos::new(x, y, 0));
        assert_eq!(tile, Some(&TileView::Hidden), "{at}");
    }
    one_world(
        &rules,
        [&wide, &visited(&rules, &map, Pos::new(10, 10, 0))],
        RED,
    );
    // On grass of 7 × 7 red knows every tile and the one Obelisk shows the view whole: it fits
    // nine places, each shown known; the first tile that lays it at one, (2, 2).
    let map = grass(7);
    let map: Vec<&str> = map.iter().map(String::as_str).collect();
    let mut small = game(&rules, &map, &[(0, 2)], GRAIL);
    visit(&rules, &mut small);
    assert_eq!(
        world_grail(&rules, &small, RED),
        (Some(Pos::new(2, 2, 0)), true)
    );
}

// covers: TWN-GRL-001, GAM-SCO-001
#[test]
fn the_worlds_grail_is_dug_where_its_viewer_is_shown_it_as_its_own() {
    let rules = rules();
    let game = visited(&rules, &MAP, GRAIL);
    let grail = rules.core().grail_artifact().unwrap();
    // Red's hero carries it: dug in red's world, buried in blue's.
    let mut carried = game.clone();
    carried.set_backpack(HeroId::new(0), vec![ArtifactInstance::from(grail)]);
    assert!(!world_grail(&rules, &carried, RED).1);
    assert!(world_grail(&rules, &carried, BLUE).1);
    // Red's town has its building.
    let mut built = game.clone();
    let town = built.towns().get(TownId::new(0)).unwrap().faction();
    let record = rules.towns().town(town).unwrap();
    let building = (record.buildings.iter())
        .position(|b| b.roles.grail)
        .unwrap();
    let building = BuildingId::from_index(building).unwrap();
    let (part, core) = (rules.towns(), rules.core());
    let _ = built
        .towns_mut()
        .build(TownId::new(0), building, part, core, false);
    assert!(!world_grail(&rules, &built, RED).1);
    assert!(world_grail(&rules, &built, BLUE).1);
    // The finder (a human's find, told to its team): red's alone.
    let mut found = game;
    found.set_grail_finder(Some(RED));
    let finder = |viewer| found.world(&rules, viewer, WORLD_SEED).grail_finder();
    assert_eq!((finder(RED), finder(BLUE)), (Some(RED), None));
    holds(&found, &rules);
}

// covers: TWN-GRL-001, GAM-HER-001
#[test]
fn the_worlds_grail_is_dug_where_its_viewers_garrison_hero_carries_it() {
    let rules = rules();
    let grail = rules.core().grail_artifact().unwrap();
    let hero = HeroId::new(0);
    let mut game = game_at(&rules, GRAIL);
    game.set_backpack(hero, vec![ArtifactInstance::from(grail)]);
    let entrance = game
        .adventure()
        .map()
        .town_entrance(TownId::new(0))
        .unwrap();
    walk(&rules, &mut game, &[(entrance.x, entrance.y)]);
    let enter = GameCommand::Town(TownCommand::Heroes {
        town: TownId::new(0),
        change: TownHeroChange::Enter,
    });
    run(&rules, &mut game, enter);
    assert_eq!(game.adventure().town_heroes().len(), 1);
    // Red's world keeps its garrison hero's details, the Grail among them; blue's neither.
    assert!(!world_grail(&rules, &game, RED).1);
    assert!(world_grail(&rules, &game, BLUE).1);
    let details = |viewer| {
        let world = game.world(&rules, viewer, WORLD_SEED);
        world.hero(hero).cloned()
    };
    assert_eq!(details(RED).as_ref(), game.hero(hero));
    assert_ne!(details(BLUE).as_ref(), game.hero(hero));
}

// covers: TWN-GRL-001, GAM-TEM-003
#[test]
fn the_worlds_grail_is_dug_where_the_ally_its_viewers_hero_meets_carries_it() {
    let rules = rules();
    let grail = rules.core().grail_artifact().unwrap();
    let mut setup = setup(&rules, &MAP, &[(0, 2), (9, 9)], GRAIL);
    setup.players[1].team = 0;
    let game = GameState::new(&rules, &setup, 3).unwrap_or_else(|e| panic!("{e:?}"));
    let mut game = game.endless_if_one_team();
    game.set_backpack(HeroId::new(1), vec![ArtifactInstance::from(grail)]);
    // Before their meeting red is shown no part of its ally's hero.
    assert!(world_grail(&rules, &game, RED).1);
    walk(&rules, &mut game, &[(0, 1), (1, 2), (2, 2)]);
    assert_eq!(game.meeting_ally_of(RED), Some(HeroId::new(1)));
    assert!(!world_grail(&rules, &game, RED).1);
}
