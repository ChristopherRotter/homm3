//! Tests of the formation (E31 T3a) on the town fixtures with the gog a shooter (speed 2; the imp
//! 5): the order of the reading (the shooters from the fastest into 0, 2, 4, 6, 1, 3, 5, the others
//! from the slowest into the first empty slots, equal speeds in slot order) and the moves that
//! bring a hero's army into it, a split exchanging two stacks of one creature.

use alloc::vec::Vec;

use h3_content::CreatureTypeId;
use h3_contracts::ArmyStack;

use super::*;
use crate::computer::errand::{Errand, Routine};
use crate::computer::towns::tests::game;
use crate::computer::trades::tests::{drive, market_rules_with, rich};
use crate::{GameCommand, HeroArmy};

const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const HERO: HeroId = HeroId::new(0);

/// An army of `stacks` (creature, count) in slots 0 up.
fn army_of(stacks: &[(CreatureTypeId, u32)]) -> Army {
    let stacks: Vec<ArmyStack> = (0..)
        .zip(stacks)
        .map(|(slot, &(creature, count))| ArmyStack {
            slot,
            creature,
            count,
        })
        .collect();
    Army::of(&stacks)
}

// covers: CPU-ARM-007
#[test]
fn the_shooters_take_the_even_slots_from_the_fastest_and_the_others_fill_in() {
    let rules = market_rules_with(40, true);
    let mixed = army_of(&[(IMP, 1), (GOG, 2), (IMP, 3), (GOG, 4)]);
    let order = army_of(&[(GOG, 4), (IMP, 1), (GOG, 2), (IMP, 3)]);
    assert_eq!(arranged(&rules, &mixed), order);
    let five = army_of(&[
        (GOG, 1),
        (GOG, 2),
        (GOG, 3),
        (GOG, 4),
        (GOG, 5),
        (IMP, 6),
        (IMP, 7),
    ]);
    let order = army_of(&[
        (GOG, 5),
        (GOG, 1),
        (GOG, 4),
        (IMP, 6),
        (GOG, 3),
        (IMP, 7),
        (GOG, 2),
    ]);
    assert_eq!(arranged(&rules, &five), order);
}

// covers: CPU-ARM-007
#[test]
fn a_formation_moves_one_stack_a_call_and_splits_two_of_one_creature() {
    let rules = market_rules_with(40, true);
    let h = |slot| At(Bar::Hero(HERO), slot);
    let formed = |stacks: &[(CreatureTypeId, u32)]| {
        let custom: Vec<ArmyStack> = (0..)
            .zip(stacks)
            .map(|(slot, &(creature, count))| ArmyStack {
                slot,
                creature,
                count,
            })
            .collect();
        let mut state = game(&rules, 0, |setup| {
            setup.heroes[0].army = HeroArmy::Custom(custom);
        });
        let formation = Formation::new(&state, &rules, HERO);
        let target = formation.target;
        let errand = Errand::of(Routine::Formation(formation));
        let commands = drive(&mut state, &rules, &mut rich(), errand);
        let army = Army::of(&state.adventure().hero(HERO).unwrap().army);
        assert_eq!(army, target);
        commands
    };
    let moves = [
        Step::Move(h(3), h(0)),
        Step::Move(h(3), h(1)),
        Step::Move(h(3), h(2)),
    ];
    let mixed = [(IMP, 1), (GOG, 2), (IMP, 3), (GOG, 4)];
    assert_eq!(formed(&mixed), moves.map(Step::command));
    let split = [Step::Split(h(1), h(0), 4), Step::Move(h(1), h(2))];
    assert_eq!(formed(&[(GOG, 2), (GOG, 4)]), split.map(Step::command));
    // In order already: nothing.
    assert_eq!(formed(&[(GOG, 4), (IMP, 1)]), Vec::<GameCommand>::new());
}

/// AI-QUIRK-3 (survey §5.5 #27, #82): the original's formation keeps a count in 16 signed bits
/// (40 000 comes back as −25 536, 65 536 as 0); the port's keeps every count, in its order and in
/// the moves that bring the army into it. It reads no profile, so the same under each.
// covers: CPU-ARM-007
#[test]
fn a_formation_keeps_counts_past_16_bits() {
    let rules = market_rules_with(40, true);
    let stacks = [(IMP, 40_000), (GOG, 65_536)];
    let order = army_of(&[(GOG, 65_536), (IMP, 40_000)]);
    assert_eq!(arranged(&rules, &army_of(&stacks)), order);
    let mut state = game(&rules, 0, |setup| {
        setup.heroes[0].army = HeroArmy::Custom(
            (0..)
                .zip(stacks)
                .map(|(slot, (creature, count))| ArmyStack {
                    slot,
                    creature,
                    count,
                })
                .collect(),
        );
    });
    let errand = Errand::of(Routine::Formation(Formation::new(&state, &rules, HERO)));
    let commands = drive(&mut state, &rules, &mut rich(), errand);
    assert_eq!(commands.len(), 1);
    assert_eq!(Army::of(&state.adventure().hero(HERO).unwrap().army), order);
}
