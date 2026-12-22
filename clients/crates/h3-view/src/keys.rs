//! The battle window's commands (E24 M3 T1b, *provisional*; the user, 2026-10-26: no key hard-coded
//! in the client), whose keys go through the common table (`h3_ui::keys`: the chords, a user's
//! file's `[battle]` table, the lookup). The window's own are both viewers' (`h3_ui::keys::Window`:
//! the function keys and Esc, the user at E24 M3 T0; pause, a frame on, restart and vsync with
//! Ctrl, the user at E17 M6 T4b2a, since the original's battle takes F5 to F8 alone); the battle's defaults are the original's
//! hotkeys, by where the battle takes them ([`Context`]): with nothing over it the log's arrows, the
//! Faerie Dragon's F, the stats dialog's T and the panel's buttons' letters; the spell book's
//! (`book::Key`), a message box's (`message::Key`), the stats dialog's, the combat options
//! dialog's (E17 M6 T4a), an aim's and the result window's while one is open; the chat edit's (E24
//! M8, design-m8 §8.55: Tab opens it, the others while a line is typed, F2 and F3 before the
//! window's). Esc quits only with nothing over the battle: over it, it is the book's close, the
//! box's Cancel, the stats or the options dialog's OK, the aim's give-up, the result window's OK
//! and the typed line's end.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::chat::ChatKey;
use h3_ui::keys::{self, Chord, Window};

use crate::{book, message, panel};

/// The battle window's table of keys.
pub type Keys = keys::Keys<Command>;

/// Where the battle takes a key: what is open over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    /// Nothing: the battle's own keys.
    Battle,
    /// Nothing, in the tactics phase (E17 M5 T4c2b): its panel's Next Creature and Start Combat,
    /// then the battle's own ([`Context::Battle`]: the window asks both; the base's Defend is
    /// disabled there and passes its Space on, `def_button_message` 0x4565AF).
    Tactics,
    /// The hero's spell book (E17 M5 T3a).
    Book,
    /// A message box (E17 M5 T4a), over the book too.
    Message,
    /// A stack's stats dialog (E17 M6 T2a2a).
    Stats,
    /// The combat options dialog (E17 M6 T4a).
    Options,
    /// A spell aimed (E17 M5 T3b).
    Aim,
    /// A line typed in the chat's edit (E24 M8): its keys alone.
    Chat,
    /// The battle's result window (E17 M5 T4b1), the battle over.
    Result,
}

impl Context {
    /// What takes the keys: the result window when it is open, else a message box, else a
    /// stack's stats dialog, else the combat options dialog, else the book, else an aim, else the
    /// chat's edit, else the battle.
    #[must_use]
    pub const fn of(
        result: bool,
        message: bool,
        (stats, options): (bool, bool),
        book: bool,
        (aim, chat): (bool, bool),
    ) -> Self {
        if result {
            Self::Result
        } else if message {
            Self::Message
        } else if stats {
            Self::Stats
        } else if options {
            Self::Options
        } else if book {
            Self::Book
        } else if aim {
            Self::Aim
        } else if chat {
            Self::Chat
        } else {
            Self::Battle
        }
    }
}

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Command {
    /// The chat edit's (E24 M8): Tab's over the battle, the others while a line is typed.
    Chat(ChatKey),
    /// The window's own.
    Window(Window),
    /// The log one line up (E17 M3 T6c-2).
    LogUp,
    /// The log one line down.
    LogDown,
    /// The Faerie Dragon's drawn spell aimed (E17 M5 T3b).
    DragonSpell,
    /// The acting stack's stats dialog opened (E17 M6 T2a2a).
    Stats,
    /// A panel button pressed while the key is down and clicked as it comes up (its id,
    /// `panel`'s: one of [`BUTTONS`]).
    Button(u16),
    /// The spell book's.
    Book(book::Key),
    /// A message box's.
    Message(message::Key),
    /// Creature Info's level cycled (0, 1, 2; E17 M6 T4b2a, design §12.14: the original's F5,
    /// case 63 of `battle_buttons`), the frame drawn again and the settings file written.
    ArmyInfo,
    /// The grid, the cursor shadow or the movement shadow toggled (E17 M6 T4c, design §12.16: the
    /// original's F6, F7 and F8, `battle_buttons` 0x47593F to 0x475BDE), the frame drawn again and
    /// the settings file written.
    Shades(crate::shades::Toggle),
    /// The stats dialog's OK pressed, the dialog closed as it is released.
    StatsOk,
    /// The combat options dialog's OK pressed, the dialog closed as it is released (E17 M6 T4a).
    OptionsOk,
    /// The aim given up.
    AimCancel,
    /// The result window's OK pressed (its id `result::OK`), the battle's screen left as it is
    /// released.
    ResultOk,
}

/// The panel's buttons with a hotkey, by id, with their names and the original's keys
/// (`battle_panel_base` 0x46B610, each button's +0x48: the scan codes 0x1F S, 0x13 R, 0x18 O,
/// 0x1E A, 0x2E C, 0x11 W, 0x20 D and 0x39 Space; a key down presses it, the key up clicks,
/// 0x45659F, 0x4564D6); the tactics phase's panel's two (0x46C050: Space and Enter, E17 M5
/// T4c2b).
pub const BUTTONS: [(u16, &str, &[&str]); 9] = [
    (panel::SURRENDER, "surrender", &["S"]),
    (panel::RETREAT, "retreat", &["R"]),
    (panel::OPTIONS, "options", &["O"]),
    (panel::AUTO_COMBAT, "auto-combat", &["A"]),
    (panel::SPELL_BOOK, "spell-book", &["C"]),
    (panel::WAIT, "wait", &["W"]),
    (panel::DEFEND, "defend", &["D", "Space"]),
    (panel::NEXT_CREATURE, "next-creature", &["Space"]),
    (panel::START_COMBAT, "start-combat", &["Return"]),
];

/// The book's keys with their names and the original's keys (`spell_book_proc` 0x59D1B4, by the
/// screens' scan codes).
const BOOK: [(book::Key, &str, &[&str]); 7] = [
    (book::Key::Close, "book-close", &["Escape", "Return"]),
    (book::Key::Adventure, "book-adventure", &["A"]),
    (book::Key::Combat, "book-combat", &["C"]),
    (book::Key::Previous, "book-previous", &["Left"]),
    (book::Key::Next, "book-next", &["Right"]),
    (book::Key::TabUp, "book-tab-up", &["Up"]),
    (book::Key::TabDown, "book-tab-down", &["Down"]),
];

/// A message box's keys with their names and the original's (its buttons' hotkeys,
/// `message_box_build` 0x4F6990).
const MESSAGE: [(message::Key, &str, &[&str]); 2] = [
    (message::Key::Ok, "box-ok", &["Return"]),
    (message::Key::Cancel, "box-cancel", &["Escape"]),
];

impl Command {
    /// Its name and its default keys.
    fn entry(self) -> (String, Vec<Chord>) {
        let plain = |keys: &[&str]| keys.iter().map(|k| Chord::new(false, k)).collect();
        let (name, keys): (String, Vec<Chord>) = match self {
            Self::Window(w) => (w.name().into(), Vec::from([w.chord()])),
            // The battle's own keys (0x4758FB: the scan codes 72 and 80).
            Self::LogUp => ("log-up".into(), plain(&["Up"])),
            Self::LogDown => ("log-down".into(), plain(&["Down"])),
            // 0x475C17.
            Self::DragonSpell => ("dragon-spell".into(), plain(&["F"])),
            // The key code 20 (0x475D07): the acting stack's dialog, outside the tactics phase.
            Self::Stats => ("stats".into(), plain(&["T"])),
            Self::ArmyInfo => ("army-info".into(), plain(&["F5"])),
            Self::Shades(toggle) => {
                let (name, key) = match toggle {
                    crate::shades::Toggle::Grid => ("grid", "F6"),
                    crate::shades::Toggle::Cursor => ("cursor-shadow", "F7"),
                    crate::shades::Toggle::Movement => ("movement-shadow", "F8"),
                };
                (name.into(), plain(&[key]))
            }
            Self::Button(id) => BUTTONS.iter().find(|&&(b, _, _)| b == id).map_or_else(
                || (format!("button-{id}"), Vec::new()),
                |&(_, name, keys)| (name.into(), plain(keys)),
            ),
            Self::Book(k) => BOOK
                .iter()
                .find(|&&(b, _, _)| b == k)
                .map(|&(_, name, keys)| (name.into(), plain(keys)))
                .unwrap_or_default(),
            Self::Message(k) => MESSAGE
                .iter()
                .find(|&&(m, _, _)| m == k)
                .map(|&(_, name, keys)| (name.into(), plain(keys)))
                .unwrap_or_default(),
            // Its iOKAY.def's hotkeys (0x5F6870).
            Self::StatsOk => ("stats-ok".into(), plain(&["Return", "Escape"])),
            // Its soretrn.def's hotkeys (the window manager's +0x38 = 30722; design §12.12).
            Self::OptionsOk => ("options-ok".into(), plain(&["Return", "Escape"])),
            // Escape (0x5A317A) or the right button (0x5A3184) in the aim's loop 0x5A3070.
            Self::AimCancel => ("aim-cancel".into(), plain(&["Escape", "RightButton"])),
            // `chat_edit_base_key` 0x554240, opened by the battle's own 0x472600.
            Self::Chat(k) => {
                let (name, key) = k.name_key();
                (name, plain(&[&key]))
            }
            // Enter and Escape, its OK's hotkeys (0x4715C3).
            Self::ResultOk => ("result-ok".into(), plain(&["Return", "Escape"])),
        };
        (name, keys)
    }
}

impl keys::Command for Command {
    type Context = Context;
    const TABLE: &'static str = "battle";

    /// Every command, in the table's order: the chat edit's (before the window's, which they come
    /// before while a line is typed: [`keys::Command::shadows`]), the window's own, the log's, the dragon's, the stats
    /// dialog's, the panel's buttons, the book's, the box's, the stats dialog's OK, the aim's,
    /// the result window's.
    fn all() -> Vec<Self> {
        let mut all: Vec<Self> = ChatKey::all().into_iter().map(Self::Chat).collect();
        all.extend(Window::ALL.map(Self::Window));
        all.extend([Self::LogUp, Self::LogDown, Self::DragonSpell, Self::Stats]);
        all.extend(BUTTONS.map(|(id, _, _)| Self::Button(id)));
        all.extend(BOOK.map(|(k, _, _)| Self::Book(k)));
        all.extend(MESSAGE.map(|(k, _, _)| Self::Message(k)));
        all.extend([
            Self::ArmyInfo,
            Self::Shades(crate::shades::Toggle::Grid),
            Self::Shades(crate::shades::Toggle::Cursor),
            Self::Shades(crate::shades::Toggle::Movement),
            Self::StatsOk,
            Self::OptionsOk,
            Self::AimCancel,
            Self::ResultOk,
        ]);
        all
    }

    /// Its name in a user's file: `pause`, `log-up`, `surrender`, `book-close`, `box-ok`, …
    fn name(self) -> String {
        self.entry().0
    }

    /// The window's own keys and the original's.
    fn defaults() -> Vec<(Self, Vec<Chord>)> {
        Self::all().into_iter().map(|c| (c, c.entry().1)).collect()
    }

    /// Everywhere the window's own that work whatever is open; with nothing over the battle quit,
    /// a frame on, restart, the log's, the dragon's, the stats dialog's and the buttons' (the
    /// tactics phase's panel's two in its own context); the book's, the box's, the stats
    /// dialog's OK, the aim's and the result window's in theirs.
    fn context(self) -> Option<Context> {
        match self {
            Self::Window(w) if w.everywhere() => None,
            Self::Button(panel::NEXT_CREATURE | panel::START_COMBAT) => Some(Context::Tactics),
            Self::Window(_)
            | Self::LogUp
            | Self::LogDown
            | Self::DragonSpell
            | Self::Stats
            | Self::ArmyInfo
            | Self::Shades(_)
            | Self::Button(_)
            | Self::Chat(ChatKey::Open) => Some(Context::Battle),
            Self::Chat(_) => Some(Context::Chat),
            Self::Book(_) => Some(Context::Book),
            Self::Message(_) => Some(Context::Message),
            Self::StatsOk => Some(Context::Stats),
            Self::OptionsOk => Some(Context::Options),
            Self::AimCancel => Some(Context::Aim),
            Self::ResultOk => Some(Context::Result),
        }
    }

    /// The chat edit's keys come before the window's own (as the map's: F1 to F8 whisper).
    fn shadows(context: Context) -> bool {
        context == Context::Chat
    }
}

#[cfg(test)]
mod tests;
