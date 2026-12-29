//! Save's scenario screen in play (E27 M5 T4a, T4b; decisions 79, 101;
//! `docs/epics/E27-design.md` §3.1 to §3.6, §4.4, §45, §46): the scenario screen's save mode
//! (`h3_view::shell::scenario::Scenario`'s `saving`) hosted by play over its map after the system
//! options' Save, and the game it writes.
//!
//! - **Its making** ([`Saves`]): the shell's new game's screen (its layout, looks and texts; its
//!   maps, whose entry of the game's map is the panel's header with no save selected), the saves'
//!   folder listed at each opening (the window's files' times; the replay's as its recipe's
//!   `games-time` gave them, [`Times`]: those of its load mode at play's start, then each
//!   `games-time` in play), the zone's offset and the background's draw (the window's at random,
//!   the replay's the recipe's next `backgrounds`), the kept save (`scenario_last_save`: the
//!   shell's load mode's at play's start, each screen's left to the next, the shell's again
//!   after play). Play's game recorded at the opening (`crate::save::recorded`: the engine's
//!   replay of its commands and its state after them). The game's difficulty and its file's
//!   extension, `.GM` and the count of its humans at the begin (CLT-Q169 (b)), in the original's
//!   profile those still playing (`game_save_dialog` 0x41819E).
//! - **The inputs** as the shell's window gives a screen its own (`shell::on_front`): the mouse's
//!   moves, presses and right presses, a key down with its command (the shell's key table) and, in
//!   the original's profile, its scan code as the original reads it (`h3_view::shell::keys::scan`:
//!   the replay's), a key's release, a typed character (the client's profile: the window's text
//!   input on while the name's edit types).
//! - **Drawn** as the shell draws the screen (`shell::paint` of
//!   `h3_view::shell::look::scenario_look`), whole over the map's frame; play draws the arrow over
//!   it (the default cursor's under a box, none under a help popup), the press samples play's.
//! - **A server's game's** (E24 M8, design-m8 §8.63; [`Of::Server`]): the same screen, whose name
//!   confirmed closes it for the server to save the game under ([`Closed::Saving`]); the server's
//!   answer writes the file ([`Saves::keep`]) and shows the box, as the seat's automatic save, told
//!   unasked, writes `AUTOSAVE.GM<n>`.
//! - **Its ends:** Back closes it back to the map. Save's name confirmed (its overwrite question's
//!   OK among them) writes the game (`crate::save::Recorded::save`, the begin's bonuses and
//!   handicaps with it: `<name>.GM<n>` in the saves' folder, made where it is missing, the file
//!   before it replaced whole) and closes it with GENRLTXT 351's text, the name in it
//!   (`Closed::Saved`; E27 M5 T7, decision 116, B2): play draws the map whole, then shows it in
//!   its own box (`game_save_dialog` 0x41835A: style 1, the viewing player's colours, the map
//!   still under it; the status bar emptied by the redraw), its OK back to play. A drive with no room
//!   gives GENRLTXT 709 over the screen, which stays (`Scenario::refuse_save`; *provisional*, M5's
//!   review list: the original asks the free space first). Any other failure is told on standard
//!   error and play goes on, as the original's failed save shows nothing (*provisional*); so is
//!   a name that would leave the saves' folder (a separator, a drive: `crate::saves::plain`).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::Path;
use std::rc::Rc;

use h3_game::GameRuleset;

use h3_map_client::play::{Closed, Dialog, Game, Input};
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_sdl::{Event, Key};
use h3_ui::keys::Keys;
use h3_view::batch::Batch;
use h3_view::shell::Ended;
use h3_view::shell::keys::{self as shell_keys, Command};
use h3_view::shell::look::{self, ShellLayout};
use h3_view::shell::menu::Did;
use h3_view::shell::scenario::{Bonus, Entry, Playing, Scenario};

use crate::save::{Recorded, kept};
use h3_battle_client::writes;
use h3_map_client::play::Written;
use h3_map_client::saved::{AUTOSAVE, Kept};
use h3_map_client::setup::entry;

/// The placeholder of the saved box's name (`shell.scenario.saved`, GENRLTXT 351's `%s`).
pub(crate) const NAME: &str = "{{name}}";

/// Where Save's screen lists its saves and writes the game: the saves' folder and that of servers'
/// games' files (the same one but in an install: `crate::saves::Folders`), the installation
/// its saves' maps are read from (and the game's map named in), the rules, what a save the client
/// cannot read shows.
pub(crate) struct Folder<'d> {
    pub games: &'d Path,
    pub servers: &'d Path,
    pub install: &'d Path,
    pub rules: &'d GameRuleset,
    pub broken: &'d crate::saves::Broken,
}

/// The saves' times as the replay's recipe gave them (E27 M4 T4b1's `games-time`, taken in play
/// too since E27 M5 T4b: `crate::replay_play`), over the files' own: the times the replay's load
/// mode had at play's start, then each `games-time` in play.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Times {
    /// Every save's time (`games-time:<s>`), where no later step named its file.
    every: Option<i64>,
    /// A save's time by its file (`games-time:<s>:<file>`, or as the load mode listed it).
    files: Vec<(String, i64)>,
}

impl Times {
    /// The times of the saves `listed` (the replay's load mode's at play's start).
    pub(crate) fn of(listed: &[Entry]) -> Self {
        Self {
            every: None,
            files: (listed.iter())
                .filter_map(|e| Some((e.file.clone(), e.saved?.time)))
                .collect(),
        }
    }

    /// `games-time:<time>[:<file>]`: the save `file`'s time, or every save's (*provisional*: a
    /// save written later shows it too, where the harness's touched only the files there; no
    /// recipe shows one).
    pub(crate) fn set(&mut self, file: Option<&str>, time: i64) {
        match file {
            Some(file) => {
                self.files.retain(|(f, _)| !f.eq_ignore_ascii_case(file));
                self.files.push((String::from(file), time));
            }
            None => {
                self.every = Some(time);
                self.files.clear();
            }
        }
    }

    /// The saves `entries` with their times so given (shown at the time itself, as the load
    /// mode's `Scenario::set_time`).
    pub(crate) fn apply(&self, entries: &mut [Entry]) {
        for entry in entries {
            let named = (self.files.iter())
                .find(|(f, _)| f.eq_ignore_ascii_case(&entry.file))
                .map(|&(_, t)| t);
            if let (Some(time), Some(saved)) = (named.or(self.every), entry.saved.as_mut()) {
                saved.time = time;
                saved.offset = None;
            }
        }
    }
}

/// What Save's screen in play is made from (the module's docs).
pub(crate) struct Saves<'d> {
    /// The shell's layout (the screen's look, Save's DEF).
    pub layout: &'d ShellLayout,
    /// The shell's new game's screen: its layout, looks and texts, its maps.
    pub screen: &'d Scenario,
    /// The saves' folder, read again at each opening and written by Save.
    pub folder: Folder<'d>,
    /// The replay's times over the files' own (none: the files' own, the window's).
    pub times: Option<Rc<RefCell<Times>>>,
    /// The background's draws, one an opening (the replay's: the recipe's, 0 once they run out);
    /// none: a draw at random (the window's).
    pub backgrounds: Option<VecDeque<u8>>,
    /// The zone's present offset from UTC (seconds east): the saves' dates.
    pub offset: i32,
    /// Each colour's starting bonus and handicap, red first (the begin's: play has none).
    pub table: ([Bonus; 8], [u8; 8]),
    /// The kept save's file (`scenario_last_save` 0x68333C, the load mode's too): the shell's at
    /// play's start, then what each of Save's screens left; the shell's again after play.
    pub kept: String,
    /// A server's game's (E24 M8): the seat's automatic save as told last, and the file whose name
    /// Save's screen confirmed for the one asked.
    pub automatic: Option<Kept>,
    pub confirmed: Option<String>,
}

/// What Save's screen saves.
pub(crate) enum Of {
    /// A game of this machine.
    Own(Box<Own>),
    /// A server's game: its server saves it (E24 M8).
    Server,
}

/// A game of this machine at Save's screen's opening.
pub(crate) struct Own {
    /// Play's game saved.
    pub game: Game,
    /// The game recorded at the opening, or why it could not be.
    pub recorded: Result<Recorded, String>,
}

impl Saves<'_> {
    /// The screen opened over `game`'s map: the saves listed now, the game's header, difficulty
    /// and extension (`.GM` and its humans at the begin, CLT-Q169 (b); the original's profile
    /// those still playing, `recorded`'s), the kept save.
    pub(crate) fn open(&mut self, game: &Game, recorded: Option<&Recorded>) -> Scenario {
        let playing = self.playing(game, recorded);
        self.over(playing)
    }

    /// The screen opened over a server's game of `humans` (E24 M8, design-m8 §8.63): the saves listed
    /// now, the map's header, the difficulty and the humans at its begin as the seat's last automatic
    /// save tells them, before it none and `humans`.
    pub(crate) fn open_online(&mut self, humans: usize) -> Scenario {
        let told = self.automatic.as_ref();
        let save = told.and_then(|kept| kept.summary.save.as_ref());
        let humans = save.map_or(humans, |save| usize::from(save.began));
        let playing = Playing {
            header: told.map(|kept| Entry {
                saved: None,
                file: String::new(),
                ..entry(&kept.summary)
            }),
            difficulty: save.map_or(0, |save| save.difficulty),
            extension: format!(".GM{humans}"),
        };
        self.over(playing)
    }

    /// The save `kept` of a server's game, written into the folder of those (E24 M8): the one `asked`
    /// under the file's name its screen confirmed, the automatic one's as `AUTOSAVE.GM<n>` unless the
    /// player set Autosave off (`autosave`; the original's test, 0x4C70B1). A file of another save of
    /// that server it takes the place of is the server's to drop.
    ///
    /// # Errors
    /// The file does not write.
    pub(crate) fn keep(
        &mut self,
        kept: &Kept,
        (asked, autosave): (bool, bool),
        saved_text: &str,
    ) -> Result<Written, String> {
        if !asked {
            self.automatic = Some(kept.clone());
            if !autosave {
                return Ok(Written::default());
            }
        }
        let confirmed = self.confirmed.take_if(|_| asked);
        let file = confirmed.unwrap_or_else(|| kept.file());
        // (The name is the server's word: never a path out of the folder.)
        if !crate::saves::plain(&file) {
            return Err(format!("{file}: not a save's file name"));
        }
        let path = self.folder.servers.join(file);
        let before = kept::read(&path).ok().flatten();
        kept::write(&path, kept)?;
        let dropped = before.filter(|before| {
            let named = before
                .summary
                .save
                .as_deref()
                .map(|save| save.name.as_str());
            asked
                && before.address == kept.address
                && before.save != kept.save
                && named != Some(AUTOSAVE)
        });
        let name = kept.summary.save.as_deref().map(|save| save.name.as_str());
        Ok(Written {
            text: asked.then(|| saved_text.replace(NAME, name.unwrap_or_default())),
            dropped: dropped.map(|before| (before.save, before.key)),
        })
    }

    /// The playing game's part of the panel for `game`, `recorded` as its replay stands.
    fn playing(&self, game: &Game, recorded: Option<&Recorded>) -> Playing {
        let file = game
            .map
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        let header = (self.screen.entries().iter())
            .find(|e| e.file.eq_ignore_ascii_case(&file))
            .cloned();
        let begun = game.setup.players.iter().filter(|p| p.human).count();
        let humans = match (self.screen.bugs(), recorded) {
            (Bugs::Original, Some(recorded)) => recorded.humans_playing(),
            _ => begun,
        };
        Playing {
            header,
            difficulty: game.setup.difficulty,
            extension: format!(".GM{humans}"),
        }
    }

    /// The screen over the map of the game `playing`, the saves listed now, every one of them: a
    /// server's game's holds its name too.
    fn over(&mut self, playing: Playing) -> Scenario {
        let background = match &mut self.backgrounds {
            Some(drawn) => drawn.pop_front().unwrap_or(0),
            None => crate::shell::background_draw(),
        };
        let Folder {
            games,
            servers,
            install,
            rules,
            broken,
        } = self.folder;
        let listing = crate::saves::every((games, servers), install, rules, broken);
        crate::shell::tell_unread(&listing.unread);
        let mut saves = listing.entries;
        if let Some(times) = &self.times {
            times.borrow().apply(&mut saves);
        }
        let save = self.layout.scenario.save_begin.as_str();
        self.screen
            .saving_over(saves, (save, self.offset, background), playing, &self.kept)
    }
}

/// The screen over the map until it closes (the game saved: GENRLTXT 351's text, play's box): the
/// module's docs.
pub(crate) struct SaveScreen<'a, 'd> {
    pub screen: Scenario,
    /// What the screen was made from: the folder written, the kept save left.
    pub saves: &'a mut Saves<'d>,
    /// The game saved.
    pub of: Of,
    pub batch: &'a Batch,
    pub keys: &'a Keys<Command>,
    pub bugs: Bugs,
    /// The saved box's text (`shell.scenario.saved`: its name [`NAME`]), handed to play at the
    /// close.
    pub saved_text: &'a str,
    /// How the save's file is written (`super::InPlay`'s).
    pub write: Write,
    /// The mouse's last point (play's as the screen opens: E27 M5 T7, B4).
    pub pointer: [i32; 2],
    /// The press sample, and the presses not yet asked for.
    pub sound: &'a str,
    pub sounds: Vec<String>,
    pub changed: bool,
    pub closed: Option<Closed>,
}

/// How Save writes a file's text whole at a path (E27 M5 T7, B7: the battle window's
/// `write_whole`, a test's full drive; *provisional*, the agent's type).
pub(crate) type Write = fn(&Path, &str) -> std::io::Result<()>;

/// Why Save wrote no file.
enum Refused {
    /// The drive had no room (GENRLTXT 709 over the screen).
    NoRoom,
    /// Anything else (told on standard error; the original's failed save shows nothing).
    Failed(String),
}

impl SaveScreen<'_, '_> {
    /// The screen's answer `did` to an input: its press sample, its end (Back back to the map;
    /// Save's name the game written, closed with GENRLTXT 351's text for play's box; no room,
    /// GENRLTXT 709 over the screen), the kept save left to the next opening.
    fn did(&mut self, did: Did) {
        self.changed |= did.changed;
        if did.sample {
            self.sounds.push(self.sound.to_owned());
        }
        match did.ended {
            Some(Ended::Scenario(true)) => {
                let name = self.screen.save_name().unwrap_or_default().to_owned();
                match self.write(&name) {
                    Ok(closed) => self.closed = Some(closed),
                    Err(Refused::NoRoom) => {
                        let refused = self.screen.refuse_save();
                        self.changed |= refused.changed;
                    }
                    Err(Refused::Failed(e)) => {
                        say!("shell: Save: {e}");
                        self.closed = Some(Closed::Return);
                    }
                }
                self.saves.kept = String::from(self.screen.kept());
                self.changed = true;
            }
            Some(_) => {
                self.saves.kept = String::from(self.screen.kept());
                self.closed = Some(Closed::Return);
            }
            None => {}
        }
    }

    /// The game written as the save `name` (`<name>.GM<n>` in the saves' folder, made if it is
    /// missing, or the listed save's own file of that name in another case: E27 M5 T7, B3,
    /// `Scenario::save_file`; the file before it replaced whole or kept:
    /// `crate::save::write_save`).
    /// A server's game is saved there under the name (E24 M8), its file written with the server's
    /// answer ([`Saves::keep`]). How the screen closes.
    fn write(&mut self, name: &str) -> Result<Closed, Refused> {
        let extension = self.screen.save_extension().unwrap_or_default();
        let games = self.saves.folder.games;
        writes::create_dir_all(games)
            .map_err(|e| Refused::Failed(format!("{}: {e}", games.display())))?;
        // Never a file out of the saves' folder (the original opens the name in `games` as it
        // is: a separator or a drive in it reaches another folder; *provisional*, M5's review
        // list: refused as a failed save).
        let file = (self.screen.save_file()).unwrap_or_else(|| format!("{name}{extension}"));
        if !crate::saves::plain(&file) {
            return Err(Refused::Failed(format!("{file}: not a save's file name")));
        }
        let Of::Own(own) = &self.of else {
            self.saves.confirmed = Some(file);
            return Ok(Closed::Saving(name.to_owned()));
        };
        let recorded = (own.recorded.as_ref()).map_err(|e| Refused::Failed(e.clone()))?;
        let save = recorded.save(name, &own.game, self.saves.table);
        crate::save::write_save_by(&games.join(file), &save, self.write).map_err(|e| {
            if e.no_room {
                Refused::NoRoom
            } else {
                Refused::Failed(e.message)
            }
        })?;
        Ok(Closed::Saved(self.saved_text.replace(NAME, name)))
    }
}

/// A key down's scan code as the original reads it (its profile's alone): the key's name, with
/// Shift as held.
fn scan(key: Key, shift: bool, bugs: Bugs) -> Option<h3_ui::edit::Scan> {
    if bugs != Bugs::Original {
        return None;
    }
    let name = if shift {
        format!("shift+{}", key.name())
    } else {
        key.name().to_owned()
    };
    shell_keys::scan(&name)
}

/// `input` given to the scenario screen `screen` hosted by play, the mouse last at `pointer`, as the
/// shell's window gives a screen its own.
pub(super) fn given(
    screen: &mut Scenario,
    pointer: &mut [i32; 2],
    (keys, bugs): (&Keys<Command>, Bugs),
    input: &Input,
) -> Did {
    match input {
        Input::Typed(c) => screen.typed(*c),
        Input::Event(event, held) => match *event {
            Event::Pointer(Some((x, y))) => {
                *pointer = [x, y];
                screen.moved([x, y])
            }
            Event::Click {
                down: true,
                at: (x, y),
            } => {
                *pointer = [x, y];
                screen.press([x, y])
            }
            Event::Click { down: false, .. } => screen.release(),
            Event::Key(Key::RightButton) => screen.right(*pointer),
            Event::KeyUp(Key::RightButton) => screen.right_release(),
            Event::Key(key) => {
                let shift = held.is_some_and(|s| s.shift);
                let contexts = screen.contexts();
                let command = shell_keys::command_for(keys, &contexts, shift, key.name());
                screen.key(scan(key, shift, bugs), command, key.name())
            }
            Event::KeyUp(key) => screen.key_up(key.name()),
            _ => Did::default(),
        },
    }
}

impl Dialog for SaveScreen<'_, '_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed.is_some() {
            return;
        }
        let how = (self.keys, self.bugs);
        let did = given(&mut self.screen, &mut self.pointer, how, input);
        self.did(did);
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn draw(&mut self, screen: &mut Pixels) -> Result<(), String> {
        let shown = look::scenario_look(self.saves.layout, &self.screen)
            .ok_or("the scenario screen: no background")?;
        crate::shell::paint(screen, &shown, self.batch, self.bugs)?;
        self.changed = false;
        Ok(())
    }

    /// The name's edit types the window's text (the client's profile).
    fn types(&self) -> bool {
        self.screen.typing()
    }

    /// The overwrite question or the box with no room: the default cursor's arrow.
    fn boxed(&self) -> bool {
        self.screen.question().is_some()
    }

    /// An item's help popup: the cursor hidden.
    fn hides_cursor(&self) -> bool {
        !self.screen.cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.sounds)
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}
