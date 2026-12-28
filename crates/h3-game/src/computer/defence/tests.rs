//! Tests of the defence folds' recruits (E31 T3b) on the start records' fixture (red's T0 with
//! 15 imps available and an empty garrison, which blue's hero takes; the imp worth 70 000 and 50
//! gold): the fold's run and what it bought, the threat fold after it on the same searches, a
//! town taken by two searches bought for once, the start's and the middle's folds in the frame.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::SearchFog;
use h3_content::CreatureTypeId;
use h3_contracts::ArmyStack;
use h3_kernel::{Rng, StreamId};
use h3_towns::{BuildingId, TownCommand};

use super::*;
use crate::computer::errand::{At, Bar, Step};
use crate::computer::fight::Factors;
use crate::computer::left::Left;
use crate::computer::memory::{Marks, Memory, Pass, Turn};
use crate::computer::start::tests::{BLUE_HERO, IMP, RED, RED_HERO, T0, both_red, game, rules};
use crate::computer::start::{self, Record, reaches};
use crate::computer::trades::tests::drive;
use crate::computer::{choose, turn};
use crate::{Actor, GameEvent, apply};

/// T0's dwelling of the imps.
fn imps_dwelling() -> BuildingId {
    BuildingId::from_index(7).unwrap()
}

/// The record a memory with no last turn starts with: the original's zeros.
fn zeros() -> Record {
    Record {
        markets: 1,
        ..Record::default()
    }
}

/// The fold of `reaches` on `state` driven to its end: the commands of its runs, each applied.
fn defend_all(state: &mut GameState, rules: &GameRuleset, fold: &mut Fold) -> Vec<GameCommand> {
    let mut record = zeros();
    let mut commands = Vec::new();
    loop {
        let mut ctx = Ctx {
            state,
            rules,
            player: RED,
            record: &mut record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let Some((errand, first)) = fold.defend(&mut ctx) else {
            return commands;
        };
        crate::computer::trades::tests::run(state, rules, first.clone());
        commands.push(first);
        commands.extend(drive(state, rules, &mut record, errand));
    }
}

const IMPS: CreatureTypeId = CreatureTypeId::from_raw(0);

// covers: CPU-TWN-006, CPU-STA-004
#[test]
fn a_threatened_town_buys_its_creatures_into_its_garrison_before_the_threat_fold() {
    let rules = rules();
    let mut state = game(&rules, |_| {});
    let searched = reaches(&state, &rules, RED);
    assert_eq!(searched, [(BLUE_HERO, vec![T0])]);
    // Before the recruits blue's hero takes T0's empty garrison.
    assert_eq!(
        start::threats(&state, &rules, RED, &searched),
        (vec![(BLUE_HERO, 5_000_000)], vec![(T0, 1)])
    );
    // The run: its 15 imps (the costs not weighed, no trade from the original's zeros) bought
    // into the garrison with red's gold; the fold ends.
    let mut fold = Fold::new(searched.clone());
    let commands = defend_all(&mut state, &rules, &mut fold);
    let steps = [Step::Recruit(T0, imps_dwelling()), Step::Buy(IMPS, 15)];
    assert_eq!(commands, steps.map(Step::command));
    let upper = state.adventure().upper_bar(T0).to_vec();
    assert_eq!(
        upper,
        [ArmyStack {
            slot: 0,
            creature: IMPS,
            count: 15
        }]
    );
    assert_eq!(state.treasury(RED).unwrap()[0], 2000 - 15 * 50);
    assert_eq!(state.towns().get(T0).unwrap().available(IMP), 0);
    assert_eq!(fold.defend_rest(&state, &rules), None);
    // The start's records on the same searches read the state the run made: the means are the
    // gold left plus twice the day's income (CPU-STA-003); the garrison bought holds T0.
    let after = start::recorded(
        &state,
        &rules,
        RED,
        (&fold.reaches, &Left::default()),
        false,
    );
    assert_eq!(after.means, [1250 + 2 * 500, 0]);
    assert_eq!((after.threats, after.towns), (vec![], vec![]));
    // Its garrison dismissed, T0 has nothing to buy and nothing to merge: its run gives no
    // command and the fold goes on to its end.
    crate::computer::trades::tests::run(
        &mut state,
        &rules,
        Step::Dismiss(At(Bar::Garrison(T0), 0)).command(),
    );
    assert_eq!(start::threats(&state, &rules, RED, &searched).1, [(T0, 1)]);
    assert_eq!(
        Fold::new(searched.clone()).defend_rest(&state, &rules),
        None
    );
}

impl Fold {
    /// The fold's next run's first command on a copy of its place.
    fn defend_rest(&self, state: &GameState, rules: &GameRuleset) -> Option<GameCommand> {
        let mut record = zeros();
        let mut ctx = Ctx {
            state,
            rules,
            player: RED,
            record: &mut record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        self.clone().defend(&mut ctx).map(|(_, command)| command)
    }
}

// covers: CPU-TWN-006
#[test]
fn a_town_two_searches_take_is_tested_again_after_the_first_ones_run() {
    let rules = rules();
    // A second blue hero beside the first: both take T0; after the first one's run the second
    // takes it no more, so no second run.
    let mut state = game(&rules, |setup| {
        let mut second = setup.heroes[1].clone();
        second.pos = h3_adventure::Pos::new(3, 2, 0);
        setup.heroes.push(second);
    });
    let searched = reaches(&state, &rules, RED);
    assert_eq!(searched.len(), 2);
    let mut fold = Fold::new(searched);
    let commands = defend_all(&mut state, &rules, &mut fold);
    assert_eq!(commands.len(), 2);
    // Both towns red's: blue's hero takes both, T0 runs first, T1 on the gold left; blue, without
    // a town, searches nothing.
    let mut both = game(&rules, both_red);
    assert_eq!(reaches(&both, &rules, start::tests::BLUE), []);
    let mut fold = Fold::new(reaches(&both, &rules, RED));
    let commands = defend_all(&mut both, &rules, &mut fold);
    let recruits: Vec<&GameCommand> = commands
        .iter()
        .filter(|c| matches!(c, GameCommand::Town(TownCommand::Recruit { .. })))
        .collect();
    assert!(recruits.len() >= 2, "{commands:?}");
}

// covers: CPU-TWN-006, CPU-TRN-002, CPU-SIM-014
#[test]
fn the_turn_starts_with_its_defence_recruits_then_records_the_start() {
    let rules = rules();
    let mut state = game(&rules, |_| {});
    let mut memory = Memory::new();
    let steps = [Step::Recruit(T0, imps_dwelling()), Step::Buy(IMPS, 15)];
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    for step in steps {
        let command = choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
        assert_eq!(command, step.command());
        assert_eq!(memory.today(1).unwrap().pass, Pass::Start);
        let mut events: Vec<GameEvent> = Vec::new();
        apply(&mut state, &rules, Actor::Player(RED), command, &mut events).unwrap();
    }
    // The next call ends the fold and records the start on the state the run made, the heroes'
    // fight factors its first call drew kept, then plays the first pass.
    let searched = reaches(&state, &rules, RED);
    let recorded = Record {
        factors: Factors::draw(&rules, &mut Rng::for_stream(9, StreamId::AGENT)),
        ..start::recorded(&state, &rules, RED, (&searched, &Left::default()), false)
    };
    let _ = choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
    let turn = memory.today(1).unwrap();
    assert_eq!((turn.pass, turn.fold.clone()), (Pass::First, None));
    assert_eq!(turn.record, recorded);
    assert_eq!(recorded.means, [1250 + 2 * 500, 0]);
}

// covers: CPU-TWN-006
#[test]
fn the_middle_lowers_the_reserve_by_the_income_and_folds_again() {
    let rules = rules();
    let mut state = game(&rules, |_| {});
    // Red's first pass over (its hero done), its record's reserve 5 000 gold and 3 wood.
    let mut memory = Memory::new();
    let record = Record {
        reserve: vec![5000, 3],
        ..zeros()
    };
    let turn = Turn {
        day: 1,
        pass: Pass::First,
        flag: true,
        next: None,
        visit: None,
        asleep: vec![RED_HERO],
        record,
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    };
    let _ = memory.turn_of(1, |_| turn, |_| true);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let first = choose(&state, &rules, RED, &mut memory, &mut rng);
    assert_eq!(first, Some(Step::Recruit(T0, imps_dwelling()).command()));
    let held = memory.today(1).unwrap().clone();
    assert_eq!(held.pass, Pass::Middle);
    assert_eq!(held.record.reserve, [4500, 3]);
    assert!(held.errand.is_some() && held.fold.is_some());
    let mut events: Vec<GameEvent> = Vec::new();
    apply(
        &mut state,
        &rules,
        Actor::Player(RED),
        first.unwrap(),
        &mut events,
    )
    .unwrap();
    let buy = choose(&state, &rules, RED, &mut memory, &mut rng);
    assert_eq!(buy, Some(Step::Buy(IMPS, 15).command()));
    apply(
        &mut state,
        &rules,
        Actor::Player(RED),
        buy.unwrap(),
        &mut events,
    )
    .unwrap();
    assert!(turn::errand(&state, &rules, RED, &mut memory, SearchFog::Computer).is_none());
    // The next call ends the fold: the middle's threat fold on its searches (the garrison bought
    // holds T0), the flag set again, the second pass with no hero awake, the end.
    let end = choose(&state, &rules, RED, &mut memory, &mut rng);
    assert_eq!(end, Some(GameCommand::EndTurn));
    let turn = memory.today(1).unwrap();
    assert_eq!((turn.pass, turn.fold.clone()), (Pass::Over, None));
    assert_eq!(
        (turn.record.threats.clone(), turn.record.towns.clone()),
        (vec![], vec![])
    );
}
