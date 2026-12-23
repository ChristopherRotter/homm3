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
//! And the Skeleton Transformer's dialog a left click on a Necropolis's Transformer (22) opens
//! (`town_skeleton_transformer_open` 0x5D2F90, run modally, [`crate::town::transformer`]):
//!
//! - **The opening**, at once: the visitor's army, else the upper bar's (a stack selected in the
//!   upper bar gives the upper bar's even with a visitor); the host's facts ([`TransformerFacts`]:
//!   the engine's targets). No clock.
//! - **The hover** after each move and each click (the hint of what is under the mouse); **a
//!   slot's press** (a selection, a merge, a swap); **a right press** on a stack, or a left press
//!   on the selected stack, the creature type's dialog (the host's, [`Ask::CreatureType`], centred
//!   at (251, 144): held, or modal with its OK, recorded, `transformer-right`); a right press on a
//!   button, a disabled one too, its Help.txt text held, centred; **Move all** and **Convert**.
//! - **Cancel** (a click): every holding stack back, the dialog's end, its conversions' sounds cut
//!   ([`Screen::ended`], E24 M7 T9), the screen's selections
//!   cleared, the facts after it taken when the given army changed (`town_screen_refresh`: the view
//!   drawn once), the town's hover at the mouse where it moved. Since E24 M7 T6a4 the click asks
//!   the host for the dialog's work first ([`Ask::Transform`]: the engine's commands on the given
//!   army, the facts after them the host's).
//!
//! *Provisional* (M7's review list): the facts' shape.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::text::Args;

use super::windows::{Opened, WindowKit};
use super::{Ask, Input, Key, Popup, Screen, Shows, Unmodelled, Window};
use crate::garrison::Bar;
use crate::hero;
use crate::town::smith::{self, Machine, Smith};
use crate::town::transformer::{self, SLOTS, Sale, Stack, Transformer};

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

/// The Skeleton Transformer's facts, owned: the host's ([`Ask::Transformer`]: the engine's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransformerFacts {
    /// The viewing player (the colours).
    pub viewer: u8,
    /// The targets.
    pub sale: Sale,
    /// Each creature's death sound by its original number (E24 M7 T8b: the battle's asset
    /// tables', the creature record's `%skill.82M`), which its conversion plays
    /// ([`Transformer::last_converted`]); one without none.
    pub deaths: BTreeMap<u16, String>,
}

/// The Skeleton Transformer's dialog open over the screen.
#[derive(Debug)]
pub(super) struct TransformerOpen<'a> {
    pub(super) kit: WindowKit<'a>,
    /// The dialog.
    pub(super) transformer: Transformer,
    /// The given army at the opening (the facts after the end taken only when it changed).
    given: [Stack; SLOTS],
    /// The bar whose army it was given (E24 M7 T6a4: the work's).
    bar: Bar,
    /// The button its key holds: none (its buttons take no key).
    pub(super) held: Option<u16>,
    /// Each creature's death sound ([`TransformerFacts::deaths`]).
    deaths: BTreeMap<u16, String>,
    /// The death sounds it started (its +0x15C's vector, E24 M7 T9): cut at its end
    /// (`transformer_dialog_destroy` 0x565F60 stops each, 0x565FB7).
    pub(super) played: Vec<String>,
}

/// What `input` asks over the Transformer: a right press on a stack, or a left click on the
/// selected stack, its creature type's dialog; since E24 M7 T6a4 Cancel's click its work when
/// the given army changed (the engine's commands, [`Transformer::work`]).
pub(super) fn transformer_ask(open: &TransformerOpen<'_>, input: Input) -> Option<Ask> {
    let d = &open.transformer;
    let (point, held) = match input {
        Input::RightPress(point) => (point, true),
        Input::Click(point) => (point, false),
        _ => return None,
    };
    if !held && d.button_at(point) == Some(transformer::id::CANCEL) {
        return d.work().map(|steps| Ask::Transform {
            bar: open.bar,
            steps,
        });
    }
    let slot = d
        .slot_at(point)
        .filter(|&s| held || d.selected == Some(s))?;
    let (creature, _) = d.armies[slot.0][slot.1]?;
    Some(Ask::CreatureType { creature, held })
}

impl<'a> Screen<'a> {
    /// The Blacksmith's dialog of `facts` opened at `t` with `kit` (shown at once): the deadline
    /// 100 ms on, the machine standing (frame 0).
    pub(super) fn open_smith(&mut self, t: u32, kit: WindowKit<'a>, facts: SmithFacts) {
        // On another player's turn Buy disabled (E24 M8 T5b2c3b, 0x5D1E04).
        let read = smith::Facts {
            viewer: facts.viewer,
            machine: &facts.machine,
            buy: facts.buy && !self.waiting,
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
    pub(super) fn smith_end(
        &mut self,
        t: u32,
        open: &SmithOpen<'_>,
        (bought, clicked): (bool, bool),
    ) {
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

    /// The bar whose army the Transformer is given (0x5D2F90): the visitor's, else the upper
    /// bar's; the upper bar's selection, a stack's or the portrait's ([`Self::upper_chosen`]),
    /// gives the upper bar's even with a visitor. The student's rule ([`Self::own_bar`]: an ally's
    /// army is none to the engine, E10 decision 24), the upper bar's without an own one.
    pub(super) fn transformer_bar(&self) -> Bar {
        self.own_bar(true).unwrap_or(Bar::Upper)
    }

    /// The Transformer's dialog of `facts` opened at `t` with `kit` (shown at once), given the army
    /// of [`Self::transformer_bar`].
    pub(super) fn open_transformer(&mut self, t: u32, kit: WindowKit<'a>, facts: TransformerFacts) {
        let town = &self.opening.town.facts;
        let bar = self.transformer_bar();
        let side = match bar {
            Bar::Upper => town.garrison,
            Bar::Lower => town.visitor,
        };
        let mut given = [None; SLOTS];
        for (slot, &[creature, count]) in given.iter_mut().zip(side.army.unwrap_or_default()) {
            if let (Ok(creature), Ok(count)) = (u16::try_from(creature), u32::try_from(count)) {
                *slot = Some((creature, count));
            }
        }
        let mut transformer = Transformer::open(
            kit.transformer,
            (given, facts.sale),
            (facts.viewer, kit.creature_frame),
            self.opening.texts,
        );
        // On another player's turn its changing controls disabled (E24 M8 T5b2c3b, MCL-Q103 (a)),
        // and in an ally's town from afar (MCL-Q195: the ally's own garrison).
        if self.reads() {
            transformer.wait();
        }
        self.opened = Some(Opened::Transformer(Box::new(TransformerOpen {
            kit,
            transformer,
            given,
            bar,
            held: None,
            deaths: facts.deaths,
            played: Vec::new(),
        })));
        self.line("top", String::from("transformer"));
        self.changed(t);
    }

    /// A press at `point` at `t` over the Transformer (`right`: the right button's; its Cancel's
    /// click is its end): an enabled button's Help text held for the right button, Move all or
    /// Convert for the left; a stack's creature type's dialog for the right button or on the
    /// selected slot (asked first); else a slot's press; the hover again after a left press.
    pub(super) fn transformer_press(
        &mut self,
        t: u32,
        open: &mut TransformerOpen<'a>,
        point: [i32; 2],
        right: bool,
    ) {
        let texts = self.opening.texts;
        let d = &mut open.transformer;
        let button = if right {
            d.button_under(point)
        } else {
            d.button_at(point)
        };
        if let Some(button) = button {
            if right {
                let text = Transformer::help(button, texts).unwrap_or_default();
                self.window_box(t, Popup::centred(true, text));
                return;
            }
            match button {
                transformer::id::ALL => d.move_all(),
                _ => {
                    // The last changed stack's death sound at the click (E24 M7 T8b).
                    let last = d.last_converted();
                    d.convert();
                    if let Some(death) = last.and_then(|c| open.deaths.get(&c)) {
                        // Its category's one handle taken over (`play_sample`), the one before
                        // cut (E24 M7 T9).
                        self.cut(core::mem::replace(
                            &mut open.played,
                            alloc::vec![death.clone()],
                        ));
                        self.started.push(death.clone());
                    }
                }
            }
        } else {
            let Some(slot) = d.slot_at(point) else {
                return;
            };
            if right || d.selected == Some(slot) {
                if d.armies[slot.0][slot.1].is_some() {
                    self.window = Some(if right { Window::Held } else { Window::Type });
                    // The modal one the creature dialog's procedure (its vtable, 0x5F42A3), run
                    // with its deadline (`creature_dialog_run` 0x5F4801) and its idle ticks (E24
                    // M7 T9, design-m7 §7.97); the held one's loop runs none.
                    if !right {
                        self.deadline = t + h3_ui::stats::STEP_MS;
                        self.line("due", format!("{}", self.deadline));
                    }
                    self.line("top", String::from("creature"));
                    self.changed(t);
                }
                return;
            }
            // On another player's turn the slots' presses nothing (E24 M8 T5b2c3b, MCL-Q103 (a)).
            if !self.reads() {
                d.press(slot);
            }
        }
        d.hover(point, texts);
        self.changed(t);
    }

    /// The Transformer's end at `t` by Cancel's click (its buttons take no key): every holding
    /// stack back, the town the topmost, the screen's selections cleared, the facts after it taken
    /// when the given army changed, the view drawn again (`town_screen_refresh`), the town's hover
    /// at the mouse where it moved.
    ///
    /// # Errors
    /// The given army changed without the facts after it.
    pub(super) fn transformer_end(
        &mut self,
        t: u32,
        mut open: Box<TransformerOpen<'a>>,
    ) -> Result<(), Unmodelled> {
        let given = open.transformer.cancel();
        self.cut(core::mem::take(&mut open.played));
        self.opened = None;
        self.given = None;
        self.line("top", String::from("town"));
        self.end_click(t);
        if given != open.given {
            self.take_after(t, "the Transformer's work")?;
        }
        self.draw_view();
        self.hover_moved(t);
        self.changed(t);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
