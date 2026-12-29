use super::*;

use alloc::string::ToString;
use alloc::vec;

use h3_ui::text::pack::Pack;

use crate::finds::plain::{self, Plain};
use crate::finds::{Find, FindArt, Gain, Lists, Refusal};

/// A catalogue of the boxes' keys, each its own id's last part, and two names.
fn texts() -> Catalogue {
    let mut find = String::new();
    for key in KEYS {
        let id = key.strip_prefix("map.find.").unwrap();
        let text = match id {
            "wagon-artifact" | "sea-chest-artifact" | "survivor" | "scroll" | "chest-artifact" => {
                format!("{id} {{{{item}}}}")
            }
            "corpse" => "{{text}} {{item}}".to_string(),
            "corpse-gold" => "{{text}}.".to_string(),
            _ => id.to_string(),
        };
        if !find.is_empty() {
            find.push_str(", ");
        }
        find.push_str(&format!(r#""{id}": "{text}""#));
    }
    let json = format!(
        r#"{{ "map": {{ "find": {{ {find} }} }}, "artifact": {{ "7": "Axe" }},
            "spell": {{ "53": "Haste" }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// The find of an object of `class` by its word, its box and the box a later visit shows.
fn told(class: u32, word: u32) -> (Find, Told, Told) {
    let find = Find::of([class, 0], Some(word), None, None, (None, 0)).unwrap();
    let art = FindArt {
        artifact_skills: vec![[7, 2, 0, 0, 0]],
        ..art()
    };
    let boxes = [&find, &find.visited()].map(|f| f.told(&art, &texts()).unwrap());
    let [first, again] = boxes;
    (find, first, again)
}

/// Tables of no use here but the artifacts' skills.
fn art() -> FindArt {
    FindArt {
        resources: String::new(),
        artifacts: String::new(),
        spells: String::new(),
        crests: String::new(),
        luck: String::new(),
        morale: String::new(),
        skills: String::new(),
        secondary: String::new(),
        creatures: String::new(),
        gold: String::new(),
        halls: Vec::new(),
        experience: 0,
        found_ms: 0,
        dissolve: [0; 4],
        dissolve_ms: 0,
        pickups: Vec::new(),
        killfade: String::new(),
        artifact_skills: vec![[7, 2, 0, 0, 0]],
        mine_income: [0; 7],
    }
}

fn text(text: &str, pictures: &[(u32, i32)]) -> Told {
    Told {
        text: text.to_string(),
        pictures: pictures.to_vec(),
    }
}

#[test]
fn an_object_that_stays_tells_what_it_held_then_nothing() {
    // E24 L1 (design §9.11), each word the original's bits (`visit_water_wheel` 0x4A7DE0 and the
    // others): the gold of a full Wheel, a Garden's gems and its gold, a Lean-to's ore, a Wagon's
    // resource and its artifact, a Corpse's artifact; each emptied by the visit and never taken.
    let cases = [
        (WATER_WHEEL, 2, text("water-wheel", &[(6, 1000)])),
        (
            MYSTICAL_GARDEN,
            1 << 10 | 5 << 6,
            text("mystical-garden", &[(5, 5)]),
        ),
        (
            MYSTICAL_GARDEN,
            1 << 10 | 6 << 6,
            text("mystical-garden", &[(6, 500)]),
        ),
        (LEAN_TO, 2 << 10 | 4 << 6 | 3, text("lean-to", &[(2, 4)])),
        (WAGON, 1 << 25 | 1 << 13 | 5, text("wagon", &[(1, 5)])),
        (
            WAGON,
            7 << 15 | 1 << 14 | 1 << 13,
            text("wagon-artifact Axe", &[(8, 7)]),
        ),
        (CORPSE, 1 << 16 | 7 << 6, text("corpse-text Axe", &[(8, 7)])),
    ];
    for (class, word, first) in cases {
        let (find, shown, again) = told(class, word);
        assert_eq!(shown, first);
        assert!(again.pictures.is_empty() && again.text.ends_with("-empty"));
        assert!(!find.taken() && find.lists() == Lists::Kept);
        let gain = find.gain(&art());
        let given = first.pictures[0];
        if given.0 == ARTIFACT {
            assert_eq!((gain.skills, gain.resources), ([2, 0, 0, 0], [0; 7]));
        } else {
            let place = usize::try_from(given.0).unwrap();
            assert_eq!(gain.resources[place], given.1);
        }
        assert_eq!(find.visited().gain(&art()), Gain::default());
    }
    // Empty from the first: the same box.
    for class in [WATER_WHEEL, MYSTICAL_GARDEN, LEAN_TO, WAGON, CORPSE] {
        let (_, shown, again) = told(class, 0);
        assert_eq!(shown, again);
    }
    // A Corpse's gold for a full backpack (play's: no word tells it), GENRLTXT 47.
    let mut gold = Gift::none(CORPSE);
    gold.resources[6] = 1000;
    assert_eq!(gold.told(&texts()), text("corpse-gold-text.", &[(6, 1000)]));
}

#[test]
fn a_pickup_tells_what_it_gave_and_is_taken() {
    // E24 L1 (design §9.11): the Campfire's resource, then its gold; the Flotsam's four texts; the
    // Sea Chest's three, the gold beside its artifact type 36's; a survivor's artifact; a scroll's
    // spell; a treasure chest's artifact.
    let cases = [
        (CAMPFIRE, 5 << 4 | 3, text("campfire", &[(3, 5), (6, 500)])),
        (FLOTSAM, 0, text("flotsam-empty", &[])),
        (FLOTSAM, 1, text("flotsam-wood", &[(0, 5)])),
        (FLOTSAM, 2, text("flotsam-some", &[(0, 5), (6, 200)])),
        (FLOTSAM, 3, text("flotsam-much", &[(0, 10), (6, 500)])),
        (SEA_CHEST, 0, text("sea-chest-empty", &[])),
        (SEA_CHEST, 1, text("sea-chest", &[(6, 1500)])),
        (
            SEA_CHEST,
            7 << 3 | 2,
            text("sea-chest-artifact Axe", &[(8, 7), (36, 1000)]),
        ),
        (SURVIVOR, 7, text("survivor Axe", &[(8, 7)])),
        (SCROLL, 53, text("scroll Haste", &[(9, 53)])),
        (CHEST, 1 << 10 | 7, text("chest-artifact Axe", &[(8, 7)])),
    ];
    for (class, word, box_) in cases {
        let (find, shown, _) = told(class, word);
        assert_eq!(shown, box_);
        assert!(find.taken() && find.visited() == find);
    }
    // A scroll's item is no artifact of the tables.
    let scroll = Find::Gift(Gift {
        item: Some(7),
        ..Gift::none(SCROLL)
    });
    assert_eq!(scroll.gain(&art()), Gain::default());
    // A survivor's with a full backpack; an artifact without a name.
    assert_eq!(
        Gift::none(SURVIVOR).told(&texts()),
        text("survivor-full", &[])
    );
    let other = Gift {
        item: Some(9),
        ..Gift::none(SURVIVOR)
    };
    assert_eq!(other.told(&texts()), text("survivor ", &[(8, 9)]));
    // A chest's gold its choice's, a guarded scroll its question's, another class none; an unread
    // kind of the Sea Chest and a resource past the bar nothing.
    assert_eq!(Gift::of(CHEST, 2 << 11), None);
    assert_eq!(Gift::of(SCROLL, 1 << 31 | 53), None);
    assert_eq!(Gift::of(79, 5), None);
    assert!(Gift::of(SEA_CHEST, 3).unwrap().nothing());
    assert!(Gift::of(LEAN_TO, 9 << 10 | 4 << 6).unwrap().nothing());
    assert!(CLASSES.windows(2).all(|w| w[0] < w[1]));
    assert!(CLASSES.iter().all(|c| crate::finds::CLASSES.contains(c)));
    assert_eq!(Find::of([WAGON, 0], None, None, None, (None, 0)), None);
}

#[test]
fn a_full_backpack_turns_an_artifact() {
    // E24 L1 (design §9.13), a recording's: a Corpse's 1 000 gold, a Sea Chest's 1 500, a survivor's
    // nothing; an artifact and a scroll left; what holds no artifact as it is.
    let of = |class, word| Find::of([class, 7], Some(word), None, None, (None, 0)).unwrap();
    let full = |class, word| of(class, word).backpack(true);
    let gold = |find: &Find| match find {
        Find::Gift(gift) => (gift.item, gift.resources[6]),
        other => panic!("{other:?}"),
    };
    assert_eq!(gold(&full(CORPSE, 1 << 16 | 7 << 6)), (None, 1000));
    assert_eq!(gold(&full(SEA_CHEST, 7 << 3 | 2)), (None, 1500));
    assert_eq!(gold(&full(SURVIVOR, 7)), (None, 0));
    assert_eq!(gold(&full(SEA_CHEST, 1)), (None, 1500));
    assert_eq!(full(SCROLL, 53), Find::Backpack);
    assert_eq!(full(5, 0), Find::Backpack);
    assert_eq!(of(SCROLL, 53).backpack(false), of(SCROLL, 53));
    assert_eq!(full(100, 0), of(100, 0));
}

#[test]
fn a_shrine_and_a_hut_refuse_as_the_facts_tell() {
    // E24 L1 (design §9.13), a recording's.
    let shrine = Find::of([89, 0], Some(53 << 13), None, None, (None, 0)).unwrap();
    let refusal = |reason| match shrine.clone().refused(reason) {
        Find::Shrine { refusal, .. } => refusal,
        other => panic!("{other:?}"),
    };
    assert_eq!(refusal(None), None);
    assert_eq!(refusal(Some(1)), Some(Refusal::NoBook));
    assert_eq!(refusal(Some(2)), Some(Refusal::Wisdom));
    assert_eq!(refusal(Some(3)), None);
    let hut = Find::of([113, 0], Some(5 << 13), None, None, (None, 0)).unwrap();
    let full = Find::WitchHut {
        skill: Some(5),
        known: false,
        full: true,
    };
    assert_eq!(hut.clone().refused(Some(3)), full);
    assert_eq!(hut.clone().refused(Some(1)), hut);
}

#[test]
fn a_scholar_s_lesson_and_a_full_backpack() {
    // E24 L1 (design §9.11): the three kinds by the word, the secondary skill's picture by the level
    // it reached; the Scholar taken; its primary skill alone the tables' to show.
    let lesson = |word| told(SCHOLAR, word);
    let (power, shown, _) = lesson(2 << 3);
    assert_eq!(shown, text("scholar", &[(33, 1)]));
    assert_eq!(power.gain(&art()).skills, [0, 0, 1, 0]);
    let (skill, shown, _) = lesson(5 << 6 | 1);
    assert_eq!(shown, text("scholar", &[(20, 18)]));
    assert_eq!(skill.gain(&art()), Gain::default());
    let expert = Lesson::Secondary { skill: 5, level: 3 };
    assert_eq!(expert.told(&texts()).pictures, vec![(20, 20)]);
    let (spell, shown, _) = lesson(53 << 13 | 2);
    assert_eq!(shown, text("scholar", &[(9, 53)]));
    assert!(spell.taken() && spell.visited() == spell);
    assert_eq!(Lesson::of(3), None);
    assert_eq!(Lesson::of(7 << 3), None);
    assert_eq!(Lesson::of(0x7F << 6 | 1), None);
    assert_eq!(Lesson::of(0x3FF << 13 | 2), None);
    assert_eq!(
        Find::Backpack.told(&art(), &texts()),
        Some(text("backpack-full", &[]))
    );
    assert!(!Find::Backpack.taken() && Find::Backpack.visited() == Find::Backpack);
}

#[test]
fn a_box_of_its_text_alone() {
    // `finds::plain` (design-last §9.16): a recording's Prison with room for its prisoner or none, a
    // one-way exit; each box its text, the Prisons left empty taken off the map.
    let of = |class| Find::of([class, 0], None, None, None, (None, 0)).unwrap();
    // A Scholar without its word or of no lesson is none.
    for word in [None, Some(5)] {
        assert_eq!(Find::of([SCHOLAR, 0], word, None, None, (None, 0)), None);
    }
    let prison = of(plain::PRISON);
    assert_eq!(prison, Find::Plain(Plain::Freed));
    assert_eq!(prison.clone().crowded(7), prison);
    assert_eq!(prison.crowded(8), Find::Plain(Plain::Crowded));
    assert_eq!(of(plain::EXIT).crowded(8), Find::Plain(Plain::Exit));
    assert_eq!(of(plain::GATE), Find::Plain(Plain::Gate));
    let every = [
        (Plain::Freed, true),
        (Plain::Crowded, false),
        (Plain::Deserted, true),
        (Plain::Whirlpool, false),
        (Plain::Exit, false),
        (Plain::Gate, false),
    ];
    for ((plain, taken), key) in every.into_iter().zip(plain::KEYS) {
        let find = Find::Plain(plain);
        assert_eq!((plain.key(), find.taken()), (key, taken));
        let box_ = find.told(&art(), &texts()).unwrap();
        assert!(box_.pictures.is_empty() && box_.text.contains(key));
        assert_eq!(find.visited(), find);
        assert_eq!(
            (find.gain(&art()), find.lists()),
            (Gain::default(), Lists::Kept)
        );
    }
}
