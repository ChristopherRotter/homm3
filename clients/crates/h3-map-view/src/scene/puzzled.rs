//! The puzzle map's view (E24 L8, `docs/epics/E24-design-last.md` §9.82): the adventure view as it is
//! drawn in the puzzle's mode (`adventure_view_draw` 0x40F3F0 under `puzzle_view` 0x6989F4): the
//! terrain and the map's edge, the shadows and the bodies of what stands there; no river, road,
//! flat object, path, hero, boat, unexplored tile's piece or chat. Its tiles and objects are by
//! their place in the view ([`crate::puzzle::Ground`]), only those the puzzle lays open: the
//! others' places are left as they are, for a covered piece draws over each whole.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_render::Bugs;

use super::{Draw, Pass, Scene, SceneError, TilePass, View, ViewAt, check_view, cycles};
use crate::layout::AdventureLayout;
use crate::live::Moment;
use crate::puzzle::{Ground, MARGIN};
use crate::tables::Tables;

/// The view of `ground` at `moment`, its place over the screen the adventure view's; `mark` the
/// place of the original's mark (a recording's alone: the path's cross, frame 0 of `adag.def`
/// drawn raw, 0x41A94A to 0x41A9B6: at 32 times its place from the screen's corner, so 8 pixels
/// above its tile).
///
/// # Errors
/// [`SceneError::Code`]: a terrain the tables lack.
pub(crate) fn scene(
    ground: &Ground,
    (tables, layout): (&Tables, &AdventureLayout),
    moment: Moment,
    mark: Option<[i32; 2]>,
    bugs: Bugs,
) -> Result<Scene, SceneError> {
    let [x, y] = MARGIN.map(i32::from);
    let at = ViewAt { x, y, z: 0 };
    let live = crate::live::Live {
        moment,
        ..ground.live.clone()
    };
    let view = View {
        art: &ground.art,
        live: &live,
        tables,
        layout,
        shapes: &ground.shapes,
        index: &ground.index,
        standing: BTreeMap::new(),
        lifted: None,
        arrows: BTreeMap::new(),
        at,
        bugs,
    };
    check_view(&ground.art, &live, at).and_then(|()| view.check_codes())?;
    let mut draws = Vec::new();
    view.tiles(|x, y, place| {
        let edge = ground.edge(x, y).zip(view.clip(place, 0));
        if let Some((frame, clip)) = edge {
            draws.push(Draw::Piece {
                pass: Pass::Edge,
                def: tables.map.edge.clone(),
                group: 0,
                frame: frame.into(),
                x: place[0],
                y: place[1],
                mirror_x: false,
                mirror_y: false,
                clip,
                flag: None,
            });
        }
    });
    let passes: [TilePass<'_>; 3] = [View::terrain, View::shadows, View::bodies];
    for pass in passes {
        view.tiles(|x, y, place| {
            if ground.shows(x, y) {
                pass(&view, x, y, place, &mut draws);
            }
        });
    }
    if let Some([i, j]) = mark {
        let [x, y] = [i, j].map(|v| v.saturating_mul(layout.view.tile));
        draws.push(Draw::Piece {
            pass: Pass::Path,
            def: tables.map.path.clone(),
            group: 0,
            frame: 0,
            x,
            y,
            mirror_x: false,
            mirror_y: false,
            clip: layout.view.clip,
            flag: None,
        });
    }
    Ok(Scene {
        draws,
        view: None,
        cycles: cycles(tables, moment),
        flags: tables.map.owners.palette.clone(),
        bugs,
    })
}
