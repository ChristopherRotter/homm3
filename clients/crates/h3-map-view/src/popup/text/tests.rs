use super::*;
use alloc::string::ToString;
use alloc::sync::Arc;
use alloc::vec;

use h3_ui::text::pack::Pack;
use h3_ui::ui::{Dialog, Shown};

use crate::hover::{Quest, contents::Mission};

/// A catalogue of made-up messages: "\n" and "\n\n" as the executable's.
fn texts() -> Catalogue {
    let json = r#"{
        "map": {
            "popup": { "off": "border", "unexplored": "uncharted", "diggable": "(dig)",
                "line": "\n{{text}}", "paragraph": "\n\n{{text}}", "and": "and ",
                "status-window": "status" },
            "hint": { "visited": "(visited)", "not-visited": "(not visited)",
                "more": " {{text}}", "comma": ", ", "guarded": "Guarded by",
                "keymaster": "{{colour}} {{name}}", "open": "(", "close": ")",
                "owned": "{{name}} - {{owner}}", "owner": " - {{owner}}",
                "learn-spell": "learn {{name}}", "spell-known": "(known)",
                "learn-skill": "learn {{name}}", "skill-known": "(learned)",
                "seer": "{{name}}'s hut", "hero": "{{name}} the {{class}}" },
            "guards": { "0": "a few", "1": "several" },
            "quest": { "1_seer-1": "reach {{level}}", "1_guard-1": "be {{level}}" }
        },
        "map-help": { "3": "the kingdom" },
        "map-bonus": { "0": "+1 morale", "5": "+1000", "12": "a skill" },
        "terrain-name": { "2": "Grass" },
        "object": { "10": "Tent", "11": "Buoy", "21": "Cursed Ground", "39": "Lean To",
            "42": "Lighthouse", "83": "Seer's Hut", "88": "Shrine", "98": "Town",
            "102": "Tree", "113": "Witch Hut", "215": "Quest Guard" },
        "keymaster": { "4": "Red" },
        "dwelling1": { "3": "Guardhouse" },
        "player-owned": { "1": "Owned by Blue" },
        "mine": { "0": "Sawmill" },
        "resource": { "0": "Wood" },
        "bank": { "1": "Treasury", "9": "Crypt" },
        "creature": { "13_one": "Archangel", "13_other": "Archangels", "0_one": "Pikeman",
            "0_other": "Pikemen" },
        "spell": { "15": "Bolt" },
        "secondary-skill": { "7": "Wisdom" },
        "tree-price": { "1": "2000 gold" },
        "seer-name": { "2": "Ana" }
    }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn of(hint: Hint, guards: &[(u32, u32)]) -> String {
    let told = TileText::Object {
        hint,
        guards: guards.to_vec(),
    };
    tile(&BTreeMap::new(), &texts(), &told)
}

#[test]
fn land_names_its_ground_or_its_terrain_and_the_dig() {
    let land = |ground, terrain, diggable| {
        let told = TileText::Land {
            ground,
            terrain,
            diggable,
        };
        tile(&BTreeMap::new(), &texts(), &told)
    };
    assert_eq!(land(0, 2, true), "Grass\n(dig)");
    assert_eq!(land(0, 2, false), "Grass");
    assert_eq!(land(21, 2, true), "Cursed Ground\n(dig)");
    // A terrain past the table's none.
    assert_eq!(land(0, 10, false), "");
    let plain = |told| tile(&BTreeMap::new(), &texts(), &told);
    assert_eq!(plain(TileText::Off), "border");
    assert_eq!(plain(TileText::Unexplored), "uncharted");
}

#[test]
fn a_bonus_stands_on_the_next_line_and_a_mark_after_a_blank_one() {
    let visits = |class, bonus, visited| {
        of(
            Hint::Visits {
                class,
                bonus,
                visited,
            },
            &[],
        )
    };
    let both = visits(11, Some(0), Some(true));
    assert_eq!(both, "Buoy\n+1 morale\n\n(visited)");
    assert_eq!(visits(11, None, Some(false)), "Buoy\n\n(not visited)");
    assert_eq!(visits(11, Some(0), None), "Buoy\n+1 morale");
    // The Lean To's on its own line (0x414768).
    assert_eq!(visits(39, None, Some(true)), "Lean To (visited)");
}

#[test]
fn colours_owners_and_plain_names() {
    let tent = |visited| {
        of(
            Hint::Keymaster {
                class: 10,
                colour: 4,
                visited,
            },
            &[],
        )
    };
    assert_eq!(tent(None), "Red Tent");
    assert_eq!(tent(Some(true)), "Red Tent\n\n(visited)");
    let dwelling = |owner| {
        of(
            Hint::Dwelling {
                class: 17,
                kind: 3,
                owner,
            },
            &[],
        )
    };
    assert_eq!(dwelling(None), "Guardhouse");
    assert_eq!(dwelling(Some(1)), "Guardhouse\n\nOwned by Blue");
    let light = |owner| of(Hint::Lighthouse { owner }, &[]);
    assert_eq!(light(None), "Lighthouse");
    assert_eq!(light(Some(1)), "Lighthouse\n\nOwned by Blue");
    assert_eq!(of(Hint::Object(98), &[]), "Town");
    assert_eq!(of(Hint::Resource(0), &[]), "Wood");
    assert_eq!(of(Hint::Empty, &[]), "");
}

#[test]
fn guards_are_named_kind_by_kind() {
    let mine = |owner, produces, guards: &[(u32, u32)]| {
        let hint = Hint::Mine {
            name: 0,
            owner,
            produces,
            guards: None,
        };
        of(hint, guards)
    };
    assert_eq!(mine(None, None, &[]), "Sawmill");
    assert_eq!(
        mine(Some(1), Some(0), &[(13, 1)]),
        "Sawmill\nOwned by Blue\n(Wood)\nGuarded by a few Archangels"
    );
    // Every kind after the first behind the comma and GENRLTXT 238; one past the names none.
    assert_eq!(
        mine(None, None, &[(13, 1), (0, 7), (151, 2)]),
        "Sawmill\nGuarded by a few Archangels, and several Pikemen, and a few "
    );
    let bank = |bank, mark, guards: &[(u32, u32)]| of(Hint::Bank { bank, mark }, guards);
    // The class 16's kinds on the next line, the other classes' after a blank one.
    assert_eq!(
        bank(1, BankMark::NotVisited, &[]),
        "Treasury\n(not visited)"
    );
    assert_eq!(
        bank(9, BankMark::NotVisited, &[(0, 7)]),
        "Crypt\n\n(not visited)"
    );
    assert_eq!(bank(1, BankMark::Visited, &[]), "Treasury\n(visited)");
    assert_eq!(
        bank(9, BankMark::Visited, &[(0, 7)]),
        "Crypt\n\nGuarded by several Pikemen"
    );
}

#[test]
fn what_an_object_teaches_stands_on_the_next_line() {
    let teaches = |class, bonus, teach, visited| {
        of(
            Hint::Teaches {
                class,
                bonus,
                teach,
                visited,
            },
            &[],
        )
    };
    let spell = |known| teaches(88, None, Some(Teach::Spell(15, known)), None);
    assert_eq!(spell(false), "Shrine\nlearn Bolt");
    assert_eq!(spell(true), "Shrine\nlearn Bolt\n\n(known)");
    let skill = |known| teaches(113, None, Some(Teach::Skill(7, known)), None);
    assert_eq!(skill(false), "Witch Hut\nlearn Wisdom");
    assert_eq!(skill(true), "Witch Hut\nlearn Wisdom\n\n(learned)");
    assert_eq!(teaches(113, Some(12), None, None), "Witch Hut\na skill");
    let price = teaches(102, None, Some(Teach::Price(1)), Some(false));
    assert_eq!(price, "Tree\n2000 gold\n\n(not visited)");
    assert_eq!(teaches(102, None, None, Some(true)), "Tree\n\n(visited)");
}

#[test]
fn a_quest_stands_after_a_blank_line() {
    let quest = |class, seer, level: Option<u32>| {
        let quest = level.map(|level| {
            Arc::new(Quest {
                variant: 0,
                mission: Mission::Level(level),
            })
        });
        of(Hint::Quest { class, seer, quest }, &[])
    };
    assert_eq!(quest(83, Some(2), Some(5)), "Ana's hut\n\nreach 5");
    assert_eq!(quest(83, Some(2), None), "Ana's hut");
    assert_eq!(quest(215, None, Some(5)), "Quest Guard\n\nbe 5");
}

/// A box of `size`, somewhere.
fn boxed(size: Option<[i32; 2]>) -> MessageBox {
    MessageBox {
        dialog: Dialog {
            place: [1, 2],
            shadow: size,
            items: Vec::new(),
        },
        shown: Shown::default(),
    }
}

#[test]
fn a_tiles_box_stands_on_its_cells_corner_and_over_the_view() {
    let at = |size, stand| tile_at(boxed(size), stand).dialog.place;
    let size = Some([200, 100]);
    assert_eq!(at(size, Stand::Cell([3, 5])), [96, 160]);
    assert_eq!(at(size, Stand::Cell([0, 0])), [8, 8]);
    assert_eq!(at(size, Stand::Cell([18, 16])), [400, 452]);
    assert_eq!(at(None, Stand::Cell([3, 5])), [1, 2]);
}

#[test]
fn an_items_help_and_the_status_windows() {
    assert_eq!(help(&texts(), Help::Item(3)), "the kingdom");
    assert_eq!(help(&texts(), Help::Item(99)), "");
    assert_eq!(help(&texts(), Help::StatusWindow), "status".to_string());
    let size = Some([200, 100]);
    assert_eq!(help_at(boxed(size), Help::Item(3)).dialog.place, [196, 240]);
    assert_eq!(help_at(boxed(None), Help::Item(3)).dialog.place, [1, 2]);
    let status = help_at(boxed(size), Help::StatusWindow);
    assert_eq!(status.dialog.place, [1, 2]);
}
