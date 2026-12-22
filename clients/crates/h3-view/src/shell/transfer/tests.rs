use alloc::borrow::ToOwned;

use h3_ui::ui::Draw;

use super::*;
use crate::shell::look::parse_layout;

const LAYOUT: &str = include_str!("../../../../../layouts/shell.toml");

#[test]
fn the_clip_steps_by_twentieths_from_its_first_frame() {
    let frame = |done| Transfer::new(true, done, 1_000).frame();
    assert_eq!([0, 49, 50, 99, 100, 149].map(frame), [0, 0, 0, 0, 1, 1]);
    assert_eq!(
        [500, 949, 950, 999, 1_000, 2_000].map(frame),
        [9, 17, 18, 18, 19, 19]
    );
    // Nothing to send is all of it.
    assert_eq!(Transfer::new(false, 0, 0).frame(), 19);
}

#[test]
fn the_share_is_told_in_whole_percent_a_half_to_the_even_one() {
    let percent = |done, whole| Transfer::new(false, done, whole).percent();
    assert_eq!(percent(0, 7), 0);
    assert_eq!(percent(1, 3), 33);
    assert_eq!(percent(2, 3), 67);
    assert_eq!(
        (percent(1, 200), percent(3, 200), percent(5, 200)),
        (0, 2, 2)
    );
    assert_eq!((percent(200, 200), percent(0, 0)), (100, 100));
}

#[test]
fn the_text_stands_over_the_clip_in_the_corner() {
    let look = parse_layout(LAYOUT).unwrap().transfer;
    assert_eq!(look.clip, "ProgressBar.smk");
    assert_eq!((look.text.at, look.text.size), ([622, 403], [160, 160]));
    let texts = TransferTexts {
        sending: "Sending".to_owned(),
        receiving: "Receiving".to_owned(),
    };
    let said = |sending| {
        let Draw::Label { x, y, text, .. } = Transfer::new(sending, 1, 4).draw(&look, &texts)
        else {
            panic!("no label");
        };
        (x, y, text)
    };
    assert_eq!(said(true), (622, 403, "Sending\n25%".to_owned()));
    assert_eq!(said(false), (622, 403, "Receiving\n25%".to_owned()));
}
