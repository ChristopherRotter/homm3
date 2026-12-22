// The constants held against the floats they stand for; nothing of it is in the crate.
#![allow(clippy::disallowed_methods)]

use alloc::vec::Vec;

use super::*;

/// The table and the root of the ratios are what their formulas give.
#[test]
fn the_tables_are_the_logarithms() {
    for (k, &entry) in LOSSES.iter().enumerate() {
        let exact = -((k as f64 + 0.5) / 1024.0).ln() * 65_536.0;
        assert!(
            (f64::from(entry) - exact).abs() < 0.501,
            "{k} {entry} {exact}"
        );
    }
    assert_eq!(LN_2, (2.0_f64.ln() * 2.0_f64.powi(32)).round() as u128);
    assert_eq!(log2(8), 3 << 32);
}

/// A falling value goes from the first to the last by one ratio, in 64 steps; a small one does
/// not stall on whole numbers.
#[test]
fn a_value_falls_by_its_ratio() {
    let ratio = (0.01_f64.powf(1.0 / 63.0) * 2.0_f64.powi(32)).round() as i64;
    let values = Falling::new(1_000, ratio).values();
    assert_eq!((values[0], values[63]), (1_000, 10));
    for (k, v) in values.into_iter().enumerate() {
        let exact = 1_000.0 * 0.01_f64.powf(k as f64 / 63.0);
        assert!((v as f64 - exact).abs() < 1.01, "{k} {v} {exact}");
    }
    let done = [0, 1, 2, 64, 127, 128, u64::MAX].map(|done| step(done, 128));
    assert_eq!(done, [0, 0, 1, 32, 63, 63, 63]);
    assert_eq!(
        [step(0, 0), step(1, 0), step(u64::MAX, u64::MAX)],
        [0, 63, 63]
    );
}

/// A loss of a temperature is taken in e^-1 of the draws, a gain always.
#[test]
fn worse_layouts_are_taken_by_their_loss() {
    let mut rng = Rng::from_seed(5);
    let taken = |rng: &mut Rng, loss| (0..20_000).filter(|_| accepts(rng, loss, 100)).count();
    let share = |n: usize| n as f64 / 20_000.0;
    assert_eq!(taken(&mut rng, 0), 20_000);
    for loss in [50, 100, 200] {
        let exact = (-f64::from(loss) / 100.0).exp();
        let found = share(taken(&mut rng, i64::from(loss)));
        assert!((found - exact).abs() < 0.015, "{loss} {found} {exact}");
    }
    assert_eq!(taken(&mut rng, i64::MAX), 0);
    assert!(!accepts(&mut rng, 1, 0));
}

#[test]
fn draws_go_by_their_shares() {
    let mut rng = Rng::from_seed(9);
    let often = (0..10_000).filter(|_| happens(&mut rng, 64)).count();
    assert!((2_300..2_700).contains(&often));
    assert!(!happens(&mut rng, 0) && happens(&mut rng, 256));
    let jumps: Vec<i32> = (0..2_000).map(|_| jump(&mut rng, 10)).collect();
    assert_eq!(jumps.iter().min(), Some(&-10));
    assert_eq!(jumps.iter().max(), Some(&10));
    assert!(jumps.iter().filter(|j| j.abs() <= 5).count() > 1_300);
    assert_eq!(jump(&mut rng, 0), 0);

    let mut counts = [0; 4];
    for _ in 0..8_000 {
        counts[weighted(&mut rng, [1, 0, 2, 5].into_iter()).unwrap()] += 1;
    }
    assert_eq!(counts[1], 0);
    assert!((850..1_150).contains(&counts[0]) && (4_700..5_300).contains(&counts[3]));
    assert_eq!(weighted(&mut rng, [0, 0].into_iter()), None);
    assert_eq!(weighted(&mut rng, [].into_iter()), None);
}
