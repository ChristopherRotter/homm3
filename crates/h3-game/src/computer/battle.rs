//! The computer's fights (E31 T4c; survey `docs/rules/surveys/E31-computer-player.md` §3.5,
//! ADR-0030 point 7): what the original's retreat test reads of a computer side's hero beyond the
//! battle (`ai_retreat_test` 0x41E570: its experience, its artifacts' worth, a town of its owner
//! with a Tavern to hire it again; [`retreat_facts`], CPU-ANS-011), which the game's battle setup
//! takes for such a side (`BattleSetup.retreat`, GAM-BAT-015; the battle part's retreat test,
//! BAT-AI-001, reads them), and since E24 M8 T6c a host for a human's side when it decides for
//! it (`GameState::battle_retreat_facts`, MCL-Q111 as the user refined it: Auto Combat's
//! question, a quick combat's); and a computer side's split before a battle with a human side
//! (`ai_battle_army_split` 0x42DB20 with `ai_army_split_into_free_slots` 0x42DD70; [`split`],
//! CPU-ANS-012), which the original makes inside the battle's start for both sides. The
//! attacker's ([`before_attack`]) a human makes in the hero screen before the attacking move: the
//! walk gives it as an errand of the human's merges, splits and moves before the move
//! (`super::walk`). The defending hero's ([`defending_split`]) no command can make (it has no turn
//! then): the game's battle setup takes it, as the retreat facts.

use alloc::vec::Vec;

use h3_adventure::{Combatant, Pos};
use h3_content::{ArtifactTypeId, CreatureFlag};
use h3_contracts::{ArmyStack, HeroId, PlayerId, RetreatFacts, TownId};
use h3_heroes::HeroDetails;
use h3_kernel::arith::{SINGLE_BITS, SignedX87, X87};

use super::armies::arrange::{Formation, arranged};
use super::armies::{Army, SLOTS, ai_value, has, short};
use super::artifacts;
use super::equip::attack_defense_factor;
use super::errand::{At, Bar, Errand, Routine, Step};
use super::objects::{self, Class};
use super::start;
use super::turn::{owner, towns_of};
use crate::{GameRuleset, GameState};

#[cfg(test)]
mod tests;

/// The facts of the retreat test for `hero`, the hero of a side (a computer's; since E24 M8 T6c a
/// human's too, for its host: `GameState::battle_retreat_facts`) whose player is `player` (the
/// side's: in a siege an ally's visitor defends, the town's owner) and whose own owner is
/// `owner`, in a battle at `town` when it is a siege (`ai_retreat_test` 0x41E570 at 0x41E626 to
/// 0x41E6E2 and 0x41E739 to 0x41E81E; CPU-ANS-011), all but the victory condition's, which the
/// game sets for every side (GAM-VIC-009):
///
/// - its experience points (+0x51);
/// - its artifacts' worth ([`worth`]);
/// - whether a town of its owner (the player's list of towns, +0x3E and +0x40) other than the
///   battle's has a Tavern (the building's bit, `building_bits` +0x28: `h3_towns::has_tavern`):
///   the original counts them and says no with none, or with one that is the battle's town when
///   the side defends; an attacker never owns the battle's town.
///
/// Nothing when the hero is not in the game's store (never: a side's hero is).
// rule: CPU-ANS-011
pub(crate) fn retreat_facts(
    state: &GameState,
    rules: &GameRuleset,
    (player, owner, hero): (PlayerId, PlayerId, HeroId),
    town: Option<TownId>,
) -> RetreatFacts {
    state
        .hero(hero)
        .map_or_else(RetreatFacts::default, |details| RetreatFacts {
            experience: details.experience,
            artifacts: worth(state, rules, player, details),
            tavern: towns_of(state, owner)
                .filter(|&other| Some(other) != town)
                .filter_map(|other| state.towns().get(other))
                .any(|other| h3_towns::has_tavern(other, rules.towns())),
            wanted: false,
        })
}

/// The worth of the artifacts of `details`, a hero of a side whose player is `player` (0x41E739 to
/// 0x41E81E): over its 19 worn positions (+0x12D) and its 64 backpack places (+0x1D4), each
/// artifact's value to the player (`ai_artifact_value_to_player` 0x433AA0, CPU-ART-011: at
/// least 10) or half its gold cost (its value's integer half, toward zero), the larger, summed in
/// 32 bits; a negative sum, which the original's signed tests take as below every bound, as 0.
/// The values read the player's record (its weights, its heroes' spell gains) as computed on the
/// state now (`start::valued`).
fn worth(state: &GameState, rules: &GameRuleset, player: PlayerId, details: &HeroDetails) -> u32 {
    let (record, casters) = start::valued(state, rules, player);
    let weights = record.weights(rules);
    let heroes = artifacts::players_heroes(state, rules, (&record, &weights), (player, &casters));
    let sum = details
        .worn
        .iter()
        .flatten()
        .chain(&details.backpack)
        .fold(0_i32, |sum, &item| {
            let value = artifacts::value_to_player(&heroes, item);
            sum.wrapping_add(value.max(half_cost(rules, item.artifact)))
        });
    u32::try_from(sum).unwrap_or(0)
}

/// Half the gold cost of `artifact` (the artifact table's +4, `cdq; sub; sar 1`: toward zero),
/// the gold the towns' part names; 0 without a cost in it.
fn half_cost(rules: &GameRuleset, artifact: ArtifactTypeId) -> i32 {
    let gold = rules.towns().params().map(|params| params.gold);
    rules
        .core()
        .artifact(artifact)
        .and_then(|a| a.cost.iter().find(|&&(r, _)| Some(r) == gold))
        .map_or(0, |&(_, cost)| i32::try_from(cost).unwrap_or(i32::MAX) / 2)
}

/// The shooters' parts: about five times the strongest enemy stack's value (0x42DC6E).
const SHOOTER_SHARE: i32 = 5;

/// Whether `creature` shoots (its flag 0x4, `CreatureFlag::Shooter`).
fn shoots(rules: &GameRuleset, creature: h3_content::CreatureTypeId) -> bool {
    has(rules, creature, CreatureFlag::Shooter)
}

/// The errand of the attacker's split (CPU-ANS-012) before `hero`'s move whose last step, onto
/// `pos`, starts a battle with a human side, as the original's `adventure_battle` 0x4AD470 makes
/// it after the sides' setup (0x4AE281 to 0x4AE290: for an attacking player not human, on the
/// path of a battle with a human side, 0x4AD5EE): the merges and the splits of [`split`] against
/// the defending side ([`defending`]), the hero's own and the defending hero's attack and defence
/// factor (`hero_attack_defense_factor` 0x4E5400, `super::equip`), then the formation of the army
/// they leave (`ai_army_arrange` 0x42D8E0, CPU-ARM-007). None for any other move: the player
/// human, no battle with a human side.
// rule: CPU-ANS-012
pub(super) fn before_attack(
    state: &GameState,
    rules: &GameRuleset,
    (player, hero): (PlayerId, HeroId),
    pos: Pos,
) -> Option<Errand> {
    let (against, enemy) = defending(state, rules, player, pos)?;
    let core = rules.core();
    let enemy = enemy
        .and_then(|enemy| state.hero(enemy))
        .map_or(X87::ONE, |details| attack_defense_factor(details, core));
    let own = state.adventure().hero(hero).zip(state.hero(hero));
    own.filter(|_| state.human(player) != Some(true))
        .map(|(on_map, details)| {
            let factors = (attack_defense_factor(details, core), enemy);
            let (after, steps) = split(rules, hero, (Army::of(&on_map.army), &against), factors);
            let formation = Formation::of(rules, hero, &after);
            Errand {
                queue: steps,
                routine: Routine::Formation(formation),
            }
        })
}

/// The side a move ending on `pos` attacks in a battle with a human side, as `adventure_battle`
/// stores it (`battle_side_setup` 0x4639F0): its army and its hero, if any; none for an ending
/// with no battle or none with a human side (the human test `player_id_is_human` 0x4CE940 of the
/// side's player, 0x4AD51C). A move of `player`'s meets there:
///
/// - a hero of another team: its army; when it visits a town of another team than `player`'s,
///   the town's owner's side (`town_visit` passes the town's owner, 0x4AB319), and its army after
///   the garrison's merge the siege makes first (`garrison_merge` 0x44B820, TWN-SIE-002: the
///   engine's own, `AdventureState::merged_visitor`; none beside a garrison hero, whose battle is
///   no siege);
/// - a town of a player of another team without a visitor: its upper bar, its garrison hero's
///   army or else its garrison (`town_garrison_army` 0x5C1460), with that hero; none for an empty
///   one (no battle: the town is taken, or TWN-QUIRK-11's garrison hero);
/// - a map garrison or a mine of such a player with an army: that army, no hero.
fn defending(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    pos: Pos,
) -> Option<(Army, Option<HeroId>)> {
    let adventure = state.adventure();
    let human = |side: PlayerId| !adventure.allied(side, player) && state.human(side) == Some(true);
    let held = |army: &[ArmyStack], hero| (!army.is_empty()).then(|| (Army::of(army), hero));
    match objects::at(state, rules, pos) {
        Some(objects::At::Hero(hero)) => {
            let visited = adventure.map().town_at(pos);
            let town = visited.filter(|&town| adventure.town_visitor(town) == Some(hero.id));
            let side = town
                .and_then(|town| owner(state, town))
                .unwrap_or(hero.owner);
            human(side).then(|| {
                // rule: TWN-SIE-002
                let merged = town.and_then(|town| {
                    adventure.merged_visitor(rules.core(), rules.adventure(), town)
                });
                let army = merged.map_or_else(|| Army::of(&hero.army), |army| Army::of(&army));
                (army, Some(hero.id))
            })
        }
        Some(objects::At::Object { index, class, .. }) => adventure
            .owner(index)
            .filter(|&side| human(side))
            .and_then(|_| match class {
                Class::Town => adventure.map().town_id(index).and_then(|town| {
                    let garrison = adventure.town_hero(town).map(|hero| hero.id);
                    held(adventure.upper_bar(town), garrison)
                }),
                Class::Garrison => held(adventure.garrison_army(index), None),
                Class::Mine => held(&adventure.mine_guards(rules.adventure(), index), None),
                _ => None,
            }),
        None | Some(objects::At::Boat) => None,
    }
}

/// The army a computer's defending hero `defender` fights a human's `attacker` with
/// (CPU-ANS-012): the split the original's `adventure_battle` 0x4AD470 makes for it after the
/// attacker's, before the stacks are placed (0x4AE298 to 0x4AE2B8: a defending player not human,
/// a hero defending, its Tactics above the attacking hero's, which the caller tests), in its own
/// record's army, so it stays split after the battle. `defender`'s army is the one that would
/// fight (a siege's visitor's after the garrison's merge, 0x44B820). It reads the attacker's
/// stacks and its hero's attack and defence, which the battle shows its defender at once (its
/// stacks, `HeroView`'s skills; the better Tactics by the tactics phase), so one computation
/// serves the faithful computer and the fair one. The factors are the heroes' own on the map: a
/// siege raises its defender (TWN-SIE-004, 0x463C60) only after the split.
///
/// None, the army then fighting as it stands, where the record's arithmetic does not hold the
/// engine's armies: an army of other than its seven slots, or of more creatures than one stack may
/// hold (ADV-ARM-007), which a merge could pass.
// rule: CPU-ANS-012
pub(crate) fn defending_split(
    state: &GameState,
    rules: &GameRuleset,
    (attacker, defender): (&Combatant, &Combatant),
) -> Option<Vec<ArmyStack>> {
    let (core, params) = (rules.core(), rules.adventure().params());
    let most = params.max_stack_count().min(i32::MAX.unsigned_abs());
    let creatures: u64 = defender.army.iter().map(|s| u64::from(s.count)).sum();
    let holds = usize::from(params.army_slots()) == SLOTS && creatures <= most.into();
    let factor = |side: &Combatant| {
        let details = state.hero(side.hero);
        details.map(|details| attack_defense_factor(details, core))
    };
    let factors = factor(defender).zip(factor(attacker));
    factors.filter(|_| holds).map(|factors| {
        let armies = (Army::of(&defender.army), &Army::of(&attacker.army));
        let (after, _) = split(rules, defender.hero, armies, factors);
        arranged(rules, &after).to_stacks()
    })
}

/// `army`, a computer side's, reshaped against `against`, the other side's army, with its own
/// hero's and the other hero's attack and defence factors `(own, enemy)` (1.0 for a side without
/// a hero) (`ai_battle_army_split` 0x42DB20 to 0x42DD44; CPU-ANS-012), with the human's commands
/// of `hero` that make it (the attacker's errand; the defender's split discards them), in order:
///
/// 1. each later stack of a slot's creature merged into the slot (slots 0 to 5);
/// 2. no free slot (7 less its stacks): nothing more;
/// 3. each enemy stack valued at its creature's AI value times its count (32 bits) stored as an
///    f32, times f, the enemy factor over its own stored as an f32, truncated (`crt_ftol`); M the
///    largest (from 0), the enemy shooters' sum S and count n;
/// 4. each own shooter, in slot order as the army stands (a part made in a later slot is met
///    again), cut into parts of about 5M with the free slots F ([`split_off`]), F less the stacks
///    made; none left: nothing more;
/// 5. with n above 0: A the own shooters' AI value times count (32 bits, no factor), B the own
///    other stacks; A below S: k = (n − A·n / S + 1) / 2 − B (32 bits, each division toward zero);
///    k above 0: each own other stack, in slot order as the army stands, cut into parts of about M
///    with the free slots min(F, k), less the stacks made, until none are left.
///
/// The formation follows (CPU-ARM-007, [`before_attack`], [`defending_split`]). The original reads the threshold and
/// the free slots as 16-bit words (0x42DDA1: a threshold above 32 767 wraps, [`split_off`]; without
/// AI-QUIRK-1 the threshold whole, survey §5.5 #37); its
/// divisions by 0 (a threshold whose low half is 0, an empty or worthless enemy army; S of 0
/// with A below it, a 32-bit wrap) and of −2^31 by −1 crash it, which is never reproduced: the
/// part counts nothing then, and step 5 stops (survey §5.5 #38, an exploit-fix).
// rule: CPU-ANS-012
pub(super) fn split(
    rules: &GameRuleset,
    hero: HeroId,
    (army, against): (Army, &Army),
    (own, enemy): (X87, X87),
) -> (Army, Vec<Step>) {
    let at = |slot: usize| At(Bar::Hero(hero), u8::try_from(slot).unwrap_or(u8::MAX));
    let mut army = army;
    let mut steps: Vec<Step> = (army.merge_types().into_iter())
        .map(|(later, slot)| Step::Move(at(later), at(slot)))
        .collect();
    let mut free = SLOTS as i32 - army.stacks() as i32;
    if free <= 0 {
        return (army, steps);
    }
    let f = SignedX87::from(enemy.over(own).unwrap_or(X87::ZERO).round(SINGLE_BITS));
    let (mut strongest, mut shooters, mut sum) = (0_i32, 0_i32, 0_i32);
    for &(creature, count) in against.0.iter().flatten() {
        let raw = ai_value(rules, creature).wrapping_mul(count);
        let value = SignedX87::int(raw.into())
            .round(SINGLE_BITS)
            .times(f)
            .ftol();
        if shoots(rules, creature) {
            shooters += 1;
            sum = sum.wrapping_add(value);
        }
        strongest = strongest.max(value);
    }
    let cut = |army: &mut Army, steps: &mut Vec<Step>, shooting: bool, (threshold, free)| {
        let mut left = free;
        for slot in 0..SLOTS {
            let stack = army.0[slot].filter(|&(c, _)| shoots(rules, c) == shooting);
            if let Some(stack) = stack.filter(|_| left > 0) {
                let parts = split_off(rules, army, (slot, stack), (threshold, left));
                left -= i32::try_from(parts.len()).unwrap_or(0);
                steps.extend(
                    parts
                        .into_iter()
                        .map(|(to, n)| Step::Split(at(slot), at(to), n)),
                );
            }
        }
        free - left
    };
    free -= cut(
        &mut army,
        &mut steps,
        true,
        (strongest.wrapping_mul(SHOOTER_SHARE), free),
    );
    if free == 0 || shooters == 0 {
        return (army, steps);
    }
    let (own_shot, others) = army
        .0
        .iter()
        .flatten()
        .fold((0_i32, 0_i32), |(a, b), &(c, n)| {
            if shoots(rules, c) {
                (a.wrapping_add(ai_value(rules, c).wrapping_mul(n)), b)
            } else {
                (a, b + 1)
            }
        });
    let wanted = (own_shot < sum)
        .then(|| own_shot.wrapping_mul(shooters).checked_div(sum))
        .flatten()
        .map(|ratio| shooters.wrapping_sub(ratio).wrapping_add(1) / 2 - others)
        .filter(|&k| k > 0);
    if let Some(k) = wanted {
        let _ = cut(&mut army, &mut steps, false, (strongest, free.min(k)));
    }
    (army, steps)
}

/// The stack `(creature, count)` of `army`'s `slot` cut into the empty slots
/// (`ai_army_split_into_free_slots` 0x42DD70), `threshold` and `free` read as 16-bit words
/// (0x42DDA1, 0x42DDA8; the threshold's survey §5.5 #37, a slip behind
/// AI-QUIRK-1: without the flag read whole, 32 bits): p, its creature's AI value times its count
/// (32 bits) over the threshold
/// (toward zero), at most `free` + 1 and the count; p of 1 or less: nothing. Else each empty slot
/// in order takes the count left over the parts left (toward zero; `army_add_stack` 0x44ACE0),
/// until one part is left in the slot: p − 1 parts made. A threshold whose division crashes the
/// original (0, or −1 under −2^31) cuts nothing. Returns each part made: its slot and count.
fn split_off(
    rules: &GameRuleset,
    army: &mut Army,
    (slot, (creature, count)): (usize, (h3_content::CreatureTypeId, i32)),
    (threshold, free): (i32, i32),
) -> Vec<(usize, u32)> {
    let value = ai_value(rules, creature).wrapping_mul(count);
    let threshold = if super::slips(rules) {
        i32::from(short(threshold))
    } else {
        threshold
    };
    let parts = value
        .checked_div(threshold)
        .unwrap_or(0)
        .min(i32::from(short(free)) + 1)
        .min(count);
    let empty: Vec<usize> = (0..SLOTS).filter(|&k| army.0[k].is_none()).collect();
    let made = usize::try_from(parts.saturating_sub(1)).unwrap_or(0);
    let mut left = parts;
    let mut out = Vec::new();
    for &to in empty.iter().take(made) {
        let held = army.0[slot].map_or(0, |(_, n)| n);
        let part = held / left;
        let _ = army.add(creature, part, Some(to));
        army.0[slot] = army.0[slot].map(|(c, n)| (c, n.wrapping_sub(part)));
        out.push((to, u32::try_from(part).unwrap_or(0)));
        left -= 1;
    }
    out
}
