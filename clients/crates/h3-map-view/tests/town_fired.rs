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
use h3_protocol::wire::game::{GameEvent, GameObservation};

/// The game's templates: a Castle, a hero's.
const LINES: [&str; 2] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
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

/// `player`'s End Turn's events as Red's view is told them.
fn end_turn(state: &mut GameState, player: u8) -> Vec<GameEvent> {
    let mut sink = Vec::new();
    let command = GameCommand::EndTurn;
    let actor = Actor::Player(PlayerId::new(player));
    apply(state, rules(), actor, command, &mut sink).unwrap();
    events(&sink, Viewer::Player(RED))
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
    let fired = fired::of(&start, &before, &art, (rules(), &creatures), None);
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
fn the_view_before_the_start_s_events_counts_a_town_s_setup() {
    // E24 M7 T8b (MCL-STUB-8 lifted, `fired::before_start`): a town whose first view told has no
    // build before it takes its ever-built dwellings' setup counts, an upgraded one's line moved
    // to it (TWN-GRO-005 read again); a second view of it, a view of a town without buildings, a
    // town not in the view and a timed event not today's change nothing.
    let (_, state) = game(MAP);
    let mut after = observe(&state, rules(), Viewer::Player(RED));
    let castle = after.towns.iter_mut().find(|t| t.town == 0).unwrap();
    let buildings = castle.buildings.as_mut().unwrap();
    // The Guardhouse and its upgrade ever built (by their handles, 22 and 29: the original's 30
    // and 37).
    buildings.built.0 |= 1 << 22 | 1 << 29;
    buildings.available.iter_mut().for_each(|a| *a = 99);
    let told = Some(buildings.clone());
    let mut blind = castle.clone();
    blind.town = 9;
    blind.buildings = None;
    after.towns.push(blind);
    let changed = |town: u16| GameEvent::TownChanged {
        player: 0,
        town,
        owner: Some(0),
        fort: 0,
        capitol: false,
        built_today: false,
        level: 0,
        slots: false,
        hall: None,
        garrison_hero: false,
        buildings: told.clone(),
    };
    let today = after.events_today.clone();
    let start = [
        GameEvent::TimedEventFired {
            player: 0,
            event: 77,
            text: None,
        },
        changed(0),
        changed(0),
        changed(9),
        changed(12),
    ];
    let before = fired::before_start(&after, &start, rules());
    assert_eq!(before.events_today, today);
    let view = |town: u16| before.towns.iter().find(|t| t.town == town).unwrap();
    let available = &view(0).buildings.as_ref().unwrap().available;
    // The Pikemen's growth at the Halberdiers' index (line 1's upgrade, 7), the base's 0.
    assert_eq!((available[0], available[7]), (0, 14), "{available:?}");
    assert_eq!(available.len(), 14);
    assert!(view(9).buildings.is_none());
    assert_eq!(before.towns.len(), after.towns.len());
}

#[test]
fn the_view_before_the_start_s_events_undoes_what_they_made() {
    // E24 M7 T8b (`fired::before_start`): Red's day-2 start folded on the view before it (a
    // snapshot after them, as the game's start's) and undone again: the treasury less the gains
    // plus the losses, today's timed event taken out, the town's builds' bits cleared (a base its
    // upgrade's build set, told by no build of its own, left), a built town's counts left as told;
    // another player's gains and losses change nothing.
    let (_, before, mut start) = red_day_two();
    let mut after = before.clone();
    for e in &start {
        after.fold(e);
    }
    let castle = |o: &GameObservation| {
        let town = o.towns.iter().find(|t| t.town == 0).unwrap();
        town.buildings.clone().unwrap()
    };
    // What the start made: the town event's wood taken, its gold and the timed event's given, the
    // timed event today's.
    assert_eq!(
        (before.treasury[0], after.treasury[0]),
        (20, 0),
        "Red's wood"
    );
    assert_eq!(after.treasury[6], before.treasury[6] + 1500, "Red's gold");
    assert_eq!(
        (before.events_today.len(), after.events_today.len()),
        (0, 1)
    );
    // Six buildings built (by their handles: the Tavern, 4, to the upgraded Barracks, 32), and the
    // Barracks (25) set with its upgrade, told by no `TownBuilt` of its own.
    let built = |o: &GameObservation| castle(o).built.0;
    let builds = (start.iter()).fold(0_u64, |bits, e| match e {
        GameEvent::TownBuilt { building, .. } => bits | 1 << *building,
        _ => bits,
    });
    let barracks = 1 << 25;
    assert_eq!(builds.count_ones(), 6);
    assert_eq!(built(&after) & !built(&before), builds | barracks);
    start.extend([
        GameEvent::ResourceGained {
            player: 1,
            resource: 6,
            amount: 700,
        },
        GameEvent::ResourceLost {
            player: 1,
            resource: 0,
            amount: 7,
        },
    ]);
    let undone = fired::before_start(&after, &start, rules());
    assert_eq!(undone.treasury, before.treasury);
    assert_eq!(undone.events_today, before.events_today);
    // The builds' bits cleared: the view before them but the Barracks no build told.
    assert_eq!(built(&undone), built(&before) | barracks);
    assert_eq!(castle(&undone).available, castle(&after).available);
}
