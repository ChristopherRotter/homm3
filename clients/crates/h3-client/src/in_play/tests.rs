//! The shell's dialogs in play (E27 M5 T1b, T2b1, T3a, T4a, T4b): the system options over the
//! map, the boxes over them (the questions among them), the settings handed back and written;
//! Save's screen, the game written and its box, the replay's times. Over the staged
//! installation's archives (none: skipped), the saves over a committed map of the repository's.

use std::path::{Path, PathBuf};

use h3_battle_client::assets;
use h3_battle_client::lods::Lods;
use h3_sdl::KeyScan;
use h3_view::compose::FORMAT;
use h3_view::shell::look::{self, ShellLayout};
use h3_view::shell::scenario::Bonus;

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
        saved: format!("{NAME} saved."),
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
    let mut dialog = in_play.system_options(3, 0, false).unwrap();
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
    let mut dialog = in_play.system_options(3, 0, false).unwrap();
    click(dialog.as_mut(), (566, 378));
    assert_eq!(dialog.closed(), Some(Closed::Save));
    drop(dialog);
    assert!(!file.exists());
    // A file that cannot be written: told, the settings still the host's.
    let unwritable = PathBuf::from("/proc/no/such/settings.toml");
    in_play.file = Some(&unwritable);
    let mut dialog = in_play.system_options(3, 0, false).unwrap();
    click(dialog.as_mut(), (421, 123));
    click(dialog.as_mut(), (566, 495));
    assert_eq!(dialog.closed(), Some(Closed::Return));
    drop(dialog);
    assert!(in_play.settings.show_route);
    // No file: the host's alone.
    in_play.file = None;
    let mut dialog = in_play.system_options(3, 0, false).unwrap();
    click(dialog.as_mut(), (421, 123));
    click(dialog.as_mut(), (566, 495));
    drop(dialog);
    assert!(!in_play.settings.show_route);
}

/// E24 M8 (design-m8 §8.53; the second hand test: "Music and effect volume did nothing"): the bars'
/// volumes at their press, each its own, before the dialog closes; and the file's, which a
/// battle's combat options write, read again.
#[test]
fn the_volumes_are_the_bars_at_their_press_and_the_file_s_after_a_battle() {
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let file = std::env::temp_dir().join("h3-client-in-play-volumes.toml");
    fs::write(&file, "[battle]\nmusic_volume = 5\nsound_volume = 5\n").unwrap();
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Fixed, true),
        system::Settings::FIRST_RUN,
        Some(&file),
    );
    let mut dialog = in_play.system_options(0, 0, true).unwrap();
    assert_eq!(dialog.volumes(), Some((5, 5)));
    // The music's fourth bar (volume 3).
    click(dialog.as_mut(), (254, 433));
    assert_eq!(dialog.volumes(), Some((3, 5)));
    assert!(dialog.closed().is_none());
    tap(dialog.as_mut(), Key::Escape);
    drop(dialog);
    assert_eq!((in_play.settings.music, in_play.settings.effects), (3, 5));
    // A battle's combat options' volumes in the file: the host's from the next reading.
    let text = fs::read_to_string(&file).unwrap();
    let text = text
        .replace("music_volume = 3", "music_volume = 1")
        .replace("sound_volume = 5", "sound_volume = 0");
    fs::write(&file, text).unwrap();
    assert_eq!(in_play.settings().music, 3);
    in_play.read_again();
    assert_eq!(
        (in_play.settings().music, in_play.settings().effects),
        (1, 0)
    );
    // No file, or one that does not read: the host's stay.
    fs::write(&file, "[battle").unwrap();
    in_play.read_again();
    in_play.file = None;
    in_play.read_again();
    assert_eq!(
        (in_play.settings().music, in_play.settings().effects),
        (1, 0)
    );
    fs::remove_file(&file).unwrap();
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
    let mut dialog = in_play.system_options(1, 0, false).unwrap();
    let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
    assert!(!dialog.boxed());
    click(dialog.as_mut(), (455, 378));
    assert!(dialog.changed() && dialog.boxed());
    assert_eq!(dialog.sounds().len(), 1);
    dialog.draw(&mut screen).unwrap();
    // Escape is the question's Cancel: the box gone, the dialog open; its key down sounds.
    dialog.input(&key(Key::Escape), 0);
    assert_eq!(dialog.sounds().len(), 1);
    dialog.input(&event(Event::KeyUp(Key::Escape)), 0);
    assert!(!dialog.boxed() && dialog.changed() && dialog.closed().is_none());
    // The music bar 3 at volume 0: the no-sound box, the volume kept.
    click(dialog.as_mut(), (254, 433));
    assert!(dialog.boxed());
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
        for (ask, end) in asked.clone() {
            let mut dialog = in_play.system_options(2, 0, false).unwrap();
            ask(dialog.as_mut());
            assert!(dialog.boxed() && dialog.closed().is_none(), "{end:?}");
            // Cancel: the dialog open (the original's Restart: closed, back to the map).
            tap(dialog.as_mut(), Key::Escape);
            let gone = end == Closed::Restart && bugs == Bugs::Original;
            if gone {
                assert_eq!(dialog.closed(), Some(Closed::Return));
                drop(dialog);
                dialog = in_play.system_options(2, 0, false).unwrap();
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
        // Over a server Load and Restart ask nothing, by click or key (E24 M8 T8b, step b5).
        for (ask, end) in asked {
            let mut dialog = in_play.system_options(2, 0, true).unwrap();
            ask(dialog.as_mut());
            let asks = !matches!(end, Closed::Load | Closed::Restart);
            assert_eq!((dialog.boxed(), dialog.closed()), (asks, None), "{end:?}");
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
    let mut dialog = in_play.system_options(0, 0, false).unwrap();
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
fn the_host_s_mouse_at_the_open_gives_a_right_press_with_no_move_its_help() {
    // E27 M5 T7 (decision 116, A3): play gives the dialog the host's mouse as its first input
    // (`h3_map_client::dialogs::give_mouse`: a move there); the mouse resting over Load as the
    // dialog opens, a right press with no move shows Load's help.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let pack = r#"{ "shell": { "system": { "help": { "load": "{Load}\n\nLoad." } } } }"#;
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
    let mut dialog = in_play.system_options(0, 0, false).unwrap();
    dialog.input(&event(Event::Pointer(Some((455, 378)))), 0);
    assert!(!dialog.hides_cursor());
    dialog.input(&key(Key::RightButton), 1);
    assert!(dialog.hides_cursor() && dialog.changed());
}

#[test]
fn a_move_under_a_box_over_the_dialog_is_the_next_right_press_s_point() {
    // E27 M5 T7 (A2): the mouse's moves under a box over the dialog (Quit's question) are
    // recorded; the question cancelled, a right press with no move shows the help of the item the
    // mouse moved to (Load), not of the one under the question's opening click (Quit: no help in
    // this pack, so nothing would show).
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let pack = r#"{ "shell": { "system": { "question": "Sure?",
        "help": { "load": "{Load}\n\nLoad." } } } }"#;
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
    let mut dialog = in_play.system_options(0, 0, false).unwrap();
    click(dialog.as_mut(), (455, 495));
    assert!(dialog.boxed());
    dialog.input(&event(Event::Pointer(Some((455, 378)))), 0);
    tap(dialog.as_mut(), Key::Escape);
    assert!(!dialog.boxed() && dialog.closed().is_none());
    dialog.input(&key(Key::RightButton), 1);
    assert!(dialog.hides_cursor());
}

/// An installation of the test's own (`tag` names it): its `Maps` holding the committed duel map,
/// and its saves' folder (`games`, not made yet).
fn saves_install(tag: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("h3-client-in-play-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let maps = dir.join(h3_battle_client::maps::MAPS);
    fs::create_dir_all(&maps).unwrap();
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps");
    fs::copy(fixture.join(DUEL), maps.join(DUEL)).unwrap();
    let games = dir.join("games");
    (dir, games)
}

/// The committed map the saves are made on.
const DUEL: &str = "e08-duel-36.h3m";

/// The saves the client cannot read, as listed.
fn broken() -> crate::saves::Broken {
    crate::saves::Broken {
        name: String::from("Broken"),
        description: String::from("Unreadable."),
    }
}

#[test]
fn save_without_its_screen_is_refused() {
    // E27 M5 T4b (CLT-STUB-17 lifted): no notice in place of the save any more.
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
    let rules = h3_battle_client::maps::rules().unwrap();
    let duel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps/e08-duel-36.h3m");
    let game = h3_map_client::play::begin(&duel, None, (1, 10), &rules).unwrap();
    assert!(in_play.save(&game, 1, 0).is_err());
    assert_eq!(in_play.kept(), None);
    assert!(in_play.times().is_none());
    assert!(!in_play.informs() && in_play.information(informed()).is_err());
}

/// What the scenario information tells of a game of one, Red.
fn informed() -> Informed {
    let red = h3_view::shell::scenario::Row {
        name: Some("Ann".to_owned()),
        town: Some(0),
        hero: None,
        bonus: Bonus::Gold,
        handicap: 0,
    };
    let rules = h3_battle_client::maps::rules().unwrap();
    let duel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps/e08-duel-36.h3m");
    let raw = h3_map::read(&fs::read(duel).unwrap(), &h3_map::Limits::default()).unwrap();
    Informed {
        title: "Information".to_owned(),
        entry: h3_battle_client::maps::entry(DUEL.to_owned(), &raw, &rules),
        rows: std::array::from_fn(|c| (c == 0).then(|| red.clone())),
        local: 0,
        difficulty: 1,
        duration: 10,
        handicaps: false,
        victory: "Win".to_owned(),
        loss: "Lose".to_owned(),
    }
}

#[test]
fn the_scenario_information_shows_over_the_map_until_back() {
    // E24 L8b: the shell's new game's screen in its in-play mode, lent to play: drawn over the map
    // that shows round it, Escape its end, nothing else of the screen's.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let rules = h3_battle_client::maps::rules().unwrap();
    let broken = broken();
    let (install, games) = saves_install("information");
    for bugs in [Bugs::Original, Bugs::Fixed] {
        let look = &layout.scenario;
        let prototype = h3_view::shell::scenario::Scenario::new(
            look.dialog.clone(),
            (look.list.clone(), look.description.clone()),
            h3_view::shell::scenario::Texts::default(),
            Vec::new(),
            bugs,
        );
        let mut in_play = InPlay::new(
            (&layout.message, &batch, &layout.player_palette),
            (&layout.system_options, &words),
            (&keys, bugs, true),
            system::Settings::FIRST_RUN,
            None,
        )
        .with_saves(Saves {
            layout: &layout,
            screen: &prototype,
            folder: Folder {
                games: &games,
                servers: &games,
                install: &install,
                rules: &rules,
                broken: &broken,
            },
            times: None,
            backgrounds: None,
            offset: 0,
            table: ([Bonus::Random; 8], [0; 8]),
            kept: String::from(h3_view::shell::scenario::KEPT_SAVE),
            automatic: None,
            confirmed: None,
        });
        assert!(in_play.informs());
        let mut dialog = in_play.information(informed()).unwrap();
        let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
        screen.fill(0);
        let map = screen.clone();
        assert!(dialog.changed());
        dialog.draw(&mut screen).unwrap();
        assert!(!dialog.changed() && screen != map);
        // The map shows round it.
        assert_eq!(screen.pixel(10, 300), map.pixel(10, 300));
        assert_ne!(screen.pixel(600, 300), map.pixel(600, 300));
        for other in [Key::Return, Key::S, Key::A, Key::R] {
            tap(&mut *dialog, other);
            assert!(dialog.closed().is_none(), "{other:?}");
        }
        click(&mut *dialog, (560, 485));
        assert!(dialog.closed().is_none());
        dialog.input(&key(Key::Escape), 0);
        assert!(dialog.closed().is_none() && !dialog.sounds().is_empty());
        dialog.input(&event(Event::KeyUp(Key::Escape)), 0);
        assert_eq!(dialog.closed(), Some(Closed::Return));
        // Nothing once closed.
        dialog.input(&key(Key::Escape), 0);
        assert!(dialog.sounds().is_empty());
    }
}

#[test]
fn save_s_screen_writes_the_game_and_tells_it_over_the_map() {
    // E27 M5 T4a, T4b: the scenario screen's save mode over the map; Back closes it back to the
    // map; Save's name confirmed writes `<name>.GM<n>` into the saves' folder (made where it is
    // missing) and closes the screen with GENRLTXT 351's text, the name in it (since E27 M5 T7,
    // decision 116, B2: play's own box shows it); the save kept for the next opening, which
    // lists it (its overwrite question then); the save loads as the game stood.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let rules = h3_battle_client::maps::rules().unwrap();
    let scenario = &layout.scenario;
    let broken = broken();
    for (bugs, k) in [
        (Bugs::Original, Key::Escape),
        (Bugs::Original, Key::Return),
        (Bugs::Fixed, Key::Return),
    ] {
        let (install, games) = saves_install(&format!("{bugs:?}-{k:?}"));
        let duel = install.join(h3_battle_client::maps::MAPS).join(DUEL);
        let game = h3_map_client::play::begin(&duel, None, (1, 10), &rules).unwrap();
        let humans = game.setup.players.iter().filter(|p| p.human).count();
        // The shell's new game's screen, in the profile the shell runs (the drawer's).
        let prototype = h3_view::shell::scenario::Scenario::new(
            scenario.dialog.clone(),
            (scenario.list.clone(), scenario.description.clone()),
            h3_view::shell::scenario::Texts::default(),
            Vec::new(),
            bugs,
        );
        let mut table = ([Bonus::Random; 8], [0; 8]);
        table.0[0] = Bonus::Gold;
        table.1[0] = 2;
        let mut in_play = InPlay::new(
            (&layout.message, &batch, &layout.player_palette),
            (&layout.system_options, &words),
            (&keys, bugs, true),
            system::Settings::FIRST_RUN,
            None,
        )
        .with_saves(Saves {
            layout: &layout,
            screen: &prototype,
            folder: Folder {
                games: &games,
                servers: &games,
                install: &install,
                rules: &rules,
                broken: &broken,
            },
            times: None,
            backgrounds: Some(std::collections::VecDeque::from([1])),
            offset: 0,
            table,
            kept: String::from(h3_view::shell::scenario::KEPT_SAVE),
            automatic: None,
            confirmed: None,
        });
        let mut dialog = in_play.save(&game, 1, 0).unwrap();
        assert!(dialog.changed() && !dialog.boxed() && !dialog.hides_cursor());
        assert_eq!(dialog.types(), bugs == Bugs::Fixed);
        let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
        dialog.draw(&mut screen).unwrap();
        assert!(!dialog.changed());
        // The mouse over the list, a right press on Save (its help: none in these texts).
        dialog.input(&event(Event::Pointer(Some((216, 135)))), 1);
        dialog.input(&key(Key::RightButton), 2);
        dialog.input(&event(Event::KeyUp(Key::RightButton)), 3);
        tap(dialog.as_mut(), k);
        if k == Key::Escape {
            assert_eq!(dialog.closed(), Some(Closed::Return));
            drop(dialog);
            assert!(!games.exists());
            assert_eq!(in_play.kept(), Some(h3_view::shell::scenario::KEPT_SAVE));
            continue;
        }
        // Save's name (`NEWGAME`, no such save): the game written, the screen closed with the
        // box's text for play.
        let saved = Some(Closed::Saved(String::from("NEWGAME saved.")));
        assert_eq!(dialog.closed(), saved);
        assert!(!dialog.boxed());
        assert_eq!(dialog.sounds(), ["button.wav"]);
        // Closed, it takes no more input.
        dialog.input(&Input::Typed('x'), 4);
        tap(dialog.as_mut(), Key::Return);
        assert_eq!(dialog.closed(), saved);
        drop(dialog);
        let file = format!("NEWGAME.GM{humans}");
        assert_eq!(in_play.kept(), Some(file.as_str()));
        let save = crate::save::read_file(&games.join(&file)).unwrap();
        assert_eq!(save.name, "NEWGAME");
        assert_eq!((save.bonuses[0], save.handicaps[0]), (Bonus::Gold, 2));
        assert_eq!(save.replay.map.path, DUEL);
        let loaded = crate::save::load(&save, &install, &rules).unwrap();
        assert_eq!(loaded.seed, game.seed);
        assert_eq!(loaded.game.setup, game.setup);
        // The next opening lists it, the kept save in the edit and selected: Save writes it again
        // (no overwrite question in these texts).
        let mut dialog = in_play.save(&game, 1, 0).unwrap();
        tap(dialog.as_mut(), Key::Return);
        assert_eq!(dialog.closed(), saved);
        drop(dialog);
        let _ = fs::remove_dir_all(&install);
    }
}

#[test]
fn a_server_s_game_is_saved_by_its_server_and_kept_in_a_file() {
    // E24 M8, design-m8 §8.63: the same screen, its end the name for the server; the answer writes
    // the file; the automatic save unasked.
    use crate::save::kept::{read, tests::kept};
    use h3_map_client::play::Written;
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let rules = h3_battle_client::maps::rules().unwrap();
    let scenario = &layout.scenario;
    let broken = broken();
    let (install, games) = saves_install("online");
    let prototype = h3_view::shell::scenario::Scenario::new(
        scenario.dialog.clone(),
        (scenario.list.clone(), scenario.description.clone()),
        h3_view::shell::scenario::Texts::default(),
        Vec::new(),
        Bugs::Fixed,
    );
    let saves = || Saves {
        layout: &layout,
        screen: &prototype,
        folder: Folder {
            games: &games,
            servers: &games,
            install: &install,
            rules: &rules,
            broken: &broken,
        },
        times: None,
        backgrounds: None,
        offset: 0,
        table: ([Bonus::Random; 8], [0; 8]),
        kept: String::from("Friday.GM3"),
        automatic: None,
        confirmed: None,
    };
    let bare = || {
        InPlay::new(
            (&layout.message, &batch, &layout.player_palette),
            (&layout.system_options, &words),
            (&keys, Bugs::Fixed, true),
            system::Settings::FIRST_RUN,
            None,
        )
    };
    let mut in_play = bare().with_saves(saves());
    let server = "ws://a:1";
    // The automatic save, told at the start: AUTOSAVE.GM<n>, no box; the screen's header is its.
    let auto = kept("AUTOSAVE", server, "4-0");
    assert_eq!(in_play.keep(&auto, false), Ok(Written::default()));
    assert_eq!(read(&games.join("AUTOSAVE.GM3")), Ok(Some(auto.clone())));
    let saves_screen = in_play.saves.as_mut().unwrap().open_online(3);
    let shows = |id| {
        let draws = saves_screen.draws("P");
        draws.into_iter().find_map(|d| match d {
            h3_ui::ui::Draw::Label { item, text, .. } if item.id == id => Some(text),
            _ => None,
        })
    };
    assert_eq!(
        shows(h3_view::shell::scenario::NAME).as_deref(),
        Some("Two Neighbours")
    );
    assert_eq!(saves_screen.difficulty(), 3);
    // Save's name confirmed: for the server; nothing written yet. (Two still play: the file's number
    // is the begin's all the same.)
    let mut dialog = in_play.save_online(2, 1, 0).unwrap();
    tap(dialog.as_mut(), Key::Return);
    assert_eq!(dialog.closed(), Some(Closed::Saving("Friday".into())));
    drop(dialog);
    assert!(!games.join("Friday.GM3").exists());
    // The server's answer: the file, GENRLTXT 351's text.
    let friday = kept("Friday", server, "4-0-1");
    let written = |dropped: Option<(&str, &str)>| Written {
        text: Some("Friday saved.".to_owned()),
        dropped: dropped.map(|(save, key)| (save.to_owned(), key.to_owned())),
    };
    assert_eq!(in_play.keep(&friday, true), Ok(written(None)));
    assert_eq!(read(&games.join("Friday.GM3")), Ok(Some(friday.clone())));
    // Saved again the server has put it in the old one's place: the same id, or another whose old
    // one is dropped (nobody has its key any more).
    assert_eq!(in_play.keep(&friday, true), Ok(written(None)));
    let again = kept("Friday", server, "5-0-1");
    let old = Some(("4-0-1", "key of 4-0-1"));
    assert_eq!(in_play.keep(&again, true), Ok(written(old)));
    // Another server's, or an automatic one's, is not this server's to drop.
    let other = kept("Friday", "ws://b:1", "1-0-1");
    assert_eq!(in_play.keep(&other, true), Ok(written(None)));
    crate::save::kept::write(&games.join("Friday.GM3"), &auto).unwrap();
    assert_eq!(in_play.keep(&friday, true), Ok(written(None)));
    let next = kept("AUTOSAVE", server, "9-0");
    assert_eq!(in_play.keep(&next, false), Ok(Written::default()));
    // Autosave set off: none kept; a name that is no file's: none written.
    in_play.settings.autosave = false;
    assert_eq!(in_play.keep(&auto, false), Ok(Written::default()));
    assert_eq!(read(&games.join("AUTOSAVE.GM3")), Ok(Some(next)));
    let outside = kept("../Friday", server, "4-0-2");
    assert!(in_play.keep(&outside, true).is_err());
    // Over a file no folder can be made of: why.
    fs::remove_dir_all(&games).unwrap();
    fs::write(&games, "a file").unwrap();
    assert!(in_play.keep(&friday, true).is_err());
    // Without Save's screen: none.
    let mut none = bare();
    assert!(none.save_online(2, 1, 0).is_err() && none.keep(&friday, true).is_err());
    let _ = fs::remove_dir_all(&install);
}

#[test]
fn a_save_that_cannot_be_written_closes_the_screen_with_no_box() {
    // E27 M5 T4b (*provisional*): the original's failed save shows nothing; the client tells why
    // on standard error. A game whose map is not the installation's records nothing; a saves'
    // folder that cannot be made takes nothing.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let rules = h3_battle_client::maps::rules().unwrap();
    let scenario = &layout.scenario;
    let broken = broken();
    let (install, games) = saves_install("unwritten");
    let prototype = h3_view::shell::scenario::Scenario::new(
        scenario.dialog.clone(),
        (scenario.list.clone(), scenario.description.clone()),
        h3_view::shell::scenario::Texts::default(),
        Vec::new(),
        Bugs::Original,
    );
    let outside =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../fixtures/maps/e08-duel-36.h3m");
    let inside = install.join(h3_battle_client::maps::MAPS).join(DUEL);
    // The folder a file: it cannot be made.
    fs::write(&games, "a file").unwrap();
    for map in [outside, inside] {
        let game = h3_map_client::play::begin(&map, None, (1, 10), &rules).unwrap();
        let mut in_play = InPlay::new(
            (&layout.message, &batch, &layout.player_palette),
            (&layout.system_options, &words),
            (&keys, Bugs::Original, true),
            system::Settings::FIRST_RUN,
            None,
        )
        .with_saves(Saves {
            layout: &layout,
            screen: &prototype,
            folder: Folder {
                games: &games,
                servers: &games,
                install: &install,
                rules: &rules,
                broken: &broken,
            },
            times: None,
            backgrounds: None,
            offset: 0,
            table: ([Bonus::Random; 8], [0; 8]),
            kept: String::from("x.GM1"),
            automatic: None,
            confirmed: None,
        });
        let mut dialog = in_play.save(&game, 1, 0).unwrap();
        tap(dialog.as_mut(), Key::Return);
        assert_eq!(dialog.closed(), Some(Closed::Return));
        assert!(!dialog.boxed());
        drop(dialog);
        // Save's confirmed name kept all the same (0x5774DE runs before the save).
        assert_eq!(in_play.kept().map(|k| k.starts_with("x.GM")), Some(true));
    }
    // A name that would leave the saves' folder: refused, nothing written there.
    fs::remove_file(&games).unwrap();
    let escape = std::env::temp_dir().join(format!("h3-client-escape-{}", std::process::id()));
    let inside = install.join(h3_battle_client::maps::MAPS).join(DUEL);
    let game = h3_map_client::play::begin(&inside, None, (1, 10), &rules).unwrap();
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Original, true),
        system::Settings::FIRST_RUN,
        None,
    )
    .with_saves(Saves {
        layout: &layout,
        screen: &prototype,
        folder: Folder {
            games: &games,
            servers: &games,
            install: &install,
            rules: &rules,
            broken: &broken,
        },
        times: None,
        backgrounds: None,
        offset: 0,
        table: ([Bonus::Random; 8], [0; 8]),
        kept: format!("{}.GM1", escape.display()),
        automatic: None,
        confirmed: None,
    });
    let mut dialog = in_play.save(&game, 1, 0).unwrap();
    tap(dialog.as_mut(), Key::Return);
    assert_eq!(dialog.closed(), Some(Closed::Return));
    drop(dialog);
    assert!(!escape.with_extension("GM1").exists() && !escape.with_extension("GM2").exists());
    let _ = fs::remove_dir_all(&install);
}

/// The names of the files in `games`, in order.
fn files_in(games: &Path) -> Vec<String> {
    let mut files: Vec<String> = fs::read_dir(games)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    files
}

#[test]
fn a_save_named_as_a_listed_one_in_another_case_writes_over_its_file() {
    // E27 M5 T7 (B3): `Foo.GM<n>` listed, Save's name `foo`: the save goes over the listed file
    // (the overwrite question's, case aside, as the original's file system finds it), not into
    // a second file beside it on a case-sensitive file system.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let rules = h3_battle_client::maps::rules().unwrap();
    let scenario = &layout.scenario;
    let broken = broken();
    let (install, games) = saves_install("case");
    let duel = install.join(h3_battle_client::maps::MAPS).join(DUEL);
    let game = h3_map_client::play::begin(&duel, None, (1, 10), &rules).unwrap();
    let humans = game.setup.players.iter().filter(|p| p.human).count();
    let prototype = h3_view::shell::scenario::Scenario::new(
        scenario.dialog.clone(),
        (scenario.list.clone(), scenario.description.clone()),
        h3_view::shell::scenario::Texts::default(),
        Vec::new(),
        Bugs::Fixed,
    );
    let file = format!("Foo.GM{humans}");
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Fixed, true),
        system::Settings::FIRST_RUN,
        None,
    )
    .with_saves(Saves {
        layout: &layout,
        screen: &prototype,
        folder: Folder {
            games: &games,
            servers: &games,
            install: &install,
            rules: &rules,
            broken: &broken,
        },
        times: None,
        backgrounds: None,
        offset: 0,
        table: ([Bonus::Random; 8], [0; 8]),
        kept: file.clone(),
        automatic: None,
        confirmed: None,
    });
    let mut dialog = in_play.save(&game, 1, 0).unwrap();
    tap(dialog.as_mut(), Key::Return);
    assert_eq!(
        dialog.closed(),
        Some(Closed::Saved(String::from("Foo saved.")))
    );
    drop(dialog);
    assert_eq!(files_in(&games), std::slice::from_ref(&file));
    // The next opening (the listed save selected, its name in the edit) typed `foo` (no
    // overwrite question in these texts: saved at once).
    let mut dialog = in_play.save(&game, 1, 0).unwrap();
    for _ in 0..3 {
        tap(dialog.as_mut(), Key::BackSpace);
    }
    for c in "foo".chars() {
        dialog.input(&Input::Typed(c), 0);
    }
    tap(dialog.as_mut(), Key::Return);
    assert_eq!(
        dialog.closed(),
        Some(Closed::Saved(String::from("foo saved.")))
    );
    drop(dialog);
    assert_eq!(files_in(&games), std::slice::from_ref(&file));
    assert_eq!(
        crate::save::read_file(&games.join(&file)).unwrap().name,
        "foo"
    );
    let _ = fs::remove_dir_all(&install);
}

#[test]
fn a_save_that_finds_no_room_stays_under_its_box_with_the_kept_save() {
    // E27 M5 T7 (B7; E27 M5 T4b, *provisional*: the write's want of room stands for the
    // original's free-space check): the write fails for room (a full drive stood for by the
    // injected write), the screen stays under GENRLTXT 709, the kept save as before Save, no file
    // written; the box's OK back to the screen, Back to the map.
    let Some((layout, batch)) = staged() else {
        return;
    };
    let (keys, _) = h3_battle_client::window::load_keys::<Command>(None).unwrap();
    let words = words();
    let rules = h3_battle_client::maps::rules().unwrap();
    let scenario = &layout.scenario;
    let broken = broken();
    let (install, games) = saves_install("no-room");
    let duel = install.join(h3_battle_client::maps::MAPS).join(DUEL);
    let game = h3_map_client::play::begin(&duel, None, (1, 10), &rules).unwrap();
    let font = |name: &str| batch.font(name).unwrap();
    let no_room = message::layout(
        &layout.message,
        (
            font(&layout.message.font),
            font(&layout.message.caption_font),
        ),
        "No room to save",
        Style::Ok,
        None,
        (1, Bugs::Fixed),
    );
    let prototype = h3_view::shell::scenario::Scenario::new(
        scenario.dialog.clone(),
        (scenario.list.clone(), scenario.description.clone()),
        h3_view::shell::scenario::Texts {
            no_room: Some(no_room),
            ..h3_view::shell::scenario::Texts::default()
        },
        Vec::new(),
        Bugs::Fixed,
    );
    let mut in_play = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, Bugs::Fixed, true),
        system::Settings::FIRST_RUN,
        None,
    )
    .with_saves(Saves {
        layout: &layout,
        screen: &prototype,
        folder: Folder {
            games: &games,
            servers: &games,
            install: &install,
            rules: &rules,
            broken: &broken,
        },
        times: None,
        backgrounds: None,
        offset: 0,
        table: ([Bonus::Random; 8], [0; 8]),
        kept: String::from(h3_view::shell::scenario::KEPT_SAVE),
        automatic: None,
        confirmed: None,
    });
    in_play.write = |_, _| Err(std::io::Error::from(std::io::ErrorKind::StorageFull));
    let mut dialog = in_play.save(&game, 1, 0).unwrap();
    tap(dialog.as_mut(), Key::Return);
    assert_eq!(dialog.closed(), None);
    assert!(dialog.boxed() && dialog.changed());
    let mut screen = Pixels::new(800, 600, FORMAT).unwrap();
    dialog.draw(&mut screen).unwrap();
    // The box's OK: the screen as it was; Back: the map.
    tap(dialog.as_mut(), Key::Return);
    assert!(!dialog.boxed() && dialog.closed().is_none());
    tap(dialog.as_mut(), Key::Escape);
    assert_eq!(dialog.closed(), Some(Closed::Return));
    drop(dialog);
    assert_eq!(in_play.kept(), Some(h3_view::shell::scenario::KEPT_SAVE));
    assert!(files_in(&games).is_empty());
    let _ = fs::remove_dir_all(&install);
}

#[test]
fn the_replay_s_times_are_its_load_mode_s_then_each_games_time() {
    // E27 M5 T4b: `games-time` in play, every save's or one file's, over the files' own.
    use h3_view::shell::scenario::{Entry, Heroes, Saved};
    let map = |file: &str| Entry {
        file: String::from(file),
        format: None,
        name: String::new(),
        description: String::new(),
        size: 36,
        levels: 1,
        difficulty: 1,
        victory: None,
        standard: true,
        loss: None,
        seats: Default::default(),
        teams: [0; 8],
        heroes: Heroes::default(),
        saved: None,
    };
    let entry = |file: &str, time: i64| Entry {
        saved: Some(Saved {
            difficulty: 1,
            time,
            offset: Some(3600),
            humans: [false; 8],
            lost: [false; 8],
            records: [h3_view::shell::scenario::Record {
                colour: None,
                town: None,
                hero: None,
                bonus: Bonus::Random,
                handicap: 0,
            }; 8],
            duration: 10,
        }),
        ..map(file)
    };
    let mut times = Times::of(&[entry("a.GM1", 5), entry("b.GM1", 6)]);
    let mut listed = vec![entry("A.gm1", 1), entry("b.GM1", 2), entry("c.GM1", 3)];
    times.apply(&mut listed);
    let shown = |l: &[Entry]| -> Vec<(i64, Option<i32>)> {
        l.iter()
            .map(|e| e.saved.map(|s| (s.time, s.offset)).unwrap())
            .collect()
    };
    assert_eq!(shown(&listed), [(5, None), (6, None), (3, Some(3600))]);
    times.set(Some("C.GM1"), 9);
    times.set(Some("c.gm1"), 8);
    times.apply(&mut listed);
    assert_eq!(shown(&listed), [(5, None), (6, None), (8, None)]);
    times.set(None, 7);
    let mut listed = vec![entry("a.GM1", 1), entry("new.GM1", 2)];
    times.apply(&mut listed);
    assert_eq!(shown(&listed), [(7, None), (7, None)]);
    // A map's entry has no save's time.
    let mut maps = vec![map("m.h3m")];
    times.apply(&mut maps);
    assert_eq!(maps[0].saved, None);
}
