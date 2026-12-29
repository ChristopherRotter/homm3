//! An ally's hero that met the waiting viewer's (E24 M6 T9, `docs/epics/E24-design-m6.md` §6.61;
//! message 1064 at the map's listener): its exchange screen opens over the map as it stands, after
//! every walk the viewer missed, the ally's last (E24 M8, the user's answer of 2026-12-29;
//! `docs/epics/E24-design-m8.md` §8.64). Once the map stands idle the walks are asked of it, the
//! viewer's hero selected after them; once it stands idle again the screen opens. The ally's screen is
//! open meanwhile, and what he does there counts: the screen opens on the exchange as it is then; one
//! he closed before never opens, the map alone told what it changed of the viewer's heroes.

use std::sync::Arc;

use h3_map_view::engine::{Creatures, others_changed, town_after};
use h3_map_view::reach::{Closing, TownAfter};
use h3_map_view::timeline::Attacked;
use h3_protocol::wire::game::GameObservation;

use super::{Session, hosted};
use crate::leaving::View;
use crate::paint::Painter;

/// A meeting whose walks were asked of the map: its number among the seat's, and the viewer's game as
/// it opened (as an earlier one did that never showed).
#[derive(Debug)]
pub(crate) struct Met {
    n: u32,
    before: GameObservation,
}

/// What a pass did for it.
#[derive(Debug)]
pub(crate) enum Pass {
    /// Nothing: no meeting to show.
    None,
    /// Told the map something: the walks to show, or what a meeting changed that was over before it
    /// could show.
    Said,
    /// The exchange screen opens; the viewer's game as the meeting opened.
    Opens(Box<GameObservation>),
}

/// The next step for the last meeting an ally's hero opened with the viewer's of `s` that is not
/// shown yet ([`Session::trade_due`]), the map of `view` standing idle at `t`, the mouse at `point`,
/// `picks` the view's; `met` the one whose walks were asked. What happened goes to `lines`.
pub(crate) fn pass(
    s: &mut dyn Session,
    (painter, replay, start): View<'_, '_>,
    (t, point, picks): (u32, [i32; 2], Option<u64>),
    met: &mut Option<Met>,
    lines: &mut Vec<String>,
) -> Pass {
    let Some((n, open)) = s.trade_due() else {
        return Pass::None;
    };
    let Some([opened, closed]) = s.traded() else {
        return Pass::None;
    };
    let asked = met.take();
    let walked = asked.as_ref().is_some_and(|m| m.n == n);
    let before = asked.map_or_else(|| opened.clone(), |m| m.before);
    if open && walked {
        s.trade_shown(true);
        return Pass::Opens(Box::new(before));
    }
    if open {
        lines.push(format!("{t} ms: an ally's hero met the viewer's"));
        let walks = replay.show_walks(t, own_hero(opened));
        hosted(start).walks.push(walks);
        *met = Some(Met { n, before });
        return Pass::Said;
    }
    let after = changed((&before, closed), s, painter, picks);
    s.trade_shown(true);
    let how = if after.is_some() { "" } else { "nothing " };
    lines.push(format!(
        "{t} ms: the meeting was over before it could show: {how}changed of the viewer's heroes"
    ));
    if after.is_none() {
        return Pass::None;
    }
    let closing = Closing {
        at: t,
        point,
        told: None,
        select: None,
        after,
        music: None,
    };
    let host = hosted(start);
    host.closed.push(t);
    host.closes.push((t, closing.clone()));
    replay.close_dialog(t, Some(closing));
    Pass::Said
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
