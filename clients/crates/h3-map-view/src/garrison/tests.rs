use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;

/// A catalogue whose count shows its number.
fn texts() -> Catalogue {
    Catalogue {
        packs: vec![Pack::from_json("en", r#"{ "map.garrison.count": "{{count}}" }"#).unwrap()],
    }
}

fn hidden(shown: &Shown, id: u16) -> bool {
    shown.state(id).hidden
}

#[test]
fn the_bars_ids_are_the_originals() {
    // garrison_bar_hero and garrison_bar_slot (§7.7): the upper bar's from 0x64, the lower's from
    // 0x7C.
    let upper = Bar::Upper.ids();
    assert_eq!(upper.crest, Some(100));
    assert_eq!([upper.portrait, upper.portrait_frame], [122, 123]);
    assert_eq!([upper.slots, upper.counts, upper.frames], [101, 108, 115]);
    let lower = Bar::Lower.ids();
    assert_eq!(lower.crest, None);
    assert_eq!([lower.portrait, lower.portrait_frame], [124, 125]);
    assert_eq!([lower.slots, lower.counts, lower.frames], [126, 133, 140]);
}

#[test]
fn a_town_without_a_garrison_hero_shows_its_crest_and_its_army() {
    let army = [[4, 3], [-1, 0], [6, 0], [7, 12]];
    let mut shown = Shown::default();
    let picture = Picture::Crest(3);
    let facts = Facts {
        picture: &picture,
        army: Some(&army),
    };
    show(Bar::Upper, facts, 2, &texts(), &mut shown);
    assert_eq!(shown.frames.get(&100), Some(&3));
    assert!(!hidden(&shown, 100));
    assert!(hidden(&shown, 122) && hidden(&shown, 123));
    // A stack: its creature + 2 and its count; an empty slot (a creature below 0, a count of 0,
    // past the army) hidden with its count; every frame hidden.
    assert_eq!(shown.frames.get(&101), Some(&6));
    assert_eq!(shown.texts.get(&108).map(String::as_str), Some("3"));
    assert_eq!(shown.frames.get(&104), Some(&9));
    assert_eq!(shown.texts.get(&111).map(String::as_str), Some("12"));
    for slot in [102, 103, 105, 106, 107] {
        assert!(hidden(&shown, slot) && hidden(&shown, slot + 7), "{slot}");
    }
    assert!((115..122).all(|f| hidden(&shown, f)));
}

#[test]
fn a_hero_shows_its_portrait_and_none_shows_nothing() {
    let portrait = Picture::Portrait("HPL002Kn.PCX".into());
    let mut shown = Shown::default();
    let facts = Facts {
        picture: &portrait,
        army: Some(&[[0, 10]]),
    };
    show(Bar::Upper, facts, 2, &texts(), &mut shown);
    assert!(hidden(&shown, 100));
    assert!(!hidden(&shown, 122));
    assert_eq!(
        shown.pictures.get(&122).map(String::as_str),
        Some("HPL002Kn.PCX")
    );
    assert_eq!(shown.frames.get(&101), Some(&2));

    // A neutral town's garrison (no picture): neither the crest nor a portrait.
    let mut shown = Shown::default();
    let none = Facts {
        picture: &Picture::None,
        army: Some(&[]),
    };
    show(Bar::Upper, none, 2, &texts(), &mut shown);
    assert!(hidden(&shown, 100) && hidden(&shown, 122));
}

#[test]
fn the_lower_bar_shows_its_portrait_or_nothing() {
    let portrait = Picture::Portrait("HPL000Kn.PCX".into());
    let mut shown = Shown::default();
    show(
        Bar::Lower,
        Facts {
            picture: &portrait,
            army: Some(&[[1, 5]]),
        },
        2,
        &texts(),
        &mut shown,
    );
    assert!(!hidden(&shown, 124) && hidden(&shown, 125));
    assert_eq!(shown.frames.get(&126), Some(&3));
    assert_eq!(shown.texts.get(&133).map(String::as_str), Some("5"));
    assert!(!shown.states.contains_key(&100));

    // No visitor: no picture, no army; a crest has no item there.
    for picture in [Picture::None, Picture::Crest(1)] {
        let mut shown = Shown::default();
        show(
            Bar::Lower,
            Facts {
                picture: &picture,
                army: None,
            },
            2,
            &texts(),
            &mut shown,
        );
        assert!(hidden(&shown, 124));
        assert!((126..133).all(|s| hidden(&shown, s) && hidden(&shown, s + 7)));
        assert!(shown.frames.is_empty() && shown.texts.is_empty());
    }
}

#[test]
fn the_selection_frames_are_the_place_s_or_split_s() {
    // garrison_bar_draw's selection (E24 M6 T1c1, design-m6 §6.3).
    let army = [[2, 7], [-1, 0], [2, 3], [4, 1], [-1, 0], [-1, 0], [2, 0]];
    let ids = Bar::Lower.ids();
    let frame = |shown: &Shown, slot: u16| !shown.state(ids.frames + slot).hidden;
    let mut shown = Shown::default();
    frames(
        Bar::Lower,
        Some(&army),
        Selection::Place(Some(Place::Slot(2))),
        &mut shown,
    );
    assert!((0..SLOTS).all(|s| frame(&shown, s) == (s == 2)));
    assert!(hidden(&shown, ids.portrait_frame));
    frames(
        Bar::Lower,
        Some(&army),
        Selection::Place(Some(Place::Portrait)),
        &mut shown,
    );
    assert!((0..SLOTS).all(|s| !frame(&shown, s)));
    assert!(!hidden(&shown, ids.portrait_frame));
    frames(Bar::Lower, Some(&army), Selection::Place(None), &mut shown);
    assert!((0..SLOTS).all(|s| !frame(&shown, s)) && hidden(&shown, ids.portrait_frame));
    // Split's mode: the empty slots (a count of 0 too) and the creature's but the place's.
    let split = |place| Selection::Split { creature: 2, place };
    frames(
        Bar::Lower,
        Some(&army),
        split(Some(Place::Slot(0))),
        &mut shown,
    );
    let on: vec::Vec<u16> = (0..SLOTS).filter(|&s| frame(&shown, s)).collect();
    assert_eq!(on, [1, 2, 4, 5, 6]);
    frames(Bar::Lower, Some(&army), split(None), &mut shown);
    let on: vec::Vec<u16> = (0..SLOTS).filter(|&s| frame(&shown, s)).collect();
    assert_eq!(on, [0, 1, 2, 4, 5, 6]);
    // No army: every slot empty.
    frames(Bar::Upper, None, split(None), &mut shown);
    assert!((0..SLOTS).all(|s| !shown.state(Bar::Upper.ids().frames + s).hidden));
}

/// The garrison logic's texts (TCOMMAND's English forms).
fn hint_texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.garrison.hint.select-discarded": "Select {{creature}} (discarded)", "#,
        r#""map.garrison.hint.select-army": "Select {{creature}} (army)", "#,
        r#""map.garrison.hint.select-garrison": "Select {{creature}} (in garrison)", "#,
        r#""map.garrison.hint.select-visiting": "Select {{creature}} (visiting)", "#,
        r#""map.garrison.hint.empty": "Empty", "#,
        r#""map.garrison.hint.view": "View {{creature}}", "#,
        r#""map.garrison.hint.combine": "Combine {{creature}} armies", "#,
        r#""map.garrison.hint.last-combine": "Cannot combine hero's last army", "#,
        r#""map.garrison.hint.split": "Split {{creature}} army", "#,
        r#""map.garrison.hint.split-army": "Split army", "#,
        r#""map.garrison.hint.last-move": "Cannot move last army to garrison", "#,
        r#""map.garrison.hint.move": "Move {{creature}}", "#,
        r#""map.garrison.hint.exchange": "Exchange {{creature}} with {{other}}" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn named(creature: i32, count: i64) -> Named<'static> {
    let (singular, plural) = match creature {
        4 => ("Griffin", "Griffins"),
        _ => ("Swordsman", "Swordsmen"),
    };
    Named {
        creature,
        count,
        singular,
        plural,
    }
}

#[test]
fn the_selects_are_each_dialogs_own_and_an_empty_slot_is_nothing() {
    // town_garrison_hover_other: the flag 1 (the army dialog) or 0 (the town screen); the name by
    // the count.
    let (army, town) = (Hints::army(&hint_texts()), Hints::town(&hint_texts()));
    let one = named(4, 1);
    let three = named(4, 3);
    assert_eq!(
        army.other(Bar::Upper, Some(&one)),
        ("Select Griffin (discarded)".to_string(), Mode::Select)
    );
    assert_eq!(
        army.other(Bar::Lower, Some(&three)),
        ("Select Griffins (army)".to_string(), Mode::Select)
    );
    assert_eq!(
        town.other(Bar::Upper, Some(&three)).0,
        "Select Griffins (in garrison)"
    );
    assert_eq!(
        town.other(Bar::Lower, Some(&one)).0,
        "Select Griffin (visiting)"
    );
    assert_eq!(
        town.other(Bar::Upper, None),
        ("Empty".to_string(), Mode::None)
    );
    // Split's text with and without a stack selected.
    assert_eq!(town.split(Some(&three)), "Split Griffins army");
    assert_eq!(town.split(None), "Split army");
}

#[test]
fn a_selected_stack_views_merges_splits_moves_swaps_or_is_refused() {
    // town_garrison_hover with a stack selected (design-m6 §6.3).
    let hints = Hints::town(&hint_texts());
    let source = named(4, 3);
    let same = named(4, 1);
    let other = named(6, 2);
    let at = |target, split, last| hints.selected(&source, target, split, last);
    assert_eq!(
        at((true, Some(&source)), false, false),
        ("View Griffins".to_string(), Mode::View)
    );
    assert_eq!(
        at((false, Some(&same)), true, true),
        ("Split Griffin army".to_string(), Mode::Split)
    );
    assert_eq!(
        at((false, Some(&same)), false, true),
        ("Cannot combine hero's last army".to_string(), Mode::Refused)
    );
    assert_eq!(
        at((false, Some(&same)), false, false),
        ("Combine Griffin armies".to_string(), Mode::Merge)
    );
    assert_eq!(
        at((false, None), true, true),
        ("Split army".to_string(), Mode::Split)
    );
    assert_eq!(
        at((false, None), false, true),
        (
            "Cannot move last army to garrison".to_string(),
            Mode::Refused
        )
    );
    assert_eq!(
        at((false, None), false, false),
        ("Move Griffins".to_string(), Mode::Move)
    );
    assert_eq!(
        at((false, Some(&other)), true, true),
        ("Exchange Griffins with Swordsmen".to_string(), Mode::Move)
    );
}

#[test]
fn a_selection_frame_names_its_slot() {
    assert_eq!(slot_of(0x73), Some((Bar::Upper, 0)));
    assert_eq!(slot_of(0x79), Some((Bar::Upper, 6)));
    assert_eq!(slot_of(0x8C), Some((Bar::Lower, 0)));
    assert_eq!(slot_of(0x92), Some((Bar::Lower, 6)));
    assert_eq!(slot_of(0x7A), None);
    assert_eq!(slot_of(0x93), None);
}
