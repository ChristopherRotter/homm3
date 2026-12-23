//! The host's dialogs over play's map (E27 M5 T1b; decision 79, CLT-Q174 (a)): the shell hands
//! play its dialogs in play (the system options, Save's scenario screen) as elements play hosts
//! over its running map, as it hosts a battle.
//!
//! - **The API** (`h3_map_client::play`'s, re-exported there): the host's [`Dialogs`] (lent to
//!   [`crate::play::play`]) opens each [`Dialog`]; the dialog takes the window's [`Input`] in the
//!   frame's coordinates, draws itself over the map's frame (the game's pixel format, 800 × 600)
//!   and tells how it [`Closed`]; play then goes on, opens Save's screen ([`Closed::Save`], the
//!   original's order, E27 design §4.3) or ends ([`crate::play::End`]). The host's [`Settings`]
//!   are read at play's start and again after each dialog closed (their changes); their effects
//!   on the map are the map client's (its inbox).
//! - **The run** ([`host`]): the System Options button and its hotkey ask it
//!   (`h3_map_view::timeline::Loop::dialog_asked`, in play with a host that takes dialogs:
//!   `h3_map_view::reach::Hosted::dialogs`); the map's clock runs on under the dialog (the
//!   original's `system_options_proc` calls `adventure_tick` first, design §4.2: since E27 M5 T7,
//!   decision 116, the tick alone, the map still, its objects animated only with the graphics
//!   option [`Graphics`]; no edge scroll, no expiry), its frames and
//!   its sound's cues as they come (the focus's changes too, as the main loop's: MCL-Q91 (b),
//!   *provisional*), the dialog drawn over each, the adventure cursor's arrow at
//!   the mouse (`system_options_open`: `mouse_set_cursor(0, 1)`, §4.1 corrected at E27 M5 T2b1);
//!   the host's mouse the dialog's first input (E27 M5 T7: [`give_mouse`]), every input the
//!   dialog's until it closes; the window closed quits play. The map takes no input meanwhile;
//!   the host tells the timeline the dialog closed (`Replay::close_dialog`: at the close's
//!   millisecond the screen drawn whole, at once, not after the main loop's wait for input, E24
//!   M5 T11d; the arrow at the mouse's point; E27 M5 T2b1; Save's
//!   [`Closed::Saved`] box over it, E27 M5 T7) and gives the mouse's point again.
//! - **The cursor and the press samples** (E27 M5 T2b2, CLT-Q182 (b)'s class, the user's consent):
//!   the arrow drawn at an even x in the original's profile (its drawing bug, as the map's own
//!   cursor: `h3_map_view::timeline::Rules::drawn_at`), none while the dialog hides it (a help
//!   popup: `popup_run_held` 0x602A40, [`Dialog::hides_cursor`]); the samples a pass's inputs
//!   started ([`Dialog::sounds`]) played once each as play's own buttons' press
//!   (`h3_map_view::sound::Cue::Effect`). The hardware cursor follows the drawn one (E27 M5 T3a,
//!   the user's consent): the default cursor's arrow under a box ([`Dialog::boxed`]: the system
//!   options' questions and no-sound box), hidden under a help popup.
//! - **The session under it** (E24 M6 T8, design-m6 §6.50): each pass, after the dialog's own, the
//!   session is read on ([`attend`]: a server's frames and the seat's keep-alive, the turn's
//!   clock), and what it tells closes the dialog with its cancel, as every dialog of the original
//!   closes itself (`dialog_proc_base` 0x41B1C0: once the turn's time expired, or on a message
//!   kept from the network; `docs/epics/E16-timer-survey.md` §4, design-m8 §8.25). What [`host`]
//!   takes is an [`Attended`], so no dialog can be hosted without saying what it reads and how
//!   it shuts. The expiry's box is the map's, once the dialog closed.
//! - **A box told over it** ([`over`], E24 M6 T9): what another player's machine tells at once,
//!   whatever is open.
//! - *Provisional* (the agent's, M5's review list): the map's key
//!   repeats stay on (the dialogs' own keys see repeats); the composite drawn whole at each change
//!   (no partial upload).

use std::collections::BTreeSet;

use h3_map_view::ending::{Fact, Notice};
use h3_map_view::finds::Gain;
use h3_map_view::replay::{Change, Replay};
use h3_map_view::sound::Cue;
use h3_map_view::timeline::{ARTIFACT_CURSOR, CURSOR_TYPE, Cursor, DEFAULT_CURSOR};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key, KeyScan, Window};
use h3_ui::clock::Clock;

use crate::paint::Painter;
use crate::play::Game;
use crate::saved::Kept;

mod over;
pub(crate) use over::Over;

/// What another player's machine tells over a dialog, with its box (E24 M6 T9, [`over`]).
pub(crate) type Telling = (Fact, Notice);

/// The longest wait for input while a dialog shows, ms (the window's own, so the clock is read).
const WAIT_MS: u32 = 250;

/// The longest wait for input while the dialog waits for a server's answer (E24 M8 T5a,
/// *provisional*, [`Dialog::waits`]).
const POLL_MS: u32 = 10;

/// How far past the map's change shown the run looks for the next before it waits for input only.
const LOOK_AHEAD_MS: u32 = 600_000;

/// The system options' settings (E27 design §4.5: the registry's values the dialog shows and
/// sets, `settings_names` 0x63FF74), as the host holds them (*provisional*: M5 T2b keeps them in
/// the client's `settings.toml`). [`Settings::default`] is a first run's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Walk Speed (0x69875C): the human's hero speed, 1 to 4.
    pub walk_speed: u8,
    /// Computer Walk Speed (0x698758): 2 to 5, 5 Blackout Computer (the enemy's moves not shown).
    pub computer_walk_speed: u8,
    /// Window Scroll Speed (0x69878C): 0 to 2.
    pub scroll_speed: u8,
    /// Music Volume (0x698760): 0 to 9.
    pub music: u8,
    /// Sound Volume, the effects' (0x698764): 0 to 9.
    pub effects: u8,
    /// Show Route (0x698774).
    pub show_route: bool,
    /// Move Reminder (0x698778): End Turn's question with a hero able to move.
    pub move_reminder: bool,
    /// Quick Combat (0x69877C): the battle not shown.
    pub quick_combat: bool,
    /// Video Subtitles (0x698780).
    pub subtitles: bool,
    /// Town Outlines (0x698784).
    pub town_outlines: bool,
    /// Animate SpellBook (0x698788).
    pub spell_book: bool,
    /// Bink Video (0x6987A8): High (the Bink clips), else Low (their Smacker copies).
    pub bink_video: bool,
}

impl Default for Settings {
    /// A first run's (`settings_first_run`, §4.5; Bink Video High until the player sets Low,
    /// CLT-Q85).
    fn default() -> Self {
        Self {
            walk_speed: 2,
            computer_walk_speed: 3,
            scroll_speed: 1,
            music: 5,
            effects: 5,
            show_route: true,
            move_reminder: true,
            quick_combat: false,
            subtitles: true,
            town_outlines: true,
            spell_book: true,
            bink_video: true,
        }
    }
}

/// The client's graphics options (E27 M5 T7, decision 116, CLT-Q184; *provisional*: the table's
/// and the option's names the agent's): the settings file's `[graphics]` table, which no dialog
/// writes yet (the combat options' and the system options' writers keep it as it is).
/// [`Graphics::default`] is the original's look, the comparisons'.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Graphics {
    /// `animated_map_under_dialogs`: under the host's dialogs (the system options, Save's screen,
    /// the boxes over them) the map's objects step and its idle redraws run; off, the map stands
    /// still as the original's (`adventure_tick` alone). The edge scroll and the turn's expiry's
    /// box wait for the dialog's close either way (the turn's end closes it: [`attend`]).
    pub animated_map_under_dialogs: bool,
}

/// The settings file's table of the graphics options, and the option's name in it.
const GRAPHICS: &str = "graphics";
const ANIMATED: &str = "animated_map_under_dialogs";

impl Graphics {
    /// The graphics options a settings file's text `text` holds (none: no file): its
    /// `[graphics]` table's, a missing table or key the default's; a name it does not know or a
    /// value that is not a boolean left out, each told in a line beside the options.
    ///
    /// # Errors
    /// Not TOML, or `graphics` not a table.
    pub fn read(text: Option<&str>) -> Result<(Self, Vec<String>), String> {
        let mut graphics = Self::default();
        let on = &mut graphics.animated_map_under_dialogs;
        let notes = switch(text, (GRAPHICS, ANIMATED), on)?;
        Ok((graphics, notes))
    }

    /// The graphics options of the settings file at `path` ([`Graphics::read`]): a missing file
    /// the default's; a file that does not read or is not the settings' TOML the default's too,
    /// told in a line beside the options' notes (each line headed by the file's name).
    #[must_use]
    pub fn read_file(path: &std::path::Path) -> (Self, Vec<String>) {
        from_file(path, Self::read)
    }
}

/// The client's sound options (E24 M6 T9, the user, 2026-12-22, design-m6 §6.62; *provisional*:
/// the table's and the option's names the agent's): the settings file's `[sound]` table, which no
/// dialog writes yet (HD's menu, E29, is to show it). [`Sounds::default`] is the original's, the
/// comparisons'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sounds {
    /// `wait_for_sounds`: where the original waits until a sound ends (`wait_for_sample` 0x59A4C0,
    /// `sample_wait` 0x599EC0: a hot seat's hand-over, a cast on the map, a building built, the
    /// battle's strikes and spells) play waits too; off, as under the HD mod, nothing waits and the
    /// sound plays on.
    pub wait_for_sounds: bool,
}

impl Default for Sounds {
    fn default() -> Self {
        Self {
            wait_for_sounds: true,
        }
    }
}

/// The settings file's table of the sound options, and the option's name in it.
const SOUND: &str = "sound";
const WAIT: &str = "wait_for_sounds";

impl Sounds {
    /// The sound options a settings file's text `text` holds (none: no file), as
    /// [`Graphics::read`].
    ///
    /// # Errors
    /// Not TOML, or `sound` not a table.
    pub fn read(text: Option<&str>) -> Result<(Self, Vec<String>), String> {
        let mut sounds = Self::default();
        let notes = switch(text, (SOUND, WAIT), &mut sounds.wait_for_sounds)?;
        Ok((sounds, notes))
    }

    /// The sound options of the settings file at `path`, as [`Graphics::read_file`].
    #[must_use]
    pub fn read_file(path: &std::path::Path) -> (Self, Vec<String>) {
        from_file(path, Self::read)
    }

    /// A command line's word for `--wait-for-sounds`: `on` or `off`.
    ///
    /// # Errors
    /// Another word.
    pub fn word(word: &str) -> Result<Self, String> {
        let wait_for_sounds = match word {
            "on" => true,
            "off" => false,
            _ => return Err(format!("--wait-for-sounds takes on or off, not `{word}`")),
        };
        Ok(Self { wait_for_sounds })
    }
}

/// The switch `name` of the table `table` in a settings file's text (none: no file) read into
/// `on`: a missing table or key leaves it; a name the table does not know or a value that is not a
/// boolean left out, each told in a line.
///
/// # Errors
/// Not TOML, or `table` not a table.
fn switch(
    text: Option<&str>,
    (table, name): (&str, &str),
    on: &mut bool,
) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    let Some(text) = text else {
        return Ok(notes);
    };
    let file = toml::from_str::<toml::Table>(text).map_err(|e| e.to_string())?;
    let Some(kept) = file.get(table) else {
        return Ok(notes);
    };
    let kept = (kept.as_table()).ok_or_else(|| format!("`{table}` is not a table"))?;
    for (key, value) in kept {
        match value.as_bool() {
            Some(value) if key == name => *on = value,
            None if key == name => {
                notes.push(format!("{table}.{key}: not a boolean, the default kept"));
            }
            _ => notes.push(format!("{table}: no option `{key}`, left out")),
        }
    }
    Ok(notes)
}

/// The options `read` reads of the settings file at `path`: a missing file the default's; a file
/// that does not read or is not the settings' TOML the default's too, told in a line beside the
/// options' notes (each line headed by the file's name).
fn from_file<T: Default>(
    path: &std::path::Path,
    read: impl FnOnce(Option<&str>) -> Result<(T, Vec<String>), String>,
) -> (T, Vec<String>) {
    let named = |line: &str| format!("{}: {line}", path.display());
    let text = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return (T::default(), vec![named(&e.to_string())]),
    };
    match read(text.as_deref()) {
        Ok((options, notes)) => (options, notes.iter().map(|n| named(n)).collect()),
        Err(e) => (T::default(), vec![named(&e)]),
    }
}

/// An input a hosted dialog takes, in the frame's coordinates (a point off the frame its
/// nearest, as the map's): the window's event with a keyboard key down's [`KeyScan`] (Shift as
/// held), or a character its text input typed ([`Dialog::types`]). The window's close is play's
/// (it quits), never the dialog's; a redraw is play's too.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Input {
    Event(Event, Option<KeyScan>),
    Typed(char),
}

/// The mouse's point and the modifier keys as a hosted window's inputs left them (E24 M6 T8,
/// design-m6 §6.52: R1-6, R3-7): followed by each input before anything else reads it
/// ([`Hands::follow`]), whichever of its windows takes it, and handed to a hero screen it opens over
/// itself, as the original reads both with each press.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Hands {
    pub mouse: [i32; 2],
    shift: [bool; 2],
    ctrl: [bool; 2],
}

impl Hands {
    /// The mouse and the modifiers after `input`.
    pub(crate) const fn follow(&mut self, input: &Input) {
        let (key, down) = match *input {
            Input::Event(Event::Pointer(Some((x, y))) | Event::Click { at: (x, y), .. }, _) => {
                self.mouse = [x, y];
                return;
            }
            Input::Event(Event::Key(key), _) => (key, true),
            Input::Event(Event::KeyUp(key), _) => (key, false),
            Input::Event(..) | Input::Typed(_) => return,
        };
        match key {
            Key::LeftShift => self.shift[0] = down,
            Key::RightShift => self.shift[1] = down,
            Key::LeftCtrl => self.ctrl[0] = down,
            Key::RightCtrl => self.ctrl[1] = down,
            _ => {}
        }
    }

    /// Whether either Shift key is down.
    pub(crate) const fn shift(self) -> bool {
        self.shift[0] || self.shift[1]
    }

    /// Whether either Control key is down.
    pub(crate) const fn ctrl(self) -> bool {
        self.ctrl[0] || self.ctrl[1]
    }
}

/// The modifier keys [`Hands`] follows.
const MODIFIERS: [Key; 4] = [
    Key::LeftShift,
    Key::RightShift,
    Key::LeftCtrl,
    Key::RightCtrl,
];

/// How a hosted dialog closed (E27 design §4.3, the system options' ids): back to the map
/// (Return, 30722), Save's scenario screen next (Save, 106), or play ended to Load Game's menu
/// (Load, 102), the main menu (Main Menu, 108), the scenario begun again (Restart, 107: play's
/// [`crate::play::End::Restart`] with its setup) or the program's end (Quit, 105). A question a
/// button asks first (GENRLTXT 579, 68) is the dialog's own. Since E27 M5 T7 (decision 116, B2)
/// Save's screen that wrote the game closes [`Closed::Saved`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Closed {
    Return,
    Save,
    Load,
    MainMenu,
    Restart,
    Quit,
    /// The game saved (E27 M5 T7, decision 116, B2; *provisional*, the agent's name): back to the
    /// map, which draws itself whole and then shows this text, the host's words (GENRLTXT 351
    /// with the save's name, `game_save_dialog` 0x41835A), in its own box (style 1, the viewing
    /// player's colours: `h3_map_view::reach::Closing::told`), the map still under it.
    Saved(String),
    /// Save's screen over a server's game (E24 M8, design-m8 §8.63): the name confirmed, the game to
    /// be saved under it by its server; back to the map, whose box comes with the answer
    /// ([`Dialogs::keep`]).
    Saving(String),
}

/// A dialog play hosts over its map (E27 M5 T1b): a pass of play's run gives it the inputs
/// ([`Dialog::input`]), then its time ([`Dialog::tick`]); play draws the map's frame and the
/// dialog over it ([`Dialog::draw`]) whenever the map's frame or [`Dialog::changed`] says so,
/// until [`Dialog::closed`] tells how it closed (the inputs after its close are dropped).
pub trait Dialog {
    /// An input at the host's time `now` (ms, the window's clock).
    fn input(&mut self, input: &Input, now: u64);

    /// The pass's time at the host's `now` without an input (a press's frame, a popup's):
    /// nothing by default.
    fn tick(&mut self, _now: u64) {}

    /// Whether it waits for an answer of a server's host (E24 M8 T5a: the town screen's hall's
    /// offer asked): the host then ticks it soon, at least every [`POLL_MS`]. Not by default.
    fn waits(&self) -> bool {
        false
    }

    /// The host's millisecond (the window's clock, as `now`) of its next change by its own clock
    /// (E24 M7 T8b, K2: the town screen's frame step, a fade's step, the recruit dialog's cards):
    /// the host's wait for input ends there, so that its tick comes at it, not up to [`WAIT_MS`]
    /// later. None by default: it changes only at an input.
    fn due(&self) -> Option<u64> {
        None
    }

    /// Whether its drawing changed since it was last drawn.
    fn changed(&self) -> bool;

    /// The lines it tells play's report since it was last asked (E24 M6 T2b: a hosted window's
    /// moves and answers), taken. None by default.
    fn report(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Drawn over `screen`: the map's frame, 800 × 600 in the game's pixel format, the cursor
    /// not in it (play draws the arrow over the dialog).
    ///
    /// # Errors
    /// What it draws from does not load.
    fn draw(&mut self, screen: &mut Screen) -> Result<(), String>;

    /// Whether its edit takes typed text (the save's name, M5 T4): the window's text input on
    /// while it shows. Off by default.
    fn types(&self) -> bool {
        false
    }

    /// Whether a message box shows over it (E27 M5 T2b1: the system options' no-sound box, a
    /// question): the arrow the default cursor's then ([`arrow`]; the hardware cursor too since
    /// E27 M5 T3a). None by default.
    fn boxed(&self) -> bool {
        false
    }

    /// Whether the cursor hides while it shows (E27 M5 T2b2: an item's help popup over the
    /// system options, `popup_run_held` 0x602A40 hides it; the hardware cursor too since E27 M5
    /// T3a). Shown by default.
    fn hides_cursor(&self) -> bool {
        false
    }

    /// The samples its inputs started since it was last asked, by their WAVs' names (E27 M5
    /// T2b2: a press's `button.wav`), each played once by play as its own buttons' press
    /// (`Cue::Effect`). No default (E24 M7 T8b, the hand test of kit m7a: no map dialog played its
    /// buttons' press): each dialog states its own, a map dialog its model's (`h3_ui::press`).
    fn sounds(&mut self) -> Vec<String>;

    /// The window's focus lost (`on` false) or regained at the host's `now`, as the wait before
    /// told it (E24 M6 T9, design-m6 §6.62: a town's show waits for its sample). Nothing by default.
    fn focus(&mut self, _on: bool, _now: u64) {}

    /// The samples it cut since it was last asked, by their WAVs' names (E24 M7 T9: the town
    /// screen's Skeleton Transformer's conversions' at its close; E24 M6 T9, a build's whose wait ended
    /// before it, `wait_for_sample` 0x59A4C0): what is left of each ended
    /// (`Cue::EffectEnd`), before the ones started. None by default.
    fn ended(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Whether the cursor shows its busy frame (E24 M7 T3a: the town screen's load, `cradvntr.def`
    /// frame 1). The arrow by default.
    fn busy(&self) -> bool {
        false
    }

    /// The artifact held on the cursor (E24 M6 T3c2b2: the hero screen's, `mouse_set_cursor` with
    /// the artifact and type 4, `artifact.def`'s frame by its number, centred on the mouse), none
    /// while a box shows over it (the default cursor's then). None by default.
    fn artifact(&self) -> Option<u32> {
        None
    }

    /// The default cursor's frame it set (E24 M6 T5c2: the spell book's, `crdeflt.def` frame 1
    /// over an item and 0 elsewhere, `spell_book_proc`'s `SetCursor(frame, 0)` 0x59D712), shown
    /// while no box shows over it; none (the default): the arrow.
    fn cursor_frame(&self) -> Option<u32> {
        None
    }

    /// What its last input changed of the visiting hero in the map's status window while it stays
    /// open (E24 M6 T9, design-m6 §6.57: a hire's purchase), taken: shown at once under it. None
    /// by default (a window's changes show at its close).
    fn enlisted(&mut self) -> Option<Gain> {
        None
    }

    /// The music track it asks for since it was last asked (E24 M7 T3a: the town screen's
    /// faction's at each load), played as the map's `play_music` (`Cue::Music`). None by default.
    fn music(&mut self) -> Option<String> {
        None
    }

    /// The volumes' settings as it has them now, the music's and the effects' (0 to 9; E24 M8,
    /// design-m8 §8.53: the system options' bars, which the original applies at their press,
    /// `system_options_proc` 0x5B3466 and 0x5B3549). None by default.
    fn volumes(&self) -> Option<(u8, u8)> {
        None
    }

    /// How it closed; none while it shows.
    fn closed(&self) -> Option<Closed>;
}

/// A dialog as [`host`] takes it (E24 M6 T8, design-m6 §6.50): over play's session, which goes on
/// under it. A window over the map implements both parts beside its [`Dialog`]; the host's own
/// dialogs are wrapped (`crate::play`'s `Watched`).
pub(crate) trait Attended: Dialog {
    /// The session read at the host's `now` (`crate::window::Session::passed`): why the dialog
    /// closes now, none while it stays.
    ///
    /// # Errors
    /// The session's (the connection dropped, a frame that does not fold).
    fn passed(&mut self, now: u64) -> Result<Option<&'static str>, String>;

    /// What another player's machine tells over it at once (E24 M6 T9, [`over`]), with its box's
    /// words (`crate::leaving::over`); none for a window whose listener does not take it (the
    /// exchange screen's), which the map tells after its close.
    fn tells(&mut self, painter: &Painter<'_>) -> Option<Telling>;

    /// The box told over it closed: what it shows of the treasury drawn again (the town screen's
    /// resource bar, `town_network_gift_received` 0x5C66B0). Nothing by default.
    fn taken(&mut self) {}

    /// The map's chat as it leaves it, by the map's clock (E24 M6 T9: the exchange screen's, which
    /// shows and takes its lines meanwhile); none where the map's went on under it.
    fn chat_left(&self) -> Option<Vec<h3_map_view::clock::ChatLine>> {
        None
    }

    /// Closed with its cancel at the host's `now` by what the session told, `why` (a line of its
    /// report): whatever is over it gone too, nothing sent (the turn is over: no command of the
    /// viewer's is taken), what play keeps of it kept (the hero screen's combinations, the
    /// book's memory).
    fn shut(&mut self, why: &str, now: u64);
}

/// The session's part of a pass at the host's `now` (E24 M6 T8): read under `dialog`, which it
/// shuts where the session tells why, its error too (play then ends on it at the main loop's next
/// read). Nothing once the dialog closed: its own close first when both come in a pass.
pub(crate) fn attend(dialog: &mut dyn Attended, now: u64) {
    if dialog.closed().is_some() {
        return;
    }
    match dialog.passed(now) {
        Ok(None) => {}
        Ok(Some(why)) => dialog.shut(why, now),
        Err(why) => dialog.shut(&why, now),
    }
}

/// The host's dialogs lent to play (E27 M5 T1b, decision 79: the shell's): each opened over the
/// map when play asks for it, and the settings they set.
pub trait Dialogs {
    /// The settings as the host holds them: read at play's start and after each dialog closed.
    fn settings(&self) -> Settings;

    /// The settings read again where they are kept (E24 M8, design-m8 §8.53): a battle's combat
    /// options wrote their volumes there. Nothing by default: a host's that keeps none.
    fn read_again(&mut self) {}

    /// The system options (the System Options button, its hotkey; E27 design §4.1) opened over
    /// the map of the viewing player's `colour` (its colours, §4.1) at the host's `now` (ms), a
    /// server's game's where `online` (E24 M8 T8b: Load and Restart disabled).
    ///
    /// # Errors
    /// The dialog's files do not load: play goes on without it.
    fn system_options(
        &mut self,
        colour: u8,
        now: u64,
        online: bool,
    ) -> Result<Box<dyn Dialog + '_>, String>;

    /// Save's scenario screen (E27 design §3.6, §4.4; built at M5 T4) opened over the map after
    /// the system options closed with [`Closed::Save`]: `game` the game so far (its
    /// [`Game::played`] every command the session took: a load of it plays on from here), for
    /// the viewing player's `colour`, at the host's `now` (ms).
    ///
    /// # Errors
    /// The screen's files do not load: play goes on without it.
    fn save(&mut self, game: &Game, colour: u8, now: u64) -> Result<Box<dyn Dialog + '_>, String>;

    /// [`Dialogs::save`]'s screen over a server's game (E24 M8, design-m8 §8.63), which `humans`
    /// began: it closes with [`Closed::Saving`], the save the server's to make. None by default.
    ///
    /// # Errors
    /// As [`Dialogs::save`]'s; the host keeps no saves.
    fn save_online(
        &mut self,
        _humans: usize,
        _colour: u8,
        _now: u64,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        Err("the host keeps no saves".to_owned())
    }

    /// `save`, which the server made of the viewer's game: the one asked under the name last
    /// confirmed (`asked`), or the seat's automatic one, kept as its player's file.
    ///
    /// # Errors
    /// Why it is not kept: the file does not write; the host keeps no saves.
    fn keep(&mut self, _save: &Kept, _asked: bool) -> Result<Written, String> {
        Err("the host keeps no saves".to_owned())
    }
}

/// A server's game's save written to its player's file ([`Dialogs::keep`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Written {
    /// The box's text (GENRLTXT 351 with the save's name); none for an automatic one.
    pub text: Option<String>,
    /// The save of the same server whose file it took, its id and key: nobody has its key any more.
    pub dropped: Option<(String, String)>,
}

/// How a hosted dialog's run ended: how it closed (none: the unattended run's time spent), the
/// window closed (play quits), the mouse's last point on the frame (none: off the window), the
/// frames presented, what it showed in the map's status window meanwhile, each at the map's
/// millisecond ([`Dialog::enlisted`]; told the replay already, for the start kept), and the lines
/// of the boxes told over it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Run {
    pub closed: Option<Closed>,
    pub quit: bool,
    pub pointer: Option<[i32; 2]>,
    pub frames: usize,
    pub told: Vec<String>,
    pub enlisted: Vec<(u32, Gain)>,
}

/// What a pass's inputs did besides the dialog's own: the window closed, the arrow to draw
/// elsewhere, a whole redraw asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Taken {
    pub quit: bool,
    pub moved: bool,
    pub redraw: bool,
}

/// A wait's `events` with their `scans` and the characters `typed` among them (each with the
/// number of events before it, `h3_sdl::Window::typed`), in order (the shell's `merged`).
pub(crate) fn merged(
    events: Vec<Event>,
    scans: &[Option<KeyScan>],
    typed: &[(usize, char)],
) -> Vec<Input> {
    let mut given = Vec::with_capacity(events.len() + typed.len());
    let mut typed = typed.iter().copied().peekable();
    for (i, event) in events.into_iter().enumerate() {
        while let Some((_, c)) = typed.next_if(|&(at, _)| at <= i) {
            given.push(Input::Typed(c));
        }
        given.push(Input::Event(event, scans.get(i).copied().flatten()));
    }
    given.extend(typed.map(|(_, c)| Input::Typed(c)));
    given
}

/// `v` on a frame side of `size` pixels (the window's rule: a point off the frame its nearest).
fn clamp(v: i32, size: u32) -> i32 {
    v.clamp(0, i32::try_from(size).unwrap_or(i32::MAX).saturating_sub(1))
}

/// A pass's `inputs` given to `dialog` at the host's `now` (ms) over a frame of `frame` pixels:
/// the points on the frame (`mouse` kept: none once the pointer left the window), the window's
/// close and redraw play's; none after the dialog closed.
pub(crate) fn take(
    dialog: &mut dyn Dialog,
    inputs: Vec<Input>,
    now: u64,
    mouse: &mut Option<[i32; 2]>,
    frame: [u32; 2],
) -> Taken {
    let mut taken = Taken::default();
    let on = |(x, y): (i32, i32)| [clamp(x, frame[0]), clamp(y, frame[1])];
    for input in inputs {
        if dialog.closed().is_some() {
            break;
        }
        let input = match input {
            Input::Event(Event::Quit, _) => {
                taken.quit = true;
                break;
            }
            Input::Event(Event::Redraw, _) => {
                taken.redraw = true;
                continue;
            }
            Input::Event(Event::Pointer(p), scan) => {
                let at = p.map(on);
                taken.moved |= *mouse != at;
                *mouse = at;
                Input::Event(Event::Pointer(at.map(|[x, y]| (x, y))), scan)
            }
            Input::Event(Event::Click { down, at }, scan) => {
                let [x, y] = on(at);
                taken.moved |= *mouse != Some([x, y]);
                *mouse = Some([x, y]);
                Input::Event(Event::Click { down, at: (x, y) }, scan)
            }
            other => other,
        };
        dialog.input(&input, now);
    }
    taken
}

/// The host's mouse given to `dialog` as it opens, at the host's `now` (ms; E27 M5 T7, decision
/// 116, A3 and B4): its point as a move, the dialog's first input, so that a right press before
/// any move shows the help of the item under the mouse (the original reads the mouse wherever it
/// is); nothing with the mouse off the window.
pub(crate) fn give_mouse(dialog: &mut dyn Dialog, mouse: Option<[i32; 2]>, now: u64) {
    if let Some([x, y]) = mouse {
        dialog.input(&Input::Event(Event::Pointer(Some((x, y))), None), now);
    }
}

/// The modifier keys among those `held` in the window as `dialog` opens, given to it as pressed at
/// the host's `now` (ms) after the mouse ([`give_mouse`]; E24 M6 T8, design-m6 §6.52): their downs
/// went to the map, and the original reads them with each press.
pub(crate) fn give_modifiers(dialog: &mut dyn Dialog, held: &BTreeSet<Key>, now: u64) {
    for key in MODIFIERS.into_iter().filter(|key| held.contains(key)) {
        dialog.input(&Input::Event(Event::Key(key), None), now);
    }
}

/// What a frame of `dialog` that could not be drawn makes of it at the host's `now` (ms; E24 M6
/// T8, design-m6 §6.52): closed with its cancel, `why` a line of its report, how it closed. Play
/// goes on: a window's missing picture ended the whole of it (R2-1).
pub(crate) fn undrawn(dialog: &mut dyn Attended, why: &str, now: u64) -> Closed {
    dialog.shut(&format!("not drawn: {why}"), now);
    dialog.closed().unwrap_or(Closed::Return)
}

/// The arrow at `at` over a hosted dialog (E27 M5 T2b1, CLT-Q182 (b)): the adventure cursor's
/// (`system_options_open`'s `mouse_set_cursor(0, 1)` 0x41AC38: frame 0 of the type 1,
/// `cradvntr.def`; design §4.1's reading `(0, 0)` corrected, the recordings' arrow), the default
/// cursor's while a message box shows over the dialog (`boxed`: `message_box`'s
/// `mouse_set_cursor(0, 0)` 0x4F74AC, the old cursor back at the box's close; `opt-bars`' no-sound
/// box).
#[must_use]
pub(crate) const fn arrow(at: [i32; 2], boxed: bool) -> Cursor {
    Cursor {
        kind: if boxed { DEFAULT_CURSOR } else { CURSOR_TYPE },
        frame: 0,
        at,
        shown: true,
    }
}

/// The arrow of [`arrow`], or the adventure cursor's busy frame for a dialog that is `busy`
/// (E24 M7 T3a: the town screen's load), or the artifact `held` on the cursor (E24 M6 T3c2b2: the
/// hero screen's, the mouse manager's type 4), or the default cursor's frame `set` while no box
/// shows (E24 M6 T5c2: the spell book's).
fn pointer(at: [i32; 2], dialog: &dyn Dialog) -> Cursor {
    let (boxed, busy) = (dialog.boxed(), dialog.busy());
    if let Some(artifact) = dialog.artifact() {
        return Cursor {
            kind: ARTIFACT_CURSOR,
            frame: artifact,
            at,
            shown: true,
        };
    }
    if let Some(frame) = dialog.cursor_frame().filter(|_| !boxed) {
        return Cursor {
            kind: DEFAULT_CURSOR,
            frame,
            at,
            shown: true,
        };
    }
    let arrow = arrow(at, boxed);
    Cursor {
        frame: if busy && !boxed { 1 } else { 0 },
        ..arrow
    }
}

/// Where the arrow is drawn for the mouse at `at` in the profile `bugs` (E27 M5 T2b2): there, or
/// (the original's drawing bug, E17 design §9.9, 0x50CE04) its x rounded down to even, as the
/// map's own cursor (`h3_map_view::timeline::Rules::drawn_at`).
#[must_use]
pub(crate) const fn drawn_at([x, y]: [i32; 2], bugs: Bugs) -> [i32; 2] {
    match bugs {
        Bugs::Fixed => [x, y],
        Bugs::Original => [x & !1, y],
    }
}

/// The map's `change` drawn with `dialog` over it, the box told over that and `cursor` over all,
/// widened into `out`.
///
/// # Errors
/// The map's or the dialog's drawing fails.
fn compose(
    painter: &mut Painter<'_>,
    change: &Change,
    dialog: &mut Over<'_>,
    cursor: Option<Cursor>,
    out: &mut Vec<u32>,
) -> Result<(), String> {
    let hidden = Cursor {
        shown: false,
        ..change.cursor
    };
    let mut screen = painter.screen(&change.drawn, change.buttons, hidden)?;
    dialog.draw(&mut screen)?;
    if let Some(message) = dialog.message() {
        painter.box_onto(&mut screen, message)?;
    }
    if let Some(cursor) = cursor {
        painter.cursor_onto(&mut screen, cursor)?;
    }
    painter.widen(&screen, out);
    Ok(())
}

/// The run's sound (E27 M5 T2b2): given the replay, the map's millisecond, the cues to play
/// first (the dialog's samples) and the focus's changes since it was last given (MCL-Q91 (b)),
/// it follows the focus, plays the cues and the replay's cues up to that millisecond.
pub(crate) type Serve<'a> =
    dyn FnMut(&mut Replay, u32, Vec<Cue>, &[bool]) -> Result<(), String> + 'a;

/// The cues a pass's inputs started in `dialog`, taken: its samples (a button's press sample,
/// `h3_ui::press`) each an effect played once as play's own buttons' press (E27 M5 T2b2; every
/// map dialog's since E24 M7 T8b), at its own volume (E24 M7 T9: `Cue::effect`), what it cut of one
/// before them (`Dialog::ended`), then the music it asked for.
pub(crate) fn cues(dialog: &mut dyn Dialog) -> Vec<Cue> {
    let sounds = dialog.sounds();
    (dialog.ended().into_iter().map(Cue::EffectEnd))
        .chain(sounds.into_iter().map(Cue::effect))
        .chain(dialog.music().map(Cue::Music))
        .collect()
}

/// The cue that sets the volumes a dialog has `now` where they are not the ones the sound `had`
/// (E24 M8, design-m8 §8.53), which they are then; none without a change.
pub(crate) fn set_volumes(had: &mut Option<(u8, u8)>, now: Option<(u8, u8)>) -> Option<Cue> {
    if *had == now {
        return None;
    }
    *had = now;
    now.map(|(music, effects)| Cue::Volumes { music, effects })
}

/// The focus's `changes` of a wait followed from `focused` (the main loop's rule, E24 M3 T7's
/// review F4-8): each change that moves it told (`tell`), in order, a loss and a regain both.
pub(crate) fn follow_focus(changes: &[bool], focused: &mut bool, mut tell: impl FnMut(bool)) {
    for &on in changes {
        if on != *focused {
            tell(on);
            *focused = on;
        }
    }
}

/// What the run reads of the map: its painter, its replay (run on to the clock), its clock, the
/// frame's size, the hardware cursor as set when it shows the arrow (`crate::window::hardware`'s;
/// none: the arrow drawn) and the profile (where the drawn arrow is drawn).
pub(crate) struct Map<'m, 'p> {
    pub painter: &'m mut Painter<'p>,
    pub replay: &'m mut Replay,
    pub clock: &'m Clock,
    pub frame: [u32; 2],
    pub hardware: Option<&'m mut Option<([u32; 2], bool)>>,
    pub bugs: Bugs,
}

/// `dialog` hosted over the running map in `win` (E27 M5 T1b) until it closes, by itself or by
/// what the session under it tells ([`attend`]), the window is closed, or the window's clock reaches `stop_ns` (an unattended run's end): each pass the map
/// run to its clock (`sound` given the replay, the map's millisecond, the cues to play first and
/// the focus's changes of the wait before: the cues up to it played, the streams kept going, the
/// focus followed), the composite presented whole when the map's change, the dialog or the drawn
/// arrow changed, then the window's inputs given to the dialog and the samples they started
/// played (E27 M5 T2b2); the mouse starts at `mouse`. The last wait's focus changes may be left
/// untold: the caller follows [`Window::focused`] after the run (MCL-Q91 (b), *provisional*: the
/// original's `WM_ACTIVATEAPP` fades the music under its dialogs too).
///
/// A frame that cannot be drawn closes the dialog ([`undrawn`]).
///
/// # Errors
/// The map cannot be played on, a frame is not presented, or `sound` fails.
pub(crate) fn host(
    win: &mut Window,
    dialog: &mut dyn Attended,
    map: Map<'_, '_>,
    mut mouse: Option<[i32; 2]>,
    stop_ns: Option<u64>,
    sound: &mut Serve<'_>,
) -> Result<Run, String> {
    let Map {
        painter,
        replay,
        clock,
        frame,
        mut hardware,
        bugs,
    } = map;
    let unplayable = |(t, why)| format!("at {t} ms: {why}");
    let mut run = Run {
        closed: None,
        quit: false,
        pointer: mouse,
        frames: 0,
        told: Vec::new(),
        enlisted: Vec::new(),
    };
    let dialog = &mut Over::new(dialog);
    // The mouse's point the dialog's first input (E27 M5 T7, A3, B4).
    give_mouse(dialog, mouse, win.ticks_ns() / 1_000_000);
    give_modifiers(dialog, win.held(), win.ticks_ns() / 1_000_000);
    let mut xrgb = Vec::new();
    // The map's change shown and the next one's millisecond; a whole redraw asked.
    let (mut shown, mut next): (Option<u32>, Option<u32>) = (None, None);
    let mut again = true;
    // The focus's changes of the last wait, given to the sound at the next pass.
    let mut focus = Vec::new();
    // The volumes as the sound has them.
    let mut volumes = dialog.volumes();
    loop {
        let now = win.ticks_ns();
        if stop_ns.is_some_and(|s| now >= s) {
            break;
        }
        let ms = clock.ms(now);
        let change = replay.at(ms).map_err(unplayable)?;
        sound(replay, ms, Vec::new(), &focus)?;
        focus.clear();
        // The hardware cursor as the drawn arrow (E27 M5 T3a): the dialog's, the default cursor's
        // under a box, hidden under a popup; set again only when it changed.
        if let Some(set) = hardware.as_deref_mut() {
            let want = Cursor {
                shown: !dialog.hides_cursor(),
                ..pointer([0, 0], &*dialog)
            };
            crate::window::hardware(win, painter, set, Some(want))?;
        }
        let hardware_on = hardware.is_some();
        if again || shown != Some(change.t) || dialog.changed() {
            let cursor = mouse
                .filter(|_| !hardware_on && !dialog.hides_cursor())
                .map(|at| pointer(drawn_at(at, bugs), &*dialog));
            if let Err(why) = compose(painter, &change, dialog, cursor, &mut xrgb) {
                run.closed = Some(undrawn(dialog, &why, now / 1_000_000));
                break;
            }
            win.present_part(&xrgb, None)?;
            run.frames += 1;
            if shown != Some(change.t) {
                next = replay
                    .after(change.t, LOOK_AHEAD_MS)
                    .map_err(unplayable)?
                    .map(|c| c.t);
            }
            (shown, again) = (Some(change.t), false);
        }
        win.set_text_input(dialog.types());
        let due = (dialog.due()).map(|ms| ms.saturating_mul(1_000_000).saturating_sub(now));
        let timeout = wait_ms(next.and_then(|t| clock.until(now, t)), due, dialog.waits());
        let events = win.wait(timeout);
        let changes = win.focus_changes();
        focus.extend_from_slice(changes);
        for &on in changes {
            dialog.focus(on, win.ticks_ns() / 1_000_000);
        }
        let inputs = merged(events, win.scans(), win.typed());
        let host_ms = win.ticks_ns() / 1_000_000;
        let taken = take(dialog, inputs, host_ms, &mut mouse, frame);
        let mut pressed: Vec<Cue> = set_volumes(&mut volumes, dialog.volumes())
            .into_iter()
            .collect();
        pressed.extend(cues(dialog));
        if !pressed.is_empty() {
            sound(replay, clock.ms(win.ticks_ns()), pressed, &focus)?;
            focus.clear();
        }
        if taken.quit {
            run.quit = true;
            break;
        }
        again |= taken.redraw || (taken.moved && !hardware_on);
        dialog.tick(host_ms);
        if let Some(gain) = dialog.enlisted() {
            let at = clock.ms(win.ticks_ns());
            replay.enlist(at, gain);
            run.enlisted.push((at, gain));
        }
        dialog.tell(painter, host_ms, change.drawn.waiting)?;
        attend(dialog, host_ms);
        if let Some(closed) = dialog.closed() {
            run.closed = Some(closed);
            break;
        }
    }
    run.pointer = mouse;
    run.told = dialog.lines();
    Ok(run)
}

/// The host's wait for input, ms (E24 M7 T8b, K2): until the map's next change (`map`, ns from
/// now) or the dialog's own ([`Dialog::due`], `due` ns from now, rounded up: its tick comes at it
/// or after, never before), whichever comes first, at most [`WAIT_MS`] ([`POLL_MS`] while the
/// dialog `waits`).
pub(crate) fn wait_ms(map: Option<u64>, due: Option<u64>, waits: bool) -> u32 {
    let longest = if waits { POLL_MS } else { WAIT_MS };
    let ms = |ns: u64| u32::try_from(ns).unwrap_or(u32::MAX);
    let map = map.map_or(longest, |ns| ms(ns / 1_000_000));
    let due = due.map_or(longest, |ns| ms(ns.div_ceil(1_000_000)));
    map.min(due).min(longest)
}

#[cfg(test)]
mod tests;
