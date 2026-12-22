use alloc::vec;

use super::super::estimate::tests::objectives;
use super::super::model::tests::problem;
use super::super::{Drawn, Placement};
use super::*;
use crate::objective::LayoutObjective::{Levels, Size};

/// A probe that draws nothing and counts.
#[derive(Default)]
struct Counting(u64);

impl Probe for Counting {
    fn draw(&mut self, _layout: &[Placement]) -> Option<Drawn<'_>> {
        self.0 += 1;
        None
    }
}

/// The draws are half of the work at a map's price, all of them spent: one a start, half of the
/// rest in the first round, half of what is left in the second.
#[test]
fn half_of_the_work_is_drawn() {
    let aims = Aims::new(&objectives(&[(Size, 1)], &[]));
    for (levels, water, price) in [
        (1, Water::None, 3 * 1_296),
        (2, Water::Normal, 6 * 1_296),
        (2, Water::Islands, 7 * 1_296),
    ] {
        let p = problem(36, levels, water, &[10, 20], &[[0, 1]]);
        assert_eq!(super::price(&p), price);
        for draws in [0, 1, 3, 4, 5, 60] {
            let mut probe = Counting::default();
            let mut rng = Rng::from_seed(draws);
            let work = 2 * price * draws + 1;
            let layout = search(&p, &aims, work, &mut probe, &mut rng);
            assert_eq!((probe.0, layout.at.len()), (draws, 2));
        }
    }
}

/// Without a draw the model's word chooses: the levels' balance and the sizes, of four starts.
#[test]
fn the_model_chooses_without_a_draw() {
    let p = problem(36, 2, Water::None, &[10; 4], &[]);
    let aims = Aims::new(&objectives(&[(Levels, 1)], &[]));
    let start = |level: [u8; 4]| Layout {
        at: vec![
            [4_000, 4_000],
            [5_000, 5_000],
            [4_000, 5_000],
            [5_000, 4_000],
        ],
        level: level.to_vec(),
        factor: UNIT,
    };
    let pool: Vec<Candidate> = ([[0; 4], [0, 1, 0, 0], [0, 1, 1, 0], [1, 1, 0, 1]].into_iter())
        .map(|level| {
            let layout = start(level);
            let model = super::super::model::Model::new(&p, &layout);
            let worth = aims.worth(model.estimate());
            Candidate { layout, worth }
        })
        .collect();
    let mut probe = Counting::default();
    let judge = Judge::new(&p, &aims, &mut probe);
    let best = pool.iter().map(|c| c.worth).min();
    let mut sorted = pool.clone();
    best_first(&mut sorted);
    assert_eq!(Some(sorted[0].worth), best);
    let layout = chosen(pool, 0, judge, &p, &mut Rng::from_seed(1));
    assert_eq!(layout, sorted[0].layout);
    assert_eq!(probe.0, 0);
}

/// Candidates of one worth keep their order.
#[test]
fn equal_candidates_keep_their_order() {
    let candidate = |cost: i64, factor: i32| Candidate {
        layout: Layout {
            at: Vec::new(),
            level: Vec::new(),
            factor,
        },
        worth: Worth { excess: 0, cost },
    };
    let mut pool = vec![
        candidate(5, 0),
        candidate(3, 1),
        candidate(5, 2),
        candidate(3, 3),
    ];
    best_first(&mut pool);
    let order: Vec<i32> = pool.iter().map(|c| c.layout.factor).collect();
    assert_eq!(order, [1, 3, 0, 2]);
}
