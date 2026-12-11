use super::*;
use alloc::vec;
use alloc::vec::Vec;
use h3_ui::text::pack::Pack;

/// A catalogue whose boxes show their records, the hero's name after 334's and 337's.
fn texts() -> Catalogue {
    let json = r#"{ "map.cast.fly-boat": "193", "map.cast.afloat": "334 {{hero}}",
        "map.cast.no-water": "335", "map.cast.no-boat": "336", "map.cast.failed": "337 {{hero}}",
        "book.garrison": "685", "aim.cursed": "748" }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

const ALL: [CastBox; 7] = [
    CastBox::FlyBoat,
    CastBox::Afloat,
    CastBox::NoWater,
    CastBox::NoBoat,
    CastBox::Failed,
    CastBox::Garrison,
    CastBox::Cursed,
];

#[test]
fn each_box_is_its_record_and_key_and_only_337_is_charged() {
    let records: Vec<u16> = ALL.iter().map(|b| b.record()).collect();
    assert_eq!(records, [193, 334, 335, 336, 337, 685, 748]);
    for (b, key) in ALL.iter().zip(KEYS) {
        assert_eq!(CastBox::of_record(b.record()), Some(*b));
        assert_eq!(b.key(), key);
        assert_eq!(b.charged(), *b == CastBox::Failed);
    }
    assert_eq!(CastBox::of_record(338), None);
}

#[test]
fn the_texts_name_the_hero_in_334_and_337() {
    let texts = texts();
    let shown: Vec<String> = ALL.iter().map(|b| b.text(&texts, "Orrin")).collect();
    assert_eq!(
        shown,
        ["193", "334 Orrin", "335", "336", "337 Orrin", "685", "748"]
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
        // Not the book's close's: the points (the book refused it), another spell's own.
        (FLY, CastReject::SpellPoints {}, None),
        (WATER_WALK, spell(SpellReject::InBoat {}), None),
        (FLY, spell(SpellReject::NoWater {}), None),
        (SUMMON_BOAT, spell(SpellReject::AlreadyOn {}), None),
    ];
    for (spell, reject, shown) in cases {
        assert_eq!(refused(spell, &reject), shown, "{spell} {reject:?}");
    }
}

#[test]
fn an_accepted_casts_failures_show_337_charged_and_336_free() {
    assert_eq!(failed(CastFailure::Chance), Some(CastBox::Failed));
    assert_eq!(failed(CastFailure::NoBoat), Some(CastBox::NoBoat));
    assert_eq!(failed(CastFailure::Target), None);
    assert!(CastBox::Failed.charged() && !CastBox::NoBoat.charged());
}
