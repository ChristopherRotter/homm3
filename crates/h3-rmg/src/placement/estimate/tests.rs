use super::*;
use crate::objective::LayoutObjective::{
    Apart, Levels, NoZone, Pieces, Sea, Shipyards, Size, Spread, Starts, Teleports, Unmade,
    WorstSize,
};
use crate::objective::SEA_TARGETS;

fn nothing() -> Objectives {
    Objectives {
        template: None,
        weights: [0; AIMS],
        bounds: [None; AIMS],
        sea_chance: [10_000; 2],
        sea_least: SEA_TARGETS,
        sea: SEA_TARGETS,
        gate_room: 0,
        work: 0,
        tries: 1,
        attempts: 1,
        redraws: 0,
        recounts: 0,
        passages_hold: false,
        moves: 0,
        fairness: crate::Fairness::default(),
        look: None,
    }
}

/// The objectives by their weights and bounds.
pub(crate) fn objectives(
    weights: &[(LayoutObjective, u16)],
    bounds: &[(LayoutObjective, u16)],
) -> Objectives {
    let mut out = nothing();
    for &(o, w) in weights {
        out.weights[o as usize] = w;
    }
    for &(o, b) in bounds {
        out.bounds[o as usize] = Some(b);
    }
    out
}

/// A layout with a different score of each kind, a third of its connections missed.
const LAYOUT: Estimate = Estimate {
    miss: Some(ONE / 4),
    gap: ONE / 8,
    apart: Some(ONE / 2),
    ungated: None,
    size: ONE * 3 / 8,
    worst: ONE,
    spread: ONE / 8,
    pieces: None,
    levels: Some(0),
    no_zone: ONE / 16,
    sea: Some(ONE * 3 / 4),
    starts: Some(ONE / 32),
    risk: ONE / 2,
};

/// The cost is the weighted mean of what has something to measure; a missed connection weighs
/// once, by the greatest of the three weights that may come of it, with half a side's gap on top;
/// the risk of an empty fill comes beside the weights.
#[test]
fn the_cost_is_the_weighted_mean() {
    let guide = ONE / 10;
    let cost = |weights: &[(LayoutObjective, u16)]| {
        let worth = Aims::new(&objectives(weights, &[])).worth(&LAYOUT);
        assert_eq!(worth.excess, 0);
        worth.cost - guide
    };
    assert_eq!(cost(&[]), 0);
    assert_eq!(cost(&[(Size, 7)]), ONE * 3 / 8);
    assert_eq!(cost(&[(Starts, 1)]), ONE / 32);
    assert_eq!(cost(&[(WorstSize, 1), (Levels, 1)]), ONE / 2);
    assert_eq!(
        cost(&[(LayoutObjective::Ungated, 5), (Spread, 1), (Pieces, 9)]),
        ONE / 8
    );
    assert_eq!(cost(&[(Size, 1), (Spread, 3)]), ONE * 3 / 16);
    assert_eq!(cost(&[(NoZone, 2), (Sea, 2)]), ONE * 13 / 32);
    for miss in [Teleports, Unmade, Shipyards] {
        assert_eq!(cost(&[(miss, 4)]), ONE * 5 / 16);
    }
    assert_eq!(
        cost(&[(Teleports, 1), (Unmade, 4), (Apart, 4)]),
        ONE * 13 / 32
    );
}

/// What lies above a bound comes first, with a weight or without, the least of the three bounds on
/// a missed connection; then the cost.
#[test]
fn a_bound_comes_before_the_cost() {
    let worth = |bounds: &[(LayoutObjective, u16)]| {
        Aims::new(&objectives(&[(Size, 1)], bounds)).worth(&LAYOUT)
    };
    let free = worth(&[]);
    assert_eq!(worth(&[(Size, 5_000), (Pieces, 0), (Levels, 0)]), free);
    let above = worth(&[(Size, 1_250), (Spread, 0)]);
    assert_eq!((above.excess, above.cost), (ONE * 3 / 8, free.cost));
    assert!(above > free && Worth::REFUSED > above);
    for bounds in [
        &[(Teleports, 1_250)][..],
        &[(Teleports, 5_000), (Unmade, 1_250)],
        &[(Shipyards, 1_250)],
    ] {
        // An eighth above it, and half the gap.
        assert_eq!(worth(bounds).excess, ONE * 3 / 16, "{bounds:?}");
    }
    assert_eq!(worth(&[(Shipyards, 2_500)]).excess, 0);

    assert_eq!(above.loss(&free), ONE * 3);
    assert_eq!(free.loss(&above), -ONE * 3);
    assert_eq!(Worth::REFUSED.loss(&free), i64::MAX);
    assert_eq!(Worth::REFUSED.loss(&Worth::REFUSED), 0);
    assert!(free.loss(&Worth::REFUSED) < 0);
}

#[test]
fn an_objective_is_asked_for_by_weight_or_bound() {
    let aims = Aims::new(&objectives(&[(Size, 1)], &[(Pieces, 100)]));
    let asked = LayoutObjective::ALL.into_iter().filter(|&o| aims.ask(o));
    assert!(asked.eq([Size, Pieces]));
}

/// What the levels' land for one of demand comes to stays in 63 bits at the greatest.
#[test]
fn a_ratio_drops_the_lowest_bits() {
    assert_eq!(ratio(1, 2), ONE / 2);
    assert_eq!(ratio(1 << 60, 1 << 61), ONE / 2);
    assert_eq!(ratio(i64::MAX, i64::MAX), ONE);
    assert_eq!(ratio(0, 5), 0);
    assert_eq!([error(0, 0), error(0, 3), error(6, 3)], [0, ONE, ONE / 2]);
}

// covers: RMG-AIM-012
/// The sea against its target, or, meant dry, its part of a fifth of the level.
#[test]
fn the_seas_error_is_the_measures() {
    assert_eq!(sea(ONE / 4, 5_000), ONE / 2);
    assert_eq!(sea(ONE, 5_000), ONE / 2);
    assert_eq!(sea(0, 1), ONE);
    let dry = [0, ONE / 20, ONE / 5 - 1, ONE / 5 + 1, ONE].map(|water| sea(water, 0));
    assert_eq!((dry[0], dry[3], dry[4]), (0, ONE, ONE));
    assert!((dry[1] - ONE / 4).abs() < 10 && ONE - 10 < dry[2] && dry[2] < ONE);
}
