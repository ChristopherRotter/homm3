//! The heroes leading the sides (ADR-0013; BAT-HER-001): what the battle checks of a battle
//! hero when it starts and the part of it the battle keeps.
//!
//! The battle takes a hero as given and checks only what its rules need to run soundly
//! (OPEN-QUESTIONS Q31): references of the ruleset, the size of the effects list, and values in
//! the ranges where the rules are defined. Values no real hero could have (attack 200) are
//! accepted; keeping a hero within the game's limits is the derivation's job (HER-BAT-001).

use core::num::NonZeroU32;

use h3_content::{
    Affects, CreatureFlag, CreatureSelector, CreatureStat, CreatureTypeId, FULL_BP, HeroTypeId,
    MAX_SKILL_LEVEL, SINGLE_PRECISION_RATES, SpellCategory, SpellScope,
};
use h3_content_battle::{BattleRuleset, CreatureType};
use h3_contracts::{
    BallistaControl, BattleEffect, BattleHero, BattleSide, CatapultControl, DamageBonuses,
    EffectSource, HeroSex, MAX_BATTLE_EFFECTS, Rate, StatOp, TentControl,
};
use h3_kernel::{CanonicalHash, FixedVec, StateHasher};

use crate::error::{HeroError, SetupError};
use crate::magic::{
    Defences, HeroMagic, MAX_OPENING_SPELLS, Masteries, Opening, SpellBonuses, SpellSet,
};
use crate::state::StackTraits;

/// What both sides see of a side's hero (ADR-0013 point 9, ADR-0014 point 8): identity, primary
/// skills, mana, its casts this round and which war machines the hero commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeroView {
    /// The hero type.
    pub hero_type: HeroTypeId,
    /// Attack.
    pub attack: u8,
    /// Defense.
    pub defense: u8,
    /// Spell power.
    pub power: u8,
    /// Knowledge.
    pub knowledge: u8,
    /// Spell points.
    pub mana: u16,
    /// Maximum spell points.
    pub max_mana: u16,
    /// Spells cast this round (BAT-MAG-001).
    pub casts: u8,
    /// The hero commands its side's Ballista (BAT-WAR-006); how it shoots is private.
    pub commands_ballista: bool,
    /// The hero commands its side's First Aid Tent (BAT-WAR-007); how it heals is private.
    pub commands_tent: bool,
    /// The hero commands its side's Catapult in a siege (Ballistics, BAT-SIE-011); its level is
    /// private.
    pub commands_catapult: bool,
    /// The hero carries a spell book (public, ADR-0014 point 8: the Master Genie's test reads it,
    /// BAT-MAG-050); the spells in it are private.
    pub spell_book: bool,
    /// The hero's sex where its map gave it one (`BattleHero.sex`, CLT-Q6): for viewers only, no
    /// rule reads it.
    pub sex: Option<HeroSex>,
}

/// What only the hero's own side sees of it (ADR-0013 point 9, ADR-0014 point 8;
/// `Observation::own_hero`): the values of its skills, its surrender discount, its funds and the
/// price of its surrender, its spell book, spell masteries and spell bonuses, and its hidden
/// magic (BAT-Q26): its casting limits, its stacks' resistance and spell defences, the
/// negation of immunities, its opening spells and its Eagle Eye. The other side learns the
/// limits and defences only from the casts it may not make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnHeroView {
    /// Tactics level, 0..=3 (BAT-TAC-001).
    pub tactics: u8,
    /// Damage bonuses of the side's strikes and the reduction of strikes against it
    /// (BAT-HER-004).
    pub damage: DamageBonuses,
    /// How the commanded Ballista shoots (BAT-WAR-006).
    pub ballista: Option<BallistaControl>,
    /// How the commanded First Aid Tent heals (BAT-WAR-007).
    pub tent: Option<TentControl>,
    /// How the commanded Catapult shoots: the hero's Ballistics level (BAT-SIE-011).
    pub catapult: Option<CatapultControl>,
    /// Discount on the price of the side's surrender, basis points (BAT-FLE-002).
    pub surrender_discount_bp: u16,
    /// What the side's owner can pay for a surrender (`BattleSetup.funds`).
    pub funds: u32,
    /// The price of the side's surrender now, if it may surrender at all (BAT-FLE-002); it may
    /// surrender now if its funds cover the price.
    pub surrender_price: Option<u32>,
    /// The spells in its spell book (none without a book; BAT-MAG-001).
    pub spell_book: SpellSet,
    /// Its mastery of each spell (BAT-MAG-002).
    pub masteries: Masteries,
    /// Its spell-damage bonuses (BAT-MAG-004).
    pub spell_bonuses: SpellBonuses,
    /// The resistance of its side's stacks to hostile spells, basis points (BAT-MAG-008;
    /// truncated from the single-precision value under quirk Q-0005).
    pub magic_resistance_bp: u32,
    /// Rounds added to the duration of its timed spells (HER-BAT-014).
    pub duration_bonus: u16,
    /// It forbids every cast in the battle (BAT-MAG-061; the Orb of Inhibition).
    pub no_casting: bool,
    /// The highest spell level it allows in the battle, if it limits them (BAT-MAG-062;
    /// Recanter's Cloak).
    pub level_limit: Option<u8>,
    /// What it adds to the immunity of the stacks it controls (BAT-MAG-063 to BAT-MAG-065).
    pub defences: Defences,
    /// It negates immunities and resistance (BAT-MAG-066; the Orb of Vulnerability).
    pub negates: bool,
    /// Its opening spells, in their order (BAT-MAG-068).
    pub opening: FixedVec<Opening, MAX_OPENING_SPELLS>,
    /// Whether its side's first activation, when it casts them, is still to come (BAT-MAG-068).
    pub opening_due: bool,
    /// Its Eagle Eye's chance to pick a spell at a cast of the enemy hero, percent (BAT-MAG-069;
    /// 0 without the skill).
    pub eagle_chance: u8,
    /// The spells its Eagle Eye may pick (BAT-MAG-069).
    pub eagle_spells: SpellSet,
    /// The spells its Eagle Eye picked so far (BAT-MAG-069; the outcome's `learned`).
    pub learned: SpellSet,
}

/// The part of a side's hero the battle keeps in its state. Later tasks add what their rules
/// read (damage bonuses, war-machine control, …) together with the rule. The state hash covers
/// the view's machine flags through `ballista` and `tent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HeroRecord {
    /// The public part.
    pub(crate) view: HeroView,
    /// Tactics level, 0..=3 (private to the side; the tactics phase it gives is public,
    /// BAT-TAC-001).
    pub(crate) tactics: u8,
    /// Damage bonuses of the side's strikes and reduction of the strikes against it
    /// (BAT-HER-004; private to the side).
    pub(crate) damage: DamageBonuses,
    /// The side commands its Ballista (Artillery, BAT-WAR-006; private to the side).
    pub(crate) ballista: Option<BallistaControl>,
    /// The side commands its First Aid Tent (First Aid, BAT-WAR-007; private to the side).
    pub(crate) tent: Option<TentControl>,
    /// The side commands its Catapult (Ballistics, BAT-SIE-011; the level private to the side).
    pub(crate) catapult: Option<CatapultControl>,
    /// The hero has a `NoRetreat` effect (Shackles of War): no side may retreat or surrender
    /// (BAT-FLE-001; public through the sides' options).
    pub(crate) no_retreat: bool,
    /// Discount on the price of the side's surrender, basis points (BAT-FLE-002; private).
    pub(crate) surrender_discount_bp: u16,
    /// What the side's owner can pay for a surrender (`BattleSetup.funds`, BAT-FLE-002; private).
    pub(crate) funds: u32,
    /// Spell book, masteries, spell bonuses and the spells cast (E04b; BAT-MAG-001 to 004).
    pub(crate) magic: HeroMagic,
}

/// Whether `side` may retreat (BAT-FLE-001): it has a hero, and no hero in the battle has a
/// `NoRetreat` effect (also against a side without a hero, batch 1b B6).
// rule: BAT-FLE-001
pub(crate) fn may_retreat(heroes: &[Option<HeroRecord>; 2], side: BattleSide) -> bool {
    heroes[side.index()].is_some() && !heroes.iter().flatten().any(|h| h.no_retreat)
}

/// The changes a hero's `StackStat` effects make to the statistics of a stack of creature `id`
/// (BAT-HER-005), in the order of [`CreatureStat::ALL`]: every effect whose creatures include `id`
/// adds its amount, or its share in basis points of the creature's own value (rounded up for
/// `PercentBp`, down for `PercentBpDown`). War machines keep their speed (batch 1b R8).
// rule: BAT-HER-005
pub(crate) fn stat_changes(
    ruleset: &BattleRuleset,
    hero: Option<&BattleHero>,
    (id, creature): (CreatureTypeId, &CreatureType),
) -> [i64; 6] {
    let own = |stat| match stat {
        CreatureStat::Attack => i64::from(creature.attack),
        CreatureStat::Defense => i64::from(creature.defense),
        CreatureStat::Speed => i64::from(creature.speed),
        CreatureStat::HitPoints => i64::from(creature.hit_points),
        CreatureStat::MinDamage => i64::from(creature.damage_min),
        CreatureStat::MaxDamage => i64::from(creature.damage_max),
    };
    let machine = creature.flags.contains(CreatureFlag::WarMachine);
    let mut changes = [0i64; 6];
    let effects = hero.map(|h| h.effects.as_slice()).unwrap_or_default();
    for effect in effects {
        let BattleEffect::StackStat {
            creatures,
            stat,
            op,
            amount,
        } = *effect
        else {
            continue;
        };
        if !creatures.matches(ruleset, id) || (machine && stat == CreatureStat::Speed) {
            continue;
        }
        let amount = i64::from(amount);
        let bp = i64::from(FULL_BP);
        let change = match op {
            StatOp::Add => amount,
            StatOp::PercentBp => -(-own(stat) * amount).div_euclid(bp),
            StatOp::PercentBpDown => (own(stat) * amount).div_euclid(bp),
        };
        // `CreatureStat::ALL` lists every statistic.
        let i = CreatureStat::ALL
            .iter()
            .position(|&s| s == stat)
            .unwrap_or_default();
        changes[i] += change;
    }
    changes
}

/// A stack's statistics as a battle starts it ([`stack_stats`]): the numbers its stats dialog
/// shows before any timed effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackStats {
    /// Attack.
    pub attack: u16,
    /// Defense.
    pub defense: u16,
    /// The damage range's low end, at most its high end.
    pub damage_min: u16,
    /// The damage range's high end.
    pub damage_max: u16,
    /// A creature's full hit points, at least 1.
    pub max_hp: u32,
    /// Speed.
    pub speed: u8,
}

/// The statistics of a stack of creature `id` (`creature` its row) led by `hero` as a battle
/// starts it, `native` its native-terrain bonus (BAT-TER-001: 1 on its native terrain, else 0):
/// the creature's attack and defense plus `native` and the hero's attack and defense
/// (BAT-HER-002), a war machine's damage times the hero's attack plus 1 (BAT-WAR-005), its speed
/// plus `native`, then each changed by the hero's statistic effects ([`stat_changes`],
/// BAT-HER-005) and kept in range (attack, defense, speed and damage at least 0, hit points at
/// least 1, the low damage at most the high). The original's `hero_bonuses_to_stack` 0x4E6120,
/// which the battle's stack setup (0x43D8B0) and the adventure map's creature dialog
/// (`creature_dialog_create` 0x5F3B50) both call: the map's with no terrain, `native` 0
/// (GAM-HER-004, E24 M6 T1b1: public for that).
// rule: BAT-HER-002, BAT-WAR-005, BAT-HER-005
pub fn stack_stats(
    ruleset: &BattleRuleset,
    hero: Option<&BattleHero>,
    (id, creature): (CreatureTypeId, &CreatureType),
    native: u8,
) -> StackStats {
    let (hero_attack, hero_defense) = hero.map_or((0, 0), |hero| (hero.attack, hero.defense));
    let machine_factor = if creature.flags.contains(CreatureFlag::WarMachine) {
        hero.map_or(1, |hero| u16::from(hero.attack) + 1)
    } else {
        1
    };
    let [attack, defense, speed, hit_points, min_damage, max_damage] =
        stat_changes(ruleset, hero, (id, creature));
    let damage_max = changed_u16(
        creature.damage_max.saturating_mul(machine_factor),
        max_damage,
    );
    let max_hp = changed(creature.hit_points.into(), hit_points, 1, u32::MAX.into());
    let speed = changed(
        creature.speed.saturating_add(native).into(),
        speed,
        0,
        u8::MAX.into(),
    );
    StackStats {
        attack: changed_u16(
            creature
                .attack
                .saturating_add(native.into())
                .saturating_add(hero_attack.into()),
            attack,
        ),
        defense: changed_u16(
            creature
                .defense
                .saturating_add(native.into())
                .saturating_add(hero_defense.into()),
            defense,
        ),
        damage_min: changed_u16(
            creature.damage_min.saturating_mul(machine_factor),
            min_damage,
        )
        .min(damage_max),
        damage_max,
        // Within `u32` after the clamp.
        max_hp: u32::try_from(max_hp).unwrap_or(u32::MAX),
        // Within `u8` after the clamp.
        speed: u8::try_from(speed).unwrap_or(u8::MAX),
    }
}

/// `value` changed by `delta`, kept within `min..=max` (BAT-HER-005).
fn changed(value: i64, delta: i64, min: i64, max: i64) -> i64 {
    value.saturating_add(delta).clamp(min, max)
}

/// A `u16` statistic changed by `delta`, kept within its type (BAT-HER-005).
fn changed_u16(value: u16, delta: i64) -> u16 {
    // Within `u16` after the clamp.
    u16::try_from(changed(value.into(), delta, 0, u16::MAX.into())).unwrap_or(u16::MAX)
}

/// A stack's traits and regeneration with its hero's trait effects (BAT-HER-006): for creature
/// `id`, a matching `NoRangePenalty` adds the traits `NO_DISTANCE_PENALTY` and `NO_WALL_PENALTY`
/// (the original's wall test exempts the side whose hero wears the Golden Bow or the Bow of the
/// Sharpshooter, the artifacts with this effect, BAT-SIE-008), a matching
/// `ShootWhenAdjacent` the trait `SHOOTS_WHEN_ADJACENT`, and the regeneration is the most hit
/// points of the matching `Regeneration` effects (0 without one).
// rule: BAT-HER-006
pub(crate) fn trait_effects(
    ruleset: &BattleRuleset,
    hero: Option<&BattleHero>,
    id: CreatureTypeId,
    mut traits: StackTraits,
) -> (StackTraits, u16) {
    let mut regeneration = 0;
    let effects = hero.map(|h| h.effects.as_slice()).unwrap_or_default();
    for effect in effects {
        match *effect {
            BattleEffect::Regeneration {
                creatures,
                hit_points,
            } if creatures.matches(ruleset, id) => regeneration = regeneration.max(hit_points),
            BattleEffect::NoRangePenalty { creatures } if creatures.matches(ruleset, id) => {
                traits = traits.with(StackTraits::NO_DISTANCE_PENALTY, true);
                // rule: BAT-SIE-008
                traits = traits.with(StackTraits::NO_WALL_PENALTY, true);
            }
            BattleEffect::ShootWhenAdjacent { creatures } if creatures.matches(ruleset, id) => {
                traits = traits.with(StackTraits::SHOOTS_WHEN_ADJACENT, true);
            }
            _ => {}
        }
    }
    (traits, regeneration)
}

/// The damage bonuses of `side` (none without a hero; BAT-HER-004).
pub(crate) fn damage(heroes: &[Option<HeroRecord>; 2], side: BattleSide) -> DamageBonuses {
    heroes[side.index()].map(|h| h.damage).unwrap_or_default()
}

/// How `side`'s hero commands its Ballista, if it does (BAT-WAR-006).
pub(crate) fn ballista(
    heroes: &[Option<HeroRecord>; 2],
    side: BattleSide,
) -> Option<BallistaControl> {
    heroes[side.index()].and_then(|h| h.ballista)
}

/// How `side`'s hero commands its First Aid Tent, if it does (BAT-WAR-007).
pub(crate) fn tent(heroes: &[Option<HeroRecord>; 2], side: BattleSide) -> Option<TentControl> {
    heroes[side.index()].and_then(|h| h.tent)
}

/// How `side`'s hero commands its Catapult, if it does (BAT-SIE-011).
pub(crate) fn catapult(
    heroes: &[Option<HeroRecord>; 2],
    side: BattleSide,
) -> Option<CatapultControl> {
    heroes[side.index()].and_then(|h| h.catapult)
}

impl CanonicalHash for HeroRecord {
    fn hash_into(&self, h: &mut StateHasher) {
        let v = &self.view;
        v.hero_type.hash_into(h);
        for value in [v.attack, v.defense, v.power, v.knowledge, self.tactics] {
            h.write_u8(value);
        }
        h.write_u16(v.mana);
        h.write_u16(v.max_mana);
        h.write_u8(v.casts);
        let d = &self.damage;
        for r in [d.ranged, d.melee, d.reduction] {
            hash_rate(h, r);
        }
        h.write_u8(u8::from(self.ballista.is_some()));
        if let Some(b) = self.ballista {
            // State hash v51 (E04c T7e): the Artillery level first.
            h.write_u8(b.level);
            h.write_u8(b.shots);
            h.write_u16(b.double_damage_chance_bp);
        }
        h.write_u8(u8::from(self.tent.is_some()));
        if let Some(t) = self.tent {
            hash_rate(h, t.heal_bonus);
        }
        // State hash v47 (E04c T6): the Catapult's control, 0 without.
        h.write_u8(self.catapult.map_or(0, |c| c.level));
        h.write_u8(u8::from(self.no_retreat));
        h.write_u16(self.surrender_discount_bp);
        h.write_u32(self.funds);
        self.magic.hash_into(h);
        h.write_bool(v.spell_book);
        // State hash v54 (CLT-Q6): the sex, 0 the hero type's own, 1 male, 2 female.
        h.write_u8(match v.sex {
            None => 0,
            Some(HeroSex::Male) => 1,
            Some(HeroSex::Female) => 2,
        });
    }
}

/// The morale and luck effects among `hero`'s, in their order: its morale and luck changes and
/// caps and its alignment groups, which the battle keeps with their sources for viewers
/// (`BattleState.morale_and_luck`; public, CLT-Q40, ADR-0013 point 9).
pub(crate) fn morale_and_luck(hero: &BattleHero) -> impl Iterator<Item = &BattleEffect> {
    hero.effects.iter().filter(|e| source(e).is_some())
}

/// The source of a morale or luck effect (a change, a cap, an alignment group); `None` for
/// another kind.
pub(crate) const fn source(effect: &BattleEffect) -> Option<EffectSource> {
    match *effect {
        BattleEffect::Morale { source, .. }
        | BattleEffect::Luck { source, .. }
        | BattleEffect::MoraleAtMost { source, .. }
        | BattleEffect::LuckAtMost { source, .. }
        | BattleEffect::AlignmentGroup { source, .. } => Some(source),
        _ => None,
    }
}

/// Hashes one of [`morale_and_luck`]'s effects (state hash v55, CLT-Q40): its kind (0 to 3 the
/// morale change, the luck change, the morale cap, the luck cap, each then its value and whose
/// stacks: 0 own, 1 enemy, 2 both; 4 an alignment group, then its factions), then its source:
/// 0 a skill and its level, 1 an artifact, 2 the specialty, 3 a visit's mark, 4 a building's
/// faction and index, 5 temporary.
pub(crate) fn hash_morale_and_luck(h: &mut StateHasher, effect: &BattleEffect) {
    let (kind, value, affects) = match *effect {
        BattleEffect::Morale {
            amount, affects, ..
        } => (0, amount, affects),
        BattleEffect::Luck {
            amount, affects, ..
        } => (1, amount, affects),
        BattleEffect::MoraleAtMost { value, affects, .. } => (2, value, affects),
        BattleEffect::LuckAtMost { value, affects, .. } => (3, value, affects),
        // An alignment group (the list holds no other kind).
        _ => (4, 0, Affects::Own),
    };
    h.write_u8(kind);
    if let BattleEffect::AlignmentGroup { factions, .. } = effect {
        h.write_len(factions.factions().len());
        factions.factions().iter().for_each(|f| f.hash_into(h));
    } else {
        h.write_i32(i32::from(value));
        h.write_u8(match affects {
            Affects::Own => 0,
            Affects::Enemy => 1,
            Affects::Both => 2,
        });
    }
    match source(effect).unwrap_or(EffectSource::Temporary) {
        EffectSource::Skill { skill, level } => {
            h.write_u8(0);
            skill.hash_into(h);
            h.write_u8(level);
        }
        EffectSource::Artifact(artifact) => {
            h.write_u8(1);
            artifact.hash_into(h);
        }
        EffectSource::Specialty => h.write_u8(2),
        EffectSource::Visit { mark } => {
            h.write_u8(3);
            h.write_u8(mark);
        }
        EffectSource::Building { faction, index } => {
            h.write_u8(4);
            faction.hash_into(h);
            h.write_u8(index);
        }
        EffectSource::Temporary => h.write_u8(5),
    }
}

/// Hashes one of a hero's rates: its basis points, then its single-precision value's bits (0
/// without; state hash v23).
pub(crate) fn hash_rate(h: &mut StateHasher, r: Rate) {
    h.write_u32(r.bp);
    h.write_u32(r.single.map_or(0, NonZeroU32::get));
}

/// Checks `side`'s hero for soundness and returns what the battle keeps of it, with the side's
/// `funds`.
// rule: BAT-HER-001
pub(crate) fn check(
    ruleset: &BattleRuleset,
    side: BattleSide,
    hero: &BattleHero,
    funds: u32,
) -> Result<HeroRecord, SetupError> {
    let invalid = |error| SetupError::InvalidHero { side, error };
    if ruleset.hero_type(hero.hero_type).is_none() {
        return Err(invalid(HeroError::UnknownHeroType));
    }
    if hero.tactics > MAX_SKILL_LEVEL {
        return Err(invalid(HeroError::TacticsLevel));
    }
    let reduction = hero.damage.reduction;
    // Positive binary32 patterns order as their values; 0x3f80_0000 is 1.
    if reduction.bp > FULL_BP.into() || reduction.single.is_some_and(|b| b.get() > 0x3f80_0000) {
        return Err(invalid(HeroError::DamageReduction));
    }
    if hero.war_machines.ballista.is_some_and(|b| {
        !(1..=MAX_SKILL_LEVEL).contains(&b.level)
            || b.shots == 0
            || b.double_damage_chance_bp > FULL_BP
    }) {
        return Err(invalid(HeroError::BallistaControl));
    }
    if hero
        .war_machines
        .catapult
        .is_some_and(|c| !(1..=MAX_SKILL_LEVEL).contains(&c.level))
    {
        return Err(invalid(HeroError::CatapultControl));
    }
    if hero.surrender_discount_bp > FULL_BP {
        return Err(invalid(HeroError::SurrenderDiscount));
    }
    if hero.effects.len() > MAX_BATTLE_EFFECTS {
        return Err(invalid(HeroError::TooManyEffects));
    }
    if hero
        .effects
        .iter()
        .filter_map(creature_of)
        .any(|c| ruleset.creature(c).is_none())
    {
        return Err(invalid(HeroError::UnknownCreature));
    }
    let faction_count = ruleset.factions().len();
    if hero
        .effects
        .iter()
        .filter_map(|e| match e {
            BattleEffect::AlignmentGroup { factions, .. } => Some(factions.factions()),
            _ => None,
        })
        .flatten()
        .any(|f| f.index() >= faction_count)
    {
        return Err(invalid(HeroError::UnknownFaction));
    }
    // CLT-Q40: the sources name what the ruleset knows; no rule reads them.
    let unknown_source = hero.effects.iter().filter_map(source).any(|s| match s {
        EffectSource::Skill { skill, level } => {
            ruleset.skill(skill).is_none() || !(1..=MAX_SKILL_LEVEL).contains(&level)
        }
        EffectSource::Artifact(artifact) => ruleset.artifact(artifact).is_none(),
        EffectSource::Building { faction, .. } => faction.index() >= faction_count,
        EffectSource::Specialty | EffectSource::Visit { .. } | EffectSource::Temporary => false,
    });
    if unknown_source {
        return Err(invalid(HeroError::EffectSource));
    }
    let magic = &hero.magic;
    let school_count = ruleset.spell_schools().len();
    let unknown_school = hero.effects.iter().any(|e| {
        matches!(e, BattleEffect::SpellDamage { scope: SpellScope::School(l), .. }
            if l.index() >= school_count)
    });
    if unknown_school {
        return Err(invalid(HeroError::UnknownSchool));
    }
    for (i, &(id, level)) in magic.masteries.iter().enumerate() {
        ruleset
            .spell(id)
            .ok_or_else(|| invalid(HeroError::UnknownSpell))?;
        if magic
            .masteries
            .get(..i)
            .unwrap_or_default()
            .iter()
            .any(|&(s, _)| s == id)
        {
            return Err(invalid(HeroError::DuplicateSpell));
        }
        if !(1..=MAX_SKILL_LEVEL).contains(&level) {
            return Err(invalid(HeroError::MasteryLevel));
        }
    }
    if hero.effects.iter().any(|e| match *e {
        BattleEffect::SpellDamage {
            scope: SpellScope::Spell(id),
            ..
        }
        | BattleEffect::SpellSpecialty { spell: id, .. }
        | BattleEffect::SpellImmunity { spell: id }
        | BattleEffect::OpeningSpell { spell: id, .. } => ruleset.spell(id).is_none(),
        _ => false,
    }) {
        return Err(invalid(HeroError::UnknownSpell));
    }
    // rule: BAT-MAG-068
    let bad_opening = hero.effects.iter().any(|e| match *e {
        BattleEffect::OpeningSpell {
            spell,
            mastery,
            power,
        } => {
            mastery > MAX_SKILL_LEVEL
                || power == 0
                || ruleset
                    .spell(spell)
                    .is_none_or(|s| !crate::magic::opens_with(ruleset, s, mastery))
        }
        _ => false,
    });
    if bad_opening {
        return Err(invalid(HeroError::OpeningSpell));
    }
    // rule: BAT-MAG-069
    if let Some(eagle) = &hero.magic.eagle_eye {
        if eagle.chance.bp > u32::from(FULL_BP)
            || eagle.chance.single.is_some_and(|b| b.get() > 0x3f80_0000)
        {
            return Err(invalid(HeroError::EagleEye));
        }
        for (i, &id) in eagle.spells.iter().enumerate() {
            let spell = ruleset
                .spell(id)
                .ok_or_else(|| invalid(HeroError::UnknownSpell))?;
            if eagle.spells.get(..i).unwrap_or_default().contains(&id) {
                return Err(invalid(HeroError::DuplicateSpell));
            }
            if spell.category == SpellCategory::Ability {
                return Err(invalid(HeroError::EagleEye));
            }
        }
    }
    let book = magic.spell_book.as_deref().unwrap_or_default();
    for (i, &id) in book.iter().enumerate() {
        let spell = ruleset
            .spell(id)
            .ok_or_else(|| invalid(HeroError::UnknownSpell))?;
        if book.get(..i).unwrap_or_default().contains(&id) {
            return Err(invalid(HeroError::DuplicateSpell));
        }
        if spell.category == SpellCategory::Ability {
            return Err(invalid(HeroError::NotAHeroSpell));
        }
    }
    Ok(HeroRecord {
        view: HeroView {
            hero_type: hero.hero_type,
            attack: hero.attack,
            defense: hero.defense,
            power: hero.power,
            knowledge: hero.knowledge,
            mana: magic.mana,
            max_mana: magic.max_mana,
            casts: 0,
            commands_ballista: hero.war_machines.ballista.is_some(),
            commands_tent: hero.war_machines.tent.is_some(),
            commands_catapult: hero.war_machines.catapult.is_some(),
            spell_book: hero.magic.spell_book.is_some(),
            sex: hero.sex,
        },
        tactics: hero.tactics,
        damage: hero.damage,
        ballista: hero.war_machines.ballista,
        tent: hero.war_machines.tent,
        catapult: hero.war_machines.catapult,
        no_retreat: hero.effects.contains(&BattleEffect::NoRetreat),
        surrender_discount_bp: hero.surrender_discount_bp,
        funds,
        magic: HeroMagic::of(hero, ruleset.quirks().is_enabled(SINGLE_PRECISION_RATES))
            .map_err(invalid)?,
    })
}

/// The creature type an effect names, if any.
fn creature_of(effect: &BattleEffect) -> Option<CreatureTypeId> {
    let selector = match effect {
        BattleEffect::StackStat { creatures, .. }
        | BattleEffect::Regeneration { creatures, .. }
        | BattleEffect::NoRangePenalty { creatures }
        | BattleEffect::ShootWhenAdjacent { creatures } => creatures,
        BattleEffect::Morale { .. }
        | BattleEffect::Luck { .. }
        | BattleEffect::MoraleAtMost { .. }
        | BattleEffect::LuckAtMost { .. }
        | BattleEffect::NoRetreat
        | BattleEffect::AlignmentGroup { .. }
        | BattleEffect::SpellDamage { .. }
        | BattleEffect::SpellSpecialty { .. }
        | BattleEffect::MagicResistance { .. }
        | BattleEffect::SpellDuration { .. }
        | BattleEffect::NoCasting
        | BattleEffect::SpellLevelLimit { .. }
        | BattleEffect::SpellImmunity { .. }
        | BattleEffect::SpellLevelImmunity { .. }
        | BattleEffect::MindImmunity
        | BattleEffect::NegateImmunities
        | BattleEffect::OpeningSpell { .. } => return None,
    };
    match selector {
        CreatureSelector::Creature(c) => Some(*c),
        CreatureSelector::All | CreatureSelector::Flag(_) => None,
    }
}
