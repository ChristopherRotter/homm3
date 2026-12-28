use super::*;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use h3_ui::text::pack::Pack;

/// A catalogue whose boxes show their records, the hero's name after 334's, 337's, 338's and
/// 339's.
fn texts() -> Catalogue {
    let json = r#"{ "map.cast.fly-boat": "193", "map.cast.afloat": "334 {{hero}}",
        "map.cast.no-water": "335", "map.cast.no-boat": "336", "map.cast.failed": "337 {{hero}}",
        "book.garrison": "685", "aim.cursed": "748", "map.cast.tired": "126",
        "map.cast.no-town": "125", "map.cast.on-land": "136", "map.cast.occupied": "124",
        "map.cast.doors-used": "339 {{hero}}", "map.cast.door-failed": "71",
        "map.cast.scuttle-failed": "338 {{hero}}", "map.cast.cancelled": "732",
        "map.cast.visions": "66" }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

const ALL: [CastBox; 16] = [
    CastBox::FlyBoat,
    CastBox::Afloat,
    CastBox::NoWater,
    CastBox::NoBoat,
    CastBox::Failed,
    CastBox::Garrison,
    CastBox::Cursed,
    CastBox::Tired,
    CastBox::NoTown,
    CastBox::OnLand,
    CastBox::Occupied,
    CastBox::DoorsUsed,
    CastBox::DoorFailed,
    CastBox::ScuttleFailed,
    CastBox::Cancelled,
    CastBox::Visions,
];

#[test]
fn each_box_is_its_record_and_key_and_only_the_failures_are_charged() {
    let records: Vec<u16> = ALL.iter().map(|b| b.record()).collect();
    assert_eq!(
        records,
        [
            193, 334, 335, 336, 337, 685, 748, 126, 125, 136, 124, 339, 71, 338, 732, 66
        ]
    );
    for (b, key) in ALL.iter().zip(KEYS) {
        assert_eq!(CastBox::of_record(b.record()), Some(*b));
        assert_eq!(b.key(), key);
        let charged = [
            CastBox::Failed,
            CastBox::DoorFailed,
            CastBox::ScuttleFailed,
            CastBox::Visions,
        ];
        assert_eq!(b.charged(), charged.contains(b));
    }
    for other in [70, 72, 123, 127, 135, 137, 340, 731, 733] {
        assert_eq!(CastBox::of_record(other), None, "{other}");
    }
}

#[test]
fn the_texts_name_the_hero_in_334_337_338_and_339() {
    let texts = texts();
    let shown: Vec<String> = ALL.iter().map(|b| b.text(&texts, "Orrin")).collect();
    assert_eq!(
        shown,
        [
            "193",
            "334 Orrin",
            "335",
            "336",
            "337 Orrin",
            "685",
            "748",
            "126",
            "125",
            "136",
            "124",
            "339 Orrin",
            "71",
            "338 Orrin",
            "732",
            "66"
        ]
    );
}

#[test]
fn the_engines_refusals_show_the_originals_boxes() {
    let spell = |error| CastReject::Adventure { error };
    let cases = [
        (
            FLY,
            CastReject::Ground {},
            Some(Shown::Box(CastBox::Cursed)),
        ),
        (
            WATER_WALK,
            CastReject::AntiMagic {},
            Some(Shown::Box(CastBox::Garrison)),
        ),
        (
            FLY,
            spell(SpellReject::InBoat {}),
            Some(Shown::Box(CastBox::FlyBoat)),
        ),
        (
            SUMMON_BOAT,
            spell(SpellReject::InBoat {}),
            Some(Shown::Box(CastBox::Afloat)),
        ),
        (
            SUMMON_BOAT,
            spell(SpellReject::NoWater {}),
            Some(Shown::Box(CastBox::NoWater)),
        ),
        (FLY, spell(SpellReject::AlreadyOn {}), Some(Shown::Nothing)),
        (
            WATER_WALK,
            spell(SpellReject::AlreadyOn {}),
            Some(Shown::Nothing),
        ),
        // `strict-fixed`'s refusal of the same casts (E24 M6 T9).
        (FLY, spell(SpellReject::NotHigher {}), Some(Shown::Nothing)),
        (SUMMON_BOAT, spell(SpellReject::NotHigher {}), None),
        // Town Portal's below Advanced (design-m6 §6.24), the ground's before them.
        (
            TOWN_PORTAL,
            spell(SpellReject::NoPoints {}),
            Some(Shown::Box(CastBox::Tired)),
        ),
        (
            TOWN_PORTAL,
            spell(SpellReject::NoTown {}),
            Some(Shown::Box(CastBox::NoTown)),
        ),
        (
            TOWN_PORTAL,
            spell(SpellReject::InBoat {}),
            Some(Shown::Box(CastBox::OnLand)),
        ),
        (
            TOWN_PORTAL,
            spell(SpellReject::Occupied {}),
            Some(Shown::Box(CastBox::Occupied)),
        ),
        (
            TOWN_PORTAL,
            CastReject::Ground {},
            Some(Shown::Box(CastBox::Cursed)),
        ),
        // Dimension Door's before its dialog (design-m6 §6.27).
        (
            DIMENSION_DOOR,
            spell(SpellReject::NoPoints {}),
            Some(Shown::Box(CastBox::Tired)),
        ),
        (
            DIMENSION_DOOR,
            spell(SpellReject::NoCastsLeft {}),
            Some(Shown::Box(CastBox::DoorsUsed)),
        ),
        (
            DIMENSION_DOOR,
            CastReject::Ground {},
            Some(Shown::Box(CastBox::Cursed)),
        ),
        // Not the book's close's: the points (the book refused it), another spell's own, Town
        // Portal's target from Advanced, a target the dialog's cursor refuses (play sends none).
        (FLY, CastReject::SpellPoints {}, None),
        (TOWN_PORTAL, CastReject::SpellPoints {}, None),
        (WATER_WALK, spell(SpellReject::InBoat {}), None),
        (FLY, spell(SpellReject::NoWater {}), None),
        (SUMMON_BOAT, spell(SpellReject::AlreadyOn {}), None),
        (DIMENSION_DOOR, spell(SpellReject::NotFree {}), None),
        (DIMENSION_DOOR, spell(SpellReject::OutOfWindow {}), None),
        (DIMENSION_DOOR, spell(SpellReject::WrongKind {}), None),
        (SCUTTLE_BOAT, spell(SpellReject::NoBoat {}), None),
        (SCUTTLE_BOAT, spell(SpellReject::OutOfWindow {}), None),
        (FLY, spell(SpellReject::NoCastsLeft {}), None),
        (FLY, spell(SpellReject::NoTown {}), None),
        (TOWN_PORTAL, spell(SpellReject::NotDestination {}), None),
        (TOWN_PORTAL, spell(SpellReject::NoWater {}), None),
    ];
    for (spell, reject, shown) in cases {
        assert_eq!(refused(spell, &reject), shown, "{spell} {reject:?}");
    }
}

#[test]
fn town_portals_refusals_are_free_and_name_no_hero() {
    let texts = texts();
    for b in [
        CastBox::Tired,
        CastBox::NoTown,
        CastBox::OnLand,
        CastBox::Occupied,
    ] {
        assert!(!b.charged(), "{b:?}");
        assert_eq!(b.text(&texts, "Luna"), b.record().to_string(), "{b:?}");
    }
}

#[test]
fn an_accepted_casts_failures_show_337_charged_and_336_free() {
    assert_eq!(
        failed(SUMMON_BOAT, CastFailure::Chance),
        Some(CastBox::Failed)
    );
    assert_eq!(
        failed(SUMMON_BOAT, CastFailure::NoBoat),
        Some(CastBox::NoBoat)
    );
    assert_eq!(failed(SUMMON_BOAT, CastFailure::Target), None);
    assert!(CastBox::Failed.charged() && !CastBox::NoBoat.charged());
}

#[test]
fn the_target_casts_failures_show_338_and_71_charged() {
    // E24 M6 T5e (design-m6 §6.27): Scuttle Boat's draw, Dimension Door's target of the wrong
    // kind (`ADV-QUIRK-55` on); Scuttle Boat's hidden target revealed empty (`strict-fixed`)
    // none: the original has no such case.
    assert_eq!(
        failed(SCUTTLE_BOAT, CastFailure::Chance),
        Some(CastBox::ScuttleFailed)
    );
    assert_eq!(
        failed(DIMENSION_DOOR, CastFailure::Target),
        Some(CastBox::DoorFailed)
    );
    assert_eq!(failed(SCUTTLE_BOAT, CastFailure::Target), None);
    assert!(CastBox::ScuttleFailed.charged() && CastBox::DoorFailed.charged());
    assert!(!CastBox::Cancelled.charged() && !CastBox::DoorsUsed.charged());
}

#[test]
fn town_portals_list_names_the_engines_destinations_in_their_order() {
    // E24 M6 T5e part B (design-m6 §6.28): the line under the list's picture is the last key.
    assert_eq!(KEYS[ALL.len()], "map.cast.portal-choose");
    let at = |x: u8, y: u8| Pos { x, y, z: 0 };
    let towns = [
        (at(14, 15), TownName::Record(2)),
        (at(10, 26), TownName::Own(String::from("Here"))),
        (at(28, 20), TownName::Record(11)),
    ];
    let listed = portal_list(&[at(28, 20), at(14, 15)], &towns).unwrap();
    let names: Vec<_> = listed
        .iter()
        .map(|t| (t.entrance, t.name.clone()))
        .collect();
    assert_eq!(
        names,
        [
            (at(28, 20), TownName::Record(11)),
            (at(14, 15), TownName::Record(2))
        ]
    );
    assert_eq!(portal_list(&[], &towns), Some(Vec::new()));
    // A destination that is no town of the view.
    assert_eq!(portal_list(&[at(1, 1)], &towns), None);
}

#[test]
fn a_spell_s_sound_is_the_tables() {
    // E24 M6 T9 (design-m6 §6.58): each cast's sound; View Earth's and View Air's comes with their
    // window, another spell none, nor a name the tables leave empty.
    let mut art = crate::timeline::tests::rules(h3_render::Bugs::Original).cast;
    let named = [
        (SUMMON_BOAT, "summboat.wav"),
        (SCUTTLE_BOAT, "scutboat.wav"),
        (VISIONS, "visions.wav"),
        (DISGUISE, "disguise.wav"),
        (FLY, "flyspell.wav"),
        (WATER_WALK, "watrwalk.wav"),
        (DIMENSION_DOOR, "telptout.wav"),
        (TOWN_PORTAL, "telptout.wav"),
    ];
    for (spell, name) in named {
        assert_eq!(sound(&art, spell), Some(name));
    }
    for spell in [VIEW_EARTH, VIEW_AIR, 10, CLOSED] {
        assert_eq!(sound(&art, spell), None);
    }
    art.fly.clear();
    assert_eq!(sound(&art, FLY), None);
}

mod played;
