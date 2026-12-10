//! The hero's spell book in battle: `h3_ui::book`, the one both viewers show (E24 M6 T5a, the
//! user's decision at E24 M6 T0: moved from here into the common `h3-ui`, the battle's behaviour
//! unchanged). Re-exported here so that the battle's paths stay, with the book's draws in the
//! battle's scene ([`draws`], [`cursor_draw`]).

use alloc::vec::Vec;

pub use h3_ui::book::*;

use crate::scene::Draw;

/// The open book's draws over the battle ([`Open::dialog_draws`]), the players' palette
/// `players`, the book's picture in player `player`'s colours.
#[must_use]
pub fn draws(open: &Open, layout: &BookLayout, players: &str, player: u8) -> Vec<Draw> {
    open.dialog_draws(layout, players, player)
        .into_iter()
        .map(Draw::Dialog)
        .collect()
}

/// The cursor the open book set, at the mouse's `point` (none before it set one,
/// [`Open::cursor`]): its frame of the layout's cursor, the canvas's corner at the mouse less the
/// frame's hot spot.
#[must_use]
pub fn cursor_draw(open: &Open, layout: &BookLayout, point: [i32; 2]) -> Option<Draw> {
    let (frame, hot) = open.cursor(layout)?;
    Some(Draw::Cursor {
        def: layout.cursor.clone(),
        frame,
        x: point[0],
        y: point[1],
        hot,
    })
}

#[cfg(test)]
mod tests;
