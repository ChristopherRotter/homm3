//! `h3_map_view::engine` (E24 M4 T3a): a whole game's record read and checked, and its start as a
//! capture's live part, on a game the engine builds on a writer's map with the repository's packs
//! (no original data): a random resource, monster and artifact, an owned sawmill, a pile, heroes
//! of three colours and an empty boat; then every refusal, and what `differences` finds. Since
//! E24 M4 T3b1 the panels: the kingdom, the status window, the kingdom's window and what choosing
//! each hero and town shows, on a map with Red's town (`PANELS`).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_adventure::{ObjectKind, ObjectTypeId};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::{self, ObjectTemplate};
use h3_map::{Limits, MAP_IMPORT_VERSION};
use h3_map_view::art::told::ToldArt;
use h3_map_view::art::{ArtError, MapArt};
use h3_map_view::asks::Fade;
use h3_map_view::engine::{self, Art, Refused};
use h3_map_view::hover::Facts;
use h3_map_view::live::Drawn;
use h3_map_view::picks;
use h3_map_view::record::Records;
use h3_map_view::situation::Situation;
use h3_map_view::tables::{self, TownArt};
use h3_map_view::timeline::Sighted;
use h3_protocol::RECORD_FORMAT_VERSION;
use h3_protocol::codec;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::game::{
    Amount, GameObservation, GameRecordHeader, GarrisonStack, Guards, GuardsSeen, HeroLook,
    HeroLooks, Known, KnownObject, ListedName, MapIdentity, Object, ObjectRef, OwnLook, SkillLevel,
    StepEnd, TypeLook, VisitBonus,
};
use h3_protocol::wire::{ServerMessage, WireU64};
use toml::Value;

#[path = "engine/changes.rs"]
mod changes;
#[path = "engine/errands.rs"]
mod errands;
#[path = "engine/given.rs"]
mod given;
#[path = "engine/popups.rs"]
mod popups;
#[path = "engine/resumed.rs"]
mod resumed;
#[path = "engine/spoiled.rs"]
mod spoiled;
#[path = "engine/steps.rs"]
mod steps;

/// The map: Red's hero beside the objects, Blue's in its sight, Purple's far off; a water tile with
/// an empty boat; a random resource, monster, artifact and dwelling, Red's sawmill and a pile of
/// wood.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2 },
    { at = [12, 10], owner = 1, class = 9 },
    { at = [34, 34], owner = 2 },
]
tiles = [{ at = [8, 12], terrain = "water", picture = 21 }]
boats = [{ at = [8, 12], kind = 1 }]
view = [0, 0, 0]

[[objects]]
def = "AVTrndm0.def"
at = [14, 10]

[[objects]]
def = "AVArand.def"
at = [8, 9]

[[objects]]
def = "AVMsawg0.def"
at = [6, 10]
owner = 0

[[objects]]
def = "AVTwood0.def"
at = [13, 12]
amount = 5

[[objects]]
def = "AVWmrnd0.def"
at = [10, 13]

[[objects]]
def = "avrcgen0.def"
at = [8, 15]
"#;

/// The map's templates as `Objects.txt` gives them, a boat's and a Castle's among them.
const LINES: [&str; 8] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "avrcgen0.def 001111110011111111111111111111111111111111111111 110000000000000000000000000000000000000000000000 111111111 011111111 216 0 0 0",
    "AVXboat1.def 101111111111111111111111111111111111111111111111 010000000000000000000000000000000000000000000000 100000000 100000000 8 1 0 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
    "AVArand.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 65 0 4 0",
    "AVMsawg0.def 000011110011111111111111111111111111111111111111 010000000000000000000000000000000000000000000000 111111111 000010100 53 0 0 0",
    "AVTwood0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 79 0 5 0",
    "AVWmrnd0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 71 0 2 0",
];

/// The game's templates: the map's, then a monster's of every creature (`M<creature>.def`).
/// A visit placed on object `object` of `class` on its own tile (E24 M5 T4c: `visits::lay`'s
/// `object_at`), from beside or not.
fn placed(
    v: &engine::Visit,
    object: usize,
    class: [u32; 2],
    beside: bool,
) -> engine::visits::Placed {
    engine::visits::Placed {
        at: v.at,
        object,
        class,
        word: None,
        beside,
    }
}

fn templates() -> Vec<ObjectTemplate> {
    let monster = |c: u32| {
        format!(
            "M{c:03}.def 0{} 1{} 111111111 000000001 54 {c} 2 0",
            "1".repeat(47),
            "0".repeat(47)
        )
    };
    // An artifact's own (E24 L5): from 128 on the editor's number is one more (MCL-Q3).
    let artifact = |a: u32| {
        format!(
            "AVA{:04}.def 0{} 1{} 111111111 000000001 5 {a} 4 0",
            a + u32::from(a >= 128),
            "1".repeat(47),
            "0".repeat(47)
        )
    };
    LINES
        .iter()
        .map(|line| (*line).to_owned())
        .chain((0..160).map(monster))
        .chain((0..144).map(artifact))
        .map(|line| ObjectTemplate::from_objects_txt(&line).unwrap())
        .collect()
}

/// The repository's packs, Complete's content, the faithful profile.
fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The handle of the packs' creature `key` (the engine's, by the packs' order).
fn handle(key: &str) -> u16 {
    rules().core().creature_by_key(key).unwrap().raw()
}

/// The committed tables' records (`[map.records]`): the classes the game loads the map's as.
fn records() -> &'static Records {
    static RECORDS: OnceLock<Records> = OnceLock::new();
    RECORDS.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml");
        let text = std::fs::read_to_string(path).unwrap();
        tables::load(&[tables::parse(&text).unwrap()], "base")
            .unwrap()
            .records
    })
}

/// A situation's map file, gzip-compressed as the engine reads it.
fn map_file(text: &str) -> Vec<u8> {
    let (map, extras) = Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    writer::gzip(&writer::write_with(&map, &extras).unwrap())
}

/// A game on the map: its file, its art, Red's first observation and the record's header.
struct Game {
    bytes: Vec<u8>,
    art: MapArt,
    observation: GameObservation,
    header: GameRecordHeader,
}

fn game() -> Game {
    game_on(map_file(MAP))
}

/// A game on the map file `bytes`.
fn game_on(bytes: Vec<u8>) -> Game {
    let rules = rules();
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    Game {
        art: MapArt::from_raw(&raw).unwrap(),
        observation: observe(&state, rules, Viewer::Player(PlayerId::new(0))),
        header: header_on(&bytes),
        bytes,
    }
}

/// The header of a record of a game on the map file `bytes` under the packs' rules.
fn header_on(bytes: &[u8]) -> GameRecordHeader {
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    GameRecordHeader {
        format: RECORD_FORMAT_VERSION,
        game: 0,
        player: 0,
        manifest: manifest(rules(), identity),
        first: 1,
    }
}

/// A record's text: the header, then each message, a line each (a blank line among them).
fn text(header: &GameRecordHeader, messages: &[ServerMessage]) -> String {
    let mut lines = vec![codec::encode_text(header), String::new()];
    lines.extend(messages.iter().map(codec::encode_text));
    lines.join("\n")
}

fn snapshot(observation: &GameObservation) -> ServerMessage {
    ServerMessage::GameSnapshot {
        n: 1,
        observation: observation.clone(),
    }
}

/// The start of `observation`'s record on the game's map.
fn start(g: &Game, observation: &GameObservation) -> Result<engine::Start, Refused> {
    start_with(g, observation, &templates())
}

/// [`start`] with the game's templates `templates`.
fn start_with(
    g: &Game,
    observation: &GameObservation,
    templates: &[ObjectTemplate],
) -> Result<engine::Start, Refused> {
    let record = text(&g.header, &[snapshot(observation)]);
    let loaded = engine::load(&record, &g.bytes, rules())?;
    engine::start(
        &loaded,
        Art::File(&g.art),
        templates,
        &town_art(),
        records(),
        rules(),
    )
}

/// Every faction's town pictures, named by their list and faction.
fn town_art() -> TownArt {
    let list = |word: &str| (0..9).map(|f| format!("{word}{f}.def")).collect();
    TownArt {
        village: list("village"),
        fort: list("fort"),
        capitol: list("capitol"),
    }
}

/// The index of the map's object whose template is `def`.
fn object(g: &Game, def: &str) -> usize {
    (0..g.art.objects.len())
        .find(|&i| g.art.templates[g.art.objects[i].template].def == def)
        .unwrap()
}

fn numbers(value: &Value) -> Vec<i64> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_integer().unwrap())
        .collect()
}

/// An object taken and nothing given.
fn taken_alone() -> engine::visits::Told {
    engine::visits::Told::Taken {
        gain: h3_map_view::finds::Gain::default(),
    }
}

#[test]
fn a_start_as_the_original_s_live_part() {
    let g = game();
    let start = start(&g, &g.observation).unwrap();
    let t = &start.table;
    assert_eq!(t["viewer"], Value::Integer(0));
    let defs = t["defs"].as_array().unwrap();
    let classes = t["classes"].as_array().unwrap();
    let owners = t["owners"].as_array().unwrap();
    // The random resource became the pile of its drawn resource, named as the original's copy.
    let resource = object(&g, "AVTrndm0.def");
    let pile = numbers(&classes[resource]);
    assert_eq!(pile[0], 79);
    let names = [
        "avtwood0.def",
        "avtmerc0.def",
        "avtore0.def",
        "avtsulf0.def",
        "avtcrys0.def",
        "avtgems0.def",
        "avtgold0.def",
    ];
    assert_eq!(
        defs[resource].as_str(),
        Some(names[usize::try_from(pile[1]).unwrap()])
    );
    // The random monster the last template of its creature; the random artifact the one the game
    // drew (E24 L5), by its number; the others their templates.
    let monster = object(&g, "AVWmrnd0.def");
    let creature = numbers(&classes[monster]);
    assert_eq!(creature[0], 54);
    assert_eq!(
        defs[monster].as_str().unwrap(),
        format!("M{:03}.def", creature[1])
    );
    let artifact = object(&g, "AVArand.def");
    let at = g.art.objects[artifact].anchor;
    let drawn = (g.observation.adventure.objects.iter())
        .find(|o| (o.anchor.x, o.anchor.y) == (u16::from(at.x), u16::from(at.y)))
        .and_then(|o| o.artifact)
        .unwrap();
    assert_eq!(
        defs[artifact].as_str().unwrap(),
        format!("ava{drawn:04}.def")
    );
    assert_eq!(numbers(&classes[artifact]), [5, i64::from(drawn)]);
    // The owners by colour; every object here in sight.
    assert_eq!(owners[object(&g, "AVMsawg0.def")], Value::Integer(0));
    assert_eq!(owners[object(&g, "AVTwood0.def")], Value::Integer(-1));
    for def in [
        "AVTrndm0.def",
        "AVArand.def",
        "AVMsawg0.def",
        "AVTwood0.def",
    ] {
        assert!(start.seen[object(&g, def)], "{def}");
    }
    // Red's hero and Blue's in sight, facing right on land; Purple's out of sight.
    let heroes: Vec<Vec<i64>> = t["heroes"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(
        heroes,
        [
            vec![10, 10, 0, 2, 2, 0, -1, -1],
            vec![12, 10, 0, 9, 2, 1, -1, -1]
        ]
    );
    let boats: Vec<Vec<i64>> = t["boats"].as_array().unwrap().iter().map(numbers).collect();
    assert_eq!(boats.len(), 1);
    assert_eq!(boats[0][..4], [8, 12, 0, 1]);
    let rows = t["explored"].as_array().unwrap();
    assert_eq!(rows.len(), 36);
    assert_eq!(rows[10].as_str().unwrap().as_bytes()[10], b'1');
    assert_eq!(rows[34].as_str().unwrap().as_bytes()[34], b'0');
    // The same start shows no difference.
    assert!(engine::differences(&start, t).is_empty());
}

#[test]
fn a_later_start_draws_no_object_taken_off_the_map() {
    // E24 M5 T4c, T4's game: the hot seat's view set up again from a later snapshot showed a pile
    // taken the day before standing again. An object of the import's that the view does not show
    // where the viewer explored a tile it covers is gone; under the fog it stands as the file has
    // it. A new game's start has none (no `gone`).
    let g = game();
    assert!(
        !start(&g, &g.observation)
            .unwrap()
            .table
            .contains_key("gone")
    );
    let wood = object(&g, "AVTwood0.def");
    let at = g.art.objects[wood].anchor;
    let without = |observation: &GameObservation| {
        let mut o = observation.clone();
        o.adventure.objects.retain(|v| {
            (v.anchor.x, v.anchor.y, v.anchor.level) != (u16::from(at.x), u16::from(at.y), at.z)
        });
        assert_eq!(
            o.adventure.objects.len() + 1,
            observation.adventure.objects.len()
        );
        o
    };
    let taken = without(&g.observation);
    let t = start(&g, &taken).unwrap().table;
    assert_eq!(
        t["gone"],
        Value::Array(vec![Value::Integer(i64::try_from(wood).unwrap())])
    );
    // The same with its tile unexplored: standing, nothing gone.
    let mut fogged = taken.clone();
    let a = &mut fogged.adventure;
    let row = usize::from(at.z) * usize::from(a.width) + usize::from(at.y);
    let word = row * usize::from(a.stride) + usize::from(at.x) / 64;
    a.explored[word].0 &= !(1 << (at.x % 64));
    assert!(!start(&g, &fogged).unwrap().table.contains_key("gone"));
}

#[test]
fn a_hero_in_a_boat_and_an_odd_pile() {
    let g = game();
    let mut observation = g.observation.clone();
    observation.adventure.heroes[0].boat = Some(2);
    // A random resource the view shows as no pile keeps its random template.
    let resource = object(&g, "AVTrndm0.def");
    let artifact_type = observation
        .adventure
        .objects
        .iter()
        .find(|o| (o.anchor.x, o.anchor.y) == (8, 9))
        .unwrap()
        .object_type;
    let shown = observation
        .adventure
        .objects
        .iter_mut()
        .find(|o| (o.anchor.x, o.anchor.y) == (14, 10))
        .unwrap();
    shown.object_type = artifact_type;
    let start = start(&g, &observation).unwrap();
    let row = numbers(&start.table["heroes"].as_array().unwrap()[0]);
    assert_eq!(row[6..], [2, 0]);
    let defs = start.table["defs"].as_array().unwrap();
    assert_eq!(defs[resource].as_str(), Some("AVTrndm0.def"));
}

#[test]
fn a_random_dwelling_moved_right() {
    let g = game();
    let dwelling = object(&g, "avrcgen0.def");
    let at = |o: &Object| (o.anchor.x, o.anchor.y) == (8, 15);
    let start_at = |shift: u16| {
        let mut observation = g.observation.clone();
        let shown = observation
            .adventure
            .objects
            .iter_mut()
            .find(|o| at(o))
            .unwrap();
        shown.anchor.x += shift;
        start(&g, &observation).unwrap()
    };
    for shift in [0, 1] {
        let start = start_at(shift);
        assert!(start.seen[dwelling]);
        let defs = start.table["defs"].as_array().unwrap();
        assert_eq!(defs[dwelling].as_str(), Some("avrcgen0.def"));
    }
}

/// The class and subclass `game()`'s random dwelling became, by the type its view tells.
fn became_dwelling(observation: &GameObservation) -> (u32, u32) {
    let shown = observation
        .adventure
        .objects
        .iter()
        .find(|o| (o.anchor.x, o.anchor.y) == (8, 15))
        .unwrap();
    let id = ObjectTypeId::from_raw(shown.object_type);
    let key = &rules().adventure().object_type(id).unwrap().key;
    engine::dwelling_class(key.as_str()).unwrap()
}

/// [`templates`] with the game's last template of `class` and `subclass`, `DW.def`, and one before
/// it of another picture.
fn with_dwelling((class, subclass): (u32, u32)) -> Vec<ObjectTemplate> {
    let mut templates = templates();
    for def in ["DWold.def", "DW.def"] {
        let line = format!(
            "{def} 0{} 1{} 111111111 011111111 {class} {subclass} 0 0",
            "1".repeat(47),
            "0".repeat(47)
        );
        templates.push(ObjectTemplate::from_objects_txt(&line).unwrap());
    }
    templates
}

#[test]
fn every_dwelling_type_s_class_is_the_import_s() {
    // E24 M6 T8 (R1-1, design-m6 §6.53): the view's table of the dwellings' classes against the
    // import: each placed dwelling of class 17 and 20 imported, its type's key the class's again.
    let kinds: Vec<(u32, u32)> = (0..80).map(|s| (17, s)).chain([(20, 0), (20, 1)]).collect();
    let at = |i: usize| (3 + i % 11 * 3, 3 + i / 11 * 3);
    let mut text = String::from(
        "size = 36\nterrain = \"grass\"\nheroes = [{ at = [1, 34] }, { at = [34, 34], owner = 1 }]\nview = [0, 0, 0]\n",
    );
    let mut templates = templates();
    for (i, (class, subclass)) in kinds.iter().enumerate() {
        let line = format!(
            "D{class}n{subclass}.def 0{} 1{} 111111111 011111111 {class} {subclass} 0 0",
            "1".repeat(47),
            "0".repeat(47)
        );
        templates.push(ObjectTemplate::from_objects_txt(&line).unwrap());
        let (x, y) = at(i);
        text.push_str(&format!(
            "[[objects]]\ndef = \"D{class}n{subclass}.def\"\nat = [{x}, {y}]\n"
        ));
    }
    let (map, extras) = Situation::parse(&text)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let mut checked = 0;
    for o in &setup.map.objects {
        let here = (usize::from(o.anchor.x), usize::from(o.anchor.y));
        let Some(i) = (0..kinds.len()).find(|&i| at(i) == here) else {
            continue;
        };
        let t = rules()
            .adventure()
            .object_type(o.object_type.unwrap())
            .unwrap();
        assert_eq!(engine::dwelling_class(t.key.as_str()), Some(kinds[i]));
        checked += 1;
    }
    assert_eq!(checked, kinds.len());
    assert_eq!(engine::dwelling_class("base:refugee_camp"), None);
}

#[test]
fn a_random_dwelling_is_drawn_and_named_as_what_it_became() {
    // E24 M6 T8 (R1-1, design-m6 §6.53): the view tells the dwelling's drawn type (E08 T94a), so
    // the start gives the game's last template of its class and subclass, as `random_dwellings_
    // resolve` 0x502B60 does, and the mouse-over, the visit and the names read a placed one's.
    let g = game();
    let (class, subclass) = became_dwelling(&g.observation);
    let templates = with_dwelling((class, subclass));
    let start = start_with(&g, &g.observation, &templates).unwrap();
    let dwelling = object(&g, "avrcgen0.def");
    assert_eq!(
        start.table["defs"].as_array().unwrap()[dwelling].as_str(),
        Some("DW.def")
    );
    assert_eq!(
        numbers(&start.table["classes"].as_array().unwrap()[dwelling]),
        [i64::from(class), i64::from(subclass)]
    );
}

#[test]
fn what_differs_from_a_capture() {
    let g = game();
    let ours = start(&g, &g.observation).unwrap();
    let sawmill = object(&g, "AVMsawg0.def");
    let wood = object(&g, "AVTwood0.def");
    let mut theirs = ours.table.clone();
    // A DEF's case and a hero out of sight change nothing.
    let lower = Value::String("avmsawg0.def".to_owned());
    theirs["defs"].as_array_mut().unwrap()[sawmill] = lower;
    let far = Value::Array([30, 30, 0, 0, 2, 2, -1, -1].map(Value::Integer).to_vec());
    let heroes = theirs["heroes"].as_array_mut().unwrap();
    heroes.push(far);
    // Neither does a row that is not one, or one off the map.
    heroes.push(Value::String("x".to_owned()));
    heroes.push(Value::Array([99, 0, 0].map(Value::Integer).to_vec()));
    assert!(engine::differences(&ours, &theirs).is_empty());
    theirs["viewer"] = Value::Integer(1);
    theirs["defs"].as_array_mut().unwrap()[wood] = Value::String("AVTgold0.def".to_owned());
    theirs["owners"].as_array_mut().unwrap()[sawmill] = Value::Integer(3);
    theirs["heroes"].as_array_mut().unwrap().remove(0);
    theirs.remove("boats");
    let row = &mut theirs["explored"].as_array_mut().unwrap()[0];
    *row = Value::String("1".repeat(36));
    assert_eq!(
        engine::differences(&ours, &theirs),
        [
            "`viewer` differs".to_owned(),
            "`explored` differs".to_owned(),
            format!("object {wood}: `defs` differ"),
            format!("object {sawmill}: `owners` differ"),
            "`heroes` on explored tiles differ".to_owned(),
            "`boats` on explored tiles differ".to_owned(),
            // The chosen hero's row is another hero's once the first is gone (E24 M4 T3b1).
            "`chosen.heroes` 0: its tile or path differs".to_owned(),
        ]
    );
    // A capture without the objects' keys differs for every object in sight.
    theirs.remove("defs");
    let found = engine::differences(&ours, &theirs);
    let seen = ours.seen.iter().filter(|s| **s).count();
    assert_eq!(
        found
            .iter()
            .filter(|f| f.ends_with("`defs` differ"))
            .count(),
        seen
    );
}

#[test]
fn records_it_refuses() {
    let g = game();
    let good = text(&g.header, &[snapshot(&g.observation)]);
    let refused = |text: &str, bytes: &[u8]| engine::load(text, bytes, rules()).unwrap_err();
    assert_eq!(engine::parse(" \n"), Err(Refused::Empty));
    assert_eq!(refused("", &g.bytes), Refused::Empty);
    assert!(matches!(
        engine::parse("nonsense"),
        Err(Refused::Line(1, _))
    ));
    let mut header = g.header.clone();
    header.format += 1;
    let format = RECORD_FORMAT_VERSION + 1;
    assert_eq!(
        engine::parse(&text(&header, &[])),
        Err(Refused::Format(format))
    );
    let mut header = g.header.clone();
    header.manifest.protocol += 1;
    assert!(matches!(
        engine::parse(&text(&header, &[])),
        Err(Refused::Protocol(_))
    ));
    let bad = format!("{good}\nnonsense");
    assert!(matches!(engine::parse(&bad), Err(Refused::Line(4, _))));
    // The map is not the file; the rules not the viewer's.
    assert!(matches!(refused(&good, b"another file"), Refused::Map(..)));
    let mut header = g.header.clone();
    header.manifest.engine = "another".to_owned();
    assert_eq!(refused(&text(&header, &[]), &g.bytes), Refused::Rules);
    // A file that is no map; a map the import refuses (MCL-Q21 (b)).
    let junk = b"not a map".as_slice();
    assert!(matches!(
        refused(&text(&header_on(junk), &[]), junk),
        Refused::Read(_)
    ));
    // An owned mine entered from water (`Unsupported::OwnedOnWater`).
    let wet = MAP.replace(
        "tiles = [",
        "tiles = [{ at = [20, 20], terrain = \"water\", picture = 21 }, ",
    ) + "\n[[objects]]\ndef = \"AVMsawg0.def\"\nat = [21, 20]\nowner = 0\n";
    let odd = map_file(&wet);
    assert!(matches!(
        refused(&text(&header_on(&odd), &[]), &odd),
        Refused::Import(_)
    ));
    // No snapshot first.
    let turn = ServerMessage::GameTurn {
        n: 1,
        legal: Vec::new(),
        castable: Vec::new(),
    };
    let loaded = engine::load(&text(&g.header, &[turn]), &g.bytes, rules()).unwrap();
    assert_eq!(
        engine::start(
            &loaded,
            Art::File(&g.art),
            &[],
            &town_art(),
            records(),
            rules()
        ),
        Err(Refused::NoStart)
    );
    // A record its bound cut, beginning at a later snapshot (E24 M4 T6, R4-4): not a new game's
    // start; its walks are not played either.
    let mut cut = g.header.clone();
    cut.first = 40;
    let loaded = engine::load(&text(&cut, &[snapshot(&g.observation)]), &g.bytes, rules()).unwrap();
    assert_eq!(
        engine::start(
            &loaded,
            Art::File(&g.art),
            &[],
            &town_art(),
            records(),
            rules()
        ),
        Err(Refused::Cut(40))
    );
    assert_eq!(
        engine::played(&loaded, Art::File(&g.art), rules(), &templates()).map(|_| ()),
        Err(Refused::Cut(40))
    );
    // Another map's art; an object, a hero or a player the map or the view does not hold.
    let loaded = engine::load(&good, &g.bytes, rules()).unwrap();
    let other = MapArt::from_raw(&h3_map::read(&g.bytes, &Limits::default()).unwrap())
        .map(|mut art| {
            let first = art.objects[3];
            art.objects.push(first);
            art
        })
        .unwrap();
    assert_eq!(
        engine::start(
            &loaded,
            Art::File(&other),
            &[],
            &town_art(),
            records(),
            rules()
        ),
        Err(Refused::Setup)
    );
    // An art with a hero more before the objects: the static ones as many, their indices past the
    // file's objects (E24 M4 T6, R4-11).
    let shifted = MapArt::from_raw(&h3_map::read(&g.bytes, &Limits::default()).unwrap())
        .map(|mut art| {
            let hero = (0..art.objects.len())
                .find(|&i| art.templates[art.objects[i].template].class == 34)
                .unwrap();
            let copy = art.objects[hero];
            art.objects.insert(0, copy);
            art
        })
        .unwrap();
    assert_eq!(
        engine::start(
            &loaded,
            Art::File(&shifted),
            &[],
            &town_art(),
            records(),
            rules()
        ),
        Err(Refused::Setup)
    );
    // As many objects, a static one a hero in the art: the static ones fewer than the import's.
    let swapped = MapArt::from_raw(&h3_map::read(&g.bytes, &Limits::default()).unwrap())
        .map(|mut art| {
            let class = |art: &MapArt, i: usize| art.templates[art.objects[i].template].class;
            let hero = (0..art.objects.len())
                .find(|&i| class(&art, i) == 34)
                .unwrap();
            let other = (0..art.objects.len())
                .find(|&i| ![34, 70, 214, 8].contains(&class(&art, i)))
                .unwrap();
            art.objects[other] = art.objects[hero];
            art
        })
        .unwrap();
    assert_eq!(
        engine::start(
            &loaded,
            Art::File(&swapped),
            &[],
            &town_art(),
            records(),
            rules()
        ),
        Err(Refused::Setup)
    );
    let changed = |change: &dyn Fn(&mut GameObservation)| {
        let mut observation = g.observation.clone();
        change(&mut observation);
        start(&g, &observation).unwrap_err()
    };
    // The random artifact moved: no object of the file there.
    let moved = changed(&|o| o.adventure.objects[0].anchor.x += 1);
    assert!(matches!(moved, Refused::Object(..)));
    assert_eq!(changed(&|o| o.heroes.clear()), Refused::Hero(0));
    assert_eq!(
        changed(&|o| o.adventure.objects[0].owner = Some(9)),
        Refused::Player(9)
    );
    assert_eq!(
        changed(&|o| o.adventure.heroes[0].owner = 9),
        Refused::Player(9)
    );
    assert_eq!(changed(&|o| o.adventure.viewer = 9), Refused::Player(9));
}

#[test]
fn each_refusal_says_why() {
    let identity = MapIdentity {
        content_hash: WireU64(1),
        import_version: 2,
    };
    let all = [
        Refused::Empty,
        Refused::Line(3, "bad".to_owned()),
        Refused::Format(9),
        Refused::Protocol(9),
        Refused::Map(identity, identity),
        Refused::Rules,
        Refused::Read("short".to_owned()),
        Refused::Import("odd".to_owned()),
        Refused::NoStart,
        Refused::Setup,
        Refused::Object(4, [1, 2, 0]),
        Refused::Hero(5),
        Refused::Player(9),
        Refused::Cut(40),
    ];
    let texts: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert!(texts.iter().all(|t| !t.is_empty()));
    assert_eq!(texts[1], "line 3: bad");
    assert!(texts[4].contains("0x0000000000000001"));
    assert!(texts[10].contains("(1, 2, 0)"));
    assert!(texts[13].contains("message 40, not at the game's start"));
}

/// The panels' map (E24 M4 T3b1): Red's two heroes out of their types' order (Astral named by
/// the map, its army and Rion's given), Red's town named by the map, Blue's hero far off.
const PANELS: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [12, 12], class = 5, name = "Quillon", map_army = [[28, 20]] },
    { at = [8, 10], class = 1, map_army = [[0, 15], [139, 5]] },
    { at = [33, 33], owner = 1, class = 6 },
]
towns = [{ at = [16, 8], faction = 0, owner = 0, buildings = "fort", name = "Brightmoor" }]
view = [0, 0, 0]
"#;

/// A game on `PANELS`' map, with the map's teams when given.
fn panels_game(teams: Option<[u8; 8]>) -> Game {
    let (mut map, extras) = Situation::parse(PANELS)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    map.teams = teams.map(|of_player| h3_map::model::Teams {
        count: of_player.iter().max().unwrap() + 1,
        of_player,
    });
    game_on(writer::gzip(&writer::write_with(&map, &extras).unwrap()))
}

fn table(value: &Value) -> &toml::Table {
    value.as_table().unwrap()
}

#[test]
fn the_panels_of_a_start() {
    let g = panels_game(None);
    let start = start(&g, &g.observation).unwrap();
    let t = &start.table;
    let o = &g.observation;
    let own = |id: u16| {
        let hero = o.adventure.heroes.iter().find(|h| h.id == id).unwrap();
        hero.own.clone().unwrap()
    };
    let info = |id: u16| o.heroes.iter().find(|h| h.id == id).unwrap().clone();
    // The map's heroes: Astral (40) first in the file, Rion (8) second; the list by type.
    let ids: Vec<u16> = o.adventure.heroes.iter().map(|h| h.id).collect();
    let (astral, rion) = (ids[0], ids[1]);
    assert_eq!((info(rion).hero_type, info(astral).hero_type), (8, 40));
    let mana = |id: u16| i64::from(info(id).details.unwrap().mana);
    let points = |id: u16| i64::from(own(id).movement);
    let kingdom = table(&t["kingdom"]);
    let rows: Vec<Vec<i64>> = kingdom["heroes"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(
        rows,
        [
            vec![0, 1, 8, points(rion), mana(rion)],
            vec![0, 1, 40, points(astral), mana(astral)],
        ]
    );
    let towns: Vec<Vec<i64>> = kingdom["towns"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(towns, [vec![0, 1, 0]]);
    assert_eq!(numbers(&kingdom["selected"]), [1, 0]);
    assert_eq!(numbers(&kingdom["tops"]), [0, 0]);
    assert_eq!(kingdom["quests"], Value::Integer(0));
    let treasury: Vec<i64> = o.treasury.iter().map(|&a| i64::from(a)).collect();
    assert_eq!(numbers(&kingdom["resources"]), treasury);
    assert_eq!(numbers(&kingdom["date"]), [1, 1, 1]);
    // Rion's status window: its type, no name of the view's looks, its skills, morale and luck
    // the engine's facts' (E24 M6 T3a, MCL-Q65), its army by slot (the map's Peasants, AB's 139,
    // by their number: the import's handle 140, E24 M5 T4c).
    let status = table(&t["status"]);
    assert_eq!(status["kind"], Value::Integer(3));
    assert_eq!(status["hero"], Value::Integer(8));
    assert_eq!(status["own_name"], Value::Integer(0));
    let facts = info(rion).facts.unwrap();
    assert_eq!(numbers(&status["skills"]), facts.primary.map(i64::from));
    assert_eq!(
        (&status["morale"], &status["luck"]),
        (
            &Value::Integer(i64::from(facts.morale.clamp(-3, 3))),
            &Value::Integer(i64::from(facts.luck.clamp(-3, 3)))
        )
    );
    let army: Vec<Vec<i64>> = status["army"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(army[..3], [vec![0, 15], vec![139, 5], vec![-1, 0]]);
    // The kingdom's window: one village, Red against Blue (no teams).
    let realm = table(&t["realm"]);
    assert_eq!(numbers(&realm["halls"]), [1, 0, 0, 0]);
    assert_eq!(numbers(&realm["allies"]), [0]);
    assert_eq!(numbers(&realm["enemies"]), [1]);
    // Each one chosen: the heroes by their places among the view's, Astral named by the map;
    // the town at its entrance, named by the map, its Fort and Village Hall, its 500 gold.
    let chosen = table(&t["chosen"]);
    let heroes = chosen["heroes"].as_array().unwrap();
    assert_eq!(heroes[0]["hero"], Value::Integer(1));
    assert_eq!(heroes[1]["hero"], Value::Integer(0));
    assert_eq!(heroes[1]["status"]["own_name"], Value::Integer(1));
    assert_eq!(heroes[0]["path"], Value::Array(Vec::new()));
    let town = &chosen["towns"].as_array().unwrap()[0];
    assert_eq!(numbers(&town["at"]), [14, 8, 0]);
    let status = table(&town["status"]);
    assert_eq!(status["name"], Value::String("Brightmoor".into()));
    assert_eq!(numbers(&status["buildings"]), [7, 10]);
    assert_eq!(status["garrison"], Value::Integer(0));
    assert_eq!(numbers(&status["silo"]), Vec::<i64>::new());
    assert_eq!(status["income"], Value::Integer(500));
    assert!(engine::differences(&start, t).is_empty());
}

#[test]
fn a_town_s_window_selected_or_nothing_selected() {
    let g = panels_game(Some([0, 0, 1, 1, 1, 1, 1, 1]));
    let mut o = g.observation.clone();
    // Red's heroes gone: the town selected, its window (a nameless Citadel with a silo of wood
    // and ore, a garrison hero's army; no hall known).
    let red = o.adventure.viewer;
    o.adventure.heroes.retain(|h| h.owner != red);
    let town = &mut o.towns[0];
    // E09 T88: a town the engine left without a name (no list of names).
    town.name = String::new();
    town.listed = None;
    town.fort = 2;
    let facts = town.owner_facts.as_mut().unwrap();
    facts.garrison_hero = true;
    facts.income = [(0, 1), (2, 1), (5, 0), (6, 1250)]
        .map(|(resource, amount)| Amount { resource, amount })
        .to_vec();
    // A war machine by its number (the Ballista, 146: handle 119; E24 M5 T4c).
    town.garrison.army = Some(vec![h3_protocol::wire::game::ArmyStack {
        slot: 2,
        creature: handle("base:ballista"),
        count: 3,
    }]);
    let selected = start(&g, &o).unwrap();
    let t = &selected.table;
    assert_eq!(numbers(&t["kingdom"]["selected"]), [2, 0]);
    let status = table(&t["status"]);
    assert_eq!(status["kind"], Value::Integer(4));
    assert_eq!(status["name"], Value::Integer(0));
    assert_eq!(numbers(&status["buildings"]), [8, 10]);
    assert_eq!(status["garrison"], Value::Integer(1));
    assert_eq!(numbers(&status["army"].as_array().unwrap()[2]), [146, 3]);
    assert_eq!(numbers(&status["silo"]), [0, 2]);
    assert_eq!(status["income"], Value::Integer(1250));
    // Blue on Red's team: an ally.
    assert_eq!(numbers(&t["realm"]["allies"]), [0, 1]);
    // A town the file holds none of at its anchor: its anchor for its entrance; no facts known.
    let town = &mut o.towns[0];
    town.anchor.x = 3;
    town.owner_facts = None;
    town.fort = 0;
    let start_moved = start(&g, &o).unwrap();
    let chosen = &start_moved.table["chosen"]["towns"].as_array().unwrap()[0];
    assert_eq!(numbers(&chosen["at"]), [3, 8, 0]);
    let status = table(&chosen["status"]);
    assert_eq!(numbers(&status["buildings"]), Vec::<i64>::new());
    assert_eq!(numbers(&start_moved.table["realm"]["halls"]), [0; 4]);
    // No town either: nothing selected, no window.
    o.towns.clear();
    let none = start(&g, &o).unwrap();
    assert_eq!(numbers(&none.table["kingdom"]["selected"]), [0, 0]);
    assert!(!none.table.contains_key("status"));
}

#[test]
fn a_hero_off_its_file_tile_shows_its_type_s_portrait() {
    let g = panels_game(None);
    let mut o = g.observation.clone();
    o.adventure.heroes[1].pos.x = 20;
    // Points left below the cheapest step from its tile: the engine's word, not the points'
    // (ADV-MOV-018, E24 M6 T9).
    let own = o.adventure.heroes[1].own.as_mut().unwrap();
    (own.movement, own.can_move) = (66, false);
    let start = start(&g, &o).unwrap();
    let row = numbers(&start.table["kingdom"]["heroes"].as_array().unwrap()[0]);
    // Rion (type 8) unmoved by the map's portrait (none given), not able to move.
    assert_eq!(row[..4], [0, 0, 8, 66]);
}

#[test]
fn the_view_s_looks_name_and_portray_the_heroes() {
    // E24 M6 T3a (MCL-Q61, GAM-HER-006): a hero's own name and portrait the view's looks', not
    // the map file's: Astral (40) named by its body; Rion (8) given a disposed hero's name and
    // portrait by its type (the first entry of a type counts; a type past a byte, or a look with
    // no name, names none).
    let g = panels_game(None);
    let o = &g.observation;
    let ids: Vec<u16> = o.adventure.heroes.iter().map(|h| h.id).collect();
    let astral = ids[0];
    let quillon = || (40, "Quillon".to_string());
    assert_eq!(engine::hero_names(o), BTreeMap::from([quillon()]));
    let look = |name: Option<&str>, portrait| HeroLook {
        name: name.map(String::from),
        portrait,
    };
    let mut o = o.clone();
    for (hero_type, name, portrait) in [
        (8, Some("Sir Rion"), Some(77)),
        (8, Some("Not him"), None),
        (300, Some("Nobody"), None),
        (9, None, Some(3)),
    ] {
        o.hero_looks.types.push(TypeLook {
            hero_type,
            look: look(name, portrait),
        });
    }
    assert_eq!(
        engine::hero_names(&o),
        BTreeMap::from([(8, "Sir Rion".to_string()), quillon()])
    );
    let start_looked = start(&g, &o).unwrap();
    let t = &start_looked.table;
    let portraits: Vec<i64> = t["kingdom"]["heroes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| numbers(r)[2])
        .collect();
    assert_eq!(portraits, [77, 40]);
    assert_eq!(t["status"]["own_name"], Value::Integer(1));
    let chosen = t["chosen"]["heroes"].as_array().unwrap();
    let named = |c: &Value| c["status"]["own_name"].clone();
    assert_eq!(
        (named(&chosen[0]), named(&chosen[1])),
        (Value::Integer(1), Value::Integer(1))
    );
    let flags = |t: &toml::Table, key: &str| -> Vec<i64> {
        t["hover"][key]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| *numbers(r).last().unwrap())
            .collect()
    };
    assert_eq!(flags(t, "hero_list"), [1, 1]);
    assert_eq!(flags(t, "hero_ids"), [1, 1]);
    // Looks naming none: the map file's name counts no more (in play the view is the source);
    // Astral's own portrait by its id, over its type's.
    o.hero_looks = HeroLooks::default();
    o.hero_looks.heroes.push(OwnLook {
        hero: astral,
        look: look(None, Some(12)),
    });
    assert!(engine::hero_names(&o).is_empty());
    let plain = start(&g, &o).unwrap();
    let t = &plain.table;
    let chosen = t["chosen"]["heroes"].as_array().unwrap();
    assert_eq!(named(&chosen[1]), Value::Integer(0));
    assert_eq!(flags(t, "hero_list"), [0, 0]);
    assert_eq!(
        numbers(&t["kingdom"]["heroes"].as_array().unwrap()[1])[2],
        12
    );
}

#[test]
fn the_status_window_shows_the_engine_s_facts() {
    // E24 M6 T3a (MCL-Q65, MCL-Q36): a hero's primary skills with its artifacts', its morale and
    // luck as the engine's facts give them, held to -3..3 as drawn (a skill past a byte held at
    // 127); a hero the view holds no facts of (none told: one whose details break the hero
    // model) its base skills, morale and luck 0.
    let g = panels_game(None);
    let mut o = g.observation.clone();
    let rion = o.adventure.heroes[1].id;
    let k = o.heroes.iter().position(|h| h.id == rion).unwrap();
    let facts = o.heroes[k].facts.as_mut().unwrap();
    facts.primary = [5, 6, 7, 200];
    (facts.morale, facts.luck) = (5, -4);
    let shown = start(&g, &o).unwrap();
    let status = table(&shown.table["status"]);
    assert_eq!(numbers(&status["skills"]), [5, 6, 7, 127]);
    assert_eq!(
        (&status["morale"], &status["luck"]),
        (&Value::Integer(3), &Value::Integer(-3))
    );
    let base = o.heroes[k].details.as_ref().unwrap().primary.map(i64::from);
    o.heroes[k].facts = None;
    let unknown = start(&g, &o).unwrap();
    let status = table(&unknown.table["status"]);
    assert_eq!(numbers(&status["skills"]), base);
    assert_eq!(
        (&status["morale"], &status["luck"]),
        (&Value::Integer(0), &Value::Integer(0))
    );
}

/// Red's town with a garrison the situation gives (E24 M5 T6c, design §5.34: a siege's
/// defenders), selected.
const GARRISONED: &str = r#"
size = 36
terrain = "grass"
heroes = [{ at = [12, 12], class = 5 }, { at = [33, 33], owner = 1, class = 6 }]
towns = [{ at = [16, 8], faction = 0, owner = 0, buildings = "fort", garrison = [[139, 5], [-1, 0], [0, 50]] }]
select = { town = [16, 8] }
view = [0, 0, 0]
"#;

/// A situation's town garrison in the engine's game (E24 M5 T6c, design §5.34): the writer puts
/// it in the map (the original's numbers, as the harness writes them into the original's
/// memory), the import gives its creatures their handles (AB's Peasants, 139: not the handle
/// 139) by slot, and the town's status window shows them by the original's numbers again.
#[test]
fn a_situation_s_town_garrison_in_the_engine_s_game() {
    let g = game_on(map_file(GARRISONED));
    let stacks: Vec<(u8, u16, u32)> = g.observation.towns[0]
        .garrison
        .army
        .as_ref()
        .unwrap()
        .iter()
        .map(|s| (s.slot, s.creature, s.count))
        .collect();
    assert_eq!(
        stacks,
        [
            (0, handle("ab:peasant"), 5),
            (2, handle("base:pikeman"), 50)
        ]
    );
    assert_ne!(handle("ab:peasant"), 139);
    let start = start(&g, &g.observation).unwrap();
    let town = &start.table["chosen"]["towns"].as_array().unwrap()[0];
    let army: Vec<Vec<i64>> = town["status"]["army"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(
        army[..4],
        [vec![139, 5], vec![-1, 0], vec![0, 50], vec![-1, 0]]
    );
}

#[test]
fn what_differs_in_the_panels() {
    let g = panels_game(None);
    let ours = start(&g, &g.observation).unwrap();
    let mut theirs = ours.table.clone();
    // A town's buildings compare by the hall and fort its window draws.
    let town = &mut theirs["chosen"]["towns"].as_array_mut().unwrap()[0]["status"];
    town["buildings"] = Value::Array([5, 7, 10, 30].map(Value::Integer).to_vec());
    assert!(engine::differences(&ours, &theirs).is_empty());
    let kingdom = theirs["kingdom"].as_table_mut().unwrap();
    kingdom.insert(
        "date".into(),
        Value::Array([1, 1, 2].map(Value::Integer).to_vec()),
    );
    theirs["status"]["morale"] = Value::Integer(1);
    theirs["status"]["army"] = Value::Integer(0);
    theirs["realm"]["halls"] = Value::Integer(0);
    let chosen = theirs["chosen"].as_table_mut().unwrap();
    chosen["heroes"].as_array_mut().unwrap()[0]["path"] = Value::Array(vec![Value::Integer(0)]);
    chosen["heroes"].as_array_mut().unwrap()[1]["hero"] = Value::Integer(9);
    chosen["towns"].as_array_mut().unwrap()[0]["at"] = Value::Integer(0);
    chosen["towns"].as_array_mut().unwrap()[0]["status"]["buildings"] =
        Value::Array(vec![Value::Integer(11)]);
    assert_eq!(
        engine::differences(&ours, &theirs),
        [
            "`kingdom.date` differs",
            "`status.army` differs",
            "`status.morale` differs",
            "`realm.halls` differs",
            "`chosen.heroes` 0: its tile or path differs",
            "`chosen.heroes` 1: its tile or path differs",
            "`chosen.towns` 0: its tile differs",
            "`chosen.towns 0.buildings` differs",
        ]
    );
    // A list longer on one side, a window that is no table, a kingdom or a window missing.
    let mut theirs = ours.table.clone();
    let chosen = theirs["chosen"].as_table_mut().unwrap();
    chosen["heroes"].as_array_mut().unwrap().pop();
    chosen["towns"]
        .as_array_mut()
        .unwrap()
        .push(Value::Integer(0));
    theirs.insert("realm".into(), Value::Integer(2));
    theirs.remove("kingdom");
    theirs.remove("status");
    assert_eq!(
        engine::differences(&ours, &theirs),
        [
            "`kingdom` differs",
            "`status` differs",
            "`realm` differs",
            "`chosen.heroes` differ in number",
            "`chosen.towns` differ in number",
        ]
    );
    // A chosen hero's row missing: the capture's `heroes` gone, or not a list.
    let mut theirs = ours.table.clone();
    let rows = theirs.remove("heroes").unwrap();
    let mut mine = ours.clone();
    mine.table.insert("heroes".into(), Value::Integer(0));
    let missing = [
        "`heroes` on explored tiles differ",
        "`chosen.heroes` 0: its tile or path differs",
        "`chosen.heroes` 1: its tile or path differs",
    ];
    assert_eq!(engine::differences(&ours, &theirs), missing);
    theirs.insert("heroes".into(), rows);
    assert_eq!(engine::differences(&mine, &theirs), missing);
    // A capture without `[chosen]` compares no choice; nor do two without a kingdom or a window.
    let mut theirs = ours.table.clone();
    theirs.remove("chosen");
    let mut mine = ours.clone();
    for key in ["kingdom", "status"] {
        mine.table.remove(key);
        theirs.remove(key);
    }
    assert!(engine::differences(&mine, &theirs).is_empty());
}

/// E24 M4 T3b2: the map of the mouse-over's facts: Red's hero among objects of every case the
/// facts write (each a one-tile template of its own, `HOVER_LINES`), Red's named Castle, a neutral
/// Rampart, a random monster, Blue's hero far off and a Hill Fort out of sight; since E24 M4 T6
/// (R4-1) an abandoned mine of class 220 and a vertical garrison (219).
const HOVER: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [12, 12], class = 2 },
    { at = [34, 34], owner = 1, class = 6 },
]
towns = [
    { at = [12, 7], faction = 0, owner = 0, buildings = "fort", name = "Brightmoor" },
    { at = [18, 7], faction = 1, buildings = "village" },
]
view = [0, 0, 0]

[[objects]]
def = "hv33.def"
at = [9, 10]

[[objects]]
def = "hv16.def"
at = [10, 10]

[[objects]]
def = "hv88.def"
at = [11, 10]

[[objects]]
def = "hv89.def"
at = [13, 10]

[[objects]]
def = "hv102.def"
at = [14, 10]

[[objects]]
def = "hv102.def"
at = [15, 10]

[[objects]]
def = "hv102.def"
at = [9, 12]

[[objects]]
def = "hv113.def"
at = [10, 12]

[[objects]]
def = "hv113.def"
at = [11, 12]

[[objects]]
def = "hv83.def"
at = [14, 12]
quest = { level = 10 }

[[objects]]
def = "hv10.def"
at = [15, 12]

[[objects]]
def = "hv30.def"
at = [9, 14]

[[objects]]
def = "hv49.def"
at = [10, 14]

[[objects]]
def = "hv22.def"
at = [11, 14]

[[objects]]
def = "hv112.def"
at = [12, 14]

[[objects]]
def = "hv112.def"
at = [13, 14]

[[objects]]
def = "hv35.def"
at = [14, 14]

[[objects]]
def = "hv105.def"
at = [15, 14]

[[objects]]
def = "hv537.def"
at = [9, 16]

[[objects]]
def = "hv53.def"
at = [10, 16]

[[objects]]
def = "hv53.def"
at = [11, 16]
owner = 0

[[objects]]
def = "AVWmrnd0.def"
at = [13, 16]

[[objects]]
def = "hv35.def"
at = [30, 30]

[[objects]]
def = "hv14.def"
at = [14, 16]

[[objects]]
def = "hv92.def"
at = [15, 16]

[[objects]]
def = "hv2207.def"
at = [12, 16]

[[objects]]
def = "hv219.def"
at = [12, 10]
"#;

/// The templates of `HOVER`'s objects: one tile, visited there, by class and subclass; a
/// Rampart's town.
fn hover_templates() -> Vec<ObjectTemplate> {
    let one = |def: &str, class: u32, subclass: u32| {
        format!(
            "{def} 0{} 1{} 111111111 000000001 {class} {subclass} 2 0",
            "1".repeat(47),
            "0".repeat(47)
        )
    };
    let mut lines: Vec<String> = [
        ("hv33.def", 33, 0),
        ("hv16.def", 16, 0),
        ("hv88.def", 88, 0),
        ("hv89.def", 89, 0),
        ("hv102.def", 102, 0),
        ("hv113.def", 113, 0),
        ("hv83.def", 83, 0),
        ("hv10.def", 10, 2),
        ("hv30.def", 30, 0),
        ("hv49.def", 49, 0),
        ("hv22.def", 22, 0),
        ("hv112.def", 112, 0),
        ("hv35.def", 35, 0),
        ("hv105.def", 105, 0),
        ("hv537.def", 53, 7),
        ("hv53.def", 53, 2),
        ("hv14.def", 14, 0),
        ("hv92.def", 92, 0),
        // The classes the game loads as others (E24 M4 T6, R4-1): the abandoned mine 220.7 as
        // 53, the vertical garrison 219 as 33.
        ("hv2207.def", 220, 7),
        ("hv219.def", 219, 0),
    ]
    .iter()
    .map(|&(def, class, subclass)| one(def, class, subclass))
    .collect();
    lines.push(
        LINES[0]
            .replace("AVCcasx0.def", "AVCramx0.def")
            .replace(" 98 0 ", " 98 1 "),
    );
    let mut all: Vec<ObjectTemplate> = lines
        .iter()
        .map(|line| ObjectTemplate::from_objects_txt(line).unwrap())
        .collect();
    all.extend(templates());
    all
}

/// A game on `HOVER`'s map.
fn hover_game() -> Game {
    let (map, extras) = Situation::parse(HOVER)
        .unwrap()
        .build(&BTreeMap::new(), &hover_templates())
        .unwrap();
    game_on(writer::gzip(&writer::write_with(&map, &extras).unwrap()))
}

/// The index of the map's object at `at` whose template is `def`.
fn object_at(g: &Game, def: &str, at: [u8; 2]) -> usize {
    (0..g.art.objects.len())
        .find(|&i| {
            let o = &g.art.objects[i];
            g.art.templates[o.template].def == def && [o.anchor.x, o.anchor.y] == at
        })
        .unwrap()
}

/// The view's object of the map's object `index` (its type and anchor).
fn view_of<'a>(g: &Game, o: &'a mut GameObservation, index: usize) -> &'a mut Object {
    let a = g.art.objects[index].anchor;
    o.adventure
        .objects
        .iter_mut()
        .find(|v| (v.anchor.x, v.anchor.y, v.anchor.level) == (u16::from(a.x), u16::from(a.y), a.z))
        .unwrap()
}

/// MCL-Q41 (a), `MCL-STUB-15` (E24 L12): with the decision its session told, a record's chest shows both
/// amounts and a School left what it offered; a guards' question declined shows as play's, its answer
/// nothing, and a record without the decision nothing.
fn a_record_s_decision_tells_what_was_not_taken(bare: &engine::Visit) {
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_protocol::wire::game::{
        Answer, ChestChoice, Choice, ChoiceKind, Consent, Decision, Offer, OfferKind, Pos,
        PrimarySkill, SchoolChoice,
    };
    let anchor = Pos {
        x: 1,
        y: 1,
        level: 0,
    };
    let told = |class, decision: Option<Decision>, answer| {
        let mut visit = bare.clone();
        visit.decision = decision;
        visit.answers.push((answer, Vec::new()));
        match visits::told(&visit, class, "Rion") {
            Some(Told::Ask {
                ask,
                answered,
                flag: None,
            }) => Some((ask, answered)),
            None => None,
            other => panic!("{other:?}"),
        }
    };
    let choice = |kind| {
        Some(Decision::Choice {
            choice: Choice {
                hero: 0,
                object_type: 1,
                anchor,
                kind,
            },
        })
    };
    let gold = |amount| Amount {
        resource: 6,
        amount,
    };
    let chest = choice(ChoiceKind::Chest {
        gold: gold(1500),
        experience: 1000,
    });
    let both = Ask::Chest {
        gold: 1500,
        experience: 1000,
    };
    for (choice, answered) in [
        (ChestChoice::Gold, Answered::Yes),
        (ChestChoice::Experience, Answered::Second),
    ] {
        let answer = Answer::Chest { choice };
        assert_eq!(
            told([101, 0], chest.clone(), answer),
            Some((both.clone(), answered))
        );
    }
    let school = choice(ChoiceKind::Primary {
        skills: [PrimarySkill::Power, PrimarySkill::Knowledge],
        amount: 1,
        price: vec![gold(1000)],
        leave: true,
    });
    let left = Answer::School {
        choice: SchoolChoice::Leave,
    };
    let offered = Ask::School {
        gain: 1,
        price: [6, 1000],
        war: false,
    };
    assert_eq!(told([47, 0], school, left), Some((offered, Answered::No)));
    assert_eq!(told([47, 0], None, left), None);

    let offer = |kind| {
        Some(Decision::Offer {
            offer: Offer {
                hero: 0,
                object_type: 1,
                anchor,
                kind,
            },
        })
    };
    let fight = |text: Option<&str>| {
        offer(OfferKind::Fight {
            text: text.map(String::from),
            guards: None,
        })
    };
    let no = Answer::Offer {
        consent: Consent::Decline,
    };
    let guarded = offer(OfferKind::Guarded {
        creature: 3,
        count_word: 2,
    });
    let cases = [
        ([53, 2], fight(None), Ask::Mine),
        ([25, 0], fight(None), Ask::Utopia),
        (
            [79, 6],
            fight(Some("Turn back")),
            Ask::Text("Turn back".into()),
        ),
        ([84, 0], offer(OfferKind::Search {}), Ask::Search(84)),
    ];
    for (class, decision, ask) in cases {
        assert_eq!(told(class, decision, no), Some((ask, Answered::No)));
        assert_eq!(told(class, None, no), None);
    }
    assert!(matches!(
        told([17, 5], guarded, no),
        Some((Ask::Guarded { dwelling: 5, .. }, Answered::No))
    ));
    // An offer that is no guards' is told as before; a choice's answer to no choice nothing.
    assert_eq!(told([53, 2], offer(OfferKind::Pass {}), no), None);
    assert_eq!(told([53, 2], chest, no), None);
}

#[test]
fn the_hover_s_facts_of_a_start() {
    let g = hover_game();
    let start = start(&g, &g.observation).unwrap();
    let hover = table(&start.table["hover"]);
    let rows = |key: &str| -> Vec<Vec<i64>> {
        hover[key].as_array().unwrap().iter().map(numbers).collect()
    };
    let castle = object_at(&g, "AVCcasx0.def", [12, 7]);
    let rampart = object_at(&g, "AVCramx0.def", [18, 7]);
    let monster = object_at(&g, "AVWmrnd0.def", [13, 16]);
    let far = object_at(&g, "hv35.def", [30, 30]);
    let words = numbers(&hover["words"]);
    // A town's word its index among the towns written; a monster's the first count of its word;
    // an object out of sight none.
    assert_eq!((words[castle], words[rampart], words[far]), (0, 1, -1));
    let word = g
        .observation
        .adventure
        .objects
        .iter()
        .find_map(|o| o.monster)
        .unwrap();
    let first = [1, 5, 10, 20, 50, 100, 250, 500, 1000][usize::from(word.count_word)];
    assert_eq!(words[monster], first);
    // E09 T88: the unnamed town's name the engine drew, by its `TownName.txt` record.
    assert_eq!(
        hover["towns"],
        toml::from_str::<toml::Table>(r#"t = [["Brightmoor", 0], [22, 1]]"#).unwrap()["t"]
    );
    assert_eq!(numbers(&hover["town_list"]), [0]);
    assert_eq!(rows("hero_ids"), [vec![16, 0]]);
    assert_eq!(rows("hero_list"), [vec![16, 2, 0]]);
    assert_eq!(numbers(&hover["teams"]), [0, 1, 2, 3, 4, 5, 6, 7]);
    // MCL-Q37: no guarded tile, no reach.
    assert!(
        hover["guarded"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| !r.as_str().unwrap().contains('1'))
    );
    assert!(rows("reach").is_empty());
    let own = g.observation.adventure.heroes[0].own.clone().unwrap();
    assert_eq!(
        hover["day_points"],
        Value::Integer(i64::from(own.max_movement))
    );
    // The mines: the abandoned one's name its own, a neutral one's resource its subclass, Red's its
    // production's.
    let mines = |i: usize| {
        hover["mines"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r.as_array().unwrap()[0] == Value::Integer(i64::try_from(i).unwrap()))
            .cloned()
            .unwrap()
    };
    let ore = object_at(&g, "hv53.def", [10, 16]);
    let owned = object_at(&g, "hv53.def", [11, 16]);
    assert_eq!(mines(ore).as_array().unwrap()[1], Value::Integer(2));
    assert_eq!(mines(owned).as_array().unwrap()[1], Value::Integer(2));
    // The abandoned mine of class 220 a mine by the class the game loads (53, E24 M4 T6, R4-1):
    // its row as the one of class 53's, its resource the game's draw (none written).
    let abandoned = object_at(&g, "hv2207.def", [12, 16]);
    let abandoned53 = object_at(&g, "hv537.def", [9, 16]);
    assert!(start.seen[abandoned]);
    assert_eq!(
        mines(abandoned).as_array().unwrap()[1],
        mines(abandoned53).as_array().unwrap()[1]
    );
    assert_eq!(mines(abandoned).as_array().unwrap()[1], Value::Integer(0));
    // The live part keeps the map's class (the sound reads it: 220's own entrance sound).
    assert_eq!(
        numbers(&start.table["classes"].as_array().unwrap()[abandoned]),
        [220, 7]
    );
    // The map's own town names, in its order of towns (an empty one none).
    assert_eq!(g.art.town_names, [Some("Brightmoor".to_string()), None]);
    let mut raw = h3_map::read(&g.bytes, &Limits::default()).unwrap();
    for object in &mut raw.objects {
        if let h3_map::model::Body::Town(town) = &mut object.body {
            town.name = Some(h3_map::model::Text(Vec::new()));
        }
    }
    assert_eq!(MapArt::from_raw(&raw).unwrap().town_names, [None, None]);
    // Read as a capture's: the facts' table as the viewer takes it.
    let heroes = start.table["heroes"].as_array().unwrap().len();
    let facts = Facts::read(&start.table["hover"], g.art.objects.len(), heroes, 36, 1).unwrap();
    assert_eq!(facts.words[castle], Some(0));
    assert!(facts.contents.contains_key(&ore));
    assert!(facts.contents.contains_key(&abandoned));
}

#[test]
fn the_hover_s_facts_of_what_the_player_learnt() {
    let g = hover_game();
    let rules = rules();
    let mut o = g.observation.clone();
    let index = |def: &str, at: [u8; 2]| object_at(&g, def, at);
    let (shrine, shrine2) = (index("hv88.def", [11, 10]), index("hv89.def", [13, 10]));
    let (gems, gold, plain) = (
        index("hv102.def", [14, 10]),
        index("hv102.def", [15, 10]),
        index("hv102.def", [9, 12]),
    );
    let (hut, hut2) = (index("hv113.def", [10, 12]), index("hv113.def", [11, 12]));
    let (bank, fortune, well, corpse) = (
        index("hv16.def", [10, 10]),
        index("hv30.def", [9, 14]),
        index("hv49.def", [10, 14]),
        index("hv22.def", [11, 14]),
    );
    let (mill, mill2, tent, garrison) = (
        index("hv112.def", [12, 14]),
        index("hv112.def", [13, 14]),
        index("hv10.def", [15, 12]),
        index("hv33.def", [9, 10]),
    );
    let (ore, seer, castle) = (
        index("hv53.def", [10, 16]),
        index("hv83.def", [14, 12]),
        index("AVCcasx0.def", [12, 7]),
    );
    let reference = |o: &mut GameObservation, i: usize| {
        let v = view_of(&g, o, i);
        ObjectRef {
            object_type: v.object_type,
            anchor: v.anchor,
        }
    };
    let learnt = |o: &mut GameObservation, i: usize, known: Known| {
        let r = reference(o, i);
        o.adventure.known.push(KnownObject {
            object_type: r.object_type,
            anchor: r.anchor,
            known,
        });
    };
    let (spell, skill) = (3u16, 4u16);
    learnt(&mut o, shrine, Known::Spell { spell: Some(spell) });
    learnt(&mut o, hut, Known::Skill { skill: Some(skill) });
    let price = |resource| {
        vec![Amount {
            resource,
            amount: 1,
        }]
    };
    learnt(&mut o, gems, Known::Price { price: price(5) });
    learnt(&mut o, gold, Known::Price { price: price(6) });
    learnt(&mut o, bank, Known::Emptied { emptied: true });
    learnt(&mut o, fortune, Known::Visited);
    learnt(&mut o, corpse, Known::Emptied { emptied: true });
    let shrine_type = reference(&mut o, shrine).object_type;
    let hut_type = reference(&mut o, hut).object_type;
    o.adventure.kinds = vec![shrine_type, hut_type];
    o.adventure.kinds.sort_unstable();
    o.adventure.keys = 1 << 2;
    view_of(&g, &mut o, mill).visited = true;
    view_of(&g, &mut o, ore).guards = Some(Guards {
        creature: None,
        count_word: 0,
        army: None,
    });
    // The bank its team visited: its guards as the view hints them (E24 L5, MCL-Q37 (a)).
    view_of(&g, &mut o, bank).guards = Some(Guards {
        creature: Some(1),
        count_word: 0,
        army: None,
    });
    // The selected hero's marks: the Tree's, the Well's day, the Fountain's once-mark; its spell
    // and skill; it visits Red's town.
    let tree = reference(&mut o, gems);
    let well_type = reference(&mut o, well).object_type;
    let fortune_type = reference(&mut o, fortune).object_type;
    let mark = match &rules
        .adventure()
        .object_type(ObjectTypeId::from_raw(fortune_type))
        .unwrap()
        .kind
    {
        ObjectKind::FountainOfFortune { mark, .. } => *mark,
        kind => panic!("{kind:?}"),
    };
    let hero = &mut o.adventure.heroes[0];
    let own = hero.own.as_mut().unwrap();
    own.marks.push(tree);
    own.timed.push(well_type);
    own.bonuses.once.push(VisitBonus {
        mark,
        morale: 0,
        luck: 1,
    });
    hero.pos.x = 10;
    hero.pos.y = 7;
    let id = hero.id;
    let details = o
        .heroes
        .iter_mut()
        .find(|h| h.id == id)
        .and_then(|h| h.details.as_mut())
        .unwrap();
    details.spells.push(spell);
    details.skills.push(SkillLevel { skill, level: 1 });
    // The vertical garrison (219) a garrison by the class the game loads (33, E24 M4 T6, R4-1).
    let vertical = index("hv219.def", [12, 10]);
    let anchors = [
        reference(&mut o, garrison).anchor,
        reference(&mut o, vertical).anchor,
    ];
    for g in &mut o.garrisons {
        if anchors.contains(&g.anchor) {
            g.garrison.stacks = vec![GarrisonStack {
                creature: 1,
                count_word: None,
                count: None,
            }];
        }
    }
    let learnt_start = start(&g, &o).unwrap();
    let hover = table(&learnt_start.table["hover"]);
    let row_of = |key: &str, i: usize| -> Vec<Value> {
        hover[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_array().unwrap().clone())
            .find(|r| r[0] == Value::Integer(i64::try_from(i).unwrap()))
            .unwrap()
    };
    let ints = |r: Vec<Value>| -> Vec<i64> { r.iter().filter_map(Value::as_integer).collect() };
    let s = i64::from(spell);
    let k = i64::from(skill);
    assert_eq!(
        ints(row_of("shrines", shrine)),
        [i64::try_from(shrine).unwrap(), 1, s, 1]
    );
    // A Shrine of another level: its kind as its type's mark, nothing learnt.
    let other = reference(&mut o, shrine2).object_type;
    let known = i64::from(o.adventure.kinds.contains(&other));
    assert_eq!(ints(row_of("shrines", shrine2))[1..], [known, -1, 0]);
    assert_eq!(ints(row_of("witch_huts", hut))[1..], [1, k, 1]);
    // Another Witch Hut of its type: its kind known, its skill not learnt.
    assert_eq!(ints(row_of("witch_huts", hut2))[1..], [1, -1, 0]);
    assert_eq!(ints(row_of("trees", gems))[1..], [0, 2, 1]);
    assert_eq!(ints(row_of("trees", gold))[1..], [0, 1, 0]);
    assert_eq!(ints(row_of("trees", plain))[1..], [0, -1, 0]);
    let guarded = row_of("banks", bank);
    assert_eq!(ints(guarded.clone())[1..], [1]);
    assert_eq!(
        guarded[2],
        Value::Array(vec![Value::Array(vec![
            Value::Integer(1),
            Value::Integer(1)
        ])])
    );
    // The Seer's Hut: typed since map import v39 (E12 T19), so the view shows it (no row; its
    // hint its name).
    assert!(learnt_start.seen[seer]);
    let several = row_of("mines", ore);
    assert_eq!(
        several[2],
        Value::Array(vec![Value::Array(vec![
            Value::Integer(i64::from(u32::MAX)),
            Value::Integer(1)
        ])])
    );
    let visits: Vec<Vec<i64>> = hover["visits"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(visits[fortune], [1, 1]);
    assert_eq!(visits[well], [0, 1]);
    assert_eq!(visits[corpse], [0, 1]);
    assert_eq!(
        (visits[mill].clone(), visits[mill2].clone()),
        (vec![0, 1], vec![0, -1])
    );
    assert_eq!(visits[tent], [0, 1]);
    let armed = numbers(&hover["armed"]);
    assert_eq!((armed[garrison], armed[vertical], armed[castle]), (1, 1, 1));
    // A Swan Pond's and the Sirens' once-marks the hero does not hold.
    let (pond, sirens) = (index("hv14.def", [14, 16]), index("hv92.def", [15, 16]));
    assert_eq!(
        (visits[pond].clone(), visits[sirens].clone()),
        (vec![0, 0], vec![0, 0])
    );
    // E24 M5 T10d (`MCL-STUB-23` narrowed): what each mark is shared with: a kind's once-mark by
    // its number (the Fountain of Fortune's, the Swan Pond's, the Sirens'), a Magic Well's day
    // mark by its type, the Corpse's and the Windmill's their own; a Keymaster's Tent's key none.
    let scopes: Vec<Vec<i64>> = hover["scopes"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(scopes.len(), visits.len());
    for once in [fortune, pond, sirens] {
        assert_eq!(scopes[once][0], 2, "{once}");
    }
    assert_ne!(scopes[pond], scopes[sirens]);
    let well_type = i64::from(reference(&mut o, well).object_type);
    assert_eq!(scopes[well], [3, well_type]);
    assert_eq!(
        (scopes[corpse].clone(), scopes[mill].clone()),
        (vec![1, 0], vec![1, 0])
    );
    assert_eq!(scopes[tent], [0, 0]);
    // A town with a Capitol: its picture the Capitol's.
    let mut capitol = o.clone();
    capitol.towns[0].capitol = true;
    let with = start(&g, &capitol).unwrap();
    let defs = with.table["defs"].as_array().unwrap();
    assert_eq!(defs[castle].as_str(), Some("capitol0.def"));
    // Without a hero of the viewer's: no mark a hero keeps, no day's points.
    let mut none = o.clone();
    none.adventure.heroes.retain(|h| h.owner != 0);
    let alone = start(&g, &none).unwrap();
    let hover = table(&alone.table["hover"]);
    let visits: Vec<Vec<i64>> = hover["visits"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(
        (visits[well].clone(), visits[corpse].clone()),
        (vec![0, -1], vec![0, -1])
    );
    assert_eq!(hover["day_points"], Value::Integer(0));
    assert!(numbers(&row_of_none(hover, gems))[3] == -1);
}

/// The row of `trees` of the object `i` in `hover`.
fn row_of_none(hover: &toml::Table, i: usize) -> Value {
    hover["trees"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r.as_array().unwrap()[0] == Value::Integer(i64::try_from(i).unwrap()))
        .cloned()
        .unwrap()
}

/// E24 M4 T6 (R4-7): a random town in Red's sight and a neutral Rampart with a Capitol out of it.
const TOWNS: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [12, 12], class = 2 },
    { at = [34, 34], owner = 1, class = 6 },
]
towns = [{ at = [30, 24], faction = 1, buildings = "capitol" }]
view = [0, 0, 0]

[[objects]]
def = "AVCranx0.def"
at = [12, 7]
"#;

#[test]
fn a_random_town_in_sight_and_a_town_out_of_it() {
    let random = LINES[0]
        .replace("AVCcasx0.def", "AVCranx0.def")
        .replace(" 98 0 ", " 77 0 ");
    let mut lines = hover_templates();
    lines.push(ObjectTemplate::from_objects_txt(&random).unwrap());
    let (map, extras) = Situation::parse(TOWNS)
        .unwrap()
        .build(&BTreeMap::new(), &lines)
        .unwrap();
    let g = game_on(writer::gzip(&writer::write_with(&map, &extras).unwrap()));
    let start = start(&g, &g.observation).unwrap();
    let defs = start.table["defs"].as_array().unwrap();
    let classes = start.table["classes"].as_array().unwrap();
    // The random town a town of the faction the game drew, by its view's fort and Capitol
    // (design §5.11); its word, by the town class's rule, its index among the towns written.
    let random = object_at(&g, "AVCranx0.def", [12, 7]);
    assert!(start.seen[random]);
    let view = g
        .observation
        .adventure
        .objects
        .iter()
        .find(|o| (o.anchor.x, o.anchor.y) == (12, 7))
        .unwrap();
    let (at, town) = g
        .observation
        .towns
        .iter()
        .enumerate()
        .find(|(_, t)| Some(t.town) == view.town)
        .unwrap();
    let list = match (town.capitol, town.fort > 0) {
        (true, _) => "capitol",
        (false, true) => "fort",
        (false, false) => "village",
    };
    assert_eq!(
        defs[random].as_str(),
        Some(format!("{list}{}.def", town.faction).as_str())
    );
    assert_eq!(numbers(&classes[random]), [98, i64::from(town.faction)]);
    let words = numbers(&start.table["hover"]["words"]);
    assert_eq!(words[random], i64::try_from(at).unwrap());
    // The Rampart out of sight: its new game's picture by the map's buildings, a Capitol's.
    let rampart = object_at(&g, "AVCramx0.def", [30, 24]);
    assert!(!start.seen[rampart]);
    assert_eq!(defs[rampart].as_str(), Some("capitol1.def"));
    assert_eq!(words[rampart], -1);
}

/// A game of `MAP` hosted (`GameSession`), Red's hero walking two tiles north, then every
/// player ending its turn for `days` days; Red's record.
fn session_record(g: &Game, days: u32) -> String {
    session_records(g, days).swap_remove(0)
}

/// As [`session_record`], each player's record (E24 M4 T6), by the players' order.
fn session_records(g: &Game, days: u32) -> Vec<String> {
    hosted_records(g, days, false)
}

/// As [`session_records`], the session given the map's pictures with `pictured` (E24 M8 T2b3b2:
/// play's frames, told as each view discovers the map).
fn hosted_records(g: &Game, days: u32, pictured: bool) -> Vec<String> {
    use h3_protocol::session::game::{Clock, CommandBounds, GameOptions, GameSession, Spectators};
    use h3_protocol::wire::game::{AdventureCommand, GameCommand, Pos};
    let rules = rules();
    let raw = h3_map::read(&g.bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let options = GameOptions {
        game: 3,
        checkpoint_every: 0,
        record_bytes: usize::MAX,
        clock: Clock::UNLIMITED,
        commands: CommandBounds::NONE,
        spectators: Spectators::NONE,
    };
    let manifest = g.header.manifest.clone();
    let mut out = Vec::new();
    // E10 T4 (decision 26): the map's players hold no town, so its game would end after seven of
    // their turns; the fixtures' switch keeps it going.
    let prepared = GameSession::prepare(rules, &setup, 7, manifest, options, true).unwrap();
    let prepared = if pictured {
        let pictures = h3_map_view::art::told::map_pictures(&raw).unwrap();
        prepared.pictured(std::sync::Arc::new(pictures)).unwrap()
    } else {
        prepared
    };
    let mut session = prepared.launch(&mut out);
    let hero = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let path = [9, 8].map(|y| Pos { x: 10, y, level: 0 }).to_vec();
    let walk = GameCommand::Adventure {
        command: AdventureCommand::MoveHero { hero, path },
    };
    let mut seq = 1;
    session.play(PlayerId::new(0), seq, walk, &mut out).unwrap();
    for _ in 0..days {
        for player in 0..3 {
            seq += 1;
            session
                .play(
                    PlayerId::new(player),
                    seq,
                    GameCommand::EndTurn {},
                    &mut out,
                )
                .unwrap();
        }
    }
    (0..3)
        .map(|p| session.record(PlayerId::new(p)).unwrap())
        .collect()
}

#[test]
fn a_record_of_a_player_not_first() {
    // E24 M4 T6 (the reviewers' R1-1, R4-7 (a)): a map whose second player is Green (colour 3, so
    // its id and its colour differ); its record starts at the game's start in Red's turn: it
    // waits, Red's walk in its sight is a computer's turn shown first, then its own first day
    // (its colour, the date's window, day 1), every later day after the turn before it; the
    // record ends in Red's turn (open), so that its last End Turn has a turn to show.
    let g = game_on(map_file(&MAP.replace(
        "{ at = [12, 10], owner = 1, class = 9 }",
        "{ at = [12, 10], owner = 3, class = 9 }",
    )));
    let colours: Vec<u8> = g.observation.players.iter().map(|p| p.colour).collect();
    let green = colours.iter().position(|&c| c == 3).unwrap();
    assert_ne!(green, 3);
    assert!(green > 0);
    let records = session_records(&g, 2);
    let loaded = engine::load(&records[green], &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    assert!(played.waits);
    let player = |i: usize| table(&played.turns[i])["player"].as_integer();
    let kind = |i: usize| table(&table(&played.turns[i])["status"])["kind"].as_integer();
    let day = |i: usize| numbers(&table(&table(&played.turns[i])["kingdom"])["date"]);
    // Red's walk (two steps north of its hero, beside Green's) shown first, as Red's turn.
    let red = &played.others[0];
    assert_eq!((red.turn, red.player, red.open), (0, 0, false));
    assert_eq!(red.walks[0].steps.len(), 2);
    assert_eq!((player(0), kind(0)), (Some(0), Some(5)));
    // Green's first day, then its second after Red's (no walk of Red's: none shown).
    assert_eq!((player(1), kind(1), day(1)[2]), (Some(3), Some(1), 1));
    assert_eq!((player(2), kind(2), day(2)[2]), (Some(3), Some(1), 2));
    // The record's end in Red's day 3: a turn of Red's, open, without a walk.
    let last = played.others.last().unwrap();
    assert_eq!(
        (last.turn, last.player, last.open, last.walks.is_empty()),
        (played.turns.len() - 1, 0, true, true)
    );
    assert_eq!((player(last.turn), kind(last.turn)), (Some(0), Some(5)));
    // The window before each of Green's days the player's before it, whose turns none of the tables
    // shows, not Red's (E24 M7, design-m7 §7.107).
    let last = &g.observation.players[green - 1];
    assert_ne!(last.colour, 0);
    let window = h3_map_view::turn::window(last.colour, last.human);
    assert_eq!(played.before, [(1, window), (2, window)]);
    // Green's list at each of its days: its one hero.
    let hero = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == u8::try_from(green).unwrap())
        .unwrap()
        .id;
    assert_eq!(played.lists[1], [hero]);
    assert_eq!(
        played.commands,
        [engine::Command::EndTurn, engine::Command::EndTurn]
    );
}

#[test]
fn a_record_s_walks_and_turns() {
    let g = game();
    let text = session_record(&g, 7);
    let loaded = engine::load(&text, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    // The walk: its tiles, each step's points and the row above the explored circle it lifts
    // (MCL-Q39 (a), design-m8 §8.62).
    let [walk] = &played.moves[..] else {
        panic!("one walk: {:?}", played.moves);
    };
    let at = |x, y| h3_map::model::Pos { x, y, z: 0 };
    assert_eq!(walk.tiles, [at(10, 9), at(10, 8)]);
    let [Some(first), Some(second)] = walk.points[..] else {
        panic!("each step's points: {:?}", walk.points);
    };
    assert!(second > 0 && first > second && first < 2000);
    // Within 5 tiles of (10, 9), then of (10, 8): rows 4 and 3 at their nearest.
    let rows = |k: usize| walk.revealed[k].iter().map(|t| t.y).min();
    assert_eq!(
        (rows(0), rows(1), walk.revealed.len()),
        (Some(4), Some(3), 2)
    );
    assert_eq!(played.ends, [Some(at(10, 8))]);
    // Red's turns' starts, days 2 to 8: the date's window, the panels' kingdom with the day, the
    // week's kind and the name the game drew (MCL-Q40 (a), E24 L5).
    assert_eq!(played.turns.len(), 7);
    let turn = |i: usize| table(&played.turns[i]);
    for (i, day) in (2..=8).enumerate() {
        let t = turn(i);
        assert_eq!(t["player"].as_integer(), Some(0));
        assert_eq!(table(&t["status"])["kind"].as_integer(), Some(1));
        let date = numbers(&table(&t["kingdom"])["date"]);
        assert_eq!(
            date,
            [1, i64::from(day > 7) + 1, (day - 1) % 7 + 1],
            "day {day}"
        );
        assert!(!t.contains_key("realm") && !t.contains_key("chosen"));
        // Its start's selection (E24 M7 T8b): the first hero that can move.
        let kingdom = table(&t["kingdom"]);
        let movable = kingdom["heroes"]
            .as_array()
            .unwrap()
            .iter()
            .position(|r| numbers(r)[1] == 1);
        assert_eq!(movable, Some(0));
        assert_eq!(numbers(&kingdom["selected"]), [1, 0]);
    }
    // The walker's points at its turn's start the new day's (E24 M4 T4b2: told after
    // `TurnStarted`), never the walk's leftover.
    let leftover = i64::from(walk.points[1].unwrap());
    let rows = table(&turn(0)["kingdom"])["heroes"]
        .as_array()
        .unwrap()
        .clone();
    assert!(rows.iter().all(|r| numbers(r)[3] != leftover));
    assert_eq!(numbers(&turn(0)["week"]), [0, 0]);
    let drawn = text.split(r#""WeekStarted":{"#).nth(1);
    let drawn = drawn.and_then(|t| t.split(r#""name":"#).nth(1));
    let digits = |t: &str| {
        t.split(|c: char| !c.is_ascii_digit())
            .next()
            .map(str::parse)
    };
    let drawn: i64 = drawn.and_then(digits).unwrap().unwrap();
    assert!((0..15).contains(&drawn));
    assert_eq!(numbers(&turn(6)["week"]), [0, drawn]);
    assert_eq!(numbers(&turn(6)["month"]), [0, 0]);
    // Each reads as a recording's `[[turn]]` table.
    assert!(
        played
            .turns
            .iter()
            .all(|t| h3_map_view::live::Turn::read(t).is_some())
    );
}

#[test]
fn a_record_s_rarer_lines() {
    use h3_protocol::wire::game::{AdventureCommand, GameCommand, GameEvent, Month, Pos, Week};
    let g = game();
    let record = session_record(&g, 0);
    let mut lines: Vec<String> = record.lines().map(String::from).collect();
    let line = |m: &ServerMessage| codec::encode_text(m);
    let moved = |path: Vec<Pos>| ServerMessage::GameAccepted {
        n: 90,
        seq: 9,
        command: GameCommand::Adventure {
            command: AdventureCommand::MoveHero { hero: 0, path },
        },
    };
    // A walk without a tile, a month's start with Red's turn, a fresh snapshot, another message,
    // then a walk the record ends in.
    lines.push(line(&moved(Vec::new())));
    lines.push(line(&ServerMessage::GameTurn {
        n: 91,
        legal: Vec::new(),
        castable: Vec::new(),
    }));
    // Each week's and month's kind, a normal one's name the one told (E24 L5), each with a turn's
    // start; a creature by
    // the original's number (E24 M5 T4c: AB's Peasants 139 and Pixies 118, the Ballista 146).
    let starts = [
        (
            GameEvent::MonthStarted {
                month: 2,
                name: Some(9),
                kind: Month::Normal {},
            },
            &[0, 9][..],
        ),
        (
            GameEvent::WeekStarted {
                week: 2,
                name: Some(14),
                kind: Week::Normal {},
            },
            &[0, 14][..],
        ),
        (
            GameEvent::MonthStarted {
                month: 2,
                name: None,
                kind: Month::Plague {},
            },
            &[2, 0][..],
        ),
        (
            GameEvent::MonthStarted {
                month: 3,
                name: None,
                kind: Month::Creature {
                    creature: handle("ab:peasant"),
                },
            },
            &[1, 139][..],
        ),
        (
            GameEvent::WeekStarted {
                week: 9,
                name: None,
                kind: Week::Creature {
                    creature: handle("ab:pixie"),
                },
            },
            &[1, 118][..],
        ),
        (
            GameEvent::WeekStarted {
                week: 10,
                name: None,
                kind: Week::Of {
                    creatures: vec![Some(30), Some(31)],
                    bonus: 5,
                },
            },
            // Its creatures and growth the engine's (E24 M5 T4c).
            &[2, 30, 31, 5][..],
        ),
        (
            GameEvent::WeekStarted {
                week: 11,
                name: None,
                kind: Week::Of {
                    creatures: vec![Some(handle("base:ballista")), None],
                    bonus: 5,
                },
            },
            &[2, 146, -1, 5][..],
        ),
        (
            // E09 T91e (v141): a line of three steps; the box's two, its first.
            GameEvent::WeekStarted {
                week: 12,
                name: None,
                kind: Week::Of {
                    creatures: vec![Some(30), Some(31), Some(32)],
                    bonus: 5,
                },
            },
            &[2, 30, 31, 5][..],
        ),
    ];
    for (start, _) in &starts {
        lines.push(line(&ServerMessage::GameEvents {
            n: 92,
            events: vec![start.clone(), GameEvent::TurnStarted { player: 0 }],
        }));
    }
    lines.push(line(&snapshot(&g.observation)));
    lines.push(line(&ServerMessage::MatchCancelled {}));
    lines.push(line(&moved(vec![Pos {
        x: 11,
        y: 10,
        level: 0,
    }])));
    let record = lines.join("\n");
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    assert_eq!(played.moves.len(), 3);
    assert!(played.moves[1].tiles.is_empty() && played.moves[1].points.is_empty());
    let last = &played.moves[2];
    assert_eq!(
        (last.points.as_slice(), last.revealed.as_slice()),
        (&[None][..], &[Vec::new()][..])
    );
    for (i, (start, want)) in starts.iter().enumerate() {
        let key = if matches!(start, GameEvent::WeekStarted { .. }) {
            "week"
        } else {
            "month"
        };
        assert_eq!(numbers(&table(&played.turns[i])[key]), *want, "{start:?}");
    }
    // A record without its first snapshot has no start.
    let no_start = text(&g.header, &[ServerMessage::MatchCancelled {}]);
    let loaded = engine::load(&no_start, &g.bytes, rules()).unwrap();
    assert_eq!(
        engine::played(&loaded, Art::File(&g.art), rules(), &templates()),
        Err(Refused::NoStart)
    );
    // A path's tile past a byte refuses the record.
    let mut bad: Vec<String> = record.lines().map(String::from).collect();
    bad.push(line(&moved(vec![Pos {
        x: 1,
        y: 300,
        level: 0,
    }])));
    let loaded = engine::load(&bad.join("\n"), &g.bytes, rules()).unwrap();
    assert!(matches!(
        engine::played(&loaded, Art::File(&g.art), rules(), &templates()),
        Err(Refused::Line(_, why)) if why.contains("off the map")
    ));
}

/// Every creature the import knows by the original's number (E24 M5 T4c, design §5.29): a
/// monster of each number a map file holds (to 144, `writer::CREATURE_COUNT`) on a map, imported
/// to its handle (the packs' order: AB's from 123), numbered back as its number; the war machines
/// (handles 118 to 122) by their keys; every handle of the packs numbered, one past them none.
#[test]
fn every_creature_by_the_original_s_number() {
    // The numbers no creature has: the original's unused 122, 124, 126, 128.
    let known: Vec<u16> = (0..writer::CREATURE_COUNT)
        .filter(|n| ![122, 124, 126, 128].contains(n))
        .collect();
    let at = |i: usize| (2 + i % 16 * 2, 2 + i / 16 * 3);
    let mut text = String::from(
        "size = 36\nterrain = \"grass\"\nheroes = [{ at = [1, 34] }, { at = [34, 34], owner = 1 }]\nview = [0, 0, 0]\n",
    );
    for (i, n) in known.iter().enumerate() {
        let (x, y) = at(i);
        text.push_str(&format!(
            "[[objects]]\ndef = \"M{n:03}.def\"\nat = [{x}, {y}]\nmonster = {{ count = 1, disposition = 0 }}\n"
        ));
    }
    let bytes = map_file(&text);
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let creatures = engine::Creatures::new(rules());
    let numbered: Vec<(u16, u16)> = setup
        .map
        .objects
        .iter()
        .filter_map(|o| {
            let handle = o.monster.as_ref()?.creature?.raw();
            let i = (0..known.len())
                .find(|&i| at(i) == (usize::from(o.anchor.x), usize::from(o.anchor.y)))?;
            Some((known[i], creatures.number(handle)))
        })
        .collect();
    assert_eq!(numbered.len(), known.len());
    for (number, numbered) in numbered {
        assert_eq!(numbered, number);
    }
    let count = u16::try_from(rules().core().creature_count()).unwrap();
    assert!((0..count).all(|h| creatures.number(h) != engine::NONE));
    assert_eq!(creatures.number(count), engine::NONE);
    let machines = [
        "base:catapult",
        "base:ballista",
        "base:first_aid_tent",
        "base:ammo_cart",
        "base:arrow_tower",
    ]
    .map(handle);
    assert_eq!(machines, [118, 119, 120, 121, 122]);
    assert_eq!(
        machines.map(|h| creatures.number(h)),
        [145, 146, 147, 148, 149]
    );
    // The handles past the original's numbers.
    let handles = ["ab:pixie", "ab:peasant"].map(handle);
    assert_eq!(handles, [123, 140]);
    assert_eq!(handles.map(|h| creatures.number(h)), [118, 139]);
    // The spells' (E24 M6 T9): the base game's past 57 one more, Titan's Lightning Bolt 57, a later
    // pack's and one the rules do not hold their handles.
    let number = |h| h3_map_view::spells::number(rules().core(), h);
    assert_eq!([56, 57, 79, 80, 81].map(number), [56, 58, 80, 57, 81]);
    assert_eq!([61, 80, 999].map(|h| creatures.spell(h)), [62, 57, 999]);
}

/// A start's creatures by the original's numbers (E24 M5 T4c, design §5.29): a hero's army, a
/// mine's guards, a random monster's picture and class (the mouse-over's hint by it).
#[test]
fn a_start_s_creatures_by_the_original_s_numbers() {
    use h3_protocol::wire::game::ArmyStack;
    let g = hover_game();
    let mut o = g.observation.clone();
    let [peasant, pixie] = ["ab:peasant", "ab:pixie"].map(handle);
    let viewer = o.adventure.viewer;
    let hero = o
        .adventure
        .heroes
        .iter_mut()
        .find(|h| h.owner == viewer)
        .unwrap();
    hero.own.as_mut().unwrap().army = vec![
        ArmyStack {
            slot: 0,
            creature: peasant,
            count: 10,
        },
        ArmyStack {
            slot: 1,
            creature: pixie,
            count: 5,
        },
    ];
    let ore = object_at(&g, "hv53.def", [10, 16]);
    view_of(&g, &mut o, ore).guards = Some(Guards {
        creature: Some(peasant),
        count_word: 0,
        army: None,
    });
    let monster = object_at(&g, "AVWmrnd0.def", [13, 16]);
    view_of(&g, &mut o, monster)
        .monster
        .as_mut()
        .unwrap()
        .creature = pixie;
    let start = start(&g, &o).unwrap();
    let t = &start.table;
    let army: Vec<Vec<i64>> = t["status"]["army"]
        .as_array()
        .unwrap()
        .iter()
        .map(numbers)
        .collect();
    assert_eq!(army[..3], [vec![139, 10], vec![118, 5], vec![-1, 0]]);
    let mine = t["hover"]["mines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r.as_array().unwrap()[0] == Value::Integer(i64::try_from(ore).unwrap()))
        .unwrap();
    assert_eq!(
        mine[2],
        Value::Array(vec![Value::Array(vec![139.into(), 1.into()])])
    );
    assert_eq!(
        numbers(&t["classes"].as_array().unwrap()[monster]),
        [54, 118]
    );
    assert_eq!(
        t["defs"].as_array().unwrap()[monster].as_str(),
        Some("M118.def")
    );
}

/// A visit's events with their creatures by the original's numbers (E24 M5 T4c, design §5.29):
/// the stacks a hero's army and its dialog tell, the creatures joined, refused and none to
/// recruit, the command's and an answer's; every other event the record's.
#[test]
fn a_visit_s_creatures_by_the_original_s_numbers() {
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, Answer, ArmyRef, ArmySlot, ArmyStack, Consent,
        GameCommand, GameEvent, Pos,
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let [peasant, pixie, ballista] = ["ab:peasant", "ab:pixie", "base:ballista"].map(handle);
    let stack = |creature| ArmyStack {
        slot: 1,
        creature,
        count: 4,
    };
    let at = ArmySlot {
        army: ArmyRef::Hero { hero: red },
        slot: 1,
    };
    let joined = |creature| GameEvent::Adventure {
        event: AdventureEvent::CreaturesJoined {
            hero: red,
            creature,
            count: 4,
        },
    };
    let anchor = Pos {
        x: 11,
        y: 10,
        level: 0,
    };
    let walked = |c: [u16; 4]| {
        vec![
            GameEvent::StackChanged {
                player: 0,
                at,
                stack: Some(stack(c[0])),
            },
            GameEvent::StackChanged {
                player: 0,
                at,
                stack: None,
            },
            GameEvent::Adventure {
                event: AdventureEvent::JoinRefused {
                    hero: red,
                    creature: c[1],
                    count: 4,
                },
            },
            GameEvent::Adventure {
                event: AdventureEvent::NoneToRecruit {
                    object_type: 7,
                    anchor,
                    creature: c[2],
                },
            },
            // E24 M5 T9c3: the Sirens' loss and the Stables' upgrade, numbered too.
            GameEvent::Adventure {
                event: AdventureEvent::SirensLoss {
                    hero: red,
                    slot: 1,
                    creature: c[0],
                    count: 1,
                },
            },
            GameEvent::Adventure {
                event: AdventureEvent::CreaturesUpgraded {
                    hero: red,
                    slot: 1,
                    from: c[1],
                    to: c[2],
                },
            },
            GameEvent::CreaturesRaised {
                player: 0,
                hero: red,
                creature: c[3],
                count: 4,
            },
        ]
    };
    let answered = |c: [u16; 2]| {
        vec![
            GameEvent::ArmyDialogOpened {
                player: 0,
                hero: red,
                stack: stack(c[0]),
            },
            joined(c[1]),
        ]
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red,
                    path: vec![anchor],
                },
            }),
            events(walked([peasant, pixie, ballista, peasant])),
            accepted(GameCommand::Answer {
                answer: Answer::Offer {
                    consent: Consent::Accept,
                },
            }),
            events(answered([pixie, peasant])),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let [visit] = &played.visits[..] else {
        panic!("one visit: {:?}", played.visits);
    };
    // A creature raised too (E24 L4: the box after the battle).
    assert_eq!(visit.events, walked([139, 118, 146, 139]));
    assert_eq!(visit.answers[0].1, answered([118, 139]));
    let gain = engine::visits::gain(&visit.events[..1]);
    assert_eq!(gain.army[1].map(|s| s.creature), Some(139));
    // The slot emptied after it (E24 M6 T1c2): told emptied.
    let gain = engine::visits::gain(&visit.events);
    assert_eq!(
        (gain.army[1], gain.emptied, gain.slotted),
        (None, 1 << 1, true)
    );
    // A slot past the army's: none.
    let past = GameEvent::StackChanged {
        player: 0,
        at: ArmySlot { slot: 9, ..at },
        stack: None,
    };
    let gain = engine::visits::gain(&[past]);
    assert_eq!((gain.emptied, gain.slotted), (0, false));
}

/// The step `event` with its end `unseen` where the viewer does not see the hero (protocol v173).
fn half_seen(
    mut event: h3_protocol::wire::game::GameEvent,
    end: StepEnd,
) -> h3_protocol::wire::game::GameEvent {
    use h3_protocol::wire::game::{AdventureEvent, GameEvent};
    let GameEvent::Adventure {
        event: AdventureEvent::HeroStepped { unseen, .. },
    } = &mut event
    else {
        panic!("no step: {event:?}");
    };
    *unseen = Some(end);
    event
}

/// A message of Red's command `command` accepted.
fn accepted(command: h3_protocol::wire::game::GameCommand) -> ServerMessage {
    ServerMessage::GameAccepted {
        n: 50,
        seq: 5,
        command,
    }
}

/// A message of `events`.
fn events(events: Vec<h3_protocol::wire::game::GameEvent>) -> ServerMessage {
    ServerMessage::GameEvents { n: 51, events }
}

#[test]
fn a_record_s_walks_short_of_their_paths() {
    // E24 M4 T6: a walk an event stops after its first step (its points there, its visit where it
    // stopped), then one whose last node is visited from beside (its points at its last, its
    // visit on the node); one taken whole stops nowhere.
    use h3_protocol::wire::game::{AdventureCommand, AdventureEvent, GameCommand, GameEvent, Pos};
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let p = |x, y| Pos { x, y, level: 0 };
    let walk = |path| {
        accepted(GameCommand::Adventure {
            command: AdventureCommand::MoveHero { hero: red, path },
        })
    };
    let step = |from, to| GameEvent::Adventure {
        event: AdventureEvent::HeroStepped {
            hero: red,
            from: Some(from),
            to: Some(to),
            points: None,
            unseen: None,
        },
    };
    let points = |movement| GameEvent::Adventure {
        event: AdventureEvent::MovementChanged {
            hero: red,
            movement,
            max_movement: 2000,
            can_move: movement > 0,
        },
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            walk(vec![p(10, 9), p(10, 8), p(10, 7)]),
            events(vec![step(p(10, 10), p(10, 9)), points(1800)]),
            walk(vec![p(10, 8), p(10, 7)]),
            events(vec![step(p(10, 9), p(10, 8)), points(1600)]),
            walk(vec![p(10, 7)]),
            events(vec![step(p(10, 8), p(10, 7)), points(1500)]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let at = |x, y| h3_map::model::Pos { x, y, z: 0 };
    let stops: Vec<_> = played.moves.iter().map(|m| m.stops).collect();
    assert_eq!(stops, [Some(1), Some(1), None]);
    assert_eq!(played.moves[0].points, [Some(1800), None, None]);
    assert_eq!(played.moves[1].points, [None, Some(1600)]);
    let visited: Vec<_> = played.visits.iter().map(|v| v.at).collect();
    assert_eq!(visited, [at(10, 9), at(10, 7), at(10, 7)]);
    // E12 T39 (ADV-MOV-016, protocol v153): a flight with its stop reads as the walk up to it.
    let read = |walk| {
        let steps = vec![
            step(p(10, 10), p(10, 9)),
            step(p(10, 9), p(10, 8)),
            points(1600),
        ];
        let record = text(&g.header, &[snapshot(&g.observation), walk, events(steps)]);
        let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
        let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
        format!(
            "{:?} {:?} {:?}",
            played.moves, played.visits, played.commands
        )
    };
    let flight = accepted(GameCommand::Adventure {
        command: AdventureCommand::FlyTo {
            hero: red,
            path: vec![p(10, 9), p(10, 8), p(10, 7)],
            stop: 1,
        },
    });
    assert_eq!(read(flight), read(walk(vec![p(10, 9), p(10, 8)])));
}

#[test]
fn a_record_s_walk_takes_its_points_and_lifts_the_fog_step_by_step() {
    // E24 M8 (MCL-Q39 (a), design-m8 section 8.62): each step its own points (protocol v112) and
    // the tiles within the hero's scouting radius of the tile it enters, each at the first step
    // that shows it; the change of the visit at the end (a Swan Pond's 0, an observatory's far
    // tiles) past the steps.
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, AdventureReveal, Artifact, GameCommand, GameEvent,
        GameReveal, Pos, RevealedArea, RevealedView, SkillLevel, Tile,
    };
    let g = game();
    let red = red_hero(&g);
    let p = |x, y| Pos { x, y, level: 0 };
    let step = |from, to, points| GameEvent::Adventure {
        event: AdventureEvent::HeroStepped {
            hero: red,
            from: Some(from),
            to: Some(to),
            points,
            unseen: None,
        },
    };
    let left = |movement| GameEvent::Adventure {
        event: AdventureEvent::MovementChanged {
            hero: red,
            movement,
            max_movement: 2000,
            can_move: movement > 0,
        },
    };
    let seen = RevealedView {
        explored: true,
        view: Tile::Seen {
            terrain: 2,
            road: None,
            river: None,
            blocked: false,
            visitable: false,
            no_native: false,
            winds: false,
            hole: false,
        },
    };
    // Column 10 from row 0 to 4 under the fog, then all of it told explored.
    let mut fogged = g.observation.clone();
    for y in 0..5 {
        let word = y * usize::from(fogged.adventure.stride);
        fogged.adventure.explored[word].0 &= !(1 << 10);
    }
    let reveal = ServerMessage::GameReveal {
        n: 52,
        reveal: GameReveal {
            adventure: AdventureReveal {
                pictures: Default::default(),
                viewer: 0,
                palette: vec![seen],
                areas: vec![RevealedArea {
                    corner: p(10, 0),
                    width: 1,
                    tiles: vec![1; 5],
                }],
                heroes: Vec::new(),
                objects: Vec::new(),
                boats: Vec::new(),
                towns: Vec::new(),
            },
            heroes: Vec::new(),
            towns: Vec::new(),
            garrisons: Vec::new(),
            lost: h3_protocol::wire::game::LostView::default(),
        },
    };
    let walked = |points: [Option<u32>; 2], end, worn: &[&str], scouting: u8| {
        let mut view = fogged.clone();
        let info = view.heroes.iter_mut().find(|h| h.id == red).unwrap();
        let details = info.details.as_mut().unwrap();
        for (slot, key) in details.worn.iter_mut().zip(worn) {
            *slot = Some(Artifact {
                artifact: rules().core().artifact_by_key(key).unwrap().raw(),
                spell: None,
            });
        }
        details.skills = (scouting > 0)
            .then(|| SkillLevel {
                skill: rules().core().skill_by_key("base:scouting").unwrap().raw(),
                level: scouting,
            })
            .into_iter()
            .collect();
        let walk = accepted(GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: red,
                path: vec![p(10, 9), p(10, 8)],
            },
        });
        let told = vec![
            step(p(10, 10), p(10, 9), points[0]),
            step(p(10, 9), p(10, 8), points[1]),
            left(end),
        ];
        let record = text(
            &g.header,
            &[snapshot(&view), walk, events(told), reveal.clone()],
        );
        let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
        let mut played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
        let walk = played.moves.remove(0);
        let rows = walk.revealed.iter();
        let rows: Vec<Vec<u8>> = rows.map(|r| r.iter().map(|t| t.y).collect()).collect();
        (walk.points, rows)
    };
    let told = [Some(1900), Some(1800)];
    let rows = |rows: [&[u8]; 3]| rows.map(<[u8]>::to_vec).to_vec();
    // Five tiles: row 4 from (10, 9), row 3 from (10, 8), the rest the visit's.
    let (points, shown) = walked(told, 1800, &[], 0);
    assert_eq!(points, [Some(1900), Some(1800)]);
    assert_eq!(shown, rows([&[4], &[3], &[0, 1, 2]]));
    // The visit's own change of the points.
    let (points, _) = walked(told, 0, &[], 0);
    assert_eq!(points, [Some(1900), Some(1800), Some(0)]);
    // A record of before v112 tells the last's alone.
    let (points, _) = walked([None; 2], 1800, &[], 0);
    assert_eq!(points, [None, Some(1800)]);
    // Scouting, the Speculum and the Spyglass (each once) a tile each.
    let glass = "base:spyglass";
    let six = rows([&[3, 4], &[2], &[0, 1]]);
    assert_eq!(walked(told, 1800, &[], 1).1, six);
    assert_eq!(walked(told, 1800, &[glass, glass], 0).1, six);
    let eight = walked(told, 1800, &[glass, "base:speculum"], 1).1;
    assert_eq!(eight, [vec![1, 2, 3, 4], vec![0]]);
    // A hero without details: the adventure's own radius.
    let mut bare = fogged.clone();
    let info = bare.heroes.iter_mut().find(|h| h.id == red).unwrap();
    info.details = None;
    let walk = accepted(GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: red,
            path: vec![p(10, 9)],
        },
    });
    let told = events(vec![step(p(10, 10), p(10, 9), Some(1900))]);
    let record = text(&g.header, &[snapshot(&bare), walk, told, reveal.clone()]);
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    assert_eq!(played.moves[0].revealed[0].len(), 1);
}

#[test]
fn a_record_s_visits_and_level_ups() {
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, Answer, ChestChoice, GameCommand, GameEvent, HeroChange,
        Pos, PrimarySkill, SkillOffer,
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .clone();
    let details = g
        .observation
        .heroes
        .iter()
        .find(|i| i.id == red.id)
        .and_then(|i| i.details.clone())
        .unwrap();
    let known = details.skills[0];
    let blue = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 1)
        .unwrap()
        .id;
    let moved = |x, y| {
        accepted(GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: red.id,
                path: vec![Pos { x, y, level: 0 }],
            },
        })
    };
    let answer = |answer| accepted(GameCommand::Answer { answer });
    let gold = GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount: 500,
    };
    // The levels the offers reach the engine's (E24 M6 T3a, MCL-Q66): read, not derived from
    // the hero's skills (here one above what they would give).
    let reached = [known.level + 2, 2];
    let opened = GameEvent::LevelUpOpened {
        player: 0,
        hero: red.id,
        level: 2,
        primary: PrimarySkill::Defense,
        offers: [known.skill, 20],
        levels: reached,
    };
    let gained = |level, skill| GameEvent::LevelGained {
        player: 0,
        hero: red.id,
        level,
        primary: PrimarySkill::Knowledge,
        skill,
    };
    let removed = GameEvent::Adventure {
        event: AdventureEvent::ObjectRemoved {
            object_type: 6,
            anchor: Pos {
                x: 11,
                y: 10,
                level: 0,
            },
        },
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            // A walk with a visit's events, an answer and its own, a level-up opened and taken.
            moved(11, 10),
            events(vec![removed.clone(), gold.clone(), opened]),
            answer(Answer::Chest {
                choice: ChestChoice::Gold,
            }),
            events(vec![gold.clone()]),
            answer(Answer::LevelUp {
                offer: SkillOffer::Second,
            }),
            events(vec![gained(2, Some(20))]),
            // A level without a decision (one offer, then none), an empty walk, End Turn: the
            // events after it belong to no visit; a level-up of a hero without details nothing.
            moved(12, 10),
            events(vec![gained(3, Some(known.skill)), gained(4, None)]),
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red.id,
                    path: Vec::new(),
                },
            }),
            answer(Answer::Chest {
                choice: ChestChoice::Experience,
            }),
            accepted(GameCommand::EndTurn {}),
            events(vec![
                gold.clone(),
                GameEvent::HeroChanged {
                    player: 0,
                    hero: red.id,
                    change: HeroChange::GainExperience { amount: 5 },
                },
                gained(5, None),
                GameEvent::LevelGained {
                    player: 0,
                    hero: 999,
                    level: 2,
                    primary: PrimarySkill::Attack,
                    skill: None,
                },
                // Blue's hero (no details in Red's view), an offer past the skills' bytes.
                GameEvent::LevelUpOpened {
                    player: 1,
                    hero: blue,
                    level: 2,
                    primary: PrimarySkill::Attack,
                    offers: [1, 2],
                    levels: [1, 1],
                },
                GameEvent::LevelUpOpened {
                    player: 0,
                    hero: red.id,
                    level: 6,
                    primary: PrimarySkill::Attack,
                    offers: [300, 2],
                    levels: [1, 1],
                },
                // The other primary skills; another hero's step with no walk open.
                GameEvent::LevelGained {
                    player: 0,
                    hero: red.id,
                    level: 7,
                    primary: PrimarySkill::Attack,
                    skill: None,
                },
                GameEvent::LevelGained {
                    player: 0,
                    hero: red.id,
                    level: 8,
                    primary: PrimarySkill::Power,
                    skill: None,
                },
                GameEvent::Adventure {
                    event: AdventureEvent::HeroStepped {
                        hero: blue,
                        from: None,
                        to: Some(Pos {
                            x: 30,
                            y: 30,
                            level: 0,
                        }),
                        points: None,
                        unseen: None,
                    },
                },
            ]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let tile = |x, y| h3_map::model::Pos { x, y, z: 0 };
    let [first, second] = &played.visits[..] else {
        panic!("two visits: {:?}", played.visits);
    };
    assert_eq!(first.at, tile(11, 10));
    assert_eq!(first.events.len(), 3);
    assert_eq!(first.answers.len(), 2);
    assert_eq!(first.answers[0].1, [gold]);
    assert_eq!((second.at, second.events.len()), (tile(12, 10), 2));
    assert!(second.answers.is_empty());
    // Where each walk left its hero: none for those without a step (a visit from beside).
    assert_eq!(played.ends, [None, None, None]);
    // E24 M4 T4c: each walk's hero, the viewer's commands (an empty path no walk), Red's place in
    // its list, the heroes the start shows.
    assert_eq!(played.walkers, [red.id; 3]);
    use h3_map_view::engine::Command;
    assert_eq!(
        played.commands,
        [
            Command::Walk {
                hero: red.id,
                to: tile(11, 10)
            },
            Command::Answer(Answer::Chest {
                choice: ChestChoice::Gold
            }),
            Command::Answer(Answer::LevelUp {
                offer: SkillOffer::Second
            }),
            Command::Walk {
                hero: red.id,
                to: tile(12, 10)
            },
            Command::Other,
            Command::Answer(Answer::Chest {
                choice: ChestChoice::Experience
            }),
            Command::EndTurn,
        ]
    );
    assert_eq!(played.slots, [(red.id, 0)]);
    assert_eq!(played.shown.len(), g.observation.adventure.heroes.len());
    // The level-ups: the dialog's offers with the levels they reach, the record's choice.
    let levels: Vec<_> = played
        .levels
        .iter()
        .map(|l| {
            let offers: Vec<_> = l.up.offers.iter().map(|o| (o.skill, o.level)).collect();
            (l.up.level, l.up.primary, offers, l.chosen)
        })
        .collect();
    let skill = u8::try_from(known.skill).unwrap();
    assert_eq!(
        levels,
        [
            (2, 1, vec![(skill, reached[0]), (20, reached[1])], Some(1)),
            // A `LevelGained`'s one offer at the level the hero's details hold after it.
            (3, 3, vec![(skill, known.level + 1)], Some(0)),
            (4, 3, Vec::new(), None),
            (5, 3, Vec::new(), None),
            (7, 0, Vec::new(), None),
            (8, 2, Vec::new(), None),
        ]
    );
    assert!(
        played
            .levels
            .iter()
            .all(|l| u16::from(l.up.hero) == details.hero_type)
    );
    // E24 M4 T6 (the reviewer's R2-1, R2-3, R2-4): each visit's walk (the empty walk's none), its
    // hero, what it held, its own level-ups (the walk's and its answers', none after End Turn);
    // each level-up's class the record's rules'.
    assert_eq!((first.walk, second.walk), (0, 1));
    assert_eq!((first.hero, second.hero), (red.id, red.id));
    let hero_type = u8::try_from(details.hero_type).ok();
    assert_eq!((first.hero_type, second.hero_type), (hero_type, hero_type));
    assert_eq!(first.held.mana, details.mana);
    assert_eq!(
        (first.levels.as_slice(), second.levels.as_slice()),
        (&[0][..], &[1, 2][..])
    );
    let class = rules()
        .core()
        .hero_type(h3_kernel::Handle::from_raw(details.hero_type))
        .map(|t| u8::try_from(t.class.index()).unwrap())
        .unwrap();
    assert!(played.levels.iter().all(|l| l.class == class));
    // E24 M5 T9b (design §5.42, `MCL-STUB-19` lifted): the same level-up as its owner's open
    // decision (another human's, asked in the attacker's view) laid out as the record's, no
    // offer taken; none for a hero the observation holds no details of (Blue's in Red's view).
    let decided = h3_protocol::wire::game::LevelUp {
        hero: red.id,
        level: 2,
        primary: PrimarySkill::Defense,
        offers: [known.skill, 20],
        levels: reached,
    };
    let leveled = engine::leveled(&g.observation, rules(), &decided).unwrap();
    assert_eq!(leveled.up, played.levels[0].up);
    assert_eq!((leveled.chosen, leveled.class), (None, class));
    let theirs = h3_protocol::wire::game::LevelUp {
        hero: blue,
        ..decided
    };
    assert_eq!(engine::leveled(&g.observation, rules(), &theirs), None);
    // E24 M7 T6d4 (design-m7 §7.55): a level's event alone as the town screen lays it out: the
    // decision's dialog as the record's, no offer taken; a level given at once with its one
    // offer, taken; none for another event or another player's hero.
    let opened = GameEvent::LevelUpOpened {
        player: 0,
        hero: red.id,
        level: 2,
        primary: PrimarySkill::Defense,
        offers: [known.skill, 20],
        levels: reached,
    };
    let told = engine::told_level(&g.observation, rules(), &opened).unwrap();
    assert_eq!((&told.up, told.chosen), (&played.levels[0].up, None));
    let gained = GameEvent::LevelGained {
        player: 0,
        hero: red.id,
        level: 3,
        primary: PrimarySkill::Knowledge,
        skill: Some(known.skill),
    };
    let told = engine::told_level(&g.observation, rules(), &gained).unwrap();
    assert_eq!((told.up.offers.len(), told.chosen), (1, Some(0)));
    let theirs = GameEvent::LevelGained {
        player: 1,
        hero: blue,
        level: 3,
        primary: PrimarySkill::Knowledge,
        skill: None,
    };
    assert_eq!(engine::told_level(&g.observation, rules(), &theirs), None);
    let other = GameEvent::TurnStarted { player: 0 };
    assert_eq!(engine::told_level(&g.observation, rules(), &other), None);
}

/// The rest of a visit's battle after its winner's level-up (E24 M5 T6e2; E24 M7's review, item 3,
/// design-m7 §7.106): the events after the player's answer the battle's, and the same after the
/// server's default at the level-up's run-out, which comes with no command; not what is told while the
/// level-up stands open, nor after another command.
#[test]
fn a_battle_s_rest_after_a_level_up_answered_or_run_out() {
    use h3_protocol::wire::game::{
        AdventureCommand, Answer, GameCommand, GameEvent, Pos, PrimarySkill, SkillOffer,
    };
    use h3_protocol::wire::{Outcome, Side};
    let g = game();
    let mut heroes = g.observation.adventure.heroes.iter();
    let red = heroes.find(|h| h.owner == 0).unwrap().id;
    let tile = Pos {
        x: 11,
        y: 10,
        level: 0,
    };
    let gold = GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount: 500,
    };
    let level = GameEvent::LevelGained {
        player: 0,
        hero: red,
        level: 2,
        primary: PrimarySkill::Attack,
        skill: Some(22),
    };
    let rest = |then: Vec<ServerMessage>| {
        let mut lines = vec![
            snapshot(&g.observation),
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red,
                    path: vec![tile],
                },
            }),
            events(vec![GameEvent::BattleStarted {
                heroes: [Some(red), None],
                tile,
                hidden: false,
            }]),
            events(vec![
                GameEvent::BattleEnded {
                    heroes: [Some(red), None],
                    result: Outcome::Victory {
                        side: Side::Attacker,
                    },
                },
                GameEvent::LevelUpOpened {
                    player: 0,
                    hero: red,
                    level: 2,
                    primary: PrimarySkill::Attack,
                    offers: [22, 0],
                    levels: [1, 2],
                },
            ]),
        ];
        lines.extend(then);
        let loaded = engine::load(&text(&g.header, &lines), &g.bytes, rules()).unwrap();
        let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
        assert_eq!(played.levels[0].chosen.is_some(), lines.len() > 5);
        let ended = &played.visits[0].battle.as_ref().unwrap().ended;
        ended[2..].to_vec()
    };
    let after = || events(vec![level.clone(), gold.clone()]);
    let answer = accepted(GameCommand::Answer {
        answer: Answer::LevelUp {
            offer: SkillOffer::First,
        },
    });
    let told = [level.clone(), gold.clone()];
    let open = || events(vec![gold.clone()]);
    assert_eq!(rest(vec![answer, after()]), told);
    assert_eq!(rest(vec![open(), after()]), told);
    assert_eq!(rest(vec![open()]), []);
    let turn = accepted(GameCommand::EndTurn {});
    assert_eq!(rest(vec![turn, after()]), []);
}

/// A visit through its army dialog (E24 M4 T6, the reviewer's R2-4: a reward's creatures with no
/// room, GAM-DEC-004): the dialog's commands keep the visit, its close's events (the experience,
/// the level-up) and the level-up's answer are the visit's; a command after the dialog's close
/// ends it.
#[test]
fn a_record_s_visit_through_its_army_dialog() {
    use h3_protocol::wire::game::{
        AdventureCommand, Answer, ArmyStack, Consent, GameCommand, GameEvent, HeroChange, Manage,
        Pos, PrimarySkill, SkillOffer,
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .clone();
    let tactics = accepted(GameCommand::Manage {
        manage: Manage::Tactics {
            hero: red.id,
            on: true,
        },
    });
    let answer = |answer| accepted(GameCommand::Answer { answer });
    let level = |level| GameEvent::LevelGained {
        player: 0,
        hero: red.id,
        level,
        primary: PrimarySkill::Attack,
        skill: None,
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red.id,
                    path: vec![Pos {
                        x: 11,
                        y: 10,
                        level: 0,
                    }],
                },
            }),
            answer(Answer::Offer {
                consent: Consent::Accept,
            }),
            events(vec![GameEvent::ArmyDialogOpened {
                player: 0,
                hero: red.id,
                stack: ArmyStack {
                    slot: 0,
                    creature: 18,
                    count: 10,
                },
            }]),
            tactics.clone(),
            answer(Answer::Close {}),
            events(vec![
                GameEvent::DecisionClosed { player: 0 },
                GameEvent::HeroChanged {
                    player: 0,
                    hero: red.id,
                    change: HeroChange::GainExperience { amount: 1000 },
                },
                level(2),
            ]),
            answer(Answer::LevelUp {
                offer: SkillOffer::First,
            }),
            // The dialog closed: a management command ends the visit.
            tactics,
            events(vec![level(3)]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let [visit] = &played.visits[..] else {
        panic!("one visit: {:?}", played.visits);
    };
    let answers: Vec<Answer> = visit.answers.iter().map(|(a, _)| *a).collect();
    assert_eq!(
        answers,
        [
            Answer::Offer {
                consent: Consent::Accept
            },
            Answer::Close {},
            Answer::LevelUp {
                offer: SkillOffer::First
            },
        ]
    );
    assert_eq!(visit.answers[1].1.len(), 3);
    assert_eq!(visit.levels, [0]);
    assert_eq!(played.levels.len(), 2);
}

/// Another player's turn in a record (E24 M4 T4c, design §5.16): Blue's steps by hero, a boat
/// boarded and left, a step out of sight; Purple's turn with none seen no turn; a town's command
/// no walk.
#[test]
fn a_record_s_other_players_turns() {
    use h3_map_view::engine::{Command, OtherEnd, OtherStep};
    use h3_map_view::live::{Facing, LiveBoat};
    use h3_map_view::timeline::Sea;
    use h3_protocol::wire::game::{AdventureEvent, GameCommand, GameEvent, Pos, TownCommand};
    let g = game();
    // The pile's and the monster's types (E24 L6: each dissolved with its sound).
    let type_at = |x, y| {
        g.observation
            .adventure
            .objects
            .iter()
            .find(|o| (o.anchor.x, o.anchor.y) == (x, y))
            .unwrap()
            .object_type
    };
    let (pile, monster) = (type_at(13, 12), type_at(10, 13));
    let fades = [pile, monster].map(|of| engine::fade(rules(), of));
    assert_eq!(fades, [Fade::Pickup, Fade::Killfade]);
    let hero = |owner| {
        g.observation
            .adventure
            .heroes
            .iter()
            .find(|h| h.owner == owner)
            .unwrap()
            .id
    };
    let (red, blue) = (hero(0), hero(1));
    let pos = |x, y| Pos { x, y, level: 0 };
    let event = |event| GameEvent::Adventure { event };
    let step = |hero, from: Option<Pos>, to: Option<Pos>| {
        event(AdventureEvent::HeroStepped {
            hero,
            from,
            to,
            points: None,
            unseen: None,
        })
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            accepted(GameCommand::Town {
                command: TownCommand::Build {
                    town: 0,
                    building: 0,
                },
            }),
            accepted(GameCommand::EndTurn {}),
            events(vec![
                GameEvent::TurnEnded { player: 0 },
                GameEvent::TurnStarted { player: 1 },
            ]),
            events(vec![
                step(blue, Some(pos(12, 10)), Some(pos(12, 9))),
                event(AdventureEvent::Boarded {
                    hero: blue,
                    boat: 1,
                    at: pos(12, 9),
                }),
                step(blue, Some(pos(12, 9)), Some(pos(12, 8))),
                event(AdventureEvent::Landed {
                    hero: blue,
                    boat: 1,
                    at: pos(12, 8),
                    facing: 0,
                }),
                // A boat of a hero not walking: nothing.
                event(AdventureEvent::Boarded {
                    hero: red,
                    boat: 0,
                    at: pos(1, 1),
                }),
                step(red, Some(pos(10, 10)), Some(pos(10, 9))),
                half_seen(step(blue, Some(pos(12, 8)), Some(pos(12, 7))), StepEnd::To),
                // An object it takes, then another of its events: nothing of a walk.
                event(AdventureEvent::ObjectRemoved {
                    object_type: pile,
                    anchor: pos(13, 12),
                }),
                event(AdventureEvent::MovementChanged {
                    hero: blue,
                    movement: 0,
                    max_movement: 1500,
                    can_move: false,
                }),
            ]),
            // E24 M4 T6 (R1-3, R1-5): Blue's next command, the same hero walking on: a move of
            // its own; the monster it beats off the map, the sawmill flagged, Red's hero lost;
            // then a command with no step taking an object (an end of its own: E24 M8 T9).
            events(vec![
                half_seen(
                    step(blue, Some(pos(12, 7)), Some(pos(12, 6))),
                    StepEnd::From,
                ),
                event(AdventureEvent::ObjectRemoved {
                    object_type: monster,
                    anchor: pos(10, 13),
                }),
                event(AdventureEvent::ObjectFlagged {
                    object_type: 0,
                    anchor: pos(6, 10),
                    owner: 1,
                }),
                event(AdventureEvent::HeroRemoved {
                    hero: red,
                    pos: pos(10, 9),
                }),
            ]),
            events(vec![event(AdventureEvent::ObjectRemoved {
                object_type: pile,
                anchor: pos(14, 10),
            })]),
            events(vec![
                GameEvent::TurnEnded { player: 1 },
                GameEvent::TurnStarted { player: 2 },
                // Purple's: an object taken with no step (E24 M4 T4c2, MCL-Q46: off the map as
                // the next turn table starts), one off the map's positions (nothing) and a
                // landing with no walk (nothing).
                event(AdventureEvent::ObjectRemoved {
                    object_type: pile,
                    anchor: pos(13, 12),
                }),
                event(AdventureEvent::ObjectRemoved {
                    object_type: 79,
                    anchor: pos(300, 12),
                }),
                event(AdventureEvent::ObjectFlagged {
                    object_type: 53,
                    anchor: pos(300, 12),
                    owner: 2,
                }),
                event(AdventureEvent::Landed {
                    hero: blue,
                    boat: 1,
                    at: pos(12, 8),
                    facing: 0,
                }),
            ]),
            events(vec![
                GameEvent::TurnEnded { player: 2 },
                GameEvent::DayStarted { day: 2 },
                GameEvent::TurnStarted { player: 0 },
            ]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    assert_eq!(played.commands, [Command::Other, Command::EndTurn]);
    let [other] = &played.others[..] else {
        panic!("one other turn: {:?}", played.others);
    };
    let tile = |x, y| h3_map::model::Pos { x, y, z: 0 };
    assert_eq!((other.player, other.turn, other.walks.len()), (1, 0, 3));
    let seen = |from, to: Option<u8>, sea| OtherStep {
        from: Some(tile(12, from)),
        to: to.map(|y| tile(12, y)),
        unseen: None,
        sea,
        facing: None,
    };
    assert_eq!(other.walks[0].hero, blue);
    assert_eq!(
        other.walks[0].steps,
        [
            seen(10, Some(9), Some(Sea::Board(1))),
            seen(
                9,
                Some(8),
                Some(Sea::Land(LiveBoat {
                    at: tile(12, 8),
                    kind: 1,
                    facing: Facing::ALL[0],
                }))
            ),
        ]
    );
    assert_eq!(other.walks[1].hero, red);
    assert_eq!(
        other.walks[2].steps,
        [
            // Out of the viewer's sight and into it again (E24 L6, MCL-Q44 (a)).
            OtherStep {
                unseen: Some(StepEnd::To),
                ..seen(8, Some(7), None)
            },
            OtherStep {
                unseen: Some(StepEnd::From),
                ..seen(7, Some(6), None)
            },
        ]
    );
    // Its two moves (R1-3): the pile after the first, the second's changes after it (R1-5); then
    // the command without a step, an end of its own at its place (E24 M8 T9).
    assert_eq!(
        other.walks[2].ends,
        [
            OtherEnd {
                after: 1,
                taken: vec![(tile(13, 12), Fade::Pickup)],
                message: Some(51),
                ..OtherEnd::default()
            },
            OtherEnd {
                after: 2,
                taken: vec![(tile(10, 13), Fade::Killfade)],
                flagged: vec![(tile(6, 10), 1)],
                lost: vec![red],
                message: Some(51),
                ..OtherEnd::default()
            },
            OtherEnd {
                after: 2,
                removed: vec![tile(14, 10)],
                message: Some(51),
                ..OtherEnd::default()
            },
        ]
    );
    assert_eq!(
        other.walks[0].ends,
        [OtherEnd {
            after: 2,
            message: Some(51),
            ..OtherEnd::default()
        }]
    );
    assert!(!other.open && !played.waits);
    // Blue's turn's table, then Red's day 2: kind 5 for Blue, its two walking heroes, no points.
    assert_eq!(played.turns.len(), 2);
    let t = table(&played.turns[0]);
    assert_eq!(t["player"].as_integer(), Some(1));
    let status = table(&t["status"]);
    assert_eq!(
        ["kind", "crest", "sand", "glass", "value"].map(|k| status[k].as_integer()),
        [Some(5), Some(1), Some(0), Some(0), Some(1000)]
    );
    let kingdom = table(&t["kingdom"]);
    assert_eq!(kingdom["heroes"].as_array().unwrap().len(), 2);
    assert_eq!(numbers(&kingdom["selected"]), [1, 0]);
    assert_eq!(table(&played.turns[1])["player"].as_integer(), Some(0));
    // Purple's pickup in a turn with nothing in sight: given to Red's day 2's table, the table
    // after it (R1-6).
    let [(1, between)] = &played.between[..] else {
        panic!("one table's changes: {:?}", played.between);
    };
    assert_eq!(between.removed, [tile(13, 12)]);
    assert!(between.taken.is_empty());
    // The window before it Purple's, whose turn began last, not Blue's seen (E24 M7, design-m7
    // §7.107).
    let purple = &g.observation.players[2];
    let window = h3_map_view::turn::window(purple.colour, purple.human);
    assert_eq!(played.before, [(1, window)]);
    // Red's list at each table (R1-4): its hero lost in Blue's turn, gone from both.
    assert_eq!(played.lists, [Vec::<u16>::new(), Vec::new()]);
}

#[test]
fn a_computer_s_turn_is_read_with_what_this_machine_s_host_shows_of_it() {
    // E24 L6 (design-last §9.61): the hourglass's levels and the heroes whose turn comes, by the
    // messages they go with. What a hero chosen in sight takes with no step is his; after one the
    // viewer does not see, nobody's; one whose look nobody told is as not seen.
    use h3_map_view::engine::{HostTurn, OtherEnd, OtherWalk};
    use h3_protocol::wire::game::{AdventureEvent, GameCommand, GameEvent, Pos};
    let g = game();
    let objects = &g.observation.adventure.objects;
    let pile = (objects.iter())
        .find(|o| (o.anchor.x, o.anchor.y) == (13, 12))
        .unwrap()
        .object_type;
    let heroes = &g.observation.adventure.heroes;
    let blue = heroes.iter().find(|h| h.owner == 1).unwrap().id;
    let pos = |x, y| Pos { x, y, level: 0 };
    let event = |event| GameEvent::Adventure { event };
    let takes = |x, y| {
        event(AdventureEvent::ObjectRemoved {
            object_type: pile,
            anchor: pos(x, y),
        })
    };
    let step = |from, to| {
        event(AdventureEvent::HeroStepped {
            hero: blue,
            from: Some(from),
            to: Some(to),
            points: None,
            unseen: None,
        })
    };
    let turned = event(AdventureEvent::HeroTurned {
        hero: blue,
        facing: 2,
    });
    let begins = events(vec![
        GameEvent::TurnEnded { player: 0 },
        GameEvent::TurnStarted { player: 1 },
    ]);
    let ends = events(vec![
        GameEvent::TurnEnded { player: 1 },
        GameEvent::DayStarted { day: 2 },
        GameEvent::TurnStarted { player: 0 },
    ]);
    let played = |commands: Vec<Vec<GameEvent>>, shown: Option<&[HostTurn]>| {
        let mut messages = vec![
            snapshot(&g.observation),
            accepted(GameCommand::EndTurn {}),
            begins.clone(),
        ];
        // Each command's message by its place.
        let numbered = |(n, events)| ServerMessage::GameEvents { n, events };
        messages.extend((60..).zip(commands).map(numbered));
        messages.push(ends.clone());
        let record = engine::parse(&text(&g.header, &messages)).unwrap();
        let live = shown.map(|turns| engine::Live {
            turns: turns.to_vec(),
            ..engine::Live::default()
        });
        let loaded = match live {
            Some(live) => engine::live_on_file(record, &g.bytes, rules(), live),
            None => engine::check(record, &g.bytes, rules()),
        };
        let played = engine::played(&loaded.unwrap(), Art::File(&g.art), rules(), &templates());
        let mut others = played.unwrap().others;
        assert_eq!(others.len(), 1);
        others.remove(0).walks
    };
    let tile = |x, y| h3_map::model::Pos { x, y, z: 0 };
    let end = |message, taken: &[_], removed: &[_]| OtherEnd {
        message: Some(message),
        taken: taken.iter().map(|&at| (at, Fade::Pickup)).collect(),
        removed: removed.to_vec(),
        ..OtherEnd::default()
    };
    let shown = [
        HostTurn {
            n: 60,
            glass: Some(3),
            chosen: vec![Some(blue)],
            steps: Vec::new(),
            garrison: false,
        },
        HostTurn {
            n: 61,
            glass: Some(4),
            chosen: vec![None],
            steps: Vec::new(),
            garrison: false,
        },
        HostTurn {
            n: 62,
            glass: None,
            chosen: vec![Some(blue + 50), Some(blue)],
            steps: vec![(tile(12, 8), 5)],
            garrison: false,
        },
    ];
    let commands = vec![
        vec![takes(13, 12)],
        vec![takes(14, 10)],
        vec![step(pos(12, 10), pos(12, 9)), step(pos(12, 9), pos(12, 8))],
    ];
    let walks = played(commands.clone(), Some(&shown));
    let [before, still, walks_on] = &walks[..] else {
        panic!("{walks:?}");
    };
    // The level told before any hero's turn in sight: a walk of none.
    assert!(before.bare() && !before.chosen);
    assert_eq!(before.glass, [(0, 3)]);
    let expected = OtherWalk {
        hero: blue,
        ends: vec![end(60, &[tile(13, 12)], &[]), end(61, &[], &[tile(14, 10)])],
        chosen: true,
        glass: vec![(0, 4)],
        ..OtherWalk::default()
    };
    assert_eq!(*still, expected);
    assert_eq!((walks_on.hero, walks_on.chosen), (blue, true));
    assert_eq!(walks_on.steps.len(), 2);
    assert_eq!(walks_on.glass, [(2, 5)]);
    // One come into sight since the view's start (`HeroSighted`) is chosen with its look.
    let (stranger, look) = (blue + 60, g.observation.heroes[0].hero_type + 1);
    let sighted = event(AdventureEvent::HeroSighted {
        hero: stranger,
        hero_type: Some(look),
        owner: 1,
        pos: pos(12, 9),
        boat: None,
        facing: 3,
    });
    let chosen = [HostTurn {
        n: 61,
        chosen: vec![Some(stranger)],
        ..HostTurn::default()
    }];
    let sighted_again = sighted.clone();
    let walks = played(vec![vec![sighted], vec![takes(13, 12)]], Some(&chosen));
    let theirs = walks.last().unwrap();
    assert_eq!((theirs.hero, theirs.chosen), (stranger, true));
    let came = theirs.came.unwrap();
    assert_eq!((u16::from(came.id), came.hero.at), (look, tile(12, 9)));
    assert_eq!(theirs.ends[0].taken, [(tile(13, 12), Fade::Pickup)]);
    // A hero who goes into his town's garrison, or changes places with the one there (R-l6-1): told as
    // one who leaves the map, gone with what the command told, at once; one lost is the end's, for its
    // dissolve; so is every one of a player out of the game.
    let leaves = event(AdventureEvent::HeroRemoved {
        hero: blue,
        pos: pos(12, 10),
    });
    let of = |hero: u16| {
        let info = g.observation.heroes.iter().find(|h| h.id == hero);
        u8::try_from(info.unwrap().hero_type).unwrap()
    };
    let into = [HostTurn {
        n: 60,
        garrison: true,
        ..HostTurn::default()
    }];
    let out = GameEvent::PlayerDefeated {
        player: 1,
        why: h3_protocol::wire::game::DefeatReason::NoHeroNoTown,
    };
    let walked = vec![step(pos(12, 10), pos(12, 9))];
    for (first, shown, hidden) in [
        (vec![leaves.clone()], &into[..], true),
        (vec![leaves.clone(), sighted_again.clone()], &into[..], true),
        (vec![leaves.clone()], &[][..], false),
        (vec![out, leaves], &[][..], true),
    ] {
        let walks = played(vec![first, walked.clone()], Some(shown));
        let end = &walks[0].ends[0];
        let (gone, dissolved) = (&end.told.lost, &end.lost);
        let expected = if hidden {
            (vec![of(blue)], Vec::new())
        } else {
            (Vec::new(), vec![blue])
        };
        assert_eq!((gone.clone(), dissolved.clone()), expected);
        assert!(end.gone.is_empty());
    }
    // A server's view is told none of it: what is taken with no step is nobody's.
    let walks = played(commands, Some(&[]));
    assert!(walks[0].bare() && walks.iter().all(|w| !w.chosen && w.glass.is_empty()));
    assert!(walks[0].ends.iter().all(|end| end.taken.is_empty()));
    // One of the start's come into sight again walks with his look now (R-l6-2): what stands of him on
    // the map is another one by then, or another player's.
    let again = event(AdventureEvent::HeroSighted {
        hero: blue,
        hero_type: None,
        owner: 1,
        pos: pos(12, 9),
        boat: Some(1),
        facing: 3,
    });
    let commands = vec![
        vec![step(pos(12, 10), pos(12, 9))],
        vec![again, step(pos(12, 9), pos(12, 8))],
        vec![takes(13, 12)],
    ];
    let chosen = [HostTurn {
        n: 62,
        chosen: vec![Some(blue)],
        ..HostTurn::default()
    }];
    let walks = played(commands, Some(&chosen));
    assert_eq!((walks[0].hero, walks[0].came), (blue, None));
    let came = walks[1].came.unwrap();
    assert_eq!((walks[1].hero, came.id), (blue, of(blue)));
    assert_eq!((came.hero.at, came.hero.owner), (tile(12, 9), 1));
    // A record on its own: a hero that turned to what it takes from beside (`HeroTurned`), in that
    // command alone; again one that turned last or walked.
    let commands = vec![
        vec![turned.clone(), takes(13, 12)],
        vec![takes(14, 10)],
        vec![turned.clone(), takes(13, 12)],
        vec![step(pos(12, 10), pos(12, 9)), turned],
    ];
    let walks = played(commands, None);
    let [walk] = &walks[..] else {
        panic!("{walks:?}");
    };
    assert_eq!((walk.hero, walk.chosen, walk.steps.len()), (blue, true, 1));
    // One nobody told of that turns takes nothing: nobody's.
    let unknown = event(AdventureEvent::HeroTurned {
        hero: stranger,
        facing: 2,
    });
    let commands = vec![
        vec![unknown, takes(13, 12)],
        vec![step(pos(12, 10), pos(12, 9))],
    ];
    let walks = played(commands, None);
    assert!(walks[0].bare() && walks.iter().all(|w| !w.chosen));
    let mut ends = walks.iter().flat_map(|w| &w.ends);
    assert!(ends.all(|end| end.taken.is_empty()));
    assert_eq!(walks[0].ends[0].removed, [tile(13, 12)]);
    // Each turn comes with the hero's look, facing what it takes (E24 M8 T10).
    let looks = |end: &OtherEnd| -> Vec<_> {
        let heroes = end.told.heroes.iter();
        heroes.map(|h| (h.hero.at, h.hero.facing)).collect()
    };
    let faces = vec![(tile(12, 10), h3_map_view::live::Facing::Right)];
    let told: Vec<_> = walk.ends[..3].iter().map(looks).collect();
    assert_eq!(told, [faces.clone(), Vec::new(), faces]);
    let ends = walk.ends[..3].iter().map(|end| OtherEnd {
        told: Default::default(),
        ..end.clone()
    });
    assert_eq!(
        ends.collect::<Vec<_>>(),
        [
            end(60, &[tile(13, 12)], &[]),
            end(61, &[], &[tile(14, 10)]),
            end(62, &[tile(13, 12)], &[]),
        ]
    );
}

#[test]
fn a_record_s_heroes_come_into_sight_in_another_player_s_turn() {
    // E24 M8 T5b3 (design-m8 §8.21, MCL-Q53 (a); `MCL-STUB-34` lifted): a hero another player's
    // turn brings into sight (`HeroSighted`, protocol v104) walks with its look as it came, on
    // the tile it came into sight on, its next command's steps a move of the same walk and its
    // loss by its type; one lost in a command without a step lost by its type before the next
    // table; one whose type the record does not tell still left out (MCL-Q53 (c)).
    use h3_map_view::engine::{OtherEnd, OtherStep};
    use h3_map_view::live::{Facing, LiveHero};
    use h3_map_view::timeline::{Sea, SeenHero};
    use h3_protocol::wire::game::{AdventureEvent, GameCommand, GameEvent, Pos};
    let g = game();
    let info = g.observation.heroes[0].clone();
    let pos = |x, y| Pos { x, y, level: 0 };
    let event = |event| GameEvent::Adventure { event };
    let step = |hero, from: Option<Pos>, to: Option<Pos>| {
        event(AdventureEvent::HeroStepped {
            hero,
            from,
            to,
            points: None,
            unseen: None,
        })
    };
    let sighted = |hero, hero_type: Option<u16>, at| {
        event(AdventureEvent::HeroSighted {
            hero,
            hero_type,
            owner: 1,
            pos: at,
            boat: None,
            facing: 3,
        })
    };
    let removed = |hero, at| event(AdventureEvent::HeroRemoved { hero, pos: at });
    let (walker, other) = (info.hero_type, info.hero_type + 1);
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            accepted(GameCommand::EndTurn {}),
            events(vec![
                GameEvent::TurnEnded { player: 0 },
                GameEvent::TurnStarted { player: 1 },
            ]),
            events(vec![
                sighted(99, Some(walker), pos(12, 9)),
                half_seen(step(99, Some(pos(12, 10)), Some(pos(12, 9))), StepEnd::From),
                step(99, Some(pos(12, 9)), Some(pos(12, 8))),
                sighted(98, None, pos(14, 9)),
                half_seen(step(98, Some(pos(14, 10)), Some(pos(14, 9))), StepEnd::From),
            ]),
            events(vec![
                step(99, Some(pos(12, 8)), Some(pos(12, 7))),
                removed(99, pos(12, 7)),
            ]),
            events(vec![
                sighted(97, Some(other), pos(14, 10)),
                half_seen(
                    step(97, Some(pos(14, 11)), Some(pos(14, 10))),
                    StepEnd::From,
                ),
            ]),
            events(vec![removed(97, pos(14, 10))]),
            events(vec![
                GameEvent::TurnEnded { player: 1 },
                GameEvent::DayStarted { day: 2 },
                GameEvent::TurnStarted { player: 0 },
            ]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let [turn] = &played.others[..] else {
        panic!("one other turn: {:?}", played.others);
    };
    let tile = |x, y| h3_map::model::Pos { x, y, z: 0 };
    let blue = g.observation.players[1].colour;
    let look = |hero_type: u16, at| {
        let record = rules()
            .core()
            .hero_type(h3_kernel::Handle::from_raw(hero_type))
            .unwrap();
        let id = u8::try_from(hero_type).unwrap();
        SeenHero {
            hero: LiveHero {
                at,
                class: u8::try_from(record.class.index()).unwrap(),
                owner: blue,
                facing: Facing::ALL[3],
                boat: None,
            },
            id,
            own_name: g.art.hero_names.contains_key(&id),
        }
    };
    let walked = |from: Option<(u8, u8)>, to: (u8, u8)| OtherStep {
        from: from.map(|(x, y)| tile(x, y)),
        to: Some(tile(to.0, to.1)),
        unseen: None,
        sea: None,
        facing: None,
    };
    // 99's walk: two moves, its loss by its type; 98 (no type told) left out; 97's walk.
    let [first, second] = &turn.walks[..] else {
        panic!("two walks: {:?}", turn.walks);
    };
    assert_eq!(
        (first.hero, first.came),
        (99, Some(look(walker, tile(12, 9))))
    );
    assert_eq!(
        first.steps,
        [
            // Into sight on land as it was told (E24 M8 T9, R3-6).
            // and facing as told there (E24 M8 T10).
            OtherStep {
                sea: Some(Sea::Seen(None)),
                facing: Some(Facing::ALL[3]),
                unseen: Some(StepEnd::From),
                ..walked(Some((12, 10)), (12, 9))
            },
            walked(Some((12, 9)), (12, 8)),
            walked(Some((12, 8)), (12, 7)),
        ]
    );
    let gone = u8::try_from(walker).unwrap();
    assert_eq!(
        first.ends,
        [
            OtherEnd {
                after: 2,
                message: Some(51),
                ..OtherEnd::default()
            },
            OtherEnd {
                after: 3,
                gone: vec![gone],
                message: Some(51),
                ..OtherEnd::default()
            },
        ]
    );
    assert_eq!(
        (second.hero, second.came),
        (97, Some(look(other, tile(14, 10))))
    );
    // 97 lost without a step: by its type at its place in the turn, an end of its own (E24 M8
    // T9; before as Red's day 2 started).
    let [_, aside] = &second.ends[..] else {
        panic!("its move's end and one aside: {:?}", second.ends);
    };
    assert_eq!(aside.gone, [u8::try_from(other).unwrap()]);
    assert!(aside.after == 1 && aside.lost.is_empty() && played.between.is_empty());
}

#[test]
fn a_record_s_battles_the_viewer_defends() {
    // E24 M5 T6c (design §5.34): a `BattleStarted` in another player's turn is a battle the
    // viewer defends, its attacker's colour, its tile and its defending hero; its end's winner,
    // the heroes it takes off (by their tiles), the objects it flags (a town taken, a garrison)
    // and the viewer's level-ups after it; since E24 M8 T6b1 its place in its attacker's walk
    // (the turn's last walk, its hero's; its moves before it) and its turn's table.
    use h3_map_view::engine::Defended;
    use h3_protocol::wire::game::{
        AdventureEvent, Answer, GameCommand, GameEvent, Pos, PrimarySkill, SkillOffer,
    };
    use h3_protocol::wire::{Outcome, Side};
    let g = game();
    let hero = |owner| {
        g.observation
            .adventure
            .heroes
            .iter()
            .find(|h| h.owner == owner)
            .unwrap()
            .id
    };
    let (red, blue) = (hero(0), hero(1));
    let pos = |x, y| Pos { x, y, level: 0 };
    let event = |event| GameEvent::Adventure { event };
    let step = |hero, from: Option<Pos>, to: Option<Pos>| {
        event(AdventureEvent::HeroStepped {
            hero,
            from,
            to,
            points: None,
            unseen: None,
        })
    };
    let ended = |side| GameEvent::BattleEnded {
        heroes: [Some(blue), Some(red)],
        result: Outcome::Victory { side },
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            // In the viewer's own turn, with no walk and no answer: none.
            events(vec![GameEvent::BattleStarted {
                heroes: [Some(red), None],
                tile: pos(11, 10),
                hidden: false,
            }]),
            accepted(GameCommand::EndTurn {}),
            events(vec![
                GameEvent::TurnEnded { player: 0 },
                GameEvent::TurnStarted { player: 1 },
            ]),
            // E24 M8 T6b1: its attacker's walk in sight, two moves, the battle after the second
            // (none of another hero's walk's).
            events(vec![step(blue, Some(pos(13, 10)), Some(pos(12, 10)))]),
            events(vec![
                step(blue, Some(pos(12, 10)), Some(pos(11, 10))),
                GameEvent::BattleStarted {
                    heroes: [Some(blue), Some(red)],
                    tile: pos(10, 10),
                    hidden: false,
                },
            ]),
            // A batch of it without its end.
            events(vec![event(AdventureEvent::MovementChanged {
                hero: blue,
                movement: 0,
                max_movement: 1500,
                can_move: false,
            })]),
            events(vec![
                ended(Side::Attacker),
                event(AdventureEvent::HeroRemoved {
                    hero: blue,
                    pos: pos(12, 10),
                }),
                event(AdventureEvent::TownCaptured {
                    town: 0,
                    anchor: pos(6, 10),
                    owner: 1,
                }),
                event(AdventureEvent::ObjectFlagged {
                    object_type: 33,
                    anchor: pos(300, 10),
                    owner: 1,
                }),
                event(AdventureEvent::HeroRemoved {
                    hero: blue,
                    pos: pos(300, 10),
                }),
                event(AdventureEvent::TilesRevealed {
                    object_type: 0,
                    count: 0,
                }),
            ]),
            // A garrison's (no defending hero), won by the viewer: its hero's level-up.
            events(vec![GameEvent::BattleStarted {
                heroes: [Some(blue), None],
                tile: pos(300, 10),
                hidden: false,
            }]),
            events(vec![
                ended(Side::Defender),
                event(AdventureEvent::ObjectFlagged {
                    object_type: 33,
                    anchor: pos(6, 10),
                    owner: 0,
                }),
                GameEvent::LevelUpOpened {
                    player: 0,
                    hero: red,
                    level: 2,
                    primary: PrimarySkill::Attack,
                    offers: [22, 0],
                    levels: [1, 2],
                },
            ]),
            accepted(GameCommand::Answer {
                answer: Answer::LevelUp {
                    offer: SkillOffer::First,
                },
            }),
            events(vec![GameEvent::LevelGained {
                player: 0,
                hero: red,
                level: 2,
                primary: PrimarySkill::Attack,
                skill: Some(22),
            }]),
            // One the record does not end, another hero's walk the last before it.
            events(vec![step(red, Some(pos(20, 10)), Some(pos(21, 10)))]),
            events(vec![GameEvent::BattleStarted {
                heroes: [Some(blue), Some(red)],
                tile: pos(10, 10),
                hidden: false,
            }]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let tile = |x, y| h3_map::model::Pos { x, y, z: 0 };
    assert_eq!(
        played.defended,
        [
            Defended {
                player: 1,
                started: 51,
                tile: Some(tile(10, 10)),
                hero: Some(red),
                winner: Some(0),
                lost: vec![tile(12, 10)],
                flagged: vec![(tile(6, 10), 1)],
                levels: Vec::new(),
                walk: 0,
                moves: 2,
                turn: 0,
                hidden: false,
            },
            Defended {
                player: 1,
                started: 51,
                tile: None,
                hero: None,
                winner: Some(1),
                lost: Vec::new(),
                flagged: vec![(tile(6, 10), 0)],
                levels: vec![0],
                walk: 0,
                // What the first's end told of the map is an end of its own (E24 M8 T9).
                moves: 3,
                turn: 0,
                hidden: false,
            },
            Defended {
                player: 1,
                started: 51,
                tile: Some(tile(10, 10)),
                hero: Some(red),
                winner: None,
                lost: Vec::new(),
                flagged: Vec::new(),
                levels: Vec::new(),
                // A walk of no hero behind the other's (E24 M8 T8a).
                walk: 2,
                moves: 0,
                turn: 0,
                hidden: false,
            },
        ]
    );
    assert_eq!(played.levels[0].chosen, Some(0));
    let bare: Vec<bool> = (played.others[0].walks.iter()).map(|w| w.bare()).collect();
    assert_eq!(bare, [false, false, true]);
}

#[test]
fn an_attack_with_no_walk_of_its_hero_s_in_sight_lies_on_one_of_no_hero() {
    // E24 M8 T8a (design-m8 §8.50 step 5, `MCL-STUB-39` lifted): another player's hero attacks the
    // viewer's from beside after another hero of its walked, and one the viewer never saw (MCL-Q53
    // (c)) attacks at a turn's start: each battle lies on a walk of no hero, what its end tells on
    // the map after it; the attacker's walk on is a new one. The second's turn, with no step in
    // sight, is told all the same.
    use h3_protocol::wire::game::{AdventureEvent, GameCommand, GameEvent, Pos};
    use h3_protocol::wire::{Outcome, Side};
    let g = game();
    let hero = |owner| {
        let mut heroes = g.observation.adventure.heroes.iter();
        heroes.find(|h| h.owner == owner).unwrap().id
    };
    let (red, blue) = (hero(0), hero(1));
    let pos = |x, y| Pos { x, y, level: 0 };
    let event = |event| GameEvent::Adventure { event };
    let step = |hero, from, to| {
        event(AdventureEvent::HeroStepped {
            hero,
            from: Some(from),
            to: Some(to),
            points: None,
            unseen: None,
        })
    };
    let started = |attacker| GameEvent::BattleStarted {
        heroes: [Some(attacker), Some(red)],
        tile: pos(10, 10),
        hidden: false,
    };
    let ended = |attacker| GameEvent::BattleEnded {
        heroes: [Some(attacker), Some(red)],
        result: Outcome::Victory {
            side: Side::Defender,
        },
    };
    let flagged = event(AdventureEvent::ObjectFlagged {
        object_type: 53,
        anchor: pos(6, 10),
        owner: 1,
    });
    let passes = |from, to| {
        let ended = GameEvent::TurnEnded { player: from };
        events(vec![ended, GameEvent::TurnStarted { player: to }])
    };
    let messages = [
        snapshot(&g.observation),
        accepted(GameCommand::EndTurn {}),
        passes(0, 1),
        events(vec![step(blue, pos(12, 10), pos(11, 10))]),
        // The viewer's own as the hero that walked last: any other's.
        events(vec![step(red, pos(20, 10), pos(21, 10))]),
        events(vec![started(blue)]),
        events(vec![ended(blue)]),
        events(vec![flagged.clone()]),
        events(vec![step(blue, pos(11, 10), pos(11, 9))]),
        passes(1, 2),
        events(vec![started(900)]),
        events(vec![ended(900)]),
        passes(2, 0),
    ];
    let record = text(&g.header, &messages);
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let [first, second] = &played.others[..] else {
        panic!("two others' turns: {:?}", played.others);
    };
    let laid: Vec<_> = (played.defended.iter())
        .map(|d| (d.turn, d.walk, d.moves, d.winner))
        .collect();
    let won = Some(1);
    assert_eq!(laid, [(first.turn, 2, 0, won), (second.turn, 0, 0, won)]);
    let walkers: Vec<(bool, u16)> = (first.walks.iter()).map(|w| (w.bare(), w.hero)).collect();
    let none = (true, u16::MAX);
    assert_eq!(walkers, [(false, blue), (false, red), none, (false, blue)]);
    assert_eq!(first.walks[2].ends.len(), 1);
    assert_eq!((second.walks.len(), second.open), (1, false));
    assert!(second.walks[0].bare());
    // As the timeline takes them: no hero, nothing seen of it.
    let ids = [(blue, 1), (red, 0)];
    let steps = h3_map_view::turn::record_walks(second, &ids, &[], &|_| None).unwrap();
    assert!(steps[0].bare());
}

#[test]
fn what_a_visit_s_events_mark() {
    // E24 M5 T10d (`MCL-STUB-23` narrowed): a find marks its object unless its visit gave
    // nothing, or where an event marks it; its kind known by `KindKnown`; a question's none.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{Answered, Told, marks};
    use h3_map_view::finds::{Find, Gain};
    use h3_map_view::hover::Marks;
    use h3_protocol::wire::game::{AdventureEvent, GameEvent, NothingWhy, Pos};
    let anchor = Pos {
        x: 5,
        y: 4,
        level: 0,
    };
    let adventure = |event| GameEvent::Adventure { event };
    let nothing = adventure(AdventureEvent::NothingGained {
        hero: 0,
        object_type: 1,
        anchor,
        why: NothingWhy::Full,
    });
    let timed = adventure(AdventureEvent::TimedMarkChanged {
        hero: 0,
        object_type: 1,
        held: true,
    });
    let dropped = adventure(AdventureEvent::TimedMarkChanged {
        hero: 0,
        object_type: 1,
        held: false,
    });
    let marked = adventure(AdventureEvent::ObjectMarked {
        object_type: 1,
        anchor,
    });
    let kind = adventure(AdventureEvent::KindKnown { object_type: 1 });
    let find = Told::Find {
        find: Find::Primary {
            skill: 1,
            visited: false,
        },
        gain: Gain::default(),
        taken: false,
        flag: None,
    };
    let visited = Marks {
        visited: true,
        known: false,
    };
    // A gain (the once-per-hero objects' marks come with none): marked.
    assert_eq!(marks(&find, &[]), visited);
    // Nothing given: not marked, but where an event marks it (a Windmill emptied after its mark).
    assert_eq!(
        marks(&find, std::slice::from_ref(&nothing)),
        Marks::default()
    );
    assert_eq!(marks(&find, &[nothing.clone(), dropped]), Marks::default());
    assert_eq!(marks(&find, &[nothing.clone(), timed]), visited);
    assert_eq!(
        marks(&find, &[marked, nothing, kind.clone()]),
        Marks {
            visited: true,
            known: true
        }
    );
    // A question: its kind alone.
    let ask = Told::Ask {
        ask: Ask::Text(String::new()),
        answered: Answered::Open,
        flag: None,
    };
    assert_eq!(
        marks(&ask, &[kind]),
        Marks {
            visited: false,
            known: true
        }
    );
}

#[test]
fn what_a_record_s_visits_tell() {
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_map_view::finds::{Find, Gain};
    use h3_protocol::wire::game::{
        AdventureEvent, Answer, ArenaChoice, ChestChoice, Consent, GameEvent, HeroChange,
        NothingWhy, Pos, SchoolChoice,
    };
    let anchor = Pos {
        x: 5,
        y: 4,
        level: 0,
    };
    let adventure = |event| GameEvent::Adventure { event };
    let visited = adventure(AdventureEvent::NothingGained {
        hero: 0,
        object_type: 1,
        anchor,
        why: NothingWhy::Visited,
    });
    let full = adventure(AdventureEvent::NothingGained {
        hero: 0,
        object_type: 1,
        anchor,
        why: NothingWhy::Full,
    });
    let removed = adventure(AdventureEvent::ObjectRemoved {
        object_type: 1,
        anchor,
    });
    let emptied = adventure(AdventureEvent::ObjectEmpty {
        object_type: 1,
        anchor,
    });
    let mark = |held| {
        adventure(AdventureEvent::OnceMarkChanged {
            hero: 0,
            bonus: VisitBonus {
                mark: 8,
                morale: 1,
                luck: 2,
            },
            held,
        })
    };
    let changed = |change| GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change,
    };
    let primary = |primary| changed(HeroChange::GainPrimary { primary });
    let experience = changed(HeroChange::GainExperience { amount: 1000 });
    let resource = |resource, amount| GameEvent::ResourceGained {
        player: 0,
        resource,
        amount,
    };
    let artifact = changed(HeroChange::AddArtifact {
        artifact: h3_protocol::wire::game::Artifact {
            artifact: 108,
            spell: None,
        },
    });
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let visit = |events: Vec<GameEvent>| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        events,
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        flag: None,
        scholar: None,
        errand: None,
    };
    let found = |class, events| visits::told(&visit(events), [class, 0], "Rion");
    let find = |told: Option<Told>| match told {
        Some(Told::Find {
            find,
            gain,
            taken,
            flag: None,
        }) => Some((find, gain, taken)),
        _ => None,
    };
    let none = Gain::default();
    // A Temple: its mark's morale (the luck too, on any day), else visited; nothing else tells.
    let morale = Gain {
        morale: [1, 1],
        luck: 2,
        ..Gain::default()
    };
    assert_eq!(
        find(found(96, vec![mark(true)])),
        Some((
            Find::Temple {
                visited: false,
                seventh: false
            },
            morale,
            false
        ))
    );
    assert_eq!(
        find(found(96, vec![visited.clone()])),
        Some((
            Find::Temple {
                visited: true,
                seventh: false
            },
            none,
            false
        ))
    );
    assert_eq!(found(96, vec![mark(false), full]), None);
    // A Star Axis and a Learning Stone.
    let power = Gain {
        skills: [0, 0, 1, 0],
        ..Gain::default()
    };
    assert_eq!(
        find(found(61, vec![primary([0, 0, 1, 0])])),
        Some((
            Find::Primary {
                skill: 2,
                visited: false
            },
            power,
            false
        ))
    );
    assert_eq!(
        find(found(61, vec![visited.clone()])).map(|f| f.0),
        Some(Find::Primary {
            skill: 2,
            visited: true
        })
    );
    assert_eq!(found(61, Vec::new()), None);
    // E24 M5 T9c1: the Mercenary Camp, the Marletto Tower and the Garden of Revelation as the
    // Star Axis (their skill gained, or visited: MCL-Q42's event); the Library's four gained,
    // visited or refused (E24 L5); the Idol's luck, morale or both by its mark, or
    // visited.
    for (class, skill, gained) in [
        (51, 0, [1, 0, 0, 0]),
        (23, 1, [0, 1, 0, 0]),
        (32, 3, [0, 0, 0, 1]),
    ] {
        assert_eq!(
            find(found(class, vec![primary(gained)])).map(|f| (f.0, f.1.skills)),
            Some((
                Find::Primary {
                    skill,
                    visited: false
                },
                gained.map(|g| i8::try_from(g).unwrap())
            ))
        );
        assert_eq!(
            find(found(class, vec![visited.clone()])).map(|f| f.0),
            Some(Find::Primary {
                skill,
                visited: true
            })
        );
        assert_eq!(found(class, Vec::new()), None);
    }
    assert_eq!(
        find(found(41, vec![primary([2, 2, 2, 2])])).map(|f| (f.0, f.1.skills)),
        Some((
            Find::Library {
                visited: false,
                refused: false
            },
            [2; 4]
        ))
    );
    assert_eq!(
        find(found(41, vec![visited.clone()])).map(|f| f.0),
        Some(Find::Library {
            visited: true,
            refused: false
        })
    );
    assert_eq!(found(41, Vec::new()), None);
    let refused = adventure(AdventureEvent::NothingGained {
        hero: 0,
        object_type: 1,
        anchor,
        why: NothingWhy::Refused,
    });
    assert_eq!(
        find(found(41, vec![refused.clone()])).map(|f| f.0),
        Some(Find::Library {
            visited: false,
            refused: true
        })
    );
    // E24 L5 (MCL-Q42 (a)): the Arena, the Schools and the Tree the hero visited, their box alone.
    for (class, key) in [
        (4, "map.find.arena-visited"),
        (47, "map.find.school-visited"),
        (102, "map.ask.tree-visited"),
        (107, "map.find.war-visited"),
        (13, "map.find.maps-bought"),
    ] {
        assert_eq!(
            find(found(class, vec![visited.clone()])).map(|f| f.0),
            Some(Find::Asked { key })
        );
        assert_eq!(found(class, vec![refused.clone()]), None);
    }
    // E24 L5b (`MCL-STUB-166` lifted): a price the treasury does not hold, its box alone; the
    // Tree's by the price the visit taught; no other class's.
    let too_dear = |class, taught| {
        let mut visit = visit(vec![GameEvent::OfferRefused {
            player: 0,
            hero: 0,
            object_type: 1,
            anchor,
        }]);
        visit.held.taught = taught;
        visits::told(&visit, [class, 0], "Rion")
    };
    let told = |ask| {
        Some(Told::Ask {
            ask,
            answered: Answered::Yes,
            flag: None,
        })
    };
    for (class, key) in [
        (13, "map.ask.maps-dear"),
        (47, "map.ask.school-dear"),
        (107, "map.ask.war-dear"),
    ] {
        assert_eq!(too_dear(class, None), told(Ask::Dear(key)));
    }
    for (taught, gems) in [
        (Some(engine::Taught::Price { gems: true }), true),
        (Some(engine::Taught::Price { gems: false }), false),
        (None, false),
    ] {
        let tree = Ask::Tree {
            gems,
            visited: false,
            poor: true,
        };
        assert_eq!(too_dear(102, taught), told(tree));
    }
    assert_eq!(too_dear(4, None), None);
    let idol = |morale, luck| {
        adventure(AdventureEvent::OnceMarkChanged {
            hero: 0,
            bonus: VisitBonus {
                mark: 4,
                morale,
                luck,
            },
            held: true,
        })
    };
    for (morale, luck) in [(0, 1), (1, 0), (1, 1)] {
        assert_eq!(
            find(found(38, vec![idol(morale, luck)])).map(|f| (f.0, f.1.morale, f.1.luck)),
            Some((
                Find::Idol {
                    visited: false,
                    luck: luck > 0,
                    morale: morale > 0
                },
                [morale; 2],
                luck
            ))
        );
    }
    assert_eq!(
        find(found(38, vec![visited.clone()])).map(|f| f.0),
        Some(Find::Idol {
            visited: true,
            luck: false,
            morale: false
        })
    );
    assert_eq!(found(38, Vec::new()), None);
    // E24 M5 T9c2: the Temple's seventh day by its morale +2; the luck, morale and movement
    // objects by their once-mark's morale or luck, or visited; a Fountain of Fortune's luck by
    // its sign (its picture's), or visited.
    assert_eq!(
        find(found(96, vec![idol(2, 0)])).map(|f| f.0),
        Some(Find::Temple {
            visited: false,
            seventh: true
        })
    );
    for (class, morale, luck) in [
        (11, 1, 0),
        (14, 0, 2),
        (28, 0, 1),
        (31, 1, 0),
        (52, 0, 1),
        (56, 1, 0),
        (64, 1, 1),
        (110, 1, 0),
    ] {
        assert_eq!(
            find(found(class, vec![idol(morale, luck)])).map(|f| (f.0, f.1.morale, f.1.luck)),
            Some((
                Find::Bonus {
                    class,
                    visited: false
                },
                [morale; 2],
                luck
            ))
        );
        assert_eq!(
            find(found(class, vec![visited.clone()])).map(|f| f.0),
            Some(Find::Bonus {
                class,
                visited: true
            })
        );
        assert_eq!(found(class, Vec::new()), None);
    }
    for luck in [-1, 3] {
        assert_eq!(
            find(found(30, vec![idol(0, luck)])).map(|f| (f.0, f.1.luck)),
            Some((
                Find::Fortune {
                    visited: false,
                    luck
                },
                luck
            ))
        );
    }
    assert_eq!(
        find(found(30, vec![visited.clone()])).map(|f| f.0),
        Some(Find::Fortune {
            visited: true,
            luck: 0
        })
    );
    assert_eq!(found(30, Vec::new()), None);
    // E24 M5 T9c3: a Magic Spring's points set against what the hero held, else emptied or full;
    // the Sirens' once-mark with the experience and its slots after the losses, else visited; the
    // Stables' week mark and its Cavaliers upgraded (their count the held stack's), else visited.
    let stack = |creature, count| Some(h3_map_view::live::Stack { creature, count });
    let holding = |events| engine::Visit {
        held: engine::Held {
            mana: 5,
            army: [stack(0, 10), None, stack(10, 4), None, None, None, None],
            ..engine::Held::default()
        },
        ..visit(events)
    };
    let told_by = |class, events| find(visits::told(&holding(events), [class, 0], "Rion"));
    let set = changed(HeroChange::SetSpellPoints { points: 20 });
    assert_eq!(
        told_by(48, vec![set]).map(|f| (f.0, f.1.mana)),
        Some((
            Find::Spring {
                emptied: false,
                full: false,
                mana: 15
            },
            15
        ))
    );
    let nothing = |why| {
        adventure(AdventureEvent::NothingGained {
            hero: 0,
            object_type: 1,
            anchor,
            why,
        })
    };
    for (why, emptied, full) in [
        (NothingWhy::Emptied, true, false),
        (NothingWhy::Full, false, true),
    ] {
        let event = nothing(why);
        assert_eq!(
            told_by(48, vec![event]).map(|f| f.0),
            Some(Find::Spring {
                emptied,
                full,
                mana: 0
            })
        );
    }
    assert_eq!(told_by(48, Vec::new()), None);
    let loss = |slot, creature, count| {
        adventure(AdventureEvent::SirensLoss {
            hero: 0,
            slot,
            creature,
            count,
        })
    };
    let sirens_mark = adventure(AdventureEvent::OnceMarkChanged {
        hero: 0,
        bonus: VisitBonus {
            mark: 20,
            morale: 0,
            luck: 0,
        },
        held: true,
    });
    let drowned = [stack(0, 7), None, stack(10, 3), None, None, None, None];
    // A slot the hero did not hold as its walk began changes nothing.
    let lost = vec![
        sirens_mark.clone(),
        loss(0, 0, 3),
        loss(2, 10, 1),
        loss(5, 0, 1),
        changed(HeroChange::GainExperience { amount: 130 }),
    ];
    assert_eq!(
        told_by(92, lost).map(|f| (f.0, f.1.experience, f.1.army, f.1.slotted)),
        Some((
            Find::Sirens {
                visited: false,
                experience: 130,
                army: drowned
            },
            130,
            drowned,
            true
        ))
    );
    for (events, visited) in [(vec![sirens_mark], false), (vec![visited.clone()], true)] {
        assert_eq!(
            told_by(92, events).map(|f| f.0),
            Some(Find::Sirens {
                visited,
                experience: 0,
                army: [None; 7]
            })
        );
    }
    assert_eq!(told_by(92, Vec::new()), None);
    let week = adventure(AdventureEvent::TimedMarkChanged {
        hero: 0,
        object_type: 1,
        held: true,
    });
    let upgraded = adventure(AdventureEvent::CreaturesUpgraded {
        hero: 0,
        slot: 2,
        from: 10,
        to: 11,
    });
    let champions = [None, None, stack(11, 4), None, None, None, None];
    for (events, moves, upgrades, army) in [
        (vec![week.clone()], true, false, [None; 7]),
        (vec![week, upgraded.clone()], true, true, champions),
        (vec![upgraded], false, true, champions),
        (vec![visited.clone()], false, false, [None; 7]),
    ] {
        assert_eq!(
            told_by(94, events).map(|f| (f.0, f.1.army)),
            Some((
                Find::Stables {
                    moves,
                    upgrades,
                    army
                },
                army
            ))
        );
    }
    assert_eq!(told_by(94, Vec::new()), None);
    assert_eq!(
        find(found(100, vec![experience.clone()])).map(|f| (f.0, f.1.experience)),
        Some((Find::Stone { visited: false }, 1000))
    );
    assert_eq!(
        find(found(100, vec![visited.clone()])).map(|f| f.0),
        Some(Find::Stone { visited: true })
    );
    assert_eq!(found(100, Vec::new()), None);
    // A pile taken, a Windmill's resource or its emptiness; none for several or none.
    assert_eq!(
        find(found(79, vec![removed.clone(), resource(6, 1000)])).map(|f| (f.0, f.2)),
        Some((
            Find::Pile {
                resource: 6,
                amount: 1000
            },
            true
        ))
    );
    assert_eq!(
        find(found(112, vec![resource(1, 3)])).map(|f| f.0),
        Some(Find::Windmill {
            resource: 1,
            amount: 3
        })
    );
    assert_eq!(
        find(found(112, vec![emptied.clone()])).map(|f| f.0),
        Some(Find::Windmill {
            resource: 0,
            amount: 0
        })
    );
    assert_eq!(found(112, Vec::new()), None);
    assert_eq!(found(79, vec![emptied]), None);
    assert_eq!(found(79, vec![resource(1, 3), resource(2, 3)]), None);
    // An artifact added and taken; without it taken alone (E24 M4 T6); another class tells
    // nothing.
    assert_eq!(
        find(found(5, vec![removed.clone(), artifact.clone()])).map(|f| (f.0, f.2)),
        Some((Find::Artifact { artifact: 108 }, true))
    );
    assert_eq!(found(5, vec![removed.clone()]), Some(taken_alone()));
    // A random artifact's (65 to 69: the map file's class) as an artifact's, by the record's
    // `AddArtifact` (E24 M5 T4c, T4's game: no box before).
    for class in 65..=69 {
        assert_eq!(
            find(found(class, vec![removed.clone(), artifact.clone()])).map(|f| (f.0, f.2)),
            Some((Find::Artifact { artifact: 108 }, true))
        );
    }
    assert_eq!(found(69, vec![removed.clone()]), Some(taken_alone()));
    assert_eq!(found(70, vec![removed, artifact]), Some(taken_alone()));
    assert_eq!(found(91, vec![visited]), None);
    // The questions' facts whole where the record tells the decision (E24 L12, `Visit::decision`).
    a_record_s_decision_tells_what_was_not_taken(&visit(Vec::new()));
    // The questions: no answer, none; the answer another class's, none.
    let asked = |class, answer, after: Vec<GameEvent>| {
        let mut v = visit(Vec::new());
        v.answers.push((answer, after));
        match visits::told(&v, [class, 0], "Rion") {
            Some(Told::Ask {
                ask,
                answered,
                flag: None,
            }) => Some((ask, answered)),
            _ => None,
        }
    };
    assert_eq!(found(4, Vec::new()), None);
    let attack = Answer::Arena {
        choice: ArenaChoice::Attack,
    };
    assert_eq!(asked(101, attack, Vec::new()), None);
    assert_eq!(
        asked(4, attack, vec![primary([2, 0, 0, 0])]),
        Some((Ask::Arena(2), Answered::Yes))
    );
    assert_eq!(
        asked(
            4,
            Answer::Arena {
                choice: ArenaChoice::Defense
            },
            vec![primary([0, 2, 0, 0])]
        ),
        Some((Ask::Arena(2), Answered::Second))
    );
    // Pandora's Box: its answer's gains its rewards; declined, none.
    let accept = Answer::Offer {
        consent: Consent::Accept,
    };
    let Some((Ask::OpenBox { rewards, hero, .. }, Answered::Yes)) = asked(
        6,
        accept,
        vec![resource(6, 1500), experience.clone(), primary([1, 0, 0, 0])],
    ) else {
        panic!("Pandora's Box accepted");
    };
    assert_eq!(
        (rewards.resources[6], rewards.experience, rewards.primary),
        (1500, 1000, [1, 0, 0, 0])
    );
    assert_eq!(hero, "Rion");
    assert!(matches!(
        asked(
            6,
            Answer::Offer {
                consent: Consent::Decline
            },
            Vec::new()
        ),
        Some((Ask::OpenBox { .. }, Answered::No))
    ));
    // A chest: the part taken the answer's gain, the other none (MCL-Q41).
    assert_eq!(
        asked(
            101,
            Answer::Chest {
                choice: ChestChoice::Gold
            },
            vec![resource(6, 1500)]
        ),
        Some((
            Ask::Chest {
                gold: 1500,
                experience: 0
            },
            Answered::Yes
        ))
    );
    assert_eq!(
        asked(
            101,
            Answer::Chest {
                choice: ChestChoice::Experience
            },
            vec![experience]
        ),
        Some((
            Ask::Chest {
                gold: 0,
                experience: 1000
            },
            Answered::Second
        ))
    );
    // A School of Magic (E24 M4 T6, R2-2): a skill bought, its gain and price the record's; left,
    // or no price told, nothing.
    let school = |choice| Answer::School { choice };
    let paid = GameEvent::ResourcePaid {
        player: 0,
        resource: 6,
        amount: 1000,
    };
    let bought = Ask::School {
        gain: 1,
        price: [6, 1000],
        war: false,
    };
    assert_eq!(
        asked(
            47,
            school(SchoolChoice::First),
            vec![paid.clone(), primary([0, 0, 1, 0])]
        ),
        Some((bought.clone(), Answered::Yes))
    );
    assert_eq!(
        asked(
            47,
            school(SchoolChoice::Second),
            vec![paid.clone(), primary([0, 0, 0, 1])]
        ),
        Some((bought, Answered::Second))
    );
    // A School of War the same (E24 M5 T8, F3, R3-1).
    assert_eq!(
        asked(
            107,
            school(SchoolChoice::Second),
            vec![paid, primary([0, 1, 0, 0])]
        ),
        Some((
            Ask::School {
                gain: 1,
                price: [6, 1000],
                war: true,
            },
            Answered::Second
        ))
    );
    assert_eq!(asked(47, school(SchoolChoice::Leave), Vec::new()), None);
    assert_eq!(
        asked(47, school(SchoolChoice::First), vec![primary([0, 0, 1, 0])]),
        None
    );
    // What the panels show: an unknown resource, another change and another event left out.
    let gain = visits::gain(&[
        resource(9, 5),
        resource(0, 5),
        changed(HeroChange::SetSpellPoints { points: 3 }),
        GameEvent::DayStarted { day: 2 },
    ]);
    assert_eq!(gain.resources, [5, 0, 0, 0, 0, 0, 0]);
    assert_eq!(gain.skills, [0; 4]);
}

/// What the record tells play (E24 M5 T4c, design §5.29, the facts audit): the resources paid
/// and lost taken off a gain, the hero's army's slots as `StackChanged` tells them, the object an
/// answer takes off the map by its anchor, an observatory's visit a find.
#[test]
fn what_the_record_tells_play() {
    use h3_map_view::engine::visits::{self, Told};
    use h3_map_view::finds::{Find, Gain};
    use h3_map_view::live::Stack;
    use h3_protocol::wire::game::{
        AdventureEvent, ArmyRef, ArmySlot, ArmyStack, GameEvent, Pos as WirePos,
    };
    let gained = GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount: 1000,
    };
    let paid = |resource| GameEvent::ResourcePaid {
        player: 0,
        resource,
        amount: 10,
    };
    let lost = GameEvent::ResourceLost {
        player: 0,
        resource: 0,
        amount: 3,
    };
    let slot = |army, slot, stack| GameEvent::StackChanged {
        player: 0,
        at: ArmySlot { army, slot },
        stack,
    };
    let hero = ArmyRef::Hero { hero: 0 };
    let imps = |slot| {
        Some(ArmyStack {
            slot,
            creature: 42,
            count: 25,
        })
    };
    // The Tree's 10 gems paid (the bug the audit found: the bar kept them), a loss, an unknown
    // resource's price left out.
    let gain = visits::gain(&[gained, paid(5), paid(9), lost]);
    assert_eq!(gain.resources, [-3, 0, 0, 0, 0, -10, 1000]);
    assert!(!gain.slotted);
    // The slots the record names, the hero's alone; an emptied slot or one past seven not told.
    let gain = visits::gain(&[
        slot(hero, 3, imps(3)),
        slot(hero, 4, None),
        slot(hero, 9, imps(9)),
        slot(ArmyRef::Garrison { town: 0 }, 1, imps(1)),
    ]);
    let mut army = [None; 7];
    army[3] = Some(Stack {
        creature: 42,
        count: 25,
    });
    assert_eq!((gain.army, gain.slotted), (army, true));
    assert!(!visits::gain(&[slot(hero, 9, imps(9))]).slotted);
    // The object taken by its anchor; one past a byte none.
    let removed = |x, y| GameEvent::Adventure {
        event: AdventureEvent::ObjectRemoved {
            object_type: 1,
            anchor: WirePos { x, y, level: 1 },
        },
    };
    assert_eq!(
        visits::removed(&[GameEvent::DayStarted { day: 2 }, removed(7, 8)]),
        Some(h3_map::model::Pos { x: 7, y: 8, z: 1 })
    );
    assert_eq!(visits::removed(&[removed(300, 8)]), None);
    assert_eq!(visits::removed(&[removed(7, 300)]), None);
    assert!(visits::removes(&[removed(7, 8)]));
    // The Redwood Observatory's and the Pillar of Fire's visit a find by its `TilesRevealed`;
    // without one, nothing.
    let visit = |events| engine::Visit {
        decision: None,
        at: h3_map::model::Pos { x: 5, y: 4, z: 0 },
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        events,
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        flag: None,
        scholar: None,
        errand: None,
    };
    let revealed = GameEvent::Adventure {
        event: AdventureEvent::TilesRevealed {
            object_type: 3,
            count: 0,
        },
    };
    for (class, fire) in [(58, false), (60, true)] {
        assert_eq!(
            visits::told(&visit(vec![revealed.clone()]), [class, 0], ""),
            Some(Told::Find {
                find: Find::Observatory { fire },
                gain: Gain::default(),
                taken: false,
                flag: None,
            })
        );
        assert_eq!(visits::told(&visit(Vec::new()), [class, 0], ""), None);
    }
}

/// Pandora's Box as a record tells it (E24 M4 T6, the reviewer's R2-4): every part its answers'
/// events tell (the experience given after the army dialog's close), the spell points and the
/// battle bonuses against what the hero held, brought on by the walk's own events; its guards
/// fought, nothing (not built).
#[test]
fn what_a_record_s_box_tells() {
    use h3_map::model::{Rewards, Stack};
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_protocol::wire::game::{
        AdventureEvent, Answer, ArmyStack, Artifact, Consent, GameEvent, HeroChange,
    };
    let changed = |change| GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change,
    };
    let bonus = |morale, luck| GameEvent::Adventure {
        event: AdventureEvent::BonusChanged {
            hero: 0,
            morale,
            luck,
        },
    };
    let opened = vec![
        GameEvent::ResourceGained {
            player: 0,
            resource: 6,
            amount: 1000,
        },
        GameEvent::ResourceLost {
            player: 0,
            resource: 0,
            amount: 5,
        },
        GameEvent::ResourceLost {
            player: 0,
            resource: 9,
            amount: 5,
        },
        changed(HeroChange::GainPrimary {
            primary: [0, 1, 0, 0],
        }),
        changed(HeroChange::RaiseSkill { skill: 6, level: 2 }),
        changed(HeroChange::RaiseSkill {
            skill: 300,
            level: 1,
        }),
        changed(HeroChange::SetSpellPoints { points: 25 }),
        changed(HeroChange::AddArtifact {
            artifact: Artifact {
                artifact: 7,
                spell: None,
            },
        }),
        changed(HeroChange::LearnSpell { spell: 15 }),
        changed(HeroChange::LearnSpell { spell: 300 }),
        GameEvent::Adventure {
            event: AdventureEvent::CreaturesJoined {
                hero: 0,
                creature: 18,
                count: 10,
            },
        },
        bonus(3, -1),
        GameEvent::ArmyDialogOpened {
            player: 0,
            hero: 0,
            stack: ArmyStack {
                slot: 0,
                creature: 20,
                count: 4,
            },
        },
        GameEvent::DayStarted { day: 2 },
    ];
    let visit = engine::Visit {
        at: h3_map::model::Pos { x: 5, y: 4, z: 0 },
        walk: 3,
        hero: 0,
        hero_type: Some(1),
        held: engine::Held {
            mana: 10,
            morale: 1,
            luck: 0,
            ..engine::Held::default()
        },
        levels: Vec::new(),
        // The walk's own events bring the morale on: what the Box changes is told against it.
        events: vec![bonus(2, 0)],
        answers: vec![
            (
                Answer::Offer {
                    consent: Consent::Accept,
                },
                opened,
            ),
            // The army dialog's close: the experience, given last.
            (
                Answer::Close {},
                vec![changed(HeroChange::GainExperience { amount: 2000 })],
            ),
        ],
        revealed: Vec::new(),
        battle: None,
        flag: None,
        decision: None,
        scholar: None,
        errand: None,
    };
    let Some(Told::Ask {
        ask: Ask::OpenBox { rewards, hero, .. },
        answered: Answered::Yes,
        flag: None,
    }) = visits::told(&visit, [6, 0], "Rion")
    else {
        panic!("Pandora's Box opened");
    };
    assert_eq!(
        rewards,
        Rewards {
            experience: 2000,
            mana: 15,
            morale: 1,
            luck: -1,
            resources: [-5, 0, 0, 0, 0, 0, 1000],
            primary: [0, 1, 0, 0],
            skills: vec![(6, 2)],
            artifacts: vec![7],
            spells: vec![15],
            creatures: vec![
                Stack {
                    creature: 18,
                    count: 10
                },
                Stack {
                    creature: 20,
                    count: 4
                }
            ],
        }
    );
    assert_eq!(hero, "Rion");
    // Its guards fought (E24 M5 T6e3, design §5.37): its question accepted, its rewards the
    // battle's rest's (none: the battle not ended here), the battle the client's.
    let mut guarded = visit;
    guarded.battle = Some(engine::Battled {
        started: 2,
        ended: Vec::new(),
        tile: None,
        guards: None,
        defender: None,
        army: None,
        hidden: false,
    });
    let Some(Told::Ask {
        ask: Ask::OpenBox { rewards, .. },
        answered: Answered::Yes,
        ..
    }) = visits::told(&guarded, [6, 0], "Rion")
    else {
        panic!("{:?}", visits::told(&guarded, [6, 0], "Rion"));
    };
    assert_eq!(rewards, Rewards::default());
}

/// A record's visits laid out (E24 M4 T6, the reviewers' R2-1, R2-6 and R2-8): one find a visit,
/// three of them on one Windmill, Pandora's Box declined then opened, each question's answers
/// kept (the record's, the Arena's Cancel with its Attack, a guarded mine's OK), the objects that
/// block their tiles, an artifact's primary skills, the level-ups; a visit on no object, or one
/// that tells nothing, left out.
#[test]
fn a_record_s_visits_laid_out_each_on_its_own() {
    use h3_map_view::engine::visits::{self, Answered, Kept, Laid, Told};
    use h3_map_view::finds::Find;
    use h3_protocol::wire::game::{
        AdventureEvent, Answer, ArenaChoice, Artifact, Consent, GameEvent, HeroChange, Pos,
    };
    use h3_protocol::wire::{Outcome, Side};
    let anchor = Pos {
        x: 5,
        y: 4,
        level: 0,
    };
    let wood = GameEvent::ResourceGained {
        player: 0,
        resource: 0,
        amount: 3,
    };
    let emptied = GameEvent::Adventure {
        event: AdventureEvent::ObjectEmpty {
            object_type: 1,
            anchor,
        },
    };
    let removed = GameEvent::Adventure {
        event: AdventureEvent::ObjectRemoved {
            object_type: 1,
            anchor,
        },
    };
    let primary = |primary| GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change: HeroChange::GainPrimary { primary },
    };
    let offer = |consent| Answer::Offer { consent };
    let won = GameEvent::BattleEnded {
        heroes: [Some(0), None],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    };
    let tile = |x| h3_map::model::Pos { x, y: 4, z: 0 };
    let visit = |walk: usize, x, events: Vec<GameEvent>, answers: Vec<(Answer, Vec<GameEvent>)>| {
        engine::Visit {
            decision: None,
            at: tile(x),
            walk,
            hero: 0,
            hero_type: Some(1),
            held: engine::Held::default(),
            levels: Vec::new(),
            events,
            answers,
            revealed: Vec::new(),
            battle: None,
            flag: None,
            scholar: None,
            errand: None,
        }
    };
    let mut visits = vec![
        // A Windmill's three visits: its wood, its wood a week later, empty the same week.
        visit(0, 5, vec![wood.clone()], Vec::new()),
        visit(1, 5, vec![wood.clone()], Vec::new()),
        visit(2, 5, vec![emptied], Vec::new()),
        // Pandora's Box declined, then opened.
        visit(
            3,
            6,
            Vec::new(),
            vec![(offer(Consent::Decline), Vec::new())],
        ),
        visit(
            5,
            6,
            Vec::new(),
            vec![(offer(Consent::Accept), vec![removed.clone()])],
        ),
        // The Arena: Attack (its Cancel kept, MCL-Q33), Defense.
        visit(
            6,
            7,
            Vec::new(),
            vec![(
                Answer::Arena {
                    choice: ArenaChoice::Attack,
                },
                vec![primary([2, 0, 0, 0])],
            )],
        ),
        visit(
            7,
            7,
            Vec::new(),
            vec![(
                Answer::Arena {
                    choice: ArenaChoice::Defense,
                },
                vec![primary([0, 2, 0, 0])],
            )],
        ),
        // A guarded mine's battle, a monster's.
        visit(8, 8, Vec::new(), vec![(offer(Consent::Accept), Vec::new())]),
        visit(9, 9, Vec::new(), Vec::new()),
        // An artifact picked up (R2-6: its primary skills, the tables').
        visit(
            10,
            10,
            vec![
                removed,
                GameEvent::HeroChanged {
                    player: 0,
                    hero: 0,
                    change: HeroChange::AddArtifact {
                        artifact: Artifact {
                            artifact: 7,
                            spell: None,
                        },
                    },
                },
            ],
            Vec::new(),
        ),
        // A Temple that tells nothing; a tile with no object.
        visit(11, 11, Vec::new(), Vec::new()),
        visit(12, 12, vec![wood], Vec::new()),
    ];
    for k in [7, 8] {
        visits[k].battle = Some(engine::Battled {
            started: 4,
            ended: vec![won.clone()],
            tile: None,
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        });
    }
    visits[1].levels = vec![0, 1];
    let object_at = |v: &engine::Visit| match v.at.x {
        5 => Some(placed(v, 1, [112, 0], false)),
        6 => Some(placed(v, 2, [6, 0], false)),
        7 => Some(placed(v, 3, [4, 0], false)),
        8 => Some(placed(v, 4, [53, 0], false)),
        // A monster fought from beside (the engine's walk stops one short of it: E24 M5 T6e3).
        9 => Some(placed(v, 5, [54, 139], true)),
        10 => Some(placed(v, 6, [5, 0], false)),
        11 => Some(placed(v, 7, [96, 0], false)),
        _ => None,
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let laid = visits::lay(&visits, None, object_at, &tables.map.finds, |hero| {
        format!("hero {hero:?}")
    });
    let walks: Vec<usize> = laid.iter().map(|l| l.walk).collect();
    assert_eq!(walks, [0, 1, 2, 3, 5, 6, 7, 8, 9, 10]);
    // The Windmill: each visit its own find, its own box and gain.
    let windmill: Vec<(Find, i32)> = laid[..3]
        .iter()
        .map(|l| match &l.told {
            Told::Find { find, gain, .. } => (find.clone(), gain.resources[0]),
            other => panic!("a find: {other:?}"),
        })
        .collect();
    let mill = |amount| Find::Windmill {
        resource: 0,
        amount,
    };
    assert_eq!(windmill, [(mill(3), 3), (mill(3), 3), (mill(0), 0)]);
    assert!(laid[..3].iter().all(|l| (l.object, l.at) == (1, tile(5))));
    assert_eq!(
        laid.iter().map(|l| l.levels.len()).collect::<Vec<_>>(),
        [0, 2, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    // The answers each question keeps, and the objects that block their tiles.
    let kept = |yes, second, no| Kept { yes, second, no };
    let shape: Vec<(Kept, bool)> = laid.iter().map(|l| (l.kept, l.blocks)).collect();
    assert_eq!(
        shape,
        [
            (Kept::default(), false),
            (Kept::default(), false),
            (Kept::default(), false),
            (kept(false, false, true), true),
            (kept(true, false, false), true),
            (kept(true, false, true), false),
            (kept(false, true, false), false),
            (kept(true, false, false), false),
            (Kept::default(), true),
            (Kept::default(), true),
        ]
    );
    let answered: Vec<Option<Answered>> = laid
        .iter()
        .map(|l| match l.told {
            Told::Ask { answered, .. } => Some(answered),
            _ => None,
        })
        .collect();
    assert_eq!(
        answered[3..7],
        [
            Some(Answered::No),
            Some(Answered::Yes),
            Some(Answered::Yes),
            Some(Answered::Second)
        ]
    );
    assert!(matches!(laid[7].told, Told::Guarded { .. }));
    assert!(matches!(laid[8].told, Told::Fight { .. }));
    // The Box's boxes name the visit's hero.
    assert!(matches!(
        &laid[4].told,
        Told::Ask {
            ask: h3_map_view::asks::Ask::OpenBox { hero, .. },
            ..
        } if hero == "hero Some(1)"
    ));
    // The artifact's primary skills on the window (the tables' Centaur's Axe: +2 Attack).
    let Laid {
        told: Told::Find { gain, taken, .. },
        ..
    } = &laid[9]
    else {
        panic!("an artifact's find");
    };
    assert_eq!((gain.skills, *taken), ([2, 0, 0, 0], true));
    // Live, none of the tables' (E24 M6 T3a, MCL-Q65): play's status takes the engine's facts
    // after the pickup (`Gain::shown`, the window's).
    let live = visits::lay(
        &visits[9..10],
        Some(&[]),
        object_at,
        &tables.map.finds,
        |_| String::new(),
    );
    let [
        Laid {
            told: Told::Find { gain, .. },
            ..
        },
    ] = &live[..]
    else {
        panic!("an artifact's find, live: {live:?}");
    };
    assert_eq!(gain.skills, [0; 4]);
}

#[test]
fn a_record_s_object_taken_alone() {
    // E24 M4 T6: a visit that takes its object off the map and tells nothing else Part A builds
    // (a Scholar's, class 81) takes it alone, from beside, no box; an event's removal (class 26,
    // not drawn) tells nothing.
    use h3_map_view::engine::visits::{self, Kept, Laid, Told};
    use h3_protocol::wire::game::{AdventureEvent, GameEvent, Pos};
    let removed = GameEvent::Adventure {
        event: AdventureEvent::ObjectRemoved {
            object_type: 63,
            anchor: Pos {
                x: 5,
                y: 4,
                level: 0,
            },
        },
    };
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let visit = engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events: vec![removed],
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        scholar: None,
        errand: None,
    };
    assert_eq!(visits::told(&visit, [81, 0], "Rion"), Some(taken_alone()));
    assert_eq!(visits::told(&visit, [26, 0], "Rion"), None);
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let laid = visits::lay(
        &[visit],
        None,
        |v| Some(placed(v, 3, [81, 0], false)),
        &tables.map.finds,
        |_| String::new(),
    );
    let [
        Laid {
            told: Told::Taken { .. },
            object: 3,
            kept,
            blocks: true,
            ..
        },
    ] = &laid[..]
    else {
        panic!("taken alone: {laid:?}");
    };
    assert_eq!(*kept, Kept::default());
}

#[test]
fn what_a_record_s_flags_tell() {
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_map_view::finds::Find;
    use h3_map_view::live::Stack;
    use h3_protocol::wire::game::{AdventureEvent, Answer, Consent, GameEvent, Pos};
    let anchor = Pos {
        x: 5,
        y: 4,
        level: 0,
    };
    let flagged = GameEvent::Adventure {
        event: AdventureEvent::ObjectFlagged {
            object_type: 77,
            anchor,
            owner: 2,
        },
    };
    let joined = GameEvent::Adventure {
        event: AdventureEvent::CreaturesJoined {
            hero: 0,
            creature: 0,
            count: 14,
        },
    };
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let visit = |events: Vec<GameEvent>, answers: Vec<(Answer, Vec<GameEvent>)>| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: events.contains(&flagged).then_some(2),
        events,
        answers,
        revealed: Vec::new(),
        battle: None,
        scholar: None,
        errand: None,
    };
    let told = |v: &engine::Visit, class, subclass| visits::told(v, [class, subclass], "Rion");
    let flag = |told: Option<Told>| match told {
        Some(Told::Find {
            find, taken, flag, ..
        }) => Some((find, taken, flag)),
        _ => None,
    };
    // A mine of its type's resource and a Lighthouse flagged: their finds in the record's
    // colour (the visit's, as `played` gives it: 2 here); unflagged (another's own visit):
    // nothing; an abandoned mine's type (E24 M4 T6, the reviewers' R3-4): its flag alone.
    let flags = visit(vec![flagged.clone()], Vec::new());
    assert_eq!(
        flag(told(&flags, 53, 0)),
        Some((Find::Mine { resource: 0 }, false, Some(2)))
    );
    assert_eq!(
        flag(told(&flags, 42, 0)),
        Some((Find::Lighthouse, false, Some(2)))
    );
    assert_eq!(told(&visit(Vec::new(), Vec::new()), 53, 0), None);
    assert_eq!(told(&flags, 53, 7), Some(Told::Flagged { flag: 2 }));
    // A dwelling flagged, its hire accepted: the creatures joined free; one of the visitor's own
    // not flagged; declined, or none joined: nothing.
    let accept = Answer::Offer {
        consent: Consent::Accept,
    };
    let hire = |events, after| {
        let v = visit(events, vec![(accept, after)]);
        match told(&v, 17, 0) {
            Some(Told::Ask {
                ask,
                answered,
                flag,
            }) => Some((ask, answered, flag)),
            _ => None,
        }
    };
    let joins = Stack {
        creature: 0,
        count: 14,
    };
    let hired = |flag| Ask::Hire {
        dwelling: 0,
        joins,
        free: true,
        room: true,
        flag,
    };
    assert_eq!(
        hire(vec![flagged.clone()], vec![joined.clone()]),
        Some((hired(true), Answered::Yes, Some(2)))
    );
    assert_eq!(
        hire(Vec::new(), vec![joined.clone()]),
        Some((hired(false), Answered::Yes, None))
    );
    // Refused for want of room, none to join: their boxes' facts.
    let refused = GameEvent::Adventure {
        event: AdventureEvent::JoinRefused {
            hero: 0,
            creature: 0,
            count: 14,
        },
    };
    let none = GameEvent::Adventure {
        event: AdventureEvent::NoneToRecruit {
            object_type: 77,
            anchor,
            creature: 0,
        },
    };
    let Some((Ask::Hire { joins, room, .. }, ..)) = hire(Vec::new(), vec![refused]) else {
        panic!("refused");
    };
    assert_eq!((joins.count, room), (14, false));
    let Some((Ask::Hire { joins, room, .. }, ..)) = hire(Vec::new(), vec![none]) else {
        panic!("none");
    };
    assert_eq!((joins.count, room), (0, true));
    let other = GameEvent::DayStarted { day: 2 };
    assert_eq!(
        hire(vec![flagged.clone()], vec![flagged.clone(), other]),
        None
    );
    assert_eq!(hire(vec![flagged.clone()], Vec::new()), None);
    // Its hire not built, the flag raised alone (E24 M4 T6, the reviewers' R3-4): none told
    // after an accept, declined, a class-20 dwelling's; unflagged, nothing.
    let alone = Some(Told::Flagged { flag: 2 });
    let untold = visit(vec![flagged.clone()], vec![(accept, Vec::new())]);
    assert_eq!(told(&untold, 17, 0), alone);
    let declined = visit(
        vec![flagged.clone()],
        vec![(
            Answer::Offer {
                consent: Consent::Decline,
            },
            Vec::new(),
        )],
    );
    assert_eq!(told(&declined, 20, 0), alone);
    assert_eq!(told(&declined, 17, 0), alone);
    // A Shipyard's (87) flag likewise.
    assert_eq!(told(&flags, 87, 0), alone);
    assert_eq!(told(&visit(Vec::new(), Vec::new()), 17, 0), None);
    // A class-20 dwelling's hire accepted (E24 M4 T6, the reviewer's R2-5): nothing (ADVEVENT 36
    // and its names not built), where class 17's of the same subclass asks its hire.
    let accepted = visit(Vec::new(), vec![(accept, vec![joined])]);
    assert!(matches!(
        told(&accepted, 17, 0),
        Some(Told::Ask {
            ask: Ask::Hire { .. },
            ..
        })
    ));
    assert_eq!(told(&accepted, 20, 0), None);
}

#[test]
fn a_record_s_flags_in_their_owners_colours() {
    // E24 M4 T6 (the reviewers' R3-1, R3-4): a visit's flag is its `ObjectFlagged`'s owner, a
    // player id, drawn in that player's colour (here Red, id 0, colour 5, and Blue, id 1, colour
    // 3): in its command's events (the first only), an answer's or its battle's end; none
    // without one. A mine taken, then taken back by the other: each visit its own flag.
    use h3_map_view::engine::visits::{self, Told};
    use h3_map_view::finds::Find;
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, Answer, Consent, GameCommand, GameEvent, Pos,
    };
    use h3_protocol::wire::{Command as BattleCommand, Outcome, Side};
    let g = game();
    let mut observation = g.observation.clone();
    observation.players[0].colour = 5;
    observation.players[1].colour = 3;
    let red = observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let pos = |x, y| Pos { x, y, level: 0 };
    let walk = |x, y| {
        accepted(GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: red,
                path: vec![pos(x, y)],
            },
        })
    };
    let flagged = |owner| GameEvent::Adventure {
        event: AdventureEvent::ObjectFlagged {
            object_type: 53,
            anchor: pos(5, 4),
            owner,
        },
    };
    let record = text(
        &g.header,
        &[
            snapshot(&observation),
            walk(5, 4),
            events(vec![flagged(0), flagged(1)]),
            walk(6, 4),
            events(Vec::new()),
            accepted(GameCommand::Answer {
                answer: Answer::Offer {
                    consent: Consent::Accept,
                },
            }),
            events(vec![flagged(1)]),
            walk(7, 4),
            events(vec![GameEvent::BattleStarted {
                heroes: [Some(red), None],
                tile: pos(7, 4),
                hidden: false,
            }]),
            accepted(GameCommand::Battle {
                command: BattleCommand::Defend {},
            }),
            events(vec![
                GameEvent::BattleEnded {
                    heroes: [Some(red), None],
                    result: Outcome::Victory {
                        side: Side::Attacker,
                    },
                },
                flagged(0),
            ]),
            walk(8, 4),
            events(Vec::new()),
            // The first walk's mine visited again: the flag the record raises then, Blue's.
            walk(5, 4),
            events(vec![flagged(1)]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let flags: Vec<Option<u8>> = played.visits.iter().map(|v| v.flag).collect();
    assert_eq!(flags, [Some(5), Some(3), Some(5), None, Some(3)]);
    // Laid out on a mine (the first and the last walk's) and a Shipyard: each visit's own flag,
    // a Shipyard's alone.
    let object_at = |v: &engine::Visit| match v.at.x {
        5 => Some(placed(v, 0, [53, 0], false)),
        6 => Some(placed(v, 1, [87, 0], false)),
        _ => None,
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let laid = visits::lay(&played.visits, None, object_at, &tables.map.finds, |_| {
        String::new()
    });
    let told: Vec<(usize, Told)> = laid.into_iter().map(|l| (l.walk, l.told)).collect();
    let mine = |flag| Told::Find {
        find: Find::Mine { resource: 0 },
        gain: h3_map_view::finds::Gain::default(),
        taken: false,
        flag: Some(flag),
    };
    assert_eq!(
        told,
        [(0, mine(5)), (1, Told::Flagged { flag: 3 }), (4, mine(3))]
    );
}

#[test]
fn a_spell_learned_on_a_walk_is_the_original_s_number() {
    // E24 M6 T9 (design-m6 §6.59): a visit's box pictures the spell its events tell by the
    // original's number (Blind's 62, its handle 61), as their creatures'.
    use h3_protocol::wire::game::{AdventureCommand, GameCommand, GameEvent, HeroChange, Pos};
    let g = game();
    let heroes = &g.observation.adventure.heroes;
    let red = heroes.iter().find(|h| h.owner == 0).unwrap().id;
    let learnt = |spell| GameEvent::HeroChanged {
        player: 0,
        hero: red,
        change: HeroChange::LearnSpell { spell },
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red,
                    path: vec![Pos {
                        x: 5,
                        y: 4,
                        level: 0,
                    }],
                },
            }),
            events(vec![learnt(61)]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    assert_eq!(played.visits[0].events, [learnt(62)]);
}

#[test]
fn a_walk_s_reveal_shows_the_engine_s_objects_over_the_map_s() {
    // E24 M5 T8 (the reviewer's R2-10): the view's start with the wood pile's and the sawmill's
    // tiles unexplored (both as the file has them, under the fog); the walk's reveal explores
    // them: the pile the view does not show is gone (taken out of sight), the sawmill another
    // player flagged takes that player's colour; the random artifact there, shown as the file's
    // owner has it, nothing.
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureReveal, GameCommand, GameReveal, Pos, RevealedArea,
        RevealedView, Tile,
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let (wood, sawmill) = (object(&g, "AVTwood0.def"), object(&g, "AVMsawg0.def"));
    let anchor = |i: usize| {
        let a = g.art.objects[i].anchor;
        (u16::from(a.x), u16::from(a.y), a.z)
    };
    // The rectangle (3, 8) to (13, 12) under the fog, the two objects not shown.
    let mut fogged = g.observation.clone();
    let a = &mut fogged.adventure;
    let shown: Vec<_> = a.objects.clone();
    a.objects
        .retain(|o| ![anchor(wood), anchor(sawmill)].contains(&(o.anchor.x, o.anchor.y, 0)));
    assert_eq!(a.objects.len() + 2, shown.len());
    for y in 8..=12usize {
        for x in 3..=13usize {
            let word = y * usize::from(a.stride) + x / 64;
            a.explored[word].0 &= !(1 << (x % 64));
        }
    }
    let mut flagged = shown
        .iter()
        .find(|o| (o.anchor.x, o.anchor.y, 0) == anchor(sawmill))
        .unwrap()
        .clone();
    flagged.owner = Some(1);
    let seen = RevealedView {
        explored: true,
        view: Tile::Seen {
            terrain: 2,
            road: None,
            river: None,
            blocked: false,
            visitable: false,
            no_native: false,
            winds: false,
            hole: false,
        },
    };
    let reveal = ServerMessage::GameReveal {
        n: 52,
        reveal: GameReveal {
            adventure: AdventureReveal {
                pictures: Default::default(),
                viewer: 0,
                palette: vec![seen],
                areas: vec![RevealedArea {
                    corner: Pos {
                        x: 3,
                        y: 8,
                        level: 0,
                    },
                    width: 11,
                    tiles: vec![1; 55],
                }],
                heroes: Vec::new(),
                objects: vec![flagged],
                boats: Vec::new(),
                towns: Vec::new(),
            },
            heroes: Vec::new(),
            towns: Vec::new(),
            garrisons: Vec::new(),
            lost: h3_protocol::wire::game::LostView::default(),
        },
    };
    let record = text(
        &g.header,
        &[
            snapshot(&fogged),
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red,
                    path: vec![Pos {
                        x: 11,
                        y: 10,
                        level: 0,
                    }],
                },
            }),
            events(Vec::new()),
            reveal,
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let blue = g.observation.players[1].colour;
    assert_ne!(blue, 0);
    assert_eq!(
        played.moves[0].sighted,
        Sighted {
            gone: vec![wood],
            owners: vec![(sawmill, Some(blue))],
            ..Sighted::default()
        }
    );
    // Its start draws both as the file has them: nothing gone, Red's sawmill.
    let t = start(&g, &fogged).unwrap().table;
    assert!(!t.contains_key("gone"));
    assert_eq!(t["owners"][sawmill], Value::Integer(0));
}

#[test]
fn a_walk_s_reveal_brings_the_heroes_the_view_did_not_show_into_sight() {
    // E24 M5 T12a (the fourth hand test: Red's hero unseen in Blue's own walk; MCL-Q94 (a)): the
    // heroes a walk's reveal shows that the view's start does not are the walk's sighted heroes,
    // drawn as a start draws one (its type's class, its owner's colour, its boat under that flag,
    // facing right) with the mouse-over's facts; a hero the start shows, one off the map's range,
    // one without its type's info or with a type the rules lack, and one told twice are not.
    use h3_map_view::live::{Boat, Facing, LiveHero};
    use h3_map_view::timeline::SeenHero;
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureReveal, GameCommand, GameReveal, MapHero, Pos,
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .clone();
    let info = g
        .observation
        .heroes
        .iter()
        .find(|i| i.id == red.id)
        .unwrap()
        .clone();
    let hero = |id: u16, x: u16, boat: Option<u8>| MapHero {
        id,
        owner: 1,
        pos: Pos { x, y: 9, level: 0 },
        boat,
        facing: 2,
        own: None,
    };
    let typed = |id: u16, hero_type: u16| h3_protocol::wire::game::HeroInfo {
        id,
        hero_type,
        ..info.clone()
    };
    let reveal = |heroes: Vec<MapHero>, infos| ServerMessage::GameReveal {
        n: 52,
        reveal: GameReveal {
            adventure: AdventureReveal {
                pictures: Default::default(),
                viewer: 0,
                palette: Vec::new(),
                areas: Vec::new(),
                heroes,
                objects: Vec::new(),
                boats: Vec::new(),
                towns: Vec::new(),
            },
            heroes: infos,
            towns: Vec::new(),
            garrisons: Vec::new(),
            lost: h3_protocol::wire::game::LostView::default(),
        },
    };
    let first = reveal(
        vec![
            red.clone(),
            hero(99, 12, None),
            hero(98, 300, None),
            hero(97, 13, None),
            hero(96, 14, None),
            hero(95, 15, Some(1)),
        ],
        vec![
            typed(99, info.hero_type),
            typed(98, info.hero_type),
            typed(96, 9_999),
            typed(95, info.hero_type),
        ],
    );
    // The same hero told again by a later reveal: where it stands now (E24 M8 T9, R3-6).
    let again = reveal(vec![hero(99, 12, None)], Vec::new());
    let walk = accepted(GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: red.id,
            path: vec![Pos {
                x: 11,
                y: 10,
                level: 0,
            }],
        },
    });
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            walk,
            events(Vec::new()),
            first,
            again,
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let record_type = rules()
        .core()
        .hero_type(h3_kernel::Handle::from_raw(info.hero_type))
        .unwrap();
    let class = u8::try_from(record_type.class.index()).unwrap();
    let id = u8::try_from(info.hero_type).unwrap();
    let blue = g.observation.players[1].colour;
    let seen = |x: u8, boat: Option<Boat>| SeenHero {
        hero: LiveHero {
            at: h3_map::model::Pos { x, y: 9, z: 0 },
            class,
            owner: blue,
            facing: Facing::Right,
            boat,
        },
        id,
        own_name: g.art.hero_names.contains_key(&id),
    };
    let boat = Boat {
        kind: 1,
        colour: blue,
    };
    assert_eq!(
        played.moves[0].sighted.heroes,
        [seen(12, None), seen(15, Some(boat)), seen(12, None)]
    );
}

#[test]
fn a_walk_s_reveal_draws_a_random_object_as_what_it_became() {
    // E24 M5 T9a (`MCL-STUB-18` lifted): the random resource's and the random monster's tiles
    // unexplored at the view's start (both drawn as the file has them, under the fog); the walk's
    // reveal explores the resource's and leaves the monster's on the fringe, where the engine shows
    // it (ADV-FOG-005: Judgement Day's Royal Griffins on Blue's day 3); both shown: each becomes
    // what a start with both in sight makes of it (the pile of its resource, the picture of its
    // creature), and the monster gives the mouse-over the start's word. An object the file does
    // not hold there gives nothing. Since E24 M6 T8 (R1-1) a random dwelling on the fringe too,
    // its own template's picture whole.
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureReveal, GameCommand, GameReveal, Pos, RevealedArea,
        RevealedView, Tile,
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let (resource, monster) = (object(&g, "AVTrndm0.def"), object(&g, "AVWmrnd0.def"));
    let anchor = |i: usize| {
        let a = g.art.objects[i].anchor;
        (u16::from(a.x), u16::from(a.y))
    };
    let dwelling = object(&g, "avrcgen0.def");
    let hidden = [anchor(resource), anchor(monster), anchor(dwelling)];
    let templates = with_dwelling(became_dwelling(&g.observation));
    let mut fogged = g.observation.clone();
    let a = &mut fogged.adventure;
    let at = |o: &Object| o.anchor.level == 0 && hidden.contains(&(o.anchor.x, o.anchor.y));
    let shown: Vec<Object> = a.objects.iter().filter(|o| at(o)).cloned().collect();
    assert_eq!(shown.len(), 3);
    a.objects.retain(|o| !at(o));
    for &(x, y) in &hidden {
        let (x, y) = (usize::from(x), usize::from(y));
        a.explored[y * usize::from(a.stride) + x / 64].0 &= !(1 << (x % 64));
    }
    let seen = RevealedView {
        explored: true,
        view: Tile::Seen {
            terrain: 2,
            road: None,
            river: None,
            blocked: false,
            visitable: false,
            no_native: false,
            winds: false,
            hole: false,
        },
    };
    let mut stray = shown[0].clone();
    stray.anchor.x = 30;
    let area = |&(x, y): &(u16, u16)| RevealedArea {
        corner: Pos { x, y, level: 0 },
        width: 1,
        tiles: vec![1],
    };
    let reveal = ServerMessage::GameReveal {
        n: 52,
        reveal: GameReveal {
            adventure: AdventureReveal {
                pictures: Default::default(),
                viewer: 0,
                palette: vec![seen],
                areas: vec![area(&hidden[0])],
                heroes: Vec::new(),
                objects: [&shown[..], &[stray]].concat(),
                boats: Vec::new(),
                towns: Vec::new(),
            },
            heroes: Vec::new(),
            towns: Vec::new(),
            garrisons: Vec::new(),
            lost: h3_protocol::wire::game::LostView::default(),
        },
    };
    let walk = AdventureCommand::MoveHero {
        hero: red,
        path: vec![Pos {
            x: 11,
            y: 10,
            level: 0,
        }],
    };
    let record = text(
        &g.header,
        &[
            snapshot(&fogged),
            accepted(GameCommand::Adventure { command: walk }),
            events(Vec::new()),
            reveal,
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates).unwrap();
    // What the start makes of the three in sight.
    let t = start_with(&g, &g.observation, &templates).unwrap().table;
    let drawn = |i: usize| {
        let class = numbers(&t["classes"][i]);
        Drawn {
            def: t["defs"][i].as_str().unwrap().to_owned(),
            own: None,
            class: u32::try_from(class[0]).unwrap(),
            subclass: u32::try_from(class[1]).unwrap(),
        }
    };
    assert_eq!(drawn(monster).class, 54);
    let word = shown.iter().find_map(|o| o.monster).unwrap().count_word;
    let first = [1, 5, 10, 20, 50, 100, 250, 500, 1000][usize::from(word)];
    assert_eq!(
        played.moves[0].sighted,
        Sighted {
            pictures: vec![
                (resource, drawn(resource)),
                (monster, drawn(monster)),
                (
                    dwelling,
                    Drawn {
                        own: Some("DW.def".to_owned()),
                        ..drawn(dwelling)
                    }
                ),
            ],
            words: vec![(monster, first)],
            ..Sighted::default()
        }
    );
    // Without the game's templates the monster keeps the file's picture and class, so no word
    // (as a start's: the hint's word is a monster's).
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &[]).unwrap();
    assert_eq!(
        played.moves[0].sighted,
        Sighted {
            pictures: vec![(resource, drawn(resource))],
            ..Sighted::default()
        }
    );
}

#[test]
fn an_answer_s_reveal_is_kept_by_its_answer() {
    // E24 M5 T4c (design §5.29): the tiles an answer's `GameReveal` explores (a Cartographer's
    // map) kept by that answer, those explored before left out; a walk's reveal is its walk's.
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureReveal, Answer, Consent, GameCommand, GameReveal, Pos,
        RevealedArea, RevealedView, Tile,
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let pos = |x, y| Pos { x, y, level: 0 };
    let seen = RevealedView {
        explored: true,
        view: Tile::Seen {
            terrain: 2,
            road: None,
            river: None,
            blocked: false,
            visitable: false,
            no_native: false,
            winds: false,
            hole: false,
        },
    };
    // A row of three from `corner`: the first two explored now, the third's sight unchanged.
    let reveal = |corner| ServerMessage::GameReveal {
        n: 52,
        reveal: GameReveal {
            adventure: AdventureReveal {
                pictures: Default::default(),
                viewer: 0,
                palette: vec![seen],
                areas: vec![RevealedArea {
                    corner,
                    width: 3,
                    tiles: vec![1, 1, 0],
                }],
                heroes: Vec::new(),
                objects: Vec::new(),
                boats: Vec::new(),
                towns: Vec::new(),
            },
            heroes: Vec::new(),
            towns: Vec::new(),
            garrisons: Vec::new(),
            lost: h3_protocol::wire::game::LostView::default(),
        },
    };
    let answer = accepted(GameCommand::Answer {
        answer: Answer::Offer {
            consent: Consent::Accept,
        },
    });
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red,
                    path: vec![pos(11, 10)],
                },
            }),
            events(Vec::new()),
            reveal(pos(20, 2)),
            answer.clone(),
            events(Vec::new()),
            reveal(pos(30, 2)),
            // A second answer's: one tile new, the other explored by the first.
            answer,
            events(Vec::new()),
            reveal(pos(31, 2)),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let at = |x, y| h3_map::model::Pos { x, y, z: 0 };
    assert_eq!(played.visits.len(), 1);
    let tiles: Vec<_> = played.visits[0].revealed.iter().map(|(t, _)| t).collect();
    assert_eq!(tiles, [&vec![at(30, 2), at(31, 2)], &vec![at(32, 2)]]);
    // The walk's, out of its hero's sight: its visit's, past its one step.
    assert_eq!(
        played.moves[0].revealed,
        [vec![], vec![at(20, 2), at(21, 2)]]
    );
}

#[test]
fn a_record_s_boats() {
    use h3_map_view::live::{Facing, LiveBoat};
    use h3_map_view::timeline::Sea;
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, AdventureReveal, Answer, Boat, Consent, GameCommand,
        GameEvent, GameReveal, Pos,
    };
    let g = game();
    let hero = |owner| {
        g.observation
            .adventure
            .heroes
            .iter()
            .find(|h| h.owner == owner)
            .unwrap()
            .id
    };
    let (red, blue) = (hero(0), hero(1));
    let pos = |x, y| Pos { x, y, level: 0 };
    let moved = |x, y| {
        accepted(GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: red,
                path: vec![pos(x, y)],
            },
        })
    };
    let adventure = |event| GameEvent::Adventure { event };
    let stepped = |x, y| {
        adventure(AdventureEvent::HeroStepped {
            hero: red,
            from: None,
            to: Some(pos(x, y)),
            points: None,
            unseen: None,
        })
    };
    let landed = |hero, facing| {
        adventure(AdventureEvent::Landed {
            hero,
            boat: 1,
            at: pos(11, 10),
            facing,
        })
    };
    let seen = |at, facing| Boat {
        tile: pos(at, at),
        kind: 0,
        facing,
    };
    let built = |at, boat_type| {
        adventure(AdventureEvent::BoatBuilt {
            tile: pos(at, at),
            boat_type,
        })
    };
    // A boat off the map's positions: left out.
    let off = Boat {
        tile: Pos {
            x: 300,
            y: 1,
            level: 0,
        },
        kind: 0,
        facing: 0,
    };
    let reveal = |boats| ServerMessage::GameReveal {
        n: 52,
        reveal: GameReveal {
            adventure: AdventureReveal {
                pictures: Default::default(),
                viewer: 0,
                palette: Vec::new(),
                areas: Vec::new(),
                heroes: Vec::new(),
                objects: Vec::new(),
                boats,
                towns: Vec::new(),
            },
            heroes: Vec::new(),
            towns: Vec::new(),
            garrisons: Vec::new(),
            lost: h3_protocol::wire::game::LostView::default(),
        },
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            // Boarded; then landed, another hero's landing beside it; a landing with no facing.
            moved(11, 10),
            events(vec![
                stepped(11, 10),
                adventure(AdventureEvent::Boarded {
                    hero: red,
                    boat: 2,
                    at: pos(11, 10),
                }),
            ]),
            moved(12, 10),
            events(vec![stepped(12, 10), landed(red, 6), landed(blue, 2)]),
            moved(13, 10),
            events(vec![
                stepped(13, 10),
                landed(red, 9),
                // One off the map's positions: none, the landing before kept.
                adventure(AdventureEvent::Landed {
                    hero: red,
                    boat: 1,
                    at: Pos {
                        x: 300,
                        y: 10,
                        level: 0,
                    },
                    facing: 0,
                }),
            ]),
            // Another hero's boarding: no walk of its own open.
            events(vec![adventure(AdventureEvent::Boarded {
                hero: blue,
                boat: 0,
                at: pos(30, 30),
            })]),
            // E24 M4 T6 (the reviewer's R3-3): a walk's reveal's boats (one with no facing left
            // out), the walk's; a boat built after it, the next walk's; one built with no walk
            // after it, the next turn table's.
            moved(14, 10),
            events(vec![stepped(14, 10)]),
            reveal(vec![seen(20, 3), seen(25, 9), off]),
            accepted(GameCommand::Answer {
                answer: Answer::Offer {
                    consent: Consent::Accept,
                },
            }),
            events(vec![built(21, 1)]),
            reveal(vec![seen(26, 0)]),
            moved(15, 10),
            events(vec![stepped(15, 10), built(27, 0)]),
            accepted(GameCommand::EndTurn {}),
            events(vec![
                built(22, 2),
                GameEvent::TurnEnded { player: 0 },
                GameEvent::TurnStarted { player: 1 },
            ]),
            // Blue's: one built at its move's end, one with no step the next table's.
            events(vec![
                adventure(AdventureEvent::HeroStepped {
                    hero: blue,
                    from: Some(pos(30, 30)),
                    to: Some(pos(31, 30)),
                    points: None,
                    unseen: None,
                }),
                built(23, 0),
            ]),
            // E24 M4 T6: a hero the start does not show lands in sight: its boat the next
            // table's too (one with no facing left out).
            events(vec![
                built(24, 1),
                adventure(AdventureEvent::HeroStepped {
                    hero: 99,
                    from: None,
                    to: Some(pos(32, 32)),
                    points: None,
                    unseen: None,
                }),
                adventure(AdventureEvent::Landed {
                    hero: 99,
                    boat: 2,
                    at: pos(33, 33),
                    facing: 6,
                }),
                adventure(AdventureEvent::Landed {
                    hero: 99,
                    boat: 2,
                    at: pos(34, 34),
                    facing: 9,
                }),
            ]),
            events(vec![
                GameEvent::TurnEnded { player: 1 },
                GameEvent::DayStarted { day: 2 },
                GameEvent::TurnStarted { player: 0 },
            ]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let seas: Vec<_> = played.moves.iter().map(|m| m.sea).collect();
    let tile = |x, y| h3_map::model::Pos { x, y, z: 0 };
    let boat = LiveBoat {
        at: tile(11, 10),
        kind: 1,
        facing: Facing::Left,
    };
    // E24 M4 T6 (the reviewer's R3-6): a landing with a facing past 7 refused where it is played.
    assert_eq!(
        seas,
        [
            Some(Sea::Board(2)),
            Some(Sea::Land(boat)),
            Some(Sea::Unfaced(9)),
            None,
            None
        ]
    );
    let boats: Vec<Vec<LiveBoat>> = played.moves.iter().map(|m| m.boats.clone()).collect();
    let empty = |at, kind, facing| LiveBoat { at, kind, facing };
    assert_eq!(
        boats,
        [
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![empty(tile(20, 20), 0, Facing::DownRight)],
            // A built boat faces as the fold builds it; one built during the walk the walk's too,
            // one revealed with no walk open its told facts' (E24 M8 T9).
            vec![
                empty(tile(21, 21), 1, Facing::Right),
                empty(tile(27, 27), 0, Facing::Right),
            ],
        ]
    );
    assert_eq!(
        played.moves[4].sighted.boats,
        [empty(tile(26, 26), 0, Facing::Up)]
    );
    let between: Vec<(usize, Vec<LiveBoat>)> = played
        .between
        .iter()
        .map(|(turn, end)| (*turn, end.boats.clone()))
        .collect();
    // The viewer's before Blue's table; Blue's stepless ones an end of its walk's (E24 M8 T9).
    assert_eq!(between, [(0, vec![empty(tile(22, 22), 2, Facing::Right)])]);
    let ends: Vec<Vec<LiveBoat>> = played.others[0].walks[0]
        .ends
        .iter()
        .map(|e| e.boats.clone())
        .collect();
    assert_eq!(
        ends,
        [
            vec![empty(tile(23, 23), 0, Facing::Right)],
            vec![
                empty(tile(24, 24), 1, Facing::Right),
                empty(tile(33, 33), 2, Facing::Left)
            ]
        ]
    );
}

#[test]
fn a_record_s_battles() {
    // E24 M4 T5b1 (design §5.20): a walk whose events begin a battle names their message; a
    // battle begun with no walk of the viewer's open (another player's) names none; an answer's is
    // a command after it. Since E24 M4 T6 (the reviewer's R5-6) a battle's commands, the viewer's
    // and the system's for it, are none of the map's.
    use h3_map_view::engine::Command;
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, Answer, Consent, GameCommand, GameEvent, Pos,
        SystemCommand,
    };
    let battle_command = || {
        accepted(GameCommand::Battle {
            command: h3_protocol::wire::Command::Defend {},
        })
    };
    let system_command = || {
        accepted(GameCommand::System {
            command: SystemCommand::Battle {
                player: 1,
                command: h3_protocol::wire::Command::Wait {},
            },
        })
    };
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let pos = |x, y| Pos { x, y, level: 0 };
    let moved = |x, y| {
        accepted(GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: red,
                path: vec![pos(x, y)],
            },
        })
    };
    let stepped = |x, y| GameEvent::Adventure {
        event: AdventureEvent::HeroStepped {
            hero: red,
            from: None,
            to: Some(pos(x, y)),
            points: None,
            unseen: None,
        },
    };
    let started = |x, y| GameEvent::BattleStarted {
        heroes: [Some(red), None],
        tile: pos(x, y),
        hidden: false,
    };
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            // A walk into a battle, its start told twice (the first kept); a walk without one.
            moved(12, 10),
            ServerMessage::GameEvents {
                n: 61,
                events: vec![stepped(11, 10), started(12, 10)],
            },
            events(vec![started(12, 10)]),
            battle_command(),
            system_command(),
            moved(11, 11),
            events(vec![stepped(11, 11)]),
            ServerMessage::GameTurn {
                n: 70,
                legal: Vec::new(),
                castable: Vec::new(),
            },
            // No walk open: none.
            events(vec![started(20, 20)]),
            // An answer's (a guards' question accepted): a command of its own after it, once.
            accepted(GameCommand::Answer {
                answer: Answer::Offer {
                    consent: Consent::Accept,
                },
            }),
            events(vec![started(13, 13)]),
            battle_command(),
            events(vec![started(13, 13)]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let battles: Vec<_> = played.moves.iter().map(|m| m.battle).collect();
    assert_eq!(battles, [Some(61), None]);
    assert_eq!(played.commands.len(), 4);
    assert_eq!(
        played.commands[2..],
        [
            Command::Answer(Answer::Offer {
                consent: Consent::Accept
            }),
            Command::Battle(51)
        ]
    );
}

#[test]
fn a_visit_s_battle_in_a_record() {
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, Answer, ArmyStack, ArmyTold, GameCommand, GameEvent, Pos,
        SkillOffer,
    };
    use h3_protocol::wire::{Outcome, Side};
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let tile = Pos {
        x: 11,
        y: 10,
        level: 0,
    };
    // Its defending hero kept (E24 M5 T8, F5, R5-1: whatever the tile's object).
    let started = GameEvent::BattleStarted {
        heroes: [Some(red), Some(7)],
        tile,
        hidden: false,
    };
    let ended = GameEvent::BattleEnded {
        heroes: [Some(red), None],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    };
    let removed = GameEvent::Adventure {
        event: AdventureEvent::ObjectRemoved {
            object_type: 30,
            anchor: tile,
        },
    };
    let flagged = GameEvent::Adventure {
        event: AdventureEvent::ObjectFlagged {
            object_type: 30,
            anchor: tile,
            owner: 0,
        },
    };
    // Its hero's first stack, fewer after the battle (E24 M8 T3d), by slot as the panels number it.
    let own = (g.observation.adventure.heroes.iter())
        .find(|h| h.id == red)
        .and_then(|h| h.own.as_ref())
        .unwrap();
    let first = own.army[0];
    let survivor = ArmyStack { count: 1, ..first };
    let mut army = [None; 7];
    army[usize::from(first.slot)] = Some(h3_map_view::live::Stack {
        creature: engine::Creatures::new(rules()).number(first.creature),
        count: 1,
    });
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            // An army told with no battle ended: no visit's (E24 M8 T3d).
            ServerMessage::GameArmies {
                n: 2,
                armies: vec![ArmyTold {
                    hero: red,
                    army: own.army.clone(),
                }],
            },
            // A walk's battle (E24 M4 T5b2): its end's events from `BattleEnded` on kept, after
            // a command of the battle's.
            accepted(GameCommand::Adventure {
                command: AdventureCommand::MoveHero {
                    hero: red,
                    path: vec![tile],
                },
            }),
            events(vec![started.clone()]),
            accepted(GameCommand::EndTurn {}),
            events(vec![removed.clone(), ended.clone(), removed.clone()]),
            // Its hero's survivors as the session told them (E24 M8 T3d), another hero's beside.
            ServerMessage::GameArmies {
                n: 52,
                armies: vec![
                    ArmyTold {
                        hero: red,
                        army: vec![survivor],
                    },
                    ArmyTold {
                        hero: u16::MAX,
                        army: Vec::new(),
                    },
                ],
            },
            // Its rest after a level-up's answer (E24 M5 T6e2): the answer's batch its battle's
            // end's, its flag the visit's; a batch after it none.
            accepted(GameCommand::Answer {
                answer: Answer::LevelUp {
                    offer: SkillOffer::First,
                },
            }),
            events(vec![flagged.clone()]),
            events(vec![removed.clone()]),
            // A battle no visit began (the turn's): none kept, its end nobody's.
            events(vec![started, ended.clone()]),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let [visit] = &played.visits[..] else {
        panic!("one visit: {:?}", played.visits);
    };
    assert_eq!(
        visit.battle,
        Some(engine::Battled {
            started: 51,
            ended: vec![ended, removed, flagged],
            tile: Some(h3_map::model::Pos { x: 11, y: 10, z: 0 }),
            guards: None,
            defender: Some(7),
            army: Some(army),
            hidden: false,
        })
    );
    assert_eq!(visit.flag, Some(0));
    // A record that told no army after the battle (before protocol v129): the army as it was.
    let untold: Vec<&str> = (record.lines())
        .filter(|l| !l.contains("GameArmies"))
        .collect();
    let loaded = engine::load(&untold.join("\n"), &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    assert_eq!(played.visits[0].battle.as_ref().unwrap().army, None);
}

#[test]
fn what_a_record_s_battles_tell() {
    use h3_map_view::engine::visits::{self, Told};
    use h3_protocol::wire::game::{AdventureEvent, Answer, Consent, GameEvent, HeroChange, Pos};
    use h3_protocol::wire::{Outcome, Side};
    let anchor = Pos {
        x: 5,
        y: 4,
        level: 0,
    };
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let end = |result| GameEvent::BattleEnded {
        heroes: [Some(0), None],
        result,
    };
    let adventure = |event| GameEvent::Adventure { event };
    let removed = adventure(AdventureEvent::ObjectRemoved {
        object_type: 30,
        anchor,
    });
    let gone = adventure(AdventureEvent::HeroRemoved {
        hero: 0,
        pos: anchor,
    });
    let flagged = adventure(AdventureEvent::ObjectFlagged {
        object_type: 84,
        anchor,
        owner: 0,
    });
    let experience = GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change: HeroChange::GainExperience { amount: 15 },
    };
    let visit = |ended: Vec<GameEvent>, answers: Vec<(Answer, Vec<GameEvent>)>| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        events: Vec::new(),
        answers,
        revealed: Vec::new(),
        flag: ended.contains(&flagged).then_some(0),
        battle: Some(engine::Battled {
            started: 4,
            ended,
            tile: None,
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        }),
        scholar: None,
        errand: None,
    };
    let fight =
        |ended: Vec<GameEvent>| match visits::told(&visit(ended, Vec::new()), [54, 139], "Rion") {
            Some(Told::Fight {
                battle,
                winner,
                taken,
                lost,
                experience,
                ..
            }) => Some((battle, winner, taken, lost, experience)),
            _ => None,
        };
    // A monster beaten and taken, the experience gained; the hero retreated and gone.
    let won = end(Outcome::Victory {
        side: Side::Attacker,
    });
    assert_eq!(
        fight(vec![won.clone(), experience.clone(), removed.clone()]),
        Some((4, 0, true, false, 15))
    );
    let retreated = end(Outcome::Retreat {
        side: Side::Attacker,
    });
    assert_eq!(
        fight(vec![retreated, gone.clone()]),
        Some((4, 1, false, true, 0))
    );
    // Every winner (a side's retreat or surrender the other's win; a draw none's).
    for (result, winner) in [
        (
            Outcome::Victory {
                side: Side::Defender,
            },
            1,
        ),
        (
            Outcome::Retreat {
                side: Side::Defender,
            },
            0,
        ),
        (
            Outcome::Surrender {
                side: Side::Attacker,
            },
            1,
        ),
        (
            Outcome::Surrender {
                side: Side::Defender,
            },
            0,
        ),
        (Outcome::Draw {}, -1),
    ] {
        assert_eq!(fight(vec![end(result)]).map(|f| f.1), Some(winner));
    }
    // Not ended yet: no battle told; any other class's begun with no question is (E24 L4).
    assert_eq!(fight(Vec::new()), None);
    assert!(matches!(
        visits::told(&visit(vec![won.clone()], Vec::new()), [96, 0], "Rion"),
        Some(Told::Fight { .. })
    ));
    // A mine's guards fought after their question accepted: its flag and resource (MCL-Q48 (a): what
    // the engine tells it gives, an abandoned mine's drawn one; without it the subclass); without a flag none; declined, or not ended: nothing of the battle.
    let accept = (
        Answer::Offer {
            consent: Consent::Accept,
        },
        Vec::new(),
    );
    let guarded = |ended: Vec<GameEvent>, answers| match visits::told(
        &visit(ended, answers),
        [53, 7],
        "Rion",
    ) {
        Some(Told::Guarded {
            battle,
            winner,
            lost,
            flag,
            resource,
            experience,
            ..
        }) => Some((battle, winner, lost, flag, resource, experience)),
        _ => None,
    };
    assert_eq!(
        guarded(
            vec![won.clone(), experience, flagged.clone()],
            vec![accept.clone()]
        ),
        Some((4, 0, false, Some(0), 7, 15))
    );
    assert_eq!(
        guarded(vec![won.clone()], vec![accept.clone()]),
        Some((4, 0, false, None, 7, 0))
    );
    let owned = |production| {
        adventure(AdventureEvent::ObjectOwned {
            object_type: 84,
            anchor,
            production,
            boat_tile: None,
        })
    };
    let sulfur = Some(Amount {
        resource: 3,
        amount: 1,
    });
    for (production, resource) in [(sulfur, 3), (None, 7)] {
        assert_eq!(
            guarded(
                vec![won.clone(), flagged.clone(), owned(production)],
                vec![accept.clone()]
            ),
            Some((4, 0, false, Some(0), resource, 0))
        );
    }
    // E24 M4 T6 (the reviewers' R5-4, R3-2): beaten by the guards, the hero gone.
    let beaten = end(Outcome::Victory {
        side: Side::Defender,
    });
    assert_eq!(
        guarded(vec![beaten, gone.clone()], vec![accept.clone()]),
        Some((4, 1, true, None, 7, 0))
    );
    let decline = (
        Answer::Offer {
            consent: Consent::Decline,
        },
        Vec::new(),
    );
    assert_eq!(guarded(vec![won.clone()], vec![decline]), None);
    assert_eq!(guarded(Vec::new(), vec![accept]), None);
    assert_eq!(guarded(vec![won], Vec::new()), None);
}

/// `record`'s messages up to its message `n` folded into its first observation (as a seat's view
/// is kept: `GameObservation::fold`, `reveal`), and the record since: a snapshot of that view
/// numbered `n`, then the later messages (E24 M5 T3b: the hot seat's host's live start).
fn live_since(record: &engine::GameRecord, n: u32) -> engine::GameRecord {
    let number = |m: &ServerMessage| match m {
        ServerMessage::GameSnapshot { n, .. }
        | ServerMessage::GameEvents { n, .. }
        | ServerMessage::GameStartEvents { n, .. }
        | ServerMessage::GameReveal { n, .. }
        | ServerMessage::GameTurn { n, .. }
        | ServerMessage::GameAccepted { n, .. }
        | ServerMessage::GameClock { n, .. } => *n,
        other => panic!("{other:?}"),
    };
    let mut view: Option<GameObservation> = None;
    for message in record.messages.iter().take_while(|m| number(m) <= n) {
        match message {
            ServerMessage::GameSnapshot { observation, .. } => view = Some(observation.clone()),
            ServerMessage::GameEvents { events, .. } => {
                let view = view.as_mut().unwrap();
                for event in events {
                    view.fold(event);
                }
            }
            ServerMessage::GameReveal { reveal, .. } => view.as_mut().unwrap().reveal(reveal),
            _ => {}
        }
    }
    let mut since = record.clone();
    since.messages.retain(|m| number(m) > n);
    since.messages.insert(
        0,
        ServerMessage::GameSnapshot {
            n,
            observation: view.unwrap(),
        },
    );
    since.header.first = n;
    since
}

#[test]
fn a_live_start_from_a_later_snapshot() {
    // E24 M5 T3b: the hot seat's host sets a view up from a later snapshot of it. A record's file
    // cut so is refused; a live start takes it, its heroes facing as the view tells (E24 M8 T10).
    let g = game();
    let text = session_record(&g, 10);
    let whole = engine::parse(&text).unwrap();
    // At the game's snapshot a live start is the record's start.
    let start_of = |loaded: &engine::Loaded| {
        engine::start(
            loaded,
            Art::File(&g.art),
            &templates(),
            &town_art(),
            records(),
            rules(),
        )
        .unwrap()
    };
    let record = engine::check(whole.clone(), &g.bytes, rules()).unwrap();
    let at_one =
        engine::live_on_file(whole.clone(), &g.bytes, rules(), engine::Live::default()).unwrap();
    // A live start is checked as a record is: another map file's refused.
    let other = engine::live_on_file(whole.clone(), b"junk", rules(), engine::Live::default());
    assert!(matches!(other, Err(Refused::Map(..))));
    assert_eq!(start_of(&at_one), start_of(&record));
    // Red's view after its End Turn of day 9, its next turn day 10's (the second week's).
    let ends: Vec<u32> = whole
        .messages
        .iter()
        .filter_map(|m| match m {
            ServerMessage::GameAccepted {
                n,
                command: h3_protocol::wire::game::GameCommand::EndTurn {},
                ..
            } => Some(*n),
            _ => None,
        })
        .collect();
    let n = ends[8] + 1;
    let since = live_since(&whole, n);
    let cut = engine::check(since.clone(), &g.bytes, rules()).unwrap();
    assert_eq!(cut.first().map(|_| ()), Err(Refused::Cut(n)));
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let loaded = engine::live_on_file(since, &g.bytes, rules(), engine::Live::default()).unwrap();
    let start = start_of(&loaded);
    let first = loaded.first().unwrap();
    assert_eq!(first.day, 9);
    let heroes = start.table["heroes"].as_array().unwrap();
    for (hero, row) in first.adventure.heroes.iter().zip(heroes) {
        let facing = numbers(row)[4];
        assert_eq!(facing, i64::from(hero.facing), "{}", hero.id);
        assert_eq!(facing, if hero.id == red { 0 } else { 2 }, "{}", hero.id);
    }
    // Red's walk north is in the snapshot: its hero where the walk left it, facing north.
    assert_eq!(numbers(&heroes[0])[..2], [10, 8]);
    // Its next turn, day 10, as the whole record's: the week's and the month's numbers by the
    // start's day.
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    assert!(played.waits);
    // The day from the date's month, week and weekday.
    let day = |t: &Value| {
        let [m, w, d] = numbers(&table(&table(t)["kingdom"])["date"])[..] else {
            panic!("a date")
        };
        (m - 1) * 28 + (w - 1) * 7 + d
    };
    assert_eq!(day(&played.turns[0]), 10);
    let all = engine::played(&record, Art::File(&g.art), rules(), &templates()).unwrap();
    let same = all.turns.iter().find(|t| day(t) == 10).unwrap();
    assert_eq!(&played.turns[0], same);
    let later = all.turns.iter().filter(|t| day(t) >= 10).count();
    assert_eq!(played.turns.len(), later);
}

#[test]
fn the_kingdom_s_heroes_in_the_hero_list_s_order() {
    // E24 M5 T3b: the kingdom's heroes in the view's hero list's order (GAM-HER-003; a live
    // start's), at a new game the types' order; since E24 M7 T7b the pointer's facts too.
    let g = panels_game(None);
    let mut o = g.observation.clone();
    let mine: Vec<u16> = o
        .adventure
        .heroes
        .iter()
        .filter(|h| h.owner == 0)
        .map(|h| h.id)
        .collect();
    assert_eq!(mine.len(), 2);
    let rows = |o: &GameObservation| -> Vec<i64> {
        let start = start(&g, o).unwrap();
        table(&start.table["kingdom"])["heroes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| numbers(r)[2])
            .collect()
    };
    // The pointer's facts name the slot's hero the panel draws (E24 M7 T7b: the hover's list
    // was by type when a hero's moves in a town had reordered the view's).
    let hovered = |o: &GameObservation| -> Vec<i64> {
        let start = start(&g, o).unwrap();
        table(&start.table["hover"])["hero_list"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| numbers(r)[0])
            .collect()
    };
    // At the game's start the list is by type: Rion (8), then Astral (40).
    assert_eq!(rows(&o), [8, 40]);
    assert_eq!(hovered(&o), [8, 40]);
    o.hero_list.reverse();
    assert_eq!(rows(&o), [40, 8]);
    assert_eq!(hovered(&o), [40, 8]);
    // A hero the list lacks comes after the listed ones.
    o.hero_list.retain(|&id| id == mine[1]);
    assert_eq!(rows(&o).len(), 2);
}

#[test]
fn a_live_visit_asks_the_question_of_the_decision_held_open() {
    // E24 M5 T4b (design §5.27): the question's facts the engine's decision's, its answers the
    // host's.
    use h3_map::model::Rewards;
    use h3_map_view::asks::{Ask, Offer as AskOffer, Reveal};
    use h3_map_view::engine::visits::{self, Answered, Kept, Laid, Told};
    use h3_map_view::live::Stack;
    use h3_protocol::wire::game::{
        Choice, ChoiceKind, CreatureCount, Decision, LevelUp, Offer, OfferKind, Pos as WirePos,
        PrimarySkill,
    };
    let anchor = WirePos {
        x: 5,
        y: 4,
        level: 0,
    };
    let choice = |kind| Decision::Choice {
        choice: Choice {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let offer = |kind| Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let gold = |amount| Amount {
        resource: 6,
        amount,
    };
    let chest = choice(ChoiceKind::Chest {
        gold: gold(1500),
        experience: 1000,
    });
    // The Arena's skills, a School of Magic's (E24 M5 T8, F3, R3-1: a School of War's Attack
    // first).
    let primary = |amount, price: Vec<Amount>, leave| {
        let skills = if leave {
            [PrimarySkill::Power, PrimarySkill::Knowledge]
        } else {
            [PrimarySkill::Attack, PrimarySkill::Defense]
        };
        choice(ChoiceKind::Primary {
            skills,
            amount,
            price,
            leave,
        })
    };
    let pandora = offer(OfferKind::OpenBox { text: None });
    let ask = |d: &Decision, class| visits::opened(d, [class, 9], Some(14), "Rion");
    // A chest's gold and experience, the Arena's gain, a School's gain and price (none: free),
    // Pandora's Box before its rewards.
    assert_eq!(
        ask(&chest, 101),
        Some(Ask::Chest {
            gold: 1500,
            experience: 1000
        })
    );
    assert_eq!(ask(&primary(2, Vec::new(), false), 4), Some(Ask::Arena(2)));
    assert_eq!(
        ask(&primary(1, vec![gold(1000)], true), 47),
        Some(Ask::School {
            gain: 1,
            price: [6, 1000],
            war: false
        })
    );
    assert_eq!(
        ask(&primary(1, Vec::new(), true), 47),
        Some(Ask::School {
            gain: 1,
            price: [6, 0],
            war: false
        })
    );
    assert_eq!(
        ask(&pandora, 6),
        Some(Ask::OpenBox {
            rewards: Rewards::default(),
            hero: "Rion".into(),
            text: None,
        })
    );
    // The yes-or-no offers: the Tomb, the Tree's price in gold or gems, a Cartographer's kind
    // (its subclass), a Border Guard, the Pyramid; a monster's creature its subclass, its count
    // the view's word's, no flight of the client's.
    assert_eq!(
        ask(&offer(OfferKind::Search {}), 108),
        Some(Ask::Tomb {
            artifact: None,
            morale: 0
        })
    );
    let gift = |resource| {
        offer(OfferKind::Gift {
            price: vec![Amount {
                resource,
                amount: 10,
            }],
        })
    };
    for (resource, gems) in [(5, true), (6, false)] {
        assert_eq!(
            ask(&gift(resource), 102),
            Some(Ask::Tree {
                gems,
                visited: false,
                poor: false
            })
        );
    }
    let reveal = offer(OfferKind::Reveal {
        price: vec![gold(1000)],
    });
    // Its price the offer's (E24 M5 T4c), none: free; what it reveals the answer's.
    assert_eq!(
        ask(&reveal, 13),
        Some(Ask::Maps {
            kind: 9,
            price: [6, 1000],
            reveal: Reveal::None
        })
    );
    assert_eq!(
        ask(&offer(OfferKind::Reveal { price: Vec::new() }), 13),
        Some(Ask::Maps {
            kind: 9,
            price: [6, 0],
            reveal: Reveal::None
        })
    );
    assert_eq!(ask(&offer(OfferKind::Pass {}), 9), Some(Ask::Pass));
    assert_eq!(
        ask(&offer(OfferKind::SearchPyramid {}), 63),
        Some(Ask::Pyramid)
    );
    let monster = |offer| Ask::Monster {
        stack: Stack {
            creature: 9,
            count: 14,
        },
        offer,
        room: true,
        flees: false,
    };
    assert_eq!(
        ask(&offer(OfferKind::Join {}), 54),
        Some(monster(AskOffer::Join))
    );
    let for_gold = |asking| {
        offer(OfferKind::JoinForGold {
            price: vec![gold(700)],
            asking,
        })
    };
    assert_eq!(ask(&for_gold(None), 54), Some(monster(AskOffer::Gold(700))));
    // Its exact number where the engine tells who asks (E24 L5, MCL-Q63 (a); 0x4A7250).
    let asking = Some(CreatureCount {
        creature: 9,
        count: 23,
    });
    let Some(Ask::Monster { stack, .. }) = ask(&for_gold(asking), 54) else {
        panic!("a monster's");
    };
    assert_eq!((stack.creature, stack.count), (9, 23));
    assert_eq!(
        ask(&offer(OfferKind::Pursue {}), 54),
        Some(monster(AskOffer::Flee))
    );
    let unseen = visits::opened(&offer(OfferKind::Join {}), [54, 9], None, "");
    assert!(matches!(
        unseen,
        Some(Ask::Monster {
            stack: Stack { count: 0, .. },
            ..
        })
    ));
    // Another object's class: since E24 M5 T8 (F3, R3-1) a choice of a primary skill by its kind,
    // another offer or choice a visit's notice; a level-up none.
    let visit_notice = Some(Ask::Notice(h3_map_view::notice::Notice::Visit));
    // A chest's by its kind too (E24 M7's review, item 3: asked again once the chest is gone).
    assert_eq!(ask(&chest, 4), ask(&chest, 101));
    assert_eq!(ask(&chest, 0), ask(&chest, 101));
    assert_eq!(
        ask(&primary(2, Vec::new(), false), 101),
        Some(Ask::Arena(2))
    );
    assert_eq!(ask(&pandora, 101), visit_notice);
    assert_eq!(ask(&offer(OfferKind::Pass {}), 6), visit_notice);
    let level = Decision::LevelUp {
        level_up: LevelUp {
            hero: 0,
            level: 2,
            primary: PrimarySkill::Attack,
            offers: [0, 1],
            levels: [1, 1],
        },
    };
    assert_eq!(ask(&level, 101), None);
    // Laid out: the walk's visit with no answer asks it, nothing kept (every answer the host's);
    // another walk's visit, unanswered, tells nothing (the record's: no answer).
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let visit = |walk| engine::Visit {
        decision: None,
        at,
        walk,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events: Vec::new(),
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        scholar: None,
        errand: None,
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let open = [(0, chest)];
    let laid = visits::lay(
        &[visit(0), visit(1)],
        Some(&open),
        |v| Some(placed(v, 3, [101, 0], false)),
        &tables.map.finds,
        |_| "Rion".into(),
    );
    let [
        Laid {
            told:
                Told::Ask {
                    ask: Ask::Chest { gold: 1500, .. },
                    answered: Answered::Open,
                    flag: None,
                },
            object: 3,
            walk: 0,
            kept,
            ..
        },
    ] = &laid[..]
    else {
        panic!("the open question alone: {laid:?}");
    };
    assert_eq!(*kept, Kept::default());
    // A decision no question asks (a level-up: its own dialog's) gives a live visit no question.
    assert_eq!(
        visits::live(&visit(0), &level, ([101, 0], None), "Rion"),
        None
    );
    // A visit that tells nothing but opens level-ups (the Tree's free level): live, its levels;
    // a record's, nothing.
    let leveled = engine::Visit {
        levels: vec![0],
        ..visit(1)
    };
    let lay = |open| {
        visits::lay(
            core::slice::from_ref(&leveled),
            open,
            |v| Some(placed(v, 3, [102, 0], false)),
            &tables.map.finds,
            |_| String::new(),
        )
    };
    let [
        Laid {
            told: Told::Levels { .. },
            levels,
            blocks: false,
            ..
        },
    ] = &lay(Some(&[]))[..]
    else {
        panic!("its levels");
    };
    assert_eq!(levels, &[0]);
    assert!(lay(None).is_empty());
    // E24 M5 T8 (F3, R3-5): a box not built (a Camp's gain on a class with no find, a Wagon's)
    // with no level-up: live, what it gives the panels at once; a record's, nothing.
    let camp = engine::Visit {
        events: vec![h3_protocol::wire::game::GameEvent::HeroChanged {
            player: 0,
            hero: 0,
            change: h3_protocol::wire::game::HeroChange::GainPrimary {
                primary: [1, 0, 0, 0],
            },
        }],
        ..visit(1)
    };
    let lay_camp = |open| {
        visits::lay(
            core::slice::from_ref(&camp),
            open,
            |v| Some(placed(v, 3, [105, 0], false)),
            &tables.map.finds,
            |_| String::new(),
        )
    };
    let [
        Laid {
            told: Told::Levels { gain },
            levels,
            ..
        },
    ] = &lay_camp(Some(&[]))[..]
    else {
        panic!("its gain");
    };
    assert_eq!((gain.skills, levels.len()), ([1, 0, 0, 0], 0));
    assert!(lay_camp(None).is_empty());
    // Nothing given, nothing told.
    assert!(
        visits::lay(
            &[visit(1)],
            Some(&[]),
            |v| Some(placed(v, 3, [105, 0], false)),
            &tables.map.finds,
            |_| String::new(),
        )
        .is_empty()
    );
}

#[test]
fn a_hire_s_question_is_asked_on_its_sources() {
    // E24 M6 T2b (design §6.4): a dwelling's (class 17) its ADVEVENT 35 by its first creature, a
    // dwelling of class 20's ADVEVENT 36 by its four (none past its list), a Refugee Camp's
    // (78) 112 by its creature, a War Machine Factory's (106) 157; each a question (style 2),
    // its OK the host's accept (no reply of the client's).
    use h3_map_view::asks::{Ask, Recruit};
    use h3_map_view::engine::visits;
    use h3_map_view::live::Stack;
    use h3_protocol::wire::game::{Decision, Offer, OfferKind, Pos as WirePos};
    use h3_ui::message::Style;
    let hire = |creatures: Vec<u16>| Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor: WirePos {
                x: 5,
                y: 4,
                level: 0,
            },
            kind: OfferKind::Hire { creatures },
        },
    };
    let none = u16::MAX;
    let cases = [
        (
            [17, 3],
            hire(vec![8, 9]),
            Ask::Hire {
                dwelling: 3,
                joins: Stack {
                    creature: 8,
                    count: 0,
                },
                free: false,
                room: true,
                flag: false,
            },
        ),
        (
            [17, 3],
            hire(Vec::new()),
            Ask::Hire {
                dwelling: 3,
                joins: Stack {
                    creature: none,
                    count: 0,
                },
                free: false,
                room: true,
                flag: false,
            },
        ),
        (
            [20, 1],
            hire(vec![116, 117, 32, 33]),
            Ask::Recruit(Recruit::Four {
                dwelling: 1,
                creatures: [116, 117, 32, 33],
            }),
        ),
        (
            [20, 0],
            hire(vec![112]),
            Ask::Recruit(Recruit::Four {
                dwelling: 0,
                creatures: [112, none, none, none],
            }),
        ),
        (
            [78, 0],
            hire(vec![5]),
            Ask::Recruit(Recruit::Camp { creature: 5 }),
        ),
        (
            [78, 0],
            hire(Vec::new()),
            Ask::Recruit(Recruit::Camp { creature: none }),
        ),
        (
            [106, 0],
            hire(vec![146, 147, 148]),
            Ask::Recruit(Recruit::Factory),
        ),
    ];
    for (class, decision, asked) in cases {
        let ask = visits::opened(&decision, class, None, "");
        assert_eq!(ask.as_ref(), Some(&asked), "{class:?}");
        assert!(asked.asks(), "{asked:?}");
        assert_eq!(asked.style(), Style::OkCancel);
    }
    // E24 M6 T8 (R1-1): a random dwelling the view could not resolve (a type of a pack's own, or
    // no template of the game's) is asked by its offer all the same, never a visit's notice, whose
    // OK declines it; its name none, not the random template's subclass's.
    for class in 216..=218 {
        let one = visits::opened(&hire(vec![0]), [class, 3], None, "");
        assert!(
            matches!(
                one,
                Some(Ask::Hire { dwelling: u32::MAX, joins, .. }) if joins.creature == 0
            ),
            "{class}: {one:?}"
        );
        let four = visits::opened(&hire(vec![32, 33, 116, 117]), [class, 3], None, "");
        assert_eq!(
            four,
            Some(Ask::Recruit(Recruit::Four {
                dwelling: u32::MAX,
                creatures: [32, 33, 116, 117],
            })),
            "{class}"
        );
    }
}

#[test]
fn every_offer_and_choice_is_asked_or_noticed_on_any_object() {
    // E24 M5 T8 (F3, R3-1): no offer or choice the engine holds open is left unseen, whatever
    // the class the view gives its object (none, a pile's, a random monster's): a choice of a
    // primary skill and a monster's offers by their kind (a School of War's Attack first), a
    // boat's and a hire's their notices, a fight's and a dwelling's guards their questions, every
    // other a visit's notice, which the engine's default closes. A monster's price its gold's
    // (R3-8): another resource not summed, the sum saturating.
    use h3_map_view::asks::{Ask, Offer as AskOffer};
    use h3_map_view::engine::visits;
    use h3_map_view::notice::{Notice, closing};
    use h3_protocol::wire::game::{
        Answer, ArenaChoice, Choice, ChoiceKind, Consent, Decision, Offer, OfferKind,
        Pos as WirePos, PrimarySkill, SchoolChoice,
    };
    let anchor = WirePos {
        x: 5,
        y: 4,
        level: 0,
    };
    let offer = |kind| Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let choice = |kind| Decision::Choice {
        choice: Choice {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let gold = vec![Amount {
        resource: 6,
        amount: 1000,
    }];
    let primary = |skills, leave| {
        choice(ChoiceKind::Primary {
            skills,
            amount: 1,
            price: Vec::new(),
            leave,
        })
    };
    let war = [PrimarySkill::Attack, PrimarySkill::Defense];
    let magic = [PrimarySkill::Power, PrimarySkill::Knowledge];
    let monster = |offer: &Ask| matches!(offer, Ask::Monster { .. });
    let notice = |n: Notice| move |a: &Ask| *a == Ask::Notice(n);
    type Kind = (Decision, Box<dyn Fn(&Ask) -> bool>);
    let kinds: Vec<Kind> = vec![
        (
            offer(OfferKind::Reveal {
                price: gold.clone(),
            }),
            Box::new(notice(Notice::Visit)),
        ),
        (offer(OfferKind::Pass {}), Box::new(notice(Notice::Visit))),
        (offer(OfferKind::Join {}), Box::new(monster)),
        (
            offer(OfferKind::JoinForGold {
                price: gold.clone(),
                asking: None,
            }),
            Box::new(monster),
        ),
        (offer(OfferKind::Pursue {}), Box::new(monster)),
        (
            offer(OfferKind::Fight {
                text: None,
                guards: None,
            }),
            Box::new(|a: &Ask| matches!(a, Ask::Text(t) if t.is_empty())),
        ),
        (
            offer(OfferKind::Gift {
                price: gold.clone(),
            }),
            Box::new(notice(Notice::Visit)),
        ),
        (offer(OfferKind::Search {}), Box::new(notice(Notice::Visit))),
        (
            offer(OfferKind::OpenBox { text: None }),
            Box::new(notice(Notice::Visit)),
        ),
        (
            offer(OfferKind::SearchPyramid {}),
            Box::new(notice(Notice::Visit)),
        ),
        // A boat elsewhere than on a Shipyard: a visit's notice since E24 M6 T6a (below, its
        // dialog on one).
        (
            offer(OfferKind::Boat {
                price: gold.clone(),
            }),
            Box::new(notice(Notice::Visit)),
        ),
        // A hire's question asked on its sources alone since E24 M6 T2b (below), a visit's
        // notice elsewhere.
        (
            offer(OfferKind::Hire { creatures: vec![0] }),
            Box::new(notice(Notice::Visit)),
        ),
        (
            offer(OfferKind::Guarded {
                creature: 0,
                count_word: 2,
            }),
            Box::new(|a: &Ask| matches!(a, Ask::Guarded { .. })),
        ),
        (
            choice(ChoiceKind::Chest {
                gold: gold[0],
                experience: 500,
            }),
            Box::new(|a: &Ask| {
                matches!(
                    a,
                    Ask::Chest {
                        gold: 1000,
                        experience: 500
                    }
                )
            }),
        ),
        (primary(war, false), Box::new(|a: &Ask| *a == Ask::Arena(1))),
        (
            primary(magic, true),
            Box::new(|a: &Ask| matches!(a, Ask::School { war: false, .. })),
        ),
        (
            primary(war, true),
            Box::new(|a: &Ask| matches!(a, Ask::School { war: true, .. })),
        ),
    ];
    for (decision, asked) in &kinds {
        for class in [0, 79, 71] {
            let ask = visits::opened(decision, [class, 0], None, "");
            assert!(
                ask.as_ref().is_some_and(asked),
                "{class}: {decision:?} {ask:?}"
            );
        }
        // A visit's notice an offer's alone (E24 M7's review, item 3: never a choice's), declined.
        if visits::opened(decision, [0, 0], None, "") == Some(Ask::Notice(Notice::Visit)) {
            let declined = Answer::Offer {
                consent: Consent::Decline,
            };
            assert_eq!(closing(decision), Some(declined), "{decision:?}");
        }
    }
    assert_eq!(
        closing(&primary(war, false)),
        Some(Answer::Arena {
            choice: ArenaChoice::Attack
        })
    );
    assert_eq!(
        closing(&primary(war, true)),
        Some(Answer::School {
            choice: SchoolChoice::Leave
        })
    );
    // A monster's price for gold: its gold's alone, saturating.
    let priced = |price: Vec<Amount>| {
        let asked = OfferKind::JoinForGold {
            price,
            asking: None,
        };
        visits::opened(&offer(asked), [54, 9], None, "")
    };
    let gems = Amount {
        resource: 5,
        amount: 7,
    };
    let Some(Ask::Monster {
        offer: AskOffer::Gold(paid),
        ..
    }) = priced(vec![gems, gold[0]])
    else {
        panic!("a monster's offer");
    };
    assert_eq!(paid, 1000);
    let most = Amount {
        resource: 6,
        amount: u32::MAX,
    };
    let Some(Ask::Monster {
        offer: AskOffer::Gold(paid),
        ..
    }) = priced(vec![most, most])
    else {
        panic!("a monster's offer");
    };
    assert_eq!(paid, i32::MAX);
}

#[test]
fn a_live_shipyard_s_dialog_and_its_boxes() {
    // E24 M6 T6a (design-m6 §6.31): a Shipyard's boat offer its dialog at the offer's price, its
    // boat tile the answer's `BoatBuilt`; a visit blocked (no tile, the tile taken) or refused
    // (the treasury short) its box, answered by its OK.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_map_view::shipyard::Visit;
    use h3_protocol::wire::game::{
        AdventureEvent, Amount, Answer, Consent, Decision, GameEvent, Offer, OfferKind,
        Pos as WirePos, ShipyardBlock,
    };
    let anchor = WirePos {
        x: 7,
        y: 7,
        level: 0,
    };
    let price = vec![
        Amount {
            resource: 6,
            amount: 1000,
        },
        Amount {
            resource: 0,
            amount: 10,
        },
        Amount {
            resource: 5,
            amount: 3,
        },
    ];
    let boat = Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor,
            kind: OfferKind::Boat { price },
        },
    };
    let asked = |tile| Ask::Shipyard {
        visit: Visit::Dialog { tile },
        flag: false,
        hero: "Rion".to_owned(),
        price: [1000, 10],
    };
    assert_eq!(
        visits::opened(&boat, [87, 0], None, "Rion"),
        Some(asked(None))
    );
    let visit = |answers: Vec<(Answer, Vec<GameEvent>)>, events: Vec<GameEvent>| engine::Visit {
        decision: None,
        at: h3_map::model::Pos { x: 6, y: 7, z: 0 },
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events,
        answers,
        revealed: Vec::new(),
        battle: None,
        scholar: None,
        errand: None,
    };
    let told = |v: &engine::Visit| match visits::live(v, &boat, ([87, 0], None), "Rion") {
        Some(Told::Ask { ask, answered, .. }) => Some((ask, answered)),
        _ => None,
    };
    assert_eq!(
        told(&visit(Vec::new(), Vec::new())),
        Some((asked(None), Answered::Open))
    );
    let accept = Answer::Offer {
        consent: Consent::Accept,
    };
    let built = GameEvent::Adventure {
        event: AdventureEvent::BoatBuilt {
            tile: WirePos {
                x: 4,
                y: 6,
                level: 0,
            },
            boat_type: 1,
        },
    };
    let tile = h3_map::model::Pos { x: 4, y: 6, z: 0 };
    let answered = GameEvent::OfferAnswered {
        player: 0,
        object_type: 1,
        anchor,
        accepted: true,
    };
    assert_eq!(
        told(&visit(vec![(accept, vec![answered, built])], Vec::new())),
        Some((asked(Some(tile)), Answered::Yes))
    );
    let decline = Answer::Offer {
        consent: Consent::Decline,
    };
    assert_eq!(
        told(&visit(vec![(decline, Vec::new())], Vec::new())),
        Some((asked(None), Answered::No))
    );
    // A visit that builds no boat: its box, the record's events.
    let blocked = |reason| GameEvent::Adventure {
        event: AdventureEvent::ShipyardBlocked {
            object_type: 1,
            anchor,
            reason,
        },
    };
    let refused = GameEvent::OfferRefused {
        player: 0,
        hero: 0,
        object_type: 1,
        anchor,
    };
    for (event, shown) in [
        (blocked(ShipyardBlock::NoTile), Visit::Blocked),
        (blocked(ShipyardBlock::Taken), Visit::Taken),
        (refused, Visit::Poor),
    ] {
        let Some(Told::Ask {
            ask: Ask::Shipyard { visit, hero, .. },
            answered: Answered::Yes,
            ..
        }) = visits::told(&visit(Vec::new(), vec![event]), [87, 0], "Rion")
        else {
            panic!("a Shipyard's box");
        };
        assert_eq!((visit, hero.as_str()), (shown, "Rion"));
    }
    // Nothing told: nothing shown.
    assert_eq!(
        visits::told(&visit(Vec::new(), Vec::new()), [87, 0], "Rion"),
        None
    );
}

#[test]
fn a_record_s_shipyard_opens_its_dialog() {
    // E24 M6 T9 (design-m6 §6.59): a record's boat offer shows the dialog the game showed: Build
    // with the boat and what it cost by the answer's events, Cancel with neither; the boat the
    // answer's, so the walk's end does not put it there before the dialog.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_map_view::shipyard::Visit;
    use h3_protocol::wire::game::{
        AdventureCommand, AdventureEvent, Answer, Consent, GameCommand, GameEvent, Pos as WirePos,
    };
    let g = game();
    let red = (g.observation.adventure.heroes.iter())
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let pos = |x, y| WirePos { x, y, level: 0 };
    let anchor = pos(12, 10);
    let answered = |accepted| GameEvent::OfferAnswered {
        player: 0,
        object_type: 1,
        anchor,
        accepted,
    };
    let paid = |resource, amount| GameEvent::ResourcePaid {
        player: 0,
        resource,
        amount,
    };
    let built = GameEvent::Adventure {
        event: AdventureEvent::BoatBuilt {
            tile: pos(4, 6),
            boat_type: 1,
        },
    };
    let answer = |consent| Answer::Offer { consent };
    let played = |consent, after: Vec<GameEvent>| {
        let walk = AdventureCommand::MoveHero {
            hero: red,
            path: vec![pos(11, 10)],
        };
        let stepped = GameEvent::Adventure {
            event: AdventureEvent::HeroStepped {
                hero: red,
                from: None,
                to: Some(pos(11, 10)),
                points: None,
                unseen: None,
            },
        };
        let record = text(
            &g.header,
            &[
                snapshot(&g.observation),
                accepted(GameCommand::Adventure { command: walk }),
                events(vec![stepped]),
                accepted(GameCommand::Answer {
                    answer: answer(consent),
                }),
                events(after),
                accepted(GameCommand::EndTurn {}),
                events(vec![GameEvent::TurnEnded { player: 0 }]),
            ],
        );
        let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
        engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap()
    };
    let dialog = |played: &engine::Played| {
        let told = visits::told(&played.visits[0], [87, 0], "Rion");
        let Some(Told::Ask {
            ask: Ask::Shipyard { visit, price, .. },
            answered,
            ..
        }) = told
        else {
            panic!("no dialog: {told:?}");
        };
        (visit, price, answered)
    };
    let tile = Some(h3_map::model::Pos { x: 4, y: 6, z: 0 });
    let yes = played(
        Consent::Accept,
        vec![answered(true), built, paid(6, 900), paid(0, 7)],
    );
    let shown = (Visit::Dialog { tile }, [900, 7], Answered::Yes);
    assert_eq!(dialog(&yes), shown);
    let boats = |p: &engine::Played| {
        let walked: usize = p.moves.iter().map(|m| m.boats.len()).sum();
        walked
            + p.between
                .iter()
                .map(|(_, end)| end.boats.len())
                .sum::<usize>()
    };
    assert_eq!(boats(&yes), 0);
    let no = played(Consent::Decline, vec![answered(false)]);
    let shown = (
        Visit::Dialog { tile: None },
        h3_map_view::shipyard::PRICE,
        Answered::No,
    );
    assert_eq!(dialog(&no), shown);
}

#[test]
fn a_live_visit_s_notice_of_a_decision_the_view_does_not_ask() {
    // E24 M5 T4c (design §5.28): a boat's, a hire's, a window's notice, whatever the object, its
    // every answer its OK's; laid out from beside where the object blocks its tile, a meeting's on
    // no object; a town entered its screen's notice. Since E24 M5 T6e1 a fight's is a question
    // (`a_live_visit_s_guards_question`).
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Kept, Laid, NO_OBJECT, Told};
    use h3_map_view::notice::Notice;
    use h3_protocol::wire::game::{
        Answer, Consent, Decision, GameEvent, Offer, OfferKind, Pos as WirePos,
    };
    let offer = |kind| Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor: WirePos {
                x: 5,
                y: 4,
                level: 0,
            },
            kind,
        },
    };
    let boat = offer(OfferKind::Boat { price: Vec::new() });
    let meeting = Decision::Meeting { heroes: [0, 1] };
    for (decision, class, notice) in [
        (&boat, 79, Notice::Visit),
        (&boat, 54, Notice::Visit),
        (&meeting, 0, Notice::Meeting),
    ] {
        assert_eq!(
            visits::opened(decision, [class, 0], None, "Rion"),
            Some(Ask::Notice(notice))
        );
    }
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let visit = |walk, answers: Vec<(Answer, Vec<GameEvent>)>| engine::Visit {
        decision: None,
        at,
        walk,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events: Vec::new(),
        answers,
        revealed: Vec::new(),
        battle: None,
        scholar: None,
        errand: None,
    };
    let decline = Answer::Offer {
        consent: Consent::Decline,
    };
    let told = |v: &engine::Visit, d: &Decision| match visits::live(v, d, ([79, 0], None), "") {
        Some(Told::Ask { ask, answered, .. }) => Some((ask, answered)),
        _ => None,
    };
    let shipyard = Ask::Notice(Notice::Visit);
    assert_eq!(
        told(&visit(0, Vec::new()), &boat),
        Some((shipyard.clone(), Answered::Open))
    );
    assert_eq!(
        told(&visit(0, vec![(decline, Vec::new())]), &boat),
        Some((shipyard, Answered::Yes))
    );
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let lay = |visits: &[engine::Visit], open: Option<&[(usize, Decision)]>, beside| {
        visits::lay(
            visits,
            open,
            |v: &engine::Visit| match v.at.x {
                5 => Some(placed(v, 3, [79, 0], beside)),
                _ => None,
            },
            &tables.map.finds,
            |_| String::new(),
        )
    };
    // A boat's notice on a pile's tile: from beside where the walk stops one short of it; on its
    // entrance, not.
    let open = [(0, boat.clone())];
    for beside in [true, false] {
        let [
            Laid {
                told:
                    Told::Ask {
                        ask: Ask::Notice(Notice::Visit),
                        answered: Answered::Open,
                        ..
                    },
                object: 3,
                blocks,
                kept,
                ..
            },
        ] = &lay(&[visit(0, Vec::new())], Some(&open), beside)[..]
        else {
            panic!("the boat's notice");
        };
        assert_eq!((*blocks, *kept), (beside, Kept::default()));
    }
    // A monster's offer on the way (its zone entered): told where the engine's walk ended, on its
    // tile or from beside by the engine's walk.
    let zone = h3_map::model::Pos { x: 4, ..at };
    let join = [(0, offer(OfferKind::Join {}))];
    for beside in [false, true] {
        let laid = visits::lay(
            &[visit(0, Vec::new())],
            Some(&join),
            |_| {
                Some(visits::Placed {
                    at: zone,
                    object: 3,
                    class: [54, 9],
                    word: Some(14),
                    beside,
                })
            },
            &tables.map.finds,
            |_| String::new(),
        );
        let [
            Laid {
                at,
                blocks,
                told:
                    Told::Ask {
                        ask: Ask::Monster { .. },
                        ..
                    },
                ..
            },
        ] = &laid[..]
        else {
            panic!("the monster's offer");
        };
        assert_eq!((*at, *blocks), (zone, beside));
    }
    // A meeting on no object's entrance: on none, from beside; another walk's visit there, or a
    // record's, nothing.
    let elsewhere = h3_map::model::Pos { x: 9, ..at };
    let met = [engine::Visit {
        at: elsewhere,
        ..visit(1, Vec::new())
    }];
    let open = [(1, meeting.clone())];
    let [
        Laid {
            told:
                Told::Ask {
                    ask: Ask::Notice(Notice::Meeting),
                    ..
                },
            object: NO_OBJECT,
            blocks: true,
            ..
        },
    ] = &lay(&met, Some(&open), false)[..]
    else {
        panic!("the meeting's notice");
    };
    // One on a teleporter's exit (R-l1-3) where its entrance's walk ended, not from beside; a hero met
    // on an object's entrance from beside it.
    for beside in [false, true] {
        let here = [(0, meeting.clone())];
        let laid = lay(&[visit(0, Vec::new())], Some(&here), beside);
        assert_eq!((laid[0].object, laid[0].blocks), (3, beside));
    }
    assert!(lay(&met, Some(&[(0, meeting)]), false).is_empty());
    assert!(lay(&met, None, false).is_empty());
    // A town entered (live, nothing else told): the town screen's notice; a record's, nothing.
    let town = |open| {
        visits::lay(
            &[visit(0, Vec::new())],
            open,
            |v| Some(placed(v, 2, [98, 1], false)),
            &tables.map.finds,
            |_| String::new(),
        )
    };
    let [
        Laid {
            told: Told::Notice(Notice::Town),
            blocks: false,
            kept,
            ..
        },
    ] = &town(Some(&[]))[..]
    else {
        panic!("the town's notice");
    };
    assert_eq!(*kept, Kept::default());
    assert!(town(None).is_empty());
    // Since E24 M7 T3a2 a town entered with level-ups (the Academy's): its notice first, the
    // levels kept for after it.
    let leveled = visits::lay(
        &[engine::Visit {
            levels: vec![0],
            ..visit(0, Vec::new())
        }],
        Some(&[]),
        |v| Some(placed(v, 2, [98, 1], false)),
        &tables.map.finds,
        |_| String::new(),
    );
    let [
        Laid {
            told: Told::Notice(Notice::Town),
            levels,
            ..
        },
    ] = &leveled[..]
    else {
        panic!("the town's notice before its levels");
    };
    assert_eq!(levels, &[0]);
}

#[test]
fn a_den_of_thieves_tells_its_guild() {
    // E24 M7 T6b4 (design-m7 §7.44): a Den of Thieves' visit tells the guild its events fold
    // (`ThievesGuildSeen`, then its parts up to the next other event), live or a record's; laid
    // on its own tile (the hero enters it), no answer kept. A visit without one tells none.
    use h3_map_view::engine::visits::{self, Kept, Laid, Told};
    use h3_protocol::wire::game::{
        GameEvent, GuildHero, GuildPart, GuildPlayer, GuildRanking, GuildRow, PlayerKind,
        ThievesGuild,
    };
    let place = |row, of, place| GameEvent::GuildPartSeen {
        player: 0,
        part: GuildPart::Place { row, of, place },
    };
    let shown = GuildPlayer {
        hero: Some(GuildHero {
            hero: Some(3),
            hero_type: 7,
            skills: Some([1, 2, 3, 4]),
        }),
        kind: Some(PlayerKind::Human),
        creature: Some(12),
    };
    let events = vec![
        GameEvent::DayStarted { day: 2 },
        GameEvent::ThievesGuildSeen {
            player: 0,
            level: 5,
        },
        place(GuildRow::Towns, 0, 1),
        place(GuildRow::Towns, 1, 0),
        place(GuildRow::Heroes, 0, 0),
        place(GuildRow::Heroes, 1, 0),
        GameEvent::GuildPartSeen {
            player: 0,
            part: GuildPart::Player { of: 0, shown },
        },
        GameEvent::GuildPartSeen {
            player: 0,
            part: GuildPart::Player {
                of: 1,
                shown: GuildPlayer {
                    hero: None,
                    kind: Some(PlayerKind::Warrior),
                    creature: None,
                },
            },
        },
        GameEvent::DayStarted { day: 3 },
        place(GuildRow::Gold, 0, 0),
    ];
    let guild = ThievesGuild {
        level: 5,
        rows: vec![
            GuildRanking {
                row: GuildRow::Towns,
                places: vec![1, 0],
            },
            GuildRanking {
                row: GuildRow::Heroes,
                places: vec![0, 0],
            },
        ],
        of: vec![0, 1],
        players: vec![
            shown,
            GuildPlayer {
                hero: None,
                kind: Some(PlayerKind::Warrior),
                creature: None,
            },
        ],
    };
    assert_eq!(visits::thieves(&events), Some(guild.clone()));
    assert_eq!(visits::thieves(&events[..1]), None);
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let visit = |events: Vec<GameEvent>| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        events,
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        flag: None,
        scholar: None,
        errand: None,
    };
    assert_eq!(
        visits::told(&visit(events.clone()), [97, 0], "Rion"),
        Some(Told::Thieves(guild.clone()))
    );
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    for open in [None, Some(&[][..])] {
        let laid = visits::lay(
            &[visit(events.clone())],
            open,
            |v| Some(placed(v, 2, [97, 0], false)),
            &tables.map.finds,
            |_| String::new(),
        );
        let [
            Laid {
                told: Told::Thieves(told),
                blocks: false,
                kept,
                ..
            },
        ] = &laid[..]
        else {
            panic!("the Den's guild");
        };
        assert_eq!(told, &guild);
        assert_eq!(*kept, Kept::default());
    }
}

#[test]
fn an_obelisk_tells_whether_it_is_the_player_s_first_visit() {
    // E24 L8 (design-last §9.82; `visit_object` 0x4A9872): its puzzle map after the first alone; a
    // step's other events before it change nothing.
    use h3_map_view::engine::visits::{self, Laid, Told};
    use h3_protocol::wire::game::{AdventureEvent, GameEvent, Pos as WirePos};
    let anchor = WirePos {
        x: 5,
        y: 4,
        level: 0,
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    for first in [true, false] {
        let dug = AdventureEvent::Dug {
            hero: 0,
            hole: None,
            at: anchor,
            found: None,
        };
        let visited = AdventureEvent::ObeliskVisited {
            hero: 0,
            object_type: 3,
            anchor,
            first,
        };
        let visit = engine::Visit {
            at: h3_map::model::Pos { x: 5, y: 4, z: 0 },
            walk: 0,
            hero: 0,
            hero_type: None,
            held: engine::Held::default(),
            levels: Vec::new(),
            events: [dug, visited]
                .map(|event| GameEvent::Adventure { event })
                .to_vec(),
            answers: Vec::new(),
            revealed: Vec::new(),
            battle: None,
            flag: None,
            scholar: None,
            errand: None,
            decision: None,
        };
        let told = visits::told(&visit, [57, 0], "Rion");
        assert_eq!(told, Some(Told::Obelisk { first }));
        for open in [None, Some(&[][..])] {
            let laid = visits::lay(
                std::slice::from_ref(&visit),
                open,
                |v| Some(placed(v, 2, [57, 0], false)),
                &tables.map.finds,
                |_| String::new(),
            );
            let [
                Laid {
                    told,
                    blocks: false,
                    ..
                },
            ] = &laid[..]
            else {
                panic!("the Obelisk's visit");
            };
            assert_eq!(told, &Told::Obelisk { first });
        }
    }
}

#[test]
fn a_live_visit_s_guards_question() {
    // E24 M5 T6e1 (design §5.37): the guards' questions asked in play, no notice: a mine's, a
    // creature bank's (its kind the subclass), Dragon Utopia's, a search kind's, a dwelling's
    // guards (the offer's creature numbered, the first count of its word; class 20's named by
    // CrGen4), every other object's (a pile's, an artifact's, a scroll's: no text of the offer's,
    // MCL-Q62). Accepted, the record's answer its OK, the battle it began the OK's.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Kept, Laid, Told};
    use h3_map_view::live::Stack;
    use h3_map_view::notice::Notice;
    use h3_protocol::wire::game::{
        Answer, Consent, Decision, GameEvent, Offer, OfferKind, Pos as WirePos,
    };
    let anchor = WirePos {
        x: 5,
        y: 4,
        level: 0,
    };
    let offer = |kind| Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let fight = offer(OfferKind::Fight {
        text: None,
        guards: None,
    });
    let search = offer(OfferKind::Search {});
    let peasants = handle("ab:peasant");
    let guarded = offer(OfferKind::Guarded {
        creature: peasants,
        count_word: 2,
    });
    let ask = |d: &Decision, class| visits::opened(d, [class, 9], None, "Rion");
    assert_eq!(ask(&fight, 53), Some(Ask::Mine));
    assert_eq!(
        ask(&fight, 16),
        Some(Ask::Bank {
            kind: 9,
            looted: false
        })
    );
    assert_eq!(ask(&fight, 25), Some(Ask::Utopia));
    for class in [79, 5, 93] {
        assert_eq!(ask(&fight, class), Some(Ask::Text(String::new())));
    }
    for class in [24, 84, 85] {
        assert_eq!(ask(&search, class), Some(Ask::Search(class)));
    }
    for d in [&fight, &search, &guarded] {
        assert_eq!(Notice::of(d), None, "{d:?}");
    }
    // A dwelling's guards: the creature as the view numbers it (the original's 139 for the
    // packs' handle 140), its count word's first count (2: 10).
    let numbered = engine::Creatures::new(rules()).decision(&guarded);
    let dwelling = |several| Ask::Guarded {
        dwelling: 9,
        guards: Stack {
            creature: 139,
            count: 10,
        },
        several,
    };
    assert_eq!(ask(&numbered, 17), Some(dwelling(false)));
    assert_eq!(ask(&numbered, 20), Some(dwelling(true)));
    // E24 M8 T3b (MCL-Q62 (a), MCL-Q84 (a)): the object's own text as the session told it; else a
    // guarded artifact's guards' first stack, numbered as a dwelling's (a random artifact's too),
    // a scroll's or a pile's none (no text).
    let told = offer(OfferKind::Fight {
        text: Some("Turn back".into()),
        guards: None,
    });
    for class in [79, 5, 93] {
        assert_eq!(ask(&told, class), Some(Ask::Text("Turn back".into())));
    }
    let artifact = offer(OfferKind::Fight {
        text: None,
        guards: Some(GuardsSeen {
            creature: peasants,
            count_word: 2,
        }),
    });
    let numbered = engine::Creatures::new(rules()).decision(&artifact);
    let first = Ask::Artifact(Stack {
        creature: 139,
        count: 10,
    });
    for class in [5, 65, 69] {
        assert_eq!(ask(&numbered, class), Some(first.clone()));
    }
    for class in [79, 93] {
        assert_eq!(ask(&numbered, class), Some(Ask::Text(String::new())));
    }
    let pandora = offer(OfferKind::OpenBox {
        text: Some("A box".into()),
    });
    assert!(matches!(
        ask(&pandora, 6),
        Some(Ask::OpenBox { text: Some(t), .. }) if t == "A box"
    ));
    let few = offer(OfferKind::Guarded {
        creature: 0,
        count_word: 0,
    });
    assert!(matches!(
        ask(&few, 17),
        Some(Ask::Guarded {
            guards: Stack { count: 1, .. },
            ..
        })
    ));
    // A hire's creatures numbered (E24 M6 T2b): the packs' handle 140 the original's 139.
    let hire = offer(OfferKind::Hire {
        creatures: vec![140, 140],
    });
    assert_eq!(
        engine::Creatures::new(rules()).decision(&hire),
        offer(OfferKind::Hire {
            creatures: vec![139, 139]
        })
    );
    // Every other decision numbered as the engine's, an offer's or another's.
    assert_eq!(engine::Creatures::new(rules()).decision(&fight), fight);
    let level = Decision::LevelUp {
        level_up: h3_protocol::wire::game::LevelUp {
            hero: 0,
            level: 2,
            primary: h3_protocol::wire::game::PrimarySkill::Attack,
            offers: [0, 1],
            levels: [1, 1],
        },
    };
    assert_eq!(engine::Creatures::new(rules()).decision(&level), level);
    // A mine's question live: open, every answer the host's; accepted, its OK kept and the
    // battle the answer began its OK's (no result until hosted).
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let visit = |answers: Vec<(Answer, Vec<GameEvent>)>, battle| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events: Vec::new(),
        answers,
        revealed: Vec::new(),
        battle,
        scholar: None,
        errand: None,
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let open = [(0, fight.clone())];
    let lay = |v: engine::Visit| {
        visits::lay(
            &[v],
            Some(&open),
            |v| Some(placed(v, 3, [53, 7], false)),
            &tables.map.finds,
            |_| String::new(),
        )
    };
    let [
        Laid {
            told:
                Told::Ask {
                    ask: Ask::Mine,
                    answered: Answered::Open,
                    ..
                },
            kept,
            ..
        },
    ] = &lay(visit(Vec::new(), None))[..]
    else {
        panic!("the mine's question");
    };
    assert_eq!(*kept, Kept::default());
    let accept = Answer::Offer {
        consent: Consent::Accept,
    };
    let started = GameEvent::BattleStarted {
        heroes: [Some(0), None],
        tile: anchor,
        hidden: false,
    };
    let fought = visit(
        vec![(accept, vec![started])],
        Some(engine::Battled {
            started: 4,
            ended: Vec::new(),
            tile: Some(at),
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        }),
    );
    let [
        Laid {
            told:
                Told::Ask {
                    ask: Ask::Mine,
                    answered: Answered::Yes,
                    ..
                },
            kept,
            ..
        },
    ] = &lay(fought.clone())[..]
    else {
        panic!("the mine's question answered");
    };
    assert!(kept.yes && !kept.no && !kept.second);
    assert_eq!(
        visits::answer_fight(&fought, 0),
        Some(Told::Fight {
            battle: 4,
            winner: -1,
            taken: false,
            lost: false,
            experience: 0,
            beaten: false,
            captured: None,
            army: None,
            hidden: false,
        })
    );
}

#[test]
fn a_record_s_guards_question_as_play_s() {
    // E24 M5 T6e3 (design §5.37): a record holds no offer, so its guards' question accepted and
    // fought is play's by the object's class: a creature bank's, Dragon Utopia's, a search
    // kind's, a dwelling's guards (the battle's first snapshot's, the first count of its count's
    // word), every other object's (no text: the client gives the map's); its OK the battle's.
    // Not one: a mine's (its own), Pandora's Box's (its rewards'), a monster's, a declined answer,
    // an answer that began no battle. An event's guards' battle a fight on its tile.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Laid, Told};
    use h3_map_view::live::Stack;
    use h3_protocol::wire::game::{Answer, Consent, GameEvent, Pos as WirePos};
    use h3_protocol::wire::{Outcome, Side};
    let anchor = WirePos {
        x: 5,
        y: 4,
        level: 0,
    };
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let started = GameEvent::BattleStarted {
        heroes: [Some(0), None],
        tile: anchor,
        hidden: false,
    };
    let won = GameEvent::BattleEnded {
        heroes: [Some(0), None],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    };
    let answer = |consent| Answer::Offer { consent };
    let visit = |answers: Vec<(Answer, Vec<GameEvent>)>, guards| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events: Vec::new(),
        answers,
        revealed: Vec::new(),
        battle: Some(engine::Battled {
            started: 4,
            ended: vec![won.clone()],
            tile: Some(at),
            guards,
            defender: None,
            army: None,
            hidden: false,
        }),
        scholar: None,
        errand: None,
    };
    let fought = visit(
        vec![(answer(Consent::Accept), vec![started.clone()])],
        Some((139, 12)),
    );
    let told = |v: &engine::Visit, class| visits::told(v, [class, 9], "Rion");
    let yes = |ask| {
        Some(Told::Ask {
            ask,
            answered: Answered::Yes,
            flag: None,
        })
    };
    assert_eq!(
        told(&fought, 16),
        yes(Ask::Bank {
            kind: 9,
            looted: false
        })
    );
    assert_eq!(told(&fought, 25), yes(Ask::Utopia));
    for class in [24, 84, 85] {
        assert_eq!(told(&fought, class), yes(Ask::Search(class)));
    }
    for class in [79, 5, 93] {
        assert_eq!(told(&fought, class), yes(Ask::Text(String::new())));
    }
    let dwelling = |several| Ask::Guarded {
        dwelling: 9,
        guards: Stack {
            creature: 139,
            count: 10,
        },
        several,
    };
    assert_eq!(told(&fought, 17), yes(dwelling(false)));
    assert_eq!(told(&fought, 20), yes(dwelling(true)));
    // A few (fewer than five): the first word's count, 1.
    let few = visit(
        vec![(answer(Consent::Accept), vec![started.clone()])],
        Some((139, 3)),
    );
    assert!(matches!(
        told(&few, 17),
        Some(Told::Ask {
            ask: Ask::Guarded {
                guards: Stack { count: 1, .. },
                ..
            },
            ..
        })
    ));
    // Without the battle's snapshot a dwelling's tells nothing of it.
    let unseen = visit(vec![(answer(Consent::Accept), vec![started.clone()])], None);
    assert_eq!(told(&unseen, 17), None);
    // A mine's its own; Pandora's Box's its rewards'; a monster's a fight.
    assert!(matches!(
        told(&fought, 53),
        Some(Told::Guarded { winner: 0, .. })
    ));
    assert!(matches!(
        told(&fought, 6),
        Some(Told::Ask {
            ask: Ask::OpenBox { .. },
            answered: Answered::Yes,
            ..
        })
    ));
    assert!(matches!(
        told(&fought, 54),
        Some(Told::Fight { winner: 0, .. })
    ));
    // Declined, or an OK that began no battle: no guards' question.
    let declined = visit(vec![(answer(Consent::Decline), Vec::new())], None);
    assert_eq!(told(&declined, 16), None);
    let calm = visit(vec![(answer(Consent::Accept), Vec::new())], Some((139, 12)));
    assert_eq!(told(&calm, 16), None);
    // An event's guards: a fight, on its tile (not from beside), as play's.
    let event = visit(Vec::new(), None);
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let laid = visits::lay(
        &[event],
        None,
        |v| Some(placed(v, 3, [26, 0], false)),
        &tables.map.finds,
        |_| String::new(),
    );
    let [
        Laid {
            told: Told::Fight { winner: 0, .. },
            blocks: false,
            ..
        },
    ] = &laid[..]
    else {
        panic!("the event's fight: {laid:?}");
    };
}

/// A Monastery whose guards the engine draws, north of Red's hero (E24 M5 T6e3).
const MONASTERY: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [5, 5], class = 2, map_army = [[3, 50], [3, 50], [3, 50]] },
    { at = [32, 32], owner = 1 },
]
view = [0, 0, 0]

[[objects]]
def = "AVGmonk0.def"
at = [5, 4]
"#;

#[test]
fn a_record_s_dwelling_guards_by_its_battle() {
    // E24 M5 T6e3 (design §5.37): a record's dwelling's guards' question accepted; the battle's
    // first snapshot (the engine's) gives its guards, the defender's first stack's creature by the
    // original's number (8: Monks, the Monastery's) and its whole count, which the record player
    // asks as play's ADVEVENT 422.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_protocol::session::game::{Clock, CommandBounds, GameOptions, GameSession, Spectators};
    use h3_protocol::wire::game::{AdventureCommand, Answer, Consent, GameCommand, Pos as WirePos};
    let monastery = "AVGmonk0.def 001111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 011111111 17 35 0 0";
    let mut lines = templates();
    lines.push(ObjectTemplate::from_objects_txt(monastery).unwrap());
    let (map, extras) = Situation::parse(MONASTERY)
        .unwrap()
        .build(&BTreeMap::new(), &lines)
        .unwrap();
    let g = game_on(writer::gzip(&writer::write_with(&map, &extras).unwrap()));
    let rules = rules();
    let raw = h3_map::read(&g.bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let options = GameOptions {
        game: 3,
        checkpoint_every: 0,
        record_bytes: usize::MAX,
        clock: Clock::UNLIMITED,
        commands: CommandBounds::NONE,
        spectators: Spectators::NONE,
    };
    let mut out = Vec::new();
    let mut session = GameSession::start_endless(
        rules,
        &setup,
        7,
        g.header.manifest.clone(),
        options,
        &mut out,
    )
    .unwrap();
    let red = PlayerId::new(0);
    let hero = (g.observation.adventure.heroes.iter())
        .find(|h| h.owner == 0)
        .unwrap()
        .id;
    let path = vec![WirePos {
        x: 5,
        y: 4,
        level: 0,
    }];
    let walk = GameCommand::Adventure {
        command: AdventureCommand::MoveHero { hero, path },
    };
    session.play(red, 1, walk, &mut out).unwrap();
    let accept = GameCommand::Answer {
        answer: Answer::Offer {
            consent: Consent::Accept,
        },
    };
    session.play(red, 2, accept, &mut out).unwrap();
    // Retreated: the battle's last snapshot after its end is none of the guards'.
    let retreat = GameCommand::Battle {
        command: h3_protocol::wire::Command::Retreat {},
    };
    session.play(red, 3, retreat, &mut out).unwrap();
    let record = session.record(red).unwrap();
    assert!(record.contains("BattleEnded"));
    let loaded = engine::load(&record, &g.bytes, rules).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules, &templates()).unwrap();
    let visit = &played.visits[0];
    let Some((8, count)) = visit.battle.as_ref().and_then(|b| b.guards) else {
        panic!("the Monks: {:?}", visit.battle);
    };
    assert!(count > 0);
    let Some(Told::Ask {
        ask:
            Ask::Guarded {
                dwelling: 35,
                guards,
                several: false,
            },
        answered: Answered::Yes,
        ..
    }) = visits::told(visit, [17, 35], "")
    else {
        panic!("{:?}", visits::told(visit, [17, 35], ""));
    };
    assert_eq!(guards.creature, 8);
    assert!(guards.count >= 1 && u32::try_from(guards.count).unwrap() <= count);
}

#[test]
fn a_live_hire_s_yes_shows_what_became_of_its_free_creatures() {
    // E24 M6 T8 (R1-2, design-m6 §6.53): a level-1 dwelling's hire accepted in play: its creatures
    // joined, none left or no room for them, each its box (GENRLTXT 424, 423, 426); the hire
    // dialog opened instead (a level-2 one's), or declined, none.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_map_view::live::Stack;
    use h3_protocol::wire::game::{
        AdventureEvent, Answer, Consent, Decision, GameEvent, Offer, OfferKind, Pos as WirePos,
    };
    use h3_ui::text::Catalogue;
    let hire = Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor: WirePos {
                x: 5,
                y: 4,
                level: 0,
            },
            kind: OfferKind::Hire { creatures: vec![0] },
        },
    };
    let answered = |consent, after: Vec<GameEvent>| {
        let visit = engine::Visit {
            decision: None,
            at: h3_map::model::Pos { x: 5, y: 4, z: 0 },
            walk: 0,
            hero: 0,
            hero_type: None,
            held: engine::Held::default(),
            levels: Vec::new(),
            flag: None,
            events: Vec::new(),
            answers: vec![(Answer::Offer { consent }, after)],
            revealed: Vec::new(),
            battle: None,
            scholar: None,
            errand: None,
        };
        match visits::live(&visit, &hire, ([17, 56], None), "Rion") {
            Some(Told::Ask { ask, answered, .. }) => (ask, answered),
            told => panic!("{told:?}"),
        }
    };
    let asked = |count, free, room| Ask::Hire {
        dwelling: 56,
        joins: Stack { creature: 0, count },
        free,
        room,
        flag: false,
    };
    let event = |event| {
        vec![
            GameEvent::DayStarted { day: 1 },
            GameEvent::Adventure { event },
        ]
    };
    let joined = event(AdventureEvent::CreaturesJoined {
        hero: 0,
        creature: 0,
        count: 14,
    });
    let refused = event(AdventureEvent::JoinRefused {
        hero: 0,
        creature: 0,
        count: 14,
    });
    let none = event(AdventureEvent::NoneToRecruit {
        object_type: 1,
        anchor: WirePos {
            x: 5,
            y: 4,
            level: 0,
        },
        creature: 0,
    });
    let text = include_str!("../../../map/assets/base.toml");
    let tables = tables::load(&[tables::parse(text).unwrap()], "base").unwrap();
    let (art, texts) = (tables.map.finds, Catalogue::default());
    for (after, ask, boxes) in [
        (joined, asked(14, true, true), 1),
        (refused, asked(14, true, false), 1),
        (none, asked(0, true, true), 1),
        (Vec::new(), asked(0, false, true), 0),
    ] {
        let (told, by) = answered(Consent::Accept, after);
        assert_eq!((&told, by), (&ask, Answered::Yes));
        let reply = told.yes(&art, &texts);
        assert_eq!(reply.map_or(0, |r| r.boxes.len()), boxes, "{ask:?}");
    }
    assert_eq!(
        answered(Consent::Decline, Vec::new()),
        (asked(0, false, true), Answered::No)
    );
}

#[test]
fn a_deserted_refugee_camp_is_a_find() {
    // E24 M6 T8 (R1-4, design-m6 §6.53): a Refugee Camp with no creature left asks nothing and
    // tells `ObjectEmpty` (`visit_refugee_camp` 0x4A4600): ADVEVENT 44's box, in play and in a
    // record; without the event, or at another object, nothing.
    use h3_map_view::engine::visits::{self, Told};
    use h3_map_view::finds::{Find, Gain};
    use h3_protocol::wire::game::{AdventureEvent, GameEvent, Pos as WirePos};
    let visit = |events| engine::Visit {
        decision: None,
        at: h3_map::model::Pos { x: 5, y: 4, z: 0 },
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events,
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        scholar: None,
        errand: None,
    };
    let empty = GameEvent::Adventure {
        event: AdventureEvent::ObjectEmpty {
            object_type: 9,
            anchor: WirePos {
                x: 5,
                y: 4,
                level: 0,
            },
        },
    };
    assert_eq!(
        visits::told(&visit(vec![empty.clone()]), [78, 0], ""),
        Some(Told::Find {
            find: Find::Deserted,
            gain: Gain::default(),
            taken: false,
            flag: None,
        })
    );
    assert_eq!(visits::told(&visit(Vec::new()), [78, 0], ""), None);
    assert_eq!(visits::told(&visit(vec![empty]), [106, 0], ""), None);
}

#[test]
fn a_live_visit_s_answer_is_the_record_s() {
    // E24 M5 T4b (design §5.27): the button by the engine's answer, the question's facts brought
    // up to what the answer told.
    use h3_map_view::asks::{Ask, Offer as AskOffer, Reveal};
    use h3_map_view::engine::visits::{self, Answered, Told};
    use h3_map_view::live::Stack;
    use h3_protocol::wire::game::{
        AdventureEvent, Answer, ArenaChoice, Artifact, ChestChoice, Choice, ChoiceKind, Consent,
        Decision, GameEvent, HeroChange, Offer, OfferKind, Pos as WirePos, PrimarySkill,
        SchoolChoice,
    };
    let anchor = WirePos {
        x: 5,
        y: 4,
        level: 0,
    };
    let choice = |kind| Decision::Choice {
        choice: Choice {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let offer = |kind| Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let visit = |answers: Vec<(Answer, Vec<GameEvent>)>| engine::Visit {
        decision: None,
        at: h3_map::model::Pos { x: 5, y: 4, z: 0 },
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events: Vec::new(),
        answers,
        revealed: Vec::new(),
        battle: None,
        scholar: None,
        errand: None,
    };
    let told = |v: &engine::Visit, d: &Decision, class| match visits::live(
        v,
        d,
        ([class, 9], Some(14)),
        "Rion",
    ) {
        Some(Told::Ask { ask, answered, .. }) => Some((ask, answered)),
        _ => None,
    };
    let accept = Answer::Offer {
        consent: Consent::Accept,
    };
    let decline = Answer::Offer {
        consent: Consent::Decline,
    };
    // Each choice's button by its answer; an offer's accepted or declined.
    let chest = choice(ChoiceKind::Chest {
        gold: Amount {
            resource: 6,
            amount: 1000,
        },
        experience: 500,
    });
    let primary = |leave| {
        choice(ChoiceKind::Primary {
            skills: [PrimarySkill::Attack, PrimarySkill::Defense],
            amount: 2,
            price: Vec::new(),
            leave,
        })
    };
    let buttons = [
        (
            Answer::Chest {
                choice: ChestChoice::Gold,
            },
            &chest,
            101,
            Answered::Yes,
        ),
        (
            Answer::Chest {
                choice: ChestChoice::Experience,
            },
            &chest,
            101,
            Answered::Second,
        ),
        (
            Answer::Arena {
                choice: ArenaChoice::Attack,
            },
            &primary(false),
            4,
            Answered::Yes,
        ),
        (
            Answer::Arena {
                choice: ArenaChoice::Defense,
            },
            &primary(false),
            4,
            Answered::Second,
        ),
        (
            Answer::School {
                choice: SchoolChoice::First,
            },
            &primary(true),
            47,
            Answered::Yes,
        ),
        (
            Answer::School {
                choice: SchoolChoice::Second,
            },
            &primary(true),
            47,
            Answered::Second,
        ),
        (
            Answer::School {
                choice: SchoolChoice::Leave,
            },
            &primary(true),
            47,
            Answered::No,
        ),
        (accept, &offer(OfferKind::Pass {}), 9, Answered::Yes),
        (decline, &offer(OfferKind::Pass {}), 9, Answered::No),
    ];
    for (answer, decision, class, button) in buttons {
        let got = told(&visit(vec![(answer, Vec::new())]), decision, class);
        assert_eq!(got.map(|(_, b)| b), Some(button), "{answer:?}");
    }
    // Unanswered: open; a decision the view does not ask there: since E24 M5 T8 (F3, R3-1) a
    // visit's notice, its every answer its OK's.
    let open = told(&visit(Vec::new()), &offer(OfferKind::Pass {}), 9);
    assert_eq!(open, Some((Ask::Pass, Answered::Open)));
    let noticed = Ask::Notice(h3_map_view::notice::Notice::Visit);
    assert_eq!(
        told(&visit(Vec::new()), &offer(OfferKind::Pass {}), 6),
        Some((noticed.clone(), Answered::Open))
    );
    assert_eq!(
        told(
            &visit(vec![(decline, Vec::new())]),
            &offer(OfferKind::Pass {}),
            6
        ),
        Some((noticed, Answered::Yes))
    );
    // The Tomb's artifact found, or none.
    let found = GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change: HeroChange::AddArtifact {
            artifact: Artifact {
                artifact: 12,
                spell: None,
            },
        },
    };
    let tomb = offer(OfferKind::Search {});
    let searched = |events| told(&visit(vec![(accept, events)]), &tomb, 108);
    let gold = GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount: 1500,
    };
    // Its morale lost the record's (E24 M5 T4c: the once-mark's `OnceMarkChanged`).
    let marked = GameEvent::Adventure {
        event: AdventureEvent::OnceMarkChanged {
            hero: 0,
            bonus: VisitBonus {
                mark: 3,
                morale: -3,
                luck: 0,
            },
            held: true,
        },
    };
    assert_eq!(
        searched(vec![gold.clone(), found, marked]),
        Some((
            Ask::Tomb {
                artifact: Some(12),
                morale: -3
            },
            Answered::Yes
        ))
    );
    assert_eq!(
        searched(Vec::new()),
        Some((
            Ask::Tomb {
                artifact: None,
                morale: 0
            },
            Answered::Yes
        ))
    );
    // A Cartographer's tiles the answer's reveal (E24 M5 T4c: `Visit::revealed`), none told:
    // none.
    let maps = offer(OfferKind::Reveal {
        price: vec![Amount {
            resource: 6,
            amount: 1000,
        }],
    });
    let tiles = vec![h3_map::model::Pos { x: 3, y: 4, z: 0 }];
    let revealed = engine::Visit {
        revealed: vec![(tiles.clone(), Sighted::default())],
        ..visit(vec![(accept, Vec::new())])
    };
    let mapped = |reveal| {
        Some((
            Ask::Maps {
                kind: 9,
                price: [6, 1000],
                reveal,
            },
            Answered::Yes,
        ))
    };
    assert_eq!(
        told(&revealed, &maps, 13),
        mapped(Reveal::Tiles(tiles, Box::default()))
    );
    assert_eq!(
        told(&visit(vec![(accept, Vec::new())]), &maps, 13),
        mapped(Reveal::Tiles(Vec::new(), Box::default()))
    );
    // A monster's creatures joined (their count the record's); none joined: no room.
    let joined = GameEvent::Adventure {
        event: AdventureEvent::CreaturesJoined {
            hero: 0,
            creature: 9,
            count: 17,
        },
    };
    let join = offer(OfferKind::Join {});
    let monster = |events| told(&visit(vec![(accept, events)]), &join, 54);
    let stack = |count| Stack { creature: 9, count };
    assert_eq!(
        monster(vec![gold.clone(), joined]),
        Some((
            Ask::Monster {
                stack: stack(17),
                offer: AskOffer::Join,
                room: true,
                flees: false
            },
            Answered::Yes
        ))
    );
    assert_eq!(
        monster(Vec::new()),
        Some((
            Ask::Monster {
                stack: stack(14),
                offer: AskOffer::Join,
                room: false,
                flees: false
            },
            Answered::Yes
        ))
    );
    // Pandora's Box's rewards the answer's; what the answers give the panels.
    let opened = visit(vec![(accept, vec![gold])]);
    let Some((Ask::OpenBox { rewards, hero, .. }, Answered::Yes)) =
        told(&opened, &offer(OfferKind::OpenBox { text: None }), 6)
    else {
        panic!("Pandora's Box opened");
    };
    assert_eq!((rewards.resources[6], hero.as_str()), (1500, "Rion"));
    assert_eq!(visits::answered_gain(&opened).resources[6], 1500);
    assert!(!visits::removes(&[]));
}

#[test]
fn a_record_s_revisit_is_a_visit_past_the_walks() {
    // E24 M5 T4b (design §5.27): Space's `Revisit` a visit on the hero's tile, keyed past the
    // walks (its find never told at a walk's end), its events its own; one of a hero the record
    // does not show, none. Since E24 M5 T8 (F3, R3-2) each revisit its own key, two with no walk
    // between them too: the second's answer its own visit's.
    use h3_protocol::wire::game::{AdventureCommand, Answer, Consent, GameCommand, GameEvent, Pos};
    let g = game();
    let red = g
        .observation
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner == 0)
        .unwrap();
    let (id, at) = (red.id, red.pos);
    let revisit = |hero| {
        accepted(GameCommand::Adventure {
            command: AdventureCommand::Revisit { hero },
        })
    };
    let gold = GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount: 100,
    };
    let walk = accepted(GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: id,
            path: vec![Pos {
                x: at.x + 1,
                y: at.y,
                level: at.level,
            }],
        },
    });
    let accept = accepted(GameCommand::Answer {
        answer: Answer::Offer {
            consent: Consent::Accept,
        },
    });
    let record = text(
        &g.header,
        &[
            snapshot(&g.observation),
            revisit(id),
            events(vec![gold.clone()]),
            revisit(9999),
            events(Vec::new()),
            revisit(id),
            events(Vec::new()),
            accept,
            events(vec![gold.clone()]),
            walk,
            events(Vec::new()),
        ],
    );
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let keys: Vec<usize> = played.visits.iter().map(|v| v.walk).collect();
    assert_eq!(keys, [engine::REVISIT, engine::REVISIT + 1, 0]);
    assert!(played.visits[0].answers.is_empty());
    assert_eq!(played.visits[1].answers.len(), 1);
    let first = &played.visits[0];
    assert_eq!(
        (first.at.x, first.at.y, first.events.as_slice()),
        (
            u8::try_from(at.x).unwrap(),
            u8::try_from(at.y).unwrap(),
            &[gold][..]
        )
    );
}

#[test]
fn a_town_s_name_is_the_engine_s() {
    // E09 T88 (MCL-Q67 (a)): a listed name by its `TownName.txt` record (its record's faction ×
    // 16 and its index), a map's by its text, in the mouse-over's towns.
    let g = panels_game(None);
    let mut o = g.observation.clone();
    assert!(!o.towns.is_empty());
    for town in &mut o.towns {
        town.name = "Haven".into();
        town.listed = None;
    }
    o.towns[0].name = "Kanan".into();
    o.towns[0].listed = Some(ListedName {
        faction: 1,
        index: 2,
    });
    let start = start(&g, &o).unwrap();
    let hover = table(&start.table["hover"])["towns"].as_array().unwrap();
    let names: Vec<Value> = hover
        .iter()
        .map(|t| t.as_array().unwrap()[0].clone())
        .collect();
    assert_eq!(names[0], Value::Integer(18));
    assert!(
        names[1..]
            .iter()
            .all(|n| *n == Value::String("Haven".into()))
    );
}

#[test]
fn an_unnamed_town_named_by_the_client_s_picks_in_play() {
    // E24 M5 T4b (design §5.27): live with the client's picks' seed, an unnamed town's name its
    // draw (`picks::town_name`) in the mouse-over's towns and the status window; a record's its
    // faction's first. Since E09 T88 only for a town the engine left without a name (a part
    // without lists of names): an empty name and no listed place.
    let g = panels_game(None);
    let mut o = g.observation.clone();
    for town in &mut o.towns {
        town.name = String::new();
        town.listed = None;
    }
    let record = text(&g.header, &[snapshot(&o)]);
    let start_of = |loaded: &engine::Loaded| {
        engine::start(
            loaded,
            Art::File(&g.art),
            &templates(),
            &town_art(),
            records(),
            rules(),
        )
        .unwrap()
    };
    let names = |start: &engine::Start| -> (Vec<Value>, Vec<Value>) {
        let hover = table(&start.table["hover"])["towns"].as_array().unwrap();
        let chosen = table(&start.table["chosen"])["towns"].as_array().unwrap();
        (
            hover
                .iter()
                .map(|t| t.as_array().unwrap()[0].clone())
                .collect(),
            chosen
                .iter()
                .map(|t| table(&table(t)["status"])["name"].clone())
                .collect(),
        )
    };
    let picked = engine::Live {
        picks: Some(5),
        ..engine::Live::default()
    };
    let live =
        engine::live_on_file(engine::parse(&record).unwrap(), &g.bytes, rules(), picked).unwrap();
    let (hover, status) = names(&start_of(&live));
    let drawn = |picks| -> Vec<Value> {
        o.towns
            .iter()
            .map(|t| Value::Integer(i64::from(picks::town_name(t.faction, t.town, picks))))
            .collect()
    };
    assert!(!o.towns.is_empty());
    assert_eq!(hover, drawn(Some(5)));
    assert!(!status.is_empty());
    assert!(status.iter().all(|n| drawn(Some(5)).contains(n)));
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    assert_eq!(names(&start_of(&loaded)).0, drawn(None));
}

#[test]
fn a_record_s_first_day_s_boxes() {
    // E24 M7 T8b (MCL-STUB-8 lifted): the game's start's events, the session's `GameStartEvents`
    // after the first snapshot (which already shows what they made), read on the view before
    // them: day 1's timed event of Red's with the gold it gave; a live start's record as a
    // record's file.
    use h3_map_view::town::fired::Fired;
    use h3_protocol::wire::game::GameEvent;
    let events = "view = [0, 0, 0]\nevents = [{ message = \"Day one.\", \
                  resources = [0, 0, 0, 0, 0, 0, 500], players = [0], day = 1 }]";
    let g = game_on(map_file(&MAP.replacen("view = [0, 0, 0]", events, 1)));
    let record = session_record(&g, 0);
    let parsed = engine::parse(&record).unwrap();
    let told =
        (parsed.messages.iter()).position(|m| matches!(m, ServerMessage::GameStartEvents { .. }));
    assert_eq!(told, Some(1), "after the first snapshot");
    let first = |loaded: &engine::Loaded| {
        let played = engine::played(loaded, Art::File(&g.art), rules(), &templates());
        played.unwrap().opening_fired
    };
    let opening = [Fired::Timed {
        text: String::new(),
        change: [0, 0, 0, 0, 0, 0, 500],
    }];
    let ServerMessage::GameStartEvents { n, .. } = parsed.messages[1] else {
        panic!("{:?}", parsed.messages[1]);
    };
    // What another human's seat was told by it is lent (E24 L11): nothing a timed event shows.
    let live = engine::Live {
        lent: vec![(n, vec![GameEvent::TurnStarted { player: 1 }])],
        ..engine::Live::default()
    };
    let loaded = engine::live_on_file(parsed, &g.bytes, rules(), live).unwrap();
    assert_eq!(first(&loaded), opening);
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    assert_eq!(first(&loaded), opening);
}

#[test]
fn a_live_visit_s_battle_tells_its_fight_before_and_after_its_end() {
    // E24 M5 T6a (design §5.33): live, a monster's battle the walk began is its fight before the
    // record ends it (no result yet: the host's) and after (its result); from beside where the
    // engine's walk stops one short, else told where it stopped (a zone entered); a record's not
    // ended tells nothing. An answer's battle (its events hold its `BattleStarted`) is its
    // answer's fight, by the answer's place.
    use h3_map_view::engine::visits::{self, Laid, Told};
    use h3_protocol::wire::game::{AdventureEvent, Answer, Consent, GameEvent, Pos};
    use h3_protocol::wire::{Outcome, Side};
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let anchor = Pos {
        x: 5,
        y: 4,
        level: 0,
    };
    let won = GameEvent::BattleEnded {
        heroes: [Some(0), None],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    };
    let removed = GameEvent::Adventure {
        event: AdventureEvent::ObjectRemoved {
            object_type: 54,
            anchor,
        },
    };
    let gone = GameEvent::Adventure {
        event: AdventureEvent::HeroRemoved {
            hero: 0,
            pos: anchor,
        },
    };
    let started = GameEvent::BattleStarted {
        heroes: [Some(0), None],
        tile: anchor,
        hidden: false,
    };
    let visit = |ended: Vec<GameEvent>, answers: Vec<(Answer, Vec<GameEvent>)>| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        events: Vec::new(),
        answers,
        revealed: Vec::new(),
        flag: None,
        battle: Some(engine::Battled {
            started: 4,
            ended,
            tile: Some(at),
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        }),
        scholar: None,
        errand: None,
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let lay = |v: &engine::Visit, open: Option<&[_]>, beside| {
        visits::lay(
            core::slice::from_ref(v),
            open,
            |v| Some(placed(v, 3, [54, 139], beside)),
            &tables.map.finds,
            |_| String::new(),
        )
    };
    let fight = |winner, taken, lost| Told::Fight {
        battle: 4,
        winner,
        taken,
        lost,
        experience: 0,
        beaten: false,
        captured: None,
        army: None,
        hidden: false,
    };
    // Not ended: live its fight with no result, from beside or where the walk stopped.
    let open = visit(Vec::new(), Vec::new());
    for beside in [true, false] {
        let [Laid { told, blocks, .. }] = &lay(&open, Some(&[]), beside)[..] else {
            panic!("its fight");
        };
        assert_eq!((told, *blocks), (&fight(-1, false, false), beside));
    }
    assert!(lay(&open, None, true).is_empty());
    // Ended: its result, live and a record's alike, from beside or where the walk stopped (a
    // record's as play's since E24 M5 T6e3, design §5.37: a monster's zone entered).
    let ended = visit(vec![won.clone(), removed.clone()], Vec::new());
    let [Laid { told, .. }] = &lay(&ended, Some(&[]), false)[..] else {
        panic!("its fight");
    };
    assert_eq!(told, &fight(0, true, false));
    for beside in [true, false] {
        let [Laid { told, blocks, .. }] = &lay(&ended, None, beside)[..] else {
            panic!("a record's fight");
        };
        assert_eq!((told, *blocks), (&fight(0, true, false), beside));
    }
    // A battle an answer began is its answer's, not the walk's.
    let decline = Answer::Offer {
        consent: Consent::Decline,
    };
    let answered = visit(
        vec![won, gone],
        vec![(decline, Vec::new()), (decline, vec![started])],
    );
    assert_eq!(
        visits::answer_fight(&answered, 1),
        Some(fight(0, false, true))
    );
    let taken = engine::Visit {
        battle: Some(engine::Battled {
            started: 4,
            ended: vec![removed.clone()],
            tile: Some(at),
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        }),
        ..answered.clone()
    };
    assert_eq!(
        visits::answer_fight(&taken, 1),
        Some(fight(-1, true, false))
    );
    assert_eq!(visits::answer_fight(&answered, 0), None);
    assert_eq!(visits::answer_fight(&answered, 2), None);
    let not_yet = engine::Visit {
        battle: None,
        ..answered.clone()
    };
    assert_eq!(visits::answer_fight(&not_yet, 1), None);
    let unended = visit(
        Vec::new(),
        vec![(
            decline,
            vec![GameEvent::BattleStarted {
                heroes: [Some(0), None],
                tile: anchor,
                hidden: false,
            }],
        )],
    );
    assert_eq!(
        visits::answer_fight(&unended, 0),
        Some(fight(-1, false, false))
    );
    // A visit with answers is no walk's fight; another class's is, told as its own (E24 L4).
    let other = visit(Vec::new(), Vec::new());
    let mine = visits::lay(
        core::slice::from_ref(&other),
        Some(&[]),
        |v| Some(placed(v, 3, [53, 7], false)),
        &tables.map.finds,
        |_| String::new(),
    );
    assert!(matches!(
        mine[..],
        [Laid {
            told: Told::Fight { .. },
            class: [53, 7],
            ..
        }]
    ));
    assert!(
        lay(&unended, Some(&[]), false)
            .iter()
            .all(|l| !matches!(l.told, Told::Fight { .. }))
    );
}

#[test]
fn a_battle_against_another_player_s_hero_or_town_is_its_fight() {
    // E24 M5 T6c (design §5.34): another player's hero fought on its tile (on no object, its
    // class a hero's) or town, a record's and live alike, is a fight as a monster's: the defending
    // hero beaten where the battle's end takes another hero than the visitor off the map, the
    // visitor lost where it takes the visitor; a town captured at its `TownCaptured`, as the town
    // list shows it (the object's faction, the last `TownChanged` of that town: Fort, built).
    use h3_map_view::engine::visits::{self, HERO, Laid, NO_OBJECT, Told};
    use h3_map_view::live::KingdomTown;
    use h3_protocol::wire::game::{AdventureEvent, GameEvent, HeroChange, Pos};
    use h3_protocol::wire::{Outcome, Side};
    let at = h3_map::model::Pos { x: 11, y: 12, z: 0 };
    let anchor = Pos {
        x: 11,
        y: 12,
        level: 0,
    };
    let won = GameEvent::BattleEnded {
        heroes: [Some(0), Some(1)],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    };
    let removed = |hero| GameEvent::Adventure {
        event: AdventureEvent::HeroRemoved { hero, pos: anchor },
    };
    let gained = GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change: HeroChange::GainExperience { amount: 506 },
    };
    let changed = |town, fort, built| GameEvent::TownChanged {
        player: 0,
        town,
        owner: Some(0),
        fort,
        capitol: false,
        built_today: built,
        level: 3,
        slots: true,
        hall: None,
        garrison_hero: false,
        buildings: None,
    };
    let captured = GameEvent::Adventure {
        event: AdventureEvent::TownCaptured {
            town: 1,
            anchor,
            owner: 0,
        },
    };
    let visit = |ended: Vec<GameEvent>| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        events: Vec::new(),
        answers: Vec::new(),
        revealed: Vec::new(),
        flag: None,
        battle: Some(engine::Battled {
            started: 4,
            ended,
            tile: Some(at),
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        }),
        scholar: None,
        errand: None,
    };
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let told = |v: &engine::Visit, open: Option<&[_]>, (object, class)| {
        let laid = visits::lay(
            core::slice::from_ref(v),
            open,
            |v| Some(placed(v, object, class, true)),
            &tables.map.finds,
            |_| String::new(),
        );
        let [Laid { told, blocks, .. }] = &laid[..] else {
            panic!("its fight");
        };
        assert!(*blocks, "from beside");
        told.clone()
    };
    let hero = (NO_OBJECT, [HERO, 0]);
    let town = (3, [98, 2]);
    let fight = |winner, lost, beaten, captured| Told::Fight {
        battle: 4,
        winner,
        taken: false,
        lost,
        experience: if winner == 0 { 506 } else { 0 },
        beaten,
        captured,
        // A lost hero's army is gone before it leaves (E24 L4).
        army: lost.then_some([None; 7]),
        hidden: false,
    };
    // Live before the battle's end: its fight with no result.
    for placed in [hero, town] {
        assert_eq!(
            told(&visit(Vec::new()), Some(&[]), placed),
            fight(-1, false, false, None)
        );
    }
    // Ended: the defending hero beaten, or the visitor lost.
    let beaten = visit(vec![won.clone(), removed(1), gained.clone()]);
    assert_eq!(told(&beaten, None, hero), fight(0, false, true, None));
    // On a teleporter's exit (R-l1-8), a record's too: where the walk ended, on its entrance.
    let mut exit = beaten.clone();
    exit.battle.as_mut().unwrap().tile = Some(h3_map::model::Pos { x: 2, ..at });
    let laid = visits::lay(
        &[exit],
        None,
        |v| Some(placed(v, NO_OBJECT, [HERO, 0], false)),
        &tables.map.finds,
        |_| String::new(),
    );
    assert!(!laid[0].blocks);
    let lost = GameEvent::BattleEnded {
        heroes: [Some(0), Some(1)],
        result: Outcome::Victory {
            side: Side::Defender,
        },
    };
    let fled = visit(vec![lost.clone(), removed(0)]);
    assert_eq!(told(&fled, Some(&[]), hero), fight(1, true, false, None));
    // A town captured, as its last `TownChanged` (another town's left out) shows it; with none,
    // no Fort and nothing built.
    let taken = visit(vec![
        won.clone(),
        gained.clone(),
        changed(1, 1, false),
        captured.clone(),
        changed(1, 1, true),
        changed(2, 0, false),
    ]);
    let list = KingdomTown {
        faction: 2,
        fort: true,
        built: true,
    };
    assert_eq!(told(&taken, None, town), fight(0, false, false, Some(list)));
    let bare = visit(vec![won, gained, captured]);
    assert_eq!(
        told(&bare, None, town),
        fight(
            0,
            false,
            false,
            Some(KingdomTown {
                faction: 2,
                ..KingdomTown::default()
            })
        )
    );
    assert_eq!(
        told(&visit(vec![lost, removed(0)]), None, town),
        fight(1, true, false, None)
    );
}

#[test]
fn what_a_won_guards_battle_leaves() {
    // E24 M5 T6e2 (design §5.37, *provisional*; `MCL-STUB-10` lifted): each object's rest after
    // its guards' battle won, from the record's events after the battle's own part (the winner's
    // experience and levels, the engine's reward after them): a mine's boxes and flag, a bank's
    // reward, Pandora's rewards (the battle's experience not among them), a dwelling's flag, a
    // pile's and an artifact's take, a scroll taken; nothing for a battle not ended, lost, or an
    // object whose rest tells nothing. An event's guards told as a live find's fight
    // (`MCL-STUB-9` lifted), ended or not.
    use h3_map_view::asks::Ask;
    use h3_map_view::engine::visits::{self, Answered, Laid, Spoils, Told};
    use h3_map_view::finds::Find;
    use h3_protocol::wire::game::{
        AdventureEvent, Answer, Artifact, Consent, Decision, GameEvent, HeroChange, Offer,
        OfferKind, Pos as WirePos, PrimarySkill,
    };
    use h3_protocol::wire::{Outcome, Side};
    let anchor = WirePos {
        x: 5,
        y: 4,
        level: 0,
    };
    let at = h3_map::model::Pos { x: 5, y: 4, z: 0 };
    let adventure = |event| GameEvent::Adventure { event };
    let end = |side| GameEvent::BattleEnded {
        heroes: [Some(0), None],
        result: Outcome::Victory { side },
    };
    let won = end(Side::Attacker);
    let experience = |amount| GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change: HeroChange::GainExperience { amount },
    };
    let level = GameEvent::LevelGained {
        player: 0,
        hero: 0,
        level: 2,
        primary: PrimarySkill::Attack,
        skill: None,
    };
    let gold = |amount| GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount,
    };
    let removed = adventure(AdventureEvent::ObjectRemoved {
        object_type: 1,
        anchor,
    });
    let joined = adventure(AdventureEvent::CreaturesJoined {
        hero: 0,
        creature: 4,
        count: 3,
    });
    let artifact = GameEvent::HeroChanged {
        player: 0,
        hero: 0,
        change: HeroChange::AddArtifact {
            artifact: Artifact {
                artifact: 7,
                spell: None,
            },
        },
    };
    let accept = Answer::Offer {
        consent: Consent::Accept,
    };
    let visit = |answers: Vec<(Answer, Vec<GameEvent>)>, ended: Vec<GameEvent>| engine::Visit {
        decision: None,
        at,
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: Some(0),
        events: Vec::new(),
        answers,
        revealed: Vec::new(),
        battle: Some(engine::Battled {
            started: 4,
            ended,
            tile: Some(at),
            guards: None,
            defender: None,
            army: None,
            hidden: false,
        }),
        scholar: None,
        errand: None,
    };
    let fought = |ended: Vec<GameEvent>| visit(vec![(accept, Vec::new())], ended);
    // The battle's own part, then the rest.
    let rest = |more: Vec<GameEvent>| {
        let mut ended = vec![won.clone(), experience(500), level.clone()];
        ended.extend(more);
        fought(ended)
    };
    assert_eq!(
        visits::spoils(&rest(Vec::new()), [53, 2]),
        Some(Spoils::Mine { resource: 2 })
    );
    let Some(Spoils::Bank(reward)) = visits::spoils(
        &rest(vec![joined.clone(), artifact.clone(), gold(2000)]),
        [16, 3],
    ) else {
        panic!("a bank's reward");
    };
    assert_eq!(
        (
            &reward.creatures[..],
            &reward.artifacts[..],
            reward.resources[6],
            reward.experience
        ),
        (
            &[h3_map::model::Stack {
                creature: 4,
                count: 3
            }][..],
            &[7][..],
            2000,
            0
        )
    );
    for class in [25, 24, 84, 85] {
        assert!(matches!(
            visits::spoils(&rest(Vec::new()), [class, 0]),
            Some(Spoils::Bank(_))
        ));
    }
    assert_eq!(
        visits::spoils(&rest(Vec::new()), [6, 0]),
        Some(Spoils::Rewards)
    );
    for class in [17, 20] {
        assert_eq!(
            visits::spoils(&rest(Vec::new()), [class, 9]),
            Some(Spoils::Flagged)
        );
    }
    let Some(Spoils::Find(Find::Pile { resource, amount }, gain)) =
        visits::spoils(&rest(vec![removed.clone(), gold(500)]), [79, 6])
    else {
        panic!("a pile's take");
    };
    assert_eq!((resource, amount, gain.resources[6]), (6, 500, 500));
    assert!(matches!(
        visits::spoils(&rest(vec![removed.clone(), artifact.clone()]), [5, 7]),
        Some(Spoils::Prize((7, None), _))
    ));
    assert_eq!(
        visits::spoils(&rest(vec![removed.clone()]), [93, 0]),
        Some(Spoils::Taken)
    );
    assert_eq!(visits::spoils(&rest(Vec::new()), [93, 0]), None);
    // No winner's part: the rest from after the end; a winner's part to the end: no rest.
    assert_eq!(
        visits::spoils(&fought(vec![won.clone(), removed.clone()]), [93, 0]),
        Some(Spoils::Taken)
    );
    assert_eq!(
        visits::spoils(
            &fought(vec![won.clone(), removed.clone(), experience(5)]),
            [93, 0]
        ),
        None
    );
    // Another player's mine's guards: its own question (ADVEVENT 187), by the view's flag.
    assert_eq!(visits::owned(Ask::Mine, Some(1)), Ask::MineOwned);
    assert_eq!(visits::owned(Ask::Mine, None), Ask::Mine);
    assert_eq!(visits::owned(Ask::Utopia, Some(1)), Ask::Utopia);
    // Not ended, lost, none fought: nothing.
    assert_eq!(visits::spoils(&fought(Vec::new()), [53, 2]), None);
    assert_eq!(
        visits::spoils(&fought(vec![end(Side::Defender)]), [53, 2]),
        None
    );
    let mut calm = rest(Vec::new());
    calm.battle = None;
    assert_eq!(visits::spoils(&calm, [53, 2]), None);
    // Pandora's Box's rewards the rest's: its gold and experience, not the battle's 500.
    let offer = |kind| Decision::Offer {
        offer: Offer {
            hero: 0,
            object_type: 1,
            anchor,
            kind,
        },
    };
    let box_rest = rest(vec![removed.clone(), gold(1000), experience(300)]);
    let Some(Told::Ask {
        ask: Ask::OpenBox { rewards, .. },
        answered: Answered::Yes,
        ..
    }) = visits::live(
        &box_rest,
        &offer(OfferKind::OpenBox { text: None }),
        ([6, 0], None),
        "Rion",
    )
    else {
        panic!("Pandora's question");
    };
    assert_eq!((rewards.resources[6], rewards.experience), (1000, 300));
    // An event's guards: a live find's fight on its own tile, ended or not, its result the
    // record's once ended.
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let tables = tables::load(&[tables::parse(&text).unwrap()], "base").unwrap();
    let event = |ended: Vec<GameEvent>| {
        let v = visit(Vec::new(), ended);
        visits::lay(
            &[v],
            Some(&[]),
            |v| Some(placed(v, 3, [26, 0], false)),
            &tables.map.finds,
            |_| String::new(),
        )
    };
    for (ended, winner) in [(Vec::new(), -1), (vec![won.clone(), removed.clone()], 0)] {
        let laid = event(ended);
        let [
            Laid {
                told: Told::Fight { winner: w, .. },
                blocks: false,
                ..
            },
        ] = &laid[..]
        else {
            panic!("the event's fight: {laid:?}");
        };
        assert_eq!(*w, winner);
    }
}

/// `MAP` with a wood pile, a random monster and Blue's sawmill north of Red's hero, out of its
/// sight until its walk two tiles north (E24 M8 T2b3b2).
fn north_map() -> String {
    format!(
        "{MAP}\n[[objects]]\ndef = \"AVTwood0.def\"\nat = [10, 3]\namount = 5\n\n\
         [[objects]]\ndef = \"AVWmrnd0.def\"\nat = [12, 3]\n\n\
         [[objects]]\ndef = \"AVMsawg0.def\"\nat = [8, 3]\nowner = 1\n"
    )
}

/// Each told object's index among the file's (`art`'s): the next of its anchor and template in
/// the map's order.
fn told_in_file(told: &ToldArt, art: &MapArt) -> Vec<usize> {
    let mut index = vec![usize::MAX; told.art.objects.len()];
    let mut next = 0;
    for i in told.art.in_order() {
        let object = &told.art.objects[i];
        let template = &told.art.templates[object.template];
        let (j, _) = (art.objects.iter().enumerate().skip(next))
            .find(|(_, f)| f.anchor == object.anchor && art.templates[f.template] == *template)
            .unwrap();
        (index[i], next) = (j, j + 1);
    }
    index
}

#[test]
fn play_s_view_drawn_from_its_frames_is_the_file_s() {
    // E24 M8 T2b3b2 (design-m8 section 8.4): Red's record of a pictured game drawn from its frames
    // alone (no file) as on the map's file: its start's objects the file's, each walk's reveal
    // the file's, the objects told by Red's walk north after the start's. E24 L5: a random artifact
    // among them.
    let random = "\n[[objects]]\ndef = \"AVArand.def\"\nat = [9, 3]\n";
    let g = game_on(map_file(&(north_map() + random)));
    let text = hosted_records(&g, 1, true).swap_remove(0);
    let file = engine::load(&text, &g.bytes, rules()).unwrap();
    let record = engine::parse(&text).unwrap();
    let live = engine::live(record, rules(), engine::Live::default()).unwrap();
    assert!(live.file.is_none() && file.file.is_some());
    let told = ToldArt::of(&live.first().unwrap().adventure).unwrap();
    let start_of = |loaded: &engine::Loaded, art: Art<'_>| {
        engine::start(loaded, art, &templates(), &town_art(), records(), rules()).unwrap()
    };
    let ours = start_of(&live, Art::Told(&told));
    let theirs = start_of(&file, Art::File(&g.art));
    let played = engine::played(&live, Art::Told(&told), rules(), &templates()).unwrap();
    let on_file = engine::played(&file, Art::File(&g.art), rules(), &templates()).unwrap();
    assert!(on_file.told.is_none());
    let grown = played.told.as_ref().unwrap();
    assert!(grown.art.objects.len() >= told.art.objects.len() + 3);
    assert_eq!(
        Art::Told(grown).map().objects.len(),
        grown.art.objects.len()
    );
    let index = told_in_file(grown, &g.art);
    let held = told.art.objects.len();
    let per = |t: &toml::Table, key: &str| t.get(key).and_then(Value::as_array).cloned().unwrap();
    for key in ["defs", "classes", "owners"] {
        let (o, t) = (per(&ours.table, key), per(&theirs.table, key));
        for i in 0..held {
            assert_eq!(o[i], t[index[i]], "{key} of {i}");
        }
    }
    for (j, &seen) in theirs.seen.iter().enumerate() {
        let i = index[..held].iter().position(|&f| f == j);
        assert_eq!(i.is_some_and(|i| ours.seen[i]), seen, "file object {j}");
    }
    // The walk's reveal: the random monster's picture and word, the sawmill's owner, as the file's.
    let file_owners = per(&theirs.table, "owners");
    let mut shown = Sighted::default();
    for (ours, theirs) in played.moves.iter().zip(&on_file.moves) {
        let pictures: Vec<_> = (ours.sighted.pictures.iter())
            .map(|(i, d)| (index[*i], d.clone()))
            .collect();
        assert_eq!(pictures, theirs.sighted.pictures);
        let words: Vec<_> = (ours.sighted.words.iter())
            .map(|&(i, w)| (index[i], w))
            .collect();
        assert_eq!(words, theirs.sighted.words);
        let owners: Vec<_> = (ours.sighted.owners.iter())
            .map(|&(i, c)| (index[i], c))
            .filter(|&(j, c)| file_owners[j].as_integer() != c.map(i64::from))
            .collect();
        assert_eq!(owners, theirs.sighted.owners);
        shown.add(ours.sighted.clone());
    }
    assert!(!shown.pictures.is_empty() && !shown.words.is_empty() && !shown.owners.is_empty());
    // The artifact the game drew, by the original's copy's DEF and its own (MCL-Q3).
    let mut drawn = shown.pictures.iter().filter(|(_, d)| d.class == 5);
    let (_, artifact) = drawn.next().unwrap();
    let number = artifact.subclass;
    assert_eq!(artifact.def, format!("ava{number:04}.def"));
    let own = format!("AVA{:04}.def", number + u32::from(number >= 128));
    assert_eq!(artifact.own, Some(own));
}

#[test]
fn play_s_view_refuses_what_its_frames_do_not_tell() {
    // E24 M8 T2b3b2: a record of other rules; a file's art with no file; a later snapshot that
    // does not hold the objects told before. An object the view shows that it was not told is left
    // out (E24 M8 T9, `MCL-STUB-71`: before, the view was refused).
    let g = game_on(map_file(&north_map()));
    let text = hosted_records(&g, 1, true).swap_remove(0);
    let record = engine::parse(&text).unwrap();
    let mut other = record.clone();
    other.header.manifest.engine = "another".to_owned();
    let refused = engine::live(other, rules(), engine::Live::default()).unwrap_err();
    assert_eq!(refused, Refused::Rules);
    let live = engine::live(record.clone(), rules(), engine::Live::default()).unwrap();
    let start =
        |art: Art<'_>| engine::start(&live, art, &templates(), &town_art(), records(), rules());
    assert_eq!(start(Art::File(&g.art)).unwrap_err(), Refused::Setup);
    assert_eq!(
        engine::played(&live, Art::File(&g.art), rules(), &templates()).unwrap_err(),
        Refused::Setup
    );
    // Told nothing: the view's objects not told.
    let mut bare = live.first().unwrap().adventure.clone();
    bare.pictures.objects.clear();
    let bare = ToldArt::of(&bare).unwrap();
    assert!(start(Art::Told(&bare)).unwrap().seen.is_empty());
    // A later snapshot without the first told object.
    let first = live.first().unwrap().clone();
    let mut fewer = first.clone();
    fewer.adventure.pictures.objects.remove(0);
    let told = ToldArt::of(&first.adventure).unwrap();
    let mut later = record;
    later.messages.truncate(1);
    later.messages.push(snapshot(&fewer));
    let later = engine::live(later, rules(), engine::Live::default()).unwrap();
    let refused = engine::played(&later, Art::Told(&told), rules(), &templates()).unwrap_err();
    assert_eq!(refused, Refused::Told(ArtError::Told));
    assert_eq!(
        refused.to_string(),
        "the view's pictures: the view's objects do not hold those it was told before"
    );
}

#[test]
fn a_later_snapshot_and_a_reveal_tell_more_objects() {
    // E24 M8 T2b3b2: a later snapshot holding an object the first did not tell: it goes after
    // those told, the same snapshot again tells nothing; a told typed object the walk's reveal
    // shows not in view (a tile shown again) is gone.
    let g = game_on(map_file(&north_map()));
    let text = hosted_records(&g, 1, true).swap_remove(0);
    let record = engine::parse(&text).unwrap();
    let first = engine::live(record.clone(), rules(), engine::Live::default()).unwrap();
    let first = first.first().unwrap().clone();
    let mut fewer = first.clone();
    let last = fewer.adventure.pictures.objects.pop().unwrap();
    let mut later = record.clone();
    later.messages = vec![snapshot(&fewer), snapshot(&first), snapshot(&first)];
    let later = engine::live(later, rules(), engine::Live::default()).unwrap();
    let told = ToldArt::of(&fewer.adventure).unwrap();
    let played = engine::played(&later, Art::Told(&told), rules(), &templates()).unwrap();
    let grown = played.told.unwrap();
    assert_eq!(grown.art.objects.len(), told.art.objects.len() + 1);
    assert_eq!(grown.types.last(), Some(&last.object_type()));
    // A typed object told at the start where Red's walk explores, of a type no view shows: gone.
    let mut faked = record;
    let ServerMessage::GameSnapshot { observation, .. } = &mut faked.messages[0] else {
        panic!("no snapshot first");
    };
    let template = observation.adventure.pictures.objects[0].template();
    let fake = h3_protocol::wire::game::ObjectPicture(10, 4, 0, Some(9999), template);
    observation.adventure.pictures.objects.push(fake);
    let at_start = observation.adventure.clone();
    let faked = engine::live(faked, rules(), engine::Live::default()).unwrap();
    let told = ToldArt::of(&at_start).unwrap();
    let fake = told.art.objects.len() - 1;
    let played = engine::played(&faked, Art::Told(&told), rules(), &templates()).unwrap();
    assert!(played.moves.iter().any(|m| m.sighted.gone.contains(&fake)));
    // At the start it is gone too: a typed object told and not in view was taken.
    let start = engine::start(
        &faked,
        Art::Told(&told),
        &templates(),
        &town_art(),
        records(),
        rules(),
    )
    .unwrap();
    let gone = start.table.get("gone").and_then(Value::as_array).unwrap();
    assert!(gone.contains(&Value::Integer(i64::try_from(fake).unwrap())));
}

#[test]
fn a_cast_s_reveal_is_the_cast_s_not_the_next_walk_s() {
    // E24 M6 T8 (R4-3, design-m6 section 6.51): Red's walk north told as a cast's command in play's
    // record: what its reveal shows is the cast's, an empty boat with it, and a walk after it
    // tells none of it again. In a record on its map's file no cast is told: the next walk's.
    use h3_protocol::wire::game::{AdventureCommand, Boat, GameCommand, Pos};
    let g = game_on(map_file(&north_map()));
    let text = hosted_records(&g, 1, true).swap_remove(0);
    let record = engine::parse(&text).unwrap();
    let live = |record| engine::live(record, rules(), engine::Live::default()).unwrap();
    let walked = live(record.clone());
    let told = ToldArt::of(&walked.first().unwrap().adventure).unwrap();
    let played = |loaded: &engine::Loaded| {
        engine::played(loaded, Art::Told(&told), rules(), &templates()).unwrap()
    };
    let shown = played(&walked).moves[0].sighted.clone();
    assert!(!shown.pictures.is_empty());
    assert!(played(&walked).casts.is_empty());
    let mut cast = record.clone();
    let boat = Boat {
        tile: Pos {
            x: 9,
            y: 4,
            level: 0,
        },
        kind: 1,
        facing: 2,
    };
    let mut at = 0;
    for (i, message) in cast.messages.iter_mut().enumerate() {
        match message {
            ServerMessage::GameAccepted { command, .. } => {
                if let GameCommand::Adventure {
                    command: AdventureCommand::MoveHero { hero, .. },
                } = *command
                {
                    *command = GameCommand::Cast {
                        hero,
                        spell: 8,
                        target: None,
                    };
                }
            }
            ServerMessage::GameReveal { reveal, .. } if at == 0 => {
                reveal.adventure.boats.push(boat);
                at = i;
            }
            _ => {}
        }
    }
    // The same walk after it, its events and its reveal none of the cast's.
    cast.messages.truncate(at + 1);
    cast.messages.push(accepted(GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: red_hero(&g),
            path: vec![Pos {
                x: 10,
                y: 7,
                level: 0,
            }],
        },
    }));
    let cast = played(&live(cast));
    assert_eq!(cast.casts.len(), 1);
    assert_eq!(cast.casts[0].sighted, shown);
    let boats: Vec<_> = cast.casts[0]
        .boats
        .iter()
        .map(|b| (b.at.x, b.at.y))
        .collect();
    assert_eq!(boats, [(9, 4)]);
    assert_eq!(cast.moves[0].sighted, Sighted::default());
    assert!(cast.moves[0].boats.is_empty());
}

/// Red's hero of `g`.
fn red_hero(g: &Game) -> u16 {
    (g.observation.adventure.heroes.iter())
        .find(|h| h.owner == 0)
        .unwrap()
        .id
}

#[test]
fn a_record_tells_a_last_step_not_paid_from_a_visit_from_beside() {
    // E24 M8 (ADV-MOV-006, MCL-Q189 (a)): Red's hero on (10, 10), facing east at first, walks
    // north and tries a step its points left do not pay: nothing told but the points gone. A visit
    // from beside pays its step, so never from no points, and turns the hero first; an event ends
    // the walk on its own tile, with the points left there.
    use h3_map_view::timeline::Halt;
    use h3_protocol::wire::game::{AdventureCommand, AdventureEvent, GameCommand, GameEvent, Pos};
    let g = game();
    let red = red_hero(&g);
    let p = |x, y| Pos { x, y, level: 0 };
    let event = |event| GameEvent::Adventure { event };
    let step = |from, to, left: u32| {
        event(AdventureEvent::HeroStepped {
            hero: red,
            from: Some(from),
            to: Some(to),
            points: Some(left),
            unseen: None,
        })
    };
    let points = |movement| {
        event(AdventureEvent::MovementChanged {
            hero: red,
            movement,
            max_movement: 2000,
            can_move: movement > 0,
        })
    };
    let turned = |facing| event(AdventureEvent::HeroTurned { hero: red, facing });
    let fired = event(AdventureEvent::EventFired {
        hero: red,
        tile: p(10, 9),
        text: None,
    });
    let battle = |at: Pos| GameEvent::BattleStarted {
        heroes: [Some(red), None],
        tile: at,
        hidden: false,
    };
    let read = |path: &[Pos], told: Vec<GameEvent>| {
        let walk = accepted(GameCommand::Adventure {
            command: AdventureCommand::MoveHero {
                hero: red,
                path: path.to_vec(),
            },
        });
        let record = text(&g.header, &[snapshot(&g.observation), walk, events(told)]);
        let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
        let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
        let walk = played.moves[0].clone();
        (walk.halt, walk.points, played.visits[0].at)
    };
    let at = |x, y| h3_map::model::Pos { x, y, z: 0 };
    let first = || step(p(10, 10), p(10, 9), 80);
    let (north, ahead, aside) = (p(10, 9), p(10, 8), p(11, 8));
    let unpaid = Some(Halt::Unpaid);
    // The step past (10, 9) not paid: not turned to it; from no points left, straight ahead too.
    let told = read(&[north, aside], vec![first(), points(0)]);
    assert_eq!(told, (unpaid, vec![Some(80), Some(0)], at(10, 9)));
    let spent = step(p(10, 10), p(10, 9), 0);
    let told = read(&[north, ahead], vec![spent, points(0)]);
    assert_eq!(told, (unpaid, vec![Some(0), Some(0)], at(10, 9)));
    // Straight ahead from points left: onto a bare tile too; toward an object, one come in play or
    // a hero read as the visit it may be (play knows better).
    let told = read(&[north, ahead], vec![first(), points(0)]);
    assert_eq!(told, (unpaid, vec![Some(80), Some(0)], at(10, 9)));
    let laid = (0..g.art.objects.len()).find_map(|i| h3_map_view::objects::entrance(&g.art, i));
    let (x, y) = laid.unwrap();
    let laid = p(u16::try_from(x).unwrap(), u16::try_from(y).unwrap());
    let anchor = g.observation.adventure.objects[0].anchor;
    let others = &g.observation.adventure.heroes;
    let other = others.iter().find(|h| h.id != red).unwrap().pos;
    for to in [laid, anchor, other] {
        let below = |n| p(to.x, to.y + n);
        let up = step(below(2), below(1), 80);
        let told = read(&[below(1), to], vec![up, points(0)]);
        assert_eq!((told.0, told.1), (None, vec![Some(80), Some(0)]), "{to:?}");
    }
    // The first step not paid.
    let told = read(&[north], vec![points(0)]);
    assert_eq!(told, (unpaid, vec![Some(0)], at(10, 9)));
    // Visits from beside: the hero turned to the object, points left, a battle on the tile.
    let corner = |n| p(laid.x - 1, laid.y + n);
    let up = step(corner(2), corner(1), 80);
    let told = read(&[corner(1), laid], vec![up.clone(), turned(1), points(0)]);
    assert_eq!(told.0, None);
    let told = read(&[corner(1), laid], vec![up, points(0)]);
    assert_eq!(told.0, unpaid);
    let told = read(&[north, aside], vec![first(), points(5)]);
    assert_eq!(told.0, None);
    let told = read(&[north, aside], vec![first(), battle(aside), points(0)]);
    assert_eq!(told.0, None);
    // An event on (10, 9), its guards' battle too: its points past the walk's tiles.
    let kept = |halt| (Some(halt), vec![Some(80), None], at(10, 9));
    let told = read(&[north, aside], vec![first(), fired.clone(), points(80)]);
    assert_eq!(told, kept(Halt::Event));
    let told = read(&[north, aside], vec![first(), battle(north), points(80)]);
    assert_eq!(told, kept(Halt::Event));
    let told = read(&[north, aside], vec![first(), fired, points(300)]);
    assert_eq!(told.1, [Some(80), None, Some(300)]);
}

#[test]
fn the_original_cuts_a_flyer_s_and_a_water_walker_s_walks_on_land() {
    // E24 M8 (MCL-Q189 (a), 0x407D53 to 0x407D9E).
    use h3_protocol::wire::game::Artifact;
    let g = game();
    let red = red_hero(&g);
    let cut = |spells: (Option<u8>, Option<u8>), worn: Option<&str>, boat: Option<u8>| {
        let mut view = g.observation.clone();
        let heroes = &mut view.adventure.heroes;
        let hero = heroes.iter_mut().find(|h| h.id == red).unwrap();
        let own = hero.own.as_mut().unwrap();
        (own.spells.fly, own.spells.water_walk) = spells;
        hero.boat = boat;
        let info = view.heroes.iter_mut().find(|h| h.id == red).unwrap();
        let details = info.details.as_mut().unwrap();
        details.worn[0] = worn.map(|key| Artifact {
            artifact: rules().core().artifact_by_key(key).unwrap().raw(),
            spell: None,
        });
        engine::cut(&view, red, rules())
    };
    let none = (None, None);
    assert!(!cut(none, None, None));
    assert!(!cut(none, Some("sod:admirals_hat"), None));
    assert!(cut((Some(0), None), None, None) && cut((None, Some(0)), None, None));
    assert!(cut(none, Some("base:angel_wings"), None));
    assert!(cut(none, Some("base:boots_of_levitation"), None));
    assert!(!cut((Some(3), Some(3)), Some("base:angel_wings"), Some(1)));
    assert!(!engine::cut(&g.observation, u16::MAX, rules()));
}

#[test]
fn a_walk_flies_by_fly_or_a_worn_artifact_on_land() {
    // E24 M6 T8 (R4-5, design-m6 section 6.51): Fly's level on for the day or Angel Wings worn, on
    // land; no other artifact, a combination without such a part or a hero in a boat.
    use h3_protocol::wire::game::{AdventureCommand, Artifact, GameCommand, Pos};
    let g = game();
    let red = red_hero(&g);
    let walk = accepted(GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: red,
            path: vec![Pos {
                x: 11,
                y: 10,
                level: 0,
            }],
        },
    });
    let flying = |fly: Option<u8>, worn: Option<&str>, boat: Option<u8>| {
        let mut view = g.observation.clone();
        let hero = (view.adventure.heroes.iter_mut())
            .find(|h| h.id == red)
            .unwrap();
        hero.own.as_mut().unwrap().spells.fly = fly;
        hero.boat = boat;
        let info = view.heroes.iter_mut().find(|h| h.id == red).unwrap();
        let details = info.details.as_mut().unwrap();
        details.worn[0] = worn.map(|key| Artifact {
            artifact: rules().core().artifact_by_key(key).unwrap().raw(),
            spell: None,
        });
        let record = text(&g.header, &[snapshot(&view), walk.clone()]);
        let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
        let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
        played.moves[0].flying
    };
    assert!(!flying(None, None, None));
    assert!(flying(Some(0), None, None));
    assert!(flying(None, Some("base:angel_wings"), None));
    assert!(!flying(None, Some("sod:admirals_hat"), None));
    assert!(!flying(Some(3), Some("base:angel_wings"), Some(1)));
}

#[test]
fn bad_pictures_and_owners_in_play_s_frames_are_refused() {
    // E24 M8 T2b3b2: a reveal naming a template not told; an object owned by no player; a map
    // without a picture layer.
    let g = game_on(map_file(&north_map()));
    let text = hosted_records(&g, 1, true).swap_remove(0);
    let record = engine::parse(&text).unwrap();
    let live = engine::live(record.clone(), rules(), engine::Live::default()).unwrap();
    let told = ToldArt::of(&live.first().unwrap().adventure).unwrap();
    let mut bad = record.clone();
    let reveal = bad.messages.iter_mut().find_map(|m| match m {
        ServerMessage::GameReveal { reveal, .. } => Some(reveal),
        _ => None,
    });
    let reveal = reveal.unwrap();
    let object = h3_protocol::wire::game::ObjectPicture(1, 1, 0, None, 999);
    reveal.adventure.pictures.objects.push(object);
    let bad = engine::live(bad, rules(), engine::Live::default()).unwrap();
    assert!(matches!(
        engine::played(&bad, Art::Told(&told), rules(), &templates()),
        Err(Refused::Told(ArtError::Template(_)))
    ));
    let mut owned = record;
    let ServerMessage::GameSnapshot { observation, .. } = &mut owned.messages[0] else {
        panic!("no snapshot first");
    };
    let sawmill = (observation.adventure.objects.iter_mut())
        .find(|o| o.owner.is_some())
        .unwrap();
    sawmill.owner = Some(9);
    let owned = engine::live(owned, rules(), engine::Live::default()).unwrap();
    let refused = engine::start(
        &owned,
        Art::Told(&told),
        &templates(),
        &town_art(),
        records(),
        rules(),
    );
    assert_eq!(refused.unwrap_err(), Refused::Player(9));
    let mut raw = h3_map::read(&g.bytes, &Limits::default()).unwrap();
    raw.terrain.tiles.pop();
    assert!(h3_map_view::art::told::map_pictures(&raw).is_err());
}

#[test]
fn the_in_process_host_gives_its_map_s_texts_with_its_pictures() {
    // E24 M8 T3b (MCL-Q62 (a)): each kind of an object's own text, by its index in the static
    // layer, as the hot seat's session takes them (`art::told::map_texts`).
    use h3_map::model::{
        Body, EventBody, Message, Mission, Object, Pos as MapPos, Quest, Rewards, Template, Text,
    };
    use h3_protocol::session::game::TextKind;
    let mut raw = h3_map::read(&map_file(&north_map()), &Limits::default()).unwrap();
    let first = u32::try_from(raw.templates.len()).unwrap();
    let statics = u32::try_from(h3_map::pictures(&raw).unwrap().objects.len()).unwrap();
    for (class, def) in [
        (6, "AVA0128.def"),
        (79, "AVTgold0.def"),
        (91, "AVXsn100.def"),
        (26, "AVZevnt0.def"),
        (215, "AVXbor80.def"),
    ] {
        raw.templates.push(Template {
            def: Text(def.as_bytes().to_vec()),
            class,
            ..Template::default()
        });
    }
    let message = |t: &str| {
        Some(Message {
            text: Text(t.as_bytes().to_vec()),
            guards: None,
        })
    };
    let bodies = [
        Body::Pandora {
            message: message("Open"),
            rewards: Rewards::default(),
        },
        Body::Resource {
            message: message("Fight?"),
            amount: 0,
        },
        Body::Sign(Text(b"Turn back".to_vec())),
        Body::Event(EventBody {
            message: message("It fires"),
            ..EventBody::default()
        }),
        // A quest's three (E24 L9b).
        Body::QuestGuard(Some(Quest {
            mission: Mission::Level(5),
            deadline: -1,
            first_visit: Text(b"Halt".to_vec()),
            next_visit: Text(b"Not yet".to_vec()),
            completed: Text(b"Pass?".to_vec()),
        })),
    ];
    for (k, (body, x)) in bodies.into_iter().zip(2u8..).enumerate() {
        raw.objects.push(Object {
            pos: MapPos { x, y: 15, z: 0 },
            template: first + u32::try_from(k).unwrap(),
            body,
        });
    }
    let pictures = h3_map_view::art::told::map_pictures(&raw).unwrap();
    let told: Vec<_> = (pictures.texts.objects.iter())
        .map(|o| (o.index - statics, o.kind, o.text.as_str()))
        .collect();
    assert_eq!(
        told,
        [
            (0, TextKind::Pandora, "Open"),
            (1, TextKind::Guards, "Fight?"),
            (2, TextKind::Sign, "Turn back"),
            (3, TextKind::Event, "It fires"),
            (4, TextKind::QuestFirst, "Halt"),
            (4, TextKind::QuestNext, "Not yet"),
            (4, TextKind::QuestDone, "Pass?"),
        ]
    );
}

#[test]
fn what_the_viewer_s_own_commands_took_comes_with_the_next_turn_told() {
    // E24 M8 T9 (R5-2): what the viewer's own turn took off the map or flagged is given to the
    // next turn's table too (`Played::loose`'s packet): a visit's box open as the time ran out
    // shows none of it. An object it was told alone (an event's removal is none of the object's
    // it lies on), a flag; a record drawn on its file the same, by its file's objects. With it
    // each of its turns' towns' choices (R4-3).
    use h3_protocol::wire::game::{AdventureEvent, GameEvent};
    let g = game_on(map_file(&north_map()));
    let text = hosted_records(&g, 1, true).swap_remove(0);
    let mut record = engine::parse(&text).unwrap();
    let live = |record| engine::live(record, rules(), engine::Live::default()).unwrap();
    let first = live(record.clone()).first().unwrap().clone();
    let object = first.adventure.objects[0].clone();
    let (object_type, anchor) = (object.object_type, object.anchor);
    let removed = |object_type| AdventureEvent::ObjectRemoved {
        object_type,
        anchor,
    };
    let taken = [
        removed(object_type),
        removed(9_999),
        AdventureEvent::ObjectFlagged {
            object_type,
            anchor,
            owner: 1,
        },
    ];
    let taken = taken.map(|event| GameEvent::Adventure { event });
    let ends = |m: &ServerMessage| {
        matches!(m, ServerMessage::GameEvents { events, .. }
            if events.contains(&GameEvent::TurnEnded { player: 0 }))
    };
    let at = record.messages.iter().position(ends).unwrap();
    record.messages.insert(at, events(taken.to_vec()));
    let told = ToldArt::of(&first.adventure).unwrap();
    let played = engine::played(
        &live(record.clone()),
        Art::Told(&told),
        rules(),
        &templates(),
    )
    .unwrap();
    let [(0, end)] = &played.between[..] else {
        panic!("{:?}", played.between);
    };
    let index = told.find(&object, &[]).unwrap();
    assert_eq!(end.told.gone, [index]);
    assert_eq!(end.told.owners, [(index, Some(1))]);
    assert!(end.removed.is_empty() && end.taken.is_empty() && end.flagged.is_empty());
    assert_eq!(played.loose, core::slice::from_ref(&end.told));
    // Red's day 2 is the last table; the others' hold no choice.
    assert_eq!(played.towns.len(), played.turns.len());
    assert!(played.towns.iter().all(Vec::is_empty));
    let mut on_file = engine::load(&text, &g.bytes, rules()).unwrap();
    on_file.record = record;
    let played = engine::played(&on_file, Art::File(&g.art), rules(), &templates()).unwrap();
    let [(0, end)] = &played.between[..] else {
        panic!("{:?}", played.between);
    };
    assert_eq!((end.told.gone.len(), end.told.owners.len()), (1, 1));
}

#[test]
fn a_viewer_s_turn_tells_its_towns_choices() {
    // E24 M8 T9 (R4-3): each of the viewer's turns' starts gives what choosing its towns shows
    // then, by its town list's order: the start's own (`the_panels_of_a_start`'s) on the same view,
    // none once the town is another player's; a computer's turn's table none.
    use h3_map_view::live::Chosen;
    use h3_protocol::wire::game::{AdventureEvent, GameEvent};
    let g = panels_game(None);
    let at_start = start(&g, &g.observation).unwrap();
    let chosen = Chosen::read(&at_start.table["chosen"]).unwrap().towns;
    assert!(chosen.len() == 1 && chosen[0].is_some());
    let town = &g.observation.towns[0];
    let lost = GameEvent::Adventure {
        event: AdventureEvent::TownCaptured {
            town: town.town,
            anchor: town.anchor,
            owner: 1,
        },
    };
    let day = |before: Vec<GameEvent>| {
        let turn = GameEvent::TurnStarted { player: 0 };
        let messages = [
            snapshot(&g.observation),
            events(vec![turn.clone()]),
            events(vec![GameEvent::TurnStarted { player: 1 }]),
            events(before),
            events(vec![GameEvent::TurnEnded { player: 1 }, turn]),
        ];
        let loaded = engine::load(&text(&g.header, &messages), &g.bytes, rules()).unwrap();
        engine::played(&loaded, Art::File(&g.art), rules(), &templates())
            .unwrap()
            .towns
    };
    assert_eq!(day(Vec::new()), [chosen.clone(), chosen.clone()]);
    assert_eq!(day(vec![lost]), [chosen, Vec::new()]);
}
