//! The market's window over the replayed town screen (E24 M7 T6e3, `docs/epics/E24-design-m7.md`
//! §7.75): play's own (`crate::market_play::Market`) of the engine game's `TownCommand::Market`
//! at the sequence's town, on the screen the clicked building opens; its answers the engine
//! game's through [`Lent`] (the window answers through a play's `Session`), its inputs the
//! sequence's as the window's; what shows topmost told to the screen; at its close the treasury
//! and whether the visitor's army moved for the replay's facts after it.

use std::path::{Path, PathBuf};

use h3_game::GameRuleset;
use h3_map_view::engine::{GameRecord, Live};
use h3_map_view::town::sequence::{Screen, Timed};
use h3_protocol::wire::game::{
    Answer as WireAnswer, ArmyStack, Decision, GameCommand, GameObservation, Moves, Pos as WirePos,
    TownCommand,
};
use h3_ui::market::Screen as Page;

use super::{Engine, university_inputs};
use crate::market_play::{Fixed, Market, Place};
use crate::window::{Ended, Session};

/// The engine game lent to the window as the session its answers go through: its view, rules,
/// decision and answers; nothing of a turn (the window asks none).
struct Lent<'e> {
    engine: &'e mut Engine,
    map: PathBuf,
}

/// Why [`Lent`] gives nothing of a turn.
const NO_TURN: &str = "the replay's game plays no turn";

impl Session for Lent<'_> {
    fn map(&self) -> &Path {
        &self.map
    }

    fn sod(&self) -> bool {
        true
    }

    fn rules(&self) -> &GameRuleset {
        &self.engine.begun.rules
    }

    fn colour(&self) -> u8 {
        0
    }

    fn record(&self) -> Result<(GameRecord, Live), String> {
        Err(NO_TURN.into())
    }

    fn end_turn(&mut self, _now: u64) -> Result<Ended, String> {
        Err(NO_TURN.into())
    }

    fn tick(&mut self, _now: u64) -> Result<bool, String> {
        Err(NO_TURN.into())
    }

    fn leave(&mut self, _facings: Vec<(u16, u8)>) {}

    fn moves(&mut self, _hero: u16) -> Result<Option<Option<Moves>>, String> {
        Err(NO_TURN.into())
    }

    fn walk(
        &mut self,
        _now: u64,
        _hero: u16,
        _path: Vec<WirePos>,
    ) -> Result<Option<String>, String> {
        Err(NO_TURN.into())
    }

    fn decision(&self) -> Option<Decision> {
        self.engine.view().decision
    }

    fn answer(&mut self, _now: u64, answer: WireAnswer) -> Result<Option<String>, String> {
        self.engine.apply(GameCommand::Answer { answer })
    }

    fn revisit(&mut self, _now: u64, _hero: u16) -> Result<Option<String>, String> {
        Err(NO_TURN.into())
    }

    fn view(&self) -> Option<GameObservation> {
        Some(self.engine.view())
    }

    fn manage(&mut self, _now: u64, command: GameCommand) -> Result<Option<String>, String> {
        self.engine.apply(command)
    }
}

/// The market's window over the screen: the window, and what its close compares with.
pub(super) struct Shown<'a> {
    window: Market<'a>,
    hero: Option<u16>,
    /// The engine's treasury at its opening.
    pub before: [i32; 7],
    army: Option<Vec<ArmyStack>>,
}

/// What the window did with a millisecond's inputs.
pub(super) enum Did {
    /// It shows on.
    Shows,
    /// It closed: whether anything was traded, and whether the visitor's army moved.
    Closed {
        /// An answer but the leave was sent.
        sent: bool,
        /// The visitor's army is not the opening's.
        army: bool,
    },
}

/// The army of `hero` in `view`.
fn army(view: &GameObservation, hero: Option<u16>) -> Option<Vec<ArmyStack>> {
    let own = (view.adventure.heroes.iter()).find(|h| Some(h.id) == hero)?;
    own.own.as_ref().map(|own| own.army.clone())
}

impl<'a> Shown<'a> {
    /// The market of the engine's town `town` of the original's `faction` with its visitor `hero`
    /// opened on the screen `first`, laid out with `fixed`; the engine's refusal, if any.
    pub fn open(
        engine: &mut Engine,
        (town, faction, hero): (u16, u8, Option<u16>),
        first: Page,
        fixed: Fixed<'a>,
    ) -> Result<Self, String> {
        let before = engine.treasury();
        let command = GameCommand::Town {
            command: TownCommand::Market { town },
        };
        if let Some(why) = engine.apply(command)? {
            return Err(format!("the engine refused the market: {why}"));
        }
        let army = army(&engine.view(), hero);
        let lent = Lent {
            engine,
            map: PathBuf::new(),
        };
        let window = Market::open_on(&lent, fixed, Place::Town { first, faction })?;
        Ok(Self {
            window,
            hero,
            before,
            army,
        })
    }

    /// The mouse at the click's `point` as the window opens (no hover until it moves).
    pub const fn pointed(&mut self, point: [i32; 2]) {
        self.window.pointed(point);
    }

    /// The millisecond `t`'s inputs `here` given to the window (the screen played to it first):
    /// its answers `engine`'s, what shows topmost told to `screen`, its lines the replay's
    /// `notes` where the engine refused one.
    pub fn step(
        &mut self,
        engine: &mut Engine,
        (here, t): (&[Timed], u32),
        screen: &mut Screen<'_>,
        notes: &mut Vec<String>,
    ) -> Did {
        let mut lent = Lent {
            engine,
            map: PathBuf::new(),
        };
        for timed in here {
            let top = self.window.top();
            for given in university_inputs(timed.input) {
                self.window.input(&mut lent, &given, u64::from(t));
            }
            let refused = (self.window.report().into_iter()).filter(|l| l.contains("refused"));
            notes.extend(refused.map(|l| format!("at {t} ms {l}")));
            if self.window.closed().is_some() {
                let after = army(&lent.engine.view(), self.hero);
                return Did::Closed {
                    sent: self.window.sent(),
                    army: after != self.army,
                };
            }
            let shown = self.window.top();
            if shown != top {
                screen.window_top(t, shown);
            } else if self.window.changed() {
                screen.window_changed(t);
            }
        }
        Did::Shows
    }

    /// The window drawn over `pixels`.
    pub fn draw(&mut self, pixels: &mut h3_render::screen::Screen) -> Result<(), String> {
        self.window.draw(pixels)
    }

    /// Whether the cursor hides over it.
    pub const fn hides_cursor(&self) -> bool {
        self.window.hides_cursor()
    }
}
