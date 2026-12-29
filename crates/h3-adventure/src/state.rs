//! The adventure state (ADR-0016, E08 T5a): the static map, one block behind an `Arc` that every
//! fork shares and nothing writes after setup (since T12b with the objects' random contents drawn
//! when it is built), the small hot parts in plain arrays (the heroes on the map with their
//! armies), each player's explored tiles as a persistent grid (T8a, on T5b's [`BitGrid`]) and the
//! objects that left the map with the tiles they freed (`occupancy.rs`, T12b); what a player sees
//! of it is the observation's (`observe.rs`, T8b1). Nothing sees the sharing: equality, `Clone`, `Debug` and the canonical hash
//! see content only (ADR-0016 point 2).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_content::{
    ArtifactTypeId, ContentKey, CreatureFlag, CreatureTypeId, FRINGE_SHOWS_OBJECTS, FactionId,
    Formation, RADIUS_WAITS_FOR_A_STEP, ResourceId, Ruleset, TerrainId,
};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::{HeroDetails, TerrainShares};
use h3_kernel::hash::hash_of;
use h3_kernel::{CanonicalHash, Rng, StateHasher};

use crate::ADVENTURE_STATE_HASH_VERSION;
use crate::command::{
    AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind, AdventureOutcome,
    AltarVisit, BattleStart, Combatant, Defender, HillFortVisit, MarketPlace, MarketVisit, Meeting,
    NothingWhy, Offer, OfferKind, PrisonVisit, ServiceVisit, Sink, Viewers,
};
use crate::fog::{on_fringe, reveal};
use crate::movement::{
    DIRECTIONS, Pricing, day_maximum, day_movement, details_of, direction, hero_radius,
};
use crate::persistent::{BitGrid, Table};
use crate::ruleset::{
    AdventureRuleset, Effect, MAX_GAIN, MAX_MONSTER_COUNT, MAX_PICKUP_AMOUNT, MAX_PLAYERS,
    MarkLifetime, ObjectKind, ObjectType, ObjectTypeId, Passage, Pickup, RiverId, RoadId, Visit,
    Weekday,
};
use crate::setup::{
    AdventureSetup, ArmyError, Bans, EventSetup, Guards, HeroSetup, Holds, MapSetup, MonsterSetup,
    ObjectSetup, Pos, PrisonerSetup, Scenery, Seat, SetupError, StandError, TileMask, TileSetup,
};
use crate::town::{Merchants, TavernVisit, TownHeroes, TownReveal};

/// How far around a battle's tile the battlefield picture's variant counts the scenery, in tiles
/// along each axis (GAM-BAT-011, E08 T54; the original's 0x41ADB0: x − 3 to x + 3, y − 3 to y + 3).
pub const BACKGROUND_RADIUS: u16 = 3;

/// The mark of a [`StaticMap`] team entry past the players (E10 T3a): `NO_TEAM | index`, allied
/// with nobody but itself and the team of no explored layer.
const NO_TEAM: u8 = 0x80;

/// Every team entry past the players: what the static map holds until the state's build sets the
/// players' teams.
const NO_TEAMS: [u8; MAX_PLAYERS as usize] = {
    let mut teams = [NO_TEAM; MAX_PLAYERS as usize];
    let mut index = 0;
    while index < MAX_PLAYERS {
        teams[index as usize] |= index;
        index += 1;
    }
    teams
};

/// The seats' teams by player id, checked dense (GAM-TEM-001, E10 T3a; E10 design note §1): each
/// below the number of seats and every team below the highest one used held by a seat, else
/// [`SetupError::Team`] with the first team out of range or missing; the entries past the seats
/// `NO_TEAM | index`. With the number of teams, one explored layer each (GAM-TEM-002).
fn teams_of(seats: &[Seat]) -> Result<([u8; MAX_PLAYERS as usize], u8), SetupError> {
    let mut teams = NO_TEAMS;
    for (entry, seat) in teams.iter_mut().zip(seats) {
        if usize::from(seat.team) >= seats.len() {
            return Err(SetupError::Team(seat.team));
        }
        *entry = seat.team;
    }
    let count = seats.iter().map(|seat| seat.team + 1).max().unwrap_or(0);
    match (0..count).find(|&team| !seats.iter().any(|seat| seat.team == team)) {
        Some(team) => Err(SetupError::Team(team)),
        None => Ok((teams, count)),
    }
}

/// A tile of the static map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticTile {
    /// The terrain.
    pub terrain: TerrainId,
    /// The road, if any.
    pub road: Option<RoadId>,
    /// The river, if any.
    pub river: Option<RiverId>,
    /// An object's blocked tile (ADV-OBJ-001).
    pub blocked: bool,
    /// An object's visitable tile (ADV-OBJ-001).
    pub visitable: bool,
    /// The tile's top ground takes the native price away (Cursed Ground; ADV-MOV-004, E08 T40):
    /// a step from it, or the drop after a step onto it, prices its terrain for every army.
    pub no_native: bool,
    /// The tile's top ground is a ground of the sea (Favorable Winds; ADV-SEA-004, E08 T72): a
    /// boat's step from it costs the part's `sea_ground` share (T73).
    pub winds: bool,
    /// A hole lies on the tile (E08 T72): no landing onto it (ADV-SEA-003, T73).
    pub hole: bool,
}

impl StaticTile {
    /// What [`StaticMap::at`] gives for a tile off the map: no terrain the rules know, blocked.
    const OUTSIDE: Self = Self {
        terrain: TerrainId::from_raw(u16::MAX),
        road: None,
        river: None,
        blocked: true,
        visitable: false,
        no_native: false,
        winds: false,
        hole: false,
    };

    /// What a flight assumes of a tile its owner has not explored under `ADV-QUIRK-15` off (the
    /// compromise, [`Fog::Assumed`]; increment 15's design note §11.1, E08 T142b): a blocked
    /// tile of no terrain the rules know, without a road or a ground, so that its price reads
    /// nothing hidden: a step from it costs the hero's fly price (ADV-MOV-009, as from a tile an
    /// object blocks), a step onto it the source's without a road, and the drop after it is the
    /// fly price's (ADV-MOV-006).
    pub(crate) const HIDDEN: Self = Self::OUTSIDE;
}

mod altar;
mod banks;
mod boat_spells;
mod boats;
mod bonuses;
mod calendar;
mod channels;
mod computer;
mod door;
mod draws;
mod dwellings;
mod economy;
mod events;
mod facings;
mod factory;
mod flags;
mod freed;
mod garrisons;
mod hill_fort;
mod holds;
mod information;
mod jumps;
mod manage;
mod markets;
mod mines;
mod monsters;
mod obelisks;
mod occupancy;
mod passage;
mod patrols;
mod piles;
mod pool;
mod portal;
mod prisons;
mod quest_log;
mod quest_words;
mod quests;
mod records;
mod revisits;
mod rewards;
mod sanctuaries;
mod shipyards;
mod spells;
mod taught;
mod tile_glance;
mod visitables;
mod visits;
mod walk;
mod weekly;
mod world;
mod world_view;

pub use altar::{AltarArtifact, AltarOffers, AltarStack, Sacrifice, Sacrificed};
pub use boats::Boat;
use boats::Boats;
pub(crate) use bonuses::{HeldMarks, marks_in};
pub use bonuses::{HeroBonuses, VisitMarks};
pub use channels::{Channels, GateEntry, WhirlpoolTile};
pub use draws::Resolved;
use dwellings::{Camp, DwellingWeek};
pub use dwellings::{HirePurchase, hire_price};
pub use economy::Weekly;
pub use facings::HERO_FACING;
use flags::Flags;
pub use hill_fort::{HillFortRow, HillFortUpgrade};
pub use markets::{
    ArtifactSale, ArtifactSaleOffer, MarketOffers, MarketPurchase, MarketWindow, Sale, SaleOffer,
    StockEntry, TradeOffer,
};
pub use monsters::{GlanceAnswer, MonsterGlance};
pub(crate) use monsters::{Room, join_at, room};
pub(crate) use occupancy::{Added, Occupancy};
pub(crate) use passage::{Entry, Fog, Mode, Node, Side};
pub(crate) use pool::{ArtifactMarks, ArtifactPool};
pub use quest_log::{MissionView, QuestLogEntry};
pub use quest_words::{QUEST_VARIANTS, QuestWords, SEER_NAMES};
pub use quests::{QuestRecord, QuestState, QuestVisitor};
pub(crate) use rewards::carried;
pub use spells::{Cast, CastError, CastFailure, DaySpells};
pub(crate) use spells::{DaySpellBook, spells_in};
pub use tile_glance::{GuardKind, TileGlance};
pub use visits::Visits;
pub use walk::{MovePoints, WalkPlan};
pub(crate) use walk::{Plan, PlanEnd};
pub use world::WorldShown;
pub use world_view::{FlatObject, SightKind, WorldGround, WorldMark, WorldSight, WorldView};

/// An object of the static map: its position, footprint, type and contents (ADR-0016 point 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapObject {
    /// The bottom right tile its masks are relative to.
    pub anchor: Pos,
    /// The tiles no hero enters.
    pub blocked: TileMask,
    /// The tiles a hero visits it from.
    pub visitable: TileMask,
    /// Its object type; none for a blocker. A random resource's is the pile type drawn when the
    /// game was built (ADV-PIK-002).
    pub object_type: Option<ObjectTypeId>,
    /// What a pickup gives, drawn when the game was built (ADV-PIK-001, ADV-PIK-003): each
    /// resource with its amount, the type's multiplier applied; since E08 T61b a chest's gold
    /// (ADV-PIK-005) and a find's resources (ADV-PIK-009 to -012: the Wagon's beside its
    /// artifact too); empty for every other kind.
    pub contents: Vec<(ResourceId, u32)>,
    /// The tiles its picture is drawn on beyond its blocked and visitable ones: a special
    /// ground's (ADV-GRD-001, E08 T20a2a); empty for every other object.
    pub drawn: TileMask,
    /// A wandering monster's data with what the build drew (ADV-MON-001 to ADV-MON-004, E08
    /// T20a2a); none for every other object.
    pub monster: Option<Monster>,
    /// A guarded pile's guards as the map gives them, their stacks in slot order (ADV-PIK-004,
    /// E08 T21a); since E08 T124b1 a creature bank's as the build drew them (ADV-BNK-002: split and
    /// upgraded, [`Resolved::Bank`] beside them); none for every other object. A battle they
    /// survive leaves their stacks in the state, not here.
    pub guards: Option<Guards>,
    /// What it is among a battle's surroundings (GAM-BAT-011, E08 T54).
    pub scenery: Scenery,
    /// The original's class of it as the setup gives it ([`ObjectSetup::class`]), a drawn random
    /// dwelling's by its draw. Not in the state's hash: no rule of the game reads it, only the
    /// computer player's Grail target (CPU-STA-009).
    pub class: u16,
    /// What the map put in it (E08 T61a; [`Holds`]).
    pub holds: Holds,
    /// What the build drew for it beside what the map put in it (E08 T61b; [`Resolved`]).
    pub resolved: Resolved,
}

/// A wandering monster of the static map (ADV-MON-001, E08 T20a2a): the map's data with what the
/// build drew. A battle it survives leaves its count in the state, not here (E08 T20b).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monster {
    /// The creature: the map's, or a random monster's drawn one (ADV-MON-003).
    pub creature: CreatureTypeId,
    /// The count: the map's, or drawn from the creature's adventure-map range (ADV-MON-004).
    pub count: u32,
    /// The aggression, drawn by the disposition (ADV-MON-002).
    pub aggression: i8,
    /// It never flees.
    pub never_flees: bool,
    /// It does not grow.
    pub no_growth: bool,
    /// What the player that beats it or that it joins gains.
    pub treasure: Vec<(ResourceId, u32)>,
    /// The artifact its treasure holds for the hero that beats it or that it joins (ADV-MON-011,
    /// E08 T61a).
    pub artifact: Option<ArtifactTypeId>,
}

impl MapObject {
    /// The event it is, if it is one (ADV-OBJ-007, E08 T62b2: the setup gives every event, and
    /// only an event, [`Holds::Event`]): never visited from its tile, never observed.
    pub fn event(&self) -> Option<&EventSetup> {
        match &self.holds {
            Holds::Event(event) => Some(event),
            _ => None,
        }
    }

    /// `pos` as `(column, row)` left of and above the anchor, if it is on the anchor's level and
    /// in the block of its masks.
    fn offset_of(&self, pos: Pos) -> Option<(u8, u8)> {
        let column = self.anchor.x.checked_sub(pos.x).map(u8::try_from);
        let row = self.anchor.y.checked_sub(pos.y).map(u8::try_from);
        match (column, row) {
            (Some(Ok(column)), Some(Ok(row))) if self.anchor.level == pos.level => {
                Some((column, row))
            }
            _ => None,
        }
    }

    /// Whether the object blocks `pos`, and whether it is visited from `pos`: neither for an
    /// event, which lies on its tile apart from both (ADV-OBJ-007, E08 T62b2; the original's
    /// placement clears both bits of its tile, 0x505C78, whatever its template's masks say).
    pub fn covers(&self, pos: Pos) -> (bool, bool) {
        if self.event().is_some() {
            return (false, false);
        }
        self.offset_of(pos).map_or((false, false), |(column, row)| {
            (
                self.blocked.contains(column, row),
                self.visitable.contains(column, row),
            )
        })
    }

    /// Whether its picture is drawn on `pos` beyond its blocked and visitable tiles: a special
    /// ground lies on `pos` (ADV-GRD-001, E08 T20a2a).
    pub fn lies_on(&self, pos: Pos) -> bool {
        self.offset_of(pos)
            .is_some_and(|(column, row)| self.drawn.contains(column, row))
    }

    /// Its entrance: the first tile of `map` it is visited from, in [`Self::tiles`]' order (E08
    /// T83b1: an ownable object's, whose reveal and boat tile start there); none for an object
    /// visited from no tile of the map.
    pub fn entrance(&self, map: &StaticMap) -> Option<Pos> {
        self.tiles(map).find(|&pos| self.covers(pos).1)
    }

    /// The tiles of `map` it covers: its blocked, visitable and drawn tiles, row by row (a tile
    /// in several masks once).
    pub fn tiles<'a>(&self, map: &'a StaticMap) -> impl Iterator<Item = Pos> + use<'a> {
        let anchor = self.anchor;
        TileMask::from_bits(self.blocked.bits() | self.visitable.bits() | self.drawn.bits())
            .offsets()
            .filter_map(move |(column, row)| map.offset_pos(anchor, column, row))
    }
}

/// What an object lying on a tile marks there ([`StaticMap::mark_grounds`]).
#[derive(Clone, Copy)]
enum Mark {
    /// A ground on top: whether it takes the native price away, whether it is the sea's.
    Top {
        /// [`StaticTile::no_native`].
        no_native: bool,
        /// [`StaticTile::winds`].
        winds: bool,
    },
    /// A hole.
    Hole,
}

/// What never changes after setup: dimensions, terrain, roads and rivers per tile, the objects
/// and the tiles they cover (ADR-0016 point 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaticMap {
    width: u16,
    height: u16,
    levels: u8,
    tiles: Vec<StaticTile>,
    objects: Vec<MapObject>,
    /// The objects visited from each visitable tile, by tile index, in map order (E08 T13b):
    /// what a visit's step looks up. Follows from the objects, so the hash leaves it out.
    visits: BTreeMap<usize, Vec<usize>>,
    /// A bit per tile index: whether a typed object is visited from the tile, so a blocker's
    /// visitable tile, the common case, is turned down without a lookup in [`Self::visits`]
    /// (`bench-check`, E08 T13b). Follows from the objects too.
    typed_visits: Vec<u64>,
    /// The events lying on each tile, by tile index, in map order (ADV-OBJ-007, E08 T62b2; design
    /// §12): an event's template's visitable tile, kept apart from the tiles objects are visited
    /// from, so the movement, the reachable tiles, the occupancy and the views see nothing of it
    /// (the original's placement clears the tile's visitable bit, 0x505C78). Follows from the
    /// objects, so the hash leaves it out.
    events: BTreeMap<usize, Vec<usize>>,
    /// A bit per tile index: whether an event lies on the tile, so a step tests it without a
    /// lookup in [`Self::events`] (`bench-check`). Follows from the objects too.
    event_tiles: Vec<u64>,
    /// A bit per tile index: land on the coast (the map's flag, [`crate::TileSetup::coast`]; E08
    /// T19a), which only a battle's ground reads, so the tiles the hot paths copy stay small
    /// (`bench-check`).
    coast: Vec<u64>,
    /// A bit per tile index: a monster's visitable tile lies within one step on its level, so a
    /// monster may guard the tile (ADV-MON-005, E08 T20a2b); a tile without the bit is guarded by
    /// none, which a move's step and the reachable-tiles query test first (`bench-check`).
    /// Follows from the objects too.
    near_monsters: Vec<u64>,
    /// Whether any object is a monster ([`Self::any_monster`]). Follows from the objects too.
    any_monster: bool,
    /// Whether any object is a Sanctuary ([`Self::any_sanctuary`]; E12 T8a). Follows from the
    /// objects too.
    any_sanctuary: bool,
    /// The map's terrain shares (ADV-MAP-002, E08 T29, T38b), counted once from the tiles, the
    /// objects placed on them and the part's costs: they follow from those, so the hash leaves
    /// them out.
    shares: TerrainShares,
    /// The ownable objects' indices, in object order (E08 T83b1; increment 9's design note §6): a
    /// mine, an abandoned mine, a Lighthouse, a Shipyard ([`ObjectKind::ownable`]; since E08 T93a
    /// the dwellings, since E09 T8a1 the towns); the state's owners are by their place here.
    /// Follows from the objects, so the hash leaves it out.
    ownables: Vec<usize>,
    /// The towns' indices, in object order (E09 T8a1, the town epic's design note §8: every object
    /// of kind [`ObjectKind::Town`]); a town's `TownId` is its place here, so no object stores
    /// its id. Follows from the objects, so the hash leaves it out.
    towns: Vec<usize>,
    /// The numbered Obelisks' indices by their number (E09 T80a; TWN-OBL-001, the town epic's
    /// design note §146): the first of the part's `obelisks` by their entrances, level, row, then
    /// column (`obelisks.rs`). Follows from the objects, so the hash leaves it out.
    obelisks: Vec<usize>,
    /// The numbered Obelisks a player's world does not keep (E31 T6e4b2: the puzzle's n is
    /// public, TWN-VEW-007), counted after the kept ones' numbers; 0 in a game. The world's own,
    /// set from the game it was built from, so the hash leaves it out.
    unseen_obelisks: u8,
    /// The towns' entrances by `TownId` (E09 T28a: the rows' and the visitor's lookups, computed
    /// once from each town's template, `bench-check`'s legal-towns-36): the first tile each is
    /// visited from ([`MapObject::entrance`]), none for a town visited from no tile of the map.
    /// Follows from the objects.
    town_entrances: Vec<Option<Pos>>,
    /// The weekly objects' indices, in object order (E08 T83b1): a Windmill, a Water Wheel, a
    /// Mystical Garden ([`ObjectKind::weekly`]); the state's weekly contents are by their place
    /// here. Follows from the objects too.
    weeklies: Vec<usize>,
    /// The dwellings' indices, in object order (E08 T94a; increment 10's design note §5): placed
    /// and resolved alike ([`ObjectKind::Dwelling`]), the dwelling index. Follows from the objects.
    dwellings: Vec<usize>,
    /// Each dwelling's week as it begins, by dwelling index (E08 T94b; increment 10's design note
    /// §6, [`dwellings::full_week`]): its creatures' growths and its kind's full guards, what the
    /// state's dwellings stand at while their week's block is none, and what the hash reads then.
    /// Follows from the objects and the rules, so the static map's hash leaves it out.
    full_weeks: Vec<DwellingWeek>,
    /// The Refugee Camps' indices, in object order (E08 T94a; increment 10's design note §5:
    /// [`ObjectKind::RefugeeCamp`]), the camp index. Follows from the objects.
    camps: Vec<usize>,
    /// The quest objects' indices, in object order (ADV-QST-001; E12 T14a, E12's increment 2
    /// design note §18: every Seer's Hut and Quest Guard, with a quest or none); the state's
    /// quests are by their place here. Follows from the objects.
    quests: Vec<usize>,
    /// What each quest object speaks with, by its place among them (ADV-QST-014, E24 L9;
    /// `quest_words.rs`): drawn by the new game after every other setup draw
    /// ([`AdventureState::draw_quest_words`]), empty before it. Set after the build, so the content
    /// hash leaves it out and the state hash writes it.
    quest_words: Vec<QuestWords>,
    /// The Fountains of Fortune's indices, in object order (E08 T115b; increment 12's design note
    /// §5: [`ObjectKind::FountainOfFortune`]); the state's fortunes are by their place here.
    /// Follows from the objects.
    fountains: Vec<usize>,
    /// The water tiles a creature bank of a `coast` kind is visited from (E08 T125a; increment
    /// 13's design note §9: the Shipwreck's, which a walker, a water walker and a flyer visit from
    /// the coast), in object order: the walking search looks at these water tiles, as at an empty
    /// boat's, only in a window holding one (`bench-check`). Follows from the objects.
    coast_entrances: Vec<Pos>,
    /// Each camp's kind's levels, by camp index (E08 T94b): what its draws read
    /// ([`dwellings::draw_camp`]). Follows from the objects.
    camp_levels: Vec<[u8; 2]>,
    /// The teleporters' channels and the gates' pairs (E08 T104; ADV-TEL-002, increment 11's
    /// design note §5), built without a draw after every type is final; empty without
    /// teleporters. Follows from the objects, so the hash leaves it out.
    channels: Channels,
    /// Each player's team by player id (GAM-TEM-001, E10 T3a; E10 design note §2): static and
    /// shared by forks. Set by the state's build from its seats, not by the map's: the content
    /// hash leaves it out and the state hash writes it (v31). The entries past the players hold
    /// `NO_TEAM | index`, allied with nobody but themselves.
    teams: [u8; MAX_PLAYERS as usize],
    /// Each player's kind by player id (GAM-SET-005, ADV-MOV-014; E31 T5h): static and shared by
    /// forks, as the teams. Set from the seats at the build (a human's [`crate::HUMAN_KIND`], a
    /// computer's 0), then by the game's draw ([`AdventureState::set_kind`]): the content hash
    /// leaves it out and the state hash writes it (v35). The entries past the players 0.
    kinds: [u8; MAX_PLAYERS as usize],
    /// The placed heroes' and the prisoners' patrols by hero id, sorted (GAM-HER-007, E12 T40;
    /// E12's increment 4 design note §61; `patrols.rs`): static and shared by forks, since nothing
    /// in a game changes one. In the content hash only when there is one.
    patrols: patrols::Patrols,
    /// The Grail's place (TWN-GRL-001; E09 T80b, the town epic's design note §148): the tile it
    /// lies under, drawn by the new game after every other setup draw (`town`'s `grail.rs`,
    /// [`AdventureState::place_grail`]); none without a Grail. Never in a view (decision 284).
    /// Set after the build, so the content hash leaves it out and the state hash writes it (v33).
    pub(crate) grail: Option<Pos>,
    /// The content hash the build computed, or none: a player's world's, which nobody hashes in
    /// play, is computed for who asks ([`Self::content_hash`]). So a world's map never equals a
    /// game's, whatever they hold.
    hash: Option<u64>,
}

/// The static tiles of a setup's tiles, no object on them yet, and the coast bits, 64 tiles a
/// word: each tile's terrain, road and river known, or the first refused. The build's walk over
/// every tile of the map, kept out of [`StaticMap::new`] so that what that function holds does not
/// spill its registers, and in passes, so that neither list grows by a push (E12 T40, measured on
/// the banks XL map's build).
#[inline(never)]
fn static_tiles(
    core: &Ruleset,
    part: &AdventureRuleset,
    setup: &[TileSetup],
) -> Result<(Vec<StaticTile>, Vec<u64>), SetupError> {
    let terrains = core.terrains().len();
    for (index, tile) in setup.iter().enumerate() {
        if usize::from(tile.terrain.raw()) >= terrains {
            return Err(SetupError::UnknownTerrain(index));
        }
        if tile.road.is_some_and(|road| part.road(road).is_none()) {
            return Err(SetupError::UnknownRoad(index));
        }
        if tile.river.is_some_and(|river| part.river(river).is_none()) {
            return Err(SetupError::UnknownRiver(index));
        }
    }
    let tiles = (setup.iter())
        .map(|tile| StaticTile {
            terrain: tile.terrain,
            road: tile.road,
            river: tile.river,
            blocked: false,
            visitable: false,
            no_native: false,
            winds: false,
            hole: false,
        })
        .collect();
    // The word's first tile its lowest bit.
    let coast = (setup.chunks(64))
        .map(|word| (word.iter().rev()).fold(0, |bits, tile| (bits << 1) | u64::from(tile.coast)))
        .collect();
    Ok((tiles, coast))
}

impl StaticMap {
    /// Builds the static map from its setup, checking the dimensions, the tiles and the objects
    /// (level, type, amount, their number), then draws the objects' random contents from `draws`
    /// under the scenario's `bans`. Since E08 T94a each random dwelling first draws the dwelling it
    /// becomes as it is placed, in object order ([`dwellings::resolve`], ADV-DWL-005; increment
    /// 10's design note §5); since E09 T11 one tied to a town takes its town's faction of
    /// `town_factions` (by `TownId`: [`SetupError::Holds`] for a town past them or a faction
    /// without a table, [`SetupError::TownFactions`] for a number other than the towns'). Since
    /// E08 T141a each Prison holds its prisoner of `prisoners` ([`Self::hold_prisoners`]). Since
    /// E09 T57 with the random artifacts' marks the draws left (TWN-STK-001, the merchants'). Since
    /// E12 T40 the patrols of the setup's `heroes` and prisoners (GAM-HER-007).
    fn new(
        core: &Ruleset,
        part: &AdventureRuleset,
        setup: &MapSetup,
        (bans, town_factions, heroes, prisoners): (
            &Bans,
            &[FactionId],
            &[HeroSetup],
            &[PrisonerSetup],
        ),
        draws: &mut Rng,
    ) -> Result<(Self, ArtifactMarks), SetupError> {
        let params = part.params();
        let in_bounds = |n: u16| (1..=params.max_map_size()).contains(&n);
        if !(in_bounds(setup.width)
            && in_bounds(setup.height)
            && (1..=params.max_levels()).contains(&setup.levels))
        {
            return Err(SetupError::MapSize {
                width: setup.width,
                height: setup.height,
                levels: setup.levels,
            });
        }
        let expected = usize::from(setup.width)
            .checked_mul(usize::from(setup.height))
            .and_then(|n| n.checked_mul(usize::from(setup.levels)));
        if expected != Some(setup.tiles.len()) {
            return Err(SetupError::TileCount(setup.tiles.len()));
        }
        let mut map = Self::bare(
            (setup.width, setup.height, setup.levels),
            static_tiles(core, part, &setup.tiles)?,
            setup.objects.len(),
        );
        if u16::try_from(setup.objects.len().div_ceil(Occupancy::ROW)).is_err() {
            return Err(SetupError::Objects(setup.objects.len()));
        }
        // What a player sees and is told names a typed object by its type and anchor, never by
        // its index (ADR-0016 point 6), and an offer names its object so: two typed objects of
        // one type on one anchor would share that name (the review of E08 T15: accepting one
        // guard's passage could remove the other). The 160 shipped maps have none (T15a, T21b) but
        // special grounds, which nothing names (never visited, offered or removed): 5 maps stack
        // two of one type on one anchor (E08 T20a2a), so grounds are left out of the check.
        // Each name with the first object that takes it (a random dwelling may take one twice).
        // Since E08 T113b (decision 322, the server lane's question) a ground, a ground of the sea
        // or a hole on the anchor of an earlier one of its type differs from it only in the tiles
        // it lies on (the shipped maps' nine such pairs: two pictures of one type), so that
        // whatever might name it one day finds the two alike.
        let mut named = BTreeMap::new();
        let mut grounds = BTreeMap::new();
        for (index, object) in setup.objects.iter().enumerate() {
            if object.anchor.level >= map.levels {
                return Err(SetupError::ObjectLevel(index));
            }
            let ty = object
                .object_type
                .map(|id| {
                    part.object_type(id)
                        .ok_or(SetupError::UnknownObjectType(index))
                })
                .transpose()?;
            // rule: ADV-OBJ-002
            let takes = ty.is_some_and(|ty| ty.takes_amount());
            if object
                .amount
                .is_some_and(|a| !(takes && (1..=MAX_PICKUP_AMOUNT).contains(&a)))
            {
                return Err(SetupError::ObjectAmount(index));
            }
            // rule: ADV-MON-001
            let levels = ty.and_then(|ty| match ty.kind {
                ObjectKind::Monster { levels } => Some(levels),
                _ => None,
            });
            if !check_monster(core, part, levels, object.monster.as_ref()) {
                return Err(SetupError::Monster(index));
            }
            // rule: ADV-PIK-004
            // E08 T61a: an artifact, a scroll, Pandora's Box and an event take guards too.
            let guarded = ty.is_some_and(|ty| {
                matches!(
                    ty.kind,
                    ObjectKind::Pickup(Pickup::Resource { .. } | Pickup::OneOf(_))
                        | ObjectKind::Artifact { .. }
                        | ObjectKind::Scroll
                        | ObjectKind::PandoraBox
                        | ObjectKind::Event
                )
            });
            let guards = object
                .guards
                .as_ref()
                .map(|guards| {
                    check_guards(core, part, guarded, guards).ok_or(SetupError::Guards(index))
                })
                .transpose()?;
            if !holds::check_holds(core, part, ty.map(|ty| &ty.kind), &object.holds) {
                return Err(SetupError::Holds(index));
            }
            // rule: ADV-DWL-005
            // E09 T11: a random dwelling tied to a town takes a faction with a table; whether its
            // town is one of the map's, the count of the factions below says.
            if let Holds::LinkedDwelling { town, .. } = object.holds
                && town_factions
                    .get(town.index())
                    .is_none_or(|&faction| part.random_dwelling(faction).is_none())
            {
                return Err(SetupError::Holds(index));
            }
            // E08 T72: nothing names a ground of the sea or a hole either. Since E08 T94a after
            // the holds, which a random dwelling's names come from ([`dwellings::names`]).
            let ground = ty.is_some_and(|ty| {
                matches!(
                    ty.kind,
                    ObjectKind::Ground { .. } | ObjectKind::SeaGround | ObjectKind::Hole
                )
            });
            // rule: ADV-OBJ-002
            if let Some(name) = object.object_type.filter(|_| ground) {
                let earlier = *grounds.entry((name, object.anchor)).or_insert(index);
                if earlier != index
                    && (ObjectSetup {
                        drawn: object.drawn,
                        ..setup.objects[earlier].clone()
                    }) != *object
                {
                    return Err(SetupError::SharedAnchor(index));
                }
            }
            for name in dwellings::names(part, object, ground) {
                if named
                    .insert(name, index)
                    .is_some_and(|earlier| earlier != index)
                {
                    return Err(SetupError::SharedAnchor(index));
                }
            }
            let event = ty.is_some_and(|ty| matches!(ty.kind, ObjectKind::Event));
            // rule: ADV-DWL-005
            // Before every other draw of the static map; E09's random towns draw their factions
            // before this walk (ADR-0017 point 4).
            map.place(
                &dwellings::resolve(part, object, town_factions, draws),
                guards,
                event,
            );
        }
        map.resolve(core, part, &setup.objects, draws);
        let marks = draws::resolve_rewards(core, part, bans, &mut map.objects, draws);
        draws::resolve_mines(part, &mut map.objects, draws);
        map.fix_boat_tiles(part);
        map.hold_prisoners(core, part, prisoners)?;
        map.list_objects(core, part);
        if u16::try_from(map.towns.len().saturating_sub(1)).is_err() {
            return Err(SetupError::Towns(map.towns.len()));
        }
        if town_factions.len() != map.towns.len() {
            return Err(SetupError::TownFactions(town_factions.len()));
        }
        // rule: ADV-TEL-001, ADV-TEL-002
        // E08 T104: the surfaces checked (A-42) and the channels built, every type final.
        map.channels = channels::build::<true>(&map, part)?;
        map.patrols = patrols::of_setup(heroes, prisoners);
        map.finish(part);
        Ok((map, marks))
    }

    /// A map of these dimensions and tiles, with no object yet and room for `objects` of them;
    /// its tiles as given, `coast` a bit per tile index.
    fn bare(
        (width, height, levels): (u16, u16, u8),
        (tiles, coast): (Vec<StaticTile>, Vec<u64>),
        objects: usize,
    ) -> Self {
        let words = tiles.len().div_ceil(64);
        Self {
            width,
            height,
            levels,
            tiles,
            objects: Vec::with_capacity(objects),
            visits: BTreeMap::new(),
            typed_visits: vec![0; words],
            events: BTreeMap::new(),
            event_tiles: vec![0; words],
            coast,
            near_monsters: vec![0; words],
            any_monster: false,
            any_sanctuary: false,
            shares: TerrainShares::default(),
            ownables: Vec::new(),
            towns: Vec::new(),
            town_entrances: Vec::new(),
            obelisks: Vec::new(),
            unseen_obelisks: 0,
            weeklies: Vec::new(),
            fountains: Vec::new(),
            coast_entrances: Vec::new(),
            dwellings: Vec::new(),
            full_weeks: Vec::new(),
            camps: Vec::new(),
            quests: Vec::new(),
            quest_words: Vec::new(),
            camp_levels: Vec::new(),
            channels: Channels::default(),
            teams: NO_TEAMS,
            kinds: [0; MAX_PLAYERS as usize],
            patrols: Vec::new(),
            grail: None,
            hash: None,
        }
    }

    /// The lists that follow from the objects once every type is final (E31 T6e1: the build's
    /// and the player's world's, `world.rs`): [`Self::list_economy`]'s, the Obelisks' numbers and
    /// the quest objects.
    fn list_objects(&mut self, core: &Ruleset, part: &AdventureRuleset) {
        self.list_economy(core, part);
        // rule: TWN-OBL-001
        self.number_obelisks(part);
        self.list_quests(part);
    }

    /// What follows from the tiles and the objects after [`Self::list_objects`] and the channels
    /// (E31 T6e1: the build's and the world's): the monsters' guard flags, the grounds' marks, the
    /// terrain shares and the content hash.
    fn finish(&mut self, part: &AdventureRuleset) {
        self.mark_near_monsters();
        self.mark_grounds(part);
        // After the objects, as the original counts after placing its map's objects.
        self.shares = terrain_shares(part, &self.tiles);
        self.hash = Some(hash_of(&*self));
    }

    /// Fixes each Shipyard's boat tile (ADV-SHY-001, E08 T83b1; increment 9's design note §6), after
    /// every object is placed: from its entrance, the first of its kind's offsets (column, row) on
    /// the entrance's level that is a tile of the map on water that no object blocks or is visited
    /// from, as the original's `shipyard_boat_tiles` 0x500DE0 tests (map item +0xD 0x01 clear, no
    /// object's entrance; it also takes a boat's entrance, and the state's boats are no objects,
    /// ADV-SEA-001; survey `E08-economy.md` §5.1). None found: the Shipyard keeps
    /// [`Resolved::Nothing`] and never builds. Computed once: an object that leaves an earlier
    /// offset later does not move it. Since E09 T18a a town's spot in the same step, of its kind's
    /// boat offsets ([`ObjectKind::Town`]; TWN-SET-011, [`Self::town_boat_spot`]), as the
    /// original's `town_boat_spot` 0x5C0C90 tests the same three marks; the original runs it at
    /// `setup_towns` (0x4C0013), after the map's read resolved the random dwellings and fixed the
    /// Shipyards' tiles (`new_game_heroes` 0x4BFFB9), so after every object here too. Every town
    /// gets one, whatever its faction (the original only asks for a faction with a Shipyard; no
    /// other rule reads it).
    /// Gives each Prison its prisoner (ADV-PRI-001; E08 T141a, increment 15's design note §8):
    /// the `prisoners` in order to the Prisons in object order, each army checked as a hero's
    /// ([`check_army`]) and kept by slot ([`Resolved::Prisoner`]). No draw.
    ///
    /// # Errors
    ///
    /// [`SetupError::Prisoners`] for a number other than the Prisons', then [`SetupError::Army`]
    /// for the first invalid army in order.
    // rule: ADV-PRI-001
    fn hold_prisoners(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        prisoners: &[PrisonerSetup],
    ) -> Result<(), SetupError> {
        let prisons: Vec<usize> = (0..self.objects.len())
            .filter(|&index| {
                self.objects[index]
                    .object_type
                    .and_then(|id| part.object_type(id))
                    .is_some_and(|ty| matches!(ty.kind, ObjectKind::Prison))
            })
            .collect();
        if prisons.len() != prisoners.len() {
            return Err(SetupError::Prisoners(prisoners.len()));
        }
        for (index, prisoner) in prisons.into_iter().zip(prisoners) {
            let army =
                check_army(core, part, &prisoner.army).map_err(|error| SetupError::Army {
                    hero: prisoner.id,
                    error,
                })?;
            self.objects[index].resolved = Resolved::Prisoner {
                hero: prisoner.id,
                army,
                formation: prisoner.formation,
            };
        }
        Ok(())
    }

    // rule: ADV-SHY-001, TWN-SET-011
    fn fix_boat_tiles(&mut self, part: &AdventureRuleset) {
        for index in 0..self.objects.len() {
            let object = &self.objects[index];
            let offsets = match object
                .object_type
                .and_then(|id| part.object_type(id))
                .map(|ty| &ty.kind)
            {
                Some(ObjectKind::Shipyard { offsets, .. }) => offsets,
                Some(ObjectKind::Town { boat_offsets }) => boat_offsets,
                _ => continue,
            };
            let free = |pos: &Pos| {
                self.tile(*pos).is_some_and(|tile| {
                    matches!(part.passage(tile.terrain), Some(Passage::Water(_)))
                        && !tile.blocked
                        && !tile.visitable
                })
            };
            let tile = object.entrance(self).and_then(|entrance| {
                offsets.iter().find_map(|&(column, row)| {
                    let x = entrance.x.checked_add_signed(i16::from(column));
                    let y = entrance.y.checked_add_signed(i16::from(row));
                    x.zip(y)
                        .map(|(x, y)| Pos::new(x, y, entrance.level))
                        .filter(free)
                })
            });
            if let Some(tile) = tile {
                self.objects[index].resolved = Resolved::BoatTile(tile);
            }
        }
    }

    /// Lists the ownable and the weekly objects ([`Self::ownables`], [`Self::weeklies`]); since
    /// E08 T94a the dwellings and the camps ([`Self::dwellings`], [`Self::camps`]), after the
    /// random dwellings resolved; since T94b each dwelling's week as it begins and each camp's
    /// levels; since E09 T8a1 the towns ([`Self::towns`]), since E09 T28a with their entrances;
    /// since E08 T115b the Fountains of Fortune ([`Self::fountains`]); since E08 T125a the coast
    /// banks' water entrances ([`Self::coast_entrances`]); since E12 T8a whether a Sanctuary is
    /// among them ([`Self::any_sanctuary`]).
    fn list_economy(&mut self, core: &Ruleset, part: &AdventureRuleset) {
        for (index, object) in self.objects.iter().enumerate() {
            let kind = object
                .object_type
                .and_then(|id| part.object_type(id))
                .map(|ty| &ty.kind);
            if kind.is_some_and(ObjectKind::ownable) {
                self.ownables.push(index);
            }
            if matches!(kind, Some(ObjectKind::Town { .. })) {
                self.towns.push(index);
            }
            if kind.is_some_and(ObjectKind::weekly) {
                self.weeklies.push(index);
            }
            if let Some(week) = dwellings::full_week(core, kind) {
                self.dwellings.push(index);
                self.full_weeks.push(week);
            }
            if let Some(&ObjectKind::RefugeeCamp { levels }) = kind {
                self.camps.push(index);
                self.camp_levels.push(levels);
            }
            if matches!(kind, Some(ObjectKind::FountainOfFortune { .. })) {
                self.fountains.push(index);
            }
            self.any_sanctuary |= matches!(kind, Some(ObjectKind::Sanctuary));
            if kind
                .and_then(ObjectKind::bank)
                .is_some_and(|bank| bank.coast)
            {
                let water = |pos: &Pos| {
                    matches!(part.passage(self.at(*pos).terrain), Some(Passage::Water(_)))
                };
                let entrances: Vec<Pos> = object
                    .visitable
                    .offsets()
                    .filter_map(|(column, row)| self.offset_pos(object.anchor, column, row))
                    .filter(water)
                    .collect();
                self.coast_entrances.extend(entrances);
            }
        }
        // E09 T28a: each town's entrance, once.
        self.town_entrances = self
            .towns
            .iter()
            .map(|&index| self.objects[index].entrance(self))
            .collect();
    }

    /// Marks the tiles within one step of a monster's visitable tile, on its level
    /// ([`Self::near_monsters`]), and whether the map holds a monster at all.
    fn mark_near_monsters(&mut self) {
        let mut near = core::mem::take(&mut self.near_monsters);
        let visitable: Vec<Pos> = self
            .objects
            .iter()
            .filter(|o| o.monster.is_some())
            .flat_map(|o| {
                o.visitable
                    .offsets()
                    .filter_map(|(column, row)| self.offset_pos(o.anchor, column, row))
            })
            .collect();
        for at in &visitable {
            for (dx, dy) in DIRECTIONS.iter().copied().chain([(0, 0)]) {
                let x = at.x.checked_add_signed(i16::from(dx));
                let y = at.y.checked_add_signed(i16::from(dy));
                if let (Some(x), Some(y)) = (x, y)
                    && let Some(index) = self.index(Pos::new(x, y, at.level))
                {
                    near[index / 64] |= 1 << (index % 64);
                }
            }
        }
        self.near_monsters = near;
        self.any_monster = !visitable.is_empty();
    }

    /// Marks the tiles whose top ground takes the native price away ([`StaticTile::no_native`],
    /// E08 T40) or is a ground of the sea ([`StaticTile::winds`], E08 T72): on each tile the last
    /// ground in map order whose picture lies on it decides, a special ground or a ground of the
    /// sea, as for a battle's ground ([`AdventureState::battle_ground`]; the original's
    /// `tile_special_ground` 0x4FCE20, which `step_cost` 0x4B1740 asks for Cursed Ground and
    /// Favorable Winds, 0x4B17B3); and the tiles a hole lies on ([`StaticTile::hole`], E08 T72).
    /// Follows from the objects, so the hash leaves it out.
    // rule: ADV-MOV-004
    fn mark_grounds(&mut self, part: &AdventureRuleset) {
        let map = &*self;
        let marks: Vec<(usize, Mark)> = map
            .objects
            .iter()
            .filter_map(|object| {
                let ty = object.object_type.and_then(|id| part.object_type(id))?;
                let mark = match ty.kind {
                    ObjectKind::Ground { no_native, .. } => Mark::Top {
                        no_native,
                        winds: false,
                    },
                    ObjectKind::SeaGround => Mark::Top {
                        no_native: false,
                        winds: true,
                    },
                    ObjectKind::Hole => Mark::Hole,
                    _ => return None,
                };
                Some((object, mark))
            })
            .flat_map(|(object, mark)| {
                object
                    .drawn
                    .offsets()
                    .filter_map(move |(column, row)| map.offset(object.anchor, column, row))
                    .map(move |index| (index, mark))
            })
            .collect();
        for (index, mark) in marks {
            let tile = &mut self.tiles[index];
            match mark {
                Mark::Top { no_native, winds } => {
                    tile.no_native = no_native;
                    tile.winds = winds;
                }
                Mark::Hole => tile.hole = true,
            }
        }
    }

    /// Whether a monster's visitable tile lies within one step of `pos` on its level (a tile off
    /// the map: no).
    pub(crate) fn near_monster(&self, pos: Pos) -> bool {
        self.any_monster
            && self
                .index(pos)
                .is_some_and(|index| self.near_monsters[index / 64] >> (index % 64) & 1 == 1)
    }

    /// Whether a monster stands on the map (one that left it counts): when none does, no tile is
    /// guarded, which the reachable-tiles query tests once (`bench-check`).
    pub(crate) const fn any_monster(&self) -> bool {
        self.any_monster
    }

    /// Whether a Sanctuary stands on the map (ADV-OBJ-011; E12 T8a, E12's increment 1 design note
    /// §4): when none does, no hero is in refuge, which the walking search and a step meeting
    /// another hero test once (`bench-check`).
    pub(crate) const fn any_sanctuary(&self) -> bool {
        self.any_sanctuary
    }

    /// Draws the objects' random contents (ADR-0016 point 4, ADR-0017 point 4) in the original's
    /// two walks, each in object order: first each random resource's pile type (ADV-PIK-002: one
    /// of its types with equal chances), then each pile's amount where the map fixes none and each
    /// paired pickup's amount and resource (ADV-PIK-001, ADV-PIK-003: the amount first). Piles
    /// take the map's amount, or the drawn one, times the multiplier. Then the monsters
    /// ([`Self::resolve_monsters`]); the rewards come after both (`draws::resolve_rewards`, E08
    /// T61b).
    // rule: ADV-PIK-001, ADV-PIK-002, ADV-PIK-003
    fn resolve(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        setup: &[ObjectSetup],
        draws: &mut Rng,
    ) {
        let kind = |object: &MapObject| {
            object
                .object_type
                .and_then(|id| part.object_type(id))
                .map(|ty| &ty.kind)
        };
        for object in &mut self.objects {
            if let Some(ObjectKind::Pickup(Pickup::OneOf(choices))) = kind(object) {
                object.object_type = pick(choices, draws).copied();
            }
        }
        for (object, placed) in self.objects.iter_mut().zip(setup) {
            object.contents = match kind(object) {
                Some(ObjectKind::Pickup(Pickup::Resource {
                    resource,
                    amount: [low, high],
                    multiplier,
                })) => {
                    let amount = placed
                        .amount
                        .unwrap_or_else(|| draws.range_inclusive(*low, *high));
                    vec![(*resource, amount.saturating_mul(multiplier.get()))]
                }
                Some(ObjectKind::Pickup(Pickup::Paired {
                    amount: [low, high],
                    resources,
                    paired,
                    multiplier,
                })) => {
                    let amount = draws.range_inclusive(*low, *high);
                    pick(resources, draws).map_or_else(Vec::new, |&resource| {
                        vec![
                            (resource, amount),
                            (*paired, amount.saturating_mul(multiplier.get())),
                        ]
                    })
                }
                _ => Vec::new(),
            };
        }
        self.resolve_monsters(core, part, setup, draws);
    }

    /// Draws the monsters' random parts (E08 T20a2a) in three walks, each in object order, after
    /// the pickups' (E08 design §3; the original draws the aggression when it loads the map, the
    /// random creatures and then the counts when a game starts, survey `E08-battles.md` §1.6):
    /// each random monster's creature, with equal chances among its levels' creatures
    /// (ADV-MON-003, [`AdventureRuleset::random_monsters`]); each count of 0 from the creature's
    /// adventure-map range, at least 1 (ADV-MON-004); each aggression between its disposition's
    /// bounds, without a draw when they are equal (ADV-MON-002: the original's compliant and
    /// savage monsters).
    // rule: ADV-MON-002, ADV-MON-003, ADV-MON-004
    fn resolve_monsters(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        setup: &[ObjectSetup],
        draws: &mut Rng,
    ) {
        let creatures: Vec<Option<CreatureTypeId>> = self
            .objects
            .iter()
            .zip(setup)
            .map(|(object, placed)| {
                let monster = placed.monster.as_ref()?;
                match object
                    .object_type
                    .and_then(|id| part.object_type(id))
                    .map(|ty| &ty.kind)
                {
                    Some(ObjectKind::Monster {
                        levels: Some(levels),
                    }) => {
                        let pool: Vec<_> = part.random_monsters(core, *levels).collect();
                        pick(&pool, draws).copied()
                    }
                    _ => monster.creature,
                }
            })
            .collect();
        let counts: Vec<u32> = creatures
            .iter()
            .zip(setup)
            .map(|(creature, placed)| match (creature, &placed.monster) {
                (Some(creature), Some(monster)) if monster.count == 0 => {
                    let [low, high] = core
                        .creature(*creature)
                        .map_or([1, 1], |info| info.adventure_count);
                    draws
                        .range_inclusive(u32::from(low), u32::from(high))
                        .max(1)
                }
                (_, monster) => monster.as_ref().map_or(0, |m| m.count),
            })
            .collect();
        let bounds = part.params().monsters();
        for (((object, placed), creature), count) in self
            .objects
            .iter_mut()
            .zip(setup)
            .zip(creatures)
            .zip(counts)
        {
            let (Some(monster), Some(creature)) = (&placed.monster, creature) else {
                continue;
            };
            let bounds = bounds
                .and_then(|b| b.aggression(monster.disposition))
                .unwrap_or_default();
            let aggression = aggression_between(bounds, draws);
            object.monster = Some(Monster {
                creature,
                count,
                aggression,
                never_flees: monster.never_flees,
                no_growth: monster.no_growth,
                treasure: monster.treasure.clone(),
                artifact: monster.artifact,
            });
        }
    }

    /// Marks the tiles an object covers; tiles of its footprint off the map are ignored
    /// (ADV-OBJ-001). An `event` blocks no tile, and its visitable tiles are the tiles it lies on,
    /// no tile an object is visited from (ADV-OBJ-007, E08 T62b2: the original's placement clears
    /// the blocked and the visitable bit of its tile, 0x505C78; every shipped map's event has a
    /// template blocking its tile). Since E09 T8a2 a town's entrance is a typed visit as every
    /// typed object's ([`Self::typed_visits`]; its step, TWN-VIS-001).
    // rule: ADV-OBJ-001, ADV-OBJ-007
    fn place(&mut self, object: &ObjectSetup, guards: Option<Guards>, event: bool) {
        self.put(
            MapObject {
                anchor: object.anchor,
                blocked: object.blocked,
                visitable: object.visitable,
                object_type: object.object_type,
                contents: Vec::new(),
                drawn: object.drawn,
                monster: None,
                guards,
                scenery: object.scenery,
                class: object.class,
                holds: object.holds.clone(),
                resolved: Resolved::Nothing,
            },
            event,
        );
    }

    /// Puts `object` on the map after the objects there (E31 T6e1: [`Self::place`]'s and the
    /// player's world's, `world.rs`): its blocked and visitable tiles marked, the tiles it is
    /// visited from listed, or an event's tile with the events.
    fn put(&mut self, object: MapObject, event: bool) {
        for (column, row) in object.blocked.offsets().filter(|_| !event) {
            if let Some(index) = self.offset(object.anchor, column, row) {
                self.tiles[index].blocked = true;
            }
        }
        for (column, row) in object.visitable.offsets() {
            if let Some(index) = self.offset(object.anchor, column, row) {
                if event {
                    self.events
                        .entry(index)
                        .or_default()
                        .push(self.objects.len());
                    self.event_tiles[index / 64] |= 1 << (index % 64);
                    continue;
                }
                self.tiles[index].visitable = true;
                self.visits
                    .entry(index)
                    .or_default()
                    .push(self.objects.len());
                if object.object_type.is_some() {
                    self.typed_visits[index / 64] |= 1 << (index % 64);
                }
            }
        }
        self.objects.push(object);
    }

    /// The index of the tile `column` columns left of and `row` rows above `anchor`, if it is
    /// on the map.
    fn offset(&self, anchor: Pos, column: u8, row: u8) -> Option<usize> {
        self.offset_pos(anchor, column, row)
            .and_then(|pos| self.index(pos))
    }

    /// The tile `column` columns left of and `row` rows above `anchor`, if it is on the map.
    fn offset_pos(&self, anchor: Pos, column: u8, row: u8) -> Option<Pos> {
        let x = anchor.x.checked_sub(u16::from(column))?;
        let y = anchor.y.checked_sub(u16::from(row))?;
        let pos = Pos::new(x, y, anchor.level);
        self.index(pos).map(|_| pos)
    }

    /// The tile at `index` in [`Self::tiles`], an index of the map (E08 T104).
    fn pos_of(&self, index: usize) -> Pos {
        let width = usize::from(self.width);
        let rows = index / width;
        let height = usize::from(self.height);
        // The map's sides and levels fit their types, so do a tile's column, row and level.
        let narrow = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        Pos::new(
            narrow(index % width),
            narrow(rows % height),
            u8::try_from(rows / height).unwrap_or(u8::MAX),
        )
    }

    /// The index of a tile in [`Self::tiles`], if it is on the map.
    pub fn index(&self, pos: Pos) -> Option<usize> {
        (pos.x < self.width && pos.y < self.height && pos.level < self.levels).then(|| {
            (usize::from(pos.level) * usize::from(self.height) + usize::from(pos.y))
                * usize::from(self.width)
                + usize::from(pos.x)
        })
    }

    /// Columns.
    pub const fn width(&self) -> u16 {
        self.width
    }

    /// Rows.
    pub const fn height(&self) -> u16 {
        self.height
    }

    /// Levels.
    pub const fn levels(&self) -> u8 {
        self.levels
    }

    /// Every tile, level by level, row by row, column by column.
    pub fn tiles(&self) -> &[StaticTile] {
        &self.tiles
    }

    /// The map's terrain shares the original's choice between two offers weighs Pathfinding and
    /// Navigation by (ADV-MAP-002, HER-LVL-006; E08 T29).
    pub const fn terrain_shares(&self) -> TerrainShares {
        self.shares
    }

    /// Whether the tile at `pos` is land on the coast (the map's flag; E08 T19a); a tile off the
    /// map is not.
    pub fn is_coast(&self, pos: Pos) -> bool {
        self.index(pos)
            .is_some_and(|index| self.coast[index / 64] >> (index % 64) & 1 == 1)
    }

    /// The tile at `pos`, if it is on the map.
    pub fn tile(&self, pos: Pos) -> Option<&StaticTile> {
        self.index(pos).map(|index| &self.tiles[index])
    }

    /// The tile at `pos`, or a blocked tile of no known terrain off the map (for positions the
    /// state already checked).
    pub(crate) fn at(&self, pos: Pos) -> StaticTile {
        self.tile(pos).copied().unwrap_or(StaticTile::OUTSIDE)
    }

    /// The objects, in the setup's order.
    pub fn objects(&self) -> &[MapObject] {
        &self.objects
    }

    /// The ownable objects' indices, in object order (E08 T83b1): the state's owners are by their
    /// place here ([`AdventureState::owner`]).
    pub fn ownables(&self) -> &[usize] {
        &self.ownables
    }

    /// The place of the object at `index` among the ownable ones, if it is one.
    pub fn ownable_index(&self, index: usize) -> Option<usize> {
        self.ownables.binary_search(&index).ok()
    }

    /// The towns' indices, in object order (E09 T8a1, the town epic's design note §8): every
    /// object of kind [`ObjectKind::Town`]. A town's `TownId` is its place here ([`Self::town_id`],
    /// [`Self::town_object`]), the place of its record in the game's store of towns.
    pub fn towns(&self) -> &[usize] {
        &self.towns
    }

    /// The `TownId` of the object at `index`, its place among the towns, if it is one.
    pub fn town_id(&self, index: usize) -> Option<TownId> {
        self.towns
            .binary_search(&index)
            .ok()
            .and_then(|place| u16::try_from(place).ok())
            .map(TownId::new)
    }

    /// The object index of the town `town`, if the map has it.
    pub fn town_object(&self, town: TownId) -> Option<usize> {
        self.towns.get(town.index()).copied()
    }

    /// The entrance of the town `town` (E09 T28a): the first tile it is visited from
    /// ([`MapObject::entrance`], computed when the map was built); none for a `TownId` the map
    /// does not have or a town visited from no tile.
    pub fn town_entrance(&self, town: TownId) -> Option<Pos> {
        self.town_entrances.get(town.index()).copied().flatten()
    }

    /// The spot of the town `town` (E09 T18a, TWN-SET-011): its Shipyard's boat tile, fixed when
    /// the game was built (ADV-SHY-001's step), if it has one; without it the town's Shipyard is
    /// forbidden from the start.
    pub fn town_boat_spot(&self, town: TownId) -> Option<Pos> {
        self.town_object(town)
            .and_then(|index| self.objects[index].resolved.boat_tile())
    }

    /// The weekly objects' indices, in object order (E08 T83b1): the state's weekly contents are
    /// by their place here ([`AdventureState::weekly`]).
    pub fn weeklies(&self) -> &[usize] {
        &self.weeklies
    }

    /// The place of the object at `index` among the weekly ones, if it is one.
    pub fn weekly_index(&self, index: usize) -> Option<usize> {
        self.weeklies.binary_search(&index).ok()
    }

    /// The dwellings' indices, in object order (E08 T94a; increment 10's design note §5): every
    /// object of kind [`ObjectKind::Dwelling`], placed by the map or a random dwelling resolved
    /// when the game was built (ADV-DWL-005). The state's dwellings are by their place here, the
    /// dwelling index.
    pub fn dwellings(&self) -> &[usize] {
        &self.dwellings
    }

    /// The dwelling index of the object at `index`, its place among the dwellings, if it is one.
    pub fn dwelling_index(&self, index: usize) -> Option<usize> {
        self.dwellings.binary_search(&index).ok()
    }

    /// The Refugee Camps' indices, in object order (E08 T94a; increment 10's design note §5):
    /// every object of kind [`ObjectKind::RefugeeCamp`]. The state's camps are by their place
    /// here, the camp index.
    pub fn camps(&self) -> &[usize] {
        &self.camps
    }

    /// The camp index of the object at `index`, its place among the camps, if it is one.
    pub fn camp_index(&self, index: usize) -> Option<usize> {
        self.camps.binary_search(&index).ok()
    }

    /// The Fountains of Fortune's indices, in object order (E08 T115b; increment 12's design note
    /// §5): the state's fortunes are by their place here.
    pub fn fountains(&self) -> &[usize] {
        &self.fountains
    }

    /// The water tiles a `coast` kind's creature bank is visited from, in object order (E08 T125a;
    /// [`Self::coast_entrances`]).
    pub(crate) fn coast_entrances(&self) -> &[Pos] {
        &self.coast_entrances
    }

    /// The place of the object at `index` among the Fountains of Fortune, if it is one.
    pub fn fountain_index(&self, index: usize) -> Option<usize> {
        self.fountains.binary_search(&index).ok()
    }

    /// The objects visited from `pos`, by index in map order, if a typed one is among them (none
    /// for a tile only blockers are visited from, or one off the map). A visit concerns the last
    /// of them still on the map ([`AdventureState::visit_at`], E08 T14a).
    pub fn visited_from(&self, pos: Pos) -> &[usize] {
        self.index(pos)
            .filter(|&index| self.typed_visits[index / 64] >> (index % 64) & 1 == 1)
            .and_then(|index| self.visits.get(&index))
            .map_or(&[], Vec::as_slice)
    }

    /// The events lying on `pos`, by index in map order (ADV-OBJ-007, E08 T62b2; none off the
    /// map): a step onto the tile fires the last of them still on the map
    /// ([`AdventureState::event_at`]).
    #[inline]
    pub fn events_at(&self, pos: Pos) -> &[usize] {
        self.index(pos)
            .filter(|&index| self.event_tiles[index / 64] >> (index % 64) & 1 == 1)
            .and_then(|index| self.events.get(&index))
            .map_or(&[], Vec::as_slice)
    }

    /// The teleporters' channels and the gates' pairs (E08 T104; ADV-TEL-002, increment 11's
    /// design note §5), in the walk's order; empty for a map without teleporters. What a
    /// teleporter's visit reads (E08 T105a1: the jump), never the reach.
    pub const fn channels(&self) -> &Channels {
        &self.channels
    }

    /// The canonical hash of the static map, computed once when a game's is built; a player's
    /// world's (`AdventureState::world`, built anew for each command) each time it is asked.
    pub fn content_hash(&self) -> u64 {
        self.hash.unwrap_or_else(|| hash_of(self))
    }

    /// Whether `a` and `b` are of one team (GAM-TEM-001, E10 T3a; `players_same_team` 0x5296D0):
    /// a player with itself included; a player past the game's is allied with itself alone.
    #[inline]
    pub fn allied(&self, a: PlayerId, b: PlayerId) -> bool {
        a == b
            || self
                .teams
                .get(a.index())
                .is_some_and(|team| self.teams.get(b.index()) == Some(team))
    }

    /// The team of `player`, if it is a player of the game (GAM-TEM-001, E10 T3a).
    pub fn team(&self, player: PlayerId) -> Option<u8> {
        self.teams
            .get(player.index())
            .copied()
            .filter(|&team| team & NO_TEAM == 0)
    }

    /// The index of `player`'s explored layer, its team's (GAM-TEM-002, E10 T3a): `NO_TEAM` or
    /// more for a player past the game's, so that a read by `get` finds none.
    // rule: GAM-TEM-002
    fn layer(&self, player: PlayerId) -> usize {
        self.teams
            .get(player.index())
            .map_or(usize::MAX, |&team| usize::from(team))
    }
}

impl CanonicalHash for StaticMap {
    /// Width, height, levels; every tile (terrain, road, river; since v8 whether it is on the
    /// coast); every object (anchor, blocked and visitable masks; since v4 its object type and
    /// contents; since v9 its drawn mask and, as 0 for none or 1 and its fields in order, its
    /// monster: creature, count, aggression, never flees, does not grow, the treasure as length
    /// and entries; since v10, as 0 for none or 1 and its fields, its guards: whether they ask,
    /// the stacks as length and slot, creature and count each; since v12 its scenery, 0 other, 1
    /// ownable, 2 a tree, 3 a mountain, 4 dead vegetation; since v13 a monster's treasure artifact
    /// after its treasure, and after the scenery what the object holds, [`Holds`]' encoding; since
    /// v14 after it what the build drew, [`Resolved`]'s; since v26 a creature bank's guards as
    /// drawn in its guards' place and its draws in [`Resolved`]'s); then, only of a map with one,
    /// the heroes' patrols (E12 T40, `patrols.rs`). The per-tile object flags follow from the
    /// objects.
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u16(self.width);
        h.write_u16(self.height);
        h.write_u8(self.levels);
        h.write_len(self.tiles.len());
        for (index, tile) in self.tiles.iter().enumerate() {
            tile.terrain.hash_into(h);
            tile.road.hash_into(h);
            tile.river.hash_into(h);
            h.write_bool(self.coast[index / 64] >> (index % 64) & 1 == 1);
        }
        h.write_len(self.objects.len());
        for object in &self.objects {
            object.hash_into(h);
        }
        patrols::hash_into(&self.patrols, h);
    }
}

impl CanonicalHash for MapObject {
    /// Its anchor, blocked and visitable masks, object type and contents, drawn mask, monster,
    /// guards, scenery, what it holds and what the build drew ([`StaticMap`]'s encoding of an
    /// object; since adventure state hash v19, E08 T83b2a, an added object's too).
    fn hash_into(&self, h: &mut StateHasher) {
        self.anchor.hash_into(h);
        h.write_u64(self.blocked.bits());
        h.write_u64(self.visitable.bits());
        self.object_type.hash_into(h);
        h.write_len(self.contents.len());
        for (resource, amount) in &self.contents {
            resource.hash_into(h);
            h.write_u32(*amount);
        }
        h.write_u64(self.drawn.bits());
        match &self.monster {
            None => h.write_u8(0),
            Some(monster) => {
                h.write_u8(1);
                monster.creature.hash_into(h);
                h.write_u32(monster.count);
                h.write_i32(i32::from(monster.aggression));
                h.write_bool(monster.never_flees);
                h.write_bool(monster.no_growth);
                h.write_len(monster.treasure.len());
                for (resource, amount) in &monster.treasure {
                    resource.hash_into(h);
                    h.write_u32(*amount);
                }
                monster.artifact.hash_into(h);
            }
        }
        match &self.guards {
            None => h.write_u8(0),
            Some(guards) => {
                h.write_u8(1);
                h.write_bool(guards.question);
                h.write_len(guards.army.len());
                for stack in &guards.army {
                    h.write_u8(stack.slot);
                    stack.creature.hash_into(h);
                    h.write_u32(stack.count);
                }
            }
        }
        h.write_u8(match self.scenery {
            Scenery::Other => 0,
            Scenery::Ownable => 1,
            Scenery::Tree => 2,
            Scenery::Mountain => 3,
            Scenery::DeadVegetation => 4,
        });
        self.holds.hash_into(h);
        self.resolved.hash_into(h);
    }
}

impl CanonicalHash for Pos {
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u16(self.x);
        h.write_u16(self.y);
        h.write_u8(self.level);
    }
}

/// What a player's step onto an object's visitable tile meets (ADV-OBJ-003): the object, by index
/// (the static map's or, after them, one added in play), its type, the tile it is visited from,
/// how it is visited, whether the player passes it instead (a border gate whose key it holds,
/// ADV-VIS-005: the step does not visit, the tile is crossed like any other; since E08 T114a1 a
/// garrison of its team, ADV-GAR-004, crossed so on the way and visited where the move ends:
/// [`Self::visited_at_end`]), whether it may be from above (ADV-OBJ-004) and what the visit does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StepVisit<'p> {
    pub(crate) object: usize,
    pub(crate) object_type: ObjectTypeId,
    pub(crate) tile: Pos,
    pub(crate) mode: Visit,
    pub(crate) pass: bool,
    pub(crate) from_above: bool,
    pub(crate) effect: Effect<'p>,
}

impl StepVisit<'_> {
    /// Whether the object is visited when the move ends on its tile: one not passed, and a
    /// garrison of the mover's team, passed on the way only (ADV-GAR-004, E08 T114a1; D-59: the
    /// original's step clears a human's visit of its team's garrison unless the tile is the
    /// hero's planned destination, `hero_move_step` 0x48154B, survey `E08-garrisons-bonuses.md`
    /// §7). A border gate its key's holder passes is never visited (ADV-VIS-005).
    pub(crate) fn visited_at_end(&self) -> bool {
        !self.pass || matches!(self.effect, Effect::Garrison)
    }
}

/// What a step meets that ends the move (ADV-OBJ-003): an object's visit, or another hero, by
/// index among the heroes on the map, visited from the tile before: another team's in a battle
/// (GAM-BAT-004, E08 T19a), one of the team in a meeting (GAM-MET-001, T50; an ally's since E10
/// T3b1, GAM-TEM-003); since E08 T73 an empty
/// boat boarded (ADV-SEA-002) and a landing (ADV-SEA-003), each by boat index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Meets<'p> {
    Object(StepVisit<'p>),
    Hero(usize),
    /// The empty boat the hero boards, on the step's tile.
    Board(u32),
    /// The free coastal tile the hero lands on, leaving its boat on the water tile it left.
    Land(u32),
}

impl Meets<'_> {
    /// Whether the hero steps onto the tile: an entered object's, a boat's, a landing's; not a
    /// neighbour-visited object's nor another hero's.
    fn enters(self) -> bool {
        match self {
            Self::Object(visit) => visit.mode == Visit::Enter,
            Self::Hero(_) => false,
            Self::Board(_) | Self::Land(_) => true,
        }
    }
}

/// A hero on the adventure map (ADR-0016 point 3): its id, owner, tile, army and movement points.
/// The hero's details stay in `h3-heroes`, kept by `h3-game`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroOnMap {
    /// The hero.
    pub id: HeroId,
    /// The player owning it.
    pub owner: PlayerId,
    /// The tile it stands on.
    pub pos: Pos,
    /// Its army, by slot.
    pub army: Vec<ArmyStack>,
    /// Its army's formation in battle (ADR-0016 point 1, E08 T18b).
    pub formation: Formation,
    /// Its tactics flag (ADR-0016 point 3, ADV-ARM-006; E08 T50): on at the start (the
    /// original's +0x48 = 2); off, it denies the tactics phase it would get (GAM-BAT-009).
    pub tactics: bool,
    /// The movement points it has left today.
    pub movement: u32,
    /// The boat it is in, by boat index (ADR-0016 point 3, ADV-SEA-001; E08 T72): none on land.
    pub boat: Option<u32>,
    /// The day's maximum (ADR-0016 point 3, E08 T72): the points its turn started with on its
    /// surface, set by the start of the game and of its turn (ADV-MOV-002) and, from T73, by a
    /// boarding and a landing.
    pub max_movement: u32,
    /// Its place in its owner's list of heroes, from 0 (GAM-SET-004, GAM-HER-003; E08 T141a,
    /// decision 413): the owner's heroes on the map hold the places 0 to n − 1 in the order they
    /// joined it ([`AdventureState::hero_list`]): the setup's heroes in their order, then each
    /// hero that joins the map at the end; a hero that leaves the map (or goes into a town's
    /// garrison) leaves it, the heroes after it moving up (the original's player record +0x8, its
    /// count +0x1). Set by the adventure whenever the hero joins the map (a value a caller gives is
    /// replaced); 0 for a garrison hero.
    pub listed: u32,
}

impl HeroOnMap {
    /// The hero as a side of a battle on the map.
    pub(crate) fn combatant(&self) -> Combatant {
        Combatant {
            hero: self.id,
            owner: self.owner,
            army: self.army.clone(),
            formation: self.formation,
            tactics: self.tactics,
        }
    }
}

/// The adventure context's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdventureState {
    map: Arc<StaticMap>,
    players: u8,
    heroes: Vec<HeroOnMap>,
    /// Each team's explored tiles, by team (ADR-0016 point 5; GAM-TEM-002, E10 T3a: one layer a
    /// team, which every reveal of its players writes and each of them reads).
    explored: Vec<BitGrid>,
    /// The objects that left the map and the tiles they freed (ADR-0016 point 1); none until an
    /// object leaves, so a fork and a tile's read cost nothing more before (`bench-check`).
    occupancy: Option<Arc<Occupancy>>,
    /// The objects added in play, after the static map's in map order, with the grids of their
    /// tiles (E08 T83b2a; increment 9's design note §6): none until one is added (a creature
    /// month's, [`Self::start_month`], T85a), so a read that asks for them costs one test and a
    /// fork nothing more before (`bench-check`), then one block the forks share.
    added: Option<Arc<Added>>,
    /// The per-player state of object types (ADR-0016 point 1): the Cartographer types bought
    /// (ADV-VIS-001, E08 T14b) and the keys held (ADV-VIS-003, T15a), as the original's flags.
    /// None until a first purchase or key, then one block the forks share (a write copies it), so
    /// a fork costs nothing more before and a reference count after (`bench-check`).
    flags: Option<Arc<Flags>>,
    /// The game's difficulty, from 0 (easy; E08 T20a2a): a static input the monsters' answer
    /// reads (ADV-MON-007, E08 T20b).
    difficulty: u8,
    /// Each player's seat by player id (E08 T62b2): an input an event's step reads (ADV-OBJ-007),
    /// since E31 T5h the day's movement bonus too (ADV-MOV-014), whose human flag the game's
    /// hand-over and take-over change ([`Self::set_human`]); the entries past the players unused.
    /// An array, so a fork copies it.
    seats: [Seat; MAX_PLAYERS as usize],
    /// The armies battles left on objects, by object index (E08 T20a2a): a monster's survivors
    /// (ADV-MON-010, E08 T20b), a guarded object's (E08 T21b). Since E08 T61b a persistent
    /// two-level table (increment 7's design note §10): a fork shares it, a write copies at most
    /// three small tables, so an army left on every object of the XL map costs a write no more than
    /// one does.
    army_left: Table<Vec<ArmyStack>>,
    /// What visits left on the objects (E08 T61b; [`Visits`], increment 7's design note §10): none
    /// until a visit writes it (E08 T62), then one block the forks share, as [`Self::flags`].
    visits: Option<Arc<Visits>>,
    /// The boats (ADR-0016 point 1, ADV-SEA-001; E08 T72): none for a map without boats, so a
    /// fork costs nothing more (`bench-check`).
    boats: Option<Boats>,
    /// The ownable objects' owners by their place among the static map's ownable objects
    /// (ADV-OWN-002, E08 T83b1; increment 9's design note §6; `economy.rs`): none for a map
    /// without ownable objects, so a fork of one costs nothing more (`bench-check`), else one
    /// block the forks share, which a flag copies (T84).
    owners: Option<Arc<[Option<PlayerId>]>>,
    /// The weekly objects' contents and marks by their place among the static map's weekly
    /// objects (ADV-WEK-001 to -003, E08 T83b1): none for a map without weekly objects, else one
    /// block the forks share, which a visit or the week's step copies (T84b1,
    /// [`Self::start_week`]).
    weekly: Option<Arc<[Weekly]>>,
    /// The battle bonuses and timed marks of the heroes on the map that hold any (E08 T115a;
    /// increment 12's design note §12, ADR-0016 point 3: the hero on the map's, not its details'),
    /// by hero id: none until a visit gives a hero one, then one block the forks share (a write
    /// copies it), so a fork costs a pointer, not two lists a hero (`bench-check`'s forks: +11 to
    /// +15 % with them on `HeroOnMap`, E08 T115a's log). Since E24 M8 T10 the facings of those
    /// that do not face right in the same block ([`Self::facing`], ADV-MOV-017), which a step
    /// that turns a hero writes.
    visited: Option<Arc<HeldMarks>>,
    /// The dwellings' week by dwelling index (ADV-DWL-002, ADV-DWL-003, E08 T94b; increment 10's
    /// design note §6; ADR-0016 point 1): each dwelling's counts and guards as they stand. **None
    /// while every dwelling is as its week began** (each count its growth, the guards the kind's
    /// full guards, [`StaticMap`]'s `full_weeks`): when the game is built and after each week's
    /// step, which drops it ([`Self::start_week`]). A write that changes a dwelling (a visit, T95)
    /// makes the block, every entry full and then the change, or copies it; the forks share it.
    /// *Agent's call* (ADR-0016 point 2, nothing sees the sharing): the block is normalised at
    /// write, so it stands only while some dwelling differs from its week's start (a write that
    /// leaves every dwelling full drops it; `check_dwellings` holds it), and the derived equality,
    /// reading this representation, reads the content; the hash reads each dwelling as it stands
    /// (`hash_dwellings`), so no block and a block of full entries hash alike whatever the write.
    dwellings: Option<Arc<[DwellingWeek]>>,
    /// The Refugee Camps' creature and count by camp index (ADV-RFG-001, E08 T94b; increment 10's
    /// design note §6): drawn when the game is built with the weekly objects' first week and at
    /// each week's step with their refill, in object order ([`Self::start_week`]); none for a map
    /// without camps, else one block the forks share.
    camps: Option<Arc<[Camp]>>,
    /// Each wandering monster's fraction of a creature (its sixteenths, the monsters' growth unit;
    /// ADV-MON-013, E08 T83b2a; increment 9's design note §6), by object index, none for 0: what
    /// the week's growth leaves below a whole creature ([`Self::start_week`], T85a). A persistent
    /// table, as [`Self::army_left`]: empty, a fork copies nothing.
    fractions: Table<u8>,
    /// Each Fountain of Fortune's value, the luck its visit gives, by its place among the static
    /// map's fountains (ADV-BON-003, E08 T115b; increment 12's design note §5, §8.2): drawn when
    /// the game is built and at each week's step with the weekly objects and the camps, in object
    /// order; none for a map without one, else one block the forks share, the week's step making
    /// a new one. Never shown (ADR-0016 point 6: the visitor learns it as its hero's bonus).
    fortunes: Option<Arc<[i8]>>,
    /// The quests' state by their place among the static map's quest objects (ADV-QST-001; E12
    /// T14a, E12's increment 2 design note §18, ADR-0016 point 1; `quests.rs`): each one still
    /// held, the players whose heroes visited it, a defeat mission's record. None for a map
    /// without a Seer's Hut or a Quest Guard, so a fork of one costs nothing more, else one block
    /// the forks share (a visit or a record will copy it, E12 T15, T16). Never shown but as the
    /// quest log tells (E12 T17).
    quests: Option<Arc<[QuestState]>>,
    /// The Magic Springs' entrances emptied this week, by tile, sorted (ADV-BON-007, E08 T115b;
    /// increment 12's design note §5, §8.4, D-62): **none while every entrance is full**, when the
    /// game is built and after each week's step, which drops it ([`Self::start_week`]); a visit
    /// that empties one makes it or copies it, the forks share it. *Agent's call* (design note §5
    /// had a bit per entrance of a static list): the emptied tiles alone, so no static list, and
    /// no block and an empty one hash alike. Never shown (ADR-0016 point 6).
    springs: Option<Arc<Vec<Pos>>>,
    /// The towns' garrison heroes (TWN-ROW-002 to -004, E09 T28a; the town epic's design note
    /// §53): each hero standing in its town's garrison, its whole record as it was on the map
    /// (its tile the entrance's, unread), by town in `TownId` order. Not on the map: no tile,
    /// reach, meeting or visit (its marks stay in [`Self::visited`], by hero id). None while no
    /// town holds one, so a fork costs a pointer (`bench-check`), else one block the forks share.
    town_heroes: Option<Arc<TownHeroes>>,
    /// The heroes' day spells by hero id (ADV-SPL-002, E08 T142a; increment 15's design note §8):
    /// **none while no hero has one**, so a fork costs a pointer; a cast makes or copies the block,
    /// the new day drops it ([`Self::start_day`]). Its owner's alone (the own hero view).
    day_spells: Option<Arc<DaySpellBook>>,
    /// The Artifact Merchants' stock and the random artifacts' marks (TWN-STK-001, -002, E09 T57;
    /// the town epic's design note §108, decision 212): the marks the build's draws left
    /// (ADV-OBJ-006), then the stock the game draws on them at the new game and each month's
    /// first day (`h3_game`'s town lane), one stock for every town and player. One block the
    /// forks share, which a draw replaces (a purchase will copy it, E09 T58). Never shown but in
    /// its window (ADR-0016 point 6). Since E09 T68c (`cross-lane`) also each player's towns' sea
    /// points (TWN-LHT-001; `town`'s `sea.rs`: [`Self::town_sea_points`]), which the game sets and
    /// [`Self::lighthouse_points`] reads, kept in this block so that a fork pays nothing more.
    merchants: Arc<Merchants>,
}

impl AdventureState {
    /// Builds the state from a setup, checking every invariant commands keep: the map's bounds
    /// and tiles, the objects, the players' bound, and each hero's owner, tile (ADV-MAP-001; since
    /// E08 T94a none a random dwelling could cover, [`SetupError::RandomDwellingTile`]) and
    /// army. The objects' random contents are drawn from `draws`, the game's setup stream
    /// (ADR-0017 point 4); every draw is valid, so whether a setup is valid does not depend on
    /// them; since E09 T11 a random dwelling tied to a town takes its town's faction, one given per
    /// town ([`AdventureSetup::town_factions`]). Since E09 T8a1 the towns' garrisons, one per town,
    /// each written on its town's object by slot, an empty one written empty
    /// ([`Self::town_garrison`]). The heroes are kept by id,
    /// their stacks by slot, without movement points, then the
    /// boats (since E08 T72; [`SetupError::Boat`]), each empty; nothing is explored, and every
    /// object is on the map. The game gives the heroes their levels at load,
    /// then starts the game ([`Self::start_game`]: the points and the reveals, ADR-0017 point 1).
    ///
    /// # Errors
    ///
    /// The first [`SetupError`] found, in that order.
    pub fn new(
        core: &Ruleset,
        part: &AdventureRuleset,
        setup: &AdventureSetup,
        draws: &mut Rng,
    ) -> Result<Self, SetupError> {
        let inputs = (
            &setup.bans,
            setup.town_factions.as_slice(),
            setup.heroes.as_slice(),
            setup.prisoners.as_slice(),
        );
        let (mut map, marks) = StaticMap::new(core, part, &setup.map, inputs, draws)?;
        if !(1..=part.params().max_players()).contains(&setup.players) {
            return Err(SetupError::Players(setup.players));
        }
        if setup.seats.len() != usize::from(setup.players) {
            return Err(SetupError::Seats(setup.seats.len()));
        }
        // rule: GAM-TEM-001
        let (teams, team_count) = teams_of(&setup.seats)?;
        // rule: ADV-OWN-002
        for (index, object) in setup.map.objects.iter().enumerate() {
            let ownable = object
                .object_type
                .and_then(|id| part.object_type(id))
                .is_some_and(|ty| ty.kind.ownable());
            if object
                .owner
                .is_some_and(|owner| !(ownable && owner.index() < usize::from(setup.players)))
            {
                return Err(SetupError::ObjectOwner(index));
            }
            // rule: ADV-QST-001, ADV-QST-009
            // E12 T14a, T14b: a quest's identifiers name the game's heroes, monsters and players
            // (E12 decision 47).
            if let Holds::Quest(quest) = &object.holds
                && !quests::targets_found(setup, quest)
            {
                return Err(SetupError::Holds(index));
            }
        }
        let army_left = garrisons(core, part, &map, &setup.garrisons)?;
        let mut seats = [Seat::default(); MAX_PLAYERS as usize];
        seats[..setup.seats.len()].copy_from_slice(&setup.seats);
        // rule: ADV-DWL-005
        let refused = dwellings::refused_tiles(part, &map, &setup.map.objects);
        let owners = economy::owners_at_start(&map, &setup.map.objects);
        let (weekly, camps, fortunes) = economy::first_week(core, part, &map, draws);
        // rule: ADV-QST-001
        let quests = quests::quests_at_start(&map);
        let unexplored = BitGrid::new(map.width(), map.height(), map.levels());
        map.teams = teams;
        // E31 T5h (GAM-SET-005): each seat's kind until the game's draw.
        map.kinds = computer::kinds_at_start(&setup.seats);
        let mut state = Self {
            map: Arc::new(map),
            players: setup.players,
            heroes: Vec::with_capacity(setup.heroes.len()),
            explored: vec![unexplored; usize::from(team_count)],
            occupancy: None,
            added: None,
            flags: None,
            difficulty: setup.difficulty,
            seats,
            army_left,
            visits: None,
            boats: None,
            owners,
            weekly,
            dwellings: None,
            camps,
            fractions: Table::new(),
            town_heroes: None,
            visited: None,
            fortunes,
            quests,
            springs: None,
            day_spells: None,
            merchants: Arc::new(Merchants::new(marks)),
        };
        // rule: GAM-HER-003
        for hero in &setup.heroes {
            let listed = next_listed(&state.heroes, hero.owner);
            state.place(core, part, (hero, listed), &refused)?;
        }
        // E08 T141a: a prisoner's id is no hero's and no other prisoner's.
        for (index, prisoner) in setup.prisoners.iter().enumerate() {
            let earlier = setup.prisoners[..index].iter().any(|p| p.id == prisoner.id);
            if earlier || state.hero(prisoner.id).is_some() {
                return Err(SetupError::DuplicateHero(prisoner.id));
            }
        }
        state.boats = Boats::new(part, &state.map, &setup.map.boats, &refused)?;
        // rule: TWN-LST-001
        state.list_towns();
        Ok(state)
    }

    /// The start of the game (ADR-0017 point 1, E08 T40), after the game gave the heroes their
    /// levels at load: each hero gets the day's movement points (ADV-MOV-002; since E08 T72 on
    /// its surface, [`day_maximum`], which is also its day's maximum) and
    /// reveals the tiles around it to its owner with its radius (ADV-FOG-003), both from its
    /// details in `heroes`, the game's store. The original's order: `placed_hero_setup` 0x4D8B30
    /// sets the points after the levels (survey `E08-progression.md` §3.2), `placed_heroes_setup`
    /// 0x4CAE10 reveals after it (0x4CAF74, §3.1). Since E08 T83b1 every object owned at load then
    /// reveals the tiles within the part's flag radius of its entrance to its owner
    /// (`reveal_owned`, ADV-OWN-002; ADR-0016 point 5); since E09 T8a1 a town by its reveal in
    /// `towns`, by `TownId`, the game's (the flag radius for a town past the slice; since E09
    /// T8a2 [`TownReveal::All`] every tile of every level). The game calls it once, before day 1's
    /// start-of-day step.
    // rule: ADV-MOV-002, ADV-FOG-001, ADV-FOG-003
    pub fn start_game(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        towns: &[TownReveal],
    ) {
        let lighthouses: Vec<(u32, u32)> = (0..self.players)
            .map(PlayerId::new)
            .map(|p| {
                let computer = self.computer_points(core, part, p);
                (self.lighthouse_points(part, p), computer)
            })
            .collect();
        for hero in &mut self.heroes {
            let details = details_of(heroes, hero.id);
            let (lights, computer) = lighthouses
                .get(usize::from(hero.owner.raw()))
                .copied()
                .unwrap_or((0, 0));
            let week = marks_in(self.visited.as_deref(), hero.id).week_land_points(part);
            let inputs = (lights, week, computer);
            hero.max_movement = day_maximum(core, part, details, hero, inputs);
            hero.movement = hero.max_movement;
        }
        self.reveal_around_heroes(core, part, heroes);
        self.reveal_owned(part, towns);
    }

    /// The adventure's start-of-day step (ADR-0017 point 3, E08 T40), after the calendar and
    /// before the first group's turn, also on day 1: under `strict-fixed` (`ADV-QUIRK-18` off)
    /// every hero on the map reveals the tiles around it to its owner with its radius, so a
    /// radius grown in the day shows by the next day for a hero that does not move. The original
    /// (`faithful`) reveals nothing here: its new day reveals around a player's heroes only after
    /// a Cover of Darkness hid tiles (`new_day` 0x4C7FE0, `cover_of_darkness_hide` 0x4C7BA0; survey
    /// `E08-hero-movement.md` §4.2), which comes with towns (E09). No event, as the start's and the
    /// steps' reveals have none of their own: the owner's observation shows the explored tiles.
    /// First, since E08 T115a, every hero on the map drops its timed marks of a day (the Magic
    /// Well's; increment 12's design note §12.4, §15; ADV-BON-006), told as the command's
    /// [`crate::AdventureEventKind::TimedMarkChanged`]. Since E08 T142a every hero's day spells
    /// go (ADV-SPL-002; increment 15's design note §12), told as the command's
    /// [`crate::AdventureEventKind::DaySpellsChanged`].
    // rule: ADV-FOG-003, ADV-BON-001, ADV-BON-006, ADV-SPL-002
    pub fn start_day(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
    ) {
        self.clear_day_spells();
        self.drop_timed_marks(part, MarkLifetime::Day);
        if !core.quirks().is_enabled(RADIUS_WAITS_FOR_A_STEP) {
            self.reveal_around_heroes(core, part, heroes);
        }
    }

    /// Each hero reveals the tiles around it to its owner with its radius (ADV-FOG-001).
    /// Every player's reveal around its heroes and owned objects, each for its team (E09 T69b,
    /// TWN-COV-001: the re-reveal after a Cover's hide, since E12 T25 a Cover object's visit's too,
    /// ADV-INF-003; ADV-OWN-002 widened): the start's reveals
    /// ([`Self::start_game`]'s: each hero with its radius, then `reveal_owned` with the towns'
    /// `towns`), as the original's `reveal_owned` 0x4C7C50 after `cover_of_darkness_hide`.
    pub(crate) fn reveal_all_owned(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        towns: &[TownReveal],
    ) {
        self.reveal_around_heroes(core, part, heroes);
        self.reveal_owned(part, towns);
    }

    fn reveal_around_heroes(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
    ) {
        for hero in &self.heroes {
            let radius = hero_radius(core, part, details_of(heroes, hero.id));
            reveal(
                &mut self.explored[self.map.layer(hero.owner)],
                hero.pos,
                radius,
            );
        }
    }

    /// Checks and places one hero of the setup, without movement points ([`Self::start_game`]
    /// gives them). Since E08 T94a a hero on one of the `refused` tiles, which a random dwelling
    /// could cover whatever it draws ([`dwellings::refused_tiles`]), is refused before its tile
    /// is checked on the resolved map.
    fn place(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        (hero, listed): (&HeroSetup, u32),
        refused: &BTreeMap<Pos, usize>,
    ) -> Result<(), SetupError> {
        let Err(at) = self.heroes.binary_search_by_key(&hero.id, |h| h.id) else {
            return Err(SetupError::DuplicateHero(hero.id));
        };
        if hero.owner.raw() >= self.players {
            return Err(SetupError::UnknownOwner(hero.id));
        }
        // rule: ADV-DWL-005
        if let Some(&object) = refused.get(&hero.pos) {
            return Err(SetupError::RandomDwellingTile {
                hero: hero.id,
                object,
            });
        }
        self.check_stand(part, hero.pos)
            .map_err(|error| SetupError::HeroTile {
                hero: hero.id,
                error,
            })?;
        let army = check_army(core, part, &hero.army).map_err(|error| SetupError::Army {
            hero: hero.id,
            error,
        })?;
        self.heroes.insert(
            at,
            HeroOnMap {
                id: hero.id,
                owner: hero.owner,
                pos: hero.pos,
                army,
                formation: hero.formation,
                tactics: true,
                movement: 0,
                boat: None,
                max_movement: 0,
                listed,
            },
        );
        Ok(())
    }

    /// The start of `player`'s turn (ADR-0017 point 3), a step only the game triggers: each of
    /// its heroes gets the day's movement points for its army and its details in `heroes`, the
    /// game's store, on its surface ([`day_maximum`], E08 T72: the land's or, in a boat, the
    /// sea's), which is also its day's maximum; what was left is lost. A gain in the day (a level-up's
    /// Logistics, an artifact put on) shows here first (survey `E08-hero-movement.md` §1.4). Since
    /// E09 T28b1 its garrison heroes after them, in `TownId` order (TWN-ROW-005:
    /// [`Self::start_town_heroes`]).
    // rule: ADV-MOV-002
    pub fn start_turn(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        player: PlayerId,
    ) {
        let lighthouses = self.lighthouse_points(part, player);
        let computer = self.computer_points(core, part, player);
        for hero in self.heroes.iter_mut().filter(|h| h.owner == player) {
            let details = details_of(heroes, hero.id);
            let week = marks_in(self.visited.as_deref(), hero.id).week_land_points(part);
            let inputs = (lighthouses, week, computer);
            hero.max_movement = day_maximum(core, part, details, hero, inputs);
            hero.movement = hero.max_movement;
        }
        self.start_town_heroes(core, part, heroes, player);
    }

    /// The day's maximum `hero` would start its owner's turn with as it stands now (ADV-MOV-002:
    /// [`Self::start_turn`]'s, on its surface with its owner's Lighthouses and its week marks), if
    /// it is on the map. Since E31 T2d (`cross-lane`, the ai lane's): the original's computer reads
    /// every enemy hero's maximum anew at its turn's start (`hero_max_movement` 0x4E4D90 in
    /// `ai_enemy_reach_fold` 0x4280E0), not the one stored at that hero's own start.
    // rule: ADV-MOV-002
    pub fn day_maximum_of(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        hero: HeroId,
    ) -> Option<u32> {
        let hero = self.hero(hero)?;
        let lighthouses = self.lighthouse_points(part, hero.owner);
        let week = marks_in(self.visited.as_deref(), hero.id).week_land_points(part);
        let details = details_of(heroes, hero.id);
        let computer = self.computer_points(core, part, hero.owner);
        Some(day_maximum(
            core,
            part,
            details,
            hero,
            (lighthouses, week, computer),
        ))
    }

    /// Whether a hero may stand on `pos` (ADV-MAP-001): a tile of the map whose terrain is
    /// walked on land, which no object blocks unless an object is visited from it, and no other
    /// hero stands on. A visitable tile is allowed even where a mask also blocks it (a hero may
    /// stand on a town's entrance, which the town's masks mark both ways), unless its object is
    /// visited from a neighbouring tile: no move ever enters such a tile (ADV-OBJ-003), so a setup
    /// may not place a hero there either (E08 T14a; since E09 T39a a map Tavern's hire places one
    /// on the Tavern's tile, which its moves leave as any other). A border gate's tile is such a tile: only its
    /// key's holders cross it (ADV-VIS-005, T15b), and no player holds a key at a setup; a hero a
    /// move stops on a gate leaves it as any tile.
    ///
    /// # Errors
    ///
    /// Why it may not, checked in the order of [`StandError`].
    // rule: ADV-MAP-001
    pub fn check_stand(&self, part: &AdventureRuleset, pos: Pos) -> Result<(), StandError> {
        self.check_tile(part, pos, None)?;
        match self.tile_object(part, pos) {
            Some((_, _, ty)) if ty.visit == Visit::Neighbour => Err(StandError::Visited),
            _ => Ok(()),
        }
    }

    /// [`Self::check_stand`] for `mover`, which may stand where it already stands; the tile.
    fn check_tile(
        &self,
        part: &AdventureRuleset,
        pos: Pos,
        mover: Option<HeroId>,
    ) -> Result<StaticTile, StandError> {
        let tile = self.live(pos, *self.map.tile(pos).ok_or(StandError::Outside)?);
        if !enterable_terrain(part, &tile) {
            return Err(StandError::Terrain);
        }
        if tile.blocked && !tile.visitable {
            return Err(StandError::Blocked);
        }
        if self
            .heroes
            .iter()
            .any(|h| h.pos == pos && Some(h.id) != mover)
        {
            return Err(StandError::Occupied);
        }
        Ok(tile)
    }

    /// Applies a command of `player` (ADR-0017 point 1: the game has checked that the player's
    /// turn is running): validated against the state, then applied; the events go to `sink`, and
    /// what the player gains beyond the map is the outcome (ADR-0017 point 10). `heroes` is the
    /// game's store of heroes' details by [`HeroId`] (ADR-0016's E08 amendment, decision 25; E08
    /// T20a2b), which the adventure reads only through `h3-heroes`' derivations: the monsters'
    /// answer reads the visitor's (E08 T20b). `draws` is the player's stream (ADR-0017 point 4,
    /// ADV-TEL-003; E08 T105a1): a rule that draws at a visit draws from the visitor's stream
    /// (ADR-0016 point 4), the jump to a drawn exit first; the game passes the acting player's
    /// for every adventure command. Nothing is drawn before the whole command is checked.
    ///
    /// # Errors
    ///
    /// An [`AdventureCommandError`]; the state and `draws` are then unchanged and no event was
    /// emitted.
    pub fn apply<S: Sink>(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        (player, weekday, draws): (PlayerId, Weekday, &mut Rng),
        command: &AdventureCommand,
        sink: &mut S,
    ) -> Result<AdventureOutcome, AdventureCommandError> {
        let turn = (weekday, draws);
        match command {
            AdventureCommand::MoveHero { hero, path } => {
                self.move_hero((core, part, heroes), (player, *hero), path, turn, sink)
            }
            AdventureCommand::Walk { hero, path } => {
                self.walk((core, part, heroes), (player, *hero), path, turn, sink)
            }
            AdventureCommand::FlyTo { hero, path, stop } => {
                let flight = (&path[..], *stop);
                self.fly_to((core, part, heroes), (player, *hero), flight, turn, sink)
            }
            AdventureCommand::BuildBoat {
                object_type,
                anchor,
            } => self.build_boat_command((core, part), player, (*object_type, *anchor), sink),
            AdventureCommand::Revisit { hero } => {
                self.revisit((core, part, heroes), (player, *hero), turn, sink)
            }
            AdventureCommand::Dig { hero } => self.dig((core, part, heroes), (player, *hero), sink),
        }
    }

    /// `MoveHero`: the whole path is checked and priced first (ADV-MOV-003 to ADV-MOV-008, on the
    /// tiles the player has explored when it gives the command), then the hero stands on its last
    /// tile with the points left; each step reveals the tiles around the tile it enters
    /// (ADV-FOG-003) and emits its event, seen by the players that see the hero on either of its
    /// tiles (ADV-FOG-004, ADV-FOG-005). A step onto a tile an object is visited from is the
    /// path's last (ADV-OBJ-003) and visits it ([`Self::visit`]): an entered object's tile (the
    /// Cartographer's, E08 T14a) the hero steps onto; toward a neighbour-visited object's (a
    /// pickup's, T13b) the step is paid as if taken (ADV-MOV-006's rule included) and the hero
    /// stays on the tile before. A border gate whose key the player holds is not visited: the step
    /// crosses it as any tile, and the path may go on or end there (ADV-VIS-005, T15b). A step
    /// onto a tile a monster guards (ADV-MON-005) is the path's last too and visits the guard
    /// (ADV-MON-006, E08 T20a2b), before the tile's own object, whose visit waits for it
    /// ([`AdventureOutcome::visit_after`], [`Self::visit_held`]; E08 T103d, decision 279); the
    /// hero's own tile may be guarded: it leaves it. A step that does not enter (toward a
    /// neighbour-visited object or a hero) tests no guard, even from a guarded tile: the original
    /// tests the hero's tile only after a step that changed it (E08 T20b3a). A step toward another
    /// hero visits it from the tile before as well: another team's starts a battle (GAM-BAT-004),
    /// one of the team makes a meeting ([`AdventureOutcome::meeting`], GAM-MET-001, E08 T50; an
    /// ally's since E10 T3b1, GAM-TEM-003), which the game opens.
    ///
    /// A flying or water-walking hero (E08 T41; ADV-MOV-009, ADV-MOV-010) moves by
    /// [`Self::passage`]'s table, each step from the node the step before left it on (the start a
    /// stop node): a step before the last passes over what the hero may pass, else stops (a free
    /// tile, then the next step goes on from there); the last step stops, visits or is rejected
    /// as [`AdventureCommandError::NoStop`]. A flying hero passes guarded tiles and objects on the
    /// way: only its last step's tile is tested for a guard and only its object visited (the
    /// original's move, 0x48147D to 0x4814E1). Each step, a pass included, reveals and emits its
    /// event.
    ///
    /// The tiles the player has not explored (`ADV-QUIRK-15`, [`Fog`]; increment 15's design note
    /// §11.1, E08 T142b): a flight passes over them, never stops there. With the flag on
    /// (`faithful`) the passage reads what lies there (rock refused), so the walk is the path's.
    /// Off (`strict-fixed`, the compromise) the path is checked and priced over what the player
    /// knows, every such tile an assumed pass ([`StaticTile::HIDDEN`]), so neither its acceptance
    /// nor its price tells of one; then the first step onto or off such a tile that the revealed
    /// tile forbids ([`Self::revealed_fits`]: rock, a step down onto an object not visited from
    /// above, water an object is visited from, a stop past an object's top) is not made: the move
    /// ends on the last stop node before it with the points left there, the start if none
    /// (decision 407), the passes after it undone and free, their reveals kept and the tile that
    /// stopped it revealed, the rest of the path dropped ([`AdventureOutcome::dropped`]); a guard
    /// on that node attacks, as at an event's stop, and nothing is visited. An event's stop before
    /// that step comes first.
    ///
    /// For a player whose seat is no human's, with `ADV-QUIRK-89` on, a move all this refuses is
    /// checked again as if every tile were explored (ADV-MOV-015, E12 T38;
    /// [`Self::plan_of_a_computer`]), so a hero walks, sails or lands on a tile its player never saw,
    /// met, visited and priced as it stands. Only a move that is asked for: the reachable tiles
    /// and the listings offer none, and a move they offer stays the one they offer.
    ///
    /// So is, with AI-QUIRK-1's flag on, such a player's flight over the water a Derelict Ship or a
    /// Cartographer is entered from or, off the shore, a monster stands on (ADV-MOV-009, `ADV-QUIRK-92`; E12 T47,
    /// [`Self::over_entrance`]): over it, never to it.
    ///
    /// Events (E08 T62b2; ADV-MOV-011, ADV-OBJ-007): the path is checked and priced as if no event
    /// lay on the map, so neither its acceptance nor its price tells of one; then the first step
    /// onto a tile the hero stands on (a stop, nothing visited) that fires an event
    /// ([`Self::firing_event`]) ends the move there with the points left after it, the rest of
    /// the path dropped ([`AdventureOutcome::dropped`]), and the event fires
    /// ([`Self::fire_event`]); on a tile a monster guards (a flyer stopped there is at its move's
    /// end for the guard test) the guard visits first and the event waits for the guard's visit
    /// ([`AdventureOutcome::event_after`], E08 T63b, `ADV-QUIRK-29`). The hero's start is no step:
    /// a hero that starts on an event does not fire it.
    ///
    /// Boats (E08 T73; ADV-SEA-002 to -005, increment 8's design note §7 and §8): a step onto an
    /// empty boat's tile boards it ([`Self::board`]), priced by the hero's mode on land, from a
    /// stop node, the walk ending there with no guard test; a hero in a boat sails
    /// ([`Mode::Sail`]): each step is a stop priced as a boat's ([`Pricing::sail`]) and tested for
    /// a guard (a water monster attacks at once) and for an event on water as a walker's, a step
    /// onto a free coastal tile lands ([`Self::land`]), the walk ending there and the tile's guards
    /// visiting after the landing; an object or a hero in a boat is visited from the boat's tile.
    /// The drop after a step is [`Pricing::left_by`]'s; a boarding's and a landing's conversion
    /// follows it (D-41).
    ///
    /// The path's last step alone may cost more than the points left before it (MCL-Q189 (a)): it
    /// is checked as any step, then not made, and the points left are gone, as in the original,
    /// whose walk tries each next step (`hero_move_step` 0x480864 to 0x48087A). A walk that ends
    /// before it (an event) keeps its points. Not a flying or water-walking hero's, whose walk the
    /// original cuts to the steps the points pay (0x407D9E, 0x56A288), but as the move's one step
    /// (a direction key's, 0x409056). Refused as before from no points: nothing would change.
    // rule: ADV-MOV-006, ADV-MOV-007, ADV-MOV-008, ADV-MOV-009, ADV-MOV-010, ADV-FOG-003
    // rule: ADV-OBJ-003, ADV-MON-006, GAM-MET-001, ADV-MOV-011, ADV-OBJ-007, GAM-TEM-003
    // rule: ADV-SEA-002, ADV-SEA-003, ADV-SEA-004, ADV-SEA-005
    fn move_hero<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (player, id): (PlayerId, HeroId),
        path: &[Pos],
        turn: (Weekday, &mut Rng),
        sink: &mut S,
    ) -> Result<AdventureOutcome, AdventureCommandError> {
        let plan = self.plan_move(rules, (player, id), path, (S::RECORDS, None))?;
        Ok(self.run_plan(rules, (player, id), path, plan, turn, sink))
    }

    /// A move's plan (F5, `move_hero`'s cut, its first part; ADV-MOV-013): the whole path
    /// checked and priced as [`Self::move_hero`] says, and where it ends decided (an event that
    /// fires, the compromise's cut, a visit, a guard, a boarding or a landing), with nothing
    /// written and nothing drawn. With `record`, each step's points left and node too
    /// ([`Plan::steps`]: a sink that keeps events, a walk). `start` the points the hero starts
    /// with, its own when `None` (E31 T5f3: [`Self::move_points`], a question: refused at a last
    /// step they do not pay, which a move tries). A move refused on what the
    /// player has explored, or at water an object is entered from, may still be the original
    /// computer's ([`Self::plan_of_a_computer`], E12 T38, T47).
    ///
    /// # Errors
    ///
    /// `MoveHero`'s [`AdventureCommandError`]s.
    pub(crate) fn plan_move<'p>(
        &self,
        rules: (&Ruleset, &'p AdventureRuleset, &[Arc<HeroDetails>]),
        hero: (PlayerId, HeroId),
        path: &[Pos],
        asked: (bool, Option<u32>),
    ) -> Result<Plan<'p>, AdventureCommandError> {
        let sight = (self.side(hero.0), Fog::of(rules.0), false);
        self.plan_by(rules, hero, path, asked, sight)
            .or_else(|refused| self.plan_of_a_computer(rules, hero, path, asked, refused))
    }

    /// The plan of a move every player's rules `refused`, by those the original gives its computer
    /// alone, for a player whose seat is no human's:
    ///
    /// - into the fog (ADV-MOV-015, E12 T38; `ADV-QUIRK-89`, design note `E12-design.md` §55):
    ///   with the flag on ([`Self::computer_moves_into_the_fog`]) the move checked again as if
    ///   every tile were explored ([`Side::revealed`]: each hidden tile's own price, visit, guard
    ///   and event), as the original's step tests no explored bit;
    /// - over the water an object is entered from, or from a tile the hero may stand on a
    ///   monster's (ADV-MOV-009, E12 T47; `ADV-QUIRK-92`): with
    ///   AI-QUIRK-1's ([`Self::computer_flies_over_entrances`]) a flight passes it
    ///   ([`Self::over_entrance`]), hidden or not with `ADV-QUIRK-15` on (off, the compromise cuts
    ///   the flight at a hidden one, as a human's).
    ///
    /// Every player's rules come first, so that a move the listings offer keeps the course and the
    /// price they gave it (a flight over hidden tiles by `ADV-QUIRK-15`'s setting). Refused here
    /// too, or for any other player, with their reason.
    // rule: ADV-MOV-015, ADV-MOV-009
    #[cold]
    #[inline(never)]
    fn plan_of_a_computer<'p>(
        &self,
        rules: (&Ruleset, &'p AdventureRuleset, &[Arc<HeroDetails>]),
        hero: (PlayerId, HeroId),
        path: &[Pos],
        asked: (bool, Option<u32>),
        refused: AdventureCommandError,
    ) -> Result<Plan<'p>, AdventureCommandError> {
        let over = self.computer_flies_over_entrances(rules.0, hero.0);
        let sight = if self.computer_moves_into_the_fog(rules.0, hero.0) {
            (Side::revealed(hero.0), Fog::Truth, over)
        } else if over {
            (self.side(hero.0), Fog::of(rules.0), over)
        } else {
            return Err(refused);
        };
        self.plan_by(rules, hero, path, asked, sight)
            .map(|plan| Plan {
                computers: true,
                ..plan
            })
            .map_err(|_| refused)
    }

    /// [`Self::plan_move`] on what `side` has explored, a flight's hidden tiles by `fog`, and with
    /// `over` past the water an object is entered from and a monster's ([`Self::over_entrance`]).
    fn plan_by<'p>(
        &self,
        (core, part, heroes): (&Ruleset, &'p AdventureRuleset, &[Arc<HeroDetails>]),
        (player, id): (PlayerId, HeroId),
        path: &[Pos],
        (record, start): (bool, Option<u32>),
        (side, fog, over): (Side, Fog, bool),
    ) -> Result<Plan<'p>, AdventureCommandError> {
        let index = self
            .heroes
            .binary_search_by_key(&id, |h| h.id)
            .ok()
            .filter(|&index| self.heroes[index].owner == player)
            .ok_or(AdventureCommandError::NotYourHero(id))?;
        if path.is_empty() {
            return Err(AdventureCommandError::EmptyPath);
        }
        let hero = &self.heroes[index];
        let details = details_of(heroes, id);
        let spells = self.day_spells(id);
        let movement = day_movement(core, details, spells);
        let mode = Mode::of(&movement, hero.boat, fog);
        let pricing = Pricing::new(core, part, &hero.army, (&movement, spells));
        // The compromise's flight (`ADV-QUIRK-15` off; increment 15's design note §11.1): the
        // path is checked and priced over what the player knows, then the steps onto and off
        // the tiles it had not explored are checked against what they reveal.
        let blind = mode == Mode::Fly(Fog::Assumed);
        let movement_left = start.unwrap_or(hero.movement);
        // The original tries a walk's next step whatever it costs, but a flyer's and a water
        // walker's only when it is a key's.
        let lifted = matches!(mode, Mode::Fly(_) | Mode::WaterWalk);
        let tries = start.is_none() && (!lifted || path.len() == 1);
        let mut unpaid = false;
        let start = hero.pos;
        let (mut at, mut from, mut points) =
            (start, self.live(start, self.map.at(start)), movement_left);
        let (mut node, mut visit, mut guard) = (Node::Stop, None, None);
        // The first step that fires an event: the step, the event, the points left after it.
        let mut fired = None;
        // A landing's water tile and direction (ADV-SEA-003).
        let mut landing = (start, 0);
        // The compromise's: the first step the revealed tile forbids, the last stop node before
        // it (its step and the points left there), and whether the step's source was hidden.
        let (mut cut, mut stand, mut off_hidden) = (None, None, false);
        // F5: each step's points left and node, when recorded.
        let mut steps = Vec::new();
        for (step, &next) in path.iter().enumerate() {
            if visit.is_some() || guard.is_some() {
                return Err(AdventureCommandError::PastVisit { step });
            }
            let direction =
                direction(at, next).ok_or(AdventureCommandError::NotNeighbour { step })?;
            let last = step + 1 == path.len();
            let (to, met, kind) = if mode == Mode::Walk {
                let (to, met) = self.check_step(part, side, id, (at, next), direction, step)?;
                (to, met, Node::Stop)
            } else {
                let entry =
                    match self.passage(part, (side, id, mode), (at, node), next, direction, step) {
                        Err(refused) if over => {
                            self.over_entrance(part, (player, mode), (node, next, step), refused)?
                        }
                        entry => entry?,
                    };
                match entry.stop {
                    Some(met) if last || !entry.pass => (entry.tile, met, Node::Stop),
                    _ if !last => (entry.tile, None, Node::Pass),
                    _ => return Err(AdventureCommandError::NoStop { step }),
                }
            };
            if blind && cut.is_none() {
                let hidden = !self.is_explored(player, next);
                let step_of = (next, direction, step);
                if (hidden || off_hidden)
                    && !self.revealed_fits(part, (player, id), (at, node), step_of, kind)
                {
                    cut = Some(step);
                }
                off_hidden = hidden;
            }
            // rule: ADV-GAR-004
            // A garrison of the mover's team is crossed on the way and visited where the move
            // ends (D-59: the planned destination's, 0x48154B).
            let met = match met {
                None if last && to.visitable => self
                    .visit_at(part, player, next)
                    .filter(StepVisit::visited_at_end)
                    .map(Meets::Object),
                met => met,
            };
            let cost = pricing.step_by(mode, (&from, &to), direction % 2 == 1, points);
            let Some(left) = points.checked_sub(cost) else {
                if last && tries && (step > 0 || points > 0) {
                    unpaid = true;
                    break;
                }
                return Err(AdventureCommandError::TooFewPoints { step, cost, points });
            };
            points = pricing.left_by(mode, met, &to, left);
            if record {
                steps.push((points, kind));
            }
            if blind && cut.is_none() && kind == Node::Stop {
                stand = Some((step, points));
            }
            landing = (at, direction);
            if met.is_none_or(Meets::enters) {
                (at, from, node) = (next, to, kind);
                // A flying hero meets a guard only where its move ends (0x48147D); no guard
                // attacks on a boat's tile (0x480108, ADV-SEA-002).
                if (!mode.flies() || last) && !matches!(met, Some(Meets::Board(_))) {
                    guard = self.guard_at(part, next);
                }
            }
            if fired.is_none() && met.is_none() && kind == Node::Stop {
                fired = self
                    .firing_event(player, next)
                    .map(|event| (step, event, points));
            }
            visit = met;
        }
        // An event before the cut ends the move first; one after it is never reached.
        let fired = fired.filter(|&(step, ..)| cut.is_none_or(|cut| step < cut));
        let cut = cut.filter(|_| fired.is_none());
        let (walked, end) = if let Some((step, event, left)) = fired {
            (at, points) = (path[step], left);
            (step + 1, PlanEnd::Event(event))
        } else if let Some(cut) = cut {
            // The compromise's stop (decision 407): on the last stop node before the step the
            // revealed tile forbids, with the points left there (the start's when it was none);
            // the passes after it are undone, free, and the rest of the path dropped.
            let (walked, left) = stand.map_or((0, movement_left), |(step, left)| (step + 1, left));
            (at, points) = (walked.checked_sub(1).map_or(start, |i| path[i]), left);
            (walked, PlanEnd::Cut(cut))
        } else if unpaid {
            points = 0;
            (path.len() - 1, PlanEnd::Unpaid)
        } else {
            let stays = visit.is_some_and(|met| !met.enters());
            let end = PlanEnd::Arrive {
                visit,
                guard,
                landing,
            };
            (path.len() - usize::from(stays), end)
        };
        steps.truncate(walked);
        Ok(Plan {
            index,
            start,
            walked,
            at,
            points,
            steps,
            end,
            computers: false,
        })
    }

    /// Runs `plan` at once (F5: `MoveHero`, and a walk that ends at its first step): the hero on
    /// its last tile with its points left, each step told ([`Self::tell_step`]), then the end
    /// ([`Self::end_move`]).
    fn run_plan<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (player, id): (PlayerId, HeroId),
        path: &[Pos],
        plan: Plan<'_>,
        turn: (Weekday, &mut Rng),
        sink: &mut S,
    ) -> AdventureOutcome {
        let (core, part, heroes) = rules;
        let details = details_of(heroes, id);
        let hero = &mut self.heroes[plan.index];
        hero.pos = plan.at;
        hero.movement = plan.points;
        let radius = hero_radius(core, part, details);
        let lands = plan.end.lands();
        let mut from = plan.start;
        for (step, &to) in path[..plan.walked].iter().enumerate() {
            let left = plan.steps.get(step).map_or(plan.points, |&(left, _)| left);
            let landing = lands && step + 1 == path.len();
            let told = (id, details, radius);
            self.tell_step(
                core,
                (player, plan.index),
                told,
                (from, to),
                (left, landing),
                sink,
            );
            from = to;
        }
        let ends = (path, plan.walked, plan.at);
        self.end_move(rules, (player, id, plan.index), ends, plan.end, turn, sink)
    }

    /// A planned step's effects (F5, `move_hero`'s cut, its second part): the tiles around `to`
    /// revealed (ADV-FOG-003), the players that newly see the hero told what they see of it
    /// first (ADV-FOG-004; E24 M5 T11b: its type and boat are fixed during the walk; a landing's
    /// step, `lands`, shows it on land, its boat left on the water, ADV-SEA-003, which a viewer of
    /// the land alone is not told, ADV-FOG-008), then its `HeroStepped`, seen by the players that
    /// see the hero on either of its tiles, with the points left after the step to its owner
    /// alone (MCL-Q39 (a)). The hero faces the step's way first (`hero_move_step` 0x480946). Its
    /// tile and points are its caller's to set.
    // rule: ADV-FOG-003, ADV-FOG-004, ADV-FOG-005, ADV-MOV-017
    #[inline]
    pub(crate) fn tell_step<S: Sink>(
        &mut self,
        core: &Ruleset,
        (player, index): (PlayerId, usize),
        (id, details, radius): (HeroId, Option<&HeroDetails>, u8),
        (from, to): (Pos, Pos),
        (points, lands): (u32, bool),
        sink: &mut S,
    ) {
        self.face(id, (from, to));
        reveal(&mut self.explored[self.map.layer(player)], to, radius);
        let (seen_from, seen_to) = (
            self.viewers(core, player, from),
            self.viewers(core, player, to),
        );
        let newly = seen_to.difference(seen_from);
        if !newly.is_empty() {
            let hero_type = details.map(|details| details.hero_type);
            self.tell_sighted((index, hero_type), (to, !lands), newly, sink);
        }
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::HeroStepped {
                hero: id,
                from: Some(from),
                to: Some(to),
                seen_from,
                seen_to,
                points: Some(points),
                owner: Viewers::NONE.with(player),
            },
            seen_by: seen_from.union(seen_to),
        });
    }

    /// A planned move's end (F5, `move_hero`'s cut, its third part), the hero on `at` after
    /// `walked` steps of `path`: the compromise's cut (the undone passes' reveals and the tile
    /// that stopped it, a guard there attacking), an event's stop (its guard first), a last step
    /// not paid (nothing more) or the path's end (the visit, the guard, the boarding, the landing,
    /// the meeting, the battle), as [`Self::move_hero`] says.
    // rule: ADV-OBJ-003, ADV-MON-006, GAM-MET-001, ADV-MOV-011, ADV-OBJ-007, GAM-TEM-003
    // rule: ADV-SEA-002, ADV-SEA-003
    pub(crate) fn end_move<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (player, id, index): (PlayerId, HeroId, usize),
        (path, walked, at): (&[Pos], usize, Pos),
        end: PlanEnd<'_>,
        (weekday, draws): (Weekday, &mut Rng),
        sink: &mut S,
    ) -> AdventureOutcome {
        let (core, part, heroes) = rules;
        let (visit, guard, landing) = match end {
            PlanEnd::Cut(cut) => {
                // The undone passes' reveals stay, told by no step (decision 407), and the tile
                // that stopped the move shows whatever the radius; the move ends on its last
                // stop node, a guard there attacking (a flyer is at its move's end, 0x48147D),
                // nothing visited.
                let radius = hero_radius(core, part, details_of(heroes, id));
                let explored = &mut self.explored[self.map.layer(player)];
                for &to in &path[walked..cut] {
                    reveal(explored, to, radius);
                }
                reveal(explored, path[cut], 0);
                let outcome = match self.guard_at(part, at) {
                    Some(guard) if walked > 0 => self.visit_monster(rules, id, guard),
                    _ => AdventureOutcome::default(),
                };
                return AdventureOutcome {
                    dropped: path.len() - walked,
                    ..outcome
                };
            }
            PlanEnd::Event(event) => {
                // On a guarded tile the guard visits first (a flyer stopped there is at its
                // move's end for the guard test, 0x48147D) and the event waits for the guard's
                // visit (0x48169D, 0x481741; E08 T63b, `ADV-QUIRK-29`).
                let outcome = match self.guard_at(part, at) {
                    Some(guard) => AdventureOutcome {
                        event_after: Some((id, at)),
                        ..self.visit_monster(rules, id, guard)
                    },
                    None => self.fire_event(rules, (player, id), (event, at), sink),
                };
                return AdventureOutcome {
                    dropped: path.len() - walked,
                    ..outcome
                };
            }
            // The step the points left did not pay: tried, not made, the hero not turned to it
            // (0x480864 comes before the turn, 0x480946).
            PlanEnd::Unpaid => {
                return AdventureOutcome {
                    dropped: path.len() - walked,
                    ..AdventureOutcome::default()
                };
            }
            PlanEnd::Arrive {
                visit,
                guard,
                landing,
            } => (visit, guard, landing),
        };
        // A step toward what is visited from beside is not taken, the hero turned to it.
        if let Some(&beside) = path.get(walked) {
            self.turn_to(core, index, beside, sink);
        }
        // On a guarded tile the guard visits first and the tile's own object waits for it
        // (ADV-MON-006, E08 T103d, decision 279: the original's step tests the guard, 0x48169D,
        // and its walk visits the object after it, 0x4080E9; batch E11's E11-19, E11c's E11-21
        // and E11-22). The game holds the visit as a rest (GAM-DEC-007).
        if let (Some(guard), Some(Meets::Object(_))) = (guard, visit) {
            return AdventureOutcome {
                visit_after: Some(id),
                ..self.visit_monster(rules, id, guard)
            };
        }
        let outcome = match visit {
            None => AdventureOutcome::default(),
            Some(Meets::Object(visit)) => {
                self.visit(rules, (player, id), visit, (weekday, draws), sink)
            }
            Some(Meets::Board(boat)) => {
                self.board(rules, (player, index), boat, sink);
                AdventureOutcome::default()
            }
            Some(Meets::Land(boat)) => {
                let (water, direction) = landing;
                self.land(rules, (player, index), (boat, water, direction), sink);
                AdventureOutcome::default()
            }
            // E10 T3b1 (GAM-TEM-003): a hero of the team is met, an own one's as before
            // (`visit_hero` 0x4A2800: the same team's byte, survey `E10-teams.md` §6).
            Some(Meets::Hero(other)) if self.allied(self.heroes[other].owner, player) => {
                AdventureOutcome {
                    meeting: Some(Meeting {
                        visitor: id,
                        visited: self.heroes[other].id,
                    }),
                    ..AdventureOutcome::default()
                }
            }
            Some(Meets::Hero(defender)) => AdventureOutcome {
                battle: Some(self.battle_start(part, index, defender)),
                ..AdventureOutcome::default()
            },
        };
        // On a tile without an object the guard's visit is the step's, a landing's after the
        // landing (its tile's guards attack once the hero is on land, `hero_lands_from_boat`'s
        // guard_attack; E08 T73). A step that does not enter tests no guard (T20b3a), nor a
        // boarding.
        let mut outcome = match guard {
            None => outcome,
            Some(guard) => self.visit_monster(rules, id, guard),
        };
        // E10 T10b1b (design note §26): the walk visits the object its last step returned, a
        // hero, a boat or a coast too (0x4080E9), and the scenario's tests follow the visit.
        outcome.moments.visit = visit.map(|_| id);
        outcome
    }

    /// The hero at `index` turned to `beside`, a neighbour of its tile it visits without stepping
    /// onto it (ADV-MOV-017: the original's step turns the hero before it asks what stands there,
    /// `hero_move_step` 0x480946): told to the players that see it when it faces another way than
    /// before ([`AdventureEventKind::HeroTurned`]).
    // rule: ADV-MOV-017
    fn turn_to<S: Sink>(&mut self, core: &Ruleset, index: usize, beside: Pos, sink: &mut S) {
        let hero = &self.heroes[index];
        let (id, owner, pos) = (hero.id, hero.owner, hero.pos);
        if self.face(id, (pos, beside)) {
            let facing = self.facing(id);
            sink.emit(AdventureEvent {
                kind: AdventureEventKind::HeroTurned { hero: id, facing },
                seen_by: self.viewers(core, owner, pos),
            });
        }
    }

    /// The monster that guards `pos`, by object index (an added one's too), if one does
    /// (ADV-MON-005, E08 T20a2b; survey `E08-battles.md` §2.1, the original's 0x41A460): the 3 × 3
    /// block around `pos` on its level, clipped to the map, column by column from the left and
    /// each column from the top, leaving out the row above when `pos`'s object is not visited
    /// from above (ADV-OBJ-004); the first tile whose object (the last still on the map visited
    /// from it, ADV-OBJ-003) is a monster, on water if and only if `pos` is. Computed from the
    /// live presence, so a removed monster guards nothing and an added one guards as a placed one.
    // rule: ADV-MON-005
    pub fn guard_of(&self, part: &AdventureRuleset, pos: Pos) -> Option<usize> {
        self.guard_at(part, pos).map(|(index, _)| index)
    }

    /// [`Self::guard_of`] with the guard's object type.
    pub(crate) fn guard_at(
        &self,
        part: &AdventureRuleset,
        pos: Pos,
    ) -> Option<(usize, ObjectTypeId)> {
        if !self.may_guard(pos) {
            return None;
        }
        let water = |at: Pos| {
            matches!(
                part.passage(self.map.at(at).terrain),
                Some(Passage::Water(_))
            )
        };
        let skip_above = self.closed_above(part, pos);
        let at_water = water(pos);
        for dx in -1i16..=1 {
            for dy in -1i16..=1 {
                if skip_above && dy == -1 {
                    continue;
                }
                let (Some(x), Some(y)) =
                    (pos.x.checked_add_signed(dx), pos.y.checked_add_signed(dy))
                else {
                    continue;
                };
                let tile = Pos::new(x, y, pos.level);
                if self.map.tile(tile).is_none() || water(tile) != at_water {
                    continue;
                }
                if let Some((index, id, ty)) = self.tile_object(part, tile)
                    && matches!(ty.kind, ObjectKind::Monster { .. })
                {
                    return Some((index, id));
                }
            }
        }
        None
    }

    /// The battle the hero at `attacker` starts by visiting the hero at `defender` (indices among
    /// the heroes on the map; GAM-BAT-004, E08 T19a): both sides as they stand, fought at the
    /// defender's tile ([`Self::battle_at`]).
    fn battle_start(
        &self,
        part: &AdventureRuleset,
        attacker: usize,
        defender: usize,
    ) -> BattleStart {
        let defending = &self.heroes[defender];
        self.battle_at(
            part,
            &self.heroes[attacker],
            Defender::Hero(defending.combatant()),
            defending.pos,
        )
    }

    /// The battle `attacker`, a hero on the map, starts against `defender` at `tile` (GAM-BAT-001,
    /// E08 T19a): fought where [`Self::battle_ground`] says; since E08 T54 with the battlefield
    /// picture's variant of the tile's surroundings ([`Self::background`], GAM-BAT-011) and the
    /// special ground of the attacking hero's own tile ([`Self::special_ground`], GAM-BAT-013);
    /// since E08 T74b at sea when either side's hero is in a boat ([`Self::sea_battle_ground`]:
    /// the attacker, or a defending hero; a monster, an event's or a pile's guards never are).
    pub(crate) fn battle_at(
        &self,
        part: &AdventureRuleset,
        attacker: &HeroOnMap,
        defender: Defender,
        tile: Pos,
    ) -> BattleStart {
        let afloat = |hero: Option<&HeroOnMap>| u8::from(hero.is_some_and(|h| h.boat.is_some()));
        let defending = match &defender {
            Defender::Hero(combatant) => self.hero(combatant.hero),
            _ => None,
        };
        let boats = afloat(Some(attacker)) + afloat(defending);
        let (terrain, battlefield) = self.sea_battle_ground(part, tile, boats);
        BattleStart {
            attacker: attacker.combatant(),
            defender,
            tile,
            terrain,
            battlefield,
            background: self.background(tile),
            attacker_ground: self.special_ground(part, attacker.pos),
            town: None,
            newly: Viewers::NONE,
        }
    }

    /// Where a battle at `pos` is fought (GAM-BAT-001, E08 T19a), in the original's order (survey
    /// `E04c-battlefields.md` §4; the ruleset part's [`crate::BattleTerrains`]): underground on its
    /// terrain, else on a coast tile (the map's flag) on the coast's terrain and battlefield, else
    /// on the tile's terrain without a special battlefield. Without the part's battle terrains,
    /// always the last. Then a special ground on the tile ([`Self::special_ground`]) replaces the
    /// battlefield, the coast's too, and keeps the terrain (ADV-GRD-001, E08 T20a2a).
    // rule: GAM-BAT-001, ADV-GRD-001
    pub fn battle_ground(
        &self,
        part: &AdventureRuleset,
        pos: Pos,
    ) -> (TerrainId, Option<ContentKey>) {
        let (terrain, field) = match part.params().battle_terrains() {
            Some(battle) if pos.level > 0 => (battle.underground, None),
            Some(battle) if self.map.is_coast(pos) => {
                (battle.coast, Some(battle.coast_battlefield.clone()))
            }
            _ => (self.map.at(pos).terrain, None),
        };
        (terrain, self.special_ground(part, pos).or(field))
    }

    /// Where a battle at `pos` is fought when `boats` of its two sides' heroes are in boats
    /// (GAM-BAT-001, E08 T74b; survey `E08-sea.md` §7.1, increment 8's design note §13): with one,
    /// on the part's sea terrain and its deck; with both (2 or more), on the sea terrain and its
    /// two boats. This comes first, before the underground: the original's
    /// `battle_setup_battlefield` (0x4643B0) tests either side's hero for the in-boat bit after a
    /// siege only (water and the ship flag; its picture with both the boats', batch E8's E8-11 and
    /// E8-12). A special ground on the tile then replaces the battlefield and keeps the sea
    /// terrain, as on land (ADV-GRD-001; none lies on water in the shipped maps). With no hero in a
    /// boat, or without the part's battle terrains, [`Self::battle_ground`].
    // rule: GAM-BAT-001
    pub fn sea_battle_ground(
        &self,
        part: &AdventureRuleset,
        pos: Pos,
        boats: u8,
    ) -> (TerrainId, Option<ContentKey>) {
        match part.params().battle_terrains() {
            Some(battle) if boats > 0 => {
                let field = if boats > 1 {
                    &battle.boats
                } else {
                    &battle.deck
                };
                (
                    battle.sea,
                    self.special_ground(part, pos).or(Some(field.clone())),
                )
            }
            _ => self.battle_ground(part, pos),
        }
    }

    /// The special battlefield of the special ground on `pos`, if any (ADV-GRD-001, E08 T20a2a):
    /// the last ground in map order whose picture lies on the tile (the original walks the tile's
    /// draw list from the top, 0x4FCE20). Since E08 T54 also the attacking hero's own tile's
    /// (GAM-BAT-013: the original's computer values a hero's spells at its own tile's mastery,
    /// `tile_spell_field` 0x4FCF40, which names only the grounds that raise masteries; the others
    /// raise none, so the battle values them alike). The static map's objects only: no object
    /// added in play is a ground (E08 T85a's audit).
    // rule: ADV-GRD-001, GAM-BAT-013
    pub fn special_ground(&self, part: &AdventureRuleset, pos: Pos) -> Option<ContentKey> {
        self.map.objects().iter().rev().find_map(|object| {
            match object.object_type.and_then(|id| part.object_type(id)) {
                Some(ObjectType {
                    kind: ObjectKind::Ground { battlefield, .. },
                    ..
                }) if object.lies_on(pos) => Some(battlefield.clone()),
                _ => None,
            }
        })
    }

    /// The battlefield picture's variant of a battle at `pos` (GAM-BAT-011, E08 T54; the
    /// original's 0x41ADB0): over the tiles within [`BACKGROUND_RADIUS`] of `pos` on its level,
    /// clipped to the map, the scenery each tile records ([`Self::tile_sceneries`]), 0 when dead
    /// vegetation outnumbers both the trees and the mountains, 1 when the mountains outnumber both
    /// the trees and the dead vegetation, else 2 (an empty surrounding too). For viewers: no rule
    /// reads it.
    // rule: GAM-BAT-011
    pub fn background(&self, pos: Pos) -> u8 {
        let (mut trees, mut mountains, mut dead) = (0u8, 0u8, 0u8);
        for scenery in self.tile_sceneries(pos) {
            match scenery {
                Scenery::Tree => trees += 1,
                Scenery::Mountain => mountains += 1,
                Scenery::DeadVegetation => dead += 1,
                Scenery::Other | Scenery::Ownable => {}
            }
        }
        if dead > trees && dead > mountains {
            0
        } else if mountains > trees && mountains > dead {
            1
        } else {
            2
        }
    }

    /// The scenery each tile within [`BACKGROUND_RADIUS`] of `pos` records (GAM-BAT-011; survey
    /// `E08-objects.md` §2.5, the original's 0x505610 on each tile), in no particular order: of
    /// the objects still on the map, the topmost — taken as the last in map order, as for visits
    /// — visited from the tile, else the topmost ownable one blocking it, else the topmost one
    /// blocking it; a tile without any records [`Scenery::Other`]. Heroes are no objects here, as
    /// they take no tile in the original. One pass over the objects, whose masks reach at most
    /// [`TileMask::COLUMNS`] − 1 columns left of and [`TileMask::ROWS`] − 1 rows above their
    /// anchors. The static map's objects only (E08 T85a's audit, increment 9's design note §19):
    /// an object added in play is a monster on a tile no other object still on the map covers
    /// (ADV-MON-014) and records [`Scenery::Other`], as the tile records without it.
    fn tile_sceneries(&self, pos: Pos) -> impl Iterator<Item = Scenery> {
        const SIDE: usize = 2 * BACKGROUND_RADIUS as usize + 1;
        // Per tile of the square, the walk that took it (1 visited from, 2 an ownable object
        // blocking it, 3 any object blocking it; 4 none yet) and its object's scenery.
        let mut taken = [[(4u8, Scenery::Other); SIDE]; SIDE];
        let left = pos.x.saturating_sub(BACKGROUND_RADIUS);
        let top = pos.y.saturating_sub(BACKGROUND_RADIUS);
        let right = pos
            .x
            .saturating_add(BACKGROUND_RADIUS)
            .min(self.map.width().saturating_sub(1));
        let bottom = pos
            .y
            .saturating_add(BACKGROUND_RADIUS)
            .min(self.map.height().saturating_sub(1));
        let reach = |low: u16, high: u16, extent: u8, at: u16| {
            at >= low && at <= high.saturating_add(u16::from(extent) - 1)
        };
        for (index, object) in self.map.objects().iter().enumerate().rev() {
            let anchor = object.anchor;
            if anchor.level != pos.level
                || !reach(left, right, TileMask::COLUMNS, anchor.x)
                || !reach(top, bottom, TileMask::ROWS, anchor.y)
                || self.is_removed(index)
            {
                continue;
            }
            for y in top..=bottom {
                for x in left..=right {
                    let tile = Pos::new(x, y, pos.level);
                    let (blocks, visited) = object.covers(tile);
                    let walk = if visited {
                        1
                    } else if blocks && object.scenery == Scenery::Ownable {
                        2
                    } else if blocks {
                        3
                    } else {
                        continue;
                    };
                    let slot = &mut taken[usize::from(y - top)][usize::from(x - left)];
                    // The objects come topmost first: a later one takes a tile only by an
                    // earlier walk.
                    if walk < slot.0 {
                        *slot = (walk, object.scenery);
                    }
                }
            }
        }
        let (columns, rows) = (usize::from(right - left) + 1, usize::from(bottom - top) + 1);
        taken
            .into_iter()
            .take(rows)
            .flat_map(move |row| row.into_iter().take(columns))
            .map(|(_, scenery)| scenery)
    }

    /// Applies a battle's outcome to its heroes on the map (ADR-0017 point 11; GAM-BAT-002,
    /// GAM-BAT-003, E08 T19a), in the order given: a hero with an army keeps it as its army (its
    /// survivors by slot: at least one stack, the caller's check), a hero without one leaves the
    /// map, told to its owner and the players that see its tile (ADV-FOG-004) as
    /// [`AdventureEventKind::HeroRemoved`]; since E08 T74b a hero in a boat takes its boat with it
    /// ([`Self::remove_boat`], ADV-SEA-006), and a winner in a boat stays in it. Since E09 T28b2 a
    /// town's garrison hero that defended its siege ends it in its town
    /// ([`Self::end_town_hero_battle`]: an empty army kept, `TWN-QUIRK-11`). Infallible: a hero
    /// neither on the map nor in a garrison is skipped. Returns the heroes that left, in the order
    /// given, each as it stood before the battle's end (its army the one it fought with, its
    /// formation, tactics flag and points; its marks gone, its boat freed): since E09 T38b1 the
    /// game's leave (the town lane's, `cross-lane`; TWN-TAV-006) makes its away record of them.
    // rule: GAM-BAT-002, GAM-BAT-003, ADV-SEA-006, TWN-SIE-001
    pub fn end_battle<S: Sink>(
        &mut self,
        core: &Ruleset,
        heroes: &[(HeroId, Option<&[ArmyStack]>)],
        sink: &mut S,
    ) -> Vec<HeroOnMap> {
        let mut left = Vec::new();
        for &(id, army) in heroes {
            let Ok(index) = self.heroes.binary_search_by_key(&id, |h| h.id) else {
                left.extend(self.end_town_hero_battle(id, army, sink));
                continue;
            };
            match army {
                Some(army) => self.heroes[index].army = army.to_vec(),
                None => left.push(self.remove_at(core, index, sink)),
            }
        }
        left
    }

    /// Takes `player`'s hero `hero` off the map (GAM-MAN-003, the dismissal; since E09 T38b2, the
    /// town lane's, `cross-lane`): as a battle's hero without an army ([`Self::end_battle`]): its
    /// marks gone, told to its owner and the players that see its tile (ADV-FOG-004) as
    /// [`AdventureEventKind::HeroRemoved`], its boat freed ([`Self::remove_boat`], ADV-SEA-006).
    /// Returns the hero as it stood; none (nothing changed) for a hero that is not `player`'s on
    /// the map. The game checks the dismissal's rules first.
    // rule: GAM-MAN-003, ADV-SEA-006
    pub fn remove_hero<S: Sink>(
        &mut self,
        core: &Ruleset,
        (player, hero): (PlayerId, HeroId),
        sink: &mut S,
    ) -> Option<HeroOnMap> {
        let index = self.heroes.binary_search_by_key(&hero, |h| h.id).ok()?;
        (self.heroes[index].owner == player).then(|| self.remove_at(core, index, sink))
    }

    /// Removes the hero at `index` of the heroes on the map: its marks gone, `HeroRemoved` told to
    /// its owner and the players that see its tile, its boat freed with it.
    fn remove_at<S: Sink>(&mut self, core: &Ruleset, index: usize, sink: &mut S) -> HeroOnMap {
        let mut hero = self.heroes.remove(index);
        // rule: GAM-HER-003
        leave_list(&mut self.heroes, &mut hero);
        let id = hero.id;
        self.leave_marks(id);
        self.face_right(id);
        let seen_by = self.viewers(core, hero.owner, hero.pos);
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::HeroRemoved {
                hero: id,
                pos: hero.pos,
            },
            seen_by,
        });
        if let Some(boat) = hero.boat {
            self.remove_boat((id, boat, hero.pos), seen_by, sink);
        }
        hero
    }

    /// Adds creatures a battle raised to a hero's army (GAM-BAT-006, E08 T19a2b; a hero's
    /// Necromancy after its side won): `count` of `creature`, at most a stack's most (ADV-ARM-007,
    /// E08 T50), join its first stack of that creature that takes them within the most, else a
    /// new stack in its first free slot; if neither is possible (a full army without such a
    /// stack), ⌈2 · that count / 3⌉ of the creature's first upgrade join its first stack of the
    /// upgrade, if it takes them within the most; else none join. Returns the creature and the
    /// count that joined, `None` when none did, `count` was 0 or the hero is not on the map. The
    /// original's `necromancy_add_raised` (0x469F20): `army_add_stack` (0x44ACE0), then once the
    /// upgrade (0x47B1A0) at (2c + 2) / 3; its exception for the four elementals (112 to 115, no
    /// upgrade while a game flag is off) is not modelled, as no hero raises them. Since E09 T28b2
    /// a garrison hero that won its town's siege raises into its army too.
    // rule: GAM-BAT-006, ADV-ARM-007
    pub fn raise(
        &mut self,
        core: &Ruleset,
        part: &AdventureRuleset,
        hero: HeroId,
        (creature, count): (CreatureTypeId, u32),
    ) -> Option<(CreatureTypeId, u32)> {
        let most = part.params().max_stack_count();
        let rules = (part.params().army_slots(), most);
        let army = &mut self.hero_or_held_mut(hero)?.army;
        let count = count.min(most);
        if count == 0 {
            return None;
        }
        if monsters::add_stack(army, rules, creature, count) {
            return Some((creature, count));
        }
        let upgrade = core.upgrades(creature).first().copied()?;
        // ⌈2c / 3⌉ = (2c + 2) / 3, exact in 64 bits and below 2^32 again.
        let fewer = u32::try_from((u64::from(count) * 2).div_ceil(3)).unwrap_or(u32::MAX);
        let stack = army
            .iter_mut()
            .find(|s| s.creature == upgrade && fewer <= most.saturating_sub(s.count))?;
        stack.count += fewer;
        Some((upgrade, fewer))
    }

    /// An object's visit by `player`'s hero `hero`, by what its kind does ([`Effect`]). A pickup
    /// (ADV-PIK-001, ADV-PIK-003): the visitor's owner gains its contents, and it leaves the map
    /// ([`Self::take_object`], ADV-OBJ-005); a guarded pile's guards ask first or fight
    /// ([`Self::visit_pile`], ADV-PIK-004, E08 T21a). A Cartographer (ADV-VIS-001, E08 T14b): an offer of
    /// its reveal for its price, unless the player has bought its type; the game opens it if the
    /// player can pay (ADR-0017 point 10). An observatory (ADV-VIS-002, T15a): the tiles within its
    /// radius of the visited tile, on its level, explored for the player, told to it alone with
    /// the number it had not explored, at every visit. A Keymaster's tent (ADV-VIS-003): its key
    /// for the player, told to it alone, unless it holds it (then nothing, no event). A border
    /// guard (ADV-VIS-004): for a holder of its key an offer to pass, without a price; for another
    /// player nothing (the original's message is not modelled). A border gate (ADV-VIS-005, E08
    /// T15b), visited by a player without its key (its holders cross it, [`Self::visit_at`]):
    /// nothing, as the guard's (the original's message is not modelled). A wandering monster
    /// (ADV-MON-007, E08 T20b1): its answer to the hero ([`Self::visit_monster`]). Since E08
    /// T62a increment 7's pickups, teachers and finds (`rewards.rs`): a treasure chest
    /// ([`Self::visit_chest`]), an artifact or a Spell Scroll ([`Self::visit_artifact`]), a
    /// once-per-hero gift ([`Self::visit_gift`]), a Shrine, a Witch Hut, a Scholar, a University
    /// and a find. Since E08 T74a the sea's finds, which leave the map once searched, and a
    /// message (the Ocean Bottle, ADV-PIK-017; the original's 0x4A9AFA, survey `E08-sea.md`
    /// §8.5): read by the visitor's owner alone ([`AdventureEventKind::MessageRead`]; a computer's
    /// hero as a human's, `ADV-QUIRK-30` not reproduced), then, when it leaves, taken off the map;
    /// nothing given, no question. Since E08 T84a a mine ([`Self::visit_mine`]), since T84b1 a
    /// Lighthouse ([`Self::visit_lighthouse`]) and a weekly object ([`Self::visit_weekly`]), since
    /// T84b2 a Shipyard ([`Self::visit_shipyard`]), since T95a1 a dwelling
    /// ([`Self::visit_dwelling`]) and a Refugee Camp ([`Self::visit_refugee_camp`]). Since E09
    /// T8a2 a town ([`Self::visit_town`]: entered, or captured; since T8b2a besieged from the tile
    /// before). Since E08 T105a1 a monolith ([`Self::visit_monolith`]) and a Subterranean Gate
    /// ([`Self::visit_gate`]), whose visit is the jump; `draws` is the visitor's stream, from
    /// which a monolith's exit is drawn (ADV-TEL-003). Since T105a2 a Whirlpool
    /// ([`Self::visit_whirlpool`]): its loss, then the jump with the hero's boat. Since T105b1 a
    /// jump's exit under a hero gives the meeting or the battle with the held jump. Since T114a1 a
    /// garrison ([`Self::visit_garrison`]): its battle at once, or its flag. Since T115b the
    /// fifteen bonus visitables (`visitables.rs`, ADV-BON-002 to -008): the `bonus` kinds by
    /// `weekday`, the day of the week ([`Self::visit_bonus`]), the Fountain of Fortune
    /// ([`Self::visit_fortune`]), the Magic Well and the Magic Spring ([`Self::visit_well`],
    /// [`Self::visit_spring`]), the Stables ([`Self::visit_stables`]) and the Sirens
    /// ([`Self::visit_sirens`]). Since T124b2 a creature bank ([`Self::visit_bank`]: an attack
    /// kind's marks and question unless looted, a search kind's question). Since E09 T39a the
    /// map's Tavern (ADV-VIS-007: its visit, [`AdventureOutcome::tavern`], the game's tavern
    /// decision) and the Den of Thieves (ADV-VIS-008: entered; its Thieves' Guild from T39b).
    /// Since E08 T133a2 a market (ADV-MKT-001: entered, its window at every visit,
    /// [`AdventureOutcome::service`]). Since E12 T7 the Sign and since E12 T8a the Sanctuary
    /// (ADV-OBJ-009, ADV-OBJ-010): their message read by the visitor's owner, as the bottle's.
    /// Since E12 T15a a Seer's Hut (ADV-QST-004: its text, check and question,
    /// [`Self::visit_quest`]), the deadline by `weekday`'s day number (ADV-QST-006). Since E12
    /// T24b an Eye of the Magi (ADV-INF-001: its message, as the Sign's) and a Hut of the Magi
    /// (ADV-INF-002: the tiles around every Eye, [`Self::visit_hut_of_the_magi`]). Since E12 T25 a
    /// Cover of Darkness (ADV-INF-003: its message, then its disk in
    /// [`AdventureOutcome::cover`] for the game's [`Self::hide_visited`]).
    // rule: ADV-PIK-001, ADV-PIK-003, ADV-OBJ-005, ADV-VIS-001, ADV-VIS-002, ADV-VIS-003, ADV-VIS-004
    // rule: ADV-VIS-005, ADV-PIK-004, ADV-PIK-017, ADV-DWL-004, ADV-RFG-001, ADV-BON-002
    // rule: ADV-BNK-003, ADV-VIS-007, ADV-VIS-008, ADV-INF-003
    fn visit<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (player, hero): (PlayerId, HeroId),
        visit: StepVisit<'_>,
        (weekday, draws): (Weekday, &mut Rng),
        sink: &mut S,
    ) -> AdventureOutcome {
        let core = rules.0;
        let object = (visit.object, visit.object_type);
        let anchor = self.object_at(visit.object).anchor;
        let visited = (visit.object, visit.object_type, anchor);
        let offer = |kind| Offer {
            hero,
            object_type: visit.object_type,
            anchor,
            kind,
        };
        let mut outcome = AdventureOutcome::default();
        match visit.effect {
            Effect::Pickup => outcome = self.visit_pile(core, rules.1, hero, object, sink),
            // The original's order: the kind bought first, its own box (0x4A8A2F, ADVEVENT 24),
            // then the price (the game's: `OfferRefused`, 28; E24 L5b, `MCL-STUB-166`).
            Effect::Chart(_) if self.has_bought(player, visit.object_type) => {
                Self::nothing((player, hero), visited, NothingWhy::Visited, sink);
            }
            Effect::Chart(price) => {
                outcome.offer = Some(offer(OfferKind::Reveal {
                    price: price.to_vec(),
                }));
            }
            Effect::Reveal(radius) => {
                let grid = &mut self.explored[self.map.layer(player)];
                let before = grid.count();
                reveal(grid, visit.tile, radius);
                sink.emit(AdventureEvent {
                    kind: AdventureEventKind::TilesRevealed {
                        object_type: visit.object_type,
                        count: grid.count() - before,
                    },
                    seen_by: Viewers::NONE.with(player),
                });
            }
            // E12 T24b: a Hut of the Magi's reveal around every Eye (`information.rs`).
            Effect::RevealEyes(radius) => {
                self.visit_hut_of_the_magi(rules.1, player, (visit.object_type, radius), sink);
            }
            Effect::Tent(key) => {
                if !self.has_key(player, key) {
                    let flags = self.flags.get_or_insert_with(Arc::default);
                    Arc::make_mut(flags).give_key(player, key);
                    sink.emit(AdventureEvent {
                        kind: AdventureEventKind::KeyGained { key },
                        seen_by: Viewers::NONE.with(player),
                    });
                }
            }
            Effect::Guard(key) => {
                outcome.offer = self.has_key(player, key).then(|| offer(OfferKind::Pass));
            }
            Effect::Gate(_) => {}
            Effect::Monster => outcome = self.visit_monster(rules, hero, object),
            Effect::Chest(chest) => outcome = self.visit_chest(rules, hero, object, chest, sink),
            Effect::Artifact => outcome = self.visit_artifact(rules, hero, object, sink),
            Effect::Gift(gift) => {
                outcome = self.visit_gift(rules, (player, hero), object, gift, sink);
            }
            Effect::Shrine => outcome = self.visit_shrine(rules, (player, hero), object, sink),
            Effect::WitchHut => outcome = self.visit_witch_hut(rules, (player, hero), object, sink),
            Effect::Scholar => outcome = self.visit_scholar(rules, hero, object, sink),
            Effect::University(price) => {
                outcome = self.visit_university(rules.1, (player, hero), object, (price, sink));
            }
            Effect::Find(find) => {
                outcome = self.visit_find(rules, (player, hero), object, find, sink);
            }
            Effect::Mine => {
                outcome = self.visit_mine((core, rules.1), (player, hero), object, sink);
            }
            Effect::Lighthouse => {
                outcome.flagged_mine = self.visit_lighthouse((core, rules.1), player, object, sink);
            }
            Effect::Weekly => outcome = self.visit_weekly(player, object, sink),
            Effect::Shipyard(price) => {
                outcome = self.visit_shipyard((core, rules.1), (player, hero), object, price, sink);
            }
            Effect::Dwelling(creatures) => {
                outcome =
                    self.visit_dwelling((core, rules.1), (player, hero), object, creatures, sink);
            }
            Effect::Camp => outcome = self.visit_refugee_camp((player, hero), object, sink),
            Effect::Town => {
                outcome = self.visit_town(rules.1, (player, hero), (visit.object, visit.mode));
            }
            Effect::Monolith { channel, way } => {
                let visit = (visit, (channel, way));
                outcome = self.visit_monolith(rules, (player, hero), visit, draws, sink);
            }
            Effect::SubterraneanGate => {
                outcome = self.visit_gate(rules, (player, hero), visit, sink);
            }
            Effect::Whirlpool(divisor) => {
                let visit = (visit, divisor);
                outcome = self.visit_whirlpool(rules, (player, hero), visit, draws, sink);
            }
            Effect::Garrison => {
                outcome = self.visit_garrison((core, rules.1), (player, hero), object, sink);
            }
            Effect::Bonus {
                mark,
                days,
                points,
                drain,
            } => {
                let bonus = (mark, days[weekday.index()]);
                let visitor = (player, hero);
                self.visit_bonus(rules.1, visitor, visited, bonus, (points, drain), sink);
            }
            Effect::Fortune(mark) => {
                self.visit_fortune(rules.1, (player, hero), visited, mark, sink);
            }
            Effect::Well => outcome = self.visit_well(rules, (player, hero), visited, sink),
            Effect::Spring => {
                outcome = self.visit_spring(rules, (player, hero), (visited, visit.tile), sink);
            }
            Effect::Stables { points, from, to } => {
                self.visit_stables((player, hero), visited, (points, from, to), sink);
            }
            Effect::Sirens { mark, keep } => {
                outcome = self.visit_sirens((player, hero), visited, (mark, keep), sink);
            }
            Effect::Bank(bank) => {
                outcome = self.visit_bank(rules.1, (player, hero), object, bank, sink);
            }
            // rule: ADV-VIS-007
            Effect::Tavern => {
                outcome.tavern = Some(TavernVisit {
                    hero,
                    object_type: visit.object_type,
                    anchor,
                    entrance: visit.tile,
                });
            }
            // rule: ADV-VIS-008
            Effect::DenOfThieves => outcome.thieves_guild = true,
            // rule: ADV-PRI-002
            Effect::Prison => {
                let held = self.object_at(visit.object).resolved.prisoner();
                outcome.prison = held.map(|(prisoner, ..)| PrisonVisit {
                    hero,
                    index: visit.object,
                    entrance: visit.tile,
                    prisoner,
                });
            }
            // rule: ADV-OBJ-008
            Effect::Empty => {}
            // rule: ADV-MKT-001
            Effect::Market => {
                outcome.service = Some(ServiceVisit::Market(MarketVisit {
                    hero: Some(hero),
                    place: MarketPlace::Object {
                        index: visit.object,
                        object_type: visit.object_type,
                        anchor,
                    },
                }));
            }
            // rule: ADV-ALT-001, ADV-BON-009
            Effect::Altar => {
                self.mark_kind(rules.1, player, visit.object_type, sink);
                let screens = altar::screens((core, rules.1, rules.2), hero);
                outcome.service = screens.map(|_| {
                    ServiceVisit::Altar(AltarVisit {
                        hero,
                        index: visit.object,
                        object_type: visit.object_type,
                        anchor,
                    })
                });
            }
            // rule: ADV-HFT-001, ADV-BON-009
            Effect::HillFort => {
                self.mark_kind(rules.1, player, visit.object_type, sink);
                outcome.service = Some(ServiceVisit::HillFort(HillFortVisit {
                    hero,
                    index: visit.object,
                    object_type: visit.object_type,
                    anchor,
                }));
            }
            // rule: ADV-WMF-001
            Effect::Factory(factory) => outcome = self.ask_factory(hero, object, factory),
            Effect::PandoraBox => outcome = self.ask(hero, object, OfferKind::OpenBox),
            Effect::Quest => {
                outcome = self.visit_quest(rules, (player, hero), object, weekday, sink);
            }
            Effect::Pyramid => outcome = self.ask(hero, object, OfferKind::SearchPyramid),
            // rule: ADV-PIK-017, ADV-OBJ-009, ADV-OBJ-010
            // E09 T80a: an Obelisk's marks (`obelisks.rs`).
            Effect::Obelisk => self.visit_obelisk((player, hero), visited, sink),
            // E12 T8a: a Sanctuary's visit tells its message as a Sign's (case 56, 0x4A9D68; E12's
            // increment 1 design note §2), every visit, and nothing else; since E12 T24b an Eye of
            // the Magi's too (case 20, 0x4A8E8C; E12's increment 3 design note §37): its kind's
            // effect is the Sign's, its type tells the message apart. Since E12 T25 a Cover of
            // Darkness's (case 13, 0x4A8CAC; §39): its message, then its disk for the game to hide
            // (`AdventureOutcome::cover`, `hide_visited`), whose re-reveal reads every town's sight.
            // rule: ADV-INF-001, ADV-INF-003
            Effect::Message(_) | Effect::Sanctuary | Effect::Hide(_) => {
                sink.emit(AdventureEvent {
                    kind: AdventureEventKind::MessageRead {
                        hero,
                        object_type: visit.object_type,
                        anchor,
                    },
                    seen_by: Viewers::NONE.with(player),
                });
                match visit.effect {
                    Effect::Message(true) => self.take_object(core, object, sink),
                    Effect::Hide(radius) => outcome.cover = Some((visit.tile, radius)),
                    _ => {}
                }
            }
        }
        // rule: GAM-VIC-005, GAM-VIC-006
        // E10 T10b1b: every object visit is a test moment at its end (`visit_and_update`
        // 0x4AAAA0, `hero_visit_here` 0x4ACCA0 after `visit_object`; design note §26).
        outcome.moments.visit = Some(hero);
        outcome
    }

    /// The visit of the entered object at `player`'s hero `hero`'s tile, held while the monster
    /// guarding the tile visited the hero (ADV-MON-006, GAM-DEC-007; E08 T103d, decision 279;
    /// [`AdventureOutcome::visit_after`]): once the guard's visit is over (its offer answered, its
    /// battle and the levels it gave), the object visited from the hero's tile as it stands now
    /// ([`Self::visit_at`]) is visited as after the step ([`Self::visit`]): a mine flagged, a
    /// Learning Stone's experience given after the won battle (batch E11c's E11-21, E11-22). The
    /// hero is still on the tile it entered (its owner had an open decision until now, so it did
    /// not move); nothing for a hero the guard's battle took off the map or another player's,
    /// nor when no object is visited from the tile any more. `draws` is the visitor's owner's
    /// stream, as for [`Self::apply`]: a teleporter's jump after its guard draws its exit from it
    /// (ADV-TEL-003, E08 T105a1).
    // rule: ADV-MON-006
    pub fn visit_held<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        (player, hero): (PlayerId, HeroId),
        turn: (Weekday, &mut Rng),
        sink: &mut S,
    ) -> AdventureOutcome {
        let tile = self
            .hero(hero)
            .filter(|h| h.owner == player)
            .map(|h| h.pos)
            .filter(|&at| self.live(at, self.map.at(at)).visitable);
        match tile.and_then(|at| self.visit_at(rules.1, player, at)) {
            // The hero's tile is its move's end: a garrison of its team is visited there too
            // (ADV-GAR-004).
            Some(visit) if visit.visited_at_end() => {
                self.visit(rules, (player, hero), visit, turn, sink)
            }
            _ => AdventureOutcome::default(),
        }
    }

    /// Takes the object at `index` of the static map, of type `object_type`, off the map
    /// ([`Self::remove_object`], ADV-OBJ-005), told to the players that see it there, by its type
    /// and anchor.
    fn take_object<S: Sink>(
        &mut self,
        core: &Ruleset,
        (index, object_type): (usize, ObjectTypeId),
        sink: &mut S,
    ) {
        let object = self.object_at(index);
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::ObjectRemoved {
                object_type,
                anchor: object.anchor,
            },
            seen_by: self.object_viewers(core, object),
        });
        self.remove_object(index);
    }

    /// Whether `offer` still stands (ADR-0017 point 10): its object is still on the map. A border
    /// guard may have left it since the offer opened, passed by another player of the same turn
    /// group (E08 T15a); a Cartographer never leaves it, and nothing of its owner's but its answer
    /// runs while an offer is open (ADR-0017 point 6). A Shipyard's boat offer (ADV-SHY-002, E08
    /// T84b2) also needs its boat tile still free: another player's boat may end on it meanwhile.
    /// A quest's question (E12 T15a) needs its quest still held: another player may complete it.
    pub fn offer_stands(&self, offer: &Offer) -> bool {
        self.offer_object(offer)
            .is_some_and(|index| match offer.kind {
                OfferKind::Boat { .. } => self.boat_site(index).is_ok(),
                OfferKind::Quest { .. } => self.quest_held(index),
                _ => true,
            })
    }

    /// The object `offer` names, if it is still on the map: the last in map order still on the
    /// map with the offer's type and anchor (the one its visit concerned: a step visits the last
    /// such object, [`Self::tile_object`]; no shipped map has two typed objects of one type on one
    /// anchor, `crates/h3-map/examples/original_data.rs`).
    fn offer_object(&self, offer: &Offer) -> Option<usize> {
        self.object_named(offer.object_type, offer.anchor)
    }

    /// Accepts `offer`, made to `player` by a visit (ADR-0017 point 10: the game has checked that
    /// it still stands, [`Self::offer_stands`], and paid its price). A Cartographer's
    /// (ADV-VIS-001): every tile of the map, on every level, whose terrain is among the
    /// Cartographer's terrains becomes explored for `player`, told to it alone with the number of
    /// tiles it had not explored, and the player has bought the type, so no later visit of an
    /// object of the type makes it an offer; it was made for a type the player had not bought, and
    /// while it is open nothing of the player's but its answer runs (ADR-0017 point 6) and no other
    /// player's command buys for it. A border guard's (ADV-VIS-004, E08 T15a): the guard leaves the
    /// map for everyone ([`Self::take_object`]). A wandering monster's offer to join, for free or
    /// for its price (ADV-MON-008, E08 T20b1): the group joins the hero's army and the monster
    /// leaves the map; its treasure is the outcome's gains ([`Self::join`]). Its offer to flee:
    /// the hero fights it (ADV-MON-008; [`Self::pursue`]). A guarded pile's question (ADV-PIK-004,
    /// E08 T21a): the hero fights its guards as they stand, or picks it up when none stand any
    /// more ([`Self::fight_or_pick`]; since E08 T62a a guarded artifact's or scroll's too); a
    /// guarded mine's (ADV-MIN-002, E08 T84a): their battle, or the flag when none stand any more
    /// ([`Self::fight_for_mine`]). A gift's price (ADV-TCH-003, E08 T62a): the gift given, the hero marked. A find's question
    /// (ADV-PIK-011): the find searched. Pandora's Box's (ADV-PIK-013, E08 T62b1): its guards'
    /// battle or its record ([`Self::open_box`]). The Pyramid's (ADV-TCH-008, E08 T62b1): a
    /// looted one's luck or its guards' battle ([`Self::search_pyramid`]). A Shipyard's boat
    /// (ADV-SHY-002, E08 T84b2): the boat built on its tile ([`Self::build_boat`]). The hire
    /// question (ADV-HIR-001, E08 T95a1): an own dwelling's free creatures
    /// ([`Self::accept_hire`]), then the hire dialog (ADV-HIR-002, E08 T95b:
    /// [`AdventureOutcome::hire`]), a camp's at once. A dwelling's guards' question (ADV-DWL-004, E08 T95a2): their
    /// battle, or the visit's rest when none stand any more ([`Self::fight_for_dwelling`]). A
    /// creature bank's question (ADV-BNK-003, E08 T124b2), `Fight` or `Search` routed by its kind:
    /// a search kind's marks, a looted one's once-bonus, its guards' battle or its reward
    /// ([`Self::enter_bank`]). Since E12 T15a a quest's question (ADV-QST-004): its completion,
    /// take and reward ([`Self::complete_quest`]; the game paid a resources mission's amounts).
    /// Infallible; the outcome is what the game applies after.
    // rule: ADV-VIS-001, ADV-VIS-004, ADV-MON-008, ADV-PIK-004, ADV-TCH-003, ADV-PIK-011
    // rule: ADV-PIK-013, ADV-TCH-008, ADV-MIN-002, ADV-SHY-002, ADV-HIR-001, ADV-DWL-004
    // rule: ADV-HIR-002, ADV-BNK-003, ADV-QST-004
    pub fn accept_offer<S: Sink>(
        &mut self,
        rules: (&Ruleset, &AdventureRuleset, &[Arc<HeroDetails>]),
        player: PlayerId,
        offer: &Offer,
        sink: &mut S,
    ) -> AdventureOutcome {
        let (core, part, _) = rules;
        match offer.kind {
            OfferKind::Reveal { .. } => {
                self.reveal_terrain(part, player, offer.object_type, sink);
                AdventureOutcome::default()
            }
            OfferKind::Pass => {
                if let Some(index) = self.offer_object(offer) {
                    self.take_object(core, (index, offer.object_type), sink);
                }
                AdventureOutcome::default()
            }
            OfferKind::Join | OfferKind::JoinForGold { .. } => {
                self.join(rules, player, offer, sink)
            }
            OfferKind::Pursue => self.pursue(part, offer),
            OfferKind::Fight => self
                .offer_object(offer)
                .map(|index| {
                    let object = (index, offer.object_type);
                    if self.is_mine(part, index) {
                        self.fight_for_mine((core, part), (player, offer.hero), object, sink)
                    } else if let Some(bank) = self.bank_of(part, index) {
                        self.enter_bank(rules, player, (index, bank), offer, sink)
                    } else {
                        self.fight_or_pick(core, part, offer.hero, object, sink)
                    }
                })
                .unwrap_or_default(),
            OfferKind::Gift { .. } => self.accept_gift(rules, offer),
            OfferKind::Search => match self
                .offer_object(offer)
                .and_then(|index| self.bank_of(part, index).map(|bank| (index, bank)))
            {
                Some(bank) => self.enter_bank(rules, player, bank, offer, sink),
                None => self.accept_search(rules, player, offer, sink),
            },
            OfferKind::OpenBox => self.open_box(rules, offer, sink),
            OfferKind::SearchPyramid => self.search_pyramid(part, player, offer, sink),
            OfferKind::Boat { .. } => {
                if let Some(index) = self.offer_object(offer) {
                    self.build_boat((core, part), index, player, sink);
                }
                AdventureOutcome::default()
            }
            OfferKind::Hire { .. } => self
                .offer_object(offer)
                .map(|index| self.accept_hire((core, part), player, (index, offer), sink))
                .unwrap_or_default(),
            OfferKind::Guarded { .. } => self
                .offer_object(offer)
                .map(|index| {
                    let object = (index, offer.object_type);
                    self.fight_for_dwelling((core, part), (player, offer.hero), object, sink)
                })
                .unwrap_or_default(),
            OfferKind::Quest { .. } => self
                .offer_object(offer)
                .map(|index| self.complete_quest(rules, player, (index, offer), sink))
                .unwrap_or_default(),
        }
    }

    /// A Cartographer's reveal for `player` and its purchase ([`Self::accept_offer`]).
    fn reveal_terrain<S: Sink>(
        &mut self,
        part: &AdventureRuleset,
        player: PlayerId,
        object_type: ObjectTypeId,
        sink: &mut S,
    ) {
        let terrains = part
            .object_type(object_type)
            .and_then(|ty| ty.kind.reveal_terrain())
            .map_or(&[][..], |(terrains, _)| terrains);
        let map = &self.map;
        let (width, height) = (usize::from(map.width()), usize::from(map.height()));
        let at = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
        let reveals = |tile: &StaticTile| terrains.contains(&tile.terrain);
        let grid = &mut self.explored[self.map.layer(player)];
        let before = grid.count();
        for (row, tiles) in map.tiles().chunks_exact(width).enumerate() {
            let level = u8::try_from(row / height).unwrap_or(u8::MAX);
            let mut x = 0;
            // Row by row, a run of tiles of the terrains at a time.
            for run in tiles.chunk_by(|a, b| reveals(a) == reveals(b)) {
                if reveals(&run[0]) {
                    grid.set_run(
                        Pos::new(at(x), at(row % height), level),
                        at(run.len()),
                        true,
                    );
                }
                x += run.len();
            }
        }
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::TilesRevealed {
                object_type,
                count: grid.count() - before,
            },
            seen_by: Viewers::NONE.with(player),
        });
        let flags = self.flags.get_or_insert_with(Arc::default);
        Arc::make_mut(flags).buy(player, object_type);
    }

    /// Whether `player` has bought the Cartographer type `object_type` (ADV-VIS-001).
    pub fn has_bought(&self, player: PlayerId, object_type: ObjectTypeId) -> bool {
        self.flags
            .as_ref()
            .is_some_and(|flags| flags.has_bought(player, object_type))
    }

    /// The Cartographer types `player` has bought, in type order (ADV-VIS-001).
    pub fn bought(&self, player: PlayerId) -> impl Iterator<Item = ObjectTypeId> + '_ {
        self.flags
            .iter()
            .flat_map(move |flags| flags.bought(player))
    }

    /// Whether `player` holds the key of `colour` (ADV-VIS-003, E08 T15a).
    pub fn has_key(&self, player: PlayerId, colour: u8) -> bool {
        self.flags
            .as_ref()
            .is_some_and(|flags| flags.has_key(player, colour))
    }

    /// The keys `player` holds, bit `c` for the colour `c` (ADV-VIS-003, E08 T15a).
    pub fn keys(&self, player: PlayerId) -> u8 {
        self.flags.as_ref().map_or(0, |flags| flags.keys(player))
    }

    /// Who sees `object` on the map, as the observation shows it (ADV-FOG-004, ADV-FOG-005):
    /// every player that has explored a tile it covers and, under `ADV-QUIRK-1` or for a monster
    /// (E08 decision 40: it guards the explored tiles beside it), every player with such a tile on
    /// its fringe.
    pub(crate) fn object_viewers(&self, core: &Ruleset, object: &MapObject) -> Viewers {
        let fringe = core.quirks().is_enabled(FRINGE_SHOWS_OBJECTS) || object.monster.is_some();
        self.layers()
            .filter(|(grid, _)| {
                object
                    .tiles(&self.map)
                    .any(|pos| grid.get(pos) || (fringe && on_fringe(grid, pos)))
            })
            .fold(Viewers::NONE, |viewers, (_, player)| viewers.with(player))
    }

    /// The object a visit at `pos` concerns, with its type: the last object in map order still on
    /// the map that is visited from `pos`, if it has a type (E08 T14a; ADV-OBJ-003), an object
    /// added in play coming after the static map's (E08 T83b2a: looked up only where one covers
    /// the tile). The original
    /// keeps one object per tile (the map tile's class, 0x4FCBD0), the topmost one drawn there that
    /// is visited from it (0x505610), the objects placed in map order when the map loads
    /// (0x4FD690, 0x505B20); the step, the visit and the pathfinder's test from above all read
    /// that one, so a single order serves both visit modes here. VCMI visits the last of the tile
    /// when it is entered (`visitObjectOnTile`), the first when it is not (`blockingVisit`).
    fn tile_object<'p>(
        &self,
        part: &'p AdventureRuleset,
        pos: Pos,
    ) -> Option<(usize, ObjectTypeId, &'p ObjectType)> {
        let index = self.added_visited_from(pos).or_else(|| {
            self.map
                .visited_from(pos)
                .iter()
                .rev()
                .copied()
                .find(|&index| !self.is_removed(index))
        })?;
        let id = self.object_at(index).object_type?;
        part.object_type(id).map(|ty| (index, id, ty))
    }

    /// The index of [`Self::tile_object`]'s object, typed or not: the one a step onto `pos`
    /// meets (E09 T8a2: [`Self::besieges`] reads it as [`Self::visit_at`] does). The same lookup
    /// as `tile_object`'s, which keeps its own copy: calling this one there put the lookup out of
    /// line in the walking search's visits (`bench-check`: reach-lifted-xl-144 +2.8 %). Public
    /// since E31 T2h: the computer's object value reads the object a visit would meet (an object
    /// added in play first, then the static map's last still on it).
    pub fn tile_index(&self, pos: Pos) -> Option<usize> {
        self.added_visited_from(pos).or_else(|| {
            self.map
                .visited_from(pos)
                .iter()
                .rev()
                .copied()
                .find(|&index| !self.is_removed(index))
        })
    }

    /// What a step of `player`'s hero onto `pos` meets, if the visit of its object is built
    /// ([`ObjectKind::effect`]): the object of [`Self::tile_object`], how it is visited, whether
    /// the player passes it instead and what the visit does. The visit mode is the type's, but per
    /// player: a border gate whose key `player` holds is passed, not visited (ADV-VIS-005, E08
    /// T15b; the original's step, 0x480EE2, and its pathfinder, 0x56ABB1, test the player's key
    /// bit); a town ([`Self::town_visit`], TWN-VIS-001) its garrison or a visitor of another team
    /// defends against `player` is visited from the tile before, the siege (E09 T8b2a, T8b2b); a
    /// garrison of `player`'s team is passed on the way, visited where the move ends (ADV-GAR-004,
    /// E08 T114a1, D-59: the original's path, `pathfinder_pass_through` 0x56ACAE, tests the
    /// owner's team; [`StepVisit::visited_at_end`]), one read of its owner. `MoveHero`
    /// and the reachable-tiles query both ask here. The caller has checked that `pos` is
    /// visitable as it stands now. Out of line, as the compiler kept it before the town's test,
    /// which made it inline it into the walking search (`bench-check`, E09 T8a2).
    // rule: ADV-VIS-005, TWN-VIS-001, ADV-GAR-004
    #[inline(never)]
    pub(crate) fn visit_at<'p>(
        &self,
        part: &'p AdventureRuleset,
        player: PlayerId,
        pos: Pos,
    ) -> Option<StepVisit<'p>> {
        let (object, object_type, ty) = self.tile_object(part, pos)?;
        ty.kind.effect().map(|effect| {
            let mode = match effect {
                Effect::Town => self.town_visit(object, player),
                _ => ty.visit,
            };
            StepVisit {
                object,
                object_type,
                tile: pos,
                mode,
                pass: match effect {
                    Effect::Gate(key) => self.has_key(player, key),
                    Effect::Garrison => self
                        .owner(object)
                        .is_some_and(|owner| self.allied(owner, player)),
                    _ => false,
                },
                from_above: ty.from_above,
                effect,
            }
        })
    }

    /// Whether `pos` is the visitable tile of an object not visited from above (ADV-OBJ-004): a
    /// walking hero neither steps onto it from, nor leaves it toward, the three tiles above it.
    // rule: ADV-OBJ-004
    pub(crate) fn closed_above(&self, part: &AdventureRuleset, pos: Pos) -> bool {
        self.tile_object(part, pos)
            .is_some_and(|(_, _, ty)| !ty.from_above)
    }

    /// Who sees a hero of `owner` on `pos`, a tile of the map (ADV-FOG-004, ADV-FOG-005, as the
    /// observation, ADV-FOG-006): `owner`, every player that has explored the tile and, under
    /// `ADV-QUIRK-1`, every player with it on its fringe (heroes show there, the user,
    /// 2026-10-11).
    // rule: ADV-FOG-004, ADV-FOG-005
    pub(crate) fn viewers(&self, core: &Ruleset, owner: PlayerId, pos: Pos) -> Viewers {
        let fringe = core.quirks().is_enabled(FRINGE_SHOWS_OBJECTS);
        self.layers()
            .filter(|(grid, player)| {
                *player == owner || grid.get(pos) || (fringe && on_fringe(grid, pos))
            })
            .fold(Viewers::NONE, |viewers, (_, player)| viewers.with(player))
    }

    /// Whether `side`'s player's hero `mover` may step from `from` onto `pos`, in `direction`: a tile
    /// the player has explored (ADV-MOV-008; a tile off the map is not asked about, the map's size
    /// being public; any tile for a side that asks none, the original's computer into the fog,
    /// ADV-MOV-015, E12 T38), then one it may stand on (ADV-MOV-007), then not onto or off an object's
    /// tile across its top (ADV-OBJ-004); the tile, and the object the step visits if an object
    /// is visited from it (ADR-0016 point 4: a pickup's visit since E08 T13b, the Cartographer's
    /// since T14a), none for a border gate the player passes (ADV-VIS-005, T15b). The explored test
    /// comes first, so a rejection tells nothing about a hidden tile. Since E08 T73 a step onto an
    /// empty boat's tile on water boards it ([`Meets::Board`], ADV-SEA-002: the walk ends there,
    /// no guard attacks on it), and a hero in a boat is visited from the shore as any hero; since
    /// E08 T125a a `coast` kind's water entrance (the Shipwreck's) is visited from the shore too
    /// ([`Self::coast_visit`], ADV-SEA-002 amended).
    // rule: ADV-MOV-007, ADV-MOV-008, ADV-OBJ-004, ADV-SEA-002, ADV-MOV-015
    fn check_step<'p>(
        &self,
        part: &'p AdventureRuleset,
        side: Side,
        mover: HeroId,
        (from, pos): (Pos, Pos),
        direction: usize,
        step: usize,
    ) -> Result<(StaticTile, Option<Meets<'p>>), AdventureCommandError> {
        let player = side.player;
        if self.map.tile(pos).is_some() && !self.explored_by(side, pos) && !side.sees_every_tile() {
            return Err(AdventureCommandError::Unexplored { step });
        }
        // A step down enters `pos` from above; a step up leaves `from` across its top
        // (ADV-OBJ-004). The tile's object decides, a hero standing on it or not: the original's
        // test from above reads the object under a hero (0x4FCBD0; batch E4's E4-10, E08 T33).
        let across = match DIRECTIONS[direction].1 {
            1 => Some(pos),
            -1 => Some(from),
            _ => None,
        };
        let closed = || across.is_some_and(|at| self.closed_above(part, at));
        // ADR-0016 point 4: another hero is visited from the neighbouring tile: another team's in
        // a battle at once (E08 T19a), one of the team in a meeting (T50, E10 T3b1); not across
        // the top of an object's tile it stands on or the visitor stands on. Another team's hero
        // on a town's entrance: the town's visit instead ([`Self::besieges`]; since E09 T8b2b the
        // siege against that visitor from the tile before, never a field battle; since T67b only
        // the town's visitor: a hero on the entrance of a town whose owner is not of its team is
        // met as a hero); an ally's there is met (E10 T3b1). Since E12 T8a another owner's hero
        // on a Sanctuary's entrance is met by none: the step is refused as onto a blocked tile
        // (no error of its own, E12 decision 39; a flight's too since decision 43, `passage`),
        // after the test from above (a Sanctuary is not visited from above) and before the
        // siege's.
        // rule: GAM-BAT-004, GAM-MET-001, TWN-VIS-002, GAM-TEM-003, ADV-OBJ-011
        if let Some(other) = self
            .heroes
            .iter()
            .position(|h| h.pos == pos && h.id != mover)
        {
            if closed() {
                return Err(AdventureCommandError::FromAbove { step });
            }
            if self.refuge(part, player, &self.heroes[other]) {
                return Err(AdventureCommandError::Blocked {
                    step,
                    error: StandError::Blocked,
                });
            }
            let tile = self.live(pos, self.map.at(pos));
            if self.besieges(player, &self.heroes[other]) {
                return self
                    .visit_at(part, player, pos)
                    .map(|town| (tile, Some(Meets::Object(town))))
                    .ok_or(AdventureCommandError::Visit { step });
            }
            return Ok((tile, Some(Meets::Hero(other))));
        }
        let (tile, afloat) = match self.check_tile(part, pos, Some(mover)) {
            Ok(tile) => (tile, None),
            // Water: an empty boat's tile, boarded, and (E08 T125a) a `coast` kind's water
            // entrance, the Shipwreck's, visited from the land tile (0x481D0D takes class 85's as
            // a boat's; increment 13's design note §9); no other.
            Err(error @ StandError::Terrain) => {
                let met = self
                    .empty_boat(pos)
                    .map(Meets::Board)
                    .or_else(|| self.coast_visit(part, player, pos).map(Meets::Object))
                    .ok_or(AdventureCommandError::Blocked { step, error })?;
                (self.live(pos, self.map.at(pos)), Some(met))
            }
            Err(error) => return Err(AdventureCommandError::Blocked { step, error }),
        };
        if closed() {
            return Err(AdventureCommandError::FromAbove { step });
        }
        if afloat.is_some() {
            return Ok((tile, afloat));
        }
        if !tile.visitable {
            return Ok((tile, None));
        }
        self.visit_at(part, player, pos)
            .map(|object| (tile, (!object.pass).then_some(Meets::Object(object))))
            .ok_or(AdventureCommandError::Visit { step })
    }

    /// The static map.
    pub fn map(&self) -> &StaticMap {
        &self.map
    }

    /// How many players the game has.
    pub const fn players(&self) -> u8 {
        self.players
    }

    /// The heroes on the map, by id.
    pub fn heroes(&self) -> &[HeroOnMap] {
        &self.heroes
    }

    /// `player`'s list of heroes (GAM-HER-003; E08 T141a, decision 413): its heroes on the map in
    /// the order they joined it ([`HeroOnMap::listed`]), a town's garrison heroes not in it, as
    /// the original's player record holds them (+0x8, the count +0x1). Empty for a player
    /// without heroes on the map or outside the game.
    // rule: GAM-HER-003
    pub fn hero_list(&self, player: PlayerId) -> Vec<HeroId> {
        let mut listed: Vec<(u32, HeroId)> = self
            .heroes
            .iter()
            .filter(|hero| hero.owner == player)
            .map(|hero| (hero.listed, hero.id))
            .collect();
        // One owner's places are distinct ([`next_listed`], [`leave_list`]); the id makes the key
        // unique whatever happens.
        let _ = h3_kernel::order::sort_by_unique_key(&mut listed, |&(place, id)| (place, id));
        listed.into_iter().map(|(_, id)| id).collect()
    }

    /// The hero at place `index` (from 0) of `player`'s list of heroes ([`Self::hero_list`]),
    /// without building the list (GAM-HER-003; the env's hero slots, E08 T141a).
    pub fn listed_hero(&self, player: PlayerId, index: usize) -> Option<HeroId> {
        let index = u32::try_from(index).ok()?;
        self.heroes
            .iter()
            .find(|hero| hero.owner == player && hero.listed == index)
            .map(|hero| hero.id)
    }

    /// The tiles `player` has explored, if it is a player of the game (ADR-0016 point 5): its
    /// team's (GAM-TEM-002, E10 T3a).
    pub fn explored(&self, player: PlayerId) -> Option<&BitGrid> {
        self.explored.get(self.map.layer(player))
    }

    /// Whether `a` and `b` are of one team (GAM-TEM-001, E10 T3a; [`StaticMap::allied`]): a
    /// player with itself included.
    #[inline]
    pub fn allied(&self, a: PlayerId, b: PlayerId) -> bool {
        self.map.allied(a, b)
    }

    /// Whether some player of the game has an ally (GAM-TEM-004, E10 T3b2): fewer teams than
    /// players (one explored layer a team, GAM-TEM-002), so that a game without teams skips the
    /// team's views' work.
    #[inline]
    pub fn has_allies(&self) -> bool {
        self.explored.len() < usize::from(self.players)
    }

    /// The players that see `hero` on the map, as their observations show it (ADV-FOG-004,
    /// ADV-FOG-005, ADV-FOG-006; [`Self::viewers`]): its owner, every player that has explored its
    /// tile and, under `ADV-QUIRK-1`, every player with it on its fringe. Since E12 T32 the hero
    /// quick view's viewers (ADV-INF-007, `h3_game`'s glances); until then its owner's allies
    /// among them (`allies_seeing`, E10 T3b2, GAM-TEM-004).
    // rule: ADV-FOG-004, ADV-FOG-005
    pub fn viewers_of(&self, core: &Ruleset, hero: &HeroOnMap) -> Viewers {
        self.viewers(core, hero.owner, hero.pos)
    }

    /// Each player of the game with its team's explored layer (GAM-TEM-002, E10 T3a), in player
    /// order: what the viewers' tests walk.
    pub(crate) fn layers(&self) -> impl Iterator<Item = (&BitGrid, PlayerId)> + '_ {
        (0..self.players)
            .map(PlayerId::new)
            .map(|player| (&self.explored[self.map.layer(player)], player))
    }

    /// The tile at `pos` as it stands now (ADR-0016 point 1): `tile`, the static map's tile there,
    /// blocked or visitable only where an object still on the map covers it so, an object added
    /// in play's included (E08 T83b2a), with a hole where a dug Hole lies (E09 T82).
    #[inline]
    pub(crate) fn live(&self, pos: Pos, tile: StaticTile) -> StaticTile {
        let tile = self.live_placed(pos, tile);
        match &self.added {
            Some(added) if added.tiles.get(pos) => self.added_live(pos, tile),
            _ => tile,
        }
    }

    /// [`Self::live`] but for the objects added in play: the static map's objects still on it
    /// only, for a search that knows none was added (E08 T83b2a, `bench-check`).
    #[inline]
    pub(crate) fn live_placed(&self, pos: Pos, tile: StaticTile) -> StaticTile {
        match &self.occupancy {
            Some(occupancy) => occupancy.live(pos, tile),
            None => tile,
        }
    }

    /// Whether the object at `index`, of the static map or added in play, has left the map (no
    /// object has before increment 2's visits).
    pub fn is_removed(&self, index: usize) -> bool {
        self.occupancy
            .as_ref()
            .is_some_and(|occupancy| occupancy.is_removed(index))
    }

    /// Takes the object at `index`, of the static map or added in play, off the map (ADR-0016
    /// point 1): the tiles it covered that no other object still on the map covers so become
    /// free; the static map keeps its footprint. A monster's fraction goes with it (E08 T83b2a,
    /// *agent's call*: the table holds only monsters on the map).
    pub(crate) fn remove_object(&mut self, index: usize) {
        if self.object(index).is_none() || self.is_removed(index) {
            return;
        }
        self.fractions.set(index, None);
        let map = &self.map;
        let added = self.added.as_deref().map_or(&[][..], |a| &a.objects);
        let occupancy = self.occupancy.get_or_insert_with(|| {
            Arc::new(Occupancy::new(map, map.objects().len() + added.len()))
        });
        Arc::make_mut(occupancy).remove(map, added, index);
    }

    /// The object at `index`: the static map's, or one added in play after them (E08 T83b2a;
    /// increment 9's design note §6), on the map or not; none past the last.
    pub fn object(&self, index: usize) -> Option<&MapObject> {
        let statics = self.map.objects();
        statics
            .get(index)
            .or_else(|| self.added_objects().get(index - statics.len()))
    }

    /// [`Self::object`] for an index the caller found among the objects (a visit's, a guard's).
    pub(crate) fn object_at(&self, index: usize) -> &MapObject {
        let statics = self.map.objects();
        statics
            .get(index)
            .unwrap_or_else(|| &self.added_objects()[index - statics.len()])
    }

    /// The objects added in play, in the order they came, each at index
    /// `map().objects().len() + n` (E08 T83b2a; a creature month's, [`Self::start_month`], T85a),
    /// on the map or not.
    pub fn added_objects(&self) -> &[MapObject] {
        self.added.as_deref().map_or(&[], |added| &added.objects)
    }

    /// Whether a monster's visitable tile, of the static map or added in play, lies within one
    /// step of `pos` on its level (ADV-MON-005: a tile without one is guarded by none).
    #[inline]
    pub(crate) fn may_guard(&self, pos: Pos) -> bool {
        self.map.near_monster(pos)
            || self
                .added
                .as_deref()
                .is_some_and(|added| added.near.get(pos))
    }

    /// The tiles an object added in play blocks or is visited from, if one such was added (E08
    /// T83b2a; not for a dug Hole alone, E09 T82b): where a search that reads the static map's
    /// marks first must also ask [`Self::live`].
    pub(crate) fn added_tiles(&self) -> Option<&BitGrid> {
        self.added
            .as_deref()
            .filter(|added| added.covering)
            .map(|added| &added.covers)
    }

    /// Whether an object added in play blocks, is visited from or lies on the tile at `pos` (a
    /// dug Hole's, E09 T82b): where the tile as it stands now ([`Self::live`]) can differ from the
    /// static map's beyond the placed objects' marks.
    #[inline]
    pub(crate) fn added_at(&self, pos: Pos) -> bool {
        self.added
            .as_deref()
            .is_some_and(|added| added.tiles.get(pos))
    }

    /// A wandering monster's fraction of a creature at object index `index`, in the monsters'
    /// growth unit (ADV-MON-013, E08 T83b2a): 0 when it has none.
    pub fn fraction(&self, index: usize) -> u8 {
        self.fractions.get(index).copied().unwrap_or(0)
    }

    /// Whether `player` has explored the tile at `pos` (a tile off the map, or a player not in
    /// the game, has none).
    pub fn is_explored(&self, player: PlayerId, pos: Pos) -> bool {
        self.explored(player).is_some_and(|grid| grid.get(pos))
    }

    /// The game's difficulty, from 0 (easy; E08 T20a2a).
    pub const fn difficulty(&self) -> u8 {
        self.difficulty
    }

    /// The army a battle left on the object at `index`, if one did (E08 T20a2a; written from
    /// E08 T20b); since E09 T8a1 a town's garrison ([`Self::town_garrison`]).
    pub fn army_left(&self, index: usize) -> Option<&[ArmyStack]> {
        self.army_left.get(index).map(Vec::as_slice)
    }

    /// Writes `army` on the object at `index` (E09 T8a2: a captured town's garrison, written
    /// empty; tests of a mine's guards since E08 T83b1).
    pub(crate) fn set_army_left(&mut self, index: usize, army: Vec<ArmyStack>) {
        self.army_left.set(index, Some(army));
    }

    /// `player`'s explored tiles, with the static map (E09 T8a2: a captured town's reveal). The
    /// caller names a player of the game.
    pub(crate) fn explored_mut(&mut self, player: PlayerId) -> (&mut BitGrid, &StaticMap) {
        (&mut self.explored[self.map.layer(player)], &self.map)
    }

    /// The garrison of the town at object index `index` as it stands (E09 T8a1, the town epic's
    /// design note §8): the army on its object, by slot, as a mine's guards; empty for a town
    /// without one. None for an object that is no town.
    pub fn town_garrison(&self, index: usize) -> Option<&[ArmyStack]> {
        self.map
            .town_id(index)
            .map(|_| self.army_left(index).unwrap_or_default())
    }

    /// What visits left on the objects (E08 T61b, increment 7's design note §10): none until a
    /// visit writes it.
    pub fn visits(&self) -> Option<&Visits> {
        self.visits.as_deref()
    }

    /// The count of the monster at object index `index` as it stands (E08 T20a2a): the creatures
    /// a battle left on it, else the static map's count; none for an object that is no monster.
    pub fn monster_count(&self, index: usize) -> Option<u32> {
        let monster = self.object(index)?.monster.as_ref()?;
        Some(self.count_of(index, monster))
    }

    /// The count of `monster`, the object at `index`, as it stands ([`Self::monster_count`]).
    fn count_of(&self, index: usize, monster: &Monster) -> u32 {
        self.army_left(index).map_or(monster.count, |army| {
            army.iter().fold(0, |sum, s| sum.saturating_add(s.count))
        })
    }

    /// The hero with this id, if it is on the map.
    pub fn hero(&self, id: HeroId) -> Option<&HeroOnMap> {
        self.heroes
            .binary_search_by_key(&id, |h| h.id)
            .ok()
            .map(|index| &self.heroes[index])
    }

    /// The hero `id` on the map, to change (E09 T8b2b: the garrison's merge into a town's
    /// visitor's army, TWN-SIE-002).
    pub(crate) fn hero_mut(&mut self, id: HeroId) -> Option<&mut HeroOnMap> {
        self.heroes
            .binary_search_by_key(&id, |h| h.id)
            .ok()
            .map(|index| &mut self.heroes[index])
    }

    /// The towns' garrison heroes by town, in `TownId` order (E09 T28a; [`TownHeroes`]).
    pub fn town_heroes(&self) -> &[(TownId, HeroOnMap)] {
        self.town_heroes.as_deref().map_or(&[], |all| &all[..])
    }

    /// The Artifact Merchants' block (E09 T57; [`Merchants`], `crate::town`).
    pub(crate) fn merchants(&self) -> &Merchants {
        &self.merchants
    }

    /// The Artifact Merchants' block, to replace or copy (E09 T57: a draw, `crate::town`).
    pub(crate) const fn merchants_mut(&mut self) -> &mut Arc<Merchants> {
        &mut self.merchants
    }

    /// The static map, to write once after the build (E09 T80b: the Grail's place, drawn by the
    /// new game after every other setup draw, `crate::town`).
    pub(crate) const fn map_mut(&mut self) -> &mut Arc<StaticMap> {
        &mut self.map
    }

    /// The heroes on the map and the towns' garrison heroes, to change (E09 T28a: a hero's move
    /// between a town's two bars, `crate::town`).
    pub(crate) fn rows_mut(&mut self) -> (&mut Vec<HeroOnMap>, &mut Option<Arc<TownHeroes>>) {
        (&mut self.heroes, &mut self.town_heroes)
    }

    /// The canonical state hash (ADR-0003 point 12, ADR-0016 point 2): content only, whatever
    /// the sharing.
    pub fn state_hash(&self) -> u64 {
        hash_of(self)
    }
}

impl AdventureState {
    /// Hashes `hero`, a hero on the map or a town's garrison hero (E09 T28a): id, owner, tile, the
    /// army's stacks by slot (slot, creature, count), the formation (0 loose, 1 tight), the tactics
    /// flag, the movement points left, the day's maximum, the boat (0 for none, else 1 and its
    /// index), then (v23, E08 T115a) its battle bonuses and timed marks.
    pub(crate) fn hash_hero(&self, h: &mut StateHasher, hero: &HeroOnMap) {
        h.write_u16(hero.id.raw());
        h.write_u8(hero.owner.raw());
        hero.pos.hash_into(h);
        h.write_len(hero.army.len());
        for stack in &hero.army {
            h.write_u8(stack.slot);
            stack.creature.hash_into(h);
            h.write_u32(stack.count);
        }
        h.write_bool(hero.formation == Formation::Tight);
        h.write_bool(hero.tactics);
        h.write_u32(hero.movement);
        h.write_u32(hero.max_movement);
        match hero.boat {
            None => h.write_u8(0),
            Some(boat) => {
                h.write_u8(1);
                h.write_u32(boat);
            }
        }
        self.visit_marks(hero.id).hash_into(h);
    }
}

impl CanonicalHash for AdventureState {
    /// Encoding v20 (E08 T94b; v1 was T5a's, v2 T6b's, v3 T8a's, v4 T12's, v5 T14b's, v6
    /// T15a's, v7 T18b's, v8 T19a's, v9 T20a2a's, v10 T21a's, v11 T50's, v14 T61b's, v15 T62b2's,
    /// v16 T72's, v18 T83b1's, v19 T83b2a's; v12, v13 and v17 changed the static map's):
    /// version; the static map's content hash (since v4 with the objects' types and contents); the
    /// number of players; the heroes by id (id, owner, tile, the army's stacks by slot: slot,
    /// creature, count; since v7 the formation, 0 loose, 1 tight; since v11 the tactics flag;
    /// since v2 the movement points left; since v16 the day's maximum and the boat, 0 for none,
    /// else 1 and its index); since v3 each player's explored tiles, by player id
    /// ([`BitGrid`]'s encoding); since v4 the objects that left the map (0 for none, else 1 and
    /// [`Occupancy`]'s encoding; there is an occupancy only once an object has left); since v19
    /// the objects added in play (0 for none, else 1 and [`Added`]'s encoding); since v5 the
    /// Cartographer types bought, as length and entries in type order (the type, then its byte of
    /// player bits); since v6 then the keys, a byte of player bits per colour (none bought and no
    /// key before the first purchase or key); since v9 the difficulty, (since v15) each player's
    /// seat by player id (its colour, whether it counts as human, since v35 its kind), then the
    /// armies battles left on objects as their number and, by object index, the index and the
    /// army's stacks as length and entries (slot, creature, count); since v14 the visits' block (0
    /// for none, else
    /// 1 and [`Visits`]' encoding; there is one only once a visit wrote it); since v16 the boats
    /// (their number, 0 for a map without boats, then each: [`Boat`]'s fields in order); since
    /// v18 the owners and the weekly contents (`economy.rs`' `hash_economy`); since v19 the
    /// monsters' fractions as their number and, by object index, the index and the fraction;
    /// since v20 the dwellings' counts and guards as they stand, then the camps' creatures and
    /// counts (`dwellings.rs`' `hash_dwellings`); since v24 the Fountains' values and the Springs'
    /// emptied entrances (`visitables.rs`' `hash_visitables`), the kind marks in the flags; since
    /// v25 the towns' garrison heroes after the heroes (`town.rs`' `hash_town_heroes`); since v28
    /// each hero on the map's key in its owner's list after its fields
    /// ([`HeroOnMap::listed`]; a garrison hero's is not hashed); since v29 the heroes' day spells;
    /// since v30 the Artifact Merchants' stock and the random artifacts' marks (`town`'s
    /// `merchants.rs`' `hash_merchants`); since v32 the towns' sea points, each player's (`town`'s
    /// `sea.rs`' `hash_town_sea`); since v33 the Obelisks' marks in the flags after the kind marks
    /// and, last, the Grail's place, 0 for none or 1, its tile and whether it lies buried
    /// (`town`'s `grail.rs`' `hash_grail`); the heroes' facings are left out (`facings.rs`:
    /// drawn, read by no rule); since v34 the static map's quests in the objects'
    /// contents ([`Holds`]' tag 12) and the quests' block (`quests.rs`' `hash_quests`), after it since
    /// E24 L9 what the quest objects speak with (`quest_words.rs`); since v37, last, the towns' places
    /// in their owners' lists (`town`'s `list.rs`' `hash_town_list`).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u32(ADVENTURE_STATE_HASH_VERSION);
        h.write_u64(self.map.content_hash());
        h.write_u8(self.players);
        // v31 (E10 T3a): each player's team; the explored layers below are the teams'.
        for &team in &self.map.teams[..usize::from(self.players)] {
            h.write_u8(team);
        }
        h.write_len(self.heroes.len());
        for hero in &self.heroes {
            self.hash_hero(h, hero);
            // v28 (E08 T141a): its place in its owner's list.
            h.write_u32(hero.listed);
        }
        // v25 (E09 T28a): the towns' garrison heroes.
        self.hash_town_heroes(h);
        h.write_len(self.explored.len());
        for grid in &self.explored {
            grid.hash_into(h);
        }
        match &self.occupancy {
            None => h.write_u8(0),
            Some(occupancy) => {
                h.write_u8(1);
                occupancy.hash_into(h);
            }
        }
        match &self.added {
            None => h.write_u8(0),
            Some(added) => {
                h.write_u8(1);
                added.hash_into(h);
            }
        }
        self.flags.as_deref().unwrap_or(&Flags::NONE).hash_into(h);
        h.write_u8(self.difficulty);
        for (seat, &kind) in self.seats[..usize::from(self.players)]
            .iter()
            .zip(&self.map.kinds)
        {
            h.write_u8(seat.colour);
            h.write_bool(seat.human);
            // v35 (E31 T5h): its kind.
            h.write_u8(kind);
        }
        h.write_len(self.army_left.len());
        for (index, army) in self.army_left.iter() {
            h.write_len(index);
            h.write_len(army.len());
            for stack in army {
                h.write_u8(stack.slot);
                stack.creature.hash_into(h);
                h.write_u32(stack.count);
            }
        }
        match &self.visits {
            None => h.write_u8(0),
            Some(visits) => {
                h.write_u8(1);
                visits.hash_into(h);
            }
        }
        match &self.boats {
            None => h.write_len(0),
            Some(boats) => boats.hash_into(h),
        }
        self.hash_economy(h);
        h.write_len(self.fractions.len());
        for (index, &fraction) in self.fractions.iter() {
            h.write_len(index);
            h.write_u8(fraction);
        }
        self.hash_dwellings(h);
        self.hash_visitables(h);
        // v29 (E08 T142a): the heroes' day spells.
        self.hash_day_spells(h);
        // v30 (E09 T57, the town lane's, `cross-lane`): the merchants' stock and the marks.
        self.hash_merchants(h);
        // v32 (E09 T68c, the town lane's, `cross-lane`): the towns' sea points.
        self.hash_town_sea(h);
        // v33 (E09 T80b, the town lane's, `cross-lane`): the Grail's place and presence.
        self.hash_grail(h);
        // v34 (E12 T14a): the quests; since E24 L9 what their objects speak with, on a map that
        // has one.
        self.hash_quests(h);
        self.hash_quest_words(h);
        // v37: the towns' places in their owners' lists.
        self.hash_town_list(h);
    }
}

/// The place a hero of `owner` takes in its list as it joins the map (GAM-HER-003; E08 T141a): the
/// end, the number of `owner`'s heroes on the map (the original appends: `hero_place` 0x4D7900,
/// `visit_prison` 0x4A3EB0, survey `E08-spells.md` §2.1). With [`leave_list`] an owner's places
/// stay 0 to n − 1, one per hero, so a state's list has one encoding.
pub(crate) fn next_listed(heroes: &[HeroOnMap], owner: PlayerId) -> u32 {
    let count = heroes.iter().filter(|hero| hero.owner == owner).count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// `left`, just taken out of `heroes` (off the map or into a town's garrison), leaves its owner's
/// list (GAM-HER-003; E08 T141a): the owner's heroes after it move up one place, the original's
/// list closed up (`hero_leave_game` 0x4D9EC0, `town_visitor_to_garrison` 0x4B9FC0,
/// `town_swap_heroes` 0x5BE450), and its own place is 0 until it joins again.
pub(crate) fn leave_list(heroes: &mut [HeroOnMap], left: &mut HeroOnMap) {
    for hero in heroes.iter_mut() {
        if hero.owner == left.owner && hero.listed > left.listed {
            hero.listed -= 1;
        }
    }
    left.listed = 0;
}

/// Checks an army against the ruleset (one or more stacks of known creatures with at least one
/// creature each and at most a stack's most (ADV-ARM-007, E08 T50), in distinct slots below the
/// army slots) and returns its stacks by slot.
// rule: ADV-ARM-007
/// The towns' garrisons at the start (E09 T8a1, the town epic's design note §8), each checked as
/// an army ([`check_army`]) unless it is empty, on their towns' objects by object index.
///
/// # Errors
///
/// [`SetupError::Garrisons`] for a number other than the map's towns', then
/// [`SetupError::Garrison`] for the first invalid one by `TownId`.
fn garrisons(
    core: &Ruleset,
    part: &AdventureRuleset,
    map: &StaticMap,
    garrisons: &[Vec<ArmyStack>],
) -> Result<Table<Vec<ArmyStack>>, SetupError> {
    if garrisons.len() != map.towns().len() {
        return Err(SetupError::Garrisons(garrisons.len()));
    }
    let mut table = Table::new();
    // The static map holds at most a `TownId`'s towns ([`SetupError::Towns`]).
    for ((garrison, &index), town) in garrisons.iter().zip(map.towns()).zip(0..=u16::MAX) {
        let army = if garrison.is_empty() {
            Vec::new()
        } else {
            check_army(core, part, garrison).map_err(|error| SetupError::Garrison {
                town: TownId::new(town),
                error,
            })?
        };
        table.set(index, Some(army));
    }
    Ok(table)
}

fn check_army(
    core: &Ruleset,
    part: &AdventureRuleset,
    army: &[ArmyStack],
) -> Result<Vec<ArmyStack>, ArmyError> {
    if army.is_empty() {
        return Err(ArmyError::Empty);
    }
    let mut slots: Vec<Option<ArmyStack>> = vec![None; usize::from(part.params().army_slots())];
    for stack in army {
        let slot = slots
            .get_mut(usize::from(stack.slot))
            .ok_or(ArmyError::SlotOutOfRange(stack.slot))?;
        if slot.is_some() {
            return Err(ArmyError::DuplicateSlot(stack.slot));
        }
        if stack.count == 0 {
            return Err(ArmyError::EmptyStack(stack.slot));
        }
        if stack.count > part.params().max_stack_count() {
            return Err(ArmyError::TooManyCreatures(stack.slot));
        }
        if core.creature(stack.creature).is_none() {
            return Err(ArmyError::UnknownCreature(stack.slot));
        }
        *slot = Some(*stack);
    }
    Ok(slots.into_iter().flatten().collect())
}

#[cfg(test)]
impl AdventureState {
    /// Sets a hero's movement points (tests that need a given number of points).
    pub(crate) fn set_movement(&mut self, hero: HeroId, points: u32) {
        self.heroes
            .iter_mut()
            .filter(|h| h.id == hero)
            .for_each(|h| h.movement = points);
    }

    /// Sets a hero's day's maximum (tests of a maximum kept since the turn's start while the
    /// hero's army or details changed, E12 T4b).
    pub(crate) fn set_max_movement(&mut self, hero: HeroId, points: u32) {
        self.heroes
            .iter_mut()
            .filter(|h| h.id == hero)
            .for_each(|h| h.max_movement = points);
    }

    /// Writes the weekly contents at weekly place `place` (tests of the weekly invariants and
    /// hash, E08 T83b1; the visits and the week's step write them since T84b1 and T85a).
    pub(crate) fn set_weekly(&mut self, place: usize, weekly: Weekly) {
        self.weekly = self.weekly.as_deref().map(|block| {
            let mut entries = block.to_vec();
            entries[place] = weekly;
            entries.into()
        });
    }

    /// Writes the fraction of the monster at `index` (tests of the fractions' invariants and
    /// hash, E08 T83b2a; the week's step writes them since T85a); 0 removes it.
    pub(crate) fn set_fraction(&mut self, index: usize, fraction: u8) {
        self.fractions
            .set(index, (fraction > 0).then_some(fraction));
    }

    /// Gives `player` the key of `colour` (tests of the border gates, E08 T15b).
    pub(crate) fn give_key(&mut self, player: PlayerId, colour: u8) {
        Arc::make_mut(self.flags.get_or_insert_with(Arc::default)).give_key(player, colour);
    }

    /// Explores every tile for every player (tests of movement that walk past the tiles the
    /// heroes revealed at the start).
    pub(crate) fn explore_all(&mut self) {
        let (width, height, levels) = (self.map.width(), self.map.height(), self.map.levels());
        for grid in &mut self.explored {
            for level in 0..levels {
                for y in 0..height {
                    grid.set_run(Pos::new(0, y, level), width, true);
                }
            }
        }
    }
}

/// Whether a hero walks onto a tile's terrain: land (ADV-MAP-001, ADV-MOV-007; water needs a boat,
/// rock is never entered).
pub(crate) fn enterable_terrain(part: &AdventureRuleset, tile: &StaticTile) -> bool {
    matches!(part.passage(tile.terrain), Some(Passage::Land(_)))
}

/// The map's terrain shares (ADV-MAP-002, E08 T29; the original's `ai_map_terrain_shares`
/// 0x52B9C0, survey `E08-progression.md` §10.3): over the tiles of every level that are not
/// impassable and that no object blocks (a tile an object is visited from counts: the original's
/// map item bit +0xC 0x40, set on every tile but rock by `map_tiles_load` 0x4FE220 and cleared by
/// `tile_refresh_object` 0x505610 where an object blocks it; not the coast, as T29 had it: E08
/// T38b, decision 85), water included, how many there are, the water tiles among them, and per
/// Pathfinding level 0 to 2 the tiles whose straight step costs more than a step on native
/// terrain ([`AdventureRuleset::step_cost`] without a road; the original's 100). Known terrains
/// only: the static map checks them first.
fn terrain_shares(part: &AdventureRuleset, tiles: &[StaticTile]) -> TerrainShares {
    // rule: ADV-MAP-002
    let native = part.params().native_cost();
    let mut shares = TerrainShares::default();
    let counted = tiles
        .iter()
        .filter(|tile| !tile.blocked || tile.visitable)
        .filter_map(|tile| part.passage(tile.terrain).map(|p| (tile.terrain, p)))
        .filter(|&(_, passage)| passage != Passage::Impassable);
    for (terrain, passage) in counted {
        shares.tiles = shares.tiles.saturating_add(1);
        let water = u32::from(matches!(passage, Passage::Water(_)));
        shares.water = shares.water.saturating_add(water);
        for (level, rough) in (0..).zip(&mut shares.rough) {
            let costly = part
                .step_cost(terrain, level)
                .is_some_and(|cost| cost > native);
            *rough = rough.saturating_add(u32::from(costly));
        }
    }
    shares
}

#[cfg(test)]
mod tests;

/// Whether an object's monster data fits its type (ADV-MON-001): `levels` is the type's monster
/// levels (`Some(None)` a fixed monster, `Some(Some(_))` a random one), none for an object that
/// is no monster, which has no data. A fixed monster names a creature of the core that is no war
/// machine, a random one none; the count is at most [`MAX_MONSTER_COUNT`]; the monsters'
/// parameters know the disposition; the treasure names known resources once each, each amount
/// from 1 to [`MAX_GAIN`], and an artifact a hero may hold (E08 T61a).
fn check_monster(
    core: &Ruleset,
    part: &AdventureRuleset,
    levels: Option<Option<[u8; 2]>>,
    monster: Option<&MonsterSetup>,
) -> bool {
    let (levels, monster) = match (levels, monster) {
        (None, None) => return true,
        (Some(levels), Some(monster)) => (levels, monster),
        _ => return false,
    };
    let creature = match (levels, monster.creature) {
        (None, Some(creature)) => core
            .creature(creature)
            .is_some_and(|c| !c.flags.contains(CreatureFlag::WarMachine)),
        (Some(_), None) => true,
        _ => false,
    };
    let resources = monster
        .treasure
        .iter()
        .map(|(resource, _)| resource)
        .collect::<BTreeSet<_>>();
    creature
        && monster.count <= MAX_MONSTER_COUNT
        && part
            .params()
            .monsters()
            .and_then(|m| m.aggression(monster.disposition))
            .is_some()
        && resources.len() == monster.treasure.len()
        && monster.treasure.iter().all(|&(resource, amount)| {
            usize::from(resource.raw()) < core.resources().len() && (1..=MAX_GAIN).contains(&amount)
        })
        && holds::check_treasure_artifact(core, monster.artifact)
}

/// A guarded object's guards checked (ADV-PIK-004, E08 T21a): on an object that takes them
/// (`guarded`: a pile; since E08 T61a an artifact, a scroll, Pandora's Box, an event), their
/// stacks valid as a hero's army ([`check_army`]) with no war machine; the stacks in slot order.
fn check_guards(
    core: &Ruleset,
    part: &AdventureRuleset,
    guarded: bool,
    guards: &Guards,
) -> Option<Guards> {
    let army = check_army(core, part, &guards.army).ok()?;
    let machine = army.iter().any(|stack| {
        core.creature(stack.creature)
            .is_some_and(|c| c.flags.contains(CreatureFlag::WarMachine))
    });
    (guarded && !machine).then_some(Guards {
        army,
        question: guards.question,
    })
}

/// One of `choices` with equal chances (`random_between(0, n − 1)` in the original); none for no
/// choices, which the compiler rules out.
fn pick<'a, T>(choices: &'a [T], draws: &mut Rng) -> Option<&'a T> {
    let n = u32::try_from(choices.len()).unwrap_or(u32::MAX);
    choices.get(usize::try_from(draws.below(n)).unwrap_or(usize::MAX))
}

/// A monster's aggression drawn between `low` and `high` (ADV-MON-002, ADV-MON-014), inclusive,
/// low to high: without a draw when they are equal (the original's compliant and savage
/// monsters).
fn aggression_between([low, high]: [i8; 2], draws: &mut Rng) -> i8 {
    if low == high {
        return low;
    }
    let span = u32::from(high.abs_diff(low));
    let offset = u8::try_from(draws.range_inclusive(0, span)).unwrap_or(u8::MAX);
    low.saturating_add_unsigned(offset)
}
