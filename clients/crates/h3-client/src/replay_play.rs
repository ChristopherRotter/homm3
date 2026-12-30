//! The shell's replay on into play (E27 M5 T1c1, decision 87): a capture recipe's steps past the
//! loading screen's black played in the map client's play, as the window hands a begun game to
//! play there, on the recipe's clock.
//!
//! - **The window:** play runs unchanged (`h3_map_client::play::play`) in a window with no
//!   display (`h3_sdl::Window::headless`, 800 × 600) whose clock starts at the replay's and moves
//!   only in its waits; its waits are the recipe's steps ([`Steps`], an `h3_sdl::Script`). A wait
//!   runs the steps due at its clock, each as the harness runs it on the original's frozen clock:
//!   an input's events then [`h3_view::shell::replay::INPUT_STEP`] (the recipe's `input_step`),
//!   `until` and a clip checked or kept each [`UNTIL_STEP`], `step` its time. With no hardware
//!   cursor, play draws its cursor into the frame (as the original's own). A wait whose timeout
//!   is 0 has a frame due at its clock, so the steps wait for the next (the frame a wait is given
//!   is then the one shown at its clock). The window's pointer at play's start is the recipe's
//!   where the shell's replay left it (E27 M5 T2a: `Script::pointer`, Begin's click), which play
//!   takes for its cursor. A `clip-until` for play's screen begun on the loading screen goes on
//!   here from the black (E27 M5 T5a: [`Start::going_on`]): its first frame in play is checked
//!   for its screen, as the original's check after the step that reached the black.
//! - **The inputs** as `xdotool` gives them to the window: a click a move, a press and a
//!   release; `down` and `right` a move and a press; a key its down (with Shift as `shift+`
//!   holds it) and up, a typed text a key a character (the character typed while the window takes
//!   text input); xdotool's key names as the shell's replay reads them.
//! - **The probes** (`--probes`, the harness's `screens.toml`): `until`, `check` and a clip's
//!   end look for a screen by its probes in the frame shown, `press`, `point` and `until-button`
//!   for a button anywhere on it ([`Probes`], `h3shell.py`'s search), in the frame narrowed to
//!   5-6-5 (the window's frames are widened from it).
//! - **The settings** (E27 M5 T2b1): the shell's, the settings file the harness wrote from the
//!   recipe's registry (`--settings`); a poke of a setting (`settings_names`' addresses, design
//!   §4.5) sets the host's settings as the next dialog opens, or as play reads them
//!   (*provisional*).
//! - **What stops it** (a `stop` line, play then quit by the window's close): a screen or a button
//!   with no probes, one that does not show in its wait, the harness's own steps but a poke of a
//!   setting and `games-time` (E27 M5 T4b: the saves' times Save's screen lists them at, the
//!   dialogs' [`Times`]), play's end before the recipe's by the engine's own game over (E27 M5 T7,
//!   C4: no recipe reaches it, the original's ends come from its pokes and the end facts below),
//!   a typed character no window key names while a hosted dialog types (E27 M5 T7, B1,
//!   decision 117: its edit would drop it without a word).
//! - **What goes on in the shell** (E27 M5 T3a, T3b): play's end before the recipe's by a request
//!   (the system options' Load, Main Menu, Quit, Restart) is the shell's replay's again
//!   ([`Played::resume`]): play's end at the window's clock with its last frame (the shell fades
//!   it out), the replay's clock where the last input left it (the input's step after it) with
//!   the pointer there, a restart's setup.
//! - **Passed over** (the user, decision 88): the original's first box of a single game (the
//!   map's timed events of day 1, which play does not show yet: `MCL-STUB-8`), its OK's press
//!   finding no box before play's first input: no input given, the clock moved on as by the
//!   press, a `pass` line listed. A hot seat's likewise after its first cover's input (the user,
//!   E27 M5 T6b, decision 111: the cover's OK or Enter, one input, before it).
//! - **The end facts** (E27 M5 T6a): a recipe that pokes the original's state to end the game
//!   (which the engine's game cannot take) names the end with an `over` step after the last box
//!   (`Step::Over`): from the first poke that is not a setting's, every step up to it is passed
//!   over (a `pass` line each; an input's step moves the clock as the input would, a shot takes
//!   nothing; the end's boxes are the map client's, decision 80), and at it play's pointer goes
//!   where the last box's OK left the original's and play ends with the game over: lost by the
//!   screen's player at the last passed input's time, the shell's replay going on from its step
//!   ([`Resume`]: the end fade, then the lost screen).
//!
//! *Provisional* (the agent's, M5's review list): the seed of every replayed game
//! ([`REPLAY_SEED`]); the wait for a due frame.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use h3_game::GameRuleset;
use h3_map_client::play::{self, Dialog, Dialogs, End, Folders, Game, Settings};
use h3_sdl::{Event, Key, KeyScan, Script, Waited, Window};
use h3_ui::edit;
use h3_view::shell::keys;
use h3_view::shell::replay::{self, ClipEnd, Step, UNTIL_STEP, WonFacts};
use h3_view::shell::{PlayEnd, Request, system};

use crate::in_play::{self, InPlay, Times};
use h3_battle_client::writes;

/// The seed of every game a replay plays (*provisional*: the original's draws are its own, so a
/// replayed map's random things are the engine's; T1c2 masks what differs).
pub const REPLAY_SEED: u64 = 0;

/// The original's screen.
const SIZE: [u32; 2] = [800, 600];

/// A millisecond in the window's nanoseconds.
const MS: u64 = 1_000_000;

/// How many waits with no time to wait run no step before the steps run anyway (a frame due at
/// every wait).
const DUE_WAITS: u32 = 8;

/// The harness's probes (`clients/capture/screens.toml`, numbers only): each screen's points with
/// their 5-6-5 values, and each button's points from its top-left corner with its size.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Probes {
    screens: BTreeMap<String, Vec<[i64; 3]>>,
    buttons: BTreeMap<String, ([i32; 2], Vec<[i64; 3]>)>,
}

impl Probes {
    /// Reads the probes file at `path`.
    ///
    /// # Errors
    /// The file does not read or is not the harness's.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The probes of `text` (TOML: `[<screen>] probes = [[x, y, v], …]`, `[button.<name>] size =
    /// [w, h]`, `probes`).
    ///
    /// # Errors
    /// Not TOML, or a table that is not a screen's or a button's.
    pub fn parse(text: &str) -> Result<Self, String> {
        let table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
        let points = |v: &toml::Value| -> Result<Vec<[i64; 3]>, String> {
            v.as_array()
                .ok_or("probes: not a list")?
                .iter()
                .map(|p| {
                    let p = p
                        .as_array()
                        .filter(|p| p.len() == 3)
                        .ok_or("a probe: not [x, y, v]")?;
                    let n = |k: usize| p[k].as_integer().ok_or("a probe: not numbers");
                    Ok([n(0)?, n(1)?, n(2)?])
                })
                .collect()
        };
        let mut probes = Self::default();
        for (name, value) in &table {
            let screen = value
                .as_table()
                .ok_or_else(|| format!("{name}: not a table"))?;
            if name == "button" {
                for (button, value) in screen {
                    let b = value
                        .as_table()
                        .ok_or_else(|| format!("{button}: not a table"))?;
                    let size = b
                        .get("size")
                        .and_then(toml::Value::as_array)
                        .filter(|s| s.len() == 2)
                        .and_then(|s| {
                            let n =
                                |k: usize| s[k].as_integer().and_then(|v| i32::try_from(v).ok());
                            Some([n(0)?, n(1)?])
                        })
                        .ok_or_else(|| format!("button {button}: no size"))?;
                    let found = b
                        .get("probes")
                        .ok_or_else(|| format!("{button}: no probes"))?;
                    probes
                        .buttons
                        .insert(button.clone(), (size, points(found)?));
                }
            } else {
                let found = screen
                    .get("probes")
                    .ok_or_else(|| format!("{name}: no probes"))?;
                probes.screens.insert(name.clone(), points(found)?);
            }
        }
        Ok(probes)
    }

    /// Whether the screen `name` shows in `frame` (5-6-5, [`SIZE`]); none without its probes.
    fn shows(&self, name: &str, frame: &[u16]) -> Option<bool> {
        let probes = self.screens.get(name)?;
        Some(
            probes
                .iter()
                .all(|&[x, y, v]| pixel(frame, x, y) == Some(v)),
        )
    }

    /// Where `press` and `point` take the button `name` in `frame`: the middle of its `k`-th
    /// place, top to bottom and left to right (`h3shell.py`'s `button`); none where it shows
    /// fewer times; `Err` without its probes.
    fn button(&self, name: &str, k: usize, frame: &[u16]) -> Result<Option<[i32; 2]>, ()> {
        let ([w, h], probes) = self.buttons.get(name).ok_or(())?;
        let Some(&[dx0, dy0, v0]) = probes.first() else {
            return Ok(None);
        };
        let width = i64::from(SIZE[0]);
        let found = frame
            .iter()
            .enumerate()
            .filter(|&(_, &p)| i64::from(p) == v0)
            .filter_map(|(i, _)| {
                let i = i64::try_from(i).ok()?;
                let (x, y) = (i % width - dx0, i / width - dy0);
                probes
                    .iter()
                    .all(|&[dx, dy, v]| pixel(frame, x + dx, y + dy) == Some(v))
                    .then_some((y, x))
            })
            .collect::<std::collections::BTreeSet<_>>();
        Ok(found.into_iter().nth(k).and_then(|(y, x)| {
            Some([
                i32::try_from(x).ok()? + w / 2,
                i32::try_from(y).ok()? + h / 2,
            ])
        }))
    }
}

/// The 5-6-5 value at (`x`, `y`) of `frame` ([`SIZE`]); none off it.
fn pixel(frame: &[u16], x: i64, y: i64) -> Option<i64> {
    let (w, h) = (i64::from(SIZE[0]), i64::from(SIZE[1]));
    if !(0..w).contains(&x) || !(0..h).contains(&y) {
        return None;
    }
    frame
        .get(usize::try_from(y * w + x).ok()?)
        .map(|&p| i64::from(p))
}

/// A frame of the window (`0x00RRGGBB`, widened from 5-6-5) narrowed back to 5-6-5.
#[must_use]
pub fn narrow(xrgb: &[u32]) -> Vec<u16> {
    xrgb.iter()
        .map(|&p| {
            let v = ((p >> 8) & 0xF800) | ((p >> 5) & 0x07E0) | ((p >> 3) & 0x001F);
            u16::try_from(v).unwrap_or(0)
        })
        .collect()
}

/// The setting a poke of the harness writes (`poke:<address>:<bytes>`, a dword little-endian),
/// over `settings` (design §4.5, `settings_names` 0x63FF74); none for another address.
#[must_use]
pub fn poked(settings: system::Settings, step: &str) -> Option<system::Settings> {
    let mut parts = step.strip_prefix("poke:")?.split(':');
    let address = u32::from_str_radix(parts.next()?.strip_prefix("0x")?, 16).ok()?;
    let hex = parts.next()?;
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok())
        .collect::<Option<_>>()?;
    let mut dword = [0; 4];
    for (d, b) in dword.iter_mut().zip(&bytes) {
        *d = *b;
    }
    let value = u32::from_le_bytes(dword);
    let small = u8::try_from(value).unwrap_or(u8::MAX);
    let on = value != 0;
    let mut s = settings;
    match address {
        0x0069_875C => s.walk_speed = small,
        0x0069_8758 => s.computer_walk_speed = small,
        0x0069_878C => s.scroll_speed = small,
        0x0069_8760 => s.music = small,
        0x0069_8764 => s.effects = small,
        0x0069_8774 => s.show_route = on,
        0x0069_8778 => s.move_reminder = on,
        0x0069_877C => s.quick_combat = on,
        0x0069_8780 => s.subtitles = on,
        0x0069_8784 => s.town_outlines = on,
        0x0069_8788 => s.spell_book = on,
        0x0069_87A8 => s.bink_video = on,
        0x0069_8770 => s.autosave = on,
        _ => return None,
    }
    Some(s)
}

/// What the steps and the dialogs share while play runs: the listing's lines, the stop, the
/// next step, the pokes of settings not yet the host's, the saves' times.
#[derive(Debug, Default)]
struct Run {
    lines: Vec<String>,
    stop: Option<String>,
    /// The steps ran out.
    done: bool,
    /// The next step's index among the viewer's steps.
    next: usize,
    /// The pokes of settings given since the last dialog opened, in order.
    pokes: Vec<String>,
    /// The saves' times Save's screen lists them at (E27 M5 T4b: `games-time` taken in play), the
    /// host's; none: the step stops the replay.
    times: Option<Rc<RefCell<Times>>>,
    /// The last input's next step: its clock (ns) and the pointer there (E27 M5 T3a: where the
    /// shell's replay goes on after play's end).
    after: Option<(u64, [i32; 2])>,
    /// The recipe's end facts taken (E27 M5 T6a): how play ended for the screen's player, the
    /// last passed input's time (ns: play's end) and a victory's score (T6b).
    over: Option<(PlayEnd, u64, Option<WonFacts>)>,
}

/// A wait that runs on: `until`'s checks, `until-button`'s, a clip's frames.
#[derive(Debug, Clone)]
enum Active {
    Until {
        screens: Vec<String>,
        left: u32,
    },
    UntilButton {
        name: String,
        left: u32,
    },
    Clip {
        name: String,
        end: u64,
        screens: Option<Vec<String>>,
        step: u32,
        last: Vec<u16>,
    },
}

/// The recipe's steps as a window's waits ([`Script`]).
#[derive(Debug)]
pub struct Steps {
    steps: Vec<(Step, String)>,
    /// When the next step runs (the window's clock, ns).
    due: u64,
    pointer: [i32; 2],
    input_step: u32,
    probes: Option<Probes>,
    frames: PathBuf,
    active: Option<Active>,
    /// The window's close given (the steps ran out or stopped).
    quit: bool,
    /// The waits in a row with a frame due.
    due_waits: u32,
    /// The inputs given in play (E27 M5 T6b: a hot seat's first cover's among them).
    given: u32,
    /// The first box's press passed over (once a play).
    passed_box: bool,
    /// The inputs a game's first box may come after: a hot seat's first cover's (one: its OK or
    /// Enter; E27 M5 T6b, decision 111), none for a single game's.
    covers: u32,
    /// The first step a clip going on from the shell's frames (E27 M5 T5a), until it runs.
    going_on: bool,
    /// Passing over the steps to the recipe's end facts (E27 M5 T6a), and the last passed
    /// input's time (ns).
    passing: Option<u64>,
    run: Rc<RefCell<Run>>,
}

impl Steps {
    /// The line `stop <k> <why>` for the step `k`, and the window's close.
    fn stop(&mut self, k: usize, why: String, now: u64) -> Waited {
        self.run.borrow_mut().stop = Some(format!("stop {k} {why}"));
        self.close(now)
    }

    /// The window closed (play quits).
    fn close(&mut self, now: u64) -> Waited {
        self.quit = true;
        Waited {
            now,
            events: vec![Event::Quit],
            scans: vec![None],
            typed: Vec::new(),
        }
    }

    /// The frame kept as `<frames>/<file>`.
    fn write(&self, file: &str, frame: &[u16]) -> Result<(), String> {
        let path = self.frames.join(file);
        if let Some(dir) = path.parent() {
            writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let bytes: Vec<u8> = frame.iter().flat_map(|p| p.to_le_bytes()).collect();
        writes::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Whether one of `screens` shows in `frame`; `Err` with the name of one without probes.
    fn any_shows(&self, screens: &[String], frame: &[u16]) -> Result<bool, String> {
        let mut any = false;
        for name in screens {
            match self.probes.as_ref().and_then(|p| p.shows(name, frame)) {
                Some(shows) => any |= shows,
                None => return Err(name.clone()),
            }
        }
        Ok(any)
    }

    /// The button `name`'s `k`-th place in `frame`; `Err` without its probes.
    fn button(&self, name: &str, k: usize, frame: &[u16]) -> Result<Option<[i32; 2]>, ()> {
        self.probes.as_ref().ok_or(())?.button(name, k, frame)
    }

    /// A wait that runs on (`active`) at `now`: done, waiting again, or stopped.
    fn go_on(&mut self, active: Active, now: u64, frame: &[u16]) -> Result<bool, String> {
        let ms = now / MS;
        match active {
            Active::Until { screens, left } => {
                if self
                    .any_shows(&screens, frame)
                    .map_err(|n| format!("unknown {n}"))?
                {
                    return Ok(true);
                }
                if left <= 1 {
                    return Err(format!("not-shown {} on play", screens.join("|")));
                }
                self.active = Some(Active::Until {
                    screens,
                    left: left - 1,
                });
            }
            Active::UntilButton { name, left } => {
                if self
                    .button(&name, 0, frame)
                    .map_err(|()| format!("unknown button {name}"))?
                    .is_some()
                {
                    return Ok(true);
                }
                if left <= 1 {
                    return Err(format!("no-button {name}"));
                }
                self.active = Some(Active::UntilButton {
                    name,
                    left: left - 1,
                });
            }
            Active::Clip {
                name,
                end,
                screens,
                step,
                last,
            } => {
                if frame != last.as_slice() {
                    self.write(&format!("{name}/t{ms}.565"), frame)?;
                    self.run
                        .borrow_mut()
                        .lines
                        .push(format!("clip {name} t{ms}"));
                }
                if let Some(s) = &screens
                    && self
                        .any_shows(s, frame)
                        .map_err(|n| format!("unknown {n}"))?
                {
                    return Ok(true);
                }
                if now >= end {
                    return match screens {
                        Some(s) => Err(format!("not-shown {} on play", s.join("|"))),
                        None => Ok(true),
                    };
                }
                self.due = now + u64::from(step) * MS;
                self.active = Some(Active::Clip {
                    name,
                    end,
                    screens,
                    step,
                    last: frame.to_vec(),
                });
                return Ok(false);
            }
        }
        self.due = now + u64::from(UNTIL_STEP) * MS;
        Ok(false)
    }

    /// The steps due at `now` run over the frame shown (`frame`, 5-6-5) until one gives input,
    /// lets time pass, or ends the steps: what the wait gives (`limit` its end).
    fn run_steps(&mut self, now: u64, limit: u64, frame: &[u16], typing: bool) -> Waited {
        let pass = |due: u64| Waited {
            now: due.min(limit),
            ..Waited::default()
        };
        loop {
            let k = self.run.borrow().next;
            if let Some(active) = self.active.take() {
                match self.go_on(active, now, frame) {
                    Ok(true) => {}
                    Ok(false) => return pass(self.due),
                    Err(why) => return self.stop(k.saturating_sub(1), why, now),
                }
            }
            let Some((step, text)) = self.steps.get(k).cloned() else {
                self.run.borrow_mut().done = true;
                return self.close(now);
            };
            self.run.borrow_mut().next = k + 1;
            if let Some(last) = self.passing {
                match self.pass_over(k, &step, &text, now, last) {
                    Some(waited) => return waited,
                    None => continue,
                }
            }
            let ms = now / MS;
            match step {
                Step::Shot(name) => {
                    if let Err(e) = self.write(&format!("{name}.565"), frame) {
                        return self.stop(k, e, now);
                    }
                    self.run
                        .borrow_mut()
                        .lines
                        .push(format!("shot {name} t{ms}"));
                }
                Step::Until { screens, limit } => {
                    self.active = Some(Active::Until {
                        screens,
                        left: limit / UNTIL_STEP + 1,
                    });
                }
                Step::Check(name) => match self.any_shows(core::slice::from_ref(&name), frame) {
                    Ok(true) => {}
                    Ok(false) => return self.stop(k, format!("not-shown {name} on play"), now),
                    Err(n) => return self.stop(k, format!("unknown {n}"), now),
                },
                Step::Step { ms, .. } => {
                    self.due = now + u64::from(ms) * MS;
                    return pass(self.due);
                }
                Step::Pause => {}
                Step::Input(input) => {
                    if let Some(c) = untyped(&input, typing) {
                        let why = format!("unknown key {c:?} typed (no h3_sdl::Key names it)");
                        return self.stop(k, why, now);
                    }
                    return self.give(&input, now, typing);
                }
                Step::Button {
                    name,
                    k: nth,
                    press,
                } => match self.button(&name, nth, frame) {
                    Err(()) => return self.stop(k, format!("unknown button {name}"), now),
                    // The map's timed events of day 1 (the original's first box) that play does
                    // not show yet: its OK's press passed over before play's first input (a
                    // single game's), or before the next after the first cover's (a hot seat's:
                    // E27 M5 T6b, decision 111), the clock moved on as by the press (the user,
                    // E27 M5 T1c1, decision 88; lifted with MCL-STUB-8).
                    Ok(None)
                        if press
                            && name == "ok"
                            && !self.passed_box
                            && self.given <= self.covers =>
                    {
                        self.passed_box = true;
                        self.run.borrow_mut().lines.push(format!(
                            "pass {k} {text} (no box: play shows no timed event's, MCL-STUB-8)"
                        ));
                        self.due = now + u64::from(self.input_step) * MS;
                        return pass(self.due);
                    }
                    Ok(None) => return self.stop(k, format!("no-button {name}"), now),
                    Ok(Some(at)) => {
                        let input = if press {
                            replay::Input::Click(at)
                        } else {
                            replay::Input::Move(at)
                        };
                        return self.give(&input, now, typing);
                    }
                },
                Step::UntilButton { name, limit } => {
                    self.active = Some(Active::UntilButton {
                        name,
                        left: limit / UNTIL_STEP,
                    });
                }
                Step::Clip { name, end, step } => {
                    if let Err(e) = self.write(&format!("{name}/t{ms}.565"), frame) {
                        return self.stop(k, e, now);
                    }
                    self.run
                        .borrow_mut()
                        .lines
                        .push(format!("clip {name} t{ms}"));
                    let (until, screens) = match end {
                        ClipEnd::After(ms) => (ms, None),
                        ClipEnd::Shown { screens, limit } => (limit, Some(screens)),
                    };
                    // A clip going on from the shell's frames (E27 M5 T5a, the loading screen's
                    // fade into play): its first frame here is the original's check after the
                    // step that reached the black, so its screen may end it at once.
                    if std::mem::take(&mut self.going_on)
                        && let Some(s) = &screens
                    {
                        match self.any_shows(s, frame) {
                            Ok(true) => continue,
                            Ok(false) => {}
                            Err(n) => return self.stop(k, format!("unknown {n}"), now),
                        }
                    }
                    // A crossing `clip-until`'s limit starts again here at the black (E27 M5 T7,
                    // the second review's item 16; *provisional*): the shell's part of it is not
                    // taken off, so in all it waits longer than its limit before it stops as not
                    // shown (only a failing recipe waits so; a passing one ends at its screen).
                    self.active = Some(Active::Clip {
                        name,
                        end: now + u64::from(until) * MS,
                        screens,
                        step,
                        last: frame.to_vec(),
                    });
                    self.due = now + u64::from(step) * MS;
                    return pass(self.due);
                }
                Step::GamesTime { time, file } => {
                    let Some(times) = self.run.borrow().times.clone() else {
                        return self.stop(k, String::from("harness games-time"), now);
                    };
                    times.borrow_mut().set(file.as_deref(), time);
                }
                Step::Harness(verb) => {
                    if poked(system::Settings::FIRST_RUN, &text).is_some() {
                        self.run.borrow_mut().pokes.push(text);
                    } else if self.steps[k..]
                        .iter()
                        .any(|(s, _)| matches!(s, Step::Over { .. }))
                    {
                        // The original's state poked to end the game (E27 M5 T6a): passed over
                        // to the recipe's end facts.
                        self.passing = Some(now);
                        self.passed(k, &text);
                    } else {
                        return self.stop(k, format!("harness {verb}"), now);
                    }
                }
                Step::Over { .. } => return self.stop(k, String::from("over unpoked"), now),
            }
        }
    }

    /// The line `pass <k> <step> (the end facts)` for the step `k`, passed over.
    fn passed(&self, k: usize, text: &str) {
        self.run.borrow_mut().lines.push(format!(
            "pass {k} {text} (the original's end, E27 M5 T6a: over)"
        ));
    }

    /// The step `k` passed over on the way to the recipe's end facts at `now` (E27 M5 T6a; the
    /// last passed input's time `last`): an input's or a button's step moves the clock as the
    /// input would, play's pointer moved where the input points (a box's button, which play
    /// does not show: where the facts say the last OK left the original's), so play draws its
    /// cursor there in the step; the facts end play; a wait for a screen or a clip stops the
    /// replay. What the window waits for, none to go on.
    fn pass_over(
        &mut self,
        k: usize,
        step: &Step,
        text: &str,
        now: u64,
        last: u64,
    ) -> Option<Waited> {
        match step {
            Step::Over { end, pointer, won } => {
                {
                    let mut run = self.run.borrow_mut();
                    run.over = Some((*end, last, *won));
                    run.after = Some((now, *pointer));
                }
                Some(self.close(now))
            }
            Step::Input(_) | Step::Button { .. } => {
                self.passed(k, text);
                self.passing = Some(now);
                self.due = now + u64::from(self.input_step) * MS;
                let at = match step {
                    Step::Input(
                        replay::Input::Move(at)
                        | replay::Input::Click(at)
                        | replay::Input::Down(at)
                        | replay::Input::Right(at),
                    ) => Some(*at),
                    Step::Button { .. } => self.steps[k..].iter().find_map(|(s, _)| match s {
                        Step::Over { pointer, .. } => Some(*pointer),
                        _ => None,
                    }),
                    _ => None,
                };
                Some(match at {
                    Some(at) => {
                        self.pointer = at;
                        Waited {
                            now,
                            events: vec![Event::Pointer(Some((at[0], at[1])))],
                            scans: vec![None],
                            ..Waited::default()
                        }
                    }
                    None => Waited {
                        now: self.due,
                        ..Waited::default()
                    },
                })
            }
            Step::Step { ms, .. } => {
                self.passed(k, text);
                self.due = now + u64::from(*ms) * MS;
                Some(Waited {
                    now: self.due,
                    ..Waited::default()
                })
            }
            Step::Shot(_)
            | Step::Check(_)
            | Step::Pause
            | Step::GamesTime { .. }
            | Step::Harness(_) => {
                self.passed(k, text);
                None
            }
            Step::Until { .. } | Step::UntilButton { .. } | Step::Clip { .. } => {
                Some(self.stop(k, String::from("a wait before the end facts"), now))
            }
        }
    }

    /// `input`'s events at `now` as `xdotool` gives them, the pointer where it leaves it; the
    /// next step an input's step later.
    fn give(&mut self, input: &replay::Input, now: u64, typing: bool) -> Waited {
        self.given = self.given.saturating_add(1);
        let mut w = Waited {
            now,
            ..Waited::default()
        };
        let push = |w: &mut Waited, event: Event, shift: Option<bool>| {
            w.events.push(event);
            w.scans.push(shift.map(|shift| KeyScan { shift }));
        };
        let point = |[x, y]: [i32; 2]| (x, y);
        match input {
            replay::Input::Move(at) => {
                self.pointer = *at;
                push(&mut w, Event::Pointer(Some(point(*at))), None);
            }
            replay::Input::Click(at) | replay::Input::Down(at) => {
                self.pointer = *at;
                push(&mut w, Event::Pointer(Some(point(*at))), None);
                push(
                    &mut w,
                    Event::Click {
                        down: true,
                        at: point(*at),
                    },
                    None,
                );
                if matches!(input, replay::Input::Click(_)) {
                    push(
                        &mut w,
                        Event::Click {
                            down: false,
                            at: point(*at),
                        },
                        None,
                    );
                }
            }
            replay::Input::Up => {
                let at = point(self.pointer);
                push(&mut w, Event::Click { down: false, at }, None);
            }
            replay::Input::Right(at) => {
                self.pointer = *at;
                push(&mut w, Event::Pointer(Some(point(*at))), None);
                push(&mut w, Event::Key(Key::RightButton), None);
            }
            replay::Input::RightUp => push(&mut w, Event::KeyUp(Key::RightButton), None),
            replay::Input::Key(name) | replay::Input::KeyDown(name) => {
                let (key, shift) = key_of(name);
                push(&mut w, Event::Key(key), Some(shift));
                if matches!(input, replay::Input::Key(_)) {
                    push(&mut w, Event::KeyUp(key), None);
                }
            }
            replay::Input::KeyUp(name) => push(&mut w, Event::KeyUp(key_of(name).0), None),
            replay::Input::KeyHold(name, presses) => {
                let (key, shift) = key_of(name);
                for _ in 0..*presses {
                    push(&mut w, Event::Key(key), Some(shift));
                }
                push(&mut w, Event::KeyUp(key), None);
            }
            replay::Input::Type(text) => {
                for c in text.chars() {
                    let (key, _) = key_of(&String::from(c));
                    let shift = u8::try_from(c)
                        .ok()
                        .and_then(edit::scan_of)
                        .is_some_and(|s| s.shift);
                    push(&mut w, Event::Key(key), Some(shift));
                    if typing {
                        w.typed.push((w.events.len(), c));
                    }
                    push(&mut w, Event::KeyUp(key), None);
                }
            }
        }
        self.due = now + u64::from(self.input_step) * MS;
        self.run.borrow_mut().after = Some((self.due, self.pointer));
        w
    }
}

/// A recipe's key name (`xdotool`'s, `shift+` holding Shift) as the window's key: a letter
/// upper-cased, Prior and Next the page keys; a key the window names not [`Key::Other`].
fn key_of(name: &str) -> (Key, bool) {
    let (shift, bare) = keys::shifted(name);
    let bare = match bare {
        "Prior" => String::from("PageUp"),
        "Next" => String::from("PageDown"),
        " " => String::from("Space"),
        _ if bare.chars().count() == 1 => bare.to_uppercase(),
        _ => String::from(bare),
    };
    (Key::from_name(&bare).unwrap_or(Key::Other), shift)
}

/// The first character of a typed text `input` that no window key names ([`key_of`]'s
/// [`Key::Other`]) while the window types (`typing`: a hosted dialog's edit, E27 M5 T7, B1,
/// decision 117; *provisional*, the agent's helper): the edit takes a key's scan code by its
/// name, so it would drop the character without a word; the replay stops there instead. None for
/// any other input, or with no typing (a hotkey's `Key::Other` is the window's too).
fn untyped(input: &replay::Input, typing: bool) -> Option<char> {
    match input {
        replay::Input::Type(text) if typing => text
            .chars()
            .find(|&c| key_of(&String::from(c)).0 == Key::Other),
        _ => None,
    }
}

impl Script for Steps {
    fn wait(&mut self, now: u64, timeout_ms: u32, shown: &[u32], text_input: bool) -> Waited {
        let limit = now.saturating_add(u64::from(timeout_ms) * MS);
        if self.quit {
            return self.close(now);
        }
        if self.due > now {
            self.due_waits = 0;
            return Waited {
                now: self.due.min(limit),
                ..Waited::default()
            };
        }
        // A frame due now: shown first, then the steps see it.
        if timeout_ms == 0 && self.due_waits < DUE_WAITS {
            self.due_waits += 1;
            return Waited {
                now,
                ..Waited::default()
            };
        }
        self.due_waits = 0;
        let frame = narrow(shown);
        self.run_steps(now, limit, &frame, text_input)
    }

    /// The recipe's pointer at play's start (E27 M5 T2a, decision 90: Begin's click where the
    /// shell's replay left it), as the shell's window shows the mouse before play.
    fn pointer(&self) -> Option<(i32, i32)> {
        Some((self.pointer[0], self.pointer[1]))
    }
}

/// The host's dialogs as the replay lends them: the shell's ([`InPlay`]) with the pokes'
/// settings.
struct Lent<'a, 'd> {
    dialogs: &'a mut InPlay<'d>,
    run: Rc<RefCell<Run>>,
}

impl Lent<'_, '_> {
    /// The shell's settings as the pokes since the last dialog's opening set them.
    fn poked(&self) -> system::Settings {
        let run = self.run.borrow();
        run.pokes
            .iter()
            .fold(self.dialogs.settings, |s, poke| poked(s, poke).unwrap_or(s))
    }

    /// The pokes made the host's settings.
    fn take_pokes(&mut self) {
        self.dialogs.settings = self.poked();
        self.run.borrow_mut().pokes.clear();
    }

    /// The host's settings as play left them (E27 M5 T7, A6; *provisional*, the agent's): the
    /// dialogs' with the pokes not yet taken, for the next play (the original's settings outlive
    /// a play).
    fn left(mut self) -> system::Settings {
        self.take_pokes();
        self.dialogs.settings
    }
}

impl Dialogs for Lent<'_, '_> {
    fn settings(&self) -> Settings {
        in_play::for_play(&self.poked())
    }

    fn system_options(
        &mut self,
        colour: u8,
        now: u64,
        online: bool,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        self.take_pokes();
        self.dialogs.system_options(colour, now, online)
    }

    fn save(&mut self, game: &Game, colour: u8, now: u64) -> Result<Box<dyn Dialog + '_>, String> {
        self.take_pokes();
        self.dialogs.save(game, colour, now)
    }

    fn informs(&self) -> bool {
        self.dialogs.informs()
    }

    fn information(
        &mut self,
        informed: h3_view::shell::scenario::Informed,
    ) -> Result<Box<dyn Dialog + '_>, String> {
        self.dialogs.information(informed)
    }
}

/// Where the replay's play starts: the recipe's clock (ms), the pointer and the input's step;
/// whether its first step is a clip going on from the shell's frames (E27 M5 T5a:
/// `Replay::crossing`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Start {
    pub time: u32,
    pub pointer: [i32; 2],
    pub input_step: u32,
    pub going_on: bool,
}

/// Where the shell's replay goes on after play ended by a request (E27 M5 T3a) or by the recipe's
/// end facts (T6a): how play ended, the recipe's clock (ms) and the pointer, the next step's
/// index; play's end at the window's clock (ms) and its last frame (`0x00RRGGBB`, E27 M5 T3b: the
/// shell fades it out); a restart's setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Resume {
    pub end: PlayEnd,
    pub time: u32,
    pub pointer: [i32; 2],
    pub next: usize,
    pub at: u32,
    pub frame: Vec<u32>,
    pub restart: Option<Box<h3_game::GameSetup>>,
    /// A victory's end facts (E27 M5 T6b: `over:won`), the won screen's score.
    pub won: Option<WonFacts>,
}

/// What the replay's play gave: the listing's lines, and where the shell's replay goes on; the
/// game's seed (E27 M5 T3b: a restart's is the next).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Played {
    pub lines: Vec<String>,
    pub resume: Option<Resume>,
    pub seed: u64,
    /// The kept save Save's screens left (E27 M5 T4b), none without them: the shell's load
    /// mode's again.
    pub kept: Option<String>,
    /// The won screen's victory by the recipe's end facts (E27 M5 T6b; the caller's, from the
    /// game played), none without them.
    pub victory: Option<h3_view::shell::won::Victory>,
    /// The host's settings as play left them (E27 M5 T7, A6: the dialogs' changes and the pokes,
    /// the next play's; *provisional*, the agent's field), none when play did not run.
    pub settings: Option<system::Settings>,
    /// The run's saves listed again after play (E27 M5 T7, B6; the caller's; *provisional*, the
    /// agent's field), with the recipe's times: the shell's load mode's next; none when play did
    /// not run.
    pub saves: Option<Vec<h3_view::shell::scenario::Entry>>,
}

/// The viewer's steps from `first` on (`steps`, each with its text) played in play over `game`
/// (`rules`, `folders`), the shell's `dialogs` lent, from `from`; `probes` the harness's, each
/// shot and clip's frame written into `frames`. The listing's lines: the shots and clips, then a
/// `stop` line unless the steps ran out or play ended by a request with steps left (the shell's
/// replay goes on: [`Played::resume`]).
pub(crate) fn played(
    (game, rules, folders): (&Game, &GameRuleset, &Folders),
    dialogs: &mut InPlay<'_>,
    (steps, first): (&[(Step, String)], usize),
    from: Start,
    probes: Option<Probes>,
    frames: &Path,
) -> Played {
    let run = Rc::new(RefCell::new(Run {
        next: first,
        times: dialogs.times(),
        ..Run::default()
    }));
    let start = u64::from(from.time) * MS;
    let script = Steps {
        steps: steps.to_vec(),
        due: start,
        pointer: from.pointer,
        input_step: from.input_step,
        probes,
        frames: frames.to_path_buf(),
        active: None,
        quit: false,
        due_waits: 0,
        given: 0,
        passed_box: false,
        covers: u32::from(game.names.iter().flatten().count() > 1),
        going_on: from.going_on,
        passing: None,
        run: Rc::clone(&run),
    };
    let mut win = Window::headless(SIZE[0], SIZE[1], start, Box::new(script));
    let mut lent = Lent {
        dialogs,
        run: Rc::clone(&run),
    };
    let end = play::play(game, rules, &mut win, &mut None, folders, Some(&mut lent));
    let settings = lent.left();
    let mut run = run.borrow_mut();
    let mut lines = std::mem::take(&mut run.lines);
    let next = run.next;
    let mut resume = None;
    let ms = |ns: u64| u32::try_from(ns / MS).unwrap_or(u32::MAX);
    match (end, run.stop.take()) {
        (_, Some(stop)) => lines.push(stop),
        (Ok(_), None) if run.done => {}
        // The recipe's end facts (E27 M5 T6a): play's end at the last passed input, the shell's
        // replay on from its step.
        (Ok(_), None) if run.over.is_some() => {
            let (end, at, won) = run.over.unwrap_or((PlayEnd::Lost, win.ticks_ns(), None));
            let (ns, pointer) = run.after.unwrap_or((win.ticks_ns(), from.pointer));
            resume = Some(Resume {
                end,
                time: ms(ns),
                pointer,
                next,
                at: ms(at),
                frame: win.shown().to_vec(),
                restart: None,
                won,
            });
        }
        (Ok(end), None) => match requested(&end) {
            Some(request) => {
                let (ns, pointer) = run.after.unwrap_or((win.ticks_ns(), from.pointer));
                resume = Some(Resume {
                    end: PlayEnd::Request(request),
                    time: ms(ns.max(win.ticks_ns())),
                    pointer,
                    next,
                    at: ms(win.ticks_ns()),
                    frame: win.shown().to_vec(),
                    restart: match end {
                        End::Restart(setup) => Some(setup),
                        _ => None,
                    },
                    won: None,
                });
            }
            // The engine's own game over (E27 M5 T7, C4): no recipe reaches it (the original's
            // ends are poked, then named by the end facts, `over`), so its screens after play
            // have nothing to compare; a stop, not taken as the facts are.
            None => lines.push(format!(
                "stop {next} play-ended {} (the engine's own: recipes end by end facts)",
                ended(&end)
            )),
        },
        (Err(e), None) => lines.push(format!("stop {next} play refused: {e}")),
    }
    Played {
        lines,
        resume,
        seed: REPLAY_SEED,
        kept: None,
        victory: None,
        settings: Some(settings),
        saves: None,
    }
}

/// The request of play's `end` the shell's replay goes on with (E27 M5 T3a: Load Game's menu,
/// the main menu, the end; T3b: the restart); none for the engine's game over (a stop: no recipe
/// reaches it, E27 M5 T7, C4).
const fn requested(end: &End) -> Option<Request> {
    match end {
        End::NewGame => Some(Request::NewGame),
        End::Load => Some(Request::LoadGame),
        End::MainMenu => Some(Request::MainMenu),
        End::Quit => Some(Request::Quit),
        End::Restart(_) => Some(Request::Restart),
        End::Over(_) | End::Eliminated { .. } => None,
    }
}

/// How play ended, in a word.
fn ended(end: &End) -> &'static str {
    match end {
        End::MainMenu => "main-menu",
        End::NewGame => "new-game",
        End::Load => "load",
        End::Restart(_) => "restart",
        End::Quit => "quit",
        End::Over(_) => "over",
        End::Eliminated { .. } => "eliminated",
    }
}

#[cfg(test)]
mod tests;
