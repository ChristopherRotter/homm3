//! The puzzle map hosted in play (E24 L8, `docs/epics/E24-design-last.md` §9.82): the viewer's
//! puzzle as the engine tells it (`GameQuery::Puzzle`: the pieces uncovered, what they lay open by
//! its place in the view; never the view's place on the map nor the Grail's tile, decision 284)
//! drawn by `h3_map_view::puzzle` over the map (`crate::dialogs::host`, the map still under it):
//! the options' button's, the key P's and an Obelisk's first visit's; over the view of the world
//! by that window's own button ([`crate::world_play`]), which holds the same [`Window`].
//!
//! - **No freeze for loading content**: its assets are decoded and both its pictures drawn before
//!   its first frame.
//! - **The dissolve** (`screen_dissolve` 0x602DC0) takes no input: the original's loop holds the
//!   messages in the queue. What comes meanwhile is given to the window once it ended.
//! - **The sounds** round it (the samples ended, the music faded, Obelisk.wav) are the map's
//!   (`h3_map_view::timeline::screens`); the window's own is OK's press.

use h3_content::FactionId;
use h3_formats::lod::LodArchive;
use h3_game::GameRuleset;
use h3_map_view::batch::Batch;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::live::Moment;
use h3_map_view::puzzle::{self, Answer, Canvas, Facts, Open, Picture, STEPS};
use h3_map_view::tables::Tables;
use h3_protocol::wire::game::Puzzle;
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::edit::{ESCAPE, RETURN};

use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::files;
use crate::paint::Painter;
use crate::window::Session;

/// What the window is laid out and drawn with: the map client's layout, archives and tables, the
/// factions' keys by their numbers (the manifest's), the viewer's colour, the profile.
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub factions: &'a [String],
    pub player: u8,
    pub bugs: Bugs,
}

/// The window: its model, its two pictures, the dissolve under way.
pub(crate) struct Window<'a> {
    fixed: Fixed<'a>,
    batch: Batch,
    open: Open,
    canvas: Canvas,
    /// The host's millisecond the dissolve began at; none once it ended (or none is).
    since: Option<u64>,
    step: u8,
    queued: Vec<Input>,
    changed: bool,
    closed: bool,
    heard: Vec<String>,
}

impl<'a> Window<'a> {
    /// `puzzle` opened at the host's `now` over the adventure screen `under`, whose resource bar it
    /// shows, with the assets decoded so far `batch`; `moment` the map's.
    ///
    /// # Errors
    /// A faction without a puzzle or its pictures, what it tells does not draw, or an asset does
    /// not decode.
    pub(crate) fn open(
        fixed: Fixed<'a>,
        rules: &GameRuleset,
        puzzle: &Puzzle,
        (mut batch, under): (Batch, &Screen),
        (moment, now): (Moment, u64),
    ) -> Result<Self, String> {
        let known = (fixed.tables, fixed.layout);
        let look = &fixed.layout.puzzle;
        let none = || format!("no puzzle of faction {}", puzzle.faction);
        let faction = FactionId::from_raw(puzzle.faction);
        let record = &rules.towns().town(faction).ok_or_else(none)?.puzzle;
        let key = fixed.factions.get(usize::from(puzzle.faction));
        let key = key.ok_or_else(none)?;
        let told = match puzzle::art(puzzle).map_err(|e| e.to_string())? {
            Some(art) => {
                let defs: Vec<String> = (art.art.templates.iter().map(|t| t.def.clone())).collect();
                let shapes = files::load_shapes(fixed.archives, &defs)?;
                Some((art, shapes))
            }
            None => None,
        };
        let facts = Facts::new(puzzle, (key, record), told, known, fixed.bugs)?;
        let open = Open::new(look, &fixed.tables.texts, fixed.player, fixed.bugs);
        let picture = Picture::new(&facts, &open, known, (fixed.player, moment), fixed.bugs)
            .map_err(|e| e.to_string())?;
        for name in picture.names() {
            decode(&mut batch, fixed.archives, &name)?;
        }
        let canvas = Canvas::new(under, &picture, &batch, look).map_err(|e| e.to_string())?;
        Ok(Self {
            since: canvas.dissolves().then_some(now),
            step: 0,
            queued: Vec::new(),
            changed: true,
            closed: false,
            heard: Vec::new(),
            fixed,
            batch,
            open,
            canvas,
        })
    }

    /// `input` at the host's `now`: kept while the pieces dissolve.
    pub(crate) fn input(&mut self, input: &Input, now: u64) {
        self.tick(now);
        if self.since.is_some() {
            self.queued.push(*input);
        } else {
            self.take(input);
        }
    }

    /// `input` given to the window's model.
    fn take(&mut self, input: &Input) {
        if self.closed {
            return;
        }
        let code = |key| match key {
            Key::Return => Some(RETURN),
            Key::Escape => Some(ESCAPE),
            _ => None,
        };
        let answer = match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => self.open.moved([x, y]),
            Input::Event(Event::Click { down: true, at }, _) => self.open.press([at.0, at.1]),
            Input::Event(Event::Click { down: false, .. }, _) => self.open.release(),
            Input::Event(Event::KeyUp(Key::RightButton), _) => self.open.right_release(),
            Input::Event(Event::Key(k), _) => {
                code(k).map_or(Answer::Nothing, |code| self.open.key(code, k.name()))
            }
            Input::Event(Event::KeyUp(k), _) => self.open.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        };
        self.heard.extend(self.open.sounds());
        match answer {
            Answer::Nothing => {}
            Answer::Changed => self.changed = true,
            Answer::Closed => self.closed = true,
        }
    }

    /// The dissolve's step at the host's `now`; at its end what was given meanwhile.
    pub(crate) fn tick(&mut self, now: u64) {
        let Some(since) = self.since else {
            return;
        };
        let held = now.saturating_sub(since) / u64::from(self.fixed.layout.puzzle.step_ms);
        let step = u8::try_from(held).unwrap_or(STEPS).min(STEPS);
        self.changed |= step != self.step;
        self.step = step;
        if step == STEPS {
            self.since = None;
            for input in std::mem::take(&mut self.queued) {
                self.take(&input);
            }
        }
    }

    /// The host's millisecond of the dissolve's next step.
    pub(crate) fn due(&self) -> Option<u64> {
        let next = u64::from(self.step) + 1;
        self.since
            .map(|since| since + next * u64::from(self.fixed.layout.puzzle.step_ms))
    }

    /// Whether its drawing changed since it was last drawn.
    pub(crate) const fn changed(&self) -> bool {
        self.changed
    }

    /// Whether OK closed it.
    pub(crate) const fn closed(&self) -> bool {
        self.closed
    }

    /// The press samples started since they were last taken.
    pub(crate) fn sounds(&mut self) -> Vec<String> {
        std::mem::take(&mut self.heard)
    }

    /// It drawn over `screen`, whole.
    ///
    /// # Errors
    /// An asset does not decode.
    pub(crate) fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        *screen = self.canvas.screen(self.step);
        let draws = self.open.button(&self.fixed.layout.player_palette);
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)
    }
}

/// The window hosted over play's map: the session that goes on under it and the window.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    window: Window<'a>,
    shut: bool,
    lines: Vec<String>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// [`Window::open`] over the session `s`.
    ///
    /// # Errors
    /// As it.
    pub(crate) fn open(
        s: &'s mut dyn Session,
        fixed: Fixed<'a>,
        puzzle: &Puzzle,
        over: (Batch, &Screen),
        at: (Moment, u64),
    ) -> Result<Self, String> {
        let window = Window::open(fixed, s.rules(), puzzle, over, at)?;
        let lines = vec![format!(
            "the puzzle map: {} of {} Obelisks, {} pieces uncovered",
            puzzle.visited,
            puzzle.obelisks,
            puzzle.pieces.0.count_ones()
        )];
        Ok(Self {
            s,
            window,
            shut: false,
            lines,
        })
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
        self.lines.push(format!("the puzzle map closed: {why}"));
        self.shut = true;
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, now: u64) {
        self.window.input(input, now);
    }

    fn tick(&mut self, now: u64) {
        self.window.tick(now);
    }

    fn due(&self) -> Option<u64> {
        self.window.due()
    }

    fn changed(&self) -> bool {
        self.window.changed()
    }

    fn report(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.window.draw(screen)
    }

    fn sounds(&mut self) -> Vec<String> {
        self.window.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        (self.shut || self.window.closed()).then_some(Closed::Return)
    }
}

#[cfg(test)]
pub(crate) mod tests;
