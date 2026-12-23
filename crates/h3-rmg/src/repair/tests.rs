//! The repair of a try's map: the targets, step 2's zones on one level and on two, the islands'
//! coasts.

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::part::{Connection, ZoneKind};
use crate::template::KeptConnection;
use crate::tests::zone;

const WATER: i32 = 8;

/// A zone generator of template zone `k` at `position`, of land or of water.
fn generator(k: usize, position: [i32; 3], water: bool) -> ZoneGenerator {
    ZoneGenerator {
        zone: k,
        town_type: -1,
        town_type_2: -1,
        terrain: if water { WATER } else { 2 },
        position,
        size: 10,
        bounds: ZoneGenerator::NO_BOUNDS,
        town: None,
    }
}

/// A template of zones with these base sizes and connections (of the template, or step 2's own).
fn template(bases: &[i32], connections: &[([usize; 2], bool)]) -> KeptTemplate {
    let zones = bases.iter().zip(0..).map(|(&base_size, id)| Zone {
        base_size,
        ..zone(id, ZoneKind::Treasure, [0, 8], [0, 8], 0)
    });
    let connection = |&(zones, created): &([usize; 2], bool)| KeptConnection {
        zones,
        row: Connection {
            zones: zones.map(|z| z as i32),
            value: 0,
            wide: false,
            border_guard: false,
            humans: [0, 8],
            players: [0, 8],
        },
        created,
    };
    KeptTemplate {
        index: 0,
        zones: zones.collect(),
        connections: connections.iter().map(connection).collect(),
    }
}

/// `levels` of `side` x `side` cells, each of the zone `of` says (none: no zone) and land or not.
fn map(side: i32, levels: i32, of: impl Fn([i32; 3]) -> (Option<u8>, bool)) -> Cells {
    let mut cells = Cells::new(side, levels);
    for (i, c) in (0..).zip(cells.cells_mut()) {
        let (zone, land) = of([i % side, i / side % side, i / (side * side)]);
        if let Some(zone) = zone {
            c.mark(zone, land);
        }
    }
    cells
}

/// Per zone below `n`, then for no zone, the cells of level `z`, all of them and the land.
fn sizes(cells: &Cells, n: usize, z: usize) -> Vec<[usize; 2]> {
    let area = (cells.size().0 * cells.size().0) as usize;
    let mut out = vec![[0; 2]; n + 1];
    for c in &cells.cells()[z * area..(z + 1) * area] {
        let size = &mut out[usize::from(c.zone_byte()).min(n)];
        size[0] += 1;
        size[1] += usize::from(c.is_land());
    }
    out
}

const PLAIN: Repair = Repair {
    seed: 3,
    sea: None,
    gate_room: 0,
};

#[test]
fn cells_are_shared_out_whole() {
    assert_eq!(shared_out(10, &[1, 1, 1]), [3, 4, 3]);
    assert_eq!(shared_out(7, &[0, 3, 0, 1]), [0, 5, 0, 2]);
    assert_eq!(shared_out(7, &[0, 0]), [0, 0]);
    // The greatest base sizes a table can hold.
    let most = i128::from(i32::MAX).pow(2);
    assert_eq!(shared_out(20_736, &[most; 2]), [10_368, 10_368]);
}

// covers: RMG-ZON-015
/// The zones by the squares of their bases, a base below 1 as 1, the others in the parts they have:
/// of what the zones have, of what a sea leaves them, at least half of what they have, of all on a map
/// meant dry; as before where there is nobody to take from.
#[test]
fn the_targets_are_the_bases_squares_shares() {
    let gens = [
        generator(0, [0, 0, 0], false),
        generator(1, [0, 0, 0], false),
        generator(2, [0, 0, 0], true),
        generator(3, [0, 0, 1], false),
        generator(9, [0, 0, 1], false),
    ];
    let zones = template(&[2, 4, 5, -3], &[]).zones;
    let level = |z| shares(&zones, &gens, z);
    assert_eq!(level(0), [4, 16, 0, 0, 0, 0]);
    // The last one's zone is not in the template: never so on a map.
    assert_eq!(level(1), [0, 0, 0, 1, 0, 0]);
    let of = |land| targets(&[30, 30, 30, 0, 0, 10], &level(0), land);
    assert_eq!(of(None), [12, 48, 30, 0, 0, 10]);
    assert_eq!(of(Some(80)), [16, 64, 15, 0, 0, 5]);
    assert_eq!(of(Some(100)), [20, 80, 0, 0, 0, 0]);
    assert_eq!(of(Some(20)), [4, 16, 60, 0, 0, 20]);
    let full = targets(&[60, 40, 0, 0, 0, 0], &level(0), Some(80));
    assert_eq!(full, [20, 80, 0, 0, 0, 0]);
    let bare = targets(&[0, 0, 60, 0, 0, 40], &level(0), Some(80));
    assert_eq!(bare, [0, 0, 60, 0, 0, 40]);
    // Without a target none; meant dry all of the level.
    let land = |sea| Repair { sea, ..PLAIN }.land(&[700, 301, 295], &[1, 4, 0]);
    let lands = [None, Some(0), Some(2_000), Some(10_000)].map(land);
    assert_eq!(lands, [None, Some(1_296), Some(1_036), Some(500)]);
}

/// Zones 0 and 1 side by side in the left half and the middle, water zone 2 to the right.
fn coast(side: i32) -> (KeptTemplate, Vec<ZoneGenerator>, Cells) {
    let gens = [2, 6, 10].map(|x| [x * side / 12, side / 2, 0]);
    let of = |k: usize| generator(k, gens[k], k == 2);
    let cells = map(side, 1, |[x, _, _]| (Some((3 * x / side) as u8), true));
    // The template's connection, step 6's to the water and one step 6 makes no way for.
    let links = [
        ([0, 1], false),
        ([1, 2], false),
        ([0, 2], true),
        ([1, 1], false),
    ];
    (
        template(&[10, 20, 10], &links),
        [0, 1, 2].map(of).to_vec(),
        cells,
    )
}

// covers: RMG-ZON-015
/// With water the zones take or give the sea's share, their own shares by the bases' squares; a map
/// meant dry gives them all but what the coast's shipyards need. Every cell stays land of its zone.
#[test]
fn the_zones_take_what_the_sea_leaves_them() {
    let (template, gens, start) = coast(24);
    for (sea, land) in [
        (None, 384),
        (Some(2_000), 460),
        (Some(4_500), 316),
        (Some(0), 576),
    ] {
        let mut cells = start.clone();
        Repair { sea, ..PLAIN }.zones(Water::Normal, &template, &gens, &[], &mut cells);
        let now = sizes(&cells, 3, 0);
        let zones = now[0][0] + now[1][0];
        let near = |have: usize, want: usize| have.abs_diff(want) * 50 <= want;
        if sea == Some(0) {
            // Water zone 2 keeps a border of twelve sides, no more than two cells wide.
            assert!((540..576).contains(&zones) && now[2][0] > 0, "{now:?}");
        } else {
            assert!(near(zones, land), "{sea:?} {now:?}");
        }
        assert!(
            near(now[0][0], zones / 5) && near(now[1][0], zones * 4 / 5),
            "{now:?}"
        );
        assert!(now.iter().all(|[cells, land]| cells == land) && now[3][0] == 0);
    }
}

// covers: RMG-ZON-015
/// The underground: rock stays rock around its points, a cell given to it is no land any more, and a
/// pocket without a point is the zone's.
#[test]
fn the_underground_keeps_its_rock() {
    let gens = [
        generator(0, [12, 12, 0], false),
        generator(1, [4, 12, 1], false),
        generator(2, [18, 12, 1], false),
    ];
    let template = template(&[10, 10, 20], &[([0, 1], false)]);
    // Zone 1 above rock; zone 2 with a pocket.
    let start = map(24, 2, |[x, y, z]| match (z, x, y) {
        (0, ..) => (Some(0), true),
        (_, 0..=11, 0..=15) => (Some(1), true),
        (_, 0..=11, _) | (_, 18, 12) => (None, false),
        _ => (Some(2), true),
    });
    let mut cells = start.clone();
    PLAIN.zones(
        Water::None,
        &template,
        &gens,
        &[[2, 22], [-5, 30]],
        &mut cells,
    );
    assert_eq!(sizes(&cells, 3, 0), sizes(&start, 3, 0));
    let now = sizes(&cells, 3, 1);
    assert!((91..=99).contains(&now[1][0]), "{now:?}");
    assert!((376..=390).contains(&now[2][0]), "{now:?}");
    assert_eq!([now[1][0], now[2][0], 0], [now[1][1], now[2][1], now[3][1]]);
    assert_eq!(
        cells.get(2, 22, 1).map(Cell::zone_byte),
        Some(Cell::NO_ZONE)
    );
    assert_eq!(cells.get(18, 12, 1).map(|c| c.zone_byte()), Some(2));
}

// covers: RMG-ZON-017
/// Zones 0 and 2 of the two levels, a gap apart, get ground for a gate, whichever the connection
/// names first; without room asked for they do not. A connection's border stays.
#[test]
fn a_gates_zones_get_their_room() {
    let gens = [
        generator(0, [3, 8, 0], false),
        generator(1, [12, 8, 0], false),
        generator(2, [13, 8, 1], false),
        generator(3, [4, 8, 1], false),
    ];
    let start = map(16, 2, |[x, _, z]| {
        (Some([[0, 1], [3, 2]][z as usize][usize::from(x > 7)]), true)
    });
    for (link, room) in [([0, 2], 60), ([2, 0], 60), ([0, 2], 0)] {
        let template = template(&[10; 4], &[([0, 1], false), (link, false), ([2, 3], false)]);
        let mut cells = start.clone();
        let repair = Repair {
            gate_room: room,
            ..PLAIN
        };
        repair.zones(Water::None, &template, &gens, &[], &mut cells);
        let (above, below) = cells.cells().split_at(256);
        let both = above.iter().zip(below);
        let shared = both
            .filter(|(a, b)| (a.zone_byte(), b.zone_byte()) == (0, 2))
            .count();
        assert!(shared >= usize::from(room), "{link:?} {shared}");
        assert!(room > 0 || shared < 40, "{shared}");
    }
}

// covers: RMG-ZON-016
/// Islands that grow until their zones' straight border stops them: none comes within two cells of it,
/// and what lies a third away is land in every second place or so, not a straight coast.
#[test]
fn a_coast_the_zones_border_stops_is_no_straight_line() {
    let gens = [
        generator(0, [8, 16, 0], false),
        generator(1, [24, 16, 0], false),
    ];
    let zones = template(&[10, 10], &[]).zones;
    let mut cells = map(32, 1, |[x, y, _]| {
        let square = |x0: i32| (x - x0).abs() < 5 && (y - 16).abs() < 12;
        (Some(u8::from(x > 15)), square(8) || square(23))
    });
    let repair = Repair {
        sea: Some(0),
        ..PLAIN
    };
    repair.coasts(&zones, &gens, &mut cells);
    let land = |x: i32| {
        let on = |&y: &i32| cells.get(x, y, 0).is_some_and(Cell::is_land);
        (0..32).filter(on).count()
    };
    assert_eq!([14, 15, 16, 17].map(land), [0; 4]);
    assert!([13, 18].iter().all(|&x| (8..=24).contains(&land(x))));
    assert_eq!([10, 21].map(land), [32; 2]);
}

// covers: RMG-ZON-016
/// The islands: zones 0 and 1 of the surface keep their cells; their land goes to its share of what
/// the sea leaves, an islet drowned, two cells off any other zone. The water zone's land bits and the
/// underground stay as they were.
#[test]
fn the_islands_get_their_shares_of_the_land() {
    let gens = [
        generator(0, [8, 16, 0], false),
        generator(1, [24, 16, 0], false),
        generator(2, [28, 16, 0], true),
        generator(3, [16, 16, 1], false),
    ];
    let zones = template(&[10, 10, 10, 10], &[]).zones;
    let start = map(32, 2, |[x, y, z]| {
        let zone = [[0, 1][usize::from(x > 15)], 3][z as usize];
        let zone = if z == 0 && x > 27 { 2 } else { zone };
        let square = |x0: i32, half: i32| (x - x0).abs() <= half && (y - 16).abs() <= half;
        let islet = (x, y) == (3, 3);
        (
            Some(zone),
            z == 1 || square(8, 3) || square(21, 2) || islet || x == 30,
        )
    });
    let shapes = |cells: &Cells| {
        cells
            .cells()
            .iter()
            .map(Cell::zone_byte)
            .collect::<Vec<_>>()
    };
    let mut cells = start.clone();
    let repair = Repair {
        sea: Some(7_000),
        ..PLAIN
    };
    repair.coasts(&zones, &gens, &mut cells);
    assert_eq!(shapes(&cells), shapes(&start));
    let now = sizes(&cells, 4, 0);
    // 1 024 x 0.3 = 307 cells of land, shared alike.
    assert_eq!([now[0][1], now[1][1], now[2][1]], [154, 153, 32]);
    assert_eq!(sizes(&cells, 4, 1), sizes(&start, 4, 1));
    let land = |x: i32, y: i32| cells.get(x, y, 0).is_some_and(Cell::is_land);
    assert!(!land(3, 3) && land(8, 16) && land(21, 16));
    assert!((0..32).all(|y| (14..18).chain(26..28).all(|x| !land(x, y))));
    // The step 2 half leaves the surface alone.
    let template = template(&[10, 10, 10, 10], &[]);
    let mut cells = start.clone();
    repair.zones(Water::Islands, &template, &gens, &[], &mut cells);
    assert_eq!(cells, start);
}
