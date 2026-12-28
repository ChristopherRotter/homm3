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

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use h3_content::{ResourceId, Ruleset, TerrainId, WORLD_VIEW_HERO_HIDES_OBJECT};
use h3_contracts::PlayerId;
use h3_kernel::order::sort_by_unique_key;

use super::{AdventureState, MapObject};
use crate::persistent::BitGrid;
use crate::ruleset::{AdventureRuleset, AdventureSpell, ObjectKind, ObjectTypeId, Pickup};
use crate::ruleset::{RiverId, RoadId};
use crate::setup::{Pos, Scenery, TileMask};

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
    /// The tiles its minimap colours beyond the explored ones, in tile order, one each (E24 M6 T9;
    /// `minimap_draw` 0x412C40 with the cast's flags): every tile a shown mine, abandoned mine or
    /// town is recorded on, not its entrance alone and whether or not its symbol shows, and a shown
    /// hero's.
    pub marks: Vec<WorldMark>,
}

/// A tile of the world view's minimap in an owner's colour: nothing of what stands there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorldMark {
    /// The tile.
    pub pos: Pos,
    /// The owner whose colour it takes, none a neutral one's.
    pub owner: Option<PlayerId>,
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
    /// needs no test. Any other effect shows nothing. The minimap's marks ([`Self::marks`]) are of
    /// the same kinds.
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
        let marks = self.marks(part, &hidden, (&shows, hides));
        WorldView {
            sights,
            ground,
            flat,
            marks,
        }
    }

    /// The tiles `hidden` holds the minimap colours for a view that `shows` those kinds
    /// ([`WorldView::marks`]): the tiles that record a shown mine or town (`minimap_draw` 0x412C40
    /// reads each tile's own class: 53, 98), then each shown hero's (34) over them. A tile records
    /// one object ([`Self::tile_sceneries`]' rule, `tile_refresh_object` 0x505610: the topmost
    /// visited from it, else the topmost ownable one blocking it, else the topmost blocking it), so
    /// one that another object covers there keeps its place out of sight. A hero's tile is the
    /// hero's class: under `ADV-QUIRK-88` (`hides`) it takes no colour of the object beneath,
    /// without it that object's where the heroes do not show, as its symbol.
    fn marks(
        &self,
        part: &AdventureRuleset,
        hidden: &dyn Fn(Pos) -> bool,
        (shows, hides): (&dyn Fn(SightKind) -> bool, bool),
    ) -> Vec<WorldMark> {
        let marked = |object: &MapObject| {
            let ty = object.object_type.and_then(|id| part.object_type(id));
            ty.and_then(|ty| sight_kind(&ty.kind)).is_some_and(|kind| {
                use SightKind::{AbandonedMine, Mine, Town};
                matches!(kind, Mine(_) | AbandonedMine | Town) && shows(kind)
            })
        };
        // How a tile would record the object, the first of these first; none: it does not.
        let walk = |object: &MapObject, pos: Pos| match object.covers(pos) {
            (_, true) => Some(0_u8),
            (true, _) => Some(1 + u8::from(object.scenery != Scenery::Ownable)),
            _ => None,
        };
        let standing = || {
            let objects = self.map.objects().iter().enumerate();
            objects.filter(|&(index, _)| !self.is_removed(index))
        };
        let key = |pos: Pos| (pos.level, pos.y, pos.x);
        // Each hidden tile a shown object may be recorded on, with how it is recorded and the owner
        // of a shown object that is.
        let mut tiles = BTreeMap::new();
        for (_, object) in standing().filter(|(_, object)| marked(object)) {
            for pos in object.tiles(&self.map) {
                if hidden(pos) && walk(object, pos).is_some() {
                    tiles.insert(key(pos), (u8::MAX, None));
                }
            }
        }
        for (index, object) in standing() {
            if tiles.is_empty() {
                break;
            }
            let owner = marked(object).then(|| self.owner(index));
            for pos in object.tiles(&self.map) {
                if let (Some(slot), Some(walk)) = (tiles.get_mut(&key(pos)), walk(object, pos))
                    && walk <= slot.0
                {
                    // In map order: of one walk the later lies on top.
                    *slot = (walk, owner);
                }
            }
        }
        let mut marks: BTreeMap<_, _> = (tiles.into_iter())
            .filter_map(|(at, (_, owner))| Some((at, owner?)))
            .collect();
        for hero in self.heroes() {
            if shows(SightKind::Hero) && hidden(hero.pos) {
                marks.insert(key(hero.pos), Some(hero.owner));
            } else if hides {
                marks.remove(&key(hero.pos));
            }
        }
        (marks.into_iter())
            .map(|((level, y, x), owner)| WorldMark {
                pos: Pos::new(x, y, level),
                owner,
            })
            .collect()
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
