//! The hero screen's inputs (E24 M6 T3b2a to T3c1; design §6.7 to §6.10): the screen on the map
//! with its buttons' input, the army's selection and the split mode (`hero_screen_selected_slot`
//! 0x697738, `hero_screen_split_mode` 0x698A44), and what shows over it.
//!
//! The original's rules (`hero_screen_proc` 0x4DD2D0, T3c1 read its left press and its buttons'
//! clicks but the artifacts'):
//! - **A mouse move** over another item than at the last ([`Open::moved`]): the status line its
//!   text ([`super::hint_selected`] with the selection).
//! - **A press** (0x200/12, 0x200/14): every one makes the next move write the line again. The
//!   right button's box held while it is ([`super::pressed`]: a question modal). The left
//!   button's: a button there goes down (its click at the release); an army slot (0x4DD962):
//!   nothing selected, a stack selected (its frame, Split enabled, the hover again); the selected
//!   one again its creature dialog, modal, its Dismiss offered for more than one stack, the split
//!   mode off; another slot in the split mode or with Shift held, empty or of the same creature,
//!   the split dialog of both slots (neither flag), the split mode off; else a merge, move or
//!   swap (the engine's `Move`, which does each; the split mode **kept**, as the original keeps
//!   it). Every one of these ends with nothing selected, the frames drawn again, Split disabled
//!   and the hover again. A kingdom row with nothing selected (0x4DE358): that hero's screen. Any
//!   other item its OK box ([`super::pressed`]).
//! - **A click** (0x200/13, the left button released over a button; after it, by the mouse, the
//!   hover again over what is under it, *provisional*): Loose and Tight the
//!   formation, Tactics the flag toggled (the engine's commands; the refresh after them keeps the
//!   selection and disables Split, as `hero_screen_refresh` does), Split the split mode on (the
//!   frames drawn), Dismiss its question (GENRLTXT 23, a yes/no box centred) whose yes closes the
//!   screen with the dismissal (`hero_screen_show` 0x4E19B0: `hero_leave_game` after the close),
//!   Exit the close. The hotkeys: L, T, B, D, Q, Enter and Escape (Exit's).
//! - **The frames** (`hero_screen_army` 0x4D97F0): an empty slot's shown in the split mode alone;
//!   the selected slot's shown out of it alone; in it every slot's of the selected creature but
//!   the selected one's.
//!
//! *Not built:* the artifacts' presses (T3c2), the Quest Log (unplaced at M6 T0: its click does
//! nothing, `MCL-STUB-103`), the Spell Book's (T5).

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_protocol::wire::game::{ArmyCommand, Formation, GameCommand, GameObservation, Manage};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, Key, MessageBox, Outcome, Style};
use h3_ui::split::Answer as SplitAnswer;
use h3_ui::stats::{Memory, StatsLayout};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Draw, Item};

use super::{
    BOX_DISMISS, DISMISS, EXIT, FRAMES, LAST_FRAME, LIST, LIST_FRAME, LOOSE, Pressed, QUESTS, SIZE,
    SLOTS, SPLIT, STATUS, Screen, TACTICS, TIGHT, Told, hint_selected, pressed, quick_view,
};
use crate::creature::{self, At, HERO_SCREEN, Sources};
use crate::split::{self, Shared};
use crate::status::StatusArt;

/// The hotkeys' scan codes (set 1): L Loose, T Tight, B Tactics, D Dismiss, Q the Quest Log
/// (`hero_screen_create` 0x4DE710's buttons).
const KEY_L: u8 = 0x26;
const KEY_T: u8 = 0x14;
const KEY_B: u8 = 0x30;
const KEY_D: u8 = 0x20;
const KEY_Q: u8 = 0x10;

/// What the host opens over the screen (a press's or a click's), laid out and given back with
/// [`Open::give`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opening {
    /// A box of this style: a left press's OK box, a right press's held one (`Style::Popup`), a
    /// question (`Style::OkCancel`, modal by either button).
    Told(Told, Style),
    /// The creature dialog of the stack at this slot at [`HERO_SCREEN`] (`creature_dialog`
    /// 0x4C6C50 from 0x4DDA3F): run modally with its Dismiss offered as `dismiss` says (the left
    /// press on the selected stack), or `held` while the right button is (no buttons).
    Creature {
        /// The slot.
        slot: u8,
        /// Its Dismiss offered.
        dismiss: bool,
        /// Held (the right press's).
        held: bool,
    },
    /// The split dialog of the selected stack and the target (`split_dialog` 0x449E90 from
    /// 0x4DDB72, neither flag).
    Split(Shared),
    /// The listed hero at this place in its quick view, held at [`super::QUICK_AT`].
    Quick(usize),
}

/// What shows over the screen (an [`Opening`] laid out by the host): every input is its until it
/// closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Child {
    /// An OK box or a question, modal.
    Told(message::Open),
    /// A box, the creature dialog or a quick view held by the right button: drawn until its
    /// release.
    Held(MessageBox),
    /// The creature dialog run modally (with its Dismiss's question).
    Creature(Box<creature::Open>),
    /// The split dialog.
    Split(Box<split::Open>),
}

/// What an input did to the screen, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The screen changed: draw it again.
    Changed,
    /// Open this over the screen: the host lays it out and gives it back ([`Open::give`]).
    Open(Opening),
    /// The engine's command the host sends (a move, a split or a stack's dismissal; the
    /// formation; the tactics flag), then gives the screen the engine's view again
    /// ([`Open::refresh`]) whether the engine took it or not.
    Command(GameCommand),
    /// The listed hero at this place: the host shows its screen ([`Open::show`]).
    Hero(usize),
    /// Dismiss's yes: the host closes the screen, then sends the hero's dismissal
    /// (`hero_screen_show` 0x4E19B0).
    Dismiss,
    /// Exit: the host closes the screen.
    Exit,
}

/// What a question's yes does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    /// Nothing (a combination's: T3c2).
    Nothing,
    /// The hero's dismissal.
    Dismiss,
}

/// The screen on the map: its window and buttons' input, what it shows, the item under the mouse
/// at the last move (the window manager's +0x3C), the selected slot and the split mode, what
/// shows over it and the item a click's end hovers again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The laid-out screen ([`super::layout`]) and its buttons' input.
    pub window: message::Open,
    /// What it shows ([`super::of`]).
    pub screen: Screen,
    last: Option<Option<u16>>,
    selected: Option<u8>,
    split: bool,
    child: Option<Child>,
    asked: Asked,
    after: Option<Option<u16>>,
    point: [i32; 2],
    again: bool,
    memory: Memory,
}

/// The split dialog `open`'s `answer` as the screen takes it: its OK's counts the engine's command
/// (none when they are as before), its Cancel none; else (`Err`) its answer as it is.
fn split_result(open: &split::Open, answer: SplitAnswer) -> Result<Option<GameCommand>, Answer> {
    match answer {
        SplitAnswer::Nothing => Err(Answer::Nothing),
        SplitAnswer::Changed => Err(Answer::Changed),
        SplitAnswer::Ok(after) => Ok(open.command(after)),
        SplitAnswer::Cancel => Ok(None),
    }
}

impl Open {
    /// The screen `window` showing `screen`, no mouse move yet, nothing selected, the split mode
    /// off (`hero_screen_show` 0x4E183F); the creature dialogs it opens remembering in `memory`.
    #[must_use]
    pub fn new(window: MessageBox, screen: Screen, memory: Memory) -> Self {
        Self {
            window: message::Open::new(window),
            screen,
            last: None,
            selected: None,
            split: false,
            child: None,
            asked: Asked::Nothing,
            after: None,
            point: [-1, -1],
            again: false,
            memory,
        }
    }

    /// What shows over the screen, if anything.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// What shows over the screen, to change what it draws (a recording's creature's frame).
    pub const fn child_mut(&mut self) -> Option<&mut Child> {
        self.child.as_mut()
    }

    /// The memory the creature dialogs it opens use.
    pub const fn memory(&mut self) -> &mut Memory {
        &mut self.memory
    }

    /// The selected slot and the split mode.
    #[must_use]
    pub const fn selection(&self) -> (Option<u8>, bool) {
        (self.selected, self.split)
    }

    /// The item a mouse move at `point` on the screen names (`dialog_item_message` 0x5FE4F0's
    /// type 4: the newest whose area holds it and whose state has the flag 2): the last in the
    /// executable's order whose area holds it, a hidden one (the refresh's flag 4: an empty worn
    /// position, an army slot's frame) and a disabled one (0x1000: Dismiss, Tactics, Split, the
    /// backpack's arrows) too. The kingdom's rows past its heroes lose the flag 2
    /// (`hero_screen_list_slot` 0x4E1600): the background under them shows the same nothing.
    #[must_use]
    pub fn item_at(&self, point: [i32; 2]) -> Option<u16> {
        self.window.message.dialog.item_at(point).map(Item::id)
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

    /// The status line's text over item `id` with the selection (`hero_screen_hover` 0x4DB660).
    fn hover(&mut self, id: Option<u16>, texts: &Catalogue) {
        let selected = self.selected.map(|s| (s, self.split));
        let text = hint_selected(&self.screen, id, selected, texts);
        self.window.message.shown.texts.insert(STATUS, text);
    }

    /// The mouse moved to `point`: over what shows over the screen, its own; else a button the
    /// mouse holds follows it; else over another item than at the last move, the status line
    /// takes that item's text (items 114 and 115 drawn again). Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2], texts: &Catalogue) -> bool {
        self.point = point;
        if let Some(child) = &mut self.child {
            return match child {
                Child::Told(open) => open.moved(point) != Outcome::Nothing,
                Child::Held(_) => false,
                Child::Creature(open) => {
                    let button = open.moved(point) != creature::Answer::Nothing;
                    open.hover(&mut self.memory, point) || button
                }
                Child::Split(open) => {
                    let button = open.dialog.moved(point) != SplitAnswer::Nothing;
                    open.dialog.hover(point) || button
                }
            };
        }
        if self.window.holds_mouse() {
            return self.window.moved(point) != Outcome::Nothing;
        }
        let now = self.item_at(point);
        if self.last == Some(now) {
            return false;
        }
        self.last = Some(now);
        self.hover(now, texts);
        true
    }

    /// A button pressed at `point`, the right (`right`) or the left, Shift held or not: what
    /// shows over the screen takes the left; else the right one's box ([`pressed`]); else a
    /// button there goes down, an army slot's select, view, move or split, a kingdom row its
    /// hero's screen, any other item its OK box. As every 0x200 message (0x4DD3BC), it makes the
    /// next mouse move write the status line again, over the same item too.
    pub fn press(
        &mut self,
        point: [i32; 2],
        (right, shift): (bool, bool),
        texts: &Catalogue,
    ) -> Answer {
        self.last = None;
        self.point = point;
        if self.child.is_some() {
            return if right {
                Answer::Nothing
            } else {
                self.child_press(point, texts)
            };
        }
        if self.window.holds_mouse() {
            return Answer::Nothing;
        }
        let Some(id) = self.item_at(point) else {
            return Answer::Nothing;
        };
        if right {
            return match pressed(&self.screen, id, true, texts) {
                Some(Pressed::Told(told)) => {
                    let style = if told.asks {
                        Style::OkCancel
                    } else {
                        Style::Popup
                    };
                    self.asked = Asked::Nothing;
                    Answer::Open(Opening::Told(told, style))
                }
                Some(Pressed::Creature(slot)) => Answer::Open(Opening::Creature {
                    slot,
                    dismiss: false,
                    held: true,
                }),
                Some(Pressed::Quick(k)) => Answer::Open(Opening::Quick(k)),
                None => Answer::Nothing,
            };
        }
        if self.window.message.dialog.button_at(point).is_some() {
            return match self.window.press(point) {
                Outcome::Nothing => Answer::Nothing,
                _ => Answer::Changed,
            };
        }
        match id {
            FRAMES..=LAST_FRAME => self.army_press(id, shift, texts),
            LIST..LIST_FRAME => {
                let k = usize::from(id - LIST);
                if self.selected.is_none() && k < self.screen.heroes.len() {
                    Answer::Hero(k)
                } else {
                    Answer::Nothing
                }
            }
            // The left button's boxes are OK boxes (a question is a right press's).
            _ => match pressed(&self.screen, id, false, texts) {
                Some(Pressed::Told(told)) => {
                    self.asked = Asked::Nothing;
                    Answer::Open(Opening::Told(told, Style::Ok))
                }
                _ => Answer::Nothing,
            },
        }
    }

    /// The left press at `point` over what shows over the screen.
    fn child_press(&mut self, point: [i32; 2], texts: &Catalogue) -> Answer {
        match &mut self.child {
            Some(Child::Told(open)) => {
                let outcome = open.press(point);
                self.box_answer(outcome)
            }
            Some(Child::Creature(open)) => {
                let answer = open.press(point);
                self.creature_answer(answer, texts)
            }
            Some(Child::Split(open)) => {
                let answer = open.dialog.press(point);
                let result = split_result(open, answer);
                self.split_done(result, texts)
            }
            Some(Child::Held(_)) | None => Answer::Nothing,
        }
    }

    /// The left press on army slot item `id` (0x4DD962), Shift held or not.
    fn army_press(&mut self, id: u16, shift: bool, texts: &Catalogue) -> Answer {
        let slot = u8::try_from(id - FRAMES).unwrap_or(u8::MAX);
        let stack = |s: u8| self.screen.army.get(usize::from(s)).copied().flatten();
        let Some(selected) = self.selected else {
            if stack(slot).is_some() {
                self.selected = Some(slot);
                self.frames();
                self.window
                    .message
                    .shown
                    .states
                    .entry(SPLIT)
                    .or_default()
                    .disabled = false;
            }
            // The hover again (0x4DDA77).
            self.hover(Some(id), texts);
            return Answer::Changed;
        };
        self.after = Some(Some(id));
        if selected == slot {
            self.split = false;
            let stacks = self.screen.army.iter().flatten().count();
            return Answer::Open(Opening::Creature {
                slot,
                dismiss: stacks > 1,
                held: false,
            });
        }
        let same = stack(slot)
            .zip(stack(selected))
            .is_some_and(|((a, _), (b, _))| a == b);
        if (self.split || shift) && (stack(slot).is_none() || same) {
            self.split = false;
            return Answer::Open(Opening::Split(Shared::from((
                self.screen.hero,
                selected,
                slot,
            ))));
        }
        let at = |s: u8| At::from((self.screen.hero, s)).slot();
        Answer::Command(GameCommand::Manage {
            manage: Manage::Army {
                command: ArmyCommand::Move {
                    from: at(selected),
                    to: at(slot),
                },
            },
        })
    }

    /// The left button released: what shows over the screen takes it; else the button it held
    /// clicks ([`Self::clicked`]).
    pub fn release(&mut self, texts: &Catalogue) -> Answer {
        match &mut self.child {
            Some(Child::Told(open)) => {
                let outcome = open.release();
                return self.box_answer(outcome);
            }
            Some(Child::Creature(open)) => {
                let answer = open.release();
                return self.creature_answer(answer, texts);
            }
            Some(Child::Split(open)) => {
                let answer = open.dialog.release();
                let result = split_result(open, answer);
                return self.split_done(result, texts);
            }
            Some(Child::Held(_)) => return Answer::Nothing,
            None => {}
        }
        let outcome = self.window.release();
        let answer = self.window_answer(outcome, texts);
        // The mouse's click on a button: the hover again over what is under it once the click
        // is done (*provisional*: observed, the recording `tactics-off`; the move's source not
        // read, presumably the system's at the button's release of the mouse).
        if matches!(outcome, Outcome::Closed(_)) {
            match answer {
                Answer::Command(_) => self.again = true,
                Answer::Changed | Answer::Nothing => self.hover_point(texts),
                _ => {}
            }
        }
        answer
    }

    /// The hover again over the item under the mouse's last point.
    fn hover_point(&mut self, texts: &Catalogue) {
        let id = self.item_at(self.point);
        self.last = Some(id);
        self.hover(id, texts);
    }

    /// The right button released: the box or dialog it held closes.
    pub fn right_release(&mut self) -> Answer {
        if matches!(self.child, Some(Child::Held(_))) {
            self.child = None;
            return Answer::Changed;
        }
        Answer::Nothing
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): the
    /// split dialog's; Enter the OK's and Escape the Cancel's of a box or the creature dialog over
    /// the screen; else a button's hotkey goes down (L, T, B, D, Q; Enter and Escape Exit's).
    pub fn key(&mut self, scan: Scan, by: &str, texts: &Catalogue) -> Answer {
        let key = match scan.code {
            RETURN => Some(Key::Ok),
            ESCAPE => Some(Key::Cancel),
            _ => None,
        };
        match &mut self.child {
            Some(Child::Split(open)) => {
                let answer = open.dialog.key(scan, by);
                let result = split_result(open, answer);
                return self.split_done(result, texts);
            }
            Some(Child::Told(open)) => {
                let Some(key) = key else {
                    return Answer::Nothing;
                };
                let outcome = open.key(key, by);
                return self.box_answer(outcome);
            }
            Some(Child::Creature(open)) => {
                let Some(key) = key else {
                    return Answer::Nothing;
                };
                let answer = open.key(key, by);
                return self.creature_answer(answer, texts);
            }
            Some(Child::Held(_)) => return Answer::Nothing,
            None => {}
        }
        let id = match scan.code {
            RETURN | ESCAPE => EXIT,
            KEY_L => LOOSE,
            KEY_T => TIGHT,
            KEY_B => TACTICS,
            KEY_D => DISMISS,
            KEY_Q => QUESTS,
            _ => return Answer::Nothing,
        };
        match self.window.key_on(id, by) {
            Outcome::Nothing => Answer::Nothing,
            _ => Answer::Changed,
        }
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, by: &str, texts: &Catalogue) -> Answer {
        match &mut self.child {
            Some(Child::Split(open)) => {
                let answer = open.dialog.key_up(by);
                let result = split_result(open, answer);
                self.split_done(result, texts)
            }
            Some(Child::Told(open)) => {
                let outcome = open.key_up(by);
                self.box_answer(outcome)
            }
            Some(Child::Creature(open)) => {
                let answer = open.key_up(by);
                self.creature_answer(answer, texts)
            }
            Some(Child::Held(_)) => Answer::Nothing,
            None => {
                let outcome = self.window.key_up(by);
                self.window_answer(outcome, texts)
            }
        }
    }

    /// A character typed (the window's text input): the split dialog's focused edit's.
    pub fn typed(&mut self, c: char, texts: &Catalogue) -> Answer {
        match &mut self.child {
            Some(Child::Split(open)) => {
                let answer = open.dialog.typed(c);
                let result = split_result(open, answer);
                self.split_done(result, texts)
            }
            _ => Answer::Nothing,
        }
    }

    /// The screen's own button's `outcome`: its click ([`Self::clicked`]).
    fn window_answer(&mut self, outcome: Outcome, texts: &Catalogue) -> Answer {
        match outcome {
            Outcome::Closed(id) => self.clicked(id, texts),
            Outcome::Changed => Answer::Changed,
            Outcome::Nothing => Answer::Nothing,
        }
    }

    /// Button `id` clicked (0x4DD403's switch; Exit by the dialog's own procedure).
    fn clicked(&mut self, id: u16, texts: &Catalogue) -> Answer {
        let hero = self.screen.hero;
        let manage = |manage: Manage| Answer::Command(GameCommand::Manage { manage });
        match id {
            LOOSE | TIGHT => {
                let tight = id == TIGHT;
                if tight == self.screen.tight {
                    // The same formation: the refresh shows nothing new but Split disabled.
                    self.disable_split();
                    return Answer::Changed;
                }
                let formation = if tight {
                    Formation::Tight
                } else {
                    Formation::Loose
                };
                manage(Manage::Formation { hero, formation })
            }
            TACTICS => manage(Manage::Tactics {
                hero,
                on: !self.screen.tactics,
            }),
            SPLIT => {
                self.split = true;
                self.frames();
                Answer::Changed
            }
            DISMISS => {
                self.asked = Asked::Dismiss;
                Answer::Open(Opening::Told(
                    Told::plain(texts.text(BOX_DISMISS, &Args::new())),
                    Style::OkCancel,
                ))
            }
            EXIT => Answer::Exit,
            // stub: MCL-STUB-103 (the hero screen's Quest Log, the quest log unplaced)
            _ => Answer::Nothing,
        }
    }

    /// `child` laid out by the host for the [`Answer::Open`] it was asked: shown over the screen
    /// until it closes; none (it did not lay out) ends the press at once, as one closed.
    pub fn give(&mut self, child: Option<Child>, texts: &Catalogue) -> Answer {
        match child {
            Some(child) => self.child = Some(child),
            None => self.close_child(texts),
        }
        Answer::Changed
    }

    /// The box's `outcome`: its close ends the press; a question's yes does what it asked.
    fn box_answer(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(id) => {
                self.child = None;
                let asked = core::mem::replace(&mut self.asked, Asked::Nothing);
                if asked == Asked::Dismiss && id == message::YES {
                    return Answer::Dismiss;
                }
                Answer::Changed
            }
        }
    }

    /// The creature dialog's `answer`: its close ends the press (nothing selected after it),
    /// its dismissal is the engine's command.
    fn creature_answer(&mut self, answer: creature::Answer, texts: &Catalogue) -> Answer {
        match answer {
            creature::Answer::Nothing => Answer::Nothing,
            creature::Answer::Changed => Answer::Changed,
            creature::Answer::Closed(_) => {
                self.child = None;
                self.pending_end(texts);
                Answer::Changed
            }
            creature::Answer::Dismissed(command) => {
                self.child = None;
                Answer::Command(command)
            }
        }
    }

    /// The split dialog's `result`: its OK's command, or the press's end when it has none.
    fn split_done(
        &mut self,
        result: Result<Option<GameCommand>, Answer>,
        texts: &Catalogue,
    ) -> Answer {
        let command = match result {
            Ok(command) => command,
            Err(answer) => return answer,
        };
        self.child = None;
        match command {
            Some(command) => Answer::Command(command),
            None => {
                self.pending_end(texts);
                Answer::Changed
            }
        }
    }

    /// What shows over the screen gone without a command: the press's end when one waits.
    fn close_child(&mut self, texts: &Catalogue) {
        self.child = None;
        self.pending_end(texts);
    }

    /// The press's end when a press on the army waits for it: nothing selected, the frames
    /// drawn again, Split disabled (0x4DDB77 to 0x4DDBC8, the refresh after the view's dialog),
    /// the hover again over the item pressed (0x4DDA77).
    fn pending_end(&mut self, texts: &Catalogue) {
        if let Some(after) = self.after.take() {
            self.selected = None;
            self.frames();
            self.disable_split();
            self.hover(after, texts);
        }
    }

    /// The screen after the host's command (an [`Answer::Command`]): `window` laid out again
    /// from the engine's view and `screen` what it shows now, the status line kept; then the
    /// press's end when one waits (nothing selected, Split disabled, the hover again over its
    /// item), else the selection's frames as they were (the refresh keeps them, Split disabled:
    /// `hero_screen_refresh` 0x4E2194).
    pub fn refresh(&mut self, window: MessageBox, screen: Screen, texts: &Catalogue) {
        let status = self.status().into();
        self.window = message::Open::new(window);
        self.screen = screen;
        self.window.message.shown.texts.insert(STATUS, status);
        if self.selected.is_some_and(|s| {
            self.screen
                .army
                .get(usize::from(s))
                .copied()
                .flatten()
                .is_none()
        }) {
            self.selected = None;
        }
        self.frames();
        if let Some(after) = self.after.take() {
            self.selected = None;
            self.frames();
            self.hover(after, texts);
        } else if core::mem::take(&mut self.again) {
            self.hover_point(texts);
        }
    }

    /// Another hero's screen (a kingdom row's [`Answer::Hero`]): `window` and `screen` its,
    /// laid out by the host; the split mode kept (0x4DE38F to 0x4DE3CE changes only the hero),
    /// the status line kept.
    pub fn show(&mut self, window: MessageBox, screen: Screen) {
        let status = self.status().into();
        self.window = message::Open::new(window);
        self.screen = screen;
        self.window.message.shown.texts.insert(STATUS, status);
        self.frames();
    }

    /// Split disabled (0x200/5 with 0x4008).
    fn disable_split(&mut self) {
        self.window
            .message
            .shown
            .states
            .entry(SPLIT)
            .or_default()
            .disabled = true;
    }

    /// The army's selection frames (`hero_screen_army` 0x4D97F0).
    fn frames(&mut self) {
        let creature = |s: usize| self.screen.army.get(s).copied().flatten().map(|(c, _)| c);
        let selected = self.selected.map(usize::from);
        let chosen = selected.and_then(creature);
        let states = &mut self.window.message.shown.states;
        for s in 0..SLOTS {
            let shown = match (creature(s), selected) {
                (None, _) => self.split,
                (Some(_), Some(at)) if at == s => !self.split,
                (Some(c), Some(_)) => self.split && chosen == Some(c),
                (Some(_), None) => false,
            };
            let id = FRAMES + u16::try_from(s).unwrap_or(u16::MAX);
            states.entry(id).or_default().hidden = !shown;
        }
    }

    /// The draw list of the screen and what shows over it, the player's colours from `players`.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<Draw> {
        let message = &self.window.message;
        let mut draws = message.dialog.draws(&message.shown, players);
        let boxed = |m: &MessageBox| m.dialog.draws(&m.shown, players);
        match &self.child {
            Some(Child::Told(open)) => draws.extend(boxed(&open.message)),
            Some(Child::Held(held)) => draws.extend(boxed(held)),
            Some(Child::Creature(open)) => {
                draws.extend(boxed(&open.modal.open.message));
                if let Some(asked) = &open.asked {
                    draws.extend(boxed(&asked.message));
                }
            }
            Some(Child::Split(open)) => draws.extend(open.dialog.draws(players)),
            None => {}
        }
        draws
    }

    /// The boxes shown, the screen's first, then each over it (`[x, y, width, height]`): what a
    /// recording compares.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let rect = |m: &MessageBox, size: Option<[i32; 2]>| {
            let [x, y] = m.dialog.place;
            let [w, h] = size.or(m.dialog.shadow).unwrap_or_default();
            [x, y, w, h]
        };
        let mut boxes = vec![rect(&self.window.message, Some(SIZE))];
        match &self.child {
            Some(Child::Told(open)) => boxes.push(rect(&open.message, None)),
            Some(Child::Held(held)) => boxes.push(rect(held, None)),
            Some(Child::Creature(open)) => {
                boxes.push(rect(&open.modal.open.message, None));
                if let Some(asked) = &open.asked {
                    boxes.push(rect(&asked.message, None));
                }
            }
            Some(Child::Split(open)) => boxes.push(rect(&open.dialog.window.message, None)),
            None => {}
        }
        boxes
    }
}

/// What a child of an [`Opening`] needs that the screen does not hold: the game's sources, the
/// creature dialog's and the split dialog's layouts, the quick view's, the boxes' layout (fonts
/// and pictures: the host's), the viewing player.
#[derive(Clone, Copy)]
pub struct Kit<'a> {
    /// The game's sources.
    pub sources: &'a Sources<'a>,
    /// The creature dialog's layout.
    pub stats: &'a StatsLayout,
    /// The pictures' sizes of morale's and luck's descriptions.
    pub sizes: [[i32; 2]; 2],
    /// The Dismiss's question of the creature dialog laid out (`creature::question`).
    pub question: &'a MessageBox,
    /// The split dialog's layout.
    pub split: &'a h3_ui::split::SplitLayout,
    /// The quick view's dialog (the layout's `hero_quick_view`) and the status window's art.
    pub quick: (&'a Dialog, &'a StatusArt),
    /// A box laid out by its style (its fonts and picture decoded by the host); none when its
    /// picture is not built.
    pub told: &'a dyn Fn(&Told, Style) -> Option<MessageBox>,
    /// The viewing player (the colours).
    pub player: u8,
}

impl core::fmt::Debug for Kit<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Kit")
            .field("player", &self.player)
            .finish_non_exhaustive()
    }
}

/// The child of `opening` over `open` laid out from `view` with `kit`: a box (modal, or held for
/// a right press's popup), the creature dialog at [`HERO_SCREEN`] (modal or held), the split
/// dialog at its own place, a quick view held; none when it does not lay out.
#[must_use]
pub fn child(
    open: &mut Open,
    kit: &Kit<'_>,
    view: &GameObservation,
    opening: Opening,
) -> Option<Child> {
    let hero = open.screen.hero;
    match opening {
        Opening::Told(told, style) => {
            let laid = (kit.told)(&told, style)?;
            Some(if style == Style::Popup {
                Child::Held(laid)
            } else {
                Child::Told(message::Open::new(laid))
            })
        }
        Opening::Creature {
            slot,
            dismiss,
            held,
        } => {
            let dialog = creature::open(
                kit.sources,
                view,
                ((hero, slot).into(), !held, (dismiss && !held, None)),
                (kit.stats, HERO_SCREEN, kit.player, kit.sizes),
                kit.question.clone(),
                open.memory(),
            )?;
            Some(if held {
                Child::Held(dialog.modal.open.message)
            } else {
                Child::Creature(Box::new(dialog))
            })
        }
        Opening::Split(shared) => split::open(kit.sources, view, shared, (kit.split, kit.player))
            .map(|open| Child::Split(Box::new(open))),
        Opening::Quick(k) => {
            let quick = open.screen.quick.get(k)?;
            let (dialog, art) = kit.quick;
            Some(Child::Held(MessageBox {
                dialog: dialog.clone(),
                shown: quick_view(art, quick, kit.sources.catalogue),
            }))
        }
    }
}
