//! The viewer's walk in progress read on step by step for the window (E24's last task, L7;
//! `docs/epics/E24-design-last.md` §9.72): [`super::live_walks`] keeps where it read the record to
//! while a walk is open, and each later step is read from there, what it tells of the map drawn from
//! then on.

use h3_game::GameRuleset;
use h3_map_view::engine::StepTold;
use h3_protocol::wire::ServerMessage;

use super::Painter;

impl Painter<'_> {
    /// The steps the viewer's `messages` since the last read tell of its walk in progress; none where
    /// they tell more, or no walk was open: the record is read whole.
    ///
    /// # Errors
    /// A reveal's pictures do not read, or do not draw.
    pub fn walk_steps(
        &mut self,
        messages: &[ServerMessage],
        rules: &GameRuleset,
    ) -> Result<Option<Vec<StepTold>>, String> {
        let Some((mut walker, creatures)) = self.walker.take() else {
            return Ok(None);
        };
        let drawn = (self.assets.templates, Some(&self.assets.tables.map.towns));
        let read = walker.read(messages, (rules, &creatures), drawn);
        let Some(steps) = read.map_err(|e| format!("play's walk: {e}"))? else {
            return Ok(None);
        };
        self.tell(Some(walker.told()))?;
        self.walker = Some((walker, creatures));
        Ok(Some(steps))
    }
}
