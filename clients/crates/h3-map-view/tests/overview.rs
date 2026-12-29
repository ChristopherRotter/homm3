//! `h3_map_view::overview` (E24 L10, `docs/epics/E24-design-last.md` §9.101 to §9.104): the Kingdom
//! Overview's facts from the engine's view of a game on a situation's map (the repository's packs,
//! the committed tables, an invented pack of texts; no installation), its items, and what each
//! input makes of them, the view altered where a game's start has none of a case. Integration tests
//! alone (the coverage gate counts the library's two builds apart).

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::{self, ObjectTemplate};
use h3_map::{Limits, MAP_IMPORT_VERSION};
use h3_map_view::art::MapArt;
use h3_map_view::creature::{self, At, Whose};
use h3_map_view::engine::{self, Creatures};
use h3_map_view::hero;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::live::Date;
use h3_map_view::overview::{
    self, After, Answer, CREATURE_AT, Child, Dwelling, Flag, Kingdom, Kit, Memory, Open, Opening,
    Page, ROWS, Shows, Sources, Stack, Tab, id,
};
use h3_map_view::panels;
use h3_map_view::situation::Situation;
use h3_map_view::tables::{self, ViewArt};
use h3_map_view::town::panel::TownLayout;
use h3_map_view::town::{Table, played};
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    AllyHero, AllySeen, Amount, ArmyCommand, ArmyRef, ArmyStack, GameCommand, GameManifest,
    GameObservation, GarrisonHero, HeroLook, Manage, MapIdentity, Object, OwnLook, Pos, Summoned,
    TownArmy, TownCommand, TownScreen, UpgradeOffer,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Dialog, Draw, Item, Shown};
use h3_view::tables::Tables;

/// The game's templates: three factions' towns, a sawmill.
const LINES: [&str; 4] = [
    "AVCcasx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    "AVCramx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 1 1 0",
    "AVCdunx0.def 000001110000011110001111111111111111111111111111 001000000000000000000000000000000000000000000000 011111111 011111111 98 5 1 0",
    "AVTrndm0.def 011111111111111111111111111111111111111111111111 100000000000000000000000000000000000000000000000 111111111 000000001 76 0 5 0",
];

/// Red's five towns (a Castle with a garrison of seven, dwellings and a visitor on its entrance; a
/// Dungeon; a Rampart; two villages) and six heroes (the first of every worn position and a backpack
/// of twelve, a book), Blue's hero.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [3, 12], class = 10, experience = 440, map_army = [[72, 10], [70, 20], [0, 1], [14, 2], [28, 3], [42, 4], [56, 5]], map_secondary = [[19, 3], [7, 1]], spells = [15], worn = [[0, 19], [3, 7], [9, 49], [18, 74]], backpack = [7, 13, 19, 25, 31, 37, 43, 49, 55, 61, 67, 73] },
    { at = [6, 12], class = 2, type = 148, map_army = [[2, 3], [0, 9]] },
    { at = [4, 6], class = 1, map_army = [[2, 5]], backpack = [7] },
    { at = [9, 12], class = 3, map_army = [[14, 20]] },
    { at = [12, 12], class = 5, map_army = [[28, 6]] },
    { at = [15, 12], class = 11, map_army = [[70, 9]] },
    { at = [33, 33], owner = 1, class = 9, map_army = [[86, 4]] },
]
towns = [
    { at = [6, 6], faction = 0, owner = 0, buildings = "castle", name = "Ashford", bits = [22, 25, 26], garrison = [[0, 50], [2, 6], [4, 1], [6, 1], [8, 1], [10, 1], [12, 1]] },
    { at = [13, 6], faction = 5, owner = 0, buildings = "capitol", name = "Brimwick", bits = [22] },
    { at = [20, 6], faction = 1, owner = 0, buildings = "village", name = "Cobhollow" },
    { at = [27, 6], faction = 1, owner = 0, buildings = "village", name = "Dunmere" },
    { at = [34, 6], faction = 0, owner = 0, buildings = "fort", name = "Eastmarch" },
]
select = { town = [6, 6] }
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

fn layout() -> &'static AdventureLayout {
    static LAYOUT: OnceLock<AdventureLayout> = OnceLock::new();
    LAYOUT.get_or_init(|| {
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
    })
}

fn town_layout() -> &'static TownLayout {
    static LAYOUT: OnceLock<TownLayout> = OnceLock::new();
    LAYOUT
        .get_or_init(|| TownLayout::parse(include_str!("../../../map/layouts/town.toml")).unwrap())
}

/// The town screen's tables of the repository.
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

/// An invented pack: the window's own keys each naming itself and its context, the families' few
/// entries a test reads. A key it lacks shows itself.
fn texts() -> &'static Catalogue {
    static TEXTS: OnceLock<Catalogue> = OnceLock::new();
    TEXTS.get_or_init(|| {
        let mut creatures = String::new();
        for n in 0..150 {
            let comma = if n == 0 { "" } else { ", " };
            creatures += &format!(r#"{comma}"{n}_one": "one {n}", "{n}_other": "many {n}""#);
        }
        let json = format!(
            r#"{{ "creature": {{ {creatures} }},
            "hero": {{ "148": "Gelu" }}, "hero-class": {{ "1": "Cleric" }},
            "artifact": {{ "19": "Helm", "7": "Axe" }},
            "artifact-text": {{ "7": "an axe" }},
            "mine": {{ "3": "sulfur mine", "7": "abandoned" }}, "object": {{ "33": "garrison" }},
            "map": {{
                "hero": {{ "number": "{{{{number}}}}", "mana": "{{{{mana}}}}/{{{{most}}}}",
                    "hint": {{ "portrait": "{{{{hero}}}} the {{{{class}}}}", "luck_neutral": "luck",
                        "artifact": "artifact {{{{artifact}}}}",
                        "skill": "skill {{{{level}}}} {{{{skill}}}}" }},
                    "box": {{ "primary_attack": "attack's" }} }},
                "meeting": {{ "hint": {{ "army": "view {{{{creature}}}}" }} }},
                "status": {{ "thousands": "{{{{thousands}}}}k" }},
                "resources": {{ "hint": {{ }} }},
                "town": {{ "income": "{{{{income}}}}", "growth": "+{{{{growth}}}}", "portal": "?",
                    "growth-hint": "{{{{creature}}}} grow", "daily-income": "daily",
                    "resource-hint": "bar", "resource-help": "bar's help",
                    "special": {{ }} }},
                "overview": {{ "count": "{{{{count}}}}", "artifacts": "Artifacts:",
                    "growth": "Growth", "available": "Available",
                    "elementals": "Elementals", "golems": "Golems", "shipyard": "Shipyard",
                    "label": {{ }}, "tab": {{ }}, "help": {{ }}, "hint": {{ }},
                    "label_heroes": "Heroes", "label_skills": "Skills", "label_town": "Town",
                    "label_garrison": "Garrison", "label_visitor": "Visiting",
                    "tab_equipped": "Equipped", "tab_misc": "Misc", "tab_backpack": "Backpack",
                    "help_heroes": "heroes' help", "help_towns": "towns' help",
                    "help_equipped": "equipped's", "help_misc": "misc's",
                    "help_backpack": "backpack's",
                    "hint_heroes": "heroes'", "hint_towns": "towns'", "hint_equipped": "worn",
                    "hint_misc": "misc", "hint_backpack": "pack" }} }} }}"#
        );
        Catalogue {
            packs: vec![Pack::from_json("en", &json).unwrap()],
        }
    })
}

/// A game on the map: its art, its manifest and Red's first observation.
struct Game {
    map: MapArt,
    manifest: GameManifest,
    view: GameObservation,
    bugs: Bugs,
}

fn game() -> Game {
    static GAME: OnceLock<(MapArt, GameManifest, GameObservation)> = OnceLock::new();
    let (map, manifest, view) = GAME.get_or_init(|| {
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
        let identity = MapIdentity {
            content_hash: WireU64(engine::content_hash(&bytes)),
            import_version: MAP_IMPORT_VERSION,
        };
        (
            MapArt::from_raw(&raw).unwrap(),
            manifest(rules, identity),
            observe(&state, rules, Viewer::Player(PlayerId::new(0))),
        )
    });
    Game {
        map: map.clone(),
        manifest: manifest.clone(),
        view: view.clone(),
        bugs: Bugs::Fixed,
    }
}

const DATE: Date = Date {
    month: 1,
    week: 1,
    day: 1,
};

impl Game {
    fn creatures_sources(&self) -> creature::Sources<'_> {
        creature::Sources {
            manifest: &self.manifest,
            rules: rules(),
            tables: battle(),
            catalogue: texts(),
        }
    }

    /// The kingdom of its view with the engine's answers `screens`.
    fn kingdom_with(&self, screens: &[(u16, TownScreen)], income: Option<&[Amount]>) -> Kingdom {
        let creatures = Creatures::new(rules());
        let sources = Sources {
            game: self.creatures_sources(),
            towns: played::Sources {
                rules: rules(),
                art: art(),
                map: &self.map,
                tables: battle(),
                creatures: &creatures,
                texts: texts(),
                picks: None,
                town: town_table(),
                screens,
            },
            hero: &layout().hero,
            bugs: self.bugs,
        };
        overview::of(&sources, &self.view, income, ([1, 2, 3, 4, 5, 6, 7], DATE))
    }

    fn kingdom(&self) -> Kingdom {
        self.kingdom_with(&[], None)
    }

    /// Red's hero on the tile.
    fn at(&self, x: u16, y: u16) -> u16 {
        (self.view.adventure.heroes.iter())
            .find(|h| (h.pos.x, h.pos.y) == (x, y))
            .unwrap()
            .id
    }

    /// Red's town of the name.
    fn town(&self, name: &str) -> u16 {
        self.view
            .towns
            .iter()
            .find(|t| t.name == name)
            .unwrap()
            .town
    }

    /// The hero on the tile gone into the garrison of the town `town`.
    fn garrison(&mut self, (x, y): (u16, u16), town: u16) {
        let id = self.at(x, y);
        let heroes = &mut self.view.adventure.heroes;
        let hero = heroes.remove(heroes.iter().position(|h| h.id == id).unwrap());
        self.view.adventure.garrison_heroes.push(GarrisonHero {
            town,
            id,
            own: hero.own.unwrap(),
        });
    }

    /// An object of the type `key` flagged by `owner` at the anchor.
    fn flag(&mut self, key: &str, (x, y): (u16, u16), owner: Option<u8>) {
        let object_type = rules().adventure().object_type_by_key(key);
        let object_type = object_type.map_or(u16::MAX, h3_adventure::ObjectTypeId::raw);
        self.view.adventure.objects.push(Object {
            object_type,
            anchor: Pos { x, y, level: 0 },
            blocked: WireU64(0),
            visitable: WireU64(0),
            drawn: WireU64(0),
            monster: None,
            owner,
            production: None,
            guards: None,
            visited: false,
            boat_tile: None,
            artifact: None,
            town: None,
        });
    }
}

/// The key of the first object type whose kind `wanted` takes.
fn key_of(wanted: impl Fn(&h3_adventure::ObjectKind) -> bool) -> String {
    let types = rules().adventure().object_types();
    let found = types.iter().find(|t| wanted(&t.kind)).unwrap();
    found.key.as_str().to_owned()
}

fn handle(key: &str) -> u16 {
    rules().core().creature_by_key(key).unwrap().raw()
}

/// The place of `faction`'s building of the original id `original` among its buildings.
fn bit(faction: u16, original: u8) -> u64 {
    let record = rules()
        .towns()
        .town(h3_content::FactionId::from_raw(faction))
        .unwrap();
    let at = (record.buildings.iter()).position(|b| b.original_id == Some(original));
    1 << at.unwrap()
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

/// A town screen's answer that tells nothing.
fn answer() -> TownScreen {
    TownScreen {
        ship: false,
        growth: vec![0; 14],
        share_bp: 0,
        legion: vec![0; 7],
        dwellings: vec![0; 14],
        upgrades: Vec::new(),
        merchants: None,
        allies: Vec::new(),
    }
}

#[test]
fn the_heroes_of_a_kingdom_are_those_on_the_map_with_their_whole_backpacks() {
    let mut game = game();
    let town = game.town("Ashford");
    let kingdom = game.kingdom();
    assert_eq!(kingdom.player, 0);
    assert_eq!(kingdom.heroes.len(), 6);
    assert_eq!(
        (kingdom.resources, kingdom.date),
        ([1, 2, 3, 4, 5, 6, 7], DATE)
    );
    assert_eq!(kingdom.income, None);
    // The list's order, the hero screen's facts, the whole backpack.
    let listed: Vec<u16> = (0..6)
        .map(|k| hero::listed(&game.view, k).unwrap())
        .collect();
    let shown: Vec<u16> = kingdom.heroes.iter().map(|h| h.screen.hero).collect();
    assert_eq!(shown, listed);
    let first = game.at(3, 12);
    let row = kingdom
        .heroes
        .iter()
        .find(|h| h.screen.hero == first)
        .unwrap();
    let carried: Vec<u32> = row.backpack.iter().map(|&(a, _)| a).collect();
    assert_eq!(carried, [7, 13, 19, 25, 31, 37, 43, 49, 55, 61, 67, 73]);
    assert_eq!(row.screen.artifacts[17], Some(0));
    // One gone into a garrison is in none.
    game.garrison((15, 12), town);
    assert_eq!(game.kingdom().heroes.len(), 5);
    // The day's gold of the engine's answer, 0 without gold in it.
    let amount = |resource, amount| Amount { resource, amount };
    let income = |list: &[Amount]| game.kingdom_with(&[], Some(list)).income;
    assert_eq!(income(&[amount(0, 2), amount(6, 5500)]), Some(5500));
    assert_eq!(income(&[]), Some(0));
}

#[test]
fn a_town_shows_its_heroes_its_armies_and_its_dwellings() {
    let mut game = game();
    let ashford = game.town("Ashford");
    let kingdom = game.kingdom();
    let names: Vec<&str> = kingdom.towns.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(
        names,
        ["Ashford", "Brimwick", "Cobhollow", "Dunmere", "Eastmarch"]
    );
    let levels: Vec<(u32, u32)> = kingdom.towns.iter().map(|t| (t.hall, t.fort)).collect();
    assert_eq!(levels, [(0, 2), (3, 2), (0, 3), (0, 3), (0, 0)]);
    assert_eq!(kingdom.towns[1].income, 4000);
    let town = &kingdom.towns[0];
    assert_eq!((town.town, town.faction), (ashford, 0));
    // The visitor on its entrance, its name and class by the families' (the class the pack's, its
    // name none), its army.
    let visitor = town.heroes[1].as_ref().unwrap();
    assert_eq!(visitor.hero, game.at(4, 6));
    assert!(visitor.own && town.heroes[0].is_none());
    assert_eq!(
        (visitor.name.as_str(), visitor.class.as_str()),
        ("", "Cleric")
    );
    let of = |army: &[Option<Stack>]| -> Vec<(u16, u32)> {
        army.iter()
            .flatten()
            .map(|s| (s.creature, s.count))
            .collect()
    };
    assert_eq!(of(&town.armies[1]), [(2, 5)]);
    assert_eq!(of(&town.armies[0])[..2], [(0, 50), (2, 6)]);
    assert_eq!(town.armies[0][1].as_ref().unwrap().name, "many 2");
    // Its dwellings ever built: the Pikemen's, and the Marksmen's in the Archers' place.
    let sold: Vec<(u8, u16, &str)> = (town.dwellings.iter())
        .map(|d| (d.building, d.sold.creature, d.sold.name.as_str()))
        .collect();
    assert_eq!(sold, [(30, 0, "one 0"), (38, 3, "one 3")]);
    assert!(town.portal.is_none());
    assert!(kingdom.towns[3].dwellings.iter().all(|d| d.building == 30));

    // A garrison's hero: its army the garrison's, its look the view's.
    game.garrison((6, 12), ashford);
    let gelu = game.view.adventure.garrison_heroes[0].id;
    let town = game.kingdom().towns.remove(0);
    let held = town.heroes[0].clone().unwrap();
    assert_eq!((held.hero, held.name.as_str()), (gelu, "Gelu"));
    assert!(held.own);
    assert_eq!(of(&town.armies[0]), [(2, 3), (0, 9)]);
    game.view.hero_looks.heroes.push(OwnLook {
        hero: gelu,
        look: HeroLook {
            name: Some("Quillon".to_owned()),
            portrait: Some(3),
        },
    });
    let named = game.kingdom().towns.remove(0).heroes[0].clone().unwrap();
    assert_eq!(named.name, "Quillon");
    assert_eq!(named.portrait, art().status.portraits[3]);

    // The Dungeon's Portal of Summoning with a creature: a dwelling of its own.
    let brimwick = game.town("Brimwick");
    let dungeon = game.view.towns.iter_mut().find(|t| t.town == brimwick);
    let shown = dungeon.unwrap().buildings.as_mut().unwrap();
    shown.built.0 |= bit(5, 22);
    shown.portal = Some(Summoned {
        creature: handle("base:pikeman"),
        count: 14,
    });
    let portal = game.kingdom().towns[1].portal.clone().unwrap();
    assert_eq!((portal.building, portal.growth), (22, 0));
    assert_eq!((portal.sold.creature, portal.sold.count), (0, 14));
}

#[test]
fn what_the_view_does_not_tell_shows_nothing() {
    let mut game = game();
    let ashford = game.town("Ashford");
    // A visitor the view's heroes lack, one of no type, one of no portrait: none shown.
    let visitor = game.at(4, 6);
    let alter = |game: &Game, change: &dyn Fn(&mut GameObservation)| {
        let mut other = Game {
            map: game.map.clone(),
            manifest: game.manifest.clone(),
            view: game.view.clone(),
            bugs: game.bugs,
        };
        change(&mut other.view);
        other.kingdom()
    };
    let gone = alter(&game, &|view| view.heroes.retain(|h| h.id != visitor));
    assert_eq!(
        (gone.towns[0].heroes[1].clone(), gone.heroes.len()),
        (None, 5)
    );
    let typeless = alter(&game, &|view| {
        let info = view.heroes.iter_mut().find(|h| h.id == visitor);
        info.unwrap().hero_type = u16::MAX;
    });
    assert_eq!(typeless.towns[0].heroes[1], None);
    let faceless = alter(&game, &|view| {
        view.hero_looks.heroes.push(OwnLook {
            hero: visitor,
            look: HeroLook {
                name: None,
                portrait: Some(u8::MAX),
            },
        });
    });
    assert_eq!(faceless.towns[0].heroes[1], None);
    // A town without its owner's facts or its buildings: no row.
    let of_ashford = |view: &mut GameObservation| -> usize {
        view.towns.iter().position(|t| t.town == ashford).unwrap()
    };
    let factless = alter(&game, &|view| {
        let at = of_ashford(view);
        view.towns[at].owner_facts = None;
    });
    assert_eq!(factless.towns.len(), 4);
    let unbuilt = alter(&game, &|view| {
        let at = of_ashford(view);
        view.towns[at].buildings = None;
    });
    assert_eq!(unbuilt.towns.len(), 4);
    // A creature the manifest or the tables lack: no stack.
    let of_type = |creature: u16| {
        alter(&game, &|view| {
            let at = of_ashford(view);
            let stack = ArmyStack {
                slot: 0,
                creature,
                count: 1,
            };
            view.towns[at].garrison.army = Some(vec![stack]);
        })
        .towns[0]
            .armies[0][0]
            .clone()
    };
    assert_eq!(of_type(u16::MAX), None);
    assert_eq!(of_type(handle("base:pikeman")).unwrap().creature, 0);
    let bogus = u16::try_from(game.manifest.keys.creatures.len()).unwrap();
    game.manifest.keys.creatures.push("base:nobody".to_owned());
    let at = of_ashford(&mut game.view);
    game.view.towns[at].garrison.army = Some(vec![ArmyStack {
        slot: 0,
        creature: bogus,
        count: 1,
    }]);
    assert_eq!(game.kingdom().towns[0].armies[0][0], None);
}

#[test]
fn an_ally_s_hero_on_an_own_town_s_entrance_shows_as_its_visitor() {
    let mut game = game();
    let ashford = game.town("Ashford");
    let blue = (game.view.heroes.iter())
        .find(|h| h.facts.is_none())
        .map(|h| (h.id, h.hero_type));
    // Blue's hero, hidden or not, put on the entrance as an ally's the town's answer tells of.
    let visitor = game.at(4, 6);
    let heroes = &mut game.view.adventure.heroes;
    let place = heroes.iter().position(|h| h.id == visitor).unwrap();
    let mut ally = heroes[place].clone();
    let (hero, hero_type) = blue.unwrap_or((900, 72));
    (ally.id, ally.owner, ally.own) = (hero, 1, None);
    heroes[place].pos.y = 20;
    heroes.push(ally);
    if game.view.heroes.iter().all(|h| h.id != hero) {
        let mut info = (game.view.heroes.iter().find(|h| h.id == visitor))
            .unwrap()
            .clone();
        (info.id, info.hero_type) = (hero, hero_type);
        (info.facts, info.details) = (None, None);
        game.view.heroes.push(info);
    }
    let numbers = played::heroes(
        &game.view,
        &played::list(
            &game.view,
            &played::Sources {
                rules: rules(),
                art: art(),
                map: &game.map,
                tables: battle(),
                creatures: &Creatures::new(rules()),
                texts: texts(),
                picks: None,
                town: town_table(),
                screens: &[],
            },
        )[0],
        &[],
    );
    assert_eq!(numbers[1], Some(hero));
    let shown = game.kingdom().towns.remove(0);
    assert!(!shown.heroes[1].as_ref().unwrap().own);
    assert!(shown.armies[1].iter().all(Option::is_none));
    let told = TownScreen {
        allies: vec![AllyHero {
            hero,
            hero_type,
            army: vec![ArmyStack {
                slot: 2,
                creature: handle("base:pikeman"),
                count: 8,
            }],
            seen: AllySeen::Visitor {
                stacks: Vec::new(),
                book: false,
                screen: visitor_screen(),
            },
        }],
        ..answer()
    };
    let shown = game.kingdom_with(&[(ashford, told)], None).towns.remove(0);
    assert_eq!(shown.armies[1][2].as_ref().unwrap().count, 8);
}

#[test]
fn the_mines_count_by_resource_and_the_other_flags_by_kind_in_the_original_s_order() {
    use h3_adventure::ObjectKind as Of;
    let mut game = game();
    let mine = key_of(|k| matches!(k, Of::Mine { .. }));
    let abandoned = key_of(|k| matches!(k, Of::AbandonedMine { .. }));
    let lighthouse = key_of(|k| matches!(k, Of::Lighthouse { .. }));
    let shipyard = key_of(|k| matches!(k, Of::Shipyard { .. }));
    let garrison =
        |wanted| key_of(|k| matches!(k, Of::Garrison { anti_magic } if *anti_magic == wanted));
    let dwelling = |wanted: &str| {
        let types = rules().adventure().object_types();
        let found = types.iter().find(|t| {
            matches!(t.kind, Of::Dwelling { .. })
                && engine::dwelling_class(t.key.as_str()).is_some()
                && t.key.as_str() == wanted
        });
        found.map(|t| t.key.as_str().to_owned())
    };
    let one = (rules().adventure().object_types().iter())
        .find(|t| {
            matches!(t.kind, Of::Dwelling { .. })
                && engine::dwelling_class(t.key.as_str()).is_some_and(|(class, _)| class == 17)
        })
        .unwrap();
    let Of::Dwelling { creatures, .. } = &one.kind else {
        panic!("{one:?}");
    };
    let key = &game.manifest.keys.creatures[usize::from(creatures[0].raw())];
    let plural = format!("many {}", battle().creatures[key].original);
    let one = one.key.as_str().to_owned();
    let elementals = dwelling("base:elemental_conflux").unwrap();
    let golems = dwelling("base:golem_factory").unwrap();
    for (n, (key, owner)) in [
        (shipyard.as_str(), Some(0)),
        (&garrison(true), Some(0)),
        (&garrison(false), Some(0)),
        (&golems, Some(0)),
        (&elementals, Some(0)),
        (&one, Some(0)),
        (&one, Some(0)),
        (&abandoned, Some(0)),
        (&lighthouse, Some(0)),
        (&mine, Some(0)),
        (&mine, Some(0)),
        (&mine, Some(1)),
        (&one, None),
        ("nowhere:nothing", Some(0)),
    ]
    .into_iter()
    .enumerate()
    {
        game.flag(key, (u16::try_from(n).unwrap(), 20), owner);
    }
    // A treasure's kind is none.
    game.flag(
        &key_of(|k| !matches!(k, Of::Mine { .. }) && matches!(k, Of::Stables { .. })),
        (20, 20),
        Some(0),
    );
    // One of them where the map tells an object, one a tile beside it (a random dwelling's shift).
    let object = game.map.objects.first().unwrap().anchor;
    let (x, y) = (u16::from(object.x), u16::from(object.y));
    game.flag(&shipyard, (x, y), Some(0));
    game.flag(&shipyard, (x + 1, y), Some(0));
    let kingdom = game.kingdom();
    assert_eq!(kingdom.mines.iter().sum::<u32>(), 2);
    let flags: Vec<(u32, u32, &str)> = (kingdom.flags.iter())
        .map(|f| (f.frame, f.count, f.name.as_str()))
        .collect();
    let subclass = engine::dwelling_class(&one).unwrap().1;
    assert_eq!(
        flags,
        [
            (82, 1, "map.town.special"),
            (85, 1, "abandoned"),
            (subclass, 2, plural.as_str()),
            (80, 1, "Elementals"),
            (81, 1, "Golems"),
            (83, 1, "garrison"),
            (84, 1, "garrison"),
            (87, 3, "Shipyard"),
        ]
    );
    // The original's: the two of four creatures stand as the first and the second of one.
    game.bugs = Bugs::Original;
    let names = |frame: u32| {
        let types = rules().adventure().object_types();
        let one = Some((17, frame));
        let kind = (types.iter()).find(|t| engine::dwelling_class(t.key.as_str()) == one);
        let Of::Dwelling { creatures, .. } = &kind.unwrap().kind else {
            panic!("no dwelling of {frame}");
        };
        let key = &game.manifest.keys.creatures[usize::from(creatures[0].raw())];
        format!("many {}", battle().creatures[key].original)
    };
    let flags = game.kingdom().flags;
    let of = |frame: u32| flags.iter().find(|f| f.frame == frame).cloned().unwrap();
    assert!(flags.iter().all(|f| f.frame != 80 && f.frame != 81));
    assert_eq!(of(1).name, names(1));
    assert_eq!(of(0).name, names(0));
    // A creature the manifest lacks: no name.
    game.manifest.keys.creatures.clear();
    let flags = game.kingdom().flags;
    assert_eq!(flags.iter().find(|f| f.frame == 0).unwrap().name, "");
}

/// The window over the resource bar, opened on the kingdom at `memory`.
fn opened(kingdom: Kingdom, memory: Memory, bugs: Bugs) -> Open<'static> {
    Open::new(
        (&layout().overview, texts()),
        kingdom,
        (&town_layout().kingdom_bar, resources()),
        memory,
        bugs,
    )
}

fn resources() -> Shown {
    panels::resource_bar_shown(
        &town_layout().kingdom_bar,
        0,
        (Some(&[1, 2, 3, 4, 5, 6, 7]), DATE),
        texts(),
        Bugs::Original,
    )
}

/// The window of a game's kingdom on the page.
fn open_on(page: Page) -> (Game, Open<'static>) {
    let game = game();
    let kingdom = game.kingdom();
    let memory = Memory { page, tops: [0; 2] };
    let open = opened(kingdom, memory, Bugs::Original);
    (game, open)
}

/// The frame of each drawing of the DEF `def`, with its place.
fn frames(open: &Open<'_>, def: &str) -> Vec<(u32, i32, i32)> {
    (open.draws("players").iter())
        .filter_map(|draw| match draw {
            Draw::Button {
                def: of,
                frame,
                x,
                y,
                ..
            } if of == def => Some((*frame, *x, *y)),
            _ => None,
        })
        .collect()
}

/// The left button pressed and released at the centre of item `id`, the mouse moved there first:
/// the press's answer and the release's.
fn click(open: &mut Open<'_>, id: u16) -> [Answer; 2] {
    let at = open.centre(id).unwrap();
    open.moved(at);
    [open.press(at), open.release()]
}

/// The status line with the mouse over item `id`.
fn line(open: &mut Open<'_>, id: u16) -> String {
    open.moved([799, 0]);
    let at = open.centre(id).unwrap();
    open.moved(at);
    open.status().to_owned()
}

fn row(row: usize, item: u16) -> u16 {
    Open::row_item(row, item)
}

#[test]
fn the_items_lie_as_the_executable_builds_them() {
    let game = game();
    let mut kingdom = game.kingdom();
    let layout = &layout().overview;
    kingdom.flags = (0..9)
        .map(|n| Flag {
            frame: n,
            count: n + 1,
            name: format!("flag {n}"),
        })
        .collect();
    kingdom.mines[3] = 12;
    // The flags from the list's second, the income none until it came.
    let (dialog, shown) = overview::frame(layout, &kingdom, 1, texts());
    let text = |shown: &Shown, id: u16| shown.texts[&id].clone();
    assert_eq!(text(&shown, id::FLAG_COUNTS), "2");
    assert_eq!(text(&shown, id::MINE_COUNTS + 3), "12");
    assert_eq!(text(&shown, id::INCOME), "");
    kingdom.income = Some(9000);
    let (_, shown) = overview::frame(layout, &kingdom, 0, texts());
    assert_eq!(text(&shown, id::INCOME), "9000");
    let area = |dialog: &Dialog, id: u16| dialog.item(id).and_then(Item::area);
    assert_eq!(area(&dialog, id::MINES + 6), Some(([500, 494], [68, 54])));
    assert_eq!(area(&dialog, id::EXIT), Some(([748, 563], [48, 32])));
    // A hero's row: its army closed up, the experience in thousands from ten, its artifacts by page.
    let hero = (kingdom.heroes.iter()).position(|h| h.screen.hero == game.at(3, 12));
    let hero = hero.unwrap();
    kingdom.heroes.swap(0, hero);
    kingdom.heroes[0].screen.army[1] = None;
    kingdom.heroes[1].screen.experience = 12_345;
    let page = |tabs: &[Tab], places: &[usize]| {
        let shows = Shows {
            page: Page::Heroes,
            top: 0,
            tabs,
            places,
        };
        let (items, shown) = overview::page(layout, &kingdom, shows, texts());
        let dialog = Dialog {
            place: [0, 0],
            shadow: None,
            items,
        };
        (dialog, shown)
    };
    let (dialog, shown) = page(&[], &[]);
    assert_eq!(text(&shown, id::LABELS), "Heroes");
    assert_eq!(
        area(&dialog, row(0, id::ARMY + 2)),
        Some(([64, 101], [32, 32]))
    );
    assert!(area(&dialog, row(0, id::ARMY + 1)).is_none());
    assert_eq!(text(&shown, row(0, id::EXPERIENCE_TEXT)), "440");
    assert_eq!(text(&shown, row(1, id::EXPERIENCE_TEXT)), "12k");
    assert!(!shown.state(row(0, id::WORN)).hidden && shown.state(row(0, id::WORN + 1)).hidden);
    assert!(shown.state(row(0, id::EQUIPPED)).selected);
    assert_eq!(
        area(&dialog, row(3, id::PORTRAIT)),
        Some(([27, 378], [58, 64]))
    );
    let (_, shown) = page(&[Tab::Misc], &[0]);
    assert!(!shown.state(row(0, id::WORN)).hidden && !shown.state(row(0, id::WORN + 8)).hidden);
    assert!(shown.state(row(0, id::MISC)).selected);
    let (dialog, shown) = page(&[Tab::Backpack, Tab::Backpack], &[10, 0]);
    assert!(shown.state(row(0, id::BACKPACK)).selected);
    let artifact = |k: u16| match dialog.item(row(0, id::CARRIED + k)) {
        Some(Item::Def(def)) => def.frame,
        other => panic!("{other:?}"),
    };
    assert_eq!([artifact(0), artifact(1), artifact(2)], [67, 73, 7]);
    assert!(area(&dialog, row(1, id::CARRIED)).is_none());
    assert!(area(&dialog, row(1, id::CARRIED_ON)).is_some());
}

#[test]
fn a_town_s_row_lies_as_the_executable_builds_it() {
    let mut game = game();
    let ashford = game.town("Ashford");
    game.garrison((6, 12), ashford);
    let mut kingdom = game.kingdom();
    kingdom.towns[0].portal = Some(Dwelling {
        building: 22,
        sold: Stack {
            creature: 70,
            count: 9,
            name: "one 70".to_owned(),
        },
        growth: 0,
    });
    let shows = Shows {
        page: Page::Towns,
        top: 0,
        tabs: &[],
        places: &[],
    };
    let layout = &layout().overview;
    let (items, shown) = overview::page(layout, &kingdom, shows, texts());
    let dialog = Dialog {
        place: [0, 0],
        shadow: None,
        items,
    };
    let area = |id: u16| dialog.item(id).and_then(Item::area);
    let text = |id: u16| shown.texts[&id].clone();
    assert_eq!(text(id::LABELS + 2), "Visiting");
    assert_eq!(text(row(0, id::TOWN_NAME)), "Ashford");
    assert_eq!(area(row(0, id::GARRISON_HERO)), Some(([265, 30], [58, 64])));
    assert_eq!(area(row(0, id::VISITOR)), Some(([497, 30], [58, 64])));
    assert_eq!(area(row(0, id::GARRISON + 1)), Some(([372, 27], [32, 32])));
    assert_eq!(
        area(row(0, id::VISITING_COUNTS)),
        Some(([571, 48], [28, 11]))
    );
    assert_eq!(area(row(1, id::GARRISON)), None);
    // The dwellings side by side, the Marksmen's second at its index's ids; the Portal's last.
    assert_eq!(area(row(0, id::GROWN + 8)), Some(([115, 102], [32, 32])));
    assert_eq!(area(row(0, id::SOLD + 8)), Some(([468, 102], [32, 32])));
    assert_eq!(area(row(0, id::PORTAL)), Some(([505, 102], [32, 32])));
    assert_eq!(text(row(0, id::PORTAL_GROWTH)), "?");
    assert_eq!(text(row(0, id::PORTAL_COUNT)), "9");
}

#[test]
fn the_buttons_turn_the_page_and_the_artifacts() {
    let (_, mut open) = open_on(Page::Heroes);
    // The current page's button is disabled: the press takes what lies under it, nothing.
    assert_eq!(
        click(&mut open, id::HEROES),
        [Answer::Nothing, Answer::Nothing]
    );
    assert!(open.towns_shown().is_empty());
    assert_eq!(
        click(&mut open, id::TOWNS),
        [Answer::Changed, Answer::Changed]
    );
    assert_eq!(open.memory().page, Page::Towns);
    assert_eq!(open.towns_shown().len(), ROWS);
    assert!(!open.sounds().is_empty());
    click(&mut open, id::HEROES);
    assert_eq!(open.memory().page, Page::Heroes);
    let artifacts = &layout().overview.artifacts;
    let of = |open: &Open<'_>, y: i32| -> Vec<u32> {
        (frames(open, artifacts).into_iter())
            .filter(|&(_, _, at)| at == y)
            .map(|(frame, ..)| frame)
            .collect()
    };
    let first = (open.kingdom().heroes.iter())
        .position(|h| h.backpack.len() == 12)
        .unwrap();
    let y = 90 + 116 * i32::try_from(first).unwrap();
    click(&mut open, row(first, id::MISC));
    assert_eq!(of(&open, y), [49, 3, 0]);
    click(&mut open, row(first, id::BACKPACK));
    let carried = [7, 13, 19, 25, 31, 37, 43, 49, 55, 61, 67, 73];
    assert_eq!(of(&open, y), carried[..8]);
    click(&mut open, row(first, id::CARRIED_ON));
    assert_eq!(of(&open, y), carried[1..9]);
    // Back twice: the first, then the last taken for the count: the last but one, round.
    click(&mut open, row(first, id::CARRIED_BACK));
    click(&mut open, row(first, id::CARRIED_BACK));
    assert_eq!(of(&open, y), [67, 73, 7, 13, 19, 25, 31, 37]);
    click(&mut open, row(first, id::EQUIPPED));
    assert_eq!(of(&open, y), [19, 7]);
    // A backpack of one: no arrow moves it.
    let one = (open.kingdom().heroes.iter())
        .position(|h| h.backpack.len() == 1)
        .unwrap();
    let y = 90 + 116 * i32::try_from(one).unwrap();
    click(&mut open, row(one, id::BACKPACK));
    click(&mut open, row(one, id::CARRIED_ON));
    click(&mut open, row(one, id::CARRIED_BACK));
    assert_eq!(of(&open, y), [7]);
    assert_eq!(click(&mut open, id::EXIT)[1], Answer::Closed);
}

#[test]
fn the_flags_move_as_the_executable_compares_them() {
    let (_, mut open) = open_on(Page::Heroes);
    let flags = |count: u32| -> Vec<Flag> {
        (0..count)
            .map(|n| Flag {
                frame: n + 1,
                count: 1,
                name: format!("flag {n}"),
            })
            .collect()
    };
    let with = |open: &mut Open<'_>, count: u32| {
        let mut kingdom = open.kingdom().clone();
        kingdom.flags = flags(count);
        assert_eq!(
            open.again(kingdom, resources(), After::Told),
            Answer::Changed
        );
    };
    let shown = |open: &Open<'_>| -> Vec<(u32, i32)> {
        (frames(open, &layout().overview.flags).into_iter())
            .map(|(frame, _, y)| (frame, (y - 47) / 57))
            .collect()
    };
    with(&mut open, 9);
    assert_eq!(shown(&open)[0], (1, 0));
    click(&mut open, id::FLAG_ON);
    assert_eq!(shown(&open)[0], (2, 0));
    assert_eq!(line(&mut open, id::FLAGS), "flag 1");
    click(&mut open, id::FLAG_LAST);
    click(&mut open, id::FLAG_ON);
    assert_eq!((shown(&open)[0], shown(&open).len()), ((3, 0), 7));
    click(&mut open, id::FLAG_BACK);
    assert_eq!(shown(&open)[0], (2, 0));
    click(&mut open, id::FLAG_FIRST);
    click(&mut open, id::FLAG_BACK);
    assert_eq!(shown(&open)[0], (1, 0));
    // Two kinds: the last seven begin five above the first, at the column's foot; one on from the
    // first leaves it out.
    with(&mut open, 2);
    click(&mut open, id::FLAG_LAST);
    assert_eq!(shown(&open), [(1, 5), (2, 6)]);
    assert_eq!(line(&mut open, id::FLAGS), "");
    click(&mut open, id::FLAG_FIRST);
    click(&mut open, id::FLAG_ON);
    assert_eq!(shown(&open), [(2, 0)]);
}

#[test]
fn the_keys_the_bar_and_the_wheel_move_the_rows() {
    let (_, mut open) = open_on(Page::Heroes);
    let key = |open: &mut Open<'_>, code: u8| [open.key(code, "k"), open.key_up("k")];
    let top = |open: &Open<'_>| open.memory().tops[0];
    // Six rows, four shown.
    assert_eq!(key(&mut open, 0x4F), [Answer::Changed, Answer::Nothing]);
    assert_eq!(top(&open), 2);
    key(&mut open, 0x49);
    assert_eq!(top(&open), 0);
    key(&mut open, 0x51);
    assert_eq!(top(&open), 2);
    key(&mut open, 0x47);
    assert_eq!(top(&open), 0);
    assert_eq!(key(&mut open, 0x10), [Answer::Nothing, Answer::Nothing]);
    assert_eq!(key(&mut open, ESCAPE), [Answer::Nothing, Answer::Nothing]);
    // The bar: its lower arrow, its thumb dragged, let go.
    let bar = layout().overview.bar.clone();
    let foot = [bar.at[0] + 8, bar.at[1] + bar.size[1] - 8];
    open.moved(foot);
    assert_eq!(open.press(foot), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(top(&open), 1);
    let thumb = (0..bar.size[1]).map(|y| [bar.at[0] + 8, bar.at[1] + y]);
    let thumb: Vec<[i32; 2]> = thumb.collect();
    let head = thumb[24];
    open.press(head);
    assert_eq!(open.key(RETURN, "r"), Answer::Nothing);
    assert_eq!(open.wheel(1), Answer::Nothing);
    assert_eq!(open.right_press(head), Answer::Nothing);
    open.moved([bar.at[0] + 8, bar.at[1] + bar.size[1] - 30]);
    open.release();
    assert_eq!(top(&open), 2);
    // The wheel: a row a notch, none past the ends.
    assert_eq!(open.wheel(1), Answer::Changed);
    assert_eq!(top(&open), 1);
    open.wheel(9);
    assert_eq!(top(&open), 0);
    assert_eq!(open.wheel(0), Answer::Nothing);
    // A button held, by the mouse or a key, stays pressed as the rows are read again; a press
    // meanwhile takes nothing.
    let kingdom = open.kingdom().clone();
    let towns = open.centre(id::TOWNS).unwrap();
    let pressed = |open: &Open<'_>| frames(open, &layout().overview.towns_button)[0].0;
    assert_eq!(pressed(&open), 0);
    open.moved(towns);
    open.press(towns);
    open.again(kingdom.clone(), resources(), After::Told);
    assert_eq!(pressed(&open), 1);
    open.moved([400, 300]);
    open.release();
    open.key(0x14, "t");
    open.again(kingdom, resources(), After::Told);
    assert_eq!(pressed(&open), 1);
    assert_eq!(open.press(towns), Answer::Nothing);
    assert_eq!(open.key_up("t"), Answer::Changed);
    click(&mut open, id::HEROES);
    // The buttons' keys: T, H (the page's own disabled), Enter.
    assert_eq!(key(&mut open, 0x23), [Answer::Nothing, Answer::Nothing]);
    assert_eq!(key(&mut open, 0x14), [Answer::Changed, Answer::Changed]);
    assert_eq!(open.memory().page, Page::Towns);
    assert_eq!(key(&mut open, 0x4F), [Answer::Changed, Answer::Nothing]);
    assert_eq!(open.memory().tops, [0, 1]);
    assert_eq!(key(&mut open, RETURN), [Answer::Changed, Answer::Closed]);
    // Opened again where it was left; fewer rows than that, at their last.
    let mut again = opened(open.kingdom().clone(), open.memory(), Bugs::Original);
    assert_eq!(again.memory(), open.memory());
    let mut fewer = open.kingdom().clone();
    fewer.towns.truncate(2);
    again.again(fewer, resources(), After::Told);
    assert_eq!(again.memory().tops, [0, 0]);
    key(&mut again, 0x4F);
    assert_eq!(again.memory().tops, [0, 0]);
}

#[test]
fn the_status_line_names_what_the_mouse_is_over() {
    let (_, mut open) = open_on(Page::Heroes);
    let mut kingdom = open.kingdom().clone();
    let first = (kingdom.heroes.iter())
        .position(|h| h.backpack.len() == 12)
        .unwrap();
    kingdom.heroes.swap(0, first);
    kingdom.heroes.truncate(2);
    open = opened(kingdom, Memory::default(), Bugs::Original);
    for (item, text) in [
        (id::EQUIPPED, "worn"),
        (id::MISC, "misc"),
        (id::BACKPACK, "pack"),
        (id::ARMY, "view many 72"),
        (id::WORN, "artifact Helm"),
        (id::LUCK, "luck"),
        (id::SLOT, ""),
    ] {
        assert_eq!(line(&mut open, row(0, item)), text, "{item}");
    }
    for item in [
        id::PORTRAIT,
        id::SKILLS,
        id::PRIMARY_ICONS,
        id::MORALE,
        id::EXPERIENCE,
        id::MANA,
        id::SPECIALTY,
        id::WORN + 1,
    ] {
        assert_ne!(line(&mut open, row(0, item)), "", "{item}");
    }
    click(&mut open, row(0, id::BACKPACK));
    assert_eq!(line(&mut open, row(0, id::CARRIED)), "artifact Axe");
    for (item, text) in [
        (id::INCOME_AREA, "daily"),
        (id::MINES + 3, "sulfur mine"),
        (id::MINES + 4, ""),
        (id::TOWNS, "towns'"),
        (id::EXIT, ""),
        (id::FLAGS, ""),
    ] {
        assert_eq!(line(&mut open, item), text, "{item}");
    }
    assert_ne!(line(&mut open, 1009), "");
    assert_ne!(line(&mut open, 1001), "");
    // The empty row after the last empties the line, one further leaves it (0x520E85).
    assert_eq!(line(&mut open, row(2, id::SLOT_BACK)), "");
    line(&mut open, id::TOWNS);
    let past = open.centre(row(3, id::SLOT_BACK)).unwrap();
    open.moved(past);
    assert_eq!(open.status(), "towns'");
    // A button held: no hover.
    let towns = open.centre(id::TOWNS).unwrap();
    open.press(towns);
    assert!(!open.hover([0, 0]));
    open.moved([400, 300]);
    open.release();
    assert_eq!(open.memory().page, Page::Heroes);
    // The current page's button takes the mouse disabled too.
    assert_eq!(line(&mut open, id::HEROES), "heroes'");
    click(&mut open, id::TOWNS);
    assert_eq!(line(&mut open, id::HEROES), "heroes'");
}

#[test]
fn a_town_s_items_name_its_heroes_its_stacks_and_what_it_sells() {
    let mut game = game();
    let ashford = game.town("Ashford");
    game.garrison((6, 12), ashford);
    let mut kingdom = game.kingdom();
    kingdom.towns.truncate(2);
    kingdom.towns[0].portal = Some(Dwelling {
        building: 22,
        sold: Stack {
            creature: 70,
            count: 9,
            name: "one 70".to_owned(),
        },
        growth: 0,
    });
    let memory = Memory {
        page: Page::Towns,
        tops: [0; 2],
    };
    let mut open = opened(kingdom, memory, Bugs::Original);
    for (item, text) in [
        (id::GARRISON_HERO, "Gelu the hero-class.2"),
        (id::VISITOR, " the Cleric"),
        (id::GARRISON, "view many 2"),
        (id::VISITING, "view many 2"),
        (id::GROWN + 8, "one 3 grow"),
        (id::GROWN_COUNTS, "one 0 grow"),
        (id::SOLD + 8, "view one 3"),
        (id::SOLD_COUNTS, "view one 0"),
        (id::PORTAL, "view one 70"),
        (id::PORTAL_COUNT, "view one 70"),
        (id::PORTAL_GROWN, "one 70 grow"),
        (id::PORTAL_GROWTH, "one 70 grow"),
        (id::HALL, ""),
        (id::TOWN, ""),
    ] {
        let shown = line(&mut open, row(0, item));
        if item == id::GARRISON_HERO {
            assert!(shown.starts_with("Gelu the"), "{shown}");
        } else {
            assert_eq!(shown, text, "{item}");
        }
    }
    // The other town: no hero, no Portal.
    assert_eq!(line(&mut open, row(1, id::HALL)), "");
    assert_eq!(line(&mut open, row(2, id::SLOT_BACK)), "");
}

fn font() -> Font {
    Font {
        height: 16,
        y_offset: 0,
        glyphs: vec![
            Glyph {
                left: 0,
                width: 8,
                right: 0,
                pixels: Vec::new(),
            };
            256
        ],
    }
}

/// The boxes' parts: a told box (none for a text of `nothing`), the dismissal's question.
fn boxed(text: &str, style: Style) -> MessageBox {
    let font = font();
    let whose = (0, Bugs::Original);
    message::told(&layout().message, (&font, &font), text, style, &[], whose)
}

/// `opening` laid out from the game's view with the answers `screens` and given; whether it was
/// laid out.
fn give(
    game: &Game,
    open: &mut Open<'_>,
    (screens, acts): (&[(u16, TownScreen)], bool),
    opening: &Opening,
) -> bool {
    let sources = game.creatures_sources();
    let question = boxed("dismiss?", Style::OkCancel);
    let told = |told: &hero::Told, style: Style| {
        let picture = told.picture.map(|_| message::Picture {
            def: "a.def".to_owned(),
            frame: 0,
            size: [82, 93],
            caption: String::new(),
        });
        let (font, whose) = (font(), (0, Bugs::Original));
        let (text, pictures) = (told.text.as_str(), picture.as_slice());
        (text != "nothing").then(|| {
            message::told(
                &layout().message,
                (&font, &font),
                text,
                style,
                pictures,
                whose,
            )
        })
    };
    let asks = |_: &creature::Upgrade| Some(boxed("upgrade?", Style::OkCancel));
    let kit = Kit {
        sources: &sources,
        stats: &layout().stats,
        sizes: [[82, 93]; 2],
        question: &question,
        asks: &asks,
        told: &told,
        dwelling: &town_layout().dwelling,
        player: 0,
    };
    assert!(format!("{kit:?}").starts_with("Kit"));
    let child = overview::child(open, &kit, (&game.view, screens, acts), opening);
    let laid = child.is_some();
    assert_eq!(open.give(child), Answer::Changed);
    laid
}

fn opening(answer: Answer) -> Opening {
    match answer {
        Answer::Open(opening) => opening,
        other => panic!("opens nothing: {other:?}"),
    }
}

/// The press of either button on item `id`.
fn pressed(open: &mut Open<'_>, id: u16, right: bool) -> Answer {
    let at = open.centre(id).unwrap();
    open.moved(at);
    if right {
        open.right_press(at)
    } else {
        open.press(at)
    }
}

#[test]
fn a_press_tells_the_hero_s_things_in_boxes() {
    let (game, mut open) = open_on(Page::Heroes);
    let mut kingdom = open.kingdom().clone();
    let first = (kingdom.heroes.iter())
        .position(|h| h.backpack.len() == 12)
        .unwrap();
    kingdom.heroes.swap(0, first);
    kingdom.heroes.truncate(2);
    kingdom.heroes[0].screen.skills.truncate(2);
    let hero = kingdom.heroes[0].screen.hero;
    open = opened(kingdom, Memory::default(), Bugs::Original);
    // The left button's boxes, the right one's held.
    for item in [
        id::SKILLS,
        id::PRIMARY_ICONS,
        id::LUCK,
        id::MORALE,
        id::EXPERIENCE,
        id::MANA,
        id::SPECIALTY,
        id::WORN,
    ] {
        for right in [false, true] {
            let answer = pressed(&mut open, row(0, item), right);
            assert_ne!(answer, Answer::Nothing, "{item}");
            let answer = opening(answer);
            let Opening::Told { told, held } = &answer else {
                panic!("{answer:?}");
            };
            assert_eq!(*held, right, "{item}");
            let bare = matches!(
                item,
                id::PRIMARY_ICONS | id::EXPERIENCE | id::MANA | id::SPECIALTY
            );
            assert!(!bare || told.picture.is_none(), "{item}");
            open.release();
            open.right_release();
        }
    }
    // The buttons' helps by the right button alone, a disabled one's too.
    for (item, text) in [
        (row(0, id::EQUIPPED), "equipped's"),
        (row(0, id::MISC), "misc's"),
        (row(0, id::BACKPACK), "backpack's"),
        (id::HEROES, "heroes' help"),
        (id::TOWNS, "towns' help"),
    ] {
        let Opening::Told { told, held: true } = opening(pressed(&mut open, item, true)) else {
            panic!("{item}: no help");
        };
        assert_eq!(told.text, text);
    }
    assert_eq!(pressed(&mut open, id::EXIT, true), Answer::Nothing);
    assert_eq!(pressed(&mut open, id::STATUS, false), Answer::Nothing);
    // The resource bar's: an amount's and an area's.
    for item in [1001, 1009] {
        let answer = pressed(&mut open, item, false);
        assert!(matches!(opening(answer), Opening::Told { held: false, .. }));
        open.release();
    }
    // The portrait's hero screen, the book's artifact (the misc page's ninth), a position without
    // one, a carried artifact, the row itself, an empty row.
    assert_eq!(
        pressed(&mut open, row(0, id::PORTRAIT), false),
        Answer::Hero(hero)
    );
    assert_eq!(
        pressed(&mut open, row(0, id::WORN + 1), false),
        Answer::Nothing
    );
    click(&mut open, row(0, id::MISC));
    assert_eq!(
        pressed(&mut open, row(0, id::WORN + 8), false),
        Answer::Book(hero)
    );
    click(&mut open, row(0, id::BACKPACK));
    let Opening::Told { told, .. } = opening(pressed(&mut open, row(0, id::CARRIED), false)) else {
        panic!("no artifact");
    };
    assert_eq!(
        (told.text.as_str(), told.top),
        ("an axe", Some(hero::BOX_TOP))
    );
    assert_eq!(pressed(&mut open, row(0, id::SLOT), false), Answer::Nothing);
    assert_eq!(
        pressed(&mut open, row(2, id::SLOT_BACK), false),
        Answer::Nothing
    );

    // A box over it: every input its own until its OK.
    let screens: (&[(u16, TownScreen)], bool) = (&[], true);
    let told = |text: &str, held| Opening::Told {
        told: hero::Told::plain(text.to_owned()),
        held,
    };
    assert!(!give(&game, &mut open, screens, &told("nothing", false)));
    assert!(give(&game, &mut open, screens, &told("text", false)));
    assert!(open.draws("players").len() > 10);
    assert!(!open.child().unwrap().held());
    assert_eq!(open.wheel(1), Answer::Nothing);
    assert_eq!(open.moved([1, 1]), Answer::Nothing);
    assert_eq!(open.press([1, 1]), Answer::Nothing);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.right_press([1, 1]), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.key(0x47, "Home"), Answer::Nothing);
    assert_eq!(open.key_up("Home"), Answer::Nothing);
    let ok = open.centre(message::OK).unwrap();
    open.moved(ok);
    open.sounds();
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.sounds().len(), 1);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    assert!(give(&game, &mut open, screens, &told("text", false)));
    assert_eq!(open.key(RETURN, "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Changed);
    assert!(open.child().is_none());
    // The right button on its picture holds what it is over it until its release (E24 L12,
    // `choice_frame_popup` 0x4F0B20).
    let gold = Opening::Told {
        told: hero::Told {
            picture: Some((6, 0)),
            ..hero::Told::plain("gold".to_owned())
        },
        held: false,
    };
    assert!(give(&game, &mut open, screens, &gold));
    let Some(Child::Box(shown)) = open.child() else {
        panic!("no box");
    };
    let [left, top, ..] = shown.message.frames().next().unwrap().1;
    let answer = open.right_press([left, top]);
    assert!(matches!(answer, Answer::Described(_, None)), "{answer:?}");
    let draws = open.draws("players").len();
    assert_eq!(open.describe(boxed("held", Style::Popup)), Answer::Changed);
    assert!(open.draws("players").len() > draws);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.draws("players").len(), draws);
    assert_eq!(open.key(RETURN, "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Changed);
    // One held by the right button: its release ends it, and the left's press.
    assert!(give(&game, &mut open, screens, &told("text", true)));
    assert!(open.child().unwrap().held());
    assert!(open.draws("players").len() > 10);
    assert!(open.centre(id::EXIT).is_some());
    assert_eq!(open.moved([1, 1]), Answer::Nothing);
    assert_eq!(open.key(RETURN, "r"), Answer::Nothing);
    assert_eq!(open.key_up("r"), Answer::Nothing);
    assert_eq!(open.right_press([1, 1]), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    assert!(give(&game, &mut open, screens, &told("text", true)));
    assert_eq!(open.press([1, 1]), Answer::Changed);
    assert!(give(&game, &mut open, screens, &told("text", true)));
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.sounds().is_empty());
    assert_eq!(open.describe(boxed("text", Style::Popup)), Answer::Changed);
}

#[test]
fn a_hero_s_stack_opens_its_dialog_with_what_the_engine_takes() {
    let (game, mut open) = open_on(Page::Heroes);
    let mut kingdom = open.kingdom().clone();
    let gelu = (kingdom.heroes.iter())
        .position(|h| h.screen.hero == game.at(6, 12))
        .unwrap();
    kingdom.heroes.swap(0, gelu);
    let alone = (kingdom.heroes.iter())
        .position(|h| h.screen.army.iter().flatten().count() == 1)
        .unwrap();
    kingdom.heroes.swap(1, alone);
    open = opened(kingdom, Memory::default(), Bugs::Original);
    // Two stacks: the left's with its Dismiss, the right's held; an only stack no Dismiss.
    let stack = opening(pressed(&mut open, row(0, id::ARMY), false));
    let hero = game.at(6, 12);
    assert_eq!(
        stack,
        Opening::Creature {
            at: (hero, 0).into(),
            army: None,
            modal: true,
            dismiss: true,
        }
    );
    let held = opening(pressed(&mut open, row(0, id::ARMY), true));
    assert!(matches!(
        held,
        Opening::Creature {
            modal: false,
            dismiss: false,
            ..
        }
    ));
    let only = opening(pressed(&mut open, row(1, id::ARMY), false));
    assert!(matches!(
        only,
        Opening::Creature {
            modal: true,
            dismiss: false,
            ..
        }
    ));
    let acting: (&[(u16, TownScreen)], bool) = (&[], true);
    assert!(give(&game, &mut open, acting, &held));
    assert!(open.child().unwrap().held() && open.draws("players").len() > 10);
    assert!(open.centre(stats::CREATURE).is_some());
    open.right_release();
    // Its Dismiss: the question, then the engine's command.
    assert!(give(&game, &mut open, acting, &stack));
    let Some(Child::Creature(dialog)) = open.child_mut() else {
        panic!("no dialog");
    };
    assert_eq!(dialog.modal.open.message.dialog.place, CREATURE_AT);
    let drawn = open.draws("players").len();
    // The question's No by the mouse: the dialog's again, the mouse over what lies under it there.
    click(&mut open, stats::DISMISS);
    assert!(open.draws("players").len() > drawn);
    let answers = click(&mut open, message::NO);
    assert_eq!(answers, [Answer::Changed, Answer::Changed]);
    let Some(Child::Creature(dialog)) = open.child() else {
        panic!("no dialog");
    };
    assert!(dialog.asked.is_none());
    assert_eq!(open.key(0x47, "Home"), Answer::Nothing);
    let morale = open.centre(stats::MORALE).unwrap();
    assert_eq!(open.moved(morale), Answer::Changed);
    assert_eq!(open.moved(morale), Answer::Nothing);
    assert_eq!(open.right_press([1, 1]), Answer::Nothing);
    assert!(matches!(open.right_press(morale), Answer::Described(..)));
    assert_eq!(open.describe(boxed("text", Style::Popup)), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    let [down, up] = click(&mut open, stats::DISMISS);
    assert_eq!([down, up], [Answer::Changed, Answer::Changed]);
    assert!(!open.sounds().is_empty());
    assert_eq!(open.key(RETURN, "r"), Answer::Changed);
    let Answer::Command(GameCommand::Manage { manage }) = open.key_up("r") else {
        panic!("no command");
    };
    assert!(matches!(manage, Manage::Army { .. }), "{manage:?}");
    assert!(open.child().is_none());
    // Its OK closes it; a slot without a stack lays nothing out.
    assert!(give(&game, &mut open, acting, &stack));
    open.key(RETURN, "r");
    assert_eq!(open.key_up("r"), Answer::Changed);
    assert!(open.child().is_none());
    let none = Opening::Creature {
        at: (hero, 6).into(),
        army: None,
        modal: true,
        dismiss: true,
    };
    assert!(!give(&game, &mut open, acting, &none));
    // On another player's turn the dialog's buttons but its OK are disabled.
    assert!(give(&game, &mut open, (&[], false), &stack));
    assert_eq!(
        click(&mut open, stats::DISMISS),
        [Answer::Nothing, Answer::Nothing]
    );
}

/// The offers of the town `town`'s answer for the stack `slot` of `army` of Archers.
fn offer(army: TownArmy, slot: u8, count: u32) -> UpgradeOffer {
    UpgradeOffer {
        army,
        slot,
        creature: handle("base:archer"),
        count,
        target: handle("base:marksman"),
        price: vec![Amount {
            resource: 6,
            amount: 50 * count,
        }],
        payable: true,
    }
}

#[test]
fn a_town_s_stack_opens_its_dialog_with_the_town_s_upgrade() {
    let mut game = game();
    let ashford = game.town("Ashford");
    let memory = Memory {
        page: Page::Towns,
        tops: [0; 2],
    };
    let (upper, lower) = (TownArmy::Garrison {}, TownArmy::Visitor {});
    let screen = TownScreen {
        upgrades: vec![offer(upper, 1, 6), offer(lower, 0, 5)],
        ..answer()
    };
    let screens = [(ashford, screen)];
    let mut open = opened(game.kingdom(), memory, Bugs::Original);
    // The garrison's own stack, its last taken too; the visitor's only stack: the original always
    // offers its Dismiss, the fixed profile not (ADV-QUIRK-73).
    let garrison = opening(pressed(&mut open, row(0, id::GARRISON + 1), false));
    assert_eq!(
        garrison,
        Opening::Creature {
            at: At {
                whose: Whose::Garrison(ashford),
                slot: 1,
            },
            army: Some(upper),
            modal: true,
            dismiss: true,
        }
    );
    let visitor = game.at(4, 6);
    let visiting = opening(pressed(&mut open, row(0, id::VISITING), false));
    let of_visitor = |dismiss| Opening::Creature {
        at: At {
            whose: Whose::Unled(visitor, ashford),
            slot: 0,
        },
        army: Some(lower),
        modal: true,
        dismiss,
    };
    assert_eq!(visiting, of_visitor(true));
    let mut fixed = opened(game.kingdom(), memory, Bugs::Fixed);
    let answer_of = opening(pressed(&mut fixed, row(0, id::VISITING), false));
    assert_eq!(answer_of, of_visitor(false));
    let has = |open: &Open<'_>, id: u16| match open.child() {
        Some(Child::Creature(c) | Child::Held(c)) => c.modal.open.message.dialog.item(id).is_some(),
        other => panic!("{other:?}"),
    };
    for (opening, slot, army) in [(&garrison, 1, upper), (&visiting, 0, lower)] {
        assert!(give(&game, &mut open, (&screens, true), opening));
        assert!(has(&open, stats::UPGRADE) && has(&open, stats::DISMISS));
        click(&mut open, stats::UPGRADE);
        open.key(RETURN, "r");
        assert_eq!(
            open.key_up("r"),
            Answer::Command(GameCommand::Town {
                command: TownCommand::Upgrade {
                    town: ashford,
                    army,
                    slot,
                    target: handle("base:marksman"),
                },
            })
        );
    }
    // The visitor's stack's Dismiss: its hero's army's.
    assert!(give(&game, &mut open, (&screens, true), &visiting));
    click(&mut open, stats::DISMISS);
    open.key(RETURN, "r");
    let dismissed = open.key_up("r");
    let Answer::Command(GameCommand::Manage {
        manage: Manage::Army { command },
    }) = &dismissed
    else {
        panic!("{dismissed:?}");
    };
    let of_visitor = ArmyRef::Hero { hero: visitor };
    assert!(
        matches!(command, ArmyCommand::Dismiss { at } if at.army == of_visitor && at.slot == 0),
        "{command:?}"
    );
    // Without the town's answer, or held: no Upgrade.
    assert!(give(&game, &mut open, (&[], true), &garrison));
    assert!(!has(&open, stats::UPGRADE));
    let held = opening({
        open.give(None);
        pressed(&mut open, row(0, id::GARRISON + 1), true)
    });
    assert!(give(&game, &mut open, (&screens, true), &held));
    assert!(!has(&open, stats::UPGRADE));
    open.give(None);
    // An army of a hero elsewhere, or a slot without a stack: nothing.
    for at in [
        At {
            whose: Whose::Hero(visitor),
            slot: 0,
        },
        At {
            whose: Whose::Garrison(u16::MAX),
            slot: 0,
        },
    ] {
        let nowhere = Opening::Creature {
            at,
            army: Some(upper),
            modal: true,
            dismiss: true,
        };
        assert!(!give(&game, &mut open, (&screens, true), &nowhere));
    }
    // The empty slots, the hall.
    assert_eq!(pressed(&mut open, row(0, id::HALL), false), Answer::Nothing);
    assert_eq!(
        pressed(&mut open, row(0, id::VISITOR), false),
        Answer::Hero(visitor)
    );
    assert_eq!(pressed(&mut open, row(1, id::TOWN), false), {
        let second = open.kingdom().towns[1].town;
        Answer::Town(second)
    });
    // A garrison hero's: led, its last stack without Dismiss; its specialty's own target is not
    // the town's to offer.
    game.garrison((6, 12), ashford);
    let gelu = game.view.adventure.garrison_heroes[0].id;
    let mut open = opened(game.kingdom(), memory, Bugs::Original);
    assert_eq!(
        pressed(&mut open, row(0, id::GARRISON_HERO), true),
        Answer::Hero(gelu)
    );
    let led = At {
        whose: Whose::Unled(gelu, ashford),
        slot: 0,
    };
    let sharp = UpgradeOffer {
        target: handle("ab:sharpshooter"),
        ..offer(upper, 0, 3)
    };
    let told = |upgrades| TownScreen {
        upgrades,
        ..answer()
    };
    let of = |upgrades: Vec<UpgradeOffer>| {
        let answer = told(upgrades);
        overview::upgrade(rules(), &game.view, (led, upper), Some(&answer)).map(|u| u.target)
    };
    assert_eq!(of(vec![sharp.clone()]), None);
    assert_eq!(
        of(vec![sharp, offer(upper, 0, 3)]),
        Some(handle("base:marksman"))
    );
    assert_eq!(
        overview::upgrade(rules(), &game.view, (led, upper), None),
        None
    );
    let mut kingdom = game.kingdom();
    kingdom.towns[0].armies[0][1] = None;
    let mut open = opened(kingdom, memory, Bugs::Original);
    let last = opening(pressed(&mut open, row(0, id::GARRISON), false));
    assert!(matches!(last, Opening::Creature { dismiss: false, .. }));
    // An ally's hero's: no Dismiss in the fixed profile.
    let mut kingdom = game.kingdom();
    let ally = kingdom.towns[0].heroes[1].as_mut().unwrap();
    ally.own = false;
    kingdom.towns[0].armies[1][1] = kingdom.towns[0].armies[1][0].clone();
    for (bugs, dismissed) in [(Bugs::Original, true), (Bugs::Fixed, false)] {
        let mut open = opened(kingdom.clone(), memory, bugs);
        let stack = opening(pressed(&mut open, row(0, id::VISITING), false));
        assert!(matches!(stack, Opening::Creature { dismiss, .. } if dismiss == dismissed));
    }
}

#[test]
fn what_a_town_sells_opens_its_hire_or_its_popup() {
    let mut game = game();
    let ashford = game.town("Ashford");
    let memory = Memory {
        page: Page::Towns,
        tops: [0; 2],
    };
    let mut open = opened(game.kingdom(), memory, Bugs::Original);
    let hire = Answer::Hire {
        town: ashford,
        building: 38,
    };
    assert_eq!(pressed(&mut open, row(0, id::SOLD + 8), false), hire);
    assert_eq!(pressed(&mut open, row(0, id::GROWN), true), Answer::Nothing);
    let popup = opening(pressed(&mut open, row(0, id::SOLD), true));
    assert_eq!(
        popup,
        Opening::Dwelling {
            town: 0,
            building: 30
        }
    );
    let acting: (&[(u16, TownScreen)], bool) = (&[], true);
    assert!(give(&game, &mut open, acting, &popup));
    assert!(open.child().unwrap().held());
    let Some(Child::Dwelling(dialog, _)) = open.child() else {
        panic!("no popup");
    };
    let any = dialog.items.iter().find(|i| i.area().is_some());
    let any = any.map(Item::id).unwrap();
    assert!(open.centre(any).is_some() && open.draws("players").len() > 10);
    assert_eq!(open.right_release(), Answer::Changed);
    // No town, no such dwelling, a creature the tables lack: nothing.
    for (town, building) in [(9, 30), (0, 43)] {
        let nowhere = Opening::Dwelling { town, building };
        assert!(!give(&game, &mut open, acting, &nowhere));
    }
    let mut kingdom = open.kingdom().clone();
    kingdom.towns[0].dwellings[0].sold.creature = 9000;
    kingdom.towns.truncate(1);
    open.again(kingdom, resources(), After::Told);
    assert!(!give(&game, &mut open, acting, &popup));
    assert_eq!(
        pressed(&mut open, row(1, id::SLOT_BACK), false),
        Answer::Nothing
    );
    // The keyed answer writes no hover, a mouse's does.
    let picture = open.centre(row(0, id::SOLD + 8)).unwrap();
    open.moved(picture);
    let kingdom = open.kingdom().clone();
    open.key(0x47, "Home");
    open.again(kingdom, resources(), After::Told);
    assert_eq!(open.status(), "view one 3");
    game.view.adventure.heroes.clear();
}

#[test]
fn a_page_s_turn_leaves_the_bar_and_the_old_rows_slots_as_they_were_drawn() {
    // Recorded (`scroll/towns`, `stale`): the items 100 to 999 alone drawn; whole again with the
    // first change that shows the window after the flags' buttons, whose own show is their column's
    // alone (R-l10-7).
    let game = game();
    let mut kingdom = game.kingdom();
    kingdom.towns.truncate(5);
    let look = &layout().overview;
    let slots = |open: &Open<'_>| -> Vec<(u32, i32, i32)> {
        let all = frames(open, &look.slot);
        all.into_iter().filter(|&(frame, ..)| frame > 3).collect()
    };
    let of = |frame: u32| (0..4).map(move |k| (frame, 22, 24 + 116 * k));
    let bar = |open: &Open<'_>| frames(open, &look.bar.def);
    let mut open = opened(kingdom.clone(), Memory::default(), Bugs::Original);
    assert_eq!(slots(&open), of(4).collect::<Vec<_>>());
    let foot = [look.bar.at[0] + 8, look.bar.at[1] + look.bar.size[1] - 8];
    open.press(foot);
    open.release();
    let stood = bar(&open);
    click(&mut open, id::TOWNS);
    // The heroes' slots under the towns', the thumb where the heroes' first row put it.
    let both = |open: &Open<'_>| {
        let mut shown = slots(open);
        shown.sort_unstable();
        shown
    };
    assert_eq!(both(&open), of(4).chain(of(6)).collect::<Vec<_>>());
    assert_eq!(bar(&open), stood);
    // The slot left takes no mouse.
    assert_eq!(open.press([22, 24]), Answer::Nothing);
    open.release();
    click(&mut open, id::FLAG_FIRST);
    assert_eq!(both(&open), of(4).chain(of(6)).collect::<Vec<_>>());
    assert_eq!(bar(&open), stood);
    open.key(0x51, "PageDown");
    let mut now = both(&open);
    now.dedup();
    assert_eq!(now, of(6).collect::<Vec<_>>());
    assert_ne!(bar(&open), stood);
    let whole = bar(&open);
    // A backpack's slot over the others left; whole again after a hero's screen.
    click(&mut open, id::HEROES);
    click(&mut open, row(0, id::BACKPACK));
    assert_eq!(both(&open)[..2], [(4, 22, 24), (4, 22, 140)]);
    assert!(both(&open).contains(&(5, 22, 24)) && both(&open).contains(&(6, 22, 24)));
    open.whole();
    assert_eq!(slots(&open).len(), 4);
    // The gold after a stack's Upgrade stays as it was until a hire writes it; the exit disabled
    // while the hire runs.
    let text = |open: &Open<'_>| -> usize {
        let written = |draw: &&Draw| format!("{draw:?}").contains("9876");
        open.draws("players").iter().filter(written).count()
    };
    let mut richer = resources();
    richer.texts.insert(1007, "9876".to_owned());
    let exit = |open: &Open<'_>| {
        let all = frames(open, &look.button);
        all.into_iter().find(|&(_, x, y)| (x, y) == (748, 563))
    };
    let stood = exit(&open);
    for (after, shown) in [
        (After::Stack, 0),
        (After::Told, 0),
        (After::Hero, 0),
        (After::Hire, 1),
    ] {
        open.hiring(after == After::Hire);
        assert_eq!(exit(&open) != stood, after == After::Hire, "{after:?}");
        open.again(kingdom.clone(), richer.clone(), after);
        assert_eq!(text(&open), shown, "{after:?}");
    }
    open.hiring(false);
    // The fixed profile draws whole each time.
    let mut open = opened(kingdom, Memory::default(), Bugs::Fixed);
    open.press(foot);
    open.release();
    click(&mut open, id::TOWNS);
    assert_eq!(slots(&open), of(6).collect::<Vec<_>>());
    assert_eq!(bar(&open), whole);
    let stood = exit(&open);
    open.hiring(true);
    assert_eq!(exit(&open), stood);
    open.again(open.kingdom().clone(), richer, After::Stack);
    assert_eq!(text(&open), 1);
}

#[test]
fn the_bar_pressed_after_the_flags_button_stays_as_it_was_pressed() {
    // The lower arrow at the last rows, pressed after a flags' button drew the window unshown: the
    // bar's own show, which the next whole show keeps.
    let mut open = opened(game().kingdom(), Memory::default(), Bugs::Original);
    let look = &layout().overview.bar;
    let bar = |open: &Open<'_>| frames(open, &look.def);
    let foot = [look.at[0] + 8, look.at[1] + look.size[1] - 8];
    for _ in 0..2 {
        open.press(foot);
        open.release();
    }
    assert_eq!(open.memory().tops[0], 2);
    let last = bar(&open);
    click(&mut open, id::FLAG_FIRST);
    open.press(foot);
    assert_ne!(bar(&open), last);
    open.release();
    assert_eq!(bar(&open), last);
    open.again(open.kingdom().clone(), resources(), After::Told);
    assert_eq!(bar(&open), last);
}

#[test]
fn an_artifacts_button_sets_the_bar_s_value_and_leaves_its_thumb() {
    // R-l10-6 (0x521B09, 0x521B33, 0x521B5F: the window's page run anew, 0x51E3D1): after End the
    // bar's value is the first row's still, so its lower arrow jumps to the second row; after a
    // row's Misc it stays at the last rows. The backpack's arrows set nothing (0x521BE2).
    let look = &layout().overview.bar;
    let bar = |open: &Open<'_>| frames(open, &look.def);
    let foot = [look.at[0] + 8, look.at[1] + look.size[1] - 8];
    for (button, top) in [
        (None, 1),
        (Some(id::EQUIPPED), 2),
        (Some(id::MISC), 2),
        (Some(id::BACKPACK), 2),
    ] {
        let mut open = opened(game().kingdom(), Memory::default(), Bugs::Original);
        let stood = bar(&open);
        open.key(0x4F, "End");
        if let Some(button) = button {
            click(&mut open, row(0, button));
        }
        assert_eq!((open.memory().tops[0], bar(&open)), (2, stood));
        open.press(foot);
        open.release();
        assert_eq!(open.memory().tops[0], top, "{button:?}");
    }
    let mut kingdom = game().kingdom();
    let laden = (kingdom.heroes.iter()).position(|h| h.backpack.len() == 12);
    kingdom.heroes.swap(2, laden.unwrap());
    let mut open = opened(kingdom, Memory::default(), Bugs::Original);
    click(&mut open, row(2, id::BACKPACK));
    open.key(0x4F, "End");
    click(&mut open, row(0, id::CARRIED_ON));
    open.press(foot);
    open.release();
    assert_eq!(open.memory().tops[0], 1);
}

#[test]
fn the_display_s_slips_are_gone_in_the_fixed_profile() {
    // MCL-Q573 to Q575: back in a backpack as on, the flags standing while every kind shows, the
    // bar's thumb with the keys' rows.
    let game = game();
    let mut kingdom = game.kingdom();
    let first = (kingdom.heroes.iter())
        .position(|h| h.backpack.len() == 12)
        .unwrap();
    kingdom.heroes.swap(0, first);
    kingdom.heroes[0].backpack.truncate(9);
    kingdom.flags = vec![Flag {
        frame: 1,
        count: 1,
        name: String::new(),
    }];
    let mut open = opened(kingdom, Memory::default(), Bugs::Fixed);
    click(&mut open, row(0, id::BACKPACK));
    let shown = |open: &Open<'_>| {
        let of = frames(open, &layout().overview.artifacts);
        of.into_iter().find(|&(_, _, y)| y == 90).unwrap().0
    };
    assert_eq!(shown(&open), 7);
    click(&mut open, row(0, id::CARRIED_BACK));
    assert_eq!(shown(&open), 55);
    click(&mut open, row(0, id::CARRIED_ON));
    assert_eq!(shown(&open), 7);
    let flags = |open: &Open<'_>| frames(open, &layout().overview.flags);
    let stand = flags(&open);
    for button in [id::FLAG_LAST, id::FLAG_ON] {
        click(&mut open, button);
        assert_eq!(flags(&open), stand);
    }
    let bar = |open: &Open<'_>| frames(open, &layout().overview.bar.def);
    let before = bar(&open);
    open.key(0x4F, "End");
    assert_ne!(bar(&open), before);
    // The lower arrow goes on from the thumb: at the last rows nothing.
    let look = &layout().overview.bar;
    let top = open.memory().tops[0];
    open.press([look.at[0] + 8, look.at[1] + look.size[1] - 8]);
    open.release();
    assert_eq!((open.memory().tops[0], top), (2, 2));
    let mut original = opened(open.kingdom().clone(), Memory::default(), Bugs::Original);
    let before = bar(&original);
    original.key(0x4F, "End");
    assert_eq!(bar(&original), before);
}
