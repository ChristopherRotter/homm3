//! A right press on the map (E24 M6 T9, *provisional*; `docs/epics/E24-design-m6.md` §6.58,
//! [`crate::popup`]): what the tile under the mouse tells while the button is held.
//!
//! The original (`tile_click_path` 0x40A5D0's right branch, `dialog_show_held` 0x530D30,
//! `popup_run_held` 0x602A40): on any player's turn, over the view, the popup shown over the map
//! with the mouse hidden, the tick alone run under it (the palettes' clock), until the right
//! button's release or the left button's press or release, which does nothing more; every other
//! message is dropped.
//!
//! Its box is a recording's ([`super::Start::popups`]) or asked of the host
//! ([`Loop::popup_asked`]), the map standing still under it as under any box ([`Told::Popup`]),
//! nothing drawn until a server's answer came.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_ui::message::{MessageBox, Open};
use h3_ui::ui::{Dialog, Shown};

use crate::hover::{COUNT, MONSTER, Tile};
use crate::live::HERO_CLASS;
use crate::popup::{Popup, PopupAsked, PopupOf};

use super::{Action, Boxed, Loop, Told, Unplayable};

impl Loop {
    /// The popup asked of the host, in play with [`crate::reach::Hosted::popups`], until the host
    /// gave it ([`Loop::give_popup`]) or the button was released.
    #[must_use]
    pub const fn popup_asked(&self) -> Option<PopupAsked> {
        self.popup_asked
    }

    /// The popup asked at [`Popup::asked`] given by the host.
    pub fn give_popup(&mut self, popup: Popup) {
        if self.popup_asked.is_some_and(|a| a.at == popup.asked) {
            self.popup_asked = None;
        }
        Arc::make_mut(&mut self.popups).push(popup);
    }

    /// A right press on the map at `t`: the popup of what stands under the mouse; nothing where
    /// none is built ([`Loop::popup_of`]).
    pub(super) fn popup(&mut self, t: u32) -> Result<(), Unplayable> {
        let Some(of) = self.popup_of() else {
            return Ok(());
        };
        match self.popups.iter().find(|p| p.asked == t) {
            // Nothing laid out: nothing shown.
            Some(popup) if popup.laid.is_none() => return Ok(()),
            Some(_) => {}
            None if self.host.as_ref().is_some_and(|h| h.popups) => {
                self.popup_asked = Some(PopupAsked {
                    at: t,
                    cell: self.rules.column_at(self.pointer),
                    selected: (self.selected_hero())
                        .and_then(|place| self.map_hero(place))
                        .and_then(|j| self.record_index(j)),
                    of,
                });
            }
            None => return self.unbuilt(Unplayable::OverView(self.pointer)),
        }
        self.cursor.shown = false;
        self.boxed = Some(Boxed {
            told: Told::Popup(t),
            open: Open::new(MessageBox {
                dialog: Dialog {
                    place: [0, 0],
                    shadow: None,
                    items: Vec::new(),
                },
                shown: Shown::default(),
            }),
            cursor: [self.cursor.kind, self.cursor.frame],
            deadline: None,
        });
        self.popup_step(t);
        Ok(())
    }

    /// Whose popup a right press at the mouse's point shows: on a tile the viewer explored the
    /// selected hero's at the view's middle on its own player's turn (lifted off its tile), a
    /// hero's or a wandering monster's.
    // stub: MCL-STUB-146 (the other tiles', the lists' and the panels' right presses)
    fn popup_of(&self) -> Option<PopupOf> {
        let hover = (self.hover.as_ref()).filter(|_| self.rules.over_view(self.pointer))?;
        let tile = self.rules.tile_at(self.view, self.pointer);
        if !hover.explored(tile) {
            return None;
        }
        let selected = self.selection();
        let middle = self.rules.column_at(self.pointer) == self.rules.middle;
        if let Some(s) = selected.filter(|s| s.lifted && middle && !self.drawn.waiting) {
            return Some(PopupOf::Hero(s.id));
        }
        match hover.current(tile, selected) {
            Some(Tile {
                class: HERO_CLASS,
                hero,
                ..
            }) => hero.map(PopupOf::Hero),
            Some(Tile {
                class: MONSTER,
                subclass,
                word,
                ..
            }) => word.map(|word| PopupOf::Monster {
                tile,
                creature: subclass,
                count: word & COUNT,
            }),
            _ => None,
        }
    }

    /// Whether a popup is held over the map.
    pub(super) fn popup_held(&self) -> bool {
        (self.boxed.as_ref()).is_some_and(|b| matches!(b.told, Told::Popup(_)))
    }

    /// A held popup's turn at `t`: its box drawn once the host gave it. Whether it is gone, none
    /// laid out.
    pub(super) fn popup_step(&mut self, t: u32) -> bool {
        let Some(Told::Popup(asked)) = self.boxed.as_ref().map(|b| &b.told) else {
            return false;
        };
        let given = (self.popups.iter()).find(|p| p.asked == *asked && p.at <= t);
        let given = given.map(|p| p.laid.clone());
        let gone = given == Some(None);
        if let Some(laid) = given {
            self.drawn.message = laid;
        }
        gone
    }

    /// An action under a held popup: the mouse's point read, the popup gone at the right button's
    /// release, a left press or a left release, which does nothing more.
    pub(super) fn popup_act(
        &mut self,
        t: u32,
        action: Action,
        fresh: bool,
    ) -> Result<(), Unplayable> {
        if let Some(at) = action.point().filter(|_| fresh) {
            self.pointer = at;
        }
        match action {
            Action::RightRelease | Action::Click(_) | Action::Press(_) | Action::Release(_) => {
                self.close_box(t, 0)
            }
            _ => Ok(()),
        }
    }

    /// The popup gone: the mouse shown again where it is (`mouse_show` 0x50D5B0), what lies under
    /// it looked at when it left its tile meanwhile (recorded: `popup-map` at 700).
    pub(super) fn popup_gone(&mut self) {
        self.popup_asked = None;
        self.cursor.shown = true;
        self.cursor.at = self.rules.drawn_at(self.pointer);
        self.moved();
    }
}
