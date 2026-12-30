//! The seeded player's hand (E24, the soak): the script of the window with no display, which gives the
//! inputs the player chose at their times and looks after the hosted windows and battles by itself:
//! some presses at random and at the places a press changed the window before, then its keys until it
//! closes.

use std::cell::RefCell;
use std::rc::Rc;

use h3_sdl::{Event, Key, Script, Waited};

use super::player::Soak;

/// An input to come.
#[derive(Debug, Clone, Copy)]
pub(super) struct Input {
    /// How long after the one before, ms.
    pub(super) after: u32,
    pub(super) event: Event,
    /// What the hand learns by it.
    pub(super) mark: Mark,
}

/// What the hand learns by an input's moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mark {
    Nothing,
    /// The frame before a press.
    Before,
    /// The frame after a press at the point.
    After((i32, i32)),
}

/// A window over the map.
#[derive(Debug)]
pub(super) struct Over {
    /// What the window's caller names it.
    pub(super) name: String,
    /// The presses to make before it is closed.
    pub(super) budget: u32,
    /// The keys given to close it.
    pub(super) tries: u32,
    /// When it came up, ms.
    pub(super) began: u64,
}

/// The keys a window is tried with.
const KEYS: [Key; 22] = [
    Key::Up,
    Key::Down,
    Key::Left,
    Key::Right,
    Key::PageUp,
    Key::PageDown,
    Key::Home,
    Key::End,
    Key::Tab,
    Key::Space,
    Key::Digit1,
    Key::Digit2,
    Key::Digit3,
    Key::A,
    Key::B,
    Key::D,
    Key::E,
    Key::H,
    Key::M,
    Key::R,
    Key::S,
    Key::T,
];

/// The keys that close a window, in turn.
const CLOSES: [Key; 3] = [Key::Escape, Key::Return, Key::Escape];

/// The most keys a window that stays open is given before it is a finding, and before play is
/// ended.
const STAYS: u32 = 40;
const GIVEN_UP: u32 = 400;

/// The longest a battle may take by Auto Combat, ms.
const BATTLE: u64 = 30 * 60 * 1000;

/// The hand.
#[derive(Debug)]
pub(super) struct Hand(Rc<RefCell<Soak>>);

impl Hand {
    pub(super) const fn new(soak: Rc<RefCell<Soak>>) -> Self {
        Self(soak)
    }
}

impl Script for Hand {
    fn wait(&mut self, now: u64, timeout_ms: u32, shown: &[u32], _: bool) -> Waited {
        self.0.borrow_mut().wait(now, timeout_ms, shown)
    }

    fn told(&mut self, what: &str) {
        let mut soak = self.0.borrow_mut();
        if soak.what != what {
            what.clone_into(&mut soak.what);
        }
    }
}

/// The map's own name for the hand ([`crate::window`]'s loop).
const MAP: &str = "the map";

impl Soak {
    /// An input to come, `after` the one before it or, the first, after now.
    fn put(&mut self, input: Input) {
        if self.queue.is_empty() {
            self.last = self.clock;
        }
        self.queue.push_back(input);
    }

    /// An event `after` ms after the last.
    pub(super) fn give(&mut self, after: u32, event: Event) {
        self.put(Input {
            after,
            event,
            mark: Mark::Nothing,
        });
    }

    /// A key pressed `after` ms after the last input and let go.
    pub(super) fn press(&mut self, after: u32, key: Key) {
        self.give(after, Event::Key(key));
        self.give(30, Event::KeyUp(key));
    }

    /// The mouse moved to `at` and clicked.
    pub(super) fn click(&mut self, after: u32, at: (i32, i32)) {
        self.give(after, Event::Pointer(Some(at)));
        self.give(40, Event::Click { down: true, at });
        self.give(40, Event::Click { down: false, at });
    }

    /// The window's wait: the next input at its time, else the time over.
    fn wait(&mut self, now: u64, timeout_ms: u32, shown: &[u32]) -> Waited {
        let ms = now / 1_000_000;
        self.slow(ms);
        self.over_map(ms);
        if self.queue.is_empty() && self.over.is_some() {
            self.at_window(ms);
        }
        let end = now + u64::from(timeout_ms) * 1_000_000;
        let mut waited = Waited {
            now: end,
            ..Waited::default()
        };
        if let Some(next) = self.queue.front().copied() {
            let due = (self.last + u64::from(next.after)) * 1_000_000;
            if due <= end {
                self.queue.pop_front();
                waited.now = due.max(now);
                waited.events.push(next.event);
                self.last = waited.now / 1_000_000;
                self.marked(next.mark, shown);
            }
        }
        // The clock is the player's own: a tenth of its time for a computer that thinks apart.
        if self.waits {
            std::thread::sleep(std::time::Duration::from_nanos((waited.now - now) / 10));
        }
        self.clock = waited.now / 1_000_000;
        self.passed = false;
        self.woke();
        waited
    }

    /// What `mark` learns of the frame `shown`.
    fn marked(&mut self, mark: Mark, shown: &[u32]) {
        // A sum of some of its pixels: a change shows in it all but always.
        let sum = || {
            (shown.iter().step_by(5)).fold(0_u64, |sum, &p| {
                (sum ^ u64::from(p))
                    .wrapping_mul(0x0100_0000_01B3)
                    .rotate_left(5)
            })
        };
        match mark {
            Mark::Nothing => {}
            Mark::Before => self.before = sum(),
            Mark::After(at) => {
                if sum() != self.before
                    && let Some(over) = &self.over
                {
                    let points = self.live.entry(over.name.clone()).or_default();
                    if !points.contains(&at) && points.len() < 400 {
                        points.push(at);
                    }
                }
            }
        }
    }

    /// Whether the wait is the map's own, or a window's over it: what is up kept.
    fn over_map(&mut self, ms: u64) {
        if self.passed && self.what == MAP {
            if let Some(over) = self.over.take() {
                self.queue.clear();
                self.did(format!("{ms} ms: {} closed", over.name));
            }
            return;
        }
        // A wait inside the map's pass that names nothing.
        let name = if self.what == MAP {
            "a wait of the map's"
        } else {
            self.what.as_str()
        };
        if self.over.as_ref().is_some_and(|o| o.name == name) {
            return;
        }
        let name = name.to_owned();
        self.queue.clear();
        self.did(format!("{ms} ms: {name}"));
        // A window over a window has what is left of the first one's presses.
        let (budget, tries, began) = match self.over.take() {
            Some(under) => (under.budget, under.tries, under.began),
            None if name == "battle" => (self.below(6), 0, ms),
            None => (4 + self.below(40), 0, ms),
        };
        self.over = Some(Over {
            name,
            budget,
            tries,
            began,
        });
    }

    /// The next inputs of the window up.
    fn at_window(&mut self, ms: u64) {
        let Some(mut over) = self.over.take() else {
            return;
        };
        let points = self.live.get(&over.name).cloned().unwrap_or_default();
        let live = |soak: &mut Self| {
            let n = u32::try_from(points.len()).unwrap_or(0);
            points
                .get(usize::try_from(soak.below(n.max(1))).unwrap_or(0))
                .copied()
        };
        if over.budget > 0 {
            over.budget -= 1;
            let anywhere = (self.below(800).cast_signed(), self.below(600).cast_signed());
            let at = match self.below(100) {
                0..45 => live(self).unwrap_or(anywhere),
                45..85 => anywhere,
                85..91 => {
                    let n = usize::try_from(self.below(22)).unwrap_or(0);
                    self.press(120, KEYS[n]);
                    self.did(format!("{ms} ms:   {:?}", KEYS[n]));
                    self.over = Some(over);
                    return;
                }
                91..96 => {
                    let at = live(self).unwrap_or(anywhere);
                    self.give(120, Event::Pointer(Some(at)));
                    self.give(40, Event::Key(Key::RightButton));
                    self.give(300, Event::KeyUp(Key::RightButton));
                    self.did(format!("{ms} ms:   right {at:?}"));
                    self.over = Some(over);
                    return;
                }
                _ => {
                    let from = live(self).unwrap_or(anywhere);
                    let to = live(self).unwrap_or(anywhere);
                    self.give(120, Event::Pointer(Some(from)));
                    self.give(
                        40,
                        Event::Click {
                            down: true,
                            at: from,
                        },
                    );
                    self.give(60, Event::Pointer(Some(to)));
                    self.give(
                        60,
                        Event::Click {
                            down: false,
                            at: to,
                        },
                    );
                    self.did(format!("{ms} ms:   drag {from:?} {to:?}"));
                    self.over = Some(over);
                    return;
                }
            };
            self.did(format!("{ms} ms:   click {at:?}"));
            self.give(60, Event::Pointer(Some(at)));
            let down = Event::Click { down: true, at };
            self.put(Input {
                after: 60,
                event: down,
                mark: Mark::Before,
            });
            self.give(60, Event::Click { down: false, at });
            let after = Event::Pointer(Some(at));
            self.put(Input {
                after: 120,
                event: after,
                mark: Mark::After(at),
            });
        } else if over.name == "battle" {
            // Auto Combat, left alone a while (a key stops it, 0x4741F9), then its result closed or a box
            // answered; asked again where it was only stopped. Between two humans it is off, as the
            // original's (0x46BB40): a stack defends, and in the end the side to act retreats.
            match over.tries % 4 {
                0 if over.tries == 4 => self.press(600, Key::D),
                0 if over.tries >= 12 => {
                    self.press(600, Key::R);
                    self.did(format!("{ms} ms:   retreat"));
                }
                1 if over.tries >= 12 => self.press(2_000, Key::Return),
                0 => {
                    self.press(600, Key::A);
                    self.did(format!("{ms} ms:   Auto Combat"));
                }
                3 => self.press(1000, Key::Escape),
                _ => self.press(if over.tries % 4 == 1 { 30_000 } else { 1000 }, Key::Return),
            }
            over.tries += 1;
            if ms.saturating_sub(over.began) > BATTLE {
                self.stays(&over);
            }
        } else {
            let n = usize::try_from(over.tries).unwrap_or(0);
            let key = CLOSES[n % CLOSES.len()];
            if n % 8 == 7 {
                let at = live(self).unwrap_or((400, 300));
                self.click(200, at);
            } else {
                self.press(250, key);
            }
            over.tries += 1;
            if over.tries > STAYS {
                self.stays(&over);
            }
        }
        self.over = Some(over);
    }

    /// The window `over` stays open: a finding, then play ended.
    ///
    /// # Panics
    /// Play does not end by the window's close either (the run's catch takes it).
    fn stays(&mut self, over: &Over) {
        if over.tries == STAYS + 1 || over.name == "battle" {
            self.finds(format!("{} does not close", over.name));
        }
        if over.tries > GIVEN_UP || over.name == "battle" {
            self.quits += 1;
            self.give(10, Event::Quit);
            assert!(self.quits < 200, "the soak: {} never ends", over.name);
        }
    }
}
