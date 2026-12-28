//! What the objects that give what they hold, the teachers and a Magic Well tell of a visit (E24 L1,
//! `docs/epics/E24-design-last.md` §9.10 to §9.12): `engine::visits` over the events the engine
//! tells the visitor's owner, in play and in a record.

use std::path::Path;

use h3_map::model::Pos;
use h3_map_view::engine::visits::{self, Placed, Told};
use h3_map_view::engine::{self, Held};
use h3_map_view::finds::gifts::{self, Gift, Lesson};
use h3_map_view::finds::{Find, FindArt, Gain, Refusal};
use h3_map_view::tables;
use h3_protocol::wire::game::{
    AdventureEvent, Answer, Artifact, Consent, GameEvent, HeroChange, KnownPart, NothingWhy,
    Pos as WirePos,
};

const ANCHOR: WirePos = WirePos {
    x: 5,
    y: 4,
    level: 0,
};

fn adventure(event: AdventureEvent) -> GameEvent {
    GameEvent::Adventure { event }
}

fn change(change: HeroChange) -> GameEvent {
    GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change,
    }
}

fn artifact(artifact: u16, spell: Option<u16>) -> GameEvent {
    change(HeroChange::AddArtifact {
        artifact: Artifact { artifact, spell },
    })
}

fn resource(resource: u16, amount: u32) -> GameEvent {
    GameEvent::ResourceGained {
        player: 0,
        resource,
        amount,
    }
}

fn removed() -> GameEvent {
    adventure(AdventureEvent::ObjectRemoved {
        object_type: 1,
        anchor: ANCHOR,
    })
}

fn known(part: KnownPart) -> GameEvent {
    adventure(AdventureEvent::ObjectKnown {
        object_type: 1,
        anchor: ANCHOR,
        part,
    })
}

fn nothing(why: NothingWhy) -> GameEvent {
    adventure(AdventureEvent::NothingGained {
        hero: 0,
        object_type: 1,
        anchor: ANCHOR,
        why,
    })
}

fn visit(events: Vec<GameEvent>, held: Held) -> engine::Visit {
    engine::Visit {
        at: Pos { x: 5, y: 4, z: 0 },
        walk: 0,
        hero: 0,
        hero_type: None,
        held,
        levels: Vec::new(),
        flag: None,
        events,
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        scholar: None,
    }
}

/// What a visit of `class` with `events` finds, its gain and whether the object is taken.
fn found(class: u32, events: Vec<GameEvent>, held: Held) -> Option<(Find, Gain, bool)> {
    match visits::told(&visit(events, held), [class, 0], "Rion")? {
        Told::Find {
            find, gain, taken, ..
        } => Some((find, gain, taken)),
        other => panic!("{other:?}"),
    }
}

fn art() -> FindArt {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    tables.map.finds
}

/// `visit` of `class` laid out on object 3, from `beside` it or on its entrance, in play (`live`) or
/// a record's.
fn laid(visit: &engine::Visit, class: u32, beside: bool, live: bool) -> Option<visits::Laid> {
    let placed = |v: &engine::Visit| {
        Some(Placed {
            at: v.at,
            object: 3,
            class: [class, 0],
            word: None,
            beside,
        })
    };
    let open = live.then_some(&[][..]);
    let one = core::slice::from_ref(visit);
    visits::lay(one, open, placed, &art(), |_| String::new()).pop()
}

#[test]
fn a_gift_is_what_the_visit_s_events_gave() {
    // The gold of a Wheel, a Wagon's artifact, a Campfire's two resources, a scroll's spell.
    let gift = |class, item, given: &[(usize, i32)]| {
        let mut gift = Gift {
            item,
            ..Gift::none(class)
        };
        for &(r, amount) in given {
            gift.resources[r] = amount;
        }
        Some(Find::Gift(gift))
    };
    let held = Held::default();
    let cases = [
        (
            gifts::WATER_WHEEL,
            vec![resource(6, 500)],
            gift(gifts::WATER_WHEEL, None, &[(6, 500)]),
            false,
        ),
        (
            gifts::WAGON,
            vec![
                known(KnownPart::Emptied { emptied: true }),
                artifact(7, None),
            ],
            gift(gifts::WAGON, Some(7), &[]),
            false,
        ),
        (
            gifts::CAMPFIRE,
            vec![removed(), resource(3, 5), resource(6, 500)],
            gift(gifts::CAMPFIRE, None, &[(3, 5), (6, 500)]),
            true,
        ),
        (
            gifts::SCROLL,
            vec![removed(), artifact(1, Some(53))],
            gift(gifts::SCROLL, Some(53), &[]),
            true,
        ),
        (
            gifts::CHEST,
            vec![removed(), artifact(7, None)],
            gift(gifts::CHEST, Some(7), &[]),
            true,
        ),
        // Nothing given: a weekly one empty, a find's emptying known, a pickup taken.
        (
            gifts::MYSTICAL_GARDEN,
            vec![adventure(AdventureEvent::ObjectEmpty {
                object_type: 1,
                anchor: ANCHOR,
            })],
            gift(gifts::MYSTICAL_GARDEN, None, &[]),
            false,
        ),
        (
            gifts::CORPSE,
            vec![known(KnownPart::Emptied { emptied: true })],
            gift(gifts::CORPSE, None, &[]),
            false,
        ),
        (
            gifts::SURVIVOR,
            vec![removed()],
            gift(gifts::SURVIVOR, None, &[]),
            true,
        ),
    ];
    for (class, events, find, taken) in cases {
        let gave = visits::gain(&events);
        let told = found(class, events, held).unwrap();
        assert_eq!((Some(told.0), told.1, told.2), (find, gave, taken));
    }
    // A visit that told nothing, another part known, a treasure chest's gold (its question's).
    assert_eq!(found(gifts::WAGON, Vec::new(), held), None);
    let other = vec![known(KnownPart::Visited)];
    assert_eq!(found(gifts::CORPSE, other, held), None);
    assert_eq!(visits::told(&visit(vec![removed()], held), [101, 0], ""), {
        let gain = Gain::default();
        Some(Told::Taken { gain })
    });
}

#[test]
fn a_scholar_s_lesson_is_the_hero_s_first_change() {
    let held = Held::default();
    let lesson = |change_| found(gifts::SCHOLAR, vec![removed(), change(change_)], held);
    let primary = lesson(HeroChange::GainPrimary {
        primary: [0, 0, 1, 0],
    })
    .unwrap();
    assert_eq!(primary.0, Find::Lesson(Lesson::Primary { skill: 2 }));
    assert_eq!((primary.1.skills, primary.2), ([0, 0, 1, 0], true));
    assert_eq!(
        lesson(HeroChange::RaiseSkill { skill: 5, level: 2 }).map(|f| f.0),
        Some(Find::Lesson(Lesson::Secondary { skill: 5, level: 2 }))
    );
    assert_eq!(
        lesson(HeroChange::LearnSpell { spell: 53 }).map(|f| f.0),
        Some(Find::Lesson(Lesson::Spell { spell: 53 }))
    );
    // Nothing taught (a hero without details), a change that is no lesson: taken alone.
    for events in [
        vec![removed()],
        vec![
            removed(),
            change(HeroChange::GainPrimary { primary: [0; 4] }),
            change(HeroChange::SetSpellPoints { points: 0 }),
        ],
        vec![removed(), change(HeroChange::SetSpellPoints { points: 0 })],
    ] {
        let told = visits::told(&visit(events, held), [gifts::SCHOLAR, 0], "");
        assert!(matches!(told, Some(Told::Taken { .. })), "{told:?}");
    }
}

#[test]
fn a_well_gives_its_points_against_what_the_hero_held() {
    let held = Held {
        mana: 12,
        ..Held::default()
    };
    let points = change(HeroChange::SetSpellPoints { points: 30 });
    let (find, gain, taken) = found(49, vec![points], held).unwrap();
    let well = |visited, full, mana| Find::Well {
        visited,
        full,
        mana,
    };
    assert_eq!(
        (find, gain.mana, taken),
        (well(false, false, 18), 18, false)
    );
    for (why, find) in [
        (NothingWhy::Visited, well(true, false, 0)),
        (NothingWhy::Full, well(false, true, 0)),
    ] {
        assert_eq!(found(49, vec![nothing(why)], held).map(|f| f.0), Some(find));
    }
    assert_eq!(found(49, Vec::new(), held), None);
}

#[test]
fn a_shrine_and_a_witch_hut_tell_what_they_teach_and_why_not() {
    // The spell and the skill the visit told (`ObjectKnown`), the refusal by the hero's own details in
    // the original's order (`visit_shrine` 0x4A5610, `visit_witch_hut` 0x4A8080).
    let knows = Held {
        spells: 1 << 53,
        skills: 1 << 5,
        ..Held::default()
    };
    let book = Held {
        book: true,
        ..Held::default()
    };
    let spell = |spell| known(KnownPart::Spell { spell });
    let shrine = |level, refusal| {
        Some(Find::Shrine {
            level,
            spell: 53,
            refusal,
        })
    };
    let told = |class, events, held| found(class, events, held).map(|f| f.0);
    let learned = change(HeroChange::LearnSpell { spell: 53 });
    assert_eq!(
        told(88, vec![spell(Some(53)), learned], book),
        shrine(1, None)
    );
    for (class, held, level, refusal) in [
        (89, knows, 2, Refusal::Known),
        (90, book, 3, Refusal::Wisdom),
        (90, Held::default(), 3, Refusal::NoBook),
    ] {
        assert_eq!(
            told(class, vec![spell(Some(53))], held),
            shrine(level, Some(refusal))
        );
    }
    assert_eq!(told(88, vec![spell(None)], book), None);
    assert_eq!(told(88, Vec::new(), book), None);
    let skill = |skill| known(KnownPart::Skill { skill });
    let hut = |skill, known, full| Some(Find::WitchHut { skill, known, full });
    let raised = change(HeroChange::RaiseSkill { skill: 5, level: 1 });
    assert_eq!(
        told(113, vec![skill(Some(5)), raised], book),
        hut(Some(5), false, false)
    );
    assert_eq!(
        told(113, vec![skill(Some(5))], knows),
        hut(Some(5), true, false)
    );
    assert_eq!(
        told(113, vec![skill(Some(5))], book),
        hut(Some(5), false, true)
    );
    assert_eq!(told(113, vec![skill(None)], book), hut(None, false, false));
    assert_eq!(told(113, vec![spell(Some(5))], book), None);
    // A handle past the sets is in none.
    assert!(!knows.knows_spell(200) && !knows.knows_skill(200));
}

#[test]
fn a_full_backpack_leaves_an_artifact_or_a_scroll_beside_the_hero() {
    // ADVEVENT 2 (`visit_artifact` 0x49F7FC, `visit_spell_scroll` 0x4A5EBC): the walk stopped one
    // short and nothing told; not where the visit asked or fought, nor on another object.
    let bare = visit(Vec::new(), Held::default());
    for class in [5, 65, 69, 93] {
        for live in [true, false] {
            let laid = laid(&bare, class, true, live).unwrap();
            let Told::Find {
                find: Find::Backpack,
                taken: false,
                ..
            } = laid.told
            else {
                panic!("{:?}", laid.told);
            };
            assert!(laid.blocks);
        }
        assert_eq!(laid(&bare, class, false, true), None);
    }
    assert_eq!(laid(&bare, 79, true, true), None);
    let asked = visit(vec![nothing(NothingWhy::Full)], Held::default());
    assert!(laid(&asked, 93, true, true).is_some());
    let answered = engine::Visit {
        answers: vec![(
            Answer::Offer {
                consent: Consent::Decline,
            },
            Vec::new(),
        )],
        ..bare.clone()
    };
    assert_eq!(laid(&answered, 93, true, false), None);
}

#[test]
fn a_find_left_on_the_map_is_told_from_beside_too() {
    // A Corpse on an entrance the game never enters: its box from beside; a visit that changes the
    // hero alone and tells no box here (play's) the engine's status.
    let empty = visit(
        vec![known(KnownPart::Emptied { emptied: true })],
        Held::default(),
    );
    assert!(laid(&empty, gifts::CORPSE, true, true).unwrap().blocks);
    assert!(!laid(&empty, gifts::CORPSE, false, true).unwrap().blocks);
    let spell = visit(
        vec![change(HeroChange::LearnSpell { spell: 5 })],
        Held::default(),
    );
    let told = laid(&spell, 7, false, true).unwrap().told;
    assert_eq!(
        told,
        Told::Levels {
            gain: Gain::default()
        }
    );
    assert_eq!(laid(&spell, 7, false, false), None);
}
