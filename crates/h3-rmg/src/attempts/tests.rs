use alloc::string::ToString;
use alloc::vec;

use super::*;
use crate::balance::tests::a_map;
use crate::cells::Cells;
use crate::objective::SEA_TARGETS;
use crate::objectives::AIMS;
use crate::partition::PartitionFault;
use crate::settings::{MapSize, Settings};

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
        look: None,
    }
}

/// [`best`] of `attempts` runs that end as `ends`, and how many of them were made.
fn run(
    attempts: u8,
    ends: &[Result<GeneratedMap, GenerateError>],
) -> (Result<GeneratedMap, GenerateError>, usize) {
    let mut made = 0;
    let objectives = objectives(attempts);
    let bar = Bar {
        objectives: &objectives,
        look: None,
    };
    let map = best(&bar, &GATES, |number| {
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
        look: None,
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

/// A gate for maps whose look their seed says, a limit of 1 000.
fn by_seed(map: &GeneratedMap, _: &Bar<'_>, report: &mut FinishedReport) {
    let look = LookScore {
        score: map.seed,
        farthest: [None; 3],
    };
    report.look = Some(look);
    if map.seed > 1_000 {
        report.refusals.push(Refusal::Look { limit: 1_000, look });
    }
}

// covers: RMG-AIM-029
/// Where every map is refused but could be kept, the one with the least excess is, the earlier of
/// equals, with what is held against it; the others are thrown away, in their order.
#[test]
fn the_least_bad_map_is_kept() {
    let (short, whole) = (a_map(false), a_map(true));
    let looks = |seed| GeneratedMap {
        seed,
        ..whole.clone()
    };
    let objectives = objectives(6);
    let bar = Bar {
        objectives: &objectives,
        look: None,
    };
    let error = failed(PartitionFault::Limit);
    let all = [
        Ok(looks(1_500)),
        Err(error.clone()),
        Ok(looks(1_200)),
        Ok(short.clone()),
        Ok(looks(1_200)),
        Ok(looks(1_300)),
    ];
    let map = best(&bar, &[start, by_seed], |k| all[usize::from(k)].clone()).unwrap();
    assert_eq!(map.seed, 1_200);
    let report = map.finished.unwrap();
    assert_eq!((report.attempt, report.excess()), (2, Some(200)));
    let score = |map: Option<LookScore>| map.map(|l| l.score);
    assert_eq!(score(report.look), Some(1_200));
    let far = |score| {
        let look = LookScore {
            score,
            farthest: [None; 3],
        };
        Refusal::Look { limit: 1_000, look }
    };
    assert_eq!(report.refusals, [far(1_200)]);
    let thrown = report.thrown.into_iter().map(|t| (t.number, t.refusals));
    let expected = [
        (0, vec![far(1_500)]),
        (1, vec![Refusal::Failed(error)]),
        (3, vec![Refusal::NoStart { players: 1 }]),
        (4, vec![far(1_200)]),
        (5, vec![far(1_300)]),
    ];
    assert!(thrown.eq(expected));
    assert_eq!(far(1_200).error(), None, "no error: it could be kept");
    // One that passes ends it, whatever was kept so far.
    let all = [Ok(looks(1_001)), Ok(looks(1_000)), Ok(looks(0))];
    let map = best(&bar, &[start, by_seed], |k| all[usize::from(k)].clone()).unwrap();
    assert_eq!(map.seed, 1_000);
    let report = map.finished.unwrap();
    assert_eq!((report.attempt, report.excess()), (1, Some(0)));
    assert_eq!(report.thrown.len(), 1);
}

// covers: RMG-AIM-049
/// The look's gate: a map all water before a table whose maps have little. Its score is in the report
/// whether it passes or not; at the limit it does. Without a limit, or a table, nothing is measured.
#[test]
fn a_map_unlike_the_originals_is_refused() {
    let map = GeneratedMap {
        cells: Cells::new(MapSize::Small.side(), 1),
        settings: Settings {
            size: MapSize::Small,
            ..crate::tests::settings()
        },
        ..a_map(true)
    };
    let (table, score) = crate::look::tests::a_table(&map);
    assert!(score.score > 0);
    let judged = |limit, table| {
        let objectives = Objectives {
            look: limit,
            ..objectives(1)
        };
        let mut report = FinishedReport::default();
        let bar = Bar {
            objectives: &objectives,
            look: table,
        };
        look(&map, &bar, &mut report);
        (report.look, report.refusals)
    };
    let least = score.score as u16;
    assert_eq!(judged(Some(least), Some(&table)), (Some(score), vec![]));
    let limit = least - 1;
    let refusal = Refusal::Look { limit, look: score };
    assert_eq!(refusal.excess(), Some(1));
    let refused = judged(Some(limit), Some(&table));
    assert_eq!(refused, (Some(score), vec![refusal]));
    assert_eq!(judged(None, Some(&table)), (None, vec![]));
    assert_eq!(judged(Some(0), None), (None, vec![]));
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
