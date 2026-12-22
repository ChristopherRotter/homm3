//! The reachable-tiles query (E08 T7b; a first-class core query, ADR-0006 guardrail; the env's
//! action is a destination among its tiles, ADR-0017 point 8): every tile a hero can reach today
//! with the points it would have left there, and the path chosen to it.
//!
//! The search is Dijkstra's by points left, the most first: each step is priced at the points the
//! search has for its source tile, the most it found (ties keep the path found first, in the
//! order of tiles and of [`DIRECTIONS`]). It keeps one path per tile, as the original's pathfinder
//! does (0x56B440: one node per tile, each step priced at the node's points left, a node replaced
//! only by a strictly better one) and VCMI's. That is exact only while more points on a tile are
//! never worse, which the diagonal exception (ADV-MOV-006) breaks: a diagonal from swamp costs 175
//! with 175 to 247 points but 247 with more, so 257 points on the swamp leave 10 after it and 245
//! leave 70. Then a path that reaches a tile on the way with fewer points can end with more, or
//! reach a tile the search does not (rare, within the last ~250 points of a day; measured in
//! `E08-log.md`). Without the exception the search matches an exhaustive one exactly. Every path
//! it reports is one `MoveHero` accepts, and it reports every tile one step away
//! (property-tested); a client may send any other payable path.
//!
//! A tile an object is visited from (ADV-OBJ-003) is a destination, never a tile on the way: the
//! search reaches it and goes no further from it, with the points the hero keeps after the visit
//! (a pickup's on the tile before, E08 T13b; a Cartographer's on its tile, T14a). Neither such a
//! tile of an object not visited from above is reached from the three tiles above it, nor are
//! those tiles reached from it when the hero stands there (ADV-OBJ-004, T14a). A border gate whose
//! key the hero's owner holds is not visited: its tile is one like any other, on the way or at
//! the end (ADV-VIS-005, T15b); a gate is visited from above (the ruleset part requires it), so
//! the search goes on from it in every direction. Another hero's tile is a destination too, its
//! visit a battle with another player's (GAM-BAT-004, E08 T19a) or a meeting with an own one
//! (GAM-MET-001, T50), from any direction, whatever object lies under it. A tile a monster guards (ADV-MON-005) is a destination as well:
//! the search does not go on from it, but from the hero's own tile (ADV-MON-006, E08 T20a2b; the
//! original's pathfinder, 0x56BC05).
//!
//! A flying or water-walking hero (E08 T41; ADV-MOV-009, ADV-MOV-010) is searched over two kinds
//! of node per tile, as the original's pathfinder keeps two (flags bit 10, 0x4B1C4B): a stop node,
//! where a move may end and a visit be made from, and a pass node, over which a flight or a water
//! walk only goes on (`AdventureState::passage`'s table). Each node is replaced only by a strictly
//! better one of its kind, and records the kind of the node it was entered from (the original's
//! bit 11, 0x4B1B15), so that a path follows each node's predecessor of its kind. A flying hero's
//! search goes on over guarded tiles (0x56BBCE). Its destinations are the stop nodes. What most
//! tiles are to it does not depend on the step (a free land tile a stop, plain water a pass): the
//! search looks at each tile once ([`Ground`], E12 T42) and asks `passage` for the rest. A walking
//! hero's search keeps its one node per tile and its own loop (`bench-check`).
//!
//! Boats (E08 T73b; ADV-SEA-002 to -005, increment 8's design note §9). A hero in a boat is
//! searched over one node per tile, every water tile a stop, by `AdventureState::passage`'s rows of
//! a boat and a boat's prices (`Pricing::sail`, the drop of `Pricing::left_by`): a landing onto a
//! free coastal tile, a visit from the boat's tile (an object's, another hero's) and a water tile a
//! monster guards are destinations it goes no further from, a landing with the points its
//! conversion leaves (`converted_points` to the land's maximum, as the move's). A walking hero's
//! water neighbour is tested out of its loop, only where another hero stands in a boat or an empty
//! boat lies: the hero is visited, the boat boarded (with a boat's drop and the conversion to the
//! sea's maximum, as a flyer's and a water walker's boarding), each a destination. Events stay
//! unseen, at sea as on land (decision 131).

use alloc::collections::BinaryHeap;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use core::cell::OnceCell;
use core::cmp::Reverse;

use h3_content::Ruleset;
use h3_contracts::{ArmyStack, HeroId};
use h3_heroes::{HeroDetails, free_boarding};

use crate::movement::{
    DIRECTIONS, Pricing, converted_points, day_movement, day_points, details_of, sea_day_points,
};
use crate::persistent::BitGrid;
use crate::ruleset::{AdventureRuleset, Passage};
use crate::setup::Pos;
use crate::state::{
    AdventureState, Entry, Fog, HeroOnMap, Meets, Mode, Node, Side, StaticMap, StaticTile,
    VisitMarks, enterable_terrain,
};

/// What a search reads besides its window: the state, the rules, the hero's pricing and owner,
/// and whether another hero stands, or an empty boat lies, on each of the window's tiles.
struct Search<'s> {
    state: &'s AdventureState,
    part: &'s AdventureRuleset,
    map: &'s StaticMap,
    pricing: Pricing<'s>,
    hero: HeroId,
    /// The hero's owner with its team's explored layer, resolved once (E10 T3a, `bench-check`).
    side: Side,
    /// Whether another hero stands on the slot's tile (on land, or on water in a boat), an empty
    /// boat lies there (E08 T73b: on water only, so a land tile's flag is a hero's) or it is a
    /// `coast` kind's water entrance (E08 T125a: [`StaticMap::coast_entrances`]).
    occupied: Vec<bool>,
    /// Whether the map holds a monster, so that a tile may be guarded (E08 T20a2b; since E08
    /// T83b2a a monster added in play counts): the search asks [`Search::guarded`] only then
    /// (`bench-check`).
    guards: bool,
    /// The tiles an object added in play covers, if one was added (E08 T83b2a): a walker's step
    /// asks the live tile there too, where the static map marks nothing (`bench-check`).
    added: Option<&'s BitGrid>,
    /// What a boarding's and a landing's conversion reads (E08 T73; ADV-SEA-002, ADV-SEA-003):
    /// the core, the hero's details, its day's maximum and its army; derived only at a boarding
    /// or a landing met (`bench-check`). Since E08 T115a the hero's timed marks too (a landing's
    /// maximum has its week's land points).
    surface: (
        &'s Ruleset,
        Option<&'s HeroDetails>,
        u32,
        &'s [ArmyStack],
        &'s VisitMarks,
    ),
}

impl Search<'_> {
    /// The tile a pass node on `at` is priced from under the compromise (`ADV-QUIRK-15` off;
    /// increment 15's design note §11.1, E08 T142b): [`StaticTile::HIDDEN`] where the owner has
    /// not explored it, else the tile as it stands now. Out of the layered search's loop.
    #[inline(never)]
    fn assumed(&self, at: Pos) -> StaticTile {
        if self.state.explored_by(self.side, at) {
            self.state.live(at, self.map.at(at))
        } else {
            StaticTile::HIDDEN
        }
    }

    /// The points a boarding keeps of `left` on the boat's tile `tile` (E08 T73; ADV-SEA-002):
    /// the boat's drop, then the conversion to the sea's maximum (`converted_points`), as the
    /// move leaves them. Out of the search's hot loop: boats are rare.
    #[cold]
    fn boarded(&self, tile: &StaticTile, left: u32) -> u32 {
        let (core, details, ..) = self.surface;
        let player = self.side.player;
        let lighthouses = self.state.lighthouse_points(self.part, player);
        let computer = self.state.computer_points(core, self.part, player);
        self.converted(
            self.pricing.sail_left_after(tile, left),
            sea_day_points(core, self.part, details, (lighthouses, computer)),
        )
    }

    /// The points a landing keeps of `left`, the points after its drop (E08 T73b; ADV-SEA-003):
    /// the conversion to the land's maximum (`day_points` for the hero's army), as the move's.
    /// The maximum is derived at the first landing a boat's search meets and kept in `land` for
    /// the rest: nothing it reads changes during a query (E12 T7, E12 decision 29 (a); increment
    /// 1's design note §11). The cell is the boat's search's own, so that [`Search`], which the
    /// walking search reads, keeps its layout (`bench-check`: a field there cost `reach-xl-144`'s
    /// `Reach::search` +3.9 %).
    #[cold]
    fn landed(&self, land: &OnceCell<u32>, left: u32) -> u32 {
        let new = *land.get_or_init(|| {
            let (core, details, _, army, visited) = self.surface;
            let week = visited.week_land_points(self.part);
            let computer = self
                .state
                .computer_points(core, self.part, self.side.player);
            day_points(core, self.part, details, army, (week, computer))
        });
        self.converted(left, new)
    }

    /// [`converted_points`] of `points` from the hero's day's maximum to `new`, with its free
    /// boarding.
    fn converted(&self, points: u32, new: u32) -> u32 {
        let (core, details, old, ..) = self.surface;
        let free = details.is_some_and(|details| free_boarding(details, core));
        converted_points(points, (old, new), free)
    }
}

impl Search<'_> {
    /// What the tile `pos` of the slot `slot` is to a flight (`flies`) or a water walk
    /// ([`Ground`]): [`AdventureState::passage`]'s rows, by the tile as it stands now. A tile no
    /// object is visited from has no top to step across (ADV-OBJ-004), and a hero or an empty boat
    /// there is `occupied` (a town's besieged visitor, unmarked there, stands on a visitable tile).
    // rule: ADV-MOV-007, ADV-MOV-008, ADV-MOV-009, ADV-MOV-010
    fn ground(&self, slot: usize, pos: Pos, flies: bool) -> Ground {
        if !self.state.explored_by(self.side, pos) {
            return Ground::Hidden;
        }
        let tile = self.state.live(pos, self.map.at(pos));
        if self.occupied[slot] || tile.visitable {
            return Ground::Met;
        }
        match self.part.passage(tile.terrain) {
            Some(Passage::Land(_)) if !tile.blocked => Ground::Free,
            Some(Passage::Land(_)) if flies => Ground::Over,
            Some(Passage::Water(_)) if flies || !tile.blocked => Ground::Over,
            _ => Ground::Closed,
        }
    }

    /// The prices of the steps from `from` with `points` left ([`Pricing::step`]), by whether the
    /// target has a road, then by whether the step is diagonal: a step reads nothing else of its
    /// target (ADV-MOV-003, D-2), so a node's eight steps are priced at once.
    fn prices(&self, from: &StaticTile, points: u32) -> [[u32; 2]; 2] {
        let onto = |to: &StaticTile| {
            [false, true].map(|diagonal| self.pricing.step(from, to, diagonal, points))
        };
        let plain = onto(&StaticTile {
            road: None,
            ..*from
        });
        match from.road {
            Some(_) => [plain, onto(from)],
            None => [plain; 2],
        }
    }

    /// Whether a monster guards `pos` (ADV-MON-005), out of the search's hot loop.
    #[cold]
    #[inline(never)]
    fn guarded(&self, pos: Pos) -> bool {
        self.state.may_guard(pos) && self.state.guard_of(self.part, pos).is_some()
    }
}

/// What a tile is to a flying or a water-walking hero's search (E12 T42, `bench-check`): which of
/// its two nodes a step onto it may make, found when the search first meets the tile and kept for
/// the other steps onto it (nothing it reads changes during a query). [`Self::Free`],
/// [`Self::Over`] and [`Self::Closed`] are [`AdventureState::passage`]'s rows that read neither the
/// step's direction nor the kind of its source node, but for a water walk's step up off an
/// object's tile (`expand_layered`'s `across`); the rest stays the passage's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ground {
    /// Not met yet.
    Unmet,
    /// An explored land tile with no object, hero or boat on it: a stop node.
    Free,
    /// Explored, and only passed over: water with nothing to meet on it, or a tile an object
    /// blocks for a flight.
    Over,
    /// Explored rock, or a tile an object blocks for a water walk: never entered.
    Closed,
    /// Not explored: a pass node at the most, which the passage decides (`Fog`). True of the side
    /// a search has ([`AdventureState::side`]), never of [`Side::revealed`], which no explored
    /// layer tells and the passage reads every tile as explored for.
    Hidden,
    /// A hero, a boat or a visited object on it: the passage decides.
    Met,
}

/// The bit of a node's direction byte that says its predecessor is a pass node (a flying or
/// water-walking hero's search, E08 T41); the low three bits are the direction.
const FROM_PASS: u8 = 8;

/// The tiles a hero can reach today ([`AdventureState::reach`]): a window of the map around the
/// hero, as far as its points can take it, with the points left on each tile reached and the
/// direction of the step the chosen path enters it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    origin: Pos,
    start: usize,
    left: u16,
    top: u16,
    width: u16,
    height: u16,
    points: Vec<Option<u32>>,
    via: Vec<u8>,
    /// A flying or water-walking hero's pass nodes, by slot (E08 T41): the points left on each
    /// and its direction byte; empty for a walking hero.
    passing: Vec<Option<u32>>,
    passing_via: Vec<u8>,
}

impl Reach {
    /// The search from `hero`'s tile with `points` (its points left, or since E31 T2d the
    /// caller's: [`AdventureState::reach_with`]), its steps priced by its details in the game's
    /// store (E08 T40).
    fn search(
        state: &AdventureState,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        (hero, points): (&HeroOnMap, u32),
    ) -> Self {
        let map = state.map();
        let spells = state.day_spells(hero.id);
        let movement = day_movement(core, details_of(heroes, hero.id), spells);
        let mode = Mode::of(&movement, hero.boat, Fog::of(core));
        let pricing = Pricing::new(core, part, &hero.army, (&movement, spells));
        // No step costs less than the cheapest straight step, so none goes farther than this: a
        // boat's every step is one at sea (a landing's priced from its water tile, E08 T73b).
        let cheapest = match mode {
            Mode::Sail(_) => pricing.sail_cheapest(),
            _ => pricing.cheapest(),
        };
        let radius = u16::try_from(points / cheapest).unwrap_or(u16::MAX);
        let origin = hero.pos;
        let left = origin.x.saturating_sub(radius);
        let top = origin.y.saturating_sub(radius);
        let right = origin.x.saturating_add(radius).min(map.width() - 1);
        let bottom = origin.y.saturating_add(radius).min(map.height() - 1);
        let (width, height) = (right - left + 1, bottom - top + 1);
        let size = usize::from(width) * usize::from(height);
        let mut reach = Self {
            origin,
            start: usize::from(origin.y - top) * usize::from(width) + usize::from(origin.x - left),
            left,
            top,
            width,
            height,
            points: vec![None; size],
            via: vec![0; size],
            passing: Vec::new(),
            passing_via: Vec::new(),
        };
        // Another hero's tile: a visit, which ends the path (GAM-BAT-004, GAM-MET-001); an empty
        // boat's: a boarding, which does too (ADV-SEA-002, E08 T73b); a coast bank's water
        // entrance: a visit (E08 T125a; marked in the boats' loop, chained: a pass of its own
        // before the loop cost the walking search +1.9 %, `bench-check`). Whether one of them
        // lies on the window's water (another hero in a boat, an empty boat, such an entrance)
        // decides whether the walking search looks at water at all (`bench-check`).
        let mut occupied = vec![false; size];
        let mut afloat = false;
        for other in state.heroes().iter().filter(|h| h.id != hero.id) {
            if let Some(slot) = reach.slot(other.pos) {
                occupied[slot] = true;
                afloat |= other.boat.is_some();
            }
        }
        if !map.towns().is_empty() {
            reach.unmark_visitors(state, hero, &mut occupied);
        }
        let boats = state.boats().map(|(_, boat)| boat);
        let empty = boats.filter(|boat| !boat.aboard && !boat.gone);
        let water = empty
            .map(|boat| boat.tile)
            .chain(map.coast_entrances().iter().copied());
        for tile in water {
            if let Some(slot) = reach.slot(tile) {
                occupied[slot] = true;
                afloat = true;
            }
        }
        let details = details_of(heroes, hero.id);
        let search = Search {
            state,
            part,
            map,
            pricing,
            hero: hero.id,
            side: state.side(hero.owner),
            occupied,
            guards: map.any_monster() || state.added_tiles().is_some(),
            added: state.added_tiles(),
            surface: (
                core,
                details,
                hero.max_movement,
                &hero.army,
                state.visit_marks(hero.id),
            ),
        };
        reach.points[reach.start] = Some(points);
        if let Mode::Sail(boat) = mode {
            reach.search_sail(&search, boat, points);
            return reach;
        }
        if mode != Mode::Walk {
            reach.search_layered(&search, mode, points);
            return reach;
        }
        if afloat || search.added.is_some() {
            reach.search_walking::<true>(&search, points);
        } else {
            reach.search_walking::<false>(&search, points);
        }
        reach
    }

    /// The search without the tiles of the heroes in refuge from `hero`'s owner (ADV-OBJ-011; E12
    /// T8a, E12's increment 1 design note §4; [`AdventureState::refuge`]: another owner's, on a
    /// Sanctuary's entrance), as `MoveHero` refuses a step there: no destination and no passage.
    /// The walking search met such a tile as any other hero's, a visit (a destination it goes no
    /// further from), which is cleared here; a flight's or a water walk's search never enters it
    /// (`passage` rejects the step, since E12 decision 43 a flight's pass too), and a boat lands
    /// on no hero. After the search, by its caller, so that the
    /// search's code is `master`'s: a pass before its loop, however cold, moved the walking loop's
    /// code +1.6 % (`bench-check`, `reach-xl-144`); a map without a Sanctuary never asks.
    // rule: ADV-OBJ-011
    fn without_refuges(
        mut self,
        state: &AdventureState,
        part: &AdventureRuleset,
        hero: &HeroOnMap,
    ) -> Self {
        if state.map().any_sanctuary() {
            self.clear_refuges(state, part, hero);
        }
        self
    }

    /// [`Self::without_refuges`]'s clearing.
    #[cold]
    #[inline(never)]
    fn clear_refuges(&mut self, state: &AdventureState, part: &AdventureRuleset, hero: &HeroOnMap) {
        for other in state.heroes().iter().filter(|h| h.id != hero.id) {
            if let Some(slot) = self
                .slot(other.pos)
                .filter(|_| state.refuge(part, hero.owner, other))
            {
                self.points[slot] = None;
                self.via[slot] = 0;
            }
        }
    }

    /// Unmarks in `occupied` the tile of each hero of another team than `hero`'s that stands on a
    /// town's entrance (E09 T8a2; TWN-VIS-002; [`AdventureState::besieges`]: the tile's object a
    /// town, the one `visit_at` reads, whose visitor it is since E09 T67b): the walking search meets the town there, which that
    /// visitor defends (`visit_at`: since E09 T8b2b visited from the tile before, the siege
    /// against the visitor, a destination as a monster's), as `MoveHero`'s step visits it, so
    /// that the search's loop tests nothing more (its occupied branch would meet a field battle);
    /// a map without towns never asks (`bench-check`).
    // rule: TWN-VIS-002
    #[cold]
    #[inline(never)]
    fn unmark_visitors(&self, state: &AdventureState, hero: &HeroOnMap, occupied: &mut [bool]) {
        for other in state.heroes().iter().filter(|h| h.id != hero.id) {
            if let Some(slot) = self
                .slot(other.pos)
                .filter(|_| state.besieges(hero.owner, other))
            {
                occupied[slot] = false;
            }
        }
    }

    /// A walking hero's search: Dijkstra's over one node per tile, the most points first (ties by
    /// slot), from the hero's tile with `points`. `AFLOAT`: the window holds an empty boat or
    /// another hero in a boat, whose water tiles the search then looks at (E08 T73b); without, its
    /// loop is the one before boats (`bench-check`). The rare case also serves a map where an
    /// object was added in play (E08 T83b2a): its tiles the search then asks the live tile of
    /// where the static map marks nothing. A variant of its own for them changed the compiler's
    /// inlining of the plain loop and cost more than it saved (`bench-check`).
    fn search_walking<const AFLOAT: bool>(&mut self, search: &Search<'_>, points: u32) {
        let mut queue = BinaryHeap::new();
        // ADV-OBJ-004: a hero standing on the tile of an object not visited from above leaves it
        // toward none of the three tiles above (E08 T14a); the start's own expansion only, so the
        // search's hot loop has no test for it.
        let closed = search.state.closed_above(search.part, self.origin);
        self.expand::<true, AFLOAT>(search, &mut queue, self.start, points, closed);
        while let Some((points, Reverse(slot))) = queue.pop() {
            if self.points[slot] != Some(points) {
                continue;
            }
            self.expand::<false, AFLOAT>(search, &mut queue, slot, points, false);
        }
    }

    /// Relaxes the steps from `slot`, reached with `points` left, in the eight directions; a
    /// tile reached with more points than before goes on the queue unless a visit or a guard ends
    /// the path there. `START` is the hero's own tile, whose steps up are skipped when `closed`;
    /// `AFLOAT` as [`Self::search_walking`]'s.
    // rule: ADV-OBJ-003, ADV-OBJ-004, ADV-VIS-005, GAM-BAT-004, ADV-MON-006
    #[inline(always)]
    fn expand<const START: bool, const AFLOAT: bool>(
        &mut self,
        search: &Search<'_>,
        queue: &mut BinaryHeap<(u32, Reverse<usize>)>,
        slot: usize,
        points: u32,
        closed: bool,
    ) {
        let (state, part, pricing) = (search.state, search.part, &search.pricing);
        let at = self.pos(slot);
        let from = search.map.at(at);
        for (dir, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
            if START && closed && dy < 0 {
                continue;
            }
            let Some(next) = self.neighbour(slot, dx, dy) else {
                continue;
            };
            let pos = self.pos(next);
            let to = search.map.at(pos);
            // The same tile checks as MoveHero's (ADV-MOV-007, ADV-MOV-008, ADR-0016 point 4).
            if !state.explored_by(search.side, pos) {
                continue;
            }
            if !enterable_terrain(part, &to) {
                // Water: a hero in a boat visited, an empty boat boarded (E08 T73b), out of the
                // loop, only where one is and in a window holding one (`bench-check`).
                if AFLOAT && search.occupied[next] {
                    self.afloat(search, &from, (next, dir), points);
                }
                continue;
            }
            // Another hero is a visit (GAM-BAT-004, GAM-MET-001), but not from above onto the
            // tile of an object not visited from above (ADV-OBJ-004: the object under it decides,
            // E08 T33). Else what objects still on the map cover there (the
            // occupancy layer): a visit ends the path (ADV-OBJ-003), a blocked tile, a visit not
            // built yet or one entered from above against ADV-OBJ-004 stops it, and a gate the
            // owner holds the key of is crossed (ADV-VIS-005), as a garrison of its team
            // (ADV-GAR-004, E08 T114a1): `visit_at` with the owner, as `MoveHero`'s step.
            // Directions 3 to 5 step down (DIRECTIONS).
            let mut visit = false;
            if search.occupied[next] {
                if (3..=5).contains(&dir) && state.closed_above(part, pos) {
                    continue;
                }
                visit = true;
            } else if to.blocked
                || to.visitable
                || (AFLOAT && search.added.is_some_and(|added| added.get(pos)))
            {
                let live = state.live_placed(pos, to);
                let live = match search.added {
                    Some(added) if AFLOAT && added.get(pos) => state.added_live(pos, live),
                    _ => live,
                };
                if live.visitable {
                    match state.visit_at(part, search.side.player, pos) {
                        Some(v) if v.from_above || !(3..=5).contains(&dir) => visit = !v.pass,
                        _ => continue,
                    }
                } else if live.blocked {
                    continue;
                }
            }
            let price = pricing.walking_step(&from, &to, dir % 2 == 1, points);
            let Some(left) = points.checked_sub(price) else {
                continue;
            };
            let left = pricing.walking_left_after(&to, left);
            if self.points[next].is_none_or(|best| left > best) {
                self.points[next] = Some(left);
                self.via[next] = dir as u8;
                // A step onto a guarded tile ends the path there too (ADV-MON-006), asked only
                // of a tile the search improves, on a map with monsters (`bench-check`).
                if !visit && !(search.guards && search.guarded(pos)) {
                    queue.push((left, Reverse(next)));
                }
            }
        }
    }

    /// A walking hero's step from `from` onto the water tile of `next` in `dir` with `points`
    /// (E08 T73b; increment 8's design note §9), where another hero stands in a boat, an empty
    /// boat lies or (E08 T125a) a `coast` kind's water entrance is: as `MoveHero`'s `check_step`,
    /// not down across the top of an object's tile (ADV-OBJ-004), a hero visited from `from`
    /// (GAM-BAT-004, GAM-MET-001) with the walker's drop, else the boat boarded (ADV-SEA-002) with
    /// a boat's drop and the conversion ([`Search::boarded`]), else the bank visited from `from`
    /// ([`AdventureState::is_coast_entrance`]: none where another object is visited from it) with
    /// the walker's drop; each a destination the search goes no further from. The step is priced
    /// as the walker's from its land tile.
    // rule: ADV-SEA-002, GAM-BAT-004, GAM-MET-001
    #[cold]
    #[inline(never)]
    fn afloat(
        &mut self,
        search: &Search<'_>,
        from: &StaticTile,
        (next, dir): (usize, usize),
        points: u32,
    ) {
        let (state, pricing) = (search.state, &search.pricing);
        let pos = self.pos(next);
        if (3..=5).contains(&dir) && state.closed_above(search.part, pos) {
            return;
        }
        let to = search.map.at(pos);
        let price = pricing.walking_step(from, &to, dir % 2 == 1, points);
        let Some(left) = points.checked_sub(price) else {
            return;
        };
        let hero = state
            .heroes()
            .iter()
            .any(|h| h.pos == pos && h.id != search.hero);
        let left = if hero {
            pricing.walking_left_after(&to, left)
        } else if state.is_empty_boat(pos) {
            search.boarded(&to, left)
        } else if state.is_coast_entrance(search.part, pos) {
            pricing.walking_left_after(&to, left)
        } else {
            return;
        };
        self.improve((next, Node::Stop), left, dir as u8);
    }

    /// A hero in a boat's search (E08 T73b; increment 8's design note §9; ADV-SEA-003 to -005):
    /// Dijkstra's over one node per tile, the most points first (ties by slot), from the boat's
    /// tile with `points`, every step one [`AdventureState::passage`] allows the boat `boat` (each
    /// a stop), priced from the water tile ([`Pricing::sail`]) with the drop of
    /// [`Pricing::left_by`]. A landing, a visit and a water tile a monster guards are destinations
    /// the search goes no further from; a landing keeps the points of its conversion
    /// ([`Search::landed`]).
    // rule: ADV-SEA-003, ADV-SEA-004, ADV-SEA-005, ADV-MON-006
    fn search_sail(&mut self, search: &Search<'_>, boat: u32, points: u32) {
        let mut queue = BinaryHeap::new();
        let land = OnceCell::new();
        self.expand_sail((search, &land), &mut queue, boat, self.start, points);
        while let Some((points, Reverse(slot))) = queue.pop() {
            if self.points[slot] != Some(points) {
                continue;
            }
            self.expand_sail((search, &land), &mut queue, boat, slot, points);
        }
    }

    /// Relaxes the steps of a hero in the boat `boat` from `slot`, reached with `points` left, in
    /// the eight directions ([`Self::search_sail`]; `land`, the query's land points once met).
    fn expand_sail(
        &mut self,
        (search, land): (&Search<'_>, &OnceCell<u32>),
        queue: &mut BinaryHeap<(u32, Reverse<usize>)>,
        boat: u32,
        slot: usize,
        points: u32,
    ) {
        let (state, part, pricing) = (search.state, search.part, &search.pricing);
        let mode = Mode::Sail(boat);
        let at = self.pos(slot);
        let from = search.map.at(at);
        let mover = (search.side, search.hero, mode);
        for (dir, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
            let Some(next) = self.neighbour(slot, dx, dy) else {
                continue;
            };
            let pos = self.pos(next);
            let Ok(entry) = state.passage(part, mover, (at, Node::Stop), pos, dir, 0) else {
                continue;
            };
            // A boat's every entry is a stop (`sail_entry`): what it meets, if anything.
            let met = entry.stop.flatten();
            let Some(left) = points.checked_sub(pricing.sail(&from, dir % 2 == 1, points)) else {
                continue;
            };
            let left = pricing.left_by(mode, met, &entry.tile, left);
            let left = match met {
                Some(Meets::Land(_)) => search.landed(land, left),
                _ => left,
            };
            if self.improve((next, Node::Stop), left, dir as u8)
                && met.is_none()
                && !(search.guards && search.guarded(pos))
            {
                queue.push((left, Reverse(next)));
            }
        }
    }

    /// A flying or water-walking hero's search (E08 T41): Dijkstra's over the nodes (tile, kind),
    /// the most points first (ties by slot, then the stop node first), from the hero's tile as a
    /// stop node with `points`. Out of line: inlined into [`Self::search`], its tiles' grounds
    /// moved the walking loop's code there (+1.8 %, `reach-xl-144`; E12 T42, `bench-check`).
    #[inline(never)]
    fn search_layered(&mut self, search: &Search<'_>, mode: Mode, points: u32) {
        let size = self.points.len();
        self.passing = vec![None; size];
        self.passing_via = vec![0; size];
        let mut grounds = vec![Ground::Unmet; size];
        let mut queue = BinaryHeap::new();
        let start = (self.start, Node::Stop);
        self.expand_layered((search, &mut grounds), &mut queue, mode, start, points);
        while let Some((points, Reverse(index))) = queue.pop() {
            let node = (
                index / 2,
                if index % 2 == 0 {
                    Node::Stop
                } else {
                    Node::Pass
                },
            );
            if self.node_points(node) != Some(points) {
                continue;
            }
            self.expand_layered((search, &mut grounds), &mut queue, mode, node, points);
        }
    }

    /// The points left on a node, if the search reached it.
    fn node_points(&self, (slot, kind): (usize, Node)) -> Option<u32> {
        match kind {
            Node::Stop => self.points[slot],
            Node::Pass => self.passing[slot],
        }
    }

    /// Relaxes the steps from the node `(slot, kind)`, reached with `points` left, in the eight
    /// directions (a flying or water-walking hero, E08 T41): each step [`AdventureState::passage`]
    /// allows, priced from and to the tiles as they stand now, makes the step's stop node, its
    /// pass node or both; a node reached with more points than before goes on the queue unless a
    /// visit ends the path there, or a guard does for a hero that does not fly (ADV-MON-006: a
    /// flight goes on over guarded tiles, 0x56BBCE). `grounds` holds what the search knows of its
    /// tiles ([`Ground`], E12 T42): a step that could leave its target's only node no more points
    /// than it has is passed over before anything is read, and the passage is asked only where
    /// the ground does not say.
    // rule: ADV-MOV-009, ADV-MOV-010, ADV-MON-006
    fn expand_layered(
        &mut self,
        (search, grounds): (&Search<'_>, &mut [Ground]),
        queue: &mut BinaryHeap<(u32, Reverse<usize>)>,
        mode: Mode,
        (slot, kind): (usize, Node),
        points: u32,
    ) {
        let (state, part, pricing) = (search.state, search.part, &search.pricing);
        let at = self.pos(slot);
        // A pass over a tile the owner has not explored, under the compromise (`ADV-QUIRK-15`
        // off, E08 T142b): its steps are priced from the tile assumed, never the one there.
        let from = if kind == Node::Pass && mode == Mode::Fly(Fog::Assumed) {
            search.assumed(at)
        } else {
            state.live(at, search.map.at(at))
        };
        let mover = (search.side, search.hero, mode);
        let prices = search.prices(&from, points);
        // The most points a straight and a diagonal step can leave, if one can be paid.
        let most = [0, 1].map(|odd| points.checked_sub(prices[0][odd].min(prices[1][odd])));
        // Up off an object's tile only the passage tells a water walk's steps (ADV-OBJ-004).
        let across = from.visitable && !mode.flies();
        for (dir, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
            let (Some(next), Some(most)) = (self.neighbour(slot, dx, dy), most[dir % 2]) else {
                continue;
            };
            if grounds[next] == Ground::Unmet {
                grounds[next] = search.ground(next, self.pos(next), mode.flies());
            }
            let ground = grounds[next];
            // What the step could improve; a boarding may leave more than the step does.
            let best = match ground {
                Ground::Closed => continue,
                Ground::Free => self.points[next],
                Ground::Over | Ground::Hidden => self.passing[next],
                Ground::Met | Ground::Unmet => None,
            };
            if best.is_some_and(|best| most <= best) {
                continue;
            }
            let pos = self.pos(next);
            let entry = match ground {
                Ground::Free | Ground::Over if !(across && dy < 0) => Entry {
                    tile: state.live(pos, search.map.at(pos)),
                    stop: (ground == Ground::Free).then_some(None),
                    pass: ground == Ground::Over,
                },
                _ => match state.passage(part, mover, (at, kind), pos, dir, 0) {
                    Ok(entry) => entry,
                    Err(_) => continue,
                },
            };
            let price = prices[usize::from(entry.tile.road.is_some())][dir % 2];
            let Some(price_left) = points.checked_sub(price) else {
                continue;
            };
            let left = pricing.left_after(&entry.tile, price_left);
            let via = dir as u8 | if kind == Node::Pass { FROM_PASS } else { 0 };
            let guarded = || !mode.flies() && search.guards && search.guarded(pos);
            // A boarding keeps the points a boat's drop and the conversion leave (E08 T73,
            // ADV-SEA-002; the move's `Pricing::left_by` and `converted_points`).
            let stop = match entry.stop {
                Some(Some(Meets::Board(_))) => search.boarded(&entry.tile, price_left),
                _ => left,
            };
            if let Some(met) = entry.stop
                && self.improve((next, Node::Stop), stop, via)
                && met.is_none()
                && !guarded()
            {
                queue.push((left, Reverse(next * 2)));
            }
            if entry.pass && self.improve((next, Node::Pass), left, via) && !guarded() {
                queue.push((left, Reverse(next * 2 + 1)));
            }
        }
    }

    /// Records `left` points on a node entered by `via` when they are more than it had; whether
    /// they were.
    fn improve(&mut self, (slot, kind): (usize, Node), left: u32, via: u8) -> bool {
        let (points, vias) = match kind {
            Node::Stop => (&mut self.points, &mut self.via),
            Node::Pass => (&mut self.passing, &mut self.passing_via),
        };
        if points[slot].is_some_and(|best| left <= best) {
            return false;
        }
        points[slot] = Some(left);
        vias[slot] = via;
        true
    }

    /// The window's slot of `pos`, if the window holds it.
    fn slot(&self, pos: Pos) -> Option<usize> {
        let column = pos.x.checked_sub(self.left).filter(|&c| c < self.width)?;
        let row = pos.y.checked_sub(self.top).filter(|&r| r < self.height)?;
        (pos.level == self.origin.level)
            .then(|| usize::from(row) * usize::from(self.width) + usize::from(column))
    }

    /// The tile of a slot.
    fn pos(&self, slot: usize) -> Pos {
        let width = usize::from(self.width);
        let column = u16::try_from(slot % width).unwrap_or(u16::MAX);
        let row = u16::try_from(slot / width).unwrap_or(u16::MAX);
        Pos::new(self.left + column, self.top + row, self.origin.level)
    }

    /// The slot one step `dx`, `dy` from `slot`, if the window holds it.
    fn neighbour(&self, slot: usize, dx: i8, dy: i8) -> Option<usize> {
        let width = usize::from(self.width);
        let column = (slot % width).checked_add_signed(isize::from(dx))?;
        let row = (slot / width).checked_add_signed(isize::from(dy))?;
        (column < width && row < usize::from(self.height)).then(|| row * width + column)
    }

    /// The tile the hero stands on.
    pub const fn origin(&self) -> Pos {
        self.origin
    }

    /// The points the hero would have left on `pos` (on its own tile: its points now), if it can
    /// reach it today; for a tile it visits a pickup from, the points it keeps after the visit on
    /// the tile before.
    pub fn points_left(&self, pos: Pos) -> Option<u32> {
        self.slot(pos).and_then(|slot| self.points[slot])
    }

    /// The chosen path to `pos`, if the hero can reach it: the tiles it steps onto, in order,
    /// without its own (empty for its own tile), as `MoveHero` takes them (a visit's tile last).
    /// A flying or water-walking hero's path follows each node's predecessor of the kind it
    /// recorded (E08 T41).
    pub fn path(&self, pos: Pos) -> Option<Vec<Pos>> {
        let mut slot = self.slot(pos)?;
        self.points[slot]?;
        let width = isize::try_from(self.width).unwrap_or(isize::MAX);
        let mut path = Vec::new();
        let mut pass = false;
        while pass || slot != self.start {
            path.push(self.pos(slot));
            // Back along the step that entered the node: the chain ends at the start's stop node.
            let via = if pass {
                self.passing_via[slot]
            } else {
                self.via[slot]
            };
            let (dx, dy) = DIRECTIONS[usize::from(via & !FROM_PASS)];
            pass = via & FROM_PASS != 0;
            slot = slot.wrapping_add_signed(-(isize::from(dy) * width + isize::from(dx)));
        }
        path.reverse();
        Some(path)
    }

    /// Every tile the hero can reach today but its own, row by row, with the points it would have
    /// left there.
    pub fn tiles(&self) -> impl Iterator<Item = (Pos, u32)> + '_ {
        self.points
            .iter()
            .enumerate()
            .filter_map(|(slot, points)| points.map(|points| (self.pos(slot), points)))
            .filter(|&(pos, _)| pos != self.origin)
    }
}

impl AdventureState {
    /// The tiles `hero` can reach today over the tiles its owner has explored (ADV-MOV-008), if it
    /// is on the map (see [`Reach`]). The caller decides whose hero it may ask about. `heroes` is
    /// the game's store of heroes' details, as for [`Self::apply`] (E08 T20a2b): the hero's
    /// Pathfinding prices its steps (E08 T40), its flying and water walking price them and decide
    /// where it passes and stops (T41).
    // rule: ADV-MOV-008
    pub fn reach(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        hero: HeroId,
    ) -> Option<Reach> {
        self.hero(hero).map(|hero| {
            Reach::search(self, core, part, heroes, (hero, hero.movement))
                .without_refuges(self, part, hero)
        })
    }

    /// The tiles `hero` could reach with `points` movement points in the place of the points it
    /// has left, if it is on the map, searched as [`Self::reach`] searches (ADV-MOV-008: over the
    /// tiles its owner has explored). Since E31 T2d (`cross-lane`, the ai lane's): the original's
    /// computer runs the pathfinder from every enemy hero with its day's maximum plus 800
    /// (`ai_enemy_reach_fold` 0x4280E0, [`Self::day_maximum_of`]).
    // rule: ADV-MOV-008
    pub fn reach_with(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        heroes: &[Arc<HeroDetails>],
        (hero, points): (HeroId, u32),
    ) -> Option<Reach> {
        self.hero(hero).map(|hero| {
            Reach::search(self, core, part, heroes, (hero, points))
                .without_refuges(self, part, hero)
        })
    }
}

#[cfg(test)]
mod tests;
