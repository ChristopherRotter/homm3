use alloc::string::ToString;
use alloc::vec::Vec;

use h3_ui::keys::Command as _;

use super::*;

#[test]
fn the_defaults_are_the_windows_and_the_originals_by_context() {
    let keys = Keys::original();
    let on = |context, key| keys.command(context, false, key);
    // The window's own: the map's, the ones that work whatever is open everywhere.
    for w in Window::ALL {
        let over = if w.everywhere() {
            Some(Command::Window(w))
        } else {
            None
        };
        let chord = w.chord();
        let on = |context| keys.command(context, chord.ctrl, &chord.key);
        assert_eq!(on(Context::Battle), Some(Command::Window(w)));
        for context in [
            Context::Book,
            Context::Message,
            Context::Aim,
            Context::Result,
        ] {
            let got = on(context);
            if w == Window::Quit {
                assert_ne!(got, Some(Command::Window(w)), "{context:?}");
            } else {
                assert_eq!(got, over, "{w:?} {context:?}");
            }
        }
    }
    // With nothing over the battle.
    let battle = [
        ("Up", Command::LogUp),
        ("Down", Command::LogDown),
        ("F", Command::DragonSpell),
        ("S", Command::Button(panel::SURRENDER)),
        ("R", Command::Button(panel::RETREAT)),
        ("O", Command::Button(panel::OPTIONS)),
        ("A", Command::Button(panel::AUTO_COMBAT)),
        ("C", Command::Button(panel::SPELL_BOOK)),
        ("W", Command::Button(panel::WAIT)),
        ("D", Command::Button(panel::DEFEND)),
        ("Space", Command::Button(panel::DEFEND)),
        ("Escape", Command::Window(Window::Quit)),
    ];
    for (key, command) in battle {
        assert_eq!(on(Context::Battle, key), Some(command), "{key}");
        // A chord matches exactly.
        assert_eq!(keys.command(Context::Battle, true, key), None, "{key}");
    }
    for key in ["Return", "Left", "Right", "RightButton", "P", "M", "Home"] {
        assert_eq!(on(Context::Battle, key), None, "{key}");
    }
    // The tactics phase's panel's two (E17 M5 T4c2b), in their own context: the window asks it
    // before the battle's while the phase's panel shows.
    assert_eq!(
        on(Context::Tactics, "Space"),
        Some(Command::Button(panel::NEXT_CREATURE))
    );
    assert_eq!(
        on(Context::Tactics, "Return"),
        Some(Command::Button(panel::START_COMBAT))
    );
    for key in ["D", "W", "Escape"] {
        assert_eq!(on(Context::Tactics, key), None, "{key}");
    }
    // The book's.
    let book = [
        ("Escape", book::Key::Close),
        ("Return", book::Key::Close),
        ("A", book::Key::Adventure),
        ("C", book::Key::Combat),
        ("Left", book::Key::Previous),
        ("Right", book::Key::Next),
        ("Up", book::Key::TabUp),
        ("Down", book::Key::TabDown),
    ];
    for (key, k) in book {
        assert_eq!(on(Context::Book, key), Some(Command::Book(k)), "{key}");
    }
    // The book is modal: the battle's keys do nothing while it is open.
    for key in ["S", "W", "F", "Space"] {
        assert_eq!(on(Context::Book, key), None, "{key}");
    }
    // A box's, and an aim's.
    assert_eq!(
        on(Context::Message, "Return"),
        Some(Command::Message(message::Key::Ok))
    );
    assert_eq!(
        on(Context::Message, "Escape"),
        Some(Command::Message(message::Key::Cancel))
    );
    assert_eq!(on(Context::Message, "A"), None);
    assert_eq!(on(Context::Aim, "Escape"), Some(Command::AimCancel));
    assert_eq!(on(Context::Aim, "RightButton"), Some(Command::AimCancel));
    assert_eq!(on(Context::Aim, "Up"), None);
    // The stats dialog's T with nothing over the battle; its OK by Enter or Escape.
    assert_eq!(on(Context::Battle, "T"), Some(Command::Stats));
    assert_eq!(on(Context::Stats, "Return"), Some(Command::StatsOk));
    assert_eq!(on(Context::Stats, "Escape"), Some(Command::StatsOk));
    assert_eq!(on(Context::Stats, "T"), None);
    // The combat options dialog's OK by Enter or Escape (E17 M6 T4a); its O does nothing there.
    assert_eq!(
        on(Context::Battle, "O"),
        Some(Command::Button(panel::OPTIONS))
    );
    assert_eq!(on(Context::Options, "Return"), Some(Command::OptionsOk));
    assert_eq!(on(Context::Options, "Escape"), Some(Command::OptionsOk));
    assert_eq!(on(Context::Options, "O"), None);
    // Creature Info's level by F5 with nothing over the battle (E17 M6 T4b2a), the original's;
    // the window's pause on Ctrl+F5, as the map window's (the user, 2026-11-04). The options
    // dialog takes its own keys alone: F5 does nothing while it is open.
    assert_eq!(on(Context::Battle, "F5"), Some(Command::ArmyInfo));
    assert_eq!(
        keys.command(Context::Battle, true, "F5"),
        Some(Command::Window(Window::Pause))
    );
    // The grid and the shadows by F6 to F8 (E17 M6 T4c, design §12.16), the original's; the
    // window's own keep Ctrl+F6 to Ctrl+F8.
    let toggles = [
        ("F6", crate::shades::Toggle::Grid),
        ("F7", crate::shades::Toggle::Cursor),
        ("F8", crate::shades::Toggle::Movement),
    ];
    for (key, toggle) in toggles {
        assert_eq!(
            on(Context::Battle, key),
            Some(Command::Shades(toggle)),
            "{key}"
        );
        assert!(matches!(
            keys.command(Context::Battle, true, key),
            Some(Command::Window(_))
        ));
    }
    for context in [
        Context::Options,
        Context::Book,
        Context::Message,
        Context::Stats,
    ] {
        for key in ["F5", "F6", "F7", "F8"] {
            assert_eq!(on(context, key), None, "{context:?} {key}");
        }
    }
    // The result window's OK by Enter or Escape.
    assert_eq!(on(Context::Result, "Return"), Some(Command::ResultOk));
    assert_eq!(on(Context::Result, "Escape"), Some(Command::ResultOk));
    assert_eq!(on(Context::Result, "S"), None);
    // The defaults bind no key twice in one context.
    assert_eq!(Keys::with_file(""), Ok(keys));
}

#[test]
fn every_command_has_a_name_in_the_tables_order() {
    let all = Command::all();
    assert_eq!(all.len(), 56);
    let mut sorted = all.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, all);
    for &command in &all {
        assert_eq!(Command::from_name(&command.name()), Some(command));
    }
    let names: Vec<String> = all.iter().map(|c| c.name()).collect();
    assert_eq!(
        names[26..],
        [
            "log-up",
            "log-down",
            "dragon-spell",
            "stats",
            "surrender",
            "retreat",
            "options",
            "auto-combat",
            "spell-book",
            "wait",
            "defend",
            "next-creature",
            "start-combat",
            "book-close",
            "book-adventure",
            "book-combat",
            "book-previous",
            "book-next",
            "book-tab-up",
            "book-tab-down",
            "box-ok",
            "box-cancel",
            "army-info",
            "grid",
            "cursor-shadow",
            "movement-shadow",
            "stats-ok",
            "options-ok",
            "aim-cancel",
            "result-ok"
        ]
    );
    // The chat edit's first (E24 M8), then the window's.
    assert_eq!(
        names[..4],
        ["chat-open", "chat-send", "chat-cancel", "chat-whisper-1"]
    );
    assert_eq!(names[17..19], ["music", "effects"]);
    // A button without a hotkey has no name of its own and no key.
    assert_eq!(Command::Button(panel::LOG_UP).name(), "button-2006");
    assert_eq!(Command::from_name("button-2006"), None);
    // Every command bound by default, in the table's order.
    let keys = Keys::original();
    let chords = keys.chords();
    assert_eq!(chords.len(), 62);
    let mut commands: Vec<Command> = chords.iter().map(|&(c, _)| c).collect();
    commands.dedup();
    assert_eq!(commands, all);
    assert_eq!(chords[0].1.to_string(), "Tab");
    assert_eq!(chords[17].1.to_string(), "F2");
    assert_eq!(chords[59].1.to_string(), "RightButton");
    assert_eq!(chords[61].1.to_string(), "Escape");
}

#[test]
fn the_context_is_the_topmost_thing_open() {
    let none = (false, false);
    assert_eq!(
        Context::of(false, false, none, false, none),
        Context::Battle
    );
    // A line typed in the chat (E24 M8), under whatever opens over the battle.
    let typing = (false, true);
    assert_eq!(
        Context::of(false, false, none, false, typing),
        Context::Chat
    );
    let aim = (true, true);
    assert_eq!(Context::of(false, false, none, false, aim), Context::Aim);
    assert_eq!(Context::of(false, false, none, true, aim), Context::Book);
    assert_eq!(
        Context::of(false, false, (false, true), true, aim),
        Context::Options
    );
    assert_eq!(
        Context::of(false, false, (true, true), true, aim),
        Context::Stats
    );
    assert_eq!(
        Context::of(false, true, (true, true), true, typing),
        Context::Message
    );
    assert_eq!(Context::of(true, true, none, false, none), Context::Result);
}

#[test]
fn a_line_typed_takes_the_keys_before_the_battles_and_the_windows() {
    // E24 M8 (design-m8 §8.55): Tab opens the chat's edit over the battle alone; while a line is
    // typed its keys are the edit's, F2 and F3 whispers, the battle's letters nothing.
    let keys = Keys::original();
    let on = |context, key| keys.command(context, false, key);
    assert_eq!(
        on(Context::Battle, "Tab"),
        Some(Command::Chat(ChatKey::Open))
    );
    assert_eq!(on(Context::Book, "Tab"), None);
    let whisper = |c| Some(Command::Chat(ChatKey::Whisper(c)));
    assert_eq!(on(Context::Chat, "F2"), whisper(1));
    assert_eq!(on(Context::Chat, "F8"), whisper(7));
    assert_eq!(
        on(Context::Battle, "F2"),
        Some(Command::Window(Window::Music))
    );
    assert_eq!(
        on(Context::Chat, "Return"),
        Some(Command::Chat(ChatKey::Send))
    );
    assert_eq!(on(Context::Chat, "A"), None);
    // The window's own that no key of the edit takes still work.
    assert_eq!(
        on(Context::Chat, "F11"),
        Some(Command::Window(Window::Fullscreen))
    );
}

#[test]
fn a_users_file_rebinds_the_battles_keys() {
    let keys = Keys::with_file(
        "[battle]\npause = [\"P\"]\nlog-up = [\"Ctrl+Up\"]\nbook-close = [\"B\"]\n\
         surrender = [\"Ctrl+S\"]\n[map]\npause = [\"Q\"]",
    )
    .unwrap();
    let on = |context, ctrl, key| keys.command(context, ctrl, key);
    // Pause works whatever is open.
    assert_eq!(
        on(Context::Book, false, "P"),
        Some(Command::Window(Window::Pause))
    );
    assert_eq!(on(Context::Battle, true, "F5"), None);
    assert_eq!(on(Context::Battle, false, "Q"), None);
    assert_eq!(on(Context::Battle, true, "Up"), Some(Command::LogUp));
    assert_eq!(on(Context::Battle, false, "Up"), None);
    assert_eq!(
        on(Context::Battle, true, "S"),
        Some(Command::Button(panel::SURRENDER))
    );
    assert_eq!(
        on(Context::Book, false, "B"),
        Some(Command::Book(book::Key::Close))
    );
    assert_eq!(on(Context::Book, false, "Escape"), None);
    // A key the book takes cannot work whatever is open, nor one the battle's buttons take twice:
    // the default one gives way.
    let taken = |file: &str| Keys::with_file(file).unwrap().yielded().to_vec();
    assert_eq!(
        taken("[battle]\nmusic = [\"Left\"]"),
        ["Left is `music`'s, no longer `book-previous`'s"]
    );
    assert_eq!(
        taken("[battle]\nwait = [\"Space\"]"),
        ["Space is `wait`'s, no longer `defend`'s"]
    );
    // A key of the battle's and the book's at once is fine.
    assert!(Keys::with_file("[battle]\nbook-next = [\"S\"]").is_ok());
}
