//! What a dig tells (E24 L8, design-last §9.81): each refusal's box, the empty hole's, the Grail's
//! two, and whether the hero is lifted before them.

use h3_map_view::adventure_options::DIG;
use h3_protocol::wire::game::Pos;
use h3_ui::message::Style;

use super::*;

/// The boxes' texts of `told` and the dig, its texts their keys.
fn told(told: Result<Vec<GameEvent>, Undug>) -> (Vec<String>, Dig) {
    let mut texts = Vec::new();
    let laid = {
        let dir = crate::files::default_map();
        let layout = crate::files::load_layout(&dir).unwrap();
        let glyph = h3_assets::fnt::Glyph {
            left: 0,
            width: 8,
            right: 0,
            pixels: Vec::new(),
        };
        let font = h3_assets::fnt::Font {
            height: 16,
            y_offset: 0,
            glyphs: vec![glyph; 256],
        };
        let fonts = (&font, &font);
        let colours = (0, Bugs::Fixed);
        Arc::new(h3_ui::message::layout(
            &layout.message,
            fonts,
            "a",
            Style::Ok,
            None,
            colours,
        ))
    };
    let mut lay = |text: &str| {
        texts.push(text.to_owned());
        Ok(Arc::clone(&laid))
    };
    let facts = (Sighted::default(), Some(300), (7, true));
    let dig = dig(&told, &Catalogue::default(), &mut lay, facts).unwrap();
    assert_eq!(dig.boxes.len(), texts.len());
    (texts, dig)
}

fn dug(found: Option<bool>) -> Vec<GameEvent> {
    let at = Pos {
        x: 1,
        y: 2,
        level: 0,
    };
    vec![GameEvent::Adventure {
        event: AdventureEvent::Dug {
            hero: 0,
            hole: None,
            at,
            found,
        },
    }]
}

#[test]
fn a_dig_s_boxes_and_whether_the_hero_is_lifted_before_them() {
    let refusals = [
        (AdventureReject::NotFullDay {}, DIG[0], false),
        (AdventureReject::BackpackFull {}, DIG[1], false),
        (AdventureReject::Water {}, DIG[2], true),
        (AdventureReject::NotDiggable {}, DIG[3], true),
    ];
    for (why, key, lifts) in refusals {
        let (texts, dig) = told(Err(Undug::Game(why)));
        assert_eq!(
            (texts, dig.lifts, dig.dug),
            (vec![key.to_owned()], lifts, None)
        );
    }
    // One the original has no box for.
    for why in [
        Undug::Game(AdventureReject::EmptyPath {}),
        Undug::Other("over".to_owned()),
    ] {
        let (texts, dig) = told(Err(why));
        assert!(texts.is_empty() && dig == Dig::default());
    }
    let (texts, dig) = told(Ok(dug(Some(false))));
    assert_eq!((texts, dig.lifts), (vec![DIG[5].to_owned()], true));
    let taken = dig.dug.unwrap();
    assert_eq!((taken.found, taken.sample), (false, Some(300)));
    assert_eq!((taken.points, taken.can_move), (7, true));
    let (texts, dig) = told(Ok(dug(Some(true))));
    assert_eq!(texts.len(), 2);
    assert!(texts[0].starts_with(DIG[4]) && dig.dug.unwrap().found);
}

#[test]
fn a_box_that_does_not_lay_out_is_told() {
    let mut lay = |_: &str| Err("no font".to_owned());
    let facts = (Sighted::default(), None, (0, false));
    let told = dig(&Ok(dug(None)), &Catalogue::default(), &mut lay, facts);
    assert_eq!(told, Err("no font".to_owned()));
}
