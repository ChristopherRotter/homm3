//! Tests of a player's puzzle map in the game (TWN-PUZ-001, -002; E09 T81a, the town epic's
//! design note §147): the count from the map's Obelisks and the team's marks, the pieces of the
//! player's walk through its faction's order, the view's tiles round the Grail's place by their
//! place in the view, masked by the covered pieces; a pure projection of the state. The
//! arithmetic's own rules are `h3_towns`' `puzzle` tests'.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{AdventureCommand, GrailSetup, Holds, ObjectSetup, Pos, Scenery, TileMask};
use h3_content::{FactionId, TerrainId};
use h3_contracts::{HeroId, PlayerId};
use h3_towns::{Puzzle, PuzzleParams, PuzzlePiece, TownPack};

use super::command::{BLUE, RED, run};
use super::hire::rules_with;
use super::towns_setup;
use crate::tests::{rules as plain_rules, setup as plain_setup};
use crate::{
    GameCommand, GameRuleset, GameSetup, GameState, ObeliskCount, PuzzleOrigin, PuzzleTile, Viewer,
    observe, puzzle, puzzle_opened, puzzle_origin,
};

const COVERED: PuzzleTile = PuzzleTile::Covered;
const OUTSIDE: PuzzleTile = PuzzleTile::Outside;

fn terrain(raw: u16) -> PuzzleTile {
    PuzzleTile::Terrain(TerrainId::from_raw(raw))
}

fn piece(x: u16, y: u16, width: u16, height: u16) -> PuzzlePiece {
    PuzzlePiece {
        x,
        y,
        width,
        height,
    }
}

/// The hire tests' rules (an Obelisk type and the cap of 48) with a puzzle of 3 × 3 tiles of 32,
/// the Grail at (1, 1) in it, and two pieces: 0 over the first column, 1 over the other two;
/// rank 0 uncovers piece 1.
fn rules() -> GameRuleset {
    rules_with(|towns: &mut TownPack| {
        towns.params.as_mut().unwrap().puzzle = PuzzleParams {
            pieces: 2,
            tile: 32,
            view: [96, 96],
            grail: [1, 1],
        };
        for town in &mut towns.towns {
            town.puzzle = Puzzle {
                order: vec![1, 0],
                pieces: vec![piece(0, 0, 40, 96), piece(40, 0, 56, 96)],
                covers: vec![],
                touches: vec![],
            };
        }
    })
}

/// An Obelisk on `at`, entered there.
fn obelisk(rules: &GameRuleset, at: Pos) -> ObjectSetup {
    ObjectSetup {
        anchor: at,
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

/// The town tests' map of 4 × 4 (terrain 0 but (3, 3)'s 1) with `obelisks` Obelisks, on (1, 2)
/// and (0, 3), and the Grail object of radius 0 on `grail`.
fn setup(rules: &GameRuleset, obelisks: usize, grail: Option<Pos>) -> GameSetup {
    let mut setup = towns_setup(rules);
    let tiles = [Pos::new(1, 2, 0), Pos::new(0, 3, 0)];
    setup
        .map
        .objects
        .extend(tiles[..obelisks].iter().map(|&at| obelisk(rules, at)));
    setup.map.grail = grail.map(|anchor| GrailSetup { anchor, radius: 0 });
    setup
}

/// Red's hero onto the Obelisk on (1, 2), from (0, 0).
fn visit(rules: &GameRuleset, game: &mut GameState) {
    let path = vec![Pos::new(0, 1, 0), Pos::new(0, 2, 0), Pos::new(1, 2, 0)];
    let step = AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path,
    };
    run(rules, game, RED, GameCommand::Adventure(step)).unwrap();
}

// covers: TWN-PUZ-001, TWN-PUZ-002
#[test]
fn a_player_s_puzzle_shows_its_team_s_pieces_and_the_terrain_they_uncover() {
    let rules = rules();
    // The Grail on (1, 3): the view's origin (1, 3) − (1, 1) shifted by its tile's draws, (2, 2)
    // (`h3_towns`' model); so its columns are the map's 2 to 4 and its rows 2 to 4.
    let grail = Pos::new(1, 3, 0);
    let params = rules.towns().params().unwrap().puzzle;
    assert_eq!(params.origin((1, 3)), (2, 2));
    let mut game = GameState::new(&rules, &setup(&rules, 2, Some(grail)), 3).unwrap();
    let castle = rules.towns().towns()[0].faction;
    let view = puzzle(&game, &rules, RED).unwrap();
    assert_eq!((view.obelisks, view.visited, view.count()), (2, 0, 0));
    assert_eq!((view.faction, view.pieces, view.columns), (castle, 0, 3));
    assert_eq!(view.tiles, [COVERED; 9]);
    // Red marks one of two: trunc((2 − 2) · t + 1), one piece, rank 0's: piece 1, the second and
    // third columns in sight, the map's columns 3 and 4 (off the map) of its rows 2 to 4 (row 4
    // off it); the first column stays under piece 0.
    visit(&rules, &mut game);
    let before = game.state_hash();
    let view = puzzle(&game, &rules, RED).unwrap();
    assert_eq!((view.obelisks, view.visited, view.count()), (2, 1, 1));
    assert_eq!(view.pieces, 0b10);
    #[rustfmt::skip]
    let tiles = [
        COVERED, terrain(0), OUTSIDE,
        COVERED, terrain(1), OUTSIDE,
        COVERED, OUTSIDE, OUTSIDE,
    ];
    assert_eq!(view.tiles, tiles);
    // What the piece lays open in part or whole (E24 L8): piece 1 from pixel 40 on the second and
    // third columns; piece 0, to 40, a part of the second beside the first. None of a faction
    // without a record.
    let opened = |pieces| puzzle_opened(&rules, view.faction, pieces);
    assert_eq!(opened(view.pieces), [false, true, true].repeat(3));
    assert_eq!(opened(0b01), [true, true, false].repeat(3));
    assert_eq!(opened(0), [false; 9]);
    assert!(puzzle_opened(&rules, FactionId::from_raw(99), 0b10).is_empty());
    // A projection: the same view again, the state untouched.
    assert_eq!(puzzle(&game, &rules, RED), Some(view));
    assert_eq!(game.state_hash(), before);
    // Blue's team holds no mark: its own puzzle, every piece covered.
    let blue = puzzle(&game, &rules, BLUE).unwrap();
    assert_eq!((blue.visited, blue.pieces, blue.faction), (0, 0, castle));
    assert_eq!(blue.tiles, [COVERED; 9]);
    // Nobody else's.
    assert_eq!(puzzle(&game, &rules, PlayerId::new(5)), None);
}

/// `viewer`'s count in its observation (TWN-VEW-007).
fn count(rules: &GameRuleset, game: &GameState, viewer: PlayerId) -> (u8, u8) {
    let ObeliskCount { visited, numbered } = observe(game, rules, Viewer::Player(viewer)).obelisks;
    (visited, numbered)
}

// covers: TWN-VEW-007
#[test]
fn every_observation_tells_its_team_s_count_of_the_obelisks() {
    // E09 T81b1 (decision 305): v of n in each player's observation, its own team's marks, as its
    // puzzle's; a repeat visit marks nothing more; a map without Obelisks 0 of 0.
    let rules = rules();
    let mut game = GameState::new(&rules, &setup(&rules, 2, Some(Pos::new(1, 3, 0))), 3).unwrap();
    assert_eq!(
        (count(&rules, &game, RED), count(&rules, &game, BLUE)),
        ((0, 2), (0, 2))
    );
    visit(&rules, &mut game);
    assert_eq!(
        (count(&rules, &game, RED), count(&rules, &game, BLUE)),
        ((1, 2), (0, 2))
    );
    let view = puzzle(&game, &rules, RED).unwrap();
    assert_eq!(count(&rules, &game, RED), (view.visited, view.obelisks));
    // The hero stands on the Obelisk's entrance: a revisit, a repeat.
    let again = AdventureCommand::Revisit {
        hero: HeroId::new(0),
    };
    run(&rules, &mut game, RED, GameCommand::Adventure(again)).unwrap();
    assert_eq!(count(&rules, &game, RED), (1, 2));
    let game = GameState::new(&rules, &setup(&rules, 0, None), 3).unwrap();
    assert_eq!(count(&rules, &game, RED), (0, 0));
}

// covers: TWN-PUZ-002
#[test]
fn the_view_shows_nothing_off_the_map_and_no_seed_of_the_game() {
    let rules = rules();
    // The Grail on (0, 0): the origin (−2, −1), so the shown columns are the map's −1 and 0 and
    // the rows −1 to 1.
    let grail = Pos::new(0, 0, 0);
    assert_eq!(
        rules.towns().params().unwrap().puzzle.origin((0, 0)),
        (-2, -1)
    );
    let views: Vec<_> = [0, 9]
        .into_iter()
        .map(|seed| {
            let mut game = GameState::new(&rules, &setup(&rules, 2, Some(grail)), seed).unwrap();
            visit(&rules, &mut game);
            puzzle(&game, &rules, RED).unwrap().tiles
        })
        .collect();
    #[rustfmt::skip]
    let tiles = [
        COVERED, OUTSIDE, OUTSIDE,
        COVERED, OUTSIDE, terrain(0),
        COVERED, OUTSIDE, terrain(0),
    ];
    // The same picture whatever the game's seed: the view draws from no stream of the game.
    assert_eq!(views, [tiles, tiles]);
}

// covers: TWN-PUZ-001, TWN-PUZ-002
#[test]
fn without_obelisks_or_a_grail_s_place_the_puzzle_has_no_map() {
    let rules = rules();
    // A Grail object but no Obelisk: nothing to uncover and no map.
    let game = GameState::new(&rules, &setup(&rules, 0, Some(Pos::new(1, 3, 0))), 0).unwrap();
    assert_eq!(game.adventure().map().grail(), Some(Pos::new(1, 3, 0)));
    let view = puzzle(&game, &rules, RED).unwrap();
    assert_eq!((view.obelisks, view.pieces), (0, 0));
    assert!(view.tiles.is_empty());
    // Obelisks but no candidate for the Grail on a map narrower than the margins: the pieces
    // alone (every one with the only Obelisk marked).
    let mut game = GameState::new(&rules, &setup(&rules, 1, None), 0).unwrap();
    assert_eq!(game.adventure().map().grail(), None);
    visit(&rules, &mut game);
    let view = puzzle(&game, &rules, RED).unwrap();
    assert_eq!((view.obelisks, view.visited, view.pieces), (1, 1, 0b11));
    assert!(view.tiles.is_empty());
}

// covers: TWN-PUZ-001
#[test]
fn a_player_without_a_faction_sees_the_first_record_s_puzzle() {
    // No towns and no start: no faction chosen, so the part's first record's pieces.
    let rules = rules();
    let game = GameState::new(&rules, &plain_setup(), 0).unwrap();
    assert_eq!(game.player_tavern(RED).unwrap().faction, None);
    let view = puzzle(&game, &rules, RED).unwrap();
    assert_eq!(view.faction, rules.towns().towns()[0].faction);
    assert!(view.tiles.is_empty());
    // A town part without a record has no puzzle.
    let rules = plain_rules();
    let game = GameState::new(&rules, &plain_setup(), 0).unwrap();
    assert_eq!(puzzle(&game, &rules, RED), None);
}

// covers: TWN-PUZ-002
#[test]
fn the_view_s_place_is_the_server_s_and_every_player_s_alike() {
    // E09 T81b2 (decision 306): the origin the session reads the map's pictures with, the
    // projection's own: the Grail on (1, 3) gives (2, 2) on its level, whoever looks and whatever
    // its marks; its view's places map onto the map from there.
    let rules = rules();
    let mut game = GameState::new(&rules, &setup(&rules, 2, Some(Pos::new(1, 3, 0))), 3).unwrap();
    let origin = PuzzleOrigin {
        column: 2,
        row: 2,
        level: 0,
    };
    assert_eq!(puzzle_origin(&game, &rules), Some(origin));
    visit(&rules, &mut game);
    assert_eq!(puzzle_origin(&game, &rules), Some(origin));
    // The view's places row by row, three a row: its tile 4 is the map's (3, 3), the one
    // `terrain(1)` shows in the projection; its last (2, 2) is (4, 4).
    assert_eq!(origin.tile(4, 3), Some((3, 3)));
    assert_eq!(origin.tile(8, 3), Some((4, 4)));
    assert_eq!(puzzle(&game, &rules, RED).unwrap().tiles[4], terrain(1));
    // Left of or above the map: no tile (the Grail on (0, 0): the origin (−2, −1)).
    let corner = PuzzleOrigin {
        column: -2,
        row: -1,
        level: 0,
    };
    let game = GameState::new(&rules, &setup(&rules, 2, Some(Pos::new(0, 0, 0))), 0).unwrap();
    assert_eq!(puzzle_origin(&game, &rules), Some(corner));
    assert_eq!((corner.tile(1, 3), corner.tile(5, 3)), (None, Some((0, 0))));
    // No map: no Obelisk, or no Grail's place; and a town part without the puzzle's parameters.
    let game = GameState::new(&rules, &setup(&rules, 0, Some(Pos::new(1, 3, 0))), 0).unwrap();
    assert_eq!(puzzle_origin(&game, &rules), None);
    let game = GameState::new(&rules, &setup(&rules, 1, None), 0).unwrap();
    assert_eq!(puzzle_origin(&game, &rules), None);
    let rules = plain_rules();
    let game = GameState::new(&rules, &plain_setup(), 0).unwrap();
    assert_eq!(puzzle_origin(&game, &rules), None);
}
