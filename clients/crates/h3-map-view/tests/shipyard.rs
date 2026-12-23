//! An own Shipyard used from afar by the engine's view (E24 M6 T9,
//! `docs/epics/E24-design-m6.md` §6.65; `h3_map_view::shipyard::own`), on a game the engine builds and
//! plays on a writer's map with the repository's packs (no original data).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, GameState, Viewer};
use h3_map::model::Pos;
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, writer};
use h3_map_view::shipyard::{self, PRICE, Visit};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{command_to_engine, observe};
use h3_protocol::wire::game::GameObservation;

const RED: PlayerId = PlayerId::new(0);
/// Red's Shipyard's body, its entrance, and its boat tile.
const BODY: [i32; 3] = [5, 7, 0];
const DOOR: [i32; 3] = [6, 7, 0];
const TILE: Pos = Pos { x: 4, y: 6, z: 0 };

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// Red's game with its Shipyard at (7, 7), a lake above it when there is `water`.
fn game(water: bool) -> GameState {
    let lake = if water {
        "patches = [{ terrain = \"water\", from = [2, 2], to = [10, 6] }]\n"
    } else {
        ""
    };
    let text = format!(
        "size = 36\nterrain = \"grass\"\n{lake}heroes = [\n    {{ at = [6, 9], class = 2 }},\n    \
         {{ at = [32, 32], owner = 1, class = 0 }},\n]\nobjects = [{{ def = \"AVXshyd0.def\", at = \
         [7, 7], owner = 0 }}]\nview = [0, 0, 0]\n"
    );
    let template = "AVXshyd0.def 000111111111111111111111111111111111111111111111 \
                    010000000000000000000000000000000000000000000000 011111111 011111111 87 0 0 0";
    let templates = [ObjectTemplate::from_objects_txt(template).unwrap()];
    let (map, extras) = Situation::parse(&text)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    GameState::new(rules(), &setup, 7).unwrap()
}

fn view(state: &GameState) -> GameObservation {
    observe(state, rules(), Viewer::Player(RED))
}

#[test]
fn an_own_shipyard_by_the_view_and_its_build_the_engine_s() {
    let mut state = game(true);
    let mut seen = view(&state);
    let used = shipyard::own(&seen, rules(), BODY).unwrap();
    assert_eq!(shipyard::own(&seen, rules(), DOOR), Some(used));
    assert_eq!(used.visit, Visit::Dialog { tile: Some(TILE) });
    assert_eq!(used.price, PRICE);
    // Off its tiles, on another level, far away: none.
    for at in [[5, 6, 0], [5, 7, 1], [20, 20, 0], [9, 7, 0]] {
        assert_eq!(shipyard::own(&seen, rules(), at), None, "{at:?}");
    }
    // The treasury short of the gold, or of the wood.
    let treasury = seen.treasury.clone();
    for (resource, held) in [(6, PRICE[0] - 1), (0, PRICE[1] - 1)] {
        seen.treasury[resource] = held;
        let used = shipyard::own(&seen, rules(), BODY).unwrap();
        assert_eq!(used.visit, Visit::Poor);
        seen.treasury.clone_from(&treasury);
    }
    // A hero on the boat tile, then the engine's boat there, built by the command and paid.
    seen.adventure.heroes[0].pos = seen.adventure.objects[0].boat_tile.unwrap();
    let taken = |seen| shipyard::own(seen, rules(), BODY).unwrap().visit;
    assert_eq!(taken(&seen), Visit::Taken);
    let command = command_to_engine(used.build()).unwrap();
    let mut told = Vec::new();
    h3_game::apply(&mut state, rules(), Actor::Player(RED), command, &mut told).unwrap();
    let seen = view(&state);
    assert_eq!(taken(&seen), Visit::Taken);
    assert_eq!(seen.treasury[6], treasury[6] - PRICE[0]);
    // Another object's tile, and no water near the Shipyard.
    let mut other = seen.clone();
    other.adventure.objects[0].object_type = u16::MAX;
    assert_eq!(shipyard::own(&other, rules(), BODY), None);
    let dry = view(&game(false));
    let used = shipyard::own(&dry, rules(), BODY).unwrap();
    assert_eq!(used.visit, Visit::Blocked);
}
