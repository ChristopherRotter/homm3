//! `h3_map_view::town::played` (E24 M7 T3a; `docs/epics/E24-design-m7.md` §7.20): the town
//! screen's facts from the engine's view of a game on a situation's map (the repository's packs,
//! the committed tables; no installation), the view altered where a game's start has none of a
//! case (a garrison hero, a Portal's creature, a Pond's draw, an upgraded dwelling). Integration
//! tests alone (the coverage gate counts the library's two builds apart).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::{self, ObjectTemplate};
use h3_map::{Limits, MAP_IMPORT_VERSION};
use h3_map_view::art::MapArt;
use h3_map_view::creature::{self, At, Whose};
use h3_map_view::engine::Creatures;
use h3_map_view::garrison::Picture;
use h3_map_view::situation::Situation;
use h3_map_view::tables::{self, ViewArt};
use h3_map_view::town::Table;
use h3_map_view::town::growth::Growth;
use h3_map_view::town::played::{self, Sources};
use h3_map_view::town::sequence::Book;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::game::{
    Amount, ArmyRef, ArmySlot, GameCommand, GameObservation, GarrisonStack, HeroLook,
    HeroQuickView, MapIdentity, OwnLook, TownArmy, TownCommand, TownOffer, TownScreen,
    UpgradeOffer,
};
use h3_protocol::wire::{Affects, MoraleLuck, Source, WireU64};
use h3_render::Bugs;
use h3_ui::stats::Building;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_view::tables::Tables;

/// The game's templates: three factions' towns, a hero's.
const LINES: [&str; 4] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVCramx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 1 1 0",
    "AVCdunx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 5 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
];

/// Red's Castle named by the map with a garrison, its Dungeon unnamed, its Rampart with a Village
/// Hall; Red's heroes, Blue's.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [12, 12], class = 5, name = "Quillon", map_army = [[28, 20]] },
    { at = [8, 10], class = 1, map_army = [[0, 15], [139, 5]] },
    { at = [33, 33], owner = 1, class = 6 },
]
towns = [
    { at = [16, 8], faction = 0, owner = 0, buildings = "fort", name = "Brightmoor", garrison = [[0, 50]] },
    { at = [24, 20], faction = 5, owner = 0, buildings = "capitol" },
    { at = [30, 10], faction = 1, owner = 0, buildings = "village" },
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

/// The battle's committed asset tables, Complete's.
fn battle() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let files: Vec<_> = ["base", "ab", "sod"]
            .iter()
            .map(|id| {
                let text = std::fs::read_to_string(dir.join(format!("{id}.toml"))).unwrap();
                h3_view::tables::parse(&text).unwrap()
            })
            .collect();
        h3_view::tables::load(&files, "sod").unwrap()
    })
}

/// The map's committed view tables.
fn art() -> &'static ViewArt {
    static ART: OnceLock<ViewArt> = OnceLock::new();
    ART.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml");
        let text = std::fs::read_to_string(path).unwrap();
        tables::load(&[tables::parse(&text).unwrap()], "base")
            .unwrap()
            .map
    })
}

fn texts() -> Catalogue {
    let json = r#"{ "hero.8": "Rion", "town-name.40": "Unnamed" }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// A game on the map: its art and Red's first observation.
fn game() -> (MapArt, GameObservation) {
    game_of(MAP)
}

/// A game on the situation `text`'s map: its art and Red's first observation.
fn game_of(text: &str) -> (MapArt, GameObservation) {
    let templates: Vec<ObjectTemplate> = LINES
        .iter()
        .map(|l| ObjectTemplate::from_objects_txt(l).unwrap())
        .collect();
    let (map, extras) = Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let rules = rules();
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    (
        MapArt::from_raw(&raw).unwrap(),
        observe(&state, rules, Viewer::Player(PlayerId::new(0))),
    )
}

/// The sources of the game's map art `map`.
fn sources<'a>(map: &'a MapArt, creatures: &'a Creatures, texts: &'a Catalogue) -> Sources<'a> {
    Sources {
        rules: rules(),
        art: art(),
        map,
        tables: battle(),
        creatures,
        texts,
        picks: None,
        town: town_table(),
        screens: &[],
    }
}

/// What an ally's visitor's hero screen shows (E24 L10): of the first level, nothing worn.
fn visitor_screen() -> h3_protocol::wire::game::AllyScreen {
    h3_protocol::wire::game::AllyScreen {
        level: 1,
        experience: 60,
        skills: Vec::new(),
        worn: Vec::new(),
        backpack: Vec::new(),
        mana: 10,
        facts: h3_protocol::wire::game::HeroFacts {
            primary: [1; 4],
            morale: 0,
            luck: 0,
            mana_max: 10,
            morale_luck: Vec::new(),
            stacks: Vec::new(),
            alliance: false,
        },
        formation: h3_protocol::wire::game::Formation::Loose,
        tactics: false,
        quests: Vec::new(),
    }
}

/// The town screen's tables of the repository (its factions' display pieces and companions).
fn town_table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        Table::parse(&[
            include_str!("../../../map/town/base.toml"),
            include_str!("../../../map/town/ab.toml"),
        ])
        .unwrap()
    })
}

/// The index in `faction`'s town record of the building of the original id `original`.
fn bit(faction: u16, original: u8) -> u64 {
    let record = rules()
        .towns()
        .town(h3_content::FactionId::from_raw(faction))
        .unwrap();
    let at = record
        .buildings
        .iter()
        .position(|b| b.original_id == Some(original))
        .unwrap();
    1 << at
}

fn handle(key: &str) -> u16 {
    rules().core().creature_by_key(key).unwrap().raw()
}

#[test]
fn a_games_towns_as_the_screen_shows_them() {
    let (map, o) = game();
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    // The list: Red's towns by their tiles, row by row (E24 M7 T9, MCL-Q38 (a): the Rampart, the
    // map's third, before the Dungeon, its second), the map's name or the engine's draw (E09 T88: by
    // its `TownName.txt` record), the entrance two tiles left of the anchor, the list's pictures
    // (a fort's, the Dungeon's castle).
    let list = played::list(&o, &sources);
    let named: Vec<(u16, &str, Option<[i32; 3]>, u32)> = list
        .iter()
        .map(|l| (l.town, l.name.as_str(), l.entrance, l.frame))
        .collect();
    assert_eq!(
        named,
        [
            (0, "Brightmoor", Some([14, 8, 0]), 2),
            (2, "town-name.25", Some([28, 10, 0]), 22),
            (1, "town-name.83", Some([22, 20, 0]), 12)
        ]
    );
    // A town the engine left without a name (a part without lists of names): the client's draw,
    // here without a seed its faction's first.
    let mut unnamed = o.clone();
    unnamed.towns[1].name = String::new();
    unnamed.towns[1].listed = None;
    assert_eq!(played::list(&unnamed, &sources)[2].name, "town-name.80");
    // The Castle: the engine's buildings by their original ids (the Tavern, the Fort, the Village
    // Hall, two dwellings), the cells' creatures and the week's growths, the garrison by slot under
    // Red's crest, no visitor.
    let castle = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert_eq!(castle.faction, 0);
    // Since E24 M7 T3a2 the Castle's display piece (23) standing too, never built; without the
    // town screen's tables none.
    assert_eq!(castle.standing, [5, 7, 10, 23, 30, 31]);
    assert_eq!(castle.every_built, [5, 7, 10, 30, 31]);
    let bare = Table::default();
    let tableless = Sources {
        town: &bare,
        ..crate::sources(&map, &creatures, &texts)
    };
    let plain = played::of(&o, (&list, 0, 0), &tableless).unwrap();
    assert_eq!(plain.standing, castle.every_built);
    assert_eq!((castle.place, castle.top), (Some(0), 0));
    assert_eq!(&castle.cells[..3], [Some(0), Some(2), None]);
    assert_eq!(castle.upper[0], [0, 50]);
    assert_eq!(
        (castle.lower.as_ref(), castle.visitor.as_ref()),
        (None, None)
    );
    let facts = castle.panel.facts();
    assert_eq!(
        (facts.name, facts.income, facts.viewer),
        ("Brightmoor", 500, 0)
    );
    let growths: Vec<(u32, i32)> = facts
        .levels
        .iter()
        .flatten()
        .map(|l| (l.creature, l.growth))
        .collect();
    assert_eq!(growths, [(0, 14), (2, 9)]);
    assert_eq!(castle.growths[0].unwrap().total, 14);
    assert_eq!(facts.list.frames, [2, 22, 12]);
    assert!(castle.quick.status.silo.is_empty());
    assert_eq!(castle.pond, [0, -1]);
    assert!(!castle.quick.status.garrison);
    // The hover's facts lent.
    let names = ["Brightmoor".to_owned(), "Other".to_owned()];
    let hover = castle.hover(&names);
    assert_eq!(
        (hover.faction, hover.garrison.hero, hover.visitor.army),
        (0, None, None)
    );
    assert_eq!(castle.buildings().standing, castle.standing);
    // The Dungeon: a Castle and a Capitol standing (the Fort, the Citadel and the halls
    // superseded), no dwelling.
    let dungeon = played::of(&o, (&list, 2, 0), &sources).unwrap();
    assert_eq!(dungeon.standing, [9, 13]);
    assert_eq!(dungeon.every_built, [7, 8, 9, 10, 11, 12, 13]);
    assert_eq!(dungeon.cells, [None; 8]);
    assert_eq!(dungeon.panel.facts().income, 4000);
    // The list's top at the opening (E24 M7 T3a2): the place less one, within 0 and count − 3.
    assert_eq!(
        [(0, 3), (1, 3), (2, 3), (4, 5), (3, 5), (1, 2), (0, 0)].map(|(p, c)| played::top(p, c)),
        [0, 0, 0, 2, 2, 0, 0]
    );
    // The Rampart (E24 M7 T3a2): its Village Hall's companion piece (23) standing and built.
    let rampart = played::of(&o, (&list, 1, 0), &sources).unwrap();
    assert!(rampart.standing.contains(&23) && rampart.every_built.contains(&23));
    // The panel's picture a fort's by the view's fort level (E24 M7 T8, R3-7: not the Fort's
    // original id), as the list's.
    let mut fortless = o.clone();
    fortless.towns[0].fort = 0;
    let bare = played::of(&fortless, (&list, 0, 0), &sources).unwrap();
    assert_ne!(bare.panel.facts().picture, facts.picture);
    assert_ne!(played::list(&fortless, &sources)[0].frame, list[0].frame);
}

#[test]
fn the_town_screens_answer_the_ship_the_cells_and_the_growth_boxes_parts() {
    // E24 M7's T90 read-in (design-m7 §7.56; E09 design §168, `GameQuery::TownScreen`): the town
    // the answer is of shows the ship (20) standing, never built; each cell's week the answer's;
    // the growth box's parts its share (the Statue's line the base and the castle's × the share ÷
    // 10 000), the level's Legion and the owner's dwellings at the index.
    let (map, o) = game();
    let creatures = Creatures::new(rules());
    let texts = texts();
    let mut growth = vec![0; 14];
    growth[..2].copy_from_slice(&[25, 15]);
    let mut dwellings = vec![0; 14];
    dwellings[0] = 3;
    let answer = TownScreen {
        ship: true,
        growth,
        share_bp: 5_000,
        legion: vec![1, 2, 0, 0, 0, 0, 0],
        dwellings,
        upgrades: Vec::new(),
        merchants: None,
        allies: Vec::new(),
    };
    let dungeon = TownScreen {
        ship: false,
        ..answer.clone()
    };
    let screens = [(0, answer.clone()), (1, dungeon)];
    let sources = Sources {
        screens: &screens,
        ..sources(&map, &creatures, &texts)
    };
    let list = played::list(&o, &sources);
    let castle = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert_eq!(castle.standing, [5, 7, 10, 20, 23, 30, 31]);
    assert_eq!(castle.every_built, [5, 7, 10, 30, 31]);
    let levels: Vec<(u32, i32)> = (castle.panel.facts().levels.iter())
        .flatten()
        .map(|l| (l.creature, l.growth))
        .collect();
    assert_eq!(levels, [(0, 25), (2, 15)]);
    let parts =
        |g: Option<Growth>| g.map(|g| (g.total, g.base, g.castle, g.statue, g.legion, g.external));
    assert_eq!(parts(castle.growths[0]), Some((25, 14, None, 7, 1, 3)));
    assert_eq!(parts(castle.growths[1]), Some((15, 9, None, 4, 2, 0)));
    // An answer without the ship: none (the Dungeon's, a Castle and a Capitol standing).
    let dungeon = played::of(&o, (&list, 2, 0), &sources).unwrap();
    assert_eq!(dungeon.standing, [9, 13]);
    // The fort's rows' growths the answer's; without one the engine's (the existing test's).
    let fort = played::fort(&o, (0, Some(&answer)), (rules(), battle()), 0).unwrap();
    let rows: Vec<Option<i32>> = fort.rows.iter().take(3).map(|r| r.growth).collect();
    assert_eq!(rows, [Some(25), Some(15), None]);
    let engine = played::fort(&o, (0, None), (rules(), battle()), 0).unwrap();
    assert_eq!(engine.rows[0].growth, Some(14));
}

#[test]
fn a_garrison_hero_a_visitor_an_upgrade_a_portal_a_pond_and_a_silo() {
    let (map, mut o) = game();
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    let list = played::list(&o, &sources);
    // The Castle's Halberdiers' dwelling (37) and its Resource Silo (15) built.
    let castle = &mut o.towns[0];
    let faction = castle.faction;
    let shown = castle.buildings.as_mut().unwrap();
    shown.built.0 |= bit(faction, 37) | bit(faction, 15);
    shown.pond = Some(Amount {
        resource: 2,
        amount: 4,
    });
    castle.owner_facts = None;
    // Red's first hero in its garrison, its second on the entrance.
    let red: Vec<usize> = (0..o.adventure.heroes.len())
        .filter(|&i| o.adventure.heroes[i].owner == 0)
        .collect();
    let first = o.adventure.heroes[red[0]].clone();
    o.adventure
        .garrison_heroes
        .push(h3_protocol::wire::game::GarrisonHero {
            town: 0,
            id: first.id,
            own: first.own.clone().unwrap(),
        });
    // The visit's heroes (E24 M7 T3a2): the garrison hero alone, no visitor yet; the Dungeon none.
    assert_eq!(played::heroes(&o, &list[0], &[]), [Some(first.id), None]);
    assert_eq!(played::heroes(&o, &list[2], &[]), [None, None]);
    assert!(!played::visiting(&o, &map, o.adventure.heroes[red[1]].id));
    let visitor = &mut o.adventure.heroes[red[1]];
    (visitor.pos.x, visitor.pos.y, visitor.pos.level) = (14, 8, 0);
    let visitor = visitor.id;
    // On the Castle's entrance: a town's visitor (E24 M6 T3c1b: the hero screen's Dismiss off);
    // a hero the view does not hold none.
    assert!(played::visiting(&o, &map, visitor));
    assert!(!played::visiting(&o, &map, u16::MAX));
    // The visit's heroes: the garrison hero's id, then the visitor's.
    assert_eq!(
        played::heroes(&o, &list[0], &[]),
        [Some(first.id), Some(visitor)]
    );
    // The engine's Stables object type: the town's Stables' week mark (E24 M7 T3a2).
    let stables = h3_map_view::town::visit::stables(rules()).unwrap();
    assert!(matches!(
        rules().adventure().object_types()[usize::from(stables)].kind,
        h3_adventure::ObjectKind::Stables { .. }
    ));
    let town = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert_eq!(&town.cells[..2], [Some(1), Some(2)]);
    assert_eq!(town.pond, [4, 2]);
    assert_eq!(town.panel.facts().income, 0);
    assert!(!town.quick.status.silo.is_empty());
    assert!(town.quick.status.garrison);
    assert_eq!(town.garrison_hero.as_deref(), Some("Quillon"));
    assert_eq!(town.upper[0], [28, 20]);
    assert_eq!(town.visitor.as_deref(), Some("Rion"));
    assert!(!town.visitor_ally);
    assert_eq!(town.lower.as_ref().unwrap()[..2], [[0, 15], [139, 5]]);
    // The bars' portraits: each hero's own as the view's looks give it (E24 M7 T9: a map's
    // repainted one), else its type's.
    let portraits = &art().status.portraits;
    let of_type = |id: u16| {
        let hero = o.heroes.iter().find(|h| h.id == id).unwrap();
        Picture::Portrait(portraits[usize::from(hero.hero_type)].clone())
    };
    assert_eq!(*town.panel.facts().garrison.picture, of_type(first.id));
    assert_eq!(*town.panel.facts().visitor.picture, of_type(visitor));
    o.hero_looks.heroes.push(OwnLook {
        hero: visitor,
        look: HeroLook {
            name: None,
            portrait: Some(3),
        },
    });
    let town = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert_eq!(*town.panel.facts().garrison.picture, of_type(first.id));
    assert_eq!(
        *town.panel.facts().visitor.picture,
        Picture::Portrait(portraits[3].clone())
    );
    // The Dungeon's Portal of Summoning (22) standing with a creature: a cell of its own, "+0".
    let dungeon = &mut o.towns[1];
    let faction = dungeon.faction;
    let shown = dungeon.buildings.as_mut().unwrap();
    shown.built.0 |= bit(faction, 22);
    shown.portal = Some(h3_protocol::wire::game::Summoned {
        creature: handle("base:troglodyte"),
        count: 3,
    });
    let town = played::of(&o, (&list, 2, 0), &sources).unwrap();
    assert_eq!(town.cells[0], Some(70));
    assert_eq!(town.panel.facts().portal, Some(70));
    assert_eq!(town.growths[0].unwrap().total, 0);
}

#[test]
fn a_dwelling_beside_its_base_horde_stands_as_the_originals() {
    // E24 M7 T8 (R4-1): `castle-horde`'s Griffin Tower (32) and Griffin Bastion (18) both
    // standing, as the original's (`town-hire-horde-live.toml`), though the packs' base horde
    // supersedes its dwelling; in the screen's facts, the hall's and the fort's.
    let (map, mut o) = game();
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    let list = played::list(&o, &sources);
    let castle = o.towns[0].faction;
    let shown = o.towns[0].buildings.as_mut().unwrap();
    shown.built.0 |= bit(castle, 32) | bit(castle, 18);
    let town = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert_eq!(town.standing, [5, 7, 10, 18, 23, 30, 31, 32]);
    assert_eq!(town.every_built, [5, 7, 10, 18, 30, 31, 32]);
    let hall = played::hall(&o, (0, None), rules(), 0).unwrap();
    assert_eq!(hall.standing, [5, 7, 10, 18, 30, 31, 32]);
    let fort = played::fort(&o, (0, None), (rules(), battle()), 0).unwrap();
    assert_eq!(fort.standing, hall.standing);
    // Its hire: the engine refuses the tower it holds superseded (`NotStanding`), so through the
    // buildings of its line and step by the record's roles (the Bastion), the Griffins either way.
    let griffin = |b| played::recruiting(rules(), castle, b);
    assert_eq!((griffin(32), griffin(18)), (vec![32, 18], vec![18, 32]));
    assert_eq!((griffin(39), griffin(19)), (vec![39, 19], vec![19, 39]));
    assert_eq!((griffin(5), griffin(99)), (vec![5], vec![99]));
    assert_eq!(played::recruiting(rules(), 999, 32), [32]);
    let tower = played::hire(&o, (0, &griffin(32)), rules()).unwrap();
    assert_eq!(tower, played::hire(&o, (0, &[18]), rules()).unwrap());
    assert_eq!(tower.creatures[0].creature, handle("base:griffin"));
    // The upgraded Griffin Tower (39) and the upgraded Bastion (19): the upgraded horde alone
    // stands of the four, as in both (`castle-all`).
    let shown = o.towns[0].buildings.as_mut().unwrap();
    shown.built.0 |= bit(castle, 39) | bit(castle, 19);
    let town = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert_eq!(town.standing, [5, 7, 10, 19, 23, 30, 31]);
    // The upgraded Guardhouse (37): its dwelling (30) superseded as before.
    let shown = o.towns[0].buildings.as_mut().unwrap();
    shown.built.0 |= bit(castle, 37);
    let hall = played::hall(&o, (0, None), rules(), 0).unwrap();
    assert_eq!(hall.standing, [5, 7, 10, 19, 31, 37]);
}

#[test]
fn the_halls_facts_from_the_view_and_the_offer() {
    // E24 M7 T4d1 (design-m7 §7.29): the record's buildings (no display piece), the offer's sets by
    // original id, the owner's Capitol (the Dungeon's), the boat spot the view's (none inland).
    let (_, o) = game();
    let castle = o.towns[0].faction;
    let offer = TownOffer {
        possible: WireU64(bit(castle, 0) | bit(castle, 11) | bit(castle, 32)),
        buildable: WireU64(bit(castle, 0) | bit(castle, 11)),
        payable: WireU64(bit(castle, 0)),
    };
    let hall = played::hall(&o, (0, Some(&offer)), rules(), 3).unwrap();
    assert_eq!((hall.faction, hall.viewer), (0, 3));
    assert_eq!(hall.standing, [5, 7, 10, 30, 31]);
    assert_eq!(hall.every_built, [5, 7, 10, 30, 31]);
    assert_eq!(
        (&hall.possible[..], &hall.buildable[..], &hall.payable[..]),
        (&[0, 11, 32][..], &[0, 11][..], &[0][..])
    );
    assert_eq!(hall.built_today, o.towns[0].built_today);
    assert!(hall.holds_capitol && !hall.water);
    // No offer: nothing offered. The boat spot as the view tells it.
    let mut wet = o.clone();
    wet.towns[0].buildings.as_mut().unwrap().water = true;
    let bare = played::hall(&wet, (0, None), rules(), 0).unwrap();
    assert!(bare.possible.is_empty() && bare.buildable.is_empty() && bare.payable.is_empty());
    assert!(bare.water);
    // What it refuses.
    let refused = |o: &GameObservation| played::hall(o, (0, None), rules(), 0).unwrap_err();
    assert_eq!(
        played::hall(&o, (9, None), rules(), 0).unwrap_err(),
        "town 9: not in the view"
    );
    let mut hidden = o.clone();
    hidden.towns[0].buildings = None;
    assert_eq!(refused(&hidden), "town 0: its buildings not shown");
    let mut odd = o.clone();
    odd.towns[0].faction = 999;
    assert_eq!(
        refused(&odd),
        "town 0: its faction is no town's of the rules"
    );
    // A build's index in the record: the Mage Guild's, none past it or for no town's faction.
    let index = played::build_index(rules(), castle, 0).unwrap();
    assert_eq!(1u64 << index, bit(castle, 0));
    assert_eq!(played::build_index(rules(), castle, 99), None);
    assert_eq!(played::build_index(rules(), 999, 0), None);
}

#[test]
fn what_the_facts_refuse() {
    let (map, o) = game();
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    let list = played::list(&o, &sources);
    let refused =
        |o: &GameObservation, place| played::of(o, (&list, place, 0), &sources).unwrap_err();
    assert_eq!(refused(&o, 3), "no town at the list's place 3");
    let mut gone = o.clone();
    gone.towns.remove(0);
    assert_eq!(refused(&gone, 0), "town 0: not in the view");
    let mut hidden = o.clone();
    hidden.towns[0].buildings = None;
    assert_eq!(refused(&hidden, 0), "town 0: its buildings not shown");
    let mut odd = o.clone();
    odd.towns[0].faction = 999;
    assert_eq!(
        refused(&odd, 0),
        "town 0: its faction is no town's of the rules"
    );
    // A garrison hero the view does not hold, one of no type, one past the portraits.
    let mut heroes = o.clone();
    let own = heroes.adventure.heroes[0].own.clone().unwrap();
    heroes
        .adventure
        .garrison_heroes
        .push(h3_protocol::wire::game::GarrisonHero {
            town: 0,
            id: 999,
            own,
        });
    assert_eq!(refused(&heroes, 0), "hero 999: not in the view");
    let id = heroes.heroes[0].id;
    heroes.adventure.garrison_heroes[0].id = id;
    heroes.heroes[0].hero_type = 300;
    assert_eq!(refused(&heroes, 0), format!("hero {id}: no type"));
    heroes.heroes[0].hero_type = 250;
    assert_eq!(
        refused(&heroes, 0),
        format!("hero {id}'s portrait is past the tables'")
    );
    // A visitor the view holds no hero of.
    let mut stranger = o.clone();
    let red = stranger
        .adventure
        .heroes
        .iter()
        .position(|h| h.owner == 0)
        .unwrap();
    let id = stranger.adventure.heroes[red].id;
    let at = &mut stranger.adventure.heroes[red].pos;
    (at.x, at.y, at.level) = (14, 8, 0);
    stranger.heroes.retain(|h| h.id != id);
    assert_eq!(refused(&stranger, 0), format!("hero {id}: not in the view"));
    // A town whose anchor holds no town of the map's file: no entrance, so no visitor.
    let mut moved = o.clone();
    moved.towns[0].anchor.x = 3;
    assert_eq!(played::list(&moved, &sources)[0].entrance, None);
    assert!(format!("{sources:?}").starts_with("Sources"));
}

#[test]
fn a_kept_stills_town_as_the_screen_shows_it() {
    use h3_map_view::town::dwelling::TownCreatures;
    use h3_map_view::town::quick::QuickView;
    use h3_map_view::town::still::Still;
    // castle-heroes: a garrison hero (its army the upper bar's) and a visitor.
    let heroes = Still::parse(include_str!("../../../map/town/kept/castle-heroes.toml")).unwrap();
    let plain = Still::parse(include_str!("../../../map/town/kept/castle-few.toml")).unwrap();
    // A panel's facts (the engine's Castle's: only carried through here).
    let (map, o) = game();
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    let list = played::list(&o, &sources);
    let p = played::of(&o, (&list, 0, 0), &sources).unwrap().panel;
    let quick = |p: &h3_map_view::town::still::PanelFacts| QuickView {
        status: h3_map_view::live::TownStatus {
            name: h3_map_view::live::TownName::Own(p.facts().name.to_owned()),
            buildings: 0,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        },
        picture: 0,
        owner: 0,
    };
    let names = [Some("G".to_owned()), Some("V".to_owned())];
    let shown = heroes.shown(
        p.clone(),
        (vec![None; 8], quick(&p)),
        TownCreatures::default(),
        names.clone(),
    );
    assert_eq!(shown.upper, heroes.garrison_hero_army);
    assert_eq!(shown.lower.as_ref(), Some(&heroes.visitor_army));
    assert_eq!(shown.garrison_hero.as_deref(), Some("G"));
    assert_eq!(shown.place, usize::try_from(heroes.place).ok());
    let shown = plain.shown(
        p.clone(),
        (vec![None; 8], quick(&p)),
        TownCreatures::default(),
        [None, None],
    );
    assert_eq!(shown.upper, plain.garrison);
    assert_eq!(shown.lower, None);
}

/// A town's own garrison in the creature dialog (E24 M7 T3b, design-m7 §7.22: the town screen's
/// upper bar without a garrison hero): its stack from the town's garrison in the view, the
/// creature's own numbers as a group's; its slot the engine's `ArmyRef::Garrison`; another
/// town's none.
#[test]
fn a_towns_own_garrison_shows_in_the_creature_dialog() {
    let (_, view) = game();
    let identity = MapIdentity {
        content_hash: WireU64(0),
        import_version: MAP_IMPORT_VERSION,
    };
    let manifest = manifest(rules(), identity);
    let catalogue = texts();
    let sources = creature::Sources {
        manifest: &manifest,
        rules: rules(),
        tables: battle(),
        catalogue: &catalogue,
    };
    let town = view
        .towns
        .iter()
        .find(|t| t.garrison.army.as_ref().is_some_and(|a| !a.is_empty()))
        .unwrap()
        .town;
    let at = At {
        whose: Whose::Garrison(town),
        slot: 0,
    };
    let stats = creature::of(&sources, &view, at, true, (true, None), Bugs::Original).unwrap();
    assert_eq!(stats.count, 50);
    assert_eq!(
        at.slot(),
        ArmySlot {
            army: ArmyRef::Garrison { town },
            slot: 0
        }
    );
    let elsewhere = At {
        whose: Whose::Garrison(999),
        slot: 0,
    };
    assert!(
        creature::of(
            &sources,
            &view,
            elsewhere,
            true,
            (true, None),
            Bugs::Original
        )
        .is_none()
    );
    // A creature the rules do not hold: none.
    let mut unknown = view.clone();
    let garrison = unknown.towns.iter_mut().find(|t| t.town == town).unwrap();
    garrison.garrison.army.as_mut().unwrap()[0].creature = u16::MAX;
    assert!(creature::of(&sources, &unknown, at, true, (true, None), Bugs::Original).is_none());
}

/// A hero's stack on a town's bars in the creature dialog (E24 M7 T6d3, design-m7 §7.52:
/// `creature_dialog` with the hero and the town): the hero's numbers with the town's morale (the
/// Castle's Tavern, +1) and luck (none) added before the creature's own rules, its slot the hero's;
/// a town not in the view adds nothing.
#[test]
fn a_heros_stack_in_a_town_shows_the_towns_morale() {
    let (_, view) = game();
    let identity = MapIdentity {
        content_hash: WireU64(0),
        import_version: MAP_IMPORT_VERSION,
    };
    let manifest = manifest(rules(), identity);
    let catalogue = texts();
    let sources = creature::Sources {
        manifest: &manifest,
        rules: rules(),
        tables: battle(),
        catalogue: &catalogue,
    };
    let hero = (view.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (8, 10))
        .unwrap()
        .id;
    let castle = view.towns.iter().find(|t| t.faction == 0).unwrap().town;
    let of = |whose: Whose, slot: u8| {
        let at = At { whose, slot };
        (
            creature::of(&sources, &view, at, false, (false, None), Bugs::Original).unwrap(),
            at.slot(),
        )
    };
    for slot in [0, 1] {
        let (own, own_slot) = of(Whose::Hero(hero), slot);
        let (shown, shown_slot) = of(Whose::InTown(hero, castle), slot);
        assert_eq!(shown_slot, own_slot);
        assert_eq!(shown.morale, own.morale + 1, "slot {slot}");
        assert_eq!(shown.luck, own.luck);
        assert_eq!(
            (shown.count, shown.attack, shown.speed),
            (own.count, own.attack, own.speed)
        );
        let (elsewhere, _) = of(Whose::InTown(hero, 999), slot);
        assert_eq!(elsewhere.morale, own.morale);
    }
    // Its army: the hero's; a hero without facts none.
    let mut factless = view.clone();
    for info in &mut factless.heroes {
        info.facts = None;
    }
    let at = At {
        whose: Whose::InTown(hero, castle),
        slot: 0,
    };
    assert!(
        creature::of(
            &sources,
            &factless,
            at,
            false,
            (false, None),
            Bugs::Original
        )
        .is_none()
    );
}

/// The town's morale and luck on its bars' creature dialogs (E24 M7 T9, design-m7 §7.97:
/// `creature_dialog_create` passes the town to the numbers and the descriptions): a Rampart's
/// Fountain of Fortune gives its own garrison's stacks and its visitor's +2 luck, the Tavern +1
/// morale, a Castle's Brotherhood of the Sword over it +2, each named by the description; the Hourglass of
/// the Evil Hour on the visitor sets its luck to 0, the town's too; a town unseen nothing.
#[test]
fn a_town_s_luck_and_its_buildings_show_on_its_bars() {
    let (_, mut view) = game();
    let identity = MapIdentity {
        content_hash: WireU64(0),
        import_version: MAP_IMPORT_VERSION,
    };
    let manifest = manifest(rules(), identity);
    let catalogue = texts();
    let sources = creature::Sources {
        manifest: &manifest,
        rules: rules(),
        tables: battle(),
        catalogue: &catalogue,
    };
    let hero = (view.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (8, 10))
        .unwrap()
        .id;
    let castle = view.towns.iter().position(|t| t.faction == 0).unwrap();
    view.towns[castle].garrison.army = view.towns.iter().find_map(|t| t.garrison.army.clone());
    let number = view.towns[castle].town;
    let bit = |faction: usize, key: &str| {
        let keys = &manifest.game_keys.buildings[faction];
        1u64 << keys.iter().position(|k| k == key).unwrap()
    };
    let built = |view: &mut GameObservation, faction: u16, bits: u64| {
        let town = &mut view.towns[castle];
        town.faction = faction;
        town.buildings.as_mut().unwrap().built.0 = bits;
    };
    let of = |view: &GameObservation, whose: Whose| {
        creature::of(
            &sources,
            view,
            At { whose, slot: 0 },
            true,
            (true, None),
            Bugs::Original,
        )
        .unwrap()
    };
    let bars = [Whose::Garrison(number), Whose::InTown(hero, number)];
    let mut bare = view.clone();
    built(&mut bare, 1, bit(1, "tavern"));
    let mut fountain = view.clone();
    let both = bit(1, "tavern") | bit(1, "mystic_pond") | bit(1, "fountain_of_fortune");
    built(&mut fountain, 1, both);
    for whose in bars {
        let (plain, lucky) = (of(&bare, whose), of(&fountain, whose));
        assert_eq!(lucky.luck, (plain.luck + 2).min(3), "{whose:?}");
        assert_eq!(lucky.morale, plain.morale);
        assert_eq!(plain.account.siege_morale, [Building::Tavern]);
        assert_eq!(plain.account.siege_luck, []);
        assert_eq!(lucky.account.siege_luck, [Building::Fountain]);
    }
    let mut castle = view.clone();
    let both = bit(0, "tavern") | bit(0, "brotherhood_of_the_sword");
    built(&mut castle, 0, both);
    for whose in bars {
        let account = of(&castle, whose).account;
        // (Standing over the Tavern, whose +1 its own replaces: MCL-Q312.)
        assert_eq!(account.siege_morale, [Building::Brotherhood], "{whose:?}");
    }
    // The visitor's Hourglass: the garrison's luck its town's as before.
    let artifact = (manifest.keys.artifacts.iter())
        .position(|k| k.ends_with("hourglass_of_the_evil_hour"))
        .and_then(|i| u16::try_from(i).ok())
        .unwrap();
    let info = (fountain.heroes.iter_mut()).find(|h| h.id == hero).unwrap();
    let facts = info.facts.as_mut().unwrap();
    facts.luck = 0;
    facts.morale_luck.push(MoraleLuck::LuckAtMost {
        value: 0,
        affects: Affects::Both,
        source: Source::Artifact { artifact },
    });
    let worn = of(&fountain, bars[1]);
    assert_eq!((worn.luck, worn.account.hourglass.is_some()), (0, true));
    assert_eq!(of(&fountain, bars[0]).luck, 2);
    // A town whose buildings the view does not show, one it lacks, and a hero on the map.
    let own = view.towns.iter_mut().find(|t| t.town == number).unwrap();
    own.buildings = None;
    for whose in [bars[1], Whose::InTown(hero, 999), Whose::Hero(hero)] {
        let account = of(&view, whose).account;
        assert_eq!((account.siege_morale, account.siege_luck), (vec![], vec![]));
    }
}

/// The creature dialog's Upgrade on a town's bars (E24 M7 T6d3, design-m7 §7.53; since R6, §7.85,
/// the town screen's answer's): the offer of the stack in the bar's army, its price, enabled while
/// the engine calls it payable, the engine's command naming the bar's army; none for another army,
/// an empty slot, a stack the engine offers nothing, or an offer older than the stack shown. Its
/// question's pictures: gold's, then the highest other.
#[test]
fn the_upgrade_a_towns_bars_offer() {
    let (_, view) = game();
    let town = (view.towns.iter().find(|t| t.faction == 0)).unwrap().town;
    let hero = (view.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (8, 10))
        .unwrap()
        .id;
    let [pikeman, halberdier] = [handle("base:pikeman"), handle("base:halberdier")];
    let (upper, lower) = (TownArmy::Garrison {}, TownArmy::Visitor {});
    let offer = |army, count, gold, payable| UpgradeOffer {
        army,
        slot: 0,
        creature: pikeman,
        count,
        target: halberdier,
        price: vec![Amount {
            resource: 6,
            amount: gold,
        }],
        payable,
    };
    let offers = [offer(upper, 50, 750, true), offer(lower, 15, 225, false)];
    let garrison = At {
        whose: Whose::Garrison(town),
        slot: 0,
    };
    let up = creature::upgrade(&view, (garrison, upper), &offers).unwrap();
    assert_eq!(up.target, halberdier);
    assert_eq!(up.price, [(6, 750)]);
    assert!(up.enabled);
    assert_eq!(
        up.command,
        GameCommand::Town {
            command: TownCommand::Upgrade {
                town,
                army: upper,
                slot: 0,
                target: halberdier,
            },
        }
    );
    assert_eq!(up.pictures(), [(6, 750)]);
    // A hero's stack on the bars (its 15 Pikemen) by the visitor's army, past the treasury:
    // shown, disabled.
    let visiting = At {
        whose: Whose::InTown(hero, town),
        slot: 0,
    };
    let short = creature::upgrade(&view, (visiting, lower), &offers).unwrap();
    assert_eq!(short.price, [(6, 225)]);
    assert!(!short.enabled);
    // None: its other creature (not offered), an empty slot, a town not in the view, a hero's own
    // army, no offer at all.
    let none = |at: At, army| creature::upgrade(&view, (at, army), &offers).is_none();
    assert!(none(
        At {
            slot: 1,
            ..visiting
        },
        lower
    ));
    assert!(none(
        At {
            slot: 5,
            ..garrison
        },
        upper
    ));
    assert!(none(
        At {
            whose: Whose::Garrison(999),
            slot: 0
        },
        upper
    ));
    assert!(none(
        At {
            whose: Whose::Hero(hero),
            slot: 0
        },
        lower
    ));
    assert!(creature::upgrade(&view, (garrison, upper), &[]).is_none());
    // A server's answer older than the stack shown (another count, another creature there).
    for old in [
        offer(upper, 49, 735, true),
        UpgradeOffer {
            creature: halberdier,
            ..offer(upper, 50, 750, true)
        },
    ] {
        assert!(creature::upgrade(&view, (garrison, upper), &[old]).is_none());
    }
    // The pictures: gold's, then the highest-numbered other resource above 0.
    let priced = |price: Vec<(u16, u32)>| creature::Upgrade {
        price,
        ..up.clone()
    };
    assert_eq!(
        priced(vec![(6, 4_000), (5, 4)]).pictures(),
        [(6, 4_000), (5, 4)]
    );
    assert_eq!(
        priced(vec![(1, 2), (5, 3), (6, 10)]).pictures(),
        [(6, 10), (5, 3)]
    );
    assert_eq!(priced(Vec::new()).pictures(), [(6, 0)]);
}

/// A specialist's stack on a town's bars (the town lane's E09 T92d, HER-ADV-010; E24 M7 R6): of the
/// engine's two offers of it, the specialty's before the town's, the first, as the original's town
/// screen offers it.
#[test]
fn a_specialists_stack_is_offered_its_specialtys_target() {
    let (_, view) = game();
    let town = (view.towns.iter().find(|t| t.faction == 0)).unwrap().town;
    let hero = (view.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (8, 10))
        .unwrap();
    let at = At {
        whose: Whose::InTown(hero.id, town),
        slot: 0,
    };
    let stack = hero.own.as_ref().unwrap().army[0];
    let lower = TownArmy::Visitor {};
    let offer = |target, gold| UpgradeOffer {
        army: lower,
        slot: 0,
        creature: stack.creature,
        count: stack.count,
        target,
        price: vec![Amount {
            resource: 6,
            amount: gold,
        }],
        payable: true,
    };
    let sharpshooter = handle("ab:sharpshooter");
    let offers = [
        offer(sharpshooter, 4_500),
        offer(handle("base:marksman"), 750),
    ];
    let up = creature::upgrade(&view, (at, lower), &offers).unwrap();
    assert_eq!((up.target, up.price), (sharpshooter, vec![(6, 4_500)]));
}

/// The army the Thieves' Guild copied (E24 M7 T6b3): a town's garrison's or a hero's stack with
/// neither a hero nor a town passed, the numbers the creature's own as the group's.
#[test]
fn a_copied_army_shows_in_the_creature_dialog() {
    let (_, view) = game();
    let identity = MapIdentity {
        content_hash: WireU64(0),
        import_version: MAP_IMPORT_VERSION,
    };
    let manifest = manifest(rules(), identity);
    let catalogue = texts();
    let sources = creature::Sources {
        manifest: &manifest,
        rules: rules(),
        tables: battle(),
        catalogue: &catalogue,
    };
    let town = (view.towns.iter())
        .find(|t| t.garrison.army.as_ref().is_some_and(|a| !a.is_empty()))
        .unwrap()
        .town;
    let at = At {
        whose: Whose::CopiedGarrison(town),
        slot: 0,
    };
    let garrison = At {
        whose: Whose::Garrison(town),
        slot: 0,
    };
    let stats = creature::of(&sources, &view, at, false, (false, None), Bugs::Original).unwrap();
    assert_eq!(stats.count, 50);
    assert_eq!(at.slot(), garrison.slot());
    let hero = view.hero_list[0];
    let at = At {
        whose: Whose::CopiedHero(hero),
        slot: 0,
    };
    let own = At {
        whose: Whose::Hero(hero),
        slot: 0,
    };
    let copied = creature::of(&sources, &view, at, false, (false, None), Bugs::Original).unwrap();
    let held = creature::of(&sources, &view, own, false, (false, None), Bugs::Original).unwrap();
    assert_eq!((copied.count, copied.name), (held.count, held.name));
    assert_eq!(at.slot(), own.slot());
}

/// Red's Castle; Blue's Rampart with a garrison, Red's hero on its entrance; Red and Blue one
/// team (the map's teams).
const ALLIED: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [28, 10], class = 5, map_army = [[28, 20]] },
    { at = [33, 33], owner = 1, class = 6 },
]
towns = [
    { at = [16, 8], faction = 0, owner = 0, buildings = "fort", name = "Brightmoor" },
    { at = [30, 10], faction = 1, owner = 1, buildings = "village", name = "Elmwood", garrison = [[14, 10]] },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
select = { hero = [28, 10] }
view = [0, 0, 0]
"#;

#[test]
fn an_allys_town_at_its_visit_outside_the_list() {
    // E24 M7 T4d2 (design-m7 §7.30): Red's hero on the entrance of Blue's Rampart, Blue an ally:
    // the town not in Red's list but shown (its buildings the view's: an ally's visit,
    // TWN-VEW-004), with its name, entrance and picture; Red's own town and an unknown anchor not.
    let (map, o) = game_of(ALLIED);
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    let list = played::list(&o, &sources);
    assert_eq!(
        list.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(),
        ["Brightmoor"]
    );
    assert!(played::visited(&o, [16, 8, 0], &sources).is_none());
    assert!(played::visited(&o, [3, 3, 0], &sources).is_none());
    let elmwood = played::visited(&o, [30, 10, 0], &sources).unwrap();
    assert_eq!(elmwood.name, "Elmwood");
    assert_eq!(elmwood.entrance, Some([28, 10, 0]));
    // Its facts outside the list: no place, the list's own frames, the ally's garrison above and
    // the visitor below; its upper bar another player's.
    let town = played::outside(&o, (&list, &elmwood, 0), &sources).unwrap();
    let panel = town.panel.facts();
    assert_eq!((town.place, panel.list.place, town.top), (None, None, 0));
    assert!(town.ally);
    assert_eq!(panel.list.frames.len(), 1);
    assert_eq!(town.upper[0], [14, 10]);
    assert_eq!(town.lower.as_ref().map(|l| l[0]), Some([28, 20]));
    let hover = town.hover(&[]);
    assert!(hover.ally && !hover.afar());
    // Red's own town: its upper bar Red's.
    assert!(!played::of(&o, (&list, 0, 0), &sources).unwrap().ally);
    // The hall without an offer (the engine's is the owner's): nothing offered, Build greyed.
    let hall = played::hall(&o, (elmwood.town, None), rules(), 0).unwrap();
    assert!(!hall.own);
    assert!(hall.possible.is_empty() && hall.buildable.is_empty() && hall.payable.is_empty());
    assert!(
        played::hall(&o, (list[0].town, None), rules(), 0)
            .unwrap()
            .own
    );
}

#[test]
fn an_allys_town_from_afar_shows_whole() {
    // E24 M8 (MCL-Q195, design-m8 §8.57): Red's hero below Elmwood, not on its entrance: the
    // view tells the town's buildings to the team, so its screen shows as at the visit, with no
    // visitor; the fort's rows, the guild and a dwelling's hire read from them, no book offered.
    let afar = ALLIED.replacen("at = [28, 10]", "at = [28, 12]", 1);
    let afar = afar.replacen("hero = [28, 10]", "hero = [28, 12]", 1);
    assert_ne!(afar, ALLIED);
    let (map, o) = game_of(&afar);
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    let list = played::list(&o, &sources);
    let elmwood = played::visited(&o, [30, 10, 0], &sources).unwrap();
    let town = played::outside(&o, (&list, &elmwood, 0), &sources).unwrap();
    assert!(town.ally && town.visitor.is_none() && town.lower.is_none());
    assert_eq!(town.upper[0], [14, 10]);
    let hover = town.hover(&[]);
    assert!(hover.afar());
    let shown = o.towns.iter().find(|t| t.town == elmwood.town).unwrap();
    let buildings = shown.buildings.as_ref().unwrap();
    assert!(!buildings.vortex);
    let tables = (rules(), sources.tables);
    let fort = played::fort(&o, (elmwood.town, None), tables, 0).unwrap();
    let counts: Vec<i32> = fort.rows.iter().filter_map(|row| row.count).collect();
    let told: Vec<i32> = (buildings.available.iter()).map(|&n| n.into()).collect();
    assert!(counts.iter().all(|n| told.contains(n)));
    let (_, book) = played::guild(&o, (elmwood.town, [None, None], &[]), rules(), 0).unwrap();
    assert_eq!(book, None);
}

#[test]
fn an_allys_hero_on_an_own_towns_entrance_is_its_visitor() {
    // E24 M7 T8 (R3-3): an ally's hero on Red's Castle's entrance is its visitor, as the
    // original's lower bar and the engine's `town_visitor` (any player's): its army the view's
    // (`HeroInfo::army`), its bar another player's; the spell book's buyer (the engine's: the
    // visitor, else the garrison hero) the ally's, whose details the view does not tell, so no
    // offer, though Red's garrison hero wears none.
    use h3_map_view::garrison::Bar;
    use h3_protocol::wire::game::{AllyHero, AllySeen, ArmyStack, GarrisonHero};
    let (map, mut o) = game();
    let creatures = Creatures::new(rules());
    let texts = texts();
    let sources = sources(&map, &creatures, &texts);
    let list = played::list(&o, &sources);
    let red = (o.adventure.heroes.iter())
        .find(|h| h.owner == 0)
        .unwrap()
        .clone();
    let mut ally = red.clone();
    (ally.id, ally.owner, ally.own) = (900, 1, None);
    (ally.pos.x, ally.pos.y, ally.pos.level) = (14, 8, 0);
    o.adventure.heroes.push(ally);
    let mut info = o.heroes.iter().find(|h| h.id == red.id).unwrap().clone();
    let pikemen = ArmyStack {
        slot: 1,
        creature: handle("base:pikeman"),
        count: 7,
    };
    // An ally's army by slot, in its quick view since protocol v146 (E12 T32, GAM-TEM-004).
    let quick = HeroQuickView {
        level: 2,
        stacks: vec![GarrisonStack {
            creature: pikemen.creature,
            count_word: Some(0),
            count: Some(7),
        }],
        facts: None,
        army: Some(vec![pikemen]),
    };
    (info.id, info.details, info.quick) = (900, None, Some(quick));
    o.heroes.push(info);
    o.adventure.garrison_heroes.push(GarrisonHero {
        town: 0,
        id: red.id,
        own: red.own.clone().unwrap(),
    });
    (o.heroes.iter_mut())
        .find(|h| h.id == red.id)
        .and_then(|h| h.details.as_mut())
        .unwrap()
        .worn
        .iter_mut()
        .for_each(|w| *w = None);
    o.treasury[6] = 500;
    let heroes = played::heroes(&o, &list[0], &[]);
    assert_eq!(heroes, [Some(red.id), Some(900)]);
    let town = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert!(town.visitor.is_some() && town.visitor_ally && !town.ally);
    assert_eq!(town.lower.as_ref().unwrap()[..2], [[-1, 0], [0, 7]]);
    let names: [String; 0] = [];
    let hover = town.hover(&names);
    assert!(hover.foreign(Bar::Lower) && !hover.foreign(Bar::Upper));
    assert_eq!(played::book_offer(&o, (0, heroes, &[]), rules()), None);
    let (_, book) = played::guild(&o, (0, heroes, &[]), rules(), 0).unwrap();
    assert_eq!(book, None);
    // Without the ally the garrison hero's offer.
    assert_eq!(
        played::book_offer(&o, (0, [Some(red.id), None], &[]), rules()),
        Some(Book::Offered)
    );
    // With what the town's answer tells of the ally's hero (E24 M7 T9, TWN-VEW-009): the book
    // offered to it for Red's gold (`mage_guild_open` 0x5CE560), the poor box below, none where
    // the answer tells no offer; the same bars.
    let facts = (o.heroes.iter())
        .find(|h| h.id == red.id)
        .and_then(|h| h.facts.clone())
        .unwrap();
    let hero = |seen| AllyHero {
        hero: 900,
        hero_type: 0,
        army: vec![pikemen],
        seen,
    };
    let visitor = |book| {
        hero(AllySeen::Visitor {
            stacks: vec![facts.stacks[0]],
            book,
            screen: visitor_screen(),
        })
    };
    let told = visitor(true);
    let answer = |ally: &AllyHero| TownScreen {
        ship: false,
        growth: vec![0; 14],
        share_bp: 0,
        legion: vec![0; 7],
        dwellings: vec![0; 14],
        upgrades: Vec::new(),
        merchants: None,
        allies: vec![ally.clone()],
    };
    let screens = [(0, answer(&told))];
    let borrowed = played::with_allies(&o, &[]);
    assert!(matches!(borrowed, std::borrow::Cow::Borrowed(_)));
    assert_eq!(played::heroes(&o, &list[0], &screens), heroes);
    let offer = |o: &GameObservation, screens: &[(u16, TownScreen)]| {
        (played::guild(o, (0, heroes, screens), rules(), 0).unwrap()).1
    };
    assert_eq!(offer(&o, &screens), Some(Book::Offered));
    o.treasury[6] = 499;
    assert_eq!(offer(&o, &screens), Some(Book::Poor));
    assert_eq!(offer(&o, &[(0, answer(&visitor(false)))]), None);
    // Another town's answer tells nothing of this one's.
    assert_eq!(offer(&o, &[(1, answer(&told))]), None);
    let laid = played::with_allies(&o, &screens);
    let again = played::of(&laid, (&list, 0, 0), &sources).unwrap();
    assert_eq!((&again.lower, again.visitor_ally), (&town.lower, true));
    // An ally's garrison hero in its own town, on no map of Red's: the upper bar's hero, its
    // portrait and army (none told: the town's own garrison under its crest).
    let mut theirs = o.clone();
    theirs.towns[0].owner = Some(1);
    theirs.adventure.garrison_heroes.clear();
    theirs.adventure.heroes.retain(|h| h.id != 900);
    theirs.heroes.retain(|h| h.id != 900);
    let held = hero(AllySeen::Held {
        level: 1,
        experience: 40,
        skills: Vec::new(),
        worn: Vec::new(),
        backpack: Vec::new(),
        mana: 10,
        facts: facts.clone(),
        formation: h3_protocol::wire::game::Formation::Tight,
        tactics: true,
        quests: Vec::new(),
    });
    let screens = [(0, answer(&held))];
    assert_eq!(played::heroes(&theirs, &list[0], &[]), [None, None]);
    assert_eq!(
        played::heroes(&theirs, &list[0], &screens),
        [Some(900), None]
    );
    let laid = played::with_allies(&theirs, &screens);
    let upper = played::of(&laid, (&list, 0, 0), &sources).unwrap();
    assert!(upper.garrison_hero.is_some() && upper.ally);
    assert_eq!(upper.upper[..2], [[-1, 0], [0, 7]]);
    // The ally's hero without an army told: an empty lower bar; Red's own visitor's its own.
    o.heroes.last_mut().unwrap().quick = None;
    let town = played::of(&o, (&list, 0, 0), &sources).unwrap();
    assert_eq!(town.lower, Some(vec![[-1, 0]; 7]));
}

#[test]
fn the_forts_and_the_guilds_facts_from_the_view() {
    // E24 M7 T5d1 (design-m7 §7.35): the fort's rows from the view's counts and the engine's
    // growths of the buildings shown, the Portal's row; the guild's slots the engine's, its spells
    // and the Aurora the view's; the book's offer to the visitor, else the garrison hero.
    let (_, mut o) = game();
    let fort = played::fort(&o, (0, None), (rules(), battle()), 3).unwrap();
    assert_eq!((fort.faction, fort.viewer), (0, 3));
    assert_eq!(fort.standing, [5, 7, 10, 30, 31]);
    assert!(fort.frames.is_empty());
    assert_eq!(fort.rows.len(), 7);
    let available = o.towns[0].buildings.as_ref().unwrap().available.clone();
    assert_eq!(fort.rows[0].building, 30);
    assert_eq!(fort.rows[0].count, Some(i32::from(available[0])));
    assert!(fort.rows[0].growth.is_some_and(|g| g > 0));
    assert_eq!((fort.rows[2].building, fort.rows[2].count), (32, None));
    // The Dungeon's Portal standing with Troglodytes: an eighth row.
    let dungeon = &mut o.towns[1];
    let faction = dungeon.faction;
    let shown = dungeon.buildings.as_mut().unwrap();
    shown.built.0 |= bit(faction, 22);
    shown.portal = Some(h3_protocol::wire::game::Summoned {
        creature: handle("base:troglodyte"),
        count: 3,
    });
    let id = o.towns[1].town;
    let portal = played::fort(&o, (id, None), (rules(), battle()), 0).unwrap();
    assert_eq!(portal.rows.len(), 8);
    let last = &portal.rows[7];
    assert!(last.portal && last.building == 22 && last.count == Some(3));
    // What the fort refuses: a town not in the view, tables without its creatures.
    assert_eq!(
        played::fort(&o, (9, None), (rules(), battle()), 0).unwrap_err(),
        "town 9: not in the view"
    );
    let mut bare = battle().clone();
    bare.creatures.clear();
    assert_eq!(
        played::fort(&o, (0, None), (rules(), &bare), 0).unwrap_err(),
        "town 0: the rules or the tables lack its creatures"
    );

    // The guild: a Castle's four levels, the view's spells and Aurora; no hero, no offer.
    let shown = o.towns[0].buildings.as_mut().unwrap();
    shown.guild[0] = vec![15, 61];
    shown.aurora = true;
    let (guild, book) = played::guild(&o, (0, [None, None], &[]), rules(), 2).unwrap();
    assert_eq!((guild.faction, guild.viewer), (0, 2));
    assert_eq!(guild.slots, [5, 4, 3, 2, 0]);
    // By the original's numbers (Blind's 62: E24 M6 T9).
    assert_eq!(guild.spells[0], [15, 62]);
    assert!(guild.aurora && book.is_none());
    assert_eq!(
        played::guild(&o, (9, [None, None], &[]), rules(), 0).unwrap_err(),
        "town 9: not in the view"
    );
    // A hero of Red's without a book: offered while the treasury pays the rules' 500 gold, the
    // poor box below; the visitor before the garrison hero.
    let red = o.heroes.iter().find(|h| h.details.is_some()).unwrap().id;
    // A hero whose details the viewer does not see (another player's).
    let mut other = o.heroes.iter().find(|h| h.id == red).unwrap().clone();
    other.id = 900;
    other.details = None;
    let blue = other.id;
    o.heroes.push(other);
    let details = |o: &mut GameObservation| {
        o.heroes
            .iter_mut()
            .find(|h| h.id == red)
            .and_then(|h| h.details.as_mut())
            .unwrap()
            .worn
            .iter_mut()
            .for_each(|w| *w = None);
    };
    details(&mut o);
    o.treasury[6] = 500;
    let offer = |o: &GameObservation, heroes| played::book_offer(o, (0, heroes, &[]), rules());
    assert_eq!(offer(&o, [None, Some(red)]), Some(Book::Offered));
    assert_eq!(offer(&o, [Some(red), None]), Some(Book::Offered));
    assert_eq!(offer(&o, [Some(red), Some(blue)]), None);
    assert_eq!(offer(&o, [None, Some(999)]), None);
    let (_, book) = played::guild(&o, (0, [None, Some(red)], &[]), rules(), 0).unwrap();
    assert_eq!(book, Some(Book::Offered));
    o.treasury[6] = 499;
    assert_eq!(offer(&o, [None, Some(red)]), Some(Book::Poor));
    // A combination worn (its parts give no book), then the book: no offer.
    let artifact = |key: &str| rules().core().artifact_by_key(key).unwrap().raw();
    let worn = |o: &mut GameObservation, key: &str| {
        let details = (o.heroes.iter_mut())
            .find(|h| h.id == red)
            .and_then(|h| h.details.as_mut())
            .unwrap();
        details.worn[0] = Some(h3_protocol::wire::game::Artifact {
            artifact: artifact(key),
            spell: None,
        });
    };
    worn(&mut o, "sod:angelic_alliance");
    assert_eq!(offer(&o, [None, Some(red)]), Some(Book::Poor));
    worn(&mut o, "base:spell_book");
    assert_eq!(offer(&o, [None, Some(red)]), None);
    // An ally's town (E24 M7 T4d2): no offer there (the engine sells an ally's visitor nothing).
    details(&mut o);
    o.treasury[6] = 500;
    o.towns[0].owner = Some(1);
    let (_, book) = played::guild(&o, (0, [None, Some(red)], &[]), rules(), 0).unwrap();
    assert_eq!(book, None);
}

#[test]
fn the_blacksmiths_and_the_transformers_facts_from_the_view() {
    // E24 M7 T6a4 (design-m7 §7.40): the Blacksmith's machine by the rules, Buy enabled for the
    // viewer's visitor without the machine while the treasury pays its price.
    let (_, mut o) = game();
    let red = o.heroes.iter().find(|h| h.details.is_some()).unwrap().id;
    let ballista = rules()
        .core()
        .artifact_by_key("base:ballista")
        .unwrap()
        .raw();
    let clear = |o: &mut GameObservation| {
        let details = (o.heroes.iter_mut())
            .find(|h| h.id == red)
            .and_then(|h| h.details.as_mut())
            .unwrap();
        details.worn.iter_mut().for_each(|w| *w = None);
        details.backpack.clear();
    };
    clear(&mut o);
    o.treasury[6] = 2500;
    let smith = |o: &GameObservation, visitor| {
        played::smith(o, (0, visitor, 16), (rules(), battle()), 3).unwrap()
    };
    let facts = smith(&o, Some(red));
    assert_eq!((facts.viewer, facts.building, facts.frames), (3, 16, 1));
    assert_eq!(
        (facts.machine.artifact, facts.machine.price),
        (u32::from(ballista), 2500)
    );
    assert!(facts.buy);
    // Too little gold; no visitor; a visitor whose details are not the viewer's.
    o.treasury[6] = 2499;
    assert!(!smith(&o, Some(red)).buy);
    o.treasury[6] = 2500;
    assert!(!smith(&o, None).buy);
    assert!(!smith(&o, Some(999)).buy);
    // The machine worn, then in the backpack.
    let item = h3_protocol::wire::game::Artifact {
        artifact: ballista,
        spell: None,
    };
    let at = o.heroes.iter().position(|h| h.id == red).unwrap();
    o.heroes[at].details.as_mut().unwrap().worn[0] = Some(item);
    assert!(!smith(&o, Some(red)).buy);
    clear(&mut o);
    o.heroes[at].details.as_mut().unwrap().backpack.push(item);
    assert!(!smith(&o, Some(red)).buy);
    // What the Blacksmith refuses: a town not in the view, a building that sells no machine.
    assert_eq!(
        played::smith(&o, (9, None, 16), (rules(), battle()), 0).unwrap_err(),
        "town 9: not in the view"
    );
    assert_eq!(
        played::smith(&o, (0, None, 5), (rules(), battle()), 0).unwrap_err(),
        "town 0: the building 5 sells no war machine"
    );

    // The Transformer's targets: the Skeleton, the dragons' the Bone Dragon, by the tables.
    let facts = played::transformer((rules(), battle()), 2).unwrap();
    assert_eq!(facts.viewer, 2);
    assert_eq!((facts.sale.into, facts.sale.dragons_into), (56, 68));
    assert!(facts.sale.dragons.contains(&26));
    let mut bare = battle().clone();
    bare.creatures.clear();
    assert_eq!(
        played::transformer((rules(), &bare), 0).unwrap_err(),
        "a Transformer's creature not in the tables"
    );
}

#[test]
fn a_hire_of_the_towns_buildings_from_the_view_on_another_players_turn() {
    // E24 M8 T5b2c3b (design-m8 §8.27): the engine's source and stock of the town as the view
    // shows it (its counts and Portal), each creature's price of one, the garrison its target.
    use h3_protocol::wire::game::{Amount, HireSeen, HireTarget, Summoned};
    let (_, mut o) = game();
    let available = o.towns[0].buildings.as_ref().unwrap().available.clone();
    let gold = |amount| {
        vec![Amount {
            resource: 6,
            amount,
        }]
    };
    // The Castle's Guardhouse (30): its Pikemen, the view's count.
    let hire = played::hire(&o, (0, &[30]), rules()).unwrap();
    assert_eq!(hire.target, HireTarget::Garrison { town: 0 });
    assert_eq!(hire.source, HireSeen::Town { town: 0, index: 0 });
    assert_eq!(hire.creatures.len(), 1);
    let pikemen = &hire.creatures[0];
    assert_eq!(pikemen.creature, handle("base:pikeman"));
    assert_eq!(pikemen.count, u32::from(available[0]));
    assert_eq!(pikemen.cost, gold(60));
    // An unknown id and a building not standing passed over: the next that sells.
    let next = played::hire(&o, (0, &[99, 32, 30]), rules()).unwrap();
    assert_eq!(next, hire);
    // The upgraded Guardhouse (37) built: its Halberdiers, then the Pikemen, from its one count.
    let castle = &mut o.towns[0];
    let faction = castle.faction;
    let shown = castle.buildings.as_mut().unwrap();
    shown.built.0 |= bit(faction, 37);
    shown.available[7] = 5;
    let upgraded = played::hire(&o, (0, &[37]), rules()).unwrap();
    assert_eq!(upgraded.source, HireSeen::Town { town: 0, index: 7 });
    let sold: Vec<(u16, u32)> = (upgraded.creatures.iter())
        .map(|c| (c.creature, c.count))
        .collect();
    assert_eq!(
        sold,
        [(handle("base:halberdier"), 5), (handle("base:pikeman"), 5)]
    );
    // The Dungeon's Portal of Summoning (22) with Troglodytes.
    let dungeon = &mut o.towns[1];
    let (faction, id) = (dungeon.faction, dungeon.town);
    let shown = dungeon.buildings.as_mut().unwrap();
    shown.built.0 |= bit(faction, 22);
    shown.portal = Some(Summoned {
        creature: handle("base:troglodyte"),
        count: 3,
    });
    let portal = played::hire(&o, (id, &[22]), rules()).unwrap();
    assert_eq!(portal.source, HireSeen::Portal { town: id });
    assert_eq!(portal.creatures.len(), 1);
    let troglodytes = &portal.creatures[0];
    assert_eq!(
        (troglodytes.creature, troglodytes.count),
        (handle("base:troglodyte"), 3)
    );
    // What it refuses: a town not in the view, no building that sells.
    assert_eq!(
        played::hire(&o, (9, &[30]), rules()).unwrap_err(),
        "town 9: not in the view"
    );
    assert_eq!(
        played::hire(&o, (0, &[32]), rules()).unwrap_err(),
        "town 0: none of the buildings [32] sells"
    );
}

#[test]
fn the_transformer_s_facts_name_each_creature_s_death_sound() {
    // E24 M7 T8b (`transformer_convert` 0x566CE9: `%skill.82M` of the creature's record): the
    // battle's tables' death sounds by the creatures' original numbers, as the archives name them.
    let facts = played::transformer((rules(), battle()), 0).unwrap();
    assert_eq!(
        facts.deaths.get(&0).map(String::as_str),
        Some("pikekill.wav")
    );
    assert_eq!(
        facts.deaths.get(&56).map(String::as_str),
        Some("skelkill.wav")
    );
    assert_eq!(facts.deaths, played::deaths(battle()));
}

/// An ally's hero's stacks on a town's bars (E24 M7 T9, TWN-VEW-009): a visitor's dialog shows the
/// answer's numbers as they are, the town's morale and luck in them; a garrison hero's its facts'
/// with the town's added and the Alliance's flag the answer tells (its owner's other heroes' worn
/// artifacts not told).
#[test]
fn an_ally_s_hero_s_stacks_show_the_answer_s_numbers() {
    use h3_protocol::wire::game::{AllyHero, AllySeen, Formation, StackFacts};
    let (_, view) = game();
    let identity = MapIdentity {
        content_hash: WireU64(0),
        import_version: MAP_IMPORT_VERSION,
    };
    let manifest = manifest(rules(), identity);
    let catalogue = texts();
    let sources = creature::Sources {
        manifest: &manifest,
        rules: rules(),
        tables: battle(),
        catalogue: &catalogue,
    };
    let castle = (view.towns.iter().find(|t| t.faction == 0)).unwrap().town;
    let own = (view.adventure.heroes.iter())
        .find(|h| (h.pos.x, h.pos.y) == (8, 10))
        .unwrap();
    let info = view.heroes.iter().find(|h| h.id == own.id).unwrap();
    let (facts, army) = (info.facts.clone().unwrap(), &own.own.as_ref().unwrap().army);
    let hero = |id, seen| AllyHero {
        hero: id,
        hero_type: info.hero_type,
        army: army.clone(),
        seen,
    };
    let stats = |view: &GameObservation, hero| {
        let at = At {
            whose: Whose::InTown(hero, castle),
            slot: army[0].slot,
        };
        creature::of(&sources, view, at, false, (false, None), Bugs::Original).unwrap()
    };
    // The visitor, on the map as the view shows another player's.
    let mut visited = view.clone();
    let mut on = own.clone();
    (on.id, on.owner, on.own) = (900, 1, None);
    visited.adventure.heroes.push(on);
    let told = StackFacts {
        morale: 3,
        luck: -2,
        ..facts.stacks[0]
    };
    let visitor = AllySeen::Visitor {
        stacks: vec![told],
        book: false,
        screen: visitor_screen(),
    };
    played::lay_in(&mut visited, castle, &hero(900, visitor));
    let shown = stats(&visited, 900);
    assert_eq!((shown.morale, shown.luck), (3, -2));
    // The garrison hero of an ally's town: as the viewer's own there, and with the Alliance, which
    // joins its Pikemen's faction and its Centaurs'.
    let details = info.details.clone().unwrap();
    let centaur = (manifest.keys.creatures.iter())
        .position(|key| {
            battle()
                .creatures
                .get(key)
                .is_some_and(|c| c.original == 14)
        })
        .unwrap();
    let mut mixed = army.clone();
    mixed[1].creature = u16::try_from(centaur).unwrap();
    let laid = |owner, alliance| {
        let mut view = view.clone();
        let town = view.towns.iter_mut().find(|t| t.town == castle).unwrap();
        town.owner = Some(owner);
        town.garrison.army = Some(mixed.clone());
        let seen = AllySeen::Held {
            level: details.level,
            experience: details.experience,
            skills: details.skills.clone(),
            worn: details.worn.clone(),
            backpack: Vec::new(),
            mana: 0,
            facts: h3_protocol::wire::game::HeroFacts {
                alliance,
                ..facts.clone()
            },
            formation: Formation::Loose,
            tactics: false,
            quests: Vec::new(),
        };
        let told = AllyHero {
            army: mixed.clone(),
            ..hero(901, seen)
        };
        played::lay_in(&mut view, castle, &told);
        view
    };
    let held = |alliance| stats(&laid(1, alliance), 901);
    let mine = stats(&view, own.id);
    let plain = held(false);
    assert_eq!((plain.morale, plain.luck), (mine.morale, mine.luck));
    let joined = held(true);
    let alignments = (plain.account.alignments, joined.account.alignments);
    assert_eq!(alignments, (2, 1));
    // A garrison's own stacks: the flag of the viewer's garrison hero joins them, an ally's none.
    let garrison = |owner, alliance| {
        let at = At {
            whose: Whose::Garrison(castle),
            slot: mixed[0].slot,
        };
        let view = laid(owner, alliance);
        let shown = creature::of(&sources, &view, at, false, (false, None), Bugs::Original);
        shown.unwrap().account.alignments
    };
    let viewer = view.adventure.viewer;
    let shown = [(viewer, false), (viewer, true), (1, true)].map(|(o, a)| garrison(o, a));
    assert_eq!(shown, [2, 1, 2]);
}
