//! The game's window brought to the front when the game calls its player (E24 M8 T10,
//! `docs/epics/E24-design-m8.md` §8.57): the waiting viewer attacked (`network_battle` 0x4ACE76 to
//! 0x4ACE96: `IsIconic`, `ShowWindow` with 9, `SetForegroundWindow`).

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
