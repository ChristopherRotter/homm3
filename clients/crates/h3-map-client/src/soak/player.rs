//! The seeded player at the map (E24, the soak): what it looks at when the map is at rest, and what it
//! does next.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use h3_map_view::live::Selected;
use h3_protocol::wire::game::{GameObservation, Object};
use h3_sdl::{Event, Key};
use h3_ui::ui::Item;

use super::hand::{Input, Over};
use super::{Finding, Played, kind, truth};
use crate::window::watch::{At, Watch};

/// A tile: its column, row and level.
type Tile = (u16, u16, u8);

/// A walk the player clicked: how it is judged at the next rest.
#[derive(Debug, Clone)]
struct Asked {
    hero: u16,
    from: Tile,
    to: Tile,
    /// The windows and boxes so far when it was asked: one since is an answer too.
    windows: usize,
    /// The hero's points, the treasury and the objects seen then: a change is one as well (a pile
    /// taken from beside).
    before: (Option<u32>, Vec<u32>, usize),
}

/// What a walk's visit changes at least one of ([`Asked::before`]).
fn before(view: &GameObservation, hero: u16) -> (Option<u32>, Vec<u32>, usize) {
    let own = view.adventure.heroes.iter().find(|h| h.id == hero);
    let points = own.and_then(|h| h.own.as_ref()).map(|own| own.movement);
    (points, view.treasury.clone(), view.adventure.objects.len())
}

/// The seeded player.
#[derive(Debug)]
pub(crate) struct Soak {
    /// The generator's state.
    rng: u64,
    /// The last day played.
    until: u32,
    pub(super) played: Played,
    /// The inputs to come.
    pub(super) queue: VecDeque<Input>,
    /// The window's clock at its last wait's end, and when the last input was given or the first
    /// one to come was chosen, ms.
    pub(super) clock: u64,
    pub(super) last: u64,
    /// What the window shows, as its caller names it, and whether the map's loop passed since the
    /// last wait.
    pub(super) what: String,
    pub(super) passed: bool,
    /// The window over the map.
    pub(super) over: Option<Over>,
    /// The places of each window a press changed.
    pub(super) live: BTreeMap<String, Vec<(i32, i32)>>,
    pub(super) before: u64,
    /// The closes given a window that stays.
    pub(super) quits: u32,
    /// The report's lines read of this view, and the map's clock then.
    lines: usize,
    ms: u32,
    /// Since when the map rests, and when it last did, ms.
    rests: Option<u32>,
    rested: u32,
    /// The view's day, and what was done this day.
    day: u32,
    acts: u32,
    /// The heroes with nothing left to do this day, the tiles gone for by a hero.
    done: BTreeSet<u16>,
    tried: BTreeSet<(u16, Tile)>,
    /// A target out of the view: the view centred there first.
    then: Option<(u16, Tile)>,
    asked: Option<Asked>,
    /// The answers given the box open.
    answers: u32,
    /// The windows and boxes so far.
    windows: usize,
    /// The last lines of the report.
    tail: VecDeque<String>,
    /// The quit question is open: its Cancel, not its OK.
    parting: bool,
    /// The rarer keys too ([`super::Options::wide`]), and whether another's turn shows already.
    wide: bool,
    others: bool,
    /// The computers play on a thread of their own ([`super::Options::apart`]), and whether the view
    /// waits for them now.
    apart: bool,
    pub(super) waits: bool,
    /// The act last chosen was an arrow key.
    arrow: bool,
    /// The selected hero by its place among the map's, where he stands and which way he faces.
    stood: Option<(usize, Tile, u32)>,
    /// The findings known already, and how many of each kind.
    known: BTreeSet<String>,
    kinds: BTreeMap<String, u32>,
    /// When the window's caller went on, the thread's time then, and the checks' own since.
    #[expect(
        clippy::disallowed_types,
        reason = "the freezes are measured in the machine's time"
    )]
    woke: Option<(std::time::Instant, u64)>,
    own: std::time::Duration,
}

/// The longest a pass may take, ms of the thread's own time: the map's, and one that plays the
/// computers' turns in the call (a thread's in play).
const SLOW: u64 = 400;
const SLOW_TURN: u64 = 20_000;

/// How long the map rests before it is looked at, ms: its redraws come each 180 ms.
const REST: u32 = 400;

/// The longest the map may go without a rest, ms: a computer's turn in sight ends long before.
const RESTLESS: u32 = 20 * 60 * 1000;

/// The acts of a human's day.
const ACTS: u32 = 24;

/// How often End Turn is pressed after them before the day is one that does not end.
const ENDS: u32 = 40;

/// Words of the view's report that tell of something amiss, and those of a line that has one of them
/// and does not: a dialog's facts (its button disabled), a dig the player is told he cannot do, a hire that
/// tries a horde before its dwelling.
const AMISS: [&str; 8] = [
    "refused",
    "failed",
    "not laid",
    "not drawn",
    "undrawn",
    "does not",
    "did not",
    "differs",
];
const FINE: [&str; 4] = [
    "dialog opened",
    "the dig refused",
    "refused: Town { error: NotStanding }",
    "refused: the turn's time ran out",
];

/// The lines of the report kept with a finding.
const TAIL: usize = 30;

/// A finding's first line: what follows it differs each time.
pub(super) fn first(what: &str) -> &str {
    what.lines().next().unwrap_or_default()
}

/// The time this thread ran, ns (Linux's alone; none elsewhere).
fn ran() -> u64 {
    let text = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap_or_default();
    (text.split(' ').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

impl Soak {
    pub(super) fn new(seed: u64, days: u32, wide: bool, apart: bool) -> Self {
        Self {
            rng: seed ^ 0x5350_4C4F_4954_2121,
            until: days,
            played: Played::default(),
            queue: VecDeque::new(),
            clock: 0,
            last: 0,
            what: String::new(),
            passed: false,
            over: None,
            live: BTreeMap::new(),
            before: 0,
            quits: 0,
            lines: 0,
            ms: 0,
            rests: None,
            rested: 0,
            day: 0,
            acts: 0,
            done: BTreeSet::new(),
            tried: BTreeSet::new(),
            then: None,
            asked: None,
            answers: 0,
            windows: 0,
            tail: VecDeque::new(),
            parting: false,
            wide,
            apart,
            waits: false,
            others: false,
            arrow: false,
            stood: None,
            known: BTreeSet::new(),
            kinds: BTreeMap::new(),
            woke: None,
            own: std::time::Duration::ZERO,
        }
    }

    /// A number below `n` (SplitMix64).
    pub(super) fn below(&mut self, n: u32) -> u32 {
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        u32::try_from((((z ^ (z >> 31)) >> 32) * u64::from(n)) >> 32).unwrap_or(0)
    }

    pub(super) const fn day(&self) -> u32 {
        self.day
    }

    /// A step of the player's written down.
    pub(super) fn did(&mut self, step: String) {
        self.played.steps.push(step);
    }

    /// Something amiss written down once, three of a kind at most.
    pub(super) fn finds(&mut self, what: String) {
        if !self.known.insert(what.clone()) {
            return;
        }
        let of_its_kind = self.kinds.entry(kind(first(&what))).or_default();
        *of_its_kind += 1;
        if *of_its_kind <= 3 {
            let at = (self.day, self.played.steps.len());
            self.did(format!("FOUND {}", what.lines().next().unwrap_or_default()));
            let tail = self.tail.iter().cloned().collect();
            self.played.found.push(Finding { what, at, tail });
        }
    }

    /// The view's report `lines` read on.
    pub(super) fn report(&mut self, lines: &[String]) {
        for line in lines.iter().map(|l| l.trim_start()) {
            if self.tail.len() == TAIL {
                self.tail.pop_front();
            }
            self.tail.push_back(line.to_owned());
            if line.contains("the quit question") {
                self.parting = !line.contains("answered");
            }
            // An arrow key toward a tile no hero enters asks the engine and is refused.
            let bumped = self.arrow && line.contains("a walk onto");
            if bumped {
                // (The view's whole report is read again at the end.)
                self.known.insert(format!("report: {line}"));
            }
            let fine = bumped || FINE.iter().any(|w| line.contains(w));
            if !fine && AMISS.iter().any(|w| line.contains(w)) {
                self.finds(format!("report: {line}"));
            }
        }
    }

    /// The window's caller goes on.
    #[expect(clippy::disallowed_types, reason = "as `woke`'s")]
    pub(super) fn woke(&mut self) {
        self.own = std::time::Duration::ZERO;
        self.woke = Some((std::time::Instant::now(), ran()));
    }

    /// Whether the caller took long since.
    pub(super) fn slow(&mut self, ms: u64) {
        let Some((woke, before)) = self.woke else {
            return;
        };
        let took = |d: std::time::Duration| u64::try_from(d.as_millis()).unwrap_or(u64::MAX);
        let wall = took(woke.elapsed().saturating_sub(self.own));
        if wall < SLOW {
            return;
        }
        let ran = (ran().saturating_sub(before) / 1_000_000).saturating_sub(took(self.own));
        let turn = self.queue.is_empty() && self.what == "the map";
        if ran >= if turn { SLOW_TURN } else { SLOW } {
            let what = self.what.clone();
            let last = self.played.steps.last().cloned().unwrap_or_default();
            self.finds(format!(
                "{ms} ms: a pass of {ran} ms at {what} after {last}"
            ));
        }
    }

    /// The steps that close or answer the box open.
    fn answer(&mut self, at: &At<'_, '_, '_>) {
        let map = at.replay.map();
        self.answers += 1;
        if self.answers == 1 {
            self.windows += 1;
        }
        let ms = at.ms;
        if self.parting && self.answers < 20 {
            self.press(250, Key::Escape);
            return self.did(format!("{ms} ms: the quit question: Escape"));
        }
        if self.answers > 40 {
            self.finds(format!("a box does not close: {:?}", map.drawn().message));
            self.give(10, Event::Quit);
            self.quits += 1;
            assert!(self.quits < 200, "the soak: a box never closes");
            return;
        }
        let choices: Vec<[i32; 2]> = (0..4).filter_map(|n| map.choice_at(n)).collect();
        let n = u32::try_from(choices.len()).unwrap_or(0);
        if n > 0 && self.answers <= 2 {
            let [x, y] = choices[usize::try_from(self.below(n)).unwrap_or(0)];
            self.click(200, (x, y));
            self.did(format!("{ms} ms: the box's choice at ({x}, {y})"));
        } else if map.asks() && self.answers % 4 == 3 {
            // A level-up's offers.
            let key = if self.below(2) == 0 {
                Key::Digit1
            } else {
                Key::Digit2
            };
            self.press(200, key);
        }
        let key = if map.asks() && self.below(10) < 2 || self.answers % 5 == 4 {
            Key::Escape
        } else {
            Key::Return
        };
        self.press(250, key);
        self.did(format!("{ms} ms: the box: {key:?}"));
    }

    /// The map at rest: held against its seat's view, then the next act.
    fn rest(&mut self, at: &mut At<'_, '_, '_>) {
        match truth::amiss(at) {
            Ok(lines) => lines.into_iter().for_each(|l| self.finds(l)),
            Err(why) => self.finds(format!("not compared: {why}")),
        }
        self.played.checks += 1;
        let Some(view) = at.session.as_deref().and_then(|s| s.view()) else {
            return;
        };
        if view.day != self.day {
            self.day = view.day;
            self.did(format!("{} ms: day {}", at.ms, view.day));
            (self.acts, self.then) = (0, None);
            self.done.clear();
            self.tried.clear();
        }
        self.judge(&view, at.ms);
        (self.arrow, self.others, self.parting) = (false, false, false);
        if self.day > self.until {
            self.did(format!("{} ms: the days are played", at.ms));
            self.give(10, Event::Quit);
            return;
        }
        self.acts += 1;
        self.act(at, &view);
    }

    /// The walk asked last, judged: the hero went, or something answered.
    fn judge(&mut self, view: &GameObservation, ms: u32) {
        let Some(asked) = self.asked.take() else {
            return;
        };
        let hero = view.adventure.heroes.iter().find(|h| h.id == asked.hero);
        let stands = hero.map(|h| (h.pos.x, h.pos.y, h.pos.level));
        let still = stands == Some(asked.from) && before(view, asked.hero) == asked.before;
        if still && self.windows == asked.windows {
            let (from, to) = (asked.from, asked.to);
            let there = view.adventure.objects.iter();
            let there = there
                .filter(|o| visited(o).contains(&to))
                .map(|o| (o.object_type, (o.anchor.x, o.anchor.y), o.owner, o.visited));
            self.finds(format!(
                "{ms} ms: hero {}'s walk from {from:?} to {to:?}, reached today, did nothing; \
                 there (type, anchor, owner, visited): {:?}",
                asked.hero,
                there.collect::<Vec<_>>()
            ));
        }
    }

    /// The next act on the map `at` rest.
    fn act(&mut self, at: &mut At<'_, '_, '_>, view: &GameObservation) {
        let (ms, drawn) = (at.ms, at.replay.map().drawn());
        let kingdom = std::sync::Arc::clone(&drawn.kingdom);
        let selected = drawn.selected;
        let hero = (at.ids.iter())
            .find(|(_, i)| Some(*i) == selected)
            .map(|i| i.0);
        let hero = hero.filter(|_| matches!(kingdom.selected, Selected::Hero(_)));
        if self.acts > ACTS + ENDS {
            let decision = at.session.as_deref().and_then(|s| s.decision());
            self.finds(format!(
                "the day does not end by {ENDS} End Turns: the players {:?}, the viewer {}, its \
                 decision {decision:?}, the map's hint {:?}",
                view.players, view.adventure.viewer, drawn.hint
            ));
            return self.give(10, Event::Quit);
        }
        if self.acts > ACTS {
            return self.key(ms, Key::E);
        }
        if let Some((id, to)) = self.then.take()
            && hero == Some(id)
        {
            return self.walk(at, (id, to), false);
        }
        if self.wide && self.below(100) < 8 {
            const RARE: [Key; 6] = [Key::N, Key::L, Key::T, Key::P, Key::I, Key::D];
            let n = usize::try_from(self.below(6)).unwrap_or(0);
            // New Game's and Load Game's questions, whose OK ends play: as the quit question.
            self.parting = n < 2;
            return self.key(ms, RARE[n]);
        }
        match self.below(100) {
            0..6 => {
                const PANEL: [Key; 9] = [
                    Key::K,
                    Key::Q,
                    Key::V,
                    Key::C,
                    Key::A,
                    Key::U,
                    Key::Z,
                    Key::W,
                    Key::Space,
                ];
                let n = usize::try_from(self.below(9)).unwrap_or(0);
                self.key(ms, PANEL[n]);
            }
            6..10 => {
                let n = usize::try_from(self.below(9)).unwrap_or(0);
                let buttons = at
                    .assets
                    .layout
                    .dialog
                    .items
                    .iter()
                    .filter_map(|i| match i {
                        Item::Button(b) if (3..12).contains(&b.id) => Some((b.at, b.size)),
                        _ => None,
                    });
                if let Some(([x, y], [w, h])) = buttons.collect::<Vec<_>>().get(n).copied() {
                    self.click(100, (x + w / 2, y + h / 2));
                    self.did(format!("{ms} ms: button {n}"));
                }
            }
            10..18 => {
                // A hero's or a town's slot, a double click opening its screen.
                let town = self.below(2) == 1;
                let count = if town {
                    kingdom.towns.len()
                } else {
                    kingdom.heroes.len()
                };
                let n = self
                    .below(u32::try_from(count.clamp(1, 5)).unwrap_or(1))
                    .cast_signed();
                let at = (if town { 770 } else { 641 }, 228 + 32 * n);
                self.click(100, at);
                if self.below(4) > 0 {
                    self.click(60, at);
                }
                self.did(format!(
                    "{ms} ms: {} slot {n}",
                    if town { "town" } else { "hero" }
                ));
            }
            18..23 => {
                const WAYS: [Key; 8] = [
                    Key::Up,
                    Key::PageUp,
                    Key::Right,
                    Key::PageDown,
                    Key::Down,
                    Key::End,
                    Key::Left,
                    Key::Home,
                ];
                let n = usize::try_from(self.below(8)).unwrap_or(0);
                self.arrow = true;
                self.key(ms, WAYS[n]);
            }
            23..25 => {
                let x = 16 + self.below(580).cast_signed();
                let y = 16 + self.below(530).cast_signed();
                self.give(100, Event::Pointer(Some((x, y))));
                self.give(40, Event::Key(Key::RightButton));
                self.give(400, Event::KeyUp(Key::RightButton));
                self.did(format!("{ms} ms: right ({x}, {y})"));
            }
            25..27 => self.key(ms, Key::M),
            27..29 => self.key(ms, Key::H),
            29 => self.key(ms, Key::Escape),
            _ => match hero {
                Some(id) if !self.done.contains(&id) => self.go(at, id, view),
                _ if kingdom.next_hero()
                    && self.done.len() < kingdom.heroes.len()
                    && self.acts < ACTS =>
                {
                    // The next hero; one with nothing left to do is put to sleep.
                    if hero.is_some() && self.below(3) == 0 {
                        self.key(ms, Key::Z);
                    }
                    self.key(ms, Key::H);
                }
                _ => self.key(ms, Key::E),
            },
        }
    }

    /// A key of the map's.
    fn key(&mut self, ms: u32, key: Key) {
        self.press(120, key);
        self.did(format!("{ms} ms: {key:?}"));
    }

    /// The hero `id` sent somewhere: mostly onto an object it reaches today, else over the land, at
    /// times onto one far off.
    fn go(&mut self, at: &mut At<'_, '_, '_>, id: u16, view: &GameObservation) {
        let moves = match at.session.as_deref_mut().map(|s| s.moves(id)) {
            Some(Ok(Some(Some(moves)))) => moves,
            Some(Err(why)) => return self.finds(format!("no moves: {why}")),
            _ => {
                self.done.insert(id);
                return;
            }
        };
        let nodes = moves.nodes().unwrap_or_default();
        let reached = nodes
            .iter()
            .skip(1)
            .zip(&moves.left)
            .filter(|(_, left)| **left > 0);
        let reached: Vec<Tile> = reached.map(|(p, _)| (p.x, p.y, p.level)).collect();
        let near: BTreeSet<Tile> = reached.iter().copied().collect();
        // Each object's tile it is visited from, how much it draws: a monster little, that the
        // heroes live for weeks.
        let mut marks: Vec<(Tile, u32)> = Vec::new();
        let mut far: Vec<Tile> = Vec::new();
        for object in &view.adventure.objects {
            for tile in visited(object) {
                let tried = self.tried.contains(&(id, tile));
                if near.contains(&tile) && !tried {
                    let own = object.owner == Some(view.adventure.viewer) || object.visited;
                    marks.push((
                        tile,
                        if object.monster.is_some() {
                            1
                        } else if own {
                            2
                        } else {
                            12
                        },
                    ));
                } else if !near.contains(&tile) && object.monster.is_none() && !tried {
                    far.push(tile);
                }
            }
        }
        for other in view.adventure.heroes.iter().filter(|h| h.id != id) {
            let tile = (other.pos.x, other.pos.y, other.pos.level);
            if near.contains(&tile) && !self.tried.contains(&(id, tile)) {
                marks.push((tile, 4));
            }
        }
        let pick = |soak: &mut Self, all: &[Tile]| {
            let n = u32::try_from(all.len()).unwrap_or(0);
            all.get(usize::try_from(soak.below(n.max(1))).unwrap_or(0))
                .copied()
        };
        let all: u32 = marks.iter().map(|m| m.1).sum();
        let to = match self.below(100) {
            0..10 if !far.is_empty() => pick(self, &far),
            0..75 if all > 0 => {
                let mut n = self.below(all);
                let mark = marks.iter().find(|(_, w)| {
                    let here = n < *w;
                    n = n.saturating_sub(*w);
                    here
                });
                mark.map(|m| m.0)
            }
            // The tree's last nodes are the farthest.
            _ => pick(self, &reached[reached.len() - reached.len().div_ceil(3)..]),
        };
        let Some(to) = to else {
            self.done.insert(id);
            return;
        };
        self.tried.insert((id, to));
        self.walk(at, (id, to), near.contains(&to));
    }

    /// The hero `id` walked by two clicks onto `to`, its way shown by the first, at times stopped;
    /// a tile out of the view found through the minimap first.
    fn walk(&mut self, at: &At<'_, '_, '_>, (id, to): (u16, Tile), today: bool) {
        let (ms, view) = (at.ms, at.replay.map().drawn().view);
        let place = |v: u16, corner: i32| 32 * (i32::from(v) - corner) + 16;
        let point = (place(to.0, view.x), 8 + place(to.1, view.y));
        let shown = (12..596).contains(&point.0) && (12..548).contains(&point.1) && to.2 == view.z;
        let Some(seen) = at.session.as_deref().and_then(|s| s.view()) else {
            return;
        };
        let map = &seen.adventure;
        if !shown {
            // Another level's: not gone for by the mouse.
            if to.2 != view.z || self.then.is_some() {
                return;
            }
            let on = |v: u16, size: u16| (i32::from(v) * 144 + 72) / i32::from(size.max(1));
            let mini = (630 + on(to.0, map.width), 26 + on(to.1, map.height));
            self.then = Some((id, to));
            self.click(100, mini);
            self.did(format!("{ms} ms: the minimap at {mini:?} for {to:?}"));
            return;
        }
        let from = map.heroes.iter().find(|h| h.id == id);
        let Some(from) = from.map(|h| (h.pos.x, h.pos.y, h.pos.level)) else {
            return;
        };
        self.click(100, point);
        self.click(260, point);
        let stop = self.below(100) < 12;
        if stop {
            let after = 100 + self.below(900);
            if self.below(2) == 0 {
                self.press(after, Key::F12);
            } else {
                self.click(after, (300, 280));
            }
        }
        self.did(format!(
            "{ms} ms: hero {id} from {from:?} to {to:?}{}{}",
            if today { "" } else { ", past today" },
            if stop { ", stopped" } else { "" }
        ));
        if today && !stop {
            self.asked = Some(Asked {
                hero: id,
                from,
                to,
                windows: self.windows,
                before: before(&seen, id),
            });
        }
    }
}

/// The tiles `object` is visited from: its mask's, 8 columns by 6 rows ending at its anchor.
fn visited(object: &Object) -> Vec<Tile> {
    let at = object.anchor;
    let bits = (0..48_u16).filter(|bit| object.visitable.0 >> bit & 1 == 1);
    let tile = |bit: u16| {
        let (dx, dy) = (7 - bit % 8, 5 - bit / 8);
        Some((at.x.checked_sub(dx)?, at.y.checked_sub(dy)?, at.level))
    };
    bits.filter_map(tile).collect()
}

impl Watch for Soak {
    #[expect(clippy::disallowed_types, reason = "as `woke`'s")]
    fn pass(&mut self, at: &mut At<'_, '_, '_>) {
        let began = std::time::Instant::now();
        self.passed = true;
        // A view set up anew: its clock and its report begin again.
        if at.ms < self.ms || at.lines.len() < self.lines {
            (self.lines, self.rested) = (0, at.ms);
            self.parting = false;
        }
        self.ms = at.ms;
        self.waits = self.apart && at.replay.map().drawn().waiting;
        self.report(at.lines.get(self.lines..).unwrap_or_default());
        self.lines = at.lines.len();
        if self.over.is_some() {
            self.windows += 1;
        }
        self.turned(at);
        self.look(at);
        self.own += began.elapsed();
    }
}

impl Soak {
    /// The selected hero turned where he stands: a step of its own, for a finding on his facing.
    fn turned(&mut self, at: &At<'_, '_, '_>) {
        let drawn = at.replay.map().drawn();
        let stands = drawn.selected.zip(drawn.hero).map(|(index, hero)| {
            let tile = (u16::from(hero.at.x), u16::from(hero.at.y), hero.at.z);
            (index, tile, hero.facing.number())
        });
        if let (Some((of, on, before)), Some((index, tile, now))) = (self.stood, stands)
            && (of, on) == (index, tile)
            && before != now
        {
            let ms = at.ms;
            self.did(format!(
                "{ms} ms: hero {index} turns from {before} to {now} on {tile:?}"
            ));
        }
        self.stood = stands;
    }

    /// The map looked at in a pass: at rest it is judged and played on, a box or a cover answered.
    fn look(&mut self, at: &mut At<'_, '_, '_>) {
        if !self.queue.is_empty() || !at.shown || at.session.is_none() {
            return;
        }
        // (A turn's time out: its box comes with the next millisecond, its seat told the next day already.)
        let told = at
            .lines
            .last()
            .and_then(|l| l.trim_start().split_once(" ms: "));
        let out = told.filter(|(_, line)| line.ends_with("the expiry's box"));
        if out.is_some_and(|(ms, _)| ms.parse().is_ok_and(|ms: u32| ms > at.ms)) {
            return;
        }
        let map = at.replay.map();
        let drawn = map.drawn();
        // (A Shipyard's boat dialog is no box.)
        if map.boxed() || drawn.cover.is_some() || drawn.shipyard.is_some() {
            self.rests = None;
            self.answer(at);
            return;
        }
        self.answers = 0;
        let asks = at.replay.asked_at().is_some() || at.replay.walk_asked().is_some();
        let others = drawn.waiting || drawn.computer || drawn.replaying;
        if !map.idle() || asks || others || at.replay.step_asked().is_some() {
            self.rests = None;
            // Escape somewhere in another's turn, once in some of them.
            if self.wide && others && !self.others {
                self.others = true;
                if self.below(3) == 0 {
                    let after = 50 + self.below(4_000);
                    self.press(after, Key::Escape);
                    let ms = at.ms;
                    return self.did(format!("{ms} ms: Escape in another's turn, {after} ms on"));
                }
            }
            if at.ms.saturating_sub(self.rested) > RESTLESS {
                self.rested = at.ms;
                let r = &*at.replay;
                let asked = [
                    ("reach", r.reach_asked().is_some()),
                    ("walk", r.walk_asked().is_some()),
                    ("step", r.step_asked().is_some()),
                    ("answer", r.answer_asked().is_some()),
                    ("level", r.level_asked().is_some()),
                    ("revisit", r.revisit_asked().is_some()),
                    ("battle", r.battle_asked().is_some()),
                    ("turns", r.turns_asked().is_some()),
                    ("town", r.town_asked().is_some()),
                    ("hero", r.hero_asked().is_some()),
                    ("dialog", r.dialog_asked().is_some()),
                ];
                let asked: Vec<&str> = asked.iter().filter(|a| a.1).map(|a| a.0).collect();
                let what = format!(
                    "the map does not rest: idle {}, waiting {}, a computer's turn {}, replaying {}, \
                     hidden {}, a switch {}, a dissolve {}, asked {asked:?}",
                    map.idle(),
                    drawn.waiting,
                    drawn.computer,
                    drawn.replaying,
                    drawn.hidden,
                    drawn.switch.is_some(),
                    drawn.dissolve.is_some()
                );
                self.finds(what);
                self.give(10, Event::Quit);
            }
            return;
        }
        let since = *self.rests.get_or_insert(at.ms);
        if at.ms.saturating_sub(since) >= REST {
            (self.rests, self.rested) = (None, at.ms);
            self.rest(at);
        }
    }
}
