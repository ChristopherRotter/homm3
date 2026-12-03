//! The hosting's parts that need no window (E27 M5 T1b): the inputs in order, given to the dialog
//! on the frame, the window's close and redraw play's, nothing after the close.

use h3_sdl::Key;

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

    fn closed(&self) -> Option<Closed> {
        self.closes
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
