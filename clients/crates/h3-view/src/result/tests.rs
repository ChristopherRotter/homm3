use super::*;
use alloc::string::ToString;
use alloc::vec;

fn assets() -> ResultLayout {
    ResultLayout {
        picture: "CPResult.pcx".to_string(),
        title_font: "BigFont.fnt".to_string(),
        font: "smalfont.fnt".to_string(),
        font_palette: "game.pal".to_string(),
        creatures: "TwCrPort.def".to_string(),
        losses: "cprsmall.def".to_string(),
        artifacts: "artifact.def".to_string(),
        button_back: "Box64x30.pcx".to_string(),
        ok: "iOkay.def".to_string(),
        clip: [272, 89],
    }
}

fn texts() -> Texts {
    Texts::of(&Catalogue::default(), "the result".to_string())
}

fn hero(name: &str) -> Face {
    Face::Hero {
        name: name.to_string(),
        portrait: Some("HPL000Kn.PCX".to_string()),
    }
}

/// A label: its id, place, size, font, colour, alignment and text.
type Labelled<'w> = (u16, [i32; 2], [i32; 2], &'w str, u32, u32, &'w str);

fn labels(window: &MessageBox) -> Vec<Labelled<'_>> {
    window
        .dialog
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Label(l) => Some((
                l.id,
                l.at,
                l.size,
                l.font.as_str(),
                l.colour,
                l.align,
                window.shown.texts.get(&l.id).map_or("", String::as_str),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn the_window_is_laid_out_as_the_executable_builds_it() {
    let sides = [
        Side {
            face: hero("Orrin"),
            victorious: false,
            losses: Vec::new(),
        },
        Side {
            face: hero("Crag Hack"),
            victorious: true,
            losses: Vec::new(),
        },
    ];
    let window = layout(&assets(), &texts(), &sides, 0);
    assert_eq!(window.dialog.place, [165, 19]);
    assert_eq!(window.dialog.shadow, Some([470, 561]));
    // The background first, in the viewing player's colours.
    assert!(matches!(
        &window.dialog.items[0],
        Item::Picture(p) if p.picture == "CPResult.pcx" && p.at == [0, 0] && p.size == Some([470, 561])
    ));
    assert_eq!(window.shown.players.get(&BACKGROUND), Some(&0));
    let (big, small) = ("BigFont.fnt", "smalfont.fnt");
    assert_eq!(
        labels(&window),
        vec![
            (0x100, [0, 290], [466, 100], big, 8, 1, "result.title"),
            (0x101, [0, 320], [466, 100], big, 4, 1, "result.attacker"),
            (0x102, [0, 412], [466, 100], big, 4, 1, "result.defender"),
            (ATTACKER_NAME, [89, 37], [115, 20], small, 4, 0, "Orrin"),
            (0xCB, [83, 112], [65, 20], small, 4, 2, ""),
            (
                DEFENDER_NAME,
                [266, 37],
                [115, 20],
                small,
                4,
                2,
                "Crag Hack"
            ),
            (0xCE, [266, 38], [115, 20], small, 4, 0, ""),
            (0x103, [17, 116], [84, 20], small, 1, 1, "result.defeated"),
            (
                0x104,
                [367, 116],
                [84, 20],
                small,
                1,
                1,
                "result.victorious"
            ),
            (TEXT, [68, 202], [332, 70], small, 4, 5, "the result"),
            (LOSSES, [42, 353], [384, 36], small, 1, 1, "result.none"),
            (
                LOSSES + 0x10,
                [42, 450],
                [384, 36],
                small,
                1,
                1,
                "result.none"
            ),
        ]
    );
    // The heroes' portraits as pictures; the OK with its back, Enter and Escape.
    for (id, at) in [
        (ATTACKER_PORTRAIT, [21, 38]),
        (DEFENDER_PORTRAIT, [392, 38]),
    ] {
        assert!(matches!(
            window.dialog.item(id),
            Some(Item::Picture(p)) if p.at == at && p.picture == "HPL000Kn.PCX"
        ));
    }
    let n = window.dialog.items.len();
    assert!(matches!(
        &window.dialog.items[n - 2],
        Item::Picture(p) if p.picture == "Box64x30.pcx" && p.at == [384, 506] && p.size == Some([66, 32])
    ));
    assert!(matches!(
        &window.dialog.items[n - 1],
        Item::Button(b) if b.id == OK && b.def == "iOkay.def" && b.at == [385, 507] && b.size == [64, 30]
    ));
    // The OK is a message box's, which its keys press (R5b-8).
    assert_eq!(OK, crate::message::OK);
}

#[test]
fn a_side_without_a_hero_shows_its_creature_the_defender_s_mirrored() {
    let creature = |original| Face::Creature {
        name: "Pikemen".to_string(),
        original: Some(original),
    };
    let sides = [
        Side {
            face: creature(0),
            victorious: true,
            losses: Vec::new(),
        },
        Side {
            face: creature(13),
            victorious: false,
            losses: Vec::new(),
        },
    ];
    let window = layout(&assets(), &texts(), &sides, 1);
    let def = |id| match window.dialog.item(id) {
        Some(Item::Def(d)) => Some((d.def.as_deref(), d.frame, d.mirrored)),
        _ => None,
    };
    assert_eq!(
        def(ATTACKER_PORTRAIT),
        Some((Some("TwCrPort.def"), 2, false))
    );
    assert_eq!(
        def(DEFENDER_PORTRAIT),
        Some((Some("TwCrPort.def"), 15, true))
    );
    // The mirror reaches the draw list.
    let draws = window.dialog.draws(&window.shown, "PLAYERS.PAL");
    assert!(draws.iter().any(|d| matches!(
        d,
        ui::Draw::Button { def, frame: 15, mirrored: true, x: 557, y: 57, .. } if def == "TwCrPort.def"
    )));
}

#[test]
fn a_face_the_client_lacks_is_drawn_empty() {
    // E17 M5 T8b2 (R5b-1): a hero without its portrait, a side without a creature to show.
    let sides = [
        Side {
            face: Face::Hero {
                name: String::new(),
                portrait: None,
            },
            victorious: false,
            losses: Vec::new(),
        },
        Side {
            face: Face::Creature {
                name: String::new(),
                original: None,
            },
            victorious: false,
            losses: Vec::new(),
        },
    ];
    let window = layout(&assets(), &texts(), &sides, 0);
    for (id, at, mirrored) in [
        (ATTACKER_PORTRAIT, [21, 38], false),
        (DEFENDER_PORTRAIT, [392, 38], true),
    ] {
        assert!(matches!(
            window.dialog.item(id),
            Some(Item::Def(d)) if d.def.is_none() && d.at == at && d.size == [58, 64] && d.mirrored == mirrored
        ));
    }
    assert_eq!(
        window.shown.texts.get(&ATTACKER_NAME).map(String::as_str),
        Some("")
    );
    // Nothing drawn at the portraits' places (the dialog's (165, 19) on).
    let draws = window.dialog.draws(&window.shown, "PLAYERS.PAL");
    let at = |x: i32, y: i32| [x, y] == [186, 57] || [x, y] == [557, 57];
    assert!(!draws.iter().any(|d| matches!(
        *d,
        ui::Draw::Button { x, y, .. } | ui::Draw::Picture { x, y, .. } if at(x, y)
    )));
}

#[test]
fn losses_are_centred_seven_at_most_their_counts_under_them() {
    let losses = |n: u32| (0..n).map(|k| (k, 10 + k)).collect::<Vec<_>>();
    let sides = [
        Side {
            face: hero("A"),
            victorious: true,
            losses: losses(1),
        },
        Side {
            face: hero("B"),
            victorious: false,
            losses: losses(9),
        },
    ];
    let window = layout(&assets(), &texts(), &sides, 0);
    let pictures: Vec<(u16, [i32; 2], u32)> = window
        .dialog
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Def(d) if d.def.as_deref() == Some("cprsmall.def") => Some((d.id, d.at, d.frame)),
            _ => None,
        })
        .collect();
    // One loss: (468 − 42) / 2 + 11; seven of nine: (468 − 294) / 2 + 11, then by 42.
    assert_eq!(pictures[0], (LOSSES, [224, 343], 2));
    assert_eq!(pictures.len(), 1 + LOSSES_SHOWN);
    assert_eq!(pictures[1], (LOSSES + 0x10, [98, 440], 2));
    assert_eq!(pictures[7], (LOSSES + 0x10 + 12, [98 + 6 * 42, 440], 8));
    let count = labels(&window)
        .into_iter()
        .find(|l| l.0 == LOSSES + 1)
        .map(|l| (l.1, l.2, l.6.to_string()));
    assert_eq!(count, Some(([219, 381], [32, 32], "10".to_string())));
}

#[test]
fn the_backdrop_darkens_the_whole_screen() {
    assert_eq!(
        backdrop([800, 600]),
        Draw::Dialog(ui::Draw::Darken {
            rect: [0, 0, 800, 600]
        })
    );
}

#[test]
fn the_shown_side_is_a_human_winner_s_else_the_other_one() {
    assert_eq!(shown_side(Some(0), [true, false]), 0);
    assert_eq!(shown_side(Some(1), [true, false]), 0);
    assert_eq!(shown_side(Some(0), [false, false]), 1);
    assert_eq!(shown_side(Some(1), [true, true]), 1);
    assert_eq!(shown_side(None, [true, true]), 1);
}

#[test]
fn a_side_that_gave_up_against_created_stacks_only_leaves_no_winner() {
    // BAT-END-001 (E17 M5 T8b2, R5b-3): the winner needs army survivors only after a retreat or
    // a surrender.
    assert_eq!(winner(Some(0), false, [false, false]), Some(0));
    assert_eq!(winner(Some(0), true, [true, false]), Some(0));
    assert_eq!(winner(Some(1), true, [true, false]), None);
    assert_eq!(winner(Some(2), true, [true, true]), None);
    assert_eq!(winner(None, true, [true, true]), None);
}

#[test]
fn the_text_follows_the_shown_side_s_fate() {
    let c = Catalogue::default();
    assert_eq!(
        text(&c, true, None, Some("Orrin"), 600),
        "result.wonresult.experience"
    );
    assert_eq!(text(&c, true, None, None, 600), "result.won");
    assert_eq!(
        text(&c, true, Some(GaveUp::Retreat), None, 0),
        "result.won.fled"
    );
    assert_eq!(
        text(&c, true, Some(GaveUp::Surrender), None, 0),
        "result.won.surrendered"
    );
    assert_eq!(text(&c, false, None, Some("Orrin"), 0), "result.lost");
    assert_eq!(
        text(&c, false, Some(GaveUp::Retreat), Some("Orrin"), 0),
        "result.lost.fled"
    );
    assert_eq!(
        text(&c, false, Some(GaveUp::Surrender), Some("Orrin"), 0),
        "result.lost.surrendered"
    );
    assert_eq!(text(&c, false, None, None, 0), "result.lost-army");
    assert_eq!(
        text(&c, false, Some(GaveUp::Retreat), None, 0),
        "result.lost.fled-army"
    );
    assert_eq!(
        text(&c, false, Some(GaveUp::Surrender), None, 0),
        "result.lost.surrendered-army"
    );
}

#[test]
fn behind_the_window_the_flags_stay_as_shown() {
    use crate::hero::HeroPose;
    let pose = |group, flag| HeroPose {
        group,
        frame: 0,
        flag,
    };
    let mut now = Moment {
        heroes: [Some(pose(3, 5)), None],
        ..Moment::default()
    };
    let before = Moment {
        heroes: [Some(pose(0, 4)), Some(pose(0, 2))],
        ..Moment::default()
    };
    behind(&mut now, &before);
    assert_eq!(now.heroes, [Some(pose(3, 4)), None]);
}

#[test]
fn behind_the_window_the_battle_before_is_read_once_for_its_time() {
    // E17 M5 T8a (R3-2): the moment before the window's time is read at its first frame and kept
    // for the next ones; read again once the time changed.
    use crate::hero::HeroPose;
    let moment = |flag| Moment {
        heroes: [
            Some(HeroPose {
                group: 0,
                frame: 0,
                flag,
            }),
            None,
        ],
        ..Moment::default()
    };
    let mut kept = Behind::default();
    let mut read = Vec::new();
    let mut flags = Vec::new();
    for (at, flag) in [(500, 4), (500, 9), (700, 6), (0, 2)] {
        let mut now = moment(1);
        kept.show(&mut now, at, |t| {
            read.push(t);
            moment(flag)
        });
        flags.push(now.heroes[0].map(|h| h.flag));
    }
    assert_eq!(read, [499, 699, 0]);
    assert_eq!(flags, [Some(4), Some(4), Some(6), Some(2)]);
}

#[test]
fn the_clip_is_the_tunes_over_the_slot() {
    assert_eq!(
        clip(&assets(), Tune::Retreat, 250),
        Draw::Video {
            start: "rtstart.bik".into(),
            looped: Some("rtloop.bik".into()),
            since: 250,
            x: 272,
            y: 89,
        }
    );
    let Draw::Video { looped, .. } = clip(&assets(), Tune::Win, 0) else {
        panic!("not a clip");
    };
    assert_eq!(looped, None);
}
