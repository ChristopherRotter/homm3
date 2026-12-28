//! A second critic, that knows nothing of the statistics: patches of the map as drawn (what each cell
//! shows) under filters drawn at random, each filter's answers over the map kept as their mean and
//! their share above zero. What it tells apart and the score does not is a look the statistics miss.

use crate::canvas::{Canvas, Cover, Kind, ROCK, WATER};
use crate::cases::mix;

/// The patches' side, the filters per scale, the scales (cells, blocks of 2 and of 4 by 4).
const SIDE: usize = 5;
const FILTERS: usize = 48;
const SCALES: [usize; 3] = [1, 2, 4];
/// What a cell shows: sea, rock, open, wall, road, a guard, a treasure, another object; and, of a wall,
/// one of four groups of obstacle classes.
const CHANNELS: usize = 12;

fn shown(map: &Canvas) -> Vec<[f32; CHANNELS]> {
    let cover = map.cover();
    let mut out = vec![[0.0; CHANNELS]; map.land.len()];
    for (i, cell) in out.iter_mut().enumerate() {
        let k = match (map.land[i], cover[i]) {
            (WATER, _) => 0,
            (ROCK, _) => 1,
            (_, Cover::Wall) => 3,
            _ => 2,
        };
        cell[k] = 1.0;
        cell[4] = f32::from(u8::from(map.road[i] != 0));
    }
    let level = (map.side * map.side) as usize;
    for t in &map.things {
        for d in t.body.iter().chain(&t.entrance) {
            let [x, y] = [t.at[0] + d[0], t.at[1] + d[1]];
            if x < 0 || y < 0 || x >= map.side || y >= map.side {
                continue;
            }
            let i = t.z as usize * level + (y * map.side + x) as usize;
            let k = match t.kind {
                Kind::Obstacle => 8 + (mix(u64::from(t.class)) % 4) as usize,
                Kind::Monster => 5,
                Kind::Treasure => 6,
                _ => 7,
            };
            out[i][k] = 1.0;
        }
    }
    out
}

/// The map's answers to the filters, each level's its own; those of a level it has not 0.
pub fn answers(map: &Canvas) -> Vec<f64> {
    let cells = shown(map);
    let side = map.side as usize;
    let mut out = Vec::new();
    for z in 0..2 {
        for (s, scale) in SCALES.into_iter().enumerate() {
            if z >= map.levels as usize {
                out.extend([0.0; 2 * FILTERS]);
                continue;
            }
            // The level in blocks.
            let n = side / scale;
            let mut small = vec![[0.0_f32; CHANNELS]; n * n];
            for y in 0..n * scale {
                for x in 0..n * scale {
                    let of = &cells[(z * side + y) * side + x];
                    let to = &mut small[y / scale * n + x / scale];
                    for (a, b) in to.iter_mut().zip(of) {
                        *a += b / (scale * scale) as f32;
                    }
                }
            }
            for k in 0..FILTERS {
                out.extend(answer(&small, n, (s * FILTERS + k) as u64));
            }
        }
    }
    out
}

fn answer(cells: &[[f32; CHANNELS]], n: usize, filter: u64) -> [f64; 2] {
    let mut weights = [[0.0_f32; CHANNELS]; SIDE * SIDE];
    for (i, w) in weights.iter_mut().flatten().enumerate() {
        *w = (mix(filter << 16 | i as u64) % 2001) as f32 / 1000.0 - 1.0;
    }
    // Each channel's weights sum to nothing: a filter sees shape, not amount; every fourth both.
    if !filter.is_multiple_of(4) {
        for c in 0..CHANNELS {
            let mean = weights.iter().map(|w| w[c]).sum::<f32>() / weights.len() as f32;
            weights.iter_mut().for_each(|w| w[c] -= mean);
        }
    }
    let (mut sum, mut above, mut of) = (0.0, 0.0, 0.0);
    for y in 0..=n - SIDE {
        for x in 0..=n - SIDE {
            let mut v = 0.0;
            for (k, w) in weights.iter().enumerate() {
                let cell = &cells[(y + k / SIDE) * n + x + k % SIDE];
                v += w.iter().zip(cell).map(|(a, b)| a * b).sum::<f32>();
            }
            sum += f64::from(v.max(0.0));
            above += f64::from(u8::from(v > 1.0));
            of += 1.0;
        }
    }
    [sum / of, above / of]
}
