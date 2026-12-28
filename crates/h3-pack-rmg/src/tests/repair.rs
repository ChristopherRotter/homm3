//! The repair of the objective maps' borders on the original's rules (E30 T3a): what it does to the
//! maps the search's layouts get, at the usual targets and at the ends of what a configuration may
//! ask for.

use h3_rmg::{
    Cells, Generator, KeptTemplate, MapSize, Objectives, SEA_TARGETS, Settings, StepState, Trace,
    Water, ZoneGenerator, generate,
};

use super::generate::{choices, original, settings};
use super::objective::by_rules;

/// A run's maps of step 2, or of a step 3 with islands, before the repair and after it.
#[derive(Default)]
struct Repaired {
    before: Vec<Cells>,
    after: Vec<Drawn>,
}

struct Drawn {
    step: u8,
    cells: Cells,
    zones: Vec<ZoneGenerator>,
    template: KeptTemplate,
}

impl Trace for Repaired {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn before_repair(&mut self, _step: u8, cells: &Cells, _zones: &[ZoneGenerator]) {
        self.before.push(cells.clone());
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if self.after.len() < self.before.len() {
            self.after.push(Drawn {
                step,
                cells: state.cells.clone(),
                zones: state.zones.to_vec(),
                template: state.template.clone(),
            });
        }
    }

    fn stop_after(&self) -> Option<u8> {
        Some(6)
    }
}

/// One try of `size` with `water` and what `change` makes of the default preset, repaired.
fn repaired(
    profile: &str,
    (size, two_levels, water): (MapSize, bool, Water),
    seed: u32,
    change: impl Fn(&mut Objectives),
) -> Repaired {
    let packs = original(profile);
    let mut base = settings(&choices(size, 2, 0));
    (base.two_levels, base.water) = (two_levels, water);
    let (mut objectives, _) = by_rules(&packs.0, base);
    objectives.tries = 1;
    change(&mut objectives);
    let s = Settings {
        generator: Generator::Objective(objectives),
        ..base
    };
    let mut trace = Repaired::default();
    let map = generate(&packs.0, &packs.1, &s, seed, &mut trace);
    let stopped = h3_rmg::GenerateError::Stopped { step: 6 };
    assert_eq!(map, Err(stopped), "{size:?} {two_levels} {water:?} {seed}");
    assert_eq!(trace.before.len(), trace.after.len());
    trace
}

/// Per zone generator its land on level `z`, and at the end the level's cells that are no template
/// zone's land.
fn land(cells: &Cells, zones: &[ZoneGenerator], z: usize) -> Vec<u64> {
    let (side, _, _) = cells.size();
    let area = (side * side) as usize;
    let mut land = vec![0; zones.len() + 1];
    for c in &cells.cells()[z * area..(z + 1) * area] {
        let zone = usize::from(c.zone_byte());
        // 8: water, as a water zone's.
        let ours = c.is_land() && zones.get(zone).is_some_and(|g| g.terrain != 8);
        land[if ours { zone } else { zones.len() }] += 1;
    }
    land
}

/// The mean error of the zones' sizes on level `z` against their shares of its land by the squares of
/// their base sizes, in ten-thousandths; none without a zone.
fn off(cells: &Cells, drawn: &Drawn, z: usize) -> Option<u64> {
    let land = land(cells, &drawn.zones, z);
    let share = |g: &ZoneGenerator| {
        let base = drawn.template.zones.get(g.zone)?.base_size.max(1);
        (g.terrain != 8 && g.position[2] == z as i32).then_some((base * base) as u64)
    };
    let shares: Vec<Option<u64>> = drawn.zones.iter().map(share).collect();
    let (of, all): (u64, u64) = (
        shares.iter().flatten().sum(),
        land[..land.len() - 1].iter().sum(),
    );
    let errors = shares.iter().zip(&land).filter_map(|(share, &land)| {
        let target = (*share)? * all / of;
        Some(10_000 * land.abs_diff(target) / land.max(target).max(1))
    });
    let errors: Vec<u64> = errors.collect();
    (errors.iter().sum::<u64>()).checked_div(errors.len() as u64)
}

const WATERS: [Water; 3] = [Water::None, Water::Normal, Water::Islands];

// covers: RMG-ZON-015, RMG-ZON-016
/// Whatever the water, the levels and the profile, the zones come near their sizes, on level 0 of a
/// map with islands by their coasts.
#[test]
fn the_zones_of_an_objective_map_have_their_sizes() {
    let (mut before, mut after, mut n) = (0, 0, 0);
    for profile in ["base:faithful", "base:strict-fixed"] {
        for (two_levels, water) in [false, true]
            .into_iter()
            .flat_map(|l| WATERS.map(|w| (l, w)))
        {
            for seed in 0..3 {
                let kind = (MapSize::Medium, two_levels, water);
                let run = repaired(profile, kind, seed, |_| {});
                let steps: Vec<u8> = run.after.iter().map(|d| d.step).collect();
                assert_eq!(steps, &[2, 3][..1 + usize::from(water == Water::Islands)]);
                for (start, drawn) in run.before.iter().zip(&run.after) {
                    // Step 2 leaves the islands as they are; step 3 moves nothing below.
                    let levels = match (water, drawn.step) {
                        (Water::Islands, 2) => 1..1 + usize::from(two_levels),
                        (Water::Islands, _) => 0..1,
                        _ => 0..1 + usize::from(two_levels),
                    };
                    for z in levels {
                        let Some(now) = off(&drawn.cells, drawn, z) else {
                            continue;
                        };
                        before += off(start, drawn, z).unwrap();
                        after += now;
                        n += 1;
                    }
                }
            }
        }
    }
    assert!(n >= 48, "{n}");
    assert!(
        before / n > 800 && after / n < 250,
        "{} {}",
        before / n,
        after / n
    );
}

// covers: RMG-ZON-015, RMG-ZON-016
/// The sea is what its target asks: a map meant dry has next to none, and no target, not even all
/// sea, takes the zones more than half of their land or stops a run.
#[test]
fn the_sea_is_what_its_target_asks() {
    // The share of level 0 that is no zone's land, in ten-thousandths, before and after; every map with
    // normal water is meant to have the target asked for.
    let sea = |water, targets: [u16; 2], seed| {
        let kind = (MapSize::Medium, seed % 2 == 1, water);
        let run = repaired("base:faithful", kind, seed, |o| {
            (o.sea_chance, o.sea_least, o.sea) = ([10_000; 2], targets, targets);
        });
        let (start, drawn) = (run.before.last().unwrap(), run.after.last().unwrap());
        let share = |cells| {
            let land = land(cells, &drawn.zones, 0);
            10_000 * land[land.len() - 1] / land.iter().sum::<u64>()
        };
        [share(start), share(&drawn.cells)]
    };
    for seed in 0..4 {
        let [_, dry] = sea(Water::Normal, [0, 5_000], seed);
        assert!(dry < 700, "{seed} {dry}");
        let [_, usual] = sea(Water::Normal, SEA_TARGETS, seed);
        assert!(
            usual.abs_diff(SEA_TARGETS[0].into()) < 300,
            "{seed} {usual}"
        );
        // Where the zones are small, the sea their coasts keep off the next zone is more than that.
        let [_, usual] = sea(Water::Islands, SEA_TARGETS, seed);
        assert!(
            usual.abs_diff(SEA_TARGETS[1].into()) < 400,
            "{seed} {usual}"
        );
        let [_, wide] = sea(Water::Islands, [4_500, 6_000], seed);
        assert!(wide.abs_diff(6_000) < 200, "{seed} {wide}");
        // The islands' distance to the next zone keeps a sea whatever is asked for.
        let [start, close] = sea(Water::Islands, [4_500, 0], seed);
        assert!(2_000 < close && close < start, "{seed} {start} {close}");
        for water in [Water::Normal, Water::Islands] {
            let [start, most] = sea(water, [10_000; 2], seed);
            assert!(most > start, "{water:?} {seed} {start} {most}");
            assert!(
                10_000 - most + 200 > (10_000 - start) / 2,
                "{water:?} {seed}"
            );
        }
    }
}

// covers: RMG-ZON-016
/// The coasts' repair makes no two islands touch. Step 3 draws some that do, and they may stay so: on
/// these maps it has done it.
#[test]
fn no_island_is_made_to_touch_another() {
    let mut drawn_so = 0;
    for seed in 0..8 {
        let kind = (MapSize::Large, false, Water::Islands);
        let run = repaired("base:faithful", kind, seed, |o| o.work = 0);
        let zones = &run.after.last().unwrap().zones;
        // The sides between the lands of two islands.
        let touching = |cells: &Cells| -> Vec<(usize, usize)> {
            let side = cells.size().0 as usize;
            let island = |k: usize| {
                let c = cells.cells().get(k)?;
                let zone = usize::from(c.zone_byte());
                (c.is_land() && zones[zone].terrain != 8).then_some(zone)
            };
            let right = |k: usize| (k % side + 1 < side).then_some((k, k + 1));
            let sides = (0..side * side).flat_map(|k| [right(k), Some((k, k + side))]);
            let apart =
                |&(a, b): &(usize, usize)| (island(a).zip(island(b))).is_some_and(|(a, b)| a != b);
            sides.flatten().filter(apart).collect()
        };
        let before = touching(run.before.last().unwrap());
        let after = touching(&run.after.last().unwrap().cells);
        assert!(after.iter().all(|pair| before.contains(pair)), "{seed}");
        drawn_so += before.len();
    }
    assert!(drawn_so > 0);
}

// covers: RMG-ZON-017
/// More of the connections between the levels have a gate's room than without it asked for.
#[test]
fn the_levels_get_ground_for_their_gates() {
    let roomy = |room: u16| {
        let (mut across, mut roomy) = (0, 0);
        for seed in 0..8 {
            let kind = (MapSize::Medium, true, Water::None);
            let run = repaired("base:faithful", kind, seed, |o| o.gate_room = room);
            let drawn = &run.after[0];
            let (above, below) = drawn.cells.cells().split_at(drawn.cells.cells().len() / 2);
            for link in drawn.template.connections.iter().filter(|c| !c.created) {
                let mut ends = link.zones;
                ends.sort_by_key(|&k| drawn.zones[k].position[2]);
                if ends.map(|k| drawn.zones[k].position[2]) != [0, 1] {
                    continue;
                }
                let both = above.iter().zip(below);
                let shared =
                    both.filter(|(a, b)| [a, b].map(|c| usize::from(c.zone_byte())) == ends);
                across += 1;
                roomy += usize::from(shared.count() >= 60);
            }
        }
        (across, roomy)
    };
    let ((across, without), (_, with)) = (roomy(0), roomy(60));
    // Zones too far apart, or a third one in the way, stay without.
    assert!(
        without < with && with * 4 >= across * 3,
        "{across} {without} {with}"
    );
}

/// The original's maps are never repaired.
#[test]
fn the_originals_maps_are_never_repaired() {
    let packs = original("base:faithful");
    let mut s = settings(&choices(MapSize::Small, 2, 0));
    s.water = Water::Islands;
    let mut trace = Repaired::default();
    let _ = generate(&packs.0, &packs.1, &s, 5, &mut trace);
    assert_eq!(trace.before.len(), 0);
}
