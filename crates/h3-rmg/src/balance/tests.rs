//! The strategic balance on hand-made maps drawn in letters (RMG-AIM-020 to -028): the pace, the
//! flood over land, roads, objects, guards, teleporters, Border Guards and water, each time
//! counted by hand from the game's prices, then the measures over hand-made travels.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

pub(crate) mod crossings;
pub(crate) mod floods;
mod model;

use super::travel::Land;
use super::*;
use crate::cells::{Cells, FREE};
use crate::generators::{GeneratorInput, ObjectGenerators};
use crate::guards::{GuardCreature, Monster};
use crate::mines::Mined;
use crate::objects::Objects;
use crate::objects::tests::{line, settings};
use crate::part::{ObjectGenerator, ObjectGeneratorTables, ObjectTemplate};
use crate::plan::Connected;
use crate::settings::MapFormat;
use crate::teams::{Colours, Teams};
use crate::template::KeptTemplate;
use crate::towns::{Placed, Town, TownCounts};
use crate::treasures::{Treasure, Treasured};

/// The classes placed here, each with its subclasses: a Border Guard, a tent, a corpse, a
/// campfire, the monoliths, a mine, a monster, a Pandora's Box, a dwelling, a shipyard, a
/// subterranean gate, a town, a whirlpool (111, entered from above) a prison and trees.
pub(crate) const LINES: [(u32, u32); 22] = [
    (9, 1),
    (9, 2),
    (10, 1),
    (10, 2),
    (22, 0),
    (12, 0),
    (43, 0),
    (44, 0),
    (45, 0),
    (45, 1),
    (53, 0),
    (53, 2),
    (53, 6),
    (54, 0),
    (6, 0),
    (17, 1),
    (87, 0),
    (103, 0),
    (98, 7),
    (111, 0),
    (62, 0),
    TREES,
];

/// An obstacle, which has no entrance.
const TREES: (u32, u32) = (155, 0);

/// Obstacles of more than a cell, by their width and height, and a river's end: none is ever put,
/// but step 13 may grow the first three.
const LARGE: [(u32, u32, [u8; 2]); 4] = [
    (155, 1, [2, 1]),
    (155, 2, [2, 2]),
    (155, 3, [3, 2]),
    (143, 0, [1, 1]),
];

/// The templates of the objects here: an entrance is what the anchor's action bit names; 1 × 1, but
/// for the large obstacles.
pub(crate) fn lines() -> Vec<ObjectTemplate> {
    let small = LINES.iter().map(|&(class, subclass)| {
        let mut l = line(class, subclass);
        l.actions = u64::from((class, subclass) != TREES);
        l
    });
    let large = LARGE.iter().map(|&(class, subclass, [width, height])| {
        let mut l = line(class, subclass);
        (l.width, l.height) = (width, height);
        let body = (0..height).flat_map(|r| (0..width).map(move |c| 8 * r + c));
        l.passability |= 1;
        body.for_each(|k| l.passability &= !(1 << k));
        l
    });
    small.chain(large).collect()
}

/// A map drawn in letters, a string per row, one level after the other, its objects placed on it.
pub(crate) struct World {
    pub(crate) cells: Cells,
    pub(crate) objects: Objects,
    pub(crate) guards: Vec<(usize, u32)>,
}

impl World {
    /// `.` grass, `r` grass with a dirt road, `c` with cobblestone, `s` swamp, `~` water, `#`
    /// blocked, `^` rock; every cell of zone 0.
    pub(crate) fn new(rows: &[&str]) -> Self {
        let side = rows[0].len();
        let mut cells = Cells::new(side as i32, (rows.len() / side) as i32);
        for (k, row) in rows.iter().enumerate() {
            for (x, letter) in row.bytes().enumerate() {
                let (y, z) = ((k % side) as i32, (k / side) as i32);
                let c = cells.get_mut(x as i32, y, z).unwrap();
                c.mark(0, true);
                let (land, road) = match letter {
                    b'r' => (2, 1),
                    b'c' => (2, 3),
                    b's' => (4, 0),
                    b'~' => (8, 0),
                    b'^' => (9, 0),
                    _ => (2, 0),
                };
                c.tile = land | road << 26;
                c.tile_data |= FREE;
                if letter == b'#' {
                    c.tile_data &= !FREE;
                }
            }
        }
        let mut classes = settings();
        for class in [9, 12, 54, 6] {
            classes[class].not_entered = true;
            classes[class].removable = true;
            classes[class].from_above = true;
        }
        classes[62].not_entered = true;
        classes[62].removable = true;
        classes[22].not_entered = true;
        classes[22].from_above = true;
        classes[111].from_above = true;
        Self {
            cells,
            objects: Objects::new(&lines(), &classes, MapFormat::SoD, 1),
            guards: Vec::new(),
        }
    }

    /// An object of `class` and `subclass` at (`x`, `y`, `z`).
    pub(crate) fn put(&mut self, (class, subclass): (u32, u32), at: [i32; 3]) -> usize {
        let template = LINES.iter().position(|&l| l == (class, subclass)).unwrap();
        let mut prototypes = self.objects.prototypes().iter();
        let prototype = prototypes.position(|p| p.template == template).unwrap();
        self.objects.add(&mut self.cells, prototype, at)
    }

    /// A monster of `strength` at (`x`, `y`, `z`).
    pub(crate) fn guard(&mut self, strength: u32, at: [i32; 3]) {
        let monster = self.put((54, 0), at);
        self.guards.push((monster, strength));
    }

    /// The monsters, each with the time it is beaten.
    fn beaten(&self, pace: &Pace) -> Vec<(usize, u32)> {
        (self.guards.iter())
            .map(|&(object, strength)| (object, pace.beaten(strength)))
            .collect()
    }

    /// The flood from (`x`, `y`, 0) at `pace` for heroes at home on snow, which no map here has:
    /// one row of times per row, [`NEVER`] as -1.
    fn flood(&self, [x, y]: [i32; 2], pace: &Pace) -> Vec<Vec<i64>> {
        let land = Land::new(&self.cells, &self.objects, self.beaten(pace), pace);
        let start = self.cells.index(x, y, 0).unwrap();
        let (w, _, _) = self.cells.size();
        let shown = |&t: &u32| if t == NEVER { -1 } else { i64::from(t) };
        land.flood(start, 3)
            .chunks(w as usize)
            .map(|row| row.iter().map(shown).collect())
            .collect()
    }

    /// When a hero from (`x`, `y`, 0) visits `object`.
    fn visit(&self, [x, y]: [i32; 2], object: usize, pace: &Pace) -> u32 {
        let land = Land::new(&self.cells, &self.objects, self.beaten(pace), pace);
        let times = land.flood(self.cells.index(x, y, 0).unwrap(), 3);
        let cell = land.entrance(&self.objects, object).unwrap();
        land.visited(&times, cell, 3)
    }
}

const DAY: u32 = 1_560;

// covers: RMG-AIM-020
/// An army beats nothing stronger than its first day's guard at once, each week's guard at the
/// week's end, one between the two in proportion, one past the fourth week's at that week's
/// growth; armies that stop growing never beat a stronger guard, nor one past the time counted.
#[test]
fn a_guard_is_beaten_when_the_armies_have_grown_to_it() {
    let pace = Pace::default();
    let week = 7 * DAY;
    let expected = [
        (0, 0),
        (1_500, 0),
        (3_750, week / 2),
        (6_000, week),
        (15_000, 2 * week),
        (30_000, 3 * week),
        (40_000, 3 * week + week / 2),
        (50_000, 4 * week),
        (90_000, 6 * week),
    ];
    for (strength, time) in expected {
        assert_eq!(pace.beaten(strength), time, "{strength}");
    }
    let mut still = pace;
    still.beats = [100; 5];
    assert_eq!([still.beaten(100), still.beaten(101)], [0, NEVER]);
    let slow = Pace {
        beats: [0, 1, 2, 3, 4],
        ..pace
    };
    assert_eq!(slow.beaten(u32::MAX), NEVER);
}

// covers: RMG-AIM-020
/// A step costs its source cell's terrain, a road's price only from a road onto a road (the
/// cheaper type its source's), the diagonal √2 of it; blocked cells and rock are never entered,
/// and a corner between two of them is cut on land.
#[test]
fn a_step_costs_what_the_game_asks() {
    let world = World::new(&[
        "..rr", //
        "s#cr", "s^#.", "....",
    ]);
    assert_eq!(
        world.flood([0, 0], &Pace::default()),
        [
            [0, 100, 200, 275],
            [100, -1, 241, 291],
            [275, -1, -1, 382],
            [450, 522, 523, 482],
        ]
    );
    // At home on the swamp its heroes pay the native price there.
    let land = Land::new(&world.cells, &world.objects, [], &NATIVE);
    let start = world.cells.index(0, 1, 0).unwrap();
    assert_eq!(land.flood(start, 4)[8], 90);
}

const NATIVE: Pace = Pace {
    day: DAY,
    land: [100, 150, 100, 150, 175, 125, 100, 100],
    water: 100,
    roads: [75, 65, 50],
    native: 90,
    pickup: 2,
    boats: true,
    homes: [2, 2, 3, 7, 0, 6, 5, 4, 2],
    beats: [1_500, 6_000, 15_000, 30_000, 50_000],
};

// covers: RMG-AIM-020
/// A mine is entered from below or beside, not from above, and left the same way; a class visited
/// from above is crossed freely; a campfire in the way is picked up, then its cell entered (two
/// steps), a prison from below or beside alone; a corpse is never crossed. The things visited from beside are visited by the step
/// toward them.
#[test]
fn objects_stand_in_the_way_as_in_the_game() {
    let pace = Pace::default();
    let mut world = World::new(&["#.#", "#.#", "#.#"]);
    let mine = world.put((53, 0), [1, 1, 0]);
    let row = |flood: Vec<Vec<i64>>| [flood[0][1], flood[1][1], flood[2][1]];
    assert_eq!(row(world.flood([1, 0], &pace)), [0, -1, -1]);
    assert_eq!(row(world.flood([1, 2], &pace)), [-1, 100, 0]);
    assert_eq!(world.visit([1, 0], mine, &pace), NEVER);
    assert_eq!(world.visit([1, 2], mine, &pace), 100);

    let mut world = World::new(&["#.#", "#.#", "#.#"]);
    world.put(TREES, [1, 1, 0]);
    assert_eq!(row(world.flood([1, 0], &pace)), [0, -1, -1]);

    let mut world = World::new(&["#.#", "#.#", "#.#"]);
    world.put((111, 0), [1, 1, 0]);
    assert_eq!(row(world.flood([1, 0], &pace)), [0, 100, 200]);
    assert_eq!(row(world.flood([1, 2], &pace)), [200, 100, 0]);

    let mut world = World::new(&["#.#", "#.#", "#.#"]);
    let fire = world.put((12, 0), [1, 1, 0]);
    assert_eq!(row(world.flood([1, 0], &pace)), [0, 200, 300]);
    assert_eq!(world.visit([1, 0], fire, &pace), 100);

    // Once its hero is freed the prison is gone: the way leads on up.
    let mut world = World::new(&["#.#", "#.#", "#.#"]);
    let prison = world.put((62, 0), [1, 1, 0]);
    assert_eq!(row(world.flood([1, 0], &pace)), [0, -1, -1]);
    assert_eq!(world.visit([1, 0], prison, &pace), NEVER);
    assert_eq!(row(world.flood([1, 2], &pace)), [300, 200, 0]);
    assert_eq!(world.visit([1, 2], prison, &pace), 100);

    let mut world = World::new(&["#.#", "#.#", "#.#"]);
    let corpse = world.put((22, 0), [1, 1, 0]);
    assert_eq!(row(world.flood([1, 0], &pace)), [0, -1, -1]);
    assert_eq!(world.visit([1, 0], corpse, &pace), 100);
}

// covers: RMG-AIM-020
/// A monster opens its own and the eight cells around it once it is beaten, the stronger of two
/// where both reach; the water beside it is not its, nor the entrance below it that is not
/// entered from above; a campfire it guards is visited from an unguarded cell at once.
#[test]
fn a_guard_closes_its_cells_until_it_is_beaten() {
    let pace = Pace::default();
    let week = i64::from(7 * DAY);
    let mut world = World::new(&["......", "......", "......", "......", "~~....", "......"]);
    world.guard(6_000, [1, 3, 0]);
    world.guard(15_000, [4, 1, 0]);
    let mine = world.put((53, 0), [1, 4, 0]);
    let fire = world.put((12, 0), [2, 2, 0]);
    let free = world.put((53, 0), [3, 5, 0]);
    let flood = world.flood([0, 0], &pace);
    assert_eq!(
        flood[0],
        [0, 100, 200, 2 * week, 2 * week + 100, 2 * week + 200]
    );
    assert_eq!(flood[1][..4], [100, 141, 241, 2 * week]);
    assert_eq!(flood[2][..4], [week, week, week, 2 * week]);
    assert_eq!(
        flood[3][..4],
        [week + 100, week + 100, week + 100, week + 141]
    );
    // The water row: a mine on it would be a sea's; nothing sails there.
    assert_eq!(flood[4][..3], [-1, -1, week + 200]);
    assert_eq!(world.visit([0, 0], mine, &pace), NEVER);
    assert_eq!(world.visit([0, 0], fire, &pace), 282);
    assert_eq!(world.visit([0, 0], free, &pace), 7 * DAY + 400);

    // The entrance right below a monster is not its: it is reached from below, the monster's
    // zone passed by.
    let mut world = World::new(&["###", "...", "..."]);
    world.guard(6_000, [1, 0, 0]);
    let mine = world.put((53, 0), [1, 1, 0]);
    assert_eq!(world.visit([0, 2], mine, &pace), 141);
    assert_eq!(world.flood([0, 2], &pace)[1], [week, 141, week]);

    // A monster whose object has no cell guards nothing.
    world.guards.push((99, 6_000));
    assert_eq!(world.visit([0, 2], mine, &pace), 141);
}

// covers: RMG-AIM-020
/// A one-way monolith carries to every exit of its colour, never back; a two-way one to its
/// others; a gate to the nearest on the other level. Who is carried walks on from the exit even
/// where its cell carries away, no guard of the exit's stopping the arrival; a monolith without
/// another is walked over.
#[test]
fn teleporters_carry_to_their_exits() {
    let pace = Pace::default();
    let mut world = World::new(&["..#..", "#####", "#.#..", "#####", "....."]);
    world.put((43, 0), [1, 0, 0]);
    world.put((44, 0), [3, 0, 0]);
    world.put((44, 0), [1, 2, 0]);
    world.put((45, 0), [4, 0, 0]);
    world.put((45, 0), [3, 2, 0]);
    world.put((45, 1), [2, 4, 0]);
    world.guard(50_000, [4, 2, 0]);
    let flood = world.flood([0, 0], &pace);
    assert_eq!(flood[0], [0, 100, -1, 100, 200]);
    assert_eq!(flood[2][1..4], [100, -1, 200]);
    assert_eq!(world.flood([3, 0], &pace)[0], [-1, -1, -1, 0, 100]);
    assert_eq!(world.flood([0, 4], &pace)[4], [0, 100, 200, 300, 400]);

    let mut world = World::new(&[
        "...", "###", "...", //
        "...", "...", "...",
    ]);
    world.put((103, 0), [2, 0, 0]);
    world.put((103, 0), [0, 2, 0]);
    world.put((103, 0), [2, 0, 1]);
    world.put((103, 0), [0, 2, 1]);
    let flood = world.flood([0, 0], &pace);
    assert_eq!(flood[0], [0, 100, 200]);
    // Below, then back up by the other gate.
    assert_eq!(flood[3], [400, 300, 200]);
    assert_eq!(flood[4], [441, 341, 300]);
    assert_eq!(flood[2], [541, 641, 741]);
}

// covers: RMG-AIM-020
/// A Border Guard opens once a hero has been at its colour's tent, before the Guard was reached
/// or after.
#[test]
fn a_border_guard_waits_for_its_tent() {
    let pace = Pace::default();
    let mut world = World::new(&[".....", "#####", "#####", "#####", "#####"]);
    world.put((9, 1), [3, 0, 0]);
    let without = world.flood([1, 0], &pace);
    assert_eq!(without[0], [100, 0, 100, -1, -1]);
    world.put((10, 1), [0, 0, 0]);
    // The Guard is waited at from 300 on (two steps), the tent found at 100.
    assert_eq!(world.flood([1, 0], &pace)[0], [100, 0, 100, 300, 400]);
    // The tent found first, 300 away the Guard; the Guard found first, the tent 200 away.
    assert_eq!(world.flood([0, 0], &pace)[0], [0, 100, 200, 400, 500]);
    let near = Pace { pickup: 1, ..pace };
    let mut world = World::new(&[".....", "#####", "#####", "#####", "#####"]);
    world.put((9, 1), [3, 0, 0]);
    world.put((10, 1), [0, 0, 0]);
    assert_eq!(world.flood([2, 0], &near)[0], [200, 100, 0, 200, 300]);
}

// covers: RMG-AIM-020
/// Two Border Guards on one cell let a hero by once both their tents were visited, whichever was placed
/// first and whichever tent is found first; two of one colour as one.
#[test]
fn two_border_guards_on_a_cell_wait_for_both_tents() {
    let pace = Pace {
        pickup: 1,
        ..Pace::default()
    };
    let guarded = |colours: [u32; 2], tents: &[(u32, i32)]| {
        let mut world = World::new(&["......", "######", "######", "######", "######", "######"]);
        for colour in colours {
            world.put((9, colour), [4, 0, 0]);
        }
        for &(colour, x) in tents {
            world.put((10, colour), [x, 0, 0]);
        }
        world.flood([2, 0], &pace)[0][4..].to_vec()
    };
    let shut = [-1, -1];
    for colours in [[1, 2], [2, 1]] {
        assert_eq!(guarded(colours, &[]), shut);
        assert_eq!(guarded(colours, &[(1, 1)]), shut);
        assert_eq!(guarded(colours, &[(2, 1)]), shut);
        // The Guards are waited at from 200 on, the farther tent is found at 200 too or at 100.
        assert_eq!(guarded(colours, &[(1, 1), (2, 0)]), [200, 300]);
        assert_eq!(guarded(colours, &[(2, 1), (1, 0)]), [200, 300]);
        assert_eq!(guarded(colours, &[(2, 1), (1, 3)]), [200, 300]);
    }
    assert_eq!(guarded([1, 1], &[(1, 1)]), [200, 300]);
}

// covers: RMG-AIM-020
/// A shipyard's boat lies on the first open water of its places and sails from the next morning, by
/// no corner of land; it lands on a free shore, the day's rest gone, and never on an
/// object. Without boats, or without a place for one, the water parts the land.
#[test]
fn boats_leave_a_shipyard_and_land_the_next_morning() {
    let pace = Pace::default();
    let day = i64::from(DAY);
    let mut world = World::new(&["..~~.", "##~#.", "##~~.", "#####", "#####"]);
    world.put((87, 0), [1, 0, 0]);
    let mine = world.put((53, 0), [4, 0, 0]);
    let flood = world.flood([0, 0], &pace);
    // The boat's place two columns left is off the map, two right the water at (3, 0).
    assert_eq!(flood[0], [0, 100, day + 100, day, 2 * day + 100]);
    assert_eq!(flood[1], [-1, -1, day + 200, -1, 2 * day]);
    assert_eq!(flood[2], [-1, -1, day + 300, day + 400, 2 * day]);
    assert_eq!(world.visit([0, 0], mine, &pace), 2 * DAY + 100);
    let ashore = Pace {
        boats: false,
        ..pace
    };
    assert_eq!(world.flood([0, 0], &ashore)[0], [0, 100, -1, -1, -1]);
    let mut dry = World::new(&["..", ".."]);
    dry.put((87, 0), [1, 0, 0]);
    assert_eq!(dry.flood([0, 0], &pace), [[0, 100], [100, 141]]);
}

/// The creatures: 0 worth 100 and growing by 8, 1 worth 1 000 and growing by 1.
fn creatures() -> Vec<GuardCreature> {
    let creature = |ai_value, growth| GuardCreature {
        faction: 0,
        level: 0,
        ai_value,
        growth,
        counts: [1, 1],
    };
    vec![creature(100, 8), creature(1_000, 1)]
}

/// A finished map of `world`: red and blue at the towns given, green with a town without playing, what
/// step 10 placed in `treasures` (each with its generator).
pub(crate) fn finished(
    mut world: World,
    towns: Vec<(usize, i32)>,
    mines: Vec<usize>,
    treasures: Vec<(usize, usize, Content)>,
    monsters: Vec<(usize, i32)>,
) -> GeneratedMap {
    let generator = |kind, value| ObjectGenerator {
        kind,
        object_type: 12,
        subtype: 0,
        value,
        density: 1,
        extra: [0; 3],
    };
    let list = vec![
        generator(GeneratorKind::Plain, 2_000),
        generator(GeneratorKind::Plain, -1),
    ];
    let generators = ObjectGenerators::new(
        &ObjectGeneratorTables {
            generators: list,
            reward_budget: [5_000; 7],
            reward_rounding: [50, 12, 5],
            seer_reward_offset: 0,
            reward_creatures: [0, 0],
            dwelling_subtypes: [0, 0],
            prison_heroes: [0, 0],
            dwelling_creatures: vec![-1, 0],
        },
        &GeneratorInput {
            format: MapFormat::SoD,
            creatures: &creatures(),
            spells: &[],
            neutral_town_value: true,
        },
        &mut world.objects,
    );
    let at = |object: usize| world.objects.placed()[object].position;
    let mut colours = Colours::default();
    colours.human[0] = true;
    colours.computer[1] = true;
    for &(town, owner) in &towns {
        if let Ok(colour) = usize::try_from(owner) {
            colours.main_towns[colour] = Some(at(town));
        }
    }
    // Green has a town and does not play; tan plays without one, orange at one off the map.
    colours.computer[3..5].fill(true);
    colours.main_towns[4] = Some([-1, 0, 0]);
    colours.main_towns[2] = Some([0, 0, 0]);
    let monster = |&(object, count): &(usize, i32)| Monster {
        object,
        serial: 0,
        count,
        value: 0,
    };
    GeneratedMap {
        settings: crate::tests::settings(),
        report: None,
        finished: None,
        seed: 0,
        template: KeptTemplate {
            index: 0,
            zones: Vec::new(),
            connections: Vec::new(),
        },
        template_name: String::new(),
        positions: [None; COLOURS],
        banned_heroes: Vec::new(),
        zones: Vec::new(),
        partition: Default::default(),
        placed: Placed {
            towns: towns
                .iter()
                .map(|&(object, owner)| Town {
                    object,
                    zone: 0,
                    serial: 0,
                    owner,
                    castle: true,
                })
                .collect(),
            ..Placed::default()
        },
        connected: Connected {
            monsters: monsters.iter().map(monster).collect(),
            ..Connected::default()
        },
        mined: Mined {
            mines,
            ..Mined::default()
        },
        town_counts: TownCounts::default(),
        generators,
        treasured: Treasured {
            treasures: treasures
                .into_iter()
                .map(|(object, generator, content)| Treasure {
                    object,
                    generator,
                    content,
                })
                .collect(),
            ..Treasured::default()
        },
        thicket: None,
        colours,
        teams: Teams::default(),
        cells: world.cells,
        objects: world.objects,
    }
}

/// A finished map for two players: red's town in column 0, blue's in column `blue`, or none.
pub(crate) fn a_map(blue: Option<i32>) -> GeneratedMap {
    let mut world = World::new(&["........"; 8]);
    let mut towns = vec![(world.put((98, 7), [0, 1, 0]), 0)];
    if let Some(x) = blue {
        towns.push((world.put((98, 7), [x, 1, 0]), 1));
    }
    let mut map = finished(world, towns, Vec::new(), Vec::new(), Vec::new());
    map.colours.computer[3..].fill(false);
    map
}

/// [`a_map`], a wall between red and blue and a wood mine below each town behind a monster made for
/// `value`: red's of step 6 with the count such a guard has in the middle, blue's of step 8 with three
/// quarters of it. Step 10's monster, in a corner, is worth a creature.
pub(crate) fn a_guarded_map(value: i32) -> GeneratedMap {
    let mut world = World::new(&["...##..."; 8]);
    let towns = vec![
        (world.put((98, 7), [0, 1, 0]), 0),
        (world.put((98, 7), [7, 1, 0]), 1),
    ];
    let mines = [0, 7].map(|x| world.put((53, 0), [x, 6, 0])).to_vec();
    let mut at = |x, y| world.put((54, 0), [x, y, 0]);
    let monsters = [at(1, 6), at(6, 6), at(2, 0)];
    let mut map = finished(world, towns, mines, Vec::new(), Vec::new());
    map.colours.computer[3..].fill(false);
    let monster = |object, count, value| {
        vec![Monster {
            object,
            serial: 0,
            count,
            value,
        }]
    };
    map.connected.monsters = monster(monsters[0], value / 100, value);
    map.mined.monsters = monster(monsters[1], value / 400 * 3, value);
    map.treasured.monsters = monster(monsters[2], 1, 100);
    map
}

// covers: RMG-AIM-026
/// The default judge is every size's but for the days between two enemies: four on S, else a week.
#[test]
fn enemies_may_start_nearer_on_a_small_map() {
    let sizes = [
        MapSize::Small,
        MapSize::Medium,
        MapSize::Large,
        MapSize::ExtraLarge,
    ];
    let judges = sizes.map(Fairness::of);
    assert_eq!(judges.map(|judge| judge.apart), [4, 7, 7, 7]);
    let week = |judge| Fairness { apart: 7, ..judge };
    assert_eq!(judges.map(week), [Fairness::default(); 4]);
}

/// A judge from outside is refused for its first weight, bound or number out of range, or for
/// armies that shrink; the ranges' ends are in.
#[test]
fn a_judge_no_measure_could_work_with_is_refused() {
    let ok = Fairness::default();
    assert_eq!(ok.check(), Ok(()));
    let ends = |k: usize| Fairness {
        pace: Pace {
            day: super::DAY[k],
            land: [PRICE[k]; 8],
            water: PRICE[k],
            roads: [PRICE[k]; 3],
            native: PRICE[k],
            pickup: PICKUP[k],
            boats: true,
            homes: [HOME[k]; 9],
            beats: [ARMY[k]; 5],
        },
        horizon: DAYS[k],
        contest: DAYS[k],
        basics: DAYS[k],
        apart: DAYS[k],
        mines: [INCOME[k]; 7],
        weights: [[0, 1_000][k]; 7],
        bounds: [Some([0, 10_000][k]); 7],
    };
    assert_eq!((ends(0).check(), ends(1).check()), (Ok(()), Ok(())));
    let refused = |set: &dyn Fn(&mut Fairness)| {
        let mut judge = ok;
        set(&mut judge);
        judge.check().unwrap_err()
    };
    type Set<'a> = &'a dyn Fn(&mut Fairness);
    let cases: [(Set<'_>, &str); 18] = [
        (
            &|f| f.weights[1] = 1_001,
            "the weight 1001 of `mines`: at most 1000",
        ),
        (
            &|f| f.bounds[6] = Some(10_001),
            "the bound 10001 of `shut`: at most 10000 ten-thousandths",
        ),
        (&|f| f.horizon = 0, "the balance's `horizon` 0: 1 to 112"),
        (
            &|f| f.horizon = 113,
            "the balance's `horizon` 113: 1 to 112",
        ),
        (&|f| f.contest = 0, "the balance's `contest` 0: 1 to 112"),
        (&|f| f.basics = 0, "the balance's `basics` 0: 1 to 112"),
        (&|f| f.apart = 113, "the balance's `apart` 113: 1 to 112"),
        (
            &|f| f.mines[6] = 1_000_001,
            "the balance's `mines` 1000001: 0 to 1000000",
        ),
        (&|f| f.pace.day = 0, "the balance's `day` 0: 1 to 100000"),
        (
            &|f| f.pace.land[7] = 0,
            "the balance's `land` 0: 1 to 10000",
        ),
        (&|f| f.pace.water = 0, "the balance's `water` 0: 1 to 10000"),
        (
            &|f| f.pace.roads[2] = 10_001,
            "the balance's `roads` 10001: 1 to 10000",
        ),
        (
            &|f| f.pace.native = 0,
            "the balance's `native` 0: 1 to 10000",
        ),
        (
            &|f| f.pace.pickup = 11,
            "the balance's `pickup` 11: 1 to 10",
        ),
        (&|f| f.pace.homes[0] = 8, "the balance's `homes` 8: 0 to 7"),
        (
            &|f| f.pace.beats[4] = 1_000_000_001,
            "the balance's `armies` 1000000001: 0 to 1000000000",
        ),
        (
            &|f| f.pace.beats[1] = 1_499,
            "the balance's `armies` [1500, 1499, 15000, 30000, 50000]: none less than the one \
             before",
        ),
        // The weights before the numbers.
        (
            &|f| (f.horizon, f.weights[0]) = (0, 2_000),
            "the weight 2000 of `treasure`: at most 1000",
        ),
    ];
    for (set, message) in cases {
        assert_eq!(refused(set).to_string(), message);
    }
    // At either end a map is measured.
    for judge in [ends(0), ends(1)] {
        let measure = BalanceMeasure::new(&a_map(Some(7)), &judge);
        assert_eq!(measure.starts.len(), 2);
        assert!(measure.scores.iter().all(|&s| s <= WORST));
    }
}

// covers: RMG-AIM-020, RMG-AIM-021
/// A finished map's travels: the playing colours that have a main town start there; the guards
/// are the creatures' AI value times the count; every mine, treasure and town with its times,
/// an owned town its owner's at once; a treasure is worth its generator's value, a dwelling
/// its creature's week, creatures their AI value, a Seer's two thirds of it, a tent nothing, one
/// without a price nothing.
#[test]
fn a_finished_maps_starts_and_places_are_read() {
    let mut world = World::new(&["........"; 8]);
    let red = world.put((98, 7), [0, 1, 0]);
    let blue = world.put((98, 7), [7, 1, 0]);
    let free = world.put((98, 7), [3, 7, 0]);
    let wood = world.put((53, 0), [2, 1, 0]);
    let fire = |world: &mut World, x| world.put((12, 0), [x, 4, 0]);
    let fires = [0, 1, 2, 3, 4].map(|x| fire(&mut world, x));
    let dwelling = world.put((17, 1), [5, 4, 0]);
    let monster = world.put((54, 0), [7, 7, 0]);
    let creature = |count| Reward::Creature { creature: 1, count };
    let plain = |k| (fires[k], k, Content::Plain(GeneratorKind::Plain));
    let map = finished(
        world,
        vec![(red, 0), (blue, 1), (free, -1)],
        // The last a mine that is no object, as the monster below.
        vec![wood, usize::MAX],
        vec![
            plain(0),
            plain(1),
            (fires[2], 0, Content::Pandora(creature(3))),
            (
                fires[3],
                0,
                Content::Seer {
                    hut: 0,
                    reward: creature(6),
                },
            ),
            (fires[4], 0, Content::Tent { value: 5_000 }),
            (dwelling, 1, Content::Plain(GeneratorKind::Dwelling)),
        ],
        vec![(monster, 60), (usize::MAX, 60)],
    );
    let pace = Pace::default();
    let travels = Travels::new(&map, &pace);
    let start = |colour, x: usize| Start {
        colour,
        side: colour,
        zone: 0,
        cell: 8 + x,
        home: 4,
    };
    assert_eq!(travels.starts, [start(0, 0), start(1, 7)]);
    let asked = map.settings;
    assert_eq!(
        travels.players,
        usize::from(asked.players + asked.computers)
    );
    let prizes: Vec<Prize> = travels.sites.iter().map(|s| s.prize).collect();
    let mut expected = vec![Prize::Mine(0)];
    expected.extend([2_000, 0, 3_000, 4_000, 0, 800].map(Prize::Treasure));
    expected.extend([Prize::Town; 3]);
    assert_eq!(prizes, expected);
    assert_eq!(travels.sites[0].times, [200, 500]);
    assert_eq!(travels.sites[0].cell, 10);
    assert_eq!(travels.sites[7].times, [0, 700]);
    assert_eq!(travels.sites[8].times, [700, 0]);
    // The monster in the corner: 60 of the first creature, 6 000, a week, then a step.
    assert_eq!(travels.times[0][63], 7 * DAY + 100);
    assert_eq!([travels.enemy(0), travels.enemy(1)], [700, 700]);

    let measure = BalanceMeasure::new(&map, &Fairness::default());
    assert_eq!(measure, BalanceMeasure::of(&travels, &Fairness::default()));
    assert_eq!(measure.get(BalanceObjective::Shut), 0);

    let mut allied = map;
    allied.teams = Teams {
        count: 1,
        of: [0; COLOURS],
    };
    let travels = Travels::new(&allied, &pace);
    let sides: Vec<usize> = travels.starts.iter().map(|s| s.side).collect();
    assert_eq!(sides, [0, 0]);
    assert_eq!(travels.enemy(0), NEVER);
}

/// Travels of starts on the cells 0, 1, … of the sides given, who stand on each other's towns
/// at `towns` (per start), and the places `sites`.
fn travels(sides: &[usize], towns: &[&[u32]], sites: &[(Prize, &[u32])]) -> Travels {
    Travels {
        players: sides.len(),
        starts: sides
            .iter()
            .enumerate()
            .map(|(colour, &side)| Start {
                colour,
                side,
                zone: 0,
                cell: colour,
                home: 2,
            })
            .collect(),
        times: towns.iter().map(|t| t.to_vec()).collect(),
        sites: sites
            .iter()
            .map(|&(prize, times)| Site {
                object: 0,
                prize,
                cell: 0,
                times: times.to_vec(),
            })
            .collect(),
    }
}

const FAR: u32 = 28 * DAY;

// covers: RMG-AIM-021, RMG-AIM-022, RMG-AIM-023
/// A place is its first start's, shared with one less than a day behind by how little it is; what
/// it is worth falls evenly to nothing at the horizon; a place nobody reaches is nobody's.
#[test]
fn places_go_to_the_start_that_is_there_first() {
    let judged = travels(
        &[0, 1],
        &[&[0, FAR], &[FAR, 0]],
        &[
            (Prize::Treasure(1_000), &[0, 5 * DAY]),
            (Prize::Treasure(4_000), &[14 * DAY, 14 * DAY]),
            (Prize::Treasure(9_000), &[NEVER, NEVER]),
            (Prize::Treasure(9_000), &[NEVER, FAR]),
            (Prize::Mine(0), &[7 * DAY, 7 * DAY + DAY / 2]),
            (Prize::Mine(6), &[NEVER, 14 * DAY]),
            (Prize::Town, &[0, FAR]),
            (Prize::Town, &[FAR, 0]),
            (Prize::Town, &[21 * DAY, 20 * DAY]),
        ],
    );
    let measure = BalanceMeasure::of(&judged, &Fairness::default());
    let got = |k: usize| {
        let s = &measure.starts[k];
        [s.treasure, s.mines, s.towns]
    };
    // 1 000 whole and half of 4 000 at half time; two thirds of 500 for three weeks of four; a
    // town.
    assert_eq!(got(0), [2_000_000, 250_000, 1_000]);
    // A third of 500 for 20.5 days of 28, 1 000 for half; a town and one 8 days of 28.
    assert_eq!(got(1), [1_000_000, 622_023, 1_285]);
    assert_eq!(measure.scores[..3], [5_000, 5_981, 2_218]);
    let blunt = Fairness {
        contest: 0,
        horizon: 0,
        ..Fairness::default()
    };
    assert_eq!(BalanceMeasure::of(&judged, &blunt).scores[..3], [0; 3]);
}

// covers: RMG-AIM-024
/// The first wood and the first ore count half each, whole at once and nothing after a week; no
/// other mine does.
#[test]
fn wood_and_ore_are_wanted_in_the_first_week() {
    let judged = travels(
        &[0, 1],
        &[&[0, FAR], &[FAR, 0]],
        &[
            (Prize::Mine(0), &[0, 7 * DAY]),
            (Prize::Mine(0), &[DAY, 0]),
            (Prize::Mine(2), &[7 * DAY / 2, NEVER]),
            (Prize::Mine(1), &[NEVER, 0]),
            (Prize::Town, &[0, 0]),
        ],
    );
    let measure = BalanceMeasure::of(&judged, &Fairness::default());
    let basics: Vec<u64> = measure.starts.iter().map(|s| s.basics).collect();
    assert_eq!(basics, [7_500, 5_000]);
    assert_eq!(measure.get(BalanceObjective::Basics), 3_333);
}

// covers: RMG-AIM-025, RMG-AIM-026, RMG-AIM-027
/// The first enemy at each start's town, compared; the nearest pair against a week; a start no
/// enemy reaches and that reaches none is shut in, and a player without a start counts as one.
#[test]
fn enemies_come_at_their_times() {
    let score = |towns: &[&[u32]]| {
        let sides: Vec<usize> = (0..towns.len()).collect();
        let measure = BalanceMeasure::of(&travels(&sides, towns, &[]), &Fairness::default());
        let [.., rush, close, shut] = measure.scores;
        [rush, close, shut]
    };
    // Red is at blue's in 14 days, blue at red's in 7.
    assert_eq!(score(&[&[0, 14 * DAY], &[7 * DAY, 0]]), [5_000, 0, 0]);
    // Two of three a day and a half apart, the third far off.
    let close = 3 * DAY / 2;
    let three: [&[u32]; 3] = [&[0, close, NEVER], &[close, 0, NEVER], &[NEVER, NEVER, 0]];
    assert_eq!(score(&three), [9_464, 7_857, 3_333]);
    // Who reaches an enemy that never reaches it is not shut in.
    assert_eq!(score(&[&[0, 7 * DAY], &[NEVER, 0]]), [7_500, 0, 0]);
    assert_eq!(score(&[&[0, FAR], &[FAR, 0]]), [0, 0, WORST]);
    assert_eq!(score(&[&[0]]), [0; 3]);
    assert_eq!(score(&[]), [0; 3]);
    // Four asked for, one of them without a start.
    let all: &[u32] = &[0; 3];
    let mut missing = travels(&[0, 1, 2], &[all; 3], &[]);
    missing.players = 4;
    let measure = BalanceMeasure::of(&missing, &Fairness::default());
    assert_eq!(measure.get(BalanceObjective::Shut), 2_500);
}

// covers: RMG-AIM-028
/// Allies are one side: its members' mean is compared, and no ally is an enemy. The total is the
/// weighted mean of the scores.
#[test]
fn allies_are_compared_as_one() {
    let all = [0, 2 * DAY, 9 * DAY];
    let towns: [&[u32]; 3] = [&all, &[2 * DAY, 0, 9 * DAY], &[9 * DAY, 9 * DAY, 0]];
    let sites: [(Prize, &[u32]); 3] = [
        (Prize::Treasure(3_000), &[0, NEVER, NEVER]),
        (Prize::Treasure(1_000), &[NEVER, 0, NEVER]),
        (Prize::Treasure(2_000), &[NEVER, NEVER, 0]),
    ];
    let judge =
        |sides: &[usize]| BalanceMeasure::of(&travels(sides, &towns, &sites), &Fairness::default());
    let alone = judge(&[0, 1, 2]);
    assert_eq!(alone.scores, [6_667, 0, 0, 0, 7_778, 7_143, 0]);
    let allied = judge(&[4, 4, 2]);
    assert_eq!(allied.scores, [0; 7]);
    let one = judge(&[1, 1, 1]);
    assert_eq!(one.scores, [0; 7]);
    assert_eq!(alone.total(&Fairness::default().weights), 2_669);
    assert_eq!(alone.total(&[0, 0, 0, 0, 1, 0, 0]), 7_778);
    assert_eq!(alone.total(&[0; 7]), 0);
}

// covers: RMG-AIM-021, RMG-AIM-022, RMG-AIM-023, RMG-AIM-024, RMG-AIM-025, RMG-AIM-026, RMG-AIM-027
/// The objectives in their order, each with its name.
#[test]
fn the_objectives_have_their_names() {
    let names = BalanceObjective::ALL.map(BalanceObjective::name);
    assert_eq!(
        names,
        [
            "treasure", "mines", "towns", "basics", "rush", "close", "shut"
        ]
    );
    for (k, objective) in BalanceObjective::ALL.into_iter().enumerate() {
        assert_eq!(objective as usize, k);
    }
}
