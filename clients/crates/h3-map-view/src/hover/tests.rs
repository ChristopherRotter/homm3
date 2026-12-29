use super::*;
use alloc::format;
use alloc::string::ToString;
use alloc::vec;

use h3_ui::text::pack::Pack;

use crate::art::TileArt;
use crate::live::{Boat, Facing, KingdomHero, KingdomTown, LiveBoat, LiveHero, Selected};
use crate::sound::tests::{map_with, template};
use crate::tables::{self, Tables};

fn tables() -> Tables {
    let text = include_str!("../../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base").unwrap()
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../../map/layouts/adventure.toml")).unwrap()
}

fn pos(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

fn hero(x: u8, y: u8, owner: u8, class: u8) -> LiveHero {
    LiveHero {
        at: pos(x, y),
        class,
        owner,
        facing: Facing::Down,
        boat: None,
    }
}

/// The facts' table: object words and armies, Red's town, three heroes (A and B Red's, C Blue's;
/// B with its own name), colour 2 Red's ally, guarded tiles and costs.
const FACTS: &str = r#"
words = [0, 2, 0, 7, 0, 0, -1, -1, 0, 0, 0, 0]
armed = [1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]
towns = [[5, 0]]
hero_ids = [[16, 0], [20, 1], [32, 0]]
hero_list = [[16, 2, 0], [20, 3, 1]]
town_list = [0]
teams = [0, 1, 0, 3, 4, 5, 6, 7]
guarded = ["00000000", "00000000", "00000000", "00000000", "00001010", "01000000", "00000100", "00000000"]
reach = [[4, 4, 100], [6, 4, 241], [1, 5, 341], [5, 4, 141], [3, 4, 141], [7, 3, 300], [3, 2, 141], [0, 7, 1700], [5, 6, 3500], [2, 0, 500], [1, 0, 600], [7, 7, 400], [0, 0, 200]]
day_points = 1500
"#;

fn facts() -> Facts {
    let value: toml::Value = toml::from_str(FACTS).unwrap();
    Facts::read(&value, 12, 3, 8, 1).unwrap()
}

/// An 8 × 8 map (water at (0, 0), a shore picture, (1, 0) and (2, 0); coastal land at (7, 7))
/// with Red's town (its entrance at (3, 2), Blue's hero C on it, its body at (2, 2)), colour 2's
/// shipyard (entrance (6, 2) with a boat on it, body (5, 2)), Blue's garrison (entrance (3, 4),
/// body (2, 4)), a monster (5, 4), a chest (6, 4), a campfire (1, 5), a tree (2, 5), the Magic
/// Plains (4, 6), a shipwreck (1, 0), an arena (5, 6), a keymaster's tent (entrance (7, 6) under a
/// chest drawn over it, body (6, 6)); Red's heroes A (4, 3) and B (7, 3); a boat at (2, 0).
pub(crate) fn fixture(boat: bool) -> (MapArt, Live, Arc<Hover>) {
    let objects = [
        (template(0, 98, 0, &[(1, 0)], &[(0, 0)]), (3, 2)),
        (template(1, 87, 0, &[(1, 0)], &[(0, 0)]), (6, 2)),
        (template(2, 33, 0, &[(1, 0)], &[(0, 0)]), (3, 4)),
        (template(3, 54, 13, &[], &[(0, 0)]), (5, 4)),
        (template(4, 101, 0, &[], &[(0, 0)]), (6, 4)),
        (template(5, 12, 0, &[], &[(0, 0)]), (1, 5)),
        (template(6, 155, 0, &[(0, 0)], &[]), (2, 5)),
        (template(7, 46, 0, &[], &[]), (4, 6)),
        (template(8, 85, 0, &[], &[(0, 0)]), (1, 0)),
        (template(9, 4, 0, &[], &[(0, 0)]), (5, 6)),
        (template(10, 10, 0, &[(1, 0)], &[(0, 0)]), (7, 6)),
        (template(11, 101, 0, &[], &[(0, 0)]), (7, 6)),
    ];
    let (art, mut live, shapes) = map_with(&objects, &[0, 1, 2, 10]);
    live.objects[0].owner = Some(0);
    live.objects[1].owner = Some(2);
    live.objects[2].owner = Some(1);
    let mut a = hero(4, 3, 0, 2);
    if boat {
        a.boat = Some(Boat { kind: 0, colour: 0 });
    }
    live.heroes = vec![a, hero(7, 3, 0, 3), hero(3, 2, 1, 5)];
    live.boats = vec![
        LiveBoat {
            at: pos(2, 0),
            kind: 0,
            facing: Facing::Down,
        },
        LiveBoat {
            at: pos(6, 2),
            kind: 0,
            facing: Facing::Down,
        },
    ];
    live.explored.set(0, 6, 0, false);
    live.hover = Some(facts());
    let t = tables();
    let lists = [DrawLists::build(&art, &live, &shapes, 0).unwrap()];
    let hover = Hover::new(&art, &live, &t.records, &lists).unwrap();
    (art, live, hover)
}

fn at(x: i32, y: i32) -> [i32; 3] {
    [x, y, 0]
}

/// Hero A selected with 100 points.
fn a(lifted: bool) -> Option<Selection> {
    Some(Selection {
        id: 16,
        at: pos(4, 3),
        lifted,
        points: 100,
    })
}

#[test]
fn days_count_beyond_the_points_left() {
    assert_eq!(days(300, 300, 1500), 0);
    assert_eq!(days(301, 300, 1500), 1);
    assert_eq!(days(1800, 300, 1500), 1);
    assert_eq!(days(1801, 300, 1500), 2);
    assert_eq!(days(9999, 0, 1500), 3);
    assert_eq!(days(5, 0, 0), 1);
}

#[test]
fn the_facts_read_from_the_live_parts_table() {
    let f = facts();
    assert_eq!(f.words[3], Some(7));
    assert_eq!(f.words[6], None);
    assert_eq!(f.armed[..3], [true, false, true]);
    assert_eq!(f.towns, [(TownName::Record(5), 0)]);
    assert_eq!(f.heroes, [(16, false), (20, true), (32, false)]);
    assert_eq!(f.hero_list, [(16, 2, false), (20, 3, true)]);
    assert_eq!(f.town_list, [0]);
    assert_eq!(f.teams[2], 0);
    assert!(f.guarded.explored(4, 4, 0) && f.guarded.explored(1, 5, 0));
    assert!(!f.guarded.explored(5, 4, 0));
    assert_eq!(f.reach.get(&(5, 6)), Some(&3500));
    assert_eq!(f.day_points, 1500);
    let read = |text: &str, objects| {
        let value: toml::Value = toml::from_str(text).unwrap();
        Facts::read(&value, objects, 3, 8, 1)
    };
    // The selected hero's standing (E24 M5 T9c1): none left out, else as written.
    assert_eq!(f.standing, None);
    let standing = read(&format!("{FACTS}standing = 7\n"), 12);
    assert_eq!(standing.map(|f| f.standing), Some(Some(7)));
    // What the hero meets of the quests (E24 L9b): none left out, a flag else none.
    assert!(f.quest_checks.is_empty());
    let checks = |rows| read(&format!("{FACTS}quest_checks = {rows}\n"), 12);
    let met = checks("[[1, 1, 0], [3, 0, 5]]").unwrap().quest_checks;
    assert_eq!(met, [(1, (true, 0)), (3, (false, 5))].into());
    assert!(checks("[[1, 2, 0]]").is_none());
    // What refuses it and its full backpack (E24 L1): none left out, else as written.
    assert!(f.refused.is_empty() && !f.full_backpack);
    let refused = format!("{FACTS}refused = [[3, 2], [4, 4]]\nfull_backpack = 1\n");
    let refused = read(&refused, 12).unwrap();
    assert_eq!(refused.refused.get(&3), Some(&2));
    assert_eq!([3, 4, 5].map(|o| refused.bought(o)), [false, true, false]);
    assert!(refused.full_backpack);
    assert_eq!(read(&format!("{FACTS}full_backpack = 2\n"), 12), None);
    // The counts: words and armies per object, ids per hero, a row per level's row of the size.
    assert!(read(FACTS, 11).is_none());
    assert!(read(&FACTS.replace("[[16, 0], [20, 1], ", "["), 12).is_none());
    assert!(read(&FACTS.replace(", \"00000000\"]\nreach", "]\nreach"), 12).is_none());
    assert!(read(&FACTS.replace("\"00001010\"", "\"0000101\""), 12).is_none());
    // Each value as given: a word of -1 or a count, flags 0 or 1, rows of 0 and 1.
    for (from, to) in [
        ("words = [0, 2,", "words = [-2, 2,"),
        ("armed = [1,", "armed = [2,"),
        ("[[16, 0], [20, 1]", "[[16, 2], [20, 1]"),
        ("[[16, 2, 0]", "[[16, 2, 3]"),
        ("\"00001010\"", "\"00002010\""),
        ("day_points", "days"),
    ] {
        assert!(read(&FACTS.replace(from, to), 12).is_none(), "{to}");
    }
}

/// The facts of [`visits_fixture`]'s five objects, `visits` their `[hover]` line.
fn visit_facts(visits: &str) -> String {
    let guarded = ["\"00000000\""; 8].join(", ");
    alloc::format!(
        "words = [0, 0, 1, 2, 3]\narmed = [0, 0, 0, 0, 0]\ntowns = []\nhero_ids = []\n\
         hero_list = []\ntown_list = []\nteams = [0, 1, 2, 3, 4, 5, 6, 7]\n\
         guarded = [{guarded}]\nreach = []\nday_points = 0\n{visits}\n"
    )
}

/// An 8 × 8 map with a Swan Pond (entrance (4, 1), body (3, 1)), a Hill Fort (6, 1), a Wagon
/// (3, 5), a Water Wheel (5, 5) and an Arena (6, 6), the facts' `visits` line `visits`.
fn visits_fixture(visits: &str) -> Arc<Hover> {
    let objects = [
        (template(0, 14, 0, &[(1, 0)], &[(0, 0)]), (4, 1)),
        (template(1, 35, 0, &[], &[(0, 0)]), (6, 1)),
        (template(2, 105, 0, &[], &[(0, 0)]), (3, 5)),
        (template(3, 109, 0, &[], &[(0, 0)]), (5, 5)),
        (template(4, 4, 0, &[], &[(0, 0)]), (6, 6)),
    ];
    let (art, mut live, shapes) = map_with(&objects, &[0]);
    let value: toml::Value = toml::from_str(&visit_facts(visits)).unwrap();
    live.hover = Some(Facts::read(&value, 5, 0, 8, 1).unwrap());
    let lists = [DrawLists::build(&art, &live, &shapes, 0).unwrap()];
    Hover::new(&art, &live, &tables().records, &lists).unwrap()
}

#[test]
fn the_visits_read_from_the_live_parts_table() {
    let read = |visits: &str| {
        let value: toml::Value = toml::from_str(&visit_facts(visits)).unwrap();
        Facts::read(&value, 5, 0, 8, 1)
    };
    let f = read("visits = [[1, 1], [1, -1], [0, 0], [0, -1], [1, -1]]").unwrap();
    assert_eq!(
        f.visits[..3],
        [
            Visit {
                known: true,
                visited: Some(true)
            },
            Visit {
                known: true,
                visited: None
            },
            Visit {
                known: false,
                visited: Some(false)
            },
        ]
    );
    // Left out (a live part written before T6a2a): none known.
    assert!(read("").unwrap().visits.is_empty());
    // One per object; known 0 or 1, the mark -1, 0 or 1.
    for wrong in [
        "visits = [[1, 1]]",
        "visits = [[2, 1], [1, -1], [0, 0], [0, -1], [1, -1]]",
        "visits = [[1, 2], [1, -1], [0, 0], [0, -1], [1, -1]]",
        "visits = [[1, -2], [1, -1], [0, 0], [0, -1], [1, -1]]",
    ] {
        assert!(read(wrong).is_none(), "{wrong}");
    }
}

#[test]
fn the_scopes_read_from_the_live_parts_table() {
    // E24 M5 T10d: one per object, kind 0 to 3, a once-mark's number a byte; left out, none.
    let visits = "visits = [[0, 0], [0, 0], [0, 0], [0, 0], [0, 0]]";
    let read = |scopes: &str| {
        let text = visit_facts(&format!("{visits}\n{scopes}"));
        Facts::read(&toml::from_str(&text).unwrap(), 5, 0, 8, 1)
    };
    let f = read("scopes = [[0, 9], [1, 0], [2, 3], [3, 700], [1, 0]]").unwrap();
    assert_eq!(
        f.scopes,
        [
            Scope::None,
            Scope::Object,
            Scope::Once(3),
            Scope::Timed(700),
            Scope::Object
        ]
    );
    assert!(read("").unwrap().scopes.is_empty());
    for wrong in [
        "scopes = [[1, 0]]",
        "scopes = [[4, 0], [1, 0], [2, 3], [3, 7], [1, 0]]",
        "scopes = [[1, 0], [1, 0], [2, 300], [3, 7], [1, 0]]",
    ] {
        assert!(read(wrong).is_none(), "{wrong}");
    }
}

#[test]
fn a_visit_in_the_view_marks_what_shares_its_mark() {
    // E24 M5 T10d (`MCL-STUB-23` narrowed; the user's second hand test: a Marletto Tower still
    // "Not visited" after its visit): the Swan Pond and the Wagon here share a once-mark, the
    // Hill Fort shows none, the Water Wheel none until visited, the Arena a timed type's.
    let facts = "visits = [[0, 0], [1, -1], [0, 0], [0, -1], [0, 0]]\n\
                 scopes = [[2, 3], [0, 0], [2, 3], [1, 0], [3, 7]]";
    let mut h = (*visits_fixture(facts)).clone();
    let marked = |h: &Hover| {
        h.facts()
            .visits
            .iter()
            .map(|v| v.visited)
            .collect::<Vec<_>>()
    };
    let visited = Marks {
        visited: true,
        known: false,
    };
    h.mark(0, visited);
    assert_eq!(
        marked(&h),
        [Some(true), None, Some(true), None, Some(false)]
    );
    // No mark shown: none; the object's own where none showed yet.
    h.mark(1, visited);
    h.mark(3, visited);
    assert_eq!(
        marked(&h),
        [Some(true), None, Some(true), Some(true), Some(false)]
    );
    // A kind learnt alone: each object of its class and subclass known, nothing marked.
    h.mark(
        4,
        Marks {
            visited: false,
            known: true,
        },
    );
    let known: Vec<bool> = h.facts().visits.iter().map(|v| v.known).collect();
    assert_eq!(known, [false, true, false, false, true]);
    assert_eq!(marked(&h)[4], Some(false));
    h.mark(4, visited);
    assert_eq!(marked(&h)[4], Some(true));
    assert_eq!(
        h.hint(at(6, 6), false, None),
        Hint::Visits {
            class: 4,
            bonus: None,
            visited: Some(true)
        }
    );
    // Past the map's objects: nothing.
    let before = h.facts().clone();
    h.mark(9, visited);
    assert_eq!(h.facts(), &before);
    // A recording's live part (no scopes): the object alone, where its hint shows a mark.
    let mut h = (*visits_fixture("visits = [[0, 0], [1, -1], [0, 0], [0, -1], [0, 0]]")).clone();
    h.mark(0, visited);
    h.mark(3, visited);
    assert_eq!(
        marked(&h),
        [Some(true), None, Some(false), None, Some(false)]
    );
}

#[test]
fn the_engine_s_marks_come_with_the_hero_s_reach() {
    // E24 L1 (`MCL-STUB-23` lifted, design §9.15): the engine's marks and contents in place of the
    // start's and the view's own; the objects past the engine's none.
    let facts = "visits = [[0, 0], [1, -1], [0, 0], [0, -1], [0, 1]]\n\
                 scopes = [[1, 0], [0, 0], [2, 3], [1, 0], [3, 7]]";
    let mut h = (*visits_fixture(facts)).clone();
    let visited = Marks {
        visited: true,
        known: false,
    };
    h.mark(2, visited);
    let marked = |h: &Hover| {
        let visits = h.facts().visits.iter();
        visits.map(|v| v.visited).collect::<Vec<_>>()
    };
    let shows = |visited| Visit {
        known: true,
        visited,
    };
    let mine = Content::Mine {
        resource: 0,
        guards: vec![(4, 5)],
    };
    let learnt = Learnt {
        visits: vec![shows(Some(true)), shows(None), shows(Some(false))],
        contents: [(1, mine)].into(),
    };
    h.learn(&learnt);
    assert_eq!(marked(&h), [Some(true), None, Some(false), None, None]);
    assert!(h.facts().visits[0].known && !h.facts().visits[4].known);
    // A mine's guards beaten, then left; an object without guards as it is (`MCL-STUB-25`).
    let guards = |h: &Hover| match h.facts().contents.get(&1) {
        Some(Content::Mine { guards, .. }) => guards.clone(),
        other => panic!("{other:?}"),
    };
    h.guards(1, None);
    assert!(guards(&h).is_empty());
    h.guards(1, Some((SEVERAL, 10)));
    assert_eq!(guards(&h), [(SEVERAL, 10)]);
    h.guards(0, Some((1, 1)));
    assert_eq!(h.facts().contents.len(), 1);
    // A creature bank's the same.
    let bank = Content::Bank {
        visited: true,
        guards: vec![(1, 5), (2, 5)],
    };
    h.learn(&Learnt {
        contents: [(1, bank)].into(),
        ..Learnt::default()
    });
    h.guards(1, None);
    let Some(Content::Bank { guards, .. }) = h.facts().contents.get(&1) else {
        panic!("{:?}", h.facts().contents);
    };
    assert!(guards.is_empty());
}

#[test]
fn a_hero_s_mark_shows_with_a_hero_alone() {
    // E24 L1: no hero selected (a town chosen in the view), a mark a hero keeps not shown, its
    // object's name alone where the bonus is not known; a player's mark as it is.
    let visits = |class, bonus, visited| Hint::Visits {
        class,
        bonus,
        visited,
    };
    let marked = |class, bonus| visits(class, bonus, Some(true));
    assert_eq!(marked(14, None).unselected(), Hint::Object(14));
    assert_eq!(marked(14, Some(1)).unselected(), visits(14, Some(1), None));
    assert_eq!(marked(55, None).unselected(), marked(55, None));
    assert_eq!(Hint::Object(9).unselected(), Hint::Object(9));
}

#[test]
fn the_hint_of_a_visited_object() {
    let h = visits_fixture("visits = [[1, 1], [1, -1], [0, 0], [0, -1], [1, -1]]");
    let hint = |x, y| h.hint(at(x, y), false, None);
    // Known and visited, on the entrance and on the body (the entrance's hint).
    let pond = Hint::Visits {
        class: 14,
        bonus: Some(1),
        visited: Some(true),
    };
    assert_eq!((hint(4, 1), hint(3, 1)), (pond.clone(), pond));
    // Known without a mark; a mark without a bonus; neither; known with no bonus to show.
    assert_eq!(
        hint(6, 1),
        Hint::Visits {
            class: 35,
            bonus: Some(14),
            visited: None
        }
    );
    assert_eq!(
        hint(3, 5),
        Hint::Visits {
            class: 105,
            bonus: None,
            visited: Some(false)
        }
    );
    assert_eq!(hint(5, 5), Hint::Object(109));
    assert_eq!(hint(6, 6), Hint::Object(4));
    // A live part without them: the names.
    let h = visits_fixture("");
    assert_eq!(h.hint(at(4, 1), false, None), Hint::Object(14));
}

#[test]
fn the_tiles_are_the_maps_with_the_heroes_and_boats_on_them() {
    let (_, _, h) = fixture(false);
    // Off the map, nothing.
    assert_eq!(h.base(at(8, 0)), None);
    assert_eq!(h.base(at(-1, 0)), None);
    assert_eq!(h.base([0, 0, 1]), None);
    assert_eq!(h.base([0, 0, -1]), None);
    assert_eq!(h.current(at(0, 8), None), None);
    assert!(!h.explored(at(0, 6)) && !h.explored(at(9, 0)) && h.explored(at(0, 5)));
    // Water never records the coast; coastal land does.
    assert_eq!(
        (
            h.base(at(0, 0)).unwrap().class,
            h.base(at(7, 7)).unwrap().class
        ),
        (0, 3)
    );
    assert!(h.base(at(1, 0)).unwrap().water);
    // The town's tiles: its entrance and its body, its owner by the view's owners.
    let town = h.base(at(3, 2)).unwrap();
    assert_eq!(
        (town.class, town.entrance, town.word, town.owner),
        (98, true, Some(0), Some(0))
    );
    assert!(h.base(at(2, 2)).unwrap().blocked);
    // Hero C stands on the town's entrance; hero A on (4, 3) unless lifted; boats on theirs.
    let c = h.current(at(3, 2), None).unwrap();
    assert_eq!(
        (c.class, c.hero, c.word, c.owner),
        (34, Some(32), Some(32), Some(1))
    );
    assert_eq!(h.current(at(4, 3), a(false)).unwrap().hero, Some(16));
    assert_eq!(h.current(at(4, 3), a(true)).unwrap().class, 0);
    let moved = Selection {
        at: pos(1, 1),
        ..a(false).unwrap()
    };
    assert_eq!(h.current(at(4, 3), Some(moved)).unwrap().class, 0);
    assert_eq!(h.current(at(1, 1), Some(moved)).unwrap().hero, Some(16));
    assert_eq!(h.current(at(2, 0), None).unwrap().class, 8);
    assert_eq!(h.hero_at(pos(7, 3)), Some(20));
    assert_eq!(h.hero_at(pos(0, 0)), None);
    assert_eq!(h.facts().day_points, 1500);
    // The special ground under a tile.
    assert_eq!(h.base(at(4, 6)).unwrap().ground, 46);
}

#[test]
fn the_hint_by_the_tile_its_object_records() {
    let (_, _, h) = fixture(false);
    let hint = |x, y| h.hint(at(x, y), false, a(false));
    // No object, the coast: the special ground's name, else nothing.
    assert_eq!(hint(0, 1), Hint::Empty);
    assert_eq!(hint(7, 7), Hint::Empty);
    assert_eq!(hint(4, 6), Hint::Object(46));
    // A hero, a town, a monster on its entrance.
    assert_eq!(
        hint(3, 2),
        Hint::Hero {
            id: 32,
            class: 5,
            own_name: false
        }
    );
    assert_eq!(
        hint(2, 2),
        Hint::Town {
            name: TownName::Record(5),
            kind: 0
        }
    );
    assert_eq!(
        hint(5, 4),
        Hint::Monster {
            creature: 13,
            count: 7
        }
    );
    // A body of the class of its entrance's (the garrison); a body whose entrance a boat holds
    // (the shipyard, the boat taken off); one whose entrance records another (the tent's under
    // the chest).
    assert_eq!(hint(2, 4), Hint::Object(33));
    assert_eq!(hint(5, 2), Hint::Object(87));
    assert_eq!(hint(6, 6), Hint::Object(101));
    // A class without a case of its own, and an Arena of which the viewer knows nothing (no
    // visits in these facts): its name alone (T7b2, F3-5).
    assert_eq!(hint(6, 4), Hint::Object(101));
    assert_eq!(hint(5, 6), Hint::Object(4));
    // Off the map, nothing.
    assert_eq!(h.hint(at(8, 8), false, None), Hint::Empty);
    // The selected hero lifted: its tile shows what lies under it, but at the view's middle.
    assert_eq!(h.hint(at(4, 3), false, a(true)), Hint::Empty);
    assert_eq!(
        h.hint(at(4, 3), true, a(true)),
        Hint::Hero {
            id: 16,
            class: 2,
            own_name: false
        }
    );
}

#[test]
fn the_hint_of_a_hero_word_town_and_monster_without_them() {
    let (art, live, _) = fixture(false);
    let mut facts = facts();
    facts.towns.clear();
    facts.words[3] = None;
    facts.heroes[2].0 = 40;
    let t = tables();
    let mut live = Live {
        hover: Some(facts),
        ..live
    };
    // A hero's index nowhere in the facts: from the list, else none.
    live.heroes.truncate(3);
    let lists = [DrawLists::build(&art, &live, &shapes_of(&art), 0).unwrap()];
    let h = Hover::new(&art, &live, &t.records, &lists).unwrap();
    assert_eq!(
        h.hint(at(3, 2), false, None),
        Hint::Hero {
            id: 40,
            class: 5,
            own_name: false
        }
    );
    assert_eq!(h.hint(at(2, 2), false, None), Hint::Empty);
    assert_eq!(
        h.hint(at(5, 4), false, None),
        Hint::Monster {
            creature: 13,
            count: 0
        }
    );
    assert_eq!(h.hero(20), Some((20, 3, true)));
    assert_eq!(h.hero(99), None);
    // Without facts, no mouse-over.
    let bare = Live {
        hover: None,
        ..live
    };
    assert!(Hover::new(&art, &bare, &t.records, &lists).is_none());
}

/// The shapes `map_with` gives `art`'s objects.
fn shapes_of(art: &MapArt) -> objects::Shapes {
    let wide = [0, 1, 2, 10];
    let mut shapes = objects::Shapes::default();
    for (i, t) in art.templates.iter().enumerate() {
        shapes.insert(
            &t.def,
            objects::Shape {
                width: if wide.contains(&i) { 2 } else { 1 },
                height: 1,
                colour: [0xff; 6],
                shadow: [0xff; 6],
                frames: 1,
            },
        );
    }
    shapes
}

#[test]
fn a_monsters_body_without_its_entrance_has_no_hint() {
    // The client's fix (MCL-Q27 (a)): the original's case 54 writes nothing there, its bar
    // keeping the buffer's last text (0x40C342).
    let objects = [(template(0, 54, 1, &[(0, 0)], &[]), (2, 2))];
    let (art, mut live, shapes) = map_with(&objects, &[]);
    let mut f = facts();
    f.words = vec![Some(3)];
    f.armed = vec![false];
    f.heroes.clear();
    live.hover = Some(f);
    let lists = [DrawLists::build(&art, &live, &shapes, 0).unwrap()];
    let h = Hover::new(&art, &live, &tables().records, &lists).unwrap();
    assert_eq!(h.hint(at(2, 2), false, None), Hint::Empty);
}

#[test]
fn an_ally_s_town_s_entrance() {
    // E24 M8 T10: Red's town (body (2, 2), entrance (3, 2) under Blue's hero), asked for its ally,
    // colour 2, for its owner and for Blue; an ally's shipyard and a tile not explored are none.
    let (_, _, h) = fixture(false);
    let door = Some(pos(3, 2));
    assert_eq!(h.ally_door(at(2, 2), 2), door);
    assert_eq!(h.ally_door(at(2, 2), 0), None);
    assert_eq!(h.ally_door(at(2, 2), 1), None);
    assert_eq!(h.ally_door(at(5, 2), 0), None);
    assert_eq!(h.ally_door(at(0, 6), 2), None);
}

#[test]
fn the_cursor_without_a_hero_selected() {
    let (_, _, h) = fixture(false);
    let cursor = |x, y| {
        let c = h.cursor(at(x, y), None, true);
        (c.frame, c.action)
    };
    // Red's town (its body), Red's hero B, an ally's shipyard.
    assert_eq!(cursor(2, 2), (frame::TOWN, 3));
    assert_eq!(cursor(7, 3), (frame::HERO, 2));
    assert_eq!(cursor(5, 2), (frame::BOARD, 8));
    // Blue's hero, Blue's garrison, the tree, a tile not explored, off the map: the arrow.
    for (x, y) in [(3, 2), (2, 4), (2, 5), (0, 6), (8, 0)] {
        assert_eq!(cursor(x, y), (frame::ARROW, -1), "({x}, {y})");
    }
}

#[test]
fn the_cursor_of_a_hero_on_land() {
    let (_, _, h) = fixture(false);
    let cursor = |x, y| {
        let c = h.cursor(at(x, y), a(false), true);
        (c.frame, c.action)
    };
    let day = |kind: u32, days: u32| kind + frame::DAY * days;
    // Itself; the bodies of Red's town and an ally's shipyard; the tree's and Blue's garrison's.
    assert_eq!(cursor(4, 3), (frame::HERO, 2));
    assert_eq!(cursor(2, 2), (frame::TOWN, 5));
    assert_eq!(cursor(5, 2), (frame::BOARD, 8));
    assert_eq!(cursor(2, 5), (frame::ARROW, -1));
    assert_eq!(cursor(2, 4), (frame::ARROW, -1));
    // Water: only a hero, a boat or a shipwreck there.
    assert_eq!(cursor(0, 0), (frame::ARROW, -1));
    assert_eq!(cursor(2, 0), (day(frame::BOARD, 1), 1));
    assert_eq!(cursor(1, 0), (day(frame::VISIT, 1), 1));
    // Guarded: empty land and an object entered (the arena) attack, one visited from beside it
    // (the chest, the campfire) not.
    assert_eq!(cursor(4, 4), (frame::ATTACK, 1));
    assert_eq!(cursor(5, 6), (day(frame::ATTACK, 3), 1));
    assert_eq!(cursor(6, 4), (day(frame::VISIT, 1), 1));
    assert_eq!(cursor(1, 5), (day(frame::VISIT, 1), 1));
    // The monster, Blue's garrison's armed entrance, Blue's hero, Red's hero B.
    assert_eq!(cursor(5, 4), (day(frame::ATTACK, 1), 1));
    assert_eq!(cursor(3, 4), (day(frame::ATTACK, 1), 1));
    assert_eq!(cursor(3, 2), (day(frame::ATTACK, 1), 1));
    assert_eq!(cursor(7, 3), (day(frame::EXCHANGE, 1), 1));
    // The coast from land; empty land two days away.
    assert_eq!(cursor(7, 7), (day(frame::MOVE, 1), 1));
    assert_eq!(cursor(0, 7), (day(frame::MOVE, 2), 1));
    // No cost given, or the reach stale after a walk: the arrow.
    assert_eq!(cursor(1, 1), (frame::ARROW, -1));
    assert_eq!(h.cursor(at(4, 4), a(false), false).frame, frame::ARROW);
}

#[test]
fn the_cursor_at_an_own_or_unarmed_entrance() {
    let (art, live, _) = fixture(false);
    let mut f = facts();
    // The garrison Red's ally's and unarmed; Red's town unarmed.
    f.armed = vec![false; 12];
    let mut live = Live {
        hover: Some(f),
        ..live
    };
    live.objects[2].owner = Some(2);
    live.heroes.truncate(2);
    live.hover.as_mut().unwrap().heroes.truncate(2);
    let lists = [DrawLists::build(&art, &live, &shapes_of(&art), 0).unwrap()];
    let h = Hover::new(&art, &live, &tables().records, &lists).unwrap();
    let frame = |x, y| h.cursor(at(x, y), a(false), true).frame;
    // An ally's garrison and Red's town: visited.
    assert_eq!(frame(3, 4), frame::VISIT + frame::DAY);
    assert_eq!(frame(3, 2), frame::VISIT + frame::DAY);
    // Blue's: unarmed, visited too.
    live.objects[2].owner = Some(1);
    let h = Hover::new(&art, &live, &tables().records, &lists).unwrap();
    assert_eq!(
        h.cursor(at(3, 4), a(false), true).frame,
        frame::VISIT + frame::DAY
    );
}

#[test]
fn the_cursor_of_a_hero_in_a_boat() {
    let (_, _, h) = fixture(true);
    let cursor = |x, y| {
        let c = h.cursor(at(x, y), a(false), true);
        (c.frame, c.action)
    };
    // Land but the coast: the arrow; the coast: a landing.
    assert_eq!(cursor(0, 7), (frame::ARROW, -1));
    assert_eq!(cursor(7, 7), (frame::DISEMBARK + frame::DAY, 1));
    // Water: the sail, a visit from the boat by days, another boat nothing.
    assert_eq!(cursor(0, 0), (frame::BOARD + frame::DAY, 1));
    assert_eq!(cursor(1, 0), (frame::SAIL_VISIT + 1, 1));
    assert_eq!(cursor(2, 0), (frame::DAY, -1));
}

#[test]
fn the_cursor_on_another_level_than_the_hero() {
    let (mut art, mut live, shapes) = map_with(&[], &[]);
    let water: Vec<TileArt> = art.tiles.clone();
    art.tiles.extend(water);
    art.levels = 2;
    live.explored = Explored::all(8, 2, true);
    let mut f = facts();
    f.words.clear();
    f.armed.clear();
    f.heroes.clear();
    f.guarded = Explored::all(8, 2, false);
    live.hover = Some(f);
    let lists = [
        DrawLists::build(&art, &live, &shapes, 0).unwrap(),
        DrawLists::build(&art, &live, &shapes, 1).unwrap(),
    ];
    let h = Hover::new(&art, &live, &tables().records, &lists).unwrap();
    assert_eq!(h.cursor([4, 4, 1], a(false), true).frame, frame::ARROW);
    assert_eq!(h.base([4, 4, 1]).unwrap().class, 0);
}

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map-hint": { "0": "World Map" }, "object": { "46": "Magic Plains" }, "#,
        r#""hero": { "16": "Mephala" }, "hero-class": { "2": "Ranger" }, "#,
        r#""town-name": { "5": "Arcton" }, "town-type": { "0": "Castle" }, "#,
        r#""creature": { "13_one": "Archangel", "13_other": "Archangels" }, "#,
        r#""map": { "hint": { "hero": "{{name}} the {{class}}", "town": "{{name}}, {{type}}", "#,
        r#""monster": "{{size}} {{creature}}", "more": " {{text}}", "visited": "(seen)", "#,
        r#""not-visited": "(unseen)" }, "#,
        r#""army": { "0": "A few", "1": "Several", "8": "A Legion of" } } , "#,
        r#""map-bonus": { "1": "(bonus)" } }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn a_hints_text() {
    let t = texts();
    let names = BTreeMap::from([(20, "Own".to_string())]);
    let text = |h: Hint| h.text(&names, &t);
    assert_eq!(text(Hint::Empty), "");
    assert_eq!(text(Hint::Panel(0)), "World Map");
    assert_eq!(text(Hint::Object(46)), "Magic Plains");
    assert_eq!(text(Hint::Object(232)), "");
    let hero = |id, own_name| Hint::Hero {
        id,
        class: 2,
        own_name,
    };
    assert_eq!(text(hero(16, false)), "Mephala the Ranger");
    assert_eq!(text(hero(20, true)), "Own the Ranger");
    assert_eq!(
        text(Hint::Town {
            name: TownName::Record(5),
            kind: 0
        }),
        "Arcton, Castle"
    );
    let monster = |creature, count| Hint::Monster { creature, count };
    // A size word names the plural for one too: its number is not told (MCL-Q200, the user).
    assert_eq!(text(monster(13, 1)), "A few Archangels");
    assert_eq!(text(monster(13, 4)), "A few Archangels");
    assert_eq!(text(monster(13, 5)), "Several Archangels");
    assert_eq!(text(monster(13, 1000)), "A Legion of Archangels");
    assert_eq!(text(monster(151, 1)), "A few ");
    // T7b2 (F3-3): an entry past the catalogue's family is empty, not its key.
    assert_eq!(text(monster(150, 1)), "A few ");
    assert_eq!(text(hero(200, false)), " the Ranger");
    assert_eq!(
        text(Hint::Town {
            name: TownName::Record(999),
            kind: 12
        }),
        ", "
    );
    // E24 M4 T3b2: a town the map names.
    assert_eq!(
        text(Hint::Town {
            name: TownName::Own("Brightmoor".into()),
            kind: 0
        }),
        "Brightmoor, Castle"
    );
    let visits = |bonus, visited| Hint::Visits {
        class: 46,
        bonus,
        visited,
    };
    assert_eq!(
        text(visits(Some(1), Some(true))),
        "Magic Plains (bonus) (seen)"
    );
    assert_eq!(text(visits(None, Some(false))), "Magic Plains (unseen)");
    assert_eq!(text(visits(Some(1), None)), "Magic Plains (bonus)");
}

pub(crate) fn kingdom() -> Kingdom {
    Kingdom {
        heroes: vec![KingdomHero::default(); 2],
        towns: vec![KingdomTown::default()],
        selected: Selected::Hero(0),
        ..Kingdom::default()
    }
}

#[test]
fn the_panels_items_under_the_mouse() {
    let l = layout();
    let panels = PanelItems::new(&l);
    let all = |_| true;
    assert_eq!(panels.at([700, 98], all), Some(id::MINIMAP));
    assert_eq!(panels.at([607, 395], all), Some(2));
    // Inside the status window, the area under it (the window's items are its own panel's).
    assert_eq!(panels.at([700, 480], all), Some(2));
    // Over the status bar the chat's edit, added last.
    assert_eq!(panels.at([300, 565], all), Some(id::EDIT));
    // Over the resource bar, the frame between the panels: none.
    assert_eq!(panels.at([60, 580], all), None);
    assert_eq!(panels.at([604, 180], all), None);
    // A layout's picture without a size takes no mouse; a dialog without a status bar has no
    // edit.
    let mut bare = layout();
    bare.dialog.items.retain(|i| i.id() != id::STATUS_BAR);
    let picture = "kind = \"picture\"\nid = 999\npicture = \"x.pcx\"\nat = [0, 0]";
    bare.dialog.items.push(toml::from_str(picture).unwrap());
    let bare = PanelItems::new(&bare);
    assert_eq!(bare.at([300, 565], all), None);
    assert_eq!(bare.at([1, 1], all), None);
    // An item that takes no mouse is passed over.
    assert_eq!(panels.at([727, 212], |i| i != id::UNDERGROUND), None);
    // The hero list's slot: its frame, then its portrait.
    assert_eq!(panels.at([641, 228], all), Some(id::FRAMES));
    assert_eq!(
        panels.at([641, 228], |i| i != id::FRAMES),
        Some(id::PORTRAITS)
    );
}

#[test]
fn which_items_take_the_mouse() {
    let k = kingdom();
    let on = Buttons {
        move_hero: false,
        next_hero: true,
        left: false,
        off: false,
        sleep: false,
    };
    // Disabled on one level, enabled on two; the quest log takes it, disabled or not.
    assert!(!takes(id::UNDERGROUND, &k, on, 1));
    assert!(takes(id::UNDERGROUND, &k, on, 2));
    assert!(takes(id::QUESTS, &k, on, 1));
    assert!(!takes(id::MOVE_HERO, &k, on, 1));
    assert!(takes(id::NEXT_HERO, &k, on, 1));
    // The lists: a slot holding a hero or a town, the frames always.
    assert!(takes(id::PORTRAITS + 1, &k, on, 1));
    assert!(!takes(id::PORTRAITS + 2, &k, on, 1));
    assert!(takes(id::MOVEMENT + 1, &k, on, 1) && !takes(id::MANA + 2, &k, on, 1));
    assert!(takes(id::TOWN_PICTURES, &k, on, 1));
    assert!(!takes(id::TOWN_PICTURES + 1, &k, on, 1));
    assert!(takes(id::FRAMES + 4, &k, on, 1));
    assert!(takes(id::MINIMAP, &k, on, 1));
}

#[test]
fn the_panels_hint_by_its_item() {
    let k = kingdom();
    let f = facts();
    let hint = |item| panel_hint(item, &k, Some(&f));
    assert_eq!(hint(None), Hint::Empty);
    assert_eq!(hint(Some(id::MINIMAP)), Hint::Panel(0));
    assert_eq!(hint(Some(12)), Hint::Panel(11));
    assert_eq!(hint(Some(id::HEROES[1])), Hint::Panel(13));
    assert_eq!(hint(Some(id::TOWNS[0])), Hint::Panel(15));
    assert_eq!(hint(Some(id::TOWNS[1])), Hint::Panel(16));
    assert_eq!(hint(Some(id::STATUS_BAR)), Hint::Panel(26));
    for item in [0, id::EDIT, 37, 1001, 2000] {
        assert_eq!(hint(Some(item)), Hint::Empty, "{item}");
    }
    // The hero list's slots: portraits, bars and frames; past the list, nothing.
    let b = Hint::Hero {
        id: 20,
        class: 3,
        own_name: true,
    };
    for item in [16, 21, 26, 40] {
        assert_eq!(hint(Some(item)), b, "{item}");
    }
    assert_eq!(hint(Some(id::FRAMES + 2)), Hint::Empty);
    assert_eq!(
        hint(Some(id::TOWN_PICTURES)),
        Hint::Town {
            name: TownName::Record(5),
            kind: 0
        }
    );
    assert_eq!(hint(Some(id::TOWN_PICTURES + 1)), Hint::Empty);
    // Without facts the slots name nothing.
    assert_eq!(panel_hint(Some(id::PORTRAITS), &k, None), Hint::Empty);
    assert_eq!(panel_hint(Some(id::TOWN_PICTURES), &k, None), Hint::Empty);
}

#[test]
fn a_stills_parked_hint() {
    let (_, mut live, _) = fixture(false);
    live.kingdom = kingdom();
    let l = layout();
    // The parking over the adventure options.
    assert_eq!(parked_hint(&l, &live, 1, [700, 300]), Hint::Panel(8));
    live.buttons = Some(Buttons {
        move_hero: true,
        next_hero: true,
        left: false,
        off: false,
        sleep: false,
    });
    assert_eq!(parked_hint(&l, &live, 1, [695, 276]), Hint::Panel(6));
}

#[test]
fn a_held_buttons_box() {
    // A button held follows the mouse in and out of its own box (E24 M3 T6b1).
    let panels = PanelItems::new(&layout());
    assert!(panels.holds(3, [679, 196]) && panels.holds(3, [710, 227]));
    assert!(!panels.holds(3, [711, 212]) && !panels.holds(3, [695, 228]));
    assert!(!panels.holds(999, [695, 212]));
}

#[test]
fn a_town_named_by_its_map_in_the_facts() {
    let text = FACTS.replace("towns = [[5, 0]]", r#"towns = [["Brightmoor", 0], [6, 1]]"#);
    let value: toml::Value = toml::from_str(&text).unwrap();
    let f = Facts::read(&value, 12, 3, 8, 1).unwrap();
    assert_eq!(
        f.towns,
        [
            (TownName::Own("Brightmoor".into()), 0),
            (TownName::Record(6), 1)
        ]
    );
}

#[test]
fn two_mouse_overs_compared_over_every_tile() {
    let (art, live, hover) = fixture(false);
    let t = texts();
    let names = BTreeMap::new();
    let k = kingdom();
    // The selected hero: the list's first (A) where the live part has it, with its points.
    assert_eq!(
        hover.start_selection(&k),
        Some(Selection {
            id: 16,
            at: pos(4, 3),
            lifted: false,
            points: 0,
        })
    );
    let town = Kingdom {
        selected: Selected::Town(0),
        ..kingdom()
    };
    assert_eq!(hover.start_selection(&town), None);
    let far = Kingdom {
        selected: Selected::Hero(9),
        ..kingdom()
    };
    assert_eq!(hover.start_selection(&far), None);
    // A listed hero the live part's heroes do not have.
    let mut gone = live.clone();
    let mut facts = gone.hover.clone().unwrap();
    facts.hero_list = vec![(99, 2, false)];
    gone.hover = Some(facts);
    let lists = [DrawLists::build(&art, &gone, &shapes_of(&art), 0).unwrap()];
    let missing = Hover::new(&art, &gone, &tables().records, &lists).unwrap();
    assert_eq!(missing.start_selection(&k), None);
    assert!(hover.differences(&k, &hover, &k, &names, &t).is_empty());
    // Another start: the town renamed, the monster's count a word lower, the garrison unarmed,
    // a tile unexplored, nothing selected.
    let mut other = live.clone();
    let mut facts = other.hover.clone().unwrap();
    facts.towns[0].0 = TownName::Record(999);
    facts.words[3] = Some(1);
    facts.armed[2] = false;
    other.hover = Some(facts);
    other.explored.set(0, 7, 0, false);
    let lists = [DrawLists::build(&art, &other, &shapes_of(&art), 0).unwrap()];
    let theirs = Hover::new(&art, &other, &tables().records, &lists).unwrap();
    let found = hover.differences(&k, &theirs, &town, &names, &t);
    assert_eq!(found[0], "the selected hero differs");
    assert!(found.iter().any(|f| f.contains("(5, 4, 0)")), "{found:?}");
    assert!(
        found.iter().any(|f| f.ends_with("tiles' explored differ")),
        "{found:?}"
    );
    assert!(
        found.iter().any(|f| f.starts_with("the cursor over")),
        "{found:?}"
    );
    // Past the named tiles' count the rest are counted.
    let mut many = live.clone();
    let mut facts = many.hover.clone().unwrap();
    facts.heroes = vec![(99, false); 3];
    facts.hero_list.clear();
    facts.towns.clear();
    facts.words = vec![Some(4095); facts.words.len()];
    facts.visits = vec![
        Visit {
            known: true,
            visited: Some(true),
        };
        facts.words.len()
    ];
    many.hover = Some(facts);
    let lists = [DrawLists::build(&art, &many, &shapes_of(&art), 0).unwrap()];
    let theirs = Hover::new(&art, &many, &tables().records, &lists).unwrap();
    let found = hover.differences(&k, &theirs, &k, &names, &t);
    assert!(
        found.iter().any(|f| f.ends_with("more hints differ")),
        "{found:?}"
    );
}

#[test]
fn the_towns_the_map_names_named_from_it() {
    let text = FACTS.replace(
        "towns = [[5, 0]]",
        "towns = [[65535, 0], [65535, 1], [65535, 2], [6, 3]]",
    );
    let value: toml::Value = toml::from_str(&text).unwrap();
    let mut f = Facts::read(&value, 12, 3, 8, 1).unwrap();
    f.name_towns(&[Some("Brightmoor".into()), None]);
    assert_eq!(
        f.towns,
        [
            (TownName::Own("Brightmoor".into()), 0),
            (TownName::Record(MAP_TOWN_NAME), 1),
            (TownName::Record(MAP_TOWN_NAME), 2),
            (TownName::Record(6), 3)
        ]
    );
}

#[test]
fn a_revealed_object_s_class_and_word_are_the_mouse_over_s() {
    // E24 M5 T9a (`MCL-STUB-18` lifted): the chest at (6, 4) read as a monster of creature 7 with
    // its word (the tiles and the facts); an object past the map's objects changes nothing.
    let (_, _, hover) = fixture(false);
    let mut h = (*hover).clone();
    let chest = |h: &Hover| h.base(at(6, 4)).map(|t| (t.class, t.subclass, t.word));
    assert_eq!(chest(&h), Some((101, 0, Some(0))));
    h.became(4, 54, 7);
    h.word(4, 20);
    assert_eq!(chest(&h), Some((54, 7, Some(20))));
    assert_eq!(h.facts().words[4], Some(20));
    let before = h.clone();
    h.became(99, 54, 7);
    h.word(99, 20);
    assert_eq!(h, before);
}

#[test]
fn the_mouse_over_follows_the_view_s_changes() {
    // E24 M5 T8 (R2-2): tiles explored since the start, objects taken off the map (each tile what
    // lies under its object, under two taken none), an owner changed and heroes moved.
    let (_, _, hover) = fixture(false);
    let mut h = (*hover).clone();
    assert!(!h.explored(at(0, 6)));
    h.explore(&[pos(0, 6)]);
    assert!(h.explored(at(0, 6)));
    // The two objects on (7, 6): the top one taken, the other shows; both taken, none (the land's
    // class); the tile beside the first, which it blocks, its own ground.
    let top = h.base(at(7, 6)).unwrap().object.unwrap();
    let other = 10 + 11 - top;
    h.take(&[top]);
    assert_eq!(h.base(at(7, 6)).unwrap().object, Some(other));
    h.take(&[other]);
    let bare = h.base(at(7, 6)).unwrap();
    assert_eq!((bare.object, bare.class, bare.entrance), (None, 0, false));
    assert_eq!(h.base(at(6, 6)).unwrap().object, None);
    // The monster on (5, 4) taken: its tile its ground's.
    assert_eq!(h.base(at(5, 4)).unwrap().class, 54);
    h.take(&[3]);
    assert_eq!(h.base(at(5, 4)).unwrap().object, None);
    // Blue's garrison on (3, 4) flagged by colour 5: its tile's owner, its own.
    assert_eq!(h.base(at(3, 4)).unwrap().owner, Some(1));
    h.own(2, Some(5));
    assert_eq!(h.base(at(3, 4)).unwrap().owner, Some(5));
    assert_eq!(h.owners[2], Some(5));
    // An object the cursor finds no owner of by its tile (E24 M5 T8, F3, R3-3: a mine's; here the
    // chest on (6, 4)): its owner the object's.
    assert_eq!((h.owner(2), h.owner(3), h.owner(99)), (Some(5), None, None));
    h.own(4, Some(3));
    assert_eq!(
        (h.owner(4), h.base(at(6, 4)).unwrap().owner),
        (Some(3), None)
    );
    // A hero walked: placed where the loop has it.
    let tiles = [pos(4, 3), pos(7, 3), pos(3, 2)];
    assert!(h.placed(tiles));
    let moved = [pos(4, 4), pos(7, 3), pos(3, 2)];
    assert!(!h.placed(moved));
    h.place(moved);
    assert!(h.placed(moved));
    assert_eq!(
        (h.hero_at(pos(4, 4)), h.hero_at(pos(4, 3))),
        (Some(16), None)
    );
}

#[test]
fn an_object_come_onto_the_map_is_its_tile_s_and_the_boats_follow() {
    // E24 M8 T9 (R3-7): a monster added in play its tile's entrance, over what lies there; a Hole
    // only where nothing lies; each found by a visit laid out before it came (`Hover::laid`), and
    // no more once taken. R3-6: the empty boats and a hero's own as the timeline has them.
    use crate::live::{Boat, Facing, LiveBoat};
    use crate::timeline::{Added, Boats};
    let (_, _, hover) = fixture(false);
    let mut h = (*hover).clone();
    let added = |object, x, y, class| Added {
        object,
        at: pos(x, y),
        class,
        subclass: 7,
    };
    let (monster, over, hole) = (
        added(20, 4, 5, 54),
        added(21, 4, 4, 124),
        added(22, 6, 4, 124),
    );
    h.expect(&[monster, over, hole]);
    let tile = |h: &Hover, x, y| h.laid(at(x, y)).map(|t| (t.object, t.class, t.entrance));
    assert_eq!(tile(&h, 4, 5), Some((Some(20), 54, true)));
    assert_eq!(h.base(at(4, 5)).unwrap().object, None);
    assert_eq!(tile(&h, 4, 4), Some((Some(21), 124, false)));
    // Nothing on the chest's tile but the chest; off the map nothing.
    assert_eq!(tile(&h, 6, 4).unwrap().0, Some(4));
    assert_eq!(tile(&h, 99, 0), None);
    for a in [monster, monster, over, hole, added(23, 99, 99, 54)] {
        h.come(&a);
    }
    assert_eq!(h.base(at(4, 5)).unwrap().object, Some(20));
    assert_eq!(h.base(at(6, 4)).unwrap().object, Some(4));
    // A grown one's are this one's too.
    let mut kept = (*hover).clone();
    kept.graft(&h);
    assert_eq!(kept.expected, h.expected);
    h.take(&[20]);
    assert_eq!(h.base(at(4, 5)).unwrap().object, None);
    assert_eq!(tile(&h, 4, 5).unwrap().0, None);
    // The tiles hidden again.
    h.explore(&[pos(0, 6)]);
    h.hide(&[pos(0, 6)]);
    assert!(!h.explored(at(0, 6)));
    let mut boats = Boats {
        empty: vec![LiveBoat {
            at: pos(5, 5),
            kind: 0,
            facing: Facing::Right,
        }],
        sailed: vec![None; 3],
    };
    assert!(!h.moored(&boats));
    h.moor(&boats);
    assert!(h.moored(&boats));
    boats.sailed[1] = Some(Boat { kind: 0, colour: 0 });
    assert!(!h.moored(&boats));
    h.moor(&boats);
    assert!(h.heroes[1].boat && h.boats == [pos(5, 5)]);
}

#[test]
fn a_hero_taken_off_the_map_shows_what_lies_under_it() {
    // E24 M7 T3b2a (design-m7 §7.23): hero A gone into a garrison: its tile no hero's, selected
    // or not; B still on its tile; a place past the map's heroes taken off changes nothing.
    let (_, _, h) = fixture(false);
    let mut h = Arc::unwrap_or_clone(h);
    h.leave(0);
    h.leave(9);
    assert_eq!(h.hero_at(pos(4, 3)), None);
    assert_eq!(h.current(at(4, 3), None).unwrap().class, 0);
    assert_eq!(h.current(at(4, 3), a(false)).unwrap().class, 0);
    assert_eq!(h.hero_at(pos(7, 3)), Some(20));
    // A hero of A's record come out again onto its tile, after the map's heroes: its own.
    h.see(&hero(4, 3, 0, 7), 16, false);
    assert_eq!(h.hero_at(pos(4, 3)), Some(16));
    assert_eq!(h.current(at(4, 3), a(false)).unwrap().hero, Some(16));
}

#[test]
fn the_hero_list_given_again_takes_its_heroes_classes_and_names() {
    // E24 M7 T3b2a: each slot's record index and map hero; one without a known map hero its
    // record index alone, class 0.
    let (_, _, h) = fixture(false);
    let mut h = Arc::unwrap_or_clone(h);
    h.relist(&[(20, Some(1)), (55, None), (16, Some(9))]);
    assert_eq!(
        h.facts().hero_list,
        [(20, 3, true), (55, 0, false), (16, 0, false)]
    );
}

/// The fixture's mouse-over as a view told its first ten objects at its start (E24 M8 T2b3b2),
/// the tent and the chest at (7, 6) told later, that tile and its row's (6, 6) not explored at
/// the start; and the start's built again with the twelve.
pub(crate) fn told_later() -> (Arc<Hover>, Arc<Hover>) {
    let (art, mut live, _) = fixture(false);
    for x in [6, 7] {
        live.explored.set(x, 6, 0, false);
    }
    let t = tables();
    let shapes = shapes_of(&art);
    let grown = {
        let lists = [DrawLists::build(&art, &live, &shapes, 0).unwrap()];
        Hover::new(&art, &live, &t.records, &lists).unwrap()
    };
    let (mut first, mut at_start) = (art, live);
    first.objects.truncate(10);
    at_start.objects.truncate(10);
    let facts = at_start.hover.as_mut().unwrap();
    facts.words.truncate(10);
    facts.armed.truncate(10);
    let lists = [DrawLists::build(&first, &at_start, &shapes, 0).unwrap()];
    let hover = Hover::new(&first, &at_start, &t.records, &lists).unwrap();
    (hover, grown)
}

#[test]
fn objects_told_later_are_grafted_on_the_tiles_not_explored() {
    // E24 M8 T2b3b2: the start's mouse-over grown with the objects a reveal told, grafted on a
    // loop's: the tiles it has not explored take the grown records, an explored one keeps what
    // the view did to it, the new objects their owners, entrances and facts.
    let (start, grown) = told_later();
    let mut hover = (*start).clone();
    let tent = [7, 6, 0];
    assert_ne!(hover.base(tent), grown.base(tent));
    // A loop that took the chest at (6, 4) off its explored tile.
    let chest = [6, 4, 0];
    hover.take(&[4]);
    let taken = hover.base(chest);
    assert_ne!(taken, grown.base(chest));
    hover.graft(&grown);
    assert_eq!(hover.base(tent), grown.base(tent));
    assert_eq!(hover.base([6, 6, 0]), grown.base([6, 6, 0]));
    assert_eq!(hover.base(chest), taken);
    assert_eq!(hover.facts().words.len(), 12);
    assert_eq!(hover.facts().armed.len(), 12);
    assert_eq!(hover.owner(11), grown.owner(11));
    // The tent's tile records what lies under the chest, as the grown start's.
    hover.take(&[11]);
    let mut again = (*grown).clone();
    again.take(&[11]);
    assert_eq!(hover.base(tent), again.base(tent));
    // Grafted again: nothing new.
    let before = hover.clone();
    hover.graft(&grown);
    assert_eq!(hover.facts(), before.facts());
}

#[test]
fn facts_told_more_objects_know_nothing_of_them() {
    // E24 M8 T2b3b2: an object the view does not show: no word, unarmed, its kind not known and no
    // mark; visits and scopes a live part wrote none of stay none.
    let mut facts = facts();
    facts.visits = vec![Visit::default(); 12];
    facts.scopes = vec![Scope::Object; 12];
    facts.tell(14);
    assert_eq!(facts.words[12..], [None, None]);
    assert_eq!(facts.armed[12..], [false, false]);
    assert_eq!(facts.visits[12..], [Visit::default(); 2]);
    assert_eq!(facts.scopes[12..], [Scope::None, Scope::None]);
    // Fewer than held: nothing changes.
    facts.tell(3);
    assert_eq!(facts.words.len(), 14);
    let mut bare = self::facts();
    bare.tell(13);
    assert!(bare.visits.is_empty() && bare.scopes.is_empty());
    assert_eq!(bare.words.len(), 13);
}
