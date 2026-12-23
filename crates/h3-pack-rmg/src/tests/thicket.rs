//! An objective map's obstacles over the packs' tables (E30 increment 5): the passages between two
//! zones hold (RMG-AIM-060), and the search over the finished map's obstacles makes it fairer
//! (RMG-AIM-061).

use h3_rmg::{
    GeneratedMap, LookMeasure, MapSize, NoTrace, Objectives, PlanMark, Settings, Water, Ways,
    generate,
};

use super::generate::{choices, original, settings};
use super::objective::{by_default, with};

/// The default preset's map of `s`, an attempt with a try and no search for its layout, as `change`
/// has it.
fn made(s: Settings, seed: u32, change: impl FnOnce(&mut Objectives)) -> GeneratedMap {
    let packs = original("base:faithful");
    let mut objectives = Objectives {
        attempts: 1,
        work: 0,
        ..by_default(s).0
    };
    change(&mut objectives);
    generate(&packs.0, &packs.1, &with(objectives, s), seed, &mut NoTrace).unwrap()
}

/// Small maps for two players: dry, with normal water and islands.
fn small() -> [Settings; 3] {
    let s = settings(&choices(MapSize::Small, 2, 0));
    [Water::None, Water::Normal, Water::Islands].map(|water| Settings { water, ..s })
}

/// The ways of `map` as its plan has them.
fn ways(map: &GeneratedMap) -> Ways {
    Ways::of(map, &map.thicket.as_ref().unwrap().marks, true)
}

// covers: RMG-AIM-060
/// On the packs' maps some guards between two zones are walked round where the obstacles are left
/// to chance; none is where the passages hold, and no place is cut off.
#[test]
fn no_guard_between_two_zones_is_walked_round() {
    let (mut round, mut planned, mut walled) = (0, 0, 0);
    for seed in 0..4 {
        for s in small() {
            let chance = ways(&made(s, seed, |o| (o.passages_hold, o.moves) = (false, 0)));
            let map = made(s, seed, |o| o.moves = 0);
            let held = ways(&map);
            assert_eq!([held.round, held.cut], [0; 2], "{seed} {:?}", s.water);
            assert!(held.planned >= chance.planned);
            round += chance.round;
            planned += held.planned;
            walled += map.thicket.unwrap().walled;
        }
    }
    assert!(
        round > 20 && planned > 1_000 && walled > 50,
        "{round} {planned} {walled}"
    );
    // The original's generator asks nothing of its obstacles.
    let packs = original("base:faithful");
    let map = generate(&packs.0, &packs.1, &small()[0], 0, &mut NoTrace);
    assert_eq!(map.unwrap().thicket, None);
}

// covers: RMG-AIM-060, RMG-AIM-061
/// The search makes the map without it fairer and changes nothing but obstacles the plan leaves to
/// chance: the ground, roads and rivers, what else is placed and who gets where past which guards
/// stay.
#[test]
fn the_search_makes_a_map_fairer_and_nothing_else() {
    let (mut taken, mut won) = (0, 0);
    for s in small() {
        for seed in 10..13 {
            let still = made(s, seed, |o| o.moves = 0);
            let mut map = made(s, seed, |_| ());
            let did = map.thicket.as_ref().unwrap().sought.unwrap();
            let total = |map: &GeneratedMap| {
                map.finished
                    .as_ref()
                    .unwrap()
                    .balance
                    .as_ref()
                    .unwrap()
                    .total
            };
            assert_eq!(did.before, total(&still));
            assert!(did.moves <= 300);
            assert_eq!(did.taken > 0, total(&map) < did.before);
            taken += did.taken;
            won += did.before - total(&map);
            let [round, cut] = [ways(&map).round, ways(&map).cut];
            assert_eq!([round, cut], [0; 2]);
            let marks = &still.thicket.as_ref().unwrap().marks;
            let cells = still.cells.cells().iter().zip(map.cells.cells());
            for ((was, is), mark) in cells.zip(marks) {
                assert_eq!((was.tile, was.zone), (is.tile, is.zone));
                if was.tile_data != is.tile_data {
                    let free = PlanMark::of(was).is_some() != PlanMark::of(is).is_some();
                    assert!(!free || *mark == Some(PlanMark::Loose));
                }
            }
            // All but the obstacles, their reports and the settings is the same.
            map.cells = still.cells.clone();
            map.objects = still.objects.clone();
            map.finished = still.finished.clone();
            map.thicket = still.thicket.clone();
            map.settings = still.settings;
            assert!(map == still);
        }
    }
    assert!(taken > 20 && won > 500, "{taken} {won}");
}

// covers: RMG-AIM-061
/// A search that takes the map past the look's limit is taken back whole.
#[test]
fn the_search_stays_within_the_looks_limit() {
    let table = original("base:faithful").1.look().unwrap();
    let look = |map: &GeneratedMap| table.score(&LookMeasure::new(map)).score;
    let (mut within, mut past) = (0, 0);
    for seed in 0..8 {
        let s = small()[seed as usize % 3];
        let limited = |moves, limit| made(s, seed, |o| (o.moves, o.look) = (moves, Some(limit)));
        let [still, moved] = [0, 300].map(|moves| limited(moves, 10_000));
        let limit = u16::try_from(look(&still)).unwrap();
        let mut map = limited(300, limit);
        assert_eq!(
            map.finished.as_ref().unwrap().look.unwrap().score,
            look(&map)
        );
        assert!(map.finished.as_ref().unwrap().refusals.is_empty());
        map.settings = moved.settings;
        if look(&moved) > look(&still) {
            map.settings = still.settings;
            assert!(map == still);
            past += 1;
        } else {
            assert!(map == moved);
            within += 1;
        }
    }
    assert!(within > 0 && past > 0, "{within} {past}");
}
