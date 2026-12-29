//! The store of towns (ADR-0028 point 4; E09 increment 1's design note §4): every town's record
//! by `h3_contracts::TownId`, held by the game state beside the adventure's.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::{FortLevel, TownId};
use h3_kernel::{CanonicalHash, Rng, StateHasher};

use crate::TOWN_STATE_HASH_VERSION;
use crate::build::built_with;
use crate::building::BuildingId;
use crate::capture::{capitol_limit, standing_capitol};
use crate::growth::first_creatures;
use crate::name::{NameDraw, TownName};
use crate::pond::PondDraw;
use crate::record::{Summoned, Town, TownEvent, TownStatic};
use crate::ruleset::{MAX_CREATURE_INDEXES, TownRuleset};
use crate::siege::fort_level;

/// The most towns a store holds: one per [`TownId`].
pub const MAX_TOWNS: usize = 1 << 16;

/// A town's public facts (E09 design §26, §31): what every viewer who sees the town learns of its
/// record, so that the game tells a change of them after a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownFacts {
    /// Its fort level ([`crate::fort_level`]).
    pub fort: FortLevel,
    /// Whether it has a Capitol, a standing hall-4 building.
    pub capitol: bool,
    /// Whether it was built in today ([`Town::built_today`]).
    pub built_today: bool,
}

impl TownFacts {
    /// The facts of `town`, read with `part`.
    fn of(town: &Town, part: &TownRuleset) -> Self {
        Self {
            fort: fort_level(town, part),
            capitol: standing_capitol(town, part).is_some(),
            built_today: town.built_today(),
        }
    }
}

/// Every town's record by [`TownId`] (its [`Town`] and its [`TownStatic`]), shared between forks
/// and copied on its first write, as the store of heroes (ADR-0017 point 1): a fork costs one
/// reference count, a write copies the list of references and the one town, the static parts are
/// shared by every fork. A map without towns has an empty store, which a fork does not count.
/// Nothing sees the sharing; its canonical hash ([`crate::TOWN_STATE_HASH_VERSION`]) folds in each
/// town in `TownId` order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Towns(Option<Arc<Store>>);

/// A store with towns.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Store {
    /// Each town's record, by `TownId`.
    towns: Vec<Arc<Town>>,
    /// Each town's static part, by `TownId`.
    statics: Arc<[TownStatic]>,
    /// The town part's creature indexes ([`crate::TownRuleset::indexes`], at most
    /// [`MAX_CREATURE_INDEXES`]; E09 T91d1): the counts a town uses, the hash's. Not hashed: the
    /// ruleset fixes it.
    indexes: usize,
}

impl Towns {
    /// The store of `towns`, the town of `TownId` `i` at index `i` (the map's towns in object
    /// order, ADR-0028 point 3), each counting the town part's `indexes` creature indexes
    /// ([`crate::TownRuleset::indexes`]; at most [`MAX_CREATURE_INDEXES`]), or `None` if they are
    /// more than [`MAX_TOWNS`].
    pub fn new(towns: Vec<(Town, TownStatic)>, indexes: usize) -> Option<Self> {
        (towns.len() <= MAX_TOWNS).then(|| {
            let (towns, statics): (Vec<_>, Vec<_>) = towns
                .into_iter()
                .map(|(town, part)| (Arc::new(town), part))
                .unzip();
            Self((!towns.is_empty()).then(|| {
                Arc::new(Store {
                    towns,
                    statics: statics.into(),
                    indexes: indexes.min(MAX_CREATURE_INDEXES),
                })
            }))
        })
    }

    /// The store of `towns` and their `statics` by `TownId`, each counting `indexes` creature
    /// indexes (at most [`MAX_CREATURE_INDEXES`]): the records shared as they are (a player's
    /// world, [`crate::TownShown`], E31 T6e3). Empty without a town.
    pub(crate) fn of_parts(
        towns: Vec<Arc<Town>>,
        statics: Arc<[TownStatic]>,
        indexes: usize,
    ) -> Self {
        Self((!towns.is_empty()).then(|| {
            Arc::new(Store {
                towns,
                statics,
                indexes: indexes.min(MAX_CREATURE_INDEXES),
            })
        }))
    }

    /// The towns' records and static parts, by `TownId`.
    pub(crate) fn parts(&self) -> (&[Arc<Town>], &[TownStatic]) {
        match &self.0 {
            Some(store) => (&store.towns, &store.statics),
            None => (&[], &[]),
        }
    }

    /// The town part's creature indexes the store counts ([`Self::new`]'s `indexes`); 0 for a
    /// store without towns.
    pub fn indexes(&self) -> usize {
        self.0.as_ref().map_or(0, |store| store.indexes)
    }

    /// The number of towns.
    pub fn len(&self) -> usize {
        self.parts().0.len()
    }

    /// Whether the store holds no town.
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    /// The record of `town`, if the store holds it.
    pub fn get(&self, town: TownId) -> Option<&Town> {
        self.parts().0.get(town.index()).map(Arc::as_ref)
    }

    /// The static part of `town`, if the store holds it.
    pub fn town_static(&self, town: TownId) -> Option<&TownStatic> {
        self.parts().1.get(town.index())
    }

    /// Whether `town` has a Capitol: a standing hall-4 building (public, E09 increment 1's design
    /// note §12); false for a town the store lacks.
    pub fn capitol(&self, town: TownId, part: &TownRuleset) -> bool {
        self.get(town)
            .and_then(|t| standing_capitol(t, part))
            .is_some()
    }

    /// The public facts of `town` ([`TownFacts`]), if the store holds it.
    pub fn facts(&self, town: TownId, part: &TownRuleset) -> Option<TownFacts> {
        self.get(town).map(|t| TownFacts::of(t, part))
    }

    /// Builds `building` in `town` (E09 design §26, §27): its ever-built set becomes
    /// [`built_with`]'s, and its day's mark is set when `mark` (a build of its owner's) and kept
    /// otherwise (a town event's never sets or clears it); each dwelling it makes ever built gives
    /// its first creatures, the growths read in `core` (TWN-GRO-005, design §46); its public facts
    /// before the build, so that the game tells their change. No test of the hall's: the game
    /// checks the building first (`check_build`, E09 T17b) or builds a town event's without one.
    /// `None` for a town the store lacks or a building outside its faction's record, which changes
    /// nothing (never in play: the game checked both). Copies only the one town (ADR-0028 point
    /// 4).
    // rule: TWN-BLD-004
    // rule: TWN-BLD-005
    // rule: TWN-GRO-005
    pub fn build(
        &mut self,
        town: TownId,
        building: BuildingId,
        part: &TownRuleset,
        core: &Ruleset,
        mark: bool,
    ) -> Option<TownFacts> {
        let (before, built, new, record) = self.get(town).and_then(|t| {
            let record = part.town(t.faction())?;
            let built = built_with(t, part, building)?;
            Some((
                TownFacts::of(t, part),
                built,
                built.difference(t.built()),
                record,
            ))
        })?;
        self.update(town, |t| {
            let rebuilt = t.rebuilt(built, t.built_today() || mark);
            first_creatures(rebuilt, part, record, core, new)
        });
        Some(before)
    }

    /// Starts a day for the towns (E09 design §26, §30: the original's `new_day` towns' loop
    /// 0x4C8067): clears every set day's mark. Only the towns built in the day before are
    /// written; a store without one copies nothing.
    // rule: TWN-BLD-004
    pub fn start_day(&mut self) {
        self.0
            .iter_mut()
            .filter(|store| store.towns.iter().any(|t| t.built_today()))
            .for_each(|store| {
                Arc::make_mut(store)
                    .towns
                    .iter_mut()
                    .filter(|t| t.built_today())
                    .for_each(|t| *t = Arc::new(t.rebuilt(t.built(), false)));
            });
    }

    /// The capture's rule of `town`'s day's mark (E09 design §26, §30; survey construction §3,
    /// `town_change_owner` 0x4C63B8, decision 43): cleared when `clear_mark` (the game's: the old
    /// owner's team has no human and the new owner's has one), otherwise kept, so that a town a
    /// human built in today cannot be built in again today by the human who took it. Since E24 L5
    /// the town goes last among the towns taken ([`Town::taken`], TWN-CAP-004: the original's
    /// `town_change_owner` appends it to the new owner's list). Whether the mark was cleared; a
    /// town the store lacks changes nothing. The Capitol's limit
    /// stays [`Towns::apply_capitol_limit`].
    // rule: TWN-BLD-004, TWN-CAP-004
    pub fn captured(&mut self, town: TownId, clear_mark: bool) -> bool {
        let clear = clear_mark && self.get(town).is_some_and(Town::built_today);
        let last = self.parts().0.iter().map(|t| t.taken()).max();
        let taken = last.unwrap_or_default().saturating_add(1);
        self.update(town, |t| {
            let kept = t.rebuilt(t.built(), t.built_today() && !clear);
            kept.with_taken(taken)
        });
        clear
    }

    /// Sets `town`'s place among the towns taken (a player's world keeps its own list's order,
    /// `h3_game`'s `GameState::world`); nothing for a town the store lacks.
    pub fn set_taken(&mut self, town: TownId, taken: u32) {
        self.update(town, |t| t.with_taken(taken));
    }

    /// Applies the Capitol's limit to `town` at its capture ([`capitol_limit`]; E09 increment 1's
    /// design note §11: the game's, after the adventure's capture), `holds_another` whether the
    /// new owner holds another town with a Capitol (`false` for a neutral one); whether the town
    /// changed. A town the store lacks changes nothing.
    // rule: TWN-CAP-002
    pub fn apply_capitol_limit(
        &mut self,
        town: TownId,
        part: &TownRuleset,
        holds_another: bool,
    ) -> bool {
        let change = self
            .get(town)
            .map(|t| (t.built(), capitol_limit(t, part, holds_another)))
            .filter(|(built, limited)| built != limited);
        change
            .iter()
            .for_each(|&(_, limited)| self.update(town, |t| t.rebuilt(limited, t.built_today())));
        change.is_some()
    }

    /// Sets the creatures available at `index` of `town` to `count`, at most
    /// [`crate::MAX_AVAILABLE`] (E09 design §40: a hire's, increment 3's recruitment); whether
    /// the store holds the town and the index is one of the town part's
    /// ([`Self::new`]'s `indexes`). Copies only the one town; otherwise nothing changes.
    pub fn set_available(&mut self, town: TownId, index: usize, count: u16) -> bool {
        let held = self.get(town).is_some() && index < self.indexes();
        if held {
            self.update(town, |t| t.with_available(index, count));
        }
        held
    }

    /// Sets what `town`'s Portal of Summoning holds (E09 design §40: a hire's and a draw's; none
    /// empties it), its count at most [`crate::MAX_AVAILABLE`]; whether the store holds the town.
    /// Copies only the one town.
    pub fn set_portal(&mut self, town: TownId, portal: Option<Summoned>) -> bool {
        let held = self.get(town).is_some();
        if held {
            self.update(town, |t| t.with_portal(portal));
        }
        held
    }

    /// Starts a week for the towns (E09 design §86; GAM-CAL-002's week): sets every town's Mana
    /// Vortex flag ([`Town::vortex`]). Only the towns whose flag the Vortex cleared are written; a
    /// store without one copies nothing.
    pub fn start_week(&mut self) {
        self.0
            .iter_mut()
            .filter(|store| store.towns.iter().any(|t| !t.vortex()))
            .for_each(|store| {
                Arc::make_mut(store)
                    .towns
                    .iter_mut()
                    .filter(|t| !t.vortex())
                    .for_each(|t| *t = Arc::new(t.with_vortex(true)));
            });
    }

    /// The Mystic Ponds' week (TWN-PND-001; E09 T68b, design §126; the original's `new_day`
    /// 0x4C8111 to 0x4C81D6): every town in `TownId` order, neutral ones too, draws its Pond's week
    /// with [`crate::draw_pond`] from `rng` (a town with a Pond ever built: two draws), every
    /// other town's cleared. Only the towns whose week changes are written; a store without a Pond
    /// copies nothing.
    // rule: TWN-PND-001
    pub fn draw_ponds(&mut self, part: &TownRuleset, rng: &mut Rng) {
        let weeks: Vec<(TownId, Option<PondDraw>)> = self
            .parts()
            .0
            .iter()
            .zip((0..=u16::MAX).map(TownId::new))
            .filter_map(|(record, town)| {
                let pond = crate::draw_pond(record, part, rng);
                (pond != record.pond()).then_some((town, pond))
            })
            .collect();
        for (town, pond) in weeks {
            self.update(town, |t| t.with_pond(pond));
        }
    }

    /// Names every unnamed town at the game's build (TWN-NAM-001; E09 design §162): in `TownId`
    /// order, each town whose name is [`TownName::None`] draws its place in a record's list from
    /// `rng` ([`crate::TownName`]'s draw: its faction's list, another's once it is used up, every
    /// list again once all are), the setup stream's last draws, after the Grail's place. A town the
    /// map names keeps it and draws nothing; a part without lists draws nothing. The static parts
    /// are rebuilt, before any fork.
    // rule: TWN-NAM-001
    pub fn draw_names(&mut self, part: &TownRuleset, rng: &mut Rng) {
        let Some(store) = self.0.as_mut() else {
            return;
        };
        let store = Arc::make_mut(store);
        let mut lists = NameDraw::new(part);
        let statics: Vec<TownStatic> = store
            .towns
            .iter()
            .zip(store.statics.iter())
            .map(|(town, town_static)| {
                let mut named = town_static.clone();
                if named.name == TownName::None {
                    named.name = lists.draw(town.faction(), rng);
                }
                named
            })
            .collect();
        store.statics = statics.into();
    }

    /// Clears `town`'s Mana Vortex flag (E09 design §86, §93: a hero's spell points doubled there
    /// this week); whether it was set. A town the store lacks or whose flag is clear changes
    /// nothing; otherwise copies only the one town.
    pub fn take_vortex(&mut self, town: TownId) -> bool {
        let set = self.get(town).is_some_and(Town::vortex);
        if set {
            self.update(town, |t| t.with_vortex(false));
        }
        set
    }

    /// Writes `record` as `town`'s (E09 design §40: the result of a rule over the town's own
    /// record, a week's, a month's, a garrison week's, the Portal's draw, increment 3's §42 to
    /// §46); whether the store holds the town. Copies only the one town; a town the store lacks
    /// changes nothing.
    pub fn write(&mut self, town: TownId, record: Town) -> bool {
        let held = self.get(town).is_some();
        if held {
            self.update(town, |_| record.clone());
        }
        held
    }

    /// Writes `town`'s record as `change` makes it of the old one (only the rules write it,
    /// design note §4): the first write of a fork copies the list of references, then the one town
    /// gets a new record; every other town and the static parts stay shared. A town the store
    /// lacks changes nothing (and copies nothing).
    pub(crate) fn update(&mut self, town: TownId, change: impl Fn(&Town) -> Town) {
        let at = town.index();
        self.0
            .iter_mut()
            .filter(|store| at < store.towns.len())
            .flat_map(|store| Arc::make_mut(store).towns.get_mut(at))
            .for_each(|slot| *slot = Arc::new(change(slot)));
    }
}

impl CanonicalHash for Towns {
    /// Encoding v7 (E24 L5; v6 E09 T88; v5 E09 T68b; v4 E09 T47a2; v3 E09 T25a; v2 E09 T17a; v1 E09 T6a, the first):
    /// version; the number of towns; each town in `TownId` order: its faction's handle, the bits
    /// of its ever-built and forbidden sets, its day's mark (v2), its available counts (the town
    /// part's indexes, SoD's fourteen; E09 T91d1: the first [`Self::indexes`] of its counts) and
    /// its Portal (0 empty, else 1, the creature's handle and the count; v3), its guild's thirty
    /// slots by level then slot (each 0 empty, else 1 and the spell's handle) and its Mana Vortex's
    /// flag (v4), its Mystic Pond's week (0 none, else 1, the resource's handle and the amount;
    /// v5), its place among the towns taken (v7); then each town's static part in `TownId` order: its name (0 for none, 1 and the map's
    /// text, 2 and the list's faction handle and index; v6), its events (length, then each: `hash_event`), its Aurora set's sixteen bytes (its
    /// bits, little-endian; v4).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u32(TOWN_STATE_HASH_VERSION);
        let (towns, statics) = self.parts();
        let indexes = self.indexes();
        h.write_len(towns.len());
        for town in towns {
            town.faction().hash_into(h);
            h.write_u64(town.built().bits());
            h.write_u64(town.forbidden().bits());
            h.write_bool(town.built_today());
            let counts = town.counts().iter().take(indexes);
            counts.for_each(|&n| h.write_u16(n));
            match town.portal() {
                None => h.write_u8(0),
                Some(p) => {
                    h.write_u8(1);
                    p.creature.hash_into(h);
                    h.write_u16(p.count);
                }
            }
            for slot in town.guild().all() {
                match slot {
                    None => h.write_u8(0),
                    Some(spell) => {
                        h.write_u8(1);
                        spell.hash_into(h);
                    }
                }
            }
            h.write_bool(town.vortex());
            match town.pond() {
                None => h.write_u8(0),
                Some(pond) => {
                    h.write_u8(1);
                    pond.resource.hash_into(h);
                    h.write_u8(pond.amount);
                }
            }
            h.write_u32(town.taken());
        }
        for part in statics {
            match &part.name {
                TownName::None => h.write_u8(0),
                TownName::Map(name) => {
                    h.write_u8(1);
                    name.as_str().hash_into(h);
                }
                TownName::Listed { record, index } => {
                    h.write_u8(2);
                    record.hash_into(h);
                    h.write_u8(*index);
                }
            }
            h.write_len(part.events.len());
            for event in &part.events {
                hash_event(event, h);
            }
            h.write_bytes(&part.aurora.bits().to_le_bytes());
        }
    }
}

/// A town event in the hash: its players (length, then each id), whether it fires for a human
/// and for a computer player, its first day, its interval, its resources (length, then each
/// handle and amount), its buildings' bits, its creature counts by line (the part's lines, no
/// length: SoD's seven, E09 T91d2b).
fn hash_event(event: &TownEvent, h: &mut StateHasher) {
    h.write_len(event.players.len());
    for player in &event.players {
        h.write_u8(player.raw());
    }
    h.write_bool(event.human);
    h.write_bool(event.computer);
    h.write_u16(event.first_day);
    h.write_u16(event.interval);
    h.write_len(event.resources.len());
    for &(resource, amount) in &event.resources {
        resource.hash_into(h);
        h.write_i32(amount);
    }
    h.write_u64(event.buildings.bits());
    for &count in &event.creatures {
        h.write_u16(count);
    }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use std::vec;
    use std::vec::Vec;

    use h3_content::{FactionId, ResourceId, SpellId};
    use h3_contracts::{Moat, PlayerId};
    use h3_kernel::hash::hash_of;

    use super::*;
    use crate::building::{BuildingId, BuildingSet};
    use crate::fixture::{
        CAPITOL, CASTLE, CITADEL, CITY_HALL, DWELLING_1, DWELLING_2, FORT, GOLD, KEEP, MYSTIC_POND,
        ORE, SILO, TAVERN, TOWN_HALL, UPG_DWELLING_1, VILLAGE_HALL, WILD, WOOD, core, part,
        part_with_keep, town, town_of,
    };
    use crate::guild::{GuildSlots, SpellSet};
    use crate::{MAX_AVAILABLE, MAX_GUILD_SLOTS};
    use crate::{daily_income, has_tavern, siege};

    fn set(indices: &[usize]) -> BuildingSet {
        indices.iter().fold(BuildingSet::EMPTY, |set, &i| {
            set.with(BuildingId::from_index(i).unwrap())
        })
    }

    fn event() -> TownEvent {
        TownEvent {
            players: vec![PlayerId::new(0), PlayerId::new(3)],
            human: true,
            computer: false,
            first_day: 3,
            interval: 7,
            resources: vec![
                (ResourceId::from_raw(6), 500),
                (ResourceId::from_raw(0), -5),
            ],
            buildings: set(&[4]),
            creatures: vec![10, 0, 0, 0, 0, 0, 2],
        }
    }

    /// What a store is made of.
    type Parts = Vec<(Town, TownStatic)>;

    /// SoD's part's creature indexes (seven lines of two steps): the pinned hash's fourteen counts
    /// a town.
    const SOD: usize = 14;

    #[test]
    fn a_store_counts_its_part_s_indexes_and_hashes_those_counts_alone() {
        // E09 T91d1: the store keeps the part's indexes (at most the capacity; none without
        // towns), writes and hashes each town's first that many counts.
        assert_eq!(Towns::new(towns(), SOD).unwrap().indexes(), SOD);
        assert_eq!(
            Towns::new(towns(), MAX_CREATURE_INDEXES + 1)
                .unwrap()
                .indexes(),
            MAX_CREATURE_INDEXES
        );
        assert_eq!(Towns::new(Vec::new(), SOD).unwrap().indexes(), 0);
        let hash = |at: usize, count: u16, indexes: usize| {
            let mut parts = towns();
            parts[1].0 = parts[1].0.with_available(at, count);
            hash_of(&Towns::new(parts, indexes).unwrap())
        };
        // A count from the indexes moves nothing; the last one does.
        assert_eq!(hash(SOD, 5, SOD), hash(SOD, 0, SOD));
        assert_eq!(hash(MAX_CREATURE_INDEXES - 1, 5, SOD), hash(0, 0, SOD));
        assert_ne!(hash(SOD - 1, 5, SOD), hash(0, 0, SOD));
        assert_ne!(hash(SOD, 5, SOD + 1), hash(SOD, 0, SOD + 1));
        // Each count is written: a part of fewer indexes hashes fewer.
        assert_ne!(hash(0, 0, SOD - 1), hash(0, 0, SOD));
        // A write within the indexes, none from them.
        let mut store = Towns::new(towns(), 2).unwrap();
        assert!(store.set_available(TownId::new(1), 1, 3));
        assert!(!store.set_available(TownId::new(1), 2, 3));
        let town = store.get(TownId::new(1)).unwrap();
        assert_eq!((town.available(1), town.available(2)), (3, 0));
    }

    /// Two towns: a named one with an event, an unnamed one without.
    fn towns() -> Parts {
        vec![
            (
                Town::new(FactionId::from_raw(0), set(&[0, 1, 4]), set(&[9])),
                TownStatic {
                    name: TownName::Map("Tirlan".into()),
                    events: vec![event()],
                    aurora: SpellSet::of(&[SpellId::from_raw(3), SpellId::from_raw(69)]),
                },
            ),
            (
                Town::new(FactionId::from_raw(8), set(&[0]), BuildingSet::EMPTY),
                TownStatic::default(),
            ),
        ]
    }

    #[test]
    fn a_store_holds_its_towns_by_id() {
        let store = Towns::new(towns(), SOD).unwrap();
        assert_eq!((store.len(), store.is_empty()), (2, false));
        let second = TownId::new(1);
        assert_eq!(
            store.get(second).map(Town::faction),
            Some(FactionId::from_raw(8))
        );
        assert_eq!(store.town_static(TownId::new(0)).unwrap().events, [event()]);
        assert_eq!(store.town_static(second), Some(&TownStatic::default()));
        assert!(store.get(TownId::new(2)).is_none() && store.town_static(TownId::new(2)).is_none());
    }

    #[test]
    fn a_map_without_towns_has_the_empty_store() {
        let store = Towns::new(Vec::new(), SOD).unwrap();
        assert_eq!(store, Towns::default());
        assert_eq!((store.len(), store.is_empty()), (0, true));
        assert!(store.get(TownId::new(0)).is_none() && store.town_static(TownId::new(0)).is_none());
        let too_many = vec![towns().remove(1); MAX_TOWNS + 1];
        assert!(Towns::new(too_many, SOD).is_none());
    }

    #[test]
    fn the_ponds_week_draws_for_every_pond_town_and_clears_the_others() {
        // covers: TWN-PND-001
        let part = part_with_keep(|keep| keep.buildings[MYSTIC_POND].roles.pond = true);
        let built = |at: usize| town(&[at]);
        let (pond_town, hall) = (MYSTIC_POND, VILLAGE_HALL);
        // A Pond town, a town without one, a town whose old week the store clears.
        let stale = built(hall).with_pond(Some(pond(0, 3)));
        let parts = [built(pond_town), built(hall), stale]
            .map(|town| (town, TownStatic::default()))
            .to_vec();
        let mut store = Towns::new(parts, SOD).unwrap();
        let (mut rng, mut expected) = (Rng::from_seed(9), Rng::from_seed(9));
        store.draw_ponds(&part, &mut rng);
        let first = crate::draw_pond(&built(pond_town), &part, &mut expected);
        assert!(first.is_some());
        assert_eq!(rng, expected, "the Pond town's two draws alone");
        let weeks = [0, 1, 2].map(|i| store.get(TownId::new(i)).and_then(Town::pond));
        assert_eq!(weeks, [first, None, None]);
        // A store without a Pond's week to change copies nothing.
        let quiet = Towns::new(vec![(built(hall), TownStatic::default())], SOD).unwrap();
        let mut week = quiet.clone();
        week.draw_ponds(&part, &mut rng);
        assert!(matches!((&quiet.0, &week.0), (Some(a), Some(b)) if Arc::ptr_eq(a, b)));
        assert_eq!(rng, expected, "nothing drawn");
    }

    #[test]
    fn a_fork_shares_the_store() {
        let store = Towns::new(towns(), SOD).unwrap();
        let fork = store.clone();
        assert!(matches!((&store.0, &fork.0), (Some(a), Some(b)) if Arc::ptr_eq(a, b)));
        assert_eq!(fork, store);
    }

    #[test]
    fn the_hash_covers_every_town_and_static_part() {
        let base = hash_of(&Towns::new(towns(), SOD).unwrap());
        // A listed name by its record's faction and its index (v6).
        let listed = |record: u16, index: u8| {
            let mut parts = towns();
            parts[1].1.name = TownName::Listed {
                record: FactionId::from_raw(record),
                index,
            };
            hash_of(&Towns::new(parts, SOD).unwrap())
        };
        assert_ne!(listed(0, 0), listed(0, 1));
        assert_ne!(listed(0, 0), listed(1, 0));
        assert_ne!(listed(0, 0), base);
        // Pinned: a change of the encoding bumps `TOWN_STATE_HASH_VERSION` and this value.
        assert_eq!(base, 0x3BC8_8451_FDF3_D6E9);
        assert_eq!(
            hash_of(&Towns::default()),
            hash_of(&Towns::new(Vec::new(), SOD).unwrap())
        );
        let changed: [fn(&mut Parts); 30] = [
            // The place among the towns taken (v7).
            |t| t[1].0 = t[1].0.with_taken(1),
            // The Mystic Pond's week (v5).
            |t| t[0].0 = t[0].0.with_pond(Some(pond(0, 1))),
            // The guild's slots, the Vortex's flag and the Aurora set (v4).
            |t| t[1].0 = t[1].0.with_guild(guild(&[(0, 0, 3)])),
            |t| t[0].0 = t[0].0.with_guild(guild(&[(4, 1, 69)])),
            |t| t[1].0 = t[1].0.with_guild(guild(&[(0, MAX_GUILD_SLOTS - 1, 0)])),
            |t| t[1].0 = t[1].0.with_vortex(false),
            |t| t[0].1.aurora = SpellSet::of(&[spell(3)]),
            |t| t[1].1.aurora = SpellSet::of(&[spell(127)]),
            |t| t[0].1.aurora = SpellSet::EMPTY,
            |t| t[1].0 = Town::new(FactionId::from_raw(7), set(&[0]), BuildingSet::EMPTY),
            |t| t[1].0 = t[1].0.rebuilt(set(&[0]), true),
            // The counts and the Portal (v3).
            |t| t[1].0 = t[1].0.with_available(13, 1),
            |t| t[0].0 = t[0].0.with_available(0, 2),
            |t| t[1].0 = t[1].0.with_portal(Some(imp(4, 1))),
            |t| t[1].0 = Town::new(FactionId::from_raw(8), set(&[0, 1]), BuildingSet::EMPTY),
            |t| t[1].0 = Town::new(FactionId::from_raw(8), set(&[0]), set(&[2])),
            |t| t[1].1.name = TownName::Map("Tirlan".into()),
            |t| t[0].1.name = TownName::Map("Tirlan2".into()),
            |t| t[0].1.name = TownName::None,
            // The listed name (v6): its place, the record's faction and the index.
            |t| {
                t[0].1.name = TownName::Listed {
                    record: FactionId::from_raw(0),
                    index: 0,
                }
            },
            |t| {
                t[1].1.name = TownName::Listed {
                    record: FactionId::from_raw(0),
                    index: 0,
                }
            },
            |t| t[0].1.events.clear(),
            |t| t[0].1.events[0].players.truncate(1),
            |t| t[0].1.events[0].human = false,
            |t| t[0].1.events[0].computer = true,
            |t| t[0].1.events[0].first_day = 4,
            |t| t[0].1.events[0].interval = 0,
            |t| t[0].1.events[0].resources[1].1 = -6,
            |t| t[0].1.events[0].buildings = BuildingSet::EMPTY,
            |t| t[0].1.events[0].creatures[6] = 3,
        ];
        for (i, change) in changed.iter().enumerate() {
            let mut towns = towns();
            change(&mut towns);
            assert_ne!(
                hash_of(&Towns::new(towns, SOD).unwrap()),
                base,
                "change {i}"
            );
        }
        let mut one = towns();
        one.pop();
        assert_ne!(hash_of(&Towns::new(one, SOD).unwrap()), base);
        // The Portal's creature and count each.
        let with = |portal| {
            let mut t = towns();
            t[1].0 = t[1].0.with_portal(portal);
            hash_of(&Towns::new(t, SOD).unwrap())
        };
        let portals = [None, Some(imp(4, 1)), Some(imp(4, 2)), Some(imp(5, 1))].map(with);
        for (i, a) in portals.iter().enumerate() {
            assert!(portals[i + 1..].iter().all(|b| b != a), "portal {i}");
        }
        // The Pond's resource and amount each.
        let with = |week| {
            let mut t = towns();
            t[1].0 = t[1].0.with_pond(week);
            hash_of(&Towns::new(t, SOD).unwrap())
        };
        let weeks = [None, Some(pond(0, 1)), Some(pond(0, 2)), Some(pond(1, 1))].map(with);
        for (i, a) in weeks.iter().enumerate() {
            assert!(weeks[i + 1..].iter().all(|b| b != a), "pond {i}");
        }
    }

    /// A Mystic Pond's week of `amount` of the resource of handle `raw`.
    const fn pond(raw: u16, amount: u8) -> PondDraw {
        PondDraw {
            resource: ResourceId::from_raw(raw),
            amount,
        }
    }

    /// The handle `raw`'s spell.
    const fn spell(raw: u16) -> SpellId {
        SpellId::from_raw(raw)
    }

    /// Guild slots holding each `(level index, slot, spell handle)`.
    fn guild(slots: &[(usize, usize, u16)]) -> GuildSlots {
        slots
            .iter()
            .fold(GuildSlots::EMPTY, |guild, &(index, slot, raw)| {
                guild.with(index, slot, spell(raw))
            })
    }

    #[test]
    fn a_town_keeps_its_guild_and_flag_and_the_static_part_its_aurora_set() {
        let store = Towns::new(towns(), SOD).unwrap();
        let first = TownId::new(0);
        // From the build: every slot empty, the flag set; the slots as the build writes them.
        let town = store.get(first).unwrap();
        assert!(town.guild().all().all(|slot| slot.is_none()) && town.vortex());
        let drawn = town.with_guild(guild(&[(0, 0, 3), (0, 1, 5), (4, 0, 69)]));
        assert_eq!(
            (drawn.guild().slot(1, 1), drawn.guild().slot(5, 0)),
            (Some(spell(5)), Some(spell(69)))
        );
        assert_eq!(drawn.guild().all().flatten().count(), 3);
        assert_eq!(drawn.guild().all().count(), 5 * MAX_GUILD_SLOTS);
        assert_eq!(
            store
                .town_static(first)
                .unwrap()
                .aurora
                .iter()
                .collect::<Vec<_>>(),
            [spell(3), spell(69)]
        );
    }

    #[test]
    fn the_vortex_clears_one_town_of_a_fork_and_the_week_sets_every_flag() {
        let store = keep_towns();
        let mut fork = store.clone();
        let second = TownId::new(1);
        // The Vortex clears the flag once, writing the one town; again, or a town the store
        // lacks, nothing.
        assert!(fork.take_vortex(second));
        assert!(!fork.get(second).unwrap().vortex() && store.get(second).unwrap().vortex());
        let (old, new) = stores(&store, &fork);
        assert!(!Arc::ptr_eq(old, new) && Arc::ptr_eq(&old.statics, &new.statics));
        assert!(Arc::ptr_eq(&old.towns[0], &new.towns[0]));
        assert!(Arc::ptr_eq(&old.towns[2], &new.towns[2]));
        assert_ne!(hash_of(&fork), hash_of(&store));
        assert!(!fork.take_vortex(second) && !fork.take_vortex(TownId::new(3)));
        // The week sets every cleared flag, writing only those towns.
        assert!(fork.take_vortex(TownId::new(2)));
        let before = Arc::clone(&stores(&fork, &fork).0.towns[0]);
        fork.start_week();
        assert_eq!(fork, store);
        assert!(Arc::ptr_eq(&stores(&fork, &fork).0.towns[0], &before));
        // With every flag set, or no town, the week copies nothing.
        let mut again = store.clone();
        again.start_week();
        assert!(Arc::ptr_eq(
            stores(&store, &again).0,
            stores(&store, &again).1
        ));
        let mut empty = Towns::default();
        empty.start_week();
        assert!(!empty.take_vortex(second));
        assert_eq!(empty, Towns::default());
    }

    /// The Portal holding `count` of the creature of handle `raw`.
    const fn imp(raw: u16, count: u16) -> Summoned {
        Summoned {
            creature: h3_content::CreatureTypeId::from_raw(raw),
            count,
        }
    }

    const HALLS: [usize; 4] = [VILLAGE_HALL, TOWN_HALL, CITY_HALL, CAPITOL];

    /// Three Keep towns: two with a Capitol (the second named, a Fort forbidden), one with the
    /// Village Hall.
    fn keep_towns() -> Towns {
        let named = TownStatic {
            name: TownName::Map("Tirlan".into()),
            ..TownStatic::default()
        };
        Towns::new(
            vec![
                (town(&HALLS), TownStatic::default()),
                (Town::new(KEEP, set(&HALLS), set(&[FORT])), named),
                (town(&[VILLAGE_HALL]), TownStatic::default()),
            ],
            SOD,
        )
        .unwrap()
    }

    /// The two stores' lists, which both hold towns.
    fn stores<'a>(a: &'a Towns, b: &'a Towns) -> (&'a Arc<Store>, &'a Arc<Store>) {
        (a.0.as_ref().unwrap(), b.0.as_ref().unwrap())
    }

    #[test]
    fn a_capitol_is_a_standing_hall_4_building() {
        let part = part();
        let store = Towns::new(
            vec![
                (town(&HALLS), TownStatic::default()),
                (town(&HALLS[..3]), TownStatic::default()),
                (town_of(WILD, &HALLS), TownStatic::default()),
            ],
            SOD,
        )
        .unwrap();
        let capitol = |i: u16| store.capitol(TownId::new(i), &part);
        assert_eq!(
            [capitol(0), capitol(1), capitol(2), capitol(3)],
            [true, false, false, false]
        );
    }

    #[test]
    fn the_capitol_s_limit_writes_one_town_of_a_fork() {
        // covers: TWN-CAP-002
        let part = part();
        let store = keep_towns();
        let mut fork = store.clone();
        let second = TownId::new(1);
        assert!(fork.apply_capitol_limit(second, &part, true));
        // The fork's town is demoted (faction and forbidden set kept); the old store keeps its.
        let demoted = Town::new(KEEP, set(&HALLS[..3]), set(&[FORT]));
        assert_eq!(fork.get(second), Some(&demoted));
        assert_eq!(store.get(second).map(Town::built), Some(set(&HALLS)));
        assert!(store.capitol(second, &part) && !fork.capitol(second, &part));
        // The list is copied; the other towns and the static parts are still shared.
        let (old, new) = stores(&store, &fork);
        assert!(!Arc::ptr_eq(old, new) && Arc::ptr_eq(&old.statics, &new.statics));
        assert!(Arc::ptr_eq(&old.towns[0], &new.towns[0]));
        assert!(Arc::ptr_eq(&old.towns[2], &new.towns[2]));
        assert!(!Arc::ptr_eq(&old.towns[1], &new.towns[1]));
        assert_ne!(hash_of(&fork), hash_of(&store));
        // A later write of the same fork copies no list again.
        let list = Arc::as_ptr(stores(&fork, &fork).0);
        assert!(fork.apply_capitol_limit(TownId::new(0), &part, true));
        assert_eq!(Arc::as_ptr(stores(&fork, &fork).0), list);
    }

    #[test]
    fn a_limit_without_a_change_writes_nothing() {
        let part = part();
        let store = keep_towns();
        let mut fork = store.clone();
        // No other Capitol held (or a neutral captor), no Capitol, no such town.
        assert!(!fork.apply_capitol_limit(TownId::new(0), &part, false));
        assert!(!fork.apply_capitol_limit(TownId::new(2), &part, true));
        assert!(!fork.apply_capitol_limit(TownId::new(3), &part, true));
        fork.update(TownId::new(3), Town::clone);
        let (old, new) = stores(&store, &fork);
        assert!(Arc::ptr_eq(old, new));
        let mut empty = Towns::default();
        assert!(!empty.apply_capitol_limit(TownId::new(0), &part, true));
        empty.update(TownId::new(0), Town::clone);
        assert_eq!(empty, Towns::default());
    }

    fn id(index: usize) -> BuildingId {
        BuildingId::from_index(index).unwrap()
    }

    const fn facts(fort: FortLevel, capitol: bool, built_today: bool) -> TownFacts {
        TownFacts {
            fort,
            capitol,
            built_today,
        }
    }

    #[test]
    fn a_build_writes_one_town_of_a_fork_and_sets_its_mark() {
        // covers: TWN-BLD-004
        // covers: TWN-BLD-005
        let part = part();
        let store = keep_towns();
        let mut fork = store.clone();
        let third = TownId::new(2);
        // The facts before the build; after it, its ever-built set and its mark.
        let before = fork.build(third, id(TOWN_HALL), &part, &core(), true);
        assert_eq!(before, Some(facts(FortLevel::None, false, false)));
        assert_eq!(
            fork.get(third),
            Some(&town(&[VILLAGE_HALL]).rebuilt(set(&[VILLAGE_HALL, TOWN_HALL]), true))
        );
        assert_eq!(
            fork.facts(third, &part),
            Some(facts(FortLevel::None, false, true))
        );
        // The old store keeps its town; the list is copied, the other towns and the static parts
        // are still shared.
        assert_eq!(store.get(third), Some(&town(&[VILLAGE_HALL])));
        let (old, new) = stores(&store, &fork);
        assert!(!Arc::ptr_eq(old, new) && Arc::ptr_eq(&old.statics, &new.statics));
        assert!(Arc::ptr_eq(&old.towns[0], &new.towns[0]));
        assert!(Arc::ptr_eq(&old.towns[1], &new.towns[1]));
        assert!(!Arc::ptr_eq(&old.towns[2], &new.towns[2]));
        assert_ne!(hash_of(&fork), hash_of(&store));
        // A later build of the same fork copies no list again.
        let list = Arc::as_ptr(stores(&fork, &fork).0);
        let first = fork.build(TownId::new(0), id(FORT), &part, &core(), true);
        assert_eq!(first, Some(facts(FortLevel::None, true, false)));
        assert_eq!(Arc::as_ptr(stores(&fork, &fork).0), list);
    }

    #[test]
    fn a_town_event_s_build_keeps_the_mark_and_tests_nothing() {
        // covers: TWN-BLD-004
        let part = part();
        let mut towns = keep_towns();
        let first = TownId::new(0);
        // Unmarked, an event's build leaves the mark clear (the day's build free).
        let before = towns.build(first, id(FORT), &part, &core(), false);
        assert_eq!(before, Some(facts(FortLevel::None, true, false)));
        assert_eq!(towns.get(first).map(Town::built_today), Some(false));
        // Marked by the owner's build, an event's build keeps it set.
        towns.build(first, id(CITADEL), &part, &core(), true);
        let before = towns.build(first, id(CASTLE), &part, &core(), false);
        assert_eq!(before, Some(facts(FortLevel::Citadel, true, true)));
        assert_eq!(
            towns.facts(first, &part),
            Some(facts(FortLevel::Castle, true, true))
        );
        // The store tests nothing: the second town's forbidden Fort is built.
        let second = TownId::new(1);
        towns.build(second, id(FORT), &part, &core(), false);
        let built = towns
            .get(second)
            .map(|t| (t.built().contains(id(FORT)), t.forbidden()));
        assert_eq!(built, Some((true, set(&[FORT]))));
    }

    // covers: TWN-GRO-005
    #[test]
    fn a_built_dwelling_gives_its_first_creatures_in_the_store() {
        let (part, core) = (part(), core());
        let built = vec![(town(&[VILLAGE_HALL, FORT]), TownStatic::default())];
        let mut towns = Towns::new(built, part.indexes()).unwrap();
        let at = TownId::new(0);
        // The part's indexes (E09 T91d1): line 1's base and its step 1, line 2's base.
        let upgrade = part.index_of(1, 1).unwrap();
        let counts = |towns: &Towns| {
            let t = towns.get(at).unwrap();
            (t.available(0), t.available(upgrade), t.available(1))
        };
        // A command's build and an event's give them alike; a building without a dwelling none.
        towns.build(at, id(DWELLING_1), &part, &core, true);
        assert_eq!(counts(&towns), (14, 0, 0));
        towns.build(at, id(TAVERN), &part, &core, false);
        towns.build(at, id(DWELLING_2), &part, &core, false);
        assert_eq!(counts(&towns), (14, 0, 9));
        // The upgraded dwelling takes the base's count; the Portal and the mark are kept.
        towns.set_portal(at, Some(imp(4, 3)));
        towns.set_available(at, 0, 20);
        towns.build(at, id(UPG_DWELLING_1), &part, &core, false);
        assert_eq!(counts(&towns), (0, 20, 9));
        let town = towns.get(at).unwrap();
        assert_eq!((town.portal(), town.built_today()), (Some(imp(4, 3)), true));
        // Building an ever-built dwelling again gives nothing new.
        towns.build(at, id(DWELLING_2), &part, &core, false);
        assert_eq!(counts(&towns), (0, 20, 9));
    }

    #[test]
    fn the_counts_the_portal_and_a_record_are_written_to_one_town() {
        let store = keep_towns();
        let mut fork = store.clone();
        let (first, third) = (TownId::new(0), TownId::new(2));
        assert!(fork.set_available(third, 13, 40_000));
        assert_eq!(
            fork.get(third).map(|t| t.available(13)),
            Some(MAX_AVAILABLE)
        );
        assert!(fork.set_portal(third, Some(imp(4, 6))));
        assert_eq!(fork.get(third).and_then(Town::portal), Some(imp(4, 6)));
        // Only the one town is copied; the old store keeps its own.
        let (old, new) = stores(&store, &fork);
        assert!(
            Arc::ptr_eq(&old.towns[0], &new.towns[0]) && !Arc::ptr_eq(&old.towns[2], &new.towns[2])
        );
        assert_eq!(store.get(third), Some(&town(&[VILLAGE_HALL])));
        // A whole record, a rule's result, replaces the town's.
        let record = town(&HALLS).with_available(0, 5);
        assert!(fork.write(first, record.clone()));
        assert_eq!(fork.get(first), Some(&record));
        // An index from the store's indexes, a town the store lacks, a store without towns:
        // nothing.
        let before = fork.clone();
        assert!(!fork.set_available(first, SOD, 1));
        assert!(!fork.set_available(TownId::new(3), 0, 1));
        assert!(!fork.set_portal(TownId::new(3), None));
        assert!(!fork.write(TownId::new(3), record.clone()));
        assert_eq!(fork, before);
        let (old, new) = stores(&before, &fork);
        assert!(Arc::ptr_eq(old, new));
        let mut empty = Towns::default();
        assert!(!empty.set_available(first, 0, 1) && !empty.set_portal(first, None));
        assert!(!empty.write(first, record));
        assert_eq!(empty, Towns::default());
    }

    #[test]
    fn a_build_outside_the_store_or_the_record_changes_nothing() {
        let part = part();
        let store = keep_towns();
        let mut fork = store.clone();
        // A town the store lacks; a building the Keep's record lacks.
        assert_eq!(
            fork.build(TownId::new(3), id(FORT), &part, &core(), true),
            None
        );
        assert_eq!(
            fork.build(TownId::new(0), id(40), &part, &core(), true),
            None
        );
        let (old, new) = stores(&store, &fork);
        assert!(Arc::ptr_eq(old, new));
        assert_eq!(fork.facts(TownId::new(3), &part), None);
        // A faction without a record; a store without towns.
        let mut wild = Towns::new(vec![(town_of(WILD, &[]), TownStatic::default())], SOD).unwrap();
        assert_eq!(
            wild.build(TownId::new(0), id(0), &part, &core(), true),
            None
        );
        let mut empty = Towns::default();
        assert_eq!(
            empty.build(TownId::new(0), id(0), &part, &core(), true),
            None
        );
        assert_eq!(empty, Towns::default());
    }

    #[test]
    fn a_day_s_start_clears_the_marks_of_the_towns_built_in() {
        // covers: TWN-BLD-004
        let part = part();
        let mut towns = keep_towns();
        towns.build(TownId::new(0), id(FORT), &part, &core(), true);
        towns.build(TownId::new(2), id(TOWN_HALL), &part, &core(), true);
        let store = towns.clone();
        towns.start_day();
        assert!((0..3).all(|i| towns.get(TownId::new(i)).is_some_and(|t| !t.built_today())));
        // Only the marked towns are written; their buildings are kept.
        let (old, new) = stores(&store, &towns);
        assert!(Arc::ptr_eq(&old.towns[1], &new.towns[1]));
        assert!(!Arc::ptr_eq(&old.towns[0], &new.towns[0]));
        assert!(!Arc::ptr_eq(&old.towns[2], &new.towns[2]));
        let built = |towns: &Towns| towns.get(TownId::new(2)).map(Town::built);
        assert_eq!(built(&towns), built(&store));
        // A day without a marked town copies nothing, nor does a store without towns.
        let unmarked = towns.clone();
        towns.start_day();
        let (old, new) = stores(&unmarked, &towns);
        assert!(Arc::ptr_eq(old, new));
        let mut empty = Towns::default();
        empty.start_day();
        assert_eq!(empty, Towns::default());
    }

    #[test]
    fn a_capture_clears_the_mark_only_when_told() {
        // covers: TWN-BLD-004
        let part = part();
        let mut towns = keep_towns();
        let first = TownId::new(0);
        towns.build(first, id(FORT), &part, &core(), true);
        let store = towns.clone();
        // Kept (a human's town taken by a human): the town's place among those taken alone.
        assert!(!towns.captured(first, false));
        assert_eq!(
            towns.get(first).map(|town| town.with_taken(0)),
            store.get(first).cloned()
        );
        assert_eq!(towns.get(first).map(Town::built_today), Some(true));
        // The Capitol's limit keeps the mark too.
        assert!(towns.apply_capitol_limit(first, &part, true));
        assert_eq!(
            towns.facts(first, &part),
            Some(facts(FortLevel::Fort, false, true))
        );
        // Cleared: only the mark changes.
        let built = towns.get(first).map(Town::built);
        assert!(towns.captured(first, true));
        assert_eq!(towns.get(first).map(Town::built_today), Some(false));
        assert_eq!(towns.get(first).map(Town::built), built);
        // A town without a mark, or one the store lacks, changes nothing.
        assert!(!towns.captured(first, true));
        assert!(!towns.captured(TownId::new(1), true));
        assert!(!towns.captured(TownId::new(3), true));
    }

    #[test]
    fn increment_1_s_reads_follow_a_build_at_once() {
        // covers: TWN-BLD-005
        let part = part();
        let at = TownId::new(0);
        let mut towns =
            Towns::new(vec![(town(&[VILLAGE_HALL]), TownStatic::default())], SOD).unwrap();
        let read = |towns: &Towns| towns.get(at).cloned().unwrap();
        // A Town Hall: the day's gold.
        assert_eq!(daily_income(&read(&towns), &part), [(GOLD, 500)]);
        towns.build(at, id(TOWN_HALL), &part, &core(), true);
        assert_eq!(daily_income(&read(&towns), &part), [(GOLD, 1000)]);
        // A Citadel: the Fort with it, the record's moat in the siege.
        assert_eq!(siege(&read(&towns), &part).moat, Moat::Absent);
        towns.build(at, id(CITADEL), &part, &core(), true);
        let walls = siege(&read(&towns), &part);
        assert_eq!(
            (walls.fort, walls.moat),
            (FortLevel::Citadel, Moat::Damaging)
        );
        // A Tavern: its owner's view level of the other towns (TWN-VEW-002).
        assert!(!has_tavern(&read(&towns), &part));
        towns.build(at, id(TAVERN), &part, &core(), true);
        assert!(has_tavern(&read(&towns), &part));
        // A silo: its resources beside the hall's gold.
        towns.build(at, id(SILO), &part, &core(), true);
        let paid = [(WOOD, 1), (ORE, 1), (GOLD, 1000)];
        assert_eq!(daily_income(&read(&towns), &part), paid);
        // The Capitol: public at once, the City Hall with it.
        assert!(!towns.capitol(at, &part));
        towns.build(at, id(CAPITOL), &part, &core(), true);
        assert!(towns.capitol(at, &part));
        assert_eq!(daily_income(&read(&towns), &part)[2], (GOLD, 4000));
    }
}
