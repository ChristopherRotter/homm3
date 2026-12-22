//! The tavern dialog's tests (E24 M6 T6c1b): the items, the selection, the hints and their
//! screen, the presses, the keys and the clip's clock.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::*;

fn look() -> TavernLayout {
    TavernLayout {
        background: String::from("TPTavern.pcx"),
        description: String::from("TPTavDes.pcx"),
        status: String::from("TPTavRol.pcx"),
        frame: String::from("TPTavSel.pcx"),
        title_font: String::from("bigfont.fnt"),
        font: String::from("smalfont.fnt"),
        font_palette: String::from("game.pal"),
        recruit: String::from("TPTav01.def"),
        thieves: String::from("TPTav02.def"),
        cancel: String::from("iCancel.def"),
        clip: String::from("Tavern.bik"),
    }
}

fn texts() -> Texts {
    Texts {
        title: String::from("Tavern"),
        heroes: String::from("Heroes for Hire"),
        price: String::from("2500"),
        refusals: [
            String::from("poor"),
            String::from("full 8"),
            String::from("visitor"),
        ],
        thieves: String::from("Thieves' Guild"),
        gold: String::from("Hiring price"),
        cancel: String::from("Exit tavern"),
    }
}

fn offer(name: &str) -> Offer {
    Offer {
        portrait: format!("HPL{name}.pcx"),
        description: format!("{name} is a level 1 Knight"),
        select: format!("Select {name}"),
        recruit: format!("Recruit {name} the Knight"),
    }
}

fn tavern(offers: [Option<&str>; 2], refusal: Option<Refusal>) -> Tavern {
    Tavern {
        offers: offers.map(|o| o.map(offer)),
        rumour: Some(String::from("After a tip:\nA rumour.")),
        refusal,
        human: true,
    }
}

const CLIP: Clip = Clip {
    frames: 75,
    rate: [15, 1],
};

fn opened(tavern: &Tavern, bugs: Bugs) -> Open {
    let window = layout(&look(), tavern, &texts(), (3, bugs));
    Open::new(window, tavern, &texts(), (CLIP, "Tavern.bik", bugs))
}

fn both() -> Open {
    opened(&tavern([Some("A"), Some("B")], None), Bugs::Original)
}

/// A point `at` from the dialog's corner, on the screen.
fn on(at: [i32; 2]) -> [i32; 2] {
    [PLACE[0] + at[0], PLACE[1] + at[1]]
}

const ON_FIRST: [i32; 2] = [100, 330];
const ON_SECOND: [i32; 2] = [190, 330];
const ON_RECRUIT: [i32; 2] = [320, 380];
const ON_THIEVES: [i32; 2] = [50, 440];
const ON_CANCEL: [i32; 2] = [340, 440];
const ON_GOLD: [i32; 2] = [320, 300];
const ON_TITLE: [i32; 2] = [200, 30];
const ON_FRAME: [i32; 2] = [161, 330];

#[test]
fn the_items_in_the_executables_order() {
    let open = both();
    let message = &open.window;
    let ids: Vec<u16> = message.dialog.items.iter().map(Item::id).collect();
    assert_eq!(
        ids,
        [0, 10, 13, 8, 9, 1, 2, 3, 4, 7, 14, 5, 6, 15, 12, 11, CANCEL]
    );
    assert_eq!(message.dialog.place, PLACE);
    assert_eq!(message.dialog.shadow, Some(SIZE));
    let shown = &message.shown;
    assert_eq!(shown.players[&BACKGROUND], 3);
    assert_eq!(shown.texts[&TITLE], "Tavern");
    assert_eq!(shown.texts[&HEROES], "Heroes for Hire");
    assert_eq!(shown.texts[&PRICE], "2500");
    assert_eq!(shown.texts[&RUMOUR], "After a tip:\nA rumour.");
    assert_eq!(shown.texts[&DESCRIPTION], "A is a level 1 Knight");
    assert_eq!(shown.pictures[&PORTRAITS], "HPLA.pcx");
    assert_eq!(shown.pictures[&(PORTRAITS + 1)], "HPLB.pcx");
    assert!(!shown.state(FRAMES).hidden);
    assert!(shown.state(FRAMES + 1).hidden);
    assert!(open.recruits());
    assert_eq!(open.selected(), Some(0));
    assert_eq!(open.status(), "");
    assert_eq!(open.on_screen(), "");
    assert!(!open.holds_mouse());
}

#[test]
fn a_missing_offer_and_the_second_portraits_slip() {
    let second = tavern([None, Some("B")], None);
    let open = opened(&second, Bugs::Original);
    let shown = &open.window.shown;
    assert!(shown.state(PORTRAITS).hidden);
    assert!(shown.state(PORTRAITS + 1).hidden, "the original's slip");
    assert!(shown.state(FRAMES).hidden);
    assert!(!shown.state(FRAMES + 1).hidden);
    assert_eq!(shown.texts[&DESCRIPTION], "B is a level 1 Knight");
    assert_eq!(open.selected(), Some(1));
    assert!(open.recruits());
    let fixed = opened(&second, Bugs::Fixed);
    assert_eq!(fixed.window.shown.pictures[&(PORTRAITS + 1)], "HPLB.pcx");
    assert!(!fixed.window.shown.state(PORTRAITS + 1).hidden);
    // Recruit's hint by the slot last pressed, none pressed here: empty, the original's; the
    // fixed profile's the selected offer's (E24 M6 T8, R5-9).
    for (bugs, hint) in [(Bugs::Original, ""), (Bugs::Fixed, "Recruit B the Knight")] {
        let mut open = opened(&second, bugs);
        open.hover(on(ON_RECRUIT));
        assert_eq!(open.status(), hint, "{bugs:?}");
    }
    let first = opened(&tavern([Some("A"), None], None), Bugs::Original);
    assert_eq!(first.window.shown.pictures[&PORTRAITS], "HPLA.pcx");
    assert!(first.window.shown.state(PORTRAITS + 1).hidden);
    let none = opened(&tavern([None, None], None), Bugs::Original);
    assert_eq!(none.selected(), None);
    assert!(!none.recruits());
    assert_eq!(none.window.shown.texts[&DESCRIPTION], "");
}

#[test]
fn recruit_refused_and_not_a_humans_disabled() {
    let mut poor = opened(
        &tavern([Some("A"), Some("B")], Some(Refusal::Poor)),
        Bugs::Original,
    );
    assert!(!poor.recruits());
    assert!(poor.window.shown.state(RECRUIT).disabled);
    assert!(poor.hover(on(ON_RECRUIT)));
    assert_eq!(poor.status(), "poor");
    assert_eq!(poor.press(on(ON_RECRUIT)), Answer::Nothing);
    assert_eq!(poor.key(0x1C, "Return"), Answer::Nothing);
    assert!(
        poor.sounds().is_empty(),
        "a disabled button presses nothing"
    );
    for (refusal, text) in [(Refusal::Full, "full 8"), (Refusal::Visitor, "visitor")] {
        let mut open = opened(
            &tavern([Some("A"), Some("B")], Some(refusal)),
            Bugs::Original,
        );
        open.hover(on(ON_RECRUIT));
        assert_eq!(open.status(), text);
    }
    let mut computer = tavern([Some("A"), Some("B")], None);
    computer.human = false;
    let mut open = opened(&computer, Bugs::Original);
    // E24 M7 T6e2 (0x5D824A, read): disabled, not hidden; its hover an empty line (the original's
    // keeps the last text written, 0x5D79D9; MCL-Q313 answered (c)).
    let state = open.window.shown.state(RECRUIT);
    assert!(state.disabled && !state.hidden);
    assert!(!open.recruits());
    open.hover(on(ON_RECRUIT));
    assert_eq!(open.status(), "");
    open.hover(on(ON_CANCEL));
    assert_eq!(open.status(), "Exit tavern");
    // The guild's button too (MCL-Q326 (a)): no press, no T, no sample, an empty line.
    open.hover(on(ON_THIEVES));
    assert_eq!(open.status(), "");
    let state = open.window.shown.state(THIEVES);
    assert!(state.disabled && !state.hidden);
    for at in [ON_RECRUIT, ON_THIEVES] {
        assert_eq!(open.press(on(at)), Answer::Nothing);
        assert_eq!(open.release(), Answer::Nothing);
    }
    assert_eq!(open.key(0x14, "T"), Answer::Nothing);
    assert_eq!(open.key_up("T"), Answer::Nothing);
    assert!(open.sounds().is_empty());
}

#[test]
fn the_hints_reach_the_screen_at_a_whole_redraw() {
    let mut open = both();
    for (at, text) in [
        (ON_RECRUIT, "Recruit A the Knight"),
        (ON_SECOND, "Select B"),
        (ON_THIEVES, "Thieves' Guild"),
        (ON_CANCEL, "Exit tavern"),
        (ON_GOLD, "Hiring price"),
        (ON_TITLE, ""),
        (ON_FRAME, ""),
    ] {
        assert!(open.hover(on(at)), "{at:?}");
        assert_eq!(open.status(), text);
        assert_eq!(open.on_screen(), "", "not shown");
    }
    assert!(!open.hover(on(ON_FRAME)), "the same item");
    open.hover(on(ON_CANCEL));
    assert!(open.hover([10, 10]), "off the dialog");
    assert_eq!(open.status(), "");
    assert!(!open.hover([12, 10]), "still off it");
    open.hover(on(ON_SECOND));
    assert_eq!(open.press(on(ON_SECOND)), Answer::Changed);
    assert_eq!(open.on_screen(), "Select B");
    let draws = open.draws("PLAYERS.PAL", 0);
    assert!(
        draws
            .iter()
            .any(|d| matches!(d, Draw::Label { text, .. } if text == "Select B"))
    );
    let mut fixed = opened(&tavern([Some("A"), Some("B")], None), Bugs::Fixed);
    fixed.hover(on(ON_CANCEL));
    assert_eq!(fixed.on_screen(), "Exit tavern");
    fixed.forget_hover();
    assert!(fixed.hover(on(ON_CANCEL)));
}

#[test]
fn a_window_closed_over_it_redraws_it_whole() {
    // E24 M6 T6c2b: the guild's hint written, not shown, until the guild's window closes over the
    // dialog; the item last entered kept.
    let mut open = both();
    assert!(open.hover(on(ON_THIEVES)));
    assert_eq!(open.on_screen(), "");
    open.redrawn();
    assert_eq!(open.on_screen(), "Thieves' Guild");
    assert!(!open.hover(on(ON_THIEVES)), "the same item");
}

#[test]
fn an_offer_pressed_selects_it_and_recruits_hint_follows_the_slot() {
    let mut open = both();
    assert_eq!(open.press(on(ON_SECOND)), Answer::Changed);
    assert_eq!(open.selected(), Some(1));
    let shown = &open.window.shown;
    assert!(shown.state(FRAMES).hidden);
    assert!(!shown.state(FRAMES + 1).hidden);
    assert_eq!(shown.texts[&DESCRIPTION], "B is a level 1 Knight");
    open.hover(on(ON_RECRUIT));
    assert_eq!(open.status(), "Recruit B the Knight");
    // A missing offer's press takes the slot alone: Recruit's hint none, the selection kept.
    let mut missing = opened(&tavern([None, Some("B")], None), Bugs::Original);
    missing.hover(on(ON_RECRUIT));
    assert_eq!(missing.status(), "", "the slot 0 at the opening");
    missing.hover(on(ON_FIRST));
    assert_eq!(missing.status(), "");
    assert_eq!(missing.press(on(ON_FIRST)), Answer::Changed);
    assert_eq!(missing.selected(), Some(1));
    assert_eq!(missing.right_press(on(ON_FIRST)), Answer::Changed);
    assert_eq!(missing.press(on(ON_TITLE)), Answer::Nothing);
    assert_eq!(missing.press([5, 5]), Answer::Nothing);
}

#[test]
fn the_right_press_holds_a_present_offer_and_nothing_else() {
    let mut open = both();
    open.hover(on(ON_SECOND));
    assert_eq!(open.right_press(on(ON_SECOND)), Answer::Held(1));
    assert_eq!(open.selected(), Some(1));
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.on_screen(), "Select B");
    for at in [ON_RECRUIT, ON_CANCEL, ON_GOLD, ON_TITLE] {
        open.hover(on(at));
        assert_eq!(open.right_press(on(at)), Answer::Nothing, "{at:?}");
        assert_eq!(open.right_release(), Answer::Nothing, "{at:?}: no redraw");
        assert_eq!(open.on_screen(), "Select B");
    }
    assert_eq!(open.right_press([5, 5]), Answer::Nothing);
    // Held by the mouse, a button drops the right press; the right release lets it go.
    assert_eq!(open.press(on(ON_CANCEL)), Answer::Changed);
    assert!(open.holds_mouse());
    assert!(!open.hover(on(ON_RECRUIT)));
    assert_eq!(open.right_press(on(ON_SECOND)), Answer::Nothing);
    assert_eq!(open.right_release(), Answer::Cancel);
}

#[test]
fn the_buttons_click_at_their_release() {
    let mut open = both();
    assert_eq!(open.press(on(ON_RECRUIT)), Answer::Changed);
    assert_eq!(open.press(on(ON_CANCEL)), Answer::Nothing, "held");
    assert_eq!(open.moved(on(ON_TITLE)), Answer::Changed);
    assert_eq!(open.moved(on(ON_RECRUIT)), Answer::Changed);
    assert_eq!(
        open.sounds(),
        [crate::press::SAMPLE; 2],
        "down, then back over it"
    );
    assert!(open.sounds().is_empty());
    assert_eq!(open.release(), Answer::Recruit(0));
    assert_eq!(open.press(on(ON_THIEVES)), Answer::Changed);
    assert_eq!(open.release(), Answer::Thieves);
    assert_eq!(open.press(on(ON_CANCEL)), Answer::Changed);
    assert_eq!(open.moved(on(ON_TITLE)), Answer::Changed);
    assert_eq!(open.release(), Answer::Changed, "off it: no click");
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.moved(on(ON_TITLE)), Answer::Nothing);
}

#[test]
fn the_hotkeys() {
    let mut open = both();
    assert_eq!(open.key(0x1C, "Return"), Answer::Changed);
    assert_eq!(open.sounds(), [crate::press::SAMPLE]);
    assert_eq!(open.key(0x01, "Escape"), Answer::Nothing, "held");
    assert_eq!(open.key_up("Return"), Answer::Recruit(0));
    assert_eq!(open.key(0x14, "t"), Answer::Changed);
    assert_eq!(open.key_up("t"), Answer::Thieves);
    assert_eq!(open.key(0x01, "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Cancel);
    // A key's release a held hero screen took (R5-1): its button up again, no click; another
    // key's release lets nothing go.
    assert_eq!(open.key(0x1C, "Return"), Answer::Changed);
    assert_eq!(open.right_press(on(ON_FIRST)), Answer::Held(0));
    assert_eq!(open.let_go("Escape"), Answer::Nothing);
    assert_eq!(open.let_go("Return"), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert_eq!(open.key(0x01, "Escape"), Answer::Changed);
    assert_eq!(open.key_up("Escape"), Answer::Cancel);
    assert_eq!(open.key(0x39, "space"), Answer::Nothing);
    assert_eq!(open.key_up("space"), Answer::Nothing);
}

#[test]
fn the_clips_clock() {
    let mut open = both();
    // Frame 0 from the opening, frame k from ⌊1000 (k + 1) / 15⌋ (measured: 133, 200, 266).
    for (since, frame) in [
        (0, 0),
        (132, 0),
        (133, 1),
        (199, 1),
        (200, 2),
        (265, 2),
        (266, 3),
        (1000, 14),
        (5000, 74),
        (5065, 74),
        (5066, 0),
        (5133, 1),
        (5200, 2),
    ] {
        assert_eq!(open.frame(since), frame, "{since}");
    }
    // Paused at 5230 (frame 2), resumed at 5731: frame 3 at once, the rest a period apart (the
    // probe's 5797, 5864, 5931, 5997).
    open.pause(5230);
    open.pause(5300);
    assert_eq!(open.frame(5600), 2);
    open.resume(5731);
    open.resume(5740);
    for (since, frame) in [
        (5731, 3),
        (5796, 3),
        (5797, 4),
        (5864, 5),
        (5931, 6),
        (5997, 7),
    ] {
        assert_eq!(open.frame(since), frame, "{since}");
    }
    let fixed = opened(&tavern([Some("A"), None], None), Bugs::Fixed);
    assert_eq!(fixed.frame(65), 0);
    assert_eq!(fixed.frame(66), 1);
    let bare = Open::new(
        layout(
            &look(),
            &tavern([Some("A"), None], None),
            &texts(),
            (0, Bugs::Original),
        ),
        &tavern([Some("A"), None], None),
        &texts(),
        (Clip::default(), "Tavern.bik", Bugs::Original),
    );
    assert_eq!(bare.frame(500), 0);
    assert!(
        !bare
            .draws("PLAYERS.PAL", 500)
            .iter()
            .any(|d| matches!(d, Draw::Picture { picture, .. } if picture.contains('#')))
    );
    let still = Open::new(
        layout(
            &look(),
            &tavern([Some("A"), None], None),
            &texts(),
            (0, Bugs::Original),
        ),
        &tavern([Some("A"), None], None),
        &texts(),
        (
            Clip {
                frames: 3,
                rate: [0, 1],
            },
            "Tavern.bik",
            Bugs::Original,
        ),
    );
    assert_eq!(still.frame(5000), 0);
}

#[test]
fn the_clips_next_change() {
    let mut open = both();
    // Frame 1 from 133 (frame 0 twice: the original's start), then a period apart; 0 again at
    // 5066.
    for (since, next) in [(0, 133), (132, 133), (133, 200), (266, 333), (5000, 5066)] {
        assert_eq!(open.next_change(since), Some(next), "{since}");
    }
    for since in [0, 132, 133, 199, 266, 5000, 5065] {
        let next = open.next_change(since).unwrap();
        assert_eq!(open.frame(next - 1), open.frame(since), "{since}");
        assert_ne!(open.frame(next), open.frame(since), "{since}");
    }
    // Paused: none; resumed at 5731 (its next frame at once): the next a period on, 5797.
    open.pause(5230);
    assert_eq!(open.next_change(5600), None);
    open.resume(5731);
    assert_eq!(open.next_change(5731), Some(5797));
    assert_eq!(open.next_change(5797), Some(5864));
    let fixed = opened(&tavern([Some("A"), None], None), Bugs::Fixed);
    assert_eq!(fixed.next_change(0), Some(66));
    let with = |clip: Clip| {
        let tavern = tavern([Some("A"), None], None);
        let window = layout(&look(), &tavern, &texts(), (0, Bugs::Original));
        Open::new(
            window,
            &tavern,
            &texts(),
            (clip, "Tavern.bik", Bugs::Original),
        )
    };
    for clip in [
        Clip::default(),
        Clip {
            frames: 1,
            rate: [15, 1],
        },
        Clip {
            frames: 3,
            rate: [0, 1],
        },
        Clip {
            frames: 3,
            rate: [15, 0],
        },
    ] {
        assert_eq!(with(clip).next_change(100), None, "{clip:?}");
    }
}

#[test]
fn the_clip_drawn_last_at_its_place() {
    let open = both();
    let draws = open.draws("PLAYERS.PAL", 200);
    assert_eq!(
        draws.last(),
        Some(&Draw::Picture {
            picture: String::from("Tavern.bik#2"),
            x: 272,
            y: 104,
            player: None,
            size: None,
        })
    );
    assert_eq!(open.clip_picture(7), "Tavern.bik#7");
}
