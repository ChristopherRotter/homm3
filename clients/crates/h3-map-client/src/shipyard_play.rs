//! A click on a Shipyard of the player's team in play (E24 M6 T9, *provisional*;
//! `docs/epics/E24-design-m6.md` §6.65; `MCL-STUB-135` lifted): the original gives the tile to its visit
//! without a walk (`shipyard_use_case` 0x4085A8, `h3_map_view::timeline`'s mode 8). The engine opens no
//! decision for it: the client shows what the visit would from the session's view
//! (`h3_map_view::shipyard::own`: the boat tile, a boat or a hero on it, the price) and its Build is the
//! engine's `BuildBoat` (ADV-SHY-003), an ally's Shipyard's too, at the viewer's own cost.
//!
//! A Build the engine refuses (the tile taken meanwhile in a server's game) shows nothing, told in
//! play's report.

use h3_map_view::asks::Ask;
use h3_map_view::reach::Pick;
use h3_map_view::shipyard::{self, Own};
use h3_map_view::timeline::{Answer, Found};

use h3_ui::text::Catalogue;

use crate::cast_play::hero_name;
use crate::paint::Painter;
use crate::window::Session;

/// A clicked Shipyard's use: the engine's object with what it shows, and what its Build does
/// where it opened the boat dialog.
pub(crate) struct Used {
    /// The Shipyard.
    pub own: Own,
    built: Answer,
}

/// What the use of the Shipyard on `tile` (the map's object `object` there) shows the viewer of the
/// session `s` with its hero `hero` selected (none: no hero), its texts from `texts`, and what its
/// Build does; none where the view has no Shipyard there.
///
/// # Errors
/// A box or the dialog does not lay out.
pub(crate) fn used(
    (painter, texts): (&mut Painter<'_>, &Catalogue),
    s: &dyn Session,
    (tile, object): ([i32; 3], Option<usize>),
    hero: Option<u16>,
) -> Result<Option<(Found, Used)>, String> {
    let view = s.view().ok_or("the session gives no view")?;
    let Some((own, object)) = shipyard::own(&view, s.rules(), tile).zip(object) else {
        return Ok(None);
    };
    let ask = Ask::Shipyard {
        visit: own.visit,
        flag: false,
        hero: hero.map_or_else(String::new, |id| hero_name(&view, id, texts)),
        price: own.price,
    };
    let [x, y, z] = tile.map(|v| u8::try_from(v).unwrap_or(u8::MAX));
    let mut found = painter.asks(&ask, (h3_map::model::Pos { x, y, z }, object))?;
    let question = found.ask.as_mut();
    let built = question
        .and_then(|q| {
            // Its answer the host's; its Cancel shows nothing.
            q.hosted = Some(0);
            q.yes.take()
        })
        .unwrap_or_default();
    Ok(Some((found, Used { own, built })))
}

impl Used {
    /// The dialog's button `pick` through the session `s` at the host's `now` (the map's `t`): Build
    /// the engine's command, taken the boat and the price shown; else nothing.
    ///
    /// # Errors
    /// The session's.
    pub(crate) fn answer(
        &self,
        s: &mut dyn Session,
        pick: Pick,
        (now, t, lines): (u64, u32, &mut Vec<String>),
    ) -> Result<Answer, String> {
        if pick != Pick::Yes {
            return Ok(Answer::default());
        }
        Ok(match s.manage(now, self.own.build())? {
            None => {
                lines.push(format!("{t} ms: the clicked Shipyard's boat built"));
                self.built.clone()
            }
            Some(why) => {
                lines.push(format!(
                    "{t} ms: the clicked Shipyard's boat refused: {why}"
                ));
                Answer::default()
            }
        })
    }
}
