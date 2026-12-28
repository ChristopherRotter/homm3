//! What the battle's chat draws, from the shipped layout.

use alloc::string::ToString;
use alloc::vec::Vec;

use h3_ui::chat::ChatKey;
use h3_ui::ui;

use super::Shown;
use crate::scene::Draw;
use crate::scene::tests::layout;

#[test]
fn the_lines_lie_over_the_field_and_the_edit_over_the_log_while_a_line_is_typed() {
    let layout = layout().chat;
    let mut chat = Shown::default();
    assert_eq!(
        (chat.lines(&layout), chat.edit(&layout)),
        (None, Vec::new())
    );
    chat.lines = ["<S>:9 seconds.", "Bob: hi"]
        .map(ToString::to_string)
        .into();
    let lines = Draw::Dialog(ui::Draw::Label {
        item: layout.lines.clone(),
        x: 75,
        y: 100,
        text: "<S>:9 seconds.\nBob: hi".to_string(),
        disabled: false,
    });
    assert_eq!(chat.lines(&layout), Some(lines));
    // Tab, two letters: the edit's picture over the log's item, the text three pixels in.
    chat.edit.key(ChatKey::Open);
    chat.edit.typed('g');
    chat.edit.typed('o');
    let edit = [
        ui::Draw::Picture {
            picture: "cRollovr.pcx".to_string(),
            x: 214,
            y: 563,
            player: None,
            size: Some([400, 32]),
        },
        ui::Draw::Edit {
            item: layout.edit.clone(),
            x: 217,
            y: 563,
            text: "go".to_string(),
            caret: Some(2),
        },
    ];
    assert_eq!(chat.edit(&layout), edit.map(Draw::Dialog));
}
