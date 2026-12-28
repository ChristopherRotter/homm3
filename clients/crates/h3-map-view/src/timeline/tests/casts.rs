//! A spell cast on the map (E24 M4 T2d3, design §5.8): the cast button's hotkey C opens the spell
//! book over the map lifted and shown, a click on its place closes it and casts Summon Boat: the
//! boat in sight dissolved off its tile, the boat beside the hero dissolved in, the cost spent
//! (MCL-Q14). Since E24 M6 T5d2b1 Town Portal's landing below Advanced (design-m6 §6.25).

use super::*;

use crate::live::{Cast, Explored, LiveBoat, Moment, Summoned, Walking};
use crate::sound::Cue;
use h3_ui::message::Style;

use super::turns::{laid, started_by};

/// The sequences' situations, timelines and kept live parts (since E24 M6 T5d1 the casts without
/// a target's every case, design-m6 §6.23; since T5d2a Town Portal's refusals, §6.24; since
/// T5d2b1 its landing, §6.25; since T5d2b2 its landing on the caster's own town, MCL-Q218; since
/// T5e the casts with a target, §6.27: `super::targets`; since T5f1 Visions, Disguise and the
/// book's close with no spell, §6.29: `super::played`).
const CASTING: [(&str, &str, &str, &str); 41] = [
    (
        "cast-boat",
        include_str!("../../../../../map/situations/seq-cast-boat.toml"),
        include_str!("../../../../../map/timelines/cast-boat.txt"),
        include_str!("../../../../../map/timelines/cast-boat-live.toml"),
    ),
    (
        "cast-boat-far",
        include_str!("../../../../../map/situations/seq-cast-boat-far.toml"),
        include_str!("../../../../../map/timelines/cast-boat-far.txt"),
        include_str!("../../../../../map/timelines/cast-boat-far-live.toml"),
    ),
    (
        "cast-boat-new",
        include_str!("../../../../../map/situations/seq-cast-boat-new.toml"),
        include_str!("../../../../../map/timelines/cast-boat-new.txt"),
        include_str!("../../../../../map/timelines/cast-boat-new-live.toml"),
    ),
    // E24 M6 T5d1: Fly and Water Walk, Summon Boat's boxes, the ground's refusals, the casts
    // in a boat.
    (
        "cast-fly",
        include_str!("../../../../../map/situations/seq-cast-fly.toml"),
        include_str!("../../../../../map/timelines/cast-fly.txt"),
        include_str!("../../../../../map/timelines/cast-fly-live.toml"),
    ),
    (
        "cast-fly-wings",
        include_str!("../../../../../map/situations/seq-cast-fly-wings.toml"),
        include_str!("../../../../../map/timelines/cast-fly-wings.txt"),
        include_str!("../../../../../map/timelines/cast-fly-wings-live.toml"),
    ),
    (
        "cast-water",
        include_str!("../../../../../map/situations/seq-cast-water.toml"),
        include_str!("../../../../../map/timelines/cast-water.txt"),
        include_str!("../../../../../map/timelines/cast-water-live.toml"),
    ),
    (
        "cast-water-boots",
        include_str!("../../../../../map/situations/seq-cast-water-boots.toml"),
        include_str!("../../../../../map/timelines/cast-water-boots.txt"),
        include_str!("../../../../../map/timelines/cast-water-boots-live.toml"),
    ),
    (
        "cast-boat-failed",
        include_str!("../../../../../map/situations/seq-cast-boat-basic.toml"),
        include_str!("../../../../../map/timelines/cast-boat-failed.txt"),
        include_str!("../../../../../map/timelines/cast-boat-failed-live.toml"),
    ),
    (
        "cast-boat-none",
        include_str!("../../../../../map/situations/seq-cast-boat-basic.toml"),
        include_str!("../../../../../map/timelines/cast-boat-none.txt"),
        include_str!("../../../../../map/timelines/cast-boat-none-live.toml"),
    ),
    (
        "cast-boat-inland",
        include_str!("../../../../../map/situations/seq-cast-inland.toml"),
        include_str!("../../../../../map/timelines/cast-boat-inland.txt"),
        include_str!("../../../../../map/timelines/cast-boat-inland-live.toml"),
    ),
    (
        "cast-fly-cursed",
        include_str!("../../../../../map/situations/seq-cast-cursed.toml"),
        include_str!("../../../../../map/timelines/cast-fly-cursed.txt"),
        include_str!("../../../../../map/timelines/cast-fly-cursed-live.toml"),
    ),
    (
        "cast-garrison",
        include_str!("../../../../../map/situations/seq-cast-garrison.toml"),
        include_str!("../../../../../map/timelines/cast-garrison.txt"),
        include_str!("../../../../../map/timelines/cast-garrison-live.toml"),
    ),
    (
        "cast-fly-afloat",
        include_str!("../../../../../map/situations/seq-cast-afloat-fly.toml"),
        include_str!("../../../../../map/timelines/cast-fly-afloat.txt"),
        include_str!("../../../../../map/timelines/cast-fly-afloat-live.toml"),
    ),
    (
        "cast-water-afloat",
        include_str!("../../../../../map/situations/seq-cast-afloat-water.toml"),
        include_str!("../../../../../map/timelines/cast-water-afloat.txt"),
        include_str!("../../../../../map/timelines/cast-water-afloat-live.toml"),
    ),
    (
        "cast-boat-afloat",
        include_str!("../../../../../map/situations/seq-cast-afloat-boat.toml"),
        include_str!("../../../../../map/timelines/cast-boat-afloat.txt"),
        include_str!("../../../../../map/timelines/cast-boat-afloat-live.toml"),
    ),
    // E24 M6 T5d2a: Town Portal's refusals below Advanced.
    (
        "cast-portal-tired",
        include_str!("../../../../../map/situations/seq-cast-portal.toml"),
        include_str!("../../../../../map/timelines/cast-portal-tired.txt"),
        include_str!("../../../../../map/timelines/cast-portal-tired-live.toml"),
    ),
    (
        "cast-portal-no-town",
        include_str!("../../../../../map/situations/seq-cast-portal-no-town.toml"),
        include_str!("../../../../../map/timelines/cast-portal-no-town.txt"),
        include_str!("../../../../../map/timelines/cast-portal-no-town-live.toml"),
    ),
    (
        "cast-portal-afloat",
        include_str!("../../../../../map/situations/seq-cast-portal-afloat.toml"),
        include_str!("../../../../../map/timelines/cast-portal-afloat.txt"),
        include_str!("../../../../../map/timelines/cast-portal-afloat-live.toml"),
    ),
    (
        "cast-portal-occupied",
        include_str!("../../../../../map/situations/seq-cast-portal-occupied.toml"),
        include_str!("../../../../../map/timelines/cast-portal-occupied.txt"),
        include_str!("../../../../../map/timelines/cast-portal-occupied-live.toml"),
    ),
    // E24 M6 T5d2b1: Town Portal's landing below Advanced.
    (
        "cast-portal-lands",
        include_str!("../../../../../map/situations/seq-cast-portal-lands.toml"),
        include_str!("../../../../../map/timelines/cast-portal-lands.txt"),
        include_str!("../../../../../map/timelines/cast-portal-lands-live.toml"),
    ),
    // E24 M6 T5d2b2: the caster in its own town lands on it (MCL-Q218).
    (
        "cast-portal-in-town",
        include_str!("../../../../../map/situations/seq-cast-portal-in-town.toml"),
        include_str!("../../../../../map/timelines/cast-portal-in-town.txt"),
        include_str!("../../../../../map/timelines/cast-portal-in-town-live.toml"),
    ), // E24 M6 T5e: Dimension Door's and Scuttle Boat's target dialogs.
    (
        "cast-door-lands",
        include_str!("../../../../../map/situations/seq-cast-door.toml"),
        include_str!("../../../../../map/timelines/cast-door-lands.txt"),
        include_str!("../../../../../map/timelines/cast-door-lands-live.toml"),
    ),
    // E24 M6 T5f2: the door onto the caster's own tile (MCL-Q220, ADV-QUIRK-86).
    (
        "cast-door-own",
        include_str!("../../../../../map/situations/seq-cast-door.toml"),
        include_str!("../../../../../map/timelines/cast-door-own.txt"),
        include_str!("../../../../../map/timelines/cast-door-own-live.toml"),
    ),
    (
        "cast-door-cancel",
        include_str!("../../../../../map/situations/seq-cast-door.toml"),
        include_str!("../../../../../map/timelines/cast-door-cancel.txt"),
        include_str!("../../../../../map/timelines/cast-door-cancel-live.toml"),
    ),
    (
        "cast-door-water",
        include_str!("../../../../../map/situations/seq-cast-door.toml"),
        include_str!("../../../../../map/timelines/cast-door-water.txt"),
        include_str!("../../../../../map/timelines/cast-door-water-live.toml"),
    ),
    (
        "cast-door-used",
        include_str!("../../../../../map/situations/seq-cast-door-used.toml"),
        include_str!("../../../../../map/timelines/cast-door-used.txt"),
        include_str!("../../../../../map/timelines/cast-door-used-live.toml"),
    ),
    (
        "cast-door-tired",
        include_str!("../../../../../map/situations/seq-cast-door.toml"),
        include_str!("../../../../../map/timelines/cast-door-tired.txt"),
        include_str!("../../../../../map/timelines/cast-door-tired-live.toml"),
    ),
    (
        "cast-scuttle",
        include_str!("../../../../../map/situations/seq-cast-scuttle.toml"),
        include_str!("../../../../../map/timelines/cast-scuttle.txt"),
        include_str!("../../../../../map/timelines/cast-scuttle-live.toml"),
    ),
    (
        "cast-scuttle-failed",
        include_str!("../../../../../map/situations/seq-cast-scuttle.toml"),
        include_str!("../../../../../map/timelines/cast-scuttle-failed.txt"),
        include_str!("../../../../../map/timelines/cast-scuttle-failed-live.toml"),
    ),
    (
        "cast-scuttle-cancel",
        include_str!("../../../../../map/situations/seq-cast-scuttle.toml"),
        include_str!("../../../../../map/timelines/cast-scuttle-cancel.txt"),
        include_str!("../../../../../map/timelines/cast-scuttle-cancel-live.toml"),
    ),
    // E24 M6 T5e part B (design-m6 §6.28): Town Portal's town list from Advanced.
    (
        "cast-portal-list",
        include_str!("../../../../../map/situations/seq-cast-portal-list.toml"),
        include_str!("../../../../../map/timelines/cast-portal-list.txt"),
        include_str!("../../../../../map/timelines/cast-portal-list-live.toml"),
    ),
    (
        "cast-portal-list-cancel",
        include_str!("../../../../../map/situations/seq-cast-portal-list.toml"),
        include_str!("../../../../../map/timelines/cast-portal-list-cancel.txt"),
        include_str!("../../../../../map/timelines/cast-portal-list-cancel-live.toml"),
    ),
    (
        "cast-portal-list-own",
        include_str!("../../../../../map/situations/seq-cast-portal-list-own.toml"),
        include_str!("../../../../../map/timelines/cast-portal-list-own.txt"),
        include_str!("../../../../../map/timelines/cast-portal-list-own-live.toml"),
    ),
    (
        "cast-portal-list-scrolled",
        include_str!("../../../../../map/situations/seq-cast-portal-list-many.toml"),
        include_str!("../../../../../map/timelines/cast-portal-list-scrolled.txt"),
        include_str!("../../../../../map/timelines/cast-portal-list-scrolled-live.toml"),
    ),
    // E24 M6 T5f1: Visions' box, Disguise, the book's close by Escape.
    (
        "cast-visions",
        include_str!("../../../../../map/situations/seq-cast-visions.toml"),
        include_str!("../../../../../map/timelines/cast-visions.txt"),
        include_str!("../../../../../map/timelines/cast-visions-live.toml"),
    ),
    (
        "cast-disguise",
        include_str!("../../../../../map/situations/seq-cast-disguise.toml"),
        include_str!("../../../../../map/timelines/cast-disguise.txt"),
        include_str!("../../../../../map/timelines/cast-disguise-live.toml"),
    ),
    (
        "cast-escape",
        include_str!("../../../../../map/situations/seq-cast-fly.toml"),
        include_str!("../../../../../map/timelines/cast-escape.txt"),
        include_str!("../../../../../map/timelines/cast-escape-live.toml"),
    ),
    // E24 M6 T9: the casts with the sound on (`super::sounding`), their sounds' lengths below
    // (`cast-portal-sound`'s ends over a town these tests' map has not: the frame check's).
    (
        "cast-fly-sound",
        include_str!("../../../../../map/situations/seq-cast-fly.toml"),
        include_str!("../../../../../map/timelines/cast-fly-sound.txt"),
        include_str!("../../../../../map/timelines/cast-fly-sound-live.toml"),
    ),
    (
        "cast-visions-sound",
        include_str!("../../../../../map/situations/seq-cast-visions.toml"),
        include_str!("../../../../../map/timelines/cast-visions-sound.txt"),
        include_str!("../../../../../map/timelines/cast-visions-sound-live.toml"),
    ),
    (
        "cast-scuttle-sound",
        include_str!("../../../../../map/situations/seq-cast-scuttle.toml"),
        include_str!("../../../../../map/timelines/cast-scuttle-sound.txt"),
        include_str!("../../../../../map/timelines/cast-scuttle-sound-live.toml"),
    ),
    (
        "cast-boat-sound",
        include_str!("../../../../../map/situations/seq-cast-boat.toml"),
        include_str!("../../../../../map/timelines/cast-boat-sound.txt"),
        include_str!("../../../../../map/timelines/cast-boat-sound-live.toml"),
    ),
];

/// The spells' sounds' lengths of the sound runs, ms (the installation's `flyspell.wav` ...).
const SAMPLES: [(&str, u32); 4] = [
    ("cast-fly-sound", 1251),
    ("cast-visions-sound", 1481),
    ("cast-scuttle-sound", 1418),
    ("cast-boat-sound", 1200),
];

/// The live part's heroes, boats and casts as the binary's live part holds them.
fn live_part(text: &str) -> Live {
    let table: toml::Table = text.parse().unwrap();
    Live {
        objects: Vec::new(),
        heroes: LiveHero::read_all(&table["heroes"]).unwrap(),
        boats: LiveBoat::read_all(&table["boats"]).unwrap(),
        viewer: 0,
        explored: Explored::all(36, 1, true),
        path: Vec::new(),
        moment: Moment::default(),
        walking: Walking::default(),
        left: Vec::new(),
        kingdom: Kingdom::default(),
        buttons: None,
        minimap: None,
        hover: None,
        hint: None,
        chosen: Chosen::default(),
        pressed: Vec::new(),
        turns: Vec::new(),
        computer: false,
        waiting: false,
        started: false,
        level_ups: Vec::new(),
        casts: Cast::read_all(&table["cast"]).unwrap(),
        popups: Vec::new(),
        seats: Vec::new(),
        covered: None,
        chat: Vec::new(),
        edit: None,
    }
}

/// A cast sequence's start (its boats and casts the live part's; since E24 M6 T5d1 each told
/// box laid out, and a cast in a boat's inlet the water the hero boards on, (9, 12) to (12, 12)),
/// its actions, its end and its timeline.
pub(super) fn casting(id: &str) -> (Start, BTreeMap<u32, Vec<Action>>, u32, &'static str) {
    let sequences = Sequences::parse(SEQUENCES).unwrap();
    let entry = CASTING.iter().find(|(c, ..)| *c == id).unwrap();
    let (mut start, actions, ms, timeline) = started_by(sequences.get(id).unwrap(), entry);
    let live = live_part(entry.3);
    start.boats = Boats::of(&live);
    start.cast_boxes = live
        .casts
        .iter()
        .map(|c| c.told.map(|record| laid(&record.to_string(), Style::Ok)))
        .collect();
    // E24 M6 T5e part B: each town list laid out, its towns named by their records.
    start.cast_gates = live
        .casts
        .iter()
        .map(|c| c.gate.as_deref().map(gates::opened))
        .collect();
    start.casts = live.casts;
    if let Some(&(_, length)) = SAMPLES.iter().find(|(s, _)| *s == id) {
        start.casts[0].sample = Some(length);
    }
    // E24 M6 T5e: a target dialog's cursor reads the mouse-over's tiles (the kept live part's
    // facts on a grass map without objects: the heroes and the boats stand on it); after a
    // landing the cursor the recording's where the reach is the engine's (as the binary's).
    if id.starts_with("cast-door")
        || id.ends_with("-sound")
        || id.starts_with("cast-scuttle")
        || id.starts_with("cast-portal-list")
    {
        start.hover = Some(computers::hover_of(entry.3));
        start.reached = sequences.get(id).unwrap().reached(timeline).unwrap();
    }
    if id.ends_with("-afloat") {
        start.water = Arc::new(
            (0..36 * 36)
                .map(|i| i / 36 == 12 && (9..=12).contains(&(i % 36)))
                .collect(),
        );
    }
    (start, actions, ms, timeline)
}

#[test]
fn replays_the_recorded_casts() {
    for (id, ..) in CASTING {
        let (start, actions, ms, timeline) = casting(id);
        let states = play(rules(Bugs::Original), &start, &actions, ms).unwrap();
        let got = lines(&states, &BTreeMap::new());
        let want = without_screens(timeline);
        for (n, (g, w)) in got.iter().zip(&want).enumerate() {
            assert_eq!(g, w, "{id}: line {n}");
        }
        assert_eq!(got.len(), want.len(), "{id}");
    }
}

/// The loop of a cast sequence run to `until` under `bugs`, its start changed by `change`.
pub(super) fn run_with(id: &str, until: u32, bugs: Bugs, change: impl FnOnce(&mut Start)) -> Loop {
    let (mut start, actions, _, _) = casting(id);
    change(&mut start);
    let mut l = Loop::start(rules(bugs), &start).unwrap();
    for t in 1..=until {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l
}

/// The same, as recorded.
pub(super) fn run_to(id: &str, until: u32) -> Loop {
    run_with(id, until, Bugs::Original, |_| {})
}

/// The tile (x, y) of the surface.
pub(super) fn tile(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

/// The boat beside the hero after the cast: (9, 11), facing right.
fn summoned(kind: u8) -> LiveBoat {
    LiveBoat {
        at: tile(9, 11),
        kind,
        facing: Facing::Right,
    }
}

/// The boat's box at (14, 8) and the one beside the hero at (9, 11), the view's corner (0, 4).
const OFF: [i64; 4] = [416, 96, 545, 193];
const ON: [i64; 4] = [256, 192, 385, 289];

#[test]
fn the_book_holds_the_map_from_the_key_up_to_the_click() {
    // `cast-boat`: C's key up at 160 lifts the hero (the view already centred on it), shows the
    // view with the status bar empty and opens the book; until the click at 300 the palettes
    // step (200) and nothing is drawn, the objects' redraw due at 180 held.
    let l = run_to("cast-boat", 159);
    assert!(!l.state(159).book && l.drawn().lifted.is_none());
    let l = run_to("cast-boat", 160);
    let opened = l.drawn().clone();
    assert!(l.state(160).book && opened.lifted.is_some());
    assert_eq!(opened.hint, Hint::Empty);
    assert_eq!(opened.pressed, Vec::<u16>::new());
    assert_eq!((l.cursor().kind, l.cursor().frame), (CURSOR_TYPE, 0));
    let l = run_to("cast-boat", 299);
    let s = l.state(299);
    assert!(s.book);
    assert_eq!((s.cycles, s.objects), (1, 0));
    assert_eq!(s.drawn, opened);
    // The click closes it: the default cursor's frame 1 where the mouse manager last drew it,
    // shown through the cast.
    let l = run_to("cast-boat", 300);
    let s = l.state(300);
    assert!(!s.book);
    assert_eq!(
        s.cursor,
        Cursor {
            kind: DEFAULT_CURSOR,
            frame: 1,
            at: [700, 300],
            shown: true,
        }
    );
    assert_eq!(l.state(827).cursor, s.cursor);
    let s = run_to("cast-boat", 828).state(828);
    assert_eq!((s.cursor.kind, s.cursor.frame), (CURSOR_TYPE, 0));
}

#[test]
fn the_books_inputs_but_a_click_are_dropped() {
    // A step, a scroll, a key, a press and a move while the book shows: nothing moves, the mouse's
    // point read (the poll draws the cursor there).
    let mut l = run_to("cast-boat", 200);
    let before = l.state(200);
    l.run(
        201,
        &[
            Action::Step(Direction::North),
            Action::Scroll(Direction::East),
            Action::Key(Hotkey::NextHero),
            Action::Press([500, 300]),
            Action::Release([500, 300]),
            Action::Pointer([4, 300]),
        ],
    )
    .unwrap();
    for t in 202..=240 {
        l.run(t, &[]).unwrap();
    }
    let s = l.state(240);
    assert!(s.book && l.dissolving.is_none());
    assert_eq!(
        (s.view, s.hero, s.drawn),
        (before.view, before.hero, before.drawn)
    );
    assert_eq!(s.cursor.at, [4, 300]);
}

#[test]
fn the_cast_refused_without_its_facts() {
    // No `[[cast]]` table: the cast button's command not built; live it does nothing.
    let (mut start, actions, _, _) = casting("cast-boat");
    start.casts.clear();
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(
        l.run(160, &actions[&160]),
        Err(Unplayable::Command(panels::id::CAST))
    );
    let l = run_with("cast-boat", 400, Bugs::Original, |start| start.live = true);
    assert!(!l.state(400).book && l.drawn().lifted.is_none());
    // A table of another millisecond: the click refused.
    let (mut start, actions, _, _) = casting("cast-boat");
    start.casts[0].at = 301;
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..300 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.run(300, &actions[&300]), Err(Unplayable::Cast(300)));
    assert_eq!(
        Unplayable::Cast(300).to_string(),
        "the cast at 300 ms: its facts not given"
    );
    // Its cost spent at another millisecond, or never: the end refused.
    for spent in [Some(829), None] {
        let (mut start, actions, _, _) = casting("cast-boat");
        start.casts[0].spent = spent;
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        for t in 1..828 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        assert_eq!(l.run(828, &[]), Err(Unplayable::Cast(828)));
    }
}

#[test]
fn only_summon_boat_with_one_boat_is_cast() {
    let refused = |change: fn(&mut Cast)| {
        let (mut start, actions, _, _) = casting("cast-boat");
        change(&mut start.casts[0]);
        let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
        for t in 1..300 {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
        l.run(300, &actions[&300])
    };
    // Since E24 M6 T5e Scuttle Boat (1) opens its target dialog: Visions (2) is none of the map's.
    assert_eq!(refused(|c| c.spell = 2), Err(Unplayable::Spell(2)));
    assert_eq!(refused(|c| c.boats.clear()), Err(Unplayable::Spell(0)));
    assert_eq!(
        refused(|c| c.boats.push(c.boats[0])),
        Err(Unplayable::Spell(0))
    );
    assert_eq!(
        Unplayable::Spell(1).to_string(),
        "spell 1's cast on the map (not built)"
    );
}

#[test]
fn the_boat_in_sight_dissolves_off_then_in_beside_the_hero() {
    // `cast-boat`: at 300 the boat off (14, 8), its box dissolving from the screen as the book
    // left it into the view without it, a step each 33 ms, the palettes cycling on.
    let shown = run_to("cast-boat", 299).drawn().clone();
    let l = run_to("cast-boat", 300);
    let off = l.drawn().clone();
    let dissolve = off.dissolve.clone().unwrap();
    assert_eq!((dissolve.rect, dissolve.step), (OFF, 0));
    assert_eq!((*dissolve.before).clone(), shown);
    assert_eq!(dissolve.from, None);
    assert!(off.boats.empty.is_empty());
    assert_eq!(off.cycles, 1);
    for (t, step) in [(332, 0), (333, 1), (531, 7), (563, 7)] {
        let d = run_to("cast-boat", t).drawn().dissolve.clone().unwrap();
        assert_eq!((t, d.rect, d.step), (t, OFF, step));
    }
    // At 564 the boat beside the hero, its box dissolving from the view the first dissolve drew
    // (the back buffer's) into the view with the boat, over the screen as that one left it.
    let l = run_to("cast-boat", 564);
    let on = l.drawn().clone();
    let dissolve = on.dissolve.clone().unwrap();
    assert_eq!((dissolve.rect, dissolve.step), (ON, 0));
    let back = Draw {
        dissolve: None,
        ..off.clone()
    };
    assert_eq!(dissolve.from.as_deref(), Some(&back));
    let earlier = dissolve.before.dissolve.clone().unwrap();
    assert_eq!((earlier.rect, earlier.step), (OFF, DISSOLVE_DONE));
    assert_eq!(*earlier.before, shown);
    assert_eq!(on.boats.empty, [summoned(1)]);
    assert_eq!(on.cycles, 2);
    let d = run_to("cast-boat", 795).drawn().dissolve.clone().unwrap();
    assert_eq!((d.rect, d.step), (ON, 7));
    // At 828 the end: the view drawn whole, the objects two steps on.
    let l = run_to("cast-boat", 828);
    assert_eq!(l.drawn().dissolve, None);
    assert_eq!(l.state(828).objects, 2);
    assert!(l.dissolving.is_none());
}

#[test]
fn a_boat_out_of_sight_or_made_dissolves_in_alone() {
    // `cast-boat-far`: the boat on (10, 1) above the view moved in the click's millisecond, its
    // arrival dissolving from the screen at once, ending at 564; `cast-boat-new`: one made, of
    // type 0.
    for (id, kind) in [("cast-boat-far", 1), ("cast-boat-new", 0)] {
        let shown = run_to(id, 299).drawn().clone();
        let l = run_to(id, 300);
        let dissolve = l.drawn().dissolve.clone().unwrap();
        assert_eq!((dissolve.rect, dissolve.step), (ON, 0), "{id}");
        assert_eq!(*dissolve.before, shown, "{id}");
        assert_eq!(dissolve.from, None, "{id}");
        assert_eq!(l.drawn().boats.empty, [summoned(kind)], "{id}");
        let l = run_to(id, 564);
        assert_eq!(l.drawn().dissolve, None, "{id}");
        assert_eq!(l.state(564).objects, 2, "{id}");
    }
}

#[test]
fn the_cost_spent_shows_in_the_window_and_the_slot_by_the_profile() {
    // MCL-Q14 seen: the original's slot shows its rectangle alone, so the mana bar stays as at 0
    // (10) while the status window, built again, shows the new mana (3); the client shows the
    // slot whole.
    let l = run_to("cast-boat", 827);
    assert_eq!(l.kingdom.heroes[0].mana, 10);
    for (bugs, slot) in [(Bugs::Original, 10), (Bugs::Fixed, 3)] {
        let l = run_with("cast-boat", 828, bugs, |_| {});
        assert_eq!(l.kingdom.heroes[0].mana, 3, "{bugs:?}");
        let drawn = l.drawn();
        assert_eq!(drawn.kingdom.heroes[0].mana, slot, "{bugs:?}");
        assert_eq!(drawn.kingdom.heroes[0].points, 1630, "{bugs:?}");
        let Some(Status::Hero(window)) = &drawn.kingdom.status else {
            panic!("{bugs:?}: no hero's window");
        };
        assert_eq!(window.mana, Some(3), "{bugs:?}");
        assert_eq!(
            l.chosen.heroes[0].as_ref().map(|c| c.status.mana),
            Some(Some(3))
        );
    }
}

/// The effects a cast sequence gives to `until`, its start with the map's sound.
pub(super) fn effects(id: &str, until: u32) -> Vec<String> {
    let mut l = run_with(id, until, Bugs::Original, |start| {
        let tiles = crate::sound::tests::tiles(36, |_, _| 1, |_, _| None);
        start.sound = Some(crate::sound::tests::sound(tiles));
    });
    l.take_cues()
        .iter()
        .filter(|(_, c)| matches!(c, Cue::Effect { .. }))
        .map(|(t, c)| crate::sound::line(*t, c))
        .collect()
}

#[test]
fn summon_boats_sound_as_its_boat_dissolves_in() {
    // The press's at C's key down, the spell's at its arrival's dissolve's start (the sound's
    // wait with sound on not built).
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    assert_eq!(
        effects("cast-boat", 900),
        [press(100), "564 effect summboat.wav".to_string()]
    );
    assert_eq!(
        effects("cast-boat-new", 900),
        [press(100), "300 effect summboat.wav".to_string()]
    );
}

#[test]
fn a_boats_box_cut_to_the_clip_and_the_tiles_in_sight() {
    let l = run_to("cast-boat", 1);
    // The view's corner (0, 4): the first column and row cut at 8, the last column at 615.
    assert_eq!(l.boat_box(tile(0, 4)), [8, 8, 97, 65]);
    assert_eq!(l.boat_box(tile(18, 20)), [544, 480, 616, 552]);
    assert!(l.in_view(tile(0, 4)) && l.in_view(tile(18, 20)));
    for out in [tile(19, 10), tile(9, 21), tile(9, 3)] {
        assert!(!l.in_view(out), "{out:?}");
    }
    assert!(!l.in_view(Pos { x: 9, y: 10, z: 1 }));
    // A boat moved from a tile out of sight is taken off it all the same.
    let l = run_to("cast-boat-far", 300);
    assert_eq!(l.boats.empty, [summoned(1)]);
}

#[test]
fn a_second_cast_with_the_hero_lifted() {
    // After the first cast the hero stays lifted: C's key up at 1060 opens the book without a
    // lift or a centring; the second boat, made, dissolves in from the click at 1200 to 1464.
    let (mut start, mut actions, _, _) = casting("cast-boat");
    let mut made = start.casts[0].clone();
    made.at = 1200;
    made.spent = Some(1464);
    made.mana = 0;
    made.boats = vec![Summoned {
        from: None,
        to: LiveBoat {
            at: tile(10, 11),
            kind: 0,
            facing: Facing::Right,
        },
    }];
    start.casts.push(made);
    actions.insert(1000, vec![Action::Key(Hotkey::Cast)]);
    actions.insert(1060, vec![Action::KeyUp(Hotkey::Cast)]);
    actions.insert(1200, vec![Action::Click([246, 123])]);
    let states = play(rules(Bugs::Original), &start, &actions, 1500).unwrap();
    let at = |t: u32| &states[usize::try_from(t).unwrap()];
    assert!(at(1059).drawn.lifted.is_some() && !at(1059).book);
    assert!(at(1060).book && at(1199).book && !at(1200).book);
    assert_eq!(at(1060).view, at(1059).view);
    assert_eq!(at(1200).drawn.dissolve.as_ref().map(|d| d.step), Some(0));
    assert_eq!(at(1463).drawn.dissolve.as_ref().map(|d| d.step), Some(7));
    assert_eq!(at(1464).drawn.dissolve, None);
    assert_eq!(at(1464).drawn.boats.empty.len(), 2);
}

#[test]
fn a_casts_end_with_no_hero_selected_spends_nothing() {
    // Its hero chosen away from meanwhile (*provisional*: nothing does in the original): no mana
    // spent, no slot drawn, no window of the hero's built.
    let mut l = run_to("cast-boat", 500);
    l.kingdom.selected = Selected::None;
    l.chosen.heroes.clear();
    for t in 501..=828 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.kingdom.heroes[0].mana, 10);
    assert_eq!(l.drawn().kingdom.heroes[0].mana, 10);
}

#[test]
fn summon_boats_dissolves_show_the_date_window_their_draws_stepped() {
    // E24 M4 T6 (the reviewer's R3-5): `cast-boat` with the date's window asked: each of Summon
    // Boat's two dissolves (at 300 and 564) shows the window its view's draw stepped at once,
    // outside the boat's box, as a landing's does (`summon_boat_cast` 0x41C8A0 draws through
    // `view_draw_here` 0x40F870, as `hero_loss_effect` 0x4ACBB0 does).
    let (start, actions, _, _) = casting("cast-boat");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let run = |l: &mut Loop, from: u32, to: u32| {
        for t in from..=to {
            l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
                .unwrap();
        }
    };
    run(&mut l, 1, 299);
    l.asked = 1;
    l.end = 10_000;
    l.kingdom.status = Some(Status::Date(DateStatus { frame: 0 }));
    l.stepped = 0;
    for (from, to) in [(300, 300), (301, 564)] {
        let shown = l.drawn().kingdom.status.clone();
        run(&mut l, from, to);
        let s = l.state(to);
        let before = s.drawn.dissolve.unwrap().before;
        assert!(
            matches!(s.drawn.kingdom.status, Some(Status::Date(_))),
            "{to}"
        );
        assert_ne!(shown, s.drawn.kingdom.status, "{to}");
        assert_eq!(before.kingdom.status, s.drawn.kingdom.status, "{to}");
    }
}

// E24 M6 T5d1 (design-m6 §6.23): the casts without a target's other cases.

#[test]
fn fly_and_water_walk_cast_in_the_clicks_millisecond() {
    // The spell's sound and the cost spent at the click (Fly 20 and Water Walk 12 of an
    // Elementalist's 30), the adventure cursor; Fly's own redraw of the slot and Water Walk's
    // `hero_spend_mana` alike its rectangle alone (MCL-Q14: the mana bar as at 0).
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    assert_eq!(
        effects("cast-fly", 400),
        [press(100), "300 effect flyspell.wav".to_string()]
    );
    assert_eq!(
        effects("cast-water", 400),
        [press(100), "300 effect watrwalk.wav".to_string()]
    );
    for (id, mana, original) in [("cast-fly", 10, 30), ("cast-water", 18, 30)] {
        assert_eq!(run_to(id, 299).kingdom.heroes[0].mana, 30, "{id}");
        for (bugs, slot) in [(Bugs::Original, original), (Bugs::Fixed, mana)] {
            let l = run_with(id, 300, bugs, |_| {});
            assert_eq!(l.kingdom.heroes[0].mana, mana, "{id} {bugs:?}");
            assert_eq!(l.drawn().kingdom.heroes[0].mana, slot, "{id} {bugs:?}");
            let Some(Status::Hero(window)) = &l.drawn().kingdom.status else {
                panic!("{id}: no hero's window");
            };
            assert_eq!(window.mana, Some(mana), "{id} {bugs:?}");
            assert_eq!(
                [l.cursor.kind, l.cursor.frame],
                [CURSOR_TYPE, l.rules.arrow]
            );
        }
    }
    // Afloat Water Walk is cast and charged too (the two tests skipped, 0x41C7D8).
    let l = run_to("cast-water-afloat", 1200);
    assert_eq!(l.kingdom.heroes[0].mana, 18);
}

#[test]
fn fly_and_water_walk_with_their_artifacts_do_nothing() {
    // Angel Wings or Boots of Levitation worn: no sound, no box, nothing spent; the adventure
    // cursor back at the click.
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    for id in ["cast-fly-wings", "cast-water-boots"] {
        assert_eq!(effects(id, 400), [press(100)], "{id}");
        let l = run_to(id, 300);
        assert!(!l.state(300).book && l.boxed.is_none(), "{id}");
        assert_eq!(l.kingdom.heroes[0].mana, 30, "{id}");
        assert_eq!(l.drawn().kingdom.heroes[0].mana, 30, "{id}");
        assert_eq!(
            [l.cursor.kind, l.cursor.frame],
            [CURSOR_TYPE, l.rules.arrow]
        );
    }
}

#[test]
fn a_refusals_or_a_failures_box_opens_at_the_click_and_closes_by_its_ok() {
    // Each box over the map from the click, the box's default cursor; at its OK's close the
    // book's last cursor back (nothing sets the adventure one), the cost spent by a failed draw
    // alone (337: 10 to 7's 3, MCL-Q14's slot as before), 336 free (MCL-Q216).
    let cases = [
        ("cast-boat-failed", 300, 560, 10, 3),
        ("cast-boat-none", 300, 560, 10, 10),
        ("cast-boat-inland", 300, 560, 10, 10),
        ("cast-fly-cursed", 300, 560, 30, 30),
        ("cast-garrison", 300, 560, 30, 30),
        ("cast-fly-afloat", 1200, 1460, 30, 30),
        ("cast-boat-afloat", 1200, 1460, 10, 10),
    ];
    for (id, at, close, before, after) in cases {
        let l = run_to(id, at);
        assert!(l.boxed.is_some() && l.drawn().message.is_some(), "{id}");
        assert_eq!([l.cursor.kind, l.cursor.frame], [DEFAULT_CURSOR, 0], "{id}");
        let l = run_to(id, close - 1);
        assert!(l.boxed.is_some(), "{id}");
        assert_eq!(l.kingdom.heroes[0].mana, before, "{id}");
        let l = run_to(id, close);
        assert!(l.boxed.is_none() && l.drawn().message.is_none(), "{id}");
        assert_eq!(l.kingdom.heroes[0].mana, after, "{id}");
        assert_eq!(l.drawn().kingdom.heroes[0].mana, before, "{id}");
        assert_eq!(
            [l.cursor.kind, l.cursor.frame],
            [DEFAULT_CURSOR, l.rules.book],
            "{id}"
        );
    }
}

#[test]
fn town_portals_refusals_show_their_box_free_over_the_points_memory_holds() {
    // E24 M6 T5d2a (design-m6 §6.24): each box over the map from the click, closed by its OK with
    // the caster's mana kept (30); the lists drawn at the book's opening show the points memory
    // holds (the sequence's `points`, written after the live part was read: 299 and a boarded
    // hero's 1500), which the book's close uncovers.
    let cases = [
        ("cast-portal-tired", 126, Some(299)),
        ("cast-portal-no-town", 125, None),
        ("cast-portal-afloat", 136, Some(1500)),
        ("cast-portal-occupied", 124, None),
    ];
    for (id, record, points) in cases {
        let l = run_to(id, 300);
        assert_eq!(l.casts[0].told, Some(record), "{id}");
        assert!(l.boxed.is_some() && l.drawn().message.is_some(), "{id}");
        let i = l.selected_hero().unwrap();
        assert_eq!(l.kingdom.heroes[i].mana, 30, "{id}");
        if let Some(points) = points {
            assert_eq!(l.kingdom.heroes[i].points, points, "{id}");
            assert_eq!(l.drawn().kingdom.heroes[i].points, points, "{id}");
        }
        let l = run_to(id, 560);
        assert!(l.boxed.is_none() && l.drawn().message.is_none(), "{id}");
        assert_eq!(l.kingdom.heroes[i].mana, 30, "{id}");
        assert_eq!(
            [l.cursor.kind, l.cursor.frame],
            [DEFAULT_CURSOR, l.rules.book],
            "{id}"
        );
    }
}

#[test]
fn the_points_written_show_only_from_the_books_opening() {
    // Before the cast button's key up the lists show the live part's points (the full day's).
    let l = run_to("cast-portal-tired", 159);
    let i = l.selected_hero().unwrap();
    assert_ne!(l.drawn().kingdom.heroes[i].points, 299);
    let l = run_to("cast-portal-tired", 160);
    assert_eq!(l.drawn().kingdom.heroes[i].points, 299);
}

/// A refusal's case: the sequence, the millisecond, the start's change and the error.
pub(super) type Refusal = (&'static str, u32, fn(&mut Start), Unplayable);

/// `id` run to `at`, its start changed by `change`: the step at `at`.
pub(super) fn cast_refused(id: &str, at: u32, change: fn(&mut Start)) -> Result<(), Unplayable> {
    let (mut start, actions, _, _) = casting(id);
    change(&mut start);
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    for t in 1..at {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    l.run(at, actions.get(&at).map_or(&[][..], Vec::as_slice))
}

#[test]
fn a_box_or_a_level_refused_without_its_facts() {
    let made = |s: &mut Start| {
        s.casts[0].boats = vec![Summoned {
            from: None,
            to: summoned(0),
        }];
    };
    // No box laid out; a charge the record does not take (336 charged, 337 free).
    let cases: [Refusal; 9] = [
        (
            "cast-boat-none",
            300,
            |s| s.cast_boxes.clear(),
            Unplayable::Cast(300),
        ),
        (
            "cast-boat-none",
            300,
            |s| s.casts[0].spent = Some(560),
            Unplayable::Cast(300),
        ),
        (
            "cast-boat-failed",
            300,
            |s| s.casts[0].spent = None,
            Unplayable::Cast(300),
        ),
        // Another record, or a boat moved with a box.
        (
            "cast-boat-none",
            300,
            |s| s.casts[0].told = Some(340),
            Unplayable::Spell(0),
        ),
        ("cast-boat-none", 300, made, Unplayable::Spell(0)),
        // 337's cost spent at another millisecond than its close.
        (
            "cast-boat-failed",
            560,
            |s| s.casts[0].spent = Some(561),
            Unplayable::Cast(560),
        ),
        // Fly's or Water Walk's cost at another millisecond than the click, or a boat moved.
        (
            "cast-fly",
            300,
            |s| s.casts[0].spent = Some(301),
            Unplayable::Cast(300),
        ),
        ("cast-water", 300, made, Unplayable::Spell(7)),
        (
            "cast-fly-wings",
            300,
            |s| s.casts[0].spell = 9,
            Unplayable::Spell(9),
        ),
    ];
    for (id, at, change, error) in cases {
        assert_eq!(cast_refused(id, at, change), Err(error), "{id} at {at}");
    }
}

/// The landing's rectangle, the view's (8, 8, 592 × 544), as left, top, right, bottom.
pub(super) const VIEW_RECT: [i64; 4] = [8, 8, 600, 552];

#[test]
fn town_portal_lands_in_the_clicks_millisecond_and_dissolves_the_view_in() {
    // E24 M6 T5d2b1 (design-m6 §6.25): at the click the hero on the town's entrance (28, 20),
    // still lifted, the view's corner (19, 12), the tiles revealed explored; the screen as it was
    // (the view at the old corner, the minimap, the lists) dissolved into the view at the new
    // corner over the view's rectangle alone, in eight 33-ms steps, the book's last cursor kept.
    let l = run_to("cast-portal-lands", 299);
    let shown = l.drawn().clone();
    assert_eq!(l.view, ViewAt { x: 0, y: 4, z: 0 });
    let l = run_to("cast-portal-lands", 300);
    let s = l.state(300);
    assert_eq!(s.view, ViewAt { x: 19, y: 12, z: 0 });
    assert_eq!(s.hero.map(|h| h.at), Some(tile(28, 20)));
    assert!(l.lifted && l.walked && l.path.is_empty() && !l.buttons.move_hero);
    assert_eq!(l.walked_tiles.len(), 21);
    assert!(l.walked_tiles.contains(&tile(28, 25)));
    let Some(dissolve) = &s.drawn.dissolve else {
        panic!("no dissolve at the click");
    };
    assert_eq!((dissolve.rect, dissolve.step), (VIEW_RECT, 0));
    assert!(dissolve.from.is_none());
    assert_eq!(dissolve.before.view, ViewAt { x: 0, y: 4, z: 0 });
    assert_eq!(dissolve.before.minimap, shown.minimap);
    assert_eq!(s.drawn.minimap.view, s.view);
    assert_eq!(
        [s.cursor.kind, s.cursor.frame],
        [DEFAULT_CURSOR, l.rules.book]
    );
    // The cost not spent yet: 30 spell points, the day's movement points.
    let i = l.selected_hero().unwrap();
    assert_eq!((l.kingdom.heroes[i].mana, s.points), (30, Some(1760)));
    for (t, step) in [(332, 0), (333, 1), (366, 2), (563, 7)] {
        let l = run_to("cast-portal-lands", t);
        let step_at = l.drawn().dissolve.as_ref().map(|d| d.step);
        assert_eq!(step_at, Some(step), "{t}");
    }
}

#[test]
fn town_portals_landing_ends_with_its_minimap_its_cost_and_the_window() {
    // At the dissolve's end (564): the whole screen the new corner's, the minimap's at the new
    // corner, the adventure cursor where the mouse is, the movement points less 300 (the
    // recording's 1460) and the cost spent (16 of 30), the slot by the profile (MCL-Q14), the
    // hero's window built again with it; the objects' step and the idle redraw due since the
    // book opened.
    for (bugs, slot) in [(Bugs::Original, 30), (Bugs::Fixed, 14)] {
        let l = run_with("cast-portal-lands", 564, bugs, |_| {});
        let s = l.state(564);
        assert!(
            s.drawn.dissolve.is_none() && l.dissolving.is_none(),
            "{bugs:?}"
        );
        assert_eq!(s.drawn.minimap.view, ViewAt { x: 19, y: 12, z: 0 });
        assert_eq!(s.drawn.minimap.hero, Some(tile(28, 20)));
        assert_eq!(
            [s.cursor.kind, s.cursor.frame],
            [CURSOR_TYPE, l.rules.arrow]
        );
        assert_eq!((s.points, s.objects), (Some(1460), 2), "{bugs:?}");
        let i = l.selected_hero().unwrap();
        assert_eq!(l.kingdom.heroes[i].mana, 14, "{bugs:?}");
        let drawn = &s.drawn.kingdom.heroes[i];
        assert_eq!((drawn.points, drawn.mana), (1460, slot), "{bugs:?}");
        let Some(Status::Hero(window)) = &s.drawn.kingdom.status else {
            panic!("{bugs:?}: no hero's window");
        };
        assert_eq!(window.mana, Some(14), "{bugs:?}");
    }
}

#[test]
fn town_portal_cast_in_its_own_town_lands_on_the_same_entrance() {
    // E24 M6 T5d2b2 (design-m6 §6.24, MCL-Q218): Luna in Red's town, its visitor, the view's
    // corner (5, 7) since the book's lift; no box, the landing on the same entrance (14, 15), the
    // corner unchanged, nothing revealed, the view's rectangle dissolved all the same; at its end
    // (564) the movement points less 300 (the recording's 996 to 696) and the cost spent.
    let l = run_to("cast-portal-in-town", 300);
    let s = l.state(300);
    assert_eq!(s.view, ViewAt { x: 5, y: 7, z: 0 });
    assert_eq!(s.hero.map(|h| h.at), Some(tile(14, 15)));
    assert!(l.lifted && l.walked && l.boxed.is_none() && l.drawn().message.is_none());
    assert!(l.walked_tiles.is_empty());
    let dissolve = s.drawn.dissolve.as_ref().map(|d| (d.rect, d.before.view));
    assert_eq!(dissolve, Some((VIEW_RECT, ViewAt { x: 5, y: 7, z: 0 })));
    let l = run_to("cast-portal-in-town", 564);
    let s = l.state(564);
    assert_eq!(
        (s.points, s.hero.map(|h| h.at)),
        (Some(696), Some(tile(14, 15)))
    );
    let i = l.selected_hero().unwrap();
    assert_eq!(l.kingdom.heroes[i].mana, 14);
}

#[test]
fn town_portals_sound_as_its_landing_starts() {
    let press = |t: u32| alloc::format!("{t} effect button.wav");
    assert_eq!(
        effects("cast-portal-lands", 600),
        [press(100), "300 effect telptout.wav".to_string()]
    );
}

#[test]
fn a_landing_on_the_other_level_shows_the_underground_button_at_once() {
    // Not recorded (design-m6 §6.25: `underground_button_level`): the screen around the view's
    // rectangle the new level's from the click, the rectangle blending from the old view.
    let l = run_with("cast-portal-lands", 300, Bugs::Original, |start| {
        start.casts[0].to = Some(Pos { x: 28, y: 20, z: 1 });
    });
    assert_eq!(l.view, ViewAt { x: 19, y: 12, z: 1 });
    let Some(dissolve) = &l.drawn().dissolve else {
        panic!("no dissolve at the click");
    };
    assert_eq!(dissolve.before.view, ViewAt { x: 0, y: 4, z: 1 });
    let from = dissolve.from.as_ref().map(|f| f.view);
    assert_eq!(from, Some(ViewAt { x: 0, y: 4, z: 0 }));
}

#[test]
fn town_portal_refused_without_its_landings_facts() {
    let made = |s: &mut Start| {
        s.casts[0].boats = vec![Summoned {
            from: None,
            to: summoned(0),
        }];
    };
    let cases: [Refusal; 3] = [
        // No tile (a table recorded before T5d2b1), or a boat moved.
        (
            "cast-portal-lands",
            300,
            |s| s.casts[0].to = None,
            Unplayable::Spell(9),
        ),
        ("cast-portal-lands", 300, made, Unplayable::Spell(9)),
        // The cost at another millisecond than the dissolve's end (from Advanced, the town
        // list's wait).
        (
            "cast-portal-lands",
            564,
            |s| s.casts[0].spent = Some(600),
            Unplayable::Cast(564),
        ),
    ];
    for (id, at, change, error) in cases {
        assert_eq!(cast_refused(id, at, change), Err(error), "{id} at {at}");
    }
}
