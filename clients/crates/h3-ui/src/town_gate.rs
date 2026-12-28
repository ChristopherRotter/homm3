//! The town list dialog of Town Portal and the Castle Gate (`town_gate_dialog_create` 0x5C1AB0,
//! its rows `town_gate_dialog_row` 0x5C25B0, its run `town_gate_dialog_run` 0x5C2770, its
//! procedure `town_gate_dialog_proc` 0x5C2840 and its bar's callback `town_gate_dialog_scrolled`
//! 0x5C2980; E24 M6 T5e part B, `docs/epics/E24-design-m6.md` §6.28): the towns a hero may travel
//! to, one chosen and OK'd. One dialog for both callers of the original's: Town Portal from
//! Advanced on the map (`hero_relocate_spell` 0x41D360, the create's argument 1) and the town
//! screen's Castle Gate (`town_castle_gate` 0x5D8480, its argument 0: [`Caller`]). [`layout`]
//! builds its items in the executable's order; [`Open`] is the dialog on the screen: its rows, its
//! bar (`crate::scrollbar`) and its OK and Cancel (the message box's buttons,
//! [`crate::message::Open`]), each input answering what its host does next ([`Answer`]).
//!
//! The original's rules:
//! - **The window** at (247, 65) whoever opens it (the screen's middle), 306 × 469 with a shadow
//!   (the flags 0x12); its background (`TPGate.pcx`) in the viewing player's colours; the title in
//!   `bigfont.fnt` colour 7 at (0, 15), 306 × 30, and a line under the picture in `smalfont.fnt`
//!   colour 1 at (14, 125), 262 × 20 (Town Portal's: the spell's name and GENRLTXT 687; the
//!   Castle Gate's empty at the create, its kind's static texts written after it, JKTEXT 40 and
//!   41); the caller's picture (Town Portal's `SpellScr.def` frame 9 at (111, 44), 83 × 61; the
//!   Castle Gate's `hallinfr.def` frame 22 at (78, 40), 150 × 70); nine rows of `smalfont.fnt`
//!   at (14, 155 + 25 k), 262 × 20, items 4 to 12; the selection's frame (`TPGateS.pcx`, item 13,
//!   262 × 24, its inside transparent) at (14, 151 + 25 k) over row k; the bar (item 14) at (277,
//!   120), 16 × 258, `OvButn2.def` over `sliderV.pcx` (not blue), a page of nine, no keys, its
//!   ticks the count of towns less eight (one at most nine: it never moves); the OK (`iOkay.def`,
//!   Enter) at (15, 402) and the Cancel (`iCancel.def`, Escape) at (228, 402), 64 × 30.
//! - **The rows** (at the run, at each row's press and at each value the bar reports, the
//!   selection's frame hidden first): row k shows the town `scroll + k` of the caller's list, none
//!   past its end (hidden); a town that takes the hero (Town Portal's every one; the Castle Gate's
//!   with building 22 built, both without a visitor) in colour 1, and the selected one with the
//!   selection's frame moved over its row and shown; another in colour 2 and taking no press.
//! - **A press** on a row that takes it (its text item's 0x200/0xC): the town selected (the
//!   scroll plus the row) and the OK enabled (a human's here; on another player's turn never,
//!   [`Open::wait`]), the rows drawn again; a hidden row,
//!   a row of colour 2 (its state's bit 2 cleared) and the gaps between rows nothing. The
//!   selection's frame over the selected row changes nothing there (recorded: row 0 chosen at
//!   once under the hidden frame, `cast-portal-list-own`).
//! - **The OK** answers the selected town's place in the list; the Cancel none (the window
//!   manager's +0x38 −1). The OK is disabled until a town is selected, so Enter does nothing
//!   before.
//!
//! *Not built:* the right button (the rows' 0x200/0xE, ignored), the hint of an item (none has
//! one), a computer's choice.

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::message::{self, Key, MessageBox, Outcome};
use crate::scrollbar::{self, Scrollbar};
use crate::ui::{Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};

/// The background (`TPGate.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 0;
/// The title (Town Portal's name).
pub const TITLE: u16 = 1;
/// The line under the picture (GENRLTXT 687).
pub const SUBTITLE: u16 = 2;
/// The caller's picture (`SpellScr.def` or `hallinfr.def`).
pub const PICTURE: u16 = 3;
/// The first row (rows 4 to 12).
pub const FIRST_ROW: u16 = 4;
/// The rows shown at once.
pub const ROWS: usize = 9;
/// The selection's frame (`TPGateS.pcx`).
pub const SELECTION: u16 = 13;
/// The bar.
pub const BAR: u16 = 14;
/// The OK (`iOkay.def`, Enter).
pub const OK: u16 = message::OK;
/// The Cancel (`iCancel.def`, Escape).
pub const CANCEL: u16 = message::CANCEL;

/// The dialog's place (0x5C1ADE: its own, whoever opens it).
pub const PLACE: [i32; 2] = [247, 65];
/// Its size (0x5C1AD5: 306 × 469); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [306, 469];
/// The rows' left edge and size (0x5C1DC4 on).
const ROW_X: i32 = 14;
const ROW_SIZE: [i32; 2] = [262, 20];
/// The first row's top and the rows' spacing.
const ROW_TOP: i32 = 155;
const ROW_STEP: i32 = 25;
/// The selection's frame above its row, and its height (0x5C20B8: 24 at 151).
const SELECTION_UP: i32 = 4;
const SELECTION_HEIGHT: i32 = 24;
/// The rows' colours: one that takes the hero, one that does not (0x5C26E8, 0x5C2737).
const TAKES: u32 = 1;
const TAKES_NOT: u32 = 2;
/// The bar's ticks: the towns less eight (0x5C27B2).
const TICKS_LESS: i32 = 8;

/// The dialog's assets and fonts (the layout's `[town_gate]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateLayout {
    /// The background (`TPGate.pcx`, 306 × 469).
    pub picture: String,
    /// The selection's frame (`TPGateS.pcx`, 262 × 24).
    pub selection: String,
    /// The title's font (`bigfont.fnt`).
    pub title_font: String,
    /// The line's and the rows' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// Town Portal's picture (`SpellScr.def`, its frame 9).
    pub spell: String,
    /// The Castle Gate's picture (`hallinfr.def`, its frame 22).
    pub building: String,
    /// The bar (0x5C21A6: (277, 120), 16 × 258, `OvButn2.def` and `sliderV.pcx`, a page of 9).
    pub bar: scrollbar::Look,
    /// The OK (`iOkay.def`).
    pub ok: String,
    /// The Cancel (`iCancel.def`).
    pub cancel: String,
}

/// Who opens the dialog: the create's argument (+0x78).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    /// Town Portal from Advanced (1): its picture the spell's; every town listed takes the hero.
    TownPortal,
    /// The town screen's Castle Gate (0): its picture the building's; a town takes the hero only
    /// with its own Castle Gate (building 22) built.
    CastleGate,
}

/// A town of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Town {
    /// Its name (the town's record's +0xC8).
    pub name: String,
    /// Whether it takes the hero (the row's test, 0x5C26B9: building 22 built or Town Portal's,
    /// and no visitor): colour 1 and a press chooses it; else colour 2 and none.
    pub takes: bool,
}

/// What the dialog lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gate {
    /// Its caller.
    pub caller: Caller,
    /// The title (Town Portal's name; the Castle Gate's JKTEXT 40).
    pub title: String,
    /// The line under the picture (GENRLTXT 687; the Castle Gate's JKTEXT 41).
    pub subtitle: String,
    /// The towns, in the caller's order (`town_gate_dialog_add` 0x5C2400: no sort).
    pub towns: Vec<Town>,
}

/// Row `row`'s place from the dialog's corner.
fn row_at(row: usize) -> [i32; 2] {
    let row = i32::try_from(row).unwrap_or(i32::MAX);
    [ROW_X, ROW_STEP.saturating_mul(row).saturating_add(ROW_TOP)]
}

/// Row `row`'s id (rows 0 to 8: items 4 to 12).
#[must_use]
pub fn row_id(row: usize) -> u16 {
    u16::try_from(row).map_or(u16::MAX, |row| FIRST_ROW.saturating_add(row))
}

/// The dialog at `place` ([`PLACE`]) laid out as the executable builds it (0x5C1AB0, the items in
/// its order), its background in the colours of `player` (the viewing player's). Its rows are
/// filled by [`Open`]; the bar is drawn by it too, its item here only takes the mouse.
#[must_use]
pub fn layout(layout: &GateLayout, gate: &Gate, (place, player): ([i32; 2], u8)) -> MessageBox {
    let mut items = Vec::new();
    let label = |id: u16, at: [i32; 2], size: [i32; 2], (font, colour): (&str, u32)| {
        Item::Label(Label {
            id,
            at,
            size,
            font: String::from(font),
            font_palette: layout.font_palette.clone(),
            colour,
            align: 1,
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
    let button = |id: u16, def: &str, at: [i32; 2]| {
        Item::Button(Button {
            id,
            def: String::from(def),
            at,
            size: [64, 30],
            frames: Frames::default(),
            hint: None,
            caption: None,
        })
    };
    items.push(picture(BACKGROUND, &layout.picture, [0, 0], SIZE));
    items.push(label(
        TITLE,
        [0, 15],
        [SIZE[0], 30],
        (&layout.title_font, 7),
    ));
    items.push(label(SUBTITLE, [14, 125], ROW_SIZE, (&layout.font, 1)));
    for row in 0..ROWS {
        items.push(label(
            row_id(row),
            row_at(row),
            ROW_SIZE,
            (&layout.font, TAKES),
        ));
    }
    items.push(picture(
        SELECTION,
        &layout.selection,
        [ROW_X, ROW_TOP - SELECTION_UP],
        [ROW_SIZE[0], SELECTION_HEIGHT],
    ));
    let (def, at, size, frame) = match gate.caller {
        Caller::TownPortal => (&layout.spell, [111, 44], [83, 61], 9),
        Caller::CastleGate => (&layout.building, [78, 40], [150, 70], 22),
    };
    items.push(Item::Def(Def {
        id: PICTURE,
        def: Some(def.clone()),
        at,
        size,
        frame,
        mirrored: false,
        group: 0,
        creature: false,
        frames_of: None,
        repeat: None,
    }));
    items.push(Item::Area(crate::ui::Area {
        id: BAR,
        at: layout.bar.at,
        size: layout.bar.size,
        hint: None,
    }));
    items.push(button(OK, &layout.ok, [15, 402]));
    items.push(button(CANCEL, &layout.cancel, [228, 402]));
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    shown.texts.insert(TITLE, gate.title.clone());
    shown.texts.insert(SUBTITLE, gate.subtitle.clone());
    MessageBox {
        dialog: Dialog {
            place,
            shadow: Some(SIZE),
            items,
        },
        shown,
    }
}

/// What an input did to the open dialog, for its host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// The OK clicked: the selected town's place in the caller's list (the window manager's
    /// +0x38 its game index, 0x5C288A).
    Ok(usize),
    /// The Cancel clicked (+0x38 −1).
    Cancel,
}

/// The town list open (the modal run of `town_gate_dialog_run` 0x5C2770 over its procedure
/// 0x5C2840): its window with its OK and Cancel, its bar, the rows it shows and the town
/// selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window and its buttons' state.
    pub window: message::Open,
    bar: Scrollbar,
    towns: Vec<Town>,
    /// The first town shown (+0x70).
    scroll: usize,
    /// The town selected (+0x74), none at the start.
    selected: Option<usize>,
    /// On another player's turn ([`Self::wait`]).
    waiting: bool,
}

impl Open {
    /// The dialog `window` ([`layout`]) open on `gate` with its bar's look `bar`, in the
    /// profile `bugs` (the bar's reports; the run, 0x5C2770): the bar's ticks the towns less eight, the selection's frame hidden, the rows
    /// drawn, the OK disabled.
    #[must_use]
    pub fn new(window: MessageBox, gate: &Gate, (bar, bugs): (scrollbar::Look, Bugs)) -> Self {
        let mut bar = Scrollbar::new(bar, bugs);
        let count = i32::try_from(gate.towns.len()).unwrap_or(i32::MAX);
        bar.reset(count.saturating_sub(TICKS_LESS));
        let mut open = Self {
            window: message::Open::new(window),
            bar,
            towns: gate.towns.clone(),
            scroll: 0,
            selected: None,
            waiting: false,
        };
        open.window.message.shown.states.insert(
            OK,
            State {
                disabled: true,
                ..State::default()
            },
        );
        open.rows();
        open
    }

    /// The dialog on another player's turn (E24 M7 T6e4, design-m8 §8.25:
    /// `town_gate_dialog_proc` 0x5C28F3, a human current player's alone): a row selects its town,
    /// the OK is never enabled.
    pub const fn wait(&mut self) {
        self.waiting = true;
    }

    /// The first town shown.
    #[must_use]
    pub const fn scroll(&self) -> usize {
        self.scroll
    }

    /// The town selected, none before a row's press.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The bar.
    #[must_use]
    pub const fn bar(&self) -> &Scrollbar {
        &self.bar
    }

    /// `point` on the screen from the dialog's corner.
    fn inside(&self, point: [i32; 2]) -> [i32; 2] {
        let [x, y] = self.window.message.dialog.place;
        [point[0].saturating_sub(x), point[1].saturating_sub(y)]
    }

    /// The selection's frame hidden, then each row drawn (`town_gate_dialog_row` 0x5C25B0 for
    /// rows 0 to 8): its town's name, hidden past the list's end; colour 1 for a town that takes
    /// the hero, the selected one's row under the selection's frame, moved there and shown;
    /// colour 2 for another.
    fn rows(&mut self) {
        let MessageBox { dialog, shown } = &mut self.window.message;
        shown.states.entry(SELECTION).or_default().hidden = true;
        for row in 0..ROWS {
            let id = row_id(row);
            let entry = self.scroll + row;
            let Some(town) = self.towns.get(entry) else {
                shown.states.entry(id).or_default().hidden = true;
                continue;
            };
            shown.states.entry(id).or_default().hidden = false;
            shown.texts.insert(id, town.name.clone());
            let colour = if town.takes { TAKES } else { TAKES_NOT };
            for item in &mut dialog.items {
                if let Item::Label(l) = item
                    && l.id == id
                {
                    l.colour = colour;
                }
            }
            if town.takes && self.selected == Some(entry) {
                shown.states.entry(SELECTION).or_default().hidden = false;
                let [x, y] = row_at(row);
                for item in &mut dialog.items {
                    if let Item::Picture(p) = item
                        && p.id == SELECTION
                    {
                        p.at = [x, y - SELECTION_UP];
                    }
                }
            }
        }
    }

    /// The row whose box holds `inside` (from the dialog's corner).
    fn row_at(inside: [i32; 2]) -> Option<usize> {
        (0..ROWS).find(|&row| {
            let [x, y] = row_at(row);
            (x..x + ROW_SIZE[0]).contains(&inside[0]) && (y..y + ROW_SIZE[1]).contains(&inside[1])
        })
    }

    /// The left button pressed at `point` (on the screen), the items in turn from the newest: on
    /// the OK or the Cancel the button down (a disabled one nothing); on the bar its press
    /// (`crate::scrollbar`: a value reported scrolls the rows, [`Self::scrolled`]); on a row of a
    /// town that takes the hero that town selected (the scroll plus the row), the OK enabled and
    /// the rows drawn again.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.window.holds_mouse() || self.bar.held() {
            return Answer::Nothing;
        }
        if self.window.message.dialog.button_at(point).is_some() {
            let outcome = self.window.press(point);
            return self.answer(outcome);
        }
        let inside = self.inside(point);
        if self.bar.contains(inside) {
            let value = self.bar.press(inside);
            self.scrolled(value);
            return Answer::Changed;
        }
        let Some(row) = Self::row_at(inside) else {
            return Answer::Nothing;
        };
        let entry = self.scroll + row;
        if !self.towns.get(entry).is_some_and(|t| t.takes) {
            return Answer::Nothing;
        }
        self.selected = Some(entry);
        self.window
            .message
            .shown
            .states
            .entry(OK)
            .or_default()
            .disabled = self.waiting;
        self.rows();
        Answer::Changed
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

    /// A key down giving `key` (`by` the key whose release clicks): Enter the OK (none while it
    /// is disabled) and Escape the Cancel.
    pub fn key(&mut self, key: Key, by: &str) -> Answer {
        let outcome = self.window.key(key, by);
        self.answer(outcome)
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let outcome = self.window.key_up(by);
        self.answer(outcome)
    }

    /// The dialog's draw list, its players' colours from `players`: its shadow and items, the
    /// bar (drawn last: it covers no other item).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        draws.extend(self.bar.draws(message.dialog.place));
        draws
    }

    /// What the dialog leaves on the screen at the Castle Gate's OK until the new town's load (E24
    /// M7 T6e4, recorded, `gate-jump`'s 900 to 1 049: only its shadow is restored; at a Cancel the
    /// town screen's refresh draws over it): the dialog without its shadow and its selection's
    /// frame, its buttons up.
    #[must_use]
    pub fn left(&self, players: &str) -> Vec<Draw> {
        let mut message = self.window.message.clone();
        message.dialog.shadow = None;
        message.shown.states.entry(SELECTION).or_default().hidden = true;
        for button in [OK, CANCEL] {
            message.shown.states.entry(button).or_default().pressed = false;
        }
        let mut draws = message.dialog.draws(&message.shown, players);
        draws.extend(self.bar.draws(message.dialog.place));
        draws
    }

    /// The bar's reported `value` (`town_gate_dialog_scrolled` 0x5C2980), if any: the first town
    /// shown, the rows drawn again.
    fn scrolled(&mut self, value: Option<i32>) {
        if let Some(value) = value {
            self.scroll = usize::try_from(value).unwrap_or(0);
            self.rows();
        }
    }

    /// The buttons' `outcome` as the host's answer: the OK's town selected, the Cancel's none.
    fn answer(&self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(OK) => self.selected.map_or(Answer::Cancel, Answer::Ok),
            Outcome::Closed(_) => Answer::Cancel,
        }
    }
}

#[cfg(test)]
mod tests;
