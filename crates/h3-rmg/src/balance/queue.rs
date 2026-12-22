//! Places by the time they are reached, the soonest first: a bucket for each of the next
//! [`SPAN`] times and a heap for what lies further off. Places of one time come in no order that
//! matters: a flood's times are the least there are, whichever of them goes on first.

use alloc::boxed::Box;
use alloc::collections::BinaryHeap;
use alloc::vec::Vec;
use core::cmp::Reverse;

/// The times ahead with a bucket each: more than a step costs at the game's prices.
const SPAN: usize = 512;
/// A bucket's end.
const NONE: u32 = u32::MAX;

/// The places waiting.
#[derive(Debug)]
pub(super) struct Queue {
    /// The time under way: none sooner is waiting.
    now: u32,
    /// Per time ahead, by its rest, the first of its places in `places`.
    heads: Box<[u32; SPAN]>,
    /// The buckets with a place, a bit each.
    filled: [u64; SPAN / 64],
    /// The places that got a bucket, each with the next of its own.
    places: Vec<[u32; 2]>,
    /// Those further off.
    far: BinaryHeap<Reverse<(u32, u32)>>,
}

impl Queue {
    /// An empty queue from time 0 on, with room for `count` places.
    pub(super) fn new(count: usize) -> Self {
        Self {
            now: 0,
            heads: Box::new([NONE; SPAN]),
            filled: [0; SPAN / 64],
            places: Vec::with_capacity(count),
            far: BinaryHeap::new(),
        }
    }

    /// `place` at `time`, not before the time under way.
    #[inline]
    pub(super) fn push(&mut self, time: u32, place: u32) {
        if time.wrapping_sub(self.now) >= SPAN as u32 {
            self.far.push(Reverse((time, place)));
            return;
        }
        let k = time as usize % SPAN;
        let head = &mut self.heads[k];
        self.places.push([place, *head]);
        *head = self.places.len() as u32 - 1;
        self.filled[k / 64] |= 1 << (k % 64);
    }

    /// The next place and its time.
    #[inline]
    pub(super) fn pop(&mut self) -> Option<(u32, u32)> {
        loop {
            let head = &mut self.heads[self.now as usize % SPAN];
            if let Some(&[place, next]) = self.places.get(*head as usize) {
                *head = next;
                return Some((self.now, place));
            }
            self.go_on()?;
        }
    }

    /// On to the next time a place waits for, the bucket under way being empty; none when none
    /// waits.
    #[inline]
    fn go_on(&mut self) -> Option<()> {
        let k = self.now as usize % SPAN;
        self.filled[k / 64] &= !(1 << (k % 64));
        // The words from the bucket's own on and round to it again.
        let ahead = (0..=SPAN / 64).find_map(|w| {
            let word = self.filled[(k / 64 + w) % (SPAN / 64)];
            let word = if w == 0 {
                word & u64::MAX << (k % 64)
            } else {
                word
            };
            (word != 0).then(|| (64 * w + word.trailing_zeros() as usize - k % 64) as u32)
        });
        let near = ahead.map(|ahead| self.now + ahead);
        match self.far.peek() {
            Some(&Reverse((time, place))) if near.is_none_or(|near| time <= near) => {
                self.far.pop();
                self.now = time;
                self.push(time, place);
            }
            _ => self.now = near?,
        }
        Some(())
    }
}
