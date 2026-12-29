//! Obstacles lifted and grown at random and taken back: the map, its objects and what the scores
//! read of it are what they were.

use alloc::vec::Vec;

use super::super::Around;
use super::*;
use crate::balance::tests::World;
use crate::balance::tests::floods::{Numbers, world};
use crate::balance::tests::lines;
use crate::cells::FREE;
use crate::part::Obstacle;

/// A row for each of the obstacles in [`lines`], liked on every land, more beside others.
pub(crate) fn rows() -> Vec<Obstacle> {
    let row = |subtype| Obstacle {
        object_type: 155,
        subtype,
        terrain: 0,
        modifiers: [10; 9],
        adjacent: (0..4).map(|k| 3 * k).collect(),
        overlap: (0..4).map(|k| 5 * k).collect(),
    };
    (0..4).map(row).collect()
}

/// Some of the free cells of `world` no object stands on, in their order.
fn some(cells: &Cells, rng: &mut Numbers, most: usize) -> Vec<usize> {
    let free = |&i: &usize| !cells.shut(i) && cells.objects_of(i).is_empty();
    let free: Vec<usize> = (0..cells.cells().len()).filter(free).collect();
    let (middle, few) = (rng.below(free.len().max(1)), rng.below(most));
    free.into_iter().skip(middle).take(few).collect()
}

/// Keeps every cell of `cells` free that no object closes.
fn keep(cells: &mut Cells) {
    for i in 0..cells.cells().len() {
        if cells.objects_of(i).is_empty() {
            let cell = &mut cells.cells_mut()[i];
            cell.tile_data = (cell.tile_data & !OBSTACLES) | KEPT | FREE;
        }
    }
}

// covers: RMG-AIM-061
/// Whatever was lifted and grown is taken back whole, and what the scores read keeps up with the
/// map; at the end the objects are those a map without the lifted ones would list.
#[test]
fn every_change_is_taken_back() {
    let (mut rng, lines, rows) = (Numbers(5), lines(), rows());
    let input = ObstacleInput {
        templates: &lines,
        rows: &rows,
        cosmetic: false,
    };
    let (mut grown, mut lifted, mut spread) = (0, 0, 0);
    for _ in 0..60 {
        let World {
            mut cells,
            mut objects,
            ..
        } = world(&mut rng);
        keep(&mut cells);
        let first = objects.placed().len();
        let mut refill = Refill::new(&input, &mut cells, &mut objects);
        for round in 0..20 {
            let before = (
                refill.cells().clone(),
                refill.objects().clone(),
                refill.gone.clone(),
            );
            refill.mark();
            for _ in 0..rng.below(4) {
                let there: Vec<usize> = (first..refill.objects().placed().len())
                    .filter(|object| !refill.gone.contains(object))
                    .collect();
                if !there.is_empty() {
                    let object = there[rng.below(there.len())];
                    let bared = refill.lift(object);
                    // One may lie over another.
                    let cells = refill.cells();
                    let open = |i: &usize| cells.objects_of(*i).is_empty();
                    let mut under = refill.under(object, true);
                    under.retain(open);
                    assert_eq!(bared, under);
                    assert!(bared.iter().all(|&i| !cells.shut(i)));
                    lifted += 1;
                }
                let [from, loose] = [6, 12].map(|most| some(refill.cells(), &mut rng, most));
                let open: Vec<bool> = (0..refill.cells().cells().len())
                    .map(|i| !refill.cells().shut(i))
                    .collect();
                let count = refill.objects().placed().len();
                refill.grow(&from, &loose, rng.below(1 << 31) as u32);
                grown += refill.objects().placed().len() - count;
                for (i, open) in open.into_iter().enumerate() {
                    let shut = refill.cells().shut(i);
                    if from.contains(&i) {
                        // One of a single cell always fits.
                        assert!(shut);
                    } else {
                        assert!(shut != open || loose.contains(&i));
                        spread += u32::from(shut == open);
                    }
                }
            }
            let around = Around::new(refill.cells());
            assert!(refill.fill.around.lines == around.lines);
            if round % 3 != 0 {
                refill.undo();
                assert!(refill.cells() == &before.0);
                assert!((refill.objects(), &refill.gone) == (&before.1, &before.2));
                let around = Around::new(refill.cells());
                assert!(refill.fill.around.lines == around.lines);
            }
        }
        let gone = refill.gone.clone();
        let mut placed = refill.objects().placed().to_vec();
        for &object in gone.iter().rev() {
            placed.remove(object);
        }
        let there: Vec<_> = lists(refill.cells(), refill.objects());
        refill.finish();
        assert_eq!(objects.placed(), placed);
        assert_eq!(lists(&cells, &objects), there);
        // What stands elsewhere has no place on a cell's list.
        assert_eq!(cells.unlist(0, placed.len() as u32), None);
        for class in [155, 54] {
            let count = placed.iter().filter(|o| o.class == class).count();
            assert_eq!(objects.count_by_type()[class as usize], count as i32);
        }
        let used = objects.prototypes().iter().map(|p| p.used).sum::<i32>();
        // Those the world put there count no use.
        assert_eq!(used as usize, placed.len() - first);
    }
    assert!(
        grown > 1_000 && lifted > 500 && spread > 50,
        "{grown} {lifted} {spread}"
    );
}

/// Per cell what stands on it, by class and place.
fn lists(cells: &Cells, objects: &Objects) -> Vec<Vec<(u32, [i32; 3])>> {
    let on = |i: usize| {
        let on = cells.objects_of(i).iter();
        on.map(|&o| objects.placed()[o as usize])
            .map(|o| (o.class, o.position))
            .collect()
    };
    (0..cells.cells().len()).map(on).collect()
}
