//! What a player may know of the adventure map (ADR-0016 points 5 and 6, E08 T8b1;
//! `docs/06-security.md`, "Information hiding"): the observation, materialised per viewer as flat
//! planes, and the projection of events.
//!
//! A viewer sees on its explored tiles their terrain, roads and rivers, what objects still on the
//! map cover there and the heroes standing there (ADV-FOG-004); on the fringe their terrain, roads
//! and rivers, and under `ADV-QUIRK-1` (the `faithful` profile) also what objects cover there and
//! the heroes standing there (ADV-FOG-005), in either profile the wandering monsters there (E08
//! decision 40: a monster guards explored tiles, which the viewer's moves would reveal); nothing
//! of any other tile. A typed object still on the
//! map shows whole, its type and tiles, once the viewer sees any tile it covers so (ADR-0016 point
//! 6, E08 T12b); its contents never show, nor another player's purchases or keys (its own
//! Cartographer types bought show, T14b, and its own keys, T15a). Of a hero it sees its tile,
//! owner and identity and, since E08 T72, its boat's type; its army, movement points and day's
//! maximum only if the hero is its own (ADV-FOG-006). An empty boat it sees where it sees heroes
//! shows its tile, type and facing, never its owner or captain (ADV-FOG-008). Since E08 T83b2b
//! (ADV-OWN-003) an object shows its owner to every viewer, a mine its production to its owner's
//! team only and its guards as the original's hint (their stacks to the owner's team), a weekly
//! object the viewer's own visited mark and never its contents, a Shipyard its boat tile. Other
//! players' explored tiles, the seed and the streams never show: an event's projection names the
//! viewer alone among the players who see it, and a step tells only the tiles the viewer sees the
//! hero on.

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::{
    ArtifactTypeId, CreatureTypeId, FRINGE_SHOWS_OBJECTS, Formation, HeroTypeId, ResourceId,
    Ruleset, SkillId, SpellId, TerrainId,
};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;

use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::fog::Sight;
use crate::movement::{can_move, details_of};
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId, RiverId, RoadId};
use crate::setup::{Patrol, Pos, TileMask};
use crate::state::{
    AdventureState, Boat, DaySpells, HeroBonuses, HeroOnMap, MapObject, Resolved, StaticTile,
    carried,
};

mod reveal;

pub use reveal::{AdventureReveal, LostSight, RevealedTile};

/// What one player may know of the adventure map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdventureObservation {
    /// The player this observation is for.
    pub viewer: PlayerId,
    /// Columns (the map's size is public).
    pub width: u16,
    /// Rows.
    pub height: u16,
    /// Levels.
    pub levels: u8,
    /// Words a row of [`Self::explored`] and [`Self::fringe`]: the width divided by 64, rounded
    /// up.
    pub stride: usize,
    /// The tiles the viewer has explored, level by level, row by row, [`Self::stride`] words a
    /// row, the tile of column `x` as bit `x % 64` of word `x / 64` (bits past the width clear).
    pub explored: Vec<u64>,
    /// The fringe, in the same layout: the tiles not explored with an explored one among the
    /// eight around them on their level (ADV-FOG-005).
    pub fringe: Vec<u64>,
    /// What the viewer sees of each tile, level by level, row by row, column by column.
    pub tiles: Vec<TileView>,
    /// The heroes the viewer sees, by id: its own and those on a tile it sees them on.
    pub heroes: Vec<HeroView>,
    /// The typed objects still on the map that the viewer sees, in the map's order (E08 T12b).
    pub objects: Vec<ObjectView>,
    /// The Cartographer types the viewer has bought, in type order (ADV-VIS-001, E08 T14b);
    /// other players' purchases never show (ADR-0016 point 6).
    pub bought: Vec<ObjectTypeId>,
    /// The keys the viewer holds, bit `c` for the colour `c` (ADV-VIS-003, E08 T15a); other
    /// players' keys never show (ADR-0016 point 6).
    pub keys: u8,
    /// What the viewer learned of objects still on the map by its own visits (ADV-VIS-006, E08
    /// T62a) and, since E10 T3b2, by its allies' where the original's mark is the team's, in the
    /// map's order; other players' knowledge never shows.
    pub known: Vec<KnownObject>,
    /// The empty boats the viewer sees, on a tile where it sees heroes (ADV-FOG-008, E08 T72), in
    /// tile order (level, row, column).
    pub boats: Vec<BoatView>,
    /// The object types whose kind mark the viewer's team holds, in type order (ADV-BON-009, E08
    /// T115b; increment 12's design note §10: the map's hint's bonus line); another team's never
    /// show.
    pub kinds: Vec<ObjectTypeId>,
    /// The viewer's own garrison heroes, by town in `TownId` order (E09 T28a; the town epic's
    /// design note §53: off the map, so in no tile's heroes; another viewer sees one only through
    /// its town's view).
    pub garrison_heroes: Vec<GarrisonHeroView>,
}

/// A garrison hero as its owner sees it (E09 T28a): its town in place of a tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GarrisonHeroView {
    /// The town whose garrison it stands in.
    pub town: TownId,
    /// The hero.
    pub id: HeroId,
    /// Its army, movement points and marks, as a hero on the map's own view.
    pub own: OwnHeroView,
}

impl AdventureObservation {
    /// The word of the planes holding `pos` and the bit in it, if `pos` is on the map.
    fn locate(&self, pos: Pos) -> Option<(usize, u32)> {
        (pos.x < self.width && pos.y < self.height && pos.level < self.levels).then(|| {
            let row = usize::from(pos.level) * usize::from(self.height) + usize::from(pos.y);
            (
                row * self.stride + usize::from(pos.x / 64),
                u32::from(pos.x % 64),
            )
        })
    }

    /// Whether the viewer has explored the tile at `pos` (a tile off the map is not).
    pub fn is_explored(&self, pos: Pos) -> bool {
        self.locate(pos)
            .is_some_and(|(word, bit)| self.explored[word] >> bit & 1 == 1)
    }

    /// Whether the tile at `pos` is on the viewer's fringe (a tile off the map is not).
    pub fn is_fringe(&self, pos: Pos) -> bool {
        self.locate(pos)
            .is_some_and(|(word, bit)| self.fringe[word] >> bit & 1 == 1)
    }

    /// What the viewer sees of the tile at `pos`, if it is on the map.
    pub fn tile(&self, pos: Pos) -> Option<&TileView> {
        let index =
            (pos.x < self.width && pos.y < self.height && pos.level < self.levels).then(|| {
                (usize::from(pos.level) * usize::from(self.height) + usize::from(pos.y))
                    * usize::from(self.width)
                    + usize::from(pos.x)
            })?;
        self.tiles.get(index)
    }

    /// The hero with this id, if the viewer sees it.
    pub fn hero(&self, id: HeroId) -> Option<&HeroView> {
        self.heroes
            .binary_search_by_key(&id, |h| h.id)
            .ok()
            .map(|index| &self.heroes[index])
    }
}

/// A typed object as a viewer sees it (ADR-0016 point 6): what it is and where, not what it holds;
/// since E08 T83b2b who owns it and what the original's hint shows of a mine, a weekly object and
/// a Shipyard (ADV-OWN-003). Not its index in the static map either: that would count the objects
/// before it, seen or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectView {
    /// Its object type (a random resource's drawn pile type).
    pub object_type: ObjectTypeId,
    /// The bottom right tile its masks are relative to.
    pub anchor: Pos,
    /// The tiles no hero enters.
    pub blocked: TileMask,
    /// The tiles a hero visits it from.
    pub visitable: TileMask,
    /// The tiles its picture is drawn on beyond those: where a special ground lies (ADV-GRD-001,
    /// E08 T20a2a).
    pub drawn: TileMask,
    /// What the viewer sees of a wandering monster (ADV-FOG-006, E08 T20a2a): none for every
    /// other object.
    pub monster: Option<MonsterView>,
    /// Its owner, for every viewer that sees it (ADV-OWN-003, E08 T83b2b: the original draws its
    /// flag in the owner's colour); none for a neutral object and for one that is not ownable.
    pub owner: Option<PlayerId>,
    /// A mine's production, its resource and its amount a day, for a viewer of its owner's team
    /// only (ADV-OWN-003; `mine_hint_text` 0x40D670), so an abandoned mine's drawn resource is
    /// hidden from every other viewer; none for every other viewer and object.
    pub production: Option<(ResourceId, u32)>,
    /// A mine's guards as the viewer sees them (ADV-OWN-003); since E08 T125a a creature bank's
    /// hint, without its army, to a viewer whose team holds its mark while guards stand on it
    /// (ADV-BNK-006; increment 13's design note §10: never its level, counts, upgrade, artifacts
    /// or reward); none for a mine without guards, for a bank not visited, looted or with none
    /// standing, and for every other object (a guarded pile's guards stay hidden, ADV-PIK-004).
    pub guards: Option<GuardsView>,
    /// A weekly object's visited mark, the viewer's own (ADV-OWN-003; survey `E08-economy.md`
    /// §9.4): set by a visit of its team's (a Garden's too, `ADV-QUIRK-35`) and kept through the
    /// weeks, so it says "visited once", never "emptied"; since E08 T125a a creature bank's, its
    /// team's mark (ADV-BNK-006: an attack kind's at its visit, a search kind's after the yes),
    /// never whether it is looted; false for every other object. Its contents never show.
    pub visited: bool,
    /// A Shipyard's boat tile, fixed when the game was built (ADV-SHY-001), for a viewer of its
    /// owner's team only (ADV-OWN-003, E08 decision 229): that team has explored every offset (the
    /// flag's reveal, an owned object's at the start), so the tile tells no other viewer which
    /// earlier offsets were land or taken; none for every other viewer, for a neutral Shipyard,
    /// for one without a tile and for every other object (a town's spot, E09 T18a, among them).
    pub boat_tile: Option<Pos>,
    /// The artifact it is (ADV-PIK-007; E24 L5, `MCL-STUB-1`): an artifact lying on the map, the
    /// one a random artifact became when the game was built among them, for every viewer that sees
    /// it, as the original draws it by its own picture; none for every other object, a find's, a
    /// chest's and a guarded reward's hidden artifact among them.
    pub artifact: Option<ArtifactTypeId>,
    /// The town it is (E09 T8c1, the town epic's design note §17; ADR-0028 point 3: observations
    /// name a town by its `TownId`), for every viewer that sees it: what the viewer sees of the
    /// town is the game's view of it under that id (`h3_game::TownView`), which a town only on
    /// the viewer's fringe has none of (TWN-VEW-001); none for every other object.
    pub town: Option<TownId>,
}

/// A mine's guards as a viewer sees them (ADV-OWN-003, E08 T83b2b): what the original's hint shows
/// every viewer (`mine_hint_text` 0x40D670 with `army_description_text` 0x40ABE0, as the map
/// client lane read them, E24 design §4.12), the word of their total count and their creature when
/// they are of one; their stacks only to the owner's team (ADR-0016 point 6). Since E08 T125a a
/// creature bank's hint too (ADV-BNK-006; increment 13's design note §10), as a mine's without the
/// army, to a viewer whose team visited it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardsView {
    /// Their creature when all their stacks are of one; none for several (the original's generic
    /// text), an upgraded stack beside its base creature's too.
    pub creature: Option<CreatureTypeId>,
    /// The word of their total count, every stack counted ([`crate::MonsterParams::count_word`]).
    pub count_word: u8,
    /// Their stacks by slot with their counts, for a viewer of the owner's team only: none for
    /// every other viewer, for a neutral mine's and for a creature bank's (E08 T125a).
    pub army: Option<Vec<ArmyStack>>,
}

/// An empty boat as a viewer sees it (ADV-FOG-008, E08 T72): where it lies, its type and its
/// facing, as the original draws it; never its owner or captain (an empty boat shows no flag,
/// `view_boat_piece` 0x410760), nor its index (that would count the boats before it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoatView {
    /// The tile it lies on.
    pub tile: Pos,
    /// Its type (appearance only).
    pub kind: u8,
    /// Its facing in the original's order of eight directions.
    pub facing: u8,
}

/// What a viewer sees of a wandering monster (ADV-FOG-006, E08 T20a2a; the original's hover text,
/// 0x44ADE0): its creature and the word of its count, never the count, its aggression, its flags
/// or its treasure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonsterView {
    /// The creature.
    pub creature: CreatureTypeId,
    /// The word of its count ([`crate::MonsterParams::count_word`]): 0 the first (the original's
    /// "few"), each next word from the next threshold of the monsters' parameters.
    pub count_word: u8,
}

/// What a viewer learned of an object by a visit of its own or, since E10 T3b2, of its team's
/// (ADV-VIS-006, E08 T62a), named by its type and anchor as [`ObjectView`] names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownObject {
    /// Its object type.
    pub object_type: ObjectTypeId,
    /// Its anchor.
    pub anchor: Pos,
    /// What the viewer knows of it.
    pub known: Known,
}

/// What a visit told its hero's owner of an object (ADV-VIS-006; survey `E08-rewards.md` §8.4,
/// increment 7's design note §13): what the build drew for it, or whether it is emptied, as the
/// original's right-click shows it to the visitor's team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Known {
    /// A Shrine's spell; none for one without a spell to give.
    Spell(Option<SpellId>),
    /// A Witch Hut's skill; none for one whose every skill is banned.
    Skill(Option<SkillId>),
    /// A gift's drawn price, by resource (the Tree of Knowledge's; empty: free).
    Price(Vec<(ResourceId, u32)>),
    /// A University's skills, in the draw's order.
    Skills(Vec<SkillId>),
    /// Whether a find or a Pyramid is emptied, as the viewer's team's own last visit left it (E24
    /// L5b): one that another team empties later stays not emptied here until the team's next
    /// visit, as the original's hint reads the visit's mark alone. Not whether it is now.
    Emptied(bool),
    /// That the viewer's team visited it, nothing more (E08 T115b; increment 12's design note
    /// §10: a Fountain of Fortune, whose value never shows, a Magic Spring, whose entrances' state
    /// never shows; as a weekly object's mark says "visited once"). Since E08 T124b2 a creature
    /// bank's team mark (increment 13's design note §10: its level, its reward and whether it is
    /// looted never show; the hint by the mark is T125a's).
    Visited,
    /// A Seer's Hut's seer, by its place among the names (ADV-QST-014; E24 L9b): the hut's own
    /// player's visit tells it (`seer_hut_hint` 0x5741B0 by the hut's visited bit), its quest held
    /// or not.
    Seer(u8),
}

/// One part of what a player learned of an object by its team's visit (ADV-VIS-006, E10 T3b2;
/// [`crate::AdventureEventKind::ObjectKnown`]): [`Known`] told part by part, so that an event
/// stays `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnownPart {
    /// [`Known::Spell`].
    Spell(Option<SpellId>),
    /// [`Known::Skill`].
    Skill(Option<SkillId>),
    /// An entry of [`Known::Price`], in the price's order; none for a free price (no entry).
    Price(Option<(ResourceId, u32)>),
    /// [`Known::Emptied`].
    Emptied(bool),
    /// [`Known::Visited`].
    Visited,
    /// [`Known::Seer`].
    Seer(u8),
    /// A skill of [`Known::Skills`], in the draw's order (E24 L5: told to the University's
    /// visitor's owner alone).
    Offered(SkillId),
}

/// What a viewer sees of a tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileView {
    /// Nothing: a tile neither explored nor on the fringe.
    Hidden,
    /// Its terrain, road and river, not what objects cover there: a tile of the fringe without
    /// `ADV-QUIRK-1` (ADV-FOG-005).
    Ground {
        /// The terrain.
        terrain: TerrainId,
        /// The road, if any.
        road: Option<RoadId>,
        /// The river, if any.
        river: Option<RiverId>,
    },
    /// The tile's terrain, road and river and what objects still on the map cover there: an
    /// explored tile (ADV-FOG-004), or a tile of the fringe under `ADV-QUIRK-1`.
    Seen(StaticTile),
}

/// A hero as a viewer sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroView {
    /// The hero.
    pub id: HeroId,
    /// The player owning it.
    pub owner: PlayerId,
    /// The tile it stands on.
    pub pos: Pos,
    /// Its boat's type when it is in a boat (ADV-FOG-006, E08 T72: public, the original draws the
    /// hero's flag on its boat); never the boat's index, owner or captain.
    pub boat: Option<u8>,
    /// The way it faces ([`AdventureState::facing`]; ADV-MOV-017, ADV-FOG-006: the original draws every
    /// hero in sight by it, so whoever sees the hero sees it).
    pub facing: u8,
    /// Its army and movement points, for its owner only (ADV-FOG-006).
    pub own: Option<OwnHeroView>,
}

/// What a player knows of its own hero beyond what every viewer sees.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnHeroView {
    /// Its army, by slot.
    pub army: Vec<ArmyStack>,
    /// The movement points it has left today.
    pub movement: u32,
    /// Its day's maximum (ADR-0016 point 3, E08 T72).
    pub max_movement: u32,
    /// Whether it can still move today (ADV-MOV-018; E24 M6 T9, the original's `hero_can_move`
    /// 0x4E5F30): its points cover the cheapest straight step from its own tile, whatever stands
    /// around it.
    pub can_move: bool,
    /// Its army's formation in battle (E08 T18b).
    pub formation: Formation,
    /// Its tactics flag (ADV-ARM-006, E08 T50).
    pub tactics: bool,
    /// The objects it holds the once-per-hero mark of (ADV-VIS-006, E08 T62a), by type and
    /// anchor in the map's order: each stood on a tile the hero explored, so nothing hidden shows.
    pub marks: Vec<(ObjectTypeId, Pos)>,
    /// Its battle bonuses with their once-marks and amounts (E08 T115a; increment 12's design
    /// note §12.7, ADR-0016 point 6: no longer in the details' view).
    pub bonuses: HeroBonuses,
    /// Its timed marks, the object types whose day's or week's mark it holds (E08 T115a).
    pub timed: Vec<ObjectTypeId>,
    /// Its day spells (ADV-SPL-002, E08 T142a; increment 15's design note §13: its owner's alone).
    pub spells: DaySpells,
    /// Its patrol (GAM-HER-007, E12 T40; E12's increment 4 design note §61): the map's, the same
    /// all game, its owner's alone (an ally sees none); it bounds no command.
    pub patrol: Option<Patrol>,
}

impl AdventureState {
    /// What `viewer` may know of the adventure map (ADV-FOG-004 to ADV-FOG-006): its sight's
    /// planes, built word by word from its explored grid, then each tile's view, the heroes and
    /// the typed objects it sees (a monster's creature and the word of its count, E08 T20a2a),
    /// the Cartographer types it bought (E08 T14b) and the keys it holds (T15a), and since E08 T72
    /// the empty boats it sees and every seen hero's boat's type (ADV-FOG-008). A viewer that is
    /// not a player of the game sees no tile, no hero, no object, no purchase, no key and no boat.
    /// An event is never among the objects, and its tile is no object's in the tile views
    /// (ADV-FOG-007, E08 T62b2). Since E08 T83b2a the objects added in play are among them as the
    /// static map's, after those, and cover their tiles in the tile views. Since E08 T83b2b each
    /// object shows its owner, a mine its production to its owner's team and its guards, a weekly
    /// object the viewer's mark and a Shipyard its boat tile (ADV-OWN-003); since E09 T8c1 a town
    /// its `TownId` ([`ObjectView::town`]); since E08 T115b the kind marks its team holds
    /// ([`AdventureObservation::kinds`], ADV-BON-009). `heroes` is the game's store of details
    /// (E24 M6 T9: whether an own hero can still move, ADV-MOV-018, reads its levels).
    // rule: ADV-FOG-004, ADV-FOG-005, ADV-FOG-006, ADV-FOG-007, ADV-FOG-008, ADV-OWN-003
    // rule: ADV-BON-009
    pub fn observe(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        viewer: PlayerId,
    ) -> AdventureObservation {
        let map = self.map();
        let (width, height, levels) = (map.width(), map.height(), map.levels());
        let sight = self
            .explored(viewer)
            .map_or_else(|| Sight::none(width, height, levels), Sight::of);
        let objects_on_fringe = core.quirks().is_enabled(FRINGE_SHOWS_OBJECTS);
        let mut observation = AdventureObservation {
            viewer,
            width,
            height,
            levels,
            stride: sight.stride,
            explored: sight.explored,
            fringe: sight.fringe,
            tiles: Vec::with_capacity(map.tiles().len()),
            heroes: Vec::new(),
            objects: Vec::new(),
            bought: self.bought(viewer).collect(),
            keys: self.keys(viewer),
            known: Vec::new(),
            boats: Vec::new(),
            kinds: self.kinds_known(viewer),
            garrison_heroes: Vec::new(),
        };
        let row_tiles = usize::from(width);
        let added = !self.added_objects().is_empty();
        for (row, tiles) in map.tiles().chunks_exact(row_tiles).enumerate() {
            let start = row * observation.stride;
            for (x, tile) in tiles.iter().enumerate() {
                let (word, bit) = (start + x / 64, x % 64);
                let at = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
                let pos = || {
                    let height = usize::from(height);
                    let level = u8::try_from(row / height).unwrap_or(u8::MAX);
                    Pos::new(at(x), at(row % height), level)
                };
                observation.tiles.push(tile_view(
                    observation.explored[word] >> bit & 1 == 1,
                    observation.fringe[word] >> bit & 1 == 1,
                    objects_on_fringe,
                    tile,
                    || self.live_tile(added, *tile, pos),
                ));
            }
        }
        // Where the viewer sees heroes, it sees empty boats (ADV-FOG-008): the original's boat is
        // an object of the map, drawn as the others.
        let sees_heroes =
            |pos| observation.is_explored(pos) || (objects_on_fringe && observation.is_fringe(pos));
        // In tile order (one empty boat a tile: the tile is a unique key).
        let boats: Vec<BoatView> = self
            .boats()
            .filter(|(_, boat)| !boat.aboard && !boat.gone && sees_heroes(boat.tile))
            .map(|(_, boat)| {
                let tile = boat.tile;
                ((tile.level, tile.y, tile.x), boat_view(boat))
            })
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect();
        let rules = (core, part, heroes);
        let seen = self
            .heroes()
            .iter()
            .filter(|hero| hero.owner == viewer || sees_heroes(hero.pos))
            .map(|hero| {
                let own = (hero.owner == viewer).then(|| self.own_view(rules, hero));
                self.hero_view(hero, own)
            })
            .collect();
        observation.heroes = seen;
        observation.boats = boats;
        observation.garrison_heroes = self
            .town_heroes()
            .iter()
            .filter(|(_, hero)| hero.owner == viewer)
            .map(|(town, hero)| GarrisonHeroView {
                town: *town,
                id: hero.id,
                own: self.own_view(rules, hero),
            })
            .collect();
        // A monster shows on the fringe in either profile (E08 decision 40): it guards the
        // explored tiles beside it, which its guard's effect on the viewer's moves would reveal.
        let sees = |pos, monster: bool| {
            observation.is_explored(pos)
                || ((objects_on_fringe || monster) && observation.is_fringe(pos))
        };
        // The added objects after the static map's, in map order (E08 T83b2a).
        let objects = self
            .observable()
            .filter(|&(_, object, _)| {
                object
                    .tiles(map)
                    .any(|pos| sees(pos, object.monster.is_some()))
            })
            .map(|(index, object, object_type)| {
                self.object_view(part, viewer, (index, object, object_type))
            })
            .collect();
        observation.objects = objects;
        observation.known = self.known_by(part, viewer);
        observation
    }

    /// A tile as it stands now, `tile` the static map's at `pos`: only a tile an object covered, or
    /// one an object added in play covers (E08 T83b2a) or lies on (a dug Hole, E09 T82), can
    /// differ from the static map's; `added` whether any object was added.
    fn live_tile(&self, added: bool, tile: StaticTile, pos: impl Fn() -> Pos) -> StaticTile {
        if tile.blocked || tile.visitable || (added && self.added_at(pos())) {
            self.live(pos(), tile)
        } else {
            tile
        }
    }

    /// The objects a viewer may see where it sees a tile they cover, by object index, the static
    /// map's then those added in play (E08 T83b2a), with their type: the typed ones still on the
    /// map, never an event (ADV-FOG-007, E08 T62b2).
    fn observable(&self) -> impl Iterator<Item = (usize, &MapObject, ObjectTypeId)> {
        self.map()
            .objects()
            .iter()
            .chain(self.added_objects())
            .enumerate()
            .filter(|&(index, object)| !self.is_removed(index) && object.event().is_none())
            .filter_map(|(index, object)| object.object_type.map(|ty| (index, object, ty)))
    }

    /// A viewer's view of `hero`, a hero it sees (ADV-FOG-006): its tile, owner and boat's type,
    /// and `own`, its army, movement points and marks ([`Self::own_view`]) if it is the viewer's
    /// own.
    fn hero_view(&self, hero: &HeroOnMap, own: Option<OwnHeroView>) -> HeroView {
        HeroView {
            id: hero.id,
            owner: hero.owner,
            pos: hero.pos,
            boat: self.boat_kind(hero),
            facing: self.facing(hero.id),
            own,
        }
    }

    /// The type of the boat `hero` is in, as every viewer sees it (ADV-FOG-006): none on land.
    fn boat_kind(&self, hero: &HeroOnMap) -> Option<u8> {
        hero.boat
            .and_then(|index| self.boat(usize::try_from(index).unwrap_or(usize::MAX)))
            .map(|boat| boat.kind)
    }

    /// Tells `newly`, the players that see the hero at `index` of the heroes on the map standing
    /// on `pos` and did not see it before, what every viewer sees of it (ADV-FOG-004,
    /// ADV-FOG-006; E24 M5 T11b, SRV-Q26 (c)): [`AdventureEventKind::HeroSighted`], with
    /// `hero_type` from the game's store of details and its boat's type when `aboard` (the hero
    /// stands in its boat on `pos`: not a landing's step). Its caller tells it only when `newly`
    /// holds a player, just before the event that brings the hero into their sight.
    // rule: ADV-FOG-004
    pub(crate) fn tell_sighted<S: Sink>(
        &self,
        (index, hero_type): (usize, Option<HeroTypeId>),
        (pos, aboard): (Pos, bool),
        newly: Viewers,
        sink: &mut S,
    ) {
        let hero = &self.heroes()[index];
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::HeroSighted {
                hero: hero.id,
                hero_type,
                owner: hero.owner,
                pos,
                boat: self.boat_kind(hero).filter(|_| aboard),
                facing: self.facing(hero.id),
            },
            seen_by: newly,
        });
    }

    /// Tells `newly`, if they hold a player, that the hero `hero` of the map came into their
    /// sight where it stands, with its type from the game's store of details `heroes`
    /// (ADV-FOG-004): the defender of a jump's battle ([`crate::BattleStart::newly`]), which the
    /// game tells before a battle decided at its start names it (GAM-BAT-018).
    // rule: ADV-FOG-004
    pub fn tell_seen<S: Sink>(
        &self,
        heroes: &[Arc<HeroDetails>],
        hero: HeroId,
        newly: Viewers,
        sink: &mut S,
    ) {
        let index = self.heroes().partition_point(|h| h.id < hero);
        if let Some(seen) = self.heroes().get(index).filter(|_| !newly.is_empty()) {
            let hero_type = details_of(heroes, hero).map(|details| details.hero_type);
            self.tell_sighted((index, hero_type), (seen.pos, true), newly, sink);
        }
    }

    /// Its owner's view of `hero` beyond what every viewer sees (ADV-FOG-006): its army, points,
    /// formation, flag, marks and, since E12 T40, its patrol (GAM-HER-007); since E09 T28a a
    /// garrison hero's too; since E24 M6 T9 whether it can still move (ADV-MOV-018).
    fn own_view(
        &self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        hero: &HeroOnMap,
    ) -> OwnHeroView {
        OwnHeroView {
            army: hero.army.clone(),
            movement: hero.movement,
            max_movement: hero.max_movement,
            can_move: self.can_move(rules, hero),
            formation: hero.formation,
            tactics: hero.tactics,
            marks: self.marks_of(hero.id),
            bonuses: self.visit_marks(hero.id).bonuses().clone(),
            timed: self.visit_marks(hero.id).timed().to_vec(),
            spells: self.day_spells(hero.id),
            patrol: self.patrol(hero.id),
        }
    }

    /// Whether `hero`, on the map or in a town's garrison, can still move today (ADV-MOV-018):
    /// [`can_move`] with its points left on its own tile as it stands now, in a boat when it is in
    /// one, by its levels from the game's store of details `heroes` with its day spells
    /// and its army.
    // rule: ADV-MOV-018
    pub(crate) fn can_move(
        &self,
        (core, part, heroes): (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        hero: &HeroOnMap,
    ) -> bool {
        let tile = self.live(hero.pos, self.map().at(hero.pos));
        let details = details_of(heroes, hero.id);
        can_move(
            (core, part),
            (&hero.army, details, self.day_spells(hero.id)),
            (hero.boat.is_some(), &tile),
            hero.movement,
        )
    }

    /// `viewer`'s view of the object at `index` of type `object_type`, an object it sees
    /// (ADV-OWN-003): a monster's creature and count's word, the owner, a mine's production and a
    /// Shipyard's boat tile to the owner's team, a mine's guards, the viewer's visited mark, the
    /// town it is; since E08 T125a a creature bank's mark and hint ([`Self::bank_view`]).
    // rule: ADV-OWN-003, ADV-BNK-006
    fn object_view(
        &self,
        part: &AdventureRuleset,
        viewer: PlayerId,
        (index, object, object_type): (usize, &MapObject, ObjectTypeId),
    ) -> ObjectView {
        let map = self.map();
        let owner = self.owner(index);
        let ours = owner.is_some_and(|owner| self.allied(owner, viewer));
        let bank = part
            .object_type(object_type)
            .is_some_and(|ty| ty.kind.bank().is_some());
        let (visited, guards) = if bank {
            self.bank_view(part, viewer, index)
        } else {
            (
                self.visited_by(index, viewer),
                self.guards_view(part, index, ours),
            )
        };
        ObjectView {
            object_type,
            anchor: object.anchor,
            blocked: object.blocked,
            visitable: object.visitable,
            drawn: object.drawn,
            monster: object.monster.as_ref().map(|monster| MonsterView {
                creature: monster.creature,
                count_word: part.params().monsters().map_or(0, |w| {
                    w.count_word(self.monster_count(index).unwrap_or(monster.count))
                }),
            }),
            owner,
            production: ours.then(|| self.production(part, index)).flatten(),
            guards,
            visited,
            // A town's spot is its Shipyard's (E09 T18a), not the object's.
            boat_tile: (ours && map.town_id(index).is_none())
                .then(|| object.resolved.boat_tile())
                .flatten(),
            // The map's placed one or a random one's draw (R-l5-1). rule: ADV-PIK-007
            artifact: (part.object_type(object_type))
                .filter(|ty| matches!(ty.kind, ObjectKind::Artifact { .. }))
                .and_then(|_| carried(object))
                .map(|item| item.artifact),
            town: map.town_id(index),
        }
    }

    /// What a viewer sees of the guards of the mine at object index `index` (ADV-OWN-003,
    /// [`GuardsView`]): the word of their total count, every stack counted, their creature when
    /// all stacks are of one, their stacks if the viewer is of the owner's team (`ours`); none for
    /// a mine without guards and for every other object.
    // rule: ADV-OWN-003
    pub(crate) fn guards_view(
        &self,
        part: &AdventureRuleset,
        index: usize,
        ours: bool,
    ) -> Option<GuardsView> {
        let army = self.mine_guards(part, index);
        let (creature, count_word) = guards_hint(part, &army)?;
        Some(GuardsView {
            creature,
            count_word,
            army: ours.then_some(army),
        })
    }

    /// The objects `hero` holds the once-per-hero mark of, by type and anchor in the map's order
    /// ([`OwnHeroView::marks`]); none without the visits' block. The static map's objects only: a
    /// monster, the only object added in play, takes no mark (E08 T85a's audit).
    fn marks_of(&self, hero: HeroId) -> Vec<(ObjectTypeId, Pos)> {
        let Some(visits) = self.visits() else {
            return Vec::new();
        };
        self.map()
            .objects()
            .iter()
            .enumerate()
            .filter(|&(index, _)| visits.is_marked(hero, index))
            .filter_map(|(_, object)| object.object_type.map(|ty| (ty, object.anchor)))
            .collect()
    }

    /// What `viewer` learned of the objects still on the map by its own visits and its allies'
    /// (ADV-VIS-006, [`AdventureObservation::known`]): a Shrine's spell, a Witch Hut's skill, a
    /// gift's drawn price, a University's skills, whether a find is emptied, that a bank was
    /// visited (E08 T124b2); none without the visits' block.
    /// The static map's objects only: a visit teaches nothing of a monster (E08 T85a's audit).
    // rule: ADV-VIS-006
    fn known_by(&self, part: &AdventureRuleset, viewer: PlayerId) -> Vec<KnownObject> {
        let seers = self.known_seers(viewer);
        if self.visits().is_none() {
            return seers.collect();
        }
        self.map()
            .objects()
            .iter()
            .enumerate()
            .filter(|&(index, _)| self.knows(viewer, index) && !self.is_removed(index))
            .filter_map(|(index, object)| {
                let typed = object
                    .object_type
                    .and_then(|id| part.object_type(id).map(|ty| (id, ty)));
                typed.map(|(object_type, ty)| KnownObject {
                    object_type,
                    anchor: object.anchor,
                    known: known_of(self, viewer, &ty.kind, (index, object)),
                })
            })
            .chain(seers)
            .collect()
    }
}

/// What `player`, which knows `object`, at `index`, of the kind `kind`, knows of it in `state`
/// (ADV-VIS-006): the observation's ([`AdventureState::known_by`]) and, part by part, the team's
/// event's (E10 T3b2, [`AdventureEventKind::ObjectKnown`]). A function of this module, not a method
/// of the state: the release build's codegen units place a method by the state's type, and the
/// walking search's loop moved by +2 to +10 % with this code there (`TRAPS.md`).
pub(crate) fn known_of(
    state: &AdventureState,
    player: PlayerId,
    kind: &ObjectKind,
    (index, object): (usize, &MapObject),
) -> Known {
    match (kind, &object.resolved) {
        (ObjectKind::Shrine { .. }, &Resolved::Spell(spell)) => Known::Spell(Some(spell)),
        (ObjectKind::Shrine { .. }, _) => Known::Spell(None),
        (ObjectKind::WitchHut { .. }, &Resolved::Skill(skill)) => Known::Skill(Some(skill)),
        (ObjectKind::WitchHut { .. }, _) => Known::Skill(None),
        (ObjectKind::Gift(gift), _) => Known::Price(state.gift_price(index, gift).clone()),
        (ObjectKind::University { .. }, resolved) => Known::Skills(resolved.skills().to_vec()),
        (
            ObjectKind::FountainOfFortune { .. } | ObjectKind::MagicSpring | ObjectKind::Bank(_),
            _,
        ) => Known::Visited,
        _ => Known::Emptied(state.saw_emptied(player, index)),
    }
}

/// The hint of the guards `army` every viewer that is shown them sees (`army_description_text`
/// 0x40ABE0, a mine's and a creature bank's alike; ADV-OWN-003, ADV-BNK-006): their creature when
/// all their stacks are of one (none for several, an upgraded stack beside its base creature's
/// too) and the word of their total count, every stack counted
/// ([`crate::MonsterParams::count_word`]); none for no guards.
pub(crate) fn guards_hint(
    part: &AdventureRuleset,
    army: &[ArmyStack],
) -> Option<(Option<CreatureTypeId>, u8)> {
    let creature = army.first()?.creature;
    let total = army
        .iter()
        .fold(0_u32, |total, stack| total.saturating_add(stack.count));
    let creature = army
        .iter()
        .all(|stack| stack.creature == creature)
        .then_some(creature);
    let word = part
        .params()
        .monsters()
        .map_or(0, |words| words.count_word(total));
    Some((creature, word))
}

/// What a viewer sees of a tile (ADV-FOG-004, ADV-FOG-005), `tile` the static map's there and
/// `live` the tile as it stands now: an explored tile whole, a tile of the fringe whole under
/// `ADV-QUIRK-1` (`objects_on_fringe`) and its ground without it, nothing of any other.
// rule: ADV-FOG-004, ADV-FOG-005
fn tile_view(
    explored: bool,
    fringe: bool,
    objects_on_fringe: bool,
    tile: &StaticTile,
    live: impl FnOnce() -> StaticTile,
) -> TileView {
    if explored || (fringe && objects_on_fringe) {
        TileView::Seen(live())
    } else if fringe {
        TileView::Ground {
            terrain: tile.terrain,
            road: tile.road,
            river: tile.river,
        }
    } else {
        TileView::Hidden
    }
}

/// An empty boat as every viewer that sees it sees it (ADV-FOG-008).
const fn boat_view(boat: &Boat) -> BoatView {
    BoatView {
        tile: boat.tile,
        kind: boat.kind,
        facing: boat.facing,
    }
}

impl AdventureEvent {
    /// The event as `viewer` may see it, or `None` if it is not among the players who see it
    /// (ADR-0016 point 6): a step is told whole, both its tiles, with which of them the viewer sees
    /// the hero on (`seen_from`, `seen_to`; E24 L6, MCL-Q44 (a): the original draws a hero stepping
    /// out of the fog and into it, `step_seen` 0x480000), and (E09 T31) a garrison move is told by name only to a viewer in its `named`, to any other as
    /// a hero leaving the map ([`AdventureEventKind::HeroRemoved`]) or coming into sight
    /// ([`AdventureEventKind::HeroStepped`] with no tile it came from). The projection's viewers
    /// are the viewer alone: who else sees an event tells which tiles other players have explored.
    pub fn project(&self, viewer: PlayerId) -> Option<Self> {
        let alone = Viewers::NONE.with(viewer);
        self.seen_by.contains(viewer).then(|| Self {
            kind: match self.kind {
                // F5 (MCL-Q39 (a)): the points left after the step to the hero's owner alone.
                AdventureEventKind::HeroStepped {
                    hero,
                    from,
                    to,
                    seen_from,
                    seen_to,
                    points,
                    owner,
                } => AdventureEventKind::HeroStepped {
                    hero,
                    from,
                    to,
                    seen_from: seen_from.intersection(alone),
                    seen_to: seen_to.intersection(alone),
                    points: points.filter(|_| owner.contains(viewer)),
                    owner: owner.intersection(alone),
                },
                // A jump by its two ends (ADV-FOG-004; E08 T105a1): unlike a step's, an end the viewer does
                // not see is left out, so no viewer learns a hidden exit (A-41 not reproduced).
                AdventureEventKind::HeroTeleported {
                    hero,
                    from,
                    to,
                    seen_from,
                    seen_to,
                } => AdventureEventKind::HeroTeleported {
                    hero,
                    from: from.filter(|_| seen_from.contains(viewer)),
                    to: to.filter(|_| seen_to.contains(viewer)),
                    seen_from: seen_from.intersection(alone),
                    seen_to: seen_to.intersection(alone),
                },
                // A summoned boat as a jump's two ends (ADV-FOG-008; E08 T143a): an end the viewer
                // does not see is left out, so no viewer learns where a hidden boat lay.
                // rule: ADV-SPL-010
                AdventureEventKind::BoatSummoned {
                    boat,
                    from,
                    to,
                    facing,
                    seen_from,
                    seen_to,
                } => AdventureEventKind::BoatSummoned {
                    boat,
                    from: from.filter(|_| seen_from.contains(viewer)),
                    to: to.filter(|_| seen_to.contains(viewer)),
                    facing,
                    seen_from: seen_from.intersection(alone),
                    seen_to: seen_to.intersection(alone),
                },
                // TWN-DIG-001 (E09 T82): whether the Grail was there to the hero's team alone.
                AdventureEventKind::Dug {
                    hero,
                    hole,
                    at,
                    found,
                    team,
                } => AdventureEventKind::Dug {
                    hero,
                    hole,
                    at,
                    found: found.filter(|_| team.contains(viewer)),
                    team: team.intersection(alone),
                },
                // A garrison move (E09 T31, TWN-ROW-002 to -004; `docs/06-security.md`, "Towns"):
                // by name to a viewer that sees the town's garrison hero, else as the original's
                // map shows it, a hero leaving the map or coming into sight on the entrance.
                AdventureEventKind::GarrisonEntered {
                    hero,
                    town,
                    pos,
                    named,
                } => {
                    if named.contains(viewer) {
                        AdventureEventKind::GarrisonEntered {
                            hero,
                            town,
                            pos,
                            named: alone,
                        }
                    } else {
                        AdventureEventKind::HeroRemoved { hero, pos }
                    }
                }
                AdventureEventKind::GarrisonLeft {
                    hero,
                    town,
                    pos,
                    named,
                } => {
                    if named.contains(viewer) {
                        AdventureEventKind::GarrisonLeft {
                            hero,
                            town,
                            pos,
                            named: alone,
                        }
                    } else {
                        AdventureEventKind::HeroStepped {
                            hero,
                            from: None,
                            to: Some(pos),
                            seen_from: Viewers::NONE,
                            seen_to: alone,
                            points: None,
                            owner: Viewers::NONE,
                        }
                    }
                }
                AdventureEventKind::ObjectRemoved { .. }
                | AdventureEventKind::TilesRevealed { .. }
                | AdventureEventKind::TilesHidden { .. }
                | AdventureEventKind::KeyGained { .. }
                | AdventureEventKind::MovementChanged { .. }
                | AdventureEventKind::DaySpellsChanged { .. }
                | AdventureEventKind::BonusChanged { .. }
                | AdventureEventKind::OnceMarkChanged { .. }
                | AdventureEventKind::TimedMarkChanged { .. }
                | AdventureEventKind::HeroRemoved { .. }
                // E24 M5 T11b: told to the viewers that newly see the hero, what each sees.
                | AdventureEventKind::HeroSighted { .. }
                // E24 M8 T10: told to the viewers that see the hero, whose picture shows it.
                | AdventureEventKind::HeroTurned { .. }
                | AdventureEventKind::CreaturesJoined { .. }
                | AdventureEventKind::EventFired { .. }
                | AdventureEventKind::MonsterChanged { .. }
                | AdventureEventKind::Boarded { .. }
                | AdventureEventKind::Landed { .. }
                | AdventureEventKind::MessageRead { .. }
                | AdventureEventKind::QuestShown { .. }
                | AdventureEventKind::QuestCompleted { .. }
                | AdventureEventKind::BoatRemoved { .. }
                | AdventureEventKind::ObjectFlagged { .. }
                | AdventureEventKind::ObjectFreed { .. }
                | AdventureEventKind::TownCaptured { .. }
                | AdventureEventKind::GuardsChanged { .. }
                | AdventureEventKind::ObjectMarked { .. }
                | AdventureEventKind::ObjectEmpty { .. }
                | AdventureEventKind::ShipyardBlocked { .. }
                | AdventureEventKind::BoatBuilt { .. }
                | AdventureEventKind::MonsterAdded { .. }
                | AdventureEventKind::NoneToRecruit { .. }
                | AdventureEventKind::JoinRefused { .. }
                | AdventureEventKind::LeadsNowhere { .. }
                | AdventureEventKind::WhirlpoolLoss { .. }
                | AdventureEventKind::NothingGained { .. }
                | AdventureEventKind::SirensLoss { .. }
                | AdventureEventKind::CreaturesUpgraded { .. }
                | AdventureEventKind::KindKnown { .. }
                | AdventureEventKind::ObeliskVisited { .. }
                | AdventureEventKind::ObjectKnown { .. }
                | AdventureEventKind::HeroMarked { .. }
                | AdventureEventKind::ObjectOwned { .. }
                | AdventureEventKind::BoatCreated { .. }
                | AdventureEventKind::BoatScuttled { .. }
                | AdventureEventKind::WorldViewed { .. } => self.kind,
            },
            seen_by: alone,
        })
    }
}

#[cfg(test)]
mod tests;
