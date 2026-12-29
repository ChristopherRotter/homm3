//! The shell's dialogs in play (E27 M5 T1b, decision 79): the shell's side of play's trait
//! (`h3_map_client::play::Dialogs`), its dialogs hosted by play over the running map.
//!
//! - **The system options** (E27 M5 T2b1, decision 92; `h3_view::shell::system`): the dialog
//!   in the viewing player's colours, its items, its keys (the shell's key table's
//!   `Context::SystemOptions`), the no-sound box over it (GENRLTXT 151, the original's profile).
//!   It opens with the settings file's settings when there is one (read again: a battle in play
//!   writes the combat options' volumes there, one set of the registry's values), else the
//!   host's. Return (its key Escape) and Save close it; the settings it changed are the host's
//!   then (handed to play: [`Dialogs::settings`]) and written to the settings file when there is
//!   one (`h3_view::shell::system::Settings::write`, beside the combat options'). Load, Main Menu,
//!   Quit and Restart ask their questions over it (E27 M5 T3a; design §4.2, §4.3): GENRLTXT 579
//!   for the first three, 68 for Restart (style 2, the box's OK and Enter, Cancel and Escape); the
//!   OK closes the dialog with the button (play ends: Load Game's menu, the main menu, the
//!   program's end, the scenario begun again), Cancel leaves the dialog as it was. Restart asks
//!   inside the dialog in the client's profile (CLT-Q98); in the original's it closes the dialog
//!   first, the question over the map, and Cancel is back to the map (`system_options_open`
//!   after the run, 0x41AC8D), for the comparisons.
//! - **Save's scenario screen** (E27 M5 T4a, T4b; [`save`]): the scenario screen's save mode over
//!   the map, its saves listed as it opens; Save's name confirmed writes the game and closes the
//!   screen with GENRLTXT 351's text (`Closed::Saved`, E27 M5 T7, decision 116, B2), which play
//!   shows in its own box (style 1 in the viewing player's colours) after the map's whole
//!   redraw, the map still under it: its OK (a click, Enter) closes it. Without the screen's
//!   making (`InPlay::with_saves`) play's Save is refused.
//!
//!   The right press over an item shows its help in a popup of style 4 while the button is held,
//!   the cursor hidden (E27 M5 T2b2). The press samples (a DEF button's own, a box's
//!   `button_sample`, a box's OK over the dialog) are play's to play (`Dialog::sounds`: the
//!   layout's `button.wav`, as play's own buttons' press).
//!
//! *Provisional* (the agent's, M5's review list): a failed write of the settings file is told on
//! standard error and play goes on.

use std::fs;
use std::path::Path;

use h3_map_client::play::{Closed, Dialog, Dialogs, Game, Input, Settings, Written};
use h3_map_client::saved::Kept;
use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_sdl::{Event, Key};
use h3_ui::keys::Keys;
use h3_view::batch::Batch;
use h3_view::message::{self, MessageLayout, Open, Outcome, Style};
use h3_view::shell::keys::{self as shell_keys, Command, Context};
use h3_view::shell::scenario::Informed;
use h3_view::shell::system::{self, SystemLayout};

/// Why there is no Save's screen.
const NO_SCREEN: &str = "Save's screen is not made (InPlay::with_saves)";

/// The words of the dialogs in play: the system options' (their questions among them), Save's
/// box once the game is saved (E27 M5 T4b: GENRLTXT 351, its name `save::NAME`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Words {
    pub system: system::Texts,
    pub saved: String,
}

/// What the shell's dialogs in play are made from: the box's layout and fonts, the assets, the
/// players' palette, the system options' layout, the words, the key table, the drawing, the
/// audio device.
pub(crate) struct InPlay<'d> {
    layout: &'d MessageLayout,
    batch: &'d Batch,
    players: &'d str,
    system: &'d SystemLayout,
    words: &'d Words,
    keys: &'d Keys<Command>,
    bugs: Bugs,
    /// The client's audio device opened (lent to play): a bar is never refused then.
    audio: bool,
    /// The settings file the system options read as they open and write at their close after a
    /// change (none: the settings stay the host's: a replay's).
    file: Option<&'d Path>,
    /// The settings as the shell holds them.
    pub settings: system::Settings,
    /// What Save's screen is made from (E27 M5 T4a); none: play's Save refused.
    saves: Option<Saves<'d>>,
    /// How Save's screen writes its file (E27 M5 T7, B7; *provisional*, the agent's: a field so
    /// a test can stand a full drive for it): the battle window's `write_whole`.
    write: save::Write,
}

impl<'d> InPlay<'d> {
    /// The dialogs drawn with `batch`'s assets in `players`' colours, the box laid out as
    /// `layout` says and the system options as `system` does, their words `words`, their keys
    /// `keys`'s, in the profile `bugs`, `audio` the audio device opened; the settings `settings`,
    /// written to `file` when there is one.
    pub(crate) fn new(
        (layout, batch, players): (&'d MessageLayout, &'d Batch, &'d str),
        (system, words): (&'d SystemLayout, &'d Words),
        (keys, bugs, audio): (&'d Keys<Command>, Bugs, bool),
        settings: system::Settings,
        file: Option<&'d Path>,
    ) -> Self {
        Self {
            layout,
            batch,
            players,
            system,
            words,
            keys,
            bugs,
            audio,
            file,
            settings,
            saves: None,
            write: h3_battle_client::writes::write_whole,
        }
    }

    /// Save's screen made from `saves` (E27 M5 T4a).
    pub(crate) fn with_saves(mut self, saves: Saves<'d>) -> Self {
        self.saves = Some(saves);
        self
    }

    /// The saves' times Save's screen lists them at (E27 M5 T4b: the replay's, `games-time` taken
    /// in play), none for the window (the files' own) or without the screen's making.
    pub(crate) fn times(&self) -> Option<std::rc::Rc<std::cell::RefCell<Times>>> {
        self.saves.as_ref().and_then(|s| s.times.clone())
    }

    /// The kept save's file Save's screens left (E27 M5 T4b: `scenario_last_save`, the shell's
    /// load mode's after play), none without the screen's making.
    pub(crate) fn kept(&self) -> Option<&str> {
        self.saves.as_ref().map(|s| s.kept.as_str())
    }

    /// Save's screen over the map of play's game `game` recorded so (`recorded`, or why not), in
    /// `colour`'s colours: its extension counts the humans still playing there, and Save writes it.
    ///
    /// # Errors
    /// The box's fonts do not load; no screen is made here.
    fn save_recorded(
        &mut self,
        game: &Game,
        recorded: Result<crate::save::Recorded, String>,
        colour: u8,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        // The box's fonts checked at the opening (the overwrite question's).
        self.message(&self.words.saved, colour)?;
        let saves = self.saves.as_mut().ok_or(NO_SCREEN)?;
        let screen = saves.open(game, recorded.as_ref().ok());
        let own = save::Own {
            game: game.clone(),
            recorded,
        };
        self.save_screen(screen, save::Of::Own(Box::new(own)))
    }

    /// Save's screen `screen` over the map, of the game `of`.
    ///
    /// # Errors
    /// It is not made.
    fn save_screen(
        &mut self,
        screen: h3_view::shell::scenario::Scenario,
        of: save::Of,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        let saves = self.saves.as_mut().ok_or(NO_SCREEN)?;
        Ok(Box::new(save::SaveScreen {
            screen,
            saves,
            of,
            batch: self.batch,
            keys: self.keys,
            bugs: self.bugs,
            saved_text: &self.words.saved,
            write: self.write,
            pointer: [0, 0],
            sound: &self.system.sound,
            sounds: Vec::new(),
            changed: true,
            closed: None,
        }))
    }

    /// The box of text `text` framed in `colour`'s colours.
    ///
    /// # Errors
    /// The box's fonts are not loaded.
    fn message(&self, text: &str, colour: u8) -> Result<Open, String> {
        laid(self.layout, self.batch, text, (colour, self.bugs))
    }
}

/// The box of `text` (style 1) laid out as `layout` says with `batch`'s fonts in `colour`'s
/// colours, in the profile `bugs`.
///
/// # Errors
/// The box's fonts are not loaded.
fn laid(
    layout: &MessageLayout,
    batch: &Batch,
    text: &str,
    (colour, bugs): (u8, Bugs),
) -> Result<Open, String> {
    laid_as(layout, batch, text, (Style::Ok, colour, bugs))
}

/// The box of `text` in `style`, as [`laid`].
///
/// # Errors
/// The box's fonts are not loaded.
fn laid_as(
    layout: &MessageLayout,
    batch: &Batch,
    text: &str,
    (style, colour, bugs): (Style, u8, Bugs),
) -> Result<Open, String> {
    let font = |name: &str| {
        batch
            .font(name)
            .ok_or_else(|| format!("{name}: not loaded"))
    };
    let fonts = (font(&layout.font)?, font(&layout.caption_font)?);
    let laid = message::layout(layout, fonts, text, style, None, (colour, bugs));
    Ok(Open::new(laid))
}

/// The settings play takes (`h3_map_client::play::Settings`) from the shell's (Autosave not
/// play's).
pub(crate) const fn for_play(s: &system::Settings) -> Settings {
    Settings {
        walk_speed: s.walk_speed,
        computer_walk_speed: s.computer_walk_speed,
        scroll_speed: s.scroll_speed,
        music: s.music,
        effects: s.effects,
        show_route: s.show_route,
        move_reminder: s.move_reminder,
        quick_combat: s.quick_combat,
        subtitles: s.subtitles,
        town_outlines: s.town_outlines,
        spell_book: s.spell_book,
        bink_video: s.bink_video,
    }
}

impl Dialogs for InPlay<'_> {
    fn settings(&self) -> Settings {
        for_play(&self.settings)
    }

    fn read_again(&mut self) {
        if let Some(text) = self.file.and_then(|path| fs::read_to_string(path).ok())
            && let Ok((settings, _)) = system::Settings::read(Some(&text))
        {
            self.settings = settings;
        }
    }

    fn system_options(
        &mut self,
        colour: u8,
        _now: u64,
        online: bool,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        // The box's fonts checked at the opening, as the notice's.
        for name in [&self.layout.font, &self.layout.caption_font] {
            self.batch
                .font(name)
                .ok_or_else(|| format!("{name}: not loaded"))?;
        }
        self.read_again();
        let open = system::Open::new(
            self.system,
            &self.words.system,
            self.settings,
            (colour, self.audio, self.bugs),
        )
        .online(online);
        Ok(Box::new(SystemOptions {
            open,
            over: None,
            gone: false,
            help: None,
            pointer: None,
            sound: &self.system.sound,
            sounds: Vec::new(),
            colour,
            layout: self.layout,
            batch: self.batch,
            players: self.players,
            words: self.words,
            keys: self.keys,
            bugs: self.bugs,
            settings: &mut self.settings,
            file: self.file,
            changed: true,
            closed: None,
        }))
    }

    fn save(&mut self, game: &Game, colour: u8, _now: u64) -> Result<Box<dyn Dialog + '_>, String> {
        let saves = self.saves.as_ref().ok_or(NO_SCREEN)?;
        // Play's game recorded as it stands, its commands replayed by the engine.
        let recorded = crate::save::recorded(game, saves.folder.install, saves.folder.rules);
        self.save_recorded(game, recorded, colour)
    }

    // As its host holds it (E24 L2): no command replayed.
    fn save_standing(
        &mut self,
        game: &Game,
        standing: h3_map_client::play::Standing,
        colour: u8,
        _now: u64,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        let saves = self.saves.as_ref().ok_or(NO_SCREEN)?;
        let recorded = crate::save::standing(game, standing, saves.folder.install);
        self.save_recorded(game, recorded, colour)
    }

    fn save_online(
        &mut self,
        humans: usize,
        colour: u8,
        _now: u64,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        self.message(&self.words.saved, colour)?;
        let saves = self.saves.as_mut().ok_or(NO_SCREEN)?;
        let screen = saves.open_online(humans);
        self.save_screen(screen, save::Of::Server)
    }

    fn informs(&self) -> bool {
        self.saves.is_some()
    }

    fn information(&mut self, informed: Informed) -> Result<Box<dyn Dialog + '_>, String> {
        let saves = self.saves.as_ref().ok_or(NO_SCREEN)?;
        let look = &saves.layout.scenario.informed;
        Ok(Box::new(informing::Information {
            screen: saves.screen.informing(look, informed),
            batch: self.batch,
            players: self.players,
            keys: self.keys,
            bugs: self.bugs,
            pointer: [0, 0],
            sound: &self.system.sound,
            sounds: Vec::new(),
            changed: true,
            closed: false,
        }))
    }

    fn keep(&mut self, kept: &Kept, asked: bool) -> Result<Written, String> {
        let how = (asked, self.settings.autosave);
        let saves = self.saves.as_mut().ok_or(NO_SCREEN)?;
        saves.keep(kept, how, &self.words.saved)
    }
}

/// A box's input: its outcome, and whether its button went down (a press or a key down: its
/// press sample, as the shell's boxes').
fn box_input_sounding(open: &mut Open, keys: &Keys<Command>, input: &Input) -> (Outcome, bool) {
    let Input::Event(event, _) = input else {
        return (Outcome::Nothing, false);
    };
    let outcome = box_outcome(open, keys, input);
    let down = matches!(event, Event::Click { down: true, .. } | Event::Key(_));
    (outcome, down && outcome == Outcome::Changed)
}

/// A box's input: its outcome.
fn box_outcome(open: &mut Open, keys: &Keys<Command>, input: &Input) -> Outcome {
    let Input::Event(event, scan) = input else {
        return Outcome::Nothing;
    };
    match *event {
        Event::Click {
            down: true,
            at: (x, y),
        } => open.press([x, y]),
        Event::Click { down: false, .. } => open.release(),
        Event::Pointer(Some((x, y))) => open.moved([x, y]),
        // The right button's release lets a held button click (CLT-Q72 (a)).
        Event::KeyUp(Key::RightButton) if open.holds_mouse() => open.release(),
        Event::Key(key) if key != Key::RightButton => {
            let shift = scan.is_some_and(|s| s.shift);
            let contexts = [Context::Question];
            match shell_keys::command_for(keys, &contexts, shift, key.name()) {
                Some(Command::Message(k)) => open.key(k, key.name()),
                _ => Outcome::Nothing,
            }
        }
        Event::KeyUp(key) => open.key_up(key.name()),
        _ => Outcome::Nothing,
    }
}

/// `open`'s draws over `screen` in `players`' colours.
///
/// # Errors
/// What a draw draws from does not load.
fn draw_box(
    open: &Open,
    screen: &mut Pixels,
    (batch, players, bugs): (&Batch, &str, Bugs),
) -> Result<(), String> {
    let shown = &open.message;
    for draw in shown.dialog.draws(&shown.shown, players) {
        h3_ui::paint::draw(screen, &draw, batch, bugs)?;
    }
    Ok(())
}

/// What a box over the system options is: the no-sound box, or the question of the button with
/// the id (E27 M5 T3a).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Over {
    NoSound,
    Asked(u16),
}

/// How the dialog closes when the OK of button `id`'s question closed it (`system_options_open`'s
/// switch 0x41AC8D, §4.3): play's end by the button.
const fn ends(id: u16) -> Closed {
    match id {
        system::LOAD => Closed::Load,
        system::MAIN_MENU => Closed::MainMenu,
        system::RESTART => Closed::Restart,
        _ => Closed::Quit,
    }
}

/// The system options over the map (E27 M5 T2b1): the open dialog, the box over it (the
/// no-sound box, a button's question: T3a), an item's help popup (T2b2), how they draw; where the
/// settings go at the close.
struct SystemOptions<'a> {
    open: system::Open,
    /// The box over the dialog, and what it is.
    over: Option<(Open, Over)>,
    /// The dialog gone, its box over the map alone (Restart's question in the original's
    /// profile, CLT-Q98: the dialog closed before it asks, §4.3).
    gone: bool,
    /// An item's help popup (style 4), while the right button is held (`popup_run_held`
    /// 0x602A40).
    help: Option<Open>,
    /// The mouse's last point given: play's as the dialog opens (E27 M5 T7, A3: the host's
    /// first input, so a right press before any move shows the help under the mouse), none off
    /// the window.
    pointer: Option<[i32; 2]>,
    /// The press sample (the layout's `button.wav`), and the presses not yet asked for.
    sound: &'a str,
    sounds: Vec<String>,
    colour: u8,
    layout: &'a MessageLayout,
    batch: &'a Batch,
    players: &'a str,
    words: &'a Words,
    keys: &'a Keys<Command>,
    bugs: Bugs,
    settings: &'a mut system::Settings,
    file: Option<&'a Path>,
    changed: bool,
    closed: Option<Closed>,
}

impl SystemOptions<'_> {
    /// The box of `text` in `style` opened over the dialog as `over`.
    fn over(&mut self, text: &str, style: Style, over: Over) {
        // The fonts were checked at the opening.
        if let Ok(open) = laid_as(
            self.layout,
            self.batch,
            text,
            (style, self.colour, self.bugs),
        ) {
            self.over = Some((open, over));
            self.changed = true;
        }
    }

    /// Button `id` asks its question (GENRLTXT 579 or 68, style 2; E27 M5 T3a): over the dialog,
    /// or, Restart's in the original's profile, with the dialog gone (CLT-Q98).
    fn ask(&mut self, id: u16) {
        let Some(text) = self.words.system.question(id).map(str::to_owned) else {
            return;
        };
        self.gone = id == system::RESTART && self.bugs == Bugs::Original;
        self.over(&text, Style::OkCancel, Over::Asked(id));
    }

    /// The box over the dialog closed by its button `button` ([`message::YES`] the question's OK):
    /// a question's OK closes the dialog with its button's end; its Cancel leaves the dialog as it
    /// was, or, the dialog gone, closes it back to the map; the no-sound box's OK leaves the
    /// dialog.
    fn box_closed(&mut self, over: Over, button: u16) {
        self.over = None;
        self.changed = true;
        match over {
            Over::Asked(id) if button == message::YES => self.close(ends(id)),
            Over::Asked(_) if self.gone => self.close(Closed::Return),
            Over::Asked(_) | Over::NoSound => {}
        }
    }

    /// The right button pressed at the mouse's point: the help of the item there (none while the
    /// mouse holds a DEF button, [`system::Open::help_at`]), in a popup of style 4 in the dialog's
    /// colours, shown while the button is held.
    fn right(&mut self) {
        let Some(id) = self.pointer.and_then(|point| self.open.help_at(point)) else {
            return;
        };
        let Some(text) = self.words.system.help(id) else {
            return;
        };
        // The fonts were checked at the opening.
        let style = (Style::Popup, self.colour, self.bugs);
        if let Ok(open) = laid_as(self.layout, self.batch, text, style) {
            self.help = Some(open);
            self.changed = true;
        }
    }

    /// The help popup's input (`popup_run_held` 0x602A40): a left press or release, or the right
    /// release, closes it (what the mouse holds let go without its click: the client's, as the
    /// combat options'); a key's release lets its button go without its click; the moves and
    /// the keys are dropped.
    fn help_input(&mut self, event: Event) {
        match event {
            Event::Click { .. } | Event::KeyUp(Key::RightButton) => {
                self.help = None;
                self.open.let_go(None);
                self.changed = true;
            }
            Event::KeyUp(key) => self.changed |= self.open.let_go(Some(key.name())).changed,
            _ => {}
        }
    }

    /// The dialog closed as `closed`: its settings the host's when anything changed, written
    /// to the settings file (`system_options_run`'s `settings_save`, §4.2).
    fn close(&mut self, closed: Closed) {
        self.closed = Some(closed);
        if !self.open.changed {
            return;
        }
        *self.settings = self.open.settings;
        let Some(path) = self.file else {
            return;
        };
        let text = fs::read_to_string(path).ok();
        let written = self.open.settings.write(text.as_deref());
        if let Err(e) = h3_battle_client::writes::write_whole(path, &written) {
            say!("shell: settings: {}: {e}", path.display());
        }
    }
}

impl Dialog for SystemOptions<'_> {
    fn input(&mut self, input: &Input, _now: u64) {
        if self.closed.is_some() {
            return;
        }
        // The mouse's point is recorded under a box too (E27 M5 T7, A2): a right press after the
        // box's close shows the help where the mouse moved to, not where it was at the box's open.
        if let Input::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) =
            *input
        {
            self.pointer = Some([x, y]);
        }
        if let Some((open, over)) = &mut self.over {
            let over = *over;
            let (outcome, down) = box_input_sounding(open, self.keys, input);
            if down {
                self.sounds.push(self.sound.to_owned());
            }
            match outcome {
                Outcome::Nothing => {}
                Outcome::Changed => self.changed = true,
                Outcome::Closed(button) => self.box_closed(over, button),
            }
            return;
        }
        let Input::Event(event, scan) = input else {
            return;
        };
        if self.help.is_some() {
            self.help_input(*event);
            return;
        }
        let did = match *event {
            Event::Click {
                down: true,
                at: (x, y),
            } => self.open.press([x, y]),
            Event::Click { down: false, .. } => self.open.release(),
            Event::Pointer(Some((x, y))) => self.open.moved([x, y]),
            Event::Key(Key::RightButton) => {
                self.right();
                system::Did::default()
            }
            Event::KeyUp(Key::RightButton) => self.open.right_release(),
            Event::Key(key) if key != Key::RightButton => {
                let shift = scan.is_some_and(|s| s.shift);
                let contexts = [Context::SystemOptions];
                match shell_keys::command_for(self.keys, &contexts, shift, key.name()) {
                    Some(Command::System(id)) => self.open.key(id, key.name()),
                    _ => system::Did::default(),
                }
            }
            Event::KeyUp(key) => self.open.key_up(key.name()),
            _ => system::Did::default(),
        };
        self.changed |= did.changed;
        // A DEF button's own press sample and a box's `button_sample` (CLT-Q74: High and Low, DEF
        // buttons among 235 to 242, sound once: their own loop takes the press).
        for _ in 0..u8::from(did.button_sound) + u8::from(did.box_sound) {
            self.sounds.push(self.sound.to_owned());
        }
        if did.no_sound {
            let text = self.words.system.no_sound.clone();
            self.over(&text, Style::Ok, Over::NoSound);
        }
        if let Some(id) = did.asked {
            self.ask(id);
        }
        match did.closed {
            Some(system::SAVE) => self.close(Closed::Save),
            Some(_) => self.close(Closed::Return),
            None => {}
        }
    }

    fn changed(&self) -> bool {
        self.changed
    }

    /// The no-sound box or a question over it: the default cursor's arrow.
    fn boxed(&self) -> bool {
        self.over.is_some()
    }

    /// An item's help popup: the cursor hidden (`popup_run_held`).
    fn hides_cursor(&self) -> bool {
        self.help.is_some()
    }

    fn sounds(&mut self) -> Vec<String> {
        core::mem::take(&mut self.sounds)
    }

    fn draw(&mut self, screen: &mut Pixels) -> Result<(), String> {
        let shown = &self.open.window;
        if !self.gone {
            for draw in shown.dialog.draws(&shown.shown, self.players) {
                h3_ui::paint::draw(screen, &draw, self.batch, self.bugs)?;
            }
        }
        if let Some((open, _)) = &self.over {
            draw_box(open, screen, (self.batch, self.players, self.bugs))?;
        }
        if let Some(open) = &self.help {
            draw_box(open, screen, (self.batch, self.players, self.bugs))?;
        }
        self.changed = false;
        Ok(())
    }

    /// The bars as they stand: the volumes heard at their press (E24 M8, design-m8 §8.53).
    fn volumes(&self) -> Option<(u8, u8)> {
        let settings = &self.open.settings;
        Some((settings.music, settings.effects))
    }

    fn closed(&self) -> Option<Closed> {
        self.closed.clone()
    }
}

mod informing;
mod save;
pub(crate) use save::{Folder, NAME, Saves, Times};

#[cfg(test)]
mod tests;
