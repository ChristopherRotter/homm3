//! The system options (E27 M5 T2b1; `docs/epics/E27-design.md` §4.1, §4.2, §4.5, §4.7): the
//! dialog the adventure screen's System Options button and its key O open over play's map, in
//! the viewing player's colours (`system_options_create` 0x5B1790, run modal by
//! `system_options_run` 0x5B30B0). Its items are the layout's (`[system_options]`); [`Open`] is
//! the dialog on the screen: the fill of every item from the [`Settings`] (the constructor's
//! states, 0x5B2C7B on), the clicks as `system_options_proc` 0x5B3140 takes them, until Return's
//! click (or its key Escape) or Save's closes it.
//!
//! - **The clicks** (the switch at 0x5B328C): a bar sets its column's volume, a row's button its
//!   setting (the row's buttons enabled again, the new one disabled: frame 2, the chosen look), a
//!   box toggles its option; each marks the dialog changed (+0x60: the settings are saved as it
//!   closes) and fills it again. Return and Save close it with their ids; Load, Main Menu, Quit
//!   and Restart ask their questions first ([`Did::asked`]; the box the host's, E27 M5 T3a:
//!   [`Texts::question`], GENRLTXT 579 for the first three, 68 for Restart, CLT-Q98).
//! - **The input** is the shared one (`h3_ui::input`, decision 20): the DEF buttons' own loop, the
//!   boxes and bars clicked at a left release over them, in the original's profile wherever the
//!   mouse is (CLT-Q102, the combat options' oddity 2); a hotkey's key down presses its button,
//!   its key up clicks it.
//! - **The no-sound box** (GENRLTXT 151): a bar clicked at its column's volume 0 without the
//!   audio device opens it in the original's profile and changes nothing (0x5B3315; the combat
//!   options' guard); the client's profile never refuses a bar (CLT-Q44 (c), CLT-Q102).
//! - **The settings** are the registry's values the dialog shows and sets (§4.5), kept in the
//!   client's settings file beside the combat options' ([`Settings::read`], [`Settings::write`]:
//!   *provisional*, the agent's call of M1's review list): the volumes and Animate SpellBook are
//!   the combat options' own values (`[battle]`, one set of the registry's values), the others a
//!   `[system]` table of the registry's value names in snake case, Autosave among them with no
//!   item (§4.5).
//!
//! - **The right press** (E27 M5 T2b2, §4.2): over a button, a bar (a hidden one too), a row's
//!   button (the chosen one too) or a box, a popup of style 4 with its `Help.txt` right-click text
//!   (`system_options_help` 0x6A7580: 320 to 325 for Main Menu, Load, Save, Restart, Quit and
//!   Return, 326 + (id − 201) for 201 to 242; [`help_key`]), the host's while the right button is
//!   held; none over the title or a box's name, nor while the mouse holds a DEF button (its own
//!   loop drops the right press: [`Open::help_at`]).
//! - **The press samples** ([`Did::button_sound`], [`Did::box_sound`]): the host plays them.
//!
//! - **A network game's** ([`Open::online`], E24 M8 T8b): Load and Restart disabled on every
//!   machine (`system_options_create` 0x5B1790); Quick Combat's message is play's.
//!
//! Not built here (*provisional*, §4.7): the tutorial's disabled boxes (CLT-Q84).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_ui::input::{self, Input};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::{Dialog, Shown, State};
use serde::Deserialize;

use crate::message::{MessageBox, OK};
use crate::options;

/// The background (`SysOpBck.pcx`), in the viewing player's colours.
pub const BACKGROUND: u16 = 200;
/// Load Game (`soload.def`; its key L): its question first (M5 T3).
pub const LOAD: u16 = 102;
/// Quit (`soquit.def`; its key Q): its question first (M5 T3).
pub const QUIT: u16 = 105;
/// Save Game (`sosave.def`; its key S): closes the dialog, Save's scenario screen next.
pub const SAVE: u16 = 106;
/// Restart Scenario (`sorstrt.def`; its key R): its question first (M5 T3, CLT-Q98).
pub const RESTART: u16 = 107;
/// Main Menu (`somain.def`; its key M): its question first (M5 T3).
pub const MAIN_MENU: u16 = 108;
/// Return to Game (`soretrn.def`; its key Escape): closes the dialog.
pub const RETURN: u16 = OK;
/// The first music bar (volume 0); the next nine follow (202 to 210).
pub const MUSIC: u16 = 201;
/// The first effects bar (volume 0); the next nine follow (212 to 220).
pub const EFFECTS: u16 = 211;
/// Hero Speed's first button (Walk Speed 1); speeds 2 to 4 follow (225 to 227).
pub const HERO_SPEEDS: u16 = 224;
/// Enemy Speed's first button (Computer Walk Speed 2); speeds 3 to 5 follow (229 to 231).
pub const ENEMY_SPEEDS: u16 = 228;
/// Map Scroll Speed's first button (Window Scroll Speed 0); 1 and 2 follow (233, 234).
pub const SCROLL_SPEEDS: u16 = 232;
/// Video Quality's Low (Bink Video 0).
pub const LOW: u16 = 239;
/// Video Quality's High (Bink Video 1).
pub const HIGH: u16 = 240;
/// The boxes from the top: Show Route, Move Reminder, Quick Combat, Video Subtitles, Town
/// Outlines, Animate SpellBook.
pub const BOXES: [u16; 6] = [235, 236, 237, 238, 241, 242];
/// The first text: the client's own ids, 250 to 262, in the layout's order (the executable's
/// are all −1).
pub const TEXTS: u16 = 250;

/// A column's bars.
const BARS: u16 = 10;

/// The texts' keys, in the layout's order from [`TEXTS`]: the title (GENRLTXT 569), the rows'
/// names (570 to 572, 21, 395, 396), the boxes' names (573 to 578).
const TEXT_KEYS: [&str; 13] = [
    "shell.system.title",
    "shell.system.hero-speed",
    "shell.system.enemy-speed",
    "shell.system.scroll-speed",
    "shell.system.video-quality",
    "shell.system.music",
    "shell.system.effects",
    "shell.system.route",
    "shell.system.reminder",
    "shell.system.quick-combat",
    "shell.system.subtitles",
    "shell.system.outlines",
    "shell.system.spell-book",
];

/// The no-sound box's text's key (GENRLTXT 151).
pub const NO_SOUND: &str = "shell.system.no-sound";

/// The question of Load, Main Menu and Quit (GENRLTXT 579, style 2; E27 M5 T3a).
pub const QUESTION: &str = "shell.system.question";

/// Restart's question (GENRLTXT 68, style 2; E27 M5 T3a, CLT-Q98).
pub const RESTART_QUESTION: &str = "shell.system.restart-question";

/// The help keys' names of the six buttons (`Help.txt` 320 to 325, in that order: Main Menu, Load,
/// Save, Restart, Quit, Return).
const BUTTON_HELP: [(u16, &str); 6] = [
    (MAIN_MENU, "main-menu"),
    (LOAD, "load"),
    (SAVE, "save"),
    (RESTART, "restart"),
    (QUIT, "quit"),
    (RETURN, "return"),
];

/// The help keys' names of the boxes and the two qualities, 235 to 242 (`Help.txt` 360 to 367).
const ITEM_HELP: [&str; 8] = [
    "route",
    "reminder",
    "quick-combat",
    "subtitles",
    "low",
    "high",
    "outlines",
    "spell-book",
];

/// The key of the help the right button shows over item `id` (`system_options_help` 0x6A7580's
/// right-click field: `Help.txt` 320 to 325 for the six buttons, 326 + (id − 201) for an id 201 to
/// 242, §4.2): a button, a bar (hidden ones too), a row's button (the chosen one too), a box; none
/// over the background, the texts, and 221 to 223 (`Help.txt` 346 to 348: no item).
#[must_use]
pub fn help_key(id: u16) -> Option<String> {
    let name = match id {
        MUSIC..=210 => format!("music-{}", id - MUSIC),
        EFFECTS..=220 => format!("effects-{}", id - EFFECTS),
        HERO_SPEEDS..=227 => format!("hero-{}", id - HERO_SPEEDS + 1),
        ENEMY_SPEEDS..=231 => format!("enemy-{}", id - ENEMY_SPEEDS + 2),
        SCROLL_SPEEDS..=234 => format!("scroll-{}", id - SCROLL_SPEEDS),
        235..=242 => String::from(ITEM_HELP[usize::from(id - 235)]),
        _ => String::from(BUTTON_HELP.iter().find(|&&(b, _)| b == id)?.1),
    };
    Some(format!("shell.system.help.{name}"))
}

/// Every item with a help, in the help's order (`Help.txt` 320 to 367 but 346 to 348).
fn helped() -> impl Iterator<Item = u16> {
    let ids = BUTTON_HELP.iter().map(|&(id, _)| id);
    ids.chain(MUSIC..=220).chain(HERO_SPEEDS..=242)
}

/// The dialog's words, resolved once from a catalogue: its texts by id and the no-sound box's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    labels: BTreeMap<u16, String>,
    /// The no-sound box's (GENRLTXT 151).
    pub no_sound: String,
    /// Load's, Main Menu's and Quit's question (GENRLTXT 579), and Restart's (68).
    questions: [String; 2],
    /// Each item's help ([`help_key`]), by id.
    help: BTreeMap<u16, String>,
}

impl Texts {
    /// The texts of `catalogue`.
    #[must_use]
    pub fn new(catalogue: &Catalogue) -> Self {
        Self {
            labels: (TEXTS..)
                .zip(TEXT_KEYS)
                .map(|(id, key)| (id, catalogue.text(key, &Args::new())))
                .collect(),
            no_sound: catalogue.text(NO_SOUND, &Args::new()),
            questions: [QUESTION, RESTART_QUESTION].map(|key| catalogue.text(key, &Args::new())),
            help: helped()
                .flat_map(|id| help_key(id).map(|key| (id, catalogue.text(&key, &Args::new()))))
                .collect(),
        }
    }

    /// Item `id`'s help ([`help_key`]); none for an item without one.
    #[must_use]
    pub fn help(&self, id: u16) -> Option<&str> {
        self.help.get(&id).map(String::as_str)
    }

    /// The question button `id` asks ([`Did::asked`]; `system_options_proc`'s and
    /// `system_options_open`'s, §4.2, §4.3): GENRLTXT 579 for Load, Main Menu and Quit, 68 for
    /// Restart; none for another item.
    #[must_use]
    pub fn question(&self, id: u16) -> Option<&str> {
        match id {
            LOAD | MAIN_MENU | QUIT => Some(&self.questions[0]),
            RESTART => Some(&self.questions[1]),
            _ => None,
        }
    }
}

/// The dialog's layout (the shell's layout's `[system_options]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SystemLayout {
    /// The press sample (`button.wav`: `button_sample` 0x694DA4).
    pub sound: String,
    /// The dialog at (159, 56) with its shadow, its items in the constructor's order (from its
    /// corner).
    pub dialog: Dialog,
}

/// The settings the dialog shows and sets (§4.5: `settings_names` 0x63FF74, the original's
/// globals), Autosave with them (no item).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Walk Speed (0x69875C): 1 to 4.
    pub walk_speed: u8,
    /// Computer Walk Speed (0x698758): 2 to 5, 5 the enemy's moves not shown (Blackout Computer).
    pub computer_walk_speed: u8,
    /// Window Scroll Speed (0x69878C): 0 to 2.
    pub scroll_speed: u8,
    /// Music Volume (0x698760): 0 to 9 (the combat options' too).
    pub music: u8,
    /// Sound Volume, the effects' (0x698764): 0 to 9 (the combat options' too).
    pub effects: u8,
    /// Show Route (0x698774).
    pub show_route: bool,
    /// Move Reminder (0x698778).
    pub move_reminder: bool,
    /// Quick Combat (0x69877C).
    pub quick_combat: bool,
    /// Video Subtitles (0x698780).
    pub subtitles: bool,
    /// Town Outlines (0x698784).
    pub town_outlines: bool,
    /// Animate SpellBook (0x698788; the combat options' too).
    pub spell_book: bool,
    /// Bink Video (0x6987A8): High, else Low.
    pub bink_video: bool,
    /// Autosave (0x698770; no item here: `next_player_turn` reads it).
    pub autosave: bool,
}

/// The settings file's names of the `[system]` table's settings (the registry's value names in
/// snake case), in the order [`Settings::write`] writes them.
const NAMES: [&str; 11] = [
    "walk_speed",
    "computer_walk_speed",
    "blackout_computer",
    "window_scroll_speed",
    "show_route",
    "move_reminder",
    "quick_combat",
    "video_subtitles",
    "town_outlines",
    "bink_video",
    "autosave",
];

/// The settings file's tables these settings own.
const TABLES: [&str; 2] = ["battle", "system"];

impl Settings {
    /// A first run's (`settings_first_run`, §4.5): Walk Speed 2, Computer Walk Speed 3, Window
    /// Scroll Speed 1, the volumes 5, Quick Combat off and every other flag on (Bink Video High
    /// until the player sets Low, CLT-Q85).
    pub const FIRST_RUN: Self = Self {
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
        autosave: true,
    };

    /// The `[system]` table's settings from the values read, by their names in the file
    /// ([`NAMES`]; a value not read is 0), put into their ranges as `settings_check` 0x50B260
    /// does (§4.5): Walk Speed 1 to 4, else 2; Computer Walk Speed 2 to 5, else 3; Window Scroll
    /// Speed 0 to 2, else 1; the flags their low bit. The volumes and the spell book's animation
    /// are `battle`'s (the combat options' values). Blackout Computer is read as Computer Walk
    /// Speed 5 says (the dialog sets both so; *provisional*: a file whose two disagree takes the
    /// speed's).
    #[must_use]
    pub fn check(value: impl Fn(&str) -> i64, battle: &options::Settings) -> Self {
        let flag = |name: &str| value(name) & 1 == 1;
        let ranged = |name: &str, range: core::ops::RangeInclusive<i64>, otherwise: u8| {
            u8::try_from(value(name))
                .ok()
                .filter(|&v| range.contains(&i64::from(v)))
                .unwrap_or(otherwise)
        };
        Self {
            walk_speed: ranged(NAMES[0], 1..=4, 2),
            computer_walk_speed: ranged(NAMES[1], 2..=5, 3),
            scroll_speed: ranged(NAMES[3], 0..=2, 1),
            music: battle.music,
            effects: battle.effects,
            show_route: flag(NAMES[4]),
            move_reminder: flag(NAMES[5]),
            quick_combat: flag(NAMES[6]),
            subtitles: flag(NAMES[7]),
            town_outlines: flag(NAMES[8]),
            spell_book: battle.spell_book,
            bink_video: flag(NAMES[9]),
            autosave: flag(NAMES[10]),
        }
    }

    /// The settings a settings file's text holds (*provisional*): the combat options' `[battle]`
    /// table for the volumes and the spell book's animation (`options::Settings::read`: a first
    /// run's without it), the `[system]` table for the rest: without it a first run's
    /// ([`Settings::FIRST_RUN`]), else its values checked ([`Settings::check`]). A name it does
    /// not know or a value that is not an integer is left out as the registry's missing value,
    /// each told in a line beside the settings (as `battle`'s).
    ///
    /// # Errors
    /// Not TOML, `battle` or `system` not a table.
    pub fn read(text: Option<&str>) -> Result<(Self, Vec<String>), String> {
        let file = text
            .map(toml::from_str::<toml::Table>)
            .transpose()
            .map_err(|e| e.to_string())?;
        let (battle, mut notes) = options::Settings::read(text)?;
        let shared = |s: Self| Self {
            music: battle.music,
            effects: battle.effects,
            spell_book: battle.spell_book,
            ..s
        };
        let Some(table) = file.as_ref().and_then(|f| f.get("system")) else {
            return Ok((shared(Self::FIRST_RUN), notes));
        };
        let table = table
            .as_table()
            .ok_or_else(|| String::from("`system` is not a table"))?;
        let mut values = BTreeMap::new();
        for (name, value) in table {
            if !NAMES.contains(&name.as_str()) {
                notes.push(format!("system: no setting `{name}`, left out"));
                continue;
            }
            let Some(v) = value.as_integer() else {
                notes.push(format!("system.{name}: not an integer, taken as missing"));
                continue;
            };
            values.insert(name.as_str(), v);
        }
        let settings = Self::check(|name| values.get(name).copied().unwrap_or(0), &battle);
        Ok((settings, notes))
    }

    /// The settings file's new text (`settings_write` 0x50BE10: every setting; *provisional*) over
    /// the file's text `text` (none: no file yet): its `[battle]` table with the volumes and the
    /// spell book's animation set (the effects' last copy too, as the effects bars set both; the
    /// reader copies each volume into its last copy anyway), then the `[system]` table (flags as 0 or 1; Blackout
    /// Computer 1 at Computer Walk Speed 5), then the file's other tables as they were. A file
    /// that does not read gives way to a first run's combat options.
    #[must_use]
    pub fn write(&self, text: Option<&str>) -> String {
        let mut battle = options::Settings::read(text)
            .map_or(options::Settings::FIRST_RUN, |(battle, _)| battle);
        battle.music = self.music;
        battle.effects = self.effects;
        battle.last_effects = self.effects;
        battle.spell_book = self.spell_book;
        let values: [u8; 11] = [
            self.walk_speed,
            self.computer_walk_speed,
            u8::from(self.computer_walk_speed == 5),
            self.scroll_speed,
            u8::from(self.show_route),
            u8::from(self.move_reminder),
            u8::from(self.quick_combat),
            u8::from(self.subtitles),
            u8::from(self.town_outlines),
            u8::from(self.bink_video),
            u8::from(self.autosave),
        ];
        let mut out = battle.write();
        out.push_str(
            "\n# The system options' (the game's own dialog; E27 M5 T2b1): the original's registry values,\n\
             # written as the dialog closes after a change; the volumes and the spell book's\n\
             # animation are [battle]'s.\n[system]\n",
        );
        for (name, value) in NAMES.iter().zip(values) {
            out.push_str(&format!("{name} = {value}\n"));
        }
        out.push_str(&options::others(text, &TABLES));
        out
    }
}

/// What an input did to the open dialog.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Did {
    /// The dialog changed: draw it again.
    pub changed: bool,
    /// A DEF button's own press sample (`button_press` 0x456860).
    pub button_sound: bool,
    /// The procedure's press sample (a left press on a box: `button_sample`, volume 0x40).
    pub box_sound: bool,
    /// A bar clicked at its column's volume 0 without the audio device, in the original's
    /// profile: GENRLTXT 151 in an OK box, nothing changed (CLT-Q44 (c): never in the client's).
    pub no_sound: bool,
    /// Load, Main Menu, Quit or Restart clicked: its question ([`Texts::question`], the host's
    /// box; E27 M5 T3a).
    pub asked: Option<u16>,
    /// The dialog closed by Return's or Save's click, with its id.
    pub closed: Option<u16>,
}

/// The dialog on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The settings as its clicks left them.
    pub settings: Settings,
    /// The dialog and what its items show.
    pub window: MessageBox,
    /// Anything changed (+0x60: every handled click of a bar, a row's button or a box): the
    /// settings are saved as it closes (`system_options_run`).
    pub changed: bool,
    /// The background's player.
    player: u8,
    /// The texts, filled once.
    texts: BTreeMap<u16, String>,
    /// The client's audio device opened (the sound manager's digital driver, +0x3C).
    audio: bool,
    /// The profile: the client's fixes or the original's oddities.
    bugs: Bugs,
    /// What the mouse or a key holds (the shared input, decision 20).
    input: Input,
    /// A network game's ([`Open::online`]).
    online: bool,
}

impl Open {
    /// The dialog of `layout` showing `settings`, its background in `player`'s colours, its words
    /// `texts`; `audio`: the client's audio device opened; `bugs` the profile.
    #[must_use]
    pub fn new(
        layout: &SystemLayout,
        texts: &Texts,
        settings: Settings,
        (player, audio, bugs): (u8, bool, Bugs),
    ) -> Self {
        let texts = texts.labels.clone();
        let mut open = Self {
            settings,
            window: MessageBox {
                dialog: layout.dialog.clone().expanded(),
                shown: Shown::default(),
            },
            changed: false,
            player,
            texts,
            audio,
            bugs,
            input: Input::new(bugs),
            online: false,
        };
        open.fill();
        open
    }

    /// The dialog of a network game where `online` (E24 M8 T8b, design-m8 §8.49): its game is
    /// loaded from the Multiplayer screens and never begun again, so Load and Restart are
    /// disabled (no press, no hotkey).
    #[must_use]
    pub fn online(mut self, online: bool) -> Self {
        self.online = online;
        self.fill();
        self
    }

    /// Every item from the settings (the constructor's states, and each handled click's set
    /// again): each row's chosen button disabled (its frame 2), each box its option's frame (0
    /// off, 1 on), each column's bar at its volume alone shown with its frame the volume.
    fn fill(&mut self) {
        let s = self.settings;
        let mut shown = Shown {
            players: [(BACKGROUND, self.player)].into(),
            texts: self.texts.clone(),
            ..Shown::default()
        };
        // Each row: its first button, its count and the setting of the first, the setting chosen.
        let rows: [(u16, u16, u8, u8); 4] = [
            (HERO_SPEEDS, 4, 1, s.walk_speed),
            (ENEMY_SPEEDS, 4, 2, s.computer_walk_speed),
            (SCROLL_SPEEDS, 3, 0, s.scroll_speed),
            (LOW, 2, 0, u8::from(s.bink_video)),
        ];
        for (first, count, least, chosen) in rows {
            for k in 0..count {
                let disabled = u16::from(chosen) == k + u16::from(least);
                shown.states.insert(
                    first + k,
                    State {
                        disabled,
                        ..State::default()
                    },
                );
            }
        }
        for id in [LOAD, RESTART] {
            let disabled = self.online;
            let state = State {
                disabled,
                ..State::default()
            };
            shown.states.extend(disabled.then_some((id, state)));
        }
        let boxes = [
            s.show_route,
            s.move_reminder,
            s.quick_combat,
            s.subtitles,
            s.town_outlines,
            s.spell_book,
        ];
        for (id, on) in BOXES.into_iter().zip(boxes) {
            shown.frames.insert(id, u32::from(on));
        }
        for (first, volume) in [(MUSIC, s.music), (EFFECTS, s.effects)] {
            for k in 0..BARS {
                let id = first + k;
                if k == u16::from(volume) {
                    shown.frames.insert(id, u32::from(k));
                } else {
                    shown.states.insert(
                        id,
                        State {
                            hidden: true,
                            ..State::default()
                        },
                    );
                }
            }
        }
        self.window.shown = shown;
    }

    /// The left button pressed at `point`: a DEF button there goes down (not a row's chosen one,
    /// disabled) with its own press sample; a bar or a box is held, unchanged, a box's press
    /// sounding (the procedure's sample, 0x5B3140).
    pub fn press(&mut self, point: [i32; 2]) -> Did {
        let did = (self.input).press(&self.window.dialog, &mut self.window.shown, point);
        Did {
            box_sound: did.pressed.is_some_and(|id| BOXES.contains(&id)),
            ..drawn(did)
        }
    }

    /// The mouse moved to `point`: the DEF button it holds follows it on or off (pressed again
    /// with its sample as it comes back); the bar or box it holds notes whether the mouse is over
    /// it.
    pub fn moved(&mut self, point: [i32; 2]) -> Did {
        drawn((self.input).moved(&self.window.dialog, &mut self.window.shown, point))
    }

    /// The left button released: the DEF button held clicks when the mouse is still over it,
    /// else goes up; the bar or box held clicks when the mouse is over it, in the original's
    /// profile wherever the mouse is (CLT-Q102).
    pub fn release(&mut self) -> Did {
        let did = self.input.release(&mut self.window.shown);
        self.clicked(did)
    }

    /// The right button released: it ends a DEF button's hold by the mouse as the left's release
    /// does (CLT-Q72 (a)), clicking it when the mouse is over it.
    pub fn right_release(&mut self) -> Did {
        let did = self.input.right_release(&mut self.window.shown);
        self.clicked(did)
    }

    /// A hotkey's key down (`by` the key whose release clicks): button `id` goes down with its
    /// press sample; a disabled one takes none (a row's chosen button).
    pub fn key(&mut self, id: u16, by: &str) -> Did {
        if self.window.shown.state(id).disabled {
            return Did::default();
        }
        drawn(self.input.key(&mut self.window.shown, id, by))
    }

    /// A key up: the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Did {
        let did = self.input.key_up(&mut self.window.shown, by);
        self.clicked(did)
    }

    /// The item whose help the right button pressed at `point` shows ([`help_key`]): a DEF
    /// button or a DEF picture with a help, whatever its state; none while the mouse holds a DEF
    /// button, whose own loop drops the right press (`def_button_message` 0x456338 to 0x45641C,
    /// as the combat options').
    #[must_use]
    pub fn help_at(&self, point: [i32; 2]) -> Option<u16> {
        let id = self.input.help_at(&self.window.dialog, point)?;
        help_key(id).map(|_| id)
    }

    /// Lets what the mouse (`by` none) or the key `by` holds go without its click (a box opened
    /// over the dialog took the release, or the right button's help popup did: `popup_run_held`
    /// 0x602A40 takes a left release as its end and drops a key's; the original keeps a box's or
    /// a bar's press, the client lets it go, as the combat options do, E17 M6 T7b, R4-2).
    pub fn let_go(&mut self, by: Option<&str>) -> Did {
        drawn(self.input.let_go(&mut self.window.shown, by))
    }

    /// The shared input's release or key up: its click handled ([`Self::click`]), else what it
    /// drew.
    fn clicked(&mut self, did: input::Did) -> Did {
        match did.clicked {
            Some(id) => {
                let mut clicked = self.click(id);
                clicked.changed |= did.changed;
                clicked
            }
            None => drawn(did),
        }
    }

    /// Item `id` clicked (0x200/0xD, the switch at 0x5B328C, §4.2): Return and Save close; Load,
    /// Main Menu, Quit and Restart ask; a bar sets its column's volume (or, in the original's
    /// profile at the column's volume 0 without the audio device, the no-sound box and nothing
    /// else); a row's button its setting; a box toggles its option. Each of the last three marks
    /// the dialog changed and fills it again.
    fn click(&mut self, id: u16) -> Did {
        let s = &mut self.settings;
        let at = |first: u16| u8::try_from(id - first).unwrap_or(0);
        match id {
            RETURN | SAVE => {
                return Did {
                    changed: true,
                    closed: Some(id),
                    ..Did::default()
                };
            }
            LOAD | MAIN_MENU | QUIT | RESTART => {
                return Did {
                    asked: Some(id),
                    ..Did::default()
                };
            }
            MUSIC..=210 | EFFECTS..=220 => {
                let music = id < EFFECTS;
                let volume = if music { s.music } else { s.effects };
                if volume == 0 && !self.audio && self.bugs == Bugs::Original {
                    return Did {
                        no_sound: true,
                        ..Did::default()
                    };
                }
                if music {
                    s.music = at(MUSIC);
                } else {
                    s.effects = at(EFFECTS);
                }
            }
            HERO_SPEEDS..=227 => s.walk_speed = at(HERO_SPEEDS) + 1,
            ENEMY_SPEEDS..=231 => s.computer_walk_speed = at(ENEMY_SPEEDS) + 2,
            SCROLL_SPEEDS..=234 => s.scroll_speed = at(SCROLL_SPEEDS),
            LOW | HIGH => s.bink_video = id == HIGH,
            235 => s.show_route = !s.show_route,
            236 => s.move_reminder = !s.move_reminder,
            237 => s.quick_combat = !s.quick_combat,
            238 => s.subtitles = !s.subtitles,
            241 => s.town_outlines = !s.town_outlines,
            242 => s.spell_book = !s.spell_book,
            _ => return Did::default(),
        }
        self.changed = true;
        self.fill();
        Did {
            changed: true,
            ..Did::default()
        }
    }
}

/// What the shared input drew and sounded, the dialog's own fields clear.
const fn drawn(did: input::Did) -> Did {
    Did {
        changed: did.changed,
        button_sound: did.button_sound,
        box_sound: false,
        no_sound: false,
        asked: None,
        closed: None,
    }
}

#[cfg(test)]
mod tests;
