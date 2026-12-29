//! The scenario information in play (E24 L8b; `docs/epics/E24-design-last.md` §9.86): the shell's
//! scenario screen in its in-play mode (`h3_view::shell::scenario::Informed`) lent to play over its
//! map, still under it: made from the shell's new game's screen as Save's is, what it tells play's;
//! its inputs and its keys the screen's own, Back or Escape its end.

use h3_map_client::play::{Closed, Dialog, Input};
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_ui::keys::Keys;
use h3_view::batch::Batch;
use h3_view::shell::keys::Command;
use h3_view::shell::scenario::Scenario;

use super::save::given;

/// The screen over the map until it closes.
pub(crate) struct Information<'a> {
    pub screen: Scenario,
    pub batch: &'a Batch,
    pub players: &'a str,
    pub keys: &'a Keys<Command>,
    pub bugs: Bugs,
    /// The mouse's last point (play's as it opens).
    pub pointer: [i32; 2],
    /// The press sample, and the presses not yet asked for.
    pub sound: &'a str,
    pub sounds: Vec<String>,
    pub changed: bool,
    pub closed: bool,
}

impl Dialog for Information<'_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed {
            return;
        }
        let how = (self.keys, self.bugs);
        let did = given(&mut self.screen, &mut self.pointer, how, input);
        self.changed |= did.changed;
        if did.sample {
            self.sounds.push(self.sound.to_owned());
        }
        self.closed = did.ended.is_some();
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn draw(&mut self, screen: &mut Pixels) -> Result<(), String> {
        self.changed = false;
        let draws = self.screen.draws(self.players);
        for draw in draws.iter().chain(&self.screen.box_draws(self.players)) {
            h3_ui::paint::draw(screen, draw, self.batch, self.bugs)?;
        }
        Ok(())
    }

    /// An item's popup: the cursor hidden.
    fn hides_cursor(&self) -> bool {
        !self.screen.cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.sounds)
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.then_some(Closed::Return)
    }
}
