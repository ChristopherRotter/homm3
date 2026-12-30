//! `h3_map_view::meeting` (E24 M6 T4b1, `docs/epics/E24-design-m6.md` §6.16): what the meeting's
//! exchange screen shows of two of the viewer's heroes in the engine's view, on a game the engine
//! builds on a writer's map with the repository's packs and the committed asset tables (no
//! original data, an invented pack) and plays a step on (the visitor onto the other: the engine's
//! meeting), its items as the executable builds them with what the open gives them, and its status
//! line; since T4b2a (§6.17) the boxes its presses show over it and the portraits' hero screens.
//! Integration tests, not the module's own: its code is then measured in one build of the
//! library alone (the coverage gate counts the library's test build and the one these link apart).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::OnceLock;

use h3_assets::fnt::{Font, Glyph};
use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, GameState, Viewer};
use h3_map::{Limits, MAP_IMPORT_VERSION, writer};
use h3_map_view::creature::At;
use h3_map_view::creature::{self, Sources};
use h3_map_view::engine;
use h3_map_view::hero::{
    self, Ask, Child, Dropped, Held, HeroLayout, Kit, Lift, Portraits, Refusal, Told,
};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::meeting::{
    self, ARMY, Answer, BACKGROUND, BACKPACK, COUNTS, EDIT, EXPERIENCE, EXPERIENCE_ICON, LEFT,
    LUCK, MANA, MANA_ICON, MORALE, Meeting, MeetingLayout, NAME, OK, Open, Opening, PASS, PORTRAIT,
    PRIMARY, PRIMARY_ICONS, Pressed, QUESTS, RIGHT, SELECTION, SKILLS, SPECIALTY, SPLIT, STATUS,
    STATUS_BACK, TEXT, UNDER, WORN,
};
use h3_map_view::scholar::{self, Named, Scholar};
use h3_map_view::split::Shared;
use h3_protocol::map::game::{command_to_engine, events, manifest, observe};
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    AdventureCommand, ArmyCommand, ArtifactAt, ArtifactPlace, Decision, GameCommand, GameEvent,
    GameManifest, GameObservation, HeldStep, HeroChange, Manage, MapIdentity, Pos,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats::{self, Memory};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Draw, Item};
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
                            "box": {BOXES} }},
                  "status": {{ "thousands": "{{{{thousands}}}}k" }},
                  "hint": {{ "comma": ", ", "and": " and " }},
                  "meeting": {{ "scholar": {SCHOLAR}, "title": "{{{{hero}}}}, level {{{{level}}}} {{{{class}}}}",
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

/// The Scholar's box's words.
const SCHOLAR: &str = r#"{ "studied": "{{hero}}: ", "learns": "learns ", "from": " from {{hero}}",
    "teaches": "teaches ", "to": " to {{hero}}", "comma": ",", "stop": "." }"#;

/// The hero screen's boxes' messages, each naming itself.
const BOXES: &str = r#"{ "primary_attack": "attack's", "primary_defense": "defense's",
    "primary_power": "power's", "primary_knowledge": "knowledge's",
    "experience": "level {{level}}, next {{next}}, now {{experience}}",
    "mana": "{{hero}}: {{mana}} of {{most}}", "button_split": "split'", "disassemble": "apart?" }"#;

/// The engine's game on the writer's `map` with Red's hero at `(x, y)` stepped by `by`: Red's view
/// after the step and the manifest.
fn met(map: &str, from: (u16, u16), by: [i16; 2]) -> (GameObservation, GameManifest) {
    let (state, manifest, _) = stepped(map, from, by);
    (seen(&state), manifest)
}

/// Red's view of `state`.
fn seen(state: &GameState) -> GameObservation {
    seen_by(state, 0)
}

/// The view of `player` of `state`.
fn seen_by(state: &GameState, player: u8) -> GameObservation {
    observe(state, rules(), Viewer::Player(PlayerId::new(player)))
}

/// Red's `command` played by the engine on `state`: what it tells Red.
fn play(state: &mut GameState, command: GameCommand) -> Vec<GameEvent> {
    play_by(state, 0, command)
}

/// The `command` of `player` played by the engine on `state`: what it tells that player.
fn play_by(state: &mut GameState, player: u8, command: GameCommand) -> Vec<GameEvent> {
    let player = PlayerId::new(player);
    let command = command_to_engine(command).unwrap();
    let mut told: Vec<h3_game::GameEvent> = Vec::new();
    h3_game::apply(state, rules(), Actor::Player(player), command, &mut told).unwrap();
    events(&told, Viewer::Player(player))
}

/// The engine's game on the writer's `map` with Red's hero at `(x, y)` stepped by `by`, the
/// manifest and what the step tells Red.
fn stepped(map: &str, from: (u16, u16), by: [i16; 2]) -> (GameState, GameManifest, Vec<GameEvent>) {
    stepped_in(map, from, by, false)
}

/// [`stepped`], in a network game of Red and Blue, both human, or on one machine.
fn stepped_in(
    map: &str,
    (x, y): (u16, u16),
    by: [i16; 2],
    network: bool,
) -> (GameState, GameManifest, Vec<GameEvent>) {
    let rules = rules();
    let (map, extras) = h3_map_view::situation::Situation::parse(map)
        .unwrap()
        .build(&BTreeMap::new(), &[])
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let mut setup = h3_map::import(&raw, rules).unwrap();
    if network {
        for player in setup.players.iter_mut().take(2) {
            player.human = true;
        }
    }
    let mut state = GameState::new(rules, &setup, 7).unwrap();
    if network {
        state = state.networked();
    }
    let identity = MapIdentity {
        content_hash: WireU64(engine::content_hash(&bytes)),
        import_version: MAP_IMPORT_VERSION,
    };
    let hero = at(&seen(&state), x, y);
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
    let told = play(&mut state, command);
    (state, manifest(rules, identity), told)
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
    assert_eq!((shown.ally, shown.trade), (None, None));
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
    let laid = meeting::layout(&layout, &shown, (0, true, Bugs::Original), &catalogue());
    let items = &laid.dialog.items;
    assert_eq!(laid.dialog.place, [0, 0]);
    assert_eq!(laid.dialog.shadow, None);
    // The order `swap_screen_create` adds them in (the trade's below).
    let mut order: Vec<u16> = vec![BACKGROUND, TEXT, 115, 116, 117, 118];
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
    order.extend([STATUS_BACK, STATUS, OK, EDIT]);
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
    let laid = meeting::layout(&layout, &shown, (0, false, Bugs::Original), &catalogue());
    let items = &laid.dialog.items;
    // No fifth misc position (45, 64, 168, 187), the other background.
    for id in [45, 64, 168, 187] {
        assert!(items.iter().all(|i| i.id() != id), "item {id}");
    }
    assert_eq!(items.len(), 2 + 4 + 2 * 16 + 2 + 28 + 4 * 18 + 10 + 16 + 4);
    let Item::Picture(background) = item(items, BACKGROUND) else {
        panic!()
    };
    assert_eq!(background.picture, "trade.pcx");
    // The visited hero another owner's: the right arrow over the middle, second.
    shown.ally = Some(1);
    let laid = meeting::layout(&layout, &shown, (2, true, Bugs::Original), &catalogue());
    let Item::Picture(arrow) = &laid.dialog.items[1] else {
        panic!()
    };
    assert_eq!(
        (arrow.id, arrow.picture.as_str(), arrow.at, arrow.size),
        (BACKGROUND, "trarrowr.pcx", [366, 250], Some([67, 271]))
    );
    // The colours stop at the arrow (the newer item of id 0), which has none: the background in
    // its own (T4b3b); in play the viewer's there too (MCL-Q215 (b)).
    assert_eq!(laid.shown.players.get(&BACKGROUND), None);
    let laid = meeting::layout(&layout, &shown, (2, true, Bugs::Fixed), &catalogue());
    assert_eq!(laid.shown.players.get(&BACKGROUND), Some(&2));
    shown.ally = None;
    let laid = meeting::layout(&layout, &shown, (2, true, Bugs::Original), &catalogue());
    assert_eq!(laid.shown.players.get(&BACKGROUND), Some(&2));
}

#[test]
fn the_open_fills_both_sides() {
    let (_, mut shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = meeting::layout(&layout, &shown, (0, true, Bugs::Original), &texts);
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
    let laid = meeting::layout(&layout, &shown, (0, true, Bugs::Original), &texts);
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
    let laid = meeting::layout(&layout, &shown, (0, true, Bugs::Original), &texts);
    let visitor = shown.heroes[0].clone();
    let mut open = Open::new(laid, shown, Memory::new(Bugs::Original));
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
    let laid = meeting::layout(&layout, &shown, (0, true, Bugs::Original), &texts);
    let mut open = Open::new(laid, shown, Memory::new(Bugs::Original));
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
    shown.ally = Some(1);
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
    // A box laid out with a secondary skill's picture, none with another's (none built here).
    let told = |told: &Told, style: Style| -> Option<MessageBox> {
        let picture = match told.picture {
            None => None,
            Some((20, _)) => Some(message::Picture {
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
    shown.heroes[1].asks[16] = Some(Ask::Disassemble);
    let laid = meeting::layout(&layout.meeting, &shown, (0, true, Bugs::Original), &texts);
    let mut open = Open::new(laid.clone(), shown.clone(), Memory::new(Bugs::Fixed));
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
    let pressed = open.press(at, (false, false), &texts);
    assert!(matches!(pressed, Answer::Open(Opening::Told(_, Style::Ok))));
    assert_eq!(give(&mut open, pressed), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert!(open.draws("PLAYERS.PAL").len() > 1);
    let ok = centre(&over(&open), message::OK);
    assert!(!open.moved(ok, &texts));
    assert_eq!(open.status(), status);
    assert_eq!(open.press(ok, (true, false), &texts), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(ESCAPE), "e"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(0x2C), "z"), Answer::Nothing);
    assert_eq!(open.press(ok, (false, false), &texts), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // Not pressed again over the same item: the procedure keeps the last item.
    assert!(!open.moved(at, &texts));
    // Its OK held by the left button and the right one released: clicked (§6.63); the screen's
    // own OK too.
    let pressed = open.press(at, (false, false), &texts);
    give(&mut open, pressed);
    assert_eq!(open.press(ok, (false, false), &texts), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(open.child().is_none());
    let mut leaving = open.clone();
    let own = item(&open, OK);
    assert_eq!(leaving.press(own, (false, false), &texts), Answer::Changed);
    assert!(!matches!(
        leaving.right_release(),
        Answer::Nothing | Answer::Changed
    ));
    // Enter closes it at its release.
    let pressed = open.press(at, (false, false), &texts);
    give(&mut open, pressed);
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Changed);
    assert!(open.child().is_none());
    // The right button: the same box held until its release, every other input nothing.
    let pressed = open.press(at, (true, false), &texts);
    assert!(matches!(
        pressed,
        Answer::Open(Opening::Told(_, Style::Popup))
    ));
    give(&mut open, pressed);
    assert!(matches!(open.child(), Some(Child::Held(_))));
    assert_eq!(open.boxes().len(), 2);
    assert!(!open.moved(ok, &texts));
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Nothing);
    assert_eq!(open.key_up("r"), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Nothing);
    // A left press or release ends it too, the click dropped (`popup_run_held`, R6-5).
    for press in [true, false] {
        let pressed = open.press(at, (true, false), &texts);
        give(&mut open, pressed);
        let ended = if press {
            open.press(at, (false, false), &texts)
        } else {
            open.release()
        };
        assert_eq!(ended, Answer::Changed);
        assert!(open.child().is_none());
        assert_eq!(open.right_release(), Answer::Nothing);
    }
    // OK's key held as the right press comes and let go under the box: no click (R5-1).
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
    let pressed = open.press(at, (true, false), &texts);
    give(&mut open, pressed);
    assert_eq!(open.key_up("r"), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.key_up("r"), Answer::Nothing);
    // A combination's question: modal by either button, its no closing it.
    let catapult = item(&open, WORN + 19 + 16);
    let pressed = open.press(catapult, (true, false), &texts);
    assert!(matches!(
        pressed,
        Answer::Open(Opening::Told(_, Style::OkCancel))
    ));
    give(&mut open, pressed);
    let no = centre(&over(&open), message::NO);
    open.press(no, (false, false), &texts);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    // A stack's creature dialog held at the hero screen's place; none for an empty slot.
    let stack = item(&open, ARMY + 7);
    let pressed = open.press(stack, (true, false), &texts);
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
    let pressed = open.press(attack, (false, false), &texts);
    assert_eq!(give(&mut open, pressed), Answer::Changed);
    assert!(open.child().is_none());
    // E24 L12 (`choice_frame_popup` 0x4F0B20): the right button on a box's picture, a skill's,
    // holds what it is over the box until its release.
    let skill = item(&open, SKILLS);
    let pressed = open.press(skill, (false, false), &texts);
    assert_eq!(give(&mut open, pressed), Answer::Changed);
    let laid_out = over(&open);
    let [left, top, ..] = laid_out.frames().next().unwrap().1;
    let described = open.press([left, top], (true, false), &texts);
    assert!(matches!(described, Answer::Described(_, None)));
    assert_eq!(open.describe(laid_out), Answer::Changed);
    assert_eq!(open.boxes().len(), 3);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.boxes().len(), 2);
    assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
    assert_eq!(open.key_up("r"), Answer::Changed);
    assert!(open.child().is_none());
    // A portrait: its hero's screen, the host's; nothing at a point off every item; a button's
    // left press holds it down (its click at the release, T4b2b's).
    let portrait = item(&open, PORTRAIT + 1);
    assert_eq!(
        open.press(portrait, (false, false), &texts),
        Answer::Hero(1)
    );
    assert_eq!(
        open.press([900, 700], (true, false), &texts),
        Answer::Nothing
    );
    assert_eq!(
        open.press(item(&open, OK), (false, false), &texts),
        Answer::Changed
    );
    assert_eq!(open.release(), Answer::Close);
    // The screen again after the hero screen: the status line kept, the next move writes it, the
    // buffer the refresh's last number (the visited hero's last count, 4).
    let past = item(&open, SKILLS + 7);
    open.moved(portrait, &texts);
    let status = open.status().to_owned();
    shown.heroes[0].experience = 1;
    open.refresh(laid, shown.clone(), false);
    assert_eq!(open.meeting, shown);
    assert_eq!(open.status(), status);
    assert!(open.moved(past, &texts));
    assert_eq!(open.status(), "4");
    // The visitor's first carried artifact worn and its first stack gone in the hero screen: in the
    // original the backpack as it was drawn (MCL-Q207), the army and the worn positions given again.
    let window = meeting::layout(&layout.meeting, &shown, (0, true, Bugs::Original), &texts);
    let mut open = Open::new(window, shown.clone(), Memory::new(Bugs::Original));
    let mut changed = shown.clone();
    changed.heroes[0].backpack.remove(0);
    changed.heroes[0].army[0] = None;
    changed.heroes[0].worn[0] = Some(20);
    let window = meeting::layout(&layout.meeting, &changed, (0, true, Bugs::Original), &texts);
    open.refresh(window, changed.clone(), false);
    let now = &open.window.message.shown;
    assert_eq!(now.frames.get(&BACKPACK), Some(&20));
    assert!(now.states.get(&ARMY).is_some_and(|s| s.hidden));
    assert_eq!(now.frames.get(&WORN), Some(&20));
    assert_eq!(open.meeting, changed);
    // After a right press the army and the worn positions as they were too.
    let window = meeting::layout(&layout.meeting, &shown, (0, true, Bugs::Original), &texts);
    open.refresh(window, shown.clone(), false);
    let window = meeting::layout(&layout.meeting, &changed, (0, true, Bugs::Original), &texts);
    open.refresh(window, changed, true);
    let now = &open.window.message.shown;
    assert!(now.frames.contains_key(&ARMY));
    assert_eq!(now.texts.get(&COUNTS).map(String::as_str), Some("12"));
    assert_ne!(now.frames.get(&WORN), Some(&20));
}

#[test]
fn the_whole_screen_is_given_again_after_a_portrait_s_screen_in_the_fixed_profile() {
    // MCL-Q207: the original leaves the backpacks and their arrows as they were drawn, after the
    // right button's press the primary skills, the armies and the worn positions too; play none.
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = |m: &Meeting, bugs| meeting::layout(&layout, m, (0, true, bugs), &texts);
    // In the hero screen the visitor's backpack emptied, its first stack dismissed, a Helm worn.
    let mut changed = shown.clone();
    changed.heroes[0].backpack.clear();
    changed.heroes[0].backpack_scrolls.clear();
    changed.heroes[0].carried = 0;
    changed.heroes[0].army[0] = None;
    changed.heroes[0].worn[0] = Some(20);
    for right in [false, true] {
        let mut open = Open::new(
            laid(&shown, Bugs::Fixed),
            shown.clone(),
            Memory::new(Bugs::Fixed),
        );
        let place = open.window.message.shown.frames.get(&BACKPACK).copied();
        let status = open.status().to_owned();
        let window = laid(&changed, Bugs::Fixed);
        let new = window.shown.clone();
        assert_ne!(new.frames.get(&BACKPACK).copied(), place);
        open.refresh(window, changed.clone(), right);
        let now = &open.window.message.shown;
        for id in (BACKPACK..SPLIT).chain([ARMY, COUNTS, WORN, UNDER, PRIMARY]) {
            assert_eq!(now.frames.get(&id), new.frames.get(&id), "{id}, {right}");
            assert_eq!(now.state(id), new.state(id), "{id}, {right}");
            assert_eq!(now.texts.get(&id), new.texts.get(&id), "{id}, {right}");
        }
        assert_eq!(open.meeting, changed);
        assert_eq!(open.status(), status);
    }
}

#[test]
fn a_press_leaves_the_message_buffer_as_the_original_does() {
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = meeting::layout(&layout, &shown, (0, true, Bugs::Original), &texts);
    let item = |id: u16| centre(&laid, id);
    let mut open = Open::new(laid.clone(), shown.clone(), Memory::new(Bugs::Original));
    let past = item(SKILLS + 7);
    let portrait = item(PORTRAIT);
    let portrait_text = format!("{} the {}", shown.heroes[0].name, shown.heroes[0].class);
    // A left press (a box's, or none's): the refresh after it puts its last number there.
    for id in [EXPERIENCE_ICON, NAME] {
        open.moved(portrait, &texts);
        assert_eq!(open.status(), portrait_text);
        open.moved(item(id), &texts);
        open.press(item(id), (false, false), &texts);
        open.give(None);
        open.moved(past, &texts);
        assert_eq!(open.status(), "4", "item {id}");
    }
    // A right press's box formatted in the buffer leaves its text there.
    for id in [SPECIALTY + 1, LUCK, EXPERIENCE_ICON, MANA_ICON + 1, SKILLS] {
        open.moved(item(id), &texts);
        let Answer::Open(Opening::Told(told, _)) = open.press(item(id), (true, false), &texts)
        else {
            panic!("no box at item {id}");
        };
        open.moved(past, &texts);
        assert_eq!(open.status(), told.text, "item {id}");
    }
    // Any other right press leaves it as it was: the hover's text over the item pressed.
    for id in [PRIMARY, MORALE, SPLIT, ARMY, PORTRAIT, BACKGROUND] {
        open.moved(item(id), &texts);
        let hovered = open.status().to_owned();
        open.press(item(id), (true, false), &texts);
        open.give(None);
        open.moved(past, &texts);
        assert_eq!(open.status(), hovered, "item {id}");
    }
}

/// What a child over the screen is laid out with ([`Kit`], on `manifest`'s game; every box laid
/// out, its picture left out), given to `f`.
fn with_kit<R>(manifest: &GameManifest, f: impl FnOnce(&Kit<'_>) -> R) -> R {
    let texts = catalogue();
    let sources = Sources {
        manifest,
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
    let told = |told: &Told, style: Style| -> Option<MessageBox> {
        Some(message::told(
            &layout.message,
            (&font, &font),
            &told.text,
            style,
            &[],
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
    f(&kit)
}

/// The selection's frames `open` draws, each corner.
fn frames(open: &Open) -> Vec<(i32, i32)> {
    open.draws("PLAYERS.PAL")
        .into_iter()
        .filter_map(|d| match d {
            Draw::Picture { picture, x, y, .. } if picture == "TradeSel.pcx" => Some((x, y)),
            _ => None,
        })
        .collect()
}

/// Whether each Split is disabled.
fn splits(open: &Open) -> [bool; 2] {
    [SPLIT, SPLIT + 1].map(|id| {
        open.window
            .message
            .shown
            .states
            .get(&id)
            .is_some_and(|s| s.disabled)
    })
}

/// The engine's move of a stack between two slots, each `(hero, slot)`.
fn army_move(from: (u16, u8), to: (u16, u8)) -> Answer {
    Answer::Command(GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Move {
                from: At::from(from).slot(),
                to: At::from(to).slot(),
            },
        },
    })
}

/// The engine's move of an artifact.
fn artifact_move(from: (u16, ArtifactPlace), to: (u16, ArtifactPlace)) -> Answer {
    Answer::Command(GameCommand::Manage {
        manage: Manage::Artifact {
            from: ArtifactAt {
                hero: from.0,
                place: from.1,
            },
            to: ArtifactAt {
                hero: to.0,
                place: to.1,
            },
        },
    })
}

/// The window opened by `answer` laid out with `kit` and given.
fn opened(open: &mut Open, kit: &Kit<'_>, view: &GameObservation, answer: Answer) -> Answer {
    let Answer::Open(opening) = answer else {
        panic!("no window: {answer:?}");
    };
    let child = meeting::child(open, kit, view, opening);
    assert!(child.is_some());
    open.give(child)
}

/// The item `id`'s centre on `open`'s screen.
fn spot(open: &Open, id: u16) -> [i32; 2] {
    centre(&open.window.message, id)
}

/// The left button pressed on item `id`, Shift held or not.
fn press(open: &mut Open, id: u16, shift: bool) -> Answer {
    let at = spot(open, id);
    open.press(at, (false, shift), &catalogue())
}

/// A button's click (its press, then its release).
fn click(open: &mut Open, id: u16) -> Answer {
    let at = spot(open, id);
    assert_eq!(
        open.press(at, (false, false), &catalogue()),
        Answer::Changed
    );
    open.release()
}

/// The left click at `at` over what shows over the screen.
fn click_at(open: &mut Open, at: [i32; 2]) -> Answer {
    open.press(at, (false, false), &catalogue());
    open.release()
}

/// The centre of item `id` of what shows over the screen.
fn over(open: &Open, id: u16) -> [i32; 2] {
    let message = match open.child().unwrap() {
        Child::Told(m) => &m.message,
        Child::Creature(c) => match &c.asked {
            Some(asked) => &asked.message,
            None => &c.modal.open.message,
        },
        Child::Split(s) => &s.dialog.window.message,
        Child::Quests(q) => &q.window.message,
        Child::Held(m) => m,
    };
    centre(message, id)
}

#[test]
fn every_army_move_is_the_original_s() {
    let (view, manifest) = met(MAP, (10, 10), [1, 0]);
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = |m: &Meeting| meeting::layout(&layout, m, (0, true, Bugs::Original), &texts);
    let [knight, ranger] = [shown.heroes[0].hero, shown.heroes[1].hero];
    with_kit(&manifest, |kit| {
        let mut open = Open::new(laid(&shown), shown.clone(), Memory::new(Bugs::Original))
            .with_artifact_moves();
        assert_eq!(
            open.window
                .message
                .shown
                .pictures
                .get(&SELECTION)
                .map(String::as_str),
            Some("TradeSel.pcx")
        );
        // A disabled button's press, a release with none held, a second Enter: nothing.
        assert_eq!(
            open.press(spot(&open, SPLIT), (false, false), &texts),
            Answer::Nothing
        );
        assert_eq!(open.release(), Answer::Nothing);
        assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
        assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Nothing);
        assert_eq!(open.key_up("x"), Answer::Nothing);
        open = Open::new(laid(&shown), shown.clone(), Memory::new(Bugs::Original))
            .with_artifact_moves();
        // OK pressed, the mouse off it, released: no click.
        assert_eq!(
            open.press(spot(&open, OK), (false, false), &texts),
            Answer::Changed
        );
        assert!(open.moved([400, 300], &texts));
        assert_eq!(open.release(), Answer::Changed);
        // An empty slot with nothing selected: nothing.
        assert_eq!(press(&mut open, ARMY + 3, false), Answer::Changed);
        assert_eq!(open.selection(), (None, false));
        assert!(frames(&open).is_empty());
        assert_eq!(splits(&open), [true, true]);
        // A stack selected by its count: its frame over the slot, both Splits enabled; the
        // window drawn whole, the status line covered (the chat's edit) until a hover.
        let line = |open: &Open| {
            open.draws("PLAYERS.PAL")
                .iter()
                .filter(|d| matches!(d, Draw::Picture { y: 578, .. }))
                .count()
        };
        assert_eq!(line(&open), 2);
        assert!(open.moved(spot(&open, ARMY), &texts));
        assert_eq!(line(&open), 1);
        assert_eq!(press(&mut open, COUNTS, false), Answer::Changed);
        assert_eq!(open.selection(), (Some((0, 0)), false));
        assert_eq!(frames(&open), [(65, 129)]);
        assert_eq!(splits(&open), [false, false]);
        assert_eq!(line(&open), 2);
        // A button held follows the mouse; then the visited hero's Split's click: the split mode,
        // the frames over every other slot empty or of Pikemen (four left, five right).
        let split = spot(&open, SPLIT + 1);
        assert_eq!(open.press(split, (false, false), &texts), Answer::Changed);
        assert!(open.moved([400, 300], &texts));
        assert!(open.moved(split, &texts));
        assert_eq!(open.release(), Answer::Changed);
        assert_eq!(open.selection(), (Some((0, 0)), true));
        let framed = frames(&open);
        assert_eq!(framed.len(), 9);
        assert_eq!(framed[..2], [(65 + 36 * 3, 129), (65 + 36 * 4, 129)]);
        assert_eq!(framed[4], (65 + 418 + 72, 129));
        // An empty slot of the visited hero: the split dialog with both flags, the split mode
        // off, the frames as drawn under it; its Cancel by Escape the press's end.
        let answer = press(&mut open, ARMY + 10, false);
        assert_eq!(
            answer,
            Answer::Open(Opening::Split(Shared {
                from: At::from((knight, 0)),
                to: At::from((ranger, 3)),
                keep: [true, true],
            }))
        );
        assert_eq!(open.selection(), (Some((0, 0)), false));
        assert_eq!(opened(&mut open, kit, &view, answer), Answer::Changed);
        assert_eq!(frames(&open).len(), 9);
        assert!(open.moved(over(&open, h3_ui::split::CANCEL), &texts));
        assert_eq!(open.key(Scan::plain(ESCAPE), "e"), Answer::Changed);
        assert_eq!(open.key_up("e"), Answer::Changed);
        assert!(open.child().is_none());
        assert_eq!(open.selection(), (None, false));
        assert!(frames(&open).is_empty());
        assert_eq!(splits(&open), [true, true]);
        // Shift over the empty slot: the dialog; a count typed and its OK the engine's command,
        // the press's end at the update.
        press(&mut open, ARMY, false);
        let answer = press(&mut open, ARMY + 10, true);
        opened(&mut open, kit, &view, answer);
        assert_eq!(open.typed('3'), Answer::Changed);
        assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
        let Answer::Command(GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Split { .. },
            },
        }) = open.key_up("r")
        else {
            panic!("no split");
        };
        assert_eq!(open.selection(), (Some((0, 0)), false));
        open.update(laid(&shown), shown.clone());
        assert_eq!(open.selection(), (None, false));
        assert!(frames(&open).is_empty());
        // Shift over another creature: a swap; in the split mode the same.
        press(&mut open, ARMY, false);
        assert_eq!(
            press(&mut open, ARMY + 8, true),
            army_move((knight, 0), (ranger, 1))
        );
        open.update(laid(&shown), shown.clone());
        assert_eq!(open.selection(), (None, false));
        // A move across, within one army.
        press(&mut open, ARMY + 2, false);
        assert_eq!(
            press(&mut open, ARMY + 10, false),
            army_move((knight, 2), (ranger, 3))
        );
        open.update(laid(&shown), shown.clone());
        press(&mut open, ARMY + 2, false);
        assert_eq!(
            press(&mut open, ARMY + 5, false),
            army_move((knight, 2), (knight, 5))
        );
        open.update(laid(&shown), shown.clone());
        // A merge within the visited hero's army and across.
        let mut merged = shown.clone();
        merged.heroes[1].army[2] = Some(merged.heroes[1].army[0].unwrap());
        merged.heroes[0].army[3] = Some(merged.heroes[1].army[0].unwrap());
        open.update(laid(&merged), merged.clone());
        press(&mut open, ARMY + 7, false);
        assert_eq!(
            press(&mut open, ARMY + 9, false),
            army_move((ranger, 0), (ranger, 2))
        );
        open.update(laid(&merged), merged.clone());
        press(&mut open, ARMY + 7, false);
        assert_eq!(
            press(&mut open, ARMY + 3, false),
            army_move((ranger, 0), (knight, 3))
        );
        open.update(laid(&merged), merged.clone());
        // A lone stack: never into the other army's empty slot nor merged away, swapped.
        let mut lone = shown.clone();
        lone.heroes[0].army = [Some((0, 12)), None, None, None, None, None, None];
        lone.heroes[1].army[2] = Some((0, 4));
        open.update(laid(&lone), lone.clone());
        for target in [ARMY + 10, ARMY + 9] {
            press(&mut open, ARMY, false);
            assert_eq!(press(&mut open, target, false), Answer::Changed);
            assert_eq!(open.selection(), (None, false));
        }
        press(&mut open, ARMY, false);
        assert_eq!(
            press(&mut open, ARMY + 8, false),
            army_move((knight, 0), (ranger, 1))
        );
        open.update(laid(&lone), lone.clone());
        press(&mut open, ARMY + 9, false);
        assert_eq!(
            press(&mut open, ARMY, false),
            army_move((ranger, 2), (knight, 0))
        );
        open.update(laid(&lone), lone.clone());
        // The lone stack pressed again: its creature dialog, modal, no Dismiss; its close by
        // Escape the press's end.
        press(&mut open, ARMY, false);
        let answer = press(&mut open, ARMY, false);
        assert_eq!(
            answer,
            Answer::Open(Opening::View {
                side: 0,
                slot: 0,
                dismiss: false
            })
        );
        opened(&mut open, kit, &view, answer);
        assert!(matches!(open.child(), Some(Child::Creature(_))));
        assert!(open.child_mut().is_some());
        assert_eq!(open.boxes().len(), 2);
        assert_eq!(
            open.press([400, 300], (true, false), &texts),
            Answer::Nothing
        );
        // E24 M6 T6h (design §6.49): the right button held on its luck: the description over it.
        let luck = over(&open, stats::LUCK);
        let described = open.press(luck, (true, false), &texts);
        let Answer::Described(_, Some(picture)) = described else {
            panic!("{described:?}");
        };
        assert_eq!(picture.def, "ilck82.def");
        assert_eq!(open.describe(open.window.message.clone()), Answer::Changed);
        assert_eq!(open.boxes().len(), 3);
        assert_eq!(open.right_release(), Answer::Changed);
        assert_eq!(open.right_release(), Answer::Nothing);
        assert_eq!(open.boxes().len(), 2);
        assert_eq!(open.key(Scan::plain(0x2C), "z"), Answer::Nothing);
        assert_eq!(open.key(Scan::plain(ESCAPE), "e"), Answer::Changed);
        assert_eq!(open.key_up("e"), Answer::Changed);
        assert!(open.child().is_none());
        assert_eq!(open.selection(), (None, false));
        // Three stacks: its Dismiss offered, its question's yes the engine's dismissal.
        open.update(laid(&shown), shown.clone());
        press(&mut open, ARMY, false);
        let answer = press(&mut open, ARMY, false);
        assert_eq!(
            answer,
            Answer::Open(Opening::View {
                side: 0,
                slot: 0,
                dismiss: true
            })
        );
        opened(&mut open, kit, &view, answer);
        let dismiss = over(&open, stats::DISMISS);
        assert_eq!(click_at(&mut open, dismiss), Answer::Changed);
        let yes = over(&open, message::YES);
        assert!(matches!(
            click_at(&mut open, yes),
            Answer::Command(GameCommand::Manage {
                manage: Manage::Army {
                    command: ArmyCommand::Dismiss { .. }
                }
            })
        ));
        open.update(laid(&shown), shown.clone());
        assert_eq!(open.selection(), (None, false));
        // An ally's hero: its stacks not selected, none taken nor swapped with, nor split into;
        // its empty slots take the viewer's stacks. A selected stack whose hero is no more the
        // viewer's moves nothing.
        let mut ally = shown.clone();
        ally.ally = Some(1);
        open.update(laid(&ally), ally.clone());
        assert_eq!(press(&mut open, ARMY + 7, false), Answer::Changed);
        assert_eq!(open.selection(), (None, false));
        press(&mut open, ARMY, false);
        assert_eq!(press(&mut open, ARMY + 7, false), Answer::Changed);
        press(&mut open, ARMY, false);
        assert_eq!(press(&mut open, ARMY + 10, true), Answer::Changed);
        assert_eq!(open.selection(), (None, false));
        press(&mut open, ARMY, false);
        assert_eq!(
            press(&mut open, ARMY + 10, false),
            army_move((knight, 0), (ranger, 3))
        );
        open.update(laid(&shown), shown.clone());
        press(&mut open, ARMY + 7, false);
        open.update(laid(&ally), ally.clone());
        assert_eq!(press(&mut open, ARMY + 10, false), Answer::Changed);
        assert_eq!(open.selection(), (None, false));
        // A portrait's hero screen's return resets the selection, the window drawn whole.
        open.update(laid(&shown), shown.clone());
        press(&mut open, ARMY, false);
        assert_eq!(press(&mut open, PORTRAIT, false), Answer::Hero(0));
        open.refresh(laid(&shown), shown.clone(), false);
        assert_eq!(open.selection(), (None, false));
        assert!(frames(&open).is_empty());
        assert_eq!(splits(&open), [true, true]);
        // An arrow's click with a stack selected: the selection kept, its frame gone (the window
        // drawn whole without them); the Quest Log its hero's owner's (E24 L9), an
        // ally's hero's nothing; OK the close, Enter too.
        let mut bag = shown.clone();
        bag.heroes[0].more = true;
        bag.heroes[0].carried = 7;
        open.update(laid(&bag), bag.clone());
        press(&mut open, ARMY, false);
        assert_eq!(frames(&open).len(), 1);
        let rotated = click(&mut open, RIGHT);
        assert_eq!(
            rotated,
            artifact_move(
                (knight, ArtifactPlace::Backpack { index: 0 }),
                (knight, ArtifactPlace::Backpack { index: 6 })
            )
        );
        open.update(laid(&bag), bag.clone());
        assert!(frames(&open).is_empty());
        assert_eq!(open.selection(), (Some((0, 0)), false));
        assert_eq!(splits(&open), [false, false]);
        for side in [0, 1] {
            let asked = click(&mut open, QUESTS + side);
            assert_eq!(asked, Answer::Open(Opening::Quests));
            let child = meeting::child(&mut open, kit, &view, Opening::Quests);
            assert_eq!(open.give(child), Answer::Changed);
            assert!(matches!(open.child(), Some(Child::Quests(_))));
            let ok = over(&open, message::OK);
            assert_eq!(click_at(&mut open, ok), Answer::Changed);
            assert!(open.child().is_none());
            assert_eq!(open.selection(), (Some((0, 0)), false));
        }
        let mut other = Open::new(laid(&ally), ally.clone(), Memory::new(Bugs::Fixed));
        for side in [0, 1] {
            let asked = click(&mut other, QUESTS + side);
            let opens = ally.ally != Some(usize::from(side));
            assert_eq!(asked == Answer::Open(Opening::Quests), opens, "{side}");
        }
        assert_eq!(click(&mut open, OK), Answer::Close);
        assert_eq!(open.key(Scan::plain(0x2C), "z"), Answer::Nothing);
        assert_eq!(open.key(Scan::plain(RETURN), "r"), Answer::Changed);
        assert_eq!(open.key_up("r"), Answer::Close);
        assert_eq!(open.typed('1'), Answer::Nothing);
    });
}

#[test]
fn without_the_artifacts_moves_nothing_is_picked_up() {
    // E24 M6 T4b4 (design §6.20): a host that reads no held artifact
    // takes no pick-up and no arrow (`Open::with_artifact_moves` off); the
    // Catapult's box stays.
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let mut many = shown.clone();
    many.heroes[1].carried = 6;
    many.heroes[1].more = true;
    let laid = meeting::layout(&layout, &many, (0, true, Bugs::Original), &texts);
    let mut open = Open::new(laid.clone(), many.clone(), Memory::new(Bugs::Fixed));
    // The visitor's helm, its first carried artifact, the visited hero's: nothing held.
    for id in [WORN, BACKPACK, WORN + 19, BACKPACK + 5] {
        assert_eq!(press(&mut open, id, false), Answer::Changed, "{id}");
        assert_eq!((open.held(), open.cursor()), (None, None));
    }
    // The visited hero's arrows rotate nothing.
    assert_eq!(click(&mut open, RIGHT + 1), Answer::Nothing);
    assert_eq!(click(&mut open, LEFT + 1), Answer::Nothing);
    // The Catapult's box as with them.
    assert!(matches!(
        press(&mut open, WORN + 16, false),
        Answer::Open(Opening::Told(_, Style::Ok))
    ));
    // With them the helm is picked up.
    let mut moves = Open::new(laid, many, Memory::new(Bugs::Fixed)).with_artifact_moves();
    assert_eq!(press(&mut moves, WORN, false), Answer::Refresh);
    assert_eq!(moves.cursor(), Some(19));
}

#[test]
fn every_artifact_move_is_the_original_s() {
    let (view, manifest) = met(MAP, (10, 10), [1, 0]);
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = |m: &Meeting| meeting::layout(&layout, m, (0, true, Bugs::Original), &texts);
    let [knight, ranger] = [shown.heroes[0].hero, shown.heroes[1].hero];
    let worn = |side: usize, p: usize| ArtifactPlace::Worn {
        position: shown.heroes[side].positions[p],
    };
    let carried = |index: u16| ArtifactPlace::Backpack { index };
    let manage = |manage: Manage| GameCommand::Manage { manage };
    let moved = |from, to| {
        manage(Manage::Artifact {
            from: ArtifactAt {
                hero: knight,
                place: from,
            },
            to: ArtifactAt {
                hero: ranger,
                place: to,
            },
        })
    };
    // The helm held: off the knight, both heads lit (the host's reads).
    let mut holding = shown.clone();
    holding.heroes[0].worn[0] = None;
    holding.heroes[0].artifacts[0] = None;
    holding.heroes[0].lit[0] = true;
    holding.heroes[1].lit[0] = true;
    let helm = Held {
        artifact: 19,
        spell: None,
        place: worn(0, 0),
        at: Some(0),
    };
    with_kit(&manifest, |kit| {
        let mut open = Open::new(laid(&shown), shown.clone(), Memory::new(Bugs::Original))
            .with_combinations(BTreeSet::from([5]))
            .with_artifact_moves();
        assert_eq!(open.combinations(), &BTreeSet::from([5]));
        assert_eq!(
            (open.held(), open.cursor(), open.pending()),
            (None, None, Vec::new())
        );
        // An empty position nothing; the Catapult's and the Spell Book's an OK box, centred.
        assert_eq!(press(&mut open, WORN + 1, false), Answer::Changed);
        for id in [WORN + 16, WORN + 19 + 17] {
            let answer = press(&mut open, id, false);
            let Answer::Open(Opening::Told(told, Style::Ok)) = &answer else {
                panic!("{answer:?}");
            };
            assert_eq!((told.text.as_str(), told.top), ("not traded", None));
            opened(&mut open, kit, &view, answer);
            assert_eq!(open.typed('1'), Answer::Nothing);
            assert_eq!(click_at(&mut open, [5, 5]), Answer::Nothing);
            let ok = over(&open, message::OK);
            assert_eq!(click_at(&mut open, ok), Answer::Changed);
            assert!(open.child().is_none());
        }
        // A stack selected, the helm picked up: on the cursor, the selection reset at the
        // press's end (the host's update), both heads lit.
        press(&mut open, ARMY, false);
        assert_eq!(press(&mut open, WORN, false), Answer::Refresh);
        assert_eq!(open.held(), Some((0, &helm)));
        assert_eq!(open.cursor(), Some(19));
        open.update(laid(&holding), holding.clone());
        assert_eq!(open.selection(), (None, false));
        let now = &open.window.message.shown;
        assert_eq!(now.frames.get(&(WORN + 19)), Some(&144));
        assert_eq!(now.frames.get(&WORN), Some(&144));
        assert!(now.states.get(&(UNDER + 19)).is_some_and(|s| s.hidden));
        // While held the hover writes; a right press shows Split's text alone; the army and the
        // other items take nothing; a position that does not take it nothing.
        let portrait = spot(&open, PORTRAIT + 1);
        assert!(open.moved(portrait, &texts));
        assert_eq!(
            open.status(),
            format!("{} the {}", shown.heroes[1].name, shown.heroes[1].class)
        );
        assert_eq!(
            open.press(spot(&open, ARMY), (true, false), &texts),
            Answer::Nothing
        );
        assert!(matches!(
            open.press(spot(&open, SPLIT), (true, false), &texts),
            Answer::Open(Opening::Told(_, Style::Popup))
        ));
        for id in [ARMY, NAME, WORN + 19 + 2] {
            assert_eq!(press(&mut open, id, false), Answer::Changed);
        }
        assert_eq!(open.held(), Some((0, &helm)));
        // Back where it was off: no move.
        assert_eq!(press(&mut open, WORN, false), Answer::Refresh);
        assert_eq!(open.held(), None);
        open.update(laid(&shown), shown.clone());
        // Onto the visited hero's empty head: the engine's move, nothing held.
        press(&mut open, WORN, false);
        open.update(laid(&holding), holding.clone());
        assert_eq!(
            press(&mut open, WORN + 19, false),
            Answer::Command(moved(worn(0, 0), worn(1, 0)))
        );
        assert_eq!(open.held(), None);
        // Onto its Skull Helmet: the swap, the Skull Helmet held at the helm's place.
        let mut swapping = holding.clone();
        swapping.heroes[1].worn[0] = Some(20);
        swapping.heroes[1].artifacts[0] = Some(20);
        open.update(laid(&shown), shown.clone());
        press(&mut open, WORN, false);
        open.update(laid(&swapping), swapping.clone());
        assert_eq!(
            press(&mut open, WORN + 19, false),
            Answer::Command(moved(worn(0, 0), worn(1, 0)))
        );
        let skull = Held {
            artifact: 20,
            ..helm
        };
        assert_eq!((open.held(), open.cursor()), (Some((0, &skull)), Some(20)));
        // The move refused (the turn's time ran out before it; E24 M6 T8, R2-8): none is held, neither
        // the one dropped nor the one the swap took off its position.
        let mut refused = open.clone();
        refused.move_refused();
        assert_eq!((refused.held(), refused.cursor()), (None, None));
        // Where the Skull Helmet does not go back to the knight's head (E24 M6 T9, design §6.57):
        // to a backpack first, the ranger's or the knight's, then the helm; held there. With a
        // question both moves wait for its answer.
        let from = |hero: u16, place| ArtifactAt { hero, place };
        let end = carried(3);
        for (side, bag) in [(1, ranger), (0, knight)] {
            for asks in [None, Some(Dropped::Completes(130))] {
                let mut lifting = swapping.clone();
                lifting.heroes[1].lifts[0] = Some(Lift::To(from(bag, end)));
                lifting.heroes[1].dropped[0] = asks;
                open.update(laid(&shown), shown.clone());
                press(&mut open, WORN, false);
                open.update(laid(&lifting), lifting.clone());
                let answer = press(&mut open, WORN + 19, false);
                let moves = vec![
                    manage(Manage::Artifact {
                        from: from(ranger, worn(1, 0)),
                        to: from(bag, end),
                    }),
                    moved(worn(0, 0), worn(1, 0)),
                ];
                if asks.is_some() && side == 1 {
                    assert!(matches!(answer, Answer::Open(Opening::Told(..))));
                    assert_eq!(open.pending(), moves);
                    opened(&mut open, kit, &view, answer);
                    let no = over(&open, message::NO);
                    assert_eq!(click_at(&mut open, no), Answer::Commands(moves));
                } else {
                    // The second asking: the player was asked of it already.
                    assert_eq!(answer, Answer::Commands(moves));
                }
                let held = Held {
                    place: end,
                    at: None,
                    ..skull
                };
                assert_eq!(open.held(), Some((side, &held)));
                open.move_refused();
            }
        }
        open.update(laid(&shown), shown.clone());
        press(&mut open, WORN, false);
        open.update(laid(&swapping), swapping.clone());
        press(&mut open, WORN + 19, false);
        // An ally's hero's artifact neither swapped nor picked up, nor its carried ones; the
        // Skull Helmet back on the knight's head.
        let mut ally = swapping.clone();
        ally.ally = Some(1);
        open.update(laid(&ally), ally.clone());
        assert_eq!(press(&mut open, WORN + 19, false), Answer::Changed);
        assert_eq!(press(&mut open, WORN, false), Answer::Refresh);
        open.update(laid(&ally), ally.clone());
        for id in [WORN + 19, BACKPACK + 5] {
            assert_eq!(press(&mut open, id, false), Answer::Changed);
            assert_eq!(open.held(), None);
        }
        // A drop completing a combination: its question, the move waiting for the answer; its
        // yes the move and the assembly on the hero dropped on. Asked once; a combination
        // dropped remembered without a question.
        let mut asking = holding.clone();
        asking.heroes[1].lit[2] = true;
        asking.heroes[1].dropped[2] = Some(Dropped::Completes(136));
        asking.heroes[1].dropped[0] = Some(Dropped::Whole(140));
        let neck = shown.heroes[1].positions[2];
        open.update(laid(&shown), shown.clone());
        press(&mut open, WORN, false);
        open.update(laid(&asking), asking.clone());
        let answer = press(&mut open, WORN + 19 + 2, false);
        assert!(matches!(&answer, Answer::Open(Opening::Told(t, Style::OkCancel)) if t.asks));
        assert_eq!(open.pending(), [moved(worn(0, 0), worn(1, 2))]);
        assert!(open.combinations().contains(&136));
        opened(&mut open, kit, &view, answer);
        assert_eq!(open.cursor(), None);
        let yes = over(&open, message::YES);
        assert_eq!(
            click_at(&mut open, yes),
            Answer::Commands(vec![
                moved(worn(0, 0), worn(1, 2)),
                manage(Manage::Assemble {
                    hero: ranger,
                    at: neck
                })
            ])
        );
        for (target, whole) in [(WORN + 19 + 2, None), (WORN + 19, Some(140))] {
            open.update(laid(&shown), shown.clone());
            press(&mut open, WORN, false);
            open.update(laid(&asking), asking.clone());
            let p = usize::from(target - WORN - 19);
            assert_eq!(
                press(&mut open, target, false),
                Answer::Command(moved(worn(0, 0), worn(1, p)))
            );
            if let Some(whole) = whole {
                assert!(open.combinations().contains(&whole));
            }
        }
        // Its no: the move alone. Back where it was off: the assembly alone at a yes, the screen
        // laid out again at a no.
        asking.heroes[1].dropped[2] = Some(Dropped::Completes(139));
        asking.heroes[0].dropped[0] = Some(Dropped::Completes(137));
        open.update(laid(&shown), shown.clone());
        press(&mut open, WORN, false);
        open.update(laid(&asking), asking.clone());
        let answer = press(&mut open, WORN + 19 + 2, false);
        opened(&mut open, kit, &view, answer);
        let no = over(&open, message::NO);
        assert_eq!(
            click_at(&mut open, no),
            Answer::Command(moved(worn(0, 0), worn(1, 2)))
        );
        open.update(laid(&shown), shown.clone());
        press(&mut open, WORN, false);
        open.update(laid(&asking), asking.clone());
        let answer = press(&mut open, WORN, false);
        opened(&mut open, kit, &view, answer);
        let yes = over(&open, message::YES);
        assert_eq!(
            click_at(&mut open, yes),
            Answer::Command(manage(Manage::Assemble {
                hero: knight,
                at: shown.heroes[0].positions[0]
            }))
        );
        asking.heroes[0].dropped[0] = Some(Dropped::Completes(138));
        open.update(laid(&shown), shown.clone());
        press(&mut open, WORN, false);
        open.update(laid(&asking), asking.clone());
        let answer = press(&mut open, WORN, false);
        opened(&mut open, kit, &view, answer);
        let no = over(&open, message::NO);
        assert_eq!(click_at(&mut open, no), Answer::Refresh);
        // A carried artifact picked up (a selection kept); dropped into the other backpack at the
        // place, into its own past its end at the end, back at its place; refused by a backpack.
        open.update(laid(&shown), shown.clone());
        press(&mut open, ARMY, false);
        assert_eq!(press(&mut open, BACKPACK + 3, false), Answer::Changed);
        assert_eq!(press(&mut open, BACKPACK, false), Answer::Refresh);
        let pack = Held {
            artifact: 20,
            spell: None,
            place: carried(0),
            at: None,
        };
        assert_eq!(open.held(), Some((0, &pack)));
        let mut bagging = shown.clone();
        bagging.heroes[0].backpack.remove(0);
        bagging.heroes[0].carried = 1;
        open.update(laid(&bagging), bagging.clone());
        assert_eq!(open.selection(), (Some((0, 0)), false));
        assert_eq!(
            press(&mut open, BACKPACK + 7, false),
            Answer::Command(moved(carried(0), carried(2)))
        );
        open.update(laid(&shown), shown.clone());
        for (k, place) in [(4, Some(carried(1))), (0, None)] {
            press(&mut open, BACKPACK, false);
            open.update(laid(&bagging), bagging.clone());
            let answer = press(&mut open, BACKPACK + k, false);
            match place {
                Some(to) => assert_eq!(
                    answer,
                    Answer::Command(manage(Manage::Artifact {
                        from: ArtifactAt {
                            hero: knight,
                            place: carried(0)
                        },
                        to: ArtifactAt {
                            hero: knight,
                            place: to
                        },
                    }))
                ),
                None => assert_eq!(answer, Answer::Refresh),
            }
            open.update(laid(&shown), shown.clone());
        }
        press(&mut open, BACKPACK, false);
        bagging.heroes[1].refusal = Some(Refusal::Large);
        open.update(laid(&bagging), bagging.clone());
        assert!(matches!(
            press(&mut open, BACKPACK + 5, false),
            Answer::Open(Opening::Told(_, Style::Ok))
        ));
        assert_eq!(open.held(), Some((0, &pack)));
        // The visited hero's arrow with its second carried artifact held off it: one move within
        // its backpack, the held one's index moved along; nothing past five held.
        let mut arrows = shown.clone();
        open = Open::new(laid(&arrows), arrows.clone(), Memory::new(Bugs::Original))
            .with_artifact_moves();
        assert_eq!(press(&mut open, BACKPACK + 6, false), Answer::Refresh);
        arrows.heroes[1].carried = 6;
        open.update(laid(&arrows), arrows.clone());
        let place = |index| ArtifactPlace::Backpack { index };
        let within = |from, to| {
            Answer::Command(manage(Manage::Artifact {
                from: ArtifactAt {
                    hero: ranger,
                    place: place(from),
                },
                to: ArtifactAt {
                    hero: ranger,
                    place: place(to),
                },
            }))
        };
        assert_eq!(click(&mut open, RIGHT + 1), within(0, 6));
        assert_eq!(open.held().map(|(_, h)| h.place), Some(place(0)));
        open.update(laid(&arrows), arrows.clone());
        assert_eq!(click(&mut open, LEFT + 1), within(6, 0));
        arrows.heroes[0].more = true;
        open.update(laid(&arrows), arrows.clone());
        assert_eq!(click(&mut open, LEFT), Answer::Nothing);
        // The right press's questions: a combination's disassembly and a part's assembly at its
        // yes on that side's hero, the screen refreshed and drawn whole (no frames, a stack
        // selected kept); a no nothing; an artifact of no question its box alone.
        let mut asks = shown.clone();
        asks.heroes[0].asks[3] = Some(Ask::Disassemble);
        asks.heroes[1].asks[0] = Some(Ask::Assemble(136));
        asks.heroes[1].worn[0] = Some(123);
        asks.heroes[1].artifacts[0] = Some(123);
        for (id, hero, p, expected) in [
            (WORN + 3, knight, 3, Some(true)),
            (WORN + 19, ranger, 0, Some(false)),
            (WORN + 19, ranger, 0, None),
        ] {
            open = Open::new(laid(&asks), asks.clone(), Memory::new(Bugs::Original))
                .with_artifact_moves();
            press(&mut open, ARMY, false);
            let answer = open.press(spot(&open, id), (true, false), &texts);
            assert!(matches!(
                &answer,
                Answer::Open(Opening::Told(_, Style::OkCancel))
            ));
            opened(&mut open, kit, &view, answer);
            let at = shown.heroes[usize::from(hero == ranger)].positions[p];
            let button = if expected.is_some() {
                message::YES
            } else {
                message::NO
            };
            let button = over(&open, button);
            let answer = click_at(&mut open, button);
            match expected {
                Some(true) => assert_eq!(
                    answer,
                    Answer::Command(manage(Manage::Disassemble { hero, at }))
                ),
                Some(false) => assert_eq!(
                    answer,
                    Answer::Command(manage(Manage::Assemble { hero, at }))
                ),
                None => assert_eq!(answer, Answer::Changed),
            }
            assert_eq!(frames(&open).len(), 1);
            open.update(laid(&asks), asks.clone());
            assert_eq!(frames(&open).len(), usize::from(expected.is_none()));
            assert_eq!(open.selection(), (Some((0, 0)), false));
        }
        let answer = open.press(spot(&open, WORN + 6), (true, false), &texts);
        assert!(matches!(
            answer,
            Answer::Open(Opening::Told(_, Style::Popup))
        ));
    });
}

/// Red's Knight beside Blue's Ranger, Blue on Red's team (the map's teams), Tan's hero their enemy
/// far off (E24 M6 T4b3b): the Ranger with Pikemen and Centaurs, the Admiral's Hat's parts worn
/// whole (the Sea Captain's Hat, the Necklace of Ocean Guidance), the Diplomat's Ring and two of
/// the Bow of the Sharpshooter's parts worn, two artifacts carried.
const ALLY: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 0, experience = 400, map_army = [[0, 10], [2, 6], [4, 3]], worn = [[3, 7]], backpack = [62, 37, 46] },
    { at = [11, 10], owner = 1, class = 2, experience = 200, map_army = [[0, 4], [14, 5]], worn = [[0, 123], [2, 71], [6, 67], [9, 60], [10, 61]], backpack = [20, 8] },
    { at = [30, 30], owner = 2, class = 9 },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
view = [0, 0, 0]
"#;

#[test]
fn what_a_drop_leaves_without_another_place_stays_in_hand_until_one_command() {
    // E24 M6 T9 (design §6.68, HER-ART-009, MCL-Q264; both backpacks full): the knight's helm onto
    // the ranger's combination, that onto the knight's cape, the cape onto the ranger: the original's
    // cursor holds each in turn (`swap_worn_click` 0x5AF91C), one command makes them.
    let (view, manifest) = met(MAP, (10, 10), [1, 0]);
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = |m: &Meeting| meeting::layout(&layout, m, (0, true, Bugs::Original), &texts);
    let place = |side: usize, p: usize| ArtifactPlace::Worn {
        position: shown.heroes[side].positions[p],
    };
    let at = |side: usize, place| ArtifactAt {
        hero: shown.heroes[side].hero,
        place,
    };
    let drop = |side: usize, p: usize| HeldStep::Drop {
        to: at(side, place(side, p)),
    };
    let build = |side: usize, p: usize| HeldStep::Assemble {
        hero: shown.heroes[side].hero,
        at: shown.heroes[side].positions[p],
    };
    let made = |steps: Vec<HeldStep>| GameCommand::Manage {
        manage: Manage::Held {
            from: at(0, place(0, 0)),
            steps,
        },
    };
    // The heroes as the host reads them: each side's head (0) and shoulders (1).
    let state = |worn: [[Option<u32>; 2]; 2]| {
        let mut m = shown.clone();
        for (screen, worn) in m.heroes.iter_mut().zip(worn) {
            for (p, artifact) in worn.into_iter().enumerate() {
                screen.worn[p] = artifact;
                screen.artifacts[p] = artifact;
                screen.lit[p] = true;
            }
        }
        m
    };
    let begun = state([[Some(19), Some(55)], [Some(140), None]]);
    let mut lifting = state([[None, Some(55)], [Some(140), None]]);
    lifting.heroes[1].lifts[0] = Some(Lift::InHand);
    let first = state([[None, Some(55)], [Some(19), None]]);
    let second = state([[None, Some(140)], [Some(19), None]]);
    let held = |artifact, at| Held {
        artifact,
        spell: None,
        place: place(0, 0),
        at,
    };
    let on = |open: &mut Open, m: &Meeting, id: u16| {
        open.update(laid(m), m.clone());
        press(open, id, false)
    };
    let (his, hers) = (WORN, WORN + 19);
    with_kit(&manifest, |kit| {
        let begin = || {
            let mut open = Open::new(laid(&begun), begun.clone(), Memory::new(Bugs::Original))
                .with_artifact_moves();
            assert_eq!(press(&mut open, his, false), Answer::Refresh);
            open
        };
        let mut open = begin();
        assert_eq!(on(&mut open, &lifting, hers), Answer::Refresh);
        assert_eq!(open.held(), Some((0, &held(140, None))));
        assert_eq!(
            (open.steps(), open.cursor()),
            (&[drop(1, 0)][..], Some(140))
        );
        // The helm onto the combination again: the helm in hand once more, and back at its place
        // nothing was done.
        let mut undone = open.clone();
        assert_eq!(on(&mut undone, &first, hers), Answer::Refresh);
        assert_eq!(undone.held(), Some((0, &held(19, Some(0)))));
        assert!(undone.steps().is_empty());
        assert_eq!(on(&mut undone, &lifting, his), Answer::Refresh);
        assert_eq!(undone.held(), None);
        // The engine refused, or the action passed: nothing in hand, nothing done.
        let mut refused = open.clone();
        refused.move_refused();
        assert_eq!((refused.held(), refused.steps()), (None, &[][..]));
        // A backpack with room takes it, the last of the steps; a full one says so, it stays in hand.
        let mut bag = open.clone();
        let end = HeldStep::Drop {
            to: at(1, ArtifactPlace::Backpack { index: 4 }),
        };
        let answer = on(&mut bag, &first, BACKPACK + 9);
        assert_eq!(answer, Answer::Command(made(vec![drop(1, 0), end])));
        assert_eq!((bag.held(), bag.steps()), (None, &[][..]));
        let mut full = first.clone();
        full.heroes[1].refusal = Some(Refusal::Full);
        let mut kept = open.clone();
        let answer = on(&mut kept, &full, BACKPACK + 5);
        assert!(matches!(answer, Answer::Open(Opening::Told(_, Style::Ok))));
        assert_eq!((kept.held(), kept.steps()), (open.held(), open.steps()));
        // Its own first position free: the exchange of two.
        let mut two = open.clone();
        let answer = on(&mut two, &first, his);
        assert_eq!(answer, Answer::Command(made(vec![drop(1, 0), drop(0, 0)])));
        // A third taken up, and put back by the same drop.
        assert_eq!(on(&mut open, &first, his + 1), Answer::Refresh);
        assert_eq!(open.held(), Some((0, &held(55, None))));
        assert_eq!(open.steps(), [drop(1, 0), drop(0, 1)]);
        let mut back = open.clone();
        assert_eq!(on(&mut back, &second, his + 1), Answer::Refresh);
        assert_eq!(
            (back.held(), back.steps()),
            (Some((0, &held(140, None))), &[drop(1, 0)][..])
        );
        // The third put down: nothing in hand, all of it sent.
        let all = vec![drop(1, 0), drop(0, 1), drop(1, 1)];
        assert_eq!(on(&mut open, &second, hers + 1), Answer::Command(made(all)));
        assert_eq!(
            (open.held(), open.steps(), open.pending()),
            (None, &[][..], Vec::new())
        );
        // A drop's question with another in hand, and at the last: the assembly one of the steps.
        for yes in [true, false] {
            let id = if yes { message::YES } else { message::NO };
            let mut open = begin();
            let mut asking = lifting.clone();
            asking.heroes[1].dropped[0] = Some(Dropped::Completes(136));
            let answer = on(&mut open, &asking, hers);
            assert!(matches!(&answer, Answer::Open(Opening::Told(t, Style::OkCancel)) if t.asks));
            assert_eq!((open.pending(), open.held().is_some()), (Vec::new(), true));
            opened(&mut open, kit, &view, answer);
            let button = over(&open, id);
            assert_eq!(click_at(&mut open, button), Answer::Refresh);
            let mut steps = vec![drop(1, 0)];
            steps.extend(yes.then(|| build(1, 0)));
            assert_eq!(open.steps(), steps);
            let mut asking = first.clone();
            asking.heroes[0].dropped[0] = Some(Dropped::Completes(137));
            let answer = on(&mut open, &asking, his);
            steps.push(drop(0, 0));
            assert_eq!(open.pending(), [made(steps.clone())]);
            opened(&mut open, kit, &view, answer);
            let button = over(&open, id);
            steps.extend(yes.then(|| build(0, 0)));
            assert_eq!(click_at(&mut open, button), Answer::Command(made(steps)));
        }
        // An ally's hero takes it as a gift, asked nothing; what it wears stays (MCL-Q213, -Q214).
        let mut open = begin();
        let mut own = state([[None, Some(140)], [Some(20), None]]);
        own.ally = Some(1);
        own.heroes[0].lifts[1] = Some(Lift::InHand);
        assert_eq!(on(&mut open, &own, his + 1), Answer::Refresh);
        own.heroes[0].lifts[1] = None;
        own.heroes[1].dropped[1] = Some(Dropped::Completes(138));
        assert_eq!(on(&mut open, &own, hers), Answer::Changed);
        let gift = vec![drop(0, 1), drop(1, 1)];
        assert_eq!(on(&mut open, &own, hers + 1), Answer::Command(made(gift)));
    });
}

#[test]
fn an_ally_s_hero_shows_from_the_engine_s_view_and_takes_gifts_alone() {
    let (view, manifest) = met(ALLY, (10, 10), [1, 0]);
    let shown = meeting_of(&view, &manifest).unwrap();
    assert_eq!(shown.ally, Some(1));
    let (knight, ranger) = (&shown.heroes[0], &shown.heroes[1]);
    // The ally's hero as the view gives it while the meeting is open (GAM-TEM-003): its army,
    // artifacts and facts; no kingdom's list nor quick views (its owner's), no Dismiss, the
    // formation loose, the tactics flag off.
    assert_eq!((knight.owner, ranger.owner), (0, 1));
    assert_eq!(ranger.army[..3], [Some((0, 4)), Some((14, 5)), None]);
    assert_eq!(
        [0, 2, 6, 9, 10].map(|p| ranger.artifacts[p]),
        [123, 71, 67, 60, 61].map(Some)
    );
    assert_eq!(ranger.backpack, vec![20, 8]);
    assert!(ranger.list.is_empty() && ranger.quick.is_empty() && ranger.heroes.is_empty());
    assert_eq!(
        (ranger.place, ranger.dismiss, ranger.tight, ranger.tactics),
        (None, false, false, false)
    );
    assert_eq!(ranger.asks[0], Some(Ask::Assemble(136)));
    assert_eq!(knight.list.len(), 1);
    let texts = catalogue();
    let sources = Sources {
        manifest: &manifest,
        rules: rules(),
        tables: tables(),
        catalogue: &texts,
    };
    let (large, small) = portraits();
    let portraits = Portraits {
        large: &large,
        small: &small,
    };
    let (hero_layout, layout) = layouts();
    let shows = (&hero_layout, portraits);
    // `hero::of` shows the viewer's heroes alone, `hero::met` an ally's alone.
    let ally = (ranger.hero, knight.hero);
    assert_eq!(
        hero::of(&sources, &view, ally.0, (&hero_layout, portraits, false)),
        None
    );
    assert_eq!(hero::met(&sources, &view, ally.1, shows), None);
    assert_eq!(
        hero::met(&sources, &view, ally.0, shows).as_ref(),
        Some(ranger)
    );
    // Its stack's creature dialog from its army and facts.
    let stats = creature::of(
        &sources,
        &view,
        At::from((ally.0, 0)),
        false,
        (false, None),
        Bugs::Original,
    );
    assert_eq!(stats.map(|s| s.count), Some(4));
    // A step away from it: no meeting, the ally's details its owner's.
    let (apart, _) = met(ALLY, (10, 10), [-1, 0]);
    assert_eq!(meeting_of(&apart, &manifest), None);
    assert_eq!(hero::met(&sources, &apart, ally.0, shows), None);
    // MCL-Q213: a part of the set it wears whole shows its plain box, no question (the viewer's
    // hero's asks); the left button nothing.
    let plain = hero::artifact_box(&texts, 123, None);
    assert_eq!(told_of(&shown, WORN + 19, true), plain);
    assert_eq!(meeting::pressed(&shown, WORN + 19, false, &texts), None);
    let mut own = shown.clone();
    own.ally = None;
    assert!(told_of(&own, WORN + 19, true).asks);
    let laid = |m: &Meeting| meeting::layout(&layout, m, (0, true, Bugs::Original), &texts);
    let (ranger, knight) = ally;
    with_kit(&manifest, |kit| {
        let mut open =
            Open::new(laid(&shown), shown.clone(), Memory::new(Bugs::Fixed)).with_artifact_moves();
        let answer = open.press(spot(&open, WORN + 19), (true, false), &texts);
        assert_eq!(
            answer,
            Answer::Open(Opening::Told(plain.clone(), Style::Popup))
        );
        opened(&mut open, kit, &view, answer);
        assert_eq!(open.right_release(), Answer::Changed);
        // Its stack's creature dialog held (no owner test).
        let answer = open.press(spot(&open, ARMY + 7), (true, false), &texts);
        assert_eq!(answer, Answer::Open(Opening::Creature(1, 0)));
        opened(&mut open, kit, &view, answer);
        assert!(matches!(open.child(), Some(Child::Held(_))));
        assert_eq!(open.right_release(), Answer::Changed);
        // A gift that completes its set: the move alone, nothing asked nor remembered.
        assert_eq!(press(&mut open, BACKPACK, false), Answer::Refresh);
        let mut giving = shown.clone();
        giving.heroes[1].lit[11] = true;
        giving.heroes[1].dropped[11] = Some(Dropped::Completes(137));
        open.update(laid(&giving), giving.clone());
        assert_eq!(
            press(&mut open, WORN + 19 + 11, false),
            artifact_move(
                (knight, ArtifactPlace::Backpack { index: 0 }),
                (
                    ranger,
                    ArtifactPlace::Worn {
                        position: shown.heroes[1].positions[11]
                    }
                )
            )
        );
        assert!(open.combinations().is_empty());
        assert_eq!(open.held(), None);
    });
}

#[test]
fn play_keeps_the_frames_and_the_status_line_and_lets_the_selection_go_at_a_pick_up() {
    // The user, 2026-12-22 (design §6.57): MCL-Q209 (b), the selection's frame drawn again after a
    // backpack arrow's click and a right press's yes, the selection reset at every pick-up;
    // MCL-Q210 (b), the status line's text kept after a press. The original's profile beside it.
    let (view, manifest) = met(MAP, (10, 10), [1, 0]);
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    with_kit(&manifest, |kit| {
        for bugs in [Bugs::Fixed, Bugs::Original] {
            let fixed = bugs == Bugs::Fixed;
            let kept = usize::from(fixed);
            let laid = |m: &Meeting| meeting::layout(&layout, m, (0, true, bugs), &texts);
            // The line's picture once more over its text: covered.
            let covered = |open: &Open| {
                let line = |d: &&Draw| matches!(d, Draw::Picture { y: 578, .. });
                open.draws("PLAYERS.PAL").iter().filter(line).count() == 2
            };
            let selected = |m: &Meeting| {
                let mut open =
                    Open::new(laid(m), m.clone(), Memory::new(bugs)).with_artifact_moves();
                assert_eq!(covered(&open), !fixed);
                assert!(open.moved(spot(&open, ARMY), &texts));
                let told = open.status().to_owned();
                assert!(!told.is_empty() && !covered(&open));
                press(&mut open, ARMY, false);
                assert_eq!((open.status(), covered(&open)), (told.as_str(), !fixed));
                assert_eq!(frames(&open).len(), 1);
                open
            };
            // The visited hero's arrow: its backpack turned by the engine.
            let mut arrows = shown.clone();
            arrows.heroes[1].carried = 6;
            arrows.heroes[1].more = true;
            let mut open = selected(&arrows);
            assert!(matches!(click(&mut open, RIGHT + 1), Answer::Command(_)));
            assert_eq!(frames(&open).len(), kept);
            open.update(laid(&arrows), arrows.clone());
            assert_eq!((frames(&open).len(), covered(&open)), (kept, !fixed));
            assert_eq!(open.selection(), (Some((0, 0)), false));
            // A combination's right press's yes.
            let mut asks = shown.clone();
            asks.heroes[0].asks[3] = Some(Ask::Disassemble);
            let mut open = selected(&asks);
            let answer = open.press(spot(&open, WORN + 3), (true, false), &texts);
            opened(&mut open, kit, &view, answer);
            let yes = over(&open, message::YES);
            assert!(matches!(click_at(&mut open, yes), Answer::Command(_)));
            open.update(laid(&asks), asks.clone());
            assert_eq!((frames(&open).len(), covered(&open)), (kept, !fixed));
            // A creature dialog run over it (its own draw of the screen under it).
            let mut open = selected(&shown);
            open.moved(spot(&open, ARMY + 1), &texts);
            open.moved(spot(&open, ARMY), &texts);
            let answer = press(&mut open, ARMY, false);
            opened(&mut open, kit, &view, answer);
            assert_eq!(covered(&open), !fixed);
            // A carried artifact picked up, then a worn one: the selection gone, but for a
            // carried one in the original's.
            for (id, stays) in [(BACKPACK, !fixed), (WORN, false)] {
                let mut open = selected(&shown);
                assert_eq!(press(&mut open, id, false), Answer::Refresh);
                open.update(laid(&shown), shown.clone());
                assert_eq!(open.selection().0.is_some(), stays, "{bugs:?} {id}");
                assert_eq!(frames(&open).len(), usize::from(stays));
                assert_eq!(splits(&open), [!stays; 2]);
            }
        }
    });
}

/// [`ALLY`]'s meeting with seven artifacts in the ally's backpack and two in the visitor's.
const LADEN: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 0, experience = 400, map_army = [[0, 10]], worn = [[3, 7]], backpack = [62, 37] },
    { at = [11, 10], owner = 1, class = 2, experience = 200, map_army = [[14, 5]], worn = [[9, 60]], backpack = [20, 8, 13, 19, 25, 31, 46] },
    { at = [30, 30], owner = 2, class = 9 },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
view = [0, 0, 0]
"#;

// E24 M6 T8, R3-5 (design §6.54): `swap_button_click` 0x5B10D0's arrows on an ally's side; each
// gift the engine's own.
#[test]
fn an_ally_s_backpack_turns_in_the_window_alone_and_takes_a_gift_where_it_shows() {
    let (mut state, manifest, _) = stepped(LADEN, (10, 10), [1, 0]);
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = |m: &Meeting| meeting::layout(&layout, m, (0, true, Bugs::Fixed), &texts);
    let first = meeting_of(&seen(&state), &manifest).unwrap();
    let bag = [20, 8, 13, 19, 25, 31, 46];
    assert_eq!(first.bags[1].iter().map(|b| b.0).collect::<Vec<_>>(), bag);
    let [knight, ranger] = first.heroes.each_ref().map(|h| h.hero);
    // A session that takes no artifact move turns them too.
    let mut open = Open::new(laid(&first), first.clone(), Memory::new(Bugs::Fixed));
    let shown = |open: &Open| -> Vec<u32> {
        let frames = &open.window.message.shown.frames;
        let shown: Vec<u32> = (0..5).map(|k| frames[&(BACKPACK + 5 + k)]).collect();
        assert_eq!(shown, open.meeting.heroes[1].backpack);
        shown
    };
    assert_eq!(shown(&open), bag[..5]);
    // Not turned, a gift's place is the engine's.
    let mut still = open.clone().with_artifact_moves();
    assert_eq!(press(&mut still, BACKPACK, false), Answer::Refresh);
    let place = |index| ArtifactPlace::Backpack { index };
    assert_eq!(
        press(&mut still, BACKPACK + 5 + 2, false),
        artifact_move((knight, place(0)), (ranger, place(2)))
    );
    // The first last twice, the last first three times: round the end either way.
    assert_eq!(click(&mut open, RIGHT + 1), Answer::Changed);
    assert_eq!(shown(&open), [8, 13, 19, 25, 31]);
    click(&mut open, RIGHT + 1);
    assert_eq!(shown(&open), [13, 19, 25, 31, 46]);
    for five in [
        [8, 13, 19, 25, 31],
        [20, 8, 13, 19, 25],
        [46, 20, 8, 13, 19],
    ] {
        assert_eq!(click(&mut open, LEFT + 1), Answer::Changed);
        assert_eq!(shown(&open), five);
    }
    // The hover names what shows; the view as it is keeps the turn, the hero screen's return too.
    let second = spot(&open, BACKPACK + 5 + 1);
    open.moved(second, &texts);
    assert_eq!(open.status(), "artifact artifact 20");
    open.update(laid(&first), first.clone());
    assert_eq!(shown(&open), [46, 20, 8, 13, 19]);
    open.refresh(laid(&first), first.clone(), false);
    assert_eq!(shown(&open), [46, 20, 8, 13, 19]);
    // A gift onto the third place shown goes there in the engine's own order: before the 8.
    let mut open = open.with_artifact_moves();
    let mut give = |open: &mut Open, k: u16, index: u16| {
        assert_eq!(press(open, BACKPACK, false), Answer::Refresh);
        let answer = press(open, BACKPACK + 5 + k, false);
        let there = artifact_move((knight, place(0)), (ranger, place(index)));
        assert_eq!(answer, there);
        let Answer::Command(command) = answer else {
            panic!("no gift")
        };
        play(&mut state, command);
        let after = meeting_of(&seen(&state), &manifest).unwrap();
        open.update(laid(&after), after);
    };
    give(&mut open, 2, 1);
    assert_eq!(shown(&open), [46, 20, 62, 8, 13]);
    assert_eq!(open.held(), None);
    // One onto the first: before the first shown, which moves a place on in the engine's.
    give(&mut open, 0, 7);
    assert_eq!(shown(&open), [37, 46, 20, 62, 8]);
    // A gift refused changes nothing.
    let after = meeting_of(&seen(&state), &manifest).unwrap();
    let mut refused = open.clone();
    refused.update(laid(&after), after);
    assert_eq!(shown(&refused), shown(&open));
    // An ally's five or fewer: the arrow disabled, no click; a stray one nothing.
    let mut few = first.clone();
    few.bags[1].truncate(5);
    (few.heroes[1].carried, few.heroes[1].more) = (5, false);
    open.update(laid(&few), few.clone());
    assert_eq!(shown(&open), bag[..5]);
    assert_eq!(press(&mut open, RIGHT + 1, false), Answer::Nothing);
    few.heroes[1].more = true;
    open.update(laid(&few), few);
    assert_eq!(click(&mut open, RIGHT + 1), Answer::Nothing);
    // Between two of the viewer's: no bag of its own, the arrow the engine's move.
    assert!(the_meeting().1.bags.iter().all(Vec::is_empty));
}

/// Red's Knight beside Blue's Ranger, an ally's, two stacks each, both carrying more than five.
const TRADE: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 0, experience = 400, map_army = [[0, 10], [2, 6]], worn = [[3, 7]], backpack = [62, 37, 8, 13, 19, 25] },
    { at = [11, 10], owner = 1, class = 2, experience = 200, map_army = [[0, 4], [14, 5]], worn = [[9, 60]], backpack = [20, 8, 13, 19, 25, 31, 46] },
    { at = [30, 30], owner = 2, class = 9 },
]
teams = [0, 0, 1, 2, 3, 4, 5, 6]
teams_in_map = true
view = [0, 0, 0]
"#;

// E24 M6 T9 (design §6.61, GAM-TEM-005, MCL-Q256 (b), MCL-Q257): both players' screens over one
// engine, each playing its own answers.
#[test]
fn a_trade_is_moved_by_the_player_that_acts_and_shown_to_both() {
    let (mut state, manifest, _) = stepped_in(TRADE, (10, 10), [1, 0], true);
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid =
        |m: &Meeting, player: u8| meeting::layout(&layout, m, (player, true, Bugs::Fixed), &texts);
    let shown =
        |state: &GameState, player: u8| meeting_of(&seen_by(state, player), &manifest).unwrap();
    let opened = |state: &GameState, player: u8| {
        let shown = shown(state, player);
        Open::new(laid(&shown, player), shown, Memory::new(Bugs::Fixed)).with_artifact_moves()
    };
    let mut red = opened(&state, 0);
    let mut blue = opened(&state, 1);
    // The visitor on the left on both, its player acting: the right arrow, the button its alone.
    assert_eq!(red.meeting.heroes.each_ref().map(|h| h.owner), [0, 1]);
    assert_eq!(blue.meeting.heroes.each_ref().map(|h| h.owner), [0, 1]);
    assert_eq!((red.meeting.ally, blue.meeting.ally), (Some(1), Some(0)));
    let looks = |open: &Open| {
        let items = &open.window.message.dialog.items;
        let Item::Picture(arrow) = &items[1] else {
            panic!("no arrow: {:?}", items[1])
        };
        assert_eq!(
            (arrow.id, arrow.at, arrow.size),
            (0, [366, 250], Some([67, 271]))
        );
        assert_eq!(items.last().map(Item::id), Some(PASS));
        assert_eq!(area(items, PASS), ([351, 189], [98, 48]));
        (
            arrow.picture.clone(),
            open.window.message.shown.states[&PASS].disabled,
        )
    };
    let [right, left] = ["trarrowr.pcx", "trarrowl.pcx"].map(String::from);
    assert_eq!(looks(&red), (right.clone(), false));
    assert_eq!(looks(&blue), (right, true));
    let [knight, ranger] = red.meeting.heroes.each_ref().map(|h| h.hero);
    // Blue waits: nothing selected nor picked up, no portrait, no pass; its boxes are plain.
    for id in [
        ARMY + 7,
        WORN + 19 + 9,
        BACKPACK + 5,
        PORTRAIT + 1,
        PORTRAIT,
    ] {
        assert_eq!(press(&mut blue, id, false), Answer::Changed);
    }
    assert_eq!((blue.selection(), blue.held()), ((None, false), None));
    assert_eq!(press(&mut blue, PASS, false), Answer::Nothing);
    assert_eq!(blue.release(), Answer::Nothing);
    // Either backpack turns in its window alone.
    for side in [0, 1] {
        assert_eq!(click(&mut blue, RIGHT + side), Answer::Changed);
    }
    let first = |open: &Open| open.meeting.heroes.each_ref().map(|h| h.backpack[0]);
    assert_eq!(first(&blue), [37, 8]);
    // Red turns blue's in the window, its own by the engine's move.
    assert_eq!(click(&mut red, RIGHT + 1), Answer::Changed);
    assert_eq!(first(&red), [62, 8]);
    assert!(matches!(click(&mut red, RIGHT), Answer::Command(_)));
    // Red's stack selected and an artifact on its cursor, it passes the action: the artifact stays
    // with its hero, the selection too.
    press(&mut red, ARMY, false);
    assert_eq!(press(&mut red, BACKPACK, false), Answer::Refresh);
    let pass = Answer::Command(GameCommand::Manage {
        manage: Manage::Pass {},
    });
    assert_eq!(click(&mut red, PASS), pass);
    assert_eq!((red.held(), red.selection()), (None, (Some((0, 0)), false)));
    let pass = GameCommand::Manage {
        manage: Manage::Pass {},
    };
    play(&mut state, pass);
    let after = shown(&state, 0);
    red.update(laid(&after, 0), after);
    let after = shown(&state, 1);
    blue.synced(laid(&after, 1), after);
    assert_eq!(looks(&red), (left.clone(), true));
    assert_eq!(looks(&blue), (left, false));
    // Blue's own backpack is the engine's as it acts, red's still as blue turned it.
    assert_eq!(first(&blue), [37, 20]);
    assert_eq!(first(&red), [62, 8]);
    // Red moves nothing now: its selected stack viewed only.
    assert_eq!(press(&mut red, ARMY + 2, false), Answer::Changed);
    assert_eq!(red.selection(), (None, false));
    // Blue views its own stack without Dismiss, moves one and gives one, takes none.
    assert_eq!(press(&mut blue, ARMY, false), Answer::Changed);
    assert_eq!(blue.selection(), (None, false));
    press(&mut blue, ARMY + 7, false);
    let view = Opening::View {
        side: 1,
        slot: 0,
        dismiss: false,
    };
    assert_eq!(press(&mut blue, ARMY + 7, false), Answer::Open(view));
    blue.give(None);
    press(&mut blue, ARMY + 7, false);
    let Answer::Command(give) = press(&mut blue, ARMY + 3, false) else {
        panic!("no gift")
    };
    let slot = |hero: u16, slot: u8| At::from((hero, slot)).slot();
    let command = ArmyCommand::Move {
        from: slot(ranger, 0),
        to: slot(knight, 3),
    };
    let manage = Manage::Army { command };
    assert_eq!(give, GameCommand::Manage { manage });
    play_by(&mut state, 1, give);
    let after = shown(&state, 1);
    blue.update(laid(&after, 1), after);
    // Red sees it: blue's backpack as it is again, the message buffer the refresh's number.
    let after = shown(&state, 0);
    red.synced(laid(&after, 0), after);
    assert_eq!(red.meeting.heroes[0].army[3], Some((0, 4)));
    assert_eq!(first(&red), [62, 20]);
    // Its last stack it keeps; an artifact it gives into red's backpack where that shows.
    press(&mut blue, ARMY + 8, false);
    assert_eq!(press(&mut blue, ARMY + 4, false), Answer::Changed);
    assert_eq!(press(&mut blue, BACKPACK + 5, false), Answer::Refresh);
    let place = |index| ArtifactPlace::Backpack { index };
    assert_eq!(
        press(&mut blue, BACKPACK, false),
        artifact_move((ranger, place(0)), (knight, place(1)))
    );
    // Its portrait's screen, and either player's OK.
    assert_eq!(press(&mut blue, PORTRAIT + 1, false), Answer::Hero(1));
    assert_eq!(click(&mut blue, OK), Answer::Close);
    assert_eq!(click(&mut red, OK), Answer::Close);
}

// E24 M6 T9 (design §6.61): `swap_manager_proc` 0x5B06C1, `chat_edit_key` 0x4021F0,
// `swap_screen_hover`'s chat test.
#[test]
fn the_chat_s_line_is_typed_over_the_status_line_and_its_lines_show_between_the_armies() {
    use h3_ui::chat::{ChatKey, Sent};
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = || meeting::layout(&layout, &shown, (0, true, Bugs::Fixed), &texts);
    let mut open = Open::new(laid(), shown.clone(), Memory::new(Bugs::Fixed));
    let items = &open.window.message.dialog.items;
    assert_eq!(area(items, TEXT), ([325, 250], [148, 306]));
    assert_eq!(area(items, EDIT), ([4, 578], [724, 18]));
    let edit = |open: &Open| {
        (open.draws("players").into_iter()).find_map(|draw| match draw {
            Draw::Edit {
                item,
                x,
                y,
                text,
                caret,
            } => Some((item.id, [x, y], text, caret)),
            _ => None,
        })
    };
    let hovered = |open: &mut Open, id: u16| {
        let at = spot(open, id);
        open.moved(at, &texts)
    };
    // Closed: a hover writes its text, a character typed goes nowhere.
    assert!(hovered(&mut open, SPECIALTY));
    assert_eq!(open.status(), "specialty");
    assert_eq!(open.typed('x'), Answer::Nothing);
    assert_eq!((open.chatting(), edit(&open)), (None, None));
    // Tab: the edit over the line; the hover writes nothing, the line kept.
    assert_eq!(open.chat(ChatKey::Open), None);
    assert_eq!(edit(&open), Some((EDIT, [4, 578], String::new(), Some(0))));
    assert!(!hovered(&mut open, OK));
    assert_eq!(open.status(), "specialty");
    for c in "hi".chars() {
        assert_eq!(open.typed(c), Answer::Changed);
    }
    assert_eq!(open.chatting(), Some("hi"));
    assert_eq!(edit(&open), Some((EDIT, [4, 578], "hi".into(), Some(2))));
    // Sent: closed, the line covered until a hover.
    let sent = Sent {
        to: None,
        text: "hi".into(),
    };
    assert_eq!(open.chat(ChatKey::Send), Some(sent));
    assert_eq!((open.chatting(), edit(&open)), (None, None));
    let covers = |open: &Open| {
        let draws = open.draws("players");
        let line = |d: &&Draw| matches!(d, Draw::Picture { y: 578, .. });
        draws.iter().filter(line).count()
    };
    assert_eq!(covers(&open), 2);
    assert!(hovered(&mut open, SPECIALTY));
    assert_eq!(covers(&open), 1);
    // A line in the chat: the text, the window redrawn whole, a selection's frame gone; the text
    // stays as the window is laid out again.
    press(&mut open, ARMY, false);
    let frames = |open: &Open| {
        let draws = open.draws("players");
        let frame =
            |d: &&Draw| matches!(d, Draw::Picture { picture, .. } if picture == "TradeSel.pcx");
        draws.iter().filter(frame).count()
    };
    assert_eq!(frames(&open), 1);
    open.said("Red: hi".into());
    assert_eq!((frames(&open), covers(&open)), (0, 2));
    let text = |open: &Open| open.window.message.shown.texts[&TEXT].clone();
    assert_eq!(text(&open), "Red: hi");
    open.update(laid(), shown.clone());
    assert_eq!(text(&open), "Red: hi");
    open.synced(laid(), shown.clone());
    assert_eq!(text(&open), "Red: hi");
    open.refresh(laid(), shown.clone(), true);
    assert_eq!(text(&open), "Red: hi");
}

/// Two of Red's heroes, both with the Spell Book: the Knight (Basic Scholar, Basic Wisdom) with
/// three spells, the Ranger (Advanced Scholar) with two (Blind, whose handle is not its number: E24
/// M6 T9).
const STUDIED: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 0, map_army = [[0, 10]], map_secondary = [[18, 1], [7, 1]], spells = [53, 5, 16] },
    { at = [11, 10], class = 2, map_army = [[14, 5]], map_secondary = [[18, 2]], spells = [62, 1] },
    { at = [30, 30], owner = 1, class = 9 },
]
view = [0, 0, 0]
"#;

// E24 M6 T8, R3-4 (design §6.54): `meeting_scholar` 0x4A2940 by the engine's own events.
#[test]
fn what_scholar_taught_is_the_original_s_box() {
    let texts = catalogue();
    let (state, _, told) = stepped(STUDIED, (10, 10), [1, 0]);
    let view = seen(&state);
    let taught = scholar::of(&view, &told, rules()).unwrap();
    // The greater Scholar's hero tells, the visited one here; each list by level, the highest
    // first (recorded: E24 M6 T9, `game-scholar`), then name.
    assert_eq!(taught.level, 2);
    let [ranger, knight] = taught
        .heroes
        .each_ref()
        .map(|h| format!("hero {}", h.hero_type));
    assert_ne!(ranger, knight);
    let said = scholar::told(&taught, &texts);
    assert_eq!(
        said.text,
        format!(
            "{ranger}: learns spell 16, spell 5 and spell 53 from {knight}, and teaches spell 1 \
             and spell 62 to {knight}."
        )
    );
    assert_eq!(
        said.pictures,
        [(20, 58), (9, 16), (9, 5), (9, 53), (9, 1), (9, 62)]
    );
    // An ally's hero met: its lessons are told as what the visitor's taught it (E24 M6 T9).
    let theirs = |event: &GameEvent| match *event {
        GameEvent::HeroChanged {
            player,
            hero,
            change: HeroChange::LearnSpell { spell },
        } if view.heroes[1].id == hero => GameEvent::MeetingTaught {
            player,
            hero,
            spell,
        },
        _ => event.clone(),
    };
    let ally: Vec<GameEvent> = told.iter().map(theirs).collect();
    assert_ne!(ally, told);
    assert_eq!(scholar::of(&view, &ally, rules()), Some(taught.clone()));
    // The same step told of nothing learned, or of no meeting: no box.
    let opened = |e: &GameEvent| matches!(e, GameEvent::MeetingOpened { .. });
    let bare: Vec<GameEvent> = told.iter().filter(|e| opened(e)).cloned().collect();
    assert_eq!(bare.len(), 1);
    assert_eq!(scholar::of(&view, &bare, rules()), None);
    let unmet: Vec<GameEvent> = told.iter().filter(|e| !opened(e)).cloned().collect();
    assert_eq!(scholar::of(&view, &unmet, rules()), None);
    // A hero whose details the view lacks, or a hero it lacks: none. A spell the rules lack: left
    // out.
    let mut hidden = view.clone();
    hidden.heroes.iter_mut().for_each(|h| h.details = None);
    assert_eq!(scholar::of(&hidden, &told, rules()), None);
    hidden.heroes.clear();
    assert_eq!(scholar::of(&hidden, &told, rules()), None);
    let mut strange = told.clone();
    for event in &mut strange {
        if let GameEvent::HeroChanged {
            change: HeroChange::LearnSpell { spell },
            ..
        } = event
        {
            *spell = u16::MAX;
        }
    }
    assert_eq!(scholar::of(&view, &strange, rules()), None);
}

#[test]
fn a_record_s_meeting_tells_what_scholar_taught_alone() {
    // E24 M6 T9 (design §6.59, recorded: `game-scholar`): a record's visit to another hero lays the
    // Scholar's box out on the visited hero's tile, from beside it, whatever lies there; the
    // meeting's window is not a record's. Without lessons nothing; live, the meeting's own.
    use engine::visits::{self, NO_OBJECT, Told};
    let (state, _, told) = stepped(STUDIED, (10, 10), [1, 0]);
    let taught = scholar::of(&seen(&state), &told, rules());
    let mut visit = engine::Visit {
        at: h3_map::model::Pos { x: 11, y: 10, z: 0 },
        walk: 2,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        flag: None,
        events: Vec::new(),
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        scholar: taught.clone(),
        errand: None,
        decision: None,
    };
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml");
    let text = std::fs::read_to_string(assets).unwrap();
    let base = h3_map_view::tables::parse(&text).unwrap();
    let art = h3_map_view::tables::load(&[base], "base")
        .unwrap()
        .map
        .finds;
    let lay = |visit: &engine::Visit, open: Option<&[(usize, Decision)]>| {
        let visits = core::slice::from_ref(visit);
        visits::lay(visits, open, |_| None, &art, |_| String::new())
    };
    let laid = lay(&visit, None);
    assert_eq!(laid.len(), 1);
    assert_eq!((laid[0].at, laid[0].object), (visit.at, NO_OBJECT));
    assert!(laid[0].blocks && laid[0].walk == 2);
    assert_eq!(laid[0].told, Told::Scholar(taught.unwrap()));
    assert_eq!(lay(&visit, Some(&[])), Vec::new());
    visit.scholar = None;
    assert_eq!(lay(&visit, None), Vec::new());
}

#[test]
fn a_visitor_of_the_same_scholar_level_tells_and_the_pictures_are_eight_at_most() {
    let texts = catalogue();
    // Both Basic: the visitor tells.
    let map = STUDIED.replace("[18, 2]", "[18, 1]");
    let (state, _, told) = stepped(&map, (10, 10), [1, 0]);
    let taught = scholar::of(&seen(&state), &told, rules()).unwrap();
    assert_eq!(taught.level, 1);
    assert_eq!(scholar::told(&taught, &texts).pictures[0], (20, 57));
    assert_eq!(taught.teaches.iter().map(|s| s.1).max(), Some(53));
    // A name of the map's own; one list alone; the pictures' shares of either list.
    let named = |name: &str| Named {
        name: Some(name.into()),
        hero_type: 0,
    };
    let spells = |n: u16| (0..n).map(|s| (1, s)).collect::<Vec<_>>();
    let mut scholar = Scholar {
        heroes: [named("A"), named("B")],
        level: 3,
        learns: Vec::new(),
        teaches: spells(1),
    };
    let said = scholar::told(&scholar, &texts);
    assert_eq!(said.text, "A: teaches spell 0 to B.");
    assert_eq!(said.pictures, [(20, 59), (9, 0)]);
    (scholar.learns, scholar.teaches) = (spells(9), Vec::new());
    let said = scholar::told(&scholar, &texts);
    assert!(said.text.starts_with("A: learns spell 0, spell 1, "));
    assert!(said.text.ends_with(" and spell 8 from B."));
    assert_eq!(said.pictures.len(), 8);
    for (learns, teaches, shares) in [(6, 5, [4, 3]), (2, 6, [2, 5]), (6, 2, [5, 2])] {
        (scholar.learns, scholar.teaches) = (spells(learns), spells(teaches));
        let pictures = scholar::told(&scholar, &texts).pictures;
        assert_eq!(pictures.len(), 1 + shares[0] + shares[1]);
        assert_eq!(pictures[1 + shares[0]], (9, 0), "{learns} and {teaches}");
    }
}

#[test]
fn a_button_down_reports_its_press_sample_once_a_disabled_one_none() {
    // E24 M7 T8b (`h3_ui::press`): a Split disabled with nothing selected: none; the OK's press
    // its `button.wav`, taken once, its release none.
    let (_, shown) = the_meeting();
    let (_, layout) = layouts();
    let texts = catalogue();
    let laid = meeting::layout(&layout, &shown, (0, true, Bugs::Original), &texts);
    let mut open = Open::new(laid, shown, Memory::new(Bugs::Original));
    assert!(open.window.message.shown.state(SPLIT).disabled);
    open.press(spot(&open, SPLIT), (false, false), &texts);
    open.release();
    assert!(open.sounds().is_empty());
    open.press(spot(&open, OK), (false, false), &texts);
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
    assert!(open.sounds().is_empty());
    open.release();
    assert!(open.sounds().is_empty());
}

/// At a meeting each specialist's own stacks are offered its own Upgrade (E24 M6, design-m6 §6.71;
/// 0x5AF427 passes the hero of the stack's side); nothing of an ally's hero, and nothing for a
/// trade's visited hero's player, whose turn it is not (GAM-TEM-005).
#[test]
fn each_specialist_met_raises_its_own_stacks_alone() {
    let map = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2, type = 148, map_army = [[2, 3], [8, 2]] },
    { at = [11, 10], class = 5, type = 147, map_army = [[2, 3], [8, 2]] },
    { at = [30, 30], owner = 1, class = 9 },
]
view = [0, 0, 0]
"#;
    let (view, manifest) = met(map, (10, 10), [1, 0]);
    let texts = catalogue();
    let shown = meeting_of(&view, &manifest).unwrap();
    with_kit(&manifest, |kit| {
        let layout = AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml"));
        let layout = layout.unwrap().meeting;
        let offered = |shown: &Meeting, view: &GameObservation, side, slot| {
            let laid = meeting::layout(&layout, shown, (0, true, Bugs::Fixed), &texts);
            let mut open = Open::new(laid, shown.clone(), Memory::new(Bugs::Fixed));
            let modal = Opening::View {
                side,
                slot,
                dismiss: true,
            };
            let child = meeting::child(&mut open, kit, view, modal);
            let Some(Child::Creature(c)) = child else {
                panic!("{child:?}");
            };
            c.modal.open.message.dialog.item(stats::UPGRADE).is_some()
        };
        let each = |shown: &Meeting, view: &GameObservation| {
            [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(side, slot)| offered(shown, view, side, slot))
        };
        assert_eq!(each(&shown, &view), [true, false, false, true]);
        let mut allied = view.clone();
        let dracon = shown.heroes[1].hero;
        let on = (allied.adventure.heroes.iter_mut()).find(|h| h.id == dracon);
        on.unwrap().owner = 1;
        assert_eq!(each(&shown, &allied), [true, false, false, false]);
        let mut visited = shown.clone();
        visited.ally = Some(0);
        assert_eq!(each(&visited, &view), [false; 4]);
    });
}
