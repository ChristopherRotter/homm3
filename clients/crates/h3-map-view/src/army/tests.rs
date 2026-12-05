use super::*;
use alloc::string::ToString;
use alloc::vec;
use h3_ui::text::pack::Pack;

/// A catalogue of our own words for the dialog's keys and the bars' count.
fn texts() -> Catalogue {
    let json = r#"{
        "map.garrison.count": "{{count}}",
        "map.army.title.guards": "guards",
        "map.army.title.room": "room {{creature}}",
        "map.garrison.hint.split": "split {{creature}}",
        "map.garrison.hint.last-combine": "last-combine",
        "map.garrison.hint.combine": "combine {{creature}}",
        "map.garrison.hint.split-army": "split-army",
        "map.garrison.hint.view": "view {{creature}}",
        "map.garrison.hint.last-move": "last-move",
        "map.garrison.hint.move": "move {{creature}}",
        "map.garrison.hint.exchange": "exchange {{creature}} {{other}}",
        "map.garrison.hint.empty": "empty",
        "map.garrison.hint.select-discarded": "upper {{creature}}",
        "map.garrison.hint.select-army": "lower {{creature}}"
    }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn the_layout() -> ArmyLayout {
    ArmyLayout {
        picture: "garrison.pcx".into(),
        crest: "crest58.def".into(),
        slots: "twcrport.def".into(),
        creature_frame: 2,
        count_font: "Verd10B.fnt".into(),
        title_font: "medfont.fnt".into(),
        status: "TStatBar.pcx".into(),
        status_font: "smalfont.fnt".into(),
        font_palette: "game.pal".into(),
        split: "iDv6432.def".into(),
        ok: "iOK6432.def".into(),
    }
}

fn stack(creature: u16, count: u32) -> Option<Stack> {
    Some(Stack {
        creature,
        count,
        singular: alloc::format!("one{creature}"),
        plural: alloc::format!("many{creature}"),
    })
}

/// Leave Guards' armies: none above; Pikemen (0), Archers (2), Griffins (4) in slots 0 to 2.
fn guards() -> Army {
    Army {
        title: "guards".into(),
        owner: 0,
        portrait: "HPL000Kn.pcx".into(),
        upper: vec![None; 7],
        lower: vec![
            stack(0, 12),
            stack(2, 7),
            stack(4, 3),
            None,
            None,
            None,
            None,
        ],
    }
}

fn opened(army: Army) -> Open {
    let texts = texts();
    let window = layout(&the_layout(), &army, 0, &texts);
    Open::new(window, army, Hints::of(&texts))
}

/// The centre of item `id` on the screen.
fn centre(open: &Open, id: u16) -> [i32; 2] {
    let dialog = &open.window.message.dialog;
    let (at, size) = dialog.item(id).and_then(Item::area).unwrap();
    [
        dialog.place[0] + at[0] + size[0] / 2,
        dialog.place[1] + at[1] + size[1] / 2,
    ]
}

fn upper(i: u16) -> u16 {
    Bar::Upper.ids().frames + i
}

fn lower(i: u16) -> u16 {
    Bar::Lower.ids().frames + i
}

fn hidden(open: &Open, id: u16) -> bool {
    open.window.message.shown.state(id).hidden
}

#[test]
fn the_items_are_the_executables_in_its_order() {
    // garrison_dialog_create 0x5CE830, then army_full_dialog_create's title (§6.3).
    let open = opened(guards());
    let dialog = &open.window.message.dialog;
    assert_eq!(dialog.place, [125, 102]);
    assert_eq!(dialog.shadow, Some([549, 392]));
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    let mut want = vec![0x94, 0x64, 0x7C];
    want.extend(0x65..0x6C);
    want.extend(0x6C..0x73);
    want.extend(0x73..0x7A);
    want.extend(0x7E..0x85);
    want.extend(0x85..0x8C);
    want.extend(0x8C..0x93);
    want.extend([200, 201, 0x9A, 0x7802, 0xCB]);
    assert_eq!(ids, want);
    let area = |id| dialog.item(id).and_then(Item::area).unwrap();
    assert_eq!(area(0x64), ([28, 126], [58, 64]));
    assert_eq!(area(0x7C), ([28, 222], [58, 64]));
    assert_eq!(area(0x65 + 6), ([464, 126], [58, 64]));
    assert_eq!(area(0x85 + 1), ([154, 271], [58, 20]));
    assert_eq!(area(0x8C), ([92, 222], [58, 64]));
    assert_eq!(area(0x9A), ([88, 314], [64, 32]));
    assert_eq!(area(0x7802), ([399, 314], [64, 30]));
    assert_eq!(area(201), ([0, 369], [549, 19]));
    assert_eq!(area(0xCB), ([0, 20], [549, 30]));
}

#[test]
fn it_opens_with_its_title_its_bars_split_disabled_and_no_status() {
    let open = opened(guards());
    let shown = &open.window.message.shown;
    assert_eq!(shown.texts[&TITLE], "guards");
    assert_eq!(shown.players[&BACKGROUND], 0);
    assert!(shown.state(SPLIT).disabled);
    assert_eq!(open.status(), "");
    // The crest at the owner's frame; the portrait; the hero's stacks' frames creature + 2.
    assert_eq!(shown.frames[&0x64], 0);
    assert_eq!(shown.pictures[&PORTRAIT], "HPL000Kn.pcx");
    assert_eq!(shown.frames[&0x7E], 2);
    assert_eq!(shown.frames[&(0x7E + 1)], 4);
    assert_eq!(shown.texts[&0x85], "12");
    assert!(shown.state(0x65).hidden);
    assert!((0..7).all(|i| hidden(&open, upper(i)) && hidden(&open, lower(i))));
}

#[test]
fn the_hover_writes_what_a_click_would_do_with_nothing_selected() {
    let mut open = opened(Army {
        upper: vec![stack(24, 6), stack(16, 1), None, None, None, None, None],
        ..guards()
    });
    let at = |open: &Open, id| centre(open, id);
    let p = at(&open, upper(0));
    assert!(open.moved(p, false));
    assert_eq!(open.status(), "upper many24");
    assert_eq!(open.mode(), Mode::Select);
    // The same item again: nothing.
    assert!(!open.moved(p, false));
    let p = at(&open, upper(1));
    open.moved(p, false);
    assert_eq!(open.status(), "upper one16");
    let p = at(&open, lower(1));
    open.moved(p, false);
    assert_eq!(open.status(), "lower many2");
    let p = at(&open, upper(2));
    open.moved(p, false);
    assert_eq!((open.status(), open.mode()), ("empty", Mode::None));
    // The disabled Split takes the hover; the portrait writes nothing; the OK empties.
    let p = at(&open, SPLIT);
    open.moved(p, false);
    assert_eq!(open.status(), "split-army");
    let p = at(&open, lower(0));
    open.moved(p, false);
    let p = at(&open, PORTRAIT);
    open.moved(p, false);
    assert_eq!((open.status(), open.mode()), ("lower many0", Mode::Hero));
    let p = at(&open, OK);
    open.moved(p, false);
    assert_eq!(open.status(), "");
    let p = at(&open, 0x64);
    open.moved(lower_point(&open), false);
    open.moved(p, false);
    assert_eq!(open.status(), "");
}

fn lower_point(open: &Open) -> [i32; 2] {
    centre(open, lower(0))
}

#[test]
fn a_press_selects_shows_the_frame_and_enables_split() {
    let mut open = opened(guards());
    let p = centre(&open, lower(1));
    open.moved(p, false);
    assert_eq!(open.press(p, false), Answer::Changed);
    assert!(!hidden(&open, lower(1)));
    assert!(hidden(&open, lower(0)) && hidden(&open, upper(1)));
    assert!(!open.window.message.shown.state(SPLIT).disabled);
    // The hover again after the click: the selected slot views.
    assert_eq!((open.status(), open.mode()), ("view many2", Mode::View));
    // An empty slot's press with nothing selected does nothing.
    let mut fresh = opened(guards());
    let p = centre(&fresh, lower(5));
    fresh.moved(p, false);
    assert_eq!(fresh.press(p, false), Answer::Nothing);
    assert!(hidden(&fresh, lower(5)));
}

#[test]
fn with_a_stack_selected_the_hover_tells_each_move() {
    let mut open = opened(Army {
        upper: vec![stack(24, 6), None, None, None, None, None, None],
        lower: vec![
            stack(0, 12),
            stack(2, 7),
            stack(2, 3),
            None,
            None,
            None,
            None,
        ],
        ..guards()
    });
    let p = centre(&open, lower(1));
    open.moved(p, false);
    open.press(p, false);
    let mut over = |id, shift| {
        let p = centre(&open, id);
        open.moved(p, shift);
        (open.status().to_string(), open.mode())
    };
    assert_eq!(over(lower(5), false), ("move many2".into(), Mode::Move));
    assert_eq!(over(upper(4), false), ("move many2".into(), Mode::Move));
    assert_eq!(
        over(lower(0), false),
        ("exchange many2 many0".into(), Mode::Move)
    );
    assert_eq!(
        over(upper(0), false),
        ("exchange many2 many24".into(), Mode::Move)
    );
    assert_eq!(over(lower(2), false), ("combine one2".into(), Mode::Merge));
    // Shift: the split's texts; another creature still swaps.
    assert_eq!(over(lower(2), true), ("split one2".into(), Mode::Split));
    assert_eq!(over(lower(6), true), ("split-army".into(), Mode::Split));
    assert_eq!(
        over(lower(0), true),
        ("exchange many2 many0".into(), Mode::Move)
    );
    assert_eq!(over(SPLIT, false), ("split many2".into(), Mode::None));
}

#[test]
fn the_hero_s_last_stack_cannot_leave_its_bar() {
    let mut open = opened(Army {
        upper: vec![None, stack(0, 2), None, None, None, None, None],
        lower: vec![stack(0, 12), None, None, None, None, None, None],
        ..guards()
    });
    let p = centre(&open, lower(0));
    open.moved(p, false);
    open.press(p, false);
    let mut over = |id| {
        let p = centre(&open, id);
        open.moved(p, false);
        (open.status().to_string(), open.mode())
    };
    assert_eq!(over(upper(3)), ("last-move".into(), Mode::Refused));
    assert_eq!(over(upper(1)), ("last-combine".into(), Mode::Refused));
    assert_eq!(over(lower(4)), ("move many0".into(), Mode::Move));
}

#[test]
fn split_s_click_shows_the_split_frames() {
    let mut open = opened(Army {
        upper: vec![stack(2, 4), stack(24, 6), None, None, None, None, None],
        ..guards()
    });
    let p = centre(&open, lower(1));
    open.moved(p, false);
    open.press(p, false);
    let s = centre(&open, SPLIT);
    open.moved(s, false);
    assert_eq!(open.press(s, false), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    // Every empty slot and every other Archers' (2) in both bars; the selected and the other
    // creatures' none.
    assert!(hidden(&open, lower(1)));
    assert!(!hidden(&open, upper(0)) && hidden(&open, upper(1)));
    assert!((2..7).all(|i| !hidden(&open, upper(i))));
    assert!(hidden(&open, lower(0)) && hidden(&open, lower(2)));
    assert!((3..7).all(|i| !hidden(&open, lower(i))));
    // The split mode's hover.
    let p = centre(&open, upper(3));
    open.moved(p, false);
    assert_eq!((open.status(), open.mode()), ("split-army", Mode::Split));
}

#[test]
fn the_ok_closes_and_the_moves_are_not_built_here() {
    let mut open = opened(guards());
    let p = centre(&open, OK);
    open.moved(p, false);
    assert_eq!(open.press(p, false), Answer::Changed);
    assert_eq!(open.release(), Answer::Ok);
    let mut open = opened(guards());
    let p = centre(&open, lower(0));
    open.moved(p, false);
    open.press(p, false);
    let p = centre(&open, lower(5));
    open.moved(p, false);
    assert_eq!(open.press(p, false), Answer::Unbuilt(Mode::Move));
    let p = centre(&open, PORTRAIT);
    open.moved(p, false);
    assert_eq!(open.press(p, false), Answer::Unbuilt(Mode::Hero));
    // A press on nothing that clicks.
    let p = centre(&open, 0x64);
    assert_eq!(open.press(p, false), Answer::Nothing);
    assert!(!open.draws("PLAYERS.PAL").is_empty());
}

#[test]
fn a_held_button_follows_the_mouse_and_a_disabled_one_takes_no_press() {
    let mut open = opened(guards());
    // Split disabled: no press.
    let s = centre(&open, SPLIT);
    assert_eq!(open.press(s, false), Answer::Nothing);
    assert_eq!(open.release(), Answer::Nothing);
    // The OK held: the mouse off it draws it up, the release clicks nothing.
    let ok = centre(&open, OK);
    assert_eq!(open.press(ok, false), Answer::Changed);
    assert!(open.moved(centre(&open, lower(0)), false));
    assert!(open.window.holds_mouse());
    assert!(!open.moved(centre(&open, lower(1)), false));
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.status(), "");
}
