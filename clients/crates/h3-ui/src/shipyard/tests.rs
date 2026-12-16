//! The boat dialog's tests (E24 M6 T6a): a map Shipyard's dialog, Build enabled and disabled.

use alloc::string::String;
use alloc::vec::Vec;

use super::*;

fn look() -> ShipyardLayout {
    ShipyardLayout {
        picture: String::from("TPShip.pcx"),
        backdrop: String::from("tpshipbk.pcx"),
        title_font: String::from("bigfont.fnt"),
        cost_font: String::from("medfont.fnt"),
        font: String::from("smalfont.fnt"),
        font_palette: String::from("game.pal"),
        resources: String::from("resource.def"),
        status: String::from("StatBar.pcx"),
        build: String::from("iBUY30.def"),
        cancel: String::from("iCancel.def"),
        boats: [
            "AB02_.def",
            "",
            "",
            "",
            "AB01_.def",
            "",
            "",
            "AB03_.def",
            "AB01_.def",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

fn texts() -> Texts {
    Texts {
        title: String::from("Build A New Ship"),
        cost: String::from("Resource cost:"),
        build: String::from("Build ship"),
        cancel: String::from("Don't build ship"),
    }
}

fn shipyard(build: bool) -> Shipyard {
    Shipyard {
        boat: look().boat(0).map(String::from),
        frames: 8,
        price: [1000, 10],
        build,
    }
}

fn opened(build: bool) -> Open {
    let shipyard = shipyard(build);
    Open::new(
        layout(&look(), &shipyard, &texts(), (PLACE, 2)),
        &shipyard,
        &texts(),
    )
}

/// A point `at` from the dialog's corner, on the screen.
fn on(at: [i32; 2]) -> [i32; 2] {
    [PLACE[0] + at[0], PLACE[1] + at[1]]
}

const ON_BUILD: [i32; 2] = [50, 320];
const ON_CANCEL: [i32; 2] = [230, 320];

#[test]
fn the_boat_by_faction() {
    let look = look();
    assert_eq!(look.boat(0), Some("AB02_.def"));
    assert_eq!(look.boat(4), Some("AB01_.def"));
    assert_eq!(look.boat(1), None);
    assert_eq!(look.boat(9), None);
}

#[test]
fn the_items_in_the_executables_order() {
    let open = opened(true);
    let message = &open.window.message;
    let ids: Vec<u16> = message.dialog.items.iter().map(Item::id).collect();
    assert_eq!(ids, [0, 1, 2, 3, 4, ICON, ICON, 5, 6, 7, 8, BUILD, CANCEL]);
    assert_eq!(message.dialog.place, PLACE);
    assert_eq!(message.dialog.shadow, Some(SIZE));
    assert_eq!(message.shown.texts[&GOLD], "1000");
    assert_eq!(message.shown.texts[&WOOD], "10");
    assert_eq!(message.shown.texts[&TITLE], "Build A New Ship");
    assert_eq!(message.shown.players[&BACKGROUND], 2);
    assert!(open.builds());
    assert_eq!(open.boat(), Some("AB02_.def"));
    assert_eq!(open.frame(), 0);
    assert_eq!(open.status(), "");
}

#[test]
fn the_boat_drawn_last_in_its_group() {
    let open = opened(true);
    let draws = open.draws("PLAYERS.PAL");
    assert_eq!(
        draws.last(),
        Some(&Draw::Placed {
            def: String::from("AB02_.def"),
            group: BOAT_GROUP,
            frame: 0,
            x: PLACE[0] + 116,
            y: PLACE[1] + 85,
        })
    );
    let mut none = shipyard(true);
    none.boat = None;
    let open = Open::new(
        layout(&look(), &none, &texts(), (PLACE, 2)),
        &none,
        &texts(),
    );
    assert!(
        !open
            .draws("PLAYERS.PAL")
            .iter()
            .any(|d| matches!(d, Draw::Placed { .. }))
    );
}

#[test]
fn the_boat_steps_through_its_frames() {
    let mut open = opened(true);
    for frame in 1..8 {
        assert!(open.step());
        assert_eq!(open.frame(), frame);
    }
    assert!(open.step());
    assert_eq!(open.frame(), 0);
    // A DEF of 7 groups or fewer: always frame 0.
    let mut none = shipyard(true);
    none.frames = 0;
    let mut open = Open::new(
        layout(&look(), &none, &texts(), (PLACE, 2)),
        &none,
        &texts(),
    );
    assert!(!open.step());
    assert_eq!(open.frame(), 0);
}

#[test]
fn the_status_line_names_build_and_cancel() {
    let mut open = opened(true);
    assert!(open.hover(on([10, 10])));
    assert_eq!(open.status(), "");
    // The same item again: nothing.
    assert!(!open.hover(on([12, 10])));
    assert!(open.hover(on(ON_BUILD)));
    assert_eq!(open.status(), "Build ship");
    assert!(open.hover(on(ON_CANCEL)));
    assert_eq!(open.status(), "Don't build ship");
    // Off the dialog: none.
    assert!(open.hover([5, 5]));
    assert_eq!(open.status(), "");
    // The boat is an item of its own.
    assert!(open.hover(on([150, 100])));
    assert!(!open.hover([5, 5]) || open.status().is_empty());
}

#[test]
fn a_disabled_build_takes_no_hover_and_no_press() {
    let mut open = opened(false);
    assert!(!open.builds());
    assert!(open.hover(on(ON_BUILD)));
    assert_eq!(open.status(), "");
    assert_eq!(open.press(on(ON_BUILD)), Answer::Nothing);
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Nothing);
}

#[test]
fn build_and_cancel_close_it() {
    let mut open = opened(true);
    assert_eq!(open.press(on(ON_BUILD)), Answer::Changed);
    // Held: no hover.
    assert!(!open.hover(on(ON_CANCEL)));
    assert_eq!(open.moved(on(ON_CANCEL)), Answer::Changed);
    assert_eq!(open.moved(on(ON_BUILD)), Answer::Changed);
    assert_eq!(open.release(), Answer::Build);

    let mut open = opened(true);
    assert_eq!(open.press(on(ON_CANCEL)), Answer::Changed);
    assert_eq!(open.release(), Answer::Cancel);

    let mut open = opened(true);
    assert_eq!(open.key(Key::Ok, "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Build);

    let mut open = opened(true);
    assert_eq!(open.key(Key::Cancel, "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Cancel);
    assert_eq!(open.release(), Answer::Nothing);
}
