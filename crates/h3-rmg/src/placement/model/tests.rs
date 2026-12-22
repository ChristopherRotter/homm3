use alloc::vec::Vec;
use h3_kernel::Rng;

use super::super::cut::AREA_CELL;
use super::super::problem::{Layout, Problem};
use super::Model;
use crate::settings::Water;

pub fn problem(
    side: i32,
    levels: usize,
    water: Water,
    bases: &[i32],
    links: &[[u8; 2]],
) -> Problem {
    let demand: Vec<i64> = bases.iter().map(|&b| i64::from(b * b)).collect();
    let sum: i64 = demand.iter().sum();
    let area = i64::from(side * side * levels as i32) * 65536 * 113;
    Problem {
        cells: side,
        side: side * 256,
        levels,
        water,
        base: bases.to_vec(),
        radius: demand
            .iter()
            .map(|d| (d * area / (355 * sum)).isqrt() as i32)
            .collect(),
        demand,
        links: links.to_vec(),
        anywhere: bases.iter().map(|_| levels > 1).collect(),
    }
}

fn drawn(problem: &Problem, rng: &mut Rng) -> Layout {
    let n = problem.zones();
    let side = problem.side as u32;
    let mut l = Layout {
        at: (0..n)
            .map(|_| [rng.below(side) as i32, rng.below(side) as i32])
            .collect(),
        level: (0..n)
            .map(|_| rng.below(problem.levels as u32) as u8)
            .collect(),
        factor: 128 + rng.below(192) as i32,
    };
    l.clamp(problem);
    l
}

#[test]
fn a_walk_gives_what_a_fresh_model_does() {
    let mut rng = Rng::from_seed(7);
    for (side, n) in [(36, 4), (72, 12), (108, 24), (144, 40), (144, 127)] {
        for water in [Water::None, Water::Normal] {
            for levels in [1, 2] {
                let bases: Vec<i32> = (0..n).map(|_| 5 + rng.below(30) as i32).collect();
                let links: Vec<[u8; 2]> = (1..n)
                    .map(|k| [k as u8, rng.below(k as u32) as u8])
                    .collect();
                let problem = problem(side, levels, water, &bases, &links);
                let mut layout = drawn(&problem, &mut rng);
                let mut model = Model::new(&problem, &layout);
                for step in 0..60 {
                    let mut next = layout.clone();
                    match rng.below(4) {
                        0 => {
                            let k = rng.below(n as u32) as usize;
                            next.at[k] = drawn(&problem, &mut rng).at[k];
                        }
                        1 => {
                            let k = rng.below(n as u32) as usize;
                            next.level[k] = rng.below(levels as u32) as u8;
                        }
                        2 if step % 5 == 0 => next.factor = 128 + rng.below(192) as i32,
                        2 => {
                            let a = rng.below(n as u32) as usize;
                            let b = rng.below(n as u32) as usize;
                            next.at.swap(a, b);
                            next.level.swap(a, b);
                        }
                        _ => {
                            let k = rng.below(n as u32) as usize;
                            for v in &mut next.at[k] {
                                *v += rng.below(2048) as i32 - 1024;
                            }
                        }
                    }
                    next.clamp(&problem);
                    model.go(&next);
                    let fresh = Model::new(&problem, &next);
                    assert_eq!(
                        model.estimate(),
                        fresh.estimate(),
                        "{side} {n} {water:?} {levels} {step}"
                    );
                    assert_eq!(model.meetings(), fresh.meetings());
                    if water == Water::None {
                        let sum: i64 = model
                            .cells()
                            .iter()
                            .zip(&next.level)
                            .filter(|(_, l)| **l == 0)
                            .map(|(c, _)| c.shape.area)
                            .sum();
                        if next.level.contains(&0) {
                            assert_eq!(sum, i64::from(side * side) * AREA_CELL);
                        }
                    }
                    if rng.below(2) == 0 {
                        model.back();
                        assert_eq!(model.layout(), &layout);
                    } else {
                        layout = next;
                    }
                }
            }
        }
    }
}
