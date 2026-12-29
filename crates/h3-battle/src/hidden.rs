//! A hidden battle's end by the simulation (E31 T5f1, AI-Q66; BAT-END-004): a battle no human
//! watches (the original's Quick Combat, `battle_is_hidden` 0x46A4A0; the game marks one with no
//! human side, GAM-BAT-016, or whose human sides' players all have Quick Combat on, GAM-BAT-017) that is still fought past its 30th round is ended as
//! `battle_winner` 0x4762F0 ends it: `battle_sim_finish_stacks` 0x476200 fights both armies as they
//! stood at the battle's start again by the simulated combat (`sim_battle_finish` 0x427210,
//! [`crate::estimate`]) and writes the result into the living army stacks, before the end's test.
//! Without it a battle neither side can win nor leave never ends (E31 T5e2's finding 1: a Psychic
//! Elemental against regenerating Wights that defend).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::MAX_ARMY_SLOTS;
use h3_content_battle::BattleRuleset;
use h3_contracts::{ArmyStack, BattleHero, BattleSetup, BattleSide, FortLevel};
use h3_kernel::arith::{SINGLE_BITS, X87};
use h3_kernel::{Rng, StateHasher};

use crate::estimate::{self, EstimateHero, Ground};
use crate::{BattleState, Sink, StackId, StackTraits};

/// The rounds a hidden battle is fought before the simulation ends it: `battle_winner` 0x4762F0
/// runs it when the round (+0x13D6C, the first round's 1) is above 30 (0x4762FF).
pub const HIDDEN_ROUNDS: u16 = 30;

/// The lowest and highest factor in hundredths a side's simulated army is scaled by
/// (`sim_battle_finish`'s two `random_between(75, 125)`, 0x42723C and 0x427260;
/// `ai_quick_battle`'s, 0x4270EC and 0x427110).
const FACTORS: (u32, u32) = (75, 125);

/// What the simulation reads of a hidden battle, kept from its setup: the armies as they stood
/// at its start (the original's +0x54C4, which the battle leaves untouched until its end), each
/// side's hero (+0x53CC; its spell points are the battle's at the time, as the original reads the
/// record) and the fort the attacker faces (+0x53C8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Hidden {
    armies: [Vec<ArmyStack>; 2],
    heroes: [Option<BattleHero>; 2],
    fort: FortLevel,
}

impl Hidden {
    /// What a battle set up from `setup` keeps.
    fn of(setup: &BattleSetup) -> Self {
        Self {
            armies: [setup.attacker.stacks.clone(), setup.defender.stacks.clone()],
            heroes: setup.heroes.clone(),
            fort: setup.siege.as_ref().map_or(FortLevel::None, |s| s.fort),
        }
    }

    /// The same battle with `hero` as `side`'s hero: a search agent's world, whose other hero is
    /// a guess (ADR-0025 point 12a).
    pub(crate) fn with_hero(&self, side: BattleSide, hero: BattleHero) -> Self {
        let mut hidden = self.clone();
        hidden.heroes[side.index()] = Some(hero);
        hidden
    }

    /// Hashes the armies and the fort; the heroes are the battle's own, hashed with its state.
    pub(crate) fn hash_into(&self, h: &mut StateHasher) {
        for army in &self.armies {
            h.write_len(army.len());
            for stack in army {
                h.write_u8(stack.slot);
                h.write_u32(u32::try_from(stack.creature.index()).unwrap_or(u32::MAX));
                h.write_u32(stack.count);
            }
        }
        h.write_u8(fort_code(self.fort));
    }
}

/// The fort level's code in the state hash.
pub(crate) const fn fort_code(fort: FortLevel) -> u8 {
    match fort {
        FortLevel::None => 0,
        FortLevel::Fort => 1,
        FortLevel::Citadel => 2,
        FortLevel::Castle => 3,
    }
}

impl BattleState {
    /// Marks the battle hidden (GAM-BAT-016, GAM-BAT-017; BAT-END-004): no human watches it, so once it is
    /// still fought past round [`HIDDEN_ROUNDS`] the simulated combat ends it. `setup` is the one
    /// the battle was set up from: the simulation fights its armies and heroes. A battle is
    /// hidden only when its caller says so (the game, for a battle with no human side or whose
    /// human sides' players all have Quick Combat on), so a battle of its own (a test, the battle env) is fought to its end as before.
    pub fn hide(&mut self, setup: &BattleSetup) {
        self.hidden = Some(Arc::new(Hidden::of(setup)));
    }

    /// Whether the battle is hidden ([`Self::hide`]).
    pub const fn is_hidden(&self) -> bool {
        self.hidden.is_some()
    }
}

/// What the simulation reads, if the battle is hidden, past round [`HIDDEN_ROUNDS`] and not over
/// (BAT-END-004: `battle_winner` 0x4762F0's test, 0x4762FF): [`finish`] is due.
#[inline]
pub(crate) fn due(state: &BattleState) -> Option<Arc<Hidden>> {
    state
        .hidden
        .as_ref()
        .filter(|_| state.round > HIDDEN_ROUNDS && state.result.is_none())
        .cloned()
}

/// Both sides after two armies fought by the simulated combat ([`simulate`]), by side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Simulated {
    /// Each side's strength left (`sim_combat`'s +0x1C): 0 a beaten side.
    pub strength: [i32; 2],
    /// Each army's stacks left, none of a beaten side's (`estimate::Side::survivors`).
    pub survivors: [Vec<ArmyStack>; 2],
    /// Each side's hero's spell points left, 0 without a hero (the original's 16-bit store).
    pub mana: [u16; 2],
}

/// Two armies fought by the simulated combat ([`crate::estimate`]) as the original's rules set it
/// up, a hidden battle's end (`sim_battle_finish` 0x427210) and the battle with no human side
/// (`ai_quick_battle` 0x4270C0) alike: two draws from `rng`, the attacker's factor then the
/// defender's, each `random_between(75, 125)` / 100 in single precision; the attacker's side
/// (`armies[0]`, its hero against the defender's, facing the walls of `fort`) and the defender's
/// (no walls), both on `ground` ([`estimate::side`]), fought ([`estimate::run`]).
pub fn simulate(
    ruleset: &BattleRuleset,
    armies: [&[ArmyStack]; 2],
    heroes: [Option<EstimateHero<'_>>; 2],
    (fort, ground): (FortLevel, Ground),
    rng: &mut Rng,
) -> Simulated {
    let factors = [(); 2].map(|()| factor(rng.range_inclusive(FACTORS.0, FACTORS.1)));
    let side = |i: usize, fort| {
        let sides = (heroes[i], heroes[1 - i]);
        estimate::side(ruleset, armies[i], factors[i], sides, fort, ground)
    };
    let (mut a, mut b) = (side(0, fort), side(1, FortLevel::None));
    estimate::run(ruleset, &mut a, &mut b);
    Simulated {
        strength: [a.strength(), b.strength()],
        survivors: [a.survivors(armies[0]), b.survivors(armies[1])],
        mana: [&a, &b].map(|side| u16::try_from(side.mana()).unwrap_or(u16::MAX)),
    }
}

/// A hidden battle past round [`HIDDEN_ROUNDS`] ended by the simulation (BAT-END-004;
/// `battle_sim_finish_stacks` 0x476200 with `sim_battle_finish` 0x427210), at each test of the
/// battle's end (`battle_winner` 0x4762F0 runs it before its own test, so again at every later
/// test while the battle goes on): the armies as they stood at the battle's start fought by the
/// simulated combat ([`simulate`]: its two draws from the battle's stream, the fort the attacker
/// faces, the battle's ground); each hero's spell points become its side's left; then every living
/// stack from an army slot, not a war machine, takes its slot's simulated count, a stack whose
/// slot the simulation emptied dying (its binds and clone released, as at any death). The stacks
/// that died before stay dead and the stacks the battle created keep their counts, as the
/// original's loop leaves them (0x47628A, 0x4762A1). The ground is the battle's own battlefield
/// and anti-magic garrison (the original's map tile, 0x53BC, for both sides); a hero's available
/// spells are its book's (the setup carries no others).
// rule: BAT-END-004
pub(crate) fn finish<S: Sink>(
    state: &mut BattleState,
    ruleset: &BattleRuleset,
    hidden: &Hidden,
    sink: &mut S,
) {
    let heroes: [Option<BattleHero>; 2] = [0, 1].map(|i| {
        hidden.heroes[i].clone().map(|mut hero| {
            hero.magic.mana = state.heroes[i]
                .as_ref()
                .map_or(hero.magic.mana, |record| record.view.mana);
            hero
        })
    });
    let spells: [Vec<_>; 2] = [0, 1].map(|i| {
        heroes[i]
            .as_ref()
            .and_then(|h| h.magic.spell_book.clone())
            .unwrap_or_default()
    });
    let estimates: [Option<EstimateHero<'_>>; 2] = [0, 1].map(|i| {
        heroes[i].as_ref().map(|hero| EstimateHero {
            hero,
            spells: &spells[i],
        })
    });
    let ground = Ground {
        battlefield: state.battlefield,
        no_casting: state.anti_magic,
    };
    let armies = hidden.armies.each_ref().map(Vec::as_slice);
    let fought = simulate(
        ruleset,
        armies,
        estimates,
        (hidden.fort, ground),
        &mut state.rng,
    );
    for (record, &mana) in state.heroes.iter_mut().zip(&fought.mana) {
        if let Some(record) = record {
            record.view.mana = mana;
        }
    }
    let mut emptied = Vec::new();
    for (i, s) in state.stacks.as_mut_slice().iter_mut().enumerate() {
        if !s.is_alive()
            || s.is_created()
            || s.has(StackTraits::WAR_MACHINE)
            || usize::from(s.slot) >= MAX_ARMY_SLOTS
        {
            continue;
        }
        s.count = fought.survivors[s.side.index()]
            .iter()
            .find(|stack| stack.slot == s.slot)
            .map_or(0, |stack| stack.count);
        if s.count == 0 {
            s.top_hp = 0;
            emptied.push(StackId(u8::try_from(i).unwrap_or(u8::MAX)));
        }
    }
    for id in emptied {
        crate::created::died(state, ruleset, id, sink);
    }
}

/// A side's factor: `n` / 100 stored in single precision (0x42724C to 0x42725D), widened exactly.
fn factor(n: u32) -> X87 {
    X87::ratio(n, 100, SINGLE_BITS).unwrap_or(X87::ONE)
}
