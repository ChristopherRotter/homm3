//! The Grail target's tests (E31 T5g; CPU-STA-009): the pick and the refinement on views and maps
//! of their own (digits for terrains), then the target and the cells on a game of the town
//! fixture with a puzzle of 5 × 5 tiles on [`MAP`].

use alloc::vec;
use alloc::vec::Vec;
use core::num::{NonZeroU8, NonZeroU16};

use h3_adventure::{
    AdventureCommand, GrailSetup, Holds, ObjectKindDef, ObjectSetup, ObjectTypeDef, Pos, Scenery,
    TileMask, TileSetup, Visit,
};
use h3_content::TerrainId;
use h3_contracts::{HeroId, PlayerId};
use h3_towns::{Puzzle, PuzzleParams, PuzzlePiece};

use super::*;
use crate::computer::tests::with_slips;
use crate::tests::key;
use crate::town::tests::{rules_with_adventure, town_pack, towns_core_pack, towns_setup};
use crate::{Actor, GameCommand, GameEvent, GameSetup, apply};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// The view's Grail place in these tests' views of 5 × 5 (the original's (9, 8) in 19 × 17).
const PLACE: [i32; 2] = [2, 2];

/// A map of 10 × 10 (0 grass, 1 rock, 2 water) on which the tiles x 3 to 5, y 2 to 6 match no
/// other placement of them.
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

/// The Grail's place on [`MAP`]: the view's origin (1, 2) (its own draws shift it by (−2, 1)), so
/// it lies in the view's column 4, row 1.
pub(in crate::computer) const GRAIL: Pos = Pos::new(5, 3, 0);

/// The cell of a bare tile of terrain `t` that can be dug.
fn ground(t: u8) -> Cell {
    Cell {
        object: None,
        terrain: TerrainId::from_raw(u16::from(t)),
        river: None,
        road: None,
        diggable: true,
    }
}

/// `map`'s terrain digit at `pos`, none off it.
fn at(map: &[&str], pos: Pos) -> Option<u8> {
    map.get(usize::from(pos.y))
        .and_then(|row| row.as_bytes().get(usize::from(pos.x)))
        .map(|digit| digit - b'0')
}

/// A view of 5 × 5 on `map` from `origin`: the tiles `shown` keeps in sight (by their column and
/// row in the view) on the map, the Grail's mark on `grail`.
fn view(map: &[&str], origin: (i32, i32), shown: impl Fn(i32, i32) -> bool, grail: Pos) -> Grid {
    let cells = (0..5)
        .flat_map(|row| (0..5).map(move |column| (column, row)))
        .map(|(column, row)| {
            tile(origin.0 + column, origin.1 + row, 0)
                .filter(|_| shown(column, row))
                .and_then(|pos| at(map, pos).map(|t| (ground(t), pos == grail)))
        })
        .collect();
    Grid::new(5, cells)
}

/// Whether `map`'s tile at `pos` is `cell`, where `explored` (none off the map or unexplored).
fn same<'m>(
    map: &'m [&'m str],
    explored: impl Fn(Pos) -> bool + 'm,
) -> impl Fn(Pos, Cell) -> Option<bool> + 'm {
    move |pos, cell| {
        at(map, pos)
            .filter(|_| explored(pos))
            .map(|t| ground(t) == cell)
    }
}

/// `map`'s width, height and one level.
fn size(map: &[&str]) -> (u16, u16, u8) {
    let width = u16::try_from(map[0].len()).unwrap();
    (width, u16::try_from(map.len()).unwrap(), 1)
}

/// The view's three right columns in sight (one piece of two uncovered).
fn right(column: i32, _: i32) -> bool {
    column >= 2
}

// covers: CPU-STA-009
#[test]
fn the_pick_puts_the_view_where_its_tiles_in_sight_match_the_explored_map() {
    let grid = view(&MAP, (1, 2), right, GRAIL);
    let everywhere = same(&MAP, |_| true);
    // The one placement whose fifteen tiles in sight match: the view's Grail place (2, 2) on the
    // map, (1, 2) + (2, 2), in both profiles.
    for slips in [true, false] {
        let picked = pick(&grid, &everywhere, (size(&MAP), PLACE), slips);
        assert_eq!(picked, Some(Pos::new(3, 4, 0)), "{slips}");
    }
    // Nothing in sight, or nothing explored: none.
    let covered = view(&MAP, (1, 2), |_, _| false, GRAIL);
    assert_eq!(pick(&covered, &everywhere, (size(&MAP), PLACE), true), None);
    let unexplored = same(&MAP, |_| false);
    assert_eq!(pick(&grid, &unexplored, (size(&MAP), PLACE), true), None);
    // On a map of one terrain every placement matches its explored tiles: all explored, the
    // fifteens tie; explored from column 6, a row's placements count five, ten (at most twice the
    // best: a tie more) and fifteen, the next rows' fewer first: none either way.
    let flat = ["0000000000"; 10];
    let level = view(&flat, (1, 2), right, GRAIL);
    for explored in [|_: Pos| true, |pos: Pos| pos.x >= 6] {
        let matched = same(&flat, explored);
        assert_eq!(pick(&level, &matched, (size(&flat), PLACE), true), None);
    }
}

// covers: CPU-STA-009
#[test]
fn with_the_slips_the_pick_skips_the_cells_above_its_first_cell_s_row_and_the_last_column() {
    // Water but a column 0, 1, 0 on (1, 4) to (1, 6) and on (6, 4) to (6, 6), and rock on (10, 2):
    // the view from (6, 2) shows its column 0 on rows 2 to 4 and its column 4 on row 0.
    let rows: Vec<Vec<u8>> = (0..12)
        .map(|y| {
            (0..12)
                .map(|x| match (x, y) {
                    (1 | 6, 4 | 6) => b'0',
                    (1 | 6, 5) | (10, 2) => b'1',
                    _ => b'2',
                })
                .collect()
        })
        .collect();
    let map: Vec<&str> = rows
        .iter()
        .map(|row| core::str::from_utf8(row).unwrap())
        .collect();
    let shown = |column: i32, row: i32| (column == 0 && row >= 2) || (column == 4 && row == 0);
    let grid = view(&map, (6, 2), shown, Pos::new(0, 0, 0));
    let everywhere = same(&map, |_| true);
    // With them the first cell is column 0's row 2 and row 0 is never compared: the placement
    // from (1, 2) matches first and the true one ties with it (two ties: kept).
    let faithful = pick(&grid, &everywhere, (size(&map), PLACE), true);
    assert_eq!(faithful, Some(Pos::new(3, 4, 0)));
    // Without them (1, 2) meets water on (5, 2), where the view shows rock: the true one.
    let fixed = pick(&grid, &everywhere, (size(&map), PLACE), false);
    assert_eq!(fixed, Some(Pos::new(8, 4, 0)));
    // A view whose cells in sight reach the map's last column (x 5 to 7 of 8): with the slips its
    // placement is never tried, without them it is.
    let rows = [
        "22222222", "22222010", "22222110", "22222001", "22222222", "22222222", "22222222",
        "22222222",
    ];
    let shown = |column: i32, row: i32| column >= 2 && row <= 2;
    let grid = view(&rows, (3, 1), shown, Pos::new(0, 0, 0));
    let everywhere = same(&rows, |_| true);
    assert_eq!(pick(&grid, &everywhere, (size(&rows), PLACE), true), None);
    let fixed = pick(&grid, &everywhere, (size(&rows), PLACE), false);
    assert_eq!(fixed, Some(Pos::new(5, 3, 0)));
}

// covers: CPU-STA-009
#[test]
fn the_target_is_the_grail_s_mark_in_sight_else_the_nearest_covered_tile_that_can_be_dug() {
    let grass = |pos: Pos| at(&MAP, pos) == Some(0);
    let picked = Pos::new(3, 4, 0);
    // The mark in sight (column 4, row 1): at once, though covered tiles came first.
    let marked = view(&MAP, (1, 2), right, GRAIL);
    assert_eq!(refine(&marked, picked, grass, PLACE), Some(GRAIL));
    // The Grail under the covered piece (on (2, 4)): the covered grass in columns 1 and 2, the
    // fewest steps from the pick first, column by column: (1, 2) four, (1, 3) three, (1, 5) three
    // and (2, 2) three later; the tiles in sight are passed.
    let hidden = view(&MAP, (1, 2), right, Pos::new(2, 4, 0));
    assert_eq!(
        refine(&hidden, picked, grass, PLACE),
        Some(Pos::new(1, 3, 0))
    );
    // Nothing to dig: none.
    assert_eq!(refine(&hidden, picked, |_| false, PLACE), None);
    // At the map's corner the tiles left of and above it are none; the pick's own tile, covered,
    // is the nearest.
    let covered = view(&MAP, (-2, -2), |_, _| false, GRAIL);
    let corner = Pos::new(0, 0, 0);
    assert_eq!(refine(&covered, corner, grass, PLACE), Some(corner));
}

/// A piece of the fixture's puzzle: the view's columns from pixel `x`, `width` wide, its height.
fn piece(x: u16, width: u16) -> PuzzlePiece {
    PuzzlePiece {
        x,
        y: 0,
        width,
        height: 160,
    }
}

/// An object type of the fixture's: `k`, entered, of the kind `kind`.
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

/// The town fixture's rules (AI-QUIRK-1 on in `t:faithful`) with an Obelisk and a Hole type and
/// the cap of 48 Obelisks, and a puzzle of 5 × 5 tiles of 32 with the Grail at (2, 2) in it: piece
/// 0 over its two left columns, piece 1 over the three others; rank 0 uncovers piece 1. The
/// pieces' covered tiles their rectangles' own.
pub(in crate::computer) fn rules() -> GameRuleset {
    rules_covering(vec![])
}

/// [`rules`] with the pieces' covered tiles `covers` (E31 T5h; none: the rectangles' own).
pub(in crate::computer) fn rules_covering(covers: Vec<Vec<u64>>) -> GameRuleset {
    let mut core = towns_core_pack(false);
    with_slips(&mut core);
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
            covers: covers.clone(),
            touches: Vec::new(),
        };
    }
    rules_with_adventure(core, &towns, |adventure| {
        adventure.object_types.extend([
            object_type("t:obelisk", ObjectKindDef::Obelisk),
            object_type("t:hole", ObjectKindDef::Hole),
        ]);
        let params = adventure.params.as_mut().unwrap();
        params.obelisks = NonZeroU8::new(48);
        params.max_map_size = NonZeroU16::new(10).unwrap();
    })
}

/// The class [`placed`] gives a tree.
const TREE: u16 = 155;

/// An object of the type `k` on `anchor` with these masks and scenery, of the original's class: the
/// Obelisk's 57, the tent's 10, the Hole's 124, [`TREE`] without a type.
pub(in crate::computer) fn placed(
    rules: &GameRuleset,
    k: Option<&str>,
    anchor: (u16, u16),
    (blocked, visitable): (u64, u64),
    scenery: Scenery,
) -> ObjectSetup {
    ObjectSetup {
        anchor: Pos::new(anchor.0, anchor.1, 0),
        blocked: TileMask::from_bits(blocked),
        visitable: TileMask::from_bits(visitable),
        object_type: k.and_then(|k| rules.adventure().object_type_by_key(k)),
        amount: None,
        drawn: TileMask::from_bits(u64::from(blocked == 0)),
        monster: None,
        guards: None,
        scenery,
        class: match k {
            Some("t:obelisk") => 57,
            Some("t:tent") => 10,
            Some("t:hole") => 124,
            Some(_) => 0,
            None => TREE,
        },
        holds: Holds::Nothing,
        owner: None,
    }
}

/// The town fixture's game on [`MAP`] (red's town on (1, 1), blue's on (3, 0); red's hero on
/// (0, 0), blue's on (2, 2)) with Obelisks on (0, 2) and (9, 9), the Grail on [`GRAIL`], at
/// `difficulty`, `edit` made.
pub(in crate::computer) fn game(
    rules: &GameRuleset,
    difficulty: u8,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut setup = towns_setup(rules);
    let tile = setup.map.tiles[0];
    (setup.map.width, setup.map.height) = (10, 10);
    setup.map.tiles = MAP
        .iter()
        .flat_map(|row| row.bytes())
        .map(|digit| TileSetup {
            terrain: TerrainId::from_raw(u16::from(digit - b'0')),
            ..tile
        })
        .collect();
    let obelisk = |at| placed(rules, Some("t:obelisk"), at, (1, 1), Scenery::Other);
    setup.map.objects.extend([obelisk((0, 2)), obelisk((9, 9))]);
    setup.map.grail = Some(GrailSetup {
        anchor: GRAIL,
        radius: 0,
    });
    setup.difficulty = difficulty;
    edit(&mut setup);
    GameState::new(rules, &setup, 3).unwrap_or_else(|e| panic!("{e:?}"))
}

/// Red's hero onto the Obelisk on (0, 2), from (0, 0) by (1, 2) (not from above).
pub(in crate::computer) fn visit(rules: &GameRuleset, game: &mut GameState) {
    let path = vec![Pos::new(0, 1, 0), Pos::new(1, 2, 0), Pos::new(0, 2, 0)];
    let step = AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path,
    };
    let mut events: Vec<GameEvent> = Vec::new();
    let command = GameCommand::Adventure(step);
    apply(game, rules, Actor::Player(RED), command, &mut events).unwrap();
}

// covers: CPU-STA-009
#[test]
fn a_target_needs_the_difficulty_s_share_of_the_pieces_and_the_grail_buried() {
    let rules = rules();
    let mut normal = game(&rules, 1, |_| {});
    // No Obelisk marked: no piece.
    assert_eq!(
        grail(&normal, &rules, RED, &Left::default()),
        Grail::default()
    );
    // One of two marked: one piece of two, half of them (Normal's share), the view's right three
    // columns in sight with the Grail's mark: the pick (3, 4), the target the Grail's tile.
    visit(&rules, &mut normal);
    let found = Grail {
        target: Some(GRAIL),
        visited: 1,
    };
    assert_eq!(grail(&normal, &rules, RED, &Left::default()), found);
    // Blue's team marked none.
    assert_eq!(target(&normal, &rules, BLUE, &Left::default()), None);
    // Easy never; no Grail on the map, none.
    for (difficulty, buried) in [(0, Some(GRAIL)), (1, None)] {
        let mut other = game(&rules, difficulty, |setup| {
            setup.map.grail = buried.map(|anchor| GrailSetup { anchor, radius: 0 });
        });
        visit(&rules, &mut other);
        assert_eq!(
            target(&other, &rules, RED, &Left::default()),
            None,
            "{difficulty}"
        );
    }
}

// covers: CPU-STA-009
#[test]
fn the_tiles_in_sight_are_all_but_those_the_covered_pieces_pictures_cover() {
    // A view of 3 × 2: piece 0 covers the row 0's columns 0 and 1 (its row 1 left out), piece 1
    // the column 1 of row 0 and the columns 1 and 2 of row 1, piece 2 no tile.
    let covers = [vec![0b011], vec![0b010, 0b110], vec![]];
    let sight = |uncovered| sight(&covers, uncovered, 3, 2);
    assert_eq!(sight(0b111), [true; 6]);
    assert_eq!(sight(0), [false, false, true, true, false, false]);
    // A tile under an uncovered piece and a covered one stays hidden (row 0's column 1).
    assert_eq!(sight(0b001), [true, false, true, true, false, false]);
    // A covered piece covering no tile hides none; a tile in no piece is in sight.
    assert_eq!(sight(0b011), [true; 6]);
    assert_eq!(sight(0b010), [false, false, true, true, true, true]);
}

// covers: CPU-STA-009
#[test]
fn the_target_reads_the_covered_pieces_pictures_not_their_rectangles() {
    // Piece 0 covered (one Obelisk of two marked: rank 0, piece 1): its picture over the whole
    // view leaves nothing in sight, so no pick and no target, where its rectangle left the
    // three right columns and the Grail's mark.
    let whole = rules_covering(vec![vec![0x1F; 5], vec![0x1C; 5]]);
    let mut normal = game(&whole, 1, |_| {});
    visit(&whole, &mut normal);
    assert_eq!(target(&normal, &whole, RED, &Left::default()), None);
    let own = rules();
    let mut normal = game(&own, 1, |_| {});
    visit(&own, &mut normal);
    assert_eq!(target(&normal, &own, RED, &Left::default()), Some(GRAIL));
    // Its picture over the column 0 alone leaves the column 1 in sight too: the same pick and the
    // Grail's mark.
    let left = rules_covering(vec![vec![0x01; 5], vec![0x1E; 5]]);
    let mut normal = game(&left, 1, |_| {});
    visit(&left, &mut normal);
    assert_eq!(target(&normal, &left, RED, &Left::default()), Some(GRAIL));
}

// covers: CPU-STA-009
#[test]
fn a_tile_s_cell_is_its_top_object_with_its_offset_its_ground_and_whether_it_can_be_dug() {
    let rules = rules();
    // A tent visited from (5, 1) blocking (4, 1) and (5, 0), ownable; trees on (5, 1) below it
    // and on (4, 1) above it; a tree on (7, 0); a Hole on (6, 0).
    let tree = |at| placed(&rules, None, at, (1, 0), Scenery::Tree);
    let tent = placed(&rules, Some("t:tent"), (5, 1), (0x103, 1), Scenery::Ownable);
    let hole = placed(&rules, Some("t:hole"), (6, 0), (0, 0), Scenery::Other);
    let objects = [tree((5, 1)), tent, tree((4, 1)), tree((7, 0)), hole];
    let state = game(&rules, 1, |setup| setup.map.objects.extend(objects));
    let cells = Cells::new(state.adventure(), rules.adventure());
    let tile = |x, y| Pos::new(x, y, 0);
    assert_eq!(cells.object(tile(5, 1)), Some((10, 0x00)));
    assert_eq!(cells.object(tile(4, 1)), Some((10, 0x01)));
    assert_eq!(cells.object(tile(5, 0)), Some((10, 0x10)));
    let tree = Some((TREE, 0));
    assert_eq!(cells.object(tile(7, 0)), tree);
    assert_eq!(cells.object(tile(6, 0)), Some((124, 0)));
    assert_eq!(cells.object(tile(1, 1)), Some((98, 0)));
    assert_eq!(cells.object(tile(6, 2)), None);
    // The class alone keys it (AI-Q69): a tent of another type and class 10 matches it, a
    // decoration of the tree's scenery and another class does not.
    let mut other = placed(&rules, None, (7, 0), (1, 0), Scenery::Tree);
    other.class = TREE + 1;
    let mut twin = placed(&rules, Some("t:obelisk"), (6, 2), (1, 1), Scenery::Other);
    twin.class = 10;
    let changed = game(&rules, 1, |setup| setup.map.objects.extend([other, twin]));
    let changed = Cells::new(changed.adventure(), rules.adventure());
    assert_eq!(changed.object(tile(7, 0)), Some((TREE + 1, 0)));
    assert_eq!(changed.object(tile(6, 2)), cells.object(tile(5, 1)));
    // The ground and the dig's test: the tree's tile cannot be dug, a bare grass tile can; off
    // the map none.
    let blocked = cells.cell(tile(7, 0)).unwrap();
    assert_eq!((blocked.object, blocked.diggable), (tree, false));
    assert_eq!(cells.cell(tile(6, 2)), Some(ground(0)));
    assert_eq!(cells.matches(tile(6, 2), ground(0)), Some(true));
    assert_eq!(cells.matches(tile(6, 2), ground(1)), Some(false));
    assert_eq!(cells.matches(tile(7, 0), blocked), Some(true));
    assert_eq!(cells.cell(tile(10, 0)), None);
    assert_eq!(cells.matches(tile(10, 0), blocked), None);
}
