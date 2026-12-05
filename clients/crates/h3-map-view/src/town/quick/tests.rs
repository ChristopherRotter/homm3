use super::*;
use alloc::string::String;
use alloc::vec;
use h3_ui::text::pack::Pack;

use crate::live::{Stack, TownName};
use crate::status::id;

fn texts() -> Catalogue {
    let json = r#"{ "map.status.number": "{{number}}" }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

#[test]
fn the_status_windows_town_on_the_owners_background() {
    let art = status::tests::art();
    let mut army = [None; 7];
    army[0] = Some(Stack {
        creature: 4,
        count: 3,
    });
    army[3] = Some(Stack {
        creature: 6,
        count: 2,
    });
    let quick = QuickView {
        status: TownStatus {
            name: TownName::Own(String::from("Ashford")),
            buildings: 1 << 10 | 1 << 7,
            garrison: true,
            army,
            silo: Vec::new(),
            income: 500,
        },
        picture: 1,
        owner: 2,
    };
    let shown = shown(&art, &quick, &texts());
    assert_eq!(shown.players[&id::PICTURE], 2);
    assert_eq!(shown.texts[&id::NAME], "Ashford");
    assert_eq!(shown.texts[&id::INCOME], "500");
    assert_eq!(shown.frames[&id::PORTRAIT], 1);
    // The army packed: the two stacks at the first two places.
    assert_eq!(shown.frames[&id::STACKS], 6);
    assert_eq!(shown.frames[&(id::STACKS + 1)], 8);
    assert_eq!(shown.texts[&(id::COUNTS + 1)], "2");
    assert!(shown.state(id::STACKS + 2).hidden);
}
