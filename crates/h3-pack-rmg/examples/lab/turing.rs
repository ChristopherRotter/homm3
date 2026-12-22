//! Reaction–diffusion as the obstacles' pattern (`E30-design.md` §5, the user's idea in the input
//! project): a Gray–Scott field per level, whose hills become obstacles, as many as step 13 left there.

use crate::model::Rng;

/// The field's numbers (`--rd name=value,…`); the defaults are the input's, seeded densely enough to
/// cover a map.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub feed: f64,
    pub kill: f64,
    /// The second substance's diffusion, the first's 1.
    pub spread: f64,
    pub steps: f64,
    /// The share of cells seeded.
    pub seeds: f64,
    /// The field's cells per map cell and side: more, and the pattern is finer.
    pub scale: f64,
    /// The obstacles as a share of those they stand for.
    pub amount: f64,
    /// The share of the pattern's cells next to its edge left to step 13's chance.
    pub soft: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            feed: 0.055,
            kill: 0.062,
            spread: 0.55,
            steps: 3000.0,
            seeds: 0.02,
            scale: 2.0,
            amount: 1.0,
            soft: 0.0,
        }
    }
}

impl Options {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "feed" => &mut self.feed,
            "kill" => &mut self.kill,
            "spread" => &mut self.spread,
            "steps" => &mut self.steps,
            "seeds" => &mut self.seeds,
            "scale" => &mut self.scale,
            "amount" => &mut self.amount,
            "soft" => &mut self.soft,
            _ => return None,
        } = value;
        Some(())
    }
}

/// The second substance's concentration per cell of a level of `side` × `side`, on a torus.
pub fn field(side: usize, o: &Options, rng: &mut Rng) -> Vec<f64> {
    let scale = (o.scale as usize).max(1);
    let n = side * scale;
    let (mut a, mut b) = (vec![1.0f32; n * n], vec![0.0f32; n * n]);
    for _ in 0..((n * n) as f64 * o.seeds / 9.0) as usize {
        let (x, y) = (rng.below(n), rng.below(n));
        for (dx, dy) in (0..3).flat_map(|v| (0..3).map(move |u| (u, v))) {
            b[(y + dy) % n * n + (x + dx) % n] = 1.0;
        }
    }
    let (feed, kill, spread) = (o.feed as f32, o.kill as f32, o.spread as f32);
    let (mut a2, mut b2) = (a.clone(), b.clone());
    for _ in 0..o.steps as usize {
        for y in 0..n {
            let (up, down, row) = ((y + n - 1) % n * n, (y + 1) % n * n, y * n);
            for x in 0..n {
                let (l, r) = (if x == 0 { n - 1 } else { x - 1 }, (x + 1) % n);
                let lap = |v: &[f32]| {
                    0.2 * (v[row + l] + v[row + r] + v[up + x] + v[down + x])
                        + 0.05 * (v[up + l] + v[up + r] + v[down + l] + v[down + r])
                        - v[row + x]
                };
                let (p, q) = (a[row + x], b[row + x]);
                let react = p * q * q;
                a2[row + x] = p + lap(&a) - react + feed * (1.0 - p);
                b2[row + x] = q + spread * lap(&b) + react - (kill + feed) * q;
            }
        }
        std::mem::swap(&mut a, &mut a2);
        std::mem::swap(&mut b, &mut b2);
    }
    let cell = |i: usize| {
        let (x, y) = (i % side * scale, i / side * scale);
        let part = (0..scale).flat_map(|v| (0..scale).map(move |u| (u, v)));
        let sum: f32 = part.map(|(u, v)| b[(y + v) * n + x + u]).sum();
        f64::from(sum) / (scale * scale) as f64
    };
    (0..side * side).map(cell).collect()
}
