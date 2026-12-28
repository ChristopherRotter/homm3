//! The computer's army values (E31 T2g; survey `docs/rules/surveys/E31-computer-player.md`
//! §2.3): the army plan (`ai_army_plan`, 0x3C bytes on the stack, [`Plan`]) and what it values on
//! copies, never the game's armies: a stack's worth to an army (`ai_stack_marginal_value`
//! 0x42C830, [`Plan::marginal`], CPU-ARM-002) with the slot it would take or replace
//! (`ai_stack_to_replace` 0x42C690), the alignments and the army's base morale it reads
//! (`ai_army_plan_alignments` 0x42C060, `stack_base_morale` 0x44AE60 as the plan calls it,
//! CPU-ARM-001), a stack put into the army (`ai_army_plan_put` 0x42C130) and the worthless ones
//! shed (`ai_army_plan_shed` 0x42C5B0, CPU-ARM-003), an army exchange (`ai_army_exchange_step`
//! 0x42C280, `ai_army_exchange_value` 0x42C4A0, CPU-ARM-004) and a purchase of the plan's offers
//! (`ai_army_purchase_step` 0x42D420, `ai_army_purchase_value` 0x42D780, with the weighted cost
//! `ai_weighted_cost` 0x526CC0, CPU-ARM-005). Every count, product and sum is the original's 32
//! bits (its 16 where it reads a word), every division truncates toward 0.
//!
//! The creatures are told by the core's handles where the original names them by id (the base
//! pack's creatures are the original's ids: the Angels 12 and 13, the Minotaurs 78 and 79), the
//! factions by the core's (the base and AB packs' towns are the original's 0 to 8, so the
//! Necropolis is 4). The original's RoE game counts the four elementals as neutral by its game
//! version; here the enabled packs give their faction (E08 decision 378, the engine's rule).
//! With the Angelic Alliance a creature without a faction is the neutral alignment, where the
//! original throws (`AI-QUIRK-2`, fixed in every profile).
//!
//! Since E31 T3a the plan's run with real purchases (`ai_army_plan_run` 0x42D690 with the trades of
//! `ai_army_purchase_step`, [`run`], CPU-ARM-006) and the formation (`ai_army_arrange` 0x42D8E0,
//! [`arrange`], CPU-ARM-007), each an errand of the frame (`super::errand`) whose puts and moves
//! are the human's commands; the purchase step's costs weighed or not (+0x28, [`Plan::weighed`]).
//!
//! Since E31 T3e the exchange carried out on the game's armies (`ai_army_exchange_apply` 0x42C3B0,
//! [`exchange`], CPU-ARM-009), the visit's errand's (`super::visit`). Not here: the plan of one creature's offer (`ai_army_plan_init_creature` 0x42CF50) with its callers, T2h's
//! Refugee Camp and joining creatures.

use alloc::vec;
use alloc::vec::Vec;

use h3_content::{CreatureFlag, CreatureTypeId, FactionId};
use h3_contracts::ArmyStack;
use h3_kernel::arith::SignedX87;

use super::memory::Reader;
use crate::GameRuleset;
// E24 M6 T1b1: the map's derivation of an army's base morale, moved from here (the user,
// 2026-12-04).
use crate::facts::{self, faction, info, is_one_of};
pub(super) use crate::facts::{ANGELIC_ALLIANCE, alliance_factions, has, joined};

pub(super) mod arrange;
pub(super) mod exchange;
pub(super) mod join;
pub(super) mod run;
#[cfg(test)]
mod tests;

/// The slots of the original's army record.
pub(super) const SLOTS: usize = 7;

/// The slowest speed the plan starts its search from (0x42CA09: 20).
const SLOWEST: u8 = 20;

/// What the plan adds to the army's value in the speed's loss (0x42CA70: 500).
const SPEED_BASE: i32 = 500;

/// The Necropolis (the original's town 4): its creatures need morale 2, not 1 (0x42C94E).
const NECROPOLIS: FactionId = FactionId::from_raw(4);

/// The Minotaur and the Minotaur King (78, 79): they do not count among the morale's stacks.
const MINOTAURS: [u16; 2] = [78, 79];

/// A slot of the original's army record: the creature (−1 for none) and the count (an `i32`).
type Slot = Option<(CreatureTypeId, i32)>;

/// An army as the original's record holds it (+0 the seven creatures, +0x1C the seven counts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Army(pub(super) [Slot; SLOTS]);

impl Army {
    /// `stacks` in their slots (a count as the original's `i32`); a slot past the seven is not
    /// the record's.
    pub(super) fn of(stacks: &[ArmyStack]) -> Self {
        let mut slots = [None; SLOTS];
        for stack in stacks {
            slots
                .get_mut(usize::from(stack.slot))
                .into_iter()
                .for_each(|slot| *slot = Some((stack.creature, word(stack.count))));
        }
        Self(slots)
    }

    /// Its stacks (`army_stack_count` 0x44ACC0).
    pub(super) fn stacks(&self) -> usize {
        self.0.iter().flatten().count()
    }

    /// Its slot of `creature`, if one.
    fn slot_of(&self, creature: CreatureTypeId) -> Option<usize> {
        self.0
            .iter()
            .position(|s| s.is_some_and(|(c, _)| c == creature))
    }

    /// Its first empty slot, if one.
    fn first_empty(&self) -> Option<usize> {
        self.0.iter().position(Option::is_none)
    }

    /// Adds `count` of `creature` (`army_add_stack` 0x44ACE0): into `slot`, else its slot of the
    /// creature or its first empty one; none of them: none, nothing changes. The slot takes the
    /// creature, a negative count there is 0 first, then the count is added (32 bits). Returns the
    /// slot.
    pub(super) fn add(
        &mut self,
        creature: CreatureTypeId,
        count: i32,
        slot: Option<usize>,
    ) -> Option<usize> {
        let at = slot
            .or_else(|| self.slot_of(creature))
            .or_else(|| self.first_empty())?;
        let old = self.0[at].map_or(0, |(_, n)| n.max(0));
        self.0[at] = Some((creature, old.wrapping_add(count)));
        Some(at)
    }

    /// Clears `slot` (`army_clear_slot` 0x44AB60).
    fn clear(&mut self, slot: usize) {
        self.0[slot] = None;
    }

    /// Each later stack of a slot's creature merged into the slot (the loop inlined in
    /// 0x42C4A0, 0x42D780, 0x42D690, `ai_army_merge_types` 0x42D870): slots 0 to 5, each of its
    /// later ones. Returns each merge, the later slot and the slot, in order.
    pub(super) fn merge_types(&mut self) -> Vec<(usize, usize)> {
        let mut merged = Vec::new();
        for at in 0..SLOTS - 1 {
            let Some((creature, _)) = self.0[at] else {
                continue;
            };
            for later in at + 1..SLOTS {
                if let Some((c, n)) = self.0[later].filter(|&(c, _)| c == creature) {
                    self.0[at] = self.0[at].map(|(_, sum)| (c, sum.wrapping_add(n)));
                    self.clear(later);
                    merged.push((later, at));
                }
            }
        }
        merged
    }

    /// The garrison `garrison` merged into this army (`garrison_merge` 0x44B820; E31 T5b,
    /// CPU-TWN-024: the victory town's hold, `super::visit`), round after round on the original's
    /// 32-bit values (a stack's creature's AI value times its count): the army's weakest stack (the
    /// least value, of equal ones the last slot; none in an empty army, its value 0); each garrison
    /// stack's gain, its value when the army has a slot of its creature or an empty one, else its
    /// value less the weakest's; the greatest gain above 0 (of equal ones the first slot) added
    /// ([`Self::add`]: its creature's slot, else the first empty one) and its slot cleared, or
    /// without room its creature and count swapped with the weakest stack's. Until no stack gains.
    /// Returns each round's garrison slot and army slot, in order: the human's move of that
    /// garrison stack onto that slot does the same (into an empty slot, onto its creature's stack,
    /// else the two swap). The engine's own merge before a siege (TWN-SIE-002) is the town lane's.
    pub(super) fn merge(
        &mut self,
        rules: &GameRuleset,
        garrison: &mut Self,
    ) -> Vec<(usize, usize)> {
        let value = |(creature, count): (CreatureTypeId, i32)| {
            ai_value(rules, creature).wrapping_mul(count)
        };
        let mut rounds = Vec::new();
        loop {
            let weakest = (0..SLOTS)
                .filter_map(|at| self.0[at].map(|stack| (at, value(stack))))
                .fold(None, |weakest: Option<(usize, i32)>, (at, worth)| {
                    if weakest.is_none_or(|(_, least)| least >= worth) {
                        Some((at, worth))
                    } else {
                        weakest
                    }
                });
            let (weak, least) = weakest.unwrap_or((0, 0));
            let room = |creature: CreatureTypeId| {
                self.0
                    .iter()
                    .any(|slot| slot.is_none_or(|(c, _)| c == creature))
            };
            let best = (0..SLOTS)
                .filter_map(|at| {
                    let stack = garrison.0[at]?;
                    let gain = value(stack).wrapping_sub(if room(stack.0) { 0 } else { least });
                    Some((at, stack, gain))
                })
                .fold((None, 0), |(best, most), (at, stack, gain)| {
                    if gain > most {
                        (Some((at, stack)), gain)
                    } else {
                        (best, most)
                    }
                })
                .0;
            let Some((from, (creature, count))) = best else {
                return rounds;
            };
            if room(creature) {
                let to = self.add(creature, count, None).unwrap_or(from);
                garrison.clear(from);
                rounds.push((from, to));
            } else {
                core::mem::swap(&mut self.0[weak], &mut garrison.0[from]);
                rounds.push((from, weak));
            }
        }
    }

    /// The army as the encoding writes it: each of the seven slots, 0 for none, else 1, the
    /// creature (u16) and the count (i32).
    fn encode(&self, out: &mut Vec<u8>) {
        for slot in &self.0 {
            out.push(u8::from(slot.is_some()));
            slot.iter().for_each(|(creature, count)| {
                out.extend_from_slice(&creature.raw().to_le_bytes());
                out.extend_from_slice(&count.to_le_bytes());
            });
        }
    }

    /// The army [`Self::encode`] wrote, if the bytes are one's.
    fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let mut slots = [None; SLOTS];
        for slot in &mut slots {
            if reader.flag()? {
                let creature = CreatureTypeId::from_raw(u16::from_le_bytes(reader.take()?));
                *slot = Some((creature, reader.int()?));
            }
        }
        Some(Self(slots))
    }

    /// The army as the engine's stacks, by slot: each slot holding a count above 0.
    pub(super) fn to_stacks(self) -> Vec<ArmyStack> {
        (0..SLOTS)
            .filter_map(|at| {
                let (creature, count) = self.0[at].filter(|&(_, n)| n > 0)?;
                Some(ArmyStack {
                    slot: u8::try_from(at).unwrap_or(u8::MAX),
                    creature,
                    count: count.unsigned_abs(),
                })
            })
            .collect()
    }

    /// Its value (`army_value` 0x44AC80): each stack's creature's AI value times its count,
    /// summed in 32 bits.
    pub(super) fn value(&self, rules: &GameRuleset) -> i32 {
        self.0.iter().flatten().fold(0_i32, |sum, &(c, n)| {
            sum.wrapping_add(ai_value(rules, c).wrapping_mul(n))
        })
    }
}

/// A 32-bit unsigned value as the original's signed field holds it.
const fn word(value: u32) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

/// The low 16 bits of `value` as the original's word reads them.
pub(super) const fn short(value: i32) -> i16 {
    let [low, high, _, _] = value.to_le_bytes();
    i16::from_le_bytes([low, high])
}

/// `creature`'s AI value (creature +0x40), 0 for one the core lacks.
pub(super) fn ai_value(rules: &GameRuleset, creature: CreatureTypeId) -> i32 {
    info(rules, creature).map_or(0, |c| word(c.ai_value))
}

/// An army's alignments as `army_alignment_count` 0x44ABB0 counts them
/// ([`facts::raw_alignments`]).
fn raw_alignments(rules: &GameRuleset, army: &Army) -> (u16, Vec<u8>) {
    facts::raw_alignments(rules, creatures(army))
}

/// An army's base morale without a hero, a town or an enemy as the computer asks it
/// (`stack_base_morale` 0x44AE60's army part; CPU-ARM-001), `join` the Alliance's factions when its
/// flag is set: the map's ([`facts::base_morale`], GAM-HER-005).
// rule: CPU-ARM-001
pub(super) fn base_morale(rules: &GameRuleset, army: &Army, join: &[FactionId]) -> i32 {
    facts::base_morale(rules, creatures(army), join)
}

/// The creatures of `army`'s stacks, in slot order.
fn creatures(army: &Army) -> impl Iterator<Item = CreatureTypeId> + Clone + '_ {
    army.0.iter().flatten().map(|&(c, _)| c)
}

/// An offer of a plan (`ai_army_offer`, 12 bytes): a creature, its count (an `i16`) and whether
/// it is free.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Offer {
    /// The creature.
    pub(super) creature: CreatureTypeId,
    /// How many are offered (+8, an `i16`).
    pub(super) count: i16,
    /// Free (+0xA): taken whole, its cost not paid nor weighed.
    pub(super) free: bool,
}

/// The computer's army plan (`ai_army_plan`; structs.toml): an army and a spare, the alignments
/// it joins, the hero's own morale, the army's alignments, the AI value the puts gained, the
/// primary advantage, the owner's resource weights, the resources it pays with and its offers.
/// Every value works on the plan's copies.
#[derive(Debug, Clone)]
pub(super) struct Plan<'a> {
    rules: &'a GameRuleset,
    /// The army (+0).
    army: Army,
    /// The spare army (+4): the other army of an exchange, a purchase's displaced stacks.
    spare: Option<Army>,
    /// The factions the Angelic Alliance joins when its flag (+8) is set, else none.
    join: &'a [FactionId],
    /// The hero's own morale (+0xA, `hero_morale` 0x4E39B0 clamped).
    morale: i16,
    /// The army's alignments (+0xC) and their stacks by alignment (+0xE: the neutral, then each
    /// faction of the core), as [`Plan::recount`] last counted them.
    alignments: (u16, Vec<u8>),
    /// The AI value the puts gained (+0x18).
    pub(super) gain: i32,
    /// The primary advantage (+0x1C, an `i16`).
    advantage: i16,
    /// The owner's resource weights (+0x20; the start's, `Record::weights`), by resource.
    weights: &'a [SignedX87],
    /// The resources a purchase pays with (+0x24), by resource.
    resources: Vec<i32>,
    /// Whether a purchase's cost is weighed (+0x28; 0x42D544): the inits set it, the hires' runs
    /// with trades clear it (survey §3.3).
    weighed: bool,
    /// Its offers (+0x2C).
    pub(super) offers: Vec<Offer>,
}

/// Where [`Plan::put`] sent the stack it displaced from the army.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Displaced {
    /// Into the spare's slot of its creature or its first empty one.
    Into(usize),
    /// Over the spare's stack in this slot, which is lost.
    Over(usize),
    /// Lost: no spare, or a full one with nothing weaker.
    Lost,
}

/// A transfer of an exchange step ([`Plan::transfer`]): its weighted gain, the other army's slot
/// it takes from, how many and whether that is the slot's whole stack, the army's slot it goes
/// into and where the stack it displaced went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Transfer {
    /// Its gain times the primary advantage over 40.
    pub(super) worth: i32,
    /// The other army's slot.
    pub(super) from: usize,
    /// How many it takes.
    pub(super) taken: i32,
    /// Whether that is the whole stack of the slot.
    pub(super) whole: bool,
    /// The army's slot.
    pub(super) into: usize,
    /// Where the army's stack it displaced went, none without one.
    pub(super) displaced: Option<Displaced>,
}

impl<'a> Plan<'a> {
    /// A plan of `offers` weighing its costs by `weights` (the inits' header,
    /// `ai_army_plan_init_dwelling` 0x42CB70 and the town's 0x42CE30: the armies, the morale, the
    /// counts and the gain cleared, the costs weighed, +0x28 1).
    pub(super) fn new(
        rules: &'a GameRuleset,
        weights: &'a [SignedX87],
        offers: Vec<Offer>,
    ) -> Self {
        Self {
            rules,
            army: Army([None; SLOTS]),
            spare: None,
            join: &[],
            morale: 0,
            alignments: (0, Vec::new()),
            gain: 0,
            advantage: 0,
            weights,
            resources: Vec::new(),
            weighed: true,
            offers,
        }
    }

    /// The plan with its costs not weighed (+0x28 cleared, as `ai_town_visit_recruit` 0x42BA60
    /// clears it at 0x42BBC5 before its runs and the dwelling's value).
    pub(super) const fn unweighed(mut self) -> Self {
        self.weighed = false;
        self
    }

    /// The alignment of `creature` in the plan, by its place in [`Plan::alignments`]: 0 for a
    /// creature without a faction (with the Alliance too: `AI-QUIRK-2`), else its faction's (the
    /// Alliance's first faction for one it joins) after it.
    // rule: CPU-ARM-001
    fn alignment(&self, creature: CreatureTypeId) -> usize {
        faction(self.rules, creature).map_or(0, |f| {
            let first = self
                .join
                .iter()
                .copied()
                .min()
                .filter(|_| self.join.contains(&f));
            first.unwrap_or(f).index() + 1
        })
    }

    /// The army's alignments as `army_alignment_count` 0x44ABB0 counts them ([`raw_alignments`]).
    fn raw_alignments(&self) -> (u16, Vec<u8>) {
        raw_alignments(self.rules, &self.army)
    }

    /// Recounts the alignments (`ai_army_plan_alignments` 0x42C060; CPU-ARM-001): the raw ones,
    /// then with the Alliance each faction it joins moved onto its first one, one alignment fewer
    /// for each that meets that one already counted.
    // rule: CPU-ARM-001
    fn recount(&mut self) {
        let (mut held, mut counts) = self.raw_alignments();
        if let Some(first) = self.join.iter().copied().min() {
            let to = first.index() + 1;
            for at in 1..counts.len() {
                let joins = FactionId::from_index(at - 1).is_some_and(|f| self.join.contains(&f));
                if counts[at] != 0 && joins && at != to {
                    if counts[to] > 0 {
                        held = held.wrapping_sub(1);
                    }
                    counts[to] = counts[to].wrapping_add(counts[at]);
                    counts[at] = 0;
                }
            }
        }
        self.alignments = (held, counts);
    }

    /// The army's base morale as the plan asks it (`stack_base_morale` 0x44AE60 with no hero, no
    /// town, no enemy army, the plan's Alliance flag and no clamp; CPU-ARM-001): 2 less its raw
    /// alignments, with the Alliance one more for each faction it joins past the first present;
    /// 1 less with an undead stack; 1 more with an Angel or an Archangel.
    // rule: CPU-ARM-001
    fn base_morale(&self) -> i32 {
        base_morale(self.rules, &self.army, self.join)
    }

    /// Whether a stack of `creature` feels morale (not flag 0x20000, not a Minotaur).
    fn feels_morale(&self, creature: CreatureTypeId) -> bool {
        !has(self.rules, creature, CreatureFlag::NoMorale) && !is_one_of(creature, MINOTAURS)
    }

    /// What adding `count` of `creature` to the army is worth, and its slot
    /// (`ai_stack_marginal_value` 0x42C830; CPU-ARM-002), `forced` a swap: v = its AI value times
    /// the count. A new alignment (none of the army's stacks hold it) in an army with stacks whose
    /// base morale ([`Plan::base_morale`]) plus the hero's is below 1 (2 for a Necropolis
    /// creature) is **morale-bad** when the stacks that feel morale (the new one too when it
    /// does) are worth at least 10 v. Slower than the army's slowest (from 20): v plus
    /// trunc(V × b / a − V), V the army's value plus 500, a and b the day's land points at the old
    /// and the new slowest speed (doubles). Its creature's slot: that slot, v (forced: −1). Else,
    /// unless morale-bad or forced, the first empty slot, v (none, or six stacks with a spare
    /// army: a replacement). Else the slot [`Plan::to_replace`] names, v less that stack's AI
    /// value times its count; none: 0.
    // rule: CPU-ARM-002
    fn marginal(&self, creature: CreatureTypeId, count: i16, forced: bool) -> (i32, Option<usize>) {
        let rules = self.rules;
        let mut v = ai_value(rules, creature).wrapping_mul(count.into());
        let mut bad = false;
        let new = self
            .alignments
            .1
            .get(self.alignment(creature))
            .copied()
            .unwrap_or(0)
            == 0;
        if new && self.army.stacks() > 0 {
            let least = if faction(rules, creature) == Some(NECROPOLIS) {
                2
            } else {
                1
            };
            if self.base_morale().wrapping_add(self.morale.into()) < least {
                let sum = self
                    .army
                    .0
                    .iter()
                    .flatten()
                    .filter(|&&(c, _)| self.feels_morale(c))
                    .fold(0_i32, |sum, &(c, n)| {
                        sum.wrapping_add(ai_value(rules, c).wrapping_mul(n))
                    });
                let sum = if self.feels_morale(creature) {
                    sum.wrapping_add(v)
                } else {
                    sum
                };
                bad = sum >= v.wrapping_mul(10);
            }
        }
        let speed = |c| info(rules, c).map_or(0, |i| i.speed);
        let slowest = self
            .army
            .0
            .iter()
            .flatten()
            .map(|&(c, _)| speed(c))
            .fold(SLOWEST, u8::min);
        let own = speed(creature);
        if slowest > own {
            let land = |s| SignedX87::int(rules.adventure().params().land_points(s).into());
            let base = SignedX87::int(self.army.value(rules).wrapping_add(SPEED_BASE).into());
            let loss = land(own)
                .times(base)
                .over(land(slowest))
                .map_or(0, |q| q.minus(base).ftol());
            v = v.wrapping_add(loss);
        }
        if let Some(at) = self.army.slot_of(creature) {
            return (if forced { -1 } else { v }, Some(at));
        }
        if !bad && !forced {
            let room = self.army.stacks() < 6 || self.spare.is_none();
            if let Some(at) = self.army.first_empty().filter(|_| room) {
                return (v, Some(at));
            }
        }
        let shooter = has(rules, creature, CreatureFlag::Shooter);
        self.to_replace(shooter, bad).map_or((0, None), |at| {
            let worth = self.army.0[at].map_or(0, |(c, n)| ai_value(rules, c).wrapping_mul(n));
            (v.wrapping_sub(worth), Some(at))
        })
    }

    /// The slot a new stack displaces, none for none (`ai_stack_to_replace` 0x42C690; CPU-ARM-002):
    /// the stack of least AI value times count (the first on ties) among those that may go:
    /// under morale-bad only a stack alone in its alignment; a new shooter with more than three
    /// shooting stacks only a shooter; a new non-shooter never the army's only shooter.
    // rule: CPU-ARM-002
    fn to_replace(&self, shooter: bool, bad: bool) -> Option<usize> {
        let rules = self.rules;
        let shoots = |c| has(rules, c, CreatureFlag::Shooter);
        let shooters = self
            .army
            .0
            .iter()
            .flatten()
            .filter(|&&(c, _)| shoots(c))
            .count();
        let only_shooters = shooter && shooters > 3;
        let keep_shooter = !shooter && shooters == 1;
        let alone = |c| self.alignments.1.get(self.alignment(c)).copied() == Some(1);
        (0..SLOTS)
            .filter_map(|at| self.army.0[at].map(|(c, n)| (at, c, n)))
            .filter(|&(_, c, _)| !bad || alone(c))
            .filter(|&(_, c, _)| !only_shooters || shoots(c))
            .filter(|&(_, c, _)| !keep_shooter || !shoots(c))
            .fold(None, |best: Option<(usize, i32)>, (at, c, n)| {
                let worth = n.wrapping_mul(ai_value(rules, c));
                match best {
                    Some((_, least)) if worth >= least => best,
                    _ => Some((at, worth)),
                }
            })
            .map(|(at, _)| at)
    }

    /// Puts `count` of `creature` into `slot` (`ai_army_plan_put` 0x42C130; CPU-ARM-003): the gain
    /// plus its AI value times the count; another creature there: the gain less that one's AI
    /// value times its count's low 16 bits, and with a spare army it goes there (its slot of the
    /// creature or its first empty one; a full spare without it: over the spare's stack of least
    /// AI value times count below its own, the first on ties, which is lost; none such: the
    /// displaced stack is lost), the slot cleared; then the stack added into the slot. Returns
    /// where the displaced stack went, none without one. Without AI-QUIRK-1 (survey §5.5 #13, the
    /// user's fixed side, AI-Q55) a full spare without the creature keeps its stacks: the displaced
    /// stack is lost, as the gain already counts it.
    // rule: CPU-ARM-003
    fn put(&mut self, creature: CreatureTypeId, count: i16, slot: usize) -> Option<Displaced> {
        let rules = self.rules;
        self.gain = self
            .gain
            .wrapping_add(ai_value(rules, creature).wrapping_mul(count.into()));
        let displaced = self.army.0[slot].filter(|&(c, _)| c != creature);
        let went = displaced.map(|(old, n)| {
            let n = i32::from(short(n));
            let worth = ai_value(rules, old).wrapping_mul(n);
            self.gain = self.gain.wrapping_sub(worth);
            self.army.clear(slot);
            self.spare.as_mut().map_or(Displaced::Lost, |spare| {
                spare.add(old, n, None).map_or_else(
                    || {
                        if !super::slips(rules) {
                            return Displaced::Lost;
                        }
                        let least = (0..SLOTS)
                            .filter_map(|at| {
                                spare.0[at].map(|(c, m)| (at, ai_value(rules, c).wrapping_mul(m)))
                            })
                            .fold((None, worth.wrapping_neg()), |(best, most), (at, w)| {
                                if w.wrapping_neg() > most {
                                    (Some(at), w.wrapping_neg())
                                } else {
                                    (best, most)
                                }
                            })
                            .0;
                        least.map_or(Displaced::Lost, |at| {
                            spare.clear(at);
                            let _ = spare.add(old, n, Some(at));
                            Displaced::Over(at)
                        })
                    },
                    Displaced::Into,
                )
            })
        });
        let _ = self.army.add(creature, count.into(), Some(slot));
        went
    }

    /// Moves the army's stacks worth nothing to the spare army (`ai_army_plan_shed` 0x42C5B0;
    /// CPU-ARM-003): only with a spare; each slot in order, while the spare has fewer than seven
    /// stacks and the army more than one, the stack taken out, the alignments recounted, its
    /// [`Plan::marginal`] asked with its count's low 16 bits: above 0 back into its slot, else into
    /// the spare. Returns each stack shed, its slot and the spare's, in order.
    // rule: CPU-ARM-003
    fn shed(&mut self) -> Vec<(usize, usize)> {
        let mut shed = Vec::new();
        let full =
            |plan: &Self| plan.spare.is_none_or(|s| s.stacks() == SLOTS) || plan.army.stacks() == 1;
        if full(self) {
            return shed;
        }
        // The original tests the counts again before each stack (0x42C5F3); only a stack moved to
        // the spare changes them, and that move tests them at once.
        for at in 0..SLOTS {
            let Some((creature, count)) = self.army.0[at] else {
                continue;
            };
            self.army.clear(at);
            self.recount();
            let (gain, _) = self.marginal(creature, short(count), false);
            if gain > 0 {
                self.army.0[at] = Some((creature, count));
            } else {
                // The spare has room: the test before the loop or after the last move.
                self.spare.iter_mut().for_each(|spare| {
                    shed.extend(spare.add(creature, count, None).map(|to| (at, to)));
                });
                if full(self) {
                    return shed;
                }
            }
        }
        shed
    }

    /// One transfer of an exchange (`ai_army_exchange_step` 0x42C280; CPU-ARM-004), `several`
    /// when the other army (the spare) has more than one stack: the alignments recounted; for
    /// each of the other army's stacks its whole count's [`Plan::marginal`] with `several`, else
    /// the better of the whole count forced (a swap) and, above one, all but one; each times the
    /// primary advantage over 40. The best above 0 (the first on ties) is taken off the other
    /// army (its slot cleared when whole) and [`Plan::put`]; it is returned (else 0).
    // rule: CPU-ARM-004
    fn exchange_step(&mut self, several: bool) -> i32 {
        self.transfer(several).map_or(0, |transfer| transfer.worth)
    }

    /// [`Plan::exchange_step`]'s transfer, none when it takes nothing (E31 T3e: the exchange
    /// carried out, `ai_army_exchange_apply` 0x42C3B0, realises it as the human's moves).
    // rule: CPU-ARM-004
    fn transfer(&mut self, several: bool) -> Option<Transfer> {
        self.recount();
        let other = self.spare.unwrap_or(Army([None; SLOTS]));
        let mut best = (0_i32, None);
        for at in 0..SLOTS {
            let Some((creature, count)) = other.0[at] else {
                continue;
            };
            let whole = short(count);
            let (mut gain, mut slot) = self.marginal(creature, whole, !several);
            let mut taken = whole;
            if !several && whole > 1 {
                let (fewer, into) = self.marginal(creature, whole - 1, false);
                if fewer > gain {
                    (gain, slot, taken) = (fewer, into, whole - 1);
                }
            }
            let worth = i32::from(self.advantage).wrapping_mul(gain) / 40;
            if worth > best.0 {
                best = (worth, slot.map(|slot| (at, creature, taken, slot)));
            }
        }
        // A gain above 0 has a slot (`marginal`'s none is worth 0).
        let (worth, (at, creature, taken, slot)) = best.1.map(|chosen| (best.0, chosen))?;
        let mut held = 0;
        self.spare.iter_mut().for_each(|spare| {
            held = spare.0[at].map_or(0, |(_, n)| n);
            spare.0[at] = spare.0[at]
                .and_then(|(c, n)| (short(n) != taken).then(|| (c, n.wrapping_sub(taken.into()))));
        });
        let displaced = self.put(creature, taken, slot);
        Some(Transfer {
            worth,
            from: at,
            taken: i32::from(taken),
            whole: short(held) == taken,
            into: slot,
            displaced,
        })
    }

    /// The value to a hero of taking another army's creatures (`ai_army_exchange_value` 0x42C4A0;
    /// CPU-ARM-004): on copies of its `army` and the `other` army, with the Alliance's factions
    /// `join` (empty without its flag), the hero's own `morale` and its primary `advantage` (its
    /// primary sum less the other hero's, none 0; at least 0): the army's later stacks of a slot's
    /// creature merged into it, [`Plan::shed`], then [`Plan::exchange_step`] while it gains; the
    /// gains summed. So a hero no stronger than the other values the exchange at 0. The shed
    /// stacks are the other army's then, so a step may take one back over a stack that came in
    /// alone in its alignment, and the sum counts its worth though the armies end as they began
    /// (AI-QUIRK-1, survey §5.5 #87: a hero meets its colleague again while its points last);
    /// without AI-QUIRK-1 (the user's fixed side, AI-Q67) the sum is less [`Plan::shed_loss`], at
    /// least 0, so it nets the army's change: nothing for an exchange that ends where it began.
    // rule: CPU-ARM-004
    pub(super) fn exchange_value(
        &mut self,
        (army, other): (&[ArmyStack], &[ArmyStack]),
        (join, morale, advantage): (&'a [FactionId], i16, i16),
    ) -> i32 {
        self.army = Army::of(army);
        self.spare = Some(Army::of(other));
        self.join = join;
        self.morale = morale;
        self.advantage = advantage.max(0);
        let _ = self.army.merge_types();
        let kept = self.army;
        let shed = self.shed();
        let slips = super::slips(self.rules);
        let mut sum = if slips {
            0
        } else {
            self.shed_loss(&kept, &shed).wrapping_neg()
        };
        loop {
            let several = self.spare.is_some_and(|s| s.stacks() > 1);
            let gain = self.exchange_step(several);
            sum = sum.wrapping_add(gain);
            if gain <= 0 {
                return if slips { sum } else { sum.max(0) };
            }
        }
    }

    /// What the stacks [`Plan::shed`] moved out of `kept` (the army before it; `shed` its slots)
    /// were worth, scaled as [`Plan::exchange_step`] scales a gain (survey §5.5 #87's fixed side,
    /// AI-Q67): each stack's AI value times its count's low 16 bits, times the advantage over 40,
    /// rounded up, so the steps' gains (each rounded down, and never above the AI value they put
    /// in) net no more than the army's change.
    // rule: CPU-ARM-004
    fn shed_loss(&self, kept: &Army, shed: &[(usize, usize)]) -> i32 {
        let advantage = i32::from(self.advantage);
        shed.iter()
            .filter_map(|&(at, _)| kept.0[at])
            .fold(0_i32, |loss, (creature, count)| {
                let worth = ai_value(self.rules, creature).wrapping_mul(short(count).into());
                let scaled = advantage.wrapping_mul(worth);
                let ceil = scaled.wrapping_neg().div_euclid(40).wrapping_neg();
                loss.wrapping_add(ceil)
            })
    }

    /// How many of `offer` the plan's resources pay: its count, at most each resource's stock over
    /// the creature's cost of it (a resource with a cost and no stock: 0).
    fn affordable(&self, offer: Offer) -> i32 {
        let costs = creature_costs(self.rules, offer.creature);
        costs
            .iter()
            .zip(self.resources.iter().copied().chain(core::iter::repeat(0)))
            .filter(|&(&cost, _)| cost > 0)
            .fold(i32::from(offer.count), |most, (&cost, stock)| {
                most.min(if stock > 0 { stock / cost } else { 0 })
            })
    }

    /// One offer's purchase as `ai_army_purchase_step` 0x42D420 weighs it (CPU-ARM-005): with a
    /// count, its count when free, else as many as the resources pay; its [`Plan::marginal`],
    /// above 0 and not free with the costs weighed ([`Plan::weighed`]) less its
    /// [`weighted_cost`] times the count, but never more than three quarters of it (truncated).
    /// The gain (above 0), the count and the slot; none without a gain.
    // rule: CPU-ARM-005
    fn offer_gain(&self, index: usize) -> Option<(i32, i32, usize)> {
        let offer = self.offers[index];
        if offer.count <= 0 {
            return None;
        }
        let count = if offer.free {
            i32::from(offer.count)
        } else {
            self.affordable(offer)
        };
        if count <= 0 {
            return None;
        }
        let (mut gain, slot) = self.marginal(offer.creature, short(count), false);
        // A gain above 0 has a slot (`marginal`'s none is worth 0).
        let slot = slot.filter(|_| gain > 0)?;
        if !offer.free && self.weighed {
            let cost = weighted_cost(self.weights, &creature_costs(self.rules, offer.creature))
                .wrapping_mul(count);
            let most = gain.wrapping_mul(3) / 4;
            gain = gain.wrapping_sub(cost.min(most));
        }
        Some((gain, count, slot))
    }

    /// Buys `count` of offer `index` into `slot` (`ai_army_purchase_step` 0x42D420's end;
    /// CPU-ARM-005): [`Plan::put`], the resources less its cost (when not free), the offer's
    /// count less the count. Returns where the displaced stack went.
    // rule: CPU-ARM-005
    fn take(&mut self, index: usize, count: i32, slot: usize) -> Option<Displaced> {
        let offer = self.offers[index];
        let displaced = self.put(offer.creature, short(count), slot);
        if !offer.free {
            let costs = creature_costs(self.rules, offer.creature);
            let n = i32::from(short(count));
            for (stock, cost) in self.resources.iter_mut().zip(costs) {
                *stock = stock.wrapping_sub(cost.wrapping_mul(n));
            }
        }
        self.offers[index].count = offer.count.wrapping_sub(short(count));
        displaced
    }

    /// One purchase of the plan's offers (`ai_army_purchase_step` 0x42D420 without the trades;
    /// CPU-ARM-005): the alignments recounted; each offer's [`Plan::offer_gain`]; the best (the
    /// first on ties) is bought ([`Plan::take`]) and its gain returned (else 0).
    // rule: CPU-ARM-005
    fn purchase_step(&mut self) -> i32 {
        self.best().map_or(0, |(gain, index, count, slot)| {
            let _ = self.take(index, count, slot);
            gain
        })
    }

    /// The purchase [`Plan::purchase_step`] would make, not made: the alignments recounted, each
    /// offer's [`Plan::offer_gain`], the best (the first on ties): its gain, its offer, its count
    /// and its slot.
    // rule: CPU-ARM-005
    fn best(&mut self) -> Option<(i32, usize, i32, usize)> {
        self.recount();
        let mut best: Option<(i32, usize, i32, usize)> = None;
        for index in 0..self.offers.len() {
            let gain = self.offer_gain(index);
            if let Some((gain, count, slot)) = gain
                && best.is_none_or(|(most, ..)| gain > most)
            {
                best = Some((gain, index, count, slot));
            }
        }
        best
    }

    /// The next purchase of the plan's run at a map dwelling or a Refugee Camp
    /// (`ai_army_plan_run` 0x42D690 from `ai_dwelling_visit` 0x527B00 and `ai_refugee_camp_hire`
    /// 0x527E10, its trades made before the visit: CPU-ARM-010; CPU-ANS-006), on copies of the
    /// hero's `army` with no spare and the player's `resources`, with the Alliance's factions `join` and the
    /// hero's own `morale`: the army's later stacks of a slot's creature merged into it (no spare:
    /// nothing shed), then [`Plan::purchase_step`]'s choice: its offer, its count and whether its
    /// slot holds another creature (the purchase would displace it, lost). None without a gain.
    // rule: CPU-ANS-006
    pub(super) fn next_purchase(
        &mut self,
        army: &[ArmyStack],
        resources: Vec<i32>,
        own: (&'a [FactionId], i16),
    ) -> Option<(Offer, i32, bool)> {
        self.led(army, resources, own);
        self.best().map(|(_, index, count, slot)| {
            let offer = self.offers[index];
            let held = self.army.0[slot];
            (offer, count, held.is_some_and(|(c, _)| c != offer.creature))
        })
    }

    /// The plan's copies as a run without a spare starts (`ai_army_plan_run` 0x42D690 to
    /// 0x42D719): `army`, its later stacks of a slot's creature merged into it (no spare: nothing
    /// shed), the `resources`, the factions the Alliance joins and the hero's own morale.
    fn led(
        &mut self,
        army: &[ArmyStack],
        resources: Vec<i32>,
        (join, morale): (&'a [FactionId], i16),
    ) {
        self.army = Army::of(army);
        self.morale = morale;
        self.resources = resources;
        self.join = join;
        self.spare = None;
        let _ = self.army.merge_types();
    }

    /// The same run to its end ([`Plan::next_purchase`]'s arguments; CPU-ARM-010): its purchases
    /// while they gain, none paid with trades. The army it leaves and the slots of `army`'s stacks
    /// whose creature it displaced.
    // rule: CPU-ARM-010
    pub(super) fn bought(
        &mut self,
        army: &[ArmyStack],
        resources: Vec<i32>,
        own: (&'a [FactionId], i16),
    ) -> (Army, Vec<usize>) {
        self.led(army, resources, own);
        let start = self.army;
        while self.purchase_step() > 0 {}
        let creature = |slot: Slot| slot.map(|(creature, _)| creature);
        let lost = (0..SLOTS)
            .filter(|&at| start.0[at].is_some())
            .filter(|&at| creature(start.0[at]) != creature(self.army.0[at]))
            .collect();
        (self.army, lost)
    }

    /// The value of buying the plan's offers into an army (`ai_army_purchase_value` 0x42D780;
    /// CPU-ARM-005): on copies of `army`, the `spare` army (none: no spare) and `resources` (by
    /// resource), with the Alliance's factions `join` and the hero's own `morale`: the army's
    /// later stacks of a slot's creature merged into it, [`Plan::shed`], then
    /// [`Plan::purchase_step`] while it gains; the gains summed. The offers' counts and the gain
    /// are the plan's (its +0x18 the caller reads).
    // rule: CPU-ARM-005
    pub(super) fn purchase_value(
        &mut self,
        (army, spare): (&[ArmyStack], Option<&[ArmyStack]>),
        resources: Vec<i32>,
        (join, morale): (&'a [FactionId], i16),
    ) -> i32 {
        self.army = Army::of(army);
        self.morale = morale;
        self.resources = resources;
        self.join = join;
        self.spare = spare.map(Army::of);
        let _ = self.army.merge_types();
        let _ = self.shed();
        let mut sum = 0_i32;
        loop {
            let gain = self.purchase_step();
            sum = sum.wrapping_add(gain);
            if gain <= 0 {
                return sum;
            }
        }
    }

    /// The army a hero hired in a town would lead out (`ai_town_hero_prospects` 0x431BD0 at
    /// 0x431C98 to 0x431DC8; CPU-TWN-014), on the plan's offers (the town's recruits): on copies
    /// of the hero's `army` and the town's shown army `garrison` (the spare), with the Alliance's
    /// factions `join`, the hero's own `morale` and its primary sum `advantage` (no other hero;
    /// at least 0), the exchange ([`Plan::exchange_value`]: the army's later stacks of a slot's
    /// creature merged into it, [`Plan::shed`], [`Plan::exchange_step`] while it gains) and the
    /// formation (`ai_army_arrange` 0x42D8E0, `arrange::arranged`, its counts not wrapped); then
    /// the run (`ai_army_plan_run` 0x42D690) on `resources` without trades: the merges, the shed,
    /// [`Plan::purchase_step`] while it gains. The army and the resources left.
    // rule: CPU-TWN-014
    pub(super) fn prospect(
        &mut self,
        (army, garrison): (&[ArmyStack], &[ArmyStack]),
        resources: Vec<i32>,
        (join, morale, advantage): (&'a [FactionId], i16, i16),
    ) -> (Army, Vec<i32>) {
        let _ = self.exchange_value((army, garrison), (join, morale, advantage));
        self.army = arrange::arranged(self.rules, &self.army);
        self.resources = resources;
        let _ = self.army.merge_types();
        let _ = self.shed();
        while self.purchase_step() > 0 {}
        (self.army, core::mem::take(&mut self.resources))
    }
}

/// `creature`'s cost by resource in the core's order (`creature_cost_array` 0x54E7C0's seven
/// `i32`), none for one the core lacks.
pub(super) fn creature_costs(rules: &GameRuleset, creature: CreatureTypeId) -> Vec<i32> {
    let core = rules.core();
    let mut costs = vec![0_i32; core.resources().len()];
    for &(resource, amount) in info(rules, creature).map_or(&[][..], |c| &c.cost[..]) {
        costs
            .get_mut(resource.index())
            .into_iter()
            .for_each(|c| *c = word(amount));
    }
    costs
}

/// A cost's worth to a player (`ai_weighted_cost` 0x526CC0; CPU-ARM-005), `weights` its resource
/// weights (`Record::weights`): over the resources in order, the running total plus the cost
/// times the weight, in double precision, truncated at each step.
// rule: CPU-ARM-005
pub(super) fn weighted_cost(weights: &[SignedX87], costs: &[i32]) -> i32 {
    costs
        .iter()
        .zip(weights)
        .fold(0_i32, |total, (&cost, &weight)| {
            SignedX87::int(cost.into())
                .times(weight)
                .plus(SignedX87::int(total.into()))
                .ftol()
        })
}
