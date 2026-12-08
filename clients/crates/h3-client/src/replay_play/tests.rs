//! The replay into play's tests (E27 M5 T1c1): the probes, the frames narrowed, the settings'
//! pokes, the keys, and the steps as a window's waits.

use super::*;

/// The probes of the tests: a screen of two points, a button of two.
const PROBES: &str = "
[adventure]
probes = [[1, 0, 5], [2, 0, 6]]

[button.ok]
size = [4, 2]
probes = [[0, 0, 9], [1, 0, 9]]
";

/// An empty frame (5-6-5) of the original's screen.
fn blank() -> Vec<u16> {
    vec![0; 800 * 600]
}

/// `frame` with `value` at (`x`, `y`).
fn set(frame: &mut [u16], x: usize, y: usize, value: u16) {
    frame[y * 800 + x] = value;
}

/// The adventure screen's probes and the OK button at (10, 5) in `frame`.
fn adventure(frame: &mut [u16]) {
    set(frame, 1, 0, 5);
    set(frame, 2, 0, 6);
    set(frame, 10, 5, 9);
    set(frame, 11, 5, 9);
}

/// A 5-6-5 frame widened as the window shows it (`0x00RRGGBB`, the channels' top bits).
fn widened(frame: &[u16]) -> Vec<u32> {
    frame
        .iter()
        .map(|&p| {
            let p = u32::from(p);
            ((p & 0xF800) << 8) | ((p & 0x07E0) << 5) | ((p & 0x001F) << 3)
        })
        .collect()
}

#[test]
fn the_probes_find_play_s_screens_and_buttons() {
    let probes = Probes::parse(PROBES).unwrap();
    let mut frame = blank();
    assert_eq!(probes.shows("adventure", &frame), Some(false));
    assert_eq!(probes.shows("main_menu", &frame), None);
    adventure(&mut frame);
    assert_eq!(probes.shows("adventure", &frame), Some(true));
    // Two OKs: the upper first, each taken at its middle; a third none; no probes `Err`.
    set(&mut frame, 3, 7, 9);
    set(&mut frame, 4, 7, 9);
    assert_eq!(probes.button("ok", 0, &frame), Ok(Some([12, 6])));
    assert_eq!(probes.button("ok", 1, &frame), Ok(Some([5, 8])));
    assert_eq!(probes.button("ok", 2, &frame), Ok(None));
    assert_eq!(probes.button("cancel", 0, &frame), Err(()));
    // A probe off the frame never matches; a button with no probes shows nowhere.
    set(&mut frame, 799, 0, 9);
    assert_eq!(probes.button("ok", 2, &frame), Ok(None));
    let empty = Probes::parse("[button.none]\nsize = [1, 1]\nprobes = []\n").unwrap();
    assert_eq!(empty.button("none", 0, &frame), Ok(None));
    // What is not the harness's file.
    for bad in [
        "not toml",
        "a = 1",
        "[a]\nprobes = 1",
        "[a]\nprobes = [[1, 2]]",
        "[a]\nprobes = [[1, 2, \"x\"]]",
        "[a]\nnone = 1",
        "[button]\nok = 1",
        "[button.ok]\nprobes = []",
        "[button.ok]\nsize = [1, 1]",
    ] {
        assert!(Probes::parse(bad).is_err(), "{bad}");
    }
    assert!(Probes::read(Path::new("no/such/screens.toml")).is_err());
}

#[test]
fn a_window_s_frame_narrows_back_to_its_5_6_5() {
    let frame: Vec<u16> = vec![0, 0xFFFF, 0x0820, 0xF800, 0x07E0, 0x001F, 0x1234];
    assert_eq!(narrow(&widened(&frame)), frame);
    // The widening's low bits (a replicated channel) are dropped.
    assert_eq!(narrow(&[0x00FF_FFFF, 0x0008_0400]), vec![0xFFFF, 0x0820]);
}

#[test]
fn a_poke_of_a_setting_is_the_host_s_setting() {
    let first = system::Settings::FIRST_RUN;
    let effects = poked(first, "poke:0x698764:05000000").unwrap();
    assert_eq!(effects, first);
    let effects = poked(first, "poke:0x698764:03000000").unwrap();
    assert_eq!(
        effects,
        system::Settings {
            effects: 3,
            ..first
        }
    );
    let off = poked(first, "poke:0x00698774:00000000").unwrap();
    assert!(!off.show_route);
    // Every address of the table (a number 7, a box its other state); a short value read as
    // a dword.
    for (address, bytes) in [
        ("0x69875C", "07"),
        ("0x698758", "07"),
        ("0x69878C", "07"),
        ("0x698760", "07"),
        ("0x698778", "00"),
        ("0x69877C", "01"),
        ("0x698780", "00"),
        ("0x698784", "00"),
        ("0x698788", "00"),
        ("0x6987A8", "00"),
        ("0x698770", "00"),
    ] {
        let set = poked(first, &format!("poke:{address}:{bytes}")).unwrap();
        assert_ne!(set, first, "{address}");
    }
    assert_eq!(
        poked(first, "poke:0x69875C:0001").unwrap().walk_speed,
        u8::MAX
    );
    // Another address, a game's offset, no value, bad bytes, not a poke: none.
    for other in [
        "poke:0x698000:01",
        "poke:game+0x1F8E4:0100",
        "poke:0x698764",
        "poke:0x698764:0g",
        "poke:0x698764:012",
        "freeze",
    ] {
        assert_eq!(poked(first, other), None, "{other}");
    }
}

/// The shell's dialogs over the committed layout with no assets (enough for their settings), in
/// the original's profile, from `settings`; the keys the defaults.
fn with_dialogs<T>(settings: system::Settings, f: impl FnOnce(&mut InPlay<'_>) -> T) -> T {
    let text =
        fs::read_to_string(h3_battle_client::assets::clients_dir().join("layouts/shell.toml"))
            .unwrap();
    let layout = h3_view::shell::look::parse_layout(&text).unwrap();
    let batch = h3_view::batch::Batch::with_bugs(h3_render::Bugs::Original);
    let catalogue = h3_ui::text::Catalogue { packs: Vec::new() };
    let words = in_play::Words {
        system: system::Texts::new(&catalogue),
        saved: String::new(),
    };
    let keys = h3_ui::keys::Keys::original();
    let mut dialogs = InPlay::new(
        (&layout.message, &batch, &layout.player_palette),
        (&layout.system_options, &words),
        (&keys, h3_render::Bugs::Original, false),
        settings,
        None,
    );
    f(&mut dialogs)
}

#[test]
fn the_settings_play_leaves_are_the_dialogs_with_the_pokes_not_yet_taken() {
    // E27 M5 T7 (A6): a play's settings carried into the next play (a restart's, a load's) are
    // the host's as its dialogs left them, with the pokes given since the last dialog opened.
    let walked = system::Settings {
        walk_speed: 1,
        ..system::Settings::FIRST_RUN
    };
    with_dialogs(walked, |dialogs| {
        let run = Rc::new(RefCell::new(Run::default()));
        run.borrow_mut()
            .pokes
            .push(String::from("poke:0x698764:03000000"));
        let lent = Lent {
            dialogs,
            run: Rc::clone(&run),
        };
        let left = lent.left();
        assert_eq!(
            left,
            system::Settings {
                effects: 3,
                ..walked
            }
        );
        assert_eq!(dialogs.settings, left);
        assert!(run.borrow().pokes.is_empty());
    });
}

#[test]
fn a_recipe_s_key_names_are_the_window_s_keys() {
    assert_eq!(key_of("o"), (Key::O, false));
    assert_eq!(key_of("Escape"), (Key::Escape, false));
    assert_eq!(key_of("shift+Tab"), (Key::Tab, true));
    assert_eq!(key_of("Prior"), (Key::PageUp, false));
    assert_eq!(key_of("Next"), (Key::PageDown, false));
    assert_eq!(key_of(" "), (Key::Space, false));
    assert_eq!(key_of("@"), (Key::Other, false));
}

/// A script over `steps` from 1 000 ms, the pointer parked, an input 100 ms, frames into a
/// fresh folder of `name`.
fn steps(name: &str, list: &[&str]) -> (Steps, Rc<RefCell<Run>>, PathBuf) {
    let frames = std::env::temp_dir().join(format!("h3-client-replay-play-{name}"));
    let _ = fs::remove_dir_all(&frames);
    let run = Rc::new(RefCell::new(Run::default()));
    let steps = Steps {
        steps: list
            .iter()
            .map(|s| (replay::parse(s).unwrap(), (*s).to_owned()))
            .collect(),
        due: 1_000 * MS,
        pointer: [400, 300],
        input_step: 100,
        probes: Some(Probes::parse(PROBES).unwrap()),
        frames: frames.clone(),
        active: None,
        quit: false,
        due_waits: 0,
        given: 0,
        passed_box: false,
        covers: 0,
        going_on: false,
        passing: None,
        run: Rc::clone(&run),
    };
    (steps, run, frames)
}

#[test]
fn play_starts_with_the_mouse_where_the_shell_s_replay_left_it() {
    // E27 M5 T2a (decision 90): the window with no display shows the recipe's pointer at play's
    // start (Begin's click), which play takes for its cursor.
    let (s, _, _) = steps("pointer", &[]);
    assert_eq!(Script::pointer(&s), Some((400, 300)));
    let win = Window::headless(800, 600, 0, Box::new(s));
    assert_eq!(win.pointer(), Some((400, 300)));
}

/// A wait of `steps` at `ms` with `timeout` over `frame`: its time (ms) and events.
fn wait(steps: &mut Steps, ms: u64, timeout: u32, frame: &[u16]) -> (u64, Vec<Event>) {
    let w = steps.wait(ms * MS, timeout, &widened(frame), false);
    assert_eq!(w.scans.len(), w.events.len());
    (w.now / MS, w.events)
}

#[test]
fn the_steps_play_on_the_recipe_s_clock() {
    let (mut s, run, frames) = steps(
        "options",
        &[
            "until:adventure",
            "press:ok",
            "move:700,300",
            "poke:0x698764:05000000",
            "shot:map",
            "key:o",
            "shot:dialog",
        ],
    );
    let mut frame = blank();
    // Before its time nothing; then `until` checks and steps 10 ms.
    assert_eq!(wait(&mut s, 900, 50, &frame), (950, vec![]));
    assert_eq!(wait(&mut s, 1_000, 250, &frame), (1_010, vec![]));
    // A frame due (a timeout of 0): it shows first.
    adventure(&mut frame);
    assert_eq!(wait(&mut s, 1_010, 0, &frame), (1_010, vec![]));
    // The screen shows: OK pressed at its middle, then the input's 100 ms.
    let click = |down| Event::Click { down, at: (12, 6) };
    assert_eq!(
        wait(&mut s, 1_010, 250, &frame),
        (
            1_010,
            vec![Event::Pointer(Some((12, 6))), click(true), click(false)]
        )
    );
    assert_eq!(wait(&mut s, 1_010, 250, &frame), (1_110, vec![]));
    assert_eq!(
        wait(&mut s, 1_110, 250, &frame),
        (1_110, vec![Event::Pointer(Some((700, 300)))])
    );
    // The poke a setting, the shot kept, O's down (no Shift) and up.
    let w = s.wait(1_210 * MS, 250, &widened(&frame), false);
    assert_eq!(w.events, vec![Event::Key(Key::O), Event::KeyUp(Key::O)]);
    assert_eq!(w.scans, vec![Some(KeyScan { shift: false }), None]);
    assert_eq!(run.borrow().pokes, ["poke:0x698764:05000000"]);
    assert_eq!(run.borrow().lines, vec!["shot map t1210"]);
    let kept = fs::read(frames.join("map.565")).unwrap();
    assert_eq!(kept.len(), 800 * 600 * 2);
    assert_eq!(&kept[2..6], &[5, 0, 6, 0]);
    // The dialog's shot (E27 M5 T4b: no stub's notice stops it any more), then the steps' end.
    assert_eq!(wait(&mut s, 1_310, 250, &frame), (1_310, vec![Event::Quit]));
    assert_eq!(
        run.borrow().lines,
        vec!["shot map t1210", "shot dialog t1310"]
    );
    assert!(run.borrow().done && run.borrow().stop.is_none());
}

#[test]
fn games_time_in_play_sets_the_saves_times_save_s_screen_lists() {
    // E27 M5 T4b (`scn-save`'s second `games-time`): taken at once, every save's then one's, the
    // steps going on.
    let (mut s, run, _) = steps(
        "games-time",
        &["games-time:5", "games-time:9:a.GM1", "shot:x"],
    );
    let times = Rc::new(RefCell::new(Times::default()));
    run.borrow_mut().times = Some(Rc::clone(&times));
    let frame = blank();
    assert_eq!(wait(&mut s, 1_000, 250, &frame), (1_000, vec![Event::Quit]));
    assert_eq!(run.borrow().lines, vec!["shot x t1000"]);
    assert!(run.borrow().stop.is_none());
    let mut expected = Times::default();
    expected.set(None, 5);
    expected.set(Some("a.GM1"), 9);
    assert_eq!(*times.borrow(), expected);
}

#[test]
fn the_inputs_are_xdotool_s_events() {
    let (mut s, run, _) = steps(
        "inputs",
        &[
            "down:5,6",
            "up",
            "right:7,8",
            "right-up",
            "key-down:shift+Tab",
            "key-up:Tab",
            "key-hold:Down:0.7",
            "type:aG",
            "click-wait:1,2:3",
            "settle:8",
            "step:500",
            "check:adventure",
        ],
    );
    let frame = blank();
    let mut at = 1_000;
    let mut given = Vec::new();
    for _ in 0..9 {
        let (now, events) = wait(&mut s, at, 250, &frame);
        given.push(events);
        at = now + 100;
    }
    let click = |down, at| Event::Click { down, at };
    assert_eq!(
        given,
        vec![
            vec![Event::Pointer(Some((5, 6))), click(true, (5, 6))],
            vec![click(false, (5, 6))],
            vec![Event::Pointer(Some((7, 8))), Event::Key(Key::RightButton)],
            vec![Event::KeyUp(Key::RightButton)],
            vec![Event::Key(Key::Tab)],
            vec![Event::KeyUp(Key::Tab)],
            vec![
                Event::Key(Key::Down),
                Event::Key(Key::Down),
                Event::Key(Key::Down),
                Event::KeyUp(Key::Down)
            ],
            vec![
                Event::Key(Key::A),
                Event::KeyUp(Key::A),
                Event::Key(Key::Other),
                Event::KeyUp(Key::Other),
            ],
            vec![
                Event::Pointer(Some((1, 2))),
                click(true, (1, 2)),
                click(false, (1, 2))
            ],
        ]
    );
    // A pause takes no time, a step its own; a check of a screen not shown stops.
    assert_eq!(wait(&mut s, 1_900, 250, &frame), (2_150, vec![]));
    assert_eq!(wait(&mut s, 2_400, 250, &frame), (2_400, vec![Event::Quit]));
    assert_eq!(
        run.borrow().stop.as_deref(),
        Some("stop 11 not-shown adventure on play")
    );
}

#[test]
fn a_typed_text_comes_with_its_characters_while_the_window_types() {
    let (mut s, _, _) = steps("typed", &["type:aD", "key:shift+a"]);
    let w = s.wait(1_000 * MS, 250, &widened(&blank()), true);
    assert_eq!(w.typed, vec![(1, 'a'), (3, 'D')]);
    assert_eq!(
        w.scans,
        vec![
            Some(KeyScan { shift: false }),
            None,
            Some(KeyScan { shift: true }),
            None
        ]
    );
    let w = s.wait(1_100 * MS, 250, &widened(&blank()), true);
    assert_eq!(w.scans[0], Some(KeyScan { shift: true }));
    assert!(w.typed.is_empty());
}

#[test]
fn a_typed_character_no_key_names_stops_the_replay_while_the_window_types() {
    // E27 M5 T7 (B1, decision 117): Save's edit takes a key's scan code by its name, so a typed
    // character the window's keys cannot name (G, the underscore; B until E24 M6 T3c1b's
    // `Key::B`) would be dropped without a word; while the window types the replay stops there,
    // naming it. With no typing the text's keys are given (a hotkey's `Key::Other`).
    let (mut s, run, _) = steps("untyped", &["type:Gig_1"]);
    let w = s.wait(1_000 * MS, 250, &widened(&blank()), true);
    assert_eq!(w.events, vec![Event::Quit]);
    assert_eq!(
        run.borrow().stop.as_deref(),
        Some("stop 0 unknown key 'G' typed (no h3_sdl::Key names it)")
    );
    let (mut s, run, _) = steps("untyped-hotkeys", &["type:Gig_1"]);
    let w = s.wait(1_000 * MS, 250, &widened(&blank()), false);
    assert_eq!(w.events.first(), Some(&Event::Key(Key::Other)));
    assert!(run.borrow().stop.is_none() && w.typed.is_empty());
    assert_eq!(
        untyped(&replay::Input::Type(String::from("aD 1")), true),
        None
    );
    assert_eq!(untyped(&replay::Input::Up, true), None);
}

#[test]
fn clips_keep_each_changed_frame_until_their_end() {
    let (mut s, run, frames) = steps(
        "clips",
        &[
            "clip:fade:30",
            "clip-until:map:adventure:10:50",
            "until-button:ok:30",
            "point:ok",
        ],
    );
    let mut frame = blank();
    // The first frame at once, then one a step: a change kept, the same not.
    assert_eq!(wait(&mut s, 1_000, 250, &frame), (1_010, vec![]));
    set(&mut frame, 5, 5, 1);
    assert_eq!(wait(&mut s, 1_010, 250, &frame), (1_020, vec![]));
    assert_eq!(wait(&mut s, 1_020, 250, &frame), (1_030, vec![]));
    // At its end the next clip's first frame, then until its screen shows.
    assert_eq!(wait(&mut s, 1_030, 250, &frame), (1_040, vec![]));
    adventure(&mut frame);
    // The button there at once: `until-button` done, `point` moves to it; the steps run out.
    assert_eq!(
        wait(&mut s, 1_040, 250, &frame),
        (1_040, vec![Event::Pointer(Some((12, 6)))])
    );
    assert_eq!(wait(&mut s, 1_140, 250, &frame), (1_140, vec![Event::Quit]));
    assert_eq!(
        run.borrow().lines,
        vec![
            "clip fade t1000",
            "clip fade t1010",
            "clip map t1030",
            "clip map t1040",
        ]
    );
    assert!(frames.join("fade/t1010.565").exists());
    assert!(run.borrow().done && run.borrow().stop.is_none());
}

#[test]
fn a_clip_going_on_from_the_shell_checks_its_first_frame() {
    // E27 M5 T5a (`adv-hotseat-begin`'s `clip-until:load:turn_dialog|adventure` across the
    // loading screen's black): its screen showing in play's first frame ends it there, the next
    // step at once; not showing, it goes on as a clip begun in play.
    let (mut s, run, _) = steps("going-on", &["clip-until:load:adventure", "shot:turn"]);
    s.going_on = true;
    let mut frame = blank();
    adventure(&mut frame);
    assert_eq!(wait(&mut s, 1_000, 250, &frame), (1_000, vec![Event::Quit]));
    assert_eq!(
        run.borrow().lines,
        vec!["clip load t1000", "shot turn t1000"]
    );
    let (mut s, run, _) = steps("going-on-not", &["clip-until:load:adventure", "shot:turn"]);
    s.going_on = true;
    let blank = blank();
    assert_eq!(wait(&mut s, 1_000, 250, &blank), (1_010, vec![]));
    assert!(!s.going_on);
    assert_eq!(wait(&mut s, 1_010, 250, &frame), (1_010, vec![Event::Quit]));
    assert_eq!(
        run.borrow().lines,
        vec!["clip load t1000", "clip load t1010", "shot turn t1010"]
    );
    // A screen with no probes stops it.
    let (mut s, run, _) = steps("going-on-unknown", &["clip-until:load:nowhere"]);
    s.going_on = true;
    assert_eq!(wait(&mut s, 1_000, 250, &blank), (1_000, vec![Event::Quit]));
    assert_eq!(run.borrow().stop.as_deref(), Some("stop 0 unknown nowhere"));
}

#[test]
fn what_play_cannot_take_stops_the_replay() {
    let frame = blank();
    let stop_of = |name: &str, list: &[&str], waits: u32| {
        let (mut s, run, _) = steps(name, list);
        let mut at = 1_000;
        for _ in 0..waits {
            at = wait(&mut s, at, 250, &frame).0;
        }
        run.borrow().stop.clone()
    };
    assert_eq!(
        stop_of("until", &["until:adventure:20"], 4).as_deref(),
        Some("stop 0 not-shown adventure on play")
    );
    assert_eq!(
        stop_of("unknown", &["until:main_menu"], 1).as_deref(),
        Some("stop 0 unknown main_menu")
    );
    assert_eq!(
        stop_of("check", &["check:main_menu"], 1).as_deref(),
        Some("stop 0 unknown main_menu")
    );
    assert_eq!(
        stop_of("clip-until", &["clip-until:c:adventure:10:20"], 4).as_deref(),
        Some("stop 0 not-shown adventure on play")
    );
    assert_eq!(
        stop_of("clip-unknown", &["clip-until:c:main_menu:10:20"], 2).as_deref(),
        Some("stop 0 unknown main_menu")
    );
    assert_eq!(
        stop_of("until-button", &["until-button:ok:20"], 3).as_deref(),
        Some("stop 0 no-button ok")
    );
    assert_eq!(
        stop_of("until-cancel", &["until-button:cancel:20"], 1).as_deref(),
        Some("stop 0 unknown button cancel")
    );
    assert_eq!(
        stop_of("point", &["point:ok"], 1).as_deref(),
        Some("stop 0 no-button ok")
    );
    assert_eq!(
        stop_of("press-cancel", &["press:cancel"], 1).as_deref(),
        Some("stop 0 unknown button cancel")
    );
    // Without Save's screen's times (E27 M5 T4b: the dialogs' none) `games-time` stops it.
    assert_eq!(
        stop_of("games", &["games-time:5"], 1).as_deref(),
        Some("stop 0 harness games-time")
    );
    assert_eq!(
        stop_of("poke", &["poke:game+0x1F8E4:0100"], 1).as_deref(),
        Some("stop 0 harness poke")
    );
    assert_eq!(
        stop_of("freeze", &["freeze"], 1).as_deref(),
        Some("stop 0 harness freeze")
    );
    let mut ok = blank();
    adventure(&mut ok);
    // No probes: every screen and button unknown.
    let (mut s, run, _) = steps("no-probes", &["press:ok"]);
    s.probes = None;
    assert_eq!(wait(&mut s, 1_000, 250, &ok).1, vec![Event::Quit]);
    assert_eq!(
        run.borrow().stop.as_deref(),
        Some("stop 0 unknown button ok")
    );
    // A frame that cannot be written.
    let (mut s, run, _) = steps("unwritable", &["shot:x", "clip:y:10"]);
    s.frames = PathBuf::from("/proc/no/such/folder");
    assert_eq!(wait(&mut s, 1_000, 250, &frame).1, vec![Event::Quit]);
    assert!(
        run.borrow()
            .stop
            .as_deref()
            .is_some_and(|s| s.starts_with("stop 0 /proc"))
    );
    let (mut s, run, _) = steps("unwritable-clip", &["clip:y:10"]);
    s.frames = PathBuf::from("/proc/no/such/folder");
    assert_eq!(wait(&mut s, 1_000, 250, &frame).1, vec![Event::Quit]);
    assert!(
        run.borrow()
            .stop
            .as_deref()
            .is_some_and(|s| s.starts_with("stop 0 /proc"))
    );
}

#[test]
fn a_frame_due_at_every_wait_does_not_hold_the_steps_for_ever() {
    let (mut s, run, _) = steps("due", &["shot:a"]);
    for _ in 0..DUE_WAITS {
        assert_eq!(wait(&mut s, 1_000, 0, &blank()), (1_000, vec![]));
    }
    assert_eq!(wait(&mut s, 1_000, 0, &blank()), (1_000, vec![Event::Quit]));
    assert_eq!(run.borrow().lines, vec!["shot a t1000"]);
}

#[test]
fn play_s_ends_are_words() {
    assert_eq!(ended(&End::MainMenu), "main-menu");
    assert_eq!(ended(&End::Load), "load");
    assert_eq!(ended(&End::Quit), "quit");
}

#[test]
fn the_first_box_play_does_not_show_is_passed_over_before_play_s_first_input() {
    let (mut s, run, _) = steps("pass", &["until:adventure", "press:ok", "press:ok"]);
    let mut frame = blank();
    set(&mut frame, 1, 0, 5);
    set(&mut frame, 2, 0, 6);
    // No OK on the map: the press passed over, the clock on by the input's step.
    assert_eq!(wait(&mut s, 1_000, 250, &frame), (1_100, vec![]));
    assert_eq!(
        run.borrow().lines,
        vec!["pass 1 press:ok (no box: play shows no timed event's, MCL-STUB-8)"]
    );
    // Once passed over, not again: the next one's no box stops the replay.
    assert_eq!(wait(&mut s, 1_100, 250, &frame), (1_100, vec![Event::Quit]));
    assert_eq!(run.borrow().stop.as_deref(), Some("stop 2 no-button ok"));
    // After an input, a missing box stops the replay.
    let (mut s, run, _) = steps("pass-after", &["move:1,1", "press:ok"]);
    assert_eq!(wait(&mut s, 1_000, 250, &frame).1.len(), 1);
    assert_eq!(wait(&mut s, 1_100, 250, &frame).1, vec![Event::Quit]);
    assert_eq!(run.borrow().stop.as_deref(), Some("stop 1 no-button ok"));
    // A hot seat's (E27 M5 T6b, decision 111): after its first cover's input, not after two.
    let (mut s, run, _) = steps("pass-hot", &["key:Return", "press:ok"]);
    s.covers = 1;
    assert!(!wait(&mut s, 1_000, 250, &frame).1.is_empty());
    assert_eq!(wait(&mut s, 1_100, 250, &frame), (1_200, vec![]));
    assert_eq!(
        run.borrow().lines,
        vec!["pass 1 press:ok (no box: play shows no timed event's, MCL-STUB-8)"]
    );
    let (mut s, run, _) = steps("pass-hot-late", &["key:Return", "move:1,1", "press:ok"]);
    s.covers = 1;
    let _ = wait(&mut s, 1_000, 250, &frame);
    let _ = wait(&mut s, 1_100, 250, &frame);
    assert_eq!(wait(&mut s, 1_200, 250, &frame).1, vec![Event::Quit]);
    assert_eq!(run.borrow().stop.as_deref(), Some("stop 2 no-button ok"));
}

#[test]
fn the_end_facts_pass_over_the_poked_end_and_close_play() {
    // E27 M5 T6a: from the first poke that is not a setting's, the steps to `over` passed over
    // (an input's step moves the clock, a shot nothing), then play's pointer where the original's
    // last OK left it and the window closed: lost at the last passed input's time.
    let (mut s, run, _) = steps(
        "over",
        &[
            "move:700,300",
            "poke:game+0x20AD1:00",
            "key:e",
            "shot:red-96",
            "press:ok",
            "over:lost:400,350",
            "clip:lost:1000:10",
        ],
    );
    let frame = blank();
    assert_eq!(
        wait(&mut s, 1_000, 250, &frame),
        (1_000, vec![Event::Pointer(Some((700, 300)))])
    );
    // The poke and the key: the key's step.
    assert_eq!(wait(&mut s, 1_100, 250, &frame), (1_200, vec![]));
    // The shot and the press: play's pointer where the facts put the OK's middle, the press's
    // step.
    assert_eq!(
        wait(&mut s, 1_200, 250, &frame),
        (1_200, vec![Event::Pointer(Some((400, 350)))])
    );
    assert_eq!(wait(&mut s, 1_200, 250, &frame), (1_300, vec![]));
    // The facts: the close.
    assert_eq!(wait(&mut s, 1_300, 250, &frame), (1_300, vec![Event::Quit]));
    let run = run.borrow();
    assert_eq!(
        run.lines,
        vec![
            "pass 1 poke:game+0x20AD1:00 (the original's end, E27 M5 T6a: over)",
            "pass 2 key:e (the original's end, E27 M5 T6a: over)",
            "pass 3 shot:red-96 (the original's end, E27 M5 T6a: over)",
            "pass 4 press:ok (the original's end, E27 M5 T6a: over)",
        ]
    );
    assert_eq!(run.over, Some((PlayEnd::Lost, 1_200 * MS, None)));
    assert_eq!(run.after, Some((1_300 * MS, [400, 350])));
    assert_eq!(run.next, 6);
    assert!(run.stop.is_none() && !run.done);
}

#[test]
fn without_end_facts_a_poke_of_the_state_stops_and_a_wait_before_them_too() {
    let frame = blank();
    let (mut s, run, _) = steps("unfacts", &["poke:game+0x20AD1:00", "key:e"]);
    assert_eq!(wait(&mut s, 1_000, 250, &frame).1, vec![Event::Quit]);
    assert_eq!(run.borrow().stop.as_deref(), Some("stop 0 harness poke"));
    let (mut s, run, _) = steps(
        "wait-facts",
        &["poke:game+0x20AD1:00", "until:adventure", "over:lost:1,1"],
    );
    assert_eq!(wait(&mut s, 1_000, 250, &frame).1, vec![Event::Quit]);
    assert_eq!(
        run.borrow().stop.as_deref(),
        Some("stop 1 a wait before the end facts")
    );
    // Facts with no poke before them: the replay stops there.
    let (mut s, run, _) = steps("facts-alone", &["over:lost:1,1"]);
    assert_eq!(wait(&mut s, 1_000, 250, &frame).1, vec![Event::Quit]);
    assert_eq!(run.borrow().stop.as_deref(), Some("stop 0 over unpoked"));
}
