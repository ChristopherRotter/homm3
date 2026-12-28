//! A finished map measured and judged whole, by a table made by hand.

use alloc::vec;

use super::table::LookRow;
use super::*;

/// A table that knows the surface's water alone, little of it, and what it says of `map`.
pub(crate) fn a_table(map: &GeneratedMap) -> (LookTable, LookScore) {
    let mut columns = [const { [const { None }; LOOK_STATISTICS] }; 2];
    columns[0][LookStatistic::Sea as usize] = Some(LookColumn {
        floor: 100,
        limit: 2_000,
        rows: vec![
            Some(LookRow {
                quantiles: [0, 0, 0, 100, 1_000, 2_000, 4_000],
                always: true,
            });
            12
        ],
    });
    let scales = LookScales {
        blocks: [[LookScale::PLAIN; LOOK_BLOCKS]; 2],
        parts: [LookScale::PLAIN; 2],
        sizes: [LookScale::PLAIN; 4],
    };
    let table = LookTable::new(LOOK_VERSION, columns, [scales; 2]).unwrap();
    let score = table.score(&LookMeasure::new(map));
    (table, score)
}

/// The measure of a finished map is of its settings' size and water and of each of its levels.
#[test]
fn a_finished_map_is_measured_whole() {
    let map = GeneratedMap {
        cells: crate::cells::Cells::new(36, 2),
        settings: crate::settings::Settings {
            size: MapSize::Small,
            water: Water::Islands,
            two_levels: true,
            ..crate::tests::settings()
        },
        ..crate::balance::tests::a_map(Some(7))
    };
    let measure = LookMeasure::new(&map);
    assert_eq!(
        (measure.size, measure.water),
        (MapSize::Small, Water::Islands)
    );
    let sea = measure
        .levels
        .iter()
        .map(|l| l[LookStatistic::Sea as usize]);
    assert!(sea.eq([Some(10_000), None]), "the surface's alone");
    let (_, score) = a_table(&map);
    // 6 000 past the last quantile, 780 a deviation, on 1.96 of them, by a limit of two.
    assert_eq!(score.score, 4_826);
}
