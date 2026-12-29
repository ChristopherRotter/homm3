//! The level-ups a turn's start's boxes bring (E24 L11, R-l11-3; `docs/epics/E24-design-last.md`
//! §9.118): a town event's Academy of Battle Scholars gives each hero in the town its experience
//! after that hero's box (`town_visit_buildings` 0x5BDC46, then `hero_gain_experience` with its
//! levels at 0x5BDC63), inside the building's build (`town_events_apply` 0x5C0053), so before the
//! buildings' box, the creatures', the events after it and the start's redraw: a hot seat's over the
//! cover. In play the game holds the level-up open from the turn's start on; the host opens it when
//! the loop asks at the close of such a box ([`Hosted::learning`](crate::reach::Hosted::learning)).
//! A recording and a record's player have none to open.

use alloc::boxed::Box;
use alloc::sync::Arc;

use h3_ui::message::MessageBox;

use super::{After, Loop, Told, Unplayable};

impl Loop {
    /// The boxes `laid` told by the host as ones a level-up may follow, before they open.
    pub fn learning(&mut self, laid: &[Arc<MessageBox>]) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).learning.extend_from_slice(laid);
    }

    /// The millisecond a box that told experience closed at, its level-up asked of the host; none
    /// since [`Loop::open_find`] or [`Loop::none_learnt`].
    #[must_use]
    pub const fn learnt_asked(&self) -> Option<u32> {
        self.learnt_asked
    }

    /// The game holds no level-up open at the close `t`: the start goes on.
    pub fn none_learnt(&mut self, t: u32) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).unlearnt.push(t);
        self.learnt_asked = None;
    }

    /// Whether a level-up may follow the box `message` opened as `told`: a start's, told by the host.
    pub(super) fn learns(&self, message: &Arc<MessageBox>, told: &Told) -> bool {
        matches!(told, Told::Event | Told::Started(_) | Told::Before(_))
            && (self.host.as_ref()).is_some_and(|h| h.learning.contains(message))
    }

    /// The start's box `told` that told experience closed at `t`: the level-up the host opened there
    /// over what shows, the rest of the start after its last; else asked of the host, which changes
    /// nothing until it answered; with none the rest at once.
    pub(super) fn learnt(&mut self, t: u32, told: Told) -> Result<(), Unplayable> {
        let host = self.host.clone().unwrap_or_default();
        let due = (host.opens.get(self.opens_next))
            .filter(|&&(at, i, _)| at <= t && !self.finds[i].levels.is_empty());
        if let Some(&(_, i, hero)) = due {
            self.opens_next += 1;
            let levels = self.finds[i].levels.clone();
            self.defender_level_up(t, hero, levels, After::Start(Box::new(told)));
            return Ok(());
        }
        if host.unlearnt.contains(&t) {
            return self.start_boxed(t, &told);
        }
        self.learnt_asked = Some(t);
        Ok(())
    }

    /// What follows the close at `t` of the start's box `told`: the next box, or the start's rest.
    pub(super) fn start_boxed(&mut self, t: u32, told: &Told) -> Result<(), Unplayable> {
        if *told == Told::Event {
            // The start's redraws due since run in that millisecond (recorded:
            // `seat-timed-event`'s objects stepped at 5 160, the box's close). The queue the
            // wait kept is gone with the event's box (F4, R4-4): nothing given here fails.
            return self.hand_events(t).map(|()| self.idle_message(t));
        }
        // A box waiting opens in this millisecond (E24 M4 T2a2).
        if let Some((next, told)) = self.waiting.pop_front() {
            self.open_box(next, told);
            return Ok(());
        }
        // The last box before an uncovered start's redraw (E24 M7 T6c3b), the start's redraws due
        // since run in that millisecond as after a timed event's.
        if matches!(told, Told::Before(_)) {
            let starting = self.starting.take();
            (starting.into_iter()).for_each(|starting| self.before_end(t, starting));
        }
        self.idle_message(t);
        Ok(())
    }
}
