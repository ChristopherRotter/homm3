//! The artifacts' arrangement (E31 T3f; survey `docs/rules/surveys/E31-computer-player.md` §3.3,
//! "The artifact exchange"): a hero's value as equipped (`ai_hero_equipped_value` 0x433C60,
//! [`equipped`], CPU-ART-012) with its stacks' morale and luck (`army_stack_morale` 0x44B100,
//! `army_stack_luck` 0x44B3C0, read whole at T3f), and the arrangement of one hero's artifacts
//! after a gain (`ai_artifact_received` 0x433B40, [`received`], CPU-ART-013): its worn artifacts
//! whose removal raises its value into its backpack (`ai_hero_shed_artifacts` 0x433BB0), then each
//! backpack artifact, from the last, offered to its positions (`ai_artifact_offer` 0x433E20).
//!
//! The original takes artifacts off and puts them on as it values them; the port plays the same
//! on a copy of the hero's details and gives the human's moves that leave each artifact where the
//! original leaves it (`Manage::Artifact`, HER-ART-005), in the original's order: a worn artifact
//! shed goes to the end of the backpack; a backpack artifact put on goes to its position, the one
//! it displaces to the end of the backpack first. Equipping Titan's Thunder on trial gives the
//! original's hero a Spell Book that its removal leaves (`hero_equip_artifact` 0x4E2A64, survey
//! §5.5 #85): the copy is valued without it, and no move gives it.
//!
//! Not here: the two heroes' exchange (`ai_heroes_artifact_exchange` 0x433FE0), the town visit's
//! (`AI-STUB-36`: the human's town screen moves no artifact between its two heroes, an asymmetry,
//! AI-Q50) and the meeting's (`ai_meeting` 0x525DC0, increment 4); the arrangement after the
//! other gains (`AI-STUB-37`).

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use h3_adventure::HeroOnMap;
use h3_battle::estimate::{change_value, luck_values, morale_values};
use h3_content::{ArtifactTypeId, CreatureFlag, CreatureTypeId, HeroEffect, Ruleset};
use h3_content_battle::{Ability, SpellAiKind, SpellAiKinds};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{ArtifactInstance, ArtifactPlace, HeroDetails, Position};
use h3_kernel::arith::{DOUBLE_BITS, SINGLE_BITS, SignedX87, X87};

use super::armies::{self, ANGELIC_ALLIANCE, Army};
use super::artifacts::{self, SLIP, Valued};
use super::errand::Step;
use super::fight::Fighter;
use super::spells;
use super::start::Record;
use super::towns;
use crate::{GameRuleset, GameState};

/// The Spirit of Oppression (the original's 84): a positive morale of the wearer's stacks is 0
/// (0x44B242).
const SPIRIT_OF_OPPRESSION: ArtifactTypeId = ArtifactTypeId::from_raw(84);

/// The positions of a slot the arrangement walks (the original's 17 positions 0 to 16: four misc
/// positions, SoD's fifth, 18, never; the spell book's, 17, never).
const PER_SLOT: usize = 4;

/// The AI kinds of the equipped value's first best spell (the mask `0xF8000`): every kind but the
/// map's spells'.
const BATTLE_KINDS: [SpellAiKind; 5] = [
    SpellAiKind::Damage,
    SpellAiKind::DamageOnce,
    SpellAiKind::DamageAll,
    SpellAiKind::Effect,
    SpellAiKind::Stacks,
];

/// Whether `details` wear `artifact`, alone or as a part of a worn combination
/// (`hero_wears_artifact` 0x4D91F0).
fn wears(core: &Ruleset, details: &HeroDetails, artifact: ArtifactTypeId) -> bool {
    details.worn.iter().flatten().any(|item| {
        item.artifact == artifact
            || core
                .artifact(item.artifact)
                .is_some_and(|a| a.parts.contains(&artifact))
    })
}

/// The least morale or luck `creature`'s battle abilities give it (the Minotaurs' morale 1, the
/// original's 78 and 79 at 0x44B227; the Halfling's luck 1, its 138 at 0x44B44B).
fn least(rules: &GameRuleset, creature: CreatureTypeId, morale: bool) -> Option<i32> {
    rules
        .battle()
        .abilities(creature)
        .iter()
        .find_map(|ability| match (morale, *ability) {
            (true, Ability::MinimumMorale { value }) | (false, Ability::MinimumLuck { value }) => {
                Some(i32::from(value))
            }
            _ => None,
        })
}

/// A stack's morale (`army_stack_morale` 0x44B100 with no special ground and its clamp; read at
/// T3f; CPU-ART-012): 0 for a creature without morale (flag 0x20000); else `base` (the hero's own
/// morale and the army's base, `stack_base_morale` 0x44AE60), at least the creature's least
/// morale, 0 when positive and the hero wears the Spirit of Oppression, held to −3..3.
fn stack_morale(rules: &GameRuleset, creature: CreatureTypeId, base: i32, spirit: bool) -> i32 {
    if armies::has(rules, creature, CreatureFlag::NoMorale) {
        return 0;
    }
    let mut morale = least(rules, creature, true).map_or(base, |at_least| base.max(at_least));
    if spirit && morale > 0 {
        morale = 0;
    }
    morale.clamp(-3, 3)
}

/// A stack's luck (`army_stack_luck` 0x44B3C0 with no special ground and its clamp; read at T3f;
/// CPU-ART-012): the hero's own luck (`stack_base_luck` 0x44B2D0 with no enemy: 0 with the
/// Hourglass of the Evil Hour, as [`Valued::luck`] holds it), at least the creature's least luck,
/// held to −3..3.
fn stack_luck(rules: &GameRuleset, creature: CreatureTypeId, luck: i32) -> i32 {
    least(rules, creature, false)
        .map_or(luck, |at_least| luck.max(at_least))
        .clamp(-3, 3)
}

/// `hero_attack_defense_factor` 0x4E5400: √((1 + 0.05 D)(1 + 0.05 A)) of the hero's Attack A
/// and Defense D (`h3_heroes::attack_defense`, 0 to 99), each term in double precision, the root
/// stored as a float (as ADV-MON-007's power reads it).
fn attack_defense_factor(details: &HeroDetails, core: &Ruleset) -> X87 {
    let (attack, defense) = h3_heroes::attack_defense(details, core);
    let twentieth = X87::ratio(1, 20, DOUBLE_BITS).unwrap_or(X87::ZERO);
    let term = |skill: u8| X87::int(skill.into()).times(twentieth).plus(X87::ONE);
    term(defense)
        .times(term(attack))
        .round(DOUBLE_BITS)
        .sqrt()
        .round(SINGLE_BITS)
}

/// The value of the hero of `v` as equipped (`ai_hero_equipped_value` 0x433C60; CPU-ART-012),
/// `alliance` whether any of its owner's heroes wears the Angelic Alliance
/// (`player_hero_wears_artifact` with 129): per stack in slot order its AI value times its count
/// (32 bits) times (1 + the value of its luck from 0, stored as a double) times (1 + the value
/// of its morale from 0) (`ai_luck_change` 0x435960, `ai_morale_change` 0x435830, the slip as
/// read: [`SLIP`]), added to the sum and truncated at each stack; the sum stored as a float,
/// times the attack and defense factor, truncated; plus the best values of its spells of the
/// battle's kinds and of the map's (`ai_best_spell_value` 0x5275B0 with the masks `0xF8000` and
/// `0x100000`, its caster record's); plus each worn artifact's value, worn and counted
/// (`ai_hero_artifact_value` 0x4336C0 with dl 1 and 1). In 32 bits.
// rule: CPU-ART-012
pub(super) fn equipped(v: &Valued<'_>, alliance: bool) -> i32 {
    let (rules, details) = (v.rules, v.hero.details);
    let core = rules.core();
    let army = Army::of(&v.hero.on_map.army);
    let factions = armies::alliance_factions(rules);
    let join = armies::joined(&factions, alliance);
    let base = armies::base_morale(rules, &army, join).wrapping_add(v.morale());
    let spirit = wears(core, details, SPIRIT_OF_OPPRESSION);
    let sum = army
        .0
        .iter()
        .flatten()
        .fold(0_i32, |sum, &(creature, count)| {
            let luck = stack_luck(rules, creature, v.luck());
            let morale = stack_morale(rules, creature, base, spirit);
            let lucky = SignedX87::ONE
                .plus(change_value(0, luck, luck_values(), SLIP))
                .round(DOUBLE_BITS);
            let moral = SignedX87::ONE.plus(change_value(0, morale, morale_values(), SLIP));
            let value = armies::ai_value(rules, creature).wrapping_mul(count);
            moral
                .times(lucky)
                .times(SignedX87::int(value.into()))
                .plus(SignedX87::int(sum.into()))
                .ftol()
        });
    let factor = SignedX87::from(attack_defense_factor(details, core));
    let army_value = SignedX87::int(sum.into())
        .round(SINGLE_BITS)
        .times(factor)
        .ftol();
    let battle = rules.battle();
    let kinds = BATTLE_KINDS
        .into_iter()
        .fold(SpellAiKinds::default(), SpellAiKinds::with);
    let map_kinds = SpellAiKinds::default().with(SpellAiKind::Special);
    let spells = v
        .caster
        .best(battle, kinds)
        .wrapping_add(v.caster.best(battle, map_kinds));
    details
        .worn
        .iter()
        .flatten()
        .fold(army_value.wrapping_add(spells), |sum, &item| {
            sum.wrapping_add(artifacts::hero_value(v, item, true, true))
        })
}

/// The positions the arrangement walks, in order: the original's 0 to 16, which are each slot's
/// positions in the engine's order but the spell book's slot (that of the core's first artifact
/// with the `spell_book` effect) and a slot's positions past its fourth (SoD's fifth misc).
fn walked(core: &Ruleset) -> Vec<Position> {
    let book = core
        .artifacts()
        .iter()
        .find(|a| a.effects.iter().any(|e| matches!(e, HeroEffect::SpellBook)))
        .and_then(|a| a.slot);
    let slots = h3_heroes::positions(core);
    (0..slots.len())
        .filter(|&at| {
            let nth = slots[..at].iter().filter(|&&s| s == slots[at]).count();
            Some(slots[at]) != book && nth < PER_SLOT
        })
        .map(Position)
        .collect()
}

/// Whether the backpack carries `artifact` (its slot's `backpack`, HER-ART-002: not the war
/// machines, which the original's `hero_give_backpack_artifact` 0x4E2F90 refuses too).
fn carried(core: &Ruleset, artifact: ArtifactTypeId) -> bool {
    core.artifact(artifact)
        .and_then(|a| a.slot)
        .and_then(|slot| core.artifact_slots().get(slot.index()))
        .is_some_and(|slot| slot.backpack)
}

/// Whether position `at` of `worn` takes `artifact` once its own artifact is off
/// (`hero_can_replace_artifact` 0x4E2840: the position's slot, the combinations' locks).
fn replaceable(
    worn: &mut [Option<ArtifactInstance>],
    core: &Ruleset,
    artifact: ArtifactTypeId,
    at: Position,
) -> bool {
    let held = worn[at.0].take();
    let takes = h3_heroes::takes(worn, core, artifact, at);
    worn[at.0] = held;
    takes
}

/// A hero the arrangement moves the artifacts of: its record on the map and a copy of its
/// details as the arrangement leaves them so far.
struct Arranged<'a> {
    id: HeroId,
    on_map: &'a HeroOnMap,
    details: HeroDetails,
}

impl Arranged<'_> {
    /// The move of the artifact at `from` to `to`, both of this hero.
    const fn step(&self, from: ArtifactPlace, to: ArtifactPlace) -> Step {
        Step::Artifact((self.id, from), (self.id, to))
    }

    /// The backpack's end, where a shed or displaced artifact goes (`hero_give_backpack_artifact`
    /// with −1).
    fn end(&self) -> ArtifactPlace {
        ArtifactPlace::Backpack(self.details.backpack.len())
    }
}

/// What every value of an arrangement reads besides the hero.
struct Arranger<'a> {
    state: &'a GameState,
    rules: &'a GameRuleset,
    record: &'a Record,
    weights: Vec<SignedX87>,
    /// Whether another hero of the owner, on the map or in a town's garrison, wears the Angelic
    /// Alliance (`player_hero_wears_artifact` reads them all).
    others: bool,
    /// The positions walked ([`walked`]).
    positions: Vec<Position>,
    /// The backpack's most (the ruleset's: the original's 64, `hero_backpack_count`'s test).
    most: usize,
}

impl Arranger<'_> {
    /// The hero's value as equipped ([`equipped`]) on its copy: its reads and its caster record
    /// built from the copy, the Alliance's flag the others' or the copy's own.
    fn value(&self, hero: &Arranged<'_>) -> i32 {
        let fighter = Fighter {
            on_map: hero.on_map,
            details: &hero.details,
        };
        let caster = spells::record(self.state, self.rules, fighter);
        let reads = (self.record, &self.weights[..]);
        let valued = Valued::with(self.state, self.rules, reads, (fighter, caster));
        let own = hero
            .details
            .worn
            .iter()
            .flatten()
            .any(|item| item.artifact == ANGELIC_ALLIANCE);
        equipped(&valued, self.others || own)
    }

    /// The hero's worn artifacts whose removal raises its value moved into its backpack, and its
    /// value (`ai_hero_shed_artifacts` 0x433BB0; CPU-ART-013): its value v; per position walked
    /// while the backpack is not full, its artifact taken off and left in the backpack when the
    /// value without it is above v (v then that) and the backpack carries it, else put back.
    // rule: CPU-ART-013
    fn shed(&self, hero: &mut Arranged<'_>, steps: &mut Vec<Step>) -> i32 {
        let core = self.rules.core();
        let mut v = self.value(hero);
        for &at in &self.positions {
            if hero.details.backpack.len() >= self.most {
                break;
            }
            let Some(item) = hero.details.worn[at.0].take() else {
                continue;
            };
            let without = self.value(hero);
            if without > v && carried(core, item.artifact) {
                steps.push(hero.step(ArtifactPlace::Worn(at), hero.end()));
                hero.details.backpack.push(item);
                v = without;
            } else {
                hero.details.worn[at.0] = Some(item);
            }
        }
        v
    }

    /// Whether the hero puts on `item`, which lies at `from` of its backpack, and the move that
    /// does (`ai_artifact_offer` 0x433E20 with no giver and a bar of 0; CPU-ART-013), `value` its
    /// value, updated: refused with a full backpack; per position walked that takes it
    /// (`hero_can_replace_artifact`) the gain is its value with the item there, its own artifact
    /// off, less `value`; the largest gain above 0 wins, the first on ties; the walk stops after
    /// the first empty position that takes it. Its artifact goes to the end of the backpack.
    // rule: CPU-ART-013
    fn offer(
        &self,
        hero: &mut Arranged<'_>,
        (item, from): (ArtifactInstance, ArtifactPlace),
        value: &mut i32,
        steps: &mut Vec<Step>,
    ) -> bool {
        let core = self.rules.core();
        if hero.details.backpack.len() >= self.most {
            return false;
        }
        let (mut best, mut bar) = (None, 0_i32);
        for &at in &self.positions {
            if !replaceable(&mut hero.details.worn, core, item.artifact, at) {
                continue;
            }
            let displaced = hero.details.worn[at.0].replace(item);
            let with = self.value(hero);
            hero.details.worn[at.0] = displaced;
            let gain = with.wrapping_sub(*value);
            if gain > bar {
                (best, bar) = (Some((at, with)), gain);
            }
            if displaced.is_none() {
                break;
            }
        }
        best.is_some_and(|(at, with)| {
            if let Some(displaced) = hero.details.worn[at.0].take() {
                steps.push(hero.step(ArtifactPlace::Worn(at), hero.end()));
                hero.details.backpack.push(displaced);
            }
            steps.push(hero.step(from, ArtifactPlace::Worn(at)));
            hero.details.worn[at.0] = Some(item);
            *value = with;
            true
        })
    }
}

/// The moves that arrange `hero`'s artifacts after a gain (`ai_artifact_received` 0x433B40;
/// CPU-ART-013), its owner `player`'s record `record`: the shed ([`Arranger::shed`]), then each
/// backpack artifact from the last place down offered to it ([`Arranger::offer`]), out of the
/// backpack when put on. None for a hero not on the map.
// rule: CPU-ART-013
pub(super) fn received(
    state: &GameState,
    rules: &GameRuleset,
    (player, record): (PlayerId, &Record),
    hero: HeroId,
) -> Vec<Step> {
    let core = rules.core();
    let found = state.adventure().hero(hero).zip(state.hero(hero));
    found.map_or_else(Vec::new, |(on_map, details)| {
        let arranger = Arranger {
            state,
            rules,
            record,
            weights: record.weights(rules),
            others: towns::alliance_worn(state, player, Some(hero)),
            positions: walked(core),
            most: core.hero_params().map_or(0, |p| usize::from(p.backpack)),
        };
        let mut arranged = Arranged {
            id: hero,
            on_map,
            details: details.clone(),
        };
        let mut steps = Vec::new();
        let mut value = arranger.shed(&mut arranged, &mut steps);
        for at in (0..arranged.details.backpack.len()).rev() {
            let item = arranged.details.backpack[at];
            let from = (item, ArtifactPlace::Backpack(at));
            if arranger.offer(&mut arranged, from, &mut value, &mut steps) {
                arranged.details.backpack.remove(at);
            }
        }
        steps
    })
}
