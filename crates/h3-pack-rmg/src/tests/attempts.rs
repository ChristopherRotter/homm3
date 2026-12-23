//! The objective generator's attempts over the packs' tables (E30 T4c, RMG-AIM-029): the first is the
//! run without gates, a refused one is made again for the same template, water and kind of sea, and
//! what is left when none passes.

use h3_rmg::{
    BalanceObjective, FinishedReport, Fit, GenerateError, GeneratedMap, Generator, KeptTemplate,
    LookMeasure, MapFormat, MapSize, Objectives, Refusal, SITE_TEMPLATE, Settings, positions,
    unseated,
};

use super::generate::{
    choices, first_rand, lone, one_template, original, settings, with_town, zone_row,
};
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
            redraws: finished.redraws.clone(),
            ..FinishedReport::default()
        };
        assert!(finished.balance.is_some());
        assert_eq!(finished, &first);
        assert!(trace.earlier.is_empty());
        assert_eq!(trace.draws, alone.draws);
        assert_eq!(asked(one.unwrap(), map.settings), map);
    }
}

/// Two start zones of `sizes`, each asking for a town of its player's, the second's of the types `towns`.
fn two_starts(sizes: [i32; 2], towns: &str) -> (Ruleset, RmgRuleset) {
    let start = |id, towns, terrains| {
        let size = sizes[id as usize - 1];
        with_town(zone_row(id, "human_start", size, id, towns, terrains))
    };
    let rmg = one_template(&[
        start(1, "111111111", "00000001"),
        start(2, towns, "10000001"),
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
/// A start zone whose town is of no type leaves its player without a start on every map: an error of its
/// own once the attempts are spent. Each attempt is another map, none depends on how many follow, the
/// template is drawn once and every one is meant to have the same sea.
#[test]
fn a_player_without_a_start_on_every_map_is_an_error() {
    let packs = two_starts([10; 2], "000000000");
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
    // Dry maps, and seas each of its own size: the default preset gives a range.
    assert!(seas.contains(&Some(0)) && seas.len() > 2, "{seas:?}");
}

// covers: RMG-AIM-029
/// AB's 2SM2i(2) puts a third player on a position no zone has (RMG-QUIRK-24), so no attempt could
/// give it a start: asked for, the error comes at once. For two players every zone is there.
#[test]
fn a_player_no_zone_seats_is_an_error_before_any_attempt() {
    let packs = original("base:faithful");
    let mut templates = packs.1.templates().iter();
    let index = templates.position(|t| t.name == "2SM2i(2)").unwrap();
    let run = |players| {
        let mut s = attempts(4, settings(&choices(MapSize::Small, players, 0)));
        if let Generator::Objective(o) = &mut s.generator {
            o.template = Some(u16::try_from(index).unwrap());
        }
        traced(packs, &s, 0, None)
    };
    let (map, trace) = run(3);
    assert_eq!(map, Err(GenerateError::NoStart { players: 1 }));
    assert_eq!((trace.earlier.len(), &trace.after[..]), (0, &[0][..]));
    let (map, _) = run(2);
    assert_eq!(map.unwrap().finished.unwrap().attempt, 0);
}

// covers: RMG-AIM-029
/// Nor is it drawn for three or four players: the draw, still one, is among the other templates the
/// original keeps. With two it is among them all.
#[test]
fn a_template_that_cannot_seat_every_player_is_not_drawn() {
    let packs = original("base:faithful");
    let templates = packs.1.templates();
    for players in 2..=4 {
        let base = settings(&choices(MapSize::Small, players, 0));
        let fit = Fit::new(36, 1, base.water, players.into(), 0);
        let all = h3_rmg::kept_templates(templates, fit);
        let short = |index: &usize| templates[*index].name == "2SM2i(2)";
        let at = all.iter().position(short).unwrap();
        let mut seats = all.clone();
        if players > 2 {
            seats.retain(|index| !short(index));
            assert_eq!(seats.len(), all.len() - 1);
        }
        // A seed whose draw is the template in the original.
        let its = |seed: &u32| first_rand(*seed) as usize % all.len() == at;
        let seed = (0u32..).find(its).unwrap();
        let (map, trace) = traced(packs, &attempts(1, base), seed, None);
        let drawn = seats[first_rand(seed) as usize % seats.len()];
        assert_eq!(map.unwrap().template.index, drawn);
        assert_eq!(trace.draws[0], (SITE_TEMPLATE, first_rand(seed)));
        let draws = trace.draws.iter().filter(|d| d.0 == SITE_TEMPLATE);
        assert_eq!(draws.count(), 1);
    }
}

// covers: RMG-AIM-029
/// Without a template that seats everybody the custom generator has none, where the original makes a
/// map with a player who has no start.
#[test]
fn without_a_template_that_seats_every_player_there_is_none() {
    let start = |id, ownership| {
        let row = zone_row(id, "human_start", 10, ownership, "111111111", "00000001");
        with_town(row)
    };
    let packs = lone("lone:on", &one_template(&[start(1, 1), start(2, 0)]));
    let base = settings(&choices(MapSize::Small, 2, 0));
    let (map, _) = traced(&packs, &attempts(2, base), 0, None);
    assert_eq!(map, Err(GenerateError::NoTemplate));
    let map = h3_rmg::generate(&packs.0, &packs.1, &base, 0, &mut h3_rmg::NoTrace).unwrap();
    assert_eq!(map.positions[7], Some(1));
    let mut asked = attempts(2, base);
    if let Generator::Objective(o) = &mut asked.generator {
        o.template = Some(0);
    }
    let (map, _) = traced(&packs, &asked, 0, None);
    assert_eq!(map, Err(GenerateError::NoStart { players: 1 }));
}

// covers: RMG-AIM-029
/// A start zone its town finds room in on some maps alone: the first map with it is kept, the ones
/// before it are thrown away.
#[test]
fn a_map_without_a_players_town_is_made_again() {
    let packs = two_starts([30, 2], "111111111");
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

// covers: RMG-AIM-049
/// Under a limit no map of the custom generator's reaches, the one most like the original's is kept
/// of all the attempts, and the scores of the others are above its own; without a limit the map is the
/// first attempt's and no look is measured. A limit on a part without a table is refused before
/// anything is drawn.
#[test]
fn the_map_most_like_the_originals_is_kept() {
    let packs = original("base:faithful");
    let base = settings(&choices(MapSize::Small, 2, 0));
    let run = |packs, limit, n, seed| {
        let Generator::Objective(o) = attempts(n, base).generator else {
            panic!();
        };
        let s = with(Objectives { look: limit, ..o }, base);
        traced(packs, &s, seed, None).0.unwrap()
    };
    let mut later = 0;
    for seed in 0..4 {
        let map = run(packs, Some(0), 3, seed);
        let finished = map.finished.as_ref().unwrap();
        let score = finished.look.unwrap().score;
        assert_eq!(finished.excess(), Some(score));
        let table = packs.1.look().unwrap();
        assert_eq!(table.score(&LookMeasure::new(&map)).score, score);
        for thrown in &finished.thrown {
            let [Refusal::Look { limit: 0, look }] = thrown.refusals[..] else {
                panic!("{thrown:?}");
            };
            assert!((look.score, thrown.number) > (score, finished.attempt));
        }
        assert_eq!(
            finished.thrown.len(),
            if score > 0 {
                2
            } else {
                finished.attempt.into()
            }
        );
        later += usize::from(finished.attempt > 0);
        // Nothing to hold it to: the first attempt's map.
        let free = run(packs, None, 3, seed);
        assert_eq!(free.finished.as_ref().unwrap().look, None);
        assert_eq!(free.finished.as_ref().unwrap().attempt, 0);
        let first = run(packs, Some(10_000), 3, seed);
        assert_eq!(first.finished.as_ref().unwrap().attempt, 0);
        assert_eq!(first.cells, free.cells);
    }
    assert!(later > 0);
    let pairs = ORIGINAL_PACKS.map(|p| (p.core, p.rmg));
    let bare = compile_with_core(&pairs, "base:faithful").unwrap();
    assert!(bare.1.look().is_none() && bare.1.content_hash() == packs.1.content_hash());
    let objectives = Objectives {
        look: Some(10_000),
        ..by_default(base).0
    };
    let (map, trace) = traced(&bare, &with(objectives, base), 0, None);
    assert_eq!(map, Err(GenerateError::NoLook));
    assert!(trace.draws.is_empty());
}

// covers: RMG-AIM-029
/// "Dragons" gives its sixth player a start zone with neutral towns alone. The original names one of them
/// the player's main town; the custom generator makes no such map: the template is not drawn, and asked
/// for it is an error before any attempt. For five players it is a template like the others.
#[test]
fn a_player_with_neutral_towns_alone_has_no_start() {
    let packs = original("base:faithful");
    let index = 2;
    assert_eq!(packs.1.templates()[index].name, "Dragons");
    let run = |computers, template, seed| {
        let base = settings(&choices(MapSize::Large, 1, computers));
        let mut s = attempts(1, base);
        if let Generator::Objective(o) = &mut s.generator {
            o.template = template;
        }
        (base, traced(packs, &s, seed, None))
    };
    let asked = Some(u16::try_from(index).unwrap());
    let (base, (map, trace)) = run(5, asked, 0);
    assert_eq!(map.err(), Some(GenerateError::NoStart { players: 1 }));
    assert_eq!((trace.earlier.len(), &trace.after[..]), (0, &[0][..]));
    // The original goes on with it.
    let all = h3_rmg::kept_templates(packs.1.templates(), Fit::new(108, 1, base.water, 1, 5));
    let at = all.iter().position(|&k| k == index).unwrap();
    let its = |seed: &u32| first_rand(*seed) as usize % all.len() == at;
    let seed = (0u32..).find(its).unwrap();
    let map = h3_rmg::generate(&packs.0, &packs.1, &base, seed, &mut h3_rmg::NoTrace).unwrap();
    assert_eq!(map.template.index, index);
    assert_eq!(own_starts(&map), 5);
    let (_, (map, _)) = run(5, None, seed);
    let map = map.unwrap();
    assert_ne!(map.template.index, index);
    assert_eq!(own_starts(&map), 6);
    let (_, (map, _)) = run(4, asked, 0);
    assert_eq!(own_starts(&map.unwrap()), 5);
}

/// The players of `map` whose main town is their own.
fn own_starts(map: &GeneratedMap) -> usize {
    let own = |&colour: &usize| {
        let placed = &map.placed;
        let mut towns = placed.towns.iter().zip(&placed.road_targets);
        towns.any(|(t, &at)| t.owner == colour as i32 && map.colours.main_towns[colour] == Some(at))
    };
    (0..8).filter(own).count()
}

// covers: RMG-AIM-029
/// Every template of the packs with every count of players and computers it is kept for on a map of its
/// size: those that could not give each of them a town of its own. With RMG-QUIRK-24 fixed 2SM2i(2) is
/// not kept for more than two.
#[test]
fn the_templates_that_cannot_seat_every_player() {
    let packs = original("base:faithful");
    let dragons = [(1, 5), (2, 4)].map(|(p, c)| ("Dragons", p, c));
    let two = [(1, 2), (1, 3), (2, 1), (2, 2), (3, 0), (3, 1), (4, 0)];
    let two = two.map(|(p, c)| ("2SM2i(2)", p, c));
    let both = [&dragons[..], &two].concat();
    for (unowned_starts, all, expected) in [(true, 753, &both[..]), (false, 746, &dragons)] {
        let (mut kept, mut short) = (0, Vec::new());
        for (index, template) in packs.1.templates().iter().enumerate() {
            for (players, computers) in (1..=8).flat_map(|p| (0..=8 - p).map(move |c| (p, c))) {
                let fit = Fit {
                    size: template.sizes[0],
                    players: players as i32,
                    total: (players + computers) as i32,
                    unowned_starts,
                };
                if !fit.keeps(template) {
                    continue;
                }
                kept += 1;
                let zones = KeptTemplate::new(index, template, fit, MapFormat::SoD, true).zones;
                let seated = positions(&zones, &[false; 8], players, computers, unowned_starts)
                    .is_ok_and(|positions| unseated(&zones, &positions) == 0);
                if !seated {
                    short.push((template.name.as_str(), players, computers));
                }
            }
        }
        assert_eq!((kept, &short[..]), (all, expected));
    }
}
