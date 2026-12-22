//! What the searches draw by: the acceptance of a worse layout by a constant table of logarithms,
//! temperatures and steps that fall by a fixed ratio, and choices by weight (ADR-0032 point 6:
//! no transcendental at run time).

use h3_kernel::Rng;

/// The entries of [`LOSSES`].
const DRAWS: usize = 1 << 10;
/// A whole in [`LOSSES`].
const LOSS_BITS: u32 = 16;

/// What a draw k of [`DRAWS`] lets a layout be worse by, in temperatures: −ln((k + ½) / 1 024), of
/// 2^16. `loss ≤ t × entry` is the Metropolis rule, a uniform draw under exp(−loss / t).
static LOSSES: [u32; DRAWS] = {
    let mut out = [0; DRAWS];
    let mut k = 0;
    while k < DRAWS {
        // −ln((2k + 1) / 2^11) = (11 − log2(2k + 1)) × ln 2.
        let short = (11 << LOG_BITS) - log2(2 * k as u64 + 1);
        let of = LOG_BITS + 32 - LOSS_BITS;
        out[k] = ((short as u128 * LN_2 + (1 << (of - 1))) >> of) as u32;
        k += 1;
    }
    out
};
/// ln 2, of 2^32.
const LN_2: u128 = 2_977_044_472;
/// The bits [`log2`] gives behind the point.
const LOG_BITS: u32 = 32;

/// The logarithm of `v`, 1 to 2^31, of 2^[`LOG_BITS`]: digit by digit, each the carry of a square.
const fn log2(v: u64) -> u64 {
    let whole = v.ilog2();
    let (mut out, mut x) = (whole as u64, v << (62 - whole));
    let mut bit = 0;
    while bit < LOG_BITS {
        let square = ((x as u128 * x as u128) >> 62) as u64;
        let carry = square >> 63;
        out = out << 1 | carry;
        x = square >> carry;
        bit += 1;
    }
    out
}

/// The steps a [`Falling`] value takes from its first to its last.
pub const STEPS: u32 = 64;

/// A temperature or a step that falls in [`STEPS`] steps of one ratio while the work is done.
#[derive(Debug, Clone, Copy)]
pub struct Falling {
    first: i64,
    /// From one step to the next, of 2^32: the 63rd root of the last by the first.
    ratio: i64,
}

impl Falling {
    /// From `first`, under 2^31, by `ratio`.
    pub const fn new(first: i64, ratio: i64) -> Self {
        Self { first, ratio }
    }

    /// Its values.
    pub fn values(self) -> [i64; STEPS as usize] {
        // Kept to 2^-30, so that small ones do not stall.
        let mut now = self.first << 30;
        [(); STEPS as usize].map(|()| {
            let value = now >> 30;
            now = ((i128::from(now) * i128::from(self.ratio)) >> 32) as i64;
            value
        })
    }
}

/// How much of `work` is `done`, in [`STEPS`]: under it.
pub fn step(done: u64, work: u64) -> usize {
    let step = u128::from(done) * u128::from(STEPS) / u128::from(work.max(1));
    step.min(u128::from(STEPS) - 1) as usize
}

/// Whether a layout worse by `loss` is taken at `temperature` (both of one unit); a better one
/// always, without a draw.
pub fn accepts(rng: &mut Rng, loss: i64, temperature: i64) -> bool {
    loss <= 0 || {
        let entry = LOSSES[rng.below(DRAWS as u32) as usize];
        loss <= (temperature * i64::from(entry)) >> LOSS_BITS
    }
}

/// Whether something of `share` in 256 happens.
pub fn happens(rng: &mut Rng, share: u32) -> bool {
    rng.below(256) < share
}

/// A step of up to `most` either way, the short ones likelier: the sum of two uniform draws.
pub fn jump(rng: &mut Rng, most: i32) -> i32 {
    let most = most.unsigned_abs();
    (rng.below(most + 1) + rng.below(most + 1)).cast_signed() - most.cast_signed()
}

/// An index by its weight (none below 0, all together under 2^32); none when no weight is above 0.
pub fn weighted(rng: &mut Rng, weights: impl Iterator<Item = i64> + Clone) -> Option<usize> {
    let sum: i64 = weights.clone().sum();
    let mut left = i64::from(rng.below(sum as u32));
    weights.enumerate().find_map(|(k, w)| {
        left -= w;
        (left < 0).then_some(k)
    })
}

#[cfg(test)]
mod tests;
