//! The variant `aimed`: `hybrid`'s search with the repair of increment 3 ([`crate::borders`]) in
//! mind. What the repair settles after step 2 (the sizes, the land of each level, the rock)
//! weighs little or is taken as it will be; what it cannot (which zones meet, on which level they
//! stand, how round they are) is what the search looks for.

use h3_rmg::Water;

use crate::input;
use crate::model::{Cell, Layout, Problem, expected};
use crate::refine::refine_by;

/// What the search tunes (`--tune a.name=value`).
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// The sizes' weights, a share of the cost's own.
    pub sized: f64,
    /// The risk's weight ([`Cell::risk`]).
    pub risk: f64,
    /// The part of level 0 that islands' land takes, and the most of the underground left rock.
    pub isles: f64,
    pub rock: f64,
    pub spread: f64,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            sized: 0.3,
            risk: 2.0,
            isles: 0.65,
            rock: 0.25,
            spread: 1.0,
        }
    }
}

impl Tuning {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "sized" => &mut self.sized,
            "risk" => &mut self.risk,
            "isles" => &mut self.isles,
            "rock" => &mut self.rock,
            "spread" => &mut self.spread,
            _ => return None,
        } = value;
        Some(())
    }
}

/// The levels' error and the cells of no zone once the repair has given level 1 its land.
fn levels(problem: &Problem, tuning: &Tuning, layout: &Layout, cells: &[Cell]) -> f64 {
    if problem.levels < 2 {
        return 0.0;
    }
    let area = problem.side * problem.side;
    let (mut land_0, mut asked) = (0.0, [0.0; 2]);
    for (k, cell) in cells.iter().enumerate() {
        asked[layout.level[k]] += problem.share[k];
        if layout.level[k] == 0 {
            land_0 += cell.area;
        }
    }
    if asked[0] == 0.0 || asked[1] == 0.0 {
        return 1.0;
    }
    land_0 = match problem.water {
        Water::None => area,
        Water::Islands => tuning.isles * area,
        _ => land_0,
    };
    let land_1 = (asked[1] * land_0 / asked[0]).clamp((1.0 - tuning.rock) * area, area);
    let per = [land_0 / asked[0], land_1 / asked[1]];
    1.0 - per[0].min(per[1]) / per[0].max(per[1]) + (1.0 - land_1 / area) / 2.0
}

pub fn lay_out(problem: &Problem, tuning: &Tuning, work: u64, seed: u64) -> Layout {
    let first = (work as f64 * problem.tuning.split) as u64;
    let from = input::connected(problem, first, seed);
    refine_by(
        problem,
        from,
        work - first,
        seed,
        |problem, layout, cells| {
            let e = expected(problem, layout, cells);
            4.0 * (e.miss + 0.5 * e.apart)
                + tuning.sized * (2.0 * e.size + e.worst)
                + tuning.spread * e.spread
                + levels(problem, tuning, layout, cells)
                + tuning.risk * e.risk
        },
    )
}
