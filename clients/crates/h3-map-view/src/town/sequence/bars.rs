//! The bars' moves on the town screen (E24 M7 T3b, `docs/epics/E24-design-m7.md` §7.22):
//! `town_garrison_click` 0x5D4C10's modes in the hover's mode, read whole (E09 T21, T62; M6 T1c2;
//! T3b the heroes'), each asked of the host before it is played ([`Screen::ask`]):
//!
//! - **A portrait** (the crest's 100, the upper portrait's 122 and its frame 123, the lower's 124
//!   and 125): with nothing or a stack selected its select (mode 0: "Select %s (in garrison)",
//!   "(visiting)"; "Empty" with no hero, no mode), with a portrait selected `town_hero_hover`
//!   0x5C7250 (`garrison::Hints::heroes`: the hero screen 4, the visitor in 7, the garrison hero
//!   out 8, the swap 9). A portrait's select replaces a stack's and disables Split (0x5D4CA2).
//! - **The moves** (a stack's merge 2 and move or swap 3, the heroes' 7, 8, 9; Space's 9): the
//!   host's command, then its facts after it taken as a switch's (the view kept) or, for the
//!   heroes', a refusal's OK box (GENRLTXT 276, 19, 20: `town_hero_in_click` 0x5D5150 and
//!   `town_hero_out_click` 0x5D5220, `message_box` style 1 centred) given by the host
//!   ([`Screen::refuse`]); then the click's end (0x5D509F: nothing selected, the split mode off,
//!   both bars drawn again, Split disabled) and the hover again at the click's point
//!   (`town_screen_proc` 0x5D420F, the click's message): a box's at its close.
//! - **The windows** (the creature dialog of mode 1 at (119, 20) with its Dismiss for a bar
//!   without a hero or an army of more than one stack, 0x5D4D28; the split dialog of mode 5 at
//!   (177, 20), the split mode off at its opening): laid out by the host ([`Screen::give_child`]:
//!   M6's `crate::creature`, `crate::split`), every input theirs until they close, the town's
//!   procedure held (no frame step); a command they answer (the split's OK, the dismissal's yes)
//!   asked of the host as a move's; their close the click's end. The creature dialog leaves the
//!   mouse's cursor at `crdeflt.def`'s frame 1 (recorded: `castle-dismiss`).
//! - **The hero screen** (mode 4): not built (M6 T3): asked of the host, which shows its notice
//!   in play; refused as [`Unmodelled`] in a sequence.
//!
//! The owner tests are the hovers' (every bar the screen player's here, *provisional*).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::GameCommand;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message::{self, Outcome};
use h3_ui::split::Answer as SplitAnswer;
use h3_ui::stats::Memory;
use h3_ui::ui::Draw;

use super::{ADVENTURE, ARROW, Cursor, DEFAULT, Input, Key, Popup, Screen, Unmodelled, drawn_at};
use crate::army::{self, Child};
use crate::creature;
use crate::garrison::{Bar, Mode};
use crate::town::hover::Under;

/// The upper bar's crest (`crest58.def`), shown without a garrison hero.
const CREST: u16 = 0x64;

/// The heroes' moves (`TownCommand::Heroes`: TWN-ROW-002 to -004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heroes {
    /// The visitor into the garrison (mode 7, `Enter`).
    Enter,
    /// The garrison hero out onto the entrance (mode 8, `Leave`).
    Leave,
    /// The two swapped (mode 9 and Space, `Swap`).
    Swap,
}

/// What an input asks of the host before the screen plays it (E24 M7 T3b): the engine's command
/// whose facts after it the host gives ([`Screen::give`]; a heroes' refusal [`Screen::refuse`]),
/// a window the host lays out ([`Screen::give_child`]), the hero screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// A stack moved onto a slot (modes 2 and 3: merged, moved or swapped; the engine's `Move`).
    Move {
        /// The selected stack's bar and slot.
        from: (Bar, u8),
        /// The target's.
        to: (Bar, u8),
    },
    /// The heroes' move.
    Heroes(Heroes),
    /// The split dialog of the selected stack onto the target (mode 5).
    Split {
        /// The selected stack's bar and slot.
        from: (Bar, u8),
        /// The target's.
        to: (Bar, u8),
    },
    /// The creature dialog of a stack (mode 1), its Dismiss offered or not.
    View {
        /// The stack's bar and slot.
        at: (Bar, u8),
        /// The Dismiss offered.
        dismiss: bool,
    },
    /// The hero screen of the bar's hero (mode 4).
    Hero(Bar),
    /// A window's command (the split dialog's OK, the creature dialog's dismissal).
    Command(GameCommand),
}

/// What an input did to the window over the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Done {
    /// Nothing shown changed.
    Nothing,
    /// It changed.
    Changed,
    /// It closed with no command (the OK, Cancel, the question's no then the OK).
    Closed,
    /// It closed with the engine's command.
    Command(GameCommand),
}

/// The bar whose portrait (or the upper's crest) is item `id`, if one is (`town_screen_hover`'s
/// switch 0x5C7977: 100 and 122 to 123 the upper, 124 to 125 the lower).
#[must_use]
pub(super) fn portrait_of(id: u16) -> Option<Bar> {
    let (upper, lower) = (Bar::Upper.ids(), Bar::Lower.ids());
    if id == CREST || id == upper.portrait || id == upper.portrait_frame {
        Some(Bar::Upper)
    } else if id == lower.portrait || id == lower.portrait_frame {
        Some(Bar::Lower)
    } else {
        None
    }
}

/// `input` given to the window `child` (its hover remembering in `memory`): the mouse's moves
/// its hover, a click its press then its release, Enter and Escape its keys.
fn child_step(child: &mut Child, memory: &mut Memory, input: Input) -> Done {
    let key = |k: Key| match k {
        Key::Return => Some((Scan::plain(RETURN), message::Key::Ok, "Return")),
        Key::Escape => Some((Scan::plain(ESCAPE), message::Key::Cancel, "Escape")),
        _ => None,
    };
    let creature = |answer: creature::Answer| match answer {
        creature::Answer::Nothing => Done::Nothing,
        creature::Answer::Changed => Done::Changed,
        // The Upgrade's close is T6's (the notice of a window not built: none here).
        creature::Answer::Closed(_) => Done::Closed,
        creature::Answer::Dismissed(command) => Done::Command(command),
    };
    let split = |open: &crate::split::Open, answer: SplitAnswer| match army::split_result(open, answer)
    {
        Ok(Some(command)) => Done::Command(command),
        Ok(None) => Done::Closed,
        Err(army::Answer::Nothing) => Done::Nothing,
        Err(_) => Done::Changed,
    };
    let outcome = |o: Outcome| match o {
        Outcome::Nothing => Done::Nothing,
        Outcome::Changed => Done::Changed,
        Outcome::Closed(_) => Done::Closed,
    };
    let either = |a: Done, b: Done| match a {
        Done::Nothing => b,
        Done::Changed if b == Done::Nothing => Done::Changed,
        Done::Changed => b,
        done => done,
    };
    match (child, input) {
        (Child::Creature(open), Input::Pointer(point)) => {
            let button = open.moved(point) != creature::Answer::Nothing;
            if open.hover(memory, point) || button {
                Done::Changed
            } else {
                Done::Nothing
            }
        }
        (Child::Creature(open), Input::Click(point)) => {
            let pressed = creature(open.press(point));
            match pressed {
                Done::Closed | Done::Command(_) => pressed,
                _ => either(pressed, creature(open.release())),
            }
        }
        (Child::Creature(open), Input::Press(point)) => creature(open.press(point)),
        (Child::Creature(open), Input::Release(_)) => creature(open.release()),
        (Child::Creature(open), Input::KeyDown(k)) => match key(k) {
            Some((_, k, by)) => creature(open.key(k, by)),
            None => Done::Nothing,
        },
        (Child::Creature(open), Input::KeyUp(k)) => match key(k) {
            Some((.., by)) => creature(open.key_up(by)),
            None => Done::Nothing,
        },
        (Child::Split(open), Input::Pointer(point)) => {
            let button = open.dialog.moved(point) != SplitAnswer::Nothing;
            if open.dialog.hover(point) || button {
                Done::Changed
            } else {
                Done::Nothing
            }
        }
        (Child::Split(open), Input::Click(point)) => {
            let answer = open.dialog.press(point);
            let pressed = split(open, answer);
            match pressed {
                Done::Closed | Done::Command(_) => pressed,
                _ => {
                    let answer = open.dialog.release();
                    either(pressed, split(open, answer))
                }
            }
        }
        (Child::Split(open), Input::Press(point)) => {
            let answer = open.dialog.press(point);
            split(open, answer)
        }
        (Child::Split(open), Input::Release(_)) => {
            let answer = open.dialog.release();
            split(open, answer)
        }
        (Child::Split(open), Input::KeyDown(k)) => match key(k) {
            Some((scan, _, by)) => {
                let answer = open.dialog.key(scan, by);
                split(open, answer)
            }
            None => Done::Nothing,
        },
        (Child::Split(open), Input::KeyUp(k)) => match key(k) {
            Some((.., by)) => {
                let answer = open.dialog.key_up(by);
                split(open, answer)
            }
            None => Done::Nothing,
        },
        (Child::Notice(open), Input::Pointer(point)) => outcome(open.moved(point)),
        (Child::Notice(open), Input::Click(point)) => {
            let pressed = outcome(open.press(point));
            match pressed {
                Done::Closed => pressed,
                _ => either(pressed, outcome(open.release())),
            }
        }
        (Child::Notice(open), Input::Press(point)) => outcome(open.press(point)),
        (Child::Notice(open), Input::Release(_)) => outcome(open.release()),
        (Child::Notice(open), Input::KeyDown(k)) => match key(k) {
            Some((_, k, by)) => outcome(open.key(k, by)),
            None => Done::Nothing,
        },
        (Child::Notice(open), Input::KeyUp(k)) => match key(k) {
            Some((.., by)) => outcome(open.key_up(by)),
            None => Done::Nothing,
        },
        (Child::Held(_), _) | (_, Input::RightPress(_) | Input::RightRelease(_)) => Done::Nothing,
    }
}

/// Whether `child` asks its question (the creature dialog's Dismiss's: a message box).
fn asks(child: Option<&Child>) -> bool {
    matches!(child, Some(Child::Creature(open)) if open.asked.is_some())
}

impl Screen<'_> {
    /// What playing `input` now asks of the host first (the module's documentation): a window's
    /// command it would answer; a click's move, window or hero screen in the mode its hover at
    /// the click's point sets; Space's swap with both heroes; none for anything else.
    #[must_use]
    pub fn ask(&self, input: Input) -> Option<Ask> {
        if let Some(child) = &self.child {
            let (mut child, mut memory) = (child.clone(), self.memory);
            return match child_step(&mut child, &mut memory, input) {
                Done::Command(command) => Some(Ask::Command(command)),
                _ => None,
            };
        }
        if self.popup.is_some() || self.switch.is_some() {
            return None;
        }
        match input {
            Input::Click(point) => self.ask_click(point),
            Input::KeyUp(Key::Space) => self.both().then_some(Ask::Heroes(Heroes::Swap)),
            _ => None,
        }
    }

    /// A click's ask at `point` (`town_garrison_click` in the mode its hover sets there).
    fn ask_click(&self, point: [i32; 2]) -> Option<Ask> {
        let Under::Item(item) = self.under(point) else {
            return None;
        };
        if let Some(target) = crate::garrison::slot_of(item) {
            let selected = self.selected?;
            return match self.bar_hover(target).1 {
                Mode::Merge | Mode::Move => Some(Ask::Move {
                    from: selected,
                    to: target,
                }),
                Mode::Split => Some(Ask::Split {
                    from: selected,
                    to: target,
                }),
                Mode::View => Some(Ask::View {
                    at: target,
                    dismiss: self.dismissed(target.0),
                }),
                _ => None,
            };
        }
        let bar = portrait_of(item)?;
        match self.portrait_hover(bar).1 {
            Mode::Hero => Some(Ask::Hero(bar)),
            Mode::In => Some(Ask::Heroes(Heroes::Enter)),
            Mode::Out => Some(Ask::Heroes(Heroes::Leave)),
            Mode::Swap => Some(Ask::Heroes(Heroes::Swap)),
            _ => None,
        }
    }

    /// Whether the creature dialog of a stack of `bar` offers its Dismiss (the town screen's flag
    /// 0, 0x5D4D28): a bar without a hero (the town's own garrison), or an army of more than one
    /// stack.
    fn dismissed(&self, bar: Bar) -> bool {
        let facts = &self.opening.town.facts;
        let side = match bar {
            Bar::Upper => facts.garrison,
            Bar::Lower => facts.visitor,
        };
        let stacks = side
            .army
            .unwrap_or_default()
            .iter()
            .filter(|[creature, _]| *creature >= 0)
            .count();
        side.hero.is_none() || stacks > 1
    }

    /// Whether both heroes stand (Space's test, 0x5D4A7F).
    fn both(&self) -> bool {
        let facts = &self.opening.town.facts;
        facts.garrison.hero.is_some() && facts.visitor.hero.is_some()
    }

    /// The next heroes' move refused with an OK box of `text` (E24 M7 T3b: the host's, from the
    /// engine's refusal in play, from the sequence in a recording): no facts taken for it.
    pub fn refuse(&mut self, text: String) {
        self.refusals.push_back(text);
    }

    /// The window the host laid out for the next click that opens one ([`Ask::View`],
    /// [`Ask::Split`]); none when it could not lay it out (the click then ends at once).
    pub fn give_child(&mut self, child: Option<Child>) {
        self.child_next = Some(child);
    }

    /// The window over the screen, if one shows.
    #[must_use]
    pub const fn child(&self) -> Option<&Child> {
        self.child.as_ref()
    }

    /// The draws of the window over the screen in the colours of `players` (`PLAYERS.PAL`): the
    /// creature dialog and its question, the split dialog, a notice.
    #[must_use]
    pub fn child_draws(&self, players: &str) -> Vec<Draw> {
        let boxed = |m: &message::MessageBox| m.dialog.draws(&m.shown, players);
        match &self.child {
            Some(Child::Creature(open) | Child::Held(open)) => {
                let mut draws = boxed(&open.modal.open.message);
                if let Some(asked) = &open.asked {
                    draws.extend(boxed(&asked.message));
                }
                draws
            }
            Some(Child::Split(open)) => open.dialog.draws(players),
            Some(Child::Notice(open)) => boxed(&open.message),
            None => Vec::new(),
        }
    }

    /// A notice over the screen (play's: the hero screen's, M6 T3's), its OK closing it as a
    /// window's.
    pub fn notice(&mut self, open: message::Open) {
        let t = self.now;
        self.child = Some(Child::Notice(open));
        self.line("top", String::from("message"));
        self.box_cursor(t, 0);
    }

    /// The hover over the portrait of `bar` (`town_screen_hover`'s cases 0x5C797E, 0x5C7A65): with
    /// a portrait selected `town_hero_hover` (none without the selected portrait's hero); else the
    /// select of its hero (mode 0; the text the panel's, `hover::item_text`) or nothing without
    /// one. The text none: the panel's.
    pub(super) fn portrait_hover(&self, bar: Bar) -> (Option<String>, Mode) {
        let facts = &self.opening.town.facts;
        if let Some(selected) = self.portrait {
            let heroes = (facts.garrison.hero, facts.visitor.hero);
            return match self.hints.heroes((selected, bar), heroes) {
                Some((text, mode)) => (Some(text), mode),
                None => (None, Mode::None),
            };
        }
        let hero = match bar {
            Bar::Upper => facts.garrison.hero,
            Bar::Lower => facts.visitor.hero,
        };
        (None, if hero.is_some() { Mode::Select } else { Mode::None })
    }

    /// A left click on a bar slot in the hover's mode: the select (the stack selected, a portrait
    /// unselected, its frame shown, Split enabled), then the hover again at `point`; a move
    /// ([`Self::moved`]); a window ([`Self::open_child`]); a refusal or nothing does nothing.
    pub(super) fn bar_click(
        &mut self,
        t: u32,
        item: u16,
        point: [i32; 2],
    ) -> Result<(), Unmodelled> {
        match self.mode {
            Mode::Select => {
                self.selected = crate::garrison::slot_of(item);
                self.portrait = None;
                self.changed(t);
                self.hover(t, point);
                Ok(())
            }
            Mode::Merge | Mode::Move => self.moved(t, point, false),
            Mode::View | Mode::Split => self.open_child(t, point),
            _ => Ok(()),
        }
    }

    /// A left click on a portrait in the hover's mode: its select (the portrait selected, a stack
    /// unselected, Split disabled), then the hover again; the heroes' moves ([`Self::moved`]);
    /// the hero screen not modelled; nothing else.
    pub(super) fn portrait_click(&mut self, t: u32, point: [i32; 2]) -> Result<(), Unmodelled> {
        let Under::Item(item) = self.under(point) else {
            return Ok(());
        };
        let bar = portrait_of(item);
        match self.mode {
            Mode::Select => {
                self.portrait = bar;
                self.selected = None;
                self.changed(t);
                self.hover(t, point);
                Ok(())
            }
            Mode::In | Mode::Out | Mode::Swap => self.moved(t, point, true),
            Mode::Hero => Err(Unmodelled {
                at: t,
                what: String::from("the hero screen"),
            }),
            _ => Ok(()),
        }
    }

    /// A move at `t` clicked at `point` (the heroes' when `heroes`): refused with the host's box
    /// (a heroes' move only: the click's end at its close), else the facts after it taken, the
    /// click's end and the hover again at the click's point.
    fn moved(&mut self, t: u32, point: [i32; 2], heroes: bool) -> Result<(), Unmodelled> {
        if heroes && let Some(text) = self.refusals.pop_front() {
            self.ending = Some(point);
            self.show(t, Popup::centred(false, text));
            return Ok(());
        }
        self.take_after(t, "a bar's move")?;
        self.end_click(t);
        self.hover(t, point);
        Ok(())
    }

    /// The facts after a change at `t` taken from the host's ([`Screen::give`]), the screen's view
    /// and click map kept (a move's or Space's: the same town).
    pub(super) fn take_after(&mut self, t: u32, what: &str) -> Result<(), Unmodelled> {
        let mut next = self.after.pop_front().ok_or_else(|| Unmodelled {
            at: t,
            what: format!("{what} without the facts after it"),
        })?;
        let town = &mut self.opening.town;
        core::mem::swap(&mut next.view, &mut town.view);
        core::mem::swap(&mut next.map, &mut town.map);
        *town = next;
        self.taken += 1;
        Ok(())
    }

    /// The click's end at `t` (0x5D509F): nothing selected, the split mode off, both bars drawn
    /// again (their frames by [`Self::over`]), Split disabled.
    pub(super) fn end_click(&mut self, t: u32) {
        self.selected = None;
        self.portrait = None;
        if self.split {
            self.split = false;
            self.line("split", String::from("0"));
        }
        self.changed(t);
    }

    /// The window a click at `point` in mode 1 or 5 opens at `t`, as the host laid it out
    /// ([`Self::give_child`]): shown, the town's procedure held; the split dialog with the split
    /// mode off. None laid out: the click's end at once.
    fn open_child(&mut self, t: u32, point: [i32; 2]) -> Result<(), Unmodelled> {
        let given = self.child_next.take().ok_or_else(|| Unmodelled {
            at: t,
            what: String::from("a bar's window not laid out by the host"),
        })?;
        let Some(child) = given else {
            self.end_click(t);
            self.hover(t, point);
            return Ok(());
        };
        let kind = match &child {
            Child::Split(_) => {
                if self.split {
                    self.split = false;
                    self.line("split", String::from("0"));
                }
                "split"
            }
            Child::Creature(_) | Child::Held(_) => "creature",
            Child::Notice(_) => "message",
        };
        self.child = Some(child);
        self.ending = Some(point);
        self.line("top", String::from(kind));
        self.changed(t);
        Ok(())
    }

    /// `input` at `t` given to the window over the screen: its question's box shown or gone (the
    /// box's cursor, `message_box`'s), its command's facts taken; at its close the town the
    /// topmost again, the click's end and the hover at the click's point; the creature dialog's
    /// close leaves the mouse's cursor at `crdeflt.def`'s frame 1 (recorded, not read).
    pub(super) fn child_input(&mut self, t: u32, input: Input) -> Result<(), Unmodelled> {
        if let Input::Pointer(point) | Input::Click(point) | Input::Press(point) = input {
            self.pointer = point;
        }
        let asked = asks(self.child.as_ref());
        let Some(child) = self.child.as_mut() else {
            return Ok(());
        };
        let creature = matches!(child, Child::Creature(_));
        let notice = matches!(child, Child::Notice(_));
        let done = child_step(child, &mut self.memory, input);
        match done {
            Done::Nothing => return Ok(()),
            Done::Changed => {
                let now = asks(self.child.as_ref());
                if now && !asked {
                    self.line("top", String::from("message"));
                    self.box_cursor(t, 0);
                } else if asked && !now {
                    self.line("top", String::from("creature"));
                }
                self.changed(t);
                return Ok(());
            }
            Done::Command(_) => self.take_after(t, "a window's command")?,
            Done::Closed => {}
        }
        self.child = None;
        self.line("top", String::from("town"));
        if creature {
            self.box_cursor(t, 1);
        }
        if notice {
            // Play's notice (the hero screen's): the town's cursor back, no click's end.
            self.cursor = Cursor {
                kind: ADVENTURE,
                frame: ARROW,
                at: drawn_at(self.opening.bugs, self.pointer),
            };
            self.cursor_line(t);
            return Ok(());
        }
        self.end_click(t);
        if let Some(point) = self.ending.take() {
            self.hover(t, point);
        }
        Ok(())
    }

    /// The mouse's cursor at `t` the default type's (`crdeflt.def`) frame `frame`.
    fn box_cursor(&mut self, t: u32, frame: u32) {
        self.cursor = Cursor {
            kind: DEFAULT,
            frame,
            at: drawn_at(self.opening.bugs, self.pointer),
        };
        self.cursor_line(t);
    }
}
