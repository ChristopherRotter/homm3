//! The goal question's tests (E13 T2; ADR-0034), on the object value's fixture (a 12 × 12 map of
//! grass, red's hero 0 with 9 imps on (0, 0); a step 100, a diagonal 141), the Grail target's and
//! the town fixture: the list and its numbers, the three kinds of answer, the walk that keeps its
//! goal, the refusals, the question's encoding. Whole games by the answers, and the first row's
//! identity with the fair player's game on them, are `h3-sim`'s (`computer/tests.rs`).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{MonsterSetup, Patrol, SearchFog, SearchMode};
use h3_content::{CreatureTypeId, TerrainId};
use h3_contracts::PlayerId;
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::grail::tests::{self as grail, GRAIL};
use crate::computer::memory::Memory;
use crate::computer::objects::tests::{self as fixture, Case, object, play, walk};
use crate::computer::{MemoryError, choose_fair, choose_or_ask, towns};
use crate::{GameCommand, GameSetup, HeroArmy};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);

const fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

fn stream() -> Rng {
    Rng::for_stream(11, StreamId::AGENT)
}

/// The game of `objects` (each type `k` on its tile) and `edit`, no player ever out.
fn game(
    rules: &GameRuleset,
    objects: &[(&str, Pos)],
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let objects = objects.iter().map(|&(k, at)| object(rules, k, at));
    fixture::game(rules, objects.collect(), edit).endless()
}

/// Red's question now in `state`, its turn begun with the empty memory given back.
fn asked(state: &GameState, rules: &GameRuleset) -> (GoalQuestion, Memory, Rng) {
    let (mut memory, mut rng) = (Memory::new(), stream());
    let reply = choose_or_ask(state, rules, RED, &mut memory, &mut rng, None);
    assert_eq!(reply, Ok(Some(Reply::Question)));
    let question = memory.question().unwrap().clone();
    (question, memory, rng)
}

/// Red's commands from `answer` to its question in `memory` until the next question or its
/// `EndTurn`, each applied; whether a question ended them.
fn answer(
    (state, rules): (&mut GameState, &GameRuleset),
    (memory, rng): (&mut Memory, &mut Rng),
    row: usize,
) -> (Vec<GameCommand>, bool) {
    let mut commands = Vec::new();
    let mut row = Some(row);
    loop {
        match choose_or_ask(state, rules, RED, memory, rng, row.take()) {
            Ok(Some(Reply::Command(command))) => {
                play(state, rules, command.clone());
                commands.push(command.clone());
                if command == GameCommand::EndTurn {
                    return (commands, false);
                }
            }
            other => {
                assert_eq!(other, Ok(Some(Reply::Question)));
                return (commands, true);
            }
        }
        assert!(commands.len() < 64, "{commands:?}");
    }
}

/// The row of the place `pos` in `question`.
fn row_of(question: &GoalQuestion, pos: Pos) -> usize {
    let at = question.places.iter().position(|goal| goal.pos == pos);
    PLACES + at.unwrap_or_else(|| panic!("{pos:?} in {question:?}"))
}

/// `question`'s place `pos`.
fn place_of(question: &GoalQuestion, pos: Pos) -> Goal {
    question.places[row_of(question, pos) - PLACES]
}

/// A weak monster on `pos`.
fn weak(rules: &GameRuleset, pos: Pos) -> h3_adventure::ObjectSetup {
    let mut monster = object(rules, "t:monster", pos);
    monster.monster = Some(MonsterSetup {
        creature: Some(CreatureTypeId::from_raw(0)),
        count: 4,
        disposition: 0,
        never_flees: false,
        no_growth: false,
        treasure: vec![],
        artifact: None,
    });
    monster
}

// covers: CPU-TRN-007
#[test]
fn a_question_lists_the_own_choice_and_every_place_by_its_cost_whatever_its_worth() {
    let rules = fixture::rules();
    let objects = [
        ("t:campfire", p(3, 0)),
        ("t:chart", p(0, 1)),
        ("t:campfire", p(1, 0)),
    ];
    let state = game(&rules, &objects, |s| s.heroes.truncate(1));
    let (question, mut memory, mut rng) = asked(&state, &rules);
    assert_eq!((question.hero, question.last), (HERO, None));
    assert_eq!(
        (question.rows(), question.dropped),
        (2 + question.places.len(), 0)
    );
    // The entrances, the chart worth nothing among them; and the tiles that uncover fog, worth
    // 100 000 to a player without a town.
    let entrances = objects.map(|(_, pos)| pos);
    let (listed, fog): (Vec<Goal>, Vec<Goal>) =
        (question.places.iter()).partition(|goal| entrances.contains(&goal.pos));
    let fire = listed[0].value;
    assert!(fire > 0, "{fire}");
    let numbers: Vec<_> = (listed.iter())
        .map(|goal| {
            (
                goal.pos,
                goal.value,
                goal.cost,
                goal.days,
                goal.danger,
                goal.fight,
            )
        })
        .collect();
    // The chart, not entered from above, from (1, 1).
    assert_eq!(
        numbers,
        [
            (p(1, 0), fire, 100, 0, 0, 0),
            (p(0, 1), 0, 241, 0, 0, 0),
            (p(3, 0), fire, 300, 0, 0, 0),
        ]
    );
    assert!(
        !fog.is_empty() && fog.iter().all(|goal| goal.value == 100_000),
        "{fog:?}"
    );
    let order: Vec<_> = question
        .places
        .iter()
        .map(|goal| (goal.cost, goal.pos))
        .collect();
    assert!(order.is_sorted_by(|a, b| a < b), "{order:?}");
    // The own choice is one of them, with its numbers; the hero's own tile is none.
    let own = question.own.unwrap();
    assert_eq!(place_of(&question, own.pos), own);
    assert!(question.places.iter().all(|goal| goal.pos != p(0, 0)));
    // The question stays, and an answer of no row changes nothing.
    let open = (memory.clone(), rng.clone());
    let mut again = |row| choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, row);
    assert_eq!(again(None), Ok(Some(Reply::Question)));
    let rows = question.rows();
    assert_eq!(again(Some(rows)), Err(AnswerError::NoSuchRow(rows)));
    assert_eq!(open, (memory, rng));
}

// covers: CPU-TRN-007
#[test]
fn a_place_past_the_day_s_points_tells_its_days_and_a_guarded_one_its_fight() {
    let rules = fixture::rules();
    let state = fixture::game(
        &rules,
        vec![
            object(&rules, "t:campfire", p(5, 0)),
            weak(&rules, p(6, 0)),
            object(&rules, "t:campfire", p(2, 0)),
        ],
        |s| s.heroes.truncate(1),
    );
    let case = Case::new(&state, &rules);
    let (monster, _) = case.value(p(6, 0), 0);
    assert!(monster > 0, "{monster}");
    let hero = state.adventure().hero(HERO).unwrap();
    for (points, days) in [(500, 0), (499, 1), (1, 1), (0, 2)] {
        let on_map = HeroOnMap {
            movement: points,
            max_movement: 499,
            ..hero.clone()
        };
        let turn = turn_of(&state, &rules);
        let asked = ask(
            (&state, &rules),
            SearchFog::Human,
            &turn,
            &on_map,
            (None, None),
        );
        let question = asked.unwrap();
        assert_eq!(question.own, None);
        // The monster its path did not meet, as the score adds it (CPU-PLN-005); none at the
        // campfire it does not guard.
        let camp = place_of(&question, p(5, 0));
        assert_eq!((camp.cost, camp.days), (500, days), "{points}");
        assert!(camp.fight > 0, "{camp:?}");
        assert_eq!(place_of(&question, p(2, 0)).fight, 0);
    }
}

/// A turn of `state`'s day as red's first call starts it, its record computed.
fn turn_of(state: &GameState, rules: &GameRuleset) -> Turn {
    let (_, mut memory, _) = asked(state, rules);
    let turn = memory.today(state.day()).unwrap();
    turn.goal = None;
    turn.clone()
}

// covers: CPU-TRN-007
#[test]
fn a_hero_with_nothing_to_choose_is_not_asked() {
    let rules = fixture::rules();
    // Red's hero shut in by rock on the one tile it stands on: no place to go, no choice.
    let state = game(&rules, &[], |s| {
        s.heroes.truncate(1);
        for at in [1, 12, 13] {
            s.map.tiles[at].terrain = TerrainId::from_raw(1);
        }
    });
    let (mut memory, mut rng) = (Memory::new(), stream());
    let reply = choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, None);
    assert_eq!(reply, Ok(Some(Reply::Command(GameCommand::EndTurn))));
    // No question, no answer; the memory and the stream as they were.
    let before = (memory.clone(), rng.clone());
    let refused = choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, Some(OWN));
    assert_eq!(refused, Err(AnswerError::NotAsked));
    assert_eq!(before, (memory, rng));
    // Nor is one of another player's turn.
    let blue = PlayerId::new(1);
    let mut memory = Memory::new();
    let reply = choose_or_ask(&state, &rules, blue, &mut memory, &mut stream(), None);
    assert_eq!(reply, Ok(None));
}

// covers: CPU-TRN-007
#[test]
fn the_first_row_goes_on_as_the_fair_player_and_so_does_the_fair_player_itself() {
    let rules = fixture::rules();
    let state = game(&rules, &[("t:pile", p(3, 0))], |s| s.heroes.truncate(1));
    let (question, mut memory, mut rng) = asked(&state, &rules);
    let (mut fair, mut drawn) = (Memory::new(), stream());
    let command = choose_fair(&state, &rules, RED, &mut fair, &mut drawn).unwrap();
    // On the memory that holds the question the fair player takes its own choice.
    let (mut other, mut others) = (memory.clone(), rng.clone());
    let same = choose_fair(&state, &rules, RED, &mut other, &mut others);
    assert_eq!(
        (same, &other, &others),
        (Some(command.clone()), &fair, &drawn)
    );
    let reply = choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, Some(OWN));
    assert_eq!(reply, Ok(Some(Reply::Command(command))));
    assert_eq!((&memory, &rng), (&fair, &drawn));
    assert_eq!(memory.question(), None);
    assert!(question.own.is_some());
}

// covers: CPU-TRN-007
#[test]
fn a_hero_kept_where_it_stands_is_done_for_the_day_and_a_place_is_walked_to_without_a_replan() {
    let rules = fixture::rules();
    // A chart worth nothing far off, a campfire beside the way: the port would take the fire.
    let objects = [("t:chart", p(4, 0)), ("t:campfire", p(2, 1))];
    let mut state = game(&rules, &objects, |s| s.heroes.truncate(1));
    let (question, memory, rng) = asked(&state, &rules);
    // The stay: no move, the plan dropped, asked no more today.
    let (mut kept, mut drawn) = (memory.clone(), rng.clone());
    let mut stays = state.clone();
    let told = answer((&mut stays, &rules), (&mut kept, &mut drawn), STAY);
    assert_eq!(told, (vec![GameCommand::EndTurn], false));
    let turn = kept.today(1).unwrap();
    assert_eq!((turn.is_asleep(HERO), &turn.walk), (true, &None));
    // The chart: its walk drew nothing, whatever lies beside it, and its plan is the goal's.
    let (mut memory, mut rng) = (memory, rng);
    let before = rng.clone();
    let row = row_of(&question, p(4, 0));
    let reply = choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, Some(row));
    assert_eq!(reply, Ok(Some(Reply::Command(walk(&[p(1, 0)])))));
    let turn = memory.today(1).unwrap();
    let going = turn.walk.as_ref().unwrap();
    assert_eq!(going.destination.pos, Some(p(4, 0)));
    assert_eq!(going.chosen, Some(vec![]));
    assert_eq!(Memory::decode(&memory.encode()).as_ref(), Ok(&memory));
    play(&mut state, &rules, walk(&[p(1, 0)]));
    let mut commands = Vec::new();
    while rng == before {
        let reply = choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, None);
        let Ok(Some(Reply::Command(command))) = reply else {
            break;
        };
        play(&mut state, &rules, command.clone());
        commands.push(command);
    }
    let steps = [2, 3, 4].map(|x| walk(&[p(x, 0)]));
    assert_eq!(commands, steps);
    // The chart reached, the hero with points left is asked again: its kept place reached.
    let question = memory.question().unwrap();
    assert_eq!((question.hero, question.last), (HERO, None));
    // The next day the goal it did not reach is told.
    let row = row_of(question, p(2, 1));
    let goal = question.places[row - PLACES];
    let turn = memory.today(1).unwrap();
    let hero = HeroOnMap {
        movement: 100,
        ..state.adventure().hero(HERO).unwrap().clone()
    };
    let mut plans = Plans::default();
    let fog = SearchFog::Human;
    let walk = to_place(
        (&state, &rules),
        fog,
        (turn, &mut plans),
        (&hero, None),
        &goal,
    );
    // Beyond the points left, the one less its visit took (CPU-WLK-011).
    let plan = Plan {
        destination: p(2, 1),
        beyond: u16::try_from(goal.cost - 99).unwrap(),
        must_go: false,
    };
    assert_eq!(
        (plans.get(HERO), walk.destination.pos),
        (Some(plan), Some(p(2, 1)))
    );
}

// covers: CPU-TRN-007
#[test]
fn a_walk_to_a_place_ends_where_another_player_s_hero_comes_into_sight() {
    let rules = fixture::rules();
    let sighted = |at: Pos| {
        let mut state = game(&rules, &[("t:chart", p(5, 0))], |s| {
            s.heroes[0].army = HeroArmy::Custom(fixture::army(&fixture::BIG));
            s.heroes[1].pos = at;
        });
        let (question, mut memory, mut rng) = asked(&state, &rules);
        let seen: Vec<HeroId> = {
            let world = state.world(&rules, RED, 1);
            walk::others(&world, RED).collect()
        };
        let row = row_of(&question, p(5, 0));
        // The walk in progress keeps those heroes, in its encoding too.
        let (mut going, mut drawn) = (memory.clone(), rng.clone());
        let first = choose_or_ask(&state, &rules, RED, &mut going, &mut drawn, Some(row));
        assert!(matches!(first, Ok(Some(Reply::Command(_)))), "{first:?}");
        let walk = going.today(1).unwrap().walk.as_ref().unwrap();
        assert_eq!(walk.chosen.as_ref(), Some(&seen));
        let bytes = going.encode();
        assert_eq!(Memory::decode(&bytes), Ok(going));
        for end in 0..bytes.len() {
            assert_eq!(Memory::decode(&bytes[..end]), Err(MemoryError::Malformed));
        }
        let (_, again) = answer((&mut state, &rules), (&mut memory, &mut rng), row);
        let at = state.adventure().hero(HERO).unwrap().pos;
        (seen, again, at)
    };
    // One that comes into sight on the way, five tiles off, stops it there, and red is asked again.
    assert_eq!(sighted(p(8, 0)), (vec![], true, p(3, 0)));
    // One in sight from the start does not.
    let blue = vec![HeroId::new(1)];
    assert_eq!(sighted(p(3, 3)), (blue, true, p(5, 0)));
}

// covers: CPU-TRN-007, CPU-PLN-009
#[test]
fn the_grail_target_is_a_place_and_its_dig_one_on_the_hero_s_own_tile() {
    let rules = grail::rules();
    let mut state = grail::game(&rules, 1, |_| {});
    grail::visit(&rules, &mut state);
    let state = state.endless();
    let mut turn = turn_of(&state, &rules);
    turn.record.grail.target = Some(GRAIL);
    let hero = state.adventure().hero(HERO).unwrap();
    let listed = |hero: &HeroOnMap, turn: &Turn| {
        let fog = SearchFog::Human;
        ask((&state, &rules), fog, turn, hero, (None, None)).unwrap()
    };
    // A day's work beyond the points left, whatever its way costs; valued as the port values it.
    let goal = place_of(&listed(hero, &turn), GRAIL);
    let day = hero.max_movement + hero.movement;
    assert_eq!((goal.cost, goal.days), (day, 1));
    assert!(goal.value >= 10, "{goal:?}");
    // On the hero's own tile: chosen, it digs with a whole day's points.
    turn.record.grail.target = Some(hero.pos);
    let question = listed(hero, &turn);
    let row = row_of(&question, hero.pos);
    let goal = question.places[row - PLACES];
    let mut plans = Plans::default();
    let fog = SearchFog::Human;
    let walk = to_place(
        (&state, &rules),
        fog,
        (&turn, &mut plans),
        (hero, None),
        &goal,
    );
    assert_eq!((walk.phase, walk.path.len()), (walk::Phase::Dig, 0));
}

// covers: CPU-TRN-007
#[test]
fn a_question_lists_the_nearest_places_and_counts_the_others_inside_the_hero_s_patrol() {
    let rules = towns::tests::rules_sized(40, 24);
    // Learning Stones on every second column of a map of 24 × 24, the rows between open.
    let mut setup = None;
    let state = towns::tests::game(&rules, 0, |s| {
        let grass = s.map.tiles[0];
        (s.map.width, s.map.height) = (24, 24);
        s.map.tiles = vec![grass; 576];
        s.heroes[0].pos = p(12, 12);
        // No town: the fog of the computer's search stops it nowhere (AI-Q41).
        s.map.objects[0].owner = None;
        let stone = s.map.objects.last().unwrap().clone();
        for at in (0..576_u16).filter(|at| at % 24 > 3 && at / 24 % 2 == 1) {
            let mut stone = stone.clone();
            stone.anchor = p(at % 24, at / 24);
            s.map.objects.push(stone);
        }
        setup = Some(s.clone());
    })
    .endless();
    let turn = turn_of(&state, &rules);
    let hero = state.adventure().hero(HERO).unwrap();
    let of = |fog| ask((&state, &rules), fog, &turn, hero, (None, None)).unwrap();
    let question = of(SearchFog::Computer);
    assert_eq!((question.places.len(), question.rows()), (MOST_PLACES, 128));
    assert!(question.dropped > 0);
    // As many as a search of the whole map reaches.
    let marks = (&[][..], SearchMode::Plan, SearchFog::Computer);
    let all = planning(&state, &rules, &turn, hero, marks, |planner| {
        let search = planner.goal_search(planner.asking(None)).unwrap();
        let entrances = search.reached().filter(|node| {
            node.pos != hero.pos && crate::computer::objects::at(&state, &rules, node.pos).is_some()
        });
        entrances.count()
    });
    assert_eq!(all, Some(MOST_PLACES + question.dropped as usize));
    // A hero on a patrol goes nowhere outside it.
    let mut setup = setup.unwrap();
    setup.heroes[0].patrol = Some(Patrol {
        centre: p(12, 12),
        radius: 4,
    });
    let state = GameState::new(&rules, &setup, 7).unwrap().endless();
    let turn = turn_of(&state, &rules);
    let hero = state.adventure().hero(HERO).unwrap();
    let asked = ask(
        (&state, &rules),
        SearchFog::Computer,
        &turn,
        hero,
        (None, None),
    );
    let question = asked.unwrap();
    assert_eq!(question.dropped, 0);
    let near = |goal: &Goal| goal.pos.x.abs_diff(12) + goal.pos.y.abs_diff(12) <= 4;
    assert!(question.places.iter().all(near), "{question:?}");
}

// covers: CPU-TRN-007
#[test]
fn a_question_whose_hero_is_gone_is_dropped() {
    let rules = fixture::rules();
    let state = game(&rules, &[("t:pile", p(3, 0))], |s| s.heroes.truncate(1));
    let (_, mut memory, mut rng) = asked(&state, &rules);
    let open = memory.today(1).unwrap().goal.as_mut().unwrap();
    open.question.hero = HeroId::new(9);
    // The answer goes with it; the turn goes on and asks for the hero there is.
    let reply = choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, Some(STAY));
    assert_eq!(reply, Ok(Some(Reply::Question)));
    assert_eq!(memory.question().unwrap().hero, HERO);
    // Another day's question is no question.
    memory.today(1).unwrap().day = 0;
    let refused = choose_or_ask(&state, &rules, RED, &mut memory, &mut rng, Some(STAY));
    assert_eq!(refused, Err(AnswerError::NotAsked));
}

// covers: CPU-TRN-005
#[test]
fn the_memory_holds_an_open_question_and_refuses_any_other_bytes() {
    let goal = |x: u16| Goal {
        pos: Pos::new(x, 0x0203, 1),
        value: -2,
        cost: 0x0405_0607,
        days: 8,
        danger: -9,
        fight: 10,
    };
    let row = |x: u8| {
        [
            x, 0, 3, 2, 1, 0xFE, 0xFF, 0xFF, 0xFF, 7, 6, 5, 4, 8, 0, 0, 0, 0xF7, 0xFF, 0xFF, 0xFF,
            10, 0, 0, 0,
        ]
    };
    let stays = Open {
        question: GoalQuestion {
            hero: HeroId::new(0x0506),
            last: Some(p(1, 2)),
            own: None,
            places: vec![goal(3), goal(4)],
            dropped: 11,
        },
        walk: None,
    };
    let mut out = Vec::new();
    stays.encode(&mut out);
    let head = [6, 5, 1, 1, 0, 2, 0, 0, 0, 2, 0, 0, 0];
    let bytes = [&head[..], &row(3), &row(4), &[11, 0, 0, 0]].concat();
    assert_eq!(out, bytes);
    let read = |bytes: &[u8]| {
        let mut reader = Reader(bytes);
        Open::decode(&mut reader).filter(|_| reader.0.is_empty())
    };
    assert_eq!(read(&bytes), Some(stays.clone()));
    // Every shorter prefix, a tag of 2, more places than a question lists, no row but the stay's.
    for end in 0..bytes.len() {
        assert_eq!(read(&bytes[..end]), None, "{end}");
    }
    for (at, value) in [(2, 2), (8, 2), (9, 127)] {
        let mut edited = bytes.clone();
        edited[at] = value;
        assert_eq!(read(&edited), None, "{at}");
    }
    assert_eq!(read(&[6, 5, 0, 0, 0, 0, 0, 0, 11, 0, 0, 0]), None);
    // With the own choice, its row and its walk; none but it.
    let rules = fixture::rules();
    let state = game(&rules, &[("t:pile", p(3, 0))], |s| s.heroes.truncate(1));
    let (_, mut memory, _) = asked(&state, &rules);
    let mut own = memory.today(1).unwrap().goal.clone().unwrap();
    assert!(own.walk.is_some());
    own.question.places.clear();
    let mut out = Vec::new();
    own.encode(&mut out);
    assert_eq!(read(&out), Some(own));
    for end in 0..out.len() {
        assert_eq!(read(&out[..end]), None, "{end}");
    }
    // In the memory, last of the turn.
    let bytes = memory.encode();
    assert_eq!(Memory::decode(&bytes), Ok(memory.clone()));
    for end in 0..bytes.len() {
        assert_eq!(Memory::decode(&bytes[..end]), Err(MemoryError::Malformed));
    }
}
