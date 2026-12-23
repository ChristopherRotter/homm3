//! Tests of the exchange carried out (E31 T3e; CPU-ARM-009) on the run's fixture
//! (`super::super::run::tests`: the town fixtures with the original's seven slots, the imp worth 10
//! and the gog its `rules_with` value, red's hero on T0's entrance, T0's garrison the upper bar):
//! each exchange driven to its end, its commands applied; the game's armies are then the ones the
//! plan's copies reach (`Plan::exchange_value` on the armies as they stood), slot for slot.

use alloc::vec::Vec;

use h3_adventure::SearchFog;

use super::*;
use crate::computer::armies::run::tests::{
    GOG, HERO, IMP, Stacks, armies, bars_of, rules_with, stacks,
};
use crate::computer::trades::tests::{RED, T0, rich, run};
use crate::computer::turn::primary_sum_of;
use crate::{GameCommand, GameRuleset, GameState};

/// The exchange of red's hero with T0's garrison on `state` driven to its end, each batch's
/// commands applied (an army command the engine refuses panics): the commands.
fn exchange_on(state: &mut GameState, rules: &GameRuleset) -> Vec<GameCommand> {
    let sum = primary_sum_of(state.hero(HERO).unwrap(), rules.core());
    let advantage = i16::try_from(sum).unwrap();
    let mut exchange = Exchange::new((HERO, T0), (false, 0, advantage));
    let mut record = rich();
    let mut commands = Vec::new();
    loop {
        let mut queue = Vec::new();
        let mut ctx = Ctx {
            state,
            rules,
            player: RED,
            record: &mut record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let on = exchange.next(&mut ctx, &mut queue);
        for step in queue {
            run(state, rules, step.command());
            commands.push(step.command());
        }
        if !on {
            return commands;
        }
        assert!(commands.len() < 20, "{commands:?}");
    }
}

/// The armies the plan's copies reach from `hero` and `upper` (`Plan::exchange_value`).
fn copies(
    rules: &GameRuleset,
    state: &GameState,
    (hero, upper): (Stacks<'_>, Stacks<'_>),
) -> (Army, Army) {
    let sum = primary_sum_of(state.hero(HERO).unwrap(), rules.core());
    let mut plan = Plan::new(rules, &[], Vec::new());
    let advantage = i16::try_from(sum).unwrap();
    let _ = plan.exchange_value((&stacks(hero), &stacks(upper)), (&[], 0, advantage));
    (plan.army, plan.spare.unwrap())
}

/// The exchange of `hero` with `upper` on `rules`: its commands, after checking that the game's
/// armies are then the plan's copies'.
fn exchanged(rules: &GameRuleset, (hero, upper): (Stacks<'_>, Stacks<'_>)) -> Vec<GameCommand> {
    let mut state = armies(rules, Some(hero), upper);
    let expected = copies(rules, &state, (hero, upper));
    let commands = exchange_on(&mut state, rules);
    let (garrison, visitor) = bars_of(&state);
    assert_eq!((Army::of(&visitor), Army::of(&garrison)), expected);
    commands
}

/// The hero's slot `at`.
const fn h(at: u8) -> At {
    At(Bar::Hero(HERO), at)
}

/// The garrison's slot `at`.
const fn g(at: u8) -> At {
    At(Bar::Garrison(T0), at)
}

// covers: CPU-ARM-009
#[test]
fn an_exchange_merges_and_sheds_then_moves_or_splits_off_each_transfer() {
    // Gogs worth 0: the hero's imps merged (slot 2 into 0), its gogs shed into the garrison's first
    // free slot; the garrison's imp stacks taken whole onto the hero's imps while it holds more
    // than one stack (the gogs count).
    let rules = rules_with(0);
    let hero = [(0, IMP, 3), (1, GOG, 2), (2, IMP, 1)];
    let upper = [(1, IMP, 4), (3, IMP, 5)];
    let commands = exchanged(&rules, (&hero, &upper));
    let steps = [
        Step::Move(h(2), h(0)),
        Step::Move(h(1), g(0)),
        Step::Move(g(3), h(0)),
        Step::Move(g(1), h(0)),
    ];
    assert_eq!(commands, steps.map(Step::command));
    // A lone stack of the hero's creature: all but one taken (the whole forced is worth −1), split
    // onto the hero's stack, its total there.
    let commands = exchanged(&rules, (&[(0, IMP, 3)], &[(2, IMP, 5)]));
    assert_eq!(commands, [Step::Split(g(2), h(0), 7).command()]);
}

// covers: CPU-ARM-009
#[test]
fn a_lone_stack_worth_more_swaps_with_the_weakest_into_the_slot_it_leaves() {
    // The garrison's 5 gogs, alone, forced into the hero's only slot: its imp goes back into the
    // slot the gogs leave, one move swapping the two; from slot 2 the imp goes into the garrison's
    // first free slot: the gogs land in the hero's free slot 1 first (its last stack never leaves
    // alone), then the imp goes out and the gogs into slot 0.
    let rules = rules_with(40);
    let hero = [(0, IMP, 1)];
    assert_eq!(
        exchanged(&rules, (&hero, &[(0, GOG, 5)])),
        [Step::Move(g(0), h(0)).command()]
    );
    assert_eq!(
        exchanged(&rules, (&hero, &[(2, GOG, 5)])),
        [
            Step::Move(g(2), h(1)),
            Step::Move(h(0), g(0)),
            Step::Move(h(1), h(0))
        ]
        .map(Step::command)
    );
}

// covers: CPU-ARM-009
#[test]
fn an_exchange_without_its_hero_ends_and_has_one_encoding() {
    let rules = rules_with(40);
    let mut state = armies(&rules, Some(&[(0, IMP, 1)]), &[]);
    let mut gone = Exchange::new((HeroId::new(9), T0), (true, -2, 3));
    let mut record = rich();
    let mut ctx = Ctx {
        state: &mut state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let mut queue = Vec::new();
    assert!(!gone.next(&mut ctx, &mut queue));
    assert!(queue.is_empty());
    let mut bytes = Vec::new();
    gone.encode(&mut bytes);
    assert_eq!(bytes, [9, 0, 0, 0, 0, 1, 0xFE, 0xFF, 3, 0, 0]);
    let mut reader = Reader(&bytes);
    assert_eq!(Exchange::decode(&mut reader), Some(gone));
    for end in 0..bytes.len() {
        assert_eq!(Exchange::decode(&mut Reader(&bytes[..end])), None, "{end}");
    }
}
