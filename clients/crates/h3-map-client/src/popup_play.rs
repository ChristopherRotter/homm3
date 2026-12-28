//! Play's popups of a right press on the map (E24 M6 T9, *provisional*; `docs/epics/E24-design-m6.md`
//! §6.58, `h3_map_view::popup`), asked by the timeline
//! (`h3_map_view::timeline::Loop::popup_asked`) and laid out from the engine's view: a wandering
//! monster's with what the viewer's selected hero's Visions tell of it (`Session::glance`,
//! `GameQuery::Monster`: the engine's test of the reach), a hero's quick view at the level the
//! engine shows it (`HeroInfo::quick`), an own one's whole.

use h3_map_view::creature::Sources;
use h3_map_view::hero;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::popup::{self, PopupAsked, PopupOf};
use h3_map_view::tables::ViewArt;
use h3_protocol::wire::game::{GameManifest, Pos};
use h3_ui::message::MessageBox;
use h3_ui::text::Catalogue;

use crate::window::Session;

/// What a popup is laid out of beside the session.
#[derive(Debug, Clone, Copy)]
pub struct Fixed<'a> {
    /// The screen's layouts.
    pub layout: &'a AdventureLayout,
    /// The battle's asset tables (the creatures' original numbers).
    pub tables: &'a h3_view::tables::Tables,
    /// The map's asset tables.
    pub art: &'a ViewArt,
    /// The catalogue.
    pub catalogue: &'a Catalogue,
    /// The game's manifest.
    pub manifest: &'a GameManifest,
}

/// The popup `asked` laid out from the session's view now, or why not; none outside while a
/// server's answer has not come.
///
/// # Errors
/// The session's.
pub(crate) fn lay(
    s: &mut dyn Session,
    fixed: Fixed<'_>,
    asked: &PopupAsked,
) -> Result<Option<Result<MessageBox, String>>, String> {
    let Some(view) = s.view() else {
        return Ok(Some(Err("the session gives no view".into())));
    };
    let (layout, texts) = (fixed.layout, fixed.catalogue);
    match asked.of {
        PopupOf::Hero(index) => {
            let sources = Sources {
                manifest: fixed.manifest,
                rules: s.rules(),
                tables: fixed.tables,
                catalogue: texts,
            };
            let art = &fixed.art.status;
            let quick = hero::glanced(&sources, &view, index, &art.portraits);
            Ok(Some(match quick {
                Some(quick) => {
                    let shown = hero::quick_view(art, &quick, texts);
                    Ok(popup::hero(&layout.hero_quick_view, shown, asked.cell))
                }
                None => Err(format!("no hero of type {index} in the view")),
            }))
        }
        PopupOf::Monster {
            tile,
            creature,
            count,
        } => {
            let hero = asked.selected.and_then(|index| hero::of_type(&view, index));
            let glance = match hero.zip(position(tile)) {
                Some((hero, at)) => match s.glance(hero, at)? {
                    Some(glance) => glance,
                    None => return Ok(None),
                },
                None => None,
            };
            Ok(Some(Ok(popup::monster(
                (&layout.monster_quick_view, &layout.message),
                texts,
                (creature, count),
                glance.as_ref(),
                asked.cell,
            ))))
        }
    }
}

/// The view's tile `[x, y, level]` as the wire's; none off the map.
fn position([x, y, level]: [i32; 3]) -> Option<Pos> {
    Some(Pos {
        x: u16::try_from(x).ok()?,
        y: u16::try_from(y).ok()?,
        level: u8::try_from(level).ok()?,
    })
}
