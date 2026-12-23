//! The original's maps as a table and the score from it (RMG-AIM-047 and -048), on a table made by
//! hand.

use alloc::format;
use alloc::string::ToString;
use alloc::vec;

use super::*;
use crate::settings::MapSize;

const ROW: LookRow = LookRow {
    quantiles: [100, 200, 300, 400, 500, 600, 700],
    always: true,
};

type Columns = [[Option<LookColumn>; LOOK_STATISTICS]; 2];

/// Every statistic with [`ROW`] in every group, its limit two deviations; the underground without
/// the coast.
fn columns() -> Columns {
    core::array::from_fn(|level| {
        LookStatistic::ALL.map(|s| {
            (level == 0 || s.family() != LookFamily::Coast).then(|| LookColumn {
                floor: 1,
                limit: 2_000,
                rows: vec![Some(ROW); ROWS[level]],
            })
        })
    })
}

const PLAIN: LookScales = LookScales {
    blocks: [[LookScale::PLAIN; LOOK_BLOCKS]; 2],
    parts: [LookScale::PLAIN; 2],
    sizes: [LookScale::PLAIN; 4],
};

fn table(columns: Columns, scales: [LookScales; 2]) -> LookTable {
    LookTable::new(LOOK_VERSION, columns, scales).unwrap()
}

/// A map of so many levels, every statistic at the median but those given.
fn map(levels: usize, other: &[(usize, LookStatistic, Option<u32>)]) -> LookMeasure {
    let mut levels = vec![[Some(400); LOOK_STATISTICS]; levels];
    for &(level, statistic, value) in other {
        levels[level][statistic as usize] = value;
    }
    LookMeasure {
        size: MapSize::Medium,
        water: Water::Normal,
        levels,
    }
}

// covers: RMG-AIM-047
/// A value's place: a quantile's own, between two in proportion, beyond the last ones by the group's
/// scale; the scale is at least the floor and the place at most forty deviations.
#[test]
fn a_value_has_a_place_among_the_quantiles() {
    let place = |v| ROW.place(v, 1);
    assert_eq!([100, 200, 400, 700].map(place), [-1_960, -1_282, 0, 1_960]);
    assert_eq!([350, 450, 650].map(place), [-337, 337, 1_621]);
    // From 200 to 600 are 2.563 deviations of 156.
    assert_eq!([0, 1_012].map(place), [-2_601, 3_960]);
    assert_eq!(ROW.place(1_012, 312), 2_960, "the floor's scale");
    assert_eq!(place(1_000_000), 40_000);
    let falls = LookRow {
        quantiles: [
            900_000, 900_001, 900_001, 900_001, 900_001, 900_002, 900_003,
        ],
        always: true,
    };
    assert_eq!(falls.place(0, 1), -40_000);
}

// covers: RMG-AIM-047
/// Quantiles that agree: a value on them is in their middle, one beyond them starts from the
/// nearest of them.
#[test]
fn quantiles_may_agree() {
    let place = |quantiles, v| {
        LookRow {
            quantiles,
            always: true,
        }
        .place(v, 100)
    };
    let low = [0, 0, 0, 0, 10, 20, 30];
    assert_eq!(place(low, 0), -980, "the middle of the first four");
    assert_eq!(place(low, 5), 337);
    assert_eq!(
        place([5, 5, 5, 5, 10, 20, 30], 0),
        -50,
        "from the median down"
    );
    let high = [0, 10, 20, 30, 30, 30, 30];
    assert_eq!(place(high, 30), 980);
    assert_eq!(place(high, 40), 100, "from the median up");
    let one = [7; 7];
    assert_eq!([6, 7, 8].map(|v| place(one, v)), [-10, 0, 10]);
}

// covers: RMG-AIM-047, RMG-AIM-048
/// A statistic counts by its limit; one the map lacks half as far again where every original has it,
/// nothing elsewhere; one its group has no row for says nothing.
#[test]
fn a_statistic_is_as_far_as_its_limit_says() {
    let mut columns = columns();
    let (roads, ends) = (LookStatistic::Roads, LookStatistic::RoadEnds);
    // Medium with normal water: the fifth row.
    let group = |c: &mut Columns, s: LookStatistic, row: Option<LookRow>| {
        c[0][s as usize].as_mut().unwrap().rows[4] = row;
    };
    group(&mut columns, LookStatistic::RoadBends, None);
    group(
        &mut columns,
        LookStatistic::GoalsToRoad,
        Some(LookRow {
            always: false,
            ..ROW
        }),
    );
    let table = table(columns, [PLAIN; 2]);
    let map = map(
        1,
        &[
            (0, roads, Some(700)),
            (0, ends, None),
            (0, LookStatistic::RoadBends, Some(9_000)),
            (0, LookStatistic::GoalsToRoad, None),
        ],
    );
    let places = table.places(&map, 0);
    let at = |s: LookStatistic| (places[s as usize].place, places[s as usize].far);
    assert_eq!(at(roads), (Some(1_960), 980));
    assert_eq!(at(ends), (None, 1_500));
    assert_eq!(at(LookStatistic::RoadBends), (None, 0));
    assert_eq!(at(LookStatistic::GoalsToRoad), (None, 0));
    assert_eq!(at(LookStatistic::Density), (Some(0), 0));
    // The family's three farthest, the whole's five.
    let far = table.far(&map);
    assert_eq!(far.len(), 1);
    assert_eq!(far[0][LookFamily::Road as usize], Some((1_500 + 980) / 3));
    assert_eq!(far[0][LookFamily::Mask as usize], Some(0));
    assert_eq!(far[0][WHOLE], Some((1_500 + 980) / 5));
    let score = table.score(&map);
    assert_eq!(score.score, 826, "the family is farther than the whole");
    let far = score
        .farthest
        .map(|p| p.map(|p| (p.level, p.statistic, p.far)));
    assert_eq!(far, [Some((0, ends, 1_500)), Some((0, roads, 980)), None]);
}

// covers: RMG-AIM-048
/// The rows are the surface's by size and water and the underground's by size.
#[test]
fn a_map_is_compared_with_its_own_kind() {
    let mut columns = columns();
    for (level, of) in columns.iter_mut().enumerate() {
        for column in of.iter_mut().flatten() {
            for (k, row) in column.rows.iter_mut().enumerate() {
                let add = 1_000 * (k as u32 + 1 + 100 * level as u32);
                *row = Some(LookRow {
                    quantiles: ROW.quantiles.map(|q| q + add),
                    always: true,
                });
            }
        }
    }
    let table = table(columns, [PLAIN; 2]);
    let sizes = [
        MapSize::Small,
        MapSize::Medium,
        MapSize::Large,
        MapSize::ExtraLarge,
    ];
    let waters = [Water::None, Water::Normal, Water::Islands];
    for (k, size) in sizes.into_iter().enumerate() {
        for (w, water) in waters.into_iter().enumerate() {
            let value = |n: usize| [Some(1_000 * n as u32 + 400); LOOK_STATISTICS];
            let map = LookMeasure {
                size,
                water,
                levels: vec![value(3 * k + w + 1), value(k + 101)],
            };
            assert_eq!(table.score(&map).score, 0, "{size:?} {water:?}");
            let other = LookMeasure {
                water: waters[(w + 1) % 3],
                ..map
            };
            assert!(table.score(&other).score > 0);
        }
    }
}

// covers: RMG-AIM-048
/// Each block by its scale of the map's number of levels, the levels' mean, the farther of the whole
/// and the farthest family by theirs, the score by the map's size's; a level without a family is left
/// out of its mean.
#[test]
fn the_scales_say_what_is_ordinary() {
    let scale = |median, way| LookScale { median, way };
    let mut two = PLAIN;
    two.blocks[0][LookFamily::Coast as usize] = scale(100, 500);
    two.blocks[0][WHOLE] = scale(0, 100);
    two.blocks[1][WHOLE] = scale(200, 100);
    two.parts = [scale(1_000, 2_000), scale(-200, 1_000)];
    two.sizes = [
        scale(0, 1),
        scale(300, 500),
        scale(-40, 4_000),
        scale(2_000, 1_000),
    ];
    let table = table(columns(), [PLAIN, two]);
    let sea = [
        (0, LookStatistic::Sea, Some(700)),
        (0, LookStatistic::Rim, Some(700)),
        (0, LookStatistic::CoastTeeth, Some(700)),
    ];
    // The coast's three at 980: the family's mean is that, the whole's 588.
    let map = map(2, &sea);
    // The coast (980 − 100) / 0.5 on the only level that has one; the whole 5 880 above and
    // −2 000 below.
    assert_eq!(table.parts(&map), [1_940, 1_760]);
    // (1 940 − 1 000) / 2 against 1 760 + 200.
    assert_eq!(table.farther(&map), 1_960);
    let of = |size| {
        let levels = map.levels.clone();
        table
            .score(&LookMeasure {
                size,
                levels,
                ..map
            })
            .score
    };
    use MapSize::{ExtraLarge, Large, Medium, Small};
    let scores = [Small, Medium, Large, ExtraLarge].map(of);
    assert_eq!(scores, [WORST, (1_960 - 300) * 2, (1_960 + 40) / 4, 0]);
    // One level alone, by the plain scales.
    let alone = LookMeasure {
        levels: vec![map.levels[0]],
        ..map
    };
    assert_eq!(table.parts(&alone), [588, 980]);
    let none = LookMeasure {
        levels: vec![],
        ..alone
    };
    assert_eq!(table.score(&none).score, 0);
    assert_eq!(table.score(&none).farthest, [None; 3]);
}

// covers: RMG-AIM-048
/// The score ends at the worst, whatever the numbers; the least scales do not overflow.
#[test]
fn a_score_has_an_end() {
    let least = LookScale {
        median: -(GREATEST as i32),
        way: 1,
    };
    let scales = LookScales {
        blocks: [[least; LOOK_BLOCKS]; 2],
        parts: [least; 2],
        sizes: [least; 4],
    };
    let mut columns = columns();
    for column in columns.iter_mut().flatten().flatten() {
        column.limit = 1;
    }
    let table = table(columns, [scales; 2]);
    let far = LookMeasure {
        levels: vec![[Some(u32::MAX); LOOK_STATISTICS]; 3],
        ..map(1, &[])
    };
    assert_eq!(table.score(&far).score, WORST);
    assert_eq!(table.far(&far).len(), 2, "a map has two levels");
}

/// A table is refused for another version, rows that are no group's,
/// numbers out of range and a scale without a way.
#[test]
fn a_table_that_does_not_fit_is_refused() {
    let new = |columns, scales| LookTable::new(LOOK_VERSION, columns, scales).unwrap_err();
    let version = LookTable::new(LOOK_VERSION + 1, columns(), [PLAIN; 2]).unwrap_err();
    assert_eq!(version, LookFault::Version(LOOK_VERSION + 1));
    assert_eq!(
        version.to_string(),
        format!(
            "for version {} of the measure, not {LOOK_VERSION}",
            LOOK_VERSION + 1
        )
    );
    let density = LookStatistic::Density;
    let changed = |level: usize, change: &dyn Fn(&mut LookColumn)| {
        let mut columns = columns();
        change(columns[level][density as usize].as_mut().unwrap());
        new(columns, [PLAIN; 2])
    };
    let fault = changed(1, &|c| c.rows.truncate(3));
    let (level, statistic) = (1, density);
    assert_eq!(fault, LookFault::Rows { level, statistic });
    assert_eq!(
        fault.to_string(),
        "the underground's `density` has not a row per group"
    );
    let level = 0;
    let numbers: [&dyn Fn(&mut LookColumn); 5] = [
        &|c| c.floor = 0,
        &|c| c.limit = GREATEST + 1,
        &|c| c.limit = 0,
        &|c| c.rows[3].as_mut().unwrap().quantiles[2] = 199,
        &|c| c.rows[3].as_mut().unwrap().quantiles[6] = GREATEST + 1,
    ];
    for change in numbers {
        let fault = changed(level, change);
        assert_eq!(fault, LookFault::Numbers { level, statistic });
        assert_eq!(
            fault.to_string(),
            "the surface's `density` has quantiles that fall or a number out of range"
        );
    }
    for (median, way) in [(0, 0), (0, GREATEST + 1), (-(GREATEST as i32) - 1, 1)] {
        let mut scales = [PLAIN; 2];
        scales[1].sizes[3] = LookScale { median, way };
        let mut parts = [PLAIN; 2];
        parts[0].parts[1] = LookScale { median, way };
        for scales in [scales, parts] {
            let fault = new(columns(), scales);
            assert_eq!(fault, LookFault::Scale);
            assert_eq!(fault.to_string(), "a scale has a number out of range");
        }
    }
}

/// The table's hash tells every number of it.
#[test]
fn the_hash_is_the_tables_own() {
    let hash = |columns, scales| table(columns, scales).content_hash();
    let plain = hash(columns(), [PLAIN; 2]);
    assert_eq!(plain, hash(columns(), [PLAIN; 2]));
    let changes: [&dyn Fn(&mut LookColumn); 5] = [
        &|c| c.floor = 2,
        &|c| c.limit = 3,
        &|c| c.rows[0] = None,
        &|c| c.rows[0].as_mut().unwrap().always = false,
        &|c| c.rows[0].as_mut().unwrap().quantiles[6] = 701,
    ];
    let mut seen = vec![plain];
    for change in changes {
        let mut columns = columns();
        change(columns[1][0].as_mut().unwrap());
        seen.push(hash(columns, [PLAIN; 2]));
    }
    let mut without = columns();
    without[1][0] = None;
    seen.push(hash(without, [PLAIN; 2]));
    let mut scales = [PLAIN; 2];
    scales[1].parts[1].way = 7;
    seen.push(hash(columns(), scales));
    scales[1].sizes[2].way = 7;
    seen.push(hash(columns(), scales));
    for (k, a) in seen.iter().enumerate() {
        assert!(!seen[..k].contains(a), "the change {k} shows");
    }
}

/// The statistics have names of their own and lie family by family.
#[test]
fn the_statistics_are_listed_by_family() {
    let all = LookStatistic::ALL;
    for (k, s) in all.into_iter().enumerate() {
        assert_eq!(s as usize, k);
        assert!(!s.name().is_empty());
        assert!(all[..k].iter().all(|o| o.name() != s.name()));
        assert!(all[..k].iter().all(|o| o.family() <= s.family()));
    }
    for (k, f) in LookFamily::ALL.into_iter().enumerate() {
        assert_eq!(f as usize, k);
    }
}
