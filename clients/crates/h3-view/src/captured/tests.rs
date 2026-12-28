//! The captured artifacts' message's tests (E17 M6 T5e), on an invented pack.

use alloc::string::ToString;
use alloc::vec;

use h3_ui::text::pack::Pack;

use super::*;

fn told(won: bool, taken: &[u16]) -> Vec<Told> {
    let pack = r#"{ "result": { "captured": "Taken:" }, "artifact": { "7": "Axe", "93": "Orb" } }"#;
    let catalogue = Catalogue {
        packs: vec![Pack::from_json("en", pack).unwrap()],
    };
    boxes(&catalogue, won, taken, ("artifact.def", [44, 44]))
}

#[test]
fn the_artifacts_taken_show_eight_a_box_in_their_order_under_one_text() {
    let one = told(true, &[93, 7]);
    let picture = |frame: u32, caption: &str| Picture {
        def: "artifact.def".to_string(),
        frame,
        size: [44, 44],
        caption: caption.to_string(),
    };
    assert_eq!(
        one,
        [Told {
            text: "Taken:".to_string(),
            pictures: vec![picture(93, "Orb"), picture(7, "Axe")],
        }]
    );
    let many: Vec<u16> = (10..27).collect();
    let boxes = told(true, &many);
    let counts: Vec<usize> = boxes.iter().map(|b| b.pictures.len()).collect();
    assert_eq!(counts, [8, 8, 1]);
    assert!(boxes.iter().all(|b| b.text == "Taken:"));
    assert_eq!(boxes[1].pictures[0].frame, 18);
}

#[test]
fn nothing_taken_or_a_lost_battle_shows_no_box() {
    assert!(told(true, &[]).is_empty());
    assert!(told(false, &[7]).is_empty());
}
