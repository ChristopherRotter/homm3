//! The town-only services' windows over the town screen (E24 M7 T6a3;
//! `docs/epics/E24-design-m7.md` §7.37 to §7.39): the Blacksmith's dialog a left click on a
//! Blacksmith (16) or a Stronghold's Ballista Yard (22) opens with a visitor
//! (`town_blacksmith_buy` 0x5D1D30, run modally over the town screen, [`crate::town::smith`]):
//!
//! - **The opening**, at once (no fade): the host's facts ([`SmithFacts`]: the machine, Buy
//!   enabled), the frames' deadline (`frame_deadline` 0x698998, shared) 100 ms on.
//! - **The clock** (`blacksmith_dialog_proc` at each message and each idle millisecond): once the
//!   clock passes the deadline, the deadline moved on by 100 ms or the lateness and the machine's
//!   frame on by one (the Ballista's and the Ammo Cart's standing groups hold one frame: it never
//!   moves, design §7.38).
//! - **The hover**, **a right press** (any item: the machine artifact's description held at
//!   (−1, 28), no picture, `blacksmith_dialog_right_click` 0x5D1AA0), **Cancel** (a click, or
//!   Escape's release: the dialog's end, the town's hover at the mouse after a click; nothing of
//!   the screen drawn again) and **Buy** (a click, or Enter's release: the host's purchase first,
//!   [`Ask::BuyMachine`]; the dialog's end, then TCOMMAND 31's box centred, no hover at its close:
//!   the status bar keeps the click's text). The town's resource bar is drawn again after the box
//!   (0x5D394F): the host's.
//!
//! *Provisional* (M7's review list): the facts' shape.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;

use h3_ui::text::Args;

use super::windows::{Opened, WindowKit};
use super::{Ask, Input, Key, Popup, Screen, Shows};
use crate::hero;
use crate::town::smith::{self, Machine, Smith};

/// The Blacksmith's frame clock's period (`blacksmith_dialog_proc`, §7.37).
pub const SMITH_STEP_MS: u32 = 100;

/// The Blacksmith's facts, owned: the host's ([`Ask::Smith`]: the engine's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmithFacts {
    /// The viewing player (the colours).
    pub viewer: u8,
    /// The building clicked (its original id: the purchase's).
    pub building: u8,
    /// The machine it sells.
    pub machine: Machine,
    /// The frames of the machine's standing group.
    pub frames: u32,
    /// Buy enabled (a human current player with the gold whose visitor lacks the machine).
    pub buy: bool,
}

/// The Blacksmith's dialog open over the screen.
#[derive(Debug)]
pub(super) struct SmithOpen<'a> {
    pub(super) kit: WindowKit<'a>,
    /// The dialog.
    pub(super) smith: Smith,
    pub(super) facts: SmithFacts,
    /// The button its key holds (it acts at the release).
    pub(super) held: Option<u16>,
}

/// What `input` asks over the Blacksmith's dialog: Buy's click (enabled) or Enter's release while
/// it holds Buy the machine's purchase.
pub(super) fn smith_ask(open: &SmithOpen<'_>, input: Input) -> Option<Ask> {
    let buys = match input {
        Input::Click(point) => open.smith.under(point) == Some(smith::id::BUY),
        Input::KeyUp(Key::Return | Key::Escape) => open.held == Some(smith::id::BUY),
        _ => false,
    };
    buys.then_some(Ask::BuyMachine(open.facts.building))
}

/// The button Enter (`escape` false) or Escape presses over the Blacksmith's dialog: Buy (none
/// while it is disabled), Cancel.
pub(super) fn smith_key(open: &SmithOpen<'_>, escape: bool) -> Option<u16> {
    if escape {
        Some(smith::id::CANCEL)
    } else {
        open.smith.buys().then_some(smith::id::BUY)
    }
}

/// The box a press at `point` shows over the Blacksmith's dialog (`right`: the right button's):
/// on any item the right press's machine artifact's description, held at (−1, 28); a left press
/// none (its buttons act at the click).
pub(super) fn smith_press(
    open: &SmithOpen<'_>,
    point: [i32; 2],
    right: bool,
    texts: &h3_ui::text::Catalogue,
) -> Option<Popup> {
    open.smith.under(point).filter(|_| right)?;
    let text = hero::artifact_text(texts, open.facts.machine.artifact, None);
    Some(Popup {
        held: true,
        shows: Shows::Message {
            text,
            picture: None,
            at: [-1, hero::BOX_TOP],
        },
        ok: false,
    })
}

impl<'a> Screen<'a> {
    /// The Blacksmith's dialog of `facts` opened at `t` with `kit` (shown at once): the deadline
    /// 100 ms on, the machine standing (frame 0).
    pub(super) fn open_smith(&mut self, t: u32, kit: WindowKit<'a>, facts: SmithFacts) {
        let read = smith::Facts {
            viewer: facts.viewer,
            machine: &facts.machine,
            buy: facts.buy,
        };
        let smith = Smith::open(kit.smith, &read, self.opening.texts);
        self.opened = Some(Opened::Smith(Box::new(SmithOpen {
            kit,
            smith,
            facts,
            held: None,
        })));
        self.line("top", String::from("smith"));
        self.deadline = t + SMITH_STEP_MS;
        self.line("due", format!("{}", self.deadline));
        self.line("machine", String::from("0"));
        self.changed(t);
    }

    /// The Blacksmith's frame steps due by `t` (its procedure's, at each message and each
    /// millisecond): the deadline moved on by 100 ms or by the lateness, the machine's frame on by
    /// one; the dialog drawn when it moved.
    pub(super) fn smith_due(&mut self, t: u32) {
        let Some(Opened::Smith(open)) = &mut self.opened else {
            return;
        };
        let (mut stepped, mut moved) = (false, false);
        while t >= self.deadline {
            self.deadline += (t - self.deadline).max(SMITH_STEP_MS);
            moved |= open.smith.step(open.facts.frames);
            stepped = true;
        }
        let frame = open.smith.frame;
        if stepped {
            self.line("due", format!("{}", self.deadline));
        }
        if moved {
            self.line("machine", format!("{frame}"));
        }
    }

    /// The Blacksmith's dialog ended at `t` (`bought`: by Buy, the host's purchase made; `clicked`:
    /// by a click, else at its key's release): the town the topmost, nothing of the screen drawn
    /// again; after Buy TCOMMAND 31's box with the machine's singular name, centred (no hover at
    /// its close); after Cancel's click the town's hover at the mouse where it moved.
    pub(super) fn smith_end(&mut self, t: u32, open: &SmithOpen<'_>, (bought, clicked): (bool, bool)) {
        self.opened = None;
        self.given = None;
        self.line("top", String::from("town"));
        if bought {
            let texts = self.opening.texts;
            let name = smith::name(&open.facts.machine, texts);
            let text = texts.text(smith::KEYS[5], &Args::new().text("name", &name));
            self.clicked_box = true;
            self.show(t, Popup::centred(false, text));
            return;
        }
        if clicked {
            self.hover_moved(t);
        }
        self.changed(t);
    }
}
