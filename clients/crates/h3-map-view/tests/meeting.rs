//! `h3_map_view::meeting` (E24 M6 T4b1, `docs/epics/E24-design-m6.md` §6.16): what the meeting's
//! exchange screen shows of two of the viewer's heroes in the engine's view, on a game the engine
//! builds on a writer's map with the repository's packs and the committed asset tables (no
//! original data, an invented pack) and plays a step on (the visitor onto the other: the engine's
//! meeting), its items as the executable builds them with what the open gives them, and its status
//! line; since T4b2a (§6.17) the boxes its presses show over it and the portraits' hero screens.
//! Integration tests, not the module's own: its code is then measured in one build of the
//! library alone (the coverage gate counts the library's test build and the one these link apart).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, GameState, NoopSink, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::{self, Sources};
use h3_map_view::engine;
use h3_map_view::hero::{self, Ask, Child, HeroLayout, Kit, Portraits, Told};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::meeting::{
    self, ARMY, Answer, BACKGROUND, BACKPACK, COUNTS, EXPERIENCE, EXPERIENCE_ICON, LEFT, LUCK,
    MANA, MANA_ICON, MORALE, Meeting, MeetingLayout, NAME, OK, Open, Opening, PORTRAIT, PRIMARY,
    PRIMARY_ICONS, Pressed, QUESTS, RIGHT, SKILLS, SPECIALTY, SPLIT, STATUS, STATUS_BACK, UNDER,
    WORN,
};
use h3_protocol::map::game::{command_to_engine, manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    AdventureCommand, Decision, GameCommand, GameManifest, GameObservation, MapIdentity, Pos,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;
use h3_view::tables::{self, Tables};

/// Red's Knight (the visitor) beside Red's Ranger: the Knight with three stacks, Leadership,
/// Archery and Wisdom, a helm, an axe and a ring worn, two artifacts carried; the Ranger with two
/// stacks, Tactics, the Spell Book and the Catapult worn and a backpack of six; Blue's far off.
const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 0, experience = 700, map_army = [[0, 12], [2, 7], [4, 3]], map_secondary = [[6, 2], [1, 3], [7, 1]], worn = [[0, 19], [3, 7], [6, 94]], backpack = [20, 8] },
    { at = [11, 10], class = 2, experience = 300, map_army = [[14, 5], [16, 4]], map_secondary = [[19, 1]], worn = [[17, 0]], backpack = [7, 13, 19, 25, 31, 37] },
    { at = [30, 30], owner = 1, class = 9 },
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
        ("primary-skill", 4),
        ("artifact", 145),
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
                            "box": {BOXES} }},
                  "status": {{ "thousands": "{{{{thousands}}}}k" }},
                  "meeting": {{ "title": "{{{{hero}}}}, level {{{{level}}}} {{{{class}}}}",
                                "hint": {{ "army": "view {{{{creature}}}}" }},
                                "box": {{ "untraded": "not traded" }} }} }},
        "hero-specialty-text": {{ "0": "zero's text", "16": "elves' text" }},
        "artifact-text": {{ "7": "seven's", "19": "helm's" }} }}"#
    );
    Catalogue {
        packs: vec![Pack::from_json("en", &json).unwrap()],
    }
}

/// The status line's messages, each naming itself.
const HINTS: &str = r#"{ "quests": "quests", "primary": "primary {{skill}}",
    "morale_good": "morale good", "morale_neutral": "morale neutral", "morale_bad": "morale bad",
    "luck_good": "luck good", "luck_neutral": "luck neutral", "luck_bad": "luck bad",
    "experience": "experience", "empty": "empty", "spells": "spells",
    "artifact": "artifact {{artifact}}", "skill": "skill {{level}} {{skill}}", "mana": "mana",
    "split": "split {{creature}}", "specialty": "specialty",
    "portrait": "{{hero}} the {{class}}" }"#;

/// The hero screen's boxes' messages, each naming itself.
const BOXES: &str = r#"{ "primary_attack": "attack's", "primary_defense": "defense's",
    "primary_power": "power's", "primary_knowledge": "knowledge's",
    "experience": "level {{level}}, next {{next}}, now {{experience}}",
    "mana": "{{hero}}: {{mana}} of {{most}}", "button_split": "split'", "disassemble": "apart?" }"#;

/// The engine's game on the writer's `map` with Red's hero at `(x, y)` stepped by `by`: Red's view
/// after the step and the manifest.
fn met(map: &str, (x, y): (u16, u16), by: [i16; 2]) -> (GameObservation, GameManifest) {
    let rules = rules();
    let (map, extras) = h3_map_view::situation::Situation::parse(map)
        .unwrap()
        .build(&BTreeMap::new(), &[])
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let mut state = GameState::new(rules, &setup, 7).unwrap();
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(&bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    let red = PlayerId::new(0);
    let view = observe(&state, rules, Viewer::Player(red));
    let hero = at(&view, x, y);
    let to = Pos {
        x: x.checked_add_signed(by[0]).unwrap(),
        y: y.checked_add_signed(by[1]).unwrap(),
        level: 0,
    };
    let command = GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero,
            path: vec![to],
        },
    };
    h3_game::apply(
        &mut state,
        rules,
        Actor::Player(red),
        command_to_engine(command).unwrap(),
        &mut NoopSink,
    )
    .unwrap();
    (
        observe(&state, rules, Viewer::Player(red)),
        manifest(rules, identity),
    )
}

/// The layout's `[hero]` and `[meeting]`.
fn layouts() -> (HeroLayout, MeetingLayout) {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/layouts/adventure.toml"),
    )
    .unwrap();
    let table: toml::Table = toml::from_str(&text).unwrap();
    (
        table["hero"].clone().try_into().unwrap(),
        table["meeting"].clone().try_into().unwrap(),
    )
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

fn meeting_of(view: &GameObservation, manifest: &GameManifest) -> Option<Meeting> {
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
    meeting::of(&sources, view, (&layouts().0, portraits))
}

/// The meeting of [`MAP`]: the Knight stepped right onto the Ranger.
fn the_meeting() -> (GameObservation, Meeting) {
    let (view, manifest) = met(MAP, (10, 10), [1, 0]);
    let shown = meeting_of(&view, &manifest).unwrap();
    (view, shown)
}

/// The item `id` of `items` (the first).
fn item(items: &[Item], id: u16) -> &Item {
    items.iter().find(|i| i.id() == id).unwrap()
}

/// An item's corner and size.
fn area(items: &[Item], id: u16) -> ([i32; 2], [i32; 2]) {
    item(items, id).area().unwrap()
}

#[test]
fn it_shows_both_heroes_of_the_engine_s_meeting() {
    let (view, shown) = the_meeting();
    let [visitor, visited] = &shown.heroes;
    assert_eq!(
        view.decision,
        Some(Decision::Meeting {
            heroes: [visitor.hero, visited.hero]
        })
    );
    // The visitor (the Knight) on the left, the visited (the Ranger) on the right; both Red's.
    assert_eq!((visitor.owner, visited.owner), (0, 0));
    assert!(!shown.ally);
    assert_eq!(
        visitor.army[..3],
        [Some((0, 12)), Some((2, 7)), Some((4, 3))]
    );
    assert_eq!(visited.army[..2], [Some((14, 5)), Some((16, 4))]);
    assert_eq!(visitor.skills.len(), 3);
    assert_eq!(visited.backpack, [7, 13, 19, 25, 31]);
    assert!(visited.more && !visitor.more);
}

#[test]
fn no_meeting_shows_nothing() {
    // Before the step: no decision.
    let (view, manifest) = met(MAP, (10, 10), [0, 1]);
    assert_eq!(view.decision, None);
    assert_eq!(meeting_of(&view, &manifest), None);
    // A meeting whose hero the hero screen would not show (not on the map): none.
    let (view, manifest) = met(MAP, (10, 10), [1, 0]);
    let Some(Decision::Meeting { heroes }) = view.decision else {
        panic!("no meeting");
    };
    for wrong in [[999, heroes[1]], [heroes[0], 999]] {
        let mut other = view.clone();
        other.decision = Some(Decision::Meeting { heroes: wrong });
        assert_eq!(meeting_of(&other, &manifest), None);
    }
}

#[test]
fn the_items_are_the_executable_s_in_its_order() {
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let laid = meeting::layout(&layout, &shown, (0, true), &catalogue());
    let items = &laid.dialog.items;
    assert_eq!(laid.dialog.place, [0, 0]);
    assert_eq!(laid.dialog.shadow, None);
    // The order `swap_screen_create` makes them in (the chat's and the trade's items not built).
    let mut order: Vec<u16> = vec![BACKGROUND, 115, 116, 117, 118];
    for side in [0, 1] {
        order.extend([105 + side, 111 + side, 113 + side, 107 + side, 109 + side]);
        order.extend((0..4).map(|k| PRIMARY + 5 * side + k));
        order.extend([NAME + side, EXPERIENCE + side, MANA + side, QUESTS + side]);
        order.extend([SPLIT + side, LEFT + side, RIGHT + side]);
    }
    order.extend([PORTRAIT, PORTRAIT + 1]);
    for side in [0, 1] {
        order.extend((0..7).map(|s| ARMY + 7 * side + s));
        order.extend((0..7).map(|s| COUNTS + 7 * side + s));
    }
    order.extend((0..38).map(|p| UNDER + p));
    order.extend((0..38).map(|p| WORN + p));
    order.extend((0..10).map(|k| BACKPACK + k));
    order.extend((0..16).map(|k| SKILLS + k));
    order.extend([STATUS_BACK, STATUS, OK]);
    assert_eq!(items.iter().map(Item::id).collect::<Vec<_>>(), order);
    // Each side's places (the visited's: x + 491, 490, 94 and y − 1, 511, 730, 431).
    for (id, at, size) in [
        (BACKGROUND, [0, 0], [800, 600]),
        (PRIMARY_ICONS + 3, [384, 125], [32, 32]),
        (SPECIALTY, [67, 45], [32, 32]),
        (SPECIALTY + 1, [558, 45], [32, 32]),
        (EXPERIENCE_ICON + 1, [593, 45], [32, 32]),
        (MANA_ICON, [139, 45], [32, 32]),
        (MORALE + 1, [666, 45], [30, 20]),
        (LUCK, [212, 45], [30, 20]),
        (PRIMARY + 1, [330, 63], [46, 20]),
        (PRIMARY + 5 + 3, [424, 134], [46, 20]),
        (NAME, [44, 17], [200, 20]),
        (NAME + 1, [555, 17], [200, 20]),
        (EXPERIENCE + 1, [593, 63], [32, 20]),
        (MANA, [139, 63], [32, 20]),
        (QUESTS + 1, [740, 44], [52, 36]),
        (SPLIT, [10, 132], [48, 30]),
        (LEFT + 1, [477, 515], [22, 46]),
        (RIGHT, [299, 515], [22, 46]),
        (PORTRAIT, [257, 13], [58, 64]),
        (PORTRAIT + 1, [485, 13], [58, 64]),
        (ARMY + 6, [285, 131], [32, 32]),
        (ARMY + 7, [487, 131], [32, 32]),
        (COUNTS + 7 + 6, [704, 153], [29, 20]),
        // The worn positions at the hero screen's places moved by (−270, 158).
        (WORN, [174, 180], [44, 44]),
        (WORN + 19 + 1, [665, 392], [44, 44]),
        (UNDER + 18, [46, 445], [44, 44]),
        (UNDER + 19 + 17, [707, 461], [44, 44]),
        (BACKPACK + 4, [252, 515], [44, 44]),
        (BACKPACK + 5, [500, 515], [44, 44]),
        (SKILLS + 7, [282, 87], [32, 32]),
        (SKILLS + 8, [484, 87], [32, 32]),
        (STATUS_BACK, [4, 578], [724, 18]),
        (STATUS, [4, 578], [724, 18]),
        (OK, [732, 567], [64, 30]),
    ] {
        assert_eq!(area(items, id), (at, size), "item {id}");
    }
    // The names' alignment: the visitor's right, the visited's left; the counts' font tiny.
    let Item::Label(name) = item(items, NAME) else {
        panic!()
    };
    assert_eq!(
        (name.font.as_str(), name.colour, name.align),
        ("smalfont.fnt", 1, 2)
    );
    let Item::Label(name) = item(items, NAME + 1) else {
        panic!()
    };
    assert_eq!(name.align, 0);
    let Item::Label(count) = item(items, COUNTS) else {
        panic!()
    };
    assert_eq!((count.font.as_str(), count.align), ("tiny.fnt", 2));
    let Item::Picture(background) = item(items, BACKGROUND) else {
        panic!()
    };
    assert_eq!(background.picture, "trade2.pcx");
}

#[test]
fn before_sod_and_with_an_ally_s_hero() {
    let (_, mut shown) = the_meeting();
    let (_, layout) = layouts();
    let laid = meeting::layout(&layout, &shown, (0, false), &catalogue());
    let items = &laid.dialog.items;
    // No fifth misc position (45, 64, 168, 187), the other background.
    for id in [45, 64, 168, 187] {
        assert!(items.iter().all(|i| i.id() != id), "item {id}");
    }
    assert_eq!(items.len(), 1 + 4 + 2 * 16 + 2 + 28 + 4 * 18 + 10 + 16 + 3);
    let Item::Picture(background) = item(items, BACKGROUND) else {
        panic!()
    };
    assert_eq!(background.picture, "trade.pcx");
    // The visited hero another owner's: the right arrow over the middle, second.
    shown.ally = true;
    let laid = meeting::layout(&layout, &shown, (2, true), &catalogue());
    let Item::Picture(arrow) = &laid.dialog.items[1] else {
        panic!()
    };
    assert_eq!(
        (arrow.id, arrow.picture.as_str(), arrow.at, arrow.size),
        (BACKGROUND, "trarrowr.pcx", [366, 250], Some([67, 271]))
    );
    assert_eq!(laid.shown.players.get(&BACKGROUND), Some(&2));
}

#[test]
fn the_open_fills_both_sides() {
    let (_, mut shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = meeting::layout(&layout, &shown, (0, true), &texts);
    let s = &laid.shown;
    let [visitor, visited] = &shown.heroes;
    assert_eq!(s.players.get(&BACKGROUND), Some(&0));
    for (side, screen) in [(0, visitor), (1, visited)] {
        assert_eq!(s.pictures.get(&(PORTRAIT + side)), Some(&screen.portrait));
        assert_eq!(
            s.texts.get(&(NAME + side)).unwrap(),
            &format!("{}, level 1 {}", screen.name, screen.class)
        );
        assert_eq!(
            s.texts.get(&(EXPERIENCE + side)).unwrap(),
            &screen.experience.to_string()
        );
        assert_eq!(
            s.texts.get(&(MANA + side)).unwrap(),
            &screen.mana[0].to_string()
        );
        assert_eq!(s.frames.get(&(SPECIALTY + side)), Some(&screen.specialty));
        let shift = |v: i8| u32::try_from(i32::from(v) + 3).unwrap();
        assert_eq!(s.frames.get(&(MORALE + side)), Some(&shift(screen.morale)));
        assert_eq!(s.frames.get(&(LUCK + side)), Some(&shift(screen.luck)));
        assert!(s.state(SPLIT + side).disabled);
        for (k, value) in screen.primary.iter().enumerate() {
            let id = PRIMARY + 5 * side + u16::try_from(k).unwrap();
            assert_eq!(s.texts.get(&id).unwrap(), &value.to_string());
        }
        for (k, skill) in screen.skills.iter().enumerate() {
            let id = SKILLS + 8 * side + u16::try_from(k).unwrap();
            assert_eq!(s.frames.get(&id), Some(&skill.frame));
        }
        // The layers under the worn positions all hidden.
        for p in 0..19 {
            assert!(s.state(UNDER + 19 * side + p).hidden);
        }
    }
    // The visitor: three stacks, slots 3 to 6 hidden; three skills, places 3 to 7 hidden; the
    // helm, the axe and the ring worn, the Catapult; two carried, places 2 to 4 hidden, its
    // arrows disabled.
    assert_eq!(s.frames.get(&ARMY), Some(&2));
    assert_eq!(s.texts.get(&COUNTS).unwrap(), "12");
    assert!(s.state(ARMY + 3).hidden && s.state(COUNTS + 3).hidden);
    assert!(s.state(SKILLS + 3).hidden && !s.state(SKILLS + 2).hidden);
    assert_eq!(s.frames.get(&WORN), Some(&19));
    assert_eq!(s.frames.get(&(WORN + 16)), Some(&3));
    assert!(s.state(WORN + 1).hidden);
    assert_eq!(s.frames.get(&(BACKPACK + 1)), Some(&8));
    assert!(s.state(BACKPACK + 2).hidden);
    assert!(s.state(LEFT).disabled && s.state(RIGHT).disabled);
    // The visited: its first five carried of six, both arrows enabled; the book worn (frame 0).
    assert_eq!(s.frames.get(&(BACKPACK + 5 + 4)), Some(&31));
    assert!(!s.state(LEFT + 1).disabled && !s.state(RIGHT + 1).disabled);
    assert_eq!(s.frames.get(&(WORN + 19 + 17)), Some(&0));
    assert_eq!(s.texts.get(&STATUS).unwrap(), "");
    // From 10 000 on the experience in thousands, truncated ("%dk").
    shown.heroes[1].experience = 12_999;
    let laid = meeting::layout(&layout, &shown, (0, true), &texts);
    assert_eq!(laid.shown.texts.get(&(EXPERIENCE + 1)).unwrap(), "12k");
}

#[test]
fn the_status_line_names_each_item() {
    let (_, mut shown) = the_meeting();
    let texts = catalogue();
    let [visitor, visited] = shown.heroes.clone();
    let hint = |shown: &Meeting, id: u16| meeting::hint(shown, id, "kept", &texts);
    for (id, expected) in [
        (PORTRAIT, format!("{} the {}", visitor.name, visitor.class)),
        (
            PORTRAIT + 1,
            format!("{} the {}", visited.name, visited.class),
        ),
        (PRIMARY, "primary primary-skill 0".into()),
        (PRIMARY + 5 + 3, "primary primary-skill 3".into()),
        (PRIMARY_ICONS + 2, "primary primary-skill 2".into()),
        // An army slot's creature's plural; an empty slot nothing.
        (ARMY + 1, "view many 2".into()),
        (ARMY + 7 + 1, "view many 16".into()),
        (ARMY + 3, String::new()),
        // A worn position's artifact, the Spell Book's, an empty one's.
        (WORN, "artifact artifact 19".into()),
        (WORN + 19 + 17, "spells".into()),
        (WORN + 1, "empty".into()),
        // A backpack place's.
        (BACKPACK + 1, "artifact artifact 8".into()),
        (BACKPACK + 2, "empty".into()),
        (BACKPACK + 5, "artifact artifact 7".into()),
        // A skill's level and name; past the hero's skills the message buffer.
        (
            SKILLS,
            format!(
                "skill {} {}",
                visitor.skills[0].level, visitor.skills[0].name
            ),
        ),
        (
            SKILLS + 8,
            format!(
                "skill {} {}",
                visited.skills[0].level, visited.skills[0].name
            ),
        ),
        (SKILLS + 3, "kept".into()),
        (SKILLS + 8 + 1, "kept".into()),
        (QUESTS + 1, "quests".into()),
        (SPLIT, "split creatures".into()),
        (SPECIALTY + 1, "specialty".into()),
        (EXPERIENCE_ICON, "experience".into()),
        (MANA_ICON + 1, "mana".into()),
        // Leadership's good morale; neutral luck.
        (MORALE, "morale good".into()),
        (MORALE + 1, "morale neutral".into()),
        (LUCK, "luck neutral".into()),
        // The numbers, the names, the arrows, the layers, the status line, the background, OK.
        (7, String::new()),
        (12, String::new()),
        (EXPERIENCE, String::new()),
        (NAME + 1, String::new()),
        (LEFT, String::new()),
        (UNDER, String::new()),
        (COUNTS, String::new()),
        (PRIMARY_ICONS + 4, String::new()),
        (STATUS, String::new()),
        (BACKGROUND, String::new()),
        (OK, String::new()),
    ] {
        assert_eq!(hint(&shown, id), expected, "item {id}");
    }
    // Morale and luck by the sign of the value shown.
    shown.heroes[0].morale = -1;
    shown.heroes[1].luck = 2;
    assert_eq!(hint(&shown, MORALE), "morale bad");
    assert_eq!(hint(&shown, LUCK + 1), "luck good");
}

#[test]
fn the_open_s_status_line_follows_the_mouse() {
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = meeting::layout(&layout, &shown, (0, true), &texts);
    let visitor = shown.heroes[0].clone();
    let mut open = Open::new(laid, shown, &texts, Memory::new(Bugs::Original));
    assert_eq!(open.boxes(), [[0, 0, 800, 600]]);
    assert!(!open.draws("playrs.pal").is_empty());
    assert_eq!(open.status(), "");
    // First over a skill place past the visitor's three: the buffer the open left, the visited
    // hero's last count (4).
    assert_eq!(open.item_at([298, 103]), Some(SKILLS + 7));
    assert!(open.moved([298, 103], &texts));
    assert_eq!(open.status(), "4");
    // The same item again: nothing.
    assert!(!open.moved([300, 105], &texts));
    // The portrait, then the place again: the portrait's text kept.
    let portrait = format!("{} the {}", visitor.name, visitor.class);
    assert!(open.moved([285, 45], &texts));
    assert_eq!(open.status(), portrait);
    assert!(open.moved([298, 103], &texts));
    assert_eq!(open.status(), portrait);
    // OK, then the place: the empty text kept; off the screen nothing either.
    assert!(open.moved([764, 582], &texts));
    assert!(open.moved([298, 103], &texts));
    assert_eq!(open.status(), "");
    assert!(open.moved([900, 700], &texts));
    assert_eq!(open.item_at([900, 700]), None);
    assert_eq!(open.status(), "");
}

#[test]
fn the_open_s_buffer_without_a_visited_army_is_its_knowledge() {
    let (_, mut shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    shown.heroes[1].army = [None; 7];
    shown.heroes[1].primary[3] = 9;
    let laid = meeting::layout(&layout, &shown, (0, true), &texts);
    let mut open = Open::new(laid, shown, &texts, Memory::new(Bugs::Original));
    assert!(open.moved([298, 103], &texts));
    assert_eq!(open.status(), "9");
}

/// The box `pressed` shows of item `id`, by the right button or the left.
fn told_of(shown: &Meeting, id: u16, right: bool) -> Told {
    match meeting::pressed(shown, id, right, &catalogue()) {
        Some(Pressed::Told(told)) => told,
        other => panic!("item {id}: {other:?}"),
    }
}

#[test]
fn each_press_shows_the_original_s_box() {
    let (_, mut shown) = the_meeting();
    let texts = catalogue();
    let pressed =
        |shown: &Meeting, id: u16, right: bool| meeting::pressed(shown, id, right, &texts);
    let [visitor, visited] = shown.heroes.clone();
    let as_hero = |screen: &hero::Screen, item: u16| hero::told(screen, item, &texts).unwrap();
    // A portrait, either button: its hero's screen.
    assert_eq!(pressed(&shown, PORTRAIT, false), Some(Pressed::Hero(0)));
    assert_eq!(pressed(&shown, PORTRAIT + 1, true), Some(Pressed::Hero(1)));
    // A primary skill's number its side's hero's box; the shared pictures the visited hero's.
    for (id, screen, k) in [
        (PRIMARY, &visitor, 0),
        (PRIMARY + 3, &visitor, 3),
        (PRIMARY + 5 + 1, &visited, 1),
        (PRIMARY_ICONS, &visited, 0),
        (PRIMARY_ICONS + 2, &visited, 2),
    ] {
        let told = told_of(&shown, id, k % 2 == 1);
        assert_eq!(told, as_hero(screen, hero::PRIMARY_ICONS + k), "item {id}");
        assert_eq!(told.top, Some(hero::BOX_TOP));
    }
    assert_eq!(told_of(&shown, PRIMARY, false).text, "attack's");
    assert_eq!(pressed(&shown, PRIMARY + 4, false), None);
    assert_eq!(pressed(&shown, PRIMARY + 9, true), None);
    // Each side's stats: the hero screen's boxes of its hero.
    for (id, side, item) in [
        (SPECIALTY, 0, hero::SPECIALTY),
        (SPECIALTY + 1, 1, hero::SPECIALTY),
        (MORALE + 1, 1, hero::MORALE),
        (LUCK, 0, hero::LUCK),
        (EXPERIENCE_ICON + 1, 1, hero::EXPERIENCE_ICON),
        (MANA_ICON, 0, hero::MANA_ICON),
        (SKILLS + 2, 0, hero::SKILLS + 2),
        (SKILLS + 8, 1, hero::SKILLS),
    ] {
        let screen = &shown.heroes[side];
        for right in [false, true] {
            assert_eq!(
                told_of(&shown, id, right),
                as_hero(screen, item),
                "item {id}"
            );
        }
    }
    let mana = told_of(&shown, MANA_ICON, false).text;
    assert_eq!(
        mana,
        format!(
            "{}: {} of {}",
            visitor.name, visitor.mana[0], visitor.mana[1]
        )
    );
    // A skill place past the hero's count: none.
    assert_eq!(pressed(&shown, SKILLS + 3, false), None);
    assert_eq!(pressed(&shown, SKILLS + 9, true), None);
    // A stack, the right button alone: its creature dialog (the slot's or its count's).
    assert_eq!(
        pressed(&shown, ARMY + 1, true),
        Some(Pressed::Creature(0, 1))
    );
    assert_eq!(
        pressed(&shown, COUNTS + 7 + 1, true),
        Some(Pressed::Creature(1, 1))
    );
    assert_eq!(pressed(&shown, ARMY + 1, false), None);
    assert_eq!(pressed(&shown, ARMY + 5, true), None);
    // A worn artifact, the right button alone: its box; the Spell Book's "not traded" at the top.
    let book = WORN + 19 + u16::try_from(hero::BOOK_AT).unwrap();
    let untraded = told_of(&shown, book, true);
    assert_eq!(
        (untraded.text.as_str(), untraded.picture, untraded.top),
        ("not traded", None, Some(hero::BOX_TOP))
    );
    assert_eq!(pressed(&shown, book, false), None);
    let helm = told_of(&shown, WORN, true);
    assert_eq!(
        (helm.text.as_str(), helm.top),
        ("helm's", Some(hero::BOX_TOP))
    );
    assert_eq!(pressed(&shown, WORN, false), None);
    assert_eq!(pressed(&shown, WORN + 1, true), None);
    // A carried artifact, the right button alone.
    assert_eq!(told_of(&shown, BACKPACK + 5, true).text, "seven's");
    assert_eq!(pressed(&shown, BACKPACK, false), None);
    // Split's text, the right button alone; the Quest Log's, the arrows', OK's and the rest none.
    assert_eq!(told_of(&shown, SPLIT, true).text, "split'");
    assert_eq!(pressed(&shown, SPLIT + 1, false), None);
    for id in [
        QUESTS,
        QUESTS + 1,
        LEFT,
        RIGHT + 1,
        OK,
        NAME,
        EXPERIENCE,
        MANA + 1,
        BACKGROUND,
        STATUS,
        UNDER,
    ] {
        for right in [false, true] {
            assert_eq!(pressed(&shown, id, right), None, "item {id}");
        }
    }
    // A combination's question (SoD), the right button alone.
    shown.heroes[0].asks[0] = Some(Ask::Disassemble);
    let asked = told_of(&shown, WORN, true);
    assert!(asked.asks && asked.text.ends_with("apart?"));
    // An ally's hero: its portrait and its backpack nothing; the visitor's as before.
    shown.ally = true;
    assert_eq!(pressed(&shown, PORTRAIT + 1, false), None);
    assert_eq!(pressed(&shown, BACKPACK + 5, true), None);
    assert_eq!(pressed(&shown, PORTRAIT, true), Some(Pressed::Hero(0)));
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

/// The centre of item `id` of `message` on the screen.
fn centre(message: &MessageBox, id: u16) -> [i32; 2] {
    let [px, py] = message.dialog.place;
    let ([x, y], [w, h]) = message.dialog.item(id).and_then(Item::area).unwrap();
    [px + x + w / 2, py + y + h / 2]
}

#[test]
fn what_a_press_opens_shows_over_the_screen_until_it_closes() {
    let (view, manifest) = met(MAP, (10, 10), [1, 0]);
    let (_, mut shown) = the_meeting();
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
    // A box laid out without its picture (none built here).
    let told = |told: &Told, style: Style| -> Option<MessageBox> {
        told.picture.is_none().then(|| {
            message::told(
                &layout.message,
                (&font, &font),
                &told.text,
                style,
                &[],
                (0, Bugs::Fixed),
            )
        })
    };
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes: [[82, 93]; 2],
        question: &question,
        split: &layout.split,
        quick: (&layout.hero_quick_view, &art),
        told: &told,
        player: 0,
    };
    shown.heroes[1].asks[16] = Some(Ask::Disassemble);
    let laid = meeting::layout(&layout.meeting, &shown, (0, true), &texts);
    let mut open = Open::new(
        laid.clone(),
        shown.clone(),
        &texts,
        Memory::new(Bugs::Fixed),
    );
    let item = |open: &Open, id: u16| centre(&open.window.message, id);
    let give = |open: &mut Open, answer: Answer| {
        let Answer::Open(opening) = answer else {
            panic!("no window: {answer:?}");
        };
        let child = meeting::child(open, &kit, &view, opening);
        open.give(child)
    };
    let over = |open: &Open| -> MessageBox {
        match open.child().unwrap() {
            Child::Told(m) => m.message.clone(),
            Child::Held(m) => m.clone(),
            other => panic!("{other:?}"),
        }
    };
    // The experience's picture, the left button: an OK box over the screen, every input its
    // own; its OK's click closes it, the status line as it was.
    let at = item(&open, EXPERIENCE_ICON);
    assert!(open.moved(at, &texts));
    let status = open.status().to_owned();
    let pressed = open.press(at, false, &texts);
    assert!(matches!(pressed, Answer::Open(Opening::Told(_, Style::Ok))));
    assert_eq!(give(&mut open, pressed), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 1);
    let ok = centre(&over(&open), message::OK);
    assert!(!open.moved(ok, &texts));
    assert_eq!(open.status(), status);
    assert_eq!(open.press(ok, true, &texts), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(ESCAPE), "e"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(0x2C), "z"), Answer::Nothing);
    assert_eq!(open.press(ok, false, &texts), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // Not pressed again over the same item: the procedure keeps the last item.
    assert!(!open.moved(at, &texts));
    // Enter closes it at its release.
    let pressed = open.press(at, false, &texts);
    give(&mut open, pressed);
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Changed);
    assert!(open.child().is_none());
    // The right button: the same box held until its release, every other input nothing.
    let pressed = open.press(at, true, &texts);
    assert!(matches!(
        pressed,
        Answer::Open(Opening::Told(_, Style::Popup))
    ));
    give(&mut open, pressed);
    assert!(matches!(open.child(), Some(Child::Held(_))));
    assert_eq!(open.boxes().len(), 2);
    assert!(!open.moved(ok, &texts));
    assert_eq!(open.press(at, false, &texts), Answer::Nothing);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Nothing);
    assert_eq!(open.key_up("r"), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.key_up("r"), Answer::Nothing);
    // A combination's question: modal by either button, its no closing it.
    let catapult = item(&open, WORN + 19 + 16);
    let pressed = open.press(catapult, true, &texts);
    assert!(matches!(
        pressed,
        Answer::Open(Opening::Told(_, Style::OkCancel))
    ));
    give(&mut open, pressed);
    let no = centre(&over(&open), message::NO);
    open.press(no, false, &texts);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // A stack's creature dialog held at the hero screen's place; none for an empty slot.
    let stack = item(&open, ARMY + 7);
    let pressed = open.press(stack, true, &texts);
    assert_eq!(pressed, Answer::Open(Opening::Creature(1, 0)));
    give(&mut open, pressed);
    assert_eq!(open.boxes()[1][..2], creature::HERO_SCREEN);
    assert!(open.draws("PLAYERS.PAL").len() > 1);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(
        meeting::child(&mut open, &kit, &view, Opening::Creature(0, 6)),
        None
    );
    assert_eq!(
        meeting::child(&mut open, &kit, &view, Opening::Creature(2, 0)),
        None
    );
    // A box whose picture is not laid out: none shows (the press ends at once).
    let attack = item(&open, PRIMARY);
    let pressed = open.press(attack, false, &texts);
    assert_eq!(give(&mut open, pressed), Answer::Changed);
    assert!(open.child().is_none());
    // A portrait: its hero's screen, the host's; nothing at a point off every item, nor at a
    // button's left press (its click T4b2b's).
    let portrait = item(&open, PORTRAIT + 1);
    assert_eq!(open.press(portrait, false, &texts), Answer::Hero(1));
    assert_eq!(open.press([900, 700], true, &texts), Answer::Nothing);
    assert_eq!(open.press(item(&open, OK), false, &texts), Answer::Nothing);
    // The screen again after the hero screen: the status line kept, the next move writes it, the
    // buffer the refresh's last number (the visited hero's last count, 4).
    let past = item(&open, SKILLS + 7);
    open.moved(portrait, &texts);
    let status = open.status().to_owned();
    shown.heroes[0].experience = 1;
    open.refresh(laid, shown.clone(), false, &texts);
    assert_eq!(open.meeting, shown);
    assert_eq!(open.status(), status);
    assert!(open.moved(past, &texts));
    assert_eq!(open.status(), "4");
    // The visitor's first carried artifact worn and its first stack gone in the hero screen: the
    // backpack as it was drawn (MCL-Q207), the army and the worn positions given again.
    let mut changed = shown.clone();
    changed.heroes[0].backpack.remove(0);
    changed.heroes[0].army[0] = None;
    changed.heroes[0].worn[0] = Some(20);
    let window = meeting::layout(&layout.meeting, &changed, (0, true), &texts);
    open.refresh(window, changed.clone(), false, &texts);
    let now = &open.window.message.shown;
    assert_eq!(now.frames.get(&BACKPACK), Some(&20));
    assert!(now.states.get(&ARMY).is_some_and(|s| s.hidden));
    assert_eq!(now.frames.get(&WORN), Some(&20));
    assert_eq!(open.meeting, changed);
    // After a right press the army and the worn positions as they were too.
    let window = meeting::layout(&layout.meeting, &shown, (0, true), &texts);
    open.refresh(window, shown.clone(), false, &texts);
    let window = meeting::layout(&layout.meeting, &changed, (0, true), &texts);
    open.refresh(window, changed, true, &texts);
    let now = &open.window.message.shown;
    assert!(now.frames.contains_key(&ARMY));
    assert_eq!(now.texts.get(&COUNTS).map(String::as_str), Some("12"));
    assert_ne!(now.frames.get(&WORN), Some(&20));
}

#[test]
fn a_press_leaves_the_message_buffer_as_the_original_does() {
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = meeting::layout(&layout, &shown, (0, true), &texts);
    let item = |id: u16| centre(&laid, id);
    let mut open = Open::new(
        laid.clone(),
        shown.clone(),
        &texts,
        Memory::new(Bugs::Original),
    );
    let past = item(SKILLS + 7);
    let portrait = item(PORTRAIT);
    let portrait_text = format!("{} the {}", shown.heroes[0].name, shown.heroes[0].class);
    // A left press (a box's, or none's): the refresh after it puts its last number there.
    for id in [EXPERIENCE_ICON, NAME] {
        open.moved(portrait, &texts);
        assert_eq!(open.status(), portrait_text);
        open.moved(item(id), &texts);
        open.press(item(id), false, &texts);
        open.give(None);
        open.moved(past, &texts);
        assert_eq!(open.status(), "4", "item {id}");
    }
    // A right press's box formatted in the buffer leaves its text there.
    for id in [SPECIALTY + 1, LUCK, EXPERIENCE_ICON, MANA_ICON + 1, SKILLS] {
        open.moved(item(id), &texts);
        let Answer::Open(Opening::Told(told, _)) = open.press(item(id), true, &texts) else {
            panic!("no box at item {id}");
        };
        open.moved(past, &texts);
        assert_eq!(open.status(), told.text, "item {id}");
    }
    // Any other right press leaves it as it was: the hover's text over the item pressed.
    for id in [PRIMARY, MORALE, SPLIT, ARMY, PORTRAIT, BACKGROUND] {
        open.moved(item(id), &texts);
        let hovered = open.status().to_owned();
        open.press(item(id), true, &texts);
        open.give(None);
        open.moved(past, &texts);
        assert_eq!(open.status(), hovered, "item {id}");
    }
}
