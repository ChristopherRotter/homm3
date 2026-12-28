use super::*;
use alloc::vec;

use h3_ui::text::pack::Pack;

use crate::finds::{CREATURE, CREST, picture};
use crate::tables;

/// The committed tables' pictures.
fn art() -> FindArt {
    let text = include_str!("../../../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base")
        .unwrap()
        .map
        .finds
}

/// A catalogue whose texts are their keys' ends.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map": { "popup": { "picture": { "resource": "resource", "#,
        r#""experience": "experience", "spell-points": "points" } }, "#,
        r#""hero": { "box": { "primary_attack": "attack", "primary_knowledge": "knowledge" } } }, "#,
        r#""stats": { "luck": { "good": "luck", "neutral": "even", "bad": "unlucky" }, "#,
        r#""morale": { "good": "high", "neutral": "calm", "bad": "low" } }, "#,
        r#""artifact-text": { "7": "an axe" }, "spell-text": { "53_none": "haste" }, "#,
        r#""secondary-skill-text": { "2_basic": "basic", "2_expert": "expert" } }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn each_picture_tells_its_text() {
    let (art, texts) = (art(), texts());
    // Each type's picture found again by what it shows, its text with it.
    let of = |kind: u32, subtype: i32| {
        let shown = picture(&art, &texts, kind, subtype).unwrap();
        self::kind(&art, &shown.def, shown.frame)
    };
    let text = |kind: u32, subtype: i32| {
        let (kind, subtype) = of(kind, subtype).unwrap();
        told(&texts, kind, subtype).unwrap().text
    };
    for resource in [0, 6, GOLD] {
        assert_eq!(text(resource, 500), "resource");
    }
    assert_eq!(text(ARTIFACT, 7), "an axe");
    assert_eq!(text(SPELL, 53), "haste");
    for (kind, told) in [(11, "luck"), (12, "even"), (13, "unlucky")] {
        assert_eq!(text(kind, 0), told);
    }
    for (kind, told) in [(14, "high"), (15, "calm"), (16, "low")] {
        assert_eq!(text(kind, 0), told);
    }
    assert_eq!(text(EXPERIENCE, 1000), "experience");
    // The skill 2 at its levels 1 and 3 (the subtype three times the skill's number plus its level
    // and 2).
    assert_eq!(text(SECONDARY, 9), "basic");
    assert_eq!(text(SECONDARY, 11), "expert");
    assert_eq!(text(31, 1), "attack");
    assert_eq!(text(34, 1), "knowledge");
    assert_eq!(text(SPELL_POINTS, 5), "points");
    // The resources past gold, a crest, a creature, a picture of no box: nothing.
    for (kind, subtype) in [(7, 0), (CREST, 1), (CREATURE, 13)] {
        assert_eq!(of(kind, subtype), None);
        assert_eq!(told(&texts, kind, subtype), None);
    }
    assert_eq!(self::kind(&art, &art.skills, 6), None);
    assert_eq!(self::kind(&art, &art.luck, 0), None);
    let told = told(&texts, SECONDARY, i32::MIN).unwrap();
    assert_eq!((told.text, told.pictures.len()), (String::new(), 0));
}
