//! A hero's ways on the wire (E24 M8, the third look, v172; `docs/epics/E24-design-m8.md` §8.70;
//! ADV-MOV-012): its routes to every tile in one answer, exactly what [`super::Route`] answers for
//! each, so that a client shows the mouse's cursor and a click's path in their own frame.
//!
//! The routes share their beginnings: together they are a tree of steps from the hero's tile, a
//! step after each it goes on from. Written as a text, a step a character or a few
//! ([`Ways::steps`]): a map of 252 by 252 whose every tile is reached takes about 120 KB, the
//! largest maps of the original's a few.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::{DIRECTIONS, Pos};

/// The characters of [`Ways::steps`], by their values of six bits.
const SYMBOLS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// The bits of a step's character over its direction's three: a route ends there; its day is later
/// than the step's before it; it goes on from a later step than the one written before it.
const END: u32 = 8;
const LATER: u32 = 16;
const NEXT: u32 = 32;

/// The bit of a number's character that says that another follows, over its five.
const MORE: u32 = 32;

/// A hero's routes to every tile its search reaches (`h3_game::legal_ways`).
///
/// `steps` holds the steps in the order of those they go on from (the hero's tile first, then the
/// steps as written), those of one by direction: so it tells the routes, and nothing of the order or
/// the costs the search found them in. Each is a character of the 64 of the URL's base 64 (`A` 0 to
/// `_` 63): its direction ([`DIRECTIONS`]) in the low three bits, 8 where a route ends on it, 16 where
/// its day is later than that of the step before it on its way (0 for the hero's tile), 32 where the
/// step it goes on from is a later one than the last character's (at first the hero's tile). With 32
/// a number follows, how many steps later less one; with 16 then a number, how many days more less
/// one. A number is its groups of five bits, the lowest first, each a character, 32 added to all but
/// the last.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ways {
    /// The hero's tile, on its level: every route stays on it.
    pub origin: Pos,
    /// The steps.
    pub steps: String,
}

/// A step of [`Ways::tree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaysStep {
    /// The tile it enters.
    pub at: Pos,
    /// The day it falls on, 0 today.
    pub day: u32,
    /// The step before it on its way, by its place; none from the hero's tile.
    pub before: Option<u32>,
    /// Whether a route ends on it: the way to its tile.
    pub end: bool,
}

/// Writes [`Ways::steps`].
#[derive(Debug)]
pub struct WaysWriter {
    steps: String,
    /// The step the last one written goes on from: 0 the hero's tile, else its place from 1.
    from: usize,
}

impl WaysWriter {
    /// No step yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            steps: String::new(),
            from: 0,
        }
    }

    /// The character of `value`'s six bits.
    fn put(&mut self, value: u32) {
        self.steps.push(char::from(SYMBOLS[(value & 63) as usize]));
    }

    /// `number`'s characters.
    fn number(&mut self, mut number: u32) {
        while number >= MORE {
            self.put(number & (MORE - 1) | MORE);
            number >>= 5;
        }
        self.put(number);
    }

    /// The next step: from the step at the place `from` (0 the hero's tile, 1 the first step
    /// written), not before the last one's, in `direction`, `days` later, `end` where a route ends.
    pub fn step(&mut self, from: usize, (direction, days, end): (u8, u32, bool)) {
        let on = u32::try_from(from.saturating_sub(self.from)).unwrap_or(u32::MAX);
        self.from = from;
        let flag = |on: bool, bit: u32| if on { bit } else { 0 };
        let flags = flag(end, END) | flag(days > 0, LATER) | flag(on > 0, NEXT);
        self.put(u32::from(direction & 7) | flags);
        for more in [on, days].into_iter().filter(|&n| n > 0) {
            self.number(more - 1);
        }
    }

    /// The ways from `origin`.
    #[must_use]
    pub fn done(self, origin: Pos) -> Ways {
        Ways {
            origin,
            steps: self.steps,
        }
    }
}

impl Default for WaysWriter {
    fn default() -> Self {
        Self::new()
    }
}

/// The next value of `steps`; none at its end or at a character that is none of [`SYMBOLS`].
fn value(steps: &mut impl Iterator<Item = u8>) -> Option<u32> {
    let c = steps.next()?;
    let value = match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return None,
    };
    Some(u32::from(value))
}

/// The next number of `steps`; none for one that does not read or past 32 bits.
fn number(steps: &mut impl Iterator<Item = u8>) -> Option<u32> {
    let mut number = 0_u32;
    for shift in (0..u32::BITS).step_by(5) {
        let group = value(steps)?;
        let bits = group & (MORE - 1);
        number |= bits.checked_shl(shift).filter(|n| n >> shift == bits)?;
        if group & MORE == 0 {
            return Some(number);
        }
    }
    None
}

impl Ways {
    /// The steps, each after the one it goes on from; none for a text that does not read: another
    /// character, an end within a step, one that goes on from a step not written yet, a step off
    /// the map's range.
    #[must_use]
    pub fn tree(&self) -> Option<Vec<WaysStep>> {
        let mut steps: Vec<WaysStep> = Vec::with_capacity(self.steps.len());
        let mut text = self.steps.bytes().peekable();
        let mut from = 0_u32;
        while text.peek().is_some() {
            let bits = value(&mut text)?;
            if bits & NEXT != 0 {
                from = from.checked_add(number(&mut text)?)?.checked_add(1)?;
            }
            let before = from.checked_sub(1);
            let (at, day) = match before {
                None => (self.origin, 0),
                Some(k) => steps.get(k as usize).map(|step| (step.at, step.day))?,
            };
            let day = if bits & LATER == 0 {
                day
            } else {
                day.checked_add(number(&mut text)?)?.checked_add(1)?
            };
            let (dx, dy) = DIRECTIONS[(bits & 7) as usize];
            steps.push(WaysStep {
                at: Pos {
                    x: at.x.checked_add_signed(i16::from(dx))?,
                    y: at.y.checked_add_signed(i16::from(dy))?,
                    level: at.level,
                },
                day,
                before,
                end: bits & END != 0,
            });
        }
        Some(steps)
    }
}
