//! The questions of a player's first start (E22 M4 T8; the user, 2026-12-28), before the game's
//! window: is this a new install of the program or does it update an older one; where is Heroes III;
//! shall its files be copied into the program's folder.
//!
//! - **Asked** in an unpacked package ([`h3_battle_client::package`]) that is not set up yet, that
//!   is, without an `install.txt` in its folder. Later starts ask only when the game's files are gone
//!   or the folder cannot be written any more. A start that names an installation, a build in a
//!   checkout and a start with nobody there ([`crate::install::settle`]) ask nothing.
//! - **Update** ([`h3_battle_client::update`]): the program's files in the older install's folder are
//!   replaced, and that one is started. Never Heroes III itself, and never an equal or newer version
//!   without a question that says so.
//! - **New install**: the program stays where it is, and the player's files lie beside it
//!   ([`h3_battle_client::folder`]). In a folder it cannot or may not write (one in an installation
//!   of Heroes III) it says so: it goes into another folder, or stays, reads the game in place and
//!   keeps the player's files in the user's own folder.
//! - **The answers are kept only once all are given**: a player who quits is asked again. Nothing is
//!   removed before the button for it is pressed, a copy broken off too.
//! - **What the player had before** comes along, copied, when the install becomes the home of their
//!   files ([`crate::brought`]); the last dialog says so.
//! - **No folder is called one to delete** unless nothing but the package lies in it
//!   ([`Package::is_alone_in`]): it may have been unpacked among the player's things, or into Heroes III.
//!
//! How a person is asked is a [`Person`]: the system's dialogs, a console where there are none
//! ([`Player`]), a test's list of answers. *Provisional*: the words, all English as the program's
//! other messages before its window, and the order of the buttons.

use std::cmp::Ordering;
use std::io::{self, BufRead, IsTerminal as _, Write};
use std::path::{Path, PathBuf};

use h3_battle_client::copy;
use h3_battle_client::folder;
use h3_battle_client::install::{self, How, Missing};
use h3_battle_client::package::{self, Package};
use h3_battle_client::update::{self, Update};
use h3_battle_client::version::{NAME, TITLE, program};
use h3_sdl::dialogs;

/// Who is asked.
pub trait Person {
    /// `text` with `buttons`, the first the one Enter presses: the one pressed, none when the
    /// question was closed.
    fn choose(&mut self, text: &str, buttons: &[&str]) -> Option<usize>;
    /// A folder; none when the dialog was closed.
    fn folder(&mut self, title: &str) -> Option<PathBuf>;
    /// Told of the copy: `done` of `all` bytes. Whether to go on.
    fn going(&mut self, done: u64, all: u64) -> bool;
    /// The copy came to its end, or did not.
    fn stopped(&mut self);
    /// A line that wants no answer.
    fn tell(&mut self, line: &str);
}

/// What the start does after the questions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// The game, with the files of this folder.
    Read(PathBuf),
    /// This program, in another folder, in this one's place.
    Start(PathBuf),
    /// Nothing: the player wanted no more.
    Quit,
}

/// The program's install that is set up.
#[derive(Debug)]
pub struct Setup {
    /// The folder of the package.
    pub here: PathBuf,
    /// The user's own folder.
    pub own: PathBuf,
    /// Whether all of the player's files lie in `own`, as `$H3_PLAYER_DIR` says.
    pub apart: bool,
    /// The places an installation of the game usually has; none: the system's
    /// ([`install::usual`]).
    pub usual: Option<Vec<PathBuf>>,
}

/// The words on the buttons: at most 13 letters (`dialogs::message`).
const UPDATE: &str = "Update";
const NEW: &str = "New install";
const REPLACE: &str = "Replace";
const START: &str = "Start it";
const USE: &str = "Use it";
const CHOOSE: &str = "Choose folder";
const OTHER: &str = "Other folder";
const COPY: &str = "Copy";
const IN_PLACE: &str = "Read in place";
const STAY: &str = "Stay here";
const AGAIN: &str = "Try again";
const GO_ON: &str = "Go on";
const BACK: &str = "Back";
const QUIT: &str = "Quit";

/// Asks with `why`, what went wrong before, above `text`; the word pressed, [`QUIT`] for a question
/// that was closed.
fn asked<'a>(
    person: &mut dyn Person,
    why: Option<String>,
    text: &str,
    buttons: &[&'a str],
) -> &'a str {
    let text = why.map_or_else(|| text.to_owned(), |why| format!("{why}\n\n{text}"));
    (person.choose(&text, buttons))
        .and_then(|at| buttons.get(at).copied())
        .unwrap_or(QUIT)
}

impl Setup {
    /// Whether the questions were answered here: the install says so itself, or, where it cannot be
    /// written, the user's own folder.
    fn is_set_up(&self) -> bool {
        let own = || package::is_listed(&self.own, &self.here) && package::is_set_up(&self.own);
        if self.apart {
            own()
        } else {
            package::is_set_up(&self.here) || (package::writable(&self.here).is_err() && own())
        }
    }

    /// The folder of the player's files, once it is set up.
    fn home(&self) -> &Path {
        if self.apart || package::writable(&self.here).is_err() {
            &self.own
        } else {
            &self.here
        }
    }

    /// The files to read when there is nothing to ask.
    #[must_use]
    pub fn settled(&self) -> Option<(PathBuf, How)> {
        self.found()
            .ok()
            .filter(|(_, how)| *how != How::Usual && self.is_set_up())
    }

    /// The installation found with none named.
    fn found(&self) -> Result<(PathBuf, How), Missing> {
        install::search(PathBuf::new(), Some(self.copy()), self.kept(), || {
            self.usual.clone().unwrap_or_else(install::usual)
        })
    }

    /// The installation remembered.
    fn kept(&self) -> Option<PathBuf> {
        install::kept_in((!self.apart).then_some(self.here.as_path()), &self.own)
    }

    /// The place of the copy.
    #[must_use]
    pub fn copy(&self) -> PathBuf {
        self.here.join(copy::FOLDER)
    }

    /// Asks what is not settled.
    ///
    /// # Errors
    /// The program's own package does not read.
    pub fn ask(&self, person: &mut dyn Person) -> Result<Next, String> {
        let copies = if self.is_set_up() {
            package::writable(&self.here).is_ok()
        } else {
            match self.which(person)? {
                Which::Here { copies } => copies,
                Which::Moved(done) => return Ok(self.moved(person, done)),
                Which::Quit => return Ok(Next::Quit),
            }
        };
        let Some(game) = self.game(person) else {
            return Ok(Next::Quit);
        };
        let read = if copies && game != self.copy() {
            match self.offer(person, &game) {
                Some(read) => read,
                None => return Ok(Next::Quit),
            }
        } else {
            game
        };
        if let Some(brought) = self.keep(person, &read) {
            let text = format!("{NAME} is ready in\n{}\n\n{brought}", self.here.display());
            // No question: however it is closed, the game starts.
            asked(person, None, &text, &[START]);
        }
        Ok(Next::Read(read))
    }

    /// With everything settled: whether to go on though the player's files, which lie in this install,
    /// cannot be written there any more. Asked once: a yes is kept in the user's own folder, until the
    /// install can be written again; what the player saved meanwhile is brought into it then.
    #[must_use]
    pub fn goes_on(&self, person: &mut dyn Person) -> bool {
        if self.apart || !package::is_set_up(&self.here) {
            return true;
        }
        let Err(why) = package::writable(&self.here) else {
            self.written_again(person);
            return true;
        };
        if package::goes_on(&self.own, &self.here) {
            return true;
        }
        let text = folder::stands_in(&why, &self.own.display().to_string());
        if asked(person, None, &text, &[GO_ON, QUIT]) != GO_ON {
            return false;
        }
        if let Err(e) = package::go_on(&self.own, &self.here) {
            person.tell(&format!("not remembered: {e}"));
        }
        true
    }

    /// After a time in which this install could not be written: what the player's own folder got since is
    /// copied into it, told once, and the yes of [`Setup::goes_on`] is taken back.
    fn written_again(&self, person: &mut dyn Person) {
        if !package::goes_on(&self.own, &self.here) {
            return;
        }
        let brought = self.bring(person, &self.here);
        // Last, so that a start stopped here does it once more.
        if let Err(e) = package::written_again(&self.own, &self.here) {
            person.tell(&format!("not remembered: {e}"));
        }
        if let Some(brought) = brought {
            let text = format!(
                "This folder can be written again, so your settings, scores and saves are kept in it from \
                 now on:\n{}\n\n{brought}",
                self.here.display()
            );
            // No question: however it is closed, the game starts.
            asked(person, None, &text, &[START]);
        }
    }

    /// Keeps the answers: `read`, the files' folder, and that this install is set up; the line about the
    /// player's files of before that were copied into it.
    pub fn keep(&self, person: &mut dyn Person, read: &Path) -> Option<String> {
        let home = self.home();
        let becomes = home == self.here && !package::is_set_up(home);
        let brought = becomes.then(|| self.bring(person, home)).flatten();
        match install::remember(home, read) {
            Ok(file) => person.tell(&format!(
                "{}: remembered in {}",
                read.display(),
                file.display()
            )),
            Err(e) => person.tell(&format!("not remembered: {e}")),
        }
        self.list(person, &self.here);
        person.tell(&format!("your settings and saves: {}", home.display()));
        brought
    }

    /// Copies what the player had before into the install in `to`, before that is set up, so that a start
    /// stopped here does it once more.
    fn bring(&self, person: &mut dyn Person, to: &Path) -> Option<String> {
        let brought = crate::brought::bring(&self.own, to)?;
        person.tell(&brought);
        Some(brought)
    }

    /// Puts the install in `dir` on the user's list.
    fn list(&self, person: &mut dyn Person, dir: &Path) {
        if let Err(e) = package::list(&self.own, dir) {
            person.tell(&format!("not remembered: {e}"));
        }
    }

    /// The first question: a new install, or an older one's update.
    fn which(&self, person: &mut dyn Person) -> Result<Which, String> {
        let new = Package::at(&self.here)?;
        let last = package::last(&self.own, &self.here);
        let mut text = format!(
            "This is {NAME} {}, in the folder\n{}\n\n{NEW}: the program stays in this folder, and your \
             settings and saves with it.\n{UPDATE}: it takes the place of an older install of {NAME} \
             in that one's folder.\nThe game files, your settings and your saves there stay.",
            new.named(),
            self.here.display()
        );
        if let Some((dir, old)) = &last {
            let (dir, old) = (dir.display(), old.named());
            text.push_str(&format!(
                "\n\nYour last install is version {old}, in\n{dir}"
            ));
        }
        let buttons = if last.is_some() {
            [UPDATE, NEW, QUIT]
        } else {
            [NEW, UPDATE, QUIT]
        };
        loop {
            match asked(person, None, &text, &buttons) {
                NEW => return Ok(self.stay(person)),
                UPDATE => {
                    let last = last.as_ref().map(|(dir, _)| dir.clone());
                    if let Some(done) = self.update(person, last) {
                        return Ok(Which::Moved(done));
                    }
                }
                _ => return Ok(Which::Quit),
            }
        }
    }

    /// Updates the install in the folder `last`, or in one the player chooses; none to go back.
    fn update(&self, person: &mut dyn Person, last: Option<PathBuf>) -> Option<Moved> {
        const OLDER: &str = "The folder of the older install";
        let mut folder = match last {
            Some(last) => last,
            None => person.folder(OLDER)?,
        };
        loop {
            let update = match Update::of(&self.here, &folder) {
                Ok(update) => update,
                Err(why) => {
                    let text = format!("Choose the folder of an older install of {NAME}.");
                    match asked(person, Some(why), &text, &[OTHER, AGAIN, BACK]) {
                        OTHER => folder = person.folder(OLDER)?,
                        AGAIN => {}
                        _ => return None,
                    }
                    continue;
                }
            };
            let old = (update.old.as_ref()).map_or_else(String::new, Package::named);
            let new = update.new.named();
            let (what, word) = match update.there() {
                Ordering::Less => (format!("Update version {old} to {new}?"), UPDATE),
                Ordering::Equal => (
                    format!("The version there is {old} as well. Replace it all the same?"),
                    REPLACE,
                ),
                Ordering::Greater => (
                    format!(
                        "The version there is NEWER: {old}, and this one is {new}.\n\
                         It may not load what the newer one saved. Replace it all the same?"
                    ),
                    REPLACE,
                ),
            };
            let text = format!(
                "{what}\n{}\n\nOnly the program's own files are replaced. If it is running, close it \
                 first.",
                update.folder().display()
            );
            match asked(person, None, &text, &[word, OTHER, BACK]) {
                OTHER => {
                    // Closed: the question before it once more.
                    if let Some(other) = person.folder(OLDER) {
                        folder = other;
                    }
                }
                pressed if pressed == word => match self.put(person, &update) {
                    Ok(done) => return Some(done),
                    Err(why) => {
                        let text = "The update was not made.";
                        match asked(person, Some(why), text, &[AGAIN, BACK]) {
                            AGAIN => {}
                            _ => return None,
                        }
                    }
                },
                _ => return None,
            }
        }
    }

    /// Does the update `update`, or puts the program into its new folder: that install is then on the
    /// user's list, what its questions have left to ask is asked at its start, and the links that ran
    /// this program or the one before it run that one.
    ///
    /// # Errors
    /// [`Update::make`]'s.
    pub fn put(&self, person: &mut dyn Person, update: &Update) -> Result<Moved, String> {
        // Asked first: the update may put a new one in its place.
        let renamed = update.renamed();
        if let Some(left) = update.make()? {
            person.tell(&left);
        }
        let to = update.folder();
        person.tell(&format!("{}: version {}", to.display(), update.new.named()));
        let mut brought = None;
        if !self.apart && !package::is_set_up(to) {
            brought = self.bring(person, to);
            if let Err(e) = install::begin(to) {
                person.tell(&format!("not remembered: {e}"));
            }
        }
        self.list(person, to);
        let (renamed, strays) = renamed.unzip();
        if let Some(renamed) = &renamed {
            person.tell(renamed);
        }
        let before = [
            Some(self.here.join(&update.new.program)),
            update.program_before(),
        ];
        for from in (before.iter().flatten()).chain(strays.iter().flatten()) {
            for line in crate::link::follow(from, &update.program()) {
                person.tell(&line);
            }
        }
        Ok(Moved {
            to: to.to_path_buf(),
            renamed,
            brought,
        })
    }

    /// The program is in another folder now: is it started?
    fn moved(&self, person: &mut dyn Person, done: Moved) -> Next {
        let to = done.to;
        let mut text = format!(
            "{NAME} is ready in\n{}\n\nStart it there from now on.",
            to.display()
        );
        if Package::at(&self.here).is_ok_and(|package| package.is_alone_in(&self.here)) {
            text.push_str(&format!(
                " You can delete this folder:\n{}",
                self.here.display()
            ));
        }
        for more in [done.renamed, done.brought].into_iter().flatten() {
            text.push_str(&format!("\n\n{more}"));
        }
        match asked(person, None, &text, &[START, QUIT]) {
            START => Next::Start(to),
            _ => Next::Quit,
        }
    }

    /// A new install, here; where nothing can be written here, in another folder or without a copy.
    fn stay(&self, person: &mut dyn Person) -> Which {
        let Err(mut why) = package::writable(&self.here) else {
            return Which::Here { copies: true };
        };
        let text = format!(
            "So the program cannot keep your settings and saves here, nor a copy of the game's files.\n\n\
             {OTHER}: the program goes into a folder you choose, and all of it with it.\n{STAY}: it \
             stays, reads Heroes III where it is installed, and keeps your settings and saves in\n{}",
            self.own.display()
        );
        loop {
            match asked(person, Some(why.clone()), &text, &[OTHER, STAY, QUIT]) {
                OTHER => {
                    let Some(chosen) = person.folder("A folder for the program") else {
                        continue;
                    };
                    let place = update::place_in(&chosen, &self.here);
                    let done = Update::into_new(&self.here, &place)
                        .and_then(|update| self.put(person, &update));
                    match done {
                        Ok(done) => return Which::Moved(done),
                        Err(e) => why = e,
                    }
                }
                STAY => return Which::Here { copies: false },
                _ => return Which::Quit,
            }
        }
    }

    /// The second question: the installation of Heroes III; none to quit.
    fn game(&self, person: &mut dyn Person) -> Option<PathBuf> {
        const ONLY: &str = "The program only reads it and never changes it.";
        let found = self.found().ok().map(|(dir, _)| dir);
        let mut why = (self.kept())
            .and_then(|dir| install::check(&dir).err())
            .map(|gone| format!("The one used so far is gone:\n{gone}"));
        let (text, buttons) = match &found {
            Some(dir) => (
                format!("Heroes III was found in\n{}\n\n{ONLY}", dir.display()),
                &[USE, OTHER, QUIT][..],
            ),
            None => (
                format!(
                    "This program needs your own installation of\nHeroes of Might and Magic III \
                     Complete and found none.\n\nChoose its folder, the one that holds Heroes3.exe.\n\
                     {ONLY}"
                ),
                &[CHOOSE, QUIT][..],
            ),
        };
        loop {
            match (asked(person, why.take(), &text, buttons), &found) {
                (USE, Some(dir)) => return Some(dir.clone()),
                (OTHER | CHOOSE, _) => {
                    let Some(dir) = person.folder("The folder of Heroes III") else {
                        continue;
                    };
                    match install::chosen(&dir) {
                        Ok(dir) => return Some(dir),
                        Err(e) => why = Some(e),
                    }
                }
                _ => return None,
            }
        }
    }

    /// The third question: a copy of the files of `game`, or `game` read in place; the folder to
    /// read, none to quit.
    fn offer(&self, person: &mut dyn Person, game: &Path) -> Option<PathBuf> {
        let target = self.copy();
        let mut why = None;
        let plan = match copy::Plan::of(game) {
            Ok(plan) => plan,
            Err(e) => {
                let text = format!("So no copy can be made of\n{}", game.display());
                return match asked(person, Some(e), &text, &[IN_PLACE, QUIT]) {
                    IN_PLACE => Some(game.to_path_buf()),
                    _ => None,
                };
            }
        };
        let text = format!(
            "{COPY}: the program copies the files it needs ({}) into its own folder,\n{}\nIt then does \
             not need the installation any more, and nothing that happens to one of them touches the \
             other.\n\n{IN_PLACE}: \
             it reads them where they are, and never changes them:\n{}",
            copy::size(plan.bytes()),
            target.display(),
            game.display()
        );
        loop {
            match asked(person, why.take(), &text, &[COPY, IN_PLACE, QUIT]) {
                COPY => {
                    let done = copy::make(&plan, &target, &mut |done, all| person.going(done, all));
                    person.stopped();
                    match done {
                        Ok(true) => return Some(target),
                        Ok(false) => why = Some("Stopped: nothing of the copy is left.".to_owned()),
                        Err(e) => why = Some(format!("There is no copy:\n{e}")),
                    }
                }
                IN_PLACE => return Some(game.to_path_buf()),
                _ => return None,
            }
        }
    }
}

/// The first question's answer.
enum Which {
    /// This install; whether the copy can be made in its folder.
    Here {
        copies: bool,
    },
    Moved(Moved),
    Quit,
}

/// The program is in another folder now.
#[derive(Debug, PartialEq, Eq)]
pub struct Moved {
    pub to: PathBuf,
    /// That the older version's program had another name ([`Update::renamed`]).
    pub renamed: Option<String>,
    /// The line about the player's files of before that were copied there.
    pub brought: Option<String>,
}

/// Whether a person is there to be asked: at a console, with a driver that shows something. A
/// script's start, or one for a test, has neither, and must never wait for an answer.
#[must_use]
pub fn somebody() -> bool {
    io::stdin().is_terminal() && !dialogs::shows_nothing()
}

/// The person at this machine: asked in the system's dialogs, or at the console once those cannot be
/// shown.
#[derive(Debug)]
pub struct Player {
    dialogs: bool,
    bar: Option<dialogs::Bar>,
    /// The tenths of the copy told last.
    told: Option<u64>,
    /// Told that the questions have a window of their own.
    pointed: bool,
}

impl Player {
    /// Asked in dialogs, or, for a command typed at a console, there alone.
    #[must_use]
    pub fn new(dialogs: bool) -> Self {
        Self {
            dialogs,
            bar: None,
            told: None,
            pointed: false,
        }
    }

    /// `shown`'s answer; none, and the console's from now on, when there is no dialog.
    fn in_a_dialog<T>(&mut self, shown: impl FnOnce() -> Result<T, String>) -> Option<T> {
        if !self.dialogs {
            return None;
        }
        if !std::mem::replace(&mut self.pointed, true) {
            self.tell("its questions open in windows of their own (they may lie behind others)");
        }
        match shown() {
            Ok(answer) => Some(answer),
            Err(e) => {
                self.dialogs = false;
                self.tell(&format!("no window for it ({e}), so it is asked here"));
                None
            }
        }
    }
}

impl Person for Player {
    fn choose(&mut self, text: &str, buttons: &[&str]) -> Option<usize> {
        self.in_a_dialog(|| dialogs::message(TITLE, text, buttons))
            .unwrap_or_else(|| {
                let (input, output) = (&mut io::stdin().lock(), &mut io::stdout());
                choose_at(input, output, text, buttons).unwrap_or(None)
            })
    }

    fn folder(&mut self, title: &str) -> Option<PathBuf> {
        self.in_a_dialog(|| dialogs::folder(title))
            .unwrap_or_else(|| {
                let (input, output) = (&mut io::stdin().lock(), &mut io::stdout());
                folder_at(input, output, title).unwrap_or(None)
            })
    }

    fn going(&mut self, done: u64, all: u64) -> bool {
        let of = |parts: u64| done.saturating_mul(parts) / all.max(1);
        let words = format!("copying: {} %", of(100));
        if self.told != Some(of(10)) {
            self.tell(&words);
            self.told = Some(of(10));
        }
        if self.dialogs && self.bar.is_none() {
            // Without a window for it the console tells it all.
            self.bar = dialogs::Bar::open(TITLE).ok();
            self.dialogs = self.bar.is_some();
        }
        let whole = u32::try_from(of(dialogs::WHOLE.into())).unwrap_or(dialogs::WHOLE);
        let words = format!("{NAME}: {words} (close to stop)");
        (self.bar.as_mut()).is_none_or(|bar| bar.show(&words, whole))
    }

    fn stopped(&mut self) {
        self.bar = None;
        self.told = None;
    }

    fn tell(&mut self, line: &str) {
        // Nobody may be listening: no reason to stop.
        let _ = writeln!(io::stdout(), "{}: {line}", program());
    }
}

/// Asks at a console: the buttons numbered. None at the input's end.
fn choose_at(
    input: &mut impl BufRead,
    output: &mut impl Write,
    text: &str,
    buttons: &[&str],
) -> io::Result<Option<usize>> {
    writeln!(output, "\n{text}\n")?;
    for (at, word) in (1..).zip(buttons) {
        writeln!(output, "  {at}  {word}")?;
    }
    loop {
        write!(output, "Type a number, then Enter: ")?;
        output.flush()?;
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            writeln!(output)?;
            return Ok(None);
        }
        let typed = line.trim();
        let number = typed.parse().ok().and_then(|at: usize| at.checked_sub(1));
        let word = || (buttons.iter()).position(|word| word.eq_ignore_ascii_case(typed));
        let at = number.filter(|&at| at < buttons.len()).or_else(word);
        if at.is_some() {
            return Ok(at);
        }
    }
}

/// Asks for a folder at a console; none for an empty line or at the input's end.
fn folder_at(
    input: &mut impl BufRead,
    output: &mut impl Write,
    title: &str,
) -> io::Result<Option<PathBuf>> {
    write!(output, "{title} (type it or drag it here; empty: back): ")?;
    output.flush()?;
    let mut line = String::new();
    input.read_line(&mut line)?;
    Ok(install::path_typed(&line))
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::fs;
    use std::io::Cursor;

    use h3_formats::lod::build;

    use super::*;

    /// A person who answers from a list: each answer with a word of the question it is to.
    #[derive(Default)]
    struct Script {
        answers: VecDeque<(&'static str, Answer)>,
        told: Vec<String>,
        /// The question asked last.
        asked: String,
        /// The copy is stopped at the first piece, once.
        stops: bool,
    }

    enum Answer {
        Press(&'static str),
        Close,
        Folder(PathBuf),
        NoFolder,
    }
    use Answer::{Close, Folder, NoFolder, Press};

    impl Script {
        fn new(answers: impl IntoIterator<Item = (&'static str, Answer)>) -> Self {
            Self {
                answers: answers.into_iter().collect(),
                ..Self::default()
            }
        }

        fn next(&mut self, asked: &str) -> Answer {
            let (word, answer) = self
                .answers
                .pop_front()
                .unwrap_or_else(|| panic!("{asked}"));
            assert!(asked.contains(word), "`{word}` is not asked in: {asked}");
            answer
        }
    }

    impl Person for Script {
        fn choose(&mut self, text: &str, buttons: &[&str]) -> Option<usize> {
            text.clone_into(&mut self.asked);
            // As the old message boxes of Windows have room for.
            assert!(buttons.iter().all(|word| word.len() <= 13), "{buttons:?}");
            match self.next(text) {
                Press(word) => {
                    let at = buttons.iter().position(|button| *button == word);
                    assert!(at.is_some(), "no `{word}` among {buttons:?}: {text}");
                    at
                }
                Close => None,
                Folder(_) | NoFolder => panic!("a question, not a folder: {text}"),
            }
        }

        fn folder(&mut self, title: &str) -> Option<PathBuf> {
            match self.next(title) {
                Folder(dir) => Some(dir),
                NoFolder => None,
                Press(_) | Close => panic!("a folder, not a question: {title}"),
            }
        }

        fn going(&mut self, _: u64, _: u64) -> bool {
            !std::mem::take(&mut self.stops)
        }

        fn stopped(&mut self) {}

        fn tell(&mut self, line: &str) {
            self.told.push(line.to_owned());
        }
    }

    const PROGRAM: &str = "hommage.exe";

    /// A package of `version` in `dir`.
    fn package(dir: &Path, version: &str, program: &str) {
        fs::create_dir_all(dir.join("data/clients")).unwrap();
        fs::write(dir.join(program), version).unwrap();
        fs::write(dir.join("data/clients/a.toml"), version).unwrap();
        let list = format!(
            "The files of a package of an unofficial rules engine for Heroes III, form 1\n\
             version {version}\ntarget test\nprogram {program}\n\
             file {program}\nfile {}\nfile data/clients/a.toml\n",
            package::FILES
        );
        fs::write(dir.join(package::FILES), list).unwrap();
    }

    fn installation(game: &Path) {
        let data = game.join("Data");
        fs::create_dir_all(&data).unwrap();
        fs::write(game.join("Heroes3.exe"), "MZ").unwrap();
        for lod in [
            "H3sprite.lod",
            "H3ab_spr.lod",
            "H3bitmap.lod",
            "H3ab_bmp.lod",
        ] {
            fs::write(data.join(lod), build(1, &[])).unwrap();
        }
    }

    /// The setup of a package of 0.2.0 in `new` under a scratch folder with an installation in
    /// `game`, found or not.
    fn scratch(name: &str, found: bool) -> (PathBuf, PathBuf, Setup) {
        let root = std::env::temp_dir().join(format!("h3-first-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let game = root.join("HoMM 3");
        installation(&game);
        let setup = setup(
            &root,
            "new",
            if found {
                vec![game.clone()]
            } else {
                Vec::new()
            },
        );
        package(&setup.here, "0.2.0", PROGRAM);
        (root, game, setup)
    }

    fn setup(root: &Path, here: &str, usual: Vec<PathBuf>) -> Setup {
        Setup {
            here: root.join(here),
            own: root.join("own"),
            apart: false,
            usual: Some(usual),
        }
    }

    /// A later start of the same install: what it reads without a question.
    fn later(setup: &Setup) -> Option<PathBuf> {
        assert!(setup.goes_on(&mut Script::default()));
        setup.settled().map(|(dir, _)| dir)
    }

    #[test]
    fn a_new_install_with_a_copy_asks_three_questions_once() {
        let (root, game, setup) = scratch("copy", true);
        assert_eq!(setup.settled(), None);
        let mut person = Script::new([
            ("New install", Press(NEW)),
            ("was found in", Press(USE)),
            ("copies the files it needs (1 MB)", Press(COPY)),
        ]);
        let copy = setup.here.join("game");
        assert_eq!(setup.ask(&mut person), Ok(Next::Read(copy.clone())));
        assert!(person.answers.is_empty());
        assert_eq!(copy::made_from(&copy), Some(game.clone()));
        // The install remembers it, in its own folder; the user's has only the list.
        assert_eq!(install::remembered(&setup.here), Some(copy.clone()));
        assert_eq!(install::remembered(&setup.own), None);
        assert_eq!(
            package::installs(&setup.own),
            std::slice::from_ref(&setup.here)
        );
        assert_eq!(later(&setup), Some(copy));
        // Moved with its folder, without the installation: nothing to ask.
        fs::remove_dir_all(&game).unwrap();
        fs::rename(&setup.here, root.join("moved")).unwrap();
        let moved = self::setup(&root, "moved", Vec::new());
        assert_eq!(later(&moved), Some(moved.copy()));
        // The copy deleted: only where the game is is asked, and the copy offered again.
        fs::remove_dir_all(moved.copy()).unwrap();
        installation(&game);
        assert_eq!(moved.settled(), None);
        let mut person = Script::new([
            ("is gone", Press(CHOOSE)),
            ("folder of Heroes III", Folder(game.clone())),
            ("Read in place", Press(IN_PLACE)),
        ]);
        assert_eq!(moved.ask(&mut person), Ok(Next::Read(game.clone())));
        assert_eq!(later(&moved), Some(game));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_folder_that_is_no_installation_is_told_and_asked_again() {
        let (root, game, setup) = scratch("wrong", false);
        let mut person = Script::new([
            ("New install", Press(NEW)),
            ("found none", Press(CHOOSE)),
            // The dialog closed, a wrong folder, then the game's `Data`.
            ("Heroes III", NoFolder),
            ("found none", Press(CHOOSE)),
            ("Heroes III", Folder(root.clone())),
            ("no installation of Heroes III Complete", Press(CHOOSE)),
            ("Heroes III", Folder(game.join("Data"))),
            ("Read in place", Press(IN_PLACE)),
        ]);
        assert_eq!(setup.ask(&mut person), Ok(Next::Read(game.clone())));
        assert_eq!(later(&setup), Some(game));
        assert!(!setup.copy().exists());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn whoever_quits_is_asked_again_from_the_first_question() {
        let (root, _, setup) = scratch("quit", true);
        let quits: [Vec<(&str, Answer)>; 5] = [
            vec![("New install", Press(QUIT))],
            vec![("New install", Close)],
            vec![("New install", Press(NEW)), ("found in", Close)],
            vec![
                ("New install", Press(NEW)),
                ("found in", Press(USE)),
                ("Copy", Press(QUIT)),
            ],
            vec![
                ("New install", Press(UPDATE)),
                ("older install", NoFolder),
                ("New install", Close),
            ],
        ];
        for answers in quits {
            let mut person = Script::new(answers);
            assert_eq!(setup.ask(&mut person), Ok(Next::Quit));
            assert!(person.answers.is_empty() && person.told.is_empty());
            assert_eq!(setup.settled(), None);
            assert!(!setup.own.exists() && !setup.copy().exists());
            assert!(!package::is_set_up(&setup.here));
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_copy_stopped_or_refused_is_offered_again() {
        let (root, game, setup) = scratch("again", true);
        let start = [("New install", Press(NEW)), ("found in", Press(USE))];
        let mut person = Script::new(start.into_iter().chain([
            ("Copy", Press(COPY)),
            ("nothing of the copy is left", Press(COPY)),
        ]));
        person.stops = true;
        assert_eq!(setup.ask(&mut person), Ok(Next::Read(setup.copy())));
        // Something of somebody's in its place.
        let (_, _, other) = scratch("again", true);
        fs::create_dir(other.copy()).unwrap();
        fs::write(other.copy().join("mine"), "x").unwrap();
        let start = [("New install", Press(NEW)), ("found in", Press(USE))];
        let mut person = Script::new(start.into_iter().chain([
            ("Copy", Press(COPY)),
            ("did not put there", Press(IN_PLACE)),
        ]));
        assert_eq!(other.ask(&mut person), Ok(Next::Read(game)));
        assert!(other.copy().join("mine").is_file());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_older_install_is_proposed_updated_and_started() {
        let (root, game, new) = scratch("update", true);
        // The older one, its program of another name, set up with a copy, and the player's files.
        let old = setup(&root, "old", vec![game.clone()]);
        package(&old.here, "0.1.0", "h3-client.exe");
        let mut person = Script::new([
            ("New install", Press(NEW)),
            ("found in", Press(USE)),
            ("Copy", Press(COPY)),
        ]);
        old.ask(&mut person).unwrap();
        let mine = ["settings.toml", "keys.toml", "scores.toml", "saves/a.GM1"];
        fs::create_dir(old.here.join("saves")).unwrap();
        for file in mine {
            fs::write(old.here.join(file), file).unwrap();
        }
        let mut person = Script::new([
            ("Your last install is version 0.1.0", Press(UPDATE)),
            ("Update version 0.1.0 to 0.2.0?", Press(UPDATE)),
            ("is ready in", Press(START)),
        ]);
        assert_eq!(new.ask(&mut person), Ok(Next::Start(old.here.clone())));
        assert_eq!(Package::at(&old.here).unwrap().named(), "0.2.0");
        assert!(old.here.join(PROGRAM).is_file() && !old.here.join("h3-client.exe").exists());
        for file in mine {
            assert_eq!(fs::read_to_string(old.here.join(file)).unwrap(), file);
        }
        // The updated one has nothing to ask; the new folder is not set up by it.
        assert_eq!(later(&old), Some(old.copy()));
        assert!(!package::is_set_up(&new.here));
        assert_eq!(package::installs(&new.own), std::slice::from_ref(&old.here));

        // The second review's E: its program under another name is still the old version.
        package(&old.here, "0.1.0", "h3-client.exe");
        let _ = fs::remove_file(old.here.join(PROGRAM));
        fs::rename(old.here.join("h3-client.exe"), old.here.join("play.exe")).unwrap();
        let mut person = Script::new([
            ("Your last install is version 0.1.0", Press(UPDATE)),
            ("Update version 0.1.0 to 0.2.0?", Press(UPDATE)),
            (
                "still the old version: from now on start hommage.exe",
                Close,
            ),
        ]);
        assert_eq!(new.ask(&mut person), Ok(Next::Quit));
        assert!(old.here.join("play.exe").is_file() && old.here.join(PROGRAM).is_file());

        // The same version, then a newer one there: told and asked, and not done on a "Back".
        for (version, told) in [("0.2.0", "is 0.2.0 as well"), ("0.3.0", "NEWER: 0.3.0")] {
            package(&old.here, version, PROGRAM);
            let mut person = Script::new([
                ("last install", Press(UPDATE)),
                (told, Press(BACK)),
                ("last install", Press(QUIT)),
            ]);
            assert_eq!(new.ask(&mut person), Ok(Next::Quit));
            assert_eq!(Package::at(&old.here).unwrap().named(), version);
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_install_never_set_up_is_asked_the_rest_after_its_update() {
        let (root, game, new) = scratch("rest", true);
        let old = setup(&root, "old", vec![game.clone()]);
        package(&old.here, "0.1.0", PROGRAM);
        let theirs = root.join("theirs");
        let mut person = Script::new([
            ("New install", Press(UPDATE)),
            // Heroes III itself, a folder with nothing, then the right one, with a file in the way.
            ("older install", Folder(game.clone())),
            ("Heroes III itself", Press(OTHER)),
            ("older install", Folder(root.clone())),
            ("no install of this program", Press(OTHER)),
            ("older install", Folder(old.here.clone())),
            ("in the way", Press(AGAIN)),
            ("in the way", Press(OTHER)),
            ("older install", Folder(theirs.clone())),
            ("0.1.0 to 0.2.0", Press(UPDATE)),
            ("is not the program's", Press(AGAIN)),
            ("0.1.0 to 0.2.0", Press(OTHER)),
            ("older install", NoFolder),
            ("0.1.0 to 0.2.0", Press(BACK)),
            ("New install", Press(QUIT)),
        ]);
        fs::write(old.here.join(update::WORK), "x").unwrap();
        // One with a file of the player's that the new version has too.
        package(&theirs, "0.1.0", "h3-client.exe");
        fs::write(theirs.join(PROGRAM), "mine").unwrap();
        assert_eq!(new.ask(&mut person), Ok(Next::Quit));
        assert_eq!(fs::read(theirs.join(PROGRAM)).unwrap(), b"mine");
        assert!(person.answers.is_empty());
        assert_eq!(Package::at(&old.here).unwrap().named(), "0.1.0");
        fs::remove_file(old.here.join(update::WORK)).unwrap();
        let mut person = Script::new([
            ("New install", Press(UPDATE)),
            ("older install", Folder(old.here.clone())),
            ("0.1.0 to 0.2.0", Press(UPDATE)),
            ("is ready in", Close),
        ]);
        assert_eq!(new.ask(&mut person), Ok(Next::Quit));
        // Its first question is answered by the update, the others are not.
        assert_eq!(old.settled(), None);
        let mut person =
            Script::new([("found in", Press(USE)), ("Read in place", Press(IN_PLACE))]);
        assert_eq!(old.ask(&mut person), Ok(Next::Read(game)));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn unpacked_into_heroes_iii_nothing_is_written_there() {
        let (root, game, _) = scratch("inside", true);
        let inside = setup(&root, "HoMM 3/hommage", vec![game.clone()]);
        package(&inside.here, "0.2.0", PROGRAM);
        let listed = || {
            let mut names = vec![game.clone()];
            let mut at = 0;
            while let Some(dir) = names.get(at).cloned() {
                at += 1;
                let entries = fs::read_dir(dir).into_iter().flatten().flatten();
                names.extend(entries.map(|entry| entry.path()));
            }
            names.sort();
            names
        };
        let before = listed();
        // It stays, reads the game in place, and the player's files lie in the user's own folder.
        let mut person = Script::new([
            ("New install", Press(NEW)),
            ("in an installation of Heroes III", Press(STAY)),
            ("found in", Press(USE)),
        ]);
        assert_eq!(inside.ask(&mut person), Ok(Next::Read(game.clone())));
        assert_eq!(inside.home(), inside.own);
        assert_eq!(later(&inside), Some(game.clone()));
        assert_eq!(listed(), before);
        // Or it goes elsewhere: not into another place in there; into a folder with something in it
        // as a folder of its own.
        fs::remove_dir_all(&inside.own).unwrap();
        fs::create_dir(root.join("Games")).unwrap();
        fs::write(root.join("Games/x"), "x").unwrap();
        let mut person = Script::new([
            ("New install", Press(NEW)),
            ("in an installation of Heroes III", Press(OTHER)),
            ("folder for the program", NoFolder),
            ("in an installation of Heroes III", Press(OTHER)),
            ("folder for the program", Folder(game.join("Maps"))),
            ("in an installation of Heroes III", Press(OTHER)),
            ("folder for the program", Folder(root.join("Games"))),
            ("is ready in", Press(START)),
        ]);
        let there = setup(&root, "Games/hommage", vec![game.clone()]);
        assert_eq!(inside.ask(&mut person), Ok(Next::Start(there.here.clone())));
        assert_eq!(listed(), before);
        assert!(there.is_set_up() && there.settled().is_none());
        assert_eq!(there.home(), there.here);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_install_that_cannot_be_written_any_more_says_so() {
        // As it is when the folder of an install is moved into one of Heroes III: refused to
        // everybody, the tests' system administrator too.
        let (root, game, setup) = scratch("later", true);
        setup.keep(&mut Script::default(), &game);
        assert_eq!(later(&setup), Some(game.clone()));
        let moved = self::setup(&root, "HoMM 3/moved", Vec::new());
        fs::rename(&setup.here, &moved.here).unwrap();
        assert_eq!(moved.settled(), Some((game, How::Remembered)));
        for (answer, goes_on) in [(Press(QUIT), false), (Close, false), (Press(GO_ON), true)] {
            let mut person = Script::new([("until it can be written again", answer)]);
            assert_eq!(moved.goes_on(&mut person), goes_on);
        }
        // Kept, for this install alone.
        assert!(moved.goes_on(&mut Script::default()));
        let other = self::setup(&root, "HoMM 3/other", Vec::new());
        fs::create_dir(&other.here).unwrap();
        fs::write(other.here.join("install.txt"), "").unwrap();
        let mut person = Script::new([("until it can be written again", Press(QUIT))]);
        assert!(!other.goes_on(&mut person));
        assert_eq!(moved.home(), moved.own);

        // The second review's C: saves of that time stayed out of view once it could be written again.
        fs::create_dir_all(moved.own.join("games")).unwrap();
        let save = |text: &str| format!("{}\n{text}", crate::save::BEGINS);
        fs::write(moved.own.join("games/meanwhile.GM1"), save("mine")).unwrap();
        fs::write(moved.own.join("games/AUTOSAVE.GM1"), save("newer")).unwrap();
        fs::create_dir(moved.here.join("saves")).unwrap();
        fs::write(moved.here.join("saves/AUTOSAVE.GM1"), save("older")).unwrap();
        // The other one's yes stays.
        package::go_on(&moved.own, &other.here).unwrap();
        let back = self::setup(&root, "back", Vec::new());
        // As the same folder that can be written again.
        let kept = moved.own.join(package::CLOSED);
        let line = |setup: &Setup| setup.here.display().to_string();
        fs::rename(&moved.here, &back.here).unwrap();
        let lines = fs::read_to_string(&kept)
            .unwrap()
            .replace(&line(&moved), &line(&back));
        fs::write(&kept, lines).unwrap();
        let mut person = Script::new([("can be written again", Press(START))]);
        assert!(back.goes_on(&mut person));
        for word in ["a saved game", "are here: saves/AUTOSAVE.GM1"] {
            assert!(person.asked.contains(word), "{word}: {}", person.asked);
        }
        let there = |name: &str| fs::read_to_string(back.here.join("saves").join(name)).unwrap();
        assert_eq!(there("meanwhile.GM1"), save("mine"));
        assert_eq!(there("AUTOSAVE.GM1"), save("older"));
        // Once: one deleted since does not come back.
        fs::remove_file(back.here.join("saves/meanwhile.GM1")).unwrap();
        assert!(back.goes_on(&mut Script::default()));
        assert!(!back.here.join("saves/meanwhile.GM1").exists());
        assert!(!package::goes_on(&back.own, &back.here));
        assert!(package::goes_on(&other.own, &other.here));
        fs::remove_dir_all(&root).unwrap();
    }

    /// E22 M4 T8, the review's 1: the folder of Heroes III, or the one of all downloads, was called one
    /// to delete when the package's files lay straight in it.
    #[test]
    fn no_folder_with_anything_else_in_it_is_called_one_to_delete() {
        const DELETE: &str = "You can delete this folder";
        let (root, game, new) = scratch("straight", true);
        let straight = setup(&root, "HoMM 3", vec![game.clone()]);
        package(&straight.here, "0.2.0", PROGRAM);
        let downloads = setup(&root, "Downloads", vec![game.clone()]);
        package(&downloads.here, "0.2.0", PROGRAM);
        fs::write(downloads.here.join("a letter.txt"), "x").unwrap();
        for (from, called) in [(&straight, false), (&downloads, false), (&new, true)] {
            // As an update of an older one.
            let old = root.join("old");
            package(&old, "0.1.0", PROGRAM);
            let mut person = Script::new([
                ("New install", Press(UPDATE)),
                ("older install", Folder(old.clone())),
                ("0.1.0 to 0.2.0", Press(UPDATE)),
                ("is ready in", Close),
            ]);
            assert_eq!(from.ask(&mut person), Ok(Next::Quit));
            assert_eq!(person.asked.contains(DELETE), called, "{}", person.asked);
            fs::remove_dir_all(&old).unwrap();
            fs::remove_dir_all(&from.own).unwrap();
        }
        // As a new install elsewhere.
        let mut person = Script::new([
            ("New install", Press(NEW)),
            ("in an installation of Heroes III", Press(OTHER)),
            ("folder for the program", Folder(root.join("place"))),
            ("is ready in", Close),
        ]);
        assert_eq!(straight.ask(&mut person), Ok(Next::Quit));
        assert!(root.join("place").join(PROGRAM).is_file());
        assert!(!person.asked.contains("delete"), "{}", person.asked);
        fs::remove_dir_all(&root).unwrap();
    }

    /// The review's 5: what a build before the install had made in the user's own folder was gone from
    /// view.
    #[test]
    fn what_the_player_had_comes_along_once() {
        let (root, game, setup) = scratch("brought", true);
        let had = |own: &Path| {
            fs::create_dir_all(own.join("games")).unwrap();
            for (name, text) in [
                ("settings.toml", "mine"),
                ("accounts.txt", "secret"),
                ("games/a.GM1", crate::save::BEGINS),
            ] {
                fs::write(own.join(name), text).unwrap();
            }
        };
        had(&setup.own);
        let new = || {
            [
                ("New install", Press(NEW)),
                ("found in", Press(USE)),
                ("Read in place", Press(IN_PLACE)),
            ]
        };
        let brought = "settings.toml, a saved game.";
        let mut person = Script::new(new().into_iter().chain([(brought, Press(START))]));
        assert_eq!(setup.ask(&mut person), Ok(Next::Read(game.clone())));
        assert!(person.answers.is_empty());
        for (name, there) in [
            ("settings.toml", true),
            ("saves/a.GM1", true),
            ("accounts.txt", false),
        ] {
            assert_eq!(setup.here.join(name).is_file(), there, "{name}");
        }
        assert!(
            setup.own.join("settings.toml").is_file() && setup.own.join("games/a.GM1").is_file()
        );
        // Deleted, and the questions asked again since the game is gone: it stays deleted.
        fs::remove_file(setup.here.join("saves/a.GM1")).unwrap();
        fs::write(
            setup.here.join("install.txt"),
            root.join("gone").to_str().unwrap(),
        )
        .unwrap();
        let mut person =
            Script::new([("found in", Press(USE)), ("Read in place", Press(IN_PLACE))]);
        assert_eq!(setup.ask(&mut person), Ok(Next::Read(game)));
        assert!(!setup.here.join("saves/a.GM1").exists());

        // An install never set up, by its update: said in the last dialog, and not once more at its start.
        let (root, game, new) = scratch("brought", true);
        had(&new.own);
        let old = self::setup(&root, "old", vec![game.clone()]);
        package(&old.here, "0.1.0", PROGRAM);
        let mut person = Script::new([
            ("New install", Press(UPDATE)),
            ("older install", Folder(old.here.clone())),
            ("0.1.0 to 0.2.0", Press(UPDATE)),
            (brought, Close),
        ]);
        assert_eq!(new.ask(&mut person), Ok(Next::Quit));
        assert!(old.here.join("saves/a.GM1").is_file() && !new.here.join("saves").exists());
        let mut person =
            Script::new([("found in", Press(USE)), ("Read in place", Press(IN_PLACE))]);
        assert_eq!(old.ask(&mut person), Ok(Next::Read(game)));
        fs::remove_dir_all(&root).unwrap();
    }

    /// The review's 8: the question alone cleared a copy that lacked one file, with the player's maps.
    #[test]
    fn a_copy_is_cleared_by_no_question_and_never_with_the_player_s_maps() {
        let (root, game, setup) = scratch("maps", true);
        let start = || [("New install", Press(NEW)), ("found in", Press(USE))];
        let mut person = Script::new(start().into_iter().chain([("Copy", Press(COPY))]));
        setup.ask(&mut person).unwrap();
        let mine = setup.copy().join("Maps/mine.h3m");
        fs::create_dir_all(mine.parent().unwrap()).unwrap();
        fs::write(&mine, "mine").unwrap();
        fs::rename(setup.copy().join("Data/H3bitmap.lod"), root.join("lost")).unwrap();
        for answer in [Press(QUIT), Close, Press(IN_PLACE)] {
            let mut person = Script::new([
                ("is gone", Press(USE)),
                ("Read in place", Press(COPY)),
                ("Move what is yours in it elsewhere", answer),
            ]);
            setup.ask(&mut person).unwrap();
            assert!(mine.is_file() && setup.copy().join("Heroes3.exe").is_file());
            install::remember(&setup.here, &setup.copy()).unwrap();
        }
        // One broken off stays until the copy is wanted.
        let part = setup.here.join("game.part");
        fs::rename(setup.copy(), root.join("aside")).unwrap();
        fs::create_dir(&part).unwrap();
        fs::write(part.join(copy::ABOUT), "").unwrap();
        let ask = |answer| Script::new([("is gone", Press(USE)), ("Read in place", answer)]);
        assert_eq!(setup.ask(&mut ask(Press(QUIT))), Ok(Next::Quit));
        assert!(part.is_dir());
        assert_eq!(
            setup.ask(&mut ask(Press(COPY))),
            Ok(Next::Read(setup.copy()))
        );
        assert!(!part.exists() && game.is_dir());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_player_s_variable_moves_all_of_it() {
        let (root, game, mut setup) = scratch("apart", true);
        setup.apart = true;
        let mut person = Script::new([
            ("New install", Press(NEW)),
            ("found in", Press(USE)),
            ("Read in place", Press(IN_PLACE)),
        ]);
        assert_eq!(setup.ask(&mut person), Ok(Next::Read(game.clone())));
        assert!(!package::is_set_up(&setup.here));
        assert_eq!(install::remembered(&setup.own), Some(game.clone()));
        assert_eq!(later(&setup), Some(game));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_console_asks_by_numbers_and_ends_with_its_input() {
        let ask = |typed: &str| {
            let mut said = Vec::new();
            let at = choose_at(
                &mut Cursor::new(typed),
                &mut said,
                "Which?",
                &[USE, OTHER, QUIT],
            );
            (at.unwrap(), String::from_utf8(said).unwrap())
        };
        assert_eq!(ask("2\r\n").0, Some(1));
        assert_eq!(ask("0\nx\n4\n-1\n\n quit \n").0, Some(2));
        let (none, said) = ask("");
        assert_eq!(none, None);
        assert!(
            said.contains("Which?") && said.contains("  3  Quit"),
            "{said}"
        );
        let folder =
            |typed: &str| folder_at(&mut Cursor::new(typed), &mut Vec::new(), "F").unwrap();
        assert_eq!(folder("\"/a b\"\n"), Some(PathBuf::from("/a b")));
        assert_eq!((folder("\n"), folder("")), (None, None));
    }
}
