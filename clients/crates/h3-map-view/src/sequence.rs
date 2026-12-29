//! The map's recorded sequences (E24 M2, *provisional*; the epic's M2 decision):
//! `clients/map/sequences.toml`, as the harness plays them in the original (`h3map.py frames`,
//! the runbook's "The map's sequences"): each a situation of `clients/map/situations/`, the time
//! it runs to, the options the original holds and the inputs at their milliseconds, the keys by
//! xdotool's names. [`Sequence::actions`] turns the inputs into the viewer's actions
//! ([`crate::timeline::Action`]) by the original's default keys (design §3.4): Ctrl and a direction
//! key scroll the view, a direction key alone steps the selected hero, a key's release does
//! nothing; since E24 M3 T6b1 a panel button's letter presses the button and its release clicks
//! it, and the left button's press and release come apart; since E24 M4 T1a a message box's Enter
//! and Escape press its OK and its Cancel, since E24 M4 T2c the keys 1 and 2 choose a level-up's
//! offer, since E24 M6 T5e the right button's press and release (the pointer moved there first: a
//! cast's target dialog cancelled). A walk's paths are the original's, from the recorded timeline ([`Sequence::paths`]),
//! and its hero the live part's ([`selected`]): M2's walks are scripted (the epic's M2 decision).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_ui::edit::Caret;
use h3_ui::message::Key;
use serde::Deserialize;

use crate::live::{Arrow, Live, LiveHero, Selected};
use crate::tables::{HERO_SPEEDS, SCROLL_SPEEDS};
use crate::timeline::{Action, Asked, Direction, Hero, Hotkey};

/// The file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sequences {
    /// The sequences in the file's order.
    pub sequence: Vec<Sequence>,
}

/// What the original's own generator drew in a recording, for the comparison alone (E24 L9b; play
/// draws its own): the harness accepts it, the viewer shows it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drew {
    /// The first pickup's sound, by its place among the seven (`artifact_pickup_remove` 0x49E170).
    #[serde(default)]
    pub pickup: usize,
    /// An empty Seer's Hut's message, by its place among the three (`seer_hut_visit` 0x573670).
    #[serde(default)]
    pub empty: usize,
}

/// One sequence.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sequence {
    /// Its id (its timeline is `timelines/<id>.txt`).
    pub id: String,
    /// Its situation's id (`situations/<situation>.toml`).
    pub situation: String,
    /// The millisecond it runs to.
    pub ms: u32,
    /// What it shows.
    pub why: String,
    /// The scroll speed the original holds (0 to 2; the original's 1 when its settings hold none).
    pub scroll_speed: Option<usize>,
    /// The hero speed (1 to 4; the original's 2 when its settings hold none: the walk).
    pub hero_speed: Option<usize>,
    /// The selected hero's movement points (the harness writes them; the path's arrows the
    /// original shows tell the walk where they end).
    pub points: Option<u32>,
    /// The points a step left at its end that the visit there took in the same millisecond, [ms,
    /// points] (E24 M8, MCL-Q92 (a), design-m8 §8.62: the Swan Pond's bar under its box): memory,
    /// read once a millisecond, holds the visit's alone.
    pub stepped: Option<(u32, i32)>,
    /// The status window's kind the harness asks at 0 and its end, [kind, ms] (E24 M3 T5b2,
    /// design §4.9: 1 the date's, 2 the kingdom's; built afresh by 0's redraw).
    pub status: Option<[u32; 2]>,
    /// Move Reminder's setting (E24 M4 T1a, design §5.1: 1, End Turn asks while a hero can still
    /// move; 0 or none, the harness's settings, it does not).
    pub move_reminder: Option<u32>,
    /// Quick Combat's setting (E24 M8 T6c's harness, 1 on; E24 L4): the record tells a battle hidden,
    /// so the viewer only accepts it.
    pub quick_combat: Option<u32>,
    /// Whether the viewer draws it yet (E24 M7 T6c2: none or true; false for one recorded before
    /// the viewer draws what it shows, which the harness's `drawn` passes by).
    pub drawn: Option<bool>,
    /// The engine's two offers written into Red's tavern before 0 (E24 M6 T9, design-m6 §6.59: a
    /// map Tavern's hire; the harness's: the viewer plays none of it).
    #[serde(default)]
    pub offers: Option<bool>,
    /// The rolls the harness forces (E24 M4 T1a: the week's and the month's draws by name, each
    /// draw's value): the viewer takes their outcome from the live part's `[[turn]]`, so it only
    /// accepts them.
    pub rolls: Option<BTreeMap<String, i64>>,
    /// What the original's generator drew in the recording that no fact at 0 tells ([`Drew`]).
    #[serde(default)]
    pub drew: Drew,
    /// Computer Walk Speed (E24 M4 T1b2, design §5.2: 2 to 5 as the harness writes it; none, the
    /// harness's settings' 3).
    pub computer_speed: Option<usize>,
    /// Blackout Computer (0 or 1; none 0).
    pub blackout: Option<u32>,
    /// The generator's seed the harness sets (E24 M4 T1b1: a computer's draws): the viewer takes
    /// their outcome from the recording, so it only accepts it.
    pub seed: Option<u32>,
    /// The inputs in time order.
    #[serde(default)]
    pub inputs: Vec<Input>,
    /// A scripted game's engine commands (E24 M4 T4a1, design §5.12: one per line as `h3
    /// adventure run --script` reads them): `h3map.py` makes the whole game's record the viewer
    /// plays the sequence from (`sequences <id> --record`, T4a2); the viewer reads only the
    /// record.
    #[serde(default)]
    pub script: Vec<String>,
    /// The engine's seed of a scripted game (E24 M4 T4b1, design §5.14: `h3 adventure run
    /// --seed`), one whose draws are the original's under [`Sequence::seed`]: the viewer reads
    /// only the record, so it only accepts it.
    pub engine_seed: Option<u64>,
    /// The battle step's plan (E24 M4 T5a, design §5.19: `h3adv.fight`'s, `"auto"` or
    /// `"retreat"`, or a list of them, one per battle): the harness plays the original's battle
    /// by it; the viewer plays the record's (E24 M4 T5b2), so it only accepts it.
    pub battle: Option<BattlePlan>,
    /// The seed the original's generator takes again at each battle's result window (E24 L4, the
    /// harness's; [`Sequence::engine_seed`] the engine's): the viewer only accepts it.
    pub battle_seed: Option<u32>,
    /// A hot seat's humans' names from Red on (E24 M5 T5, design §5.31: the situation's colours
    /// with a hero in their order, the first ones; the rest computers): each human's hand-over
    /// asks for its seat by its name ([`Sequence::names`]). None: a single human's game.
    pub hot_seat: Option<Vec<String>>,
    /// A hot seat's turn duration (`turndur.txt`'s record, 0 to 10, [`UNLIMITED`] none; E24 M5
    /// T5): a timed turn's clock runs from each human's start ([`Sequence::timed`]).
    pub duration: Option<u8>,
    /// A hot seat's game's start (E24 M5 T5, `seat-start`): its 0 is the first human's cover with
    /// its box, the map under it its own.
    #[serde(default)]
    pub start: bool,
    /// A sound run (E24 M4 T1b2's harness; read since E24 M5 T5 part three): the original waits
    /// for its samples (the hand-over's `NewWeek.wav`), and its samples are compared
    /// (`timelines/<id>-sounds.txt`).
    #[serde(default)]
    pub sound: bool,
}

/// `turndur.txt`'s record of an unlimited turn (E24 M5 T5: the harness's `DURATION_UNLIMITED`).
pub const UNLIMITED: u8 = 10;

/// A sequence's battle plan (E24 M4 T5b2): one plan, or one per battle in order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum BattlePlan {
    /// The plan of its battle, or of each.
    One(Plan),
    /// A plan per battle.
    Each(Vec<Plan>),
}

/// One battle's plan (`h3adv.fight`'s): a word (`"auto"`, `"retreat"`, `"attack"`), or since E24
/// M5 T6c a table (`{ attack = "Skeleton", by = "attacker", then = "attack" }`: a battle of two
/// humans, which Auto Combat does not play), its words or lists of words by key.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Plan {
    /// A word.
    Word(String),
    /// A table.
    Table(BTreeMap<String, PlanValue>),
}

/// A table plan's value (E24 M5 T6c): a word, or a list of words (`attack`'s creatures).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum PlanValue {
    /// A word.
    Word(String),
    /// A list of words.
    Words(Vec<String>),
}

/// One input: at a millisecond, exactly one of a key pressed or released, the pointer moved, a
/// click.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    /// The millisecond (1 to the sequence's `ms`).
    pub at: u32,
    /// A key pressed (xdotool's name, `ctrl+` holding Control with it).
    pub keydown: Option<String>,
    /// A key released.
    pub keyup: Option<String>,
    /// The pointer moved to a point of the frame.
    pub pointer: Option<[i32; 2]>,
    /// The left button clicked at a point.
    pub click: Option<[i32; 2]>,
    /// The left button pressed at a point (E24 M3 T6b1).
    pub press: Option<[i32; 2]>,
    /// The left button released at a point (E24 M3 T6b1).
    pub release: Option<[i32; 2]>,
    /// The right button pressed at a point (E24 M6 T5e, design-m6 §6.27).
    pub rpress: Option<[i32; 2]>,
    /// The right button released at a point (E24 M6 T5e).
    pub rrelease: Option<[i32; 2]>,
}

/// The scroll speed when a sequence gives none (`settings_read` 0x50B7B0: any value but 0 to 2 is
/// 1).
pub const DEFAULT_SCROLL_SPEED: usize = 1;

/// The hero speed when a sequence gives none (`option_walk_speed` 0x69875C: any value but 1 to 4
/// is 2).
pub const DEFAULT_HERO_SPEED: usize = 2;

/// Computer Walk Speed when a sequence gives none (E24 M4 T1b2: the harness's settings keep the
/// first run's 3).
pub const DEFAULT_COMPUTER_SPEED: usize = 3;

/// The direction keys by xdotool's names (X keysyms), the original's scan codes 72, 73, 77, 81, 80,
/// 79, 75, 71 (`adventure_key_down` 0x408C40, design §3.4): north clockwise to north-west.
const DIRECTION_KEYS: [(&str, Direction); 8] = [
    ("Up", Direction::North),
    ("Prior", Direction::NorthEast),
    ("Right", Direction::East),
    ("Next", Direction::SouthEast),
    ("Down", Direction::South),
    ("End", Direction::SouthWest),
    ("Left", Direction::West),
    ("Home", Direction::NorthWest),
];

impl Sequences {
    /// Parses the file.
    ///
    /// # Errors
    /// The parser's message.
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    /// The sequence of that id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Sequence> {
        self.sequence.iter().find(|s| s.id == id)
    }
}

impl Sequence {
    /// The scroll speed (its own or the default), checked.
    ///
    /// # Errors
    /// A speed out of 0 to 2.
    pub fn scroll_speed(&self) -> Result<usize, String> {
        let speed = self.scroll_speed.unwrap_or(DEFAULT_SCROLL_SPEED);
        if speed >= SCROLL_SPEEDS {
            return Err(format!(
                "{}: the scroll speed {speed} is not 0 to 2",
                self.id
            ));
        }
        Ok(speed)
    }

    /// The hero speed (its own or the default), checked.
    ///
    /// # Errors
    /// A speed out of 1 to 4.
    pub fn hero_speed(&self) -> Result<usize, String> {
        let speed = self.hero_speed.unwrap_or(DEFAULT_HERO_SPEED);
        if !(1..=HERO_SPEEDS).contains(&speed) {
            return Err(format!("{}: the hero speed {speed} is not 1 to 4", self.id));
        }
        Ok(speed)
    }

    /// The status window's kind asked at 0 (E24 M3 T5b2), checked as the harness checks it: 1 or
    /// 2, its end from 1 to 600 000 ms.
    ///
    /// # Errors
    /// Another kind or end.
    pub fn asked(&self) -> Result<Option<Asked>, String> {
        self.status
            .map(|[kind, end]| match (u8::try_from(kind), end) {
                (Ok(kind @ (1 | 2)), 1..=600_000) => Ok(Asked { kind, end }),
                _ => Err(format!(
                    "{}: `status` [{kind}, {end}] is not [1 or 2, 1 to 600000]",
                    self.id
                )),
            })
            .transpose()
    }

    /// Move Reminder's setting (E24 M4 T1a), checked as the harness checks it: 0 or 1 (none 0).
    ///
    /// # Errors
    /// Another value.
    pub fn move_reminder(&self) -> Result<bool, String> {
        match self.move_reminder {
            None | Some(0) => Ok(false),
            Some(1) => Ok(true),
            Some(other) => Err(format!(
                "{}: `move_reminder` {other} is not 0 or 1",
                self.id
            )),
        }
    }

    /// Computer Walk Speed (E24 M4 T1b2), checked: 2 to 4 (5, Blackout's, is not built alone).
    ///
    /// # Errors
    /// Another speed.
    pub fn computer_speed(&self) -> Result<usize, String> {
        let speed = self.computer_speed.unwrap_or(DEFAULT_COMPUTER_SPEED);
        if !(2..=HERO_SPEEDS).contains(&speed) {
            return Err(format!(
                "{}: the computer's speed {speed} is not 2 to 4",
                self.id
            ));
        }
        Ok(speed)
    }

    /// Blackout Computer (E24 M4 T1b2), checked: 0 or 1 (none 0).
    ///
    /// # Errors
    /// Another value.
    pub fn blackout(&self) -> Result<bool, String> {
        match self.blackout {
            None | Some(0) => Ok(false),
            Some(1) => Ok(true),
            Some(other) => Err(format!("{}: `blackout` {other} is not 0 or 1", self.id)),
        }
    }

    /// A hot seat's humans' names (E24 M5 T5), checked as the harness checks them (`h3map.py`'s
    /// `hot_seat_of`): two to eight names of ASCII letters and digits, `duration` 0 to
    /// [`UNLIMITED`] and `start` only with them. None: a single human's game.
    ///
    /// # Errors
    /// What breaks a rule.
    pub fn names(&self) -> Result<Option<&[String]>, String> {
        let Some(names) = &self.hot_seat else {
            if self.duration.is_some() || self.start {
                return Err(format!(
                    "{}: `duration` or `start` without a `hot_seat`",
                    self.id
                ));
            }
            return Ok(None);
        };
        let named = |n: &String| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric());
        if !(2..=8).contains(&names.len()) || !names.iter().all(named) {
            return Err(format!(
                "{}: `hot_seat` is two to eight names of letters and digits",
                self.id
            ));
        }
        if self.duration.is_some_and(|d| d > UNLIMITED) {
            return Err(format!("{}: `duration` is 0 to {UNLIMITED}", self.id));
        }
        Ok(Some(names))
    }

    /// Whether a hot seat's turns are timed (E24 M5 T5: a `duration` but [`UNLIMITED`]): the turn's
    /// clock runs from each human's start to its turn's end (the timeline's `timer` lines).
    #[must_use]
    pub fn timed(&self) -> bool {
        self.hot_seat.is_some() && self.duration.is_some_and(|d| d != UNLIMITED)
    }

    /// Whether the sequence walks a hero (a click, a direction key without Ctrl, the hero's
    /// options): its timeline needs the selected hero ([`selected`]) and its paths, its draws
    /// lift and move that hero ([`selected_index`]).
    #[must_use]
    pub fn walks(&self) -> bool {
        self.hero_speed.is_some()
            || self.points.is_some()
            || self.inputs.iter().any(|i| {
                i.click.is_some()
                    || i.press.is_some()
                    || i.keydown
                        .as_deref()
                        .is_some_and(|k| matches!(key(k), Some((false, _))) || k == SPACE)
            })
    }

    /// The actions at their milliseconds, checked as the harness checks them (`h3map.py`'s
    /// `sequence_inputs`): each input one kind at 1 to `ms`, in time order, a key released only
    /// once pressed, the button likewise (no press or click while it is held: E24 M3 T7b2,
    /// F5-7); here also a key the map takes (a direction key, with or without Ctrl).
    ///
    /// # Errors
    /// What breaks a rule.
    pub fn actions(&self) -> Result<BTreeMap<u32, Vec<Action>>, String> {
        let mut actions: BTreeMap<u32, Vec<Action>> = BTreeMap::new();
        let mut down: Vec<&str> = Vec::new();
        let mut held = false;
        let mut right = false;
        let mut last = 1;
        for input in &self.inputs {
            let failed = |why: &str| format!("{}: the input at {}: {why}", self.id, input.at);
            let kinds = usize::from(input.keydown.is_some())
                + usize::from(input.keyup.is_some())
                + usize::from(input.pointer.is_some())
                + usize::from(input.click.is_some())
                + usize::from(input.press.is_some())
                + usize::from(input.release.is_some())
                + usize::from(input.rpress.is_some())
                + usize::from(input.rrelease.is_some());
            if kinds != 1 {
                return Err(failed(
                    "not exactly one of keydown, keyup, pointer, click, press, release, rpress, \
                     rrelease",
                ));
            }
            if !(last..=self.ms).contains(&input.at) {
                return Err(failed(&format!("out of order or outside 1 to {}", self.ms)));
            }
            last = input.at;
            if input.release.is_some() && !held {
                return Err(failed("the button released, never pressed"));
            }
            if (input.press.is_some() || input.click.is_some()) && held {
                return Err(failed("the button pressed while it is held"));
            }
            if input.press.is_some() || input.release.is_some() {
                held = input.press.is_some();
            }
            if input.rrelease.is_some() && !right {
                return Err(failed("the right button released, never pressed"));
            }
            if input.rpress.is_some() && right {
                return Err(failed("the right button pressed while it is held"));
            }
            // The right button's (E24 M6 T5e): the pointer moved to its point, then its message.
            if let Some((at, press)) = input
                .rpress
                .map(|at| (at, true))
                .or(input.rrelease.map(|at| (at, false)))
            {
                right = press;
                let button = if press {
                    Action::RightPress
                } else {
                    Action::RightRelease
                };
                actions
                    .entry(input.at)
                    .or_default()
                    .extend([Action::Pointer(at), button]);
                continue;
            }
            let action = if let Some(name) = &input.keydown {
                down.push(name);
                match (key(name), hotkey(name), box_key(name)) {
                    (Some((true, direction)), _, _) => Action::Scroll(direction),
                    (Some((false, direction)), _, _) => Action::Step(direction),
                    (None, Some(hotkey), _) => Action::Key(hotkey),
                    (None, None, Some(key)) => Action::BoxKey(key),
                    (None, None, None) => match offer_key(name) {
                        Some(n) => Action::Offer(n),
                        None if name == SPACE => Action::Visit,
                        None if name == NEXT_TOWN => Action::NextTown,
                        None => chat_key(name)
                            .ok_or_else(|| failed(&format!("`{name}`: no key of the map's")))?,
                    },
                }
            } else if let Some(name) = &input.keyup {
                let Some(at) = down.iter().position(|d| d == name) else {
                    return Err(failed(&format!("`{name}` released, never pressed")));
                };
                down.remove(at);
                // Another key's release is a message that does nothing (E24 M3 T6b3: it counts
                // in the input ring).
                match (hotkey(name), box_key(name)) {
                    (Some(hotkey), _) => Action::KeyUp(hotkey),
                    (None, Some(key)) => Action::BoxKeyUp(key),
                    (None, None) => Action::Up,
                }
            } else {
                // Exactly one kind (above): a release when none of the others.
                input
                    .pointer
                    .map(Action::Pointer)
                    .or(input.click.map(Action::Click))
                    .or(input.press.map(Action::Press))
                    .unwrap_or_else(|| Action::Release(input.release.unwrap_or_default()))
            };
            actions.entry(input.at).or_default().push(action);
        }
        Ok(actions)
    }

    /// The paths its clicks show, as the original showed them (M2's scripted walks): for each
    /// click, the first `arrows` line at or after it that lists any, from its recorded timeline
    /// (`h3map.py frames`: `<ms> arrows <x>,<y>,<level>,<arrow> ...`), each path once.
    ///
    /// # Errors
    /// An `arrows` line that does not read.
    pub fn paths(&self, recorded: &str) -> Result<Vec<Vec<Arrow>>, String> {
        let mut lines = Vec::new();
        for line in recorded.lines() {
            let mut words = line.split_whitespace();
            let (Some(t), Some("arrows")) = (words.next(), words.next()) else {
                continue;
            };
            let failed = || format!("{}: the line `{line}` does not read", self.id);
            let t: u32 = t.parse().map_err(|_| failed())?;
            let arrows: Option<Vec<Arrow>> = words.map(arrow).collect();
            lines.push((t, arrows.ok_or_else(failed)?));
        }
        let mut paths: Vec<Vec<Arrow>> = Vec::new();
        for input in self
            .inputs
            .iter()
            .filter(|i| i.click.is_some() || i.press.is_some())
        {
            let shown = lines
                .iter()
                .find(|(t, arrows)| *t >= input.at && !arrows.is_empty());
            if let Some((_, path)) = shown.filter(|(_, p)| !paths.contains(p)) {
                paths.push(path.clone());
            }
        }
        Ok(paths)
    }

    /// The selected hero's movement points memory held, as its recorded timeline shows them (E24
    /// M3 T4b, M3's scripted walks: `h3map.py frames`' `<ms> points <n>` lines), each with its
    /// millisecond, in order: the timeline's [`crate::timeline::Start::points`]; before the one of
    /// its millisecond what the step alone left ([`Sequence::stepped`]).
    ///
    /// # Errors
    /// A `points` line that does not read.
    pub fn points(&self, recorded: &str) -> Result<Vec<(u32, i32)>, String> {
        let mut points = Vec::new();
        for line in recorded.lines() {
            let mut words = line.split_whitespace();
            let (Some(t), Some("points")) = (words.next(), words.next()) else {
                continue;
            };
            let read = match (t.parse(), words.next().map(str::parse), words.next()) {
                (Ok(t), Some(Ok(n)), None) => Some((t, n)),
                _ => None,
            };
            let read =
                read.ok_or_else(|| format!("{}: the line `{line}` does not read", self.id))?;
            points.extend(self.stepped.filter(|&(t, _)| t == read.0));
            points.push(read);
        }
        Ok(points)
    }

    /// The adventure cursor's frames as its recorded timeline shows them (`h3map.py frames`'
    /// `<ms> cursor 1 <frame> <x> <y>` lines), each with its millisecond, in order: E24 M4 T2b2
    /// part B, the cursor over the view after a walk ([`crate::timeline::Start::reached`]).
    ///
    /// # Errors
    /// A `cursor` line that does not read.
    pub fn reached(&self, recorded: &str) -> Result<Vec<(u32, u32)>, String> {
        let mut out = Vec::new();
        for line in recorded.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let [t, "cursor", rest @ ..] = words.as_slice() else {
                continue;
            };
            let numbers: Option<Vec<u32>> = rest.iter().map(|w| w.parse().ok()).collect();
            match (t.parse::<u32>(), numbers.as_deref()) {
                (Ok(t), Some(&[1, frame, _, _])) => out.push((t, frame)),
                (Ok(_), Some(&[_, _, _, _])) => {}
                _ => return Err(format!("{}: the line `{line}` does not read", self.id)),
            }
        }
        Ok(out)
    }

    /// The current player's selected hero as its recorded timeline shows it where it changes
    /// (`h3map.py frames`' `<ms> hero <x> <y> <level> <facing>` lines; a line without numbers, no
    /// hero selected, left out), each with its millisecond, in order: E24 M4 T1b2, a computer
    /// player's steps ([`crate::turn::walks`]).
    ///
    /// # Errors
    /// A `hero` line that does not read.
    pub fn heroes(&self, recorded: &str) -> Result<Vec<(u32, Hero)>, String> {
        let mut out = Vec::new();
        for line in recorded.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            let [t, "hero", rest @ ..] = words.as_slice() else {
                continue;
            };
            if rest.is_empty() {
                continue;
            }
            let numbers: Option<Vec<u8>> = rest.iter().map(|w| w.parse().ok()).collect();
            let read = match (t.parse::<u32>(), numbers.as_deref()) {
                (Ok(t), Some(&[x, y, z, facing])) => {
                    Direction::ALL.get(usize::from(facing)).map(|&facing| {
                        (
                            t,
                            Hero {
                                at: Pos { x, y, z },
                                facing,
                            },
                        )
                    })
                }
                _ => None,
            };
            out.push(read.ok_or_else(|| format!("{}: the line `{line}` does not read", self.id))?);
        }
        Ok(out)
    }
}

/// An arrow of an `arrows` line: `<x>,<y>,<level>,<arrow>`.
fn arrow(word: &str) -> Option<Arrow> {
    let parts: Vec<&str> = word.split(',').collect();
    let [x, y, z, arrow] = parts[..] else {
        return None;
    };
    match (x.parse(), y.parse(), z.parse(), arrow.parse()) {
        (Ok(x), Ok(y), Ok(z), Ok(arrow)) => Some(Arrow {
            at: Pos { x, y, z },
            arrow,
        }),
        _ => None,
    }
}

/// The hero a walking sequence moves: the live part's only hero of the viewing player's colour
/// (the current player's selected hero), on its tile and facing as the live part at 0 holds it.
///
/// # Errors
/// None or several of that colour.
pub fn selected(heroes: &[LiveHero], viewer: u8) -> Result<Hero, String> {
    let hero = &heroes[selected_index(heroes, viewer)?];
    let facing = usize::from(hero.facing.number());
    Ok(Hero {
        at: hero.at,
        facing: Direction::ALL[facing % Direction::ALL.len()],
    })
}

/// The index in `heroes` of the hero [`selected`] gives (the one a walk's draws lift and move).
///
/// # Errors
/// None or several of the viewer's colour.
pub fn selected_index(heroes: &[LiveHero], viewer: u8) -> Result<usize, String> {
    let own: Vec<usize> = heroes
        .iter()
        .enumerate()
        .filter(|(_, h)| h.owner == viewer)
        .map(|(i, _)| i)
        .collect();
    let [index] = own[..] else {
        return Err(format!(
            "{} heroes of the viewer's colour {viewer}: a walk needs one, its selected hero",
            own.len()
        ));
    };
    Ok(index)
}

/// The index in `live`'s heroes of the current player's selected hero: with the mouse-over's
/// facts (E24 M3 T6a1) the kingdom's selected hero by its record index; else [`selected_index`]'s.
///
/// # Errors
/// As [`selected_index`] without the facts; with them, no hero selected or none of its index.
pub fn selected_in(live: &Live) -> Result<usize, String> {
    let Some(facts) = &live.hover else {
        return selected_index(&live.heroes, live.viewer);
    };
    let Selected::Hero(slot) = live.kingdom.selected else {
        return Err("no hero selected".into());
    };
    let id = facts
        .hero_list
        .get(slot)
        .map(|h| h.0)
        .ok_or("the selected hero is past the facts' list")?;
    facts
        .heroes
        .iter()
        .position(|h| h.0 == id)
        .filter(|&i| i < live.heroes.len())
        .ok_or_else(|| format!("the selected hero {id} is not on the view's level"))
}

/// The hero [`selected_in`] gives, on its tile and facing as the live part at 0 holds it.
///
/// # Errors
/// As [`selected_in`].
pub fn selected_hero(live: &Live) -> Result<Hero, String> {
    let hero = &live.heroes[selected_in(live)?];
    let facing = usize::from(hero.facing.number());
    Ok(Hero {
        at: hero.at,
        facing: Direction::ALL[facing % Direction::ALL.len()],
    })
}

/// A panel button's hotkey by xdotool's name (E24 M3 T6b1: its letter in lower case, `k` …).
fn hotkey(name: &str) -> Option<Hotkey> {
    Hotkey::ALL
        .into_iter()
        .find(|h| h.letter().to_ascii_lowercase() == name)
}

/// Space by xdotool's name (E24 M3 T6b3: [`Action::Visit`]).
const SPACE: &str = "space";

/// T by xdotool's name (E24 L11: [`Action::NextTown`]).
const NEXT_TOWN: &str = "t";

/// A message box's hotkeys by xdotool's names (E24 M4 T1a: Enter the OK's, Escape the Cancel's,
/// `message_box_build` 0x4F6990; [`Action::BoxKey`]).
fn box_key(name: &str) -> Option<Key> {
    match name {
        "Return" => Some(Key::Ok),
        "Escape" => Some(Key::Cancel),
        _ => None,
    }
}

/// A level-up's offers' keys by xdotool's names (E24 M4 T2c: 1 the left's, 2 the right's,
/// `level_up_dialog_proc` 0x4F9780; [`Action::Offer`]), the offer's place.
fn offer_key(name: &str) -> Option<usize> {
    OFFER_KEYS.iter().position(|&k| k == name)
}

/// The keys 1 and 2.
const OFFER_KEYS: [&str; 2] = ["1", "2"];

/// The chat's keys by xdotool's names (E24 M8 T5b2c4b, design-m8 §8.30): Tab opens the edit,
/// BackSpace and Delete are its own, F1 to F8 whisper, and a lower-case letter or a digit no other
/// key of the map's takes is typed ([`Action::Text`]: what the window's text input gives).
fn chat_key(name: &str) -> Option<Action> {
    match name {
        "Tab" => Some(Action::Tab),
        "BackSpace" => Some(Action::Caret(Caret::BackSpace)),
        "Delete" => Some(Action::Caret(Caret::Delete)),
        _ => {
            if let Some(n) = name.strip_prefix('F').and_then(|n| n.parse::<u8>().ok())
                && (1..=8).contains(&n)
            {
                return Some(Action::Whisper(n - 1));
            }
            let mut chars = name.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if c.is_ascii_lowercase() || c.is_ascii_digit() => {
                    Some(Action::Text(c))
                }
                _ => None,
            }
        }
    }
}

/// A key's name: with Ctrl or not, and its direction.
fn key(name: &str) -> Option<(bool, Direction)> {
    let (ctrl, bare) = name
        .strip_prefix("ctrl+")
        .map_or((false, name), |rest| (true, rest));
    DIRECTION_KEYS
        .iter()
        .find(|(k, _)| *k == bare)
        .map(|&(_, d)| (ctrl, d))
}

#[cfg(test)]
mod tests;
