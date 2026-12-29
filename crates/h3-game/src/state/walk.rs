//! The walk in progress (F5; GAM-DEC-014, GAM-SYS-004; ADR-0017 points 2, 6 and 13; MCL-Q87
//! (b), the user at F5's checkpoint, ADV-Q69): a `Walk`'s plan after its first step, held as a
//! decision of the hero's owner. While it is open the owner's only legal command is its stop
//! (`Answer::Stop`, also the system's default answer); it blocks the owner's `EndTurn` and every
//! other command as an offer does, and holds no other player. The host takes each next step
//! (`SystemCommand::Step`), its clock outside the state; the last step closes the decision and
//! applies the walk's end, which may open the next decision. A visit from beside, of what stands on
//! the path's last tile, is a step of its own (E24's last task, L7: the original reads the input
//! before it), so a stop on the tile before leaves it unmade. No other actor writes the state
//! while it is held (sequential play, ADR-0017 point 7's inventory), so a step taken later equals
//! the same step taken at once: `Walk` followed by every `Step` leaves the state `MoveHero`
//! leaves.

use alloc::sync::Arc;

use h3_adventure::WalkPlan;
use h3_contracts::PlayerId;

use super::{Decision, GameState};
use crate::GameRuleset;
use crate::command::{AdventureSink, GameCommandError, GameEvent, Sink};

impl GameState {
    /// Opens `player`'s walk in progress (GAM-DEC-014; its `Walk` took the first step), told to
    /// it alone (`WalkOpened`).
    // rule: GAM-DEC-014
    pub(super) fn open_walk<S: Sink>(
        &mut self,
        player: PlayerId,
        walk: Arc<WalkPlan>,
        sink: &mut S,
    ) {
        let hero = walk.hero();
        self.push_decision(Decision::Walk {
            owner: player,
            walk,
            taken: 1,
        });
        sink.emit(GameEvent::WalkOpened { player, hero });
    }

    /// The walk in progress of `player`'s first open decision, if it is one (GAM-DEC-014): its
    /// owner's view ([`crate::DecisionView::Walk`]).
    pub fn walk(&self, player: PlayerId) -> Option<&WalkPlan> {
        match self.first_decision(player)? {
            Decision::Walk { walk, .. } => Some(walk),
            _ => None,
        }
    }

    /// Whether a walk is in progress (GAM-DEC-014): the game's end is not checked meanwhile
    /// (`check_end`).
    pub(super) fn walk_open(&self) -> bool {
        self.decisions
            .as_deref()
            .unwrap_or_default()
            .iter()
            .any(|decision| matches!(decision, Decision::Walk { .. }))
    }

    /// `SystemCommand::Step` (GAM-SYS-004): the next step of `player`'s walk in progress
    /// (`h3_adventure::AdventureState::walk_step`), a visit from beside or a last step not paid the
    /// one after its last (`WalkPlan::ends_by_a_step`); after it the decision closes, told to the owner
    /// (`DecisionClosed`), and the walk's end follows (`walk_end`: the visit, the guard, the
    /// boarding, the landing, the meeting, the battle, an event's stop), its outcome settled as a
    /// move's.
    ///
    /// # Errors
    ///
    /// `UnknownPlayer`, then `NoDecision`, then `BattleOpen` when the first decision is a
    /// battle, else `WrongAnswer` when it is not a walk; the state is then unchanged.
    // rule: GAM-SYS-004, GAM-DEC-014
    pub(crate) fn step_walk<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        player: PlayerId,
        sink: &mut S,
    ) -> Result<(), GameCommandError> {
        self.check_player(player)?;
        let at = self.first(player).ok_or(GameCommandError::NoDecision)?;
        let (walk, taken) = match &self.decisions.as_deref().unwrap_or_default()[at] {
            Decision::Walk { walk, taken, .. } => (Arc::clone(walk), *taken),
            Decision::Battle(_) => return Err(GameCommandError::BattleOpen),
            _ => return Err(GameCommandError::WrongAnswer),
        };
        if taken < walk.len() {
            let (adventure, heroes) = self.adventure_with_heroes();
            let context = (rules.core(), rules.adventure(), heroes);
            adventure.walk_step(context, player, &walk, taken, &mut AdventureSink(sink));
            let taken = taken + 1;
            if taken < walk.len() || walk.ends_by_a_step() {
                self.replace(
                    at,
                    Decision::Walk {
                        owner: player,
                        walk,
                        taken,
                    },
                );
                return Ok(());
            }
        }
        self.end_walk(rules, (player, at), &walk, None, sink);
        Ok(())
    }

    /// `Answer::Stop` to `player`'s walk in progress at `at` after `taken` steps (GAM-DEC-014,
    /// ADV-MOV-013): the steps up to where the hero may stand taken now
    /// (`h3_adventure::AdventureState::walk_on`), then the decision closed and the walk's end
    /// ([`Self::end_walk`]): short of the walk's last step, or before an end by a step of its own, a
    /// stop's.
    // rule: GAM-DEC-014, ADV-MOV-013
    pub(super) fn stop_walk<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (player, at): (PlayerId, usize),
        (walk, taken): (&WalkPlan, usize),
        sink: &mut S,
    ) {
        let (adventure, heroes) = self.adventure_with_heroes();
        let context = (rules.core(), rules.adventure(), heroes);
        let taken = adventure.walk_on(context, player, walk, taken, &mut AdventureSink(sink));
        let stopped = taken < walk.len() || walk.ends_by_a_step();
        self.end_walk(rules, (player, at), walk, stopped.then_some(taken), sink);
    }

    /// Closes `player`'s walk at `at` (`DecisionClosed`) and settles its end: the plan's
    /// (`walk_end`, from the player's stream on the calendar's day, as a move's visit), or where
    /// its owner `stopped` it, after so many steps, a stop's (`walk_stopped`: nothing visited, the
    /// guard per `ADV-QUIRK-72`).
    fn end_walk<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (player, at): (PlayerId, usize),
        walk: &WalkPlan,
        stopped: Option<usize>,
        sink: &mut S,
    ) {
        self.close(at);
        sink.emit(GameEvent::DecisionClosed { player });
        let weekday = self.weekday(rules);
        let (adventure, heroes, draws) = self.adventure_for(player);
        let context = (rules.core(), rules.adventure(), heroes);
        let outcome = if let Some(taken) = stopped {
            adventure.walk_stopped(context, walk, taken)
        } else {
            let turn = (weekday, draws);
            adventure.walk_end(context, player, walk, turn, &mut AdventureSink(sink))
        };
        self.settle_outcome(rules, player, outcome, sink);
    }
}
