//! The walk's tests (E31 T2j; CPU-WLK-001 to -011), on the object value's fixture (a 12 × 12
//! map of grass, red's hero 0 on (0, 0)) and the jumps' fixture (the spells and the worn flight).

use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::search::marks::{
    BOAT, CASTLE_GATE, DOOR, FLY, FROM_PLACE, PLACE, REACHED, STOP, TOWN_PORTAL, VISIT_HERE,
    WATER_WALK,
};
use h3_adventure::{AdventureCommand, ObjectSetup, Pos, RoadId, SearchMode, TileMask};
use h3_content::{ResourceId, TerrainId};
use h3_contracts::{HeroId, PlayerId};
use h3_kernel::{Rng, StreamId};

mod gains;
mod ways;

use super::*;
use crate::computer::left::Left;
use crate::computer::memory::{Marks, Memory, Pass, Plan, Plans, Selection, Turn, ZEROED};
use crate::computer::objects::tests::{self as fixture, object};
use crate::computer::plan::tests::{jump_rules, jump_rules_edited, jump_rules_with, spell, worn};
use crate::computer::plan::{Candidate, Danger};
use crate::computer::start::Record;
use crate::computer::trace::TraceEvent;
use crate::{GameCommand, GameRuleset, GameSetup, GameState, HeroArtifactsSetup};

const RED: PlayerId = PlayerId::new(0);
const HERO: HeroId = HeroId::new(0);
/// A place reached from a place.
const STEP: u32 = REACHED | PLACE | FROM_PLACE;

const fn p(x: u16, y: u16) -> Pos {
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
        held: None,
        chosen: None,
    }
}

/// A first-pass turn of day 1 with no record, flag, selection, overlay or walk.
fn turn() -> Turn {
    Turn {
        day: 1,
        pass: Pass::First,
        flag: false,
        next: None,
        visit: None,
        asleep: Vec::new(),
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
    }
}

/// One call of `walk` in red's `turn` with its `plans`.
fn call(reads: (&GameState, &GameRuleset), kept: (&mut Turn, &mut Plans), walk: Walk) -> Resumed {
    call_in(SearchFog::Computer, reads, kept, walk)
}

/// [`call`] in the variant whose fog is `fog` (the faithful's [`SearchFog::Computer`], the fair
/// one's [`SearchFog::Human`]).
fn call_in(
    fog: SearchFog,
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
        fog,
        digs: &|_| true,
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

/// Red's hero's walk along `path` stopped after its step `stop` in one command (E12 T39).
fn flying(path: &[Pos], stop: u32) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::FlyTo {
        hero: HERO,
        path: path.to_vec(),
        stop,
    })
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
        class: 0,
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
    let maximum = state.adventure().hero(HERO).unwrap().max_movement;
    let phase = Phase::Moved {
        end: 0,
        last: false,
        ending: Ending::Plain,
        maximum,
        boat: false,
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

/// Whether red's hero, selected and shown on its tile, still stands shown after one call of `walk`
/// on `state`, which gives a command.
fn stays_shown((state, rules): (&GameState, &GameRuleset), walk: Walk) -> bool {
    let mut turn = Turn {
        selected: Some(Selection {
            shown: true,
            ..Selection::of(HERO, Danger::default())
        }),
        ..turn()
    };
    let next = call((state, rules), (&mut turn, &mut Plans::default()), walk);
    assert!(matches!(next, Resumed::Command(_)), "{next:?}");
    turn.selection(HERO).unwrap().shown
}

// covers: CPU-WLK-015
#[test]
fn a_step_a_visit_here_and_a_dig_lift_the_hero_a_spell_leaves_it_as_it_stands() {
    let rules = fixture::rules();
    let mine = object(&rules, "t:mine", p(0, 0));
    let state = fixture::game(&rules, vec![mine], |s| s.heroes[1].pos = p(11, 11));
    let reads = (&state, &rules);
    let step = walk(vec![node(p(1, 0), STEP, 100)]);
    assert!(!stays_shown(reads, step));
    let here = Walk {
        phase: Phase::Start,
        ..walk(vec![node(p(5, 5), STEP | VISIT_HERE, 50)])
    };
    assert!(!stays_shown(reads, here));
    let bare = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let dig = Walk {
        phase: Phase::Dig,
        ..walk(vec![])
    };
    assert!(!stays_shown((&bare, &rules), dig));
    // Dimension Door along row 1: `hero_relocate` 0x41D930 leaves the hero as it stood.
    let rules = jump_rules(64);
    let state = door_game(&rules, 100, vec![]);
    let hero = state.adventure().hero(HERO).unwrap();
    let door = walk(row(10, u16::try_from(hero.max_movement / 5).unwrap()));
    assert!(stays_shown((&state, &rules), door));
    // A flight stopped beside a monster (E12 T39) steps as any move.
    let rules = ring_rules(true);
    let state = ringed(&rules, vec![monster(&rules, p(2, 1))], false, |_| {});
    let flight = || walk(along(&[100, 200, 300]));
    let next = call(
        (&state, &rules),
        (&mut turn(), &mut Plans::default()),
        flight(),
    );
    assert_eq!(next, Resumed::Command(flying(&[p(1, 0), p(2, 0)], 0)));
    assert!(!stays_shown((&state, &rules), flight()));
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
    // A tile red, a human's seat, has not explored (ADV-MOV-008; the original's computer's:
    // `the_original_s_computer_alone_walks_into_the_fog`).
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

// covers: CPU-WLK-003, ADV-MOV-015
#[test]
fn the_original_s_computer_alone_walks_into_the_fog() {
    // E12 T38 (`ADV-QUIRK-89`): a stretch with tiles red has not explored is moved, and the
    // engine takes the move, for a computer's seat with the flag on in the faithful variant; a
    // human's seat, the flag off or the fair variant (`SearchFog::Human`) end the walk there with
    // the points 0, as does a hidden tile that refuses the hero whoever plays it.
    let fogged = |on: bool| {
        fixture::rules_edited("t:faithful", |pack| {
            let flag = "quirk.adventure.computer_moves_into_the_fog";
            let faithful = crate::tests::key("t:faithful");
            let mut profiles = pack.profiles.iter_mut();
            let profile = profiles.find(|p| p.key == faithful).unwrap();
            profile.quirks.push((flag.into(), on));
        })
    };
    let game = |rules: &GameRuleset, human: bool, tree: Option<u16>| {
        let objects = tree.map(|x| blocker(p(x, 0))).into_iter().collect();
        fixture::game(rules, objects, |s| {
            s.heroes[1].pos = p(11, 11);
            s.players[0].human = human;
        })
    };
    let faithful = fogged(true);
    let state = game(&faithful, false, None);
    let first = (1..12).find(|&x| !state.adventure().is_explored(RED, p(x, 0)));
    let first = first.expect("a tile of the row in the fog");
    // One stretch: no place before the hidden tile.
    let far: Vec<Pos> = (1..=first).map(|x| p(x, 0)).collect();
    let nodes = || {
        let mut nodes: Vec<Node> = (far.iter().zip(1_u16..))
            .map(|(&pos, n)| node(pos, REACHED, n * 100))
            .collect();
        nodes[0].marks |= FROM_PLACE;
        nodes.last_mut().unwrap().marks |= PLACE;
        nodes
    };
    let ended = (Resumed::Over(HERO), vec![(HERO, ZEROED)]);
    for (on, human) in [(true, false), (true, true), (false, false), (false, true)] {
        let rules = fogged(on);
        let mut state = game(&rules, human, None);
        for fog in [SearchFog::Human, SearchFog::Computer] {
            let (mut turn, mut plans) = (turn(), Plans::default());
            let kept = (&mut turn, &mut plans);
            let next = call_in(fog, (&state, &rules), kept, walk(nodes()));
            if on && !human && fog == SearchFog::Computer {
                assert_eq!((next, turn.spent), (moving(&far), vec![]));
                fixture::play(&mut state, &rules, fixture::walk(&far));
                assert_eq!(state.adventure().hero(HERO).unwrap().pos, p(first, 0));
            } else {
                assert_eq!((next, turn.spent), ended.clone(), "{on} {human} {fog:?}");
            }
        }
    }
    let blocked = game(&faithful, false, Some(first));
    let (mut turn, mut plans) = (turn(), Plans::default());
    let kept = (&mut turn, &mut plans);
    let next = call((&blocked, &faithful), kept, walk(nodes()));
    assert_eq!((next, turn.spent), ended);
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
    let empty = Walk::start(
        (&state, &rules),
        (SearchFog::Computer, &Left::default()),
        (hero, None),
        walking,
        (&mut plans, 1000),
        vec![p(9, 9)],
    );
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
    // A kept plan beyond the guard (E31 T4e2): the guard's attack drops it.
    let beyond = Plan {
        destination: p(9, 0),
        beyond: 0,
        must_go: false,
    };
    plans.set(HERO, Some(beyond));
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
    assert_eq!(plans.get(HERO), Some(beyond));
    let walk = turn.walk.take().unwrap();
    assert_eq!(
        call((&state, &rules), (&mut turn, &mut plans), walk),
        Resumed::Over(HERO)
    );
    assert_eq!(turn.spent, []);
    assert_eq!(plans.get(HERO), None);
}

// covers: CPU-WLK-003, CPU-ANS-012
#[test]
fn a_stretch_onto_a_human_hero_splits_the_attacker_first_then_moves() {
    let rules = fixture::rules();
    let imp = h3_content::CreatureTypeId::from_raw(0);
    let gog = h3_content::CreatureTypeId::from_raw(1);
    let mut state = fixture::game(&rules, vec![], |s| {
        s.players[0].human = false;
        s.players[1].human = true;
        s.heroes[0].army = crate::HeroArmy::Custom(fixture::army(&[(imp, 5), (gog, 3), (imp, 4)]));
        s.heroes[1].pos = p(2, 0);
    });
    let (mut turn, mut plans) = (turn(), Plans::default());
    let path = vec![node(p(1, 0), STEP, 100), node(p(2, 0), STEP, 200)];
    assert_eq!(
        call((&state, &rules), (&mut turn, &mut plans), walk(path)),
        moving(&[p(1, 0)])
    );
    fixture::play(&mut state, &rules, fixture::walk(&[p(1, 0)]));
    let walk = turn.walk.take().unwrap();
    let Resumed::Errand(errand) = call((&state, &rules), (&mut turn, &mut plans), walk) else {
        panic!("no errand");
    };
    assert_eq!(kept(&turn).phase, Phase::Armed);
    let to = |slot| crate::computer::errand::At(crate::computer::errand::Bar::Hero(HERO), slot);
    assert_eq!(
        errand.queue,
        [crate::computer::errand::Step::Move(to(2), to(0))]
    );
    // Its merges, splits and formation given (here, not), the move without the split again.
    let walk = turn.walk.take().unwrap();
    assert_eq!(
        call((&state, &rules), (&mut turn, &mut plans), walk),
        moving(&[p(2, 0)])
    );
}

// covers: CPU-WLK-003, CPU-ARM-010
#[test]
fn a_stretch_onto_a_camp_prepares_the_purchase_first_then_moves() {
    let rules = fixture::rules();
    let imp = h3_content::CreatureTypeId::from_raw(0);
    let camp = object(&rules, "t:camp", p(1, 0));
    let mut state = fixture::game(&rules, vec![camp], |s| {
        s.heroes[0].army = crate::HeroArmy::Custom(fixture::army(&[(imp, 5), (imp, 4)]));
    });
    let (mut turn, mut plans) = (turn(), Plans::default());
    let onto = walk(vec![node(p(1, 0), STEP | STOP, 100)]);
    let Resumed::Errand(mut errand) = call((&state, &rules), (&mut turn, &mut plans), onto) else {
        panic!("no errand");
    };
    assert_eq!(kept(&turn).phase, Phase::Armed);
    let to = |slot| crate::computer::errand::At(crate::computer::errand::Bar::Hero(HERO), slot);
    let merge = crate::computer::errand::Step::Move(to(1), to(0)).command();
    let mut record = turn.record.clone();
    let mut given = Vec::new();
    loop {
        let mut ctx = crate::computer::errand::Ctx {
            state: &state,
            rules: &rules,
            player: PlayerId::new(0),
            record: &mut record,
            kept: &[],
            fog: SearchFog::Computer,
        };
        let Some(command) = errand.resume(&mut ctx) else {
            break;
        };
        fixture::play(&mut state, &rules, command.clone());
        given.push(command);
    }
    assert_eq!(given, [merge]);
    let onto = turn.walk.take().unwrap();
    assert_eq!(
        call((&state, &rules), (&mut turn, &mut plans), onto),
        moving(&[p(1, 0)])
    );
}

// covers: CPU-ANS-012, CPU-TRN-006
#[test]
fn a_computer_hero_attacking_a_human_hero_merges_its_stacks_before_the_move() {
    let rules = fixture::rules();
    let imp = h3_content::CreatureTypeId::from_raw(0);
    let gog = h3_content::CreatureTypeId::from_raw(1);
    let mut state = fixture::game(&rules, vec![], |s| {
        s.players[0].human = false;
        s.players[1].human = true;
        let strong = fixture::army(&[(imp, 400), (gog, 100), (imp, 5)]);
        s.heroes[0].army = crate::HeroArmy::Custom(strong);
        s.heroes[1].army = crate::HeroArmy::Custom(fixture::army(&[(imp, 1)]));
        s.heroes[1].pos = p(3, 0);
    })
    .endless();
    let mut memory = Memory::new();
    let commands: Vec<GameCommand> = red_turn(&mut state, &rules, &mut memory)
        .into_iter()
        .map(|(command, _)| command)
        .collect();
    let attack = commands
        .iter()
        .position(|c| *c == fixture::walk(&[p(3, 0)]));
    let merge = commands
        .iter()
        .position(|c| matches!(c, GameCommand::Manage(_)));
    assert!(
        merge.zip(attack).is_some_and(|(m, a)| m < a),
        "{commands:?}"
    );
    assert!(state.battle(RED).is_some());
    let army = &state.adventure().hero(HERO).unwrap().army;
    assert_eq!(
        army.iter().filter(|s| s.creature == imp).count(),
        1,
        "{army:?}"
    );
    // Nothing to merge, split or arrange: the errand gives nothing and the walk moves at once.
    let mut state = fixture::game(&rules, vec![], |s| {
        s.players[0].human = false;
        s.players[1].human = true;
        s.heroes[0].army = crate::HeroArmy::Custom(fixture::army(&[(imp, 400)]));
        s.heroes[1].army = crate::HeroArmy::Custom(fixture::army(&[(imp, 1)]));
        s.heroes[1].pos = p(3, 0);
    })
    .endless();
    let commands: Vec<GameCommand> = red_turn(&mut state, &rules, &mut Memory::new())
        .into_iter()
        .map(|(command, _)| command)
        .collect();
    assert!(!commands.iter().any(|c| matches!(c, GameCommand::Manage(_))));
    assert_eq!(commands.last(), Some(&fixture::walk(&[p(3, 0)])));
    assert!(state.battle(RED).is_some());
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
    memory.turn_of(1, |_| panic!("no turn"), |_| true).0.clone()
}

// covers: CPU-WLK-001, CPU-WLK-003, CPU-WLK-008, CPU-WLK-010, CPU-WLK-011, CPU-TRN-004
#[test]
fn a_hero_walks_to_a_pile_planning_again_at_each_place_and_plans_again_after_its_visit() {
    let rules = fixture::rules();
    let pile = object(&rules, "t:pile", p(3, 0));
    // E10 T4 (decisions 26, 27): blue without a hero or a town is out at the first command's check
    // and red's team wins; the fixtures' switch keeps the walk going.
    let mut state = fixture::game(&rules, vec![pile], |s| s.heroes.truncate(1)).endless();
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
    assert_eq!(first.selected.as_ref().map(|now| now.hero), Some(HERO));
    // The visit: the plan to the pile dropped, a point taken, the values per unit anew; the hero,
    // picked again and still selected, finds nothing and is done.
    let mut moved = played[2].1.clone();
    assert_eq!(frame(&mut moved).selected.map(|now| now.hero), Some(HERO));
    let last = frame(&mut memory);
    assert_eq!(
        (last.spent.clone(), last.asleep.clone()),
        (vec![(HERO, 1)], vec![HERO])
    );
    // The passes' ends dropped the selection (CPU-WLK-010).
    assert_eq!(last.selected, None);
    let (_, plans) = memory.turn_of(1, |_| panic!("no turn"), |_| true);
    assert_eq!(plans.get(HERO), None);
}

// The record of the turn's events (E31 T2k, `crate::computer::trace`): the walk to the pile.
#[test]
fn the_record_lists_the_turn_s_events_and_changes_no_command_or_memory() {
    let rules = fixture::rules();
    let pile = object(&rules, "t:pile", p(3, 0));
    // E10 T4 (decisions 26, 27): the fixtures' switch keeps the turn going past the first check.
    let game = || fixture::game(&rules, vec![pile.clone()], |s| s.heroes.truncate(1)).endless();
    let (mut plain, mut recorded) = (game(), game());
    let mut unrecorded = Memory::new();
    let played = red_turn(&mut plain, &rules, &mut unrecorded);
    let mut memory = Memory::new();
    memory.record(true);
    let again = red_turn(&mut recorded, &rules, &mut memory);
    assert_eq!(played, again);
    assert_eq!(plain.state_hash(), recorded.state_hash());
    assert_eq!(
        (memory.encode(), memory.hash()),
        (unrecorded.encode(), unrecorded.hash())
    );
    assert!(unrecorded.take_record().is_empty());
    let events = memory.take_record();
    assert!(memory.take_record().is_empty());
    let kinds: Vec<&str> = events
        .iter()
        .map(|event| match event {
            TraceEvent::TurnStart(_) => "start",
            TraceEvent::HeroTurn { second: false, .. } => "hero",
            TraceEvent::HeroTurn { second: true, .. } => "hero 2",
            TraceEvent::Search(search) if search.replan => "replan",
            TraceEvent::Search(_) => "search",
            TraceEvent::WalkStart(_) => "walk",
            TraceEvent::WalkEnd(_) => "walked",
            TraceEvent::Middle { .. } => "middle",
            TraceEvent::TurnEnd(_) => "end",
        })
        .collect();
    assert_eq!(
        kinds,
        [
            "start", "hero", "search", "walk", "replan", "replan", "walked", "hero", "search",
            "search", "middle", "end"
        ]
    );
    let TraceEvent::TurnStart(start) = &events[0] else {
        panic!("{events:?}")
    };
    assert_eq!((start.day, start.experience.len()), (1, 1));
    let TraceEvent::Search(search) = &events[2] else {
        panic!("{events:?}")
    };
    assert_eq!(
        (search.hero, search.replan, search.chosen),
        (HERO, false, Some(p(3, 0)))
    );
    assert!(search.candidates.contains(&p(3, 0)));
    assert!(
        search
            .scored
            .iter()
            .any(|&(pos, rate)| pos == p(3, 0) && rate > 0)
    );
    // Each scored candidate drew once (no kept destination yet), 1 to 25, in the list's order.
    let tiles = |list: &[(Pos, u8)]| list.iter().map(|&(pos, _)| pos).collect::<Vec<_>>();
    let scored: Vec<Pos> = search.scored.iter().map(|&(pos, _)| pos).collect();
    assert_eq!(tiles(&search.draws), scored);
    assert!(
        search
            .draws
            .iter()
            .all(|&(_, draw)| (1..=25).contains(&draw))
    );
    // The walk's replan keeps the pile: its score draws nothing.
    let TraceEvent::Search(replan) = &events[4] else {
        panic!("{events:?}")
    };
    let others: Vec<Pos> = replan
        .scored
        .iter()
        .map(|&(pos, _)| pos)
        .filter(|&pos| pos != p(3, 0))
        .collect();
    assert_eq!(
        (tiles(&replan.draws), replan.scored.len()),
        (others.clone(), others.len() + 1)
    );
    let plan = search.plan.unwrap();
    assert_eq!((plan.destination, plan.must_go), (p(3, 0), false));
    let TraceEvent::WalkEnd(walked) = events[6] else {
        panic!("{events:?}")
    };
    assert_eq!((walked.hero, walked.at, walked.plan), (HERO, p(2, 0), None));
    let points = recorded.adventure().hero(HERO).unwrap().movement;
    assert_eq!(walked.points, points - 1);
    // After its visit the hero finds nothing: its search cut short, run again on twice the budget.
    let TraceEvent::Search(nothing) = &events[9] else {
        panic!("{events:?}")
    };
    assert_eq!(
        (nothing.chosen, nothing.budget, nothing.plan),
        (None, 2000, None)
    );
    let TraceEvent::TurnEnd(heroes) = &events[11] else {
        panic!("{events:?}")
    };
    assert_eq!(heroes.as_slice(), [walked]);
    // Off again: nothing more is recorded.
    memory.record(false);
    let mut more = game();
    red_turn(&mut more, &rules, &mut memory);
    assert!(memory.take_record().is_empty());
}

// covers: CPU-WLK-008, CPU-WLK-002
#[test]
fn a_replan_to_another_tile_walks_the_new_path_from_its_first_node() {
    let rules = fixture::rules();
    let pile = object(&rules, "t:pile", p(4, 0));
    // A trail on (1, 0) and (1, 1): a step of 70 between them.
    let mut state = fixture::game(&rules, vec![pile], |s| {
        s.heroes[1].pos = p(11, 11);
        for at in [1, 13] {
            s.map.tiles[at].road = Some(RoadId::from_raw(0));
        }
    });
    fixture::play(&mut state, &rules, fixture::walk(&[p(1, 0)]));
    let record = start::record(&state, &rules, RED);
    let mut turn = Turn {
        record,
        selected: Some(Selection::of(HERO, Danger::default())),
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
            maximum: u32::MAX,
            boat: false,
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
    // Below 100 points: no replan, the old path on (its step of 70 paid).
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
            maximum: u32::MAX,
            boat: false,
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
    // With an Eye of the Magi the value recomputed with the flag clear (E12 T26): its circle's
    // sum, not 1 000 000.
    let eye = vec![object(&rules, "t:magi_eye", p(10, 10))];
    let eyed = fixture::game(&rules, eye, |s| s.heroes[1].pos = p(11, 11));
    let sum = vision::value(&eyed, &rules, RED, 10, p(10, 10));
    assert!(sum > 0 && sum < 1_000_000);
    let mut refreshed = flagged();
    call(
        (&eyed, &rules),
        (&mut refreshed, &mut plans),
        over(Some(p(1, 0))),
    );
    assert_eq!((refreshed.flag, refreshed.record.eyes), (false, sum));
    // The walking hero on the Eye: lifted off it its circle counts, shown on it not
    // (CPU-WLK-015).
    let eye = vec![object(&rules, "t:magi_eye", p(10, 10))];
    let stood = fixture::game(&rules, eye, |s| {
        s.heroes[0].pos = p(10, 10);
        s.heroes[1].pos = p(0, 11);
    });
    let sum = vision::value(&stood, &rules, RED, 10, p(10, 10));
    assert!(sum > 0);
    for shown in [false, true] {
        let mut turn = Turn {
            selected: Some(Selection {
                shown,
                ..Selection::of(HERO, Danger::default())
            }),
            ..flagged()
        };
        call(
            (&stood, &rules),
            (&mut turn, &mut plans),
            over(Some(p(10, 9))),
        );
        assert_eq!(turn.record.eyes, if shown { 0 } else { sum });
    }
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
    let start = Walk::start(
        (&state, &rules),
        (SearchFog::Computer, &Left::default()),
        (hero, None),
        walking(p(1, 0)),
        (&mut plans, 0),
        vec![],
    );
    assert_eq!(start.reveal, None);
    let start = Walk::start(
        (&state, &rules),
        (SearchFog::Computer, &Left::default()),
        (hero, None),
        walking(p(11, 10)),
        (&mut plans, 0),
        vec![],
    );
    assert_eq!(start.reveal, Some(p(11, 10)));
    // The fair variant's explored tile beside the fog keeps the unexplored one it uncovers.
    let mut fair = |pos| {
        let fog = (SearchFog::Human, &Left::default());
        let (read, plans) = ((&state, &rules), (&mut plans, 0));
        Walk::start(read, fog, (hero, None), walking(pos), plans, vec![]).reveal
    };
    let adventure = state.adventure();
    let edge = (0..12)
        .map(|x| p(x, 0))
        .rfind(|&pos| adventure.is_explored(RED, pos))
        .unwrap();
    let uncovered = fair(edge).unwrap();
    assert!(!adventure.is_explored(RED, uncovered));
    assert!(uncovered.x.abs_diff(edge.x) <= 1 && uncovered.y <= 1);
    assert_eq!(fair(p(1, 0)), None);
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
        panic!("not a command")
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
    // An entrance flown over (a stop, no place) ends no flyer's stretch but at its destination.
    let entrance = lifted_game(&rules, &rows, &[], |s| {
        wears(&rules, "t:wings")(s);
        s.map.objects = vec![typed(&rules, "t:well", p(1, 1))];
    });
    let mut flown = over(FLY);
    flown[0].marks |= STOP;
    let mut over_stop = self::turn();
    let flight = call(
        (&entrance, &rules),
        (&mut over_stop, &mut plans),
        walk(flown.clone()),
    );
    assert_eq!(flight, moving(&[p(1, 1), p(2, 1)]));
    let at_stop = Walk {
        destination: goal(p(1, 1), 100, true),
        ..walk(flown)
    };
    let mut onto_stop = self::turn();
    let flight = call((&entrance, &rules), (&mut onto_stop, &mut plans), at_stop);
    assert_eq!(flight, moving(&[p(1, 1)]));
}

// covers: CPU-WLK-003, CPU-WLK-011
#[test]
fn a_flight_is_priced_as_the_engine_moves_it_not_as_the_search_priced_it() {
    // E31 T5f3 (Island King, faithful, Expert, day 25): a winged hero on (0, 1) flies over the
    // blocker on (1, 2), a diagonal the search priced 100, to (2, 2).
    let rules = jump_rules(64);
    let rows = [".....", ".....", ".....", ".....", "....."];
    let winged = lifted_game(&rules, &rows, &[], |s| {
        wears(&rules, "t:wings")(s);
        s.map.objects.push(blocker(p(1, 2)));
    });
    let own = winged.adventure().hero(HERO).unwrap().movement;
    let mut plans = Plans::default();
    let flight = || {
        walk(vec![
            node(p(1, 2), REACHED | FLY | FROM_PLACE, 100),
            node(p(2, 2), REACHED | FLY | PLACE, 200),
        ])
    };
    let with = |points: u32| Turn {
        spent: vec![(HERO, own - points)],
        ..turn()
    };
    // From 200 the search's 200 is paid, but the engine's diagonal is 141 there and its 59 left
    // drop to 0 over the blocker: the walk ends with the points 0, nothing moved.
    let mut short = with(200);
    let over = call((&winged, &rules), (&mut short, &mut plans), flight());
    assert_eq!(
        (over, short.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // From 241 the engine pays it: the flight whole.
    let mut paid = with(241);
    let moved = call((&winged, &rules), (&mut paid, &mut plans), flight());
    assert_eq!(moved, moving(&[p(1, 2), p(2, 2)]));
    assert!(matches!(kept(&paid).phase, Phase::Moved { last: true, .. }));
    // A flight the engine refuses for another reason ends the walk as well (water an object is
    // entered from, D-46: `a_flight_over_a_derelict_ship_s_water_crosses_..`); a walker's
    // path goes to it as it is (none expected).
    let mut astray = turn();
    let far = || walk(vec![node(p(4, 4), STEP, 100)]);
    let over = call((&winged, &rules), (&mut astray, &mut plans), far());
    assert_eq!(
        (over, astray.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    let walker = lifted_game(&rules, &rows, &[], |_| {});
    let refused = call((&walker, &rules), (&mut turn(), &mut plans), far());
    assert_eq!(refused, moving(&[p(4, 4)]));
}

// covers: CPU-WLK-003
#[test]
fn the_walk_s_last_step_is_tested_at_each_node_of_a_flight_on_the_live_points() {
    // A winged hero on (0, 1) over the blockers on (1, 1) and (2, 1) to (3, 1), from 300 points:
    // the engine takes 100 a step, Fly's test (the place's 300) passes.
    let rules = jump_rules(64);
    let rows = [".....", ".....", ".....", ".....", "....."];
    let winged = lifted_game(&rules, &rows, &[], |s| {
        wears(&rules, "t:wings")(s);
        s.map.objects.push(blocker(p(2, 1)));
    });
    let own = winged.adventure().hero(HERO).unwrap().movement;
    let mut plans = Plans::default();
    let flight = |costs: [u16; 4]| {
        let marks = [FROM_PLACE, 0, PLACE, PLACE | FROM_PLACE];
        let path = (1..=4).zip(costs).zip(marks);
        walk(
            path.map(|((x, cost), marks)| node(p(x, 1), REACHED | FLY | marks, cost))
                .collect(),
        )
    };
    let with = || Turn {
        spent: vec![(HERO, own - 300)],
        ..turn()
    };
    // At the first blocker the next node's 1 000 (a cost to reach the test there) is more than
    // the 300 left before it (0x4302B9): the flight whole, the walk's last, though at its end
    // the next node's 100 more is paid from the 100 left.
    let mut crossed = with();
    let moved = call(
        (&winged, &rules),
        (&mut crossed, &mut plans),
        flight([100, 1000, 300, 1100]),
    );
    assert_eq!(moved, moving(&[p(1, 1), p(2, 1), p(3, 1)]));
    assert!(matches!(
        kept(&crossed).phase,
        Phase::Moved {
            end: 2,
            last: true,
            ..
        }
    ));
    // The costs as the engine takes them: at no node the next one more than the points left.
    let mut on = with();
    let moved = call(
        (&winged, &rules),
        (&mut on, &mut plans),
        flight([100, 200, 300, 300]),
    );
    assert_eq!(moved, moving(&[p(1, 1), p(2, 1), p(3, 1)]));
    assert!(matches!(kept(&on).phase, Phase::Moved { last: false, .. }));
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
        panic!("not a command")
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
    door_game_of(rules, mana, objects, true)
}

/// [`door_game`], red's seat a human's or a computer's.
fn door_game_of(
    rules: &GameRuleset,
    mana: u16,
    objects: Vec<ObjectSetup>,
    human: bool,
) -> GameState {
    let rows = [".........#.."; 12];
    let air = rules.core().skill_by_key("t:air_magic").unwrap();
    let mut state = jumps_game(rules, (&rows, p(0, 1)), objects, |s| {
        s.heroes[0].details.spells = Some(vec![spell(rules, "t:door")]);
        s.heroes[0].details.skills = Some(vec![(air, 1)]);
        s.heroes[1].pos = p(11, 11);
        s.players[0].human = human;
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

// covers: CPU-WLK-003, ADV-MOV-011
#[test]
fn a_flight_an_event_ends_short_of_its_stretch_goes_on_from_the_event() {
    // The original's step fires the event and sets no out flag (0x4816A5..0x481746): the walk goes
    // on from its tile. The engine ends the move there: the next stretch starts at the node after
    // the event's, not after the stretch's end (E12 T38's review).
    let rules = jump_rules(64);
    let gold = h3_adventure::RewardRecord {
        resources: vec![(ResourceId::from_raw(0), 100)],
        ..Default::default()
    };
    let event = ObjectSetup {
        holds: h3_adventure::Holds::Event(Box::new(h3_adventure::EventSetup {
            record: gold,
            colours: 1,
            computer: true,
            remove: true,
        })),
        ..typed(&rules, "t:event", p(2, 1))
    };
    let mut state = jumps_game(
        &rules,
        (&["............"; 12], p(0, 1)),
        vec![event],
        wears(&rules, "t:wings"),
    );
    let path = vec![
        node(p(1, 1), REACHED | FROM_PLACE, 100),
        node(p(2, 1), REACHED, 200),
        node(p(3, 1), REACHED | PLACE, 300),
        node(p(4, 1), STEP, 400),
    ];
    let (mut turn, mut plans) = (turn(), Plans::default());
    let kept = (&mut turn, &mut plans);
    let first = call((&state, &rules), kept, walk(path));
    let stretch = [p(1, 1), p(2, 1), p(3, 1)];
    assert_eq!(first, moving(&stretch));
    fixture::play(&mut state, &rules, fixture::walk(&stretch));
    assert_eq!(state.adventure().hero(HERO).unwrap().pos, p(2, 1));
    let on = turn.walk.take().unwrap();
    let kept = (&mut turn, &mut plans);
    let next = call((&state, &rules), kept, on);
    assert_eq!(next, moving(&[p(3, 1)]));
    let walk = turn.walk.take().unwrap();
    assert_eq!(
        (walk.next, walk.before, walk.destination.cost),
        (2, 200, 800)
    );
}

// covers: ADV-MOV-015, ADV-SPL-007, GAM-END-008, GAM-END-009
#[test]
fn a_take_over_ends_the_computer_s_rules_and_a_hand_over_starts_them() {
    // E12 T38 (`docs/06-security.md`): the seat as the game's own commands leave it, both marks
    // together (the game's and the adventure's): red's step into the fog and its Door.
    let rules = jump_rules_edited(64, [1; 4], |pack| {
        let flag = "quirk.adventure.computer_moves_into_the_fog";
        for profile in &mut pack.profiles {
            profile.quirks.push((flag.into(), true));
        }
    });
    let mut state = door_game_of(&rules, 45, vec![], false);
    let points = state.adventure().hero(HERO).unwrap().movement;
    let first = (1..9).find(|&x| !state.adventure().is_explored(RED, p(x, 1)));
    let far: Vec<Pos> = (1..=first.unwrap()).map(|x| p(x, 1)).collect();
    let Resumed::Command(door) = door_to(&rules, p(3, 1)) else {
        panic!("a cast");
    };
    let applied = |state: &mut GameState, actor, command| {
        let mut events: Vec<crate::GameEvent> = Vec::new();
        crate::apply(state, &rules, actor, command, &mut events)
    };
    let (player, red) = (RED, Actor::Player(RED));
    let seats = [
        (None, true),
        (Some(crate::SystemCommand::TakeOver { player }), false),
        (Some(crate::SystemCommand::HandOver { player }), true),
    ];
    for (command, computer) in seats {
        if let Some(command) = command {
            applied(&mut state, Actor::System, GameCommand::System(command)).unwrap();
        }
        assert_eq!(state.human(RED), Some(!computer));
        let moved = applied(&mut state.clone(), red, fixture::walk(&far));
        assert_eq!(moved.is_ok(), computer, "{moved:?}");
        let mut cast = state.clone();
        applied(&mut cast, red, door.clone()).unwrap();
        let taken = if computer { 0 } else { 300 };
        let left = cast.adventure().hero(HERO).unwrap().movement;
        assert_eq!(left, points - taken);
    }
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

// covers: CPU-WLK-005, ADV-SPL-007
#[test]
fn the_original_s_computer_takes_the_door_without_points_and_out_of_a_garrison() {
    // E12 T38 (`ADV-QUIRK-92`; `ai_walk_dimension_door` 0x430AB0 asks neither): with AI-QUIRK-1's
    // flag a computer's seat casts the Door with no movement points left and in an anti-magic
    // garrison, and keeps its points. A human's seat, the flag off (the human's cast) and the
    // fair variant (a human's rules) walk on: out of the garrison, or nowhere without points.
    let legs = || {
        vec![
            node(p(1, 1), STEP, 100),
            node(p(2, 1), REACHED | DOOR | FROM_PLACE, 100),
            node(p(3, 1), REACHED | DOOR | PLACE, 400),
        ]
    };
    let garrison = |rules: &GameRuleset| ObjectSetup {
        holds: h3_adventure::Holds::Garrison {
            army: vec![],
            removable: true,
        },
        owner: Some(RED),
        ..typed(rules, "t:anti_garrison", p(0, 1))
    };
    for (slips, human) in [(true, false), (true, true), (false, false), (false, true)] {
        let rules = jump_rules_edited(64, [1; 4], |pack| {
            if !slips {
                crate::computer::tests::without_slips(pack);
            }
        });
        for guarded in [true, false] {
            let objects = guarded.then(|| garrison(&rules)).into_iter().collect();
            let mut state = door_game_of(&rules, 45, objects, human);
            if !guarded {
                // Back and forth beside its tile until no point is left (ADV-MOV-006).
                for x in [1, 0].into_iter().cycle().take(99) {
                    if state.adventure().hero(HERO).unwrap().movement > 0 {
                        fixture::play(&mut state, &rules, fixture::walk(&[p(x, 1)]));
                    }
                }
            }
            let hero = state.adventure().hero(HERO).unwrap().clone();
            assert_eq!(hero.movement > 0, guarded);
            let legs = if hero.pos == p(0, 1) {
                legs()
            } else {
                legs()[1..].to_vec()
            };
            for fog in [SearchFog::Human, SearchFog::Computer] {
                let (mut turn, mut plans) = (turn(), Plans::default());
                let kept = (&mut turn, &mut plans);
                let next = call_in(fog, (&state, &rules), kept, walk(legs.clone()));
                let case = (slips, human, guarded, fog);
                if slips && !human && fog == SearchFog::Computer {
                    assert_eq!(next, door_to(&rules, p(3, 1)), "{case:?}");
                    let Resumed::Command(cast) = next else {
                        panic!("{next:?}");
                    };
                    fixture::play(&mut state, &rules, cast);
                    let landed = state.adventure().hero(HERO).unwrap();
                    assert_eq!((landed.pos, landed.movement), (p(3, 1), hero.movement));
                } else if guarded {
                    assert_eq!(next, moving(&[p(1, 1)]), "{case:?}");
                } else {
                    let ended = (Resumed::Over(HERO), vec![(HERO, ZEROED)]);
                    assert_eq!((next, turn.spent), ended, "{case:?}");
                }
            }
        }
    }
}

// covers: CPU-WLK-005, CPU-WLK-011, ADV-SPL-007
#[test]
fn the_fair_variant_pays_for_its_door_from_the_overlay_where_the_engine_takes_nothing() {
    // AI-Q101: a computer's seat under AI-QUIRK-1's flag casts for no points; the fair variant
    // takes the human's price (300, 200 at Expert, at most the points left) from its own account
    // of them. The engine charging (a human's seat, the flag off) or the faithful variant: nothing.
    let legs = || {
        vec![
            node(p(1, 1), STEP, 100),
            node(p(2, 1), REACHED | DOOR | FROM_PLACE, 100),
            node(p(3, 1), REACHED | DOOR | PLACE, 400),
        ]
    };
    for (slips, human) in [(true, false), (true, true), (false, false)] {
        let rules = jump_rules_edited(64, [1; 4], |pack| {
            if !slips {
                crate::computer::tests::without_slips(pack);
            }
        });
        let air = rules.core().skill_by_key("t:air_magic").unwrap();
        for (mastery, price) in [(1, 300), (2, 300), (3, 200)] {
            let rows = ["............"; 12];
            let mut state = jumps_game(&rules, (&rows, p(0, 1)), vec![], |s| {
                s.heroes[0].details.spells = Some(vec![spell(&rules, "t:door")]);
                s.heroes[0].details.skills = Some(vec![(air, mastery)]);
                s.heroes[1].pos = p(11, 11);
                s.players[0].human = human;
            });
            state.set_mana(HERO, 45);
            let before = state.adventure().hero(HERO).unwrap().clone();
            let free = slips && !human;
            // Points left in the account before the Door, and after it for the fair one.
            for (fog, left, after) in [
                (SearchFog::Computer, before.movement, before.movement),
                (SearchFog::Human, before.movement, before.movement - price),
                (SearchFog::Human, price + 1, 1),
                (SearchFog::Human, 100, 0),
            ] {
                let case = (slips, human, mastery, fog, left);
                let (mut turn, mut plans) = (turn(), Plans::default());
                turn.spend(HERO, before.movement - left);
                let spent = turn.spent.clone();
                let kept = (&mut turn, &mut plans);
                let next = call_in(fog, (&state, &rules), kept, walk(legs()));
                assert_eq!(next, door_to(&rules, p(3, 1)), "{case:?}");
                let Resumed::Command(cast) = next else {
                    panic!("{next:?}");
                };
                let mut landed = state.clone();
                fixture::play(&mut landed, &rules, cast);
                let hero = landed.adventure().hero(HERO).unwrap();
                assert_eq!(hero.pos, p(3, 1));
                if free {
                    assert_eq!(hero.movement, before.movement, "{case:?}");
                    // Never more than was left: a later gain counts whole.
                    let aside = turn.spent.iter().map(|&(_, less)| less).sum::<u32>();
                    assert_eq!(aside, before.movement - after, "{case:?}");
                    assert_eq!(turn.points(hero), after, "{case:?}");
                } else {
                    assert_eq!(hero.movement, before.movement - price, "{case:?}");
                    assert_eq!(turn.spent, spent, "{case:?}");
                }
                // The account at 0 ends the hero's day: it comes no more in the order.
                let next = crate::computer::turn::next_hero(&landed, &rules, RED, &mut turn);
                let picked = matches!(next, crate::computer::turn::Pick::Hero(..));
                assert_eq!(picked, turn.points(hero) > 0, "{case:?}");
            }
        }
        // No points in the account, points in the state: no Door, no step, the day over.
        let state = door_game_of(&rules, 45, vec![], human);
        let (mut turn, mut plans) = (turn(), Plans::default());
        turn.spend(HERO, state.adventure().hero(HERO).unwrap().movement);
        let kept = (&mut turn, &mut plans);
        let next = call_in(SearchFog::Human, (&state, &rules), kept, walk(legs()));
        assert_eq!(next, Resumed::Over(HERO), "{slips} {human}");
    }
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

// covers: CPU-WLK-006
#[test]
fn summon_boat_is_cast_on_the_walk_s_first_step_only_and_ends_the_walk_either_way() {
    let rules = jump_rules(64);
    let rows = ["~~~~~", ".....", ".....", ".....", "....."];
    let mut plans = Plans::default();
    let game = |at: Pos, spells: &[&str]| {
        let spells: Vec<_> = spells.iter().map(|k| spell(&rules, k)).collect();
        let mut state = jumps_game(&rules, (&rows, at), vec![], |s| {
            s.heroes[0].details.spells = Some(spells);
            s.heroes[1].pos = p(4, 4);
            s.map.boats = vec![h3_adventure::BoatSetup {
                tile: p(4, 0),
                kind: 0,
            }];
        });
        state.set_mana(HERO, 100);
        state
    };
    let boat = vec![node(p(1, 0), REACHED | BOAT | PLACE | FROM_PLACE, 300)];
    let state = game(p(1, 1), &["t:summon"]);
    let mut first = turn();
    let summoned = call(
        (&state, &rules),
        (&mut first, &mut plans),
        walk(boat.clone()),
    );
    assert_eq!(summoned, cast_of(&rules, "t:summon"));
    assert_eq!(kept(&first).phase, Phase::Over);
    // Past the walk's first step: no cast, the end, the points kept.
    let mut later = turn();
    let not_first = Walk {
        first: false,
        ..walk(boat.clone())
    };
    let end = call((&state, &rules), (&mut later, &mut plans), not_first);
    assert_eq!((end, later.spent), (Resumed::Over(HERO), vec![]));
    // No water beside the hero: the engine refuses the cast, the points 0.
    let dry = game(p(1, 3), &["t:summon"]);
    let mut refused = turn();
    let end = call(
        (&dry, &rules),
        (&mut refused, &mut plans),
        walk(boat.clone()),
    );
    assert_eq!(
        (end, refused.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // No spell and no mark: the step onto plain water refused, the points 0.
    let plain = game(p(1, 1), &[]);
    let mut unmarked = turn();
    let end = call(
        (&plain, &rules),
        (&mut unmarked, &mut plans),
        walk(boat.clone()),
    );
    assert_eq!(
        (end, unmarked.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
    // A mark no town or Shipyard of the player's builds at (flagged by another since): alike.
    let mut stale = turn();
    let marked = Walk {
        marks: vec![p(1, 0)],
        ..walk(boat)
    };
    let end = call((&plain, &rules), (&mut stale, &mut plans), marked);
    assert_eq!(
        (end, stale.spent),
        (Resumed::Over(HERO), vec![(HERO, ZEROED)])
    );
}

/// The town tests' 4 × 4 map with the sea on (0, 3) and (1, 3), red's T0 on (1, 1) (its spot
/// (0, 3)) with its Shipyard built or not, red's map Shipyard on (3, 2) (its boat tile (1, 3)),
/// red's hero on (0, 2) and `gold` gold; the original computer's slips on (AI-QUIRK-1).
fn harbour(built: bool, gold: u32) -> (GameRuleset, GameState) {
    harbour_of(harbour_rules(0, true), built, gold)
}

/// [`harbour`] on the town fixture whose Shipyard costs `price` gold.
fn dear_harbour(price: u32, built: bool, gold: u32) -> (GameRuleset, GameState) {
    harbour_of(harbour_rules(price, true), built, gold)
}

/// The town fixture's rules, its Shipyard costing `price` gold, the original computer's slips
/// on when `slips` (`computer::tests::with_slips`).
fn harbour_rules(price: u32, slips: bool) -> GameRuleset {
    let mut towns = crate::town::tests::town_pack(false);
    for town in &mut towns.towns {
        for building in &mut town.buildings {
            if building.roles.shipyard && price > 0 {
                building.cost = vec![(crate::tests::key("t:gold"), price)];
            }
        }
    }
    let mut core = crate::town::tests::towns_core_pack(false);
    if slips {
        crate::computer::tests::with_slips(&mut core);
    }
    crate::town::tests::rules_with_adventure(core, &towns, |_| ())
}

/// [`harbour`] on `rules`.
fn harbour_of(rules: GameRuleset, built: bool, gold: u32) -> (GameRuleset, GameState) {
    let mut setup = crate::town::tests::towns_setup(&rules);
    for x in 0..2 {
        setup.map.tiles[12 + x].terrain = TerrainId::from_raw(2);
    }
    let slots = if built {
        h3_towns::SlotSet::EMPTY.with(6)
    } else {
        h3_towns::SlotSet::EMPTY
    };
    setup.towns[0].buildings = h3_towns::BuildingsSetup::Custom {
        built: slots,
        forbidden: h3_towns::SlotSet::EMPTY,
    };
    let mut yard = typed(&rules, "t:shipyard", p(3, 2));
    yard.owner = Some(RED);
    setup.map.objects.push(yard);
    setup.heroes[0].pos = p(0, 2);
    let mut state = GameState::new(&rules, &setup, 9).unwrap();
    state.set_resource(RED, ResourceId::from_raw(0), gold);
    (rules, state)
}

/// The town's T0.
const T0: TownId = TownId::new(0);

// covers: CPU-WLK-007
#[test]
fn the_boat_marks_are_the_towns_spots_with_a_shipyard_built_or_bought_now_and_the_shipyards() {
    let (rules, built) = harbour(true, 10_000);
    assert_eq!(marks(&built, &rules, RED), [p(0, 3), p(1, 3)]);
    let (rules, rich) = harbour(false, 10_000);
    assert_eq!(marks(&rich, &rules, RED), [p(0, 3), p(1, 3)]);
    // A boat's wood and gold, but not the boat's 1 010 left over beside the Shipyard's cost
    // (the tests' wood is their gold; the fixture's Shipyard costs nothing): the town unmarked;
    // its Shipyard built, marked without the test.
    let (rules, short) = harbour(false, 1009);
    assert_eq!(marks(&short, &rules, RED), [p(1, 3)]);
    let (rules, short_built) = harbour(true, 1009);
    assert_eq!(marks(&short_built, &rules, RED), [p(0, 3), p(1, 3)]);
    let (rules, poor) = harbour(true, 999);
    assert_eq!(marks(&poor, &rules, RED), []);
    // A Shipyard of 500 gold: its cost and the boat's left over, or the town unmarked.
    let (rules, dear) = dear_harbour(500, false, 1510);
    assert_eq!(marks(&dear, &rules, RED), [p(0, 3), p(1, 3)]);
    let (rules, short) = dear_harbour(500, false, 1509);
    assert_eq!(marks(&short, &rules, RED), [p(1, 3)]);
    // The blue player marks nothing: neither town nor Shipyard is its.
    assert_eq!(marks(&rich, &rules, PlayerId::new(1)), []);
}

// covers: CPU-WLK-007
#[test]
fn a_boat_mark_s_price_is_the_boat_s_and_an_unbuilt_shipyard_s_by_the_player_s_weights() {
    // Every resource weighs 2: the boat's 1 010 (wood and gold the tests' one resource) at 2 020.
    let price = |built: bool, pos: Pos| {
        let (rules, state) = harbour(built, 10_000);
        let record = Record::default();
        let weights = vec![fixture::tenths(20); rules.core().resources().len()];
        let on_map = state.adventure().hero(HERO).unwrap();
        let details = state.hero(HERO).unwrap();
        let hero = Fighter { on_map, details };
        let valued =
            crate::computer::artifacts::Valued::new(&state, &rules, (&record, &weights), hero);
        let asked = crate::computer::towns::Asked {
            hero: &valued,
            record: &record,
        };
        purchase(asked, pos)
    };
    // The fixture's Shipyard costs nothing: built or not, the boat alone.
    assert_eq!(price(false, p(0, 3)), -2020);
    // One of 500 gold, never built: its cost beside the boat's, whether it can be built or not.
    let (rules, state) = dear_harbour(500, false, 0);
    let record = Record::default();
    let weights = vec![fixture::tenths(20); rules.core().resources().len()];
    let on_map = state.adventure().hero(HERO).unwrap();
    let details = state.hero(HERO).unwrap();
    let hero = Fighter { on_map, details };
    let valued = crate::computer::artifacts::Valued::new(&state, &rules, (&record, &weights), hero);
    let asked = crate::computer::towns::Asked {
        hero: &valued,
        record: &record,
    };
    assert_eq!(purchase(asked, p(0, 3)), -3020);
    assert_eq!(price(true, p(0, 3)), -2020);
    assert_eq!(price(false, p(1, 3)), -2020);
    assert_eq!(price(true, p(2, 2)), -200_000);
}

// covers: CPU-WLK-007, CPU-WLK-006
#[test]
fn without_ai_quirk_1_a_boat_mark_s_price_counts_a_town_only_where_it_makes_boats() {
    // Every resource weighs 2; the Shipyard costs 500 gold, never built.
    let price = |gold: u32, pos: Pos| {
        let (rules, state) = harbour_of(harbour_rules(500, false), false, gold);
        let record = Record::default();
        let weights = vec![fixture::tenths(20); rules.core().resources().len()];
        let on_map = state.adventure().hero(HERO).unwrap();
        let details = state.hero(HERO).unwrap();
        let hero = Fighter { on_map, details };
        let valued =
            crate::computer::artifacts::Valued::new(&state, &rules, (&record, &weights), hero);
        let asked = crate::computer::towns::Asked {
            hero: &valued,
            record: &record,
        };
        purchase(asked, pos)
    };
    // Its cost and the boat's within the treasury: both counted, as read.
    assert_eq!(price(10_000, p(0, 3)), -3020);
    // Not within it: the town makes no boats and nothing else at its spot (as read −3 020).
    assert_eq!(price(0, p(0, 3)), -200_000);
    assert_eq!(price(0, p(1, 3)), -2020);
    // The walk buys where the price was counted: the town's Shipyard first.
    let (rules, state) = harbour_of(harbour_rules(500, false), false, 10_000);
    let mut plans = Plans::default();
    let mut turn = turn();
    let boarding = Walk {
        marks: vec![p(0, 3), p(1, 3)],
        ..walk(vec![node(
            p(0, 3),
            REACHED | BOAT | PLACE | FROM_PLACE,
            300,
        )])
    };
    let build = call((&state, &rules), (&mut turn, &mut plans), boarding);
    assert!(matches!(
        build,
        Resumed::Command(GameCommand::Town(h3_towns::TownCommand::Build {
            town: T0,
            ..
        }))
    ));
}

/// One call after `command` of red's, applied.
fn after(
    (state, rules): (&mut GameState, &GameRuleset),
    (turn, plans): (&mut Turn, &mut Plans),
    command: Resumed,
) -> Resumed {
    let Resumed::Command(command) = command else {
        panic!("not a command")
    };
    fixture::play(state, rules, command);
    let w = turn.walk.take().unwrap();
    call((state, rules), (turn, plans), w)
}

// covers: CPU-WLK-006, CPU-WLK-003
#[test]
fn a_marked_tile_s_boat_is_bought_its_town_s_shipyard_first_then_boarded() {
    let (rules, mut state) = harbour(false, 10_000);
    let mut plans = Plans::default();
    let mut turn = turn();
    let boarding = |pos: Pos| Walk {
        marks: vec![p(0, 3), p(1, 3)],
        ..walk(vec![node(pos, REACHED | BOAT | PLACE | FROM_PLACE, 300)])
    };
    let shipyard = rules
        .towns()
        .town(state.towns().get(T0).unwrap().faction())
        .and_then(|record| record.buildings.iter().position(|b| b.roles.shipyard))
        .and_then(h3_towns::BuildingId::from_index)
        .unwrap();
    let town = |command| Resumed::Command(GameCommand::Town(command));
    let reads = (&state, &rules);
    let build = call(reads, (&mut turn, &mut plans), boarding(p(0, 3)));
    let built = h3_towns::TownCommand::Build {
        town: T0,
        building: shipyard,
    };
    assert_eq!(build, town(built));
    assert_eq!(kept(&turn).phase, Phase::Step);
    let boat = after((&mut state, &rules), (&mut turn, &mut plans), build);
    assert_eq!(boat, town(h3_towns::TownCommand::BuildBoat { town: T0 }));
    let board = after((&mut state, &rules), (&mut turn, &mut plans), boat);
    assert_eq!(board, moving(&[p(0, 3)]));
    let end = after((&mut state, &rules), (&mut turn, &mut plans), board);
    // The boarding leaves no points (no Admiral's Hat): the visit's less 1 is lost (E31 T4e2).
    assert_eq!(state.adventure().hero(HERO).unwrap().movement, 0);
    assert_eq!((end, turn.spent), (Resumed::Over(HERO), vec![]));
    // The map Shipyard's boat tile.
    let (rules, state) = harbour(false, 10_000);
    let mut yard_turn = self::turn();
    let bought = call(
        (&state, &rules),
        (&mut yard_turn, &mut plans),
        boarding(p(1, 3)),
    );
    let yard = GameCommand::Adventure(AdventureCommand::BuildBoat {
        object_type: rules.adventure().object_type_by_key("t:shipyard").unwrap(),
        anchor: p(3, 2),
    });
    assert_eq!(bought, Resumed::Command(yard));
    // Without the gold: the purchase fails, the points 0.
    let (rules, poor) = harbour(true, 0);
    for tile in [p(0, 3), p(1, 3)] {
        let mut failed = self::turn();
        let end = call((&poor, &rules), (&mut failed, &mut plans), boarding(tile));
        assert_eq!(
            (end, failed.spent),
            (Resumed::Over(HERO), vec![(HERO, ZEROED)])
        );
    }
}

// covers: CPU-WLK-008, CPU-WLK-007
#[test]
fn a_replan_reads_the_boat_marks_and_takes_no_node_dearer_by_its_surcharges() {
    let (rules, state) = harbour(true, 10_000);
    let record = start::record(&state, &rules, RED);
    let mut turn = Turn {
        record,
        selected: Some(Selection::of(HERO, Danger::default())),
        ..turn()
    };
    let mut plans = Plans::default();
    // The budget past a day's points: the boat nodes (a boarding takes the day's rest) reached.
    let moved = Walk {
        budget: 32_000,
        destination: goal(p(0, 1), 300, false),
        marks: vec![p(0, 3), p(1, 3)],
        phase: Phase::Moved {
            end: 0,
            last: false,
            ending: Ending::Plain,
            maximum: u32::MAX,
            boat: false,
        },
        ..walk(vec![node(p(0, 2), STEP, 100), node(p(0, 1), STEP, 200)])
    };
    let next = call((&state, &rules), (&mut turn, &mut plans), moved);
    // Nothing better than the town: its path, the boats' nodes skipped.
    let Resumed::Command(_) = next else {
        panic!("{next:?}")
    };
    let destination = kept(&turn).destination.pos;
    assert_ne!(destination, Some(p(0, 3)));
    assert_ne!(destination, Some(p(1, 3)));
}

/// The four ways a rule of a flyer's stop is tested: `ADV-QUIRK-72` on or off, red's seat a
/// computer's or a human's.
const FOUR_WAYS: [(bool, bool); 4] = [(true, false), (true, true), (false, false), (false, true)];

/// The fixture's rules with `ADV-QUIRK-72` on or off (`parks`), its ring a flying hero's.
fn ring_rules(parks: bool) -> GameRuleset {
    fixture::rules_edited("t:faithful", |core| {
        core.artifacts[4].effects = vec![h3_content::HeroEffectDef::Flying { level: 3 }];
        let faithful = crate::tests::key("t:faithful");
        let profile = core.profiles.iter_mut().find(|p| p.key == faithful);
        let quirk = "quirk.adventure.stopped_flight_unguarded".into();
        profile.unwrap().quirks.push((quirk, parks));
    })
}

/// The game of `objects` with red's hero on (0, 0) wearing [`ring_rules`]' ring, red's seat a
/// human's or not, `edit` made.
fn ringed(
    rules: &GameRuleset,
    objects: Vec<ObjectSetup>,
    human: bool,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    fixture::game(rules, objects, |s| {
        s.players[0].human = human;
        s.heroes[0].details.artifacts = Some(HeroArtifactsSetup {
            worn: h3_heroes::wearing(rules.core(), &[fixture::WORN_RING]),
            backpack: Vec::new(),
        });
        edit(s);
    })
}

/// The row from (1, 0) on at these costs, each tile a place.
fn along(costs: &[u16]) -> Vec<Node> {
    (1..)
        .zip(costs)
        .map(|(x, &cost)| node(p(x, 0), STEP, cost))
        .collect()
}

/// An event on `pos` that fires for red's seat, a computer's too, and gives nothing.
fn event_on(rules: &GameRuleset, pos: Pos) -> ObjectSetup {
    ObjectSetup {
        holds: h3_adventure::Holds::Event(Box::new(h3_adventure::EventSetup {
            record: h3_adventure::RewardRecord::default(),
            colours: 1,
            computer: true,
            remove: true,
        })),
        ..object(rules, "t:event", pos)
    }
}

/// `command` of `actor` on `state`.
fn ordered(
    state: &mut GameState,
    rules: &GameRuleset,
    actor: Actor,
    command: GameCommand,
) -> Result<(), crate::GameCommandError> {
    crate::apply(state, rules, actor, command, &mut Vec::new())
}

/// Red's hero's walk along `path` from `state` to its end or its first open decision, in `turn`
/// with `plans`: its commands.
fn walked(
    (state, rules): (&mut GameState, &GameRuleset),
    (turn, plans): (&mut Turn, &mut Plans),
    path: Vec<Node>,
) -> Vec<GameCommand> {
    let mut told = Vec::new();
    let mut resumed = call((state, rules), (turn, plans), walk(path));
    while let Resumed::Command(command) = resumed {
        told.push(command.clone());
        ordered(state, rules, Actor::Player(RED), command).unwrap();
        let w = turn.walk.take().unwrap();
        resumed = call((state, rules), (turn, plans), w);
    }
    assert_eq!(resumed, Resumed::Over(HERO));
    told
}

/// The hero's tile, and whether red has an open decision.
fn stands(state: &GameState) -> (Pos, bool) {
    let hero = state.adventure().hero(HERO).unwrap();
    (hero.pos, state.has_decision(RED))
}

// covers: CPU-WLK-003, ADV-MOV-016, ADV-MON-006
#[test]
fn a_flyer_s_walk_goes_on_past_the_tiles_a_monster_guards() {
    // The monster on (3, 1) guards (2, 0) to (4, 0). With `ADV-QUIRK-72` the walk stops on each
    // of the three by a `FlyTo` along its next stretch and goes on, to its last step; without it
    // the first of them is the guard's fight and the walk's end, its plan dropped. Whoever holds
    // the seat.
    let kept_plan = Plan {
        destination: p(5, 0),
        beyond: 0,
        must_go: true,
    };
    let step = |x| fixture::walk(&[p(x, 0)]);
    for (parks, human) in FOUR_WAYS {
        let rules = ring_rules(parks);
        let mut state = ringed(&rules, vec![monster(&rules, p(3, 1))], human, |_| {});
        let (mut turn, mut plans) = (turn(), Plans::default());
        plans.set(HERO, Some(kept_plan));
        let path = along(&[100, 200, 300, 400, 500]);
        let told = walked((&mut state, &rules), (&mut turn, &mut plans), path);
        if parks {
            let past = |x| flying(&[p(x, 0), p(x + 1, 0)], 0);
            assert_eq!(told, [step(1), past(2), past(3), past(4), step(5)]);
            assert_eq!(stands(&state), (p(5, 0), false));
            assert_eq!(plans.get(HERO), Some(kept_plan));
        } else {
            assert_eq!(told, [step(1), step(2)]);
            assert_eq!(stands(&state), (p(2, 0), true));
            assert_eq!(plans.get(HERO), None);
        }
    }
}

// covers: CPU-WLK-003, CPU-WLK-011, ADV-MOV-016
#[test]
fn a_flight_past_a_monster_is_paid_by_the_points_less_the_overlay() {
    // The guarded (2, 0) and the next stretch, two steps to the next place: 300 points. With 299
    // left of the hero's own by the overlay (the state's paying all) the stretch is not paid: the
    // guard's fight, no flight past it.
    let rules = ring_rules(true);
    let state = ringed(&rules, vec![monster(&rules, p(3, 1))], false, |s| {
        s.heroes[0].pos = p(1, 0);
    });
    let points = state.adventure().hero(HERO).unwrap().movement;
    let path = || {
        let mut path = along(&[100, 200, 300, 400])[1..].to_vec();
        path[1].marks = REACHED;
        path
    };
    let past = Resumed::Command(flying(&[p(2, 0), p(3, 0), p(4, 0)], 0));
    for (left, next) in [
        (points, past.clone()),
        (300, past),
        (299, moving(&[p(2, 0)])),
    ] {
        let (mut turn, mut plans) = (turn(), Plans::default());
        turn.spend(HERO, points - left);
        let mut walk = walk(path());
        walk.before = 100;
        let told = call((&state, &rules), (&mut turn, &mut plans), walk);
        assert_eq!(told, next, "{left}");
    }
}

// covers: CPU-WLK-003, CPU-WLK-011, ADV-MOV-005, ADV-MOV-016
#[test]
fn a_flight_past_a_monster_is_one_the_engine_s_points_pay_too() {
    // A diagonal onto the guarded (2, 0), then a path of 40. With 141 points left the diagonal
    // costs the straight 100 and the 41 pay the path; with the state's 180 it costs 141 and the 39
    // do not. Where the overlay leaves the 141 of them the engine would refuse the flight: the
    // guard's fight.
    let rules = ring_rules(true);
    let mut state = ringed(&rules, vec![monster(&rules, p(3, 1))], false, |s| {
        s.heroes[0].pos = p(0, 3);
        for at in [p(0, 3), p(0, 4), p(2, 0), p(3, 0)] {
            s.map.tiles[usize::from(at.y * 12 + at.x)].road = Some(RoadId::from_raw(1));
        }
    });
    // The day's 1500 less three steps of 40 and twelve of 100.
    let way = [(0, 4), (0, 3), (0, 4), (1, 4), (1, 3), (1, 2)];
    let to_and_fro = [(1, 1), (1, 2)].into_iter().cycle().take(9);
    for (x, y) in way.into_iter().chain(to_and_fro) {
        fixture::play(&mut state, &rules, fixture::walk(&[p(x, y)]));
    }
    let hero = state.adventure().hero(HERO).unwrap();
    assert_eq!((hero.pos, hero.movement), (p(1, 1), 180));
    let past = flying(&[p(2, 0), p(3, 0)], 0);
    let red = Actor::Player(RED);
    assert!(ordered(&mut state.clone(), &rules, red, past).is_err());
    let path = vec![node(p(2, 0), STEP, 50), node(p(3, 0), STEP, 90)];
    for left in [180, 141] {
        let (mut turn, mut plans) = (turn(), Plans::default());
        turn.spend(HERO, 180 - left);
        let told = call(
            (&state, &rules),
            (&mut turn, &mut plans),
            walk(path.clone()),
        );
        assert_eq!(told, moving(&[p(2, 0)]), "{left}");
    }
}

// covers: CPU-WLK-003, ADV-MOV-016
#[test]
fn a_flyer_beside_a_monster_takes_the_pile_there_unattacked() {
    // The pile on (3, 0) is visited from the guarded (2, 0): a walk to it ends there with its
    // visit, so the stop is a walk's one step on, the first open tile around (2, 0). In a pocket
    // (no tile around to stop on) the move that visits the pile from (2, 0), which enters no
    // guarded tile last. A pocket whose next node is a jump: the guard's fight.
    let rules = ring_rules(true);
    let path = |place: bool| {
        let mut path = along(&[100, 200, 300]);
        path[2].marks |= STOP;
        if !place {
            path[0].marks = REACHED | FROM_PLACE;
        }
        path
    };
    let objects = || vec![monster(&rules, p(3, 1)), object(&rules, "t:pile", p(3, 0))];
    let step = |x| fixture::walk(&[p(x, 0)]);
    let mut state = ringed(&rules, objects(), false, |_| {});
    let (mut turn, mut plans) = (turn(), Plans::default());
    let told = walked((&mut state, &rules), (&mut turn, &mut plans), path(true));
    assert_eq!(told, [step(1), flying(&[p(2, 0), p(1, 0)], 0), step(3)]);
    assert_eq!(stands(&state), (p(2, 0), false));
    let pocket = || {
        let mut objects = objects();
        objects.extend([p(1, 0), p(1, 1), p(2, 1)].map(blocker));
        ringed(&rules, objects, false, |_| {})
    };
    let mut state = pocket();
    let mut turn = self::turn();
    let told = walked((&mut state, &rules), (&mut turn, &mut plans), path(false));
    assert_eq!(told, [fixture::walk(&[p(1, 0), p(2, 0), p(3, 0)])]);
    assert_eq!(stands(&state), (p(2, 0), false));
    assert!(state.adventure().is_removed(1), "the pile taken");
    // What follows the move is what the visited tile gives (CPU-ART-015), not the tile before it:
    // a pile's artifacts would be arranged, a beaten hero's are not.
    for pile in [true, false] {
        let mut objects = vec![monster(&rules, p(3, 1))];
        objects.extend(pile.then(|| object(&rules, "t:pile", p(3, 0))));
        objects.extend([p(1, 0), p(1, 1), p(2, 1)].map(blocker));
        let state = ringed(&rules, objects, false, |s| {
            s.players[1].human = false;
            if !pile {
                s.heroes[1].pos = p(3, 0);
            }
        });
        let mut turn = self::turn();
        let next = call((&state, &rules), (&mut turn, &mut plans), walk(path(false)));
        assert_eq!(next, moving(&[p(1, 0), p(2, 0), p(3, 0)]), "{pile}");
        assert_eq!(kept(&turn).held.as_ref().unwrap().arranges, pile);
    }
    let mut state = pocket();
    let mut turn = self::turn();
    let mut jump = path(false);
    jump[2] = node(p(9, 9), STEP, 300);
    let told = walked((&mut state, &rules), (&mut turn, &mut plans), jump);
    assert_eq!(told, [fixture::walk(&[p(1, 0), p(2, 0)])]);
    assert_eq!(stands(&state), (p(2, 0), true));
}

/// The rules of `faithful`'s flights: [`ring_rules`] with the original computer's moves into the
/// fog (`ADV-QUIRK-89`) and the flight that reads the hidden (`ADV-QUIRK-15`).
fn fog_rules() -> GameRuleset {
    flight_rules(true)
}

/// [`fog_rules`], AI-QUIRK-1's flag as `slips` says.
fn flight_rules(slips: bool) -> GameRuleset {
    fixture::rules_edited("t:faithful", |core| {
        core.artifacts[4].effects = vec![h3_content::HeroEffectDef::Flying { level: 3 }];
        let faithful = crate::tests::key("t:faithful");
        let profile = core.profiles.iter_mut().find(|p| p.key == faithful);
        profile.unwrap().quirks.extend(
            [
                "quirk.adventure.stopped_flight_unguarded",
                "quirk.adventure.computer_moves_into_the_fog",
                "quirk.adventure.flight_reads_hidden",
            ]
            .map(|quirk| (quirk.into(), true)),
        );
        if !slips {
            crate::computer::tests::without_slips(core);
        }
    })
}

// covers: CPU-WLK-003, ADV-MOV-015, ADV-MOV-016
#[test]
fn a_flyer_s_stop_beside_a_monster_in_the_fog_is_no_tile_only_flown_over() {
    // The second review's cases. Red's hero flies down the diagonal over water to (h, h), a tile
    // red has not explored with a monster beside it. Along a next stretch that ends on a tile it
    // has, the whole is a flight over what red knows (`ADV-QUIRK-15`), (h, h) only flown over; so
    // too for a step to an explored tile around. The stop then goes with a step to a hidden one,
    // for which the original's computer flies into the fog (ADV-MOV-015) and may stop there. A: on
    // over the hidden tiles to a third hero's sight. B: a pile visited from (h, h).
    let rules = fog_rules();
    let game = |objects: Vec<ObjectSetup>| {
        ringed(&rules, objects, false, |s| {
            let row = |y| {
                (0..12).map(move |x| {
                    if x == y && (1..4).contains(&x) {
                        '~'
                    } else {
                        '.'
                    }
                })
            };
            let rows: Vec<alloc::string::String> = (0..12).map(|y| row(y).collect()).collect();
            let rows: Vec<&str> = rows.iter().map(|row| &**row).collect();
            ground(s, &rows);
            s.heroes[1].pos = p(11, 0);
            let mut third = s.heroes[0].clone();
            (third.pos, third.details) = (p(11, 11), Default::default());
            s.heroes.push(third);
        })
    };
    let bare = game(vec![]);
    let seen = |x: u16| bare.adventure().is_explored(RED, p(x, x));
    let h = (1..12).find(|&x| !seen(x)).unwrap();
    let shore = (h..12).find(|&x| seen(x)).unwrap();
    assert!(h > 3 && shore > h + 1, "{h} {shore}");
    let beside = || monster(&rules, p(h + 1, h - 1));
    let pile = object(&rules, "t:pile", p(h + 1, h + 1));
    for (objects, places, last) in [
        (vec![beside()], h, shore + 1),
        (vec![beside(), pile], h + 1, h + 1),
    ] {
        let visits = objects.len() > 1;
        let mut state = game(objects);
        let path: Vec<Node> = (1..=last)
            .map(|x| {
                let place = x == h || x >= if visits { places } else { shore };
                let entrance = visits && x == last;
                let marks = REACHED
                    | (u32::from(place) * PLACE)
                    | (u32::from(entrance) * STOP)
                    | (u32::from(x == 1) * FROM_PLACE);
                node(p(x, x), marks, x * 141)
            })
            .collect();
        let (mut turn, mut plans) = (turn(), Plans::default());
        let told = walked((&mut state, &rules), (&mut turn, &mut plans), path);
        // The first command stops on (h, h), its one tile past it hidden, never flown.
        let GameCommand::Adventure(AdventureCommand::FlyTo { path, stop, .. }) = &told[0] else {
            panic!("{told:?}")
        };
        let stop = usize::try_from(*stop).unwrap();
        assert_eq!((path[stop], path.len()), (p(h, h), stop + 2), "{told:?}");
        assert!(!bare.adventure().is_explored(RED, path[stop + 1]));
        // Every command taken (`walked` unwraps each), the walk at its end, no fight.
        let end = if visits { p(h, h) } else { p(last, last) };
        assert_eq!(stands(&state), (end, false), "{told:?}");
        assert!(!visits || state.adventure().is_removed(1), "{told:?}");
    }
}

// covers: CPU-WLK-003, CPU-TRN-007, ADV-MOV-016
#[test]
fn the_fair_variant_s_flight_past_a_monster_names_no_hidden_tile() {
    // One stretch along the row, right to left, to its last explored tile, a monster beside it,
    // the next node hidden: the faithful variant names it as the rest of the path; the fair one,
    // which knows of it no more than a guess, the first tile around that red has explored, past
    // the hidden ones that come before it. Where obstacles close each of those, the faithful one
    // goes on as before, and the fair one asks no hidden tile around either: the guard's fight.
    let rules = fog_rules();
    let place = |s: &mut GameSetup| (s.heroes[0].pos, s.heroes[1].pos) = (p(11, 0), p(11, 11));
    let bare = ringed(&rules, vec![], false, place);
    let seen = |x: u16| bare.adventure().is_explored(RED, p(x, 0));
    let x = (0..11).rev().find(|&x| !seen(x)).unwrap() + 1;
    let open = ringed(&rules, vec![monster(&rules, p(x, 1))], false, place);
    let mut objects = vec![monster(&rules, p(x, 1))];
    objects.extend([p(x + 1, 0), p(x + 1, 1)].map(blocker));
    let pocket = ringed(&rules, objects, false, place);
    let row: Vec<Pos> = (x..11).rev().map(|x| p(x, 0)).collect();
    for (state, fog, next) in [
        (&open, SearchFog::Computer, Some(p(x - 1, 0))),
        (&open, SearchFog::Human, Some(p(x + 1, 0))),
        (&pocket, SearchFog::Computer, Some(p(x - 1, 0))),
        (&pocket, SearchFog::Human, None),
    ] {
        let mut path: Vec<Node> = (row.iter().zip(1_u16..))
            .map(|(&pos, n)| node(pos, REACHED, n * 100))
            .collect();
        path[row.len() - 1].marks |= PLACE;
        path.extend([1, 2].map(|on| node(p(x - on, 0), STEP, (11 - x + on) * 100)));
        let (mut turn, mut plans) = (turn(), Plans::default());
        let kept = (&mut turn, &mut plans);
        let told = call_in(fog, (state, &rules), kept, walk(path));
        let stop = u32::try_from(row.len() - 1).unwrap();
        let command = match next {
            Some(next) => flying(&[&row[..], &[next]].concat(), stop),
            None => fixture::walk(&row),
        };
        assert_eq!(told, Resumed::Command(command), "{fog:?} {next:?}");
    }
}

/// Red's day by the policy ([`crate::computer::choose`]), each command taken, until its hero is
/// across the strait, on column 9 or past it, or the turn's end: its commands.
fn to_the_far_shore(
    (state, rules): (&mut GameState, &GameRuleset),
    (memory, rng): (&mut Memory, &mut Rng),
) -> Vec<GameCommand> {
    let mut told = Vec::new();
    while told.last() != Some(&GameCommand::EndTurn) && stands(state).0.x < 9 {
        let command = crate::computer::choose(state, rules, RED, memory, rng).unwrap();
        ordered(state, rules, Actor::Player(RED), command.clone()).unwrap();
        told.push(command);
    }
    told
}

// covers: CPU-WLK-003, ADV-MOV-009
#[test]
fn a_flight_over_a_monster_on_the_water_beside_the_shore_crosses_as_the_original_s() {
    // E12 decision 95 (the search's 0x56ACF2, the step's 0x481C44; the independent review's case):
    // the monster on the strait's first water tile, on the straight way. With AI-QUIRK-1's flag on
    // a computer's seat the hero is across on the first day; else it stands on the shore, no
    // command refused, each day its search gives the same path.
    for (slips, human) in [(true, false), (true, true), (false, false), (false, true)] {
        let rules = flight_rules(slips);
        let mut state = ringed(&rules, vec![monster(&rules, p(6, 5))], human, |s| {
            ground(s, &["......~~~..."; 12]);
            (s.heroes[0].pos, s.heroes[1].pos) = (p(4, 5), p(10, 5));
        });
        let (mut memory, mut rng) = (Memory::new(), stream());
        let mut day =
            |state: &mut GameState| to_the_far_shore((state, &rules), (&mut memory, &mut rng));
        let ashore = fixture::walk(&[p(5, 5)]);
        let row: Vec<Pos> = (6..=9).map(|x| p(x, 5)).collect();
        if slips && !human {
            assert_eq!(day(&mut state), [ashore, fixture::walk(&row)]);
            assert_eq!(stands(&state), (p(9, 5), false));
            continue;
        }
        assert_eq!(day(&mut state), [ashore, GameCommand::EndTurn]);
        let blue = Actor::Player(PlayerId::new(1));
        ordered(&mut state, &rules, blue, GameCommand::EndTurn).unwrap();
        assert_eq!(day(&mut state), [GameCommand::EndTurn]);
    }
}

// covers: CPU-WLK-003, ADV-MOV-009
#[test]
fn a_flight_over_a_derelict_ship_s_water_crosses_as_the_original_s_or_ends_the_walk() {
    // The original's search and its step fly over the water tile an entered object lies on
    // (0x56AF27, 0x481C44); the engine lets its computer alone (E12 T47, `ADV-QUIRK-92`). Red's
    // hero flies for blue's at the strait's other end, the ship on the way: with AI-QUIRK-1's flag
    // on a computer's seat it is across on the first day. Where the engine closes the tile (D-46:
    // the flag off, a human's seat) it refuses the stretch: the walk ends with the points 0, no
    // command refused (E12 T45's sweep). The next day it goes on where the search has another path,
    // blue's hero gone down the shore; where it has the same one the hero stands again.
    let way = [p(6, 5), p(7, 4), p(8, 3), p(9, 2)];
    let ways = [(true, false), (true, true), (false, false), (false, true)];
    for ((slips, human), gone) in ways.into_iter().flat_map(|w| [(w, true), (w, false)]) {
        let rules = flight_rules(slips);
        let ship = object(&rules, "t:bank", way[1]);
        let mut state = ringed(&rules, vec![ship], human, |s| {
            ground(s, &["......~~~..."; 12]);
            (s.heroes[0].pos, s.heroes[1].pos) = (p(4, 5), p(10, 1));
        });
        let (mut memory, mut rng) = (Memory::new(), stream());
        let mut day =
            |state: &mut GameState| to_the_far_shore((state, &rules), (&mut memory, &mut rng));
        let first = day(&mut state);
        let explored = |&pos: &Pos| state.adventure().is_explored(RED, pos);
        assert!(way.iter().all(explored));
        let ashore = fixture::walk(&[p(5, 5)]);
        if slips && !human {
            assert_eq!(first, [ashore, fixture::walk(&way)]);
            continue;
        }
        assert_eq!(first, [ashore, GameCommand::EndTurn]);
        let blue = Actor::Player(PlayerId::new(1));
        let away = AdventureCommand::MoveHero {
            hero: HeroId::new(1),
            path: (2..=5).map(|y| p(10, y)).collect(),
        };
        if gone {
            ordered(&mut state, &rules, blue, GameCommand::Adventure(away)).unwrap();
        }
        ordered(&mut state, &rules, blue, GameCommand::EndTurn).unwrap();
        let refused = ordered(&mut state, &rules, Actor::Player(RED), fixture::walk(&way));
        assert!(refused.is_err());
        let next = day(&mut state);
        if gone {
            let row: Vec<Pos> = (6..=9).map(|x| p(x, 5)).collect();
            assert_eq!(next, [fixture::walk(&row)]);
        } else {
            assert_eq!(next, [GameCommand::EndTurn]);
        }
    }
}

// covers: CPU-WLK-003, CPU-TRN-007, ADV-MOV-009, ADV-MOV-016
#[test]
fn the_fair_variant_flies_over_no_derelict_ship_s_water() {
    // What the rules give the original's computer alone, only its faithful variant asks for. The
    // ship on (3, 0): the flight over it whole; the fair walk ends before it. A monster beside
    // (2, 0): the stretch onto it is named with the rest of the path over the ship; the fair one
    // with a step to a tile around.
    let rules = fog_rules();
    let ship = || object(&rules, "t:bank", p(3, 0));
    let on = |objects| ringed(&rules, objects, false, |s| ground(s, &["...~........"; 12]));
    let path = |from: u16| {
        let costs = (from..=4).map(|x| (x, (x - from + 1) * 100));
        let mut path: Vec<Node> = costs.map(|(x, cost)| node(p(x, 0), STEP, cost)).collect();
        let over = path.len() - 2;
        path[over].marks = REACHED | FLY | FROM_PLACE;
        path
    };
    let row = |from: u16, to: u16| (from..=to).map(|x| p(x, 0)).collect::<Vec<_>>();
    for (fog, original) in [(SearchFog::Computer, true), (SearchFog::Human, false)] {
        let (mut turn, mut plans) = (turn(), Plans::default());
        let mut open = on(vec![ship()]);
        fixture::play(&mut open, &rules, fixture::walk(&row(1, 2)));
        let next = call_in(fog, (&open, &rules), (&mut turn, &mut plans), walk(path(3)));
        let ended = (Resumed::Over(HERO), vec![(HERO, ZEROED)]);
        let expected = if original {
            (moving(&row(3, 4)), vec![])
        } else {
            ended
        };
        assert_eq!((next, turn.spent), expected);
        let beside = on(vec![ship(), monster(&rules, p(2, 1))]);
        let mut turn = self::turn();
        let mut path = path(1);
        path[0].marks = REACHED | FROM_PLACE;
        let next = call_in(fog, (&beside, &rules), (&mut turn, &mut plans), walk(path));
        let Resumed::Command(GameCommand::Adventure(AdventureCommand::FlyTo {
            path, stop, ..
        })) = next
        else {
            panic!("{next:?}")
        };
        assert_eq!((stop, &path[..2]), (1, &row(1, 2)[..]));
        assert_eq!(path[2..] == row(3, 4), original, "{path:?}");
        assert!(
            original || (path.len() == 3 && path[2] != p(3, 0)),
            "{path:?}"
        );
    }
}

// covers: CPU-WLK-003, CPU-WLK-011, ADV-MOV-009, ADV-MOV-016
#[test]
fn a_flight_past_a_monster_and_over_a_ship_s_water_is_paid_by_the_points_less_the_overlay() {
    // The monster beside (2, 0), the ship on (3, 0): the flight stopped on (2, 0) and on over the
    // ship to (4, 0) costs 400. With 399 left of the hero's own by the overlay it is not paid,
    // though the state's points pay it; what refuses it then is every other player's rule, the
    // closed water (E12 T47), so a step to a tile around stands for the next stretch, at 300; with
    // 299 none is paid: the guard's fight.
    let rules = fog_rules();
    let objects = vec![object(&rules, "t:bank", p(3, 0)), monster(&rules, p(2, 1))];
    let state = ringed(&rules, objects, false, |s| {
        ground(s, &["...~........"; 12]);
    });
    let points = state.adventure().hero(HERO).unwrap().movement;
    let mut path = along(&[100, 200, 300, 400]);
    path[0].marks = REACHED | FROM_PLACE;
    path[2].marks = REACHED | FLY | FROM_PLACE;
    let row: Vec<Pos> = (1..=4).map(|x| p(x, 0)).collect();
    let told = |left| {
        let (mut turn, mut plans) = (turn(), Plans::default());
        turn.spend(HERO, points - left);
        let kept = (&mut turn, &mut plans);
        call((&state, &rules), kept, walk(path.clone()))
    };
    let over = Resumed::Command(flying(&row, 1));
    assert_eq!([told(points), told(400)], [over.clone(), over]);
    let Resumed::Command(GameCommand::Adventure(AdventureCommand::FlyTo {
        path: around,
        stop,
        ..
    })) = told(399)
    else {
        panic!("no step to a tile around")
    };
    assert_eq!((&around[..2], around.len(), stop), (&row[..2], 3, 1));
    assert_ne!(around[2], p(3, 0));
    assert_eq!(told(299), moving(&row[..2]));
}

// covers: CPU-WLK-003, CPU-TRN-007, ADV-MOV-009
#[test]
fn a_player_s_world_holds_what_a_computer_s_flight_over_water_reads() {
    // Red's world of the game (its seat, the ship's or the monster's object and the water under it
    // rebuilt) answers a flight over that water as the game does: the original's alone, on a
    // computer's seat; so the fair variant, which plays on it, ends its walk before the water.
    let rules = fog_rules();
    for kind in ["t:bank", "t:monster"] {
        for human in [false, true] {
            let objects = match kind {
                "t:monster" => vec![monster(&rules, p(3, 0))],
                _ => vec![object(&rules, kind, p(3, 0))],
            };
            let state = ringed(&rules, objects, human, |s| {
                ground(s, &["...~........"; 12]);
                s.heroes[0].pos = p(2, 0);
            });
            let world = state.world(&rules, RED, 3);
            let mut path = vec![node(p(3, 0), STEP, 100), node(p(4, 0), STEP, 200)];
            path[0].marks = REACHED | FLY | FROM_PLACE;
            for (game, fog) in [
                (&state, SearchFog::Computer),
                (&world, SearchFog::Computer),
                (&state, SearchFog::Human),
                (&world, SearchFog::Human),
            ] {
                let (mut turn, mut plans) = (turn(), Plans::default());
                let kept = (&mut turn, &mut plans);
                let next = call_in(fog, (game, &rules), kept, walk(path.clone()));
                let flown = !human && fog == SearchFog::Computer;
                let expected = if flown {
                    moving(&[p(3, 0), p(4, 0)])
                } else {
                    Resumed::Over(HERO)
                };
                assert_eq!(next, expected, "{kind} {human} {fog:?}");
            }
        }
    }
}

// covers: CPU-WLK-003, ADV-MOV-011
#[test]
fn an_event_on_a_flight_s_way_books_nothing_of_the_stretch_s_end() {
    // A stretch over the event on (1, 0) and on to the pile on (3, 0): the engine's move ends on
    // the event's tile, so no visit is booked there; the walk goes on from it to the pile.
    let rules = ring_rules(true);
    let objects = vec![event_on(&rules, p(1, 0)), object(&rules, "t:pile", p(3, 0))];
    let mut state = ringed(&rules, objects, false, |_| {});
    let kept_plan = Plan {
        destination: p(3, 0),
        beyond: 0,
        must_go: true,
    };
    let (mut turn, mut plans) = (turn(), Plans::default());
    plans.set(HERO, Some(kept_plan));
    let mut path = along(&[100, 200, 300]);
    for node in &mut path[..2] {
        node.marks = REACHED | FROM_PLACE;
    }
    path[2].marks |= STOP;
    let whole = fixture::walk(&[p(1, 0), p(2, 0), p(3, 0)]);
    let first = call((&state, &rules), (&mut turn, &mut plans), walk(path));
    assert_eq!(first, Resumed::Command(whole.clone()));
    let Phase::Moved { end, ending, .. } = kept(&turn).phase else {
        panic!("not moved")
    };
    assert_eq!((end, ending), (0, Ending::Plain));
    ordered(&mut state, &rules, Actor::Player(RED), whole).unwrap();
    assert_eq!(stands(&state), (p(1, 0), false));
    let w = turn.walk.take().unwrap();
    let second = call((&state, &rules), (&mut turn, &mut plans), w);
    assert_eq!(second, Resumed::Command(fixture::walk(&[p(2, 0), p(3, 0)])));
    assert_eq!(plans.get(HERO), Some(kept_plan));
}

// covers: CPU-WLK-003, ADV-MOV-011, ADV-MOV-016
#[test]
fn a_flyer_s_stop_on_an_event_beside_a_monster_is_a_guard_s_end() {
    // An event ends any walk on its tile, its guard first, so no walk is stopped on the tile: the
    // guard's fight, the plan dropped (the original's computer goes on unattacked). So too where
    // it ends a stretch on the way; beside no monster the walk goes on from its tile.
    let rules = ring_rules(true);
    let step = |x| fixture::walk(&[p(x, 0)]);
    let both = fixture::walk(&[p(1, 0), p(2, 0)]);
    let past = |x| flying(&[p(x, 0), p(x + 1, 0)], 0);
    let through = vec![both.clone(), past(2), past(3), step(4)];
    for (horde, on, place, commands, end) in [
        // On the event's tile, a place.
        (
            p(3, 1),
            p(2, 0),
            true,
            vec![step(1), step(2)],
            (p(2, 0), true),
        ),
        // On its way over the event's tile, guarded or not.
        (p(2, 1), p(1, 0), false, vec![both], (p(1, 0), true)),
        (p(3, 1), p(1, 0), false, through, (p(4, 0), true)),
    ] {
        let objects = vec![monster(&rules, horde), event_on(&rules, on)];
        let mut state = ringed(&rules, objects, false, |_| {});
        let (mut turn, mut plans) = (turn(), Plans::default());
        let mut path = along(&[100, 200, 300, 400]);
        if !place {
            path[0].marks &= !PLACE;
        }
        let told = walked((&mut state, &rules), (&mut turn, &mut plans), path);
        assert_eq!(told, commands, "{horde:?} {on:?}");
        assert_eq!(stands(&state), end, "{horde:?} {on:?}");
    }
}

// covers: CPU-WLK-003, ADV-MON-006
#[test]
fn a_flight_that_leaves_no_points_or_too_few_for_the_next_is_a_guard_s_end() {
    // From 200 points: 100 left on (1, 0), then the step onto the guarded (2, 0) leaves none
    // (0x481198), though the search's next cost (the same) is not more than the 100 before it:
    // not the walk's last step, but the guard's fight.
    let rules = ring_rules(true);
    let start = ringed(&rules, vec![monster(&rules, p(3, 1))], false, |_| {});
    let own = start.adventure().hero(HERO).unwrap().movement;
    let step = |x| fixture::walk(&[p(x, 0)]);
    let guards_end = |turn: &Turn| {
        matches!(
            kept(turn).phase,
            Phase::Moved {
                last: false,
                ending: Ending::Guard,
                ..
            }
        )
    };
    let mut state = start.clone();
    let mut plans = Plans::default();
    let mut spent = Turn {
        spent: vec![(HERO, own - 200)],
        ..turn()
    };
    let path = along(&[100, 200, 200, 200]);
    let first = call((&state, &rules), (&mut spent, &mut plans), walk(path));
    assert_eq!(first, Resumed::Command(step(1)));
    ordered(&mut state, &rules, Actor::Player(RED), step(1)).unwrap();
    let w = spent.walk.take().unwrap();
    let second = call((&state, &rules), (&mut spent, &mut plans), w);
    assert_eq!(second, Resumed::Command(step(2)));
    assert!(guards_end(&spent));
    // A next stretch the hero's points do not pay (back and forth beside the monster, 100 a step
    // where the search priced none): no walk along it, so the move.
    let mut path = along(&[100, 200]);
    path.extend((0..20).map(|n| node(p(3 + n % 2, 0), REACHED, 200)));
    path.last_mut().unwrap().marks |= PLACE;
    let mut state = start;
    let mut turn = turn();
    let told = walked((&mut state, &rules), (&mut turn, &mut plans), path);
    assert_eq!(told, [step(1), step(2)]);
    assert_eq!(stands(&state), (p(2, 0), true));
}

// covers: ADV-MOV-016, ADV-MOV-013, GAM-DEC-014
#[test]
fn a_flight_with_its_stop_is_any_player_s_never_listed_and_leaves_what_the_walk_s_stop_leaves() {
    let red = Actor::Player(RED);
    let row: Vec<Pos> = (1..=5).map(|x| p(x, 0)).collect();
    for (parks, human) in FOUR_WAYS {
        let rules = ring_rules(parks);
        let start = ringed(&rules, vec![monster(&rules, p(3, 1))], human, |_| {});
        assert!(legal_commands(&start, &rules, red).iter().all(|command| {
            !matches!(
                command,
                GameCommand::Adventure(AdventureCommand::FlyTo { .. })
            )
        }));
        for (stop, &tile) in (0..).zip(&row[..4]) {
            // The walk, the host's steps, its stop; or the one command: the same state, a guard's
            // visit open only without `ADV-QUIRK-72`.
            let mut walked = start.clone();
            let far = GameCommand::Adventure(AdventureCommand::Walk {
                hero: HERO,
                path: row.clone(),
            });
            ordered(&mut walked, &rules, red, far).unwrap();
            for _ in 0..stop {
                let step = GameCommand::System(crate::SystemCommand::Step { player: RED });
                ordered(&mut walked, &rules, Actor::System, step).unwrap();
            }
            let answer = GameCommand::Answer(crate::Answer::Stop);
            ordered(&mut walked, &rules, red, answer).unwrap();
            let mut flown = start.clone();
            ordered(&mut flown, &rules, red, flying(&row, stop)).unwrap();
            assert_eq!(flown.state_hash(), walked.state_hash());
            assert_eq!(flown, walked);
            assert_eq!(stands(&flown), (tile, !parks && stop > 0));
        }
        // No stop at the path's end; nothing changes.
        let mut refused = start.clone();
        let error = AdventureCommandError::NoStop { step: 1 };
        assert_eq!(
            ordered(&mut refused, &rules, red, flying(&row[..2], 1)),
            Err(crate::GameCommandError::Adventure(error))
        );
        assert_eq!(refused, start);
    }
}

// covers: CPU-WLK-003, ADV-MOV-009, ADV-MOV-016
#[test]
fn no_hero_is_ever_left_in_mid_flight() {
    // `ADV-QUIRK-91` (A-76): over water, a blocked tile and water again to (4, 0), 100 a step as
    // the engine takes it, 90 as the search priced it. Whatever its points, the walk makes the
    // whole flight or none of it, the points then 0 where the original's hero stays over the
    // tile it could not leave (0x480864); and no command ends in between.
    let rows = [".~.~..", "......", "......", "......", "......"];
    let row: Vec<Pos> = (1..=5).map(|x| p(x, 0)).collect();
    let red = Actor::Player(RED);
    for (parks, human) in FOUR_WAYS {
        let rules = ring_rules(parks);
        let state = ringed(&rules, vec![blocker(p(2, 0))], human, |s| ground(s, &rows));
        let own = state.adventure().hero(HERO).unwrap().movement;
        let flight = || {
            let marks = [FROM_PLACE, 0, 0, PLACE, PLACE | FROM_PLACE];
            let costs = [90, 180, 270, 360, 450];
            let path = row.iter().zip(costs).zip(marks);
            path.map(|((&pos, cost), marks)| node(pos, REACHED | FLY | marks, cost))
                .collect()
        };
        let (mut flew, mut stayed) = (0, 0);
        for points in (0..=600).step_by(10) {
            let mut turn = Turn {
                spent: vec![(HERO, own - points)],
                ..turn()
            };
            let mut plans = Plans::default();
            match call((&state, &rules), (&mut turn, &mut plans), walk(flight())) {
                Resumed::Command(command) => {
                    let mut moved = state.clone();
                    ordered(&mut moved, &rules, red, command).unwrap();
                    assert_eq!(stands(&moved).0, p(4, 0));
                    assert!(points >= 400);
                    flew += 1;
                }
                over => {
                    assert_eq!(over, Resumed::Over(HERO));
                    assert_eq!(turn.spent, [(HERO, ZEROED)]);
                    assert!(points < 400);
                    stayed += 1;
                }
            }
        }
        assert_eq!((flew, stayed), (21, 40));
        // A move that ends over the water or the blocked tile is refused, a flight's stop there
        // goes on to the shore.
        for (stop, step) in (0..3).zip(0..) {
            let mut refused = state.clone();
            let error = AdventureCommandError::NoStop { step };
            assert_eq!(
                ordered(&mut refused, &rules, red, fixture::walk(&row[..=step])),
                Err(crate::GameCommandError::Adventure(error))
            );
            assert_eq!(refused, state);
            let mut flown = state.clone();
            ordered(&mut flown, &rules, red, flying(&row, stop)).unwrap();
            assert_eq!(stands(&flown).0, p(4, 0));
        }
    }
}

/// The jumps' fixture with winged red on the entrance of a well not visited from above on
/// (1, 2), a pile on (2, 1).
fn perched(rules: &GameRuleset) -> GameState {
    let rows = ["....."; 5];
    let objects = vec![
        typed(rules, "t:cave", p(1, 2)),
        typed(rules, "t:pile", p(2, 1)),
    ];
    jumps_game(rules, (&rows, p(1, 2)), objects, |s| {
        s.heroes[1].pos = p(4, 4);
        wears(rules, "t:wings")(s);
    })
}

// covers: CPU-WLK-003
#[test]
fn a_flight_up_off_a_closed_top_stands_at_the_place_as_the_engine_does() {
    // E31 T5b: the engine stands a flyer up off the visitable tile of an object not visited from
    // above (ADV-OBJ-004, the adventure lane's F4), so the stretch ends at the place as any other
    // and the engine takes the move.
    let rules = jump_rules(64);
    let state = perched(&rules);
    let mut plans = Plans::default();
    let up = node(p(1, 1), REACHED | FLY | PLACE | FROM_PLACE, 100);
    for path in [
        vec![up, node(p(2, 0), REACHED | FLY | PLACE, 200)],
        vec![up],
        vec![up, node(p(2, 1), REACHED | FLY | PLACE | STOP, 200)],
    ] {
        let mut turn = turn();
        let flight = call((&state, &rules), (&mut turn, &mut plans), walk(path));
        assert_eq!(flight, moving(&[p(1, 1)]));
        assert!(turn.spent.is_empty());
        let Resumed::Command(command) = flight else {
            panic!("no move")
        };
        let (mut moved, mut events) = (state.clone(), Vec::new());
        crate::apply(&mut moved, &rules, Actor::Player(RED), command, &mut events).unwrap();
        assert_eq!(moved.adventure().hero(HERO).unwrap().pos, p(1, 1));
    }
}

// covers: CPU-WLK-003
#[test]
fn a_stretch_s_end_is_a_visit_a_landing_a_guard_s_fight_or_plain() {
    let rules = jump_rules(64);
    let state = perched(&rules);
    let hero = state.adventure().hero(HERO).unwrap().clone();
    let reads = (&state, &rules);
    let at = |pos: Pos, marks: u32| node(pos, REACHED | marks, 100);
    // A flyer visits an entrance at a place or at its destination only.
    let pile = p(2, 1);
    let fly = |node, last, goal| ending(reads, &hero, (node, true, last), goal);
    assert_eq!(fly(at(pile, PLACE), false, None), Ending::Visit);
    assert_eq!(fly(at(pile, 0), false, Some(pile)), Ending::Visit);
    assert_eq!(fly(at(pile, 0), false, None), Ending::Plain);
    // A landing from a boat.
    let afloat = HeroOnMap {
        boat: Some(0),
        ..hero.clone()
    };
    let land = ending(reads, &afloat, (at(p(0, 0), PLACE), false, false), None);
    assert_eq!(land, Ending::Visit);
    let sail = ending(
        reads,
        &afloat,
        (at(p(0, 0), PLACE | BOAT), false, false),
        None,
    );
    assert_eq!(sail, Ending::Plain);
    // A flyer meets a guard at its last step or its destination only.
    let rules = fixture::rules();
    let guarded = fixture::game(&rules, vec![monster(&rules, p(3, 1))], |_| {});
    let hero = guarded.adventure().hero(HERO).unwrap().clone();
    let tile = at(p(2, 0), PLACE);
    let meets = |flies, last, goal| ending((&guarded, &rules), &hero, (tile, flies, last), goal);
    assert_eq!(meets(true, false, None), Ending::Plain);
    assert_eq!(meets(true, true, None), Ending::Guard);
    assert_eq!(meets(true, false, Some(p(2, 0))), Ending::Guard);
    assert_eq!(meets(false, false, None), Ending::Guard);
}

// covers: CPU-WLK-003, CPU-STA-006
#[test]
fn a_visit_recomputes_the_hero_s_values_listed_or_not() {
    let rules = fixture::rules();
    let state = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let hero = state.adventure().hero(HERO).unwrap().clone();
    let mut plans = Plans::default();
    let mut rng = stream();
    for listed in [false, true] {
        let mut turn = turn();
        if listed {
            turn.record.heroes = vec![(HERO, start::HeroValues::default())];
        }
        let mut ctx = Ctx {
            state: &state,
            rules: &rules,
            player: RED,
            turn: &mut turn,
            plans: &mut plans,
            rng: &mut rng,
            fog: SearchFog::Computer,
            digs: &|_| true,
        };
        visit(&mut ctx, &hero, p(5, 5), hero.movement);
        assert_eq!(turn.record.heroes.len(), 1);
        assert_eq!(turn.spent, [(HERO, 1)]);
    }
}

// covers: CPU-WLK-003
#[test]
fn a_hut_of_the_magi_s_visit_zeroes_the_eye_value() {
    // E12 T26: the class under the hero 37 (`objects::beneath`); any other visit keeps it.
    let rules = fixture::rules();
    let huts = vec![object(&rules, "t:magi_hut", p(4, 4))];
    let state = fixture::game(&rules, huts, |s| s.heroes[1].pos = p(11, 11));
    let hero = state.adventure().hero(HERO).unwrap().clone();
    let mut plans = Plans::default();
    let mut rng = stream();
    for (tile, eyes) in [(p(5, 5), 77), (p(4, 4), 0)] {
        let mut turn = Turn {
            selected: Some(Selection::of(HERO, Danger::default())),
            ..turn()
        };
        turn.record.eyes = 77;
        let mut ctx = Ctx {
            state: &state,
            rules: &rules,
            player: RED,
            turn: &mut turn,
            plans: &mut plans,
            rng: &mut rng,
            fog: SearchFog::Computer,
            digs: &|_| true,
        };
        visit(&mut ctx, &hero, tile, hero.movement);
        assert_eq!(turn.record.eyes, eyes);
        // The Hut's case shows the hero again (0x4A92B4), no other visit (CPU-WLK-015).
        assert_eq!(turn.selection(HERO).unwrap().shown, eyes == 0);
    }
}

// covers: CPU-WLK-011
#[test]
fn a_visit_takes_no_point_the_hero_had_not_before_its_gain() {
    // E31 T4e2 (trace T-A, day 6): two visits took 2; the step to a Rally Flag left the original
    // 0 points, its less 1 was lost, and the flag's 400 counted whole.
    let mut turn = turn();
    turn.spend(HERO, 2);
    turn.visited(HERO, 0);
    assert_eq!(turn.spent, []);
    // Points before the gain: one more, at most those points.
    turn.spend(HERO, 2);
    turn.visited(HERO, 500);
    assert_eq!(turn.spent, [(HERO, 3)]);
    turn.visited(HERO, 3);
    assert_eq!(turn.spent, [(HERO, 3)]);
    turn.visited(HERO, 0);
    turn.visited(HERO, 0);
    assert_eq!(turn.spent, []);
}

// covers: CPU-WLK-003, CPU-WLK-011
#[test]
fn a_visit_s_own_gain_is_the_day_maximum_s_rise_in_or_out_of_a_boat_alike() {
    let rules = fixture::rules();
    let state = fixture::game(&rules, vec![], |s| s.heroes[1].pos = p(11, 11));
    let hero = state.adventure().hero(HERO).unwrap().clone();
    let mut plans = Plans::default();
    let mut rng = stream();
    let gained = HeroOnMap {
        movement: 400,
        max_movement: hero.max_movement + 400,
        ..hero.clone()
    };
    // The maximum rose by 400 with the points: the points before the gain were 0.
    for (boat, spent) in [(false, vec![]), (true, vec![(HERO, 3)])] {
        let mut turn = turn();
        turn.spend(HERO, 2);
        turn.walk = Some(Walk {
            phase: Phase::Moved {
                end: 0,
                last: true,
                ending: Ending::Visit,
                maximum: hero.max_movement,
                boat,
            },
            ..walk(vec![node(p(5, 5), STEP, 100)])
        });
        let mut ctx = Ctx {
            state: &state,
            rules: &rules,
            player: RED,
            turn: &mut turn,
            plans: &mut plans,
            rng: &mut rng,
            fog: SearchFog::Computer,
            digs: &|_| true,
        };
        let mut walk = ctx.turn.walk.take().unwrap();
        // A boarding or landing (the boat flag changed) converts the points: no gain.
        assert_eq!(
            walk.moved(
                &mut ctx,
                &gained,
                (0, true, Ending::Visit),
                (hero.max_movement, boat)
            ),
            Next::End
        );
        assert_eq!(turn.spent, spent);
    }
}

/// A memory holding `turn` for day 1.
fn holding(turn: Turn) -> Memory {
    let mut memory = Memory::new();
    let _ = memory.turn_of(1, |_| turn, |_| true);
    memory
}

/// A walk with every field set: two nodes, a destination, a reveal, a mark, at `phase`.
fn full(phase: Phase) -> Walk {
    Walk {
        hero: HeroId::new(0x0102),
        path: vec![
            node(p(3, 4), STEP | DOOR, 0x0506),
            node(Pos::new(7, 8, 1), BOAT, 9),
        ],
        next: 1,
        before: 0x0506,
        first: false,
        budget: -3,
        destination: Candidate {
            pos: None,
            value: -7,
            cost: 12,
            near: true,
            must_go: true,
        },
        score: 99,
        reveal: Some(p(2, 2)),
        marks: vec![p(1, 3), p(0, 3)],
        phase,
        held: None,
        chosen: None,
    }
}

// covers: CPU-TRN-005, CPU-WLK-001, CPU-WLK-010, CPU-WLK-011
#[test]
fn the_memory_keeps_the_selection_s_map_the_overlay_and_the_walk_in_one_encoding() {
    let danger = Danger {
        width: 3,
        height: 2,
        tiles: vec![0, 5, 0, 0, -0x0101_0101, 0],
    };
    let phases = [
        Phase::Start,
        Phase::Node,
        Phase::Walking,
        Phase::Step,
        Phase::Moved {
            end: 1,
            last: true,
            ending: Ending::Visit,
            maximum: 1_960,
            boat: true,
        },
        Phase::Moved {
            end: 1,
            last: false,
            ending: Ending::Guard,
            maximum: u32::MAX,
            boat: false,
        },
        Phase::Moved {
            end: 1,
            last: false,
            ending: Ending::Plain,
            maximum: u32::MAX,
            boat: false,
        },
        Phase::Over,
        Phase::Visited(1, 399),
        Phase::Armed,
        Phase::Dig,
        Phase::Dug,
    ];
    // The hero's artifacts before its last move with the first phase's walk (CPU-ART-015).
    let held = |phase| {
        (phase == Phase::Start).then(|| Held {
            items: vec![None, Some(fixture::WORN_RING)],
            arranges: true,
        })
    };
    for phase in phases {
        let memory = holding(Turn {
            selected: Some(Selection::of(HERO, danger.clone())),
            spent: vec![(HERO, 1), (HeroId::new(4), ZEROED)],
            walk: Some(Walk {
                held: held(phase),
                ..full(phase)
            }),
            ..turn()
        });
        let bytes = memory.encode();
        assert_eq!(Memory::decode(&bytes), Ok(memory.clone()), "{phase:?}");
        for end in 0..bytes.len() {
            assert!(Memory::decode(&bytes[..end]).is_err());
        }
    }
    let malformed = Err(crate::computer::MemoryError::Malformed);
    // A walk past its path, a move's end before its index or past the path, a zero overlay.
    let bad_walks = [
        Walk {
            next: 3,
            ..full(Phase::Node)
        },
        Walk {
            next: 2,
            ..full(Phase::Moved {
                end: 1,
                last: false,
                ending: Ending::Plain,
                maximum: u32::MAX,
                boat: false,
            })
        },
        full(Phase::Moved {
            end: 2,
            last: false,
            ending: Ending::Plain,
            maximum: u32::MAX,
            boat: false,
        }),
        full(Phase::Visited(2, 7)),
    ];
    for walk in bad_walks {
        let memory = holding(Turn {
            walk: Some(walk),
            ..turn()
        });
        assert_eq!(Memory::decode(&memory.encode()), malformed);
    }
    let zero = holding(Turn {
        spent: vec![(HERO, 0)],
        ..turn()
    });
    assert_eq!(Memory::decode(&zero.encode()), malformed);
    // A codes' byte out of range: the phase, the ending, the flags (counted from the plans' 4).
    let node = holding(Turn {
        walk: Some(full(Phase::Node)),
        ..turn()
    })
    .encode();
    let moved = holding(Turn {
        walk: Some(full(Phase::Moved {
            end: 1,
            last: false,
            ending: Ending::Plain,
            maximum: u32::MAX,
            boat: false,
        })),
        ..turn()
    })
    .encode();
    // From the end, past the marks' two counts, the gate-left towns' count, the came-out tiles'
    // count, the turn's end's artifacts' count, the goal question's tag (21) and the walk's tags of
    // its artifacts and of the heroes in sight (2): the plans' count (4), the fold's tag (5), the
    // errand's tag (6), the phase (7), the marks (15), the reveal's tag (27), the score (4), the
    // must-go (32), near (33), the cost and value (8), the destination's tag (42), the budget (4),
    // the first step's flag (47); a move's last (13), ending (12) and boat flag (7; its day maximum
    // 8 to 11, E31 T4e2); at 6 the artifacts' tag itself, at 5 the heroes' in sight.
    let edits: [(&[u8], usize, u8); 11] = [
        (&node, 5, 2),
        (&node, 6, 2),
        (&node, 7, 10),
        (&moved, 7, 2),
        (&moved, 12, 3),
        (&moved, 13, 2),
        (&node, 27, 2),
        (&node, 32, 2),
        (&node, 33, 2),
        (&node, 42, 2),
        (&node, 47, 2),
    ];
    for (bytes, back, value) in edits {
        let mut edited = bytes.to_vec();
        let at = edited.len() - back - 23;
        edited[at] = value;
        assert_eq!(Memory::decode(&edited), malformed, "{back}");
    }
    // A danger tile past its map's size, of 0, and a map past 2^20 tiles.
    let mapped = holding(Turn {
        selected: Some(Selection::of(HERO, danger.clone())),
        ..turn()
    })
    .encode();
    let value = (-0x0101_0101_i32).to_le_bytes();
    let at = mapped.windows(4).position(|w| w == value).unwrap();
    // The selection's tag, before its hero, its map's size and numbers, the first tile and this
    // one's index: 1 lifted, 2 shown on its tile (CPU-WLK-015), no other.
    let tag = at - 4 - 8 - 4 - 4 - 2 - 2 - 2 - 1;
    assert_eq!(mapped[tag], 1);
    let mut shown = holding(Turn {
        selected: Some(Selection {
            shown: true,
            ..Selection::of(HERO, danger.clone())
        }),
        ..turn()
    })
    .encode();
    assert!(
        frame(&mut Memory::decode(&shown).unwrap())
            .selected
            .unwrap()
            .shown
    );
    shown[tag] = 1;
    assert_eq!(shown, mapped);
    shown[tag] = 3;
    assert_eq!(Memory::decode(&shown), malformed);
    let mut past = mapped.clone();
    past[at - 4] = 6;
    let mut zeroed = mapped.clone();
    past[at..at + 4].copy_from_slice(&[1, 0, 0, 0]);
    zeroed[at..at + 4].copy_from_slice(&[0; 4]);
    assert_eq!(Memory::decode(&past), malformed);
    assert_eq!(Memory::decode(&zeroed), malformed);
    let huge = holding(Turn {
        selected: Some(Selection::of(
            HERO,
            Danger {
                tiles: vec![0; (1 << 20) + 1],
                ..danger
            },
        )),
        ..turn()
    });
    assert_eq!(Memory::decode(&huge.encode()), malformed);
}

// covers: CPU-TRN-004, CPU-WLK-001
#[test]
fn a_walk_that_ends_on_the_hero_s_town_without_points_takes_its_garrison_step() {
    let rules = crate::town::tests::towns_rules();
    let mut setup = crate::town::tests::towns_setup(&rules);
    setup.heroes[0].pos = p(1, 1);
    let state = GameState::new(&rules, &setup, 9).unwrap();
    let mut memory = holding(Turn {
        spent: vec![(HERO, ZEROED)],
        walk: Some(Walk {
            phase: Phase::Over,
            ..walk(vec![])
        }),
        ..turn()
    });
    let mut rng = stream();
    let command = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng);
    let enter = h3_towns::TownCommand::Heroes {
        town: T0,
        change: h3_towns::TownHeroChange::Enter,
    };
    assert_eq!(command, Some(GameCommand::Town(enter)));
    assert_eq!(frame(&mut memory).asleep, []);
    // With points left: no step after the walk; picked again on its town's entrance, the hero
    // visits the town first (CPU-TWN-016: its formation), kept to go on after the visit.
    let mut fresh = holding(Turn {
        selected: Some(Selection::of(HERO, Danger::default())),
        walk: Some(Walk {
            phase: Phase::Over,
            ..walk(vec![])
        }),
        ..turn()
    });
    let next = crate::computer::choose(&state, &rules, RED, &mut fresh, &mut stream());
    assert!(matches!(next, Some(GameCommand::Manage(_))), "{next:?}");
    assert_eq!(frame(&mut fresh).visit, Some((HERO, true)));
    assert_eq!(frame(&mut fresh).asleep, []);
    // The visit's end shows the selected hero again (0x52596B): still selected, its turn plans
    // with it shown (CPU-WLK-015).
    assert!(frame(&mut fresh).selection(HERO).unwrap().shown);
}

// covers: CPU-TWN-016, CPU-WLK-003
#[test]
fn a_move_into_its_own_town_visits_it_before_the_steps_bookkeeping() {
    // The stretch's move entered T0 (the hero stands on its entrance): the visit runs first (its
    // formation's move, then its opening), the walk kept at its visited phase; then the walk's
    // bookkeeping (a point taken) and its end.
    let rules = crate::town::tests::towns_rules();
    let mut setup = crate::town::tests::towns_setup(&rules);
    setup.heroes[0].pos = p(1, 1);
    let mut state = GameState::new(&rules, &setup, 9).unwrap();
    let moved = Phase::Moved {
        end: 0,
        last: true,
        ending: Ending::Visit,
        maximum: u32::MAX,
        boat: false,
    };
    let mut memory = holding(Turn {
        walk: Some(Walk {
            phase: moved,
            ..walk(vec![node(p(1, 1), PLACE, 100)])
        }),
        ..turn()
    });
    let mut rng = stream();
    let first = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng).unwrap();
    assert!(matches!(first, GameCommand::Manage(_)), "{first:?}");
    let held = frame(&mut memory);
    let points = state.adventure().hero(HERO).unwrap().movement;
    assert_eq!(held.walk.map(|w| w.phase), Some(Phase::Visited(0, points)));
    assert!(matches!(
        held.errand.map(|e| e.routine),
        Some(crate::computer::errand::Routine::Visit(_))
    ));
    assert!(held.spent.is_empty());
    let mut events: Vec<crate::GameEvent> = Vec::new();
    crate::apply(&mut state, &rules, Actor::Player(RED), first, &mut events).unwrap();
    let open = h3_towns::TownCommand::Open { town: T0 };
    let second = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng);
    assert_eq!(second, Some(GameCommand::Town(open)));
    crate::apply(
        &mut state,
        &rules,
        Actor::Player(RED),
        second.unwrap(),
        &mut events,
    )
    .unwrap();
    let _ = crate::computer::choose(&state, &rules, RED, &mut memory, &mut rng);
    let after = frame(&mut memory);
    assert_eq!(after.spent.first(), Some(&(HERO, 1)));
    assert!(
        after
            .walk
            .is_none_or(|w| w.phase != Phase::Visited(0, points))
    );
}

/// Red's hero's computer search (mode 4, no asks) within `bound`.
fn search_of(state: &GameState, rules: &GameRuleset, bound: u32) -> h3_adventure::ComputerSearch {
    let hero = state.adventure().hero(HERO).unwrap();
    let start = h3_adventure::SearchStart {
        player: RED,
        hero: HERO,
        from: hero.pos,
        boat: false,
        bound,
        points: hero.movement,
        mode: SearchMode::Plan,
        fog: SearchFog::Computer,
        window: None,
        jumps: h3_adventure::SearchJumps::default(),
        open: false,
    };
    let adventure = state.adventure();
    let (core, part) = (rules.core(), rules.adventure());
    let asks = h3_adventure::NoAsks;
    adventure
        .computer_search(core, part, state.heroes(), &start, &asks)
        .unwrap()
}

// covers: CPU-WLK-002
#[test]
fn the_path_goes_back_from_the_destination_s_place_through_its_sources_slots() {
    let rules = jump_rules(64);
    let rows = ["....."; 5];
    let winged = jumps_game(&rules, (&rows, p(0, 1)), vec![blocker(p(1, 1))], |s| {
        s.heroes[1].pos = p(4, 4);
        wears(&rules, "t:wings")(s);
    });
    let search = search_of(&winged, &rules, 3000);
    let built = path::build(Some(&search), p(0, 1), Some(p(2, 1)));
    // The flight over the blocker: its pass node, then the place whose source is no place.
    let tiles: Vec<Pos> = built.path.iter().map(|node| node.pos).collect();
    assert_eq!((tiles, built.cut), (vec![p(1, 1), p(2, 1)], None));
    assert_eq!(built.path[0].marks & PLACE, 0);
    assert_eq!(built.path[1].marks & (PLACE | FROM_PLACE), PLACE);
    assert_eq!(
        built.path[1],
        Node::from_search(&search.node(p(2, 1)).unwrap())
    );
    // A destination the search did not reach, none, or no search: no path.
    let short = search_of(&winged, &rules, 50);
    assert_eq!(
        path::build(Some(&short), p(0, 1), Some(p(4, 4))),
        path::Built::default()
    );
    assert_eq!(
        path::build(Some(&search), p(0, 1), None),
        path::Built::default()
    );
    assert_eq!(
        path::build(None, p(0, 1), Some(p(2, 1))),
        path::Built::default()
    );
    assert!(path::Built::default().empty());
}

// covers: CPU-WLK-002
#[test]
fn a_flight_entered_by_a_jump_cuts_the_path_its_source_the_destination() {
    let rules = jump_rules(64);
    let rows = ["............"; 12];
    let objects = vec![
        typed(&rules, "t:entrance", p(1, 0)),
        typed(&rules, "t:exit", p(10, 10)),
    ];
    let winged = jumps_game(&rules, (&rows, p(0, 0)), objects, |s| {
        s.heroes[1].pos = p(0, 11);
        wears(&rules, "t:wings")(s);
    });
    let search = search_of(&winged, &rules, 3000);
    let built = path::build(Some(&search), p(0, 0), Some(p(11, 11)));
    let tiles: Vec<Pos> = built.path.iter().map(|node| node.pos).collect();
    assert_eq!((tiles, built.cut), (vec![p(1, 0)], Some(p(1, 0))));
    assert!(!built.empty());
    // The cut rewrites the destination and the kept plan, its cost beyond and must-go kept.
    let mut destination = goal(p(11, 11), 300, false);
    let mut plans = Plans::default();
    built.cut(HERO, (&mut destination, &mut plans));
    assert_eq!((destination.pos, plans.get(HERO)), (Some(p(1, 0)), None));
    let kept = Plan {
        destination: p(11, 11),
        beyond: 7,
        must_go: true,
    };
    plans.set(HERO, Some(kept));
    built.cut(HERO, (&mut destination, &mut plans));
    let plan = Plan {
        destination: p(1, 0),
        ..kept
    };
    assert_eq!(plans.get(HERO), Some(plan));
}

// covers: CPU-WLK-012, CPU-STA-009
#[test]
fn a_hero_on_its_grail_target_digs_with_its_day_s_points_else_its_points_go_to_0() {
    use crate::computer::grail::Grail;
    let rules = fixture::rules();
    let state = fixture::game(&rules, vec![], |_| {});
    let hero = state.adventure().hero(HERO).unwrap();
    let here = hero.pos;
    let mut plans = Plans::default();
    let walking = |to: Pos| Walking {
        search: None,
        destination: goal(to, 0, false),
        score: 1,
    };
    let start = |target: Option<Pos>, to: Pos, plans: &mut Plans| {
        Walk::start(
            (&state, &rules),
            (SearchFog::Computer, &Left::default()),
            (hero, target),
            walking(to),
            (plans, 1000),
            vec![],
        )
    };
    // The target elsewhere, or the destination elsewhere: the path's walk.
    assert_eq!(start(Some(p(5, 5)), here, &mut plans).phase, Phase::Start);
    assert_eq!(start(Some(here), p(3, 0), &mut plans).phase, Phase::Start);
    // On the target with its destination there: the dig, no path.
    let dig = start(Some(here), here, &mut plans);
    assert_eq!((dig.phase, dig.path.len()), (Phase::Dig, 0));
    // With its day's points: the engine's Dig; then the target refreshed (no puzzle: none) and the
    // end.
    let target = Grail {
        target: Some(here),
        visited: 7,
    };
    let mut digging = turn();
    digging.record.grail = target;
    let command = GameCommand::Adventure(AdventureCommand::Dig { hero: HERO });
    let reads = (&state, &rules);
    let first = call(reads, (&mut digging, &mut plans), dig.clone());
    assert_eq!(first, Resumed::Command(command.clone()));
    let dug = kept(&digging).clone();
    assert_eq!(dug.phase, Phase::Dug);
    let mut after = state.clone();
    let mut events: Vec<crate::GameEvent> = Vec::new();
    let actor = Actor::Player(RED);
    crate::apply(&mut after, &rules, actor, command, &mut events).unwrap();
    let over = call((&after, &rules), (&mut digging, &mut plans), dug);
    assert_eq!(over, Resumed::Over(HERO));
    assert_eq!(digging.record.grail, Grail::default());
    // Fewer points: they go to 0, the target kept.
    let mut short = turn();
    short.record.grail = target;
    short.spent = vec![(HERO, 1)];
    let ended = call(reads, (&mut short, &mut plans), dig.clone());
    assert_eq!(ended, Resumed::Over(HERO));
    assert_eq!(
        (short.spent, short.record.grail),
        (vec![(HERO, ZEROED)], target)
    );
    // A dig the engine refuses (no room in a backpack of 0): the target cleared, the points kept.
    let full = fixture::rules_edited("t:faithful", |pack| {
        pack.hero_params.as_mut().unwrap().backpack = 0;
    });
    let crowded = fixture::game(&full, vec![], |_| {});
    let mut refused = turn();
    refused.record.grail = target;
    let ended = call((&crowded, &full), (&mut refused, &mut plans), dig);
    assert_eq!(ended, Resumed::Over(HERO));
    assert_eq!((refused.record.grail.target, refused.spent), (None, vec![]));
}

// covers: CPU-STA-009, CPU-WLK-003
#[test]
fn a_first_obelisk_visit_refreshes_the_grail_target() {
    use crate::computer::grail::{Grail, tests as grail};
    let rules = grail::rules();
    let mut state = grail::game(&rules, 1, |_| {});
    grail::visit(&rules, &mut state);
    let hero = state.adventure().hero(HERO).unwrap().clone();
    let mut plans = Plans::default();
    let visited = |grail: Grail, plans: &mut Plans| {
        let mut turn = turn();
        turn.record.grail = grail;
        let mut rng = stream();
        let mut ctx = Ctx {
            state: &state,
            rules: &rules,
            player: RED,
            turn: &mut turn,
            plans,
            rng: &mut rng,
            fog: SearchFog::Computer,
            digs: &|_| true,
        };
        visit(&mut ctx, &hero, hero.pos, hero.movement);
        turn.record.grail
    };
    // The team's count risen from 0 to 1: the target computed (the Grail's tile, in sight).
    let found = Grail {
        target: Some(Pos::new(5, 3, 0)),
        visited: 1,
    };
    assert_eq!(visited(Grail::default(), &mut plans), found);
    // The count the record's: no refresh.
    let same = Grail {
        target: None,
        visited: 1,
    };
    assert_eq!(visited(same, &mut plans), same);
}

/// The gate fixture (`plan::gates::tests`: red's T0 on (1, 1), its hero on T0's entrance, T1 on
/// (3, 0) walled off) with T0's gate built or not and T1's, T1 owned by `owner`, red's `gold`, the
/// gate costing 1 000 gold, the original computer's slips on when `slips`.
fn gates(
    (t0, t1): (bool, bool),
    owner: PlayerId,
    gold: u32,
    slips: bool,
) -> (GameRuleset, GameState) {
    use crate::computer::plan::gates::tests::{gate_game_with, gate_rules, walled};
    let rules = gate_rules(1000, slips);
    let state = gate_game_with(&rules, (t0, t1), (owner, gold), walled);
    (rules, state)
}

/// The walk to T1's entrance through T0's gate.
fn jump() -> Walk {
    use crate::computer::plan::gates::tests::T1_ENTRANCE;
    walk(vec![node(T1_ENTRANCE, STEP | CASTLE_GATE, 0)])
}

/// The game's command `command` as the walk gives it.
fn town(command: h3_towns::TownCommand) -> Resumed {
    Resumed::Command(GameCommand::Town(command))
}

// covers: CPU-WLK-013
#[test]
fn a_gate_node_jumps_to_its_town_for_the_computer_s_100_points_and_ends_the_walk() {
    use crate::computer::plan::gates::tests::{RED as OWNER, T0, T1, T1_ENTRANCE};
    let gate = h3_towns::TownCommand::CastleGate {
        town: T0,
        target: T1,
    };
    for (slips, taken) in [(true, 100), (false, 0)] {
        let (rules, mut state) = gates((true, true), OWNER, 0, slips);
        let points = state.adventure().hero(HERO).unwrap().movement;
        let (mut turn, mut plans) = (turn(), Plans::default());
        let jumped = call((&state, &rules), (&mut turn, &mut plans), jump());
        assert_eq!(jumped, town(gate));
        assert_eq!(kept(&turn).phase, Phase::Over);
        let end = after((&mut state, &rules), (&mut turn, &mut plans), jumped);
        let hero = state.adventure().hero(HERO).unwrap();
        // Under AI-QUIRK-1 the original computer's 100 points (TWN-CGT-002); without it the
        // human's free jump, as the plan prices it (survey §5.5 #58's fixed side).
        assert_eq!((hero.pos, hero.movement), (T1_ENTRANCE, points - taken));
        assert_eq!((end, turn.spent), (Resumed::Over(HERO), vec![]));
        // The free jump's town is closed in the hero's gate answers for the turn (E31 T6g).
        let left = if slips { vec![] } else { vec![(HERO, T0)] };
        assert_eq!(turn.gated, left);
    }
}

// covers: CPU-WLK-013
#[test]
fn a_gate_node_buys_the_missing_gates_one_a_call_the_hero_s_town_s_first() {
    use crate::computer::plan::gates::tests::{RED as OWNER, T0, T1, T1_ENTRANCE};
    let (rules, mut state) = gates((false, false), OWNER, 2000, true);
    let building = rules
        .towns()
        .town(state.towns().get(T0).unwrap().faction())
        .and_then(|record| record.buildings.iter().position(|b| b.roles.castle_gate))
        .and_then(h3_towns::BuildingId::from_index)
        .unwrap();
    let (mut turn, mut plans) = (turn(), Plans::default());
    let first = call((&state, &rules), (&mut turn, &mut plans), jump());
    assert_eq!(
        first,
        town(h3_towns::TownCommand::Build { town: T0, building })
    );
    assert_eq!(kept(&turn).phase, Phase::Node);
    let second = after((&mut state, &rules), (&mut turn, &mut plans), first);
    assert_eq!(
        second,
        town(h3_towns::TownCommand::Build { town: T1, building })
    );
    let jumped = after((&mut state, &rules), (&mut turn, &mut plans), second);
    let gate = h3_towns::TownCommand::CastleGate {
        town: T0,
        target: T1,
    };
    assert_eq!(jumped, town(gate));
    let end = after((&mut state, &rules), (&mut turn, &mut plans), jumped);
    assert_eq!(end, Resumed::Over(HERO));
    assert_eq!(state.adventure().hero(HERO).unwrap().pos, T1_ENTRANCE);
    assert_eq!(state.treasury(OWNER).unwrap()[0], 0);
}

// covers: CPU-WLK-013
#[test]
fn a_gate_the_engine_refuses_ends_the_walk_with_no_points_the_hero_not_moved() {
    use crate::computer::plan::gates::tests::{BLUE, RED as OWNER, T0_ENTRANCE};
    let refused = |(rules, state): (GameRuleset, GameState), walk: Walk| {
        let (mut turn, mut plans) = (turn(), Plans::default());
        let end = call((&state, &rules), (&mut turn, &mut plans), walk);
        let at = state.adventure().hero(HERO).unwrap().pos;
        assert_eq!(
            (end, turn.spent, at),
            (Resumed::Over(HERO), vec![(HERO, ZEROED)], T0_ENTRANCE)
        );
    };
    // T1's gate missing and its purchase not paid (the treasury changed since the plan).
    refused(gates((true, false), OWNER, 999, true), jump());
    // T1 another player's: the engine's jump goes to the actor's own towns only.
    refused(gates((true, true), BLUE, 0, true), jump());
    // A node off any town's entrance: no jump.
    let off = walk(vec![node(p(0, 0), STEP | CASTLE_GATE, 0)]);
    refused(gates((true, true), OWNER, 0, true), off);
}

/// The walk to `to` by Town Portal at the path's first node (`plan::portal::tests`' fixture).
fn portal_walk(to: Pos) -> Walk {
    walk(vec![node(to, STEP | TOWN_PORTAL, 300)])
}

/// Red's hero's cast of Town Portal on `rules`, to `target`.
fn portal_cast(rules: &GameRuleset, target: Option<Pos>) -> Resumed {
    use crate::computer::plan::portal::tests::portal;
    Resumed::Command(GameCommand::Cast {
        hero: HERO,
        spell: portal(rules),
        target,
    })
}

// covers: CPU-WLK-014, CPU-WLK-001
#[test]
fn a_portal_node_casts_town_portal_its_target_from_advanced_and_ends_the_walk() {
    use crate::computer::plan::portal::tests::{
        BESIDE_T1, RED as OWNER, T0_ENTRANCE, portal_game, portal_rules,
    };
    let rules = portal_rules();
    // Below Advanced without a target, to the nearest town (T0 from (0, 0)): 300 points and 3
    // spell points. From Advanced beside T1, both towns red's, to T0, named: 300; at Expert 200.
    for (mastery, from, target, taken) in [
        (1, p(0, 0), None, 300),
        (2, BESIDE_T1, Some(T0_ENTRANCE), 300),
        (3, BESIDE_T1, Some(T0_ENTRANCE), 200),
    ] {
        let mut state = portal_game(&rules, mastery, |s| {
            s.heroes[0].pos = from;
            s.map.objects[1].owner = Some(OWNER);
        });
        let points = state.adventure().hero(HERO).unwrap().movement;
        let (mut turn, mut plans) = (turn(), Plans::default());
        let cast = call(
            (&state, &rules),
            (&mut turn, &mut plans),
            portal_walk(T0_ENTRANCE),
        );
        assert_eq!(cast, portal_cast(&rules, target));
        assert_eq!(kept(&turn).phase, Phase::Over);
        let end = after((&mut state, &rules), (&mut turn, &mut plans), cast);
        let hero = state.adventure().hero(HERO).unwrap();
        assert_eq!((hero.pos, hero.movement), (T0_ENTRANCE, points - taken));
        assert_eq!((end, turn.spent), (Resumed::Over(HERO), vec![]));
    }
    // A node marked so past the path's first is walked as any other (0x4301BE: the first
    // alone).
    let state = portal_game(&rules, 2, |_| {});
    let (mut turn, mut plans) = (turn(), Plans::default());
    let path = vec![
        node(p(1, 0), STEP, 100),
        node(p(2, 0), STEP | TOWN_PORTAL, 200),
    ];
    let mut on = walk(path);
    on.next = 1;
    on.before = 100;
    on.first = false;
    let moved = call((&state, &rules), (&mut turn, &mut plans), on);
    assert!(matches!(moved, Resumed::Command(GameCommand::Adventure(_))));
}

// covers: CPU-WLK-014
#[test]
fn a_portal_the_engine_refuses_or_sends_elsewhere_ends_the_walk_with_no_points() {
    use crate::computer::plan::portal::tests::{
        BESIDE_T1, RED as OWNER, T0_ENTRANCE, T1_ENTRANCE, portal, portal_game, portal_rules,
    };
    let rules = portal_rules();
    let refused = |state: &GameState, to: Pos| {
        let at = state.adventure().hero(HERO).unwrap().pos;
        let (mut turn, mut plans) = (turn(), Plans::default());
        let end = call((state, &rules), (&mut turn, &mut plans), portal_walk(to));
        let still = state.adventure().hero(HERO).unwrap().pos;
        assert_eq!(
            (end, turn.spent, still),
            (Resumed::Over(HERO), vec![(HERO, ZEROED)], at)
        );
    };
    // Below Advanced beside T1 with blue an ally: the engine would send the hero to T1, not T0.
    let allied = portal_game(&rules, 1, |s| {
        s.heroes[0].pos = BESIDE_T1;
        s.players[1].team = 0;
    });
    refused(&allied, T0_ENTRANCE);
    // Short of the spell points: the engine refuses the cast.
    let mut drained = portal_game(&rules, 1, |_| {});
    let none = h3_heroes::HeroChange::SetSpellPoints(0);
    drained.change_hero(rules.core(), HERO, None, none, &mut crate::NoopSink);
    refused(&drained, T0_ENTRANCE);
    // Below 300 points left (the original jumps with them, at least 0; the hero jumps the next
    // day): from Advanced, cast between the two towns until fewer than 300 are left.
    let mut tired = portal_game(&rules, 2, |s| s.map.objects[1].owner = Some(OWNER));
    let mut to = T0_ENTRANCE;
    while tired.adventure().hero(HERO).unwrap().movement >= 300 {
        let cast = GameCommand::Cast {
            hero: HERO,
            spell: portal(&rules),
            target: Some(to),
        };
        fixture::play(&mut tired, &rules, cast);
        to = if to == T0_ENTRANCE {
            T1_ENTRANCE
        } else {
            T0_ENTRANCE
        };
    }
    refused(&tired, to);
    // A node off any town's entrance.
    refused(&portal_game(&rules, 2, |_| {}), p(0, 1));
}

// covers: CPU-WLK-014, CPU-WLK-011, TWN-TPT-004
#[test]
fn the_fair_variant_s_walk_jumps_only_where_a_human_s_cast_would_and_with_its_own_points() {
    // AI-Q101: a computer's seat with the slips, whose jump the engine makes with any points and
    // from anywhere. The fair variant's walk makes it with the human's price left of its own
    // points (less the overlay), 300 or at Expert 200; short of it, or where a human's cast would
    // lead elsewhere, it ends with the points 0, the hero where it stands. The faithful one jumps.
    use crate::computer::plan::portal::tests::{
        BESIDE_T1, RED as OWNER, T0_ENTRANCE, portal_game, portal_rules_with,
    };
    let rules = portal_rules_with(true);
    let own = |mastery| {
        portal_game(&rules, mastery, |s| {
            s.heroes[0].pos = BESIDE_T1;
            s.map.objects[1].owner = Some(OWNER);
        })
    };
    let near = portal_game(&rules, 1, |_| {});
    let allied = portal_game(&rules, 1, |s| {
        s.heroes[0].pos = BESIDE_T1;
        s.players[1].team = 0;
    });
    let to = Some(T0_ENTRANCE);
    for (state, target, least) in [
        (&near, None, Some(300)),
        (&own(2), to, Some(300)),
        (&own(3), to, Some(200)),
        (&allied, None, None),
    ] {
        let points = state.adventure().hero(HERO).unwrap().movement;
        for left in [points, 300, 299, 200, 199, 1] {
            for fog in [SearchFog::Computer, SearchFog::Human] {
                let (mut turn, mut plans) = (turn(), Plans::default());
                turn.spend(HERO, points - left);
                let spent = turn.spent.clone();
                let kept = (&mut turn, &mut plans);
                let next = call_in(fog, (state, &rules), kept, portal_walk(T0_ENTRANCE));
                let paid = least.is_some_and(|least| left >= least);
                let case = (target, least, left, fog);
                if fog == SearchFog::Computer || paid {
                    assert_eq!(next, portal_cast(&rules, target), "{case:?}");
                    assert_eq!(turn.spent, spent, "{case:?}");
                } else {
                    assert_eq!(next, Resumed::Over(HERO), "{case:?}");
                    assert_eq!(turn.spent, [(HERO, ZEROED)], "{case:?}");
                }
            }
        }
    }
}

// covers: CPU-WLK-014, TWN-TPT-004
#[test]
fn with_the_slips_the_walk_jumps_where_the_human_s_cast_would_not() {
    // E09 T92c: under AI-QUIRK-1's flag a computer red's cast is the original computer's jump
    // (TWN-TPT-004): below Advanced beside T1 with blue an ally, to red's own T0 (the human's
    // would go to T1); from Advanced short of 300 points, with what is left (at least 0).
    use crate::computer::plan::portal::tests::{
        BESIDE_T1, RED as OWNER, T0_ENTRANCE, T1_ENTRANCE, portal, portal_game, portal_rules_with,
    };
    let rules = portal_rules_with(true);
    let jumps = |state: &mut GameState, to: Pos, target: Option<Pos>| {
        let (mut turn, mut plans) = (turn(), Plans::default());
        let cast = call((state, &rules), (&mut turn, &mut plans), portal_walk(to));
        assert_eq!(cast, portal_cast(&rules, target));
        let end = after((state, &rules), (&mut turn, &mut plans), cast);
        assert_eq!((end, turn.spent), (Resumed::Over(HERO), vec![]));
        let hero = state.adventure().hero(HERO).unwrap();
        (hero.pos, hero.movement)
    };
    let mut allied = portal_game(&rules, 1, |s| {
        s.heroes[0].pos = BESIDE_T1;
        s.players[1].team = 0;
    });
    let points = allied.adventure().hero(HERO).unwrap().movement;
    assert_eq!(
        jumps(&mut allied, T0_ENTRANCE, None),
        (T0_ENTRANCE, points - 300)
    );
    let mut tired = portal_game(&rules, 2, |s| s.map.objects[1].owner = Some(OWNER));
    let mut to = T0_ENTRANCE;
    while tired.adventure().hero(HERO).unwrap().movement >= 300 {
        let cast = GameCommand::Cast {
            hero: HERO,
            spell: portal(&rules),
            target: Some(to),
        };
        fixture::play(&mut tired, &rules, cast);
        to = if to == T0_ENTRANCE {
            T1_ENTRANCE
        } else {
            T0_ENTRANCE
        };
    }
    assert_eq!(jumps(&mut tired, to, Some(to)), (to, 0));
}
