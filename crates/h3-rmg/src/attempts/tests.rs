use alloc::string::ToString;
use alloc::vec;

use super::*;
use crate::balance::Fairness;
use crate::balance::tests::a_map;
use crate::objective::SEA_TARGETS;
use crate::objectives::AIMS;
use crate::partition::PartitionFault;

fn objectives(attempts: u8) -> Objectives {
    Objectives {
        template: None,
        weights: [1; AIMS],
        bounds: [None; AIMS],
        sea_chance: 0,
        sea: SEA_TARGETS,
        gate_room: 0,
        work: 0,
        tries: 1,
        attempts,
        fairness: Fairness::default(),
    }
}

/// [`best`] of `attempts` runs that end as `ends`, and how many of them were made.
fn run(
    attempts: u8,
    ends: &[Result<GeneratedMap, GenerateError>],
) -> (Result<GeneratedMap, GenerateError>, usize) {
    run_by(&objectives(attempts), ends)
}

fn run_by(
    objectives: &Objectives,
    ends: &[Result<GeneratedMap, GenerateError>],
) -> (Result<GeneratedMap, GenerateError>, usize) {
    let mut made = 0;
    let map = best(objectives, &GATES, |number| {
        assert_eq!(usize::from(number), made);
        made += 1;
        ends[usize::from(number)].clone()
    });
    (map, made)
}

fn failed(what: PartitionFault) -> GenerateError {
    GenerateError::Partition {
        level: 0,
        fault: what,
    }
}

// covers: RMG-AIM-029
/// The first map on which both players have a main town is taken and no other made; the ones before
/// it are in its report, each with what was against it.
#[test]
fn a_map_without_a_start_is_made_again() {
    let (short, whole) = (a_map(None), a_map(Some(7)));
    let with = |report| GeneratedMap {
        finished: Some(report),
        ..whole.clone()
    };
    // The balance is measured on the map kept.
    let measure = BalanceMeasure::new(&whole, &Fairness::default());
    let total = measure.total(&Fairness::default().weights);
    let balance = Some(BalanceReport { measure, total });
    let all = [Ok(whole.clone()), Err(failed(PartitionFault::Outside))];
    let report = FinishedReport {
        balance: balance.clone(),
        ..FinishedReport::default()
    };
    assert_eq!(run(2, &all), (Ok(with(report)), 1));
    let all = [
        Ok(short),
        Err(failed(PartitionFault::Limit)),
        Ok(whole.clone()),
        Ok(whole.clone()),
    ];
    let report = FinishedReport {
        attempt: 2,
        balance,
        refusals: vec![],
        thrown: vec![
            Thrown {
                number: 0,
                refusals: vec![Refusal::NoStart { players: 1 }],
            },
            Thrown {
                number: 1,
                refusals: vec![Refusal::Failed(failed(PartitionFault::Limit))],
            },
        ],
    };
    assert_eq!(report.excess(), Some(0));
    assert_eq!(run(4, &all), (Ok(with(report)), 3));
}

// covers: RMG-AIM-029
/// Where no attempt leaves a map to keep, the first one's error is the run's, a missing start one of
/// its own; a stop is no failed attempt and ends the run.
#[test]
fn without_a_map_to_keep_the_first_error_is_the_runs() {
    let short = a_map(None);
    let none = GenerateError::NoStart { players: 1 };
    assert_eq!(
        none.to_string(),
        "no start for 1 of the players on any map made"
    );
    let all = [
        Ok(short.clone()),
        Err(failed(PartitionFault::Limit)),
        Ok(short.clone()),
    ];
    assert_eq!(run(3, &all), (Err(none), 3));
    let all = [Err(failed(PartitionFault::Limit)), Ok(short.clone())];
    assert_eq!(run(2, &all), (Err(failed(PartitionFault::Limit)), 2));
    let stop = GenerateError::Stopped { step: 7 };
    let all = [Ok(short), Err(stop.clone()), Ok(a_map(Some(7)))];
    assert_eq!(run(3, &all), (Err(stop), 2));
    let none = GenerateError::Settings(SettingsError::Attempts(0));
    assert_eq!(run(0, &[]), (Err(none), 0));
}

// covers: RMG-AIM-029
/// A map above a bound of the balance is made again; if none is below, the one the least above is
/// kept, the first of equals, and its report names what it misses. A bound of 0 is no weight's.
#[test]
fn a_map_above_a_bound_is_made_again() {
    let mut o = objectives(4);
    o.fairness.weights = [0; 7];
    let close = BalanceObjective::Close as usize;
    // Two starts a few steps apart: too near, the nearer the more.
    let score = |x| {
        let measure = BalanceMeasure::new(&a_map(Some(x)), &o.fairness);
        measure.get(BalanceObjective::Close)
    };
    let [near, mid, far] = [3, 5, 7].map(score);
    assert!(near > mid && mid > far && far > 9_000, "{near} {mid} {far}");
    let maps = [3, 5, 5, 7].map(|x| Ok(a_map(Some(x))));
    let run = |bound: u32, attempts| {
        let mut o = o;
        o.attempts = attempts;
        o.fairness.bounds[close] = Some(u16::try_from(bound).unwrap());
        let (map, made) = run_by(&o, &maps);
        let report = map.unwrap().finished.unwrap();
        let thrown: Vec<u8> = report.thrown.iter().map(|t| t.number).collect();
        (report, thrown, made)
    };
    let unfair = |score, bound: u32| Refusal::Unfair {
        objective: BalanceObjective::Close,
        bound: u16::try_from(bound).unwrap(),
        score,
    };
    let (report, thrown, made) = run(far, 4);
    assert_eq!((report.attempt, thrown, made), (3, vec![0, 1, 2], 4));
    assert_eq!(report.excess(), Some(0));
    assert_eq!(report.thrown[0].refusals, [unfair(near, far)]);
    assert_eq!(report.balance.unwrap().total, 0);
    // The second and the third are as near; the first of them is kept.
    let (report, thrown, made) = run(far, 3);
    assert_eq!((report.attempt, thrown, made), (1, vec![0, 2], 3));
    assert_eq!(report.refusals, [unfair(mid, far)]);
    assert_eq!(report.excess(), Some(mid - far));
    assert_eq!(report.refusals[0].error(), None);
    // The bound itself is within.
    let (report, thrown, made) = run(mid, 4);
    assert_eq!((report.attempt, thrown, made), (1, vec![0], 2));
    // A map without a start is never the least bad.
    o.attempts = 2;
    o.fairness.bounds[close] = Some(0);
    let maps = [Ok(a_map(None)), Ok(a_map(Some(3)))];
    let report = run_by(&o, &maps).0.unwrap().finished.unwrap();
    assert_eq!(report.attempt, 1);
    assert_eq!(report.thrown[0].refusals, [Refusal::NoStart { players: 1 }]);
}

/// The first attempt's stream is the map's; a later one's is no other attempt's nor any seed's first.
#[test]
fn every_attempt_has_a_stream_of_its_own() {
    let first = |seed, number| luck(seed, number).next_u64();
    let own = Rng::for_stream(9, StreamId::MAP_LAYOUT).next_u64();
    assert_eq!(first(9, 0), own);
    let mut all: Vec<u64> = (0..MAX_ATTEMPTS)
        .flat_map(|k| [first(9, k), first(10, k)])
        .collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), 2 * usize::from(MAX_ATTEMPTS));
}
