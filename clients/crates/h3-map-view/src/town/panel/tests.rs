use super::*;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;
use h3_ui::text::pack::Pack;

use crate::garrison::Picture;
use crate::situation::Situation;
use crate::tables::{self, ViewArt};
use crate::town::still::Still;

fn layout() -> TownLayout {
    TownLayout::parse(include_str!("../../../../../map/layouts/town.toml")).unwrap()
}

fn art() -> ViewArt {
    let text = include_str!("../../../../../map/assets/base.toml");
    tables::load(&[tables::parse(text).unwrap()], "base")
        .unwrap()
        .map
}

/// A catalogue whose messages are the executable's forms.
fn texts() -> Catalogue {
    let json = concat!(
        r#"{ "map.town.income": "{{income}}", "map.town.growth": "+{{growth}}", "#,
        r#""map.town.portal": "+0", "map.garrison.count": "{{count}}" }"#,
    );
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

/// A town of Red's with two levels (1 and 3), no Portal, three towns of which it is the second.
fn facts<'a>(levels: &'a [Option<Level>], frames: &'a [u32]) -> Facts<'a> {
    Facts {
        name: "Ashford",
        status: "",
        viewer: 2,
        picture: 4,
        hall: 1,
        fort: 3,
        income: 1000,
        levels,
        portal: None,
        list: List {
            frames,
            top: 0,
            place: Some(1),
        },
        garrison: garrison::Facts {
            picture: &Picture::Crest(2),
            army: Some(&[]),
        },
        visitor: garrison::Facts {
            picture: &Picture::None,
            army: None,
        },
    }
}

fn level(creature: u32, growth: i32) -> Option<Level> {
    Some(Level { creature, growth })
}

#[test]
fn the_layout_holds_the_dialogs_items_in_its_order() {
    // town_dialog_create 0x5C34D0: the view's area, the panel, the bars' pictures, the list, the
    // icons, the cells, the bars' slots, the buttons, the status bar, the name (§7.15).
    let layout = layout();
    assert_eq!(layout.player_palette, "PLAYERS.PAL");
    assert_eq!(layout.creature_frame, 2);
    let ids: Vec<u16> = layout.panel.items.iter().map(Item::id).collect();
    assert_eq!(ids.len(), 79);
    assert_eq!(
        &ids[..12],
        &[147, 148, 100, 122, 123, 124, 125, 155, 156, 157, 163, 150]
    );
    assert_eq!(&ids[73..], &[152, 153, 154, 30720, 151, 149]);
    // The cells row by row, 55 apart, the second row 48 below; their texts 32 below them.
    let at = |id| layout.panel.item(id).and_then(Item::area).unwrap().0;
    assert_eq!(at(id::CELLS + 5), [77, 507]);
    assert_eq!(at(id::GROWTHS + 3), [187, 491]);
    assert_eq!(at(id::SLOTS + 2), [744, 494]);
    assert!(TownLayout::parse("panel = 1").is_err());
}

#[test]
fn the_panel_shows_the_towns_facts() {
    let levels = [level(0, 14), None, level(5, 7), None, None, None, None];
    let frames = [6, 2, 8];
    let (dialog, shown) = panel(&layout(), &facts(&levels, &frames), &texts());
    assert_eq!(shown.players.get(&id::PANEL), Some(&2));
    assert_eq!(shown.texts.get(&id::NAME).unwrap(), "Ashford");
    assert_eq!(shown.texts.get(&id::STATUS).unwrap(), "");
    assert_eq!(shown.frames.get(&id::PICTURE), Some(&4));
    assert_eq!(shown.frames.get(&id::HALL), Some(&1));
    assert_eq!(shown.frames.get(&id::FORT), Some(&3));
    assert_eq!(shown.texts.get(&id::INCOME).unwrap(), "1000");
    assert!(shown.state(id::SPLIT).disabled);
    assert!(!shown.state(id::EXIT).disabled);
    // The levels packed: level 3 in the second cell; the rest hidden.
    assert_eq!(shown.frames.get(&id::CELLS), Some(&2));
    assert_eq!(shown.frames.get(&(id::CELLS + 1)), Some(&7));
    assert_eq!(shown.texts.get(&(id::GROWTHS + 1)).unwrap(), "+7");
    assert!(
        (2..CELLS)
            .all(|c| shown.state(id::CELLS + c).hidden && shown.state(id::GROWTHS + c).hidden)
    );
    // The list: three towns from the top, the frame at the second slot, both arrows disabled.
    assert_eq!(shown.frames.get(&id::SLOTS), Some(&6));
    assert_eq!(shown.frames.get(&(id::SLOTS + 2)), Some(&8));
    assert!(!shown.state(id::FRAME).hidden);
    let frame = dialog.item(id::FRAME).and_then(Item::area).unwrap().0;
    assert_eq!(frame, [744, 462]);
    assert!(shown.state(id::UP).disabled && shown.state(id::DOWN).disabled);
    // The bars: the crest in the town's colour, no visitor.
    assert_eq!(shown.frames.get(&100), Some(&2));
    assert!(shown.state(124).hidden);
}

#[test]
fn the_portal_fills_the_next_cell_and_the_eighth_is_the_last() {
    let all: Vec<Option<Level>> = (0..7).map(|l| level(70 + 2 * l, 3 + l as i32)).collect();
    let mut facts = facts(&all, &[0]);
    facts.portal = Some(0);
    let (_, shown) = panel(&layout(), &facts, &texts());
    assert_eq!(shown.frames.get(&(id::CELLS + 6)), Some(&84));
    assert_eq!(shown.frames.get(&(id::CELLS + 7)), Some(&2));
    assert_eq!(shown.texts.get(&(id::GROWTHS + 7)).unwrap(), "+0");
    assert!((0..CELLS).all(|c| !shown.state(id::CELLS + c).hidden));
}

#[test]
fn the_income_shows_its_low_16_bits() {
    // 0x5C681D, as the status window's (MCL-Q16): 40 000 shows as −25 536.
    let mut facts = facts(&[], &[0]);
    facts.income = 40_000;
    let (_, shown) = panel(&layout(), &facts, &texts());
    assert_eq!(shown.texts.get(&id::INCOME).unwrap(), "-25536");
}

#[test]
fn the_list_scrolls_and_hides_its_frame_off_the_shown_town() {
    // Five towns from the top 2: the up arrow enabled, the down one at count − 3; the shown town
    // (place 4) in the third slot.
    let frames = [2, 4, 6, 8, 10];
    let mut facts = facts(&[], &frames);
    facts.list.top = 2;
    facts.list.place = Some(4);
    let (dialog, shown) = panel(&layout(), &facts, &texts());
    assert_eq!(shown.frames.get(&id::SLOTS), Some(&6));
    assert!(!shown.state(id::UP).disabled && shown.state(id::DOWN).disabled);
    assert_eq!(
        dialog.item(id::FRAME).and_then(Item::area).unwrap().0,
        [744, 494]
    );
    // From the top 0 the down arrow is enabled; a town off the list's view (or not in it) hides
    // the frame.
    for place in [Some(4), None] {
        facts.list.top = 0;
        facts.list.place = place;
        let (_, shown) = panel(&layout(), &facts, &texts());
        assert!(shown.state(id::UP).disabled && !shown.state(id::DOWN).disabled);
        assert!(shown.state(id::FRAME).hidden);
    }
    // A top past count − 3 (the original keeps it within): the slots past the towns get none.
    facts.list.frames = &frames[..4];
    facts.list.top = 2;
    let (_, shown) = panel(&layout(), &facts, &texts());
    assert_eq!(shown.frames.get(&(id::SLOTS + 1)), Some(&8));
    assert!(!shown.frames.contains_key(&(id::SLOTS + 2)));
    // One town: the slots past it keep their frame 0 and stay shown.
    let (_, shown) = panel(&layout(), &self::facts(&[], &[3]), &texts());
    assert_eq!(shown.frames.get(&id::SLOTS), Some(&3));
    assert!(!shown.frames.contains_key(&(id::SLOTS + 1)));
    assert!(!shown.state(id::SLOTS + 2).hidden);
}

/// Each still of the set with its situation (`clients/map/town/`).
const STILLS: [(&str, &str); 28] = [
    (
        "castle-all",
        include_str!("../../../../../map/town/kept/castle-all.toml"),
    ),
    (
        "castle-few",
        include_str!("../../../../../map/town/kept/castle-few.toml"),
    ),
    (
        "castle-heroes",
        include_str!("../../../../../map/town/kept/castle-heroes.toml"),
    ),
    (
        "castle-ship",
        include_str!("../../../../../map/town/kept/castle-ship.toml"),
    ),
    (
        "castle-shipyard",
        include_str!("../../../../../map/town/kept/castle-shipyard.toml"),
    ),
    (
        "castle-skips",
        include_str!("../../../../../map/town/kept/castle-skips.toml"),
    ),
    (
        "conflux-all",
        include_str!("../../../../../map/town/kept/conflux-all.toml"),
    ),
    (
        "conflux-few",
        include_str!("../../../../../map/town/kept/conflux-few.toml"),
    ),
    (
        "dungeon-all",
        include_str!("../../../../../map/town/kept/dungeon-all.toml"),
    ),
    (
        "dungeon-few",
        include_str!("../../../../../map/town/kept/dungeon-few.toml"),
    ),
    (
        "dungeon-portal",
        include_str!("../../../../../map/town/kept/dungeon-portal.toml"),
    ),
    (
        "fortress-all",
        include_str!("../../../../../map/town/kept/fortress-all.toml"),
    ),
    (
        "fortress-few",
        include_str!("../../../../../map/town/kept/fortress-few.toml"),
    ),
    (
        "inferno-all",
        include_str!("../../../../../map/town/kept/inferno-all.toml"),
    ),
    (
        "inferno-cityhall",
        include_str!("../../../../../map/town/kept/inferno-cityhall.toml"),
    ),
    (
        "inferno-few",
        include_str!("../../../../../map/town/kept/inferno-few.toml"),
    ),
    (
        "list-five",
        include_str!("../../../../../map/town/kept/list-five.toml"),
    ),
    (
        "list-pair",
        include_str!("../../../../../map/town/kept/list-pair.toml"),
    ),
    (
        "list-three",
        include_str!("../../../../../map/town/kept/list-three.toml"),
    ),
    (
        "necropolis-all",
        include_str!("../../../../../map/town/kept/necropolis-all.toml"),
    ),
    (
        "necropolis-few",
        include_str!("../../../../../map/town/kept/necropolis-few.toml"),
    ),
    (
        "rampart-all",
        include_str!("../../../../../map/town/kept/rampart-all.toml"),
    ),
    (
        "rampart-few",
        include_str!("../../../../../map/town/kept/rampart-few.toml"),
    ),
    (
        "stronghold-all",
        include_str!("../../../../../map/town/kept/stronghold-all.toml"),
    ),
    (
        "stronghold-few",
        include_str!("../../../../../map/town/kept/stronghold-few.toml"),
    ),
    (
        "tower-all",
        include_str!("../../../../../map/town/kept/tower-all.toml"),
    ),
    (
        "tower-citadel",
        include_str!("../../../../../map/town/kept/tower-citadel.toml"),
    ),
    (
        "tower-few",
        include_str!("../../../../../map/town/kept/tower-few.toml"),
    ),
];

/// The situations the stills open (`clients/map/town/situations/`), by name.
fn situation(name: &str) -> Situation {
    let text = match name {
        "castle-all" => include_str!("../../../../../map/town/situations/castle-all.toml"),
        "castle-few" => include_str!("../../../../../map/town/situations/castle-few.toml"),
        "castle-heroes" => include_str!("../../../../../map/town/situations/castle-heroes.toml"),
        "castle-ship" => include_str!("../../../../../map/town/situations/castle-ship.toml"),
        "castle-shipyard" => {
            include_str!("../../../../../map/town/situations/castle-shipyard.toml")
        }
        "castle-skips" => include_str!("../../../../../map/town/situations/castle-skips.toml"),
        "conflux-all" => include_str!("../../../../../map/town/situations/conflux-all.toml"),
        "conflux-few" => include_str!("../../../../../map/town/situations/conflux-few.toml"),
        "dungeon-all" => include_str!("../../../../../map/town/situations/dungeon-all.toml"),
        "dungeon-few" => include_str!("../../../../../map/town/situations/dungeon-few.toml"),
        "dungeon-portal" => include_str!("../../../../../map/town/situations/dungeon-portal.toml"),
        "fortress-all" => include_str!("../../../../../map/town/situations/fortress-all.toml"),
        "fortress-few" => include_str!("../../../../../map/town/situations/fortress-few.toml"),
        "inferno-all" => include_str!("../../../../../map/town/situations/inferno-all.toml"),
        "inferno-cityhall" => {
            include_str!("../../../../../map/town/situations/inferno-cityhall.toml")
        }
        "inferno-few" => include_str!("../../../../../map/town/situations/inferno-few.toml"),
        "list-five" => include_str!("../../../../../map/town/situations/list-five.toml"),
        "list-pair" => include_str!("../../../../../map/town/situations/list-pair.toml"),
        "list-three" => include_str!("../../../../../map/town/situations/list-three.toml"),
        "necropolis-all" => include_str!("../../../../../map/town/situations/necropolis-all.toml"),
        "necropolis-few" => include_str!("../../../../../map/town/situations/necropolis-few.toml"),
        "rampart-all" => include_str!("../../../../../map/town/situations/rampart-all.toml"),
        "rampart-few" => include_str!("../../../../../map/town/situations/rampart-few.toml"),
        "stronghold-all" => include_str!("../../../../../map/town/situations/stronghold-all.toml"),
        "stronghold-few" => include_str!("../../../../../map/town/situations/stronghold-few.toml"),
        "tower-all" => include_str!("../../../../../map/town/situations/tower-all.toml"),
        "tower-citadel" => include_str!("../../../../../map/town/situations/tower-citadel.toml"),
        "tower-few" => include_str!("../../../../../map/town/situations/tower-few.toml"),
        _ => panic!("no situation {name}"),
    };
    Situation::parse(text).unwrap()
}

/// The set's stills: id, situation, town.
#[derive(serde::Deserialize)]
struct Set {
    still: Vec<SetEntry>,
}

#[derive(serde::Deserialize)]
struct SetEntry {
    id: String,
    situation: String,
    town: [u8; 2],
}

#[test]
fn every_still_as_the_original_held_its_panel() {
    // Each recorded still (design §7.12, §7.15): the panel's items shown, disabled and at their
    // frames and texts as the original's kept items, from the still's facts.
    let set: Set = toml::from_str(include_str!("../../../../../map/town/set.toml")).unwrap();
    let (layout, art, texts) = (layout(), art(), texts());
    assert_eq!(set.still.len(), STILLS.len());
    for (id, text) in STILLS {
        let entry = set.still.iter().find(|e| e.id == id).unwrap();
        let situation = situation(&entry.situation);
        let red: Vec<_> = situation
            .towns
            .iter()
            .filter(|t| t.owner == Some(0))
            .collect();
        let town = situation.towns.iter().find(|t| t.at == entry.town).unwrap();
        let still = Still::parse(text).unwrap();
        let facts = still.panel(town, &red, &art).unwrap();
        let (dialog, shown) = panel(&layout, &facts.facts(), &texts);
        assert_eq!(
            still.differences(&dialog, &shown),
            Vec::<String>::new(),
            "{id}"
        );
        assert!(
            still.resources().is_some() && still.date().is_some(),
            "{id}"
        );
    }
}

#[test]
fn a_difference_is_named() {
    let set: Set = toml::from_str(include_str!("../../../../../map/town/set.toml")).unwrap();
    let entry = set.still.iter().find(|e| e.id == "castle-heroes").unwrap();
    let situation = situation(&entry.situation);
    let town = situation.towns.iter().find(|t| t.at == entry.town).unwrap();
    let still = Still::parse(STILLS[2].1).unwrap();
    let facts = still.panel(town, &[town], &art()).unwrap();
    let (dialog, mut shown) = panel(&layout(), &facts.facts(), &texts());
    shown.states.remove(&100);
    shown.states.insert(id::SPLIT, State::default());
    shown.frames.insert(id::HALL, 3);
    shown.texts.insert(id::INCOME, "7".to_string());
    assert_eq!(
        still.differences(&dialog, &shown),
        vec![
            "100: shown true (kept state 2)",
            "158: frame 3 (kept 0)",
            "160: text \"7\" (kept \"500\")",
            "154: disabled false (kept state 14)",
        ]
    );
}
