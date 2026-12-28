use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use h3_assets::def::{Def as File, Encoding, Frame, FrameRef, Group};
use h3_assets::fnt::Glyph;
use h3_assets::palette::{Palette, Rgb};

use super::*;

/// A font whose every glyph advances 8, 16 high.
fn font() -> Font {
    let glyph = Glyph {
        left: 0,
        width: 8,
        right: 0,
        pixels: Vec::new(),
    };
    Font {
        height: 16,
        y_offset: 0,
        glyphs: vec![glyph; 256],
    }
}

fn look() -> MessageLayout {
    MessageLayout {
        background: "diboxbck.pcx".to_string(),
        frame: "dialgbox.def".to_string(),
        button_back: "Box64x30.pcx".to_string(),
        ok: "iOkay.def".to_string(),
        cancel: "iCancel.def".to_string(),
        font: "medfont.fnt".to_string(),
        caption_font: "smalfont.fnt".to_string(),
        font_palette: "game.pal".to_string(),
        spell_pictures: "spellScr.def".to_string(),
        resources: "resour82.def".to_string(),
        cursor: "crdeflt.def".to_string(),
    }
}

/// A DEF whose group `group` holds the frames `[left, top, width, height]`.
fn sprite(group: u32, frames: &[[i32; 4]]) -> Sprite {
    let refs = (0..frames.len() as u32).map(|offset| FrameRef {
        name: offset.to_string(),
        offset,
    });
    let decoded = frames.iter().map(|&[left, top, width, height]| Frame {
        encoding: Encoding::Raw,
        full_width: 450,
        full_height: 400,
        left,
        top,
        width: width as u32,
        height: height as u32,
        pixels: Vec::new(),
        runs: Vec::new(),
        short_header: false,
    });
    Sprite {
        def: File {
            kind: 0x42,
            width: 450,
            height: 400,
            palette: Palette([Rgb { r: 0, g: 0, b: 0 }; 256]),
            groups: vec![Group {
                id: group,
                frames: refs.collect(),
            }],
        },
        frames: (0..).zip(decoded).collect(),
    }
}

fn items(wait: &Wait) -> (Label, Def) {
    let mut end = wait.message.dialog.items.iter().rev();
    match (end.next(), end.next()) {
        (Some(Item::Def(d)), Some(Item::Label(l))) => (l.clone(), d.clone()),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_box_is_the_text_over_the_creature_s_frames() {
    // Ten letters are 80 wide, rounded up to 128 and 40 more; one line of 16 and 40 more. The
    // frames' box from the first's corner: x -4 to 70, y -2 to 90.
    let frames = [[100, 50, 60, 90], [96, 48, 74, 80], [110, 60, 60, 30]];
    let sprite = sprite(0, &frames);
    let wait = layout(
        &look(),
        &font(),
        "Waiting...",
        ("CPKMAN.def", &sprite),
        (3, Bugs::Fixed),
    )
    .unwrap();
    assert_eq!(wait.frames, 3);
    let (w, h) = (168, 56 + 20 + 2 + 92 + 20);
    let dialog = &wait.message.dialog;
    assert_eq!(dialog.place, [(800 - w) / 2, (600 - h) / 2]);
    assert_eq!(dialog.shadow, Some([192, 192]));
    let (text, creature) = items(&wait);
    assert_eq!((text.at, text.size), ([20, 40], [w - 40, h - 40]));
    assert_eq!(wait.message.shown.texts[&TEXT], "Waiting...");
    assert_eq!(creature.id, CREATURE);
    assert_eq!(creature.def.as_deref(), Some("CPKMAN.def"));
    assert_eq!(creature.at, [(w - 74) / 2 - 100, 56 + 20 + 2 - 50]);
    assert_eq!((creature.size, creature.creature), ([0, 0], true));
    // The frame's pieces in the player's colours, nothing else.
    let pieces = &wait.message.shown.players;
    assert!(!pieces.is_empty() && pieces.values().all(|&p| p == 3));
    assert!(!pieces.contains_key(&CREATURE));
}

#[test]
fn a_long_text_wraps_and_a_wide_creature_widens_the_box() {
    let text = ["word"; 20].join(" ");
    let sprite = sprite(0, &[[0, 0, 500, 100]]);
    let wait = layout(
        &look(),
        &font(),
        &text,
        ("CDRGN.def", &sprite),
        (0, Bugs::Original),
    )
    .unwrap();
    let (label, _) = items(&wait);
    assert_eq!(label.size[0], 500);
    // Three lines of eight words' 312 wide: the text's box 48 + 40 high, 20, the creature, 20.
    assert_eq!(label.size[1], 48 + 40 + 20 + 100 + 20 - 40);
}

#[test]
fn a_def_without_a_group_0_gives_no_box() {
    let sprite = sprite(2, &[[0, 0, 10, 10]]);
    let look = look();
    let made = layout(&look, &font(), "x", ("A.def", &sprite), (0, Bugs::Fixed));
    assert_eq!(made, None);
}
