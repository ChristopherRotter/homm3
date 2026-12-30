use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use super::*;

/// A viewer's commands for the tests: two of a kind, two alone, one taken only with a dialog open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Test {
    Go(u8),
    Pause,
    Quit,
    Close,
}

/// Where the test viewer takes its keys: its screen, or a dialog over it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Over {
    Nothing,
    Dialog,
}

fn chords(texts: &[&str]) -> Vec<Chord> {
    texts.iter().map(|t| Chord::parse(t).unwrap()).collect()
}

impl Command for Test {
    type Context = Over;
    const TABLE: &'static str = "battle";

    fn all() -> Vec<Self> {
        vec![
            Self::Go(0),
            Self::Go(1),
            Self::Pause,
            Self::Quit,
            Self::Close,
        ]
    }

    fn name(self) -> String {
        match self {
            Self::Go(n) => format!("go-{n}"),
            Self::Pause => "pause".into(),
            Self::Quit => "quit".into(),
            Self::Close => "close".into(),
        }
    }

    fn defaults() -> Vec<(Self, Vec<Chord>)> {
        vec![
            (Self::Go(0), chords(&["Ctrl+Up", "Up"])),
            (Self::Go(1), chords(&["Down"])),
            (Self::Pause, chords(&["F5"])),
            (Self::Quit, chords(&["Escape"])),
            (Self::Close, chords(&["Escape", "Return"])),
        ]
    }

    fn context(self) -> Option<Over> {
        match self {
            Self::Pause => None,
            Self::Close => Some(Over::Dialog),
            _ => Some(Over::Nothing),
        }
    }
}

#[test]
fn the_defaults_are_the_viewers() {
    let keys = Keys::<Test>::original();
    let on = |ctrl, key| keys.command(Over::Nothing, ctrl, key);
    assert_eq!(on(true, "Up"), Some(Test::Go(0)));
    assert_eq!(on(false, "Up"), Some(Test::Go(0)));
    assert_eq!(on(false, "Down"), Some(Test::Go(1)));
    // A chord matches exactly: Ctrl held is another chord.
    assert_eq!(on(true, "Down"), None);
    assert_eq!(on(false, "F5"), Some(Test::Pause));
    assert_eq!(on(false, "P"), None);
    // A key gives each context's command: Escape quits, or closes the dialog; the keys without a
    // context work in both, the screen's not over a dialog.
    assert_eq!(on(false, "Escape"), Some(Test::Quit));
    assert_eq!(on(false, "Return"), None);
    let over = |key| keys.command(Over::Dialog, false, key);
    assert_eq!(over("Escape"), Some(Test::Close));
    assert_eq!(over("Return"), Some(Test::Close));
    assert_eq!(over("F5"), Some(Test::Pause));
    assert_eq!(over("Up"), None);
    // In the table's order, each command's chords in its own.
    let chords: Vec<(Test, String)> = keys
        .chords()
        .into_iter()
        .map(|(c, k)| (c, k.to_string()))
        .collect();
    assert_eq!(
        chords,
        [
            (Test::Go(0), "Ctrl+Up".to_string()),
            (Test::Go(0), "Up".to_string()),
            (Test::Go(1), "Down".to_string()),
            (Test::Pause, "F5".to_string()),
            (Test::Quit, "Escape".to_string()),
            (Test::Close, "Escape".to_string()),
            (Test::Close, "Return".to_string()),
        ]
    );
    for command in Test::all() {
        assert_eq!(Test::from_name(&command.name()), Some(command));
    }
    assert_eq!(Test::from_name("go"), None);
    // The defaults bind no key twice in one context.
    assert_eq!(Keys::with_file(""), Ok(keys));
}

#[test]
fn the_windows_own_commands_are_both_viewers() {
    let names: Vec<&str> = Window::ALL.iter().map(|w| w.name()).collect();
    assert_eq!(
        names,
        [
            "music",
            "effects",
            "pause",
            "frame",
            "restart",
            "vsync",
            "cursor",
            "fullscreen",
            "quit"
        ]
    );
    let keys: Vec<String> = Window::ALL.iter().map(|w| w.chord().to_string()).collect();
    assert_eq!(
        keys,
        [
            "F2", "F3", "Ctrl+F5", "Ctrl+F6", "Ctrl+F7", "Ctrl+F8", "F9", "F11", "Escape"
        ]
    );
    // The user, 2026-11-04 (E17 M6 T4b2a): F5 to F8 alone are the original battle's.
    let with_ctrl: Vec<Window> = Window::ALL.into_iter().filter(|w| w.ctrl()).collect();
    assert_eq!(
        with_ctrl,
        [Window::Pause, Window::Frame, Window::Restart, Window::Vsync]
    );
    assert_eq!(Window::Pause.key(), "F5");
    let everywhere: Vec<Window> = Window::ALL
        .into_iter()
        .filter(|w| !w.everywhere())
        .collect();
    assert_eq!(everywhere, [Window::Frame, Window::Restart, Window::Quit]);
    // In the table's order.
    let mut sorted = Window::ALL;
    sorted.sort_unstable();
    assert_eq!(sorted, Window::ALL);
}

#[test]
fn chords_read_and_write() {
    assert_eq!(Chord::parse("Ctrl+Up"), Ok(Chord::new(true, "Up")));
    assert_eq!(
        Chord::parse("F5"),
        Ok(Chord {
            ctrl: false,
            shift: false,
            key: "F5".into()
        })
    );
    // E27 M2 T7b: Shift chords, after Ctrl's.
    assert_eq!(
        Chord::parse("Shift+Tab"),
        Ok(Chord::new(false, "Tab").with_shift(true))
    );
    assert_eq!(
        Chord::parse("Ctrl+Shift+Up"),
        Ok(Chord::new(true, "Up").with_shift(true))
    );
    for text in ["Ctrl+Up", "F5", "Escape", "Shift+Tab", "Ctrl+Shift+Up"] {
        assert_eq!(Chord::parse(text).unwrap().to_string(), text);
    }
    for bad in [
        "",
        "Ctrl+",
        "Shift+",
        "Shift+Ctrl+Up",
        "Page Up",
        "Ctrl+Ctrl+Up",
        "Shift+Shift+Up",
    ] {
        assert_eq!(
            Chord::parse(bad),
            Err(format!("`{bad}` is not a key, or Ctrl+ and a key")),
            "{bad}"
        );
    }
}

#[test]
fn a_users_file_overrides_command_by_command() {
    let keys = Keys::<Test>::with_file(
        "# mine\n[battle]\npause = [\"Space\", \"P\", \"P\"]\nquit = []\ngo-1 = [\"Ctrl+Down\"]\n\
         [map]\npause = [\"Q\"]\n",
    )
    .unwrap();
    let on = |ctrl, key| keys.command(Over::Nothing, ctrl, key);
    assert_eq!(on(false, "Space"), Some(Test::Pause));
    assert_eq!(on(false, "P"), Some(Test::Pause));
    assert_eq!(on(false, "F5"), None);
    // The other viewer's table is its own.
    assert_eq!(on(false, "Q"), None);
    // Unbound.
    assert_eq!(on(false, "Escape"), None);
    assert_eq!(on(false, "Down"), None);
    assert_eq!(on(true, "Down"), Some(Test::Go(1)));
    // The rest kept.
    assert_eq!(on(false, "Up"), Some(Test::Go(0)));
    assert_eq!(
        keys.command(Over::Dialog, false, "Escape"),
        Some(Test::Close)
    );
    assert!(keys.chords().iter().all(|&(c, _)| c != Test::Quit));
    // An empty file, or one with the other viewer's table alone, is the defaults.
    assert_eq!(Keys::with_file(""), Ok(Keys::<Test>::original()));
    assert_eq!(
        Keys::with_file("[map]\nquit = []"),
        Ok(Keys::<Test>::original())
    );
    // A key bound in two contexts, once each.
    let both = Keys::<Test>::with_file("[battle]\nclose = [\"Up\"]").unwrap();
    assert_eq!(both.command(Over::Dialog, false, "Up"), Some(Test::Close));
    assert_eq!(both.command(Over::Nothing, false, "Up"), Some(Test::Go(0)));
}

#[test]
fn a_default_key_gives_way_to_the_users_file() {
    // E24 L8 (the review's R-l8-7): a file that binds a key the client bound to another command
    // itself since still reads; that default key goes, the command's others stay, and it is told.
    let keys = Keys::<Test>::with_file("[battle]\npause = [\"Escape\", \"Return\"]").unwrap();
    let on = |over, key| keys.command(over, false, key);
    assert_eq!(on(Over::Nothing, "Escape"), Some(Test::Pause));
    assert_eq!(on(Over::Dialog, "Return"), Some(Test::Pause));
    let told = [
        "Escape is `pause`'s, no longer `quit`'s",
        "Escape is `pause`'s, no longer `close`'s",
        "Return is `pause`'s, no longer `close`'s",
    ];
    assert_eq!(keys.yielded(), told);
    assert_eq!(
        keys.told("keys.toml"),
        format!("keys.toml; {}", told.join("; "))
    );
    // The file's own table alone gives nothing away.
    assert!(Keys::<Test>::original().yielded().is_empty());
    assert_eq!(
        Keys::<Test>::original().told("the defaults"),
        "the defaults"
    );
}

#[test]
fn a_users_file_is_checked() {
    let cases = [
        ("[battle]\npause = [", None),
        (
            "pause = [\"P\"]",
            Some("`pause` is no viewer's table; the tables: map, battle, shell".to_string()),
        ),
        (
            "battle = 1",
            Some("`battle` is not a table of commands".to_string()),
        ),
        (
            "[battle]\njump = [\"J\"]",
            Some(
                "[battle] `jump` is no command; the commands: go-0, go-1, pause, quit, close"
                    .to_string(),
            ),
        ),
        (
            "[battle]\npause = \"P\"",
            Some("[battle] `pause` is not a list of keys".to_string()),
        ),
        (
            "[battle]\npause = [1]",
            Some("[battle] `pause` is not a list of keys".to_string()),
        ),
        (
            "[battle]\npause = [\"\"]",
            Some("[battle] `pause`: `` is not a key, or Ctrl+ and a key".to_string()),
        ),
        (
            "[battle]\npause = [\"F5\"]\nquit = [\"F5\"]",
            Some("[battle] F5 is bound to both `pause` and `quit`".to_string()),
        ),
        (
            "[battle]\ngo-0 = [\"Ctrl+Up\"]\ngo-1 = [\"Ctrl+Up\"]",
            Some("[battle] Ctrl+Up is bound to both `go-0` and `go-1`".to_string()),
        ),
        // The key without a context and the dialog's.
        (
            "[battle]\npause = [\"F5\"]\nclose = [\"F5\"]",
            Some("[battle] F5 is bound to both `pause` and `close`".to_string()),
        ),
    ];
    for (text, message) in cases {
        let got = Keys::<Test>::with_file(text);
        match message {
            Some(m) => assert_eq!(got, Err(m), "{text}"),
            // The parser's own message.
            None => assert!(got.is_err(), "{text}"),
        }
    }
}

#[test]
fn the_keys_bound_are_the_adapters() {
    let known = [
        "Up",
        "Down",
        "F5",
        "Escape",
        "Return",
        "LeftCtrl",
        "RightCtrl",
    ];
    assert_eq!(Keys::<Test>::original().check(&known), Ok(()));
    let unknown = Keys::<Test>::with_file("[battle]\npause = [\"Backspace\"]").unwrap();
    assert_eq!(
        unknown.check(&known),
        Err("`pause`: Backspace: no such key; the keys: Up, Down, F5, Escape, Return".to_string())
    );
    let alone = Keys::<Test>::with_file("[battle]\npause = [\"Ctrl+LeftCtrl\"]").unwrap();
    assert_eq!(
        alone.check(&known),
        Err(
            "`pause`: Ctrl+LeftCtrl: Control is held with a key (`Ctrl+`), not bound alone"
                .to_string()
        )
    );
    // E27 M2 T7b: the Shifts likewise, and left out of the keys there are.
    let known = [known.as_slice(), &["LeftShift", "RightShift"]].concat();
    let shift = Keys::<Test>::with_file("[battle]\npause = [\"RightShift\"]").unwrap();
    assert_eq!(
        shift.check(&known),
        Err(
            "`pause`: RightShift: Shift is held with a key (`Shift+`), not bound alone".to_string()
        )
    );
    assert_eq!(
        unknown.check(&known),
        Err("`pause`: Backspace: no such key; the keys: Up, Down, F5, Escape, Return".to_string())
    );
}

#[test]
fn a_shift_chord_is_matched_exactly() {
    let keys = Keys::<Test>::with_file("[battle]\npause = [\"Shift+F5\"]").unwrap();
    let f5 = Chord::new(false, "F5");
    assert_eq!(
        keys.chord_command(Over::Nothing, &f5.clone().with_shift(true)),
        Some(Test::Pause)
    );
    assert_eq!(keys.chord_command(Over::Nothing, &f5), None);
    assert_eq!(keys.command(Over::Nothing, false, "F5"), None);
    // Up is Go(0)'s alone, not with Shift.
    let up = Chord::new(false, "Up").with_shift(true);
    assert_eq!(keys.chord_command(Over::Nothing, &up), None);
}

/// A viewer that asks two contexts for one key down (E27 M2's review: the shell's edit before its
/// dialog), and one apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Typing {
    Home,
    Next,
    Back,
}

/// Where it takes its keys: an edit, its dialog's ring (asked after the edit), a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Edit,
    Ring,
    Menu,
}

impl Command for Typing {
    type Context = Field;
    const TABLE: &'static str = "shell";

    fn all() -> Vec<Self> {
        vec![Self::Home, Self::Next, Self::Back]
    }

    fn name(self) -> String {
        match self {
            Self::Home => "home".into(),
            Self::Next => "next".into(),
            Self::Back => "back".into(),
        }
    }

    fn defaults() -> Vec<(Self, Vec<Chord>)> {
        vec![
            (Self::Home, chords(&["Home"])),
            (Self::Next, chords(&["Tab"])),
            (Self::Back, chords(&["Escape"])),
        ]
    }

    fn context(self) -> Option<Field> {
        Some(match self {
            Self::Home => Field::Edit,
            Self::Next => Field::Ring,
            Self::Back => Field::Menu,
        })
    }

    fn asked_together(a: Field, b: Field) -> bool {
        a == b
            || matches!(
                (a, b),
                (Field::Edit, Field::Ring) | (Field::Ring, Field::Edit)
            )
    }
}

#[test]
fn contexts_asked_together_share_no_chord() {
    // The edit's key on the ring's Tab would shadow it: refused, and the default one gives way,
    // either way round.
    assert_eq!(
        Keys::<Typing>::with_file("[shell]\nhome = [\"F5\"]\nnext = [\"F5\"]"),
        Err("[shell] F5 is bound to both `home` and `next`".to_string())
    );
    for (file, taken) in [
        (
            "[shell]\nhome = [\"Tab\"]",
            "Tab is `home`'s, no longer `next`'s",
        ),
        (
            "[shell]\nnext = [\"Home\"]",
            "Home is `next`'s, no longer `home`'s",
        ),
    ] {
        assert_eq!(Keys::<Typing>::with_file(file).unwrap().yielded(), [taken]);
    }
    // A menu's key is never asked with the edit's.
    let file = "[shell]\nhome = [\"Escape\"]\nback = [\"Escape\"]";
    let keys = Keys::<Typing>::with_file(file).unwrap();
    assert_eq!(
        keys.command(Field::Edit, false, "Escape"),
        Some(Typing::Home)
    );
    assert_eq!(
        keys.command(Field::Menu, false, "Escape"),
        Some(Typing::Back)
    );
    // The default: a context asked alone (the test viewer's dialog and screen share Escape).
    assert!(Test::asked_together(Over::Dialog, Over::Dialog));
    assert!(!Test::asked_together(Over::Nothing, Over::Dialog));
}

/// A viewer with a context that shadows the everywhere commands (E24 M8 T5b2c4b: the map's chat
/// edit, its F1 to F8 before the window's own F2 and F3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Chatting {
    Whisper,
    Scroll,
    Music,
}

/// Where it takes its keys: the chat edit, or the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    Chat,
    Map,
}

impl Command for Chatting {
    type Context = Line;
    const TABLE: &'static str = "map";

    fn all() -> Vec<Self> {
        vec![Self::Whisper, Self::Scroll, Self::Music]
    }

    fn name(self) -> String {
        match self {
            Self::Whisper => "whisper".into(),
            Self::Scroll => "scroll".into(),
            Self::Music => "music".into(),
        }
    }

    fn defaults() -> Vec<(Self, Vec<Chord>)> {
        vec![
            (Self::Whisper, chords(&["F2"])),
            (Self::Scroll, chords(&["Up"])),
            (Self::Music, chords(&["F2"])),
        ]
    }

    fn context(self) -> Option<Line> {
        match self {
            Self::Whisper => Some(Line::Chat),
            Self::Scroll => Some(Line::Map),
            Self::Music => None,
        }
    }

    fn shadows(context: Line) -> bool {
        context == Line::Chat
    }
}

#[test]
fn a_shadowing_context_shares_a_chord_with_an_everywhere_command() {
    // The chat's F2 before the music's: its context's command first, elsewhere the music's.
    let keys = Keys::<Chatting>::with_file("[map]").unwrap();
    assert_eq!(
        keys.command(Line::Chat, false, "F2"),
        Some(Chatting::Whisper)
    );
    assert_eq!(keys.command(Line::Map, false, "F2"), Some(Chatting::Music));
    // A context that does not shadow still shares none with an everywhere command.
    assert_eq!(
        Keys::<Chatting>::with_file("[map]\nscroll = [\"F3\"]\nmusic = [\"F3\"]"),
        Err("[map] F3 is bound to both `scroll` and `music`".to_string())
    );
    // The chat's and the map's never asked together; the default shadows nothing.
    assert_eq!(
        Keys::<Chatting>::with_file("[map]\nwhisper = [\"F3\"]\nscroll = [\"F3\"]")
            .map(|k| k.command(Line::Map, false, "F3")),
        Ok(Some(Chatting::Scroll))
    );
    assert!(!Test::shadows(Over::Dialog));
}

#[test]
fn a_command_taken_out_leaves_its_chord_to_the_next() {
    // E24's last task: play's battles without the viewers' quit.
    let keys = Keys::<Test>::original().without(Test::Quit);
    assert_eq!(keys.command(Over::Nothing, false, "Escape"), None);
    assert_eq!(
        keys.command(Over::Dialog, false, "Escape"),
        Some(Test::Close)
    );
    assert!(keys.chords().iter().all(|(c, _)| *c != Test::Quit));
    let pause = keys.command(Over::Nothing, false, "F5");
    assert_eq!(pause, Some(Test::Pause));
}
