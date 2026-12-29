//! The Seer's Hut's value and the computer's answer at the hut (E12 T18b; E12's increment 2
//! design note §27; E12 decisions 7, 54, `cross-lane`; survey
//! `docs/rules/surveys/E31-computer-player.md` §2.1, §3.5): `ai_seer_hut_value` 0x5735A0 for the
//! object value's class 83 (`AI-STUB-20`'s hut lifted), its reward's value `seer_reward_value`
//! 0x573A70, and the visit's computer branch at `seer_hut_ai_accept` 0x5738FF (`ADV-STUB-25`
//! lifted). The quest's check and price are [`super::super::quests`]' (CPU-PTH-005's halves,
//! CPU-OBJ-014).

use h3_adventure::{MapObject, Pos, RewardRecord};
use h3_heroes::ArtifactInstance;
use h3_kernel::arith::SignedX87;

use super::super::armies;
use super::super::artifacts;
use super::super::quests;
use super::super::towns::Asked;
use super::{
    SKILLS, backpack_full, learnable_spell, low16, luck_gain, morale_gain, next_level,
    resource_weight, single, weight,
};

/// The least a Seer's Hut the player has not visited is worth (0x5735C8: 20).
const UNSEEN: i32 = 20;

/// The value of a Seer's Hut, the static map's object `index`, to the asked hero
/// (`ai_seer_hut_value` 0x5735A0; CPU-OBJ-015): its reward's value ([`reward`]) taken first;
/// while the hero's owner has not visited the hut (its colour's bit, `QuestState::visited_by`)
/// that value and at least 20, whatever the quest asks and whether it is still held (the unseen
/// reward read: a hidden read, as the original's); visited, 0 for a quest no longer held, past its
/// deadline on the game's day or whose check the hero fails, else the reward's value less the
/// quest's price to the owner, in 32 bits ([`quests::checked`]). The fair player's world holds that
/// bit too (its view names a visited hut's seer, whatever became of the quest: ADV-VIS-006, E24
/// L9b), so a hut it finished is worth 0 to it in every week, as to the original's.
// rule: CPU-OBJ-015
pub(super) fn value(asked: Asked<'_, '_>, index: usize, pos: Pos) -> i32 {
    let adventure = asked.state().adventure();
    let reward = reward_of(asked, index);
    let visited = (adventure.quest(index)).is_some_and(|state| state.visited_by(asked.player()));
    if !visited && asked.record.left.at(pos).is_none() {
        return reward.max(UNSEEN);
    }
    quests::checked(asked, index).map_or(0, |price| reward.wrapping_sub(price))
}

/// Whether the computer completes the quest of the Seer's Hut at the static map's object `index`
/// its hero is asked about (`seer_hut_visit` 0x573670's computer branch, `seer_hut_ai_accept`
/// 0x5738FF; CPU-OBJ-015): the visit's own copy of [`value`]'s visited branch (the visit sets the
/// bit first, so the unvisited branch's at-least-20 is dead there): the quest still held, not past
/// its deadline and its check passed, and its reward's value less its price above 0, in 32 bits.
/// A hut without a reward is worth 0, so it is never completed but for a price below 0 (only one
/// that wraps, as [`quests::price`] says).
// rule: CPU-OBJ-015
pub(in crate::computer) fn accepts(asked: Asked<'_, '_>, index: usize) -> bool {
    let reward = reward_of(asked, index);
    quests::checked(asked, index).is_some_and(|price| reward.wrapping_sub(price) > 0)
}

/// The reward's value of the hut at `index` ([`reward`]), 0 for an object holding no quest.
fn reward_of(asked: Asked<'_, '_>, index: usize) -> i32 {
    let map = asked.state().adventure().map();
    let quest = map.objects().get(index).and_then(MapObject::quest);
    reward(asked, quest.and_then(|quest| quest.reward.as_ref()))
}

/// The value of a Seer's reward to the asked hero (`seer_reward_value` 0x573A70; CPU-OBJ-015), by
/// its one part (E12's increment 2 design note §22; the original's kinds 1 to 10, its switch
/// 0x573A89), every product and sum in 32 bits:
///
/// 1. experience `a`: `a` as an f32 times the hero's experience weight (+0x109), truncated (no
///    Learning, which the giving applies);
/// 2. spell points `a`: `a` times the hero's Knowledge gain (+0x486) over 20, toward 0;
/// 3. morale `a`: its gain (`ai_morale_gain_value` 0x527CF0);
/// 4. luck `a`: its gain (`ai_luck_gain_value` 0x527D80), *agent's call*: the original drops that
///    value and runs on into the resource case (`seer_reward_luck_fallthrough` 0x573B02), which
///    reads bytes the loader never wrote (`seer_load_luck_byte` 0x5747B8), a value set by the
///    objects loaded before that no engine can reproduce (E31 quirk candidate (a); no shipped luck
///    reward): a recorded deviation;
/// 5. `b` of resource `a`: `b` times the owner's weight of `a` (+0x128, double), truncated;
/// 6. `b` points of primary skill `a` (`b` the reward's byte, signed): Attack and Defense `b` as
///    an f32 times the experience weight times the experience to the hero's next level as an f32
///    (x87), truncated; Spell Power `b` times the hero's Spell Power gain (+0x47E), Knowledge `b`
///    times its Knowledge gain (+0x486);
/// 7. skill `a` at level `b`: [`skill`];
/// 8. artifact `a`: 0 with 64 artifacts in the hero's backpack, else its value to the owner
///    (`ai_artifact_value_to_player` 0x433AA0, CPU-ART-011: at least 10);
/// 9. spell `a`: as an offered spell's (`ai_seer_spell_value` 0x527AA0, a copy of
///    `ai_learnable_spell_value`; CPU-OBJ-009);
/// 10. `b` of creature `a`: its AI value (creature +0x40) times `b`'s low 16 bits, signed.
///
/// None, a reward of nothing, 0.
// rule: CPU-OBJ-015
pub(super) fn reward(asked: Asked<'_, '_>, reward: Option<&RewardRecord>) -> i32 {
    let Some(reward) = reward else {
        return 0;
    };
    let hero = &reward.hero;
    let gains = asked.values().spells;
    if hero.experience != 0 {
        single(word(hero.experience).into())
            .times(weight(asked))
            .ftol()
    } else if hero.mana != 0 {
        hero.mana.wrapping_mul(gains.knowledge) / 20
    } else if hero.morale != 0 {
        morale_gain(asked, hero.morale.into())
    } else if hero.luck != 0 {
        luck_gain(asked, hero.luck.into())
    } else if let Some(&(resource, amount)) = reward.resources.first() {
        resource_weight(asked, resource)
            .times(SignedX87::int(amount.into()))
            .ftol()
    } else if let Some((skill, &b)) = (hero.primary.iter().enumerate()).find(|&(_, &b)| b > 0) {
        let b = i32::from(b);
        match skill {
            0 | 1 => single(b.into())
                .times(weight(asked))
                .times(single(next_level(asked).into()))
                .ftol(),
            2 => b.wrapping_mul(gains.power),
            _ => b.wrapping_mul(gains.knowledge),
        }
    } else if let Some(&(id, level)) = hero.skills.first() {
        skill(asked, id, level)
    } else if let Some(&artifact) = hero.artifacts.first() {
        if backpack_full(asked) {
            return 0;
        }
        let weights = (asked.record, asked.hero.weights);
        let heroes = artifacts::players_heroes(
            asked.state(),
            asked.hero.rules,
            weights,
            (asked.player(), &[]),
        );
        artifacts::value_to_player(&heroes, ArtifactInstance::from(artifact))
    } else if let Some(&spell) = hero.spells.first() {
        learnable_spell(asked, spell)
    } else {
        reward.creatures.first().map_or(0, |stack| {
            let ai = armies::ai_value(asked.hero.rules, stack.creature);
            ai.wrapping_mul(low16(word(stack.count)).into())
        })
    }
}

/// A Seer's skill reward to the hero (`ai_seer_skill_value` 0x524630; CPU-OBJ-015), skill `id`
/// at `level`: 0 when the hero's level of it is already at least `level`; for a new skill 0 with
/// eight known or when the computer would not take it (`h3_heroes::computer_takes_new_skill`,
/// `ai_takes_new_secondary_skill` 0x524DD0); else its value (`h3_heroes::computer_skill_value`,
/// `ai_secondary_skill_value` 0x524690 with its flag set: the next level from the hero's,
/// whatever level the reward gives).
fn skill(asked: Asked<'_, '_>, id: h3_content::SkillId, level: u8) -> i32 {
    let known = asked.hero.skill(id);
    if known >= level {
        return 0;
    }
    let details = asked.fighter().details;
    let core = asked.hero.rules.core();
    let reads = super::visits::reads(asked);
    if known == 0
        && (details.skills.len() >= SKILLS
            || !h3_heroes::computer_takes_new_skill(details, core, &reads, id))
    {
        return 0;
    }
    h3_heroes::computer_skill_value(details, core, &reads, id)
}

/// A 32-bit unsigned value as the original's signed field holds it.
const fn word(value: u32) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

#[cfg(test)]
mod tests;
