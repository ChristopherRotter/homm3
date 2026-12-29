//! Tests of the computer player's frame (E31 T2a): [`choose`] on the town tests' game (red's T0 on
//! (1, 1), its entrance; blue's T1 on (3, 0); red's hero on (0, 0), blue's on (2, 2); the
//! difficulty Normal) and on the crate's plain game (no town): the turn's passes and its end,
//! the order of heroes, the garrison steps (an entry, a refused one, a swap, a garrison hero sent
//! out), the open decisions and the battles, the turn's flag, a new day's turn; the memory's
//! encoding.

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{AdventureCommand, ArmyCommand, ArmyRef, ArmySlot, Pos};
use h3_battle::BattleSide;
use h3_content::{ArtifactTypeId, CreatureTypeId, SpellId};
use h3_contracts::{
    Army, ArmyStack, BattleOutcome, BattleResult, HeroId, PlayerId, StackOrigin, StackRecord,
    TownId,
};
use h3_heroes::ArtifactInstance;
use h3_kernel::hash::{StateHasher, hash_of};
use h3_kernel::{Rng, StreamId};
use h3_towns::{TownCommand, TownHeroChange};
use proptest::prelude::*;

use super::defence::Fold;
use super::equip::Held;
use super::fight::Factors;
use super::grail::Grail;
use super::left::Left;
use super::memory::{Marks, Pass, Plan, Selection, Turn};
use super::spells::SpellGains;
use super::start::{self, HeroValues, Record};
use super::stock::Seen;
use super::turn::{Pick, counted, next_hero};
use super::*;
use crate::town::tests::{rules_with_adventure, town_pack, towns_core_pack, towns_setup};
use crate::{Actor, Answer, GameCommandError, GameEvent, GameSetup, HeroArmy, Manage, apply};

mod fair;
mod patrol;
mod shown;
mod ways;

/// The flag of the original computer's slips (AI-QUIRK-1, ADR-0030 point 10).
const SLIPS: &str = "quirk.computer.original_ai_slips";

/// The computer's meeting takes from an ally's hero (E12 T41, `ADV-QUIRK-90`).
const TAKES: &str = "quirk.adventure.computer_takes_from_allies";

/// `pack`'s profile `t:faithful` with the original computer's slips on, as the shipped packs'
/// `faithful` has them (E31 T4d1a), and since E12 T41 the computer's exchange with an ally's hero,
/// and a profile `t:fixed` without them: the computer's own
/// fixtures keep the slips as read, and a test of a slip's fixed side compiles `t:fixed`.
pub(in crate::computer) fn with_slips(pack: &mut h3_content::ContentPack) {
    let faithful = crate::tests::key("t:faithful");
    for profile in pack.profiles.iter_mut().filter(|p| p.key == faithful) {
        profile.quirks.push((SLIPS.into(), true));
        profile.quirks.push((TAKES.into(), true));
    }
    pack.profiles.push(h3_content::ProfileDef {
        key: crate::tests::key("t:fixed"),
        quirks: vec![],
    });
}

/// `pack`'s profiles without the original computer's slips (a fixture that [`with_slips`] set up,
/// compiled for a slip's fixed side under its `t:faithful`).
pub(in crate::computer) fn without_slips(pack: &mut h3_content::ContentPack) {
    for profile in &mut pack.profiles {
        profile.quirks.retain(|(quirk, _)| quirk != SLIPS);
    }
}

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const T0: TownId = TownId::new(0);
const ENTRANCE: Pos = Pos::new(1, 1, 0);

fn heroes(change: TownHeroChange) -> GameCommand {
    GameCommand::Town(TownCommand::Heroes { town: T0, change })
}

fn stream() -> Rng {
    Rng::for_stream(9, StreamId::AGENT)
}

/// The town tests' game with `edit` made to its setup.
/// The town fixtures' rules (`crate::town::tests::towns_rules`) with AI-QUIRK-1 on in their
/// `t:faithful` ([`with_slips`]).
fn towns_rules() -> GameRuleset {
    let mut core = towns_core_pack(false);
    with_slips(&mut core);
    rules_with_adventure(core, &town_pack(false), |_| {})
}

fn town_game(edit: impl FnOnce(&mut GameSetup)) -> (GameRuleset, GameState) {
    let rules = towns_rules();
    let mut setup = towns_setup(&rules);
    edit(&mut setup);
    let game = GameState::new(&rules, &setup, 3).unwrap_or_else(|e| panic!("{e:?}"));
    (rules, game)
}

/// A second hero of red's on `pos`, of the first one's type and army, with `imps` imps.
fn red_hero(setup: &mut GameSetup, pos: Pos, imps: u32) {
    let mut hero = setup.heroes[0].clone();
    hero.pos = pos;
    hero.army = imps_army(imps);
    setup.heroes.push(hero);
}

/// `count` imps in slot 0.
fn imps_army(count: u32) -> HeroArmy {
    HeroArmy::Custom(vec![ArmyStack {
        slot: 0,
        creature: CreatureTypeId::from_raw(0),
        count,
    }])
}

/// `command` of `player`, which must apply.
fn run(state: &mut GameState, rules: &GameRuleset, player: PlayerId, command: GameCommand) {
    let mut events: Vec<GameEvent> = Vec::new();
    apply(
        state,
        rules,
        Actor::Player(player),
        command.clone(),
        &mut events,
    )
    .unwrap_or_else(|e| panic!("{command:?}: {e:?}"));
}

/// The commands of `player`'s turn by [`choose`], each applied, to its `EndTurn`; each call made
/// twice on copies of the memory and the stream, which must agree.
fn turn(state: &mut GameState, rules: &GameRuleset, memory: &mut Memory) -> Vec<GameCommand> {
    let player = state.turn_group()[0];
    let mut rng = stream();
    let mut commands = Vec::new();
    while let Some(command) = {
        let (mut again, mut other) = (memory.clone(), rng.clone());
        let command = choose(state, rules, player, memory, &mut rng);
        assert_eq!(
            choose(state, rules, player, &mut again, &mut other),
            command
        );
        assert_eq!((&again, &other), (&*memory, &rng));
        command
    } {
        run(state, rules, player, command.clone());
        commands.push(command.clone());
        assert!(commands.len() < 32, "{commands:?}");
        if command == GameCommand::EndTurn {
            break;
        }
    }
    commands
}

/// The memory's turn, which [`Memory::turn_of`] gives for its own day.
fn frame(memory: &mut Memory, day: u32) -> Turn {
    memory
        .turn_of(day, |_| panic!("no turn"), |_| true)
        .0
        .clone()
}

// covers: CPU-TRN-001, CPU-TRN-002, CPU-TRN-004, CPU-SIM-014
#[test]
fn a_turn_without_a_step_ends_at_once_and_a_new_day_starts_a_new_turn() {
    let (rules, mut game) = town_game(|_| {});
    let (mut red, mut blue) = (Memory::new(), Memory::new());
    // The first turn's start draws the heroes' fight factors before anything else.
    let factors = Factors::draw(&rules, &mut stream());
    assert_eq!(factors.0.len(), rules.core().hero_types().len());
    let record = Record {
        factors: factors.clone(),
        ..start::record(&game, &rules, RED)
    };
    // Only the acting player has a command; none for a player not in the game.
    assert_eq!(choose(&game, &rules, BLUE, &mut blue, &mut stream()), None);
    let nobody = PlayerId::new(7);
    assert_eq!(
        choose(&game, &rules, nobody, &mut blue, &mut stream()),
        None
    );
    assert_eq!(blue, Memory::new());
    // Red's hero finds no destination (nothing on the town fixture it values), is done and
    // stands on no town: the turn ends.
    assert_eq!(turn(&mut game, &rules, &mut red), [GameCommand::EndTurn]);
    let played = frame(&mut red, 1);
    assert_eq!(
        played,
        Turn {
            day: 1,
            pass: Pass::Over,
            flag: true,
            next: None,
            visit: None,
            asleep: vec![HeroId::new(0)],
            record,
            selected: None,
            spent: Vec::new(),
            walk: None,
            errand: None,
            fold: None,
            marks: Marks::default(),
            gated: Vec::new(),
            crossed: Vec::new(),
            held: vec![(
                HeroId::new(0),
                (
                    game.hero(HeroId::new(0)).unwrap().experience,
                    Held {
                        items: vec![None; 4],
                        arranges: false,
                    },
                ),
            )],
            goal: None,
        }
    );
    assert_eq!(choose(&game, &rules, RED, &mut red, &mut stream()), None);
    assert_eq!(turn(&mut game, &rules, &mut blue), [GameCommand::EndTurn]);
    // Day 2: red's turn starts anew, its heroes awake again.
    assert_eq!(game.day(), 2);
    let mut fresh = red.clone();
    let mut rng = stream();
    assert_eq!(
        choose(&game, &rules, RED, &mut fresh, &mut rng),
        Some(GameCommand::EndTurn)
    );
    // Its records anew too, the treasury grown by the day's income, but for the heroes' fight
    // factors: drawn once a game.
    let record = Record {
        factors,
        ..start::record(&game, &rules, RED)
    };
    assert_ne!(record.means, played.record.means);
    assert_eq!(
        frame(&mut fresh, 2),
        Turn {
            day: 2,
            record,
            ..played
        }
    );
    // The frame draws nothing more; the planning draws once a scored candidate (CPU-PLN-005).
    assert_ne!(rng, stream());
}

// covers: CPU-TRN-002
#[test]
fn the_turns_flag_is_a_town_owned_above_easy() {
    let flag = |difficulty: u8, towns: bool| {
        let (rules, game) = town_game(|setup| {
            setup.difficulty = difficulty;
            if !towns {
                setup.towns.clear();
                setup.map.objects.clear();
                setup.players[0].start = Default::default();
                setup.players[1].start = Default::default();
            }
        });
        let mut memory = Memory::new();
        choose(&game, &rules, RED, &mut memory, &mut stream()).unwrap();
        frame(&mut memory, 1).flag
    };
    assert!(flag(1, true));
    assert!(!flag(0, true));
    assert!(!flag(1, false));
}

// covers: CPU-TRN-004
#[test]
fn a_hero_done_on_its_town_goes_into_the_empty_garrison() {
    // Its turn on its town's entrance visits the town first (CPU-TWN-016): the formation moves its
    // stack into the first slot, the visit ends in the town's opening.
    let (rules, mut game) = town_game(|setup| setup.heroes[0].pos = ENTRANCE);
    let mut memory = Memory::new();
    let commands = turn(&mut game, &rules, &mut memory);
    let formation = GameCommand::Manage(Manage::Army(ArmyCommand::Move {
        from: ArmySlot {
            army: ArmyRef::Hero(HeroId::new(0)),
            slot: 1,
        },
        to: ArmySlot {
            army: ArmyRef::Hero(HeroId::new(0)),
            slot: 0,
        },
    }));
    assert_eq!(
        commands,
        [
            formation,
            open(),
            heroes(TownHeroChange::Enter),
            GameCommand::EndTurn
        ]
    );
    assert_eq!(
        game.adventure().town_hero(T0).map(|hero| hero.id),
        Some(HeroId::new(0))
    );
    // Blue's hero stands on no town of blue's: nothing.
    assert_eq!(
        turn(&mut game, &rules, &mut Memory::new()),
        [GameCommand::EndTurn]
    );
}

/// Red's turn of day 1 in its first pass, its hero 0 on T0's entrance after its visit, `selected`
/// its player's selection and `spent` its overlay.
fn visited(selected: Option<Selection>, spent: Vec<(HeroId, u32)>) -> Memory {
    holding(Turn {
        day: 1,
        pass: Pass::First,
        flag: false,
        next: None,
        visit: Some((HeroId::new(0), true)),
        asleep: Vec::new(),
        record: sample_record(),
        selected,
        spent,
        walk: None,
        errand: None,
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    })
}

// covers: CPU-TRN-007, CPU-TRN-004
#[test]
fn a_hero_an_agent_keeps_on_its_town_goes_into_the_garrison_as_one_without_a_destination() {
    let (rules, game) = town_game(|setup| setup.heroes[0].pos = ENTRANCE);
    let mut memory = visited(None, vec![]);
    let mut rng = stream();
    let mut answer =
        |row| choose_or_ask(&game, &rules, RED, &mut memory, &mut rng, row).map(Option::unwrap);
    assert_eq!(answer(None), Ok(Reply::Question));
    let enters = Reply::Command(heroes(TownHeroChange::Enter));
    assert_eq!(answer(Some(STAY)), Ok(enters));
}

// covers: CPU-WLK-015, CPU-WLK-010, CPU-TRN-004
#[test]
fn the_selected_hero_picked_again_stands_as_its_stop_left_it_a_new_one_is_lifted() {
    let (rules, game) = town_game(|setup| setup.heroes[0].pos = ENTRANCE);
    let hero = HeroId::new(0);
    let shown = |id| Selection {
        shown: true,
        ..Selection::of(id, plan::Danger::default())
    };
    // Its visit over, the hero finds nothing to walk to and goes into the garrison.
    let after = |selected, spent| {
        let mut memory = visited(selected, spent);
        let mut rng = stream();
        let command = choose(&game, &rules, RED, &mut memory, &mut rng);
        assert_eq!(command, Some(heroes(TownHeroChange::Enter)));
        frame(&mut memory, 1)
            .selected
            .map(|now| (now.hero, now.shown, now.danger.width))
    };
    let width = game.adventure().map().width();
    // Still selected: its danger map kept, no lift before its next step (0x526320).
    assert_eq!(after(Some(shown(hero)), vec![]), Some((hero, true, 0)));
    // Another one's selection, or none: the hero selected anew, its map built, lifted.
    let other = Some(shown(HeroId::new(1)));
    assert_eq!(after(other, vec![]), Some((hero, false, width)));
    assert_eq!(after(None, vec![]), Some((hero, false, width)));
    // With no points left (the victory town's hold) nothing is selected (0x5262B0).
    let held = vec![(hero, memory::ZEROED)];
    assert_eq!(after(None, held), None);
}

// covers: CPU-TWN-024, CPU-TRN-004
#[test]
fn a_hero_that_holds_the_victory_town_has_its_points_set_to_0_at_its_visit() {
    // E31 T5b: red's hero 0 on T0's entrance, a second hero of red's of the same primary skills
    // (the later in the list the strongest), the goal to capture T0 (red a computer, else the
    // build drops it): above Easy the visit holds the town (the overlay's points 0, CPU-WLK-011),
    // on Easy not; either way the hero, with nothing to walk to, goes into the empty garrison.
    for difficulty in [1, 0] {
        let (rules, mut game) = town_game(|setup| {
            setup.difficulty = difficulty;
            setup.players[0].human = false;
            setup.heroes[0].pos = ENTRANCE;
            red_hero(setup, Pos::new(0, 3, 0), 1);
            setup.victory = crate::conditions::Victory::Special {
                goal: crate::conditions::Goal::Capture(T0),
                standard_also: true,
                computers_too: false,
            };
        });
        assert!(matches!(
            game.victory(),
            crate::conditions::Victory::Special { .. }
        ));
        let mut memory = Memory::new();
        let commands = turn(&mut game, &rules, &mut memory);
        assert!(commands.contains(&open()), "{commands:?}");
        let zeroed = (HeroId::new(0), memory::ZEROED);
        let held = frame(&mut memory, 1).spent.contains(&zeroed);
        assert_eq!(held, difficulty > 0, "{commands:?}");
        assert_eq!(
            game.adventure().town_hero(T0).map(|hero| hero.id),
            Some(HeroId::new(0))
        );
    }
}

// covers: CPU-TRN-004
#[test]
fn an_entry_the_engine_refuses_is_no_step() {
    // The visitor's full stack of imps does not take the garrison's imp (TWN-ROW-002): the
    // original's town_visitor_to_garrison does nothing then.
    let rules = towns_rules();
    let most = rules.adventure().params().max_stack_count();
    let (rules, mut game) = town_game(|setup| {
        setup.heroes[0].pos = ENTRANCE;
        setup.heroes[0].army = imps_army(most);
    });
    let (adventure, _) = game.adventure_with_heroes();
    adventure.set_town_garrison(
        T0,
        vec![ArmyStack {
            slot: 1,
            creature: CreatureTypeId::from_raw(0),
            count: 1,
        }],
    );
    let mut refused = game.clone();
    let mut events = Vec::new();
    let enter = heroes(TownHeroChange::Enter);
    assert!(apply(&mut refused, &rules, Actor::Player(RED), enter, &mut events).is_err());
    assert_eq!(
        turn(&mut game, &rules, &mut Memory::new()),
        [open(), GameCommand::EndTurn]
    );
    assert_eq!(game.adventure().town_hero(T0), None);
}

/// T0's opening, a visit's last command (CPU-TWN-016).
fn open() -> GameCommand {
    GameCommand::Town(TownCommand::Open { town: T0 })
}

/// Red's hero 2 (20 imps) in T0's garrison, red's hero 0 (9 imps) moved onto its entrance.
fn swap_game() -> (GameRuleset, GameState) {
    let (rules, mut game) = town_game(|setup| red_hero(setup, ENTRANCE, 20));
    run(&mut game, &rules, RED, heroes(TownHeroChange::Enter));
    let step = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: vec![ENTRANCE],
    });
    run(&mut game, &rules, RED, step);
    (rules, game)
}

// covers: CPU-TRN-003, CPU-TRN-004
#[test]
fn a_visitor_done_swaps_with_an_awake_garrison_hero_which_then_stays_out() {
    // The garrison hero has its points and has not played: the two change places. Out and done,
    // it keeps the visitor's place: the hero now in the garrison is done, and its army is worth
    // no less (the test core's creatures are worth 0; `h3-sim`'s tests swap back on the
    // original packs' values).
    // Each hero's turn on the entrance visits the town first (CPU-TWN-016): hero 0's formation and
    // opening, then, swapped out, hero 2's opening.
    let (rules, mut game) = swap_game();
    let mut memory = Memory::new();
    let commands = turn(&mut game, &rules, &mut memory);
    assert_eq!(commands.len(), 5);
    assert_eq!(
        commands[1..],
        [
            open(),
            heroes(TownHeroChange::Swap),
            open(),
            GameCommand::EndTurn
        ]
    );
    assert_eq!(
        game.adventure().town_hero(T0).map(|hero| hero.id),
        Some(HeroId::new(0))
    );
    assert_eq!(game.adventure().town_visitor(T0), Some(HeroId::new(2)));
    assert_eq!(
        frame(&mut memory, 1).asleep,
        [HeroId::new(0), HeroId::new(2)]
    );
}

// covers: CPU-TRN-003, CPU-TRN-004
#[test]
fn a_garrison_hero_is_sent_out_once_every_hero_is_done_and_plays_next() {
    let (rules, mut game) = town_game(|setup| red_hero(setup, ENTRANCE, 4));
    run(&mut game, &rules, RED, heroes(TownHeroChange::Enter));
    let mut memory = Memory::new();
    let mut rng = stream();
    // Red's hero 0 plays first and is done; then hero 2 is sent out, to play next.
    assert_eq!(
        choose(&game, &rules, RED, &mut memory, &mut rng),
        Some(heroes(TownHeroChange::Leave))
    );
    assert_eq!(frame(&mut memory, 1).next, Some(HeroId::new(2)));
    assert_eq!(frame(&mut memory, 1).asleep, [HeroId::new(0)]);
    run(&mut game, &rules, RED, heroes(TownHeroChange::Leave));
    // It visits the town (CPU-TWN-016); done at once, on its town's entrance with the garrison
    // empty: it goes back in.
    assert_eq!(
        turn(&mut game, &rules, &mut memory),
        [open(), heroes(TownHeroChange::Enter), GameCommand::EndTurn]
    );
    assert_eq!(frame(&mut memory, 1).next, None);
}

// covers: CPU-TRN-003
#[test]
fn no_garrison_hero_is_sent_out_with_eight_heroes_on_the_map() {
    let (rules, mut game) = town_game(|setup| {
        red_hero(setup, ENTRANCE, 4);
        for (x, y) in [(0, 1), (0, 2), (0, 3), (1, 0), (1, 2), (1, 3), (2, 0)] {
            red_hero(setup, Pos::new(x, y, 0), 1);
        }
    });
    run(&mut game, &rules, RED, heroes(TownHeroChange::Enter));
    assert_eq!(game.adventure().hero_list(RED).len(), 8);
    assert_eq!(
        turn(&mut game, &rules, &mut Memory::new()),
        [GameCommand::EndTurn]
    );
}

// covers: CPU-TRN-003
#[test]
fn the_weakest_hero_by_its_primary_skills_plays_first_a_tie_to_the_earlier_in_the_list() {
    let (rules, game) = town_game(|setup| {
        for (x, primary) in [(0, [0, 0, 0, 0]), (1, [3, 3, 3, 3]), (2, [0, 0, 0, 0])] {
            red_hero(setup, Pos::new(x, 3, 0), 1);
            setup.heroes.last_mut().unwrap().details.primary = Some(primary);
        }
        setup.heroes[0].details.primary = Some([5, 5, 5, 5]);
    });
    let mut memory = Memory::new();
    let (turn, _) = memory.turn_of(
        1,
        |_| Turn {
            day: 1,
            pass: Pass::First,
            flag: false,
            next: None,
            visit: None,
            asleep: Vec::new(),
            record: Record::default(),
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
        },
        |_| true,
    );
    let mut order = Vec::new();
    while let Pick::Hero(hero, alone) = next_hero(&game, &rules, RED, turn) {
        order.push((hero.id.raw(), alone));
        turn.sleep(hero.id);
    }
    assert!(matches!(next_hero(&game, &rules, RED, turn), Pick::None));
    assert_eq!(order, [(2, false), (4, false), (3, false), (0, true)]);
}

#[test]
fn a_primary_skill_counts_as_its_signed_byte_from_its_floor_to_99() {
    for (value, floor, counts) in [
        (0, 0, 0),
        (0, 1, 1),
        (1, 0, 1),
        (57, 1, 57),
        (99, 0, 99),
        (100, 1, 99),
        (127, 0, 99),
        (128, 1, 1),
        (255, 0, 0),
    ] {
        assert_eq!(counted(value, floor), counts, "{value} from {floor}");
    }
}

/// The plain game's red hero (0) attacking blue's on (2, 2): a battle open in red's turn.
fn battle() -> (GameRuleset, GameState) {
    let rules = crate::tests::rules();
    let mut game = GameState::new(&rules, &crate::tests::setup(), 5).unwrap();
    let attack = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(0),
        path: vec![Pos::new(1, 1, 0), Pos::new(2, 2, 0)],
    });
    run(&mut game, &rules, RED, attack);
    (rules, game)
}

// covers: CPU-TRN-001, CPU-TRN-007
#[test]
fn a_battle_is_the_battle_seats_and_a_level_up_is_answered_while_it_holds_the_game() {
    let (rules, game) = battle();
    assert!(game.battle(RED).is_some());
    for player in [RED, BLUE] {
        let mut memory = Memory::new();
        assert_eq!(
            choose(&game, &rules, player, &mut memory, &mut stream()),
            None
        );
        assert_eq!(
            choose_fair(&game, &rules, player, &mut memory, &mut stream()),
            None
        );
        assert_eq!(memory, Memory::new());
    }
    // Blue's hero wins as the defender and levels up: the game waits for its answer, which is
    // the default (no turn's record yet: CPU-SKL-004); red has no command meanwhile.
    let mut setup = crate::tests::setup();
    for hero in &mut setup.heroes {
        hero.details.experience = Some(950);
    }
    let mut second = setup.heroes[0].clone();
    second.pos = Pos::new(3, 0, 0);
    setup.heroes.push(second);
    let mut held = GameState::new(&rules, &setup, 5).unwrap();
    let mut survivors = [Army { stacks: vec![] }, Army { stacks: vec![] }];
    survivors[1].stacks = vec![ArmyStack {
        slot: 1,
        creature: CreatureTypeId::from_raw(0),
        count: 1,
    }];
    let mut stacks = [vec![], vec![]];
    stacks[0] = vec![StackRecord {
        origin: StackOrigin::Army(0),
        creature: CreatureTypeId::from_raw(1),
        start: 2,
        end: 0,
    }];
    let outcome = BattleOutcome {
        result: BattleResult::Victory(BattleSide::Defender),
        survivors,
        war_machines: [vec![], vec![]],
        stacks,
        surrender_cost: None,
        heroes: [None, None],
        rounds: 1,
    };
    let sides = (
        [Some(RED), Some(BLUE)],
        [Some(HeroId::new(0)), Some(HeroId::new(1))],
        Pos::new(0, 0, 0),
    );
    held.end_battle(&rules, sides, None, &outcome, &mut Vec::new());
    assert_eq!(held.waiting_for(), Some(BLUE));
    let mut memory = Memory::new();
    assert_eq!(choose(&held, &rules, RED, &mut memory, &mut stream()), None);
    // The fair variant builds red no world meanwhile (E31 T6f1): its stream is left as it was.
    let mut drawn = stream();
    assert_eq!(
        choose_fair(&held, &rules, RED, &mut memory, &mut drawn),
        None
    );
    assert_eq!(drawn, stream());
    let answer = choose(&held, &rules, BLUE, &mut memory, &mut stream()).unwrap();
    assert_eq!(
        answer,
        GameCommand::Answer(default_answer(&held, &rules, BLUE).unwrap())
    );
    let fair = choose_fair(&held, &rules, BLUE, &mut Memory::new(), &mut stream());
    assert_eq!(fair.as_ref(), Some(&answer));
    assert!(matches!(answer, GameCommand::Answer(Answer::LevelUp(_))));
    // Counted in the census (E31 T5e1), once: the memory holds no turn.
    let census = Census {
        level_ups: 1,
        ..Census::default()
    };
    assert_eq!(memory.take_census(), census);
    assert_eq!(memory.take_census(), Census::default());
    // An errand in progress waits for the answer (E31 T3g: a level-up its own command opened,
    // the engine refusing every other command meanwhile), and goes on after it.
    let formation = armies::arrange::Formation::new(&held, &rules, HeroId::new(1));
    let mut busy = holding(Turn {
        day: held.day(),
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: sample_record(),
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: Some(errand::Errand::of(errand::Routine::Formation(formation))),
        fold: None,
        marks: Marks::default(),
        gated: Vec::new(),
        crossed: Vec::new(),
        held: Vec::new(),
        goal: None,
    });
    let kept = busy.clone();
    assert_eq!(
        choose(&held, &rules, BLUE, &mut busy, &mut stream()),
        Some(answer.clone())
    );
    assert_eq!(busy, kept);
    run(&mut held, &rules, BLUE, answer);
    assert_eq!(held.waiting_for(), None);
    // Then red's turn goes on: its hero 2 is done, and the turn ends.
    assert_eq!(turn(&mut held, &rules, &mut memory), [GameCommand::EndTurn]);
    let mut refused = held.clone();
    let mut events = Vec::new();
    assert_eq!(
        apply(
            &mut refused,
            &rules,
            Actor::Player(RED),
            GameCommand::EndTurn,
            &mut events
        ),
        Err(GameCommandError::NotYourTurn(RED))
    );
}

/// A memory holding `turn`.
fn holding(turn: Turn) -> Memory {
    let mut memory = Memory::new();
    let day = turn.day;
    memory.turn_of(day, |_| turn, |_| true);
    memory
}

fn record_strategy() -> impl Strategy<Value = Record> {
    let lists = (
        proptest::collection::btree_map(any::<u16>(), (any::<u32>(), any::<[i32; 5]>()), 0..6),
        proptest::collection::btree_map(
            any::<u16>(),
            any::<i32>().prop_filter("not 0", |t| *t != 0),
            0..6,
        ),
        proptest::collection::btree_map(any::<u16>(), 1_u8.., 0..6),
    );
    let arrays = (0_usize..8).prop_flat_map(|n| {
        proptest::collection::vec(any::<i32>(), 3 * n)
            .prop_map(move |v| (v[..n].to_vec(), v[n..2 * n].to_vec(), v[2 * n..].to_vec()))
    });
    let means = (any::<i32>(), any::<u32>());
    let factors = proptest::collection::vec([75_u8..=100, 100_u8..=125], 0..4);
    let tile = (any::<u16>(), any::<u16>(), any::<u8>()).prop_map(|(x, y, l)| Pos::new(x, y, l));
    let grail = (proptest::option::of(tile), any::<u8>())
        .prop_map(|(target, visited)| Grail { target, visited });
    let record = (any::<i32>(), arrays, 1_u8..=10, factors);
    let left = proptest::collection::vec(any::<u16>(), 0..3);
    let seen = proptest::collection::vec((any::<(u16, u16, u8)>(), left), 0..3);
    let merchants = proptest::option::of(proptest::collection::vec(any::<u16>(), 0..3));
    let seen = (seen, merchants).prop_map(|(markets, merchants)| {
        let mut seen = Seen::default();
        let ids = |left: Vec<u16>| left.into_iter().map(ArtifactTypeId::from_raw).collect();
        merchants
            .into_iter()
            .for_each(|it| seen.see_merchants(ids(it)));
        for ((x, y, level), left) in markets {
            seen.see(Pos::new(x, y, level), ids(left));
        }
        seen
    });
    let start = (means, grail, lists, seen);
    (record, start).prop_map(
        |(
            (eyes, (reserve, means, demand), markets, factors),
            ((mean, artifacts), grail, (heroes, threats, towns), seen),
        )| {
            Record {
                eyes,
                reserve,
                means,
                demand,
                markets,
                mean,
                artifacts,
                grail,
                heroes: heroes
                    .into_iter()
                    .map(
                        |(h, (experience, [power, rounds, knowledge, doubled, refilled]))| {
                            let spells = SpellGains {
                                power,
                                rounds,
                                knowledge,
                                doubled,
                                refilled,
                            };
                            (HeroId::new(h), HeroValues { experience, spells })
                        },
                    )
                    .collect(),
                threats: threats
                    .into_iter()
                    .map(|(h, t)| (HeroId::new(h), t))
                    .collect(),
                towns: towns
                    .into_iter()
                    .map(|(t, c)| (TownId::new(t), c))
                    .collect(),
                factors: Factors(factors),
                seen,
                ..Record::default()
            }
        },
    )
}

fn turn_strategy() -> impl Strategy<Value = Turn> {
    (
        any::<u32>(),
        0_u8..5,
        any::<bool>(),
        proptest::option::of(any::<u16>()),
        proptest::collection::btree_set(any::<u16>(), 0..12),
        record_strategy(),
        proptest::option::of((any::<u16>(), any::<bool>())),
    )
        .prop_map(|(day, pass, flag, next, asleep, record, visit)| Turn {
            day,
            pass: [
                Pass::Start,
                Pass::First,
                Pass::Middle,
                Pass::Second,
                Pass::Over,
            ][usize::from(pass)],
            flag,
            next: next.map(HeroId::new),
            visit: visit.map(|(hero, alone)| (HeroId::new(hero), alone)),
            asleep: asleep.into_iter().map(HeroId::new).collect(),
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
        })
}

/// A start's record with every field set (two resources, one entry in each list).
fn sample_record() -> Record {
    Record {
        eyes: -2,
        reserve: vec![1, 2],
        means: vec![3, -1],
        demand: vec![0x0100, 4],
        markets: 3,
        mean: 7,
        artifacts: 0x4120_0000,
        grail: Grail {
            target: Some(Pos::new(0x0102, 3, 1)),
            visited: 4,
        },
        heroes: vec![(
            HeroId::new(1),
            HeroValues {
                experience: 0x3F80_0000,
                spells: SpellGains {
                    power: 10,
                    rounds: -1,
                    knowledge: 12,
                    doubled: 3,
                    refilled: 0x0102_0304,
                },
            },
        )],
        threats: vec![(HeroId::new(9), 2_500_000)],
        towns: vec![(TownId::new(0), 2)],
        factors: Factors(vec![[75, 125], [100, 101]]),
        seen: sample_seen(),
        left: {
            let mut left = Left::default();
            left.keep(Pos::new(7, 8, 1), vec![5, 0]);
            left.refuse(Pos::new(0x0102, 3, 1));
            left
        },
        ..Record::default()
    }
}

/// A Black Market and the Artifact Merchants seen with one artifact left each (CPU-OBJ-017,
/// CPU-TWN-029).
fn sample_seen() -> Seen {
    let mut seen = Seen::default();
    seen.see(
        Pos::new(0x0102, 3, 1),
        vec![ArtifactTypeId::from_raw(0x0405)],
    );
    seen.see_merchants(vec![ArtifactTypeId::from_raw(0x0607)]);
    seen
}

/// The two kept plans of [`the_memory_has_one_encoding_and_refuses_any_other_bytes`].
fn sample_plans() -> [(HeroId, Plan); 2] {
    [
        (
            HeroId::new(1),
            Plan {
                destination: Pos::new(0x0102, 3, 1),
                beyond: 0x0405,
                must_go: true,
            },
        ),
        (
            HeroId::new(0x0203),
            Plan {
                destination: Pos::new(4, 5, 0),
                beyond: 0,
                must_go: false,
            },
        ),
    ]
}

/// A memory holding `turn` and the kept `plans`.
fn planned(turn: Turn, plans: &[(HeroId, Plan)]) -> Memory {
    let mut memory = Memory::new();
    let day = turn.day;
    let (_, kept) = memory.turn_of(day, |_| turn, |_| true);
    for &(hero, plan) in plans {
        kept.set(hero, Some(plan));
    }
    memory
}

// covers: CPU-TRN-005
#[test]
fn the_memory_has_one_encoding_and_refuses_any_other_bytes() {
    let empty = Memory::new();
    assert_eq!(empty, Memory::default());
    assert_eq!(empty.encode(), [26, 0, 0, 0, 0, 0, 0, 0, 0]);
    let turn = Turn {
        day: 0x0102_0304,
        pass: Pass::Second,
        flag: true,
        next: Some(HeroId::new(0x0506)),
        visit: Some((HeroId::new(0x0708), true)),
        asleep: vec![HeroId::new(1), HeroId::new(0x0203)],
        record: sample_record(),
        selected: None,
        spent: Vec::new(),
        walk: None,
        errand: None,
        fold: None,
        marks: Marks {
            kept: vec![TownId::new(3)],
            next: vec![TownId::new(1), TownId::new(0x0203)],
        },
        gated: vec![
            (HeroId::new(2), TownId::new(1)),
            (HeroId::new(2), TownId::new(0x0304)),
        ],
        crossed: vec![
            (HeroId::new(2), Pos::new(1, 2, 0)),
            (HeroId::new(2), Pos::new(0x0304, 5, 1)),
        ],
        held: vec![(
            HeroId::new(3),
            (
                0x0405_0607,
                Held {
                    items: vec![
                        None,
                        Some(ArtifactInstance {
                            artifact: ArtifactTypeId::from_raw(5),
                            spell: Some(SpellId::from_raw(6)),
                        }),
                    ],
                    arranges: true,
                },
            ),
        )],
        goal: None,
    };
    let full = planned(turn.clone(), &sample_plans());
    let bytes = full.encode();
    let frame: [u8; 26] = [
        26, 0, 0, 0, 1, 4, 3, 2, 1, 3, 1, 1, 6, 5, 1, 8, 7, 1, 2, 0, 0, 0, 1, 0, 3, 2,
    ];
    // ... the artifacts' mean, the Grail target (its tag, column, row and level) and the Obelisk
    // count it was computed at (CPU-STA-009), the heroes' values ..., their fight factors' draws
    // (CPU-SIM-014), the Black Market and the merchants seen (CPU-OBJ-017, CPU-TWN-029), what this
    // week's visits left (CPU-TRN-007: its tile, its creatures) and the tile it was refused a dig on.
    let record: [u8; 155] = [
        0xFE, 0xFF, 0xFF, 0xFF, 2, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 0xFF, 0xFF, 0xFF,
        0xFF, 0, 1, 0, 0, 4, 0, 0, 0, 3, 7, 0, 0, 0, 0, 0, 0x20, 0x41, 1, 2, 1, 3, 0, 1, 4, 1, 0,
        0, 0, 1, 0, 0, 0, 0x80, 0x3F, 10, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 12, 0, 0, 0, 3, 0, 0, 0,
        4, 3, 2, 1, 1, 0, 0, 0, 9, 0, 0xA0, 0x25, 0x26, 0, 1, 0, 0, 0, 0, 0, 2, 2, 0, 0, 0, 75,
        125, 100, 101, 1, 0, 0, 0, 2, 1, 3, 0, 1, 1, 0, 0, 0, 5, 4, 1, 1, 0, 0, 0, 7, 6, 1, 0, 0,
        0, 7, 0, 8, 0, 1, 2, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 2, 1, 3, 0, 1,
    ];
    // No selection, no overlay, no walk, no errand, no fold (CPU-WLK-001, -010, -011; CPU-TRN-006;
    // CPU-TWN-006); the kept marks, today's and the next day's (CPU-TWN-011); the towns a hero
    // left by a free gate jump (E31 T6g); the tiles it came out at from a teleporter with one exit
    // (CPU-PLN-012); a hero's experience and artifacts at the turn's end (CPU-ART-015): an empty
    // position and a scroll, the flag; no goal question (ADR-0034).
    let after: [u8; 76] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 3, 0, 2, 0, 0, 0, 1, 0, 3, 2, 2, 0, 0, 0, 2, 0, 1, 0,
        2, 0, 4, 3, 2, 0, 0, 0, 2, 0, 1, 0, 2, 0, 0, 2, 0, 4, 3, 5, 0, 1, 1, 0, 0, 0, 3, 0, 7, 6,
        5, 4, 2, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 5, 0, 6, 0, 1, 0,
    ];
    let plans: [u8; 24] = [
        2, 0, 0, 0, 1, 0, 2, 1, 3, 0, 1, 5, 4, 1, 3, 2, 4, 0, 5, 0, 0, 0, 0, 0,
    ];
    assert_eq!(
        bytes,
        [&frame[..], &record[..], &after[..], &plans[..]].concat()
    );
    assert_eq!(Memory::decode(&bytes), Ok(full.clone()));
    assert_eq!(Memory::decode(&empty.encode()), Ok(empty.clone()));
    // The hash is FNV-1a over the encoding.
    let mut h = StateHasher::new();
    h.write_bytes(&bytes);
    assert_eq!((full.hash(), hash_of(&full)), (h.finish(), h.finish()));
    assert_ne!(full.hash(), empty.hash());
    // Every shorter prefix, a longer one and each value out of its range are refused: the tags,
    // the pass, the flag, the visited hero's tag and alone flag, the done heroes' order, the rate's
    // row (0 and 11), the Grail target's tag, a threat of 0, a town's count of 0, a hero's draw
    // past each bound (CPU-SIM-014), the next day's marks' order, the gate-left towns' and the
    // came-out tiles' order, an empty position's spell and the artifacts' flag, the goal
    // question's tag, a must-go of 2 and the plans' heroes' order.
    let malformed = Err(MemoryError::Malformed);
    for end in 0..bytes.len() {
        assert_eq!(Memory::decode(&bytes[..end]), malformed, "{end}");
    }
    let mut longer = bytes.clone();
    longer.push(0);
    assert_eq!(Memory::decode(&longer), malformed);
    let edits: [(usize, &[u8]); 24] = [
        (4, &[2]),
        (9, &[7]),
        (10, &[2]),
        (11, &[2]),
        (14, &[2]),
        (17, &[2]),
        (23, &[3]),
        (58, &[0]),
        (58, &[11]),
        (67, &[2]),
        (110, &[0, 0, 0, 0]),
        (120, &[0]),
        (125, &[74]),
        (126, &[126]),
        (127, &[101]),
        (128, &[99]),
        (201, &[1, 0]),
        (213, &[0, 0]),
        (228, &[0, 0]),
        (249, &[0]),
        (255, &[2]),
        (256, &[2]),
        (270, &[2]),
        (271, &[1, 0]),
    ];
    for (at, values) in edits {
        let mut edited = bytes.clone();
        edited[at..at + values.len()].copy_from_slice(values);
        assert_eq!(Memory::decode(&edited), malformed, "{at}: {values:?}");
    }
    let equal = holding(Turn {
        asleep: vec![HeroId::new(3), HeroId::new(3)],
        ..turn.clone()
    });
    assert_eq!(Memory::decode(&equal.encode()), malformed);
    let mut twice = sample_record();
    twice.heroes.push((HeroId::new(1), HeroValues::default()));
    let mut threats = sample_record();
    threats.threats.insert(0, (HeroId::new(10), 1));
    let mut towns = sample_record();
    towns.towns.push((TownId::new(0), 1));
    for record in [twice, threats, towns] {
        let unordered = holding(Turn {
            record,
            ..turn.clone()
        });
        assert_eq!(Memory::decode(&unordered.encode()), malformed);
    }
    let none_sent = holding(Turn {
        next: None,
        visit: None,
        ..turn.clone()
    });
    assert_eq!(Memory::decode(&none_sent.encode()), Ok(none_sent));
    // Without a turn, plans only.
    let mut alone = bytes[..4].to_vec();
    alone.push(0);
    alone.extend_from_slice(&plans);
    let decoded = Memory::decode(&alone).unwrap();
    assert_eq!(decoded.encode(), alone);
    let mut other = bytes;
    other[0] = 1;
    assert_eq!(Memory::decode(&other), Err(MemoryError::Version(1)));
    assert_eq!(MEMORY_ENCODING_VERSION, 27);
    // A fold of the start: its searches and its place.
    let folding = holding(Turn {
        pass: Pass::Start,
        fold: Some(Fold::new(vec![
            (HeroId::new(2), vec![TownId::new(1), TownId::new(0)]),
            (HeroId::new(1), vec![TownId::new(3)]),
        ])),
        ..turn
    });
    let bytes = folding.encode();
    assert_eq!(Memory::decode(&bytes), Ok(folding.clone()));
    for end in 0..bytes.len() {
        assert_eq!(Memory::decode(&bytes[..end]), malformed, "{end}");
    }
}

// covers: CPU-TRN-005
#[test]
fn a_new_turn_clears_the_must_goes_and_drops_the_plans_of_heroes_not_owned() {
    let [(one, plan), (other, kept)] = sample_plans();
    let day = |day| Turn {
        day,
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: Record::default(),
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
    let mut memory = planned(day(1), &sample_plans());
    // The same day's turn goes on: the plans stay.
    let (_, plans) = memory.turn_of(1, |_| panic!("no turn"), |_| false);
    assert_eq!((plans.get(one), plans.get(other)), (Some(plan), Some(kept)));
    // A new day's: the hero not owned loses its plan, the other its must-go.
    let (_, plans) = memory.turn_of(2, |_| day(2), |hero| hero == one);
    let cleared = Plan {
        must_go: false,
        ..plan
    };
    assert_eq!((plans.get(one), plans.get(other)), (Some(cleared), None));
    // A plan replaced, then dropped; dropping none changes nothing.
    plans.set(one, Some(kept));
    assert_eq!(plans.get(one), Some(kept));
    plans.set(one, None);
    plans.set(other, None);
    assert_eq!(plans.get(one), None);
}

proptest! {
    // covers: CPU-TRN-005
    #[test]
    fn a_memory_decodes_from_its_encoding_and_bytes_decode_only_to_theirs(
        turn in proptest::option::of(turn_strategy()),
        plans in proptest::collection::btree_map(
            any::<u16>(),
            (any::<(u16, u16, u8, u16)>(), any::<bool>()),
            0..4,
        ),
        bytes in proptest::collection::vec(any::<u8>(), 0..120),
    ) {
        let plans: Vec<(HeroId, Plan)> = plans
            .into_iter()
            .map(|(hero, ((x, y, level, beyond), must_go))| {
                let destination = Pos::new(x, y, level);
                (HeroId::new(hero), Plan { destination, beyond, must_go })
            })
            .collect();
        let grail = turn.as_ref().map(|turn| (turn.record.grail.target, turn.record.grail.visited));
        let memory = turn.map_or_else(Memory::new, |turn| planned(turn, &plans));
        prop_assert_eq!(memory.grail(), grail);
        prop_assert_eq!(Memory::decode(&memory.encode()), Ok(memory.clone()));
        let mut prefixed = MEMORY_ENCODING_VERSION.to_le_bytes().to_vec();
        prefixed.extend_from_slice(&bytes);
        if let Ok(decoded) = Memory::decode(&prefixed) {
            prop_assert_eq!(decoded.encode(), prefixed);
        }
    }
}

// covers: CPU-SKL-004
#[test]
fn a_garrison_heros_level_up_is_its_owners_choice_on_its_last_record() {
    // Red's second hero, 950 experience, in T0's garrison; blue's hero beaten at T0 by it.
    let (rules, mut held) = town_game(|setup| {
        red_hero(setup, ENTRANCE, 5);
        setup.heroes[2].details.experience = Some(950);
    });
    let defender = held
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.pos == ENTRANCE)
        .unwrap()
        .id;
    run(&mut held, &rules, RED, heroes(TownHeroChange::Enter));
    assert_eq!(held.adventure().town_hero(T0).map(|h| h.id), Some(defender));
    let blue = held
        .adventure()
        .heroes()
        .iter()
        .find(|h| h.owner == BLUE)
        .unwrap()
        .id;
    let mut stacks = [vec![], vec![]];
    stacks[0] = vec![StackRecord {
        origin: StackOrigin::Army(0),
        creature: CreatureTypeId::from_raw(1),
        start: 2,
        end: 0,
    }];
    let outcome = BattleOutcome {
        result: BattleResult::Victory(BattleSide::Defender),
        survivors: [
            Army { stacks: vec![] },
            Army {
                stacks: vec![ArmyStack {
                    slot: 0,
                    creature: CreatureTypeId::from_raw(0),
                    count: 5,
                }],
            },
        ],
        war_machines: [vec![], vec![]],
        stacks,
        surrender_cost: None,
        heroes: [None, None],
        rounds: 1,
    };
    let sides = (
        [Some(BLUE), Some(RED)],
        [Some(blue), Some(defender)],
        ENTRANCE,
    );
    held.end_battle(&rules, sides, Some(T0), &outcome, &mut Vec::new());
    let (_, level_up) = held.open_level_up(RED).unwrap();
    // The policy's choice on its memory's last record (here another day's), the hero in the
    // garrison; the default's on a record no computer's turn wrote.
    let memory = holding(Turn {
        day: held.day() + 5,
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
        record: sample_record(),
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
    });
    let on_map = held.adventure().garrisoned(defender).unwrap().1;
    let fighter = fight::Fighter {
        on_map,
        details: held.hero(defender).unwrap(),
    };
    let record = memory.last_record().unwrap();
    let choice = skills::level_up_choice(&held, &rules, fighter, &level_up, record);
    let expected = GameCommand::Answer(Answer::LevelUp(crate::SkillOffer::of(choice)));
    assert_eq!(
        answer::level_up(&held, &rules, RED, &memory),
        Some(expected)
    );
    let mut memory = memory;
    assert!(choose(&held, &rules, RED, &mut memory, &mut stream()).is_some());
    let empty = Record::default();
    let original = skills::level_up_choice(&held, &rules, fighter, &level_up, &empty);
    let default = Answer::LevelUp(crate::SkillOffer::of(original));
    assert_eq!(default_answer(&held, &rules, RED), Some(default));
    // Without a turn in the memory: none here (the default's), which the policy then gives.
    assert_eq!(answer::level_up(&held, &rules, RED, &Memory::new()), None);
    assert_eq!(
        choose(&held, &rules, RED, &mut Memory::new(), &mut stream()),
        Some(GameCommand::Answer(default))
    );
}
