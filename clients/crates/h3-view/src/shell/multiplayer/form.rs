//! The dialogs with edits over the Multiplayer dialog (E27 M2 T7; E24 M8 T7c), one shape: a ring
//! of edits, an OK enabled by what they hold, a Cancel, a status line.
//!
//! - **The hot seat's names** (`hot_seat_dialog_init` 0x511E20): eight edits, the first with the
//!   Multiplayer dialog's name and the focus; OK while two hold a name.
//! - **The Host dialog** (`multiplayer_host_dialog` 0x510060; design-m8 §8.40, §8.46): the
//!   session's name (GENRLTXT 453 at each opening) and a password; OK while the first holds text
//!   (`multiplayer_host_dialog_check` 0x510980). The password is shown and its text unused (our
//!   server has none: MCL-Q116).
//! - **Search's** (`multiplayer_search` 0x511660), the Host dialog's layout built again: the
//!   server's address and a password, both empty; the original never reads that password either.
//!   Its address edit has an id of the client's ([`ADDRESS`]: the original's 501 again), its hint
//!   being another.
//!
//! **An edit's keys** (`hot_seat_edit_key` 0x50DF60, `multiplayer_edit_key` 0x50DE50, alike):
//! Shift and Tab, and Up, to the previous; Tab, Enter and Down to the next; any other to the edit;
//! then OK checked. In the client's profile Enter presses an enabled OK (CLT-Q107, decision 22,
//! the Host dialog's and Search's likewise, *provisional*); with OK disabled it moves on.
//!
//! **The room:** 19 characters in the Host dialog's edits and Search's (20 with the terminator).
//! In the client's profile Search's address takes more ([`ADDRESS_LIMIT`]: a name and a port do
//! not fit 19). An edit whose text takes more lines than its one takes no character more
//! (`edit_key` 0x5BB05D: a character typed is taken back when the text before it, not with it, takes
//! more than one, `text_line_count` 0x4B5820 at the box's width): a text wider than its box is
//! wrapped by its last character, and the box, a line high, shows its first line alone, cut where
//! it is full (`text_draw`'s last line; E24 M8 T10, design-m8 §8.58). Only the 198 pixels of these
//! two dialogs' edits can be too few: the hot seat's hold 20 of the widest letter.

use alloc::string::String;
use alloc::vec::Vec;

use h3_assets::fnt::Font;
use h3_render::Bugs;
use h3_render::text::line_count;
use h3_ui::edit::{self, Edit, Scan};
use h3_ui::text::encode_1252;
use h3_ui::ui::{Dialog, Draw, Item};

use super::{HOT_SEAT_CANCEL, HOT_SEAT_STATUS, LIMIT, NAMES, OK, Part, TITLE, Texts, set_disabled};
use crate::shell::keys::{Command, Context};

/// The Host dialog's first edit: the session's name (501).
pub const SESSION: u16 = 501;
/// The Host dialog's second edit, and Search's: the password (502).
pub const PASSWORD: u16 = 502;
/// The Host dialog's OK, and Search's (505: Enter).
pub const HOST_OK: u16 = 505;
/// The Host dialog's Cancel, and Search's (506: Escape).
pub const HOST_CANCEL: u16 = 506;
/// The Host dialog's status line, and Search's (507).
pub const HOST_STATUS: u16 = 507;
/// The Host dialog's labels (no id there: the client's), over the first and the second edit.
pub const HOST_LABELS: [u16; 2] = [1504, 1505];
/// Search's address edit (501 there again: an id of the client's, for its own hint).
pub const ADDRESS: u16 = 1506;

/// The Host dialog's edits' room with the terminator (`multiplayer_host_dialog`'s two 20s).
pub const HOST_LIMIT: usize = 20;
/// Search's address's room in the client's profile (*provisional*: what fits its box).
pub const ADDRESS_LIMIT: usize = 64;

/// Which dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The hot seat's names.
    HotSeat,
    /// The Host dialog.
    Host,
    /// Search's.
    Search,
}

impl Which {
    /// Its OK, its Cancel and its status line.
    const fn ids(self) -> [u16; 3] {
        match self {
            Self::HotSeat => [OK, HOT_SEAT_CANCEL, HOT_SEAT_STATUS],
            Self::Host | Self::Search => [HOST_OK, HOST_CANCEL, HOST_STATUS],
        }
    }
}

/// A dialog with edits, open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Form {
    pub(super) part: Part,
    which: Which,
    /// The edits by id, in their ring's order.
    edits: Vec<(u16, Edit)>,
    /// The edit with the focus.
    focus: usize,
    /// A right press's popup open, by item.
    pub(super) help: Option<u16>,
    bugs: Bugs,
}

impl Form {
    /// The dialog `which` as it opens from the layout's `dialog`, over the Multiplayer dialog
    /// holding `name`: the first edit with the focus, OK checked.
    pub(super) fn new(
        which: Which,
        mut dialog: Dialog,
        name: &str,
        texts: &Texts,
        bugs: Bugs,
    ) -> Self {
        let (edits, labels): (Vec<_>, Vec<_>) = match which {
            Which::HotSeat => {
                let mut edits: Vec<_> = NAMES.map(|id| (id, Edit::new("", LIMIT))).into();
                edits[0].1 = Edit::new(name, LIMIT);
                (edits, Vec::from([(TITLE, texts.title.clone())]))
            }
            Which::Host => (
                Vec::from([
                    (SESSION, Edit::new(&texts.session, HOST_LIMIT)),
                    (PASSWORD, Edit::new("", HOST_LIMIT)),
                ]),
                labelled(&texts.host_labels),
            ),
            Which::Search => {
                for item in &mut dialog.items {
                    if let Item::Label(l) = item
                        && l.id == SESSION
                    {
                        l.id = ADDRESS;
                    }
                }
                let room = match bugs {
                    Bugs::Original => HOST_LIMIT,
                    Bugs::Fixed => ADDRESS_LIMIT,
                };
                (
                    Vec::from([
                        (ADDRESS, Edit::new("", room)),
                        (PASSWORD, Edit::new("", HOST_LIMIT)),
                    ]),
                    labelled(&texts.search_labels),
                )
            }
        };
        let mut part = Part::new(dialog, which.ids()[2], bugs);
        part.shown.texts.extend(labels);
        let mut form = Self {
            part,
            which,
            edits,
            focus: 0,
            help: None,
            bugs,
        };
        form.focus_on(0);
        form
    }

    /// Which dialog it is.
    #[must_use]
    pub const fn which(&self) -> Which {
        self.which
    }

    /// Where it takes its keys.
    #[must_use]
    pub const fn context(&self) -> Context {
        match self.which {
            Which::HotSeat => Context::HotSeat,
            Which::Host | Which::Search => Context::HostDialog,
        }
    }

    /// What the edits hold, the empty ones left out, in order (the hot seat's names:
    /// `hot_seat_names_store` 0x512470).
    #[must_use]
    pub fn names(&self) -> Vec<String> {
        self.edits
            .iter()
            .map(|(_, edit)| edit.text())
            .filter(|t| !t.is_empty())
            .map(String::from)
            .collect()
    }

    /// The text of the first edit (the session's name, the address).
    #[must_use]
    pub fn first(&self) -> &str {
        self.edits.first().map_or("", |(_, edit)| edit.text())
    }

    /// Whether OK is enabled.
    #[must_use]
    pub fn ok_enabled(&self) -> bool {
        !self.part.shown.state(self.ok()).disabled
    }

    /// The edit with the focus.
    #[must_use]
    pub const fn focus(&self) -> usize {
        self.focus
    }

    /// Its OK.
    pub(super) const fn ok(&self) -> u16 {
        self.which.ids()[0]
    }

    /// Its Cancel.
    const fn cancel(&self) -> u16 {
        self.which.ids()[1]
    }

    /// OK enabled while more than one edit holds a name (the hot seat's, `hot_seat_edit_check`
    /// 0x50DEE0), or the first holds text (`multiplayer_host_dialog_check` 0x510980).
    fn check(&mut self) {
        let enabled = match self.which {
            Which::HotSeat => self.names().len() > 1,
            Which::Host | Which::Search => !self.first().is_empty(),
        };
        let ok = self.ok();
        set_disabled(&mut self.part.shown, ok, !enabled);
    }

    /// The focus to edit `to` (`edit_focus_next` 0x510850, `_previous` 0x510870; a press's
    /// `dialog_set_focus` 0x5FF490).
    fn focus_on(&mut self, to: usize) {
        self.focus = to;
        for (k, (_, edit)) in self.edits.iter_mut().enumerate() {
            edit.set_focus(k == to);
        }
        self.check();
    }

    /// The focus to the edit after (`true`) or before the focused one in the ring.
    fn ring(&mut self, next: bool) {
        let step = if next { 1 } else { self.edits.len() - 1 };
        self.focus_on((self.focus + step) % self.edits.len());
    }

    /// The edit at `point`, if one is there, given the focus.
    pub(super) fn press_edit(&mut self, point: [i32; 2]) -> bool {
        let at = self.part.item_at(point);
        let found = self.edits.iter().position(|&(id, _)| Some(id) == at);
        if let Some(to) = found
            && to != self.focus
        {
            self.focus_on(to);
        }
        found.is_some()
    }

    /// The edit with the focus.
    fn focused(&mut self) -> &mut Edit {
        &mut self.edits[self.focus].1
    }

    /// A character the window's text input typed, to the focused edit, unless its text is wrapped
    /// already (measured in `font`): whether its text changed.
    pub(super) fn typed(&mut self, c: char, font: &Font) -> bool {
        if self.wrapped(font) {
            return false;
        }
        let before = self.focused().clone();
        self.focused().typed(c);
        self.check();
        *self.focused() != before
    }

    /// Whether the focused edit's text takes more than one line of its box: it takes no character
    /// more.
    fn wrapped(&self, font: &Font) -> bool {
        let (id, edit) = &self.edits[self.focus];
        let width = match self.part.dialog.item(*id) {
            Some(Item::Label(l)) => i64::from(l.size[0]),
            _ => i64::MAX,
        };
        line_count(font, &encode_1252(edit.text()).0, width, self.bugs) > 1
    }

    /// A key down `scan` to the focused edit in the original's profile (`hot_seat_edit_key`
    /// 0x50DF60, `multiplayer_edit_key` 0x50DE50): whether it took it. A character to a text
    /// wrapped already ([`Form::wrapped`], in `font`) is taken and changes nothing.
    pub(super) fn edit_key(&mut self, scan: Scan, font: &Font) -> bool {
        match (scan.code, scan.shift) {
            (edit::TAB, true) | (edit::UP, _) => self.ring(false),
            (edit::TAB | edit::RETURN | edit::DOWN, _) => self.ring(true),
            _ if edit::types(scan) && self.wrapped(font) => {}
            _ => {
                if !self.focused().key(scan) {
                    return false;
                }
                self.check();
            }
        }
        true
    }

    /// A key table's command to the focused edit and the ring in the client's profile (E27 M2
    /// T7b): whether it took it. OK's with OK disabled moves on (Enter's, as the original's);
    /// with OK enabled it is OK's hotkey (CLT-Q107).
    pub(super) fn edit_command(&mut self, command: Option<Command>) -> bool {
        match command {
            Some(Command::Edit(caret)) => {
                self.focused().caret_key(caret);
                self.check();
            }
            Some(Command::Ring(next)) => self.ring(next),
            Some(Command::Dialog(id)) if id == self.ok() && !self.ok_enabled() => self.ring(true),
            _ => return false,
        }
        true
    }

    /// A key down: the focused edit takes it first (by `scan` in the original's profile, by
    /// `command` in the client's), its text measured in `font`.
    pub(super) fn takes_key(
        &mut self,
        scan: Option<Scan>,
        command: Option<Command>,
        font: &Font,
    ) -> bool {
        match self.bugs {
            Bugs::Original => scan.is_some_and(|s| self.edit_key(s, font)),
            Bugs::Fixed => self.edit_command(command),
        }
    }

    /// The button `command` presses here, if it is one of this dialog's.
    pub(super) fn button_of(&self, command: Option<Command>) -> Option<u16> {
        match command {
            Some(Command::Dialog(id)) if [self.ok(), self.cancel()].contains(&id) => Some(id),
            _ => None,
        }
    }

    /// Its shadow and items as they are.
    pub(super) fn draws(&self, players: &str) -> Vec<Draw> {
        self.part
            .draws(players, self.edits.iter().map(|(id, edit)| (*id, edit)))
    }
}

/// The Host dialog's labels with their texts `labels`.
fn labelled(labels: &[String; 2]) -> Vec<(u16, String)> {
    HOST_LABELS
        .into_iter()
        .zip(labels.iter().cloned())
        .collect()
}

#[cfg(test)]
mod tests;
