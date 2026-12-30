//! A computer player's turn in sight (E24 M4 T1b2, design §5.2): its start, its heroes' walks
//! from the recording's facts, kind 5's steps, its end and the next day; the single draws at
//! speed 4 kept for the window.

use super::*;

use alloc::collections::BTreeMap;

use crate::art::{MapArt, Piece, TileArt};
use crate::live::{Boat, Calendar, Explored, Facing, Live, LiveBoat, Moment, TurnStatus, Walking};
use crate::objects::{DrawLists, Shapes};
use crate::reach::Hosted;
use crate::replay::{Change, Replay};
use crate::status::OtherArt;

/// E24 M4 T1b2's sequences: their situations, timelines and kept live parts.
const COMPUTING: [(&str, &str, &str, &str); 5] = [
    (
        "ai-walk",
        include_str!("../../../../../map/situations/seq-turn-ai.toml"),
        include_str!("../../../../../map/timelines/ai-walk.txt"),
        include_str!("../../../../../map/timelines/ai-walk-live.toml"),
    ),
    (
        "ai-walk-slow",
        include_str!("../../../../../map/situations/seq-turn-ai.toml"),
        include_str!("../../../../../map/timelines/ai-walk-slow.txt"),
        include_str!("../../../../../map/timelines/ai-walk-slow-live.toml"),
    ),
    (
        "ai-walk-fast",
        include_str!("../../../../../map/situations/seq-turn-ai.toml"),
        include_str!("../../../../../map/timelines/ai-walk-fast.txt"),
        include_str!("../../../../../map/timelines/ai-walk-fast-live.toml"),
    ),
    (
        "ai-walk-blackout",
        include_str!("../../../../../map/situations/seq-turn-ai.toml"),
        include_str!("../../../../../map/timelines/ai-walk-blackout.txt"),
        include_str!("../../../../../map/timelines/ai-walk-blackout-live.toml"),
    ),
    (
        "ai-walk-fog",
        include_str!("../../../../../map/situations/seq-turn-ai-fog.toml"),
        include_str!("../../../../../map/timelines/ai-walk-fog.txt"),
        include_str!("../../../../../map/timelines/ai-walk-fog-live.toml"),
    ),
];

/// A live part's heroes with their boats, as the binary reads them.
fn heroes_of(live: &str) -> Vec<LiveHero> {
    let table: toml::Table = live.parse().unwrap();
    LiveHero::read_all(&table["heroes"]).unwrap()
}

/// The mouse-over of a kept live part on the situations' 36-tile grass map without objects: its
/// facts and the viewer's explored tiles (all a computer's turn reads of it).
pub(super) fn hover_of(live: &str) -> Arc<Hover> {
    let table: toml::Table = live.parse().unwrap();
    let heroes = heroes_of(live);
    let objects = table["anchors"].as_array().unwrap().len();
    let facts = hover::Facts::read(&table["hover"], objects, heroes.len(), 36, 1).unwrap();
    let mut explored = Explored::all(36, 1, false);
    for (y, row) in table["explored"].as_array().unwrap().iter().enumerate() {
        for (x, tile) in row.as_str().unwrap().bytes().enumerate() {
            let [x, y] = [x, y].map(|v| i32::try_from(v).unwrap());
            explored.set(x, y, 0, tile == b'1');
        }
    }
    let grass = TileArt {
        terrain: Piece {
            code: 2,
            picture: 0,
            mirror_x: false,
            mirror_y: false,
        },
        river: None,
        road: None,
        flags: 0,
    };
    let art = MapArt {
        size: 36,
        levels: 1,
        tiles: vec![grass; 36 * 36],
        templates: Vec::new(),
        objects: Vec::new(),
        order: Vec::new(),
        hero_names: BTreeMap::new(),
        player_names: BTreeMap::new(),
        town_names: Vec::new(),
    };
    let live = Live {
        objects: Vec::new(),
        heroes,
        boats: Vec::new(),
        viewer: 0,
        explored,
        path: Vec::new(),
        moment: Moment::default(),
        walking: Walking::default(),
        left: Vec::new(),
        kingdom: Kingdom::default(),
        buttons: None,
        minimap: None,
        hover: Some(facts),
        hint: None,
        chosen: Chosen::default(),
        pressed: Vec::new(),
        turns: Vec::new(),
        computer: false,
        waiting: false,
        started: false,
        level_ups: Vec::new(),
        casts: Vec::new(),
        popups: Vec::new(),
        seats: Vec::new(),
        covered: None,
        chat: Vec::new(),
        edit: None,
    };
    let text = include_str!("../../../../../map/assets/base.toml");
    let tables = tables::load(&[tables::parse(text).unwrap()], "base").unwrap();
    let lists = [DrawLists::build(&art, &live, &Shapes::default(), 0).unwrap()];
    Hover::new(&art, &live, &tables.records, &lists).unwrap()
}

/// A computer turn sequence's start (as the binary's `for_sequence` makes it): the kingdom and
/// the selected hero by the mouse-over's facts, the turns with their heroes standing and the
/// computer's walks from the `hero` lines, the points and the computer's options.
pub(super) fn computing(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let sequence = sequences.get(id).unwrap();
    let (_, situation, timeline, live) = COMPUTING.iter().find(|(t, ..)| *t == id).unwrap();
    let mut start = start(situation, sequence.scroll_speed().unwrap());
    (start.kingdom, start.buttons) = live_kingdom(live);
    let heroes = heroes_of(live);
    let table: toml::Table = live.parse().unwrap();
    let hover = hover_of(live);
    start.heroes = heroes
        .iter()
        .map(|h| Hero {
            at: h.at,
            facing: Direction::ALL[usize::from(h.facing.number())],
        })
        .collect();
    let facts = hover.facts();
    let index = facts
        .heroes
        .iter()
        .position(|h| h.0 == facts.hero_list[0].0)
        .unwrap();
    start.index = Some(index);
    start.hero = Some(start.heroes[index]);
    start.hover = Some(hover);
    let lines = sequence.heroes(timeline).unwrap();
    let turns: Vec<Turn> = table["turn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| Turn::read(t).unwrap())
        .collect();
    let boats = LiveBoat::read_all(&table["boats"]).unwrap();
    start.turns = turns
        .iter()
        .enumerate()
        .map(|(i, t)| NextTurn {
            turn: t.clone(),
            message: None,
            heroes: turn::placed(&heroes, &boats, t).unwrap(),
            walks: turn::walks(&turns, i, (&heroes, &[]), &lines).unwrap(),
            taken: Vec::new(),
            flags: Vec::new(),
            lost: Vec::new(),
            gone: Vec::new(),
            boats: Vec::new(),
            told: Sighted::default(),
            list: None,
            towns: None,
            first: false,
            open: false,
            cover: None,
            before: None,
            days: None,
            warning: None,
        })
        .collect();
    start.points = sequence.points(timeline).unwrap();
    start.computer = Computer {
        speed: sequence.computer_speed().unwrap(),
        blackout: sequence.blackout().unwrap(),
    };
    (start, sequence.actions().unwrap(), sequence.ms, timeline)
}

#[test]
fn replays_the_recorded_computer_turns() {
    for (id, ..) in COMPUTING {
        let (start, actions, ms, timeline) = computing(id);
        let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = lines(&states, &BTreeMap::new());
        let want = without_screens(timeline);
        for (n, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{id}: line {n}");
        }
        assert_eq!(got.len(), want.len(), "{id}");
    }
}

/// The loop of a recorded computer turn sequence run to `until` with its actions.
fn run_to(id: &str, until: u32) -> Loop {
    let (start, actions, _, _) = computing(id);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

#[test]
fn the_computers_screen() {
    // `ai-walk` at 160: the four buttons and the shield, the lists the viewer's with no selection,
    // kind 5 built (the crest Blue's), the view centred on Blue's hero (the map's border showing),
    // its first step's first frame; the cursor busy and hidden.
    let l = run_to("ai-walk", 160);
    let s = l.state(160);
    assert!(s.drawn.computer);
    assert_eq!(s.drawn.kingdom.selected, Selected::None);
    assert_eq!(s.drawn.kingdom.resources[6], 20_000);
    assert_eq!(
        s.drawn.kingdom.status,
        Some(Status::Turn(TurnStatus {
            crest: 1,
            sand: 0,
            glass: 0,
            value: 2560
        }))
    );
    assert_eq!(s.view, ViewAt { x: -3, y: 18, z: 0 });
    assert_eq!((s.drawn.selected, s.drawn.lifted), (Some(1), Some([7, 0])));
    assert_eq!(
        (s.cursor.kind, s.cursor.frame, s.cursor.shown),
        (DEFAULT_CURSOR, 2, false)
    );
    assert_eq!(
        (s.player, s.points, s.other),
        (1, Some(1560), Some([1, 0, 0]))
    );
    // The minimap's draw returns at once, the chooser builds nothing; the input waits.
    let mut l = l;
    let minimap = l.drawn.minimap.clone();
    l.view = ViewAt { x: 5, y: 5, z: 0 };
    l.draw_minimap();
    l.choose(161, true);
    assert_eq!(
        (l.drawn.minimap.clone(), l.kingdom.status.clone()),
        (minimap, s.drawn.kingdom.status.clone())
    );
    l.run(
        161,
        &[
            Action::Click([300, 300]),
            Action::Key(Hotkey::EndTurn),
            Action::Press([310, 300]),
            Action::Pointer([320, 300]),
            Action::Release([330, 300]),
        ],
    )
    .unwrap();
    assert_eq!((l.pointer, l.player, l.next_turn), ([330, 300], 1, 1));
    // The next day: Blue's hero put back where its walk ended, the shield gone, the cursor the
    // adventure arrow shown again, the redraws missed caught up (two steps, the deadline 180
    // on).
    let l = run_to("ai-walk", 1660);
    let s = l.state(1660);
    assert!(!s.drawn.computer && l.ai.is_none());
    assert_eq!(l.heroes[1].at, Pos { x: 20, y: 24, z: 0 });
    assert_eq!(s.drawn.heroes[1].at, Pos { x: 20, y: 24, z: 0 });
    assert_eq!((s.cursor.kind, s.cursor.shown), (CURSOR_TYPE, true));
    assert_eq!((s.objects, l.frame_at), (2, 1840));
    assert_eq!((s.player, s.other), (0, None));
}

#[test]
fn the_unseen_steps_take_no_time() {
    // `ai-walk-fog`: the first three steps in Red's fog (no time, nothing drawn, their points
    // taken), the fourth seen by its destination's explored neighbour.
    let l = run_to("ai-walk-fog", 160);
    let s = l.state(160);
    assert_eq!(
        (s.hero.map(|h| h.at), s.points, s.view),
        (
            Some(Pos { x: 9, y: 26, z: 0 }),
            Some(1260),
            ViewAt { x: 0, y: 18, z: 0 }
        )
    );
    // Under Blackout Computer no step is seen: the whole turn in its millisecond, as at speed 4.
    let (start, actions, ..) = computing("ai-walk");
    for computer in [
        Computer {
            speed: 3,
            blackout: true,
        },
        Computer {
            speed: 4,
            blackout: false,
        },
    ] {
        let start = Start {
            computer,
            ..start.clone()
        };
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        for t in 1..=160 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        let held = l.take_held();
        assert_eq!((l.player, l.ai.is_none()), (0, true), "{computer:?}");
        assert_eq!(l.heroes[1].at, Pos { x: 20, y: 24, z: 0 }, "{computer:?}");
        // At speed 4 each step seen drawn once, kept for the window: the view following the
        // hero, the cursor hidden; none under Blackout.
        if computer.blackout {
            assert!(held.is_empty());
        } else {
            assert_eq!(held.len(), 15);
            let first = &held[0];
            assert_eq!(
                (first.view, first.hero.map(|h| h.at), first.cursor.shown),
                (
                    ViewAt { x: -3, y: 18, z: 0 },
                    Some(Pos { x: 6, y: 26, z: 0 }),
                    false
                )
            );
            assert_eq!(
                held[14].hero.map(|h| h.at),
                Some(Pos { x: 20, y: 24, z: 0 })
            );
            assert!(
                held.iter()
                    .all(|s| s.drawn.computer && s.walk.offset == [0, 0])
            );
        }
    }
}

#[test]
fn the_single_draws_reach_the_replay_and_the_headless_play() {
    let (start, actions, ..) = computing("ai-walk");
    let start = Start {
        computer: Computer {
            speed: 4,
            blackout: false,
        },
        ..start
    };
    let (states, held) = play_held(rules(Bugs::Original), &start, &actions, 170).unwrap();
    assert_eq!(held.keys().copied().collect::<Vec<_>>(), [160]);
    assert_eq!(held[&160].len(), 15);
    assert_eq!(states[160].player, 0);
    let mut replay = Replay::new(rules(Bugs::Original), &start, actions).unwrap();
    let change = replay.at(160).unwrap();
    assert_eq!((change.t, change.held.len()), (160, 15));
    assert_eq!(change.held[3].drawn, held[&160][3].drawn);
    assert!(replay.at(159).unwrap().held.is_empty());
}

#[test]
fn a_computers_turn_it_cannot_play() {
    let end = |l: &mut Loop| {
        l.run(1, &[Action::Key(Hotkey::EndTurn)]).unwrap();
        l.run(2, &[Action::KeyUp(Hotkey::EndTurn)])
    };
    let (start, ..) = computing("ai-walk");
    // Without the mouse-over's facts (the viewer's explored tiles), or a walk's hero off the
    // map: not built, nothing changed.
    let blind = Start {
        hover: None,
        ..start.clone()
    };
    let mut l = Loop::start(rules(Bugs::Original), &blind).unwrap();
    assert_eq!(end(&mut l), Err(Unplayable::Command(12)));
    assert_eq!((l.next_turn, l.player), (0, 0));
    let mut lost = start.clone();
    lost.turns[0].walks[0].hero = 9;
    let mut l = Loop::start(rules(Bugs::Original), &lost).unwrap();
    assert_eq!(end(&mut l), Err(Unplayable::Command(12)));
    // A computer's turn with no turn after it: not built at its end; another computer's after
    // it: played on.
    let mut alone = start.clone();
    alone.turns.truncate(1);
    alone.computer.speed = 4;
    let mut l = Loop::start(rules(Bugs::Original), &alone).unwrap();
    assert_eq!(end(&mut l), Err(Unplayable::Command(12)));
    let mut twice = start.clone();
    twice.computer.speed = 4;
    twice.turns.insert(1, twice.turns[0].clone());
    let mut l = Loop::start(rules(Bugs::Original), &twice).unwrap();
    end(&mut l).unwrap();
    assert_eq!((l.next_turn, l.player), (3, 0));
    let mut l = Loop::start(
        rules(Bugs::Original),
        &Start {
            live: true,
            ..alone.clone()
        },
    )
    .unwrap();
    end(&mut l).unwrap();
    assert!(l.ai.is_none());
    // At a walk's pace the refusal comes at its end, in a later millisecond.
    let mut walking = alone;
    walking.computer.speed = 3;
    let mut l = Loop::start(rules(Bugs::Original), &walking).unwrap();
    end(&mut l).unwrap();
    let ended = (3..2000).find_map(|t| l.run(t, &[]).err().map(|e| (t, e)));
    assert_eq!(ended, Some((1502, Unplayable::Command(12))));
    // The next turn after a computer's not knowing its selection, or after it a computer's
    // turn it cannot play: not built.
    let mut unknown = start.clone();
    unknown.computer.speed = 4;
    unknown.turns[1].turn.kingdom.selected = Selected::Hero(5);
    let mut l = Loop::start(rules(Bugs::Original), &unknown).unwrap();
    assert_eq!(end(&mut l), Err(Unplayable::Command(12)));
    let mut lost = twice.clone();
    lost.turns[1].walks[0].hero = 9;
    let mut l = Loop::start(rules(Bugs::Original), &lost).unwrap();
    assert_eq!(end(&mut l), Err(Unplayable::Command(12)));
}

#[test]
fn a_computers_turn_from_a_town_selected_and_without_points() {
    // No hero of the viewer's selected at End Turn, no points recorded: the turn plays all the
    // same (the computer's hero's points the facts'); a standing hero the facts place off the
    // map's list left out.
    let (start, ..) = computing("ai-walk");
    let mut start = Start {
        index: None,
        hero: None,
        points: Vec::new(),
        ..start
    };
    let east = Hero {
        at: Pos { x: 1, y: 1, z: 0 },
        facing: Direction::East,
    };
    start.turns[1].heroes.push((9, east));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.run(1, &[Action::Key(Hotkey::EndTurn)]).unwrap();
    l.run(2, &[Action::KeyUp(Hotkey::EndTurn)]).unwrap();
    assert_eq!((l.player, l.state(2).points), (1, Some(1560)));
    for t in 3..=1502 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!((l.player, l.heroes.len()), (0, 2));
    assert_eq!(l.heroes[1].at, Pos { x: 20, y: 24, z: 0 });
}

#[test]
fn kind_5s_step() {
    let art = OtherArt {
        step: 50,
        sand: 10,
        glass: 10,
    };
    let built = TurnStatus {
        crest: 1,
        sand: 0,
        glass: 0,
        value: 2560,
    };
    // One frame up while below (value − left) × 9 / value, never down; the sand round its 10.
    let s = art.stepped(built, 1460);
    assert_eq!((s.sand, s.glass), (1, 1));
    let s = art.stepped(TurnStatus { glass: 5, ..built }, 960);
    assert_eq!(s.glass, 5);
    let s = art.stepped(
        TurnStatus {
            glass: 9,
            sand: 9,
            ..built
        },
        3000,
    );
    assert_eq!((s.sand, s.glass), (0, 9));
    // Points left past the value count as the value; a value of 0 (a human's, MCL-Q97 (b)) is not
    // stepped: its sand and glass hidden.
    assert_eq!(art.stepped(built, 9999).glass, 0);
    let human = TurnStatus {
        value: 0,
        sand: 3,
        ..built
    };
    assert_eq!(art.stepped(human, 0), human);
}

#[test]
fn a_turns_heroes_and_walks_from_its_facts() {
    let (_, _, _, live) = COMPUTING[0];
    let heroes = heroes_of(live);
    let table: toml::Table = live.parse().unwrap();
    let turns: Vec<Turn> = table["turn"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| Turn::read(t).unwrap())
        .collect();
    // The standing heroes by owner and class; the selected one lifted is not among them.
    let red = Hero {
        at: Pos { x: 4, y: 4, z: 0 },
        facing: Direction::East,
    };
    assert_eq!(turn::placed(&heroes, &[], &turns[0]), Ok(vec![(0, red)]));
    // None for a table without them (T1a's); refused: a boat moved, a hero's boat changed, a hero
    // matching none or several.
    let without = Turn {
        heroes: None,
        boats: None,
        ..turns[0].clone()
    };
    assert_eq!(turn::placed(&heroes, &[], &without), Ok(Vec::new()));
    let boat = LiveBoat {
        at: Pos { x: 1, y: 1, z: 0 },
        kind: 0,
        facing: Facing::Up,
    };
    assert!(turn::placed(&heroes, &[boat], &turns[0]).is_err());
    let mut boarded = turns[0].clone();
    if let Some(h) = boarded.heroes.as_mut() {
        h[0].boat = Some(Boat { kind: 0, colour: 0 });
    }
    assert!(turn::placed(&heroes, &[], &boarded).is_err());
    let twins = [heroes[0], heroes[0]];
    assert!(turn::placed(&twins, &[], &turns[0]).is_err());
    // A computer's walk: its hero, its slot, its steps from its turn's hero lines to the next
    // turn's; none for a human's turn.
    let east = |x| Hero {
        at: Pos { x, y: 26, z: 0 },
        facing: Direction::East,
    };
    let lines = [(100, east(5)), (160, east(6)), (260, east(7)), (1660, red)];
    assert_eq!(
        turn::walks(&turns, 0, (&heroes, &[]), &lines),
        Ok(vec![Steps {
            hero: 1,
            came: None,
            slot: 0,
            steps: vec![east(6), east(7)],
            unseen: Vec::new(),
            out: Vec::new(),
            sea: Vec::new(),
            ends: Vec::new(),
            seen: None,
            defends: Vec::new(),
            glass: Vec::new(),
        }])
    );
    assert_eq!(
        turn::walks(&turns, 1, (&heroes, &[]), &lines),
        Ok(Vec::new())
    );
    assert_eq!(
        turn::walks(&turns, 2, (&heroes, &[]), &lines),
        Ok(Vec::new())
    );
    // The last turn's walk runs to the end; refused: none or several heroes of its colour, none
    // selected.
    assert_eq!(
        turn::walks(&turns[..1], 0, (&heroes, &[]), &lines).unwrap()[0]
            .steps
            .len(),
        3
    );
    assert!(turn::walks(&turns, 0, (&heroes[..1], &[]), &lines).is_err());
    let mut unselected = turns.clone();
    unselected[0].kingdom.selected = Selected::None;
    assert!(turn::walks(&unselected, 0, (&heroes, &[]), &lines).is_err());
    // Several heroes of its colour (E24 M5 T6c, `seat-defend-hero`'s Tan): the selected one by
    // its type among the map heroes' types; none of it, refused.
    let mut two = turns.clone();
    let mut second = two[0].kingdom.heroes[0];
    second.portrait = 98;
    two[0].kingdom.heroes.push(second);
    two[0].kingdom.selected = Selected::Hero(1);
    let mut three = heroes.clone();
    three.push(LiveHero {
        at: Pos { x: 9, y: 9, z: 0 },
        ..heroes[1]
    });
    let types = [0, 5, 98];
    let walked = turn::walks(&two, 0, (&three, &types), &lines).unwrap();
    assert_eq!((walked[0].hero, walked[0].slot), (2, 1));
    assert!(turn::walks(&two, 0, (&three, &[0, 5, 7]), &lines).is_err());
    two[0].kingdom.selected = Selected::Hero(5);
    assert!(turn::walks(&two, 0, (&three, &types), &lines).is_err());
}

#[test]
fn a_turns_heroes_and_boats_read() {
    let (_, _, _, live) = COMPUTING[0];
    let table: toml::Table = live.parse().unwrap();
    let turn = table["turn"].as_array().unwrap()[1].clone();
    let read = Turn::read(&turn).unwrap();
    assert_eq!(
        read.heroes.as_ref().map(|h| h[0].at),
        Some(Pos { x: 20, y: 24, z: 0 })
    );
    assert_eq!(read.boats, Some(Vec::new()));
    let value = |text: &str| -> toml::Value {
        let t: toml::Table = toml::from_str(&format!("v = {text}")).unwrap();
        t["v"].clone()
    };
    for (key, text) in [
        ("heroes", "[[1, 2, 0, 18, 0, 0, -1, -1]]"),
        ("heroes", "[[1, 2, 0, 0, 8, 0, -1, -1]]"),
        ("heroes", "[[1, 2, 0, 0, 0, 8, -1, -1]]"),
        ("heroes", "[[1, 2, 0, 0, 0, 0, 3, 0]]"),
        ("heroes", "[[1, 2, 0, 0, 0, 0, 0, 8]]"),
        ("heroes", "[[-1, 2, 0, 0, 0, 0, -1, -1]]"),
        ("heroes", "[[1, 2, 0]]"),
        ("heroes", "[[1, -2, 0, 0, 0, 0, -1, -1]]"),
        ("heroes", "[[1, 2, -1, 0, 0, 0, -1, -1]]"),
        ("heroes", "[[1, 2, 0, 0, -1, 0, -1, -1]]"),
        ("heroes", "[1]"),
        ("heroes", "1"),
        ("boats", "[[1, 2, 0, 3, 0]]"),
        ("boats", "[[1, 2, 0, 0, 8]]"),
        ("boats", "[[1, -2, 0, 0, 0]]"),
        ("boats", "[[-1, 2, 0, 0, 0]]"),
        ("boats", "[[1, 2, -1, 0, 0]]"),
        ("boats", "[[1, 2, 0, 0, -1]]"),
        ("boats", "[1]"),
        ("boats", "[[1, 2, \"x\", 0, 0]]"),
        ("boats", "1"),
    ] {
        let mut bad = turn.as_table().unwrap().clone();
        bad.insert(key.into(), value(text));
        assert_eq!(Turn::read(&toml::Value::Table(bad)), None, "{key} = {text}");
    }
    let mut boat = turn.as_table().unwrap().clone();
    boat.insert("heroes".into(), value("[[1, 2, 0, 0, 0, 0, 1, 3]]"));
    boat.insert("boats".into(), value("[[3, 4, 0, 2, 5]]"));
    let read = Turn::read(&toml::Value::Table(boat)).unwrap();
    assert_eq!(
        read.heroes.unwrap()[0].boat,
        Some(Boat { kind: 1, colour: 3 })
    );
    assert_eq!(read.boats.unwrap()[0].facing, Facing::DownLeft);
}

/// A computer's turn's sounds (E24 M4 T4c, design §5.1, §5.16; E24 M8, design-m8 §8.53): its
/// music at its start (the tables' tracks in turn) and nothing else, the terrain's at the next
/// day's start whatever the terrain; a step taken unseen whatever the viewer sees draws nothing.
#[test]
fn a_computers_turn_s_sounds_and_unseen_steps() {
    use crate::sound::tests::{sound, tiles};
    let (mut start, actions, _, _) = computing("ai-walk");
    // Grass (2) west of column 12, dirt (0) from it: Blue's hero walks east from (5, 26).
    start.sound = Some(sound(tiles(
        36,
        |x, _| if x < 12 { 2 } else { 0 },
        |_, _| None,
    )));
    start.turns[0].walks[0].unseen = vec![0];
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.take_cues();
    for t in 1..=1600 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    let cues: Vec<(u32, Cue)> = l
        .take_cues()
        .into_iter()
        .filter(|(_, c)| matches!(c, Cue::Music(_) | Cue::Step(_)))
        .collect();
    // Its music at its start (the second turn: the second track); dirt at the view's middle from
    // 760, silent (before E24 M8's second hand test its track and step sound); the next day's
    // start on the view's middle's dirt, then its hero chosen on grass.
    let track = rules(Bugs::Original).turn.computer[1].clone();
    assert_eq!(
        cues,
        [
            (160, Cue::Music(track.clone())),
            (1560, Cue::Music("Dirt".into())),
            (1560, Cue::Music("Grass".into())),
        ]
    );
    // A map of one terrain, a server's view (E24 M8's second hand test: `AITheme` through the
    // whole own turn): the own start its tone, then the terrain's track again.
    start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| None)));
    start.host = Some(Hosted {
        others: true,
        ..Hosted::default()
    });
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    l.take_cues();
    for t in 1..=1600 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    let cues: Vec<(u32, Cue)> = l
        .take_cues()
        .into_iter()
        .filter(|(t, _)| *t >= 160)
        .collect();
    let own = cues
        .iter()
        .position(|(_, c)| *c == Cue::effect("sysmsg.wav"));
    let own = own.expect("the own turn's tone");
    assert!(l.hears());
    assert!(matches!(&cues[0], (160, Cue::Music(m)) if m.starts_with("AITheme")));
    assert_eq!(cues[own + 1], (cues[own].0, Cue::Music("Grass".into())));
    // In play the client's own pick (E24 M5 T4b): the track its seeded generator draws.
    let mut picked = start.clone();
    picked.host = Some(Hosted {
        picks: Some(11),
        ..Hosted::default()
    });
    let mut l = Loop::start(rules(Bugs::Original), &picked).unwrap();
    l.take_cues();
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    let tracks = rules(Bugs::Original).turn.computer;
    let k = Picks::new(11).below(tracks.len());
    assert!(
        l.take_cues()
            .contains(&(160, Cue::Music(tracks[k].clone())))
    );
    // The unseen first step: the hero onto (6, 26) without a frame; the second drawn.
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.hero.map(|h| h.at.x), Some(7));
    // No tracks: no music.
    let mut quiet = rules(Bugs::Original);
    quiet.turn.computer.clear();
    let mut l = Loop::start(quiet, &start).unwrap();
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(
        !l.take_cues()
            .iter()
            .any(|(t, c)| *t == 160 && matches!(c, Cue::Music(m) if m.starts_with("AITheme")))
    );
}

/// `walk`'s one move's end taking `taken` (E24 M4 T6: [`End`]).
pub(super) fn takes(walk: &mut Steps, taken: Vec<(Pos, usize, Fade)>) {
    walk.ends = vec![End {
        after: walk.steps.len(),
        taken,
        ..End::default()
    }];
}

/// A computer's pickup in sight (E24 M4 T4c, design §5.16): at its walk's end the object taken off
/// with the viewer's dissolve, the turn going on at its end; out of sight (Blackout) at once.
#[test]
fn a_computers_pickup_in_sight_and_out() {
    let (mut start, actions, _, _) = computing("ai-walk");
    // Two of the map's objects (their indexes; the first's anchor beside the walk's end).
    takes(
        &mut start.turns[0].walks[0],
        vec![
            (Pos { x: 21, y: 24, z: 0 }, 0, Fade::Pickup),
            (Pos { x: 1, y: 1, z: 0 }, 1, Fade::Killfade),
        ],
    );
    let run = |start: &Start, until: u32| {
        let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
        for t in 1..=until {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        l
    };
    // The walk's end at 1660: the first object's dissolve under way, the second's after it (E24 L6:
    // each as its visit draws it), then the turn's end.
    let l = run(&start, 1661);
    assert!(l.dissolving.is_some() && l.ai.is_some());
    assert_eq!(*l.drawn.gone, [0]);
    let l = run(&start, 2181);
    assert!(l.dissolving.is_some() && l.ai.is_some());
    assert_eq!(*l.drawn.gone, [0, 1]);
    let l = run(&start, 2700);
    assert!(l.dissolving.is_none() && l.ai.is_none());
    assert_eq!(*l.drawn.gone, [0, 1]);
    // Under Blackout Computer both at once, no dissolve (the first not beside the hero: it is
    // not turned to).
    start.computer.blackout = true;
    start.turns[0].walks[0].ends[0].taken.reverse();
    let l = run(&start, 161);
    assert!(l.dissolving.is_none());
    assert_eq!(l.drawn.gone.len(), 2);
}

/// A computer's boarding and landing in sight (E24 M4 T4c2, design §5.18): the hero dissolved off
/// the land, then its step onto the boat, the boat sailed in the computer's colour and the hero
/// drawn nowhere until it steps again (lifted then); the landing's boat put back, the hero
/// dissolved in on the land, the turn going on after it; the objects taken without a walk off the
/// map as the turns start. Out of sight (Blackout) each visit made at once, nothing dissolved; a
/// boarding with no boat there a plain step, off the record.
#[test]
fn a_computers_boarding_and_landing() {
    let (mut start, actions, _, _) = computing("ai-walk");
    let walk = &start.turns[0].walks[0];
    let (hero, steps) = (walk.hero, walk.steps.clone());
    assert!(steps.len() > 4 && start.turns.len() > 1);
    let facing = Facing::ALL[0];
    let boat = LiveBoat {
        at: steps[1].at,
        kind: 1,
        facing,
    };
    let left = LiveBoat {
        at: steps[2].at,
        ..boat
    };
    start.boats.empty.push(boat);
    start.boats.sailed = vec![None; start.heroes.len()];
    start.turns[0].walks[0].sea = vec![(1, Sea::Board(1)), (3, Sea::Land(left))];
    start.turns[0].taken = vec![0];
    start.turns[1].taken = vec![1];
    start.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        36,
        |_, _| 2,
        |_, _| None,
    )));
    let sailed = Some(Boat { kind: 1, colour: 1 });
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.take_cues();
    let (mut dissolves, mut was) = (Vec::new(), false);
    let mut boarded = None;
    for t in 1..=4000 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        let now = l.dissolving.is_some();
        if now && !was {
            dissolves.push((t, l.hidden, l.lifted));
        }
        was = now;
        if t == 160 {
            // The computer's start: the object taken without a walk off the map.
            assert_eq!(*l.drawn.gone, [0]);
        }
        if boarded.is_none() && l.boats.sailed[hero] == sailed {
            boarded = Some((t, l.hidden, l.lifted, l.boats.empty.clone()));
        }
    }
    // The boarding's dissolve: the hero off its tile, not lifted; the boat taken off at its
    // step's end after it, in the millisecond its next step lifts the hero again.
    let [(board, true, false), (land, false, true)] = dissolves[..] else {
        panic!("two dissolves: {dissolves:?}");
    };
    let Some((at, false, true, empty)) = boarded else {
        panic!("boarded: {boarded:?}");
    };
    assert!(at > board && land > at && empty.is_empty());
    // The landing: the boat back where the hero left it, none sailed; no killfade on another's
    // turn (E24 M8, design-m8 §8.53); the turn over, the next day's object off too.
    assert_eq!(
        (l.boats.empty.clone(), l.boats.sailed[hero]),
        (vec![left], None)
    );
    let killfades = l
        .take_cues()
        .into_iter()
        .filter(|(_, c)| matches!(c, Cue::Effect { name, .. } if name.starts_with("killfade")))
        .count();
    assert_eq!(killfades, 0);
    assert!(l.ai.is_none() && l.off_record.is_none());
    assert_eq!(*l.drawn.gone, [0, 1]);
    // Out of sight: the visits at once, no dissolve; a boarding where no boat lies refused as off
    // the record (the step made: the landing after it too, in the same millisecond).
    let refused = |start: &Start, until: u32| {
        let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
        for t in 1..=until {
            let run = l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice));
            assert!(l.dissolving.is_none());
            if let Err(why) = run {
                return (l, why);
            }
        }
        panic!("not refused by {until}");
    };
    let moved = |at: Pos| Unplayable::Moved([at.x, at.y, at.z].map(i32::from));
    start.computer.blackout = true;
    start.turns[0].walks[0].sea =
        vec![(1, Sea::Board(1)), (2, Sea::Board(2)), (3, Sea::Land(left))];
    let (l, why) = refused(&start, 400);
    assert_eq!(why, moved(steps[2].at));
    assert_eq!(
        (l.boats.empty.clone(), l.boats.sailed[hero]),
        (vec![left], None)
    );
    // In sight, a boarding where no boat lies: a plain step, refused.
    start.computer.blackout = false;
    start.boats.empty.clear();
    start.turns[0].walks[0].sea = vec![(1, Sea::Board(1))];
    let (l, why) = refused(&start, 1000);
    assert_eq!(why, moved(steps[1].at));
    assert!(l.boats.sailed[hero].is_none());
    // E24 M4 T6 (the reviewer's R3-6): a landing with a facing past 7 refused, in sight and out
    // of it.
    let landing = |at: Pos| Unplayable::Landing([at.x, at.y, at.z].map(i32::from));
    start.turns[0].walks[0].sea = vec![(2, Sea::Unfaced(9))];
    let (_, why) = refused(&start, 1000);
    assert_eq!(why, landing(steps[2].at));
    start.computer.blackout = true;
    let (_, why) = refused(&start, 400);
    assert_eq!(why, landing(steps[2].at));
}

#[test]
fn a_computers_boat_built_in_sight_at_its_move_s_end() {
    // E24 M4 T6 (the reviewer's R3-3): a boat a computer's command builds in sight is on the map
    // from its move's end, with the move's other changes.
    let (mut start, ..) = computing("ai-walk");
    let walk = &start.turns[0].walks[0];
    let (after, at) = (walk.steps.len(), walk.steps[0].at);
    let built = LiveBoat {
        at,
        kind: 2,
        facing: Facing::Right,
    };
    start.turns[0].walks[0].ends = vec![End {
        after,
        boats: vec![built],
        ..End::default()
    }];
    let l = run_from(&start, "ai-walk", 3000);
    assert!(l.ai.is_none() && l.boats.empty.contains(&built));
}

/// The hero before put back as a turn's next hero is chosen (E24 M4 T4c2, design §5.18:
/// `adventure_hero_stop`'s objects' step, `game-ai`'s 1180): after a walk that ends with a pickup
/// from beside (its dissolve's end at 2180), the next hero's choice steps the objects, then the
/// turn's end.
#[test]
fn a_computers_next_hero_steps_the_objects() {
    let (mut start, actions, _, _) = computing("ai-walk");
    takes(
        &mut start.turns[0].walks[0],
        vec![(Pos { x: 21, y: 24, z: 0 }, 0, Fade::Pickup)],
    );
    let steps_at = |start: &Start, until: u32| {
        let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
        for t in 1..=until {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        l.steps
    };
    let alone = steps_at(&start, 2180);
    let first = start.turns[0].walks[0].clone();
    start.turns[0].walks.push(Steps {
        steps: Vec::new(),
        unseen: Vec::new(),
        out: Vec::new(),
        sea: Vec::new(),
        ends: Vec::new(),
        ..first
    });
    assert_eq!(steps_at(&start, 2179), alone - 1);
    assert_eq!(steps_at(&start, 2180), alone + 1);
}

/// `id`'s loop from `start` run with its input to `until`.
fn run_from(start: &Start, id: &str, until: u32) -> Loop {
    let (_, actions, _, _) = computing(id);
    let mut l = Loop::start(rules(Bugs::Original), start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

#[test]
fn a_record_s_steps_are_seen_by_its_judgement() {
    // E24 M4 T6 (the reviewer's R1-2): `ai-walk-fog`'s walk with the three steps before its first
    // put in, which lie in Red's fog as the start explored it: by the live part's explored tiles
    // they take no time (the hero on (9, 26) at 160); a record's walk is the steps the engine
    // judged seen, so they take their frames, the view following the hero from the first.
    let (mut start, ..) = computing("ai-walk-fog");
    let east = |x| Hero {
        at: Pos { x, y: 26, z: 0 },
        facing: Direction::East,
    };
    let walk = &mut start.turns[0].walks[0];
    walk.steps.splice(0..0, [east(6), east(7), east(8)]);
    let l = run_from(&start, "ai-walk-fog", 160);
    assert_eq!(l.hero.map(|h| h.at), Some(Pos { x: 9, y: 26, z: 0 }));
    start.turns[0].walks[0].seen = Some(true);
    let l = run_from(&start, "ai-walk-fog", 160);
    let s = l.state(160);
    assert_eq!(s.hero.map(|h| h.at), Some(Pos { x: 6, y: 26, z: 0 }));
    assert_eq!(s.view, ViewAt { x: -3, y: 18, z: 0 });
    assert!(l.ai_step.is_some() && !s.cursor.shown);
}

#[test]
fn a_computers_moves_each_end_and_take_after_their_own() {
    // E24 M4 T6 (the reviewer's R1-3): a walk of two moves (two commands' steps), an object taken
    // from beside after the first: the hero stands at the first move's last step and the object
    // dissolves there, before the second move's steps; the turn goes on after the dissolve.
    let (mut start, ..) = computing("ai-walk");
    let walk = &mut start.turns[0].walks[0];
    let steps = walk.steps.len();
    let second = walk.steps[1].at;
    walk.ends = vec![
        End {
            after: 2,
            taken: vec![(Pos { x: 1, y: 1, z: 0 }, 0, Fade::Pickup)],
            ..End::default()
        },
        End {
            after: steps,
            ..End::default()
        },
    ];
    // The first move's last step ends before 600 ms (two steps at speed 3 from 160).
    let at = (161..=1600)
        .find(|&t| run_from(&start, "ai-walk", t).dissolving.is_some())
        .unwrap();
    let l = run_from(&start, "ai-walk", at);
    assert_eq!(l.hero.map(|h| h.at), Some(second));
    let facing = l.hero.map_or(0, |h| h.facing.number());
    assert_eq!((l.walk.group, l.walk.frame), (l.group(facing), 0));
    assert!(at < 700, "the first move's dissolve at {at}");
    // Its end: the second move walked to the walk's end, the turn's end after it.
    let l = run_from(&start, "ai-walk", 3000);
    assert!(l.ai.is_none() && l.drawn.gone.contains(&0));
    assert_eq!(l.heroes[1].at, Pos { x: 20, y: 24, z: 0 });
}

#[test]
fn the_map_is_behind_by_the_first_message_no_walk_reached() {
    // R-l3-5: a walk of two commands' moves told in the messages 40 and 43, before its turn, under
    // way and after each move's end; one shown again hides nothing.
    let (mut start, ..) = computing("ai-walk");
    let walk = &mut start.turns[0].walks[0];
    let told = |after, message| End {
        after,
        message: Some(message),
        ..End::default()
    };
    walk.ends = vec![told(2, 40), told(walk.steps.len(), 43)];
    let mut behind: Vec<_> = (1..=3_000)
        .step_by(100)
        .map(|t| run_from(&start, "ai-walk", t).behind())
        .collect();
    behind.dedup();
    assert_eq!(behind, [Some(40), Some(43), None]);
    let mut again = run_from(&start, "ai-walk", 200);
    assert_eq!(again.behind(), Some(40));
    again.drawn.replaying = true;
    assert_eq!(again.behind(), None);
}

#[test]
fn a_computers_move_end_s_other_changes() {
    // E24 M4 T6 (the reviewer's R1-5): at a move's end an object removed at once (a monster
    // beaten: no dissolve), a flag raised in the computer's colour, a hero lost drawn nowhere;
    // at a turn's start the same from a stepless command.
    let (mut start, ..) = computing("ai-walk");
    let steps = start.turns[0].walks[0].steps.len();
    start.turns[0].walks[0].ends = vec![End {
        after: steps,
        removed: vec![1],
        flags: vec![(0, 1)],
        lost: vec![0],
        ..End::default()
    }];
    let l = run_from(&start, "ai-walk", 3000);
    assert!(l.dissolving.is_none() && l.ai.is_none());
    assert!(l.drawn.gone.contains(&1));
    assert_eq!(l.owners.to_vec(), [(0, Some(1))]);
    assert_eq!(l.drawn.left, [0]);
    let (mut start, ..) = computing("ai-walk");
    start.turns[1].taken = vec![2];
    start.turns[1].flags = vec![(3, 1)];
    start.turns[1].lost = vec![1];
    let l = run_from(&start, "ai-walk", 3000);
    assert!(l.drawn.gone.contains(&2) && l.owners.contains(&(3, Some(1))));
    assert_eq!(l.drawn.left, [1]);
    // One come into sight since the start, by its type.
    let id = start.hover.as_ref().unwrap().facts().heroes[1].0;
    let turn = &mut start.turns[1];
    (turn.lost, turn.gone) = (Vec::new(), vec![id]);
    let l = run_from(&start, "ai-walk", 3000);
    assert_eq!(l.drawn.left, [1]);
}

#[test]
fn a_computers_step_into_sight_faces_as_its_hero_did() {
    // E24 M4 T6 (the reviewer's R1-8): a record's step into sight (MCL-Q44: its start not told),
    // its walk's last, leaves the hero facing as the timeline's hero did, not as the facts give
    // it (the turn the record's last, so that no next day places the hero).
    let (mut start, ..) = computing("ai-walk");
    start.turns.truncate(1);
    start.turns[0].open = true;
    let walk = &mut start.turns[0].walks[0];
    let before = start.heroes[walk.hero].facing;
    let other = Direction::ALL[(usize::try_from(before.number()).unwrap() + 4) % 8];
    walk.steps.truncate(1);
    walk.steps[0].facing = other;
    walk.unseen = vec![0];
    let at = walk.steps[0].at;
    let l = run_from(&start, "ai-walk", 300);
    assert_eq!(l.hero, Some(Hero { at, facing: before }));
}

/// `ai-walk`'s computer's walk made the walks of a hero come into sight since the start (E24 M8
/// T5b3, [`Steps::came`]): the walk cut in two at `cut`, each of the new hero's (type 99), the
/// first's step into sight onto its first tile; `gone` its type off the map at the second's end.
fn came_into_sight(cut: usize, gone: bool) -> Start {
    let (mut start, ..) = computing("ai-walk");
    start.turns.truncate(1);
    start.turns[0].open = true;
    let walk = &mut start.turns[0].walks[0];
    let came = SeenHero {
        hero: LiveHero {
            at: walk.steps[0].at,
            class: 2,
            owner: 1,
            facing: Facing::Right,
            boat: None,
        },
        id: 99,
        own_name: false,
    };
    (walk.hero, walk.came, walk.unseen) = (usize::MAX, Some(came), vec![0]);
    let mut second = walk.clone();
    second.steps = walk.steps.split_off(cut);
    second.unseen.clear();
    if gone {
        second.ends = vec![End {
            after: second.steps.len(),
            gone: vec![99],
            ..End::default()
        }];
    }
    start.turns[0].walks.push(second);
    start
}

#[test]
fn a_computers_hero_come_into_sight_walks_as_a_known_one() {
    // E24 M8 T5b3 (design-m8 §8.21, MCL-Q53 (a)): a walk of a hero the start does not show adds
    // it on its first step's tile as the walk begins (the mouse-over's facts too), then walks
    // it; its next walk finds it standing (none added twice) and walks it on; the map's heroes
    // stay where they stood.
    let start = came_into_sight(2, false);
    let last = start.turns[0].walks[1].steps.last().unwrap().at;
    let l = run_from(&start, "ai-walk", 3000);
    let new = start.heroes.len();
    assert_eq!(l.heroes.len(), new + 1);
    assert_eq!(l.hero.map(|h| h.at), Some(last));
    assert_eq!(l.index, Some(new));
    let facts = l.hover.as_ref().unwrap().facts();
    assert_eq!(facts.heroes[new].0, 99);
    for (i, hero) in start.heroes.iter().enumerate() {
        assert_eq!(l.heroes[i].at, hero.at);
    }
    let start = came_into_sight(2, true);
    let l = run_from(&start, "ai-walk", 3000);
    // Lost at its last walk's end by its type: off the map from the next draw.
    assert_eq!(l.left, [new]);
}

#[test]
fn a_hero_hired_where_a_walk_set_out_leaves_its_walker_on_the_map() {
    // E24's soak: a computer's hero walks off its town's gate and another is hired there, told at the
    // walk's last end, before the walker's place among the map's heroes is written: he was taken for
    // one standing under the new hero and left the map for good.
    let (mut start, ..) = computing("ai-walk");
    start.turns.truncate(1);
    start.turns[0].open = true;
    let walk = &mut start.turns[0].walks[0];
    let last = walk.steps.last().unwrap().at;
    let gate = start.heroes[walk.hero].at;
    let hired = SeenHero {
        hero: LiveHero {
            at: gate,
            class: 2,
            owner: 1,
            facing: Facing::Right,
            boat: None,
        },
        id: 98,
        own_name: false,
    };
    walk.ends = vec![End {
        after: walk.steps.len(),
        seen: true,
        told: Sighted {
            heroes: vec![hired],
            ..Sighted::default()
        },
        ..End::default()
    }];
    let l = run_from(&start, "ai-walk", 3000);
    let new = start.heroes.len();
    assert_eq!((l.left.len(), l.heroes.len()), (0, new + 1));
    assert_eq!((l.hero.map(|h| h.at), l.heroes[new].at), (Some(last), gate));
}

#[test]
fn a_computers_turn_the_record_ends_in() {
    // E24 M4 T6 (the reviewer's R1-1): the turn under way at a record's end: its walk played, the
    // map then left in its screen (kind 5, the shield), waiting for nothing; no next turn asked
    // for (refused before).
    let (mut start, ..) = computing("ai-walk");
    start.turns.truncate(1);
    start.turns[0].open = true;
    let l = run_from(&start, "ai-walk", 3000);
    assert!(l.ai.is_some() && l.idle());
    let s = l.state(3000);
    assert!(s.drawn.computer);
    assert_eq!(
        (s.player, s.hero.map(|h| h.at)),
        (1, Some(Pos { x: 20, y: 24, z: 0 }))
    );
    // One under way in the record's first millisecond (its viewer not the first to act): its
    // walk at once.
    let (mut start, ..) = computing("ai-walk");
    start.turns[0].first = true;
    let l = Loop::start(rules(Bugs::Original), &start).unwrap();
    assert!(l.ai.is_some() && l.next_turn == 1);
}

#[test]
fn a_hot_seat_s_human_after_a_computer_s_turn_in_sight_is_covered() {
    // E24 M5 T5 (design §5.31): `ai-walk` in a hot seat, Red's next day a human's covered turn:
    // the computer's end shows Red's cover with its four buttons disabled and its box; its OK
    // (no sound: no wait) starts the day as the recording's.
    let (mut start, actions, ms, _) = computing("ai-walk");
    start.seat = Some(HandOver {
        boxes: vec![(0, turns::laid("Red's turn.", h3_ui::message::Style::Ok))],
        sample: None,
        timed: false,
        framed: None,
    });
    let last = start.turns.len() - 1;
    start.turns[last].cover = Some(Cover {
        computers: true,
        ..Cover::default()
    });
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=1660 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    let s = l.state(1660);
    assert!(s.drawn.cover.is_some() && s.drawn.computer && s.drawn.message.is_some());
    assert_eq!((s.player, s.shown, s.timer), (0, Some(0), Some(false)));
    assert_eq!(s.hero, None);
    l.run(1661, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(1662, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let s = l.state(1662);
    assert!(s.drawn.cover.is_none() && !s.drawn.computer && s.drawn.message.is_none());
    assert_eq!(s.hero.map(|h| h.at), Some(Pos { x: 4, y: 4, z: 0 }));
    assert!(ms > 1662);
}

#[test]
fn a_replay_s_cover_plays_the_turns_its_view_missed_then_the_viewer_s_start() {
    // MCL-Q97 (b) (the user, 2026-12-05; design §5.50): `ai-walk`'s Blue taken for another
    // human whose turn a hot seat's view of Red's missed, on a one-minute clock: Red's cover and
    // box first (the cover made of the live part), Blue's walk after its OK, uncovered (kind 5
    // with Blue's crest, its sand and glass not stepped: a human's), then Red's day uncovered,
    // the turn's clock started only there.
    let (mut start, ..) = computing("ai-walk");
    start.seat = Some(HandOver {
        boxes: vec![(0, turns::laid("Red's turn.", h3_ui::message::Style::Ok))],
        sample: None,
        timed: true,
        framed: None,
    });
    start.clock = Some(TurnClock {
        limit: 60_000,
        running: false,
        tick: 0,
        left: None,
        sample: None,
        expired: Vec::new(),
        hosted: true,
        expiries: Vec::new(),
        lefts: Vec::new(),
        ran: Vec::new(),
        holds: Vec::new(),
    });
    if let Status::Turn(status) = &mut start.turns[0].turn.status {
        status.value = 0;
    }
    let replay = NextTurn {
        turn: Turn {
            at: 0,
            player: 0,
            kingdom: start.kingdom.clone(),
            status: Status::Date(DateStatus { frame: 0 }),
            week: Calendar::Named(0),
            month: Calendar::Named(0),
            heroes: None,
            boats: None,
        },
        message: None,
        heroes: Vec::new(),
        walks: Vec::new(),
        taken: Vec::new(),
        flags: Vec::new(),
        lost: Vec::new(),
        gone: Vec::new(),
        boats: Vec::new(),
        told: Sighted::default(),
        list: None,
        towns: None,
        first: true,
        open: false,
        cover: Some(Cover {
            replay: true,
            ..Cover::default()
        }),
        before: None,
        days: None,
        warning: None,
    };
    start.turns.insert(0, replay);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=100 {
        l.run(t, &[]).unwrap();
    }
    let s = l.state(100);
    assert!(s.drawn.cover.is_some() && s.drawn.message.is_some());
    assert_eq!((s.player, s.shown, s.timer), (0, Some(0), Some(false)));
    assert!(l.ai.is_none() && l.timer_at().is_none());
    l.run(101, &[Action::BoxKey(Key::Ok)]).unwrap();
    l.run(102, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
    let mut t = 102;
    let s = l.state(t);
    assert!(l.ai.is_some() && s.drawn.cover.is_none() && s.drawn.message.is_none());
    assert_eq!(s.player, 1);
    while l.ai.is_some() {
        assert_eq!(l.state(t).other, Some([1, 0, 0]), "{t} ms");
        assert_eq!(l.timer_at(), None, "{t} ms");
        t += 1;
        l.run(t, &[]).unwrap();
        assert!(t < 5_000, "the replay never ends");
    }
    let s = l.state(t);
    assert_eq!((s.player, s.timer), (0, Some(true)));
    assert_eq!(l.timer_at(), Some(t));
    assert!(t >= 1_600, "{t} ms");
    assert!(s.drawn.cover.is_none() && !s.drawn.computer);
}

#[test]
fn a_first_cover_closed_while_the_computers_play_shows_their_turn_as_any_other() {
    // R-l6-4: a hot seat whose computers play before its first human, who closes his cover while one's
    // turn is still open: that turn is none he missed. The shield, the busy cursor and the hourglass
    // stand, its walk is followed step by step, and the system options stay shut (a server's view
    // would open them: Save in a computer's turn). Once its turn is told whole before the cover closes, a missed one.
    let (mut start, ..) = computing("ai-walk");
    start.seat = Some(HandOver {
        boxes: vec![(0, turns::laid("Red's turn.", h3_ui::message::Style::Ok))],
        sample: None,
        timed: false,
        framed: None,
    });
    start.host = Some(Hosted::default());
    let mut cover = start.turns[1].clone();
    cover.turn.kingdom = start.kingdom.clone();
    cover.first = true;
    cover.cover = Some(Cover {
        replay: true,
        ..Cover::default()
    });
    start.turns[0].walks[0].seen = Some(true);
    start.turns.insert(0, cover);
    let whole = start.turns.clone();
    for open in [true, false] {
        start.turns.clone_from(&whole);
        if open {
            start.turns.truncate(2);
            start.turns[1].open = true;
        }
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        l.run(1, &[]).unwrap();
        assert!(l.drawn().cover.is_some() && l.ai.is_none());
        l.run(2, &[Action::BoxKey(Key::Ok)]).unwrap();
        l.run(3, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
        assert_eq!(l.missed.is_some(), !open);
        assert!(l.ai.is_some() && l.drawn().replaying != open);
        if !open {
            continue;
        }
        assert!(l.drawn().computer && !l.drawn().waiting);
        assert_eq!(l.cursor.frame, l.rules.busy);
        l.run(4, &[Action::Key(Hotkey::System)]).unwrap();
        l.run(5, &[Action::KeyUp(Hotkey::System)]).unwrap();
        for t in 6..=2_000 {
            l.run(t, &[]).unwrap();
            assert!(l.dialog_asked().is_none() && l.boxed.is_none(), "{t} ms");
        }
        assert!(l.ai.is_some() && l.idle());
        assert_eq!(l.hero.map(|h| h.at), Some(Pos { x: 20, y: 24, z: 0 }));
    }
}

#[test]
fn a_timed_human_after_a_computer_s_turn_in_sight_is_timed_from_its_start() {
    // E24 M5 T8 (F4, R4-2): `ai-walk` with a one-minute clock and no hot seat (play's one human
    // between the computers' turns): Red's next day after the computer's turn starts the turn's
    // timer at its start, as after Red's own turn.
    let (mut start, actions, ..) = computing("ai-walk");
    start.clock = Some(TurnClock {
        limit: 60_000,
        running: true,
        tick: 0,
        left: None,
        sample: None,
        expired: Vec::new(),
        hosted: true,
        expiries: Vec::new(),
        lefts: Vec::new(),
        ran: Vec::new(),
        holds: Vec::new(),
    });
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    assert_eq!(l.timer_at(), Some(0));
    let mut started = None;
    for t in 1..=1660 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
        if l.ai.is_some() {
            assert_eq!(l.timer_at(), None);
        }
        started = started.or(l.timer_at().filter(|&at| at > 0));
    }
    assert_eq!(l.state(1660).player, 0);
    assert_eq!(started, Some(1660));
}

/// `ai-walk`'s turn as a server's would come (E24 M8 T5b1): the computer's turn its record ends
/// in, open, with its walk's first `steps` steps only, and the whole turn closed with the next
/// day after it.
fn grown_from(steps: usize) -> (Start, Vec<NextTurn>) {
    let (start, ..) = computing("ai-walk");
    let whole = start.turns.clone();
    let mut open = start;
    open.turns.truncate(1);
    open.turns[0].open = true;
    open.turns[0].walks[0].steps.truncate(steps);
    (open, whole)
}

/// `l` run from `from` to `until` with `ai-walk`'s input.
fn run_on(l: &mut Loop, from: u32, until: u32) {
    let (_, actions, _, _) = computing("ai-walk");
    for t in from..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
}

#[test]
fn a_server_s_turn_grows_as_its_walks_come() {
    // E24 M8 T5b1 (design-m8 §8.20): another player's turn under way with two steps known, the map
    // left in its screen after them; the rest of its walk, its close and the next day grafted on
    // at 2000: the hero walks on from there (nothing before), the turn ends, the next day starts
    // with the hero where the whole turn leaves it.
    let (open, whole) = grown_from(2);
    assert!(grows(&open.turns[0], &whole[0]));
    let second = open.turns[0].walks[0].steps[1].at;
    let mut l = Loop::start(rules(Bugs::Original), &open).unwrap();
    run_on(&mut l, 1, 1999);
    assert!(l.ai.is_some() && l.idle());
    assert_eq!(l.hero.map(|h| h.at), Some(second));
    l.grow_turns(2000, &whole);
    assert!(!l.idle());
    run_on(&mut l, 2000, 2020);
    assert!(l.ai_step.is_some());
    run_on(&mut l, 2021, 6000);
    assert!(l.ai.is_none() && l.next_turn == 2);
    assert_eq!(l.heroes[1].at, Pos { x: 20, y: 24, z: 0 });
    // Known from 0 (a restart's), nothing of it is taken before 2000.
    let mut early = Loop::start(rules(Bugs::Original), &open).unwrap();
    early.grow_turns(2000, &whole);
    run_on(&mut early, 1, 1999);
    assert!(early.ai_step.is_none() && early.hero.map(|h| h.at) == Some(second));
    run_on(&mut early, 2000, 6000);
    assert_eq!(early.state(6000), l.state(6000));
}

#[test]
fn a_server_s_turn_grown_shows_alike_after_a_restart() {
    // E24 M8 T5b1: the replay grown at 2000 as it runs and again from 0 shows the same changes.
    let (open, whole) = grown_from(2);
    let (_, actions, _, _) = computing("ai-walk");
    let mut replay = Replay::new(rules(Bugs::Original), &open, actions).unwrap();
    replay.at(2000).unwrap();
    replay.grow_turns(2000, &whole);
    let live: Vec<Change> = (1990..4000).map(|t| replay.at(t).unwrap()).collect();
    replay.restart();
    let again: Vec<Change> = (1990..4000).map(|t| replay.at(t).unwrap()).collect();
    let first = live.iter().zip(&again).position(|(a, b)| a != b);
    let shown = |c: &Change| {
        (
            c.t,
            c.drawn.hero,
            c.drawn.offset,
            c.drawn.cycles,
            c.drawn.frames,
        )
    };
    assert!(
        first.is_none(),
        "{:?}",
        first.map(|i| (shown(&live[i]), shown(&again[i])))
    );
}

#[test]
fn a_start_s_grafts_hold_its_grown_turns_as_the_live_view() {
    // E24 M8 T5c's check (design-m8 §8.33): a window's headless check starts afresh from its start,
    // which holds the turns grown since (the open one closed, the next day after it). With the
    // replay's grafts kept there (`Hosted::grafts`) it shows what the view showed as it ran: the
    // computer's screen held until the close came at 4000; without them the turn closed at once
    // (T5c2's run: the viewer's next turn shown from its End Turn on, a waiting view's first turn
    // with its message at 20 ms).
    // (One host's in both, as in play: this machine's, whose hourglass runs while it waits, E24 L6.)
    let (mut open, whole) = grown_from(usize::MAX);
    open.host = Some(Hosted::default());
    let (_, actions, _, _) = computing("ai-walk");
    let mut replay = Replay::new(rules(Bugs::Original), &open, actions.clone()).unwrap();
    let mut shown = Vec::new();
    for t in 0..6000 {
        if t == 4000 {
            replay.grow_turns(4000, &whole);
        }
        shown.push(replay.at(t).unwrap());
    }
    assert!(!replay.grafts().is_empty());
    let mut grown = open.clone();
    grown.turns.clone_from(&whole);
    let differs = |start: &Start| {
        let (states, _) = play_held(rules(Bugs::Original), start, &actions, 5999).unwrap();
        shown.iter().find(|c| {
            let s = &states[usize::try_from(c.t).unwrap()];
            s.drawn != c.drawn || s.cursor != c.cursor
        })
    };
    assert_eq!(differs(&grown).map(|c| c.t < 4000), Some(true));
    grown.host.get_or_insert_default().grafts = replay.grafts().clone();
    assert_eq!(differs(&grown).map(|c| c.t), None);
}

#[test]
fn a_server_s_turn_grown_under_an_earlier_walk_and_from_none() {
    // E24 M8 T5b1: two walks known (the hero's first two steps, then its third), the second grown
    // to the walk's end at 170 while the first is under way: the turn takes the grown one, its new
    // steps no earlier than 170; the hero ends where the whole walk does.
    let (mut open, whole) = grown_from(3);
    let mut two = open.turns[0].walks[0].clone();
    two.steps.drain(..2);
    open.turns[0].walks[0].steps.truncate(2);
    open.turns[0].walks.push(two.clone());
    let mut grown = whole.clone();
    let mut rest = whole[0].walks[0].clone();
    rest.steps.drain(..2);
    grown[0].walks = vec![open.turns[0].walks[0].clone(), rest];
    assert!(grows(&open.turns[0], &grown[0]));
    let mut l = Loop::start(rules(Bugs::Original), &open).unwrap();
    run_on(&mut l, 1, 170);
    assert_eq!(l.ai.as_ref().map(|ai| ai.begun), Some(1));
    l.grow_turns(170, &grown);
    run_on(&mut l, 171, 6000);
    assert!(l.ai.is_none() && l.next_turn == 2);
    assert_eq!(l.heroes[1].at, Pos { x: 20, y: 24, z: 0 });
    // A turn under way with no walk yet: the whole walk from 2000 on.
    let (mut none, whole) = grown_from(0);
    none.turns[0].walks.clear();
    assert!(grows(&none.turns[0], &whole[0]));
    let mut l = Loop::start(rules(Bugs::Original), &none).unwrap();
    run_on(&mut l, 1, 1000);
    let before = l.hero;
    l.grow_turns(2000, &whole);
    run_on(&mut l, 1001, 1999);
    assert_eq!(l.hero, before);
    run_on(&mut l, 2000, 8000);
    assert!(l.ai.is_none());
    assert_eq!(l.heroes[1].at, Pos { x: 20, y: 24, z: 0 });
}

#[test]
fn a_server_s_turn_closed_alone_ends_at_its_graft() {
    // E24 M8 T5b1: its whole walk known, its close (no new walk) and the next day grafted on at
    // 4000: the computer's screen held until then, the next day at 4000.
    let (open, whole) = grown_from(usize::MAX);
    let mut l = Loop::start(rules(Bugs::Original), &open).unwrap();
    l.grow_turns(4000, &whole);
    run_on(&mut l, 1, 3999);
    assert!(l.ai.is_some() && !l.idle());
    run_on(&mut l, 4000, 4000);
    assert!(l.ai.is_none() && l.next_turn == 2);
    // A turn not open: the turns after the known ones, as added.
    let (start, ..) = computing("ai-walk");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    l.grow_turns(10, &whole[1..]);
    assert_eq!(l.turns.len(), 3);
}

#[test]
fn what_grows_an_open_turn() {
    // E24 M8 T5b1: the known walks the same, the last one's steps and ends extended; not another
    // hero's walk in its place, nor fewer walks.
    let (open, whole) = grown_from(2);
    let mut other = whole[0].clone();
    other.walks[0].hero += 1;
    assert!(!grows(&open.turns[0], &other));
    let mut fewer = whole[0].clone();
    fewer.walks.clear();
    assert!(!grows(&open.turns[0], &fewer));
    // Another player's turn (none of its walks known): not this one grown.
    let mut none = open.turns[0].clone();
    none.walks.clear();
    assert!(grows(&none, &whole[0]));
    assert!(!grows(&none, &whole[1]));
    let mut ended = whole[0].clone();
    ended.walks[0].ends = vec![End {
        after: 1,
        ..End::default()
    }];
    let mut known = open.turns[0].clone();
    known.walks[0].ends = ended.walks[0].ends.clone();
    assert!(grows(&known, &ended));
    known.walks[0].ends[0].after = 2;
    assert!(!grows(&known, &ended));
    // A step taken unseen, one into the fog and a boat boarded among the known steps keep theirs, the new ones'
    // own after them.
    let (open, whole) = grown_from(2);
    let (mut known, mut grown) = (open.turns[0].clone(), whole[0].clone());
    grown.walks[0].unseen = vec![1, 3];
    grown.walks[0].out = vec![0, 2];
    grown.walks[0].sea = vec![(0, Sea::Board(1)), (4, Sea::Board(2))];
    known.walks[0].unseen = vec![1];
    known.walks[0].out = vec![0];
    known.walks[0].sea = vec![(0, Sea::Board(1))];
    assert!(grows(&known, &grown));
    let mut stays = known.clone();
    stays.walks[0].out.clear();
    assert!(!grows(&stays, &grown));
    known.walks[0].unseen.clear();
    assert!(!grows(&known, &grown));
}
