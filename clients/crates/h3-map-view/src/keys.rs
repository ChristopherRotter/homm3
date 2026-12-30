//! The map window's commands (E24 M2 T4a, *provisional*; the user, 2026-10-26: no key hard-coded
//! in the client), whose keys go through the common table (`h3_ui::keys`, E24 M3 T1a: the chords,
//! a user's file, the lookup; its `[map]` table since T1b). Their defaults are the original's keys
//! on the adventure map (`docs/epics/E24-design.md` §3.4: Ctrl and a direction key scroll the view,
//! a direction key alone steps the selected hero; the keypad's eight give the same scan codes in
//! either NumLock state, §3.10) and the window's own (`h3_ui::keys::Window`, the battle's too: the
//! music, the effects, pause, a frame on, restart, vsync, the cursor's kind, fullscreen, quit),
//! which take the function keys and Esc, keys the original's map leaves to nothing else (pause, a
//! frame on, restart and vsync with Ctrl since E17 M6 T4b2a, the user, 2026-11-04: the original's
//! battle takes F5 to F8 alone, and both windows' own keys stay the same); since
//! E24 M3 T6b1 the panels' buttons' hotkeys (the original's letters K, U, Q, Z, W, M, C, A, O, H
//! and E, design §4.13); since E24 L11 Enter (the selected hero's or town's screen) and T (the next town); since T6b3 Space (the selected hero chosen again and its tile visited,
//! design §4.15), since E24 M6 T9 V (the plain view of the world, design-m6 §6.58);
//! since E24 M4 T1a a message box's OK and Cancel (Enter and Escape, in the box's
//! own [`Context`], the battle's way: Escape is the window's quit with no box open); since E24 M4
//! T2c a level-up's offers (the keys 1 and 2, in the box's context too); since E24 M6 T5c1 the
//! spell book's (the battle's names and keys, `spell_book_proc` 0x59D1B4, in the book's context);
//! since E24 M8 T5b2c4b the chat edit's (design-m8 §8.30: Tab opens it on the map; in its own
//! context, while a line is typed, Enter sends it, Escape cancels it, F1 to F8 whisper it and the
//! edit's own keys move its caret and delete, before the window's own: F2 and F3 whisper then).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_ui::book;
use h3_ui::chat::ChatKey;
use h3_ui::keys::{self, Chord, Window};
use h3_ui::message::Key;

use crate::timeline::screens::{Leave, Shortcut};
use crate::timeline::{Action, Direction, Hotkey};

/// The map window's table of keys.
pub type Keys = keys::Keys<Command>;

/// Where the map takes a key (E24 M4 T1a): what is open over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Context {
    /// Nothing: the map's own keys and the window's.
    Map,
    /// A message box: its buttons' keys, and the window's own that work everywhere.
    Message,
    /// The spell book (E24 M6 T5c1): its keys, and the window's own that work everywhere.
    Book,
    /// The chat edit while a line is typed (E24 M8 T5b2c4b): its keys, then the window's own that
    /// work everywhere; the letters, digits and Space the window's text input's.
    Chat,
}

impl Context {
    /// A message box's when one is open, else the map's.
    #[must_use]
    pub const fn of(message: bool) -> Self {
        if message { Self::Message } else { Self::Map }
    }

    /// A message box's when one is open, else the chat edit's while a line is typed (E24 M8
    /// T5b2c4b), else the map's.
    #[must_use]
    pub const fn typing(message: bool, chatting: bool) -> Self {
        match (message, chatting) {
            (true, _) => Self::Message,
            (false, true) => Self::Chat,
            (false, false) => Self::Map,
        }
    }
}

/// What a chat edit's key is on the timeline (E24 M8 T5b2c4b, design-m8 §8.30).
const fn chat_action(key: ChatKey) -> Action {
    match key {
        ChatKey::Open => Action::Tab,
        ChatKey::Send => Action::BoxKey(Key::Ok),
        ChatKey::Cancel => Action::BoxKey(Key::Cancel),
        ChatKey::Whisper(c) => Action::Whisper(c),
        ChatKey::Caret(caret) => Action::Caret(caret),
    }
}

/// The adventure options' keys on the map (E24 L8), then the game's own ends' (E24 L11), in the
/// table's order: each its name and the original's key.
const SHORTCUTS: [(Shortcut, &str, &str); 5] = [
    (Shortcut::Puzzle, "puzzle-map", "P"),
    (Shortcut::Scenario, "scenario-information", "I"),
    (Shortcut::Dig, "dig", "D"),
    (Shortcut::Leave(Leave::New), "new-game", "N"),
    (Shortcut::Leave(Leave::Load), "load-game", "L"),
];

/// A message box's keys.
const MESSAGE: [Key; 2] = [Key::Ok, Key::Cancel];

/// `key`'s name in a user's file ([`SHORTCUTS`]).
const fn shortcut_name(key: Shortcut) -> &'static str {
    match key {
        Shortcut::Puzzle => SHORTCUTS[0].1,
        Shortcut::Scenario => SHORTCUTS[1].1,
        Shortcut::Dig => SHORTCUTS[2].1,
        Shortcut::Leave(Leave::New) => SHORTCUTS[3].1,
        Shortcut::Leave(Leave::Load) => SHORTCUTS[4].1,
    }
}

/// A box key's name and the original's key (its button's hotkey, `message_box_build` 0x4F6990),
/// as the battle's table names them.
const fn message_key(key: Key) -> (&'static str, &'static str) {
    match key {
        Key::Ok => ("box-ok", "Return"),
        Key::Cancel => ("box-cancel", "Escape"),
    }
}

/// The spell book's keys (E24 M6 T5c1), in the table's order.
const BOOK: [book::Key; 7] = [
    book::Key::Close,
    book::Key::Adventure,
    book::Key::Combat,
    book::Key::Previous,
    book::Key::Next,
    book::Key::TabUp,
    book::Key::TabDown,
];

/// A book key's name and the original's keys (`spell_book_proc` 0x59D1B4, the battle's table's
/// names): Escape and Enter close, A and C the bookmarks, the arrows the pages and tabs.
const fn book_key(key: book::Key) -> (&'static str, &'static [&'static str]) {
    match key {
        book::Key::Close => ("book-close", &["Escape", "Return"]),
        book::Key::Adventure => ("book-adventure", &["A"]),
        book::Key::Combat => ("book-combat", &["C"]),
        book::Key::Previous => ("book-previous", &["Left"]),
        book::Key::Next => ("book-next", &["Right"]),
        book::Key::TabUp => ("book-tab-up", &["Up"]),
        book::Key::TabDown => ("book-tab-down", &["Down"]),
    }
}

/// A level-up's offer's key name and the original's key (scan codes 2 and 3): the left's 1, the
/// right's 2.
const fn offer_key(n: usize) -> (&'static str, &'static str) {
    if n == 0 {
        ("offer-left", "1")
    } else {
        ("offer-right", "2")
    }
}

/// What a key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Command {
    /// The view one scroll step that way (the original's Ctrl and a direction key).
    Scroll(Direction),
    /// The selected hero one step that way (the original's direction key alone).
    Hero(Direction),
    /// A panel button's hotkey (E24 M3 T6b1, design §4.13): its key down presses the button, its
    /// key up clicks it.
    Panel(Hotkey),
    /// The selected hero chosen again and the object it stands on visited (the original's Space,
    /// E24 M3 T6b3).
    Visit,
    /// The plain view of the world (the original's V, `adventure_key_down` 0x409340; E24 M6 T9,
    /// design-m6 §6.58): at its key down, with a hero selected or none.
    World,
    /// Save's screen (the original's S, `adventure_key_down` 0x4094A3: `game_save_dialog` with no
    /// test of the turn; E24 M8, design-m8 §8.63): at its key down.
    Save,
    /// The puzzle map, the scenario information, the dig (the original's P, I and D; E24 L8,
    /// design-last §9.80), the question before New Game's or Load Game's menu (N and L; E24 L11,
    /// §9.111): at its key down.
    Shortcut(Shortcut),
    /// The next town chosen (the original's T, `adventure_key_down` 0x40953D; E24 L11): at its key
    /// down.
    NextTown,
    /// The selected hero's or town's screen (the original's Enter, `adventure_key_down` 0x409606;
    /// E24 L11, MCL-Q108 (a)): the map's own Enter, the same key as a box's OK
    /// ([`Action::BoxKey`] with no box open).
    Open,
    /// A message box's OK or Cancel (E24 M4 T1a): its key down presses the button, its key up
    /// clicks it.
    Message(Key),
    /// A level-up's left or right offer chosen (E24 M4 T2c, design §5.5: the original's 1 and 2,
    /// `level_up_dialog_proc` 0x4F9780), 0 or 1.
    Offer(usize),
    /// The spell book's (E24 M6 T5c1, design-m6 §6.21): the book's own, none of the map's.
    Book(book::Key),
    /// The chat edit's (E24 M8 T5b2c4b): Tab's on the map, the others while a line is typed.
    Chat(ChatKey),
    /// The window's own (the music and the effects since E24 M2 T5, the cursor's kind since T4b).
    Window(Window),
    /// A record's playback (E24 M4 T4c, *provisional*: the window's `--record`).
    Playback(Playback),
}

/// A record's playback controls (E24 M4 T4c, design §5.17, *provisional*; each a review item):
/// the window's clock twice as fast or half as fast (1 to 8 times the original's), and on to the
/// record's next command; the window's own pause, a frame on and restart work as for a sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Playback {
    /// Twice as fast, up to 8 times (Ctrl+F2).
    Faster,
    /// Half as fast, down to the original's (Ctrl+F3).
    Slower,
    /// On to the record's next command (Ctrl+F4).
    Next,
}

impl Playback {
    /// Every one, in the table's order.
    pub const ALL: [Self; 3] = [Self::Faster, Self::Slower, Self::Next];

    /// Its name in a user's file and its default key (with Ctrl: F2 and F3 alone are the music's
    /// and the effects').
    #[must_use]
    pub const fn name_key(self) -> (&'static str, &'static str) {
        match self {
            Self::Faster => ("faster", "F2"),
            Self::Slower => ("slower", "F3"),
            Self::Next => ("next-command", "F4"),
        }
    }
}

/// The original's direction keys by the adapter's names, north clockwise to north-west: the scan
/// codes 72, 73, 77, 81, 80, 79, 75, 71 (`adventure_key_down` 0x408C40).
const DIRECTION_KEYS: [&str; 8] = [
    "Up", "PageUp", "Right", "PageDown", "Down", "End", "Left", "Home",
];

/// The keypad's keys giving the same scan codes, in the same order: the message's code is
/// lParam's bits 16 to 23 (`input_key_message` 0x4EC0E0), the keypad's in either NumLock state.
const KEYPAD_KEYS: [&str; 8] = [
    "Keypad8", "Keypad9", "Keypad6", "Keypad3", "Keypad2", "Keypad1", "Keypad4", "Keypad7",
];

impl Command {
    /// The map's action (the timeline's) a scroll or a hero's step gives; none for the window's
    /// own commands.
    #[must_use]
    pub fn action(self) -> Option<Action> {
        match self {
            Self::Scroll(d) => Some(Action::Scroll(d)),
            Self::Hero(d) => Some(Action::Step(d)),
            Self::Panel(key) => Some(Action::Key(key)),
            Self::Visit => Some(Action::Visit),
            Self::World => Some(Action::World),
            Self::Save => Some(Action::Save),
            Self::Shortcut(key) => Some(Action::Shortcut(key)),
            Self::NextTown => Some(Action::NextTown),
            Self::Open => Some(Action::BoxKey(Key::Ok)),
            Self::Message(key) => Some(Action::BoxKey(key)),
            Self::Offer(n) => Some(Action::Offer(n)),
            Self::Chat(key) => Some(chat_action(key)),
            Self::Book(_) | Self::Window(_) | Self::Playback(_) => None,
        }
    }

    /// The map's action its key's release gives: a hotkey's key up (E24 M3 T6b1); for the map's
    /// other keys a message in the input queue that does nothing (E24 M3 T6b3: it counts in the
    /// ring); none for the window's own.
    #[must_use]
    pub const fn release(self) -> Option<Action> {
        match self {
            Self::Panel(key) => Some(Action::KeyUp(key)),
            Self::Message(key) => Some(Action::BoxKeyUp(key)),
            Self::Open => Some(Action::BoxKeyUp(Key::Ok)),
            Self::Scroll(_)
            | Self::Hero(_)
            | Self::Visit
            | Self::World
            | Self::Save
            | Self::Shortcut(_)
            | Self::NextTown
            | Self::Offer(_)
            | Self::Chat(_) => Some(Action::Up),
            Self::Book(_) | Self::Window(_) | Self::Playback(_) => None,
        }
    }
}

impl keys::Command for Command {
    /// The map's or a message box's (E24 M4 T1a).
    type Context = Context;
    const TABLE: &'static str = "map";

    /// Every command, in the table's order: the scroll's eight directions, the hero's eight, the
    /// panels' hotkeys, Space's, V's, S's, T's, Enter's, the box's, a level-up's offers', the window's own.
    fn all() -> Vec<Self> {
        let mut all: Vec<Self> = Direction::ALL.into_iter().map(Self::Scroll).collect();
        all.extend(Direction::ALL.into_iter().map(Self::Hero));
        all.extend(Hotkey::ALL.map(Self::Panel));
        all.push(Self::Visit);
        all.push(Self::World);
        all.push(Self::Save);
        all.extend(SHORTCUTS.map(|(key, ..)| Self::Shortcut(key)));
        all.push(Self::NextTown);
        all.push(Self::Open);
        all.extend(MESSAGE.map(Self::Message));
        all.extend([0, 1].map(Self::Offer));
        all.extend(BOOK.map(Self::Book));
        all.extend(ChatKey::all().into_iter().map(Self::Chat));
        all.extend(Window::ALL.map(Self::Window));
        all.extend(Playback::ALL.map(Self::Playback));
        all
    }

    /// Its name in a user's file: `scroll-north`, `hero-south-west`, `next-hero`, `pause`, …
    fn name(self) -> String {
        match self {
            Self::Scroll(d) => format!("scroll-{}", direction_name(d)),
            Self::Hero(d) => format!("hero-{}", direction_name(d)),
            Self::Panel(key) => hotkey_name(key).into(),
            Self::Visit => "visit".into(),
            Self::World => "view-world".into(),
            Self::Save => "save-game".into(),
            Self::Shortcut(key) => shortcut_name(key).into(),
            Self::NextTown => "next-town".into(),
            Self::Open => "open-selected".into(),
            Self::Message(key) => message_key(key).0.into(),
            Self::Offer(n) => offer_key(n).0.into(),
            Self::Book(key) => book_key(key).0.into(),
            Self::Chat(key) => key.name_key().0,
            Self::Window(w) => w.name().into(),
            Self::Playback(p) => p.name_key().0.into(),
        }
    }

    /// The original's keys on the map (a direction's key and the keypad's, with Ctrl for the
    /// scroll; the panels' letters, E24 M3 T6b1; Space, T6b3; a box's Enter and Escape, E24 M4
    /// T1a; a level-up's 1 and 2, T2c) and the window's own.
    fn defaults() -> Vec<(Self, Vec<Chord>)> {
        let mut defaults = Vec::new();
        for ((d, key), pad) in Direction::ALL
            .into_iter()
            .zip(DIRECTION_KEYS)
            .zip(KEYPAD_KEYS)
        {
            let chords = |ctrl| Vec::from([key, pad].map(|k| Chord::new(ctrl, k)));
            defaults.push((Self::Scroll(d), chords(true)));
            defaults.push((Self::Hero(d), chords(false)));
        }
        for key in Hotkey::ALL {
            defaults.push((
                Self::Panel(key),
                Vec::from([Chord::new(false, key.letter())]),
            ));
        }
        defaults.push((Self::Visit, Vec::from([Chord::new(false, "Space")])));
        defaults.push((Self::World, Vec::from([Chord::new(false, "V")])));
        defaults.push((Self::Save, Vec::from([Chord::new(false, "S")])));
        for (key, _, letter) in SHORTCUTS {
            defaults.push((Self::Shortcut(key), Vec::from([Chord::new(false, letter)])));
        }
        defaults.push((Self::NextTown, Vec::from([Chord::new(false, "T")])));
        defaults.push((Self::Open, Vec::from([Chord::new(false, "Return")])));
        for key in MESSAGE {
            let chord = Chord::new(false, message_key(key).1);
            defaults.push((Self::Message(key), Vec::from([chord])));
        }
        for n in [0, 1] {
            let chord = Chord::new(false, offer_key(n).1);
            defaults.push((Self::Offer(n), Vec::from([chord])));
        }
        for key in BOOK {
            let chords = book_key(key).1.iter().map(|k| Chord::new(false, k));
            defaults.push((Self::Book(key), chords.collect()));
        }
        for key in ChatKey::all() {
            let chord = Chord::new(false, &key.name_key().1);
            defaults.push((Self::Chat(key), Vec::from([chord])));
        }
        for w in Window::ALL {
            defaults.push((Self::Window(w), Vec::from([w.chord()])));
        }
        for p in Playback::ALL {
            let chord = Chord::new(true, p.name_key().1);
            defaults.push((Self::Playback(p), Vec::from([chord])));
        }
        defaults
    }

    /// The window's own that work whatever is open everywhere; the box's and a level-up's offers'
    /// in the box's context; the spell book's in its own;
    /// with nothing over the map the rest (quit, a frame on and restart among them: Escape is the
    /// box's Cancel while one is open).
    fn context(self) -> Option<Context> {
        match self {
            Self::Window(w) if w.everywhere() => None,
            Self::Playback(_) => None,
            Self::Message(_) | Self::Offer(_) => Some(Context::Message),
            Self::Book(_) => Some(Context::Book),
            Self::Chat(ChatKey::Open) => Some(Context::Map),
            Self::Chat(_) => Some(Context::Chat),
            Self::Scroll(_)
            | Self::Hero(_)
            | Self::Panel(_)
            | Self::Visit
            | Self::World
            | Self::Save
            | Self::Shortcut(_)
            | Self::NextTown
            | Self::Open
            | Self::Window(_) => Some(Context::Map),
        }
    }

    /// The chat edit's context comes before the window's own keys (E24 M8 T5b2c4b: F1 to F8
    /// whisper while a line is typed).
    fn shadows(context: Context) -> bool {
        context == Context::Chat
    }
}

/// Every chord of `keys` the map can tell apart (the client lane's E27 M2 T7b note): the map reads
/// no Shift, as the original's adventure map, whose keys go by their scan code and Ctrl alone
/// (`adventure_key_down` 0x408C40's modifiers 0xC; the hotkeys by scan code, design §4.13), so a
/// key with Shift held gives what the key alone gives and a `Shift+` chord, which `h3_ui::keys`
/// parses, would never match: refused.
///
/// # Errors
/// The first `Shift+` chord, with its command.
pub fn refuse_shift(table: &Keys) -> Result<(), String> {
    use keys::Command as _;
    table
        .chords()
        .into_iter()
        .find(|(_, chord)| chord.shift)
        .map_or(Ok(()), |(command, chord)| {
            Err(format!(
                "`{}`: {chord}: the map reads no Shift (a key with Shift held is the key alone)",
                command.name()
            ))
        })
}

/// A panel's hotkey's name in a user's file.
const fn hotkey_name(key: Hotkey) -> &'static str {
    match key {
        Hotkey::Kingdom => "kingdom-overview",
        Hotkey::Underground => "underground",
        Hotkey::Quests => "quest-log",
        Hotkey::Sleep => "sleep",
        Hotkey::Wake => "wake",
        Hotkey::MoveHero => "move-hero",
        Hotkey::Cast => "cast-spell",
        Hotkey::Adventure => "adventure-options",
        Hotkey::System => "system-options",
        Hotkey::NextHero => "next-hero",
        Hotkey::EndTurn => "end-turn",
    }
}

/// A direction's part of a command's name.
fn direction_name(d: Direction) -> &'static str {
    match d {
        Direction::North => "north",
        Direction::NorthEast => "north-east",
        Direction::East => "east",
        Direction::SouthEast => "south-east",
        Direction::South => "south",
        Direction::SouthWest => "south-west",
        Direction::West => "west",
        Direction::NorthWest => "north-west",
    }
}

#[cfg(test)]
mod tests;
