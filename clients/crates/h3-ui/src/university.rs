//! A University's dialog (`university_dialog` 0x5EF500, run by `university_dialog_run` 0x5F0A20;
//! E24 M6 T6b, `docs/epics/E24-design-m6.md` §6.32): the four skills a hero may learn at Basic, each
//! for its price, and the purchase's page of the one chosen. One dialog for both callers of the
//! original's: a University's visit on the map (`visit_object` 0x4AA526, the flag 0, centred) and a
//! Conflux's Magic University on the town screen (`town_university_open` 0x5D2DA0, the flag 1, at
//! its own place). [`layout`] builds its items in the executable's order; [`Open`] is the dialog on
//! the screen, each input answering what its host does next ([`Answer`]); the facts it shows
//! (the skills and their states, the price, the payer's gold) are its host's.
//!
//! The original's rules:
//! - **The window** 465 × 388 with a shadow (the flags 0x12): the map's at [`PLACE`] (centred,
//!   `dialog_place` 0x5FF240 with −1, −1), the town's at [`TOWN_PLACE`]. **Two pages** of items
//!   (the whole list +0x30, the pages' +0xD8 and +0xE8): a page hidden takes no mouse and no key.
//!   The skills' page ([`skills_page`]): `univers1.pcx` in the viewing player's colours, the title
//!   (GENRLTXT 603) in `medfont.fnt` colour 7, the building's picture (the map's `univbldg.pcx`,
//!   the town's `hallelem.def` frame 21), the clerk's words (604), for each slot the skill's icon
//!   (`SecSkill.def` frame (skill + 1) × 3), its name bar and its level bar (`Univcolr.def`: frame
//!   0 known, 1 learnable, 2 refused) with the skill's name and "Basic" over them, OK
//!   (`iOkay.def`, Escape and Enter) on its box. The purchase's page ([`PURCHASE_PAGE`]):
//!   `univers2.pcx` in its own colours, the chosen skill's name, icon and "Basic", the tuition
//!   (609), gold's picture and the price, Buy (`iBuy30.def`, no hotkey) and Cancel (`iCancel.def`,
//!   Escape) on their boxes. The status line (item 126) always.
//! - **A slot's state** (`university_slot_state` 0x5F0790): known, refused (the class's weight 0,
//!   eight skills) or learnable; its icon's hint the state's text (605, 606, 607, 608).
//! - **The hover** (the items' own, `dialog_item_message` type 4; `university_dialog_hint`
//!   0x5F0DC0): the newest item shown whose box holds the point (a disabled button passing it on)
//!   names its hint (none: empty) into the status line on entering another item, the dialog drawn
//!   again whole; off every item nothing.
//! - **An icon's left press** (`university_skill_item_click` 0x5EF490, at the press): a refused
//!   slot's text in an OK box over the dialog; a learnable one the purchase's page, Buy disabled
//!   unless the payer holds the price; the status line kept. The purchase's own icon nothing.
//! - **Buy** (`university_learn` 0x5F0F60) the skill learnt and paid, then the skills' page with
//!   the slots again; **Cancel** (`university_cancel` 0x5F0E00) the skills' page; **OK**
//!   (`university_ok` 0x5F0EF0) closes it.
//! - **The right button:** an icon's skill's Basic description, OK's, Cancel's and (disabled too)
//!   Buy's help (Buy's with the skill's picture), gold's description, each held in a popup.
//! - **The press sample** (E24 M7 T8b, [`crate::press`]): OK's, Buy's and Cancel's `button.wav`
//!   as each goes down (the mouse's press, the mouse back over the button it holds, the key's
//!   down); none for a disabled Buy, none for an icon's press (a DEF picture, not a button).

use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

use crate::input::{Did, Input};
use crate::message::{Key, MessageBox};
use crate::press::Samples;
use crate::ui::{Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};

/// The skills' page's background (`univers1.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 100;
/// The title (GENRLTXT 603).
pub const TITLE: u16 = 101;
/// The building's picture (the flag's: `univbldg.pcx` or `hallelem.def` frame 21).
pub const BUILDING: u16 = 102;
/// The clerk's words (GENRLTXT 604).
pub const CLERK: u16 = 103;
/// Slot `i`'s icon is `ICONS + 3i`, its name bar one more, its level bar two more.
pub const ICONS: u16 = 104;
/// OK (`iOkay.def`, Escape and Enter).
pub const OK: u16 = 116;
/// The purchase's background (`univers2.pcx`).
pub const PURCHASE: u16 = 117;
/// The chosen skill's name.
pub const NAME: u16 = 118;
/// The chosen skill's icon.
pub const ICON: u16 = 119;
/// The chosen skill's level ("Basic").
pub const LEVEL: u16 = 120;
/// The tuition (GENRLTXT 609).
pub const TUITION: u16 = 121;
/// Gold's picture (`resource.def` frame 6).
pub const GOLD: u16 = 122;
/// The price.
pub const PRICE: u16 = 123;
/// Buy (`iBuy30.def`).
pub const BUY: u16 = 124;
/// Cancel (`iCancel.def`, Escape).
pub const CANCEL: u16 = 125;
/// The status line.
pub const STATUS: u16 = 126;
/// Slot `i`'s name over its name bar is `NAMES + i`, its "Basic" `NAMES + 4 + i` (the
/// executable's −1: ours distinct, so that each keeps its text).
pub const NAMES: u16 = 0xF000;
/// OK's box, Buy's and Cancel's (`box64x30.pcx`, `box64x32.pcx`: the executable's −1).
pub const BOXES: u16 = 0xF008;

/// The map's place (`dialog_place` 0x5FF240 with −1, −1: centred).
pub const PLACE: [i32; 2] = [167, 106];
/// The town's place (0x5EF583: the dialog's own, `town_university_open` runs it so).
pub const TOWN_PLACE: [i32; 2] = [135, 206];
/// Its size (0x5EF591); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [465, 388];
/// The skills at most (the dialog's four slots).
pub const SLOTS: usize = 4;
/// The icons' places (`university_slot_icons` 0x643B80).
const ICON_AT: [[i32; 2]; SLOTS] = [[54, 234], [158, 234], [261, 234], [365, 234]];
/// The name bars' places (`university_slot_bars` 0x643B60); the level bars 70 below.
const BAR_AT: [[i32; 2]; SLOTS] = [[26, 212], [130, 212], [234, 212], [338, 212]];
/// The level bars below the name bars (0x5EF95D).
const LEVEL_BELOW: i32 = 70;
/// Gold's frame in `resource.def` (0x5EFED1).
const GOLD_FRAME: u32 = 6;
/// The town's building's frame in `hallelem.def` (0x5EF6D5).
pub const TOWN_FRAME: u32 = 21;

/// The dialog's assets and fonts (the layout's `[university]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UniversityLayout {
    /// The skills' page's background (`univers1.pcx`).
    pub background: String,
    /// The purchase's background (`univers2.pcx`).
    pub purchase: String,
    /// The map's building (`univbldg.pcx`).
    pub building: String,
    /// The town's building (`hallelem.def`, frame [`TOWN_FRAME`]).
    pub town_building: String,
    /// The title's font (`medfont.fnt`).
    pub title_font: String,
    /// The other texts' font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The skills' icons (`SecSkill.def`).
    pub skills: String,
    /// The slots' bars (`Univcolr.def`).
    pub bars: String,
    /// The resources' pictures (`resource.def`).
    pub resources: String,
    /// OK's box (`box64x30.pcx`).
    pub ok_box: String,
    /// Buy's and Cancel's boxes (`box64x32.pcx`).
    pub buy_box: String,
    /// OK (`iOkay.def`).
    pub ok: String,
    /// Buy (`iBuy30.def`).
    pub buy: String,
    /// Cancel (`iCancel.def`).
    pub cancel: String,
    /// The skills' pictures of Buy's right press (`secsk82.def`: `message_box`'s type 20).
    pub pictures: String,
}

/// A slot's state for the hero (`university_slot_state` 0x5F0790): its bars' frame and its
/// icon's hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    /// The hero knows the skill (GENRLTXT 605; the bars' frame 0).
    Known,
    /// The hero's class weighs the skill 0 (606; frame 2).
    Barred,
    /// The hero has eight skills (607; frame 2).
    NoRoom,
    /// Learnable (608 with the price; frame 1).
    Open,
}

impl Slot {
    /// The bars' frame (`Univcolr.def`).
    #[must_use]
    pub const fn frame(self) -> u32 {
        match self {
            Self::Known => 0,
            Self::Open => 1,
            Self::Barred | Self::NoRoom => 2,
        }
    }
}

/// A skill the dialog sells, with its texts (its host's, formatted: Basic, the name, the price).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    /// The original's number of the skill (its icon's frame).
    pub number: u16,
    /// Its slot's state for the hero.
    pub slot: Slot,
    /// Its name.
    pub name: String,
    /// Its Basic description (an icon's right press).
    pub description: String,
    /// Its cost (GENRLTXT 608: its learnable icon's hint).
    pub cost: String,
    /// Its tuition (609: the purchase's text).
    pub tuition: String,
    /// Buy's hint (610).
    pub purchase: String,
    /// Buy's right press (Help.txt 633's right text).
    pub learn: String,
}

impl Skill {
    /// Its icon's frame in `SecSkill.def` (0x5F09AE: the skill at Basic).
    #[must_use]
    pub fn icon(&self) -> u32 {
        u32::from(self.number).saturating_add(1).saturating_mul(3)
    }
}

/// What the dialog shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct University {
    /// The skills, in the draw's order (at most [`SLOTS`]).
    pub skills: Vec<Skill>,
    /// The price in gold (the original's 2 000).
    pub price: u32,
    /// The payer's gold (the hero's owner's: Buy enabled at the price).
    pub gold: u32,
    /// A town's (the flag 1: the Conflux's building's picture).
    pub town: bool,
}

/// The dialog's texts but the skills'.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    /// The title (GENRLTXT 603).
    pub title: String,
    /// The clerk's words (604).
    pub clerk: String,
    /// A known skill's (605).
    pub known: String,
    /// A skill the class cannot learn (606).
    pub barred: String,
    /// No room for another skill (607).
    pub no_room: String,
    /// The level's name ("Basic", `skill_level_names`' first).
    pub level: String,
    /// The price as the executable writes it (`%d`).
    pub price: String,
    /// OK's hint and right press (Help.txt 632).
    pub ok: [String; 2],
    /// Cancel's hint and right press (Help.txt 631).
    pub cancel: [String; 2],
    /// Gold's hint and right press (GENRLTXT 626, 243).
    pub gold: [String; 2],
}

/// The ids of the skills' page with `skills` slots (its items in the executable's order).
#[must_use]
pub fn skills_page(skills: usize) -> Vec<u16> {
    let mut ids = alloc::vec![BACKGROUND, TITLE, BUILDING, CLERK];
    for i in 0..skills.min(SLOTS) {
        let k = u16::try_from(i).unwrap_or(0);
        ids.extend([
            ICONS + 3 * k,
            ICONS + 3 * k + 1,
            ICONS + 3 * k + 2,
            NAMES + k,
        ]);
        ids.push(NAMES + 4 + k);
    }
    ids.extend([BOXES, OK]);
    ids
}

/// The ids of the purchase's page.
pub const PURCHASE_PAGE: [u16; 11] = [
    PURCHASE,
    NAME,
    ICON,
    LEVEL,
    TUITION,
    GOLD,
    PRICE,
    BOXES + 1,
    BUY,
    BOXES + 2,
    CANCEL,
];

/// The dialog at `place` ([`PLACE`], [`TOWN_PLACE`]) laid out as the executable builds it
/// (0x5EF500, the items in its order), the skills' page shown, its background in the colours of
/// `player` (the viewing player's).
#[must_use]
pub fn layout(
    layout: &UniversityLayout,
    university: &University,
    texts: &Texts,
    (place, player): ([i32; 2], u8),
) -> MessageBox {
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
    let def = |id: u16, def: &str, at: [i32; 2], size: [i32; 2], frame: u32| {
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
    let small = (layout.font.as_str(), 1);
    let mut items = alloc::vec![
        picture(BACKGROUND, &layout.background, [0, 0], SIZE),
        label(TITLE, [21, 16], [422, 20], (&layout.title_font, 7)),
        if university.town {
            def(
                BUILDING,
                &layout.town_building,
                [157, 41],
                [150, 70],
                TOWN_FRAME,
            )
        } else {
            picture(BUILDING, &layout.building, [175, 36], [114, 80])
        },
        label(CLERK, [27, 129], [410, 70], small),
    ];
    let mut shown = Shown::default();
    for ((k, skill), (icon, bar)) in (0_u16..)
        .zip(&university.skills)
        .zip(ICON_AT.iter().zip(BAR_AT))
    {
        let [x, y] = bar;
        let below = [x, y.saturating_add(LEVEL_BELOW)];
        let icon_id = ICONS + 3 * k;
        items.extend([
            def(icon_id, &layout.skills, *icon, [44, 44], skill.icon()),
            def(
                icon_id + 1,
                &layout.bars,
                bar,
                [100, 18],
                skill.slot.frame(),
            ),
            def(
                icon_id + 2,
                &layout.bars,
                below,
                [100, 18],
                skill.slot.frame(),
            ),
            label(NAMES + k, bar, [100, 18], small),
            label(NAMES + 4 + k, below, [100, 18], small),
        ]);
        shown.texts.insert(NAMES + k, skill.name.clone());
        shown.texts.insert(NAMES + 4 + k, texts.level.clone());
    }
    items.extend([
        picture(BOXES, &layout.ok_box, [199, 312], [66, 32]),
        button(OK, &layout.ok, [200, 313], [64, 30]),
        picture(PURCHASE, &layout.purchase, [0, 0], SIZE),
        label(NAME, [179, 27], [100, 16], small),
        def(ICON, &layout.skills, [210, 50], [44, 44], 0),
        label(LEVEL, [179, 97], [100, 16], small),
        label(TUITION, [28, 133], [409, 67], small),
        def(GOLD, &layout.resources, [216, 208], [32, 32], GOLD_FRAME),
        label(PRICE, [196, 259], [69, 17], small),
        picture(BOXES + 1, &layout.buy_box, [147, 299], [66, 34]),
        button(BUY, &layout.buy, [148, 300], [64, 32]),
        picture(BOXES + 2, &layout.buy_box, [251, 299], [66, 34]),
        button(CANCEL, &layout.cancel, [252, 300], [64, 32]),
        label(STATUS, [8, 362], [448, 18], small),
    ]);
    shown.players.insert(BACKGROUND, player);
    for (id, text) in [
        (TITLE, &texts.title),
        (CLERK, &texts.clerk),
        (LEVEL, &texts.level),
        (PRICE, &texts.price),
    ] {
        shown.texts.insert(id, text.clone());
    }
    shown.texts.insert(STATUS, String::new());
    for id in PURCHASE_PAGE {
        shown.states.insert(
            id,
            State {
                hidden: true,
                ..State::default()
            },
        );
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

/// What an input did to the open dialog, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// A refused slot's press: its text in a box of style 1 (an OK, no picture) over the dialog
    /// (`university_slot_click` 0x5F0AFA to 0x5F0B8C).
    Refused(String),
    /// A right press's popup held while the right button is (`message_box` style 4): its text and
    /// the skill whose picture shows under it (Buy's: type 20, the skill at Basic), if any.
    Popup {
        /// The text.
        text: String,
        /// The skill (its slot) whose picture shows.
        skill: Option<usize>,
    },
    /// Buy clicked with the slot chosen: the host has the skill learnt and paid, then gives the
    /// slots again ([`Open::learnt`]).
    Learn(usize),
    /// OK clicked: the dialog closed.
    Leave,
}

/// The dialog open (its modal run, `university_dialog_run` 0x5F0A20): its window, the skills, the
/// payer's gold, the slot whose purchase shows, its buttons' input, the item the mouse last
/// entered, the texts of the hints and its buttons' press samples not taken yet (E24 M7 T8b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window as it shows.
    pub window: MessageBox,
    skills: Vec<Skill>,
    price: u32,
    gold: u32,
    chosen: Option<usize>,
    input: Input,
    /// The item last entered, by its place in the window's items (`hovered_item` 0x6AAC68).
    hovered: Option<usize>,
    texts: Texts,
    samples: Samples,
}

impl Open {
    /// The dialog `window` ([`layout`]) open on `university` with `texts`: the skills' page, no
    /// item entered yet.
    #[must_use]
    pub fn new(window: MessageBox, university: &University, texts: &Texts) -> Self {
        Self {
            window,
            skills: university.skills.clone(),
            price: university.price,
            gold: university.gold,
            chosen: None,
            input: Input::default(),
            hovered: None,
            texts: texts.clone(),
            samples: Samples::default(),
        }
    }

    /// The press samples its buttons started since they were last taken (E24 M7 T8b,
    /// [`crate::press`]: OK's, Buy's, Cancel's as each goes down; none for a disabled one),
    /// taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// The shared input's `did` as the dialog's answer (changed or nothing), its press sample
    /// kept.
    fn took(&mut self, did: &Did) -> Answer {
        self.samples.did(did);
        Self::changed(did.changed)
    }

    /// The slot whose purchase shows, none on the skills' page.
    #[must_use]
    pub const fn chosen(&self) -> Option<usize> {
        self.chosen
    }

    /// The skills as the dialog shows them.
    #[must_use]
    pub fn skills(&self) -> &[Skill] {
        &self.skills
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

    /// Whether Buy is enabled.
    #[must_use]
    pub fn buys(&self) -> bool {
        !self.window.shown.state(BUY).disabled
    }

    /// Whether the mouse holds a button down (its own loop: the moves only its own, no hover).
    #[must_use]
    pub const fn holds_mouse(&self) -> bool {
        self.input.holds_button()
    }

    /// The window with only what shows (the input's hit tests: a hidden page takes nothing).
    fn page(&self) -> Dialog {
        let shown = &self.window.shown;
        Dialog {
            items: (self.window.dialog.items.iter())
                .filter(|i| !shown.state(i.id()).hidden)
                .cloned()
                .collect(),
            ..self.window.dialog.clone()
        }
    }

    /// The newest item shown whose box holds `point` (on the screen), a disabled one too when
    /// `disabled`: its place in the window's items.
    fn under(&self, point: [i32; 2], disabled: bool) -> Option<usize> {
        let dialog = &self.window.dialog;
        let shown = &self.window.shown;
        let [x, y] = [point[0] - dialog.place[0], point[1] - dialog.place[1]];
        dialog.items.iter().rposition(|item| {
            let state = shown.state(item.id());
            !state.hidden
                && (disabled || !state.disabled)
                && item.area().is_some_and(|([left, top], [w, h])| {
                    (left..left.saturating_add(w)).contains(&x)
                        && (top..top.saturating_add(h)).contains(&y)
                })
        })
    }

    /// The id of the window's item at `index`.
    fn id_at(&self, index: usize) -> Option<u16> {
        self.window.dialog.items.get(index).map(Item::id)
    }

    /// The slot of icon `id` on the skills' page.
    fn slot_of(id: u16) -> Option<usize> {
        (ICONS..OK)
            .contains(&id)
            .then(|| usize::from((id - ICONS) / 3))
            .filter(|_| (id - ICONS).is_multiple_of(3))
    }

    /// The hint of item `id` (`dialog_item_set_hints`' first): an icon's its slot's state's text,
    /// the purchase's icon its learnable text, OK's, Buy's, Cancel's and gold's, none else.
    fn hint(&self, id: u16) -> String {
        let t = &self.texts;
        let skill = |slot: Option<usize>| slot.and_then(|s| self.skills.get(s));
        match id {
            OK => t.ok[0].clone(),
            CANCEL => t.cancel[0].clone(),
            GOLD => t.gold[0].clone(),
            BUY => skill(self.chosen).map_or_else(String::new, |s| s.purchase.clone()),
            ICON => skill(self.chosen).map_or_else(String::new, |s| s.cost.clone()),
            _ => skill(Self::slot_of(id)).map_or_else(String::new, |s| match s.slot {
                Slot::Known => t.known.clone(),
                Slot::Barred => t.barred.clone(),
                Slot::NoRoom => t.no_room.clone(),
                Slot::Open => s.cost.clone(),
            }),
        }
    }

    /// The mouse moved to `point` (the items' own type 4, `university_dialog_hint` 0x5F0DC0): on
    /// entering another item than the last (the newest shown whose box holds it, a disabled
    /// button passing it on), its hint into the status line, the dialog drawn again whole;
    /// nothing off every item or while the mouse holds a button. Whether the line was written.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.input.holds_button() {
            return false;
        }
        let Some(index) = self.under(point, false) else {
            return false;
        };
        if self.hovered == Some(index) {
            return false;
        }
        self.hovered = Some(index);
        let text = self
            .id_at(index)
            .map_or_else(String::new, |id| self.hint(id));
        self.window.shown.texts.insert(STATUS, text);
        true
    }

    /// Forgets the item last entered (`hovered_item` cleared as a window over the dialog that the
    /// mouse entered is destroyed): the next move writes the status line again.
    pub fn forget_hover(&mut self) {
        self.hovered = None;
    }

    /// The left button pressed at `point`: a slot's icon acts at the press
    /// (`university_skill_item_click` 0x5EF490: a refused slot's box, a learnable one's purchase),
    /// a button there goes down (a disabled one nothing).
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.input.held().is_some() {
            return Answer::Nothing;
        }
        let Some(id) = self.under(point, false).and_then(|i| self.id_at(i)) else {
            return Answer::Nothing;
        };
        let chosen = Self::slot_of(id).and_then(|s| self.skills.get(s).map(|k| (s, k.clone())));
        if let Some((slot, skill)) = chosen {
            return self.choose(slot, &skill);
        }
        if !matches!(id, OK | BUY | CANCEL) {
            return Answer::Nothing;
        }
        let page = self.page();
        let did = self.input.press(&page, &mut self.window.shown, point);
        self.took(&did)
    }

    /// Slot `slot`'s icon pressed, its `skill` (`university_slot_click` 0x5F0AC0): a refused slot's text, else
    /// the purchase's page of its skill (its name, icon and tuition; Buy's hint; Buy disabled
    /// without the price), the status line kept.
    fn choose(&mut self, slot: usize, skill: &Skill) -> Answer {
        let refused = match skill.slot {
            Slot::Known => &self.texts.known,
            Slot::Barred => &self.texts.barred,
            Slot::NoRoom => &self.texts.no_room,
            Slot::Open => {
                let shown = &mut self.window.shown;
                shown.texts.insert(NAME, skill.name.clone());
                shown.texts.insert(TUITION, skill.tuition.clone());
                shown.frames.insert(ICON, skill.icon());
                self.chosen = Some(slot);
                self.show(true);
                let disabled = self.gold < self.price;
                let state = self.window.shown.state(BUY);
                self.window
                    .shown
                    .states
                    .insert(BUY, State { disabled, ..state });
                return Answer::Changed;
            }
        };
        Answer::Refused(refused.clone())
    }

    /// The purchase's page shown and the skills' hidden (`purchase`), or the other way.
    fn show(&mut self, purchase: bool) {
        let skills = skills_page(self.skills.len());
        let states = &mut self.window.shown.states;
        for (ids, hidden) in [(&skills[..], purchase), (&PURCHASE_PAGE[..], !purchase)] {
            for &id in ids {
                let state = states.get(&id).copied().unwrap_or_default();
                states.insert(id, State { hidden, ..state });
            }
        }
        if !purchase {
            self.chosen = None;
        }
    }

    /// The mouse moved to `point`: the button it holds follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        let page = self.page();
        let did = self.input.moved(&page, &mut self.window.shown, point);
        self.took(&did)
    }

    /// The left button released: the button held clicks when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        let did = self.input.release(&mut self.window.shown);
        self.clicked(did.clicked, did.changed)
    }

    /// The right button pressed at `point` (none while the mouse holds a button: its own loop
    /// drops it): the popup its item holds ([`Answer::Popup`]), a disabled Buy's too.
    pub fn right_press(&mut self, point: [i32; 2]) -> Answer {
        if self.input.holds_button() {
            return Answer::Nothing;
        }
        let Some(id) = self.under(point, true).and_then(|i| self.id_at(i)) else {
            return Answer::Nothing;
        };
        let t = &self.texts;
        let popup = |text: &str, skill: Option<usize>| Answer::Popup {
            text: String::from(text),
            skill,
        };
        let chosen = self.chosen.and_then(|s| self.skills.get(s).map(|k| (s, k)));
        match id {
            OK => popup(&t.ok[1], None),
            CANCEL => popup(&t.cancel[1], None),
            GOLD => popup(&t.gold[1], None),
            BUY => chosen.map_or(Answer::Nothing, |(s, k)| popup(&k.learn, Some(s))),
            ICON => chosen.map_or(Answer::Nothing, |(_, k)| popup(&k.description, None)),
            _ => Self::slot_of(id)
                .and_then(|s| self.skills.get(s))
                .map_or(Answer::Nothing, |k| popup(&k.description, None)),
        }
    }

    /// The right button released: a button the mouse holds is released as by the left one.
    pub fn right_release(&mut self) -> Answer {
        let did = self.input.right_release(&mut self.window.shown);
        self.clicked(did.clicked, did.changed)
    }

    /// A key down giving `key` (`by` the key whose release clicks): Escape OK on the skills' page
    /// and Cancel on the purchase's, Enter OK on the skills' page alone (Buy has no hotkey).
    pub fn key(&mut self, key: Key, by: &str) -> Answer {
        if self.input.held().is_some() {
            return Answer::Nothing;
        }
        let id = match (key, self.chosen) {
            (_, None) => OK,
            (Key::Cancel, Some(_)) => CANCEL,
            (Key::Ok, Some(_)) => return Answer::Nothing,
        };
        let did = self.input.key(&mut self.window.shown, id, by);
        self.took(&did)
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let did = self.input.key_up(&mut self.window.shown, by);
        self.clicked(did.clicked, did.changed)
    }

    /// Lets what the key `by` (or the mouse, none) holds go without its click (a release a popup
    /// took).
    pub fn let_go(&mut self, by: Option<&str>) -> Answer {
        let did = self.input.let_go(&mut self.window.shown, by);
        Self::changed(did.changed)
    }

    /// The slots' states after a purchase or its refusal (`university_learn` 0x5F10C8 on: the
    /// skills' page again, the slots' states and the payer's gold the host's).
    pub fn learnt(&mut self, slots: &[Slot], gold: u32) {
        for (skill, &slot) in self.skills.iter_mut().zip(slots) {
            skill.slot = slot;
        }
        self.gold = gold;
        self.slots_shown();
        self.show(false);
    }

    /// Each slot's bars and the skills' page as their states say.
    fn slots_shown(&mut self) {
        for (k, skill) in (0_u16..).zip(&self.skills) {
            let id = ICONS + 3 * k;
            for bar in [id + 1, id + 2] {
                self.window.shown.frames.insert(bar, skill.slot.frame());
            }
        }
    }

    /// A button's click: OK leaves, Buy learns, Cancel shows the skills' page.
    fn clicked(&mut self, clicked: Option<u16>, changed: bool) -> Answer {
        match (clicked, self.chosen) {
            (Some(OK), _) => Answer::Leave,
            (Some(BUY), Some(slot)) => Answer::Learn(slot),
            (Some(CANCEL), _) => {
                self.show(false);
                Answer::Changed
            }
            _ => Self::changed(changed),
        }
    }

    /// Changed or nothing.
    const fn changed(changed: bool) -> Answer {
        if changed {
            Answer::Changed
        } else {
            Answer::Nothing
        }
    }

    /// The dialog's draw list, its players' colours from `players`.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        self.window.dialog.draws(&self.window.shown, players)
    }
}

#[cfg(test)]
mod tests;
