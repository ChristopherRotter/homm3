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
    assert_eq!(place(&mut army, 0, (2, 3)), Some((2, 3)));
    assert_eq!(place(&mut army, 0, (1, 3)), None);
    assert_eq!(army[0], Some((1, 4)));
    // Its own index taken by another creature: the first empty slot.
    let mut army = [None; SLOTS];
    army[0] = Some((1, 1));
    assert_eq!(place(&mut army, 0, (2, 3)), None);
    assert_eq!(army[1], Some((2, 3)));
}
