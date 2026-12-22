//! The Skeleton Transformer's dialog's tests.
use super::*;
use alloc::vec;
use h3_ui::text::pack::Pack;

use crate::town::panel::TownLayout;

fn layout() -> TransformerLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .transformer
}

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.transformer-holding": "Holding Area", "#,
        r#""map.town.transformer-select": "Select {{name}}", "#,
        r#""map.town.transformer-will": "The {{name}} will become {{target}}", "#,
        r#""map.town.transformer-already": "The {{name}} is already a skeleton", "#,
        r#""map.town.transformer-already-many": "The {{name}} are already skeletons", "#,
        r#""map.town.transformer-hint": "hint", "map.town.transformer-help": "help", "#,
        r#""creature.0": "Pikemen", "creature.56": "Skeletons", "creature.26": "Dragon", "#,
        r#""creature.68": "Bone Dragon" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// The original's targets: the Skeleton, the dragons the Bone Dragon.
fn sale() -> Sale {
    Sale {
        into: 56,
        dragons_into: 68,
        dragons: vec![26, 27],
    }
}

/// Pikemen (12), Skeletons (9), a Green Dragon, Pikemen (5) in the first four slots.
fn given() -> [Stack; SLOTS] {
    [
        Some((0, 12)),
        Some((56, 9)),
        Some((26, 1)),
        Some((0, 5)),
        None,
        None,
        None,
    ]
}

fn opened() -> Transformer {
    Transformer::open(&layout(), (given(), sale()), (4, 2), &texts())
}

/// A point on the slot of `side`.
fn on(t: &Transformer, (side, slot): (usize, usize)) -> [i32; 2] {
    let [x, y] = layout().sides[side][slot];
    [t.dialog.place[0] + x + 10, t.dialog.place[1] + y + 10]
}

/// The centre of the item `id`.
fn centre(t: &Transformer, id: u16) -> [i32; 2] {
    let ([x, y], [w, h]) = t.dialog.item(id).and_then(Item::area).unwrap();
    [t.dialog.place[0] + x + w / 2, t.dialog.place[1] + y + h / 2]
}

fn state(t: &Transformer, id: u16) -> State {
    t.shown.state(id)
}

#[test]
fn the_targets_are_the_skeleton_and_for_a_dragon_the_bone_dragon() {
    let sale = sale();
    assert_eq!(sale.target(0), 56);
    assert_eq!(sale.target(27), 68);
    assert_eq!(sale.target(68), 56);
    assert_eq!(slot_ids(1, 6), [140, 141, 142]);
}

#[test]
fn the_dialog_opens_with_the_given_army_and_a_blank_holding_army() {
    let t = opened();
    assert_eq!(t.dialog.place, [100, 67]);
    assert_eq!(t.shown.players.get(&id::BACKGROUND), Some(&4));
    assert_eq!(t.shown.texts[&id::LABELS[0]], "Holding Area");
    assert_eq!(t.status(), "");
    let [count, portrait, frame] = slot_ids(GIVEN, 0);
    assert_eq!(t.shown.texts[&count], "12");
    assert_eq!(t.shown.frames[&portrait], 2);
    assert!(state(&t, frame).hidden);
    // A given empty slot hidden; a holding one its blank portrait.
    let [count, portrait, _] = slot_ids(GIVEN, 4);
    assert!(state(&t, count).hidden && state(&t, portrait).hidden);
    let [count, portrait, _] = slot_ids(HOLDING, 0);
    assert!(!state(&t, portrait).hidden);
    assert_eq!(t.shown.frames[&portrait], 0);
    assert_eq!(t.shown.texts[&count], "");
    // Move all while the given army has creatures; Convert none to convert.
    assert!(!state(&t, id::ALL).disabled);
    assert!(state(&t, id::CONVERT).disabled);
}

#[test]
fn the_hover_hints_each_slot_and_each_enabled_button() {
    let texts = texts();
    let mut t = opened();
    assert!(t.hover(on(&t, (GIVEN, 0)), &texts));
    assert_eq!(t.status(), "Select Pikemen");
    assert!(!t.hover(on(&t, (GIVEN, 0)), &texts));
    assert!(t.hover(on(&t, (HOLDING, 0)), &texts));
    assert_eq!(t.status(), "");
    assert!(t.hover(centre(&t, id::ALL), &texts));
    assert_eq!(t.status(), "hint");
    // A disabled button, the background and outside: nothing.
    assert!(t.hover(centre(&t, id::CONVERT), &texts));
    assert_eq!(t.status(), "");
    assert_eq!(t.button_at([0, 0]), None);
    // A right press's: the disabled one too (E24 M7 T9: recorded, `transformer-right`).
    assert_eq!(t.button_at(centre(&t, id::CONVERT)), None);
    assert_eq!(t.button_under(centre(&t, id::CONVERT)), Some(id::CONVERT));
    assert_eq!(t.slot_at([0, 0]), None);
    // The holding side: a target, the Skeletons their own (one and many).
    t.press((GIVEN, 0));
    t.press((HOLDING, 0));
    t.hover(on(&t, (HOLDING, 0)), &texts);
    assert_eq!(t.status(), "The Pikemen will become Skeletons");
    t.press((GIVEN, 1));
    t.press((HOLDING, 1));
    t.hover(on(&t, (HOLDING, 1)), &texts);
    assert_eq!(t.status(), "The Skeletons are already skeletons");
    t.armies[HOLDING][2] = Some((56, 1));
    t.hover(on(&t, (HOLDING, 2)), &texts);
    assert_eq!(t.status(), "The Skeletons is already a skeleton");
    assert_eq!(
        Transformer::help(id::CANCEL, &texts).as_deref(),
        Some("help")
    );
    assert_eq!(Transformer::help(id::STATUS, &texts), None);
}

#[test]
fn a_press_selects_then_merges_or_swaps() {
    let mut t = opened();
    assert_eq!(t.press((GIVEN, 3)), Pressed::Selected);
    assert!(!state(&t, slot_ids(GIVEN, 3)[2]).hidden);
    // The same creature merged.
    assert_eq!(t.press((GIVEN, 0)), Pressed::Moved);
    assert_eq!(t.armies[GIVEN][0], Some((0, 17)));
    assert_eq!(t.armies[GIVEN][3], None);
    assert!(state(&t, slot_ids(GIVEN, 3)[2]).hidden);
    // A different creature swapped; an empty slot takes the stack.
    t.press((GIVEN, 1));
    t.press((GIVEN, 2));
    assert_eq!(t.armies[GIVEN][1], Some((26, 1)));
    assert_eq!(t.armies[GIVEN][2], Some((56, 9)));
    t.press((GIVEN, 2));
    t.press((HOLDING, 3));
    assert_eq!(t.armies[HOLDING][3], Some((56, 9)));
    // The Skeletons are their own target: nothing to convert.
    assert!(state(&t, id::CONVERT).disabled);
    // Emptied again, a holding slot drawn again is hidden.
    t.press((HOLDING, 3));
    t.press((GIVEN, 2));
    assert!(state(&t, slot_ids(HOLDING, 3)[1]).hidden);
}

#[test]
fn move_all_convert_and_cancel_work_the_armies() {
    let mut t = opened();
    t.armies[HOLDING][1] = Some((56, 1));
    t.move_all();
    // At its own index when empty, else the first of its type, else the first empty.
    assert_eq!(
        t.armies[HOLDING],
        [
            Some((0, 12)),
            Some((56, 10)),
            Some((26, 1)),
            Some((0, 5)),
            None,
            None,
            None
        ]
    );
    assert!(t.armies[GIVEN].iter().all(Option::is_none));
    assert!(state(&t, id::ALL).disabled);
    assert!(!state(&t, id::CONVERT).disabled);
    // Every holding slot drawn again: the empty ones hidden.
    assert!(state(&t, slot_ids(HOLDING, 6)[1]).hidden);
    t.convert();
    assert_eq!(t.armies[HOLDING][0], Some((56, 12)));
    assert_eq!(t.armies[HOLDING][2], Some((68, 1)));
    let back = t.cancel();
    assert_eq!(back[0], Some((56, 12)));
    assert_eq!(back[1], Some((56, 10)));
    assert_eq!(back[2], Some((68, 1)));
}

#[test]
fn a_stack_with_no_room_stays_behind() {
    let mut army = [Some((1, 1)); SLOTS];
    assert_eq!(place(&mut army, 0, (2, 3)), None);
    assert_eq!(place(&mut army, 0, (1, 3)), Some(0));
    assert_eq!(army[0], Some((1, 4)));
    // Its own index taken by another creature: the first empty slot.
    let mut army = [None; SLOTS];
    army[0] = Some((1, 1));
    assert_eq!(place(&mut army, 0, (2, 3)), Some(1));
    assert_eq!(army[1], Some((2, 3)));
    // A side's stack with no room in the other stays, its given slots with it.
    let mut t = opened();
    t.armies[HOLDING] = [Some((99, 1)); SLOTS];
    t.move_all();
    assert_eq!(t.armies[GIVEN], given());
    assert_eq!(t.origins[GIVEN][0], 1);
}

/// `army` after `steps` as the engine makes them (`Transform` by `sale`, the army's `Move` and
/// `Split`).
fn engine(mut army: [Stack; SLOTS], steps: &[Step], sale: &Sale) -> [Stack; SLOTS] {
    for &step in steps {
        match step {
            Step::Transform(k) => {
                let (c, _) = army[usize::from(k)].as_mut().unwrap();
                assert_ne!(sale.target(*c), *c, "a stack its own target transformed");
                *c = sale.target(*c);
            }
            Step::Move { from, to } => {
                let (from, to) = (usize::from(from), usize::from(to));
                assert_ne!(from, to);
                let moved = army[from].unwrap();
                match army[to] {
                    Some((c, n)) if c == moved.0 => {
                        army[to] = Some((c, n + moved.1));
                        army[from] = None;
                    }
                    other => {
                        army[to] = Some(moved);
                        army[from] = other;
                    }
                }
            }
            Step::Split { from, to, count } => {
                let (from, to) = (usize::from(from), usize::from(to));
                let (a, n) = army[from].unwrap();
                let m = army[to].map_or(0, |(c, m)| {
                    assert_eq!(c, a, "a split onto another creature");
                    m
                });
                assert!(count >= 1 && count < n + m, "a split's count out of range");
                army[to] = Some((a, count));
                army[from] = Some((a, n + m - count));
            }
        }
    }
    army
}

/// The engine's army after the dialog's work equals the dialog's Cancel.
fn works(t: &Transformer) -> Vec<Step> {
    let steps = t.work().expect("a work");
    let mut ended = t.clone();
    assert_eq!(engine(given(), &steps, &sale()), ended.cancel());
    steps
}

#[test]
fn no_work_leaves_the_given_army_as_it_was() {
    let mut t = opened();
    assert_eq!(t.work(), None);
    // Moved there and back, or merged and split again the same: nothing.
    t.press((GIVEN, 0));
    t.press((HOLDING, 4));
    t.press((HOLDING, 4));
    t.press((GIVEN, 0));
    assert_eq!(t.work(), None);
    // The Skeletons held: Convert leaves them, Cancel brings them back to their slot.
    t.press((GIVEN, 1));
    t.press((HOLDING, 1));
    t.convert();
    assert_eq!(t.work(), None);
}

#[test]
fn the_work_transforms_in_place_then_gathers_and_places() {
    // The recorded `transformer`: the Pikemen held, the dragon swapped for them, the Skeletons
    // moved, Convert, Cancel: the dragon a Bone Dragon at the Pikemen's slot.
    let mut t = opened();
    t.press((GIVEN, 0));
    t.press((HOLDING, 0));
    t.press((GIVEN, 2));
    t.press((HOLDING, 0));
    t.press((GIVEN, 1));
    t.press((HOLDING, 1));
    t.convert();
    assert_eq!(
        works(&t),
        [Step::Transform(2), Step::Move { from: 2, to: 0 }]
    );
    // Move all, Convert twice (the dragon a Bone Dragon, then a Skeleton): each stack back at
    // its own slot, the dragon's transformed twice.
    let mut t = opened();
    t.move_all();
    t.convert();
    t.convert();
    assert_eq!(
        works(&t),
        [
            Step::Transform(0),
            Step::Transform(2),
            Step::Transform(2),
            Step::Transform(3)
        ]
    );
    // The second Pikemen merged into the first: one move.
    let mut t = opened();
    t.press((GIVEN, 3));
    t.press((GIVEN, 0));
    assert_eq!(works(&t), [Step::Move { from: 3, to: 0 }]);
    // The first Pikemen moved into an empty slot: one move.
    let mut t = opened();
    t.press((GIVEN, 0));
    t.press((GIVEN, 5));
    assert_eq!(works(&t), [Step::Move { from: 0, to: 5 }]);
    // Held at the dragon's index, converted: Cancel merges it into the Skeletons.
    let mut t = opened();
    t.press((GIVEN, 0));
    t.press((HOLDING, 2));
    t.convert();
    assert_eq!(
        works(&t),
        [Step::Transform(0), Step::Move { from: 0, to: 1 }]
    );
}

#[test]
fn the_work_exchanges_two_stacks_of_one_creature_by_a_split() {
    // The two Pikemen exchanged through the holding area: a split (a move would merge them).
    let mut t = opened();
    t.press((GIVEN, 0));
    t.press((HOLDING, 6));
    t.press((GIVEN, 3));
    t.press((GIVEN, 0));
    t.press((HOLDING, 6));
    t.press((GIVEN, 3));
    assert_eq!(t.armies[GIVEN][0], Some((0, 5)));
    assert_eq!(
        works(&t),
        [Step::Split {
            from: 3,
            to: 0,
            count: 5
        }]
    );
    // The Pikemen made Skeletons, then exchanged with the Skeletons: a split after the
    // transformation.
    let mut t = opened();
    t.press((GIVEN, 0));
    t.press((HOLDING, 0));
    t.convert();
    t.press((GIVEN, 1));
    t.press((GIVEN, 0));
    t.press((HOLDING, 0));
    t.press((GIVEN, 1));
    assert_eq!(
        works(&t),
        [
            Step::Transform(0),
            Step::Split {
                from: 1,
                to: 0,
                count: 9
            }
        ]
    );
}
