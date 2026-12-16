//! A Shipyard's boat dialog (`shipyard_dialog_create` 0x5D1EF0, its procedure 0x5D25A0 through
//! `shipyard_dialog_vtable` 0x643908; E24 M6 T6a, `docs/epics/E24-design-m6.md` §6.31): the boat a
//! Shipyard builds, its price and Build or Cancel. One dialog for both callers of the original's:
//! a map Shipyard's visit (`visit_shipyard` 0x49E2E0 through `shipyard_dialog` 0x5D2720, the
//! create's argument 0) and a town's Shipyard (`town_screen_proc` 0x5D36F4, the town's faction).
//! [`layout`] builds its items in the executable's order; [`Open`] is the dialog on the screen:
//! its buttons (the message box's, [`crate::message::Open`]), its status line and its boat's
//! frames, each input answering what its host does next ([`Answer`]).
//!
//! The original's rules:
//! - **The window** at (235, 106) whoever opens it, 329 × 388 with a shadow (the flags 0x12);
//!   its background (`TPShip.pcx`) in the viewing player's colours; the title (0, 15), the width
//!   × 30, in `bigfont.fnt` colour 7 centred, and the cost's label (0, 210), the width × 30, in
//!   `medfont.fnt` colour 1 centred (empty at the create: the static texts of kind 12 written
//!   after it, JKTEXT 13 and 14); the price's two amounts at (84, 285) and (179, 285), 66 × 20, in
//!   `smalfont.fnt` colour 1 centred (the fixed strings "1000" and "10"); `resource.def` frames 6
//!   (gold) at (101, 245) and 0 (wood) at (196, 245), 32 × 32, both of id −1; the boat's backdrop
//!   (`tpshipbk.pcx`, item 5) at (100, 69), 128 × 96; the boat (item 6) at (116, 85), 96 × 64:
//!   the caller's faction's DEF (`shipyard_boat_pictures` 0x68A340: the map's always faction 0's,
//!   `AB02_.def`), its group 7 drawn as the map draws a boat (`def_draw_group_flagged`: no shadow,
//!   no flag colour); the status line (`StatBar.pcx`, item 7, and its text, item 8, `smalfont.fnt`
//!   colour 1 centred) at (8, 363), 312 × 17; Build (`iBUY30.def`, Enter, 0x7802) at (42, 312) and
//!   Cancel (`iCancel.def`, Escape, 0x7801) at (224, 312), 64 × 30, each closing the dialog.
//! - **Build disabled** (0x5D2433 to 0x5D24E2) for a current player not human (its `enable` with
//!   0) and when the viewing player has less than 1 000 gold or 10 wood (0x200/5 with 0x1000, then
//!   0x200/6 with 2: shown disabled and taking no mouse, so its hover never shows); no message.
//!   The caller's price stands for the fixed strings and the treasury test here.
//! - **The status line** (the procedure's mouse move, kind 4): over another item than the one the
//!   window manager last named (+0x3C, any item that takes the mouse, the background and the
//!   resource pictures among them), Build's GENRLTXT 599, Cancel's 600, any other the empty text;
//!   items 7 to 8 redrawn and the line's rectangle shown.
//! - **The boat's frames** (the procedure's other messages): at the frame deadline the next frame
//!   of group 7 (modulo its count; none for a DEF of 7 groups or fewer), the deadline moved on by
//!   the later of 100 ms and the lateness, the dialog redrawn whole. Its host keeps the clock
//!   ([`Open::step`]).
//!
//! *Not built:* the right button (the procedure has none: nothing answers it), a computer's turn.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::Deserialize;

use crate::message::{self, Key, MessageBox, Outcome};
use crate::ui::{Area, Button, Def, Dialog, Draw, Frames, Item, Label, Picture, Shown, State};

/// The background (`TPShip.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 0;
/// The title (JKTEXT 13).
pub const TITLE: u16 = 1;
/// The cost's label (JKTEXT 14).
pub const COST: u16 = 2;
/// The gold's amount.
pub const GOLD: u16 = 3;
/// The wood's amount.
pub const WOOD: u16 = 4;
/// The resource pictures' id (the executable's −1).
pub const ICON: u16 = 0xFFFF;
/// The boat's backdrop (`tpshipbk.pcx`).
pub const BACKDROP: u16 = 5;
/// The boat.
pub const BOAT: u16 = 6;
/// The status line's picture (`StatBar.pcx`).
pub const STATUS_BACK: u16 = 7;
/// The status line's text.
pub const STATUS: u16 = 8;
/// Build (`iBUY30.def`, Enter).
pub const BUILD: u16 = message::OK;
/// Cancel (`iCancel.def`, Escape).
pub const CANCEL: u16 = message::CANCEL;

/// The dialog's place (0x5D1F1E: its own, whoever opens it).
pub const PLACE: [i32; 2] = [235, 106];
/// Its size (0x5D1F15: 329 × 388); it casts a shadow (the flags 0x12).
pub const SIZE: [i32; 2] = [329, 388];
/// The boat's place and size (0x5D2289).
const BOAT_AT: [i32; 2] = [116, 85];
const BOAT_SIZE: [i32; 2] = [96, 64];
/// The boat's group (0x5D227D, the item's +0x38; the procedure's count of group 7, 0x5D2602).
pub const BOAT_GROUP: u32 = 7;
/// The boat's frames' interval (0x5D25D9: 100 ms, not the map's 180), its procedure's own clock
/// on the map's frame deadline.
pub const STEP_MS: u32 = 100;
/// The resources' frames in `resource.def`: gold's and wood's (0x5D2184, 0x5D21D4).
const GOLD_FRAME: u32 = 6;
const WOOD_FRAME: u32 = 0;

/// The dialog's assets and fonts (the layout's `[shipyard]`): the executable's literals.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipyardLayout {
    /// The background (`TPShip.pcx`, 329 × 388).
    pub picture: String,
    /// The boat's backdrop (`tpshipbk.pcx`, 128 × 96).
    pub backdrop: String,
    /// The title's font (`bigfont.fnt`).
    pub title_font: String,
    /// The cost's label's font (`medfont.fnt`).
    pub cost_font: String,
    /// The amounts' and the status line's font (`smalfont.fnt`).
    pub font: String,
    /// The palette the fonts' colours come from (`game.pal`).
    pub font_palette: String,
    /// The resources' pictures (`resource.def`).
    pub resources: String,
    /// The status line's picture (`StatBar.pcx`).
    pub status: String,
    /// Build (`iBUY30.def`).
    pub build: String,
    /// Cancel (`iCancel.def`).
    pub cancel: String,
    /// The boat's DEF by faction (`shipyard_boat_pictures` 0x68A340, factions 0 to 8; an empty
    /// name for a faction without a Shipyard).
    pub boats: Vec<String>,
}

impl ShipyardLayout {
    /// The boat's DEF of `faction`'s Shipyard (the map's: faction 0), none for a faction without
    /// one (the executable's empty name draws nothing).
    #[must_use]
    pub fn boat(&self, faction: u8) -> Option<&str> {
        self.boats
            .get(usize::from(faction))
            .map(String::as_str)
            .filter(|name| !name.is_empty())
    }
}

/// What the dialog shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shipyard {
    /// The boat's DEF ([`ShipyardLayout::boat`]); none: no boat drawn.
    pub boat: Option<String>,
    /// The boat's frames in its group [`BOAT_GROUP`] (0 for a DEF of 7 groups or fewer: the
    /// procedure's count, 0x5D2602).
    pub frames: u32,
    /// The price in gold and in wood (the original's fixed 1 000 and 10).
    pub price: [u32; 2],
    /// Build enabled: a human current player whose treasury pays the price.
    pub build: bool,
}

/// The dialog's texts: the title (JKTEXT 13), the cost's label (JKTEXT 14) and the status line's
/// over Build (GENRLTXT 599) and over Cancel (600).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    /// The title.
    pub title: String,
    /// The cost's label.
    pub cost: String,
    /// Over Build.
    pub build: String,
    /// Over Cancel.
    pub cancel: String,
}

/// The dialog at `place` ([`PLACE`]) laid out as the executable builds it (0x5D1EF0, the items in
/// its order), its background in the colours of `player` (the viewing player's). The boat is drawn
/// by [`Open`]; its item here only takes the mouse.
#[must_use]
pub fn layout(
    layout: &ShipyardLayout,
    shipyard: &Shipyard,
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
    let icon = |at: [i32; 2], frame: u32| {
        Item::Def(Def {
            id: ICON,
            def: Some(layout.resources.clone()),
            at,
            size: [32, 32],
            frame,
            mirrored: false,
            group: 0,
            creature: false,
            frames_of: None,
            repeat: None,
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
    let items = alloc::vec![
        picture(BACKGROUND, &layout.picture, [0, 0], SIZE),
        label(TITLE, [0, 15], [SIZE[0], 30], (&layout.title_font, 7)),
        label(COST, [0, 210], [SIZE[0], 30], (&layout.cost_font, 1)),
        label(GOLD, [84, 285], [66, 20], (&layout.font, 1)),
        label(WOOD, [179, 285], [66, 20], (&layout.font, 1)),
        icon([101, 245], GOLD_FRAME),
        icon([196, 245], WOOD_FRAME),
        picture(BACKDROP, &layout.backdrop, [100, 69], [128, 96]),
        Item::Area(Area {
            id: BOAT,
            at: BOAT_AT,
            size: BOAT_SIZE,
            hint: None,
        }),
        picture(STATUS_BACK, &layout.status, [8, 363], [312, 17]),
        label(STATUS, [8, 363], [312, 17], (&layout.font, 1)),
        button(BUILD, &layout.build, [42, 312]),
        button(CANCEL, &layout.cancel, [224, 312]),
    ];
    let mut shown = Shown::default();
    shown.players.insert(BACKGROUND, player);
    shown.texts.insert(TITLE, texts.title.clone());
    shown.texts.insert(COST, texts.cost.clone());
    shown.texts.insert(GOLD, format!("{}", shipyard.price[0]));
    shown.texts.insert(WOOD, format!("{}", shipyard.price[1]));
    shown.texts.insert(STATUS, String::new());
    if !shipyard.build {
        shown.states.insert(
            BUILD,
            State {
                disabled: true,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// Something shown changed: draw it again.
    Changed,
    /// Build clicked (the window manager's +0x38 0x7802): the boat built, the dialog closed.
    Build,
    /// Cancel clicked (+0x38 0x7801): the dialog closed.
    Cancel,
}

/// The dialog open (its modal run over its procedure 0x5D25A0): its window with Build and Cancel,
/// the status line's hints, the item the mouse was last over and the boat's frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window and its buttons' state.
    pub window: message::Open,
    boat: Option<String>,
    frames: u32,
    hints: [String; 2],
    /// The item the window manager last named (+0x3C; [`ICON`] none), unknown at the opening.
    hovered: Option<u16>,
    /// The boat's frame in its group (+0x60).
    frame: u32,
}

impl Open {
    /// The dialog `window` ([`layout`]) open on `shipyard` with the status line's `texts`: its
    /// boat at frame 0, no item named yet.
    #[must_use]
    pub fn new(window: MessageBox, shipyard: &Shipyard, texts: &Texts) -> Self {
        Self {
            window: message::Open::new(window),
            boat: shipyard.boat.clone(),
            frames: shipyard.frames,
            hints: [texts.build.clone(), texts.cancel.clone()],
            hovered: None,
            frame: 0,
        }
    }

    /// The boat's frame in its group.
    #[must_use]
    pub const fn frame(&self) -> u32 {
        self.frame
    }

    /// Whether Build is enabled.
    #[must_use]
    pub fn builds(&self) -> bool {
        !self.window.message.shown.state(BUILD).disabled
    }

    /// The status line's text.
    #[must_use]
    pub fn status(&self) -> &str {
        self.window
            .message
            .shown
            .texts
            .get(&STATUS)
            .map_or("", String::as_str)
    }

    /// The left button pressed at `point` (on the screen): a button there goes down (a disabled
    /// one nothing).
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        let outcome = self.window.press(point);
        Self::answer(outcome)
    }

    /// The mouse moved to `point`: the button it holds follows it on or off.
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        let outcome = self.window.moved(point);
        Self::answer(outcome)
    }

    /// The left button released: the button held clicks when the mouse is still over it.
    pub fn release(&mut self) -> Answer {
        let outcome = self.window.release();
        Self::answer(outcome)
    }

    /// A key down giving `key` (`by` the key whose release clicks): Enter Build (none while it is
    /// disabled) and Escape Cancel.
    pub fn key(&mut self, key: Key, by: &str) -> Answer {
        let outcome = self.window.key(key, by);
        Self::answer(outcome)
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let outcome = self.window.key_up(by);
        Self::answer(outcome)
    }

    /// The mouse moved to `point` (the procedure's kind 4, 0x5D2653): over another item than the
    /// one last named (the item that takes the mouse there, [`ICON`] for none: a disabled Build
    /// is not one), the status line's text that item's (Build's, Cancel's, else none). Nothing
    /// while the mouse holds a button. Whether the text was set.
    pub fn hover(&mut self, point: [i32; 2]) -> bool {
        if self.window.holds_mouse() {
            return false;
        }
        let message = &self.window.message;
        let item = message
            .dialog
            .item_taking(point, &message.shown)
            .map_or(ICON, Item::id);
        if self.hovered == Some(item) {
            return false;
        }
        self.hovered = Some(item);
        let text = match item {
            BUILD => self.hints[0].clone(),
            CANCEL => self.hints[1].clone(),
            _ => String::new(),
        };
        self.window.message.shown.texts.insert(STATUS, text);
        true
    }

    /// The boat's next frame at the frame deadline (0x5D25F3): its frame on by one, back to 0 at
    /// its group's frames ([`Shipyard::frames`]: none, always 0). Whether it moved.
    pub fn step(&mut self) -> bool {
        let next = self.frame.saturating_add(1);
        let next = if next >= self.frames { 0 } else { next };
        let moved = next != self.frame;
        self.frame = next;
        moved
    }

    /// The dialog's draw list, its players' colours from `players`: its shadow and items, then
    /// the boat (frame [`Open::frame`] of group [`BOAT_GROUP`] at its item's corner, as the map
    /// draws a boat's body: [`Draw::Placed`]).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        if let Some(def) = &self.boat {
            let [x, y] = message.dialog.place;
            draws.push(Draw::Placed {
                def: def.clone(),
                group: BOAT_GROUP,
                frame: self.frame,
                x: x.saturating_add(BOAT_AT[0]),
                y: y.saturating_add(BOAT_AT[1]),
            });
        }
        draws
    }

    /// The boat's DEF (drawn by [`Open::draws`], not by an item: a host decodes it as it opens).
    #[must_use]
    pub fn boat(&self) -> Option<&str> {
        self.boat.as_deref()
    }

    /// The buttons' `outcome` as the host's answer.
    const fn answer(outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(BUILD) => Answer::Build,
            Outcome::Closed(_) => Answer::Cancel,
        }
    }
}

#[cfg(test)]
mod tests;
