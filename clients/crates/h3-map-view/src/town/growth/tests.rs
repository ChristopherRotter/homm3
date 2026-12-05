use super::*;
use alloc::vec;
use h3_ui::text::pack::Pack;

fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.growth-help": "Weekly {{creature}} growth is {{count}}", "#,
        r#""map.town.growth-basic": "|Basic {{count}}", "#,
        r#""map.town.growth-line": "|{{name}} {{count}}", "#,
        r#""map.town.growth-plus": "|{{name}} +{{count}}", "#,
        r#""map.town.growth-external": "|External {{count}}", "#,
        r#""map.town.fort-name_fort": "Fort", "map.town.fort-name_citadel": "Citadel", "#,
        r#""map.town.fort-name_castle": "Castle", "#,
        r#""map.town.special_dungeon-18": "Mushroom Rings", "#,
        r#""map.town.special_dungeon-26": "Guardian of Earth", "#,
        r#""artifact.119": "Torso of Legion", "artifact.133": "Statue of Legion", "#,
        r#""creature.83": "Black Dragon", "creature.71": "Infernal Troglodyte" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// The Dungeon's Black Dragon in a town with a Castle and the Grail (`dungeon-portal-cells`).
fn dragon() -> Growth {
    Growth {
        creature: 83,
        level: 6,
        total: 3,
        base: 1,
        castle: Some((9, 1)),
        statue: 0,
        legion: 0,
        horde: None,
        external: 0,
        grail: true,
    }
}

#[test]
fn a_growth_no_more_than_the_creatures_own_is_one_line() {
    let t = texts();
    let own = Growth {
        total: 1,
        ..dragon()
    };
    assert_eq!(text(&own, 5, &t), "Weekly Black Dragon growth is 1");
    // Past creature 150 the empty name.
    let unnamed = Growth {
        creature: 151,
        total: 0,
        ..dragon()
    };
    assert_eq!(text(&unnamed, 5, &t), "Weekly  growth is 0");
}

#[test]
fn each_bonus_is_taken_off_the_rest_and_the_grail_has_what_is_left() {
    let t = texts();
    assert_eq!(
        text(&dragon(), 5, &t),
        "Weekly Black Dragon growth is 3|Basic 1|Castle +1|Guardian of Earth +1"
    );
    // Every line: the Citadel's half, the Statue's and the level's Legion piece's, the horde's,
    // the owner's dwellings', then the Grail's rest.
    let all = Growth {
        creature: 71,
        level: 2,
        total: 60,
        base: 14,
        castle: Some((8, 7)),
        statue: 10,
        legion: 3,
        horde: Some((18, 7)),
        external: 2,
        grail: true,
    };
    assert_eq!(
        text(&all, 5, &t),
        "Weekly Infernal Troglodyte growth is 60|Basic 14|Citadel +7|Statue of Legion +10\
         |Torso of Legion +3|Mushroom Rings +7|External +2|Guardian of Earth +17"
    );
    // A fort without a share, a horde without one, no Grail: no line for them.
    let some = Growth {
        castle: Some((7, 0)),
        horde: Some((18, 0)),
        grail: false,
        statue: 0,
        legion: 0,
        external: 0,
        ..all
    };
    assert_eq!(
        text(&some, 5, &t),
        "Weekly Infernal Troglodyte growth is 60|Basic 14"
    );
    // A fort's share named by the Fort (never given by `of`: the Fort adds none).
    let fort = Growth {
        castle: Some((7, 1)),
        total: 15,
        ..some
    };
    assert_eq!(
        text(&fort, 5, &t),
        "Weekly Infernal Troglodyte growth is 15|Basic 14|Fort +1"
    );
}
