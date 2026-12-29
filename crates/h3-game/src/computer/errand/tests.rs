//! Tests of the frame's errands (E31 T3a): the steps as the human's commands, the frame resuming
//! an errand seeded in the memory first (its dialogs' answers too) and dropping one whose army
//! command the engine refuses, and the memory's encoding (v7) of each routine at each phase with
//! its refusals (v8 since T3b: the join, the group's bar, the dialog's close). The routines' own tests are `trades::tests`, `armies::run::tests` and
//! `armies::arrange::tests`.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{ArmyCommand, SearchFog};
use h3_contracts::ArmyStack;
use h3_kernel::{Rng, StreamId};
use h3_towns::{GarrisonCreature, GarrisonStack};

use super::*;
use crate::computer::armies::join::Join;
use crate::computer::armies::run::{Site, Sold};
use crate::computer::memory::{Marks, Memory, MemoryError, Pass, Turn};
use crate::computer::trades::tests::{GOLD, RED, T0, TIMBER, market_game, market_rules, rich, run};
use crate::computer::{Census, choose, turn};

const T1: TownId = TownId::new(1);
const BLUE_HERO: HeroId = HeroId::new(1);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);

/// T0's dwelling of the imps (0) or the gogs (1).
fn dwelling(index: usize) -> BuildingId {
    BuildingId::from_index(7 + index).unwrap()
}

/// A memory whose turn of `state`'s day, on [`rich`]'s record, holds `errand`.
fn holding(state: &GameState, errand: Errand) -> Memory {
    let turn = Turn {
        day: state.day(),
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: rich(),
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: Some(errand),
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    };
    let mut memory = Memory::new();
    memory.turn_of(state.day(), |_| turn, |_| true);
    memory
}

/// The market fixture's game (20 000 gold, T0's Marketplace) and the payment of 3 at 100 gold
/// and 3 wood (`trades::tests`: the trades of 6 lots).
fn paying() -> (GameRuleset, GameState, Errand) {
    let rules = market_rules();
    let state = market_game(&rules, (20_000, 0), true, |_| {});
    let mut record = rich();
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let payment = Payment::start(&ctx, vec![100, 3], 3).unwrap();
    (rules, state, Errand::of(Routine::Payment(payment)))
}

// covers: CPU-TRN-006
#[test]
fn each_step_is_the_humans_command() {
    let at = At(Bar::Garrison(T0), 2);
    let slot = ArmySlot {
        army: ArmyRef::Garrison(T0),
        slot: 2,
    };
    let hero = At(Bar::Hero(BLUE_HERO), 0).slot();
    assert_eq!(hero.army, ArmyRef::Hero(BLUE_HERO));
    let commands = [
        (
            Step::Close,
            GameCommand::Answer(Answer::Hire(HireAnswer::Close)),
        ),
        (Step::Dismiss(at), army(ArmyCommand::Dismiss { at: slot })),
        (
            Step::Build(T0, dwelling(0)),
            GameCommand::Town(TownCommand::Build {
                town: T0,
                building: dwelling(0),
            }),
        ),
    ];
    for (step, command) in commands {
        assert_eq!(step.command(), command);
    }
}

// covers: CPU-TRN-001, CPU-TRN-006
#[test]
fn an_errand_is_resumed_first_and_answers_its_own_dialogs() {
    let (rules, mut state, errand) = paying();
    let mut memory = holding(&state, errand);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let mut commands = Vec::new();
    for _ in 0..3 {
        let command = choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
        run(&mut state, &rules, command.clone());
        commands.push(command);
    }
    let steps = [Step::Market(T0), Step::Trade(GOLD, TIMBER, 6), Step::Leave];
    assert_eq!(commands, steps.map(Step::command));
    // The weights recomputed, the errand over: the frame goes on.
    assert_eq!(
        turn::errand(&state, &rules, RED, &mut memory, SearchFog::Computer),
        None
    );
    let day = state.day();
    let frame = memory.today(day).unwrap();
    assert_eq!(frame.errand, None);
    let fresh = crate::computer::start::weights(&state, &rules, RED);
    assert_eq!(frame.record.means, fresh.means);
    // Another day's memory holds no errand of today's.
    assert_eq!(memory.today(day + 1), None);
}

// covers: CPU-TRN-006
#[test]
fn an_army_command_the_engine_refuses_drops_the_errand() {
    let (rules, state, errand) = paying();
    let blue = |slot| At(Bar::Hero(BLUE_HERO), slot);
    let refused = [
        Step::Move(blue(0), blue(1)),
        Step::Dismiss(At(Bar::Garrison(T1), 0)),
    ];
    for step in refused {
        let errand = Errand {
            queue: vec![step, Step::Leave],
            ..errand.clone()
        };
        let mut memory = holding(&state, errand);
        assert_eq!(
            turn::errand(&state, &rules, RED, &mut memory, SearchFog::Computer),
            None
        );
        assert_eq!(memory.today(state.day()).unwrap().errand, None);
        // Counted in the census (E31 T5e1), once; the record's value unchanged by it.
        let before = memory.clone();
        let census = memory.take_census();
        assert_eq!(census.dropped, 1);
        assert_eq!((census.level_ups, census.decisions), (0, 0));
        assert_eq!(memory.take_census(), Census::default());
        assert_eq!(memory, before);
    }
}

/// Each errand's memory decodes from its encoding, and every shorter prefix is refused.
fn round_trip(state: &GameState, errand: &Errand) -> Vec<u8> {
    let memory = holding(state, errand.clone());
    let bytes = memory.encode();
    assert_eq!(Memory::decode(&bytes), Ok(memory), "{errand:?}");
    for end in 0..bytes.len() {
        assert!(Memory::decode(&bytes[..end]).is_err(), "{end}");
    }
    bytes
}

/// `bytes` with `value` at `at` are refused.
fn refused(bytes: &[u8], at: usize, value: u8) {
    let mut edited = bytes.to_vec();
    edited[at] = value;
    assert_eq!(
        Memory::decode(&edited),
        Err(MemoryError::Malformed),
        "{at}: {value}"
    );
}

/// The bytes after an errand in a memory with no fold, no marks and no plans: the fold's tag (1),
/// the marks' two counts (8), the gate-left towns' count (4, E31 T6g), the came-out tiles' count (4,
/// CPU-PLN-012), the turn's end's artifacts' count (4, CPU-ART-015), the goal question's tag (1,
/// ADR-0034) and the plans' count (4).
pub(in crate::computer) const TAIL: usize = 26;

/// The errand's first byte in `bytes`: before its encoding, [`TAIL`].
fn start_of(bytes: &[u8], errand: &Errand) -> usize {
    let mut out = Vec::new();
    errand.encode(&mut out);
    bytes.len() - TAIL - out.len()
}

// covers: CPU-TRN-005, CPU-TRN-006
#[test]
fn the_memory_holds_each_errand_and_refuses_any_other_bytes() {
    let (rules, state, payment) = paying();
    // A payment at its Marketplaces: its phase's tag (the next town and the flag after it).
    let bytes = round_trip(&state, &payment);
    refused(&bytes, bytes.len() - TAIL - 4, 2);
    // Every step in a queue: a step's tag, a building past the most, a bar's tag.
    let g = At(Bar::Garrison(T0), 1);
    let h = At(Bar::Hero(HeroId::new(0)), 0);
    let queue = vec![
        Step::Recruit(T0, dwelling(0)),
        Step::Move(h, g),
        Step::Build(T0, dwelling(1)),
        Step::Market(T0),
        Step::Trade(GOLD, TIMBER, 7),
        Step::Leave,
        Step::Buy(IMP, 5),
        Step::Close,
        Step::Split(g, h, 3),
        Step::Dismiss(g),
        Step::Move(At(Bar::Group, 1), h),
        Step::CloseDialog,
        Step::Hire(T0, 1),
        Step::Transfer(TIMBER, 9, PlayerId::new(1)),
        Step::Book(T0),
        Step::Machine(T0, dwelling(0)),
        Step::University(T0, HeroId::new(0)),
        Step::Learn(2),
        Step::Graduate,
        Step::Open(T0),
        Step::Artifact(
            (HeroId::new(0), ArtifactPlace::Worn(Position(3))),
            (HeroId::new(1), ArtifactPlace::Backpack(2)),
        ),
        Step::Purchase(4, TIMBER),
        Step::Move(At(Bar::MapGarrison, 2), h),
        Step::Upgrade(T0, 3, IMP),
        Step::Assemble(HeroId::new(1), Position(7)),
        Step::Ask(TIMBER, PlayerId::new(1)),
    ];
    let steps = Errand {
        queue,
        ..payment.clone()
    };
    let bytes = round_trip(&state, &steps);
    let at = start_of(&bytes, &steps);
    refused(&bytes, at + 4, 24);
    refused(&bytes, at + 7, 64);
    refused(&bytes, at + 9, 4);
    // An artifact's move: its place's kind.
    let moved = Errand {
        queue: vec![Step::Artifact(
            (HeroId::new(0), ArtifactPlace::Backpack(1)),
            (HeroId::new(0), ArtifactPlace::Worn(Position(4))),
        )],
        ..payment.clone()
    };
    let bytes = round_trip(&state, &moved);
    refused(&bytes, start_of(&bytes, &moved) + 7, 2);
    // A run of the upper bar at its start: the routine's, the shape's and the phase's tags, an
    // offer's building.
    let rules_state = |upper: &[(u8, CreatureTypeId, u32)]| {
        market_game(&rules, (7_600, 0), true, |s| {
            let stacks = upper.iter().map(|&(slot, creature, count)| GarrisonStack {
                slot,
                creature: GarrisonCreature::Creature(creature),
                count,
            });
            s.towns[0].garrison = Some(stacks.collect());
        })
    };
    let offers = |list: &[(CreatureTypeId, i16)]| -> Vec<Sold> {
        list.iter()
            .map(|&(creature, count)| Sold {
                creature,
                count,
                building: dwelling(creature.index()),
            })
            .collect()
    };
    let gogs = rules_state(&[(0, GOG, 1)]);
    let upper = Run::new(
        &gogs,
        Site::Upper(T0),
        offers(&[(GOG, 8)]),
        (true, -2),
        (true, true),
    );
    let upper = Errand::of(Routine::Run(upper));
    let bytes = round_trip(&gogs, &upper);
    let at = start_of(&bytes, &upper);
    refused(&bytes, at + 4, 11);
    refused(&bytes, at + 5, 2);
    refused(&bytes, bytes.len() - TAIL - 2, 2);
    // The army (7 + 6), the offers' count, then the first's creature and count.
    refused(&bytes, at + 5 + 3 + 13 + 4 + 4, 64);
    // A meeting's and an arrangement's (E31 T4b).
    let meeting = Meeting::new(HeroId::new(0), crate::computer::meeting::Met::Garrison);
    round_trip(&gogs, &Errand::of(Routine::Meeting(meeting)));
    let arrange = Arrange::new(HeroId::new(0), true);
    round_trip(&gogs, &Errand::of(Routine::Arrange(arrange)));
    // A purchase's preparation at red's hut.
    let hero = (RED, HeroId::new(0));
    let hut = (crate::computer::towns::tests::HUT_AT, SearchFog::Computer);
    let ahead = crate::computer::shop::ahead::before_visit(&gogs, &rules, hero, hut);
    round_trip(&gogs, &ahead.unwrap());
    // A visit's run; a formation.
    let visit = Run::new(
        &gogs,
        Site::Visit(HeroId::new(0), T0),
        offers(&[]),
        (false, 0),
        (false, false),
    );
    round_trip(&gogs, &Errand::of(Routine::Run(visit)));
    let formation = Formation::new(&gogs, &rules, HeroId::new(0));
    round_trip(&gogs, &Errand::of(Routine::Formation(formation)));
    // A run waiting on its payment with no best yet (the run tests' trades).
    let mut state_rich = market_game(&rules, (20_000, 0), true, |s| {
        s.towns[0].garrison = Some(vec![GarrisonStack {
            slot: 0,
            creature: GarrisonCreature::Creature(GOG),
            count: 1,
        }]);
    });
    let trading = Run::new(
        &state_rich,
        Site::Upper(T0),
        offers(&[(GOG, 8)]),
        (false, 0),
        (false, true),
    );
    let mut trading = Errand::of(Routine::Run(trading));
    let mut record = rich();
    let mut ctx = Ctx {
        state: &state_rich,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let first = trading.resume(&mut ctx).unwrap();
    assert_eq!(first, Step::Market(T0).command());
    run(&mut state_rich, &rules, first);
    round_trip(&state_rich, &trading);
    // A run waiting on its payment, its best so far the imps (the run tests' last): the best's
    // offer past the offers, its slot past the seven; the payment at its weights.
    let mut state = rules_state(&[(0, IMP, 1), (1, GOG, 1)]);
    let both = offers(&[(IMP, 15), (GOG, 8)]);
    let best = Run::new(&state, Site::Upper(T0), both, (false, 0), (false, true));
    let mut waiting = Errand::of(Routine::Run(best));
    let mut record = rich();
    let mut ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
        fog: SearchFog::Computer,
    };
    let first = waiting.resume(&mut ctx).unwrap();
    assert_eq!(first, Step::Market(T0).command());
    run(&mut state, &rules, first);
    let bytes = round_trip(&state, &waiting);
    // From the end: the plans' count (4) and the fold's tag (1), the payment (29: its cost and
    // balance of two, its count, its phase) and its flag (1), the best's slot (1), count (4) and
    // offer (1).
    let best_end = bytes.len() - TAIL - 29 - 1;
    refused(&bytes, best_end - 1, 7);
    refused(&bytes, best_end - 1 - 4 - 1, 2);
    refused(&bytes, bytes.len() - TAIL - 1, 2);
    // A join of a group of two stacks: its close's flag (1 before the fold's tag).
    let group = [
        ArmyStack {
            slot: 0,
            creature: GOG,
            count: 2,
        },
        ArmyStack {
            slot: 3,
            creature: IMP,
            count: 5,
        },
    ];
    let join = Errand::of(Routine::Join(Join::new(HeroId::new(0), &group)));
    let bytes = round_trip(&state, &join);
    refused(&bytes, bytes.len() - TAIL - 1, 2);
}
