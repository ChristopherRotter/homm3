//! `h3_map_view::army`'s dialog on the screen (E24 M6 T1c1, T1c2; `docs/epics/E24-design-m6.md`
//! §6.3): its items in the executable's order, the hover's texts and modes, the select, Split's
//! mode, the moves as the engine's commands, the windows a click opens and the keys, on armies of
//! its own (no engine; an invented catalogue). Integration tests, not the module's own: the
//! dialog's code is then measured in one build of the library alone (the coverage gate counts
//! the library's test build and the one these link apart).

use h3_map_view::army::{
    Answer, Army, ArmyLayout, BACKGROUND, Child, GARRISON_AT, GARRISON_PICTURE, Garrison, Hints,
    Mode, OK, Open, Opening, PORTRAIT, SPLIT, Stack, TITLE, layout,
};
use h3_map_view::creature::{At, Whose};
use h3_map_view::garrison::Bar;
use h3_map_view::split::Shared;
use h3_protocol::wire::game::{ArmyCommand, ArmyRef, ArmySlot, GameCommand, Manage};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::message;
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Def, Item, Label};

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
        "map.garrison.hint.select-army": "lower {{creature}}",
        "map.army.title.garrison": "garrison",
        "map.garrison.hint.select-garrison": "in garrison {{creature}}",
        "map.garrison.hint.select-visiting": "visiting {{creature}}",
        "map.garrison.hint.hero": "view hero"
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
        exchange_title_font: "bigfont.fnt".into(),
        exchange_picture: "AVCgar10.def".into(),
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
        singular: format!("one{creature}"),
        plural: format!("many{creature}"),
    })
}

/// Leave Guards' armies: none above; Pikemen (0), Archers (2), Griffins (4) in slots 0 to 2.
fn guards() -> Army {
    Army {
        hero: 7,
        title: "guards".into(),
        owner: 0,
        garrison: None,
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
    opened_in(army, Bugs::Fixed)
}

/// The dialog of `army` in the profile `bugs`.
fn opened_in(army: Army, bugs: Bugs) -> Open {
    let texts = texts();
    let window = layout(&the_layout(), &army, 0, &texts);
    Open::new(window, army, Hints::army(&texts), Memory::new(bugs))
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
    // Its hero (E24 M6 T3c1b: the portrait's hero screen in play).
    assert_eq!(open.hero(), 7);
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
    let army = Army {
        upper: vec![stack(24, 6), stack(16, 1), None, None, None, None, None],
        ..guards()
    };
    // Play's portrait has its own text (MCL-Q201 (b), design §6.57), over the OK none in both.
    let mut open = opened(army.clone());
    for id in [lower(0), PORTRAIT, OK, PORTRAIT] {
        let p = centre(&open, id);
        open.moved(p, false);
        let text = [("lower many0", lower(0)), ("view hero", PORTRAIT), ("", OK)];
        let text = text.iter().find(|(_, of)| *of == id).unwrap().0;
        assert_eq!(open.status(), text);
    }
    assert_eq!(open.mode(), Mode::Hero);
    let mut open = opened_in(army, Bugs::Original);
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

/// Slot `slot` of the group (`upper`) or of hero 7's army as the engine's commands name it.
fn slot(upper_bar: bool, slot: u8) -> ArmySlot {
    let army = if upper_bar {
        ArmyRef::Group {}
    } else {
        ArmyRef::Hero { hero: 7 }
    };
    ArmySlot { army, slot }
}

fn moved(from: ArmySlot, to: ArmySlot) -> Answer {
    Answer::Command(GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Move { from, to },
        },
    })
}

/// A press at item `id`'s centre, the mouse moved there first.
fn press_at(open: &mut Open, id: u16) -> Answer {
    let p = centre(open, id);
    open.moved(p, false);
    open.press(p, false)
}

/// Leave Guards' armies after hero 7's Archers left as the mine's guards in slot 3.
fn guards_left() -> Army {
    let mut army = guards();
    army.upper[3] = army.lower[1].take();
    army
}

#[test]
fn the_ok_closes_and_a_key_s_enter_too() {
    let mut open = opened(guards());
    let p = centre(&open, OK);
    open.moved(p, false);
    assert_eq!(open.press(p, false), Answer::Changed);
    assert_eq!(open.release(), Answer::Ok);
    // By the right button's release over the held one too (§6.63).
    let mut open = opened(guards());
    assert_eq!(open.press(p, false), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Ok);
    let mut open = opened(guards());
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Ok);
    // Escape and another key do nothing; nothing is typed into the dialog itself.
    assert_eq!(open.key(Scan::plain(ESCAPE), "Escape"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(0x20), "D"), Answer::Nothing);
    assert_eq!(open.typed('1'), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
}

#[test]
fn a_move_is_the_engine_s_and_the_click_ends_at_the_refresh() {
    let mut open = opened(guards());
    press_at(&mut open, lower(1));
    // A move to an empty upper slot: the engine's `Move`, the hover deferred.
    assert_eq!(
        press_at(&mut open, upper(3)),
        moved(slot(false, 1), slot(true, 3))
    );
    assert_eq!(open.status(), "move many2");
    // The engine's view after it: nothing selected, Split disabled, the bars drawn again, the
    // hover again over the upper slot (its select now).
    open.refresh(guards_left(), 2, &texts());
    assert_eq!(open.status(), "upper many2");
    assert_eq!(open.mode(), Mode::Select);
    assert!(open.window.message.shown.state(SPLIT).disabled);
    assert!((0..7).all(|i| hidden(&open, upper(i)) && hidden(&open, lower(i))));
    let slots = Bar::Upper.ids().slots;
    assert!(!hidden(&open, slots + 3) && hidden(&open, Bar::Lower.ids().slots + 1));
    assert_eq!(open.army().upper[3], stack(2, 7));
    assert_eq!(open.army().title, "guards");
    // A merge and an exchange are moves too; a refresh with no click pending keeps the hover.
    press_at(&mut open, upper(3));
    assert_eq!(
        press_at(&mut open, lower(0)),
        moved(slot(true, 3), slot(false, 0))
    );
    open.refresh(guards_left(), 2, &texts());
    press_at(&mut open, lower(0));
    let p = centre(&open, lower(2));
    open.moved(p, false);
    assert_eq!(open.status(), "exchange many0 many4");
    assert_eq!(open.press(p, false), moved(slot(false, 0), slot(false, 2)));
    open.refresh(guards_left(), 2, &texts());
    let status = open.status().to_string();
    open.refresh(guards_left(), 2, &texts());
    assert_eq!(open.status(), status);
}

#[test]
fn a_second_click_views_the_stack_with_its_dismiss_as_the_bars_allow() {
    let at = |upper_bar: bool, slot: u8| At {
        whose: if upper_bar {
            Whose::Group
        } else {
            Whose::Hero(7)
        },
        slot,
    };
    let view = |at: At, dismiss: bool| {
        Answer::Open(Opening::Creature {
            at,
            dismiss,
            held: false,
        })
    };
    // A lower stack of three: its Dismiss offered.
    let mut open = opened(guards_left());
    press_at(&mut open, lower(0));
    assert_eq!(press_at(&mut open, lower(0)), view(at(false, 0), true));
    // Laid out by no host: the click ends at once, its hover again (the select's).
    assert_eq!(open.give(None), Answer::Changed);
    assert_eq!((open.status(), open.mode()), ("lower many0", Mode::Select));
    // An upper stack: always.
    press_at(&mut open, upper(3));
    assert_eq!(press_at(&mut open, upper(3)), view(at(true, 3), true));
    // The hero's last stack: none.
    let mut last = guards();
    last.lower = vec![stack(0, 12), None, None, None, None, None, None];
    let mut open = opened(last);
    press_at(&mut open, lower(0));
    assert_eq!(press_at(&mut open, lower(0)), view(at(false, 0), false));
}

#[test]
fn split_s_target_opens_the_split_dialog_with_the_bars_flags() {
    let mut open = opened(guards_left());
    press_at(&mut open, lower(0));
    let p = centre(&open, SPLIT);
    open.press(p, false);
    open.release();
    let shared = |from: (bool, u8), to: (bool, u8), keep| {
        let at = |(upper_bar, slot): (bool, u8)| At {
            whose: if upper_bar {
                Whose::Group
            } else {
                Whose::Hero(7)
            },
            slot,
        };
        Answer::Open(Opening::Split(Shared {
            from: at(from),
            to: at(to),
            keep,
        }))
    };
    assert_eq!(
        press_at(&mut open, upper(0)),
        shared((false, 0), (true, 0), [true, false])
    );
    // The click's end: the split mode off, Split disabled, the hover over the empty slot.
    open.give(None);
    assert!(open.window.message.shown.state(SPLIT).disabled);
    assert_eq!((open.status(), open.mode()), ("empty", Mode::None));
    assert!((0..7).all(|i| hidden(&open, upper(i)) && hidden(&open, lower(i))));
    // With Shift from the group into the hero's army.
    press_at(&mut open, upper(3));
    let p = centre(&open, lower(5));
    open.moved(p, true);
    assert_eq!(open.mode(), Mode::Split);
    assert_eq!(
        open.press(p, true),
        shared((true, 3), (false, 5), [false, true])
    );
}

#[test]
fn the_portrait_opens_the_hero_screen_s_notice_whose_ok_ends_the_click() {
    let mut open = opened(guards());
    press_at(&mut open, lower(0));
    assert_eq!(press_at(&mut open, PORTRAIT), Answer::Open(Opening::Hero));
    // A notice: here the dialog's own window stands for it (its OK).
    let notice = message::Open::new(open.window.message.clone());
    assert_eq!(open.give(Some(Child::Notice(notice))), Answer::Changed);
    assert!(matches!(open.child(), Some(Child::Notice(_))));
    assert_eq!(open.boxes().len(), 2);
    let ok = centre(&open, OK);
    // Every input is the notice's: the dialog's own keys and slots take none.
    assert!(!open.moved(centre(&open, lower(1)), false));
    assert_eq!(
        open.right_press(centre(&open, lower(1)), false),
        Answer::Nothing
    );
    assert_eq!(open.typed('1'), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.press(ok, false), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed);
    assert!(open.child().is_none());
    assert!(open.window.message.shown.state(SPLIT).disabled);
    // Its key closes it too.
    press_at(&mut open, PORTRAIT);
    let notice = message::Open::new(open.window.message.clone());
    open.give(Some(Child::Notice(notice)));
    assert_eq!(open.key(Scan::plain(0x20), "D"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "Return"), Answer::Changed);
    assert_eq!(open.key_up("Return"), Answer::Changed);
    assert!(open.child().is_none());
    assert!(!open.draws("PLAYERS.PAL").is_empty());
}

#[test]
fn a_right_press_holds_a_stack_s_creature_dialog() {
    let mut open = opened(guards());
    let p = centre(&open, lower(1));
    open.moved(p, false);
    assert_eq!(
        open.right_press(p, false),
        Answer::Open(Opening::Creature {
            at: At {
                whose: Whose::Hero(7),
                slot: 1
            },
            dismiss: false,
            held: true,
        })
    );
    // An empty slot, the background: nothing.
    assert_eq!(
        open.right_press(centre(&open, upper(1)), false),
        Answer::Nothing
    );
    assert_eq!(
        open.right_press(centre(&open, BACKGROUND), false),
        Answer::Nothing
    );
    // The portrait: the click in the hover's mode.
    let p = centre(&open, PORTRAIT);
    open.moved(p, false);
    assert_eq!(open.right_press(p, false), Answer::Open(Opening::Hero));
    assert_eq!(open.boxes(), vec![[125, 102, 549, 392]]);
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

#[test]
fn a_press_or_key_on_nothing_that_clicks_does_nothing() {
    let mut open = opened(guards());
    // The crest: no slot's frame, no button.
    let p = centre(&open, 0x64);
    assert_eq!(open.press(p, false), Answer::Nothing);
    assert_eq!(open.key_up("Return"), Answer::Nothing);
    // A notice over it: a press on nothing of its own, its draws over the dialog's.
    let alone = open.draws("PLAYERS.PAL").len();
    let notice = message::Open::new(open.window.message.clone());
    open.give(Some(Child::Notice(notice)));
    assert_eq!(open.press([0, 0], false), Answer::Nothing);
    assert!(open.draws("PLAYERS.PAL").len() > alone);
}

/// A garrison's exchange (E24 M6 T4a, design §6.15): hero 7's Pikemen, Archers and Griffins
/// below, the garrison's six Unicorns and one Dwarf above, its bar's owner `owner`.
fn exchange(owner: Option<u8>) -> Army {
    Army {
        title: "garrison".into(),
        garrison: Some(Garrison { owner }),
        upper: vec![stack(24, 6), None, stack(16, 1), None, None, None, None],
        ..guards()
    }
}

fn exchanged(owner: Option<u8>) -> Open {
    let texts = texts();
    let army = exchange(owner);
    let window = layout(&the_layout(), &army, 0, &texts);
    Open::new(window, army, Hints::town(&texts), Memory::new(Bugs::Fixed))
}

/// Slot `slot` of the garrison (`upper`) or of hero 7's army as the engine's commands name it.
fn exchange_slot(upper_bar: bool, slot: u8) -> ArmySlot {
    let army = if upper_bar {
        ArmyRef::MapGarrison {}
    } else {
        ArmyRef::Hero { hero: 7 }
    };
    ArmySlot { army, slot }
}

#[test]
fn an_exchange_s_title_is_big_and_its_garrison_s_picture_comes_last() {
    // garrison_dialog_create 0x5CE830, then garrison_exchange_create's title and picture.
    let open = exchanged(Some(0));
    let dialog = &open.window.message.dialog;
    let ids: Vec<u16> = dialog.items.iter().map(Item::id).collect();
    assert_eq!(ids[ids.len() - 3..], [0x7802, TITLE, GARRISON_PICTURE]);
    match dialog.item(TITLE) {
        Some(Item::Label(Label { font, colour, .. })) => {
            assert_eq!((font.as_str(), *colour), ("bigfont.fnt", 7));
        }
        other => panic!("the title: {other:?}"),
    }
    match dialog.item(GARRISON_PICTURE) {
        Some(Item::Def(Def {
            def,
            at,
            size,
            frame,
            ..
        })) => {
            assert_eq!(def.as_deref(), Some("AVCgar10.def"));
            assert_eq!((*at, *size, *frame), (GARRISON_AT, [128, 64], 0));
        }
        other => panic!("the picture: {other:?}"),
    }
    let shown = &open.window.message.shown;
    assert_eq!(shown.texts[&TITLE], "garrison");
    // The crest at the garrison's owner's frame; none for a garrison of no owner.
    assert_eq!(shown.frames[&0x64], 0);
    assert!(!hidden(&open, 0x64));
    let blue = exchanged(Some(1));
    assert_eq!(blue.window.message.shown.frames[&0x64], 1);
    let fixed = exchanged(None);
    assert!(hidden(&fixed, 0x64));
    // The army dialog's title stays medium, with no picture.
    let army = opened(guards());
    assert!(army.window.message.dialog.item(GARRISON_PICTURE).is_none());
}

#[test]
fn an_own_garrison_s_exchange_has_the_army_dialog_s_moves_with_the_town_s_selects() {
    let mut open = exchanged(Some(0));
    let p = centre(&open, upper(0));
    open.moved(p, false);
    assert_eq!(
        (open.status(), open.mode()),
        ("in garrison many24", Mode::Select)
    );
    let p = centre(&open, lower(1));
    open.moved(p, false);
    assert_eq!(open.status(), "visiting many2");
    // A garrison's stack selected: Split enabled, a move to the hero's army the engine's.
    press_at(&mut open, upper(0));
    assert!(!open.window.message.shown.state(SPLIT).disabled);
    assert_eq!(
        press_at(&mut open, lower(3)),
        moved(exchange_slot(true, 0), exchange_slot(false, 3))
    );
    open.refresh(exchange(Some(0)), 2, &texts());
    // A swap across the bars and a view with Dismiss of the garrison's stack.
    press_at(&mut open, lower(0));
    let p = centre(&open, upper(2));
    open.moved(p, false);
    assert_eq!(open.status(), "exchange many0 many16");
    assert_eq!(
        open.press(p, false),
        moved(exchange_slot(false, 0), exchange_slot(true, 2))
    );
    open.refresh(exchange(Some(0)), 2, &texts());
    press_at(&mut open, upper(2));
    assert_eq!(
        press_at(&mut open, upper(2)),
        Answer::Open(Opening::Creature {
            at: At {
                whose: Whose::MapGarrison,
                slot: 2
            },
            dismiss: true,
            held: false,
        })
    );
}

#[test]
fn a_garrison_of_another_owner_takes_only_into_its_empty_slots() {
    for owner in [None, Some(1)] {
        let mut open = exchanged(owner);
        press_at(&mut open, lower(1));
        let mut over = |id, shift| {
            let p = centre(&open, id);
            open.moved(p, shift);
            (open.status().to_string(), open.mode())
        };
        // Its empty slot: a move or a split (no owner test).
        assert_eq!(over(upper(1), false), ("move many2".into(), Mode::Move));
        assert_eq!(over(upper(1), true), ("split-army".into(), Mode::Split));
        // Its held slot: only the select, of another creature or the same.
        assert_eq!(
            over(upper(0), false),
            ("in garrison many24".into(), Mode::Select)
        );
        // The hero's own bar keeps its moves.
        assert_eq!(
            over(lower(0), false),
            ("exchange many2 many0".into(), Mode::Move)
        );
        // A move into its empty slot is the engine's.
        assert_eq!(
            press_at(&mut open, upper(1)),
            moved(exchange_slot(false, 1), exchange_slot(true, 1))
        );
        open.refresh(exchange(owner), 2, &texts());
        // Its stack selected: Split disabled, every hover the select's, itself too.
        press_at(&mut open, upper(2));
        assert!(!hidden(&open, upper(2)));
        assert!(open.window.message.shown.state(SPLIT).disabled);
        let mut over = |id| {
            let p = centre(&open, id);
            open.moved(p, false);
            (open.status().to_string(), open.mode())
        };
        assert_eq!(over(upper(2)), ("in garrison one16".into(), Mode::Select));
        assert_eq!(over(lower(0)), ("visiting many0".into(), Mode::Select));
        assert_eq!(over(lower(5)), ("empty".into(), Mode::None));
        // A press selects again: nothing else.
        assert_eq!(press_at(&mut open, lower(0)), Answer::Changed);
        assert!(!hidden(&open, lower(0)) && hidden(&open, upper(2)));
        assert!(!open.window.message.shown.state(SPLIT).disabled);
    }
    // Of the same creature: the select too, with Shift.
    let mut army = exchange(None);
    army.upper[0] = stack(2, 4);
    let texts = texts();
    let window = layout(&the_layout(), &army, 0, &texts);
    let mut open = Open::new(window, army, Hints::town(&texts), Memory::new(Bugs::Fixed));
    press_at(&mut open, lower(1));
    let p = centre(&open, upper(0));
    open.moved(p, true);
    assert_eq!(
        (open.status(), open.mode()),
        ("in garrison many2", Mode::Select)
    );
}

#[test]
fn a_button_down_reports_its_press_sample_once_a_disabled_one_none() {
    // E24 M7 T8b (`h3_ui::press`): the OK's press its `button.wav`, taken once; the disabled
    // Split's none; the OK by Enter again its own.
    let mut open = opened(guards());
    assert!(open.window.message.shown.state(SPLIT).disabled);
    let split = centre(&open, SPLIT);
    open.press(split, false);
    open.release();
    assert!(open.sounds().is_empty());
    let ok = centre(&open, OK);
    open.press(ok, false);
    assert_eq!(open.sounds(), ["button.wav"]);
    assert!(open.sounds().is_empty());
    open.release();
    assert!(open.sounds().is_empty());
    let mut open = opened(guards());
    open.key(Scan::plain(RETURN), "Return");
    assert_eq!(open.sounds(), [h3_ui::press::SAMPLE]);
}
