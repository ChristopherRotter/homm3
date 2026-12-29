//! `h3_map_view::town::fired` and `engine::played`'s `fired` (E24 M7 T6c4;
//! `docs/epics/E24-design-m7.md` §7.49): what a viewer's turn start fired, read from the engine's
//! events of a game on a situation's map (the repository's packs; no installation). Integration
//! tests alone (the coverage gate counts the library's two builds apart).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameCommand, GameRuleset, GameState, Viewer, apply};
use h3_map::Limits;
use h3_map::writer::{self, ObjectTemplate};
use h3_map_view::art::MapArt;
use h3_map_view::engine::Creatures;
use h3_map_view::live::TownName;
use h3_map_view::situation::Situation;
use h3_map_view::town::fired::{self, Fired};
use h3_map_view::town::visit::Visited;
use h3_protocol::map::game::{events, observe};
use h3_protocol::wire::game::{GameEvent, GameObservation, HeroChange};

/// The game's templates: a Castle, a hero's, a Dungeon.
const LINES: [&str; 3] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
    "AVCdunx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 5 1 0",
];

/// Red's Castle with Red's hero on its entrance; a timed event and the town's event of Red's on
/// day 2 (a gain, a loss past what Red holds, one within; six buildings, the Stables and two
/// dwellings among them, one upgraded; creatures of three levels, one with no dwelling).
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [6, 3], class = 2 }, { at = [32, 32], owner = 1 }]
towns = [{ at = [8, 3], faction = 0, owner = 0, buildings = "fort", name = "Brightmoor", bits = [3], events = [
    { message = "A town event.", resources = [-30, 0, -5, 0, 0, 0, 1000], players = [0], day = 2, bits = [6, 7, 8, 20, 22, 32], creatures = [5, 0, 3, 2, 0, 0, 0] },
] }]
events = [{ message = "A timed event.", resources = [0, 0, 0, 0, 0, 0, 500], players = [0], day = 2 }]
view = [0, 0, 0]
"#;

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The game on `text`'s map: its art and its state.
fn game(text: &str) -> (MapArt, GameState) {
    let templates: Vec<ObjectTemplate> = LINES
        .iter()
        .map(|l| ObjectTemplate::from_objects_txt(l).unwrap())
        .collect();
    let (map, extras) = Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let state = GameState::new(rules(), &setup, 7).unwrap();
    (MapArt::from_raw(&raw).unwrap(), state)
}

const RED: PlayerId = PlayerId::new(0);

const BLUE: PlayerId = PlayerId::new(1);

/// `player`'s End Turn's events as Red's view is told them.
fn end_turn(state: &mut GameState, player: u8) -> Vec<GameEvent> {
    let [red, _] = both_told(state, player);
    red
}

/// `player`'s End Turn's events as Red's view and as Blue's is told them.
fn both_told(state: &mut GameState, player: u8) -> [Vec<GameEvent>; 2] {
    let mut sink = Vec::new();
    let command = GameCommand::EndTurn;
    let actor = Actor::Player(PlayerId::new(player));
    apply(state, rules(), actor, command, &mut sink).unwrap();
    [RED, BLUE].map(|viewer| events(&sink, Viewer::Player(viewer)))
}

/// Red's day-2 start: the view before it and its events from its `TurnStarted` on, the session's
/// texts told as a session tells them.
fn red_day_two() -> (MapArt, GameObservation, Vec<GameEvent>) {
    let (art, mut state) = game(MAP);
    let _ = end_turn(&mut state, 0);
    let mut before = observe(&state, rules(), Viewer::Player(RED));
    let mut told = end_turn(&mut state, 1);
    let at = told
        .iter()
        .position(|e| matches!(e, GameEvent::TurnStarted { player: 0 }))
        .unwrap();
    for e in &told[..at] {
        before.fold(e);
    }
    let mut start = told.split_off(at);
    for e in &mut start {
        match e {
            GameEvent::TimedEventFired { text, .. } => *text = Some("A timed event.".into()),
            GameEvent::TownEventFired { text, .. } => *text = Some("A town event.".into()),
            _ => {}
        }
    }
    (art, before, start)
}

#[test]
fn a_day_s_timed_and_town_events_as_the_engine_tells_them() {
    let (art, before, start) = red_day_two();
    let creatures = Creatures::new(rules());
    let fired = fired::of(&start, &before, &art, (rules(), &creatures), (None, &[]));
    let held = before.treasury[0];
    assert_eq!(held, 20, "Red's wood");
    let [timed, Fired::Town(town)] = &fired[..] else {
        panic!("{fired:?}");
    };
    // The timed event's: its text, its gold.
    assert_eq!(
        timed,
        &Fired::Timed {
            text: "A timed event.".into(),
            change: [0, 0, 0, 0, 0, 0, 500]
        }
    );
    // The town event's: its change made (wood down to 0), the buildings by their original ids,
    // the visitor's Stables box with the Stables, the creatures added.
    assert_eq!(town.town, 0);
    assert_eq!(town.name, TownName::Own("Brightmoor".into()));
    assert_eq!((town.faction, town.text.as_str()), (0, "A town event."));
    assert_eq!(town.change, [-20, 0, -5, 0, 0, 0, 1000]);
    let built: Vec<u8> = town.built.iter().map(|(b, _)| *b).collect();
    assert_eq!(
        built,
        [5, 14, 16, 21, 30, 40],
        "by id: the Tavern to the Crusaders' dwelling"
    );
    let stables = town.built.iter().find(|(b, _)| *b == 21).unwrap();
    assert_eq!(stables.1, [Visited::Stables]);
    let mut others = town.built.iter().filter(|(b, _)| *b != 21);
    assert!(others.all(|(_, v)| v.is_empty()), "{:?}", town.built);
    // Level 1's Pikemen, level 4's to its upgraded dwelling (Crusaders), level 3's lost.
    assert_eq!(town.added, [(0, 5), (7, 2)]);
}

#[test]
fn a_start_s_events_read_the_same_on_the_view_after_them() {
    // E24 M7 R6: the snapshot after a start (the game's start's, whose events are told, not
    // folded) gives the same boxes as the view before it: every change is the events'.
    let (art, before, start) = red_day_two();
    let mut after = before.clone();
    for e in &start {
        after.fold(e);
    }
    assert_ne!(after.towns, before.towns);
    let creatures = Creatures::new(rules());
    let of = |seen| fired::of(&start, seen, &art, (rules(), &creatures), (None, &[]));
    assert_eq!(of(&after), of(&before));
}

/// Red's game's start on `text`'s map (E24 M7 R6): its first view and what its `GameStartEvents`
/// tell it, read as play reads them.
fn red_day_one(text: &str) -> (GameObservation, Vec<Fired>) {
    let (art, state) = game(text);
    let seen = observe(&state, rules(), Viewer::Player(RED));
    let start = events(state.start_events(), Viewer::Player(RED));
    let creatures = Creatures::new(rules());
    let fired = fired::of(&start, &seen, &art, (rules(), &creatures), (None, &[]));
    (seen, fired)
}

#[test]
fn the_game_s_first_day_s_events_as_a_later_day_s() {
    // E24 M7 R6: the same events on day 1, told by the game's start: the town event's buildings
    // with the visitor's Stables' box (its week mark told since protocol v158), its creatures as
    // the engine added them; the session's texts none here.
    let (seen, fired) = red_day_one(&MAP.replace("day = 2", "day = 1"));
    let [Fired::Timed { change, .. }, Fired::Town(town)] = &fired[..] else {
        panic!("{fired:?}");
    };
    assert_eq!(change, &[0, 0, 0, 0, 0, 0, 500]);
    assert_eq!(town.change, [-20, 0, -5, 0, 0, 0, 1000]);
    let built: Vec<u8> = town.built.iter().map(|(b, _)| *b).collect();
    assert_eq!(built, [5, 14, 16, 21, 30, 40]);
    let given: Vec<(u8, &[Visited])> = (town.built.iter())
        .filter(|(_, v)| !v.is_empty())
        .map(|(b, v)| (*b, &v[..]))
        .collect();
    assert_eq!(given, [(21, &[Visited::Stables][..])]);
    assert_eq!(town.added, [(0, 5), (7, 2)]);
    // The snapshot holds them beside the new dwellings' first creatures (14 Pikemen, 4
    // Crusaders' growth): the counts there are not what the event added.
    let castle = seen.towns.iter().find(|t| t.town == 0).unwrap();
    let available = &castle.buildings.as_ref().unwrap().available;
    assert_eq!((available[0], available[10]), (19, 6), "{available:?}");
}

#[test]
fn a_first_day_s_event_s_creatures_alone() {
    // E24 M7 R6: an event of day 1 that adds creatures and builds nothing, two dwellings standing
    // from the start: the count told, no view before them needed.
    let map = MAP
        .replace("bits = [3]", "bits = [3, 22]")
        .replace("bits = [6, 7, 8, 20, 22, 32], ", "")
        .replace("day = 2", "day = 1");
    let (_, fired) = red_day_one(&map);
    let Fired::Town(town) = &fired[1] else {
        panic!("{fired:?}");
    };
    assert!(town.built.is_empty());
    assert_eq!(town.added, [(0, 5)]);
}

/// Red's town of `faction` with Blue's hero, Red's ally's, on its entrance; the town's event of
/// Red's on day 2 builds `bits`; Tan, of another team, that the game goes on.
fn ally_s(faction: u8, bits: &str) -> String {
    format!(
        r#"
size = 36
terrain = "grass"
heroes = [{{ at = [32, 32] }}, {{ at = [6, 3], owner = 1, class = 2 }}, {{ at = [32, 3], owner = 2 }}]
towns = [{{ at = [8, 3], faction = {faction}, owner = 0, buildings = "fort", name = "Brightmoor", bits = [3], events = [
    {{ message = "A town event.", resources = [0, 0, 0, 0, 0, 0, 0], players = [0], day = 2, bits = {bits} }},
] }}]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
view = [0, 0, 0]
"#
    )
}

#[test]
fn an_ally_s_visitor_s_gifts_are_the_ones_its_own_seat_was_told() {
    // E24 L11 (`MCL-STUB-219` lifted): Blue's hero on Red's town takes the Stables' mark and the
    // Academy's experience of Red's start's buildings; Red's record tells neither, Blue's of the
    // same command both, each the box of its own building.
    for (faction, bits, building, gift) in [
        (0, "[6, 20, 22]", 21, Visited::Stables),
        (5, "[6, 20, 22]", 23, Visited::Scholars(1000)),
    ] {
        let (art, mut state) = game(&ally_s(faction, bits));
        let _ = end_turn(&mut state, 0);
        let _ = end_turn(&mut state, 1);
        let before = observe(&state, rules(), Viewer::Player(RED));
        let [told, lent] = both_told(&mut state, 2);
        let creatures = Creatures::new(rules());
        let gifts = |lent: &[GameEvent]| -> Vec<(u8, Vec<Visited>)> {
            let from = (None, lent);
            let fired = fired::of(&told, &before, &art, (rules(), &creatures), from);
            let [Fired::Town(town)] = &fired[..] else {
                panic!("{fired:?}");
            };
            assert_eq!(town.built.len(), 3, "{:?}", town.built);
            let given = town.built.iter().filter(|(_, boxes)| !boxes.is_empty());
            given.cloned().collect()
        };
        assert_eq!(gifts(&[]), [], "Red's record alone");
        assert_eq!(gifts(&lent), [(building, vec![gift])], "{lent:?}");
        // What another kind of building gives, and what none does, is no box of these.
        let hero = before.adventure.heroes.iter().find(|h| h.owner == 1);
        let changed = |change| GameEvent::HeroChanged {
            player: 1,
            hero: hero.unwrap().id,
            change,
        };
        let others = [
            changed(HeroChange::GainPrimary {
                primary: [1, 0, 0, 0],
            }),
            changed(HeroChange::SetSpellPoints { points: 9 }),
        ];
        assert_eq!(gifts(&others), []);
    }
}
