//! A seat of a server's game handed to play by its host (E24 M8 T7e,
//! `docs/epics/E24-design-m8.md` §8.48 and §8.50's step b6, *provisional*): one function,
//! [`play_seat`], plays it in the window, on the sound and with the dialogs its host lends, as
//! [`crate::play::play`] plays a game begun on this machine. Its callers: `h3-map-view connect
//! --window` ([`in_window`], a window of its own), the shell from the network scenario screen's
//! Begin ([`Taken::begun`]) and the shell's `--online` ([`dialed`]).
//!
//! - **A seat taken** ([`Taken`]): the connection's seat, the game's rules, compiled of the
//!   server's manifest on a thread of their own, and what play shows that no frame tells
//!   ([`Shown`]): the players' names and the chat lines of the wait at Begin.
//! - **Polled, never waited for** ([`Taken::waits`]): a window draws its loading screen on until
//!   the seat's first view of the game and the rules are there; play then opens its view at once.
//! - **The seat kept** ([`crate::leaving`]): its token beside the pins from the hand-over on, and
//!   forgotten at [`Taken::close`] once it takes nothing again.
//! - **The names** (MCL-Q107 (c)): the slots' of the setup, by the colours they held; for a seat taken
//!   again those its server tells (`GameJoined::names`, E24 M8, v168), else the colours' names.

use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use h3_battle_client::audio::HostSound;
use h3_battle_client::writes;
use h3_game::GameRuleset;
use h3_protocol::wire::game::GameManifest;
use h3_sdl::Window;

use super::{Game, Options, checked, taken};
use crate::host::Host as _;
use crate::leaving::{self, Seats};
use crate::play::{self, Dialogs, End, Windowed};
use crate::remote::{self, Online, Remote, Sent};
use crate::setup::{Link, SetupView};
use crate::start_gain;

/// How long a connection lost before play is dialed again (*provisional*): the loading screen has no
/// way out of its own, so the seat then counts as lost (MCL-Q115 (b)'s case), its token kept.
const AWAY: Duration = Duration::from_secs(10);

/// What play shows of a seat's game that the server's frames do not tell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shown {
    /// What names the game in play's report: its host's map file, or its number on its server.
    pub title: PathBuf,
    /// The players' names by their colours.
    pub names: [Option<String>; 8],
    /// The chat lines the view opens with, each by the colour of its player, the oldest first.
    pub said: Vec<(u8, String)>,
    /// The map's name (the won screen's land), empty when not known.
    pub land: String,
    /// The difficulty (0 easy to 4 impossible), as far as it is known (0 else).
    pub difficulty: u8,
    /// Whether this seat's machine began a new game (the setup's host, a lobby's creator; not a
    /// load's): the original's host builds it, so that it alone is asked at its start
    /// (`crate::start_gain`).
    pub host: bool,
}

impl Shown {
    /// What is known of the game `game` at `address` alone.
    fn named(game: u32, address: &str) -> Self {
        Self {
            title: PathBuf::from(format!("game {game} on {address}")),
            ..Self::default()
        }
    }

    /// What `view`, the last state of the setup the game was begun from, tells.
    pub(crate) fn with_setup(mut self, view: &SetupView) -> Self {
        for slot in view.slots.iter().flatten() {
            let place = slot.colour.map(usize::from);
            if let Some(name) = place.and_then(|colour| self.names.get_mut(colour)) {
                *name = Some(slot.name.clone());
            }
        }
        self.difficulty = view.difficulty;
        // A saved game went on: nothing was given at its start (E24 M8, design-m8 §8.63).
        self.host = view.host == view.you && !view.load;
        self
    }
}

/// The game's rules on their way.
#[derive(Debug)]
enum Rules {
    Compiling(JoinHandle<Result<GameRuleset, String>>),
    Compiled(Box<GameRuleset>),
    /// They did not compile: why.
    Failed(String),
}

impl Rules {
    /// The rules of `manifest` compiled of `packs`, beside the caller.
    fn of(packs: &Path, manifest: &GameManifest) -> Self {
        let (packs, manifest) = (packs.to_owned(), manifest.clone());
        let compiling = thread::Builder::new()
            .name("the game's rules".to_owned())
            .spawn(move || remote::ruleset(&packs, &manifest));
        match compiling {
            Ok(thread) => Self::Compiling(thread),
            Err(e) => Self::Failed(format!("the rules' thread: {e}")),
        }
    }

    /// Whether they are still compiled, taking them over once they are done.
    fn pending(&mut self) -> bool {
        if matches!(self, Self::Compiling(thread) if !thread.is_finished()) {
            return true;
        }
        self.join();
        false
    }

    /// Waits for them.
    fn join(&mut self) {
        if !matches!(self, Self::Compiling(_)) {
            return;
        }
        let failed = Self::Failed("the rules' thread ended".to_owned());
        if let Self::Compiling(thread) = std::mem::replace(self, failed) {
            match thread.join() {
                Ok(Ok(rules)) => *self = Self::Compiled(Box::new(rules)),
                Ok(Err(why)) => *self = Self::Failed(why),
                Err(_) => {}
            }
        }
    }

    /// The rules, waited for.
    fn get(&mut self) -> Result<&GameRuleset, String> {
        self.join();
        match self {
            Self::Compiled(rules) => Ok(rules),
            Self::Failed(why) => Err(why.clone()),
            Self::Compiling(_) => Err("the rules' thread runs on".to_owned()),
        }
    }
}

/// What a seat still waits for before its view opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waits {
    /// The server's first view of the game (`GameSnapshot`), and the seat's turn once it is its.
    pub view: bool,
    /// The game's rules.
    pub rules: bool,
}

impl Waits {
    /// Whether nothing is waited for.
    #[must_use]
    pub const fn done(self) -> bool {
        !self.view && !self.rules
    }
}

/// A seat of a server's game taken, on its way into play.
#[derive(Debug)]
pub struct Taken {
    pub(super) online: Online,
    rules: Rules,
    shown: Shown,
    /// Where the seat's record is written at its end (`--record`).
    record: Option<PathBuf>,
    /// The seats kept, this one's token among them.
    seats: Seats,
    /// What happened before play, for its report.
    notes: Vec<String>,
    /// Since when the connection is lost, before play.
    down: Option<Sent>,
}

impl Taken {
    /// The seat `remote`, its game's rules compiled of `packs`, `shown` with it; its token kept in
    /// `seats` with the name it was taken under, `name`.
    fn new(remote: Remote, shown: Shown, (packs, seats, name): (&Path, Seats, &str)) -> Self {
        let rules = Rules::of(packs, remote.manifest());
        let online = remote.seated();
        let mut notes = Vec::new();
        leaving::keep(&online, &seats, name, &mut notes);
        Self {
            online,
            rules,
            shown,
            record: None,
            seats,
            notes,
            down: None,
        }
    }

    /// The seat of the game begun from `link`'s setup, once after
    /// [`crate::setup::Event::Seated`]; `said` the chat lines of the wait, each by its slot, those
    /// of a slot without a colour dropped (it is no player); `home`: the packs its rules are
    /// compiled of, the seats kept and the name it was taken under.
    #[must_use]
    pub fn begun(
        link: &mut Link,
        said: &[(u8, String)],
        home: (&Path, Seats, &str),
    ) -> Option<Self> {
        let remote = link.take_seat()?;
        let mut shown = Shown::named(remote.game(), "its server");
        if let Some(view) = link.view() {
            shown = shown.with_setup(view);
            let slot = |k: u8| view.slots.get(usize::from(k)).and_then(Option::as_ref);
            shown.said = (said.iter())
                .filter_map(|(k, line)| Some((slot(*k)?.colour?, line.clone())))
                .collect();
        }
        if let Some(map) = link.selected() {
            shown.land.clone_from(&map.name);
        }
        Some(Self::new(remote, shown, home))
    }

    /// What play shows of the game beside its frames.
    #[must_use]
    pub const fn shown(&self) -> &Shown {
        &self.shown
    }

    /// The seat's player's colour, once its first view told it.
    #[must_use]
    pub fn colour(&self) -> Option<u8> {
        let seat = self.online.seat(self.online.host().player())?;
        seat.view.as_ref().map(|_| seat.colour)
    }

    /// What came read, nothing waited for: what the seat still waits for.
    ///
    /// # Errors
    /// The seat is gone or its connection lost for longer than [`AWAY`], a frame does not fold, or
    /// the rules did not compile.
    pub fn waits(&mut self) -> Result<Waits, String> {
        let view = !play::view_ready(&mut self.online)?;
        if self.online.host().down() {
            let down = self.down.get_or_insert_with(Sent::now);
            if down.elapsed() > AWAY {
                return Err(format!("the connection is lost for {AWAY:?}"));
            }
        } else {
            self.down = None;
        }
        let rules = self.rules.pending();
        if let Rules::Failed(why) = &self.rules {
            return Err(why.clone());
        }
        Ok(Waits { view, rules })
    }

    /// The seat's connection.
    #[cfg(test)]
    pub(crate) fn online(&mut self) -> &mut Online {
        &mut self.online
    }

    /// Whether play begins with a question over the host's loading screen (the start's bonus's,
    /// `crate::start_gain`), once nothing is waited for: a host that asks it calls play before it
    /// fades that screen out (play fades it).
    #[must_use]
    pub fn asks(&self) -> bool {
        let Rules::Compiled(rules) = &self.rules else {
            return false;
        };
        start_gain::of_seat(&self.online, rules, self.shown.host).is_some()
    }

    /// The seat's end after play ended as `end`: with `check` its record compared with the server's
    /// first (a round trip; a seat gone has no server to compare with), then the server left and
    /// the token kept or forgotten ([`leaving::closing`]: nothing waited for where the program goes
    /// on, the end's screen next). The seat's whole record, written where
    /// `--record` says. What happened goes to `lines`.
    ///
    /// # Errors
    /// The record differs, or the server does not give its own; the file does not write.
    pub fn close(
        &mut self,
        end: &End,
        check: bool,
        lines: &mut Vec<String>,
    ) -> Result<String, String> {
        let player = self.online.host().player();
        let record = if check && self.online.gone().is_none() {
            checked(&mut self.online, lines)
        } else {
            self.online
                .record(player)
                .ok_or_else(|| "no record".to_owned())
        };
        // The runners' programs end with their seat, the shell goes on but after Quit.
        let ends = check || *end == End::Quit;
        leaving::closing(&self.online, (Some(end), ends), &self.seats, lines);
        let record = record?;
        if let Some(path) = &self.record {
            writes::write(path, &record).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(record)
    }
}

/// The seat `options` names dialed and taken, waited for (a caller with a window calls it on a
/// thread of its own); what happened goes to `lines`.
///
/// # Errors
/// As [`super::session`]'s up to the seat.
pub fn dialed(options: &Options, lines: &mut Vec<String>) -> Result<Taken, String> {
    let (mut remote, setup) = taken(options, lines)?;
    options.plan(&mut remote);
    let mut shown = Shown::named(remote.game(), &options.address);
    if let Some(map) = options.map() {
        shown.title = map.to_owned();
    }
    shown.host = matches!(options.game, Game::Upload { .. } | Game::Offer(_));
    if let Some(view) = &setup {
        shown = shown.with_setup(view);
    }
    let seats = Seats::at(options.seats.clone());
    let mut taken = Taken::new(remote, shown, (&options.packs, seats, &options.name));
    taken.record.clone_from(&options.record);
    Ok(taken)
}

/// The seat `taken` played in its host's `window` and on its `sound` (lent as
/// [`crate::play::play`] takes them), with the host's `dialogs`, as `windowed` says (its folders
/// and drawing; its scale the window's own): the view's report, whether its check held (true
/// without one) and how play ended. What the seat still waits for is waited for first.
///
/// # Errors
/// As [`Taken::waits`]'s; the window's.
pub fn play_seat(
    taken: &mut Taken,
    window: &mut Window,
    sound: &mut Option<HostSound>,
    windowed: &Windowed,
    dialogs: Option<&mut dyn Dialogs>,
) -> Result<(Vec<String>, bool, End), String> {
    let rules = taken.rules.get()?;
    let options = windowed.options(&taken.shown.title);
    let host = (window, sound, dialogs);
    let (view, held, end) =
        play::online_viewed(&mut taken.online, rules, &taken.shown, host, &options)?;
    let mut lines = std::mem::take(&mut taken.notes);
    lines.extend(view);
    Ok((lines, held, end))
}

/// The seat `taken` played in a window and on a sound of its own, as `windowed` says
/// (`h3-map-view connect --window`).
///
/// # Errors
/// As [`play_seat`]'s; the window does not open.
pub(super) fn in_window(
    taken: &mut Taken,
    windowed: &Windowed,
) -> Result<(Vec<String>, bool, End), String> {
    let title = format!("h3-map-view connect — {}", taken.shown.title.display());
    let (mut window, mut sound, folders) =
        play::open_window(title, &windowed.folders, windowed.scale, windowed.mute)?;
    let windowed = Windowed {
        folders,
        ..windowed.clone()
    };
    play_seat(taken, &mut window, &mut sound, &windowed, None)
}
