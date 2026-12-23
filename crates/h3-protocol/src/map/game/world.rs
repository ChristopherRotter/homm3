//! View Earth's and View Air's world view on the wire (E12 T34b, v147; ADV-INF-010, ADV-INF-011,
//! E12 decision 76): the engine's `h3_adventure::WorldView` as [`WorldView`], its ground packed
//! over the map's tiles. The session builds the engine's view after the command that told
//! `WorldViewed` and adds the map's pictures (`session::game`).

use alloc::vec;

use h3_adventure::{
    AdventureSpell, FlatObject as EngineFlat, SightKind as EngineKind, StaticMap,
    WorldView as EngineView,
};
use h3_kernel::handle::Handle;

use super::pos;
use crate::wire::WireU64;
use crate::wire::game::fold::pack_pictures;
use crate::wire::game::{
    FlatObject, SightKind, WorldGround, WorldMark, WorldSight, WorldSpell, WorldView,
};

/// The spell of a `WorldViewed` event on the wire: View Air's, else View Earth's (the only other
/// effect the event names).
pub(crate) fn world_spell(effect: AdventureSpell) -> WorldSpell {
    if effect == AdventureSpell::ViewAir {
        WorldSpell::Air
    } else {
        WorldSpell::Earth
    }
}

/// The behaviour a `WorldViewed` event's `spell` names, back in the engine's terms.
pub const fn world_effect(spell: WorldSpell) -> AdventureSpell {
    match spell {
        WorldSpell::Earth => AdventureSpell::ViewEarth,
        WorldSpell::Air => AdventureSpell::ViewAir,
    }
}

/// `view`, a world view of `map`'s tiles, on the wire, without pictures: its ground packed in
/// the map's tile order (level, row, column), each of its distinct grounds once.
pub fn world_view(view: &EngineView, map: &StaticMap) -> WorldView {
    let (width, height) = (usize::from(map.width()), usize::from(map.height()));
    let mut tiles = vec![None; width * height * usize::from(map.levels())];
    for ground in &view.ground {
        let p = ground.pos;
        let i = (usize::from(p.level) * height + usize::from(p.y)) * width + usize::from(p.x);
        // The view's tiles are the map's.
        tiles[i] = Some(WorldGround {
            terrain: ground.terrain.raw(),
            road: ground.road.map(Handle::raw),
            river: ground.river.map(Handle::raw),
        });
    }
    let (grounds, ground) = pack_pictures(tiles);
    WorldView {
        sights: (view.sights.iter())
            .map(|sight| WorldSight {
                pos: pos(sight.pos),
                kind: sight_kind(sight.kind),
                owner: sight.owner.map(|owner| owner.raw()),
            })
            .collect(),
        grounds,
        ground,
        flat: view.flat.iter().map(flat_object).collect(),
        marks: (view.marks.iter())
            .map(|mark| WorldMark {
                pos: pos(mark.pos),
                owner: mark.owner.map(|owner| owner.raw()),
            })
            .collect(),
        pictures: Default::default(),
    }
}

/// A symbol's kind on the wire.
const fn sight_kind(kind: EngineKind) -> SightKind {
    match kind {
        EngineKind::Pile(resource) => SightKind::Pile {
            resource: resource.raw(),
        },
        EngineKind::Mine(resource) => SightKind::Mine {
            resource: resource.raw(),
        },
        EngineKind::AbandonedMine => SightKind::AbandonedMine,
        EngineKind::Artifact => SightKind::Artifact,
        EngineKind::Hero => SightKind::Hero,
        EngineKind::Town => SightKind::Town,
    }
}

/// A flat object on the wire.
fn flat_object(flat: &EngineFlat) -> FlatObject {
    FlatObject {
        object_type: flat.object_type.raw(),
        anchor: pos(flat.anchor),
        blocked: WireU64(flat.blocked.bits()),
        visitable: WireU64(flat.visitable.bits()),
        drawn: WireU64(flat.drawn.bits()),
    }
}
