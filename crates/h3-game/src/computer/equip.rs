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
//! Since E31 T4b the two heroes' exchange at a meeting (`ai_heroes_artifact_exchange` 0x433FE0
//! from `ai_meeting` 0x525DC0, [`exchanged`], CPU-ART-014): both heroes copied, the giver's part
//! of `ai_artifact_offer` 0x433E20 with them; the moves between the two heroes are the human's in
//! the meeting's screen (HER-ART-005: a move onto an occupied position swaps). Since E31 T6a the
//! town visit's exchange between the visitor and the garrison hero too (`super::visit`'s, both
//! ways, CPU-TWN-026: the engine's rule for a player not human, TWN-ROW-006, AI-Q50): the garrison
//! hero copied from the town's garrison.
//!
//! Since E31's `AI-STUB-37` was narrowed every gain the policy sees is dealt with (CPU-ART-015): a
//! hero's artifacts before a step that may give it more are kept ([`Held`]: the walk's, before each
//! move; the turn's, at its end), and what it holds after it gives the original's steps: first the
//! combinations the given parts complete (`hero_give_artifact` 0x4E3070, [`Held::builds`]: the
//! human's assembly), then, where the original calls `ai_artifact_received`, the arrangement, both
//! an errand ([`Held::errand`]).

#[cfg(test)]
pub(super) mod tests;

use alloc::vec::Vec;

use h3_adventure::HeroOnMap;
use h3_battle::estimate::{change_value, luck_values, morale_values};
use h3_content::{ArtifactTypeId, CreatureTypeId, HeroEffect, Ruleset, SpellId};
use h3_content_battle::{SpellAiKind, SpellAiKinds};
use h3_contracts::{HeroId, PlayerId};
use h3_heroes::{ArtifactInstance, ArtifactPlace, HeroDetails, Position};
use h3_kernel::arith::{DOUBLE_BITS, SINGLE_BITS, SignedX87, X87};

use super::armies::{self, ANGELIC_ALLIANCE, Army};
use super::artifacts::{self, Valued};
use super::errand::{Ctx, Errand, Routine, Step};
use super::fight::Fighter;
use super::memory::{Reader, write_count};
use super::shop::Arrange;
use super::spells;
use super::start::{self, Record};
use super::towns;
use crate::{GameRuleset, GameState};
// E24 M6 T1b1: the map's derivation of a stack's morale and luck, moved from here (the user,
// 2026-12-04).
use crate::facts::{self, SPIRIT_OF_OPPRESSION, stack_luck, wears};

/// The positions of a slot the arrangement walks (the original's 17 positions 0 to 16: four misc
/// positions, SoD's fifth, 18, never, but without AI-QUIRK-1; the spell book's, 17, never).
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

/// A stack's morale as the computer values it (CPU-ART-012): the map's
/// ([`facts::stack_morale`]: `army_stack_morale` 0x44B100 with no special ground, GAM-HER-005)
/// with its clamp, held to −3..3. Its luck is the map's too ([`stack_luck`], clamped).
fn stack_morale(rules: &GameRuleset, creature: CreatureTypeId, base: i32, spirit: bool) -> i32 {
    facts::stack_morale(rules, creature, base, spirit).clamp(-3, 3)
}

/// `hero_attack_defense_factor` 0x4E5400: √((1 + 0.05 D)(1 + 0.05 A)) of the hero's Attack A
/// and Defense D (`h3_heroes::attack_defense`, 0 to 99), each term in double precision, the root
/// stored as a float (as ADV-MON-007's power reads it).
pub(super) fn attack_defense_factor(details: &HeroDetails, core: &Ruleset) -> X87 {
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
/// read with AI-QUIRK-1: [`super::slips`]), added to the sum and truncated at each stack; the sum stored as a float,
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
    let slip = super::slips(rules);
    let sum = army
        .0
        .iter()
        .flatten()
        .fold(0_i32, |sum, &(creature, count)| {
            let luck = stack_luck(rules, creature, v.luck());
            let morale = stack_morale(rules, creature, base, spirit);
            let lucky = SignedX87::ONE
                .plus(change_value(0, luck, luck_values(), slip))
                .round(DOUBLE_BITS);
            let moral = SignedX87::ONE.plus(change_value(0, morale, morale_values(), slip));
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
/// with the `spell_book` effect) and with AI-QUIRK-1 (`slips`) a slot's positions past its fourth
/// (SoD's fifth misc, 18: survey §5.5 #30, a slip; without the flag walked too, after the rest of
/// its slot).
fn walked(core: &Ruleset, slips: bool) -> Vec<Position> {
    let book = core
        .artifacts()
        .iter()
        .find(|a| a.effects.iter().any(|e| matches!(e, HeroEffect::SpellBook)))
        .and_then(|a| a.slot);
    let slots = h3_heroes::positions(core);
    (0..slots.len())
        .filter(|&at| {
            let nth = slots[..at].iter().filter(|&&s| s == slots[at]).count();
            Some(slots[at]) != book && (nth < PER_SLOT || !slips)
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

/// What the values of a hero read of its owner (`ai_hero_equipped_value` 0x433C60 and the
/// artifacts' effects by the hero's +0x22).
struct Owner<'a> {
    player: PlayerId,
    record: &'a Record,
    weights: Vec<SignedX87>,
    /// Whether another hero of the owner, on the map or in a town's garrison, wears the Angelic
    /// Alliance (`player_hero_wears_artifact` reads them all).
    others: bool,
}

impl<'a> Owner<'a> {
    /// `player`'s, `record` its record, the others its heroes but the arranged ones `except`.
    fn of(
        (state, rules): (&GameState, &GameRuleset),
        (player, record): (PlayerId, &'a Record),
        except: &[HeroId],
    ) -> Self {
        Self {
            player,
            record,
            weights: record.weights(rules),
            others: towns::alliance_worn(state, player, except),
        }
    }
}

/// The record the artifact values of the hero of `ally`, not the player's, read (E12 T41): its
/// resource weights alone (every value of the exchange is of a worn and counted artifact, CPU-ART-012,
/// whose spell gains count 0). A computer's computed on the state now (`start::weights`, as its
/// gifts' need, CPU-TWN-015), where the original reads the one its last turn wrote: the policy
/// keeps its own player's alone (ADR-0030 point 5). A human's was never written: zeros (survey
/// §5.5 #62, a fresh process's first game).
fn ally_record(state: &GameState, rules: &GameRuleset, ally: PlayerId) -> Record {
    if state.human(ally) == Some(false) {
        start::weights(state, rules, ally)
    } else {
        Record::default()
    }
}

/// What every value of an arrangement reads besides the hero.
struct Arranger<'a> {
    state: &'a GameState,
    rules: &'a GameRuleset,
    /// The player's.
    own: Owner<'a>,
    /// The ally's whose hero a meeting exchanges with (E12 T41).
    ally: Option<Owner<'a>>,
    /// The positions walked ([`walked`]).
    positions: Vec<Position>,
    /// The backpack's most (the ruleset's: the original's 64, `hero_backpack_count`'s test).
    most: usize,
}

impl Arranger<'_> {
    /// The hero's value as equipped ([`equipped`]) on its copy: its owner's reads and its caster
    /// record built from the copy, the Alliance's flag the others', the copy's own or, in an
    /// exchange of two heroes of one owner, its `partner`'s copy's.
    fn value(&self, hero: &Arranged<'_>, partner: Option<&Arranged<'_>>) -> i32 {
        let of = |owner: &&Owner<'_>| owner.player == hero.on_map.owner;
        let owner = self.ally.as_ref().filter(of).unwrap_or(&self.own);
        let partner = partner.filter(|p| p.on_map.owner == hero.on_map.owner);
        let fighter = Fighter {
            on_map: hero.on_map,
            details: &hero.details,
        };
        let caster = spells::record(self.state, self.rules, fighter);
        let reads = (owner.record, &owner.weights[..]);
        let valued = Valued::with(self.state, self.rules, reads, (fighter, caster));
        let wears = |copy: &Arranged<'_>| {
            copy.details
                .worn
                .iter()
                .flatten()
                .any(|item| item.artifact == ANGELIC_ALLIANCE)
        };
        equipped(
            &valued,
            owner.others || wears(hero) || partner.is_some_and(wears),
        )
    }

    /// The hero's worn artifacts whose removal raises its value moved into its backpack, and its
    /// value (`ai_hero_shed_artifacts` 0x433BB0; CPU-ART-013): its value v; per position walked
    /// while the backpack is not full, its artifact taken off and left in the backpack when the
    /// value without it is above v (v then that) and the backpack carries it, else put back.
    // rule: CPU-ART-013
    fn shed(
        &self,
        (hero, partner): (&mut Arranged<'_>, Option<&Arranged<'_>>),
        steps: &mut Vec<Step>,
    ) -> i32 {
        let core = self.rules.core();
        let mut v = self.value(hero, partner);
        for &at in &self.positions {
            if hero.details.backpack.len() >= self.most {
                break;
            }
            let Some(item) = hero.details.worn[at.0].take() else {
                continue;
            };
            let without = self.value(hero, partner);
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

    /// Whether the hero puts on `item`, which lies at `from` (its own backpack's place, or the
    /// other hero's of an exchange), and the moves that do (`ai_artifact_offer` 0x433E20;
    /// CPU-ART-013, since E31 T4b CPU-ART-014), `value` its value, updated: refused with a full
    /// backpack; per position walked that takes it (`hero_can_replace_artifact`) the gain is its
    /// value with the item there, its own artifact off, less `value`, plus, when `giving` names the
    /// giver's emptied position and its value (the exchange's worn walk), the giver's gain from
    /// wearing that artifact there when the giver takes it and its value rises; the largest gain
    /// above `bar` wins, the first on ties; the walk stops after the first empty position that
    /// takes it. Its artifact goes to the giver's position when that gain counted (one move: the
    /// engine's swap, HER-ART-005), the giver's value then updated, else to the end of the
    /// backpack first; a position whose own artifact would go there and the backpack does not
    /// carry (a war machine: the original loses it, survey §5.5 #89, fixed) is passed. `pair` is
    /// the exchange's other hero's copy (the Alliance's flag reads it).
    // rule: CPU-ART-013, CPU-ART-014
    fn offer(
        &self,
        (hero, mut pair): (&mut Arranged<'_>, Option<&mut Arranged<'_>>),
        (item, from): (ArtifactInstance, (HeroId, ArtifactPlace)),
        (value, mut giving, bar): (&mut i32, Option<(Position, &mut i32)>, i32),
        steps: &mut Vec<Step>,
    ) -> bool {
        let core = self.rules.core();
        if hero.details.backpack.len() >= self.most {
            return false;
        }
        let gives = giving.as_ref().map(|(at, w)| (*at, **w));
        let (mut best, mut bar) = (None, bar);
        for &at in &self.positions {
            if !replaceable(&mut hero.details.worn, core, item.artifact, at) {
                continue;
            }
            let own = hero.details.worn[at.0].take();
            let back = own
                .zip(gives)
                .zip(pair.as_deref_mut())
                .map(|((own, (slot, w)), giver)| self.worn_back(giver, (own, slot, w), hero));
            // Survey §5.5 #89 (fixed, AI-Q81): an own artifact the backpack does not carry (a war
            // machine) and the giver does not take back is lost in the original
            // (`hero_give_backpack_artifact` 0x4E2F90 refuses it, 0x433FBC untested), which no
            // command makes: the position does not take the offer.
            let returned = back.is_some_and(|(_, risen)| risen);
            if own.is_some_and(|own| !carried(core, own.artifact)) && !returned {
                hero.details.worn[at.0] = own;
                continue;
            }
            hero.details.worn[at.0] = Some(item);
            let with = self.value(hero, pair.as_deref());
            hero.details.worn[at.0] = own;
            let gain = back
                .filter(|&(_, risen)| risen)
                .zip(gives)
                .map_or(0, |((with_g, _), (_, w))| with_g.wrapping_sub(w))
                .wrapping_add(with.wrapping_sub(*value));
            if gain > bar {
                (best, bar) = (Some((at, with, back)), gain);
            }
            if own.is_none() {
                break;
            }
        }
        best.is_some_and(|(at, with, back)| {
            let to = (hero.id, ArtifactPlace::Worn(at));
            let own = hero.details.worn[at.0].take();
            let returned = back
                .filter(|&(_, risen)| risen)
                .zip(own)
                .zip(pair.zip(giving.as_mut()));
            match returned {
                Some((((with_g, _), own), (giver, (slot, w)))) => {
                    giver.details.worn[slot.0] = Some(own);
                    **w = with_g;
                }
                None => own.into_iter().for_each(|own| {
                    steps.push(hero.step(ArtifactPlace::Worn(at), hero.end()));
                    hero.details.backpack.push(own);
                }),
            }
            steps.push(Step::Artifact(from, to));
            hero.details.worn[at.0] = Some(item);
            *value = with;
            true
        })
    }

    /// The giver's value wearing the receiver's artifact `own` in its emptied position `slot`,
    /// and whether it rose above its value `w` (`ai_artifact_offer` 0x433E20 at 0x433EA0 to
    /// 0x433EEB): its value `w` and false when the giver's locks do not take it there.
    fn worn_back(
        &self,
        giver: &mut Arranged<'_>,
        (own, slot, w): (ArtifactInstance, Position, i32),
        receiver: &Arranged<'_>,
    ) -> (i32, bool) {
        let core = self.rules.core();
        if !h3_heroes::takes(&giver.details.worn, core, own.artifact, slot) {
            return (w, false);
        }
        giver.details.worn[slot.0] = Some(own);
        let with = self.value(giver, Some(receiver));
        giver.details.worn[slot.0] = None;
        (with, with > w)
    }

    /// The first position of `details` that places `artifact` empty (`hero_equip_artifact`
    /// 0x4E2A00 with −1: positions 0 to 18 in order, `hero_can_place_artifact`), none for none.
    fn first_place(&self, details: &HeroDetails, artifact: ArtifactTypeId) -> Option<Position> {
        let core = self.rules.core();
        (0..h3_heroes::positions(core).len())
            .map(Position)
            .find(|&at| {
                details.worn[at.0].is_none() && h3_heroes::takes(&details.worn, core, artifact, at)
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
            own: Owner::of((state, rules), (player, record), &[hero]),
            ally: None,
            positions: walked(core, super::slips(rules)),
            most: core.hero_params().map_or(0, |p| usize::from(p.backpack)),
        };
        let mut arranged = Arranged {
            id: hero,
            on_map,
            details: details.clone(),
        };
        let mut steps = Vec::new();
        let mut value = arranger.shed((&mut arranged, None), &mut steps);
        for at in (0..arranged.details.backpack.len()).rev() {
            let item = arranged.details.backpack[at];
            let from = (item, (hero, ArtifactPlace::Backpack(at)));
            let offered = (&mut value, None, 0);
            if arranger.offer((&mut arranged, None), from, offered, &mut steps) {
                arranged.details.backpack.remove(at);
            }
        }
        steps
    })
}

/// The moves of `giver`'s artifacts offered to `receiver` (`ai_heroes_artifact_exchange`
/// 0x433FE0; CPU-ART-014), two of the errand's player's heroes at a meeting (`ai_meeting`
/// 0x525DC0, both ways), or since E12 T41 one of them an ally's (`ADV-QUIRK-90`), each valued by
/// its owner's reads ([`ally_record`]), on copies of both: both shed first ([`Arranger::shed`], the giver's
/// first); then each of the giver's positions walked in order: its artifact taken off and offered
/// ([`Arranger::offer`] with the giver's position and value and a bar of the giver's loss, its
/// value less its value without it): taken, the giver's value becomes its value without it (or
/// with what the receiver gave back); refused, put back at the giver's first position that places
/// it (`hero_equip_artifact` with −1: an earlier empty one of its slot moves it there); then the
/// giver's backpack from its last place down, each offered with no giver part and a bar of 0, out
/// of the backpack when taken. A hero is the map's or a town's garrison hero (the town visit's
/// exchange, CPU-TWN-026); none for any other.
// rule: CPU-ART-014
pub(super) fn exchanged(ctx: &Ctx<'_>, (giver, receiver): (HeroId, HeroId)) -> Vec<Step> {
    let (state, rules, player) = (ctx.state, ctx.rules, ctx.player);
    let record: &Record = ctx.record;
    let core = rules.core();
    let copy = |id| {
        let adventure = state.adventure();
        let on_map = adventure.hero(id);
        let held = || adventure.garrisoned(id).map(|(_, on)| on);
        let found = on_map.or_else(held).zip(state.hero(id));
        found.map(|(on_map, details)| Arranged {
            id,
            on_map,
            details: details.clone(),
        })
    };
    copy(giver)
        .zip(copy(receiver))
        .map_or_else(Vec::new, |(mut g, mut r)| {
            let theirs = [g.on_map.owner, r.on_map.owner]
                .into_iter()
                .find(|&owner| owner != player)
                .map(|ally| (ally, ally_record(state, rules, ally)));
            let pair = [giver, receiver];
            let arranger = Arranger {
                state,
                rules,
                own: Owner::of((state, rules), (player, record), &pair),
                ally: theirs
                    .as_ref()
                    .map(|(ally, record)| Owner::of((state, rules), (*ally, record), &pair)),
                positions: walked(core, super::slips(rules)),
                most: core.hero_params().map_or(0, |p| usize::from(p.backpack)),
            };
            let mut steps = Vec::new();
            let mut kept = arranger.shed((&mut g, Some(&r)), &mut steps);
            let mut value = arranger.shed((&mut r, Some(&g)), &mut steps);
            for &at in &arranger.positions {
                let Some(item) = g.details.worn[at.0].take() else {
                    continue;
                };
                let mut without = arranger.value(&g, Some(&r));
                let bar = kept.wrapping_sub(without);
                let from = (item, (giver, ArtifactPlace::Worn(at)));
                let giving = (&mut value, Some((at, &mut without)), bar);
                if arranger.offer((&mut r, Some(&mut g)), from, giving, &mut steps) {
                    kept = without;
                } else {
                    let first = arranger
                        .first_place(&g.details, item.artifact)
                        .unwrap_or(at);
                    g.details.worn[first.0] = Some(item);
                    if first != at {
                        steps.push(g.step(ArtifactPlace::Worn(at), ArtifactPlace::Worn(first)));
                    }
                }
            }
            for at in (0..g.details.backpack.len()).rev() {
                let item = g.details.backpack[at];
                let from = (item, (giver, ArtifactPlace::Backpack(at)));
                let giving = (&mut value, None, 0);
                if arranger.offer((&mut r, Some(&mut g)), from, giving, &mut steps) {
                    g.details.backpack.remove(at);
                }
            }
            steps
        })
}

/// A hero's artifacts before something that may give it more (CPU-ART-015): the original deals
/// with a gain inside the call that gives it, the port on the state after it, by comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Held {
    /// Its positions' artifacts, in order, then its backpack's.
    pub(super) items: Vec<Option<ArtifactInstance>>,
    /// Whether the original arranges what comes (`ai_artifact_received` 0x433B40's call sites).
    pub(super) arranges: bool,
}

impl Held {
    /// The artifacts of `details` now, `arranges` whether the original arranges what comes next.
    pub(super) fn of(details: &HeroDetails, arranges: bool) -> Self {
        let carried = details.backpack.iter().copied().map(Some);
        Self {
            items: details.worn.iter().copied().chain(carried).collect(),
            arranges,
        }
    }

    /// Whether `details` holds an artifact these are not (one more of a kind counts).
    fn gained(&self, details: &HeroDetails) -> bool {
        let mut before: Vec<ArtifactInstance> = self.items.iter().copied().flatten().collect();
        let after = details.worn.iter().flatten().chain(&details.backpack);
        after.into_iter().any(|item| {
            let had = before.iter().position(|held| held == item);
            had.map(|at| before.swap_remove(at)).is_none()
        })
    }

    /// The combinations `hero` built with what it was given since (`hero_give_artifact` 0x4E3070
    /// at 0x4E30A6 to 0x4E323C; CPU-ART-015): per position whose artifact is new, the combination
    /// it completes with the parts worn (`h3_heroes::check_assemble`; none in a ruleset without
    /// combinations, RoE's and AB's: the original's test of SoD), once each, assembled at the
    /// highest position that wears a part of it, so that the parts leave as
    /// `hero_build_combination` 0x4DBF30 with position −1 takes them, from the last position down.
    /// A set whose parts were all worn before stays: the original tests a given artifact alone,
    /// never what the arrangement or an exchange puts on (`hero_equip_artifact` 0x4E2A00).
    ///
    /// The engine builds nothing by itself at the gain (`AI-STUB-37`): what the original gives
    /// after a build in the same call finds its positions free, here the parts still hold them.
    // rule: CPU-ART-015
    pub(super) fn builds(
        &self,
        core: &Ruleset,
        (hero, details): (HeroId, &HeroDetails),
    ) -> Vec<Step> {
        // stub: AI-STUB-37
        let given = (0..details.worn.len())
            .filter(|&at| self.items.get(at) != Some(&details.worn[at]))
            .filter_map(|at| h3_heroes::check_assemble(details, core, Position(at)).ok());
        let mut built = Vec::new();
        for combination in given {
            if !built.contains(&combination) {
                built.push(combination);
            }
        }
        built
            .into_iter()
            .filter_map(|combination| {
                let parts = core.artifact(combination).map_or(&[][..], |a| &a.parts);
                let part = |item: &Option<ArtifactInstance>| {
                    item.is_some_and(|item| parts.contains(&item.artifact))
                };
                let last = details.worn.iter().rposition(part);
                last.map(|at| Step::Assemble(hero, Position(at)))
            })
            .collect()
    }

    /// What follows `hero`'s gains since (CPU-ART-015), its artifacts now `details`: the builds
    /// ([`Self::builds`]), then, where the original arranges them, its arrangement ([`received`]);
    /// none for no gain, or for one of neither.
    // rule: CPU-ART-015
    pub(super) fn errand(
        &self,
        core: &Ruleset,
        (hero, details): (HeroId, &HeroDetails),
    ) -> Option<Errand> {
        let arranges = self.arranges && self.gained(details);
        follow(self.builds(core, (hero, details)), (hero, arranges))
    }

    /// The artifacts as the encoding writes them: their number (u32), then each: its type (u16,
    /// `0xFFFF` for an empty position) and its spell (u16, `0xFFFF` for none); then the
    /// arrangement's flag (u8).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.items.len());
        for item in &self.items {
            let artifact = item.map_or(u16::MAX, |item| item.artifact.raw());
            let spell = item.and_then(|item| item.spell);
            out.extend_from_slice(&artifact.to_le_bytes());
            out.extend_from_slice(&spell.map_or(u16::MAX, SpellId::raw).to_le_bytes());
        }
        out.push(u8::from(self.arranges));
    }

    /// The artifacts [`Self::encode`] wrote (none for an empty position with a spell).
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let mut items = Vec::new();
        for _ in 0..reader.word()? {
            let artifact = u16::from_le_bytes(reader.take()?);
            let spell = u16::from_le_bytes(reader.take()?);
            let spell = (spell != u16::MAX).then(|| SpellId::from_raw(spell));
            items.push(match (artifact, spell) {
                (u16::MAX, None) => None,
                (u16::MAX, Some(_)) => return None,
                (artifact, spell) => Some(ArtifactInstance {
                    artifact: ArtifactTypeId::from_raw(artifact),
                    spell,
                }),
            });
        }
        let arranges = reader.flag()?;
        Some(Self { items, arranges })
    }
}

/// The errand of `hero`'s `builds`, then, when `arranges`, its arrangement; none for neither.
pub(super) fn follow(builds: Vec<Step>, (hero, arranges): (HeroId, bool)) -> Option<Errand> {
    (arranges || !builds.is_empty()).then(|| Errand {
        queue: builds,
        routine: Routine::Arrange(Arrange::new(hero, arranges)),
    })
}

/// The build that follows `hero`'s gain of `artifact` (CPU-ART-015), its artifacts now `details`:
/// [`Held::builds`] of the gain at the position `hero_give_artifact` 0x4E3070 equips it at
/// (`hero_equip_artifact` with −1, HER-CHG-002); none for one that goes to the backpack or
/// completes nothing.
// rule: CPU-ART-015
pub(super) fn build_after(
    core: &Ruleset,
    (hero, details): (HeroId, &HeroDetails),
    artifact: ArtifactTypeId,
) -> Option<Step> {
    let at = h3_heroes::first_position(details, core, artifact)?;
    let mut after = details.clone();
    after.worn[at.0] = Some(artifact.into());
    let held = Held::of(details, false);
    held.builds(core, (hero, &after)).pop()
}
