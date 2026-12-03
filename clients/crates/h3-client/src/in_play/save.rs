//! Save's scenario screen in play (E27 M5 T4a; decisions 79, 101; `docs/epics/E27-design.md`
//! §3.1 to §3.6, §4.4): the scenario screen's save mode (`h3_view::shell::scenario::Scenario`'s
//! `saving`) hosted by play over its map after the system options' Save.
//!
//! - **Its making** ([`Saves`]): the shell's new game's screen (its layout, looks and texts; its
//!   maps, whose entry of the game's map is the panel's header with no save selected), the saves
//!   listed at the opening (the window's folder read again; the replay's as the load mode lists
//!   them, with the recipe's `games-time`), the zone's offset and the background's draw (the
//!   window's at random, the replay's the recipe's next `backgrounds`). The game's difficulty and
//!   its file's extension, `.GM` and the count of its humans at the begin (CLT-Q169 (b);
//!   *provisional* in the original's profile too until M5 T4b: the recipes play single games).
//! - **The inputs** as the shell's window gives a screen its own (`shell::on_front`): the mouse's
//!   moves, presses and right presses, a key down with its command (the shell's key table) and, in
//!   the original's profile, its scan code as the original reads it (`h3_view::shell::keys::scan`:
//!   the replay's), a key's release, a typed character (the client's profile: the window's text
//!   input on while the name's edit types).
//! - **Drawn** as the shell draws the screen (`shell::paint` of
//!   `h3_view::shell::look::scenario_look`), whole over the map's frame; play draws the arrow over
//!   it (the default cursor's under a box, none under a help popup), the press samples play's.
//! - **Its ends:** Back closes it back to the map; Save's name confirmed (its overwrite question's
//!   OK among them) shows the client's notice over the map in place of the save
//!   (`shell.stub.save`, `CLT-STUB-17` narrowed to the write: M5 T4b), its OK back to the map.

use std::cell::Cell;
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
use h3_view::message::{MessageLayout, Open, Outcome};
use h3_view::shell::Ended;
use h3_view::shell::keys::{self as shell_keys, Command};
use h3_view::shell::look::{self, ShellLayout};
use h3_view::shell::menu::Did;
use h3_view::shell::scenario::{Entry, Playing, Scenario};

use super::{box_input, draw_box, laid};

/// Where Save's screen takes its saves at an opening.
pub(crate) enum Listing<'d> {
    /// The replay's: the saves as its load mode lists them (the recipe's `games-time` given).
    Listed(Vec<Entry>),
    /// The window's: the saves' folder read again (`crate::saves::listing`), each save's map
    /// from the installation under the rules, what a save the client cannot read shows.
    Folder {
        games: &'d Path,
        install: &'d Path,
        rules: &'d GameRuleset,
        broken: &'d crate::saves::Broken,
    },
}

/// What Save's screen in play is made from (the module's docs).
pub(crate) struct Saves<'d> {
    /// The shell's layout (the screen's look, Save's DEF).
    pub layout: &'d ShellLayout,
    /// The shell's new game's screen: its layout, looks and texts, its maps.
    pub screen: &'d Scenario,
    /// The saves listed at an opening, in any order (the screen sorts them).
    pub list: Listing<'d>,
    /// The background's draws, one an opening (the replay's: the recipe's, 0 once they run out);
    /// none: a draw at random (the window's).
    pub backgrounds: Option<VecDeque<u8>>,
    /// The zone's present offset from UTC (seconds east): the saves' dates.
    pub offset: i32,
}

impl Saves<'_> {
    /// The screen opened over `game`'s map: the saves listed now, the game's header, difficulty
    /// and extension.
    pub(crate) fn open(&mut self, game: &Game) -> Scenario {
        let file = game
            .map
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
            .unwrap_or_default();
        let header = (self.screen.entries().iter())
            .find(|e| e.file.eq_ignore_ascii_case(&file))
            .cloned();
        let humans = game.setup.players.iter().filter(|p| p.human).count();
        let playing = Playing {
            header,
            difficulty: game.setup.difficulty,
            extension: format!(".GM{humans}"),
        };
        let background = match &mut self.backgrounds {
            Some(drawn) => drawn.pop_front().unwrap_or(0),
            None => crate::shell::background_draw(),
        };
        let saves = match &self.list {
            Listing::Listed(saves) => saves.clone(),
            Listing::Folder {
                games,
                install,
                rules,
                broken,
            } => {
                let listing = crate::saves::listing(games, install, rules, broken);
                crate::shell::tell_unread(&listing.unread);
                listing.entries
            }
        };
        let save = self.layout.scenario.save_begin.as_str();
        self.screen
            .saving_over(saves, (save, self.offset, background), playing)
    }
}

/// The screen over the map, then the client's notice once the name is confirmed: the module's
/// docs.
pub(crate) struct SaveScreen<'a> {
    pub screen: Scenario,
    pub layout: &'a ShellLayout,
    pub message: &'a MessageLayout,
    pub batch: &'a Batch,
    pub keys: &'a Keys<Command>,
    pub bugs: Bugs,
    /// The viewing player's colour (the notice's frame).
    pub colour: u8,
    /// The notice's text (`shell.stub.save`).
    pub notice_text: &'a str,
    /// The client's notice in place of the save, once the name is confirmed (`CLT-STUB-17`).
    pub notice: Option<Open>,
    /// A stub's notice shows: the replay stops under it.
    pub stub: Rc<Cell<bool>>,
    /// The mouse's last point.
    pub pointer: [i32; 2],
    /// The press sample, and the presses not yet asked for.
    pub sound: &'a str,
    pub sounds: Vec<String>,
    pub changed: bool,
    pub closed: Option<Closed>,
}

impl SaveScreen<'_> {
    /// The screen's answer `did` to an input: its press sample, its end (Back back to the map;
    /// Save's name the client's notice).
    fn did(&mut self, did: Did) {
        self.changed |= did.changed;
        if did.sample {
            self.sounds.push(self.sound.to_owned());
        }
        match did.ended {
            Some(Ended::Scenario(true)) => {
                // stub: CLT-STUB-17 (the save written at M5 T4b)
                match laid(
                    self.message,
                    self.batch,
                    self.notice_text,
                    (self.colour, self.bugs),
                ) {
                    Ok(open) => {
                        self.notice = Some(open);
                        self.stub.set(true);
                    }
                    Err(_) => self.closed = Some(Closed::Return),
                }
                self.changed = true;
            }
            Some(_) => self.closed = Some(Closed::Return),
            None => {}
        }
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

impl Dialog for SaveScreen<'_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed.is_some() {
            return;
        }
        if let Some(open) = &mut self.notice {
            match box_input(open, self.keys, input) {
                Outcome::Nothing => {}
                Outcome::Changed => self.changed = true,
                Outcome::Closed(_) => {
                    self.changed = true;
                    self.closed = Some(Closed::Return);
                    self.stub.set(false);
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
        if let Some(open) = &self.notice {
            draw_box(
                open,
                screen,
                (self.batch, &self.layout.player_palette, self.bugs),
            )?;
        } else {
            let shown = look::scenario_look(self.layout, &self.screen)
                .ok_or("the scenario screen: no background")?;
            crate::shell::paint(screen, &shown, self.batch, self.bugs)?;
        }
        self.changed = false;
        Ok(())
    }

    /// The name's edit types the window's text (the client's profile).
    fn types(&self) -> bool {
        self.notice.is_none() && self.screen.typing()
    }

    /// The overwrite question, or the notice: the default cursor's arrow.
    fn boxed(&self) -> bool {
        self.notice.is_some() || self.screen.question().is_some()
    }

    /// An item's help popup: the cursor hidden.
    fn hides_cursor(&self) -> bool {
        self.notice.is_none() && !self.screen.cursor()
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.sounds)
    }

    fn closed(&self) -> Option<Closed> {
        self.closed
    }
}
