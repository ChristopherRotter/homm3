//! The Adventure Options window (E24 L8, `docs/epics/E24-design-last.md` §9.80, *provisional* where
//! the agent chose): what `adventure_options_run` 0x41AB00 opens for the adventure screen's button 9
//! and its key A: the dialog 0x4051D0 (`AdvOpts.pcx` in the viewing player's colours at (255, 106),
//! 289 × 387, with a shadow; its procedure 0x405730) with five buttons and OK. A button's click
//! closes the window and names what the map does next ([`Choice`]), after the window is gone.
//!
//! - **Which are enabled** ([`Enabled`]): Dig with a hero selected on the viewer's own turn; Replay
//!   Opponent Turn on it too, where another player's turn record is kept (`turn_records_of_another`
//!   0x49DA70); the others always.
//! - **The hint** (item 201 at the window's bottom): the first text of the item's Help.txt record,
//!   written as the mouse enters an item, a disabled one's too; the background and the outside
//!   empty it. The original keeps the item last entered past the window's close (0x65F46C;
//!   [`Open::hovered`]), so that a window opened under a mouse still on it writes nothing until the
//!   mouse has left it: with its bugs alone, a window of play's starts with none
//!   entered (as MCL-Q230).
//! - **The right press** over a button, a disabled one's too, holds its record's second text in a
//!   popup ([`Answer::Help`]).
//! - **The cursor**: the adventure cursor's arrow until the mouse enters another item, then the
//!   default cursor's frame 1 over one, the background too, and its arrow (frame 0) outside the
//!   window ([`Open::cursor`]; `mouse_set_cursor` at 0x40585C and 0x4058D7).

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::input::{Did, Input};
use h3_ui::message::MessageBox;
use h3_ui::press::Samples;
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{self, Dialog, Item, Shown, State};
use serde::Deserialize;

/// The window's items by the original's ids.
pub mod id {
    /// The view of the world.
    pub const WORLD: u16 = 1;
    /// The puzzle map.
    pub const PUZZLE: u16 = 2;
    /// The scenario's information.
    pub const SCENARIO: u16 = 3;
    /// Dig.
    pub const DIG: u16 = 4;
    /// Replay Opponent Turn.
    pub const REPLAY: u16 = 5;
    /// The background.
    pub const BACKGROUND: u16 = 200;
    /// The hint.
    pub const HINT: u16 = 201;
    /// OK (0x7802).
    pub const OK: u16 = 30722;
}

/// The string catalogue's keys of each button's hint and help (`clients/text/keys.toml`: Help.txt's
/// records 370 to 374 and 376, their two columns).
pub const TEXTS: [(u16, &str, &str); 6] = [
    (
        id::WORLD,
        "map.adventure.world.hint",
        "map.adventure.world.help",
    ),
    (
        id::PUZZLE,
        "map.adventure.puzzle.hint",
        "map.adventure.puzzle.help",
    ),
    (
        id::SCENARIO,
        "map.adventure.scenario.hint",
        "map.adventure.scenario.help",
    ),
    (id::DIG, "map.adventure.dig.hint", "map.adventure.dig.help"),
    (
        id::REPLAY,
        "map.adventure.replay.hint",
        "map.adventure.replay.help",
    ),
    (id::OK, "map.adventure.ok.hint", "map.adventure.ok.help"),
];

/// The string catalogue's keys of a dig's boxes (`hero_dig` 0x40EC90): its refusals (GENRLTXT 57,
/// 248, 61, 98), the Grail's box (59), the empty hole's (60).
pub const DIG: [&str; 6] = [
    "map.dig.not-full-day",
    "map.dig.backpack-full",
    "map.dig.water",
    "map.dig.not-diggable",
    "map.dig.found",
    "map.dig.nothing",
];

/// The hotkeys by their scan codes (the constructor's lists): V, P, I, D and R, Enter and Escape
/// OK's.
const KEYS: [(u8, u16); 7] = [
    (0x2F, id::WORLD),
    (0x19, id::PUZZLE),
    (0x17, id::SCENARIO),
    (0x20, id::DIG),
    (0x13, id::REPLAY),
    (RETURN, id::OK),
    (ESCAPE, id::OK),
];

/// The window's layout (`clients/map/layouts/adventure.toml`, `[adventure_options]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionsLayout {
    /// Its place, its shadow and its items, in the constructor's order.
    pub dialog: Dialog,
}

/// The dig's sounds (`[dig]`): the digging's (0x40EF1E) and the Grail's (0x40F000).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DigSounds {
    /// Played as the hero digs, waited for once the boxes closed.
    pub sound: String,
    /// Played with it where the Grail lies.
    pub found: String,
}

/// What the map does once the window closed (its result 1 to 5; 0x41AB7C).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Choice {
    /// The plain view of the world (`view_world_run` 0x5FBF90 with no spell).
    World,
    /// The puzzle map (`puzzle_map_show` 0x41A7F0).
    Puzzle,
    /// The scenario's information (`scenario_info_run` 0x513740).
    Scenario,
    /// The selected hero digs (`hero_dig` 0x40EC90).
    Dig,
    /// The others' turns shown again (`turn_records_replay` 0x49D7A0).
    Replay,
}

impl Choice {
    /// The choice of the button `button`; none for OK.
    #[must_use]
    pub const fn of(button: u16) -> Option<Self> {
        Some(match button {
            id::WORLD => Self::World,
            id::PUZZLE => Self::Puzzle,
            id::SCENARIO => Self::Scenario,
            id::DIG => Self::Dig,
            id::REPLAY => Self::Replay,
            _ => return None,
        })
    }
}

/// Which of the window's buttons that may be disabled are enabled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Enabled {
    /// Dig.
    pub dig: bool,
    /// Replay Opponent Turn.
    pub replay: bool,
}

/// What an input did to the window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing drawn.
    Nothing,
    /// The window drawn again.
    Changed,
    /// The help of the item under the right press: laid out as a popup and given back
    /// ([`Open::hold`]).
    Help(String),
    /// Closed: what the map does next, none for OK.
    Closed(Option<Choice>),
}

/// The window open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    dialog: Dialog,
    shown: Shown,
    input: Input,
    samples: Samples,
    texts: Vec<(u16, String, String)>,
    /// The item last entered, none outside the window.
    hovered: Option<u16>,
    /// The default cursor's frame as the mouse's last entering set it.
    cursor: Option<u32>,
    /// The help the right button holds.
    popup: Option<MessageBox>,
}

impl Open {
    /// The window opened for `viewer` with the buttons `enabled`, its texts from `texts`, the item
    /// the last one left entered being `hovered`.
    #[must_use]
    pub fn new(
        layout: &OptionsLayout,
        texts: &Catalogue,
        (viewer, enabled): (u8, Enabled),
        hovered: Option<u16>,
        bugs: Bugs,
    ) -> Self {
        let mut shown = Shown::default();
        shown.players.insert(id::BACKGROUND, viewer);
        for (button, on) in [(id::DIG, enabled.dig), (id::REPLAY, enabled.replay)] {
            shown.states.insert(
                button,
                State {
                    disabled: !on,
                    ..State::default()
                },
            );
        }
        let text = |key: &str| texts.text(key, &Args::new());
        Self {
            dialog: layout.dialog.clone(),
            shown,
            input: Input::new(bugs),
            samples: Samples::default(),
            texts: TEXTS
                .iter()
                .map(|&(id, hint, help)| (id, text(hint), text(help)))
                .collect(),
            hovered: hovered.filter(|_| bugs == Bugs::Original),
            cursor: None,
            popup: None,
        }
    }

    /// The item last entered, for the next window.
    #[must_use]
    pub const fn hovered(&self) -> Option<u16> {
        self.hovered
    }

    /// The default cursor's frame shown: 1 over an item, 0 (its arrow) where the mouse left the
    /// window; none until the mouse entered another item: the adventure cursor's arrow.
    #[must_use]
    pub const fn cursor(&self) -> Option<u32> {
        self.cursor
    }

    /// The help the right button holds, if any.
    #[must_use]
    pub const fn popup(&self) -> Option<&MessageBox> {
        self.popup.as_ref()
    }

    /// The help laid out given ([`Answer::Help`]), held until [`Open::right_release`].
    pub fn hold(&mut self, popup: MessageBox) {
        self.popup = Some(popup);
    }

    /// The window's draws, the help over them; `players` the players' palette.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<ui::Draw> {
        let mut draws = self.dialog.draws(&self.shown, players);
        if let Some(popup) = &self.popup {
            draws.extend(popup.dialog.draws(&popup.shown, players));
        }
        draws
    }

    /// The button samples started since they were last taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.samples.take()
    }

    /// The mouse moved to `point`: a button it holds follows it (its own loop: no hint meanwhile),
    /// else the item entered writes its hint (0x405822).
    pub fn moved(&mut self, point: [i32; 2]) -> Answer {
        if self.popup.is_some() {
            return Answer::Nothing;
        }
        if self.input.holds_button() {
            let did = self.input.moved(&self.dialog, &mut self.shown, point);
            return self.did(did);
        }
        let entered = self.dialog.item_at(point).map(Item::id);
        if entered == self.hovered {
            return Answer::Nothing;
        }
        self.hovered = entered;
        self.cursor = Some(entered.is_some().into());
        let of = |id: u16| self.texts.iter().find(|(t, ..)| *t == id);
        let hint = entered
            .and_then(of)
            .map_or_else(String::new, |(_, hint, _)| hint.clone());
        self.shown.texts.insert(id::HINT, hint);
        Answer::Changed
    }

    /// The left button pressed at `point`: an enabled button goes down; under a help it ends it
    /// and does nothing more (`popup_run_held` 0x602A40).
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        if self.popup.take().is_some() {
            return Answer::Changed;
        }
        let did = self.input.press(&self.dialog, &mut self.shown, point);
        self.did(did)
    }

    /// The left button released: the button it holds clicks; under a help it ends it alone.
    pub fn release(&mut self) -> Answer {
        if self.popup.take().is_some() {
            return Answer::Changed;
        }
        let did = self.input.release(&mut self.shown);
        self.did(did)
    }

    /// The right button pressed at `point`: a button's help, a disabled one's too (0x405757).
    #[must_use]
    pub fn right_press(&self, point: [i32; 2]) -> Answer {
        let item = self.input.help_at(&self.dialog, point);
        let of = |id: u16| self.texts.iter().find(|(t, ..)| *t == id);
        item.filter(|_| self.popup.is_none())
            .and_then(of)
            .map_or(Answer::Nothing, |(.., help)| Answer::Help(help.clone()))
    }

    /// The right button released: the help it holds goes; else a button the mouse holds ends its
    /// press as the left's release does.
    pub fn right_release(&mut self) -> Answer {
        if self.popup.take().is_some() {
            return Answer::Changed;
        }
        let did = self.input.right_release(&mut self.shown);
        self.did(did)
    }

    /// A key pressed, by its scan code: the enabled button whose hotkey it is goes down, held by
    /// the key `by`.
    pub fn key(&mut self, code: u8, by: &str) -> Answer {
        let button = KEYS.iter().find(|(k, _)| *k == code).map(|&(_, id)| id);
        match button.filter(|&id| self.popup.is_none() && !self.shown.state(id).disabled) {
            Some(id) => {
                let did = self.input.key(&mut self.shown, id, by);
                self.did(did)
            }
            None => Answer::Nothing,
        }
    }

    /// The key `by` released: the button it holds clicks; under a help it goes up alone (the held
    /// popup's loop takes the release).
    pub fn key_up(&mut self, by: &str) -> Answer {
        let did = if self.popup.is_some() {
            self.input.let_go(&mut self.shown, Some(by))
        } else {
            self.input.key_up(&mut self.shown, by)
        };
        self.did(did)
    }

    /// What the shared input `did`, its click the window's close.
    fn did(&mut self, did: Did) -> Answer {
        self.samples.did(&did);
        match did.clicked {
            Some(button) => Answer::Closed(Choice::of(button)),
            None if did.changed => Answer::Changed,
            None => Answer::Nothing,
        }
    }
}

#[cfg(test)]
mod tests;
