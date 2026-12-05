use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;

use crate::layout::AdventureLayout;
use crate::town::hover::{Side, Zone};
use crate::town::panel::TownLayout;
use crate::town::{Faction, PieceArt, Table};

fn panel() -> Dialog {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .panel
}

fn bar() -> Dialog {
    let text = include_str!("../../../../../map/layouts/adventure.toml");
    AdventureLayout::parse(text).unwrap().resource_bar
}

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.building_castle": "Castle", "map.town.exit": "Exit town", "#,
        r#""map.town.daily-income": "Daily Income" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// A view of the Castle (9: four frames, its zone every pixel of 4 × 2 at (10, 20)) and the
/// Capitol (13: one frame, no outline).
fn view(standing: &[u8]) -> View {
    let pieces = [(9, "TOCsCas3"), (13, "")].map(|(building, outline)| PieceArt {
        building,
        def: format!("d{building}"),
        x: 10,
        y: 20,
        outline: outline.to_string(),
    });
    let table = Table {
        factions: vec![Faction {
            index: 0,
            background: "Back.pcx".to_string(),
            display: Vec::new(),
            companions: Vec::new(),
            pieces: pieces.to_vec(),
        }],
    };
    let town = Buildings {
        standing,
        every_built: &[],
    };
    View::load(&table, 0, town, &|def| {
        Some(if def == "d9" { 4 } else { 1 })
    })
    .unwrap()
}

fn zone(_: &str) -> Option<Zone<'static>> {
    Some(Zone {
        width: 4,
        height: 2,
        pixels: &[1; 8],
    })
}

/// The screen opened with Town Outlines `outlines` and a town of `standing`.
fn opened<'a>(
    standing: &'a [u8],
    outlines: bool,
    (panel, bar, texts): (&'a Dialog, &'a Dialog, &'a Catalogue),
) -> Screen<'a> {
    let view = view(standing);
    let map = ClickMap::build(&view, &zone).unwrap();
    Screen::open(Opening {
        view,
        town: Buildings {
            standing,
            every_built: &[],
        },
        map,
        outlines,
        pointer: [233, 470],
        poll_ms: 33,
        bugs: Bugs::Original,
        panel,
        bar,
        towns: 1,
        facts: Facts {
            faction: 0,
            standing,
            cells: &[],
            towns: &[],
            top: 0,
            garrison: Side {
                hero: None,
                army: None,
            },
            visitor: Side {
                hero: None,
                army: None,
            },
        },
        texts,
    })
}

fn at(screen: &Screen<'_>, t: u32) -> Vec<String> {
    screen
        .lines()
        .iter()
        .filter(|(at, ..)| *at == t)
        .map(|(_, kind, value)| format!("{kind} {value}"))
        .collect()
}

fn outlines(screen: &Screen<'_>) -> Vec<String> {
    screen
        .drawn
        .iter()
        .filter_map(|d| match d {
            Draw::Picture { picture, .. } if picture != "Back.pcx" => Some(picture.clone()),
            _ => None,
        })
        .collect()
}

fn pointer(at: u32, point: [i32; 2]) -> Timed {
    Timed {
        at,
        input: Input::Pointer(point),
    }
}

#[test]
fn the_opening_its_fades_and_frame_steps() {
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    // At the click: the deadline, the pieces, nothing hovered, the busy cursor at the mouse
    // (its x even: the original's drawing).
    assert_eq!(
        at(&screen, 0),
        [
            "due 150",
            "counters 0 0",
            "shown 1 1",
            "hovered -1",
            "cursor 1 1 232 470"
        ]
    );
    assert_eq!(screen.fade(), None);
    screen.play(&[], 149).unwrap();
    assert!(screen.drawn.is_empty());
    assert!(screen.changes().is_empty());
    // The load's draw at 150 (its pieces stepped), the fade in's steps.
    screen.play(&[], 150).unwrap();
    assert_eq!(at(&screen, 150), ["top town", "counters 1 0"]);
    assert_eq!(screen.fade(), Some(2));
    screen.play(&[], 200).unwrap();
    assert_eq!(screen.fade(), Some(1));
    // At 250 the busy cursor off and the first step (the deadline 150 passed by 100: 300).
    screen.play(&[], 250).unwrap();
    assert_eq!(screen.fade(), Some(0));
    assert_eq!(
        at(&screen, 250),
        ["cursor 1 0 232 470", "due 300", "counters 2 0"]
    );
    screen.play(&[], 450).unwrap();
    assert_eq!(at(&screen, 300), ["due 450", "counters 3 0"]);
    assert_eq!(at(&screen, 450), ["due 600", "counters 0 0"]);
    assert_eq!(screen.changes(), [150, 200, 250, 300, 450]);
    assert_eq!(screen.closed, None);
}

#[test]
fn the_hover_its_outline_and_the_cursor_at_the_poll() {
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    let inputs = [
        pointer(400, [11, 21]),
        pointer(470, [300, 300]),
        pointer(480, [301, 300]),
        pointer(500, [195, 443]),
        pointer(520, [196, 443]),
    ];
    screen.play(&inputs, 400).unwrap();
    assert_eq!(at(&screen, 400), ["hovered 9"]);
    assert_eq!(screen.status, "Castle");
    // No outline before the next step; then the hovered building's.
    assert!(outlines(&screen).is_empty());
    // The poll at 429 (13 × 33) draws the cursor there, its x even.
    screen.play(&inputs, 450).unwrap();
    assert_eq!(at(&screen, 429), ["cursor 1 0 10 21"]);
    assert_eq!(outlines(&screen), ["TOCsCas3.pcx"]);
    // Off the building: nothing hovered, the text emptied; a second point there changes
    // nothing; the income's text.
    screen.play(&inputs, 600).unwrap();
    assert_eq!(at(&screen, 470), ["hovered -1"]);
    assert_eq!(screen.status, "Daily Income");
    assert!(screen.changes().contains(&470));
    assert!(!screen.changes().contains(&480));
    assert!(!screen.changes().contains(&520));
    assert!(outlines(&screen).is_empty());
}

#[test]
fn the_cursor_at_an_odd_x_with_the_bugs_fixed() {
    let (p, b, t) = (panel(), bar(), texts());
    let mut opening = opened(&[9], true, (&p, &b, &t)).opening;
    opening.bugs = Bugs::Fixed;
    let screen = Screen::open(opening);
    assert_eq!(screen.cursor.at, [233, 470]);
}

#[test]
fn without_town_outlines_no_outline() {
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], false, (&p, &b, &t));
    screen.play(&[pointer(400, [10, 20])], 450).unwrap();
    assert_eq!(screen.hovered, Some(9));
    assert!(outlines(&screen).is_empty());
}

#[test]
fn exit_by_its_hotkey_and_by_its_click() {
    let (p, b, t) = (panel(), bar(), texts());
    // Enter pressed at 400, released at 450: the step due then is not run.
    let mut screen = opened(&[9], true, (&p, &b, &t));
    let keys = [
        Timed {
            at: 300,
            input: Input::KeyUp(Key::Escape),
        },
        Timed {
            at: 400,
            input: Input::KeyDown(Key::Return),
        },
        Timed {
            at: 450,
            input: Input::KeyUp(Key::Return),
        },
    ];
    screen.play(&keys, 1000).unwrap();
    assert_eq!(screen.closed, Some(450));
    assert!(screen.exit_pressed);
    assert_eq!(at(&screen, 400), ["item 30720 7 4"]);
    assert_eq!(at(&screen, 450), ["top map"]);
    // Exit clicked.
    let mut screen = opened(&[9], true, (&p, &b, &t));
    let click = Timed {
        at: 400,
        input: Input::Click([768, 559]),
    };
    screen.play(&[click], 1000).unwrap();
    assert_eq!(screen.closed, Some(400));
    // Played on past its end: nothing more.
    screen.play(&[click], 2000).unwrap();
    assert_eq!(screen.lines().last().unwrap().0, 400);
}

#[test]
fn what_the_model_does_not_play_yet() {
    let (p, b, t) = (panel(), bar(), texts());
    let refused = |standing: &[u8], input| {
        let mut screen = opened(standing, true, (&p, &b, &t));
        screen.play(&[Timed { at: 300, input }], 400).err()
    };
    // A town of the Capitol alone (no Fort, no Citadel, no Castle).
    let err = refused(&[13], Input::Click([300, 300])).unwrap();
    assert_eq!(
        err.to_string(),
        "at 300 ms: a left click there is not modelled yet"
    );
    assert!(refused(&[13], Input::Press([1, 1])).is_some());
    assert!(refused(&[13], Input::Release([1, 1])).is_some());
    assert!(refused(&[13], Input::KeyDown(Key::Up)).is_some());
    assert!(refused(&[13], Input::KeyUp(Key::Space)).is_some());
    assert!(refused(&[13], Input::RightPress([300, 300])).is_some());
    // The fort's icon without a Fort: no box, nothing to play; with one a box (T2c2's).
    assert!(refused(&[13], Input::RightPress([141, 432])).is_none());
    assert!(refused(&[7, 13], Input::RightPress([141, 432])).is_some());
    assert!(refused(&[13], Input::RightRelease([141, 432])).is_none());
}

#[test]
fn a_timelines_numbers_and_screens() {
    let timeline = "0 top map 63a5e4\n0 due 150\n0 hovered -1\nx\nbad line\n\
                    150 top town 64372c\n150 screen 0 0 800 600 abc\n150 item 151 6 -1\n\
                    160 screen 1 2\n400 item 30720 7 4\n";
    assert_eq!(
        recorded(timeline),
        [
            (0, "top".to_string(), "map".to_string()),
            (0, "due".to_string(), "150".to_string()),
            (0, "hovered".to_string(), "-1".to_string()),
            (150, "top".to_string(), "town".to_string()),
            (400, "item 30720".to_string(), "7 4".to_string()),
        ]
    );
    assert_eq!(screens(timeline), [(150, "abc".to_string())]);
}

#[test]
fn the_differences_from_a_recorded_timeline() {
    let line = |at, kind: &str, value: &str| (at, kind.to_string(), value.to_string());
    let recorded = [
        line(0, "due", "150"),
        line(0, "cursor", "1 1 700 300"),
        line(33, "cursor", "1 1 232 470"),
        line(250, "due", "300"),
        line(429, "cursor", "1 0 10 20"),
    ];
    // The cursor before the load is the map's: not compared.
    let ours = [
        line(0, "due", "150"),
        line(0, "cursor", "1 1 232 470"),
        line(250, "due", "300"),
        line(429, "cursor", "1 0 10 20"),
    ];
    assert!(differences(&recorded, &ours, 1000).is_empty());
    // Past `until` nothing is compared.
    let late = [
        line(0, "due", "150"),
        line(0, "cursor", "1 1 232 470"),
        line(250, "due", "300"),
    ];
    assert!(differences(&recorded, &late, 400).is_empty());
    assert_eq!(
        differences(&recorded, &late, 1000),
        ["429 cursor: ours 1 1 232 470, recorded 1 0 10 20"]
    );
    assert_eq!(
        differences(&recorded, &[], 100),
        [
            "0 due: ours none, recorded 150",
            "150 due: ours none, recorded 150",
            "150 cursor: ours none, recorded 1 1 232 470",
        ]
    );
}
