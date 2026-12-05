use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;

use crate::layout::AdventureLayout;
use crate::town::growth::Growth;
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
        place: None,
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
        growths: &[],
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
            "list 0 -1",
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
    // The fort's icon without a Fort: no box, nothing to play; with one a box (T2c2b's).
    assert!(refused(&[13], Input::RightPress([141, 432])).is_none());
    assert!(refused(&[7, 13], Input::RightPress([141, 432])).is_some());
    assert!(refused(&[13], Input::RightRelease([141, 432])).is_none());
    // A left press on the hall's icon (T2c2b's), on the up arrow at the list's top (disabled).
    assert!(refused(&[13], Input::Press([99, 432])).is_some());
    assert!(refused(&[13], Input::Press([768, 422])).is_some());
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

/// The panel's texts the boxes show.
fn box_texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.resource-help_wood": "Your wood", "map.town.resource-help_date": "The date", "#,
        r#""map.town.resource-help_gold": "Your gold", "#,
        r#""map.town.resource-hint_wood": "Wood", "#,
        r#""map.town.list-help_up": "Scroll up", "map.town.list-help_down": "Scroll down", "#,
        r#""map.town.growth-help": "Weekly {{creature}} growth is {{count}}", "#,
        r#""creature.0": "Pikeman", "creature.1": "Halberdier" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// A growth of `creature` with `total` and nothing more.
fn grown(creature: u32, total: i32) -> Option<Growth> {
    Some(Growth {
        creature,
        level: 0,
        total,
        base: total,
        castle: None,
        statue: 0,
        legion: 0,
        horde: None,
        external: 0,
        grail: false,
    })
}

/// The screen of five towns, the list's top 2 and the shown town's place 4 (`list-five`), its
/// cells' growths `growths`.
fn listed<'a>(
    growths: &'a [Option<Growth>],
    (panel, bar, texts): (&'a Dialog, &'a Dialog, &'a Catalogue),
) -> Screen<'a> {
    let mut opening = opened(&[9], true, (panel, bar, texts)).opening;
    opening.towns = 5;
    opening.place = Some(4);
    opening.facts.top = 2;
    opening.growths = growths;
    Screen::open(opening)
}

fn timed(at: u32, input: Input) -> Timed {
    Timed { at, input }
}

#[test]
fn the_arrows_scroll_at_their_release_and_hold_the_steps_meanwhile() {
    let (p, b, t) = (panel(), bar(), box_texts());
    let mut screen = listed(&[], (&p, &b, &t));
    assert_eq!(at(&screen, 0)[4], "list 2 4");
    let inputs = [
        // Up pressed at 1 100 and released over it at 1 300 (`list-five-left`'s): the step due
        // at 1 200 waits for the release.
        timed(1100, Input::Press([768, 422])),
        timed(1300, Input::Release([768, 422])),
        // Down pressed, let go off it: no scroll.
        timed(1400, Input::Press([768, 534])),
        timed(1450, Input::Release([700, 534])),
        // Down pressed and released over it: top 2 again.
        timed(1900, Input::Press([768, 534])),
        timed(2100, Input::Release([768, 534])),
    ];
    screen.play(&inputs, 1100).unwrap();
    assert_eq!(screen.pressed, Some(id::UP));
    assert!(screen.changes().contains(&1100));
    screen.play(&inputs, 1299).unwrap();
    assert!(!at(&screen, 1200).iter().any(|l| l.starts_with("due")));
    screen.play(&inputs, 1300).unwrap();
    assert_eq!(screen.pressed, None);
    assert_eq!(screen.top, 1);
    assert_eq!(at(&screen, 1300)[0], "list 1 4");
    // The late step at the release: 1 200 moved on by 150 (its lateness less).
    assert!(at(&screen, 1300).contains(&"due 1350".to_string()));
    screen.play(&inputs, 1450).unwrap();
    assert_eq!(screen.top, 1);
    screen.play(&inputs, 2100).unwrap();
    assert_eq!(screen.top, 2);
    assert_eq!(at(&screen, 2100)[0], "list 2 4");
    // Down at the list's end is disabled: its press is not modelled.
    let err = screen
        .play(&[timed(2200, Input::Press([768, 534]))], 2200)
        .unwrap_err();
    assert_eq!(err.what, "a left press there");
}

#[test]
fn an_amounts_ok_box_closed_by_enter() {
    let (p, b, t) = (panel(), bar(), box_texts());
    let mut screen = listed(&[], (&p, &b, &t));
    let inputs = [
        timed(400, Input::Press([65, 587])),
        timed(450, Input::Release([65, 587])),
        timed(800, Input::KeyDown(Key::Return)),
        timed(850, Input::KeyUp(Key::Return)),
    ];
    screen.play(&inputs, 400).unwrap();
    assert_eq!(
        screen.popup,
        Some(Popup {
            held: false,
            text: "Your wood".to_string(),
            creature: None,
            at: [-1, -1],
            ok: false,
        })
    );
    // The box's default cursor at the press, the town's steps held.
    assert_eq!(at(&screen, 400), ["top message", "cursor 0 0 64 587"]);
    screen.play(&inputs, 849).unwrap();
    assert!(screen.popup.as_ref().unwrap().ok);
    assert!(!at(&screen, 450).iter().any(|l| l.starts_with("due")));
    // Enter's release closes it: the town's cursor back, the hover run again, the late step.
    screen.play(&inputs, 850).unwrap();
    assert_eq!(screen.popup, None);
    assert_eq!(screen.status, "Wood");
    assert_eq!(
        at(&screen, 850),
        [
            "top town",
            "cursor 1 0 64 587",
            "due 850",
            "counters 0 0",
            "due 1000",
            "counters 1 0"
        ]
    );
    // Escape over an OK box is not modelled.
    let mut screen = listed(&[], (&p, &b, &t));
    let escape = [
        timed(400, Input::Press([65, 587])),
        timed(500, Input::KeyDown(Key::Escape)),
    ];
    assert!(screen.play(&escape, 500).is_err());
}

#[test]
fn a_held_box_over_an_arrow_an_amount_the_date_and_a_cell() {
    let (p, b, t) = (panel(), bar(), box_texts());
    let growths = [
        grown(0, 14),
        None,
        None,
        None,
        None,
        None,
        None,
        grown(1, 0),
    ];
    let held = |point, release| {
        let mut screen = listed(&growths, (&p, &b, &t));
        let inputs = [
            timed(400, Input::RightPress(point)),
            timed(700, Input::RightRelease(release)),
        ];
        screen.play(&inputs, 400).unwrap();
        let popup = screen.popup.clone();
        screen.play(&inputs, 700).unwrap();
        (popup, screen)
    };
    let (popup, screen) = held([768, 422], [768, 422]);
    let popup = popup.unwrap();
    assert!(popup.held);
    assert_eq!(popup.text, "Scroll up");
    assert_eq!(popup.at, [-1, -1]);
    assert_eq!(screen.popup, None);
    assert_eq!(at(&screen, 400), ["top message", "cursor 0 0 768 422"]);
    assert_eq!(at(&screen, 700)[..2], ["top town", "cursor 1 0 768 422"]);
    assert_eq!(held([768, 534], [768, 534]).0.unwrap().text, "Scroll down");
    // An area's text is its resource's; the date's its own.
    assert_eq!(held([520, 587], [520, 587]).0.unwrap().text, "Your gold");
    assert_eq!(held([700, 587], [700, 587]).0.unwrap().text, "The date");
    // A cell and its text: the cell's growth box at its right edge and top, its creature.
    let cell = held([38, 475], [38, 475]).0.unwrap();
    assert_eq!(cell.text, "Weekly Pikeman growth is 14");
    assert_eq!((cell.creature, cell.at), (Some(0), [54, 459]));
    assert_eq!(held([38, 501], [38, 501]).0, Some(cell));
    // A hidden cell, the eighth: nothing.
    assert_eq!(held([93, 475], [93, 475]).0, None);
    assert_eq!(held([203, 523], [203, 523]).0, None);
}
