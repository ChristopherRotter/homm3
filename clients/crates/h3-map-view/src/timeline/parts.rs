//! Parts of another player's turn (E24 M8, MCL-Q193, `docs/epics/E24-design-m8.md` §8.64): what a
//! waiting viewer missed begins or ends inside a turn where a battle against it came, so its walks
//! are shown again from one place of the turn to another.

use alloc::vec::Vec;

use super::{End, Hero, Mark, Steps};

/// A place in the view's turns: a turn by its place among them, and how far into it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Place {
    pub(super) turn: usize,
    pub(super) mark: Mark,
}

impl Place {
    /// The start of the turn `turn`.
    pub(super) fn turn(turn: usize) -> Self {
        let mark = Mark::default();
        Self { turn, mark }
    }

    /// How far into the turn `turn` it is, where it is in that one.
    pub(super) fn at(self, turn: usize) -> Option<Mark> {
        (self.turn == turn).then_some(self.mark)
    }
}

/// How many steps of a hero's `walk` shows to a viewer that sees the tiles `sees` tells.
pub(super) fn seen(walk: &Steps, sees: &dyn Fn(&Hero) -> bool) -> usize {
    let steps = walk.steps.iter().enumerate();
    steps
        .filter(|(i, step)| !walk.unseen.contains(i) && (walk.seen.is_some() || sees(step)))
        .count()
}

/// The walks of a turn's `walks` from its place `from` (none: its start) as far as `to` (none: its
/// end), without their battles: those before `from` are over, and none came since.
pub(super) fn between(
    walks: &[Steps],
    from: Option<Mark>,
    to: Option<Mark>,
    sees: &dyn Fn(&Hero) -> bool,
) -> Vec<Steps> {
    let from = from.unwrap_or_default();
    let last = to.map_or(walks.len(), |to| to.walks);
    let first = from.walks.saturating_sub(1);
    let walks = walks.iter().enumerate().take(last).skip(first);
    walks
        .map(|(i, walk)| {
            let begun = i + 1 == from.walks;
            let [step, end] = if begun {
                [from.steps, from.ends]
            } else {
                [0, 0]
            };
            let [steps, ends] = match to {
                Some(to) if i + 1 == to.walks => [to.steps, to.ends],
                _ => [walk.steps.len(), walk.ends.len()],
            };
            part(walk, [step, steps], [end, ends], sees)
        })
        .collect()
}

/// The part of `walk` from its step `step` to `steps` and its moves' end `end` to `ends`: its hero
/// chosen in the viewer's sight where the step before it left him there; what its moves told alone
/// where it has no step.
fn part(
    walk: &Steps,
    [step, steps]: [usize; 2],
    [end, ends]: [usize; 2],
    sees: &dyn Fn(&Hero) -> bool,
) -> Steps {
    let taken: Vec<Hero> = walk.steps.iter().take(steps).skip(step).copied().collect();
    let within = |i: usize| i.checked_sub(step).filter(|&i| i < taken.len());
    let among = |of: &[usize]| of.iter().filter_map(|&i| within(i)).collect();
    let bare = taken.is_empty();
    let before = step.checked_sub(1).and_then(|i| walk.steps.get(i));
    Steps {
        hero: if bare { usize::MAX } else { walk.hero },
        came: walk.came.filter(|_| !bare),
        slot: walk.slot,
        unseen: among(&walk.unseen),
        out: among(&walk.out),
        sea: (walk.sea.iter())
            .filter_map(|&(i, sea)| Some((within(i)?, sea)))
            .collect(),
        ends: (walk.ends.iter().take(ends).skip(end))
            .map(|e| End {
                after: e.after.saturating_sub(step),
                ..e.clone()
            })
            .collect(),
        seen: walk.seen.map(|seen| before.map_or(seen, sees)),
        defends: Vec::new(),
        // Walks shown again step no hourglass (`turn_records_replay`; E24 L6).
        glass: Vec::new(),
        steps: taken,
    }
}
