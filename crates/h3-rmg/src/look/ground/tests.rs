//! The look's statistics on small levels drawn in letters (RMG-AIM-040, -041 and -043 to -046), each
//! number counted by hand, and a finished map's scene.

use alloc::string::String;

use super::*;
use crate::objects::tests::{line, settings};
use crate::part::ObjectTemplate;
use crate::settings::MapFormat;

/// A level drawn in letters: `.` and `,` two lands, `~` water, `#` rock, `=` a road on land; `T` and
/// `P` an obstacle of one cell each, two pictures; the same digit one obstacle; `G` a guard, `t` a
/// treasure, `M` a mine, all on land.
fn level(rows: &[&str]) -> (usize, LookLevel) {
    let mut out = LookLevel::default();
    let mut digits = BTreeMap::new();
    for (i, c) in rows.iter().flat_map(|r| r.chars()).enumerate() {
        out.land.push(match c {
            ',' => 1,
            '~' => WATER,
            '#' => ROCK,
            _ => 0,
        });
        out.zone.push(u8::from(i % rows.len() > 2));
        out.road.push(c == '=');
        let (class, picture) = match c {
            'T' => (155, 1),
            'P' => (155, 2),
            '0'..='9' => (134, 3),
            'G' => (54, 4),
            't' => (79, 5),
            'M' => (53, 6),
            _ => continue,
        };
        let things = &mut out.things;
        let mut thing = || {
            things.push(LookThing {
                kind: LookKind::of(class),
                picture,
                entrance: (class < 100).then_some(i as u32),
            });
            things.len() as u32 - 1
        };
        let number = match c.is_ascii_digit() {
            true => *digits.entry(c).or_insert_with(thing),
            false => thing(),
        };
        out.on.push((i as u32, number));
    }
    (rows.len(), out)
}

/// Its statistics, as the surface's.
fn measured(rows: &[&str]) -> impl Fn(LookStatistic) -> Option<u32> {
    let (n, level) = level(rows);
    let values = Ground::measure(n, &level, true);
    move |s| values[s as usize]
}

// covers: RMG-AIM-040
/// The classes' kinds: step 13's scenery, the monsters, what a hero goes for, the rest.
#[test]
fn a_class_is_of_a_kind() {
    let of = |classes: &[u32], kind| assert!(classes.iter().all(|&c| LookKind::of(c) == kind));
    of(&[114, 134, 155, 161, 165, 211], LookKind::Obstacle);
    of(&[54, 71, 75, 162, 164], LookKind::Guard);
    of(&[5, 6, 79, 93, 101, 16, 83, 113], LookKind::Goal);
    of(
        &[
            8, 10, 17, 20, 43, 45, 53, 77, 87, 98, 103, 212, 216, 218, 220,
        ],
        LookKind::Other,
    );
}

// covers: RMG-AIM-041
/// Walls are land under obstacles, and rock; density counts the land's alone. The ground's width by
/// its open squares; another object's cell is open ground.
#[test]
fn walls_leave_the_ground_its_width() {
    let open = measured(&["....", ".t..", "....", "...."]);
    assert_eq!(open(LookStatistic::Density), Some(0));
    assert_eq!(open(LookStatistic::Width2), Some(5_625), "9 of 16");
    assert_eq!(open(LookStatistic::Width3), Some(2_500), "4 of 16");
    assert_eq!(open(LookStatistic::Width7), Some(0));
    assert_eq!(open(LookStatistic::Widest), Some(4));
    let walled = measured(&["...#", ".T.#", "...#", "~~~#"]);
    assert_eq!(walled(LookStatistic::Density), Some(1_111), "1 of 9");
    assert_eq!(walled(LookStatistic::Width2), Some(0));
    assert_eq!(walled(LookStatistic::Widest), Some(1));
    let none = measured(&["~~~"; 3]);
    assert_eq!(none(LookStatistic::Density), None, "no land");
    assert_eq!(none(LookStatistic::Widest), None);
    assert_eq!(none(LookStatistic::Pockets), None);
    let wide = measured(&["......."; 7]);
    assert_eq!(wide(LookStatistic::Width7), Some(204), "1 of 49");
}

// covers: RMG-AIM-041
/// Open ground in parts of under forty cells is cut off; cells touching by a corner are one part.
#[test]
fn small_parts_of_the_ground_are_pockets() {
    let mut rows = ["TTTTTTTT"; 8];
    rows[0] = ".TTTTTTT";
    rows[1] = "T.TTTTTT";
    assert_eq!(measured(&rows)(LookStatistic::Pockets), Some(10_000));
    let large = [
        "........", "........", "........", "........", "........", "TTTTTTTT", "T..TT..T",
        "TTTTTTTT",
    ];
    // 40 cells joined, twice two cut off.
    assert_eq!(measured(&large)(LookStatistic::Pockets), Some(909));
}

// covers: RMG-AIM-041
/// The windows' extremes: of two windows of land the bare one is the sparsest and least broken, the
/// one with an obstacle in the open the most broken; a window with too little land does not count.
#[test]
fn a_spoiled_window_shows() {
    let mut rows: Vec<String> = (0..24).map(|_| ".".repeat(12) + &"~".repeat(12)).collect();
    rows[5] = String::from("....T..00...") + &"~".repeat(12);
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let m = measured(&rows);
    assert_eq!(m(LookStatistic::Sparsest), Some(0));
    assert_eq!(m(LookStatistic::LeastBroken), Some(0));
    // Four sides and six, over 144 cells.
    assert_eq!(m(LookStatistic::MostBroken), Some(694));
    let small = measured(&["...."; 4]);
    assert_eq!(small(LookStatistic::Sparsest), None);
    assert_eq!(small(LookStatistic::MostBroken), None);
}

// covers: RMG-AIM-042
/// The borders between the zones, and those between two lands: water ends them.
#[test]
fn the_borders_are_the_zones_and_the_lands() {
    let m = measured(&["......", ".,....", "......", "~~~~~~", "......", "......"]);
    assert_eq!(m(LookStatistic::ZonesTeeth), None, "a straight border");
    assert_eq!(m(LookStatistic::LandsTurns), Some(10_000));
    assert_eq!(m(LookStatistic::LandsTeeth), Some(10_000));
}

// covers: RMG-AIM-043
/// The obstacles on land: their number, how much of them is of one cell, how often two on one land are
/// drawn alike. One in the water counts for nothing.
#[test]
fn obstacles_are_counted_by_their_pictures() {
    let (n, mut l) = level(&["TTP.", "00..", "00..", "...~"]);
    l.things.push(LookThing {
        kind: LookKind::Obstacle,
        picture: 1,
        entrance: None,
    });
    let reef = l.things.len() as u32 - 1;
    l.on.push((15, reef));
    // One without a cell.
    l.things.push(l.things[0]);
    let of = |l: &LookLevel, s: LookStatistic| Ground::measure(n, l, true)[s as usize];
    assert_eq!(of(&l, LookStatistic::Obstacles), Some(2_667), "4 on 15");
    assert_eq!(of(&l, LookStatistic::SmallObstacles), Some(4_286), "3 of 7");
    // Of twelve pairs the two of the first picture.
    assert_eq!(of(&l, LookStatistic::SamePicture), Some(1_667));
    // On another land the two are no pair.
    l.land[1] = 1;
    assert_eq!(of(&l, LookStatistic::SamePicture), Some(0));
    let one = measured(&["T..", "...", "..."]);
    assert_eq!(one(LookStatistic::SamePicture), None, "no pair");
    assert_eq!(measured(&["..."; 3])(LookStatistic::SmallObstacles), None);
}

// covers: RMG-AIM-044
/// An object is backed with a wall beside one of its cells; a guard is alone without another object
/// beside it, whatever walls there are.
#[test]
fn objects_lean_on_walls_and_guards_on_objects() {
    let m = measured(&["Gt...", ".....", "T.G..", "....M", "....."]);
    // The guard beside the treasure has company, the other is alone; none of the four at a wall.
    assert_eq!(m(LookStatistic::LoneGuards), Some(5_000));
    assert_eq!(m(LookStatistic::Backed), Some(0));
    let m = measured(&["Gt...", ".....", ".TG..", "....M", "....."]);
    assert_eq!(m(LookStatistic::Backed), Some(2_500));
    let none = measured(&["T.."; 3]);
    assert_eq!(none(LookStatistic::Backed), None);
    assert_eq!(none(LookStatistic::LoneGuards), None);
}

// covers: RMG-AIM-045
/// The roads: how much of them ends, how much bends, how far the median goal is from one.
#[test]
fn roads_end_bend_and_lead_to_goals() {
    let m = measured(&["t.....", ".==...", "..=...", "..===.", ".....t", "t....t"]);
    assert_eq!(m(LookStatistic::Roads), Some(1_667), "6 on 36");
    // Its last cell (the first touches the cell behind the corner too), and the two corners.
    assert_eq!(m(LookStatistic::RoadEnds), Some(1_667));
    assert_eq!(m(LookStatistic::RoadBends), Some(3_333));
    // At 1, 1, 2 and 2 cells: the third of the four.
    assert_eq!(m(LookStatistic::GoalsToRoad), Some(2));
    let none = measured(&["t..", "...", "..."]);
    assert_eq!(none(LookStatistic::Roads), Some(0));
    assert_eq!(none(LookStatistic::RoadEnds), None);
    assert_eq!(none(LookStatistic::GoalsToRoad), None);
    assert_eq!(measured(&["==="; 3])(LookStatistic::GoalsToRoad), None);
}

// covers: RMG-AIM-046
/// The sea: its share, its coast's teeth and straight runs, and the rim; a pond has no coast, the
/// underground no sea.
#[test]
fn the_sea_has_a_coast_and_a_rim() {
    let rows = [
        "~~~~~~~~", ".......~", "...~...~", ".......~", ".......~", ".......~", "~......~",
        "~~.....~",
    ];
    let m = measured(&rows);
    assert_eq!(m(LookStatistic::Sea), Some(2_969), "19 of 64");
    // The pond's four sides; the three turns in the corner below and the one above are none.
    assert_eq!(m(LookStatistic::CoastTeeth), Some(5_000), "4 of 8");
    // The runs of seven along the top and down the right, of 22 edges.
    assert_eq!(m(LookStatistic::CoastStraight), Some(6_364));
    // All of the water but the pond is on the edge, land behind it.
    assert_eq!(m(LookStatistic::Rim), Some(6_429), "18 of 28");
    let (n, level) = level(&rows);
    let under = Ground::measure(n, &level, false);
    assert_eq!(under[LookStatistic::Sea as usize], None);
    assert_eq!(under[LookStatistic::Rim as usize], None);
    let mut pond = vec!["..............."; 15];
    pond[7] = ".......~~......";
    let m = measured(&pond);
    assert_eq!(m(LookStatistic::Sea), Some(89));
    assert_eq!(m(LookStatistic::CoastTeeth), None);
}

// covers: RMG-AIM-040
/// A finished map's scene: per level its cells and the objects on them, each once with all its cells
/// and the one it is entered at.
#[test]
fn a_finished_map_is_read_level_by_level() {
    let shape = |class, passable: u64, actions, width| ObjectTemplate {
        passability: passable,
        actions,
        width,
        ..line(class, 0)
    };
    let templates = [
        // Trees two wide, and a mine two wide entered at its left cell.
        shape(155, !0b11, 0, 2),
        shape(53, !0b11, 0b10, 2),
    ];
    let mut objects = Objects::new(&templates, &settings(), MapFormat::SoD, 1);
    let mut cells = Cells::new(36, 2);
    let (trees, mine) = (objects.group(155)[0], objects.group(53)[0]);
    objects.add(&mut cells, mine, [5, 0, 0]);
    objects.add(&mut cells, trees, [1, 1, 1]);
    objects.add(&mut cells, trees, [9, 0, 0]);
    let settings = Settings {
        size: MapSize::Small,
        two_levels: true,
        water: Water::Normal,
        ..crate::tests::settings()
    };
    for (i, c) in cells.cells_mut().iter_mut().enumerate() {
        c.tile = (c.tile & !0x3F) | u32::from(i % 2 == 0);
        c.mark(3, true);
    }
    cells.cells_mut()[36].tile |= 2 << 26;
    let scene = LookScene::new(&settings, &cells, &objects);
    assert_eq!((scene.size, scene.water), (MapSize::Small, Water::Normal));
    let [surface, under] = scene.levels.as_slice() else {
        panic!("two levels")
    };
    assert_eq!(surface.land[..3], [1, 0, 1]);
    assert!(surface.zone.iter().all(|&z| z == 3));
    assert_eq!(surface.road.iter().position(|&r| r), Some(36));
    let thing = |kind, picture, entrance| LookThing {
        kind,
        picture,
        entrance,
    };
    let expected = [
        thing(LookKind::Other, 1, Some(4)),
        thing(LookKind::Obstacle, 0, None),
    ];
    assert_eq!(surface.things, expected);
    assert_eq!(surface.on, [(4, 0), (5, 0), (8, 1), (9, 1)]);
    assert_eq!(under.things, [thing(LookKind::Obstacle, 0, None)]);
    assert_eq!(under.on, [(36, 0), (37, 0)]);
}
