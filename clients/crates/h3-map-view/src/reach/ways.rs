//! The host's ways to every tile (E24 M8, MCL-Q88 (a), MCL-Q37 (a)'s days;
//! `docs/epics/E24-design-m8.md` §8.62, §8.70): what the engine answers for the selected hero where
//! it stands (`GameQuery::Ways`, ADV-MOV-012: the original's mouse search, run once to its end),
//! asked once for each stand, so that every tile the mouse comes to and every click finds its way
//! here, in its own millisecond. A server's answer comes later than its question, so each is known
//! from its own millisecond on: what the screen showed before stays what a run again shows
//! ([`crate::replay::Replay`], the window's check).
//!
//! **What is kept.** The ways of a whole map are large (up to some megabytes where every tile of the
//! largest is reached), so of each hero the last stand's alone are kept whole. Of one before a trace
//! stays ([`Field::trace`]): the ways that were looked at ([`Looks`]), which is all a run again of
//! those milliseconds looks at.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;
use h3_protocol::wire::game::Ways as Told;

use super::{Stand, tile};
use crate::live::Arrow;
use crate::timeline::{self, GREEN};

/// A hero's way to a tile, as a click there shows it (`make_hero_path` 0x418DD0).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Way {
    /// Its arrows, in order from the hero's tile: a step today green, a later day's its red twin
    /// ([`GREEN`] more), the last the cross.
    pub arrows: Vec<Arrow>,
    /// The day its last step falls on, 0 today (the cursor's days, 0x40E98F).
    pub days: u32,
}

/// A step of a [`Field`]: its tile, its day and the step before it.
type Step = (Pos, u32, Option<u32>);

/// A tile by its column and row, on the hero's level.
type Tile = (u8, u8);

/// A hero's ways to every tile its search reaches, each made as it is looked at; or a trace of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// The hero's tile.
    origin: Pos,
    /// The steps, each after the one it goes on from.
    steps: Vec<Step>,
    /// Each tile's last step, by its column and row on the hero's level.
    ends: BTreeMap<Tile, usize>,
    /// The tiles a trace knows of, reached or not; none: whole.
    traced: Option<BTreeSet<Tile>>,
    /// The walk's arrows (`path_arrow_frames`, [`timeline::arrows`]).
    table: Arc<[u8]>,
}

impl Field {
    /// The ways `told` (the engine's answer), their arrows by the walk's `table`; none for ones that
    /// do not read, or off the map's 256 columns and rows.
    #[must_use]
    pub fn of(told: &Told, table: &[u8]) -> Option<Self> {
        let tree = told.tree()?;
        let mut steps = Vec::with_capacity(tree.len());
        let mut ends = BTreeMap::new();
        for step in &tree {
            let at = tile(step.at)?;
            if step.end {
                ends.insert((at.x, at.y), steps.len());
            }
            steps.push((at, step.day, step.before));
        }
        Some(Self {
            origin: tile(told.origin)?,
            steps,
            ends,
            traced: None,
            table: table.into(),
        })
    }

    /// The last step of the way to `to`, none where none leads; none outside of a tile a trace does
    /// not know of.
    fn end(&self, to: Pos) -> Option<Option<usize>> {
        let at = (to.x, to.y);
        let known = self.traced.as_ref().is_none_or(|t| t.contains(&at));
        let end = self.ends.get(&at).filter(|_| to.z == self.origin.z);
        known.then(|| end.copied())
    }

    /// The places of the steps to the one at `end`, the last first.
    fn back(&self, end: usize) -> impl Iterator<Item = usize> {
        let before = |&k: &usize| usize::try_from(self.steps.get(k)?.2?).ok();
        core::iter::successors(Some(end), before)
    }

    /// The day the way to `to` ends on, 0 today, none where none leads; none outside of a tile a
    /// trace does not know of.
    #[must_use]
    pub fn days(&self, to: Pos) -> Option<Option<u32>> {
        let end = self.end(to)?;
        Some(end.map(|end| self.steps[end].1))
    }

    /// The way to `to`, none where none leads; none outside of a tile a trace does not know of.
    #[must_use]
    pub fn way(&self, to: Pos) -> Option<Option<Way>> {
        Some(self.end(to)?.and_then(|end| self.to(end)))
    }

    /// The way whose last step is `end`.
    fn to(&self, end: usize) -> Option<Way> {
        let mut steps: Vec<&Step> = self.back(end).map(|k| &self.steps[k]).collect();
        steps.reverse();
        let tiles: Vec<Pos> = steps.iter().map(|step| step.0).collect();
        let mut arrows = timeline::arrows(&self.table, self.origin, &tiles)?;
        for (arrow, _) in arrows.iter_mut().zip(&steps).filter(|(_, s)| s.1 > 0) {
            arrow.arrow += GREEN;
        }
        let days = self.steps[end].1;
        Some(Way { arrows, days })
    }

    /// Its ways to the tiles `looked` alone: what a stand left behind is still asked.
    #[must_use]
    pub fn trace(&self, looked: BTreeSet<Tile>) -> Self {
        let ends = looked
            .iter()
            .filter_map(|at| Some((*at, *self.ends.get(at)?)));
        let ends: Vec<(Tile, usize)> = ends.collect();
        let on: BTreeSet<usize> = ends.iter().flat_map(|&(_, end)| self.back(end)).collect();
        // Each kept step's place among them, the one before it earlier as before.
        let places: BTreeMap<usize, usize> =
            on.iter().enumerate().map(|(k, &at)| (at, k)).collect();
        let place = |at: usize| places.get(&at).copied();
        let steps = on.iter().map(|&k| {
            let (at, day, before) = self.steps[k];
            let before = before.and_then(|k| place(usize::try_from(k).ok()?));
            (at, day, before.and_then(|k| u32::try_from(k).ok()))
        });
        Self {
            origin: self.origin,
            steps: steps.collect(),
            ends: (ends.into_iter())
                .filter_map(|(at, end)| Some((at, place(end)?)))
                .collect(),
            traced: Some(looked),
            table: Arc::clone(&self.table),
        }
    }
}

/// The ways asked of the host ([`crate::timeline::Loop::ways_asked`]): the millisecond and the
/// selected hero's stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaysAsked {
    /// The question's millisecond.
    pub at: u32,
    /// The hero's stand.
    pub stand: Stand,
}

/// The ways the host gave: from their millisecond on ([`WaysAsked::at`] the answer's here), none where
/// the game answered none (another's turn, a decision open).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaysGiven {
    /// The question, its millisecond the answer's.
    pub asked: WaysAsked,
    /// The ways.
    pub ways: Option<Arc<Field>>,
}

/// The tiles looked at from each stand whose ways are whole, or not given yet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Looks(Vec<(Stand, BTreeSet<Tile>)>);

impl Looks {
    /// The tile `at` looked at from `stand`.
    pub fn add(&mut self, stand: Stand, at: Tile) {
        if let Some((_, tiles)) = self.0.iter_mut().find(|(s, _)| *s == stand) {
            tiles.insert(at);
        } else {
            self.0.push((stand, BTreeSet::from([at])));
        }
    }

    /// Those looked at from `stand`, forgotten here.
    fn take(&mut self, stand: Stand) -> BTreeSet<Tile> {
        let at = self.0.iter().position(|(s, _)| *s == stand);
        at.map(|at| self.0.swap_remove(at).1).unwrap_or_default()
    }
}

/// The ways given so far, by their milliseconds: whole those of each hero's last stand, traces of
/// those before.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ways(Vec<WaysGiven>);

impl Ways {
    /// `given` told: of the hero's stands before a trace of what `looks` saw stays. Nothing where the
    /// stand's were told before: they are the same.
    pub fn give(&mut self, given: WaysGiven, looks: &mut Looks) {
        let stand = given.asked.stand;
        if self.told(stand) {
            return;
        }
        for before in &mut self.0 {
            let old = before.asked.stand;
            if old.hero == stand.hero
                && old != stand
                && let Some(ways) = before.ways.as_mut().filter(|w| w.traced.is_none())
            {
                *ways = Arc::new(ways.trace(looks.take(old)));
            }
        }
        let place = self.0.partition_point(|w| w.asked.at <= given.asked.at);
        self.0.insert(place, given);
    }

    /// The ways from `stand` known at `now`: none not given yet, else what was. (A stand is one
    /// state of the game for the hero, as for its reach: [`super::Hosted::reach`].)
    #[must_use]
    pub fn known(&self, now: u32, stand: Stand) -> Option<Option<&Arc<Field>>> {
        let until = self.0.partition_point(|w| w.asked.at <= now);
        let mut given = self.0[..until].iter().rev();
        (given.find(|w| w.asked.stand == stand)).map(|w| w.ways.as_ref())
    }

    /// Whether the ways from `stand` were told, known yet or not.
    #[must_use]
    pub fn told(&self, stand: Stand) -> bool {
        self.0.iter().any(|w| w.asked.stand == stand)
    }

    /// Whether what is kept of the ways from `stand` is a trace.
    #[must_use]
    pub fn traced(&self, stand: Stand) -> bool {
        let of = self.0.iter().find(|w| w.asked.stand == stand);
        of.and_then(|w| w.ways.as_ref())
            .is_some_and(|w| w.traced.is_some())
    }

    /// Whether one came at `now`.
    #[must_use]
    pub fn came(&self, now: u32) -> bool {
        self.0.binary_search_by_key(&now, |w| w.asked.at).is_ok()
    }
}

#[cfg(test)]
mod tests;
