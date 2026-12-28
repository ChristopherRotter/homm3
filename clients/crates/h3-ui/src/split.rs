//! The split dialog (`split_dialog` 0x449E90 over `split_dialog_create` 0x449790, its procedure
//! `split_dialog_proc` 0x44A180 and its bar's callback `split_dialog_scrolled` 0x4496C0; E24 M6
//! T1b2, `docs/epics/E24-design-m6.md` §6.2): a stack's creatures shared between two slots of one
//! creature, by a horizontal scroll bar or by typing either count. One dialog for every caller of
//! the original's: the hero screen (its bounds none), the meeting of two heroes and the garrisons
//! ([`Split::keep`]). [`layout`] builds its items in the executable's order; [`Open`] is the
//! dialog on the screen: its bar, its two edits (`h3_ui::edit`) and its OK and Cancel (the message
//! box's buttons, [`crate::message::Open`]), each input answering what its host does next
//! ([`Answer`]).
//!
//! The original's rules:
//! - **The window** at (177, 20) whoever opens it (0x449ED5), 298 × 337 with a shadow; its
//!   background (`GPuCrDiv.pcx`) in the viewing player's colours; the title "Split %s" with the
//!   creature's plural; the creature twice on its town's frame, standing (frame 0 of group 2: the
//!   procedure has no idle tick); the two counts in edits under them, the target's focused; the
//!   bar between, its ticks t + 1 − m₁ and its value the target's count less m₂ (t the two counts'
//!   total, m₁ and m₂ the bounds, [`Split::keep`]); an empty status line; the OK (Enter) and the
//!   Cancel (Escape).
//! - **The bar** (`h3_ui::scrollbar`, no page and no keys): each value it reports makes the
//!   target's count m₂ plus it and the source's the rest, both edits' texts set again (each caret
//!   to its text's end).
//! - **An edit** sends its dialog 0x200/0xC after every key it takes (the caret keys too) and at a
//!   press on it (which focuses it): its text read as C's `atoi`, held to [0, t] (not to the
//!   bounds), the other count the rest, the other edit's focus taken, the bar's value the target's
//!   count (not less m₂), both texts set again. So the caret is always back at the end and a typed
//!   digit is appended; a letter is dropped; a count past t becomes t.
//! - **The status line** over another item than the one the mouse was last over: the OK's text
//!   ("Split %s" again) over the OK, the Cancel's over the Cancel, else none.
//! - **The OK** holds the target's count to [m₂, t − m₁], the source keeping the rest (a 0 empties
//!   its slot); the Cancel changes nothing.
//!
//! *Not built:* the bar's arrows stepping while held (the original's loop reads no clock: neither
//! does the bar, `h3_ui::scrollbar`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::edit::{Caret, ESCAPE, Edit, RETURN, Scan};
use crate::message::{self, Key, MessageBox, Outcome};
use crate::scrollbar::{self, Scrollbar};
use crate::ui::{Area, Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown};

/// The background (`GPuCrDiv.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 0;
/// The title ("Split %s").
pub const TITLE: u16 = 1;
/// The creature over the source's count.
pub const SOURCE_CREATURE: u16 = 2;
/// The creature over the target's count.
pub const TARGET_CREATURE: u16 = 3;
/// The source's count (an edit, the dialog's +0x64).
pub const SOURCE: u16 = 4;
/// The target's count (an edit, +0x68; focused at the opening).
pub const TARGET: u16 = 5;
/// The bar (+0x60).
pub const BAR: u16 = 6;
/// The status line's picture (`StatBar.pcx`).
pub const STATUS_BACK: u16 = 7;
/// The status line's text.
pub const STATUS: u16 = 8;
/// The OK (`iOk6432.def`, Enter).
pub const OK: u16 = message::OK;
/// The Cancel (`iCancel.def`, Escape).
pub const CANCEL: u16 = message::CANCEL;
/// The items the executable gives the id −1 take ids of their own here: the two town frames.
const OWN_IDS: u16 = 0x100;
/// The source's creature's town frame.
pub const SOURCE_FRAME: u16 = OWN_IDS;
/// The target's.
pub const TARGET_FRAME: u16 = OWN_IDS + 1;

/// The dialog's place (`split_dialog` 0x449ED5: its own, whoever opens it).
pub const PLACE: [i32; 2] = [177, 20];
/// Its size (0x4497B6: 298 × 337); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [298, 337];
/// The edits' room with the terminator (0x449B5C: 10).
const ROOM: usize = 10;
/// The creatures' and their frames' corners (0x4499CE, 0x449A1D) and size.
const PICTURES_AT: [[i32; 2]; 2] = [[20, 54], [177, 54]];
const PICTURE_SIZE: [i32; 2] = [100, 130];
/// The edits' corners (0x449B67, 0x449BCE) and size.
const EDITS_AT: [[i32; 2]; 2] = [[20, 218], [177, 218]];
const EDIT_SIZE: [i32; 2] = [101, 37];
/// The group the creatures stand in.
const STANDING: u32 = 2;

/// The dialog's assets and fonts (the layout's `[split]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SplitLayout {
    /// The background (`GPuCrDiv.pcx`, 298 × 337).
    pub picture: String,
    /// The creature's frame by town (`creature_backgrounds` 0x68290C, as the creature dialog's):
    /// the neutral one first, then the towns in their order.
    pub towns: Vec<String>,
    /// The title's and the counts' font (`bigfont.fnt`).
    pub font: String,
    /// The status line's font (`smalfont.fnt`).
    pub status_font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The status line's picture (`StatBar.pcx`).
    pub status: String,
    /// The bar (0x449C2D: (21, 194), 257 × 16, `iGPCrDiv.def` and `slider.pcx`, no page).
    pub bar: scrollbar::Look,
    /// The OK (`iOk6432.def`).
    pub ok: String,
    /// The Cancel (`iCancel.def`).
    pub cancel: String,
}

/// What the dialog splits: a stack of one creature and the slot it shares it with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Split {
    /// The title (the key `split.title` with the creature's plural, its record's +0x18).
    pub title: String,
    /// The creature's DEF.
    pub def: String,
    /// The town whose frame it stands on (none: the neutral one).
    pub town: Option<u8>,
    /// The source's count and the target's (0 for an empty slot).
    pub counts: [u32; 2],
    /// The bounds m₁ and m₂ (0 or 1; `split_dialog` 0x449F6A to 0x44A01D): the least the source
    /// keeps and the least the target takes at the OK. The hero screen's are 0 (its flags 0, 0);
    /// the meeting's (flags 1, 1) are 1 where an army would be left without a stack.
    pub keep: [u32; 2],
}

impl Split {
    /// The two counts' total t.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.counts[0].saturating_add(self.counts[1])
    }
}

/// The status line's texts: the OK's ("Split %s" with the plural, GENRLTXT 257) and the Cancel's
/// (GENRLTXT 258).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hints {
    /// Over the OK.
    pub ok: String,
    /// Over the Cancel.
    pub cancel: String,
}

/// The dialog at `place` ([`PLACE`]) laid out as the executable builds it (0x449790, the items in
/// its order), its background in the colours of `player` (the viewing player's). The bar is
/// drawn by [`Open`]; its item here only takes the mouse.
#[must_use]
pub fn layout(layout: &SplitLayout, split: &Split, (place, player): ([i32; 2], u8)) -> MessageBox {
    let mut items = Vec::new();
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour, align): (&str, u32, u32)| {
        Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: layout.font_palette.clone(),
            colour,
            align,
            hint: None,
            repeat: None,
        })
    };
    let picture = |id: u16, picture: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Picture(Picture {
            id,
            picture: String::from(picture),
            at,
            size: Some(size),
            hint: None,
        })
    };
    let button = |id: u16, def: &str, at: [i32; 2], size: [i32; 2]| {
        Item::Button(Button {
            id,
            def: String::from(def),
            at,
            size,
            frames: Frames::default(),
            hint: None,
            caption: None,
        })
    };
    items.push(picture(BACKGROUND, &layout.picture, [0, 0], SIZE));
    items.push(label(TITLE, [0, 20], [SIZE[0], 30], (&layout.font, 7, 1)));
    let town = split.town.map_or(0, |t| usize::from(t) + 1);
    let frame = layout.towns.get(town).map_or("", String::as_str);
    for (id, at) in [SOURCE_FRAME, TARGET_FRAME].into_iter().zip(PICTURES_AT) {
        items.push(picture(id, frame, at, PICTURE_SIZE));
    }
    for (id, at) in [SOURCE_CREATURE, TARGET_CREATURE]
        .into_iter()
        .zip(PICTURES_AT)
    {
        items.push(Item::Def(Def {
            id,
            def: Some(split.def.clone()),
            at,
            size: PICTURE_SIZE,
            frame: 0,
            mirrored: false,
            group: STANDING,
            creature: true,
            frames_of: None,
            repeat: None,
        }));
    }
    for (id, at) in [SOURCE, TARGET].into_iter().zip(EDITS_AT) {
        items.push(label(id, at, EDIT_SIZE, (&layout.font, 4, 5)));
    }
    items.push(Item::Area(Area {
        id: BAR,
        at: layout.bar.at,
        size: layout.bar.size,
        hint: None,
    }));
    items.push(picture(STATUS_BACK, &layout.status, [8, 312], [282, 17]));
    items.push(label(
        STATUS,
        [8, 312],
        [282, 17],
        (&layout.status_font, 1, 1),
    ));
    items.push(button(OK, &layout.ok, [20, 263], [64, 32]));
    items.push(button(CANCEL, &layout.cancel, [214, 263], [64, 30]));
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    shown.texts.insert(TITLE, split.title.clone());
    shown.texts.insert(STATUS, String::new());
    for (id, count) in [SOURCE, TARGET].into_iter().zip(split.counts) {
        shown.texts.insert(id, format!("{count}"));
    }
    MessageBox {
        dialog: Dialog {
            place,
            shadow: Some(SIZE),
            items,
        },
        shown,
    }
}

/// C's `atoi` as the procedure reads an edit's text (0x44A235, the library's 0x617F09): the
/// leading white space skipped, a sign, then the digits up to the first other character; none
/// read is 0. Saturated (an edit holds at most nine characters: no count it holds overflows).
#[must_use]
pub fn atoi(text: &str) -> i64 {
    let rest = text.trim_start_matches([' ', '\t', '\n', '\u{b}', '\u{c}', '\r']);
    let (negative, digits) = match rest.as_bytes().first() {
        Some(b'-') => (true, &rest[1..]),
        Some(b'+') => (false, &rest[1..]),
        _ => (false, rest),
    };
    let value = digits
        .bytes()
        .take_while(u8::is_ascii_digit)
        .fold(0_i64, |n, d| {
            n.saturating_mul(10).saturating_add(i64::from(d - b'0'))
        });
    if negative { -value } else { value }
}

/// What an input did to the open dialog, for its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// The OK clicked: the source's and the target's counts it leaves (0x44A0E2: the target's
    /// held to [m₂, t − m₁], the source keeping the rest; a 0 empties a slot).
    Ok([u32; 2]),
    /// The Cancel clicked: nothing changes.
    Cancel,
}

/// The split dialog open (the modal run of `split_dialog` 0x449E90 over its procedure 0x44A180):
/// its window with its OK and Cancel, its bar, its two edits and the counts they show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window and its buttons' state.
    pub window: message::Open,
    bar: Scrollbar,
    /// The source's edit and the target's.
    edits: [Edit; 2],
    /// The counts shown, the source's and the target's.
    counts: [u32; 2],
    keep: [u32; 2],
    hints: Hints,
    /// The item the mouse was last over (the window manager's +0x3C), none before a move.
    hovered: Option<Option<u16>>,
}

impl Open {
    /// The dialog `window` ([`layout`]) open on `split` with its bar's look `bar` and the status
    /// line's `hints`, in the profile `bugs` (the bar's reports): the bar's ticks and value, the counts in the edits, the target's focused
    /// (0x449F2D to 0x44A0C3).
    #[must_use]
    pub fn new(
        window: MessageBox,
        split: &Split,
        (bar, bugs): (scrollbar::Look, Bugs),
        hints: Hints,
    ) -> Self {
        let total = split.total();
        let wide = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
        let mut bar = Scrollbar::new(bar, bugs);
        bar.reset(wide(total.saturating_sub(split.keep[0])).saturating_add(1));
        bar.set_value(wide(split.counts[1].saturating_sub(split.keep[1])));
        let edit = |count: u32| Edit::new(&format!("{count}"), ROOM);
        let mut edits = [edit(split.counts[0]), edit(split.counts[1])];
        edits[1].set_focus(true);
        Self {
            window: message::Open::new(window),
            bar,
            edits,
            counts: split.counts,
            keep: split.keep,
            hints,
            hovered: None,
        }
    }

    /// The counts shown: the source's and the target's.
    #[must_use]
    pub const fn counts(&self) -> [u32; 2] {
        self.counts
    }

    /// The bar.
    #[must_use]
    pub const fn bar(&self) -> &Scrollbar {
        &self.bar
    }

    /// The source's edit and the target's.
    #[must_use]
    pub const fn edits(&self) -> &[Edit; 2] {
        &self.edits
    }

    /// The total t.
    fn total(&self) -> u32 {
        self.counts[0].saturating_add(self.counts[1])
    }

    /// `point` on the screen from the dialog's corner.
    fn inside(&self, point: [i32; 2]) -> [i32; 2] {
        let [x, y] = self.window.message.dialog.place;
        [point[0].saturating_sub(x), point[1].saturating_sub(y)]
    }

    /// The edit whose box holds `point` (from the dialog's corner): 0 the source's, 1 the
    /// target's.
    fn edit_at(point: [i32; 2]) -> Option<usize> {
        EDITS_AT.iter().position(|&[x, y]| {
            (x..x + EDIT_SIZE[0]).contains(&point[0]) && (y..y + EDIT_SIZE[1]).contains(&point[1])
        })
    }

    /// The press samples its OK's and Cancel's started since they were last taken (E24 M7 T8b,
    /// [`message::Open::sounds`]), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.window.sounds()
    }

    /// The left button pressed at `point` (on the screen): on the bar its press (`h3_ui::scrollbar`;
    /// a value reported makes the counts, [`Self::scrolled`]); on an edit its focus and its text
    /// read (the 0x200/0xC of its press, [`Self::read`]); on the OK or the Cancel the button down.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.window.holds_mouse() || self.bar.held() {
            return Answer::Nothing;
        }
        let inside = self.inside(point);
        if self.bar.contains(inside) {
            // Held now: an arrow drawn pressed, or the thumb dragged.
            let value = self.bar.press(inside);
            self.scrolled(value);
            return Answer::Changed;
        }
        if let Some(edit) = Self::edit_at(inside) {
            self.edits[edit].set_focus(true);
            self.read(edit);
            return Answer::Changed;
        }
        let outcome = self.window.press(point);
        self.answer(outcome)
    }

    /// The mouse moved to `point`: the bar it holds follows it (its thumb dragged), else the
    /// button it holds follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        if self.bar.held() {
            let value = self.bar.moved(self.inside(point));
            self.scrolled(value);
            return Answer::Changed;
        }
        let outcome = self.window.moved(point);
        self.answer(outcome)
    }

    /// The left button released: the bar let go (an arrow steps it), else the button held clicks
    /// when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        if self.bar.held() {
            let value = self.bar.release();
            self.scrolled(value);
            return Answer::Changed;
        }
        let outcome = self.window.release();
        self.answer(outcome)
    }

    /// A key down by the original's scan code `scan` (the comparisons'; `by` the key whose
    /// release clicks a button): Enter the OK and Escape the Cancel (refused by the edits,
    /// 0x5BBA20); every other key to the focused edit, its text read when it takes it.
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        match scan.code {
            RETURN | ESCAPE => {
                let key = if scan.code == RETURN {
                    Key::Ok
                } else {
                    Key::Cancel
                };
                let outcome = self.window.key(key, by);
                return self.answer(outcome);
            }
            _ => {}
        }
        let Some(edit) = self.focused() else {
            return Answer::Nothing;
        };
        if self.window.holds_mouse() || !self.edits[edit].key(scan) {
            return Answer::Nothing;
        }
        self.read(edit);
        Answer::Changed
    }

    /// One of the edits' own keys (the client's profile: the viewer's key table, `h3_ui::edit`'s
    /// [`Caret`]) to the focused edit, its text read.
    pub fn caret_key(&mut self, caret: Caret) -> Answer {
        let Some(edit) = self.focused() else {
            return Answer::Nothing;
        };
        if self.window.holds_mouse() || !self.edits[edit].caret_key(caret) {
            return Answer::Nothing;
        }
        self.read(edit);
        Answer::Changed
    }

    /// A character typed (the client's profile: the window's text input) into the focused edit,
    /// its text read.
    pub fn typed(&mut self, c: char) -> Answer {
        let Some(edit) = self.focused() else {
            return Answer::Nothing;
        };
        if self.window.holds_mouse() || !self.edits[edit].typed(c) {
            return Answer::Nothing;
        }
        self.read(edit);
        Answer::Changed
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let outcome = self.window.key_up(by);
        self.answer(outcome)
    }

    /// The mouse moved to `point`: over another item than the one it was last over, the status
    /// line's text that item's ([`Hints`]: the OK's, the Cancel's, else none). Nothing while the
    /// mouse holds a button or the bar. Whether the text was set.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.window.holds_mouse() || self.bar.held() {
            return false;
        }
        let item = self.window.message.dialog.item_at(point).map(Item::id);
        if self.hovered == Some(item) {
            return false;
        }
        self.hovered = Some(item);
        let text = match item {
            Some(OK) => self.hints.ok.clone(),
            Some(CANCEL) => self.hints.cancel.clone(),
            _ => String::new(),
        };
        self.window.message.shown.texts.insert(STATUS, text);
        true
    }

    /// The dialog's draw list, its players' colours from `players`: its shadow and items, the
    /// edits with their caret, the bar (drawn last: it covers no other item).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        for (id, edit) in [SOURCE, TARGET].into_iter().zip(&self.edits) {
            edit.place(id, &mut draws);
        }
        draws.extend(self.bar.draws(message.dialog.place));
        draws
    }

    /// The edit with the focus.
    fn focused(&self) -> Option<usize> {
        self.edits.iter().position(Edit::focused)
    }

    /// The bar's reported `value` (`split_dialog_scrolled` 0x4496C0), if any: the target's count
    /// m₂ plus it, the source's the rest, both texts set again.
    fn scrolled(&mut self, value: Option<i32>) {
        let Some(value) = value else {
            return;
        };
        let total = self.total();
        let value = u32::try_from(value).unwrap_or(0);
        let target = self.keep[1].saturating_add(value).min(total);
        self.counts = [total - target, target];
        self.write();
    }

    /// Edit `edit`'s text read (the procedure's 0x200/0xC, 0x44A213): its count `atoi` of it held
    /// to [0, t], the other's the rest, the other edit unfocused, the bar at the target's count,
    /// both texts set again.
    fn read(&mut self, edit: usize) {
        let total = self.total();
        let count = u32::try_from(atoi(self.edits[edit].text()).clamp(0, i64::from(total)))
            .unwrap_or(total);
        self.counts = if edit == 0 {
            [count, total - count]
        } else {
            [total - count, count]
        };
        self.edits[1 - edit].set_focus(false);
        self.bar
            .set_value(i32::try_from(self.counts[1]).unwrap_or(i32::MAX));
        self.write();
    }

    /// Both counts' texts set (0x200/3, "%d"): in the edits (each caret to its text's end) and in
    /// what the window shows.
    fn write(&mut self) {
        for ((id, edit), count) in [SOURCE, TARGET]
            .into_iter()
            .zip(&mut self.edits)
            .zip(self.counts)
        {
            let text = format!("{count}");
            edit.set_text(&text);
            self.window.message.shown.texts.insert(id, text);
        }
    }

    /// The buttons' `outcome` as the host's answer: the OK's counts held to the bounds, the
    /// Cancel's nothing.
    fn answer(&self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(OK) => {
                let total = self.total();
                let high = total.saturating_sub(self.keep[0]);
                let target = if self.counts[1] < self.keep[1] {
                    self.keep[1]
                } else {
                    self.counts[1].min(high)
                };
                Answer::Ok([total.saturating_sub(target), target])
            }
            Outcome::Closed(_) => Answer::Cancel,
        }
    }
}

#[cfg(test)]
mod tests;
