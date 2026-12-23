//! The choice among a layout's maps and the guards counted again, on hand-made maps; whole runs are
//! `h3-pack-rmg`'s tests.

use alloc::vec;

use super::*;
use crate::attempts::tests::{bar, failed, objectives};
use crate::balance::tests::{a_guarded_map, a_map};
use crate::balance::{BalanceObjective, Fairness};
use crate::objective::{LayoutMeasure, LayoutObjective};
use crate::objectives::MissedBound;
use crate::partition::PartitionFault;

/// [`fairest`] of `redraws` maps after the first that end as `ends`, the look judged by the seed.
fn run(
    redraws: u8,
    ends: &[Result<GeneratedMap, GenerateError>],
) -> (Result<Judged, GenerateError>, usize) {
    let objectives = Objectives {
        redraws,
        ..objectives(1)
    };
    let mut made = 0;
    let best = fairest(&bar(&objectives), |number| {
        assert_eq!(usize::from(number), made);
        made += 1;
        ends[usize::from(number)].clone()
    });
    (best, made)
}

/// The kept map's number, and of each its balance and whether it was refused.
fn kept(best: &Judged) -> (u8, Vec<(Option<u32>, bool)>) {
    let all = best.report.redraws.iter();
    let all = all.map(|r| (r.balance, !r.refusals.is_empty()));
    (best.report.redraw, all.collect())
}

// covers: RMG-AIM-030
/// All of a layout's maps are made and the fairest is kept, the earlier of equals. One a gate refuses
/// loses to any that passes, the least bad of the refused to none; one without a start to all.
#[test]
fn the_fairest_map_of_a_layout_is_kept() {
    // Two starts a few steps apart: too near, the nearer the more unfair.
    let map = |x, seed| {
        Ok(GeneratedMap {
            seed,
            ..a_map(Some(x))
        })
    };
    let total = |x| {
        let measure = BalanceMeasure::new(&a_map(Some(x)), &Fairness::default());
        measure.total(&Fairness::default().weights)
    };
    let [near, mid, far] = [3, 5, 7].map(total);
    assert!(near > mid && mid > far);
    let (one, made) = run(3, &[map(3, 0), map(7, 1), map(7, 2), map(5, 3)]);
    let one = one.unwrap();
    assert_eq!((one.map.seed, made), (1, 4));
    let all = [near, far, far, mid].map(|b| (Some(b), false)).to_vec();
    assert_eq!(kept(&one), (1, all));
    assert_eq!(one.report.balance.map(|b| b.total), Some(far));
    // Without redraws the first is taken and said to be the only one.
    let (one, made) = run(0, &[map(3, 0)]);
    assert_eq!(
        (kept(&one.unwrap()), made),
        ((0, vec![(Some(near), false)]), 1)
    );

    // A seed above 1 000 is refused for its look, by so much.
    let none = Ok(a_map(None));
    let (one, _) = run(
        3,
        &[map(7, 1_100), none.clone(), map(3, 1_000), map(7, 1_001)],
    );
    let all = vec![
        (Some(far), true),
        (None, true),
        (Some(near), false),
        (Some(far), true),
    ];
    assert_eq!(kept(&one.unwrap()), (2, all));
    // Nothing to keep but it is told: the attempt is thrown away for it.
    let (one, _) = run(1, &[none.clone(), none.clone(), none.clone(), none]);
    let one = one.unwrap();
    assert_eq!((one.report.redraw, one.report.excess()), (0, None));
}

// covers: RMG-AIM-030
/// A layout whose maps are all refused gets two redraws more, the second only if the first of them is
/// refused as well; one with a map that passes gets none, nor does a run without redraws.
#[test]
fn a_layout_whose_maps_are_all_refused_gets_more_of_them() {
    let refused = |seed| {
        Ok(GeneratedMap {
            seed,
            ..a_map(Some(7))
        })
    };
    let passes = || Ok(a_map(Some(3)));
    let outside = || Err(failed(PartitionFault::Outside));
    let all = [refused(1_100), outside(), refused(1_050), refused(1_060)];
    let (one, made) = run(1, &all);
    let one = one.unwrap();
    assert_eq!(made, 4);
    assert_eq!((one.report.redraw, one.report.excess()), (2, Some(50)));
    let (one, made) = run(1, &[refused(1_100), outside(), passes()]);
    assert_eq!((one.unwrap().report.redraw, made), (2, 3));
    let (one, made) = run(2, &[refused(1_100), passes(), refused(1_060)]);
    assert_eq!((one.unwrap().report.redraw, made), (1, 3));
    let (one, made) = run(0, &[refused(1_100)]);
    assert_eq!((one.unwrap().report.redraw, made), (0, 1));
    let most = |redraws| {
        let objectives = Objectives {
            redraws,
            ..objectives(1)
        };
        objectives.most_redraws()
    };
    assert_eq!([0, 1, 254].map(most), [0, 3, 255]);
}

// covers: RMG-AIM-030
/// A map whose connections put the layout above a bound of its own loses to one within it, however
/// much fairer it is.
#[test]
fn a_redraw_does_not_give_up_the_layouts_bounds() {
    let map = |x, score| {
        let missed = MissedBound {
            objective: LayoutObjective::Unmade,
            bound: 100,
            score,
        };
        let report = LayoutReport {
            missed: vec![missed],
            ..objectives(1).report(LayoutMeasure::default(), 0)
        };
        Ok(GeneratedMap {
            report: Some(report),
            ..a_map(Some(x))
        })
    };
    let (one, _) = run(3, &[map(3, 200), map(7, 300), map(5, 200), map(7, 201)]);
    assert_eq!(one.unwrap().report.redraw, 2);
}

// covers: RMG-AIM-030
/// A map a step refuses is one of a layout's maps too, and no reason to give up the others; the first
/// one's error is the attempt's if none is left. A stop is no map and ends the run.
#[test]
fn a_layout_is_given_up_when_no_map_of_it_is_left() {
    let (limit, outside) = (
        failed(PartitionFault::Limit),
        failed(PartitionFault::Outside),
    );
    let (one, made) = run(
        2,
        &[Err(limit.clone()), Err(outside.clone()), Ok(a_map(Some(3)))],
    );
    let one = one.unwrap();
    assert_eq!((one.report.redraw, made), (2, 3));
    let refusals = one.report.redraws.iter().map(|r| r.refusals.clone());
    let expected = [
        vec![Refusal::Failed(limit.clone())],
        vec![Refusal::Failed(outside.clone())],
        vec![],
    ];
    assert!(refusals.eq(expected));
    let (one, _) = run(1, &[Ok(a_map(Some(3))), Err(outside.clone())]);
    assert_eq!(one.unwrap().report.redraw, 0);
    let others = [(); 3].map(|()| Err(outside.clone()));
    let all: Vec<_> = [Err(limit.clone())].into_iter().chain(others).collect();
    let (none, made) = run(1, &all);
    assert_eq!((none, made), (Err(limit), 4));
    let stop = GenerateError::Stopped { step: 7 };
    let (none, made) = run(2, &[Err(stop.clone())]);
    assert_eq!((none, made), (Err(stop.clone()), 1));
    let (none, made) = run(2, &[Ok(a_map(Some(3))), Err(stop.clone())]);
    assert_eq!((none, made), (Err(stop), 2));
}

/// The stream of recount `number`, as a run has one for each.
fn stream(number: u16) -> CrtRand {
    CrtRand::new(u32::from(number) * 7_919)
}

/// `map` judged and counted again so many times.
fn recounted_map(map: &GeneratedMap, recounts: u16, bounds: Option<u16>) -> Judged {
    let mut objectives = Objectives {
        recounts,
        ..objectives(1)
    };
    objectives.fairness.bounds[BalanceObjective::Basics as usize] = bounds;
    let mut one = bar(&objectives).judge(map.clone());
    recount(&mut one, &objectives, stream);
    one
}

// covers: RMG-AIM-031
/// The guards' counts drawn again bring the starts' first wood nearer together, each recount from the
/// fairest so far: more of them go on where fewer stop. Every count is one the original gives a guard of
/// that value, nothing else moves, and the report is a fresh measure's.
#[test]
fn recounting_the_guards_makes_the_map_fairer() {
    let map = a_guarded_map(4_000);
    let first = recounted_map(&map, 0, None);
    assert_eq!((&first.map, first.report.recounts), (&map, 0));
    let mut last = first.report.balance.as_ref().unwrap().total;
    assert!(last > 0);
    let mut kept = 0;
    for recounts in 1..40 {
        let one = recounted_map(&map, recounts, None);
        let balance = one.report.balance.as_ref().unwrap();
        // The one more recount is kept if it is fairer, and is not there if not.
        let more = u16::from(balance.total < last);
        assert!(balance.total <= last);
        assert_eq!(one.report.recounts, kept + more);
        (last, kept) = (balance.total, one.report.recounts);
        let fresh = BalanceMeasure::new(&one.map, &Fairness::default());
        assert_eq!(balance.measure, fresh);
        for (now, was) in guards(&one.map).zip(guards(&map)) {
            let middle = (now.value + 50) / 100;
            assert!((now.count - middle).abs() <= middle / 4, "{now:?}");
            let same = Monster {
                count: was.count,
                ..*now
            };
            assert_eq!(same, *was);
        }
        let mut back = one.map.clone();
        let counts: Vec<i32> = guards(&map).map(|m| m.count).collect();
        count(&mut back, &counts);
        assert_eq!(back, map);
    }
    let first = first.report.balance.unwrap().total;
    assert!(kept >= 2 && last < first, "{kept} {last} {first}");
}

// covers: RMG-AIM-031
/// Counting again takes a map below a bound it was refused for, whose refusal goes then; the look's
/// stays, after what is left of the balance's. A map without a start is left alone, as is a guard
/// whose object is no creature.
#[test]
fn recounting_the_guards_meets_a_bound() {
    let mut map = a_guarded_map(4_000);
    map.seed = 1_100;
    let last = |one: &Judged| {
        let balance = one.report.balance.as_ref().unwrap();
        balance.measure.get(BalanceObjective::Basics)
    };
    let before = last(&recounted_map(&map, 0, Some(0)));
    let after = last(&recounted_map(&map, 40, Some(0)));
    assert!(0 < after && after < before, "{after} {before}");
    let kinds = |one: &Judged| {
        let refusals = one.report.refusals.iter();
        refusals.map(Refusal::excess).collect::<Vec<_>>()
    };
    let bound = u16::try_from(after).unwrap();
    let one = recounted_map(&map, 0, Some(bound));
    assert_eq!(kinds(&one), [Some(before - after), Some(100)]);
    let one = recounted_map(&map, 40, Some(bound));
    assert_eq!(kinds(&one), [Some(100)]);
    let one = recounted_map(&map, 40, Some(bound - 1));
    assert_eq!(kinds(&one), [Some(1), Some(100)]);

    let none = a_map(None);
    let one = recounted_map(&none, 40, None);
    assert_eq!((&one.map, one.report.recounts), (&none, 0));
    assert_eq!(one.report.balance, None);
    map.connected.monsters[0].object = usize::MAX;
    map.mined.monsters.clear();
    let one = recounted_map(&map, 40, None);
    let mut same = one.map.clone();
    same.connected.monsters[0].count = map.connected.monsters[0].count;
    assert_eq!(same, map);
}
