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
//! - **Its ends:** Back closes it back to the map. Save's name confirmed (its overwrite question's
//!   OK among them) writes the game (`crate::save::Recorded::save`, the begin's bonuses and
//!   handicaps with it: `<name>.GM<n>` in the saves' folder, made where it is missing, the file
//!   before it replaced whole); then GENRLTXT 351 with the name over the map (`game_save_dialog`
//!   0x41835A: style 1, the viewing player's colours), its OK back to play. A drive with no room
//!   gives GENRLTXT 709 over the screen, which stays (`Scenario::refuse_save`; *provisional*, M5's
//!   review list: the original asks the free space first). Any other failure is told on standard
//!   error and play goes on, as the original's failed save shows nothing (*provisional*); so is
//!   a name that would leave the saves' folder (a separator, a drive: `crate::saves::plain`).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::fs;
use std::path::Path;
use std::rc::Rc;

use h3_game::GameRuleset;

use h3_map_client::play::{Closed, Dialog, Game, Input};
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_sdl::{Event, Key};
use h3_ui::keys::Keys;
use h3_view::batch::Batch;
use h3_view::message::{MessageLayout, Open, Outcome};
use h3_view::shell::Ended;
use h3_view::shell::keys::{self as shell_keys, Command};
use h3_view::shell::look::{self, ShellLayout};
use h3_view::shell::menu::Did;
use h3_view::shell::scenario::{Bonus, Entry, Playing, Scenario};

use super::{box_input, draw_box, laid};
use crate::save::Recorded;

/// The placeholder of the saved box's name (`shell.scenario.saved`, GENRLTXT 351's `%s`).
pub(crate) const NAME: &str = "{{name}}";

/// Where Save's screen lists its saves and writes the game: the saves' folder, the installation
/// its saves' maps are read from (and the game's map named in), the rules, what a save the client
/// cannot read shows.
pub(crate) struct Folder<'d> {
    pub games: &'d Path,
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
}

impl Saves<'_> {
    /// The screen opened over `game`'s map: the saves listed now, the game's header, difficulty
    /// and extension (`.GM` and its humans at the begin, CLT-Q169 (b); the original's profile
    /// those still playing, `recorded`'s), the kept save.
    pub(crate) fn open(&mut self, game: &Game, recorded: Option<&Recorded>) -> Scenario {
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
        let playing = Playing {
            header,
            difficulty: game.setup.difficulty,
            extension: format!(".GM{humans}"),
        };
        let background = match &mut self.backgrounds {
            Some(drawn) => drawn.pop_front().unwrap_or(0),
            None => crate::shell::background_draw(),
        };
        let Folder {
            games,
            install,
            rules,
            broken,
        } = self.folder;
        let listing = crate::saves::listing(games, install, rules, broken);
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

/// The screen over the map, then GENRLTXT 351's box once the game is saved: the module's docs.
pub(crate) struct SaveScreen<'a, 'd> {
    pub screen: Scenario,
    /// What the screen was made from: the folder written, the kept save left.
    pub saves: &'a mut Saves<'d>,
    /// Play's game saved.
    pub game: Game,
    /// The game recorded at the opening, or why it could not be.
    pub recorded: Result<Recorded, String>,
    pub message: &'a MessageLayout,
    pub batch: &'a Batch,
    pub keys: &'a Keys<Command>,
    pub bugs: Bugs,
    /// The viewing player's colour (the box's frame).
    pub colour: u8,
    /// The saved box's text (`shell.scenario.saved`: its name [`NAME`]).
    pub saved_text: &'a str,
    /// GENRLTXT 351's box over the map once the game is saved.
    pub saved: Option<Open>,
    /// The mouse's last point.
    pub pointer: [i32; 2],
    /// The press sample, and the presses not yet asked for.
    pub sound: &'a str,
    pub sounds: Vec<String>,
    pub changed: bool,
    pub closed: Option<Closed>,
}

/// Why Save wrote no file.
enum Refused {
    /// The drive had no room (GENRLTXT 709 over the screen).
    NoRoom,
    /// Anything else (told on standard error; the original's failed save shows nothing).
    Failed(String),
}

impl SaveScreen<'_, '_> {
    /// The screen's answer `did` to an input: its press sample, its end (Back back to the map;
    /// Save's name the game written, GENRLTXT 351 over the map; no room, GENRLTXT 709 over the
    /// screen), the kept save left to the next opening.
    fn did(&mut self, did: Did) {
        self.changed |= did.changed;
        if did.sample {
            self.sounds.push(self.sound.to_owned());
        }
        match did.ended {
            Some(Ended::Scenario(true)) => {
                let name = self.screen.save_name().unwrap_or_default().to_owned();
                match self.write(&name) {
                    Ok(()) => {
                        let text = self.saved_text.replace(NAME, &name);
                        match laid(self.message, self.batch, &text, (self.colour, self.bugs)) {
                            Ok(open) => self.saved = Some(open),
                            Err(_) => self.closed = Some(Closed::Return),
                        }
                    }
                    Err(Refused::NoRoom) => {
                        let refused = self.screen.refuse_save();
                        self.changed |= refused.changed;
                    }
                    Err(Refused::Failed(e)) => {
                        eprintln!("h3-client: Save: {e}");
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
    /// missing; the file before it replaced whole or kept: `crate::save::write_save`).
    fn write(&self, name: &str) -> Result<(), Refused> {
        let recorded = self
            .recorded
            .as_ref()
            .map_err(|e| Refused::Failed(e.clone()))?;
        let save = recorded.save(name, &self.game, self.saves.table);
        let extension = self.screen.save_extension().unwrap_or_default();
        let games = self.saves.folder.games;
        fs::create_dir_all(games)
            .map_err(|e| Refused::Failed(format!("{}: {e}", games.display())))?;
        // Never a file out of the saves' folder (the original opens the name in `games` as it
        // is: a separator or a drive in it reaches another folder; *provisional*, M5's review
        // list: refused as a failed save).
        let file = format!("{name}{extension}");
        if !crate::saves::plain(&file) {
            return Err(Refused::Failed(format!("{file}: not a save's file name")));
        }
        let path = games.join(file);
        crate::save::write_save(&path, &save).map_err(|e| {
            if e.no_room {
                Refused::NoRoom
            } else {
                Refused::Failed(e.message)
            }
        })
    }

    /// A key down's scan code as the original reads it (its profile's alone): the key's name,
    /// with Shift as held.
    fn scan(&self, key: Key, shift: bool) -> Option<h3_ui::edit::Scan> {
        if self.bugs != Bugs::Original {
            return None;
        }
        let name = if shift {
            format!("shift+{}", key.name())
        } else {
            key.name().to_owned()
        };
        shell_keys::scan(&name)
    }
}

impl Dialog for SaveScreen<'_, '_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Some(open) = &mut self.saved {
            match box_input(open, self.keys, input) {
                Outcome::Nothing => {}
                Outcome::Changed => self.changed = true,
                Outcome::Closed(_) => {
                    self.changed = true;
                    self.closed = Some(Closed::Return);
                }
            }
            return;
        }
        let did = match input {
            Input::Typed(c) => self.screen.typed(*c),
            Input::Event(event, scan) => match *event {
                Event::Pointer(Some((x, y))) => {
                    self.pointer = [x, y];
                    self.screen.moved([x, y])
                }
                Event::Click {
                    down: true,
                    at: (x, y),
                } => {
                    self.pointer = [x, y];
                    self.screen.press([x, y])
                }
                Event::Click { down: false, .. } => self.screen.release(),
                Event::Key(Key::RightButton) => self.screen.right(self.pointer),
                Event::KeyUp(Key::RightButton) => self.screen.right_release(),
                Event::Key(key) => {
                    let shift = scan.is_some_and(|s| s.shift);
                    let contexts = self.screen.contexts();
                    let command = shell_keys::command_for(self.keys, &contexts, shift, key.name());
                    let scan = self.scan(key, shift);
                    self.screen.key(scan, command, key.name())
                }
                Event::KeyUp(key) => self.screen.key_up(key.name()),
                _ => Did::default(),
            },
        };
        self.did(did);
    }

    fn changed(&self) -> bool {
        self.changed
    }

    fn draw(&mut self, screen: &mut Pixels) -> Result<(), String> {
        if let Some(open) = &self.saved {
            draw_box(
                open,
                screen,
                (self.batch, &self.saves.layout.player_palette, self.bugs),
            )?;
        } else {
            let shown = look::scenario_look(self.saves.layout, &self.screen)
                .ok_or("the scenario screen: no background")?;
            crate::shell::paint(screen, &shown, self.batch, self.bugs)?;
        }
        self.changed = false;
        Ok(())
    }

    /// The name's edit types the window's text (the client's profile).
    fn types(&self) -> bool {
        self.saved.is_none() && self.screen.typing()
    }

    /// The overwrite question, the box with no room, or the saved box: the default cursor's
    /// arrow.
    fn boxed(&self) -> bool {
        self.saved.is_some() || self.screen.question().is_some()
    }

    /// An item's help popup: the cursor hidden.
    fn hides_cursor(&self) -> bool {
        self.saved.is_none() && !self.screen.cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.sounds)
    }

    fn closed(&self) -> Option<Closed> {
        self.closed
    }
}
