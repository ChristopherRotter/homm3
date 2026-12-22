//! The Castle Gate's town list and what its jump changes on the map (E24 M7 T6e4;
//! `docs/epics/E24-design-m7.md` §7.80, §7.81), from the engine's views of a game on a situation's
//! map: `town::gate` (the towns listed, the visitor sent, the dialog's texts) and
//! `engine::town_after`'s hero sent and tiles revealed (the repository's packs; no installation).
//! Integration tests alone (the coverage gate counts the library's two builds apart).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::{PlayerId, TownId};
use h3_game::{
    Actor, GameCommand, GameRuleset, GameState, NoopSink, TownCommand, TownHeroChange, Viewer,
    apply,
};
use h3_map::Limits;
use h3_map::model::Pos;
use h3_map::writer::{self, ObjectTemplate};
use h3_map_view::art::MapArt;
use h3_map_view::engine::{Creatures, town_after};
use h3_map_view::situation::Situation;
use h3_map_view::tables::{self, TownArt};
use h3_map_view::town::gate::{KEYS, list, sends, targets};
use h3_map_view::town::played::Listed;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::GameObservation;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::town_gate::Caller;

/// The game's templates: a Castle, an Inferno, a hero's.
const LINES: [&str; 3] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVCinfx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 3 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
];

/// Red's Infernos with the Castle Gate: the first (Red's hero its visitor), the second free, the
/// third with Red's other hero on its entrance, the fourth free with Blue's (an ally's) on it; an
/// Inferno without the gate, a Castle; Blue's own Inferno with the gate; Tan's hero, their enemy.
const MAP: &str = r#"
size = 72
terrain = "grass"
heroes = [
    { at = [8, 10], class = 5, map_army = [[28, 20]] },
    { at = [32, 10], class = 1, map_army = [[0, 15]] },
    { at = [44, 10], owner = 1, class = 6, map_army = [[0, 15]] },
    { at = [66, 66], owner = 2, class = 2, map_army = [[0, 15]] },
]
towns = [
    { at = [10, 10], faction = 3, owner = 0, buildings = "fort", name = "Ashford", bits = [19] },
    { at = [22, 10], faction = 3, owner = 0, buildings = "fort", name = "Briarwood", bits = [19] },
    { at = [34, 10], faction = 3, owner = 0, buildings = "fort", name = "Coldpeak", bits = [19] },
    { at = [46, 10], faction = 3, owner = 0, buildings = "fort", name = "Duskmoor", bits = [19] },
    { at = [10, 30], faction = 3, owner = 0, buildings = "fort", name = "Elmgrave" },
    { at = [22, 30], faction = 0, owner = 0, buildings = "fort", name = "Fernhollow", bits = [19] },
    { at = [34, 30], faction = 3, owner = 1, buildings = "fort", name = "Greywater", bits = [19] },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
select = { hero = [8, 10] }
view = [0, 0, 0]
"#;

fn load(profile: &str) -> GameRuleset {
    let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
    let ids = ["base", "ab", "sod"].map(String::from);
    h3_files::adventure::load_rules(&packs, &ids, profile).unwrap()
}

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| load("base:faithful"))
}

fn town_art() -> TownArt {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml");
    let text = std::fs::read_to_string(path).unwrap();
    tables::load(&[tables::parse(&text).unwrap()], "base")
        .unwrap()
        .map
        .towns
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
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let state = GameState::new(rules(), &setup, 7).unwrap();
    (MapArt::from_raw(&raw).unwrap(), state)
}

fn red(state: &GameState) -> GameObservation {
    observe(state, rules(), Viewer::Player(PlayerId::new(0)))
}

fn played(state: &mut GameState, command: TownCommand) {
    let actor = Actor::Player(PlayerId::new(0));
    let command = GameCommand::Town(command);
    apply(state, rules(), actor, command, &mut NoopSink).unwrap();
}

/// The town named `name` of `o` as a list shows it, its entrance two tiles left of its anchor.
fn listed(o: &GameObservation, name: &str) -> Listed {
    let town = o.towns.iter().find(|t| t.name == name).unwrap();
    Listed {
        town: town.town,
        name: name.to_owned(),
        entrance: Some([i32::from(town.anchor.x) - 2, i32::from(town.anchor.y), 0]),
        frame: 0,
    }
}

/// Red's towns in its list's order.
fn own(o: &GameObservation) -> Vec<Listed> {
    let names = o.towns.iter().filter(|t| t.owner == Some(0));
    names.map(|t| listed(o, &t.name)).collect()
}

/// The names of the towns at `places` of `list`.
fn names(list: &[Listed], places: &[usize]) -> Vec<String> {
    places.iter().map(|&p| list[p].name.clone()).collect()
}

#[test]
fn the_list_holds_the_viewers_own_free_gated_towns_and_its_texts() {
    let (_, state) = game();
    let view = red(&state);
    let own = own(&view);
    // Not the town shown, the towns with a hero on their entrance (Red's own, an ally's), without
    // the gate, of another faction, nor an ally's.
    let ashford = listed(&view, "Ashford").town;
    let places = targets(&view, (&own, ashford), rules());
    assert_eq!(names(&own, &places), ["Briarwood"]);
    // From the ally's Inferno the viewer's own towns too.
    let greywater = listed(&view, "Greywater").town;
    let places = targets(&view, (&own, greywater), rules());
    assert_eq!(names(&own, &places), ["Briarwood"]);
    let json = r#"{ "map.town.gate.title": "Gate", "map.town.gate.choose": "Select" }"#;
    let texts = Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    };
    let gate = list(&texts, names(&own, &places).into_iter());
    assert_eq!(gate.caller, Caller::CastleGate);
    assert_eq!(
        (gate.title.as_str(), gate.subtitle.as_str()),
        ("Gate", "Select")
    );
    assert!(gate.towns.iter().all(|t| t.takes && t.name == "Briarwood"));
    assert_eq!(KEYS[0], "map.town.gate.no-visitor");
}

#[test]
fn the_visitor_the_engine_sends() {
    // TWN-CGT-001 with `TWN-QUIRK-29`: the viewer's own hero always, an ally's from the viewer's
    // own town under `faithful` alone; no visitor none; an ally's in the ally's own town never.
    let (_, state) = game();
    let view = red(&state);
    let strict = load("base:strict-fixed");
    let at = |name: &str| listed(&view, name);
    assert!(sends(&view, &at("Ashford"), rules()));
    assert!(sends(&view, &at("Ashford"), &strict));
    assert!(sends(&view, &at("Duskmoor"), rules()));
    assert!(!sends(&view, &at("Duskmoor"), &strict));
    assert!(!sends(&view, &at("Briarwood"), rules()));
    // The engine agrees: the ally's visitor goes under `faithful`, and `strict-fixed` refuses it.
    let gate = GameCommand::Town(TownCommand::CastleGate {
        town: TownId::new(at("Duskmoor").town),
        target: TownId::new(at("Briarwood").town),
    });
    let actor = Actor::Player(PlayerId::new(0));
    let mut sent = state.clone();
    apply(&mut sent, rules(), actor, gate.clone(), &mut NoopSink).unwrap();
    // Blue's hero over Blue's town's entrance (`Greywater`'s set as Duskmoor's): not the viewer's
    // to send.
    let mut elsewhere = at("Duskmoor");
    elsewhere.town = at("Greywater").town;
    assert!(!sends(&view, &elsewhere, rules()));
}

#[test]
fn the_hero_sent_stands_at_the_other_entrance_and_its_reveal_is_told() {
    let (art, mut state) = game();
    let creatures = Creatures::new(rules());
    let numbered = (rules(), &creatures);
    let towns = town_art();
    let before = red(&state);
    let (ashford, briarwood) = (listed(&before, "Ashford"), listed(&before, "Briarwood"));
    let (from, to) = (TownId::new(ashford.town), TownId::new(briarwood.town));
    let hero = (before.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (8, 10))
        .unwrap()
        .id;
    let kind = before.heroes.iter().find(|h| h.id == hero).unwrap();
    let kind = u8::try_from(kind.hero_type).unwrap();
    let still = town_after((&before, &before, &[]), (&art, &towns), None, numbered);
    assert!(still.moved.is_empty() && still.revealed.is_empty());
    let gate = TownCommand::CastleGate {
        town: from,
        target: to,
    };
    played(&mut state, gate);
    let sent = red(&state);
    let after = town_after((&before, &sent, &[]), (&art, &towns), None, numbered);
    assert_eq!(after.moved, [(kind, Pos { x: 20, y: 10, z: 0 })]);
    assert!(after.gone.is_empty() && after.came.is_empty());
    // Every tile told is one the view after explored and the one before did not.
    let seen = |o: &GameObservation, p: &Pos| {
        let a = &o.adventure;
        let row = usize::from(p.y) * usize::from(a.stride);
        a.explored[row + usize::from(p.x) / 64].0 >> (p.x % 64) & 1 == 1
    };
    assert!((after.revealed.iter()).all(|p| seen(&sent, p) && !seen(&before, p)));
    // Then into the other town's garrison: gone alone.
    let enter = TownCommand::Heroes {
        town: to,
        change: TownHeroChange::Enter,
    };
    played(&mut state, enter);
    let inside = red(&state);
    let after = town_after((&before, &inside, &[]), (&art, &towns), None, numbered);
    assert!(after.moved.is_empty());
    assert_eq!(after.gone, [kind]);
    // Out again there, put on the map by the screen: gone and come at the other entrance.
    let leave = TownCommand::Heroes {
        town: to,
        change: TownHeroChange::Leave,
    };
    played(&mut state, leave);
    let out = red(&state);
    let after = town_after((&before, &out, &[hero]), (&art, &towns), None, numbered);
    assert!(after.moved.is_empty());
    assert_eq!(after.came.len(), 1);
    assert_eq!(after.came[0].hero.at, Pos { x: 20, y: 10, z: 0 });
}
