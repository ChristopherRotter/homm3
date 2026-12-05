//! The town screen over time (E24 M7 T2c1; `docs/epics/E24-design-m7.md` §7.2, §7.9, §7.13,
//! §7.16): its opening, frame steps, hover and closing, millisecond by millisecond on the frozen
//! clock of the recorded sequences (`clients/map/town/sequences.toml`), from the click that opened
//! it (0). [`Screen`] holds what is on screen (the view's last draw, the status bar's text, Exit's
//! state, the cursor, the fade) and steps through the [`Timed`] inputs; [`Screen::lines`] are the
//! numbers the recorded timelines hold too (`due`, `counters`, `shown`, `hovered`, `cursor`,
//! `top`, Exit's item), compared by [`differences`]. The held boxes and the left presses but Exit
//! (T2c2), a selection, Split's mode, the switches and Space (T2c3) are refused as
//! [`Unmodelled`]. *Provisional* (M7's review list): the inputs' and the lines' shapes.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use h3_render::Bugs;
use h3_ui::text::Catalogue;
use h3_ui::ui::{Dialog, Draw};

use super::hover::{self, ClickMap, Facts, Under};
use super::panel::id;
use super::{Buildings, STEP_MS, View};

/// The load's first draw of the town: 150 ms after the click, the map faded out (§7.9, §7.13).
pub const LOAD: u32 = 150;
/// The fade in's second step (the screen at ½).
const HALF: u32 = 200;
/// The fade in's end and the procedure's first run: the busy cursor off, the first frame step.
pub const SHOWN: u32 = 250;

/// The cursor's DEF type in the timelines (the mouse manager's type 1, `cradvntr.def`).
const ADVENTURE: u32 = 1;
/// Its busy frame (the opening's, `town_screen_open`).
pub const BUSY: u32 = 1;
/// Its arrow (the map's pointer).
pub const ARROW: u32 = 0;

/// A key the town screen takes (design §7.8: the list's Up and Down, Space, Exit's Enter and
/// Escape).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// The list's previous town.
    Up,
    /// The list's next town.
    Down,
    /// The heroes swapped.
    Space,
    /// Enter: Exit's hotkey.
    Return,
    /// Escape: Exit's hotkey.
    Escape,
}

/// An input of a sequence (the harness's `town-frames`' inputs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// The mouse moved to the point.
    Pointer([i32; 2]),
    /// The left button pressed and released at the point.
    Click([i32; 2]),
    /// The left button pressed at the point.
    Press([i32; 2]),
    /// The left button released at the point.
    Release([i32; 2]),
    /// The right button pressed at the point.
    RightPress([i32; 2]),
    /// The right button released at the point.
    RightRelease([i32; 2]),
    /// A key pressed.
    KeyDown(Key),
    /// A key released.
    KeyUp(Key),
}

/// An input at its millisecond after the opening's click.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timed {
    /// Its millisecond (given after that millisecond's frame step).
    pub at: u32,
    /// The input.
    pub input: Input,
}

/// An input the model does not play yet: its millisecond and what it would do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unmodelled {
    /// Its millisecond.
    pub at: u32,
    /// What it would do.
    pub what: String,
}

impl fmt::Display for Unmodelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at {} ms: {} is not modelled yet", self.at, self.what)
    }
}

/// The cursor as drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    /// Its frame in `cradvntr.def` ([`BUSY`] or [`ARROW`]).
    pub frame: u32,
    /// Where it is drawn: the mouse's point where the poll last read it (its x rounded down to
    /// even with the original's bugs).
    pub at: [i32; 2],
}

/// What the screen's opening gives the model.
#[derive(Debug)]
pub struct Opening<'a> {
    /// The town's view as loaded (its counters 0).
    pub view: View,
    /// The town's buildings.
    pub town: Buildings<'a>,
    /// The click map of the view.
    pub map: ClickMap,
    /// The option Town Outlines.
    pub outlines: bool,
    /// The mouse's point at the opening.
    pub pointer: [i32; 2],
    /// The mouse poll's period (the map's `poll_ms`).
    pub poll_ms: u32,
    /// The original's drawing bugs reproduced: the cursor's x rounded down to even (E17 design
    /// §9.9, as the map's `timeline::Rules::drawn_at`).
    pub bugs: Bugs,
    /// The panel's dialog (its items' areas).
    pub panel: &'a Dialog,
    /// The resource bar's dialog.
    pub bar: &'a Dialog,
    /// The screen player's towns' count.
    pub towns: usize,
    /// The hover's facts.
    pub facts: Facts<'a>,
    /// The string catalogue.
    pub texts: &'a Catalogue,
}

/// The town screen at a millisecond.
#[derive(Debug)]
pub struct Screen<'a> {
    opening: Opening<'a>,
    /// Now, ms after the click.
    now: u32,
    /// The next frame step's time (`frame_deadline` 0x698998).
    deadline: u32,
    /// The view's last draw (none before the load's).
    pub drawn: Vec<Draw>,
    /// The building hovered (`town_hovered_building` 0x6AA9E8).
    pub hovered: Option<u8>,
    /// The status bar's text.
    pub status: String,
    /// Exit pressed (state 7: its pressed frame).
    pub exit_pressed: bool,
    /// The mouse's point.
    pointer: [i32; 2],
    /// The cursor as drawn.
    pub cursor: Cursor,
    /// The millisecond the screen ended, if it did.
    pub closed: Option<u32>,
    /// The numbers the timelines hold, in order: (ms, kind, value).
    lines: Vec<(u32, String, String)>,
    /// The milliseconds at which what the screen shows changed.
    changes: Vec<u32>,
}

impl<'a> Screen<'a> {
    /// The screen as `town_screen_init` 0x5C63C0 leaves it at the click (0): the pieces loaded,
    /// the deadline 150, no building hovered, the busy cursor at the mouse; the status bar empty
    /// (the opening's "Town Screen" is gone before the load's draw: design §7.16).
    #[must_use]
    pub fn open(opening: Opening<'a>) -> Self {
        let pointer = opening.pointer;
        let at = drawn_at(opening.bugs, pointer);
        let mut screen = Self {
            opening,
            now: 0,
            deadline: LOAD,
            drawn: Vec::new(),
            hovered: None,
            status: String::new(),
            exit_pressed: false,
            pointer,
            cursor: Cursor { frame: BUSY, at },
            closed: None,
            lines: Vec::new(),
            changes: Vec::new(),
        };
        screen.line("due", format!("{}", LOAD));
        screen.line("counters", screen.counters());
        screen.line("shown", screen.shown());
        screen.line("hovered", String::from("-1"));
        screen.cursor_line(0);
        screen
    }

    /// The numbers recorded so far: (ms, kind, value).
    #[must_use]
    pub fn lines(&self) -> &[(u32, String, String)] {
        &self.lines
    }

    /// The milliseconds from the load on at which the screen changed, in order.
    #[must_use]
    pub fn changes(&self) -> &[u32] {
        &self.changes
    }

    /// The fade's shift at the screen's moment: 2 then 1 during the fade in (¼ and ½ of each
    /// channel), else 0; none before the load (the map's screen).
    #[must_use]
    pub fn fade(&self) -> Option<u8> {
        match self.now {
            t if t < LOAD => None,
            t if t < HALF => Some(2),
            t if t < SHOWN => Some(1),
            _ => Some(0),
        }
    }

    /// Plays every millisecond up to `until` (inclusive), the `inputs` at theirs: the mouse poll
    /// first (it reads the mouse as it was before the millisecond's inputs), then the inputs in
    /// order, each a message whose handling comes before the frame step it lets run (a key's
    /// release that ends the screen at the deadline's millisecond leaves the step undone:
    /// `castle-return`), then the clock. Stops at the screen's end.
    ///
    /// # Errors
    /// An input the model does not play yet.
    pub fn play(&mut self, inputs: &[Timed], until: u32) -> Result<(), Unmodelled> {
        while self.now < until && self.closed.is_none() {
            self.now += 1;
            let t = self.now;
            let at = drawn_at(self.opening.bugs, self.pointer);
            if t.is_multiple_of(self.opening.poll_ms) && self.cursor.at != at {
                self.cursor.at = at;
                self.cursor_line(t);
            }
            for timed in inputs.iter().filter(|i| i.at == t) {
                self.input(t, timed.input)?;
                if self.closed.is_some() {
                    return Ok(());
                }
            }
            self.clock(t);
        }
        Ok(())
    }

    /// The load's draw at 150, the fade's steps, the busy cursor's end at 250 and the frame
    /// steps from it (`town_screen_frame_step` 0x5D33B1: the deadline moved on by 150 ms, or by
    /// the lateness when that is more).
    fn clock(&mut self, t: u32) {
        if t == LOAD {
            self.line("top", String::from("town"));
            self.draw_view();
        }
        if t == HALF {
            self.changed(t);
        }
        if t == SHOWN {
            self.cursor.frame = ARROW;
            self.cursor_line(t);
        }
        while t >= SHOWN && t >= self.deadline {
            self.deadline += (t - self.deadline).max(STEP_MS);
            self.line("due", format!("{}", self.deadline));
            self.draw_view();
        }
    }

    /// A draw of the view: its pieces stepped, the hovered building's outline with the option.
    fn draw_view(&mut self) {
        let outlined = self.hovered.filter(|_| self.opening.outlines);
        self.drawn = self.opening.view.step_outlined(self.opening.town, outlined);
        self.line("counters", self.counters());
    }

    /// An input at `t`.
    fn input(&mut self, t: u32, input: Input) -> Result<(), Unmodelled> {
        let unmodelled = |what: &str| Unmodelled {
            at: t,
            what: String::from(what),
        };
        match input {
            Input::Pointer(point) => {
                self.pointer = point;
                self.hover(t, point);
            }
            Input::Click(point) => {
                self.pointer = point;
                self.hover(t, point);
                if self.under(point) != Under::Item(id::EXIT) {
                    return Err(unmodelled("a left click there"));
                }
                self.close(t);
            }
            Input::Press(_) | Input::Release(_) => return Err(unmodelled("a left press")),
            Input::RightPress(point) => {
                let silent = match self.under(point) {
                    Under::Item(id::FORT) => !self.has_fort(),
                    _ => false,
                };
                if !silent {
                    return Err(unmodelled("a right press there"));
                }
            }
            Input::RightRelease(_) => {}
            Input::KeyDown(Key::Return | Key::Escape) => {
                self.exit_pressed = true;
                self.line(&format!("item {}", id::EXIT), String::from("7 4"));
                self.changed(t);
            }
            Input::KeyUp(Key::Return | Key::Escape) => {
                if self.exit_pressed {
                    self.close(t);
                }
            }
            Input::KeyDown(_) | Input::KeyUp(_) => return Err(unmodelled("Up, Down or Space")),
        }
        Ok(())
    }

    /// The screen ended at `t` (`town_screen_done`: the map's on top).
    fn close(&mut self, t: u32) {
        self.closed = Some(t);
        self.line("top", String::from("map"));
    }

    /// Whether the town has a Fort, a Citadel or a Castle standing.
    fn has_fort(&self) -> bool {
        self.opening
            .town
            .standing
            .iter()
            .any(|b| (7..=9).contains(b))
    }

    /// The item under `point`.
    fn under(&self, point: [i32; 2]) -> Under {
        hover::under(
            self.opening.panel,
            self.opening.bar,
            self.opening.towns,
            point,
        )
    }

    /// The hover at `point` (the move's message).
    fn hover(&mut self, t: u32, point: [i32; 2]) {
        let under = self.under(point);
        let o = &self.opening;
        let hovered = hover::hover(under, &o.map, &o.facts, point, o.texts);
        if hovered.building != self.hovered {
            self.hovered = hovered.building;
            let value = hovered.building.map_or(-1, i32::from);
            self.line("hovered", format!("{value}"));
        }
        if let Some(status) = hovered.status
            && status != self.status
        {
            self.status = status;
            self.changed(t);
        }
    }

    /// A cursor line at `t` (the screen changed).
    fn cursor_line(&mut self, t: u32) {
        let [x, y] = self.cursor.at;
        let value = format!("{ADVENTURE} {} {x} {y}", self.cursor.frame);
        self.line("cursor", value);
        self.changed(t);
    }

    /// The pieces' counters as the timelines list them.
    fn counters(&self) -> String {
        numbers(self.opening.view.pieces.iter().map(|p| p.counter))
    }

    /// The pieces' shown flags as the timelines list them.
    fn shown(&self) -> String {
        numbers(self.opening.view.pieces.iter().map(|p| u32::from(p.shown)))
    }

    /// A line at now; a line from the load on changes the screen but `due`'s and `top`'s.
    fn line(&mut self, kind: &str, value: String) {
        let t = self.now;
        if t >= LOAD && kind != "due" && kind != "top" {
            self.changed(t);
        }
        self.lines.push((t, String::from(kind), value));
    }

    /// The screen changed at `t`.
    fn changed(&mut self, t: u32) {
        if t >= LOAD && self.changes.last() != Some(&t) {
            self.changes.push(t);
        }
    }
}

/// Where the cursor is drawn for the mouse at `point`: there, or (the original's drawing bug)
/// its x rounded down to even.
fn drawn_at(bugs: Bugs, [x, y]: [i32; 2]) -> [i32; 2] {
    match bugs {
        Bugs::Fixed => [x, y],
        Bugs::Original => [x & !1, y],
    }
}

/// Numbers joined by spaces.
fn numbers(values: impl Iterator<Item = u32>) -> String {
    values.map(|v| format!("{v}")).collect::<Vec<_>>().join(" ")
}

/// The kinds of a timeline's lines the model gives (the rest are the harness's alone).
pub const KINDS: [&str; 7] = [
    "due",
    "counters",
    "shown",
    "hovered",
    "cursor",
    "top",
    "item 30720",
];

/// A recorded timeline's lines of the [`KINDS`]: (ms, kind, value), in order.
#[must_use]
pub fn recorded(timeline: &str) -> Vec<(u32, String, String)> {
    let mut out = Vec::new();
    for line in timeline.lines() {
        let Some((at, rest)) = line.split_once(' ') else {
            continue;
        };
        let Ok(at) = at.parse::<u32>() else {
            continue;
        };
        let kind = KINDS.iter().find(|k| {
            rest.strip_prefix(*k)
                .is_some_and(|v| v.is_empty() || v.starts_with(' '))
        });
        if let Some(kind) = kind {
            let value = rest[kind.len()..].trim_start();
            let value = match *kind {
                // The topmost dialog's kind without its vtable.
                "top" => value.split(' ').next().unwrap_or_default(),
                _ => value,
            };
            out.push((at, String::from(*kind), String::from(value)));
        }
    }
    out
}

/// The screen's recorded digests: (ms, digest), `-` where the harness left it out.
#[must_use]
pub fn screens(timeline: &str) -> Vec<(u32, String)> {
    timeline
        .lines()
        .filter_map(|line| {
            let (at, rest) = line.split_once(' ')?;
            let at = at.parse().ok()?;
            let mut parts = rest.split(' ');
            (parts.next() == Some("screen")).then_some(())?;
            Some((at, String::from(parts.nth(4)?)))
        })
        .collect()
}

/// Where `ours` differs from `recorded` (both [`recorded`]'s shape): for each kind, the values
/// in effect at 0 for the opening's memory (`due`, `counters`, `shown`, `hovered`), then at each
/// millisecond from the load (150) to `until` (the screen's end, or the sequence's) at which
/// either changes. Empty when they agree.
#[must_use]
pub fn differences(
    recorded: &[(u32, String, String)],
    ours: &[(u32, String, String)],
    until: u32,
) -> Vec<String> {
    let mut out = Vec::new();
    for kind in KINDS {
        let of = |lines: &[(u32, String, String)]| -> BTreeMap<u32, String> {
            lines
                .iter()
                .filter(|(at, k, _)| k == kind && *at <= until)
                .map(|(at, _, v)| (*at, v.clone()))
                .collect()
        };
        let (theirs, mine) = (of(recorded), of(ours));
        let at = |map: &BTreeMap<u32, String>, t: u32| -> Option<String> {
            map.range(..=t).next_back().map(|(_, v)| v.clone())
        };
        let mut times: BTreeSet<u32> = theirs
            .keys()
            .chain(mine.keys())
            .copied()
            .filter(|&t| t >= LOAD)
            .collect();
        times.insert(LOAD);
        if kind != "cursor" && kind != "top" && kind != "item 30720" {
            times.insert(0);
        }
        for t in times {
            let (a, b) = (at(&theirs, t), at(&mine, t));
            if a != b {
                out.push(format!(
                    "{t} {kind}: ours {}, recorded {}",
                    b.as_deref().unwrap_or("none"),
                    a.as_deref().unwrap_or("none")
                ));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
