//! The shell's dialogs in play (E27 M5 T1b, T2b1, T3a): the system options over the map, the boxes
//! over them (the questions among them), Save's notice, the settings handed back and written. Over the staged installation's
//! archives (none: skipped).

use std::path::{Path, PathBuf};

use h3_battle_client::assets;
use h3_battle_client::lods::Lods;
use h3_sdl::KeyScan;
use h3_view::compose::FORMAT;
use h3_view::shell::look::{self, ShellLayout};

use super::*;

/// The installation copy (`$H3_INSTALL`, else the repository's `original-data/install`).
fn install() -> PathBuf {
    std::env::var_os("H3_INSTALL").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../original-data/install"),
        Into::into,
    )
}

/// The shell's layout and its assets from the staged installation, none without it.
fn staged() -> Option<(ShellLayout, Batch)> {
    let install = install();
    if !install.join("Data/H3bitmap.lod").is_file() {
        eprintln!("skipped: no staged installation");
        return None;
    }
    let text = fs::read_to_string(assets::clients_dir().join("layouts/shell.toml")).unwrap();
    let layout = look::parse_layout(&text).unwrap();
    let lods = Lods::open(&install).unwrap();
    let names = look::names(&layout);
    let mut batch = Batch::with_bugs(Bugs::Original);
    for (name, bytes) in names.iter().zip(lods.batch(&names).unwrap()) {
        batch.add(name, &bytes).unwrap();
    }
    Some((layout, batch))
}

fn words() -> Words {
    let pack =
        r#"{ "shell": { "system": { "question": "Sure?", "restart-question": "Again?" } } }"#;
    let catalogue = h3_ui::text::Catalogue {
        packs: vec![h3_ui::text::pack::Pack::from_json("en", pack).unwrap()],
    };
    Words {
        system: system::Texts::new(&catalogue),
        save: String::from("{Save Game}\n\nSave."),
    }
}

/// A way to ask a question of the system options (a click, a key).
type Ask<'a> = &'a dyn Fn(&mut dyn Dialog);

/// A key's press and release.
fn tap(dialog: &mut dyn Dialog, k: Key) {
    dialog.input(&key(k), 0);
    dialog.input(&event(Event::KeyUp(k)), 0);
}

fn event(event: Event) -> Input {
    Input::Event(event, None)
}

fn key(key: Key) -> Input {
    Input::Event(Event::Key(key), Some(KeyScan { shift: false }))
}

/// A left click at `(x, y)`: the move, the press, the release.
fn click(dialog: &mut dyn Dialog, (x, y): (i32, i32)) {
    dialog.input(&event(Event::Pointer(Some((x, y)))), 0);
    dialog.input(
        &event(Event::Click {
            down: true,
            at: (x, y),
        }),
        0,
    );
    dialog.input(
        &event(Event::Click {
            down: false,
            at: (x, y),
        }),
        0,
    );
}

#[test]
fn the_system_options_change_the_settings_and_return_hands_them_back() {
    // E27 M5 T2b1 (`opt-rows`): the dialog over the map in the viewer's colours; a box clicked;
    // Escape (Return's key) closes it: the settings the host's and written to the file beside
    // the combat options' table.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let file = std::env::temp_dir().join("h3-client-in-play-settings.toml");
    fs::write(&file, "[battle]\nmusic_volume = 4\ncombat_speed = 2\n").unwrap();
    let first = system::Settings::FIRST_RUN;
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Original, false),
        first,
        Some(&file),
    );
    assert_eq!(in_play.settings(), for_play(&first));
    let mut dialog = in_play.system_options(3, 0).unwrap();
    assert!(dialog.changed() && dialog.closed().is_none() && !dialog.types());
    let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
    dialog.draw(&mut screen).unwrap();
    assert!(!dialog.changed());
    assert!(screen.pixels().iter().any(|&p| p != 0));
    // Show Route's box, then Hero Speed 4; a typed character and a key without a command
    // nothing.
    click(dialog.as_mut(), (421, 123));
    assert!(dialog.changed());
    click(dialog.as_mut(), (354, 149));
    dialog.input(&Input::Typed('x'), 0);
    dialog.input(&key(Key::Return), 0);
    dialog.input(&event(Event::Pointer(None)), 0);
    assert!(dialog.closed().is_none());
    dialog.input(&key(Key::Escape), 0);
    assert!(dialog.closed().is_none());
    dialog.input(&event(Event::KeyUp(Key::Escape)), 0);
    assert_eq!(dialog.closed(), Some(Closed::Return));
    // Closed: nothing more.
    dialog.input(&key(Key::Escape), 0);
    drop(dialog);
    // The file's combat options read again as the dialog opened: its music 4, the values it
    // lacks 0 (the registry's missing values).
    let set = system::Settings {
        show_route: false,
        walk_speed: 4,
        music: 4,
        effects: 0,
        spell_book: false,
        ..first
    };
    assert_eq!(in_play.settings, set);
    let text = fs::read_to_string(&file).unwrap();
    assert_eq!(system::Settings::read(Some(&text)).unwrap().0, set);
    assert!(text.contains("combat_speed = 2\n"));
    // Unchanged, Save's click closes it as Save, nothing written.
    fs::remove_file(&file).unwrap();
    let mut dialog = in_play.system_options(3, 0).unwrap();
    click(dialog.as_mut(), (566, 378));
    assert_eq!(dialog.closed(), Some(Closed::Save));
    drop(dialog);
    assert!(!file.exists());
    // A file that cannot be written: told, the settings still the host's.
    let unwritable = PathBuf::from("/proc/no/such/settings.toml");
    in_play.file = Some(&unwritable);
    let mut dialog = in_play.system_options(3, 0).unwrap();
    click(dialog.as_mut(), (421, 123));
    click(dialog.as_mut(), (566, 495));
    assert_eq!(dialog.closed(), Some(Closed::Return));
    drop(dialog);
    assert!(in_play.settings.show_route);
    // No file: the host's alone.
    in_play.file = None;
    let mut dialog = in_play.system_options(3, 0).unwrap();
    click(dialog.as_mut(), (421, 123));
    click(dialog.as_mut(), (566, 495));
    drop(dialog);
    assert!(!in_play.settings.show_route);
}

#[test]
fn the_boxes_over_the_system_options_take_every_input_until_closed() {
    // E27 M5 T3a (`opt-questions`): Load's click asks GENRLTXT 579 over the dialog, no stub; its
    // Cancel (Escape) leaves the dialog as it was. At volume 0 without the audio device a bar's
    // click the no-sound box (the original's profile), its OK the box closed alone. The right
    // button's release clicks a button the mouse holds.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let silent = system::Settings {
        music: 0,
        ..system::Settings::FIRST_RUN
    };
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Original, false),
        silent,
        None,
    );
    let stub = Rc::clone(&in_play.stub);
    let mut dialog = in_play.system_options(1, 0).unwrap();
    let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
    assert!(!dialog.boxed());
    click(dialog.as_mut(), (455, 378));
    assert!(!stub.get() && dialog.changed() && dialog.boxed());
    assert_eq!(dialog.sounds().len(), 1);
    dialog.draw(&mut screen).unwrap();
    // Escape is the question's Cancel: the box gone, the dialog open; its key down sounds.
    dialog.input(&key(Key::Escape), 0);
    assert_eq!(dialog.sounds().len(), 1);
    dialog.input(&event(Event::KeyUp(Key::Escape)), 0);
    assert!(!dialog.boxed() && dialog.changed() && dialog.closed().is_none());
    // The music bar 3 at volume 0: the no-sound box, the volume kept.
    click(dialog.as_mut(), (254, 433));
    assert!(dialog.boxed() && !stub.get());
    dialog.draw(&mut screen).unwrap();
    // Its OK by Enter: the box closed, nothing else; Escape (an OK box's none) before it nothing.
    tap(dialog.as_mut(), Key::Escape);
    assert!(dialog.boxed());
    tap(dialog.as_mut(), Key::Return);
    assert!(!dialog.boxed() && dialog.closed().is_none());
    // The box closed: the right button's release over Hero Speed 1 held clicks it.
    dialog.input(
        &event(Event::Click {
            down: true,
            at: (210, 149),
        }),
        0,
    );
    dialog.input(&event(Event::KeyUp(Key::RightButton)), 0);
    tap(dialog.as_mut(), Key::Escape);
    assert_eq!(dialog.closed(), Some(Closed::Return));
    drop(dialog);
    assert_eq!(in_play.settings.music, 0);
    assert_eq!(in_play.settings.walk_speed, 1);
}

#[test]
fn a_question_s_ok_ends_play_by_its_button_and_restart_asks_as_the_profile_says() {
    // E27 M5 T3a (§4.2, §4.3; `opt-questions`, `opt-load`, `opt-quit`): Load, Main Menu and Quit
    // by click or key ask GENRLTXT 579 over the dialog, Restart 68; the OK (Enter) closes the
    // dialog with the button's end. In the original's profile Restart's question shows with the
    // dialog gone and its Cancel is back to the map; in the client's it asks inside the dialog
    // and Cancel keeps it (CLT-Q98).
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let mut in_play = InPlay::new(
            (&layout.message, &batch, &layout.player_palette),
            (&layout.system_options, &words),
            (&keys, bugs, true),
            system::Settings::FIRST_RUN,
            None,
        );
        // By click (Load, Main Menu, Quit), by key (L, M, Q, R), and Restart's click.
        let asked: [(Ask<'_>, Closed); 8] = [
            (&|d: &mut dyn Dialog| click(d, (455, 378)), Closed::Load),
            (&|d: &mut dyn Dialog| click(d, (566, 437)), Closed::MainMenu),
            (&|d: &mut dyn Dialog| click(d, (455, 495)), Closed::Quit),
            (&|d: &mut dyn Dialog| tap(d, Key::L), Closed::Load),
            (&|d: &mut dyn Dialog| tap(d, Key::M), Closed::MainMenu),
            (&|d: &mut dyn Dialog| tap(d, Key::Q), Closed::Quit),
            (&|d: &mut dyn Dialog| tap(d, Key::R), Closed::Restart),
            (&|d: &mut dyn Dialog| click(d, (455, 437)), Closed::Restart),
        ];
        for (ask, end) in asked {
            let mut dialog = in_play.system_options(2, 0).unwrap();
            ask(dialog.as_mut());
            assert!(dialog.boxed() && dialog.closed().is_none(), "{end:?}");
            // Cancel: the dialog open (the original's Restart: closed, back to the map).
            tap(dialog.as_mut(), Key::Escape);
            let gone = end == Closed::Restart && bugs == Bugs::Original;
            if gone {
                assert_eq!(dialog.closed(), Some(Closed::Return));
                drop(dialog);
                dialog = in_play.system_options(2, 0).unwrap();
            } else {
                assert!(!dialog.boxed() && dialog.closed().is_none(), "{end:?}");
            }
            ask(dialog.as_mut());
            // The original's Restart: the dialog not drawn, its top left as it was (the box over
            // the middle of the screen).
            screen.pixels_mut().fill(0);
            dialog.draw(&mut screen).unwrap();
            let top = (60..70).flat_map(|y| (170..300).map(move |x| y * 800 + x));
            let drawn = top.into_iter().any(|i| screen.pixels()[i] != 0);
            assert_eq!(drawn, !gone, "{end:?} {bugs:?}");
            tap(dialog.as_mut(), Key::Return);
            assert_eq!(dialog.closed(), Some(end), "{bugs:?}");
        }
    }
}

#[test]
fn the_right_press_shows_an_item_s_help_and_the_presses_sound() {
    // E27 M5 T2b2 (`opt-first`): the right press over an item shows its help while held, the
    // cursor hidden; a left press closes it too, letting what it holds go; the presses' samples
    // play's to play: a box's and a DEF button's once each (CLT-Q74: Low once), a bar's none.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let pack =
        r#"{ "shell": { "system": { "help": { "load": "{Load}\n\nLoad.", "route": "Route" } } } }"#;
    let catalogue = h3_ui::text::Catalogue {
        packs: vec![h3_ui::text::pack::Pack::from_json("en", pack).unwrap()],
    };
    let words = Words {
        system: system::Texts::new(&catalogue),
        ..words()
    };
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Original, false),
        system::Settings::FIRST_RUN,
        None,
    );
    let mut dialog = in_play.system_options(0, 0).unwrap();
    let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
    dialog.draw(&mut screen).unwrap();
    let right = |dialog: &mut dyn Dialog, at: Option<(i32, i32)>| {
        if let Some(at) = at {
            dialog.input(&event(Event::Pointer(Some(at))), 0);
        }
        dialog.input(&key(Key::RightButton), 0);
    };
    let right_up =
        |dialog: &mut dyn Dialog| dialog.input(&event(Event::KeyUp(Key::RightButton)), 0);
    // No point given yet: nothing.
    right(dialog.as_mut(), None);
    assert!(!dialog.hides_cursor() && !dialog.changed());
    // Over Load: its help, the cursor hidden; a move and a key dropped; the right release closes.
    right(dialog.as_mut(), Some((455, 378)));
    assert!(dialog.hides_cursor() && dialog.changed());
    dialog.draw(&mut screen).unwrap();
    dialog.input(&event(Event::Pointer(Some((421, 123)))), 0);
    dialog.input(&key(Key::Escape), 0);
    dialog.input(&event(Event::KeyUp(Key::Escape)), 0);
    assert!(dialog.hides_cursor() && dialog.closed().is_none() && !dialog.changed());
    right_up(dialog.as_mut());
    assert!(!dialog.hides_cursor() && dialog.changed());
    // The title and a box's name: none.
    right(dialog.as_mut(), Some((280, 88)));
    assert!(!dialog.hides_cursor());
    right_up(dialog.as_mut());
    right(dialog.as_mut(), Some((530, 123)));
    assert!(!dialog.hides_cursor());
    right_up(dialog.as_mut());
    // Show Route's box held, then its help: the popup's left release closes it, the box let go
    // without its click.
    dialog.input(
        &event(Event::Click {
            down: true,
            at: (421, 123),
        }),
        0,
    );
    assert_eq!(dialog.sounds(), ["button.wav"]);
    right(dialog.as_mut(), Some((421, 123)));
    assert!(dialog.hides_cursor());
    dialog.input(
        &event(Event::Click {
            down: false,
            at: (421, 123),
        }),
        0,
    );
    assert!(!dialog.hides_cursor());
    // A left press closes it too (and goes no further).
    right(dialog.as_mut(), Some((421, 123)));
    dialog.input(
        &event(Event::Click {
            down: true,
            at: (421, 123),
        }),
        0,
    );
    assert!(!dialog.hides_cursor());
    dialog.input(
        &event(Event::Click {
            down: false,
            at: (421, 123),
        }),
        0,
    );
    assert!(dialog.sounds().is_empty());
    // A box, Low (a DEF button among 235 to 242: once), a bar (none), Load (its question, whose
    // Cancel sounds as it goes down: E27 M5 T3a).
    click(dialog.as_mut(), (421, 155));
    click(dialog.as_mut(), (330, 348));
    click(dialog.as_mut(), (254, 433));
    assert_eq!(dialog.sounds(), ["button.wav", "button.wav"]);
    assert!(dialog.sounds().is_empty());
    click(dialog.as_mut(), (455, 378));
    assert_eq!(dialog.sounds(), ["button.wav"]);
    dialog.input(&key(Key::Escape), 0);
    assert_eq!(dialog.sounds(), ["button.wav"]);
    dialog.input(&event(Event::KeyUp(Key::Escape)), 0);
    dialog.input(&key(Key::Escape), 0);
    dialog.input(&event(Event::KeyUp(Key::Escape)), 0);
    assert_eq!(dialog.closed(), Some(Closed::Return));
    drop(dialog);
    // Show Route kept (its press let go twice), Move Reminder off, Low.
    assert!(in_play.settings.show_route);
    assert!(!in_play.settings.move_reminder && !in_play.settings.bink_video);
}

#[test]
fn save_s_notice_is_a_stub_closed_by_its_ok() {
    // E27 M5 T1b (CLT-STUB-17): Save's screen is the client's notice in the viewer's colours;
    // Enter or a click on its OK closes it back to the map, the stub over with it.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Fixed, true),
        system::Settings::FIRST_RUN,
        None,
    );
    let stub = Rc::clone(&in_play.stub);
    let rules = h3_battle_client::maps::rules().unwrap();
    let duel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps/e08-duel-36.h3m");
    let game = h3_map_client::play::begin(&duel, None, (1, 10), &rules).unwrap();
    let mut notice = in_play.save(&game, 1, 0).unwrap();
    assert!(stub.get() && notice.changed() && notice.boxed() && notice.closed().is_none());
    let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
    notice.draw(&mut screen).unwrap();
    assert!(!notice.changed());
    notice.input(&Input::Typed('x'), 0);
    notice.input(&key(Key::Return), 1);
    assert!(notice.changed() && notice.closed().is_none());
    notice.input(&event(Event::KeyUp(Key::Return)), 2);
    assert_eq!(notice.closed(), Some(Closed::Return));
    assert!(!stub.get());
}
