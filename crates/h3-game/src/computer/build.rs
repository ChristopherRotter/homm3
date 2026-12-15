//! The build choice (E31 T3c; survey `docs/rules/surveys/E31-computer-player.md` §3.1): in the
//! turn's middle, the creatures the builds leave out (`ai_build_excluded_creatures` 0x429D50,
//! [`excluded`], CPU-TWN-007) once, then the day's build (`ai_town_build_choice` 0x42AE00) again
//! while it builds ([`Builds`], an errand: CPU-TWN-010): each building of each town not built in
//! today valued ([`value`], CPU-TWN-008: the six values `ai_build_castle_value` 0x42B670 to
//! `ai_build_hall_value` 0x42B8B0 and the faction specials), taken with its unbuilt requirements
//! and scored ([`score`], `ai_build_score` 0x42A150, CPU-TWN-009), the score added to every
//! building of the chain; the best buildable now over all towns paid with trades
//! (`super::trades::Payment`, CPU-TRD-005), tested and bought as the human's `TownCommand::Build`
//! (`town_buy` 0x5BF3C0 with its computer hook `ai_town_buy_hook` 0x526D20), the weights
//! recomputed.
//!
//! The original keys every read on its building ids 0 to 43, which the town pack carries as
//! `original_id` (E09 T66): a building of a record without one is not the computer's (no value,
//! never in a chain). The buildable-now set ([`buildable_now`]) is the original's
//! `town_buildable_now` 0x5C0F20, which the demand reads too (CPU-STA-003): unlike the hall's offer
//! it holds the Grail's building while it is not built (its cost `building_cost` 0x5C1080 reads
//! past its faction's row, [`cost_of`]; survey §5.5 #80, a slip ported as read, `AI-STUB-26`
//! lifted) and a horde whose upgraded dwelling stands, which the engine builds as its upgraded
//! horde (TWN-BLD-003, the same ever-built set).
//!
//! The day's mark of a computer-only team on Easy and Normal lasts two days in the original
//! (`E09-construction.md` §3), which the town lane has not placed (TWN-BLD-004 marks one day for
//! every player): the policy keeps the second day itself ([`marks`], [`marked`], CPU-TWN-011).
//!
//! The scenario's victory condition reads since E31 T5a: the upgrade-town goal's 5 000 000 in
//! the Citadel's, the Castle's and the halls' values (`super::conditions`).

use alloc::vec;
use alloc::vec::Vec;

use h3_content::{CreatureTypeId, FactionId, ResourceId, Ruleset, SkillId};
use h3_contracts::{FortLevel, PlayerId, TownId};
use h3_kernel::arith::SignedX87;
use h3_towns::{
    Building, BuildingId, BuildingSet, CreatureLine, GrowthInputs, MAX_CREATURE_INDEXES, Town,
    TownRecord, TownRuleset,
};

use super::armies::{creature_costs, weighted_cost};
use super::conditions::{self, MUST};
use super::errand::{Ctx, Step};
use super::fight;
use super::memory::{Reader, write_count};
use super::start::{self, Record, long, short};
use super::trades::{self, Payment, read_ints, write_ints};
use super::turn::towns_of;
use crate::conditions::Goal;
use crate::{GameRuleset, GameState};

#[cfg(test)]
pub(super) mod tests;

/// The original's building ids (`building_bits` 0x66CD98's 44).
const IDS: u8 = 44;

/// The Fort, the Citadel and the Castle (`ai_build_castle_value`; the Fort the upgrade goal's
/// fort code 0).
const FORT: u8 = 7;
const CITADEL: u8 = 8;
const CASTLE: u8 = 9;

/// The first hall (the Village Hall, 10) and the last (the Capitol, 13): `ai_build_hall_value`.
const FIRST_HALL: u8 = 10;
const LAST_HALL: u8 = 13;

/// The Town Hall, the upgrade goal's hall code 0 (0x42B911: 11).
const TOWN_HALL: u8 = 11;

/// The Resource Silo.
const SILO: u8 = 15;

/// The last building the purchase pays from the treasury alone (0x42B44E: the halls 10 to 13, the
/// Marketplace 14 and the Silo 15); every other keeps the recruit reserve.
const LAST_PAID_WHOLE: u8 = 15;

/// The faction's building 17 (the Mystic Pond, the Cover of Darkness, the Escape Tunnel) and its
/// 21 and 22 (the Treasury, the Lookout Tower, the Necromancy Amplifier, the Glyphs of Fear, the
/// Blood Obelisk): the specials' switch (0x42B4FC).
const SPECIAL_17: u8 = 17;
const SPECIAL_21: u8 = 21;
const SPECIAL_22: u8 = 22;

/// The hordes and their upgrades (`horde_buildings` 0x642E20).
const HORDE_1: u8 = 18;
const UPGRADED_HORDE_1: u8 = 19;
const HORDE_2: u8 = 24;
const UPGRADED_HORDE_2: u8 = 25;

/// The Grail's building: never valued (0x42AEE0).
pub(super) const GRAIL: u8 = 26;

/// The dwellings of the levels 1 to 7, then their upgrades.
const DWELLINGS: u8 = 30;
const UPGRADES: u8 = 37;
const LAST_UPGRADE: u8 = 43;

/// The day of the week from which the values count the next week's growth (0x42B56D: 5).
const GROWTH_FROM: u8 = 5;

/// A week of each hall's added gold (0x42B94B to 0x42B9AB: 3 500, 3 500, 7 000, 14 000).
const HALL_WEEKS: [i64; 4] = [3_500, 3_500, 7_000, 14_000];

/// The days of the Silo's income its value counts (0x42AF7A: 7).
const SILO_DAYS: i32 = 7;

/// The day of the week the Treasury is valued (0x42B06D: 7) and the share of the gold it is
/// valued at (0x42B08D: 10.0).
const TREASURY_DAY: u8 = 7;
const TREASURY_SHARE: i64 = 10;

/// The Lookout Tower's value (0x42B0CA: 100), the Necromancy Amplifier's per Necromancer
/// (0x42B14C: 1 000) and the Necromancer's class (0x42B146: 9), the Cover of Darkness's (0x42B16A:
/// 10), the Escape Tunnel's (0x42B0FA: 5 000) and the Glyphs' and the Obelisk's share of the
/// garrison's value (0x42B199: 20).
const LOOKOUT: i32 = 100;
const AMPLIFIER: i32 = 1_000;
const NECROMANCER: u16 = 9;
const COVER: i32 = 10;
const TUNNEL: i32 = 5_000;
const GARRISON_SHARE: i32 = 20;

/// The Necromancy skill (the hero's +0xD5), whose heroes the Amplifier raises (TWN-NEC-001):
/// AI-QUIRK-1's fixed side of survey §5.5 #24 (AI-Q56).
const NECROMANCY: SkillId = SkillId::from_raw(12);

/// The factions of the specials (the town's +0x4): the Rampart, the Tower, the Necropolis, the
/// Stronghold and the Fortress.
const RAMPART: u16 = 1;
const TOWER: u16 = 2;
const NECROPOLIS: u16 = 4;
const STRONGHOLD: u16 = 6;
const FORTRESS: u16 = 7;

/// The score's scale (0x42A288: value × 1 000).
const SCALE: i32 = 1_000;

/// The days of income the excluded creatures' net counts (0x429D75: 7) and the level, from 1, the
/// Easy handicap leaves out (0x42A0FC: the creature's +0x4 at 6).
const WEEK: i32 = 7;
const TOP_LEVEL: u8 = 7;

/// The difficulties of the two-day mark and the handicap: below Hard (`E09-construction.md` §3:
/// the game's +0x1F6D8 below 2) and Easy (0x429E47: 0).
const HARD: u8 = 2;
const EASY: u8 = 0;

/// The Grail's building's cost in the last faction's record, read past `special_building_costs`
/// 0x6A82DC (`superseded_buildings` 0x6A8BB8's first row; survey §5.5 #80, observed at T2k), in
/// the original's resource order.
const GRAIL_COST_PAST: [i32; 7] = [0, 0, 1, 0, 3, 0, 7];

/// The creatures `player`'s builds leave out (`ai_build_excluded_creatures` 0x429D50; CPU-TWN-007;
/// survey §3.1), one flag per creature of the core in its order:
///
/// - a week's net per resource is seven days of the player's income less, over its towns and
///   their fourteen indexes with a growth above 0 (`town_dwelling_growth`, 16 bits), the growth
///   times the index's creature's cost (32 bits, wrapping); a creature is left out when a resource
///   other than the gold (the original's 0 to 5) costs it something and nets 0 or less;
/// - on Easy only, and when no player of `player`'s team is human: also a creature of level 7, and
///   one whose growth times its AI value added to the player's own weekly value ([`weekly`])
///   passes the largest of the humans' in the game (none defeated; at least 0): a handicap that
///   reads the humans' towns.
// rule: CPU-TWN-007
pub(super) fn excluded(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Vec<bool> {
    let core = rules.core();
    let mut net: Vec<i32> = trades::income(state, rules, player)
        .into_iter()
        .map(|daily| daily.wrapping_mul(WEEK))
        .collect();
    each_growth(state, rules, player, |creature, growth| {
        let cost = creature_costs(rules, creature);
        for (net, unit) in net.iter_mut().zip(cost) {
            *net = net.wrapping_sub(unit.wrapping_mul(growth));
        }
    });
    let gold = rules.towns().params().map(|params| params.gold.index());
    let handicap = state.adventure().difficulty() == EASY && !team_has_human(state, player);
    let (own, most) = if handicap {
        let humans = (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .filter(|&p| state.human(p) == Some(true) && state.defeated(p).is_none());
        let most = humans.fold(0_i32, |most, human| most.max(weekly(state, rules, human)));
        (weekly(state, rules, player), most)
    } else {
        (0, 0)
    };
    (0..core.creature_count())
        .map(|index| {
            CreatureTypeId::from_index(index).is_some_and(|creature| {
                let short_of = creature_costs(rules, creature)
                    .into_iter()
                    .zip(&net)
                    .enumerate()
                    .any(|(r, (unit, &net))| Some(r) != gold && unit > 0 && net <= 0);
                let info = core.creature(creature);
                let top = info.is_some_and(|info| info.level == TOP_LEVEL);
                let growth = info.map_or(0, |info| i32::from(info.growth));
                let worth = growth.wrapping_mul(ai(rules, creature));
                short_of || (handicap && (top || worth.wrapping_add(own) > most))
            })
        })
        .collect()
}

/// Each of `player`'s towns' indexes (the part's, SoD's fourteen; E09 T91d1) with a growth above 0
/// (`town_dwelling_growth`
/// 0x5BFB60, 16 bits) and a creature, in town and index order: `f` with the creature and the
/// growth.
fn each_growth(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    mut f: impl FnMut(CreatureTypeId, i32),
) {
    let (core, part) = (rules.core(), rules.towns());
    let inputs = state.growth_inputs(rules);
    for (id, town) in
        towns_of(state, player).filter_map(|id| state.towns().get(id).map(|t| (id, t)))
    {
        let record = part.town(town.faction());
        let inputs = inputs.get(id.index()).copied().unwrap_or_default();
        for index in 0..part.indexes() {
            let growth = i32::from(short(h3_towns::growth(town, part, core, index, &inputs)));
            let creature = record.and_then(|r| part.index_creature(r, index));
            creature
                .filter(|_| growth > 0)
                .into_iter()
                .for_each(|creature| f(creature, growth));
        }
    }
}

/// `player`'s weekly growth value (0x429F13 to 0x429F52, 0x42A007 to 0x42A046): over its towns'
/// indexes with a growth above 0, the growth times the creature's AI value, summed in 32 bits.
fn weekly(state: &GameState, rules: &GameRuleset, player: PlayerId) -> i32 {
    let mut sum = 0_i32;
    each_growth(state, rules, player, |creature, growth| {
        sum = sum.wrapping_add(growth.wrapping_mul(ai(rules, creature)));
    });
    sum
}

/// A creature's AI value (+0x40) as the original's 32 bits hold it; 0 for one the core lacks.
fn ai(rules: &GameRuleset, creature: CreatureTypeId) -> i32 {
    rules
        .core()
        .creature(creature)
        .map_or(0, |info| long(info.ai_value))
}

/// Whether a player of `player`'s team is human (`team_has_human`; the players' `human` flags).
pub(super) fn team_has_human(state: &GameState, player: PlayerId) -> bool {
    let team = state.team(player);
    (0..=u8::MAX)
        .take(state.players())
        .map(PlayerId::new)
        .any(|p| state.team(p) == team && state.human(p) == Some(true))
}

/// What a building's value reads of its town and its player (`ai_town_build_choice`'s locals).
struct Site<'s> {
    state: &'s GameState,
    rules: &'s GameRuleset,
    player: PlayerId,
    id: TownId,
    town: &'s Town,
    record: &'s TownRecord,
    inputs: GrowthInputs,
    /// An enemy hero would take the town (+0x3, the threat fold's count).
    threatened: bool,
    /// The player's resource weights (+0x128, f64: the record's).
    weights: &'s [SignedX87],
    /// The player's mean weight (+0x160).
    mean: i32,
    /// The excluded creatures ([`excluded`]).
    excluded: &'s [bool],
}

impl Site<'_> {
    /// The growth at `index` (`town_dwelling_growth` 0x5BFB60, 16 bits).
    fn growth(&self, index: usize) -> i32 {
        let (core, part) = (self.rules.core(), self.rules.towns());
        i32::from(short(h3_towns::growth(
            self.town,
            part,
            core,
            index,
            &self.inputs,
        )))
    }

    /// Whether the values count the next week's growth (the game's +0x1F63E at least 5).
    fn growing(&self) -> bool {
        self.state.weekday(self.rules).get() >= GROWTH_FROM
    }

    /// Whether `creature` is left out ([`excluded`]).
    fn excludes(&self, creature: CreatureTypeId) -> bool {
        self.excluded
            .get(creature.index())
            .copied()
            .unwrap_or(false)
    }

    /// The gold weight (+0x158: the market's cost resource, the base pack's gold), 0 without the
    /// market.
    fn gold_weight(&self) -> SignedX87 {
        let gold = self.rules.adventure().params().market().map(|m| m.cost());
        gold.and_then(|g| self.weights.get(g.index()).copied())
            .unwrap_or(SignedX87::ZERO)
    }
}

/// `unit` times `times` added into `cost` by resource (32 bits, wrapping).
fn add_times(cost: &mut [i32], unit: &[i32], times: i32) {
    for (sum, &u) in cost.iter_mut().zip(unit) {
        *sum = sum.wrapping_add(u.wrapping_mul(times));
    }
}

/// The value of the building `original` (the original's id) of `site`'s town, `building` the
/// record's, its creatures' cost added into `cost` (CPU-TWN-008; `ai_town_build_choice` 0x42AE00's
/// switch at 0x42AF23): the Citadel and the Castle [`castle_value`]; the halls [`hall_value`];
/// under threat −1 for the Silo, the hordes, the dwellings and their upgrades, else the Silo seven
/// days of its income at the weights (`ai_resources_value`, truncated at each step), a horde
/// [`horde_value`], its upgrade [`horde_upgrade_value`], a dwelling [`dwelling_value`], an upgrade
/// [`upgrade_value`]; any other the faction's [`special_value`].
// rule: CPU-TWN-008
fn value(site: &Site<'_>, original: u8, building: BuildingId, cost: &mut [i32]) -> i32 {
    match original {
        CITADEL | CASTLE => castle_value(site, building, cost),
        FIRST_HALL..=LAST_HALL => hall_value(site, original),
        SILO
        | HORDE_1
        | UPGRADED_HORDE_1
        | HORDE_2
        | UPGRADED_HORDE_2
        | DWELLINGS..=LAST_UPGRADE
            if site.threatened =>
        {
            -1
        }
        SILO => silo_value(site),
        HORDE_1 | HORDE_2 => horde_value(site, building, false, cost),
        UPGRADED_HORDE_1 | UPGRADED_HORDE_2 => {
            let below = site.record.building_by_original_id(original - 1);
            let standing = site.town.standing(site.record);
            if below.is_some_and(|b| standing.contains(b)) {
                -1
            } else {
                horde_value(site, building, true, cost)
            }
        }
        DWELLINGS..UPGRADES => dwelling_value(site, usize::from(original - DWELLINGS), cost),
        UPGRADES..=LAST_UPGRADE => upgrade_value(site, usize::from(original - UPGRADES), cost),
        _ => special_value(site, original),
    }
}

/// The Citadel's and the Castle's value (`ai_build_castle_value` 0x42B670): from the week's fifth
/// day, for each of the fourteen indexes with a growth above 0, one of its creature (its AI value,
/// its cost into `cost`): one creature, not the growth the fort level adds, the Citadel and the
/// Castle alike (survey §5.5 #23, a slip behind AI-QUIRK-1). Without the flag (the user's fixed
/// side, AI-Q56) the creatures `building` adds a week ([`added_growth`]) times their AI value,
/// their cost into `cost`. First 5 000 000 when the special goal is to upgrade this town and the
/// fort it asks (the original's building 7 plus the fort's code, a signed byte) was never built
/// (0x42B685 to 0x42B6EC; CPU-SIM-013).
// rule: CPU-TWN-008, CPU-SIM-013
fn castle_value(site: &Site<'_>, building: BuildingId, cost: &mut [i32]) -> i32 {
    let must = match upgrade_goal(site) {
        Some((_, fort)) => {
            let id = u8::try_from(i32::from(FORT).wrapping_add(i32::from(signed(fort))));
            let fort = id
                .ok()
                .and_then(|id| site.record.building_by_original_id(id));
            if fort.is_some_and(|b| site.town.built().contains(b)) {
                0
            } else {
                MUST
            }
        }
        None => 0,
    };
    if !site.growing() {
        return must;
    }
    let slips = super::slips(site.rules);
    let added = (!slips).then(|| added_growth(site, building));
    let part = site.rules.towns();
    (0..part.indexes())
        .filter_map(|index| {
            let creature = part.index_creature(site.record, index)?;
            let n = added
                .as_ref()
                .map_or_else(|| i32::from(site.growth(index) > 0), |added| added[index]);
            (n > 0).then_some((creature, n))
        })
        .fold(must, |value, (creature, n)| {
            add_times(cost, &creature_costs(site.rules, creature), n);
            value.wrapping_add(ai(site.rules, creature).wrapping_mul(n))
        })
}

/// The special goal's hall and fort codes when it is to upgrade `site`'s town (goal 3; no human
/// test: `game` +0x1F89C, the town by its gate).
fn upgrade_goal(site: &Site<'_>) -> Option<(u8, u8)> {
    match conditions::goal(site.state) {
        Some(Goal::Upgrade { town, hall, fort }) if town == site.id => Some((hall, fort)),
        _ => None,
    }
}

/// A goal's code as the signed byte the original reads (`movsx`).
const fn signed(code: u8) -> i8 {
    i8::from_ne_bytes([code])
}

/// What `building` adds to each of `site`'s town's indexes a week (AI-QUIRK-1's fixed side of
/// survey §5.5 #23, AI-Q56): the growth (TWN-GRO-001, 16 bits as [`Site::growth`]) with it ever
/// built (`h3_towns::built_with`) less without, its requirements ever built in both.
fn added_growth(site: &Site<'_>, building: BuildingId) -> [i32; MAX_CREATURE_INDEXES] {
    let (core, part) = (site.rules.core(), site.rules.towns());
    let (faction, forbidden) = (site.town.faction(), site.town.forbidden());
    let requires = site
        .record
        .building(building)
        .map_or(BuildingSet::EMPTY, |b| b.requires);
    let without = Town::new(faction, site.town.built().union(requires), forbidden);
    let built = h3_towns::built_with(&without, part, building).unwrap_or(without.built());
    let with = Town::new(faction, built, forbidden);
    let growth = |town: &Town, index| {
        i32::from(short(h3_towns::growth(
            town,
            part,
            core,
            index,
            &site.inputs,
        )))
    };
    // The part's indexes (E09 T91d1); none past them.
    let mut added = [0; MAX_CREATURE_INDEXES];
    for (index, slot) in added.iter_mut().enumerate().take(part.indexes()) {
        *slot = growth(&with, index).wrapping_sub(growth(&without, index));
    }
    added
}

/// A hall's value (`ai_build_hall_value` 0x42B8B0): −1 under threat; else the gold weight times a
/// week of the hall's added gold ([`HALL_WEEKS`]), in double precision, plus 5 000 000 when the
/// special goal is to upgrade this town and the hall is at least the one its hall's code asks (the
/// original's 11 plus the code, a signed byte; 0x42B8D4 to 0x42B91D; CPU-SIM-013), truncated.
// rule: CPU-TWN-008, CPU-SIM-013
fn hall_value(site: &Site<'_>, original: u8) -> i32 {
    if site.threatened {
        return -1;
    }
    let must = upgrade_goal(site)
        .filter(|&(hall, _)| i32::from(original) >= i32::from(TOWN_HALL) + i32::from(signed(hall)))
        .map_or(0, |_| MUST);
    let week = HALL_WEEKS
        .get(usize::from(original - FIRST_HALL))
        .copied()
        .unwrap_or(0);
    site.gold_weight()
        .times(SignedX87::int(week))
        .plus(SignedX87::int(must.into()))
        .ftol()
}

/// The Silo's value (0x42AF68): seven days of the record's silo resources at the weights
/// (`ai_resources_value` 0x526C70 of `town_silo_income` 0x5C1280; 32 bits).
fn silo_value(site: &Site<'_>) -> i32 {
    let daily = by_resource(site.rules.core(), &site.record.silo);
    weighted_cost(site.weights, &daily).wrapping_mul(SILO_DAYS)
}

/// `amounts` by resource of the core (32 bits).
fn by_resource(core: &Ruleset, amounts: &[(ResourceId, u32)]) -> Vec<i32> {
    let mut by = vec![0_i32; core.resources().len()];
    for &(resource, amount) in amounts {
        by.get_mut(resource.index())
            .into_iter()
            .for_each(|slot| *slot = long(amount));
    }
    by
}

/// A horde's value (`ai_build_horde_value` 0x42B790) or, `upgraded`, its upgrade's
/// (`ai_build_horde_upgrade_value` 0x42B800; −1 while the horde stands, its caller's test): the
/// horde record's creature (`town_hordes` 0x6887A0: the level's creature, the upgrade's for an
/// upgraded horde) and growth (the base creature's `horde_growth`, which `horde_table_init` copies
/// to the upgrade's record; 16 bits); −1 for an excluded creature, and for a building without a
/// horde role (the original's has a record); else its cost times the growth into `cost` and its AI
/// value times the growth.
fn horde_value(site: &Site<'_>, building: BuildingId, upgraded: bool, cost: &mut [i32]) -> i32 {
    let horde = site
        .record
        .building(building)
        .and_then(|b| b.roles.horde)
        .and_then(|horde| {
            site.record
                .creatures
                .get(usize::from(horde.line).saturating_sub(1))
        })
        .and_then(|line| line.step(u8::from(upgraded)).map(|at| (line.base(), at)))
        .map(|(base, creature)| {
            let growth = site
                .rules
                .core()
                .creature(base)
                .map_or(0, |b| b.horde_growth);
            (creature, i32::from(short(growth)))
        })
        .filter(|&(creature, _)| !site.excludes(creature));
    horde.map_or(-1, |(creature, growth)| {
        add_times(cost, &creature_costs(site.rules, creature), growth);
        ai(site.rules, creature).wrapping_mul(growth)
    })
}

/// A dwelling's value (`ai_build_dwelling_value` 0x42B520) at `level` (0 to 6), the base of the
/// level's first line ([`TownRecord::first_line`], E09 T91d2b; SoD: line `level + 1`): −1 for an
/// excluded creature or a level without a line; g its creature's growth, from the week's fifth
/// day twice that plus the castle's part (`town_castle_growth` 0x5BF570: g with a standing
/// Castle, half with a Citadel); its cost times g into `cost`; its AI value times g (32 bits).
fn dwelling_value(site: &Site<'_>, level: usize, cost: &mut [i32]) -> i32 {
    let line = level_line(site.record, level).map(|(_, line)| line);
    let creature = line.map(CreatureLine::base).filter(|&c| !site.excludes(c));
    creature.map_or(-1, |creature| {
        let info = site.rules.core().creature(creature);
        let g = info.map_or(0, |info| i32::from(info.growth));
        let week = if site.growing() {
            let castle = match h3_towns::fort_level(site.town, site.rules.towns()) {
                FortLevel::Castle => g,
                FortLevel::Citadel => g / 2,
                FortLevel::None | FortLevel::Fort => 0,
            };
            g.wrapping_mul(2).wrapping_add(castle)
        } else {
            g
        };
        add_times(cost, &creature_costs(site.rules, creature), week);
        ai(site.rules, creature).wrapping_mul(week)
    })
}

/// An upgraded dwelling's value (`ai_build_upgrade_value` 0x42B5B0) at `level` (0 to 6), of the
/// level's first line ([`TownRecord::first_line`], E09 T91d2b), no exclusion test: n the base
/// index's available creatures (+0x16, 16 bits), from the week's fifth day plus its growth; the
/// two creatures' cost difference times n into `cost`; their AI value difference times n. A level
/// without a line or an upgrade is worth nothing (the original's record has one).
fn upgrade_value(site: &Site<'_>, level: usize, cost: &mut [i32]) -> i32 {
    // The town's counts by the part's index (E09 T91d1): the level's line's base.
    let found = level_line(site.record, level);
    let at = found.and_then(|(line, _)| site.rules.towns().index_of(line, 0));
    let mut n = i32::from(short(at.map_or(0, |at| site.town.available(at))));
    if site.growing() {
        n = n.wrapping_add(at.map_or(0, |at| site.growth(at)));
    }
    let creatures = found.map(|(_, line)| line);
    let base = creatures.map(CreatureLine::base);
    let upgrade = creatures.and_then(|line| line.step(1));
    base.zip(upgrade).map_or(0, |(base, upgrade)| {
        let (from, to) = (
            creature_costs(site.rules, base),
            creature_costs(site.rules, upgrade),
        );
        for (sum, (f, t)) in cost.iter_mut().zip(from.into_iter().zip(to)) {
            *sum = sum.wrapping_add(t.wrapping_sub(f).wrapping_mul(n));
        }
        ai(site.rules, upgrade)
            .wrapping_sub(ai(site.rules, base))
            .wrapping_mul(n)
    })
}

/// The first line of `record` of the original's creature level `level` (from 0: the dwellings'
/// building ids 30 + `level`, the upgrades' 37 + `level`), with its number (from 1); none for a
/// level without a line.
// stub: TWN-STUB-28 (a level of several lines read by its first)
fn level_line(record: &TownRecord, level: usize) -> Option<(u8, &CreatureLine)> {
    let line = record.first_line(u8::try_from(level + 1).ok()?)?;
    record
        .creatures
        .get(usize::from(line) - 1)
        .map(|creatures| (line, creatures))
}

/// A faction special's value (0x42B04D, the switch on the town's faction 0x42B4FC; survey §3.1):
/// the Rampart's Treasury (22) on the week's seventh day the player's gold times the gold weight
/// over 10 (double precision, truncated), its Mystic Pond (17) twice the mean weight; the Tower's
/// Lookout Tower (21) 100; the Necropolis's Necromancy Amplifier (21) 1 000 per hero of the
/// player's on the map of the Necromancer's class (9: not the Death Knights, survey §5.5 #24, a
/// slip behind AI-QUIRK-1; without the flag, the user's fixed side (AI-Q56), per such hero with
/// the Necromancy skill, whom the Amplifier raises), its Cover of Darkness (17) 10; under threat the Stronghold's Escape Tunnel
/// (17) 5 000 with a garrison hero, the Fortress's Glyphs of Fear (21) and Blood Obelisk (22) the
/// value of the town's upper bar (`army_value` of `town_garrison_army`) over 20 (toward zero);
/// anything else 0 (the Mage Guilds, the Tavern, the Shipyard, the Fort, the Marketplace, the
/// Blacksmith, the other specials: built only as a requirement).
fn special_value(site: &Site<'_>, original: u8) -> i32 {
    let adventure = site.state.adventure();
    match (site.town.faction().raw(), original) {
        (RAMPART, SPECIAL_22) if site.state.weekday(site.rules).get() == TREASURY_DAY => {
            let gold = site.rules.towns().params().map(|p| p.gold);
            let held = gold.and_then(|g| {
                trades::treasury(site.state, site.player)
                    .get(g.index())
                    .copied()
            });
            SignedX87::int(held.unwrap_or(0).into())
                .times(site.gold_weight())
                .over(SignedX87::int(TREASURY_SHARE))
                .map_or(0, SignedX87::ftol)
        }
        (RAMPART, SPECIAL_17) => site.mean.wrapping_mul(2),
        (TOWER, SPECIAL_21) => LOOKOUT,
        (NECROPOLIS, SPECIAL_21) => {
            let core = site.rules.core();
            let class = |hero| {
                site.state
                    .hero(hero)
                    .and_then(|details| core.hero_type(details.hero_type))
                    .map(|kind| kind.class.raw())
            };
            let skilled = |hero| {
                site.state.hero(hero).is_some_and(|details| {
                    details
                        .skills
                        .iter()
                        .any(|&(id, level)| id == NECROMANCY && level > 0)
                })
            };
            let slips = super::slips(site.rules);
            let mine = adventure.heroes().iter().filter(|h| h.owner == site.player);
            let necromancers = mine
                .filter(|h| {
                    if slips {
                        class(h.id) == Some(NECROMANCER)
                    } else {
                        skilled(h.id)
                    }
                })
                .count();
            AMPLIFIER.wrapping_mul(i32::try_from(necromancers).unwrap_or(i32::MAX))
        }
        (NECROPOLIS, SPECIAL_17) => COVER,
        (STRONGHOLD, SPECIAL_17) if site.threatened && adventure.town_hero(site.id).is_some() => {
            TUNNEL
        }
        (FORTRESS, SPECIAL_21 | SPECIAL_22) if site.threatened => {
            fight::value_of(site.rules, adventure.upper_bar(site.id)) / GARRISON_SHARE
        }
        _ => 0,
    }
}

/// What the score reads of the player besides the record: its treasury (+0x9C), its income
/// (+0x108), the record's weights (+0x60) and the towns the policy keeps marked (CPU-TWN-011).
pub(super) struct Purse<'p> {
    stock: Vec<i32>,
    income: Vec<i32>,
    weights: Vec<SignedX87>,
    who: (&'p GameState, &'p GameRuleset, PlayerId, &'p [TownId]),
}

impl<'p> Purse<'p> {
    /// `ctx`'s player's purse on the state now.
    pub(super) fn of(ctx: &'p Ctx<'_>) -> Self {
        let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
        Self {
            stock: trades::treasury(state, player),
            income: trades::income(state, rules, player),
            weights: ctx.record.weights(rules),
            who: (state, rules, player, ctx.kept),
        }
    }
}

/// A building's score (`ai_build_score` 0x42A150; CPU-TWN-009) of `value` at the chain's `cost`:
/// when a resource costs more than the stock and has no income, the market must pay it (the
/// purchase's balance, `trades::balance`, and the affordable count, `trades::affordable`, both
/// true; neither trades), else −1; then the value times 1 000 (32 bits: the victory's 5 000 000
/// wraps, survey §5.5 #22, a slip behind AI-QUIRK-1; without the flag in 64 bits, the quotient
/// held to 32) over the cost's worth at the record's weights (`weighted_cost`, truncated at each
/// step), an integer division toward zero; 0 where the original divides by 0 (a free chain, none
/// in the shipped data).
// rule: CPU-TWN-009
pub(super) fn score(purse: &Purse<'_>, record: &Record, value: i32, cost: &[i32]) -> i32 {
    let lacks = cost
        .iter()
        .zip(&purse.stock)
        .zip(&purse.income)
        .any(|((&c, &s), &i)| c > s && i == 0);
    let paid = !lacks
        || trades::balance(&purse.stock, record, (cost, 1)).is_some_and(|(mut balance, counts)| {
            trades::affordable(purse.who, (cost, &purse.stock), &mut balance, &counts)
        });
    if !paid {
        return -1;
    }
    let worth = weighted_cost(&purse.weights, cost);
    if super::slips(purse.who.1) {
        return value.wrapping_mul(SCALE).checked_div(worth).unwrap_or(0);
    }
    (i64::from(value) * i64::from(SCALE))
        .checked_div(worth.into())
        .map_or(0, held)
}

/// A 64-bit value held to 32 bits.
fn held(value: i64) -> i32 {
    i32::try_from(value.clamp(i32::MIN.into(), i32::MAX.into())).unwrap_or_default()
}

/// The day's build ([`choice`]): the town, the record's building, its original id and its own
/// cost by resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Choice {
    pub(super) town: TownId,
    pub(super) building: BuildingId,
    pub(super) original: u8,
    pub(super) cost: Vec<i32>,
}

/// The best building of `ctx`'s player's towns (`ai_town_build_choice` 0x42AE00 to 0x42B3F5;
/// CPU-TWN-010), `excluded` its creatures left out: for each of its towns in order not marked
/// built today ([`marked`]), each building with an original id a value ([`value`]; −1 when
/// forbidden, ever built or the Grail's); each building of value above 0 with its requirements not
/// ever built (the closure; any forbidden or without an original id drops it) scored ([`score`])
/// at the sum of its value's creatures' cost and every one's cost, the score (at least 0) added to
/// every one; then of the town's buildings buildable now ([`buildable_now`]) the one of the
/// highest score above 0, the first town's and the lowest id's on ties. None: nothing scores
/// above 0.
// rule: CPU-TWN-010
pub(super) fn choice(ctx: &Ctx<'_>, excluded: &[bool]) -> Option<Choice> {
    let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
    let (core, part) = (rules.core(), rules.towns());
    let purse = Purse::of(ctx);
    let record = &*ctx.record;
    let inputs = state.growth_inputs(rules);
    let resources = core.resources().len();
    let mut best: Option<(i32, Choice)> = None;
    let towns = towns_of(state, player)
        .filter_map(|id| state.towns().get(id).map(|t| (id, t)))
        .filter_map(|(id, t)| part.town(t.faction()).map(|r| (id, t, r)));
    for (id, town, faction) in towns {
        let now = buildable_now(state, rules, player, (id, town));
        if marked(state, ctx.kept, id) {
            continue;
        }
        let site = Site {
            state,
            rules,
            player,
            id,
            town,
            record: faction,
            inputs: inputs.get(id.index()).copied().unwrap_or_default(),
            threatened: record.towns.iter().any(|&(t, n)| t == id && n > 0),
            weights: &purse.weights,
            mean: record.mean,
            excluded,
        };
        let ids = by_original(faction);
        let cost = |building| {
            faction
                .building(building)
                .map_or(Vec::new(), |b| cost_of((core, part), town.faction(), b))
        };
        let mut values = [-1_i32; IDS as usize];
        let mut costs = vec![vec![0_i32; resources]; usize::from(IDS)];
        for &(original, building) in &ids {
            let allowed = !town.forbidden().contains(building);
            if allowed && !town.built().contains(building) && original != GRAIL {
                let at = usize::from(original);
                values[at] = value(&site, original, building, &mut costs[at]);
            }
        }
        let mut scores = [0_i32; IDS as usize];
        for &(original, building) in &ids {
            let at = usize::from(original);
            if values[at] <= 0 {
                continue;
            }
            let Some(chain) = chain(town, faction, building) else {
                continue;
            };
            for &(_, link) in &chain {
                add_times(&mut costs[at], &cost(link), 1);
            }
            let s = score(&purse, record, values[at], &costs[at]);
            if s < 0 {
                continue;
            }
            for &(link, _) in &chain {
                let slot = &mut scores[usize::from(link)];
                *slot = slot.wrapping_add(s);
            }
        }
        for &(original, building) in &ids {
            let s = scores[usize::from(original)];
            if now.contains(building) && best.as_ref().map_or(0, |(b, _)| *b) < s {
                let cost = cost(building);
                let choice = Choice {
                    town: id,
                    building,
                    original,
                    cost,
                };
                best = Some((s, choice));
            }
        }
    }
    best.map(|(_, choice)| choice)
}

/// The record's buildings with an original id below 44, by that id (`building_bits`' order).
fn by_original(record: &TownRecord) -> Vec<(u8, BuildingId)> {
    let mut ids = [None; IDS as usize];
    let buildings = (0..record.buildings.len())
        .filter_map(BuildingId::from_index)
        .zip(&record.buildings);
    for (id, building) in buildings {
        let slot = building
            .original_id
            .and_then(|o| ids.get_mut(usize::from(o)));
        slot.into_iter().for_each(|slot| *slot = Some(id));
    }
    (0..IDS)
        .zip(ids)
        .filter_map(|(original, id)| id.map(|id| (original, id)))
        .collect()
}

/// `building` of `town` (its faction's `record`) with its requirements not ever built (the
/// closure, as `building_requirements` 0x697798 holds it; 0x42B203 to 0x42B2C4), each as its
/// original id and the record's building; none when one is forbidden or has no original id.
fn chain(town: &Town, record: &TownRecord, building: BuildingId) -> Option<Vec<(u8, BuildingId)>> {
    let requires = record
        .building(building)
        .map_or(BuildingSet::EMPTY, |b| b.requires);
    let links = BuildingSet::EMPTY
        .with(building)
        .union(requires.difference(town.built()));
    links
        .iter()
        .map(|link| {
            let original = record.building(link).and_then(|b| b.original_id);
            original
                .filter(|_| !town.forbidden().contains(link))
                .map(|original| (original, link))
        })
        .collect()
}

/// The buildings `town` of `player` could build now, its day's mark aside (`town_buildable_now`
/// 0x5C0F20, which does not read the mark; CPU-STA-003, CPU-TWN-010): every building of its
/// record not ever built whose requirements are all ever built, that the hall's possible set holds
/// ([`crate::TownOffer::possible`]: not forbidden, not a Capitol while its owner holds one). Unlike
/// the hall's offer (`h3_towns::buildable`) it holds the Grail's building while it is not built
/// (no requirement; survey §5.5 #80) and a horde whose level's upgraded dwelling stands (the hall
/// offers its upgrade, TWN-BLD-003).
pub(super) fn buildable_now(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (id, town): (TownId, &Town),
) -> BuildingSet {
    let possible = state
        .town_offer(rules, player, id)
        .map_or(BuildingSet::EMPTY, |offer| offer.possible);
    let built = town.built();
    let record = rules.towns().town(town.faction());
    let buildings = record.map_or(&[][..], |r| &r.buildings[..]);
    let ready = (0..buildings.len())
        .filter_map(BuildingId::from_index)
        .zip(buildings)
        .filter(|&(id, b)| !built.contains(id) && b.requires.difference(built).is_empty())
        .fold(BuildingSet::EMPTY, |set, (id, _)| set.with(id));
    ready.intersection(possible)
}

/// A building's cost by resource as the original reads it (`building_cost` 0x5C1080; 32 bits) in
/// a town of `faction`: its own, but the Grail's building's (26), which reads past the faction's
/// row of `special_building_costs` 0x6A82DC: the next faction's building 17's (the Castle's the
/// Rampart's Mystic Pond), past the last faction's row `superseded_buildings` 0x6A8BB8's first
/// ([`GRAIL_COST_PAST`]; survey §5.5 #80, a slip ported as read; observed at T2k).
pub(super) fn cost_of(
    (core, part): (&Ruleset, &TownRuleset),
    faction: FactionId,
    building: &Building,
) -> Vec<i32> {
    if building.original_id != Some(GRAIL) {
        return by_resource(core, &building.cost);
    }
    let resources = core.resources().len();
    let next = FactionId::from_index(faction.index() + 1).and_then(|f| part.town(f));
    let read = next.map_or(GRAIL_COST_PAST.to_vec(), |record| {
        let special = record.building_by_original_id(SPECIAL_17);
        let pond = special.and_then(|b| record.building(b));
        pond.map_or(Vec::new(), |pond| by_resource(core, &pond.cost))
    });
    let mut cost = vec![0_i32; resources];
    for (slot, amount) in cost.iter_mut().zip(read) {
        *slot = amount;
    }
    cost
}

/// Whether the policy reads `town` as built in today (the town's +0x2): its day's mark
/// (TWN-BLD-004) or the second day it keeps ([`marks`], CPU-TWN-011) in `kept`.
pub(super) fn marked(state: &GameState, kept: &[TownId], town: TownId) -> bool {
    kept.contains(&town) || state.towns().get(town).is_some_and(Town::built_today)
}

/// The towns of `player` whose day's mark the policy keeps on the next day (CPU-TWN-011;
/// `E09-construction.md` §3: the original sets the mark to 2 below Hard for an owner whose team
/// has no human, and the new day counts it down by one): below Hard and with no human on its team,
/// its towns built in today, in order; else none. Read at its turn's end, after its last build.
// rule: CPU-TWN-011
pub(super) fn marks(state: &GameState, player: PlayerId) -> Vec<TownId> {
    if state.adventure().difficulty() >= HARD || team_has_human(state, player) {
        return Vec::new();
    }
    towns_of(state, player)
        .filter(|&town| state.towns().get(town).is_some_and(Town::built_today))
        .collect()
}

/// The middle's builds in progress (`ai_turn_middle` 0x428DD0 at 0x428E79: the excluded creatures
/// once, then `ai_town_build_choice` 0x42AE00 while it builds; CPU-TWN-010): an errand of the
/// turn's frame (CPU-TRN-006).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Builds {
    /// The excluded creatures ([`excluded`]), one flag per creature of the core.
    excluded: Vec<bool>,
    /// Where the builds stand.
    phase: Phase,
}

/// Where [`Builds`] stand.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Phase {
    /// The next choice.
    Choose,
    /// The choice paid with trades (`ai_pay_with_trades` 0x42A470 at 0x42B41C).
    Pay(Choice, Payment),
    /// The choice's tests and purchase.
    Buy(Choice),
    /// The weights recomputed after a build (`ai_resource_weights` 0x428740 at 0x42B4A7).
    Weigh,
}

impl Builds {
    /// The builds of `player`'s middle, the excluded creatures on the state now.
    pub(super) fn new(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Self {
        Self {
            excluded: excluded(state, rules, player),
            phase: Phase::Choose,
        }
    }

    /// The builds' next batch (CPU-TWN-010; `Errand::resume` gives it), false at their end: the
    /// choice ([`choice`]; none: the end), its payment's commands (`Payment`, its own cost and the
    /// count 1); then the purchase's tests: the town not marked meanwhile (a Marketplace the
    /// trades bought there), the halls, the Marketplace and the Silo payable from the treasury,
    /// every other with the recruit reserve (record +0x8) left over, and the engine's offer of
    /// the building (a horde the hall offers as its upgraded horde built as that, TWN-BLD-003);
    /// any failing: the end; else its `TownCommand::Build`, after which the weights are recomputed
    /// (CPU-STA-003) and the next choice follows. `town_buy`'s computer hook pays with trades once
    /// more (`ai_town_buy_hook` 0x526D20): the tests left the cost payable, so it trades nothing.
    // rule: CPU-TWN-010
    pub(super) fn next(&mut self, ctx: &mut Ctx<'_>, queue: &mut Vec<Step>) -> bool {
        match core::mem::replace(&mut self.phase, Phase::Choose) {
            Phase::Choose => {
                let Some(choice) = choice(ctx, &self.excluded) else {
                    return false;
                };
                self.phase = match Payment::start(ctx, choice.cost.clone(), 1) {
                    Some(payment) => Phase::Pay(choice, payment),
                    None => Phase::Buy(choice),
                };
                true
            }
            Phase::Pay(choice, mut payment) => {
                self.phase = if payment.next(ctx, queue) {
                    Phase::Pay(choice, payment)
                } else {
                    Phase::Buy(choice)
                };
                true
            }
            Phase::Buy(choice) => {
                let bought = buys(ctx, &choice);
                queue.extend(bought.map(|building| Step::Build(choice.town, building)));
                self.phase = Phase::Weigh;
                bought.is_some()
            }
            Phase::Weigh => {
                start::reweigh(ctx.record, ctx.state, ctx.rules, ctx.player);
                true
            }
        }
    }

    /// The builds as the encoding writes them: the excluded creatures (the core's count u32, then
    /// a flag u8 per creature, 0 or 1), then the phase (u8: 0 the
    /// choice, 1 the payment with its choice ([`Choice`]: the town u16, the building u8, its
    /// original id u8, its cost: its length u32, each i32) and the payment (`Payment::encode`), 2
    /// the purchase with its choice, 3 the weights).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.excluded.len());
        out.extend(self.excluded.iter().map(|&e| u8::from(e)));
        let choice = |out: &mut Vec<u8>, choice: &Choice| {
            out.extend_from_slice(&choice.town.raw().to_le_bytes());
            out.push(choice.building.raw());
            out.push(choice.original);
            write_ints(out, &choice.cost);
        };
        match &self.phase {
            Phase::Choose => out.push(0),
            Phase::Pay(c, payment) => {
                out.push(1);
                choice(out, c);
                payment.encode(out);
            }
            Phase::Buy(c) => {
                out.push(2);
                choice(out, c);
            }
            Phase::Weigh => out.push(3),
        }
    }

    /// The builds [`Self::encode`] wrote, if the bytes are theirs (a flag not 0 or 1, a building
    /// past a record's most, an original id past 43 refused).
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let count = reader.word()?;
        let mut excluded = Vec::new();
        for _ in 0..count {
            excluded.push(reader.flag()?);
        }
        let choice = |reader: &mut Reader<'_>| {
            let town = TownId::new(reader.take().map(u16::from_le_bytes)?);
            let [building] = reader.take()?;
            let building = BuildingId::from_index(building.into())?;
            let [original] = reader.take()?;
            let cost = read_ints(reader)?;
            (original < IDS).then_some(Choice {
                town,
                building,
                original,
                cost,
            })
        };
        let phase = match reader.take()? {
            [0] => Phase::Choose,
            [1] => {
                let c = choice(reader)?;
                Phase::Pay(c, Payment::decode(reader)?)
            }
            [2] => Phase::Buy(choice(reader)?),
            [3] => Phase::Weigh,
            _ => return None,
        };
        Some(Self { excluded, phase })
    }
}

/// The building the purchase of `choice` gives as a command (`ai_town_build_choice` 0x42B421 to
/// 0x42B498, `town_buy` 0x5BF3C0), if its tests pass: its town not marked ([`marked`]); a hall,
/// the Marketplace or the Silo payable from the treasury (`current_player_can_pay_building`
/// 0x461130), any other with the record's recruit reserve left over (0x42B46B: the reserve plus
/// the cost at most the stock, each resource); and the hall's offer payable for it or, for a horde
/// the hall offers as its upgraded horde, for that (`h3_towns::check_build`'s `OfferedAs`).
fn buys(ctx: &Ctx<'_>, choice: &Choice) -> Option<BuildingId> {
    let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
    let stock = trades::treasury(state, player);
    let at = |list: &[i32], r: usize| list.get(r).copied().unwrap_or(0);
    let whole = (FIRST_HALL..=LAST_PAID_WHOLE).contains(&choice.original);
    let reserve = if whole {
        &[][..]
    } else {
        &ctx.record.reserve[..]
    };
    let affordable = (0..choice.cost.len())
        .all(|r| at(reserve, r).wrapping_add(at(&choice.cost, r)) <= at(&stock, r));
    let town = state.towns().get(choice.town);
    let target = town.map(|town| {
        let offered = h3_towns::check_build(town, rules.towns(), choice.building, false, false);
        match offered {
            Err(h3_towns::TownCommandError::OfferedAs(upgrade)) => upgrade,
            _ => choice.building,
        }
    });
    let offer = state.town_offer(rules, player, choice.town);
    target
        .filter(|&b| offer.is_some_and(|o| o.payable.contains(b)))
        .filter(|_| affordable && !marked(state, ctx.kept, choice.town))
}
