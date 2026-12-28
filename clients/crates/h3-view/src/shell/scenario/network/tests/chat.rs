//! The chat: its switch, its lines and their bar, its edit in both profiles, its sounds.

use h3_ui::edit::{Caret, Scan};

use super::super::super::{DESCRIPTION, LOSS, VICTORY};
use super::super::chat::{HELD, ROOM};
use super::*;

fn send(s: &mut Scenario, text: &str) {
    for c in text.chars() {
        assert!(s.typed(c).changed);
    }
    s.key(None, Some(Command::Dialog(BEGIN)), "Return");
    s.key_up("Return");
}

#[test]
fn the_chat_shows_in_the_description_s_place() {
    let mut table = Table::two();
    let s = table.screen(0);
    // Shown at the opening: the switch says Hide, the description, the goals' texts and marks not
    // drawn.
    assert!(s.chatting());
    assert_eq!(label(s, CHAT).as_deref(), Some("Hide Chat"));
    for id in [DESCRIPTION, VICTORY, LOSS, 105] {
        assert_eq!(label(s, id), None, "{id}");
    }
    assert_eq!(frame(s, "scnrvict.def", [420, 308]), None);
    assert_eq!(label(s, 182).as_deref(), Some("Ann\nBob\n"));
    assert_eq!(label(s, 1201).as_deref(), Some(""));
    assert!(s.typing());
    // The edit's picture, 70 wide, beside itself over the edit's 334.
    let strip = |s: &Scenario| -> Vec<(i32, i32)> {
        let pieces = s.dialog.items.iter().filter_map(|i| match i {
            Item::Picture(p) if p.picture == "ircentry.pcx" => Some((p.at[0], p.size?[0])),
            _ => None,
        });
        pieces.filter(|_| !s.state(1200).hidden).collect()
    };
    let whole = [(415, 70), (485, 70), (555, 70), (625, 70), (695, 54)];
    assert_eq!(strip(s), whole);
    // Tab hides it: the reverse, no edit.
    s.key(None, Some(Command::Dialog(CHAT)), "Tab");
    s.key_up("Tab");
    assert!(!s.chatting() && !s.typing());
    assert_eq!(label(s, CHAT).as_deref(), Some("Show Chat"));
    assert_eq!(label(s, DESCRIPTION).as_deref(), Some("A map."));
    assert_eq!(label(s, 182), None);
    assert!(strip(s).is_empty());
    assert_eq!(frame(s, "scnrvict.def", [420, 308]), Some(11));
    // The keys are the dialog's again: A the options.
    s.key(None, Some(Command::Dialog(ADVANCED)), "A");
    s.key_up("A");
    assert!(s.advanced_showing());
    click(s, CHAT);
    assert!(s.chatting());
}

#[test]
fn a_line_shows_here_at_once_and_at_the_others() {
    let mut table = Table::two();
    let s = table.screen(0);
    s.take_sounds();
    s.take_asks();
    // The keys are the edit's: S types, Enter sends, Escape empties, the rest nothing.
    s.key(None, Some(Command::Dialog(LIST)), "S");
    s.key_up("S");
    assert_eq!(s.panel(), Panel::None);
    send(s, "hello Bob");
    assert_eq!(s.take_asks(), [Ask::Say(String::from("hello Bob"))]);
    assert_eq!(s.take_sounds(), [ChatSound::Line]);
    assert_eq!(s.chat_lines().last().unwrap(), "Ann: hello Bob");
    // Refused by the server all the same: said so under it.
    assert!(s.unsaid().changed);
    assert_eq!(s.take_sounds(), [ChatSound::System]);
    assert_eq!(s.chat_lines().last().unwrap(), "<S>Unsaid");
    // Nothing of an empty line.
    send(s, "");
    assert!(s.take_asks().is_empty());
    send(s, "again");
    table.pass();
    let s = table.screen(1);
    assert_eq!(s.chat_lines(), ["Ann: again"]);
    for c in "abd".chars() {
        s.typed(c);
    }
    // A key of no command is the edit's too: its character comes as text.
    assert_eq!(s.key(None, None, "d"), Did::CHANGED);
    s.key(None, Some(Command::Edit(Caret::Left)), "Left");
    s.typed('c');
    let edit = |s: &Scenario| s.network.as_ref().unwrap().chat.edit.text().to_string();
    assert_eq!(edit(s), "abcd");
    let drawn = s
        .draws("P")
        .iter()
        .any(|d| matches!(d, Draw::Edit { text, caret: Some(3), .. } if text == "abcd"));
    assert!(drawn);
    let did = s.key(None, Some(Command::Dialog(BACK)), "Escape");
    assert_eq!(did.ended, None);
    assert_eq!(edit(s), "");
    // The room is 126 characters.
    for _ in 0..200 {
        s.typed('m');
    }
    assert_eq!(edit(s).len(), ROOM - 1);
}

#[test]
fn the_word_ping_is_answered_and_no_line() {
    let mut table = Table::two();
    let s = table.screen(1);
    s.take_sounds();
    send(s, "PiNg");
    assert!(s.chat_lines().is_empty());
    table.pass();
    assert_eq!(table.asked.last(), Some(&(1, Ask::Ping)));
    assert_eq!(table.screen(1).chat_lines(), ["Server: ping=12ms"]);
}

#[test]
fn the_original_s_profile_types_by_the_scan_codes() {
    let mut table = Table::two_in(Bugs::Original);
    let s = table.screen(0);
    s.take_asks();
    for code in [0x23, 0x17] {
        assert!(s.key(Some(Scan::plain(code)), None, "x").changed);
    }
    // F1 sends as Enter does: the handler ignores the whisper's colour.
    s.key(Some(Scan::plain(0x3B)), None, "F1");
    assert_eq!(s.take_asks(), [Ask::Say(String::from("hi"))]);
    s.key(Some(Scan::plain(0x23)), None, "h");
    s.key(Some(Scan::plain(0x01)), None, "Escape");
    s.key(Some(Scan::plain(0x1C)), None, "Return");
    assert!(s.take_asks().is_empty());
    s.key(Some(Scan::plain(0x0F)), Some(Command::Dialog(CHAT)), "Tab");
    s.key_up("Tab");
    assert!(!s.chatting());
}

#[test]
fn the_lines_are_the_newest_eight_wrapped_and_the_bar_goes_back() {
    let mut table = Table::two();
    let s = table.screen(1);
    s.said("Ann", "0");
    assert_eq!(label(s, 179).as_deref(), Some("Ann: 0"));
    for k in 1..10 {
        s.said("Ann", &format!("{k}"));
    }
    let shown = |s: &Scenario| {
        let text = label(s, 179).unwrap();
        text.lines().map(String::from).collect::<Vec<_>>()
    };
    assert_eq!(shown(s).len(), 8);
    assert_eq!(shown(s)[0], "Ann: 2");
    // A line wrapped in two (315 pixels of 5 each) counts twice.
    s.said("Ann", &["word"; 14].join(" "));
    assert_eq!(shown(s).len(), 7);
    // The bar dragged to its top: the first line alone; a new line leaves it there.
    let bar = [741, 200];
    assert!(s.press(bar).changed);
    assert!(s.moved([741, 152]).changed);
    s.key(None, Some(Command::Dialog(CHAT)), "Tab");
    assert_eq!(s.right([600, 300]), Did::default());
    assert!(s.right_release().changed);
    assert_eq!(shown(s), ["Ann: 0"]);
    s.said("Ann", "new");
    assert_eq!(shown(s), ["Ann: 0"]);
    // Its right press is its help, the lines' theirs.
    s.right(bar);
    assert_eq!(s.over, Over::Help(336));
    s.right_release();
    s.right([500, 200]);
    assert_eq!(s.over, Over::Help(179));
    s.right_release();
    // Down to the newest: the next line takes it along; twenty are held.
    s.press(bar);
    s.moved([741, 240]);
    s.release();
    for k in 0..30 {
        s.said("Ann", &format!("n{k}"));
    }
    assert_eq!(s.chat_lines().len(), HELD);
    assert_eq!(shown(s).last().unwrap(), "Ann: n29");
}

#[test]
fn the_lines_without_the_font_s_metrics_count_one_each() {
    let mut table = Table::two();
    let s = table.screen(1);
    s.texts.description_font = None;
    for _ in 0..9 {
        s.said("Ann", &["word"; 14].join(" "));
    }
    assert_eq!(label(s, 179).unwrap().lines().count(), 8);
}

#[test]
fn the_chat_s_samples_have_their_files() {
    let files = ChatSound::ALL.map(ChatSound::file);
    assert_eq!(
        files,
        ["chat.wav", "playcome.wav", "playexit.wav", "sysmsg.wav"]
    );
    let look = parse_layout(LAYOUT).unwrap().scenario.chat;
    let names = chat_names(&look);
    for name in [
        "gspbut2.def",
        "CHATPLUG.pcx",
        "selslide.pcx",
        "ircentry.pcx",
    ] {
        assert!(names.contains(&String::from(name)), "{name}");
    }
}

#[test]
fn the_mouse_wheel_scrolls_the_lines_in_the_client_s_profile() {
    const LINES: [i32; 2] = [560, 200];
    let mut table = Table::two();
    let s = table.screen(0);
    // Nothing to scroll yet.
    assert!(!s.wheel(LINES, 1).changed && !s.wheel(LINES, -1).changed);
    for k in 0..12 {
        s.said("Bob", &format!("line {k}"));
    }
    let shown = |s: &Scenario| {
        let text = label(s, 179).unwrap();
        let last = text.rsplit("line ").next().unwrap().to_string();
        (text.lines().count(), last)
    };
    assert_eq!(shown(s), (8, String::from("11")));
    // Three lines a notch, back to the oldest page (Bob's arrival first), forward to the newest.
    assert!(s.wheel(LINES, 1).changed);
    assert_eq!(shown(s), (8, String::from("8")));
    assert!(s.wheel(LINES, 5).changed);
    assert_eq!(shown(s), (8, String::from("6")));
    assert!(!s.wheel(LINES, 1).changed);
    // A new line does not take it along, as with the bar.
    s.said("Bob", "line 12");
    assert_eq!(shown(s), (8, String::from("6")));
    // Over the bar as well, not elsewhere, under a box or with the chat hidden.
    let bar = s.dialog.item(389).unwrap().area().unwrap();
    let bar = [bar.0[0] + 4, bar.0[1] + 30];
    assert!(s.wheel(bar, -1).changed);
    assert_eq!(shown(s), (8, String::from("9")));
    assert!(!s.wheel([100, 300], -1).changed && !s.wheel([560, 20], -1).changed);
    s.right(LINES);
    assert!(!s.wheel(LINES, -1).changed);
    s.right_release();
    click(s, CHAT);
    assert!(!s.wheel(LINES, -1).changed);
    click(s, CHAT);
    // Held by the mouse, the bar is its own.
    s.press(bar);
    assert!(!s.wheel(LINES, 1).changed);
    s.release();
    assert!(s.wheel(LINES, -9).changed);
    assert_eq!(shown(s), (8, String::from("12")));
    assert!(
        !crate::shell::menu::Front::Scenario(Box::new(s.clone()))
            .wheel(LINES, -1)
            .changed
    );
    // The original takes no wheel; another screen has no chat.
    let mut table = Table::two_in(Bugs::Original);
    let s = table.screen(0);
    for _ in 0..12 {
        s.said("Bob", "a line");
    }
    assert!(!s.wheel(LINES, 1).changed);
    assert!(!base(maps(), Bugs::Fixed).wheel(LINES, 1).changed);
}
