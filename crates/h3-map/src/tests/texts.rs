//! Tests of the map's texts (E24 M8 T3b, [`crate::texts`]): each kind of object text and its
//! index in the static layer, the empty ones left out, the timed and the towns' events, the
//! refusal, and on every committed fixture map the indices, the timed events and the towns paired
//! with the import's.

use std::path::PathBuf;

use proptest::prelude::*;

use super::import::SOD;
use super::sample;
use super::strategy::raw_map;
use crate::model::{
    Body, EventBody, Message, Mission, Object, Pos, Quest, RawMap, Reward, Rewards, Rumor,
    SeerTask, Template, Text, TimedEvent, TownBody, TownEvent, Version,
};
use crate::texts::{ObjectText, TextKind};
use crate::{Limits, PicturesError, import, import_map, pictures, read, texts};

fn template(class: u32) -> Template {
    Template {
        def: Text(b"AVXtest0.def".to_vec()),
        class,
        ..Template::default()
    }
}

fn object(x: u8, template: u32, body: Body) -> Object {
    Object {
        pos: Pos { x, y: 1, z: 0 },
        template,
        body,
    }
}

fn message(text: &[u8]) -> Option<Message> {
    Some(Message {
        text: Text(text.to_vec()),
        guards: None,
    })
}

fn timed(text: &[u8]) -> TimedEvent {
    TimedEvent {
        message: Text(text.to_vec()),
        ..TimedEvent::default()
    }
}

fn text(index: u32, kind: TextKind, text: &str) -> ObjectText {
    ObjectText {
        index,
        kind,
        text: text.to_owned(),
    }
}

#[test]
fn each_object_s_own_text_by_its_index_in_the_static_layer() {
    let mut m = sample(Version::Sod);
    // Templates by index: 0 Pandora's Box, 1 a resource, 2 a scroll, 3 an artifact, 4 a sign,
    // 5 an event, 6 a hero (not in the static layer), 7 a town, 8 a random town, 9 a tree, 10 a
    // Seer's Hut, 11 a Quest Guard.
    m.templates = [6, 79, 93, 5, 91, 26, 34, 98, 77, 155, 83, 215]
        .into_iter()
        .map(template)
        .collect();
    let quest = |texts: [&[u8]; 3]| Quest {
        mission: Mission::Level(3),
        deadline: -1,
        first_visit: Text(texts[0].to_vec()),
        next_visit: Text(texts[1].to_vec()),
        completed: Text(texts[2].to_vec()),
    };
    let hut = |quest| {
        Body::SeerHut(Some(SeerTask {
            quest,
            reward: Reward::Nothing,
        }))
    };
    let town = |events: &[&[u8]]| {
        Body::Town(Box::new(TownBody {
            events: (events.iter())
                .map(|t| TownEvent {
                    event: timed(t),
                    ..TownEvent::default()
                })
                .collect(),
            ..TownBody::default()
        }))
    };
    m.objects = vec![
        object(0, 6, Body::Hero(Box::default())),
        object(
            1,
            0,
            Body::Pandora {
                message: message(b"Open me"),
                rewards: Rewards::default(),
            },
        ),
        object(
            2,
            1,
            Body::Resource {
                message: message(b"Gold \x80"),
                amount: 0,
            },
        ),
        object(
            3,
            2,
            Body::Scroll {
                message: message(b"A scroll"),
                spell: 0,
            },
        ),
        object(4, 3, Body::Artifact(message(b"An axe"))),
        object(5, 3, Body::Artifact(None)),
        object(6, 3, Body::Artifact(message(b""))),
        object(7, 4, Body::Sign(Text(b"Turn back".to_vec()))),
        object(8, 4, Body::Sign(Text(Vec::new()))),
        object(
            9,
            5,
            Body::Event(EventBody {
                message: message(b"It fires"),
                ..EventBody::default()
            }),
        ),
        object(10, 5, Body::Event(EventBody::default())),
        object(11, 7, town(&[b"Day one", b""])),
        object(12, 8, Body::None),
        object(13, 9, Body::None),
        object(
            14,
            0,
            Body::Pandora {
                message: None,
                rewards: Rewards::default(),
            },
        ),
        object(15, 10, hut(quest([b"First", b"Next", b"Done"]))),
        object(16, 10, Body::SeerHut(None)),
        object(17, 11, Body::QuestGuard(Some(quest([b"", b"\x80", b""])))),
        object(18, 11, Body::QuestGuard(None)),
    ];
    m.events = vec![timed(b"A week"), timed(b"")];
    m.rumors = [&b"Gold \x80"[..], b""]
        .map(|text| Rumor {
            name: Text(b"its name".to_vec()),
            text: Text(text.to_vec()),
        })
        .to_vec();
    let t = texts(&m).unwrap();
    assert_eq!(
        t.objects,
        vec![
            text(0, TextKind::Pandora, "Open me"),
            text(1, TextKind::Guards, "Gold \u{20AC}"),
            text(2, TextKind::Guards, "A scroll"),
            text(3, TextKind::Guards, "An axe"),
            text(6, TextKind::Sign, "Turn back"),
            text(8, TextKind::Event, "It fires"),
            // E24 L9b: a quest's three, in the kinds' order; an empty one left out.
            text(14, TextKind::QuestFirst, "First"),
            text(14, TextKind::QuestNext, "Next"),
            text(14, TextKind::QuestDone, "Done"),
            text(16, TextKind::QuestNext, "\u{20AC}"),
        ]
    );
    assert_eq!(t.timed, vec!["A week".to_owned(), String::new()]);
    assert_eq!(
        t.towns,
        vec![vec!["Day one".to_owned(), String::new()], Vec::new()]
    );
    // A rumour's text, never its name.
    assert_eq!(t.rumours, vec!["Gold \u{20AC}".to_owned(), String::new()]);
}

#[test]
fn an_object_without_its_template_has_no_texts() {
    let mut m = sample(Version::Sod);
    m.templates = vec![template(6)];
    m.objects = vec![object(0, 0, Body::None), object(1, 1, Body::None)];
    assert_eq!(texts(&m), Err(PicturesError::Template(1)));
}

/// The texts' objects are the import's static objects, each of the kind its class shows; the
/// timed events and the towns are the import's, one for one, where the map imports whole.
fn assert_pairs(name: &str, m: &RawMap) {
    let layer = import_map(m, &SOD).unwrap_or_else(|e| panic!("{name}: {e}"));
    let t = texts(m).unwrap_or_else(|e| panic!("{name}: {e}"));
    let p = pictures(m).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(p.objects.len(), layer.objects.len(), "{name}");
    let mut last = None;
    for o in &t.objects {
        assert!(last < Some((o.index, o.kind)), "{name}: {o:?} out of order");
        last = Some((o.index, o.kind));
        let picture = p.objects[usize::try_from(o.index).unwrap()];
        let class = m.templates[usize::try_from(picture.template).unwrap()].class;
        let kinds: &[u32] = match o.kind {
            TextKind::Pandora => &[6],
            TextKind::Guards => &[5, 65, 66, 67, 68, 69, 76, 79, 93],
            TextKind::Sign => &[59, 91],
            TextKind::Event => &[26],
            TextKind::QuestFirst | TextKind::QuestNext | TextKind::QuestDone => &[83, 215],
        };
        assert!(kinds.contains(&class), "{name}: {o:?} of class {class}");
        assert!(!o.text.is_empty(), "{name}: {o:?}");
    }
    assert_eq!(t.timed.len(), m.events.len(), "{name}");
    if let Ok(setup) = import(m, &SOD) {
        assert_eq!(t.timed.len(), setup.events.len(), "{name}");
        let events: Vec<usize> = setup.towns.iter().map(|t| t.events.len()).collect();
        let told: Vec<usize> = t.towns.iter().map(Vec::len).collect();
        assert_eq!(told, events, "{name}");
    }
}

#[test]
fn every_fixture_map_s_texts_pair_with_its_import() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/maps");
    let mut maps: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "h3m"))
        .collect();
    maps.sort();
    assert!(maps.len() >= 40, "{} maps", maps.len());
    let mut told = 0;
    for path in maps {
        let name = path.display().to_string();
        let m = read(&std::fs::read(&path).unwrap(), &Limits::default()).unwrap();
        assert_pairs(&name, &m);
        told += texts(&m).unwrap().objects.len();
    }
    assert!(told > 0, "no fixture map has an object's text");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// On arbitrary maps the texts refuse where the pictures do, or hold an index in the static
    /// layer for each, and never panic.
    #[test]
    fn an_arbitrary_map_s_texts_never_panic(m in raw_map()) {
        match texts(&m) {
            Ok(t) => {
                if let Ok(p) = pictures(&m) {
                    for o in &t.objects {
                        prop_assert!(usize::try_from(o.index).unwrap() < p.objects.len());
                    }
                }
                prop_assert_eq!(t.timed.len(), m.events.len());
                prop_assert_eq!(t.rumours.len(), m.rumors.len());
            }
            Err(e) => prop_assert!(pictures(&m).is_err(), "texts refused alone: {:?}", e),
        }
    }
}
