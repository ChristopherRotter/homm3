//! The chat's edit: its keys and the line they send.

use alloc::string::ToString as _;
use alloc::vec::Vec;

use super::{ChatEdit, ChatKey, Sent};
use crate::edit::Caret;

fn type_in(edit: &mut ChatEdit, text: &str) {
    for c in text.chars() {
        edit.typed(c);
    }
}

#[test]
fn tab_opens_the_edit_and_enter_or_a_colour_s_key_sends_its_line() {
    let mut edit = ChatEdit::new(127);
    // Closed: nothing but Tab.
    type_in(&mut edit, "lost");
    assert_eq!(edit.key(ChatKey::Send), None);
    assert_eq!(edit.open(), None);
    assert_eq!(edit.key(ChatKey::Open), None);
    assert!(edit.open().is_some_and(crate::edit::Edit::focused));
    // An empty line sends nothing and stays open; a second Tab does nothing.
    assert_eq!(edit.key(ChatKey::Send), None);
    assert_eq!(edit.key(ChatKey::Whisper(1)), None);
    assert_eq!(edit.key(ChatKey::Open), None);
    type_in(&mut edit, "helo");
    assert_eq!(edit.key(ChatKey::Caret(Caret::Left)), None);
    edit.typed('l');
    let sent = Sent {
        to: None,
        text: "hello".to_string(),
    };
    assert_eq!(edit.key(ChatKey::Send), Some(sent));
    assert_eq!(edit.open(), None);
    // The next line is a new one, whispered by a colour's key.
    edit.key(ChatKey::Open);
    type_in(&mut edit, "psst");
    let sent = Sent {
        to: Some(1),
        text: "psst".to_string(),
    };
    assert_eq!(edit.key(ChatKey::Whisper(1)), Some(sent));
    // Escape closes it, its line there again at the next Tab.
    edit.key(ChatKey::Open);
    assert_eq!(edit.open().map(crate::edit::Edit::text), Some(""));
    type_in(&mut edit, "wai");
    assert_eq!(edit.key(ChatKey::Cancel), None);
    assert_eq!(edit.open(), None);
    edit.key(ChatKey::Open);
    type_in(&mut edit, "t");
    assert_eq!(edit.open().map(crate::edit::Edit::text), Some("wait"));
    // The map's and the exchange screen's: gone.
    let mut edit = ChatEdit::new(127).emptied();
    edit.key(ChatKey::Open);
    type_in(&mut edit, "wai");
    edit.key(ChatKey::Cancel);
    edit.key(ChatKey::Open);
    assert_eq!(edit.open().map(crate::edit::Edit::text), Some(""));
}

#[test]
fn every_key_has_a_name_and_the_original_s_key() {
    let all: Vec<_> = ChatKey::all().into_iter().map(ChatKey::name_key).collect();
    assert_eq!(all.len(), 17);
    let named = |n: usize| (all[n].0.as_str(), all[n].1.as_str());
    assert_eq!(named(0), ("chat-open", "Tab"));
    assert_eq!(named(3), ("chat-whisper-1", "F1"));
    assert_eq!(named(16), ("chat-backspace", "BackSpace"));
}
