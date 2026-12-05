//! Tests of the run (E31 T3a) on the town fixtures: T0 sells the imp (building b7, 15 available,
//! 50 gold) and the gog (b8, 8, 100 gold; 10 gold and 3 wood with the market's fixture). The puts'
//! commands on every shape (the upper bar alone; a visiting hero's army with the upper bar as the
//! spare): the plan's put on copies of the game's armies, its commands applied, the game's armies
//! then the plan's slot for slot. Then whole runs: the merges and the shed as moves, the purchase
//! steps in their order, the trades of a candidate before its count, a purchase the trades left
//! unpaid dropped.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::Pos;
use h3_contracts::ArmyStack;
use h3_towns::{GarrisonCreature, GarrisonStack, TownCommand, TownHeroChange};

use super::*;
use crate::computer::armies::short;
use crate::computer::errand::{Errand, Routine};
use crate::computer::towns::tests::{game, rules_edited};
use crate::computer::trades::tests::{
    GOLD, RED, T0, TIMBER, drive, market_game, market_rules, rich, run,
};
use crate::{GameCommand, GameRuleset, GameSetup, HeroArmy};

pub(in crate::computer) const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
pub(in crate::computer) const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
pub(in crate::computer) const HERO: HeroId = HeroId::new(0);
pub(in crate::computer) const ENTRANCE: Pos = Pos::new(1, 1, 0);

/// A list of stacks: the slot, the creature, the count.
pub(in crate::computer) type Stacks<'s> = &'s [(u8, CreatureTypeId, u32)];

/// The town fixtures' rules (the gog's AI value `gog`) with armies of the original's seven slots.
pub(in crate::computer) fn rules_with(gog: u32) -> GameRuleset {
    rules_edited(
        (gog, 4),
        |_, _| {},
        |part| {
            part.params.as_mut().unwrap().army_slots = core::num::NonZeroU8::new(7).unwrap();
        },
    )
}

/// [`rules_with`] without AI-QUIRK-1 (each slip's fixed side).
fn rules_fixed(gog: u32) -> GameRuleset {
    rules_edited(
        (gog, 4),
        |core, _| crate::computer::tests::without_slips(core),
        |part| {
            part.params.as_mut().unwrap().army_slots = core::num::NonZeroU8::new(7).unwrap();
        },
    )
}

/// T0's dwelling of the imps (0) or the gogs (1).
fn dwelling(index: usize) -> BuildingId {
    BuildingId::from_index(7 + index).unwrap()
}

/// `stacks` as the game's.
pub(in crate::computer) fn stacks(list: Stacks<'_>) -> Vec<ArmyStack> {
    list.iter()
        .map(|&(slot, creature, count)| ArmyStack {
            slot,
            creature,
            count,
        })
        .collect()
}

/// T0's garrison of `list` in `setup`.
fn garrison(setup: &mut GameSetup, list: Stacks<'_>) {
    let stacks = list.iter().map(|&(slot, creature, count)| GarrisonStack {
        slot,
        creature: GarrisonCreature::Creature(creature),
        count,
    });
    setup.towns[0].garrison = Some(stacks.collect());
}

/// The fixture's game on `rules` with 9 000 gold, T0's garrison `upper`, red's hero on T0's
/// entrance with `visitor` when some.
pub(in crate::computer) fn armies(
    rules: &GameRuleset,
    visitor: Option<Stacks<'_>>,
    upper: Stacks<'_>,
) -> GameState {
    game(rules, 9_000, |setup| {
        garrison(setup, upper);
        visitor.into_iter().for_each(|list| {
            setup.heroes[0].pos = ENTRANCE;
            setup.heroes[0].army = HeroArmy::Custom(stacks(list));
        });
    })
}

/// The put of `count` `creature`s into slot `x` of the plan's army (the visitor's with `visit`,
/// the upper bar the spare; else the upper bar's) on `state`: the plan's put on copies of the
/// game's armies, its commands applied in order; the game's armies are then the plan's. The
/// commands, none when the engine has no room.
fn put(
    state: &mut GameState,
    rules: &GameRuleset,
    visit: bool,
    (creature, count, x): (CreatureTypeId, i32, usize),
) -> Option<Vec<Step>> {
    let adventure = state.adventure();
    let upper_army = Army::of(adventure.upper_bar(T0));
    let hero_army = Army::of(&adventure.hero(HERO).unwrap().army);
    let bar = upper(state, T0);
    let amount = u32::try_from(count).unwrap();
    let buy = vec![
        Step::Recruit(T0, dwelling(creature.index())),
        Step::Buy(creature, amount),
    ];
    let mut plan = Plan::new(rules, &[], Vec::new());
    let steps = if visit {
        plan.army = hero_army;
        plan.spare = Some(upper_army);
        let displaced = plan.put(creature, short(count), x);
        let after = plan.spare.unwrap();
        let put = (creature, count, x, displaced);
        let armies = (&hero_army, &upper_army, &after);
        visit_steps(armies, (bar, Bar::Hero(HERO)), put, buy)?
    } else {
        plan.army = upper_army;
        let displaced = plan.put(creature, short(count), x);
        upper_steps(bar, (&upper_army, x, displaced), buy)
    };
    for &step in &steps {
        run(state, rules, step.command());
    }
    let adventure = state.adventure();
    let upper_now = Army::of(adventure.upper_bar(T0));
    if visit {
        let hero_now = Army::of(&adventure.hero(HERO).unwrap().army);
        assert_eq!((hero_now, Some(upper_now)), (plan.army, plan.spare));
    } else {
        assert_eq!(upper_now, plan.army);
    }
    Some(steps)
}

/// `n` stacks of `creature` in slots 0 up, `count` each.
fn row(creature: CreatureTypeId, count: u32, n: u8) -> Vec<(u8, CreatureTypeId, u32)> {
    (0..n).map(|slot| (slot, creature, count)).collect()
}

// covers: CPU-ARM-006
#[test]
fn a_purchase_into_the_upper_bar_is_the_recruit_and_a_displaced_stack_is_dismissed() {
    let rules = rules_with(40);
    let g = |slot| At(Bar::Garrison(T0), slot);
    let buy = |creature: CreatureTypeId, n| {
        let index = creature.index();
        vec![Step::Recruit(T0, dwelling(index)), Step::Buy(creature, n)]
    };
    // Onto its stack, or into the first free slot.
    let mut state = armies(&rules, None, &[(0, IMP, 3)]);
    assert_eq!(
        put(&mut state, &rules, false, (IMP, 5, 0)),
        Some(buy(IMP, 5))
    );
    assert_eq!(
        put(&mut state, &rules, false, (GOG, 2, 1)),
        Some(buy(GOG, 2))
    );
    // A full bar: the stack replaced dismissed first, the purchase landing in its slot.
    let imps: Vec<_> = (0..7)
        .map(|slot| (slot, IMP, u32::from(slot) + 1))
        .collect();
    let mut state = armies(&rules, None, &imps);
    let first = [vec![Step::Dismiss(g(3))], buy(GOG, 2)].concat();
    assert_eq!(put(&mut state, &rules, false, (GOG, 2, 3)), Some(first));
    // With room: the purchase lands in a free slot, the stack replaced is dismissed and the
    // purchase moved into its slot.
    let mut state = armies(&rules, None, &[(0, IMP, 3), (1, IMP, 2)]);
    let after = [Step::Dismiss(g(1)), Step::Move(g(2), g(1))];
    let moved = [buy(GOG, 2), after.to_vec()].concat();
    assert_eq!(put(&mut state, &rules, false, (GOG, 2, 1)), Some(moved));
    // A garrison hero's army is the upper bar.
    let mut setup_state = game(&rules, 9_000, |setup| {
        let mut held = setup.heroes[0].clone();
        held.pos = ENTRANCE;
        held.army = HeroArmy::Custom(stacks(&[(0, IMP, 3)]));
        setup.heroes.push(held);
    });
    let enter = TownCommand::Heroes {
        town: T0,
        change: TownHeroChange::Enter,
    };
    run(&mut setup_state, &rules, GameCommand::Town(enter));
    let held = setup_state.adventure().town_hero(T0).unwrap().id;
    assert_eq!(upper(&setup_state, T0), Bar::Hero(held));
    let landed = put(&mut setup_state, &rules, false, (IMP, 5, 0));
    assert_eq!(landed, Some(buy(IMP, 5)));
}

// covers: CPU-ARM-006
#[test]
fn a_purchase_into_a_visitor_is_moved_or_split_off_the_upper_bar() {
    let rules = rules_with(40);
    let (g, h) = (
        |slot| At(Bar::Garrison(T0), slot),
        |slot| At(Bar::Hero(HERO), slot),
    );
    let buy = |creature: CreatureTypeId, n| {
        let index = creature.index();
        vec![Step::Recruit(T0, dwelling(index)), Step::Buy(creature, n)]
    };
    let with = |steps: Vec<Step>, more: &[Step]| [steps, more.to_vec()].concat();
    // Moved onto the hero's stack from a fresh slot; split off the upper bar's stack of it.
    let mut state = armies(&rules, Some(&[(0, IMP, 3)]), &[]);
    let moved = with(buy(IMP, 5), &[Step::Move(g(0), h(0))]);
    assert_eq!(put(&mut state, &rules, true, (IMP, 5, 0)), Some(moved));
    let mut state = armies(&rules, Some(&[(0, IMP, 3)]), &[(0, IMP, 4)]);
    let split = with(buy(IMP, 5), &[Step::Split(g(0), h(0), 8)]);
    assert_eq!(put(&mut state, &rules, true, (IMP, 5, 0)), Some(split));
    let mut state = armies(&rules, Some(&[(0, IMP, 3)]), &[(0, GOG, 1)]);
    let split = with(buy(GOG, 2), &[Step::Split(g(0), h(1), 2)]);
    assert_eq!(put(&mut state, &rules, true, (GOG, 2, 1)), Some(split));
    // A displaced stack: the purchase staged in a free slot of the hero's, the displaced stack
    // sent into the upper bar (its first empty slot; onto its creature's stack), the purchase
    // moved into its slot.
    let two = [(0, IMP, 3), (1, IMP, 1)];
    let mut state = armies(&rules, Some(&two), &[]);
    let staged = [
        Step::Move(g(0), h(2)),
        Step::Move(h(0), g(0)),
        Step::Move(h(2), h(0)),
    ];
    assert_eq!(
        put(&mut state, &rules, true, (GOG, 2, 0)),
        Some(with(buy(GOG, 2), &staged))
    );
    let mut state = armies(&rules, Some(&two), &[(1, IMP, 2)]);
    let merged = [
        Step::Move(g(0), h(2)),
        Step::Move(h(0), g(1)),
        Step::Move(h(2), h(0)),
    ];
    assert_eq!(
        put(&mut state, &rules, true, (GOG, 2, 0)),
        Some(with(buy(GOG, 2), &merged))
    );
    // A hero with no free slot sends the displaced stack first.
    let full: Vec<_> = (0..7)
        .map(|slot| (slot, IMP, u32::from(slot) + 1))
        .collect();
    let mut state = armies(&rules, Some(&full), &[]);
    let first = [vec![Step::Move(h(3), g(0))], buy(GOG, 2)].concat();
    assert_eq!(
        put(&mut state, &rules, true, (GOG, 2, 3)),
        Some(with(first, &[Step::Move(g(1), h(3))]))
    );
    // A full upper bar: the displaced stack over its weakest stack below it (dismissed), or lost.
    let mut gogs = row(GOG, 9, 7);
    gogs[0].2 = 1;
    let mut state = armies(&rules, Some(&[(0, IMP, 50)]), &gogs);
    let over = [
        Step::Split(g(0), h(1), 2),
        Step::Dismiss(g(0)),
        Step::Move(h(0), g(0)),
        Step::Move(h(1), h(0)),
    ];
    assert_eq!(
        put(&mut state, &rules, true, (GOG, 2, 0)),
        Some(with(buy(GOG, 2), &over))
    );
    let mut state = armies(&rules, Some(&two), &row(GOG, 9, 7));
    let lost = [
        Step::Split(g(0), h(2), 2),
        Step::Dismiss(h(0)),
        Step::Move(h(2), h(0)),
    ];
    assert_eq!(
        put(&mut state, &rules, true, (GOG, 2, 0)),
        Some(with(buy(GOG, 2), &lost))
    );
    // No room for the purchase in the upper bar: none.
    let mut state = armies(&rules, Some(&[(0, IMP, 3)]), &row(IMP, 1, 7));
    assert_eq!(put(&mut state, &rules, true, (GOG, 2, 1)), None);
    // Without AI-QUIRK-1 (survey §5.5 #13, AI-Q55) the full upper bar keeps its weakest stack:
    // the displaced imps are dismissed instead.
    let fixed = rules_fixed(40);
    let mut state = armies(&fixed, Some(&[(0, IMP, 50)]), &gogs);
    let kept = [
        Step::Split(g(0), h(1), 2),
        Step::Dismiss(h(0)),
        Step::Move(h(1), h(0)),
    ];
    assert_eq!(
        put(&mut state, &fixed, true, (GOG, 2, 0)),
        Some(with(buy(GOG, 2), &kept))
    );
}

/// The run of `offers` at `site` on `state` with the trades or not, driven to its end with
/// `record`: the commands.
fn run_on(
    state: &mut GameState,
    rules: &GameRuleset,
    (site, offers): (Site, &[(CreatureTypeId, i16)]),
    (alliance, weighed, trades): (bool, bool, bool),
) -> Vec<GameCommand> {
    let offers = offers.iter().map(|&(creature, count)| Sold {
        creature,
        count,
        building: dwelling(creature.index()),
    });
    let flags = (weighed, trades);
    let run = Run::new(state, site, offers.collect(), (alliance, 0), flags);
    drive(state, rules, &mut rich(), Errand::of(Routine::Run(run)))
}

/// The upper bar's stacks and the visitor's as the game holds them.
pub(in crate::computer) fn bars_of(state: &GameState) -> (Vec<ArmyStack>, Vec<ArmyStack>) {
    let adventure = state.adventure();
    let visitor = adventure.hero(HERO).unwrap().army.clone();
    (adventure.upper_bar(T0).to_vec(), visitor)
}

// covers: CPU-ARM-006
#[test]
fn a_run_merges_its_stacks_then_buys_the_best_purchase_while_one_gains() {
    // The gogs' later stack merged into the first; the 8 gogs (320) before the 15 imps (150).
    let rules = rules_with(40);
    let upper = [(0, GOG, 1), (2, IMP, 1), (4, GOG, 1)];
    let mut state = armies(&rules, None, &upper);
    let offers = [(IMP, 15), (GOG, 8)];
    let commands = run_on(
        &mut state,
        &rules,
        (Site::Upper(T0), &offers),
        (true, false, false),
    );
    let g = |slot| At(Bar::Garrison(T0), slot);
    let steps = [
        Step::Move(g(4), g(0)),
        Step::Recruit(T0, dwelling(1)),
        Step::Buy(GOG, 8),
        Step::Recruit(T0, dwelling(0)),
        Step::Buy(IMP, 15),
    ];
    assert_eq!(commands, steps.map(Step::command));
    assert_eq!(bars_of(&state).0, stacks(&[(0, GOG, 10), (2, IMP, 16)]));
    assert_eq!(state.treasury(RED), Some(&[9_000 - 800 - 750, 0][..]));
    let town = state.towns().get(T0).unwrap();
    assert_eq!((town.available(0), town.available(1)), (0, 0));
}

// covers: CPU-ARM-006
#[test]
fn a_visitors_run_sheds_its_worthless_stack_into_the_upper_bar_first() {
    // Gogs worth 0: the 3 gogs lose the imps' speed (trunc(550 × 1 430 / 1 500 − 550) = −25)
    // and go into the garrison; the 15 imps join the hero's.
    let rules = rules_with(0);
    let mut state = armies(&rules, Some(&[(0, IMP, 5), (1, GOG, 3)]), &[]);
    let site = Site::Visit(HERO, T0);
    let commands = run_on(
        &mut state,
        &rules,
        (site, &[(IMP, 15)]),
        (false, true, false),
    );
    let (g, h) = (
        |slot| At(Bar::Garrison(T0), slot),
        |slot| At(Bar::Hero(HERO), slot),
    );
    let steps = [
        Step::Move(h(1), g(0)),
        Step::Recruit(T0, dwelling(0)),
        Step::Buy(IMP, 15),
        Step::Move(g(1), h(0)),
    ];
    assert_eq!(commands, steps.map(Step::command));
    let (upper, visitor) = bars_of(&state);
    assert_eq!(
        (upper, visitor),
        (stacks(&[(0, GOG, 3)]), stacks(&[(0, IMP, 20)]))
    );
}

// covers: CPU-ARM-006, CPU-TRD-005
#[test]
fn a_run_with_trades_pays_each_candidate_before_its_count_and_drops_a_purchase_left_unpaid() {
    // 8 gogs from 20 000 gold and no wood: the payment trades 6 lots for the 2 gogs it pays
    // (trades tests), then 2 are bought; the next step's payment pays none (4 900 spare is
    // worth 490 below 750): the end.
    let rules = market_rules();
    let mut state = market_game(&rules, (20_000, 0), true, |s| garrison(s, &[(0, GOG, 1)]));
    let site = (Site::Upper(T0), &[(GOG, 8)][..]);
    let commands = run_on(&mut state, &rules, site, (false, false, true));
    let steps = [
        Step::Market(T0),
        Step::Trade(GOLD, TIMBER, 6),
        Step::Leave,
        Step::Recruit(T0, dwelling(1)),
        Step::Buy(GOG, 2),
    ];
    assert_eq!(commands, steps.map(Step::command));
    assert_eq!(bars_of(&state).0, stacks(&[(0, GOG, 3)]));
    assert_eq!(state.treasury(RED), Some(&[4_980, 0][..]));
    // The 15 imps (150) are the best from 7 600 gold; the gogs' payment then trades 7 500 of it
    // for 3 wood (7 500 spare worth 750 pays 1 gog): the imps no longer paid, the run ends.
    let upper = [(0, IMP, 1), (1, GOG, 1)];
    let mut state = market_game(&rules, (7_600, 0), true, |s| garrison(s, &upper));
    let offers = [(IMP, 15), (GOG, 8)];
    let site = (Site::Upper(T0), &offers[..]);
    let commands = run_on(&mut state, &rules, site, (false, false, true));
    let steps = [Step::Market(T0), Step::Trade(GOLD, TIMBER, 3), Step::Leave];
    assert_eq!(commands, steps.map(Step::command));
    assert_eq!(bars_of(&state).0, stacks(&upper));
}
