//! A hero's routes to every tile at once (E24 M8, the third look; ADV-MOV-012;
//! `docs/epics/E24-design-m8.md` §8.70): what [`AdventureState::route`] answers for each tile, by one
//! run of the mouse's search to its end, for a client that shows the mouse's cursor in the mouse's
//! own frame.
//!
//! - **The same routes.** A route's run stops at its destination's first find (`ADV-QUIRK-71` on) or
//!   its pop (off), and its path is the destination's chain of sources as the nodes stand *then*:
//!   later steps of a whole run may find a cheaper node there, or on the way there. So the
//!   run is watched ([`Watch`]) and each place's chain taken in the moment its own route's run would
//!   have stopped.
//! - **One tree.** The chains share their beginnings: each is a [`Way`] with the one before it, an
//!   index below its own. A tile may have several: the one its route ends on, and the
//!   later, cheaper one the routes past it go over.
//! - **What it costs:** the one run, as a route to a tile nothing leads to does, and a look at each
//!   expanded node's neighbours. A chain is walked back to the nearest node whose own still holds
//!   ([`Chains::to`]); a node that changes ends those over it ([`Chains::ends_with`]).

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::{ROUTE_SLIPS, Ruleset};
use h3_contracts::HeroId;
use h3_heroes::HeroDetails;

use super::marks::{DIRECTION_SHIFT, FROM_PLACE, PLACE, REACHED};
use super::route::{DayMaxima, Route, RouteStep};
use super::{Cell, DIRECTION_MASK, Frame, Watch};
use crate::movement::DIRECTIONS;
use crate::ruleset::{AdventureRuleset, Weekday};
use crate::setup::Pos;
use crate::state::AdventureState;

/// A hero's routes to every tile its search reaches ([`AdventureState::ways`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ways {
    /// The hero's tile, where every route starts.
    pub origin: Pos,
    /// The steps of all of them, each after the one it goes on from; none but theirs.
    pub steps: Vec<Way>,
    /// Each tile a route leads to, by the index of its last step, in the order the search found them.
    pub ends: Vec<u32>,
}

/// A step of [`Ways`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Way {
    /// The step, as a route tells it.
    pub step: RouteStep,
    /// The step before it, none from the hero's tile.
    pub before: Option<u32>,
}

impl Ways {
    /// The route whose last step is `end`, one of [`Self::ends`].
    #[must_use]
    pub fn route(&self, end: u32) -> Route {
        let at = |index: u32| self.steps.get(index as usize);
        let back = core::iter::successors(at(end), |way| at(way.before?));
        let mut steps: Vec<RouteStep> = back.map(|way| way.step).collect();
        steps.reverse();
        Route {
            origin: self.origin,
            steps,
        }
    }
}

/// No step yet.
const NONE: u32 = u32::MAX;

/// What a node's chain is made of: its source, how it was entered, its cost.
type Link = (Pos, u32, u16);

/// The link of `cell`.
const fn link(cell: &Cell) -> Link {
    let marks = cell.marks & (REACHED | DIRECTION_MASK | FROM_PLACE);
    (cell.from, marks, cell.cost)
}

/// The step a cell's chain ends on, as it was made last.
#[derive(Debug, Clone, Copy)]
struct Made {
    /// The step, [`NONE`] before one.
    step: u32,
    /// The node's link then.
    link: Link,
    /// Whether nothing of the chain changed since: true of a cell only if of all before it.
    holds: bool,
    /// Whether the place's route was taken.
    ended: bool,
}

/// The chains of a run of the mouse's search as it goes: what [`Watch`] sees of it.
#[derive(Debug)]
pub(super) struct Chains {
    /// The hero's tile, to which none leads.
    origin: Pos,
    /// The route's stop is the destination's first find (`ADV-QUIRK-71` on), else its pop.
    first: bool,
    /// The maxima the days are counted over and the day's points left.
    days: (DayMaxima, u32),
    steps: Vec<Way>,
    ends: Vec<u32>,
    /// By the search's cells.
    made: Vec<Made>,
    /// How many places the run had reached.
    reached: usize,
    /// The cells of a chain walked back, and of the chains one change ends.
    cells: Vec<usize>,
}

impl Chains {
    /// Those of a run from `origin` over `cells` cells, by `first` and `days`.
    fn new((origin, cells): (Pos, usize), first: bool, days: (DayMaxima, u32)) -> Self {
        let none = Made {
            step: NONE,
            link: (Pos::new(0, 0, 0), 0, 0),
            holds: false,
            ended: false,
        };
        Self {
            origin,
            first,
            days,
            steps: Vec::new(),
            ends: Vec::new(),
            made: vec![none; cells],
            reached: 0,
            cells: Vec::new(),
        }
    }

    /// The cell of the node the link `(from, marks, _)` names as its source.
    fn source(frame: &Frame, (from, marks, _): Link) -> Option<usize> {
        frame.bounds.index(from, marks & FROM_PLACE != 0)
    }

    /// The step the chain of the node in `cell` ends on now; none for the start's, the one node whose
    /// source is its own tile.
    fn to(&mut self, frame: &Frame, cell: usize) -> Option<u32> {
        let mut at = cell;
        let mut before = None;
        while frame.cells[at].from != frame.bounds.pos(at) {
            if self.made[at].holds {
                before = Some(self.made[at].step);
                break;
            }
            self.cells.push(at);
            at = Self::source(frame, link(&frame.cells[at]))?;
        }
        while let Some(at) = self.cells.pop() {
            before = Some(self.step(frame, at, before));
        }
        before
    }

    /// The step onto the node in `cell` after `before`: the one made for it last where it is the
    /// same.
    fn step(&mut self, frame: &Frame, cell: usize, before: Option<u32>) -> u32 {
        let (node, (maxima, points)) = (&frame.cells[cell], self.days);
        let way = Way {
            step: RouteStep {
                pos: frame.bounds.pos(cell),
                direction: ((node.marks & DIRECTION_MASK) >> DIRECTION_SHIFT) as u8,
                day: maxima.day(u32::from(node.cost), points),
            },
            before,
        };
        let made = &mut self.made[cell];
        if self.steps.get(made.step as usize) != Some(&way) {
            made.step = u32::try_from(self.steps.len()).unwrap_or(NONE);
            self.steps.push(way);
        }
        (made.link, made.holds) = (link(node), true);
        made.step
    }

    /// The route to the place in `cell` ends here, unless it did before; the hero's own tile has
    /// none (a place of its own for one who flew off what he cannot stand on).
    fn end(&mut self, frame: &Frame, cell: usize) {
        let own = frame.bounds.pos(cell) == self.origin;
        if !core::mem::replace(&mut self.made[cell].ended, true) && !own {
            let end = self.to(frame, cell);
            self.ends.extend(end);
        }
    }

    /// The cells of the tiles round `cell`'s, their places and their pass nodes.
    fn round(frame: &Frame, cell: usize) -> impl Iterator<Item = usize> {
        let (bounds, pos) = (frame.bounds, frame.bounds.pos(cell));
        DIRECTIONS.iter().flat_map(move |&(dx, dy)| {
            let x = pos.x.wrapping_add_signed(dx.into());
            let y = pos.y.wrapping_add_signed(dy.into());
            let to = Pos::new(x, y, pos.level);
            [true, false]
                .into_iter()
                .filter_map(move |place| bounds.index(to, place))
        })
    }

    /// The node of `cell` changed: its chain, and those that went over it, hold no more. (Each was
    /// made once for its place here, so all of a run's cost no more than their making.)
    fn ends_with(&mut self, frame: &Frame, cell: usize) {
        self.made[cell].holds = false;
        self.cells.push(cell);
        while let Some(at) = self.cells.pop() {
            for next in Self::round(frame, at) {
                let made = self.made[next];
                if made.holds && Self::source(frame, made.link) == Some(at) {
                    self.made[next].holds = false;
                    self.cells.push(next);
                }
            }
        }
    }
}

impl Watch for Chains {
    fn popped(&mut self, frame: &Frame, cell: usize) {
        if !self.first && frame.cells[cell].marks & PLACE != 0 {
            self.end(frame, cell);
        }
    }

    fn expanded(&mut self, frame: &Frame, cell: usize) {
        // What it changed is round it.
        for at in Self::round(frame, cell) {
            let made = &self.made[at];
            if made.holds && made.link != link(&frame.cells[at]) {
                self.ends_with(frame, at);
            }
        }
        let found = core::mem::replace(&mut self.reached, frame.reached.len());
        if self.first {
            for k in found..self.reached {
                self.end(frame, frame.reached[k] as usize);
            }
        }
    }
}

impl AdventureState {
    /// `hero`'s routes to every tile its mouse's search reaches (ADV-MOV-012): for each tile exactly
    /// what [`Self::route`] answers for it, by one run; none for a hero not on the map. A query:
    /// nothing written, nothing drawn, nothing told that a route to each tile does not tell.
    // rule: ADV-MOV-012
    pub fn ways(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        hero: HeroId,
        weekday: Weekday,
    ) -> Option<Ways> {
        let on = self.hero(hero)?;
        let maxima = self.route_maxima(core, part, heroes, on, weekday);
        let map = self.map();
        let cells = [map.width(), map.height(), u16::from(map.levels()), 2];
        let cells = cells.into_iter().map(usize::from).product();
        let first = core.quirks().is_enabled(ROUTE_SLIPS);
        let mut chains = Chains::new((on.pos, cells), first, (maxima, on.movement));
        self.mouse_run((core, part), heroes, (on, None), &mut chains);
        Some(Ways {
            origin: on.pos,
            steps: chains.steps,
            ends: chains.ends,
        })
    }
}
