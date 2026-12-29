//! A box another player's machine tells over the dialog that is open (E24 M6 T9,
//! `docs/epics/E24-design-m6.md` §6.60, §6.61; read: `dialog_proc_base` 0x41B1C0 and
//! `town_screen_proc` 0x5D3293 read the network on, and the handler answers at once what no dialog
//! keeps, design-m8 §8.25): a gift of resources, another player out of the game. [`Over`] is the
//! dialog [`super::host`] hosts, with that box on top.
//!
//! - **One box at a time:** every such box closes by itself (its deadline 0x697784), and a box with a
//!   deadline reads no network (`message_box_proc` 0x4F0944): the next is told after it, and what
//!   closes the dialog waits for it too.
//! - **The dialog under it stands still** (the box's own loop runs): no pass of its own, no input
//!   but the right button's release (a popup it held as the box came) and the modifier keys.
//! - **When it opens:** at once, a held popup or no; while a button is held down not before its
//!   release (a button's own loop, `def_button_message` 0x45641C, reads no network).
//! - **Its picture held by the right button** tells what it is over the box (E24 L12,
//!   `choice_frame_popup` 0x4F0B20): the mouse hidden until the release or a left press, no other input
//!   taken, the box's own time standing still.

use h3_map_view::ending::{Fact, Notice};
use h3_map_view::finds::Gain;
use h3_map_view::sound::Cue;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::message::{self, Key as BoxKey, MessageBox, Outcome};

use super::{Attended, Closed, Dialog, Input, MODIFIERS, Telling};
use crate::paint::Painter;

/// The box told, open: when it closes by itself, the host's ms; what its close adds to the map's
/// resource bar.
pub(super) struct Told {
    open: message::Open,
    /// What each picture's right press tells, its text laid out.
    helps: Vec<(String, MessageBox)>,
    until: Option<u64>,
    adds: [i32; 7],
}

/// A dialog with the box told over it.
pub(crate) struct Over<'d> {
    under: &'d mut dyn Attended,
    pub(super) told: Option<Told>,
    /// Why the dialog closes once the box did.
    kept: Option<&'static str>,
    /// What is held down, as its inputs left it: the mouse's left button, the keys.
    pressed: bool,
    held: Vec<Key>,
    /// The mouse as its last input left it.
    at: [i32; 2],
    /// The mouse where the box took it, given to the dialog after it.
    moved: Option<(i32, i32)>,
    /// What a gift's close gave the map since last asked ([`Dialog::enlisted`]).
    given: Option<Gain>,
    changed: bool,
    lines: Vec<String>,
    heard: Vec<String>,
}

/// Whether `key`'s release is the dialog's under the box too: what a popup or a press reads.
fn its_own(key: Key) -> bool {
    key == Key::RightButton || MODIFIERS.contains(&key)
}

impl Told {
    /// The box with what each of its pictures' right press tells (none for a picture that tells
    /// nothing).
    pub(super) fn with_helps(self, helps: Vec<Option<(String, MessageBox)>>) -> Self {
        let texts = helps.iter().map(|help| help.as_ref().map(|h| h.0.clone()));
        let open = self.open.with_helps(texts.collect::<Vec<_>>());
        let helps = helps.into_iter().flatten().collect();
        Self {
            open,
            helps,
            ..self
        }
    }

    /// When it closes by itself: not while its picture's text is held.
    fn due(&self) -> Option<u64> {
        self.until.filter(|_| !self.open.describes())
    }

    /// A right press at `at`: the picture's text there held over the box.
    fn hold(&mut self, at: [i32; 2]) -> Outcome {
        let text = self.open.help(at);
        let laid = text.and_then(|text| self.helps.iter().find(|(t, _)| t == text));
        let Some((_, laid)) = laid else {
            return Outcome::Nothing;
        };
        self.open.hold(laid.clone());
        Outcome::Changed
    }
}

impl<'d> Over<'d> {
    /// `under` with nothing told yet.
    pub(crate) fn new(under: &'d mut dyn Attended) -> Self {
        Self {
            under,
            told: None,
            kept: None,
            pressed: false,
            held: Vec::new(),
            at: [-1; 2],
            moved: None,
            given: None,
            changed: false,
            lines: Vec::new(),
            heard: Vec::new(),
        }
    }

    /// The box over the dialog, as its button stands.
    pub(crate) fn message(&self) -> Option<&MessageBox> {
        self.told.as_ref().map(|told| &told.open.message)
    }

    /// What the right button holds over it: its picture's text.
    pub(crate) fn popup(&self) -> Option<&MessageBox> {
        self.told.as_ref()?.open.boxes().nth(1)
    }

    /// The next box told at the host's `now` opened, laid out by `painter`: none over another, nor
    /// while a button is held down. `waiting`: on another player's turn, whose gifts the map's
    /// resource bar has not (the viewer's own turn began with them).
    ///
    /// # Errors
    /// Its fonts or pictures do not decode.
    pub(crate) fn tell(
        &mut self,
        painter: &mut Painter<'_>,
        now: u64,
        waiting: bool,
    ) -> Result<(), String> {
        let holds = self.pressed || self.held.iter().any(|&k| !its_own(k));
        if self.told.is_some() || holds || self.closed().is_some() {
            return Ok(());
        }
        if let Some((fact, mut notice)) = self.under.tells(painter) {
            if !waiting {
                notice.adds = [0; 7];
            }
            let message = painter.notice_box(&notice)?;
            let mut helps = Vec::new();
            for &(kind, subtype) in &notice.told.pictures {
                let text = painter.picture_text(kind, subtype);
                let laid = text.is_some().then(|| painter.popup_picture(kind, subtype));
                helps.push(text.zip(laid.transpose()?));
            }
            self.open(&fact, &notice, MessageBox::clone(&message), now);
            self.told = self.told.take().map(|told| told.with_helps(helps));
        }
        Ok(())
    }

    /// `fact`'s box `message` over the dialog from `now` on, for as long as `notice` says.
    pub(super) fn open(&mut self, fact: &Fact, notice: &Notice, message: MessageBox, now: u64) {
        self.lines.push(format!("told over it: {fact:?}"));
        self.told = Some(Told {
            open: message::Open::new(message),
            helps: Vec::new(),
            until: notice.ms.map(|ms| now.saturating_add(u64::from(ms))),
            adds: notice.adds,
        });
        self.changed = true;
    }

    /// The lines told since they were last taken.
    pub(crate) fn lines(&mut self) -> Vec<String> {
        core::mem::take(&mut self.lines)
    }

    /// `input` followed: what is held down.
    fn follow(&mut self, input: &Input) {
        match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => self.at = [x, y],
            Input::Event(Event::Click { down, at: (x, y) }, _) => {
                (self.pressed, self.at) = (down, [x, y]);
            }
            Input::Event(Event::Key(key), _) if !self.held.contains(&key) => self.held.push(key),
            Input::Event(Event::KeyUp(key), _) => self.held.retain(|&k| k != key),
            Input::Event(..) | Input::Typed(_) => {}
        }
    }

    /// The box closed at the host's `now`: the dialog goes on, the mouse where it is.
    fn close(&mut self, now: u64) {
        let adds = self.told.take().map_or([0; 7], |told| told.adds);
        self.given = (adds != [0; 7]).then(|| Gain {
            resources: adds,
            ..Gain::default()
        });
        self.changed = true;
        self.under.taken();
        if let Some(at) = self.moved.take() {
            let input = Input::Event(Event::Pointer(Some(at)), None);
            self.under.input(&input, now);
        }
    }
}

impl Dialog for Over<'_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.follow(input);
        let Some(told) = &mut self.told else {
            self.under.input(input, now);
            return;
        };
        if let Input::Event(Event::Key(Key::RightButton), _) = input {
            self.changed |= told.hold(self.at) != Outcome::Nothing;
            return;
        }
        let open = &mut told.open;
        let outcome = match *input {
            Input::Event(Event::Pointer(at), _) => {
                self.moved = at.or(self.moved);
                at.map_or(Outcome::Nothing, |(x, y)| open.moved([x, y]))
            }
            Input::Event(Event::Click { down: true, at }, _) => open.press([at.0, at.1]),
            Input::Event(Event::Click { down: false, .. }, _) => open.release(),
            Input::Event(Event::Key(Key::Return), _) => open.key(BoxKey::Ok, Key::Return.name()),
            Input::Event(Event::Key(Key::Escape), _) => {
                open.key(BoxKey::Cancel, Key::Escape.name())
            }
            Input::Event(Event::Key(key), _) if MODIFIERS.contains(&key) => {
                self.under.input(input, now);
                Outcome::Nothing
            }
            Input::Event(Event::KeyUp(key), _) => {
                // A held text's release is its own; else the dialog under the box has it too.
                if its_own(key) && !(key == Key::RightButton && open.describes()) {
                    self.under.input(input, now);
                }
                if key == Key::RightButton {
                    // The OK the left button holds clicks at either's (CLT-Q72 (a)).
                    open.right_release()
                } else {
                    open.key_up(key.name())
                }
            }
            Input::Event(..) | Input::Typed(_) => Outcome::Nothing,
        };
        self.heard.extend(open.sounds());
        self.changed |= outcome != Outcome::Nothing;
        if let Outcome::Closed(_) = outcome {
            self.close(now);
        }
    }

    fn tick(&mut self, now: u64) {
        match &self.told {
            Some(told) if told.due().is_some_and(|until| now >= until) => self.close(now),
            Some(_) => {}
            None => self.under.tick(now),
        }
    }

    fn waits(&self) -> bool {
        self.told.is_none() && self.under.waits()
    }

    fn due(&self) -> Option<u64> {
        match &self.told {
            Some(told) => told.due(),
            None => self.under.due(),
        }
    }

    fn changed(&self) -> bool {
        self.changed || self.under.changed()
    }

    fn report(&mut self) -> Vec<String> {
        self.under.report()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        self.under.draw(screen)
    }

    fn types(&self) -> bool {
        self.told.is_none() && self.under.types()
    }

    fn boxed(&self) -> bool {
        self.told.is_some() || self.under.boxed()
    }

    fn hides_cursor(&self) -> bool {
        match &self.told {
            Some(told) => told.open.describes(),
            None => self.under.hides_cursor(),
        }
    }

    fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.under.sounds();
        sounds.append(&mut self.heard);
        sounds
    }

    fn busy(&self) -> bool {
        self.told.is_none() && self.under.busy()
    }

    fn artifact(&self) -> Option<u32> {
        self.under.artifact().filter(|_| self.told.is_none())
    }

    fn cursor_frame(&self) -> Option<u32> {
        self.under.cursor_frame()
    }

    fn enlisted(&mut self) -> Option<Gain> {
        self.given.take().or_else(|| self.under.enlisted())
    }

    fn puzzled(&mut self) -> Option<bool> {
        self.under.puzzled()
    }

    fn music(&mut self) -> Option<String> {
        self.under.music()
    }

    fn cues(&mut self) -> Vec<Cue> {
        self.under.cues()
    }

    fn volumes(&self) -> Option<(u8, u8)> {
        self.under.volumes()
    }

    fn closed(&self) -> Option<Closed> {
        self.under.closed()
    }
}

impl Attended for Over<'_> {
    /// The session read on under the box too (a server's keep-alive); what closes the dialog waits
    /// for the box's close, an error does not.
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        let why = self.under.passed(now)?.or(self.kept);
        self.kept = why;
        Ok(why.filter(|_| self.told.is_none()))
    }

    fn tells(&mut self, _painter: &Painter<'_>) -> Option<Telling> {
        None
    }

    fn shut(&mut self, why: &str, now: u64) {
        self.told = None;
        self.changed = true;
        self.under.shut(why, now);
    }
}
