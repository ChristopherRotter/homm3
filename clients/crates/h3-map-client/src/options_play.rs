//! The Adventure Options window hosted in play (E24 L8, `docs/epics/E24-design-last.md` §9.80;
//! `MCL-STUB-7` narrowed): `h3_map_view::adventure_options`' window over the map
//! (`crate::dialogs::host`, the map still under it), asked by the panel's button and its key; its
//! button's choice handed to the map's loop as it closes (`Loop::close_screen`), which does what it
//! names.
//!
//! - **No freeze for loading content**: every state of its buttons and the popup's fonts are
//!   decoded before its first frame.
//! - **Input**: the pointer, the left and the right button, Enter, Escape, V, P, D, I and R as the
//!   original's scan codes.
//! - **The item last entered** is play's to keep between the windows ([`Hosted::hovered`]), as the
//!   original's 0x65F46C.

use h3_formats::lod::LodArchive;
use h3_map_view::adventure_options::{Answer, Choice, Enabled, Open};
use h3_map_view::batch::Batch;
use h3_map_view::layout::AdventureLayout;
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN};
use h3_ui::text::Catalogue;

use crate::creature::popup;
use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::paint::Painter;
use crate::window::Session;

/// What the window is laid out and drawn with.
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub catalogue: &'a Catalogue,
    pub player: u8,
    pub bugs: Bugs,
}

/// The window hosted over play's map.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    changed: bool,
    closed: Option<Option<Choice>>,
    mouse: [i32; 2],
    lines: Vec<String>,
    heard: Vec<String>,
}

/// The scan code of a key the window takes.
const fn code(key: Key) -> Option<u8> {
    Some(match key {
        Key::Return => RETURN,
        Key::Escape => ESCAPE,
        Key::V => 0x2F,
        Key::P => 0x19,
        Key::I => 0x17,
        Key::D => 0x20,
        Key::R => 0x13,
        _ => return None,
    })
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The window opened over the session `s` with the buttons `enabled`, the item last entered in
    /// the one before `hovered`.
    ///
    /// # Errors
    /// An asset does not decode.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        enabled: Enabled,
        hovered: Option<u16>,
    ) -> Result<Self, String> {
        let look = &fixed.layout.adventure_options;
        let open = Open::new(
            look,
            fixed.catalogue,
            (fixed.player, enabled),
            hovered,
            fixed.bugs,
        );
        let mut hosted = Self {
            s,
            open,
            batch: Batch::default(),
            changed: true,
            closed: None,
            mouse: [0, 0],
            lines: Vec::new(),
            heard: Vec::new(),
            fixed,
        };
        let fonts = [
            &fixed.layout.message.font,
            &fixed.layout.message.caption_font,
        ];
        let items = hosted.open.draws(&fixed.layout.player_palette);
        let names = items.iter().flat_map(h3_ui::paint::names);
        for name in names.chain(fonts.map(String::as_str)) {
            decode(&mut hosted.batch, fixed.archives, name)?;
        }
        Ok(hosted)
    }

    /// The item last entered, for the next window.
    pub(crate) const fn hovered(&self) -> Option<u16> {
        self.open.hovered()
    }

    /// What the map does next; none for OK, or while it shows.
    pub(crate) fn chosen(&self) -> Option<Choice> {
        self.closed.flatten()
    }

    /// What `input` does to the window.
    fn answer(&mut self, input: &Input) -> Answer {
        match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => {
                self.mouse = [x, y];
                self.open.moved(self.mouse)
            }
            Input::Event(Event::Click { down: true, at }, _) => {
                self.mouse = [at.0, at.1];
                self.open.press(self.mouse)
            }
            Input::Event(Event::Click { down: false, .. }, _) => self.open.release(),
            Input::Event(Event::Key(Key::RightButton), _) => self.open.right_press(self.mouse),
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(Event::Key(k), _) => {
                code(k).map_or(Answer::Nothing, |code| self.open.key(code, k.name()))
            }
            Input::Event(Event::KeyUp(k), _) => self.open.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        }
    }
}

impl Attended for Hosted<'_, '_> {
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String> {
        self.s.passed(now)
    }

    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling> {
        crate::leaving::over(&mut *self.s, painter)
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.lines
            .push(format!("the adventure options closed: {why}"));
        self.closed = Some(None);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed.is_some() {
            return;
        }
        let answer = self.answer(input);
        self.heard.extend(self.open.sounds());
        match answer {
            Answer::Nothing => {}
            Answer::Changed => self.changed = true,
            Answer::Help(text) => {
                let look = &self.fixed.layout.message;
                let colours = (self.fixed.player, self.fixed.bugs);
                match popup(&self.batch, look, (text, None), colours) {
                    Ok(laid) => {
                        self.open.hold(laid);
                        self.changed = true;
                    }
                    Err(why) => self.lines.push(format!("no help: {why}")),
                }
            }
            Answer::Closed(choice) => {
                self.lines
                    .push(format!("the adventure options: {choice:?}"));
                self.closed = Some(choice);
            }
        }
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn report(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)
    }

    fn hides_cursor(&self) -> bool {
        self.open.popup().is_some()
    }

    fn cursor_frame(&self) -> Option<u32> {
        self.open.cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        std::mem::take(&mut self.heard)
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.map(|_| Closed::Return)
    }
}

#[cfg(test)]
pub(crate) mod tests;
