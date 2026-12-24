//! The system options the map's play reads (E24 M8 T10, item 19; `docs/epics/E24-design-m8.md`
//! §8.60): the host's settings at the view's start and after each dialog that changed them, as the
//! original's globals are read (`scripts/exe.py refs`):
//!
//! | Setting | Read | By |
//! |---|---|---|
//! | Walk Speed 0x69875C | at each step's animation of a player human here | `hero_walk_animation` 0x480421 |
//! | Computer Walk Speed 0x698758 | at each step's of every other player: a computer, another machine's human | the same |
//! | Blackout Computer 0x698790 | at each step and choice of such a player's hero; at a computer's turn's start here | `hero_move_step` 0x4806CF, `step_seen` 0x480028, `hero_select` 0x417D80, `covered_view_redraw` 0x4CA613 |
//! | Window Scroll Speed 0x69878C | at each step of the view | `view_scroll` 0x4195C6 |
//! | Show Route 0x698774 | at a click on a tile, a walk's start and its end | `tile_click_path` 0x40A993, `hero_move_loop` 0x407DF1, 0x40802E |
//! | Sound Volume 0x698764, above 0 or not | at each scan of the map's surroundings: a selection's, a step's end | `ambient_sounds_at` 0x41844D |
//! | Move Reminder 0x698778 | at End Turn's command | `adventure_command` 0x409D31 |

use alloc::vec::Vec;

use h3_map::model::Pos;

use crate::live::{Arrow, Covered};
use crate::sequence::{DEFAULT_HERO_SPEED, DEFAULT_SCROLL_SPEED};

use super::{Action, By, Computer, Direction, Loop, Rules, remade};

/// The system options as the loop reads them ([`crate::reach::Hosted::options`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Walk Speed (1 to 4).
    pub hero_speed: usize,
    /// Computer Walk Speed (2 to 5) and Blackout Computer.
    pub computer: Computer,
    /// Window Scroll Speed (0 to 2).
    pub scroll_speed: usize,
    /// Show Route: a click shows the path, its destination's second click walks it; off, a click
    /// walks at once and no path shows.
    pub show_route: bool,
    /// Move Reminder: End Turn's question with a hero able to move.
    pub move_reminder: bool,
    /// Sound Volume above 0: the map's surroundings are looked for (how loud is the window's).
    pub effects: bool,
}

/// The path shown or not by Show Route, and the click with Ctrl that shows it either way.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Route {
    /// Show Route off ([`Options::show_route`]).
    off: bool,
    /// The button pressed with Ctrl held (the message's modifiers +0xC, 0xC): the press under way.
    aimed: bool,
    /// The walk under way shows no path (`hero_move_loop` 0x407DF1 to 0x407E67: Show Route off
    /// and none shown as it began).
    unshown: bool,
    /// The rest of a path that a walk which showed none stopped short of (the hero's destination
    /// stays, 0x4080BF: `super::goals`): the map's hero, its tile and the arrows, shown when the
    /// hero is chosen again until the host tells the path anew.
    kept: Option<(usize, Pos, Vec<Arrow>)>,
}

#[cfg(test)]
impl Route {
    /// Show Route off, no walk under way.
    pub(super) fn off() -> Self {
        Self {
            off: true,
            ..Self::default()
        }
    }
}

impl Rules {
    /// The tiles the view scrolls by at Window Scroll Speed `speed` (`scroll_steps` 0x63A66C);
    /// one out of range the original's default (`settings_check` 0x50B260; M2 T6a, R1-7).
    pub(super) fn scroll_step(&self, speed: usize) -> i32 {
        self.steps
            .get(speed)
            .or_else(|| self.steps.get(DEFAULT_SCROLL_SPEED))
            .copied()
            .unwrap_or(1)
    }

    /// The pixels each frame of a step slides the view by at Walk Speed `speed` (none: one draw);
    /// one out of range the original's default, as [`Rules::scroll_step`].
    pub(super) fn walk_pixels(&self, speed: usize) -> Vec<i32> {
        speed
            .checked_sub(1)
            .and_then(|i| self.walk.pixels.get(i))
            .or_else(|| self.walk.pixels.get(DEFAULT_HERO_SPEED - 1))
            .cloned()
            .unwrap_or_default()
    }

    /// The same at Computer Walk Speed `speed` (design §5.2: `walk_frame_pixels` by the option's
    /// number); 5, past the tables, one draw (*provisional*: the dialog sets it with Blackout
    /// Computer alone, which draws no step).
    pub(super) fn computer_pixels(&self, speed: usize) -> Vec<i32> {
        speed
            .checked_sub(1)
            .and_then(|i| self.walk.pixels.get(i))
            .cloned()
            .unwrap_or_default()
    }
}

impl Loop {
    /// The system options from the millisecond `at` on (a hosted dialog's close; 0 the view's
    /// start), kept with the host's facts: a run from before it takes them there again.
    pub fn set_options(&mut self, at: u32, options: Options) {
        if let Some(host) = &mut self.host {
            alloc::sync::Arc::make_mut(host).options.push((at, options));
        }
    }

    /// The options given for `t` taken ([`Loop::set_options`]).
    pub(super) fn options_due(&mut self, t: u32) {
        let due = self.host.as_ref().and_then(|h| {
            let mut given = h.options.iter().rev();
            given.find(|(at, _)| *at == t).map(|&(_, o)| o)
        });
        if let Some(options) = due {
            self.step = self.rules.scroll_step(options.scroll_speed);
            self.pixels = self.rules.walk_pixels(options.hero_speed);
            self.computer_speed = options.computer.speed;
            self.blackout = options.computer.blackout;
            self.route.off = !options.show_route;
            self.move_reminder = options.move_reminder;
            let middle = self.middle();
            if let Some(sound) = &mut self.sound
                && sound.audible(options.effects)
                && self.switching.is_none()
                && let Some(hero) = self.hero
            {
                // The dialog's close chooses its hero again (`system_options_open` 0x41AC52 lays it
                // down, `mobilize_hero` after it: `hero_select`'s scan, 0x4180FF); a battle's return
                // its own ([`Loop::after_battle`]).
                sound.select(t, middle, hero.at, false);
            }
        }
    }

    /// `action` as the map's handlers take it: a press with Ctrl held a press, marked for the
    /// path's click ([`Loop::click`]).
    pub(super) fn aimed(&mut self, action: Action) -> Action {
        self.route.aimed = matches!(action, Action::PathPress(_));
        match action {
            Action::PathPress(at) => Action::Press(at),
            other => other,
        }
    }

    /// Whether a click on the path's destination walks it (0x40A983 to 0x40A9CE): not with Ctrl
    /// held, which makes the path there again.
    pub(super) const fn walks_again(&self) -> bool {
        !self.route.aimed
    }

    /// Whether a click on a tile walks there at once (0x40A983 to 0x40A99A): Show Route off, the
    /// hero able to move (else its path shows, all red) and Ctrl not held.
    pub(super) fn walks_at_once(&self) -> bool {
        self.route.off && !self.route.aimed && self.can_move_on()
    }

    /// The selected hero's walk along `path` at once, by a click with Show Route off
    /// (`hero_move_loop` 0x407B80 from 0x40AACB): with a path shown before it the new one shows
    /// (`make_hero_path` 0x407E71), else none (its button disabled, 0x407E2C).
    pub(super) fn walk_at_once(&mut self, t: u32, to: Pos, path: Vec<(Direction, Arrow)>) {
        let before = core::mem::replace(&mut self.path, path);
        // The engine's walk asked first: nothing changes until the host gives it.
        self.by = By::Walk;
        let tiles = self.path_steps().iter().map(|&(_, at)| at).collect();
        if self.hosted_walk(t, tiles) {
            self.path = before;
            return;
        }
        self.aim(Some(to));
        self.route.unshown = before.is_empty();
        self.buttons.move_hero = !self.route.unshown && self.green();
        self.walk_path(t);
    }

    /// Whether the path under way shows (its arrows drawn).
    pub(super) const fn route_shown(&self) -> bool {
        !self.route.unshown
    }

    /// A hero's walk or key's step beginning: the destination kept before it is no more.
    pub(super) fn route_begins(&mut self) {
        self.route.kept = None;
    }

    /// A walk ended by a message with Show Route off: the path cleared and the hero's destination
    /// with it (0x408035 to 0x4080AE).
    pub(super) fn route_stopped(&mut self) {
        if self.route.off {
            self.path.clear();
            self.aim(None);
        }
    }

    /// A walk's end: the rest of a path it did not show stays unshown, the hero's destination
    /// kept (0x4080BD), while the hero can move on; else it shows (0x4081A6, whatever Show Route
    /// says: the red arrows of the days to come).
    pub(super) fn route_ends(&mut self) {
        if core::mem::take(&mut self.route.unshown)
            && !self.path.is_empty()
            && self.green()
            && self.can_move_on()
        {
            self.unshown();
            let rest = core::mem::take(&mut self.path);
            self.route.kept = self.index.zip(self.hero).map(|(index, hero)| {
                let arrows = rest.into_iter().map(|(_, a)| a).collect();
                (index, hero.at, arrows)
            });
        }
    }

    /// The path a choice of the selected hero makes again from its destination (0x417FE2): the
    /// one shown, else the destination kept without one.
    pub(super) fn route_again(&self) -> Vec<(Direction, Arrow)> {
        if !self.path.is_empty() {
            return self.path.clone();
        }
        let standing = self.index.zip(self.hero).map(|(i, h)| (i, h.at));
        self.route
            .kept
            .as_ref()
            .filter(|&&(index, at, _)| standing == Some((index, at)))
            .and_then(|(_, at, arrows)| remade(*at, arrows))
            .unwrap_or_default()
    }

    /// The cover over a computer's turn on this machine under Blackout Computer
    /// (`covered_view_redraw` 0x4CA5B0, 0x4CA633 to 0x4CA6C9), none otherwise: the view as
    /// unexplored from the map's corner, the lists' slots empty, the viewer's resource bar, the
    /// shield. Never in a server's view (MCL-Q194 (b)): the server plays its computers, and every
    /// seat has its map meanwhile (the original's guest gets message 1016, which covers nothing).
    pub(super) fn blackout_cover(&self) -> Option<Covered> {
        let computer = self.ai.as_ref().is_some_and(|ai| ai.status.value > 0);
        (self.blackout && computer && !self.drawn.waiting).then_some(Covered {
            frame: self.framed,
            date: self.kingdom.date,
            quests: self.kingdom.quests,
            resources: Some(self.kingdom.resources),
            started: false,
            lists: false,
            shown: None,
        })
    }

    /// The cover drawn at `t` as a computer's turn starts here under Blackout Computer
    /// ([`Loop::blackout_cover`]), nothing without one: every step of the turn is unseen, so it
    /// stands until the next human's start draws the screen whole. The turn takes no time on the
    /// map's clock: in play the draw is kept for the window, as a step at speed 4 is.
    pub(super) fn black_out(&mut self, t: u32) {
        if let Some(cover) = self.blackout_cover() {
            self.covered = Some(cover);
            self.draw(t);
            self.held_draw(t);
        }
    }

    /// The boxes before an uncovered human's start's redraw over a computer's turn's cover
    /// (`minimap_redraw` 0x4C786C and the lists drawn before them): the minimap drawn over the
    /// shield, the lists and the resource bar the day's, the view still covered.
    pub(super) fn cover_started(&mut self) {
        let (resources, date) = (self.kingdom.resources, self.kingdom.date);
        self.covered = self.covered.map(|c| Covered {
            resources: Some(resources),
            date,
            started: true,
            lists: true,
            ..c
        });
        self.drawn.cover = self.covered;
    }

    /// The screen as the draw at `t` left it kept for the window (E24 M4 T1b2, [`Loop::take_held`]:
    /// a draw shown at once with no wait after it), in play alone: a recording's frames are its
    /// milliseconds' last.
    pub(super) fn held_draw(&mut self, t: u32) {
        if self.live {
            let state = self.state(t);
            self.within.push(state);
        }
    }
}
