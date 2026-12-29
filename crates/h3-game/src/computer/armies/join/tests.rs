//! Tests of the join without room (E31 T3b) on the object values' fixture (armies of seven slots;
//! the imp worth 10, the gog 40): a Pandora's Box whose gogs find no room in an army of seven
//! imp stacks, answered by `choose` as the human's commands; a group whose count wraps to a word
//! below 0, lost after the merges.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Holds, Pos, RewardRecord};
use h3_content::CreatureTypeId;
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::choose;
use crate::computer::errand::Step;
use crate::computer::memory::{Marks, Memory, Pass, Turn};
use crate::computer::objects::tests::{army, game, object, play, rules, walk};
use crate::computer::start::Record;
use crate::{GameCommand, GameRuleset, GameState, HeroArmy};

const RED: h3_contracts::PlayerId = h3_contracts::PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
const AT: Pos = Pos::new(1, 0, 0);

/// Red's hero with seven stacks of one imp beside a Pandora's Box at [`AT`] holding `creatures`
/// alone, the box visited and its question accepted: the army dialog open.
fn opened(rules: &GameRuleset, creatures: &[(CreatureTypeId, u32)]) -> GameState {
    let mut boxed = object(rules, "t:box", AT);
    let record = RewardRecord {
        creatures: army(creatures),
        ..RewardRecord::default()
    };
    boxed.holds = Holds::Record(alloc::boxed::Box::new(record));
    let mut state = game(rules, vec![boxed], |setup| {
        setup.heroes[0].army = HeroArmy::Custom(army(&[(IMP, 1); 7]));
        setup.players[0].human = false;
    });
    play(&mut state, rules, walk(&[AT]));
    let accept = GameCommand::Answer(crate::Answer::Offer(crate::Consent::Accept));
    play(&mut state, rules, accept);
    assert!(state.army_dialog(RED).is_some());
    state
}

/// A memory holding red's turn of the day, its first pass, its hero done.
fn memory(state: &GameState) -> Memory {
    let turn = Turn {
        day: state.day(),
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: vec![HERO],
        record: Record {
            markets: 1,
            ..Record::default()
        },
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
    let mut memory = Memory::new();
    let _ = memory.turn_of(state.day(), |_| turn, |_| true);
    memory
}

/// Red's commands by [`choose`] while its army dialog is open, each applied.
fn answer(state: &mut GameState, rules: &GameRuleset, memory: &mut Memory) -> Vec<GameCommand> {
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let mut commands = Vec::new();
    while state.army_dialog(RED).is_some() {
        let command = choose(state, rules, RED, memory, &mut rng).unwrap();
        play(state, rules, command.clone());
        commands.push(command);
        assert!(commands.len() < 16, "{commands:?}");
    }
    commands
}

/// The stacks of red's hero.
fn stacks(state: &GameState) -> Vec<(u8, CreatureTypeId, u32)> {
    let hero = state.adventure().hero(HERO).unwrap();
    hero.army
        .iter()
        .map(|s| (s.slot, s.creature, s.count))
        .collect()
}

// covers: CPU-ARM-008
#[test]
fn a_group_without_room_goes_where_the_plan_puts_it_after_the_merges() {
    let rules = rules();
    // Two gog stacks: the first finds the six later imps merged into the first, then the free
    // slot it gains in; the second then has room, the first's stack; the dialog closed.
    let mut state = opened(&rules, &[(GOG, 2), (GOG, 3)]);
    let mut memory = memory(&state);
    let commands = answer(&mut state, &rules, &mut memory);
    let own = |slot| At(Bar::Hero(HERO), slot);
    let group = |slot| At(Bar::Group, slot);
    let mut steps: Vec<Step> = (1..7).map(|slot| Step::Move(own(slot), own(0))).collect();
    steps.extend([
        Step::Move(group(0), own(1)),
        Step::Move(group(1), own(1)),
        Step::CloseDialog,
    ]);
    let expected: Vec<GameCommand> = steps.into_iter().map(Step::command).collect();
    assert_eq!(commands, expected);
    assert_eq!(stacks(&state), [(0, IMP, 7), (1, GOG, 5)]);
    // The errand is over: the frame goes on to the turn's middle.
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    assert_eq!(
        choose(&state, &rules, RED, &mut memory, &mut rng),
        Some(GameCommand::EndTurn)
    );
}

// covers: CPU-ARM-008, ADV-RWD-001
#[test]
fn a_reward_s_stacks_join_one_at_a_time_in_slot_order() {
    let rules = rules();
    // A computer's box of gogs, then two imps: the gogs, without room, go first; the imps join
    // the imps merged for them after it, where a human's join at once, before the dialog.
    let creatures = [(GOG, 2), (IMP, 2)];
    let mut state = opened(&rules, &creatures);
    assert_eq!(state.army_dialog(RED).unwrap().1, army(&creatures));
    let mut memory = memory(&state);
    let commands = answer(&mut state, &rules, &mut memory);
    assert_eq!(commands.len(), 6 + 3);
    assert_eq!(stacks(&state), [(0, IMP, 9), (1, GOG, 2)]);
}

// covers: CPU-ARM-008
#[test]
fn a_group_whose_count_wraps_below_zero_is_lost_after_the_merges() {
    let rules = rules();
    // 40 000 gogs read as the word −25 536: no purchase; the merges still made, the dialog closed.
    let mut state = opened(&rules, &[(GOG, 40_000)]);
    let mut memory = memory(&state);
    let commands = answer(&mut state, &rules, &mut memory);
    assert_eq!(commands.len(), 7);
    assert_eq!(commands.last(), Some(&Step::CloseDialog.command()));
    assert_eq!(stacks(&state), [(0, IMP, 7)]);
    // Without a turn of the day in the memory, the dialog is answered by default.
    let state = opened(&rules, &[(GOG, 2)]);
    let mut empty = Memory::new();
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    assert_eq!(
        choose(&state, &rules, RED, &mut empty, &mut rng),
        Some(GameCommand::Answer(crate::Answer::Close))
    );
}
