//! The hosting's parts that need no window (E27 M5 T1b): the inputs in order, given to the dialog
//! on the frame, the window's close and redraw play's, nothing after the close.

use std::cell::Cell;
use std::rc::Rc;

use h3_sdl::Key;
use h3_ui::message::{self, MessageBox};

use super::*;

/// A dialog that keeps what it is given and closes as `closes` after `after` inputs.
#[derive(Default)]
struct Probe {
    inputs: Vec<Input>,
    ticks: Vec<u64>,
    closes: Option<(usize, Closed)>,
}

impl Dialog for Probe {
    fn input(&mut self, input: &Input, _now: u64) {
        self.inputs.push(*input);
    }

    fn tick(&mut self, now: u64) {
        self.ticks.push(now);
    }

    fn changed(&self) -> bool {
        false
    }

    fn draw(&mut self, _screen: &mut Screen) -> Result<(), String> {
        Ok(())
    }

    fn sounds(&mut self) -> Vec<String> {
        Vec::new()
    }

    fn closed(&self) -> Option<Closed> {
        self.closes
            .clone()
            .filter(|&(after, _)| self.inputs.len() >= after)
            .map(|(_, closed)| closed)
    }
}

const FRAME: [u32; 2] = [800, 600];

#[test]
fn the_typed_characters_come_between_the_events_with_their_scans() {
    let shift = Some(KeyScan { shift: true });
    let events = vec![
        Event::Key(Key::Escape),
        Event::Redraw,
        Event::Key(Key::Return),
    ];
    let scans = [shift, None, None];
    let given = merged(events, &scans, &[(0, 'a'), (1, 'b'), (3, 'c')]);
    assert_eq!(
        given,
        [
            Input::Typed('a'),
            Input::Event(Event::Key(Key::Escape), shift),
            Input::Typed('b'),
            Input::Event(Event::Redraw, None),
            Input::Event(Event::Key(Key::Return), None),
            Input::Typed('c'),
        ]
    );
    // Fewer scans than events (none told): none.
    assert_eq!(
        merged(vec![Event::Key(Key::Escape)], &[], &[]),
        [Input::Event(Event::Key(Key::Escape), None)]
    );
}

#[test]
fn the_dialog_takes_the_inputs_on_the_frame_but_the_window_s_close_and_redraw() {
    let mut probe = Probe::default();
    let mut mouse = Some([10, 10]);
    let inputs = vec![
        Input::Event(Event::Pointer(Some((900, -5))), None),
        Input::Event(Event::Redraw, None),
        Input::Event(
            Event::Click {
                down: true,
                at: (-3, 700),
            },
            None,
        ),
        Input::Typed('x'),
        Input::Event(Event::Key(Key::Escape), None),
    ];
    let taken = take(&mut probe, inputs, 7, &mut mouse, FRAME);
    assert_eq!(
        taken,
        Taken {
            quit: false,
            moved: true,
            redraw: true
        }
    );
    // Each point the frame's nearest, the mouse's last.
    assert_eq!(
        probe.inputs,
        [
            Input::Event(Event::Pointer(Some((799, 0))), None),
            Input::Event(
                Event::Click {
                    down: true,
                    at: (0, 599)
                },
                None
            ),
            Input::Typed('x'),
            Input::Event(Event::Key(Key::Escape), None),
        ]
    );
    assert_eq!(mouse, Some([0, 599]));
    // The pointer off the window: none; a press where the mouse is: not moved.
    let mut probe = Probe::default();
    let off = vec![Input::Event(Event::Pointer(None), None)];
    assert!(take(&mut probe, off, 8, &mut mouse, FRAME).moved);
    assert_eq!(mouse, None);
    assert_eq!(probe.inputs, [Input::Event(Event::Pointer(None), None)]);
    let mut mouse = Some([5, 5]);
    let press = vec![Input::Event(
        Event::Click {
            down: false,
            at: (5, 5),
        },
        None,
    )];
    assert_eq!(
        take(&mut probe, press, 9, &mut mouse, FRAME),
        Taken::default()
    );
}

#[test]
fn the_window_s_close_quits_and_nothing_follows_the_dialog_s_close() {
    // The window closed: play quits, the inputs after it not given.
    let mut probe = Probe::default();
    let mut mouse = None;
    let inputs = vec![
        Input::Typed('a'),
        Input::Event(Event::Quit, None),
        Input::Typed('b'),
    ];
    let taken = take(&mut probe, inputs, 1, &mut mouse, FRAME);
    assert!(taken.quit);
    assert_eq!(probe.inputs, [Input::Typed('a')]);
    // Closed after its second input: the third dropped.
    let mut probe = Probe {
        closes: Some((2, Closed::Return)),
        ..Probe::default()
    };
    let inputs = vec![Input::Typed('a'), Input::Typed('b'), Input::Typed('c')];
    take(&mut probe, inputs, 1, &mut mouse, FRAME);
    assert_eq!(probe.inputs.len(), 2);
    assert_eq!(probe.closed(), Some(Closed::Return));
    // The trait's defaults: no edit typing, a tick doing nothing.
    struct Bare;
    impl Dialog for Bare {
        fn input(&mut self, _input: &Input, _now: u64) {}
        fn changed(&self) -> bool {
            false
        }
        fn draw(&mut self, _screen: &mut Screen) -> Result<(), String> {
            Ok(())
        }
        fn sounds(&mut self) -> Vec<String> {
            Vec::new()
        }
        fn closed(&self) -> Option<Closed> {
            None
        }
    }
    let mut bare = Bare;
    bare.tick(3);
    assert!(!bare.types() && !bare.boxed() && bare.closed().is_none());
    assert!(probe.ticks.is_empty());
}

#[test]
fn the_dialog_s_cursor_is_the_adventure_arrow_and_the_settings_a_first_run_s() {
    // E27 M5 T2b1 (CLT-Q182 (b)): the adventure cursor's arrow over the dialog, the default
    // cursor's under a box over it.
    let over = arrow([3, 4], false);
    assert_eq!((over.kind, over.frame, over.at), (CURSOR_TYPE, 0, [3, 4]));
    assert!(over.shown);
    assert_eq!(arrow([3, 4], true).kind, DEFAULT_CURSOR);
    // §4.5's first run.
    let first = Settings::default();
    assert_eq!(
        (
            first.walk_speed,
            first.computer_walk_speed,
            first.scroll_speed
        ),
        (2, 3, 1)
    );
    assert_eq!((first.music, first.effects), (5, 5));
    assert!(first.show_route && first.move_reminder && !first.quick_combat);
    assert!(first.subtitles && first.town_outlines && first.spell_book && first.bink_video);
}

#[test]
fn the_focus_s_changes_under_a_dialog_are_followed_as_the_main_loop_s() {
    // MCL-Q91 (b): each change that moves the focus told in order, a loss and a regain of one
    // wait both, a repeated one not.
    let mut focused = true;
    let mut told = Vec::new();
    follow_focus(&[true, false, false, true], &mut focused, |on| {
        told.push(on)
    });
    assert_eq!((told, focused), (vec![false, true], true));
    let mut told = Vec::new();
    follow_focus(&[false], &mut focused, |on| told.push(on));
    follow_focus(&[], &mut focused, |on| told.push(on));
    assert_eq!((told, focused), (vec![false], false));
}

#[test]
fn a_hosted_dialog_s_first_input_is_the_host_s_mouse() {
    // E27 M5 T7 (decision 116, A3, B4): the host's mouse given as a move as the dialog opens, so
    // that a right press before any move reads it; nothing with the mouse off the window.
    let mut probe = Probe::default();
    give_mouse(&mut probe, Some([455, 378]), 7);
    assert_eq!(
        probe.inputs,
        [Input::Event(Event::Pointer(Some((455, 378))), None)]
    );
    let mut probe = Probe::default();
    give_mouse(&mut probe, None, 7);
    assert!(probe.inputs.is_empty());
}

#[test]
fn the_graphics_options_read_from_the_settings_file_s_table() {
    // E27 M5 T7 (decision 116): `[graphics] animated_map_under_dialogs`, off by default (no file,
    // no table, no key); a value not a boolean and a name not known left out, told.
    let off = Graphics::default();
    assert!(!off.animated_map_under_dialogs);
    assert_eq!(Graphics::read(None).unwrap(), (off, Vec::new()));
    let battle = "[battle]\nspeed = 2\n";
    assert_eq!(Graphics::read(Some(battle)).unwrap(), (off, Vec::new()));
    assert_eq!(
        Graphics::read(Some("[graphics]\n")).unwrap(),
        (off, Vec::new())
    );
    let on = "[battle]\nspeed = 2\n\n[graphics]\nanimated_map_under_dialogs = true\n";
    let (graphics, notes) = Graphics::read(Some(on)).unwrap();
    assert!(graphics.animated_map_under_dialogs && notes.is_empty());
    let odd = "[graphics]\nanimated_map_under_dialogs = 1\nshadows = true\n";
    let (graphics, notes) = Graphics::read(Some(odd)).unwrap();
    assert_eq!(graphics, off);
    assert_eq!(
        notes,
        [
            "graphics.animated_map_under_dialogs: not a boolean, the default kept",
            "graphics: no option `shadows`, left out",
        ]
    );
    // Not TOML, or `graphics` not a table: refused.
    assert!(Graphics::read(Some("[graphics")).is_err());
    assert!(Graphics::read(Some("graphics = 1\n")).is_err());
    // A file: missing the default's, silent; one that does not parse the default's, told.
    let dir = std::env::temp_dir().join(format!("h3-map-client-graphics-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.toml");
    let _ = std::fs::remove_file(&path);
    assert_eq!(Graphics::read_file(&path), (off, Vec::new()));
    std::fs::write(&path, on).unwrap();
    assert!(Graphics::read_file(&path).0.animated_map_under_dialogs);
    std::fs::write(&path, "graphics = 1\n").unwrap();
    let (graphics, notes) = Graphics::read_file(&path);
    assert_eq!((graphics, notes.len()), (off, 1));
    assert!(notes[0].ends_with("`graphics` is not a table"), "{notes:?}");
    std::fs::write(&path, odd).unwrap();
    assert_eq!(Graphics::read_file(&path).1.len(), 2);
    // A folder where the file should be: does not read, the default's, told.
    assert_eq!(Graphics::read_file(&dir).1.len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_dialog_s_samples_are_play_s_effect_cues_then_its_music() {
    // E24 M7 T8b: what the host plays after a pass's inputs (`cues`): each sample an effect, once;
    // since E24 M7 T9 the ends of the ones it cut first (a sound started anew after its cut).
    struct Pressed(Vec<String>, Option<String>, Vec<String>);
    impl Dialog for Pressed {
        fn input(&mut self, _input: &Input, _now: u64) {}
        fn changed(&self) -> bool {
            false
        }
        fn draw(&mut self, _screen: &mut Screen) -> Result<(), String> {
            Ok(())
        }
        fn sounds(&mut self) -> Vec<String> {
            core::mem::take(&mut self.0)
        }
        fn ended(&mut self) -> Vec<String> {
            core::mem::take(&mut self.2)
        }
        fn music(&mut self) -> Option<String> {
            self.1.take()
        }
        fn closed(&self) -> Option<Closed> {
            None
        }
    }
    let mut dialog = Pressed(
        vec!["button.wav".into()],
        Some("town.mp3".into()),
        vec!["pikeKill.wav".into()],
    );
    assert_eq!(
        cues(&mut dialog),
        [
            Cue::EffectEnd("pikeKill.wav".into()),
            Cue::effect("button.wav"),
            Cue::Music("town.mp3".into())
        ]
    );
    assert!(cues(&mut dialog).is_empty());
}

#[test]
fn a_dialog_s_volumes_are_told_once_a_change() {
    // E24 M8 (design-m8 §8.53): the system options' bars heard at their press, the music's and
    // the effects' apart.
    let mut had = Some((5, 5));
    assert_eq!(set_volumes(&mut had, Some((5, 5))), None);
    let cue = |music, effects| Some(Cue::Volumes { music, effects });
    assert_eq!(set_volumes(&mut had, Some((0, 5))), cue(0, 5));
    assert_eq!(set_volumes(&mut had, Some((0, 5))), None);
    assert_eq!(set_volumes(&mut had, Some((0, 9))), cue(0, 9));
    // A dialog without volumes sets none.
    assert_eq!(set_volumes(&mut had, None), None);
    assert_eq!(Probe::default().volumes(), None);
}

#[test]
fn the_host_s_wait_ends_at_the_dialog_s_due_not_its_longest_wait() {
    // E24 M7 T8b (K2): a still map (no change ahead) and a dialog due 150 ms on: the wait ends
    // there, not at `WAIT_MS` (the town screen's outline and frame steps came 250 ms after the
    // last move); rounded up, so that its tick never comes before it; the map's change first when
    // it comes first; a due passed no wait; none, or one past the longest wait: `WAIT_MS`, and
    // `POLL_MS` while the dialog waits for a server.
    assert_eq!(wait_ms(None, Some(150_000_000), false), 150);
    assert_eq!(wait_ms(None, Some(149_000_001), false), 150);
    assert_eq!(wait_ms(Some(40_900_000), Some(150_000_000), false), 40);
    assert_eq!(wait_ms(Some(400_000_000), Some(150_000_000), false), 150);
    assert_eq!(wait_ms(None, Some(0), false), 0);
    assert_eq!(wait_ms(None, None, false), WAIT_MS);
    assert_eq!(wait_ms(None, Some(900_000_000), false), WAIT_MS);
    assert_eq!(wait_ms(None, Some(150_000_000), true), POLL_MS);
    assert_eq!(wait_ms(None, Some(3_000_000), true), 3);
    // The trait's default: no due.
    assert_eq!(Probe::default().due(), None);
}

#[test]
fn a_hosted_dialog_is_given_the_modifiers_held_as_it_opens() {
    // E24 M6 T8 (R3-7): Shift and Ctrl went down over the map; the dialog gets them pressed, in one
    // order, and none of the other keys held (the hotkey that opened it among them).
    let mut probe = Probe::default();
    let held = BTreeSet::from([Key::H, Key::RightCtrl, Key::LeftShift, Key::RightButton]);
    give_modifiers(&mut probe, &held, 7);
    let down = |key| Input::Event(Event::Key(key), None);
    assert_eq!(probe.inputs, [down(Key::LeftShift), down(Key::RightCtrl)]);
}

#[test]
fn the_hands_follow_the_mouse_and_either_key_of_a_modifier() {
    let mut hands = Hands::default();
    let mut given = |event| {
        hands.follow(&Input::Event(event, None));
        hands
    };
    assert_eq!(given(Event::Pointer(Some((7, 8)))).mouse, [7, 8]);
    let click = Event::Click {
        down: true,
        at: (9, 9),
    };
    assert_eq!(given(click).mouse, [9, 9]);
    // Off the window the last point is kept.
    assert_eq!(given(Event::Pointer(None)).mouse, [9, 9]);
    given(Event::Key(Key::LeftShift));
    given(Event::Key(Key::RightShift));
    assert!(given(Event::KeyUp(Key::LeftShift)).shift());
    assert!(!given(Event::KeyUp(Key::RightShift)).shift());
    assert!(given(Event::Key(Key::RightCtrl)).ctrl());
    given(Event::KeyUp(Key::RightCtrl));
    assert!(given(Event::Key(Key::LeftCtrl)).ctrl());
    assert!(!given(Event::KeyUp(Key::LeftCtrl)).ctrl());
    hands.follow(&Input::Typed('a'));
    assert_eq!(hands.mouse, [9, 9]);
}

/// A [`Probe`] over a session that says `kept` alone, which keeps why it was shut and how often a
/// box told over it closed.
#[derive(Default)]
struct Shut {
    probe: Probe,
    why: Vec<String>,
    stays: bool,
    kept: Rc<Cell<Option<&'static str>>>,
    taken: usize,
}

impl Dialog for Shut {
    fn input(&mut self, input: &Input, now: u64) {
        self.probe.input(input, now);
    }

    fn tick(&mut self, now: u64) {
        self.probe.tick(now);
    }

    fn changed(&self) -> bool {
        false
    }

    fn hides_cursor(&self) -> bool {
        true
    }

    fn artifact(&self) -> Option<u32> {
        Some(7)
    }

    fn draw(&mut self, _screen: &mut Screen) -> Result<(), String> {
        Err("DIBOXBCK.PCX".to_owned())
    }

    fn sounds(&mut self) -> Vec<String> {
        Vec::new()
    }

    fn closed(&self) -> Option<Closed> {
        (!self.why.is_empty() && !self.stays).then_some(Closed::Save)
    }
}

impl Attended for Shut {
    fn passed(&mut self, _now: u64) -> Result<Option<&'static str>, String> {
        Ok(self.kept.take())
    }

    fn tells(&mut self, _painter: &Painter<'_>) -> Option<Telling> {
        None
    }

    fn taken(&mut self) {
        self.taken += 1;
    }

    fn shut(&mut self, why: &str, _now: u64) {
        self.why.push(why.to_owned());
    }
}

#[test]
fn a_frame_that_is_not_drawn_closes_its_dialog_and_not_play() {
    // E24 M6 T8 (R2-1): the dialog's close, its own way; one that only begins to close (the town
    // screen's fade) is closed all the same.
    let mut dialog = Shut::default();
    assert_eq!(undrawn(&mut dialog, "DIBOXBCK.PCX", 7), Closed::Save);
    assert_eq!(dialog.why, ["not drawn: DIBOXBCK.PCX"]);
    let mut dialog = Shut {
        stays: true,
        ..Shut::default()
    };
    assert_eq!(undrawn(&mut dialog, "DIBOXBCK.PCX", 7), Closed::Return);
}

#[test]
fn a_told_box_s_picture_held_right_tells_what_it_is() {
    // E24 L12 (`choice_frame_popup` 0x4F0B20): over the gift's box its gold's text until the
    // button's release or a left press, no other input taken and the box's own time standing still;
    // beside it, and on a picture that tells nothing, nothing.
    let layout = h3_map_view::layout::AdventureLayout::parse(include_str!(
        "../../../../map/layouts/adventure.toml"
    ))
    .unwrap();
    let font = h3_assets::fnt::Font {
        height: 16,
        y_offset: 0,
        glyphs: Vec::new(),
    };
    let gold = message::Picture {
        def: "resour82.def".to_owned(),
        frame: 6,
        size: [82, 93],
        caption: String::new(),
    };
    let laid = |style, pictures: &[_]| {
        let whose = (0, Bugs::Fixed);
        message::told(&layout.message, (&font, &font), "", style, pictures, whose)
    };
    let message = laid(message::Style::Ok, &[gold.clone(), gold]);
    let text = laid(message::Style::Popup, &[]);
    let frames: Vec<_> = message.frames().map(|(_, [x, y, ..])| (x, y)).collect();
    let fact = Fact::TownLost { ended: false };
    let notice = Notice {
        told: h3_map_view::finds::Told {
            text: String::new(),
            pictures: Vec::new(),
        },
        ms: Some(15_000),
        adds: [0; 7],
        listed: false,
    };
    let event = |event| Input::Event(event, None);
    let mut under = Shut::default();
    let mut over = Over::new(&mut under);
    over.open(&fact, &notice, message, 0);
    over.told = (over.told.take())
        .map(|told| told.with_helps(vec![Some(("gold".to_owned(), text.clone())), None]));
    let press = |over: &mut Over<'_>, at, now| {
        over.input(&event(Event::Pointer(Some(at))), now);
        over.input(&event(Event::Key(Key::RightButton)), now);
        over.popup().cloned()
    };
    assert_eq!(press(&mut over, (0, 0), 1), None);
    assert_eq!(press(&mut over, frames[1], 2), None);
    assert_eq!(press(&mut over, frames[0], 3), Some(text));
    assert!(over.hides_cursor() && over.changed());
    assert_eq!(over.due(), None);
    over.input(&event(Event::Key(Key::Return)), 4);
    over.tick(20_000);
    assert!(over.popup().is_some());
    over.input(&event(Event::KeyUp(Key::RightButton)), 20_001);
    assert!(over.popup().is_none() && !over.hides_cursor());
    assert_eq!(over.due(), Some(15_000));
    press(&mut over, frames[0], 20_002);
    let (down, at) = (true, frames[0]);
    over.input(&event(Event::Click { down, at }), 20_003);
    assert!(over.popup().is_none() && over.message().is_some());
    over.tick(20_004);
    assert!(over.message().is_none());
}

/// A box of an OK alone at (100, 100), its button at (120, 140), 64 by 30.
const BOX: &str = "place = [100, 100]\n[[items]]\nkind = \"button\"\nid = 30722\n\
    def = \"iOKAY.def\"\nat = [20, 40]\nsize = [64, 30]\n";

#[test]
fn a_box_told_over_a_dialog_takes_its_input_and_holds_what_closes_it() {
    // E24 M6 T9 (design-m8 §8.25, `message_box_proc` 0x4F0944): the dialog stands still under it,
    // its releases alone its own; the box closes by its OK or its time; the turn come meanwhile
    // closes the dialog after it.
    let dialog: h3_ui::ui::Dialog = toml::from_str(BOX).unwrap();
    let message = MessageBox {
        dialog,
        shown: h3_ui::ui::Shown::default(),
    };
    let gifts = vec![(6, 500)];
    let fact = Fact::Sent { from: 0, gifts };
    let notice = Notice {
        told: h3_map_view::finds::Told {
            text: String::new(),
            pictures: Vec::new(),
        },
        ms: Some(15_000),
        adds: [0, 0, 0, 0, 0, 0, 500],
        listed: true,
    };
    let event = |event| Input::Event(event, None);
    let press = |down| Event::Click {
        down,
        at: (130, 150),
    };
    let mut under = Shut::default();
    let kept = Rc::clone(&under.kept);
    let mut over = Over::new(&mut under);
    over.input(&event(Event::Key(Key::RightButton)), 1);
    over.tick(1);
    assert!(over.hides_cursor() && !over.boxed() && over.message().is_none());
    over.open(&fact, &notice, message.clone(), 2);
    assert!(over.changed() && over.boxed() && !over.hides_cursor());
    assert_eq!((over.artifact(), over.due()), (None, Some(15_002)));
    assert_eq!(over.message(), Some(&message));
    assert_eq!(over.lines(), [format!("told over it: {fact:?}")]);
    for input in [
        Event::KeyUp(Key::RightButton),
        Event::Key(Key::LeftShift),
        Event::Key(Key::Space),
        Event::Pointer(Some((3, 4))),
        press(true),
    ] {
        over.input(&event(input), 3);
    }
    over.tick(4);
    assert_eq!(over.passed(5), Ok(None));
    assert!(over.message().is_some());
    assert_eq!(over.enlisted(), None);
    over.input(&event(press(false)), 6);
    assert!(over.message().is_none() && !over.boxed());
    let gain = over.enlisted().unwrap();
    assert_eq!((gain.resources, over.enlisted()), (notice.adds, None));
    assert_eq!(over.artifact(), Some(7));
    // Its own time; the turn begun under it closes the dialog once the box is gone.
    over.open(&fact, &notice, message.clone(), 10);
    kept.set(Some("the turn began"));
    over.tick(15_009);
    attend(&mut over, 15_009);
    assert_eq!((over.closed(), over.message()), (None, Some(&message)));
    over.tick(15_010);
    assert!(over.message().is_none());
    attend(&mut over, 15_010);
    assert_eq!(over.closed(), Some(Closed::Save));
    assert_eq!((under.taken, under.why), (2, vec!["the turn began".into()]));
    assert_eq!(under.probe.ticks, [1]);
    let given = [
        Event::Key(Key::RightButton),
        Event::KeyUp(Key::RightButton),
        Event::Key(Key::LeftShift),
        Event::Pointer(Some((3, 4))),
    ];
    assert_eq!(under.probe.inputs, given.map(event));
}

#[test]
fn the_right_button_s_release_clicks_the_ok_of_a_told_box_the_left_one_holds() {
    // R-l12-5 (CLT-Q72 (a)): the OK's own loop ends at either release; the dialog under the box has
    // it as well.
    let message = MessageBox {
        dialog: toml::from_str(BOX).unwrap(),
        shown: h3_ui::ui::Shown::default(),
    };
    let notice = Notice {
        told: h3_map_view::finds::Told {
            text: String::new(),
            pictures: Vec::new(),
        },
        ms: Some(15_000),
        adds: [0; 7],
        listed: false,
    };
    let event = |event| Input::Event(event, None);
    let mut under = Shut::default();
    let mut over = Over::new(&mut under);
    over.open(&Fact::TownLost { ended: false }, &notice, message, 0);
    let (down, at) = (true, (130, 150));
    over.input(&event(Event::Click { down, at }), 1);
    assert!(over.message().is_some());
    over.input(&event(Event::KeyUp(Key::RightButton)), 2);
    assert!(over.message().is_none());
    assert_eq!(under.probe.inputs, [event(Event::KeyUp(Key::RightButton))]);
}
