//! The computer's fight estimate (E31 T2c; survey `docs/rules/surveys/E31-computer-player.md`
//! §2.2): `ai_army_fight_sim` 0x427330, what a fight of one of its heroes is worth in army-value
//! units, on the simulated combat of `h3_battle::estimate` (AI-Q34), with Necromancy after a win
//! (`sim_necromancy` 0x426DF0), the experience's value (`ai_experience_value` 0x527710) and the
//! enemy's value by its owner (`ai_difficulty_blend` 0x428710). It changes nothing. Since T2d
//! beside it the town's capture estimate of the turn's start (`ai_town_capture_sim` 0x428410,
//! [`captures`]), the first caller of the simulated combat outside the tests.
//!
//! Since T7d the hero's own factor is its class's aggression and its draws' ([`Factors`],
//! CPU-SIM-014): one pair per hero type, drawn once a game and kept with the memory's record.
//!
//! The fight estimate's callers are the values (T2h's object value) and the danger map (T2i,
//! `super::plan`).

use alloc::vec::Vec;
use core::cell::RefCell;

use h3_adventure::{HeroOnMap, Pos, army_value};
use h3_battle::estimate::{self, EstimateHero, Ground};
use h3_content::{CreatureTypeId, FULL_BP, SpellId};
use h3_contracts::{ArmyStack, BattleHero, FortLevel, PlayerId, TownId};
use h3_heroes::{
    BattleBonuses, HeroDetails, Necromancy, available_spells, derive_battle_hero,
    gained_experience, max_mana, necromancy, next_level_experience,
};
use h3_kernel::Rng;
use h3_kernel::arith::{DOUBLE_BITS, SINGLE_BITS, SignedX87, X87};

use super::conditions::{self, MUST};
use crate::conditions::{Goal, Loss};
use crate::{GameRuleset, GameState};

/// A lost fight's value (0x4274B4).
pub(super) const LOST: i32 = -1_000_000_000;

/// The computer's price of a hero (`hero_price` 0x67814C): the experience value's base.
const HERO_PRICE: i64 = 2500;

/// The army slots the original's army record holds (Necromancy's loop, `army_add_stack`).
const SLOTS: u8 = 7;

/// The enemy's factor by the difficulty when a human owns either hero or the town
/// (`ai_human_enemy_factor` 0x6604D0, quarters): 0.5, 0.5, 1.0, 1.25, 1.25.
const HUMAN_ENEMY: [u32; 5] = [2, 2, 4, 5, 5];

/// The enemy's factor among computers and neutrals (0x42738E: 1.25, in quarters).
const COMPUTER_ENEMY: u32 = 5;

/// The capture estimate's factors, in quarters (0x4284F4: the attacker's 1.25, 0x428506: the
/// garrison's 0.75; f64 constants pushed whole).
const CAPTURE_FACTORS: (u32, u32) = (5, 3);

/// Necromancy's bonus on its share (0x426E1D: the f32 0.02).
const NECROMANCY_BONUS: u32 = 0x3CA3_D70A;

/// A hero's two draws (0x4D890A: `random_between(75, 100)`; 0x4D8935: `random_between(100, 125)`):
/// what its class's aggression is multiplied with, then divided by.
const DRAWS: [(u8, u8); 2] = [(75, 100), (100, 125)];

/// A hero class's aggression in hundredths when no pack names it.
const PLAIN: u16 = 100;

/// The heroes' draws of their fight factors (the original's hero +0x47A, H3API's
/// aiAggressiveness; CPU-SIM-014): a pair per hero type ([`DRAWS`]) in the core's order, empty
/// before the memory's first turn. `hero_reset` 0x4D8720 draws them for every hero record of a new
/// game ([`Self::draw`]), hired and unhired alike, one record a type; no rule of the game reads
/// one, so they are the policy's, kept with the record of its memory ([`super::start::Record`])
/// from its first turn's start on, whoever owns the hero then: a hero hired later has its pair
/// already, a dismissed one keeps it.
///
/// The fight estimate reads the asking hero's alone, always the computer's own; its enemy fights
/// at `enemy_factor`. So neither variant ever wants another player's value, and the pairs of the
/// heroes the computer does not own say nothing about the game: each computer's memory drew its
/// own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Factors(pub(super) Vec<[u8; 2]>);

impl Factors {
    /// The new game's draws (0x4D890A to 0x4D8967, once per hero record in the types' order as
    /// `game_reset` 0x4BF2C5 resets them): each type's two in a row from `rng`.
    // rule: CPU-SIM-014
    pub(super) fn draw(rules: &GameRuleset, rng: &mut Rng) -> Self {
        let mut one = |(low, high): (u8, u8)| {
            u8::try_from(rng.range_inclusive(low.into(), high.into())).unwrap_or(high)
        };
        let types = rules.core().hero_types().iter();
        Self(types.map(|_| DRAWS.map(&mut one)).collect())
    }

    /// Whether `pair` is a type's two draws, each within its bounds ([`DRAWS`]).
    pub(super) fn drawn(pair: [u8; 2]) -> bool {
        (pair.iter().zip(DRAWS)).all(|(draw, (low, high))| (low..=high).contains(draw))
    }

    /// The factor of `hero` (+0x47A, an f32; 0x4D8919 to 0x4D8967): f32(the first draw × its
    /// class's aggression, an f32) / the second draw, stored as an f32. 1.0 without its pair (no
    /// turn started: no estimate of a turn asks one).
    // rule: CPU-SIM-014
    pub(super) fn of(&self, rules: &GameRuleset, hero: &HeroDetails) -> X87 {
        let pair = self.0.get(hero.hero_type.index());
        let class = rules.core().hero_type(hero.hero_type).map(|ty| ty.class);
        let hundredths = class
            .and_then(|class| rules.adventure().class_aggression(class))
            .unwrap_or(PLAIN);
        let aggression = X87::ratio(hundredths.into(), 100, SINGLE_BITS);
        pair.zip(aggression)
            .and_then(|(&[times, over], aggression)| {
                X87::int(times.into())
                    .times(aggression)
                    .round(SINGLE_BITS)
                    .over(X87::int(over.into()))
            })
            .map_or(X87::ONE, |factor| factor.round(SINGLE_BITS))
    }
}

/// A hero in a fight: its place and army on the map and its details.
#[derive(Debug, Clone, Copy)]
pub(super) struct Fighter<'a> {
    /// The hero on the map (its owner and army).
    pub(super) on_map: &'a HeroOnMap,
    /// Its details (its skills, artifacts, spells, level).
    pub(super) details: &'a HeroDetails,
}

/// The other side of a fight the computer estimates (`ai_army_fight_sim`'s edx and its
/// arguments): an enemy hero, its army (a hero's, a monster's, a guard's, a garrison's) and the
/// town the fight is at.
#[derive(Debug, Clone, Copy)]
pub(super) struct Opponent<'a> {
    /// The enemy hero, if one fights.
    pub(super) hero: Option<Fighter<'a>>,
    /// The army it fights with.
    pub(super) army: &'a [ArmyStack],
    /// The town whose walls the hero faces, if any.
    pub(super) town: Option<TownId>,
}

/// The enemy's factor (CPU-SIM-012): with a human owner of either hero or of the town the
/// difficulty's from `ai_human_enemy_factor` (the computer underestimates humans below Expert),
/// else 1.25.
// rule: CPU-SIM-012
fn enemy_factor(difficulty: u8, human: bool) -> X87 {
    let quarters = if human {
        HUMAN_ENEMY
            .get(usize::from(difficulty))
            .copied()
            .unwrap_or(COMPUTER_ENEMY)
    } else {
        COMPUTER_ENEMY
    };
    X87::ratio(quarters, 4, DOUBLE_BITS).unwrap_or(X87::ONE)
}

/// The weight of a colour's value by its owner (`ai_difficulty_blend` 0x428710 with the weights
/// `ai_turn_start_values` 0x527960 sets each turn; CPU-SIM-012): 0 for none; for a human
/// (`human` true) −0.4 (f32) on Easy, else (d + 1) / 4; for a computer 1.0 on Easy, else
/// 0.75 − d / 4.
// rule: CPU-SIM-012
pub(super) fn blend(difficulty: u8, human: Option<bool>) -> SignedX87 {
    let d = i64::from(difficulty);
    match (human, difficulty) {
        (None, _) => SignedX87::ZERO,
        (Some(true), 0) => SignedX87::from_f32_bits(0xBECC_CCCD),
        (Some(true), _) => SignedX87::int(d + 1)
            .over(SignedX87::int(4))
            .unwrap_or(SignedX87::ZERO),
        (Some(false), 0) => SignedX87::int(1),
        (Some(false), _) => SignedX87::int(3 - d)
            .over(SignedX87::int(4))
            .unwrap_or(SignedX87::ZERO),
    }
}

/// What one experience point is worth to a hero (`ai_experience_value` 0x527710; CPU-SIM-012):
/// (f32(2 500) + f32(its army's value after the fight)) / f32(40 × the experience to its next
/// level), in double precision; none when that is 0 (the original's infinity).
// rule: CPU-SIM-012
pub(super) fn experience_value(value: i32, next: u32) -> Option<SignedX87> {
    let f32_of = |n: i64| SignedX87::int(n).round(SINGLE_BITS);
    let gap = i32::from_ne_bytes(next.wrapping_mul(40).to_ne_bytes());
    f32_of(HERO_PRICE)
        .plus(f32_of(value.into()))
        .over(f32_of(gap.into()))
}

/// The experience the defeat of `army` gives (`army_experience_points` 0x4CA3B0 without a hero):
/// each stack's count times its creature's hit points, in 32 bits.
fn experience_points(rules: &GameRuleset, army: &[ArmyStack]) -> i32 {
    army.iter().fold(0_i32, |sum, stack| {
        let hit_points = rules
            .battle()
            .creature(stack.creature)
            .map_or(0, |c| c.hit_points);
        let count = i32::from_ne_bytes(stack.count.to_ne_bytes());
        sum.wrapping_add(count.wrapping_mul(i32::from_ne_bytes(hit_points.to_ne_bytes())))
    })
}

/// An army's value as the original sums it (`army_value` 0x44AC80, 32 bits).
pub(super) fn value_of(rules: &GameRuleset, army: &[ArmyStack]) -> i32 {
    i32::try_from(army_value(rules.core(), army)).unwrap_or(i32::MAX)
}

/// The creatures a winner's Necromancy raises from `enemy` (`sim_necromancy` 0x426DF0;
/// CPU-SIM-011), `share` its Necromancy (`hero_necromancy_power`, f32), `raised` the creature and
/// `raised_hp` its hit points, `hit_points` the hit points of a creature: nothing without a share
/// above 0; else with p = f32(share + 0.02), over the enemy's stacks as the army holds them,
/// ftol(f32(min(the creature's hit points, the raised creature's) × count) × p / f32(the raised
/// creature's)), at most the count; the sum, at least 1.
// rule: CPU-SIM-011
fn necromancy_raises(
    share: X87,
    raised_hp: u32,
    enemy: &[ArmyStack],
    hit_points: impl Fn(CreatureTypeId) -> u32,
) -> Option<u32> {
    if share == X87::ZERO {
        return None;
    }
    let p = share
        .plus(X87::from_f32_bits(NECROMANCY_BONUS))
        .round(SINGLE_BITS);
    let own = X87::int(raised_hp.into()).round(SINGLE_BITS);
    let sum = enemy.iter().fold(0_u32, |sum, stack| {
        let hp = hit_points(stack.creature).min(raised_hp);
        let health = X87::int(u64::from(hp.wrapping_mul(stack.count))).round(SINGLE_BITS);
        let raised = health.times(p).over(own).map_or(0, X87::trunc);
        sum.wrapping_add(u32::try_from(raised).unwrap_or(u32::MAX).min(stack.count))
    });
    Some(sum.max(1))
}

/// Adds `count` creatures of `creature` to `army` (`army_add_stack` 0x44ACE0 with no slot): to
/// its stack of the creature, else to its first empty slot; nothing without either.
fn add_stack(army: &mut Vec<ArmyStack>, creature: CreatureTypeId, count: u32) {
    if let Some(stack) = army.iter_mut().find(|s| s.creature == creature) {
        stack.count = stack.count.saturating_add(count);
        return;
    }
    let empty = (0..SLOTS).find(|&slot| army.iter().all(|s| s.slot != slot));
    empty.into_iter().for_each(|slot| {
        army.push(ArmyStack {
            slot,
            creature,
            count,
        });
    });
}

/// A win's value before the enemy's (0x427547; CPU-SIM-012): the experience's value less the
/// value lost (`before` less `after`, 32 bits); a net loss under a quarter of `before` counts 0.
// rule: CPU-SIM-012
fn settle(gained: i32, before: i32, after: i32) -> i32 {
    let lost = before.wrapping_sub(after);
    let net = gained.wrapping_sub(lost);
    if net < 0 && lost.wrapping_mul(4) < before {
        0
    } else {
        net
    }
}

/// The winner's Necromancy into its survivors (`sim_necromancy` 0x426DF0; CPU-SIM-011): its
/// share (`hero_necromancy_power`: its single-precision value, else its basis points as an f32)
/// raises [`necromancy_raises`] of its creature from `enemy`, added to `survivors`
/// ([`add_stack`]); nothing without Necromancy.
// rule: CPU-SIM-011
fn raise_into(
    rules: &GameRuleset,
    survivors: &mut Vec<ArmyStack>,
    necromancy: Option<Necromancy>,
    enemy: &[ArmyStack],
) {
    let battle = rules.battle();
    let hit_points = |c| battle.creature(c).map_or(0, |c| c.hit_points);
    necromancy.into_iter().for_each(|n| {
        let share = n
            .share
            .single
            .map(core::num::NonZeroU32::get)
            .map(X87::from_f32_bits)
            .unwrap_or(X87::ratio(n.share.bp, FULL_BP.into(), SINGLE_BITS).unwrap_or(X87::ZERO));
        let raised = necromancy_raises(share, hit_points(n.creature), enemy, hit_points);
        raised
            .into_iter()
            .for_each(|count| add_stack(survivors, n.creature, count));
    });
}

/// What a fighter's battle reads of it: its battle hero (no visit bonuses) with its maximum
/// spell points (HER-MAN-001: the caster record's mana, E31 T2e; the simulated combat reads the
/// points it has) and its available spells.
pub(super) fn battle_hero(rules: &GameRuleset, fighter: Fighter<'_>) -> (BattleHero, Vec<SpellId>) {
    let core = rules.core();
    let details = fighter.details;
    let mut hero = derive_battle_hero(details, BattleBonuses::NONE, core)
        .unwrap_or(BattleHero::new(details.hero_type));
    hero.magic.max_mana = max_mana(details, core);
    (hero, available_spells(details, core).unwrap_or_default())
}

/// The battle tile `pos` as the simulated combat reads it (`sim_combat_start` 0x423EE0's
/// `tile_special_ground` 0x4FCE20): its special ground's battlefield and an anti-magic garrison;
/// the quick battle's too (GAM-BAT-018).
pub(crate) fn ground(state: &GameState, rules: &GameRuleset, pos: Pos) -> Ground {
    let adventure = state.adventure();
    Ground {
        battlefield: adventure
            .special_ground(rules.adventure(), pos)
            .and_then(|key| rules.battle().battlefield_by_key(key.as_str())),
        no_casting: adventure.anti_magic(rules.adventure(), pos),
    }
}

/// The walls of `town` (`sim_side_walls` 0x424790 reads the town's fort): its fort level, none
/// without a town or for one the store lacks; the quick battle's too (GAM-BAT-018).
pub(crate) fn walls(state: &GameState, rules: &GameRuleset, town: Option<TownId>) -> FortLevel {
    let town = town.and_then(|town| state.towns().get(town));
    town.map_or(FortLevel::None, |town| {
        h3_towns::fort_level(town, rules.towns())
    })
}

/// Whether an enemy hero would take `town` (`ai_town_capture_sim` 0x428410; CPU-STA-005), `army`
/// its army and `reads` its hero's battle reads ([`battle_hero`]): a simulated combat
/// ([`estimate::run`]) of the army, its factor 1.25, with its hero, facing the town's walls,
/// against the army in the town's upper bar (`town_garrison_army` 0x5C1460: its garrison hero's,
/// else its garrison), its factor 0.75, with no hero (a garrison hero's skills and spells do not
/// enter), both on the town's entrance (its special ground and anti-magic garrison); true when the
/// hero's side keeps a strength above 0. No draws.
// rule: CPU-STA-005
pub(super) fn captures(
    state: &GameState,
    rules: &GameRuleset,
    (army, reads): (&[ArmyStack], EstimateHero<'_>),
    town: TownId,
) -> bool {
    let adventure = state.adventure();
    let ground = adventure
        .map()
        .town_entrance(town)
        .map_or(Ground::default(), |pos| ground(state, rules, pos));
    let quarters = |q| X87::ratio(q, 4, DOUBLE_BITS).unwrap_or(X87::ONE);
    let (attacker, defender) = CAPTURE_FACTORS;
    let battle = rules.battle();
    let walls = walls(state, rules, Some(town));
    let mut a = estimate::side(
        battle,
        army,
        quarters(attacker),
        (Some(reads), None),
        walls,
        ground,
    );
    let garrison = adventure.upper_bar(town);
    let mut b = estimate::side(
        battle,
        garrison,
        quarters(defender),
        (None, Some(reads)),
        FortLevel::None,
        ground,
    );
    estimate::run(battle, &mut a, &mut b);
    a.strength() > 0
}

/// What one hero's reads were asked for already, each by `K`, all it depends on beside them:
/// computed once for the hero in its state.
#[derive(Debug)]
pub(super) struct Once<K, V = i32>(RefCell<Vec<(K, V)>>);

impl<K, V> Default for Once<K, V> {
    fn default() -> Self {
        Self(RefCell::default())
    }
}

impl<K, V: Clone> Once<K, V> {
    /// The value of the key `is` knows: the one kept, else `value`'s, kept by `key`.
    pub(super) fn of(
        &self,
        is: impl Fn(&K) -> bool,
        key: impl FnOnce() -> K,
        value: impl FnOnce() -> V,
    ) -> V {
        let mut kept = None;
        if let Some((_, value)) = self.0.borrow().iter().find(|(k, _)| is(k)) {
            kept = Some(value.clone());
        }
        kept.unwrap_or_else(|| {
            let value = value();
            self.0.borrow_mut().push((key(), value.clone()));
            value
        })
    }
}

/// The fights of one hero in one state against armies without a hero or a town ([`fight`]), by the
/// tile's ground and the army: a guard's own value asks its fight again, and on the fair player's
/// world the groups its player knows by one word are alike.
pub(super) type Fights = Once<(Ground, Vec<ArmyStack>)>;

/// What a fight of `hero` against `army`, which no hero leads and no town holds, on `pos` is worth
/// to the computer ([`fight`]), `fights` the hero's estimated so far.
pub(super) fn fight_army(
    state: &GameState,
    rules: &GameRuleset,
    (hero, factors, fights): (Fighter<'_>, &Factors, &Fights),
    army: &[ArmyStack],
    pos: Pos,
) -> i32 {
    let ground = ground(state, rules, pos);
    fights.of(
        |(on, of)| *on == ground && of == army,
        || (ground, army.to_vec()),
        || {
            let opponent = Opponent {
                hero: None,
                army,
                town: None,
            };
            fight(state, rules, (hero, factors), opponent, Some(pos))
        },
    )
}

/// What a fight of `hero` against `opponent` on `tile` is worth to the computer
/// (`ai_army_fight_sim` 0x427330; CPU-SIM-012): a simulated combat ([`estimate::run`]) of the
/// hero's army, its factor its own of `factors` ([`Factors::of`], CPU-SIM-014; halved, a double,
/// for the hero the special goal is to defeat, goal 5), facing the town's walls, against the
/// opponent's army with its hero, its factor [`enemy_factor`] (a human owner of either hero or of the town); the tile's
/// special ground and anti-magic garrison for both. A loss is [`LOST`]. A win: the enemy army's
/// experience points (no hero's 500) grown by the hero's Learning (`gained_experience`, HER-EXP-001)
/// times their value ([`experience_value`] of the hero's surviving army, truncated), with its
/// Necromancy's creatures added to the survivors ([`necromancy_raises`], from the enemy's whole
/// army; its share with its owner's towns' part since E09 T69a, TWN-NEC-001), [`settle`]d against the value lost; with an enemy hero or a town, plus the enemy
/// army's value times [`blend`] of its owner (the town's, else the hero's; truncated); with an
/// enemy hero, plus 5 000 000 when it is the hero the special goal is to defeat and the goal
/// counts for the hero's owner, the current player ([`conditions::counts`]), and plus 5 000 000
/// when it is the hero whose loss is the scenario's (loss 1), each in 32 bits (CPU-SIM-013).
// rule: CPU-SIM-012, CPU-SIM-013, CPU-SIM-014
pub(super) fn fight(
    state: &GameState,
    rules: &GameRuleset,
    (hero, factors): (Fighter<'_>, &Factors),
    opponent: Opponent<'_>,
    tile: Option<Pos>,
) -> i32 {
    let adventure = state.adventure();
    let difficulty = adventure.difficulty();
    let town_owner = opponent.town.and_then(|town| {
        let map = adventure.map();
        map.town_object(town)
            .and_then(|index| adventure.owner(index))
    });
    let human = |player| state.human(player).unwrap_or(false);
    // A town's owner, none for a neutral one, else the hero's (0x427577).
    let owner = if opponent.town.is_some() {
        town_owner
    } else {
        opponent.hero.map(|h| h.on_map.owner)
    };
    let any_human = human(hero.on_map.owner)
        || opponent.hero.is_some_and(|h| human(h.on_map.owner))
        || town_owner.is_some_and(human);
    let aggressiveness = factors.of(rules, hero.details);
    // The goal's hero fights at half its factor (0x42739F to 0x4273BE: an f64 times 0.5).
    let own_factor = if conditions::goal(state) == Some(Goal::Hero(Some(hero.on_map.id))) {
        aggressiveness.times(X87::ratio(1, 2, DOUBLE_BITS).unwrap_or(X87::ONE))
    } else {
        aggressiveness
    };
    let enemy = enemy_factor(difficulty, any_human);
    let fort = walls(state, rules, opponent.town);
    let ground = tile.map_or(Ground::default(), |pos| ground(state, rules, pos));
    let (own, own_spells) = battle_hero(rules, hero);
    let theirs = opponent.hero.map(|h| battle_hero(rules, h));
    let own = EstimateHero {
        hero: &own,
        spells: &own_spells,
    };
    let other = theirs
        .as_ref()
        .map(|(hero, spells)| EstimateHero { hero, spells });
    let battle = rules.battle();
    let army = &hero.on_map.army;
    let mut a = estimate::side(battle, army, own_factor, (Some(own), other), fort, ground);
    let mut b = estimate::side(
        battle,
        opponent.army,
        enemy,
        (other, Some(own)),
        FortLevel::None,
        ground,
    );
    estimate::run(battle, &mut a, &mut b);
    if a.strength() == 0 {
        return LOST;
    }
    let mut survivors = a.survivors(army);
    let points = u32::try_from(experience_points(rules, opponent.army)).unwrap_or(0);
    let grown = gained_experience(hero.details, rules.core(), points);
    let grown = SignedX87::int(grown.into()).round(SINGLE_BITS);
    let next = next_level_experience(hero.details, rules.core());
    let gained = experience_value(value_of(rules, &survivors), next)
        .map_or(i32::MIN, |v| v.times(grown).ftol());
    // rule: TWN-NEC-001
    let towns = crate::town::necromancy::points(state, rules, Some(hero.on_map.owner));
    let raising = necromancy(hero.details, rules.core(), towns);
    raise_into(rules, &mut survivors, raising, opponent.army);
    let value = settle(gained, value_of(rules, army), value_of(rules, &survivors));
    if opponent.hero.is_none() && opponent.town.is_none() {
        return value;
    }
    let weight = blend(difficulty, owner.map(human));
    let worth = SignedX87::int(value_of(rules, opponent.army).into()).round(SINGLE_BITS);
    let value = worth
        .times(weight)
        .plus(SignedX87::int(value.into()).round(SINGLE_BITS))
        .ftol();
    opponent.hero.map_or(value, |enemy| {
        value.wrapping_add(conditions_must(state, hero.on_map.owner, enemy.on_map))
    })
}

/// The scenario's musts of fighting `enemy` for `player`, the current player (0x4275BB to
/// 0x42760C; CPU-SIM-013): 5 000 000 when it is the hero the special goal is to defeat (goal 5)
/// and the goal counts for `player` ([`conditions::counts`]), plus 5 000 000 when its loss is the
/// scenario's (loss 1); in 32 bits.
// rule: CPU-SIM-013
fn conditions_must(state: &GameState, player: PlayerId, enemy: &HeroOnMap) -> i32 {
    let goal = conditions::goal(state) == Some(Goal::Hero(Some(enemy.id)))
        && conditions::counts(state, player);
    let loss = conditions::loss(state) == Some(Loss::Hero(Some(enemy.id)));
    [goal, loss]
        .into_iter()
        .filter(|&met| met)
        .fold(0_i32, |sum, _| sum.wrapping_add(MUST))
}

#[cfg(test)]
mod tests;
