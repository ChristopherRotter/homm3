//! A capture recipe's steps played on the shell's own clock (E27 M2 T4; `clients/capture/
//! h3shell.py drawn`, the runbook's "The shell's screens"): the harness's step words read as
//! `h3shell.py` reads them, and played as its runs pass the original's frozen clock: the time from
//! the first screen (the original's from the game's first read; the main menu shows at 0 ms with
//! `Show Intro` off), an input then [`INPUT_STEP`] (a recipe's `input_step`), `until` and a clip
//! in steps of [`UNTIL_STEP`]. Each shot and each clip's frame is handed to the caller, which
//! draws the shell as it is then ([`Replay::screen`], [`Replay::pointer`], [`Replay::time`]).
//!
//! The start (E27 M2 T5a) plays on the same clock: each step's reading of it runs the start's
//! timing ([`super::start::Start`]), whose ops the caller carries out ([`Replay::ops`]); an input
//! that stops a clip is the start's ([`Start::skip`]); its end shows the main menu, which takes
//! the inputs given during the fade before it (CLT-Q130 (a), [`Start::keeps_input`]).
//!
//! The main menu (E27 M2 T6a) and the game type menus (T6b1) take the inputs as the harness gives
//! them ([`super::menu`]): a `click` is a move there, a press and a release, a `down` or a `right`
//! a move and a press, a `key` its key down and up (xdotool's names as the adapter's: a letter
//! upper-cased, Prior and Next as PageUp and PageDown), through the shell's key table
//! ([`super::keys`]); each menu opens anew as its screen shows, the pointer where it is; with the
//! effects on ([`Replay::with_sound`]) each press's sample is listed as the original's sound
//! manager plays it ([`Replay::samples`]).
//!
//! The Multiplayer dialog's stage 2 under TCP/IP (E24 M8 T7c) is answered as the harness's Wine
//! answers the original (`Replay::network`): the network opens, no session is listed, none opens, a
//! search finds none.
//!
//! What only the harness can do stops the replay ([`Stop`]): a step on the original's memory or
//! its probes (`poke`, `freeze`), a screen name the viewer does not know, a screen not built yet ([`Screen::built`]: nothing on it changes by
//! itself, and its shots would be a stand-in's; its moves are taken, its presses, releases and
//! keys stop the replay). A stub's screen (E27 M2 T6b2: the client's notice, not the original's
//! screen) is one not built here: no menu opens on it. The real-time pauses (`settle`, `wait`)
//! pass no time on the frozen clock.
//!
//! The Multiplayer dialog (E27 M2 T7) opens over the game type menu as it ended and takes the
//! inputs as a menu does; a key is also given as the original reads it (`super::keys::scan`: its
//! edits type by scan code in the original's profile), a typed text a key a character by the US
//! key that types it, Shift held for a capital or a shifted mark (as `xdotool type` types). In
//! the client's profile (E27 M2 T7b) an edit that types takes each character of a typed text as
//! the window's text input gives it, between its key's down and up (`Front::typed`), and a key's
//! command is asked with Shift as `shift+` holds it (`super::keys::command_for`). Its network
//! modes' notice is the client's stub: a replay stops at a shot or a wait under it, and at any
//! input but a move ([`Stop::Stub`]; M2's review: an input fed the notice before); so does the
//! scenario screen's Begin with a random map chosen (E27 M3 T5b: the original generates it), and
//! play's notice after the loading screen's fade with no game to play (E27 M3 T6).
//!
//! A box of the original's over a front (E27 M4 T1b: High Scores' Reset question,
//! [`Front::question`]) takes the harness's `press`, `point` and `until-button`: its button found
//! where the harness's probes find it ([`button_point`]), clicked or pointed at as `click` and
//! `move`; a button that does not show stops the replay ([`Stop::NoButton`]).
//!
//! The load mode (E27 M4 T4b1): `games-time` sets the saves' times the load mode's screen shows
//! at its next opening ([`Step::GamesTime`]); `key-hold` gives the key's presses as the display's
//! auto-repeat gives them in the harness's hold ([`held_presses`]), then its release. Delete's
//! question and the notice with no saves (T4b2) are the original's boxes ([`Front::question`]:
//! `press` finds their buttons); Load starts play as Begin does (the adapter's play at the black
//! since E27 M5 T5a); the saves Delete left are the next opening's (the original reads its
//! folder again).
//!
//! Play (E27 M5 T1c1, decision 87): a game begun ([`Replay::begun`], the scenario screen's choices
//! at its Begin) is the adapter's to play from the loading screen's black on, as the window hands
//! it to play there: every step then stops the replay with [`Stop::Play`], not taken, and the
//! adapter plays it and the rest in play's headless loop on the same clock. An `until` for a
//! screen of play's (a name the shell does not know: `adventure`) during the fade steps the clock
//! to the black first. A load (E27 M5 T5a, decision 82: [`Replay::loaded`], the save the load
//! mode's Load named and the hot seat's names) is the adapter's to play the same way: it loads the
//! save and plays it, or stops under the client's notice where the load changes the save's humans
//! (`CLT-STUB-13`, narrowed). Play's end
//! by a request (E27 M5 T3a: the system options' Load, Main Menu and Quit) is the replay's again
//! ([`Replay::play_ended`]): the shell's menu loop takes it at the adapter's clock and pointer, the
//! steps after it played on the screen it opens.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_render::screen::Screen as Pixels;
use h3_ui::keys::Keys;

use h3_ui::edit::{self, Scan};

use super::keys::{self, Command};
use super::menu::{Did, Front, Menus};
use super::multiplayer::{Ask, Failure, Told};
use super::play::Ending;
use super::samples::{Played, Samples};
use super::scenario::Begun;
use super::start::{Op, Start};
use super::{Built, Ended, Game, PlayEnd, Request, Screen, Shell};
use crate::message::{self, Open};
use h3_ui::ui::Item;

/// The clock's step after each input (h3shell's `INPUT_STEP`: the game draws its cursor at the
/// pointer only on a later tick).
pub const INPUT_STEP: u32 = 100;
/// The clock's step while waiting for a screen, and a clip's default step (`UNTIL_STEP`).
pub const UNTIL_STEP: u32 = 10;
/// How long `until` and `clip-until` wait by default (`UNTIL_LIMIT`).
pub const UNTIL_LIMIT: u32 = 60_000;

/// The harness's machine's address in stage 2's line (E24 M8 T7c; masked in the recipes).
pub const WINE_ADDRESS: &str = "192.0.2.2";

/// A recipe's step (h3shell's `STEPS`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// `until:<screen>[|<screen>...][:<limit>]`: the clock stepped until a screen shows.
    Until {
        /// The screens' names (the harness's probes').
        screens: Vec<String>,
        /// The most milliseconds waited.
        limit: u32,
    },
    /// `check:<screen>`: the screen shows now.
    Check(String),
    /// `step:<ms>[:<by>]`: the clock moved on, `by` at a time.
    Step {
        /// The milliseconds.
        ms: u32,
        /// The step (`ms` when not given or 0).
        by: u32,
    },
    /// An input, then the input step.
    Input(Input),
    /// `shot:<name>`.
    Shot(String),
    /// `clip:<name>:<ms>[:<step>]` or `clip-until:<name>:<screen>[:<step>][:<limit>]`: the
    /// screen kept at each step.
    Clip {
        /// The clip's name.
        name: String,
        /// When it ends.
        end: ClipEnd,
        /// The clock's step.
        step: u32,
    },
    /// A real-time pause (`settle`, `wait`): no time passes on the frozen clock.
    Pause,
    /// `press:<button>[:<k>]` or `point:<button>[:<k>]` (E27 M4 T1b): a box's button found as
    /// the harness's probes find it, clicked or only pointed at, then the input step.
    Button {
        /// The probes' name (`ok`, `cancel`).
        name: String,
        /// The k-th place it shows, from the top left.
        k: usize,
        /// Clicked (`press`), else pointed at.
        press: bool,
    },
    /// `until-button:<button>[:<limit>]` (E27 M4 T1b): the clock stepped until the button shows.
    UntilButton {
        /// The probes' name.
        name: String,
        /// The most milliseconds waited.
        limit: u32,
    },
    /// `games-time:<s>[:<file>]` (E27 M4 T4b1): the saves' files (every one, or the one named)
    /// last written at `time` (seconds from 1970 UTC): the load mode's dates.
    GamesTime {
        /// The time.
        time: i64,
        /// The save's file, none for every one.
        file: Option<String>,
    },
    /// A step only the harness takes (its verb).
    Harness(String),
    /// `over:lost:<x>,<y>` (E27 M5 T6a), `over:won:<x>,<y>:<days>,<base>,<total>,<difficulty>`
    /// (T6b): the recipe's end facts, a step the harness passes over and the viewer's play takes:
    /// the game over as the original's poked state made it (which the engine's game cannot
    /// take), lost or won by the screen's player, the pointer where the last box's OK left it
    /// (play does not show the end's boxes: the map client's), a victory's score as the
    /// original's state gave it. Play's steps from its first poke of the original's state to here
    /// are passed over.
    Over {
        /// How play ended for the screen's player.
        end: PlayEnd,
        /// The pointer at play's end.
        pointer: [i32; 2],
        /// A victory's score (none for a loss).
        won: Option<WonFacts>,
    },
}

/// A won game's end facts (E27 M5 T6b, `over:won`): the score the original's poked state gave,
/// which the engine's game did not play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WonFacts {
    /// The days played.
    pub days: i32,
    /// The base score.
    pub base: i32,
    /// The final score.
    pub total: i32,
    /// The difficulty, 0 Easy to 4 Impossible.
    pub difficulty: u8,
}

/// When a clip ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipEnd {
    /// After so many milliseconds.
    After(u32),
    /// Once a screen shows (kept), at most `limit` milliseconds.
    Shown {
        /// The screens' names.
        screens: Vec<String>,
        /// The most milliseconds.
        limit: u32,
    },
}

/// An input (the harness's mouse and keys).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// `move:<x>,<y>`.
    Move([i32; 2]),
    /// `click:<x>,<y>` (and `click-wait`'s click: its wait is real time).
    Click([i32; 2]),
    /// `down:<x>,<y>`: the left button pressed there and held.
    Down([i32; 2]),
    /// `up`.
    Up,
    /// `right:<x>,<y>`: the right button pressed there and held.
    Right([i32; 2]),
    /// `right-up`.
    RightUp,
    /// `key:<name>` (xdotool's names).
    Key(String),
    /// `key-down:<name>`.
    KeyDown(String),
    /// `key-up:<name>`.
    KeyUp(String),
    /// `type:<text>`.
    Type(String),
    /// `key-hold:<name>:<s>` (E27 M4 T4b1): a key held with the display's auto-repeat, its
    /// presses (the first and each repeat, [`held_presses`]) without a release between, then
    /// its release.
    KeyHold(String, u32),
}

/// The display's auto-repeat while the harness holds a key (`h3shell.py`'s `REPEAT_DELAY` and
/// `REPEAT_RATE`: Xvfb's 660 ms delay, then 25 a second).
pub const REPEAT_DELAY: u32 = 660;
/// The time between two repeats (ms).
pub const REPEAT_EVERY: u32 = 40;

/// The presses of a key held `ms` milliseconds with the display's auto-repeat (E27 M4 T4b1): the
/// first, then a repeat at [`REPEAT_DELAY`] and each [`REPEAT_EVERY`] after, up to the release.
/// The harness holds it in real time, so its count of repeats is the nearest (*provisional*):
/// the recipes hold a key until the list's end, where the count no longer matters.
#[must_use]
pub const fn held_presses(ms: u32) -> u32 {
    if ms < REPEAT_DELAY {
        1
    } else {
        2 + (ms - REPEAT_DELAY) / REPEAT_EVERY
    }
}

/// Seconds as a recipe writes them (`1.5`, `0.3`, `2`) in milliseconds, the digits past the third
/// decimal dropped; none for another text.
fn milliseconds(text: &str) -> Option<u32> {
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(whole) || !(fraction.is_empty() || digits(fraction)) {
        return None;
    }
    let mut ms = whole.parse::<u32>().ok()?.checked_mul(1000)?;
    for (k, b) in fraction.bytes().take(3).enumerate() {
        let place = [100, 10, 1][k];
        ms = ms.checked_add(u32::from(b - b'0') * place)?;
    }
    Some(ms)
}

/// Reads a step as `h3shell.py` does (`<verb>[:<arguments>]`).
///
/// # Errors
/// An unknown verb, or arguments that are not the verb's.
pub fn parse(step: &str) -> Result<Step, String> {
    let (verb, arg) = step.split_once(':').unwrap_or((step, ""));
    let bad = || format!("the step `{step}`: not `{verb}`'s arguments");
    let number = |s: &str| s.parse::<u32>().map_err(|_| bad());
    let point = |s: &str| -> Result<[i32; 2], String> {
        let (x, y) = s.split_once(',').ok_or_else(bad)?;
        Ok([x.parse().map_err(|_| bad())?, y.parse().map_err(|_| bad())?])
    };
    let screens = |s: &str| -> Result<Vec<String>, String> {
        if s.is_empty() {
            return Err(bad());
        }
        Ok(s.split('|').map(String::from).collect())
    };
    let name = |s: &str| -> Result<String, String> {
        if s.is_empty() {
            Err(bad())
        } else {
            Ok(s.to_string())
        }
    };
    let parts: Vec<&str> = arg.split(':').collect();
    let at = |i: usize| parts.get(i).copied().unwrap_or("");
    Ok(match verb {
        "until" => Step::Until {
            screens: screens(at(0))?,
            limit: optional(at(1), UNTIL_LIMIT, number)?,
        },
        "check" => Step::Check(name(arg)?),
        "step" => {
            let ms = number(at(0))?;
            let by = optional(at(1), ms, number)?;
            Step::Step {
                ms,
                by: if by == 0 { ms } else { by },
            }
        }
        "move" => Step::Input(Input::Move(point(arg)?)),
        "click" => Step::Input(Input::Click(point(arg)?)),
        "click-wait" => Step::Input(Input::Click(point(at(0))?)),
        "down" => Step::Input(Input::Down(point(arg)?)),
        "up" => Step::Input(Input::Up),
        "right" => Step::Input(Input::Right(point(arg)?)),
        "right-up" => Step::Input(Input::RightUp),
        "key" => Step::Input(Input::Key(name(arg)?)),
        "key-down" => Step::Input(Input::KeyDown(name(arg)?)),
        "key-up" => Step::Input(Input::KeyUp(name(arg)?)),
        "type" => Step::Input(Input::Type(name(arg)?)),
        "shot" => Step::Shot(name(arg)?),
        "clip" => Step::Clip {
            name: name(at(0))?,
            end: ClipEnd::After(number(at(1))?),
            step: clip_step(at(2), number)?,
        },
        "clip-until" => Step::Clip {
            name: name(at(0))?,
            end: ClipEnd::Shown {
                screens: screens(at(1))?,
                limit: optional(at(3), UNTIL_LIMIT, number)?,
            },
            step: clip_step(at(2), number)?,
        },
        "settle" | "wait" => Step::Pause,
        "press" | "point" => Step::Button {
            name: name(at(0))?,
            k: optional(at(1), 0, number)? as usize,
            press: verb == "press",
        },
        "until-button" => Step::UntilButton {
            name: name(at(0))?,
            limit: optional(at(1), UNTIL_LIMIT, number)?,
        },
        // E27 M4 T4b1: a key held with the display's repeats (`key-hold`, the harness's own
        // since T4a: [`held_presses`]), the saves' times (`games-time`: the load mode's dates).
        "key-hold" => {
            let ms = milliseconds(at(1)).ok_or_else(bad)?;
            Step::Input(Input::KeyHold(name(at(0))?, held_presses(ms)))
        }
        "games-time" => Step::GamesTime {
            time: at(0).parse().map_err(|_| bad())?,
            file: (!at(1).is_empty()).then(|| at(1).to_string()),
        },
        "freeze" | "poke" => Step::Harness(verb.to_string()),
        // E27 M5 T6a: the end facts (the won screen's with its score at T6b).
        "over" => {
            let won = match at(0) {
                "lost" => None,
                "won" => {
                    let facts: Vec<i32> = at(2)
                        .split(',')
                        .map(|n| n.trim().parse().map_err(|_| bad()))
                        .collect::<Result<_, _>>()?;
                    let &[days, base, total, difficulty] = facts.as_slice() else {
                        return Err(bad());
                    };
                    let difficulty = u8::try_from(difficulty)
                        .ok()
                        .filter(|d| *d < 5)
                        .ok_or_else(bad)?;
                    Some(WonFacts {
                        days,
                        base,
                        total,
                        difficulty,
                    })
                }
                _ => return Err(bad()),
            };
            Step::Over {
                end: if won.is_some() {
                    PlayEnd::Won
                } else {
                    PlayEnd::Lost
                },
                pointer: point(at(1))?,
                won,
            }
        }
        _ => return Err(format!("the step `{step}`: an unknown verb")),
    })
}

/// An optional number: `default` when empty.
fn optional(
    s: &str,
    default: u32,
    number: impl Fn(&str) -> Result<u32, String>,
) -> Result<u32, String> {
    if s.is_empty() { Ok(default) } else { number(s) }
}

/// A clip's step: [`UNTIL_STEP`] when empty, never 0 (the clip would not end).
fn clip_step(s: &str, number: impl Fn(&str) -> Result<u32, String>) -> Result<u32, String> {
    match optional(s, UNTIL_STEP, number)? {
        0 => Err(String::from("a clip's step of 0 ms")),
        step => Ok(step),
    }
}

/// Whether `screen` is the one the harness's probes call `name`, `hot_seat` whether the hot seat's
/// names show over the Multiplayer dialog (E27 M2 T7); none for a name the viewer does not know.
#[must_use]
pub fn shown(screen: Screen, hot_seat: bool, name: &str) -> Option<bool> {
    Some(match name {
        "main_menu" => screen == Screen::MainMenu,
        "new_game_menu" => screen == Screen::GameType(Game::New),
        "load_game_menu" => screen == Screen::GameType(Game::Load),
        "multiplayer" => matches!(screen, Screen::Multiplayer(_)) && !hot_seat,
        "hotseat_names" => matches!(screen, Screen::Multiplayer(_)) && hot_seat,
        "scenario_list" => matches!(screen, Screen::Scenario(..)),
        "high_scores" => screen == Screen::HighScores,
        _ => return None,
    })
}

/// A moment the caller draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Take<'a> {
    /// A shot of this name.
    Shot(&'a str),
    /// A clip's frame (the caller keeps it when it changed): the clip's name, and whether it is
    /// the first.
    Clip {
        /// The clip's name.
        name: &'a str,
        /// The clip's first frame.
        first: bool,
    },
}

/// Why a replay stops before its recipe's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// A step only the harness takes (its verb).
    Harness(String),
    /// A screen name the viewer does not know.
    Unknown(String),
    /// The screen on is not built yet: nothing on it changes, nothing is drawn.
    NotBuilt(Screen),
    /// The client's stub's notice shows over the screen (E27 M2 T7: the network modes',
    /// `CLT-STUB-6`): not the original's screen.
    Stub(Screen),
    /// A box's button does not show (E27 M4 T1b: at `press` or `point`, or at the end of
    /// `until-button`'s wait): its probes' name.
    NoButton(String),
    /// Play is due (E27 M5 T1c1): a game begun, the loading screen's fade at its black; the step
    /// not taken, the adapter's to play in play with the rest ([`Replay::begun`]; a save loaded:
    /// [`Replay::loaded`], E27 M5 T5a).
    Play,
    /// None of the screens shows (at the end of the wait, for `until` and `clip-until`).
    NotShown {
        /// The screens' names.
        screens: Vec<String>,
        /// The screen on.
        screen: Screen,
    },
}

/// A recipe's replay: the shell, the time and the pointer, the start's timing and its ops.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replay {
    shell: Shell,
    time: u32,
    pointer: [i32; 2],
    input_step: u32,
    start: Option<Start>,
    ops: Vec<Op>,
    /// Each op's time (E27 M2 T5b1: the sound's start and stop are listed with theirs).
    times: Vec<u32>,
    /// The menus as they open (E27 M2 T6a, T6b1) and the Multiplayer dialog (T7); boxed, as a
    /// replay is moved whole and two scenario screens are large.
    menus: Box<Menus>,
    /// What takes the inputs on the screen as it is, while one is built (opened anew each time
    /// its screen shows).
    front: Option<Front>,
    keys: Keys<Command>,
    /// The press sample's length in ms, with the effects on.
    sample_ms: Option<u32>,
    samples: Samples,
    /// The inputs given during the start's last fade, for the main menu as it opens (CLT-Q130
    /// (a): [`Start::keeps_input`]).
    kept: Vec<Input>,
    /// The original's draws of the scenario screen's background, one an opening in order (E27 M3
    /// T1a: a recipe's `backgrounds`), 0 once they run out.
    backgrounds: alloc::collections::VecDeque<u8>,
    /// The game Begin began (E27 M5 T1c1): its choices, for the adapter's play.
    begun: Option<Begun>,
    /// The save the load mode's Load named (E27 M5 T5a), for the adapter's play.
    loaded: Option<ToLoad>,
    /// A clip under way at the fade's black (E27 M5 T5a): its step goes on in play.
    crossing: bool,
}

/// A save the load mode's Load named (E27 M5 T5a, decision 82), for the adapter to load and play:
/// its file's name in the saves' folder and, for a hot seat's load, the names by the colour each
/// holds (CLT-Q160 (a); none for a single load, CLT-Q170 (a)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToLoad {
    /// The save's file's name.
    pub file: String,
    /// The hot seat's names by colour, red first; none for a single load.
    pub seated: Option<[Option<String>; 8]>,
}

/// What a menu is given, in order (an input of the harness's may be several).
enum Given {
    Moved([i32; 2]),
    Press([i32; 2]),
    Release,
    Right([i32; 2]),
    RightRelease,
    /// A key down: the key table's name, whether Shift is held, and as the original reads it.
    Key(String, bool, Option<Scan>),
    KeyUp(String),
    /// A character the window's text input gives (E27 M2 T7b).
    Typed(char),
}

/// What takes the inputs on `screen` opened at `pointer` when the screen is built whole (none on
/// a stub's: its notice is the client's), `previous` what took them before (the Multiplayer
/// dialog's menu).
fn whole(
    menus: &mut Menus,
    screen: Screen,
    previous: Option<Front>,
    pointer: [i32; 2],
) -> Option<Front> {
    (screen.built() == Built::Whole)
        .then(|| menus.front(screen, previous, pointer))
        .flatten()
}

/// Whether an input stops a start's clip (`video_play_fullscreen`'s and `video_play_framed`'s
/// loops): a key down but F4 ([`super::start::key_skips`], the window's rule too), a left or a
/// right press.
#[must_use]
pub fn skips(input: &Input) -> bool {
    match input {
        Input::Key(name) | Input::KeyDown(name) | Input::KeyHold(name, _) => {
            super::start::key_skips(name)
        }
        Input::Type(text) => !text.is_empty(),
        Input::Click(_) | Input::Down(_) | Input::Right(_) => true,
        Input::Move(_) | Input::Up | Input::RightUp | Input::KeyUp(_) => false,
    }
}

/// Where the harness's `press` and `point` put the pointer on the button `name` of the box `open`
/// (E27 M4 T1b; h3shell's `button`): the middle of its probes' box (`capture/screens.toml`'s
/// `[button.ok]`, 66 × 33, and `[button.cancel]`, 66 × 32, from the top left corner of the
/// button's frame, `Box64x30.pcx`, a pixel up and left of the button), the k-th from the top left
/// (a box has one of each: only the first); none for another name.
#[must_use]
pub fn button_point(open: &Open, name: &str, k: usize) -> Option<[i32; 2]> {
    let (ids, [w, h]): (&[u16], [i32; 2]) = match name {
        "ok" => (&[message::OK, message::YES], [66, 33]),
        "cancel" => (&[message::NO], [66, 32]),
        _ => return None,
    };
    let dialog = &open.message.dialog;
    let [px, py] = dialog.place;
    dialog
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Button(b) if ids.contains(&b.id) => {
                Some([px + b.at[0] - 1 + w / 2, py + b.at[1] - 1 + h / 2])
            }
            _ => None,
        })
        .nth(k)
}

impl Replay {
    /// A replay of `shell` from its first screen at 0 ms, the pointer at `pointer` (where the
    /// harness parks it before the game starts), each input followed by `input_step`; a shell at
    /// the start plays `start`'s clips (started at 0 ms: [`Start::new`] with its ops, given as
    /// `ops`), none ending the start at once; the menus are `menus` as they open (their dialogs
    /// and boxes), their keys the original's.
    #[must_use]
    pub fn new(
        mut shell: Shell,
        pointer: [i32; 2],
        input_step: u32,
        start: Option<(Start, Vec<Op>)>,
        menus: &Menus,
    ) -> Self {
        let (start, ops) = match start {
            Some((start, ops)) if shell.screen() == Screen::Start => (Some(start), ops),
            _ => (None, Vec::new()),
        };
        if shell.screen() == Screen::Start && start.as_ref().is_none_or(Start::ended) {
            let _ = shell.end(Ended::Start);
        }
        let times = vec![0; ops.len()];
        let mut menus = Box::new(menus.clone());
        let front = whole(&mut menus, shell.screen(), None, pointer);
        Self {
            shell,
            time: 0,
            pointer,
            input_step,
            start,
            ops,
            times,
            front,
            menus,
            keys: Keys::original(),
            sample_ms: None,
            samples: Samples::default(),
            kept: Vec::new(),
            backgrounds: alloc::collections::VecDeque::new(),
            begun: None,
            loaded: None,
            crossing: false,
        }
    }

    /// The game Begin began (E27 M5 T1c1): the scenario screen's choices at its Begin, kept for
    /// the adapter's play ([`Stop::Play`]) while its loading screen shows; none otherwise (a
    /// load's too).
    #[must_use]
    pub const fn begun(&self) -> Option<&Begun> {
        self.begun.as_ref()
    }

    /// The save the load mode's Load named (E27 M5 T5a), kept for the adapter's play
    /// ([`Stop::Play`]) while its loading screen shows; none otherwise.
    #[must_use]
    pub const fn loaded(&self) -> Option<&ToLoad> {
        self.loaded.as_ref()
    }

    /// Whether play became due during a clip until a screen of play's (E27 M5 T5a): the adapter
    /// plays the clip's step on in play as going on (its first frame there checked, as the
    /// original's check after the step that reached the black), not begun anew.
    #[must_use]
    pub const fn crossing(&self) -> bool {
        self.crossing
    }

    /// Whether the loading screen of a game begun or a save loaded shows (its bar, its fade, its
    /// black): the game is kept only while it shows.
    const fn to_play(&self) -> bool {
        self.begun.is_some() || self.loaded.is_some()
    }

    /// Whether play is due: a game begun or loaded at the loading screen's black ([`Stop::Play`]).
    fn playing(&self) -> bool {
        self.to_play() && self.noticing()
    }

    /// The replay with the original's draws of the scenario screen's background (E27 M3 T1a:
    /// `gamselb<n>.pcx`, one an opening in order; 0 once they run out).
    #[must_use]
    pub fn with_backgrounds(mut self, backgrounds: &[u8]) -> Self {
        self.backgrounds = backgrounds.iter().copied().collect();
        self
    }

    /// The saves as the load mode lists them, with the times the recipe's `games-time` gave them
    /// (E27 M5 T4a: Save's screen in play lists them so).
    #[must_use]
    pub fn saves(&self) -> &[super::scenario::Entry] {
        self.menus.load.entries()
    }

    /// The load mode's kept save's file (E27 M5 T4b: `scenario_last_save`, which Save's screen in
    /// play shares).
    #[must_use]
    pub fn kept_save(&self) -> &str {
        self.menus.load.kept()
    }

    /// The load mode's kept save set to `file` (E27 M5 T4b: what Save's screens in play left).
    pub fn keep_save(&mut self, file: &str) {
        self.menus.load.keep_save(file);
    }

    /// The load mode's saves listed anew (E27 M5 T7, B6; *provisional*, the agent's name: the
    /// adapter's, the run's folder read again after play, whose Save may have written one, with
    /// the times the recipe gave; the original reads its folder at each opening), shown from its
    /// next opening.
    pub fn list_saves(&mut self, entries: Vec<super::scenario::Entry>) {
        self.menus.load.set_entries(entries);
    }

    /// The save the load mode's Delete deleted since the last time it was taken (E27 M5 T7, B6;
    /// *provisional*, the agent's name: the adapter deletes its file from the run's folder, as the
    /// window does), none on another screen.
    pub fn take_deleted(&mut self) -> Option<String> {
        match &mut self.front {
            Some(Front::Scenario(s)) => s.take_deleted(),
            _ => None,
        }
    }

    /// The original's draws of the scenario screen's background not taken yet, in order (E27 M5
    /// T4a: Save's screen in play takes the next).
    #[must_use]
    pub fn backgrounds(&self) -> Vec<u8> {
        self.backgrounds.iter().copied().collect()
    }

    /// A scenario screen just opened takes the next draw of its background (0 once they run out).
    fn draw_background(&mut self) {
        if let Some(Front::Scenario(s)) = &mut self.front {
            let n = self.backgrounds.pop_front().unwrap_or(0);
            **s = s.as_ref().clone().with_background(n);
        }
    }

    /// The replay with the effects on: each press's sample (`button.wav`, `ms` long) listed.
    #[must_use]
    pub fn with_sound(mut self, ms: u32) -> Self {
        self.sample_ms = Some(ms);
        self
    }

    /// What takes the inputs on the screen as it is (a menu, the Multiplayer dialog), while one
    /// shows.
    #[must_use]
    pub const fn front(&self) -> Option<&Front> {
        self.front.as_ref()
    }

    /// The menu on the screen as it is, while one shows.
    #[must_use]
    pub fn menu(&self) -> Option<&super::menu::Menu> {
        match &self.front {
            Some(Front::Menu(m)) => Some(m.as_ref()),
            _ => None,
        }
    }

    /// The samples started so far, with the effects on.
    #[must_use]
    pub fn samples(&self) -> &[Played] {
        self.samples.played()
    }

    /// The start's ops so far, in order (the caller carries out those it has not yet).
    #[must_use]
    pub fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// When each of [`Replay::ops`] happened.
    #[must_use]
    pub fn op_times(&self) -> &[u32] {
        &self.times
    }

    /// The start's timing, while the start plays.
    #[must_use]
    pub const fn start(&self) -> Option<&Start> {
        self.start.as_ref()
    }

    /// The milliseconds since the first screen.
    #[must_use]
    pub const fn time(&self) -> u32 {
        self.time
    }

    /// The pointer.
    #[must_use]
    pub const fn pointer(&self) -> [i32; 2] {
        self.pointer
    }

    /// The screen on.
    #[must_use]
    pub const fn screen(&self) -> Screen {
        self.shell.screen()
    }

    /// Play's end taken (E27 M5 T3a, T3b, T6a): the adapter's play ended with `end` (a request
    /// of the system options, Load, Main Menu, Quit or Restart, design §4.3; or the game lost by
    /// the screen's player, §5.3) at its clock `at` (ms), its last frame `picture`; the replay's
    /// clock is `time` (ms; never before the replay's), the pointer at `pointer`. The screen fades
    /// out from `at` ([`Ending`]: the arrow play left in `bugs`' original profile), then the replay
    /// goes on on the screen the shell's menu loop takes the end to at the black (Load Game's
    /// menu, the main menu, the end, the restart's loading screen with the game begun kept, the
    /// lost screen).
    pub fn play_ended(
        &mut self,
        end: PlayEnd,
        (picture, bugs): (Pixels, Bugs),
        [at, time]: [u32; 2],
        pointer: [i32; 2],
    ) {
        let hovers = self.front.as_ref().map(Front::hovers).unwrap_or_default();
        let ended = Ended::Play(end);
        let mut ending = Ending::new(picture, ended, at.max(self.time), hovers, bugs);
        self.crossing = false;
        self.time = self.time.max(time);
        self.pointer = pointer;
        // One reading steps the fade once at most: its black comes at a later step.
        let _ = ending.clock(self.time);
        self.front = Some(Front::Ending(Box::new(ending)));
    }

    /// The victory the won screen shows once play's end fades to it (E27 M5 T6b: the recipe's
    /// end facts, `over:won`; the menus' won screen's, [`super::won::Won::with_victory`]).
    pub fn won_by(&mut self, victory: super::won::Victory) {
        self.menus.won = self.menus.won.clone().with_victory(victory);
    }

    /// Plays `step`, handing each moment to draw to `take` with the replay as it is then.
    /// `Ok(Some(stop))`: the recipe cannot go on in the viewer.
    ///
    /// # Errors
    /// `take`'s.
    pub fn play(
        &mut self,
        step: &Step,
        take: &mut dyn FnMut(&Self, Take<'_>) -> Result<(), String>,
    ) -> Result<Option<Stop>, String> {
        if self.playing() {
            return Ok(Some(Stop::Play));
        }
        match step {
            Step::Until { screens, limit } => Ok(self.until(screens, *limit)),
            Step::Check(name) => Ok(self.known(core::slice::from_ref(name)).or_else(|| {
                (shown(self.screen(), self.hot_seat(), name) != Some(true)).then(|| {
                    Stop::NotShown {
                        screens: alloc::vec![name.clone()],
                        screen: self.screen(),
                    }
                })
            })),
            Step::Step { ms, by } => {
                let mut left = *ms;
                while left > 0 {
                    self.tick(left.min(*by));
                    left = left.saturating_sub(*by);
                }
                Ok(None)
            }
            Step::Input(input) if self.screen() == Screen::Start => {
                if let Input::Move(at) = input {
                    self.pointer = *at;
                } else if self.start.as_ref().is_some_and(Start::keeps_input) {
                    self.kept.push(input.clone());
                } else if skips(input) {
                    let (time, ops) = (self.time, &mut self.ops);
                    self.start
                        .iter_mut()
                        .for_each(|start| start.skip(time, ops));
                    self.times.resize(self.ops.len(), time);
                    self.ended();
                }
                self.tick(self.input_step);
                Ok(None)
            }
            // The network modes' notice is the client's (M2's review of E27): as on a stub's
            // screen, the pointer moves under it; any other input is not the original's.
            Step::Input(input) if self.noticing() => match input {
                Input::Move(at) => {
                    self.pointer = *at;
                    self.tick(self.input_step);
                    Ok(None)
                }
                _ => Ok(Some(Stop::Stub(self.screen()))),
            },
            Step::Input(input) if self.front.is_some() => {
                self.on_menu(input);
                self.tick(self.input_step);
                Ok(None)
            }
            // A screen not built yet: the pointer moves over it; its presses, releases and keys
            // are its task's.
            Step::Input(Input::Move(at)) => {
                self.pointer = *at;
                self.tick(self.input_step);
                Ok(None)
            }
            Step::Input(_) => Ok(Some(Stop::NotBuilt(self.screen()))),
            Step::Shot(name) => {
                if let Some(stop) = self.unbuilt() {
                    return Ok(Some(stop));
                }
                take(self, Take::Shot(name))?;
                Ok(None)
            }
            Step::Clip { name, end, step } => self.clip(name, end, *step, take),
            Step::Pause => Ok(None),
            Step::Button { name, k, press } => match self.button(name, *k) {
                Some(at) if *press => self.play(&Step::Input(Input::Click(at)), take),
                Some(at) => self.play(&Step::Input(Input::Move(at)), take),
                None => Ok(Some(Stop::NoButton(name.clone()))),
            },
            Step::UntilButton { name, limit } => {
                for _ in 0..limit / UNTIL_STEP {
                    if self.button(name, 0).is_some() {
                        return Ok(None);
                    }
                    self.tick(UNTIL_STEP);
                }
                Ok(Some(Stop::NoButton(name.clone())))
            }
            Step::GamesTime { time, file } => {
                self.menus.load.set_time(file.as_deref(), *time);
                Ok(None)
            }
            Step::Harness(verb) => Ok(Some(Stop::Harness(verb.clone()))),
            // Play's own (E27 M5 T6a): out of play the harness's alone.
            Step::Over { .. } => Ok(Some(Stop::Harness(String::from("over")))),
        }
    }

    /// Where the harness's `press` and `point` find the button `name` of the box over the front
    /// ([`button_point`]), while one shows.
    fn button(&self, name: &str, k: usize) -> Option<[i32; 2]> {
        self.front
            .as_ref()
            .and_then(Front::question)
            .and_then(|open| button_point(open, name, k))
    }

    /// The clock moved on: the start's reading of it.
    fn tick(&mut self, ms: u32) {
        self.time = self.time.saturating_add(ms);
        // The credits end by the clock (E27 M4 T2).
        if let Some(ended) = self.front.as_mut().and_then(|f| f.clock(self.time).ended) {
            self.end(ended);
            // The lost screen opens at the reading of the end fade's black (E27 M5 T6a), the won
            // screen too (E27 M5 T6b: its score screen shown there, `end-conquest`'s `score`).
            match self.front.as_mut() {
                Some(Front::Lost(lost)) => {
                    let _ = lost.clock(self.time);
                }
                Some(Front::Won(won)) => {
                    let _ = won.clock(self.time);
                }
                _ => {}
            }
        }
        if let Some(start) = self.start.as_mut() {
            start.read(self.time, &mut self.ops);
        }
        self.times.resize(self.ops.len(), self.time);
        self.ended();
    }

    /// The start's end taken: the main menu, given the inputs its last fade kept, in order
    /// (CLT-Q130 (a); *provisional*: those that reach a screen without a menu are dropped).
    fn ended(&mut self) {
        if self.start.as_ref().is_some_and(Start::ended) {
            self.start = None;
            self.end(Ended::Start);
            // With no menu on (none after the start today) `on_menu` gives nothing.
            for input in core::mem::take(&mut self.kept) {
                self.on_menu(&input);
            }
        }
    }

    /// The screen on ended with `ended` (never refused here: a menu's endings are its screen's);
    /// the next screen's menu or dialog opened anew, none for another screen.
    fn end(&mut self, ended: Ended) {
        let _ = self.shell.end(ended);
        let previous = self.front.take();
        // The game Begin began (E27 M5 T1c1), for the adapter's play: kept while its loading
        // screen shows, the next screen's end letting it go.
        self.begun = match (ended, previous.as_ref()) {
            (Ended::Scenario(true), Some(Front::Scenario(s))) => s.begun(),
            // A restart's (E27 M5 T3b, §4.6): the game begun kept for its loading screen, the
            // adapter playing it again from the setup play handed back.
            (Ended::Play(PlayEnd::Request(Request::Restart)), _) => self.begun.take(),
            _ => None,
        };
        // The save Load named (E27 M5 T5a), the same way; a loaded game's restart begins it again
        // from the setup play handed back.
        self.loaded = match (ended, previous.as_ref()) {
            (Ended::Scenario(true), Some(Front::Scenario(s))) => s.loaded().map(|file| ToLoad {
                file: String::from(file),
                seated: s.seated(),
            }),
            (Ended::Play(PlayEnd::Request(Request::Restart)), _) => self.loaded.take(),
            _ => None,
        };
        let screen = self.screen();
        self.front = whole(&mut self.menus, screen, previous, self.pointer);
        if let Some(front) = self.front.as_mut() {
            // Play's start (E27 M3 T6): the client's load takes no time on the frozen clock, the
            // bar full and the fade begun at once (the adapter steps it as its work goes).
            if let Front::Play(play) = front {
                play.loaded(self.time);
            }
            front.clock(self.time);
        }
        self.draw_background();
    }

    /// An input of the harness's to the menu on the screen, as what it gives the game in order,
    /// until the menu ends.
    fn on_menu(&mut self, input: &Input) {
        // The adapter's name of a recipe's key (a letter upper-cased; xdotool's Prior and Next its
        // PageUp and PageDown, E27 M3 T1b1) and whether Shift holds it.
        let key = |name: &str| {
            let (shift, bare) = keys::shifted(name);
            let bare = match bare {
                "Prior" => String::from("PageUp"),
                "Next" => String::from("PageDown"),
                _ if bare.chars().count() == 1 => bare.to_uppercase(),
                _ => String::from(bare),
            };
            (bare, shift)
        };
        let down = |name: &str| {
            let (bare, shift) = key(name);
            Given::Key(bare, shift, keys::scan(name))
        };
        let given: Vec<Given> = match input {
            Input::Move(at) => vec![Given::Moved(*at)],
            Input::Click(at) => vec![Given::Moved(*at), Given::Press(*at), Given::Release],
            Input::Down(at) => vec![Given::Moved(*at), Given::Press(*at)],
            Input::Up => vec![Given::Release],
            Input::Right(at) => vec![Given::Moved(*at), Given::Right(*at)],
            Input::RightUp => vec![Given::RightRelease],
            Input::Key(name) => vec![down(name), Given::KeyUp(key(name).0)],
            Input::KeyDown(name) => vec![down(name)],
            Input::KeyUp(name) => vec![Given::KeyUp(key(name).0)],
            // E27 M4 T4b1: each press, then the one release.
            Input::KeyHold(name, presses) => {
                let mut given: Vec<Given> = (0..*presses).map(|_| down(name)).collect();
                given.push(Given::KeyUp(key(name).0));
                given
            }
            Input::Type(text) => {
                for c in text.chars() {
                    // A character's key: the original reads its US key's scan code; an edit that
                    // types in the client's profile takes the character itself.
                    let scan = u8::try_from(c).ok().and_then(edit::scan_of);
                    let name = key(&String::from(c)).0;
                    let shift = scan.is_some_and(|s| s.shift);
                    let typing = self.front.as_ref().is_some_and(Front::typing);
                    let mut given = vec![Given::Key(name.clone(), shift, scan)];
                    if typing {
                        given.push(Given::Typed(c));
                    }
                    given.push(Given::KeyUp(name));
                    if self.give_all(given) {
                        return;
                    }
                }
                return;
            }
        };
        self.give_all(given);
    }

    /// Each of `given` in order, each press's sample listed, until the menu ends: whether it did.
    fn give_all(&mut self, given: Vec<Given>) -> bool {
        for g in given {
            let did = self.give(g);
            if did.sample
                && let Some(ms) = self.sample_ms
            {
                let _ = self.samples.play(self.time, ms);
            }
            if let Some(ended) = did.ended.or_else(|| self.network()) {
                self.end(ended);
                return true;
            }
        }
        false
    }

    /// What the Multiplayer dialog asks of the network answered as the harness's Wine answers the
    /// original (E24 M8 T7c; Wine 9.0's DirectPlay over TCP/IP: E24-design-m8 §8.40,
    /// "Recordings"), at once on the frozen clock: the network opens with the machine's address
    /// (the recipes mask it), no session is ever listed, a session's opening fails, a search finds
    /// nothing. How the dialog ended by it, if it did.
    fn network(&mut self) -> Option<Ended> {
        let Some(Front::Multiplayer(dialog)) = &mut self.front else {
            return None;
        };
        let mut ended = None;
        while let Some(ask) = dialog.take_ask() {
            let open = || Told::Opened(Some(String::from(WINE_ADDRESS)));
            let answers = match ask {
                Ask::Open => vec![open()],
                Ask::Host { .. } => vec![Told::NotHosted(None)],
                // No session is listed, so none is joined; the network then opened again.
                Ask::Search { .. } | Ask::Join { .. } => {
                    vec![Told::Failed(Failure::NotFound), open()]
                }
                Ask::Close => Vec::new(),
            };
            for told in answers {
                ended = dialog.told(told).ended.or(ended);
            }
        }
        ended
    }

    /// One thing given to what takes the inputs on the screen (there is one while its inputs are
    /// given).
    fn give(&mut self, given: Given) -> Did {
        let (keys, pointer) = (&self.keys, &mut self.pointer);
        self.front
            .as_mut()
            .map_or(Did::default(), |front| match given {
                Given::Moved(at) => {
                    *pointer = at;
                    front.moved(at)
                }
                Given::Press(at) => front.press(at),
                Given::Release => front.release(),
                Given::Right(at) => front.right(at),
                Given::RightRelease => front.right_release(),
                Given::Key(name, shift, scan) => {
                    let command = keys::command_for(keys, &front.contexts(), shift, &name);
                    front.key(scan, command, &name)
                }
                Given::KeyUp(name) => front.key_up(&name),
                Given::Typed(c) => front.typed(c),
            })
    }

    /// Whether the hot seat's names show (E27 M2 T7).
    fn hot_seat(&self) -> bool {
        matches!(&self.front, Some(Front::Multiplayer(m)) if m.hot_seat().is_some())
    }

    /// A name the viewer does not know among `screens`.
    fn known(&self, screens: &[String]) -> Option<Stop> {
        screens
            .iter()
            .find(|name| shown(self.screen(), false, name).is_none())
            .map(|name| Stop::Unknown(name.clone()))
    }

    /// Whether the client's notice shows: the network modes' over the Multiplayer dialog,
    /// Begin's with a random map chosen over the scenario screen (E27 M3 T5b: the original
    /// generates the map there) or play's after its fade (T6: the original's play). High Scores
    /// shows none (its Reset asks the original's question, E27 M4 T1b).
    fn noticing(&self) -> bool {
        match &self.front {
            Some(Front::Multiplayer(m)) => m.noticing(),
            Some(Front::Scenario(s)) => s.stubbed(),
            Some(Front::Play(p)) => p.noticing(),
            _ => false,
        }
    }

    /// The screen on, when it is not built whole (a stub's is the client's, not the original's),
    /// or under the client's notice (the network modes', a random map's Begin, play's after its
    /// fade: `noticing`).
    fn unbuilt(&self) -> Option<Stop> {
        (self.screen().built() != Built::Whole)
            .then(|| Stop::NotBuilt(self.screen()))
            .or_else(|| self.noticing().then(|| Stop::Stub(self.screen())))
    }

    fn any_shown(&self, screens: &[String]) -> bool {
        screens
            .iter()
            .any(|name| shown(self.screen(), self.hot_seat(), name) == Some(true))
    }

    /// `until`: as the harness, checked then stepped, `limit / UNTIL_STEP + 1` times.
    fn until(&mut self, screens: &[String], limit: u32) -> Option<Stop> {
        // A screen of play's (E27 M5 T1c1): a begun game's fade stepped to its black, play's.
        let play_s = self.to_play() && self.known(screens).is_some();
        if let Some(stop) = (!play_s)
            .then(|| self.known(screens).or_else(|| self.unbuilt()))
            .flatten()
        {
            return Some(stop);
        }
        for _ in 0..=limit / UNTIL_STEP {
            if play_s && self.playing() {
                return Some(Stop::Play);
            }
            if self.any_shown(screens) {
                return None;
            }
            self.tick(UNTIL_STEP);
        }
        Some(Stop::NotShown {
            screens: screens.to_vec(),
            screen: self.screen(),
        })
    }

    /// A clip: its first frame now, then one each step until its end (a screen's: kept, then
    /// the end).
    fn clip(
        &mut self,
        name: &str,
        end: &ClipEnd,
        step: u32,
        take: &mut dyn FnMut(&Self, Take<'_>) -> Result<(), String>,
    ) -> Result<Option<Stop>, String> {
        let (until, screens) = match end {
            ClipEnd::After(ms) => (*ms, None),
            ClipEnd::Shown { screens, limit } => (*limit, Some(screens.as_slice())),
        };
        // Until a screen of play's (E27 M5 T5a: `scn-load`'s `clip-until:load:adventure`): a game
        // begun or loaded, the clip's frames kept up to the fade's black, where play is due and
        // the adapter plays the step again in play (its frames from the black on).
        let play_s = self.to_play() && screens.is_some_and(|s| self.known(s).is_some());
        if let Some(stop) = (!play_s)
            .then(|| {
                screens
                    .and_then(|s| self.known(s))
                    .or_else(|| self.unbuilt())
            })
            .flatten()
        {
            return Ok(Some(stop));
        }
        take(self, Take::Clip { name, first: true })?;
        let end = self.time.saturating_add(until);
        while self.time < end {
            self.tick(step);
            if play_s && self.playing() {
                self.crossing = true;
                return Ok(Some(Stop::Play));
            }
            take(self, Take::Clip { name, first: false })?;
            if screens.is_some_and(|s| self.any_shown(s)) {
                return Ok(None);
            }
        }
        Ok(screens.map(|s| Stop::NotShown {
            screens: s.to_vec(),
            screen: self.screen(),
        }))
    }
}

#[cfg(test)]
mod tests;
