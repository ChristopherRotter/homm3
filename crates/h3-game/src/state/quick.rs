//! The battle with no human side decided at its start (GAM-BAT-018, `AI-QUIRK-7`; the user,
//! 2026-11-30 and 2026-12-21; E31's quick battle): the original's `adventure_battle` 0x4AD470 fights no
//! battle whose sides' players both do not count as human, `ai_quick_battle` 0x4270C0 decides it
//! by the simulated combat (`h3_battle::simulate`) and `sim_battle_result` 0x426EE0 writes the
//! outcome. Here the simulation makes the battle's `BattleOutcome` and the battle's own end applies
//! it ([`GameState::apply_outcome`]), so what follows a battle is written once.

use alloc::vec::Vec;

use h3_adventure::BattleStart;
use h3_battle::Simulated;
use h3_battle::estimate::EstimateHero;
use h3_content::{Ruleset, SpellId};
use h3_contracts::{
    Army, ArmyStack, BattleHero, BattleOutcome, BattleResult, BattleSide, HeroId, HeroOutcome,
    PlayerId, StackOrigin, StackRecord,
};
use h3_heroes::{HeroDetails, available_spells, learns_spell};
use h3_kernel::{Rng, StreamId};

use super::GameState;
use super::battle::owners_seeing;
use crate::GameRuleset;
use crate::command::{AdventureSink, GameEvent, Sink};
use crate::computer::{battle_ground, town_walls};

/// What the simulated combat and the Eagle Eye read of a side's hero: its battle hero and its
/// available spells.
type Reads = (BattleHero, Vec<SpellId>);

/// How a battle on the map was decided, where its outcome does not do the same after both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Decided {
    /// Fought (or ended by the simulation past its 30th round, BAT-END-004).
    Fought,
    /// By the simulated combat at its start (GAM-BAT-018).
    Quick,
}

/// Of a hundred beaten heroes of a quick battle, those that retreat (0x426F3F: a draw of 0 to 99
/// below 60).
const RETREATS: u32 = 60;

impl GameState {
    /// Decides the battle of `start` between the players `owners`, both no human's, at once
    /// (GAM-BAT-018, `AI-QUIRK-7`; `ai_quick_battle` 0x4270C0, `sim_battle_result` 0x426EE0):
    /// the visitor's army against `defender`, the defending side's (a monster's as split), each
    /// with its hero as it stands (a siege's bonuses of the town do not enter: the simulation
    /// reads the hero's record), fought by the simulated combat (`h3_battle::simulate`) on the
    /// battle's own stream from `seed`, the visitor facing the town's walls in a siege, on the
    /// tile's special ground and under its anti-magic garrison.
    ///
    /// The attacker wins while its side has a strength above 0 (0x427182), else the defender, or
    /// nobody with both at 0; the beaten side's army is gone. A winner's hero that beat a hero draws 0 to 99 (0x426F3A):
    /// below [`RETREATS`] the beaten hero retreats, else it is defeated. The winner's hero learns
    /// with its Eagle Eye the lowest spell the beaten hero has ([`eagle_eye`]). A side whose
    /// strength is left without a creature (the simulated spells change the stacks and not the
    /// strength, 0x4259A2) has not won, so no hero stays on the map without an army: the other
    /// wins, or nobody, as a battle both sides lost.
    ///
    /// The players that see the defending hero only since the jump that met it are told it came into
    /// their sight first (`BattleStart::newly`, ADV-FOG-004). Told to the owners as the battle's
    /// start and its end ([`GameEvent::BattleStarted`], hidden,
    /// and `BattleEnded`), with none of its events between: a battle over at its start is told so
    /// too, so an observer pairs them. The outcome then does what every battle's does
    /// ([`Self::apply_outcome`], [`Decided::Quick`]).
    // rule: GAM-BAT-018
    pub(super) fn quick_battle<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        start: &BattleStart,
        (owners, heroes): ([Option<PlayerId>; 2], [Option<HeroId>; 2]),
        (defender, seed): (Vec<ArmyStack>, u64),
        sink: &mut S,
    ) {
        let core = rules.core();
        let tile = start.tile;
        // A battle at a town is a siege at its entrance (`town::siege_setup`).
        let town = start
            .town
            .filter(|&town| self.adventure.map().town_at(tile) == Some(town));
        let reads: [Option<Reads>; 2] = heroes.map(|hero| {
            hero.and_then(|hero| self.hero(hero).zip(self.battle_hero(rules, hero)))
                .map(|(details, hero)| (hero, available_spells(details, core).unwrap_or_default()))
        });
        let estimates = reads.each_ref().map(|reads| {
            let reads = reads.as_ref();
            reads.map(|(hero, spells)| EstimateHero { hero, spells })
        });
        let armies = [&start.attacker.army[..], &defender[..]];
        let walls = town_walls(self, rules, town);
        let field = (walls, battle_ground(self, rules, tile));
        let mut rng = Rng::for_stream(seed, StreamId::BATTLE);
        let fought = h3_battle::simulate(rules.battle(), armies, estimates, field, &mut rng);
        let winner = winner(&fought);
        let duel = heroes.iter().all(Option::is_some);
        let result = match winner {
            None => BattleResult::Draw,
            Some(side) if duel && rng.range_inclusive(0, 99) < RETREATS => {
                BattleResult::Retreat(side.opponent())
            }
            Some(side) => BattleResult::Victory(side),
        };
        let mut survivors = fought.survivors;
        for side in BattleSide::BOTH.into_iter().filter(|&s| winner != Some(s)) {
            survivors[side.index()].clear();
        }
        let learned = winner.and_then(|side| {
            let [won, lost] = [side, side.opponent()].map(BattleSide::index);
            let own = (heroes[won].and_then(|hero| self.hero(hero))).zip(reads[won].as_ref());
            own.zip(reads[lost].as_ref())
                .and_then(|(own, (_, theirs))| eagle_eye(core, own, theirs))
        });
        let outcome = BattleOutcome {
            result,
            stacks: [0, 1].map(|i| records(armies[i], &survivors[i])),
            survivors: survivors.map(|stacks| Army { stacks }),
            // The machines stand outside the simulation: none is lost, none recorded.
            war_machines: [Vec::new(), Vec::new()],
            surrender_cost: None,
            heroes: BattleSide::BOTH.map(|side| {
                reads[side.index()].as_ref().map(|_| HeroOutcome {
                    mana: fought.mana[side.index()],
                    learned: (learned.filter(|_| winner == Some(side)))
                        .into_iter()
                        .collect(),
                })
            }),
            rounds: 0,
        };
        // rule: ADV-FOG-004
        // A hero a jump's exit showed is told before the battle names it: beaten, it leaves the
        // map in this command, and no view would have shown it.
        if let Some(hero) = heroes[1] {
            let sink = &mut AdventureSink(&mut *sink);
            self.adventure
                .tell_seen(&self.heroes, hero, start.newly, sink);
        }
        sink.emit(GameEvent::BattleStarted {
            heroes,
            tile,
            hidden: true,
            seen_by: owners_seeing(owners),
        });
        let sides = (owners, heroes, tile);
        self.apply_outcome(rules, sides, town, (&outcome, Decided::Quick), sink);
    }
}

/// The side that won: the attacker's, else the defender's, that has a strength above 0 and a
/// creature; none when both armies were beaten at once.
// rule: GAM-BAT-018
fn winner(fought: &Simulated) -> Option<BattleSide> {
    BattleSide::BOTH.into_iter().find(|side| {
        let i = side.index();
        fought.strength[i] > 0 && !fought.survivors[i].is_empty()
    })
}

/// The stack records of `army` with `left` of it after the fight.
fn records(army: &[ArmyStack], left: &[ArmyStack]) -> Vec<StackRecord> {
    army.iter()
        .map(|stack| StackRecord {
            origin: StackOrigin::Army(stack.slot),
            creature: stack.creature,
            start: stack.count,
            end: left
                .iter()
                .find(|s| s.slot == stack.slot)
                .map_or(0, |s| s.count),
        })
        .collect()
}

/// The spell a quick battle's winner learns by its Eagle Eye (0x427011 to 0x427090; GAM-BAT-018):
/// of the spells the beaten hero has (`theirs`, learned or by its artifacts, in spell order,
/// whether it cast them or not) the first the winner's Eagle Eye takes (HER-SPL-004: a combat spell
/// it has not learned of a level its skill reaches), it does not have already and it may learn
/// (HER-SPL-006: a spell book worn, its Wisdom's level); no chance is drawn.
// rule: GAM-BAT-018
fn eagle_eye(
    core: &Ruleset,
    (details, (hero, own)): (&HeroDetails, &Reads),
    theirs: &[SpellId],
) -> Option<SpellId> {
    let eye = hero.magic.eagle_eye.as_ref()?;
    theirs.iter().copied().find(|spell| {
        eye.spells.contains(spell) && !own.contains(spell) && learns_spell(details, core, *spell)
    })
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use h3_content::CreatureTypeId;

    use super::*;

    /// A side needs both a strength and a creature to win: the simulated spells can leave one
    /// without the other (survey `E31-computer-player.md` §5.5 #66).
    // covers: GAM-BAT-018
    #[test]
    fn a_side_wins_with_a_strength_and_a_creature() {
        let stack = ArmyStack {
            slot: 0,
            creature: CreatureTypeId::from_raw(0),
            count: 1,
        };
        let of = |strength, held: [bool; 2]| {
            winner(&Simulated {
                strength,
                survivors: held.map(|held| if held { vec![stack] } else { vec![] }),
                mana: [0; 2],
            })
        };
        let (attacker, defender) = (Some(BattleSide::Attacker), Some(BattleSide::Defender));
        assert_eq!(of([1, 0], [true, false]), attacker);
        assert_eq!(of([1, 1], [true, true]), attacker);
        assert_eq!(of([1, 1], [false, true]), defender);
        assert_eq!(of([0, 1], [false, true]), defender);
        assert_eq!(of([1, 0], [false, false]), None);
        assert_eq!(of([0, 0], [false, false]), None);
    }
}
