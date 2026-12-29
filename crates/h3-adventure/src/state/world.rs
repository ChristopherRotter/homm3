//! A player's world of the adventure map (E31 T6e1; ADR-0030 point 14 as amended at T6d,
//! `docs/epics/E31-design.md` §5): a copy of the adventure state in which everything the player
//! may not know of the map ([`AdventureState::observe`]'s list, `docs/06-security.md`) is the
//! observation's fact, a plain guess from public facts, or nothing. Trusted tooling beside
//! `observe`, as `h3-battle`'s `world.rs`: **a change of what a viewer may know of the adventure
//! map changes this file in the same change** (the adventure lane's `TRAPS.md`).
//!
//! What it keeps (survey §5.2's rows 1 to 3, 5 to 8, 20, 21, 23, 40 and row 11's army):
//! - **The fog.** The tiles the viewer explored and their fringe keep their terrain, road, river
//!   and coast; every other tile is the deep fog, [`StaticTile::HIDDEN`] (blocked land with
//!   nothing of its own on it). Each tile's blocked, visitable and ground marks follow from the
//!   objects the world keeps, as the static map's follow from its objects.
//! - **The objects**, numbered anew in map order (the static map's, then those added in play,
//!   which the world's static map holds; none that left the map; an event only as the landing it
//!   refuses on a coast tile the viewer explored, an event that fires for nobody, E31 T7a,
//!   `landing_mark`): each typed object the
//!   viewer sees (ADV-FOG-004: any tile it covers explored, or on the fringe under `ADV-QUIRK-1`,
//!   a wandering monster's in either profile), whole, and since E31 T6e2 each it knows or one of
//!   its heroes marked (its observation names them, seen or not); each blocker cut to the tiles the viewer
//!   sees whole. Every per-object table moves with them; the guard flags, the teleporters' channels
//!   and the static lists are computed again on what stays (an unseen monolith's exit is none; a
//!   kept Subterranean Gate's pair the game's where the world keeps it, else none: E31 T6g).
//! - **The towns' slots** (AI-Q82 (3)): every `TownId` up to the highest the viewer sees keeps its
//!   place; an unseen one below it is a placeholder with no place on the map (the part's first
//!   town type, no tile, no owner, no garrison, no hero); none past it.
//! - **The heroes:** the viewer's own whole, every other it sees (ADV-FOG-006) with its tile,
//!   owner, identity and boat, its army as the game shows it ([`WorldShown::army`]: an ally's,
//!   its meeting's, E31 T6e4a; since E12 T32 its quick view's, ADV-INF-007), else guessed from
//!   its type ([`guessed_army`]), its formation
//!   loose, no tactics, no marks, no day spells; an unseen one is absent. Their boats and the
//!   empty boats the viewer sees (ADV-FOG-008), numbered anew, an empty boat with no owner or
//!   captain but the viewer's own.
//! - **What players know:** the viewer's team's explored tiles, every other team's layer empty;
//!   the viewer's purchases, keys, kind marks and Obelisks' marks, its knowledge of objects (no
//!   other player's).
//!
//! - **The objects' contents and guards** (E31 T6e2, AI-Q84; `world/contents.rs`, its module
//!   documentation the list): a monster's count, every guard, what an object gives, the mines', the
//!   banks', the map garrisons' and the quests' hidden parts, and the per-object blocks (the weekly
//!   objects, the dwellings, the camps, the fountains, the springs, the merchants, the emptied and
//!   sold entries), each the observation's fact or a plain guess. What the game shows the viewer
//!   beside the map's observation (a map garrison's level, an open window) is the caller's
//!   ([`WorldShown`]).
//!
//! - **The towns** (E31 T6e3; survey §5.2's rows 17 and 38; the town store's part is
//!   `h3_towns::Towns::world`): the viewer's own as they stand; every other town's garrison its
//!   upper bar (its garrison hero's army where one stands) as the viewer's level shows it
//!   (`world/contents.rs`, [`WorldShown::garrison_level`]), no garrison hero but the viewer's own
//!   (the observation names none: the popup's mark of one at the top level, TWN-VEW-001, is not
//!   kept), its formation loose, its boat spot its owner's team's (none elsewhere); the towns' sea
//!   points the viewer's own, every other player's 0.
//!
//! - **The seats' kinds** (survey §5.2 row 46, E31 T6e4b1): the viewer's own and a human's as they
//!   are, every other computer's its seat's start, 0 (GAM-SET-005's draw, which gives a computer's
//!   heroes their movement bonus; the Thieves' Guild alone shows it, TWN-TAV-009, not kept here).
//! - **The patrols** (GAM-HER-007, E12 T40): the viewer's own heroes', on the map or in a town's
//!   garrison ([`crate::OwnHeroView::patrol`]); no other hero has one in a world, a tavern's hero
//!   that kept its old one among them.
//! - **An open question's facts** (row 27, E31 T6e4b1; the caller's [`WorldShown::offer`]): kept at
//!   the object it names (`world/contents.rs`).
//!
//! - **The Grail** (survey §5.2 rows 4 and 19, E31 T6e4b2; the caller's [`WorldShown::grail`]):
//!   its place and presence as the caller guesses them from what the viewer is shown (`h3_game`'s
//!   world: its puzzle, its own heroes and towns), none without one; the numbered Obelisks it
//!   does not keep counted after its own (the puzzle's n is public, TWN-VEW-007).
//!
//! Another player's heroes' points are the game's part (`h3_game`'s `state/world.rs`: their day's
//! maximum in the world, row 31).

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ops::Range;

use h3_content::{FRINGE_SHOWS_OBJECTS, Formation, HeroType, HeroTypeId, Ruleset, TerrainId};
use h3_contracts::{ArmyStack, HeroId, PlayerId};

mod contents;

#[cfg(test)]
pub(in crate::state) use contents::{first_fortune, least_weekly};

use contents::{
    Viewer, left_table, renumber_targets, world_camps, world_dwellings, world_fortunes,
    world_quests, world_weekly,
};

use super::{
    AdventureState, Boat, Boats, HeldMarks, HeroOnMap, MapObject, Resolved, StaticMap, StaticTile,
    terrain_shares,
};
use crate::command::Offer;
use crate::fog;
use crate::persistent::{BitGrid, Table};
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId, RiverId, RoadId};
use crate::setup::{EventSetup, HUMAN_KIND, Holds, Pos, RewardRecord, Scenery, TileMask};

/// What the game shows a viewer of the adventure map beside the map's observation, which its
/// world keeps (E31 T6e2, AI-Q84: the caller's; `GameState::world` passes the game's at T6e4).
#[derive(Clone, Copy)]
pub struct WorldShown<'a> {
    /// A hero's type (public: its looks), whose starting troops make another player's hero's army
    /// in the world ([`guessed_army`]; none for a hero without a type).
    pub hero_type: &'a dyn Fn(HeroId) -> Option<HeroTypeId>,
    /// The army the game shows the viewer of another player's hero, which the world then keeps
    /// (E31 T6e4a: an ally's as it stands, GAM-TEM-004, its open meeting's other hero's among
    /// them, GAM-TEM-003; since E12 T32 every hero's its quick view shows, ADV-INF-007: its stacks
    /// packed from slot 0 at their counts or at their words' middle, `h3_game`'s world); none: the
    /// world guesses it ([`guessed_army`]).
    pub army: &'a dyn Fn(HeroId) -> Option<Vec<ArmyStack>>,
    /// The level at which the viewer sees the army of the map garrison or the town at an object
    /// index (`h3_game::MapGarrisonView`'s and `TownView`'s, TWN-VEW-002, -003, ADV-GAR-006: 3 to
    /// its owner's team or by Visions, else by its Taverns up to 2), 0 where the game shows it
    /// none.
    pub garrison_level: &'a dyn Fn(usize) -> u8,
    /// The object whose window is open to the viewer, by object index, kept as it stands in the
    /// world: a dwelling's or a Refugee Camp's hire window (its counts), a Black Market's (its
    /// stock and sold entries); none.
    pub window: Option<usize>,
    /// Whether the Artifact Merchants' window is open to the viewer (a town's market, TWN-STK-001:
    /// the stock kept).
    pub merchants: bool,
    /// The viewer's open offer (E31 T6e4b1, survey §5.2 row 27: the game's decision), whose
    /// facts the world keeps at the object it names (`world/contents.rs`): a guarded artifact's or
    /// scroll's guards' first stack, a dwelling's guards' creature and word, a monster's price to
    /// join (which tells its count); none.
    pub offer: Option<&'a Offer>,
    /// The world's Grail (E31 T6e4b2, survey §5.2 rows 4 and 19): its place and whether it lies
    /// buried there, the caller's guess from what the viewer is shown (`h3_game`'s world: its
    /// puzzle, its own heroes and towns); none for no Grail. The game's place is never in a view
    /// (decision 284).
    pub grail: Option<(Pos, bool)>,
}

impl core::fmt::Debug for WorldShown<'_> {
    /// The window, the merchants' flag, the offer and the Grail (the functions have no form to
    /// show).
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("WorldShown")
            .field("window", &self.window)
            .field("merchants", &self.merchants)
            .field("offer", &self.offer)
            .field("grail", &self.grail)
            .finish_non_exhaustive()
    }
}

impl AdventureState {
    /// `viewer`'s world of the adventure map (the module's documentation): what it sees as it is,
    /// what it may not know none or a plain guess, the objects and boats numbered anew, the
    /// `TownId`s up to the highest it sees; what the game shows it beside the map, `shown`.
    /// Its observation of the world is its observation of the game; two states that differ only
    /// in what it may not know give one world (but for what the module leaves to later tasks);
    /// the world of a world is that world.
    #[must_use]
    pub fn world(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        viewer: PlayerId,
        shown: &WorldShown<'_>,
    ) -> Self {
        let sight = Sight::new(
            self.explored(viewer),
            (self.map.width, self.map.height, self.map.levels),
            core.quirks().is_enabled(FRINGE_SHOWS_OBJECTS),
        );
        let seer = Viewer {
            core,
            part,
            player: viewer,
            shown,
            asked: shown.offer.and_then(|offer| self.offer_object(offer)),
        };
        let (map, old_of, army_left) = self.world_map(&seer, &sight);
        let (heroes, boats) = self.world_heroes(core, part, (viewer, &sight), shown);
        let unexplored = BitGrid::new(map.width, map.height, map.levels);
        let explored = (0..self.explored.len())
            .map(|layer| {
                let own = layer == self.map.layer(viewer);
                Clone::clone(if own {
                    &self.explored[layer]
                } else {
                    &unexplored
                })
            })
            .collect();
        // The viewer's heroes, on the map or in a garrison: theirs are the only per-hero entries.
        let kept = |hero: HeroId| {
            (self.heroes.iter())
                .chain(self.town_heroes().iter().map(|(_, hero)| hero))
                .any(|kept| kept.id == hero && kept.owner == viewer)
        };
        let ours = |old: usize| (self.owner(old)).is_some_and(|owner| self.allied(owner, viewer));
        Self {
            players: self.players,
            explored,
            occupancy: None,
            added: None,
            flags: self
                .flags
                .as_deref()
                .and_then(|flags| {
                    flags.world(viewer, map.obelisks.len(), |number| {
                        old_of[map.obelisks[number]]
                            .and_then(|old| self.map.obelisks.iter().position(|&n| n == old))
                    })
                })
                .map(Arc::new),
            difficulty: self.difficulty,
            seats: self.seats,
            army_left,
            visits: self
                .visits
                .as_deref()
                .and_then(|visits| {
                    // A looted bank is known by its mark (its hint reads its guards as they
                    // stand), a find or the Pyramid as the viewer's team left it (ADV-VIS-006).
                    let emptied = |old: usize| {
                        let bank = (self.object_at(old).object_type)
                            .and_then(|id| part.object_type(id))
                            .is_some_and(|ty| matches!(ty.kind, ObjectKind::Bank(_)));
                        self.saw_emptied(viewer, old)
                            || (bank && self.knows(viewer, old) && self.is_emptied(old))
                    };
                    visits.world(
                        (map.objects.len(), &old_of),
                        (viewer, shown.window),
                        emptied,
                        kept,
                    )
                })
                .map(Arc::new),
            owners: (!map.ownables.is_empty()).then(|| {
                (map.ownables.iter())
                    .map(|&index| old_of[index].and_then(|old| self.owner(old)))
                    .collect()
            }),
            weekly: world_weekly(self, part, (&map, &old_of), viewer),
            visited: self.visited.as_deref().and_then(|held| {
                held.world(kept, |id| {
                    heroes.binary_search_by_key(&id, |h| h.id).is_ok()
                })
            }),
            dwellings: world_dwellings(self, part, (&map, &old_of), shown, ours),
            camps: world_camps(self, (core, part), (&map, &old_of), shown.window),
            fractions: Table::new(),
            fortunes: world_fortunes(part, &map),
            quests: world_quests(&map, viewer),
            springs: None,
            town_heroes: self.town_heroes.as_deref().and_then(|all| {
                // The viewer's own garrison heroes: another's is never in a world (the
                // observation names none, E31 T6e3), its army the town's garrison there.
                let seen: Vec<_> = (all.iter())
                    .filter(|(town, hero)| {
                        hero.owner == viewer
                            && (map.town_object(*town)).is_some_and(|index| old_of[index].is_some())
                    })
                    .cloned()
                    .collect();
                (!seen.is_empty()).then(|| Arc::new(seen))
            }),
            day_spells: kept_by_hero(self.day_spells.as_deref(), kept),
            merchants: Arc::new(self.merchants.world(
                shown.merchants,
                viewer,
                shown.grail.is_some_and(|(_, buried)| buried),
            )),
            map: Arc::new(map),
            heroes,
            boats,
        }
    }

    /// Whether `viewer` knows the ground of a tile (ADV-FOG-004, ADV-FOG-005): one its team
    /// explored or on its fringe, as its observation and its world keep the terrain of those
    /// alone; no tile off the map.
    pub fn ground_known(&self, viewer: PlayerId) -> impl Fn(Pos) -> bool + '_ {
        let map = &*self.map;
        let none = || fog::Sight::none(map.width, map.height, map.levels);
        let planes = self.explored(viewer).map_or_else(none, fog::Sight::of);
        let height = usize::from(map.height);
        move |pos| {
            let row = usize::from(pos.level) * height + usize::from(pos.y);
            let word = row * planes.stride + usize::from(pos.x / 64);
            map.index(pos).is_some()
                && (planes.explored[word] | planes.fringe[word]) >> (pos.x % 64) & 1 == 1
        }
    }

    /// The world's static map for `sight` (the module's documentation), with the old object
    /// index of each of its objects (none for a town's placeholder) and the armies left on them
    /// (`world/contents.rs`).
    fn world_map(
        &self,
        viewer: &Viewer<'_>,
        sight: &Sight,
    ) -> (StaticMap, Vec<Option<usize>>, Table<Vec<ArmyStack>>) {
        let (core, part) = (viewer.core, viewer.part);
        let map = &*self.map;
        let mut tiles = alloc::vec![StaticTile::HIDDEN; map.tiles.len()];
        let mut coast = alloc::vec![0; map.coast.len()];
        sight.near_runs(|run| {
            let grounds = &map.tiles[run.clone()];
            for (tile, ground) in tiles[run.clone()].iter_mut().zip(grounds) {
                *tile = bare_tile(ground.terrain, ground.road, ground.river);
            }
            for index in run {
                coast[index / 64] |= map.coast[index / 64] & 1 << (index % 64);
            }
        });
        let town_type = (part.object_types().iter())
            .position(|ty| matches!(ty.kind, ObjectKind::Town { .. }))
            .and_then(|at| u16::try_from(at).ok())
            .map(ObjectTypeId::from_raw);
        // An object the viewer knows (ADV-VIS-006) or one of its heroes marked (E31 T6e2): its
        // observation names it by type and anchor whether it sees it or not (a Cover of Darkness
        // hides an explored tile again, TWN-COV-001), so its world keeps it.
        let own: Vec<HeroId> = (self.heroes.iter())
            .chain(self.town_heroes().iter().map(|(_, hero)| hero))
            .filter(|hero| hero.owner == viewer.player)
            .map(|hero| hero.id)
            .collect();
        let remembered = self
            .visits()
            .map(|visits| visits.remembered(viewer.player, &own));
        let remembers = |index: usize| {
            remembered
                .as_ref()
                .is_some_and(|remembered| remembered(index))
        };
        // The objects the viewer sees a tile of or remembers, with the tiles it sees: a pass over
        // every object of the map that reads their places alone, before any is copied.
        let all = || map.objects.iter().chain(self.added_objects());
        let seen: Vec<(usize, &MapObject, u64)> = all()
            .enumerate()
            .filter_map(|(index, object)| {
                let event = object.event().is_some();
                // An event's landing lies on a tile the viewer explored: near it too.
                let seen = sight.sees(object, event || object.monster.is_some());
                let kept =
                    seen != 0 || (!event && object.object_type.is_some() && remembers(index));
                (kept && !self.is_removed(index)).then_some((index, object, seen))
            })
            .collect();
        let mut objects = Vec::with_capacity(seen.len() + map.towns.len());
        let mut old_of = Vec::with_capacity(objects.capacity());
        let mut left = Vec::new();
        let mut towns = 0;
        let explored = self.explored(viewer.player);
        for (index, object, seen) in seen {
            let kept = if object.event().is_some() {
                landing_mark(map, explored, object)
            } else if object.object_type.is_some() {
                let (world, army) = self.world_object(viewer, index, object);
                left.extend(army.map(|army| (index, army)));
                Some(world)
            } else {
                cut(object, seen)
            };
            let Some(kept) = kept else { continue };
            if let Some(town) = map.town_id(index) {
                for _ in towns..town.raw() {
                    objects.push(placeholder(town_type));
                    old_of.push(None);
                }
                towns = town.raw().saturating_add(1);
            }
            objects.push(kept);
            old_of.push(Some(index));
        }
        let new_of = inverse(&old_of, map.objects.len() + self.added_objects().len());
        let new = |old: usize| new_of.get(old).copied().flatten();
        renumber_targets(&mut objects, new);
        let left = (left.into_iter())
            .filter_map(|(old, army)| new(old).map(|index| (index, army)))
            .collect();
        let mut world = StaticMap::bare((map.width, map.height, map.levels), (tiles, coast), 0);
        world.put_all(objects);
        world.list_objects(core, part);
        world.quest_words = self.world_quest_words(&world, &old_of);
        world.teams = map.teams;
        // Each computer's kind (survey §5.2 row 46, E31 T6e4b1: GAM-SET-005's draw, for
        // its movement bonus): the viewer's own and a human's (public) kept, another's the
        // seat's start, 0.
        world.kinds = core::array::from_fn(|at| {
            let kind = map.kinds[at];
            if at == viewer.player.index() || kind == HUMAN_KIND {
                kind
            } else {
                0
            }
        });
        // The patrols (E12 T40, GAM-HER-007): the viewer's own heroes' alone, as it is told them.
        world.patrols = (map.patrols.iter())
            .filter(|(hero, _)| own.contains(hero))
            .copied()
            .collect();
        // The Grail's place (survey §5.2 rows 4 and 19, E31 T6e4b2): the caller's, from the
        // viewer's puzzle ([`WorldShown::grail`]). The numbered Obelisks the world does not keep
        // still count: the puzzle's n is public (TWN-VEW-007).
        world.grail = viewer.shown.grail.map(|(at, _)| at);
        world.unseen_obelisks = map.obelisk_count().saturating_sub(world.obelisk_count());
        // Without the surfaces' check: a kept teleporter's visitable tile may lie under the deep
        // fog, and the build checked the game's. A kept gate leads where the game's does if the
        // world keeps that gate too, else nowhere (E31 T6g: the kept gates paired anew sent a fair
        // hero back and forth through one gate, the engine taking it to the game's pair).
        world.channels = super::channels::build::<false>(&world, part)
            .unwrap_or_default()
            .with_gate_pairs(|tile| self.map.channels().gate_pair(tile));
        world.finish_world(part, sight);
        (world, old_of, left_table(left))
    }

    /// The world's heroes and boats (the module's documentation): the viewer's heroes and those
    /// it sees, another player's with the army the game shows it (else a guess), loose, without tactics and listed in id
    /// order among its owner's; the boats they are in and the empty ones it sees.
    fn world_heroes(
        &self,
        core: &Ruleset,
        part: &AdventureRuleset,
        (viewer, sight): (PlayerId, &Sight),
        shown: &WorldShown<'_>,
    ) -> (Vec<HeroOnMap>, Option<Boats>) {
        let mut heroes: Vec<HeroOnMap> = (self.heroes.iter())
            .filter(|hero| hero.owner == viewer || sight.shows(hero.pos))
            .cloned()
            .collect();
        let boats = self.boats.as_ref().and_then(|boats| {
            world_boats(boats, &self.map, (&mut heroes, viewer), |pos| {
                sight.shows(pos)
            })
        });
        let slots = part.params().army_slots();
        for at in 0..heroes.len() {
            let hero = &heroes[at];
            if hero.owner != viewer {
                let listed = heroes[..at]
                    .iter()
                    .filter(|h| h.owner == hero.owner)
                    .count();
                let hero = &mut heroes[at];
                hero.army = (shown.army)(hero.id).unwrap_or_else(|| {
                    (shown.hero_type)(hero.id)
                        .and_then(|ty| core.hero_type(ty))
                        .map_or_else(Vec::new, |ty| guessed_army(ty, slots))
                });
                hero.formation = Formation::Loose;
                hero.tactics = false;
                hero.listed = u32::try_from(listed).unwrap_or(u32::MAX);
            }
        }
        (heroes, boats)
    }
}

/// Another player's hero's army in a player's world (survey §5.2 row 11; `E31-design.md` §5: a
/// plain guess): each stack of its type's starting army at the low end of its range, from slot 0,
/// at most `slots`; none for a type without one.
pub(crate) fn guessed_army(hero_type: &HeroType, slots: u8) -> Vec<ArmyStack> {
    (hero_type.army.iter().zip(0..slots))
        .map(|(stack, slot)| ArmyStack {
            slot,
            creature: stack.creature,
            count: u32::from(stack.count[0]),
        })
        .collect()
}

impl StaticMap {
    /// Puts `objects` on this map, which holds none yet, in their order: what [`Self::put`] marks
    /// for each, read from the set bits of their masks alone (`TileMask::offsets` tests all 48
    /// places of each, a tenth of a small map's world).
    fn put_all(&mut self, objects: Vec<MapObject>) {
        for (at, object) in objects.iter().enumerate() {
            let event = object.event().is_some();
            for place in set_bits(object.blocked.bits()).filter(|_| !event) {
                if let Some(index) = self.offset_of(object.anchor, place) {
                    self.tiles[index].blocked = true;
                }
            }
            for place in set_bits(object.visitable.bits()) {
                let Some(index) = self.offset_of(object.anchor, place) else {
                    continue;
                };
                let (listed, bits) = if event {
                    (&mut self.events, &mut self.event_tiles)
                } else {
                    self.tiles[index].visitable = true;
                    (&mut self.visits, &mut self.typed_visits)
                };
                listed.entry(index).or_default().push(at);
                if object.object_type.is_some() {
                    bits[index / 64] |= 1 << (index % 64);
                }
            }
        }
        self.objects = objects;
    }

    /// The index of the tile at the place `place` of a mask anchored at `anchor` (its bit's
    /// number), if it is on the map.
    fn offset_of(&self, anchor: Pos, place: u8) -> Option<usize> {
        self.offset(anchor, place % TileMask::COLUMNS, place / TileMask::COLUMNS)
    }

    /// [`Self::finish`] for the world of `sight`: its terrain shares counted by terrain over the
    /// tiles near the viewer (no other has a terrain the rules know), each terrain's asked of the
    /// rules once. Its content hash is left out ([`Self::content_hash`] computes it for who asks: a
    /// byte at a time over every tile, it was a third of an XL world).
    fn finish_world(&mut self, part: &AdventureRuleset, sight: &Sight) {
        self.mark_near_monsters();
        self.mark_grounds(part);
        // The last count is every terrain the rules do not know: no share is one of them.
        let unknown = part.terrains().len();
        let mut counts = alloc::vec![0_u32; unknown + 1];
        sight.near_runs(|run| {
            for tile in &self.tiles[run] {
                let counted = !tile.blocked || tile.visitable;
                counts[usize::from(tile.terrain.raw()).min(unknown)] += u32::from(counted);
            }
        });
        for (terrain, count) in (0..).map(TerrainId::from_raw).zip(counts) {
            let one = terrain_shares(part, &[bare_tile(terrain, None, None)]);
            self.shares.tiles += one.tiles * count;
            self.shares.water += one.water * count;
            for (rough, one) in self.shares.rough.iter_mut().zip(one.rough) {
                *rough += one * count;
            }
        }
    }
}

/// A tile of this ground with no object on it.
const fn bare_tile(terrain: TerrainId, road: Option<RoadId>, river: Option<RiverId>) -> StaticTile {
    StaticTile {
        terrain,
        road,
        river,
        blocked: false,
        visitable: false,
        no_native: false,
        winds: false,
        hole: false,
    }
}

/// The numbers of the bits set in `bits`, the lowest first.
fn set_bits(mut bits: u64) -> impl Iterator<Item = u8> {
    core::iter::from_fn(move || {
        let lowest = u8::try_from(bits.trailing_zeros())
            .ok()
            .filter(|_| bits != 0);
        bits &= bits.wrapping_sub(1);
        lowest
    })
}

/// What a viewer sees of the tiles, as planes of words built once a world (E31 T6g: the fringe
/// read tile by tile was 61 % of an XL world's cost, an object's 48 offsets tested one by one a
/// quarter of the rest): the tiles it sees whole (explored, or on the fringe under `ADV-QUIRK-1`;
/// ADV-FOG-004, ADV-FOG-005) and the tiles near it (explored or on the fringe). Both empty for a
/// viewer not of the game.
pub(in crate::state) struct Sight {
    /// Words a row (the width divided by 64, rounded up).
    stride: usize,
    width: u16,
    height: u16,
    /// The tiles seen whole, where they are not [`Self::near`]'s: their blocked and visitable
    /// marks, the heroes and boats there.
    explored: Option<Plane>,
    /// The tiles seen whole or on the fringe: their ground, a wandering monster's tiles.
    near: Plane,
}

/// A plane of tiles, level by level, row by row, `stride` words a row, the tile of column `x` as
/// bit `x % 64` of word `x / 64`, with what the window of each anchor holds of it: the eight
/// columns up to it by the six rows up to it, every tile a [`TileMask`] anchored there can hold.
/// Most objects of a map lie wholly in the fog or wholly in sight, and one bit tells.
struct Plane {
    tiles: Vec<u64>,
    /// The anchors whose window holds a tile of the plane.
    any: Vec<u64>,
    /// The anchors whose window lies on the map, every tile of it in the plane.
    all: Vec<u64>,
}

impl Plane {
    /// The plane of `tiles`, `stride` words a row and `height` rows a level.
    fn new(tiles: Vec<u64>, stride: usize, height: u16) -> Self {
        let level = stride * usize::from(height);
        Self {
            any: windows(&tiles, (stride, level), |a, b| a | b),
            all: windows(&tiles, (stride, level), |a, b| a & b),
            tiles,
        }
    }
}

/// For each anchor of a plane `tiles` (`stride` words a row, `level` words a level) the tiles of
/// its window joined by `join`, a tile off the map clear: the columns doubled up from one to
/// eight, then the rows from one to two, four and six.
fn windows(
    tiles: &[u64],
    (stride, level): (usize, usize),
    join: impl Fn(u64, u64) -> u64,
) -> Vec<u64> {
    let mut plane = tiles.to_vec();
    for row in plane.chunks_exact_mut(stride) {
        for by in [1, 2, 4] {
            let mut before = 0;
            for word in row.iter_mut() {
                let moved = *word << by | before;
                before = *word >> (64 - by);
                *word = join(*word, moved);
            }
        }
    }
    for level in plane.chunks_exact_mut(level) {
        for rows in [1, 2, 2] {
            // The last row first: each reads the rows above it as the step before left them.
            for at in (0..level.len()).rev() {
                let above = at
                    .checked_sub(rows * stride)
                    .map_or(0, |above| level[above]);
                level[at] = join(level[at], above);
            }
        }
    }
    plane
}

impl Sight {
    /// The sight of a viewer who explored `explored` ([`fog::Sight::of`]) on a map of these
    /// dimensions (none explored: a viewer not of the game), its fringe shown whole when
    /// `shows_objects` (`ADV-QUIRK-1`).
    pub(in crate::state) fn new(
        explored: Option<&BitGrid>,
        (width, height, levels): (u16, u16, u8),
        shows_objects: bool,
    ) -> Self {
        let planes =
            explored.map_or_else(|| fog::Sight::none(width, height, levels), fog::Sight::of);
        let stride = planes.stride;
        let near = (planes.explored.iter().zip(&planes.fringe))
            .map(|(explored, fringe)| explored | fringe)
            .collect();
        Self {
            stride,
            width,
            height,
            explored: (!shows_objects).then(|| Plane::new(planes.explored, stride, height)),
            near: Plane::new(near, stride, height),
        }
    }

    /// The tiles the viewer sees whole.
    fn shown(&self) -> &Plane {
        self.explored.as_ref().unwrap_or(&self.near)
    }

    /// The first word of row `y` of `level`'s plane.
    fn row(&self, y: u16, level: u8) -> usize {
        (usize::from(level) * usize::from(self.height) + usize::from(y)) * self.stride
    }

    /// The word of a plane and the bit in it of `pos`, a tile of the map.
    fn bit(&self, pos: Pos) -> (usize, u32) {
        let word = self.row(pos.y, pos.level) + usize::from(pos.x / 64);
        (word, u32::from(pos.x % 64))
    }

    /// Whether the viewer sees `pos`, a tile of the map, whole: its blocked and visitable marks,
    /// the heroes and boats there.
    pub(in crate::state) fn shows(&self, pos: Pos) -> bool {
        let (word, bit) = self.bit(pos);
        self.shown().tiles[word] >> bit & 1 == 1
    }

    /// Gives `each` the runs of the tiles near the viewer, explored or on its fringe (their ground
    /// kept), by tile index, in the map's order of tiles (level by level, row by row), a run at
    /// most a word of the plane long.
    fn near_runs(&self, mut each: impl FnMut(Range<usize>)) {
        let width = usize::from(self.width);
        for (row, words) in self.near.tiles.chunks_exact(self.stride).enumerate() {
            for (at, &word) in words.iter().enumerate() {
                let (mut start, mut left) = (row * width + at * 64, word);
                while left != 0 {
                    let clear = left.trailing_zeros();
                    let set = (left >> clear).trailing_ones();
                    let from = start + clear as usize;
                    let to = from + set as usize;
                    each(from..to);
                    // A run to the word's end leaves nothing.
                    left = (left >> clear).checked_shr(set).unwrap_or(0);
                    start = to;
                }
            }
        }
    }

    /// The tiles of `object`'s footprint (its blocked, visitable and drawn tiles) the viewer sees,
    /// as a [`TileMask`]'s bits: seen whole, or on the fringe for a wandering monster's (in either
    /// profile, E08 decision 40). A tile off the map is not seen.
    pub(in crate::state) fn sees(&self, object: &MapObject, monster: bool) -> u64 {
        let plane = if monster { &self.near } else { self.shown() };
        let footprint = object.blocked.bits() | object.visitable.bits() | object.drawn.bits();
        let anchor = object.anchor;
        // An anchor past the map's edge has no bit of its own.
        if anchor.x < self.width && anchor.y < self.height {
            let (word, bit) = self.bit(anchor);
            if plane.any[word] >> bit & 1 == 0 {
                return 0;
            }
            if plane.all[word] >> bit & 1 == 1 {
                return footprint;
            }
        }
        self.window(&plane.tiles, anchor, footprint)
    }

    /// The tiles of `footprint`, a [`TileMask`]'s bits from `anchor`, set in `plane`, as its bits
    /// (bit `row × COLUMNS + column` the tile `column` left of the anchor and `row` above it), read
    /// a row of eight columns at a time up to the footprint's last row; a tile off the map (left
    /// or above it, or past its width or height, as an anchor past the right or bottom edge has)
    /// is clear.
    fn window(&self, plane: &[u64], anchor: Pos, footprint: u64) -> u64 {
        let columns = u32::from(TileMask::COLUMNS);
        let mut bits = 0;
        for row in 0..TileMask::ROWS {
            let shift = u32::from(row) * columns;
            let Some(y) = anchor
                .y
                .checked_sub(u16::from(row))
                .filter(|_| footprint >> shift != 0)
            else {
                break;
            };
            if y >= self.height {
                continue;
            }
            let at = self.row(y, anchor.level);
            let words = &plane[at..at + self.stride];
            // The eight columns anchor.x - 7 ..= anchor.x, the lowest first: bit k the column
            // 7 - k left of the anchor, so reversed. Bits past the width are clear in the plane.
            let low = i32::from(anchor.x) - i32::from(TileMask::COLUMNS - 1);
            let eight = if low < 0 {
                words[0] << low.unsigned_abs()
            } else {
                let (word, bit) = (low.unsigned_abs() / 64, low.unsigned_abs() % 64);
                let next = |w: usize| words.get(w).copied().unwrap_or(0);
                let word = usize::try_from(word).unwrap_or(usize::MAX);
                let high = if bit > 64 - columns {
                    next(word.saturating_add(1)) << (64 - bit)
                } else {
                    0
                };
                next(word) >> bit | high
            };
            let eight = u8::try_from(eight & 0xFF).unwrap_or(0).reverse_bits();
            bits |= u64::from(eight) << shift;
        }
        bits & footprint
    }
}

/// `object`, a blocker, cut to its tiles the viewer sees whole (`shown`, its footprint's bits
/// [`Sight::sees`] gives); none when none is.
fn cut(object: &MapObject, shown: u64) -> Option<MapObject> {
    let keep = |mask: TileMask| TileMask::from_bits(mask.bits() & shown);
    let (blocked, visitable) = (keep(object.blocked), keep(object.visitable));
    (blocked.bits() | visitable.bits() != 0).then(|| MapObject {
        blocked,
        visitable,
        drawn: keep(object.drawn),
        ..object.clone()
    })
}

/// What a world keeps of `object`, an event (AI-STUB-45 lifted, E31 T7a, AI-Q94; ADR-0030 point
/// 14): the landing it refuses on a coast tile the viewer's team explored (ADV-SEA-003: the
/// refusal tells of an event there, as the original's path shows a human the tile unreachable;
/// a human's path never ends on an unexplored tile, `SearchFog::Human`), as an event on those of
/// its tiles alone that fires for nobody, gives nothing and has no guards; none where it lies on
/// no such tile. Nothing else of an event is kept: no player's view holds one (ADV-FOG-007), and
/// on such a tile it neither fires for the viewer nor stops a path in the world.
fn landing_mark(
    map: &StaticMap,
    explored: Option<&BitGrid>,
    object: &MapObject,
) -> Option<MapObject> {
    let refused = |(column, row): (u8, u8)| {
        map.offset_pos(object.anchor, column, row)
            .is_some_and(|pos| {
                map.is_coast(pos) && explored.is_some_and(|explored| explored.get(pos))
            })
    };
    let bits = (object.visitable.offsets())
        .filter(|&tile| refused(tile))
        .fold(0, |bits, (column, row)| {
            bits | 1 << (u32::from(row) * u32::from(TileMask::COLUMNS) + u32::from(column))
        });
    let keep = |mask: TileMask| TileMask::from_bits(mask.bits() & bits);
    (bits != 0).then(|| MapObject {
        blocked: keep(object.blocked),
        visitable: TileMask::from_bits(bits),
        drawn: keep(object.drawn),
        contents: Vec::new(),
        monster: None,
        guards: None,
        holds: Holds::Event(alloc::boxed::Box::new(EventSetup {
            record: RewardRecord::default(),
            colours: 0,
            computer: false,
            remove: false,
        })),
        resolved: Resolved::Nothing,
        ..object.clone()
    })
}

/// An unseen town's place in the world (AI-Q82 (3)): `town_type`, on no tile, holding nothing.
fn placeholder(town_type: Option<ObjectTypeId>) -> MapObject {
    MapObject {
        anchor: Pos::new(0, 0, 0),
        blocked: TileMask::default(),
        visitable: TileMask::default(),
        object_type: town_type,
        contents: Vec::new(),
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        scenery: Scenery::Ownable,
        holds: Holds::Town {
            formation: Formation::Loose,
        },
        resolved: Resolved::Nothing,
    }
}

/// The new index of each of `objects` old objects, from the old index of each new one.
fn inverse(old_of: &[Option<usize>], objects: usize) -> Vec<Option<usize>> {
    let mut new_of = alloc::vec![None; objects];
    for (new, old) in old_of.iter().enumerate() {
        if let Some(old) = *old {
            new_of[old] = Some(new);
        }
    }
    new_of
}

impl HeldMarks {
    /// The world's: the marks of the heroes `kept` holds, the facings of those `on` its map (public
    /// to who sees them, ADV-MOV-017); none when it is left empty.
    fn world(
        &self,
        kept: impl Fn(HeroId) -> bool,
        on: impl Fn(HeroId) -> bool,
    ) -> Option<Arc<Self>> {
        let marks = self.marks.iter().filter(|(hero, _)| kept(*hero));
        let held = Self {
            marks: marks.cloned().collect(),
            facings: self.facings.of_those(on),
        };
        (!held.is_empty()).then(|| Arc::new(held))
    }
}

/// The entries of a block by hero id that `kept` holds; none when none is.
fn kept_by_hero<T: Clone>(
    block: Option<&Vec<(HeroId, T)>>,
    kept: impl Fn(HeroId) -> bool,
) -> Option<Arc<Vec<(HeroId, T)>>> {
    block.and_then(|block| {
        let kept: Vec<_> = block
            .iter()
            .filter(|(hero, _)| kept(*hero))
            .cloned()
            .collect();
        (!kept.is_empty()).then(|| Arc::new(kept))
    })
}

/// The world's boats (ADV-FOG-008): those the world's `heroes` are in (an own hero's as it is,
/// another's on its hero's tile) and the empty ones on a tile `shows` holds, numbered anew in
/// index order, an empty boat's owner and captain none but `viewer`'s own; the heroes' boats
/// renumbered. None when the world keeps no boat.
fn world_boats(
    boats: &Boats,
    map: &StaticMap,
    (heroes, viewer): (&mut [HeroOnMap], PlayerId),
    shows: impl Fn(Pos) -> bool,
) -> Option<Boats> {
    let mut world = Boats {
        records: Table::new(),
        empty: BitGrid::new(map.width, map.height, map.levels),
    };
    let mut next = 0;
    // In index order: a hero's new boat number is at most the old one, so no later boat's old
    // number meets a hero already renumbered.
    for (index, boat) in boats.records.iter() {
        let number = u32::try_from(index).unwrap_or(u32::MAX);
        let captain = heroes.iter_mut().find(|hero| hero.boat == Some(number));
        let kept = match captain {
            Some(hero) => {
                let tile = if hero.owner == viewer {
                    boat.tile
                } else {
                    hero.pos
                };
                hero.boat = u32::try_from(next).ok();
                Some(Boat { tile, ..*boat })
            }
            None if !boat.aboard && !boat.gone && shows(boat.tile) => {
                world.empty.set(boat.tile, true);
                let own = boat.owner.filter(|&owner| owner == viewer);
                Some(Boat {
                    owner: own,
                    captain: boat.captain.filter(|_| own.is_some()),
                    ..*boat
                })
            }
            None => None,
        };
        if let Some(boat) = kept {
            world.records.set(next, Some(boat));
            next += 1;
        }
    }
    (next > 0).then_some(world)
}
