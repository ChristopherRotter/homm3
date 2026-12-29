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

pub(super) fn panel() -> Dialog {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml"))
        .unwrap()
        .panel
}

pub(super) fn bar() -> Dialog {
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
pub(super) fn view(standing: &[u8]) -> View {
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
            music: "CstleTown".to_string(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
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
    smiths: Vec::new(),
    transformer: None,
};

pub(super) fn zone(_: &str) -> Option<Zone<'static>> {
    Some(Zone {
        width: 4,
        height: 2,
        pixels: &[1; 8],
    })
}

/// The screen opened with Town Outlines `outlines` and a town of `standing`.
pub(super) fn opened<'a>(
    standing: &'a [u8],
    outlines: bool,
    (panel, bar, texts): (&'a Dialog, &'a Dialog, &'a Catalogue),
) -> Screen<'a> {
    let view = view(standing);
    let map = ClickMap::build(&view, &zone).unwrap();
    Screen::open(Opening {
        town: town(view, map, standing),
        after: Vec::new(),
        outlines,
        pointer: [233, 470],
        poll_ms: 33,
        bugs: Bugs::Original,
        panel,
        bar,
        towns: 1,
        music: false,
        texts,
        hall: None,
        windows: None,
    })
}

/// The town of `view` and `map` with the buildings `standing`, no army, no list.
pub(super) fn town<'a>(view: View, map: ClickMap, standing: &'a [u8]) -> Town<'a> {
    Town {
        view,
        buildings: Buildings {
            standing,
            every_built: &[],
        },
        map,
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
            ally: false,
            visitor_ally: false,
            portal: None,
        },
        growths: &[],
        pond: [0, -1],
        music: "CstleTown",
    }
}

pub(super) fn at(screen: &Screen<'_>, t: u32) -> Vec<String> {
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
            "split 0",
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
fn the_mouses_moves_during_the_load_keep_its_point_a_switch_s_hover_at_its_end() {
    // E24 M7 T8 (R1-4): the opening's load flushes its input (§7.9), so a move before the busy
    // cursor's end hovers nothing: the fade in's screens have an empty status bar and no outline
    // (§7.16); the cursor comes back at the mouse.
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    let inputs = [pointer(100, [11, 21]), pointer(300, [11, 21])];
    screen.play(&inputs, 200).unwrap();
    assert_eq!((screen.status.as_str(), screen.hovered), ("", None));
    assert!(outlines(&screen).is_empty());
    assert!(at(&screen, 100).is_empty());
    screen.play(&inputs, 299).unwrap();
    assert_eq!(
        at(&screen, 250),
        ["cursor 1 0 10 21", "due 300", "counters 2 0"]
    );
    assert_eq!(screen.status, "");
    // The next move hovers.
    screen.play(&inputs, 300).unwrap();
    assert_eq!(screen.status, "Castle");
    // A switch's moves: no refusal, no hover, its load none either (E24 M7 T6e4: the last hover's
    // text sent again); its cursor comes back at the mouse, whose move waited in the queue: the
    // hover there as it ends (E24 M7 T9: recorded, `list-arrow-switch`).
    let (t, names) = (
        bar_texts(),
        ["Ashford", "Briarwood", "Coldpeak"].map(String::from),
    );
    let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
    let inputs = [timed(400, Input::Click([768, 446])), pointer(500, [11, 21])];
    screen.play(&inputs, 549).unwrap();
    assert_eq!(
        (screen.status.as_str(), screen.hovered),
        ("View Ashford", None)
    );
    screen.play(&inputs, 550).unwrap();
    assert_eq!(
        (screen.status.as_str(), screen.hovered),
        ("View Ashford", None)
    );
    screen.play(&inputs, 650).unwrap();
    assert_eq!(at(&screen, 650)[0], "cursor 1 0 10 21");
    assert_eq!((screen.status.as_str(), screen.hovered), ("", None));
    screen.late(inputs[1].input).unwrap();
    assert_eq!(screen.hovered, Some(9));
    // Each taken in order: the last over the lower bar without a hero keeps the text before it.
    let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
    let moves = [inputs[0], inputs[1], pointer(600, [396, 515])];
    screen.play(&moves, 650).unwrap();
    for timed in &moves[1..] {
        screen.late(timed.input).unwrap();
        assert_eq!(screen.pointer, [396, 515], "the mouse where it is by now");
    }
    assert_eq!((screen.status.is_empty(), screen.hovered), (false, None));
    // No move in it, or one within the slot last hovered: the status bar emptied until the next.
    for moves in [vec![], vec![pointer(500, [769, 447])]] {
        let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
        screen.play(&inputs[..1], 499).unwrap();
        screen.play(&moves, 650).unwrap();
        for timed in moves {
            screen.late(timed.input).unwrap();
        }
        assert_eq!((screen.status.as_str(), screen.hovered), ("", None));
    }
    let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
    screen.play(&inputs[..1], 650).unwrap();
    screen.play(&[pointer(700, [12, 21])], 700).unwrap();
    assert_eq!(screen.hovered, Some(9));
}

#[test]
fn a_move_within_the_last_moves_item_hovers_nothing_again() {
    // E24 M7 T6e4 (`town_screen_proc` 0x5D48BD, the manager's +0x194; recorded, `gate-jump`): after
    // a switch's end emptied the status bar a move within the slot clicked names nothing, one onto
    // another item its text, then the slot again its own.
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["Ashford", "Briarwood", "Coldpeak"].map(String::from);
    let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
    let inputs = [
        timed(400, Input::Click([768, 446])),
        pointer(700, [769, 446]),
        pointer(710, [768, 478]),
        pointer(720, [768, 446]),
    ];
    screen.play(&inputs, 705).unwrap();
    assert_eq!(screen.status, "");
    screen.play(&inputs, 715).unwrap();
    assert_eq!(screen.status, "View Briarwood");
    screen.play(&inputs, 725).unwrap();
    assert_eq!(screen.status, "View Ashford");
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
    // The Castle's building without the windows' art (its window the host's, a notice in play).
    let err = refused(&[9], Input::Click([11, 21])).unwrap();
    assert_eq!(
        err.to_string(),
        "at 300 ms: a left click there is not modelled yet"
    );
    assert_eq!(err.window, Some(9));
    // A town of the Capitol alone (no Fort, no Citadel, no Castle): no building there, nothing
    // (E24 M7 T8b, K9).
    assert!(refused(&[13], Input::Click([300, 300])).is_none());
    assert!(refused(&[13], Input::Press([1, 1])).is_none());
    assert!(refused(&[13], Input::Release([1, 1])).is_none());
    // Up's key down does nothing (its release switches); Space without both heroes nothing.
    assert!(refused(&[13], Input::KeyDown(Key::Up)).is_none());
    assert!(refused(&[13], Input::KeyUp(Key::Space)).is_none());
    // A right press on Exit.
    assert!(refused(&[13], Input::RightPress([760, 555])).is_some());
    // Over the view where no building stands, on the fort's icon without a Fort: no box.
    assert!(refused(&[13], Input::RightPress([300, 300])).is_none());
    assert!(refused(&[13], Input::RightPress([141, 432])).is_none());
    assert!(refused(&[13], Input::RightRelease([141, 432])).is_none());
    // A left press on the hall's icon (T2c2b's), on the up arrow at the list's top (disabled):
    // nothing since E24 M7 T8b (K9).
    assert!(refused(&[13], Input::Press([99, 432])).is_none());
    assert!(refused(&[13], Input::Press([768, 422])).is_none());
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
    opening.town.place = Some(4);
    opening.town.facts.top = 2;
    opening.town.growths = growths;
    Screen::open(opening)
}

pub(super) fn timed(at: u32, input: Input) -> Timed {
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
    assert_eq!(screen.pressed(), Some(id::UP));
    assert!(screen.changes().contains(&1100));
    screen.play(&inputs, 1299).unwrap();
    assert!(!at(&screen, 1200).iter().any(|l| l.starts_with("due")));
    screen.play(&inputs, 1300).unwrap();
    assert_eq!(screen.pressed(), None);
    assert_eq!(screen.top, 1);
    // The late step at the release's message (1 200 moved on by 150, its lateness less), then the
    // list.
    assert_eq!(at(&screen, 1300)[0], "due 1350");
    assert!(at(&screen, 1300).contains(&"list 1 4".to_string()));
    screen.play(&inputs, 1450).unwrap();
    assert_eq!(screen.top, 1);
    screen.play(&inputs, 2100).unwrap();
    assert_eq!(screen.top, 2);
    assert!(at(&screen, 2100).contains(&"list 2 4".to_string()));
    // Down at the list's end is disabled: its press nothing (E24 M7 T8b, K9).
    screen
        .play(&[timed(2200, Input::Press([768, 534]))], 2200)
        .unwrap();
    assert_eq!((screen.pressed(), screen.top), (None, 2));
}

#[test]
fn a_button_the_mouse_holds_follows_it_and_clicks_at_a_release_over_it() {
    // E24 M7 T9 (`super::held`, `def_button_message` 0x456338 to 0x456451; recorded, `hold-list`):
    // down at the press with its sample, up as the mouse leaves it, down again with the sample as
    // it comes back; no hover, key, right press nor frame step meanwhile; a release away nothing
    // but the mouse's move there, the late step; one over it its click.
    let (p, b, t) = (panel(), bar(), box_texts());
    let mut screen = listed(&[], (&p, &b, &t));
    let pressed = |screen: &Screen<'_>| {
        let mut shown = Shown::default();
        screen.over(&mut shown);
        [id::UP, id::EXIT].map(|item| shown.state(item).pressed)
    };
    let (up, exit, away) = ([768, 422], [768, 559], [300, 300]);
    screen.play(&[timed(1100, Input::Press(up))], 1100).unwrap();
    assert_eq!(pressed(&screen), [true, false]);
    assert!(!screen.right_own([99, 432]) && screen.next_due().is_none());
    assert_eq!(screen.ask(Input::Press(exit)), None);
    let sample = h3_ui::press::SAMPLE;
    assert_eq!(screen.sounds(), [sample]);
    let inputs = [
        timed(1110, Input::Pointer(away)),
        timed(1120, Input::KeyDown(Key::Return)),
        timed(1130, Input::KeyUp(Key::Down)),
        timed(1140, Input::RightPress(away)),
        timed(1150, Input::Press(away)),
    ];
    screen.play(&inputs, 1110).unwrap();
    assert_eq!((pressed(&screen), screen.pressed()), ([false; 2], None));
    assert!(screen.held.is_some_and(|h| !h.over && h.item == id::UP));
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), None);
    assert_eq!(screen.ask(Input::KeyUp(Key::Space)), None);
    screen.play(&inputs, 1199).unwrap();
    assert!(screen.sounds().is_empty() && screen.held.is_some());
    let inputs = [
        timed(1210, Input::Pointer(up)),
        timed(1220, Input::Pointer([767, 423])),
        timed(1230, Input::Pointer(away)),
        timed(1240, Input::Release(away)),
    ];
    screen.play(&inputs, 1220).unwrap();
    assert_eq!(pressed(&screen), [true, false]);
    assert_eq!(screen.sounds(), [sample]);
    screen.play(&inputs, 1239).unwrap();
    assert!(
        !screen
            .lines()
            .iter()
            .any(|(t, k, _)| *t >= 1200 && k == "due")
    );
    screen.play(&inputs, 1240).unwrap();
    assert_eq!((screen.top, screen.held, screen.pressed()), (2, None, None));
    assert!(at(&screen, 1240).contains(&"due 1350".to_string()));
    // A button's press asks nothing (its click does), nor its release with none held; a whole
    // click ends a hold as a release does.
    assert!(screen.held.is_none());
    assert_eq!(screen.ask(Input::Press(exit)), None);
    assert_eq!(screen.ask(Input::Release(up)), None);
    screen.play(&[timed(1250, Input::Press(up))], 1250).unwrap();
    assert_eq!(screen.ask(Input::RightRelease(up)), None);
    screen
        .play(&[timed(1260, Input::Click(away))], 1260)
        .unwrap();
    assert_eq!((screen.held, screen.sounds().len()), (None, 1));
    // Exit's state told down and up; the right button's release ends a hold as the left's.
    screen
        .play(&[timed(1300, Input::Press(exit))], 1300)
        .unwrap();
    assert_eq!(pressed(&screen), [false, true]);
    assert_eq!(at(&screen, 1300), ["item 30720 7 4"]);
    screen
        .play(&[timed(1310, Input::Pointer(away))], 1310)
        .unwrap();
    assert_eq!(at(&screen, 1310), ["item 30720 6 4"]);
    screen
        .play(&[timed(1320, Input::RightRelease(exit))], 1320)
        .unwrap();
    assert_eq!(screen.closed, Some(1320));
    assert_eq!(screen.next_due(), None);
}

#[test]
fn the_mouse_takes_an_ok_box_by_its_ok_alone() {
    // E24 M7 T9 (recorded, `hold-list`): a press beside its OK nothing, its OK held off and on,
    // released off nothing, clicked the box gone and the hover where the mouse is.
    let (p, b, t) = (panel(), bar(), box_texts());
    let mut screen = listed(&[], (&p, &b, &t));
    let (ok, away) = ([400, 350], [300, 100]);
    let inputs = [
        timed(650, Input::Press([65, 587])),
        timed(700, Input::Release([65, 587])),
    ];
    screen.play(&inputs, 700).unwrap();
    assert!(screen.box_asked());
    screen.give_box(vec![(h3_ui::message::OK, [368, 335, 432, 365])]);
    assert!(!screen.box_asked());
    let down = |screen: &Screen<'_>| screen.popup.as_ref().map(|p| p.ok);
    for (at, input, shown) in [
        (750, Input::Press(away), Some(false)),
        (800, Input::Release(ok), Some(false)),
        (850, Input::Press(ok), Some(true)),
        (900, Input::Pointer(away), Some(false)),
        (950, Input::Pointer(ok), Some(true)),
        (1000, Input::Pointer(away), Some(false)),
        (1050, Input::Release(away), Some(false)),
        (1100, Input::Press(ok), Some(true)),
        (1150, Input::Release(ok), None),
    ] {
        screen.play(&[timed(at, input)], at).unwrap();
        assert_eq!(down(&screen), shown, "{at}");
    }
    assert_eq!(screen.sounds(), [h3_ui::press::SAMPLE; 3]);
    assert!(screen.held.is_none() && !screen.box_asked());
    // The held box of a right press asks none.
    screen
        .play(&[timed(1200, Input::RightPress([65, 587]))], 1200)
        .unwrap();
    assert!(screen.popup.is_some() && !screen.box_asked());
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
    // No box with a picture to tell of (E24 L12), whatever its host gave.
    screen.give_help([0, 0, 800, 600]);
    assert!(!screen.helps([400, 300]));
    assert_eq!(at(&screen, 2000), ["top other"]);
    assert!(screen.changes().contains(&2000));
    screen.play(&inputs, 2300).unwrap();
    assert_eq!(screen.popup, None);
    assert_eq!(at(&screen, 2300)[0], "top town");
    assert!(!at(&screen, 2300).iter().any(|l| l.starts_with("cursor")));
}

#[test]
fn the_right_presses_the_screen_holds_as_its_own_play() {
    let (p, b, t) = (panel(), bar(), box_texts());
    let growths = [grown(0, 14), None, None, None, None, None, None, None];
    let screen = listed(&growths, (&p, &b, &t));
    // The view, the hall's and the fort's icons, a list slot, an arrow, an amount, the date, an
    // area, a cell, its text, an empty cell: each the screen's own, each played.
    for point in [
        [300, 300],
        [99, 432],
        [141, 432],
        [768, 446],
        [768, 422],
        [65, 587],
        [700, 587],
        [520, 587],
        [38, 475],
        [38, 501],
        [93, 475],
    ] {
        assert!(screen.right_own(point), "{point:?}");
        let mut played = listed(&growths, (&p, &b, &t));
        let held = [
            timed(400, Input::RightPress(point)),
            timed(700, Input::RightRelease(point)),
        ];
        played.play(&held, 700).unwrap();
        assert_eq!(played.popup, None, "{point:?}");
    }
    // Exit and a bar's portrait (the bars' are `ask`'s), off every item: not its own; Exit's the
    // model refuses.
    assert!(!screen.right_own([760, 555]));
    assert!(!screen.right_own([270, 515]));
    assert!(!screen.right_own([-10, -10]));
    let mut exit = listed(&growths, (&p, &b, &t));
    assert!(
        exit.play(&[timed(400, Input::RightPress([760, 555]))], 400)
            .is_err()
    );
    // A box over the screen: none.
    let mut boxed = listed(&growths, (&p, &b, &t));
    boxed
        .play(&[timed(400, Input::RightPress([38, 475]))], 400)
        .unwrap();
    assert!(boxed.popup.is_some());
    assert!(!boxed.right_own([38, 475]));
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
            music: "CstleTown".to_string(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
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
        ..TownCreatures::default()
    };
    let mut opening = opened(&[18, 30], true, (&p, &b, &t)).opening;
    let view = dwellings_view();
    opening.town.map = ClickMap::build(&view, &zone).unwrap();
    opening.town.view = view;
    opening.town.facts.faction = 1;
    opening.town.facts.creatures = &creatures;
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
    // The press at a step's millisecond: the procedure's step first (0x5D33B1), then the move's
    // hover and the press.
    assert_eq!(
        at(&screen, 1200),
        [
            "due 1350",
            "counters 0 0",
            "hovered 30",
            "hovered -1",
            "top other"
        ]
    );
    screen.play(&inputs, 1600).unwrap();
    assert_eq!(screen.popup, None);
    // A horde of a creature the town lacks: no popup, and its hover's name empty.
    screen.play(&inputs, 1700).unwrap();
    assert_eq!(screen.popup, None);
    assert_eq!(screen.status, "Recruit ");
    // A horde the town has not (no hire level): nothing either.
    let none = TownCreatures::default();
    let mut opening = screen.opening;
    opening.town.facts.creatures = &none;
    let mut screen = Screen::open(opening);
    screen
        .play(&[timed(400, Input::RightPress([31, 21]))], 400)
        .unwrap();
    assert_eq!(screen.popup, None);
}

/// The texts of the bars, Split and a switch (E24 M7 T2c3).
pub(super) fn bar_texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.garrison.hint.select-garrison": "Select {{creature}} (in garrison)", "#,
        r#""map.garrison.hint.select-visiting": "Select {{creature}} (visiting)", "#,
        r#""map.garrison.hint.empty": "Empty", "#,
        r#""map.garrison.hint.view": "View {{creature}}", "#,
        r#""map.garrison.hint.split": "Split {{creature}} army", "#,
        r#""map.garrison.hint.split-army": "Split army", "#,
        r#""map.garrison.hint.move": "Move {{creature}}", "#,
        r#""map.garrison.hint.last-move": "Cannot move last army to garrison", "#,
        r#""map.garrison.hint.exchange": "Exchange {{creature}} with {{other}}", "#,
        r#""map.garrison.hint.allied-heroes": "Cannot move allied heroes to garrison.", "#,
        r#""map.town.view": "View {{town}}", "#,
        r#""creature.0_one": "Pikeman", "creature.0_other": "Pikemen", "#,
        r#""creature.4_one": "Griffin", "creature.4_other": "Griffins", "#,
        r#""creature.6_one": "Swordsman", "creature.6_other": "Swordsmen" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// The garrison hero's army (`castle-heroes`): Griffins, then Swordsmen in the fourth slot.
pub(super) static GARRISON: [[i32; 2]; 7] =
    [[4, 3], [-1, 0], [-1, 0], [6, 2], [-1, 0], [-1, 0], [-1, 0]];
/// The visitor's: Pikemen, then Griffins in the third slot.
pub(super) static VISITOR: [[i32; 2]; 7] =
    [[0, 10], [-1, 0], [4, 5], [-1, 0], [-1, 0], [-1, 0], [-1, 0]];

/// The screen of a town with a garrison hero and a visitor of armies `upper` and `lower`.
pub(super) fn heroes<'a>(
    (upper, lower): (Side<'a>, Side<'a>),
    after: Vec<Town<'a>>,
    (panel, bar, texts): (&'a Dialog, &'a Dialog, &'a Catalogue),
) -> Screen<'a> {
    let mut opening = opened(&[9], true, (panel, bar, texts)).opening;
    opening.town.facts.garrison = upper;
    opening.town.facts.visitor = lower;
    opening.after = after;
    Screen::open(opening)
}

pub(super) fn side<'a>(hero: &'a str, army: &'a [[i32; 2]]) -> Side<'a> {
    Side {
        hero: Some(hero),
        army: Some(army),
    }
}

pub(super) fn state(shown: &Shown, id: u16) -> bool {
    !shown.state(id).hidden
}

#[test]
fn an_allys_upper_bar_takes_the_visitors_stacks_into_its_empty_slots_alone() {
    // E24 M7 T4d2 (design-m7 §7.30): an ally's town, its upper bar another player's
    // (`town_garrison_hover` 0x5C7400's owner tests). The visitor's Griffins selected (Split
    // enabled): the ally's stacks the select's texts (another owner's held target, the same
    // creature not merged), its empty slot the move's.
    let (p, b, t) = (panel(), bar(), bar_texts());
    let mut opening = opened(&[9], true, (&p, &b, &t)).opening;
    opening.town.facts.garrison = side("Valeska", &GARRISON);
    opening.town.facts.visitor = side("Ryland", &VISITOR);
    opening.town.facts.ally = true;
    let mut screen = Screen::open(opening);
    let status = |screen: &mut Screen<'_>, at: u32, input: Input| {
        screen.play(&[timed(at, input)], at).unwrap();
        screen.status.clone()
    };
    assert_eq!(
        status(&mut screen, 400, Input::Click([458, 515])),
        "View Griffins"
    );
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.state(id::SPLIT).disabled);
    assert_eq!(
        status(&mut screen, 420, Input::Pointer([334, 419])),
        "Select Griffins (in garrison)"
    );
    assert_eq!(screen.mode, Mode::Select);
    assert_eq!(
        status(&mut screen, 440, Input::Pointer([520, 419])),
        "Select Swordsmen (in garrison)"
    );
    assert_eq!(
        status(&mut screen, 460, Input::Pointer([396, 419])),
        "Move Griffins"
    );
    assert_eq!(screen.mode, Mode::Move);
    // The ally's Griffins selected: Split stays disabled; every slot the hover with nothing
    // selected (an empty one "Empty", no mode), the slot itself too: its select, never its view
    // (E24 M7 T9: `town_screen_hover` 0x5C7B53, recorded, `ally-hero`).
    assert_eq!(
        status(&mut screen, 480, Input::Click([334, 419])),
        "Select Griffins (in garrison)"
    );
    assert_eq!(screen.mode, Mode::Select);
    assert_eq!(screen.selected, Some((Bar::Upper, 0)));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.states.contains_key(&id::SPLIT));
    // Split disabled takes no click: no split mode, no `split 1` (E24 M7 T8, R1-5).
    screen
        .play(&[timed(490, Input::Click([768, 397]))], 490)
        .unwrap();
    assert!(!screen.split);
    assert!(!at(&screen, 490).contains(&"split 1".to_string()));
    assert_eq!(
        status(&mut screen, 500, Input::Pointer([334, 515])),
        "Select Pikemen (visiting)"
    );
    assert_eq!(
        status(&mut screen, 520, Input::Pointer([396, 515])),
        "Empty"
    );
    assert_eq!(screen.mode, Mode::None);
    // The portraits: no hero's move between the two owners.
    let hints = Hints::town(&t);
    assert_eq!(
        hints.heroes(
            (Bar::Lower, Bar::Upper),
            (Some("Valeska"), Some("Ryland")),
            true
        ),
        Some((
            String::from("Cannot move allied heroes to garrison."),
            Mode::None
        ))
    );
    assert_eq!(
        hints.heroes((Bar::Upper, Bar::Lower), (Some("Valeska"), None), true),
        Some((String::from("Move Valeska"), Mode::Out))
    );
}

#[test]
fn an_allys_visitor_s_lower_bar_takes_the_same_owner_tests() {
    // E24 M7 T8 (R3-3; design-m7 §7.30's owner tests): the viewer's own town with an ally's hero
    // on its entrance, its lower bar another player's. The garrison's Griffins selected (Split
    // enabled): the ally's stacks the select's texts (the same creature not merged), its empty
    // slot the move's; the ally's stack selected leaves Split disabled, every slot (its own
    // too, E24 M7 T9) the hover with nothing selected; no hero's move between the two owners.
    let (p, b, t) = (panel(), bar(), bar_texts());
    let opening = || {
        let mut opening = opened(&[9], true, (&p, &b, &t)).opening;
        opening.town.facts.garrison = side("Valeska", &GARRISON);
        opening.town.facts.visitor = side("Ryland", &VISITOR);
        opening.town.facts.visitor_ally = true;
        opening
    };
    let mut screen = Screen::open(opening());
    let status = |screen: &mut Screen<'_>, at: u32, input: Input| {
        screen.play(&[timed(at, input)], at).unwrap();
        screen.status.clone()
    };
    assert_eq!(
        status(&mut screen, 400, Input::Click([334, 419])),
        "View Griffins"
    );
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.state(id::SPLIT).disabled);
    assert_eq!(
        status(&mut screen, 420, Input::Pointer([334, 515])),
        "Select Pikemen (visiting)"
    );
    assert_eq!(screen.mode, Mode::Select);
    assert_eq!(
        status(&mut screen, 440, Input::Pointer([458, 515])),
        "Select Griffins (visiting)"
    );
    assert_eq!(
        status(&mut screen, 460, Input::Pointer([396, 515])),
        "Move Griffins"
    );
    assert_eq!(screen.mode, Mode::Move);
    assert_eq!(
        status(&mut screen, 480, Input::Click([458, 515])),
        "Select Griffins (visiting)"
    );
    assert_eq!(screen.mode, Mode::Select);
    assert_eq!(screen.selected, Some((Bar::Lower, 2)));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.states.contains_key(&id::SPLIT));
    assert_eq!(
        status(&mut screen, 500, Input::Pointer([520, 419])),
        "Select Swordsmen (in garrison)"
    );
    assert_eq!(
        status(&mut screen, 520, Input::Pointer([396, 419])),
        "Empty"
    );
    assert_eq!(screen.mode, Mode::None);
    // The portraits: the ally's visitor selected, the garrison hero's the allied heroes' text.
    let mut portraits = Screen::open(opening());
    status(&mut portraits, 400, Input::Click([270, 515]));
    assert_eq!(portraits.portrait, Some(Bar::Lower));
    assert_eq!(
        status(&mut portraits, 420, Input::Pointer([270, 419])),
        "Cannot move allied heroes to garrison."
    );
}

#[test]
fn a_stack_selected_its_moves_named_then_splits_mode() {
    let (p, b, t) = (panel(), bar(), bar_texts());
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.states.contains_key(&id::SPLIT));
    let status = |screen: &mut Screen<'_>, at: u32, input: Input| {
        screen.play(&[timed(at, input)], at).unwrap();
        screen.status.clone()
    };
    // Nothing selected: the select's text; then the click selects it and the hover names its
    // view (castle-split at 400).
    assert_eq!(
        status(&mut screen, 300, Input::Pointer([334, 419])),
        "Select Griffins (in garrison)"
    );
    assert_eq!(
        status(&mut screen, 400, Input::Click([334, 419])),
        "View Griffins"
    );
    assert_eq!(screen.selected, Some((Bar::Upper, 0)));
    assert_eq!(screen.changes().last(), Some(&400));
    // With it selected: an empty slot moves it, another creature swaps, Split names it.
    assert_eq!(
        status(&mut screen, 420, Input::Pointer([396, 419])),
        "Move Griffins"
    );
    assert_eq!(
        status(&mut screen, 440, Input::Pointer([334, 515])),
        "Exchange Griffins with Pikemen"
    );
    assert_eq!(
        status(&mut screen, 460, Input::Pointer([396, 515])),
        "Move Griffins"
    );
    assert_eq!(
        status(&mut screen, 600, Input::Pointer([768, 397])),
        "Split Griffins army"
    );
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(state(&shown, 0x73));
    assert!(!shown.state(id::SPLIT).disabled);
    // Split's click: its mode, every empty slot's frame and the other Griffins', not the selected
    // one's nor another creature's (castle-split at 800); a second click nothing more.
    screen
        .play(&[timed(800, Input::Click([768, 397]))], 800)
        .unwrap();
    assert!(screen.split);
    assert!(at(&screen, 800).contains(&"split 1".to_string()));
    screen
        .play(&[timed(810, Input::Click([768, 397]))], 810)
        .unwrap();
    assert!(!at(&screen, 810).contains(&"split 1".to_string()));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    let upper: Vec<bool> = (0x73..0x7A).map(|id| state(&shown, id)).collect();
    let lower: Vec<bool> = (0x8C..0x93).map(|id| state(&shown, id)).collect();
    assert_eq!(upper, [false, true, true, false, true, true, true]);
    assert_eq!(lower, [false, true, true, true, true, true, true]);
    // In the mode an empty slot splits into it; its click opens the split dialog (E24 M7 T3b).
    assert_eq!(
        status(&mut screen, 900, Input::Pointer([396, 515])),
        "Split army"
    );
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), Some(0));
    screen
        .play(&[timed(1000, Input::Click([396, 515]))], 1000)
        .unwrap();
    assert_eq!(screen.window(), Some(Window::Split));
    // The host's window takes Down's release: no switch asked under it (E24 M7 T8, R1-2).
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), None);
}

#[test]
fn a_heros_last_stack_stays_and_a_bar_without_an_army_names_nothing() {
    let (p, b, t) = (panel(), bar(), bar_texts());
    let alone = [[4, 3]];
    let status = |screen: &mut Screen<'_>, at: u32, input: Input| {
        screen.play(&[timed(at, input)], at).unwrap();
        screen.status.clone()
    };
    // The garrison hero's only stack to the other bar: refused, its click nothing.
    let bars = (side("Valeska", &alone), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    status(&mut screen, 300, Input::Click([334, 419]));
    assert_eq!(
        status(&mut screen, 400, Input::Pointer([396, 515])),
        "Cannot move last army to garrison"
    );
    screen
        .play(&[timed(500, Input::Click([396, 515]))], 500)
        .unwrap();
    assert_eq!(screen.selected, Some((Bar::Upper, 0)));
    // The town's own garrison (no hero): its last stack moves.
    let bars = (
        Side {
            hero: None,
            army: Some(&alone),
        },
        side("Ryland", &VISITOR),
    );
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    status(&mut screen, 300, Input::Click([334, 419]));
    assert_eq!(
        status(&mut screen, 400, Input::Pointer([396, 515])),
        "Move Griffins"
    );
    // The visitor's only stack to the upper bar: refused.
    let one = [[0, 1]];
    let bars = (side("Valeska", &GARRISON), side("Ryland", &one));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    status(&mut screen, 300, Input::Click([334, 515]));
    assert_eq!(screen.status, "View Pikemen");
    assert_eq!(
        status(&mut screen, 400, Input::Pointer([396, 419])),
        "Cannot move last army to garrison"
    );
    // No visitor: its slots keep the text, their click nothing; a disabled Split takes nothing.
    let bars = (
        side("Valeska", &GARRISON),
        Side {
            hero: None,
            army: None,
        },
    );
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    assert_eq!(
        status(&mut screen, 300, Input::Pointer([396, 419])),
        "Empty"
    );
    assert_eq!(
        status(&mut screen, 400, Input::Pointer([334, 515])),
        "Empty"
    );
    screen
        .play(&[timed(500, Input::Click([334, 515]))], 500)
        .unwrap();
    screen
        .play(&[timed(600, Input::Click([768, 397]))], 600)
        .unwrap();
    assert_eq!((screen.selected, screen.split), (None, false));
    assert_eq!(
        status(&mut screen, 700, Input::Pointer([768, 397])),
        "Split army"
    );
}

#[test]
fn space_swaps_the_heroes_by_the_facts_after_it() {
    let (p, b, t) = (panel(), bar(), bar_texts());
    let swapped = {
        let view = view(&[9]);
        let map = ClickMap::build(&view, &zone).unwrap();
        let mut town = town(view, map, &[9]);
        town.facts.garrison = side("Ryland", &VISITOR);
        town
    };
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, vec![swapped], (&p, &b, &t));
    // A stack selected in Split's mode: the swap ends both (`town_garrison_click`'s end).
    let inputs = [
        timed(300, Input::Click([334, 419])),
        timed(320, Input::Click([768, 397])),
        timed(400, Input::KeyDown(Key::Space)),
        timed(450, Input::KeyUp(Key::Space)),
    ];
    screen.play(&inputs, 449).unwrap();
    assert_eq!(screen.taken(), 0);
    let counters = screen.counters();
    screen.play(&inputs, 450).unwrap();
    assert_eq!(screen.taken(), 1);
    assert_eq!((screen.selected, screen.split), (None, false));
    assert!(at(&screen, 450).contains(&"split 0".to_string()));
    assert_eq!(screen.changes().last(), Some(&450));
    // The view kept (its counters go on: 3 at 449, its fourth frame's wrap at 450's step), the
    // new facts the hover's.
    assert_eq!(counters, "3 0");
    assert_eq!(screen.counters(), "0 0");
    screen
        .play(&[timed(500, Input::Pointer([334, 419]))], 500)
        .unwrap();
    assert_eq!(screen.status, "Select Pikemen (in garrison)");
    // A second Space: no visitor now, nothing (§7.13).
    screen
        .play(&[timed(600, Input::KeyUp(Key::Space))], 600)
        .unwrap();
    assert_eq!(screen.taken(), 1);
    // Without the facts after it, Space is refused; over a box Up, Down and Space are.
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
    let err = screen
        .play(&[timed(300, Input::KeyUp(Key::Space))], 300)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "at 300 ms: Space without the facts after it is not modelled yet"
    );
    for key in [Input::KeyUp(Key::Up), Input::KeyDown(Key::Down)] {
        let mut screen = heroes(bars, Vec::new(), (&p, &b, &t));
        let held = [timed(300, Input::RightPress([768, 422])), timed(400, key)];
        assert!(screen.play(&held, 400).is_err());
    }
    // Space with nothing selected; Exit held by Enter shows pressed over the panel.
    let other = {
        let view = view(&[9]);
        let map = ClickMap::build(&view, &zone).unwrap();
        town(view, map, &[9])
    };
    let mut screen = heroes(bars, vec![other], (&p, &b, &t));
    let inputs = [
        timed(300, Input::KeyUp(Key::Space)),
        timed(400, Input::KeyDown(Key::Return)),
    ];
    screen.play(&inputs, 400).unwrap();
    assert_eq!(screen.taken(), 1);
    assert!(!at(&screen, 300).iter().any(|l| l.starts_with("split")));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(shown.state(id::EXIT).pressed);
}

#[test]
fn a_held_arrows_loop_drops_the_keys_and_asks_no_switch() {
    // E24 M7 T8 (R1-1): the second of four towns with both heroes, the next town's facts given,
    // Down held by the left button. Its loop drops the keys: Down's release switches nothing
    // (the switch's fades would wait for the release, which play drops during a switch), Space
    // asks no swap, Enter presses no Exit; a slot's click asks nothing; the release scrolls.
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["A", "B", "C", "D"].map(String::from);
    let bars = (side("Valeska", &GARRISON), side("Ryland", &VISITOR));
    let next = {
        let view = view(&[9]);
        let map = ClickMap::build(&view, &zone).unwrap();
        let mut town = town(view, map, &[9]);
        town.place = Some(2);
        town
    };
    let mut opening = heroes(bars, vec![next], (&p, &b, &t)).opening;
    opening.towns = 4;
    opening.town.place = Some(1);
    opening.town.facts.towns = &names;
    let mut screen = Screen::open(opening);
    screen.play(&[], 399).unwrap();
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), Some(2));
    assert_eq!(
        screen.ask(Input::KeyUp(Key::Space)),
        Some(Ask::Heroes(Heroes::Swap))
    );
    let inputs = [
        timed(400, Input::Press([768, 534])),
        timed(450, Input::KeyDown(Key::Down)),
        timed(500, Input::KeyUp(Key::Down)),
        timed(520, Input::KeyUp(Key::Space)),
        timed(550, Input::KeyDown(Key::Return)),
        timed(600, Input::KeyUp(Key::Return)),
        timed(700, Input::Release([768, 534])),
    ];
    screen.play(&inputs, 400).unwrap();
    assert_eq!(screen.pressed(), Some(id::DOWN));
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), None);
    assert_eq!(screen.switch_place(Input::Click([768, 446])), None);
    assert_eq!(screen.ask(Input::KeyUp(Key::Space)), None);
    screen.play(&inputs, 699).unwrap();
    assert!(!screen.switching());
    assert!(!screen.exit_pressed);
    assert_eq!((screen.closed, screen.taken()), (None, 0));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.state(id::EXIT).pressed);
    // The release: the scroll and the late steps; a switch by Down's release again after it.
    screen.play(&inputs, 700).unwrap();
    assert_eq!((screen.pressed(), screen.list()), (None, (1, Some(1))));
    assert!(at(&screen, 700).iter().any(|l| l.starts_with("due ")));
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), Some(2));
}

/// The screen of the second of three towns (its place 1) with the towns at `after`'s places
/// after it, the music told.
fn listed_three<'a>(
    places: &[usize],
    (towns, top, place): (usize, usize, Option<usize>),
    (panel, bar, texts): (&'a Dialog, &'a Dialog, &'a Catalogue),
    names: &'a [String],
) -> Screen<'a> {
    let mut opening = opened(&[9, 13], true, (panel, bar, texts)).opening;
    opening.towns = towns;
    opening.music = true;
    opening.town.place = place;
    opening.town.facts.top = top;
    opening.town.facts.towns = names;
    opening.after = places
        .iter()
        .map(|&p| {
            let view = view(&[9, 13]);
            let map = ClickMap::build(&view, &zone).unwrap();
            let mut town = town(view, map, &[9, 13]);
            town.place = Some(p);
            town.music = "Rampart";
            town.facts.towns = names;
            town
        })
        .collect();
    Screen::open(opening)
}

#[test]
fn a_slots_press_switches_with_the_fades_the_load_and_the_late_step() {
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["Ashford", "Briarwood", "Coldpeak"].map(String::from);
    let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
    screen.play(&[], 399).unwrap();
    assert_eq!(at(&screen, 150).last().unwrap(), "music CstleTown 0 1");
    assert_eq!((screen.fading_out(), screen.switching()), (None, false));
    let inputs = [
        timed(400, Input::Click([768, 446])),
        timed(900, Input::Pointer([233, 470])),
    ];
    // At the press: the new town's pieces, the list's place, the busy cursor, "Town Screen"; the
    // panel's list as it was until the load.
    screen.play(&inputs, 400).unwrap();
    assert_eq!(
        at(&screen, 400),
        [
            "counters 0 0",
            "shown 1 1",
            "list 0 0",
            "cursor 1 1 232 470"
        ]
    );
    assert_eq!(screen.status, "View Ashford");
    assert!(screen.switching());
    assert_eq!(screen.list(), (0, Some(1)));
    assert_eq!((screen.fade(), screen.fading_out()), (Some(0), None));
    // The old screen faded out, the new one in from the load at 550.
    screen.play(&inputs, 450).unwrap();
    assert_eq!(screen.fading_out(), Some(1));
    screen.play(&inputs, 549).unwrap();
    assert_eq!((screen.fading_out(), screen.taken()), (Some(2), 0));
    screen.play(&inputs, 550).unwrap();
    assert_eq!((screen.fading_out(), screen.fade()), (None, Some(2)));
    assert_eq!(screen.taken(), 1);
    assert_eq!(screen.list(), (0, Some(0)));
    assert_eq!(at(&screen, 550), ["counters 1 0", "music Rampart 0 1"]);
    assert_eq!(screen.status, "View Ashford");
    screen.play(&inputs, 600).unwrap();
    assert_eq!(screen.fade(), Some(1));
    // At 650 the cursor back, the status emptied, the late steps (the deadline 450: 650, 800).
    screen.play(&inputs, 650).unwrap();
    assert_eq!(screen.fade(), Some(0));
    assert_eq!(
        at(&screen, 650),
        [
            "cursor 1 0 768 446",
            "due 650",
            "counters 2 0",
            "due 800",
            "counters 3 0"
        ]
    );
    assert_eq!(screen.status, "");
    assert!(!screen.switching());
    // The poll moved the busy cursor to the press at 429 (hidden by the fades from 450).
    assert_eq!(
        screen.changes(),
        [150, 200, 250, 300, 400, 429, 450, 500, 550, 600, 650]
    );
    // The shown town's slot: nothing.
    screen
        .play(&[timed(1000, Input::Click([768, 446]))], 1000)
        .unwrap();
    assert_eq!((screen.list(), screen.taken()), ((0, Some(0)), 1));
    // A press during a switch is refused; so is a switch without its town's facts.
    let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
    let during = [
        timed(400, Input::Press([768, 446])),
        timed(500, Input::Press([1, 1])),
    ];
    let err = screen.play(&during, 500).unwrap_err();
    assert_eq!(
        err.to_string(),
        "at 500 ms: an input during a switch is not modelled yet"
    );
    let mut screen = listed_three(&[2], (3, 0, Some(1)), (&p, &b, &t), &names);
    let err = screen
        .play(&[timed(400, Input::Click([768, 446]))], 400)
        .unwrap_err();
    assert_eq!(
        err.to_string(),
        "at 400 ms: a switch to the town 0 without its facts is not modelled yet"
    );
    for input in [
        Input::Press([768, 446]),
        Input::KeyUp(Key::Up),
        Input::KeyUp(Key::Down),
    ] {
        let mut screen = listed_three(&[], (3, 0, Some(1)), (&p, &b, &t), &names);
        assert!(screen.play(&[timed(400, input)], 400).is_err());
    }
}

#[test]
fn what_comes_during_a_switch_waits_for_its_end() {
    // E24 M7 T9 (the game's input queue, emptied by a dialog's start and the opening's alone):
    // the host keeps what comes while a switch holds the town's loop and gives it at the switch's
    // last millisecond (`Screen::late`): Down's release there starts the next switch.
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["A", "B", "C"].map(String::from);
    let mut screen = listed_three(&[1, 2], (3, 0, Some(0)), (&p, &b, &t), &names);
    assert_eq!((screen.holds(), screen.frees_at()), (false, None));
    let down = Input::KeyUp(Key::Down);
    screen.play(&[timed(400, down)], 400).unwrap();
    assert_eq!((screen.holds(), screen.frees_at()), (true, Some(650)));
    assert!(!screen.covered());
    screen.play(&[], 649).unwrap();
    assert!(screen.holds());
    // The mouse's cursor follows it meanwhile, without a hover.
    let hovered = screen.hovered;
    screen.mouse_now([11, 21]);
    assert_eq!((screen.pointer, screen.hovered), ([11, 21], hovered));
    screen.play(&[], 650).unwrap();
    assert!(!screen.holds());
    screen.late(down).unwrap();
    assert_eq!(screen.frees_at(), Some(900));
    screen.play(&[], 900).unwrap();
    assert_eq!((screen.taken(), screen.list().1), (2, Some(2)));
    // A box over the screen covers it.
    screen.tell(String::from("told"));
    assert!(screen.covered());
}

#[test]
fn an_enabled_arrows_click_as_one_input_scrolls_the_list() {
    // E24 M7 T9 (`super::held`): a press and a release in one millisecond on an enabled arrow its
    // click, with its press sample; a disabled one nothing.
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["A", "B", "C", "D", "E"].map(String::from);
    let mut screen = listed_three(&[3, 2, 1], (5, 2, Some(4)), (&p, &b, &t), &names);
    screen.play(&[], 300).unwrap();
    let [up, down] = [id::UP, id::DOWN].map(|i| taking(&p, i, (&p, &b)).unwrap());
    screen.play(&[timed(310, Input::Click(down))], 310).unwrap();
    assert!(screen.top == 2 && screen.sounds().is_empty());
    screen.play(&[timed(320, Input::Click(up))], 320).unwrap();
    assert_eq!((screen.top, screen.held), (1, None));
    assert_eq!(screen.sounds(), [h3_ui::press::SAMPLE]);
}

#[test]
fn up_and_down_switch_at_their_release_the_lists_top_with_them() {
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["A", "B", "C", "D", "E"].map(String::from);
    // Five towns, the last shown at the top 2 (list-five-keys): Down nothing, Up three times.
    let mut screen = listed_three(&[3, 2, 1], (5, 2, Some(4)), (&p, &b, &t), &names);
    let key = |at, key| {
        [
            timed(at, Input::KeyDown(key)),
            timed(at + 50, Input::KeyUp(key)),
        ]
    };
    let inputs: Vec<Timed> = [
        key(400, Key::Down),
        key(1000, Key::Up),
        key(1600, Key::Up),
        key(2200, Key::Up),
    ]
    .concat();
    let lists = |screen: &Screen<'_>| -> Vec<String> {
        let lines = screen.lines().iter().filter(|(_, kind, _)| kind == "list");
        lines
            .map(|(at, _, value)| format!("{at} {value}"))
            .collect()
    };
    screen.play(&inputs, 999).unwrap();
    assert_eq!(screen.taken(), 0);
    // Up's release: the slots by the new top, the frame by the old place (out of view), the
    // arrows by the old top until the load (list-five-keys at 1050).
    screen.play(&inputs, 1050).unwrap();
    assert_eq!(screen.list(), (1, Some(4)));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.state(id::UP).disabled);
    assert!(shown.state(id::DOWN).disabled);
    screen.play(&inputs, 1200).unwrap();
    assert_eq!(screen.list(), (1, Some(3)));
    let mut shown = Shown::default();
    screen.over(&mut shown);
    assert!(!shown.states.contains_key(&id::DOWN));
    screen.play(&inputs, 2600).unwrap();
    assert_eq!(
        lists(&screen),
        ["0 2 4", "1050 1 3", "1650 0 2", "2250 0 1"]
    );
    assert_eq!(screen.taken(), 3);
    // Up at the first town: nothing; Down from it moves the top while three are below.
    let mut screen = listed_three(&[], (5, 0, Some(0)), (&p, &b, &t), &names);
    screen
        .play(&[timed(400, Input::KeyUp(Key::Up))], 400)
        .unwrap();
    assert_eq!(lists(&screen), ["0 0 0"]);
    // The mouse over a building: the load's hover hovers it, the end's at −1 not.
    let mut screen = listed_three(&[1], (5, 0, Some(0)), (&p, &b, &t), &names);
    let down = [
        timed(300, Input::Pointer([11, 21])),
        timed(400, Input::KeyUp(Key::Down)),
    ];
    screen.play(&down, 650).unwrap();
    assert!(at(&screen, 400).contains(&"list 1 1".to_string()));
    assert_eq!(screen.hovered, None);
    assert!(at(&screen, 650).contains(&"hovered -1".to_string()));
    // Three towns: Down to the last keeps the top.
    let mut screen = listed_three(&[2], (3, 0, Some(1)), (&p, &b, &t), &names);
    screen
        .play(&[timed(400, Input::KeyUp(Key::Down))], 400)
        .unwrap();
    assert!(at(&screen, 400).contains(&"list 0 2".to_string()));
    // A town not in the list (an ally's, E24 M7 T4d2, design-m7 §7.30: the place −1): Up
    // nothing; Down the list's first town, the top moved down one while three are below it (its
    // frame out of view), as from any place.
    let mut screen = listed_three(&[0], (5, 0, None), (&p, &b, &t), &names);
    screen
        .play(&[timed(400, Input::KeyUp(Key::Up))], 400)
        .unwrap();
    assert_eq!(screen.taken(), 0);
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), Some(0));
    screen
        .play(&[timed(500, Input::KeyUp(Key::Down))], 800)
        .unwrap();
    assert_eq!((screen.list(), screen.taken()), ((1, Some(0)), 1));
    assert!(at(&screen, 500).contains(&"list 1 0".to_string()));
    // Three towns: the top kept.
    let mut screen = listed_three(&[0], (3, 0, None), (&p, &b, &t), &names);
    screen
        .play(&[timed(500, Input::KeyUp(Key::Down))], 800)
        .unwrap();
    assert_eq!(screen.list(), (0, Some(0)));
}

#[test]
fn a_late_answers_town_renewed_its_pieces_kept_shown_by_the_new_standing_set() {
    // E24 M7's T90 read-in (design-m7 §7.56): the town screen's answer come after the load (a
    // server's) gives the town shown again: the pieces' counters kept, their shown flags by the
    // new standing set (here the Castle's piece, as a ship's), drawn at the next frame step.
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[13], false, (&p, &b, &t));
    screen.play(&[], 399).unwrap();
    let counters = screen.counters();
    assert_eq!(screen.shown(), "0 1");
    let drawn = |screen: &Screen<'_>| {
        (screen.drawn.iter())
            .filter(|d| matches!(d, Draw::Button { def, .. } if def == "d9.def"))
            .count()
    };
    assert_eq!(drawn(&screen), 0);
    let view = view(&[9, 13]);
    let map = ClickMap::build(&view, &zone).unwrap();
    screen.renew(town(view, map, &[9, 13]));
    assert_eq!(at(&screen, 399).last().unwrap(), "shown 1 1");
    assert_eq!((screen.counters(), screen.taken()), (counters, 0));
    assert_eq!(drawn(&screen), 0);
    screen.play(&[], 450).unwrap();
    assert_eq!(drawn(&screen), 1);
}

#[test]
fn play_gives_a_switchs_town_by_its_place_and_goes_on_after_a_refusal() {
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["A", "B", "C", "D", "E"].map(String::from);
    let mut screen = listed_three(&[], (5, 2, Some(4)), (&p, &b, &t), &names);
    screen.play(&[], 399).unwrap();
    // The places a switch shows: a slot (another town's), Up's release, Down's none at the last.
    assert_eq!(screen.switch_place(Input::Press([768, 446])), Some(2));
    assert_eq!(screen.switch_place(Input::Click([768, 446])), Some(2));
    assert_eq!(screen.switch_place(Input::Press([300, 300])), None);
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Up)), Some(3));
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Down)), None);
    assert_eq!(screen.switch_place(Input::KeyDown(Key::Up)), None);
    // The town given by its place, then the switch.
    let view = view(&[9, 13]);
    let map = ClickMap::build(&view, &zone).unwrap();
    let mut next = town(view, map, &[9, 13]);
    next.place = Some(3);
    next.facts.towns = &names;
    screen.give(next);
    screen
        .play(&[timed(400, Input::KeyUp(Key::Up))], 400)
        .unwrap();
    assert!(screen.switching());
    // None during a switch.
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Up)), None);
    screen.play(&[], 700).unwrap();
    assert_eq!(
        (screen.list(), screen.taken(), screen.now()),
        ((1, Some(3)), 1, 700)
    );
    // A refused input keeps its millisecond's clock: the step due at 800 runs.
    let err = screen
        .play(&[timed(800, Input::RightPress([760, 555]))], 900)
        .unwrap_err();
    assert_eq!(err.at, 800);
    assert_eq!(screen.now(), 800);
    assert!(at(&screen, 800).iter().any(|l| l.starts_with("due ")));
    screen.play(&[], 900).unwrap();
    // A box told over the screen: none switches under it; Enter closes it.
    screen.tell("told".into());
    assert_eq!(screen.switch_place(Input::KeyUp(Key::Up)), None);
    let popup = screen.popup.clone().unwrap();
    assert!(!popup.held);
    assert_eq!(message(&popup).0, "told");
    let enter = [
        timed(901, Input::KeyDown(Key::Return)),
        timed(902, Input::KeyUp(Key::Return)),
    ];
    screen.play(&enter, 902).unwrap();
    assert!(screen.popup.is_none());
}

#[test]
fn the_visits_boxes_after_the_fade_in_one_after_another() {
    // E24 M7 T3a2 (design §7.21): two boxes at the fade in's end (250), before the first frame
    // step; Enter's release closes each and shows the next at once; after the last the cursor
    // back, the hover run and the steps due.
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    screen.visit(vec![
        Visit::Box("vortex".into(), None),
        Visit::Box("scholars".into(), Some(Picture::Of(17, 1000))),
    ]);
    screen.play(&[], 249).unwrap();
    assert!(screen.popup.is_none());
    screen.play(&[], 250).unwrap();
    assert_eq!(
        message(screen.popup.as_ref().unwrap()),
        ("vortex".into(), None, [-1, -1])
    );
    assert_eq!(
        at(&screen, 250),
        ["cursor 1 0 232 470", "top message", "cursor 0 0 232 470"]
    );
    // Held: no step while the boxes show.
    screen.play(&[], 400).unwrap();
    assert!(at(&screen, 300).is_empty());
    let enter = |at: u32| {
        [
            timed(at, Input::KeyDown(Key::Return)),
            timed(at + 1, Input::KeyUp(Key::Return)),
        ]
    };
    screen.play(&enter(401), 402).unwrap();
    assert_eq!(
        message(screen.popup.as_ref().unwrap()),
        ("scholars".into(), Some(Picture::Of(17, 1000)), [-1, -1])
    );
    assert_eq!(
        at(&screen, 402),
        [
            "top town",
            "cursor 1 0 232 470",
            "top message",
            "cursor 0 0 232 470"
        ]
    );
    screen.play(&enter(500), 502).unwrap();
    assert!(screen.popup.is_none());
    // The cursor back and the steps due at once (the deadline 150 passed: 501, then on).
    assert_eq!(
        at(&screen, 501),
        [
            "top town",
            "cursor 1 0 232 470",
            "due 501",
            "counters 2 0",
            "due 651",
            "counters 3 0"
        ]
    );
}

#[test]
fn a_box_s_picture_held_right_tells_what_it_is() {
    // E24 L12 (design-last §9.34, `choice_frame_popup` 0x4F0B20): the right press on a box's
    // picture holds its text over the box, the mouse hidden, until the right button's release or a
    // left button's press or release, which does nothing more; no other input meanwhile.
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    screen.visit(vec![
        Visit::Box("scholars".into(), Some(Picture::Of(17, 1000))),
        Visit::Box("vortex".into(), None),
    ]);
    let (on, ok) = ([310, 210], [400, 350]);
    screen.play(&[], 300).unwrap();
    assert!(!screen.helps(on));
    screen.give_box(vec![(h3_ui::message::OK, [368, 335, 432, 365])]);
    screen.give_help([300, 200, 350, 250]);
    assert!(screen.helps(on) && !screen.helps([299, 210]) && !screen.helps([310, 250]));
    let what = crate::popup::pictures::told(&t, 17, 1000).unwrap().text;
    let mut now = 300;
    let mut give = |screen: &mut Screen<'_>, input: Input| {
        now += 10;
        screen.play(&[timed(now, input)], now).unwrap();
        now
    };
    for end in [
        Input::RightRelease(on),
        Input::Press(ok),
        Input::Release(ok),
        Input::Click(ok),
    ] {
        let t = give(&mut screen, Input::RightPress(on));
        assert_eq!(at(&screen, t), ["cursor 0 0 310 210"]);
        let held = screen.described().map(message);
        assert_eq!(held, Some((what.clone(), None, [-1, -1])));
        for nothing in [
            Input::Pointer(ok),
            Input::RightPress(on),
            Input::KeyDown(Key::Return),
            Input::KeyUp(Key::Return),
        ] {
            give(&mut screen, nothing);
            assert!(screen.described().is_some() && screen.helps(ok));
        }
        let t = give(&mut screen, end);
        assert!(screen.described().is_none() && screen.pressed().is_none());
        assert!(
            at(&screen, t)
                .iter()
                .any(|line| line.starts_with("cursor "))
        );
        assert_eq!(message(screen.popup.as_ref().unwrap()).0, "scholars");
    }
    // Beside it the right button does nothing to the town under the box (recorded).
    give(&mut screen, Input::RightPress([600, 300]));
    give(&mut screen, Input::RightRelease([600, 300]));
    assert_eq!(message(screen.popup.as_ref().unwrap()).0, "scholars");
    // R-l12-1 (CLT-Q39): Enter held as the text opens and let go under it draws the OK up without
    // its click; Escape's release is no plain box's.
    let ok_down = |screen: &Screen<'_>| screen.popup.as_ref().unwrap().ok;
    give(&mut screen, Input::KeyDown(Key::Return));
    give(&mut screen, Input::RightPress(on));
    give(&mut screen, Input::KeyUp(Key::Escape));
    assert!(ok_down(&screen) && screen.described().is_some());
    give(&mut screen, Input::KeyUp(Key::Return));
    assert!(!ok_down(&screen) && screen.described().is_some());
    give(&mut screen, Input::RightRelease(on));
    assert_eq!(message(screen.popup.as_ref().unwrap()).0, "scholars");
    // Nothing while the mouse holds the OK, for another picture's kind or a box without one, nor
    // once no box shows.
    give(&mut screen, Input::Press(ok));
    assert!(!screen.helps(on));
    give(&mut screen, Input::Release(ok));
    assert_eq!(message(screen.popup.as_ref().unwrap()).0, "vortex");
    assert!(!screen.helps(on));
    screen.give_help([300, 200, 350, 250]);
    assert!(!screen.helps(on));
    give(&mut screen, Input::RightPress(on));
    assert!(screen.described().is_none());
    give(&mut screen, Input::KeyDown(Key::Return));
    give(&mut screen, Input::KeyUp(Key::Return));
    assert!(screen.popup.is_none() && !screen.helps(on));
    // A question's too (the spell book's offer).
    screen.put_box(Popup {
        held: false,
        shows: Shows::Ask {
            text: "buy it?".into(),
            picture: Some(Picture::Of(17, 0)),
            no: true,
        },
        ok: false,
    });
    screen.give_help([300, 200, 350, 250]);
    assert!(screen.helps(on));
    // Its No, which Escape holds, goes up under the text too.
    give(&mut screen, Input::RightPress(on));
    give(&mut screen, Input::KeyUp(Key::Escape));
    let shows = screen.popup.as_ref().map(|p| &p.shows);
    assert!(matches!(shows, Some(Shows::Ask { no: false, .. })));
}

#[test]
fn the_visits_level_ups_between_its_boxes() {
    // E24 M7 T6d3 (design-m7 §7.53, recorded: `dungeon-levels`): the level-up's dialog at the
    // Academy's box's close (the host's window, `top level_up`, the cursor as the box left it),
    // no step nor tick under it, the mouse followed; at its close the next box at once, after the
    // last the town and its steps due, no hover.
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    screen.visit(vec![
        Visit::Box("scholars".into(), Some(Picture::Of(17, 1000))),
        Visit::LevelUp,
        Visit::Box("scholars".into(), Some(Picture::Of(17, 1000))),
        Visit::LevelUp,
    ]);
    let enter = |at: u32| {
        [
            timed(at, Input::KeyDown(Key::Return)),
            timed(at + 1, Input::KeyUp(Key::Return)),
        ]
    };
    screen.play(&enter(400), 401).unwrap();
    assert_eq!(screen.window(), Some(Window::LevelUp));
    assert!(screen.popup.is_none());
    assert_eq!(
        at(&screen, 401),
        ["top town", "cursor 1 0 232 470", "top level_up"]
    );
    // Its inputs the host's; the mouse's point kept (its poll's cursor at 528).
    let click = [timed(500, Input::Click([351, 413]))];
    screen.play(&click, 600).unwrap();
    assert_eq!(at(&screen, 528), ["cursor 1 0 350 413"]);
    assert!(at(&screen, 500).is_empty());
    screen.window_closed(600, false).unwrap();
    assert_eq!(screen.window(), None);
    assert_eq!(
        message(screen.popup.as_ref().unwrap()),
        ("scholars".into(), Some(Picture::Of(17, 1000)), [-1, -1])
    );
    assert_eq!(
        at(&screen, 600),
        ["top town", "top message", "cursor 0 0 350 413"]
    );
    screen.play(&enter(700), 701).unwrap();
    assert_eq!(screen.window(), Some(Window::LevelUp));
    screen.play(&[], 900).unwrap();
    screen.window_closed(900, false).unwrap();
    assert_eq!(
        at(&screen, 900),
        [
            "top town",
            "due 900",
            "counters 2 0",
            "due 1050",
            "counters 3 0"
        ]
    );
    // Nothing more to close.
    screen.window_closed(901, false).unwrap();
    assert!(at(&screen, 901).is_empty());
}

#[test]
fn the_screen_s_buttons_report_their_press_sample_once_a_disabled_one_none() {
    // E24 M7 T8b (`h3_ui::press`): Exit's press its `button.wav` (E24 M7 T9: again as the mouse
    // comes back onto it, `held::tests`); a disabled Split's and the view's none; an
    // enabled arrow's press its own, a disabled one's none; Exit by its key once per key down; a
    // box's OK by Enter.
    let (p, b, t) = (panel(), bar(), box_texts());
    let centre = |id: u16| {
        let ([x, y], [w, h]) = p.item(id).and_then(Item::area).unwrap();
        [p.place[0] + x + w / 2, p.place[1] + y + h / 2]
    };
    let exit = [768, 559];
    let mut screen = listed(&[], (&p, &b, &t));
    screen.play(&[], 1000).unwrap();
    let inputs = [
        timed(1010, Input::Press(centre(id::SPLIT))),
        timed(1020, Input::Release(centre(id::SPLIT))),
        timed(1030, Input::Press([100, 100])),
        timed(1040, Input::Release([100, 100])),
    ];
    screen.play(&inputs, 1040).unwrap();
    assert!(screen.sounds().is_empty());
    let inputs = [
        timed(1050, Input::Press(exit)),
        timed(1060, Input::Release([100, 100])),
    ];
    screen.play(&inputs, 1060).unwrap();
    assert_eq!(screen.sounds(), [h3_ui::press::SAMPLE]);
    assert!(screen.sounds().is_empty() && screen.closed.is_none());
    let inputs = [
        timed(1100, Input::Press([768, 422])),
        timed(1300, Input::Release([768, 422])),
        timed(1400, Input::KeyDown(Key::Return)),
        timed(1410, Input::KeyDown(Key::Return)),
    ];
    screen.play(&inputs, 1300).unwrap();
    assert_eq!(screen.sounds(), [h3_ui::press::SAMPLE]);
    screen.play(&inputs, 1500).unwrap();
    assert_eq!(screen.sounds(), [h3_ui::press::SAMPLE]);
    // Down at the list's end disabled: no press, no sample, no refusal (E24 M7 T8b, K9).
    let mut screen = listed(&[], (&p, &b, &t));
    screen
        .play(&[timed(1100, Input::Press([768, 534]))], 1100)
        .unwrap();
    assert_eq!(screen.pressed(), None);
    assert!(screen.sounds().is_empty());
    // An amount's OK box: its OK by Enter's key down, once.
    let mut screen = listed(&[], (&p, &b, &t));
    screen.play(&[], 1000).unwrap();
    screen.tell(String::from("told"));
    let inputs = [
        timed(1100, Input::KeyDown(Key::Return)),
        timed(1110, Input::KeyDown(Key::Return)),
    ];
    screen.play(&inputs, 1200).unwrap();
    assert_eq!(screen.sounds(), [h3_ui::press::SAMPLE]);
}

/// A point where the mouse takes `item` of `dialog` (the panel's or the resource bar's), none
/// where none does.
fn taking(dialog: &Dialog, item: u16, (panel, bar): (&Dialog, &Dialog)) -> Option<[i32; 2]> {
    let ([left, top], [w, h]) = dialog.items.iter().find(|i| i.id() == item)?.area()?;
    let [x0, y0] = [dialog.place[0] + left, dialog.place[1] + top];
    (0..h)
        .flat_map(|y| (0..w).map(move |x| [x0 + x, y0 + y]))
        .find(|&point| hover::under(panel, bar, 1, point) == Under::Item(item))
}

#[test]
fn the_left_clicks_and_presses_the_original_does_nothing_on_are_silent() {
    // E24 M7 T8b (K9, `town_screen_proc`'s end 0x5D4217): each item of the panel and the resource
    // bar a left press does nothing on, where the mouse takes it, clicked and pressed (Exit only
    // pressed: its click ends the screen), then an empty list slot's place and no item: no
    // refusal, no box, nothing held, no window, no press sample, the screen still open.
    let (p, b, t) = (panel(), bar(), texts());
    let mut screen = opened(&[9, 13], true, (&p, &b, &t));
    screen.play(&[], 300).unwrap();
    let mut nothing: Vec<u16> = vec![
        id::PANEL,
        id::NAME,
        id::PICTURE,
        id::STATUS,
        id::UP,
        id::DOWN,
        id::SPLIT,
        id::HALL,
        id::FORT,
        id::INCOME,
        0xA1,
        0xA2,
        BAR_PICTURE,
    ];
    nothing.extend(id::CELLS..id::GROWTHS + CELLS);
    nothing.extend((0x65..=0x72).chain(0x7E..=0x8B));
    let mut points: Vec<(u16, [i32; 2])> = nothing
        .iter()
        .filter_map(|&item| {
            taking(&p, item, (&p, &b))
                .or_else(|| taking(&b, item, (&p, &b)))
                .map(|point| (item, point))
        })
        .collect();
    let found: Vec<u16> = points.iter().map(|&(item, _)| item).collect();
    for item in [
        id::PANEL,
        id::NAME,
        id::PICTURE,
        id::STATUS,
        id::UP,
        id::DOWN,
    ] {
        assert!(found.contains(&item), "{item:#x} not found");
    }
    for item in [
        id::HALL,
        id::FORT,
        id::INCOME,
        id::CELLS,
        id::GROWTHS,
        BAR_PICTURE,
    ] {
        assert!(found.contains(&item), "{item} not found");
    }
    let empty_slot = p.items.iter().find(|i| i.id() == id::SLOTS + 1).unwrap();
    let ([left, top], [w, h]) = empty_slot.area().unwrap();
    let slot = [p.place[0] + left + w / 2, p.place[1] + top + h / 2];
    assert_ne!(hover::under(&p, &b, 1, slot), Under::Item(id::SLOTS + 1));
    points.extend([(0, slot), (0, [5, 595])]);
    let mut t = 300;
    for (item, input) in points
        .iter()
        .copied()
        .flat_map(|(item, point)| [(item, Input::Click(point)), (item, Input::Press(point))])
    {
        t += 10;
        let played = screen.play(&[timed(t, input)], t);
        assert!(played.is_ok(), "{item:#x} {input:?}: {played:?}");
        assert_eq!(screen.popup, None, "{item:#x} {input:?}");
        assert_eq!(screen.pressed(), None, "{item:#x} {input:?}");
        assert_eq!(screen.window(), None, "{item:#x} {input:?}");
        assert_eq!(screen.closed, None, "{item:#x} {input:?}");
        assert!(screen.sounds().is_empty(), "{item:#x} {input:?}");
    }
    // An item none of the tables names is refused, told.
    let mut p = p.clone();
    p.items.push(Item::Area(h3_ui::ui::Area {
        id: 0x300,
        at: [0, 0],
        size: [4, 4],
        hint: None,
    }));
    let texts = texts();
    let mut screen = opened(&[9, 13], true, (&p, &b, &texts));
    let point = taking(&p, 0x300, (&p, &b)).unwrap();
    let refused = screen.play(&[timed(300, Input::Press(point))], 300);
    assert_eq!(
        refused.unwrap_err().to_string(),
        "at 300 ms: a left click there is not modelled yet"
    );
}

/// The screen of a town of `faction` whose view holds a piece of each building of `standing`
/// (the `k`th a 4 × 2 zone at (10 + 10 k, 20)), every one standing; the catalogue `texts`.
fn of_pieces<'a>(
    faction: u8,
    standing: &'a [u8],
    (panel, bar, texts): (&'a Dialog, &'a Dialog, &'a Catalogue),
) -> Screen<'a> {
    let pieces = (standing.iter().zip(0..))
        .map(|(&building, k)| PieceArt {
            building,
            def: format!("d{building}"),
            x: 10 + 10 * k,
            y: 20,
            outline: format!("TO{building}"),
        })
        .collect();
    let table = Table {
        factions: vec![Faction {
            index: faction,
            background: "Back.pcx".to_string(),
            music: "Town".to_string(),
            display: Vec::new(),
            companions: Vec::new(),
            hall: None,
            pieces,
        }],
    };
    let town = Buildings {
        standing,
        every_built: &[],
    };
    let view = View::load(&table, faction, town, &|_| Some(1)).unwrap();
    let map = ClickMap::build(&view, &zone).unwrap();
    let mut opening = opened(standing, true, (panel, bar, texts)).opening;
    opening.town.view = view;
    opening.town.map = map;
    opening.town.facts.faction = faction;
    Screen::open(opening)
}

/// The point on the `k`th piece of [`of_pieces`]'s view.
fn piece(k: i32) -> [i32; 2] {
    [11 + 10 * k, 21]
}

#[test]
fn the_view_s_buildings_that_open_nothing_are_silent_a_window_not_built_its_notice() {
    // E24 M7 T8b (K9, `describe::left_nothing`): a left click on the ship, the halls' companions,
    // a Conflux's 22 and 23: nothing; a Castle's 23 nothing, its Tavern and its 22 (the tavern of
    // the Brotherhood) the host's windows (play's notice).
    let (p, b, t) = (panel(), bar(), texts());
    let conflux = [20, 27, 28, 29, 22, 23];
    let mut screen = of_pieces(8, &conflux, (&p, &b, &t));
    screen.play(&[], 300).unwrap();
    for k in 0..6 {
        let at = 310 + 10 * u32::try_from(k).unwrap();
        screen
            .play(&[timed(at, Input::Click(piece(k)))], at)
            .unwrap();
        assert_eq!(screen.hovered, None);
        assert_eq!((screen.popup.as_ref(), screen.window()), (None, None));
    }
    let castle = [23, 5, 22];
    let mut screen = of_pieces(0, &castle, (&p, &b, &t));
    screen.play(&[], 300).unwrap();
    screen
        .play(&[timed(310, Input::Click(piece(0)))], 310)
        .unwrap();
    assert_eq!(screen.popup, None);
    for (k, building) in [(1, 5), (2, 22)] {
        let at = 320 + 10 * u32::try_from(k).unwrap();
        let err = screen
            .play(&[timed(at, Input::Click(piece(k)))], at)
            .unwrap_err();
        assert_eq!(err.window, Some(building));
    }
}

#[test]
fn an_empty_portal_of_summoning_shows_its_box_a_summoning_one_its_hire() {
    // E24 M7 T8b (R4, `town_portal_hire` 0x5D2A0C): a Dungeon's Portal holding nothing, clicked:
    // TCOMMAND 30 in an OK box, centred, no picture, no window; its OK by Enter. Holding a
    // creature: its hire (`town_screen_proc` 0x5D3BDC), the host's window as a dwelling's, with
    // the windows' art (none: the host's window not modelled here, play's notice).
    let (p, b) = (panel(), bar());
    let json = r#"{ "map.town.portal-empty": "No creatures to summon" }"#;
    let t = Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    };
    let mut screen = of_pieces(5, &[22], (&p, &b, &t));
    screen
        .play(&[timed(400, Input::Click(piece(0)))], 400)
        .unwrap();
    let popup = screen.popup.as_ref().unwrap();
    assert!(!popup.held && !popup.ok);
    assert_eq!(
        message(popup),
        ("No creatures to summon".to_string(), None, [-1, -1])
    );
    assert_eq!(screen.window(), None);
    let keys = [
        timed(500, Input::KeyDown(Key::Return)),
        timed(550, Input::KeyUp(Key::Return)),
    ];
    screen.play(&keys, 600).unwrap();
    assert_eq!(screen.popup, None);
    let layout = TownLayout::parse(include_str!("../../../../../map/layouts/town.toml")).unwrap();
    let kit = WindowKit {
        fort: &layout.fort,
        guild: &layout.guild,
        icons: "hallcstl.def",
        kingdom: &layout.kingdom_bar,
        smith: &layout.smith,
        transformer: &layout.transformer,
        creature_frame: layout.creature_frame,
    };
    fn portal<'a>(
        holds: Option<u32>,
        windows: Option<WindowKit<'a>>,
        art: (&'a Dialog, &'a Dialog, &'a Catalogue),
    ) -> Screen<'a> {
        let mut opening = of_pieces(5, &[22], art).opening;
        opening.town.facts.portal = holds;
        opening.windows = windows;
        let mut screen = Screen::open(opening);
        screen.play(&[], 399).unwrap();
        screen
    }
    let art = (&p, &b, &t);
    let mut screen = portal(Some(73), None, art);
    let err = screen
        .play(&[timed(400, Input::Click(piece(0)))], 400)
        .unwrap_err();
    assert_eq!(err.window, Some(22));
    let mut screen = portal(Some(73), Some(kit), art);
    assert_eq!(screen.ask(Input::Click(piece(0))), Some(Ask::Hire(22)));
    screen
        .play(&[timed(400, Input::Click(piece(0)))], 400)
        .unwrap();
    assert_eq!(screen.popup, None);
    assert_eq!(screen.window(), Some(Window::Hire));
    // Its card's creature dialog run at 420 (E24 M6 T9): the hire's tick 100 ms on from there.
    assert_eq!(screen.deadline(), 500);
    screen.creature_ran(420);
    assert_eq!(screen.deadline(), 520);
    assert_eq!(screen.lines.last().unwrap().2, "520");
    // A window of its own loop over the hire (design-m7 §7.105): nothing due, the deadline standing;
    // the overdue tick as it goes, once.
    screen.hire_covered(430, true);
    assert_eq!(screen.next_due(), None);
    screen.play(&[], 700).unwrap();
    screen.hire_covered(700, true);
    assert_eq!(screen.deadline(), 520);
    screen.hire_covered(700, false);
    assert_eq!((screen.deadline(), screen.next_due()), (800, Some(800)));
    screen.hire_covered(750, false);
    screen.play(&[], 800).unwrap();
    assert_eq!(screen.deadline(), 900);
    // An empty one with the art: its box still, no hire.
    let mut screen = portal(None, Some(kit), art);
    assert_eq!(screen.ask(Input::Click(piece(0))), None);
    screen
        .play(&[timed(400, Input::Click(piece(0)))], 400)
        .unwrap();
    assert!(screen.popup.is_some() && screen.window().is_none());
}

#[test]
fn the_next_due_millisecond_is_the_screen_s_next_change_without_an_input() {
    // E24 M7 T8b (K2): with no input the screen changes at each due millisecond and nowhere
    // between: the opening's 150, 200 and 250, the frame steps 150 apart; a hover's outline at the
    // next step; a switch's 50 to 250 and the late step; nothing under a box; none at the end.
    let (p, b, t) = (panel(), bar(), bar_texts());
    let names = ["Ashford", "Briarwood", "Coldpeak"].map(String::from);
    let mut screen = listed_three(&[0], (3, 0, Some(1)), (&p, &b, &t), &names);
    let mut dues = Vec::new();
    while let Some(due) = screen.next_due().filter(|&d| d <= 760) {
        screen.play(&[], due).unwrap();
        dues.push(due);
    }
    assert_eq!(dues, [150, 200, 250, 300, 450, 600, 750]);
    assert_eq!(screen.changes(), dues);
    // The pointer onto the Castle at 760: hovered at once, its outline at the next step.
    screen.play(&[pointer(760, [11, 21])], 760).unwrap();
    assert_eq!(screen.hovered, Some(9));
    assert!(outlines(&screen).is_empty());
    assert_eq!(screen.next_due(), Some(900));
    screen.play(&[], 900).unwrap();
    assert_eq!(outlines(&screen), ["TOCsCas3.pcx"]);
    // A slot's click at 950: the switch's marks, then the late step and the next.
    screen
        .play(&[timed(950, Input::Click([768, 446]))], 950)
        .unwrap();
    assert!(screen.switching());
    let mut dues = Vec::new();
    while let Some(due) = screen.next_due().filter(|&d| d <= 1400) {
        screen.play(&[], due).unwrap();
        dues.push(due);
    }
    assert_eq!(dues, [1000, 1050, 1100, 1150, 1200, 1350]);
    // An amount's OK box: nothing due until its OK; Exit's end: none.
    screen
        .play(&[timed(1410, Input::Press([65, 587]))], 1410)
        .unwrap();
    assert!(screen.popup.is_some());
    assert_eq!(screen.next_due(), None);
    let keys = [
        timed(1420, Input::KeyDown(Key::Return)),
        timed(1430, Input::KeyUp(Key::Return)),
    ];
    screen.play(&keys, 1430).unwrap();
    assert_eq!(screen.next_due(), Some(1500));
    screen
        .play(&[timed(1440, Input::Click([768, 559]))], 1440)
        .unwrap();
    assert_eq!(screen.closed, Some(1440));
    assert_eq!(screen.next_due(), None);
}
