//! A walk streamed step by step and stopped by its player (F5; ADR-0017 point 13, MCL-Q87 (b),
//! the user at F5's checkpoint, ADV-Q69): `MoveHero` cut at its seam into the plan
//! ([`AdventureState::plan_move`]: the checks and the end decided, nothing written), the step
//! ([`AdventureState::tell_step`]: the tile, the points, the reveal, the sightings, `HeroStepped`)
//! and the end ([`AdventureState::end_move`]: the event, the visit, the guard, the battle, the
//! meeting, the boarding, the landing). `MoveHero` runs the three at once; `Walk` takes its plan's
//! first step and holds the rest as a [`WalkPlan`], which the game holds as a decision of the
//! hero's owner (GAM-DEC-014): the host takes each next step ([`AdventureState::walk_step`],
//! GAM-SYS-004), the last one followed by the plan's end ([`AdventureState::walk_end`]); the
//! owner's stop ends it where the hero may stand ([`AdventureState::walk_on`],
//! [`AdventureState::walk_stopped`]; ADV-MOV-013). `FlyTo` (E12 T39, ADV-MOV-016) is a flyer's
//! `Walk`, its steps up to a stop and that stop in one command ([`AdventureState::fly_to`]).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::{Ruleset, STOPPED_FLIGHT_UNGUARDED};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::HeroDetails;
use h3_kernel::{CanonicalHash, Rng, StateHasher};

use super::passage::Node;
use super::{AdventureState, Meets, StepVisit};
use crate::command::{AdventureCommandError, AdventureOutcome, Sink};
use crate::movement::{day_movement, details_of, hero_radius};
use crate::ruleset::{AdventureRuleset, ObjectTypeId, Visit, Weekday};
use crate::setup::Pos;

/// The rules a walk reads: the core, the adventure part, the game's store of heroes' details.
type Rules<'a> = (&'a Ruleset, &'a AdventureRuleset, &'a [Arc<HeroDetails>]);

/// A move planned whole before anything changes (F5, `move_hero`'s cut, its first part;
/// [`AdventureState::plan_move`]).
pub(crate) struct Plan<'p> {
    /// The hero's index among the heroes on the map.
    pub(crate) index: usize,
    /// The tile it starts on.
    pub(crate) start: Pos,
    /// The steps it takes: the path's first `walked` (a step toward a neighbour's visit is
    /// paid, not taken; a last step not paid, an event's stop and the compromise's cut leave the
    /// rest).
    pub(crate) walked: usize,
    /// The tile it ends on.
    pub(crate) at: Pos,
    /// Its points left at the end (a step toward a neighbour's visit paid as if taken).
    pub(crate) points: u32,
    /// Each taken step's points left after it and its node, when the plan recorded them.
    pub(crate) steps: Vec<(u32, Node)>,
    /// What its end does.
    pub(crate) end: PlanEnd<'p>,
    /// Whether only the original computer's own rules take it
    /// ([`AdventureState::plan_of_a_computer`]).
    pub(crate) computers: bool,
}

/// What a move's end does (F5): decided by the plan, applied by [`AdventureState::end_move`].
pub(crate) enum PlanEnd<'p> {
    /// The compromise's cut (`ADV-QUIRK-15` off, E08 decision 407): the index in the path of the
    /// step the revealed tile forbids.
    Cut(usize),
    /// The first step that fires an event, the taken steps' last: the event's object index.
    Event(usize),
    /// The path's last step costs more than the points left before it (ADV-MOV-006): not made,
    /// the points gone.
    Unpaid,
    /// The path's end: what its last step meets, the guard of the tile the move ends on, a
    /// landing's water tile and direction.
    Arrive {
        /// What the last step meets.
        visit: Option<Meets<'p>>,
        /// The guard of the tile the move ends on, by object index and type.
        guard: Option<(usize, ObjectTypeId)>,
        /// A landing's water tile and direction (ADV-SEA-003).
        landing: (Pos, usize),
    },
}

impl PlanEnd<'_> {
    /// Whether the last step lands (ADV-SEA-003): its sighting shows the hero on land.
    pub(crate) const fn lands(&self) -> bool {
        matches!(
            self,
            Self::Arrive {
                visit: Some(Meets::Land(_)),
                ..
            }
        )
    }
}

/// What a held walk's last step meets ([`Meets`] without the part's borrow: an object's visit by
/// its fields as the plan read them, its effect read again from its type at the end).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Met {
    /// An object's visit ([`StepVisit`]'s fields but the effect).
    Object {
        /// The object's index.
        object: usize,
        /// Its type.
        object_type: ObjectTypeId,
        /// The visited tile.
        tile: Pos,
        /// How it is visited.
        mode: Visit,
        /// Whether the step passes it.
        pass: bool,
        /// Whether it is visited from above.
        from_above: bool,
    },
    /// Another hero, by index among the heroes on the map.
    Hero(usize),
    /// An empty boat boarded, by boat index.
    Board(u32),
    /// A landing, by the boat's index.
    Land(u32),
}

impl Met {
    /// The held form of `meets`.
    const fn of(meets: Meets<'_>) -> Self {
        match meets {
            Meets::Object(visit) => Self::Object {
                object: visit.object,
                object_type: visit.object_type,
                tile: visit.tile,
                mode: visit.mode,
                pass: visit.pass,
                from_above: visit.from_above,
            },
            Meets::Hero(index) => Self::Hero(index),
            Meets::Board(boat) => Self::Board(boat),
            Meets::Land(boat) => Self::Land(boat),
        }
    }

    /// The meeting again, an object's effect read from its type in `part` (none if the part has
    /// no visit for it: never for a plan's own part).
    fn meets(self, part: &AdventureRuleset) -> Option<Meets<'_>> {
        match self {
            Self::Object {
                object,
                object_type,
                tile,
                mode,
                pass,
                from_above,
            } => part
                .object_type(object_type)
                .and_then(|ty| ty.kind.effect())
                .map(|effect| {
                    Meets::Object(StepVisit {
                        object,
                        object_type,
                        tile,
                        mode,
                        pass,
                        from_above,
                        effect,
                    })
                }),
            Self::Hero(index) => Some(Meets::Hero(index)),
            Self::Board(boat) => Some(Meets::Board(boat)),
            Self::Land(boat) => Some(Meets::Land(boat)),
        }
    }

    /// Its tag and fields into the hash.
    fn hash_into(self, h: &mut StateHasher) {
        match self {
            Self::Object {
                object,
                object_type,
                tile,
                mode,
                pass,
                from_above,
            } => {
                h.write_u8(0);
                h.write_len(object);
                object_type.hash_into(h);
                tile.hash_into(h);
                h.write_bool(mode == Visit::Enter);
                h.write_bool(pass);
                h.write_bool(from_above);
            }
            Self::Hero(index) => {
                h.write_u8(1);
                h.write_len(index);
            }
            Self::Board(boat) => {
                h.write_u8(2);
                h.write_u32(boat);
            }
            Self::Land(boat) => {
                h.write_u8(3);
                h.write_u32(boat);
            }
        }
    }
}

/// [`PlanEnd`] held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WalkEnd {
    /// [`PlanEnd::Cut`].
    Cut(usize),
    /// [`PlanEnd::Event`].
    Event(usize),
    /// [`PlanEnd::Unpaid`].
    Unpaid,
    /// [`PlanEnd::Arrive`].
    Arrive {
        /// What the last step meets.
        visit: Option<Met>,
        /// The guard of the tile the walk ends on.
        guard: Option<(usize, ObjectTypeId)>,
        /// A landing's water tile and direction.
        landing: (Pos, usize),
    },
}

impl WalkEnd {
    /// The held form of `end`.
    fn of(end: PlanEnd<'_>) -> Self {
        match end {
            PlanEnd::Cut(cut) => Self::Cut(cut),
            PlanEnd::Event(event) => Self::Event(event),
            PlanEnd::Unpaid => Self::Unpaid,
            PlanEnd::Arrive {
                visit,
                guard,
                landing,
            } => Self::Arrive {
                visit: visit.map(Met::of),
                guard,
                landing,
            },
        }
    }

    /// The end again, its meeting read from `part`.
    fn plan(self, part: &AdventureRuleset) -> PlanEnd<'_> {
        match self {
            Self::Cut(cut) => PlanEnd::Cut(cut),
            Self::Event(event) => PlanEnd::Event(event),
            Self::Unpaid => PlanEnd::Unpaid,
            Self::Arrive {
                visit,
                guard,
                landing,
            } => PlanEnd::Arrive {
                visit: visit.and_then(|met| met.meets(part)),
                guard,
                landing,
            },
        }
    }

    /// Whether the last step lands.
    const fn lands(self) -> bool {
        matches!(
            self,
            Self::Arrive {
                visit: Some(Met::Land(_)),
                ..
            }
        )
    }
}

/// A walk in progress (F5, GAM-DEC-014; [`crate::AdventureCommand::Walk`]): a move's plan, made
/// and checked whole at its command, whose steps the host takes one by one and whose end follows
/// its last. Its owner's alone: the path, the steps' points and the end are never in another
/// player's view (`docs/06-security.md`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkPlan {
    /// The hero.
    hero: HeroId,
    /// The tile it started on.
    start: Pos,
    /// The path as its command gave it.
    path: Vec<Pos>,
    /// Each step the walk takes (the path's first ones): the points left after it and whether
    /// the hero may stand there (a stop node).
    steps: Vec<(u32, bool)>,
    /// The points left at the end.
    points: u32,
    /// What its end does.
    end: WalkEnd,
}

impl WalkPlan {
    /// The walking hero.
    pub const fn hero(&self) -> HeroId {
        self.hero
    }

    /// The path as the walk's command gave it, the hero's own tile not included.
    pub fn path(&self) -> &[Pos] {
        &self.path
    }

    /// The number of steps the walk takes (the path's first ones: an event's stop, a visit from
    /// the tile before or a last step not paid takes fewer).
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether the walk takes no step (never for a held one).
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// Whether the hero may stand where the walk's first `taken` steps leave it (ADV-MOV-013): its
    /// start, or a stop node; not a flyer over water or an object, nor a water walker on water.
    pub fn stands_after(&self, taken: usize) -> bool {
        taken
            .checked_sub(1)
            .and_then(|step| self.steps.get(step))
            .is_none_or(|&(_, stop)| stop)
    }

    /// Whether the walk ends with a visit from the tile its last step leaves the hero on, of what
    /// stands on the path's last tile (an object or a hero not entered; E24's last task, L7): the
    /// original's walk makes it by a step of its own (`visit_from_neighbour`, from
    /// `hero_move_step` 0x4805E0) and reads the input before it (`hero_move_loop` 0x407F80), so a
    /// host's step makes it alone and a stop before it leaves it unmade (GAM-DEC-014).
    pub const fn visits_from_beside(&self) -> bool {
        ends_beside(
            matches!(self.end, WalkEnd::Arrive { .. }),
            self.path.len(),
            self.steps.len(),
        )
    }

    /// Whether the walk's end is a step of its own, behind its last: a visit from beside
    /// ([`Self::visits_from_beside`]), or the path's last step where the points left do not pay it,
    /// tried and not made, which takes them (ADV-MOV-006, MCL-Q189 (a)). The original's walk tries it
    /// in a pass of its own too, the input read before it (0x407F80), so a stop before it leaves the
    /// hero its points (GAM-DEC-014).
    pub const fn ends_by_a_step(&self) -> bool {
        self.visits_from_beside() || matches!(self.end, WalkEnd::Unpaid)
    }

    /// The tile the walk's first `taken` steps leave the hero on.
    fn tile_after(&self, taken: usize) -> Pos {
        taken
            .checked_sub(1)
            .and_then(|step| self.path.get(step).copied())
            .unwrap_or(self.start)
    }
}

/// Whether a move along a path of `path` tiles ends beside its last one: it goes to the path's end
/// (`arrives`: no event's stop, no cut) in `walked` steps, fewer than its tiles
/// ([`WalkPlan::visits_from_beside`]).
const fn ends_beside(arrives: bool, path: usize, walked: usize) -> bool {
    arrives && walked < path
}

/// The game state hash's part of a held walk (F5, game state hash v46).
impl CanonicalHash for WalkPlan {
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u16(self.hero.raw());
        self.start.hash_into(h);
        h.write_len(self.path.len());
        for pos in &self.path {
            pos.hash_into(h);
        }
        h.write_len(self.steps.len());
        for &(points, stop) in &self.steps {
            h.write_u32(points);
            h.write_bool(stop);
        }
        h.write_u32(self.points);
        match self.end {
            WalkEnd::Cut(cut) => {
                h.write_u8(0);
                h.write_len(cut);
            }
            WalkEnd::Event(event) => {
                h.write_u8(1);
                h.write_len(event);
            }
            WalkEnd::Unpaid => h.write_u8(3),
            WalkEnd::Arrive {
                visit,
                guard,
                landing: (water, direction),
            } => {
                h.write_u8(2);
                h.write_bool(visit.is_some());
                if let Some(met) = visit {
                    met.hash_into(h);
                }
                h.write_bool(guard.is_some());
                if let Some((index, object_type)) = guard {
                    h.write_len(index);
                    object_type.hash_into(h);
                }
                water.hash_into(h);
                h.write_len(direction);
            }
        }
    }
}

/// A move asked, not made ([`AdventureState::move_points`]): the steps `MoveHero` would take, each
/// with the points left after it and whether the hero may stand where it leaves it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovePoints {
    /// Each step's points left and whether its tile is a stop node.
    steps: Vec<(u32, bool)>,
    /// Whether an event that fires or the compromise's cut ends it, on its last step's tile.
    short: bool,
    /// Whether every other player is refused it.
    computers: bool,
}

impl MovePoints {
    /// The number of steps it takes.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether it takes no step (a visit from the hero's own tile).
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The points left after its step `step` (from 0), none for one it does not take.
    pub fn left(&self, step: usize) -> Option<u32> {
        self.steps.get(step).map(|&(left, _)| left)
    }

    /// Whether the same path walked may be stopped after its step `step` on that step's tile
    /// (ADV-MOV-013, ADV-MOV-016): a step short of its last, onto a tile the hero may stand on. As
    /// the walk itself is planned: a tile its player has not explored is a stop only where no
    /// flight over what the player knows takes the whole path (ADV-MOV-015).
    pub fn stops_after(&self, step: usize) -> bool {
        step + 1 < self.steps.len() && self.steps[step].1
    }

    /// Whether an event that fires on its last step's tile, or the compromise's cut, ends it there.
    pub const fn cut_short(&self) -> bool {
        self.short
    }

    /// Whether the rules every player moves by refuse it, and only what they give the original's
    /// computer takes it (E12 T38, T47): into the fog (ADV-MOV-015) or over the water an object is
    /// entered from or a monster stands on (ADV-MOV-009).
    pub const fn is_a_computer_s_alone(&self) -> bool {
        self.computers
    }
}

impl AdventureState {
    /// `Walk` (F5, ADV-MOV-013, GAM-DEC-014): `MoveHero`'s plan ([`Self::plan_move`], the same
    /// errors), then a plan of at most one step, an end by a step of its own one more
    /// ([`WalkPlan::ends_by_a_step`]), runs whole ([`Self::run_plan`]: nothing held);
    /// otherwise its first step is taken ([`Self::walk_step`]) and the rest returned as the
    /// outcome's walk in progress, the outcome holding nothing else.
    ///
    /// # Errors
    ///
    /// `MoveHero`'s; the state is then unchanged.
    pub(crate) fn walk<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        (player, id): (PlayerId, HeroId),
        path: &[Pos],
        turn: (Weekday, &mut Rng),
        sink: &mut S,
    ) -> Result<AdventureOutcome, AdventureCommandError> {
        let plan = self.plan_move(rules, (player, id), path, (true, None))?;
        let goes_on = matches!(plan.end, PlanEnd::Arrive { .. } | PlanEnd::Unpaid);
        let one_more = ends_beside(goes_on, path.len(), plan.walked);
        if plan.walked + usize::from(one_more) <= 1 {
            return Ok(self.run_plan(rules, (player, id), path, plan, turn, sink));
        }
        let walk = WalkPlan {
            hero: id,
            start: plan.start,
            path: path.to_vec(),
            steps: plan
                .steps
                .iter()
                .map(|&(points, node)| (points, node == Node::Stop))
                .collect(),
            points: plan.points,
            end: WalkEnd::of(plan.end),
        };
        self.walk_step(rules, player, &walk, 0, sink);
        Ok(AdventureOutcome {
            walk: Some(Arc::new(walk)),
            ..AdventureOutcome::default()
        })
    }

    /// The points `player`'s hero `id` would have left after each step of `path` that `MoveHero`
    /// takes, had it `points` left now (E31 T5f3, `cross-lane`, the ai lane's), and since E12 T39
    /// where a walk along it may be stopped and what ends it ([`MovePoints`]): the move's plan
    /// ([`Self::plan_move`]: the same checks, nothing written), each step priced at the points it
    /// leaves and the drop after it as `MoveHero` prices them (ADV-MOV-003 to ADV-MOV-006,
    /// ADV-SEA-004); `MoveHero`'s errors, and [`AdventureCommandError::TooFewPoints`] names the
    /// first step those points do not pay, the path's last too, which `MoveHero` tries. A step
    /// toward a neighbour's visit (paid, not taken) and the steps after an event that fires or the
    /// compromise's cut are not listed. The original's computer prices each step of its walk so as
    /// it takes it (`hero_move_step` 0x4805E0 at 0x480864), where its search priced the path ahead.
    ///
    /// # Errors
    ///
    /// `MoveHero`'s for that path with those points, and
    /// [`AdventureCommandError::TooFewPoints`] for a last step they do not pay.
    // rule: ADV-MOV-006
    pub fn move_points(
        &self,
        rules: Rules<'_>,
        (player, id): (PlayerId, HeroId),
        path: &[Pos],
        points: u32,
    ) -> Result<MovePoints, AdventureCommandError> {
        let plan = self.plan_move(rules, (player, id), path, (true, Some(points)))?;
        let steps = plan.steps.iter();
        Ok(MovePoints {
            steps: steps
                .map(|&(left, node)| (left, node == Node::Stop))
                .collect(),
            short: matches!(plan.end, PlanEnd::Event(_) | PlanEnd::Cut(_)),
            computers: plan.computers,
        })
    }

    /// Takes step `step` (from 0) of `player`'s walk in progress (F5, GAM-SYS-004): the hero on
    /// the step's tile with the points the plan left it there, the step told as `MoveHero` tells
    /// it ([`Self::tell_step`]). Nothing for a step past the walk's, or a hero no longer on the
    /// map (neither happens while the game holds the walk).
    // rule: GAM-SYS-004
    pub fn walk_step<S: Sink>(
        &mut self,
        (core, part, heroes): Rules<'_>,
        player: PlayerId,
        walk: &WalkPlan,
        step: usize,
        sink: &mut S,
    ) {
        let (Some(&(points, _)), Some(&to), Ok(index)) = (
            walk.steps.get(step),
            walk.path.get(step),
            self.heroes.binary_search_by_key(&walk.hero, |h| h.id),
        ) else {
            return;
        };
        let from = walk.tile_after(step);
        let details = details_of(heroes, walk.hero);
        let radius = hero_radius(core, part, details);
        let hero = &mut self.heroes[index];
        hero.pos = to;
        hero.movement = points;
        let lands = walk.end.lands() && step + 1 == walk.path.len();
        let told = (walk.hero, details, radius);
        self.tell_step(
            core,
            (player, index),
            told,
            (from, to),
            (points, lands),
            sink,
        );
    }

    /// Where `player`'s walk ends when its owner stops it after `taken` steps (ADV-MOV-013; the
    /// original reads the input only on a tile the hero may stand on, `hero_move_loop` 0x407B80,
    /// 0x407F22 to 0x407F7E): on the hero's tile when it is a stop node; on a pass node (a flyer
    /// over water or an object, a water walker on water) the steps up to the next stop node are
    /// taken now ([`Self::walk_step`]). Returns the steps taken in all: the walk's length when
    /// the next stop node is its last step, whose end then follows as a whole walk's
    /// ([`Self::walk_end`]: the original ends the walk there before it reads the input).
    // rule: ADV-MOV-013
    pub fn walk_on<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        player: PlayerId,
        walk: &WalkPlan,
        mut taken: usize,
        sink: &mut S,
    ) -> usize {
        while taken < walk.len() && !walk.stands_after(taken) {
            self.walk_step(rules, player, walk, taken, sink);
            taken += 1;
        }
        taken
    }

    /// The end of `player`'s walk after its last step (F5, GAM-SYS-004): the hero's points the
    /// plan's end (a step toward a neighbour's visit paid as if taken, none after a last step not
    /// paid), then the plan's end as
    /// `MoveHero`'s ([`Self::end_move`]).
    // rule: GAM-SYS-004
    pub fn walk_end<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        player: PlayerId,
        walk: &WalkPlan,
        turn: (Weekday, &mut Rng),
        sink: &mut S,
    ) -> AdventureOutcome {
        let Ok(index) = self.heroes.binary_search_by_key(&walk.hero, |h| h.id) else {
            return AdventureOutcome::default();
        };
        self.heroes[index].movement = walk.points;
        let at = walk.tile_after(walk.len());
        let end = walk.end.plan(rules.1);
        let ends = (&walk.path[..], walk.len(), at);
        self.end_move(rules, (player, walk.hero, index), ends, end, turn, sink)
    }

    /// The end of a walk its owner stopped after `taken` steps, short of its last or before its
    /// visit from beside (ADV-MOV-013; [`Self::walk_on`]'s stop node): nothing visited (the original's stopped walk returned no
    /// object, 0x4080E9), a garrison of the team crossed without its exchange (D-59), the hero's
    /// points those of its last step, the rest of the path dropped. A guard of the tile does not
    /// attack while `ADV-QUIRK-72` is on (`quirk.adventure.stopped_flight_unguarded`: the
    /// original tests a flyer's guard only at its planned destination, 0x480090, A-67); off, the
    /// stop is the move's end and the guard attacks ([`Self::visit_monster`]), as the
    /// compromise's cut (E08 decision 407). Only a flyer stands on a guarded tile before its
    /// walk's last step: a walker's, a water walker's and a sailor's guard ends the walk.
    // rule: ADV-MOV-013, ADV-MON-006
    pub fn walk_stopped(
        &self,
        rules: Rules<'_>,
        walk: &WalkPlan,
        taken: usize,
    ) -> AdventureOutcome {
        let (core, part, _) = rules;
        let guard = if core.quirks().is_enabled(STOPPED_FLIGHT_UNGUARDED) {
            None
        } else {
            self.guard_at(part, walk.tile_after(taken))
        };
        let outcome = guard.map_or_else(AdventureOutcome::default, |guard| {
            self.visit_monster(rules, walk.hero, guard)
        });
        AdventureOutcome {
            dropped: walk.path.len().saturating_sub(taken),
            ..outcome
        }
    }

    /// `FlyTo` (E12 T39, ADV-MOV-016, ADV-Q78; the design note's §56): a flying hero's `Walk`
    /// along `path` ([`Self::walk`]: its checks and errors, its first step), the steps after it up
    /// to the step `stop` ([`Self::walk_step`]) and its owner's stop there ([`Self::walk_on`],
    /// [`Self::walk_stopped`]). By construction it leaves what those commands leave, so a player
    /// gains nothing by it, and it is refused for no reason that reads a tile but `Walk`'s own: a
    /// walk that ends by `stop` (an event, the compromise's cut, a visit from that tile, before
    /// which the walk itself may be stopped) ends as it does ([`Self::walk_end`]), told by no
    /// refusal.
    ///
    /// # Errors
    ///
    /// [`AdventureCommandError::NotYourHero`]; [`AdventureCommandError::NotFlying`] for a hero
    /// without a flying level today or in a boat; [`AdventureCommandError::NoStop`] for a `stop`
    /// not short of the path's last step; then `Walk`'s. The state is then unchanged.
    // rule: ADV-MOV-016
    pub(crate) fn fly_to<S: Sink>(
        &mut self,
        rules: Rules<'_>,
        (player, id): (PlayerId, HeroId),
        (path, stop): (&[Pos], u32),
        (weekday, draws): (Weekday, &mut Rng),
        sink: &mut S,
    ) -> Result<AdventureOutcome, AdventureCommandError> {
        let stop = usize::try_from(stop).unwrap_or(usize::MAX);
        let hero = self.hero(id).filter(|hero| hero.owner == player);
        let hero = hero.ok_or(AdventureCommandError::NotYourHero(id))?;
        let spells = self.day_spells(id);
        let flying = day_movement(rules.0, details_of(rules.2, id), spells).flying;
        if flying.is_none() || hero.boat.is_some() {
            return Err(AdventureCommandError::NotFlying);
        }
        if stop >= path.len().saturating_sub(1) {
            return Err(AdventureCommandError::NoStop { step: stop });
        }
        let turn = (weekday, &mut *draws);
        let first = self.walk(rules, (player, id), path, turn, sink)?;
        let Some(walk) = first.walk else {
            return Ok(first);
        };
        let taken = walk.len().min(stop + 1);
        for step in 1..taken {
            self.walk_step(rules, player, &walk, step, sink);
        }
        let taken = self.walk_on(rules, player, &walk, taken, sink);
        Ok(if taken < walk.len() {
            self.walk_stopped(rules, &walk, taken)
        } else {
            self.walk_end(rules, player, &walk, (weekday, draws), sink)
        })
    }
}
