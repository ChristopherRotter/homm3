//! View Earth and View Air's world view (ADV-INF-010, ADV-INF-011; E12 T34a, E12's increment 3
//! design note §48, decisions 73 to 75): what the original's view of the world shows a caster's
//! owner of the tiles its team has not explored, built from the state alone, kept nowhere. Since
//! E12 T34b the cast tells it as [`crate::AdventureEventKind::WorldViewed`], which holds no view:
//! its teller builds it here after the command (decision 76; the session, `h3_protocol`).
//!
//! The original (`view_world_run` 0x5FBF90 sets the six kind flags by the spell and the mastery;
//! `view_world_draw` 0x5FC4C0's passes, read at T34a): a tile's symbol by the tile's class and
//! subclass (`view_world_symbol` 0x5F80E0, an entrance only), so a hero standing on an object's
//! entrance stands for the tile (D-99, `ADV-QUIRK-88`: so under `faithful`; under `strict-fixed`
//! the object's sight is kept too, E12 decision 79); at Expert Earth every unexplored cell's
//! terrain, river and road, its flat templates of any class and its decorations (0x5FA1E0,
//! 0x5F9220, 0x5F95B0, 0x5F9ED0, 0x5F8BE0, 0x5F82E0). The decorations stay pictures, which the
//! engine keeps none of (the session tells the pictures of the shown ground, T34b).

use alloc::vec::Vec;

use h3_content::{ResourceId, Ruleset, TerrainId, WORLD_VIEW_HERO_HIDES_OBJECT};
use h3_contracts::PlayerId;
use h3_kernel::order::sort_by_unique_key;

use super::AdventureState;
use crate::persistent::BitGrid;
use crate::ruleset::{AdventureRuleset, AdventureSpell, ObjectKind, ObjectTypeId, Pickup};
use crate::ruleset::{RiverId, RoadId};
use crate::setup::{Pos, TileMask};

/// The mastery from which View Earth shows the mines and View Air the heroes (`view_world_run`
/// 0x5FBF90: 0 and 1 alike, Basic's).
const ADVANCED: u8 = 2;

/// The mastery at which View Earth shows the ground and the flat objects, View Air the towns.
const EXPERT: u8 = 3;

/// What View Earth or View Air shows its caster's owner (ADV-INF-010, ADV-INF-011; E12 T34a):
/// only what the caster's team has not explored (what it explored is in its observation already;
/// the original draws both, the client merges).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorldView {
    /// The symbols in tile order (level, row, column): at most one a tile under `ADV-QUIRK-88`
    /// (a hero stands for its tile); without it a hero's tile may hold two, the object's sight
    /// before the hero's (E12 decision 79).
    pub sights: Vec<WorldSight>,
    /// Expert View Earth's ground: every tile the team has not explored, both levels, in tile
    /// order (E12 decision 73); empty for every other cast.
    pub ground: Vec<WorldGround>,
    /// Expert View Earth's flat objects: each object still on the map whose type a pack marks
    /// flat ([`AdventureRuleset::is_flat`]) with a tile the team has not explored, in map order
    /// (E12 decisions 73, 74); empty for every other cast.
    pub flat: Vec<FlatObject>,
}

/// A symbol of the world view: a kind on a tile, with the owner whose colour it is drawn in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldSight {
    /// The tile: an object's entrance, or a hero's tile (both under `strict-fixed`, two sights
    /// there, `ADV-QUIRK-88` off).
    pub pos: Pos,
    /// What stands there.
    pub kind: SightKind,
    /// Its owner (`view_world_symbol_draw` 0x5F73B0): a hero's, an owned mine's or town's; none
    /// for a neutral one, a pile and an artifact. Never which hero, faction or amount.
    pub owner: Option<PlayerId>,
}

/// What a world view symbol shows (`VWsymbol.def`'s frames by the tile's class).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SightKind {
    /// A resource pile of this resource (View Earth).
    Pile(ResourceId),
    /// A mine of this resource (View Earth from Advanced).
    Mine(ResourceId),
    /// An abandoned mine, never its drawn resource (View Earth from Advanced; E12 decision 75):
    /// the original draws it with the wood pile's symbol (A-73, `ADV-QUIRK-87`).
    AbandonedMine,
    /// An artifact, placed or random; never a Spell Scroll (View Air).
    Artifact,
    /// A hero on the map (View Air from Advanced).
    Hero,
    /// A town (View Air at Expert).
    Town,
}

/// A tile's ground as Expert View Earth shows it (E12 decision 73): the fringe's
/// ([`crate::TileView::Ground`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldGround {
    /// The tile.
    pub pos: Pos,
    /// Its terrain.
    pub terrain: TerrainId,
    /// Its road, if any.
    pub road: Option<RoadId>,
    /// Its river, if any.
    pub river: Option<RiverId>,
}

/// An object whose picture lies flat on the ground, as Expert View Earth shows it (E12 decisions
/// 73, 74; `view_world_flat_pass` 0x5F9ED0 draws it plain, without its owner's colour): named as
/// the observation names an object, by type and anchor, with its masks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlatObject {
    /// Its object type.
    pub object_type: ObjectTypeId,
    /// The bottom right tile its masks are relative to.
    pub anchor: Pos,
    /// The tiles no hero enters.
    pub blocked: TileMask,
    /// The tiles a hero visits it from.
    pub visitable: TileMask,
    /// The tiles its picture is drawn on beyond those (a special ground's).
    pub drawn: TileMask,
}

impl AdventureState {
    /// What `player`'s cast of View Earth or View Air at `mastery` shows it (ADV-INF-010,
    /// ADV-INF-011; E12 T34a, E12's increment 3 design note §48): the tiles its team has not
    /// explored (the fringe's included), both levels. A hero on the map is shown as `Hero` by View
    /// Air from Advanced; the tile's object ([`Self::tile_index`], the one a visit meets) when its
    /// kind shows: View Earth the resource piles, from Advanced the mines and abandoned mines with
    /// their owners; View Air the artifacts (never a Spell Scroll), at Expert the towns with their
    /// owners (`view_world_run` 0x5FBF90, `view_world_symbol` 0x5F80E0). Under `ADV-QUIRK-88`
    /// (`faithful`; D-99, E12 decision 79) a sight a tile: a hero stands for its tile and hides
    /// the object beneath (the original's symbol reads the tile's class, a hero's); without it
    /// (`strict-fixed`, VCMI's object list) a hero's tile keeps its object's sight too, before
    /// the hero's. Expert View Earth adds every unexplored tile's ground and the flat objects
    /// with an unexplored tile. Mastery 0 is Basic's. An empty boat never lies on an entrance
    /// (the setup refuses one there and no move leaves one), so the original's boat on a tile
    /// needs no test. Any other effect shows nothing.
    // rule: ADV-INF-010, ADV-INF-011
    pub fn world_view(
        &self,
        (core, part): (&Ruleset, &AdventureRuleset),
        player: PlayerId,
        (effect, mastery): (AdventureSpell, u8),
    ) -> WorldView {
        let shows = |kind: SightKind| match (effect, kind) {
            (AdventureSpell::ViewEarth, SightKind::Pile(_)) => true,
            (AdventureSpell::ViewEarth, SightKind::Mine(_) | SightKind::AbandonedMine) => {
                mastery >= ADVANCED
            }
            (AdventureSpell::ViewAir, SightKind::Artifact) => true,
            (AdventureSpell::ViewAir, SightKind::Hero) => mastery >= ADVANCED,
            (AdventureSpell::ViewAir, SightKind::Town) => mastery >= EXPERT,
            _ => false,
        };
        let hides = core.quirks().is_enabled(WORLD_VIEW_HERO_HIDES_OBJECT);
        let explored = self.explored(player);
        let hidden = |pos: Pos| !explored.is_some_and(|grid| grid.get(pos));
        let mut sights: Vec<WorldSight> = (self.heroes().iter())
            .filter(|hero| hidden(hero.pos) && shows(SightKind::Hero))
            .map(|hero| WorldSight {
                pos: hero.pos,
                kind: SightKind::Hero,
                owner: Some(hero.owner),
            })
            .collect();
        let objects = self.map.objects().iter().chain(self.added_objects());
        for (index, object) in objects.enumerate() {
            let Some(kind) = (object.object_type)
                .and_then(|id| part.object_type(id))
                .and_then(|ty| sight_kind(&ty.kind))
                .filter(|&kind| shows(kind))
            else {
                continue;
            };
            let Some(pos) = object.entrance(&self.map).filter(|&pos| {
                hidden(pos)
                    && self.tile_index(pos) == Some(index)
                    && !(hides && self.heroes().iter().any(|hero| hero.pos == pos))
            }) else {
                continue;
            };
            let owner = match kind {
                SightKind::Mine(_) | SightKind::AbandonedMine | SightKind::Town => {
                    self.owner(index)
                }
                _ => None,
            };
            sights.push(WorldSight { pos, kind, owner });
        }
        // At most an object's sight and a hero's a tile (one object a tile, one hero a tile), so
        // the tile, then the object before the hero, is a unique key.
        let _ = sort_by_unique_key(&mut sights, |sight| {
            let hero = sight.kind == SightKind::Hero;
            (sight.pos.level, sight.pos.y, sight.pos.x, hero)
        });
        let expert_earth = effect == AdventureSpell::ViewEarth && mastery >= EXPERT;
        let (ground, flat) = if expert_earth {
            (self.ground(explored), self.flat(part, &hidden))
        } else {
            (Vec::new(), Vec::new())
        };
        WorldView {
            sights,
            ground,
            flat,
        }
    }

    /// Every tile not in `explored` with its ground, in tile order (E12 decision 73).
    fn ground(&self, explored: Option<&BitGrid>) -> Vec<WorldGround> {
        let map = &self.map;
        let (width, height) = (map.width(), map.height());
        (0..map.levels())
            .flat_map(|level| {
                (0..height).flat_map(move |y| (0..width).map(move |x| Pos::new(x, y, level)))
            })
            .filter(|&pos| !explored.is_some_and(|grid| grid.get(pos)))
            .filter_map(|pos| {
                map.tile(pos).map(|tile| WorldGround {
                    pos,
                    terrain: tile.terrain,
                    road: tile.road,
                    river: tile.river,
                })
            })
            .collect()
    }

    /// The objects still on the map whose type is flat with a tile `hidden` holds, in map order
    /// (E12 decisions 73, 74; an event is never flat, as no pack marks one).
    fn flat(&self, part: &AdventureRuleset, hidden: &dyn Fn(Pos) -> bool) -> Vec<FlatObject> {
        let objects = self.map.objects().iter().chain(self.added_objects());
        objects
            .enumerate()
            .filter(|&(index, _)| !self.is_removed(index))
            .filter_map(|(_, object)| {
                let object_type = object.object_type.filter(|&id| part.is_flat(id))?;
                object.tiles(&self.map).any(hidden).then_some(FlatObject {
                    object_type,
                    anchor: object.anchor,
                    blocked: object.blocked,
                    visitable: object.visitable,
                    drawn: object.drawn,
                })
            })
            .collect()
    }
}

/// The world view's kind of an object of `kind`, if it has one (`view_world_symbol` 0x5F80E0's
/// class table): a resource pile (79, a random resource's drawn one), a mine (53) or abandoned
/// mine (53.7, 220), an artifact (5, 65 to 69), a town (77, 98); a hero is no object.
fn sight_kind(kind: &ObjectKind) -> Option<SightKind> {
    match kind {
        ObjectKind::Pickup(Pickup::Resource { resource, .. }) => Some(SightKind::Pile(*resource)),
        ObjectKind::Mine { resource, .. } => Some(SightKind::Mine(*resource)),
        ObjectKind::AbandonedMine { .. } => Some(SightKind::AbandonedMine),
        ObjectKind::Artifact { .. } => Some(SightKind::Artifact),
        ObjectKind::Town { .. } => Some(SightKind::Town),
        _ => None,
    }
}
