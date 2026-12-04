//! The won scenario's screen, its score and the high score's entry (E27 M5 T6b;
//! `docs/epics/E27-design.md` §5.5, §5.6, §5.3; decisions 80, 109, 111, 112; CLT-Q99, CLT-Q100,
//! CLT-Q105): after play's end fade (`super::play::Ending`) for a game the screen's player won,
//! clip 35 over the whole screen with the score's ten texts over each frame, "Win Scenario"
//! looping, then the name's entry over the last frame, the fade, and High Scores with the new row.
//!
//! - **The open** (`scenario_win_screen` 0x4F3F60): the mouse hidden; clip 35 opened at (0, 0) in
//!   its own size, playing on, its frames not shown by the tick (`video_play_in_dialog`: its
//!   table entry's flags all clear, so `HSANIM.SMK` then its loop `HSLOOP.SMK`, Smacker always);
//!   "Win Scenario" looping (the caller's, [`Won::take_music`]). Then `scenario_score_screen`
//!   0x4F3AB0: the clip's frame 0 decoded (`video_redraw_any`), the ten texts drawn over it
//!   (`HiScore.fnt`, colour 0x119, alignment 5: per column *i* from 0 to 4 its label in (160 *i*,
//!   450, 160, 100) and its value in (160 *i*, 540, 160, 50): the days, the base, the
//!   difficulty's name, the final score, the rank's text), the whole screen shown. On the
//!   harness's frozen clock this is the end fade's black's reading (*recorded*, `end-conquest`'s
//!   `score` at 1 300).
//! - **The clip** (`smacker_tick` 0x598EB0, ticked as the start's: [`super::start`]'s module doc,
//!   "The frames' times"): `SmackWait`'s first call at the open sets the first due time a frame
//!   time later; that tick decodes frame 0 again, so frame *k* of `hsAnim` shows at the open +
//!   100 (*k* + 1) ms (*recorded*). Each frame due gets the ten texts drawn over it in the back
//!   buffer, then `video_show` shows the clip's rectangles. At `hsAnim`'s last frame the tick
//!   closes it and the loop takes over (the table's +9 clear: nothing decoded), so its last
//!   frame's texts are drawn but `video_show` shows the loop's rectangles, none yet: that frame
//!   never reaches the screen (*recorded*: none at 14 800). The loop's first `SmackWait` is at
//!   the same reading, its frame 0 a frame time later; its last frame is followed by its ring
//!   frame (the first frame's picture), then its second frame and on
//!   (`h3_smacker::Reader::ring_back`). Both slips are CLT-Q31's class (the result window's
//!   Bink clip: fixed, the original's for the comparisons only): in the client's profile frame 1
//!   is due a frame time after the open and `hsAnim`'s last frame shows ([`Bugs::Fixed`]).
//! - **The inputs** (the score screen's loop, `input_next_message`): a key down but F4 (scan code
//!   0x3E), a left or right press or release (8, 0x10, 0x20, 0x40) ends the screen at once,
//!   before that reading's frame (no first-run guard). Every clip stops (`video_stop_all`: its
//!   sound cut).
//! - **The entry** (`high_score_entry` 0x4E91D0, design §5.6; the caller's dialog of the layout,
//!   [`WonLook::entry`]): the dialog at (284, 194), 232 × 212 with its shadow, over the score
//!   screen's last frame as shown; the mouse shown (the default arrow); the name's edit with the
//!   focus, at most 40 characters, opening with the screen's player's name ([`Won::entry_name`]:
//!   a hot seat's typed name; a single scenario's empty in the original's profile, its colour's
//!   name always in the client's, which has no player-name setting: CLT-Q100 (b), decision 113);
//!   OK (and its hotkey Enter) ends
//!   the dialog when the edit holds a name, an empty name nothing; no Escape, no Cancel; the
//!   status line empty (no item sets it). The edit takes its keys by scan code in the original's
//!   profile, the window's text input and the key table's edit keys in the client's
//!   (as the Multiplayer dialog's, [`super::multiplayer`]); the status line's box filled black
//!   before its text, as the Multiplayer dialog's (*recorded*).
//! - **The end** (back in `scenario_win_screen`): the row written (the caller's,
//!   [`Won::record`]: `super::scores::Scores::enter`), the mouse shown and the window manager's
//!   fade (0x602C50 (1, 4, 0) → `screen_fade_out`) at the click's reading: the back buffer (the
//!   score screen's last frame, the dialog gone) at full, half and a quarter of each channel's
//!   level, each step 50 ms of the clock after the last began, then black, the cursor over it
//!   unfaded; at the black High Scores ([`Ended::Done`], `game_main` 0x4EFF2B: `high_scores_show`
//!   on the entry's tab, its row in colour 8). "Win Scenario" plays on through the entry and High
//!   Scores (the caller's music).
//!
//! Pure: the clock's readings are the caller's; what the screen does to the game's buffers is a
//! list of [`Op`]s on clip 35's parts ([`Part::Win`], [`Part::WinLoop`]), which a
//! [`super::start::Picture`] made by `Picture::win` carries out, the texts ([`Op::Texts`]:
//! [`Won::texts`]) and the entry's dialog ([`Won::entry_draws`]) drawn by the caller.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use h3_ui::edit::{Edit, Scan};
use h3_ui::input::Input;
use h3_ui::ui::{Dialog, Draw, Label, Shown};
use serde::Deserialize;

use super::Ended;
use super::keys::{Command, Context};
use super::menu::{Arrow, Did, Hovers};
use super::scores::{Record, Tab, creature_of};
use super::start::{FADE_STEP, Header, Op, Pace, Part, SmackSchedule, SmackSound, smack_wait};

/// The name's edit (501).
pub const NAME: u16 = 501;
/// The entry's OK (503: Enter).
pub const OK: u16 = 503;
/// The entry's status line (504: no item sets it).
pub const STATUS: u16 = 504;
/// The congratulation's text (GENRLTXT 97; the original's id −1, the client's own).
pub const TEXT: u16 = 250;
/// The name's room with its terminator (`high_score_name_edit_create` 0x4E96A0: 40 letters).
pub const LIMIT: usize = 41;
/// The difficulties' factors in percent (`difficulty_score_factors` 0x67F558 × 100: the
/// record's +0x5C), Easy to Impossible.
pub const PERCENT: [i32; 5] = [80, 100, 130, 160, 200];
/// The rank's text's creatures: a creature of 0 to 150 gives its name (`scenario_win_screen`
/// 0x4F410B), another none.
const CREATURES: core::ops::RangeInclusive<i32> = 0..=150;

/// The won screen's look (the shell's layout `[won]`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WonLook {
    /// The texts' font: `HiScore.fnt`.
    pub font: String,
    /// The palette its colours come from.
    pub font_palette: String,
    /// The text drawer's colour: 0x119.
    pub colour: u32,
    /// The text drawer's alignment: 5 (centred both ways).
    pub align: u32,
    /// The columns' step and width: 160, 160.
    pub columns: [i32; 2],
    /// The labels' top edge and height: 450, 100.
    pub labels: [i32; 2],
    /// The values' top edge and height: 540, 50.
    pub values: [i32; 2],
    /// The entry's dialog (`high_score_entry_vtable` 0x63EBBC): `HighName.pcx`, the name's edit
    /// (a label), the congratulation, OK, the status line; its shadow.
    pub entry: Dialog,
}

/// The screen's texts, laid out by the caller: the user's tables'.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texts {
    /// The columns' labels (GENRLTXT 439, 440, 441, 442, 677).
    pub labels: [String; 5],
    /// The difficulties' names, Easy to Impossible (`difficulty_names` 0x6A77EC).
    pub difficulties: [String; 5],
    /// The entry's congratulation (GENRLTXT 97).
    pub entry: String,
    /// Each creature's name by its id, for the rank's text (the creatures' table's +0x14).
    pub creatures: Vec<(i32, String)>,
    /// High Scores' pairs of a score and the creature it earns (`high_score_creatures` 0x67F1FC,
    /// the layout's).
    pub ranks: Vec<[i32; 2]>,
    /// The colours' names, red first (`PlColors.txt`, its first letter upper case): a single
    /// scenario's name in the client's profile (CLT-Q100 (b); the caller's, [`Won::colour`]).
    pub colours: Vec<String>,
}

/// What the game's end gives the screen (E27 M5 T6b: the engine's score, E10 T10c; in a replay
/// the recipe's end facts, `over:won`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Victory {
    /// The days played (the game's day, from 1).
    pub days: i32,
    /// The base score (GAM-SCO-001).
    pub base: i32,
    /// The final score (GAM-SCO-002).
    pub total: i32,
    /// The difficulty, 0 Easy to 4 Impossible.
    pub difficulty: u8,
    /// The name the entry opens with.
    pub name: String,
    /// The land: the map's name (empty when none).
    pub land: String,
}

/// A part of clip 35 as it plays: its header, the frames let through so far, `SmackWait`'s
/// schedule or the sound's clock, and whether its sound plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Playing {
    part: Part,
    header: Header,
    /// Its frame time in 10 µs.
    period: u32,
    done: u32,
    smack: SmackSchedule,
    sound: Option<SmackSound>,
    sounding: bool,
    /// The original's first due tick: frame 0 decoded again (the open decoded it), nothing new.
    again: bool,
}

/// Where the screen is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// Not opened yet: its first reading opens it.
    Closed,
    /// The score screen over the clip.
    Playing(Playing),
    /// The score screen over a clip that ran out or did not open.
    Still,
    /// The name's entry over the last frame shown.
    Entry,
    /// The end's fade: its last step and when it began.
    Fading { step: u8, at: u32 },
    /// Done: High Scores next.
    Ended,
}

/// A clip's part: its header and its sound's bytes a second (none: silent).
pub type Clip = (Option<Header>, Option<u32>);

/// A part that opens: its Smacker header and frame time, its sound's bytes a second.
type Opens = Option<(Header, u32, Option<u32>)>;

/// The won screen (module doc).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Won {
    look: WonLook,
    texts: Texts,
    clips: [Opens; 2],
    bugs: Bugs,
    victory: Victory,
    state: State,
    ops: Vec<Op>,
    times: Vec<u32>,
    music_due: bool,
    /// The clock's last reading (an input comes at it).
    last: u32,
    hovers: Hovers,
    name: Edit,
    shown: Shown,
    input: Input,
}

impl Won {
    /// The screen before its open: its `look` and `texts`, clip 35's `hsAnim` and `hsloop`
    /// (`clips`: each a Smacker header, none for one that does not open, with its sound on its
    /// track's bytes a second), the profile `bugs` and the menus' last items `hovers`; no
    /// victory yet ([`Won::with_victory`]).
    #[must_use]
    pub fn new(look: WonLook, texts: Texts, clips: [Clip; 2], bugs: Bugs, hovers: Hovers) -> Self {
        let clips = clips.map(|(header, sound)| match header {
            Some(
                h @ Header {
                    pace: Pace::Smacker(period),
                    ..
                },
            ) => Some((h, period, sound)),
            _ => None,
        });
        let mut shown = Shown::default();
        shown.texts.insert(STATUS, String::new());
        Self {
            look,
            texts,
            clips,
            bugs,
            victory: Victory::default(),
            state: State::Closed,
            ops: Vec::new(),
            times: Vec::new(),
            music_due: false,
            last: 0,
            hovers,
            name: Edit::new("", LIMIT),
            shown,
            input: Input::new(bugs),
        }
    }

    /// The screen with clip 35's parts `clips` (each a Smacker header, none for one that does
    /// not open, with its sound's bytes a second, none: silent).
    #[must_use]
    pub fn with_clips(self, clips: [Clip; 2]) -> Self {
        Self::new(self.look, self.texts, clips, self.bugs, self.hovers).with_victory(self.victory)
    }

    /// Clip 35's parts as given ([`Won::new`]'s; a Bink header's part none).
    fn given(&self) -> [Clip; 2] {
        self.clips
            .map(|part| part.map_or((None, None), |(header, _, sound)| (Some(header), sound)))
    }

    /// The screen for `victory` (the game's end: the score, the name, the land).
    #[must_use]
    pub fn with_victory(mut self, victory: Victory) -> Self {
        self.victory = victory;
        self
    }

    /// The screen as it opens (the menus' template, never clocked itself) with the menus' last
    /// items `hovers`: the default arrow for the entry (`high_score_entry`'s).
    #[must_use]
    pub fn opened(&self, hovers: Hovers) -> Self {
        Self::new(
            self.look.clone(),
            self.texts.clone(),
            self.given(),
            self.bugs,
            Hovers {
                arrow: Arrow::Default,
                ..hovers
            },
        )
        .with_victory(self.victory.clone())
    }

    /// What the screen did to the game's buffers so far, in order.
    #[must_use]
    pub fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// When each of [`Won::ops`] was done (the clock's ms).
    #[must_use]
    pub fn op_times(&self) -> &[u32] {
        &self.times
    }

    /// Whether the screen opened.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        !matches!(self.state, State::Closed)
    }

    /// Whether the name's entry shows (over the score screen's last frame).
    #[must_use]
    pub const fn entering(&self) -> bool {
        matches!(self.state, State::Entry)
    }

    /// Whether the name's entry ended (its OK with a name: the fade and after), so
    /// [`Won::record`] is the new row (E27 M5 T7, C2: High Scores enters none before;
    /// *provisional*, the agent's name).
    #[must_use]
    pub const fn entered(&self) -> bool {
        matches!(self.state, State::Fading { .. } | State::Ended)
    }

    /// Whether the cursor shows: from the entry on (the mouse hidden over the score screen).
    #[must_use]
    pub const fn cursor(&self) -> bool {
        matches!(
            self.state,
            State::Entry | State::Fading { .. } | State::Ended
        )
    }

    /// "Win Scenario" to start (once, at the open, looping): the caller's music.
    pub fn take_music(&mut self) -> bool {
        core::mem::take(&mut self.music_due)
    }

    /// The menus' last items carried on to the next screen.
    #[must_use]
    pub const fn hovers(&self) -> Hovers {
        self.hovers
    }

    /// The victory shown.
    #[must_use]
    pub const fn victory(&self) -> &Victory {
        &self.victory
    }

    /// The colour `colour`'s name ([`Texts::colours`]), empty past them.
    #[must_use]
    pub fn colour(&self, colour: u8) -> &str {
        self.texts
            .colours
            .get(usize::from(colour))
            .map_or("", String::as_str)
    }

    /// The name as the edit holds it.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.text()
    }

    /// The name the entry opens with ([`Victory::name`]; E27 M5 T6b, decisions 112, 113,
    /// CLT-Q100 (b); moved here from the adapter at E27 M5 T7, C7; *provisional*, the agent's
    /// name): the screen player's (`colour`, the score's; none: the first colour `names` names,
    /// else the setup's first human, `first_human`) typed name (`names` by colour: a hot seat's),
    /// its first letter upper case (`player_display_name` 0x4BADB0); with none, empty in the
    /// original's profile and the colour's name ([`Won::colour`]) in the client's, which has no
    /// player-name setting.
    #[must_use]
    pub fn entry_name(
        &self,
        names: &[Option<String>],
        colour: Option<u8>,
        first_human: Option<u8>,
    ) -> String {
        let named = |c: u8| names.get(usize::from(c)).cloned().flatten();
        let colour = colour
            .or_else(|| (0..8).find(|&c| named(c).is_some()))
            .or(first_human);
        match colour.and_then(named) {
            Some(name) => {
                let mut chars = name.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(chars).collect()
                })
            }
            None if self.bugs == Bugs::Original => String::new(),
            None => colour
                .map(|c| String::from(self.colour(c)))
                .unwrap_or_default(),
        }
    }

    /// The new row of High Scores' scenarios' tab (`high_score_entry`'s record): the name, the
    /// land, the days and the final score. The percent ([`PERCENT`]) and the cheat flag are the
    /// original's file's, not the client's (*provisional*, design §5.8).
    #[must_use]
    pub fn record(&self) -> Record {
        Record {
            player: String::from(self.name.text()),
            land: self.victory.land.clone(),
            days: self.victory.days,
            score: self.victory.total,
        }
    }

    /// The rank's text (`high_score_creature` of the final score on the scenarios' tab): its
    /// creature's name, its first letter upper case; empty for none or a creature past 150.
    #[must_use]
    pub fn rank(&self) -> String {
        let name = creature_of(&self.texts.ranks, self.victory.total, Tab::Scenarios)
            .filter(|c| CREATURES.contains(c))
            .and_then(|c| self.texts.creatures.iter().find(|(id, _)| *id == c))
            .map(|(_, name)| name.as_str())
            .unwrap_or_default();
        let mut chars = name.chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(chars).collect()
        })
    }

    /// The ten texts drawn over each frame ([`Op::Texts`]): per column its label, then its
    /// value.
    #[must_use]
    pub fn texts(&self) -> Vec<Draw> {
        let look = &self.look;
        let victory = &self.victory;
        let difficulty = self
            .texts
            .difficulties
            .get(usize::from(victory.difficulty))
            .cloned()
            .unwrap_or_default();
        let values = [
            format!("{}", victory.days),
            format!("{}", victory.base),
            difficulty,
            format!("{}", victory.total),
            self.rank(),
        ];
        let [step, width] = look.columns;
        let item = |[_, height]: [i32; 2]| Label {
            id: 0,
            at: [0, 0],
            size: [width, height],
            font: look.font.clone(),
            font_palette: look.font_palette.clone(),
            colour: look.colour,
            align: look.align,
            hint: None,
            repeat: None,
        };
        let mut draws = Vec::new();
        for (i, (label, value)) in self.texts.labels.iter().zip(values).enumerate() {
            let x = step.saturating_mul(i32::try_from(i).unwrap_or(0));
            for (text, at) in [(label.clone(), look.labels), (value, look.values)] {
                draws.push(Draw::Label {
                    item: item(at),
                    x,
                    y: at[0],
                    text,
                    disabled: false,
                });
            }
        }
        draws
    }

    /// The entry's dialog with its shadow, its edit drawn as an edit, while it shows.
    #[must_use]
    pub fn entry_draws(&self, players: &str) -> Vec<Draw> {
        if !self.entering() {
            return Vec::new();
        }
        let mut shown = self.shown.clone();
        shown.texts.insert(TEXT, self.texts.entry.clone());
        let mut draws = Vec::new();
        for draw in self.look.entry.draws(&shown, players) {
            // The status line's box filled before its text (`text_item_draw` 0x5BC5F0 with its
            // background, as the Multiplayer dialog's: *recorded*, `end-conquest`'s `entry`).
            if let Draw::Label { item, x, y, .. } = &draw
                && item.id == STATUS
            {
                draws.push(Draw::Fill {
                    rect: [*x, *y, item.size[0], item.size[1]],
                    palette: item.font_palette.clone(),
                    entry: super::multiplayer::STATUS_BACKGROUND,
                });
            }
            draws.push(draw);
        }
        self.name.place(NAME, &mut draws);
        draws
    }

    fn push(&mut self, op: Op, now: u32) {
        self.ops.push(op);
        self.times.push(now);
    }

    /// A part's clip as it starts: none when it does not open.
    fn playing(&self, part: Part, done: u32) -> Option<Playing> {
        let (header, period, sound) = self.clips[usize::from(part == Part::WinLoop)]?;
        Some(Playing {
            part,
            header,
            period,
            done,
            smack: SmackSchedule::default(),
            sound: sound.map(|rate| SmackSound::new(rate, period)),
            sounding: false,
            again: false,
        })
    }

    /// The shell's clock is `now` (a reading at or after the last): the open at the first, then
    /// what is due (the clip's frames, the fade's steps). Whether what shows changed, and the end
    /// (at the fade's black).
    pub fn clock(&mut self, now: u32) -> Did {
        self.last = now;
        let before = self.ops.len();
        let mut did = Did::default();
        loop {
            let state = self.state;
            match state {
                State::Closed => {
                    // The redraw's frame 0 (none: the black, no clip), the texts, the whole
                    // screen; the music asked for.
                    self.music_due = true;
                    match self.playing(Part::Win, 1) {
                        Some(mut playing) => {
                            self.push(Op::Frame(Part::Win, 0), now);
                            playing.again = self.bugs == Bugs::Original;
                            self.state = State::Playing(playing);
                        }
                        None => {
                            self.push(Op::Black, now);
                            self.state = State::Still;
                        }
                    }
                    self.push(Op::Texts, now);
                    self.push(Op::ShowAll, now);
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
                            self.state = State::Ended;
                            did.ended = Some(Ended::Done);
                        }
                    }
                }
                State::Still | State::Entry | State::Ended => break,
            }
            if self.state == state {
                break;
            }
        }
        did.changed = self.ops.len() > before;
        did
    }

    /// One tick of the clip at `now` (`smacker_tick`): a frame let through when due, the texts
    /// over it, shown; at `hsAnim`'s end the loop taking over.
    fn tick(&mut self, mut playing: Playing, now: u32) {
        let part = playing.part;
        let due = match playing.sound.as_mut() {
            Some(sound) => {
                let (due, started) = sound.wait(now);
                if started {
                    playing.sounding = true;
                    self.push(Op::Sound(part), now);
                }
                due
            }
            None => smack_wait(&mut playing.smack, now, playing.period, self.bugs),
        };
        if !due {
            self.state = State::Playing(playing);
            return;
        }
        if let Some(sound) = playing.sound.as_mut() {
            sound.frame(now);
        }
        if playing.again {
            // The original's frame 0 decoded again: the same picture shown again.
            playing.again = false;
            self.push(Op::Texts, now);
            self.push(Op::Show(part), now);
            self.state = State::Playing(playing);
            return;
        }
        // The loop's track again at each pass after its first (*provisional*: the DLL plays each
        // frame's sound as the frames go, the ring frame's the first's).
        if part == Part::WinLoop
            && playing.sounding
            && playing.done > 0
            && playing.done.is_multiple_of(playing.header.frames)
        {
            self.push(Op::Sound(part), now);
        }
        self.push(Op::Frame(part, playing.done), now);
        self.push(Op::Texts, now);
        let last = part == Part::Win && playing.done + 1 >= playing.header.frames;
        if !last || self.bugs == Bugs::Fixed {
            self.push(Op::Show(part), now);
        }
        if !last {
            playing.done += 1;
            self.state = State::Playing(playing);
            return;
        }
        // `hsAnim` closed, its sound cut there (CLT-Q125's class: the original's; the
        // client's plays it out), the loop taking over at this reading.
        if playing.sounding {
            self.push(Op::Closed(part), now);
        }
        self.state = self
            .playing(Part::WinLoop, 0)
            .map_or(State::Still, State::Playing);
    }

    /// An input that ends the score screen (a key down but F4, a left or a right press or
    /// release) at the clock's last reading: the clip stopped (its sound cut), the entry over
    /// the last frame shown.
    fn skip(&mut self) -> Did {
        let now = self.last;
        match self.state {
            State::Playing(playing) => {
                if playing.sounding {
                    self.push(Op::Quiet(playing.part), now);
                }
            }
            State::Still => {}
            _ => return Did::default(),
        }
        self.name = Edit::new(&self.victory.name, LIMIT);
        self.name.set_focus(true);
        self.state = State::Entry;
        Did::CHANGED
    }

    /// The fade begins at the clock's last reading (the click that ended the entry): its first
    /// step, the back buffer at full.
    fn fade(&mut self) {
        let now = self.last;
        self.push(Op::Fade(0), now);
        self.state = State::Fading { step: 0, at: now };
    }

    /// The entry's click `clicked` (OK, by the mouse or Enter): the dialog ends when the edit
    /// holds a name (`high_score_entry_command` 0x4E9790), else nothing.
    fn clicked(&mut self, changed: bool, clicked: Option<u16>) -> Did {
        if clicked == Some(OK) && !self.name.text().is_empty() {
            self.fade();
            return Did::CHANGED;
        }
        Did {
            changed,
            ..Did::default()
        }
    }

    /// Whether the name's edit takes the window's text input (the client's profile, while the
    /// entry shows).
    #[must_use]
    pub const fn typing(&self) -> bool {
        matches!(self.bugs, Bugs::Fixed) && self.entering()
    }

    /// Where a key down is asked for its command, in order: the edit's own keys while it types,
    /// then the entry's.
    #[must_use]
    pub fn contexts(&self) -> Vec<Context> {
        if self.typing() {
            alloc::vec![Context::Edit, Context::Entry]
        } else {
            alloc::vec![Context::Entry]
        }
    }

    /// A character the window's text input typed (the client's profile): to the name's edit.
    pub fn typed(&mut self, c: char) -> Did {
        if !self.typing() {
            return Did::default();
        }
        let before = self.name.clone();
        self.name.typed(c);
        Did {
            changed: self.name != before,
            ..Did::default()
        }
    }

    /// The mouse moved to `point`: OK held follows it.
    pub fn moved(&mut self, point: [i32; 2]) -> Did {
        if !self.entering() {
            return Did::default();
        }
        Did::held(self.input.moved(&self.look.entry, &mut self.shown, point))
    }

    /// The left button pressed at `point`: the score screen ended, or OK held.
    pub fn press(&mut self, point: [i32; 2]) -> Did {
        if !self.entering() {
            return self.skip();
        }
        Did::held(self.input.press(&self.look.entry, &mut self.shown, point))
    }

    /// The left button released: the score screen ended, or OK clicked.
    pub fn release(&mut self) -> Did {
        if !self.entering() {
            return self.skip();
        }
        let did = self.input.release(&mut self.shown);
        self.clicked(did.changed, did.clicked)
    }

    /// The right button pressed: the score screen ended (the entry has no popup).
    pub fn right(&mut self) -> Did {
        if self.entering() {
            return Did::default();
        }
        self.skip()
    }

    /// The right button released: the score screen ended, or OK held released as by the left.
    pub fn right_release(&mut self) -> Did {
        if !self.entering() {
            return self.skip();
        }
        let did = self.input.right_release(&mut self.shown);
        self.clicked(did.changed, did.clicked)
    }

    /// A key down named `by`: over the score screen every key but F4 ends it
    /// ([`super::start::key_skips`]); over the entry the edit takes it first (by `scan` in the
    /// original's profile, by `command` in the client's, [`Won::contexts`]), Enter presses OK.
    pub fn key(&mut self, scan: Option<Scan>, command: Option<Command>, by: &str) -> Did {
        if !self.entering() {
            return if super::start::key_skips(by) {
                self.skip()
            } else {
                Did::default()
            };
        }
        let taken = match (self.bugs, command) {
            (Bugs::Original, _) => scan.is_some_and(|s| self.name.key(s)),
            (Bugs::Fixed, Some(Command::Edit(caret))) => self.name.caret_key(caret),
            (Bugs::Fixed, _) => false,
        };
        if taken {
            return Did::CHANGED;
        }
        match command {
            Some(Command::Dialog(OK)) => Did::held(self.input.key(&mut self.shown, OK, by)),
            _ => Did::default(),
        }
    }

    /// The key `by` released: OK's hotkey clicks it.
    pub fn key_up(&mut self, by: &str) -> Did {
        if !self.entering() {
            return Did::default();
        }
        let did = self.input.key_up(&mut self.shown, by);
        self.clicked(did.changed, did.clicked)
    }
}

#[cfg(test)]
pub(crate) mod tests;
