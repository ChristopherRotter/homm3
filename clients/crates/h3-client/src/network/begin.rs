//! A server's game on its way into play (E24 M8 T7e, `docs/epics/E24-design-m8.md` §8.48,
//! *provisional*): behind the loading screen, from the network scenario screen's Begin
//! (`new_game_start` 0x58C570 on the host, `network_game_join` 0x589B20 on a guest) or from the
//! command line's `--online`, until play takes the seat at the fade's black
//! (`h3_map_client::connect::play_seat`).
//!
//! - **The host's file** ([`super::setup::Room::sending`]): the loading screen shows over the
//!   scenario screen while it goes up, the corner window its share; a refusal shows the scenario
//!   screen again with its box.
//! - **A seat taken** ([`Launch`]): the seat's first view of the game and the rules, polled each
//!   turn of the window's loop, a piece of the bar each; a guest's corner window tells its first
//!   view come or not (`MCL-STUB-54`: the wire tells no share of it).
//! - **The seat's end** ([`Hosting::played`]): the view's report on standard error; with the
//!   shell's `--check` the view's frames and the seat's record checked.
//! - **A loss** before play: GENRLTXT 329's box over the main menu (MCL-Q115 (b)).

use std::path::PathBuf;
use std::thread::{self, JoinHandle};

use h3_battle_client::assets;
use h3_battle_client::audio::HostSound;
use h3_map_client::connect::{self, Taken, Waits};
use h3_map_client::play::{Dialogs, End, Folders, Windowed};
use h3_sdl::Window;
use h3_view::shell::transfer::Transfer;

/// The packs' folder, which the game's rules are compiled of.
#[must_use]
pub fn packs() -> PathBuf {
    assets::clients_dir().join("../packs")
}

/// A seat still waiting for what play needs (a test's beside [`Taken`]).
pub trait Waiting {
    /// What came read, nothing waited for: what it still waits for.
    ///
    /// # Errors
    /// The seat or its game's rules are lost.
    fn waits(&mut self) -> Result<Waits, String>;
}

impl Waiting for Taken {
    fn waits(&mut self) -> Result<Waits, String> {
        Self::waits(self)
    }
}

/// A seat dialed beside the window: it, or why not, and what happened.
type Dialing<S> = JoinHandle<(Result<S, String>, Vec<String>)>;

/// `dial` on a thread of its own.
fn beside<S: Send + 'static>(
    dial: impl FnOnce() -> (Result<S, String>, Vec<String>) + Send + 'static,
) -> Result<Dialing<S>, String> {
    thread::Builder::new()
        .name("h3-client shell's seat".to_owned())
        .spawn(dial)
        .map_err(|e| format!("the seat's thread: {e}"))
}

/// Where the seat is.
#[derive(Debug)]
enum Stage<S> {
    /// Dialed and taken on a thread of its own.
    Dialing(Dialing<S>),
    /// Taken.
    Seat(Box<S>),
    /// Lost, and told.
    Lost,
}

/// What a turn of the window's loop brought.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Went {
    /// The pieces the loading bar grows by.
    pub steps: u8,
    /// The corner window shows something new.
    pub changed: bool,
    /// Everything is there: play may start.
    pub ready: bool,
    /// The seat is lost, and why.
    pub lost: Option<String>,
    /// Lines for standard error.
    pub notes: Vec<String>,
}

/// A server's game's seat behind the loading screen.
#[derive(Debug)]
pub struct Launch<S = Taken> {
    stage: Stage<S>,
    /// Whether this machine sent the map (the host's), else it receives the game.
    sent: bool,
    /// What the seat waited for last.
    waited: Waits,
    /// Whether everything is there.
    ready: bool,
}

impl Launch {
    /// The seat `options` names, dialed at once beside the window (`--online`).
    ///
    /// # Errors
    /// The thread does not start.
    pub fn dialing(options: connect::Options) -> Result<Self, String> {
        let dialing = beside(move || {
            let mut lines = Vec::new();
            (connect::dialed(&options, &mut lines), lines)
        })?;
        Ok(Self::at(Stage::Dialing(dialing), false))
    }
}

impl<S: Waiting> Launch<S> {
    /// The seat `seat` of a game begun from its setup, whose map this machine `sent` or not.
    #[must_use]
    pub fn of(seat: S, sent: bool) -> Self {
        Self::at(Stage::Seat(Box::new(seat)), sent)
    }

    const fn at(stage: Stage<S>, sent: bool) -> Self {
        Self {
            stage,
            sent,
            waited: Waits {
                view: true,
                rules: true,
            },
            ready: false,
        }
    }

    /// A turn of the window's loop, nothing waited for.
    pub fn pass(&mut self) -> Went {
        let mut went = Went::default();
        if matches!(&self.stage, Stage::Dialing(dialing) if dialing.is_finished())
            && let Stage::Dialing(dialing) = std::mem::replace(&mut self.stage, Stage::Lost)
        {
            let ended = || (Err("the seat's thread ended".to_owned()), Vec::new());
            let (seat, notes) = dialing.join().unwrap_or_else(|_| ended());
            went.notes = notes;
            match seat {
                Ok(seat) => {
                    self.stage = Stage::Seat(Box::new(seat));
                    went.steps += 1;
                }
                Err(why) => went.lost = Some(why),
            }
        }
        let Stage::Seat(seat) = &mut self.stage else {
            return went;
        };
        if self.ready {
            return went;
        }
        match seat.waits() {
            Ok(waits) => {
                let before = std::mem::replace(&mut self.waited, waits);
                went.steps += u8::from(before.view && !waits.view);
                went.steps += u8::from(before.rules && !waits.rules);
                self.ready = waits.done();
                went.ready = self.ready;
                // (The corner window goes as the seat is ready.)
                went.changed = went.ready || (before.view != waits.view && !self.sent);
            }
            Err(why) => {
                self.stage = Stage::Lost;
                went.lost = Some(why);
            }
        }
        went
    }

    /// The corner window until play may start: the host's file whole, a guest's first view come or
    /// not.
    // stub: MCL-STUB-54 (a guest's share within its first view)
    #[must_use]
    pub fn transfer(&self) -> Option<Transfer> {
        let received = usize::from(self.sent || !self.waited.view);
        (!self.ready && !matches!(self.stage, Stage::Lost))
            .then(|| Transfer::new(self.sent, received, 1))
    }

    /// The seat for play, once everything is there.
    #[must_use]
    pub fn seat(self) -> Option<Box<S>> {
        match self.stage {
            Stage::Seat(seat) if self.ready => Some(seat),
            _ => None,
        }
    }
}

/// The shell's way to play a seat.
#[derive(Debug)]
pub struct Hosting<'h> {
    /// Where play reads its files and how it draws.
    pub folders: &'h Folders,
    /// The view's frames read back and its record checked, for at most this many seconds (the
    /// shell's `--check`: the runners').
    pub check: Option<u32>,
}

impl Hosting<'_> {
    /// `seat` played in the shell's window and on its sound with its `dialogs`, the map faded in
    /// after its black; what happened goes to standard error.
    ///
    /// # Errors
    /// As `h3_map_client::connect::play_seat`'s; a check that failed.
    pub fn played(
        &self,
        seat: &mut Taken,
        (window, sound): (&mut Window, &mut Option<HostSound>),
        dialogs: &mut dyn Dialogs,
    ) -> Result<End, String> {
        let windowed = Windowed {
            folders: self.folders.clone(),
            scale: None,
            mute: false,
            run: self.check.map(|seconds| (seconds, true)),
            drawn_cursor: false,
            pressed: false,
            fade_in: true,
        };
        let (mut lines, held, end) =
            connect::play_seat(seat, window, sound, &windowed, Some(dialogs))?;
        let closed = seat.close(&end, self.check.is_some(), &mut lines);
        for line in lines {
            eprintln!("h3-client shell: online: {line}");
        }
        // (The game is over for this machine: only a check minds how its record stands.)
        match closed {
            Err(why) if self.check.is_some() => Err(format!("the seat's check: {why}")),
            _ if !held => Err("the seat's check: its frames".to_owned()),
            _ => Ok(end),
        }
    }
}

/// The arguments of `line` (`--online`'s), apart by white space, a part in single or double quotes
/// kept whole.
///
/// # Errors
/// A quote that does not close.
pub fn arguments(line: &str) -> Result<Vec<String>, String> {
    let mut all: Vec<String> = Vec::new();
    // The argument under way, and the quote open in it.
    let mut under: Option<String> = None;
    let mut quote = None;
    for c in line.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            None if matches!(c, '"' | '\'') => {
                quote = Some(c);
                under.get_or_insert_default();
            }
            None if c.is_whitespace() => all.extend(under.take()),
            _ => under.get_or_insert_default().push(c),
        }
    }
    all.extend(under);
    match quote {
        Some(open) => Err(format!("a quote {open} does not close: {line}")),
        None => Ok(all),
    }
}

/// `line`'s seat (`--online`): `h3-map-view connect`'s arguments, the window's own the shell's.
///
/// # Errors
/// An argument `connect` does not take, or one of its window's.
pub fn online(line: &str) -> Result<connect::Options, String> {
    let options = connect::Options::parse(&arguments(line)?)?;
    if options.window.is_some() || options.days.is_some() || options.script.is_some() {
        return Err("--online plays in the shell's window: no --window, --days, --script".into());
    }
    Ok(options)
}

#[cfg(test)]
mod tests;
