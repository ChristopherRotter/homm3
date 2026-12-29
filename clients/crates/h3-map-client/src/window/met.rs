//! An ally's hero that met the waiting viewer's (E24 M6 T9, `docs/epics/E24-design-m6.md` §6.61;
//! message 1064 at the map's listener): its exchange screen opens over the map as it stands, after
//! every walk the viewer missed, the ally's last (E24 M8, the user's answer of 2026-12-29;
//! `docs/epics/E24-design-m8.md` §8.64). Once the map stands idle the walks are asked of it, the
//! viewer's hero selected after them ([`Step::Walks`]); once it stands idle again the screen opens
//! ([`Step::Opens`]). The ally's screen is open meanwhile, and what he does there counts: the screen
//! opens on the exchange as it is then; one he closed before never opens, what it changed of the
//! viewer's heroes told the map alone ([`Step::Passed`]).

use std::sync::Arc;

use h3_map_view::engine::{Creatures, others_changed, town_after};
use h3_map_view::reach::TownAfter;
use h3_map_view::timeline::Attacked;
use h3_protocol::wire::game::GameObservation;

use super::Session;
use crate::paint::Painter;

/// A meeting whose walks were asked of the map: its number among the seat's, and the viewer's game as
/// it opened (as an earlier one did that never showed).
#[derive(Debug)]
pub(crate) struct Met {
    n: u32,
    before: GameObservation,
}

/// What the window does for it.
#[derive(Debug)]
pub(crate) enum Step {
    /// The walks missed are shown, then the map on this hero of the viewer's.
    Walks(Option<Attacked>),
    /// The exchange screen opens; the viewer's game as the meeting opened.
    Opens(GameObservation),
    /// It was over before it could show: the viewer's game as it opened and as it closed.
    Passed(Box<[GameObservation; 2]>),
}

/// The next step for the last meeting an ally's hero opened with the viewer's of `s` that is not
/// shown yet ([`Session::trade_due`]), the map standing idle; none without one. `met` the one whose
/// walks were asked.
pub(crate) fn step(s: &mut dyn Session, met: &mut Option<Met>) -> Option<Step> {
    let (n, open) = s.trade_due()?;
    let [opened, closed] = s.traded()?;
    let asked = met.take();
    let walked = asked.as_ref().is_some_and(|m| m.n == n);
    if open && !walked {
        let on = own_hero(opened);
        let before = asked.map_or_else(|| opened.clone(), |m| m.before);
        *met = Some(Met { n, before });
        return Some(Step::Walks(on));
    }
    let closed = closed.clone();
    let before = asked.map_or_else(|| opened.clone(), |m| m.before);
    s.trade_shown(true);
    Some(if open {
        Step::Opens(before)
    } else {
        Step::Passed(Box::new([before, closed]))
    })
}

/// The viewer's hero of the trade open in `view`, on its tile.
fn own_hero(view: &GameObservation) -> Option<Attacked> {
    let trade = view.trade?;
    let mut heroes = view.adventure.heroes.iter();
    let own = heroes.find(|h| h.owner == view.adventure.viewer && trade.heroes.contains(&h.id))?;
    let at = h3_map_view::casts::tile(own.pos)?;
    Some(Attacked { at, hero: true })
}

/// What the meeting changed of the viewer's heroes from `before` to `after`, for the map: none where
/// nothing is other than it was; `towns` the towns' pictures, `picks` the view's.
pub(crate) fn changed(
    (before, after): (&GameObservation, &GameObservation),
    s: &dyn Session,
    painter: &Painter<'_>,
    picks: Option<u64>,
) -> Option<Arc<TownAfter>> {
    others_changed(before, after, u16::MAX).then(|| {
        let creatures = Creatures::new(s.rules());
        Arc::new(town_after(
            (before, after, &[]),
            (painter.art(), &painter.assets().tables.map.towns),
            picks,
            (s.rules(), &creatures),
        ))
    })
}
