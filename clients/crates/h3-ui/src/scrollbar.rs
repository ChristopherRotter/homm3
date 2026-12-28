//! A dialog's scroll bar (`H3DlgScrollbar`, vtable 0x641D50; E27 M3 T1b1, read for the scenario
//! list's, design §19.2): two arrows, a track and a thumb, the value a tick of `ticks`. The
//! vertical bar was built first (a bar taller than wide); the horizontal one (wider than tall: E27
//! M3 T3a, the advanced options' turn duration, `SlideBuH.def` and `slider.pcx`, its button the
//! DEF's width, `scrollbar_load_art` 0x596050) is drawn and takes the mouse on the x axis (E27 M3
//! T3c2: each of the functions below read for its horizontal branch, the rules alike with x for y:
//! design §27.1).
//!
//! The original's rules:
//! - **Its art** (`H3DlgScrollbar::Create` 0x5960D0, `loadButton` 0x596050): the DEF's frames 0
//!   and 1 the top arrow up and pressed, 2 and 3 the bottom arrow's, 4 the thumb; the track the
//!   picture (`sliderV.pcx`) cut to the bar's width and its height less both arrows. `button` is the
//!   DEF's height (+0x54, +0x40 the thumb's offset from the bar's top, at least `button`); the
//!   thumb travels the height less three buttons (+0x44).
//! - **Drawn** (0x596C40): the top arrow at the bar's corner, pressed while the bar is held with
//!   the mouse less than a button below its top; the bottom arrow a button above its foot, pressed
//!   while held with the mouse more than a button above the foot; the track; the thumb.
//! - **The value** (+0x3C, `set_value` 0x5961E0): clamped to `0..ticks`, the thumb at `button +
//!   travel × value ÷ (ticks − 1)` (at `button` for a single tick). A new count of ticks (0x5970B0)
//!   keeps the value clamped; a reset (0x5970F0) sets it 0, the thumb at the top.
//! - **A press** (0x596980, from the procedure 0x5964E0): on an arrow, nothing but the arrow
//!   drawn pressed; in the track above the thumb the value less a page (`step`, +0x50: the
//!   scenario list's rows), below it the value more a page; on the thumb (or with no page) the
//!   thumb dragged to the mouse (0x597020: its middle at the mouse, the value the nearest tick).
//!   A horizontal bar's thumb is 16 pixels wide there whatever its button (0x5969DE: `add ecx,
//!   0x10`; the vertical one's the button, 0x596A37). The bar runs its own loop until a release:
//!   each move records the mouse (its x taken as the bar's within 40 pixels of either side; a
//!   horizontal bar's y, 0x596656) and, over the track, drags the thumb there (0x5965F7 with its
//!   argument 1: from an arrow too).
//! - **The release** (0x596AF0): with the mouse last recorded on the top (left) arrow (no test of
//!   the other axis) the value less one, on the bottom (right) arrow more one, within the ticks.
//!   No repeat while an arrow is held: the loop reads no clock (the procedure's timer at 0x5964F9
//!   runs only outside it).
//! - **The callback** (+0x64): after a press, a move or a release that changed the value since it
//!   was last called, with the value (the caller's [`Scrollbar::press`], [`Scrollbar::moved`] and
//!   [`Scrollbar::release`] return it). A set by the caller leaves the value before as the last
//!   one reported, so a drag or a page back to it calls nothing: the thumb moves, the list does
//!   not. A slip of the original's, fixed in the client's profile (CLT-Q198 (c), the user,
//!   2026-12-28; [`Scrollbar::set_value`]).
//!
//! - **The keys** (E27 M3 T2c: a bar with its arrows' keys, +0x5C, as the scenario screen's
//!   description's; the procedure 0x5964E0, `scrollbar_key_step` 0x596230 read whole): at a key's
//!   **release** (message type 2), while the bar shows and is enabled: Up and Left a tick back
//!   when the value is above 0, Down and Right one on when it is below the last tick, Page Up and
//!   Page Down a page (`set_value`, clamped) whatever the value ([`Scrollbar::key`]). The step
//!   draws its arrow pressed (the top one for Up, Left and Page Up), shows it, waits 60 ms of the
//!   clock (`clock_ms` + 0x3C into 0x6989A0, the adventure tick and the messages pumped
//!   meanwhile), then shows the bar with its new value and reports it. The client steps at once,
//!   its arrow not drawn pressed (*provisional*: the 60 ms are under every recipe's input step).
//!   The scenario list's bar has none (its keys are the dialog's).

use alloc::string::String;
use alloc::vec::Vec;

use h3_render::Bugs;
use serde::Deserialize;

use crate::ui::Draw;

/// A scroll bar's look: where it is and its art.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// The control id.
    pub id: u16,
    /// Its top-left corner from the dialog's.
    pub at: [i32; 2],
    /// Its width and height (taller than wide: a vertical bar).
    pub size: [i32; 2],
    /// The DEF of its arrows and thumb (`SlideBuV.def`, the blue one).
    pub def: String,
    /// The track's picture (`sliderV.pcx`).
    pub track: String,
    /// The DEF's height: an arrow's and the thumb's.
    pub button: i32,
    /// A page: the change of a press in the track (+0x50; none below 1).
    pub step: i32,
}

/// A vertical scroll bar's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scrollbar {
    look: Look,
    ticks: i32,
    value: i32,
    /// The value last reported to the caller (+0x38); none in the client's profile after a set by
    /// the caller: whatever comes next is reported.
    reported: Option<i32>,
    /// The thumb's offset from the bar's top (+0x40).
    thumb: i32,
    /// Held by the mouse (state bit 1).
    held: bool,
    /// The mouse last recorded, from the dialog's corner (+0x58, +0x5A).
    mouse: [i32; 2],
    bugs: Bugs,
}

/// How far either side of the bar a held mouse still counts as over it (0x596656: 0x28).
const NEAR: i32 = 40;

/// A horizontal bar's thumb's width for a press (0x5969DE: 0x10, not the bar's button).
const HORIZONTAL_THUMB: i32 = 16;

/// A key's step of a bar with its arrows' keys (the module's notes, "The keys").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStep {
    /// A tick back (Up, Left: scan codes 0x48, 0x4B).
    Back,
    /// A tick on (Down, Right: 0x50, 0x4D).
    On,
    /// A page back (Page Up: 0x49).
    PageBack,
    /// A page on (Page Down: 0x51).
    PageOn,
}

impl Scrollbar {
    /// The bar of `look`, one tick, its value 0, in the profile `bugs` (the module's notes, "The
    /// callback").
    #[must_use]
    pub const fn new(look: Look, bugs: Bugs) -> Self {
        let thumb = look.button;
        Self {
            look,
            ticks: 1,
            value: 0,
            reported: Some(0),
            thumb,
            held: false,
            mouse: [0, 0],
            bugs,
        }
    }

    /// Its look.
    #[must_use]
    pub const fn look(&self) -> &Look {
        &self.look
    }

    /// The value (0 to `ticks` − 1).
    #[must_use]
    pub const fn value(&self) -> i32 {
        self.value
    }

    /// The count of ticks (at least 1).
    #[must_use]
    pub const fn ticks(&self) -> i32 {
        self.ticks
    }

    /// Whether the mouse holds it.
    #[must_use]
    pub const fn held(&self) -> bool {
        self.held
    }

    /// Whether the bar lies on the x axis (wider than tall: 0x596111).
    const fn horizontal(&self) -> bool {
        self.look.size[0] > self.look.size[1]
    }

    /// The axis the bar lies on: 0 (x) for a horizontal bar, 1 (y) for a vertical one.
    const fn axis(&self) -> usize {
        if self.horizontal() { 0 } else { 1 }
    }

    /// The bar's length on its axis (+0x4C).
    const fn length(&self) -> i32 {
        self.look.size[self.axis()]
    }

    /// The thumb's travel: the length less three buttons (+0x44).
    const fn travel(&self) -> i32 {
        self.length() - 3 * self.look.button
    }

    /// The mouse last recorded on the bar's axis, from the bar's corner.
    const fn offset(&self) -> i32 {
        let a = self.axis();
        self.mouse[a] - self.look.at[a]
    }

    /// Reset (0x5970F0): `ticks` ticks (at least 1), the value 0, the thumb at the top.
    pub const fn reset(&mut self, ticks: i32) {
        self.thumb = self.look.button;
        self.value = 0;
        self.reported = Some(0);
        self.ticks = if ticks > 0 { ticks } else { 1 };
    }

    /// A new count of `ticks` (`scrollbar_set_ticks` 0x5970B0: at least 1), the value kept, clamped
    /// to them, the thumb with it; the same count does nothing (E24 M8 T7c: the Multiplayer
    /// dialog's list, asked again each second).
    pub fn set_ticks(&mut self, ticks: i32) {
        if ticks != self.ticks {
            self.ticks = ticks.max(1);
            self.set_value(self.value);
        }
    }

    /// The caller's `value` clamped to the ticks (`set_value` 0x5961E0), the thumb with it. In the
    /// original's profile the value last reported becomes the one before (+0x38): the next press,
    /// move or release reports the value even when it leaves it unchanged, but one back to the
    /// value before reports nothing (its slip). In the client's (CLT-Q198 (c)) the next one reports
    /// whatever the value is then.
    pub fn set_value(&mut self, value: i32) {
        let before = self.value;
        self.place(value);
        self.reported = match self.bugs {
            Bugs::Fixed => None,
            Bugs::Original => Some(before),
        };
    }

    /// The value `value` clamped to the ticks, the thumb with it, not reported.
    fn place(&mut self, value: i32) {
        self.value = value.clamp(0, self.ticks - 1);
        self.place_thumb();
    }

    /// The thumb's place for the value.
    fn place_thumb(&mut self) {
        self.thumb = if self.ticks > 1 {
            scaled(self.travel(), self.value, 0, self.ticks - 1) + self.look.button
        } else {
            self.look.button
        };
    }

    /// Whether `point` (from the dialog's corner) is on the bar.
    #[must_use]
    pub fn contains(&self, point: [i32; 2]) -> bool {
        let ([x, y], [w, h]) = (self.look.at, self.look.size);
        (x..x + w).contains(&point[0]) && (y..y + h).contains(&point[1])
    }

    /// The left button pressed at `point` on the bar (from the dialog's corner): held, then as the
    /// module's rules say; the value when it changed.
    pub fn press(&mut self, point: [i32; 2]) -> Option<i32> {
        self.held = true;
        self.mouse = point;
        let offset = self.offset();
        let button = self.look.button;
        let on_track = (button..self.length() - button).contains(&offset);
        if on_track {
            let thumb = if self.horizontal() {
                HORIZONTAL_THUMB
            } else {
                button
            };
            if self.look.step > 0 {
                if offset < self.thumb {
                    self.place(self.value - self.look.step);
                } else if offset >= self.thumb + thumb {
                    self.place(self.value + self.look.step);
                } else {
                    self.drag(point[self.axis()]);
                }
            } else {
                self.drag(point[self.axis()]);
            }
        }
        self.report()
    }

    /// The mouse moved to `point` (from the dialog's corner) while it holds the bar: recorded, its
    /// coordinate across the bar the bar's within [`NEAR`] of either side (a vertical bar's x, a
    /// horizontal one's y); over the track the thumb dragged there. The value when it changed.
    pub fn moved(&mut self, point: [i32; 2]) -> Option<i32> {
        if !self.held {
            return None;
        }
        let (a, b) = (self.axis(), 1 - self.axis());
        let [at, size, button] = [self.look.at, self.look.size, [self.look.button; 2]];
        let mut mouse = point;
        let before = at[b] - mouse[b];
        if before > 0 && before < NEAR {
            mouse[b] = at[b];
        }
        let after = mouse[b] - at[b] - size[b];
        if after > 0 && after < NEAR {
            mouse[b] = at[b];
        }
        self.mouse = mouse;
        let along = (at[a] + button[a]..at[a] + size[a] - button[a]).contains(&mouse[a]);
        let across = (at[b]..at[b] + size[b]).contains(&mouse[b]);
        if along && across {
            self.drag(mouse[a]);
        }
        self.report()
    }

    /// The left button released: let go, the value stepped by the arrow the mouse was last on.
    /// The value when it changed.
    pub fn release(&mut self) -> Option<i32> {
        if !self.held {
            return None;
        }
        self.held = false;
        let offset = self.offset();
        let button = self.look.button;
        if offset < button {
            if self.value > 0 {
                self.value -= 1;
                self.place_thumb();
            }
        } else if offset > self.length() - button && self.value < self.ticks - 1 {
            self.value += 1;
            self.place_thumb();
        }
        self.report()
    }

    /// Whether the key step `step` runs (0x5967F5, 0x596818: a tick back only above 0, a tick
    /// on only below the last tick; a page always), drawing the bar.
    #[must_use]
    pub const fn takes_key(&self, step: KeyStep) -> bool {
        match step {
            KeyStep::Back => self.value > 0,
            KeyStep::On => self.value < self.ticks - 1,
            KeyStep::PageBack | KeyStep::PageOn => true,
        }
    }

    /// A key's step (`scrollbar_key_step` 0x596230), when the bar takes it ([`takes_key`]): a
    /// value not yet reported reported first (0x5963A3), then a tick back or on, or a page
    /// (clamped); the value when it changed since last reported.
    ///
    /// [`takes_key`]: Scrollbar::takes_key
    pub fn key(&mut self, step: KeyStep) -> Option<i32> {
        if !self.takes_key(step) {
            return None;
        }
        let before = self.report();
        match step {
            KeyStep::Back => {
                self.value -= 1;
                self.place_thumb();
            }
            KeyStep::On => {
                self.value += 1;
                self.place_thumb();
            }
            KeyStep::PageBack => self.place(self.value - self.look.step),
            KeyStep::PageOn => self.place(self.value + self.look.step),
        }
        self.report().or(before)
    }

    /// The value moved by `by` ticks, clamped, by the mouse wheel (the client's convenience: the
    /// original takes no wheel); the value when it changed, counted as reported.
    pub fn wheel(&mut self, by: i32) -> Option<i32> {
        let before = self.value;
        self.place(before.saturating_add(by));
        self.reported = Some(self.value);
        (self.value != before).then_some(self.value)
    }

    /// The thumb dragged so that its middle is at `coordinate` on the bar's axis (0x597020): the
    /// nearest tick.
    fn drag(&mut self, coordinate: i32) {
        let button = self.look.button;
        let travel = self.travel();
        let start = self.look.at[self.axis()];
        let at = (coordinate - start - button - button / 2).clamp(0, travel.max(0));
        if travel > 0 {
            self.value = scaled(self.ticks - 1, at, travel / 2, travel);
        }
        self.place_thumb();
    }

    /// The value when it changed since last reported (the callback's call, 0x596ABA).
    fn report(&mut self) -> Option<i32> {
        (self.reported != Some(self.value)).then(|| {
            self.reported = Some(self.value);
            self.value
        })
    }

    /// Its draw list with the dialog's corner at `place`: the arrows, the track, the thumb.
    #[must_use]
    pub fn draws(&self, place: [i32; 2]) -> Vec<Draw> {
        let [x, y] = [place[0] + self.look.at[0], place[1] + self.look.at[1]];
        if self.horizontal() {
            return self.horizontal_draws([x, y]);
        }
        let [w, h] = self.look.size;
        let button = self.look.button;
        let offset = self.offset();
        let frame = |frame: u32, y: i32| Draw::Button {
            def: self.look.def.clone(),
            frame,
            x,
            y,
            mirrored: false,
            player: None,
        };
        let top = u32::from(self.held && offset < button);
        let bottom = 2 + u32::from(self.held && offset > h - button);
        alloc::vec![
            frame(top, y),
            frame(bottom, y + h - button),
            Draw::Picture {
                picture: self.look.track.clone(),
                x,
                y: y + button,
                player: None,
                size: Some([w, h - 2 * button]),
            },
            frame(4, y + self.thumb),
        ]
    }
}

/// `(a * b + plus) / by` (`by` above 0) past what `i32` holds between: a market's bar has as many
/// ticks as the treasury holds of a resource, up to `i32::MAX` (E24 M6 T8, R6-4).
fn scaled(a: i32, b: i32, plus: i32, by: i32) -> i32 {
    let whole = (i64::from(a) * i64::from(b) + i64::from(plus)) / i64::from(by);
    i32::try_from(whole).unwrap_or(i32::MAX)
}

impl Scrollbar {
    /// A horizontal bar's draw list at `[x, y]` (0x596C56 to 0x596E2C, the vertical one's on the x
    /// axis): the left arrow (pressed while held with the mouse less than a button from the left),
    /// the right one a button left of the end (pressed while held with the mouse more than a
    /// button from the right), the track between them, the thumb.
    fn horizontal_draws(&self, [x, y]: [i32; 2]) -> Vec<Draw> {
        let [w, h] = self.look.size;
        let button = self.look.button;
        let offset = self.offset();
        let frame = |frame: u32, x: i32| Draw::Button {
            def: self.look.def.clone(),
            frame,
            x,
            y,
            mirrored: false,
            player: None,
        };
        let left = u32::from(self.held && offset < button);
        let right = 2 + u32::from(self.held && offset > w - button);
        alloc::vec![
            frame(left, x),
            frame(right, x + w - button),
            Draw::Picture {
                picture: self.look.track.clone(),
                x: x + button,
                y,
                player: None,
                size: Some([w - 2 * button, h]),
            },
            frame(4, x + self.thumb),
        ]
    }
}

#[cfg(test)]
mod tests;
