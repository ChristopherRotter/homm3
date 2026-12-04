//! The computer's values of a hero's secondary skills (E31 T2e, AI-Q36; survey
//! `docs/rules/surveys/E31-computer-player.md` §2.4): `ai_secondary_skill_value` 0x524690 with
//! its flag set, whose switch is the level-up's evaluation in `h3_heroes::choice` (one
//! implementation with the setup's path, ADR-0030 point 6; CPU-SKL-001), fed by [`reads`]; a
//! magic school's value (`ai_school_value` 0x524D20, [`school_value`]) and a University's
//! (`ai_university_value` 0x525BF0, [`university_value`]). Nothing here changes the hero: the
//! original writes the school's level into it and back, the port values a changed copy (ADR-0030
//! point 4). Since E31 T4b the level-up's choice (`ai_level_up_choice` 0x52BBD0 with its flag set,
//! [`level_up_choice`], CPU-SKL-004).

use h3_content::{CreatureFlag, MAX_HERO_SKILLS, MAX_SKILL_LEVEL, SkillId};
use h3_content_battle::Ability;
use h3_heroes::{
    Choice, ComputerReads, LevelUp, Offers, computer_skill_value, computer_takes_new_skill,
    counted_worth,
};
use h3_kernel::arith::SignedX87;

use super::fight::Fighter;
use super::spells::{self, SpellGains};
use super::start::Record;
use crate::{GameRuleset, GameState};

/// The original's ids of the four magic schools, Fire to Earth (0x524690's cases 14 to 17).
const SCHOOLS: [u16; 4] = [14, 15, 16, 17];

/// A skill's first level, Basic (the level a hero learns a new skill at).
const BASIC: u8 = 1;

/// The gold a University's value asks the player for when asked to (0x525C17: 2 000).
const UNIVERSITY_GOLD: i32 = 2000;

/// The value of the magic school `school` to `hero` (`ai_school_value` 0x524D20; CPU-SKL-002):
/// the best value of every kind of its spells (`CasterRecord::best`) with the school one level
/// higher, or when it lacks the school at Expert with AI-QUIRK-1 (a new school counts at Expert at
/// once: survey §5.5 #17, the slip), at Basic without it, less the best value now (32 bits).
// rule: CPU-SKL-002
pub(super) fn school_value(
    state: &GameState,
    rules: &GameRuleset,
    hero: Fighter<'_>,
    school: SkillId,
) -> i32 {
    let battle = rules.battle();
    let all = spells::every_kind();
    let now = spells::record(state, rules, hero).best(battle, all);
    let mut raised = hero.details.clone();
    match raised.skills.iter_mut().find(|(skill, _)| *skill == school) {
        Some((_, level)) => *level = level.wrapping_add(1),
        None if super::slips(rules) => raised.skills.push((school, MAX_SKILL_LEVEL)),
        None => raised.skills.push((school, BASIC)),
    }
    let raised = Fighter {
        on_map: hero.on_map,
        details: &raised,
    };
    spells::record(state, rules, raised)
        .best(battle, all)
        .wrapping_sub(now)
}

/// What the flag-set path of the skill value reads of `hero` (0x524690's flag set; CPU-SKL-001):
/// its army counted (`h3_heroes::counted_worth`), its spell values per unit `gains` (its +0x47E
/// and +0x486, as the computer last wrote them: [`super::start`]'s record), its owner's gold
/// weight (the start's `Record::weights` at the market's cost resource, the base pack's gold;
/// 0 without the market), each school's [`school_value`] where the switch reaches it (a school
/// below Expert, known or with a free skill slot; else 0, which nothing reads), the Ballista
/// (a worn war machine that shoots) and the First Aid Tent (one with `first_aid`) it wears, and
/// the map's terrain shares.
pub(super) fn reads(
    state: &GameState,
    rules: &GameRuleset,
    hero: Fighter<'_>,
    gains: &SpellGains,
    start: &Record,
) -> ComputerReads {
    let (core, battle) = (rules.core(), rules.battle());
    let details = hero.details;
    let gold = rules.adventure().params().market().map(|m| m.cost());
    let gold_weight = gold
        .and_then(|g| start.weights(rules).get(g.index()).copied())
        .unwrap_or(SignedX87::ZERO);
    let level = |skill: SkillId| {
        details
            .skills
            .iter()
            .find(|&&(s, _)| s == skill)
            .map_or(0, |&(_, l)| l)
    };
    let reached = |skill: SkillId| {
        let l = level(skill);
        l < MAX_SKILL_LEVEL && (l > 0 || details.skills.len() < MAX_HERO_SKILLS)
    };
    let schools = SCHOOLS.map(|raw| {
        let skill = SkillId::from_raw(raw);
        if reached(skill) {
            school_value(state, rules, hero, skill)
        } else {
            0
        }
    });
    let machines = h3_heroes::war_machines(details, core);
    let ballista = machines.iter().any(|&c| {
        battle
            .creature(c)
            .is_some_and(|c| c.flags.contains(CreatureFlag::Shooter))
    });
    let tent = machines.iter().any(|&c| {
        battle
            .abilities(c)
            .iter()
            .any(|a| matches!(a, Ability::FirstAid { .. }))
    });
    ComputerReads {
        worth: counted_worth(core, &hero.on_map.army),
        power_gain: gains.power,
        knowledge_gain: gains.knowledge,
        gold_weight,
        schools,
        ballista,
        tent,
        shares: state.adventure().map().terrain_shares(),
    }
}

/// A University's value to `hero` (`ai_university_value` 0x525BF0; CPU-SKL-003) offering
/// `skills`, with the flag-set path's `reads` ([`reads`]): 0 when it knows the most skills, or
/// with its owner's `treasury` (by resource; the gold's test) while that holds less than 2 000
/// gold (the market's cost resource); else the sum (32 bits) of the flag-set skill values
/// (`h3_heroes::computer_skill_value`) of the offered skills its class may get (a weight above
/// 0), it lacks and it would take (`h3_heroes::computer_takes_new_skill`). With AI-QUIRK-1 all of
/// them count though the gold may buy one (survey §5.5 #20, the slip); without it the most it may
/// learn, the best first and only those above 0: no more than its free skill slots and, with the
/// gold's test, than 2 000 gold apiece buys ([`bought`]).
// rule: CPU-SKL-003
pub(super) fn university_value(
    rules: &GameRuleset,
    hero: Fighter<'_>,
    reads: &ComputerReads,
    (skills, treasury): (&[SkillId], Option<&[i32]>),
) -> i32 {
    let (core, details) = (rules.core(), hero.details);
    let Some(room) = MAX_HERO_SKILLS
        .checked_sub(details.skills.len())
        .filter(|&n| n > 0)
    else {
        return 0;
    };
    let mut buys = room;
    if let Some(treasury) = treasury {
        let gold = rules.adventure().params().market().map(|m| m.cost());
        let stock = gold
            .and_then(|g| treasury.get(g.index()).copied())
            .unwrap_or(0);
        if stock < UNIVERSITY_GOLD {
            return 0;
        }
        buys = room.min(usize::try_from(stock / UNIVERSITY_GOLD).unwrap_or(room));
    }
    let class = core
        .hero_type(details.hero_type)
        .and_then(|h| core.hero_class(h.class));
    let weighed = |skill: SkillId| {
        class.is_some_and(|c| c.skill_weights.iter().any(|&(s, w)| s == skill && w > 0))
    };
    let lacks = |skill: SkillId| details.skills.iter().all(|&(s, _)| s != skill);
    let values = skills
        .iter()
        .copied()
        .filter(|&skill| {
            weighed(skill) && lacks(skill) && computer_takes_new_skill(details, core, reads, skill)
        })
        .map(|skill| computer_skill_value(details, core, reads, skill));
    if super::slips(rules) {
        return values.fold(0_i32, i32::wrapping_add);
    }
    bought(values.collect(), buys)
}

/// The sum of the `buys` best of `values` above 0 (the University's without AI-QUIRK-1): the best
/// taken one by one, the first of equals (no sort, ADR-0003 §9).
fn bought(mut values: alloc::vec::Vec<i32>, buys: usize) -> i32 {
    let mut sum = 0_i32;
    for _ in 0..buys {
        let best =
            values
                .iter()
                .enumerate()
                .fold(
                    None,
                    |best: Option<(usize, i32)>, (at, &value)| match best {
                        Some((_, top)) if top >= value => best,
                        _ => Some((at, value)),
                    },
                );
        let Some((at, value)) = best.filter(|&(_, value)| value > 0) else {
            break;
        };
        sum = sum.wrapping_add(value);
        values.swap_remove(at);
    }
    sum
}

/// [`university_value`] with the gold's test on the game's treasury when `gold_test` (the tests').
#[cfg(test)]
pub(super) fn university_tested(
    state: &GameState,
    rules: &GameRuleset,
    hero: Fighter<'_>,
    reads: &ComputerReads,
    (skills, gold_test): (&[SkillId], bool),
) -> i32 {
    let treasury: alloc::vec::Vec<i32> = state
        .treasury(hero.on_map.owner)
        .unwrap_or_default()
        .iter()
        .map(|&amount| i32::from_ne_bytes(amount.to_ne_bytes()))
        .collect();
    university_value(
        rules,
        hero,
        reads,
        (skills, gold_test.then_some(&treasury[..])),
    )
}

/// The computer's choice between a level-up's two offers for its hero `hero`
/// (`ai_level_up_choice` 0x52BBD0 with its flag set, as `hero_level_up` 0x4DA720 calls it for a
/// computer player's hero; CPU-SKL-004), its owner's turn `record` the reads' (its last: the
/// original's record lives on into the other players' turns, survey §4.6): the hero seen with the
/// level's primary skill raised (as `HeroChange::GainLevel` raises it, before the original
/// chooses), its spell gains the record's ([`reads`] on that hero); with both offers known or both
/// new the one of the higher `computer_skill_value`, the first on a tie; else the new one when
/// `computer_takes_new_skill` takes it, else the advance. One offer or none: the first, which
/// learns the one.
// rule: CPU-SKL-004
pub(super) fn level_up_choice(
    state: &GameState,
    rules: &GameRuleset,
    hero: Fighter<'_>,
    level_up: &LevelUp,
    record: &Record,
) -> Choice {
    let Offers::Two(first, second) = level_up.offers else {
        return Choice::First;
    };
    let core = rules.core();
    let mut raised = hero.details.clone();
    let at = level_up.primary.index();
    let most = core.hero_params().map_or(u8::MAX, |p| p.primary_max);
    raised.primary[at] = raised.primary[at].saturating_add(1).min(most);
    let id = hero.on_map.id;
    let gains = record
        .heroes
        .binary_search_by_key(&id, |&(h, _)| h)
        .map_or(SpellGains::default(), |i| record.heroes[i].1.spells);
    let raised_hero = Fighter {
        on_map: hero.on_map,
        details: &raised,
    };
    let reads = reads(state, rules, raised_hero, &gains, record);
    let known = |skill: SkillId| {
        raised
            .skills
            .iter()
            .any(|&(s, level)| s == skill && i8::from_ne_bytes([level]) > 0)
    };
    if known(first) == known(second) {
        let value = |skill| computer_skill_value(&raised, core, &reads, skill);
        return if value(first) < value(second) {
            Choice::Second
        } else {
            Choice::First
        };
    }
    let (new, taken, kept) = if known(first) {
        (second, Choice::Second, Choice::First)
    } else {
        (first, Choice::First, Choice::Second)
    };
    if computer_takes_new_skill(&raised, core, &reads, new) {
        taken
    } else {
        kept
    }
}
