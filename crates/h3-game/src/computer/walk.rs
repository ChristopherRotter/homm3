//! The walk (E31 T2j; survey `docs/rules/surveys/E31-computer-player.md` §1.4, §1.10): a computer
//! hero's walk to its destination, `ai_hero_walk` 0x42FEE0 ([`Walk`], CPU-WLK-001) along the path
//! its last search built (`ai_walk_path` 0x430610 on `pathfinder_build_path` 0x56A0D0, [`path`],
//! CPU-WLK-002), node by node: the Dimension Door (`ai_walk_dimension_door` 0x430AB0, [`door`],
//! CPU-WLK-005), the Fly and Water Walk casts (`ai_walk_cast` 0x4309A0, CPU-WLK-004), the step
//! (`ai_hero_step` 0x42FC50, CPU-WLK-003) with its boats ([`boats`], CPU-WLK-006) and the replans
//! (`ai_hero_destination` 0x42E0B0 with the mode flag clear, CPU-WLK-008); after it the reveal
//! (`ai_hero_search_and_walk` 0x5267B0 at 0x5269D5..0x526A81, CPU-WLK-009).
//!
//! The engine takes one command a call: the walk is the memory's (the turn's frame), each call
//! going on from its [`Phase`] until a command or its end. A move is a `MoveHero` over a stretch,
//! from a node to the first place, the first entrance the hero visits or the path's last; a
//! flyer's onto a place beside a monster it goes on from is a `FlyTo`, a walk along the next
//! stretch too stopped there (E12 T39, ADV-MOV-016: no guard met; [`Walk::passing`]). Inside
//! a stretch the original takes no decision but its last-step test (the Door is tested only at a
//! node whose source is a place, the stretch's first; `ai_walk_cast`'s points test passes for the
//! rest once it passed at the first; the last step tested at each node on the live points, a
//! flyer's crossing ending at the stretch's end, never in mid-flight: `ADV-QUIRK-91`), and its
//! steps are priced as the engine moves them (E31 T5f3). The casts, the Door and the boats' purchases
//! are the engine's commands, issued only where its legal listings hold them; else the
//! original's failure path is taken. The points the original writes itself are the turn's
//! overlay (CPU-WLK-011); the walk's step outcome is read from the state before the move and the
//! stretch's last node, never by applying anything.

mod boats;
mod door;
mod gate;
mod path;
mod portal;

#[cfg(test)]
mod tests;

use alloc::boxed::Box;
use alloc::vec::Vec;

use h3_adventure::search::marks::{
    BOAT, CASTLE_GATE, FLY, PLACE, STOP, TOWN_PORTAL, VISIT_HERE, WATER_WALK,
};
use h3_adventure::{
    AdventureCommand, AdventureCommandError, AdventureSpell, HeroOnMap, MovePoints, Pos, SearchFog,
    SearchMode,
};
use h3_content::STOPPED_FLIGHT_UNGUARDED;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_kernel::Rng;

pub(super) use boats::{marks, purchase};

use super::battle;
use super::equip::Held;
use super::errand::Errand;
use super::fight::Fighter;
use super::grail;
use super::left::Left;
use super::memory::{Plan, Plans, Reader, Turn, ZEROED, write_count, write_maybe_pos, write_pos};
use super::objects::{self, Class};
use super::plan::{self, Candidate, Walking, around, entrance, spell_of, ways};
use super::shop::ahead;
use super::slips;
use super::start;
use super::turn::{owner, planning};
use super::vision;
use crate::{Actor, GameCommand, GameRuleset, GameState, legal_commands};

/// The replans' budget at least (0x430160: 350).
const LEAST_BUDGET: i32 = 350;

/// The node whose cost is the replans' budget at most (0x43011B: the eighth, index 7).
const BUDGET_NODE: usize = 7;

/// The points from which the walk plans again at a place (0x430337: 100).
const REPLAN_POINTS: u32 = 100;

/// A node of the walk's path (`pathfinder_node`, 30 bytes, copied by `ai_walk_path` 0x430610):
/// what the walk, its casts and its Door read of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Node {
    /// Its tile (+0).
    pub(super) pos: Pos,
    /// Its marks (+4, `h3_adventure::search::marks`).
    pub(super) marks: u32,
    /// The movement points its path spends (+0x18).
    pub(super) cost: u16,
}

/// How a move's stretch ends for the walk (`ai_hero_step` 0x42FC50 after `hero_move_step`
/// 0x4805E0), read before the move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Ending {
    /// No object at its end, no guard's fight: the step goes on (0x42FEC7).
    Plain,
    /// An object at its end, a boat boarded or a landing (`hero_move_step` 0x48143B..0x481528):
    /// the visit's bookkeeping (`hero_visit_here` 0x4ACCA0 at 0x42FE6D), the walk's end.
    Visit,
    /// A guard's fight (`guard_attack` 0x481900 setting the out flag at 0x481AB2, the step's
    /// second out flag): the walk's end (0x42FE56).
    Guard,
}

/// Where a walk stands between two calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Phase {
    /// Before its first node: the empty path's end and the visit here (0x430047..0x430113).
    Start,
    /// At the node [`Walk::next`], before its Door and its Fly.
    Node,
    /// At the node after its Fly: its Water Walk and its step.
    Walking,
    /// At the node after its casts: its step.
    Step,
    /// The stretch from [`Walk::next`] to `end` moved; `last` its last step's flag, `ending`
    /// what its end is.
    Moved {
        /// The stretch's last node.
        end: usize,
        /// Whether its last step is the walk's last (0x4302D4).
        last: bool,
        /// What its end is.
        ending: Ending,
        /// The hero's day maximum before the move (E31 T4e2: a visit's gain is its rise).
        maximum: u32,
        /// Whether the hero was in a boat before the move (a boarding or a landing converts the
        /// points and the maximum: no gain).
        boat: bool,
    },
    /// A command that ends the walk was given (the Door, Summon Boat, the visit here).
    Over,
    /// The stretch to the node `end` (the first) entered an own town, whose visit
    /// (`super::visit`) ran before the step's bookkeeping, which is next (E31 T3e); the second
    /// the hero's points before the visit's own gain (E31 T4e2, [`visit_here`]).
    Visited(usize, u32),
    /// At the node after its stretch's errand, the attacker's split for a battle with a human side
    /// (E31 T4c, `super::battle::before_attack`) or a purchase's preparation
    /// (`super::shop::ahead::before_visit`): the stretch's move, without the errand again.
    Armed,
    /// On the player's Grail target with its destination there (E31 T5g): the dig ([`Walk::dig`]).
    Dig,
    /// The dig was given: the target refreshed, then the end (E31 T5g).
    Dug,
}

/// A walk in progress (`ai_hero_walk` 0x42FEE0's frame; CPU-WLK-001).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Walk {
    /// The walking hero.
    pub(super) hero: HeroId,
    /// The path (`ai_walk_path` 0x430610's node copies, in walking order).
    pub(super) path: Vec<Node>,
    /// The index of the node the walk is at (`ebp − 0x10`).
    pub(super) next: usize,
    /// The cost of the node the hero stands on (`ebp − 0x18`): 0 at the path's start.
    pub(super) before: u16,
    /// Whether no step was made on this path yet (`ebp − 0x20`).
    pub(super) first: bool,
    /// The replans' budget, once per walk (0x430118..0x43016F).
    pub(super) budget: i32,
    /// The destination (`ai_candidate`), its cost lowered by each step, rewritten by the replans.
    pub(super) destination: Candidate,
    /// Its score.
    pub(super) score: i32,
    /// The destination's tile when it was unexplored before the walk (`ai_hero_search_and_walk`
    /// 0x5267B0's flag and tile), for the reveal.
    pub(super) reveal: Option<Pos>,
    /// The turn's boat marks of the hero's turn (CPU-WLK-007), dropped with the walk.
    pub(super) marks: Vec<Pos>,
    /// Where it stands.
    pub(super) phase: Phase,
    /// The hero's artifacts before the move given last, for what it gives (CPU-ART-015): dealt
    /// with at the next call, before the step's bookkeeping, as the original does inside the visit.
    pub(super) held: Option<Held>,
    /// The walk to a goal an agent chose ([`super::choose_or_ask`], ADR-0034 point 3): the other
    /// players' heroes in sight as it started, in ascending order. It keeps its destination, no
    /// replan, and ends where another one comes into sight; none for the port's own walk.
    pub(super) chosen: Option<Vec<HeroId>>,
}

/// How a flyer's walk goes on past a tile a monster guards ([`Walk::passing`]; E12 T39).
#[derive(Debug, Clone, PartialEq, Eq)]
enum Past {
    /// This `FlyTo`, stopped on the tile.
    Stopped(AdventureCommand),
    /// The move along this path, which visits the node of this index from the tile.
    Visiting(Vec<Pos>, usize),
}

/// What a call of the walk gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Resumed {
    /// The next command; the walk goes on at the next call.
    Command(GameCommand),
    /// The walk of this hero is over (its reveal done).
    Over(HeroId),
    /// The hero's move entered its own town (`town_visit` 0x4AB0CE): its visit runs first
    /// (`ai_town_visit` 0x5253D0, E31 T3e); the walk goes on at the next call after it.
    Visit(HeroId, TownId),
    /// The errand to run before the walk goes on (E31 T4c: the attacker's split before its
    /// move; a purchase's preparation before the visit; since `AI-STUB-37` was narrowed the builds
    /// and the arrangement after a gain); the walk goes on at the next call after it.
    Errand(Box<Errand>),
}

/// What one of the walk's routines leaves the walk to do.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Next {
    /// Go on.
    On,
    /// Give this command.
    Command(GameCommand),
    /// Visit this town first.
    Visit(TownId),
    /// Run this errand first.
    Errand(Box<Errand>),
    /// End the walk.
    End,
}

/// What a call of the walk reads and writes besides the walk.
pub(super) struct Ctx<'c> {
    pub(super) state: &'c GameState,
    pub(super) rules: &'c GameRuleset,
    pub(super) player: PlayerId,
    pub(super) turn: &'c mut Turn,
    pub(super) plans: &'c mut Plans,
    pub(super) rng: &'c mut Rng,
    /// The variant's fog of the replans' searches ([`super::plan::Planner::fog`]).
    pub(super) fog: SearchFog,
    /// Whether the player's listing gives a dig of its hero where it stands, asked of one its
    /// `state` accepts ([`Walk::dig`]): the fair variant's state is a world without events
    /// ([`super::choose_fair`]); always so in the faithful one, whose state is the game.
    pub(super) digs: &'c dyn Fn(HeroId) -> bool,
}

impl Ctx<'_> {
    /// Whether the walk asks for what the rules give the original's computer alone (the move
    /// into the fog, ADV-MOV-015; the Door a human's cast would be refused or charged for,
    /// ADV-SPL-007; E12 T38, AI-Q101; the flight over water an object is entered from or a
    /// monster's, ADV-MOV-009, T47): the faithful variant's alone. The fair one
    /// ([`super::choose_fair`]) plays by a human's rules whatever its seat, and knows of a hidden
    /// tile no more than a guess, so a move into the fog it asked for the game could refuse.
    fn original(&self) -> bool {
        self.fog == SearchFog::Computer
    }

    /// Whether the walk moves onto tiles its player has not explored (ADV-MOV-015, `ADV-QUIRK-89`;
    /// [`Self::original`]'s, where the rules let the seat).
    // rule: ADV-MOV-015
    fn enters_the_fog(&self) -> bool {
        self.original()
            && (self.state.adventure()).computer_moves_into_the_fog(self.rules.core(), self.player)
    }

    /// The original's points set to 0 for `hero` (CPU-WLK-011).
    fn zero(&mut self, hero: HeroId) {
        self.turn.spend(hero, ZEROED);
    }

    /// Whether the game accepts `command` of the player now (its legal listing,
    /// `crate::legal_commands`).
    fn accepts(&self, command: &GameCommand) -> bool {
        legal_commands(self.state, self.rules, Actor::Player(self.player)).contains(command)
    }

    /// The cast of the adventure spell `effect` by `hero`, without a target, if the game accepts
    /// it.
    fn cast(&self, hero: HeroId, effect: AdventureSpell) -> Option<GameCommand> {
        spell_of(self.rules, effect)
            .map(|spell| GameCommand::Cast {
                hero,
                spell,
                target: None,
            })
            .filter(|command| self.accepts(command))
    }
}

impl Walk {
    /// The walk of `hero` from `walking`, the planning's outcome (`ai_hero_search_and_walk`
    /// 0x5267B0 at 0x5269B7 and `ai_hero_walk` 0x42FEE0 to 0x43016F; CPU-WLK-001), with the turn's
    /// boat marks `marks`: the destination's tile kept for the reveal when the player has not
    /// explored it; on the player's Grail target `target` with its destination there, the dig
    /// (0x42FF14..0x42FFFC, CPU-WLK-012: [`Phase::Dig`], no path); else the path from the last
    /// search ([`path::build`], its cut rewriting the destination); the replans' budget, the cost
    /// of the eighth node or the last, at most the points left (`points`, the overlay's), at least
    /// 350.
    // rule: CPU-WLK-001, CPU-WLK-009, CPU-WLK-012
    pub(super) fn start(
        (state, rules): (&GameState, &GameRuleset),
        (fog, left): (SearchFog, &Left),
        (hero, target): (&HeroOnMap, Option<Pos>),
        walking: Walking,
        (plans, points): (&mut Plans, u32),
        marks: Vec<Pos>,
    ) -> Self {
        let Walking {
            search,
            mut destination,
            score,
        } = walking;
        let reveal = destination.pos.and_then(|pos| {
            if state.adventure().is_explored(hero.owner, pos) {
                plan::frontier(state, rules, (hero, fog, left), pos)
            } else {
                Some(pos)
            }
        });
        if target == Some(hero.pos) && destination.pos == Some(hero.pos) {
            return Self {
                hero: hero.id,
                path: Vec::new(),
                next: 0,
                before: 0,
                first: true,
                budget: 0,
                destination,
                score,
                reveal,
                marks,
                phase: Phase::Dig,
                held: None,
                chosen: None,
            };
        }
        let built = path::build(search.as_ref(), hero.pos, destination.pos);
        built.cut(hero.id, (&mut destination, plans));
        let points = i32::from_ne_bytes(points.to_ne_bytes());
        let budget = built
            .path
            .get(built.path.len().saturating_sub(1).min(BUDGET_NODE))
            .map_or(0, |node| i32::from(node.cost).min(points).max(LEAST_BUDGET));
        Self {
            hero: hero.id,
            path: built.path,
            next: 0,
            before: 0,
            first: true,
            budget,
            destination,
            score,
            reveal,
            marks,
            phase: Phase::Start,
            held: None,
            chosen: None,
        }
    }

    /// This walk as one to a goal an agent chose ([`Self::chosen`]), `state` as it starts.
    pub(super) fn chosen_goal(self, state: &GameState, player: PlayerId) -> Self {
        Self {
            chosen: Some(others(state, player).collect()),
            ..self
        }
    }

    /// One call of the walk in `ctx`'s turn (CPU-WLK-001): from its phase until a command, kept in
    /// the turn's frame, or its end, its reveal done ([`Self::reveal`]). The hero no longer the
    /// player's on the map (lost) ends it (`ai_hero_step` 0x42FE2D). A move, a visit here and a
    /// dig lift the hero off its tile (CPU-WLK-015).
    pub(super) fn resume(mut self, ctx: &mut Ctx<'_>) -> Resumed {
        let hero = self.hero;
        match self.go(ctx) {
            Next::Command(command) => {
                // Each step lifts the hero off its tile first (`mobilize_hero` 0x4175E0 at
                // 0x480914), as do the visit here (0x430095) and the dig (0x40EDBB); a spell or a
                // purchase leaves it as it stands.
                if let GameCommand::Adventure(
                    AdventureCommand::MoveHero { .. }
                    | AdventureCommand::FlyTo { .. }
                    | AdventureCommand::Revisit { .. }
                    | AdventureCommand::Dig { .. },
                ) = command
                {
                    ctx.turn.show(false);
                }
                ctx.turn.walk = Some(self);
                Resumed::Command(command)
            }
            Next::Visit(town) => {
                ctx.turn.walk = Some(self);
                Resumed::Visit(hero, town)
            }
            Next::Errand(errand) => {
                ctx.turn.walk = Some(self);
                Resumed::Errand(errand)
            }
            Next::On | Next::End => {
                self.reveal(ctx);
                Resumed::Over(hero)
            }
        }
    }

    /// The walk's phases from where it stands: the next command, a town's visit, or its end; before
    /// any of them what follows the last move's gains ([`Held::errand`], CPU-ART-015).
    // rule: CPU-WLK-001, CPU-ART-015
    fn go(&mut self, ctx: &mut Ctx<'_>) -> Next {
        loop {
            let adventure = ctx.state.adventure();
            let Some(hero) = adventure
                .hero(self.hero)
                .filter(|hero| hero.owner == ctx.player)
            else {
                return Next::End;
            };
            let gained = self.held.take().zip(ctx.state.hero(hero.id));
            let follows = gained
                .and_then(|(held, details)| held.errand(ctx.rules.core(), (hero.id, details)));
            if let Some(errand) = follows {
                return Next::Errand(Box::new(errand));
            }
            let next = match self.phase {
                Phase::Start => self.begin(ctx, hero),
                Phase::Node => self.node(ctx, hero),
                Phase::Walking => self.walking(ctx, hero),
                Phase::Step => self.step(ctx, hero),
                Phase::Armed => self.stretch(ctx, hero, true),
                Phase::Moved {
                    end,
                    last,
                    ending,
                    maximum,
                    boat,
                } => self.moved(ctx, hero, (end, last, ending), (maximum, boat)),
                Phase::Visited(end, before) => {
                    visit(ctx, hero, self.path[end].pos, before);
                    Next::End
                }
                Phase::Over => {
                    // After a visit here (`begin`) the path's first node is its exit planned.
                    let exit = self.path.first();
                    if let Some(from) = exit.and_then(|exit| ways::exit(ctx.state, exit.pos)) {
                        came_through(ctx, hero, from);
                    }
                    Next::End
                }
                Phase::Dig => self.dig(ctx, hero),
                Phase::Dug => {
                    // `hero_dig` 0x40EC90 at 0x40F153: every colour not defeated refreshes its
                    // target (`player_puzzle_target_refresh` 0x4BAED0); the others' start anew at
                    // their turn's start before they read it.
                    refresh(ctx);
                    Next::End
                }
            };
            if next != Next::On {
                return next;
            }
        }
    }

    /// The dig on the player's Grail target (`ai_hero_walk` 0x42FEE0 at 0x42FF14..0x42FFFC;
    /// CPU-WLK-012): with its points (the overlay's, +0x4D) its day's maximum (+0x49), the
    /// engine's `Dig` where it accepts it (`hero_dig` 0x40EC90; the target refreshed after,
    /// [`Phase::Dug`]), else the target cleared (`hero_dig`'s refusals of a computer, free:
    /// 0x40ED0F, 0x40ED79, 0x40EE8F); with fewer points they go to 0. The walk ends either way. A
    /// dig the fair variant's world accepts and its player's listing does not give (an event on the
    /// tile, TWN-DIG-001; [`Ctx::digs`]) is not given: the tile is remembered until the week turns
    /// ([`Left::refuse`]) and the target computed again without it (CPU-TRN-007; AI-Q98).
    // rule: CPU-WLK-012, CPU-TRN-007
    fn dig(&mut self, ctx: &mut Ctx<'_>, hero: &HeroOnMap) -> Next {
        if ctx.turn.points(hero) != hero.max_movement {
            ctx.zero(hero.id);
            return Next::End;
        }
        let dig = GameCommand::Adventure(AdventureCommand::Dig { hero: hero.id });
        if !ctx.accepts(&dig) {
            ctx.turn.record.grail.target = None;
            return Next::End;
        }
        if !(ctx.digs)(hero.id) {
            ctx.turn.record.left.refuse(hero.pos);
            refresh(ctx);
            return Next::End;
        }
        self.phase = Phase::Dug;
        Next::Command(dig)
    }

    /// The path's start (0x430047..0x430113): an empty path sets the points to 0 and ends the
    /// walk; a first node marked [`VISIT_HERE`] (a teleporter's exit from the hero's own tile)
    /// visits the object the hero stands on (`hero_visit_here` 0x4ACCA0: the destination cleared
    /// when it is that tile, the points less 1; the engine's `Revisit`) and ends it.
    fn begin(&mut self, ctx: &mut Ctx<'_>, hero: &HeroOnMap) -> Next {
        let Some(node) = self.path.first() else {
            ctx.zero(hero.id);
            return Next::End;
        };
        if node.marks & VISIT_HERE == 0 {
            self.phase = Phase::Node;
            return Next::On;
        }
        let revisit = GameCommand::Adventure(AdventureCommand::Revisit { hero: hero.id });
        if !ctx.accepts(&revisit) {
            ctx.zero(hero.id);
            return Next::End;
        }
        visit_here(ctx, hero.id, hero.pos, hero.movement);
        self.phase = Phase::Over;
        Next::Command(revisit)
    }

    /// The node's jumps, Door and Fly (0x430180..0x430290): a node marked [`CASTLE_GATE`] its
    /// gate ([`gate`], CPU-WLK-013); the path's first node marked [`TOWN_PORTAL`] its cast
    /// ([`portal`], CPU-WLK-014); the Door ([`door`]); a node marked [`FLY`] its cast
    /// ([`Self::cast`] of Fly, the effect already the hero's out of a boat with the Fly effect or
    /// Angel Wings).
    fn node(&mut self, ctx: &mut Ctx<'_>, hero: &HeroOnMap) -> Next {
        let Some(node) = self.path.get(self.next).copied() else {
            return Next::End;
        };
        if node.marks & CASTLE_GATE != 0 {
            return gate::gate(ctx, self, hero, node.pos);
        }
        if node.marks & TOWN_PORTAL != 0 && self.next == 0 {
            return portal::portal(ctx, self, hero, node.pos);
        }
        match door::door(ctx, self, hero) {
            Next::On => {}
            next => return next,
        }
        self.phase = Phase::Walking;
        if node.marks & FLY == 0 {
            return Next::On;
        }
        let lift = lifted(ctx, hero);
        self.cast(ctx, hero, (AdventureSpell::Fly, lift.0))
    }

    /// The node's Water Walk (0x430296..0x430290's second cast): a node marked [`WATER_WALK`]
    /// its cast, the effect already the hero's out of a boat with the Fly effect, Angel Wings, the
    /// Water Walk effect or the Boots of Levitation.
    fn walking(&mut self, ctx: &mut Ctx<'_>, hero: &HeroOnMap) -> Next {
        let marks = self.path.get(self.next).map_or(0, |node| node.marks);
        self.phase = Phase::Step;
        if marks & WATER_WALK == 0 {
            return Next::On;
        }
        let lift = lifted(ctx, hero);
        self.cast(ctx, hero, (AdventureSpell::WaterWalk, lift.0 || lift.1))
    }

    /// `ai_walk_cast` 0x4309A0 (CPU-WLK-004) at the node: the first place from it on (`PLACE`);
    /// none before the path's end, or more points to it (its cost less the cost of the node
    /// before, the whole cost at the path's first node) than the hero has left: the walk's end,
    /// the points 0 at the path's first node. Else, unless the hero has the effect already
    /// (`already`), the spell cast as a human casts it (`adventure_spell` 0x41C490: the engine's
    /// `Cast`; one it refuses ends the walk with the points 0, the original's step onto what the
    /// spell would have lifted it over being refused, `hero_step_allowed` 0x481BE0 at 0x480CDF).
    // rule: CPU-WLK-004
    fn cast(
        &mut self,
        ctx: &mut Ctx<'_>,
        hero: &HeroOnMap,
        (effect, already): (AdventureSpell, bool),
    ) -> Next {
        let i = self.next;
        let place = self.path[i..].iter().find(|node| node.marks & PLACE != 0);
        let from = i
            .checked_sub(1)
            .and_then(|before| self.path.get(before))
            .map_or(0, |node| i32::from(node.cost));
        let points = i32::from_ne_bytes(ctx.turn.points(hero).to_ne_bytes());
        let paid = place.is_some_and(|place| points >= i32::from(place.cost) - from);
        if !paid {
            if i == 0 {
                ctx.zero(hero.id);
            }
            return Next::End;
        }
        if already {
            return Next::On;
        }
        ctx.cast(hero.id, effect).map_or_else(
            || {
                ctx.zero(hero.id);
                Next::End
            },
            Next::Command,
        )
    }

    /// The node's step (`ai_hero_step` 0x42FC50; CPU-WLK-003): a node marked [`BOAT`] entered by
    /// a hero not in a boat onto no empty boat its boat first ([`boats::step`]: Summon Boat, or a
    /// purchase a call, the move at the call after it, when the boat lies there); else the move
    /// of the stretch ([`Self::stretch`]).
    fn step(&mut self, ctx: &mut Ctx<'_>, hero: &HeroOnMap) -> Next {
        let Some(node) = self.path.get(self.next).copied() else {
            return Next::End;
        };
        let boarding = node.marks & BOAT != 0
            && hero.boat.is_none()
            && !ctx.state.adventure().is_empty_boat(node.pos);
        if boarding {
            return boats::step(ctx, self, hero, node.pos);
        }
        self.stretch(ctx, hero, false)
    }

    /// The move of the stretch from the node (CPU-WLK-003): to the first node on that is a place,
    /// the path's last, or an entrance the hero visits (a flyer only its destination's, the
    /// original's visit of a flyer at its destination, 0x48147D..0x4814E1, which `ai_hero_step`
    /// makes every place's at 0x42FDA4..0x42FDE6). A place a flyer enters up off the visitable
    /// tile of an object not visited from above ends it as any other: the engine stands the hero
    /// there as the original does (`pathfinder_up_off_entrance` 0x4B2693, ADV-OBJ-004 as amended
    /// at the adventure lane's F4; E31 T5b). Its steps priced as the original prices each as it
    /// takes it, at the points it leaves, not as the search priced them (`hero_move_step`
    /// 0x4805E0 at 0x480864; E31 T5f3: the engine's own price,
    /// [`h3_adventure::AdventureState::move_points`]), from the original's points (the
    /// overlay's, CPU-WLK-011); a step they do not pay, or the state's own points as the engine
    /// takes the move, ends the walk with the points 0, the stretch not moved (0x480864: a
    /// walker's stretch is its one step; a flyer's crosses tiles it cannot stand on, where the
    /// original's stays: `ADV-QUIRK-91`, fixed in every profile, no hero is left in mid-flight). A
    /// stretch with a tile the player has not explored is moved where the rules let the original's
    /// computer into the fog (ADV-MOV-015, `ADV-QUIRK-89`:
    /// `h3_adventure::AdventureState::computer_moves_into_the_fog`, E12 T38), unless what lies
    /// there refuses it; else (`strict-fixed`, a human's seat, the fair variant) it ends the walk
    /// as a step not paid. So does any flight the engine refuses, or in the fair variant would
    /// refuse a human ([`MovePoints::is_a_computer_s_alone`]): the search and the original's step
    /// (0x481C44) fly over water an object is entered from (a Derelict Ship's, a Cartographer's)
    /// and off the shore a monster's, which the engine opens to its computer alone (ADV-MOV-009,
    /// `ADV-QUIRK-92`; E12 T47). Its last step is the walk's last when it is the path's last or, at
    /// any node of it, the node after costs more than the points left before it
    /// (0x4302B9..0x4302D4: two steps against the live points; at a node a flyer crosses, the
    /// stretch's end, `ADV-QUIRK-91`). Its end ([`ending`]) read now: where a flyer's step goes on
    /// (0x42FEC7) from a tile a monster guards, which the original's meets only at its destination
    /// and its last step (`after_step_guard_check` 0x480090), the command is [`Self::passing`]'s
    /// `FlyTo` (E12 T39, ADV-MOV-016); where the engine has none, the `MoveHero`'s guard fights: a
    /// guard's end.
    // rule: CPU-WLK-003
    fn stretch(&mut self, ctx: &mut Ctx<'_>, hero: &HeroOnMap, armed: bool) -> Next {
        let (state, rules) = (ctx.state, ctx.rules);
        let i = self.next;
        let flies = flies(ctx, hero);
        let goal = self.destination.pos;
        let end = self.stretch_end(i, flies);
        let points = ctx.turn.points(hero);
        let stretch = &self.path[i..=end];
        let hidden = stretch
            .iter()
            .any(|node| !state.adventure().is_explored(ctx.player, node.pos));
        let path: Vec<Pos> = stretch.iter().map(|node| node.pos).collect();
        let reads = (rules.core(), rules.adventure(), state.heroes());
        let priced = |at| {
            state
                .adventure()
                .move_points(reads, (ctx.player, hero.id), &path, at)
        };
        // A step not paid; in the fog, or on a flight, whatever refuses the hero there, or would
        // refuse a human's (the fair variant's).
        let refused = |priced: &Result<MovePoints, AdventureCommandError>| match priced {
            Err(AdventureCommandError::TooFewPoints { .. }) => true,
            Err(_) => hidden || flies,
            Ok(course) => course.is_a_computer_s_alone() && !ctx.original(),
        };
        let course = priced(points);
        if (hidden && !ctx.enters_the_fog())
            || refused(&course)
            || (hero.movement != points && refused(&priced(hero.movement)))
        {
            ctx.zero(hero.id);
            return Next::End;
        }
        // A walker's other refusal is the engine's to give (none expected): the move as it is.
        let course = course.unwrap_or_default();
        // An event on the way ends the engine's move on its tile, from which the walk goes on (or
        // whose guard fights first): the stretch ends there, what lies past it not reached.
        let end = if course.cut_short() {
            (i + course.len()).saturating_sub(1).max(i)
        } else {
            end
        };
        let before = i64::from(self.before);
        let live = |j: usize| {
            j.checked_sub(i + 1)
                .map_or(points, |at| course.left(at).unwrap_or(0))
        };
        let stood = |j: usize| {
            j.checked_sub(1)
                .filter(|&at| at >= i)
                .map_or(before, |at| i64::from(self.path[at].cost))
        };
        let last = (i..=end).any(|j| {
            self.path
                .get(j + 1)
                .is_none_or(|after| i64::from(after.cost) - stood(j) > i64::from(live(j)))
        });
        let node = self.path[end];
        // A step that leaves no points is the last for the guard's test (0x481198).
        let met = last || course.left(end - i) == Some(0);
        let mut ending = ending((state, rules), hero, (node, flies, met), goal);
        let (mut path, mut end, mut command) = (path, end, None);
        if flies && ending == Ending::Plain && guarded((state, rules), node.pos) {
            let past = (!course.cut_short()).then(|| self.passing(ctx, hero, (&path, end)));
            match past.flatten() {
                Some(Past::Stopped(flight)) => command = Some(flight),
                Some(Past::Visiting(whole, visited)) => {
                    (path, end, ending) = (whole, visited, Ending::Visit);
                }
                None => ending = Ending::Guard,
            }
        }
        // E31 T4c: the attacker's split first, when the move starts a battle with a human side; the
        // merges, trades and displaced stacks first, when it visits a dwelling or a camp.
        let (who, visited) = ((ctx.player, hero.id), self.path[end].pos);
        let first = (!armed && ending == Ending::Visit)
            .then(|| {
                battle::before_attack(state, rules, who, visited)
                    .or_else(|| ahead::before_visit(state, rules, who, (visited, ctx.fog)))
            })
            .flatten();
        if let Some(errand) = first {
            self.phase = Phase::Armed;
            return Next::Errand(Box::new(errand));
        }
        self.phase = Phase::Moved {
            end,
            last,
            ending,
            maximum: hero.max_movement,
            boat: hero.boat.is_some(),
        };
        self.held = arranges(ctx, visited)
            .zip(state.hero(hero.id))
            .map(|(arranges, details)| Held::of(details, arranges));
        let hero = hero.id;
        Next::Command(GameCommand::Adventure(
            command.unwrap_or(AdventureCommand::MoveHero { hero, path }),
        ))
    }

    /// The last node of the stretch from the node `from` (CPU-WLK-003): the first on that is a
    /// place or an entrance the hero visits (a flyer only its destination's), else the path's
    /// last.
    fn stretch_end(&self, from: usize, flies: bool) -> usize {
        let goal = self.destination.pos;
        let stops = |node: &Node| {
            node.marks & PLACE != 0
                || (node.marks & STOP != 0 && (!flies || goal == Some(node.pos)))
        };
        self.path[from..]
            .iter()
            .position(stops)
            .map_or(self.path.len() - 1, |at| from + at)
    }

    /// How a flyer gets past the node `end`, a tile a monster guards at the end of `path` from
    /// which its walk goes on, without that guard (CPU-WLK-003, ADV-MOV-016; E12 T39). The
    /// original's steps on: a flyer meets a guard only at its destination and its last step. The
    /// engine's by, in order:
    ///
    /// - [`Past::Stopped`], `FlyTo` along `path` and the walk's next stretch, stopped at `end`,
    ///   where the engine's walk along them may be stopped on that very tile
    ///   ([`MovePoints::stops_after`]). Not so where the next stretch only visits from it (a
    ///   treasure beside the monster) or is a jump, nor where the tile is one the player has not
    ///   explored and the next stretch leads to one it has, so that the whole is a flight over what
    ///   the player knows and the tile only flown over: then a step to the first tile around that
    ///   makes such a walk stands for the next stretch. What lies past the stop is never flown;
    /// - [`Past::Visiting`], where no tile around does, the next stretch's visit from it by one
    ///   move, which enters no guarded tile last (without the replan there).
    ///
    /// None, the guard's fight, where the hero's own points (less the overlay, CPU-WLK-011) do not
    /// pay the next stretch (the original's stays over the tile it cannot leave, with no points:
    /// `ADV-QUIRK-91`; not told where that stretch crosses water every other flight is refused,
    /// whose refusal comes first, so that a tile around is tried), where neither way is open, and
    /// without `ADV-QUIRK-72` (every stop's guard attacks). A walk that may not enter the fog
    /// ([`Ctx::enters_the_fog`]: the fair variant's, a human's seat's) names no tile its player has
    /// not explored; the fair variant's none a human's flight is refused.
    // rule: CPU-WLK-003
    #[cold]
    #[inline(never)]
    fn passing(
        &self,
        ctx: &Ctx<'_>,
        hero: &HeroOnMap,
        (path, end): (&[Pos], usize),
    ) -> Option<Past> {
        let (state, rules) = (ctx.state, ctx.rules);
        if !rules.core().quirks().is_enabled(STOPPED_FLIGHT_UNGUARDED) {
            return None;
        }
        let (adventure, fog) = (state.adventure(), ctx.enters_the_fog());
        let reads = (rules.core(), rules.adventure(), state.heroes());
        let mover = (hero.owner, hero.id);
        // The hero's own points pay it (CPU-WLK-011), and the state's, with which the engine makes
        // it, too: more points can pay less (a diagonal at the straight price, ADV-MOV-005).
        let points = ctx.turn.points(hero);
        let along = |rest: &[Pos]| {
            let known = |&pos: &Pos| fog || adventure.is_explored(hero.owner, pos);
            let whole = (rest.iter().all(known)).then(|| [path, rest].concat())?;
            let priced = |at| adventure.move_points(reads, mover, &whole, at);
            // What the hero's own points do not pay is told by their refusal, whichever it is.
            let mut course = priced(points);
            if course.is_ok() && points != hero.movement {
                course = priced(hero.movement);
            }
            let others = |course: &MovePoints| ctx.original() || !course.is_a_computer_s_alone();
            (course.as_ref().map_or(true, others)).then(|| course.map(|course| (course, whole)))
        };
        let stop = path.len() - 1;
        let flight = |path| {
            Past::Stopped(AdventureCommand::FlyTo {
                hero: hero.id,
                path,
                stop: u32::try_from(stop).unwrap_or(u32::MAX),
            })
        };
        let visited = self.stretch_end(end + 1, true);
        let next: Vec<Pos> = (self.path[end + 1..=visited].iter())
            .map(|node| node.pos)
            .collect();
        let own = match along(&next) {
            Some(Err(AdventureCommandError::TooFewPoints { .. })) => return None,
            own => own.and_then(Result::ok),
        };
        let stopped = |(course, whole): &(MovePoints, Vec<Pos>)| {
            course.stops_after(stop).then(|| flight(whole.clone()))
        };
        own.as_ref()
            .and_then(stopped)
            .or_else(|| {
                around(self.path[end].pos)
                    .filter_map(|pos| along(&[pos])?.ok())
                    .find_map(|beside| stopped(&beside))
            })
            .or_else(|| {
                own.filter(|(course, _)| course.len() == path.len())
                    .map(|(_, whole)| Past::Visiting(whole, visited))
            })
    }

    /// After the stretch's move (`ai_hero_step` 0x42FE48.. and `ai_hero_walk` 0x4302EA..0x4303BE;
    /// CPU-WLK-001, CPU-WLK-003): a visit's bookkeeping and the end ([`visit`]); a guard's fight
    /// the kept plan dropped and the end; else each node's step goes on: the destination's cost less the step's (at least
    /// 0), the hero no longer at its first step, the node's cost the one it stands on; the last
    /// step ends the walk; at a place with 100 points or more left and no must-go the destination
    /// again ([`Self::replan`]); a walk to a goal an agent chose ([`Self::chosen`]) makes no
    /// replan and ends where another player's hero came into sight. An event on the way ends the
    /// engine's move short of the stretch's
    /// end; the original's step fires it and the walk goes on from its tile (0x4816A5..0x481746: no
    /// out flag), so the walk goes on from the node the hero stands on.
    fn moved(
        &mut self,
        ctx: &mut Ctx<'_>,
        hero: &HeroOnMap,
        (end, last, ending): (usize, bool, Ending),
        (maximum, boat): (u32, bool),
    ) -> Next {
        match ending {
            Ending::Visit => {
                // The points before the visit's own gain (E31 T4e2): the state's less the rise of
                // the day's maximum (a bonus visitable's and the Stables' points go to both
                // together, ADV-BON-003); a boarding or a landing converts both, no gain.
                let rise = hero.max_movement.saturating_sub(maximum);
                let rise = if hero.boat.is_some() == boat { rise } else { 0 };
                let before = hero.movement.saturating_sub(rise);
                let entered = ctx.state.adventure().map().town_at(hero.pos);
                let town = entered.filter(|&town| owner(ctx.state, town) == Some(ctx.player));
                if let Some(town) = town {
                    self.phase = Phase::Visited(end, before);
                    return Next::Visit(town);
                }
                came_through(ctx, hero, self.path[end].pos);
                visit(ctx, hero, self.path[end].pos, before);
                return Next::End;
            }
            Ending::Guard => {
                // `guard_attack` 0x481900 sets the attacked hero's destination (+0x35, +0x39) to
                // -1 before the monster's visit (0x481A0E..0x481A1D), whatever it was (E31 T4e2,
                // trace T-A's day 2).
                ctx.plans.set(hero.id, None);
                return Next::End;
            }
            Ending::Plain => {}
        }
        if last {
            return Next::End;
        }
        let stands = (self.next..=end).find(|&at| self.path[at].pos == hero.pos);
        let end = stands.unwrap_or(end);
        for node in &self.path[self.next..=end] {
            let lowered = self
                .destination
                .cost
                .wrapping_add(i32::from(self.before))
                .wrapping_sub(i32::from(node.cost));
            self.destination.cost = lowered.max(0);
            self.before = node.cost;
        }
        self.first = false;
        self.next = end + 1;
        self.phase = Phase::Node;
        if let Some(seen) = &self.chosen {
            let met = others(ctx.state, ctx.player).any(|hero| seen.binary_search(&hero).is_err());
            return if met { Next::End } else { Next::On };
        }
        let place = self.path[end].marks & PLACE != 0;
        if place && ctx.turn.points(hero) >= REPLAN_POINTS && !self.destination.must_go {
            self.replan(ctx, hero);
        }
        Next::On
    }

    /// The destination again (`ai_hero_destination` 0x42E0B0 at 0x430359 with the mode flag clear
    /// and the walk's budget; CPU-WLK-008): the planner of the hero now with the turn's kept
    /// danger map, its boat marks and the overlay, its search in mode 5. Another tile than
    /// before: the path anew from that search ([`path::build`], its cut; an empty one sets the
    /// points to 0), walked from its first node (0x43038B..0x4303AB); the same: the old path goes
    /// on.
    // rule: CPU-WLK-008
    fn replan(&mut self, ctx: &mut Ctx<'_>, hero: &HeroOnMap) {
        let was = self.destination.pos;
        let marks = (&self.marks[..], SearchMode::Replan, ctx.fog);
        let (destination, score) = (&mut self.destination, &mut self.score);
        let search = planning(ctx.state, ctx.rules, ctx.turn, hero, marks, |planner| {
            let run = (destination, score);
            planner.destination(ctx.plans, self.budget, run, ctx.rng).2
        })
        .flatten();
        if self.destination.pos == was {
            return;
        }
        let built = path::build(search.as_ref(), hero.pos, self.destination.pos);
        ctx.turn.spend(hero.id, ZEROED * u32::from(built.empty()));
        built.cut(hero.id, (&mut self.destination, ctx.plans));
        self.path = built.path;
        self.next = 0;
        self.before = 0;
        self.first = true;
    }

    /// The reveal after the walk (`ai_hero_search_and_walk` 0x5267B0 at 0x5269D5..0x526A81;
    /// CPU-WLK-009): the destination's tile unexplored before the walk and explored now, with the
    /// turn's flag set: the record's Eye value recomputed with the flag clear and the walking hero
    /// lifted unless its last stop shows it (`ai_eyes_value_refresh` 0x429AB0, `vision::eyes`;
    /// E12 T26, CPU-WLK-015), the flag cleared and
    /// every hero of the player on the map woken (+0x11C 0, over the player's list of heroes).
    // rule: CPU-WLK-009
    fn reveal(&self, ctx: &mut Ctx<'_>) {
        let adventure = ctx.state.adventure();
        let player = ctx.player;
        let explored = self
            .reveal
            .is_some_and(|pos| adventure.is_explored(player, pos));
        if !(explored && ctx.turn.flag) {
            return;
        }
        let shown = ctx.turn.selection(self.hero).is_some_and(|now| now.shown);
        let lifted = (!shown).then_some(self.hero);
        ctx.turn.record.eyes = vision::eyes(ctx.state, ctx.rules, player, false, lifted);
        ctx.turn.flag = false;
        let mine = |id: &HeroId| adventure.hero(*id).is_some_and(|h| h.owner == player);
        ctx.turn.asleep.retain(|id| !mine(id));
    }

    /// The walk's canonical encoding (`super::memory`'s v6): the hero's id (u16); the path, its
    /// length (u32) and each node's tile (column and row u16, level u8), marks (u32) and cost
    /// (u16); the index (u32), the cost stood on (u16), the first step's flag (u8 0 or 1), the
    /// budget (i32); the destination (its tile: u8 0 none, else 1 and the tile; its value and
    /// cost i32, near and must-go u8 0 or 1) and the score (i32); the reveal's tile (u8 0 none,
    /// else 1 and the tile); the boat marks, their number (u32) and each tile; the phase (u8: 0
    /// the start, 1 a node, 2 walking, 3 the step, 4 moved and its end u32, its last u8 0 or 1, its
    /// ending u8 0 plain, 1 a visit, 2 a guard, the day maximum before the move u32 and the boat
    /// before u8 0 or 1 (E31 T4e2); 5 over; 6 visited and its end u32, the points before the
    /// visit's gain u32 (E31 T4e2); 7 armed, E31 T4c; 8 the dig, 9 dug, E31 T5g); the artifacts
    /// before the move given last (u8 0 none, else 1 and them, [`Held::encode`]); the heroes in
    /// sight as a walk to an agent's goal started (u8 0 none, else 1, their number u32 and each id
    /// u16 in ascending order; v26).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.hero.raw().to_le_bytes());
        write_count(out, self.path.len());
        for node in &self.path {
            write_pos(out, node.pos);
            out.extend_from_slice(&node.marks.to_le_bytes());
            out.extend_from_slice(&node.cost.to_le_bytes());
        }
        write_count(out, self.next);
        out.extend_from_slice(&self.before.to_le_bytes());
        out.push(u8::from(self.first));
        out.extend_from_slice(&self.budget.to_le_bytes());
        let d = &self.destination;
        write_maybe_pos(out, d.pos);
        out.extend_from_slice(&d.value.to_le_bytes());
        out.extend_from_slice(&d.cost.to_le_bytes());
        out.push(u8::from(d.near));
        out.push(u8::from(d.must_go));
        out.extend_from_slice(&self.score.to_le_bytes());
        write_maybe_pos(out, self.reveal);
        write_count(out, self.marks.len());
        for &pos in &self.marks {
            write_pos(out, pos);
        }
        match self.phase {
            Phase::Start => out.push(0),
            Phase::Node => out.push(1),
            Phase::Walking => out.push(2),
            Phase::Step => out.push(3),
            Phase::Moved {
                end,
                last,
                ending,
                maximum,
                boat,
            } => {
                out.push(4);
                write_count(out, end);
                out.push(u8::from(last));
                out.push(match ending {
                    Ending::Plain => 0,
                    Ending::Visit => 1,
                    Ending::Guard => 2,
                });
                out.extend_from_slice(&maximum.to_le_bytes());
                out.push(u8::from(boat));
            }
            Phase::Over => out.push(5),
            Phase::Visited(end, before) => {
                out.push(6);
                write_count(out, end);
                out.extend_from_slice(&before.to_le_bytes());
            }
            Phase::Armed => out.push(7),
            Phase::Dig => out.push(8),
            Phase::Dug => out.push(9),
        }
        out.push(u8::from(self.held.is_some()));
        self.held.iter().for_each(|held| held.encode(out));
        out.push(u8::from(self.chosen.is_some()));
        self.chosen.iter().for_each(|seen| {
            write_count(out, seen.len());
            for hero in seen {
                out.extend_from_slice(&hero.raw().to_le_bytes());
            }
        });
    }

    /// The walk [`Self::encode`] wrote, read from `reader`: none for bytes of no walk's (an index
    /// past the path, a move's end before the index or past the path, a flag not 0 or 1, a phase
    /// or ending code unknown, the heroes in sight not in ascending order).
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let mut path = Vec::new();
        for _ in 0..reader.word()? {
            path.push(Node {
                pos: reader.pos()?,
                marks: reader.word()?,
                cost: u16::from_le_bytes(reader.take()?),
            });
        }
        let next = reader.word()? as usize;
        let before = u16::from_le_bytes(reader.take()?);
        let first = reader.flag()?;
        let budget = reader.int()?;
        let destination = Candidate {
            pos: reader.maybe_pos()?,
            value: reader.int()?,
            cost: reader.int()?,
            near: reader.flag()?,
            must_go: reader.flag()?,
        };
        let score = reader.int()?;
        let reveal = reader.maybe_pos()?;
        let mut marks = Vec::new();
        for _ in 0..reader.word()? {
            marks.push(reader.pos()?);
        }
        let [code] = reader.take()?;
        let phase = match code {
            0 => Phase::Start,
            1 => Phase::Node,
            2 => Phase::Walking,
            3 => Phase::Step,
            4 => {
                let end = reader.word()? as usize;
                let last = reader.flag()?;
                let ending = match reader.take()? {
                    [0] => Ending::Plain,
                    [1] => Ending::Visit,
                    [2] => Ending::Guard,
                    _ => return None,
                };
                let maximum = reader.word()?;
                let boat = reader.flag()?;
                (next <= end && end < path.len()).then_some(Phase::Moved {
                    end,
                    last,
                    ending,
                    maximum,
                    boat,
                })?
            }
            5 => Phase::Over,
            6 => {
                let end = reader.word()? as usize;
                let before = reader.word()?;
                (end < path.len()).then_some(Phase::Visited(end, before))?
            }
            7 => Phase::Armed,
            8 => Phase::Dig,
            9 => Phase::Dug,
            _ => return None,
        };
        let held = if reader.flag()? {
            Some(Held::decode(reader)?)
        } else {
            None
        };
        let chosen = if reader.flag()? {
            let seen = reader.ascending(|reader| reader.hero().map(|hero| (hero, ())))?;
            Some(seen.into_iter().map(|(hero, ())| hero).collect())
        } else {
            None
        };
        (next <= path.len()).then_some(Self {
            hero,
            path,
            next,
            before,
            first,
            budget,
            destination,
            score,
            reveal,
            marks,
            phase,
            held,
            chosen,
        })
    }
}

/// The other players' heroes on the map of `state`, `player`'s world: those it sees, in ascending
/// order.
pub(super) fn others(state: &GameState, player: PlayerId) -> impl Iterator<Item = HeroId> {
    let heroes = state.adventure().heroes().iter();
    (heroes.filter(move |hero| hero.owner != player)).map(|hero| hero.id)
}

/// Whether `hero`'s Fly and Water Walk are on already (`ai_hero_walk` 0x42FEE0's fourth argument
/// to `ai_walk_cast`, 0x4301E3..0x430205 and 0x430231..0x430270): out of a boat, the Fly effect
/// (+0x112) or Angel Wings (0x48) worn; out of a boat, the Water Walk effect (+0x116) or the
/// Boots of Levitation (0x5A) worn: the engine's day spells and the worn artifacts' flying and
/// water walking. The Water Walk's test is either (0x430240..0x430254 before 0x43025E).
fn lifted(ctx: &Ctx<'_>, hero: &HeroOnMap) -> (bool, bool) {
    let day = ctx.state.adventure().day_spells(hero.id);
    let worn = ctx
        .state
        .hero(hero.id)
        .map(|details| h3_heroes::movement(details, ctx.rules.core()))
        .unwrap_or_default();
    let afloat = hero.boat.is_some();
    let fly = day.fly.is_some() || worn.flying.is_some();
    let walk = day.water_walk.is_some() || worn.water_walking.is_some();
    (!afloat && fly, !afloat && walk)
}

/// Whether `hero` flies (`hero_move_step` 0x4805E0's test, 0x480B3A..0x480B63: out of a boat,
/// the Fly effect or Angel Wings): [`lifted`]'s first.
fn flies(ctx: &Ctx<'_>, hero: &HeroOnMap) -> bool {
    lifted(ctx, hero).0
}

/// Whether the original arranges the artifacts a step onto `pos` gives (CPU-ART-015): none (no
/// gain to deal with) onto a hero of the player's team, whose meeting's exchange puts its artifacts
/// on itself (`ai_meeting` 0x525DC0, `hero_equip_artifact` 0x4E2A00: no build); not after a hero's
/// or a town's battle (`battle_capture_artifacts` 0x46A070), a bank's (`bank_battle_reward`
/// 0x4ABDC0), a Black Market's purchases (`ai_buy_stock_artifacts` 0x524400 arranges them itself:
/// `super::turn::shop`) or the War Machine Factory's (0x524FC0): those give and build alone; else
/// it does (`ai_artifact_received` 0x433B40's other 18 call sites: the artifacts and scrolls lying
/// on the map, guarded or not, the chests, the corpse, the wagon, the tomb, the survivor, a
/// monster's treasure, a Pandora's Box, an event, a Seer's Hut).
// rule: CPU-ART-015
fn arranges(ctx: &Ctx<'_>, pos: Pos) -> Option<bool> {
    let at = objects::at(ctx.state, ctx.rules, pos);
    let friend = |owner| ctx.state.adventure().allied(owner, ctx.player);
    match at {
        Some(objects::At::Hero(other)) if friend(other.owner) => None,
        at => Some(!at.is_some_and(|at| {
            matches!(
                at.class(),
                Class::Hero
                    | Class::Town
                    | Class::Bank
                    | Class::BlackMarket
                    | Class::WarMachineFactory
            )
        })),
    }
}

/// What the end of a stretch at `node` is for `hero` (`hero_move_step` 0x4805E0's object and out
/// flags, read before the move; CPU-WLK-003), `flies` whether it flies, `last` whether the step
/// is the walk's last for the guard's test (one that leaves no points too, 0x481198), `goal` its
/// destination: a visit when an
/// entrance stands there that the hero visits (a flyer only at a place or its destination,
/// 0x48143B..0x481528), or a landing from a boat (the coast's class 3, 0x481441); else a guard's
/// fight when a monster guards the tile (`AdventureState::guard_of`) and the hero is not a flyer,
/// or the step is its last or onto its destination (`after_step_guard_check` 0x480090 at
/// 0x480112..0x4801F2); else plain. An event the step fires sets neither out flag
/// (0x4816A5..0x481746: the step's object is the guard test's) and raises no last step for the
/// computer (its fifth argument, 0x4811B8, set at 0x42FDF6): the walk goes on.
// rule: CPU-WLK-003
fn ending(
    (state, rules): (&GameState, &GameRuleset),
    hero: &HeroOnMap,
    (node, flies, last): (Node, bool, bool),
    goal: Option<Pos>,
) -> Ending {
    let at = objects::at(state, rules, node.pos);
    let landing = hero.boat.is_some() && node.marks & BOAT == 0;
    let goal = goal == Some(node.pos);
    if landing || (entrance(at.as_ref()) && (!flies || node.marks & PLACE != 0 || goal)) {
        return Ending::Visit;
    }
    if (!flies || last || goal) && guarded((state, rules), node.pos) {
        Ending::Guard
    } else {
        Ending::Plain
    }
}

/// Whether a monster guards `pos` (`AdventureState::guard_of`).
fn guarded((state, rules): (&GameState, &GameRuleset), pos: Pos) -> bool {
    let guard = state.adventure().guard_of(rules.adventure(), pos);
    guard.is_some()
}

/// `hero_visit_here` 0x4ACCA0's bookkeeping for `hero` at `tile` (CPU-WLK-003): its kept plan
/// dropped when its destination is that tile, its points less 1, at least 0, before the visit
/// itself (`visit_object` 0x4A84F0): the overlay's [`super::memory::Turn::visited`], with the
/// state's points `before` the visit's own gain.
fn visit_here(ctx: &mut Ctx<'_>, hero: HeroId, tile: Pos, before: u32) {
    let kept = ctx.plans.get(hero).map(|plan: Plan| plan.destination);
    if kept == Some(tile) {
        ctx.plans.set(hero, None);
    }
    ctx.turn.visited(hero, before);
}

/// `hero` after its visit of the tile `from` (CPU-PLN-012; AI-Q102): on the one exit of the
/// teleporter there, it came through, which the turn keeps, so that its plans go through it and
/// back once; still on `from` (a hero met or fought on the exit), it did not. Nothing in the
/// faithful variant with AI-QUIRK-1: the original's computer goes back and forth, a point each
/// time (CPU-WLK-011).
// rule: CPU-PLN-012
fn came_through(ctx: &mut Ctx<'_>, hero: &HeroOnMap, from: Pos) {
    let kept = !(ctx.original() && slips(ctx.rules));
    if kept && ways::exit(ctx.state, from) == Some(hero.pos) {
        ctx.turn.came_out(hero.id, hero.pos);
    }
}

/// The player's Grail target computed again in its record (`player_puzzle_target_refresh` 0x4BAED0;
/// CPU-STA-009).
fn refresh(ctx: &mut Ctx<'_>) {
    let left = &ctx.turn.record.left;
    ctx.turn.record.grail = grail::grail(ctx.state, ctx.rules, ctx.player, left);
}

/// The step's visit (`ai_hero_step` 0x42FC50 at 0x42FE61..0x42FEB7; CPU-WLK-003): `hero_visit_here`
/// ([`visit_here`]) at `tile`, inside whose visit a first Obelisk visit refreshes the player's
/// Grail target (`visit_obelisk_case` 0x4A9872 at 0x4A9930, CPU-STA-009: the team's count unlike
/// the record's); after a Hut of the Magi's (the class under the hero 37 with its entrance,
/// 0x42FE88..0x42FEA9: `objects::beneath`, `tile_object_class` 0x4FCBD0 looking under a hero
/// shown) the record's Eye value 0 until the next turn start (E12 T26) and the hero shown on its
/// tile (`visit_object` 0x4A84F0's stop at 0x4A92B4, CPU-WLK-015); the hero's values per unit recomputed in the record
/// (`ai_hero_effectiveness` 0x527760, `start::hero_values`).
// rule: CPU-WLK-003, CPU-STA-009
fn visit(ctx: &mut Ctx<'_>, hero: &HeroOnMap, tile: Pos, before: u32) {
    visit_here(ctx, hero.id, tile, before);
    if ctx.state.adventure().obelisks_visited(ctx.player) != ctx.turn.record.grail.visited {
        refresh(ctx);
    }
    let (state, rules) = (ctx.state, ctx.rules);
    let class = objects::beneath(state, rules, tile).map(|at| at.class());
    if class == Some(Class::HutOfTheMagi) {
        ctx.turn.record.eyes = 0;
        ctx.turn.show(true);
    }
    // The fair variant alone: the state holds what the faithful one's visits left.
    if ctx.fog == SearchFog::Human {
        let left = &mut ctx.turn.record.left;
        class
            .into_iter()
            .for_each(|class| left.visited(tile, class));
    }
    let heroes = &mut ctx.turn.record.heroes;
    state.hero(hero.id).into_iter().for_each(|details| {
        let values = start::hero_values(
            state,
            rules,
            Fighter {
                on_map: hero,
                details,
            },
        );
        match heroes.binary_search_by_key(&hero.id, |&(h, _)| h) {
            Ok(at) => heroes[at].1 = values,
            Err(at) => heroes.insert(at, (hero.id, values)),
        }
    });
}
