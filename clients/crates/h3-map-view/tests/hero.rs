//! `h3_map_view::hero` (E24 M6 T3b1, `docs/epics/E24-design-m6.md` §6.6): what the hero screen
//! shows of an own hero in the engine's view, on a game the engine builds on a writer's map with
//! the repository's packs and the committed asset tables (no original data, an invented pack),
//! and its items as the executable builds them with what the refresh gives them. Integration
//! tests, not the module's own: its code is then measured in one build of the library alone (the
//! coverage gate counts the library's test build and the one these link apart).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::{self, At, Sources};
use h3_map_view::engine;
use h3_map_view::hero::{
    self, ARMY, Answer, Ask, BACKPACK, COUNTS, Child, DISMISS, Dropped, FRAMES, HeroLayout, Kit,
    LEFT, LIST, LIST_FRAME, LOOSE, MORALE, Opening, PORTRAIT, Portraits, Pressed, RIGHT, Refusal,
    SKILLS, SPLIT, Screen, Skill, TACTICS, TIGHT, Told, UNDER, WORN,
};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::split::Shared;
use h3_map_view::town::played;
use h3_protocol::map::game::{manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    AllyHero, AllySeen, ArmyCommand, ArmyStack, Artifact, ArtifactAt, ArtifactPlace, Formation,
    GameCommand, GameManifest, GameObservation, GarrisonHero, GarrisonStack, HeroLook,
    HeroQuickView, Loss, Manage, MapIdentity, OwnLook, Pos, QuestLogEntry, QuestMission,
    QuickFacts,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats::{self, HeroList, Memory};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;
use h3_view::tables::{self, Tables};

/// Red's Ranger with its army, two skills (Tactics among them), the tight formation, a helm, the
/// Catapult and a backpack of six; Red's Knight beside it; Blue's in sight.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2, experience = 300, map_army = [[0, 12], [2, 1]], map_secondary = [[19, 2], [7, 1]], tight = true, worn = [[0, 19], [16, 3]], backpack = [7, 13, 19, 25, 31, 37] },
    { at = [12, 10], class = 0, experience = 100, map_army = [[0, 3]] },
    { at = [14, 12], owner = 1, class = 9 },
]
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

fn tables() -> &'static Tables {
    static TABLES: OnceLock<Tables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let files: Vec<_> = ["base", "ab", "sod"]
            .iter()
            .map(|id| {
                let text = std::fs::read_to_string(dir.join(format!("{id}.toml"))).unwrap();
                tables::parse(&text).unwrap()
            })
            .collect();
        tables::load(&files, "sod").unwrap()
    })
}

/// An invented pack: the families' entries by their numbers, the screen's keys.
fn catalogue() -> Catalogue {
    let mut families = String::new();
    for (family, count) in [
        ("hero", 160),
        ("hero-class", 18),
        ("hero-specialty", 160),
        ("secondary-skill", 28),
        ("skill-level", 3),
        ("hero-screen", 9),
        ("primary-skill", 4),
        ("artifact", 145),
        ("spell", 70),
    ] {
        let mut entries = String::new();
        for n in 0..count {
            let comma = if n == 0 { "" } else { ", " };
            write!(entries, r#"{comma}"{n}": "{family} {n}""#).unwrap();
        }
        write!(families, r#""{family}": {{ {entries} }}, "#).unwrap();
    }
    let mut creatures = String::new();
    for n in 0..150 {
        let comma = if n == 0 { "" } else { ", " };
        write!(
            creatures,
            r#"{comma}"{n}_one": "one {n}", "{n}_other": "many {n}""#
        )
        .unwrap();
    }
    let json = format!(
        r#"{{ {families} "creature": {{ {creatures} }},
        "map": {{ "hero": {{ "level": "level {{{{level}}}} {{{{class}}}}",
                            "number": "{{{{number}}}}",
                            "mana": "{{{{mana}}}}/{{{{most}}}}",
                            "creatures": "creatures",
                            "hint": {HINTS},
                            "box": {BOXES} }} }},
        "stats": {STATS},
        "hero-specialty-text": {{ "16": "elves' text" }},
        "hero-biography": {{ "4": "bio of 4" }},
        "artifact-text": {{ "1": "holds [the spell] here", "7": "seven's", "19": "helm's" }},
        "secondary-skill-text": {{ "2_basic": "basic logistics",
            "2_advanced": "advanced logistics", "2_expert": "expert logistics" }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// The status line's messages, each naming itself.
const HINTS: &str = r#"{ "quests": "quests", "primary": "primary {{skill}}",
    "morale_good": "morale good", "morale_neutral": "morale neutral", "morale_bad": "morale bad",
    "luck_good": "luck good", "luck_neutral": "luck neutral", "luck_bad": "luck bad",
    "experience": "experience", "select": "select {{creature}}", "empty": "empty",
    "spells": "spells", "artifact": "artifact {{artifact}}",
    "dismiss": "dismiss {{hero}} the {{class}}", "exit": "exit",
    "skill": "skill {{level}} {{skill}}", "mana": "mana", "split": "split {{creature}}",
    "formation_loose": "loose", "formation_tight": "tight",
    "tactics_on": "tactics on", "tactics_off": "tactics off", "specialty": "specialty",
    "portrait": "{{hero}} the {{class}}", "move": "move {{creature}}",
    "combine": "combine {{creature}}", "exchange": "exchange {{creature}} with {{other}}" }"#;

/// The boxes' messages (T3b2b1).
const BOXES: &str = r#"{ "primary_attack": "attack's", "primary_defense": "defense's",
    "primary_power": "power's", "primary_knowledge": "knowledge's",
    "experience": "level {{level}}, next {{next}}, now {{experience}}",
    "mana": "{{hero}}: {{mana}} of {{most}}",
    "button_quests": "quests'", "button_dismiss": "dismiss'", "button_loose": "loose'",
    "button_tight": "tight'", "button_tactics": "tactics'", "button_split": "split'",
    "catapult": "equip it", "disassemble": "apart?", "assemble": "make {{combination}}?",
    "dismiss": "dismiss?", "full": "full!", "large": "too large: {{artifact}}" }"#;

/// Morale's and luck's boxes' messages (the battle's keys).
const STATS: &str = r#"{
    "morale": { "header": "{{text}}|", "good": "G", "neutral": "N", "bad": "B", "none": "-none",
        "skill_basic": "-L1", "temporary_less": "-temp -{{amount}}",
        "temporary_more": "-temp +{{amount}}" },
    "luck": { "header": "{{text}}|", "good": "g", "neutral": "n", "bad": "b", "none": "-none",
        "artifact_clover": "-clover", "skill_basic": "-l1",
        "temporary_less": "-temp -{{amount}}", "temporary_more": "-temp +{{amount}}" } }"#;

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
        formation: Formation::Loose,
        tactics: false,
        quests: Vec::new(),
    }
}

fn game() -> (GameObservation, GameManifest) {
    game_of(MAP)
}

/// The engine's game on the writer's `map`, Red's view and the manifest.
fn game_of(map: &str) -> (GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = h3_map_view::situation::Situation::parse(map)
        .unwrap()
        .build(&BTreeMap::new(), &[])
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(&bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    (
        observe(&state, rules, Viewer::Player(PlayerId::new(0))),
        manifest(rules, identity),
    )
}

/// The layout's `[hero]` (the positions the original's order by slot and rank).
fn the_layout() -> HeroLayout {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/layouts/adventure.toml"),
    )
    .unwrap();
    let table: toml::Table = toml::from_str(&text).unwrap();
    table["hero"].clone().try_into().unwrap()
}

fn portraits() -> (Vec<String>, Vec<String>) {
    (
        (0..10_000).map(|n| format!("large {n}")).collect(),
        (0..10_000).map(|n| format!("small {n}")).collect(),
    )
}

/// The hero standing at `(x, y)`.
fn at(view: &GameObservation, x: u16, y: u16) -> u16 {
    view.adventure
        .heroes
        .iter()
        .find(|h| (h.pos.x, h.pos.y) == (x, y))
        .unwrap()
        .id
}

fn screen_of(view: &GameObservation, manifest: &GameManifest, hero: u16) -> Option<Screen> {
    let catalogue = catalogue();
    let sources = Sources {
        manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, small) = portraits();
    let portraits = Portraits {
        large: &large,
        small: &small,
    };
    hero::of(&sources, view, hero, (&the_layout(), portraits, false))
}

#[test]
fn it_shows_the_hero_s_details_facts_army_and_kingdom() {
    let (view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let knight = at(&view, 12, 10);
    let shown = screen_of(&view, &manifest, ranger).unwrap();
    let info = view.heroes.iter().find(|h| h.id == ranger).unwrap();
    let ty = info.hero_type;
    let class = rules()
        .core()
        .hero_type(h3_kernel::Handle::from_raw(ty))
        .unwrap()
        .class
        .index();
    assert_eq!(shown.hero, ranger);
    assert_eq!(shown.owner, 0);
    assert_eq!(shown.name, format!("hero {ty}"));
    assert_eq!(shown.class, format!("hero-class {class}"));
    assert_eq!(shown.level, format!("level 1 hero-class {class}"));
    assert_eq!(shown.portrait, format!("large {ty}"));
    // The Knight (type 0) is listed first at a new game: the types' order.
    let knight_type = view
        .heroes
        .iter()
        .find(|h| h.id == knight)
        .unwrap()
        .hero_type;
    assert_eq!(
        shown.list,
        [format!("small {knight_type}"), format!("small {ty}")]
    );
    assert_eq!(shown.place, Some(1));
    assert_eq!(shown.experience, 300);
    // Level 1, the next level's experience the rules' (HER-EXP-002: level 2's 1 000).
    assert_eq!((shown.level_number, shown.next_level), (1, 1000));
    // No morale or luck of its own: empty lists.
    assert_eq!(
        (&shown.morale_list, &shown.luck_list),
        (&HeroList::default(), &HeroList::default())
    );
    assert_eq!(shown.specialty, u32::from(ty));
    assert_eq!(shown.specialty_name, format!("hero-specialty {ty}"));
    // Tactics (19) at Advanced, Wisdom (7) at Basic.
    assert_eq!(
        shown.skills,
        [
            Skill {
                skill: 19,
                mastery: 2,
                frame: 3 * 19 + 2 + 2,
                level: "skill-level 1".into(),
                name: "secondary-skill 19".into()
            },
            Skill {
                skill: 7,
                mastery: 1,
                frame: 3 * 7 + 1 + 2,
                level: "skill-level 0".into(),
                name: "secondary-skill 7".into()
            },
        ]
    );
    assert_eq!(shown.army[0], Some((0, 12)));
    assert_eq!(shown.army[1], Some((2, 1)));
    assert_eq!(shown.army[2], None);
    // Each stack's singular name, whatever its count.
    assert_eq!(shown.names[0].as_deref(), Some("one 0"));
    assert_eq!(shown.names[1].as_deref(), Some("one 2"));
    assert_eq!(shown.names[2], None);
    // The helm at the head (0), the Catapult at the fourth machine's position (16).
    assert_eq!(shown.worn[0], Some(19));
    assert_eq!(shown.worn[16], Some(3));
    assert_eq!(shown.worn.iter().flatten().count(), 2);
    assert_eq!(shown.artifacts, shown.worn);
    assert_eq!(shown.backpack, [7, 13, 19, 25, 31]);
    assert!(shown.more);
    // T3c2a: each position's engine position (the packs' slots in the original's order but the
    // misc slot's fifth, which the engine counts with the other four), the backpack's length,
    // nothing held.
    assert_eq!(shown.positions[..9], [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(shown.carried, 6);
    assert!(!shown.lit.contains(&true) && shown.refusal.is_none());
    assert!(shown.tight);
    assert!(shown.knows_tactics && shown.tactics);
    assert!(shown.dismiss);
    // Its own name and portrait as the view's looks give them (GAM-HER-006).
    let mut looked = view.clone();
    looked.hero_looks.heroes.push(OwnLook {
        hero: ranger,
        look: HeroLook {
            name: Some("Own".into()),
            portrait: Some(3),
        },
    });
    let own = screen_of(&looked, &manifest, ranger).unwrap();
    assert_eq!(
        (own.name.as_str(), own.portrait.as_str()),
        ("Own", "large 3")
    );
    assert_eq!(own.list[1], "small 3");
    // The Knight: no Tactics, the loose formation, the backpack's arrows off, first in the list.
    let first = screen_of(&view, &manifest, knight).unwrap();
    // Its flag on all the same (a new hero's).
    assert_eq!(
        (first.place, first.knows_tactics, first.tactics, first.tight),
        (Some(0), false, true, false)
    );
    assert!(!first.more);
}

#[test]
fn the_primary_skills_morale_and_luck_show_within_their_bounds() {
    let (mut view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let info = view.heroes.iter_mut().find(|h| h.id == ranger).unwrap();
    let facts = info.facts.as_mut().unwrap();
    (facts.primary, facts.morale, facts.luck) = ([0, 0, 0, 0], -5, 4);
    let low = screen_of(&view, &manifest, ranger).unwrap();
    assert_eq!((low.primary, low.morale, low.luck), ([0, 0, 1, 1], -3, 3));
    let info = view.heroes.iter_mut().find(|h| h.id == ranger).unwrap();
    info.facts.as_mut().unwrap().primary = [200, 99, 5, 100];
    let high = screen_of(&view, &manifest, ranger).unwrap();
    assert_eq!(high.primary, [99, 99, 5, 99]);
}

#[test]
fn a_worn_combination_locks_the_highest_empty_positions_of_its_parts_slots() {
    let (mut view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let core = rules().core();
    // The Angelic Alliance in the right hand (engine position 3): its parts' other slots (head,
    // neck, left hand, torso, feet) each lock one position; the helm already holds the head.
    let alliance = core.artifact_by_key("sod:angelic_alliance").unwrap().raw();
    let info = view.heroes.iter_mut().find(|h| h.id == ranger).unwrap();
    info.details.as_mut().unwrap().worn[3] = Some(Artifact {
        artifact: alliance,
        spell: None,
    });
    let shown = screen_of(&view, &manifest, ranger).unwrap();
    let lock = the_layout().lock;
    assert_eq!(shown.worn[3], Some(u32::from(alliance)));
    assert_eq!(shown.worn[0], Some(19));
    for p in [2, 4, 5, 8] {
        assert_eq!(shown.worn[p], Some(lock), "position {p}");
        // A locked position holds no artifact.
        assert_eq!(shown.artifacts[p], None, "position {p}");
    }
    assert_eq!(shown.artifacts[3], Some(u32::from(alliance)));
    // The rings, the misc positions and the other machines stay empty.
    for p in [1, 6, 7, 9, 10, 11, 12, 13, 14, 15, 17, 18] {
        assert_eq!(shown.worn[p], None, "position {p}");
    }
}

#[test]
fn dismiss_is_off_for_the_critical_hero_a_visitor_and_the_last_hero_without_a_town() {
    let (mut view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let knight = at(&view, 12, 10);
    let ty = view
        .heroes
        .iter()
        .find(|h| h.id == ranger)
        .unwrap()
        .hero_type;
    view.conditions.loss = Loss::Hero {
        hero_type: Some(ty),
    };
    assert!(!screen_of(&view, &manifest, ranger).unwrap().dismiss);
    assert!(screen_of(&view, &manifest, knight).unwrap().dismiss);
    view.conditions.loss = Loss::Hero { hero_type: None };
    assert!(screen_of(&view, &manifest, ranger).unwrap().dismiss);
    // A town's visitor (the host's to tell).
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, small) = portraits();
    let portraits = Portraits {
        large: &large,
        small: &small,
    };
    let visiting = hero::of(&sources, &view, ranger, (&the_layout(), portraits, true)).unwrap();
    assert!(!visiting.dismiss);
    // The player's one hero with no town; with a town again on.
    view.adventure.heroes.retain(|h| h.id != knight);
    let alone = screen_of(&view, &manifest, ranger).unwrap();
    assert!(!alone.dismiss);
    assert_eq!(alone.list.len(), 1);
    // A town of another game's made Red's (the map has none: the view's own shape is enough).
    let mut town = blank_town();
    town.owner = Some(view.adventure.viewer);
    view.towns.push(town);
    assert!(screen_of(&view, &manifest, ranger).unwrap().dismiss);
}

/// A town of the view's shape, taken from a game whose map has one.
fn blank_town() -> h3_protocol::wire::game::Town {
    let rules = rules();
    let text = r#"
size = 36
terrain = "grass"
towns = [{ at = [5, 5], faction = 0, owner = 1, buildings = "fort" }]
heroes = [{ at = [10, 10], class = 0 }, { at = [30, 30], owner = 1, class = 9 }]
view = [0, 0, 0]
"#;
    // The castle's template (the original's `Objects.txt` line, as `tests/engine.rs`' own).
    let castle = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                  001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";
    let templates = [writer::ObjectTemplate::from_objects_txt(castle).unwrap()];
    let (map, extras) = h3_map_view::situation::Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    let view = observe(&state, rules, Viewer::Player(PlayerId::new(1)));
    view.towns.into_iter().next().unwrap()
}

#[test]
fn an_own_garrison_hero_shows_its_screen_and_its_quick_view() {
    // E24 M7 T8 (R3-1): the town screen's upper portrait's hero, off the map in its town's
    // garrison (`Adventure::garrison_heroes`, in no list): its screen as on the map but for the
    // kingdom's list (the heroes on the map, the frame's row the first's) and its quick view;
    // none for one whose info the view lacks.
    let (view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let knight = at(&view, 12, 10);
    let mut held = view.clone();
    let index = (held.adventure.heroes.iter())
        .position(|h| h.id == ranger)
        .unwrap();
    let on_map = held.adventure.heroes.remove(index);
    held.hero_list.retain(|&h| h != ranger);
    let mut town = blank_town();
    (town.town, town.owner) = (7, Some(0));
    held.towns.push(town);
    held.adventure.garrison_heroes.push(GarrisonHero {
        town: 7,
        id: ranger,
        own: on_map.own.clone().unwrap(),
    });
    let shown = screen_of(&view, &manifest, ranger).unwrap();
    let garrisoned = screen_of(&held, &manifest, ranger).unwrap();
    assert_eq!(garrisoned.hero, ranger);
    assert_eq!(garrisoned.owner, shown.owner);
    assert_eq!(garrisoned.army, shown.army);
    assert_eq!(
        (garrisoned.primary, garrisoned.skills.clone()),
        (shown.primary, shown.skills)
    );
    assert_eq!(garrisoned.list.len(), 1);
    assert_eq!(garrisoned.place, None);
    let knight_s = screen_of(&held, &manifest, knight).unwrap();
    assert_eq!(knight_s.place, Some(0));
    // In no row: the list's frame hidden (E24 M7 T9: `hero_screen_refresh` 0x4E1BC5), and the list's
    // first row, which it lies on, takes the mouse (E24 L10: its state 2 removed too).
    let first = [hero::PLACE[0] + 611 + 24, hero::PLACE[1] + 87 + 16];
    let layout = the_layout();
    for (screen, hidden) in [(&garrisoned, true), (&knight_s, false)] {
        let laid = hero::layout(&layout, screen, (0, true), &catalogue());
        assert_eq!(laid.shown.state(LIST_FRAME).hidden, hidden);
        let taking = laid.dialog.item_at(first).map(|item| item.id());
        assert_eq!(taking, Some(if hidden { LIST } else { LIST_FRAME }));
    }
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, _) = portraits();
    assert_eq!(
        hero::quick(&sources, &held, ranger, &large),
        hero::quick(&sources, &view, ranger, &large)
    );
    assert!(hero::quick(&sources, &held, ranger, &large).is_some());
    let mut lost = held.clone();
    lost.heroes.retain(|h| h.id != ranger);
    assert_eq!(screen_of(&lost, &manifest, ranger), None);
    assert_eq!(hero::quick(&sources, &lost, ranger, &large), None);
}

/// The own hero `hero` of `view` as another player of its team is told it in a town, by the id `id`
/// of the hero type `ty` (`TownScreen::allies`): a garrison hero's.
fn told(view: &GameObservation, hero: u16, (id, ty): (u16, u16)) -> AllyHero {
    let info = view.heroes.iter().find(|h| h.id == hero).unwrap();
    let details = info.details.clone().unwrap();
    let on = view.adventure.heroes.iter().find(|h| h.id == hero).unwrap();
    AllyHero {
        hero: id,
        hero_type: ty,
        army: on.own.clone().unwrap().army,
        seen: AllySeen::Held {
            level: details.level,
            experience: details.experience,
            skills: details.skills,
            worn: details.worn,
            backpack: details.backpack,
            mana: details.mana,
            facts: info.facts.clone().unwrap(),
            formation: Formation::Tight,
            tactics: true,
            quests: vec![quest(7)],
        },
    }
}

/// A Quest Guard's quest to reach `level`.
fn quest(level: u32) -> QuestLogEntry {
    QuestLogEntry {
        object_type: 1,
        anchor: Pos {
            x: 0,
            y: 0,
            level: 0,
        },
        mission: QuestMission::Level { level },
        deadline: None,
        reward: None,
        variant: 0,
        seer: None,
        hero: None,
    }
}

#[test]
fn an_ally_s_garrison_hero_a_town_tells_shows_its_screen_a_visitor_none() {
    // E24 M7 T9 (design-m7 §7.93; `hero_screen_show` tests no owner): what a town's answer tells
    // of an ally's garrison hero laid into the view: its screen as its owner's but for the
    // viewer's own kingdom's list (the frame's row the first's), the crest its owner's; of an
    // ally's visitor its quick view alone, its own.
    let (view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let ally = at(&view, 14, 12);
    let hero_type = (view.heroes.iter().find(|h| h.id == ally))
        .unwrap()
        .hero_type;
    let own = screen_of(&view, &manifest, ranger).unwrap();
    let ally_hero = told(&view, ranger, (ally, hero_type));
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, _) = portraits();
    let quick = |view: &GameObservation| hero::quick(&sources, view, ally, &large);
    // Not told: nothing of it.
    assert_eq!(screen_of(&view, &manifest, ally), None);
    assert_eq!(quick(&view), None);
    // The garrison hero, on no map of the viewer's.
    let mut garrison = view.clone();
    garrison.adventure.heroes.retain(|h| h.id != ally);
    garrison.heroes.retain(|h| h.id != ally);
    let mut town = blank_town();
    (town.town, town.owner) = (7, Some(1));
    garrison.towns.push(town);
    played::lay_in(&mut garrison, 7, &ally_hero);
    // Its owner's quests, which its Quest Log opens (E24 L9, MCL-Q331 (b)).
    assert_eq!((view.quests.len(), &garrison.quests), (0, &vec![quest(7)]));
    let shown = screen_of(&garrison, &manifest, ally).unwrap();
    assert_eq!((shown.hero, shown.owner, shown.place), (ally, 1, None));
    assert_eq!(shown.list, own.list);
    assert_eq!((&shown.army, &shown.worn), (&own.army, &own.worn));
    assert_eq!((shown.primary, &shown.skills), (own.primary, &own.skills));
    assert_eq!((shown.mana, shown.experience), (own.mana, own.experience));
    assert!(shown.tight && shown.tactics);
    let held = quick(&garrison).unwrap();
    assert_eq!((held.owner, held.mana), (1, i32::from(own.mana[0])));
    assert_eq!(held.status.army[0].map(|s| s.count), Some(12));
    // The same hero told while it is on the map (the replay of `ally-garrison`: the harness writes
    // it into the town's record alone): the screen and the quick view its owner's too.
    let mut on_map = view.clone();
    played::lay_in(&mut on_map, 7, &ally_hero);
    assert_eq!(screen_of(&on_map, &manifest, ally).as_ref(), Some(&shown));
    assert_eq!(quick(&on_map).unwrap(), held);
    // The visitor: the quick view its own tells (a Disguise's stacks), its points there; no
    // screen, whatever its facts.
    let primary = [3, 1, 2, 200];
    let visitor = AllyHero {
        seen: AllySeen::Visitor {
            stacks: Vec::new(),
            book: true,
            screen: visitor_screen(),
        },
        ..ally_hero
    };
    let mut visited = view.clone();
    let info = visited.heroes.iter_mut().find(|h| h.id == ally).unwrap();
    info.quick = Some(HeroQuickView {
        level: 2,
        stacks: vec![GarrisonStack {
            creature: visitor.army[1].creature,
            count_word: Some(0),
            count: Some(0),
        }],
        facts: Some(QuickFacts {
            primary,
            mana: 7,
            morale: 5,
            luck: -4,
        }),
        army: None,
    });
    played::lay_in(&mut visited, 7, &visitor);
    assert_eq!(screen_of(&visited, &manifest, ally), None);
    let seen = quick(&visited).unwrap();
    assert_eq!((seen.owner, seen.mana), (1, 7));
    let shown = (seen.status.skills, seen.status.morale, seen.status.luck);
    assert_eq!(shown, ([3, 1, 2, i8::MAX], 3, -3));
    let stacks: Vec<i32> = (seen.status.army.iter().flatten())
        .map(|s| s.count)
        .collect();
    assert_eq!(stacks, [0]);
    // Its info lost: nothing.
    visited.heroes.retain(|h| h.id != ally);
    assert_eq!(quick(&visited), None);
}

#[test]
fn a_hero_pressed_on_the_map_shows_what_the_engine_tells_of_it() {
    // E24 M6 T9 (design-m6 §6.58): Blue's hero at the engine's level 1, its stacks by their words'
    // first counts; at level 2 the counts and the facts, the morale and luck held to −3 to 3; an
    // own hero whole; none for one the view lacks, off the map or told nothing of.
    let (view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, _) = portraits();
    let index = |view: &GameObservation, id: u16| {
        let info = view.heroes.iter().find(|h| h.id == id).unwrap();
        u8::try_from(info.hero_type).unwrap()
    };
    let (ranger, blue) = (at(&view, 10, 10), at(&view, 14, 12));
    let blues = index(&view, blue);
    let quick = |view: &GameObservation| hero::glanced(&sources, view, blues, &large);
    let info = |view: &mut GameObservation, change: &dyn Fn(&mut HeroQuickView)| {
        let hero = view.heroes.iter_mut().find(|h| h.id == blue).unwrap();
        change(hero.quick.as_mut().unwrap());
    };
    let stacks = |quick: &hero::Quick| {
        let army = quick.status.army.iter().flatten();
        army.map(|s| (s.creature, s.count)).collect::<Vec<_>>()
    };
    let one = quick(&view).unwrap();
    assert_eq!((one.level, one.owner), (1, 1));
    assert!(!stacks(&one).is_empty());
    let mut told = view.clone();
    let stack = |count_word, count| GarrisonStack {
        creature: 0,
        count_word,
        count,
    };
    info(&mut told, &|q| {
        q.stacks = vec![stack(Some(2), None), stack(None, None)];
    });
    assert_eq!(stacks(&quick(&told).unwrap()), [(0, 10), (0, 0)]);
    info(&mut told, &|q| {
        q.level = 2;
        q.stacks = vec![stack(Some(2), Some(12))];
        q.facts = Some(QuickFacts {
            primary: [1, 2, 3, 200],
            mana: 30,
            morale: 5,
            luck: -9,
        });
    });
    let two = quick(&told).unwrap();
    assert_eq!((two.level, two.mana, stacks(&two)), (2, 30, vec![(0, 12)]));
    assert_eq!(two.status.skills, [1, 2, 3, 127]);
    assert_eq!((two.status.morale, two.status.luck), (3, -3));
    info(&mut told, &|q| q.level = 0);
    assert_eq!(quick(&told), None);
    let own = hero::glanced(&sources, &view, index(&view, ranger), &large);
    assert_eq!(own, hero::quick(&sources, &view, ranger, &large));
    assert!(own.is_some_and(|q| q.level == 2));
    // None: no hero of the type, one off the map, no portrait, nothing told of another's.
    assert_eq!(hero::glanced(&sources, &view, 250, &large), None);
    assert_eq!(hero::glanced(&sources, &view, blues, &[]), None);
    let mut off = view.clone();
    off.adventure.heroes.retain(|h| h.id != blue);
    assert_eq!(quick(&off), None);
    let mut untold = view.clone();
    let hero = untold.heroes.iter_mut().find(|h| h.id == blue).unwrap();
    hero.quick = None;
    assert_eq!(quick(&untold), None);
}

#[test]
fn an_own_heros_quick_view_under_disguise_is_its_foes() {
    // MCL-Q291 (a): below Expert every stack its army's most valuable type (the Archers beside the
    // Pikemen), from Advanced without its count; at Expert the most valuable of its owner's
    // faction, told by the view (Rampart's the Gold Dragon, Castle's the Archangel).
    let (view, manifest) = game();
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, _) = portraits();
    let ranger = at(&view, 10, 10);
    let castle = rules().core().faction_by_key("base:castle").unwrap().raw();
    let rampart = rules().core().faction_by_key("base:rampart").unwrap().raw();
    for (level, faction, army) in [
        (None, castle, [(0, 12), (2, 1)]),
        (Some(0), castle, [(2, 12), (2, 1)]),
        (Some(1), castle, [(2, 12), (2, 1)]),
        (Some(2), castle, [(2, 0), (2, 0)]),
        (Some(3), castle, [(13, 0), (13, 0)]),
        (Some(3), rampart, [(27, 0), (27, 0)]),
    ] {
        let mut disguised = view.clone();
        let viewer = usize::from(disguised.viewer);
        disguised.players[viewer].faction = Some(faction);
        let mut heroes = disguised.adventure.heroes.iter_mut();
        let hero = heroes.find(|h| h.id == ranger).unwrap();
        hero.own.as_mut().unwrap().spells.disguise = level;
        let quick = hero::quick(&sources, &disguised, ranger, &large).unwrap();
        let shown = quick.status.army.iter().flatten();
        let shown: Vec<_> = shown.map(|s| (s.creature, s.count)).collect();
        assert_eq!(shown, army, "{level:?}");
    }
}

#[test]
fn the_kingdom_lists_the_heroes_the_view_lists_first() {
    let (mut view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let knight = at(&view, 12, 10);
    // The Ranger listed first, the Knight the list lacks after it.
    view.hero_list = vec![ranger];
    let shown = screen_of(&view, &manifest, ranger).unwrap();
    assert_eq!(shown.place, Some(0));
    assert_eq!(screen_of(&view, &manifest, knight).unwrap().place, Some(1));
    // The list's rows by place (E24 M6 T3c1b), none past it.
    assert_eq!(hero::listed(&view, 0), Some(ranger));
    assert_eq!(hero::listed(&view, 1), Some(knight));
    assert_eq!(hero::listed(&view, 2), None);
    // By its record's index, its type (E24 M8 T9, R4-6), whatever its place.
    let kind = |id: u16| {
        let info = view.heroes.iter().find(|h| h.id == id).unwrap();
        u8::try_from(info.hero_type).unwrap()
    };
    assert_eq!(hero::of_type(&view, kind(knight)), Some(knight));
    assert_eq!(hero::of_type(&view, kind(ranger)), Some(ranger));
    assert_eq!(hero::of_type(&view, 255), None);
    // A map hero the view's infos lack is not listed.
    view.heroes.retain(|h| h.id != knight);
    assert_eq!(screen_of(&view, &manifest, ranger).unwrap().list.len(), 1);
    assert_eq!(screen_of(&view, &manifest, knight), None);
}

#[test]
fn it_refuses_what_it_cannot_show() {
    let (view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let blue = view
        .adventure
        .heroes
        .iter()
        .find(|h| h.owner != view.adventure.viewer)
        .unwrap()
        .id;
    assert_eq!(screen_of(&view, &manifest, blue), None);
    assert_eq!(screen_of(&view, &manifest, 999), None);
    let with = |change: &dyn Fn(&mut GameObservation)| {
        let mut changed = view.clone();
        change(&mut changed);
        screen_of(&changed, &manifest, ranger)
    };
    let hero = |v: &mut GameObservation| v.heroes.iter().position(|h| h.id == ranger).unwrap();
    let map_hero = |v: &mut GameObservation| {
        v.adventure
            .heroes
            .iter()
            .position(|h| h.id == ranger)
            .unwrap()
    };
    assert_eq!(
        with(&|v| {
            let i = map_hero(v);
            v.adventure.heroes[i].own = None;
        }),
        None
    );
    assert_eq!(
        with(&|v| {
            let i = hero(v);
            v.heroes[i].details = None;
        }),
        None
    );
    assert_eq!(
        with(&|v| {
            let i = hero(v);
            v.heroes[i].facts = None;
        }),
        None
    );
    // A stack the tables lack, a slot past the army's.
    assert_eq!(
        with(&|v| {
            let i = map_hero(v);
            let own = v.adventure.heroes[i].own.as_mut().unwrap();
            own.army.push(ArmyStack {
                slot: 4,
                creature: 9999,
                count: 1,
            });
        }),
        None
    );
    assert_eq!(
        with(&|v| {
            let i = map_hero(v);
            let own = v.adventure.heroes[i].own.as_mut().unwrap();
            own.army[0].slot = 9;
        }),
        None
    );
    // A creature whose key the client's tables lack.
    let mut unknown = manifest.clone();
    unknown.keys.creatures[0] = "base:nobody".into();
    assert_eq!(screen_of(&view, &unknown, ranger), None);
    // An owner the view's players lack.
    assert_eq!(
        with(&|v| {
            for h in &mut v.adventure.heroes {
                if h.owner == v.adventure.viewer {
                    h.owner = 7;
                }
            }
            v.adventure.viewer = 7;
        }),
        None
    );
    // A hero type the rules lack, though its portraits exist (the tables are long enough).
    assert_eq!(
        with(&|v| {
            let i = hero(v);
            v.heroes[i].hero_type = 9999;
        }),
        None
    );
    // A portrait the tables lack: the list's and the large one.
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, small) = portraits();
    let layout = the_layout();
    for (l, s) in [(&large[..], &[][..]), (&[][..], &small[..])] {
        let portraits = Portraits { large: l, small: s };
        assert_eq!(
            hero::of(&sources, &view, ranger, (&layout, portraits, false)),
            None
        );
    }
    // A position whose slot the rules lack, or whose rank is past the slot's count.
    let portraits = Portraits {
        large: &large,
        small: &small,
    };
    for position in [("base:nowhere", 0), ("base:head", 1)] {
        let mut wrong = layout.clone();
        wrong.positions[0] = (position.0.into(), position.1);
        assert_eq!(
            hero::of(&sources, &view, ranger, (&wrong, portraits, false)),
            None
        );
    }
}

/// A screen of our own: three stacks, two skills, two worn, three in the backpack.
fn a_screen() -> Screen {
    let mut army = [None; hero::SLOTS];
    army[0] = Some((0, 12));
    army[3] = Some((14, 2));
    let mut names: [Option<String>; hero::SLOTS] = Default::default();
    names[0] = Some("Pikeman".into());
    names[3] = Some("Wood Elf".into());
    let mut worn = [None; hero::POSITIONS];
    worn[0] = Some(19);
    worn[18] = Some(74);
    // A spell book at the book's position (17), a lock at the neck's (2).
    let mut artifacts = worn;
    worn[17] = Some(0);
    artifacts[17] = Some(0);
    worn[2] = Some(145);
    Screen {
        hero: 4,
        owner: 2,
        name: "Name".into(),
        class: "Ranger".into(),
        level: "Level 3 Ranger".into(),
        portrait: "HPL016Rn.pcx".into(),
        list: vec!["one".into(), "two".into()],
        place: Some(1),
        primary: [1, 2, 3, 4],
        morale: -3,
        luck: 2,
        morale_list: HeroList {
            total: -4,
            ..HeroList::default()
        },
        luck_list: HeroList {
            total: 2,
            artifacts: vec![46],
            skill: 1,
            grail: None,
        },
        specialty: 16,
        specialty_name: "Elves".into(),
        experience: 1234,
        level_number: 3,
        next_level: 2500,
        mana: [5, 20],
        skills: vec![Skill {
            skill: 2,
            mastery: 1,
            frame: 9,
            level: "Basic".into(),
            name: "Logistics".into(),
        }],
        army,
        names: names.clone(),
        worn,
        artifacts,
        backpack: vec![7, 13, 25],
        more: false,
        tight: true,
        knows_tactics: false,
        tactics: true,
        dismiss: false,
        biography: None,
        map_biography: None,
        scrolls: [None; hero::POSITIONS],
        backpack_scrolls: vec![None; 3],
        asks: [None; hero::POSITIONS],
        quick: Vec::new(),
        plurals: names.clone().map(|n| n.map(|n| format!("{n}s"))),
        heroes: vec![3, 4],
        positions: core::array::from_fn(|p| u16::try_from(p).unwrap()),
        carried: 3,
        lit: [false; hero::POSITIONS],
        lifts: [None; hero::POSITIONS],
        refusal: None,
        dropped: [None; hero::POSITIONS],
        waiting: false,
    }
}

#[test]
fn the_items_are_the_executables_in_its_order_with_the_refresh_s_states() {
    let screen = a_screen();
    let layout = the_layout();
    let box_ = hero::layout(&layout, &screen, (3, true), &catalogue());
    let ids: Vec<u16> = box_.dialog.items.iter().map(Item::id).collect();
    assert_eq!(ids.len(), 138);
    assert_eq!(&ids[..4], [0, 1, 140, 45]);
    assert_eq!(ids.last(), Some(&TACTICS));
    assert_eq!(box_.dialog.place, hero::PLACE);
    assert_eq!(box_.dialog.shadow, Some(hero::SIZE));
    let shown = &box_.shown;
    assert_eq!(shown.players[&0], 3);
    assert_eq!(shown.texts[&hero::NAME], "Name");
    assert_eq!(shown.texts[&hero::LABELS], "hero-screen 0");
    assert_eq!(shown.texts[&hero::PRIMARY], "1");
    assert_eq!(shown.texts[&hero::MANA_TEXT], "5/20");
    assert_eq!(shown.texts[&hero::EXPERIENCE], "1234");
    assert_eq!(shown.pictures[&PORTRAIT], "HPL016Rn.pcx");
    assert_eq!(shown.pictures[&LIST], "one");
    assert_eq!(shown.pictures[&(LIST + 1)], "two");
    assert!(shown.state(LIST + 2).hidden && shown.state(LIST + 7).hidden);
    assert_eq!(shown.frames[&MORALE], 0);
    assert_eq!(shown.frames[&hero::LUCK], 5);
    assert_eq!(shown.frames[&hero::CREST], 2);
    assert_eq!(shown.frames[&hero::SPECIALTY_ICON], 16);
    assert_eq!(shown.frames[&ARMY], 2);
    assert_eq!(shown.texts[&COUNTS], "12");
    assert_eq!(shown.frames[&(ARMY + 3)], 16);
    assert!(shown.state(ARMY + 1).hidden && shown.state(COUNTS + 1).hidden);
    assert!((0..7).all(|s| shown.state(FRAMES + s).hidden));
    assert_eq!(shown.frames[&SKILLS], 9);
    assert!(shown.state(SKILLS + 1).hidden);
    assert_eq!(shown.frames[&WORN], 19);
    assert_eq!(shown.frames[&(WORN + 18)], 74);
    assert!(shown.state(WORN + 1).hidden);
    assert!((0..19).all(|p| shown.state(UNDER + p).hidden));
    assert_eq!(shown.frames[&BACKPACK], 7);
    assert!(shown.state(BACKPACK + 3).hidden);
    assert!(shown.state(LEFT).disabled && shown.state(RIGHT).disabled);
    assert!(shown.state(SPLIT).disabled && shown.state(DISMISS).disabled);
    assert!(shown.state(TIGHT).selected && !shown.state(LOOSE).selected);
    assert!(shown.state(TACTICS).disabled && !shown.state(TACTICS).selected);
    // The list's frame over the shown hero's row.
    let frame = box_.dialog.items.iter().find(|i| i.id() == LIST_FRAME);
    assert!(matches!(frame, Some(Item::Picture(p)) if p.at == [611, 87 + 54]));
    // Before SoD: the other background, no fifth misc position (items 20 and 39).
    let mut other = a_screen();
    (other.more, other.tight, other.knows_tactics, other.dismiss) = (true, false, true, true);
    let before = hero::layout(&layout, &other, (0, false), &catalogue());
    let ids: Vec<u16> = before.dialog.items.iter().map(Item::id).collect();
    assert_eq!(ids.len(), 136);
    assert!(!ids.contains(&(WORN + 18)) && !ids.contains(&(UNDER + 18)));
    assert!(
        matches!(&before.dialog.items[0], Item::Picture(p) if p.picture == layout.picture_before)
    );
    let shown = &before.shown;
    assert!(!shown.state(LEFT).disabled && !shown.state(DISMISS).disabled);
    assert!(shown.state(LOOSE).selected && shown.state(TACTICS).selected);
    assert!(!shown.state(TACTICS).disabled);
}

#[test]
fn the_status_line_names_each_item_as_the_hover_does() {
    let texts = catalogue();
    let mut screen = a_screen();
    let hint = |screen: &Screen, id: u16| hero::hint(screen, Some(id), &texts);
    assert_eq!(hero::hint(&screen, None, &texts), "");
    // Worn: an artifact, the Spell Book, a locked position and an empty one.
    assert_eq!(hint(&screen, WORN), "artifact artifact 19");
    assert_eq!(hint(&screen, WORN + 17), "spells");
    assert_eq!(hint(&screen, WORN + 2), "empty");
    assert_eq!(hint(&screen, WORN + 1), "empty");
    assert_eq!(hint(&screen, BACKPACK + 1), "artifact artifact 13");
    assert_eq!(hint(&screen, BACKPACK + 3), "empty");
    assert_eq!(hint(&screen, PORTRAIT), "Name the Ranger");
    assert_eq!(
        hint(&screen, hero::PRIMARY_ICONS + 2),
        "primary primary-skill 2"
    );
    // The army with nothing selected: a stack's singular name, an empty slot's text.
    assert_eq!(hint(&screen, FRAMES), "select Pikeman");
    assert_eq!(hint(&screen, FRAMES + 1), "empty");
    assert_eq!(hint(&screen, FRAMES + 3), "select Wood Elf");
    // A secondary skill's three items; a place past the hero's skills nothing.
    for id in [SKILLS, hero::SKILL_NAMES, hero::SKILL_LEVELS] {
        assert_eq!(hint(&screen, id), "skill Basic Logistics");
        assert_eq!(hint(&screen, id + 1), "");
    }
    for (ids, text) in [
        (
            [hero::LABELS + 4, hero::SPECIALTY_ICON, hero::SPECIALTY],
            "specialty",
        ),
        (
            [hero::LABELS + 5, hero::EXPERIENCE, hero::EXPERIENCE_ICON],
            "experience",
        ),
        ([hero::LABELS + 6, hero::MANA_TEXT, hero::MANA_ICON], "mana"),
    ] {
        for id in ids {
            assert_eq!(hint(&screen, id), text, "item {id}");
        }
    }
    // Morale and luck by the sign of the value shown.
    assert_eq!(
        (hint(&screen, MORALE), hint(&screen, hero::LUCK)),
        ("morale bad".into(), "luck good".into())
    );
    (screen.morale, screen.luck) = (0, -1);
    assert_eq!(
        (hint(&screen, MORALE), hint(&screen, hero::LUCK)),
        ("morale neutral".into(), "luck bad".into())
    );
    (screen.morale, screen.luck) = (2, 0);
    assert_eq!(
        (hint(&screen, MORALE), hint(&screen, hero::LUCK)),
        ("morale good".into(), "luck neutral".into())
    );
    // The buttons: Tactics by its flag.
    assert_eq!(hint(&screen, LOOSE), "loose");
    assert_eq!(hint(&screen, TIGHT), "tight");
    // Tactics by its flag alone, the skill known or not.
    assert_eq!(hint(&screen, TACTICS), "tactics on");
    screen.tactics = false;
    assert_eq!(hint(&screen, TACTICS), "tactics off");
    screen.knows_tactics = true;
    assert_eq!(hint(&screen, TACTICS), "tactics off");
    assert_eq!(hint(&screen, SPLIT), "split creatures");
    assert_eq!(hint(&screen, hero::QUESTS), "quests");
    assert_eq!(hint(&screen, DISMISS), "dismiss Name the Ranger");
    assert_eq!(hint(&screen, hero::EXIT), "exit");
    // Any other item: nothing.
    for id in [
        hero::BACKGROUND,
        hero::NAME,
        hero::LEVEL_LINE,
        hero::LABELS,
        hero::LABELS + 7,
        hero::LABELS + 8,
        hero::PRIMARY,
        ARMY,
        COUNTS,
        UNDER,
        LEFT,
        RIGHT,
        LIST,
        LIST_FRAME,
        hero::CREST,
        hero::STATUS,
        hero::STATUS_BACK,
    ] {
        assert_eq!(hint(&screen, id), "", "item {id}");
    }
}

#[test]
fn a_mouse_move_over_another_item_writes_its_text() {
    let texts = catalogue();
    let screen = a_screen();
    let window = hero::layout(&the_layout(), &screen, (0, true), &texts);
    let mut open = hero::Open::new(window, screen, Memory::new(Bugs::Original));
    let [x, y] = hero::PLACE;
    let at = |dx: i32, dy: i32| [x + dx, y + dy];
    assert_eq!(open.status(), "");
    // The first army slot: its hidden selection frame takes the mouse.
    assert_eq!(open.item_at(at(20, 490)), Some(FRAMES));
    assert!(open.moved(at(20, 490), &texts));
    assert_eq!(open.status(), "select Pikeman");
    // Over the same item again: nothing.
    assert!(!open.moved(at(21, 491), &texts));
    // An empty worn position (the shoulders', hidden) takes it too.
    assert_eq!(open.item_at(at(510, 240)), Some(WORN + 1));
    assert!(open.moved(at(510, 240), &texts));
    assert_eq!(open.status(), "empty");
    // The disabled Dismiss too.
    assert_eq!(open.item_at(at(460, 440)), Some(DISMISS));
    assert!(open.moved(at(460, 440), &texts));
    assert_eq!(open.status(), "dismiss Name the Ranger");
    // The background: nothing.
    assert_eq!(open.item_at(at(300, 10)), Some(hero::BACKGROUND));
    assert!(open.moved(at(300, 10), &texts));
    assert_eq!(open.status(), "");
    assert!(open.moved(at(20, 490), &texts));
    // Off the screen: no item, nothing.
    assert_eq!(open.item_at(at(-1, 0)), None);
    assert!(open.moved(at(-1, 0), &texts));
    assert_eq!(open.window.message.shown.texts[&hero::STATUS], "");
    assert!(!open.moved(at(700, 0), &texts));
}

#[test]
fn a_press_shows_the_items_box() {
    // E24 M6 T3b2b1 (design §6.8): the box of a press on an item, the left button's and the right
    // button's alike.
    let texts = catalogue();
    let mut screen = a_screen();
    let told = |screen: &Screen, id: u16| hero::told(screen, id, &texts);
    let plain = |text: &str| Some(Told::plain(text.into()));
    // A primary skill: its description, its picture captioned by the value shown, at y 28.
    for (k, text) in ["attack's", "defense's", "power's", "knowledge's"]
        .into_iter()
        .enumerate()
    {
        let id = hero::PRIMARY_ICONS + u16::try_from(k).unwrap();
        let n = i32::try_from(k).unwrap();
        assert_eq!(
            told(&screen, id),
            Some(Told {
                text: text.into(),
                picture: Some((31 + u32::try_from(k).unwrap(), (n + 1) | 0x1_0000)),
                top: Some(hero::BOX_TOP),
                asks: false,
            })
        );
    }
    // The specialty's three items, the experience's and the spell points'.
    for id in [hero::LABELS + 4, hero::SPECIALTY_ICON, hero::SPECIALTY] {
        assert_eq!(told(&screen, id), plain("elves' text"), "item {id}");
    }
    for id in [hero::LABELS + 5, hero::EXPERIENCE, hero::EXPERIENCE_ICON] {
        assert_eq!(
            told(&screen, id),
            plain("level 3, next 2500, now 1234"),
            "item {id}"
        );
    }
    for id in [hero::LABELS + 6, hero::MANA_TEXT, hero::MANA_ICON] {
        assert_eq!(told(&screen, id), plain("Name: 5 of 20"), "item {id}");
    }
    // Morale and luck: the hero's lists under the header by the sign shown, the sign's picture.
    let boxed = |text: &str, kind| {
        Some(Told {
            text: text.into(),
            picture: Some((kind, 0)),
            top: Some(hero::BOX_TOP),
            asks: false,
        })
    };
    assert_eq!(told(&screen, MORALE), boxed("B|-temp -4", 16));
    assert_eq!(told(&screen, hero::LUCK), boxed("g|-clover-l1", 11));
    (screen.morale, screen.luck) = (0, 1);
    screen.morale_list = HeroList::default();
    assert_eq!(told(&screen, MORALE), boxed("N|-none", 15));
    (screen.morale, screen.luck) = (1, -1);
    assert_eq!(told(&screen, MORALE), boxed("G|-none", 14));
    assert_eq!(told(&screen, hero::LUCK), boxed("b|-clover-l1", 13));
    (screen.morale, screen.luck) = (0, 0);
    assert_eq!(told(&screen, hero::LUCK), boxed("n|-clover-l1", 12));
    // A secondary skill's three items: its description at its level, its picture; a place past
    // the hero's skills nothing.
    let skill = |text: &str, subtype| {
        Some(Told {
            text: text.into(),
            picture: Some((20, subtype)),
            top: None,
            asks: false,
        })
    };
    for id in [SKILLS, hero::SKILL_NAMES, hero::SKILL_LEVELS] {
        assert_eq!(told(&screen, id), skill("basic logistics", 9), "item {id}");
        assert_eq!(told(&screen, id + 1), None);
    }
    // The picture 3 × the skill + the level + 2.
    screen.skills[0].mastery = 2;
    assert_eq!(told(&screen, SKILLS), skill("advanced logistics", 10));
    screen.skills[0].mastery = 3;
    assert_eq!(told(&screen, SKILLS), skill("expert logistics", 11));
    // A level the rules do not know: none.
    screen.skills[0].mastery = 0;
    assert_eq!(told(&screen, SKILLS), None);
    // Any other item: none here (the artifacts, the army, the buttons: one button's, `pressed`'s,
    // T3b2b2, and T3c's).
    for id in [
        hero::BACKGROUND,
        WORN,
        BACKPACK,
        FRAMES,
        hero::PRIMARY,
        LOOSE,
        DISMISS,
        hero::EXIT,
        LIST,
    ] {
        assert_eq!(told(&screen, id), None, "item {id}");
    }
}

#[test]
fn a_press_tells_the_box_and_the_next_move_writes_the_line_again() {
    let texts = catalogue();
    let screen = a_screen();
    let window = hero::layout(&the_layout(), &screen, (0, true), &texts);
    let mut open = hero::Open::new(window, screen, Memory::new(Bugs::Original));
    let [x, y] = hero::PLACE;
    let at = |dx: i32, dy: i32| [x + dx, y + dy];
    // Attack's picture at (32, 111).
    assert!(open.moved(at(50, 130), &texts));
    assert_eq!(open.status(), "primary primary-skill 0");
    let Answer::Open(Opening::Told(told, Style::Ok)) =
        open.press(at(50, 130), (false, false), &texts)
    else {
        panic!("no box");
    };
    assert_eq!(told.text, "attack's");
    // The press made the next move over the same item write its text again.
    assert!(open.moved(at(51, 131), &texts));
    assert!(!open.moved(at(52, 131), &texts));
    // Over an item without a box, or off the screen: none.
    assert_eq!(
        open.press(at(300, 10), (true, false), &texts),
        Answer::Nothing
    );
    assert_eq!(
        open.press(at(-1, 0), (false, false), &texts),
        Answer::Nothing
    );
}

#[test]
fn a_press_of_either_button_on_the_portrait_shows_the_biography() {
    // E24 M6 T3b2b2 (design §6.9: 0x4DD660): the type's biography when the hero's name is its
    // type's, else the hero's name.
    let texts = catalogue();
    let mut screen = a_screen();
    screen.biography = Some(4);
    let bio = Some(Told::plain("bio of 4".into()));
    assert_eq!(hero::told(&screen, PORTRAIT, &texts), bio);
    for right in [false, true] {
        assert_eq!(
            hero::pressed(&screen, PORTRAIT, right, &texts),
            bio.clone().map(Pressed::Told)
        );
    }
    screen.biography = Some(99);
    assert_eq!(
        hero::told(&screen, PORTRAIT, &texts),
        Some(Told::plain(String::new()))
    );
    screen.biography = None;
    assert_eq!(
        hero::told(&screen, PORTRAIT, &texts),
        Some(Told::plain("Name".into()))
    );
    // E24 L5 (0x4DD672): the map's own before either, an empty one an empty box.
    for (type_s, text) in [(Some(4), "the map's"), (None, "the map's"), (Some(4), "")] {
        screen.biography = type_s;
        screen.map_biography = Some(text.to_string());
        assert_eq!(
            hero::told(&screen, PORTRAIT, &texts),
            Some(Told::plain(text.into()))
        );
    }
}

#[test]
fn a_press_of_one_button_shows_the_things() {
    // E24 M6 T3b2b2 (design §6.9): the artifacts', the army's, the list's and the buttons' presses.
    let texts = catalogue();
    let mut screen = a_screen();
    screen.artifacts[16] = Some(3);
    screen.worn[16] = Some(3);
    screen.artifacts[9] = Some(1);
    screen.scrolls[9] = Some(15);
    screen.backpack = vec![7, 1, 25];
    screen.backpack_scrolls = vec![None, Some(16), None];
    let press = |screen: &Screen, id: u16, right: bool| hero::pressed(screen, id, right, &texts);
    let boxed = |text: &str, picture, top, asks| {
        Some(Pressed::Told(Told {
            text: text.into(),
            picture,
            top,
            asks,
        }))
    };
    let top = Some(hero::BOX_TOP);
    // The left button: the Catapult's box with its picture; the book and any other none (T5, T3c).
    assert_eq!(
        press(&screen, WORN + 16, false),
        boxed("equip it", Some((8, 3)), None, false)
    );
    for p in [0, 17, 18] {
        assert_eq!(press(&screen, WORN + p, false), None, "position {p}");
    }
    // The right button: the artifact's box at y 28; a scroll's with its spell's name and picture;
    // a locked or empty position none.
    assert_eq!(
        press(&screen, WORN, true),
        boxed("helm's", None, top, false)
    );
    assert_eq!(
        press(&screen, WORN + 9, true),
        boxed("holds spell 15 here", Some((9, 15)), top, false)
    );
    for p in [1, 2] {
        assert_eq!(press(&screen, WORN + p, true), None, "position {p}");
    }
    // SoD's questions: the description, a paragraph's break and the question in a yes/no box.
    screen.asks[0] = Some(Ask::Disassemble);
    assert_eq!(
        press(&screen, WORN, true),
        boxed("helm's\n\napart?", None, top, true)
    );
    screen.asks[0] = Some(Ask::Assemble(136));
    assert_eq!(
        press(&screen, WORN, true),
        boxed("helm's\n\nmake artifact 136?", Some((8, 136)), top, true)
    );
    // The backpack: the right button's box, a scroll's spell; the left none; a place past it none.
    assert_eq!(
        press(&screen, BACKPACK, true),
        boxed("seven's", None, top, false)
    );
    assert_eq!(
        press(&screen, BACKPACK + 1, true),
        boxed("holds spell 16 here", Some((9, 16)), top, false)
    );
    assert_eq!(press(&screen, BACKPACK, false), None);
    assert_eq!(press(&screen, BACKPACK + 3, true), None);
    // The army: a stack's creature dialog held by the right button; an empty slot or the left
    // button none.
    assert_eq!(press(&screen, FRAMES, true), Some(Pressed::Creature(0)));
    assert_eq!(press(&screen, FRAMES + 3, true), Some(Pressed::Creature(3)));
    assert_eq!(press(&screen, FRAMES + 1, true), None);
    assert_eq!(press(&screen, FRAMES, false), None);
    // The list: a listed hero's quick view by the right button; a row past them or the left none.
    screen.quick = (0..2).map(|_| quick()).collect();
    assert_eq!(press(&screen, LIST + 1, true), Some(Pressed::Quick(1)));
    // What the quick view shows: the status window's hero's parts in the owner's colours.
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let art = h3_map_view::tables::parse(&text)
        .unwrap()
        .map
        .unwrap()
        .status;
    let shown = hero::quick_view(&art, &screen.quick[1], &texts);
    assert_eq!(shown.pictures[&2001], "large 4");
    assert_eq!(shown.players[&2000], 0);
    assert_eq!(press(&screen, LIST + 2, true), None);
    assert_eq!(press(&screen, LIST, false), None);
    // The buttons' texts by the right button, a disabled one's too; the left none, Exit none.
    for (id, text) in [
        (hero::QUESTS, "quests'"),
        (DISMISS, "dismiss'"),
        (LOOSE, "loose'"),
        (TIGHT, "tight'"),
        (TACTICS, "tactics'"),
        (SPLIT, "split'"),
    ] {
        assert_eq!(press(&screen, id, true), boxed(text, None, None, false));
        assert_eq!(press(&screen, id, false), None);
    }
    assert_eq!(press(&screen, hero::EXIT, true), None);
    // Either button's boxes stay [`hero::told`]'s.
    assert_eq!(
        press(&screen, hero::MANA_ICON, true),
        Some(Pressed::Told(Told::plain("Name: 5 of 20".into())))
    );
}

/// A quick view of our own.
fn quick() -> hero::Quick {
    hero::Quick {
        status: h3_map_view::live::HeroStatus {
            hero: 4,
            own_name: false,
            skills: [1, 2, 3, 4],
            morale: 0,
            luck: 0,
            army: [None; 7],
            mana: None,
        },
        portrait: "large 4".into(),
        name: "hero 4".into(),
        mana: 3,
        owner: 0,
        level: 2,
    }
}

#[test]
fn an_artifact_s_text_names_a_scroll_s_spell() {
    // `artifact_description_text` 0x4DB3E0: a scroll's first `[...]` its spell's name.
    let texts = catalogue();
    assert_eq!(hero::artifact_text(&texts, 19, Some(15)), "helm's");
    assert_eq!(
        hero::artifact_text(&texts, 1, Some(15)),
        "holds spell 15 here"
    );
    assert_eq!(hero::artifact_text(&texts, 1, None), "holds  here");
    let alone = |text: &str| Catalogue {
        packs: vec![
            Pack::from_json(
                "en",
                &format!(
                    r#"{{ "artifact-text": {{ "1": "{text}" }}, "spell": {{ "2": "Bless" }} }}"#
                ),
            )
            .unwrap(),
        ],
    };
    // No `[`: as it is; a `[` without its `]`: the rest dropped.
    assert_eq!(hero::artifact_text(&alone("plain"), 1, Some(2)), "plain");
    assert_eq!(
        hero::artifact_text(&alone("cut [here"), 1, Some(2)),
        "cut Bless"
    );
    // Not a scroll: no picture, whatever the spell.
    assert_eq!(hero::artifact_box(&texts, 7, Some(2)).picture, None);
}

/// The original number of the artifact keyed `key`.
fn artifact_number(key: &str) -> u32 {
    let at = rules()
        .core()
        .artifacts()
        .iter()
        .position(|a| a.key.as_str() == key)
        .unwrap();
    u32::try_from(at).unwrap()
}

#[test]
fn the_screen_tells_the_biography_scrolls_questions_and_quick_views() {
    // E24 M6 T3b2b2 (design §6.9).
    let (view, manifest) = game();
    let ranger = at(&view, 10, 10);
    let knight = at(&view, 12, 10);
    let shown = screen_of(&view, &manifest, ranger).unwrap();
    let info = view.heroes.iter().find(|h| h.id == ranger).unwrap().clone();
    let ty = info.hero_type;
    // Unnamed: the type's biography; renamed, the name; a name the type's own, the biography.
    assert_eq!(shown.biography, Some(ty));
    let named = |name: &str| {
        let mut looked = view.clone();
        looked.hero_looks.heroes.push(OwnLook {
            hero: ranger,
            look: HeroLook {
                name: Some(name.into()),
                portrait: None,
            },
        });
        screen_of(&looked, &manifest, ranger).unwrap().biography
    };
    assert_eq!(named("Own"), None);
    assert_eq!(named(&format!("hero {ty}")), Some(ty));
    // No scrolls, no questions (a helm and the Catapult).
    assert_eq!(shown.scrolls, [None; hero::POSITIONS]);
    assert_eq!(shown.backpack_scrolls, [None; 5]);
    assert_eq!(shown.asks, [None; hero::POSITIONS]);
    // A scroll worn in the helm's place and one carried first: their spells.
    let mut scrolled = view.clone();
    let i = scrolled.heroes.iter().position(|h| h.id == ranger).unwrap();
    let details = scrolled.heroes[i].details.as_mut().unwrap();
    for a in details.worn.iter_mut().flatten() {
        if a.artifact == 19 {
            *a = Artifact {
                artifact: 1,
                spell: Some(15),
            };
        }
    }
    details.backpack[0] = Artifact {
        artifact: 1,
        spell: Some(61),
    };
    // By the original's numbers (Blind's 62: E24 M6 T9).
    let scrolls = screen_of(&scrolled, &manifest, ranger).unwrap();
    assert_eq!(scrolls.scrolls[0], Some(15));
    assert_eq!(scrolls.backpack_scrolls[..2], [Some(62), None]);
    // An artifact the rules lack: no question.
    let details = scrolled.heroes[i].details.as_mut().unwrap();
    for a in details.worn.iter_mut().flatten() {
        if a.artifact == 1 {
            a.artifact = 9999;
        }
    }
    let unknown = screen_of(&scrolled, &manifest, ranger).unwrap();
    assert_eq!((unknown.artifacts[0], unknown.asks[0]), (Some(9999), None));
    // The quick views in the list's order: the Knight's, then the Ranger's own.
    assert_eq!(shown.quick.len(), 2);
    let own = &shown.quick[1];
    assert_eq!(own.status.hero, u8::try_from(ty).unwrap());
    assert!(!own.status.own_name);
    let facts = info.facts.as_ref().unwrap();
    assert_eq!(
        own.status.skills,
        facts.primary.map(|v| i8::try_from(v).unwrap())
    );
    assert_eq!(
        own.status.army[..3],
        [
            Some(h3_map_view::live::Stack {
                creature: 0,
                count: 12
            }),
            Some(h3_map_view::live::Stack {
                creature: 2,
                count: 1
            }),
            None
        ]
    );
    assert_eq!(
        (own.portrait.as_str(), own.name.as_str(), own.owner),
        (
            format!("large {ty}").as_str(),
            format!("hero {ty}").as_str(),
            0
        )
    );
    assert_eq!(own.mana, i32::from(info.details.as_ref().unwrap().mana));
    // The Knight without facts: its base skills, no morale or luck; without details: none, no
    // spell points; a stack the tables lack: its slot empty.
    let k = view.heroes.iter().position(|h| h.id == knight).unwrap();
    let mut bare = view.clone();
    bare.heroes[k].facts = None;
    let base = bare.heroes[k].details.as_ref().unwrap().primary;
    let quick = screen_of(&bare, &manifest, ranger).unwrap().quick[0].clone();
    assert_eq!(quick.status.skills, base.map(|v| i8::try_from(v).unwrap()));
    assert_eq!((quick.status.morale, quick.status.luck), (0, 0));
    bare.heroes[k].details = None;
    let m = bare
        .adventure
        .heroes
        .iter()
        .position(|h| h.id == knight)
        .unwrap();
    bare.adventure.heroes[m].own.as_mut().unwrap().army[0].creature = 9999;
    let quick = screen_of(&bare, &manifest, ranger).unwrap().quick[0].clone();
    assert_eq!((quick.status.skills, quick.mana), ([0; 4], 0));
    assert_eq!(quick.status.army[0], None);
    // A listed hero's portrait the large table lacks: none at all.
    let mut far = view.clone();
    far.hero_looks.heroes.push(OwnLook {
        hero: knight,
        look: HeroLook {
            name: None,
            portrait: Some(150),
        },
    });
    let catalogue = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &catalogue,
    };
    let (large, small) = portraits();
    let short = Portraits {
        large: &large[..100],
        small: &small,
    };
    assert!(usize::from(ty) < 100);
    assert_eq!(
        hero::of(&sources, &far, ranger, (&the_layout(), short, false)),
        None
    );
    // E24 M7 T6d3 (design-m7 §7.52): an own hero's quick view by its id as the list's (the town
    // screen's portraits'); none for another player's hero or one not on the map.
    let blue = at(&view, 14, 12);
    assert_eq!(
        hero::quick(&sources, &view, ranger, &large).as_ref(),
        Some(own)
    );
    assert_eq!(hero::quick(&sources, &view, blue, &large), None);
    assert_eq!(hero::quick(&sources, &view, 999, &large), None);
}

#[test]
fn a_worn_combination_asks_its_disassembly_and_a_whole_set_its_assembly() {
    // E24 M6 T3b2b2 (design §6.9: 0x4DDC13 to 0x4DDDDD): the Angelic Alliance worn; the Admiral's
    // Hat's two parts worn; one part alone.
    let alliance = artifact_number("sod:angelic_alliance");
    let hat = artifact_number("sod:admirals_hat");
    let (captain, necklace) = (
        artifact_number("base:sea_captains_hat"),
        artifact_number("base:necklace_of_ocean_guidance"),
    );
    let map = format!(
        r#"
size = 36
terrain = "grass"
heroes = [
    {{ at = [10, 10], class = 0, map_army = [[0, 3]], worn = [[3, {alliance}]] }},
    {{ at = [12, 10], class = 0, map_army = [[0, 3]], worn = [[0, {captain}], [2, {necklace}]] }},
    {{ at = [14, 10], class = 0, map_army = [[0, 3]], worn = [[0, {captain}]] }},
    {{ at = [30, 30], owner = 1, class = 9 }},
]
view = [0, 0, 0]
"#
    );
    let (view, manifest) = game_of(&map);
    let asks = |x| screen_of(&view, &manifest, at(&view, x, 10)).unwrap().asks;
    let whole = asks(10);
    assert_eq!(whole[3], Some(Ask::Disassemble));
    assert_eq!(whole.iter().flatten().count(), 1);
    let set = asks(12);
    let assemble = Some(Ask::Assemble(hat));
    assert_eq!((set[0], set[2]), (assemble, assemble));
    assert_eq!(asks(14), [None; hero::POSITIONS]);
}

// E24 M6 T3c1 (design §6.10): the screen's inputs.

/// A font of 8-pixel glyphs, 16 high, without pixels.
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

/// The centre of item `id` of `message` on the screen.
fn centre(message: &MessageBox, id: u16) -> [i32; 2] {
    let [px, py] = message.dialog.place;
    let ([x, y], [w, h]) = message.dialog.item(id).and_then(Item::area).unwrap();
    [px + x + w / 2, py + y + h / 2]
}

/// `screen` open on its window, nothing pressed.
fn opened(screen: Screen) -> hero::Open {
    let window = hero::layout(&the_layout(), &screen, (0, true), &catalogue());
    hero::Open::new(window, screen, Memory::new(Bugs::Original))
}

/// The army slots whose selection frame shows.
fn frames_shown(open: &hero::Open) -> Vec<usize> {
    (0..hero::SLOTS)
        .filter(|&s| {
            !open
                .window
                .message
                .shown
                .state(FRAMES + u16::try_from(s).unwrap())
                .hidden
        })
        .collect()
}

/// The engine's `Move` of own hero `hero`'s slot `from` onto `to`.
fn moved(hero: u16, from: u8, to: u8) -> Answer {
    Answer::Command(GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Move {
                from: At::from((hero, from)).slot(),
                to: At::from((hero, to)).slot(),
            },
        },
    })
}

fn managed(manage: Manage) -> Answer {
    Answer::Command(GameCommand::Manage { manage })
}

/// [`a_screen`] with a second stack of Pikemen in slot 1.
fn an_army() -> Screen {
    let mut screen = a_screen();
    screen.army[1] = Some((0, 5));
    screen.names[1] = Some("Pikeman".into());
    screen.plurals[1] = Some("Pikemans".into());
    screen
}

#[test]
fn the_selection_names_the_move_the_mouse_is_over() {
    let texts = catalogue();
    let screen = an_army();
    let hint = |id, selected| hero::hint_selected(&screen, Some(id), selected, &texts);
    // Nothing selected: the stack's select, an empty slot's "Empty".
    assert_eq!(hint(FRAMES, None), "select Pikeman");
    assert_eq!(hint(FRAMES + 2, None), "empty");
    // The selected one itself: its select.
    assert_eq!(hint(FRAMES, Some((0, false))), "select Pikeman");
    // An empty slot: the move, in the split mode the split, with the selected's plural.
    assert_eq!(hint(FRAMES + 2, Some((0, false))), "move Pikemans");
    assert_eq!(hint(FRAMES + 2, Some((0, true))), "split Pikemans");
    // The same creature: the combine, in the split mode too; another: the exchange.
    assert_eq!(hint(FRAMES + 1, Some((0, false))), "combine Pikemans");
    assert_eq!(hint(FRAMES + 1, Some((0, true))), "combine Pikemans");
    assert_eq!(
        hint(FRAMES + 3, Some((0, false))),
        "exchange Pikeman with Wood Elf"
    );
    assert_eq!(
        hint(FRAMES, Some((3, false))),
        "exchange Wood Elf with Pikeman"
    );
    // Off the army: as with nothing selected.
    assert_eq!(hint(DISMISS, Some((0, false))), "dismiss Name the Ranger");
    // A selected slot without a stack: its names empty.
    assert_eq!(hint(FRAMES + 2, Some((5, false))), "move ");
    assert_eq!(hint(FRAMES, Some((5, false))), "exchange  with Pikeman");
}

#[test]
fn an_army_press_selects_views_moves_and_splits() {
    let texts = catalogue();
    let screen = an_army();
    let window = hero::layout(&the_layout(), &screen, (0, true), &texts);
    let mut open = opened(screen.clone());
    let slot = |open: &hero::Open, k: u16| centre(&open.window.message, FRAMES + k);
    let press = |open: &mut hero::Open, k: u16, shift: bool| {
        let at = slot(open, k);
        open.moved(at, &texts);
        open.press(at, (false, shift), &texts)
    };
    let split_off = |open: &hero::Open| open.window.message.shown.state(SPLIT).disabled;
    let split_click = |open: &mut hero::Open| {
        let at = centre(&open.window.message, SPLIT);
        open.moved(at, &texts);
        assert_eq!(open.press(at, (false, false), &texts), Answer::Changed);
        assert_eq!(open.release(&texts), Answer::Changed);
    };
    // An empty slot with nothing selected: nothing selected, the hover again.
    assert_eq!(press(&mut open, 2, false), Answer::Changed);
    assert_eq!(open.selection(), (None, false));
    assert_eq!(open.status(), "empty");
    // A stack: selected, its frame alone, Split enabled.
    assert_eq!(press(&mut open, 0, false), Answer::Changed);
    assert_eq!(open.selection(), (Some(0), false));
    assert_eq!(frames_shown(&open), [0]);
    assert!(!split_off(&open));
    assert_eq!(open.status(), "select Pikeman");
    open.moved(slot(&open, 2), &texts);
    assert_eq!(open.status(), "move Pikemans");
    // The selected one again: its creature dialog, modal, its Dismiss offered.
    assert_eq!(
        press(&mut open, 0, false),
        Answer::Open(Opening::Creature {
            slot: 0,
            dismiss: true,
            held: false
        })
    );
    // None laid out: the press's end (nothing selected, Split disabled, the hover again).
    assert_eq!(open.give(None, &texts), Answer::Changed);
    assert_eq!(open.selection(), (None, false));
    assert!(frames_shown(&open).is_empty());
    assert!(split_off(&open));
    assert_eq!(open.status(), "select Pikeman");
    // A press on another slot: the engine's Move; the view again ends it, hovering the target.
    press(&mut open, 0, false);
    assert_eq!(press(&mut open, 3, false), moved(4, 0, 3));
    open.refresh(window.clone(), screen.clone(), &texts);
    assert_eq!(open.selection(), (None, false));
    assert_eq!(open.status(), "select Wood Elf");
    // The same creature: the merge, the engine's Move too.
    press(&mut open, 0, false);
    assert_eq!(press(&mut open, 1, false), moved(4, 0, 1));
    open.refresh(window.clone(), screen.clone(), &texts);
    // Split's click: the split mode, the frames of the empty slots and the selected creature's
    // others, not the selected one's.
    press(&mut open, 0, false);
    split_click(&mut open);
    assert_eq!(open.selection(), (Some(0), true));
    assert_eq!(frames_shown(&open), [1, 2, 4, 5, 6]);
    open.moved(slot(&open, 2), &texts);
    assert_eq!(open.status(), "split Pikemans");
    // An empty slot's press: the split dialog of both slots, the split mode off.
    assert_eq!(
        press(&mut open, 2, false),
        Answer::Open(Opening::Split(Shared::from((4, 0, 2))))
    );
    assert!(!open.selection().1);
    open.give(None, &texts);
    // Shift over the same creature: the split dialog; over another a swap.
    press(&mut open, 0, false);
    assert_eq!(
        press(&mut open, 1, true),
        Answer::Open(Opening::Split(Shared::from((4, 0, 1))))
    );
    open.give(None, &texts);
    press(&mut open, 0, false);
    assert_eq!(press(&mut open, 3, true), moved(4, 0, 3));
    open.refresh(window.clone(), screen.clone(), &texts);
    // In the split mode another creature: a swap, the split mode kept with nothing selected.
    press(&mut open, 0, false);
    split_click(&mut open);
    assert_eq!(press(&mut open, 3, false), moved(4, 0, 3));
    open.refresh(window.clone(), screen.clone(), &texts);
    assert_eq!(open.selection(), (None, true));
    assert_eq!(frames_shown(&open), [2, 4, 5, 6]);
    // A stack selected then: its frame hidden, the empty slots' shown.
    press(&mut open, 3, false);
    assert_eq!(open.selection(), (Some(3), true));
    assert_eq!(frames_shown(&open), [2, 4, 5, 6]);
    // A refresh without a press waiting keeps the selection, or drops a slot the view emptied.
    open.refresh(window.clone(), screen.clone(), &texts);
    assert_eq!(open.selection(), (Some(3), true));
    let mut emptied = screen.clone();
    emptied.army[3] = None;
    open.refresh(window, emptied, &texts);
    assert_eq!(open.selection(), (None, true));
}

#[test]
fn the_buttons_click_the_engine_s_commands() {
    let texts = catalogue();
    let mut screen = an_army();
    screen.knows_tactics = true;
    screen.dismiss = true;
    let mut open = opened(screen.clone());
    let click = |open: &mut hero::Open, id: u16| {
        let at = centre(&open.window.message, id);
        open.moved(at, &texts);
        let pressed = open.press(at, (false, false), &texts);
        (pressed, open.release(&texts))
    };
    // Tight while tight: nothing new, Split disabled (the refresh's).
    let press = |open: &mut hero::Open, k: u16| {
        let at = centre(&open.window.message, FRAMES + k);
        open.press(at, (false, false), &texts)
    };
    press(&mut open, 0);
    assert_eq!(click(&mut open, TIGHT), (Answer::Changed, Answer::Changed));
    assert!(open.window.message.shown.state(SPLIT).disabled);
    assert_eq!(open.selection(), (Some(0), false));
    // Loose and Tactics: the engine's commands.
    assert_eq!(
        click(&mut open, LOOSE).1,
        managed(Manage::Formation {
            hero: 4,
            formation: Formation::Loose
        })
    );
    assert_eq!(
        click(&mut open, TACTICS).1,
        managed(Manage::Tactics { hero: 4, on: false })
    );
    // Dismiss: its question; the Quest Log its owner's log (E24 L9); Exit the close.
    let question = Answer::Open(Opening::Told(
        Told::plain("dismiss?".into()),
        Style::OkCancel,
    ));
    assert_eq!(click(&mut open, DISMISS).1, question);
    assert_eq!(
        click(&mut open, hero::QUESTS).1,
        Answer::Open(Opening::Quests)
    );
    assert_eq!(click(&mut open, hero::EXIT).1, Answer::Exit);
    // Held by the left button and the right one released: clicked too (§6.63).
    let exit = centre(&open.window.message, hero::EXIT);
    assert_eq!(open.press(exit, (false, false), &texts), Answer::Changed);
    assert_eq!(open.right_release(&texts), Answer::Exit);
    // A button held: the moves its own, a press nothing, its release off it no click.
    let at = centre(&open.window.message, LOOSE);
    assert_eq!(open.press(at, (false, false), &texts), Answer::Changed);
    assert_eq!(open.press(at, (true, false), &texts), Answer::Nothing);
    assert!(open.moved([0, 0], &texts));
    assert!(!open.moved([1, 0], &texts));
    assert_eq!(open.release(&texts), Answer::Changed);
    // A press off the screen, or on a disabled button (Split, nothing selected): nothing.
    assert_eq!(open.press([0, 0], (false, false), &texts), Answer::Nothing);
    let split_at = centre(&open.window.message, SPLIT);
    assert_eq!(
        open.press(split_at, (false, false), &texts),
        Answer::Nothing
    );
    // Nothing over the screen: its own box and draws alone.
    assert_eq!(open.boxes().len(), 1);
    assert!(!open.draws("PLAYERS.PAL").is_empty());
    // Tight while loose: the engine's Formation; the view again hovers the button again.
    let tight = managed(Manage::Formation {
        hero: 4,
        formation: Formation::Tight,
    });
    let mut loose = screen.clone();
    loose.tight = false;
    let mut open = opened(loose.clone());
    assert_eq!(click(&mut open, TIGHT).1, tight);
    open.window
        .message
        .shown
        .texts
        .insert(hero::STATUS, String::new());
    let window = hero::layout(&the_layout(), &loose, (0, true), &texts);
    open.refresh(window, loose, &texts);
    assert_eq!(open.status(), "tight");
    // A right press on a combination: its question, a yes/no box (modal).
    let mut asking = screen.clone();
    asking.asks[0] = Some(Ask::Disassemble);
    let mut open = opened(asking);
    let worn = centre(&open.window.message, WORN);
    assert!(matches!(
        open.press(worn, (true, false), &texts),
        Answer::Open(Opening::Told(_, Style::OkCancel))
    ));
    // The hotkeys: L, T, B, D, Q, Enter and Escape Exit's; any other key nothing.
    let key = |open: &mut hero::Open, code: u8| {
        let by = format!("{code:#x}");
        (
            open.key(Scan::plain(code), &by, &texts),
            open.key_up(&by, &texts),
        )
    };
    assert_eq!(
        key(&mut open, 0x26),
        (
            Answer::Changed,
            managed(Manage::Formation {
                hero: 4,
                formation: Formation::Loose
            })
        )
    );
    assert_eq!(key(&mut open, 0x14), (Answer::Changed, Answer::Changed));
    assert_eq!(
        key(&mut open, 0x30).1,
        managed(Manage::Tactics { hero: 4, on: false })
    );
    assert_eq!(key(&mut open, 0x20).1, question);
    // Q: the Quest Log (E24 L9).
    assert_eq!(key(&mut open, 0x10).1, Answer::Open(Opening::Quests));
    assert_eq!(key(&mut open, RETURN).1, Answer::Exit);
    assert_eq!(key(&mut open, ESCAPE).1, Answer::Exit);
    assert_eq!(key(&mut open, 0x2C), (Answer::Nothing, Answer::Nothing));
    assert_eq!(open.typed('1', &texts), Answer::Nothing);
    assert_eq!(open.right_release(&texts), Answer::Nothing);
    // A disabled button's hotkey: nothing (no Tactics known).
    screen.knows_tactics = false;
    let mut open = opened(screen.clone());
    assert_eq!(key(&mut open, 0x30), (Answer::Nothing, Answer::Nothing));
    // A kingdom row with nothing selected: its hero's screen; the shown hero's row its frame's
    // (nothing), a row past the heroes nothing; with a stack selected nothing.
    let row = |open: &hero::Open, k: u16| centre(&open.window.message, LIST + k);
    let at = row(&open, 0);
    assert_eq!(open.press(at, (false, false), &texts), Answer::Hero(0));
    let at = row(&open, 1);
    assert_eq!(open.press(at, (false, false), &texts), Answer::Nothing);
    press(&mut open, 0);
    let at = row(&open, 0);
    assert_eq!(open.press(at, (false, false), &texts), Answer::Nothing);
    let mut one = screen.clone();
    one.heroes.clear();
    let mut alone = opened(one.clone());
    let at = row(&alone, 0);
    assert_eq!(alone.press(at, (false, false), &texts), Answer::Nothing);
    // Another hero's screen shown: the split mode and the status line kept.
    split_mode_kept(&mut open, one, &texts);
}

/// `open` with a stack selected and the split mode on shows `other`: the split mode kept.
fn split_mode_kept(open: &mut hero::Open, other: Screen, texts: &Catalogue) {
    let at = centre(&open.window.message, SPLIT);
    open.moved(at, texts);
    open.press(at, (false, false), texts);
    open.release(texts);
    assert_eq!(open.selection(), (Some(0), true));
    let status = open.status().to_owned();
    let window = hero::layout(&the_layout(), &other, (0, true), texts);
    open.show(window, other);
    assert_eq!(open.status(), status);
    assert_eq!(open.selection(), (Some(0), true));
}

#[test]
fn what_shows_over_the_screen_takes_every_input_until_it_closes() {
    let (view, manifest) = game();
    let texts = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let question = creature::question(&layout.message, (&font, &font), &texts, (0, Bugs::Fixed));
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    )
    .unwrap();
    let art = h3_map_view::tables::parse(&text)
        .unwrap()
        .map
        .unwrap()
        .status;
    // A box laid out with a primary skill's picture, none with another's (none built here).
    let told = |told: &Told, style: Style| -> Option<MessageBox> {
        let picture = match told.picture {
            None => None,
            Some((31..=34, _)) => Some(message::Picture {
                def: "pskil42.def".to_owned(),
                frame: 0,
                size: [42, 42],
                caption: String::new(),
            }),
            Some(_) => return None,
        };
        Some(message::told(
            &layout.message,
            (&font, &font),
            &told.text,
            style,
            picture.as_slice(),
            (0, Bugs::Fixed),
        ))
    };
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &question,
        upgrade: &|_| Some(question.clone()),
        split: &layout.split,
        quests: &layout.quest_log,
        quick: (&layout.hero_quick_view, &art),
        told: &told,
        player: 0,
    };
    assert!(format!("{kit:?}").starts_with("Kit"));
    let ranger = at(&view, 10, 10);
    let screen = screen_of(&view, &manifest, ranger).unwrap();
    let window = hero::layout(&layout.hero, &screen, (0, true), &texts);
    let mut open = hero::Open::new(window.clone(), screen.clone(), Memory::new(Bugs::Fixed));
    let item = |open: &hero::Open, id: u16| centre(&open.window.message, id);
    let opening = |open: &mut hero::Open, answer: Answer| {
        let Answer::Open(opening) = answer else {
            panic!("no window: {answer:?}");
        };
        let child = hero::child(open, &kit, &view, opening);
        open.give(child, &texts)
    };
    let over = |open: &hero::Open| -> MessageBox {
        match open.child().unwrap() {
            Child::Told(m) => m.message.clone(),
            Child::Held(m) => m.clone(),
            Child::Creature(c) => c
                .asked
                .as_ref()
                .map_or_else(|| c.modal.open.message.clone(), |a| a.message.clone()),
            Child::Split(s) => s.dialog.window.message.clone(),
            Child::Quests(q) => q.window.message.clone(),
        }
    };
    let click_on = |open: &mut hero::Open, at: [i32; 2]| {
        open.moved(at, &texts);
        let pressed = open.press(at, (false, false), &texts);
        assert_ne!(pressed, Answer::Nothing, "nothing at {at:?}");
        open.release(&texts)
    };
    // A press that opens its window at the press (a box, the creature dialog, the split dialog):
    // its window given, then the release (the window's).
    let press_on = |open: &mut hero::Open, at: [i32; 2], shift: bool| {
        open.moved(at, &texts);
        let answer = open.press(at, (false, shift), &texts);
        let given = opening(open, answer);
        open.release(&texts);
        given
    };
    // Dismiss's question: its no closes it, its yes is the dismissal; every input its own.
    let at = item(&open, DISMISS);
    let asked = click_on(&mut open, at);
    assert_eq!(opening(&mut open, asked), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 1);
    let no = centre(&over(&open), message::NO);
    assert!(!open.moved(no, &texts));
    assert_eq!(open.press(no, (true, false), &texts), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(0x2C), "z", &texts), Answer::Nothing);
    assert_eq!(open.right_release(&texts), Answer::Nothing);
    assert_eq!(click_on(&mut open, no), Answer::Changed);
    assert!(open.child().is_none());
    let asked = click_on(&mut open, at);
    opening(&mut open, asked);
    assert_eq!(open.key(Scan::plain(RETURN), "r", &texts), Answer::Changed);
    assert_eq!(open.key_up("r", &texts), Answer::Dismiss);
    // An OK box (the experience's): its OK closes it; Escape takes none (no Cancel).
    let skill = item(&open, hero::EXPERIENCE_ICON);
    press_on(&mut open, skill, false);
    assert_eq!(open.key(Scan::plain(ESCAPE), "e", &texts), Answer::Nothing);
    // Its OK held by the left button and the right one released: clicked (§6.63).
    let ok = centre(&over(&open), message::OK);
    assert_eq!(open.press(ok, (false, false), &texts), Answer::Changed);
    assert_eq!(open.right_release(&texts), Answer::Changed);
    assert!(open.child().is_none());
    // A right press's box held: drawn until the right release, every other input nothing.
    let held = open.press(skill, (true, false), &texts);
    opening(&mut open, held);
    assert!(open.child().is_some_and(Child::holds));
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 1);
    assert!(!open.moved(skill, &texts));
    assert_eq!(open.key(Scan::plain(RETURN), "r", &texts), Answer::Nothing);
    assert_eq!(open.key_up("r", &texts), Answer::Nothing);
    assert_eq!(open.right_release(&texts), Answer::Changed);
    // A left press or release ends it too, the click dropped (`popup_run_held`, R6-5).
    for press in [true, false] {
        let held = open.press(skill, (true, false), &texts);
        opening(&mut open, held);
        let ended = if press {
            open.press(skill, (false, false), &texts)
        } else {
            open.release(&texts)
        };
        assert_eq!(ended, Answer::Changed);
        assert!(open.child().is_none());
        assert_eq!(open.right_release(&texts), Answer::Nothing);
    }
    // Exit's key held as the right press comes and let go under the box: no click (R5-1).
    assert_eq!(open.key(Scan::plain(RETURN), "r", &texts), Answer::Changed);
    let held = open.press(skill, (true, false), &texts);
    opening(&mut open, held);
    assert_eq!(open.key_up("r", &texts), Answer::Changed);
    assert_eq!(open.right_release(&texts), Answer::Changed);
    assert_eq!(open.key_up("r", &texts), Answer::Nothing);
    // A box whose picture is not laid out: none shows.
    let catapult = item(&open, WORN + 16);
    assert_eq!(press_on(&mut open, catapult, false), Answer::Changed);
    assert!(open.child().is_none());
    // The stack's creature dialog held, a listed hero's quick view held; none past the list.
    let first = item(&open, FRAMES);
    let held = open.press(first, (true, false), &texts);
    opening(&mut open, held);
    assert!(matches!(open.child(), Some(Child::Held(_))));
    open.right_release(&texts);
    let row = item(&open, LIST);
    let quick = open.press(row, (true, false), &texts);
    opening(&mut open, quick);
    assert!(matches!(open.child(), Some(Child::Held(_))));
    open.right_release(&texts);
    assert_eq!(hero::child(&mut open, &kit, &view, Opening::Quick(9)), None);
    let missing = Opening::Creature {
        slot: 5,
        dismiss: false,
        held: false,
    };
    assert_eq!(hero::child(&mut open, &kit, &view, missing), None);
    // The selected stack's creature dialog, modal: its Dismiss's question and yes the engine's
    // stack dismissal; its OK by Enter the press's end.
    click_on(&mut open, first);
    let dialog = open.press(first, (false, false), &texts);
    let Answer::Open(Opening::Creature { dismiss: true, .. }) = dialog else {
        panic!("{dialog:?}");
    };
    opening(&mut open, dialog);
    assert_eq!(open.release(&texts), Answer::Nothing);
    assert!(open.child_mut().is_some());
    let _ = open.memory();
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 1);
    // E24 M6 T6h (design §6.49): the right button held on its morale: the description, given back
    // laid out, over it until the button's release; none beside the items.
    let dialog = over(&open);
    let morale = centre(&dialog, stats::MORALE);
    let described = open.press(morale, (true, false), &texts);
    let Answer::Described(text, Some(picture)) = described else {
        panic!("{described:?}");
    };
    assert!(!text.is_empty());
    assert_eq!(picture.def, "imrl82.def");
    assert!(!open.child().unwrap().holds());
    assert_eq!(open.describe(dialog), Answer::Changed);
    assert!(open.child().unwrap().holds());
    assert_eq!(open.boxes().len(), 3);
    assert!(!open.moved(first, &texts));
    assert_eq!(open.right_release(&texts), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert_eq!(open.press([0, 0], (true, false), &texts), Answer::Nothing);
    let dismiss = centre(&over(&open), stats::DISMISS);
    assert!(open.moved(dismiss, &texts));
    assert_eq!(open.press(dismiss, (false, false), &texts), Answer::Changed);
    assert_eq!(open.release(&texts), Answer::Changed);
    assert_eq!(open.boxes().len(), 3);
    assert!(open.draws("PLAYERS.PAL").len() > 2);
    let yes = centre(&over(&open), message::YES);
    let Answer::Command(GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Dismiss { at },
        },
    }) = click_on(&mut open, yes)
    else {
        panic!("no dismissal");
    };
    assert_eq!(at, At::from((ranger, 0)).slot());
    open.refresh(window.clone(), screen.clone(), &texts);
    assert_eq!(open.selection(), (None, false));
    click_on(&mut open, first);
    press_on(&mut open, first, false);
    assert_eq!(open.key(Scan::plain(0x2C), "z", &texts), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "r", &texts), Answer::Changed);
    assert_eq!(open.key_up("r", &texts), Answer::Changed);
    assert!(open.child().is_none());
    assert_eq!(open.selection(), (None, false));
    // The split dialog (Shift over an empty slot): its typing, its keys, its OK the engine's
    // command; its Cancel the press's end.
    let empty = item(&open, FRAMES + 3);
    let split = |open: &mut hero::Open| {
        click_on(open, first);
        press_on(open, empty, true);
        assert!(matches!(open.child(), Some(Child::Split(_))));
    };
    split(&mut open);
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 1);
    let cancel = centre(&over(&open), h3_ui::split::CANCEL);
    open.moved(cancel, &texts);
    assert!(!open.moved(cancel, &texts));
    assert_eq!(open.typed('1', &texts), Answer::Changed);
    assert_eq!(open.key(Scan::plain(RETURN), "r", &texts), Answer::Changed);
    assert!(matches!(open.key_up("r", &texts), Answer::Command(_)));
    open.refresh(window.clone(), screen.clone(), &texts);
    for right in [false, true] {
        split(&mut open);
        assert_eq!(open.press(cancel, (false, false), &texts), Answer::Changed);
        let released = if right {
            open.right_release(&texts)
        } else {
            open.release(&texts)
        };
        assert_eq!(released, Answer::Changed);
        assert!(open.child().is_none());
        assert_eq!(open.selection(), (None, false));
    }
    // E24 L12 (`choice_frame_popup` 0x4F0B20): the right button on a box's picture holds what it is
    // over the box until its release; nothing beside the picture, nor over the split dialog.
    let attack = item(&open, hero::PRIMARY_ICONS);
    let pressed = open.press(attack, (false, false), &texts);
    assert_eq!(opening(&mut open, pressed), Answer::Changed);
    let shown = over(&open);
    let frame = shown.frames().next().unwrap().1;
    let picture = [frame[0], frame[1]];
    let described = open.press(picture, (true, false), &texts);
    assert_eq!(described, Answer::Described("attack's".into(), None));
    assert_eq!(open.press([0, 0], (true, false), &texts), Answer::Nothing);
    assert!(!open.child().unwrap().holds());
    let draws = open.draws("PLAYERS.PAL").len();
    assert_eq!(open.describe(shown.clone()), Answer::Changed);
    assert!(open.child().unwrap().holds());
    assert_eq!(open.boxes().len(), 3);
    assert!(open.draws("PLAYERS.PAL").len() > draws);
    assert_eq!(open.right_release(&texts), Answer::Changed);
    assert!(!open.child().unwrap().holds());
    assert_eq!(open.right_release(&texts), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "r", &texts), Answer::Changed);
    assert_eq!(open.key_up("r", &texts), Answer::Changed);
    split(&mut open);
    assert_eq!(open.press(cancel, (true, false), &texts), Answer::Nothing);
    open.describe(shown);
    assert_eq!(open.boxes().len(), 2);
}

// E24 L9 (`docs/epics/E24-design-last.md` §9.92): Quest Log opens the quests of the view the host lays
// it out from over the screen; every input is the log's until its OK, by Enter too, never Escape.
#[test]
fn the_quest_log_over_the_screen_takes_every_input_until_its_ok() {
    let mut texts = catalogue();
    let log = r#"{ "map": { "quest-log": { "1_guard-1": "reach {{what}}" } } }"#;
    texts.packs.push(Pack::from_json("en", log).unwrap());
    let (mut view, manifest) = game();
    view.quests = (1..=20).map(quest).collect();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let question = creature::question(&layout.message, (&font, &font), &texts, (0, Bugs::Fixed));
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    );
    let art = h3_map_view::tables::parse(&text.unwrap()).unwrap();
    let art = art.map.unwrap().status;
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &question,
        upgrade: &|_| None,
        split: &layout.split,
        quests: &layout.quest_log,
        quick: (&layout.hero_quick_view, &art),
        told: &|_, _| None,
        player: 0,
    };
    let mut open = opened(a_screen());
    let key = |open: &mut hero::Open, code: u8, by: &str| {
        let down = open.key(Scan::plain(code), by, &texts);
        (down, open.key_up(by, &texts))
    };
    // By its hotkey Q.
    let asked = key(&mut open, 0x10, "q");
    assert_eq!(asked, (Answer::Changed, Answer::Open(Opening::Quests)));
    let before = open.draws("PLAYERS.PAL").len();
    let child = hero::child(&mut open, &kit, &view, Opening::Quests);
    assert_eq!(open.give(child, &texts), Answer::Changed);
    let shown = |open: &hero::Open| match open.child() {
        Some(Child::Quests(log)) => (log.first(), log.quests().len(), log.quests()[0].clone()),
        other => panic!("{other:?}"),
    };
    assert_eq!(shown(&open), (0, 20, "reach 1".into()));
    assert!(open.draws("PLAYERS.PAL").len() > before);
    assert_eq!(open.boxes().last(), Some(&[205, 32, 389, 535]));
    // Its bar's arrow steps it at the release, by either button; the moves its own.
    let arrow = [205 + 343, 32 + 450];
    for first in [1, 2] {
        assert!(!open.moved(arrow, &texts));
        assert_eq!(open.press(arrow, (false, false), &texts), Answer::Changed);
        assert!(open.moved(arrow, &texts));
        let released = if first == 1 {
            open.release(&texts)
        } else {
            open.right_release(&texts)
        };
        assert_eq!(released, Answer::Changed);
        assert_eq!(shown(&open).0, first);
    }
    // A right press shows nothing, a character and another key go nowhere, Escape stays.
    assert!(!open.child().is_some_and(Child::holds));
    assert_eq!(open.press(arrow, (true, false), &texts), Answer::Nothing);
    assert_eq!(open.right_release(&texts), Answer::Nothing);
    assert_eq!(open.typed('1', &texts), Answer::Nothing);
    for code in [ESCAPE, 0x10] {
        assert_eq!(
            key(&mut open, code, "k"),
            (Answer::Nothing, Answer::Nothing)
        );
    }
    // The OK, its press heard, and the screen again.
    open.sounds();
    let ok = centre(&shown_window(&open), message::OK);
    assert_eq!(open.press(ok, (false, false), &texts), Answer::Changed);
    assert!(!open.sounds().is_empty());
    assert_eq!(open.release(&texts), Answer::Changed);
    assert!(open.child().is_none());
    let child = hero::child(&mut open, &kit, &view, Opening::Quests);
    open.give(child, &texts);
    assert_eq!(
        key(&mut open, RETURN, "r"),
        (Answer::Changed, Answer::Changed)
    );
    assert!(open.child().is_none());
}

/// The quest log's window over `open`.
fn shown_window(open: &hero::Open) -> MessageBox {
    match open.child() {
        Some(Child::Quests(log)) => log.window.message.clone(),
        other => panic!("{other:?}"),
    }
}

/// Own hero 4's artifact at `from` moved to `to` (the engine's `Manage::Artifact`).
fn artifact_moved(from: ArtifactPlace, to: ArtifactPlace) -> Answer {
    managed(Manage::Artifact {
        from: ArtifactAt {
            hero: 4,
            place: from,
        },
        to: ArtifactAt { hero: 4, place: to },
    })
}

const fn worn(position: u16) -> ArtifactPlace {
    ArtifactPlace::Worn { position }
}

const fn carried(index: u16) -> ArtifactPlace {
    ArtifactPlace::Backpack { index }
}

/// [`a_screen`] with the Catapult at its position, open with the artifacts' moves.
fn moving() -> hero::Open {
    let mut screen = a_screen();
    screen.worn[16] = Some(3);
    screen.artifacts[16] = Some(3);
    opened(screen).with_artifact_moves()
}

/// `open` given `screen` as its host lays it out after an answer.
fn given(open: &mut hero::Open, screen: Screen) {
    let texts = catalogue();
    let window = hero::layout(&the_layout(), &screen, (0, true), &texts);
    open.refresh(window, screen, &texts);
}

/// The worn position `p`'s item's point.
fn at_worn(open: &hero::Open, p: u16) -> [i32; 2] {
    centre(&open.window.message, WORN + p)
}

// E24 M6 T8, R2-9 (design §6.54): `hero_screen_redraw_stats` 0x4E16D0 after an artifact's change
// leaves Split as it was; `hero_screen_refresh` 0x4E1A50 disables it.
#[test]
fn an_artifact_s_change_keeps_split_and_a_refresh_disables_it() {
    let texts = catalogue();
    let mut open = moving();
    let disabled = |open: &hero::Open| open.window.message.shown.state(SPLIT).disabled;
    let stack = centre(&open.window.message, FRAMES);
    assert!(disabled(&open));
    assert_eq!(
        open.press(stack, (false, false), &texts),
        Answer::Changed,
        "a stack selected"
    );
    open.release(&texts);
    assert!(!disabled(&open));
    // The helm picked up and put back: the stack still selected, Split still enabled.
    let head = at_worn(&open, 0);
    assert_eq!(open.press(head, (false, false), &texts), Answer::Refresh);
    let mut without = a_screen();
    (without.worn[0], without.artifacts[0]) = (None, None);
    without.lit[0] = true;
    given(&mut open, without);
    assert!(!disabled(&open));
    assert_eq!(open.press(head, (false, false), &texts), Answer::Refresh);
    given(&mut open, a_screen());
    assert!(!disabled(&open));
    assert_eq!(open.selection(), (Some(0), false));
    // Its click enters the split mode.
    let split = centre(&open.window.message, SPLIT);
    open.press(split, (false, false), &texts);
    open.release(&texts);
    assert_eq!(open.selection(), (Some(0), true));
    // The formation's change is a refresh: Split disabled, the stack still selected.
    given(&mut open, a_screen());
    assert!(disabled(&open));
    assert_eq!(open.selection(), (Some(0), true));
}

// T3c2a (design §6.12): `hero_screen_worn` 0x4DAF90's lit positions.
#[test]
fn a_position_that_takes_the_held_artifact_is_lit_over_the_layer_under_it() {
    let texts = catalogue();
    let mut screen = a_screen();
    screen.worn[0] = None;
    screen.artifacts[0] = None;
    screen.lit[0] = true;
    screen.lit[18] = true;
    let shown = hero::layout(&the_layout(), &screen, (0, true), &texts).shown;
    // An empty lit position: frame 144, nothing under it.
    assert_eq!(shown.frames[&WORN], 144);
    assert!(!shown.state(WORN).hidden && shown.state(UNDER).hidden);
    // A lit position's artifact moves under its lit frame.
    assert_eq!(shown.frames[&(WORN + 18)], 144);
    assert_eq!(shown.frames[&(UNDER + 18)], 74);
    assert!(!shown.state(UNDER + 18).hidden);
    // The others as before.
    assert_eq!(shown.frames[&(WORN + 2)], 145);
    assert!(shown.state(UNDER + 2).hidden && shown.state(WORN + 1).hidden);
}

#[test]
fn a_worn_artifact_is_picked_up_and_dropped_where_it_goes() {
    let texts = catalogue();
    let mut open = moving();
    let head = at_worn(&open, 0);
    open.moved(head, &texts);
    assert_eq!(open.status(), "artifact artifact 19");
    assert_eq!(open.held(), None);
    assert_eq!(open.cursor(), None);
    assert_eq!(open.press(head, (false, false), &texts), Answer::Refresh);
    let held = hero::Held {
        artifact: 19,
        spell: None,
        place: worn(0),
        at: Some(0),
    };
    assert_eq!(open.held(), Some(&held));
    assert_eq!(open.cursor(), Some(19));
    // The host's screen without it: the head and the misc 5 lit, fewer spell points at most,
    // which the original does not draw again (MCL-Q206); the status line kept.
    let mut without = a_screen();
    without.worn[0] = None;
    without.artifacts[0] = None;
    without.lit[0] = true;
    without.lit[18] = true;
    without.mana = [5, 10];
    given(&mut open, without.clone());
    assert_eq!(open.window.message.shown.texts[&hero::MANA_TEXT], "5/20");
    assert_eq!(open.status(), "artifact artifact 19");
    // The hover writes nothing while it is held.
    let back = centre(&open.window.message, PORTRAIT);
    assert!(open.moved(back, &texts));
    assert_eq!(open.status(), "artifact artifact 19");
    // A position that does not take it: nothing.
    let neck = at_worn(&open, 1);
    assert_eq!(open.press(neck, (false, false), &texts), Answer::Nothing);
    // The misc 5's artifact swapped through the cursor: the engine's move, its artifact held at
    // the helm's place.
    let misc = at_worn(&open, 18);
    assert_eq!(
        open.press(misc, (false, false), &texts),
        artifact_moved(worn(0), worn(18))
    );
    assert_eq!(
        open.held(),
        Some(&hero::Held {
            artifact: 74,
            ..held
        })
    );
    // The move refused (the turn's time ran out before it; E24 M6 T8, R2-8): none is held, neither
    // the one dropped nor the one the swap took off its position.
    let mut refused = open.clone();
    refused.move_refused();
    assert_eq!((refused.held(), refused.cursor()), (None, None));
    // Its screen: the helm at 18, the head empty and lit; the spell points still kept. The hover
    // again after it writes nothing (one held).
    let mut swapped = without.clone();
    swapped.worn[18] = Some(19);
    swapped.artifacts[18] = Some(19);
    swapped.lit = [false; hero::POSITIONS];
    swapped.lit[0] = true;
    given(&mut open, swapped.clone());
    assert_eq!(open.window.message.shown.texts[&hero::MANA_TEXT], "5/20");
    assert_eq!(open.status(), "artifact artifact 19");
    // Put back where it is off: no command, nothing held; the hover again writes the head's.
    open.moved(head, &texts);
    assert_eq!(open.press(head, (false, false), &texts), Answer::Refresh);
    assert_eq!((open.held(), open.cursor()), (None, None));
    let mut done = a_screen();
    done.worn[0] = Some(74);
    done.artifacts[0] = Some(74);
    done.worn[18] = Some(19);
    done.artifacts[18] = Some(19);
    given(&mut open, done);
    assert_eq!(open.status(), "artifact artifact 74");
    // A refresh not after an artifact's move draws the spell points (the same formation's click).
    assert_eq!(open.window.message.shown.texts[&hero::MANA_TEXT], "5/20");
}

#[test]
fn an_artifact_s_move_draws_the_spell_points_again_in_the_fixed_profile_alone() {
    // MCL-Q206: `hero_screen_redraw_stats` 0x4E16D0 leaves their text with its old most until a
    // refresh; play draws it with the primary skills, at the pick-up and at the drop alike.
    let texts = catalogue();
    for (bugs, held, dropped) in [
        (Bugs::Original, "5/20", "5/20"),
        (Bugs::Fixed, "5/10", "5/30"),
    ] {
        let mut screen = a_screen();
        screen.lit = [false; hero::POSITIONS];
        let window = hero::layout(&the_layout(), &screen, (0, true), &texts);
        let mut open = hero::Open::new(window, screen, Memory::new(bugs)).with_artifact_moves();
        let points = |open: &hero::Open| open.window.message.shown.texts[&hero::MANA_TEXT].clone();
        assert_eq!(points(&open), "5/20");
        let head = at_worn(&open, 0);
        assert_eq!(open.press(head, (false, false), &texts), Answer::Refresh);
        let mut without = a_screen();
        without.worn[0] = None;
        without.artifacts[0] = None;
        without.lit = [false; hero::POSITIONS];
        without.lit[0] = true;
        without.lit[18] = true;
        without.mana = [5, 10];
        given(&mut open, without);
        assert_eq!(points(&open), held, "{bugs:?}: picked up");
        let misc = at_worn(&open, 18);
        assert_eq!(
            open.press(misc, (false, false), &texts),
            artifact_moved(worn(0), worn(18))
        );
        let mut swapped = a_screen();
        swapped.mana = [5, 30];
        given(&mut open, swapped);
        assert_eq!(points(&open), dropped, "{bugs:?}: dropped");
    }
}

#[test]
fn a_held_artifact_goes_to_an_empty_position_and_the_book_and_the_catapult_stay() {
    let texts = catalogue();
    let mut open = moving();
    // The Spell Book's press: nothing (the book on the map is T5's); the Catapult's its box.
    assert_eq!(
        open.press(at_worn(&open, 17), (false, false), &texts),
        Answer::Nothing
    );
    assert!(matches!(
        open.press(at_worn(&open, 16), (false, false), &texts),
        Answer::Open(Opening::Told(_, Style::Ok))
    ));
    let mut open = moving();
    // An empty or a locked position picks nothing up.
    for p in [1, 2] {
        assert_eq!(
            open.press(at_worn(&open, p), (false, false), &texts),
            Answer::Nothing
        );
    }
    let misc = at_worn(&open, 18);
    assert_eq!(open.press(misc, (false, false), &texts), Answer::Refresh);
    let mut without = a_screen();
    without.worn[18] = None;
    without.artifacts[18] = None;
    without.lit[10] = true;
    given(&mut open, without);
    // Into the empty misc 2 (10): the engine's move, nothing held after it.
    assert_eq!(
        open.press(at_worn(&open, 10), (false, false), &texts),
        artifact_moved(worn(18), worn(10))
    );
    assert_eq!(open.held(), None);
    // The same formation's click after it draws the spell points again.
    let mut moved = a_screen();
    moved.mana = [5, 10];
    given(&mut open, moved);
    assert_eq!(open.window.message.shown.texts[&hero::MANA_TEXT], "5/20");
    let tight = centre(&open.window.message, TIGHT);
    open.press(tight, (false, false), &texts);
    assert_eq!(open.release(&texts), Answer::Changed);
    assert_eq!(open.window.message.shown.texts[&hero::MANA_TEXT], "5/10");
}

#[test]
fn a_carried_artifact_is_picked_up_inserted_or_refused() {
    let texts = catalogue();
    let mut open = moving();
    let place = |open: &hero::Open, k: u16| centre(&open.window.message, BACKPACK + k);
    // An empty place picks nothing up.
    assert_eq!(
        open.press(place(&open, 4), (false, false), &texts),
        Answer::Nothing
    );
    assert_eq!(
        open.press(place(&open, 1), (false, false), &texts),
        Answer::Refresh
    );
    assert_eq!(
        open.held(),
        Some(&hero::Held {
            artifact: 13,
            spell: None,
            place: carried(1),
            at: None,
        })
    );
    // The host's screen: the backpack without it.
    let mut without = a_screen();
    without.backpack = vec![7, 25];
    without.backpack_scrolls = vec![None; 2];
    without.carried = 2;
    given(&mut open, without.clone());
    // Back at its own index: no command.
    assert_eq!(
        open.press(place(&open, 1), (false, false), &texts),
        Answer::Refresh
    );
    assert_eq!(open.held(), None);
    // Picked again and dropped past the end: at the end (MCL-Q205).
    given(&mut open, a_screen());
    open.press(place(&open, 1), (false, false), &texts);
    given(&mut open, without.clone());
    assert_eq!(
        open.press(place(&open, 4), (false, false), &texts),
        artifact_moved(carried(1), carried(2))
    );
    // A refusal: its box, the artifact still held and the cursor the default under the box.
    let mut open = moving();
    open.press(at_worn(&open, 0), (false, false), &texts);
    let mut full = a_screen();
    full.refusal = Some(Refusal::Full);
    given(&mut open, full.clone());
    let refused = |open: &mut hero::Open| open.press(place(open, 0), (false, false), &texts);
    assert_eq!(
        refused(&mut open),
        Answer::Open(Opening::Told(Told::plain("full!".into()), Style::Ok))
    );
    full.refusal = Some(Refusal::Large);
    given(&mut open, full);
    assert_eq!(
        refused(&mut open),
        Answer::Open(Opening::Told(
            Told::plain("too large: artifact 19".into()),
            Style::Ok
        ))
    );
    assert!(open.held().is_some());
}

#[test]
fn the_arrows_rotate_the_backpack_by_one_move() {
    let texts = catalogue();
    let mut screen = a_screen();
    screen.backpack = vec![7, 13, 25, 31, 37];
    screen.backpack_scrolls = vec![None; 5];
    screen.carried = 7;
    screen.more = true;
    let click = |open: &mut hero::Open, id: u16| {
        let at = centre(&open.window.message, id);
        open.press(at, (false, false), &texts);
        open.release(&texts)
    };
    // Without the artifacts' moves (play's, T3c2b) nothing.
    let mut still = opened(screen.clone());
    assert_eq!(click(&mut still, RIGHT), Answer::Nothing);
    let mut open = opened(screen.clone()).with_artifact_moves();
    assert_eq!(
        click(&mut open, LEFT),
        artifact_moved(carried(6), carried(0))
    );
    given(&mut open, screen.clone());
    assert_eq!(
        click(&mut open, RIGHT),
        artifact_moved(carried(0), carried(6))
    );
    // With the second held off the backpack (the screen's six): the engine's indices past it,
    // the held one's index moved along.
    given(&mut open, screen.clone());
    let second = centre(&open.window.message, BACKPACK + 1);
    open.press(second, (false, false), &texts);
    let mut without = screen.clone();
    without.carried = 6;
    given(&mut open, without.clone());
    assert_eq!(
        click(&mut open, RIGHT),
        artifact_moved(carried(0), carried(6))
    );
    assert_eq!(open.held().map(|h| h.place), Some(carried(0)));
    given(&mut open, without.clone());
    assert_eq!(
        click(&mut open, LEFT),
        artifact_moved(carried(6), carried(0))
    );
    assert_eq!(open.held().map(|h| h.place), Some(carried(1)));
    // One held off a worn position: the backpack's own indices.
    let mut open = opened(screen.clone()).with_artifact_moves();
    open.press(at_worn(&open, 0), (false, false), &texts);
    given(&mut open, screen.clone());
    assert_eq!(
        click(&mut open, RIGHT),
        artifact_moved(carried(0), carried(6))
    );
    assert_eq!(open.held().map(|h| h.place), Some(worn(0)));
    // Five or fewer: nothing (the arrows disabled).
    let mut few = opened(a_screen()).with_artifact_moves();
    assert_eq!(click(&mut few, LEFT), Answer::Nothing);
}

#[test]
fn with_an_artifact_held_the_other_presses_take_nothing() {
    let texts = catalogue();
    let mut open = moving();
    open.press(at_worn(&open, 0), (false, false), &texts);
    let mut without = a_screen();
    without.worn[0] = None;
    without.artifacts[0] = None;
    without.quick = (0..2).map(|_| quick()).collect();
    given(&mut open, without);
    let message = open.window.message.clone();
    // The right button over an artifact, a primary skill or the portrait: nothing.
    for id in [WORN + 18, BACKPACK, hero::PRIMARY_ICONS, PORTRAIT] {
        let at = centre(&message, id);
        assert_eq!(
            open.press(at, (true, false), &texts),
            Answer::Nothing,
            "{id}"
        );
        if id != BACKPACK && id != WORN + 18 {
            assert_eq!(
                open.press(at, (false, false), &texts),
                Answer::Nothing,
                "{id}"
            );
        }
    }
    // A kingdom row's left press: nothing; its right one its quick view.
    let row = centre(&message, LIST);
    assert_eq!(open.press(row, (false, false), &texts), Answer::Nothing);
    assert_eq!(
        open.press(row, (true, false), &texts),
        Answer::Open(Opening::Quick(0))
    );
    assert_eq!(open.right_release(&texts), Answer::Nothing);
    // The army's right press and a button's still show theirs.
    assert!(matches!(
        open.press(centre(&message, FRAMES), (true, false), &texts),
        Answer::Open(Opening::Creature { held: true, .. })
    ));
    assert!(matches!(
        open.press(centre(&message, TIGHT), (true, false), &texts),
        Answer::Open(Opening::Told(_, Style::Popup))
    ));
    // A right press on no item and its release: nothing either. No right press or release puts
    // the held artifact back (MCL-Q226: the original's kept in play, hero_screen_proc 0x4DD5C9).
    let nowhere = [message.dialog.place[0] + 1, message.dialog.place[1] + 1];
    assert_eq!(open.press(nowhere, (true, false), &texts), Answer::Nothing);
    assert_eq!(open.right_release(&texts), Answer::Nothing);
    assert_eq!(open.held().map(|h| h.place), Some(worn(0)));
    // Without the artifacts' moves a worn or carried press picks nothing up.
    let mut still = opened(a_screen());
    for id in [WORN, BACKPACK] {
        let at = centre(&still.window.message, id);
        assert_eq!(still.press(at, (false, false), &texts), Answer::Nothing);
    }
}

// T3c2b1 (design §6.13): SoD's combinations' questions.

#[test]
fn a_drop_completes_a_combination_where_the_position_s_artifact_leaves() {
    let (_, manifest) = game();
    let texts = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let (captain, necklace, hat, alliance) = (
        artifact_number("base:sea_captains_hat"),
        artifact_number("base:necklace_of_ocean_guidance"),
        artifact_number("sod:admirals_hat"),
        artifact_number("sod:angelic_alliance"),
    );
    let mut worn = [None; hero::POSITIONS];
    worn[2] = Some(necklace);
    // The hat on the head completes the Admiral's Hat; over the necklace it would not.
    let dropped = hero::dropped(&sources, &worn, captain);
    assert_eq!(dropped[0], Some(Dropped::Completes(hat)));
    assert_eq!(dropped[2], None);
    // A combination anywhere: itself; any other artifact nothing.
    assert_eq!(
        hero::dropped(&sources, &worn, alliance),
        [Some(Dropped::Whole(alliance)); hero::POSITIONS]
    );
    assert_eq!(hero::dropped(&sources, &worn, 7), [None; hero::POSITIONS]);
    // The question: GENRLTXT 733 with the combination's name and picture, centred, yes/no.
    assert_eq!(
        hero::assembly(&texts, 136),
        Told {
            text: "make artifact 136?".into(),
            picture: Some((8, 136)),
            top: None,
            asks: true,
        }
    );
}

// T3c2b2 (design §6.14): the close's give-back remembers a combination, never asks.

#[test]
fn the_close_s_give_back_remembers_a_combination_or_the_one_a_part_completes_where_it_goes() {
    let mut screen = a_screen();
    // The positions as the engine numbers them, the neck's (2) the engine's 7.
    screen.positions[2] = 7;
    let worn = |position| ArtifactPlace::Worn { position };
    let carried = ArtifactPlace::Backpack { index: 3 };
    // Nothing held, or an artifact of no combination: nothing remembered.
    assert_eq!(hero::given_back(&screen, worn(7)), None);
    // A part completing the Admiral's Hat (136) on the neck: remembered there alone.
    screen.dropped[2] = Some(Dropped::Completes(136));
    assert_eq!(hero::given_back(&screen, worn(7)), Some(136));
    assert_eq!(hero::given_back(&screen, worn(2)), None);
    assert_eq!(hero::given_back(&screen, carried), None);
    // A combination anywhere, carried too: its own.
    screen.dropped = [Some(Dropped::Whole(129)); hero::POSITIONS];
    assert_eq!(hero::given_back(&screen, carried), Some(129));
}

/// The question over `open` answered by a click on its yes (`yes`) or its no.
fn answered(open: &mut hero::Open, yes: bool) -> Answer {
    let texts = catalogue();
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let asked = message::told(
        &layout.message,
        (&font, &font),
        "asked?",
        Style::OkCancel,
        &[],
        (0, Bugs::Fixed),
    );
    let button = centre(&asked, if yes { message::YES } else { message::NO });
    let child = Some(Child::Told(message::Open::new(asked)));
    assert_eq!(open.give(child, &texts), Answer::Changed);
    open.press(button, (false, false), &texts);
    open.release(&texts)
}

#[test]
fn a_right_press_s_question_yes_assembles_or_disassembles_at_the_position() {
    let texts = catalogue();
    let mut screen = a_screen();
    screen.asks[0] = Some(Ask::Assemble(136));
    screen.asks[18] = Some(Ask::Disassemble);
    screen.positions[18] = 40;
    let mut open = opened(screen.clone());
    let question = |open: &mut hero::Open, p: u16| {
        let at = at_worn(open, p);
        let asked = open.press(at, (true, false), &texts);
        assert!(matches!(
            asked,
            Answer::Open(Opening::Told(_, Style::OkCancel))
        ));
    };
    // Its no: nothing (no drop's move waits for it).
    question(&mut open, 0);
    assert_eq!(open.pending(), []);
    assert_eq!(answered(&mut open, false), Answer::Changed);
    // Its yes: the engine's assembly at the part's position, the spell points' text kept.
    question(&mut open, 0);
    assert_eq!(
        answered(&mut open, true),
        managed(Manage::Assemble { hero: 4, at: 0 })
    );
    let mut fewer = screen.clone();
    fewer.mana = [5, 10];
    given(&mut open, fewer);
    assert_eq!(open.window.message.shown.texts[&hero::MANA_TEXT], "5/20");
    // A combination's: its disassembly at its engine's position.
    question(&mut open, 18);
    assert_eq!(answered(&mut open, false), Answer::Changed);
    question(&mut open, 18);
    assert_eq!(
        answered(&mut open, true),
        managed(Manage::Disassemble { hero: 4, at: 40 })
    );
    // A box that asks nothing (a button's text): its close nothing.
    let tight = centre(&open.window.message, TIGHT);
    assert!(matches!(
        open.press(tight, (true, false), &texts),
        Answer::Open(Opening::Told(_, Style::Popup))
    ));
}

/// [`a_screen`] open with the artifacts' moves, the misc 5's artifact (74) held, the head and
/// the misc 5 lit and the drops' facts `dropped` there.
fn holding(dropped: [Option<Dropped>; hero::POSITIONS]) -> hero::Open {
    let texts = catalogue();
    let mut open = moving();
    open.press(at_worn(&open, 18), (false, false), &texts);
    let mut without = a_screen();
    without.worn[18] = None;
    without.artifacts[18] = None;
    without.lit[0] = true;
    without.lit[18] = true;
    without.dropped = dropped;
    given(&mut open, without);
    open
}

#[test]
fn a_drop_that_completes_a_combination_asks_once_per_player_and_combination() {
    let texts = catalogue();
    let mut dropped = [None; hero::POSITIONS];
    dropped[0] = Some(Dropped::Completes(136));
    dropped[18] = Some(Dropped::Completes(136));
    // The swap on the head asks first: the move at the answer, the helm held after it.
    let mut open = holding(dropped);
    let asked = open.press(at_worn(&open, 0), (false, false), &texts);
    assert_eq!(
        asked,
        Answer::Open(Opening::Told(hero::assembly(&texts, 136), Style::OkCancel))
    );
    assert_eq!(open.held().map(|h| h.artifact), Some(19));
    assert_eq!(
        open.combinations().iter().copied().collect::<Vec<_>>(),
        [136]
    );
    let swap = || -> GameCommand {
        GameCommand::Manage {
            manage: Manage::Artifact {
                from: ArtifactAt {
                    hero: 4,
                    place: worn(18),
                },
                to: ArtifactAt {
                    hero: 4,
                    place: worn(0),
                },
            },
        }
    };
    let assemble = GameCommand::Manage {
        manage: Manage::Assemble { hero: 4, at: 0 },
    };
    assert_eq!(
        answered(&mut open, true),
        Answer::Commands(vec![swap(), assemble.clone()])
    );
    // Asked: a second drop completing it asks nothing (the player's memory, given to the next
    // screen too).
    let mut again = holding(dropped).with_combinations(open.combinations().clone());
    assert_eq!(
        again.press(at_worn(&again, 0), (false, false), &texts),
        Answer::Command(swap())
    );
    // Its no: the move alone.
    let mut open = holding(dropped);
    open.press(at_worn(&open, 0), (false, false), &texts);
    assert_eq!(answered(&mut open, false), Answer::Command(swap()));
    // Back where it was off: the assembly alone at a yes, nothing moved at a no.
    let mut open = holding(dropped);
    open.press(at_worn(&open, 18), (false, false), &texts);
    assert_eq!(open.held(), None);
    assert_eq!(
        answered(&mut open, true),
        managed(Manage::Assemble { hero: 4, at: 18 })
    );
    let mut open = holding(dropped);
    open.press(at_worn(&open, 18), (false, false), &texts);
    assert_eq!(answered(&mut open, false), Answer::Refresh);
}

#[test]
fn a_combination_dropped_is_remembered_without_a_question() {
    let texts = catalogue();
    let mut dropped = [Some(Dropped::Whole(129)); hero::POSITIONS];
    dropped[18] = None;
    let mut open = holding(dropped);
    assert_eq!(
        open.press(at_worn(&open, 0), (false, false), &texts),
        artifact_moved(worn(18), worn(0))
    );
    assert_eq!(
        open.combinations().iter().copied().collect::<Vec<_>>(),
        [129]
    );
    // A drop without a fact (no SoD combination there): nothing remembered.
    let mut open = holding(dropped);
    assert_eq!(
        open.press(at_worn(&open, 18), (false, false), &texts),
        Answer::Refresh
    );
    assert!(open.combinations().is_empty());
}

// E24 M8 T5b2c3a (design-m8 §8.25): the screen on another player's turn.
#[test]
fn on_another_s_turn_the_screen_changes_nothing() {
    let texts = catalogue();
    let mut screen = an_army();
    screen.worn[16] = Some(3);
    screen.artifacts[16] = Some(3);
    screen.backpack = vec![7, 13, 25, 31, 37];
    screen.backpack_scrolls = vec![None; 5];
    screen.carried = 7;
    screen.more = true;
    screen.knows_tactics = true;
    screen.dismiss = true;
    screen.asks[0] = Some(Ask::Assemble(136));
    screen.waiting = true;
    let mut open = opened(screen.clone()).with_artifact_moves();
    // The refresh's states (0x4E2107): the army's slots, Dismiss, Loose, Tight and Tactics
    // disabled, Split as ever; the backpack's arrows too (MCL-Q103 (a)); Exit not.
    let state = |open: &hero::Open, id| open.window.message.shown.state(id);
    let slots = (0..hero::SLOTS).map(|s| FRAMES + u16::try_from(s).unwrap());
    for id in slots.chain([DISMISS, LOOSE, TIGHT, TACTICS, SPLIT, LEFT, RIGHT]) {
        assert!(state(&open, id).disabled, "item {id}");
    }
    assert!(state(&open, TIGHT).selected && !state(&open, hero::EXIT).disabled);
    // The army's presses select nothing; a worn or carried artifact is not picked up.
    let press = |open: &mut hero::Open, at, right| open.press(at, (right, false), &texts);
    let slot = centre(&open.window.message, FRAMES);
    assert_eq!(press(&mut open, slot, false), Answer::Nothing);
    assert!(frames_shown(&open).is_empty());
    let worn = at_worn(&open, 0);
    assert_ne!(press(&mut open, worn, false), Answer::Refresh);
    let carried = centre(&open.window.message, BACKPACK);
    assert_eq!(press(&mut open, carried, false), Answer::Nothing);
    assert!(open.held().is_none());
    // The arrows and Dismiss take no click.
    for id in [LEFT, RIGHT, DISMISS] {
        let at = centre(&open.window.message, id);
        open.press(at, (false, false), &texts);
        assert_eq!(open.release(&texts), Answer::Nothing, "item {id}");
    }
    // A worn combination's right press: its description alone, no question; its close nothing.
    assert!(matches!(
        press(&mut open, worn, true),
        Answer::Open(Opening::Told(_, Style::Popup))
    ));
    assert_eq!(open.pending(), []);
    // A stack's right press still its creature's popup; a kingdom row still its hero's screen.
    let mut open = opened(screen.clone()).with_artifact_moves();
    assert!(matches!(
        press(&mut open, slot, true),
        Answer::Open(Opening::Creature { held: true, .. })
    ));
    let mut open = opened(screen.clone()).with_artifact_moves();
    let row = centre(&open.window.message, LIST);
    assert_eq!(press(&mut open, row, false), Answer::Hero(0));
    // On the viewer's own turn the same screen's slot selects and its combination asks.
    screen.waiting = false;
    let mut open = opened(screen).with_artifact_moves();
    assert_eq!(press(&mut open, slot, false), Answer::Changed);
    assert_eq!(frames_shown(&open), [0]);
    assert!(matches!(
        press(&mut open, worn, true),
        Answer::Open(Opening::Told(_, Style::OkCancel))
    ));
}

#[test]
fn a_button_down_reports_its_press_sample_once_a_disabled_one_none() {
    // E24 M7 T8b (`h3_ui::press`): Split disabled with nothing selected: none; Exit's press its
    // `button.wav`, taken once, its release none.
    let texts = catalogue();
    let mut open = opened(an_army());
    assert!(open.window.message.shown.state(SPLIT).disabled);
    let split = centre(&open.window.message, SPLIT);
    open.moved(split, &texts);
    open.press(split, (false, false), &texts);
    open.release(&texts);
    assert!(open.sounds().is_empty());
    let exit = centre(&open.window.message, hero::EXIT);
    open.moved(exit, &texts);
    open.press(exit, (false, false), &texts);
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    assert!(open.sounds().is_empty());
    open.release(&texts);
    assert!(open.sounds().is_empty());
}

/// Gelu's own Archers' creature dialog on his screen (E24 M6, design-m6 §6.71; 0x4DDA3F): its
/// Upgrade asks its question, whose yes is the engine's upgrade; the Pikemen's, and the held
/// dialog, have none; one whose question does not lay out does not open.
#[test]
fn a_specialist_s_screen_upgrades_its_stack() {
    let (view, manifest) = game_of(
        r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2, type = 148, map_army = [[2, 3], [0, 9]] },
    { at = [14, 12], owner = 1, class = 9 },
]
view = [0, 0, 0]
"#,
    );
    let texts = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let layout =
        AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap();
    let font = font();
    let boxed = |text: &str| {
        let fonts = (&font, &font);
        let style = Style::OkCancel;
        message::told(&layout.message, fonts, text, style, &[], (0, Bugs::Fixed))
    };
    let (dismiss, upgrade) = (boxed("Dismiss?"), boxed("Upgrade?"));
    let asks = |_: &creature::Upgrade| Some(upgrade.clone());
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml"),
    );
    let art = h3_map_view::tables::parse(&text.unwrap()).unwrap().map;
    let art = art.unwrap().status;
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &dismiss,
        upgrade: &asks,
        split: &layout.split,
        quests: &layout.quest_log,
        quick: (&layout.hero_quick_view, &art),
        told: &|_, _| None,
        player: 0,
    };
    let gelu = at(&view, 10, 10);
    let screen = screen_of(&view, &manifest, gelu).unwrap();
    let window = hero::layout(&layout.hero, &screen, (0, true), &texts);
    let mut open = hero::Open::new(window, screen, Memory::new(Bugs::Fixed));
    let modal = |slot| Opening::Creature {
        slot,
        dismiss: true,
        held: false,
    };
    let button = |child: &Option<Child>| match child {
        Some(Child::Creature(c)) => c.modal.open.message.dialog.item(stats::UPGRADE).is_some(),
        _ => false,
    };
    assert!(!button(&hero::child(&mut open, &kit, &view, modal(1))));
    let held = Opening::Creature {
        slot: 0,
        dismiss: false,
        held: true,
    };
    let held = hero::child(&mut open, &kit, &view, held);
    let Some(Child::Held(held)) = held else {
        panic!("{held:?}");
    };
    assert!(held.dialog.item(stats::UPGRADE).is_none());
    let lacks = Kit {
        upgrade: &|_| None,
        ..kit
    };
    assert!(hero::child(&mut open, &lacks, &view, modal(0)).is_none());
    let child = hero::child(&mut open, &kit, &view, modal(0));
    assert!(button(&child));
    open.give(child, &texts);
    let over = |open: &hero::Open, id: u16| match open.child() {
        Some(Child::Creature(c)) => centre(&c.modal.open.message, id),
        other => panic!("{other:?}"),
    };
    let point = over(&open, stats::UPGRADE);
    assert_eq!(open.press(point, (false, false), &texts), Answer::Changed);
    assert_eq!(open.release(&texts), Answer::Changed);
    let Some(Child::Creature(c)) = open.child() else {
        panic!("closed");
    };
    assert_eq!(c.asked.as_ref().unwrap().message, upgrade);
    assert_eq!(open.key(Scan::plain(RETURN), "r", &texts), Answer::Changed);
    let target = (rules().core()).creature_by_key("ab:sharpshooter").unwrap();
    let manage = Manage::Upgrade {
        hero: gelu,
        slot: 0,
        target: target.raw(),
    };
    let command = GameCommand::Manage { manage };
    assert_eq!(open.key_up("r", &texts), Answer::Command(command));
    assert!(open.child().is_none());
}
