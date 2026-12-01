//! Step 10's object choice on small tables (RMG-TRS-004, -005): the tests before a candidate's
//! prototype draw in their order and the draw itself, the footprint at a point, the density
//! filter's running best and its faults (RMG-QUIRK-3), the weighted choice and its faults, the
//! creation with the drawn prototype and its draws. The corpus's choices against the phase
//! oracle are `h3-pack-rmg`'s (step 10).

use alloc::vec;
use alloc::vec::Vec;

use h3_kernel::rng::CrtRand;

use super::*;
use crate::cells::OBSTACLES;
use crate::generators::{Content, GeneratorInput};
use crate::objects::tests::{line, settings};
use crate::part::{GeneratorKind, NO_LIMIT, ObjectGeneratorTables, ObjectSettings, ObjectTemplate};
use crate::plan::tests::{Log, zone};
use crate::settings::MapFormat;

/// The masks' 48 bits.
const ALL: u64 = (1 << 48) - 1;

/// Grass, a land type.
const GRASS: u32 = 2;

/// The prototype draw's site and the weight's.
const PROTOTYPE: u32 = crate::objects::SITE_PROTOTYPE_CHOICE;
const WEIGHT: u32 = SITE_OBJECT_WEIGHT;

/// A plain generator of `object_type`, `value` and `density`.
pub(crate) const fn plain(object_type: i32, value: i32, density: i32) -> ObjectGenerator {
    ObjectGenerator {
        kind: GeneratorKind::Plain,
        object_type,
        subtype: 0,
        value,
        density,
        extra: [0; 3],
    }
}

/// A generator of `kind`, otherwise [`plain`]'s.
pub(crate) const fn of(
    kind: GeneratorKind,
    object_type: i32,
    value: i32,
    density: i32,
) -> ObjectGenerator {
    ObjectGenerator {
        kind,
        ..plain(object_type, value, density)
    }
}

/// The objects of `lines` in SoD, one zone generator, with `settings`.
fn objects_with(lines: &[ObjectTemplate], settings: &[ObjectSettings]) -> Objects {
    Objects::new(lines, settings, MapFormat::SoD, 1)
}

/// The objects of `lines` in SoD, one zone generator, every class its own group, every flag clear.
fn objects(lines: &[ObjectTemplate]) -> Objects {
    objects_with(lines, &settings())
}

/// The generators of `list` (two heroes for a prison).
pub(crate) fn generators(list: Vec<ObjectGenerator>, objects: &mut Objects) -> ObjectGenerators {
    ObjectGenerators::new(
        &ObjectGeneratorTables {
            generators: list,
            prison_heroes: [2, 2],
            ..ObjectGeneratorTables::default()
        },
        &GeneratorInput {
            format: MapFormat::SoD,
            creatures: &[],
            spells: &[],
            neutral_town_value: true,
        },
        objects,
    )
}

/// No type limited.
pub(crate) fn limits() -> TypeLimits {
    TypeLimits {
        map: [NO_LIMIT; OBJECT_TYPES],
        zone: [NO_LIMIT; OBJECT_TYPES],
    }
}

/// Zone generator 0, of zone 0, without a town type, on grass.
pub(crate) const ZONE: ChoiceZone = ChoiceZone {
    index: 0,
    id: 0,
    town_type: -1,
    terrain: GRASS,
};

/// Values 0 to 10 000, any type, the constant generators allowed, no density filter, no point.
const ASK: Ask = Ask {
    min: 0,
    max: 10_000,
    any_type: true,
    constant: true,
    density: false,
    at: None,
};

/// A `side` × `side` map, every cell grass of zone 0, free.
fn grass(side: i32) -> Cells {
    let mut cells = Cells::new(side, 1);
    for y in 0..side {
        for x in 0..side {
            let c = cells.get_mut(x, y, 0).unwrap();
            c.mark(0, true);
            c.tile = (c.tile & !0x3F) | GRASS;
        }
    }
    cells
}

/// A 1 × 1 line of `class` whose anchor is an entrance.
fn door(class: u32) -> ObjectTemplate {
    ObjectTemplate {
        actions: 1,
        ..line(class, 0)
    }
}

/// The towns counted: none.
const TOWNS: TownCounts = TownCounts {
    all: 0,
    by_type: [0; 9],
};

/// What every choice reads, the seer huts at prototype 0 and not blocked.
pub(crate) fn reads<'a>(gens: &'a ObjectGenerators, limits: &'a TypeLimits) -> ChooseInput<'a> {
    ChooseInput {
        generators: gens,
        limits,
        towns: &TOWNS,
        seer_prototype: 0,
        seers_blocked: false,
    }
}

/// The kept generators and prototypes, their densities summed, the draws.
type Kept = (Vec<(usize, usize)>, i32, Vec<(u32, u32)>);

/// `Choice::keep` seeded with `seed`.
fn keep(
    input: &ChooseInput<'_>,
    ask: &Ask,
    cells: &Cells,
    objects: &mut Objects,
    seed: u32,
) -> Kept {
    let choice = Choice {
        input,
        zone: &ZONE,
        ask,
        cells,
        values: ValueInput {
            town_type: ZONE.town_type,
            towns: input.towns,
            seer_prototype: input.seer_prototype,
            seers_blocked: input.seers_blocked,
            keymaster: objects.keymaster(),
        },
    };
    let mut log = Log::default();
    let (kept, sum) = choice.keep(&mut Stream::new(seed, &mut log), objects);
    (kept, sum, log.draws)
}

/// [`choose`] seeded with `seed` on a grass map with `banned` heroes: the choice and the draws.
fn run(
    input: &ChooseInput<'_>,
    ask: &Ask,
    objects: &mut Objects,
    banned: &mut [bool],
    seed: u32,
) -> (Option<Chosen>, Vec<(u32, u32)>) {
    let mut log = Log::default();
    let chosen = choose(
        &mut Stream::new(seed, &mut log),
        input,
        &ZONE,
        ask,
        &grass(4),
        objects,
        banned,
    );
    (chosen, log.draws)
}

/// The sites of `draws`.
fn sites(draws: &[(u32, u32)]) -> Vec<u32> {
    draws.iter().map(|&(site, _)| site).collect()
}

/// The kept generators' indices.
fn indices(kept: &[(usize, usize)]) -> Vec<usize> {
    kept.iter().map(|&(i, _)| i).collect()
}

// covers: RMG-TRS-004
/// The tests before a candidate's prototype draw, in order: the object settings (+0 set and +2
/// clear refuse unless any type), the constant test (unless the caller allows it), the map's
/// and the zone generator's counts of its type below their limits, its value 0 or more and in
/// range; then its prototype for the zone generator's terrain, drawn for each candidate (no
/// draw without one). The tent's value reads the objects' Keymaster colour.
#[test]
fn the_candidates_are_tested_in_order_then_drawn() {
    use GeneratorKind as K;
    let mut set = settings();
    // Class 11 visited from beside, not removable; class 12 removable too.
    set[11].not_entered = true;
    set[12].not_entered = true;
    set[12].removable = true;
    let water = ObjectTemplate {
        terrains: 1,
        ..line(7, 0)
    };
    let lines = [
        line(5, 0),
        water,
        door(8),
        door(9),
        line(10, 0),
        line(11, 0),
        line(12, 0),
    ];
    let mut o = objects_with(&lines, &set);
    let list = vec![
        plain(5, 100, 1),
        plain(5, -1, 1),
        plain(5, 50, 1),
        plain(5, 20_000, 1),
        plain(7, 100, 1),
        plain(8, 100, 1),
        plain(9, 100, 1),
        plain(11, 100, 1),
        plain(12, 100, 1),
        of(K::Tent, 10, 100, 1),
        plain(-1, 100, 1),
        plain(232, 100, 1),
    ];
    let gens = generators(list, &mut o);
    let mut lim = limits();
    lim.map[8] = 1;
    lim.zone[9] = 1;
    let input = reads(&gens, &lim);
    let cells = grass(4);
    let strict = Ask {
        min: 60,
        any_type: false,
        constant: false,
        ..ASK
    };
    // The settings and the constant test refuse 7 and 9; 50 is below 60, 20 000 above the most,
    // -1 negative; 4 has no prototype on grass (no draw); 10 and 11 are past the tables.
    let (kept, sum, draws) = keep(&input, &strict, &cells, &mut o, 1);
    assert_eq!(indices(&kept), [0, 5, 6, 8]);
    assert_eq!(sum, 4);
    assert_eq!(sites(&draws), [PROTOTYPE; 4]);
    // Each kept generator holds its type's prototype.
    let protos: Vec<usize> = kept.iter().map(|&(_, p)| p).collect();
    assert_eq!(
        protos,
        [o.group(5)[0], o.group(8)[0], o.group(9)[0], o.group(12)[0]]
    );
    // Any type, the tent allowed, from -10: -1 stays refused, 50 kept.
    let open = Ask { min: -10, ..ASK };
    let (kept, _, draws) = keep(&input, &open, &cells, &mut o, 1);
    assert_eq!(indices(&kept), [0, 2, 5, 6, 7, 8, 9]);
    assert_eq!(draws.len(), 7);
    // An object of type 8 on the map and one of type 9 whose entrance is in the zone reach the
    // limits of 1.
    let mut map = grass(4);
    o.add(&mut map, o.group(8)[0], [1, 1, 0]);
    assert_eq!(
        indices(&keep(&input, &open, &cells, &mut o, 1).0),
        [0, 2, 6, 7, 8, 9]
    );
    o.add(&mut map, o.group(9)[0], [2, 2, 0]);
    assert_eq!(
        indices(&keep(&input, &open, &cells, &mut o, 1).0),
        [0, 2, 7, 8, 9]
    );
    // The Keymaster colour moved past the tent's: its value -1.
    o.keymaster_placed(0);
    assert_eq!(
        indices(&keep(&input, &open, &cells, &mut o, 1).0),
        [0, 2, 7, 8]
    );
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-004
/// A candidate's prototype is one drawn among its type's for the terrain, before any later
/// test: with a point its footprint is tested there (an entrance on a cell to be filled with
/// obstacles refused, the original's flag set; a fault refuses and is kept), the draw standing.
#[test]
fn the_footprint_is_tested_at_the_point_after_the_draw() {
    let mut o = objects(&[door(5), door(5)]);
    let gens = generators(vec![plain(5, 100, 1)], &mut o);
    let lim = limits();
    let input = reads(&gens, &lim);
    let mut cells = grass(4);
    let at = Ask {
        at: Some([1, 1, 0]),
        ..ASK
    };
    let (kept, _, draws) = keep(&input, &at, &cells, &mut o, 3);
    let r = draws[0].1 as usize;
    assert_eq!(kept, [(0, o.group(5)[r % 2])]);
    cells.get_mut(1, 1, 0).unwrap().tile_data |= OBSTACLES;
    let (kept, _, draws) = keep(&input, &at, &cells, &mut o, 3);
    assert!(kept.is_empty());
    assert_eq!(sites(&draws), [PROTOTYPE]);
    // Without a point nothing is tested.
    assert_eq!(keep(&input, &ASK, &cells, &mut o, 3).0.len(), 1);
    assert_eq!(o.take_fault(), None);
    // A point on a level the map has not.
    let below = Ask {
        at: Some([1, 1, 1]),
        ..ASK
    };
    assert!(keep(&input, &below, &cells, &mut o, 3).0.is_empty());
    assert_eq!(o.take_fault(), Some(ObjectFault::Outside));
}

// covers: RMG-TRS-004
/// The density filter: d = value / the cells not passable or an entrance; a candidate below
/// 3/4 of the best B is refused (drawn all the same), one whose 3/4 exceeds B empties the list
/// and the sum and becomes B; B changes only then (0 at first: densities 0 and 1 keep it).
#[test]
fn the_density_filter_keeps_three_quarters_of_the_last_best() {
    let mut o = objects(&[line(5, 0)]);
    let values = [8, 6, 5, 10, 11, 12, 8, 9];
    let list = values
        .iter()
        .zip(0..)
        .map(|(&v, k)| plain(5, v, 1 << k))
        .collect();
    let gens = generators(list, &mut o);
    let lim = limits();
    let input = reads(&gens, &lim);
    let cells = grass(4);
    let filter = Ask {
        density: true,
        ..ASK
    };
    // 8 becomes the best; 6 kept (6 ≥ 6); 5 refused; 10 and 11 kept without a reset (their 3/4
    // is 7 and 8, not above 8); 12 resets (9 > 8); 8 refused (below 9); 9 kept.
    let (kept, sum, draws) = keep(&input, &filter, &cells, &mut o, 5);
    assert_eq!(indices(&kept), [5, 7]);
    assert_eq!(sum, (1 << 5) + (1 << 7));
    assert_eq!(draws.len(), values.len());
    // Without the filter every one is kept.
    let (kept, sum, _) = keep(&input, &ASK, &cells, &mut o, 5);
    assert_eq!(kept.len(), values.len());
    assert_eq!(sum, 255);
    // From B = 0: 1 and 0 kept without a reset, 2 resets (3/4 of 2 is 1), 1 kept (not below 1).
    let gens = generators(
        vec![
            plain(5, 1, 1),
            plain(5, 0, 2),
            plain(5, 2, 4),
            plain(5, 1, 8),
        ],
        &mut o,
    );
    let input = reads(&gens, &lim);
    let (kept, sum, _) = keep(&input, &filter, &cells, &mut o, 5);
    assert_eq!((indices(&kept), sum), (vec![2, 3], 12));
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-004
/// A density's divisor: the footprint's cells not passable or an entrance, each column from
/// the anchor leftward, its rows upward; the value divided, truncated. A footprint past 8 × 6
/// is the bitset's range error; one without such a cell the original's division by zero
/// (RMG-QUIRK-3).
#[test]
fn a_density_divides_by_the_occupied_cells() {
    // 2 × 2: the anchor an entrance, (1, 0) blocked, the top row passable.
    let t = ObjectTemplate {
        passability: ALL & !0b11,
        actions: 1,
        width: 2,
        height: 2,
        ..line(5, 0)
    };
    let shape = Shape::of(&t);
    assert_eq!(density(&shape, 7), Ok(3));
    assert_eq!(density(&shape, 100), Ok(50));
    let open = Shape::of(&ObjectTemplate {
        passability: ALL,
        ..t.clone()
    });
    assert_eq!(density(&open, 100), Err(ObjectFault::Density));
    // A cell past bit 47: the seventh row.
    let tall = Shape::of(&ObjectTemplate {
        height: 7,
        ..t.clone()
    });
    assert_eq!(density(&tall, 100), Err(ObjectFault::MaskBit));
    // A ninth column stays within the bits: its cell (8, 0) is bit 8, the cell (0, 1)'s, which
    // counts twice.
    let wide = Shape::of(&ObjectTemplate {
        passability: ALL & !(1 | 1 << 8),
        actions: 0,
        width: 9,
        ..t.clone()
    });
    assert_eq!(density(&wide, 100), Ok(33));
    // No column, no division.
    let none = Shape::of(&ObjectTemplate { width: 0, ..t });
    assert_eq!(density(&none, 100), Err(ObjectFault::Density));
}

// covers: RMG-TRS-004
/// RMG-QUIRK-3 (exploit-fix, every profile): the density filter over a template without a cell
/// that is not passable or an entrance (a divisor 0, where the original fails) refuses the
/// candidate and keeps the typed fault; the others are chosen among. Without the filter it is
/// kept.
#[test]
fn a_density_filter_dividing_by_zero_is_refused() {
    let open = ObjectTemplate {
        passability: ALL,
        ..line(6, 0)
    };
    let mut o = objects(&[line(5, 0), open]);
    let gens = generators(vec![plain(6, 100, 1), plain(5, 100, 1)], &mut o);
    let lim = limits();
    let input = reads(&gens, &lim);
    let cells = grass(4);
    let filter = Ask {
        density: true,
        ..ASK
    };
    let (kept, _, draws) = keep(&input, &filter, &cells, &mut o, 2);
    assert_eq!(indices(&kept), [1]);
    assert_eq!(draws.len(), 2);
    assert_eq!(o.take_fault(), Some(ObjectFault::Density));
    let (chosen, _) = run(&input, &filter, &mut o, &mut [], 2);
    assert_eq!(chosen.map(|c| c.generator), Some(1));
    assert_eq!(o.take_fault(), Some(ObjectFault::Density));
    assert_eq!(keep(&input, &ASK, &cells, &mut o, 2).0.len(), 2);
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-005
/// The choice: `rand() %` the kept densities summed (0x546489) after every candidate's draw, the
/// first kept generator the running remainder goes negative at (a density 0 never); its object
/// of the prototype drawn for it, its value read again. Nothing kept: none, no weight drawn.
#[test]
fn the_choice_is_drawn_by_density() {
    let mut o = objects(&[line(5, 0), line(5, 0), line(6, 0)]);
    let gens = generators(
        vec![plain(5, 100, 10), plain(6, 200, 0), plain(5, 300, 30)],
        &mut o,
    );
    let lim = limits();
    let input = reads(&gens, &lim);
    let mut seen = [0; 3];
    for seed in 0..40 {
        let (chosen, draws) = run(&input, &ASK, &mut o, &mut [], seed);
        assert_eq!(sites(&draws), [PROTOTYPE, PROTOTYPE, PROTOTYPE, WEIGHT]);
        let chosen = chosen.unwrap();
        let r = draws[3].1 % 40;
        let (want, value) = if r < 10 { (0, 100) } else { (2, 300) };
        assert_eq!((chosen.generator, chosen.value), (want, value));
        // The first candidate's draw or the third's: two prototypes of class 5.
        let drawn = draws[want].1 as usize % 2;
        assert_eq!(chosen.object.prototype, o.group(5)[drawn]);
        assert_eq!(chosen.object.content, Content::Plain(GeneratorKind::Plain));
        seen[chosen.generator] += 1;
    }
    assert!(seen[0] > 0 && seen[1] == 0 && seen[2] > 0, "{seen:?}");
    // Each created object raised its prototype's use count.
    let used: i32 = o.group(5).iter().map(|&p| o.prototypes()[p].used).sum();
    assert_eq!(used, 40);
    // Nothing in range: no weight drawn.
    let none = Ask { min: 400, ..ASK };
    assert_eq!(run(&input, &none, &mut o, &mut [], 0), (None, vec![]));
    let mut rand = CrtRand::new(9);
    let (_, draws) = run(&input, &ASK, &mut o, &mut [], 9);
    let want: Vec<(u32, u32)> = [PROTOTYPE, PROTOTYPE, PROTOTYPE, WEIGHT]
        .into_iter()
        .map(|site| (site, rand.rand()))
        .collect();
    assert_eq!(draws, want);
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-005
/// The object is created by the chosen generator's slot 0 after the weight's draw, its own
/// draws following (a prison's hero); a prison without a hero left is no object.
#[test]
fn the_chosen_generator_creates_its_object_after_the_draw() {
    let mut o = objects(&[line(62, 0)]);
    let mut prison = of(GeneratorKind::Prison, 62, 2500, 5);
    prison.extra = [1000, 0, 0];
    let gens = generators(vec![prison], &mut o);
    let lim = limits();
    let input = reads(&gens, &lim);
    let mut banned = [false, false];
    let (chosen, draws) = run(&input, &ASK, &mut o, &mut banned, 4);
    assert_eq!(
        sites(&draws),
        [PROTOTYPE, WEIGHT, crate::generators::SITE_PRISON_HERO]
    );
    let chosen = chosen.unwrap();
    assert_eq!(chosen.value, 2500);
    let Content::Prison {
        hero, experience, ..
    } = chosen.object.content
    else {
        panic!("{chosen:?}");
    };
    assert_eq!(experience, 1000);
    assert!(banned[hero as usize]);
    let mut banned = [true, true];
    let (chosen, draws) = run(&input, &ASK, &mut o, &mut banned, 4);
    assert_eq!(chosen, None);
    assert_eq!(sites(&draws), [PROTOTYPE, WEIGHT]);
    assert_eq!(o.take_fault(), None);
}

// covers: RMG-TRS-005
/// RMG-QUIRK-3 and -4 (exploit-fix): kept densities summing to 0 (`rand() % 0` after the draw)
/// or a negative one walking past the list choose none with the typed fault.
#[test]
fn a_weight_without_a_choice_is_refused() {
    let mut o = objects(&[line(5, 0)]);
    let lim = limits();
    for density in [0, -5] {
        let gens = generators(vec![plain(5, 100, density)], &mut o);
        let input = reads(&gens, &lim);
        let (chosen, draws) = run(&input, &ASK, &mut o, &mut [], 6);
        assert_eq!(chosen, None);
        assert_eq!(sites(&draws), [PROTOTYPE, WEIGHT]);
        assert_eq!(o.take_fault(), Some(ObjectFault::Weight));
    }
}

// covers: RMG-TRS-004
/// The zone a choice reads: the zone generator's index, its zone's id, its +0x8 town type and
/// its terrain.
#[test]
fn the_choice_zone_is_the_zone_generators() {
    let g = ZoneGenerator {
        zone: 1,
        town_type: 3,
        town_type_2: 5,
        terrain: 8,
        position: [0; 3],
        size: 10,
        bounds: ZoneGenerator::NO_BOUNDS,
        town: None,
    };
    assert_eq!(
        ChoiceZone::new(2, &g, &zone(7)),
        ChoiceZone {
            index: 2,
            id: 7,
            town_type: 5,
            terrain: 8,
        }
    );
}
