//! Play's casts without a target (E24 M6 T5f1, `docs/epics/E24-design-m6.md` §6.29,
//! *provisional*): what the hosted spell book's close plays (`crate::book_play::Hosted::chosen`),
//! given to the loop as a recording's `[[cast]]` table gives it, so that the loop draws it as it
//! draws a recording (`h3_map_view::timeline::Loop::add_cast`).
//!
//! - **Fly, Water Walk, Summon Boat, Visions, Disguise and Town Portal below Advanced:** cast
//!   through the session (`Session::cast`: `GameCommand::Cast` with no target, the `Host` seam's
//!   hot seat and server alike); the engine's answer turned into the loop's cast by
//!   `h3_map_view::casts::played` (a refusal's box, a failure's, the boats, the landing, the
//!   spell points), every fact the engine's.
//! - **View Earth and View Air:** the engine refuses both until E12 T34 (`ADV-STUB-19`): play's
//!   notice (`Notice::World`, `MCL-STUB-109`), nothing sent.
//! - **Dimension Door, Scuttle Boat and Town Portal from Advanced** (their targets: M6 T5f2):
//!   closed, nothing cast (`MCL-STUB-107`).
//! - **The book's close with no spell** (its close, Escape, Enter) and a cast the session refuses
//!   in words (the turn's time ran out, a level-up holds the game) or whose answer shows nothing:
//!   the close with no spell (`h3_map_view::casts::CLOSED`), drawn as a recording's.

use h3_map_view::casts::{
    self, Answered, DIMENSION_DOOR, SCUTTLE_BOAT, TOWN_PORTAL, VIEW_AIR, VIEW_EARTH,
};
use h3_map_view::live::Cast;
use h3_map_view::status;
use h3_protocol::wire::game::GameObservation;
use h3_ui::text::{Args, Catalogue};

use crate::window::{Refusal, Session};

/// Town Portal's mastery from which it asks for a town (Advanced: its town list, M6 T5f2).
const ADVANCED: u8 = 2;

/// What the hosted book's close plays: the cast given to the loop (none: View Earth's and View
/// Air's notice instead), the lines it tells play's report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Closed {
    /// The cast given to the loop at the close's millisecond.
    pub(crate) cast: Option<Cast>,
    /// What it tells play's report.
    pub(crate) lines: Vec<String>,
}

impl Closed {
    /// The close with no spell at `at`, telling `lines`.
    fn none(at: u32, lines: Vec<String>) -> Self {
        Self {
            cast: Some(Cast::closed(at)),
            lines,
        }
    }
}

/// The hosted book's close at the map's millisecond `at` on `chosen` (the spell and the hero's
/// mastery of it there; none: closed with none) for the viewer's hero `hero`, played through the
/// session `s` at the host's clock `now` (the module's documentation).
///
/// # Errors
/// The session's; no view.
pub(crate) fn closed(
    s: &mut dyn Session,
    now: u64,
    (at, hero): (u32, u16),
    chosen: Option<(u16, u8)>,
) -> Result<Closed, String> {
    let Some((spell, mastery)) = chosen else {
        return Ok(Closed::none(at, Vec::new()));
    };
    let Ok(original) = u8::try_from(spell) else {
        return Ok(Closed::none(
            at,
            vec![format!("spell {spell}: none of the original's")],
        ));
    };
    match original {
        VIEW_EARTH | VIEW_AIR => {
            // stub: MCL-STUB-109 (View Earth's and View Air's view of the world a notice)
            let line = format!("spell {spell}: the view of the world is not built, its notice");
            return Ok(Closed {
                cast: None,
                lines: vec![line],
            });
        }
        DIMENSION_DOOR | SCUTTLE_BOAT => {
            // stub: MCL-STUB-107 (the casts with a target close the book, cast nothing)
            return Ok(Closed::none(at, vec![format!("spell {spell} not cast")]));
        }
        TOWN_PORTAL if mastery >= ADVANCED => {
            // stub: MCL-STUB-107 (Town Portal's town list from Advanced)
            return Ok(Closed::none(at, vec![format!("spell {spell} not cast")]));
        }
        _ => {}
    }
    let before = s.view().ok_or("the session gives no view")?;
    let answer = s.cast(now, hero, spell)?;
    let after = s.view().ok_or("the session gives no view")?;
    let (answered, line) = match &answer {
        Ok(events) => (
            Answered::Taken(events),
            format!("spell {spell} cast, {} events told", events.len()),
        ),
        Err(Refusal::Cast(reject)) => (
            Answered::Refused(reject),
            format!("spell {spell} refused: {reject:?}"),
        ),
        Err(Refusal::Other(why)) => {
            return Ok(Closed::none(
                at,
                vec![format!("spell {spell} refused: {why}")],
            ));
        }
    };
    Ok(
        match casts::played((original, at, hero), answered, (&before, &after)) {
            Some(cast) => Closed {
                cast: Some(cast),
                lines: vec![line],
            },
            None => Closed::none(at, vec![format!("{line}; nothing shown")]),
        },
    )
}

/// The viewer's hero `hero`'s name in `view` as a cast's box writes it (GENRLTXT 334, 337): its
/// own name where the view's looks give one (`h3_map_view::engine::hero_names`), else its type's
/// in `texts`; empty for a hero the view does not hold.
pub(crate) fn hero_name(view: &GameObservation, hero: u16, texts: &Catalogue) -> String {
    let Some(kind) = (view.heroes.iter())
        .find(|h| h.id == hero)
        .and_then(|h| u8::try_from(h.hero_type).ok())
    else {
        return String::new();
    };
    h3_map_view::engine::hero_names(view)
        .remove(&kind)
        .unwrap_or_else(|| texts.text(&status::hero_key(kind), &Args::new()))
}
