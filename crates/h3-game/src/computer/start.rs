//! The turn's start records (E31 T2d; survey §1.5, §1.6, §2.5): what `ai_turn_start` 0x4297C0 and
//! `ai_turn_start_values` 0x527960 write into the computer's record, its heroes and the enemy
//! heroes before the first pass ([`Record`], CPU-STA-001): the threat fold over the enemies'
//! reach with the towns' capture estimate (CPU-STA-004, -005), the recruit reserve (CPU-STA-002),
//! the resource weights (CPU-STA-003), the heroes' values per unit (their experience weight,
//! CPU-STA-006, and since T2e their spell gains, CPU-STA-007, `super::spells`) and since T2f the
//! artifacts' mean (CPU-STA-008, `super::artifacts`). The policy
//! keeps them in its memory (ADR-0030 point 5): the values read them in its turn, and its answers
//! read the last start's in the other players' turns.
//!
//! The Eye value since E12 T26 (`super::vision::eyes`; `AI-STUB-10` lifted). The Grail target
//! since T5g (`super::grail`, CPU-STA-009). Since T2i0 the
//! fold searches with the computer's search (`h3_adventure::search`, mode 3; `AI-STUB-11`
//! lifted). Since T3b the defence fold's recruits before the records (`super::defence`,
//! CPU-TWN-006; `AI-STUB-12` lifted): the searches ([`reaches`]) are made once for both folds, and
//! the records read the state the recruits made. The difficulty's weights are a function of the
//! difficulty alone (`fight::blend`).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{SearchFog, SearchJumps, SearchMode, SearchStart};
use h3_battle::estimate::{CasterRecord, EstimateHero};
use h3_content::{CreatureTypeId, ResourceId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_kernel::arith::{DOUBLE_BITS, SINGLE_BITS, SignedX87};
use h3_towns::{BuildingId, Town, TownRuleset};

use super::artifacts;
use super::build;
use super::fight::{self, Factors, Fighter};
use super::grail::{self, Grail};
use super::left::Left;
use super::order::library_sort;
use super::plan::{Gates, Threat};
use super::spells::{self, SpellGains};
use super::stock::Seen;
use super::trace::Dropped;
use super::turn::towns_of;
use super::vision;
use crate::{GameRuleset, GameState};

/// The points beyond an enemy hero's day's maximum its search runs with (0x4281CC: 800).
const REACH_BEYOND: u32 = 800;

/// An enemy hero's threat when it would take one of the computer's towns, before the division by
/// their count (0x4283CF: 5 000 000).
const THREAT: i32 = 5_000_000;

/// The day of the week from which the demand counts the next week's growth (0x428934: 5).
const GROWTH_FROM: u8 = 5;

/// The stacks of the creature list whose full cost the demand adds (0x428BFD: 3).
const DEAREST: usize = 3;

/// The bounds of the Marketplaces' count the rate's row is read at (0x428C4E: 1 to 10).
const MARKETS: (u8, u8) = (1, 10);

/// The weights summed into the player's mean weight (0x428D78: the first six) and its divisor
/// (0x428D98: 5).
const MEAN: (usize, i32) = (6, 5);

/// The f32 bit pattern of +∞: a hero's experience weight with no experience to its next level.
const INFINITE: u32 = 0x7F80_0000;

/// What the computer's turn start writes (CPU-STA-001; survey §1.6: the record's +0x04 to +0x7F,
/// the player's +0x128 and +0x160, the heroes' +0x109, +0x11D and +0x47E to +0x48E, the towns'
/// +0x3), by resource in
/// the core's order where per resource. The weights (+0x60, f64) are kept as their inputs, the
/// means, the demand and the rate's row ([`Record::weights`] computes them as the start did).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Record {
    /// The Eye value (+0x04, `super::vision::eyes`): recomputed by the walk's refresh
    /// (CPU-WLK-009), zeroed by a Hut of the Magi's visit (CPU-WLK-003) until the next start.
    pub(super) eyes: i32,
    /// The recruit reserve (+0x08, CPU-STA-002).
    pub(super) reserve: Vec<i32>,
    /// The means (+0x24): the stock plus twice the day's income (CPU-STA-003).
    pub(super) means: Vec<i32>,
    /// The demand (+0x40, CPU-STA-003).
    pub(super) demand: Vec<i32>,
    /// The market rates' row of the weights (1 to 10: the towns that may build a Marketplace).
    pub(super) markets: u8,
    /// The player's mean weight (+0x160).
    pub(super) mean: i32,
    /// The player's mean artifact value (+0x164, an f32 bit pattern; CPU-STA-008).
    pub(super) artifacts: u32,
    /// The player's Grail target (+0x39, CPU-STA-009) with its team's Obelisk count then; refreshed
    /// in its turn after its first Obelisk visit and its dig (`super::walk`).
    pub(super) grail: Grail,
    /// Each of the player's heroes on the map with its values per unit (CPU-STA-006, -007), in
    /// ascending id order.
    pub(super) heroes: Vec<(HeroId, HeroValues)>,
    /// Each enemy hero that would take one of the player's towns, with its threat (+0x11D,
    /// CPU-STA-004; every other enemy hero's is 0), in ascending id order.
    pub(super) threats: Vec<(HeroId, i32)>,
    /// Each of the player's towns that an enemy hero would take, with how many (+0x3; every other
    /// town's is 0), in ascending id order.
    pub(super) towns: Vec<(TownId, u8)>,
    /// The heroes' draws of their fight factors (+0x47A, CPU-SIM-014): the first turn's start
    /// draws them (`super::turn::start`), every later record keeps them.
    pub(super) factors: Factors,
    /// What the player saw in the windows of the Black Markets and the Artifact Merchants
    /// (CPU-OBJ-017, CPU-TWN-029; E31 T7d): the policy's own,
    /// kept from start to start; the fair variant's alone, always empty in the faithful one's.
    pub(super) seen: Seen,
    /// What the fair player's own visits left on the map this week and where the game refused it a
    /// dig (CPU-TRN-007), carried from turn to turn; the faithful variant's empty.
    pub(super) left: Left,
    /// The errands dropped since the census was last taken (E31 T5e1): no part of its value.
    pub(super) dropped: Dropped,
}

/// A hero's values per unit at the turn start (`ai_hero_effectiveness` 0x527760; H3API's AI
/// fields of the hero): what one more of each is worth to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct HeroValues {
    /// One experience point (+0x109, an f32 bit pattern; CPU-STA-006).
    pub(super) experience: u32,
    /// Its spell gains (+0x47E to +0x48E; CPU-STA-007).
    pub(super) spells: SpellGains,
}

/// The records of `player`'s turn start (`ai_turn_start` 0x4297C0, `ai_turn_start_values`
/// 0x527960; survey §1.5; CPU-STA-001) on the state after its defence fold's recruits
/// (`super::defence`, CPU-TWN-006), with the fold's searches `reaches` ([`reaches`]) and the
/// turn's `flag`, in the original's order: the Eye value (`vision::eyes` with the flag and no
/// hero lifted; E12 T26), the threat fold ([`threats`]), the recruit
/// reserve ([`reserve`]), the resource weights ([`weights`]), the Grail target
/// ([`grail::grail`], CPU-STA-009; no tile the week's digs were refused on, `left`'s); then
/// each hero's values per unit ([`heroes`]: its experience weight and its spell gains) and the
/// artifacts' mean (`artifacts::mean`, CPU-STA-008: on the weights and the gains just set).
/// Nothing in it writes the state, so each reads the same state.
// rule: CPU-STA-001
pub(super) fn recorded(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (reaches, left): (&[Reach], &Left),
    flag: bool,
) -> Record {
    let eyes = vision::eyes(state, rules, player, flag, None);
    let (threats, towns) = threats(state, rules, player, reaches);
    let reserve = reserve(state, rules, player);
    let mut record = weights(state, rules, player);
    record.grail = grail::grail(state, rules, player, left);
    record.eyes = eyes;
    record.reserve = reserve;
    record.threats = threats;
    record.towns = towns;
    let (heroes, casters) = heroes(state, rules, player);
    record.heroes = heroes;
    record.artifacts = artifacts::mean(state, rules, &record, (player, &casters));
    record
}

/// The parts of `player`'s turn-start record that its artifact values read (`artifacts::Valued`):
/// the resource weights' inputs ([`weights`]) and each of its heroes' values per unit
/// ([`heroes`]), beside the heroes' caster records, computed on the state as it stands. For a rule
/// of the game that reads the computer's numbers outside its turn (E31 T4c: the retreat facts,
/// `super::battle`): the memory's record is the policy's, so such a rule computes them from the
/// state it sees (ADR-0030 point 5), where the original reads the record its last turn start or
/// build wrote.
pub(super) fn valued(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> (Record, Vec<(HeroId, CasterRecord)>) {
    let mut record = weights(state, rules, player);
    let (heroes, casters) = heroes(state, rules, player);
    record.heroes = heroes;
    (record, casters)
}

/// The records of `player`'s turn start with no defence recruit ([`recorded`] on its own
/// searches, the turn's flag clear): the tests' records of a start state.
#[cfg(test)]
pub(super) fn record(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Record {
    let reaches = reaches(state, rules, player);
    recorded(state, rules, player, (&reaches, &Left::default()), false)
}

/// An enemy hero's search in the reach folds: the hero and the towns of the computer's whose
/// entrance it reached, in the player's order of its towns, at least one.
pub(super) type Reach = (HeroId, Vec<TownId>);

/// The searches of the reach folds (`ai_enemy_reach_fold` 0x4280E0 through `ai_reach_fold_towns`
/// 0x4282B0; CPU-STA-004): from each hero on the map of a player not of `player`'s team, in the
/// fold's order, the computer's search from its tile (mode 3, an enemy's reach:
/// `AdventureState::computer_search`, CPU-PTH-001; in a boat as a boat node) with its day's
/// maximum now plus 800 as its bound and its points (at `ai_enemy_reach_fold` 0x4281F8, with no
/// danger map: none is set at the turn's start), and `player`'s towns whose entrance's place node
/// it reaches (`ai_reach_fold_towns` 0x4282B0, node +4 bit 0 of the place slot); a hero that
/// reaches none is left out, and so is every hero when `player` owns no town (no search). A
/// defeated player adds none: its heroes leave the map for the pool (E10 T4). The original runs
/// the searches again for each of its two folds, the defence fold's and the threat fold's; the
/// defence recruits between them change no tile, hero or object a search reads, so the folds of
/// one start or middle share these.
pub(super) fn reaches(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<Reach> {
    let own: Vec<TownId> = towns_of(state, player).collect();
    if own.is_empty() {
        return Vec::new();
    }
    let (core, part) = (rules.core(), rules.adventure());
    let adventure = state.adventure();
    let entrances: Vec<_> = own
        .iter()
        .map(|&town| adventure.map().town_entrance(town))
        .collect();
    let enemies = adventure
        .heroes()
        .iter()
        .filter(|hero| !adventure.allied(hero.owner, player))
        .filter(|hero| state.hero(hero.id).is_some());
    let gates = Gates::built(state, rules);
    let mut reaches = Vec::new();
    for hero in enemies {
        let reach = adventure
            .day_maximum_of(core, part, state.heroes(), hero.id)
            .and_then(|most| {
                let points = most.saturating_add(REACH_BEYOND);
                let start = SearchStart {
                    player,
                    hero: hero.id,
                    from: hero.pos,
                    boat: hero.boat.is_some(),
                    bound: points,
                    points,
                    mode: SearchMode::Threat,
                    // Mode 3 has no fog test: both variants' threats alike (`SearchFog`).
                    fog: SearchFog::Computer,
                    window: None,
                    jumps: SearchJumps::default(),
                    open: false,
                };
                // No hero is selected during the folds, so none is lifted.
                Threat::new(&gates, None).search(state, rules, &start)
            });
        let reached: Vec<TownId> = own
            .iter()
            .zip(&entrances)
            .filter(|&(_, entrance)| {
                entrance
                    .zip(reach.as_ref())
                    .is_some_and(|(pos, reach)| reach.node(pos).is_some())
            })
            .map(|(&town, _)| town)
            .collect();
        if !reached.is_empty() {
            reaches.push((hero.id, reached));
        }
    }
    reaches
}

/// `hero` as a fighter: on the map with its details, if both.
pub(super) fn fighter(state: &GameState, hero: HeroId) -> Option<Fighter<'_>> {
    let adventure = state.adventure();
    adventure
        .hero(hero)
        .zip(state.hero(hero))
        .map(|(on_map, details)| Fighter { on_map, details })
}

/// The threat fold's result: [`Record::threats`] and [`Record::towns`].
pub(super) type Threats = (Vec<(HeroId, i32)>, Vec<(TownId, u8)>);

/// The threat fold (`ai_enemy_reach_fold` 0x4280E0 with `ai_town_threat_vtable` 0x63B670 through
/// `ai_reach_fold_towns` 0x4282B0; CPU-STA-004) on the searches `reaches` ([`reaches`]): every
/// town's count cleared and every enemy hero's threat; then for each enemy hero's search and each
/// of `player`'s towns it reached that it would take ([`fight::captures`], on the state as it
/// stands: after the defence fold's recruits), the hero's threat 5 000 000 over `player`'s count
/// of towns and the town's count one more (a byte).
// rule: CPU-STA-004
pub(super) fn threats(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    reaches: &[Reach],
) -> Threats {
    let own: Vec<TownId> = towns_of(state, player).collect();
    let Some(threat) = i32::try_from(own.len())
        .ok()
        .and_then(|count| THREAT.checked_div(count))
    else {
        return (Vec::new(), Vec::new());
    };
    let mut counts = vec![0_u8; own.len()];
    let mut threats = Vec::new();
    let enemies = reaches
        .iter()
        .filter_map(|(hero, towns)| fighter(state, *hero).map(|enemy| (enemy, towns)));
    for (enemy, towns) in enemies {
        // The hero's battle reads derived once a search (`bench-check`).
        let (battle, spells) = fight::battle_hero(rules, enemy);
        let reads = EstimateHero {
            hero: &battle,
            spells: &spells,
        };
        let taken = towns
            .iter()
            .filter(|&&town| fight::captures(state, rules, (&enemy.on_map.army, reads), town));
        let mut threatens = false;
        for town in taken {
            threatens = true;
            own.iter()
                .zip(&mut counts)
                .filter(|&(&of, _)| of == *town)
                .for_each(|(_, count)| *count = count.wrapping_add(1));
        }
        if threatens {
            threats.push((enemy.on_map.id, threat));
        }
    }
    let _ = h3_kernel::order::sort_by_unique_key(&mut threats, |&(hero, _)| hero);
    let towns = own
        .into_iter()
        .zip(counts)
        .filter(|&(_, count)| count > 0)
        .collect();
    (threats, towns)
}

/// A creature among a town's available ones or the demand's list (the original's 12-byte army
/// entry: the creature, the value at +4, the count at +8).
#[derive(Debug, Clone, Copy)]
struct Entry {
    /// The creature.
    creature: usize,
    /// Its value: the count times the creature's AI value, as each list computes it (the
    /// original's 32 bits; 64 on AI-QUIRK-1's fixed side of the reserve, survey §5.5 #68).
    value: i64,
    /// The count (an `i16` in the original's lists; the whole count on the reserve's fixed side).
    count: i32,
}

/// A count as the original's 16-bit fields hold it.
pub(super) fn short(count: u16) -> i16 {
    i16::from_ne_bytes(count.to_ne_bytes())
}

/// An amount as the original's 32-bit fields hold it.
pub(super) fn long(amount: u32) -> i32 {
    i32::from_ne_bytes(amount.to_ne_bytes())
}

/// The full cost of `entry`'s stack added into `costs` by resource (its creature's cost times the
/// count, 32 bits; `creature_cost_array` 0x54E7C0's seven i32).
fn add_cost(rules: &GameRuleset, entry: Entry, costs: &mut [i32]) {
    let creature = CreatureTypeId::from_index(entry.creature)
        .and_then(|creature| rules.core().creature(creature));
    let cost = creature.map_or(&[][..], |creature| &creature.cost[..]);
    for &(resource, amount) in cost {
        costs.get_mut(resource.index()).into_iter().for_each(|sum| {
            *sum = sum.wrapping_add(long(amount).wrapping_mul(entry.count));
        });
    }
}

/// The recruit reserve (`ai_recruit_reserve` 0x429AD0; CPU-STA-002): per resource the most, over
/// `player`'s towns, of what a town's two most valuable available stacks cost. A town's stacks are
/// its indexes with creatures available, each valued at the low 16 bits of its creature's AI value
/// times the count in 16 bits (wrapping), sorted lowest first by the library's `std::sort` (equal values
/// keep their index order); the last two count. A town with a single stack counts none (the
/// loop's bound is compared unsigned, 0x429CC6). Without AI-QUIRK-1 (survey §5.5 #67, #68) a
/// stack is its whole count, valued at the AI value times it (64 bits), and a town with a single
/// stack counts that one.
// rule: CPU-STA-002
fn reserve(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<i32> {
    let (core, part) = (rules.core(), rules.towns());
    let slips = super::slips(rules);
    let mut reserve = vec![0_i32; core.resources().len()];
    for town in towns_of(state, player).filter_map(|town| state.towns().get(town)) {
        let record = part.town(town.faction());
        let entries: Vec<Entry> = (0..part.indexes())
            .filter_map(|index| {
                let available = town.available(index);
                let creature = record.and_then(|r| part.index_creature(r, index))?;
                let ai = core.creature(creature).map_or(0, |c| c.ai_value);
                let (value, count) = if slips {
                    let count = short(available);
                    (reserve_value(ai, count).into(), count.into())
                } else {
                    (i64::from(ai) * i64::from(available), available.into())
                };
                (count > 0).then_some(Entry {
                    creature: creature.index(),
                    value,
                    count,
                })
            })
            .collect();
        for (most, cost) in reserve.iter_mut().zip(two_dearest(rules, entries, slips)) {
            *most = (*most).max(cost);
        }
    }
    reserve
}

/// A town's stack's value in the reserve's list (0x429BD4): the low 16 bits of the creature's AI
/// value times the count, in 16 bits (wrapping), widened.
fn reserve_value(ai: u32, count: i16) -> i32 {
    let bytes = ai.to_le_bytes();
    i16::from_le_bytes([bytes[0], bytes[1]])
        .wrapping_mul(count)
        .into()
}

/// What a town's two most valuable stacks among `entries` cost by resource (0x429C02 to
/// 0x429D00): the entries sorted lowest first by the library's `std::sort`, the last two's full costs;
/// with `slips` nothing for fewer than two (the loop's bound `n − 2` is compared unsigned, so one
/// stack counts none), without (AI-QUIRK-1's fixed side, survey §5.5 #67) a single one's.
fn two_dearest(rules: &GameRuleset, mut entries: Vec<Entry>, slips: bool) -> Vec<i32> {
    library_sort(&mut entries, &|a: &Entry, b: &Entry| a.value < b.value);
    let mut costs = vec![0_i32; rules.core().resources().len()];
    let len = entries.len();
    let from = if slips && len < 2 {
        len
    } else {
        len.saturating_sub(2)
    };
    entries[from..]
        .iter()
        .for_each(|&entry| add_cost(rules, entry, &mut costs));
    costs
}

/// The means, the demand, the rate's row and the mean weight of `player` (`ai_resource_weights`
/// 0x428740; CPU-STA-003; survey §1.5):
///
/// - the means: per resource the treasury plus twice the day's income (32 bits);
/// - the demand: per resource the largest cost of a building any of its towns could build now
///   (`build::buildable_now`, at the cost `build::cost_of` reads: the Grail's building's past its
///   faction's row, survey §5.5 #80, a slip behind AI-QUIRK-1: without the flag the Grail's
///   building, which no purchase builds, is left out), plus the full costs of the first three
///   entries of a list of every
///   creature of the core, in its order, with its available count summed over the towns' indexes
///   (from the week's fifth day each with the index's growth added, `h3_towns::growth`; 16 bits),
///   valued at the count times the AI value (32 bits) and sorted highest first by the library's
///   sort;
/// - the rate's row: the towns whose record lists a Marketplace not forbidden, at least 1 and at
///   most 10;
/// - the mean: the first six weights ([`Record::weights`]) summed, each sum truncated, over 5.
// rule: CPU-STA-003
pub(super) fn weights(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Record {
    let (core, part) = (rules.core(), rules.towns());
    let resources = core.resources().len();
    let week_start = state.weekday(rules).get() == 1;
    let income = state.day_income(rules, player, week_start);
    let treasury = state.treasury(player).unwrap_or_default();
    let means: Vec<i32> = (0..resources)
        .map(|r| {
            let stock = long(treasury.get(r).copied().unwrap_or(0));
            let daily = long(income.get(r).copied().unwrap_or(0));
            stock.wrapping_add(daily.wrapping_mul(2))
        })
        .collect();
    let mut demand = vec![0_i32; resources];
    let growing = state.weekday(rules).get() >= GROWTH_FROM;
    let inputs = if growing {
        state.growth_inputs(rules)
    } else {
        Vec::new()
    };
    let mut counts = vec![0_i16; core.creature_count()];
    let mut markets = 0_u8;
    let towns =
        towns_of(state, player).filter_map(|id| state.towns().get(id).map(|town| (id, town)));
    let slips = super::slips(rules);
    for (id, town) in towns {
        let record = part.town(town.faction());
        for building in build::buildable_now(state, rules, player, (id, town)).iter() {
            let building = record
                .and_then(|r| r.building(building))
                .filter(|b| slips || b.original_id != Some(build::GRAIL));
            let cost = building.map_or(Vec::new(), |b| {
                build::cost_of((core, part), town.faction(), b)
            });
            for (most, amount) in demand.iter_mut().zip(cost) {
                *most = (*most).max(amount);
            }
        }
        // The Marketplace (`town_building_allowed` 0x5C12A0 with building 14).
        let market = marketplace(part, town);
        if market.is_some_and(|market| !town.forbidden().contains(market)) {
            markets = markets.saturating_add(1);
        }
        for index in 0..part.indexes() {
            let mut count = short(town.available(index));
            if growing {
                let inputs = inputs.get(id.index()).copied().unwrap_or_default();
                let growth = h3_towns::growth(town, part, core, index, &inputs);
                count = count.wrapping_add(short(growth));
            }
            let creature = record.and_then(|r| part.index_creature(r, index));
            let slot = creature.and_then(|c| counts.get_mut(c.index()));
            slot.filter(|_| count > 0)
                .into_iter()
                .for_each(|sum| *sum = sum.wrapping_add(count));
        }
    }
    for (most, cost) in demand.iter_mut().zip(three_dearest(rules, counts)) {
        *most = most.wrapping_add(cost);
    }
    let mut record = Record {
        means,
        demand,
        markets: markets.clamp(MARKETS.0, MARKETS.1),
        ..Record::default()
    };
    let (summed, divisor) = MEAN;
    let sum = record
        .weights(rules)
        .into_iter()
        .take(summed)
        .fold(0_i32, |sum, weight| {
            SignedX87::int(sum.into()).plus(weight).ftol()
        });
    record.mean = sum / divisor;
    record
}

/// `record`'s weights recomputed on the state now (`ai_resource_weights` 0x428740 again, after a
/// payment's trades or a build; CPU-STA-003): the means, the demand, the rate's row and the mean.
pub(super) fn reweigh(
    record: &mut Record,
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) {
    let fresh = weights(state, rules, player);
    record.means = fresh.means;
    record.demand = fresh.demand;
    record.markets = fresh.markets;
    record.mean = fresh.mean;
}

/// `town`'s Marketplace (the original's building 14): its faction's record's building of the role
/// `marketplace` (E09 T56), the first if several; none for a record without one.
pub(super) fn marketplace(part: &TownRuleset, town: &Town) -> Option<BuildingId> {
    part.town(town.faction()).and_then(|record| {
        record
            .buildings
            .iter()
            .position(|b| b.roles.marketplace)
            .and_then(BuildingId::from_index)
    })
}

/// What the demand's three dearest creatures cost by resource (0x4288A3 to 0x428C06): a list of
/// every creature of the core in its order with its count of `counts` (16 bits), valued at the
/// count times its AI value (32 bits, wrapping), sorted highest first by the library's `std::sort`; the
/// full costs of its first three.
fn three_dearest(rules: &GameRuleset, counts: Vec<i16>) -> Vec<i32> {
    let core = rules.core();
    let mut entries: Vec<Entry> = (0..=u16::MAX)
        .map(usize::from)
        .zip(counts)
        .map(|(creature, count)| {
            let ai = CreatureTypeId::from_index(creature)
                .and_then(|c| core.creature(c))
                .map_or(0, |c| long(c.ai_value));
            Entry {
                creature,
                value: i32::from(count).wrapping_mul(ai).into(),
                count: count.into(),
            }
        })
        .collect();
    library_sort(&mut entries, &|a: &Entry, b: &Entry| a.value > b.value);
    let mut costs = vec![0_i32; core.resources().len()];
    for &entry in entries.iter().take(DEAREST) {
        add_cost(rules, entry, &mut costs);
    }
    costs
}

/// Whether `a` is greater than `b` (`fcomp`'s C0 and C3 both clear).
fn greater(a: SignedX87, b: SignedX87) -> bool {
    match (a.is_negative(), b.is_negative()) {
        (false, true) => true,
        (true, false) => false,
        (false, false) => a.magnitude() > b.magnitude(),
        (true, true) => a.magnitude() < b.magnitude(),
    }
}

/// A resource's weight factor (`ai_resource_weights` 0x428CA2; CPU-STA-003) from its means `m`,
/// its demand `d` and the rate `r` (an f32 widened): no demand, r; a demand at most the means,
/// ((m − d) × r + d) / m; more than the means, d, over m when m is above 1, at most 1 / r; in
/// double precision, each stored result an f64. A division by 0 of the original (no rate, or
/// means of 0 below a negative demand) leaves the factor uncapped or 0.
// rule: CPU-STA-003
fn factor(means: i32, demand: i32, rate: SignedX87) -> SignedX87 {
    let (m, d) = (SignedX87::int(means.into()), SignedX87::int(demand.into()));
    if demand == 0 {
        return rate;
    }
    if demand <= means {
        let surplus = SignedX87::int(means.wrapping_sub(demand).into());
        let sum = surplus.times(rate).plus(d).round(DOUBLE_BITS);
        return sum
            .over(m)
            .map_or(SignedX87::ZERO, |q| q.round(DOUBLE_BITS));
    }
    let share = if means > 1 {
        d.over(m).map_or(d, |q| q.round(DOUBLE_BITS))
    } else {
        d
    };
    let limit = SignedX87::ONE.over(rate).map(|l| l.round(DOUBLE_BITS));
    limit
        .filter(|&limit| greater(share, limit))
        .unwrap_or(share)
}

impl Record {
    /// The resource weights (+0x60, the player's +0x128; `ai_resource_weights` 0x428740;
    /// CPU-STA-003): per resource its [`factor`] times its value (the market's `resource_value`
    /// 0x5ECD10), in double precision, at the rate of the record's row (the market's resources'
    /// factor, an f32; none without the market's parameters).
    pub(super) fn weights(&self, rules: &GameRuleset) -> Vec<SignedX87> {
        let market = rules.adventure().params().market();
        let rate = market
            .and_then(|m| m.factor_bits(self.markets.min(m.counts())))
            .map_or(SignedX87::ZERO, |[resources, _, _]| {
                SignedX87::from_f32_bits(resources)
            });
        (0..=u16::MAX)
            .map(ResourceId::from_raw)
            .zip(self.means.iter().zip(&self.demand))
            .map(|(resource, (&means, &demand))| {
                let value = market.and_then(|m| m.value(resource)).unwrap_or(0);
                SignedX87::int(value.into())
                    .times(factor(means, demand, rate))
                    .round(DOUBLE_BITS)
            })
            .collect()
    }
}

/// The experience weight of `hero` (`ai_hero_effectiveness` 0x527760's +0x109; CPU-STA-006): what
/// one experience point is worth to it, `fight::experience_value` of its army's value stored as
/// an f32 (+∞ with no experience to its next level).
// rule: CPU-STA-006
fn experience_weight(rules: &GameRuleset, hero: Fighter<'_>) -> u32 {
    let next = h3_heroes::next_level_experience(hero.details, rules.core());
    fight::experience_value(fight::value_of(rules, &hero.on_map.army), next)
        .map_or(INFINITE, |value| value.round(SINGLE_BITS).to_f32_bits())
}

/// Each of `player`'s heroes on the map with its values per unit (`ai_turn_start_values`
/// 0x527960 with `ai_hero_effectiveness` 0x527760 over the player's list of heroes, the garrison
/// heroes not in it), by id: its experience weight ([`experience_weight`]) and its spell gains
/// (`spells::gains` on its caster record, its spell points left as the hero's signed word); beside
/// them the caster records, for the artifacts' mean.
fn heroes(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Casters {
    let mut values: Vec<(HeroId, (HeroValues, CasterRecord))> = state
        .adventure()
        .heroes()
        .iter()
        .filter(|hero| hero.owner == player)
        .filter_map(|on_map| {
            state.hero(on_map.id).map(|details| {
                let hero = Fighter { on_map, details };
                let record = spells::record(state, rules, hero);
                (on_map.id, (values_of(rules, hero, &record), record))
            })
        })
        .collect();
    let _ = h3_kernel::order::sort_by_unique_key(&mut values, |&(hero, _)| hero);
    values
        .into_iter()
        .map(|(hero, (values, record))| ((hero, values), (hero, record)))
        .unzip()
}

/// `hero`'s values per unit on its caster record `record` (`ai_hero_effectiveness` 0x527760;
/// CPU-STA-006, CPU-STA-007): its experience weight ([`experience_weight`]) and its spell gains
/// (`spells::gains`, its spell points left as the hero's signed word).
fn values_of(rules: &GameRuleset, hero: Fighter<'_>, record: &CasterRecord) -> HeroValues {
    let mana = i32::from(i16::from_ne_bytes(hero.details.mana.to_ne_bytes()));
    HeroValues {
        experience: experience_weight(rules, hero),
        spells: spells::gains(rules, record, mana),
    }
}

/// `hero`'s values per unit now (`ai_hero_effectiveness` 0x527760 for one hero, as `ai_hero_step`
/// 0x42FC50 recomputes them after a visit, 0x42FEB2; CPU-WLK-003): [`values_of`] on its caster
/// record now.
pub(super) fn hero_values(state: &GameState, rules: &GameRuleset, hero: Fighter<'_>) -> HeroValues {
    values_of(rules, hero, &spells::record(state, rules, hero))
}

/// The heroes' values per unit and their caster records, each by hero in id order.
type Casters = (Vec<(HeroId, HeroValues)>, Vec<(HeroId, CasterRecord)>);

#[cfg(test)]
pub(super) mod tests;
