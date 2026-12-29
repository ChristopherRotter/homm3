//! Play's popups of a right press on the adventure screen (E24 M6 T9, *provisional*;
//! `docs/epics/E24-design-m6.md` §6.58, `h3_map_view::popup`; every tile, the lists and the panels
//! since E24 L3, `docs/epics/E24-design-last.md` §9.32), asked by the timeline
//! (`h3_map_view::timeline::Loop::popup_asked`) and laid out from the engine's view: a wandering
//! monster's with what the viewer's selected hero's Visions tell of it (`Session::glance`,
//! `GameQuery::Monster`: the engine's test of the reach), a hero's quick view at the level the
//! engine shows it (`HeroInfo::quick`), an own one's whole; a town's and a garrison's at the view's
//! level; a tile's text by the view as it stands and what the engine tells beside it
//! (`Session::tile_glance`, `GameQuery::Tile`: the dig, the guards' kinds); the panels' help and a
//! level-up's offer's description.

use h3_map_view::creature::Sources;
use h3_map_view::engine::{self, Creatures, popups as view_popups};
use h3_map_view::hero;
use h3_map_view::hover::Hover;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::popup::text::TileText;
use h3_map_view::popup::{self, PopupAsked, PopupOf, Stand, TileOf, TownOf, towns};
use h3_map_view::tables::ViewArt;
use h3_protocol::wire::game::{GameManifest, GameObservation, Pos, TileGlance};
use h3_ui::message::MessageBox;
use h3_ui::text::Catalogue;

use crate::paint::Painter;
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
    /// The client's picks' seed.
    pub picks: Option<u64>,
}

/// The popup a pass of the window finds asked, for the answers of an earlier one: a server's that
/// comes after the button's release is never the next press's, whose tile changed meanwhile.
#[derive(Debug, Default)]
pub(crate) struct Looks(Option<PopupAsked>);

impl Looks {
    /// The popup asked in this pass, if any: the session's looks forgotten where it is another than the
    /// last pass's ([`Session::forget_looks`]).
    pub(crate) fn pass(&mut self, s: &mut dyn Session, asked: Option<&PopupAsked>) {
        if self.0.as_ref() != asked {
            s.forget_looks();
            self.0 = asked.copied();
        }
    }
}

/// The popup `asked` laid out from the session's view as the map shows it (`behind`: the message whose
/// changes it does not show yet, [`h3_map_view::timeline::Loop::behind`]), or why not; none outside
/// while a server's answer has not come. `painter` lays its texts out, `hover` the mouse-over's facts.
///
/// # Errors
/// The session's.
pub(crate) fn lay(
    s: &mut dyn Session,
    fixed: Fixed<'_>,
    (painter, hover): (&mut Painter<'_>, Option<&Hover>),
    asked: &PopupAsked,
    behind: Option<u32>,
) -> Result<Option<Result<MessageBox, String>>, String> {
    // stub: MCL-STUB-188 (the engine's own answers below are the game's now)
    let shown = behind.and_then(|n| s.view_before(n));
    let Some(view) = shown.or_else(|| s.view()) else {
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
                    Ok(popup::hero(&layout.hero_quick_view, shown, asked.stand))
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
                asked.stand,
            ))))
        }
        PopupOf::Tile(of) => {
            let glance = match of {
                TileOf::Tile(_, at) => match position(at).map(|at| s.tile_glance(at)) {
                    Some(answer) => match answer? {
                        Some(glance) => glance.unwrap_or_default(),
                        None => return Ok(None),
                    },
                    None => TileGlance::default(),
                },
                TileOf::Unexplored => TileGlance::default(),
            };
            let told = tile_text(
                &*s,
                &view,
                (fixed.picks, painter, hover),
                &of,
                &glance,
                asked,
            );
            // The names as the view gives them now: a quest just visited names a hero never seen.
            let names = engine::hero_names(&view);
            Ok(Some(painter.popup_tile(Some(&names), &told, asked.stand)))
        }
        PopupOf::Town(_) | PopupOf::Garrison(_) => {
            Ok(Some(town_or_garrison(s, &view, fixed, painter, asked)))
        }
        PopupOf::Help(help) => Ok(Some(painter.popup_help(help))),
        PopupOf::Skill(offer) => {
            let text = offer.description(texts);
            Ok(Some(painter.held(&text).map(|laid| (*laid).clone())))
        }
        PopupOf::Picture(kind, subtype) => Ok(Some(painter.popup_picture(kind, subtype))),
    }
}

/// What the tile `of` tells in `view` with the engine's `glance` of it, the viewer's selected hero
/// the asked popup's.
fn tile_text(
    s: &dyn Session,
    view: &GameObservation,
    (picks, painter, hover): (Option<u64>, &Painter<'_>, Option<&Hover>),
    of: &TileOf,
    glance: &TileGlance,
    asked: &PopupAsked,
) -> TileText {
    let creatures = Creatures::new(s.rules());
    let guards = view_popups::kinds(&glance.guards, &creatures);
    painter.tile_text(of, glance.diggable, guards, |tile, at| {
        hover.map_or_else(Default::default, |hover| {
            let hint = view_popups::hint(
                view,
                (s.rules(), &creatures, picks),
                (painter.art(), hover),
                (tile, at),
                asked.selected,
            );
            view_popups::met(hint, glance.seer)
        })
    })
}

/// The town's or the garrison's popup `asked`, or why not: none where the view shows none there.
fn town_or_garrison(
    s: &mut dyn Session,
    view: &GameObservation,
    fixed: Fixed<'_>,
    painter: &Painter<'_>,
    asked: &PopupAsked,
) -> Result<MessageBox, String> {
    let quick = (fixed.layout.town_quick_view.as_ref()).ok_or("no town's quick view's layout")?;
    let (art, texts) = (&fixed.art.status, fixed.catalogue);
    let creatures = Creatures::new(s.rules());
    let town = match asked.of {
        PopupOf::Garrison(object) => {
            let garrison = view_popups::garrison_of(view, painter.art(), object)
                .ok_or("no such garrison in the view")?;
            let facts = view_popups::garrison(garrison, &creatures, s.quick_colours());
            return Ok(towns::garrison((quick, art), texts, &facts, asked.stand));
        }
        PopupOf::Town(TownOf::Map(object)) => view_popups::town_of(view, painter.art(), object),
        PopupOf::Town(TownOf::Listed(place, door)) => {
            view_popups::town_listed(view, painter.art(), (place, door))
        }
        _ => None,
    };
    let town = town.ok_or("no such town in the view")?;
    let frames = (&fixed.art.lists.towns, art);
    let facts = view_popups::town(view, town, frames, fixed.picks, &creatures)
        .ok_or("the town's facts do not read")?;
    s.keep_quick_colours(facts.quick.owner);
    Ok(towns::town((quick, art), texts, &facts, asked.stand))
}

/// Where the popup `asked` stands, in the words of play's report; nothing for one centred.
pub(crate) fn place(asked: &PopupAsked) -> String {
    match (asked.of, asked.stand) {
        (PopupOf::Help(_) | PopupOf::Skill(_) | PopupOf::Picture(..), _) => String::new(),
        (_, Stand::Cell(cell)) => format!(" at the cell {cell:?}"),
        (_, Stand::Row(y)) => format!(" at the row's line {y}"),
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
