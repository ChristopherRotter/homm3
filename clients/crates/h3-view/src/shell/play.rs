//! Play's start (E27 M3 T6; `docs/epics/E27-design.md` §3.17, §32; CLT-Q135 (a), decision 44):
//! the loading screen, its bar filled by the client's own steps, the fade out at play's start,
//! then at the black play (the window's adapter hands a begun game to the map client's play: E27,
//! "Begin calls play") or the client's notice over the main menu, its OK the main menu.
//!
//! - **The loading screen** (`loading_screen_open` 0x4ED350, from Begin's tail 0x58C255 and again
//!   from the adventure manager's start 0x407517): `loadbar.pcx` copied whole to (0, 0), then the
//!   bar's pieces drawn so far, frames 0 to count − 1 of `loadprog.def` by the plain drawer at
//!   (395 + 18 *i*, 548). Its first opening loads both and sets the count 0; play frees them
//!   (`game_main` 0x4EFDBA), so every begin starts empty.
//! - **The bar's steps** (`load_progress_step` 0x4ED2A0, 39 callers): the count one more, at most
//!   20, the pieces drawn again. The original steps through the begin (`new_game_start` 4 times,
//!   the map's load and the adventure manager's start: more than 20), so the bar shows full
//!   before play; it fills in real time, the clock not read (the harness sees it full only). The
//!   client steps it as its own work goes ([`Play::step`]: the adapter's), then fills it
//!   ([`Play::loaded`]).
//! - **The fade** (the adventure manager's start 0x407526: `window_manager_state` with 1, 4, 1 →
//!   `screen_fade_out` 0x6030E0, §10): the loading screen as it shows, the mouse hidden; each
//!   channel shifted down 0, 1 and 2 bits, each step 50 ms of the clock after the last began
//!   ([`super::start::FADE_STEP`]); then black, where the original fades the map in (0x6032E0).
//!   On the harness's frozen clock: the steps at Begin's release, + 100 ms (the input's step) and
//!   + 150 (`adv-begin`'s `bar` clip: 1 100 and 1 150).
//! - **The notice** (decision 44): at the black ([`Play::noticing`]) the window's adapter plays a
//!   begun game, or a loaded one (E27 M5 T5a, decision 82: restored from its commands);
//!   otherwise the client's notice shows over the main menu ([`super::menu::STUBS`]:
//!   `shell.stub.play`, or the adapter's own, [`Play::notice`]: the engine's or play's refusal of
//!   the game, a load whose names change the save's humans: CLT-STUB-13, narrowed); its OK ends
//!   play with the main menu. A replay and the words stop under it.
//!
//! The busy cursor of Begin's tail (before 0x58C255) is not drawn: the loading screen shows no cursor
//! (*provisional*: no recording shows the screen before the fade, whose mouse is hidden).
//!
//! **Play's end** (E27 M5 T3b, decision 97; design §5.3, §4.10): after every end of play the
//! original's window manager fades the screen out (`game_main` after `executive_loop`: 0x602C50
//! (1, 4, 0), `screen_fade_out`) before the next screen ([`Ending`]): play's last frame (the map
//! as the close of the dialog that ended play draws it whole: play shows it before it returns,
//! decision 99) with each channel shifted down 0, 1 and 2 bits, each step 50 ms of the clock
//! after the last began, then black, where play's request is taken (the menu loop's top: the
//! main menu, Load Game's menu, the end, or the restart's loading screen, §4.6). The cursor stays
//! over it unfaded, the arrow play left: the adventure map's (`cradvntr.def`) in the original's
//! profile (CLT-Q137 (b)'s class: the client's keeps the default one); the menu loop's top sets
//! the default one again (0x4EE8CC: `mouse_set_cursor(0, 0)`) for the next screen (recorded: Load
//! Game's menu after play shows it, `opt-load`'s `menu`).

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_ui::ui::Draw;
use serde::Deserialize;

use super::Ended;
use super::keys::{Command, Context};
use super::menu::{Arrow, Did, Hovers, Menu};
use super::start::{FADE_STEP, faded};
use crate::message::MessageBox;

/// The bar's most pieces (`load_progress_step`'s 0x14).
pub const STEPS: u8 = 20;

/// The loading screen's look (the shell's layout `[loading]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoadingLook {
    /// The picture copied whole to (0, 0): `loadbar.pcx`.
    pub background: String,
    /// The bar's pieces: `loadprog.def`, frame *i* the *i*-th piece.
    pub bar: String,
    /// The first piece's corner: (395, 548).
    pub at: [i32; 2],
    /// From a piece to the next: 18.
    pub step: i32,
}

/// Where play's start is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// The bar stepping.
    Loading,
    /// The fade's step showing (its channels shifted down so many bits), begun at a time.
    Fading {
        /// The shift: 0 to 2.
        shift: u8,
        /// When it began.
        at: u32,
    },
    /// The client's notice over the main menu.
    Notice,
}

/// Play's start: the loading screen, then the stub's menu under its notice.
// stub: CLT-STUB-13 (play: a load whose names change the save's humans kept, play takes none)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Play {
    count: u8,
    state: State,
    /// The main menu under the stub's notice, shown at the fade's black.
    then: Menu,
}

impl Play {
    /// The loading screen opened (its bar empty), `then` the stub's menu under its notice.
    #[must_use]
    pub const fn new(then: Menu) -> Self {
        Self {
            count: 0,
            state: State::Loading,
            then,
        }
    }

    /// A step of the bar (`load_progress_step`): one piece more, at most [`STEPS`]; none once
    /// loaded.
    pub fn step(&mut self) {
        if self.state == State::Loading {
            self.count = (self.count + 1).min(STEPS);
        }
    }

    /// The load done at `now`: the bar's last steps (full), the fade begun (its first step, the
    /// screen as it is); nothing once loaded.
    pub fn loaded(&mut self, now: u32) {
        if self.state == State::Loading {
            self.count = STEPS;
            self.state = State::Fading { shift: 0, at: now };
        }
    }

    /// The adapter's notice in place of the stub's (its [`MessageBox`]): the engine refused the
    /// begin's setup (E27 M3 T6), or a save loaded or refused (E27 M4 T4b2).
    pub fn notice(&mut self, notice: MessageBox) {
        let screen = self.then.screen();
        let menu = self.then.clone();
        self.then = menu.stub(screen, notice);
    }

    /// The shell's clock is `now`: the fade's steps due run, each 50 ms after the last began (the
    /// first reading at or past it); after the third the black and the notice. Whether what shows
    /// changed.
    pub fn clock(&mut self, now: u32) -> bool {
        let before = self.state;
        while let State::Fading { shift, at } = self.state {
            if now.wrapping_sub(at) as i32 >= FADE_STEP as i32 {
                self.state = if shift < 2 {
                    State::Fading {
                        shift: shift + 1,
                        at: now,
                    }
                } else {
                    State::Notice
                };
            } else {
                break;
            }
        }
        self.state != before
    }

    /// The pieces of the bar drawn.
    #[must_use]
    pub const fn count(&self) -> u8 {
        self.count
    }

    /// The fade's shift showing (0 while loading or under the notice).
    #[must_use]
    pub const fn shift(&self) -> u8 {
        match self.state {
            State::Fading { shift, .. } => shift,
            _ => 0,
        }
    }

    /// Whether the client's notice shows (the fade's black past).
    #[must_use]
    pub const fn noticing(&self) -> bool {
        matches!(self.state, State::Notice)
    }

    /// The stub's menu under its notice.
    #[must_use]
    pub const fn menu(&self) -> &Menu {
        &self.then
    }

    /// The loading screen's draws over its background (`look`'s): the bar's pieces so far.
    #[must_use]
    pub fn draws(&self, look: &LoadingLook) -> Vec<Draw> {
        (0..self.count)
            .map(|i| Draw::Button {
                def: look.bar.clone(),
                frame: u32::from(i),
                x: look.at[0] + look.step * i32::from(i),
                y: look.at[1],
                mirrored: false,
                player: None,
            })
            .collect()
    }

    /// The menus' last items: the menu's.
    #[must_use]
    pub fn hovers(&self) -> Hovers {
        self.then.hovers()
    }

    /// Where it takes its keys: the notice's (the keys go nowhere before it shows).
    #[must_use]
    pub const fn context(&self) -> Context {
        self.then.context()
    }

    /// The menu under the notice, once it shows.
    const fn taking(&mut self) -> Option<&mut Menu> {
        if self.noticing() {
            Some(&mut self.then)
        } else {
            None
        }
    }

    /// The mouse moved to `point`.
    pub fn moved(&mut self, point: [i32; 2]) -> Did {
        self.taking().map_or_else(Did::default, |m| m.moved(point))
    }

    /// The left button pressed at `point`.
    pub fn press(&mut self, point: [i32; 2]) -> Did {
        self.taking().map_or_else(Did::default, |m| m.press(point))
    }

    /// The left button released.
    pub fn release(&mut self) -> Did {
        self.taking().map_or_else(Did::default, Menu::release)
    }

    /// The right button pressed at `point`.
    pub fn right(&mut self, point: [i32; 2]) -> Did {
        self.taking().map_or_else(Did::default, |m| m.right(point))
    }

    /// The right button released.
    pub fn right_release(&mut self) -> Did {
        self.taking().map_or_else(Did::default, Menu::right_release)
    }

    /// A key down: its command `command` (the notice's), its name `by`.
    pub fn key(&mut self, command: Option<Command>, by: &str) -> Did {
        match (self.taking(), command) {
            (Some(m), Some(c)) => m.key(c, by),
            _ => Did::default(),
        }
    }

    /// The key `by` released.
    pub fn key_up(&mut self, by: &str) -> Did {
        self.taking().map_or_else(Did::default, |m| m.key_up(by))
    }
}

/// Play's end (E27 M5 T3b): play's last frame faded out, then play's request taken at the black
/// ([`Ending::clock`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ending {
    /// Play's last frame, the cursor not in it but where play drew it (the shell's covers it).
    picture: Pixels,
    /// The fade's shift showing: 0 to 2.
    shift: u8,
    /// When it began.
    at: u32,
    /// What ends play at the black (once: none after).
    ended: Option<Ended>,
    /// The arrow over the fade: the one play left.
    arrow: Arrow,
    /// The menus' last items carried on to the next screen, the default arrow among them.
    hovers: Hovers,
}

impl Ending {
    /// Play's end `ended` at `now`: its last frame `picture` (800 × 600, the game's format) as the
    /// fade's first step, the arrow play left over it (the adventure map's in `bugs`' original
    /// profile), the menus' last items `hovers` carried on with the default arrow (the menu loop's
    /// top).
    #[must_use]
    pub fn new(picture: Pixels, ended: Ended, now: u32, hovers: Hovers, bugs: Bugs) -> Self {
        Self {
            picture,
            shift: 0,
            at: now,
            ended: Some(ended),
            arrow: match bugs {
                Bugs::Original => Arrow::Adventure,
                Bugs::Fixed => Arrow::Default,
            },
            hovers: Hovers {
                arrow: Arrow::Default,
                ..hovers
            },
        }
    }

    /// The shell's clock is `now`: the fade's steps due run, each 50 ms after the last began (the
    /// first reading at or past it); after the third the black, and play's end with it. Whether
    /// what shows changed, and the end.
    pub fn clock(&mut self, now: u32) -> Did {
        let mut did = Did::default();
        while self.ended.is_some() && now.wrapping_sub(self.at) as i32 >= FADE_STEP as i32 {
            if self.shift < 2 {
                self.shift += 1;
                self.at = now;
                did.changed = true;
            } else {
                did.ended = self.ended.take();
            }
        }
        did
    }

    /// The fade's shift showing.
    #[must_use]
    pub const fn shift(&self) -> u8 {
        self.shift
    }

    /// What shows: play's last frame with its channels shifted down by the fade's step.
    #[must_use]
    pub fn frame(&self) -> Pixels {
        let mut out = self.picture.clone();
        faded(&self.picture, &mut out, self.shift);
        out
    }

    /// The arrow over the fade: the one play left.
    #[must_use]
    pub const fn arrow(&self) -> Arrow {
        self.arrow
    }

    /// The menus' last items carried on to the next screen, the default arrow among them.
    #[must_use]
    pub const fn hovers(&self) -> Hovers {
        self.hovers
    }
}

#[cfg(test)]
mod tests;
