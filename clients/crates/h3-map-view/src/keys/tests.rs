use alloc::string::ToString;
use alloc::vec::Vec;

use h3_ui::edit::Caret;
use h3_ui::keys::{Command as _, Window};

use super::*;

#[test]
fn the_defaults_are_the_originals_keys_and_the_windows() {
    let keys = Keys::original();
    let directions = [
        ("Up", "Keypad8", Direction::North),
        ("PageUp", "Keypad9", Direction::NorthEast),
        ("Right", "Keypad6", Direction::East),
        ("PageDown", "Keypad3", Direction::SouthEast),
        ("Down", "Keypad2", Direction::South),
        ("End", "Keypad1", Direction::SouthWest),
        ("Left", "Keypad4", Direction::West),
        ("Home", "Keypad7", Direction::NorthWest),
    ];
    for (key, pad, d) in directions {
        for k in [key, pad] {
            assert_eq!(
                keys.command(Context::Map, true, k),
                Some(Command::Scroll(d)),
                "{k}"
            );
            assert_eq!(
                keys.command(Context::Map, false, k),
                Some(Command::Hero(d)),
                "{k}"
            );
        }
    }
    for (key, command) in [
        ("F2", Window::Music),
        ("F3", Window::Effects),
        ("F9", Window::Cursor),
        ("F11", Window::Fullscreen),
        ("Escape", Window::Quit),
    ] {
        let command = Command::Window(command);
        assert_eq!(
            keys.command(Context::Map, false, key),
            Some(command),
            "{key}"
        );
        // A chord matches exactly: Ctrl held is another chord (E24 M4 T4c: Ctrl+F2 and Ctrl+F3 a
        // record's playback).
        let ctrl = match key {
            "F2" => Some(Command::Playback(Playback::Faster)),
            "F3" => Some(Command::Playback(Playback::Slower)),
            _ => None,
        };
        assert_eq!(keys.command(Context::Map, true, key), ctrl, "{key}");
    }
    assert_eq!(
        keys.command(Context::Message, true, "F4"),
        Some(Command::Playback(Playback::Next))
    );
    assert_eq!(Command::Playback(Playback::Next).action(), None);
    assert_eq!(Command::Playback(Playback::Next).release(), None);
    // Pause, a frame on, restart and vsync with Ctrl (the user, 2026-11-04, E17 M6 T4b2a: the
    // battle window's the same, where F5 to F8 alone are the original's).
    for (key, command) in [
        ("F5", Window::Pause),
        ("F6", Window::Frame),
        ("F7", Window::Restart),
        ("F8", Window::Vsync),
    ] {
        let command = Command::Window(command);
        assert_eq!(
            keys.command(Context::Map, true, key),
            Some(command),
            "{key}"
        );
        assert_eq!(keys.command(Context::Map, false, key), None, "{key}");
    }
    // The adventure options' own on the map (E24 L8): P, I and D; the game left (E24 L11): N and L.
    for (key, shortcut) in [
        ("P", Shortcut::Puzzle),
        ("I", Shortcut::Scenario),
        ("D", Shortcut::Dig),
        ("N", Shortcut::Leave(Leave::New)),
        ("L", Shortcut::Leave(Leave::Load)),
    ] {
        assert_eq!(
            keys.command(Context::Map, false, key),
            Some(Command::Shortcut(shortcut))
        );
        assert_eq!(keys.command(Context::Map, true, key), None);
    }
    // The panels' hotkeys (E24 M3 T6b1): the original's letters.
    for (key, hotkey) in [
        ("K", Hotkey::Kingdom),
        ("U", Hotkey::Underground),
        ("Q", Hotkey::Quests),
        ("Z", Hotkey::Sleep),
        ("W", Hotkey::Wake),
        ("M", Hotkey::MoveHero),
        ("C", Hotkey::Cast),
        ("A", Hotkey::Adventure),
        ("O", Hotkey::System),
        ("H", Hotkey::NextHero),
        ("E", Hotkey::EndTurn),
    ] {
        assert_eq!(
            keys.command(Context::Map, false, key),
            Some(Command::Panel(hotkey))
        );
        assert_eq!(keys.command(Context::Map, true, key), None);
    }
    // Every command bound, in the table's order: the map's twice (the key and the keypad's).
    let chords = keys.chords();
    assert_eq!(chords.len(), 94);
    let mut commands: Vec<Command> = chords.iter().map(|&(c, _)| c).collect();
    commands.dedup();
    assert_eq!(commands, Command::all());
    assert_eq!(chords[0].1.to_string(), "Ctrl+Up");
    assert_eq!(chords[1].1.to_string(), "Ctrl+Keypad8");
    assert_eq!(chords[16].1.to_string(), "Up");
    assert_eq!(chords[32].1.to_string(), "K");
    assert_eq!(chords[43].1.to_string(), "Space");
    assert_eq!(chords[44].1.to_string(), "V");
    assert_eq!(chords[45].1.to_string(), "S");
    assert_eq!(chords[46].1.to_string(), "P");
    assert_eq!(chords[48].1.to_string(), "D");
    assert_eq!(chords[49].1.to_string(), "N");
    assert_eq!(chords[50].1.to_string(), "L");
    // E24 L11: T, the next town; the map's own Enter before the box's.
    assert_eq!(chords[51].1.to_string(), "T");
    assert_eq!(chords[52].1.to_string(), "Return");
    assert_eq!(chords[53].1.to_string(), "Return");
    assert_eq!(chords[55].1.to_string(), "1");
    assert_eq!(chords[56].1.to_string(), "2");
    // E24 M6 T5c1: the book's Escape and Return, A, C and the arrows.
    assert_eq!(chords[57].1.to_string(), "Escape");
    assert_eq!(chords[64].1.to_string(), "Down");
    // E24 M8 T5b2c4b: the chat edit's Tab, Return, Escape, F1 to F8 and its own keys.
    assert_eq!(chords[65].1.to_string(), "Tab");
    assert_eq!(chords[68].1.to_string(), "F1");
    assert_eq!(chords[81].1.to_string(), "BackSpace");
    assert_eq!(chords[90].1.to_string(), "Escape");
}

#[test]
fn a_message_box_takes_its_keys_and_the_windows_own() {
    // E24 M4 T1a: Enter and Escape the box's OK and Cancel in its context, the window's quit
    // with nothing over the map, Enter the selected hero's or town's screen there (E24 L11); the
    // window's keys that work everywhere in both.
    let keys = Keys::original();
    let (map, message) = (Context::of(false), Context::of(true));
    assert_eq!((map, message), (Context::Map, Context::Message));
    assert_eq!(
        keys.command(message, false, "Return"),
        Some(Command::Message(Key::Ok))
    );
    assert_eq!(
        keys.command(message, false, "Escape"),
        Some(Command::Message(Key::Cancel))
    );
    assert_eq!(keys.command(map, false, "Return"), Some(Command::Open));
    assert_eq!(
        keys.command(map, false, "Escape"),
        Some(Command::Window(Window::Quit))
    );
    assert_eq!(keys.command(message, false, "E"), None);
    assert_eq!(keys.command(message, false, "Up"), None);
    assert_eq!(
        keys.command(message, false, "F2"),
        Some(Command::Window(Window::Music))
    );
    assert_eq!(keys.command(message, true, "F6"), None);
    let ok = Command::Message(Key::Ok);
    assert_eq!(ok.action(), Some(Action::BoxKey(Key::Ok)));
    assert_eq!(ok.release(), Some(Action::BoxKeyUp(Key::Ok)));
    assert_eq!(ok.name(), "box-ok");
    assert_eq!(Command::Message(Key::Cancel).name(), "box-cancel");
    // E24 M4 T2c: a level-up's 1 and 2 in the box's context, nothing on the map; released, a
    // message that does nothing.
    for (key, n, name) in [("1", 0, "offer-left"), ("2", 1, "offer-right")] {
        let offer = Command::Offer(n);
        assert_eq!(keys.command(message, false, key), Some(offer));
        assert_eq!(keys.command(map, false, key), None);
        assert_eq!(offer.action(), Some(Action::Offer(n)));
        assert_eq!(offer.release(), Some(Action::Up));
        assert_eq!(offer.name(), name);
    }
}

#[test]
fn the_spell_book_takes_its_keys_in_its_own_context() {
    // E24 M6 T5c1: the battle's book's keys, none of the map's; the window's that work everywhere.
    let keys = Keys::original();
    for (key, book) in [
        ("Escape", book::Key::Close),
        ("Return", book::Key::Close),
        ("A", book::Key::Adventure),
        ("C", book::Key::Combat),
        ("Left", book::Key::Previous),
        ("Right", book::Key::Next),
        ("Up", book::Key::TabUp),
        ("Down", book::Key::TabDown),
    ] {
        assert_eq!(
            keys.command(Context::Book, false, key),
            Some(Command::Book(book)),
            "{key}"
        );
        assert_eq!(Command::Book(book).action(), None);
        assert_eq!(Command::Book(book).release(), None);
    }
    assert_eq!(
        keys.command(Context::Map, false, "C"),
        Some(Command::Panel(Hotkey::Cast))
    );
    assert_eq!(keys.command(Context::Book, false, "E"), None);
    assert_eq!(
        keys.command(Context::Book, false, "F2"),
        Some(Command::Window(Window::Music))
    );
}

#[test]
fn every_command_has_a_name_and_the_maps_its_action() {
    let all = Command::all();
    assert_eq!(all.len(), 77);
    for &command in &all {
        assert_eq!(Command::from_name(&command.name()), Some(command));
    }
    let names: Vec<String> = all.iter().map(|c| c.name()).collect();
    assert_eq!(names[..2], ["scroll-north", "scroll-north-east"]);
    assert_eq!(names[13], "hero-south-west");
    assert_eq!(
        names[16..28],
        [
            "kingdom-overview",
            "underground",
            "quest-log",
            "sleep",
            "wake",
            "move-hero",
            "cast-spell",
            "adventure-options",
            "system-options",
            "next-hero",
            "end-turn",
            "visit"
        ]
    );
    // E24 M6 T9: V, the plain view of the world.
    let world = Command::from_name("view-world").unwrap();
    assert_eq!((names[28].as_str(), world), ("view-world", Command::World));
    let release = Command::World.release();
    assert_eq!(
        (world.action(), release),
        (Some(Action::World), Some(Action::Up))
    );
    assert_eq!(
        Keys::original().command(Context::Map, false, "V"),
        Some(Command::World)
    );
    // S, Save's screen (E24 M8, design-m8 §8.63), as V at its key down.
    let save = Command::from_name("save-game").unwrap();
    assert_eq!((names[29].as_str(), save), ("save-game", Command::Save));
    assert_eq!(
        (save.action(), save.release()),
        (Some(Action::Save), Some(Action::Up))
    );
    assert_eq!(
        Keys::original().command(Context::Map, false, "S"),
        Some(Command::Save)
    );
    // P, I and D (E24 L8), likewise.
    assert_eq!(names[30..33], ["puzzle-map", "scenario-information", "dig"]);
    assert_eq!(names[33..35], ["new-game", "load-game"]);
    let dig = Command::from_name("dig").unwrap();
    assert_eq!(
        (dig.action(), dig.release()),
        (Some(Action::Shortcut(Shortcut::Dig)), Some(Action::Up))
    );
    // Enter, the selected hero's or town's screen (E24 L11): a box's OK's key, the map's own with
    // no box open.
    let open = Command::from_name("open-selected").unwrap();
    assert_eq!((names[36].as_str(), open), ("open-selected", Command::Open));
    // T, the next town, at its key down.
    let town = Command::from_name("next-town").unwrap();
    assert_eq!((names[35].as_str(), town), ("next-town", Command::NextTown));
    assert_eq!(
        (town.action(), town.release()),
        (Some(Action::NextTown), Some(Action::Up))
    );
    let t = Keys::original().command(Context::Map, false, "T");
    assert_eq!(t, Some(Command::NextTown));
    let ok = Key::Ok;
    assert_eq!(
        (open.action(), open.release()),
        (Some(Action::BoxKey(ok)), Some(Action::BoxKeyUp(ok)))
    );
    let keys = Keys::original();
    let enter = [Context::Map, Context::Message].map(|c| keys.command(c, false, "Return"));
    assert_eq!(enter, [Some(Command::Open), Some(Command::Message(ok))]);
    let own = |n: &String| {
        let after = [
            "puzzle-map",
            "scenario-information",
            "dig",
            "new-game",
            "load-game",
        ];
        let last = ["view-world", "save-game", "next-town", "open-selected"];
        after.contains(&n.as_str()) || last.contains(&n.as_str())
    };
    let names: Vec<String> = names.into_iter().filter(|n| !own(n)).collect();
    assert_eq!(
        names[28..32],
        ["box-ok", "box-cancel", "offer-left", "offer-right"]
    );
    assert_eq!(
        names[32..39],
        [
            "book-close",
            "book-adventure",
            "book-combat",
            "book-previous",
            "book-next",
            "book-tab-up",
            "book-tab-down",
        ]
    );
    assert_eq!(
        names[39..56],
        [
            "chat-open",
            "chat-send",
            "chat-cancel",
            "chat-whisper-1",
            "chat-whisper-2",
            "chat-whisper-3",
            "chat-whisper-4",
            "chat-whisper-5",
            "chat-whisper-6",
            "chat-whisper-7",
            "chat-whisper-8",
            "chat-home",
            "chat-end",
            "chat-left",
            "chat-right",
            "chat-delete",
            "chat-backspace",
        ]
    );
    assert_eq!(
        names[56..],
        [
            "music",
            "effects",
            "pause",
            "frame",
            "restart",
            "vsync",
            "cursor",
            "fullscreen",
            "quit",
            "faster",
            "slower",
            "next-command",
        ]
    );
    assert_eq!(Command::from_name("scroll"), None);
    assert_eq!(
        Command::Scroll(Direction::West).action(),
        Some(Action::Scroll(Direction::West))
    );
    assert_eq!(
        Command::Hero(Direction::SouthEast).action(),
        Some(Action::Step(Direction::SouthEast))
    );
    assert_eq!(Command::Window(Window::Pause).action(), None);
    // A hotkey's key down presses its button, its release clicks it (E24 M3 T6b1); the rest's
    // release does nothing.
    let next = Command::Panel(Hotkey::NextHero);
    assert_eq!(next.action(), Some(Action::Key(Hotkey::NextHero)));
    assert_eq!(next.release(), Some(Action::KeyUp(Hotkey::NextHero)));
    // Space (E24 M3 T6b3); the map's other keys' release is a message that does nothing, the
    // window's own none.
    assert_eq!(Command::Visit.action(), Some(Action::Visit));
    assert_eq!(Command::Hero(Direction::North).release(), Some(Action::Up));
    assert_eq!(
        Command::Scroll(Direction::North).release(),
        Some(Action::Up)
    );
    assert_eq!(Command::Visit.release(), Some(Action::Up));
    assert_eq!(Command::Window(Window::Pause).release(), None);
}

#[test]
fn a_users_file_overrides_command_by_command() {
    let keys = Keys::with_file(
        "# mine\n[map]\npause = [\"Space\", \"P\", \"P\"]\nquit = []\nhero-north = [\"W\"]\n\
         scroll-north = [\"Ctrl+W\", \"Ctrl+Up\"]\nwake = [\"J\"]\nvisit = []\n",
    )
    .unwrap();
    assert_eq!(
        keys.command(Context::Map, false, "Space"),
        Some(Command::Window(Window::Pause))
    );
    assert_eq!(
        keys.command(Context::Map, false, "P"),
        Some(Command::Window(Window::Pause))
    );
    assert_eq!(keys.command(Context::Map, true, "F5"), None);
    // The client's own P (E24 L8, the puzzle map's) gives way to a file written before it.
    let taken = ["P is `pause`'s, no longer `puzzle-map`'s"];
    assert_eq!(keys.yielded(), taken);
    assert!(keys.chords().iter().all(|&(c, _)| c.name() != "puzzle-map"));
    // Unbound.
    assert_eq!(keys.command(Context::Map, false, "Escape"), None);
    assert_eq!(keys.command(Context::Map, false, "Up"), None);
    assert_eq!(keys.command(Context::Map, false, "Keypad8"), None);
    assert_eq!(
        keys.command(Context::Map, false, "W"),
        Some(Command::Hero(Direction::North))
    );
    assert_eq!(
        keys.command(Context::Map, true, "W"),
        Some(Command::Scroll(Direction::North))
    );
    assert_eq!(
        keys.command(Context::Map, true, "Up"),
        Some(Command::Scroll(Direction::North))
    );
    // The rest kept.
    assert_eq!(
        keys.command(Context::Map, true, "F6"),
        Some(Command::Window(Window::Frame))
    );
    let chords = keys.chords();
    assert_eq!(chords.len(), 92);
    assert!(
        chords
            .iter()
            .all(|&(c, _)| c != Command::Window(Window::Quit))
    );
    assert_eq!(chords[0].1.to_string(), "Ctrl+W");
    // An empty file is the defaults.
    assert_eq!(Keys::with_file(""), Ok(Keys::original()));
    // The battle's table is the battle's.
    assert_eq!(Keys::with_file("[battle]\nquit = []"), Ok(Keys::original()));
}

#[test]
fn a_users_file_is_checked() {
    let all: Vec<String> = Command::all().into_iter().map(Command::name).collect();
    let cases = [
        ("[map]\npause = [", None),
        (
            "[map]\njump = [\"J\"]",
            Some(format!(
                "[map] `jump` is no command; the commands: {}",
                all.join(", ")
            )),
        ),
        (
            "[map]\npause = \"P\"",
            Some("[map] `pause` is not a list of keys".to_string()),
        ),
        (
            "[map]\npause = [1]",
            Some("[map] `pause` is not a list of keys".to_string()),
        ),
        (
            "[map]\npause = [\"\"]",
            Some("[map] `pause`: `` is not a key, or Ctrl+ and a key".to_string()),
        ),
        (
            "[map]\npause = [\"F1\"]\nquit = [\"F1\"]",
            Some("[map] F1 is bound to both `pause` and `quit`".to_string()),
        ),
        (
            "[map]\nscroll-north = [\"Ctrl+Up\"]\nhero-east = [\"Ctrl+Up\"]",
            Some("[map] Ctrl+Up is bound to both `scroll-north` and `hero-east`".to_string()),
        ),
    ];
    for (text, message) in cases {
        let got = Keys::with_file(text);
        match message {
            Some(m) => assert_eq!(got, Err(m), "{text}"),
            // The parser's own message.
            None => assert!(got.is_err(), "{text}"),
        }
    }
}

#[test]
fn a_shift_chord_is_refused() {
    // The map reads no Shift (the client lane's E27 M2 T7b note): the defaults have none, a
    // user's `Shift+` chord is refused with its command, Ctrl+Shift+ too.
    assert_eq!(refuse_shift(&Keys::original()), Ok(()));
    let plain = Keys::with_file("[map]\nend-turn = [\"E\", \"Ctrl+E\"]").unwrap();
    assert_eq!(refuse_shift(&plain), Ok(()));
    for (chord, shown) in [("Shift+E", "Shift+E"), ("Ctrl+Shift+E", "Ctrl+Shift+E")] {
        let text = format!("[map]\nend-turn = [\"E\", \"{chord}\"]");
        let keys = Keys::with_file(&text).unwrap();
        assert_eq!(
            refuse_shift(&keys),
            Err(format!(
                "`end-turn`: {shown}: the map reads no Shift (a key with Shift held is the key \
                 alone)"
            )),
            "{chord}"
        );
    }
}

#[test]
fn the_chat_edit_takes_its_keys_in_its_own_context_before_the_windows() {
    // E24 M8 T5b2c4b (design-m8 §8.30): Tab opens it on the map; while a line is typed Enter,
    // Escape, F1 to F8 and the edit's own keys are its, F2 and F3 not the window's then.
    let keys = Keys::original();
    assert_eq!(
        keys.command(Context::Map, false, "Tab"),
        Some(Command::Chat(ChatKey::Open))
    );
    assert_eq!(keys.command(Context::Chat, false, "Tab"), None);
    for (key, chat, action) in [
        ("Return", ChatKey::Send, Action::BoxKey(Key::Ok)),
        ("Escape", ChatKey::Cancel, Action::BoxKey(Key::Cancel)),
        ("F1", ChatKey::Whisper(0), Action::Whisper(0)),
        ("F2", ChatKey::Whisper(1), Action::Whisper(1)),
        ("F8", ChatKey::Whisper(7), Action::Whisper(7)),
        (
            "Home",
            ChatKey::Caret(Caret::Home),
            Action::Caret(Caret::Home),
        ),
        ("End", ChatKey::Caret(Caret::End), Action::Caret(Caret::End)),
        (
            "Left",
            ChatKey::Caret(Caret::Left),
            Action::Caret(Caret::Left),
        ),
        (
            "Right",
            ChatKey::Caret(Caret::Right),
            Action::Caret(Caret::Right),
        ),
        (
            "Delete",
            ChatKey::Caret(Caret::Delete),
            Action::Caret(Caret::Delete),
        ),
        (
            "BackSpace",
            ChatKey::Caret(Caret::BackSpace),
            Action::Caret(Caret::BackSpace),
        ),
    ] {
        assert_eq!(
            keys.command(Context::Chat, false, key),
            Some(Command::Chat(chat)),
            "{key}"
        );
        assert_eq!(Command::Chat(chat).action(), Some(action));
        assert_eq!(Command::Chat(chat).release(), Some(Action::Up));
    }
    assert_eq!(Command::Chat(ChatKey::Open).action(), Some(Action::Tab));
    // Elsewhere F2 is the music's, Escape the quit's; the map's letters none while typing (the
    // window's text input's), the window's own that work everywhere still (F11).
    assert_eq!(
        keys.command(Context::Map, false, "F2"),
        Some(Command::Window(Window::Music))
    );
    assert_eq!(
        keys.command(Context::Map, false, "Escape"),
        Some(Command::Window(Window::Quit))
    );
    assert_eq!(keys.command(Context::Chat, false, "E"), None);
    assert_eq!(
        keys.command(Context::Chat, false, "F11"),
        Some(Command::Window(Window::Fullscreen))
    );
    assert!(Command::shadows(Context::Chat));
    assert!(!Command::shadows(Context::Map));
    // A user's file over the defaults: the chat's F2 and the music's do not clash.
    assert!(Keys::with_file("[map]").is_ok());
    assert_eq!(Context::typing(true, true), Context::Message);
    assert_eq!(Context::typing(false, true), Context::Chat);
    assert_eq!(Context::typing(false, false), Context::Map);
}
