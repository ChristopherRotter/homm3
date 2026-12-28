//! The lost scenario's screen (E27 M5 T6a; `docs/epics/E27-design.md` §5.4, §5.3; decision 80):
//! after play's end fade (`super::play::Ending`) for a game the screen's player lost, clip 34
//! `LoseGame` over the whole screen, `UltimateLose` once, then the main menu.
//!
//! - **The open** (`scenario_lose_screen` 0x4EE2B0): `video_play_in_dialog` (0x597570) opens the
//!   clip at (0, 0) in its own size, not playing on; its table entry's +8 is clear, so its Smacker
//!   copy `LOSEGAME.SMK` (800 × 600, 126 frames, 10 a second) plays at either Video Quality
//!   (`smacker_open_in_dialog` 0x598AF0). The music `UltimateLose` once (loop count 1, the effects
//!   ended: the caller's, [`Lost::take_music`]). The screen shows the end fade's black under the
//!   arrow (`mouse_set_cursor`(0, 0) at 0x4EF865, the end's path).
//! - **The sleep:** three times 500 ms of real time asleep with the music served (`Sleep`,
//!   `music_service`), the clock not read; then the input queue flushed (0x4EE30E), so an input
//!   given while it slept is lost. In the window its 1.5 s pass on the window's clock in the
//!   original's profile; the client's sleeps not at all ([`slept`]). On the
//!   harness's frozen clock (the replay's, [`Lost::new`]'s `slept` none) the harness takes the
//!   game for idle while it sleeps (`music_service` reads the clock), keeps the screen Wine shows
//!   then (the end fade's black not drawn yet: the step before's) and moves the clock on a step:
//!   the sleep ends at the next reading, the black shows there and the clip's first wait reads it
//!   (*recorded*, E27 M5 T6a: every 10 ms run since M1 T2 and both runs of a 5 ms record; one 5 ms
//!   run of four had the black and the first wait at the black's own reading). The replay shows
//!   the screen before the open until then ([`Lost::shows_before`]).
//! - **The clip:** after the sleep each reading of the clock ticks it as the start's clips are
//!   ticked (`smacker_tick`; [`super::start`]'s module doc, "The frames' times"): `SmackWait`'s
//!   first call sets the first frame's due time a frame time later, so frame 0 shows 100 ms after
//!   the sleep, each next one 100 ms after the last (`super::start::smack_wait`, or with the sound
//!   on the track's buffer, [`SmackSound`]). Frames 0 to 5 and 117 to 125 of `LOSEGAME.SMK` are
//!   black (*recorded*: so the harness's first frame of the clip came 700 ms after the open; the
//!   design's "first frame 700 ms before the second" was the black of the open). The last frame
//!   is decoded and not shown, the clip closed (its sound cut there in the original's profile,
//!   CLT-Q125's; *provisional*: the last frame is black, so nothing shows the difference).
//! - **The inputs** (`input_next_message` in the clip's loop): a key down but F4 (scan code 0x3E),
//!   a left press (8) or a right press (0x20) ends the clip at once (the first run's guard is not
//!   the client's, CLT-Q85; [`Lost::skip`]); anything else nothing. None is taken during the
//!   sleep, the fade or the wait for the music.
//! - **The end** (0x4EE380): every clip stopped (`video_stop_all`; a skip cuts the clip's sound),
//!   then the window manager's fade (0x602C50 (1, 4, 0) → `screen_fade_out` 0x6030E0: the back
//!   buffer at full, half and a quarter of each channel's level, each step 50 ms of the clock after
//!   the last began, then black), from the reading that closed or skipped the clip. After a clip
//!   that ran to its end the screen waits while the music streams (status 4; served, 100 ms of real
//!   time asleep each turn): `UltimateLose` to its end ([`Lost::music_ended`]). A skip ends the
//!   screen at the fade's black. Then the menu loop's top: the main menu ([`Ended::Done`]).
//!
//! Pure: the clock's readings are the caller's; what the screen does to the game's buffers is a
//! list of [`Op`]s on `LoseGame`'s part ([`Part::Lose`]), which a [`super::start::Picture`] made
//! by `Picture::lose` carries out; the cursor (the default arrow) is drawn over it by the caller.

use alloc::vec::Vec;

use h3_render::Bugs;

use super::Ended;
use super::menu::{Arrow, Did, Hovers};
use super::start::{FADE_STEP, Header, Op, Pace, Part, SmackSchedule, SmackSound, smack_wait};

/// The lost screen's sleep before its clip plays (`scenario_lose_screen`: three times
/// `Sleep(500)`), in real time: the window's ([`Lost::new`]'s `slept`).
pub const SLEPT: u32 = 1_500;

/// How long the window's screen sleeps before its clip plays, in the profile `bugs` (E24 M8,
/// `docs/epics/E24-design-m8.md` §8.54, MCL-Q188, *provisional*): the original's [`SLEPT`], black
/// all through, its music served meanwhile; the client's not at all, its clip and its music being
/// decoded long before (the user: "the window stayed black for way too long").
#[must_use]
pub const fn slept(bugs: Bugs) -> u32 {
    match bugs {
        Bugs::Original => SLEPT,
        Bugs::Fixed => 0,
    }
}

/// The clip as it plays: its header, the frames let through so far, `SmackWait`'s schedule or the
/// sound's clock, and whether its sound plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Playing {
    header: Header,
    /// Its frame time in 10 µs.
    period: u32,
    done: u32,
    smack: SmackSchedule,
    sound: Option<SmackSound>,
    sounding: bool,
}

/// Where the screen is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Not opened yet: its first reading opens it.
    Closed,
    /// Opened at `at`, asleep until `until` (none: the next reading after `at`, a frozen
    /// clock's), the clip, if it opened, waiting.
    Asleep {
        at: u32,
        until: Option<u32>,
        playing: Option<Playing>,
    },
    /// The clip plays.
    Playing(Playing),
    /// The end's fade: its last step and when it began.
    Fading { step: u8, at: u32 },
    /// The fade's black, waiting while the music streams.
    Music,
    /// Done: the main menu next.
    Ended,
}

/// The lost screen (module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lost {
    header: Option<Header>,
    /// The clip's frame time in 10 µs (a Smacker clip's only: another does not open).
    period: Option<u32>,
    sound: Option<u32>,
    bugs: Bugs,
    slept: Option<u32>,
    music: bool,
    state: State,
    ops: Vec<Op>,
    times: Vec<u32>,
    skipped: bool,
    music_due: bool,
    /// The clock's last reading (an input comes at it).
    last: u32,
    hovers: Hovers,
}

impl Lost {
    /// The screen before its open: `LoseGame`'s header (none: the clip does not open, and the
    /// screen goes to its fade at once after the sleep), with the sound on its track's bytes a
    /// second (none: silent), the profile `bugs` (a silent clip's pace, `smack_wait`), the sleep
    /// on the caller's clock (`slept`: [`SLEPT`] on the window's; none on the harness's frozen
    /// one, until its next reading: module doc), whether a music plays that the screen waits for
    /// after a clip that ran to its end (`music`), and the menus' last items carried on (the
    /// default arrow among them).
    #[must_use]
    pub fn new(
        (header, sound): (Option<Header>, Option<u32>),
        bugs: Bugs,
        slept: Option<u32>,
        music: bool,
        hovers: Hovers,
    ) -> Self {
        let period = header.and_then(|h| match h.pace {
            Pace::Smacker(period) => Some(period),
            Pace::Bink { .. } => None,
        });
        Self {
            header: header.filter(|_| period.is_some()),
            period,
            sound,
            bugs,
            slept,
            music,
            state: State::Closed,
            ops: Vec::new(),
            times: Vec::new(),
            skipped: false,
            music_due: false,
            last: 0,
            hovers,
        }
    }

    /// The screen as it opens (the menus' template, never clocked itself) with the menus' last
    /// items `hovers` carried on: the default arrow over it (the end's path,
    /// `mouse_set_cursor`(0, 0), 0x4EF865).
    #[must_use]
    pub fn opened(&self, hovers: Hovers) -> Self {
        Self::new(
            (self.header, self.sound),
            self.bugs,
            self.slept,
            self.music,
            Hovers {
                arrow: Arrow::Default,
                ..hovers
            },
        )
    }

    /// What the screen did to the game's buffers so far, in order.
    #[must_use]
    pub fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// When each of [`Lost::ops`] was done (the clock's ms).
    #[must_use]
    pub fn op_times(&self) -> &[u32] {
        &self.times
    }

    /// Whether the screen opened.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        !matches!(self.state, State::Closed)
    }

    /// Whether the screen before the open still shows (the harness's frozen clock: Wine has not
    /// drawn the end fade's black while the game sleeps; module doc).
    #[must_use]
    pub const fn shows_before(&self) -> bool {
        matches!(self.state, State::Asleep { until: None, .. })
    }

    /// Whether the clip was skipped.
    #[must_use]
    pub const fn skipped(&self) -> bool {
        self.skipped
    }

    /// Whether the screen waits for the music to end (after the fade's black).
    #[must_use]
    pub const fn waits_for_music(&self) -> bool {
        matches!(self.state, State::Music)
    }

    /// `UltimateLose` to start (once, at the open): the caller's music.
    pub fn take_music(&mut self) -> bool {
        core::mem::take(&mut self.music_due)
    }

    /// The menus' last items carried on to the next screen.
    #[must_use]
    pub const fn hovers(&self) -> Hovers {
        self.hovers
    }

    fn push(&mut self, op: Op, now: u32) {
        self.ops.push(op);
        self.times.push(now);
    }

    /// The shell's clock is `now` (a reading at or after the last): the open at the first, then
    /// what is due (the sleep's end, the clip's frames, the fade's steps). Whether what shows
    /// changed, and the end (at the fade's black, unless the screen waits for the music).
    pub fn clock(&mut self, now: u32) -> Did {
        self.last = now;
        let before = self.ops.len();
        let mut did = Did::default();
        loop {
            let state = self.state;
            match state {
                State::Closed => {
                    // The end fade's black (on the frozen clock at the wake), the clip opened,
                    // the music asked for.
                    if self.slept.is_some() {
                        self.push(Op::Black, now);
                    }
                    self.music_due = true;
                    let playing = self
                        .header
                        .zip(self.period)
                        .map(|(header, period)| Playing {
                            header,
                            period,
                            done: 0,
                            smack: SmackSchedule::default(),
                            sound: self.sound.map(|rate| SmackSound::new(rate, period)),
                            sounding: false,
                        });
                    self.state = State::Asleep {
                        at: now,
                        until: self.slept.map(|ms| now.wrapping_add(ms)),
                        playing,
                    };
                }
                State::Asleep { at, until, playing } => {
                    let awake = match until {
                        Some(until) => now.wrapping_sub(until) as i32 >= 0,
                        None => now.wrapping_sub(at) as i32 > 0,
                    };
                    if !awake {
                        break;
                    }
                    // The frozen clock's black shows at the wake.
                    if until.is_none() {
                        self.push(Op::Black, now);
                    }
                    match playing {
                        Some(playing) => self.state = State::Playing(playing),
                        None => self.fade(now),
                    }
                }
                State::Playing(playing) => self.tick(playing, now),
                State::Fading { step, at } => {
                    if now.wrapping_sub(at) as i32 >= FADE_STEP as i32 {
                        if step < 2 {
                            self.push(Op::Fade(step + 1), now);
                            self.state = State::Fading {
                                step: step + 1,
                                at: now,
                            };
                        } else {
                            self.push(Op::Black, now);
                            if self.music && !self.skipped {
                                self.state = State::Music;
                            } else {
                                self.state = State::Ended;
                                did.ended = Some(Ended::Done);
                            }
                        }
                    }
                }
                State::Music | State::Ended => break,
            }
            if self.state == state {
                break;
            }
        }
        did.changed = self.ops.len() > before;
        did
    }

    /// One tick of the clip at `now`: a frame let through when due (`super::start::Start`'s own
    /// tick, the clip at (0, 0)).
    fn tick(&mut self, mut playing: Playing, now: u32) {
        let Playing {
            header,
            period,
            done,
            ..
        } = playing;
        let due = match playing.sound.as_mut() {
            Some(sound) => {
                let (due, started) = sound.wait(now);
                if started {
                    playing.sounding = true;
                    self.push(Op::Sound(Part::Lose), now);
                }
                due
            }
            None => smack_wait(&mut playing.smack, now, period, self.bugs),
        };
        if !due {
            self.state = State::Playing(playing);
            return;
        }
        self.push(Op::Frame(Part::Lose, done), now);
        if let Some(sound) = playing.sound.as_mut() {
            sound.frame(now);
        }
        if done + 1 >= header.frames {
            // The last frame: decoded, not shown; the clip closed (its sound cut), the fade.
            if playing.sounding {
                self.push(Op::Closed(Part::Lose), now);
            }
            self.fade(now);
        } else {
            self.push(Op::Show(Part::Lose), now);
            playing.done = done + 1;
            self.state = State::Playing(playing);
        }
    }

    /// The end's fade begins at `now`: its first step shown.
    fn fade(&mut self, now: u32) {
        self.push(Op::Fade(0), now);
        self.state = State::Fading { step: 0, at: now };
    }

    /// An input that ends the clip (a key down but F4, a left or a right press) at the clock's last
    /// reading: the clip stopped (its sound cut) and the fade. Nothing before the clip plays (the
    /// sleep's inputs are flushed) or after.
    pub fn skip(&mut self) -> Did {
        let now = self.last;
        let State::Playing(playing) = self.state else {
            return Did::default();
        };
        if playing.sounding {
            self.push(Op::Quiet(Part::Lose), now);
        }
        self.skipped = true;
        self.fade(now);
        Did::CHANGED
    }

    /// The music ended (or stopped): the screen done if it waited for it.
    pub fn music_ended(&mut self) -> Did {
        if !matches!(self.state, State::Music) {
            return Did::default();
        }
        self.state = State::Ended;
        Did {
            ended: Some(Ended::Done),
            ..Did::default()
        }
    }

    /// A key down named `by` (the adapter's name): every key but F4 ends the clip
    /// ([`super::start::key_skips`]).
    pub fn key(&mut self, by: &str) -> Did {
        if super::start::key_skips(by) {
            self.skip()
        } else {
            Did::default()
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
