//! What an attempt tries on its layout (E30 T6a, T6b, T6d; RMG-AIM-030, -031) over the packs' tables:
//! none depends on how many follow or on what a refused one left behind, and the template's promises
//! hold on what is kept.

use h3_rmg::{
    AIMS, FinishedReport, GenerateError, GeneratedMap, Generator, MapFormat, MapSize, Monster,
    NoTrace, Objectives, Prize, Settings, StepState, Trace, Travels, generate, guard_creatures,
};
use proptest::prelude::*;

use super::generate::{choices, original, settings};
use super::objective::{Tries, by_default, traced, with};
use super::*;

/// The guard monsters of `map`.
fn guards(map: &GeneratedMap) -> impl Iterator<Item = &Monster> {
    let placed = map.connected.monsters.iter().chain(&map.mined.monsters);
    placed.chain(&map.treasured.monsters)
}

/// Every guard is one the original gives a guard of its value (RMG-CON-021): the creature worth no more
/// than the value in its own middle number and no less in a hundred, as many of it as the value is
/// worth, a quarter more or less. RoE draws creature 117 too, whatever the value (RMG-QUIRK-10).
pub(super) fn guards_as_drawn(core: &Ruleset, map: &GeneratedMap) -> Result<(), TestCaseError> {
    let creatures = guard_creatures(core);
    for guard in guards(map) {
        let creature = map.objects.placed()[guard.object].subclass;
        let c = &creatures[creature as usize];
        let middle = c.ai_value * ((c.counts[0] + c.counts[1]) / 2);
        let fits = middle <= guard.value && guard.value <= 100 * c.ai_value;
        let unasked = map.settings.format == MapFormat::RoE && creature == 117;
        prop_assert!(fits || unasked, "{guard:?} {c:?}");
        let worth = (guard.value + c.ai_value / 2) / c.ai_value;
        prop_assert!((guard.count - worth).abs() <= worth / 4, "{guard:?} {c:?}");
    }
    Ok(())
}

/// `s` with so many redraws and recounts, one attempt and a try of its own without a search.
fn tried(redraws: u8, recounts: u16, s: Settings) -> Settings {
    let objectives = Objectives {
        attempts: 1,
        work: 0,
        redraws,
        recounts,
        ..by_default(s).0
    };
    with(objectives, s)
}

/// The report of a map a run kept.
fn finished(map: &GeneratedMap) -> &FinishedReport {
    map.finished.as_ref().unwrap()
}

/// The draws of the redraws of `trace`, each its own.
fn redraws(trace: &Tries) -> Vec<&[(u32, u32)]> {
    let from: Vec<usize> = trace.redraws.iter().map(|r| r.from).collect();
    let to = from.iter().skip(1).copied().chain([trace.draws.len()]);
    (from.iter().zip(to))
        .map(|(&from, to)| &trace.draws[from..to])
        .collect()
}

/// A trace that stops the run after step 5 of its first redraw.
#[derive(Default)]
struct StopsRedrawing(bool);

impl Trace for StopsRedrawing {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}

    fn redraw_begins(&mut self, number: u8) {
        assert_eq!(number, 1);
        self.0 = true;
    }

    fn stop_after(&self) -> Option<u8> {
        self.0.then_some(5)
    }
}

// covers: RMG-AIM-030
/// A trace that stops the run in a redraw ends it, though the first map was made.
#[test]
fn a_run_stopped_in_a_redraw_has_no_map() {
    let packs = original("base:faithful");
    let s = tried(2, 0, settings(&choices(MapSize::Small, 2, 0)));
    let stopped = generate(&packs.0, &packs.1, &s, 1, &mut StopsRedrawing::default());
    assert_eq!(stopped, Err(GenerateError::Stopped { step: 5 }));
}

// covers: RMG-AIM-030
/// Redraw k draws the same however many follow it, so the map kept of k is the one kept of more unless
/// a later one is fairer; the first is the run's without redraws, draw by draw. Each goes through steps
/// 4 to 15.
#[test]
fn a_redraw_does_not_depend_on_those_after_it() {
    let packs = original("base:faithful");
    let base = settings(&choices(MapSize::Small, 2, 0));
    let mut later = 0;
    for seed in 0..5 {
        let run = |n| {
            let s = tried(n, 0, base);
            let (map, trace) = traced(packs, &s, seed, None);
            let settings = tried(0, 0, base);
            (
                GeneratedMap {
                    settings,
                    ..map.unwrap()
                },
                trace,
            )
        };
        let runs = [0, 1, 2, 4].map(run);
        let [(alone, first), .., (map, trace)] = &runs;
        assert_eq!(trace.draws[..trace.redraws[0].from], first.draws);
        for redraw in &trace.redraws {
            assert_eq!(redraw.steps, (4..=15).collect::<Vec<_>>());
        }
        let (all, draws) = (finished(map), redraws(trace));
        assert_eq!((all.redraws.len(), draws.len()), (5, 4));
        assert!((1..4).all(|k| draws[k] != draws[0]));
        for (few, trace) in &runs {
            let report = finished(few);
            let made = report.redraws.len();
            assert_eq!(report.redraws, all.redraws[..made]);
            assert_eq!(redraws(trace), draws[..made - 1]);
            // The same map, where the same one is kept.
            if report.redraw == all.redraw {
                let same = GeneratedMap {
                    finished: map.finished.clone(),
                    ..few.clone()
                };
                assert_eq!(&same, map);
            }
        }
        // The fairest of all that no gate refuses, the first of equals.
        let best = (all.redraws.iter().enumerate())
            .filter(|(_, r)| r.refusals.is_empty())
            .min_by_key(|(k, r)| (r.balance, *k));
        assert_eq!(best.map(|(k, _)| k), Some(usize::from(all.redraw)));
        assert_eq!(finished(alone).redraw, 0);
        later += usize::from(all.redraw > 0);
    }
    assert!(later > 2, "{later}");
}

// covers: RMG-AIM-031
/// The recounts are made on the fairest redraw: the map without them, but some guards' counts. A smaller
/// number of them makes a map at least as unfair, and they keep the first's when none is fairer.
#[test]
fn recounts_change_the_guards_counts_alone() {
    let (core, part) = original("base:faithful");
    let base = settings(&choices(MapSize::Small, 2, 0));
    let mut kept = 0;
    for seed in 0..5 {
        let run = |recounts| {
            // The moves come after them, and another map gets others.
            let mut s = tried(1, recounts, base);
            if let h3_rmg::Generator::Objective(o) = &mut s.generator {
                o.moves = 0;
            }
            generate(core, part, &s, seed, &mut NoTrace).unwrap()
        };
        let maps = [0, 5, 20].map(run);
        let total = |map: &GeneratedMap| finished(map).balance.as_ref().unwrap().total;
        assert!(maps.iter().map(total).is_sorted_by(|a, b| a >= b));
        assert!(maps.iter().map(|m| finished(m).recounts).is_sorted());
        let (none, most) = (&maps[0], &maps[2]);
        let mut same = most.clone();
        let lists = |map: &mut GeneratedMap| {
            [
                std::mem::take(&mut map.connected.monsters),
                std::mem::take(&mut map.mined.monsters),
                std::mem::take(&mut map.treasured.monsters),
            ]
            .concat()
        };
        let mut plain = none.clone();
        let (now, was) = (lists(&mut same), lists(&mut plain));
        (same.finished, same.settings) = (plain.finished.clone(), plain.settings);
        assert_eq!(same, plain);
        assert_eq!(now.len(), was.len());
        for (now, was) in now.iter().zip(&was) {
            let count = was.count;
            assert_eq!(Monster { count, ..*now }, *was);
        }
        guards_as_drawn(core, most).unwrap();
        assert_eq!(finished(none).redraws, finished(most).redraws);
        kept += finished(most).recounts;
    }
    assert!(kept > 5, "{kept}");
}

/// What the template promised its zones, as `map` holds it: per zone its towns, its mines and what its
/// treasures are worth.
fn held(map: &GeneratedMap) -> Vec<(usize, usize, u32)> {
    let mut out = vec![(0, 0, 0); map.zones.len()];
    for town in &map.placed.towns {
        out[town.zone].0 += 1;
    }
    let objectives = by_default(map.settings).0;
    for site in Travels::new(map, &objectives.fairness.pace).sites {
        let zone = usize::from(map.cells.cells()[site.cell].zone_byte());
        match (site.prize, out.get_mut(zone)) {
            (Prize::Mine(_), Some(zone)) => zone.1 += 1,
            (Prize::Treasure(value), Some(zone)) => zone.2 += value,
            _ => {}
        }
    }
    out
}

// covers: RMG-AIM-030
// covers: RMG-AIM-031
/// A map that was tried for has in every zone the towns it has without, its mines but for one that found
/// no place, and treasure worth about the same: the fairest map is not one that leaves something out.
#[test]
fn what_the_template_promises_holds_on_the_map_that_is_kept() {
    let (core, part) = original("base:faithful");
    let base = settings(&choices(MapSize::Medium, 2, 0));
    let (mut mines, mut value) = ([0usize; 2], [0u32; 2]);
    for seed in 0..6 {
        let run = |redraws, recounts| {
            let s = tried(redraws, recounts, base);
            generate(core, part, &s, seed, &mut NoTrace).unwrap()
        };
        let maps = [run(0, 0), run(3, 10)];
        guards_as_drawn(core, &maps[1]).unwrap();
        let [plain, tried] = maps.map(|map| held(&map));
        assert_eq!(plain.len(), tried.len());
        for (plain, tried) in plain.iter().zip(&tried) {
            assert_eq!(plain.0, tried.0, "towns");
            assert!(plain.1.abs_diff(tried.1) <= 1, "mines");
        }
        for (k, map) in [plain, tried].iter().enumerate() {
            mines[k] += map.iter().map(|z| z.1).sum::<usize>();
            value[k] += map.iter().map(|z| z.2).sum::<u32>();
        }
    }
    assert!(mines[0] > 0);
    assert!(
        mines[0].abs_diff(mines[1]) <= 1 + mines[0] / 50,
        "{mines:?}"
    );
    assert!(value[0].abs_diff(value[1]) <= value[0] / 10, "{value:?}");
}

// covers: RMG-AIM-030
/// What a configuration bounds comes before the balance: under bounds on the layout, whose
/// connections every redraw makes anew, the map kept is closer to them and at times less fair. With as
/// much above them, or without any, it is never less fair.
#[test]
fn a_bound_of_the_layouts_comes_before_the_balance() {
    let (core, part) = original("base:faithful");
    let base = settings(&choices(MapSize::Small, 2, 0));
    let kept = |bounds, redraws, seed| {
        let mut s = tried(redraws, 0, base);
        if let Generator::Objective(o) = &mut s.generator {
            (o.bounds, o.look) = (bounds, None);
        }
        let map = generate(core, part, &s, seed, &mut NoTrace).unwrap();
        let report = finished(&map);
        let layout = map.report.as_ref().unwrap().excess();
        let balance = report.balance.as_ref().unwrap().total;
        ((report.excess().unwrap(), layout), balance)
    };
    let mut less_fair = 0;
    for seed in 0..12 {
        let [alone, tried] = [0, 4].map(|redraws| kept([Some(0); AIMS], redraws, seed));
        assert!(tried <= alone, "{seed}: {tried:?} {alone:?}");
        less_fair += usize::from(tried.1 > alone.1);
        let [alone, tried] = [0, 4].map(|redraws| kept([None; AIMS], redraws, seed));
        assert!(tried <= alone, "{seed}: {tried:?} {alone:?}");
        assert_eq!((tried.0.1, alone.0.1), (0, 0), "no bound, nothing above it");
    }
    assert!(less_fair > 0);
}
