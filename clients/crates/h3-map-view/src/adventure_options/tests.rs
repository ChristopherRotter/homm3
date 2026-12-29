//! The Adventure Options window (E24 L8, design-last §9.80): its layout's items, the buttons
//! disabled, the hint's rule, the help, the hotkeys, what each button says.

use super::*;

use h3_assets::fnt::{Font, Glyph};
use h3_ui::message::{self, Style};
use h3_ui::ui::Draw;

use crate::layout::AdventureLayout;

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../../map/layouts/adventure.toml")).unwrap()
}

/// Each text its key.
fn texts() -> Catalogue {
    Catalogue::default()
}

const ALL: Enabled = Enabled {
    dig: true,
    replay: true,
};

fn open(enabled: Enabled) -> Open {
    let look = &layout().adventure_options;
    Open::new(look, &texts(), (3, enabled), None, Bugs::Fixed)
}

/// The middle of the button `id` on the screen: the first at (280, 130), 58 apart, OK at (458, 419).
const fn at(id: u16) -> [i32; 2] {
    match id {
        id::WORLD => [300, 150],
        id::PUZZLE => [300, 208],
        id::DIG => [300, 266],
        id::SCENARIO => [300, 324],
        id::REPLAY => [300, 382],
        _ => [480, 430],
    }
}

/// The hint written.
fn hint(open: &Open) -> Option<String> {
    open.shown.texts.get(&id::HINT).cloned()
}

#[test]
fn every_button_says_what_the_map_does_next() {
    let says = [
        (id::WORLD, Some(Choice::World), 0x2F),
        (id::PUZZLE, Some(Choice::Puzzle), 0x19),
        (id::SCENARIO, Some(Choice::Scenario), 0x17),
        (id::DIG, Some(Choice::Dig), 0x20),
        (id::REPLAY, Some(Choice::Replay), 0x13),
        (id::OK, None, RETURN),
        (id::OK, None, ESCAPE),
    ];
    for (button, choice, code) in says {
        // By the mouse.
        let mut w = open(ALL);
        assert_eq!(w.press(at(button)), Answer::Changed);
        assert_eq!(w.sounds(), ["button.wav"]);
        assert_eq!(w.release(), Answer::Closed(choice), "{button}");
        // By its key, held until its release.
        let mut w = open(ALL);
        assert_eq!(w.key(code, "K"), Answer::Changed);
        assert_eq!(w.key_up("L"), Answer::Nothing);
        assert_eq!(w.key_up("K"), Answer::Closed(choice), "{button}");
    }
    // Another key, a release off the button: nothing.
    let mut w = open(ALL);
    assert_eq!(w.key(0x1E, "A"), Answer::Nothing);
    assert_eq!(w.press(at(id::OK)), Answer::Changed);
    assert_eq!(w.moved([0, 0]), Answer::Changed);
    assert_eq!(w.release(), Answer::Changed);
    assert_eq!(Choice::of(id::HINT), None);
}

#[test]
fn the_disabled_buttons_take_no_press_but_tell_what_they_are() {
    let mut w = open(Enabled::default());
    for (button, code) in [(id::DIG, 0x20), (id::REPLAY, 0x13)] {
        assert_eq!(w.press(at(button)), Answer::Nothing);
        assert_eq!(w.key(code, "K"), Answer::Nothing);
        assert_eq!(w.moved(at(button)), Answer::Changed);
        let texts = TEXTS.iter().find(|(id, ..)| *id == button).unwrap();
        assert_eq!(hint(&w).as_deref(), Some(texts.1));
        assert_eq!(w.right_press(at(button)), Answer::Help(texts.2.into()));
    }
    assert!(w.sounds().is_empty());
}

#[test]
fn the_hint_is_written_as_the_mouse_enters_an_item() {
    let mut w = open(ALL);
    assert_eq!((w.hovered(), w.cursor(), hint(&w)), (None, None, None));
    // Outside at first: the item entered before the window was none too.
    assert_eq!(w.moved([10, 10]), Answer::Nothing);
    assert_eq!(w.moved(at(id::WORLD)), Answer::Changed);
    assert_eq!(hint(&w).as_deref(), Some("map.adventure.world.hint"));
    assert_eq!(w.moved(at(id::WORLD)), Answer::Nothing);
    // The background empties it; outside too, the default cursor there.
    assert_eq!(w.moved([400, 300]), Answer::Changed);
    assert_eq!((hint(&w).as_deref(), w.cursor()), (Some(""), Some(1)));
    assert_eq!(w.hovered(), Some(id::BACKGROUND));
    assert_eq!(w.moved([10, 10]), Answer::Changed);
    assert_eq!((w.hovered(), w.cursor()), (None, Some(0)));
    assert_eq!(w.moved(at(id::OK)), Answer::Changed);
    assert_eq!((w.hovered(), w.cursor()), (Some(id::OK), Some(1)));
    // The original's next window starts with it entered: nothing written until the mouse left it.
    // Play's starts with none.
    let look = &layout().adventure_options;
    let next = |bugs| Open::new(look, &texts(), (3, ALL), w.hovered(), bugs);
    assert_eq!(next(Bugs::Fixed).moved(at(id::OK)), Answer::Changed);
    let mut next = next(Bugs::Original);
    assert_eq!(next.moved(at(id::OK)), Answer::Nothing);
    assert_eq!(hint(&next), None);
    // A button held follows the mouse, no hint meanwhile.
    assert_eq!(next.press(at(id::OK)), Answer::Changed);
    assert_eq!(next.moved(at(id::WORLD)), Answer::Changed);
    assert_eq!(hint(&next), None);
}

#[test]
fn a_right_press_holds_the_help_until_its_release() {
    let mut w = open(ALL);
    // The background and the outside have none.
    assert_eq!(w.right_press([400, 300]), Answer::Nothing);
    assert_eq!(w.right_press([10, 10]), Answer::Nothing);
    assert_eq!(w.right_release(), Answer::Nothing);
    let help = "map.adventure.dig.help";
    assert_eq!(w.right_press(at(id::DIG)), Answer::Help(help.into()));
    let look = &layout();
    let players = &look.player_palette;
    let before = w.draws(players).len();
    let glyph = Glyph {
        left: 0,
        width: 8,
        right: 0,
        pixels: Vec::new(),
    };
    let font = Font {
        height: 16,
        y_offset: 0,
        glyphs: alloc::vec![glyph; 256],
    };
    let popup = message::layout(
        &look.message,
        (&font, &font),
        help,
        Style::Popup,
        None,
        (3, Bugs::Fixed),
    );
    w.hold(popup.clone());
    assert!(w.popup().is_some() && w.draws(players).len() > before);
    // Under it nothing else is taken but a key's release, which lets the button go.
    assert_eq!(w.moved(at(id::WORLD)), Answer::Nothing);
    assert_eq!(w.right_press(at(id::WORLD)), Answer::Nothing);
    assert_eq!(w.key(RETURN, "Return"), Answer::Nothing);
    assert_eq!(w.key_up("Return"), Answer::Nothing);
    assert_eq!(w.right_release(), Answer::Changed);
    assert!(w.popup().is_none());
    // A left press or a left release ends it too, and does nothing more.
    w.hold(popup.clone());
    assert_eq!(w.press(at(id::WORLD)), Answer::Changed);
    assert!(w.popup().is_none());
    assert_eq!(w.release(), Answer::Nothing);
    w.hold(popup);
    assert_eq!(w.release(), Answer::Changed);
    assert!(w.popup().is_none());
    // The right button's release clicks a button the mouse holds, as the left's.
    assert_eq!(w.press(at(id::PUZZLE)), Answer::Changed);
    assert_eq!(w.right_release(), Answer::Closed(Some(Choice::Puzzle)));
}

#[test]
fn it_draws_its_background_in_the_viewer_s_colours() {
    let look = layout();
    let w = open(Enabled::default());
    let draws = w.draws(&look.player_palette);
    assert!(draws.iter().any(|d| matches!(
        d,
        Draw::Picture { picture, x: 255, y: 106, player: Some(player), .. }
            if picture == "AdvOpts.pcx" && player.player == 3
    )));
}
