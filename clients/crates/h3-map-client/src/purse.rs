//! The treasury play's resource bar follows (E24 L1, `docs/epics/E24-design-last.md` §9.10): what
//! the session's view holds after every reply of the host's, told to the view's loop from the
//! millisecond the reply's question was asked at (`h3_map_view::reach::Hosted::treasury`), so that
//! every visit's end shows the engine's treasury (`visit_and_update` 0x4AAAA0's
//! `resource_bar_update`), whatever the visit's telling gave. The viewer's own alone: the session's
//! view tells no other.

/// The treasury (since E24 L9 another fact of the session's view told the same way: whether the quest
/// log lists a quest) as the view's loop was told it last and the question answered since.
#[derive(Debug, Default)]
pub(crate) struct Purse<T = [i32; 7]> {
    /// What was told: the amounts in the resource bar's order; none yet.
    told: Option<T>,
    /// The millisecond of the question last seen asked, whose reply is not looked at yet.
    asked: Option<u32>,
    /// The amounts told last are not looked at on the map at rest yet ([`Purse::rest`]): the
    /// millisecond they were told at, before which the loop, made again from the question's, is
    /// only on its way.
    due: Option<u32>,
}

impl<T: Copy + PartialEq> Purse<T> {
    /// The host is asked a question at `at` (`Replay::asked_at`); none: none open.
    pub(crate) fn asks(&mut self, at: Option<u32>) {
        self.asked = at.or(self.asked);
    }

    /// The treasury `now` of the session's view, at the view's `ms`: what to tell the loop, from
    /// the question's millisecond on (without one, a change of another's making, from `ms`); none
    /// where it stands as told, or without a session's view.
    pub(crate) fn follow(&mut self, now: Option<T>, ms: u32) -> Option<(u32, T)> {
        let at = self.asked.take().unwrap_or(ms);
        let now = now?;
        let new = self.told.replace(now) != Some(now);
        if new {
            self.due = Some(ms.max(at));
        }
        new.then_some((at, now))
    }
}

impl Purse {
    /// What play's report says of the resource bar `drawn` once the map, run to `ran`, is at `rest`
    /// (nothing under way, no question open) after a treasury told: that it is the engine's, or what
    /// it shows in its place; none before, and once said.
    pub(crate) fn rest(&mut self, rest: bool, ran: u32, drawn: [i32; 7]) -> Option<String> {
        self.due.filter(|&due| rest && due <= ran)?;
        self.due = None;
        let told = self.told?;
        Some(if drawn == told {
            format!("the resource bar at rest: the engine's treasury {told:?}")
        } else {
            format!("the resource bar at rest: {drawn:?}, not the engine's treasury {told:?}")
        })
    }
}

/// A view's `treasury` as the resource bar holds it: wood, mercury, ore, sulfur, crystal, gems and
/// gold.
pub(crate) fn amounts(treasury: &[u32]) -> [i32; 7] {
    let mut out = [0; 7];
    for (amount, &have) in out.iter_mut().zip(treasury) {
        *amount = i32::try_from(have).unwrap_or(i32::MAX);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_treasury_is_told_from_its_question_s_millisecond_and_once() {
        // E24 L1: the view's first told at once; the same again not; a reply's from its question's
        // millisecond, a change with no question from the moment it is seen; no view, nothing.
        let mut purse = Purse::default();
        let gold = |n: i32| [0, 0, 0, 0, 0, 0, n];
        assert_eq!(purse.follow(None, 1), None);
        assert_eq!(purse.follow(Some(gold(5)), 2), Some((2, gold(5))));
        assert_eq!(purse.follow(Some(gold(5)), 3), None);
        purse.asks(Some(40));
        purse.asks(None);
        assert_eq!(purse.follow(Some(gold(9)), 90), Some((40, gold(9))));
        assert_eq!(purse.follow(Some(gold(7)), 95), Some((95, gold(7))));
        // A question whose reply changed nothing is over.
        purse.asks(Some(100));
        // The map at rest, said once for each treasury told, not while the loop is made again up to
        // the moment it was told at.
        assert_eq!(purse.rest(false, 95, gold(7)), None);
        assert_eq!(purse.rest(true, 0, gold(5)), None);
        let said = purse.rest(true, 95, gold(7)).unwrap();
        assert!(said.ends_with("the engine's treasury [0, 0, 0, 0, 0, 0, 7]"));
        assert_eq!(purse.rest(true, 96, gold(7)), None);
        assert_eq!(purse.follow(Some(gold(7)), 110), None);
        assert_eq!(purse.rest(true, 111, gold(7)), None);
        assert_eq!(purse.follow(Some(gold(8)), 120), Some((120, gold(8))));
        let said = purse.rest(true, 120, gold(7)).unwrap();
        assert!(said.contains(", not the engine's"));
        assert_eq!(
            amounts(&[1, 2, 3, 4, 5, 6, u32::MAX]),
            [1, 2, 3, 4, 5, 6, i32::MAX]
        );
        assert_eq!(amounts(&[1]), [1, 0, 0, 0, 0, 0, 0]);
    }
}
