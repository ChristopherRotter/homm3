//! `h3_map_view::engine::town_after` (E24 M7 T3b2b; `docs/epics/E24-design-m7.md` §7.24): a
//! town screen's heroes' moves as the map learns them at its close, from the engine's views of a
//! game on a situation's map before and after the moves (the repository's packs; no
//! installation); since E24 M7 T4d2 (§7.30) its builds' town list rows and map pictures.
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
use h3_map::writer::{self, ObjectTemplate};
use h3_map_view::art::MapArt;
use h3_map_view::engine::{Creatures, others_changed, town_after};
use h3_map_view::live::{Drawn, Facing, KingdomTown, LiveHero, TOWN_CLASS, TownListed};
use h3_map_view::situation::Situation;
use h3_map_view::tables::{self, TownArt};
use h3_map_view::timeline::SeenHero;
use h3_map_view::town::played::build_index;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::GameObservation;

/// The game's templates: a Castle, a hero's.
const LINES: [&str; 2] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
];

/// Red's Castle with its own garrison and Red's hero on its entrance, another of Red's away,
/// Blue's; since E24 M7 T4d2 a second Castle of Red's without a Fort, Red rich enough to build.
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
    { at = [24, 20], faction = 0, owner = 0, buildings = "village", name = "Ashford" },
]
resources = [50, 50, 50, 50, 50, 50, 90000]
select = { hero = [8, 10] }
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

/// The map's towns' pictures (the committed view tables' `[map.towns]`).
fn town_art() -> &'static TownArt {
    static ART: OnceLock<TownArt> = OnceLock::new();
    ART.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml");
        let text = std::fs::read_to_string(path).unwrap();
        tables::load(&[tables::parse(&text).unwrap()], "base")
            .unwrap()
            .map
            .towns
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
    let still = town_after((&before, &before, &[]), (&art, town_art()), None, numbered);
    assert!(still.gone.is_empty() && still.came.is_empty());
    let listed: Vec<u8> = still.heroes.iter().map(|h| h.0).collect();
    assert_eq!(listed.len(), 2);
    assert!(listed.contains(&visitor) && listed.contains(&away));
    // The visitor into the garrison: gone (Blue's hero never), the list Red's other hero alone,
    // its row and window the view's, the town's window its garrison hero's (the garrison's
    // Pikemen joined its army).
    moved(&mut state, TownHeroChange::Enter);
    let entered = red(&state);
    let after = town_after((&before, &entered, &[]), (&art, town_art()), None, numbered);
    assert_eq!(after.gone, [visitor]);
    assert!(after.came.is_empty());
    assert_eq!(after.heroes.len(), 1);
    let (id, row, status) = &after.heroes[0];
    assert_eq!(*id, away);
    assert_eq!(row.portrait, away);
    assert!(row.movable && !row.asleep && row.points > 0);
    assert_eq!(status.hero, away);
    let town = &after.towns[0].chosen.status;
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
    let after = town_after((&entered, &left, &[]), (&art, town_art()), None, numbered);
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
    let town = &after.towns[0].chosen.status;
    assert!(!town.garrison && town.army.iter().all(Option::is_none));
    // The visitor's window after: its army with the garrison's.
    assert_eq!(after.heroes[1].2.army[1].map(|s| s.count), Some(50));
    // In and out within one screen (E24 M7 T8c, design-m7 §7.64, the hand test of kit m7b): on
    // the map at both views, put there by the screen's Leave (`hero_hide`, then `hero_place`):
    // gone and come again, facing right. Not placed, or placed and gone in again: as the views.
    let id = (before.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (14, 8))
        .unwrap()
        .id;
    let again = town_after((&before, &left, &[id]), (&art, town_art()), None, numbered);
    assert_eq!(again.gone, [visitor]);
    assert_eq!(again.came, after.came);
    let kept = town_after((&before, &left, &[]), (&art, town_art()), None, numbered);
    assert!(kept.gone.is_empty() && kept.came.is_empty());
    let inside = town_after(
        (&before, &entered, &[id]),
        (&art, town_art()),
        None,
        numbered,
    );
    assert_eq!(inside.gone, [visitor]);
    assert!(inside.came.is_empty());
}

#[test]
fn a_window_that_changed_more_than_its_visitor_tells_the_map() {
    // E24 M6 T8 (R7-3, design-m6 section 6.51): a stack given to another own hero by a meeting (its
    // army), its details or another hero come tell the map; the visitor's own change alone does
    // not, nor another player's hero's.
    let (_, mut state) = game();
    let before = red(&state);
    let standing = |o: &GameObservation, x: u16, y: u16| {
        let hero = (o.adventure.heroes.iter()).position(|h| (h.pos.x, h.pos.y) == (x, y));
        hero.unwrap()
    };
    let (visitor, away) = (standing(&before, 14, 8), standing(&before, 8, 10));
    let [visitor_id, away_id] = [visitor, away].map(|i| before.adventure.heroes[i].id);
    assert!(!others_changed(&before, &before, visitor_id));
    let mut given = before.clone();
    let own = given.adventure.heroes[away].own.as_mut().unwrap();
    own.army[0].count += 5;
    assert!(others_changed(&before, &given, visitor_id));
    assert!(!others_changed(&before, &given, away_id));
    let mut worn = before.clone();
    let info = worn.heroes.iter_mut().find(|h| h.id == away_id).unwrap();
    info.details.as_mut().unwrap().mana += 1;
    assert!(others_changed(&before, &worn, visitor_id));
    let mut theirs = before.clone();
    let mut blue = theirs.adventure.heroes[away].clone();
    (blue.id, blue.owner, blue.own) = (99, 1, None);
    theirs.adventure.heroes.push(blue);
    assert!(!others_changed(&before, &theirs, visitor_id));
    // A hero come (a map Tavern's hire; here one out of a garrison), one of another owner before.
    moved(&mut state, TownHeroChange::Enter);
    let entered = red(&state);
    moved(&mut state, TownHeroChange::Leave);
    assert!(others_changed(&entered, &red(&state), away_id));
    let mut taken = before.clone();
    taken.adventure.heroes[away].owner = 1;
    assert!(others_changed(&taken, &before, visitor_id));
}

/// Red's build of the building of original id `building` in the town `town` (a Castle's).
#[track_caller]
fn built(state: &mut GameState, town: u16, building: u8) {
    let index = build_index(rules(), 0, building).unwrap();
    let building = h3_towns::BuildingId::from_index(usize::from(index)).unwrap();
    let command = GameCommand::Town(TownCommand::Build {
        town: TownId::new(town),
        building,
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

/// The town list's row of the town at `(x, y)` in `o`, as `after`'s towns give it.
fn row_of(o: &GameObservation, towns: &[TownListed], x: u16, y: u16) -> KingdomTown {
    let red = o.adventure.viewer;
    let place = o
        .towns
        .iter()
        .filter(|t| t.owner == Some(red))
        .position(|t| (t.anchor.x, t.anchor.y) == (x, y))
        .unwrap();
    towns[place].row
}

#[test]
fn a_fort_built_changes_the_towns_picture_and_its_row() {
    // E24 M7 T4d2 (design-m7 §7.30): nothing built, every row the view's (no day's mark), no
    // picture changed; the Fort built in Ashford: its row marked with the day and its fort, its
    // object drawn as a Castle with a Fort (`object_template_redraw`'s copy); Brightmoor's row as
    // it was. A Town Hall in Brightmoor changes no picture.
    let (art, mut state) = game();
    let creatures = Creatures::new(rules());
    let numbered = (rules(), &creatures);
    let before = red(&state);
    let still = town_after((&before, &before, &[]), (&art, town_art()), None, numbered);
    assert!(still.pictures.is_empty());
    assert_eq!(still.towns.len(), 2);
    let ashford = row_of(&before, &still.towns, 24, 20);
    assert!(!ashford.fort && !ashford.built && ashford.faction == 0);
    assert!(row_of(&before, &still.towns, 16, 8).fort);
    built(&mut state, 1, 7);
    let fort = red(&state);
    let after = town_after((&before, &fort, &[]), (&art, town_art()), None, numbered);
    let ashford = row_of(&fort, &after.towns, 24, 20);
    assert!(ashford.fort && ashford.built);
    // The Fort's cost spent: 20 wood, 20 ore, 5000 gold (the resource bar's order).
    let (had, has) = (still.resources.unwrap(), after.resources.unwrap());
    assert_eq!(
        [has[0], has[2], has[6]],
        [had[0] - 20, had[2] - 20, had[6] - 5000]
    );
    let brightmoor = row_of(&fort, &after.towns, 16, 8);
    assert!(brightmoor.fort && !brightmoor.built);
    let index = art
        .objects
        .iter()
        .position(|o| (o.anchor.x, o.anchor.y) == (24, 20))
        .unwrap();
    assert_eq!(
        after.pictures,
        [(
            index,
            Drawn {
                def: "AVCcasx0.def".to_owned(),
                own: None,
                class: TOWN_CLASS,
                subclass: 0,
            }
        )]
    );
    // Brightmoor's Town Hall (no fort level): its row marked, its picture kept.
    built(&mut state, 0, 11);
    let hall = red(&state);
    let after = town_after((&fort, &hall, &[]), (&art, town_art()), None, numbered);
    assert!(after.pictures.is_empty());
    let brightmoor = row_of(&hall, &after.towns, 16, 8);
    assert!(brightmoor.fort && brightmoor.built);
}

#[test]
fn a_boat_the_screen_built_is_put_on_the_map() {
    // E24 M7 T6e1 (design-m7 §7.68): the view after the screen holds an empty boat on a tile the
    // view before held none (the town's Shipyard's): put on the map at the close; one already
    // there or past the map's facings not.
    let (art, state) = game();
    let creatures = Creatures::new(rules());
    let numbered = (rules(), &creatures);
    let before = red(&state);
    let boat = |x, facing| h3_protocol::wire::game::Boat {
        tile: h3_protocol::wire::game::Pos { x, y: 12, level: 0 },
        kind: 1,
        facing,
    };
    let mut was = before.clone();
    was.adventure.boats.push(boat(4, 2));
    let mut after = was.clone();
    after.adventure.boats.extend([boat(6, 2), boat(8, 9)]);
    let shown = town_after((&was, &after, &[]), (&art, town_art()), None, numbered);
    assert_eq!(shown.boats.len(), 1);
    assert_eq!((shown.boats[0].at.x, shown.boats[0].at.y), (6, 12));
    assert_eq!(
        (shown.boats[0].kind, shown.boats[0].facing),
        (1, Facing::Right)
    );
    let still = town_after((&before, &before, &[]), (&art, town_art()), None, numbered);
    assert!(still.boats.is_empty());
}
