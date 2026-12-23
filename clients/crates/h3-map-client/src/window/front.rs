//! The game's window when the game calls its player (E24 M8): brought to the front for the waiting
//! viewer attacked (T10, `docs/epics/E24-design-m8.md` §8.57; `network_battle` 0x4ACE76 to
//! 0x4ACE96: `IsIconic`, `ShowWindow` with 9, `SetForegroundWindow`); at the viewer's own turn's
//! start its button in the task bar flashing while it lacks the focus (§8.53, MCL-Q186 (b): the
//! original brings it to the front there too, `network_turn_window` 0x419C80).

use h3_sdl::Window;

/// The window called to the front at the map's `t` for `why`, a line in `lines`: as far as the
/// system lets a window in the background come up ([`Window::raise`]), nothing where it is there.
pub(super) fn call(win: &mut Window, t: u32, why: &str, lines: &mut Vec<String>) {
    let there = win.focused();
    win.raise();
    lines.push(format!(
        "{t} ms: {why}: the window {}",
        if there {
            "in front already"
        } else {
            "called to the front"
        }
    ));
}

/// The window's button in the task bar flashing for the viewer's turn: the turn last looked at by
/// its start's millisecond, and whether it flashes now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Flash {
    turn: Option<u32>,
    on: bool,
}

impl Flash {
    /// What the button does from now, none for no change: the turn begun last at `at`, `own` while
    /// it is the viewer's and runs, the window `focused`. It flashes as the viewer's turn begins
    /// without the focus, once a turn, until the focus comes or the turn is over; a focus lost
    /// later in the turn starts it no more.
    fn next(&mut self, (at, own): (u32, bool), focused: bool) -> Option<bool> {
        let begins = own && self.turn.replace(at) != Some(at);
        let on = own && !focused && (self.on || begins);
        (core::mem::replace(&mut self.on, on) != on).then_some(on)
    }

    /// One pass of the map's loop at its `ms` ([`Flash::next`]), each change a line in `lines`; a
    /// system without such a button changes nothing else.
    pub(super) fn pass(
        &mut self,
        win: &mut Window,
        turn: (u32, bool),
        ms: u32,
        lines: &mut Vec<String>,
    ) {
        if let Some(on) = self.next(turn, win.focused()) {
            let taken = win.flash(on);
            lines.push(format!("{ms} ms: {}", told(on, turn.1, taken)));
        }
    }

    /// The view left: nothing flashes for it any more.
    pub(super) fn stop(&mut self, win: &mut Window) {
        if core::mem::take(&mut self.on) {
            win.flash(false);
        }
    }
}

/// The report's words for the button flashing (`on`) or no more, the turn `own` still, `taken` by
/// the system.
const fn told(on: bool, own: bool, taken: bool) -> &'static str {
    match (on, own, taken) {
        (true, _, true) => "the viewer's turn without the focus: the window's button flashes",
        (true, _, false) => {
            "the viewer's turn without the focus: no button to flash on this system"
        }
        (false, true, _) => "the window has the focus: its button flashes no more",
        (false, false, _) => "the viewer's turn is over: the window's button flashes no more",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_button_flashes_from_a_turn_s_start_without_the_focus_to_the_focus_or_its_end() {
        let mut flash = Flash::default();
        // Another's turn, then the viewer's: once, until the focus; lost again nothing more.
        assert_eq!(flash.next((0, false), false), None);
        assert_eq!(flash.next((100, true), false), Some(true));
        assert_eq!(flash.next((100, true), false), None);
        assert_eq!(flash.next((100, true), true), Some(false));
        assert_eq!(flash.next((100, true), false), None);
        // The next turn begins behind another window and ends there.
        assert_eq!(flash.next((200, false), false), None);
        assert_eq!(flash.next((300, true), false), Some(true));
        assert_eq!(flash.next((300, false), false), Some(false));
        assert_eq!(flash.next((400, false), false), None);
        // One begun in front does not flash, also not once the focus leaves.
        assert_eq!(flash.next((500, true), true), None);
        assert_eq!(flash.next((500, true), false), None);
    }

    #[test]
    fn a_window_without_a_button_to_flash_plays_on() {
        struct Still;
        impl h3_sdl::Script for Still {
            fn wait(&mut self, now: u64, _: u32, _: &[u32], _: bool) -> h3_sdl::Waited {
                h3_sdl::Waited {
                    now,
                    ..h3_sdl::Waited::default()
                }
            }
        }
        let mut win = Window::headless(8, 6, 0, Box::new(Still));
        assert!(!win.flash(true) && !win.flash(false));
        // A window in front: no line. One that flashed: its turn's end told, the view left quiet.
        let (mut flash, mut lines) = (Flash::default(), Vec::new());
        flash.pass(&mut win, (0, true), 5, &mut lines);
        assert!(lines.is_empty());
        flash.on = true;
        flash.pass(&mut win, (0, false), 9, &mut lines);
        assert_eq!(
            lines,
            ["9 ms: the viewer's turn is over: the window's button flashes no more"]
        );
        flash.on = true;
        flash.stop(&mut win);
        assert_eq!(
            flash,
            Flash {
                turn: Some(0),
                on: false
            }
        );
        assert_ne!(told(true, true, true), told(true, true, false));
        assert!(told(false, true, true).contains("focus"));
    }
}
