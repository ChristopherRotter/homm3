//! The scenario screen's save mode (E27 M5 T4a; design §3.1 to §3.6, §4.4): the screen over
//! `scn-save`'s three saves while Arrogance is played ([`saving`]): its items, the name's edit and
//! strip, the panel of the game with no save selected (the original's first save's description,
//! the client's the game's own: CLT-Q108 (b)), a row's name into the edit, the keys, Save's
//! overwrite question both ways, a new name, an empty one, Back; `scn-save-none`'s empty list.

use h3_ui::edit::Caret;

use super::load::{answer, box_text};
use super::*;

/// The game saved: Arrogance (36, SoD) at Normal, one human, its own description.
fn playing() -> Playing {
    Playing {
        header: Some(Entry {
            description: String::from("The game's own."),
            ..map("Arrogance.h3m", "Arrogance")
        }),
        difficulty: 1,
        extension: String::from(".GM1"),
    }
}

/// `scn-save`'s saves (the load's: Middletown's at Hard, Dawn of War's autosave at Expert,
/// Arrogance's at Easy), each map's description its name's.
fn saves() -> Vec<Entry> {
    let sized = |file: &str, name: &str, size, format| Entry {
        size,
        format: Some(format),
        description: format!("{name}'s story."),
        ..map(file, name)
    };
    vec![
        save(
            "AUTOSAVE.GM1",
            sized("Dawn of War.h3m", "Dawn of War", 72, Format::Ab),
            3,
            1,
        ),
        save(
            "small.GM1",
            sized("Arrogance.h3m", "Arrogance", 36, Format::SoD),
            0,
            2,
        ),
        save(
            "Week_one.GM1",
            sized("Middletown.h3m", "Middletown", 108, Format::RoE),
            2,
            3,
        ),
    ]
}

/// The save mode's screen over `saves` while [`playing`] is played.
fn saving_over(saves: Vec<Entry>, bugs: Bugs) -> Scenario {
    let layout = parse_layout(LAYOUT).unwrap();
    scenario(bugs).saving_over(
        saves,
        (&layout.scenario.save_begin, 0, 1),
        playing(),
        KEPT_SAVE,
    )
}

/// The save mode's screen over [`saves`].
fn saving(bugs: Bugs) -> Scenario {
    saving_over(saves(), bugs)
}

/// The name's edit drawn: its text and caret.
fn edit(draws: &[Draw]) -> Option<(String, Option<u32>)> {
    draws.iter().find_map(|d| match d {
        Draw::Edit {
            item, text, caret, ..
        } if item.id == NAME_EDIT => Some((text.clone(), *caret)),
        _ => None,
    })
}

/// The difficulty's buttons' frames drawn, easy first.
fn difficulty_frames(draws: &[Draw]) -> Vec<u32> {
    (0..5)
        .filter_map(|k| frame(draws, &format!("gspbut{}.def", k + 3), [506 + 32 * k, 456]))
        .collect()
}

/// A key down and up by the key table's `command`, as the original reads it (`scan`, its
/// profile's).
fn key(s: &mut Scenario, scan: Option<u8>, command: Option<Command>, by: &str) -> Did {
    let did = s.key(scan.map(Scan::plain), command, by);
    did.with(s.key_up(by))
}

#[test]
fn the_save_mode_opens_over_the_saves_with_the_kept_name() {
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let s = saving(bugs);
        assert!(s.is_save() && !s.is_load());
        assert!(s.showing());
        assert_eq!(s.background(), 1);
        let draws = s.draws("PLAYERS.PAL");
        // The title, Save on Begin's place, no panel buttons, labels or flags.
        assert_eq!(label(&draws, TITLE).as_deref(), Some("Save the game"));
        assert_eq!(frame(&draws, "scnrsav.def", [414, 535]), Some(0));
        for id in [LIST, ADVANCED, RANDOM, ALLIES_LABEL, ENEMIES_LABEL] {
            assert!(s.shown.state(id).hidden, "{id}");
        }
        assert!(flags(&draws).is_empty());
        // The strip under 16 rows, the kept name in the edit with the caret at its end.
        let strip = draws.iter().any(|d| {
            matches!(d, Draw::Picture { picture, x: 3, y: 520, .. } if picture == "gsstrip.pcx")
        });
        assert!(strip);
        assert_eq!(edit(&draws), Some((String::from("NEWGAME"), Some(7))));
        assert_eq!(s.save_text(), Some("NEWGAME"));
        assert_eq!(s.look.rows, SAVE_ROWS);
        assert_eq!(s.look.bar.size[1], SAVE_BAR);
        // The version's order, no save selected (none is named NEWGAME): the game's panel.
        assert_eq!(names(&draws), ["Week_one.GM1", "AUTOSAVE.GM1", "small.GM1"]);
        assert_eq!(s.rows(), (None, 0));
        assert_eq!(label(&draws, NAME).as_deref(), Some("Arrogance"));
        assert_eq!(label(&draws, DATE).as_deref(), Some(""));
        assert_eq!(label(&draws, RATING).as_deref(), Some("100%"));
        assert_eq!(difficulty_frames(&draws), [2, 3, 2, 2, 2]);
        assert_eq!(s.difficulty(), 1);
        assert!(s.typing() == (bugs == Bugs::Fixed));
        assert_eq!(s.save_name(), None);
    }
    // The description: the original's the list's first save's, the client's the game's own.
    let text = |s: &Scenario| label(&s.draws(""), DESCRIPTION).unwrap_or_default();
    assert!(text(&saving(Bugs::Original)).contains("Middletown's story."));
    assert!(text(&saving(Bugs::Fixed)).contains("The game's own."));
    // Another mode's screen has neither the strip nor the edit.
    let s = scenario(Bugs::Fixed);
    assert!(!s.is_save());
    assert!(s.shown.state(NAME_STRIP).hidden && s.shown.state(NAME_EDIT).hidden);
    assert_eq!(edit(&s.draws("")), None);
    assert_eq!((s.save_text(), s.save_name()), (None, None));
}

#[test]
fn the_rows_stop_at_sixteen_over_the_strip() {
    let many = (0..20)
        .map(|k| {
            save(
                &format!("s{k:02}.GM1"),
                map("Arrogance.h3m", "Arrogance"),
                0,
                k,
            )
        })
        .collect();
    let s = saving_over(many, Bugs::Fixed);
    assert_eq!(names(&s.draws("")).len(), usize::from(SAVE_ROWS));
    // The bar's page: the count less the rows plus one.
    assert_eq!(s.ticks(), 5);
}

#[test]
fn a_row_puts_its_save_s_name_into_the_edit_and_never_begins() {
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut s = saving(bugs);
        s.clock(1000);
        assert!(click(&mut s, [216, 160]).changed);
        let draws = s.draws("");
        assert_eq!(s.rows(), (Some(1), 0));
        assert_eq!(edit(&draws), Some((String::from("AUTOSAVE"), Some(8))));
        assert_eq!(label(&draws, NAME).as_deref(), Some("AUTOSAVE"));
        assert_eq!(difficulty_frames(&draws), [2, 2, 2, 3, 2]);
        assert_eq!(
            label(&draws, DESCRIPTION)
                .as_deref()
                .map(|t| t.contains("Dawn")),
            Some(true)
        );
        // A second press at once: no double press in the save mode.
        let did = click(&mut s, [216, 160]);
        assert_eq!(did.ended, None);
        assert_eq!(s.save_name(), None);
        // Another row, cut at its name's first full stop.
        click(&mut s, [216, 135]);
        assert_eq!(s.save_text(), Some("Week_one"));
    }
}

#[test]
fn the_original_s_edit_takes_every_key_but_enter_escape_and_tab() {
    let mut s = saving(Bugs::Original);
    click(&mut s, [216, 185]);
    assert_eq!(s.save_text(), Some("small"));
    // Down (0x50) the edit's: the selection stays (recorded, `scn-save` down); Delete (0x53) at
    // the end deletes nothing, no question (recorded, delete).
    let down = Some(Command::List(Scroll::Down));
    assert!(key(&mut s, Some(0x50), down, "Down").changed);
    assert_eq!(s.rows(), (Some(2), 0));
    assert!(key(&mut s, Some(0x53), Some(Command::Delete), "Delete").changed);
    assert_eq!(s.over, Over::Nothing);
    assert_eq!(s.save_text(), Some("small"));
    // BackSpace (0x0E) and a letter (A, 0x1E) the edit's.
    key(&mut s, Some(0x0E), None, "BackSpace");
    key(&mut s, Some(0x1E), Some(Command::Dialog(ADVANCED)), "A");
    assert_eq!(s.save_text(), Some("smala"));
    assert!(!s.shown.state(ADVANCED).selected);
    // A key the original does not read goes to the dialog: none of its own.
    assert_eq!(key(&mut s, None, down, "Down"), Did::default());
    // Escape is Back's.
    let back = key(&mut s, Some(0x01), Some(Command::Dialog(BACK)), "Escape");
    assert_eq!(back.ended, Some(Ended::Scenario(false)));
    assert_eq!(s.save_name(), None);
}

#[test]
fn an_edit_that_no_longer_names_the_selected_save_lets_it_go() {
    // E27 M5 T4b (the save name's own key, `sub_57D0B0`; recorded, `scn-save` name-cleared): the
    // first Backspace over `AUTOSAVE` lets the row go, the panel the game's, the kept save as it
    // was; keys that leave the name as it is keep the row (Delete at its end, Home).
    let mut s = saving(Bugs::Original);
    click(&mut s, [216, 160]);
    assert_eq!((s.rows(), s.kept()), ((Some(1), 0), "AUTOSAVE.GM1"));
    key(&mut s, Some(0x53), Some(Command::Delete), "Delete");
    key(&mut s, Some(0x47), None, "Home");
    assert_eq!(s.rows(), (Some(1), 0));
    key(&mut s, Some(0x4F), None, "End");
    assert!(key(&mut s, Some(0x0E), None, "BackSpace").changed);
    assert_eq!(s.save_text(), Some("AUTOSAV"));
    assert_eq!((s.rows(), s.kept()), ((None, 0), "AUTOSAVE.GM1"));
    let draws = s.draws("");
    assert_eq!(label(&draws, NAME).as_deref(), Some("Arrogance"));
    assert_eq!(label(&draws, DATE).as_deref(), Some(""));
    // Typed back, nothing selects it again; Save asks about the file all the same.
    let scan = |c: u8| h3_ui::edit::scan_of(c).map(|s| s.code);
    key(&mut s, scan(b'e'), None, "E");
    assert_eq!((s.save_text(), s.rows()), (Some("AUTOSAVe"), (None, 0)));
    // The client's profile: a typed character lets it go too.
    let mut s = saving(Bugs::Fixed);
    click(&mut s, [216, 160]);
    assert!(s.typed('x').changed);
    assert_eq!(s.rows(), (None, 0));
    // Outside the save mode nothing is let go; a refusal before any Save keeps the kept save, a
    // Save's end outside the save mode keeps nothing.
    let mut new_game = scenario(Bugs::Fixed);
    assert!(!new_game.save_edited());
    assert_eq!(new_game.saved().ended, Some(Ended::Scenario(true)));
    let mut s = saving(Bugs::Fixed);
    s.refuse_save();
    assert_eq!(s.kept(), KEPT_SAVE);
}

#[test]
fn the_client_s_edit_takes_its_keys_and_the_typed_text() {
    let mut s = saving(Bugs::Fixed);
    assert_eq!(s.contexts(), [Context::Edit, Context::Scenario]);
    // Up and Down move nothing; the page keys the list's.
    for scroll in [Scroll::Up, Scroll::Down] {
        assert_eq!(
            key(&mut s, None, Some(Command::List(scroll)), "Down"),
            Did::default()
        );
    }
    assert_eq!(s.rows(), (None, 0));
    assert!(
        key(
            &mut s,
            None,
            Some(Command::List(Scroll::PageDown)),
            "PageDown"
        )
        .changed
    );
    // The edit's own keys, the typed text; another key taken and dropped.
    assert!(
        key(
            &mut s,
            None,
            Some(Command::Edit(Caret::BackSpace)),
            "BackSpace"
        )
        .changed
    );
    assert!(s.typed('X').changed);
    assert_eq!(s.save_text(), Some("NEWGAMX"));
    assert_eq!(
        key(&mut s, None, Some(Command::Dialog(LIST)), "S"),
        Did::default()
    );
    assert_eq!(key(&mut s, None, None, "F5"), Did::default());
    assert_eq!(s.save_text(), Some("NEWGAMX"));
    // No typing under a box.
    click(&mut s, [216, 160]);
    key(&mut s, None, Some(Command::Dialog(BEGIN)), "Return");
    assert!(s.question().is_some());
    assert!(!s.typing());
    assert_eq!(s.typed('y'), Did::default());
}

#[test]
fn save_asks_before_overwriting_and_its_ok_ends_with_the_name() {
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut s = saving(bugs);
        click(&mut s, [216, 160]);
        // Enter is Save's: AUTOSAVE.GM1 is listed, its question with the name (recorded,
        // `scn-save` overwrite).
        let scan = (bugs == Bugs::Original).then_some(0x1C);
        let did = key(&mut s, scan, Some(Command::Dialog(BEGIN)), "Return");
        assert_eq!(did.ended, None);
        assert_eq!(s.asked, Asked::Overwrite);
        assert_eq!(box_text(&s), "AUTOSAVE exists. Overwrite?");
        assert!(s.question().is_some());
        assert_eq!(s.hovers().arrow, Arrow::Default);
        // Cancel: back to the screen, no name.
        let did = answer(&mut s, message::Key::Cancel, "Escape");
        assert_eq!((did.changed, did.ended), (true, None));
        assert_eq!(s.over, Over::Nothing);
        assert_eq!(s.save_name(), None);
        // Save pressed, then OK: the screen ends with the name.
        click(&mut s, [497, 555]);
        assert_eq!(s.asked, Asked::Overwrite);
        let did = answer(&mut s, message::Key::Ok, "Return");
        assert_eq!(did.ended, Some(Ended::Scenario(true)));
        assert_eq!(s.save_name(), Some("AUTOSAVE"));
    }
}

#[test]
fn a_new_name_saves_at_once_and_an_empty_one_does_nothing() {
    let mut s = saving(Bugs::Fixed);
    for _ in 0..7 {
        key(
            &mut s,
            None,
            Some(Command::Edit(Caret::BackSpace)),
            "BackSpace",
        );
    }
    assert_eq!(s.save_text(), Some(""));
    assert_eq!(click(&mut s, [497, 555]).ended, None);
    assert_eq!(s.over, Over::Nothing);
    // A name cut at its first full stop: "Small" (any case) is listed, "t2.x" is not.
    for c in "t2.x".chars() {
        s.typed(c);
    }
    let did = click(&mut s, [497, 555]);
    assert_eq!(did.ended, Some(Ended::Scenario(true)));
    assert_eq!(s.save_name(), Some("t2"));
    // Over a file of another case: the question.
    let mut s = saving(Bugs::Fixed);
    for _ in 0..7 {
        key(
            &mut s,
            None,
            Some(Command::Edit(Caret::BackSpace)),
            "BackSpace",
        );
    }
    "SMALL".chars().for_each(|c| {
        s.typed(c);
    });
    assert_eq!(click(&mut s, [497, 555]).ended, None);
    assert_eq!(s.asked, Asked::Overwrite);
    // Without the question's text, Save over an existing file saves at once.
    let mut s = saving(Bugs::Fixed);
    s.texts.overwrite = None;
    click(&mut s, [216, 160]);
    assert_eq!(click(&mut s, [497, 555]).ended, Some(Ended::Scenario(true)));
}

#[test]
fn a_name_over_a_listed_save_of_another_case_is_written_to_its_file() {
    // E27 M5 T7 (B3): "SMALL" asks over the listed `small.GM1`; its OK writes over that file, not
    // a second one beside it on a case-sensitive file system. A new name its own file; none
    // before Save, or outside the save mode.
    let mut s = saving(Bugs::Fixed);
    assert_eq!(s.save_file(), None);
    for _ in 0..7 {
        key(
            &mut s,
            None,
            Some(Command::Edit(Caret::BackSpace)),
            "BackSpace",
        );
    }
    "SMALL".chars().for_each(|c| {
        s.typed(c);
    });
    click(&mut s, [497, 555]);
    assert_eq!(s.asked, Asked::Overwrite);
    let did = answer(&mut s, message::Key::Ok, "Return");
    assert_eq!(did.ended, Some(Ended::Scenario(true)));
    assert_eq!(s.save_name(), Some("SMALL"));
    assert_eq!(s.save_file().as_deref(), Some("small.GM1"));
    let mut s = saving(Bugs::Fixed);
    s.typed('x');
    click(&mut s, [497, 555]);
    assert_eq!(s.save_file().as_deref(), Some("NEWGAMEx.GM1"));
    assert_eq!(scenario(Bugs::Fixed).save_file(), None);
}

#[test]
fn back_ends_with_no_name() {
    let mut s = saving(Bugs::Original);
    let did = click(&mut s, [667, 555]);
    assert_eq!(did.ended, Some(Ended::Scenario(false)));
    assert_eq!(s.save_name(), None);
}

#[test]
fn with_no_saves_the_panel_is_the_game_s_in_both_profiles() {
    // Recorded, `scn-save-none` screen: the game's name, description and marks.
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let s = saving_over(Vec::new(), bugs);
        let draws = s.draws("");
        assert!(names(&draws).is_empty());
        assert_eq!(s.rows(), (None, 0));
        assert_eq!(label(&draws, NAME).as_deref(), Some("Arrogance"));
        assert!(label(&draws, DESCRIPTION).is_some_and(|t| t.contains("The game's own.")));
        assert_eq!(label(&draws, RATING).as_deref(), Some("100%"));
        assert_eq!(difficulty_frames(&draws), [2, 3, 2, 2, 2]);
        // Save is enabled: a name saves at once.
        assert!(!s.shown.state(BEGIN).disabled);
    }
    // A game whose map the maps listed lack: the panel as an empty list's.
    let layout = parse_layout(LAYOUT).unwrap();
    let headless = Playing {
        header: None,
        ..playing()
    };
    let s = scenario(Bugs::Fixed).saving_over(
        Vec::new(),
        (&layout.scenario.save_begin, 0, 0),
        headless,
        KEPT_SAVE,
    );
    assert_eq!(label(&s.draws(""), NAME).as_deref(), Some(""));
}

#[test]
fn save_keeps_its_name_and_extension_for_the_next_opening() {
    // E27 M5 T4b (0x5774DE; `scn-save` screen-2): Save's OK keeps the name with the game's
    // extension; the next opening has it in the edit and its save selected, in both profiles.
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut s = saving(bugs);
        assert_eq!(s.kept(), KEPT_SAVE);
        assert_eq!((s.bugs(), s.save_extension()), (bugs, Some(".GM1")));
        // A row's select keeps its file (`scenario_select` 0x5856A6), Back keeps it so.
        click(&mut s, [216, 135]);
        assert_eq!(s.kept(), "Week_one.GM1");
        click(&mut s, [216, 160]);
        assert_eq!(s.kept(), "AUTOSAVE.GM1");
        let scan = (bugs == Bugs::Original).then_some(0x1C);
        key(&mut s, scan, Some(Command::Dialog(BEGIN)), "Return");
        answer(&mut s, message::Key::Ok, "Return");
        assert_eq!(s.save_name(), Some("AUTOSAVE"));
        assert_eq!(s.kept(), "AUTOSAVE.GM1");
        let layout = parse_layout(LAYOUT).unwrap();
        let next = scenario(bugs).saving_over(
            saves(),
            (&layout.scenario.save_begin, 0, 1),
            playing(),
            s.kept(),
        );
        assert_eq!(next.save_text(), Some("AUTOSAVE"));
        assert_eq!(next.rows(), (Some(1), 0));
        assert_eq!(next.save_name(), None);
    }
    // A new name: its file kept though no save is listed by it yet.
    let mut s = saving(Bugs::Fixed);
    s.typed('x');
    click(&mut s, [497, 555]);
    assert_eq!(s.kept(), "NEWGAMEx.GM1");
}

#[test]
fn a_save_with_no_room_stays_on_the_screen_under_its_box() {
    // E27 M5 T4b (*provisional*: the write's want of room stands for the free space's check,
    // GENRLTXT 709): the screen as before Save, the name not taken, the kept file as it was.
    let mut s = saving(Bugs::Fixed);
    let did = click(&mut s, [497, 555]);
    assert_eq!(did.ended, Some(Ended::Scenario(true)));
    assert_eq!(s.kept(), "NEWGAME.GM1");
    let did = s.refuse_save();
    assert!(did.changed);
    assert_eq!(did.ended, None);
    assert_eq!(s.save_name(), None);
    assert_eq!(s.kept(), KEPT_SAVE);
    assert_eq!(s.asked, Asked::Told);
    assert_eq!(box_text(&s), "No room to save");
    // Its OK: back to the screen, Save again ends it.
    let did = answer(&mut s, message::Key::Ok, "Return");
    assert_eq!(did.ended, None);
    assert_eq!(s.over, Over::Nothing);
    assert_eq!(click(&mut s, [497, 555]).ended, Some(Ended::Scenario(true)));
    // Without the box's text: the screen alone; outside the save mode nothing.
    s.texts.no_room = None;
    assert_eq!(s.refuse_save().ended, None);
    assert_eq!(s.over, Over::Nothing);
    let mut new_game = scenario(Bugs::Fixed);
    assert_eq!(new_game.refuse_save(), Did::default());
    assert_eq!(new_game.save_extension(), None);
}

#[test]
fn the_load_mode_keeps_the_save_mode_s_save_and_a_new_game_s_screen_its_map() {
    // E27 M5 T4b: one static, `scenario_last_save`.
    let layout = parse_layout(LAYOUT).unwrap();
    let mut load = scenario(Bugs::Fixed).loading(&layout.scenario.load_begin, 0);
    load.keep_save("small.GM1");
    assert_eq!(load.kept(), "small.GM1");
    // Made, the load mode keeps `NEWGAME` (a visit's select keeps a save, not the making's).
    let made = scenario(Bugs::Fixed).loading(&layout.scenario.load_begin, 0);
    assert_eq!(made.kept(), KEPT_SAVE);
    let mut new_game = scenario(Bugs::Fixed);
    let map = String::from(new_game.kept());
    new_game.keep_save("small.GM1");
    assert_eq!(new_game.kept(), map);
}

#[test]
fn a_name_is_cut_at_its_first_full_stop() {
    assert_eq!(cut_name("a.b.c"), "a");
    assert_eq!(cut_name(".GM1"), "");
    assert_eq!(cut_name("NEWGAME"), "NEWGAME");
}
