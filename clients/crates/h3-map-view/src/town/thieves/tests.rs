use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_protocol::wire::game::{HeroLook, OwnLook, TypeLook};
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Area, Button, Text};

use crate::town::panel::TownLayout;

fn town() -> TownLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml")).unwrap()
}

/// A catalogue whose messages name their key's form.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.thieves-column_first": "1st", "map.town.thieves-column_eighth": "8th", "#,
        r#""map.town.thieves-row_towns": "Towns", "map.town.thieves-row_income": "Income", "#,
        r#""map.town.thieves-part_hero": "Best Hero", "map.town.thieves-skills": "A D P K", "#,
        r#""map.town.thieves-tactic_human": "Human", "map.town.thieves-tactic_builder": "B", "#,
        r#""map.town.thieves-tactic_warrior": "W", "map.town.thieves-tactic_explorer": "E", "#,
        r#""map.town.thieves-exit": "Exit", "primary-skill.1": "Defense", "#,
        r#""map.hero.box.primary_power": "Power is", "hero.16": "Ryland", "#,
        r#""creature.13_one": "Archangel", "creature.13_other": "Archangels" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn hero(portrait: &str, name: &str, skills: Option<[u8; 4]>) -> Option<Hero> {
    Some(Hero {
        portrait: portrait.to_string(),
        name: name.to_string(),
        skills,
    })
}

/// `den-four`'s guild (T6b2's still): Red, Blue, Green, Orange, Tan absent between them.
fn den_four(level: u8) -> Facts {
    let column = |colour, portrait, skills, kind, creature| Column {
        colour,
        hero: hero(portrait, "Name", Some(skills)),
        kind,
        creature: Some(creature),
    };
    Facts {
        viewer: 0,
        level,
        columns: vec![
            column(0, "hps000kn.pcx", [3, 2, 1, 1], Some(PlayerKind::Human), 13),
            column(
                1,
                "hps016rn.pcx",
                [1, 1, 2, 2],
                Some(PlayerKind::Warrior),
                26,
            ),
            column(
                3,
                "hps032al.pcx",
                [2, 0, 2, 3],
                Some(PlayerKind::Builder),
                34,
            ),
            column(
                4,
                "hps048hr.pcx",
                [2, 2, 1, 120],
                Some(PlayerKind::Warrior),
                56,
            ),
        ],
        // Each column's place: the towns', heroes' and gold's rows.
        rows: vec![vec![1, 1, 0, 1], vec![1, 1, 0, 1], vec![0, 3, 1, 2]],
    }
}

fn open(facts: &Facts) -> Thieves {
    Thieves::open(&town().thieves, (facts, 2), &texts())
}

/// The flags' items in their order: (x, y, frame).
fn flag_items(window: &Thieves) -> Vec<(i32, i32, u32)> {
    (window.dialog.items.iter())
        .filter_map(|item| match item {
            Item::Def(d) if (id::FLAG..id::OWN_END).contains(&d.id) => {
                Some((d.at[0], d.at[1], d.frame))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_flags_follow_the_originals_sort() {
    let four = [0, 1, 3, 4];
    // den-four's towns: Green first alone, then Blue, Red and Orange in the sort's order (Tan's
    // slot valued lowest is exchanged past them), not in colour order.
    let flag = |place, at, run, colour| Flag {
        place,
        at,
        run,
        colour,
    };
    assert_eq!(
        flags(&four, &[1, 1, 0, 1]),
        vec![
            flag(0, 0, 1, 3),
            flag(1, 0, 3, 1),
            flag(1, 1, 3, 0),
            flag(1, 2, 3, 4)
        ]
    );
    // Every place its own run; all equal one run in the sort's order.
    assert_eq!(
        flags(&four, &[0, 3, 1, 2]),
        vec![
            flag(0, 0, 1, 0),
            flag(1, 0, 1, 3),
            flag(2, 0, 1, 4),
            flag(3, 0, 1, 1)
        ]
    );
    let colours: Vec<u8> = flags(&four, &[0, 0, 0, 0])
        .iter()
        .map(|f| f.colour)
        .collect();
    assert_eq!(colours, vec![0, 1, 3, 4]);
    // A place a column lacks is out of the game.
    assert_eq!(flags(&four, &[0]), vec![flag(0, 0, 1, 0)]);
}

#[test]
fn the_window_of_den_four() {
    let facts = den_four(5);
    let window = open(&facts);
    let shown = &window.shown;
    assert_eq!(shown.players.get(&id::BACKGROUND), Some(&0));
    // Four columns: three strips, four pictures and headers; the rest hidden.
    for k in 0..7 {
        assert_eq!(shown.frames.get(&(id::STRIP + k)), Some(&u32::from(k)));
        assert_eq!(shown.state(id::STRIP + k).hidden, k >= 3, "strip {k}");
    }
    for k in 0..8 {
        assert_eq!(shown.state(id::HEADER + k).hidden, k >= 4, "header {k}");
        assert_eq!(shown.state(id::PICTURE + k).hidden, k >= 4, "picture {k}");
    }
    assert_eq!(shown.texts.get(&id::HEADER).unwrap(), "1st");
    assert_eq!(shown.texts.get(&(id::HEADER + 7)).unwrap(), "8th");
    assert_eq!(shown.texts.get(&id::ROW).unwrap(), "Towns");
    assert_eq!(shown.texts.get(&(id::ROW + 8)).unwrap(), "Income");
    assert_eq!(shown.texts.get(&id::PART).unwrap(), "Best Hero");
    assert_eq!(
        shown.pictures.get(&(id::PICTURE + 2)).unwrap(),
        "PRGreen.pcx"
    );
    assert_eq!(shown.pictures.get(&(id::HERO + 1)).unwrap(), "hps016rn.pcx");
    // Each column's skills, the most 99; its tactic; its creature.
    assert_eq!(shown.texts.get(&1).unwrap(), "3");
    assert_eq!(shown.texts.get(&(30 + 3)).unwrap(), "99");
    assert_eq!(shown.texts.get(&id::NAMES).unwrap(), "A D P K");
    assert_eq!(shown.texts.get(&id::TACTIC).unwrap(), "Human");
    assert_eq!(shown.texts.get(&(id::TACTIC + 1)).unwrap(), "W");
    assert_eq!(shown.texts.get(&(id::TACTIC + 2)).unwrap(), "B");
    assert_eq!(shown.frames.get(&id::CREATURE), Some(&15));
    // The flags: the towns' first (Green alone at the first place, then a run of three).
    let first: Vec<_> = flag_items(&window).into_iter().take(4).collect();
    assert_eq!(
        first,
        vec![(277, 41, 3), (331, 41, 1), (343, 41, 0), (355, 41, 4)]
    );
    assert_eq!(flag_items(&window).len(), 12);
    // The items' order: the window's own, the flags, then per column the fill's.
    let ids: Vec<u16> = window.dialog.items.iter().map(Item::id).collect();
    let exit = ids.iter().position(|&i| i == id::EXIT).unwrap();
    assert_eq!(
        ids[exit + 13..exit + 21],
        [750, 3100, 1, 10, 20, 30, 3110, 850]
    );
    assert_eq!(ids.last(), Some(&853));
    assert_eq!(window.status(), "");
}

#[test]
fn a_level_shows_its_parts() {
    let parts = |level| {
        let window = open(&den_four(level));
        let ids: Vec<u16> = window.dialog.items.iter().map(Item::id).collect();
        [
            ids.contains(&id::HERO),
            ids.contains(&id::NAMES),
            ids.contains(&1),
            ids.contains(&id::TACTIC),
            ids.contains(&id::CREATURE),
        ]
    };
    assert_eq!(parts(0), [false; 5]);
    assert_eq!(parts(1), [true, false, false, false, false]);
    assert_eq!(parts(2), [true, true, true, false, false]);
    assert_eq!(parts(3), [true, true, true, true, false]);
    assert_eq!(parts(4), [true; 5]);
    // Without a hero or its skills, without a creature: nothing of theirs.
    let mut facts = den_four(5);
    facts.columns[0].hero = None;
    facts.columns[1].hero = hero("hps016rn.pcx", "Ryland", None);
    facts.columns[2].creature = None;
    let window = open(&facts);
    let ids: Vec<u16> = window.dialog.items.iter().map(Item::id).collect();
    assert!(!ids.contains(&id::HERO) && !ids.contains(&1) && !ids.contains(&id::NAMES));
    // The tactic line stands without a best hero (0x5DE1C1).
    assert!(ids.contains(&id::TACTIC));
    assert!(ids.contains(&(id::HERO + 1)) && !ids.contains(&(id::NAMES + 1)));
    assert!(!ids.contains(&(id::CREATURE + 2)) && ids.contains(&(id::TACTIC + 2)));
    // A colour past the pictures' list keeps the layout's.
    facts.columns[3].colour = 9;
    let window = open(&facts);
    assert_eq!(window.shown.pictures.get(&(id::PICTURE + 3)), None);
}

#[test]
fn the_hover() {
    let facts = den_four(5);
    let layout = town();
    let bar = &layout.kingdom_bar;
    let mut window = open(&facts);
    let texts = texts();
    let mut at = |point: [i32; 2]| {
        let set = window.hover((bar, point), &facts, &texts);
        (set, window.status().to_string())
    };
    // Blue's Defense: its name; again nothing new.
    assert_eq!(at([330, 410]), (true, "Defense".to_string()));
    assert_eq!(at([331, 411]), (false, "Defense".to_string()));
    // A best hero its name, a best creature its plural, Exit its hover.
    assert_eq!(at([284, 376]), (true, "Name".to_string()));
    assert_eq!(at([284, 510]), (true, "Archangels".to_string()));
    assert_eq!(at([771, 576]), (true, "Exit".to_string()));
    // A flag the empty text; another flag (the same −1 item to the original) nothing new.
    assert_eq!(at([277, 50]), (true, String::new()));
    assert_eq!(at([340, 50]), (false, String::new()));
    // The bar's items, the background: the empty text.
    assert_eq!(at([400, 590]), (true, String::new()));
    assert_eq!(at([100, 200]), (true, String::new()));
    // Off the window nothing.
    assert_eq!(at([900, 700]), (false, String::new()));
}

#[test]
fn the_texts() {
    let facts = den_four(5);
    let texts = texts();
    assert_eq!(text(id::EXIT, &facts, &texts), "Exit");
    assert_eq!(text(11, &facts, &texts), "Defense");
    assert_eq!(text(id::HERO + 3, &facts, &texts), "Name");
    assert_eq!(text(id::HERO + 7, &facts, &texts), "");
    assert_eq!(text(id::CREATURE + 7, &facts, &texts), "");
    assert_eq!(text(id::BACKGROUND, &facts, &texts), "");
    assert_eq!(skill_text(2, &texts), "Power is");
    assert_eq!(Thieves::skill_of(37), Some((7, 3)));
    assert_eq!(Thieves::skill_of(9), None);
    assert!(is_none(id::FLAG) && !is_none(id::HERO) && !is_none(id::OWN_END));
}

#[test]
fn each_kinds_tactic_line() {
    // MCL-Q310 (T9, design §7.104): the kind the engine tells of a column's player names its line
    // from level 3, a human's and each of a computer's three; none below.
    let line = |kind, level| {
        let mut facts = den_four(level);
        facts.columns[1].kind = kind;
        open(&facts).shown.texts.get(&(id::TACTIC + 1)).cloned()
    };
    let kinds = [
        (PlayerKind::Warrior, "W"),
        (PlayerKind::Builder, "B"),
        (PlayerKind::Explorer, "E"),
        (PlayerKind::Human, "Human"),
    ];
    for (kind, text) in kinds {
        assert_eq!(
            [3, 4, 5].map(|level| line(Some(kind), level)),
            [(); 3].map(|()| Some(text.to_string()))
        );
        assert_eq!(
            [0, 1, 2].map(|level| line(Some(kind), level)),
            [None, None, None]
        );
    }
    assert_eq!(line(None, 3), Some(String::new()));
}

#[test]
fn a_right_press() {
    let facts = den_four(5);
    let layout = town();
    let bar = &layout.kingdom_bar;
    let window = open(&facts);
    let press = |point| window.press((bar, point), &facts);
    // A skill's value in any column; the own hero and creature; another's nothing.
    assert_eq!(press([300, 404]), Some(Shows::Skill(0)));
    assert_eq!(press([390, 430]), Some(Shows::Skill(3)));
    assert_eq!(press([284, 376]), Some(Shows::Hero(0)));
    assert_eq!(press([350, 376]), None);
    assert_eq!(press([284, 510]), Some(Shows::Creature(0)));
    assert_eq!(press([350, 510]), None);
    assert_eq!(press([100, 100]), None);
    assert_eq!(press([900, 700]), None);
}

#[test]
fn a_best_heros_look_by_its_id_else_its_type() {
    let portraits: Vec<String> = (0..20).map(|k| format!("hps{k:03}.pcx")).collect();
    let texts = texts();
    let mut looks = HeroLooks::default();
    // The type's own.
    assert_eq!(
        hero_look(&looks, (None, 16), &portraits, &texts),
        Some(("hps016.pcx".to_string(), "Ryland".to_string()))
    );
    // The map's look of the type.
    looks.types.push(TypeLook {
        hero_type: 16,
        look: HeroLook {
            name: Some("Bold".to_string()),
            portrait: Some(3),
        },
    });
    assert_eq!(
        hero_look(&looks, (None, 16), &portraits, &texts),
        Some(("hps003.pcx".to_string(), "Bold".to_string()))
    );
    // E09 T92b (MCL-Q309 (b)): the guild names a hero with a look of its own by its id; its own
    // portrait over the type's look, the type's look's name where its own gives none.
    looks.heroes.push(OwnLook {
        hero: 2,
        look: HeroLook {
            name: None,
            portrait: Some(11),
        },
    });
    assert_eq!(
        hero_look(&looks, (Some(2), 16), &portraits, &texts),
        Some(("hps011.pcx".to_string(), "Bold".to_string()))
    );
    looks.heroes[0].look.name = Some("Ser Bob".to_string());
    assert_eq!(
        hero_look(&looks, (Some(2), 16), &portraits, &texts),
        Some(("hps011.pcx".to_string(), "Ser Bob".to_string()))
    );
    // Another hero of the type: the type's look.
    assert_eq!(
        hero_look(&looks, (Some(5), 16), &portraits, &texts),
        Some(("hps003.pcx".to_string(), "Bold".to_string()))
    );
    // A portrait past the list: none.
    assert_eq!(hero_look(&looks, (None, 40), &portraits, &texts), None);
}

#[test]
fn a_column_item_moves_across() {
    let area = Item::Area(Area {
        id: 5,
        at: [1, 2],
        size: [3, 4],
        hint: None,
    });
    assert_eq!(shifted(&area, 66, 1).area(), Some(([67, 2], [3, 4])));
    assert_eq!(shifted(&area, 66, 1).id(), 6);
    let button: Button =
        toml::from_str("id = 9\ndef = \"a.def\"\nat = [0, 0]\nsize = [1, 1]").unwrap();
    assert_eq!(shifted(&Item::Button(button), 10, 2).id(), 11);
    let text: Text = toml::from_str(concat!(
        "id = 9\npicture = \"a.pcx\"\nat = [0, 0]\nsize = [1, 1]\nfont = \"f\"\n",
        "font_palette = \"p\"\ncolour = 1\nalign = 1"
    ))
    .unwrap();
    assert_eq!(
        shifted(&Item::Text(text), 10, 2).area(),
        Some(([10, 0], [1, 1]))
    );
}
