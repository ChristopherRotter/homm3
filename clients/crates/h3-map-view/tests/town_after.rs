//! `h3_map_view::engine::town_after` (E24 M7 T3b2b; `docs/epics/E24-design-m7.md` §7.24): a
//! town screen's heroes' moves as the map learns them at its close, from the engine's views of a
//! game on a situation's map before and after the moves (the repository's packs; no
//! installation). Integration tests alone (the coverage gate counts the library's two builds
//! apart).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::{PlayerId, TownId};
use h3_game::{
    Actor, GameCommand, GameRuleset, GameState, NoopSink, TownCommand, TownHeroChange, Viewer,
    apply,
};
use h3_map::Limits;
use h3_map::writer::{self, ObjectTemplate};
use h3_map_view::art::MapArt;
use h3_map_view::engine::{Creatures, town_after};
use h3_map_view::live::{Facing, LiveHero};
use h3_map_view::situation::Situation;
use h3_map_view::timeline::SeenHero;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::GameObservation;

/// The game's templates: a Castle, a hero's.
const LINES: [&str; 2] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
];

/// Red's Castle with its own garrison and Red's hero on its entrance, another of Red's away,
/// Blue's.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [14, 8], class = 5, map_army = [[28, 20]] },
    { at = [8, 10], class = 1, map_army = [[0, 15]] },
    { at = [33, 33], owner = 1, class = 6 },
]
towns = [
    { at = [16, 8], faction = 0, owner = 0, buildings = "fort", name = "Brightmoor", garrison = [[0, 50]] },
]
select = { town = [16, 8] }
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

/// A game on the map: its art and its state.
fn game() -> (MapArt, GameState) {
    let templates: Vec<ObjectTemplate> = LINES
        .iter()
        .map(|l| ObjectTemplate::from_objects_txt(l).unwrap())
        .collect();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let rules = rules();
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    (MapArt::from_raw(&raw).unwrap(), state)
}

fn red(state: &GameState) -> GameObservation {
    observe(state, rules(), Viewer::Player(PlayerId::new(0)))
}

/// Red's heroes' move `change` at the Castle, taken.
fn moved(state: &mut GameState, change: TownHeroChange) {
    let command = GameCommand::Town(TownCommand::Heroes {
        town: TownId::new(0),
        change,
    });
    apply(
        state,
        rules(),
        Actor::Player(PlayerId::new(0)),
        command,
        &mut NoopSink,
    )
    .unwrap();
}

/// The type of the hero standing at `(x, y)` in `o`.
fn type_at(o: &GameObservation, x: u16, y: u16) -> u8 {
    let hero = o
        .adventure
        .heroes
        .iter()
        .find(|h| (h.pos.x, h.pos.y) == (x, y))
        .unwrap();
    let info = o.heroes.iter().find(|i| i.id == hero.id).unwrap();
    u8::try_from(info.hero_type).unwrap()
}

#[test]
fn the_visitor_into_the_garrison_and_out_again() {
    let (art, mut state) = game();
    let creatures = Creatures::new(rules());
    let numbered = (rules(), &creatures);
    let before = red(&state);
    let (visitor, away) = (type_at(&before, 14, 8), type_at(&before, 8, 10));
    // Nothing moved: no hero gone or come, the list and the windows as the view's.
    let still = town_after((&before, &before), &art, None, numbered);
    assert!(still.gone.is_empty() && still.came.is_empty());
    let listed: Vec<u8> = still.heroes.iter().map(|h| h.0).collect();
    assert_eq!(listed.len(), 2);
    assert!(listed.contains(&visitor) && listed.contains(&away));
    // The visitor into the garrison: gone (Blue's hero never), the list Red's other hero alone,
    // its row and window the view's, the town's window its garrison hero's (the garrison's
    // Pikemen joined its army).
    moved(&mut state, TownHeroChange::Enter);
    let entered = red(&state);
    let after = town_after((&before, &entered), &art, None, numbered);
    assert_eq!(after.gone, [visitor]);
    assert!(after.came.is_empty());
    assert_eq!(after.heroes.len(), 1);
    let (id, row, status) = &after.heroes[0];
    assert_eq!(*id, away);
    assert_eq!(row.portrait, away);
    assert!(row.movable && !row.asleep && row.points > 0);
    assert_eq!(status.hero, away);
    let town = after.towns[0].as_ref().unwrap();
    assert!(town.garrison);
    let army: Vec<(u16, i32)> = town
        .army
        .iter()
        .flatten()
        .map(|s| (s.creature, s.count))
        .collect();
    assert_eq!(army, [(28, 20), (0, 50)]);
    // Out again: come onto the entrance as a reveal draws it (its type's class, Red's colour,
    // facing right), at the list's end; the town's window its own garrison's, empty.
    moved(&mut state, TownHeroChange::Leave);
    let left = red(&state);
    let after = town_after((&entered, &left), &art, None, numbered);
    assert!(after.gone.is_empty());
    let class = rules()
        .core()
        .hero_type(h3_kernel::Handle::from_raw(u16::from(visitor)))
        .unwrap()
        .class
        .index();
    assert_eq!(
        after.came,
        [SeenHero {
            hero: LiveHero {
                at: h3_map::model::Pos { x: 14, y: 8, z: 0 },
                class: u8::try_from(class).unwrap(),
                owner: 0,
                facing: Facing::Right,
                boat: None,
            },
            id: visitor,
            own_name: false,
        }]
    );
    let listed: Vec<u8> = after.heroes.iter().map(|h| h.0).collect();
    assert_eq!(listed, [away, visitor]);
    let town = after.towns[0].as_ref().unwrap();
    assert!(!town.garrison && town.army.iter().all(Option::is_none));
    // The visitor's window after: its army with the garrison's.
    assert_eq!(after.heroes[1].2.army[1].map(|s| s.count), Some(50));
}
