//! The walk's tests (E31 T2j; CPU-WLK-001 to -011), on the object value's fixture (a 12 × 12
//! map of grass, red's hero 0 on (0, 0)) and the jumps' fixture (the spells and the worn flight).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::search::marks::{
    BOAT, DOOR, FLY, FROM_PLACE, PLACE, REACHED, STOP, VISIT_HERE, WATER_WALK,
};
use h3_adventure::{AdventureCommand, ObjectSetup, Pos, SearchMode, TileMask};
use h3_content::{ResourceId, TerrainId};
use h3_contracts::{HeroId, PlayerId};
use h3_kernel::{Rng, StreamId};

use super::*;
use crate::computer::memory::{Memory, Pass, Plan, Plans, Turn, ZEROED};
use crate::computer::objects::tests::{self as fixture, object};
use crate::computer::plan::tests::{jump_rules, jump_rules_with, spell, worn};
use crate::computer::plan::{Candidate, Danger, Outcome};
use crate::computer::start::Record;
use crate::{GameCommand, GameRuleset, GameSetup, GameState, HeroArtifactsSetup};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);
/// A place reached from a place.
const STEP: u32 = REACHED | PLACE | FROM_PLACE;

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

fn stream() -> Rng {
    Rng::for_stream(11, StreamId::AGENT)
}

fn node(pos: Pos, marks: u32, cost: u16) -> Node {
    Node { pos, marks, cost }
}

/// A destination at `pos` of value 1 and cost `cost`, a must-go or not.
fn goal(pos: Pos, cost: i32, must_go: bool) -> Candidate {
    Candidate {
        pos: Some(pos),
        value: 1,
        cost,
        near: false,
        must_go,
    }
}

/// Red's hero's walk along `path` to its last node (a must-go: no replan), at its first node.
fn walk(path: Vec<Node>) -> Walk {
    let last = path.last().map_or(p(0, 0), |node| node.pos);
    Walk {
        hero: HERO,
        path,
        next: 0,
        before: 0,
        first: true,
        budget: 350,
        destination: goal(last, 1000, true),
        score: 0,
        reveal: None,
        marks: Vec::new(),
        phase: Phase::Node,
    }
}

/// A first-pass turn of day 1 with no record, flag, selection, overlay or walk.
fn turn() -> Turn {
    Turn {
        day: 1,
        pass: Pass::First,
        flag: false,
        next: None,
        asleep: Vec::new(),
        record: Record::default(),
        selected: None,
        spent: Vec::new(),
        walk: None,
    }
}

/// One call of `walk` in red's `turn` with its `plans`.
fn call(
    (state, rules): (&GameState, &GameRuleset),
    (turn, plans): (&mut Turn, &mut Plans),
    walk: Walk,
) -> Resumed {
    let mut rng = stream();
    let mut ctx = Ctx {
        state,
        rules,
        player: RED,
        turn,
        plans,
        rng: &mut rng,
    };
    walk.resume(&mut ctx)
}

/// The walk `turn` keeps.
fn kept(turn: &Turn) -> &Walk {
    turn.walk.as_ref().unwrap()
}

/// Red's hero's move along `path`.
fn moving(path: &[Pos]) -> Resumed {
    Resumed::Command(fixture::walk(path))
}

/// Sets the map of `setup` from `rows` (`.` grass, `#` rock, `~` water).
fn ground(setup: &mut GameSetup, rows: &[&str]) {
    setup.map.height = u16::try_from(rows.len()).unwrap();
    setup.map.width = u16::try_from(rows[0].len()).unwrap();
    let tile = setup.map.tiles[0];
    setup.map.tiles = rows
        .iter()
        .flat_map(|row| row.chars())
        .map(|c| h3_adventure::TileSetup {
            terrain: TerrainId::from_raw(match c {
                '#' => 1,
                '~' => 2,
                _ => 0,
            }),
            ..tile
        })
        .collect();
}

/// The jumps' fixture's game on `rows`, red's hero on `at`, `objects`, `edit` made.
fn jumps_game(
    rules: &GameRuleset,
    (rows, at): (&[&str], Pos),
    objects: Vec<ObjectSetup>,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let mut setup = crate::tests::setup();
    ground(&mut setup, rows);
    setup.heroes[0].pos = at;
    setup.heroes[1].pos = p(u16::try_from(rows[0].len()).unwrap() - 1, 0);
    setup.map.objects = objects;
    edit(&mut setup);
    GameState::new(rules, &setup, 7).unwrap()
}

/// A blocker (an object without a type) on `pos`.
fn blocker(pos: Pos) -> ObjectSetup {
    ObjectSetup {
        object_type: None,
        visitable: TileMask::default(),
        ..object_of(None, pos)
    }
}

/// An object of the type `ty` on `pos`, visited from it.
fn object_of(ty: Option<h3_adventure::ObjectTypeId>, pos: Pos) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        anchor: pos,
        blocked: TileMask::from_bits(1),
        visitable: TileMask::from_bits(1),
        object_type: ty,
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: h3_adventure::Holds::Nothing,
        owner: None,
    }
}

/// The object of `rules`' type `k` on `pos`.
fn typed(rules: &GameRuleset, k: &str, pos: Pos) -> ObjectSetup {
    object_of(rules.adventure().object_type_by_key(k), pos)
}

/// A monster of one imp on `pos`.
fn monster(rules: &GameRuleset, pos: Pos) -> ObjectSetup {
    let mut monster = object(rules, "t:monster", pos);
    monster.monster = Some(h3_adventure::MonsterSetup {
        creature: Some(h3_content::CreatureTypeId::from_raw(0)),
        count: 1,
        disposition: 0,
        never_flees: false,
        no_growth: false,
        treasure: vec![],
        artifact: None,
    });
    monster
}

/// Red's hero wears `k`.
fn wears<'a>(rules: &'a GameRuleset, k: &'a str) -> impl FnOnce(&mut GameSetup) + 'a {
    move |setup: &mut GameSetup| {
        let item = worn(rules, k).unwrap();
        setup.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
            worn: h3_heroes::wearing(rules.core(), &[item]),
            backpack: Vec::new(),
        });
    }
}

// covers: CPU-WLK-001, CPU-WLK-003
#[test]
fn a_walk_moves_stretch_by_stretch_lowering_its_cost_until_its_last_step() {
    let rules = fixture::rules();
    let mut state = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let (mut turn, mut plans) = (turn(), Plans::default());
    let path = vec![
        node(p(1, 0), STEP, 100),
        node(p(2, 0), STEP, 200),
        node(p(3, 0), STEP, 300),
    ];
    let reads = (&state, &rules);
    assert_eq!(
        call(reads, (&mut turn, &mut plans), walk(path)),
        moving(&[p(1, 0)])
    );
    let phase = Phase::Moved {
        end: 0,
        last: false,
        ending: Ending::Plain,
    };
    assert_eq!(kept(&turn).phase, phase);
    for step in 1..=3_u16 {
        fixture::play(&mut state, &rules, fixture::walk(&[p(step, 0)]));
        let walk = turn.walk.take().unwrap();
        let next = call((&state, &rules), (&mut turn, &mut plans), walk);
        if step == 3 {
            // The path's last step was the walk's last: its end.
            assert_eq!((next, turn.walk.is_none()), (Resumed::Over(HERO), true));
            break;
        }
        assert_eq!(next, moving(&[p(step + 1, 0)]));
        // Each step lowers the destination's cost by its own and moves the cost stood on.
        let walk = kept(&turn);
        assert_eq!(
            (walk.destination.cost, walk.before, walk.first, walk.next),
            (
                1000 - i32::from(step) * 100,
                step * 100,
                false,
                usize::from(step)
            )
        );
    }
    assert_eq!(turn.spent, []);
}

// covers: CPU-WLK-003, CPU-WLK-011
#[test]
fn a_stretch_the_hero_cannot_pay_or_onto_a_hidden_tile_ends_the_walk_with_no_points() {
    let rules = fixture::rules();
    let state = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let points = state.adventure().hero(HERO).unwrap().movement;
    let mut plans = Plans::default();
    // 50 points left by the overlay, a step of 100 (the search started a new day there).
    let mut short = Turn {
        spent: vec![(HERO, points - 50)],
        ..turn()
    };
    let path = vec![node(p(1, 0), STEP, 100)];
    let over = call(
        (&state, &rules),
        (&mut short, &mut plans),
        walk(path.clone()),
    );
    assert_eq!(
        (over, short.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // A tile red has not explored (AI-STUB-24).
    let mut hidden = turn();
    assert!(!state.adventure().is_explored(RED, p(11, 10)));
    let far = vec![node(p(11, 10), STEP, 100)];
    let over = call((&state, &rules), (&mut hidden, &mut plans), walk(far));
    assert_eq!(
        (over, hidden.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // Exactly the points: paid, the walk's last step (no node after it).
    let mut exact = Turn {
        spent: vec![(HERO, points - 100)],
        ..turn()
    };
    let moved = call((&state, &rules), (&mut exact, &mut plans), walk(path));
    assert_eq!(moved, moving(&[p(1, 0)]));
    assert!(matches!(
        kept(&exact).phase,
        Phase::Moved { last: true, .. }
    ));
}

// covers: CPU-WLK-001
#[test]
fn a_lost_hero_an_empty_path_and_a_walk_past_its_path_end_at_once() {
    let rules = fixture::rules();
    let state = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let mut plans = Plans::default();
    let reads = (&state, &rules);
    // A hero no longer the player's on the map.
    let mut gone = turn();
    let lost = Walk {
        hero: HeroId::new(9),
        ..walk(vec![node(p(1, 0), STEP, 100)])
    };
    assert_eq!(
        call(reads, (&mut gone, &mut plans), lost),
        Resumed::Over(HeroId::new(9))
    );
    assert_eq!(gone, turn());
    // No search: no path, the points 0 (0x43006D); its budget none.
    let hero = state.adventure().hero(HERO).unwrap();
    let walking = Walking {
        search: None,
        destination: goal(p(3, 0), 300, false),
        score: 5,
    };
    let empty = Walk::start((&state, hero), walking, (&mut plans, 1000), vec![p(9, 9)]);
    assert_eq!(
        (empty.path.len(), empty.budget, empty.phase),
        (0, 0, Phase::Start)
    );
    let mut zeroed = turn();
    assert_eq!(
        call(reads, (&mut zeroed, &mut plans), empty),
        Resumed::Over(HERO)
    );
    assert_eq!(zeroed.spent, [(HERO, ZEROED)]);
    // A node or a step past the path's end (a decoded walk's) ends it.
    for phase in [Phase::Node, Phase::Step] {
        let mut past = turn();
        let beyond = Walk {
            next: 1,
            phase,
            ..walk(vec![node(p(1, 0), STEP, 100)])
        };
        assert_eq!(
            call(reads, (&mut past, &mut plans), beyond),
            Resumed::Over(HERO)
        );
        assert_eq!(past, turn());
    }
    // A walk given its ending command is over at the next call.
    let mut over = turn();
    let done = Walk {
        phase: Phase::Over,
        ..walk(vec![])
    };
    assert_eq!(
        call(reads, (&mut over, &mut plans), done),
        Resumed::Over(HERO)
    );
}

// covers: CPU-WLK-001, CPU-WLK-003, CPU-WLK-011
#[test]
fn a_first_node_through_the_hero_s_own_teleporter_visits_its_tile_and_ends_the_walk() {
    let rules = fixture::rules();
    // Red's hero on a mine's entrance (an entered object, `Revisit`'s).
    let mine = object(&rules, "t:mine", p(1, 0));
    let state = fixture::game(&rules, vec![mine], |s| {
        s.heroes[0].pos = p(1, 0);
        s.heroes[1].pos = p(11, 11);
    });
    let here = Plan {
        destination: p(1, 0),
        beyond: 0,
        must_go: false,
    };
    let mut plans = Plans::default();
    plans.set(HERO, Some(here));
    let mut visiting = turn();
    let exit = vec![node(p(5, 5), STEP | VISIT_HERE, 50)];
    let start = Walk {
        phase: Phase::Start,
        ..walk(exit.clone())
    };
    let revisit = GameCommand::Adventure(AdventureCommand::Revisit { hero: HERO });
    let reads = (&state, &rules);
    assert_eq!(
        call(reads, (&mut visiting, &mut plans), start.clone()),
        Resumed::Command(revisit)
    );
    // hero_visit_here: the plan to that tile dropped, the points less 1; the end next.
    assert_eq!(
        (plans.get(HERO), visiting.spent.clone()),
        (None, vec![(HERO, 1)])
    );
    assert_eq!(kept(&visiting).phase, Phase::Over);
    // Off an object the engine refuses the visit: the points 0, the end.
    let plain = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let mut refused = turn();
    let over = call((&plain, &rules), (&mut refused, &mut plans), start);
    assert_eq!(
        (over, refused.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // A first node without the mark: the node's tests.
    let mut walking = turn();
    let plain_start = Walk {
        phase: Phase::Start,
        ..walk(vec![node(p(1, 0), STEP, 100)])
    };
    assert_eq!(
        call((&plain, &rules), (&mut walking, &mut plans), plain_start),
        moving(&[p(1, 0)])
    );
}

// covers: CPU-WLK-003
#[test]
fn a_stretch_onto_a_guard_ends_the_walk_and_one_onto_an_object_visits_it() {
    let rules = fixture::rules();
    let mut state = fixture::game(&rules, vec![monster(&rules, p(3, 1))], |s| {
        s.heroes[1].pos = p(11, 11);
    });
    let (mut turn, mut plans) = (turn(), Plans::default());
    let guarded = vec![node(p(1, 0), STEP, 100), node(p(2, 0), STEP, 200)];
    let reads = (&state, &rules);
    assert_eq!(
        call(reads, (&mut turn, &mut plans), walk(guarded.clone())),
        moving(&[p(1, 0)])
    );
    assert!(matches!(
        kept(&turn).phase,
        Phase::Moved {
            ending: Ending::Plain,
            ..
        }
    ));
    fixture::play(&mut state, &rules, fixture::walk(&[p(1, 0)]));
    let walk = turn.walk.take().unwrap();
    assert_eq!(
        call((&state, &rules), (&mut turn, &mut plans), walk),
        moving(&[p(2, 0)])
    );
    let ending = Ending::Guard;
    assert!(matches!(kept(&turn).phase, Phase::Moved { ending: e, .. } if e == ending));
    let walk = turn.walk.take().unwrap();
    assert_eq!(
        call((&state, &rules), (&mut turn, &mut plans), walk),
        Resumed::Over(HERO)
    );
    assert_eq!(turn.spent, []);
}

/// Red's commands by `choose` from the memory `memory`, each applied, to its `EndTurn`
/// (at most 64); the memory after each.
fn red_turn(
    state: &mut GameState,
    rules: &GameRuleset,
    memory: &mut Memory,
) -> Vec<(GameCommand, Memory)> {
    let mut rng = stream();
    let mut played = Vec::new();
    while let Some(command) = crate::computer::choose(state, rules, RED, memory, &mut rng) {
        fixture::play(state, rules, command.clone());
        played.push((command.clone(), memory.clone()));
        assert!(played.len() < 64);
        if command == GameCommand::EndTurn {
            break;
        }
    }
    played
}

/// The turn `memory` holds for day 1.
fn frame(memory: &mut Memory) -> Turn {
    memory.turn_of(1, || panic!("no turn"), |_| true).0.clone()
}

// covers: CPU-WLK-001, CPU-WLK-003, CPU-WLK-008, CPU-WLK-010, CPU-WLK-011, CPU-TRN-004
#[test]
fn a_hero_walks_to_a_pile_planning_again_at_each_place_and_plans_again_after_its_visit() {
    let rules = fixture::rules();
    let pile = object(&rules, "t:pile", p(3, 0));
    let mut state = fixture::game(&rules, vec![pile], |s| s.heroes.truncate(1));
    let mut memory = Memory::new();
    let played = red_turn(&mut state, &rules, &mut memory);
    let commands: Vec<GameCommand> = played.iter().map(|(c, _)| c.clone()).collect();
    // A step a call, the same destination after each replan, the pile visited from (2, 0).
    assert_eq!(
        commands,
        [
            fixture::walk(&[p(1, 0)]),
            fixture::walk(&[p(2, 0)]),
            fixture::walk(&[p(3, 0)]),
            GameCommand::EndTurn
        ]
    );
    let mut walking = played[0].1.clone();
    let first = frame(&mut walking);
    let walk = first.walk.as_ref().unwrap();
    assert_eq!((walk.destination.pos, walk.path.len()), (Some(p(3, 0)), 3));
    assert_eq!(walk.budget, 350);
    assert_eq!(first.selected.as_ref().map(|(hero, _)| *hero), Some(HERO));
    // The visit: the plan to the pile dropped, a point taken, the values per unit anew; the hero,
    // picked again and still selected, finds nothing and is done.
    let mut moved = played[2].1.clone();
    assert_eq!(frame(&mut moved).selected.map(|(hero, _)| hero), Some(HERO));
    let last = frame(&mut memory);
    assert_eq!(
        (last.spent.clone(), last.asleep.clone()),
        (vec![(HERO, 1)], vec![HERO])
    );
    // The passes' ends dropped the selection (CPU-WLK-010).
    assert_eq!(last.selected, None);
    let (_, plans) = memory.turn_of(1, || panic!("no turn"), |_| true);
    assert_eq!(plans.get(HERO), None);
}

// covers: CPU-WLK-008, CPU-WLK-002
#[test]
fn a_replan_to_another_tile_walks_the_new_path_from_its_first_node() {
    let rules = fixture::rules();
    let pile = object(&rules, "t:pile", p(4, 0));
    let mut state = fixture::game(&rules, vec![pile], |s| s.heroes[1].pos = p(11, 11));
    fixture::play(&mut state, &rules, fixture::walk(&[p(1, 0)]));
    let record = crate::computer::start::record(&state, &rules, RED);
    let mut turn = Turn {
        record,
        selected: Some((HERO, Danger::default())),
        ..turn()
    };
    let mut plans = Plans::default();
    // Just moved to (1, 0) toward an empty tile worth 1: the replan takes the pile.
    let moved = Walk {
        destination: goal(p(0, 5), 500, false),
        phase: Phase::Moved {
            end: 0,
            last: false,
            ending: Ending::Plain,
        },
        ..walk(vec![node(p(1, 0), STEP, 100), node(p(1, 1), STEP, 200)])
    };
    let next = call((&state, &rules), (&mut turn, &mut plans), moved);
    assert_eq!(next, moving(&[p(2, 0)]));
    let anew = kept(&turn);
    assert_eq!(anew.destination.pos, Some(p(4, 0)));
    let tiles: Vec<Pos> = anew.path.iter().map(|node| node.pos).collect();
    assert_eq!(tiles, [p(2, 0), p(3, 0), p(4, 0)]);
    assert_eq!((anew.next, anew.before, anew.first), (0, 0, true));
    assert_eq!(plans.get(HERO).map(|plan| plan.destination), Some(p(4, 0)));
    assert_eq!(turn.spent, []);
    // Below 100 points: no replan, the old path on.
    let points = state.adventure().hero(HERO).unwrap().movement;
    let mut tired = Turn {
        spent: vec![(HERO, points - 99)],
        ..turn.clone()
    };
    let moved = Walk {
        destination: goal(p(1, 1), 500, false),
        phase: Phase::Moved {
            end: 0,
            last: false,
            ending: Ending::Plain,
        },
        ..walk(vec![node(p(1, 0), STEP, 100), node(p(1, 1), STEP, 150)])
    };
    let next = call((&state, &rules), (&mut tired, &mut plans), moved);
    assert_eq!(next, moving(&[p(1, 1)]));
    assert_eq!(kept(&tired).destination.cost, 400);
}

// covers: CPU-WLK-009
#[test]
fn a_walk_that_reveals_its_unexplored_destination_clears_the_flag_and_wakes_the_heroes() {
    let rules = fixture::rules();
    let state = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let mut plans = Plans::default();
    let gone = HeroId::new(7);
    let flagged = || Turn {
        flag: true,
        asleep: vec![HERO, gone],
        record: Record {
            eyes: 5,
            ..Record::default()
        },
        ..turn()
    };
    let over = |reveal| Walk {
        reveal,
        phase: Phase::Over,
        ..walk(vec![])
    };
    let mut revealed = flagged();
    let reads = (&state, &rules);
    call(reads, (&mut revealed, &mut plans), over(Some(p(1, 0))));
    assert_eq!(
        (revealed.flag, revealed.asleep, revealed.record.eyes),
        (false, vec![gone], 0)
    );
    // Still hidden, or the flag clear already: nothing.
    let mut hidden = flagged();
    call(reads, (&mut hidden, &mut plans), over(Some(p(11, 10))));
    assert_eq!(hidden, flagged());
    let mut clear = Turn {
        flag: false,
        ..flagged()
    };
    call(reads, (&mut clear, &mut plans), over(Some(p(1, 0))));
    assert_eq!(clear.asleep, [HERO, gone]);
    // A destination explored before the walk keeps no tile to reveal.
    let hero = state.adventure().hero(HERO).unwrap();
    let walking = |pos| Walking {
        search: None,
        destination: goal(pos, 300, false),
        score: 0,
    };
    let start = Walk::start((&state, hero), walking(p(1, 0)), (&mut plans, 0), vec![]);
    assert_eq!(start.reveal, None);
    let start = Walk::start((&state, hero), walking(p(11, 10)), (&mut plans, 0), vec![]);
    assert_eq!(start.reveal, Some(p(11, 10)));
}

/// The jumps' fixture's three rows of five, red's hero on (0, 1) with `spells` and 100 spell
/// points, a blocker on (1, 1), `edit` made.
fn lifted_game(
    rules: &GameRuleset,
    rows: &[&str],
    spells: &[&str],
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let spells: Vec<_> = spells.iter().map(|k| spell(rules, k)).collect();
    let mut state = jumps_game(rules, (rows, p(0, 1)), vec![blocker(p(1, 1))], |s| {
        s.heroes[0].details.spells = Some(spells);
        edit(s);
    });
    state.set_mana(HERO, 100);
    state
}

/// The flight over the blocker on (1, 1) to (2, 1), marked `lift` (Fly or Water Walk).
fn over(lift: u32) -> Vec<Node> {
    vec![
        node(p(1, 1), REACHED | lift | FROM_PLACE, 100),
        node(p(2, 1), REACHED | lift | PLACE, 200),
    ]
}

/// Red's hero's cast of `k` without a target.
fn cast_of(rules: &GameRuleset, k: &str) -> Resumed {
    Resumed::Command(GameCommand::Cast {
        hero: HERO,
        spell: spell(rules, k),
        target: None,
    })
}

// covers: CPU-WLK-004, CPU-WLK-003
#[test]
fn a_flight_casts_fly_first_unless_the_hero_flies_then_moves_over_the_whole_stretch() {
    let rules = jump_rules(64);
    let rows = [".....", ".....", ".....", ".....", "....."];
    let mut state = lifted_game(&rules, &rows, &["t:gate"], |_| {});
    let (mut turn, mut plans) = (turn(), Plans::default());
    let fly = call((&state, &rules), (&mut turn, &mut plans), walk(over(FLY)));
    assert_eq!(fly, cast_of(&rules, "t:gate"));
    assert_eq!(kept(&turn).phase, Phase::Walking);
    let Resumed::Command(command) = fly else {
        unreachable!()
    };
    fixture::play(&mut state, &rules, command);
    let w = turn.walk.take().unwrap();
    let flight = call((&state, &rules), (&mut turn, &mut plans), w);
    assert_eq!(flight, moving(&[p(1, 1), p(2, 1)]));
    fixture::play(&mut state, &rules, fixture::walk(&[p(1, 1), p(2, 1)]));
    let w = turn.walk.take().unwrap();
    assert_eq!(
        call((&state, &rules), (&mut turn, &mut plans), w),
        Resumed::Over(HERO)
    );
    // Angel Wings: the effect already, no cast.
    let winged = lifted_game(&rules, &rows, &[], wears(&rules, "t:wings"));
    let mut fresh = self::turn();
    let flight = call((&winged, &rules), (&mut fresh, &mut plans), walk(over(FLY)));
    assert_eq!(flight, moving(&[p(1, 1), p(2, 1)]));
}

// covers: CPU-WLK-004, CPU-WLK-011
#[test]
fn a_cast_ends_the_walk_short_of_points_or_refused_the_points_0_at_the_path_s_first_node() {
    let rules = jump_rules(64);
    let rows = [".....", ".....", ".....", ".....", "....."];
    let mut plans = Plans::default();
    // No spell points: the engine refuses Fly.
    let mut state = lifted_game(&rules, &rows, &["t:gate"], |_| {});
    state.set_mana(HERO, 0);
    let mut refused = turn();
    let over_fly = walk(over(FLY));
    let end = call(
        (&state, &rules),
        (&mut refused, &mut plans),
        over_fly.clone(),
    );
    assert_eq!(
        (end, refused.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // 150 points for a stretch of 200: at the path's first node the points 0.
    let points = state.adventure().hero(HERO).unwrap().movement;
    let short = || Turn {
        spent: vec![(HERO, points - 150)],
        ..turn()
    };
    let mut first = short();
    let end = call((&state, &rules), (&mut first, &mut plans), over_fly);
    assert_eq!(
        (end, first.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // Further on: the end alone.
    let mut later = short();
    let mut path = vec![node(p(0, 2), STEP, 100)];
    path.extend(over(FLY).into_iter().map(|n| Node {
        cost: n.cost + 100,
        ..n
    }));
    let at_one = Walk {
        next: 1,
        before: 100,
        ..walk(path)
    };
    let end = call((&state, &rules), (&mut later, &mut plans), at_one);
    assert_eq!(
        (end, later.spent),
        (Resumed::Over(HERO), vec![(HERO, points - 150)])
    );
    // No place before the path's end.
    let mut open = short();
    let to_nowhere = walk(vec![node(p(1, 1), REACHED | FLY | FROM_PLACE, 100)]);
    let end = call((&state, &rules), (&mut open, &mut plans), to_nowhere);
    assert_eq!(
        (end, open.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
}

// covers: CPU-WLK-004
#[test]
fn a_water_walk_casts_water_walk_unless_the_hero_has_it_then_crosses_the_water() {
    let rules = jump_rules(64);
    let rows = [".....", ".....", ".....", ".....", "....."];
    let mut plans = Plans::default();
    let mut state = jumps_game(&rules, (&rows, p(0, 1)), vec![], |s| {
        s.heroes[0].details.spells = Some(vec![spell(&rules, "t:walk")]);
    });
    state.set_mana(HERO, 100);
    let mut turn = turn();
    let wet = call(
        (&state, &rules),
        (&mut turn, &mut plans),
        walk(over(WATER_WALK)),
    );
    assert_eq!(wet, cast_of(&rules, "t:walk"));
    assert_eq!(kept(&turn).phase, Phase::Step);
    let Resumed::Command(command) = wet else {
        unreachable!()
    };
    fixture::play(&mut state, &rules, command);
    let w = turn.walk.take().unwrap();
    let crossing = call((&state, &rules), (&mut turn, &mut plans), w);
    assert_eq!(crossing, moving(&[p(1, 1), p(2, 1)]));
    fixture::play(&mut state, &rules, fixture::walk(&[p(1, 1), p(2, 1)]));
    // The Boots of Levitation: no cast.
    let booted = jumps_game(&rules, (&rows, p(0, 1)), vec![], wears(&rules, "t:boots"));
    let mut fresh = self::turn();
    let crossing = call(
        (&booted, &rules),
        (&mut fresh, &mut plans),
        walk(over(WATER_WALK)),
    );
    assert_eq!(crossing, moving(&[p(1, 1), p(2, 1)]));
}

/// The jumps' fixture's 12 × 12 grass, red's hero on (0, 1) knowing the Door with `mana` spell
/// points, `objects`, the rules `rules`.
fn door_game(rules: &GameRuleset, mana: u16, objects: Vec<ObjectSetup>) -> GameState {
    let rows = [".........#.."; 12];
    let mut state = jumps_game(rules, (&rows, p(0, 1)), objects, |s| {
        s.heroes[0].details.spells = Some(vec![spell(rules, "t:door")]);
        s.heroes[1].pos = p(11, 11);
    });
    state.set_mana(HERO, mana);
    state
}

/// Red's hero's Door to `target`.
fn door_to(rules: &GameRuleset, target: Pos) -> Resumed {
    Resumed::Command(GameCommand::Cast {
        hero: HERO,
        spell: spell(rules, "t:door"),
        target: Some(target),
    })
}

/// A straight path along row 1 from (1, 1) to (`to`, 1), each step `step` points.
fn row(to: u16, step: u16) -> Vec<Node> {
    (1..=to).map(|x| node(p(x, 1), STEP, x * step)).collect()
}

// covers: CPU-WLK-005
#[test]
fn the_door_jumps_a_leg_to_the_farthest_place_beyond_it_for_one_cast() {
    let rules = jump_rules(64);
    let mut plans = Plans::default();
    // 45 points: one cast, a threshold of ten days' points; a leg makes any place a target.
    let state = door_game(&rules, 45, vec![]);
    let legs = vec![
        node(p(1, 1), STEP, 100),
        node(p(2, 1), REACHED | DOOR | FROM_PLACE, 100),
        node(p(3, 1), REACHED | DOOR | PLACE, 400),
    ];
    let mut turn = turn();
    let jump = call(
        (&state, &rules),
        (&mut turn, &mut plans),
        walk(legs.clone()),
    );
    assert_eq!(jump, door_to(&rules, p(3, 1)));
    assert_eq!(kept(&turn).phase, Phase::Over);
    // Without a leg no place saves ten days: walked on.
    let mut plain = self::turn();
    let walked = call(
        (&state, &rules),
        (&mut plain, &mut plans),
        walk(row(3, 100)),
    );
    assert_eq!(walked, moving(&[p(1, 1)]));
    // Too few spell points for the cost plus 20: walked on.
    let poor = door_game(&rules, 30, vec![]);
    let mut poor_turn = self::turn();
    let walked = call(
        (&poor, &rules),
        (&mut poor_turn, &mut plans),
        walk(legs.clone()),
    );
    assert_eq!(walked, moving(&[p(1, 1)]));
    // A node whose source is no place: no Door there.
    let mut pass = self::turn();
    let from_pass = Walk {
        next: 1,
        before: 100,
        ..walk(vec![
            node(p(0, 2), STEP, 100),
            node(p(1, 1), REACHED | PLACE, 200),
        ])
    };
    let walked = call((&state, &rules), (&mut pass, &mut plans), from_pass);
    assert_eq!(walked, moving(&[p(1, 1)]));
    // A target the engine refuses (a blocker's tile, not free): walked on to.
    let blocked = door_game(&rules, 45, vec![blocker(p(5, 1))]);
    let onto_blocker = vec![
        node(p(1, 1), STEP, 100),
        node(p(2, 1), REACHED | DOOR | FROM_PLACE, 100),
        node(p(5, 1), REACHED | DOOR | PLACE, 400),
    ];
    let mut refused = self::turn();
    let reads = (&blocked, &rules);
    let walked = call(reads, (&mut refused, &mut plans), walk(onto_blocker));
    assert_eq!(walked, moving(&[p(1, 1)]));
}

// covers: CPU-WLK-005
#[test]
fn the_door_s_threshold_falls_with_the_casts_and_a_better_cast_later_waits() {
    let rules = jump_rules(64);
    let mut plans = Plans::default();
    // 170 points: six casts, a quarter of the day's points. The farthest place in nine columns.
    let state = door_game(&rules, 170, vec![]);
    let most = state.adventure().hero(HERO).unwrap().max_movement;
    let step = u16::try_from(most / 4).unwrap();
    let mut turn = turn();
    let jump = call(
        (&state, &rules),
        (&mut turn, &mut plans),
        walk(row(8, step)),
    );
    assert_eq!(jump, door_to(&rules, p(8, 1)));
    // A dearer node coming into the window from a waypoint between: the Door waits.
    let mut path = row(10, step);
    path[9].cost = path[9].cost.saturating_add(step * 4);
    let mut waits = self::turn();
    let walked = call((&state, &rules), (&mut waits, &mut plans), walk(path));
    assert_eq!(walked, moving(&[p(1, 1)]));
    // A waypoint between on another level, or a node no place between: no second look.
    let mut shifted = row(8, step);
    shifted[0].pos = Pos::new(1, 1, 1);
    let mut other = self::turn();
    let jump = call((&state, &rules), (&mut other, &mut plans), walk(shifted));
    assert_eq!(jump, door_to(&rules, p(8, 1)));
}

// covers: CPU-WLK-005
#[test]
fn toward_a_magic_well_the_door_needs_200_points_and_takes_the_last_place_before_it() {
    let rules = jump_rules(64);
    let mut plans = Plans::default();
    let well = typed(&rules, "t:well", p(4, 1));
    let state = door_game(&rules, 70, vec![well]);
    let mut path = row(4, 100);
    path[3].marks |= STOP;
    let toward = Walk {
        destination: goal(p(4, 1), 400, true),
        ..walk(path)
    };
    let mut turn = turn();
    let jump = call((&state, &rules), (&mut turn, &mut plans), toward);
    assert_eq!(jump, door_to(&rules, p(3, 1)));
}

// covers: CPU-WLK-005, CPU-WLK-011
#[test]
fn with_the_day_s_doors_used_up_a_leg_ends_the_walk_and_a_plain_node_walks_on() {
    let rules = jump_rules_with(64, [0; 4]);
    let mut plans = Plans::default();
    let state = door_game(&rules, 45, vec![]);
    let leg = |next: usize| Walk {
        next,
        before: if next == 0 { 0 } else { 100 },
        ..walk(vec![
            node(p(1, 2), STEP, 100),
            node(p(1, 1), REACHED | DOOR | FROM_PLACE, 100),
        ])
    };
    let mut first = turn();
    let at_first = Walk {
        path: vec![node(p(1, 1), REACHED | DOOR | FROM_PLACE, 100)],
        ..leg(0)
    };
    let end = call((&state, &rules), (&mut first, &mut plans), at_first);
    assert_eq!(
        (end, first.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    let mut later = turn();
    let end = call((&state, &rules), (&mut later, &mut plans), leg(1));
    assert_eq!((end, later.spent), (Resumed::Over(HERO), vec![]));
    let mut plain = turn();
    let walked = call(
        (&state, &rules),
        (&mut plain, &mut plans),
        walk(row(1, 100)),
    );
    assert_eq!(walked, moving(&[p(1, 1)]));
}
