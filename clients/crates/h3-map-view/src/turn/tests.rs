use super::*;
use crate::asks::Fade;
use h3_protocol::wire::game::StepEnd;

use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map": { "turn": { "end": "End?", "new": "New?", "load": "Load?", "hand-over": "{{player}}'s turn.", "#,
        r#""under-attack": "{{player}}'s {{kind}} is under attack!", "attacked_town": "Town", "#,
        r#""attacked_hero": "Hero", "attacked_garrison": "garrison", "#,
        r#""month": "Month of the {{name}}.", "#,
        r#""month-creature": "Month of the {{creature}}: {{creature}}!", "plague": "PLAGUE", "#,
        r#""week": "Week of the {{name}}.", "#,
        r#""week-creature": "Week of the {{creature}}: {{creature}} +5", "#,
        r#""week-deity": "Week of the {{creature}}: {{creature}} {{growth}}, {{other}} {{growth}}" } }, "#,
        r#""week-name": { "4": "Rat" }, "month-name": { "6": "Locust" }, "#,
        r#""creature": { "4_one": "griffin", "4_other": "griffins", "42_one": "Imp", "#,
        r#""43_one": "Familiar", "127_one": "Storm Elemental" }, "#,
        r#""player-colour": { "1": "blue" } }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn art() -> TurnArt {
    TurnArt {
        asked: 3000,
        week: "newweek.wav".to_string(),
        month: "newmonth.wav".to_string(),
        deity: [42, 43],
        town_days: 7,
        computer: Vec::new(),
        cover: "NewWeek.wav".to_string(),
        wait: 4000,
        covered: 9_999_999,
    }
}

fn date(month: u16, week: u16, day: u16) -> Date {
    Date { month, week, day }
}

#[test]
fn a_weeks_first_day_but_the_games_first() {
    assert!(!starts_week(date(1, 1, 1)));
    assert!(starts_week(date(1, 2, 1)));
    assert!(starts_week(date(2, 1, 1)));
    assert!(!starts_week(date(2, 1, 2)));
    assert_eq!(sound(&art(), date(1, 2, 1)), "newweek.wav");
    assert_eq!(sound(&art(), date(2, 1, 1)), "newmonth.wav");
    assert_eq!(week_key(4), "week-name.4");
    assert_eq!(month_key(6), "month-name.6");
    assert_eq!(question(&texts()), "End?");
    assert_eq!(leaves(&texts()), ["New?", "Load?"]);
}

#[test]
fn the_weeks_message_by_its_kind() {
    let (t, a) = (texts(), art());
    let week = |w, m, d| message(&t, &a, (d, w, m), 15);
    // Not a week's first day: none.
    assert_eq!(
        week(Calendar::Named(4), Calendar::Named(0), date(1, 1, 7)),
        None
    );
    // A normal week: its name; a creature's: its name upper-cased first, twice (`turn-week`,
    // `turn-week-creature`).
    let second = date(1, 2, 1);
    assert_eq!(
        week(Calendar::Named(4), Calendar::Named(0), second).as_deref(),
        Some("Week of the Rat.")
    );
    assert_eq!(
        week(Calendar::Creature(4), Calendar::Named(0), second).as_deref(),
        Some("Week of the Griffin: Griffin +5")
    );
    assert_eq!(
        week(Calendar::Creature(127), Calendar::Named(0), second).as_deref(),
        Some("Week of the Storm Elemental: Storm Elemental +5")
    );
    // The Deity's (no recording has it): the Imp's name twice, the growth signed, the
    // Familiar's, the growth again.
    assert_eq!(
        week(Calendar::Special, Calendar::Named(0), second).as_deref(),
        Some("Week of the Imp: Imp +15, Familiar +15")
    );
    assert_eq!(
        message(&t, &a, (second, Calendar::Special, Calendar::Named(0)), -2).as_deref(),
        Some("Week of the Imp: Imp -2, Familiar -2")
    );
    // A record's (E24 M5 T4c): the engine's creatures and growth, neither the tables' nor the
    // growth given; an upgrade the level lacks named as its creature; none known, empty names.
    let deity = |creatures| Calendar::Deity {
        creatures,
        bonus: 7,
    };
    let played = |creatures| message(&t, &a, (second, deity(creatures), Calendar::Named(0)), -2);
    assert_eq!(
        played([Some(43), Some(42)]).as_deref(),
        Some("Week of the Familiar: Familiar +7, Imp +7")
    );
    assert_eq!(
        played([Some(42), None]).as_deref(),
        Some("Week of the Imp: Imp +7, Imp +7")
    );
    assert_eq!(
        played([None, None]).as_deref(),
        Some("Week of the :  +7,  +7")
    );
}

#[test]
fn a_months_first_week_shows_the_months_with_a_normal_week() {
    let (t, a) = (texts(), art());
    let first = date(2, 1, 1);
    let month = |w, m| message(&t, &a, (first, w, m), 15);
    assert_eq!(
        month(Calendar::Named(4), Calendar::Named(6)).as_deref(),
        Some("Month of the Locust.")
    );
    assert_eq!(
        month(Calendar::Named(4), Calendar::Creature(4)).as_deref(),
        Some("Month of the Griffin: Griffin!")
    );
    assert_eq!(
        month(Calendar::Named(4), Calendar::Special).as_deref(),
        Some("PLAGUE")
    );
    // A creature's week at a month's start: the week's message.
    assert_eq!(
        month(Calendar::Creature(4), Calendar::Named(6)).as_deref(),
        Some("Week of the Griffin: Griffin +5")
    );
}

#[test]
fn the_first_letter_upper_cased() {
    assert_eq!(upper_first("imp"), "Imp");
    assert_eq!(upper_first("Éclair"), "Éclair");
    assert_eq!(upper_first(""), "");
}

#[test]
fn the_tables_section_reads_from_toml() {
    let section: TurnArt = toml::from_str(
        r#"
        asked = 3000
        week = "newweek.wav"
        month = "newmonth.wav"
        deity = [42, 43]
        town_days = 7
        cover = "NewWeek.wav"
        wait = 4000
        covered = 9999999
        "#,
    )
    .unwrap();
    assert_eq!(section, art());
}

/// A record's other player's turn (E24 M4 T4c): Blue's hero 7 seen from (5, 5) walking east,
/// then a step out of sight, then one back into sight, each told whole (E24 L6, MCL-Q44 (a)); hero 9
/// not shown at the start. Its boats (E24 M4 T4c2): two boardings kept by their steps' places, a
/// landing.
#[test]
fn a_record_s_other_turn_as_walks() {
    use crate::engine::{OtherEnd, OtherStep, OtherTurn, OtherWalk};
    use crate::live::{Facing, LiveBoat};
    use crate::timeline::Sea;
    let at = |x, y| Pos { x, y, z: 0 };
    let hero = |x, owner| LiveHero {
        at: at(x, 5),
        class: 1,
        owner,
        facing: Facing::ALL[2],
        boat: None,
    };
    let map = [hero(1, 0), hero(5, 1)];
    let ids = record_heroes(&[(3, at(1, 5)), (7, at(5, 5)), (8, at(30, 30))], &map);
    assert_eq!(ids, vec![(3, 0), (7, 1)]);
    let step = |from: Option<Pos>, to: Option<Pos>| OtherStep {
        from,
        to,
        unseen: None,
        sea: None,
        facing: None,
    };
    let walk = |hero, steps: Vec<OtherStep>| OtherWalk {
        hero,
        came: None,
        ends: vec![OtherEnd {
            after: steps.len(),
            taken: vec![(at(9, 4), Fade::Pickup)],
            ..OtherEnd::default()
        }],
        steps,
        ..OtherWalk::default()
    };
    let mut other = OtherTurn {
        turn: 1,
        player: 1,
        open: false,
        walks: vec![
            walk(
                7,
                vec![
                    step(Some(at(5, 5)), Some(at(6, 5))),
                    step(Some(at(6, 5)), Some(at(7, 6))),
                    OtherStep {
                        unseen: Some(StepEnd::To),
                        ..step(Some(at(7, 6)), Some(at(8, 6)))
                    },
                    OtherStep {
                        unseen: Some(StepEnd::From),
                        ..step(Some(at(8, 6)), Some(at(9, 6)))
                    },
                ],
            ),
            walk(7, vec![step(Some(at(9, 6)), Some(at(9, 5)))]),
        ],
    };
    let boat = LiveBoat {
        at: at(9, 6),
        kind: 1,
        facing: Facing::ALL[0],
    };
    other.walks[0].steps[1].sea = Some(Sea::Board(1));
    other.walks[0].steps[2].sea = Some(Sea::Board(2));
    other.walks[1].steps[0].sea = Some(Sea::Land(boat));
    let walks = record_walks(&other, &ids, &map, &|at| (at.x == 9).then_some(4)).unwrap();
    let to = |x, y, facing| Hero {
        at: at(x, y),
        facing,
    };
    let taken = |after| End {
        after,
        taken: vec![(at(9, 4), 4, Fade::Pickup)],
        seen: true,
        ..End::default()
    };
    assert_eq!(
        walks,
        vec![
            Steps {
                hero: 1,
                came: None,
                slot: 0,
                steps: vec![
                    to(6, 5, Direction::East),
                    to(7, 6, Direction::SouthEast),
                    to(8, 6, Direction::East),
                    to(9, 6, Direction::East),
                ],
                unseen: Vec::new(),
                out: vec![2],
                sea: vec![(1, Sea::Board(1)), (2, Sea::Board(2))],
                ends: vec![taken(4)],
                seen: Some(true),
                defends: Vec::new(),
                glass: Vec::new(),
            },
            Steps {
                hero: 1,
                came: None,
                slot: 0,
                steps: vec![to(9, 5, Direction::North)],
                unseen: Vec::new(),
                out: Vec::new(),
                sea: vec![(0, Sea::Land(boat))],
                ends: vec![taken(1)],
                seen: Some(true),
                defends: Vec::new(),
                glass: Vec::new(),
            },
        ]
    );
    // A hero the start does not show, a step between tiles apart: refused.
    let unknown = OtherTurn {
        walks: vec![walk(9, vec![])],
        ..other.clone()
    };
    assert!(record_walks(&unknown, &ids, &map, &|_| None).is_err());
    let apart = OtherTurn {
        walks: vec![walk(7, vec![step(Some(at(5, 5)), Some(at(8, 5)))])],
        ..other.clone()
    };
    assert!(record_walks(&apart, &ids, &map, &|_| None).is_err());
    // Out of a garrison (no tile it left): taken unseen, facing as the map hero did.
    let into = OtherTurn {
        walks: vec![walk(7, vec![step(None, Some(at(6, 5)))])],
        ..other.clone()
    };
    let facing = hero_of(&map[1]).facing;
    let walks = record_walks(&into, &ids, &map, &|_| None).unwrap();
    assert_eq!(walks[0].steps, vec![to(6, 5, facing)]);
    assert_eq!(
        (walks[0].unseen.clone(), walks[0].seen),
        (vec![0], Some(false))
    );
    // A first step out of the fog: a step like any other, its hero not seen as it was chosen.
    let first = OtherStep {
        unseen: Some(StepEnd::From),
        ..step(Some(at(6, 6)), Some(at(6, 5)))
    };
    let into = OtherTurn {
        walks: vec![walk(7, vec![first])],
        ..other
    };
    let walks = record_walks(&into, &ids, &map, &|_| None).unwrap();
    assert_eq!(walks[0].steps, vec![to(6, 5, Direction::North)]);
    assert_eq!((walks[0].unseen.len(), walks[0].seen), (0, Some(false)));
    assert!(walks[0].ends[0].seen);
}

#[test]
fn a_record_s_hero_come_into_sight_walks_by_its_look() {
    // E24 M8 T5b3 (design-m8 §8.21): the walks of heroes the start does not show carry their
    // looks (their map heroes the timeline's as they begin: none here), each facing as its look
    // until it steps, by its own record id (two such heroes apart), and their losses by their
    // types.
    use crate::engine::{OtherEnd, OtherStep, OtherTurn, OtherWalk};
    use crate::live::Facing;
    use crate::timeline::SeenHero;
    let at = |x, y| Pos { x, y, z: 0 };
    let look = |x, id, facing| SeenHero {
        hero: LiveHero {
            at: at(x, 5),
            class: 1,
            owner: 1,
            facing,
            boat: None,
        },
        id,
        own_name: false,
    };
    let (north, west) = (look(5, 40, Facing::ALL[0]), look(9, 41, Facing::ALL[6]));
    // The first told no facing at its step (an earlier sighting's), the second its step's (E24 M8
    // T10), whatever it faced before.
    let into = |x, facing| OtherStep {
        from: None,
        to: Some(at(x, 5)),
        unseen: None,
        sea: None,
        facing,
    };
    let walk = |hero, came: SeenHero, x, facing| OtherWalk {
        hero,
        came: Some(came),
        steps: vec![into(x, facing)],
        ends: vec![OtherEnd {
            after: 1,
            gone: vec![came.id],
            ..OtherEnd::default()
        }],
        ..OtherWalk::default()
    };
    let other = OtherTurn {
        turn: 0,
        player: 1,
        open: false,
        walks: vec![
            walk(30, north, 5, None),
            walk(31, west, 9, Some(Facing::ALL[3])),
        ],
    };
    let walks = record_walks(&other, &[], &[], &|_| None).unwrap();
    let facings: Vec<(usize, Option<SeenHero>, Direction, Vec<u8>)> = walks
        .iter()
        .map(|w| (w.hero, w.came, w.steps[0].facing, w.ends[0].gone.clone()))
        .collect();
    assert_eq!(
        facings,
        [
            (usize::MAX, Some(north), Direction::ALL[0], vec![40]),
            (usize::MAX, Some(west), Direction::ALL[3], vec![41]),
        ]
    );
    assert_eq!((walks[0].slot, walks[1].slot), (0, 1));
}

#[test]
fn a_record_s_moves_ends_by_the_steps_kept() {
    // E24 M4 T6 (the reviewer's R1-2, R1-3, R1-5): each move's end by the steps kept, what it takes, removes and flags by the objects' indexes and the heroes
    // it takes off the map by the map's (one the start does not show left out); the record's
    // judgement of the hero's tile at its choice (its first step's start seen) and at each end
    // (seen with its step, out of sight too: E24 L6).
    use crate::engine::{OtherEnd, OtherStep, OtherTurn, OtherWalk};
    use crate::live::Facing;
    let at = |x, y| Pos { x, y, z: 0 };
    let map = [LiveHero {
        at: at(5, 5),
        class: 1,
        owner: 1,
        facing: Facing::ALL[2],
        boat: None,
    }];
    let ids = [(7, 0)];
    let step = |from: Option<Pos>, to: Option<Pos>| OtherStep {
        from,
        to,
        unseen: None,
        sea: None,
        facing: None,
    };
    let other = OtherTurn {
        turn: 0,
        player: 1,
        open: false,
        walks: vec![OtherWalk {
            hero: 7,
            steps: vec![
                step(Some(at(5, 5)), Some(at(6, 5))),
                OtherStep {
                    unseen: Some(StepEnd::To),
                    ..step(Some(at(6, 5)), Some(at(7, 5)))
                },
                OtherStep {
                    unseen: Some(StepEnd::From),
                    ..step(Some(at(7, 5)), Some(at(8, 5)))
                },
                step(Some(at(8, 5)), Some(at(9, 5))),
            ],
            ends: vec![
                OtherEnd {
                    after: 2,
                    taken: vec![(at(7, 4), Fade::Killfade)],
                    ..OtherEnd::default()
                },
                OtherEnd {
                    after: 4,
                    removed: vec![at(10, 5)],
                    flagged: vec![(at(11, 5), 3)],
                    lost: vec![7, 9],
                    ..OtherEnd::default()
                },
            ],
            // The hourglass's levels by the record's steps (E24 L6).
            glass: vec![(0, 1), (2, 4), (4, 6)],
            ..OtherWalk::default()
        }],
    };
    let index = |at: Pos| Some(usize::from(at.x));
    let [walk] = &record_walks(&other, &ids, &map, &index).unwrap()[..] else {
        panic!("one walk");
    };
    assert_eq!(walk.steps.len(), 4);
    assert_eq!((walk.out.clone(), walk.seen), (vec![1], Some(true)));
    assert_eq!(walk.glass, [(0, 1), (2, 4), (4, 6)]);
    assert_eq!(
        walk.ends,
        [
            End {
                after: 2,
                taken: vec![(at(7, 4), 7, Fade::Killfade)],
                seen: true,
                ..End::default()
            },
            End {
                after: 4,
                removed: vec![10],
                flags: vec![(11, 3)],
                lost: vec![0],
                seen: true,
                ..End::default()
            },
        ]
    );
    assert_eq!(map_heroes(&[9, 7], &ids), [0]);
    // What the turn told before its first step in sight (E24 M8 T9): a walk of no hero, its ends'
    // facts alone, no hero of the start's asked for.
    let mut bare = other.clone();
    bare.walks[0] = OtherWalk {
        hero: u16::MAX,
        ends: vec![OtherEnd {
            flagged: vec![(at(11, 5), 3)],
            told: crate::timeline::Sighted {
                explored: vec![at(1, 1)],
                ..Default::default()
            },
            ..OtherEnd::default()
        }],
        glass: vec![(0, 2)],
        ..OtherWalk::default()
    };
    let [walk] = &record_walks(&bare, &ids, &map, &index).unwrap()[..] else {
        panic!("one walk");
    };
    assert!(walk.bare() && walk.seen == Some(false));
    assert_eq!(walk.glass, [(0, 2)]);
    assert_eq!(walk.ends[0].flags, [(11, 3)]);
    assert_eq!(walk.ends[0].told.explored, [at(1, 1)]);
    // An end before any step (none from a record's events, the type allows it): seen as the
    // walk's choice is.
    let mut first = other;
    first.walks[0].ends = vec![OtherEnd::default()];
    // A hero chosen in sight with no step (E24 L6) is seen as chosen.
    let mut still = first.clone();
    still.walks[0].steps.clear();
    for chosen in [false, true] {
        still.walks[0].chosen = chosen;
        let [walk] = &record_walks(&still, &ids, &map, &index).unwrap()[..] else {
            panic!("one walk");
        };
        assert!(walk.steps.is_empty() && !walk.bare());
        assert_eq!((walk.seen, walk.ends[0].seen), (Some(chosen), chosen));
    }
    let [walk] = &record_walks(&first, &ids, &map, &index).unwrap()[..] else {
        panic!("one walk");
    };
    assert_eq!((walk.ends[0].after, walk.ends[0].seen), (0, true));
}

#[test]
fn a_hot_seat_s_hand_over_names_its_human() {
    // E24 M5 T5 (design §5.31): GENRLTXT 14 with the hot seat's name; a default `Player` (any
    // case) or none its colour's name, its first letter upper-cased.
    let t = texts();
    assert_eq!(hand_over(&t, "Bob"), "Bob's turn.");
    assert_eq!(seat_name(&t, 1, Some("Bob")), "Bob");
    // A typed name's first letter upper-cased (`crt_toupper`), a plain letter's alone; none typed.
    assert_eq!(seat_name(&t, 1, Some("bob")), "Bob");
    assert_eq!(seat_name(&t, 1, Some("élan")), "élan");
    assert_eq!(seat_name(&t, 1, Some("")), "");
    assert_eq!(seat_name(&t, 1, Some("PLAYER")), "Blue");
    assert_eq!(seat_name(&t, 1, None), "Blue");
}

#[test]
fn a_computer_s_attack_names_its_defender() {
    // E24 M5 T6c (design §5.34): GENRLTXT 48 with the defender's owner's name and the word of
    // what is attacked (49, 50, 430).
    let t = texts();
    let told = |kind| under_attack(&t, "Red", kind);
    assert_eq!(told(Attacked::Town), "Red's Town is under attack!");
    assert_eq!(told(Attacked::Hero), "Red's Hero is under attack!");
    assert_eq!(told(Attacked::Garrison), "Red's garrison is under attack!");
}

/// A `[[turn]]` of Red's day 2 as the harness reads it, its kingdom's `selected`, heroes' rows and
/// towns' rows and its `status` given.
fn turn_read(selected: &str, (heroes, towns): (&str, &str), status: &str) -> Turn {
    let text = alloc::format!(
        "at = 160\nplayer = 0\nkingdom = {{ heroes = [{heroes}], towns = [{towns}], selected = \
         {selected}, tops = [0, 0], quests = 0, resources = [0, 0, 0, 0, 0, 0, 0], date = [1, 1, \
         2] }}\nstatus = {status}\nweek = [0, 0]\nmonth = [0, 0]\nheroes = [[6, 3, 0, 2, 1, 0, \
         -1, -1], [32, 32, 0, 0, 2, 1, -1, -1]]\nboats = []"
    );
    Turn::read(&toml::Value::Table(text.parse().unwrap())).unwrap()
}

#[test]
fn the_window_the_turns_before_leave_is_the_last_one_s() {
    // Design-m7 §7.107: a computer's turn out of sight, its window as it is built (the sand and the
    // glass shown, empty; a human's hidden by its value); over the viewer's hero's or date's window
    // that; over its own as its last step left it; over another computer's the same panel, its sand
    // going on under the new crest and an empty glass, but built again in a server's game.
    let tan = window(2, false);
    assert_eq!((tan.crest, tan.sand, tan.glass), (2, 0, 0));
    assert_eq!((tan.value, window(2, true).value), (COMPUTER_VALUE, 0));
    let date = Status::Date(DateStatus { frame: 3 });
    assert_eq!(left(tan, None, false), tan);
    assert_eq!(left(tan, Some(&date), false), tan);
    let drawn = |crest| TurnStatus {
        crest,
        sand: 7,
        glass: 4,
        value: 2500,
    };
    let own = Status::Turn(drawn(2));
    assert_eq!(left(tan, Some(&own), false), drawn(2));
    assert_eq!(left(tan, Some(&own), true), drawn(2));
    let blue = Status::Turn(drawn(1));
    assert_eq!(left(tan, Some(&blue), false), TurnStatus { sand: 7, ..tan });
    assert_eq!(left(tan, Some(&blue), true), tan);
}

#[test]
fn a_human_s_turn_read_under_its_boxes_starts_as_its_own() {
    // E24 M7 T6c3b (design-m7 §7.48, `turn-town-visit`): Red's day 2 read under its start's first
    // box, Blue's window still shown: a human's start, the window the start's, its first hero
    // chosen; Blue's window drawn as its last step left it (the sand and the glass), Blue's hero's
    // facing; no walks of a computer's.
    let under = "{ kind = 5, crest = 1, sand = 0, glass = 0, value = 0 }";
    let read = turn_read("[0, 0]", ("[0, 1, 16, 1500, 10]", "[0, 1, 0]"), under);
    let status = before_start(&read).unwrap();
    assert_eq!(status.crest, 1);
    let first = started(&read);
    assert_eq!(first.status, Status::Date(DateStatus { frame: 0 }));
    assert_eq!(first.kingdom.selected, Selected::Hero(0));
    let shown = before(&read).unwrap();
    assert_eq!(shown.status.map(|s| s.value), Some(COMPUTER_VALUE));
    assert_eq!(shown.facing, Some(Facing::Right));
    assert!(shown.last.is_none() && shown.events.is_empty());
    assert_eq!(
        walks(core::slice::from_ref(&read), 0, (&[], &[]), &[]),
        Ok(Vec::new())
    );
    // Its first town without a hero; nothing without either. Since E24 M7 T8b (R7)
    // `player_turn_start`'s: a selection the facts hold replaced, the first hero awake that can
    // move (hero 0 asleep: hero 1), none such its first town.
    let towns = started(&turn_read("[0, 0]", ("", "[0, 1, 0]"), under));
    assert_eq!(towns.kingdom.selected, Selected::Town(0));
    let none = started(&turn_read("[0, 0]", ("", ""), under));
    assert_eq!(none.kingdom.selected, Selected::None);
    let hero = "[0, 1, 16, 1500, 10]";
    let held = started(&turn_read("[2, 0]", (hero, "[0, 1, 0]"), under));
    assert_eq!(held.kingdom.selected, Selected::Hero(0));
    let heroes = "[1, 1, 16, 1500, 10], [0, 1, 20, 1500, 10]";
    let awake = started(&turn_read("[1, 0]", (heroes, "[0, 1, 0]"), under));
    assert_eq!(awake.kingdom.selected, Selected::Hero(1));
    let still = "[1, 1, 16, 1500, 10], [0, 0, 20, 0, 10]";
    let town = started(&turn_read("[1, 0]", (still, "[0, 1, 0]"), under));
    assert_eq!(town.kingdom.selected, Selected::Town(0));
    let nothing = started(&turn_read("[1, 1]", (still, ""), under));
    assert_eq!(nothing.kingdom.selected, Selected::None);
    // A computer's own window (its colour's), and a turn read after the start: as read.
    let own = turn_read(
        "[0, 0]",
        ("", ""),
        "{ kind = 5, crest = 0, sand = 0, glass = 0, value = 0 }",
    );
    assert!(before_start(&own).is_none() && before(&own).is_none());
    assert_eq!(started(&own), own);
    let after = turn_read(
        "[1, 0]",
        ("[0, 1, 16, 1500, 10]", ""),
        "{ kind = 1, frame = 0 }",
    );
    assert!(before(&after).is_none());
    assert_eq!(started(&after), after);
    // No hero of the window's colour on the map: no facing.
    let mut alone = read.clone();
    alone.heroes = None;
    assert_eq!(before(&alone).unwrap().facing, None);
}
