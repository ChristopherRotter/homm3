//! The system's own dialogs (E22 M4: the questions of a player's first start), which need none of
//! the original's fonts or pictures: a question with buttons ([`message`]), a folder to choose
//! ([`folder`]), and a small window whose bar fills ([`Bar`]). Each works before the game's window is
//! open. Where the system shows none (no display; on Linux no folder dialog without the desktop's
//! portal or `zenity`) the call says so, and the caller asks another way.
//!
//! A question waits for its answer as long as it takes: whether a person is there is the caller's to
//! know ([`shows_nothing`] is one sign that nobody is).

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;

use sdl3_sys::everything::*;

use crate::{failed, int, quit};

/// SDL's video drivers that show nothing to anybody.
const SHOW_NOTHING: [&str; 2] = ["dummy", "offscreen"];

/// How long the wait for a folder sleeps between two looks at the system's messages.
const LOOK: Duration = Duration::from_millis(20);

/// The bar's window, in points.
const BAR: [c_int; 2] = [480, 48];

/// The room around the bar, a part of the window's height.
const RIM: c_int = 4;

/// The window's ground, the bar's way and the bar, as red, green and blue.
const COLOURS: [[u8; 3]; 3] = [[0x20, 0x20, 0x20], [0x48, 0x48, 0x48], [0xc8, 0xa0, 0x40]];

/// The whole of a [`Bar`].
pub const WHOLE: u32 = 1000;

/// Whether the video driver asked for (`SDL_VIDEO_DRIVER`, or `SDL_VIDEODRIVER` as SDL 2 named it)
/// shows nothing: a test's or a script's start.
#[must_use]
pub fn shows_nothing() -> bool {
    // SAFETY: a plain SDL call, which needs no SDL started; the string is SDL's, copied at once.
    let drivers = unsafe {
        let named = SDL_GetHint(SDL_HINT_VIDEO_DRIVER);
        (!named.is_null()).then(|| CStr::from_ptr(named).to_string_lossy().into_owned())
    };
    drivers.is_some_and(|drivers| all_show_nothing(&drivers))
}

/// Whether each of `drivers`, as the variable lists them, shows nothing.
fn all_show_nothing(drivers: &str) -> bool {
    drivers.split(',').all(|driver| {
        SHOW_NOTHING
            .iter()
            .any(|name| driver.trim().eq_ignore_ascii_case(name))
    })
}

fn c_text(text: &str) -> CString {
    CString::new(text.replace('\0', " ")).unwrap_or_default()
}

/// Shows `text` with `buttons` below it, from left to right, in a dialog of the system's; waits for
/// one to be pressed (Enter presses the first): its index, none when the dialog was closed. The
/// caller breaks the lines and keeps a button's word short: Windows gives each the room of about
/// thirteen letters, whatever is in it.
///
/// # Errors
/// The system can show none (no display).
pub fn message(title: &str, text: &str, buttons: &[&str]) -> Result<Option<usize>, String> {
    let (title, text) = (c_text(title), c_text(text));
    let words: Vec<CString> = buttons.iter().map(|word| c_text(word)).collect();
    let buttons: Vec<SDL_MessageBoxButtonData> = (0..)
        .zip(&words)
        .map(|(id, word)| SDL_MessageBoxButtonData {
            flags: if id == 0 {
                SDL_MESSAGEBOX_BUTTON_RETURNKEY_DEFAULT
            } else {
                SDL_MessageBoxButtonFlags::default()
            },
            buttonID: id,
            text: word.as_ptr(),
        })
        .collect();
    let data = SDL_MessageBoxData {
        flags: SDL_MESSAGEBOX_INFORMATION | SDL_MESSAGEBOX_BUTTONS_LEFT_TO_RIGHT,
        window: null_mut(),
        title: title.as_ptr(),
        message: text.as_ptr(),
        numbuttons: c_int::try_from(buttons.len()).unwrap_or(0),
        buttons: buttons.as_ptr(),
        colorScheme: null(),
    };
    let mut pressed = -1;
    // SAFETY: every pointer in `data` is to something that outlives the call; no window and no
    // colours of our own are allowed. SDL needs no start for it.
    if unsafe { SDL_ShowMessageBox(&data, &mut pressed) } {
        Ok(usize::try_from(pressed).ok().filter(|&i| i < words.len()))
    } else {
        Err(failed("SDL_ShowMessageBox"))
    }
}

/// What the folder dialog answers: the folder, none when it was closed, or SDL's error.
type Answer = Result<Option<PathBuf>, String>;

/// Lets the player choose a folder in the system's dialog, `title` over it; none when it was closed.
///
/// # Errors
/// The system can show none.
pub fn folder(title: &str) -> Result<Option<PathBuf>, String> {
    let title = c_text(title);
    let (sender, answer) = channel::<Answer>();
    // Never freed, a few bytes for each dialog: SDL calls back on a thread of its own, and nothing
    // promises here when it is done with this.
    let sender: *mut Sender<Answer> = Box::into_raw(Box::new(sender));
    // SAFETY: the properties are SDL's own copies, destroyed once the call has taken them, as SDL's
    // own functions do; `sender` stays for good. The dialog's messages may come through the main
    // thread's (the desktop's portal), which is this one: pumped until the answer is there.
    unsafe {
        if !SDL_InitSubSystem(SDL_INIT_VIDEO) {
            return Err(failed("SDL_InitSubSystem"));
        }
        let properties = SDL_CreateProperties();
        SDL_SetStringProperty(
            properties,
            SDL_PROP_FILE_DIALOG_TITLE_STRING,
            title.as_ptr(),
        );
        SDL_ShowFileDialogWithProperties(
            SDL_FILEDIALOG_OPENFOLDER,
            Some(chosen),
            sender.cast(),
            properties,
        );
        SDL_DestroyProperties(properties);
        let answer = loop {
            match answer.recv_timeout(LOOK) {
                Ok(answer) => break answer,
                Err(_) => SDL_PumpEvents(),
            }
        };
        // The video alone, never all of SDL (`quit`): the dialog's thread may still be at its end.
        SDL_QuitSubSystem(SDL_INIT_VIDEO);
        answer
    }
}

/// SDL's call with the folder chosen: null for an error, an empty list (or, from `zenity`, an empty
/// name) for a dialog closed.
///
/// # Safety
/// `sender` is [`folder`]'s, `files` null or a list of C strings with a null at its end.
unsafe extern "C" fn chosen(sender: *mut c_void, files: *const *const c_char, _: c_int) {
    // SAFETY: the caller's.
    let (sender, answer) = unsafe {
        let answer = if files.is_null() {
            Err(failed("the system's folder dialog"))
        } else if (*files).is_null() || CStr::from_ptr(*files).is_empty() {
            Ok(None)
        } else {
            Ok(Some(path(CStr::from_ptr(*files))))
        };
        (&*sender.cast::<Sender<Answer>>(), answer)
    };
    // Nobody waits any more: nothing to do about it.
    let _ = sender.send(answer);
}

/// A path as SDL gives it: the system's own bytes on Unix, UTF-8 on Windows.
#[cfg(unix)]
fn path(text: &CStr) -> PathBuf {
    use std::os::unix::ffi::OsStrExt as _;
    std::ffi::OsStr::from_bytes(text.to_bytes()).into()
}

/// A path as SDL gives it: the system's own bytes on Unix, UTF-8 on Windows.
#[cfg(not(unix))]
fn path(text: &CStr) -> PathBuf {
    text.to_string_lossy().into_owned().into()
}

/// A small window with a bar that fills, for work that takes a while before the game's window is
/// there; what it is about stands in its title. Closing it is the player's word to stop.
#[derive(Debug)]
pub struct Bar {
    window: *mut SDL_Window,
}

impl Bar {
    /// Opens the window (SDL's video too), the bar empty.
    ///
    /// # Errors
    /// SDL's error when the video or the window cannot be made.
    pub fn open(title: &str) -> Result<Self, String> {
        let title = c_text(title);
        // SAFETY: plain SDL calls; the window is checked and owned by the `Bar`.
        let bar = unsafe {
            if !SDL_InitSubSystem(SDL_INIT_VIDEO) {
                return Err(failed("SDL_InitSubSystem"));
            }
            let window = SDL_CreateWindow(title.as_ptr(), BAR[0], BAR[1], SDL_WindowFlags(0));
            if window.is_null() {
                let e = failed("SDL_CreateWindow");
                quit(SDL_INIT_VIDEO);
                return Err(e);
            }
            Self { window }
        };
        bar.draw(0);
        Ok(bar)
    }

    /// Shows `done` of [`WHOLE`] under `title`; whether to go on: false once the window was closed.
    pub fn show(&mut self, title: &str, done: u32) -> bool {
        let title = c_text(title);
        let mut open = true;
        // SAFETY: SDL_Event is plain data, SDL fills it; the union's first member is its type; a
        // plain SDL call on the window.
        unsafe {
            SDL_SetWindowTitle(self.window, title.as_ptr());
            let mut event: SDL_Event = std::mem::zeroed();
            while SDL_PollEvent(&mut event) {
                let kind = SDL_EventType(event.r#type);
                open &= kind != SDL_EVENT_QUIT && kind != SDL_EVENT_WINDOW_CLOSE_REQUESTED;
            }
        }
        self.draw(done);
        open
    }

    /// The bar as far as `done`; what cannot be drawn is left out, the title tells it too.
    fn draw(&self, done: u32) {
        // SAFETY: the surface is the window's own, asked for at each drawing as SDL wants it (its
        // size may have changed); the rectangles are cut to it by SDL.
        unsafe {
            let surface = SDL_GetWindowSurface(self.window);
            if surface.is_null() {
                return;
            }
            let (w, h) = ((*surface).w, (*surface).h);
            let rim = h / RIM;
            let way = (w - 2 * rim).max(0);
            let filled = i64::from(way) * i64::from(done.min(WHOLE)) / i64::from(WHOLE);
            let parts = [
                [0, 0, w, h],
                [rim, rim, way, h - 2 * rim],
                [
                    rim,
                    rim,
                    int(u32::try_from(filled).unwrap_or(0)),
                    h - 2 * rim,
                ],
            ];
            for ([x, y, w, h], [r, g, b]) in parts.into_iter().zip(COLOURS) {
                let colour = SDL_MapSurfaceRGB(surface, r, g, b);
                SDL_FillSurfaceRect(surface, &SDL_Rect { x, y, w, h }, colour);
            }
            SDL_UpdateWindowSurface(self.window);
        }
    }
}

impl Drop for Bar {
    fn drop(&mut self) {
        // SAFETY: the window was made by SDL and is freed once (its surface with it); `quit`
        // balances SDL_InitSubSystem.
        unsafe {
            SDL_DestroyWindow(self.window);
            quit(SDL_INIT_VIDEO);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_driver_that_shows_nothing_is_a_sign_of_nobody() {
        for nobody in ["dummy", "offscreen", "Dummy", "dummy,offscreen", " dummy "] {
            assert!(all_show_nothing(nobody), "{nobody}");
        }
        for somebody in ["", "x11", "windows", "x11,dummy", "wayland"] {
            assert!(!all_show_nothing(somebody), "{somebody}");
        }
    }

    #[test]
    fn the_folder_chosen_comes_back_from_any_thread() {
        let (sender, answers) = channel::<Answer>();
        let sender = Box::into_raw(Box::new(sender));
        let name = c"/games/HoMM 3 \xc5\xbd".as_ptr();
        let lists: [&[*const c_char]; 3] = [&[null()], &[c"".as_ptr(), null()], &[name, null()]];
        for list in lists {
            // SAFETY: the sender above, a list with a null at its end.
            unsafe { chosen(sender.cast(), list.as_ptr(), -1) };
        }
        let kept = sender as usize;
        std::thread::scope(|s| {
            // SAFETY: as above, and null for an error.
            s.spawn(move || unsafe { chosen(kept as *mut c_void, null(), -1) });
        });
        assert_eq!(answers.recv(), Ok(Ok(None)));
        assert_eq!(answers.recv(), Ok(Ok(None)));
        let folder = Ok(Some(PathBuf::from("/games/HoMM 3 Ž")));
        assert_eq!(answers.recv(), Ok(folder));
        let failed = answers.recv().unwrap().unwrap_err();
        assert!(failed.starts_with("the system's folder dialog"), "{failed}");
        // SAFETY: made above, nobody else holds it now.
        drop(unsafe { Box::from_raw(sender) });
    }
}
