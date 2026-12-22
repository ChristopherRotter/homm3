use alloc::string::ToString;
use alloc::vec;

use super::*;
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
    }
}

/// [`best`] of `attempts` runs that end as `ends`, and how many of them were made.
fn run(
    attempts: u8,
    ends: &[Result<GeneratedMap, GenerateError>],
) -> (Result<GeneratedMap, GenerateError>, usize) {
    let mut made = 0;
    let map = best(&objectives(attempts), &GATES, |number| {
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
    let (short, whole) = (a_map(false), a_map(true));
    let with = |report| GeneratedMap {
        finished: Some(report),
        ..whole.clone()
    };
    let all = [Ok(whole.clone()), Err(failed(PartitionFault::Outside))];
    assert_eq!(run(2, &all), (Ok(with(FinishedReport::default())), 1));
    let all = [
        Ok(short),
        Err(failed(PartitionFault::Limit)),
        Ok(whole.clone()),
        Ok(whole.clone()),
    ];
    let report = FinishedReport {
        attempt: 2,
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
    let short = a_map(false);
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
    let all = [Ok(short), Err(stop.clone()), Ok(a_map(true))];
    assert_eq!(run(3, &all), (Err(stop), 2));
    let none = GenerateError::Settings(SettingsError::Attempts(0));
    assert_eq!(run(0, &[]), (Err(none), 0));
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
