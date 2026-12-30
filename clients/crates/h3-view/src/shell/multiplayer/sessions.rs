//! Stage 2's list (E24 M8 T7c; `docs/epics/E24-design-m8.md` §8.40, §8.46): the server's games in
//! setup as rows, the selection, the scroll bar and the address's line.
//!
//! - **The rows** (`multiplayer_session_list_draw` 0x50F0F0): twelve from the bar's top on, each
//!   the mark (`muGstat.def`: 0 closed or full, 1 open; 2, a password, never: MCL-Q116), the
//!   game's name, its host's name and its players, in the text drawer's box, white, the selected
//!   one in the look's colour. Drawn by the client over the dialog's items, as the original draws
//!   them on the screen. A brace of a name (the server takes them) is left out: the text drawer's
//!   colour switch. A game begun that this machine holds a seat of (MCL-Q196 (b), the client's own)
//!   says so after its name, cut to leave the words room (E24 M8, the third look, §8.70).
//! - **The selection**: the original's is the row's index, 0 from the dialog's opening, kept over
//!   each refresh, so another game under it is selected when the list's order changes. Ours is
//!   the game's id (MCL-Q116 (a), *provisional*): the first row's when a list comes with none
//!   selected and none was listed (as the original's index 0 has it), a pressed row's; a selected
//!   game that goes away leaves none selected, so Join never takes the row that moved under it.
//! - **The scroll bar** (122): its ticks the games less the twelve shown plus one at each refresh,
//!   the lists' own rule (the scenario list's); no page: the track drags the thumb. The original's
//!   are one short (`multiplayer_dialog_proc` 0x50F9DE), so the last game of a list longer than
//!   twelve is never shown: in its profile alone ([`unreached`], MCL-Q125 (b)).

use alloc::string::{String, ToString};
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_render::Bugs;
use h3_render::text::widest_line;
use h3_ui::scrollbar::{self, Scrollbar};
use h3_ui::text::encode_1252;
use h3_ui::ui::{Def, Draw, Label};
use serde::Deserialize;

/// The first row's item (110; the twelve follow on).
pub const ROW: u16 = 110;
/// The scroll bar (122).
pub const BAR: u16 = 122;
/// The address's line (126).
pub const ADDRESS_LINE: u16 = 126;

/// The rows a list longer than the shown ones never scrolls to in the profile `bugs`: the last in
/// the original's, none in the client's (MCL-Q125 (b)).
const fn unreached(bugs: Bugs) -> i32 {
    match bugs {
        Bugs::Original => 1,
        Bugs::Fixed => 0,
    }
}

/// The marks' frames (`muGstat.def`): closed or full, and open.
const MARKS: [u32; 2] = [0, 1];

/// A game the server lists: a row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The game's id on the server.
    pub game: u32,
    /// Its name (the Host dialog's).
    pub name: String,
    /// Its host's name.
    pub host: String,
    /// The players in it.
    pub players: u8,
    /// Whether it takes this player: neither full nor begun, or begun with a seat this machine keeps
    /// (MCL-Q196).
    pub open: bool,
    /// Whether it runs and Join takes the seat of it again that this machine keeps.
    pub running: bool,
}

/// What a running game's row is drawn with: the words around its name and the names' font.
pub(super) type Running<'t> = (&'t [String; 2], &'t Font);

/// The name of a running game with its words around it, the name cut to what `width` leaves it (a
/// longer line breaks, and the row shows its first one alone).
fn running(name: &str, ([before, after], font): Running<'_>, width: i32) -> String {
    let mut name = String::from(name);
    loop {
        let text = [before.as_str(), name.as_str(), after.as_str()].concat();
        let wide = widest_line(font, &encode_1252(&text).0) > i64::from(width);
        if !wide || name.pop().is_none() {
            return text;
        }
    }
}

/// The list as it is drawn: how many rows show and how far apart, the first row's cells, the
/// selected row's colour, the address's line and the scroll bar.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionsLook {
    /// The rows shown (12).
    pub rows: u16,
    /// A row's height.
    pub step: i32,
    /// The selected row's texts' colour (the others in their cell's).
    pub selected: u32,
    /// The state's mark (`muGstat.def`).
    pub mark: Def,
    /// The game's name.
    pub name: Label,
    /// Its host's name.
    pub host: Label,
    /// Its players.
    pub players: Label,
    /// The address's line (126), an item of stage 2's once it is known.
    pub address: Label,
    /// The scroll bar (122).
    pub bar: scrollbar::Look,
}

/// Every asset `look` names (the adapter's batch at the shell's start).
#[must_use]
pub fn sessions_names(look: &SessionsLook) -> Vec<String> {
    let mut names = Vec::new();
    for label in [&look.name, &look.host, &look.players, &look.address] {
        names.push(label.font.clone());
        names.push(label.font_palette.clone());
    }
    names.extend(look.mark.def.clone());
    names.extend([look.bar.def.clone(), look.bar.track.clone()]);
    names
}

/// The list in stage 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sessions {
    look: SessionsLook,
    rows: Vec<Row>,
    /// The selected game's id.
    selected: Option<u32>,
    pub(super) bar: Scrollbar,
    /// The row pressed and its game, until the release selects it.
    pressed: Option<(u16, u32)>,
    /// Whether the network answers: Host and Join wait for it.
    pub(super) open: bool,
    bugs: Bugs,
}

impl Sessions {
    /// The empty list, the network not open yet, in the profile `bugs`.
    pub(super) fn new(look: SessionsLook, bugs: Bugs) -> Self {
        Self {
            bar: Scrollbar::new(look.bar.clone(), bugs),
            look,
            rows: Vec::new(),
            selected: None,
            pressed: None,
            open: false,
            bugs,
        }
    }

    /// The games listed, in the server's order.
    #[must_use]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The selected game, while it is listed.
    #[must_use]
    pub fn selected(&self) -> Option<&Row> {
        let id = self.selected?;
        self.rows.iter().find(|row| row.game == id)
    }

    /// The list's top row.
    fn top(&self) -> usize {
        usize::try_from(self.bar.value()).unwrap_or(0)
    }

    /// The list as the server told it (each second): the selection kept by its id, the bar's
    /// ticks the rows', its value kept. Whether anything changed.
    pub(super) fn set_rows(&mut self, rows: Vec<Row>) -> bool {
        if rows == self.rows {
            return false;
        }
        let first = self.rows.is_empty();
        self.rows = rows;
        self.selected = match (self.selected().map(|row| row.game), first) {
            (None, true) => self.rows.first().map(|row| row.game),
            (kept, _) => kept,
        };
        let count = i32::try_from(self.rows.len()).unwrap_or(i32::MAX);
        let shown = i32::from(self.look.rows);
        self.bar.set_ticks(count - shown + 1 - unreached(self.bugs));
        true
    }

    /// The row's game at the shown row `k` (0 the top).
    fn at(&self, k: u16) -> Option<&Row> {
        self.rows.get(self.top() + usize::from(k))
    }

    /// The row of the item `id` (110 to 121).
    fn row_of(&self, id: Option<u16>) -> Option<u16> {
        id?.checked_sub(ROW).filter(|&k| k < self.look.rows)
    }

    /// A press on the item `id`: a row with a game held until the release. Whether a row's item
    /// is there.
    pub(super) fn press(&mut self, id: Option<u16>) -> bool {
        let Some(k) = self.row_of(id) else {
            return false;
        };
        self.pressed = self.at(k).map(|row| (k, row.game));
        true
    }

    /// The release of a pressed row, the mouse on the item `id` (`text_item_message` 0x5BC440:
    /// the click at the release): its game selected if it is listed still, wherever the mouse is
    /// when `anywhere` (the original's), else over the row; none while no row is pressed.
    pub(super) fn release(&mut self, id: Option<u16>, anywhere: bool) -> Option<bool> {
        let (k, game) = self.pressed.take()?;
        let taken = (anywhere || self.row_of(id) == Some(k))
            && self.rows.iter().any(|row| row.game == game)
            && self.selected != Some(game);
        if taken {
            self.selected = Some(game);
        }
        Some(taken)
    }

    /// The network closed, a failure's box opened over the list: it lets go of the mouse.
    pub(super) fn close(&mut self) {
        self.open = false;
        self.pressed = None;
        let _ = self.bar.release();
    }

    /// The list's draws with the dialog's corner at `place`: the bar, then the rows, a running
    /// game's with `words`.
    pub(super) fn draws(&self, place: [i32; 2], words: Running<'_>) -> Vec<Draw> {
        let mut draws = self.bar.draws(place);
        let look = &self.look;
        for k in 0..look.rows {
            let Some(row) = self.at(k) else { break };
            let y = place[1] + look.step * i32::from(k);
            let selected = self.selected == Some(row.game);
            let mark = &look.mark;
            draws.push(Draw::Button {
                def: mark.def.clone().unwrap_or_default(),
                frame: MARKS[usize::from(row.open)],
                x: place[0] + mark.at[0],
                y: y + mark.at[1],
                mirrored: false,
                player: None,
            });
            let bare = |text: &str| text.replace(['{', '}'], "");
            let mut name = bare(&row.name);
            if row.running {
                name = running(&name, words, look.name.size[0]);
            }
            for (cell, text) in [
                (&look.name, name),
                (&look.host, bare(&row.host)),
                (&look.players, row.players.to_string()),
            ] {
                let colour = if selected { look.selected } else { cell.colour };
                draws.push(Draw::Label {
                    item: Label {
                        colour,
                        ..cell.clone()
                    },
                    x: place[0] + cell.at[0],
                    y: y + cell.at[1],
                    text,
                    disabled: false,
                });
            }
        }
        draws
    }
}

#[cfg(test)]
mod tests;
