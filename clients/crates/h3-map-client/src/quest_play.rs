//! The quest log hosted in play (E24 L9, `docs/epics/E24-design-last.md` §9.93; `MCL-STUB-7`
//! narrowed): the adventure screen's Quest Log button and its key (`adventure_command`'s id 5,
//! 0x409AC8: `quest_log_open` 0x52E430 for the viewing player) ask it of the host
//! (`h3_map_view::timeline::Loop::quests_asked`), which play's window hosts over the map
//! (`crate::dialogs::host`, the map still under it), on another player's turn too. Its model and
//! its drawing are `h3_ui::quest_log`'s, its rows `h3_map_view::quest_log`'s of the session's view
//! (the engine's quest log, ADV-QST-011): the log changes nothing and sends nothing. Over the hero
//! screen and the meeting it is their own child (`h3_map_view::hero::Child::Quests`).
//!
//! - **Input:** the left button on the bar and the OK, the thumb's drag, Enter the OK; Escape, a
//!   right press and a row nothing, the right button's release ending the left's hold as the
//!   left's does.
//! - **Read as it opens:** a quest completed by another player while it shows stays in it, as in the
//!   original, whose rows are written at the opening and as the bar moves.

use h3_formats::lod::LodArchive;
use h3_map_view::batch::Batch;
use h3_map_view::engine::Creatures;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::quest_log::rows;
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};
use h3_ui::message::Key as BoxKey;
use h3_ui::quest_log::{Answer, Open};
use h3_ui::text::Catalogue;

use crate::decoded::{self, decode};
use crate::dialogs::{Attended, Closed, Dialog, Input, Telling};
use crate::paint::Painter;
use crate::window::Session;

/// What the log is laid out and drawn with: the map client's layout, archives and texts, the
/// profile.
#[derive(Clone, Copy)]
pub(crate) struct Fixed<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub catalogue: &'a Catalogue,
    pub bugs: Bugs,
}

/// The quest log over play's map, the session that goes on under it.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    fixed: Fixed<'a>,
    open: Open,
    batch: Batch,
    changed: bool,
    closed: bool,
    lines: Vec<String>,
}

impl<'s, 'a> Hosted<'s, 'a> {
    /// The viewer's quest log in the session's view `s`, its assets decoded.
    ///
    /// # Errors
    /// The session gives no view, or an asset does not decode.
    pub(crate) fn open(s: &'s mut dyn Session, fixed: Fixed<'a>) -> Result<Self, String> {
        let view = s.view().ok_or("the session gives no view")?;
        let creatures = Creatures::new(s.rules());
        let quests = rows(
            fixed.catalogue,
            &view.quests,
            &view.hero_looks,
            &creatures,
        );
        let lines = vec![format!("the quest log opened: {} quests", quests.len())];
        let open = Open::new(&fixed.layout.quest_log, quests, fixed.bugs);
        let mut batch = Batch::default();
        for draw in open.draws(&fixed.layout.player_palette) {
            for name in h3_ui::paint::names(&draw) {
                decode(&mut batch, fixed.archives, name)?;
            }
        }
        Ok(Self {
            s,
            fixed,
            open,
            batch,
            changed: true,
            closed: false,
            lines,
        })
    }

    /// `input` given to the log's model.
    fn take(&mut self, input: &Input) -> Answer {
        let open = &mut self.open;
        match *input {
            Input::Event(Event::Pointer(Some((x, y))), _) => open.moved([x, y]),
            Input::Event(Event::Click { down: true, at }, _) => open.press([at.0, at.1]),
            Input::Event(Event::Click { down: false, .. }, _) => open.release(),
            Input::Event(Event::KeyUp(Key::RightButton), _) if open.holds_mouse() => open.release(),
            Input::Event(Event::Key(k @ Key::Return), _) => open.key(BoxKey::Ok, k.name()),
            Input::Event(Event::KeyUp(k), _) => open.key_up(k.name()),
            Input::Typed(_) | Input::Event(..) => Answer::Nothing,
        }
    }

    /// Closed, `why` a line of play's report.
    fn close(&mut self, why: &str) {
        self.lines.push(format!("the quest log closed: {why}"));
        self.closed = true;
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
        self.close(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed {
            return;
        }
        match self.take(input) {
            Answer::Nothing => {}
            Answer::Changed => {
                self.changed = true;
            }
            Answer::Closed => {
                self.changed = true;
                self.close("its OK");
            }
        }
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn report(&mut self) -> Vec<String> {
        self.lines.drain(..).collect()
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        self.changed = false;
        let draws = self.open.draws(&self.fixed.layout.player_palette);
        let from = (&mut self.batch, self.fixed.archives);
        decoded::paint(screen, &draws, from, self.fixed.bugs)
    }

    fn sounds(&mut self) -> Vec<String> {
        self.open.sounds()
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.then_some(Closed::Return)
    }
}

#[cfg(test)]
mod tests;
