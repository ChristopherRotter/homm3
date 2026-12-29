//! The quest log (`quest_log_create` 0x52D8C0, its opener `quest_log_open` 0x52E430, its rows
//! `quest_log_item_text` 0x52E270, its bar's callback `quest_log_scrolled` 0x52E170 and its
//! procedure `quest_log_proc` 0x52E410; E24 L9, `docs/epics/E24-design-last.md` §9.90): the quests
//! a player's heroes were told and no one completed, a line each. One dialog for the three that open
//! it (the adventure screen's button, the hero screen's and the meeting's), whose quests are the
//! caller's ([`Open::new`]'s rows, the texts composed). [`layout`] builds its items in the
//! executable's order; [`Open`] is the dialog on the screen.
//!
//! The original's rules:
//! - **The window** at (205, 32) whoever opens it, 389 × 535, without a shadow (the flags 2); its
//!   background `QuestLog.pcx`, whose picture holds the title, in its own colours; sixteen rows of
//!   `smalfont.fnt` colour 1, centred, at (45, 122 + 20 k), 285 × 20, items 1 to 16; the bar (item
//!   17) at (335, 112), 16 × 343, not blue, a page of sixteen, no keys; the OK `QLexit.def` at (324,
//!   470), 32 × 32, Enter its only key.
//! - **The rows** (at the opening and at each value the bar reports): row k shows the quest
//!   `first + k`; past the list's end nothing is written, so the row keeps its text (none at the
//!   opening). A text is drawn in its row's box as every text item's: wrapped at its width, cut at
//!   its height.
//! - **The bar's ticks** the quests less fifteen, one at sixteen quests or fewer (it never moves).
//! - **Nothing else:** no hint and no status line, no right press's text, no click on a row, no
//!   picture of a quest, no deadline and no reward told; no sound but the OK's press.

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::message::{self, Key, MessageBox, Outcome};
use crate::scrollbar::{self, Scrollbar};
use crate::ui::{Area, Button, Dialog, Draw, Frames, Item, Label, Picture, Shown};

/// The background (`QuestLog.pcx`), in its own colours.
pub const BACKGROUND: u16 = 0;
/// The first row (rows 1 to 16).
pub const FIRST_ROW: u16 = 1;
/// The rows shown at once.
pub const ROWS: usize = 16;
/// The bar.
pub const BAR: u16 = 17;
/// The OK (`QLexit.def`, Enter).
pub const OK: u16 = message::OK;

/// The dialog's place (0x52D8F1: its own, whoever opens it).
pub const PLACE: [i32; 2] = [205, 32];
/// Its size (0x52D8E0: 389 × 535).
pub const SIZE: [i32; 2] = [389, 535];
/// The rows' left edge and size (0x52DA1B on).
const ROW_X: i32 = 45;
const ROW_SIZE: [i32; 2] = [285, 20];
/// The first row's top and the rows' spacing.
const ROW_TOP: i32 = 122;
const ROW_STEP: i32 = 20;
/// The OK's place and size (0x52DFBF on).
const OK_AT: [i32; 2] = [324, 470];
const OK_SIZE: [i32; 2] = [32, 32];
/// The rows' colour.
const COLOUR: u32 = 1;
/// The bar's ticks: the quests less fifteen (0x52E65D).
const TICKS_LESS: i32 = 15;

/// The dialog's assets (the layout's `[quest_log]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestLogLayout {
    /// The background (`QuestLog.pcx`, 389 × 535).
    pub picture: String,
    /// The rows' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the font's colours come from (`game.pal`).
    pub font_palette: String,
    /// The bar (0x52DF59: (335, 112), 16 × 343, `OvButn2.def` and `sliderV.pcx`, a page of 16).
    pub bar: scrollbar::Look,
    /// The OK (`QLexit.def`).
    pub ok: String,
}

/// Row `row`'s id (rows 0 to 15: items 1 to 16).
#[must_use]
pub fn row_id(row: usize) -> u16 {
    u16::try_from(row).map_or(u16::MAX, |row| FIRST_ROW.saturating_add(row))
}

/// The dialog at its [`PLACE`] laid out as the executable builds it (0x52D8C0, the items in its
/// order), its rows empty; the bar is drawn by [`Open`], its item here only takes the mouse.
#[must_use]
pub fn layout(layout: &QuestLogLayout) -> MessageBox {
    let mut items = Vec::new();
    items.push(Item::Picture(Picture {
        id: BACKGROUND,
        picture: layout.picture.clone(),
        at: [0, 0],
        size: Some(SIZE),
        hint: None,
    }));
    let tops = (0i32..).map(|row| ROW_STEP.saturating_mul(row).saturating_add(ROW_TOP));
    for (row, top) in (0..ROWS).zip(tops) {
        items.push(Item::Label(Label {
            id: row_id(row),
            at: [ROW_X, top],
            size: ROW_SIZE,
            font: layout.font.clone(),
            font_palette: layout.font_palette.clone(),
            colour: COLOUR,
            align: 1,
            hint: None,
            repeat: None,
        }));
    }
    items.push(Item::Area(Area {
        id: BAR,
        at: layout.bar.at,
        size: layout.bar.size,
        hint: None,
    }));
    items.push(Item::Button(Button {
        id: OK,
        def: layout.ok.clone(),
        at: OK_AT,
        size: OK_SIZE,
        frames: Frames::default(),
        hint: None,
        caption: None,
    }));
    MessageBox {
        dialog: Dialog {
            place: PLACE,
            shadow: None,
            items,
        },
        shown: Shown::default(),
    }
}

/// What an input did to the open quest log, for its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// The OK clicked: the dialog ends.
    Closed,
}

impl From<Outcome> for Answer {
    /// Its one button's outcome: the OK's click closes it.
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Nothing => Self::Nothing,
            Outcome::Changed => Self::Changed,
            Outcome::Closed(_) => Self::Closed,
        }
    }
}

/// The quest log open (the modal run of 0x52E430): its window with its OK, its bar and the quests'
/// texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window and its OK's state.
    pub window: message::Open,
    bar: Scrollbar,
    quests: Vec<String>,
    /// The first quest shown (+0x70).
    first: usize,
}

impl Open {
    /// The log of `quests`, a text each in the log's order, in the profile `bugs` (the bar's
    /// reports): the bar's ticks the quests less fifteen, the first sixteen shown.
    #[must_use]
    pub fn new(dialog: &QuestLogLayout, quests: Vec<String>, bugs: Bugs) -> Self {
        let mut bar = Scrollbar::new(dialog.bar.clone(), bugs);
        let count = i32::try_from(quests.len()).unwrap_or(i32::MAX);
        bar.reset(count.saturating_sub(TICKS_LESS));
        let mut open = Self {
            window: message::Open::new(layout(dialog)),
            bar,
            quests,
            first: 0,
        };
        open.rows();
        open
    }

    /// The first quest shown.
    #[must_use]
    pub const fn first(&self) -> usize {
        self.first
    }

    /// The quests' texts, in the log's order.
    #[must_use]
    pub fn quests(&self) -> &[String] {
        &self.quests
    }

    /// The bar.
    #[must_use]
    pub const fn bar(&self) -> &Scrollbar {
        &self.bar
    }

    /// Each row's text written (`quest_log_item_text` 0x52E270 for rows 0 to 15), none past the
    /// list's end.
    fn rows(&mut self) {
        let shown = self.quests.iter().skip(self.first).take(ROWS);
        for (row, text) in shown.enumerate() {
            let texts = &mut self.window.message.shown.texts;
            texts.insert(row_id(row), text.clone());
        }
    }

    /// `point` on the screen from the dialog's corner.
    fn inside(&self, point: [i32; 2]) -> [i32; 2] {
        let [x, y] = self.window.message.dialog.place;
        [point[0].saturating_sub(x), point[1].saturating_sub(y)]
    }

    /// The bar's reported `value` (`quest_log_scrolled` 0x52E170), if any: the first quest shown,
    /// the rows written again.
    fn scrolled(&mut self, value: Option<i32>) -> Answer {
        if let Some(value) = value {
            self.first = usize::try_from(value).unwrap_or(0);
            self.rows();
        }
        Answer::Changed
    }

    /// The left button pressed at `point` (on the screen): the bar's press or the OK down; a row
    /// and the background nothing.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.window.holds_mouse() || self.bar.held() {
            return Answer::Nothing;
        }
        let inside = self.inside(point);
        if self.bar.contains(inside) {
            let value = self.bar.press(inside);
            return self.scrolled(value);
        }
        self.window.press(point).into()
    }

    /// The mouse moved to `point`: the bar it holds follows it (its thumb dragged), else the
    /// button it holds follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        if self.bar.held() {
            let value = self.bar.moved(self.inside(point));
            return self.scrolled(value);
        }
        self.window.moved(point).into()
    }

    /// The left button (or, while one is held, the right one) released: the bar let go (an arrow
    /// steps it), else the button held clicks when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        if self.bar.held() {
            let value = self.bar.release();
            return self.scrolled(value);
        }
        self.window.release().into()
    }

    /// Whether the mouse holds the bar or the OK: the other button's release ends it too.
    #[must_use]
    pub const fn holds_mouse(&self) -> bool {
        self.window.holds_mouse() || self.bar.held()
    }

    /// A key down giving `key` (`by` the key whose release clicks): Enter the OK; Escape nothing.
    pub fn key(&mut self, key: Key, by: &str) -> Answer {
        self.window.key(key, by).into()
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        self.window.key_up(by).into()
    }

    /// The press samples started since the last call (the OK's `button.wav`).
    pub fn sounds(&mut self) -> Vec<String> {
        self.window.sounds()
    }

    /// The dialog's draw list, its players' colours from `players` (none of its items takes one):
    /// its items, the bar (drawn last: it covers no other item).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        draws.extend(self.bar.draws(message.dialog.place));
        draws
    }
}

#[cfg(test)]
mod tests;
