//! The scenario information during a game (E24 L8b): the screen in its mode over the map, its rows,
//! what it takes and what it does not.

use alloc::collections::BTreeSet;

use super::super::advanced::tests::advanced_texts;
use super::*;

/// The shell's screen, its options' texts with it.
fn template(bugs: Bugs) -> Scenario {
    let layout = parse_layout(LAYOUT).unwrap().scenario;
    let texts = Texts {
        advanced: Some(advanced_texts()),
        ..texts(bugs)
    };
    let looks = (layout.list, layout.description);
    Scenario::new(
        layout.dialog,
        looks,
        texts,
        vec![map("a.h3m", "Another")],
        bugs,
    )
}

/// Red, blue and tan of the map as they began: red's hero its own, blue without one, tan without a
/// town; blue and tan its allies' and its enemies' by the map's teams.
fn informed() -> Informed {
    let row = |name: &str| Row {
        name: Some(name.to_string()),
        town: Some(3),
        hero: None,
        bonus: Bonus::Artifact,
        handicap: 0,
    };
    let mut rows = [const { None }; 8];
    rows[0] = Some(Row {
        hero: Some((9, 60, "Gem".to_string())),
        ..row("Ann")
    });
    rows[1] = Some(Row {
        town: Some(8),
        bonus: Bonus::Resource,
        handicap: 2,
        ..row("Bo")
    });
    rows[2] = Some(Row {
        town: None,
        bonus: Bonus::Random,
        name: None,
        ..row("")
    });
    let mut entry = Entry {
        victory: Some(6),
        standard: true,
        loss: Some(0),
        // What a shell's own entry may hold beside.
        saved: Some(Saved::default()),
        ..map("", "Playing")
    };
    // A colour the map offers that is not in the game.
    entry.seats[5].computer = true;
    // One only a human may play stays so, whoever looks.
    entry.seats[0].computer = false;
    Informed {
        title: "Scenario".to_string(),
        entry,
        rows,
        local: 1,
        difficulty: 3,
        duration: 4,
        handicaps: true,
        victory: "Take Alpha".to_string(),
        loss: "Lose Beta".to_string(),
    }
}

fn informing(bugs: Bugs, informed: Informed) -> Scenario {
    let look = parse_layout(LAYOUT).unwrap().scenario.informed;
    template(bugs).informing(&look, informed)
}

/// The pictures drawn, by their place.
fn pictures(draws: &[Draw]) -> Vec<(String, [i32; 2])> {
    (draws.iter())
        .filter_map(|d| match d {
            Draw::Picture { picture, x, y, .. } => Some((picture.clone(), [*x, *y])),
            _ => None,
        })
        .collect()
}

/// The texts drawn at `at`, one after another.
fn at(draws: &[Draw], at: [i32; 2]) -> Vec<String> {
    (draws.iter())
        .filter_map(|d| match d {
            Draw::Label { x, y, text, .. } if [*x, *y] == at => Some(text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_map_without_a_name_has_none_in_a_game_under_way() {
    // The review's R-l8b-8: "Unnamed" is the list's word; a game under way shows the map's own string.
    let mut informed = informed();
    informed.entry.name = String::new();
    let shown = informing(Bugs::Original, informed);
    let name = label(&shown.draws("PLAYERS.PAL"), NAME);
    assert_eq!(name.unwrap_or_default(), "");
}

#[test]
fn it_tells_the_game_under_way_over_the_map() {
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let s = informing(bugs, informed());
        assert!(s.is_information() && !template(bugs).is_information());
        assert!(!s.is_save() && s.advanced_showing());
        let draws = s.draws("PLAYERS.PAL");
        let drawn = pictures(&draws);
        // The two panels at the dialog's corner (18, 7) and its (393, 0).
        assert!(drawn.contains(&("AdvOptBk.pcx".to_string(), [18, 7])));
        assert!(drawn.contains(&("GSelPop1.pcx".to_string(), [411, 7])));
        // The header, the game's words and difficulty, the marks and the title, once.
        let text = |id| label(&draws, id).unwrap_or_default();
        assert_eq!(text(NAME), "Playing");
        assert_eq!(
            (text(VICTORY), text(LOSS)),
            ("Take Alpha".into(), "Lose Beta".into())
        );
        assert_eq!(text(RATING), text_at(&s.texts.ratings, 3));
        assert_eq!(text(DATE), "");
        assert_eq!(at(&draws, [73, 25]), ["Scenario"]);
        assert_eq!(label(&draws, advanced::SUBTITLE), None);
        let selected = DIFFICULTIES.map(|id| (s.state(id).selected, s.state(id).disabled));
        assert_eq!(selected.map(|s| s.0), [false, false, false, true, false]);
        assert_eq!(selected.map(|s| s.1), [true; 5]);
        assert_eq!(s.duration(), Some(4));
        // Its rows: a picture for each flag, the bars, the names, who may play.
        for (r, letter) in [(0, 'r'), (1, 'b'), (2, 'y')] {
            let dy = 50 * r;
            assert!(drawn.contains(&(format!("adopflg{letter}.pcx"), [29, 131 + dy])));
            assert!(drawn.contains(&(format!("adop{letter}pnl.pcx"), [72, 129 + dy])));
        }
        let flagged = drawn.iter().filter(|(p, _)| p.starts_with("adopflg"));
        assert!(
            flagged
                .map(|(p, _)| p.clone())
                .collect::<BTreeSet<_>>()
                .len()
                == 3
        );
        let row = |r: i32, x: i32, y: i32| at(&draws, [x, y + 50 * r]).pop().unwrap_or_default();
        let names = [0, 1, 2].map(|r| row(r, 77, 131));
        assert_eq!(names, ["Ann", "Bo", "Computer"]);
        assert_eq!(
            [0, 1, 2].map(|r| row(r, 77, 152)),
            ["human", "both", "computer"]
        );
        assert_eq!(
            [0, 1, 2].map(|r| row(r, 125, 152)),
            ["None", "Severe", "None"]
        );
        // The towns, the heroes and the bonuses.
        assert_eq!(
            [0, 1, 2].map(|r| row(r, 179, 163)),
            ["town 3", "town 8", "Random"]
        );
        assert_eq!([0, 1, 2].map(|r| row(r, 255, 163)), ["Gem", "None", "None"]);
        assert_eq!(
            [0, 1, 2].map(|r| row(r, 331, 163)),
            ["Artifact", "Resource", "Random"]
        );
        assert!(drawn.contains(&("HPS009.pcx".to_string(), [267, 131])));
        assert!(drawn.contains(&("hpsrand6.pcx".to_string(), [267, 181])));
        assert_eq!(frame(&draws, "ScnrStar.def", [343, 181]), Some(3));
        // No arrow; the bar dimmed; blue's own flag among its allies, the others' its enemies'.
        assert!(
            !draws
                .iter()
                .any(|d| matches!(d, Draw::Button { def, .. } if def.starts_with("adop")))
        );
        assert!(draws.iter().any(|d| matches!(
            d,
            Draw::Darken {
                rect: [73, 558, 194, 16]
            }
        )));
        let shown = |first: u16| {
            let ids = (first..first + 8).filter(|&id| !s.state(id).hidden);
            ids.map(|id| s.shown.frames[&id]).collect::<Vec<_>>()
        };
        assert_eq!((shown(ALLIES), shown(ENEMIES)), (vec![1], vec![0, 2]));
    }
    // The handicaps in a game of several humans alone.
    let alone = informing(
        Bugs::Fixed,
        Informed {
            handicaps: false,
            ..informed()
        },
    );
    assert!(
        at(&alone.draws(""), [125, 202])
            .iter()
            .all(String::is_empty)
    );
}

/// The players whose colours the pieces of a box's frame come in; every other DEF in its own.
fn framed(draws: &[Draw]) -> Vec<Option<u8>> {
    let defs = draws.iter().filter_map(|d| match d {
        Draw::Button { def, player, .. } => Some((def, player.as_ref().map(|p| p.player))),
        _ => None,
    });
    let (frame, others): (Vec<_>, Vec<_>) = defs.partition(|(def, _)| *def == "dialgbox.def");
    assert!(others.iter().all(|(_, player)| player.is_none()));
    frame.into_iter().map(|(_, player)| player).collect()
}

#[test]
fn the_screen_s_popups_before_a_game_are_framed_in_the_file_s_colours() {
    let mut s = template(Bugs::Fixed);
    let [x, y] = s.dialog.place;
    // The size's help, a message box, in the menus' player's; the teams' dialog in no player's.
    for (point, player) in [([725, 33], Some(BOX_PLAYER)), ([465, 409], None)] {
        assert!(s.right([x + point[0], y + point[1]]).changed, "{point:?}");
        let frame = framed(&s.box_draws(""));
        assert!(frame.len() >= 4, "{point:?}");
        assert!(frame.iter().all(|&p| p == player), "{point:?}");
        s.right_release();
    }
}

#[test]
fn it_takes_nothing_but_back_and_the_right_presses() {
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let informed = informed();
        let local = informed.local;
        let mut s = informing(bugs, informed);
        let whole = s.draws("");
        // A difficulty, a flag, a kind, a name, the bar and where the list's buttons were.
        for point in [
            [700, 480],
            [30, 140],
            [80, 160],
            [80, 140],
            [120, 560],
            [480, 90],
        ] {
            s.moved(point);
            let did = s.press(point);
            assert_eq!((did.sample, did.ended), (false, None), "{point:?}");
            assert_eq!(s.release().ended, None, "{point:?}");
            assert_eq!(s.draws(""), whole, "{point:?}");
        }
        // A town's popup, a hero's, a bonus's, the teams' dialog and an item's help, while held.
        for point in [
            [200, 140],
            [275, 140],
            [350, 140],
            [480, 410],
            [740, 34],
            [120, 565],
        ] {
            assert!(s.right(point).changed, "{point:?}");
            // Framed in the viewing player's colours, nothing else in them.
            let frame = framed(&s.box_draws(""));
            assert!(frame.len() >= 4, "{point:?}");
            assert!(frame.iter().all(|&p| p == Some(local)), "{point:?}");
            assert!(s.right_release().changed);
            assert_eq!(s.draws(""), whole);
        }
        // Blue has no hero, no popup; a flag, a kind and a handicap no help.
        for point in [[275, 190], [30, 140], [80, 160], [130, 160]] {
            s.right(point);
            assert_eq!(s.box_draws(""), [], "{point:?}");
            s.right_release();
        }
        // The keys: none of the screen's but Back's.
        for id in [LIST, ADVANCED, RANDOM, BEGIN] {
            assert_eq!(s.key(None, Some(Command::Dialog(id)), "S"), Did::default());
        }
        assert!(s.key(None, Some(Command::Dialog(BACK)), "Escape").changed);
        assert_eq!(s.key_up("Escape").ended, Some(Ended::Scenario(false)));
    }
}
