//! The step a walk tries though its hero's points left do not pay it (E24 M8, MCL-Q189 (a);
//! `docs/epics/E24-design-m8.md` §8.62). The original's walk goes on along its path until a step
//! ends it: one dearer than the points left is not made and takes them all (`hero_move_step`
//! 0x480864 to 0x48087A), the hero's slot drawn (0x407EEF, a key's 0x409069), and the walk's end
//! finds a hero that cannot move (0x408193, 0x40913E): its path red, the lists and Next Hero. So
//! today's part of a path past the day's reach is sent with the step after it, and a direction
//! key's step whatever it costs.
//!
//! Not tried: past a tile where the walk ends for another reason (an event, a guard, a visit), and
//! by a hero that flies or walks on water, whose path the original cuts to the steps its points pay
//! (0x407D9E, 0x56A288; [`crate::reach::Reach::cut`]). A step the engine refuses with it is walked
//! without it.

use alloc::collections::VecDeque;
use alloc::vec;
use alloc::vec::Vec;

use h3_map::model::Pos;

use super::{By, DESTINATION, Direction, GREEN, Halt, Loop, Move};
use crate::live::Arrow;
use crate::reach::Stand;

impl Loop {
    /// The path's step past `steps`, today's, that the walk tries: a record's as its walk did; the
    /// host's where the points alone end the day's part and the engine did not refuse it.
    pub(super) fn tried(&self, steps: &VecDeque<(Direction, Pos)>) -> Option<(Direction, Pos)> {
        let &(direction, arrow) = self.path.get(steps.len())?;
        let next = (direction, arrow.at);
        if arrow.arrow <= GREEN {
            return None;
        }
        let Some(host) = self.host.as_ref().filter(|h| h.routes) else {
            return self.last_unpaid().then_some(next);
        };
        let here = self.stand_now().and_then(|s| host.reach(s).map(|r| (s, r)));
        let (stand, reach) = here.filter(|(_, r)| !r.cut)?;
        let guarded = |&(_, at): &(Direction, Pos)| {
            let at = (i32::from(at.x), i32::from(at.y));
            reach.guarded.contains(&at)
        };
        let whole = || steps.iter().map(|&(_, at)| at).chain([arrow.at]);
        (!steps.back().is_some_and(guarded) && !host.refuses(stand, &whole().collect::<Vec<_>>()))
            .then_some(next)
    }

    /// Whether the last of `tiles`, a walk to ask from `stand`, is past what the points left pay
    /// today: a red arrow of the path's, a key's step the host's reach does not hold.
    pub(super) fn beyond_today(&self, stand: Stand, tiles: &[Pos]) -> bool {
        let reach = self.host.as_ref().and_then(|h| h.reach(stand));
        tiles.last().is_some_and(|last| {
            if self.by == By::Key {
                let at = (i32::from(last.x), i32::from(last.y));
                return reach.is_some_and(|r| !r.costs.contains_key(&at));
            }
            let red = |(_, a): &(Direction, Arrow)| a.at == *last && a.arrow > GREEN;
            self.path.iter().any(red)
        })
    }

    /// Whether the last step of the engine's walk under way, else its next, is one the points left
    /// do not pay.
    pub(super) fn last_unpaid(&self) -> bool {
        self.record_walk()
            .is_some_and(|w| w.halt == Some(Halt::Unpaid))
    }

    /// Whether the step just taken, `left` of the path's nodes after it, was the last by its points:
    /// none are left (0x481198) and the walk still tries the one node after it. Of a walk whose host
    /// has not told its end yet (L7) too: a visit from beside would be paid, so no points are left
    /// for it.
    pub(super) fn spent_out(&self, left: usize) -> bool {
        let tries = self.last_unpaid() || self.record_walk().is_some_and(Move::open);
        left == 1 && tries && !self.points_left()
    }

    /// Whether the selected hero has points left.
    fn points_left(&self) -> bool {
        self.selected_hero()
            .and_then(|i| self.kingdom.heroes.get(i))
            .is_some_and(|h| h.points > 0)
    }

    /// The step onto `next` tried and not paid: the points gone, the hero where it stands, facing as
    /// it did, the minimap (`after_step_guard_check` 0x4800A5) and its slot drawn.
    pub(super) fn try_in_vain(&mut self, t: u32, next: Pos) {
        self.route_begins();
        if self.walking.is_none() {
            self.take_move(next);
        }
        self.step_on_record(next);
        self.spend(t);
        self.draw_minimap();
        self.draw_slot();
    }

    /// A direction key's step onto `next` tried and not paid (`adventure_key_down` from 0x409013):
    /// the hero not lifted, Move Hero off (0x408F0B); `next` its destination all the same
    /// (0x409029), whose path the step's end shows, red (0x409153).
    pub(super) fn key_unpaid(&mut self, t: u32, direction: Direction, next: Pos) {
        self.buttons.move_hero = false;
        self.try_in_vain(t, next);
        let arrow = DESTINATION + GREEN;
        self.path = vec![(direction, Arrow { at: next, arrow })];
        self.finish(t, true);
        self.draw(t);
        self.before_visit(t, false);
        self.walk_end_music(t);
    }
}
