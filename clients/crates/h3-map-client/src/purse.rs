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
        (self.told.replace(now) != Some(now)).then_some((at, now))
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
        assert_eq!(purse.follow(Some(gold(7)), 110), None);
        assert_eq!(purse.follow(Some(gold(8)), 120), Some((120, gold(8))));
        assert_eq!(
            amounts(&[1, 2, 3, 4, 5, 6, u32::MAX]),
            [1, 2, 3, 4, 5, 6, i32::MAX]
        );
        assert_eq!(amounts(&[1]), [1, 0, 0, 0, 0, 0, 0]);
    }
}
