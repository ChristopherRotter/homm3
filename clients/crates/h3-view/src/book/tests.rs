use super::*;
use alloc::vec;
use alloc::vec::Vec;

use h3_ui::text::Catalogue;

fn layout() -> BookLayout {
    crate::layout::parse_battle(include_str!("../../../../layouts/battle.toml"))
        .unwrap()
        .book
}

/// A hero's book with no spells, opened.
fn open() -> Open {
    let hero = Hero {
        id: 3,
        mana: 10,
        schools: [0; 4],
        spells: Vec::new(),
    };
    let catalogue = Catalogue { packs: vec![] };
    Open::new(&mut Memory::default(), hero, &catalogue)
}

#[test]
fn the_book_draws_in_the_battle_s_scene() {
    let layout = layout();
    let mut open = open();
    // The cursor it set, at the mouse: none before it set one; over an item frame 1.
    assert_eq!(cursor_draw(&open, &layout, [1, 2]), None);
    open.cursor = Some(1);
    assert!(matches!(
        cursor_draw(&open, &layout, [246, 123]),
        Some(Draw::Cursor {
            frame: 1,
            x: 246,
            y: 123,
            hot: [0, 0],
            ..
        })
    ));
    // Its draws: the dialog's shadow, then its items as shown, each the battle's dialog draw.
    let draws = draws(&open, &layout, "PLAYERS.PAL", 2);
    assert_eq!(
        draws.len(),
        open.dialog_draws(&layout, "PLAYERS.PAL", 2).len()
    );
    assert!(
        draws[..4]
            .iter()
            .all(|d| matches!(d, Draw::Dialog(h3_ui::ui::Draw::Darken { .. })))
    );
    assert!(matches!(
        &draws[4],
        Draw::Dialog(h3_ui::ui::Draw::Picture { picture, player: Some(p), .. })
            if picture == "Spelback.pcx" && p.player == 2
    ));
}
