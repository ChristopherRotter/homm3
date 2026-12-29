use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_protocol::wire::{DamageRoll, KeyTables, RemovableObstacle};
use h3_ui::ui;

use crate::layout::parse_battle;
use crate::ray::Stroke;
use crate::record::tests::{manifest, observation};
use crate::tables::{load, parse};

pub(crate) const TABLE: &str = r#"
[table]
id = "base"
depends = []

[battle]
groups = { moving = 0, mouse_over = 1, standing = 2, hit = 3, defend = 4, death = 5, strike = [11, 12, 13], shoot = [14, 15, 16], breath = [17, 18, 19], move_start = 20, move_end = 21, turn_left = [7, 10], turn_right = [9, 8] }
hero_groups = { standing = 0, idle = 1, defeat = 2, victory = 3, cast = 4 }
flags = ["CmFlagL.def", "CmFlagR.def"]
magic = [{ def = "Heal.def", place = 1, translucent = true }]
heal_sound = "Regener"
hero_pictures = [{ def = "CH00.DEF" }, { def = "CH01.DEF" }]

[[hero]]
key = "orrin"
original = 0
def = "CH00.DEF"
picture = 0

[[hero]]
key = "crag_hack"
original = 102
def = "CH013.DEF"

[[creature]]
key = "pikeman"
original = 0
def = "CPKMAN.DEF"
times = [9000, 575, 500, 115]

[[creature]]
key = "dragon"
original = 26
def = "CBDRGN.DEF"
times = [9000, 575, 500, 115]

[[battlefield]]
key = "grass"
backgrounds = ["CmBkGrDd.pcx", "CmBkGrMt.pcx", "CmBkGrTr.pcx"]

[[battlefield]]
key = "shore"
backgrounds = ["CmBkBch.pcx"]

[[obstacle]]
key = "obstacle_1"
def = "Back.def"
rows = 1
layer = 1

[[obstacle]]
key = "obstacle_2"
def = "Front.def"
rows = 2
layer = 0

[[obstacle]]
key = "obstacle_100"
pcx = "Abs.pcx"
at = [124, 254]
"#;

pub(crate) fn tables() -> Tables {
    load(&[parse(TABLE).unwrap()], "base").unwrap()
}

pub(crate) fn layout() -> BattleLayout {
    parse_battle(include_str!("../../../../layouts/battle.toml")).unwrap()
}

/// The manifest's handles: each table's last key has no entry in [`TABLE`].
pub(crate) fn keys() -> Manifest {
    let list = |keys: &[&str]| keys.iter().map(|k| (*k).to_string()).collect();
    manifest(KeyTables {
        terrains: list(&["base:grass", "base:lava"]),
        battlefields: list(&["base:shore", "base:deck"]),
        creatures: list(&["base:pikeman", "base:dragon", "base:ghost"]),
        hero_types: list(&["base:orrin", "base:crag_hack", "base:sandro"]),
        obstacles: list(&[
            "base:obstacle_1",
            "base:obstacle_2",
            "base:obstacle_100",
            "base:obstacle_9",
        ]),
        ..KeyTables::default()
    })
}

/// A stack with every field but the ones that place it at its defaults.
pub(crate) fn stack(id: u8, side: Side, creature: u16, hex: u8, two_hex: bool) -> Stack {
    Stack {
        id,
        side,
        controller: side,
        slot: id,
        creature,
        hex,
        alive: true,
        count: 10,
        base_count: 10,
        top_hp: 10,
        max_hp: 10,
        attack: 1,
        defense: 1,
        damage_min: 1,
        damage_max: 3,
        speed: 4,
        morale: 0,
        luck: 0,
        shots: 0,
        retaliations: 1,
        retaliations_left: 1,
        regeneration: 0,
        acted: false,
        waited: false,
        retaliated: false,
        defending: false,
        had_morale: false,
        started: false,
        two_hex,
        flies: false,
        shooter: false,
        war_machine: false,
        no_distance_penalty: false,
        shoots_when_adjacent: false,
        native: false,
        created: false,
        clone: false,
        raised: false,
        clone_rounds: 0,
        clone_link: None,
        temporary: 0,
        corpse: 0,
        bound_by: Vec::new(),
        poison: 0,
        start_hp: 10,
        casts_left: 0,
        cast_candidates: 0,
        melee_attack_bonus: 0,
        ranged_attack_bonus: 0,
        damage_roll: DamageRoll::Random {},
        speed_percent: 100,
        effects: Vec::new(),
        unclamped_luck: 0,
        unclamped_morale: 0,
    }
}

fn removable(anchor: u8, hexes: &[u8], kind: Option<u16>) -> RemovableObstacle {
    RemovableObstacle {
        anchor,
        hexes: hexes.to_vec(),
        kind,
    }
}

/// Hex `column` of `row` on the 17-hex rows.
const fn hex(row: u8, column: u8) -> u8 {
    17 * row + column
}

/// The battle of the order test: obstacles of both layers and stacks on rows 1, 3 and 4.
pub(crate) fn battle_view() -> Observation {
    let mut o = observation();
    o.terrain = Some(0);
    o.absolute_obstacle = Some(2);
    o.active = Some(0);
    o.removable_obstacles = vec![
        // Layer 1 in column 0: the layer-1 pass reads columns 1-15 only, so never drawn.
        removable(hex(2, 0), &[hex(2, 0)], Some(0)),
        removable(hex(3, 5), &[hex(3, 5)], Some(0)),
        removable(hex(4, 8), &[hex(4, 8), hex(3, 8)], Some(1)),
        // No type: not drawn.
        removable(hex(6, 6), &[hex(6, 6)], None),
        // Its hexes in the cleared set (an anchor another removal cleared, BAT-QUIRK-3): still
        // listed, so still on the field and drawn (a removed obstacle leaves the list).
        removable(hex(7, 6), &[hex(7, 6), hex(7, 7)], Some(1)),
    ];
    o.obstacles_cleared = vec![hex(7, 6), hex(7, 7)];
    let mut dead = stack(3, Side::Defender, 0, hex(5, 16), false);
    dead.alive = false;
    o.stacks = vec![
        stack(0, Side::Attacker, 0, hex(4, 0), false),
        // Two-hex: the engine's position is the rear hex, drawn from (BAT-GEO-002, protocol v23).
        stack(1, Side::Attacker, 1, hex(4, 9), true),
        stack(2, Side::Defender, 1, hex(3, 16), true),
        dead,
        // Above the layer-1 obstacles' rows: still drawn after them (§4.6 step 1).
        stack(4, Side::Attacker, 0, hex(1, 2), false),
    ];
    o
}

#[test]
fn the_battle_is_drawn_in_the_executables_order() {
    let layout = layout();
    let list = battle(&battle_view(), &keys(), &tables(), &layout).unwrap();
    let creature = |def: &str, row, column, mirrored, outline| Draw::Creature {
        def: def.to_string(),
        group: 2,
        frame: 0,
        anchor: layout.anchor(row, column),
        mirrored,
        outline,
        effect: None,
    };
    // Each stack's count box after it (M3 T4a): beside it, the hexes ahead free.
    let counted = |stack, row, column, [dx, dy]: [i32; 2]| {
        let [x, y] = layout.anchor(row, column);
        Draw::CountBox {
            stack,
            x: x + dx,
            y: y + dy,
            count: 10,
            tint: [0x3F40_0000, 0x3F4C_CCCD],
        }
    };
    let [bx, by] = layout.hex_box(3, 5);
    let [fx, fy] = layout.hex_box(4, 8);
    let [gx, gy] = layout.hex_box(7, 6);
    assert_eq!(
        list,
        [
            Draw::Background {
                picture: "CmBkGrTr.pcx".to_string(),
                x: 0,
                y: 0
            },
            Draw::AbsoluteObstacle {
                picture: "Abs.pcx".to_string(),
                x: 124,
                y: 254
            },
            Draw::Obstacle {
                def: "Back.def".to_string(),
                group: 0,
                frame: 0,
                x: bx,
                y: by
            },
            // Row 1: a stack above the layer-1 obstacle's row, drawn after it all the same.
            creature("CPKMAN.DEF", 1, 2, false, None),
            counted(4, 1, 2, [22, -15]),
            // Row 3: the defender's dragon, from its position (its rear hex).
            creature("CBDRGN.DEF", 3, 16, true, None),
            counted(2, 3, 16, [-52 - 44, -30]),
            // Row 4: the layer-0 obstacle in pass 2, raised by its second row; then the stacks
            // in pass 4, left to right, the attacker's dragon from its rear hex.
            Draw::Obstacle {
                def: "Front.def".to_string(),
                group: 0,
                frame: 0,
                x: fx,
                y: fy - 42
            },
            creature("CPKMAN.DEF", 4, 0, false, Some(0x60)),
            counted(0, 4, 0, [22, -15]),
            creature("CBDRGN.DEF", 4, 9, false, None),
            counted(1, 4, 9, [22 + 44, -15]),
            // Row 7: the layer-0 obstacle whose hexes are in the cleared set.
            Draw::Obstacle {
                def: "Front.def".to_string(),
                group: 0,
                frame: 0,
                x: gx,
                y: gy - 42
            },
        ]
    );
}

#[test]
fn a_count_box_shows_by_its_stack_and_the_hex_ahead() {
    // E17 M3 T4a (§4.3): a box for a living stack standing or under the mouse, not a war
    // machine's; beside the stack when the hex ahead is free, else over it (a stack's hex, a
    // two-hex stack's other hex or a blocked one).
    let layout = layout();
    let mut o = observation();
    o.terrain = Some(0);
    let mut machine = stack(5, Side::Attacker, 0, hex(8, 2), false);
    machine.war_machine = true;
    let mut shown = stack(6, Side::Attacker, 0, hex(9, 2), false);
    shown.count = 1234;
    o.stacks = vec![
        // Ahead of 0 stands 1's other hex (it faces left: its rear on 4/4, its other on 4/3).
        stack(0, Side::Attacker, 0, hex(4, 2), false),
        stack(1, Side::Defender, 1, hex(4, 4), true),
        // Ahead of 2 a blocked hex; ahead of 3 nothing.
        stack(2, Side::Attacker, 0, hex(6, 2), false),
        stack(3, Side::Attacker, 0, hex(7, 2), false),
        machine,
        shown,
    ];
    o.obstacles = vec![hex(6, 3)];
    // 3 strikes (group 11): no box; 6 is under the mouse (group 1): its box.
    let pose = |group, hex| Pose {
        group,
        frame: 0,
        hex,
        offset: [0, 0],
        mirrored: false,
        layer: STANDING,
        boxless: false,
    };
    let moment = Moment {
        poses: [(3, pose(11, hex(7, 2))), (6, pose(1, hex(9, 2)))]
            .into_iter()
            .collect(),
        ..Moment::default()
    };
    let list = battle_at(&o, &moment, &keys(), &tables(), &layout).unwrap();
    let boxes: Vec<_> = list
        .iter()
        .filter_map(|d| match d {
            Draw::CountBox { x, y, count, .. } => Some(([*x, *y], *count)),
            _ => None,
        })
        .collect();
    let at = |row, column, [dx, dy]: [i32; 2]| {
        let [x, y] = layout.anchor(row, column);
        [x + dx, y + dy]
    };
    assert_eq!(
        boxes,
        [
            (at(4, 2, [-15, -15]), 10),
            // The dragon faces left: the hex ahead of its other hex is 4/2, taken.
            (at(4, 4, [-(52 + 44 - 37), -15]), 10),
            (at(6, 2, [-15, -15]), 10),
            (at(9, 2, [22, -15]), 1234),
        ]
    );
    // The moment's counts (E17 M3 T5b: a strike's kills from its end) override the snapshot's;
    // its hues (E17 M3 T7b-2a: a stack's spells) the layout's, its saturation kept.
    let moment = Moment {
        counts: [(1, 7), (6, 1200)].into_iter().collect(),
        hues: [(2, 0x3EAA_B368)].into_iter().collect(),
        ..moment
    };
    let list = battle_at(&o, &moment, &keys(), &tables(), &layout).unwrap();
    let counts: Vec<_> = list
        .iter()
        .filter_map(|d| match d {
            Draw::CountBox {
                stack, count, tint, ..
            } => Some((*stack, *count, *tint)),
            _ => None,
        })
        .collect();
    let plain = layout.count_box.tint;
    let green = [0x3EAA_B368, plain[1]];
    assert_eq!(
        counts,
        [
            (0, 10, plain),
            (1, 7, plain),
            (2, 10, green),
            (6, 1200, plain)
        ]
    );
    // A stack on the field's edge: nothing ahead of hex 0 facing left.
    assert_eq!(ahead(0, false, 0), None);
    assert_eq!(ahead(255, true, 0), None);
    assert_eq!(ahead(3, false, 1), Some(1));
}

#[test]
fn a_count_box_follows_the_moments_stacks() {
    // E17 M3 T5a (§4.3): a stack whose box a walk or a flight hides shows none and leaves its
    // hex free for another's box (0x43E61C); a stack that died since the snapshot (among the
    // corpses) has left its hexes (`stack_death` 0x444400).
    let layout = layout();
    let mut o = observation();
    o.terrain = Some(0);
    o.stacks = vec![
        stack(0, Side::Attacker, 0, hex(4, 2), false),
        stack(1, Side::Attacker, 0, hex(4, 3), false),
    ];
    let boxes = |one: Option<Pose>| {
        let moment = Moment {
            poses: one.map(|p| (1, p)).into_iter().collect(),
            ..Moment::default()
        };
        let list = battle_at(&o, &moment, &keys(), &tables(), &layout).unwrap();
        list.iter()
            .filter_map(|d| match d {
                Draw::CountBox { x, y, .. } => Some([*x, *y]),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let at = |row, column, [dx, dy]: [i32; 2]| {
        let [x, y] = layout.anchor(row, column);
        [x + dx, y + dy]
    };
    let standing = Pose {
        group: 2,
        frame: 0,
        hex: hex(4, 3),
        offset: [0, 0],
        mirrored: false,
        layer: STANDING,
        boxless: false,
    };
    assert_eq!(
        boxes(Some(standing)),
        [at(4, 2, [-15, -15]), at(4, 3, [22, -15])]
    );
    let hidden = Pose {
        boxless: true,
        ..standing
    };
    assert_eq!(boxes(Some(hidden)), [at(4, 2, [22, -15])]);
    let dead = Pose {
        group: 5,
        layer: 1,
        ..standing
    };
    assert!(!dead.holds_hex() && !hidden.holds_hex() && standing.holds_hex());
    assert_eq!(boxes(Some(dead)), [at(4, 2, [22, -15])]);
}

#[test]
fn a_magic_animation_is_drawn_over_its_stacks_count_box() {
    // E17 M3 T5b-2b (§4.3, §7.15): `draw_battle_stack`'s part 0 draws the sprite, the count box
    // (0x43E568) and then the magic animation (0x43E795); the First Aid Tent's heal lies over the
    // patient's box in `machines`.
    let layout = layout();
    let mut o = observation();
    o.terrain = Some(0);
    o.stacks = vec![stack(0, Side::Attacker, 0, hex(4, 2), false)];
    let moment = Moment {
        magic: Some(Magic {
            def: "Heal.def".to_string(),
            frame: 0,
            translucent: true,
            over: vec![(0, [7, 8], false)],
        }),
        ..Moment::default()
    };
    let list = battle_at(&o, &moment, &keys(), &tables(), &layout).unwrap();
    let order: Vec<_> = list
        .iter()
        .filter_map(|d| match d {
            Draw::Creature { .. } => Some("sprite"),
            Draw::CountBox { .. } => Some("box"),
            Draw::Magic { .. } => Some("magic"),
            _ => None,
        })
        .collect();
    assert_eq!(order, ["sprite", "box", "magic"]);
}

#[test]
fn a_stack_takes_its_palette_effect_by_its_spells_else_a_clone_s() {
    // E17 M5 T5b1 (design §7.26, `draw_battle_stack` 0x43E280): the first that applies of a
    // glow or the petrified look (the moment's, by its spells) and a clone's colours (+0x84's
    // 0x800000); none for a stack without either.
    let layout = layout();
    let mut o = observation();
    o.terrain = Some(0);
    let mut clone = stack(1, Side::Attacker, 0, hex(2, 2), false);
    clone.clone = true;
    let mut petrified = clone.clone();
    petrified.id = 2;
    petrified.hex = hex(6, 2);
    o.stacks = vec![
        stack(0, Side::Attacker, 0, hex(4, 2), false),
        clone,
        petrified,
    ];
    let moment = Moment {
        looks: BTreeMap::from([(0, Effect::Bloodlust(3)), (2, Effect::Petrified)]),
        ..Moment::default()
    };
    let list = battle_at(&o, &moment, &keys(), &tables(), &layout).unwrap();
    let effects: Vec<Option<Effect>> = list
        .iter()
        .filter_map(|d| match d {
            Draw::Creature { effect, .. } => Some(*effect),
            _ => None,
        })
        .collect();
    assert_eq!(
        effects,
        [
            Some(Effect::Clone),
            Some(Effect::Bloodlust(3)),
            Some(Effect::Petrified)
        ]
    );
    let plain = battle_at(
        &battle_view(),
        &Moment::default(),
        &keys(),
        &tables(),
        &layout,
    );
    assert!(plain.unwrap().iter().all(|d| !matches!(
        d,
        Draw::Creature {
            effect: Some(_),
            ..
        }
    )));
}

#[test]
fn a_moment_draws_each_stack_in_its_pose() {
    // E17 M2 T4a: the poses of a timeline. In row 4 the Pikemen walk (frame 3 of group 0, moved
    // by their offset) and lose the outline to the active defender; the dragon on 4/9 died: its
    // corpse's layer (T4b-2a) puts it in pass 1, before the layer-0 obstacle of pass 2; the dead
    // defender, with a pose, is drawn as well (its corpse, turned to face right).
    let layout = layout();
    let pose = |group, frame, hex, offset, layer| Pose {
        group,
        frame,
        hex,
        offset,
        mirrored: false,
        layer,
        boxless: false,
    };
    let ray = Ray {
        strokes: vec![Stroke {
            x: 10,
            y: 20,
            lo: -2,
            hi: 2,
            column: true,
        }],
        colours: vec![[1, 2, 3]],
    };
    let moment = Moment {
        poses: [
            (0, pose(0, 3, hex(4, 0), [16, 0], 4)),
            (1, pose(5, 7, hex(4, 9), [0, 0], 1)),
            (3, pose(5, 8, hex(5, 16), [0, 0], 1)),
        ]
        .into_iter()
        .collect(),
        active: Some(2),
        pulse: 3,
        projectile: Some(Projectile {
            def: "PLCBOWX.DEF".to_string(),
            frame: 4,
            at: [100, 50],
            mirrored: true,
        }),
        ray: Some(ray.clone()),
        heroes: [None; 2],
        // E17 M3 T3b: a magic animation over the walking Pikemen (stack 0) and over a stack
        // that is not in the battle.
        magic: Some(Magic {
            def: "Heal.def".to_string(),
            frame: 1,
            translucent: true,
            over: vec![(0, [7, 8], false), (9, [1, 1], true)],
        }),
        spot: None,
        objects: BTreeMap::new(),
        field: None,
        counts: BTreeMap::new(),
        hues: BTreeMap::new(),
        looks: BTreeMap::new(),
        // E17 M3 T6c-1: the mouse marks the walking Pikemen.
        marked: Some(0),
        area: Vec::new(),
        walls: None,
        turrets: [None; 3],
        blast: None,
        bridge: None,
        shake: None,
        shade: BTreeSet::new(),
        overlays: Overlays::default(),
        created: BTreeMap::new(),
        dissolve: None,
    };
    let list = battle_at(&battle_view(), &moment, &keys(), &tables(), &layout).unwrap();
    // E17 M5 T4c2a: the shaded hexes into the background, in hex order, at their boxes' corners.
    let mut shaded = moment.clone();
    shaded.shade = [hex(1, 2), hex(0, 1)].into_iter().collect();
    let shades = battle_at(&battle_view(), &shaded, &keys(), &tables(), &layout).unwrap();
    let cells: Vec<&Draw> = shades
        .iter()
        .filter(|d| matches!(d, Draw::Shade { .. }))
        .collect();
    let cell = |x, y| Draw::Shade {
        picture: "ccellshd.pcx".to_string(),
        x,
        y,
    };
    assert_eq!(cells, [&cell(80, 86), &cell(102, 128)]);
    let first = shades.iter().position(|d| matches!(d, Draw::Shade { .. }));
    assert!(matches!(
        shades[..first.unwrap()],
        [Draw::Background { .. }, Draw::AbsoluteObstacle { .. }]
    ));
    assert_eq!(shades.len(), list.len() + 2);
    // E17 M6 T4c (design §12.16): the grid after the movement shade at every hex's box but the
    // side columns', the blocks of an earlier composition put back (each its hex box's, cut to
    // the battlefield, drawn as that composition drew the background), the cursor shadow's hexes
    // last, in its list's order; all into the background.
    let mut overlaid = moment.clone();
    overlaid.shade = [hex(0, 1)].into_iter().collect();
    overlaid.overlays = Overlays {
        grid: true,
        cursor: vec![hex(10, 3), hex(0, 1)],
        stale: vec![
            Stale {
                hex: hex(10, 2),
                grid: false,
                shade: [hex(10, 2)].into_iter().collect(),
            },
            Stale {
                hex: hex(2, 2),
                grid: true,
                shade: BTreeSet::new(),
            },
        ],
    };
    let drawn = battle_at(&battle_view(), &overlaid, &keys(), &tables(), &layout).unwrap();
    let grid = drawn
        .iter()
        .filter(|d| matches!(d, Draw::Grid { .. }))
        .count();
    assert_eq!(grid, 11 * 15);
    let at = |row, column| layout.hex_box(row, column);
    let grid_cell = |[x, y]: [i32; 2]| Draw::Grid {
        picture: "ccellgrd.pcx".to_string(),
        x,
        y,
    };
    assert_eq!(drawn[2], cell(80, 86));
    assert_eq!(drawn[3], grid_cell(at(0, 1)));
    assert!(!drawn.contains(&grid_cell(at(0, 0))) && !drawn.contains(&grid_cell(at(0, 16))));
    let [x, y] = at(10, 2);
    let Draw::Within { rect, list: inner } = &drawn[3 + grid] else {
        panic!("not a block: {:?}", drawn[3 + grid]);
    };
    assert_eq!(*rect, [x, y, x + 45, (y + 52).min(556)]);
    assert!(y + 52 > 556);
    assert!(matches!(
        inner[..],
        [
            Draw::Background { .. },
            Draw::AbsoluteObstacle { .. },
            Draw::Shade { .. }
        ]
    ));
    let Draw::Within { list: inner, .. } = &drawn[4 + grid] else {
        panic!("not a block");
    };
    assert_eq!(inner.len(), 2 + grid);
    let [cx, cy] = at(10, 3);
    assert_eq!(drawn[5 + grid..7 + grid], [cell(cx, cy), cell(80, 86)]);
    assert_eq!(drawn.len(), list.len() + 1 + grid + 2 + 2);
    // The magic animation right after its stack's sprite, once.
    let walker = list
        .iter()
        .position(|d| {
            matches!(
                d,
                Draw::Creature {
                    group: 0,
                    frame: 3,
                    ..
                }
            )
        })
        .unwrap();
    assert_eq!(
        list[walker + 1],
        Draw::Magic {
            def: "Heal.def".to_string(),
            frame: 1,
            x: 7,
            y: 8,
            mirrored: false,
            translucent: true,
        }
    );
    assert_eq!(
        list.iter()
            .filter(|d| matches!(d, Draw::Magic { .. }))
            .count(),
        1
    );
    // T4b-1: the projectile over everything, then the ray (M3 T1b-1); the outline three idle
    // steps on (§4.2).
    assert_eq!(list.last(), Some(&Draw::Ray(ray)));
    assert_eq!(
        list.iter().rev().nth(1),
        Some(&Draw::Projectile {
            def: "PLCBOWX.DEF".to_string(),
            frame: 4,
            x: 100,
            y: 50,
            mirrored: true,
        })
    );
    assert!(list.iter().any(|d| matches!(
        d,
        Draw::Creature {
            outline: Some(0x65),
            ..
        }
    )));
    // The stack the mouse marks: the mouse's range, three steps on (0x70 + 5).
    assert!(list.iter().any(|d| matches!(
        d,
        Draw::Creature {
            group: 0,
            frame: 3,
            outline: Some(0x75),
            ..
        }
    )));
    // E17 M5 T3b: the stacks an area spell's aim marks take the mouse's outline, the active
    // stack's too.
    let mut aimed = moment.clone();
    aimed.area = vec![2];
    let area = battle_at(&battle_view(), &aimed, &keys(), &tables(), &layout).unwrap();
    assert!(!area.iter().any(|d| matches!(
        d,
        Draw::Creature {
            outline: Some(0x65),
            ..
        }
    )));
    assert_eq!(
        area.iter()
            .filter(|d| matches!(
                d,
                Draw::Creature {
                    outline: Some(0x75),
                    ..
                }
            ))
            .count(),
        2
    );
    let creatures: Vec<(String, u32, u32, [i32; 2], bool)> = list
        .iter()
        .filter_map(|d| match d {
            Draw::Creature {
                def,
                group,
                frame,
                anchor,
                outline,
                ..
            } => Some((def.clone(), *group, *frame, *anchor, outline.is_some())),
            _ => None,
        })
        .collect();
    let [x, y] = layout.anchor(4, 0);
    assert_eq!(
        creatures,
        [
            ("CPKMAN.DEF".to_string(), 2, 0, layout.anchor(1, 2), false),
            ("CBDRGN.DEF".to_string(), 2, 0, layout.anchor(3, 16), true),
            ("CBDRGN.DEF".to_string(), 5, 7, layout.anchor(4, 9), false),
            ("CPKMAN.DEF".to_string(), 0, 3, [x + 16, y], true),
            ("CPKMAN.DEF".to_string(), 5, 8, layout.anchor(5, 16), false),
        ]
    );
    let corpse = list.iter().position(|d| {
        matches!(
            d,
            Draw::Creature {
                group: 5,
                frame: 7,
                ..
            }
        )
    });
    let front = list
        .iter()
        .position(|d| matches!(d, Draw::Obstacle { def, .. } if def == "Front.def"));
    assert!(corpse < front);
}

#[test]
fn a_stack_gone_without_a_corpse_is_not_drawn() {
    // E17 M3 T9d: a sacrificed stack (`anim::GONE`, beyond the passes) is drawn by no pass and
    // not as a flier; the living stack on 4/9 without its pose would be.
    let layout = layout();
    let gone = Pose {
        group: 5,
        frame: 5,
        hex: hex(4, 9),
        offset: [0, 0],
        mirrored: false,
        layer: GONE,
        boxless: false,
    };
    let creatures = |moment: &Moment| {
        battle_at(&battle_view(), moment, &keys(), &tables(), &layout)
            .unwrap()
            .iter()
            .filter(|d| matches!(d, Draw::Creature { .. }))
            .count()
    };
    let moment = Moment {
        poses: [(1, gone)].into_iter().collect(),
        ..Moment::default()
    };
    assert_eq!(creatures(&moment) + 1, creatures(&Moment::default()));
}

#[test]
fn a_magic_animation_at_a_hex_is_drawn_over_everything() {
    // E17 M3 T7c-1 (0x496A10): after the stacks, the flier and the projectile, never mirrored.
    let layout = layout();
    let moment = Moment {
        spot: Some(Spot {
            def: "C13spF.def".to_string(),
            frame: 4,
            translucent: false,
            at: [600, 200],
        }),
        projectile: Some(Projectile {
            def: "PLCBOWX.DEF".to_string(),
            frame: 0,
            at: [100, 50],
            mirrored: false,
        }),
        ..Moment::default()
    };
    let list = battle_at(&battle_view(), &moment, &keys(), &tables(), &layout).unwrap();
    assert_eq!(
        list.last(),
        Some(&Draw::Magic {
            def: "C13spF.def".to_string(),
            frame: 4,
            x: 600,
            y: 200,
            mirrored: false,
            translucent: false,
        })
    );
}

#[test]
fn a_flier_between_its_hexes_is_drawn_over_every_row() {
    // E17 M2 T5a: off its hexes (0x468730) the flier is drawn by itself after the redraw
    // (0x4B4D60): over the lower rows' stacks and obstacles, though its position is row 0.
    let layout = layout();
    let flying = Pose {
        group: 0,
        frame: 2,
        hex: hex(0, 3),
        offset: [5, 90],
        mirrored: false,
        layer: crate::anim::FLYING,
        boxless: true,
    };
    let moment = Moment {
        poses: [(0, flying)].into_iter().collect(),
        ..Moment::default()
    };
    let list = battle_at(&battle_view(), &moment, &keys(), &tables(), &layout).unwrap();
    let [x, y] = layout.anchor(0, 3);
    assert_eq!(
        list.last(),
        Some(&Draw::Creature {
            def: "CPKMAN.DEF".to_string(),
            group: 0,
            frame: 2,
            anchor: [x + 5, y + 90],
            mirrored: false,
            outline: None,
            effect: None,
        })
    );
    let creatures = list
        .iter()
        .filter(|d| matches!(d, Draw::Creature { .. }))
        .count();
    assert_eq!(creatures, 4);
}

#[test]
fn an_empty_battle_draws_nothing() {
    let list = battle(&observation(), &keys(), &tables(), &layout()).unwrap();
    assert_eq!(list, []);
}

#[test]
fn a_special_battlefield_has_its_own_picture() {
    // 0x4646D0 (E17 M3 T2): a special battlefield's picture, whatever the terrain under it; a
    // battle without a terrain or a special battlefield has no background.
    let (tables, layout) = (tables(), layout());
    let background = |terrain, battlefield| {
        let mut o = observation();
        (o.terrain, o.battlefield) = (terrain, battlefield);
        let list = battle(&o, &keys(), &tables, &layout).unwrap();
        list.into_iter().find_map(|d| match d {
            Draw::Background { picture, .. } => Some(picture),
            _ => None,
        })
    };
    assert_eq!(background(Some(0), Some(0)).as_deref(), Some("CmBkBch.pcx"));
    assert_eq!(background(None, Some(0)).as_deref(), Some("CmBkBch.pcx"));
    assert_eq!(background(Some(0), None).as_deref(), Some("CmBkGrTr.pcx"));
    assert_eq!(background(None, None), None);
}

#[test]
fn the_battlefield_s_picture_is_the_variant_the_battle_names() {
    // Protocol v35 (CLT-Q4; E17 M7 T3b1): the variant 0x41ADB0 picks by the battle's surroundings
    // on the adventure map, the third without it; a battlefield of fewer pictures its last.
    let (tables, layout) = (tables(), layout());
    let background = |battlefield, variant| {
        let mut o = observation();
        (o.terrain, o.battlefield, o.background) = (Some(0), battlefield, variant);
        let list = battle(&o, &keys(), &tables, &layout).unwrap();
        list.into_iter().find_map(|d| match d {
            Draw::Background { picture, .. } => Some(picture),
            _ => None,
        })
    };
    assert_eq!(background(None, Some(0)).as_deref(), Some("CmBkGrDd.pcx"));
    assert_eq!(background(None, Some(1)).as_deref(), Some("CmBkGrMt.pcx"));
    assert_eq!(background(None, None).as_deref(), Some("CmBkGrTr.pcx"));
    assert_eq!(background(Some(0), Some(0)).as_deref(), Some("CmBkBch.pcx"));
}

#[test]
fn each_side_s_colour_is_the_one_the_battle_names() {
    // Protocol v35 (CLT-Q6; E17 M7 T3b1): a side's player colour, else red for the attacker and
    // blue for the defender.
    let mut o = observation();
    assert_eq!(players(&o), [0, 1]);
    (o.sides[0].colour, o.sides[1].colour) = (Some(5), None);
    assert_eq!(players(&o), [5, 1]);
    o.sides[1].colour = Some(0);
    assert_eq!(players(&o), [5, 0]);
    // The heroes' flags in them.
    let mut o = battle_view();
    (o.sides[0].hero, o.sides[1].hero) = (led(0), led(1));
    (o.sides[0].colour, o.sides[1].colour) = (Some(3), Some(6));
    let list = battle(&o, &keys(), &tables(), &layout()).unwrap();
    let flags: Vec<u8> = (list.iter())
        .filter_map(|d| match d {
            Draw::Flag { player, .. } => Some(*player),
            _ => None,
        })
        .collect();
    assert_eq!(flags, [3, 6]);
}

#[test]
fn what_the_tables_or_the_manifest_lack_is_an_error() {
    let (tables, layout) = (tables(), layout());
    let run = |change: &dyn Fn(&mut Observation)| {
        let mut o = observation();
        change(&mut o);
        battle(&o, &keys(), &tables, &layout).unwrap_err()
    };
    let key = |k: &str| SceneError::Key(k.to_string());
    assert_eq!(
        run(&|o| o.terrain = Some(2)),
        SceneError::Handle("terrains", 2)
    );
    assert_eq!(run(&|o| o.terrain = Some(1)), key("base:lava"));
    assert_eq!(
        run(&|o| o.battlefield = Some(2)),
        SceneError::Handle("battlefields", 2)
    );
    assert_eq!(run(&|o| o.battlefield = Some(1)), key("base:deck"));
    assert_eq!(
        run(&|o| o.absolute_obstacle = Some(4)),
        SceneError::Handle("obstacles", 4)
    );
    assert_eq!(
        run(&|o| o.absolute_obstacle = Some(3)),
        key("base:obstacle_9")
    );
    assert_eq!(
        run(&|o| o.absolute_obstacle = Some(0)),
        SceneError::Art("base:obstacle_1".to_string())
    );
    assert_eq!(
        run(&|o| o.removable_obstacles = vec![removable(5, &[5], Some(2))]),
        SceneError::Art("base:obstacle_100".to_string())
    );
    assert_eq!(
        run(&|o| o.removable_obstacles = vec![removable(5, &[5], Some(3))]),
        key("base:obstacle_9")
    );
    assert_eq!(
        run(&|o| o.stacks = vec![stack(0, Side::Attacker, 3, 5, false)]),
        SceneError::Handle("creatures", 3)
    );
    assert_eq!(
        run(&|o| o.stacks = vec![stack(0, Side::Attacker, 2, 5, false)]),
        key("base:ghost")
    );
    for (e, shown) in [
        (
            SceneError::Handle("terrains", 2),
            "the manifest's terrains have no handle 2",
        ),
        (key("k"), "the asset tables have no entry for `k`"),
        (
            SceneError::Art("k".to_string()),
            "`k` is not drawn that way",
        ),
    ] {
        assert_eq!(e.to_string(), shown);
    }
}

/// A side's hero of type `hero_type`.
fn led(hero_type: u16) -> Option<h3_protocol::wire::Hero> {
    Some(h3_protocol::wire::Hero {
        hero_type,
        attack: 1,
        defense: 1,
        power: 1,
        knowledge: 1,
        mana: 10,
        max_mana: 10,
        casts: 0,
        commands_ballista: false,
        commands_tent: false,
        commands_catapult: false,
        spell_book: false,
        sex: None,
    })
}

#[test]
fn a_hero_a_map_made_female_is_drawn_so_in_the_client_s_profile() {
    // E17 M7 T3b2, CLT-Q78: the client's profile draws a hero by the sex the map gave it (its
    // class's town's record of `hero_battle_defs` 0x63BD40), the original's by its type's
    // (`battle_load_heroes` 0x463370), for the comparisons with its captures.
    let (tables, layout) = (tables(), layout());
    let mut o = battle_view();
    o.sides[0].hero = led(0).map(|h| h3_protocol::wire::Hero {
        sex: Some(h3_protocol::wire::Sex::Female),
        ..h
    });
    let hero_def = |list: &[Draw]| {
        list.iter().find_map(|d| match d {
            Draw::Hero { def, .. } => Some(def.clone()),
            _ => None,
        })
    };
    let moment = Moment::default();
    let fixed = battle_at(&o, &moment, &keys(), &tables, &layout).unwrap();
    assert_eq!(hero_def(&fixed).as_deref(), Some("CH01.DEF"));
    let original = battle_as(&o, &moment, &keys(), &tables, &layout, Bugs::Original).unwrap();
    assert_eq!(hero_def(&original).as_deref(), Some("CH00.DEF"));
}

#[test]
fn each_hero_and_its_flag_are_drawn_after_the_layer_1_obstacles() {
    // §4.5, 0x494701 (E17 M3 T3a): the left flag and hero, then the right ones, the right hero
    // mirrored; a flag in its player's colours (red, blue: CLT-Q6).
    let (tables, layout) = (tables(), layout());
    let mut o = battle_view();
    o.sides[0].hero = led(0);
    o.sides[1].hero = led(1);
    let flag = |side: usize, frame| Draw::Flag {
        def: ["CmFlagL.def", "CmFlagR.def"][side].to_string(),
        frame,
        x: layout.flag_canvas[side][0],
        y: layout.flag_canvas[side][1],
        palette: "PLAYERS.PAL".to_string(),
        player: u8::try_from(side).unwrap(),
    };
    let hero = |side: usize, group, frame| Draw::Hero {
        def: ["CH00.DEF", "CH013.DEF"][side].to_string(),
        group,
        frame,
        x: layout.hero_canvas[side][0],
        y: layout.hero_canvas[side][1],
        mirrored: side == 1,
    };
    // Without poses: standing, each flag at its start (0x463F29).
    let list = battle(&o, &keys(), &tables, &layout).unwrap();
    let back = list
        .iter()
        .position(|d| matches!(d, Draw::Obstacle { def, .. } if def == "Back.def"))
        .unwrap();
    assert_eq!(
        list[back + 1..back + 5],
        [flag(0, 0), hero(0, 0, 0), flag(1, 3), hero(1, 0, 0)]
    );
    assert!(matches!(list[back + 5], Draw::Creature { .. }));
    // A moment's poses; a side without a hero draws none.
    o.sides[0].hero = None;
    let moment = Moment {
        heroes: [
            None,
            Some(HeroPose {
                group: 1,
                frame: 2,
                flag: 5,
            }),
        ],
        ..Moment::default()
    };
    let list = battle_at(&o, &moment, &keys(), &tables, &layout).unwrap();
    assert_eq!(list[back + 1..back + 3], [flag(1, 5), hero(1, 1, 2)]);
    // E17 M5 T4c2a: before the first turn (behind the tactics phase's message) the flags at their
    // start frames, nothing outlined, marked or shaded; the heroes' poses kept.
    let mut before = Moment {
        active: Some(0),
        marked: Some(2),
        shade: [hex(1, 1)].into_iter().collect(),
        // A computer's first shot begun (E24 L12): undone, its stack standing.
        poses: BTreeMap::from([(
            0,
            Pose {
                group: 14,
                frame: 2,
                hex: hex(1, 1),
                offset: [0, 0],
                mirrored: false,
                layer: STANDING,
                boxless: true,
            },
        )]),
        projectile: Some(Projectile {
            def: "PLCBOWX.DEF".to_string(),
            frame: 0,
            at: [100, 50],
            mirrored: false,
        }),
        ..moment.clone()
    };
    before.before_first_turn();
    assert_eq!((before.active, before.marked), (None, None));
    assert!(before.poses.is_empty() && before.projectile.is_none());
    assert!(before.shade.is_empty());
    assert_eq!(
        before.heroes,
        [
            None,
            Some(HeroPose {
                group: 1,
                frame: 2,
                flag: 3,
            })
        ]
    );
    // A handle the manifest lacks, a key the tables lack.
    o.sides[1].hero = led(3);
    assert_eq!(
        battle(&o, &keys(), &tables, &layout),
        Err(SceneError::Handle("hero types", 3))
    );
    o.sides[1].hero = led(2);
    assert_eq!(
        battle(&o, &keys(), &tables, &layout),
        Err(SceneError::Key("base:sandro".to_string()))
    );
}

#[test]
fn the_panel_draws_its_items_as_the_turn_sets_them() {
    // E17 M3 T6a: the layout's panel, the attacker (red, human) acting, its log's text.
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    let kept = crate::panel::Kept {
        colours: Side::Attacker,
        scroll: false,
    };
    let list = panel(&o, Some(Side::Attacker), kept, "a\nb", &layout);
    let button = |def: &str, frame, x| {
        Draw::Dialog(ui::Draw::Button {
            def: def.to_string(),
            frame,
            x,
            y: 561,
            mirrored: false,
            player: None,
        })
    };
    let scroll = |frame, y| {
        Draw::Dialog(ui::Draw::Button {
            def: "ComSlide.def".to_string(),
            frame,
            x: 624,
            y,
            mirrored: false,
            player: None,
        })
    };
    assert_eq!(
        list,
        [
            Draw::Dialog(ui::Draw::Picture {
                picture: "cbar.pcx".to_string(),
                x: 0,
                y: 556,
                player: Some(ui::PlayerColours {
                    palette: "PLAYERS.PAL".to_string(),
                    player: 0
                }),
                size: Some([800, 44]),
            }),
            // No heroes: no surrender, no retreat, no book.
            button("icm001.def", 2, 54),
            button("icm002.def", 2, 105),
            button("icm003.def", 0, 3),
            button("icm004.def", 0, 156),
            button("icm005.def", 2, 645),
            button("icm006.def", 0, 696),
            button("icm007.def", 0, 747),
            Draw::Dialog(ui::Draw::Text {
                item: layout.log().unwrap().clone(),
                x: 214,
                y: 563,
                text: "a\nb".to_string()
            }),
            scroll(0, 561),
            scroll(2, 580),
        ]
    );
}

#[test]
fn the_tactics_phase_s_panel_shows_until_start_combat_and_takes_its_keys() {
    // E17 M5 T4c2b (design §7.24): Red's phase, then Start Combat at 500 (round 1's turn in the
    // same millisecond): the phase's panel and its two enabled until then, Defend disabled
    // there; the battle's panel after, Defend enabled on Red's turn.
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    o.tactics = Some(h3_protocol::wire::Tactics {
        side: Side::Attacker,
        columns: 3,
    });
    let events = [
        Event::TacticsEnded {},
        Event::RoundStarted { round: 1 },
        Event::TurnStarted { stack: 0 },
    ];
    let panels = Panels::new(&o, &events, Vec::new());
    let started = [(500, 0)];
    // One turn after the opening's: round 1's, the phase over.
    assert_eq!(panels.turns().len(), 1);
    assert!(panels.turns()[0].tactics.is_none());
    let enabled = |t, id| panels.enabled(&o, &started, t, &layout, id);
    assert!(panels.now(&o, &started, 499).tactics.is_some());
    assert!(panels.now(&o, &started, 500).tactics.is_none());
    assert!(enabled(0, crate::panel::NEXT_CREATURE) && enabled(499, crate::panel::START_COMBAT));
    assert!(!enabled(0, crate::panel::DEFEND) && !enabled(0, crate::panel::WAIT));
    assert!(!enabled(500, crate::panel::NEXT_CREATURE) && enabled(500, crate::panel::DEFEND));
    // A button no panel has.
    assert!(!enabled(0, 1));
}

#[test]
fn the_panel_over_time_follows_the_turns_and_the_log() {
    // E17 M3 T6b: stack 0 the attacker's (Red, human), stack 2 the defender's (a computer).
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    let events = [
        Event::TurnStarted { stack: 2 },
        Event::TurnStarted { stack: 0 },
    ];
    let texts = vec![(0, String::new()), (150, "hit".to_string())];
    let panels = Panels::new(&o, &events, texts);
    let started = [(100, 2), (300, 0)];
    let picture = |list: &[Draw]| match &list[0] {
        Draw::Dialog(ui::Draw::Picture { player, .. }) => player.as_ref().map(|p| p.player),
        _ => None,
    };
    let wait = |list: &[Draw]| match &list[6] {
        Draw::Dialog(ui::Draw::Button { frame, .. }) => *frame,
        _ => 9,
    };
    // Red's opening: lit; the computer's turn: dimmed in Red's colours, the log's line shown.
    let opening = panels.at(&o, &started, 0, &layout);
    assert_eq!((picture(&opening), wait(&opening)), (Some(0), 0));
    let computer = panels.at(&o, &started, 200, &layout);
    assert_eq!((picture(&computer), wait(&computer)), (Some(0), 2));
    assert_eq!(panels.text(200), "hit");
    assert!(matches!(&computer[8], Draw::Dialog(ui::Draw::Text { text, .. }) if text == "hit"));
    assert_eq!(wait(&panels.at(&o, &started, 300, &layout)), 0);
    // E17 M3 T6c-2: Wait pressed shows its click frame; a disabled one takes no press.
    let pressed = panels.at_pressed(&o, &started, 300, &layout, "", Some(2009));
    assert_eq!(wait(&pressed), 1);
    let dimmed = panels.at_pressed(&o, &started, 200, &layout, "", Some(2009));
    assert_eq!(wait(&dimmed), 2);
    // More turns started than the events name: the last named; no opening stack: the colours of
    // the defender, whom the panel is built for (0x462D24, E17 M5 T4c2a).
    assert_eq!(
        wait(&panels.at(&o, &[(0, 2), (1, 0), (2, 2)], 5, &layout)),
        0
    );
    o.active = None;
    let none = Panels::new(&o, &[], Vec::new());
    assert_eq!(picture(&none.at(&o, &[], 0, &layout)), Some(1));
    assert_eq!(picture(&none.before(&o, &layout)), Some(1));
    assert_eq!(none.text(0), "");
    // E17 M3 T9b, the reviewer: the scroll buttons take a click once a human's turn enabled them
    // (the opening's own active stack none: Red's turn at 300 is the first).
    let later = Panels::new(&o, &events, Vec::new());
    assert!(later.scrolls(&started, 300));
    assert!(!later.scrolls(&started, 200));
    assert!(!none.scrolls(&[], 0));
    // Red's opening is a human's turn: enabled from the start.
    assert!(panels.scrolls(&started, 0));
    // The log's texts by time: the last of the list shown by then, whatever their order (a
    // shot's line has its start's time).
    let shot = vec![
        (0, String::new()),
        (100, "a".to_string()),
        (50, "b".to_string()),
    ];
    let shot = Panels::new(&o, &[], shot);
    assert_eq!(
        [shot.text(49), shot.text(60), shot.text(120)],
        ["", "b", "b"]
    );
}

#[test]
fn the_panel_follows_each_turns_controller() {
    // E17 M5 T5b2 (R3-1): stack 2 the defender's (a computer), hypnotized by the attacker (Red,
    // human) for its second turn: that turn's panel is Red's and lit; a stack the opening lacks
    // (created, 7: no side by the opening's stacks, the panel as with none) by its controller the
    // timeline names, here the defender's. Controllers past the turns are ignored.
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    let events = [
        Event::TurnStarted { stack: 2 },
        Event::TurnStarted { stack: 2 },
        Event::TurnStarted { stack: 7 },
    ];
    let started = [(100, 2), (200, 2), (300, 7)];
    let wait = |list: &[Draw]| match &list[6] {
        Draw::Dialog(ui::Draw::Button { frame, .. }) => *frame,
        _ => 9,
    };
    let by_opening = Panels::new(&o, &events, Vec::new());
    assert_eq!(
        [150, 250, 350].map(|t| wait(&by_opening.at(&o, &started, t, &layout))),
        [2, 2, 0]
    );
    let controllers = [
        Side::Defender,
        Side::Attacker,
        Side::Defender,
        Side::Attacker,
    ];
    let panels = Panels::new(&o, &events, Vec::new()).with_controllers(&o, &controllers);
    assert_eq!(
        [150, 250, 350].map(|t| wait(&panels.at(&o, &started, t, &layout))),
        [2, 0, 2]
    );
    // Auto Combat's selection reads the same sides.
    let auto = panels.with_auto(&o, Auto::default(), Bugs::Original);
    assert_eq!(wait(&auto.at(&o, &started, 250, &layout)), 0);
}

#[test]
fn a_heros_cast_disables_its_spell_book_for_the_turn() {
    // E17 M3 T7b-1 (the recorded `cast`): from the cast's start, the side's hero has cast this
    // round; the other side's cast leaves this turn's book as it is.
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    o.sides[0].hero = led(0).map(|h| h3_protocol::wire::Hero {
        spell_book: true,
        ..h
    });
    let events = [Event::TurnStarted { stack: 0 }];
    let casts = vec![(150, Side::Defender), (200, Side::Attacker)];
    let panels = Panels::new(&o, &events, Vec::new()).with_casts(casts);
    let started = [(100, 0)];
    let book = |t| match &panels.at(&o, &started, t, &layout)[5] {
        Draw::Dialog(ui::Draw::Button { frame, .. }) => *frame,
        _ => 9,
    };
    assert_eq!([book(100), book(199), book(200)], [0, 0, 2]);
}

#[test]
fn auto_combat_dims_the_panel_and_keeps_its_button_selected_through_the_computers_turns() {
    // E17 M5 T4c1 (design §7.22): Red (stack 0, human) switches Auto Combat on at 50 in its
    // opening turn; a press at 120, in the computer's turn (stack 2, from 100), stops it as Red's
    // next turn starts (300).
    use crate::mouse::track::Input;
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    let events = [
        Event::TurnStarted { stack: 2 },
        Event::TurnStarted { stack: 0 },
    ];
    let started = [(100, 2), (300, 0)];
    let auto = Auto::of(
        &[
            Input::Auto { at: 50, turn: 0 },
            Input::Stop { at: 120, turn: 1 },
        ],
        &[0, 100, 300],
        &[],
    );
    let panels = Panels::new(&o, &events, Vec::new()).with_auto(&o, auto, Bugs::Original);
    let frames = |t| {
        let list = panels.at(&o, &started, t, &layout);
        [4, 6].map(|i| match &list[i] {
            Draw::Dialog(ui::Draw::Button { frame, .. }) => *frame,
            _ => 9,
        })
    };
    // Auto Combat's frame and Wait's: lit, then dimmed with Auto Combat selected (3) from the
    // switch and through the computer's turn, lit and unselected on Red's next turn.
    assert_eq!(frames(49), [0, 0]);
    assert_eq!(frames(50), [3, 2]);
    assert_eq!(frames(200), [3, 2]);
    assert_eq!(frames(300), [0, 0]);
    // T8b2, R5c-7: where the window takes no switch (a seat on a server), the button is disabled
    // on Red's turn and before the first turn.
    let seat = panels.clone().without_switch();
    let frame = |list: Vec<Draw>| match &list[4] {
        Draw::Dialog(ui::Draw::Button { frame, .. }) => *frame,
        _ => 9,
    };
    assert_eq!(frame(seat.at(&o, &started, 0, &layout)), 2);
    assert_eq!(frame(seat.before(&o, &layout)), 2);
    assert_eq!(frame(panels.before(&o, &layout)), 0);
}

#[test]
fn auto_combat_over_a_turn_it_does_not_play_shows_on_in_the_client_s_profile() {
    // E17 M6 T4b1 (design §12.13, CLT-Q45 (1)): switched on at 50 in Red's opening turn; the
    // computer's turn from 100; Red's next (300) a commanded Ballista's, its box off: lit, Auto
    // Combat on. Its click at 350 switches it off. The original's (the comparisons) shows the
    // button unselected throughout that turn (0x47864A); the client's selected until the click.
    use crate::mouse::track::Input;
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    let events = [
        Event::TurnStarted { stack: 2 },
        Event::TurnStarted { stack: 0 },
    ];
    let started = [(100, 2), (300, 0)];
    let inputs = [
        Input::Auto { at: 50, turn: 0 },
        Input::Auto { at: 350, turn: 2 },
    ];
    let auto = Auto::of(&inputs, &[0, 100, 300], &[Some(0), Some(0), None]);
    let frames = |panels: &Panels, t| {
        let list = panels.at(&o, &started, t, &layout);
        [4, 6].map(|i| match &list[i] {
            Draw::Dialog(ui::Draw::Button { frame, .. }) => *frame,
            _ => 9,
        })
    };
    let made = Panels::new(&o, &events, Vec::new());
    let original = made.clone().with_auto(&o, auto.clone(), Bugs::Original);
    let fixed = made.with_auto(&o, auto, Bugs::Fixed);
    for panels in [&original, &fixed] {
        assert_eq!(frames(panels, 50), [3, 2]);
        assert_eq!(frames(panels, 200), [3, 2]);
    }
    // Auto Combat's frame and Wait's on the Ballista's turn: Wait lit in both.
    assert_eq!(frames(&original, 300), [0, 0]);
    assert_eq!(frames(&fixed, 300), [3, 0]);
    assert_eq!(frames(&fixed, 349), [3, 0]);
    assert_eq!(frames(&fixed, 350), [0, 0]);
}

#[test]
fn a_turn_a_human_plays_elsewhere_shows_auto_combat_as_the_player_sets_it() {
    // E24 M8 T10 (MCL-Q178 (b)): Red (stack 0) switches Auto Combat on at 50; Blue's turn from 100
    // (stack 2, a human's elsewhere): Auto Combat's button enabled and selected, the options'
    // enabled, Wait dimmed; switched off at 150 it is unselected at once, and Red's turn lit. The
    // next turn of nobody's keeps what Blue's left.
    use crate::mouse::track::Input;
    let layout = layout();
    let mut o = battle_view();
    o.sides[0].human = true;
    let events = [
        Event::TurnStarted { stack: 2 },
        Event::TurnStarted { stack: 0 },
    ];
    let started = [(100, 2), (300, 0)];
    let inputs = [
        Input::Auto { at: 50, turn: 0 },
        Input::Auto { at: 150, turn: 1 },
    ];
    let auto = Auto::against(&inputs, &[0, 100, 300], (&[], &[false, true]), &[]);
    let panels = (Panels::new(&o, &events, Vec::new()).with_away(Some(Side::Defender))).with_auto(
        &o,
        auto,
        Bugs::Fixed,
    );
    let frames = |t| {
        let list = panels.at(&o, &started, t, &layout);
        [4, 6].map(|i| match &list[i] {
            Draw::Dialog(ui::Draw::Button { frame, .. }) => *frame,
            _ => 9,
        })
    };
    assert_eq!(frames(50), [3, 2]);
    assert_eq!(frames(149), [3, 2]);
    assert_eq!(frames(150), [0, 2]);
    assert_eq!(frames(300), [0, 0]);
    let live = |t| {
        [
            crate::panel::OPTIONS,
            crate::panel::AUTO_COMBAT,
            crate::panel::WAIT,
        ]
        .map(|id| panels.enabled(&o, &started, t, &layout, id))
    };
    assert_eq!(live(149), [true, true, false]);
    assert_eq!(live(300), [true, true, true]);
}

/// The count box's hue under spells (E17 M3 T7b-2a, 0x43E6AA): the executable's f64 and f32
/// arithmetic, checked against it run in floats for every sum of up to 81 signs (all equal); here
/// a few: all positive green, all negative red (0), none or only neutral ones 0.1667, mixes
/// between (r = 1/3, −1/3, 2/3, 1/2, 5/7, −2/5, −79/81).
#[test]
fn a_boxs_hue_follows_its_spells_signs() {
    let hue = |pos: usize, neg: usize, zero: usize| {
        let signs = core::iter::repeat_n(1i8, pos)
            .chain(core::iter::repeat_n(-1, neg))
            .chain(core::iter::repeat_n(0, zero));
        spell_hue(signs)
    };
    assert_eq!(hue(1, 0, 0), 0x3EAA_B368);
    assert_eq!(hue(3, 0, 2), 0x3EAA_B368);
    assert_eq!(hue(0, 1, 0), 0);
    assert_eq!(hue(0, 0, 1), 0x3E2A_B368);
    assert_eq!(hue(1, 1, 0), 0x3E2A_B368);
    assert_eq!(hue(2, 1, 0), 0x3E63_99E0);
    assert_eq!(hue(1, 2, 0), 0x3DE3_99E0);
    assert_eq!(hue(5, 1, 0), 0x3E8E_402C);
    assert_eq!(hue(3, 1, 0), 0x3E80_068E);
    assert_eq!(hue(6, 1, 0), 0x3E92_50A2);
    assert_eq!(hue(3, 7, 0), 0x3DCC_D74A);
    assert_eq!(hue(0, 81, 0), 0);
    assert_eq!(hue(1, 80, 0), 0x3B86_DFED);
}

#[test]
fn spell_objects_go_through_the_obstacles_passes() {
    // E17 M3 T7c-2 (0x494680): a pit (layer 1) before every stack, a Force Field (layer 0, three
    // rows) in its anchor row's pass 2, each at its anchor raised by its rows above, its frame the
    // idle steps' count modulo its frames; the Force Field's hexes keep a count box off them.
    let layout = layout();
    let mut o = observation();
    o.terrain = Some(0);
    o.stacks = vec![stack(0, Side::Attacker, 0, hex(6, 2), false)];
    let object = |def: &str, frames, rows, before_stacks, blocked: Vec<u8>| Object {
        def: def.to_string(),
        frames,
        rows,
        before_stacks,
        blocked,
        owner: None,
    };
    let moment = Moment {
        pulse: 5,
        objects: [
            (
                hex(6, 3),
                object("C15spE10.def", 4, 4, false, vec![hex(6, 3)]),
            ),
            (hex(9, 9), object("C17SPE1.DEF", 1, 1, true, Vec::new())),
        ]
        .into_iter()
        .collect(),
        field: Some(Field {
            def: "C06spF0.def".to_string(),
            frame: 7,
        }),
        ..Moment::default()
    };
    let list = battle_at(&o, &moment, &keys(), &tables(), &layout).unwrap();
    let [px, py] = layout.hex_box(9, 9);
    let [fx, fy] = layout.hex_box(6, 3);
    let pit = list
        .iter()
        .position(|d| {
            *d == Draw::Obstacle {
                def: "C17SPE1.DEF".to_string(),
                group: 0,
                frame: 0,
                x: px,
                y: py,
            }
        })
        .unwrap();
    let field = list
        .iter()
        .position(|d| {
            *d == Draw::Obstacle {
                def: "C15spE10.def".to_string(),
                group: 0,
                frame: 1,
                x: fx,
                y: fy - 3 * 42,
            }
        })
        .unwrap();
    let sprite = list
        .iter()
        .position(|d| matches!(d, Draw::Creature { .. }))
        .unwrap();
    assert!(pit < sprite && field < sprite);
    // The box over its stack: the hex ahead is the Force Field's.
    let [x, y] = layout.anchor(6, 2);
    assert!(
        list.iter()
            .any(|d| matches!(d, Draw::CountBox { x: bx, y: by, .. }
        if [*bx, *by] == [x - 15, y - 15]))
    );
    // Armageddon's frame tiled over the battlefield, last.
    assert_eq!(
        list.last(),
        Some(&Draw::Tiled {
            def: "C06spF0.def".to_string(),
            frame: 7,
            area: layout.mouse.field,
        })
    );
}

#[test]
fn the_drawbridge_s_redraws_show_its_rectangle_alone() {
    // E17 M4 T2c-1 (CLT-Q23): the battle as the screen showed it before, the moment's inside the
    // drawbridge's rectangle (x 365 to 542, y 211 to 380).
    let layout = layout();
    let before = Moment {
        active: Some(1),
        ..Moment::default()
    };
    let moment = Moment {
        bridge: Some(Box::new(before.clone())),
        ..Moment::default()
    };
    let list = battle_at(&battle_view(), &moment, &keys(), &tables(), &layout).unwrap();
    let base = battle_at(&battle_view(), &before, &keys(), &tables(), &layout).unwrap();
    let now = battle_at(
        &battle_view(),
        &Moment::default(),
        &keys(),
        &tables(),
        &layout,
    )
    .unwrap();
    assert_eq!(list[..base.len()], base[..]);
    assert_eq!(
        list.last(),
        Some(&Draw::Within {
            rect: [365, 211, 543, 381],
            list: now,
        })
    );
    assert_eq!(list.len(), base.len() + 1);
}

#[test]
fn created_stacks_are_drawn_and_a_dissolve_measures_its_stacks() {
    // E17 M5 T5a (§7.25): a created stack is drawn as the snapshot's, a reused id's in place of
    // its earlier stack; a dissolve draws the saved battle, then its step of the new one over
    // what it measures: each of its stacks drawn in either picture, its sprite and its count box
    // whatever hides it; Teleport's over the battlefield.
    let layout = layout();
    let mut o = observation();
    o.terrain = Some(0);
    o.stacks = vec![
        stack(0, Side::Attacker, 0, hex(4, 2), false),
        stack(1, Side::Defender, 0, hex(4, 9), false),
    ];
    let made = crate::anim::created_stack(
        (1, Side::Attacker),
        (1, 6, hex(5, 3)),
        crate::anim::Body::default(),
        (false, false),
    );
    let created = Moment {
        created: [
            (1, made),
            (
                2,
                crate::anim::created_stack(
                    (2, Side::Defender),
                    (0, 4, hex(6, 8)),
                    crate::anim::Body::default(),
                    (true, false),
                ),
            ),
        ]
        .into_iter()
        .collect(),
        ..Moment::default()
    };
    let list = battle_at(&o, &created, &keys(), &tables(), &layout).unwrap();
    let creatures = |list: &[Draw]| {
        list.iter()
            .filter(|d| matches!(d, Draw::Creature { .. }))
            .count()
    };
    assert_eq!(creatures(&list), 3);
    let boxes: Vec<u32> = list
        .iter()
        .filter_map(|d| match d {
            Draw::CountBox { count, .. } => Some(*count),
            _ => None,
        })
        .collect();
    assert_eq!(boxes, [10, 6, 4]);
    // Stack 1 gone (the saved picture holds it), stack 2 created: both measured, a sprite and a
    // box each.
    let gone = Pose {
        group: 5,
        frame: 0,
        hex: hex(4, 9),
        offset: [0, 0],
        mirrored: true,
        layer: GONE,
        boxless: false,
    };
    let before = Moment::default();
    let now = Moment {
        poses: [(1, gone)].into_iter().collect(),
        created: [(
            2,
            crate::anim::created_stack(
                (2, Side::Defender),
                (0, 4, hex(6, 8)),
                crate::anim::Body::default(),
                (false, true),
            ),
        )]
        .into_iter()
        .collect(),
        dissolve: Some(Dissolve {
            before: Box::new(before.clone()),
            step: 3,
            area: DissolveArea::Stacks(vec![1, 2, 7]),
            clip: Vec::new(),
            after: None,
        }),
        ..Moment::default()
    };
    let list = battle_at(&o, &now, &keys(), &tables(), &layout).unwrap();
    let Some(Draw::Dissolve {
        step,
        rect,
        measured,
        list: drawn,
        saved: None,
    }) = list.last()
    else {
        panic!("{list:?}");
    };
    assert_eq!((*step, *rect), (3, None));
    assert_eq!(creatures(measured), 2);
    assert_eq!(measured.len(), 4);
    assert_eq!(creatures(drawn), 2);
    assert_eq!(
        &list[..list.len() - 1],
        &battle_at(&o, &before, &keys(), &tables(), &layout).unwrap()[..]
    );
    let teleport = Moment {
        dissolve: Some(Dissolve {
            before: Box::new(before),
            step: 0,
            area: DissolveArea::Battlefield,
            clip: Vec::new(),
            after: None,
        }),
        ..Moment::default()
    };
    let list = battle_at(&o, &teleport, &keys(), &tables(), &layout).unwrap();
    assert!(matches!(
        list.last(),
        Some(Draw::Dissolve { rect: Some(r), measured, .. }) if *r == BATTLEFIELD && measured.is_empty()
    ));
    // A magic animation over a measured stack is measured with it (Sacrifice's victim).
    let magic = Moment {
        magic: Some(Magic {
            def: "SP12_.def".into(),
            frame: 0,
            translucent: false,
            over: vec![(1, [3, 4], false)],
        }),
        ..Moment::default()
    };
    let removed = Moment {
        dissolve: Some(Dissolve {
            before: Box::new(magic),
            step: 0,
            area: DissolveArea::Stacks(vec![0, 1]),
            clip: Vec::new(),
            after: None,
        }),
        ..Moment::default()
    };
    let list = battle_at(&o, &removed, &keys(), &tables(), &layout).unwrap();
    let Some(Draw::Dissolve { measured, .. }) = list.last() else {
        panic!("{list:?}");
    };
    let magics = measured
        .iter()
        .filter(|d| matches!(d, Draw::Magic { .. }))
        .count();
    assert_eq!(magics, 1);
    // A new picture that cannot be drawn (a created Ghost: no asset entry) fails the dissolve.
    let unknown = Moment {
        created: [(
            5,
            crate::anim::created_stack(
                (5, Side::Attacker),
                (2, 3, hex(7, 3)),
                crate::anim::Body::default(),
                (false, false),
            ),
        )]
        .into_iter()
        .collect(),
        dissolve: Some(Dissolve {
            before: Box::new(Moment::default()),
            step: 0,
            area: DissolveArea::Battlefield,
            clip: Vec::new(),
            after: None,
        }),
        ..Moment::default()
    };
    assert!(battle_at(&o, &unknown, &keys(), &tables(), &layout).is_err());
    // A saved picture that cannot be drawn too, and a stack measured in either that cannot.
    let ghost = Moment {
        created: unknown.created.clone(),
        ..Moment::default()
    };
    let fails = |before: &Moment, now: &Moment, area: DissolveArea| {
        let moment = Moment {
            dissolve: Some(Dissolve {
                before: Box::new(before.clone()),
                step: 0,
                area,
                clip: Vec::new(),
                after: None,
            }),
            ..now.clone()
        };
        battle_at(&o, &moment, &keys(), &tables(), &layout).is_err()
    };
    let nothing = Moment::default();
    assert!(fails(&ghost, &nothing, DissolveArea::Battlefield));
    assert!(fails(&ghost, &nothing, DissolveArea::Stacks(vec![5])));
    assert!(fails(&nothing, &ghost, DissolveArea::Stacks(vec![5])));
}

#[test]
fn a_dissolve_from_the_back_buffer_measures_its_clip_and_keeps_the_saved_battle() {
    // E17 M6 T6b2 (CLT-Q67, §7.25): each pose of the clip measured as the saved battle shows the
    // rest (a sprite and a count box each), the saved battle's list kept for the back buffer; at
    // its start the new picture is the battle drawn then (`after`), not the moment's own.
    let layout = layout();
    let mut o = observation();
    o.terrain = Some(0);
    o.stacks = vec![
        stack(0, Side::Attacker, 0, hex(4, 2), false),
        stack(1, Side::Defender, 0, hex(4, 9), false),
    ];
    // Standing's layer (`anim::STANDING`).
    let posed = |frame| Pose {
        group: 13,
        frame,
        hex: hex(4, 2),
        offset: [0, 0],
        mirrored: false,
        layer: 4,
        boxless: false,
    };
    let after = Moment {
        created: [(
            2,
            crate::anim::created_stack(
                (2, Side::Attacker),
                (0, 4, hex(6, 3)),
                crate::anim::Body::default(),
                (false, true),
            ),
        )]
        .into_iter()
        .collect(),
        ..Moment::default()
    };
    let dissolve = |before: &Moment, clip: Vec<(u8, Pose)>| Moment {
        dissolve: Some(Dissolve {
            before: Box::new(before.clone()),
            step: 0,
            area: DissolveArea::Stacks(vec![2]),
            clip,
            after: Some(Box::new(after.clone())),
        }),
        ..Moment::default()
    };
    let before = Moment::default();
    let moment = dissolve(&before, vec![(0, posed(0)), (0, posed(1))]);
    let list = battle_at(&o, &moment, &keys(), &tables(), &layout).unwrap();
    let Some(Draw::Dissolve {
        measured,
        list: drawn,
        saved: Some(saved),
        ..
    }) = list.last()
    else {
        panic!("{list:?}");
    };
    let shown = battle_at(&o, &before, &keys(), &tables(), &layout).unwrap();
    assert_eq!(saved.list, shown);
    assert_eq!(&list[..list.len() - 1], &shown[..]);
    let frames: Vec<u32> = saved
        .clip
        .iter()
        .filter_map(|d| match d {
            Draw::Creature { frame, group, .. } if *group == 13 => Some(*frame),
            _ => None,
        })
        .collect();
    assert_eq!((frames, saved.clip.len()), (vec![0, 1], 4));
    // The created stack, drawn then and shown only later: measured and drawn.
    let boxes = |l: &[Draw]| {
        l.iter()
            .filter(|d| matches!(d, Draw::CountBox { stack: 2, .. }))
            .count()
    };
    assert_eq!((boxes(measured), boxes(drawn)), (1, 1));
    // No clip: no back buffer.
    let list = battle_at(
        &o,
        &dissolve(&before, Vec::new()),
        &keys(),
        &tables(),
        &layout,
    )
    .unwrap();
    assert!(matches!(
        list.last(),
        Some(Draw::Dissolve { saved: None, .. })
    ));
    // A stack its clip measures that cannot be drawn (a created Ghost, gone from the saved
    // battle) fails it.
    let ghost = crate::anim::created_stack(
        (5, Side::Attacker),
        (2, 3, hex(7, 3)),
        crate::anim::Body::default(),
        (false, false),
    );
    let gone = Moment {
        created: [(5, ghost)].into_iter().collect(),
        poses: [(
            5,
            Pose {
                layer: GONE,
                ..posed(0)
            },
        )]
        .into_iter()
        .collect(),
        ..Moment::default()
    };
    assert!(
        battle_at(
            &o,
            &dissolve(&gone, Vec::new()),
            &keys(),
            &tables(),
            &layout
        )
        .is_ok()
    );
    let failing = dissolve(&gone, vec![(5, posed(0))]);
    assert!(battle_at(&o, &failing, &keys(), &tables(), &layout).is_err());
}

#[test]
fn a_record_opening_mid_battle_boxes_a_raised_corpse_and_lays_corpses_as_they_died() {
    // E17 M5 T6b2 (R2-8): whether a stack lives is the timeline's: a corpse of the snapshot
    // raised since shows its box and takes its hex; two corpses on one hex lie in the order they
    // died (the hex's corpse list, 0x4948C7), whatever their ids; a stack gone without a corpse
    // is not drawn.
    let dead = |mut s: Stack, order: u16| {
        (s.alive, s.count, s.corpse) = (false, 0, order);
        s
    };
    let at = hex(4, 5);
    let mut o = observation();
    o.active = None;
    o.stacks = vec![
        dead(stack(0, Side::Attacker, 0, at, false), 2),
        dead(stack(1, Side::Attacker, 1, at, false), 1),
        dead(stack(2, Side::Defender, 0, hex(6, 8), false), 3),
        dead(stack(3, Side::Defender, 1, hex(7, 2), false), u16::MAX),
    ];
    let pose = |hex: u8, mirrored: bool, layer: u8| Pose {
        group: if layer == 1 { 5 } else { 2 },
        frame: 0,
        hex,
        offset: [0, 0],
        mirrored,
        layer,
        boxless: false,
    };
    let moment = Moment {
        poses: [
            (0, pose(at, false, 1)),
            (1, pose(at, false, 1)),
            (2, pose(hex(6, 8), true, STANDING)),
        ]
        .into_iter()
        .collect(),
        counts: [(2, 7)].into_iter().collect(),
        ..Moment::default()
    };
    let t = tables();
    let layout = layout();
    let list = battle_at(&o, &moment, &keys(), &t, &layout).unwrap();
    let def = |key: &str| t.creatures[key].def.clone();
    let creatures: Vec<(String, u32)> = (list.iter())
        .filter_map(|d| match d {
            Draw::Creature { def, group, .. } => Some((def.clone(), *group)),
            _ => None,
        })
        .collect();
    assert_eq!(
        creatures,
        [
            (def("base:dragon"), 5),
            (def("base:pikeman"), 5),
            (def("base:pikeman"), 2)
        ]
    );
    let boxes: Vec<(u8, u32)> = (list.iter())
        .filter_map(|d| match d {
            Draw::CountBox { stack, count, .. } => Some((*stack, *count)),
            _ => None,
        })
        .collect();
    assert_eq!(boxes, [(2, 7)]);
    // The raised stack takes its hex from the boxes; the corpses take none.
    let taken = taken(&o, &moment, &t);
    assert!(taken.contains(&hex(6, 8)) && !taken.contains(&at));
}
