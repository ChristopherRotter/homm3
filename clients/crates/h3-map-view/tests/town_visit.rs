//! `h3_map_view::town::visit` on the engine's own events (E24 M7's leftovers, R8 (a);
//! `docs/epics/E24-design-m7.md` §7.84): whose boxes a visit with an ally's hero or in an ally's
//! town shows, on a situation's map with the repository's packs (no installation).

use std::collections::BTreeMap;
use std::path::Path;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, GameState, Viewer};
use h3_map::Limits;
use h3_map::writer::{self, ObjectTemplate};
use h3_map_view::shipyard;
use h3_map_view::situation::Situation;
use h3_map_view::town::visit::{self, Visited, VisitedTown};
use h3_protocol::map::game::{command_to_engine, events, observe};
use h3_protocol::wire::game::{
    AdventureCommand, GameCommand, GameEvent, GameObservation, Pos, TownCommand,
};

/// The game's templates: a Dungeon, a hero's.
const LINES: [&str; 2] = [
    "AVCdunx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 5 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
];

/// Red's Dungeon Fenhollow with a Mana Vortex (18) and an Academy of Battle Scholars (20), its ally
/// Blue's hero on its entrance from the start; Blue's Dungeon Elmwood with the same, Red's hero
/// below its entrance; Tan's hero their enemy.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [22, 29], class = 5 },
    { at = [18, 20], owner = 1, class = 1 },
    { at = [33, 33], owner = 2 },
]
towns = [
    { at = [20, 20], faction = 5, owner = 0, buildings = "capitol", name = "Fenhollow", bits = [18, 20] },
    { at = [24, 28], faction = 5, owner = 1, buildings = "capitol", name = "Elmwood", bits = [18, 20] },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
select = { town = [20, 20] }
view = [0, 0, 0]
"#;

const RED: PlayerId = PlayerId::new(0);

fn rules() -> GameRuleset {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
    let ids = ["base", "ab", "sod"].map(String::from);
    h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
}

/// A game on the map.
fn game(rules: &GameRuleset) -> GameState {
    let templates: Vec<ObjectTemplate> = LINES
        .iter()
        .map(|l| ObjectTemplate::from_objects_txt(l).unwrap())
        .collect();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    GameState::new(rules, &setup, 7).unwrap()
}

fn view(state: &GameState, rules: &GameRuleset) -> GameObservation {
    observe(state, rules, Viewer::Player(RED))
}

/// Red's `command`: the events Red is told.
fn play(state: &mut GameState, rules: &GameRuleset, command: GameCommand) -> Vec<GameEvent> {
    let command = command_to_engine(command).unwrap();
    let mut told = Vec::new();
    h3_game::apply(state, rules, Actor::Player(RED), command, &mut told).unwrap();
    events(&told, Viewer::Player(RED))
}

/// The hero at (`x`, `y`) of `view`.
fn hero_at(view: &GameObservation, (x, y): (u16, u16)) -> Option<u16> {
    (view.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (x, y))
        .map(|h| h.id)
}

#[test]
fn a_town_s_boat_costs_the_rules_price() {
    // T6E-10: the engine's `boat_price` of the repository's packs, the original's.
    assert_eq!(shipyard::town_price(&rules()), shipyard::PRICE);
}

#[test]
fn an_ally_s_visitor_s_vortex_is_told_by_the_viewer_s_own_town() {
    let rules = rules();
    let mut state = game(&rules);
    let before = view(&state, &rules);
    let (town, visitor) = (before.towns[0].town, hero_at(&before, (18, 20)));
    assert!(visitor.is_some_and(|hero| !before.hero_list.contains(&hero)));
    let stables = visit::stables(&rules);
    let open = GameCommand::Town {
        command: TownCommand::Open { town },
    };
    let told = play(&mut state, &rules, open);
    // Red sits here: the Vortex's box, the town's owner's; the hero's Academy box and level are
    // Blue's, not told to Red (`MCL-Q325`).
    let here = VisitedTown::of(&before, town, &[0]);
    assert!(here.here && here.full);
    let boxes = |heroes, place| visit::boxes(&told, heroes, place, stables);
    assert_eq!(
        boxes([None, visitor], here),
        [vec![], vec![Visited::Vortex]]
    );
    // Not where the owner is not here, nor without a visitor, nor with the flag spent before it
    // (another change of the town's view), nor for another town.
    let elsewhere = VisitedTown::of(&before, town, &[1]);
    assert_eq!(boxes([None, visitor], elsewhere), [vec![], vec![]]);
    assert_eq!(boxes([None, None], here), [vec![], vec![]]);
    let spent = VisitedTown::of(&view(&state, &rules), town, &[0]);
    assert!(spent.here && !spent.full);
    assert_eq!(boxes([None, visitor], spent), [vec![], vec![]]);
    let other = VisitedTown {
        town: town + 1,
        ..here
    };
    assert_eq!(boxes([None, visitor], other), [vec![], vec![]]);
    // A town the view has not, one it sees no owner's facts of: neither.
    let none = VisitedTown::of(&before, u16::MAX, &[0]);
    assert!(!none.here && !none.full);
}

#[test]
fn an_own_hero_s_vortex_in_an_ally_s_town_shows_where_the_ally_is_here() {
    let rules = rules();
    let mut state = game(&rules);
    let before = view(&state, &rules);
    let town = before.towns[1].town;
    let hero = hero_at(&before, (22, 29));
    let walk = GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: hero.unwrap(),
            path: vec![Pos {
                x: 22,
                y: 28,
                level: 0,
            }],
        },
    };
    let told = play(&mut state, &rules, walk);
    let stables = visit::stables(&rules);
    let boxes = |here: &[u8]| {
        let place = VisitedTown::of(&before, town, here);
        assert!(!place.full, "an ally's town's flag is its owner's");
        visit::boxes(&told, [None, hero], place, stables)
    };
    // The Academy's is the hero's owner's; the Vortex's the ally's, here in a hot seat alone.
    let academy = Visited::Scholars(1000);
    assert_eq!(boxes(&[0]), [vec![], vec![academy]]);
    assert_eq!(boxes(&[0, 1]), [vec![], vec![Visited::Vortex, academy]]);
}
