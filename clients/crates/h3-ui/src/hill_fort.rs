//! A Hill Fort's window (`hill_fort_dialog_create` 0x4E75F0, run by `hill_fort_dialog_run`
//! 0x4E7E90; E24 M6 T6e, `docs/epics/E24-design-m6.md` §6.41): the visiting hero's seven slots, each
//! stack with the price of its upgrade and its button, the prices' sum and All. [`layout`] builds
//! its items in the executable's order; [`Open`] is the window on the screen, each input answering
//! what its host does next ([`Answer`]); the facts it shows (the stacks, their prices and states,
//! the texts) are its host's.
//!
//! The original's rules:
//! - **The window** 652 × 348 without a shadow (its flags 2), centred ([`PLACE`]): `APhlftBk.pcx`
//!   in its own colours (the viewing player's go to the picture under OK, the newer of the two
//!   items 200: the original's profile, MCL-Q231; in the fixed one in the viewing player's, as every
//!   other window's of its kind), "Hill Fort" (the object's name) in `bigfont.fnt` colour 7, the hero's large
//!   portrait, the status line on `APhlftrt.pcx`, OK (`iOkay.def`, Escape and Enter) on
//!   `Box64x30.pcx`; for each slot the creature's portrait (`TwCrPort.def` frame creature + 2), its
//!   count in `Verd10B.fnt` under it, the gold's picture (`smalres.def`) with its text and a second
//!   resource's; the sum's seven resources; a button a slot (the keys 1 to 7) and All (A).
//! - **A row** (`hill_fort_rows` 0x4E7EB0): the gold's text is the price, GENRLTXT 345 "Free" (a
//!   level-1 creature's upgrade) or 346 "N/A" (no upgrade), its picture shown for each; the second
//!   resource the last of the other six the price has. An empty slot shows nothing but its button,
//!   disabled. **A second resource gone** (the stack upgraded) hides its picture and leaves its
//!   amount's text as it was (the original's profile, MCL-Q229: the item's text is not set again).
//! - **The buttons' DEFs** by the row's state ([`Standing`]): `aphlf1y`, `aphlf1g`, `aphlf1r`, All's
//!   `aphlf4y`, `aphlf4g`, `aphlf4r` by the whole's. A stack's button is never disabled: without an
//!   upgrade its click tells GENRLTXT 314 (All 316), without the price 315 (317) in an OK box.
//! - **A click** (`hill_fort_dialog_proc` 0x4E8850): a row's the stack's upgrade
//!   ([`Answer::Upgrade`]), All's every row's ([`Answer::All`]), then the rows again and the window
//!   drawn whole ([`Open::again`]); OK closes it.
//! - **The status line** (the procedure's type 4): the newest item under the mouse shown and not
//!   disabled ([`Open::hover`]), on entering another than the last: the portrait's "%s the %s" with
//!   the hero's class, All's GENRLTXT 433, a creature portrait's plural, a row's button's 319 with
//!   it, any other item's and none's (off the window) empty; the cursor the default one's frame 1
//!   over an item with a text, 0 elsewhere. The last item is kept when the window closes
//!   (`hill_fort_hovered` 0x67F184, the original's profile, MCL-Q230: the next window's first move
//!   onto it tells nothing).
//! - **A press** (`hill_fort_item_press` 0x4E8690), either button's, at the press: the hero's
//!   portrait its hint in a box (the left an OK, the right a popup held), a creature's portrait or
//!   its count (whose box reaches 50 below the portrait's) the creature's own dialog (the left
//!   modal, the right held); nothing else.
//! - **The press sample** ([`crate::press`]): the buttons' `button.wav` as each goes down.

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::input::{Did, Input};
use crate::message::MessageBox;
use crate::press::Samples;
use crate::ui::{Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State, Text};

/// The background (`APhlftBk.pcx`).
pub const BACKGROUND: u16 = 200;
/// The status line on its picture (`APhlftrt.pcx`).
pub const STATUS: u16 = 201;
/// The title (the object's name).
pub const TITLE: u16 = 202;
/// The hero's large portrait.
pub const PORTRAIT: u16 = 203;
/// All (`aphlf4*.def`, A).
pub const ALL: u16 = 204;
/// Slot `i`'s creature's portrait is `CREATURES + i`.
pub const CREATURES: u16 = 205;
/// Slot `i`'s count.
pub const COUNTS: u16 = 212;
/// Slot `i`'s gold's picture.
pub const GOLD_ICONS: u16 = 219;
/// Slot `i`'s gold's text (the price, "Free" or "N/A").
pub const GOLD: u16 = 226;
/// Slot `i`'s second resource's picture.
pub const SECOND_ICONS: u16 = 233;
/// Slot `i`'s second resource's amount.
pub const SECOND: u16 = 240;
/// Resource `r`'s picture in the sum.
pub const SUM_ICONS: u16 = 247;
/// Resource `r`'s amount in the sum.
pub const SUM: u16 = 254;
/// Slot `i`'s button (`aphlf1*.def`, the keys 1 to 7).
pub const ROWS: u16 = 261;
/// OK (`iOkay.def`, Escape and Enter).
pub const OK: u16 = 0x7802;
/// OK's box (`Box64x30.pcx`: the executable's a second 200, ours distinct).
pub const OK_BOX: u16 = 0xF000;

/// The window's place (`dialog_place` 0x5FF240 with −1, −1: centred).
pub const PLACE: [i32; 2] = [74, 126];
/// Its size (0x4E7615); no shadow (its flags 2).
pub const SIZE: [i32; 2] = [652, 348];
/// The slots of an army.
pub const SLOTS: usize = 7;
/// The resources (wood, mercury, ore, sulfur, crystal, gems, gold).
pub const RESOURCES: usize = 7;
/// Gold (its frame in `smalres.def` too).
pub const GOLD_RESOURCE: u8 = 6;
/// A slot's column's first place and its step (0x4E7950, 0x4E7B77).
const COLUMNS: [i32; 2] = [104, 76];
/// The counts' height above the portraits' feet: `Calli10R.fnt`'s, 17 (0x4E795A: the font at
/// 0x698A14, though the counts are written in `Verd10B.fnt`).
const COUNT_AT: i32 = 124 - 17;
/// A creature's frame in `TwCrPort.def` is its number and this.
const PORTRAIT_FRAMES: u32 = 2;

/// The window's assets and fonts (the layout's `[hill_fort]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HillFortLayout {
    /// The background (`APhlftBk.pcx`).
    pub background: String,
    /// The status line's picture (`APhlftrt.pcx`).
    pub status: String,
    /// The title's font (`bigfont.fnt`).
    pub title_font: String,
    /// The counts' font (`Verd10B.fnt`).
    pub count_font: String,
    /// The other texts' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The creatures' portraits (`TwCrPort.def`).
    pub creatures: String,
    /// The resources' small pictures (`smalres.def`).
    pub resources: String,
    /// OK's box (`Box64x30.pcx`).
    pub ok_box: String,
    /// OK (`iOkay.def`).
    pub ok: String,
    /// The rows' buttons by state (0x63EB34: `aphlf1y.def`, `aphlf1g.def`, `aphlf1r.def`).
    pub rows: [String; 3],
    /// All's by the whole's state (0x63EB40: `aphlf4y.def`, `aphlf4g.def`, `aphlf4r.def`).
    pub all: [String; 3],
}

/// A row's or the whole's state against the treasury (the dialog's +0x98 of a row, +0x298).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// 0: no upgrade.
    NoUpgrade,
    /// 1: the treasury pays the price.
    Affordable,
    /// 2: it does not.
    TooDear,
}

/// What a row's gold's text and second resource show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Price {
    /// No upgrade ("N/A").
    None,
    /// An upgrade without a price ("Free": a level-1 creature's).
    Free,
    /// The gold, and the last of the other resources the price has (its number and amount).
    Costs {
        /// The gold.
        gold: u32,
        /// The second resource.
        second: Option<(u8, u32)>,
    },
}

/// A stack's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The creature's original number (its portrait's frame).
    pub creature: u16,
    /// The stack's count.
    pub count: u32,
    /// Its upgrade's price.
    pub price: Price,
    /// Its state.
    pub standing: Standing,
    /// The creature's plural (its portrait's hint).
    pub plural: String,
    /// Its button's hint (GENRLTXT 319 with the plural).
    pub upgrade: String,
}

/// What the window shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HillFort {
    /// The hero's large portrait.
    pub portrait: String,
    /// The army's rows by slot.
    pub rows: [Option<Row>; SLOTS],
    /// The rows' prices summed by resource.
    pub sum: [u32; RESOURCES],
    /// The whole's state.
    pub standing: Standing,
}

/// The window's texts but the rows'.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    /// The title (the object's name).
    pub title: String,
    /// A free upgrade's (GENRLTXT 345).
    pub free: String,
    /// No upgrade's (346).
    pub none: String,
    /// The hero's portrait's hint and box (16 with its name and class).
    pub hero: String,
    /// All's hint (433).
    pub all: String,
    /// A row's click without an upgrade (314) and without the price (315).
    pub row_told: [String; 2],
    /// All's click without an upgrade (316) and without the price (317).
    pub all_told: [String; 2],
}

/// The id of slot `slot`'s item of the family starting at `family`.
fn of_slot(family: u16, slot: usize) -> u16 {
    family.saturating_add(u16::try_from(slot).unwrap_or(0))
}

/// The slot of item `id` of the family starting at `family`.
fn slot_of(family: u16, id: u16) -> Option<usize> {
    id.checked_sub(family)
        .map(usize::from)
        .filter(|s| *s < SLOTS)
}

/// The window at `place` ([`PLACE`]) laid out as the executable builds it (0x4E75F0, the items in
/// its order) with the rows `fort` gives (`hill_fort_rows` 0x4E7EB0 before the first frame), in the
/// colours of `player` (the viewing player's): OK's box alone in the original's profile, the
/// background too in the fixed one (`bugs`, MCL-Q231).
#[must_use]
pub fn layout(
    layout: &HillFortLayout,
    fort: &HillFort,
    texts: &Texts,
    (place, player): ([i32; 2], u8),
    bugs: Bugs,
) -> MessageBox {
    let label =
        |id: u16, (at, size): ([i32; 2], [i32; 2]), font: &str, (colour, align): (u32, u32)| {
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
    let def = |id: u16, def: &str, (at, size): ([i32; 2], [i32; 2]), frame: u32| {
        Item::Def(Def {
            id,
            def: Some(String::from(def)),
            at,
            size,
            frame,
            mirrored: false,
            group: 0,
            creature: false,
            frames_of: None,
            repeat: None,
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
    let columns = || (0..SLOTS).zip((0..).map(|k: i32| COLUMNS[0] + COLUMNS[1] * k));
    let right = (1, 2);
    let mut items = alloc::vec![
        picture(BACKGROUND, &layout.background, [0, 0], SIZE),
        label(TITLE, ([0, 20], SIZE), &layout.title_font, (7, 1)),
        picture(PORTRAIT, &fort.portrait, [30, 60], [58, 64]),
        Item::Text(Text {
            id: STATUS,
            picture: layout.status.clone(),
            at: [7, 322],
            size: [637, 19],
            font: layout.font.clone(),
            font_palette: layout.font_palette.clone(),
            colour: 1,
            align: 1,
            hint: None,
        }),
        picture(OK_BOX, &layout.ok_box, [293, 274], [66, 32]),
        button(OK, &layout.ok, [294, 275], [64, 30]),
    ];
    let gold = u32::from(GOLD_RESOURCE);
    for (s, x) in columns() {
        let (first, second) = (([x, 128], [62, 18]), ([x, 148], [62, 18]));
        items.extend([
            def(
                of_slot(CREATURES, s),
                &layout.creatures,
                ([x + 3, 60], [58, 64]),
                0,
            ),
            label(
                of_slot(COUNTS, s),
                ([x + 3, COUNT_AT], [58, 64]),
                &layout.count_font,
                right,
            ),
            def(of_slot(GOLD_ICONS, s), &layout.resources, first, gold),
            label(of_slot(GOLD, s), first, &layout.font, right),
            def(of_slot(SECOND_ICONS, s), &layout.resources, second, gold),
            label(of_slot(SECOND, s), second, &layout.font, right),
        ]);
    }
    for ((r, x), frame) in columns().zip(0..) {
        let at = ([x, 237], [62, 20]);
        items.extend([
            def(of_slot(SUM_ICONS, r), &layout.resources, at, frame),
            label(of_slot(SUM, r), at, &layout.font, right),
        ]);
    }
    // A slot's button as the constructor builds it: the third DEF, an empty slot's for good.
    items.extend(
        columns().map(|(s, x)| button(of_slot(ROWS, s), &layout.rows[2], [x + 3, 171], [58, 29])),
    );
    items.push(button(ALL, &layout.all[0], [30, 232], [58, 29]));
    let mut shown = Shown::default();
    shown.players.insert(OK_BOX, player);
    if bugs == Bugs::Fixed {
        shown.players.insert(BACKGROUND, player);
    }
    shown.texts.insert(TITLE, texts.title.clone());
    shown.texts.insert(STATUS, String::new());
    let mut window = MessageBox {
        dialog: Dialog {
            place,
            shadow: None,
            items,
        },
        shown,
    };
    rows_shown(layout, fort, texts, &mut window.shown);
    window
}

/// What `fort`'s rows, sum and buttons show (`hill_fort_rows` 0x4E7EB0's messages to the items),
/// written into `shown`: a row's second amount not set again when its price has none (0x4E81BC:
/// only its picture hidden), an empty slot's texts not written.
fn rows_shown(layout: &HillFortLayout, fort: &HillFort, texts: &Texts, shown: &mut Shown) {
    let hide = |shown: &mut Shown, id: u16, hidden: bool| {
        let state = shown.state(id);
        shown.states.insert(id, State { hidden, ..state });
    };
    for (s, row) in fort.rows.iter().enumerate() {
        let id = |family: u16| of_slot(family, s);
        let empty = row.is_none();
        for family in [CREATURES, COUNTS, GOLD_ICONS] {
            hide(shown, id(family), empty);
        }
        let state = shown.state(id(ROWS));
        shown.states.insert(
            id(ROWS),
            State {
                disabled: empty,
                ..state
            },
        );
        let Some(row) = row else {
            hide(shown, id(SECOND_ICONS), true);
            continue;
        };
        let (gold, second) = match row.price {
            Price::None => (texts.none.clone(), None),
            Price::Free => (texts.free.clone(), None),
            Price::Costs { gold, second } => (alloc::format!("{gold}"), second),
        };
        shown
            .frames
            .insert(id(CREATURES), u32::from(row.creature) + PORTRAIT_FRAMES);
        shown
            .texts
            .insert(id(COUNTS), alloc::format!("{}", row.count));
        shown.texts.insert(id(GOLD), gold);
        hide(shown, id(SECOND_ICONS), second.is_none());
        if let Some((resource, amount)) = second {
            shown.frames.insert(id(SECOND_ICONS), u32::from(resource));
            shown.texts.insert(id(SECOND), alloc::format!("{amount}"));
        }
        shown
            .defs
            .insert(id(ROWS), layout.rows[row.standing as usize].clone());
    }
    for (r, &amount) in fort.sum.iter().enumerate() {
        hide(shown, of_slot(SUM_ICONS, r), amount == 0);
        let text = if amount == 0 {
            String::new()
        } else {
            alloc::format!("{amount}")
        };
        shown.texts.insert(of_slot(SUM, r), text);
    }
    shown
        .defs
        .insert(ALL, layout.all[fort.standing as usize].clone());
}

/// What an input did to the open window, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// This text in a box of style 1 (an OK, no picture, centred) over the window: a click's
    /// without an upgrade or its price, the hero's portrait's left press.
    Told(String),
    /// This text in a popup held while the right button is (style 4): the hero's portrait's.
    Popup(String),
    /// The creature's own dialog of slot `slot`'s stack over the window
    /// (`creature_type_dialog_create` 0x5F4210, centred): the left press's modal, the right one's
    /// held while the button is.
    Creature {
        /// The slot.
        slot: usize,
        /// The right button's.
        held: bool,
    },
    /// Slot `slot`'s button clicked, its upgrade affordable: the host has it upgraded and paid,
    /// then gives the rows again ([`Open::again`]).
    Upgrade(usize),
    /// All clicked, the whole affordable: likewise.
    All,
    /// OK clicked: the window closed.
    Leave,
}

/// The window open (its modal loop with `hill_fort_dialog_proc` 0x4E8850): what it shows, its
/// buttons' input, the item the mouse last entered, the cursor's frame it set and its buttons'
/// press samples not taken yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window as it shows.
    pub window: MessageBox,
    layout: HillFortLayout,
    fort: HillFort,
    texts: Texts,
    input: Input,
    /// The item last entered (`hill_fort_hovered` 0x67F184, −1 none: off the window).
    hovered: Option<u16>,
    /// The default cursor's frame the last item entered set, none before one.
    cursor: Option<u32>,
    /// The profile: whether an upgraded row's second amount stays without its picture (the
    /// original's, MCL-Q229) or goes with it (the fixed one's).
    bugs: Bugs,
    samples: Samples,
}

impl Open {
    /// The window of `fort` with `texts` laid out ([`layout`]) and open at `place` in the colours
    /// of `player`, `hovered` the item the last window left entered (none for a first one; the
    /// fixed profile starts with none whatever it was: MCL-Q230), in the profile `bugs`.
    #[must_use]
    pub fn new(
        laid: &HillFortLayout,
        (fort, texts): (&HillFort, &Texts),
        at: ([i32; 2], u8),
        (hovered, bugs): (Option<u16>, Bugs),
    ) -> Self {
        Self {
            window: layout(laid, fort, texts, at, bugs),
            layout: laid.clone(),
            fort: fort.clone(),
            texts: texts.clone(),
            input: Input::default(),
            hovered: hovered.filter(|_| bugs == Bugs::Original),
            cursor: None,
            bugs,
            samples: Samples::default(),
        }
    }

    /// The press samples its buttons started since they were last taken ([`crate::press`]: a
    /// row's, All's and OK's as each goes down; none for an empty slot's), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// What it shows now.
    #[must_use]
    pub const fn fort(&self) -> &HillFort {
        &self.fort
    }

    /// The item the mouse last entered (kept at the close: the next window's `hovered`).
    #[must_use]
    pub const fn hovered(&self) -> Option<u16> {
        self.hovered
    }

    /// The default cursor's frame it set (`mouse_set_cursor` 0x50CCA0 with the type 0: 1 over an
    /// item with a text, 0 elsewhere), none before the mouse entered an item (the arrow as the
    /// visit set it).
    #[must_use]
    pub const fn cursor(&self) -> Option<u32> {
        self.cursor
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.window
            .shown
            .texts
            .get(&STATUS)
            .map_or("", String::as_str)
    }

    /// The window's rows again (`hill_fort_rows` after a click: the host's facts after the
    /// upgrade), drawn whole.
    pub fn again(&mut self, fort: &HillFort) {
        self.fort = fort.clone();
        if self.bugs == Bugs::Fixed {
            for s in 0..SLOTS {
                self.window
                    .shown
                    .texts
                    .insert(of_slot(SECOND, s), String::new());
            }
        }
        rows_shown(&self.layout, fort, &self.texts, &mut self.window.shown);
    }

    /// The newest item whose box holds `point` (on the screen), shown and not disabled
    /// (`dialog_item_at` 0x5FF3E0), none off the window.
    fn under(&self, point: [i32; 2]) -> Option<u16> {
        let dialog = &self.window.dialog;
        let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
        let held = |item: &&Item| {
            let state = self.window.shown.state(item.id());
            !state.hidden
                && !state.disabled
                && item.area().is_some_and(|([left, top], [w, h])| {
                    (left..left.saturating_add(w)).contains(&x)
                        && (top..top.saturating_add(h)).contains(&y)
                })
        };
        dialog.items.iter().rev().find(held).map(Item::id)
    }

    /// Slot `slot`'s row.
    fn row(&self, slot: usize) -> Option<&Row> {
        self.fort.rows.get(slot).and_then(Option::as_ref)
    }

    /// Item `id`'s text for the status line (0x4E89C4's cases), none for an item without a case.
    fn hint(&self, id: u16) -> Option<&str> {
        match id {
            PORTRAIT => return Some(&self.texts.hero),
            ALL => return Some(&self.texts.all),
            _ => {}
        }
        let row = |family: u16| slot_of(family, id).and_then(|s| self.row(s));
        row(CREATURES)
            .map(|r| r.plural.as_str())
            .or_else(|| row(ROWS).map(|r| r.upgrade.as_str()))
    }

    /// The mouse moved to `point`: on entering another item than the last (or leaving the
    /// window), its text into the status line, empty without one, and the cursor's frame; nothing
    /// while the mouse holds a button (its own loop). Whether the line was written.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.input.holds_button() {
            return false;
        }
        let entered = self.under(point);
        if self.hovered == entered {
            return false;
        }
        self.hovered = entered;
        let text = entered.and_then(|id| self.hint(id)).map(String::from);
        self.cursor = Some(u32::from(text.is_some()));
        self.window
            .shown
            .texts
            .insert(STATUS, text.unwrap_or_default());
        true
    }

    /// What a press of either button on an item but a button's tells (`hill_fort_item_press`
    /// 0x4E8690): the hero's portrait its box, a creature's portrait or its count the creature's
    /// dialog; `held` the right button's.
    fn told(&self, id: u16, held: bool) -> Answer {
        if id == PORTRAIT {
            let text = self.texts.hero.clone();
            return if held {
                Answer::Popup(text)
            } else {
                Answer::Told(text)
            };
        }
        slot_of(CREATURES, id)
            .or_else(|| slot_of(COUNTS, id))
            .map_or(Answer::Nothing, |slot| Answer::Creature { slot, held })
    }

    /// The left button pressed at `point`: the hero's or a creature's at the press, a button
    /// there goes down.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.input.held().is_some() {
            return Answer::Nothing;
        }
        let Some(id) = self.under(point) else {
            return Answer::Nothing;
        };
        if !matches!(id, OK | ALL) && slot_of(ROWS, id).is_none() {
            return self.told(id, false);
        }
        let did = self
            .input
            .press(&self.window.dialog, &mut self.window.shown, point);
        self.took(&did)
    }

    /// The shared input's `did` as the window's answer (changed or nothing), its press sample
    /// kept.
    fn took(&mut self, did: &Did) -> Answer {
        self.samples.did(did);
        Self::changed(did.changed)
    }

    /// The mouse moved to `point`: the button it holds follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        let did = self
            .input
            .moved(&self.window.dialog, &mut self.window.shown, point);
        self.took(&did)
    }

    /// The left button released: the button held clicks when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        let did = self.input.release(&mut self.window.shown);
        self.clicked(&did)
    }

    /// The right button pressed at `point` (none while the mouse holds a button: its own loop
    /// drops it): the hero's popup, a creature's dialog, held.
    #[must_use]
    pub fn right_press(&self, point: [i32; 2]) -> Answer {
        if self.input.holds_button() {
            return Answer::Nothing;
        }
        self.under(point)
            .map_or(Answer::Nothing, |id| self.told(id, true))
    }

    /// The right button released: a button the mouse holds is released as by the left one.
    pub fn right_release(&mut self) -> Answer {
        let did = self.input.right_release(&mut self.window.shown);
        self.clicked(&did)
    }

    /// A key down by the original's scan code (`by` the key whose release clicks): Escape and
    /// Enter OK, 1 to 7 the slots' buttons (an empty slot's nothing), A All.
    pub fn key(&mut self, code: u8, by: &str) -> Answer {
        use crate::edit::{ESCAPE, RETURN};
        if self.input.held().is_some() {
            return Answer::Nothing;
        }
        let id = match code {
            ESCAPE | RETURN => OK,
            ALL_KEY => ALL,
            _ => match code.checked_sub(FIRST_KEY).map(usize::from) {
                Some(slot) if self.row(slot).is_some() => of_slot(ROWS, slot),
                _ => return Answer::Nothing,
            },
        };
        let did = self.input.key(&mut self.window.shown, id, by);
        self.took(&did)
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let did = self.input.key_up(&mut self.window.shown, by);
        self.clicked(&did)
    }

    /// Lets what the key `by` holds go without its click (a release a popup took: CLT-Q39 (b)).
    pub fn let_go(&mut self, by: &str) -> Answer {
        let did = self.input.let_go(&mut self.window.shown, Some(by));
        Self::changed(did.changed)
    }

    const fn changed(changed: bool) -> Answer {
        if changed {
            Answer::Changed
        } else {
            Answer::Nothing
        }
    }

    /// A button's click by the shared input's `did` (0x4E8889): OK the close, All and a row's by
    /// their states.
    fn clicked(&self, did: &Did) -> Answer {
        let by = |standing: Standing, [none, dear]: &[String; 2], upgrade: Answer| match standing {
            Standing::NoUpgrade => Answer::Told(none.clone()),
            Standing::Affordable => upgrade,
            Standing::TooDear => Answer::Told(dear.clone()),
        };
        match did.clicked {
            None => Self::changed(did.changed),
            Some(OK) => Answer::Leave,
            Some(ALL) => by(self.fort.standing, &self.texts.all_told, Answer::All),
            Some(id) => slot_of(ROWS, id)
                .and_then(|s| self.row(s).map(|r| (s, r.standing)))
                .map_or(Answer::Changed, |(slot, standing)| {
                    by(standing, &self.texts.row_told, Answer::Upgrade(slot))
                }),
        }
    }

    /// The draw list, in `players`' colours.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        self.window.dialog.draws(&self.window.shown, players)
    }
}

/// The scan code of the first slot's key (1; the others follow it: 0x4E7C57).
pub const FIRST_KEY: u8 = 2;
/// The scan code of All's key (A: 0x4E7D37).
pub const ALL_KEY: u8 = 0x1E;

#[cfg(test)]
mod tests;
