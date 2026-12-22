//! The layout objectives on small maps: each one's measure, unit and score's ends, and what is
//! left out (step 2's water zones and connections, a zone's connection to itself). The original's
//! own layouts measured are `h3-pack-rmg`'s.

use alloc::string::String;
use alloc::vec::Vec;

use super::LayoutObjective as Aim;
use super::*;
use crate::part::ZoneKind;
use crate::plan::Connected;
use crate::plan::tests::{connection, drawn, generator, zone};
use crate::settings::COLOURS;
use crate::template::KeptTemplate;

/// The measure of the map of `levels` ([`drawn`]'s letters), whose zone k has base size
/// `bases[k]`, stands on the level holding its digit (none: level 0) and has its cells' box,
/// with the connections `ways` (their zones and the ways made); `water` zones have water terrain.
/// No sea is asked for ([`aimed`]).
fn measured(
    levels: &[&[&str]],
    bases: &[i32],
    ways: &[([usize; 2], &[Way])],
    water: &[usize],
) -> LayoutMeasure {
    aimed(levels, bases, ways, water, None)
}

/// [`measured`] with the sea's target.
fn aimed(
    levels: &[&[&str]],
    bases: &[i32],
    ways: &[([usize; 2], &[Way])],
    water: &[usize],
    sea: Option<u16>,
) -> LayoutMeasure {
    started(levels, bases, ways, water, sea, &[])
}

/// [`aimed`] with players in the zones of `starts`, one or none each.
fn started(
    levels: &[&[&str]],
    bases: &[i32],
    ways: &[([usize; 2], &[Way])],
    water: &[usize],
    sea: Option<u16>,
    starts: &[Option<u8>],
) -> LayoutMeasure {
    let cells = drawn(levels);
    let mut positions = [None; COLOURS];
    positions[..starts.len()].copy_from_slice(starts);
    let template = KeptTemplate {
        index: 0,
        zones: (0..)
            .zip(bases)
            .map(|(id, &base_size)| crate::part::Zone {
                base_size,
                kind: match starts.get(id as usize) {
                    Some(_) => ZoneKind::HumanStart,
                    None => ZoneKind::Treasure,
                },
                ownership: id + 1,
                ..zone(id)
            })
            .collect(),
        connections: ways
            .iter()
            .map(|&([a, b], _)| connection(a, b, false))
            .collect(),
    };
    let zones: Vec<ZoneGenerator> = (0..bases.len())
        .map(|k| {
            let mut g = generator(k);
            if water.contains(&k) {
                g.terrain = i32::from(WATER);
            }
            for (z, rows) in (0..).zip(levels) {
                let mut here = ZoneGenerator::NO_BOUNDS;
                for (y, row) in (0..).zip(rows.iter()) {
                    for (x, _) in (0..)
                        .zip(row.chars())
                        .filter(|c| c.1.to_digit(10) == Some(k as u32))
                    {
                        let [x0, y0, x1, y1] = here;
                        here = [x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1)];
                    }
                }
                if here != ZoneGenerator::NO_BOUNDS {
                    g.position[2] = z;
                    g.bounds = here;
                }
            }
            g
        })
        .collect();
    let connected = Connected {
        ways: ways.iter().map(|w| w.1.to_vec()).collect(),
        ..Connected::default()
    };
    let state = StepState::new(&template, &positions, &cells, &zones, &[], Some(&connected));
    LayoutMeasure::new(&state, sea).unwrap()
}

/// `objective` as (value, of, score).
fn of(m: &LayoutMeasure, objective: Aim) -> (u64, u64, u32) {
    let v = m.get(objective);
    (v.value, v.of, v.score())
}

#[test]
fn the_objectives_are_listed_in_order_with_names_of_their_own() {
    for (k, objective) in Aim::ALL.into_iter().enumerate() {
        assert_eq!(objective as usize, k);
    }
    let names: Vec<&str> = Aim::ALL.map(Aim::name).to_vec();
    assert_eq!(
        names,
        [
            "teleports",
            "shipyards",
            "unmade",
            "apart",
            "ungated",
            "size",
            "worst_size",
            "spread",
            "pieces",
            "levels",
            "no_zone",
            "sea",
            "starts"
        ]
    );
}

#[test]
fn a_score_is_the_ratio_in_ten_thousandths_half_up() {
    let score = |value, of| Measured { value, of }.score();
    assert_eq!([score(0, 7), score(7, 7), score(9, 7)], [0, WORST, WORST]);
    assert_eq!([score(1, 3), score(2, 3)], [3_333, 6_667]);
    assert_eq!([score(1, 20_000), score(1, 20_001)], [1, 0]);
    assert_eq!(score(0, 0), 0, "nothing to measure");
    assert_eq!(score(u64::MAX, u64::MAX), WORST);
    assert_eq!([error(3, 4), error(4, 3), error(5, 5)], [2_500, 2_500, 0]);
    assert_eq!([error(0, 0), error(0, 1)], [0, WORST]);
}

// covers: RMG-AIM-001, RMG-AIM-002, RMG-AIM-003
#[test]
fn the_ways_made_are_counted_per_template_connection() {
    use Way::{BrokenMonoliths, Gates, Land, Monoliths, Shipyard};
    let m = measured(
        &[&["0123", "0123", "0123", "0123"]],
        &[10; 4],
        &[
            ([0, 1], &[Land]),
            ([0, 1], &[Land, Monoliths]),
            ([0, 2], &[Shipyard, Shipyard]),
            ([1, 2], &[Shipyard, BrokenMonoliths]),
            ([2, 0], &[BrokenMonoliths]),
            ([2, 1], &[]),
            ([1, 0], &[Gates]),
            ([1, 2], &[Monoliths]),
            // A zone's connection to itself; a water zone's.
            ([1, 1], &[Monoliths]),
            ([2, 3], &[Shipyard]),
            ([3, 3], &[]),
        ],
        &[3],
    );
    assert_eq!(of(&m, Aim::Teleports), (4, 8, 5_000));
    assert_eq!(of(&m, Aim::Shipyards), (2, 8, 2_500));
    // Broken monoliths alone, or no way at all.
    assert_eq!(of(&m, Aim::Unmade), (2, 8, 2_500));
    assert_eq!(m.zones.len(), 3, "the water zone is left out");
    let of_template: Vec<usize> = m.connections.iter().map(|c| c.connection).collect();
    assert_eq!(of_template, [0, 1, 2, 3, 4, 5, 6, 7]);
    let unmade: Vec<bool> = m
        .connections
        .iter()
        .map(ConnectionMeasure::unmade)
        .collect();
    assert_eq!(unmade[3..6], [false, true, true]);
    // No connection: nothing to measure.
    let m = measured(&[&["0"]], &[10], &[], &[]);
    for objective in &Aim::ALL[..5] {
        assert_eq!(of(&m, *objective), (0, 0, 0), "{objective:?}");
    }
}

// covers: RMG-AIM-004, RMG-AIM-005
#[test]
fn connected_zones_meet_along_a_border_or_above_each_other() {
    let ways = |pairs: &[[usize; 2]]| -> Vec<([usize; 2], &'static [Way])> {
        pairs.iter().map(|&p| (p, &[Way::Land][..])).collect()
    };
    // On level 0: 0 beside 1 and 2, 1 above 2, 2 and 3 only corner to corner.
    let m = measured(
        &[&["01.", "02.", "0.3"], &["4..", "...", "..5"]],
        &[10; 6],
        &ways(&[
            [1, 0],
            [1, 2],
            [0, 2],
            [2, 3],
            [0, 4],
            [3, 5],
            [4, 3],
            [1, 5],
        ]),
        &[],
    );
    assert_eq!(of(&m, Aim::Apart), (1, 4, 2_500));
    // 0 over 4, 3 over 5; 3's column and row, then 1's row, miss.
    assert_eq!(of(&m, Aim::Ungated), (2, 4, 5_000));
    // Boxes overlapping on one axis only, either one; a zone without a cell has no box.
    let m = measured(
        &[&["0..", "...", "..."], &["..1", "2..", "..."]],
        &[10; 4],
        &ways(&[[0, 1], [0, 2], [3, 1], [0, 3]]),
        &[],
    );
    assert_eq!(of(&m, Aim::Ungated), (3, 3, WORST));
    assert_eq!(
        of(&m, Aim::Apart),
        (1, 1, WORST),
        "0 and 3 stand on level 0"
    );
}

/// `rows` rows of `text`.
fn rows(parts: &[(usize, &str)]) -> Vec<String> {
    parts
        .iter()
        .flat_map(|&(n, text)| core::iter::repeat_n(String::from(text), n))
        .collect()
}

// covers: RMG-AIM-006, RMG-AIM-007
#[test]
fn a_zones_land_is_held_against_its_base_sizes_square() {
    let of_rows = |parts: &[(usize, &str)], bases: &[i32]| {
        let rows = rows(parts);
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        measured(&[&rows], bases, &[], &[])
    };
    let ten = |d| core::iter::repeat_n(d, 10).collect::<String>();
    let (a, b, sea) = (ten('0'), ten('1'), ten('~'));
    // Bases 10 and 20: one fifth and four fifths of the land.
    let m = of_rows(&[(2, &a), (8, &b)], &[10, 20]);
    assert_eq!(of(&m, Aim::Size), (0, 20_000, 0));
    assert_eq!(of(&m, Aim::WorstSize), (0, 10_000, 0));
    // Half and half: 50 for 20 is 1 - 20 / 50, 50 for 80 is 1 - 50 / 80.
    let m = of_rows(&[(5, &a), (5, &b)], &[10, 20]);
    let zones: Vec<_> = m.zones.iter().map(|z| (z.land, z.target, z.size)).collect();
    assert_eq!(zones, [(50, 20, 6_000), (50, 80, 3_750)]);
    assert_eq!(of(&m, Aim::Size), (9_750, 20_000, 4_875));
    assert_eq!(of(&m, Aim::WorstSize), (6_000, 10_000, 6_000));
    // Water is no land: the shares are of the land the zones have.
    let m = of_rows(&[(1, &a), (5, &sea), (4, &b)], &[10, 20]);
    assert_eq!(of(&m, Aim::Size).2, 0);
    // A zone without a cell is the worst; bases of 0 ask for nothing.
    let m = of_rows(&[(10, &a)], &[10, 10]);
    assert_eq!(of(&m, Aim::WorstSize).2, WORST);
    let m = of_rows(&[(10, &a)], &[0, -3]);
    let zones: Vec<_> = m.zones.iter().map(|z| (z.target, z.size)).collect();
    assert_eq!(zones, [(0, 0), (0, 0)]);
}

// covers: RMG-AIM-006, RMG-AIM-010
#[test]
fn a_zones_share_is_of_its_own_levels_land_and_the_levels_are_compared() {
    // Zone 0 has a level alone, zones 1 and 2 share the other: each has its share there.
    let up = ["0000"; 4];
    let down = ["1122"; 4];
    let m = measured(&[&up, &down], &[10; 3], &[], &[]);
    assert_eq!(of(&m, Aim::Size).2, 0);
    // 16 cells for one zone against 16 for two.
    assert_eq!(of(&m, Aim::Levels), (5_000, 10_000, 5_000));
    // The larger zone's square is worth both: the levels even.
    let m = measured(&[&["0000"; 4], &["1112"; 4]], &[10, 8, 6], &[], &[]);
    assert_eq!(of(&m, Aim::Levels), (0, 10_000, 0));
    // A level without a zone; one level: nothing to compare.
    for levels in [[&up[..], &["rrrr"; 4]], [&["~~~~"; 4], &up[..]]] {
        let m = measured(&levels, &[10], &[], &[]);
        assert_eq!(of(&m, Aim::Levels).2, WORST);
    }
    let m = measured(&[&up], &[10], &[], &[]);
    assert_eq!(of(&m, Aim::Levels), (0, 0, 0));
}

// covers: RMG-AIM-008
#[test]
fn the_spread_is_0_for_a_disc_and_the_worst_for_a_line() {
    let spread = |cells: &[[u64; 2]]| {
        let mut r = Region::default();
        for &[x, y] in cells {
            r.land += 1;
            r.sum[0] += x;
            r.sum[1] += y;
            r.squares += x * x + y * y;
        }
        r.spread()
    };
    let square = |x0: u64, side: u64| -> Vec<[u64; 2]> {
        (0..side * side)
            .map(|k| [x0 + k % side, 100 + k / side])
            .collect()
    };
    // A square is 3 / pi of a disc, whatever its size and place.
    assert_eq!(spread(&square(0, 1)), 451);
    assert_eq!(spread(&square(40, 12)), 451);
    let disc: Vec<[u64; 2]> = (0..61 * 61u64)
        .map(|k| [k % 61, k / 61])
        .filter(|&[x, y]| x.abs_diff(30).pow(2) + y.abs_diff(30).pow(2) <= 900)
        .collect();
    assert!(spread(&disc) < 5, "{}", spread(&disc));
    // A strip of 1 x 100: 6 a b / (pi (a^2 + b^2)).
    let strip: Vec<[u64; 2]> = (0..100).map(|k| [7, k]).collect();
    assert_eq!(spread(&strip), 9_809);
    // Two squares apart are no disc, two that touch less so.
    let pair = |gap: u64| [square(0, 6), square(6 + gap, 6)].concat();
    assert!(spread(&pair(0)) < spread(&pair(3)));
    // Nothing.
    assert_eq!(spread(&[]), WORST);
    // The mean over the zones.
    let m = measured(&[&["0011"; 4]], &[10; 2], &[], &[]);
    assert_eq!(m.zones[0].spread, 2_361);
    assert_eq!(of(&m, Aim::Spread), (4_722, 20_000, 2_361));
}

// covers: RMG-AIM-009, RMG-AIM-011
#[test]
fn land_off_its_zones_largest_piece_and_cells_of_no_zone_are_counted() {
    // Zone 0: a piece of 3 joined at corners, one of 2 past zone 1; zone 1's water and rock are no
    // land; zone 2 a water zone with an islet.
    let m = measured(
        &[&["0..1.", ".0.1.", "0..1.", "~r.1.", "22.00"]],
        &[10; 3],
        &[],
        &[2],
    );
    assert_eq!((m.zones[0].land, m.zones[0].outside), (5, 2));
    assert_eq!((m.zones[1].land, m.zones[1].outside), (4, 0));
    assert_eq!(of(&m, Aim::Pieces), (2, 9, 2_222));
    assert_eq!(of(&m, Aim::NoZone), (14, 25, 5_600));
    // A zone's sea is of the zone, but no land.
    let m = measured(&[&["0w", "w0"]], &[10], &[], &[]);
    assert_eq!((m.zones[0].land, m.zones[0].outside), (2, 0));
    assert_eq!(of(&m, Aim::NoZone), (0, 4, 0));
    // Nor is one of the water zones whose number reads as below 0 no zone.
    let m = measured(&[&["0W", "W."]], &[10], &[], &[]);
    assert_eq!(of(&m, Aim::NoZone), (1, 4, 2_500));
    // No land at all.
    let m = measured(&[&["~"]], &[10], &[], &[]);
    assert_eq!(of(&m, Aim::Pieces), (0, 0, 0));
    assert_eq!(of(&m, Aim::NoZone).2, WORST);
}

// covers: RMG-AIM-012
#[test]
fn the_sea_is_held_against_its_target() {
    // The sea of the map of `levels` against `target`.
    let at_sea = |levels: &[&[&str]], target: u16| {
        let m = aimed(levels, &[10], &[], &[], Some(target));
        of(&m, Aim::Sea)
    };
    // 5 of 25 cells: a fifth, a zone's own sea and no zone's alike.
    let fifth = ["0~000", "00w00", "0000~", "w00~0", "00000"];
    assert_eq!(at_sea(&[&fifth], 2_000), (0, 10_000, 0));
    // Half of the target and twice it are as far off.
    assert_eq!(at_sea(&[&fifth], 4_000), (5_000, 10_000, 5_000));
    assert_eq!(at_sea(&[&fifth], 1_000), (5_000, 10_000, 5_000));
    // No water at all is the worst.
    let dry = ["00", ".0"];
    assert_eq!(at_sea(&[&dry], 2_000).2, WORST);
    // Meant dry, the water's part of a fifth of the level: 1 cell of 25, then 5, then all.
    let pond = ["00000", "00~00", "00000", "00000", "00000"];
    assert_eq!(at_sea(&[&dry], 0), (0, 10_000, 0));
    assert_eq!(at_sea(&[&pond], 0), (2_000, 10_000, 2_000));
    assert_eq!(at_sea(&[&fifth], 0), (10_000, 10_000, WORST));
    assert_eq!(at_sea(&[&["~~~~~"; 5]], 0).2, WORST);
    // Level 0 alone counts.
    assert_eq!(at_sea(&[&fifth, &["~~~~~"; 5]], 2_000).2, 0);
    // No target (no water): nothing to measure.
    assert_eq!(
        of(&measured(&[&fifth], &[10], &[], &[]), Aim::Sea),
        (0, 0, 0)
    );
}

// covers: RMG-AIM-012
#[test]
fn a_map_with_water_has_a_target_for_its_sea() {
    let of = |water| sea_target(water, SEA_TARGETS);
    assert_eq!(of(Water::None), None);
    assert_eq!(of(Water::Normal), Some(2_000));
    assert_eq!(of(Water::Islands), Some(5_000));
    assert_eq!(of(Water::Random), None);
}

// covers: RMG-AIM-001
#[test]
fn before_step_6_there_is_nothing_to_measure() {
    let template = KeptTemplate {
        index: 0,
        zones: Vec::new(),
        connections: Vec::new(),
    };
    let cells = Cells::new(2, 1);
    let state = StepState::new(&template, &[None; 8], &cells, &[], &[], None);
    assert_eq!(LayoutMeasure::new(&state, None), None);
}

// covers: RMG-AIM-013
/// The players' starts: land for its demand, and the ways to the template zones beside them, not to
/// step 2's water zone.
#[test]
fn unlike_starts_are_measured() {
    // Zones 0 and 1 of 8 and 6 cells, zone 2 between them, 3 the water's.
    let map: &[&str] = &[
        "0000...", "0000...", "2222...", "2222...", "1111...", "11.....", "3333...",
    ];
    let ways: &[([usize; 2], &[Way])] = &[([0, 2], &[]), ([2, 1], &[]), ([1, 3], &[])];
    let measure = |starts: &[Option<u8>]| started(&[map], &[10; 4], ways, &[3], None, starts);
    let m = measure(&[Some(3), Some(0)]);
    // Zone 0's middle is 2 rows above zone 2's, zone 1's 1.83 below and a third of a column off.
    let ways = 1.0 - ((1.0_f64 + 5.5 * 5.5) / 9.0).sqrt() / 2.0;
    let ways = (ways * 1e4).round() as u32;
    let [land, way] = m.starts.map(Option::unwrap);
    assert_eq!(land, 2_500);
    assert!(way.abs_diff(ways) < 10, "{way} {ways}");
    assert_eq!(of(&m, Aim::Starts).0, u64::from(land + way));
    assert_eq!(of(&m, Aim::Starts).1, 20_000);
    // One player, or none: nothing to measure.
    for starts in [&[Some(3), None][..], &[None, None], &[]] {
        let m = measure(starts);
        assert_eq!((m.starts, of(&m, Aim::Starts)), ([None; 2], (0, 0, 0)));
    }
}
