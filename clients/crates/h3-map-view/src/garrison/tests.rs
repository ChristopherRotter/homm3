use super::*;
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
    let on: alloc::vec::Vec<u16> = (0..SLOTS).filter(|&s| frame(&shown, s)).collect();
    assert_eq!(on, [1, 2, 4, 5, 6]);
    frames(Bar::Lower, Some(&army), split(None), &mut shown);
    let on: alloc::vec::Vec<u16> = (0..SLOTS).filter(|&s| frame(&shown, s)).collect();
    assert_eq!(on, [0, 1, 2, 4, 5, 6]);
    // No army: every slot empty.
    frames(Bar::Upper, None, split(None), &mut shown);
    assert!((0..SLOTS).all(|s| !shown.state(Bar::Upper.ids().frames + s).hidden));
}
