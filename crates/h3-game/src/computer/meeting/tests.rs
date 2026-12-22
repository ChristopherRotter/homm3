//! Tests of the computer's exchanges at a meeting and a map garrison (E31 T4b) on the object
//! values' fixture (the imp worth 10, the gog 40; red's hero with its imps on (0, 0)): through
//! `choose` with red's turn in its memory, a meeting with red's second hero on (1, 0) by the
//! primary sums (the stronger takes, equal sums none), an own garrison's troops taken, a fixed one
//! and another's left; an ally's hero left; the meeting's encoding.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{Holds, Pos};
use h3_content::{CreatureTypeId, HeroTypeId};
use h3_contracts::{ArmyStack, PlayerId};
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::choose;
use crate::computer::errand::Ctx;
use crate::computer::memory::{Marks, Memory, Pass, Reader, Selection, Turn};
use crate::computer::objects::tests::{
    WORN_RING, army, game, object, play, rules, rules_edited, strong_ring, walk,
};
use crate::computer::plan::Danger;
use crate::computer::start::Record;
use crate::{Answer, GameCommand, GameRuleset, GameSetup, GameState, HeroArmy, HeroArtifactsSetup};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);
const IMP: CreatureTypeId = CreatureTypeId::from_raw(0);
const GOG: CreatureTypeId = CreatureTypeId::from_raw(1);
/// The tile beside red's hero.
const AT: Pos = Pos::new(1, 0, 0);

/// A memory holding red's turn of the day, its first pass, its hero done.
fn turn_memory(state: &GameState) -> Memory {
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
        held: Vec::new(),
    };
    let mut memory = Memory::new();
    let _ = memory.turn_of(state.day(), |_| turn, |_| true);
    memory
}

/// Red's commands by `choose`, each applied, until the meeting or the exchange is closed.
fn answered(state: &mut GameState, rules: &GameRuleset) -> Vec<GameCommand> {
    let mut memory = turn_memory(state);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    let mut out = Vec::new();
    for _ in 0..40 {
        if !state.has_decision(RED) {
            break;
        }
        let command = choose(state, rules, RED, &mut memory, &mut rng).unwrap();
        play(state, rules, command.clone());
        out.push(command);
    }
    out
}

/// Red's hero (its primary skills `mine`, its army `stacks`) and its second hero on [`AT`] (its
/// `theirs`, `others`), the first stepped toward the second: their meeting open. The second's id.
fn met(
    rules: &GameRuleset,
    mine: ([u8; 4], &[(CreatureTypeId, u32)]),
    theirs: ([u8; 4], &[(CreatureTypeId, u32)]),
) -> (GameState, HeroId) {
    met_with(rules, mine, theirs, |_| {})
}

/// [`met`] with `edit` made to the setup after both heroes are placed.
fn met_with(
    rules: &GameRuleset,
    (mine, stacks): ([u8; 4], &[(CreatureTypeId, u32)]),
    (theirs, others): ([u8; 4], &[(CreatureTypeId, u32)]),
    edit: impl FnOnce(&mut GameSetup),
) -> (GameState, HeroId) {
    let mut state = game(rules, vec![], |s: &mut GameSetup| {
        s.heroes[0].details.primary = Some(mine);
        s.heroes[0].army = HeroArmy::Custom(army(stacks));
        let mut second = s.heroes[0].clone();
        second.pos = AT;
        second.hero_type = Some(HeroTypeId::from_raw(2));
        second.details.primary = Some(theirs);
        second.army = HeroArmy::Custom(army(others));
        s.heroes.push(second);
        s.allowed_heroes = (0..rules.core().hero_types().len())
            .filter_map(HeroTypeId::from_index)
            .collect();
        edit(s);
    });
    let other = state
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.owner == RED && h.id != HERO)
        .unwrap()
        .id;
    play(&mut state, rules, walk(&[AT]));
    assert_eq!(state.meeting(RED), Some([HERO, other]));
    (state, other)
}

/// Whether red's selected hero stands shown on its tile after the first command of its open
/// meeting or exchange in `state`, its hero selected, lifted off it before.
fn shown_after(state: &GameState, rules: &GameRuleset) -> bool {
    let mut memory = turn_memory(state);
    let selected = Selection::of(HERO, Danger::default());
    memory.today(state.day()).unwrap().selected = Some(selected);
    let mut rng = Rng::for_stream(9, StreamId::AGENT);
    assert!(choose(state, rules, RED, &mut memory, &mut rng).is_some());
    let turn = memory.today(state.day()).unwrap();
    turn.selection(HERO).unwrap().shown
}

/// The army of `hero` on the map.
fn army_of(state: &GameState, hero: HeroId) -> Vec<ArmyStack> {
    state.adventure().hero(hero).unwrap().army.clone()
}

/// The sum of the creatures of `creature` in `stacks`.
fn total(stacks: &[ArmyStack], creature: CreatureTypeId) -> u32 {
    stacks
        .iter()
        .filter(|s| s.creature == creature)
        .map(|s| s.count)
        .sum()
}

/// The close of the meeting or the exchange.
fn close() -> GameCommand {
    GameCommand::Answer(Answer::Close)
}

// covers: CPU-ANS-010, CPU-ARM-009
#[test]
fn the_hero_of_the_larger_primary_sum_takes_the_others_army() {
    let rules = rules();
    // The visitor stronger (20 against 4): it takes the other's gogs, the other keeping one (its
    // only stack), then its formation; the meeting closed.
    let (mut state, other) = met(&rules, ([5; 4], &[(IMP, 9)]), ([1; 4], &[(GOG, 6)]));
    let commands = answered(&mut state, &rules);
    assert_eq!(commands.last(), Some(&close()));
    assert!(commands.len() > 1);
    assert_eq!(state.meeting(RED), None);
    let (visitor, kept) = (army_of(&state, HERO), army_of(&state, other));
    assert_eq!(total(&visitor, GOG) + total(&kept, GOG), 6);
    assert!(total(&visitor, GOG) > 0, "{visitor:?}");
    assert_eq!(total(&visitor, IMP) + total(&kept, IMP), 9);
    // The other stronger: it takes the visitor's imps.
    let (mut state, other) = met(&rules, ([1; 4], &[(IMP, 9)]), ([5; 4], &[(GOG, 6)]));
    let commands = answered(&mut state, &rules);
    assert_eq!(commands.last(), Some(&close()));
    assert!(total(&army_of(&state, other), IMP) > 0);
    // Equal sums: no army moves, no artifacts to offer: the close alone.
    let (mut state, other) = met(&rules, ([2; 4], &[(IMP, 9)]), ([2; 4], &[(GOG, 6)]));
    assert_eq!(answered(&mut state, &rules), vec![close()]);
    assert_eq!(army_of(&state, other), army(&[(GOG, 6)]));
}

// covers: CPU-ANS-010
/// AI-QUIRK-1 both ways for the meeting's sums (survey §5.5 #86, E31 T4e1): the visitor of its
/// colleague's own skills (2 each) wearing the ring, here +2 Attack and +2 Defense: with the flag
/// stronger by it (12 against 8), it takes the colleague's gogs; without, the sums the heroes'
/// own skills, equal: no army moves.
#[test]
fn ai_quirk_1_the_meeting_counts_the_worn_artifacts_or_not() {
    for (profile, taken) in [("t:faithful", true), ("t:fixed", false)] {
        let rules = rules_edited(profile, strong_ring);
        let (mut state, other) = met_with(
            &rules,
            ([2; 4], &[(IMP, 9)]),
            ([2; 4], &[(GOG, 6)]),
            |s: &mut GameSetup| {
                let mut worn = vec![None; h3_heroes::positions(rules.core()).len()];
                worn[2] = Some(WORN_RING);
                s.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
                    worn,
                    backpack: Vec::new(),
                });
            },
        );
        let commands = answered(&mut state, &rules);
        assert_eq!(commands.last(), Some(&close()), "{profile}");
        let (visitor, kept) = (army_of(&state, HERO), army_of(&state, other));
        assert_eq!(total(&visitor, GOG) > 0, taken, "{profile}: {visitor:?}");
        assert_eq!(total(&visitor, GOG) + total(&kept, GOG), 6);
        assert_eq!(total(&kept, IMP), 0, "{profile}");
    }
}

// covers: CPU-ANS-010, CPU-ARM-009
/// The visitor's single stack (its last, which may only swap, ADV-ARM-002) taken whole by its
/// stronger colleague (E31 T4e1): two gogs in its slot 3 swapped with the colleague's imp, which
/// then moves to the visitor's slot 0, where the plan puts it; before, the move into the
/// colleague's free slot was refused and the meeting closed with nothing moved (AI-STUB-28).
#[test]
fn a_visitors_last_stack_taken_whole_is_swapped() {
    let rules = rules();
    let (mut state, other) = met_with(
        &rules,
        ([1; 4], &[(GOG, 2)]),
        ([5; 4], &[(IMP, 1)]),
        |s: &mut GameSetup| {
            s.heroes[0].army = HeroArmy::Custom(vec![ArmyStack {
                slot: 3,
                creature: GOG,
                count: 2,
            }]);
        },
    );
    let commands = answered(&mut state, &rules);
    assert_eq!(commands.last(), Some(&close()));
    assert_eq!(army_of(&state, other), army(&[(GOG, 2)]));
    assert_eq!(army_of(&state, HERO), army(&[(IMP, 1)]));
}

/// The game with a garrison of `owner`'s holding 5 gogs at [`AT`], `removable` or not, red's
/// hero stepped onto it.
fn garrisoned(rules: &GameRuleset, owner: PlayerId, removable: bool) -> GameState {
    garrison_of(rules, owner, (&[(GOG, 5)], removable))
}

/// [`garrisoned`] with `stacks`, removable.
fn garrisoned_with(
    rules: &GameRuleset,
    owner: PlayerId,
    stacks: &[(CreatureTypeId, u32)],
) -> GameState {
    garrison_of(rules, owner, (stacks, true))
}

/// The game with a garrison of `owner`'s holding `stacks` at [`AT`], `removable` or not, red's
/// hero stepped onto it.
fn garrison_of(
    rules: &GameRuleset,
    owner: PlayerId,
    (stacks, removable): (&[(CreatureTypeId, u32)], bool),
) -> GameState {
    let mut garrison = object(rules, "t:garrison", AT);
    garrison.owner = Some(owner);
    garrison.holds = Holds::Garrison {
        army: army(stacks),
        removable,
    };
    let mut state = game(rules, vec![garrison], |_| {});
    play(&mut state, rules, walk(&[AT]));
    state
}

// covers: CPU-WLK-015
#[test]
fn a_meeting_shows_the_visitor_on_its_tile_a_garrison_leaves_it_lifted() {
    let rules = rules();
    let (state, _) = met(&rules, ([5; 4], &[(IMP, 9)]), ([1; 4], &[(GOG, 6)]));
    assert!(shown_after(&state, &rules));
    assert!(!shown_after(&garrisoned(&rules, RED, true), &rules));
}

// covers: CPU-ANS-010
#[test]
fn an_own_garrisons_troops_are_taken_and_a_fixed_ones_left() {
    let rules = rules();
    // The garrison's one stack: all but one taken (the forced whole worth less, survey §2.3).
    let mut state = garrisoned(&rules, RED, true);
    assert!(state.exchange(RED).is_some());
    let commands = answered(&mut state, &rules);
    assert_eq!(commands.last(), Some(&close()));
    assert_eq!(total(&army_of(&state, HERO), GOG), 4);
    let index = state.adventure().tile_index(AT).unwrap();
    assert_eq!(state.adventure().garrison_army(index), army(&[(GOG, 1)]));
    // Two stacks: whole stacks taken (the garrison's moves listed with the exchange's hero).
    let mut two = garrisoned_with(&rules, RED, &[(GOG, 5), (IMP, 3)]);
    let commands = answered(&mut two, &rules);
    assert_eq!(commands.last(), Some(&close()));
    assert_eq!(total(&army_of(&two, HERO), GOG), 5);
    let mut fixed = garrisoned(&rules, RED, false);
    assert!(fixed.exchange(RED).is_some());
    assert_eq!(answered(&mut fixed, &rules), vec![close()]);
    assert_eq!(total(&army_of(&fixed, HERO), GOG), 0);
}

// covers: CPU-ANS-010
#[test]
fn another_players_hero_or_garrison_is_left_at_once() {
    let rules = rules();
    let state = game(&rules, vec![], |_| {});
    let blue = state
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.owner != RED)
        .unwrap()
        .id;
    let mut record = Record::default();
    let ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
    };
    // An ally's hero (here any other player's): the close (AI-STUB-39).
    assert_eq!(
        Meeting::new(HERO, Met::Hero(blue)).start(&ctx),
        Stage::Close
    );
    // A garrison not red's: the close.
    let blues = garrisoned(&rules, PlayerId::new(1), true);
    let ctx = Ctx {
        state: &blues,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
    };
    let index = u32::try_from(blues.adventure().tile_index(AT).unwrap()).unwrap();
    assert_eq!(
        Meeting::new(HERO, Met::Garrison(index)).start(&ctx),
        Stage::Close
    );
}

// covers: CPU-ANS-010
#[test]
fn a_meeting_has_one_encoding_at_each_stage() {
    let rules = rules();
    let state = game(&rules, vec![], |_| {});
    let other = HeroId::new(4);
    let exchange = |side| Exchange::with((HERO, side), (true, -1, 3));
    let stages = [
        Stage::Start,
        Stage::Exchange(other, exchange(Side::Hero(other))),
        Stage::Exchange(HERO, exchange(Side::Garrison(70_000))),
        Stage::Formation(Formation::new(&state, &rules, HERO)),
        Stage::Given(other),
        Stage::Returned(other),
        Stage::Close,
        Stage::Over,
    ];
    for (met, stage) in [Met::Hero(other), Met::Garrison(9)]
        .into_iter()
        .flat_map(|met| stages.clone().into_iter().map(move |stage| (met, stage)))
    {
        let meeting = Meeting {
            visitor: HERO,
            met,
            stage,
        };
        let mut out = Vec::new();
        meeting.encode(&mut out);
        assert_eq!(Meeting::decode(&mut Reader(&out)), Some(meeting.clone()));
        for end in 0..out.len() {
            assert_eq!(Meeting::decode(&mut Reader(&out[..end])), None, "{end}");
        }
    }
    // Over: the errand's end.
    let mut record = Record::default();
    let mut ctx = Ctx {
        state: &state,
        rules: &rules,
        player: RED,
        record: &mut record,
        kept: &[],
    };
    let mut over = Meeting {
        visitor: HERO,
        met: Met::Hero(other),
        stage: Stage::Over,
    };
    let mut queue = Vec::new();
    assert!(!over.next(&mut ctx, &mut queue) && queue.is_empty());
    // A tag past the variants: what was met, the stage, an exchange's side.
    let start = Meeting::new(HERO, Met::Hero(other));
    let mut out = Vec::new();
    start.encode(&mut out);
    for (at, tag) in [(2, 2), (5, 7)] {
        let mut bad = out.clone();
        bad[at] = tag;
        assert_eq!(Meeting::decode(&mut Reader(&bad)), None, "{at}");
    }
    let side = Meeting {
        stage: Stage::Exchange(other, exchange(Side::Hero(other))),
        ..start
    };
    let mut out = Vec::new();
    side.encode(&mut out);
    out[10] = 3;
    assert_eq!(Meeting::decode(&mut Reader(&out)), None);
}
