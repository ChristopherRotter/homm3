//! The client's platform adapter (E17 M2 T5a, ADR-0024): the window, its input and the cursor
//! through SDL 3 (`sdl3-sys`, SDL built from its sources and linked statically), and the audio
//! output (T5b, [`Audio`]; [`load_wav`], SDL's own WAV loader, for the gate). Every SDL call and all of the client's `unsafe` code live here: the pure crates
//! (`h3-assets`, `h3-render`, `h3-view`'s library) never see SDL, and headless rendering, the
//! gates and the reference checks run without it.
//!
//! What the window does (ADR-0024 point 3): it shows a frame of the original's size, widened to
//! 8-bit channels by the caller (`h3_render::screen::Widen`), at the largest integer scale that
//! fits, nearest sampling, centred, black around it; it is high-pixel-density aware. The caller's
//! loop waits for input or its next frame's time ([`Window::wait`]) and presents only when the
//! frame changed. Defaults (*provisional* until M2's review, point 4): vsync off, the game's
//! cursor as the system's hardware colour cursor, scaled with the frame.
//!
//! A window with no display (E27 M5 T1c1, [`Window::headless`]): the same window to its caller,
//! its clock, its waits and their inputs a [`Script`]'s (a capture recipe's steps on the harness's
//! frozen clock), what it shows kept for the script to read; no SDL call is made. Play's loop (the
//! map client's) runs in it as in a window, so the shell's recipes are replayed on into play.
//!
//! Where the user's own files are ([`user_folder`], E22 M4) is asked of SDL too, by programs
//! without a window as well; and the system's own dialogs ([`dialogs`], E22 M4), shown before the
//! window is open.
//!
//! Not covered by the coverage gate (`clients/scripts/check.sh`: an adapter, as `src/bin/`); the
//! viewer's `h3-view window --check` exercises it.

use std::collections::BTreeSet;
use std::ffi::{CStr, CString, c_int};
use std::ptr::{null, null_mut};

use sdl3_sys::everything::*;

pub mod dialogs;

/// What the window shows when it opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The window's title.
    pub title: String,
    /// The frame's width in pixels (the original's screen: 800).
    pub width: u32,
    /// The frame's height in pixels (600).
    pub height: u32,
    /// The window's integer scale; `None`: the largest that fits the display's usable area.
    pub scale: Option<u32>,
    /// Whether presenting waits for the display's refresh.
    pub vsync: bool,
    /// Whether the window starts fullscreen (the desktop's mode, the frame centred).
    pub fullscreen: bool,
}

/// A cursor's image: straight RGBA, 8 bits per channel, row by row, from the top; the hot spot in
/// its pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorImage {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The hot spot's column.
    pub hot_x: u32,
    /// The hot spot's row.
    pub hot_y: u32,
    /// `width × height × 4` bytes.
    pub rgba: Vec<u8>,
}

/// The keys the viewers answer: the battle viewer's own and its panel's hotkeys (E17 M3 T6c-2), the
/// map viewer's table of keys (E24 M2 T4a: the eight direction keys, Control, the function keys).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    /// Escape.
    Escape,
    /// The space bar.
    Space,
    /// The right arrow.
    Right,
    /// The up arrow.
    Up,
    /// The down arrow.
    Down,
    /// Home.
    Home,
    /// A.
    A,
    /// B (E24 M6 T3c1b: the hero screen's Tactics hotkey).
    B,
    /// C.
    C,
    /// D.
    D,
    /// E.
    E,
    /// F.
    F,
    /// H.
    H,
    /// I (E24 L8: the adventure map's scenario information).
    I,
    /// K (E24 M3 T6b1: the adventure map's hotkeys).
    K,
    /// L (E27 M2 T6b1: the main menu's Load Game).
    L,
    /// M.
    M,
    /// N (E27 M2 T6b1: the main menu's New Game).
    N,
    /// O.
    O,
    /// P.
    P,
    /// Q (E24 M3 T6b1).
    Q,
    /// R.
    R,
    /// S.
    S,
    /// T (E17 M6 T2a2a: the battle's key for the acting stack's stats dialog).
    T,
    /// U (E24 M3 T6b1).
    U,
    /// V.
    V,
    /// W.
    W,
    /// Z (E24 M3 T6b1).
    Z,
    /// The left arrow.
    Left,
    /// Enter (E17 M5 T3a: the spell book closes by it).
    Return,
    /// Page Up.
    PageUp,
    /// Page Down.
    PageDown,
    /// End.
    End,
    /// Tab (E27 M2 T7b: the hot seat's ring).
    Tab,
    /// BackSpace (E27 M2 T7b: an edit's).
    BackSpace,
    /// Delete (E27 M2 T7b: an edit's).
    Delete,
    /// The left Control key.
    LeftCtrl,
    /// The right Control key.
    RightCtrl,
    /// The left Shift key (E27 M2 T7b: held with a key, `Shift+`, never bound alone).
    LeftShift,
    /// The right Shift key (E27 M2 T7b).
    RightShift,
    /// F1.
    F1,
    /// F2.
    F2,
    /// F3.
    F3,
    /// F4.
    F4,
    /// F5.
    F5,
    /// F6.
    F6,
    /// F7.
    F7,
    /// F8.
    F8,
    /// F9.
    F9,
    /// F10.
    F10,
    /// F11.
    F11,
    /// F12.
    F12,
    /// The 1 above the letters (E24 M4 T2c: a level-up's left offer, scan code 2).
    Digit1,
    /// The 2 above the letters (E24 M4 T2c: a level-up's right offer, scan code 3).
    Digit2,
    /// The 3 above the letters (E24 M6 T6e: a Hill Fort's third row, scan code 4).
    Digit3,
    /// The 4 above the letters (E24 M6 T6e, T6g: the view of the world's third zoom, scan code 5).
    Digit4,
    /// The 5 above the letters (E24 M6 T6e, scan code 6).
    Digit5,
    /// The 6 above the letters (E24 M6 T6e, scan code 7).
    Digit6,
    /// The 7 above the letters (E24 M6 T6e: a Hill Fort's last row, scan code 8).
    Digit7,
    /// The keypad's 1 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad1,
    /// The keypad's 2 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad2,
    /// The keypad's 3 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad3,
    /// The keypad's 4 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad4,
    /// The keypad's 6 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad6,
    /// The keypad's 7 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad7,
    /// The keypad's 8 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad8,
    /// The keypad's 9 (E24 M2 T4b: in either NumLock state, as SDL 3 names them).
    Keypad9,
    /// The mouse's right button, down and up as a key's (E17 M5 T3b: it gives a spell's aim up),
    /// wherever the mouse is.
    RightButton,
    /// Any other key (E17 M5 T8b2, R5c-5: a key down stops the battle's Auto Combat, whatever
    /// key it is); no table names it ([`Key::ALL`] leaves it out), so it gives no command.
    Other,
    /// Either Alt key (E24's last task, L7's review): a system key (WM_SYSKEYDOWN), which the original's
    /// window procedure queues no message for (0x4F7ED7), so nothing takes it for a key pressed.
    Alt,
}

impl Key {
    /// The key of an SDL keycode, if the viewer answers it.
    fn of(code: SDL_Keycode) -> Option<Self> {
        Some(match code {
            SDLK_ESCAPE => Self::Escape,
            SDLK_SPACE => Self::Space,
            SDLK_RIGHT => Self::Right,
            SDLK_UP => Self::Up,
            SDLK_DOWN => Self::Down,
            SDLK_HOME => Self::Home,
            SDLK_A => Self::A,
            SDLK_B => Self::B,
            SDLK_C => Self::C,
            SDLK_D => Self::D,
            SDLK_E => Self::E,
            SDLK_F => Self::F,
            SDLK_H => Self::H,
            SDLK_I => Self::I,
            SDLK_K => Self::K,
            SDLK_L => Self::L,
            SDLK_M => Self::M,
            SDLK_N => Self::N,
            SDLK_O => Self::O,
            SDLK_P => Self::P,
            SDLK_Q => Self::Q,
            SDLK_R => Self::R,
            SDLK_S => Self::S,
            SDLK_T => Self::T,
            SDLK_U => Self::U,
            SDLK_V => Self::V,
            SDLK_W => Self::W,
            SDLK_Z => Self::Z,
            SDLK_LEFT => Self::Left,
            // The keypad's too: one scan code (28), as the original reads keys (E24 L11).
            SDLK_RETURN | SDLK_KP_ENTER => Self::Return,
            SDLK_PAGEUP => Self::PageUp,
            SDLK_PAGEDOWN => Self::PageDown,
            SDLK_END => Self::End,
            SDLK_TAB => Self::Tab,
            SDLK_BACKSPACE => Self::BackSpace,
            SDLK_DELETE => Self::Delete,
            SDLK_LCTRL => Self::LeftCtrl,
            SDLK_RCTRL => Self::RightCtrl,
            SDLK_LALT | SDLK_RALT => Self::Alt,
            SDLK_LSHIFT => Self::LeftShift,
            SDLK_RSHIFT => Self::RightShift,
            SDLK_F1 => Self::F1,
            SDLK_F2 => Self::F2,
            SDLK_F3 => Self::F3,
            SDLK_F4 => Self::F4,
            SDLK_F5 => Self::F5,
            SDLK_F6 => Self::F6,
            SDLK_F7 => Self::F7,
            SDLK_F8 => Self::F8,
            SDLK_F9 => Self::F9,
            SDLK_F10 => Self::F10,
            SDLK_F11 => Self::F11,
            SDLK_F12 => Self::F12,
            SDLK_1 => Self::Digit1,
            SDLK_2 => Self::Digit2,
            SDLK_3 => Self::Digit3,
            SDLK_4 => Self::Digit4,
            SDLK_5 => Self::Digit5,
            SDLK_6 => Self::Digit6,
            SDLK_7 => Self::Digit7,
            SDLK_KP_1 => Self::Keypad1,
            SDLK_KP_2 => Self::Keypad2,
            SDLK_KP_3 => Self::Keypad3,
            SDLK_KP_4 => Self::Keypad4,
            SDLK_KP_6 => Self::Keypad6,
            SDLK_KP_7 => Self::Keypad7,
            SDLK_KP_8 => Self::Keypad8,
            SDLK_KP_9 => Self::Keypad9,
            _ => return None,
        })
    }

    /// The key's name (the key tables' chords' keys: `S`, `Space`, `F5`, …).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Escape => "Escape",
            Self::Space => "Space",
            Self::Right => "Right",
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Home => "Home",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::H => "H",
            Self::I => "I",
            Self::K => "K",
            Self::L => "L",
            Self::M => "M",
            Self::N => "N",
            Self::O => "O",
            Self::P => "P",
            Self::Q => "Q",
            Self::R => "R",
            Self::S => "S",
            Self::T => "T",
            Self::U => "U",
            Self::V => "V",
            Self::W => "W",
            Self::Z => "Z",
            Self::Left => "Left",
            Self::Return => "Return",
            Self::PageUp => "PageUp",
            Self::PageDown => "PageDown",
            Self::End => "End",
            Self::Tab => "Tab",
            Self::BackSpace => "BackSpace",
            Self::Delete => "Delete",
            Self::LeftCtrl => "LeftCtrl",
            Self::RightCtrl => "RightCtrl",
            Self::LeftShift => "LeftShift",
            Self::RightShift => "RightShift",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F4 => "F4",
            Self::F5 => "F5",
            Self::F6 => "F6",
            Self::F7 => "F7",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
            Self::Digit1 => "1",
            Self::Digit2 => "2",
            Self::Digit3 => "3",
            Self::Digit4 => "4",
            Self::Digit5 => "5",
            Self::Digit6 => "6",
            Self::Digit7 => "7",
            Self::Keypad1 => "Keypad1",
            Self::Keypad2 => "Keypad2",
            Self::Keypad3 => "Keypad3",
            Self::Keypad4 => "Keypad4",
            Self::Keypad6 => "Keypad6",
            Self::Keypad7 => "Keypad7",
            Self::Keypad8 => "Keypad8",
            Self::Keypad9 => "Keypad9",
            Self::RightButton => "RightButton",
            Self::Other => "Other",
            Self::Alt => "Alt",
        }
    }

    /// Every key a table may name, in the enum's order: all but [`Key::Other`].
    pub const ALL: [Self; 68] = [
        Self::Escape,
        Self::Space,
        Self::Right,
        Self::Up,
        Self::Down,
        Self::Home,
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::H,
        Self::I,
        Self::K,
        Self::L,
        Self::M,
        Self::N,
        Self::O,
        Self::P,
        Self::Q,
        Self::R,
        Self::S,
        Self::T,
        Self::U,
        Self::V,
        Self::W,
        Self::Z,
        Self::Left,
        Self::Return,
        Self::PageUp,
        Self::PageDown,
        Self::End,
        Self::Tab,
        Self::BackSpace,
        Self::Delete,
        Self::LeftCtrl,
        Self::RightCtrl,
        Self::LeftShift,
        Self::RightShift,
        Self::F1,
        Self::F2,
        Self::F3,
        Self::F4,
        Self::F5,
        Self::F6,
        Self::F7,
        Self::F8,
        Self::F9,
        Self::F10,
        Self::F11,
        Self::F12,
        Self::Digit1,
        Self::Digit2,
        Self::Digit3,
        Self::Digit4,
        Self::Digit5,
        Self::Digit6,
        Self::Digit7,
        Self::Keypad1,
        Self::Keypad2,
        Self::Keypad3,
        Self::Keypad4,
        Self::Keypad6,
        Self::Keypad7,
        Self::Keypad8,
        Self::Keypad9,
        Self::RightButton,
    ];

    /// The key a name gives ([`Key::name`]'s), if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }
}

/// What happened, as the viewer needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The window was closed.
    Quit,
    /// A key went down (its repeats left out, unless [`Window::set_key_repeats`] lets them in:
    /// then each repeat comes as another `Key` without a `KeyUp` between).
    Key(Key),
    /// A key went up (E17 M3 T6c-2: a hotkey's button is released).
    KeyUp(Key),
    /// The left mouse button went down or up, in the frame's pixels (E17 M3 T6c-2).
    Click {
        /// Down, else up.
        down: bool,
        /// Where.
        at: (i32, i32),
    },
    /// The pointer moved, in the frame's pixels (outside the frame too); `None`: it left the
    /// window.
    Pointer(Option<(i32, i32)>),
    /// The mouse wheel turned by whole notches, away from the user above 0 (E24 M8 T7e; the pointer
    /// where its last event left it).
    Wheel(i32),
    /// The window needs the frame again (exposed, resized, its scale changed).
    Redraw,
}

/// What the window shows, read back before it is presented: the whole output, the frame's place
/// in it and its scale.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadBack {
    /// The output's width in pixels.
    pub width: u32,
    /// The output's height in pixels.
    pub height: u32,
    /// `width × height` pixels, `0x00RRGGBB`, row by row.
    pub pixels: Vec<u32>,
    /// The frame's left edge in the output.
    pub left: u32,
    /// The frame's top edge in the output.
    pub top: u32,
    /// The frame's integer scale.
    pub scale: u32,
}

/// The hardware cursor in use: SDL's cursor and the scaled image it was made from (kept alive
/// while the cursor is).
#[derive(Debug)]
struct Hardware {
    cursor: *mut SDL_Cursor,
    surface: *mut SDL_Surface,
    _pixels: Vec<u8>,
    scale: u32,
}

/// The window, its renderer and the frame's texture. Not `Send`: SDL's video lives on the thread
/// that opened it.
#[derive(Debug)]
pub struct Window {
    window: *mut SDL_Window,
    renderer: *mut SDL_Renderer,
    texture: *mut SDL_Texture,
    width: u32,
    height: u32,
    vsync: bool,
    fullscreen: bool,
    /// The game's cursor as the hardware cursor, if set; `None`: the system's cursor is hidden
    /// over the window (the frame draws the cursor itself).
    cursor: Option<CursorImage>,
    hardware: Option<Hardware>,
    /// Whether a held key's repeats come as keys (E24 M2 T4b).
    repeats: bool,
    /// Whether the window has the keyboard's focus, by SDL's focus events (E24 M2 T6a).
    focused: bool,
    /// The focus's changes during the last [`Window::wait`], in order (E24 M3 T7b1).
    focus_changes: Vec<bool>,
    /// Each event of the last [`Window::wait`]'s keyboard key down with its Shift (E27 M2 T7),
    /// none for every other event.
    scans: Vec<Option<KeyScan>>,
    /// Whether SDL's text input is on (E27 M2 T7b).
    text_input: bool,
    /// The characters the last [`Window::wait`]'s text input typed, each with the number of
    /// events given before it (E27 M2 T7b).
    typed: Vec<(usize, char)>,
    /// No display (E27 M5 T1c1): the script, the clock and the frame shown; every SDL pointer
    /// above null.
    headless: Option<Headless>,
    /// The pointer's last point a wait gave, in the frame's pixels (E27 M5 T2a): a move's or a
    /// button's; none before any and once it left the window ([`Window::pointer`]).
    pointer: Option<(i32, i32)>,
    /// The keys down after the last wait (E24 M6 T8: [`Window::held`]).
    held: BTreeSet<Key>,
    /// The frame shown last on a display (E27 M5 T3b: [`Window::shown`]), black before the
    /// first; a window with no display keeps its own ([`Headless`]).
    shown: Vec<u32>,
    /// When it was shown ([`Window::shown_at`]).
    shown_at: u64,
}

/// A keyboard key down's modifiers as a window reads them (E27 M2 T7, T7b: the shell's key table
/// asks its chord with Shift as held). Its set 1 scan code went at M2's review (the original's US
/// table types by it, which the window's profile never runs: its edits type SDL's text input,
/// [`Window::typed`]; *provisional*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyScan {
    /// Either Shift key is held.
    pub shift: bool,
}

/// What drives a window with no display (E27 M5 T1c1, [`Window::headless`]): its clock and its
/// inputs. Time moves only in a wait: the window's clock stands still between two waits, so the
/// frame a wait is given is what the window shows at its clock (the caller presents a frame due at
/// a moment after the wait that reached it, before it waits again).
pub trait Script {
    /// A wait of at most `timeout_ms` from the window's clock `now` (ns): `shown` the frame shown
    /// last (`width × height` pixels, `0x00RRGGBB`, black before the first), `text_input` whether
    /// the window takes text input (its typed characters are dropped otherwise). What the wait
    /// gave: the clock after it (never before `now`) and the inputs then.
    fn wait(&mut self, now: u64, timeout_ms: u32, shown: &[u32], text_input: bool) -> Waited;

    /// Where the pointer is as the window opens, in the frame's pixels (E27 M5 T2a: a script's
    /// own, as a window shows the mouse where it was before); none: not known until a wait gives
    /// a move or a click ([`Window::pointer`]).
    fn pointer(&self) -> Option<(i32, i32)> {
        None
    }

    /// What the window shows from here on, as its caller names it (E24, the soak: [`Window::tell`]):
    /// a script that plays by itself knows what it looks at. Not listened to by default.
    fn told(&mut self, _what: &str) {}
}

/// What a wait of a window with no display gave ([`Script::wait`]): the window's clock after it
/// (ns), the events with their [`KeyScan`]s (one an event, as [`Window::scans`]) and the characters
/// typed among them (as [`Window::typed`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Waited {
    /// The window's clock after the wait, ns.
    pub now: u64,
    /// The events, in order.
    pub events: Vec<Event>,
    /// Each event's modifiers (a keyboard key down's), as many as `events` (missing ones none).
    pub scans: Vec<Option<KeyScan>>,
    /// The characters typed, each with the number of events before it.
    pub typed: Vec<(usize, char)>,
}

/// A window with no display: its script, its clock and the frame it shows.
struct Headless {
    script: Box<dyn Script>,
    now: u64,
    frame: Vec<u32>,
}

impl std::fmt::Debug for Headless {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Headless")
            .field("now", &self.now)
            .field("frame", &self.frame.len())
            .finish_non_exhaustive()
    }
}

/// The room left for the window's title bar and frame when it is sized to fit, in points.
const DECORATION: i64 = 40;

/// SDL's last error.
fn sdl_error() -> String {
    // SAFETY: SDL_GetError returns a valid, NUL-terminated string (empty if none).
    unsafe { CStr::from_ptr(SDL_GetError()) }
        .to_string_lossy()
        .into_owned()
}

/// `what` failed, with SDL's error.
fn failed(what: &str) -> String {
    format!("{what}: {}", sdl_error())
}

/// A C string from SDL, or `none`.
fn text(p: *const std::ffi::c_char) -> String {
    if p.is_null() {
        "none".into()
    } else {
        // SAFETY: SDL returns NUL-terminated strings it keeps alive.
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}

/// Shuts `subsystem` down (SDL counts each subsystem's starts), and SDL itself once no subsystem
/// is left: the window and the audio start and stop theirs independently.
///
/// # Safety
/// Balances one successful `SDL_InitSubSystem(subsystem)`.
unsafe fn quit(subsystem: SDL_InitFlags) {
    // SAFETY: the caller's.
    unsafe {
        SDL_QuitSubSystem(subsystem);
        if SDL_WasInit(SDL_InitFlags(0)) == SDL_InitFlags(0) {
            SDL_Quit();
        }
    }
}

fn int(v: u32) -> c_int {
    c_int::try_from(v).unwrap_or(c_int::MAX)
}

/// `frame` (`size` pixels) kept over `kept`: whole, or the rectangles `changed` gives (left,
/// top, right, bottom; the last two exclusive), cut to the frame (a window with no display's
/// upload, as the texture's).
fn keep(kept: &mut [u32], frame: &[u32], changed: Option<&[[u32; 4]]>, [w, h]: [u32; 2]) {
    let at = |x: u32, y: u32| usize::try_from(u64::from(y) * u64::from(w) + u64::from(x)).ok();
    match changed {
        None => kept.copy_from_slice(frame),
        Some(rects) => {
            for &[left, top, right, bottom] in rects {
                let right = right.min(w);
                for y in top..bottom.min(h) {
                    if let (Some(a), Some(b)) = (at(left, y), at(right, y))
                        && a < b
                    {
                        kept[a..b].copy_from_slice(&frame[a..b]);
                    }
                }
            }
        }
    }
}

/// The largest integer scale at which `w × h` fits `room_w × room_h`, at least 1.
fn fit(room_w: i64, room_h: i64, w: u32, h: u32) -> u32 {
    let (w, h) = (i64::from(w.max(1)), i64::from(h.max(1)));
    u32::try_from((room_w / w).min(room_h / h).max(1)).unwrap_or(1)
}

impl Window {
    /// Opens the window (SDL's video too), sized to the frame at `config.scale` and centred.
    ///
    /// # Errors
    /// SDL's error when the video, the window, the renderer or the texture cannot be made.
    pub fn open(config: &Config) -> Result<Self, String> {
        let title = CString::new(config.title.replace('\0', " ")).unwrap_or_default();
        let (w, h) = (int(config.width), int(config.height));
        // SAFETY: plain SDL calls; every pointer is checked before use and owned by `Window`.
        unsafe {
            if !SDL_InitSubSystem(SDL_INIT_VIDEO) {
                return Err(failed("SDL_InitSubSystem"));
            }
            let mut flags =
                SDL_WINDOW_HIDDEN | SDL_WINDOW_HIGH_PIXEL_DENSITY | SDL_WINDOW_RESIZABLE;
            if config.fullscreen {
                flags |= SDL_WINDOW_FULLSCREEN;
            }
            let window = SDL_CreateWindow(title.as_ptr(), w, h, flags);
            if window.is_null() {
                let e = failed("SDL_CreateWindow");
                quit(SDL_INIT_VIDEO);
                return Err(e);
            }
            let mut opened = Self {
                window,
                renderer: null_mut(),
                texture: null_mut(),
                width: config.width,
                height: config.height,
                vsync: config.vsync,
                fullscreen: config.fullscreen,
                cursor: None,
                hardware: None,
                repeats: false,
                focused: true,
                focus_changes: Vec::new(),
                scans: Vec::new(),
                text_input: false,
                typed: Vec::new(),
                headless: None,
                pointer: None,
                held: BTreeSet::new(),
                shown: vec![
                    0;
                    usize::try_from(u64::from(config.width) * u64::from(config.height))
                        .unwrap_or(0)
                ],
                shown_at: 0,
            };
            // The window's pixels per point, from its size at one point per frame pixel: the
            // display's usable area in pixels decides the scale (integers only).
            let (mut pw, mut ph) = (0, 0);
            SDL_GetWindowSizeInPixels(window, &mut pw, &mut ph);
            let (pw, ph) = (i64::from(pw.max(1)), i64::from(ph.max(1)));
            let (wi, hi) = (i64::from(w.max(1)), i64::from(h.max(1)));
            let scale = config.scale.unwrap_or_else(|| {
                let mut usable = SDL_Rect {
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                };
                SDL_GetDisplayUsableBounds(SDL_GetDisplayForWindow(window), &mut usable);
                let room_w = i64::from(usable.w) * pw / wi;
                let room_h = (i64::from(usable.h) - DECORATION) * ph / hi;
                fit(room_w, room_h, config.width, config.height)
            });
            let points = |frame: c_int, pixels: i64, per: i64| {
                c_int::try_from(i64::from(frame) * i64::from(scale) * per / pixels).unwrap_or(frame)
            };
            SDL_SetWindowSize(window, points(w, pw, wi), points(h, ph, hi));
            SDL_SetWindowMinimumSize(window, 1, 1);
            SDL_SetWindowPosition(window, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED);
            SDL_HideCursor();
            SDL_ShowWindow(window);
            // Window changes apply asynchronously (X11, Wayland: a window manager's fullscreen):
            // wait for them and take their events, so that the renderer starts at the final size.
            SDL_SyncWindow(window);
            SDL_PumpEvents();

            opened.renderer = SDL_CreateRenderer(window, null());
            if opened.renderer.is_null() {
                return Err(failed("SDL_CreateRenderer"));
            }
            SDL_SetRenderVSync(opened.renderer, c_int::from(config.vsync));
            if !SDL_SetRenderLogicalPresentation(
                opened.renderer,
                w,
                h,
                SDL_LOGICAL_PRESENTATION_INTEGER_SCALE,
            ) {
                return Err(failed("SDL_SetRenderLogicalPresentation"));
            }
            opened.texture = SDL_CreateTexture(
                opened.renderer,
                SDL_PIXELFORMAT_XRGB8888,
                SDL_TEXTUREACCESS_STREAMING,
                w,
                h,
            );
            if opened.texture.is_null() {
                return Err(failed("SDL_CreateTexture"));
            }
            SDL_SetTextureScaleMode(opened.texture, SDL_SCALEMODE_NEAREST);
            Ok(opened)
        }
    }

    /// A window of `width × height` frame pixels with no display (E27 M5 T1c1): its clock starts
    /// at `now` (ns) and moves only in its waits, which `script` answers ([`Script::wait`]); what
    /// it presents is kept whole for the script's next wait (the parts uploaded over the frame
    /// before), read back at scale 1 with nothing around it. It makes no SDL call: the hardware
    /// cursor is refused (the caller draws its cursor into the frame), vsync and fullscreen are
    /// only kept, the focus never moves.
    #[must_use]
    pub fn headless(width: u32, height: u32, now: u64, script: Box<dyn Script>) -> Self {
        let pixels = usize::try_from(u64::from(width) * u64::from(height)).unwrap_or(0);
        let pointer = script.pointer();
        Self {
            window: null_mut(),
            renderer: null_mut(),
            texture: null_mut(),
            width,
            height,
            vsync: false,
            fullscreen: false,
            cursor: None,
            hardware: None,
            repeats: false,
            focused: true,
            focus_changes: Vec::new(),
            scans: Vec::new(),
            text_input: false,
            typed: Vec::new(),
            headless: Some(Headless {
                script,
                now,
                frame: vec![0; pixels],
            }),
            pointer,
            held: BTreeSet::new(),
            shown: Vec::new(),
            shown_at: 0,
        }
    }

    /// Whether the window has no display ([`Window::headless`]).
    #[must_use]
    pub const fn is_headless(&self) -> bool {
        self.headless.is_some()
    }

    /// What the window shows from here on, told a window's with no display's script
    /// ([`Script::told`]); a window on a display has nobody to tell.
    pub fn tell(&mut self, what: &str) {
        if let Some(h) = self.headless.as_mut() {
            h.script.told(what);
        }
    }

    /// Whether a held key's repeats (the system's keyboard rate) come as [`Event::Key`] too: the
    /// map's keys repeat as the original's do (E24 design §3.4); off when the window opens.
    pub fn set_key_repeats(&mut self, on: bool) {
        self.repeats = on;
    }

    /// Whether the window has the keyboard's focus (E24 M2 T6a: the original scrolls the map at
    /// the screen's edges only while it is the active application). True when it opens and until
    /// SDL says the focus left, so a system that sends no focus events (Xvfb without a window
    /// manager) keeps it.
    #[must_use]
    pub fn focused(&self) -> bool {
        self.focused
    }

    /// Brings the window to the front (E24 M8 T10): restored where it is minimised, then raised with
    /// the keyboard's focus, as far as the system lets a program do it (Windows may answer a window
    /// in the background with its task bar button's flash alone, a desktop may ignore it): what came
    /// of it the focus's events tell ([`Window::focus_changes`]), never an error. Nothing for one
    /// that has the focus.
    pub fn raise(&mut self) {
        if self.focused || self.headless.is_some() {
            return;
        }
        // SAFETY: plain SDL calls on the window.
        unsafe {
            if SDL_GetWindowFlags(self.window) & SDL_WINDOW_MINIMIZED != SDL_WindowFlags(0) {
                SDL_RestoreWindow(self.window);
            }
            SDL_RaiseWindow(self.window);
        }
    }

    /// The window's button in the task bar flashing until the window has the focus (`on`), or no
    /// more (E24 M8, MCL-Q186 (b); SDL's `SDL_FlashWindow`: Windows' button, a desktop's mark of a
    /// window that wants its user). Whether the system took it: never an error where it has no such
    /// thing (nothing shows then), nor without a display.
    pub fn flash(&mut self, on: bool) -> bool {
        if self.headless.is_some() {
            return false;
        }
        let operation = if on {
            SDL_FLASH_UNTIL_FOCUSED
        } else {
            SDL_FLASH_CANCEL
        };
        // SAFETY: a plain SDL call on the window.
        unsafe { SDL_FlashWindow(self.window, operation) }
    }

    /// The focus's changes during the last [`Window::wait`], in order (`false` lost, `true`
    /// gained): a loss and a regain in one batch are both here, though [`Window::focused`] then
    /// shows no change (E24 M3 T7's review of the map viewer, F4-8: each WM_ACTIVATEAPP holds and
    /// resumes the original's sound).
    #[must_use]
    pub fn focus_changes(&self) -> &[bool] {
        &self.focus_changes
    }

    /// The last [`Window::wait`]'s events' modifiers (E27 M2 T7), one an event in order: a
    /// keyboard key down's [`KeyScan`] for each [`Event::Key`] it gave (its repeats too when they
    /// come), none for every other event (the right button's [`Key::RightButton`] among them).
    #[must_use]
    pub fn scans(&self) -> &[Option<KeyScan>] {
        &self.scans
    }

    /// Whether the window takes text input (E27 M2 T7b, decision 39: a dialog's edit has the
    /// focus): SDL's text events, what the keys print in the system's layout (Caps Lock, dead keys
    /// and an input method's compositions included), come as [`Window::typed`]; off when the
    /// window opens. A held key's repeats type nothing while [`Window::set_key_repeats`] keeps
    /// them out, as its key downs.
    pub fn set_text_input(&mut self, on: bool) {
        if on == self.text_input {
            return;
        }
        if self.headless.is_some() {
            self.text_input = on;
            return;
        }
        // SAFETY: plain SDL calls on the window.
        let done = unsafe {
            if on {
                SDL_StartTextInput(self.window)
            } else {
                SDL_StopTextInput(self.window)
            }
        };
        if done {
            self.text_input = on;
        }
    }

    /// The characters the last [`Window::wait`]'s text input typed (E27 M2 T7b), in order, each
    /// with the number of the wait's events that came before it (so `(0, c)` came before its
    /// first event): SDL's UTF-8 text, character by character; none with text input off.
    #[must_use]
    pub fn typed(&self) -> &[(usize, char)] {
        &self.typed
    }

    /// The frame shown last (`width × height` pixels, `0x00RRGGBB`; black before the first): what
    /// the window shows, but a hardware cursor (E27 M5 T3b: play's last frame, which the shell
    /// fades out after play's end).
    #[must_use]
    pub fn shown(&self) -> &[u32] {
        self.headless.as_ref().map_or(&self.shown, |h| &h.frame)
    }

    /// When the frame shown last was shown, on [`Window::ticks_ns`]'s clock (0 before the first):
    /// how long play's last frame stood before the shell's first one (E24 M8).
    #[must_use]
    pub fn shown_at(&self) -> u64 {
        self.shown_at
    }

    /// SDL's clock: nanoseconds since SDL started.
    #[must_use]
    pub fn ticks_ns(&self) -> u64 {
        if let Some(h) = &self.headless {
            return h.now;
        }
        // SAFETY: a plain SDL call.
        unsafe { SDL_GetTicksNS() }
    }

    /// Waits up to `timeout_ms` for the first event, then takes every event pending; the ones
    /// the viewer answers, in order (empty after a timeout).
    pub fn wait(&mut self, timeout_ms: u32) -> Vec<Event> {
        let mut events = Vec::new();
        self.focus_changes.clear();
        self.scans.clear();
        self.typed.clear();
        if let Some(h) = self.headless.as_mut() {
            let waited = h.script.wait(h.now, timeout_ms, &h.frame, self.text_input);
            h.now = h.now.max(waited.now);
            self.scans = waited.scans;
            self.scans.resize(waited.events.len(), None);
            if self.text_input {
                self.typed = waited.typed;
            }
            self.follow(&waited.events);
            return waited.events;
        }
        // Whether the last key down was a repeat left out (its text left out too).
        let mut repeat_left_out = false;
        // SAFETY: SDL_Event is plain data; SDL fills it.
        let mut ev: SDL_Event = unsafe { std::mem::zeroed() };
        // SAFETY: as above.
        let mut got = unsafe { SDL_WaitEventTimeout(&mut ev, int(timeout_ms)) };
        while got {
            // SAFETY: the union's member is the one its type names; SDL keeps a text event's
            // string alive until the next poll.
            unsafe {
                match SDL_EventType(ev.r#type) {
                    SDL_EVENT_KEY_DOWN => repeat_left_out = ev.key.repeat && !self.repeats,
                    SDL_EVENT_TEXT_INPUT
                        if self.text_input && !repeat_left_out && !ev.text.text.is_null() =>
                    {
                        let typed = CStr::from_ptr(ev.text.text).to_string_lossy();
                        self.typed.extend(typed.chars().map(|c| (events.len(), c)));
                    }
                    _ => {}
                }
            }
            if let Some(e) = self.translate(&mut ev) {
                // SAFETY: the union's member is the one its type names.
                let scan = unsafe {
                    (SDL_EventType(ev.r#type) == SDL_EVENT_KEY_DOWN).then(|| KeyScan {
                        shift: (ev.key.r#mod & SDL_KMOD_SHIFT) != SDL_Keymod(0),
                    })
                };
                events.push(e);
                self.scans.push(scan);
            }
            // SAFETY: as above.
            got = unsafe { SDL_PollEvent(&mut ev) };
        }
        self.follow(&events);
        events
    }

    /// The pointer's last point, in the frame's pixels (E27 M5 T2a, decision 90: play takes it at
    /// its start, where the original's cursor shows the mouse as the screen before left it): the
    /// last move or button a wait gave (a headless window's script's start before any,
    /// [`Script::pointer`]); none before any and once the pointer left the window.
    #[must_use]
    pub const fn pointer(&self) -> Option<(i32, i32)> {
        self.pointer
    }

    /// The keys down as the waits so far gave their downs and ups, whoever took those (E24 M6 T8):
    /// a loop that lends the window to another brings its own reading of the keys up to date with
    /// them. The right mouse button's among them, as the events give it ([`Key::RightButton`]);
    /// keys with no name of their own are one ([`Key::Other`]).
    #[must_use]
    pub const fn held(&self) -> &BTreeSet<Key> {
        &self.held
    }

    /// The pointer's point and the keys down after `events`.
    fn follow(&mut self, events: &[Event]) {
        for event in events {
            match *event {
                Event::Pointer(at) => self.pointer = at,
                Event::Click { at, .. } => self.pointer = Some(at),
                Event::Key(key) => {
                    self.held.insert(key);
                }
                Event::KeyUp(key) => {
                    self.held.remove(&key);
                }
                _ => {}
            }
        }
    }

    /// An SDL event as the viewer's, if it answers it.
    fn translate(&mut self, ev: &mut SDL_Event) -> Option<Event> {
        // SAFETY: the union's member is the one its type names.
        unsafe {
            let ty = SDL_EventType(ev.r#type);
            match ty {
                SDL_EVENT_QUIT | SDL_EVENT_WINDOW_CLOSE_REQUESTED => Some(Event::Quit),
                SDL_EVENT_KEY_DOWN if self.repeats || !ev.key.repeat => {
                    Some(Event::Key(Key::of(ev.key.key).unwrap_or(Key::Other)))
                }
                SDL_EVENT_KEY_UP => Some(Event::KeyUp(Key::of(ev.key.key).unwrap_or(Key::Other))),
                SDL_EVENT_MOUSE_BUTTON_DOWN | SDL_EVENT_MOUSE_BUTTON_UP
                    if i32::from(ev.button.button) == SDL_BUTTON_LEFT =>
                {
                    SDL_ConvertEventToRenderCoordinates(self.renderer, ev);
                    let (x, y) = (ev.button.x.floor(), ev.button.y.floor());
                    #[allow(clippy::cast_possible_truncation)]
                    Some(Event::Click {
                        down: ty == SDL_EVENT_MOUSE_BUTTON_DOWN,
                        at: (x as i32, y as i32),
                    })
                }
                SDL_EVENT_MOUSE_BUTTON_DOWN | SDL_EVENT_MOUSE_BUTTON_UP
                    if i32::from(ev.button.button) == SDL_BUTTON_RIGHT =>
                {
                    let key = Key::RightButton;
                    Some(if ty == SDL_EVENT_MOUSE_BUTTON_DOWN {
                        Event::Key(key)
                    } else {
                        Event::KeyUp(key)
                    })
                }
                SDL_EVENT_MOUSE_MOTION => {
                    SDL_ConvertEventToRenderCoordinates(self.renderer, ev);
                    // Frame pixels: the converted position's integer part (`floor`, so that
                    // the pixel left of the frame is -1).
                    let (x, y) = (ev.motion.x.floor(), ev.motion.y.floor());
                    #[allow(clippy::cast_possible_truncation)]
                    Some(Event::Pointer(Some((x as i32, y as i32))))
                }
                SDL_EVENT_MOUSE_WHEEL => {
                    let notches = ev.wheel.integer_y;
                    (notches != 0).then_some(Event::Wheel(notches))
                }
                SDL_EVENT_WINDOW_MOUSE_LEAVE => Some(Event::Pointer(None)),
                SDL_EVENT_WINDOW_FOCUS_LOST | SDL_EVENT_WINDOW_FOCUS_GAINED => {
                    self.focused = ty == SDL_EVENT_WINDOW_FOCUS_GAINED;
                    self.focus_changes.push(self.focused);
                    None
                }
                SDL_EVENT_WINDOW_EXPOSED
                | SDL_EVENT_WINDOW_PIXEL_SIZE_CHANGED
                | SDL_EVENT_WINDOW_DISPLAY_SCALE_CHANGED
                | SDL_EVENT_WINDOW_ENTER_FULLSCREEN
                | SDL_EVENT_WINDOW_LEAVE_FULLSCREEN => {
                    self.refresh_cursor();
                    Some(Event::Redraw)
                }
                _ => None,
            }
        }
    }

    /// The frame's integer scale now: the largest at which it fits the window's output.
    #[must_use]
    pub fn scale(&self) -> u32 {
        if self.headless.is_some() {
            return 1;
        }
        let (mut ow, mut oh) = (0, 0);
        // SAFETY: a plain SDL call on the window's renderer.
        unsafe { SDL_GetRenderOutputSize(self.renderer, &mut ow, &mut oh) };
        fit(i64::from(ow), i64::from(oh), self.width, self.height)
    }

    /// Draws `frame` (`width × height` pixels, `0x00RRGGBB`) into the back buffer: the whole
    /// frame uploaded to the texture, or only the rectangles `changed` gives (left, top, right,
    /// bottom; the last two exclusive), the texture holding the rest from the frame before (E24 M3
    /// T2b2).
    fn draw(&mut self, frame: &[u32], changed: Option<&[[u32; 4]]>) -> Result<(), String> {
        let pixels = usize::try_from(u64::from(self.width) * u64::from(self.height)).unwrap_or(0);
        if frame.len() != pixels {
            return Err(format!(
                "a frame of {} pixels, not {} × {}",
                frame.len(),
                self.width,
                self.height
            ));
        }
        if let Some(h) = self.headless.as_mut() {
            keep(&mut h.frame, frame, changed, [self.width, self.height]);
            return Ok(());
        }
        keep(&mut self.shown, frame, changed, [self.width, self.height]);
        let pitch = int(self.width.saturating_mul(4));
        // SAFETY: the texture is `width × height` XRGB8888; `frame` holds that many pixels, and
        // each rectangle is cut to the frame before its first pixel is pointed at.
        unsafe {
            match changed {
                None => {
                    if !SDL_UpdateTexture(self.texture, null(), frame.as_ptr().cast(), pitch) {
                        return Err(failed("SDL_UpdateTexture"));
                    }
                }
                Some(rects) => {
                    for &[left, top, right, bottom] in rects {
                        let (right, bottom) = (right.min(self.width), bottom.min(self.height));
                        if left >= right || top >= bottom {
                            continue;
                        }
                        let rect = SDL_Rect {
                            x: int(left),
                            y: int(top),
                            w: int(right - left),
                            h: int(bottom - top),
                        };
                        let first = usize::try_from(
                            u64::from(top) * u64::from(self.width) + u64::from(left),
                        )
                        .unwrap_or(0);
                        let at = frame.as_ptr().add(first);
                        if !SDL_UpdateTexture(self.texture, &rect, at.cast(), pitch) {
                            return Err(failed("SDL_UpdateTexture"));
                        }
                    }
                }
            }
            SDL_SetRenderDrawColor(self.renderer, 0, 0, 0, 255);
            SDL_RenderClear(self.renderer);
            if !SDL_RenderTexture(self.renderer, self.texture, null(), null()) {
                return Err(failed("SDL_RenderTexture"));
            }
        }
        Ok(())
    }

    /// Shows `frame` (`width × height` pixels, `0x00RRGGBB`).
    ///
    /// # Errors
    /// A frame of another size, or SDL's error.
    pub fn present(&mut self, frame: &[u32]) -> Result<(), String> {
        self.present_part(frame, None)
    }

    /// Shows `frame`, uploading only the rectangles `changed` gives when it gives them (E24 M3
    /// T2b2): the caller vouches that the rest is the frame shown before.
    ///
    /// # Errors
    /// As [`Window::present`].
    pub fn present_part(
        &mut self,
        frame: &[u32],
        changed: Option<&[[u32; 4]]>,
    ) -> Result<(), String> {
        self.draw(frame, changed)?;
        self.present_drawn()
    }

    /// As [`Window::present`], reading the whole output back first (the window's check).
    ///
    /// # Errors
    /// As [`Window::present`], or when the output cannot be read.
    pub fn present_read(&mut self, frame: &[u32]) -> Result<ReadBack, String> {
        self.present_read_part(frame, None)
    }

    /// As [`Window::present_part`], reading the whole output back first (the window's check).
    ///
    /// # Errors
    /// As [`Window::present_read`].
    pub fn present_read_part(
        &mut self,
        frame: &[u32],
        changed: Option<&[[u32; 4]]>,
    ) -> Result<ReadBack, String> {
        self.draw(frame, changed)?;
        let back = self.read_back();
        self.present_drawn()?;
        back
    }

    fn present_drawn(&mut self) -> Result<(), String> {
        self.shown_at = self.ticks_ns();
        if self.headless.is_some() {
            return Ok(());
        }
        // SAFETY: a plain SDL call on the window's renderer.
        if unsafe { SDL_RenderPresent(self.renderer) } {
            Ok(())
        } else {
            Err(failed("SDL_RenderPresent"))
        }
    }

    /// The back buffer as drawn, the whole output (the logical presentation lifted while it is
    /// read, as the T2 spike did).
    fn read_back(&mut self) -> Result<ReadBack, String> {
        if let Some(h) = &self.headless {
            return Ok(ReadBack {
                width: self.width,
                height: self.height,
                pixels: h.frame.clone(),
                left: 0,
                top: 0,
                scale: 1,
            });
        }
        let (w, h) = (int(self.width), int(self.height));
        // SAFETY: SDL allocates the surfaces; they are read within their bounds and destroyed.
        unsafe {
            let mut rect = SDL_FRect {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            };
            SDL_GetRenderLogicalPresentationRect(self.renderer, &mut rect);
            SDL_SetRenderLogicalPresentation(
                self.renderer,
                0,
                0,
                SDL_LOGICAL_PRESENTATION_DISABLED,
            );
            let surface = SDL_RenderReadPixels(self.renderer, null());
            SDL_SetRenderLogicalPresentation(
                self.renderer,
                w,
                h,
                SDL_LOGICAL_PRESENTATION_INTEGER_SCALE,
            );
            if surface.is_null() {
                return Err(failed("SDL_RenderReadPixels"));
            }
            let converted = SDL_ConvertSurface(surface, SDL_PIXELFORMAT_XRGB8888);
            SDL_DestroySurface(surface);
            if converted.is_null() {
                return Err(failed("SDL_ConvertSurface"));
            }
            let (cw, ch) = ((*converted).w.max(0), (*converted).h.max(0));
            let pitch = usize::try_from((*converted).pitch.max(0)).unwrap_or(0);
            let (cw, ch) = (
                usize::try_from(cw).unwrap_or(0),
                usize::try_from(ch).unwrap_or(0),
            );
            let base = (*converted).pixels.cast::<u8>().cast_const();
            let mut pixels = Vec::with_capacity(cw * ch);
            for y in 0..ch {
                let row = std::slice::from_raw_parts(base.add(y * pitch), cw * 4);
                pixels.extend(
                    row.chunks_exact(4)
                        .map(|p| u32::from_le_bytes([p[0], p[1], p[2], 0])),
                );
            }
            SDL_DestroySurface(converted);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let (left, top, width) = (rect.x as u32, rect.y as u32, rect.w as u32);
            Ok(ReadBack {
                width: u32::try_from(cw).unwrap_or(0),
                height: u32::try_from(ch).unwrap_or(0),
                pixels,
                left,
                top,
                scale: width / self.width.max(1),
            })
        }
    }

    /// Whether presenting waits for the display's refresh.
    #[must_use]
    pub fn vsync(&self) -> bool {
        self.vsync
    }

    /// Turns vsync on or off; whether the renderer took it.
    pub fn set_vsync(&mut self, on: bool) -> bool {
        if self.headless.is_some() {
            self.vsync = on;
            return true;
        }
        // SAFETY: a plain SDL call on the window's renderer.
        let taken = unsafe { SDL_SetRenderVSync(self.renderer, c_int::from(on)) };
        if taken {
            self.vsync = on;
        }
        taken
    }

    /// Whether the window is fullscreen.
    #[must_use]
    pub fn fullscreen(&self) -> bool {
        self.fullscreen
    }

    /// Fullscreen (the desktop's mode, the frame centred at its integer scale) or windowed.
    pub fn set_fullscreen(&mut self, on: bool) {
        if self.headless.is_some() {
            self.fullscreen = on;
            return;
        }
        // SAFETY: plain SDL calls on the window.
        if unsafe { SDL_SetWindowFullscreen(self.window, on) } {
            self.fullscreen = on;
            // SAFETY: as above.
            unsafe { SDL_SyncWindow(self.window) };
        }
    }

    /// The game's cursor as the hardware cursor (`Some`), or the system's cursor hidden over the
    /// window (`None`: the frame draws the cursor).
    ///
    /// # Errors
    /// SDL's error when the cursor cannot be made; the system's cursor is hidden then.
    pub fn set_cursor(&mut self, image: Option<CursorImage>) -> Result<(), String> {
        if self.headless.is_some() {
            self.cursor = None;
            return match image {
                Some(_) => Err("no display: no hardware cursor".into()),
                None => Ok(()),
            };
        }
        self.cursor = image;
        self.drop_hardware();
        self.make_cursor()
    }

    /// Whether the hardware cursor is in use.
    #[must_use]
    pub fn hardware_cursor(&self) -> bool {
        self.hardware.is_some()
    }

    /// Whether SDL shows the system's cursor (`SDL_CursorVisible`; E24 M5 T12c, the map-client
    /// lane's: a host's report of its cursor after a battle); a window with no display shows
    /// none.
    #[must_use]
    pub fn cursor_visible(&self) -> bool {
        // SAFETY: a plain SDL call.
        self.headless.is_none() && unsafe { SDL_CursorVisible() }
    }

    /// Whether a hardware cursor is wanted and SDL holds none (E24 M5 T10b): the image last set
    /// could not be made again at a new scale. A cursor hidden (`set_cursor(None)`) is not lost,
    /// nor is one no display can show.
    #[must_use]
    pub fn cursor_lost(&self) -> bool {
        self.cursor.is_some() && self.hardware.is_none()
    }

    /// The hardware cursor again when the frame's scale changed; if SDL cannot make it, the
    /// system's cursor stays hidden and [`Window::hardware_cursor`] says so.
    fn refresh_cursor(&mut self) {
        if self.cursor.is_some()
            && self
                .hardware
                .as_ref()
                .is_none_or(|h| h.scale != self.scale())
        {
            self.drop_hardware();
            let _ = self.make_cursor();
        }
    }

    /// The hardware cursor from the image at the frame's scale, or the system's cursor hidden.
    fn make_cursor(&mut self) -> Result<(), String> {
        let Some(image) = &self.cursor else {
            // SAFETY: a plain SDL call.
            unsafe { SDL_HideCursor() };
            return Ok(());
        };
        let scale = self.scale();
        let s = usize::try_from(scale).unwrap_or(1);
        let (w, h) = (
            usize::try_from(image.width).unwrap_or(0),
            usize::try_from(image.height).unwrap_or(0),
        );
        if image.rgba.len() != w * h * 4 || w == 0 || h == 0 {
            return Err(format!(
                "a cursor of {w} × {h} with {} bytes",
                image.rgba.len()
            ));
        }
        let mut pixels = vec![0u8; w * s * h * s * 4];
        for (y, row) in pixels.chunks_exact_mut(w * s * 4).enumerate() {
            for (x, px) in row.chunks_exact_mut(4).enumerate() {
                let src = ((y / s) * w + x / s) * 4;
                px.copy_from_slice(&image.rgba[src..src + 4]);
            }
        }
        let (hot_x, hot_y) = (
            int(image.hot_x.saturating_mul(scale)),
            int(image.hot_y.saturating_mul(scale)),
        );
        // SAFETY: the surface borrows `pixels`, kept alive with the cursor in `Hardware`.
        unsafe {
            let surface = SDL_CreateSurfaceFrom(
                c_int::try_from(w * s).unwrap_or(0),
                c_int::try_from(h * s).unwrap_or(0),
                SDL_PIXELFORMAT_RGBA32,
                pixels.as_mut_ptr().cast(),
                c_int::try_from(w * s * 4).unwrap_or(0),
            );
            if surface.is_null() {
                SDL_HideCursor();
                return Err(failed("SDL_CreateSurfaceFrom"));
            }
            let cursor = SDL_CreateColorCursor(surface, hot_x, hot_y);
            if cursor.is_null() {
                SDL_DestroySurface(surface);
                SDL_HideCursor();
                return Err(failed("SDL_CreateColorCursor"));
            }
            SDL_SetCursor(cursor);
            SDL_ShowCursor();
            self.hardware = Some(Hardware {
                cursor,
                surface,
                _pixels: pixels,
                scale,
            });
        }
        Ok(())
    }

    /// Lets go of the hardware cursor (the system's default first, so that SDL never holds a
    /// destroyed cursor).
    fn drop_hardware(&mut self) {
        if let Some(h) = self.hardware.take() {
            // SAFETY: the cursor and surface were made by SDL and are freed once.
            unsafe {
                SDL_SetCursor(SDL_GetDefaultCursor());
                SDL_DestroyCursor(h.cursor);
                SDL_DestroySurface(h.surface);
            }
        }
    }

    /// One line on what SDL chose: its version, the video driver, the renderer, the window's
    /// output and the frame's scale, vsync, the cursor.
    #[must_use]
    pub fn describe(&self) -> String {
        if self.headless.is_some() {
            return format!(
                "no display: {} × {} at scale 1, the clock a script's, drawn cursor",
                self.width, self.height
            );
        }
        // SAFETY: plain SDL calls; the strings are SDL's.
        let (version, driver, renderer) = unsafe {
            (
                SDL_GetVersion(),
                text(SDL_GetCurrentVideoDriver()),
                text(SDL_GetRendererName(self.renderer)),
            )
        };
        let (mut ow, mut oh) = (0, 0);
        // SAFETY: a plain SDL call on the window's renderer.
        unsafe { SDL_GetRenderOutputSize(self.renderer, &mut ow, &mut oh) };
        format!(
            "SDL {}.{}.{}, video {driver}, renderer {renderer}, output {ow} × {oh}, scale {}, \
             vsync {}, {} cursor{}",
            version / 1_000_000,
            version / 1000 % 1000,
            version % 1000,
            self.scale(),
            if self.vsync { "on" } else { "off" },
            if self.hardware.is_some() {
                "hardware"
            } else {
                "drawn"
            },
            if self.fullscreen { ", fullscreen" } else { "" },
        )
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        if self.headless.is_some() {
            return;
        }
        self.drop_hardware();
        // SAFETY: each pointer was made by SDL, is freed once, the texture and the renderer
        // before the window; `quit` balances SDL_InitSubSystem.
        unsafe {
            if !self.texture.is_null() {
                SDL_DestroyTexture(self.texture);
            }
            if !self.renderer.is_null() {
                SDL_DestroyRenderer(self.renderer);
            }
            SDL_DestroyWindow(self.window);
            quit(SDL_INIT_VIDEO);
        }
    }
}

/// The audio output (E17 M2 T5b, ADR-0024 point 5): one SDL logical device on the system's
/// default playback device and one SDL audio stream per source, each converting and resampling
/// its 16-bit samples to the device's format; SDL mixes them. A stream's index is its handle. Not
/// `Send`, as [`Window`].
pub struct Audio {
    device: SDL_AudioDeviceID,
    streams: Vec<*mut SDL_AudioStream>,
}

impl std::fmt::Debug for Audio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Audio")
            .field("device", &self.device.0)
            .field(
                "streams",
                &self.streams.iter().filter(|s| !s.is_null()).count(),
            )
            .finish()
    }
}

/// SDL's description of 16-bit samples, `channels` × `rate`.
fn spec(rate: u32, channels: u16) -> SDL_AudioSpec {
    SDL_AudioSpec {
        format: SDL_AUDIO_S16,
        channels: c_int::from(channels),
        freq: int(rate),
    }
}

impl Audio {
    /// Opens the default playback device (SDL's audio too).
    ///
    /// # Errors
    /// SDL's error when the audio or the device cannot be opened (no sound device, say).
    pub fn open() -> Result<Self, String> {
        // SAFETY: plain SDL calls; the device is checked and owned by `Audio`.
        unsafe {
            if !SDL_InitSubSystem(SDL_INIT_AUDIO) {
                return Err(failed("SDL_InitSubSystem(audio)"));
            }
            let device = SDL_OpenAudioDevice(SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK, null());
            if device == SDL_AudioDeviceID(0) {
                let e = failed("SDL_OpenAudioDevice");
                quit(SDL_INIT_AUDIO);
                return Err(e);
            }
            Ok(Self {
                device,
                streams: Vec::new(),
            })
        }
    }

    /// Opens the default playback device of SDL's audio driver `driver` (E17 M7 T4: `dummy`, a
    /// device that plays nothing and takes the samples at their rate, for tests without a sound
    /// device). The driver is SDL's only while no other [`Audio`] is open.
    ///
    /// # Errors
    /// SDL's error when the driver or the device cannot be opened, or a name with a NUL.
    pub fn open_driver(driver: &str) -> Result<Self, String> {
        let name = CString::new(driver).map_err(|e| e.to_string())?;
        // SAFETY: SDL copies the hint's value; the hint is reset once the device is opened.
        unsafe { SDL_SetHint(SDL_HINT_AUDIO_DRIVER, name.as_ptr()) };
        let opened = Self::open();
        // SAFETY: a plain SDL call.
        unsafe { SDL_ResetHint(SDL_HINT_AUDIO_DRIVER) };
        opened
    }

    /// Adds a stream for 16-bit samples of `channels` × `rate`, bound to the device; its index
    /// (a removed stream's, the first free one, since E17 M7 T3c).
    ///
    /// # Errors
    /// SDL's error when the stream cannot be made or bound.
    pub fn add_stream(&mut self, rate: u32, channels: u16) -> Result<usize, String> {
        let spec = spec(rate, channels);
        // SAFETY: plain SDL calls; the stream is checked and owned by `Audio`.
        let stream = unsafe {
            let stream = SDL_CreateAudioStream(&raw const spec, null());
            if stream.is_null() {
                return Err(failed("SDL_CreateAudioStream"));
            }
            if !SDL_BindAudioStream(self.device, stream) {
                let e = failed("SDL_BindAudioStream");
                SDL_DestroyAudioStream(stream);
                return Err(e);
            }
            stream
        };
        if let Some(free) = self.streams.iter().position(|s| s.is_null()) {
            if let Some(slot) = self.streams.get_mut(free) {
                *slot = stream;
            }
            return Ok(free);
        }
        self.streams.push(stream);
        Ok(self.streams.len() - 1)
    }

    /// Removes the stream at `index` (E17 M7 T3c: a battle's own streams on its host's device,
    /// removed when the host takes the device back): what it queued is dropped, and its index is
    /// the next [`Audio::add_stream`]'s. An index that is none is left as it is.
    pub fn remove_stream(&mut self, index: usize) {
        if let Some(slot) = self.streams.get_mut(index)
            && !slot.is_null()
        {
            // SAFETY: a stream of ours, freed once: its slot is nulled.
            unsafe { SDL_DestroyAudioStream(*slot) };
            *slot = null_mut();
        }
    }

    /// The stream at `index` (null for an index that is none: SDL then fails the call).
    fn stream(&self, index: usize) -> *mut SDL_AudioStream {
        self.streams.get(index).copied().unwrap_or(null_mut())
    }

    /// Changes the samples a stream takes from now on (`channels` × `rate`).
    pub fn set_format(&mut self, index: usize, rate: u32, channels: u16) {
        let spec = spec(rate, channels);
        // SAFETY: a stream of ours; SDL copies the spec.
        unsafe { SDL_SetAudioStreamFormat(self.stream(index), &raw const spec, null()) };
    }

    /// Queues `samples` (interleaved) on a stream; with `flush`, the stream's last samples are
    /// made playable at once (a one-shot clip: else the resampler holds them back for what
    /// follows and the stream never empties; design §8).
    ///
    /// # Errors
    /// SDL's error.
    pub fn put(&mut self, index: usize, samples: &[i16], flush: bool) -> Result<(), String> {
        let bytes = c_int::try_from(size_of_val(samples)).unwrap_or(c_int::MAX);
        let stream = self.stream(index);
        // SAFETY: SDL copies `bytes` bytes of the slice before returning.
        unsafe {
            if !SDL_PutAudioStreamData(stream, samples.as_ptr().cast(), bytes) {
                return Err(failed("SDL_PutAudioStreamData"));
            }
            if flush && !SDL_FlushAudioStream(stream) {
                return Err(failed("SDL_FlushAudioStream"));
            }
        }
        Ok(())
    }

    /// Pauses the device (every stream holds where it is) or resumes it.
    pub fn pause(&mut self, on: bool) {
        // SAFETY: our device.
        unsafe {
            if on {
                SDL_PauseAudioDevice(self.device);
            } else {
                SDL_ResumeAudioDevice(self.device);
            }
        }
    }

    /// Holds a stream where it is (unbound from the device: what it has queued waits, E24 M3
    /// T6b3) or lets it play on (bound again). A stream held twice or let go twice is left as it
    /// is.
    pub fn hold(&mut self, index: usize, on: bool) {
        let stream = self.stream(index);
        // SAFETY: a stream of ours and our device.
        unsafe {
            let bound = SDL_GetAudioStreamDevice(stream) == self.device;
            if on && bound {
                SDL_UnbindAudioStream(stream);
            } else if !on && !bound {
                SDL_BindAudioStream(self.device, stream);
            }
        }
    }

    /// Drops what a stream has queued: it falls silent.
    pub fn clear(&mut self, index: usize) {
        // SAFETY: a stream of ours.
        unsafe { SDL_ClearAudioStream(self.stream(index)) };
    }

    /// The samples a stream still has queued (its input's, all channels counted).
    #[must_use]
    pub fn queued(&self, index: usize) -> usize {
        // SAFETY: a stream of ours.
        let bytes = unsafe { SDL_GetAudioStreamQueued(self.stream(index)) };
        usize::try_from(bytes).unwrap_or(0) / 2
    }

    /// A stream's gain, applied as SDL takes its samples (1: as they are).
    pub fn set_gain(&mut self, index: usize, gain: f32) {
        // SAFETY: a stream of ours.
        unsafe { SDL_SetAudioStreamGain(self.stream(index), gain) };
    }

    /// A stream's gain as set last.
    #[must_use]
    pub fn gain(&self, index: usize) -> f32 {
        // SAFETY: a stream of ours.
        unsafe { SDL_GetAudioStreamGain(self.stream(index)) }
    }

    /// The driver and the device's format, for the viewer's report.
    #[must_use]
    pub fn describe(&self) -> String {
        let mut device = SDL_AudioSpec {
            format: SDL_AUDIO_S16,
            channels: 0,
            freq: 0,
        };
        let mut frames: c_int = 0;
        // SAFETY: SDL fills the spec and the frame count.
        let known =
            unsafe { SDL_GetAudioDeviceFormat(self.device, &raw mut device, &raw mut frames) };
        // SAFETY: a plain SDL call.
        let driver = text(unsafe { SDL_GetCurrentAudioDriver() });
        if known {
            format!(
                "audio {driver}: {} Hz, {} channels, {} frames per buffer",
                device.freq, device.channels, frames
            )
        } else {
            format!("audio {driver}: format unknown")
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        // SAFETY: each stream and the device were made by SDL and are freed once, the streams
        // first; `quit` balances SDL_InitSubSystem.
        unsafe {
            for &stream in self.streams.iter().filter(|s| !s.is_null()) {
                SDL_DestroyAudioStream(stream);
            }
            SDL_CloseAudioDevice(self.device);
            quit(SDL_INIT_AUDIO);
        }
    }
}

/// The folder of the user's own that programs named `app` keep their files in (E22 M4, ADR-0024),
/// SDL's choice (`SDL_GetPrefPath`): `%APPDATA%\<app>`, made if it is not there yet. It needs no
/// window and no `SDL_Init`.
///
/// # Errors
/// The system names no such folder, or it cannot be made.
#[cfg(not(unix))]
#[expect(
    clippy::disallowed_methods,
    reason = "it makes the folder it names: h3_battle_client::folder asks where before"
)]
pub fn user_folder(app: &str) -> Result<std::path::PathBuf, String> {
    let app = CString::new(app).map_err(|_| "a NUL in the program's name".to_owned())?;
    // SAFETY: `app` is NUL-terminated and outlives the call, a null organisation is allowed; the
    // string handed back is SDL's own allocation, copied and freed here.
    unsafe {
        let path = SDL_GetPrefPath(null(), app.as_ptr());
        if path.is_null() {
            return Err(failed("SDL_GetPrefPath"));
        }
        let text = CStr::from_ptr(path).to_str().map(str::to_owned);
        SDL_free(path.cast());
        text.map(std::path::PathBuf::from)
            .map_err(|_| "SDL_GetPrefPath: not UTF-8".to_owned())
    }
}

/// The folder of the user's own that programs named `app` keep their files in (E22 M4), there or
/// not: `$XDG_DATA_HOME/<app>`, else `~/.local/share/<app>`, `SDL_GetPrefPath`'s choice. SDL is
/// not asked itself: it takes a relative `$XDG_DATA_HOME` from the working directory, reads before
/// the start of an empty one (3.4.18), and makes the folder before anybody can look at where it is.
/// The specification (freedesktop.org's base directories) takes an empty one as unset and has a
/// relative one ignored.
///
/// # Errors
/// Neither variable names a folder from the root.
#[cfg(unix)]
pub fn user_folder(app: &str) -> Result<std::path::PathBuf, String> {
    data_folder(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"))
        .map(|data| data.join(app))
}

/// The user's data folder by the variables' values.
#[cfg(unix)]
fn data_folder(
    data: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Result<std::path::PathBuf, String> {
    let absolute = |value: Option<std::ffi::OsString>| {
        value
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    absolute(data)
        .or_else(|| absolute(home).map(|home| home.join(".local/share")))
        .ok_or_else(|| "neither HOME nor XDG_DATA_HOME names a folder".to_owned())
}

/// A WAV as SDL's own loader decodes it (`SDL_LoadWAV_IO`; E17 M2 T5b's reference for the
/// pure decoder, `h3_assets::wav`): the rate, the channels and the samples as 16 bits (SDL's
/// 8-bit PCM widened as SDL converts it). `whole` sets the hints `SDL_WAVE_TRUNCATION=dropframe`
/// and `SDL_WAVE_FACT_CHUNK=truncate` (every complete frame, up to the `fact` chunk's count);
/// else SDL's defaults (the last cut block dropped, the `fact` chunk ignored).
///
/// # Errors
/// SDL's error for a file it rejects.
pub fn load_wav(bytes: &[u8], whole: bool) -> Result<(u32, u16, Vec<i16>), String> {
    let hints = [
        (SDL_HINT_WAVE_TRUNCATION, c"dropframe"),
        (SDL_HINT_WAVE_FACT_CHUNK, c"truncate"),
    ];
    let mut spec = SDL_AudioSpec {
        format: SDL_AUDIO_UNKNOWN,
        channels: 0,
        freq: 0,
    };
    let mut buffer: *mut u8 = null_mut();
    let mut length: u32 = 0;
    // SAFETY: SDL reads the slice through a constant memory stream it closes itself, and hands
    // back a buffer of `length` bytes, freed with SDL_free below.
    unsafe {
        for (name, value) in hints {
            if whole {
                SDL_SetHint(name, value.as_ptr());
            } else {
                SDL_ResetHint(name);
            }
        }
        let io = SDL_IOFromConstMem(bytes.as_ptr().cast(), bytes.len());
        if io.is_null() {
            return Err(failed("SDL_IOFromConstMem"));
        }
        if !SDL_LoadWAV_IO(io, true, &raw mut spec, &raw mut buffer, &raw mut length) {
            return Err(failed("SDL_LoadWAV_IO"));
        }
        let raw: &[u8] = if buffer.is_null() {
            &[]
        } else {
            std::slice::from_raw_parts(buffer, usize::try_from(length).unwrap_or(0))
        };
        let samples = if spec.format == SDL_AUDIO_U8 {
            raw.iter().map(|&b| (i16::from(b) - 128) << 8).collect()
        } else {
            raw.as_chunks::<2>()
                .0
                .iter()
                .map(|&pair| i16::from_ne_bytes(pair))
                .collect()
        };
        let format = spec.format;
        SDL_free(buffer.cast());
        if format != SDL_AUDIO_S16 && format != SDL_AUDIO_U8 {
            return Err(format!("SDL_LoadWAV_IO: sample format {:#x}", format.0));
        }
        let rate = u32::try_from(spec.freq).unwrap_or(0);
        let channels = u16::try_from(spec.channels).unwrap_or(0);
        Ok((rate, channels, samples))
    }
}

/// The system's present offset of local time from UTC, in seconds (E27 M4 T4b1: a save's date on
/// the scenario screen's load mode, as the original's `FileTimeToLocalFileTime` converts a file's
/// time by the zone's present bias whatever the file's date; design §38.1): SDL's local date of
/// now (`SDL_GetCurrentTime`, then [`offset_at`]). None when SDL cannot tell.
#[must_use]
pub fn local_offset() -> Option<i32> {
    let mut now: SDL_Time = 0;
    // SAFETY: it writes only the value it is given; it needs no SDL initialised.
    if !unsafe { SDL_GetCurrentTime(&raw mut now) } {
        return None;
    }
    offset_at(now)
}

/// The offset of local time from UTC, in seconds, at the time `seconds` from 1970 UTC (E27 M4
/// T6, CLT-Q166 (b): the client's profile shows a save's date at its own date's offset, a
/// daylight saving time's where it falls): SDL's local date of that time ([`offset_at`]). None
/// when SDL cannot tell (a time past its range).
#[must_use]
pub fn local_offset_at(seconds: i64) -> Option<i32> {
    offset_at(seconds.checked_mul(1_000_000_000)?)
}

/// The local offset at SDL's time `ticks` (nanoseconds from 1970 UTC): `SDL_TimeToDateTime` with
/// its local flag (the C library's `localtime_r` and its `TZ`, Windows' time zone and its rules
/// for that date).
fn offset_at(ticks: SDL_Time) -> Option<i32> {
    let mut date = SDL_DateTime {
        year: 0,
        month: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        nanosecond: 0,
        day_of_week: 0,
        utc_offset: 0,
    };
    // SAFETY: it writes only the value it is given; it needs no SDL initialised.
    if !unsafe { SDL_TimeToDateTime(ticks, &raw mut date, true) } {
        return None;
    }
    Some(date.utc_offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn an_empty_or_relative_data_folder_counts_as_unset() {
        // E22 M4: a relative one lay in the working directory, the unpacked package.
        let at = |data: Option<&str>, home: Option<&str>| {
            data_folder(data.map(Into::into), home.map(Into::into))
        };
        let home = Ok(std::path::PathBuf::from("/home/a/.local/share"));
        for unset in [None, Some(""), Some("rel"), Some("./x"), Some("~/x")] {
            assert_eq!(at(unset, Some("/home/a")), home, "{unset:?}");
            for none in [None, Some(""), Some("a")] {
                assert!(at(unset, none).is_err(), "{unset:?}, {none:?}");
            }
        }
        assert_eq!(at(Some("/data"), None), Ok("/data".into()));
        assert_eq!(at(Some("/data"), Some("/home/a")), Ok("/data".into()));
    }

    #[test]
    fn the_local_offset_is_within_a_day() {
        let offset = local_offset().expect("SDL tells the local offset");
        assert!(offset.abs() < 24 * 3600, "{offset}");
        // E27 M4 T6: at a file's date, within a day too; a time past SDL's range none.
        for seconds in [0, 1_016_336_220, 1_750_000_000] {
            let at = local_offset_at(seconds).expect("SDL tells the offset at a date");
            assert!(at.abs() < 24 * 3600, "{seconds}: {at}");
        }
        assert_eq!(local_offset_at(i64::MAX), None);
    }

    /// What a wait saw: the clock, the timeout, the frame shown, the text input.
    type Seen = std::rc::Rc<std::cell::RefCell<Vec<(u64, u32, Vec<u32>, bool)>>>;

    /// A script that gives each wait's events in turn, moving the clock by the timeout, and keeps
    /// what each wait saw.
    struct Scripted {
        given: Vec<Vec<Event>>,
        seen: Seen,
    }

    /// A script with a pointer at its start (E27 M5 T2a).
    struct Pointed;

    impl Script for Pointed {
        fn wait(&mut self, now: u64, _: u32, _: &[u32], _: bool) -> Waited {
            Waited {
                now,
                events: vec![Event::Key(Key::O)],
                ..Waited::default()
            }
        }

        fn pointer(&self) -> Option<(i32, i32)> {
            Some((7, 8))
        }
    }

    #[test]
    fn a_hidden_cursor_is_not_a_lost_one() {
        // E24 M5 T10b: a battle hid its cursor (a stats popup, a ray) and took that for a hardware
        // cursor lost. Hidden, or refused by a window with no display, none is wanted: not lost.
        let mut win = Window::headless(3, 2, 0, Box::new(Pointed));
        assert!(win.set_cursor(None).is_ok());
        assert!(!win.hardware_cursor());
        assert!(!win.cursor_lost());
        let image = CursorImage {
            width: 1,
            height: 1,
            hot_x: 0,
            hot_y: 0,
            rgba: vec![0; 4],
        };
        assert!(win.set_cursor(Some(image)).is_err());
        assert!(!win.cursor_lost());
    }

    #[test]
    fn the_window_keeps_the_pointers_last_point() {
        // E27 M5 T2a: a script's own start, kept through a wait without a move.
        let mut win = Window::headless(3, 2, 0, Box::new(Pointed));
        assert_eq!(win.pointer(), Some((7, 8)));
        assert_eq!(win.wait(10), vec![Event::Key(Key::O)]);
        assert_eq!(win.pointer(), Some((7, 8)));
        // A move's point, a button's, the window left.
        win.follow(&[Event::Pointer(Some((1, 2))), Event::Key(Key::O)]);
        assert_eq!(win.pointer(), Some((1, 2)));
        win.follow(&[Event::Click {
            down: true,
            at: (3, 4),
        }]);
        assert_eq!(win.pointer(), Some((3, 4)));
        win.follow(&[Event::Pointer(None)]);
        assert_eq!(win.pointer(), None);
    }

    #[test]
    fn the_window_keeps_the_keys_down_whoever_waited_for_them() {
        // E24 M6 T8 (R7-2): a key's down, its repeats and its up; the right button's as a key.
        let mut win = Window::headless(3, 2, 0, Box::new(Pointed));
        assert!(win.held().is_empty());
        win.wait(10);
        win.wait(10);
        assert_eq!(win.held(), &BTreeSet::from([Key::O]));
        win.follow(&[Event::Key(Key::RightButton), Event::KeyUp(Key::O)]);
        assert_eq!(win.held(), &BTreeSet::from([Key::RightButton]));
        win.follow(&[Event::KeyUp(Key::RightButton), Event::KeyUp(Key::A)]);
        assert!(win.held().is_empty());
    }

    impl Script for Scripted {
        fn wait(&mut self, now: u64, timeout_ms: u32, shown: &[u32], text_input: bool) -> Waited {
            self.seen
                .borrow_mut()
                .push((now, timeout_ms, shown.to_vec(), text_input));
            let events = if self.given.is_empty() {
                Vec::new()
            } else {
                self.given.remove(0)
            };
            Waited {
                // A script that goes back in time is held at the window's clock.
                now: if timeout_ms == 7 {
                    0
                } else {
                    now + u64::from(timeout_ms) * 1_000_000
                },
                scans: vec![Some(KeyScan { shift: true })],
                typed: vec![(0, 'x')],
                events,
            }
        }
    }

    #[test]
    fn a_window_with_no_display_runs_on_its_script() {
        let seen: Seen = std::rc::Rc::default();
        let script = Scripted {
            given: vec![
                vec![Event::Key(Key::O), Event::KeyUp(Key::O)],
                vec![Event::Quit],
            ],
            seen: std::rc::Rc::clone(&seen),
        };
        let mut win = Window::headless(3, 2, 5_000_000, Box::new(script));
        assert!(win.is_headless());
        assert_eq!(win.pointer(), None);
        assert_eq!(win.ticks_ns(), 5_000_000);
        assert_eq!(win.scale(), 1);
        assert!(win.describe().starts_with("no display: 3 × 2"));
        // The first wait: the events with their scans (the missing one none), nothing typed with
        // text input off; the clock moved by the script.
        assert_eq!(win.wait(10), vec![Event::Key(Key::O), Event::KeyUp(Key::O)]);
        assert_eq!(win.scans(), &[Some(KeyScan { shift: true }), None]);
        assert!(win.typed().is_empty());
        assert_eq!(win.ticks_ns(), 15_000_000);
        // Presented whole, then a part over it (cut to the frame), read back at scale 1.
        win.present(&[1, 2, 3, 4, 5, 6]).unwrap();
        win.present_part(&[9; 6], Some(&[[1, 1, 9, 9], [2, 0, 1, 2]]))
            .unwrap();
        let back = win.present_read(&[1, 2, 3, 4, 5, 6]).unwrap();
        assert_eq!(back.pixels, vec![1, 2, 3, 4, 5, 6]);
        assert_eq!((back.width, back.height, back.scale), (3, 2, 1));
        let back = win
            .present_read_part(&[7; 6], Some(&[[0, 0, 1, 1]]))
            .unwrap();
        assert_eq!((back.left, back.top), (0, 0));
        assert_eq!(back.pixels, vec![7, 2, 3, 4, 5, 6]);
        // The frame shown last (E27 M5 T3b), kept through a refused present.
        assert!(win.present(&[0; 5]).is_err());
        assert_eq!(win.shown(), &[7, 2, 3, 4, 5, 6]);
        // Text input on: the typed characters come; a script's clock before the window's is not
        // taken.
        win.set_text_input(true);
        win.set_text_input(true);
        assert_eq!(win.wait(7), vec![Event::Quit]);
        assert_eq!(win.typed(), &[(0, 'x')]);
        assert_eq!(win.ticks_ns(), 15_000_000);
        assert!(win.wait(0).is_empty());
        win.set_text_input(false);
        // What each wait saw: the clock, the timeout, the frame shown, the text input.
        let seen = seen.borrow();
        assert_eq!(seen[0], (5_000_000, 10, vec![0; 6], false));
        assert_eq!(seen[1], (15_000_000, 7, vec![7, 2, 3, 4, 5, 6], true));
        assert_eq!(seen.len(), 3);
        // No hardware cursor, the window's settings kept.
        let image = CursorImage {
            width: 1,
            height: 1,
            hot_x: 0,
            hot_y: 0,
            rgba: vec![0; 4],
        };
        assert!(win.set_cursor(Some(image)).is_err());
        assert!(!win.hardware_cursor());
        assert!(win.set_cursor(None).is_ok());
        assert!(win.set_vsync(true) && win.vsync());
        win.set_fullscreen(true);
        assert!(win.fullscreen() && win.focused() && win.focus_changes().is_empty());
        win.set_key_repeats(true);
    }

    #[test]
    fn the_scale_fits() {
        // The original's 800 × 600 on 2560 × 1440 (less a taskbar and the title), 1920 × 1080
        // and 3840 × 2160; at least 1.
        assert_eq!(fit(2560, 1352, 800, 600), 2);
        assert_eq!(fit(1920, 992, 800, 600), 1);
        assert_eq!(fit(3840, 2072, 800, 600), 3);
        assert_eq!(fit(600, 400, 800, 600), 1);
        assert_eq!(fit(0, 0, 0, 0), 1);
    }

    #[test]
    fn every_key_is_found_by_its_name() {
        for (i, key) in Key::ALL.into_iter().enumerate() {
            assert_eq!(Key::from_name(key.name()), Some(key));
            // In the enum's order, each once.
            assert!(Key::ALL[..i].iter().all(|k| *k < key), "{key:?}");
        }
        assert_eq!(Key::from_name("PageUp"), Some(Key::PageUp));
        assert_eq!(Key::from_name("Ctrl"), None);
        assert_eq!(Key::of(SDLK_LCTRL), Some(Key::LeftCtrl));
        assert_eq!(Key::of(SDLK_RALT), Some(Key::Alt));
        // E27 M2 T6b1: the main menu's N and L.
        assert_eq!(Key::of(SDLK_N).map(Key::name), Some("N"));
        assert_eq!(Key::of(SDLK_L).map(Key::name), Some("L"));
        assert_eq!(Key::of(SDLK_F11), Some(Key::F11));
        assert_eq!(Key::of(SDLK_KP_7), Some(Key::Keypad7));
        assert_eq!(Key::from_name("Keypad3"), Some(Key::Keypad3));
        assert_eq!(Key::of(SDLK_KP_5), None);
        // E27 M2 T7b: Tab, BackSpace, Delete and the Shifts.
        assert_eq!(Key::of(SDLK_TAB), Some(Key::Tab));
        assert_eq!(Key::of(SDLK_BACKSPACE).map(Key::name), Some("BackSpace"));
        assert_eq!(Key::of(SDLK_DELETE), Some(Key::Delete));
        assert_eq!(Key::of(SDLK_RSHIFT).map(Key::name), Some("RightShift"));
        assert_eq!(Key::from_name("LeftShift"), Some(Key::LeftShift));
        assert_eq!(Key::of(SDLK_INSERT), None);
        // E24 M4 T2c: the level-up's 1 and 2.
        assert_eq!(Key::of(SDLK_1).map(Key::name), Some("1"));
        assert_eq!(Key::from_name("2"), Some(Key::Digit2));
        // E24 M6 T6e: a Hill Fort's rows' 3 to 7.
        let rows = [SDLK_3, SDLK_4, SDLK_5, SDLK_6, SDLK_7];
        let named = rows.map(|k| Key::of(k).map_or("", Key::name));
        assert_eq!(named, ["3", "4", "5", "6", "7"]);
        // A key no table names (E17 M5 T8b2): after every named one, found by no name.
        assert!(Key::ALL.iter().all(|&k| k < Key::Other));
        assert_eq!(Key::from_name(Key::Other.name()), None);
    }
}
