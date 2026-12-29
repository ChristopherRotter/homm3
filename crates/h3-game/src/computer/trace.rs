//! The turn's record (E31 T2k; `docs/epics/E31-design.md` §1, trace T-A): an opt-in list of the
//! events the policy already computes, for `h3 ai trace`, which compares them with the original's
//! (`clients/capture/h3trace.py`). Off by default ([`super::Memory::record`]); it never feeds a
//! choice and is not encoded, hashed or compared: a [`super::Memory`]'s encoding, hash and
//! equality ignore it, and a recorded game's commands are an unrecorded one's.
//!
//! The events follow the original's hooked calls (the capture harness's `xdd.c` section 12):
//! the turn's start (`ai_turn_start` 0x4297C0), each hero's turn (`ai_hero_turn` 0x5261F0), each
//! run of the destination (`ai_hero_destination` 0x42E0B0, the search's and the walk's replans),
//! each walk (`ai_hero_walk` 0x42FEE0), the middle (`ai_turn_middle` 0x428DD0) and the end.

use alloc::vec::Vec;

use h3_adventure::{HeroOnMap, Pos};
use h3_contracts::HeroId;
use h3_kernel::arith::SignedX87;

use super::memory::{Plan, Plans, Turn};
use crate::GameRuleset;

/// One event of a computer player's turn (the record's entries, in the order the policy meets
/// them).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TraceEvent {
    /// The turn's start and its records (CPU-STA-001).
    TurnStart(TraceStart),
    /// A hero's turn begins (`ai_hero_turn` 0x5261F0): a pick of the first pass, or of the second
    /// (`second`); the hero's tile, points and kept plan then.
    HeroTurn {
        /// The hero.
        hero: TraceHero,
        /// Whether the turn is in its second pass (after the middle).
        second: bool,
    },
    /// One run of the destination (CPU-PLN-006).
    Search(TraceSearch),
    /// A walk begins (`ai_hero_walk` 0x42FEE0's entry): the hero's tile and points (the turn's
    /// overlay applied, CPU-WLK-011).
    WalkStart(TraceHero),
    /// A walk is over (its reveal done): the hero's tile and points (the overlay applied).
    WalkEnd(TraceHero),
    /// The middle between the passes (`ai_turn_middle` 0x428DD0) begins: the player's mean weight
    /// then (+0x160; the start's, or the last payment's with trades, CPU-TRD-005).
    Middle {
        /// The mean weight.
        mean: i32,
    },
    /// The turn's end (its `EndTurn` given): each of the player's heroes on the map in the
    /// state's order, its points (the overlay applied) and kept plan.
    TurnEnd(Vec<TraceHero>),
}

/// The turn start's records (`ai_turn_start` 0x4297C0, the player's `ai_player_record` 0x692950 +
/// 0x98 × colour and fields of its player and heroes; CPU-STA-001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceStart {
    /// The day.
    pub day: u32,
    /// The turn's flag F (survey §1.1 step 4).
    pub flag: bool,
    /// The Eye value (+0x04).
    pub eyes: i32,
    /// The recruit reserve (+0x08), by resource.
    pub reserve: Vec<i32>,
    /// The means (+0x24), by resource.
    pub means: Vec<i32>,
    /// The demand (+0x40), by resource.
    pub demand: Vec<i32>,
    /// The market rates' row of the weights.
    pub markets: u8,
    /// The resource weights (+0x60, the original's `f64`s) as the engine computes them, by
    /// resource.
    pub weights: Vec<SignedX87>,
    /// The player's mean weight (+0x160).
    pub mean: i32,
    /// The player's mean artifact value (+0x164, an `f32` bit pattern).
    pub artifacts: u32,
    /// Each hero's experience weight (+0x109, an `f32` bit pattern), in ascending id order.
    pub experience: Vec<(HeroId, u32)>,
}

/// A hero's place and points, and its kept plan, at a point of the turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceHero {
    /// The hero.
    pub hero: HeroId,
    /// Its tile.
    pub at: Pos,
    /// Its points as the policy reads them (the state's less the turn's overlay).
    pub points: u32,
    /// Its kept plan (+0x35 to +0x43).
    pub plan: Option<TracePlan>,
}

/// A hero's kept plan (the original's hero +0x35 to +0x43).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TracePlan {
    /// The destination (+0x35, +0x39, +0x3D).
    pub destination: Pos,
    /// The cost beyond the points left (+0x41).
    pub beyond: u16,
    /// The must-go (+0x43).
    pub must_go: bool,
}

/// One run of the destination (`ai_hero_destination` 0x42E0B0; CPU-PLN-006): what it chose and
/// what it chose among.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceSearch {
    /// The hero.
    pub hero: HeroId,
    /// Whether it is a walk's replan (the mode flag clear, CPU-WLK-008).
    pub replan: bool,
    /// The search's budget.
    pub budget: i32,
    /// Whether the search was cut short by its bound.
    pub short: bool,
    /// The destination after the run (`ai_candidate`): its tile, value, cost, near and must-go.
    pub chosen: Option<Pos>,
    /// Its value (+4).
    pub value: i32,
    /// Its cost (+8).
    pub cost: i32,
    /// Whether it is near (+0xC).
    pub near: bool,
    /// Whether it is a must-go (+0xD).
    pub must_go: bool,
    /// The run's rate R.
    pub rate: i32,
    /// The destination's score.
    pub score: i32,
    /// Every candidate's tile, in the list's order.
    pub candidates: Vec<Pos>,
    /// Each candidate scored, in order, with its rate before the noise (the score as
    /// `ai_candidate_score` 0x42F980 has it before its draw, the kept destination's as scaled, per
    /// 100 points of its cost above 100, at least 1 when positive).
    pub scored: Vec<(Pos, i32)>,
    /// Each draw of the noise, in order (`random_between(1, 25)` at 0x42FBE9 as it returns it, 1
    /// to 25: the factor less 75), with the tile of the candidate it scored; the kept destination
    /// draws none. `h3 ai trace` hands them to the original (`H3AINOISE`, the capture harness's
    /// `xdd.c` section 12), whose noise they then are.
    pub draws: Vec<(Pos, u8)>,
    /// The hero's kept plan after the run.
    pub plan: Option<TracePlan>,
}

/// The record's switch and its events, kept in the memory beside the kept plans, and the census of
/// the defaults taken ([`Census`]): never compared (every two are equal), never encoded.
#[derive(Debug, Clone, Default)]
pub(super) struct Trace {
    /// Whether the record is on.
    pub(super) on: bool,
    /// The events not taken yet.
    pub(super) events: Vec<TraceEvent>,
    /// The defaults taken since the census was last taken (its `dropped` always 0 here: the
    /// errands count theirs in the turn's record, [`Dropped`]).
    pub(super) census: Census,
    /// Whether the heroes it selects are kept ([`super::Memory::show`]).
    pub(super) shown: bool,
    /// Those not taken yet.
    pub(super) selected: Vec<HeroId>,
}

/// How often the policy fell back where a stub stands (E31 T5e1; the sweep's census, `h3 ai
/// sweep`): an open decision of its own answered by the system's default (`AI-STUB-6`) and an
/// errand dropped at a step the engine's listings refuse (`AI-STUB-28`, its dialog then closed by
/// the default). Counted always, whatever the record's switch; like the record never a choice's
/// input, never encoded, hashed or compared ([`super::Memory::take_census`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Census {
    /// Its level-ups answered by the default (before its memory holds a turn).
    pub level_ups: u32,
    /// Its other open decisions answered by the default (outside its turn, the Seer's).
    pub decisions: u32,
    /// Its errands dropped at a refused step.
    pub dropped: u32,
}

/// The errands dropped since the census was last taken (`AI-STUB-28`; E31 T5e1), kept with the
/// turn's record, which every errand writes to: never compared (every two are equal), never
/// encoded.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Dropped(pub(super) u32);

impl Dropped {
    /// One more errand dropped.
    pub(super) const fn note(&mut self) {
        self.0 = self.0.saturating_add(1);
    }
}

impl PartialEq for Dropped {
    /// Always: the census is no part of the record's value.
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Dropped {}

impl PartialEq for Trace {
    /// Always: the record is no part of the memory's value.
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Trace {}

impl Plans {
    /// `hero` is selected (`hero_select` 0x417B20 at 0x52634C), kept where they are shown.
    pub(super) fn select(&mut self, hero: HeroId) {
        if self.1.shown {
            self.1.selected.push(hero);
        }
    }

    /// Records the event `event` makes of the kept plans, when the record is on.
    pub(super) fn trace(&mut self, event: impl FnOnce(&Self) -> TraceEvent) {
        if self.1.on {
            let made = event(self);
            self.1.events.push(made);
        }
    }
}

impl From<Plan> for TracePlan {
    fn from(plan: Plan) -> Self {
        Self {
            destination: plan.destination,
            beyond: plan.beyond,
            must_go: plan.must_go,
        }
    }
}

/// `hero`'s place, points (through `turn`'s overlay) and kept plan.
pub(super) fn hero(turn: &Turn, plans: &Plans, hero: &HeroOnMap) -> TraceHero {
    TraceHero {
        hero: hero.id,
        at: hero.pos,
        points: turn.points(hero),
        plan: plans.get(hero.id).map(TracePlan::from),
    }
}

/// The turn start's event of `turn`, its weights by `rules`.
pub(super) fn start(turn: &Turn, rules: &GameRuleset) -> TraceEvent {
    let record = &turn.record;
    TraceEvent::TurnStart(TraceStart {
        day: turn.day,
        flag: turn.flag,
        eyes: record.eyes,
        reserve: record.reserve.clone(),
        means: record.means.clone(),
        demand: record.demand.clone(),
        markets: record.markets,
        weights: record.weights(rules),
        mean: record.mean,
        artifacts: record.artifacts,
        experience: record
            .heroes
            .iter()
            .map(|(hero, values)| (*hero, values.experience))
            .collect(),
    })
}
