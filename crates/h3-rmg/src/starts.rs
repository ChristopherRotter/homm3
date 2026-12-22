//! Equal starts (RMG-AIM-013): which zones the players start in, and how far apart the best and the
//! worst of them are served by a map. One definition for the map after step 6
//! ([`crate::LayoutMeasure`]) and for the search's word on a layout.

use alloc::vec::Vec;

use crate::part::{Zone, ZoneKind};
use crate::settings::COLOURS;
use crate::template::KeptConnection;

/// The parts of a cell a zone's middle is told in.
const FINE: u64 = 256;

/// A zone a player starts in.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Start {
    zone: usize,
    /// Its demand for land (RMG-AIM-006), at least 1.
    demand: u128,
    /// The other zones it is connected with, each once.
    beside: Vec<usize>,
}

/// The zones the players start in: the start zones whose position has a colour (RMG-TPL-008), at
/// most a zone's number of them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Starts(Vec<Start>);

/// A zone's land on a map.
#[derive(Debug, Clone, Copy, Default)]
pub struct Plot {
    /// Its area, in any unit all zones share, under 2^40.
    pub area: u64,
    /// Its middle, in 1/256 of a cell; none without land.
    pub middle: Option<[i32; 2]>,
}

impl Plot {
    /// The land of `cells` cells whose x and y sum to `sum`, of the area `area`.
    pub fn new(area: u64, cells: u64, sum: [u64; 2]) -> Self {
        let mean = |v: u64| (v * FINE).checked_div(cells).map(|v| v as i32);
        Self {
            area,
            middle: mean(sum[0]).zip(mean(sum[1])).map(<[i32; 2]>::from),
        }
    }
}

impl Starts {
    /// The players' of `zones`, whose `positions` have these colours.
    pub fn new(
        zones: &[Zone],
        connections: &[KeptConnection],
        positions: &[Option<u8>; COLOURS],
    ) -> Self {
        let has_player = |z: &Zone| {
            matches!(z.kind, ZoneKind::HumanStart | ZoneKind::ComputerStart)
                && usize::try_from(z.ownership.wrapping_sub(1))
                    .is_ok_and(|p| positions.get(p).is_some_and(Option::is_some))
        };
        let all = zones.iter().enumerate().filter(|(_, z)| has_player(z));
        Self(
            all.map(|(zone, z)| {
                let mut beside: Vec<usize> = (connections.iter())
                    .filter_map(|c| match c.zones {
                        [a, b] if a == b => None,
                        [a, b] if a == zone => Some(b),
                        [a, b] if b == zone => Some(a),
                        _ => None,
                    })
                    .collect();
                beside.sort_unstable();
                beside.dedup();
                Start {
                    zone,
                    demand: u128::from(z.base_size.max(1).unsigned_abs()).pow(2),
                    beside,
                }
            })
            .collect(),
        )
    }

    /// What is unequal of the starts, each a share of `whole`, half up: 1 − the least / the greatest
    /// of the players' zones' land for their demand; and of the ways, middle to middle, from them to
    /// the zones they are connected with, each zone's mean (across the levels as the plan shows it).
    /// None with nothing to compare: fewer than two players, or two zones that have such a way.
    // rule: RMG-AIM-013
    pub fn unequal(&self, whole: u32, land: impl Fn(usize) -> Plot) -> [Option<u32>; 2] {
        // Of areas under 2^40, demands from 1 to 2^62: up to 2^104.
        let served = (self.0.iter()).map(|s| (u128::from(land(s.zone).area) << 64) / s.demand);
        let ways = self.0.iter().filter_map(|s| {
            let from = land(s.zone).middle?;
            let (sum, count) = (s.beside.iter())
                .filter_map(|&k| land(k).middle)
                .fold((0, 0), |(sum, count), to| (sum + way(from, to), count + 1));
            u64::checked_div(sum << 8, count).map(u128::from)
        });
        [apart(whole, served), apart(whole, ways)]
    }
}

/// The way between two middles, straight, in 1/256 of their unit: on a map under 2^24.
fn way(a: [i32; 2], b: [i32; 2]) -> u64 {
    let [dx, dy] = [0, 1].map(|k| u64::from(a[k].abs_diff(b[k])));
    ((dx * dx + dy * dy) << 16).isqrt()
}

/// 1 − the least / the greatest of `all`, of `whole`, half up; none of fewer than two, 0 of zeros.
fn apart(whole: u32, all: impl Iterator<Item = u128>) -> Option<u32> {
    let ends =
        |(least, most, count): (u128, u128, u32), v: u128| (least.min(v), most.max(v), count + 1);
    let (least, most, count) = all.fold((u128::MAX, 0, 0), ends);
    (count > 1).then(|| {
        ((most - least) * u128::from(whole) + most / 2)
            .checked_div(most)
            .map_or(0, |share| share as u32)
    })
}

#[cfg(test)]
mod tests;
