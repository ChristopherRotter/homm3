//! Tests of a hero with a patrol from the map (GAM-HER-007; E12 T40, E12's increment 4 design
//! note §61) in the planning and in whole turns: its candidates and its Grail inside the patrol
//! alone, the path to one free to leave it, the hero's level, its colleagues' claims inside theirs,
//! the search's bound, a radius of 0 that never moves; for a computer's and a human's seat, with and
//! without the original computer's slips, since the patrol is the policy's and no rule's.

use h3_adventure::MonolithWay;

use super::*;
use crate::computer::Memory;
use crate::computer::trace::TraceEvent;
use crate::{Actor, GameEvent, apply};

/// Red's second hero.
const SECOND: HeroId = HeroId::new(2);
const FIRE: &str = "t:campfire";
/// Each profile (the slips kept, then fixed) with a computer's and a human's red seat.
const SEATS: [(&str, bool); 4] = [
    ("t:faithful", false),
    ("t:faithful", true),
    ("t:fixed", false),
    ("t:fixed", true),
];

const fn patrol(centre: Pos, radius: u8) -> Option<Patrol> {
    Some(Patrol { centre, radius })
}

/// The object value fixture with a campfire on each tile of `fires`, red's hero 0 on (0, 0) with
/// `held` as its patrol, blue's far away on (11, 11), and `edit`.
fn fires(
    rules: &GameRuleset,
    fires: &[Pos],
    held: Option<Patrol>,
    edit: impl FnOnce(&mut GameSetup),
) -> GameState {
    let objects: Vec<_> = fires.iter().map(|&at| (FIRE, at)).collect();
    world(rules, &objects, |s| {
        s.heroes[0].patrol = held;
        s.heroes[1].pos = p(11, 11);
        edit(s);
    })
}

/// The tiles of red's hero's candidates (a budget of 1 000), sorted.
fn tiles(rules: &GameRuleset, state: &GameState) -> Vec<Pos> {
    let case = Case::new(state, rules);
    let (_, list) = Reads::of(&case).red((state, rules), |planner| {
        candidates_of(planner, &Plans::default())
    });
    let mut tiles: Vec<Pos> = list.iter().filter_map(|c| c.pos).collect();
    tiles.sort_by_key(|pos| (pos.level, pos.y, pos.x));
    tiles
}

// covers: GAM-HER-007, CPU-PLN-003
#[test]
fn a_patrolling_hero_s_candidates_lie_inside_its_patrol_on_any_seat() {
    let [near, edge, past] = [p(2, 1), p(0, 3), p(3, 1)];
    for (profile, human) in SEATS {
        let rules = fixture::rules_in(profile);
        let seen = |held| {
            let state = fires(&rules, &[near, edge, past], held, |s| {
                s.players[0].human = human;
            });
            assert_eq!(state.human(RED), Some(human));
            tiles(&rules, &state)
        };
        // Columns plus rows, at most the radius: (3, 1) is 4 away, however near it walks (one
        // diagonal).
        assert_eq!(seen(None), [near, past, edge]);
        assert_eq!(seen(patrol(p(0, 0), 4)), [near, past, edge]);
        assert_eq!(seen(patrol(p(0, 0), 3)), [near, edge]);
        assert_eq!(seen(patrol(p(0, 0), 2)), []);
        // Around its centre, not the hero.
        assert_eq!(seen(patrol(p(3, 0), 1)), [past]);
        assert_eq!(seen(patrol(p(8, 8), 1)), []);
    }
}

// covers: GAM-HER-007, CPU-PLN-003
#[test]
fn a_patrol_bounds_the_unexplored_tiles_too() {
    let rules = crate::computer::towns::tests::rules_sized(40, 12);
    let held = Patrol {
        centre: p(0, 0),
        radius: 8,
    };
    let list = |patrol| {
        let state = wide_town(&rules, p(0, 0), |s| s.heroes[0].patrol = patrol);
        let candidates = town_reads(&state, vec![]).red((&state, &rules), |planner| {
            candidates_of(planner, &Plans::default()).1
        });
        let unexplored = |pos: &Pos| !state.adventure().is_explored(RED, *pos);
        let tiles = candidates.iter().filter_map(|c| c.pos);
        tiles.filter(unexplored).collect::<Vec<Pos>>()
    };
    let all = list(None);
    let inside = list(Some(held));
    assert!(!inside.is_empty() && inside.len() < all.len());
    let kept: Vec<Pos> = all.into_iter().filter(|&at| held.allows(0, at)).collect();
    assert_eq!(inside, kept);
}

/// The fair variant's candidates among the explored tiles that uncover unexplored ground stand for
/// that ground: with a patrol the unexplored tile lies inside it, as the original's own candidate
/// does, not the explored one alone, and no teleporter into the unknown is one.
// covers: GAM-HER-007, CPU-PLN-003, CPU-TRN-007
#[test]
fn a_fair_patrolling_hero_explores_inside_its_patrol_alone() {
    let rules = crate::computer::towns::tests::rules_sized(40, 12);
    let list = |held| {
        let state = wide_town(&rules, p(0, 0), |s| s.heroes[0].patrol = held);
        let uncovers = |pos| {
            let read = (hero_of(&state), SearchFog::Human, &Left::default());
            frontier(&state, &rules, read, pos)
        };
        let candidates = town_reads(&state, vec![]).red((&state, &rules), |planner| {
            let fair = Planner {
                fog: SearchFog::Human,
                ..*planner
            };
            candidates_of(&fair, &Plans::default()).1
        });
        let tiles = candidates.iter().filter_map(|c| c.pos);
        tiles
            .filter_map(|pos| Some((pos, uncovers(pos)?)))
            .collect::<Vec<_>>()
    };
    let all = list(None);
    let mut met = [false; 2];
    for radius in 1..=20 {
        let held = Patrol {
            centre: p(0, 0),
            radius,
        };
        let inside = list(Some(held));
        for &(pos, hidden) in &inside {
            assert!(held.allows(0, pos) && held.allows(0, hidden), "{radius}");
        }
        // The edge's tiles inside whose unexplored neighbours all lie past the patrol are left out.
        let edge = all.iter().filter(|&&(pos, _)| held.allows(0, pos)).count();
        met[0] |= inside.len() < edge;
        met[1] |= !inside.is_empty() && inside.len() < all.len();
    }
    assert_eq!(met, [true; 2]);
    // A monolith whose exit red never saw: a free hero's to try, not a patrolling one's.
    let near = p(2, 0);
    let objects = [("t:entrance", near), ("t:exit", p(9, 9))];
    let blind = |held| {
        let state = world(&rules, &objects, |s| s.heroes[0].patrol = held);
        let known = state.world(&rules, RED, 3);
        let read = (hero_of(&known), SearchFog::Human, &Left::default());
        frontier(&known, &rules, read, near)
    };
    assert_eq!(blind(None), Some(near));
    assert_eq!(blind(patrol(p(0, 0), 9)), None);
}

// covers: GAM-HER-007, CPU-PLN-003, CPU-PLN-008
#[test]
fn the_path_to_a_destination_inside_may_leave_the_patrol() {
    // A campfire on (2, 0), walled off from the hero but by (0, 1), (1, 2) and (2, 1): 482 away.
    let rules = fixture::rules();
    let walled = |held| {
        fires(&rules, &[p(2, 0)], held, |s| {
            for at in [p(1, 0), p(1, 1)] {
                s.map.tiles[usize::from(at.y) * 12 + usize::from(at.x)].terrain =
                    TerrainId::from_raw(1);
            }
        })
    };
    let run = |state: &GameState, bound| {
        let case = Case::new(state, &rules);
        Reads::of(&case).red((state, &rules), |planner| {
            assert_eq!(planner.bound(), Some(bound));
            search_and_walk(planner, &mut Plans::default(), false, &mut stream())
        })
    };
    // One tile around (3, 0): the hero outside, every tile of its way too but the last.
    let state = walled(patrol(p(3, 0), 1));
    let held = state.adventure().patrol(HERO).unwrap();
    let outcome = run(&state, 800);
    assert_eq!(walks_to(&outcome), Some(p(2, 0)));
    let Outcome::Walks(walking) = outcome else {
        panic!("a walk");
    };
    let search = walking.search.unwrap();
    let mut path = vec![p(2, 0)];
    while let Some(&at) = path.last().filter(|&&at| at != p(0, 0)) {
        path.push(search.node(at).unwrap().from);
    }
    assert_eq!(path, [p(2, 0), p(2, 1), p(1, 2), p(0, 1), p(0, 0)]);
    assert!(held.allows(0, path[0]));
    assert!(path[1..].iter().all(|&at| !held.allows(0, at)));
    // The bound cuts the search short of it where the patrol holds it but the way round is long:
    // two tiles around (0, 0), 400.
    assert_eq!(run(&walled(patrol(p(0, 0), 2)), 400), Outcome::Nothing);
}

// covers: GAM-HER-007, CPU-PLN-003
#[test]
fn a_patrol_holds_on_the_hero_s_own_level_whatever_the_centre_s() {
    // An entrance on (1, 0) to an exit on (1, 0) underground, a campfire on (2, 0) of each level.
    let rules = fixture::rules();
    let below = |x, y| Pos::new(x, y, 1);
    let state = |at: Pos, held| {
        let monolith = |k: &str, pos| object(&rules, k, pos);
        let objects = vec![
            monolith("t:entrance", p(1, 0)),
            monolith("t:exit", below(1, 0)),
            object(&rules, FIRE, p(2, 0)),
            object(&rules, FIRE, below(2, 0)),
        ];
        fixture::game(&rules, objects, |s| {
            let level = s.map.tiles.clone();
            s.map.tiles.extend(level);
            s.map.levels = 2;
            s.heroes[0].pos = at;
            s.heroes[0].patrol = held;
            s.heroes[1].pos = p(11, 11);
        })
    };
    let ways = [MonolithWay::Entrance, MonolithWay::Exit];
    for (k, way) in ["t:entrance", "t:exit"].into_iter().zip(ways) {
        let found = kind(&rules, k);
        assert!(matches!(found, ObjectKind::Monolith { way: w, .. } if w == way));
    }
    let fires = |at, held| {
        let mut tiles = tiles(&rules, &state(at, held));
        tiles.retain(|pos| pos.x == 2);
        tiles
    };
    // Free, both; patrolling the surface, the surface's alone, the other's columns and rows as
    // near as they are.
    assert_eq!(fires(p(0, 0), None), [p(2, 0), below(2, 0)]);
    assert_eq!(fires(p(0, 0), patrol(p(0, 0), 5)), [p(2, 0)]);
    // Underground now, its centre on the surface: the same columns and rows there.
    assert_eq!(fires(below(0, 0), patrol(p(0, 0), 5)), [below(2, 0)]);
    assert_eq!(fires(below(0, 0), patrol(p(0, 0), 1)), []);
}

// covers: GAM-HER-007, CPU-PLN-009
#[test]
fn the_grail_target_is_a_candidate_inside_the_patrol_alone() {
    let rules = fixture::rules();
    let target = p(3, 0);
    let digs = |held| {
        let state = fires(&rules, &[], held, |_| {});
        let case = Case::new(&state, &rules);
        let mut reads = Reads::of(&case);
        reads.record.grail = crate::computer::grail::Grail {
            target: Some(target),
            visited: 1,
        };
        let list = reads.red((&state, &rules), |planner| {
            candidates_of(planner, &Plans::default()).1
        });
        at_tile(&list, target).is_some()
    };
    assert!(digs(None) && digs(patrol(p(0, 0), 3)) && digs(patrol(target, 0)));
    assert!(!digs(patrol(p(0, 0), 2)) && !digs(patrol(p(3, 1), 0)));
}

// covers: GAM-HER-007, CPU-PLN-002
#[test]
fn a_colleague_claims_only_the_tiles_inside_its_own_patrol() {
    // Red's second hero 2 on (2, 0), the campfire (a claimed class) on (3, 0): red's 382 round it
    // against its 100, unless its patrol holds the campfire no more.
    for (profile, human) in SEATS {
        let rules = fixture::rules_in(profile);
        let run = |held| {
            let state = fires(&rules, &[p(3, 0)], None, |s| {
                s.players[0].human = human;
                let mut colleague = s.heroes[0].clone();
                colleague.pos = p(2, 0);
                colleague.patrol = held;
                s.heroes.push(colleague);
            });
            assert_eq!(state.adventure().patrol(SECOND), held);
            let case = Case::new(&state, &rules);
            Reads::of(&case).red((&state, &rules), |planner| {
                let asking = planner.asking(None);
                let search = planner.search(1000, asking).unwrap();
                let claims = planner.claims(&search, &Plans::default());
                let list = planner.candidates(&search, &Plans::default(), asking).1;
                let claimed = |pos| claims[planner.index(pos)];
                let [own, fire, far] = [p(2, 0), p(3, 0), p(4, 0)].map(claimed);
                ([own, fire, far], at_tile(&list, p(3, 0)).is_some())
            })
        };
        let none = u16::MAX;
        assert_eq!(run(None), ([0, 100, 200], false));
        assert_eq!(run(patrol(p(2, 0), 2)), ([0, 100, 200], false));
        assert_eq!(run(patrol(p(2, 0), 1)), ([0, 100, none], false));
        assert_eq!(run(patrol(p(2, 0), 0)), ([0, none, none], true));
        // Around the centre: beside the campfire it claims what it walks to, not its own tile.
        assert_eq!(run(patrol(p(4, 0), 1)), ([none, 100, 200], false));
    }
}

/// The budgets of red's hero's runs of the search in one [`search_and_walk`], and its outcome's
/// destination.
fn budgets(
    rules: &GameRuleset,
    state: &GameState,
    kept: Option<Plan>,
    alone: bool,
) -> (Vec<i32>, Option<Pos>) {
    let case = Case::new(state, rules);
    let mut plans = Plans::default();
    plans.set(HERO, kept);
    plans.1.on = true;
    let outcome = Reads::of(&case).red((state, rules), |planner| {
        search_and_walk(planner, &mut plans, alone, &mut stream())
    });
    let runs = plans.1.events.iter().map(|event| match event {
        TraceEvent::Search(search) => search.budget,
        event => panic!("{event:?}"),
    });
    (runs.collect(), walks_to(&outcome))
}

// covers: GAM-HER-007, CPU-PLN-008
#[test]
fn a_patrolling_hero_searches_at_most_200_a_tile_to_its_centre_and_its_radius() {
    let rules = fixture::rules();
    // Nothing to walk to but blue's hero, outside every patrol here; the far corner 1 551 away.
    let runs = |held, kept, alone| {
        let state = fires(&rules, &[], held, |s| blue_army(s, &[(IMP, 1)]));
        budgets(&rules, &state, kept, alone)
    };
    let far = Some(p(11, 11));
    assert_eq!(runs(None, None, false), (vec![1000, 2000], far));
    assert_eq!(runs(None, None, true), (vec![32_000], far));
    // On its centre: 200 a tile of the radius, one run, whatever is asked.
    assert_eq!(runs(patrol(p(0, 0), 2), None, false), (vec![400], None));
    assert_eq!(runs(patrol(p(0, 0), 2), None, true), (vec![400], None));
    // Away from it, columns plus rows (3 + 3) and the radius: the doubling stops at the bound.
    let off = patrol(p(3, 3), 1);
    assert_eq!(runs(off, None, false), (vec![1000, 1400], None));
    assert_eq!(runs(off, None, true), (vec![1400], None));
    // The centre's level is not read.
    let below = patrol(Pos::new(3, 3, 1), 1);
    assert_eq!(runs(below, None, false), (vec![1000, 1400], None));
    // A kept destination's budget held at the bound too; free, its cost beyond, the points left
    // and 200.
    let kept = Some(Plan {
        destination: p(9, 9),
        beyond: 3000,
        must_go: false,
    });
    assert_eq!(runs(off, kept, false), (vec![1400], None));
    let (free, _) = runs(None, kept, false);
    assert!(free[0] > 3200, "{free:?}");
}

/// Both players' turns by [`crate::computer::choose`] to the end of day `days` (each other
/// player's too), each command applied: red's moves, and the trace of its turns.
fn play(
    rules: &GameRuleset,
    state: &mut GameState,
    days: u32,
) -> (Vec<GameCommand>, Vec<TraceEvent>) {
    let mut memories = [Memory::new(), Memory::new()];
    memories[0].record(true);
    let mut rng = stream();
    let mut commands = Vec::new();
    while state.day() <= days {
        let player = state.turn_group()[0];
        let memory = &mut memories[player.index()];
        let command = crate::computer::choose(state, rules, player, memory, &mut rng).unwrap();
        let mut events: Vec<GameEvent> = Vec::new();
        apply(
            state,
            rules,
            Actor::Player(player),
            command.clone(),
            &mut events,
        )
        .unwrap_or_else(|e| panic!("{command:?}: {e:?}"));
        if player == RED {
            commands.push(command);
        }
        assert!(commands.len() < 400, "{commands:?}");
    }
    (commands, memories[0].take_record())
}

/// Whether `command` moves a hero on the map.
fn moves(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Adventure(h3_adventure::AdventureCommand::MoveHero { .. })
    )
}

// covers: GAM-HER-007, CPU-TRN-004, CPU-PLN-003
#[test]
fn a_whole_turn_keeps_a_patrolling_hero_s_destinations_inside_and_radius_0_still() {
    for human in [false, true] {
        let rules = crate::computer::towns::tests::rules_sized(40, 12);
        let game = |held| {
            wide_town(&rules, p(0, 0), |s| {
                s.players[0].human = human;
                s.heroes[0].patrol = held;
                // Blue keeps its town alone, so that no battle comes between.
                s.heroes.truncate(1);
            })
            .endless()
        };
        // Free, red's hero walks at once.
        let (free, _) = play(&rules, &mut game(None), 1);
        assert!(moves(&free[0]), "{free:?}");
        // A radius of 0: no search, no move, day after day; its points stay the engine's.
        let mut still = game(patrol(p(0, 0), 0));
        let (commands, trace) = play(&rules, &mut still, 3);
        assert!(!commands.iter().any(moves), "{commands:?}");
        let searched = |e: &TraceEvent| matches!(e, TraceEvent::Search(s) if s.hero == HERO);
        assert!(!trace.iter().any(searched));
        let hero = still.adventure().hero(HERO).unwrap();
        assert_eq!((hero.pos, hero.movement), (p(0, 0), hero.max_movement));
        // A small one: every candidate of its turns inside, somewhere it moves.
        let held = Patrol {
            centre: p(0, 0),
            radius: 3,
        };
        let mut small = game(Some(held));
        let (commands, trace) = play(&rules, &mut small, 3);
        assert!(commands.iter().any(moves), "{commands:?}");
        let candidates: Vec<Pos> = (trace.iter())
            .filter_map(|event| match event {
                TraceEvent::Search(search) if search.hero == HERO => Some(&search.candidates),
                _ => None,
            })
            .flatten()
            .copied()
            .collect();
        assert!(!candidates.is_empty());
        assert!(candidates.iter().all(|&at| held.allows(0, at)));
    }
}
