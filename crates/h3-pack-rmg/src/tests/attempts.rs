//! The objective generator's attempts over the packs' tables (E30 T4c, RMG-AIM-029): the first is the
//! run without gates, a refused one is made again for the same template, water and kind of sea, and
//! what is left when none passes.

use h3_rmg::{
    BalanceObjective, FinishedReport, GenerateError, GeneratedMap, Generator, MapSize, Objectives,
    Refusal, SITE_TEMPLATE, Settings,
};

use super::generate::{choices, lone, one_template, original, settings, with_town, zone_row};
use super::objective::{Tries, by_default, plain_dirt, traced, with};
use super::*;

/// `s` with so many attempts, a try each without a search.
fn attempts(attempts: u8, s: Settings) -> Settings {
    let objectives = Objectives {
        attempts,
        work: 0,
        ..by_default(s).0
    };
    with(objectives, s)
}

/// The map as another number of attempts would leave it.
fn asked(map: GeneratedMap, settings: Settings) -> GeneratedMap {
    GeneratedMap { settings, ..map }
}

// covers: RMG-AIM-029
/// A map every gate passes is the one a run of a single attempt makes, draw by draw.
#[test]
fn the_first_attempt_is_the_run_without_others() {
    let packs = original("base:faithful");
    let base = settings(&choices(MapSize::Small, 2, 0));
    for seed in 0..3 {
        let run = |n| traced(packs, &attempts(n, base), seed, None);
        let ((one, alone), (map, trace)) = (run(1), run(4));
        let map = map.unwrap();
        let finished = map.finished.as_ref().unwrap();
        let first = FinishedReport {
            balance: finished.balance.clone(),
            ..FinishedReport::default()
        };
        assert!(finished.balance.is_some());
        assert_eq!(finished, &first);
        assert!(trace.earlier.is_empty());
        assert_eq!(trace.draws, alone.draws);
        assert_eq!(asked(one.unwrap(), map.settings), map);
    }
}

/// Two start zones of `sizes`, a town on the second if `town`.
fn two_starts(sizes: [i32; 2], town: bool) -> (Ruleset, RmgRuleset) {
    let second = zone_row(2, "human_start", sizes[1], 2, "111111111", "10000001");
    let rmg = one_template(&[
        with_town(zone_row(
            1,
            "human_start",
            sizes[0],
            1,
            "111111111",
            "00000001",
        )),
        if town { with_town(second) } else { second },
    ]);
    lone("lone:on", &rmg)
}

/// The draws of `trace` after the frame's, each attempt's own.
fn parts(trace: &Tries) -> Vec<&[(u32, u32)]> {
    let all = trace.earlier.iter().chain([trace]);
    let from: Vec<usize> = all.map(|a| a.from).collect();
    let to = from[1..].iter().copied().chain([trace.draws.len()]);
    (from.iter().zip(to))
        .map(|(&from, to)| &trace.draws[from..to])
        .collect()
}

// covers: RMG-AIM-029
/// A start zone without a town leaves its player without a start on every map: an error of its own
/// once the attempts are spent. Each attempt is another map, none depends on how many follow, the
/// template is drawn once and every one is meant to have the same sea.
#[test]
fn a_player_without_a_start_on_every_map_is_an_error() {
    let packs = two_starts([10; 2], false);
    let base = settings(&choices(MapSize::Small, 2, 0));
    let mut seas = std::collections::BTreeSet::new();
    for seed in 0..8 {
        let run = |n| {
            let (map, trace) = traced(&packs, &attempts(n, base), seed, None);
            assert_eq!(map, Err(GenerateError::NoStart { players: 1 }));
            assert_eq!(trace.earlier.len(), usize::from(n) - 1);
            trace
        };
        let (two, three) = (run(2), run(3));
        let (short, long) = (parts(&two), parts(&three));
        assert_eq!(short, long[..2]);
        assert!(long[0] != long[1] && long[1] != long[2]);
        let templates = three.draws.iter().filter(|d| d.0 == SITE_TEMPLATE);
        assert_eq!(templates.count(), 1);
        let sea = |k| three.attempt(k).kept.as_ref().unwrap().sea;
        assert!(sea(0) == sea(1) && sea(1) == sea(2));
        seas.insert(sea(0));
        for k in 0..3 {
            assert_eq!(three.attempt(k).after.last(), Some(&15));
        }
    }
    assert_eq!(seas.len(), 2);
}

// covers: RMG-AIM-029
/// A start zone its town finds room in on some maps alone: the first map with it is kept, the ones
/// before it are thrown away.
#[test]
fn a_map_without_a_players_town_is_made_again() {
    let packs = two_starts([30, 2], true);
    let base = settings(&choices(MapSize::Small, 2, 0));
    let mut again = 0;
    for seed in 0..12 {
        let s = attempts(8, base);
        let (map, trace) = traced(&packs, &s, seed, None);
        let Ok(map) = map else { continue };
        let report = map.finished.as_ref().unwrap();
        assert_eq!(usize::from(report.attempt), trace.earlier.len());
        assert_eq!((report.excess(), &report.refusals), (Some(0), &vec![]));
        for (k, thrown) in report.thrown.iter().enumerate() {
            assert_eq!(usize::from(thrown.number), k);
            assert_eq!(thrown.refusals, [Refusal::NoStart { players: 1 }]);
        }
        let towns = map.colours.main_towns;
        assert_eq!(towns.map(|t| t.is_some())[..3], [true, true, false]);
        again += usize::from(report.attempt > 0);
        // The same again.
        assert_eq!(traced(&packs, &s, seed, None).0.unwrap(), map);
    }
    assert!(again > 0);
}

// covers: RMG-AIM-029
/// A map above a bound of the balance is made again; with bounds no map keeps, every attempt is made
/// and the one least above them kept.
#[test]
fn the_fairest_attempt_is_kept_where_none_is_fair_enough() {
    let packs = original("base:faithful");
    let base = settings(&choices(MapSize::Small, 2, 0));
    let run = |n, bound| {
        let mut s = attempts(n, base);
        if let Generator::Objective(o) = &mut s.generator {
            o.fairness.bounds[BalanceObjective::Treasure as usize] = Some(bound);
        }
        traced(packs, &s, 3, None).0.unwrap()
    };
    let score = |map: &GeneratedMap| {
        let balance = map.finished.as_ref().unwrap().balance.as_ref().unwrap();
        balance.measure.get(BalanceObjective::Treasure)
    };
    let best = run(4, 0);
    let report = best.finished.as_ref().unwrap();
    assert_eq!((report.thrown.len(), report.refusals.len()), (3, 1));
    assert_eq!(report.excess(), Some(score(&best)));
    let least = report.thrown.iter().map(|t| t.refusals[0].excess());
    assert!(least.min().unwrap() >= Some(score(&best)));
    // The bound it keeps makes it the first that does.
    let same = run(4, u16::try_from(score(&best)).unwrap());
    assert_eq!(same.finished.as_ref().unwrap().refusals, []);
    assert_eq!(same.cells, best.cells);
}

// covers: RMG-AIM-029
/// An attempt a step refuses is one thrown away, with the step's error, and the first one's the
/// run's if none is left.
#[test]
fn a_refused_attempt_is_made_again() {
    let packs = plain_dirt();
    let base = settings(&choices(MapSize::Small, 1, 0));
    let (mut again, mut never) = (0, 0);
    for seed in 0..12 {
        let run = |n| traced(&packs, &attempts(n, base), seed, None).0;
        match (run(3), run(1)) {
            (Ok(map), one) => {
                let report = map.finished.unwrap();
                let first = report.thrown.first().map(|t| t.refusals.clone());
                let error = one.err().map(|e| vec![Refusal::Failed(e)]);
                assert_eq!(first, error);
                again += usize::from(report.attempt > 0);
            }
            (three, one) => {
                assert_eq!(three, one);
                never += 1;
            }
        }
    }
    assert!(again > 0 && never > 0, "{again} {never}");
}
