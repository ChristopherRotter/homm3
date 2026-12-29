//! A window's keys (E24 M2 T4a, *provisional*; the user, 2026-10-26: no key hard-coded in the
//! client): every key a viewer's window takes goes through one table of that viewer's commands
//! ([`Command`]: the commands, their names in a user's file and their default keys are the
//! viewer's own; the map's: `h3-map-view`'s `keys`, the battle's: `h3-view`'s). A user's file
//! overrides the defaults command by command ([`Keys::with_file`]), each viewer's in a table of its
//! own ([`VIEWERS`]). A key is named as the adapter names it (`h3-sdl`'s `Key::name`: `Up`,
//! `PageUp`, `F5`, …), `Ctrl+` holding either Control key with it, `Shift+` either Shift key (E27
//! M2 T7b: the hot seat's Shift and Tab; `Ctrl+Shift+` both); the adapter checks the names
//! ([`Keys::check`]). A chord matches exactly: a key with Ctrl or Shift held is not the key
//! alone ([`Keys::chord_command`]; a viewer that reads Shift decides what an unbound Shift chord
//! gives). Both
//! windows' own keys are the same ([`Window`]: the function keys and Esc, the user at E24 M3 T0;
//! pause, a frame on, restart and vsync with Ctrl since E17 M6 T4b2a, the user, 2026-11-04: the
//! original's battle takes F5 to F8 alone).
//! A viewer with dialogs over its screen takes some keys only while one is open
//! ([`Command::context`]: the battle's spell book, message box and aim), so a key may give one
//! command in each; contexts one key down asks in turn are checked as one
//! ([`Command::asked_together`], E27 M2's review: the shell's edit before its dialog). Common to both viewers and generic over their commands since E24 M3 T1a, the
//! battle's window through it since T1b; a screen to rebind them comes with the options dialog.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// The viewers' tables in a user's file, by name: `[map]` the adventure map's, `[battle]` the
/// battle's (E24 M3 T1b), `[shell]` the game shell's (E27 M2 T6a: its menus' hotkeys).
pub const VIEWERS: [&str; 3] = ["map", "battle", "shell"];

/// The adapter's names of the Control keys, held with a key (`Ctrl+`) and never bound alone.
pub const CONTROL: [&str; 2] = ["LeftCtrl", "RightCtrl"];

/// The adapter's names of the Shift keys, held with a key (`Shift+`, E27 M2 T7b) and never bound
/// alone.
pub const SHIFT: [&str; 2] = ["LeftShift", "RightShift"];

/// A viewer's commands: what its keys do.
pub trait Command: Copy + Ord {
    /// Where the viewer takes its keys: what is open over its screen (the battle's: nothing, the
    /// spell book, a message box, an aim); `()` for a viewer with one.
    type Context: Copy + Eq;

    /// Its table's name in a user's file (one of [`VIEWERS`]).
    const TABLE: &'static str;

    /// Every command, in the table's order (its `Ord`'s).
    fn all() -> Vec<Self>;

    /// Its name in a user's file (`pause`, `scroll-north`, …).
    fn name(self) -> String;

    /// The default keys: each command bound by default with its chords, in the table's order.
    fn defaults() -> Vec<(Self, Vec<Chord>)>;

    /// The context it is taken in; none for every one (the window's own keys that work whatever
    /// is open). Two commands that can be taken in one context never share a chord, nor two in
    /// contexts asked together ([`Command::asked_together`]).
    fn context(self) -> Option<Self::Context>;

    /// Whether one key down can ask both contexts, the first and then the other (E27 M2's review:
    /// the shell asks an edit's own keys before its dialog's, so a chord bound in both would give
    /// the edit's alone): a chord bound in both is refused as in one. By default a context is
    /// asked alone (*provisional*).
    #[must_use]
    fn asked_together(a: Self::Context, b: Self::Context) -> bool {
        a == b
    }

    /// Whether a context's own commands come before those that work everywhere (E24 M8 T5b2c4b:
    /// the map's chat edit, whose F1 to F8 whisper while a line is typed as the original's, the
    /// window's own F2 and F3 waiting meanwhile): a chord bound in it and to a command of every
    /// context gives the context's (the context's commands first in the table's order). By
    /// default none does (*provisional*).
    #[must_use]
    fn shadows(_context: Self::Context) -> bool {
        false
    }

    /// The command a name gives.
    #[must_use]
    fn from_name(name: &str) -> Option<Self> {
        Self::all().into_iter().find(|c| c.name() == name)
    }
}

/// A window's own commands, the same in both viewers (the user, E24 M3 T0): the music, the
/// effects, pause, a frame on, restart, vsync, the cursor's kind, fullscreen, quit, on the
/// function keys and Esc, keys the original's screens leave to nothing else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Window {
    /// The music heard or not.
    Music,
    /// The effects (the map's steps and ambient loops, the battle's creatures) heard or not.
    Effects,
    /// The clock held, or run on.
    Pause,
    /// While paused, the next frame.
    Frame,
    /// The start again.
    Restart,
    /// Vsync on or off.
    Vsync,
    /// The hardware cursor or the drawn one.
    Cursor,
    /// Fullscreen on or off.
    Fullscreen,
    /// The window closed.
    Quit,
}

impl Window {
    /// Every one, in the table's order.
    pub const ALL: [Self; 9] = [
        Self::Music,
        Self::Effects,
        Self::Pause,
        Self::Frame,
        Self::Restart,
        Self::Vsync,
        Self::Cursor,
        Self::Fullscreen,
        Self::Quit,
    ];

    /// Its name in a user's file.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Music => "music",
            Self::Effects => "effects",
            Self::Pause => "pause",
            Self::Frame => "frame",
            Self::Restart => "restart",
            Self::Vsync => "vsync",
            Self::Cursor => "cursor",
            Self::Fullscreen => "fullscreen",
            Self::Quit => "quit",
        }
    }

    /// Its default key, held with Ctrl where [`Self::ctrl`] says: F2 the music, F3 the effects,
    /// Ctrl+F5 pause, Ctrl+F6 a frame on, Ctrl+F7 restart, Ctrl+F8 vsync, F9 the cursor's kind,
    /// F11 fullscreen, Esc quit.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Music => "F2",
            Self::Effects => "F3",
            Self::Pause => "F5",
            Self::Frame => "F6",
            Self::Restart => "F7",
            Self::Vsync => "F8",
            Self::Cursor => "F9",
            Self::Fullscreen => "F11",
            Self::Quit => "Escape",
        }
    }

    /// Whether its default key is held with Ctrl (the user, 2026-11-04, E17 M6 T4b2a): pause, a
    /// frame on, restart and vsync, because the original's battle takes F5 to F8 alone (Creature
    /// Info's level, the grid and the shadows); both viewers' the same.
    #[must_use]
    pub const fn ctrl(self) -> bool {
        matches!(
            self,
            Self::Pause | Self::Frame | Self::Restart | Self::Vsync
        )
    }

    /// Its default chord: its key, with Ctrl where [`Self::ctrl`] says.
    #[must_use]
    pub fn chord(self) -> Chord {
        Chord::new(self.ctrl(), self.key())
    }

    /// Whether it works whatever is open over the viewer's screen: all but quit, a frame on and
    /// restart, which the screen takes only with nothing over it (the battle's Esc is a dialog's
    /// Cancel there).
    #[must_use]
    pub const fn everywhere(self) -> bool {
        !matches!(self, Self::Quit | Self::Frame | Self::Restart)
    }
}

/// A key and whether Ctrl and Shift are held with it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Chord {
    /// Either Control key held.
    pub ctrl: bool,
    /// Either Shift key held (E27 M2 T7b).
    pub shift: bool,
    /// The key's name (the adapter's).
    pub key: String,
}

impl Chord {
    /// The key `key`, with Ctrl held or not, without Shift.
    #[must_use]
    pub fn new(ctrl: bool, key: &str) -> Self {
        Self {
            ctrl,
            shift: false,
            key: key.to_string(),
        }
    }

    /// The same chord with Shift held or not (E27 M2 T7b).
    #[must_use]
    pub const fn with_shift(mut self, shift: bool) -> Self {
        self.shift = shift;
        self
    }

    /// `[Ctrl+][Shift+]<key>`.
    ///
    /// # Errors
    /// An empty key, or one with a `+` or white space in it.
    pub fn parse(text: &str) -> Result<Self, String> {
        let (ctrl, rest) = text
            .strip_prefix("Ctrl+")
            .map_or((false, text), |key| (true, key));
        let (shift, key) = rest
            .strip_prefix("Shift+")
            .map_or((false, rest), |key| (true, key));
        if key.is_empty() || key.contains(|c: char| c == '+' || c.is_whitespace()) {
            return Err(format!("`{text}` is not a key, or Ctrl+ and a key"));
        }
        Ok(Self::new(ctrl, key).with_shift(shift))
    }
}

impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ctrl = if self.ctrl { "Ctrl+" } else { "" };
        let shift = if self.shift { "Shift+" } else { "" };
        write!(f, "{ctrl}{shift}{}", self.key)
    }
}

/// The table: each command's chords; a chord bound to two commands only where no key down can find
/// both (no context takes both, no two contexts asked together do).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keys<C> {
    /// Each command's chords, in the table's order (a command without one left out).
    bound: BTreeMap<C, Vec<Chord>>,
    /// The commands each chord gives, in the table's order.
    by_chord: BTreeMap<Chord, Vec<C>>,
    /// The default keys that gave way to the user's file ([`Keys::with_file`]), each in words.
    yielded: Vec<String>,
}

impl<C: Command> Keys<C> {
    /// The defaults ([`Command::defaults`]).
    #[must_use]
    pub fn original() -> Self {
        let bound: BTreeMap<C, Vec<Chord>> = C::defaults().into_iter().collect();
        let mut by_chord: BTreeMap<Chord, Vec<C>> = BTreeMap::new();
        for (&command, chords) in &bound {
            for chord in chords {
                by_chord.entry(chord.clone()).or_default().push(command);
            }
        }
        Self {
            bound,
            by_chord,
            yielded: Vec::new(),
        }
    }

    /// The defaults with a user's file over them: a TOML file of the viewers' tables
    /// ([`VIEWERS`]), this viewer's ([`Command::TABLE`]) of commands by their names, each with the
    /// list of its chords (`[map]`, then `pause = ["F5", "P"]`); a command the table leaves
    /// out keeps its default keys but those the file gives another command where one key down
    /// would find both (told by [`Keys::yielded`]: a file written before the client bound the key
    /// goes on working, E24 L8), an empty list unbinds it; a file without the viewer's table is
    /// the defaults.
    ///
    /// # Errors
    /// The parser's message, a name that is no viewer's table or no command, a value that is no
    /// table or no list of chords, a chord that does not read or that the file binds to two commands
    /// one context takes (or two contexts asked together, [`Command::asked_together`]).
    pub fn with_file(text: &str) -> Result<Self, String> {
        let file: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        for (name, value) in &file {
            if !VIEWERS.contains(&name.as_str()) {
                return Err(format!(
                    "`{name}` is no viewer's table; the tables: {}",
                    VIEWERS.join(", ")
                ));
            }
            if !value.is_table() {
                return Err(format!("`{name}` is not a table of commands"));
            }
        }
        let empty = toml::Table::new();
        let table = file
            .get(C::TABLE)
            .and_then(toml::Value::as_table)
            .unwrap_or(&empty);
        Self::with_table(table).map_err(|e| format!("[{}] {e}", C::TABLE))
    }

    /// The defaults with a viewer's table over them.
    fn with_table(table: &toml::Table) -> Result<Self, String> {
        let mut bound = Self::original().bound;
        let mut own: BTreeMap<C, Vec<Chord>> = BTreeMap::new();
        for (name, value) in table {
            let command = C::from_name(name).ok_or_else(|| {
                let names: Vec<String> = C::all().into_iter().map(C::name).collect();
                format!("`{name}` is no command; the commands: {}", names.join(", "))
            })?;
            let texts: Option<Vec<&str>> = value
                .as_array()
                .and_then(|a| a.iter().map(toml::Value::as_str).collect());
            let texts = texts.ok_or_else(|| format!("`{name}` is not a list of keys"))?;
            let chords = texts
                .into_iter()
                .map(Chord::parse)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| format!("`{name}`: {e}"))?;
            own.insert(command, chords);
        }
        // A default key gives way to the file's.
        let mut yielded = Vec::new();
        for (&command, chords) in &mut bound {
            chords.retain(|chord| {
                let mut taking = own.iter().filter(|(_, chords)| chords.contains(chord));
                let taker = taking.find(|&(&taker, _)| together(taker, command));
                let taker = taker.filter(|_| !own.contains_key(&command));
                yielded.extend(taker.map(|(taker, _)| {
                    let (taker, command) = (taker.name(), command.name());
                    format!("{chord} is `{taker}`'s, no longer `{command}`'s")
                }));
                taker.is_none()
            });
        }
        bound.extend(own);
        bound.retain(|_, chords| !chords.is_empty());
        let mut by_chord: BTreeMap<Chord, Vec<C>> = BTreeMap::new();
        for (&command, chords) in &bound {
            for chord in chords {
                let commands = by_chord.entry(chord.clone()).or_default();
                if commands.contains(&command) {
                    continue;
                }
                if let Some(&other) = commands.iter().find(|&&o| together(o, command)) {
                    return Err(format!(
                        "{chord} is bound to both `{}` and `{}`",
                        other.name(),
                        command.name()
                    ));
                }
                commands.push(command);
            }
        }
        Ok(Self {
            bound,
            by_chord,
            yielded,
        })
    }

    /// The default keys that gave way to those of the user's file, each in words for the report.
    #[must_use]
    pub fn yielded(&self) -> &[String] {
        &self.yielded
    }

    /// `from`, where the table came from, with the default keys that gave way to it.
    #[must_use]
    pub fn told(&self, from: &str) -> String {
        core::iter::once(from)
            .chain(self.yielded.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// The table without the command `command`: its chords give nothing, or the next command bound
    /// to them (E24's last task: play's battles have no quit key, as the original's).
    #[must_use]
    pub fn without(mut self, command: C) -> Self {
        self.bound.remove(&command);
        for commands in self.by_chord.values_mut() {
            commands.retain(|&c| c != command);
        }
        self
    }

    /// The command a key gives in `context`, with Ctrl held or not (and Shift not).
    #[must_use]
    pub fn command(&self, context: C::Context, ctrl: bool, key: &str) -> Option<C> {
        self.chord_command(context, &Chord::new(ctrl, key))
    }

    /// The command `chord` gives in `context`, exactly (E27 M2 T7b: Shift chords).
    #[must_use]
    pub fn chord_command(&self, context: C::Context, chord: &Chord) -> Option<C> {
        self.by_chord
            .get(chord)?
            .iter()
            .copied()
            .find(|c| c.context().is_none_or(|x| x == context))
    }

    /// Every chord bound with its command, in the table's order.
    #[must_use]
    pub fn chords(&self) -> Vec<(C, &Chord)> {
        self.bound
            .iter()
            .flat_map(|(&c, chords)| chords.iter().map(move |k| (c, k)))
            .collect()
    }

    /// Every key the table binds is one the adapter knows (`known`, its names) and not Control
    /// or Shift alone ([`CONTROL`], [`SHIFT`]: Ctrl+ and Shift+ hold them).
    ///
    /// # Errors
    /// The first chord that is not, with its command; for an unknown key the keys there are.
    pub fn check(&self, known: &[&str]) -> Result<(), String> {
        for (command, chord) in self.chords() {
            let key = chord.key.as_str();
            if CONTROL.contains(&key) {
                return Err(format!(
                    "`{}`: {chord}: Control is held with a key (`Ctrl+`), not bound alone",
                    command.name()
                ));
            }
            if SHIFT.contains(&key) {
                return Err(format!(
                    "`{}`: {chord}: Shift is held with a key (`Shift+`), not bound alone",
                    command.name()
                ));
            }
            if !known.contains(&key) {
                let names: Vec<&str> = known
                    .iter()
                    .copied()
                    .filter(|k| !CONTROL.contains(k) && !SHIFT.contains(k))
                    .collect();
                return Err(format!(
                    "`{}`: {chord}: no such key; the keys: {}",
                    command.name(),
                    names.join(", ")
                ));
            }
        }
        Ok(())
    }
}

/// Whether one key down can find both commands: neither has a context of its own, or their
/// contexts are asked together ([`Command::asked_together`]: the same one by default); one of a
/// context that shadows the everywhere commands ([`Command::shadows`]) never with one of those.
fn together<C: Command>(a: C, b: C) -> bool {
    match (a.context(), b.context()) {
        (Some(x), Some(y)) => C::asked_together(x, y),
        (x, y) => !x.or(y).is_some_and(C::shadows),
    }
}

#[cfg(test)]
mod tests;
