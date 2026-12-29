use super::*;

use h3_ui::text::pack::Pack;

/// The boxes' keys and the names they hold.
fn texts() -> Catalogue {
    let json = r#"{ "map": { "find": {
            "raised": { "one": "one {{creature}}", "other": "{{amount}} {{creature}}" },
            "prize": "prize {{item}}", "event-guards": "beware", "backpack-full": "full" } },
        "artifact": { "7": "Axe" }, "spell": { "53": "Haste" },
        "creature": { "56": { "one": "Skeleton", "other": "Skeletons" } } }"#;
    Catalogue {
        packs: alloc::vec![Pack::from_json("en", json).unwrap()],
    }
}

fn box_of(text: &str, pictures: &[(u32, i32)]) -> Told {
    Told {
        text: text.into(),
        pictures: pictures.to_vec(),
    }
}

#[test]
fn raised_creatures_are_told_by_their_number() {
    let of = |count| {
        raised(
            Stack {
                creature: 56,
                count,
            },
            &texts(),
        )
    };
    assert_eq!(of(1), box_of("one Skeleton", &[(21, (1 << 16) | 56)]));
    assert_eq!(of(4), box_of("4 Skeletons", &[(21, (4 << 16) | 56)]));
}

#[test]
fn beaten_guards_leave_their_artifact_or_scroll() {
    let texts = texts();
    assert_eq!(prize((7, None), &texts), box_of("prize Axe", &[(8, 7)]));
    let scroll = prize((1, Some(53)), &texts);
    assert_eq!(scroll, box_of("prize Haste", &[(9, 53)]));
}

#[test]
fn an_event_warns_with_its_text_or_the_game_s() {
    let texts = texts();
    assert_eq!(warning("", &texts), box_of("beware", &[]));
    assert_eq!(warning("Halt", &texts), box_of("Halt", &[]));
}

#[test]
fn a_treasure_shows_its_artifact_then_each_resource_as_its_box_closes() {
    let texts = texts();
    let mut resources = [0; 7];
    (resources[1], resources[6]) = (3, 500);
    let gold = |amount| {
        let mut gain = Gain::default();
        gain.resources[6] = amount;
        gain
    };
    let mercury = {
        let mut gain = Gain::default();
        gain.resources[1] = 3;
        gain
    };
    let treasure = Treasure {
        artifact: Some(7),
        lost: false,
        resources,
    };
    let (boxes, after) = treasure.told(&texts);
    let expected = [
        (box_of("", &[(8, 7)]), Gain::default()),
        (box_of("", &[(1, 3)]), Gain::default()),
        (box_of("", &[(6, 500)]), mercury),
    ];
    assert_eq!(boxes, expected);
    assert_eq!(after, gold(500));
    // One no room was found for; none at all.
    let lost = Treasure {
        lost: true,
        ..Treasure::default()
    };
    let (boxes, after) = lost.told(&texts);
    assert_eq!(boxes, [(box_of("full", &[]), Gain::default())]);
    assert_eq!(after, Gain::default());
    assert_eq!(
        Treasure::default().told(&texts),
        (Vec::new(), Gain::default())
    );
}
