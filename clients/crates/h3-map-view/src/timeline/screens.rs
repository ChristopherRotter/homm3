//! The adventure options, the puzzle map, the scenario information and the dig over the map (E24
//! L8, `docs/epics/E24-design-last.md` §9.80 to §9.84): what the loop does round windows that are
//! the host's.
//!
//! - **The adventure options** ([`Loop::options_open`], `adventure_options_run` 0x41AB00): the
//!   selected hero put back on its tile, the view drawn with it (`adventure_hero_stop` 0x417680
//!   with 0, 1), the window; then what its button says, and last the hero lifted again where it
//!   was before the window (`mobilize_hero` 0x4175E0 with 0, 0, 1: [`Loop::reselect`]).
//! - **The puzzle map** ([`Loop::puzzle_open`], `puzzle_map_show` 0x41A7F0): by the options'
//!   button, the key P whosever turn it is, and an Obelisk's first visit
//!   ([`super::Found::puzzle`]). Its window's constructor ends every sample and fades the music;
//!   at its close the whole screen is updated and shown, the terrain's track asked again, the
//!   surroundings looked for anew.
//! - **The scenario information** ([`Loop::scenario_open`], `scenario_info_run` 0x513740): by the
//!   options' button and the key I; nothing of the map changes under it.
//! - **The dig** ([`Loop::dig`], `hero_dig` 0x40EC90): by the options' button and the key D on the
//!   viewer's own turn with a hero selected; the host plays the engine's `Dig` ([`DigAsked`]) and
//!   gives what it tells ([`Dig`]).
//!
//! A window the host closed and a dig it answered are kept with its facts ([`Hosted::screens`]),
//! each by the millisecond it was asked at, so that a run from before it plays them again.
//!
//! [`Hosted::screens`]: crate::reach::Hosted::screens

use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_ui::message::MessageBox;

use crate::adventure_options::{Choice, Enabled};
use crate::notice::Notice;
use crate::panels;
use crate::reach::{Closing, Stand};

use super::sounding::{Sample, Sounded};
use super::{Action, CURSOR_TYPE, Loop, Sighted, Told, Unplayable};

/// A key of the map's that opens one of them without the options' window (`adventure_key_down`
/// 0x408C40).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shortcut {
    /// P (0x40932D): the puzzle map, whosever turn it is.
    Puzzle,
    /// I (0x4094C5): the scenario information, whosever turn it is.
    Scenario,
    /// D (0x4092D4): the selected hero digs where it stands, on the viewer's own turn.
    Dig,
    /// N and L (E24 L11): the game left for another after a question, whosever turn it is.
    Leave(Leave),
}

/// What a key of the map's leaves the game for once its question's OK is pressed (a box of style 2;
/// `screen_request` 0x6976D8, as the system options' ends); neither in a multiplayer game
/// (`game_is_multiplayer` 0x4CEC90: a network game or a hot seat).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Leave {
    /// N (0x409359, GENRLTXT 68): New Game's menu (101).
    New,
    /// L (0x4093C9, GENRLTXT 69): Load Game's (102).
    Load,
}

impl Shortcut {
    /// What its key types while the chat's line is.
    pub(super) const fn letter(self) -> char {
        match self {
            Self::Puzzle => 'p',
            Self::Scenario => 'i',
            Self::Dig => 'd',
            Self::Leave(Leave::New) => 'n',
            Self::Leave(Leave::Load) => 'l',
        }
    }
}

/// A window of theirs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The adventure options, with what of it can be pressed.
    Options(Enabled),
    /// The puzzle map.
    Puzzle,
    /// The scenario information.
    Scenario,
    /// The others' last turns shown again, which the host has from before the view's beginning
    /// ([`ScreensHost::replays`]).
    Replay,
}

/// A window asked of the host: which, at the millisecond.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenAsked {
    /// When.
    pub at: u32,
    /// Which.
    pub screen: Screen,
}

/// How the host closed one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shut {
    /// The adventure options, by a button of theirs or their OK (none).
    Options(Option<Choice>),
    /// The puzzle map.
    Puzzle,
    /// The scenario information.
    Scenario,
    /// The others' last turns shown again.
    Replay,
}

/// A dig asked of the host: at the millisecond, for the selected hero's stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigAsked {
    /// When.
    pub at: u32,
    /// Where the hero stands.
    pub stand: Stand,
}

/// What a dig tells (E24 L8, design-last §9.81): the engine's answer, its boxes laid out.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dig {
    /// Its boxes, one after another: a refusal's one (GENRLTXT 57, 248, 61 or 98), the empty
    /// hole's (60), the find's two (59 with the artifact's name, the artifact's own text). None
    /// where the engine's answer has no words.
    pub boxes: Vec<Arc<MessageBox>>,
    /// Whether the hero is lifted before them (`mobilize_hero` with 0, 0, 0 at 0x40ED7E): not
    /// for the refusals before it (57, 248).
    pub lifts: bool,
    /// What a dig taken did; none where it was refused.
    pub dug: Option<Dug>,
}

/// What a dig taken did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dug {
    /// The Hole, as the engine tells it: shown at the view's next draw (the original draws
    /// nothing before the box).
    pub seen: Sighted,
    /// Whether the Grail was found: its sound.
    pub found: bool,
    /// How long the digging's sound is heard, ms, for the wait after the boxes; none where it is
    /// not.
    pub sample: Option<u32>,
    /// The points the dig leaves, and whether the hero can still move.
    pub points: i32,
    /// See [`Self::points`].
    pub can_move: bool,
}

/// The host's facts of them ([`crate::reach::Hosted::screens`]).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ScreensHost {
    /// The host takes the adventure options; not taken, their notice.
    pub options: bool,
    /// It takes the puzzle map; not taken, nothing.
    pub puzzles: bool,
    /// It takes the scenario information; not taken, its notice.
    pub scenarios: bool,
    /// It takes the digs; not taken, nothing.
    pub digs: bool,
    /// It shows the others' last turns again where the view began after the viewer's last turn's end
    /// and has not all of them (a loaded game, a seat taken again, a hot seat's view left at a
    /// computer's turn's end), and they told the viewer something of the map: before which turn of
    /// the viewer's, by how many of the view's turns began up to it. The view's later turns are the
    /// loop's own.
    pub replays: Option<usize>,
    /// The questions of N and L, by [`Leave`]'s order; none in a multiplayer game, where the keys do
    /// nothing.
    pub leaves: Option<[Arc<MessageBox>; 2]>,
    /// The windows it closed, each by the millisecond it was asked at.
    pub shut: Vec<(u32, Shut)>,
    /// The digs it answered, likewise.
    pub dug: Vec<(u32, Arc<Dig>)>,
    /// The puzzle maps the view of the world showed over itself, each opened (true) and closed
    /// (false) at its millisecond ([`Loop::puzzle_over_world`]).
    pub over_world: Vec<(u32, bool)>,
}

/// The loop's part.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct Screens {
    asked: Option<ScreenAsked>,
    digging: Option<DigAsked>,
    /// The dig whose boxes show or whose sound is waited for.
    pub(super) dug: Option<Arc<Dig>>,
    /// What the game is left for, and when its question's OK closed ([`Loop::left_for`]).
    pub(super) left: Option<(u32, Leave)>,
    /// The others' last turns, for Replay Opponent Turn.
    pub(super) others: Option<Box<super::missed::Kept>>,
    /// Whether the hero was lifted as the adventure options opened: lifted again once what they
    /// said is done.
    pub(super) lifts: bool,
}

impl Screens {
    /// Whether a window of theirs asked before `t` shows.
    pub(super) fn over(&self, t: u32) -> bool {
        self.asked.is_some_and(|a| a.at < t)
    }
}

impl Loop {
    /// The window of theirs asked of the host; the map under it runs the tick alone until
    /// [`Loop::close_screen`].
    #[must_use]
    pub const fn screen_asked(&self) -> Option<ScreenAsked> {
        self.screens.asked
    }

    /// The window asked at `t` closed by the host as `shut` says, with its close as the other
    /// hosted windows' ([`Loop::close_dialog`]).
    pub fn close_screen(&mut self, t: u32, shut: Shut, closing: Option<Closing>) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).screens.shut.push((t, shut));
        self.hosted_closed(t, closing);
        if self.screens.asked.is_some_and(|a| a.at == t) {
            self.screens.asked = None;
        }
    }

    /// The dig asked of the host; nothing changes until [`Loop::add_dig`].
    #[must_use]
    pub const fn dig_asked(&self) -> Option<DigAsked> {
        self.screens.digging
    }

    /// What the dig `asked` tells, given by the host.
    pub fn add_dig(&mut self, asked: &DigAsked, dig: Arc<Dig>) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).screens.dug.push((asked.at, dig));
        self.screens.digging = None;
    }

    /// The view of the world shows the puzzle map over itself (its button's or P's, `open`) or closed
    /// it at `t` (`view_world_proc` 0x5FCC80): the map's sounds alone hear of it.
    pub fn puzzle_over_world(&mut self, t: u32, open: bool) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).screens.over_world.push((t, open));
    }

    /// The puzzle maps over the view of the world opened or closed at `t`: the window's sounds as
    /// over the map; at its close the terrain's track asked again (the view of the world's next
    /// message, 0x5FCB55), the surroundings silent until the map looks for them.
    pub(super) fn world_puzzles(&mut self, t: u32) {
        let told = self.host.iter().flat_map(|h| &h.screens.over_world);
        let due: Vec<bool> = told.filter(|(at, _)| *at == t).map(|&(_, o)| o).collect();
        for open in due {
            if let Some(sound) = &mut self.sound {
                if open {
                    sound.puzzle(t, &self.rules.puzzle);
                } else {
                    sound.puzzle_over(t, &self.rules.puzzle, None);
                }
            }
        }
    }

    /// The window `screen` asked of the host at `t`, unless the host closed the one asked then already (a run again).
    fn ask_screen(&mut self, t: u32, screen: Screen) {
        let closed = self.host.as_ref().is_some_and(|h| h.closed.contains(&t));
        if !closed {
            self.screens
                .asked
                .get_or_insert(ScreenAsked { at: t, screen });
        }
    }

    /// A key of the map's that opens one of them, at its key down.
    pub(super) fn shortcut(&mut self, t: u32, key: Shortcut) -> Result<(), Unplayable> {
        match key {
            Shortcut::Puzzle => self.puzzle_open(t),
            Shortcut::Scenario => self.scenario_open(t),
            Shortcut::Dig => self.dig(t),
            Shortcut::Leave(leave) => self.ask_leave(leave),
        }
    }

    /// N's or L's question opened over the map; nothing where the host has none.
    fn ask_leave(&mut self, leave: Leave) -> Result<(), Unplayable> {
        let laid = self.host.as_ref().and_then(|h| h.screens.leaves.as_ref());
        let Some([new, load]) = laid else {
            return self.unbuilt(Unplayable::Command(panels::id::ADVENTURE));
        };
        let question = Arc::clone(match leave {
            Leave::New => new,
            Leave::Load => load,
        });
        self.open_box(question, Told::Leave(leave));
        Ok(())
    }

    /// What the player left the game for by N or L, and the millisecond of the OK: the view ends
    /// there.
    #[must_use]
    pub const fn left_for(&self) -> Option<(u32, Leave)> {
        self.screens.left
    }

    /// The selected hero put back on its tile where it was lifted, the view drawn with it and
    /// the objects stepped when due (`adventure_hero_stop` 0x417680 with 0, 1).
    fn hero_down(&mut self, t: u32) {
        if self.lifted {
            self.put_back();
            self.draw(t);
            self.step_objects(t);
        }
    }

    /// The Adventure Options button's command (`adventure_command` 0x409D76: 0x41AB00): the
    /// window asked of a host that takes it, else its notice in play.
    pub(super) fn options_open(&mut self, t: u32) -> Result<(), Unplayable> {
        if !self.host.as_ref().is_some_and(|h| h.screens.options) {
            let why = Unplayable::Command(panels::id::ADVENTURE);
            return self.screen(why, Notice::Adventure);
        }
        self.screens.lifts = self.lifted;
        self.hero_down(t);
        let own = !self.drawn.waiting;
        let enabled = Enabled {
            dig: own && self.selected_hero().is_some(),
            replay: own && (self.replay_hosted() || self.replayable()),
        };
        self.ask_screen(t, Screen::Options(enabled));
        Ok(())
    }

    /// The puzzle map (`puzzle_map_show` 0x41A7F0) asked of a host that takes it.
    pub(super) fn puzzle_open(&mut self, t: u32) -> Result<(), Unplayable> {
        if !self.host.as_ref().is_some_and(|h| h.screens.puzzles) {
            self.options_over(t);
            return self.unbuilt(Unplayable::Command(panels::id::ADVENTURE));
        }
        self.hero_down(t);
        if let Some(sound) = &mut self.sound {
            sound.puzzle(t, &self.rules.puzzle);
        }
        self.ask_screen(t, Screen::Puzzle);
        Ok(())
    }

    /// The scenario information (`scenario_info_run` 0x513740) asked of a host that takes it.
    fn scenario_open(&mut self, t: u32) -> Result<(), Unplayable> {
        if !self.host.as_ref().is_some_and(|h| h.screens.scenarios) {
            // (The map client's own window, which has no shell's dialogs.)
            self.options_over(t);
            let why = Unplayable::Command(panels::id::ADVENTURE);
            return self.screen(why, Notice::Scenario);
        }
        self.ask_screen(t, Screen::Scenario);
        Ok(())
    }

    /// The close at `t` of the hosted window asked at `asked`, the mouse at `point`: one of
    /// theirs plays what follows it here. Whether it was.
    pub(super) fn screen_gone(
        &mut self,
        t: u32,
        asked: u32,
        point: [i32; 2],
    ) -> Result<bool, Unplayable> {
        let shut = self.host.as_ref().and_then(|h| {
            let mut shut = h.screens.shut.iter();
            shut.find(|(at, _)| *at == asked).map(|&(_, shut)| shut)
        });
        let Some(shut) = shut else {
            return Ok(false);
        };
        self.pointer = point;
        self.set_cursor(CURSOR_TYPE, 0);
        self.cursor.shown = true;
        let then = match shut {
            Shut::Options(Some(Choice::World)) => self.world(t),
            Shut::Options(Some(Choice::Puzzle)) => self.puzzle_open(t),
            Shut::Options(Some(Choice::Scenario)) => self.scenario_open(t),
            Shut::Options(Some(Choice::Dig)) => self.dig(t),
            Shut::Options(Some(Choice::Replay)) if self.replay_hosted() => {
                self.ask_screen(t, Screen::Replay);
                Ok(())
            }
            Shut::Options(Some(Choice::Replay)) => self.replay_open(t),
            Shut::Replay => {
                // Their walks chose the music and the surroundings.
                let (middle, standing) = (self.middle(), self.standing());
                let sound = self.sound.iter_mut();
                sound.for_each(|sound| {
                    sound.handed(t);
                    sound.own_turn(t, middle, standing);
                });
                self.turn_again(t);
                Ok(())
            }
            Shut::Options(None) | Shut::Scenario => {
                self.options_over(t);
                Ok(())
            }
            Shut::Puzzle => {
                self.puzzle_gone(t);
                self.options_over(t);
                self.entry_over(t, asked)
            }
        };
        then.map(|()| true)
    }

    /// Whether Replay Opponent Turn is the host's: before the viewer's turn that runs, the view was
    /// not told every other's since the viewer's last, and the host has them
    /// ([`ScreensHost::replays`]).
    pub(super) fn replay_hosted(&self) -> bool {
        let host = self.host.as_ref();
        host.is_some_and(|h| h.screens.replays == Some(self.next_turn))
    }

    /// The host has the others' turns before the viewer's that begins after the view's first `turns`
    /// ([`ScreensHost::replays`]).
    pub fn host_replays(&mut self, turns: usize) {
        if let Some(host) = &mut self.host {
            Arc::make_mut(host).screens.replays = Some(turns);
        }
    }

    /// The puzzle map closed (0x41AA69 to 0x41AAC8): the whole screen updated and shown
    /// (`adventure_full_update` 0x417420 with 1, 0; on another's turn the status window keeps the
    /// turn's panel, *provisional*, as [`Loop::world_closed`]), the sounds of the map again.
    fn puzzle_gone(&mut self, t: u32) {
        self.draw_lists();
        if !self.drawn.waiting {
            self.choose(t, true);
        }
        self.draw_minimap();
        self.draw(t);
        let (middle, standing) = (self.middle(), self.standing());
        if let Some(sound) = &mut self.sound {
            sound.puzzle_over(t, &self.rules.puzzle, Some((middle, standing)));
        }
    }

    /// What the adventure options asked for is done: the hero lifted again where it was as they
    /// opened, unless it is already (`mobilize_hero` 0x4175E0 with 0, 0, 1: a dig lifts it, and
    /// the view then stays).
    pub(super) fn options_over(&mut self, t: u32) {
        if core::mem::take(&mut self.screens.lifts) && !self.lifted && self.hero.is_some() {
            self.reselect(t);
        }
    }

    /// The selected hero digs where it stands (`hero_dig` 0x40EC90; the key D and the options'
    /// button): asked of a host that takes digs, its answer told once it came.
    pub(super) fn dig(&mut self, t: u32) -> Result<(), Unplayable> {
        let hero = self.index.filter(|_| !self.drawn.waiting);
        let hero = hero.filter(|_| self.selected_hero().is_some());
        let Some((hero, host)) = hero.zip(self.host.as_ref()) else {
            self.options_over(t);
            return Ok(());
        };
        if !host.screens.digs {
            self.options_over(t);
            return self.unbuilt(Unplayable::Command(panels::id::ADVENTURE));
        }
        let told = host.screens.dug.iter().find(|(at, _)| *at == t);
        let Some(dig) = told.map(|(_, dig)| Arc::clone(dig)) else {
            let stand = self.stand_of(hero, host);
            self.screens
                .digging
                .get_or_insert(DigAsked { at: t, stand });
            return Ok(());
        };
        // Its points and what it found change the hero's reach.
        self.answers_taken += 1;
        if dig.lifts && !self.lifted {
            self.lift(t, false);
        }
        if let Some(dug) = &dig.dug {
            let name = self.rules.dig[0].clone();
            if let Some(sound) = &mut self.sound {
                sound.effect(t, &name);
                if dug.found {
                    sound.effect(t, &self.rules.dig[1]);
                }
            }
            self.sample = dug.sample.map(|length| Sample::begun(name, t, length));
            self.sight(&dug.seen);
        }
        self.screens.dug = Some(dig);
        self.dig_box(t, 0)
    }

    /// The dig's box `k` opened, or past its last what ends it: a refusal's nothing, a dig
    /// taken's its sound waited for (0x40F0C7), then [`Loop::dug`].
    pub(super) fn dig_box(&mut self, t: u32, k: usize) -> Result<(), Unplayable> {
        let Some(dig) = self.screens.dug.clone() else {
            self.idle_message(t);
            return Ok(());
        };
        if let Some(laid) = dig.boxes.get(k) {
            self.open_box(Arc::clone(laid), Told::Dig(k));
            return Ok(());
        }
        let Some(dug) = &dig.dug else {
            self.screens.dug = None;
            self.options_over(t);
            self.idle_message(t);
            return Ok(());
        };
        if dug.found
            && let Some(sound) = &mut self.sound
        {
            sound.walk_music(t);
        }
        self.wait_sample(t, Vec::new(), Sounded::Dug)
    }

    /// A dig taken ended at `t` (0x40F0D3 to 0x40F1A0): the hero's points gone, the status
    /// window built again; a hero that cannot move on its path made again and the view drawn,
    /// the lists, Next Hero by the kingdom; then the options' end and the messages `queued`.
    pub(super) fn dug(&mut self, t: u32, queued: Vec<Action>) -> Result<(), Unplayable> {
        let dig = self.screens.dug.take();
        if let Some(dug) = dig.as_ref().and_then(|d| d.dug.as_ref()) {
            self.left_with(dug.points, Some(dug.can_move));
        }
        self.choose(t, true);
        if !self.can_move_on() {
            self.make_path(t);
            self.draw(t);
            self.cannot_move_on();
        }
        self.options_over(t);
        self.resume(t, queued)
    }
}
