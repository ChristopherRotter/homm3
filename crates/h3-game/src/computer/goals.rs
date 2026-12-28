//! The goal question (E13 T2; ADR-0034 points 1 to 4): where a hero's planning ends in the fair
//! computer player's turn (CPU-PLN-008), an agent may choose where the hero goes. The question
//! ([`GoalQuestion`]) lists the port's own choice, staying for the day, and the places the hero
//! reaches ([`Goal`]); it stays open in the memory ([`Open`]) with the walk of the port's own
//! choice, until the answer, the number of a row, starts that walk ([`OWN`]: the port's game goes on
//! as if nothing was asked, its draws and its plan made before the question), ends the hero's turn
//! ([`STAY`]), or starts a walk that keeps its goal ([`Walk::chosen_goal`]).
//!
//! Only [`super::choose_or_ask`] opens one. [`super::choose_fair`] on a memory that holds one takes
//! the port's own choice.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_adventure::{HeroOnMap, Pos, SearchFog, SearchMode};
use h3_contracts::HeroId;

pub use super::plan::goals::Goal;

use super::memory::{Plan, Plans, Reader, Turn, write_count, write_maybe_pos, write_pos};
use super::plan::goals::MOST_PLACES;
use super::plan::{Candidate, Walking, place};
use super::turn::planning;
use super::walk::{self, Walk};
use crate::{GameRuleset, GameState};

/// The row of the port's own choice, the first.
pub const OWN: usize = 0;

/// The row that keeps the hero where it stands for the day.
pub const STAY: usize = 1;

/// The row of the first place.
pub const PLACES: usize = 2;

/// Where a hero with points left may go (ADR-0034 point 2): an answer is the number of a row, the
/// port's own choice ([`OWN`]), the stay ([`STAY`]) or a place ([`PLACES`] on).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoalQuestion {
    /// The hero.
    pub hero: HeroId,
    /// The place it went for before this planning (its kept destination), today or on an earlier
    /// day; none for none or one it reached.
    pub last: Option<Pos>,
    /// The fair computer player's own choice; none when it would keep the hero where it stands. Its
    /// walk may change its mind on the way, a place's never does.
    pub own: Option<Goal>,
    /// The places the hero reaches, by cost, then tile. The own choice is one of them, but for a
    /// step off the entrance the hero stands on (CPU-PLN-006) and a place left out.
    pub places: Vec<Goal>,
    /// The places left out, the furthest, for want of rows.
    pub dropped: u32,
}

impl GoalQuestion {
    /// The number of rows: the answers are the numbers below it.
    #[must_use]
    pub const fn rows(&self) -> usize {
        PLACES + self.places.len()
    }
}

/// Why [`super::choose_or_ask`] refused an answer; the memory and the stream are as before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerError {
    /// No question is open.
    NotAsked,
    /// The question has only this many rows.
    NoSuchRow(usize),
}

/// What [`super::choose_or_ask`] gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// The player's next command.
    Command(crate::GameCommand),
    /// A question first: [`super::Memory::question`].
    Question,
}

/// A question open between two calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Open {
    /// The question.
    pub(super) question: GoalQuestion,
    /// The walk of the port's own choice as it would start; none when it keeps the hero.
    pub(super) walk: Option<Walk>,
}

/// The question for `hero`, whose kept destination before the planning was `last` and whose own
/// choice is `own`; none where nothing is to choose: the port keeps the hero and it reaches no
/// place.
pub(super) fn ask(
    (state, rules): (&GameState, &GameRuleset),
    fog: SearchFog,
    turn: &Turn,
    hero: &HeroOnMap,
    (last, own): (Option<Pos>, Option<Pos>),
) -> Option<GoalQuestion> {
    let marks = walk::marks(state, rules, hero.owner);
    let reads = (&marks[..], SearchMode::Plan, fog);
    let listed = planning(state, rules, turn, hero, reads, |planner| {
        let asking = planner.asking(last);
        let search = planner.goal_search(asking);
        search.map(|search| planner.goals((&search, asking), own))
    });
    let choice = |&(own, ref places, _): &(Option<Goal>, Vec<Goal>, u32)| {
        own.is_some() || !places.is_empty()
    };
    let listed = listed.flatten().filter(choice);
    listed.map(|(own, places, dropped)| GoalQuestion {
        hero: hero.id,
        last,
        own,
        places,
        dropped,
    })
}

/// The walk of the answer `row` to `open` for `hero`, none to keep it where it stands: the port's
/// own, its kept plan the port's; a place's anew ([`to_place`]); else none, the kept plan dropped.
pub(super) fn answered(
    (state, rules): (&GameState, &GameRuleset),
    fog: SearchFog,
    (turn, plans): (&Turn, &mut Plans),
    (hero, open): (&HeroOnMap, Open),
    row: usize,
) -> Option<Walk> {
    let Open { question, walk } = open;
    if row == OWN {
        return walk;
    }
    plans.set(hero.id, None);
    let goal = row
        .checked_sub(PLACES)
        .and_then(|at| question.places.get(at));
    goal.map(|goal| {
        to_place(
            (state, rules),
            fog,
            (turn, plans),
            (hero, question.last),
            goal,
        )
    })
}

/// The walk of `hero` to `goal` (ADR-0034 point 3): the question's search again, the goal the
/// hero's kept plan as the port keeps one (CPU-PLN-006: the cost beyond the points left, no
/// must-go), and the port's walk to it, which keeps it.
fn to_place(
    (state, rules): (&GameState, &GameRuleset),
    fog: SearchFog,
    (turn, plans): (&Turn, &mut Plans),
    (hero, last): (&HeroOnMap, Option<Pos>),
    goal: &Goal,
) -> Walk {
    let marks = walk::marks(state, rules, hero.owner);
    let reads = (&marks[..], SearchMode::Plan, fog);
    let search = planning(state, rules, turn, hero, reads, |planner| {
        planner.goal_search(planner.asking(last))
    })
    .flatten();
    let points = turn.points(hero);
    let node = search.as_ref().map(|search| place(search, goal.pos));
    let beyond = node.map_or(0, |node| u32::from(node.cost).saturating_sub(points));
    let plan = Plan {
        destination: goal.pos,
        beyond: u16::try_from(beyond).unwrap_or(u16::MAX),
        must_go: false,
    };
    plans.set(hero.id, Some(plan));
    let destination = Candidate {
        pos: Some(goal.pos),
        value: goal.value,
        cost: node.map_or(0, |node| node.cost.into()),
        near: false,
        must_go: false,
    };
    let walking = Walking {
        search,
        destination,
        score: 0,
    };
    let record = &turn.record;
    Walk::start(
        (state, rules),
        (fog, &record.left),
        (hero, record.grail.target),
        walking,
        (plans, points),
        marks,
    )
    .chosen_goal(state, hero.owner)
}

impl Open {
    /// The canonical encoding (`super::memory`'s v26), little-endian: the hero's id (u16), its last
    /// place (u8 0 none, else 1 and the tile), the own choice (u8 0 none, else 1, its row and its
    /// walk, [`Walk::encode`]), the places' number (u32) and each one's row, and the number left
    /// out (u32). A row: the tile, the value (i32), the cost and the days (u32 each), the danger
    /// and the fights (i32 each).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        let GoalQuestion {
            hero,
            last,
            own,
            places,
            dropped,
        } = &self.question;
        out.extend_from_slice(&hero.raw().to_le_bytes());
        write_maybe_pos(out, *last);
        let own = own.iter().zip(&self.walk);
        out.push(u8::from(own.len() > 0));
        own.for_each(|(goal, walk)| {
            encode_goal(out, goal);
            walk.encode(out);
        });
        write_count(out, places.len());
        for goal in places {
            encode_goal(out, goal);
        }
        out.extend_from_slice(&dropped.to_le_bytes());
    }

    /// The question [`Self::encode`] wrote, read from `reader`: none for bytes of no question's
    /// (more places than [`MOST_PLACES`], no row but the stay's).
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let hero = reader.hero()?;
        let last = reader.maybe_pos()?;
        let (own, walk) = if reader.flag()? {
            (Some(decode_goal(reader)?), Some(Walk::decode(reader)?))
        } else {
            (None, None)
        };
        let count = reader.word()? as usize;
        if count > MOST_PLACES || (count == 0 && own.is_none()) {
            return None;
        }
        let mut places = Vec::new();
        for _ in 0..count {
            places.push(decode_goal(reader)?);
        }
        Some(Self {
            question: GoalQuestion {
                hero,
                last,
                own,
                places,
                dropped: reader.word()?,
            },
            walk,
        })
    }
}

/// A row as [`Open::encode`] writes it.
fn encode_goal(out: &mut Vec<u8>, goal: &Goal) {
    write_pos(out, goal.pos);
    out.extend_from_slice(&goal.value.to_le_bytes());
    out.extend_from_slice(&goal.cost.to_le_bytes());
    out.extend_from_slice(&goal.days.to_le_bytes());
    out.extend_from_slice(&goal.danger.to_le_bytes());
    out.extend_from_slice(&goal.fight.to_le_bytes());
}

/// A row [`encode_goal`] wrote.
fn decode_goal(reader: &mut Reader<'_>) -> Option<Goal> {
    Some(Goal {
        pos: reader.pos()?,
        value: reader.int()?,
        cost: reader.word()?,
        days: reader.word()?,
        danger: reader.int()?,
        fight: reader.int()?,
    })
}
