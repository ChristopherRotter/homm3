use alloc::collections::BTreeSet;
use alloc::string::ToString;
use alloc::vec;

use super::*;
use crate::balance::Fairness;
use crate::balance::tests::a_map;
use crate::cells::Cells;
use crate::objective::SEA_TARGETS;
use crate::objectives::AIMS;
use crate::partition::PartitionFault;
use crate::settings::{MapSize, Settings};

pub(crate) fn objectives(attempts: u8) -> Objectives {
    Objectives {
        template: None,
        weights: [1; AIMS],
        bounds: [None; AIMS],
        sea_chance: [0; 2],
        sea_least: SEA_TARGETS,
        sea: SEA_TARGETS,
        gate_room: 0,
        work: 0,
        tries: 1,
        attempts,
        redraws: 0,
        recounts: 0,
        passages_hold: false,
        moves: 0,
        fairness: Fairness::default(),
        look: None,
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
    let bar = Bar {
        gates: &GATES,
        ..bar(objectives)
    };
    let map = best(&bar, |number| {
        assert_eq!(usize::from(number), made);
        made += 1;
        ends[usize::from(number)].clone().map(|map| bar.judge(map))
    });
    (map, made)
}

pub(crate) fn failed(what: PartitionFault) -> GenerateError {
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
        ..FinishedReport::default()
    };
    assert_eq!(report.excess(), Some(0));
    assert_eq!(run(4, &all), (Ok(with(report)), 3));
}

// covers: RMG-AIM-029
/// A neutral town at a player's start is none of its own: the player has no start.
#[test]
fn a_neutral_town_is_no_players_start() {
    let mut map = a_map(Some(7));
    map.placed.towns[1].owner = -1;
    let none = GenerateError::NoStart { players: 1 };
    assert_eq!(run(1, &[Ok(map.clone())]), (Err(none), 1));
    // Nor is another player's.
    map.placed.towns[1].owner = 0;
    let none = GenerateError::NoStart { players: 1 };
    assert_eq!(run(1, &[Ok(map)]), (Err(none), 1));
}

// covers: RMG-AIM-029
/// Where no attempt leaves a map to keep, the first one's error is the run's, a missing start one of
/// its own; a stop is no failed attempt and ends the run.
#[test]
fn without_a_map_to_keep_the_first_error_is_the_runs() {
    let short = a_map(None);
    let none = GenerateError::NoStart { players: 1 };
    assert_eq!(none.to_string(), "no start for 1 of the players on any map");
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
    assert_eq!(report.refusals[0].clone().error(), None);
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

// covers: RMG-AIM-027, RMG-AIM-029
/// By a bound of 0 on `shut`, the default preset's one, a map on which two sides never meet is made
/// again, and kept only where every attempt is one.
#[test]
fn a_map_whose_sides_never_meet_is_made_again() {
    let mut o = objectives(2);
    o.fairness.bounds[BalanceObjective::Shut as usize] = Some(0);
    let mut walled = a_map(Some(7));
    for y in 0..8 {
        // Rock.
        walled.cells.get_mut(4, y, 0).unwrap().tile = 9;
    }
    let refused = [Refusal::Unfair {
        objective: BalanceObjective::Shut,
        bound: 0,
        score: 10_000,
    }];
    let report = |maps: [&GeneratedMap; 2]| {
        let maps = maps.map(|map| Ok(map.clone()));
        run_by(&o, &maps).0.unwrap().finished.unwrap()
    };
    let met = report([&walled, &a_map(Some(7))]);
    assert_eq!((met.attempt, met.refusals), (1, vec![]));
    assert_eq!(met.thrown[0].refusals, refused);
    let never = report([&walled, &walled]);
    assert_eq!((never.attempt, never.thrown.len()), (0, 1));
    assert_eq!(never.refusals, refused);
}

// covers: RMG-AIM-029
/// As many starts shut in on two maps running end the run, a step's error between them or not; the least
/// bad of those made is kept. Another number of them, or a map refused for something else, does not.
#[test]
fn as_many_starts_shut_in_twice_running_end_the_run() {
    let mut o = objectives(5);
    o.fairness.bounds[BalanceObjective::Shut as usize] = Some(0);
    let bar = bar(&o);
    let shut = |score| Refusal::Unfair {
        objective: BalanceObjective::Shut,
        bound: 0,
        score,
    };
    let close = |score| Refusal::Unfair {
        objective: BalanceObjective::Close,
        bound: 0,
        score,
    };
    let run = |ends: &[Option<Vec<Refusal>>]| {
        let mut made = 0;
        let map = best(&bar, |number| {
            made += 1;
            let refusals = ends[usize::from(number)].clone();
            let report = FinishedReport {
                refusals: refusals.ok_or_else(|| failed(PartitionFault::Limit))?,
                ..FinishedReport::default()
            };
            let map = a_map(Some(7));
            Ok(Judged { map, report })
        });
        (map.unwrap().finished.unwrap().attempt, made)
    };
    let [one, two] = [2_500, 5_000].map(|score| Some(vec![shut(score)]));
    let [near, both] = [vec![close(1)], vec![close(1), shut(2_500)]].map(Some);
    let fair = Some(vec![]);
    assert_eq!(run(&[one.clone(), one.clone()]), (0, 2));
    assert_eq!(run(&[both, one.clone()]), (1, 2));
    assert_eq!(run(&[one.clone(), None, one.clone()]), (0, 3));
    assert_eq!(run(&[two.clone(), one.clone(), one.clone()]), (1, 3));
    let other = [one.clone(), two, one.clone(), near.clone(), one];
    assert_eq!(run(&other), (3, 5));
    assert_eq!(run(&[near.clone(), near, fair]), (2, 3));
}

/// The start's gate, the balance's and that of the look a map's seed says ([`by_seed`]).
pub(crate) fn bar(objectives: &Objectives) -> Bar<'_> {
    Bar {
        objectives,
        look: None,
        gates: &[start, balance, by_seed],
    }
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
    let (short, whole) = (a_map(None), a_map(Some(7)));
    let looks = |seed| GeneratedMap {
        seed,
        ..whole.clone()
    };
    let objectives = objectives(6);
    let bar = bar(&objectives);
    let error = failed(PartitionFault::Limit);
    let all = [
        Ok(looks(1_500)),
        Err(error.clone()),
        Ok(looks(1_200)),
        Ok(short.clone()),
        Ok(looks(1_200)),
        Ok(looks(1_300)),
    ];
    let judged = |map| bar.judge(map);
    let map = best(&bar, |k| all[usize::from(k)].clone().map(judged)).unwrap();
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
    let judged = |map| bar.judge(map);
    let map = best(&bar, |k| all[usize::from(k)].clone().map(judged)).unwrap();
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
        ..a_map(Some(7))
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
            look: table,
            ..bar(&objectives)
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

/// The first attempt's stream is the map's; a later one's, a redraw's or a recount's is no other's nor any
/// seed's first.
#[test]
fn every_part_of_a_run_has_a_stream_of_its_own() {
    let own = Rng::for_stream(9, StreamId::MAP_LAYOUT).next_u64();
    assert_eq!(Part::default().luck(9).next_u64(), own);
    let mut all = BTreeSet::new();
    let mut parts = 0;
    for attempt in [0, 1, 2, MAX_ATTEMPTS - 1, u8::MAX] {
        for redraw in [0, 1, 2, u8::MAX] {
            for recount in [0, 1, 2, 256, u16::MAX] {
                let part = Part {
                    attempt,
                    redraw,
                    recount,
                };
                all.extend([9, 10].map(|seed| part.luck(seed).next_u64()));
                parts += 2;
            }
        }
    }
    assert_eq!(all.len(), parts);
}
