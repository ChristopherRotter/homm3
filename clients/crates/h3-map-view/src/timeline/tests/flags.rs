//! A flag raised (E24 M4 T2d1, design §5.6): a mine's and a Lighthouse's box, the object the
//! visitor's at its close, the minimap drawn with it at the visit's end and the view at the idle
//! step's draw; a dwelling's flag before its hire, shown after the hire's last box.

use super::*;

use h3_ui::message::Style;

use super::hosted::stand;
use super::turns::{laid, started_by};
use crate::hover::{Content, Facts};
use crate::objects::DrawLists;
use crate::replay::Replay;
use crate::sound::tests::{map_with, sound, template, tiles};

/// The sequences' situations, timelines and kept live parts (their inputs and times the committed
/// `clients/map/sequences.toml`'s, [`SEQUENCES`]).
const FLAGGING: [(&str, &str, &str, &str); 4] = [
    (
        "flag-mine",
        include_str!("../../../../../map/situations/seq-flag-mine.toml"),
        include_str!("../../../../../map/timelines/flag-mine.txt"),
        include_str!("../../../../../map/timelines/flag-mine-live.toml"),
    ),
    (
        "flag-mine-blue",
        include_str!("../../../../../map/situations/seq-flag-mine-blue.toml"),
        include_str!("../../../../../map/timelines/flag-mine-blue.txt"),
        include_str!("../../../../../map/timelines/flag-mine-blue-live.toml"),
    ),
    (
        "flag-lighthouse",
        include_str!("../../../../../map/situations/seq-flag-lighthouse.toml"),
        include_str!("../../../../../map/timelines/flag-lighthouse.txt"),
        include_str!("../../../../../map/timelines/flag-lighthouse-live.toml"),
    ),
    (
        "flag-dwelling",
        include_str!("../../../../../map/situations/seq-flag-dwelling.toml"),
        include_str!("../../../../../map/timelines/flag-dwelling.txt"),
        include_str!("../../../../../map/timelines/flag-dwelling-live.toml"),
    ),
];

/// Every object's entrance: above the hero's (5, 5).
const ENTRANCE: Pos = Pos { x: 5, y: 4, z: 0 };

/// The flag raised: the map's fourth object (two heroes and a town before it), Red's.
const FLAG: (usize, u8) = (3, 0);

/// A sequence's find as the binary builds it (the boxes' texts here their own): a mine's or a
/// Lighthouse's box, its flag after it; the Guardhouse's flag, then its hire's question (its OK
/// the Pikemen joining free, told).
fn flagged(id: &str) -> Found {
    let (first, ask) = if id == "flag-dwelling" {
        let pikemen = Stack {
            creature: 0,
            count: 14,
        };
        let question = Question {
            window: false,
            shipyard: None,
            hosted: None,
            asked: laid("Recruit?", Style::OkCancel),
            chooses: true,
            yes: Some(Answer {
                boxes: vec![(laid("Pikemen join.", Style::Ok), Gain::default())],
                gain: Gain {
                    army: [Some(pikemen), None, None, None, None, None, None],
                    ..Gain::default()
                },
                fight: None,
                flag: None,
                ..Answer::default()
            }),
            no: Some(Answer::default()),
            attacker: None,
            second: None,
        };
        (Vec::new(), Some(question))
    } else {
        (vec![(laid("Yours now.", Style::Ok), Gain::default())], None)
    };
    Found {
        marked: None,
        at: ENTRANCE,
        first,
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask,
        flag: Some(FLAG),
        fight: None,
        walk: None,
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    }
}

/// A flag sequence's start, its actions, its end and its timeline.
fn flagging(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let entry = FLAGGING.iter().find(|(f, ..)| *f == id).unwrap();
    let (mut start, actions, ms, timeline) = started_by(sequences.get(id).unwrap(), entry);
    start.finds = vec![flagged(id)];
    (start, actions, ms, timeline)
}

#[test]
fn replays_the_recorded_flags() {
    for (id, ..) in FLAGGING {
        let (start, actions, ms, timeline) = flagging(id);
        let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = lines(&states, &BTreeMap::new());
        let want = without_screens(timeline);
        for (n, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{id}: line {n}");
        }
        assert_eq!(got.len(), want.len(), "{id}");
    }
}

/// The loop of a flag sequence run to `until` with its actions.
fn run_to(id: &str, until: u32) -> Loop {
    let (start, actions, _, _) = flagging(id);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

/// The owners changed in memory, as the view last drew them and as the minimap did.
fn owners(l: &Loop) -> [Vec<(usize, u8)>; 3] {
    let drawn = l.drawn();
    let coloured = |owners: &Owners| -> Vec<(usize, u8)> {
        let owned = owners.iter();
        owned.filter_map(|&(o, c)| Some((o, c?))).collect()
    };
    [
        coloured(&l.owners),
        coloured(&drawn.owners),
        coloured(&drawn.minimap.owners),
    ]
}

#[test]
fn a_mines_flag_after_its_box_on_the_minimap_and_the_view_at_its_close() {
    // `flag-mine`: the box at 100, nothing changed while it is open; Enter's release closes it,
    // the flag raised, the minimap drawn with it and the idle step's redraws (two at 1060) with
    // it; told once (back and onto it again: nothing).
    let l = run_to("flag-mine", 1000);
    assert!(l.drawn().message.is_some());
    assert_eq!(owners(&l), [vec![], vec![], vec![]]);
    let mut l = run_to("flag-mine", 1060);
    let s = l.state(1060);
    assert!(s.drawn.message.is_none() && s.objects == 2);
    assert_eq!(owners(&l), [vec![FLAG], vec![FLAG], vec![FLAG]]);
    l.run(1061, &[Action::Step(Direction::South)]).unwrap();
    l.run(1062, &[Action::Step(Direction::North)]).unwrap();
    assert!(l.drawn().message.is_none() && l.boxed.is_none());
    assert_eq!(owners(&l)[0], [FLAG]);
}

#[test]
fn a_dwellings_flag_before_its_hire_shown_at_the_visits_end() {
    // `flag-dwelling`: the flag raised at 100 before the question, drawn nowhere until the free
    // join's box closes at 1660: the minimap, then the idle step's view.
    let l = run_to("flag-dwelling", 100);
    assert!(l.drawn().message.is_some());
    assert_eq!(owners(&l), [vec![FLAG], vec![], vec![]]);
    let l = run_to("flag-dwelling", 1060);
    assert!(l.drawn().message.is_some());
    assert_eq!(owners(&l), [vec![FLAG], vec![], vec![]]);
    let l = run_to("flag-dwelling", 1660);
    assert!(l.drawn().message.is_none());
    assert_eq!(owners(&l), [vec![FLAG], vec![FLAG], vec![FLAG]]);
}

#[test]
fn a_flag_raised_again_or_by_another_colour() {
    // A flag already raised changes nothing; the same object's another colour replaces it, in
    // its place; none raises nothing.
    let mut l = run_to("flag-mine", 1);
    l.raise(Some((5, 1)));
    l.raise(Some(FLAG));
    let before = Arc::clone(&l.owners);
    l.raise(Some(FLAG));
    assert!(Arc::ptr_eq(&before, &l.owners));
    l.raise(Some((5, 2)));
    l.raise(None);
    assert_eq!(owners(&l)[0], [(5, 2), FLAG]);
}

#[test]
fn a_records_flag_raised_alone_at_the_walks_end() {
    // E24 M4 T6 (the reviewers' R3-4): a record's visit whose flag is all the viewer builds (a
    // dwelling's hire not built, a Shipyard): no box; at the step onto its entrance the flag
    // raised, the minimap drawn with it (`visit_and_update`), the view at its next draw.
    let (mut start, actions, ..) = flagging("flag-mine");
    start.finds[0].first.clear();
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=100 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(l.drawn().message.is_none() && l.boxed.is_none());
    let [memory, _, minimap] = owners(&l);
    assert_eq!((memory, minimap), (vec![FLAG], vec![FLAG]));
    let drawn = (101..1000).find(|&t| {
        l.run(t, &[]).unwrap();
        owners(&l)[1] == [FLAG]
    });
    assert!(drawn.is_some());
    // A find of nothing at all (no box, no question, no flag): nothing raised or drawn.
    start.finds[0].flag = None;
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=100 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(owners(&l), [vec![], vec![], vec![]]);
}

/// `start` with sound (a 36 × 36 grass map's, no ambient loops) and the mouse-over's facts of an
/// 8 × 8 map whose object at [`ENTRANCE`] is of the game's `class` (its entrance there), a mine
/// (53, two tiles wide) at (2, 2) held by guards when `guards` (E24 M5 T9b, design §5.42: the
/// visit's sound).
pub(super) fn sounding(start: &mut Start, class: u32, guards: bool) {
    hovering(start, class, guards, "");
    start.sound = Some(sound(tiles(36, |_, _| 2, |_, _| None)));
}

/// `start`'s mouse-over facts of [`sounding`]'s map, `more` the facts' further lines (E24 M5
/// T10d: the visits' marks and scopes).
fn hovering(start: &mut Start, class: u32, guards: bool, more: &str) {
    let objects = [
        (
            template(0, class, 0, &[], &[(0, 0)]),
            (ENTRANCE.x, ENTRANCE.y),
        ),
        (template(1, 53, 0, &[(1, 0)], &[(0, 0)]), (2, 2)),
    ];
    let (art, mut live, shapes) = map_with(&objects, &[1]);
    let guarded = ["\"00000000\""; 8].join(", ");
    let text = alloc::format!(
        "words = [0, 0]\narmed = [0, 0]\ntowns = []\nhero_ids = []\nhero_list = []\n\
         town_list = []\nteams = [0, 1, 2, 3, 4, 5, 6, 7]\nguarded = [{guarded}]\nreach = []\n\
         day_points = 0\n{more}\n"
    );
    let mut facts = Facts::read(&toml::from_str(&text).unwrap(), 2, 0, 8, 1).unwrap();
    if guards {
        for object in [0, 1] {
            let guards = vec![(1, 10)];
            facts.contents.insert(
                object,
                Content::Mine {
                    resource: 0,
                    guards,
                },
            );
        }
    }
    live.hover = Some(facts);
    let lists = [DrawLists::build(&art, &live, &shapes, 0).unwrap()];
    let text = include_str!("../../../../../map/assets/base.toml");
    let records = tables::load(&[tables::parse(text).unwrap()], "base")
        .unwrap()
        .records;
    start.hover = Some(Hover::new(&art, &live, &records, &lists).unwrap());
}

#[test]
fn the_host_s_hints_come_with_the_reach_where_the_hero_stands() {
    // E24 L1 (`MCL-STUB-23` lifted, design-last §9.15): what the engine's view holds of the objects
    // laid over the start's at the mouse's next look, once for a stand; another stand's not.
    let mut start = hovering_start(true);
    let facts = "visits = [[0, 0], [0, -1]]";
    hovering(&mut start, 23, false, facts);
    start.index = Some(0);
    start.moves = Some(Vec::new());
    let shown = |visited| hover::Visit {
        known: true,
        visited: Some(visited),
    };
    let learnt = |visited| {
        Arc::new(hover::Learnt {
            visits: vec![shown(visited)],
            contents: BTreeMap::new(),
        })
    };
    let first = |r: &Replay| r.map().hover.as_ref().unwrap().facts().visits[0];
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.add_hints(stand(3), &learnt(false));
    r.add_hints(stand(0), &learnt(true));
    r.add_reach(1, stand(0), &Arc::new(Reach::default()));
    let before = first(&r);
    for (t, at) in [(1, on(5, 4)), (2, on(4, 4))] {
        r.give(t, Action::Pointer(at));
        r.at(t).unwrap();
        assert_eq!(first(&r), shown(true), "{t}");
    }
    assert_ne!(before, shown(true));
}

#[test]
fn a_mine_s_guards_told_are_the_mouse_over_s() {
    // `MCL-STUB-25` lifted: beaten in a battle, the engine's `GuardsChanged` once the map waits.
    let (mut start, _, _, _) = flagging("flag-mine");
    hovering(&mut start, 53, true, "");
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let guards = |l: &Loop| match l.hover.as_ref().unwrap().facts().contents.get(&0) {
        Some(Content::Mine { guards, .. }) => guards.len(),
        other => panic!("{other:?}"),
    };
    assert_eq!(guards(&l), 1);
    let told = Sighted {
        guards: vec![(0, None)],
        ..Sighted::default()
    };
    l.learn(1, told);
    l.run(1, &[]).unwrap();
    assert_eq!(guards(&l), 0);
}

#[test]
fn a_find_s_marks_are_the_mouse_over_s_with_its_flag() {
    // E24 M5 T10d (`MCL-STUB-23` narrowed; the user's second hand test: a visited Marletto Tower
    // still "Not visited"): the mine's at its box's close (1060), the dwelling's before its
    // question (100), as their flags.
    for (id, before, at) in [("flag-mine", 1000, 1060), ("flag-dwelling", 99, 100)] {
        let (mut start, actions, _, _) = flagging(id);
        hovering(
            &mut start,
            23,
            false,
            "visits = [[0, 0], [0, -1]]\nscopes = [[1, 0], [0, 0]]",
        );
        start.finds[0].marked = Some((
            0,
            hover::Marks {
                visited: true,
                known: false,
            },
        ));
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        let visited = |l: &Loop| l.hover.as_ref().unwrap().facts().visits[0].visited;
        for t in 1..=at {
            if t == before + 1 {
                assert_eq!(visited(&l), Some(false), "{id}");
            }
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        assert_eq!(visited(&l), Some(true), "{id}");
    }
}

#[test]
fn a_find_s_marks_are_the_mouse_over_s_as_the_time_runs_out_over_its_box() {
    // E24 M8 T9 (R5-2): the host's expiry drops the mine's box at 500, before its close: its flag
    // not raised (the next turn told gives it), its visit marked all the same.
    let (start, actions, _, _) = flagging("flag-mine");
    let mut start = run_outs::timed(start);
    let visits = "visits = [[0, 0], [0, -1]]\nscopes = [[1, 0], [0, 0]]";
    hovering(&mut start, 23, false, visits);
    let marks = hover::Marks {
        visited: true,
        known: false,
    };
    start.finds[0].marked = Some((0, marks));
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..500 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert!(matches!(&l.boxed, Some(b) if b.told == Told::Found(0, 0)));
    l.expire(500);
    l.run(500, &[]).unwrap();
    assert!(matches!(&l.boxed, Some(b) if b.told == Told::Expired));
    let facts = l.hover.as_ref().unwrap().facts();
    assert_eq!(facts.visits[0].visited, Some(true));
    assert!(l.owners.is_empty());
}

/// The cues of `l` given since they were last taken, as lines.
pub(super) fn cue_lines(l: &mut Loop) -> Vec<String> {
    l.take_cues()
        .iter()
        .map(|(t, c)| crate::sound::line(*t, c))
        .collect()
}

#[test]
fn a_mine_s_sound_at_the_step_s_end_before_its_box_by_its_guards() {
    // E24 M5 T9b (design §5.42): the key step onto the Sawmill's entrance at 100 ends there, then
    // its visit (`visit_and_update`): `visit_sound` 0x4AB410's `flagmine.wav` without guards,
    // `mystery.wav` with them, in the box's millisecond; nothing before.
    for (guards, want) in [
        (false, "100 effect flagmine.wav"),
        (true, "100 effect mystery.wav"),
    ] {
        let (mut start, actions, _, _) = flagging("flag-mine");
        sounding(&mut start, 53, guards);
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        for t in 1..=99 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        assert!(!cue_lines(&mut l).iter().any(|c| c.contains("effect")));
        l.run(100, &actions[&100]).unwrap();
        assert!(l.drawn().message.is_some());
        assert_eq!(
            cue_lines(&mut l)
                .into_iter()
                .filter(|c| c.contains("effect"))
                .collect::<Vec<_>>(),
            [want]
        );
    }
}

#[test]
fn a_visit_s_sound_needs_an_entrance_the_facts_and_the_sound() {
    // E24 M5 T9b: the tile below the entrance is none, a mine's two-tile body's other cell none;
    // without the mouse-over's facts nothing, without the sound nothing either.
    let (mut start, actions, _, _) = flagging("flag-mine");
    sounding(&mut start, 101, false);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..=99 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    cue_lines(&mut l);
    for at in [
        Pos { x: 5, y: 5, z: 0 },
        Pos { x: 1, y: 2, z: 0 },
        Pos { x: 9, y: 9, z: 0 },
    ] {
        l.visit_sound(99, Some(at));
    }
    assert!(cue_lines(&mut l).is_empty());
    l.visit_sound(99, Some(Pos { x: 2, y: 2, z: 0 }));
    l.visit_sound(99, Some(ENTRANCE));
    assert_eq!(
        cue_lines(&mut l),
        ["99 effect flagmine.wav", "99 effect Chest.wav"]
    );
    let sound = l.sound.take();
    l.visit_sound(99, Some(ENTRANCE));
    l.visit_sound(99, None);
    l.sound = sound;
    l.hover = None;
    l.visit_sound(99, Some(ENTRANCE));
    assert!(cue_lines(&mut l).is_empty());
}
