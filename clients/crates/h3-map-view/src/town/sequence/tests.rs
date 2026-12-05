use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;

use crate::layout::AdventureLayout;
use crate::town::dwelling::{Creature, TownCreatures};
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

/// A town without creatures.
static NO_CREATURES: TownCreatures = TownCreatures {
    creatures: Vec::new(),
    hordes: Vec::new(),
};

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
            creatures: &NO_CREATURES,
        },
        growths: &[],
        pond: [0, -1],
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
    // A right press on Exit (T2c3's: the switches' and the bars' are T2c3's too).
    assert!(refused(&[13], Input::RightPress([760, 555])).is_some());
    // Over the view where no building stands, on the fort's icon without a Fort: no box.
    assert!(refused(&[13], Input::RightPress([300, 300])).is_none());
    assert!(refused(&[13], Input::RightPress([141, 432])).is_none());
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
            shows: Shows::Message {
                text: "Your wood".to_string(),
                picture: None,
                at: [-1, -1],
            },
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
    let text = |popup: Option<Popup>| message(&popup.unwrap()).0;
    let (popup, screen) = held([768, 422], [768, 422]);
    let popup = popup.unwrap();
    assert!(popup.held);
    assert_eq!(message(&popup), ("Scroll up".to_string(), None, [-1, -1]));
    assert_eq!(screen.popup, None);
    assert_eq!(at(&screen, 400), ["top message", "cursor 0 0 768 422"]);
    assert_eq!(at(&screen, 700)[..2], ["top town", "cursor 1 0 768 422"]);
    assert_eq!(text(held([768, 534], [768, 534]).0), "Scroll down");
    // An area's text is its resource's; the date's its own.
    assert_eq!(text(held([520, 587], [520, 587]).0), "Your gold");
    assert_eq!(text(held([700, 587], [700, 587]).0), "The date");
    // A cell and its text: the cell's growth box at its right edge and top, its creature.
    let cell = held([38, 475], [38, 475]).0.unwrap();
    assert_eq!(
        message(&cell),
        (
            "Weekly Pikeman growth is 14".to_string(),
            Some(Picture::Creature(0)),
            [54, 459]
        )
    );
    assert_eq!(held([38, 501], [38, 501]).0, Some(cell));
    // A hidden cell, the eighth: nothing.
    assert_eq!(held([93, 475], [93, 475]).0, None);
    assert_eq!(held([203, 523], [203, 523]).0, None);
}

/// A message box's text, picture and asked corner.
fn message(popup: &Popup) -> (String, Option<Picture>, [i32; 2]) {
    match &popup.shows {
        Shows::Message { text, picture, at } => (text.clone(), *picture, *at),
        other => panic!("not a message box: {other:?}"),
    }
}

fn described_texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.neutral-name_village-hall": "Village Hall", "#,
        r#""map.town.neutral-name_town-hall": "Town Hall", "#,
        r#""map.town.neutral-name_city-hall": "City Hall", "#,
        r#""map.town.neutral-name_capitol": "Capitol", "map.town.neutral-name_fort": "Fort", "#,
        r#""map.town.neutral-name_citadel": "Citadel", "map.town.neutral-name_castle": "Castle", "#,
        r#""map.town.neutral-text": "Text.", "map.town.title": "{{name}}: ", "#,
        r#""map.town.building_castle": "Castle", "map.town.recruit": "Recruit {{creature}}", "#,
        r#""creature.15_other": "Centaur Captains" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn the_hall_and_the_forts_icons_describe_their_building() {
    let (p, b, t) = (panel(), bar(), described_texts());
    let held = |standing: &[u8], point: [i32; 2]| {
        let mut screen = opened(standing, true, (&p, &b, &t));
        screen
            .play(&[timed(400, Input::RightPress(point))], 400)
            .unwrap();
        screen.popup.map(|p| (p.held, message(&p)))
    };
    let described = |text: &str, building| {
        Some((
            true,
            (
                text.to_string(),
                Some(Picture::Building(building)),
                [-1, -1],
            ),
        ))
    };
    // The hall's: the first of the Village, Town and City Hall standing, else the Capitol.
    assert_eq!(held(&[10], [99, 432]), described("Village Hall: Text.", 10));
    assert_eq!(held(&[11], [99, 432]), described("Town Hall: Text.", 11));
    assert_eq!(held(&[12], [99, 432]), described("City Hall: Text.", 12));
    assert_eq!(held(&[9], [99, 432]), described("Capitol: Text.", 13));
    // The fort's: the first of the Fort, the Citadel and the Castle standing.
    assert_eq!(held(&[7, 13], [141, 432]), described("Fort: Text.", 7));
    assert_eq!(held(&[8, 13], [141, 432]), described("Citadel: Text.", 8));
    assert_eq!(held(&[9, 13], [141, 432]), described("Castle: Text.", 9));
}

#[test]
fn a_building_of_the_view_held_right_no_building_hovered_from_the_press() {
    let (p, b, t) = (panel(), bar(), described_texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    let inputs = [
        pointer(400, [11, 21]),
        timed(550, Input::RightPress([11, 21])),
        timed(1000, Input::RightRelease([11, 21])),
    ];
    screen.play(&inputs, 550).unwrap();
    // The Castle (9) hovered from 400, none from the press (`rampart-right`'s Fountain).
    assert_eq!(screen.hovered, None);
    assert_eq!(
        at(&screen, 550),
        ["hovered -1", "top message", "cursor 0 0 10 21"]
    );
    assert_eq!(
        message(screen.popup.as_ref().unwrap()),
        (
            "Castle: Text.".to_string(),
            Some(Picture::Building(9)),
            [-1, -1]
        )
    );
    // The release: the town again, its cursor; no hover (the building stays unhovered), the late
    // steps (600 moved on by its lateness, then by 150).
    screen.play(&inputs, 1000).unwrap();
    assert_eq!(screen.hovered, None);
    assert_eq!(
        at(&screen, 1000),
        [
            "top town",
            "cursor 1 0 10 21",
            "due 1000",
            "counters 1 0",
            "due 1150",
            "counters 2 0"
        ]
    );
}

#[test]
fn a_list_slots_quick_view_held() {
    let (p, b, t) = (panel(), bar(), described_texts());
    let mut screen = listed(&[], (&p, &b, &t));
    let inputs = [
        timed(2000, Input::RightPress([768, 446])),
        timed(2300, Input::RightRelease([768, 446])),
    ];
    screen.play(&inputs, 2000).unwrap();
    // The town at the list's top (2) + the slot (0); the cursor's type left as it is.
    assert_eq!(
        screen.popup,
        Some(Popup {
            held: true,
            shows: Shows::Quick(2),
            ok: false
        })
    );
    assert!(!screen.popup.as_ref().unwrap().message());
    assert_eq!(at(&screen, 2000), ["top other"]);
    assert!(screen.changes().contains(&2000));
    screen.play(&inputs, 2300).unwrap();
    assert_eq!(screen.popup, None);
    assert_eq!(at(&screen, 2300)[0], "top town");
    assert!(!at(&screen, 2300).iter().any(|l| l.starts_with("cursor")));
}

/// A view of a dwelling (30) and a horde (18), each a piece whose zone is every pixel of 4 × 2,
/// at (10, 20) and (30, 20).
fn dwellings_view() -> View {
    let pieces = [(30, 10), (18, 30)].map(|(building, x)| PieceArt {
        building,
        def: format!("d{building}"),
        x,
        y: 20,
        outline: "TOCsDw".to_string(),
    });
    let table = Table {
        factions: vec![Faction {
            index: 1,
            background: "Back.pcx".to_string(),
            display: Vec::new(),
            companions: Vec::new(),
            pieces: pieces.to_vec(),
        }],
    };
    let town = Buildings {
        standing: &[18, 30],
        every_built: &[],
    };
    View::load(&table, 1, town, &|_| Some(1)).unwrap()
}

#[test]
fn a_dwellings_popup_and_its_hover_naming_its_creature() {
    let (p, b, t) = (panel(), bar(), described_texts());
    let captain = Creature {
        number: 15,
        def: "CECENT.def".to_string(),
        town: Some(1),
        cost: [0, 0, 0, 0, 0, 0, 90],
    };
    let mut creatures = vec![None; 14];
    creatures[0] = Some(captain);
    // The horde's level the rules lack.
    let creatures = TownCreatures {
        creatures,
        hordes: vec![(18, 3)],
    };
    let mut opening = opened(&[18, 30], true, (&p, &b, &t)).opening;
    let view = dwellings_view();
    opening.map = ClickMap::build(&view, &zone).unwrap();
    opening.view = view;
    opening.facts.faction = 1;
    opening.facts.creatures = &creatures;
    let mut screen = Screen::open(opening);
    let inputs = [
        timed(1200, Input::RightPress([11, 21])),
        timed(1600, Input::RightRelease([11, 21])),
        timed(1700, Input::RightPress([31, 21])),
    ];
    screen.play(&inputs, 1200).unwrap();
    // The press's move hovered the dwelling (its creature named), the press unhovered it.
    assert_eq!(screen.status, "Recruit Centaur Captains");
    assert_eq!(screen.hovered, None);
    assert_eq!(
        screen.popup,
        Some(Popup {
            held: true,
            shows: Shows::Dwelling(0),
            ok: false
        })
    );
    assert_eq!(at(&screen, 1200), ["hovered 30", "hovered -1", "top other"]);
    screen.play(&inputs, 1600).unwrap();
    assert_eq!(screen.popup, None);
    // A horde of a creature the town lacks: no popup, and its hover's name empty.
    screen.play(&inputs, 1700).unwrap();
    assert_eq!(screen.popup, None);
    assert_eq!(screen.status, "Recruit ");
    // A horde the town has not (no hire level): nothing either.
    let none = TownCreatures::default();
    let mut opening = screen.opening;
    opening.facts.creatures = &none;
    let mut screen = Screen::open(opening);
    screen
        .play(&[timed(400, Input::RightPress([31, 21]))], 400)
        .unwrap();
    assert_eq!(screen.popup, None);
}
