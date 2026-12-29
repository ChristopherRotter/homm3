//! The buttons the mouse holds on the town screen, its windows and its boxes (E24 M7 T9;
//! `docs/epics/E24-design-m7.md` §7.89): the topmost's DEF buttons (the list's arrows, Split and
//! Exit; the hall's Exit, a building's dialog's Build and Cancel; the fort's, the guild's, the
//! Blacksmith's and the Transformer's; a box's OK, Yes and No) by `h3_ui::input`'s rules
//! (`def_button_message` 0x456338 to 0x456451, its own loop): down at the left press with its
//! press sample, up as the mouse leaves it, down again with the sample as it comes back, its click
//! at the release (either button's) over it, nothing at one elsewhere. Meanwhile the loop is the
//! button's: no hover, no frame step, no key, no right press. A press on anything else is the
//! topmost's procedure's at once (`town_screen_proc`'s 0x200/12, [`Screen::take`]).

use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::input::button_down;
use h3_ui::message;

use super::{Input, Key, Picture, Popup, Screen, Shows, Unmodelled, id, windows};
use crate::town::hover::Under;

/// The button the mouse holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Held {
    /// Its item's id in the topmost dialog.
    pub item: u16,
    /// The mouse over it: drawn down.
    pub over: bool,
}

/// A box's button as its host laid it out ([`Screen::give_box`]): its id ([`message::OK`],
/// [`message::YES`], [`message::NO`]) and its rectangle on the screen (left, top, right, bottom).
pub type BoxButton = (u16, [i32; 4]);

impl Screen<'_> {
    /// The button drawn down by the mouse now: the one it holds and is over; none else.
    #[must_use]
    pub fn pressed(&self) -> Option<u16> {
        self.held.filter(|held| held.over).map(|held| held.item)
    }

    /// Whether the box over the screen waits for its buttons' places ([`Self::give_box`]): the
    /// host's, who lays it out (its pictures' sizes); none asked for a held box.
    #[must_use]
    pub fn box_asked(&self) -> bool {
        self.popup.as_ref().is_some_and(|p| !p.held) && self.boxed.is_none()
    }

    /// The buttons of the box over the screen, as its host laid it out.
    pub fn give_box(&mut self, buttons: Vec<BoxButton>) {
        self.boxed = Some(buttons);
    }

    /// The hidden frame of the box's picture (left, top, right, bottom on the screen;
    /// `h3_ui::message::MessageBox::frames`), as its host laid it out with its buttons.
    pub const fn give_help(&mut self, picture: [i32; 4]) {
        self.pictured = Some(picture);
    }

    /// The box `popup` over the screen, its buttons' places the host's to give.
    pub(super) fn put_box(&mut self, popup: Popup) {
        self.popup = Some(popup);
        (self.boxed, self.pictured) = (None, None);
    }

    /// The text held over the box: what its picture is, a box of style 4 (E24 L12; design-last
    /// §9.34, `choice_frame_popup` 0x4F0B20); the host lays it out over the box, the mouse hidden.
    #[must_use]
    pub const fn described(&self) -> Option<&Popup> {
        self.described.as_ref()
    }

    /// The text of the box's picture at `point`: a visit's or an offer's ([`Picture::Of`]) that tells
    /// something, the box open (not held) and no button of it down.
    fn help_at(&self, [x, y]: [i32; 2]) -> Option<String> {
        let [left, top, right, bottom] = self.pictured?;
        if self.held.is_some() || !((left..right).contains(&x) && (top..bottom).contains(&y)) {
            return None;
        }
        let (Shows::Message { picture, .. } | Shows::Ask { picture, .. }) =
            &self.popup.as_ref()?.shows
        else {
            return None;
        };
        let Some(Picture::Of(kind, subtype)) = *picture else {
            return None;
        };
        crate::popup::pictures::told(self.opening.texts, kind, subtype).map(|told| told.text)
    }

    /// Whether a right press at `point` holds a box's picture's text (the host's, before it gives the
    /// press), or one is held, whose end the next button is.
    #[must_use]
    pub fn helps(&self, point: [i32; 2]) -> bool {
        self.described.is_some() || self.help_at(point).is_some()
    }

    /// `input` at `t` where it is a box's picture's text's: the right press that holds it, then every
    /// input until the right button's release or a left button's press or release ends it, which does
    /// nothing more (`popup_run_held` 0x602A40). Whether it was.
    pub(super) fn help_input(&mut self, t: u32, input: Input) -> bool {
        if self.described.is_none() {
            let Input::RightPress(point) = input else {
                return false;
            };
            let Some(text) = self.help_at(point) else {
                return false;
            };
            self.pointer = point;
            self.described = Some(Popup::centred(true, text));
            // The cursor at the mouse as at any box's opening ([`Self::show`]; recorded).
            self.cursor.at = super::drawn_at(self.opening.bugs, point);
            self.cursor_line(t);
            return true;
        }
        match input {
            Input::Pointer(point) => self.pointer = point,
            Input::Click(point)
            | Input::Press(point)
            | Input::Release(point)
            | Input::RightRelease(point) => {
                self.pointer = point;
                self.described = None;
                self.cursor.at = super::drawn_at(self.opening.bugs, point);
                self.cursor_line(t);
            }
            // A key held as the text opened: its button goes up without its click (CLT-Q39).
            Input::KeyUp(key @ (Key::Return | Key::Escape)) => self.key_let_go(t, key),
            Input::RightPress(_) | Input::KeyDown(_) | Input::KeyUp(_) => {}
        }
        true
    }

    /// The button of the box that `key` holds drawn up: No Escape's in a question, else the OK
    /// (Yes) Enter's, over a window Escape's too.
    fn key_let_go(&mut self, t: u32, key: Key) {
        let window = self.opened.is_some();
        let held = (self.popup.as_mut()).and_then(|popup| match &mut popup.shows {
            Shows::Ask { no, .. } if key == Key::Escape => Some(no),
            _ if key == Key::Return || window => Some(&mut popup.ok),
            _ => None,
        });
        if held.is_some_and(core::mem::take) {
            self.changed(t);
        }
    }

    /// The enabled DEF button of the topmost at `point`: the box's, else the hall's (or its
    /// building's dialog's; none under a right press's popup), else the window's, else the
    /// panel's.
    pub(super) fn button_at(&self, point: [i32; 2]) -> Option<u16> {
        if self.popup.is_some() {
            let [x, y] = point;
            return (self.boxed.iter().flatten())
                .find(|(_, [left, top, right, bottom])| {
                    (*left..*right).contains(&x) && (*top..*bottom).contains(&y)
                })
                .map(|&(button, _)| button);
        }
        if let Some(open) = &self.hall {
            return super::hall::button_at(open, point);
        }
        if let Some(shown) = self.window_open() {
            return button_down(shown.dialog, shown.shown, point);
        }
        match self.under(point) {
            Under::Item(id::EXIT) => Some(id::EXIT),
            Under::Item(id::SPLIT) => self.split_enabled().then_some(id::SPLIT),
            Under::Item(item @ (id::UP | id::DOWN)) => self.arrow_enabled(item).then_some(item),
            _ => None,
        }
    }

    /// The mouse's move to `point` at `t`: the topmost's hover, a box's none (its own loop).
    pub(super) fn mouse_at(&mut self, t: u32, point: [i32; 2]) {
        self.pointer = point;
        if self.popup.is_some() {
            return;
        }
        if let Some(mut open) = self.hall.take() {
            self.hall_moved(t, &mut open, point);
            self.hall = Some(open);
        } else if let Some(mut opened) = self.opened.take() {
            self.window_hover(t, &mut opened, point);
            self.opened = Some(opened);
        } else {
            self.mouse_over(t, point);
        }
    }

    /// What `input` is to the buttons at `t`: the press that puts one down, then everything while
    /// it is held; a click (pressed and released in one millisecond) both, its press sample too.
    /// None where it is none of theirs, else how its click went (what it does may be not
    /// modelled).
    pub(super) fn hold(&mut self, t: u32, input: Input) -> Option<Result<(), Unmodelled>> {
        let Some(held) = self.held else {
            let (Input::Press(point) | Input::Click(point)) = input else {
                return None;
            };
            let item = self.button_at(point)?;
            // The mouse moved there first: its hover.
            self.mouse_at(t, point);
            self.samples.press();
            if matches!(input, Input::Click(_)) {
                return Some(self.clicked(t, item, point));
            }
            self.held = Some(Held { item, over: true });
            self.drawn_down(t, item, true);
            return Some(Ok(()));
        };
        match input {
            Input::Pointer(point) | Input::Press(point) | Input::RightPress(point) => {
                self.follow(t, held, point);
            }
            Input::Release(point) | Input::Click(point) | Input::RightRelease(point) => {
                self.follow(t, held, point);
                let over = self.pressed().is_some();
                self.let_go(t);
                if over {
                    // Its command is the procedure's message, the step held up due first
                    // (recorded, `hold-smith`'s 1 200: the Blacksmith's own step, then its end).
                    self.message_steps(t);
                    return Some(self.clicked(t, held.item, point));
                }
            }
            Input::KeyDown(_) | Input::KeyUp(_) => {}
        }
        Some(Ok(()))
    }

    /// The mouse at `point` at `t` while it holds `held`: the button follows it off and on.
    fn follow(&mut self, t: u32, held: Held, point: [i32; 2]) {
        self.pointer = point;
        let over = self.button_at(point) == Some(held.item);
        if over == held.over {
            return;
        }
        self.held = Some(Held { over, ..held });
        if over {
            self.samples.press();
        }
        self.drawn_down(t, held.item, over);
    }

    /// The button the mouse or a key holds up at `t` without its click: the mouse's released away
    /// from it, or one whose click the host's engine refused (`BuyWarMachine`, a build); nothing
    /// where none is held.
    pub fn let_go(&mut self, t: u32) {
        if let Some(held) = self.held.take()
            && held.over
        {
            self.drawn_down(t, held.item, false);
        }
        if let Some(opened) = &mut self.opened
            && let (shown, key) = windows::held_of(opened)
            && let Some(button) = key.take()
        {
            shown.states.entry(button).or_default().pressed = false;
            self.changed(t);
        }
        if let Some(open) = &mut self.hall
            && super::hall::key_up(open)
        {
            self.changed(t);
        }
    }

    /// The topmost's button `item` drawn `down` or up at `t`: a box's OK, Yes and No in the box,
    /// the hall's and a window's in their dialog, the panel's by [`Self::over`] (Exit's state told).
    fn drawn_down(&mut self, t: u32, item: u16, down: bool) {
        if let Some(popup) = &mut self.popup {
            match &mut popup.shows {
                Shows::Ask { no, .. } if item == message::NO => *no = down,
                _ => popup.ok = down,
            }
        } else if let Some(open) = &mut self.hall {
            super::hall::draw_down(open, item, down);
        } else if let Some(opened) = &mut self.opened {
            let (shown, _) = windows::held_of(opened);
            shown.states.entry(item).or_default().pressed = down;
        } else if item == id::EXIT {
            let state = if down {
                super::EXIT_DOWN
            } else {
                super::EXIT_UP
            };
            self.line(&alloc::format!("item {}", id::EXIT), state.into());
        }
        self.changed(t);
    }

    /// The click of the topmost's button `item` at `t`, the mouse at `point`: a box's as its
    /// key's release (OK's and Yes's Enter, No's Escape), else its dialog's.
    fn clicked(&mut self, t: u32, item: u16, point: [i32; 2]) -> Result<(), Unmodelled> {
        if let Some(popup) = &mut self.popup {
            let key = match &mut popup.shows {
                Shows::Ask { no, .. } if item == message::NO => {
                    *no = true;
                    Key::Escape
                }
                _ => {
                    popup.ok = true;
                    Key::Return
                }
            };
            return self.take(t, Input::KeyUp(key));
        }
        self.take(t, Input::Click(point))
    }

    /// Whether the mouse's button at `point` clicks a button now (the host asks what it does
    /// first, [`Self::ask`]): the release over the one it holds, or a click in one millisecond.
    pub(super) fn clicks(&self, input: Input) -> Option<(u16, [i32; 2])> {
        let (Input::Release(point) | Input::RightRelease(point) | Input::Click(point)) = input
        else {
            return None;
        };
        let item = self.button_at(point)?;
        match self.held {
            Some(held) => (held.item == item).then_some((item, point)),
            None => matches!(input, Input::Click(_)).then_some((item, point)),
        }
    }
}
