//! Replay Opponent Turn over a view that began inside its own turn (E24 L8,
//! `docs/epics/E24-design-last.md` §9.84; `turn_records_replay` 0x49D7A0). A view keeps the others'
//! turns it was told of itself (`h3_map_view::timeline::Loop`); a loaded game's first view has
//! none, and the original still shows them there, since a save keeps its turn records
//! (`turn_records_write` 0x49DC60, `turn_records_read` 0x49DAC0). So:
//!
//! - **What the host has of them** ([`Kept`]): the seat's record from its last turn's end to its own
//!   turn's start (`crate::hot_seat::Seats::others`; a loaded game's re-run tells it,
//!   `GameSession::restored_told`), set up beside the view as any record is, with a painter and a
//!   start of its own; none where it told the viewer nothing of the map (the button disabled then,
//!   as over a view's own turns).
//! - **Shown** ([`Hosted`], by `crate::dialogs::host`): a loop of those turns alone
//!   (`h3_map_view::reach::Hosted::again`) over the whole map screen, with its sounds; a key's or a
//!   button's down ends it, as the loop's end does; the view under it stands, and is then shown as it
//!   stood (`Loop::turn_again`).

use std::collections::BTreeMap;

use h3_game::GameRuleset;
use h3_map_view::engine::{GameRecord, Live};
use h3_map_view::live::Status;
use h3_map_view::reach;
use h3_map_view::replay::Replay;
use h3_map_view::sound::Cue;
use h3_map_view::timeline::{Cursor, Loop, NextTurn, Rules, Start};
use h3_render::screen::Screen;
use h3_sdl::Event;

use crate::dialogs::{Attended, Closed, Dialog, Input, LOOK_AHEAD_MS, Telling};
use crate::paint::{self, Assets, Painter, Setup};
use crate::window::{Session, options};

/// Whether a view that begins with `turns` was told no other player's turn, so that the host is
/// asked for those before it: none at all, or its own alone, which a hot seat's cover puts there
/// (`Painter::play_seat`).
pub(crate) fn untold(turns: &[NextTurn]) -> bool {
    let another = |n: &NextTurn| matches!(n.turn.status, Status::Turn(_));
    !turns.iter().any(another)
}

/// The others' last turns from before the view's beginning.
pub(crate) struct Kept<'a> {
    painter: Painter<'a>,
    start: Start,
}

impl<'a> Kept<'a> {
    /// The turns of `record` (its host's facts `live`) under `rules`; none where they told the
    /// viewer nothing of the map.
    ///
    /// # Errors
    /// [`paint::for_live`]'s.
    pub(crate) fn of(
        assets: &'a Assets<'a>,
        (record, live): (GameRecord, Live),
        rules: &GameRuleset,
    ) -> Result<Option<Self>, String> {
        let picks = live.picks;
        let label = "the others' last turns".to_owned();
        let (setup, _) = paint::for_live(assets, (record, rules, live), label)?;
        let Setup {
            painter, mut start, ..
        } = setup;
        start.live = true;
        start.host = Some(reach::Hosted {
            again: true,
            picks,
            ..reach::Hosted::default()
        });
        Ok(Loop::told_of_the_map(&start.turns).then_some(Self { painter, start }))
    }

    /// Shown again from the host's `now` over the session `s`, at its present settings.
    ///
    /// # Errors
    /// They do not play.
    pub(crate) fn open<'s>(
        &'s mut self,
        s: &'s mut dyn Session,
        rules: &Rules,
        now: u64,
    ) -> Result<Hosted<'s, 'a>, String> {
        options::begin(&mut self.start, s.settings());
        let shown = self.show(rules, now)?;
        Ok(Hosted { s, shown })
    }

    /// Their loop from the host's `now` on.
    ///
    /// # Errors
    /// They do not play.
    fn show(&mut self, rules: &Rules, now: u64) -> Result<Shown<'_, 'a>, String> {
        let replay = Replay::new(rules.clone(), &self.start, BTreeMap::new());
        Ok(Shown {
            replay: replay.map_err(|why| format!("the others' turns: {why}"))?,
            painter: &mut self.painter,
            since: now,
            ms: 0,
            next: None,
            changed: true,
            closed: false,
            lines: Vec::new(),
        })
    }
}

/// They are being shown again over the session's map.
pub(crate) struct Hosted<'s, 'a> {
    s: &'s mut dyn Session,
    shown: Shown<'s, 'a>,
}

/// Their loop as it runs.
struct Shown<'s, 'a> {
    painter: &'s mut Painter<'a>,
    replay: Replay,
    /// The host's millisecond the loop's 0 is at.
    since: u64,
    /// The loop's millisecond of the last pass, and of its next change.
    ms: u32,
    next: Option<u32>,
    changed: bool,
    closed: bool,
    lines: Vec<String>,
}

impl Shown<'_, '_> {
    /// Run to the host's `now`, whether another draw shows kept; over once nothing is shown again
    /// any more.
    ///
    /// # Errors
    /// A turn does not play.
    fn run(&mut self, now: u64) -> Result<(), String> {
        let failed = |(t, why)| format!("at {t} ms of the others' turns: {why}");
        let ms = u32::try_from(now.saturating_sub(self.since)).unwrap_or(u32::MAX);
        let before = self.replay.at(self.ms).map_err(failed)?.t;
        self.ms = ms.max(self.ms);
        let change = self.replay.at(self.ms).map_err(failed)?;
        self.changed |= change.t != before;
        self.closed |= !change.drawn.replaying;
        // As the host's own look: a little past the clock, further on at each tick.
        let ahead = self
            .ms
            .saturating_sub(change.t)
            .saturating_add(LOOK_AHEAD_MS);
        let next = self.replay.after(change.t, ahead).map_err(failed)?;
        self.next = next.map(|c| c.t);
        Ok(())
    }

    /// The map as it shows, the arrow the host's.
    ///
    /// # Errors
    /// A draw's asset does not decode.
    fn draw(&mut self) -> Result<Screen, String> {
        self.changed = false;
        let change = (self.replay.at(self.ms)).map_err(|(t, why)| format!("at {t} ms: {why}"))?;
        let hidden = Cursor {
            shown: false,
            ..change.cursor
        };
        (self.painter).screen(&change.drawn, change.buttons, hidden)
    }

    /// Closed, `why` a line of the report.
    fn shut(&mut self, why: &str) {
        self.lines.push(format!("the others' turns closed: {why}"));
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
        self.shown.shut(why);
    }
}

impl Dialog for Hosted<'_, '_> {
    fn input(&mut self, input: &Input, _now: u64) {
        // One message is read after each record: a key's or a button's down ends it (0x49D8E4).
        self.shown.closed |= matches!(
            input,
            Input::Event(Event::Key(_) | Event::Click { down: true, .. }, _)
        );
    }

    fn tick(&mut self, now: u64) {
        if self.shown.closed {
            return;
        }
        if let Err(why) = self.shown.run(now) {
            self.shown.shut(&why);
        }
    }

    fn due(&self) -> Option<u64> {
        let since = self.shown.since;
        (self.shown.next).map(|next| since.saturating_add(u64::from(next)))
    }

    fn changed(&self) -> bool {
        self.shown.changed
    }

    fn report(&mut self) -> Vec<String> {
        std::mem::take(&mut self.shown.lines)
    }

    fn draw(&mut self, screen: &mut Screen) -> Result<(), String> {
        *screen = self.shown.draw()?;
        Ok(())
    }

    fn sounds(&mut self) -> Vec<String> {
        Vec::new()
    }

    fn cues(&mut self) -> Vec<Cue> {
        let told = self.shown.replay.take_cues(self.shown.ms);
        let told = told.unwrap_or_default();
        told.into_iter().map(|(_, cue)| cue).collect()
    }

    fn closed(&self) -> Option<Closed> {
        self.shown.closed.then_some(Closed::Return)
    }
}

#[cfg(test)]
mod tests {
    use h3_contracts::PlayerId;
    use h3_protocol::wire::game::{AdventureCommand, GameCommand, Pos};

    use super::*;
    use crate::hot_seat::{HotSeat, UNLIMITED};
    use crate::paint::Seated;
    use crate::play::begin;
    use crate::play::tests::MapFile;
    use crate::script::tests::with_assets;

    /// Red's and Blue's heroes in each other's sight.
    const NEAR: &str = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5] }, { at = [8, 7], owner = 1 }]\nview = [0, 0, 0]\n";

    #[test]
    fn a_loaded_game_shows_the_turns_before_the_save_again() {
        // E24 L8 (the review's R-l8-1), on the installation; skipped without it. Red walks in Blue's
        // sight, Blue's turn is saved and loaded: Red's walk is there, played on a map of its own
        // from where his turn found it; a view that was told nothing of the map has none.
        with_assets(|assets| {
            let rules = h3_battle_client::maps::rules().unwrap();
            let file = MapFile::new("others-loaded", NEAR);
            let game = begin(&file.0, None, (6, UNLIMITED), &rules).unwrap();
            let mut hot = HotSeat::start(&game, &rules).unwrap();
            let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
            for _ in 0..2 {
                hot.end_turn().unwrap();
            }
            let hero = hot
                .seat(red)
                .unwrap()
                .view
                .as_ref()
                .unwrap()
                .adventure
                .heroes[0]
                .id;
            let path = (5..=8).map(|x| Pos { x, y: 5, level: 0 }).skip(1).collect();
            let command = AdventureCommand::MoveHero { hero, path };
            let walk = GameCommand::Adventure { command };
            assert_eq!(hot.play(red, walk).unwrap(), None);
            hot.end_turn().unwrap();
            let loaded = HotSeat::start(&hot.saved(&game).unwrap(), &rules).unwrap();
            assert_eq!(loaded.turn(), Some(blue));
            let record = loaded.others(blue).unwrap();
            let mut kept = Kept::of(assets, record, &rules).unwrap().unwrap();
            let drawing = Rules::new(assets.tables, assets.layout, assets.bugs);
            let mut shown = kept.show(&drawing, 5_000).unwrap();
            let first = shown.draw().unwrap();
            assert!(!shown.closed && !shown.changed);
            let (mut now, mut frames) = (5_000, 1);
            while !shown.closed {
                shown.run(now).unwrap();
                if shown.changed {
                    frames += 1;
                    assert!(shown.draw().unwrap() != first || frames < 4);
                }
                now += 10;
                assert!(now < 60_000, "never over: {frames} frames");
            }
            // Each of the three steps drawn (the machine's walk speed: a step in one draw).
            assert!(frames > 3, "{frames} frames");
            assert!(!shown.replay.take_cues(shown.ms).unwrap().is_empty());
            // Blue's own view of the loaded game begins with his cover alone: the host is asked.
            let left = loaded.loaded().remove(&blue.index());
            let (record, live) = loaded.since(blue, left.as_ref()).unwrap();
            let (setup, _) =
                paint::for_live(assets, (record, &rules, live), "blue".into()).unwrap();
            let Setup {
                mut painter,
                mut start,
                ..
            } = setup;
            assert!(start.turns.is_empty() && untold(&start.turns));
            let seated = Seated {
                names: vec![(0, None), (1, None)],
                timed: false,
                computers: false,
                framed: None,
            };
            painter.play_seat(&mut start, (&seated, true)).unwrap();
            assert!(!start.turns.is_empty() && untold(&start.turns));
            // A view told another's turn has its own of it.
            assert!(!untold(&kept.start.turns));
            // Each time from its start.
            assert!(kept.show(&drawing, 0).unwrap().draw().unwrap() == first);
            // Red saw nothing of Blue's turn before his own.
            let ended = {
                let mut on = HotSeat::start(&hot.saved(&game).unwrap(), &rules).unwrap();
                on.end_turn().unwrap();
                HotSeat::start(&on.saved(&game).unwrap(), &rules).unwrap()
            };
            assert_eq!(ended.turn(), Some(red));
            let record = ended.others(red).unwrap();
            assert!(Kept::of(assets, record, &rules).unwrap().is_none());
        });
    }
}
