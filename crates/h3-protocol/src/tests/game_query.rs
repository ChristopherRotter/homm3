//! The whole game's queries (E16 M5 T11): a hero's moves on the wire are its reach (every tile's
//! points and path, over every move of the golden replays, flying and water-walking heroes' too),
//! a client's reads of the tree are the engine's and refuse a malformed one; a town's hall is
//! its owner's alone; a battle's targets are the battle's own query's for the side the player
//! owns. Over the connections: the answer takes no number and leaves the record untouched, a
//! query outside a running game is rejected as a command; the game's start tells each player the
//! town events that fired at its turn start inside the build, once. Since v111 (F4) a hero's route
//! on the wire is the engine's (before every move of the golden replays), its tiles end at the
//! destination, its days never fall and its today's steps are a walk `apply` accepts (each of
//! the replays' moves made today: the days past it are `h3-adventure`'s tests').

use std::collections::BTreeMap;
use std::format;
use std::string::String;
use std::string::ToString;
use std::vec;
use std::vec::Vec;

use h3_adventure::{AdventureCommand as EngineAdventure, Pos as EnginePos, Reach};
use h3_content::{CreatureTypeId, SpellId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::{
    Actor, GameCommand as EngineCommand, GameRuleset, GameSetup, GameState, Goal, Loss, NoopSink,
    Victory, apply, legal_moves, legal_route, monster_glance, tile_glance,
};

use super::game_event::guild_wire;
use super::game_fold::{golden, one};
use super::game_seats::{MAP, OPTIONS, end_turn, join, send, to, token};
use super::game_session::duel;
use super::wire::moves as tree;
use crate::map;
use crate::map::game::{
    answer, book_spell, cast_reject, events, glance, held, manifest, moves, pos, puzzle, rumour,
    scenario, tile_glance as tile_glance_wire, town_screen,
};
use crate::session::ConnId;
use crate::session::game::{GameOutbound, GameSession};
use crate::wire::game::{
    AllyHero, AllyScreen, AllySeen, Amount, ArmyStack, Artifact, ArtifactAt, ArtifactPlace,
    ArtifactSale, DIRECTIONS, Formation, GameAnswer, GameEvent, GameQuery, GameReject,
    GlanceAnswer, GuardKind, HeldDetails, HeldLift, HeldRefusal, HeldStep, HeroFacts,
    LeaderStatistic, Merchants, MonsterGlance, MovedArtifact, Moves, Pos, Puzzle, PuzzlePictures,
    PuzzleTile, Route, Rumour, SkillLevel, SpellTargets, StackFacts, StockEntry, TileGlance,
    TownArmy, TownOffer, UpgradeOffer, Ways, WaysStep, WaysWriter,
};
use crate::wire::{ClientMessage, Query, ServerMessage, WireU64};

/// A tile of the test tree's level.
const fn at(x: u16, y: u16) -> Pos {
    Pos { x, y, level: 0 }
}

/// A tile's sort key: row by row.
const fn key(p: &Pos) -> (u8, u16, u16) {
    (p.level, p.y, p.x)
}

/// What the golden replays' moves held.
#[derive(Debug, Default)]
struct Seen {
    reaches: usize,
    tiles: usize,
    /// Reaches whose tree has a node no path ends on: a flying or water-walking hero's pass.
    passing: usize,
    /// Reachable tiles a monster guards (v109).
    guarded: usize,
}

/// Checks the wire's `tree` against `reach` in `state`: its tile and points, every tile's points
/// and path (each node's path built once), the tiles a monster guards (v109: the engine's
/// `guard_of`, each tile's node once, ascending), and a client's reads on a sample of them.
fn same(
    reach: &Reach,
    tree: &Moves,
    (state, rules): (&GameState, &GameRuleset),
    name: &str,
    seen: &mut Seen,
) {
    let origin = pos(reach.origin());
    assert_eq!(tree.origin, origin, "{name}");
    assert_eq!(
        Some(tree.points),
        reach.points_left(reach.origin()),
        "{name}"
    );
    let nodes = tree.nodes().unwrap();
    let mut paths: Vec<Vec<Pos>> = vec![Vec::new()];
    for (k, &step) in tree.steps.iter().enumerate() {
        let mut path = paths[usize::try_from(step >> 3).unwrap()].clone();
        path.push(nodes[k + 1]);
        paths.push(path);
    }
    let mut wire: Vec<(Pos, u32, Vec<Pos>)> = (1..nodes.len())
        .filter(|&k| tree.left[k - 1] > 0)
        .map(|k| (nodes[k], tree.left[k - 1] - 1, paths[k].clone()))
        .collect();
    let mut engine: Vec<(Pos, u32, Vec<Pos>)> = reach
        .tiles()
        .map(|(tile, points)| {
            let path = reach.path(tile).unwrap().into_iter().map(pos).collect();
            (pos(tile), points, path)
        })
        .collect();
    wire.sort_by_key(|(tile, _, _)| key(tile));
    engine.sort_by_key(|(tile, _, _)| key(tile));
    assert_eq!(wire, engine, "{name}");
    let mut listed = tree.tiles();
    listed.sort_by_key(|(tile, _)| key(tile));
    let points: Vec<(Pos, u32)> = engine.iter().map(|(t, p, _)| (*t, *p)).collect();
    assert_eq!(listed, points, "{name}");
    for (tile, points, path) in engine.iter().step_by(23) {
        assert_eq!(tree.points_left(*tile), Some(*points), "{name}");
        assert_eq!(tree.path(*tile).as_ref(), Some(path), "{name}");
    }
    assert_eq!(tree.path(origin), Some(Vec::new()));
    let mut guarded: Vec<Pos> = reach
        .tiles()
        .filter(|&(tile, _)| {
            state
                .adventure()
                .guard_of(rules.adventure(), tile)
                .is_some()
        })
        .map(|(tile, _)| pos(tile))
        .collect();
    let mut told = tree.guarded_tiles();
    assert!(tree.guarded.is_sorted(), "{name}");
    assert_eq!(told.len(), tree.guarded.len(), "{name}");
    told.sort_by_key(key);
    guarded.sort_by_key(key);
    assert_eq!(told, guarded, "{name}");
    seen.guarded += guarded.len();
    seen.reaches += 1;
    seen.tiles += engine.len();
    seen.passing += usize::from(nodes.len() > engine.len() + 1);
}

#[test]
fn a_heros_moves_on_the_wire_are_its_reach_before_every_move_of_the_golden_replays() {
    let mut seen = Seen::default();
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in &replay.commands {
            if let EngineCommand::Adventure(EngineAdventure::MoveHero { hero, .. }) = command {
                let reach = legal_moves(&state, rules, *actor, *hero).unwrap();
                let tree = moves(&reach, &state, rules);
                same(&reach, &tree, (&state, rules), name, &mut seen);
                // The player's question is answered with the tree.
                let Actor::Player(player) = *actor else {
                    panic!("{name}: the system moves no hero");
                };
                let query = GameQuery::Moves { hero: hero.raw() };
                let expected = GameAnswer::Moves {
                    hero: hero.raw(),
                    moves: Some(tree),
                };
                assert_eq!(answer(&state, rules, player, query), expected);
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(seen.reaches > 1_000, "{seen:?}");
    assert!(seen.tiles > 100_000, "{seen:?}");
    assert!(seen.passing > 0, "{seen:?}");
    assert!(seen.guarded > 0, "{seen:?}");
}

// covers: ADV-INF-006
#[test]
fn a_monster_on_the_wire_is_the_engines_glance_each_answer_by_its_kind() {
    // E12 T31 (v144): the count and the answer as the engine gives them.
    let engine = |answer| h3_game::MonsterGlance { count: 7, answer };
    let wire = |answer| MonsterGlance { count: 7, answer };
    let pairs = [
        (h3_game::GlanceAnswer::Fight, GlanceAnswer::Fight),
        (h3_game::GlanceAnswer::Flee, GlanceAnswer::Flee),
        (h3_game::GlanceAnswer::Join, GlanceAnswer::Join),
        (
            h3_game::GlanceAnswer::JoinForGold { price: 140 },
            GlanceAnswer::JoinForGold { price: 140 },
        ),
    ];
    for (ours, theirs) in pairs {
        assert_eq!(glance(engine(ours)), wire(theirs));
    }
}

// covers: ADV-INF-006
#[test]
fn a_monster_query_answers_each_heros_owner_by_the_engine_at_the_start_of_the_golden_replays() {
    // E12 T31 (v144): every hero's owner asks about every monster of the map by that hero, and
    // another player by the same hero; the wire's answer is the engine's own.
    let mut asked = 0;
    golden(|name, rules, setup, replay| {
        let state = replay.new_game(rules, setup).unwrap();
        let adventure = state.adventure();
        let monsters: Vec<_> = (adventure.map().objects().iter())
            .filter(|object| object.monster.is_some())
            .map(|object| object.anchor)
            .collect();
        for hero in adventure.heroes() {
            for &at in &monsters {
                for player in [hero.owner, PlayerId::new((hero.owner.raw() + 1) % 8)] {
                    let engine =
                        monster_glance(&state, rules, Actor::Player(player), (hero.id, at));
                    let query = GameQuery::Monster {
                        hero: hero.id.raw(),
                        at: pos(at),
                    };
                    let expected = GameAnswer::Monster {
                        hero: hero.id.raw(),
                        at: pos(at),
                        glance: engine.map(glance),
                    };
                    assert_eq!(answer(&state, rules, player, query), expected, "{name}");
                    asked += 1;
                }
            }
        }
    });
    assert!(asked > 1_000, "{asked}");
}

// covers: ADV-INF-009
#[test]
fn a_tile_query_answers_the_engines_glance_at_the_start_of_the_golden_replays() {
    // E24 L3 (v171): a player asks about every object's anchor and the tile left of it; the wire's
    // answer is the engine's own.
    let (mut asked, mut dug, mut guarded) = (0, 0, 0);
    golden(|name, rules, setup, replay| {
        let state = replay.new_game(rules, setup).unwrap();
        let player = PlayerId::new(0);
        for object in state.adventure().map().objects() {
            let at = object.anchor;
            for at in [at, EnginePos::new(at.x.saturating_sub(1), at.y, at.level)] {
                let engine = tile_glance(&state, rules, Actor::Player(player), at);
                let wire = engine.as_ref().map(|glance| {
                    let kind = |k: &h3_game::GuardKind| GuardKind {
                        creature: k.creature.raw(),
                        count_word: k.count_word,
                    };
                    TileGlance {
                        diggable: glance.diggable,
                        guards: glance.guards.iter().map(kind).collect(),
                        seer: glance.seer,
                    }
                });
                asked += usize::from(wire.is_some());
                dug += usize::from(wire.as_ref().is_some_and(|w| w.diggable));
                guarded += usize::from(wire.as_ref().is_some_and(|w| !w.guards.is_empty()));
                let expected = GameAnswer::Tile {
                    at: pos(at),
                    glance: wire,
                };
                let query = GameQuery::Tile { at: pos(at) };
                assert_eq!(answer(&state, rules, player, query), expected, "{name}");
            }
        }
    });
    assert!(asked > 100 && dug > 10, "{asked} {dug} {guarded}");
    // A guard's kind by its handle.
    let engine = h3_game::TileGlance {
        diggable: false,
        guards: vec![h3_game::GuardKind {
            creature: CreatureTypeId::from_raw(5),
            count_word: 3,
        }],
        seer: Some(7),
    };
    let wire = TileGlance {
        diggable: false,
        guards: vec![GuardKind {
            creature: 5,
            count_word: 3,
        }],
        seer: Some(7),
    };
    assert_eq!(tile_glance_wire(&engine), wire);
}

// covers: ADV-MOV-012
#[test]
fn a_heros_route_on_the_wire_is_the_mouse_search_before_every_move_of_the_golden_replays() {
    let mut routes = 0;
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in &replay.commands {
            if let EngineCommand::Adventure(EngineAdventure::MoveHero { hero, path }) = command {
                let Actor::Player(player) = *actor else {
                    panic!("{name}: the system moves no hero");
                };
                let to = *path.last().unwrap();
                let route = legal_route(&state, rules, *actor, (*hero, to));
                let wire = route.as_ref().map(|route| Route {
                    origin: pos(route.origin),
                    steps: route.steps.iter().map(|step| step.direction).collect(),
                    days: route.steps.iter().map(|step| step.day).collect(),
                });
                let query = GameQuery::Route {
                    hero: hero.raw(),
                    to: pos(to),
                };
                let expected = GameAnswer::Route {
                    hero: hero.raw(),
                    to: pos(to),
                    route: wire.clone(),
                };
                assert_eq!(answer(&state, rules, player, query), expected, "{name}");
                if let (Some(route), Some(wire)) = (route, wire) {
                    routes += 1;
                    let tiles = wire.tiles().unwrap();
                    assert_eq!(tiles.last(), Some(&pos(to)), "{name}");
                    assert!(wire.days.windows(2).all(|d| d[0] <= d[1]), "{name}");
                    let today: Vec<_> = (route.steps.iter())
                        .take_while(|step| step.day == 0)
                        .map(|step| step.pos)
                        .collect();
                    if !today.is_empty() {
                        let walk = EngineAdventure::MoveHero {
                            hero: *hero,
                            path: today,
                        };
                        let mut probe = state.clone();
                        let walked = EngineCommand::Adventure(walk);
                        apply(&mut probe, rules, *actor, walked, &mut NoopSink)
                            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
                    }
                }
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(routes > 1_000, "{routes}");
}

/// The routes `ways` tells, by their tiles, as [`Route`] tells each.
fn routes(ways: &Ways) -> BTreeMap<(u16, u16), Route> {
    let tree = ways.tree().expect("the ways read");
    let chain = |end: usize| {
        let mut steps = vec![(tree[end].at, tree[end].day)];
        let mut before = tree[end].before;
        while let Some(k) = before.map(|k| k as usize) {
            steps.push((tree[k].at, tree[k].day));
            before = tree[k].before;
        }
        steps.reverse();
        steps
    };
    let mut routes = BTreeMap::new();
    for end in (0..tree.len()).filter(|&k| tree[k].end) {
        let chain = chain(end);
        let mut from = ways.origin;
        let mut steps = Vec::new();
        for &(at, _) in &chain {
            let by = |(dx, dy): (i8, i8)| {
                let x = from.x.checked_add_signed(i16::from(dx));
                (x, from.y.checked_add_signed(i16::from(dy))) == (Some(at.x), Some(at.y))
            };
            let direction = DIRECTIONS.iter().position(|&step| by(step)).unwrap();
            steps.push(u8::try_from(direction).unwrap());
            from = at;
        }
        let route = Route {
            origin: ways.origin,
            steps,
            days: chain.iter().map(|&(_, day)| day).collect(),
        };
        assert_eq!(
            routes.insert((from.x, from.y), route),
            None,
            "one route a tile"
        );
    }
    routes
}

// covers: ADV-MOV-012
#[test]
fn a_heros_ways_on_the_wire_are_its_routes_to_every_tile() {
    let (mut asked, mut seen) = (0, 0);
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (k, (actor, command)) in replay.commands.iter().enumerate() {
            if let EngineCommand::Adventure(EngineAdventure::MoveHero { hero, .. }) = command
                && k % 160 == 0
            {
                let Actor::Player(player) = *actor else {
                    panic!("{name}: the system moves no hero");
                };
                let hero = hero.raw();
                let told = answer(&state, rules, player, GameQuery::Ways { hero });
                let GameAnswer::Ways {
                    hero: of,
                    ways: Some(ways),
                } = told
                else {
                    panic!("{name}: {told:?}");
                };
                assert_eq!(of, hero);
                let routes = routes(&ways);
                let map = &setup.map;
                let level = ways.origin.level;
                // Every eleventh tile of the hero's level, each its own route's or none.
                for (x, y) in (0..map.height).flat_map(|y| (0..map.width).map(move |x| (x, y))) {
                    if (u32::from(x) + 3 * u32::from(y)) % 11 == 0 {
                        let to = Pos { x, y, level };
                        let query = GameQuery::Route { hero, to };
                        let alone = answer(&state, rules, player, query);
                        let route = routes.get(&(x, y)).cloned();
                        seen += usize::from(route.is_some());
                        assert_eq!(alone, GameAnswer::Route { hero, to, route }, "{name}");
                    }
                }
                asked += 1;
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(asked > 10 && seen > 500, "{asked} {seen}");
}

#[test]
fn a_client_reads_the_ways_and_refuses_malformed_ones() {
    // East, then south-east from it; from the second step a day later north, 40 days on.
    let mut writer = WaysWriter::default();
    writer.step(0, (2, 0, true));
    writer.step(1, (3, 0, false));
    writer.step(2, (0, 1, true));
    writer.step(2, (4, 41, true));
    let ways = writer.done(at(5, 5));
    assert_eq!(ways.steps, "KjA4AAcoB");
    let step = |x, y, day, before, end| WaysStep {
        at: at(x, y),
        day,
        before,
        end,
    };
    let tree = [
        step(6, 5, 0, None, true),
        step(7, 6, 0, Some(0), false),
        step(7, 5, 1, Some(1), true),
        step(7, 7, 41, Some(1), true),
    ];
    assert_eq!(ways.tree().as_deref(), Some(&tree[..]));
    let read = |origin, steps: &str| {
        let steps = steps.to_string();
        Ways { origin, steps }.tree()
    };
    assert_eq!(read(at(5, 5), ""), Some(vec![]));
    for (text, why) in [
        ("K!", "no character of it"),
        ("KjA4A", "no days"),
        ("Kj", "no step to go on from"),
        ("KjB", "a step not written yet"),
        ("KjggggggB", "one far past the last"),
        ("KjggggggE", "a number past 32 bits"),
        ("Kjggggggg", "a number without an end"),
        ("Kj______D", "a step past 32 bits"),
        ("KjAj______D", "one past them after another"),
        ("a______D", "a day past 32 bits"),
        ("a-_____D0AA", "a day past them after the largest"),
        ("a-_____D0A______D", "a day past them by the days alone"),
    ] {
        assert_eq!(read(at(5, 5), text), None, "{why}");
    }
    let last = read(at(5, 5), "a-_____D").unwrap();
    assert_eq!(last[0].day, u32::MAX);
    // Off the map's range, both ways.
    for text in ["G", "A"] {
        assert_eq!(read(at(0, 0), text), None);
    }
}

#[test]
fn a_client_reads_a_route_and_refuses_a_malformed_one() {
    let route = Route {
        origin: at(5, 5),
        steps: vec![2, 3, 0],
        days: vec![0, 0, 1],
    };
    assert_eq!(route.tiles(), Some(vec![at(6, 5), at(7, 6), at(7, 5)]));
    let short = Route {
        days: vec![0],
        ..route.clone()
    };
    assert_eq!(short.tiles(), None);
    let odd = Route {
        steps: vec![8],
        days: vec![0],
        ..route.clone()
    };
    assert_eq!(odd.tiles(), None);
    let off = Route {
        origin: at(0, 0),
        steps: vec![6],
        days: vec![0],
    };
    assert_eq!(off.tiles(), None);
    // E09 T75 (`cross-lane`, the user): a step off the map's top, the row's overflow.
    let up = Route {
        origin: at(5, 0),
        steps: vec![0],
        days: vec![0],
    };
    assert_eq!(up.tiles(), None);
}

#[test]
fn a_client_reads_the_tree_and_refuses_a_malformed_one() {
    let tree = tree();
    assert_eq!(
        tree.nodes(),
        Some(vec![at(5, 5), at(6, 5), at(7, 6), at(5, 4), at(6, 4)])
    );
    assert_eq!(
        tree.tiles(),
        [(at(6, 5), 1400), (at(7, 6), 1200), (at(6, 4), 1300)]
    );
    assert_eq!(tree.points_left(at(5, 5)), Some(1500));
    assert_eq!(tree.points_left(at(7, 6)), Some(1200));
    // A tile the path passes, and one off the tree, are not reachable.
    assert_eq!(tree.points_left(at(5, 4)), None);
    assert_eq!(tree.points_left(at(9, 9)), None);
    assert_eq!(tree.path(at(5, 5)), Some(Vec::new()));
    assert_eq!(tree.path(at(7, 6)), Some(vec![at(6, 5), at(7, 6)]));
    assert_eq!(tree.path(at(6, 4)), Some(vec![at(5, 4), at(6, 4)]));
    assert_eq!(tree.path(at(5, 4)), None);
    assert_eq!(tree.path(at(9, 9)), None);
    // v109: the guarded node's tile; a node out of the tree, node 0 and a passed node name none.
    assert_eq!(tree.guarded_tiles(), [at(7, 6)]);
    let odd = Moves {
        guarded: vec![0, 2, 3, 9],
        ..tree.clone()
    };
    assert_eq!(odd.guarded_tiles(), [at(7, 6)]);
    // Malformed: the lists' lengths differ, a parent not earlier, a step off the map's range in
    // either direction.
    let short = Moves {
        left: vec![1],
        ..tree.clone()
    };
    let later = Moves {
        steps: vec![2, 2 * 8],
        left: vec![1, 1],
        ..tree.clone()
    };
    let west = Moves {
        origin: at(0, 5),
        steps: vec![6],
        left: vec![1],
        ..tree.clone()
    };
    let north = Moves {
        origin: at(5, 0),
        steps: vec![0],
        left: vec![1],
        ..tree.clone()
    };
    for malformed in [short, later, west, north] {
        assert_eq!(malformed.nodes(), None, "{malformed:?}");
        assert!(malformed.tiles().is_empty(), "{malformed:?}");
        assert_eq!(malformed.path(at(6, 5)), None, "{malformed:?}");
        assert_eq!(malformed.points_left(at(6, 5)), None, "{malformed:?}");
        assert!(malformed.guarded_tiles().is_empty(), "{malformed:?}");
        // The hero's own tile is its own.
        let origin = malformed.origin;
        assert_eq!(malformed.points_left(origin), Some(1500), "{malformed:?}");
    }
}

/// The rules, the setup and the seed of the golden replay `builds-events-s1`: red's town events
/// fire on day 1, inside the build.
fn builds() -> (GameRuleset, GameSetup, u64) {
    let (rules, setup, replay) = one("builds-events-s1");
    (rules, setup, replay.seed)
}

#[test]
fn a_towns_hall_is_its_owners_alone() {
    let (rules, setup, seed) = builds();
    let mut out = Vec::new();
    let session = GameSession::start(
        &rules,
        &setup,
        seed,
        manifest(&rules, MAP),
        OPTIONS,
        &mut out,
    )
    .unwrap();
    let state = session.state();
    let towns = state.adventure().map().towns().len();
    assert!(towns > 1);
    let mut owned = 0;
    for player in [PlayerId::new(0), PlayerId::new(1)] {
        for town in (0..=u16::MAX).take(towns + 1) {
            let query = GameQuery::TownOffer { town };
            let offer = state.town_offer(&rules, player, TownId::new(town));
            let expected = offer.map(|o| TownOffer {
                possible: WireU64(o.possible.bits()),
                buildable: WireU64(o.buildable.bits()),
                payable: WireU64(o.payable.bits()),
            });
            owned += usize::from(expected.is_some());
            assert_eq!(
                session.query(player, query),
                Ok(GameAnswer::TownOffer {
                    town,
                    offer: expected
                })
            );
        }
    }
    // Each player's own towns; another's and one beyond the map's are none of its.
    assert!(owned >= 2, "{owned}");
    let outside = PlayerId::new(9);
    assert_eq!(
        session.query(outside, GameQuery::TownOffer { town: 0 }),
        Ok(GameAnswer::TownOffer {
            town: 0,
            offer: None
        })
    );
    assert_eq!(
        session.query(outside, GameQuery::Moves { hero: 0 }),
        Ok(GameAnswer::Moves {
            hero: 0,
            moves: None
        })
    );
}

#[test]
fn a_battles_targets_are_its_own_querys_for_the_players_side() {
    let (mut checked, mut aimed, mut wholes) = (0, 0, 0);
    let nothing = || GameAnswer::BattleTargets {
        spells: vec![],
        creature: vec![],
    };
    golden(|_, rules, setup, replay| {
        if checked > 200 {
            return;
        }
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in &replay.commands {
            for player in (0..=u8::MAX).take(state.players()).map(PlayerId::new) {
                let queries = [Query::CreatureCastTargets {}].into_iter();
                let Some((battle, side)) = state
                    .battle(player)
                    .and_then(|battle| battle.side_of(player).map(|side| (battle, side)))
                else {
                    let query = GameQuery::Battle {
                        query: Query::CastTargets { spell: 0 },
                    };
                    let none = GameAnswer::Battle { targets: vec![] };
                    assert_eq!(answer(&state, rules, player, query), none);
                    let whole = answer(&state, rules, player, GameQuery::BattleTargets);
                    assert_eq!(whole, nothing());
                    continue;
                };
                let spells = map::castable(battle.state(), rules.battle(), side);
                // The turn's whole (E24 M8 T10, v163), for the side to act: each query's own answer.
                if battle.state().side_to_act() == Some(side) {
                    let one = |query| map::query(battle.state(), rules.battle(), side, query);
                    let whole = GameAnswer::BattleTargets {
                        spells: (spells.iter())
                            .map(|&spell| SpellTargets {
                                spell,
                                targets: one(Query::CastTargets { spell }),
                            })
                            .collect(),
                        creature: one(Query::CreatureCastTargets {}),
                    };
                    assert_eq!(
                        answer(&state, rules, player, GameQuery::BattleTargets),
                        whole
                    );
                    wholes += spells.len();
                } else {
                    assert_eq!(
                        answer(&state, rules, player, GameQuery::BattleTargets),
                        nothing()
                    );
                }
                let casts = spells.iter().map(|&spell| Query::CastTargets { spell });
                for query in queries.chain(casts) {
                    let targets = map::query(battle.state(), rules.battle(), side, query);
                    aimed += usize::from(!targets.is_empty());
                    let expected = GameAnswer::Battle { targets };
                    let asked = GameQuery::Battle { query };
                    assert_eq!(answer(&state, rules, player, asked), expected);
                    checked += 1;
                }
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(checked > 200, "{checked}");
    assert!(aimed > 0, "{aimed}");
    assert!(wholes > 0, "{wholes}");
}

#[test]
fn a_battle_turns_targets_whole_are_bounded_for_a_hero_of_every_spell() {
    // E24 M8 T10 (v163; MCL-Q171 (b)): the golden battle between players at a town, both heroes
    // with every spell in their books and the points for each.
    let (rules, mut setup, replay) = one("towns-visitor-s1");
    let core = rules.core();
    let is_book = |a: &h3_content::ArtifactType| {
        (a.effects.iter()).any(|e| matches!(e, h3_content::CompiledHeroEffect::SpellBook))
    };
    let book = core.artifacts().iter().position(is_book).unwrap();
    let book = h3_content::ArtifactTypeId::from_index(book).unwrap();
    let worn = h3_heroes::wearing(core, &[book.into()]);
    for hero in &mut setup.heroes {
        hero.details.primary = Some([30, 30, 99, 99]);
        hero.details.spells = Some(
            (0..core.spells().len())
                .filter_map(SpellId::from_index)
                .filter(|&id| {
                    let spell = core.spell(id).unwrap();
                    spell.category != h3_content::SpellCategory::Ability
                })
                .collect(),
        );
        hero.details.artifacts = Some(h3_game::HeroArtifactsSetup {
            worn: worn.clone(),
            backpack: vec![],
        });
    }
    let mut state = GameState::new(&rules, &setup, replay.seed).unwrap();
    let (actor, attack) = &replay.commands[0];
    apply(&mut state, &rules, *actor, attack.clone(), &mut NoopSink).unwrap();
    let player = (0..2)
        .map(PlayerId::new)
        .find(|p| {
            let battle = state.battle(*p).unwrap();
            battle.state().side_to_act() == battle.side_of(*p)
        })
        .unwrap();
    let whole = answer(&state, &rules, player, GameQuery::BattleTargets);
    let GameAnswer::BattleTargets { spells, creature } = &whole else {
        panic!("{whole:?}")
    };
    // At most every spell of a book, each at most a target per hex, per stack and none.
    assert!(spells.len() > 40, "{}", spells.len());
    let most = spells.iter().map(|s| s.targets.len()).max().unwrap();
    assert!(
        (100..=h3_battle::MAX_CAST_TARGETS).contains(&most),
        "{most}"
    );
    assert!(creature.len() <= h3_battle::MAX_CAST_TARGETS);
    // One frame of tens of kilobytes at most (24 KB here).
    let frame = crate::codec::encode_text(&ServerMessage::GameAnswer {
        n: u32::MAX,
        seq: u32::MAX,
        answer: whole.clone(),
    });
    assert!((10_000..100_000).contains(&frame.len()), "{}", frame.len());
}

#[test]
fn the_thieves_guild_is_the_engines_for_the_asking_player() {
    // E09 T39b2 (v74): the guild a seat asks for is `h3_game::thieves_guild` for its player, its
    // rows and players whole (`guild_wire`, test-side); none outside the player's turn or without
    // a Tavern, and none for a player not in the game; before each of the golden replays' first
    // 30 commands.
    let (mut shown, mut none) = (0, 0);
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in replay.commands.iter().take(30) {
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                let engine = h3_game::thieves_guild(&state, rules, player);
                shown += usize::from(engine.is_some());
                none += usize::from(engine.is_none());
                let expected = GameAnswer::ThievesGuild {
                    guild: engine.as_ref().map(guild_wire),
                };
                let asked = answer(&state, rules, player, GameQuery::ThievesGuild);
                assert_eq!(asked, expected, "{name}");
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(shown > 0 && none > 0, "{shown} {none}");
}

// covers: GAM-RUM-005
#[test]
fn the_rumour_is_the_engines_for_the_asking_player() {
    // E24 M6 T6c1a (v149): the rumour a seat asks for is `h3_game::rumour` for its player, on the
    // wire by `rumour`; none outside the player's turn or without a Tavern, and none for a player
    // not in the game; before each of the golden replays' first 30 commands.
    let (mut shown, mut none) = (0, 0);
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in replay.commands.iter().take(30) {
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                let engine = h3_game::rumour(&state, rules, player);
                shown += usize::from(engine.is_some());
                none += usize::from(engine.is_none());
                let expected = GameAnswer::Rumour {
                    rumour: engine.map(rumour),
                };
                let asked = answer(&state, rules, player, GameQuery::Rumour);
                assert_eq!(asked, expected, "{name}");
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(shown > 0 && none > 0, "{shown} {none}");
}

// covers: GAM-RES-003, GAM-RES-004, TWN-INC-001, GAM-HCP-002
#[test]
fn the_day_s_income_is_the_engines_for_the_asking_player() {
    // E24 L10 (v171): each player's day's income as `GameState::day_income` gives it for a day that
    // begins no week, the resources of no amount left out; none for a player not in the game;
    // before each of the golden replays' first 30 commands.
    let (mut shown, mut none) = (0, 0);
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in replay.commands.iter().take(30) {
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                let GameAnswer::Income { income } =
                    answer(&state, rules, player, GameQuery::Income)
                else {
                    panic!("{name}: no income");
                };
                let Some(income) = income else {
                    assert_eq!(player.index(), state.players(), "{name}");
                    none += 1;
                    continue;
                };
                let mut by = vec![0; rules.core().resources().len()];
                for amount in &income {
                    assert!(amount.amount > 0, "{name}: {amount:?}");
                    by[usize::from(amount.resource)] = amount.amount;
                }
                assert_eq!(by, state.day_income(rules, player, false), "{name}");
                shown += usize::from(!income.is_empty());
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(shown > 0 && none > 0, "{shown} {none}");
}

// covers: GAM-HER-004, HER-ART-001
#[test]
fn a_held_artifact_is_the_engines_for_the_asking_player() {
    // E24 M6 T9 (v161): each hero's first positions and backpack artifact held, for each player,
    // onto itself and the next hero, before each of the golden replays' first 6 commands.
    let (mut shown, mut none) = (0, 0);
    let places = (0..8)
        .map(|position| ArtifactPlace::Worn { position })
        .chain([ArtifactPlace::Backpack { index: 0 }]);
    let engine_place = |place| match place {
        ArtifactPlace::Worn { position } => {
            h3_heroes::ArtifactPlace::Worn(h3_heroes::Position(usize::from(position)))
        }
        ArtifactPlace::Backpack { index } => h3_heroes::ArtifactPlace::Backpack(index.into()),
    };
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in replay.commands.iter().take(6) {
            let heroes: Vec<u16> = (state.adventure().heroes().iter())
                .map(|hero| hero.id.raw())
                .take(4)
                .collect();
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                for (hero, place) in
                    (heroes.iter()).flat_map(|&hero| places.clone().map(move |place| (hero, place)))
                {
                    for onto in [hero, heroes[0]] {
                        let off = (HeroId::new(hero), engine_place(place));
                        let onto_hero = HeroId::new(onto);
                        // Just taken up, and since v167 after it was dropped where it was.
                        for steps in [vec![], vec![place; 2], vec![place]] {
                            let drops = steps.iter().map(|&at| h3_heroes::HeldStep::Drop {
                                hero: HeroId::new(hero),
                                at: engine_place(at),
                            });
                            let drops: Vec<_> = drops.collect();
                            let engine = h3_game::held_artifact(
                                &state, rules, player, off, onto_hero, &drops,
                            );
                            shown += usize::from(engine.is_some());
                            none += usize::from(engine.is_none());
                            let expected = GameAnswer::Held {
                                hero,
                                place,
                                onto,
                                held: engine.as_ref().map(held),
                            };
                            let steps = steps.into_iter().map(|place| HeldStep::Drop {
                                to: ArtifactAt { hero, place },
                            });
                            let query = GameQuery::Held {
                                hero,
                                place,
                                onto,
                                steps: steps.collect(),
                            };
                            let asked = answer(&state, rules, player, query);
                            assert_eq!(asked, expected, "{name}");
                        }
                    }
                }
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(shown > 0 && none > 0, "{shown} {none}");
}

// covers: GAM-HER-004, HER-ART-001
#[test]
fn a_held_artifact_goes_by_its_numbers() {
    // E24 M6 T9 (v161, its lifts v162, without a place v167): details and facts by hero, positions
    // by number, each refusal and either place.
    let details = h3_heroes::HeroDetails {
        hero_type: h3_content::HeroTypeId::from_raw(2),
        level: 1,
        experience: 0,
        offered: h3_heroes::OfferLevels {
            wisdom: 0,
            school: 0,
        },
        primary: [1; 4],
        skills: vec![],
        worn: vec![None; 4],
        backpack: vec![],
        spells: vec![],
        mana: 10,
    };
    let engine = |refusal, back| h3_game::HeldArtifact {
        details: vec![(HeroId::new(9), details.clone())],
        facts: vec![],
        takes: vec![h3_heroes::Position(3), h3_heroes::Position(usize::MAX)],
        lifts: [
            (5, Some((HeroId::new(7), 2))),
            (6, None),
            (usize::MAX, None),
        ]
        .map(|(at, to)| h3_game::HeldLift {
            at: h3_heroes::Position(at),
            to,
        })
        .to_vec(),
        refusal,
        back,
    };
    let backpack = h3_heroes::ArtifactPlace::Backpack(4);
    let worn = h3_heroes::ArtifactPlace::Worn(h3_heroes::Position(3));
    for (refusal, back, wired, at) in [
        (None, worn, None, ArtifactPlace::Worn { position: 3 }),
        (
            Some(h3_game::HeldRefusal::Full),
            backpack,
            Some(HeldRefusal::Full),
            ArtifactPlace::Backpack { index: 4 },
        ),
        (
            Some(h3_game::HeldRefusal::Large),
            worn,
            Some(HeldRefusal::Large),
            ArtifactPlace::Worn { position: 3 },
        ),
    ] {
        let wire = held(&engine(refusal, back));
        assert_eq!((wire.refusal, wire.back), (wired, at));
        assert_eq!((wire.takes, wire.facts), (vec![3], vec![]));
        let to = ArtifactAt {
            hero: 7,
            place: ArtifactPlace::Backpack { index: 2 },
        };
        let lifts = [(5, Some(to)), (6, None)];
        assert_eq!(
            wire.lifts,
            lifts.map(|(position, to)| HeldLift { position, to })
        );
        let [HeldDetails { hero: 9, details }] = &wire.details[..] else {
            panic!("{:?}", wire.details);
        };
        assert_eq!((details.hero_type, details.worn.len()), (2, 4));
    }
}

// covers: GAM-RUM-001
#[test]
fn a_rumour_goes_by_its_kind_and_numbers() {
    // E24 M6 T6c1a (v149): a player by its id, a region by its place in the names' order (from
    // the north clockwise, the centre last), a terrain by its handle, a statistic by its name.
    let engine = [
        h3_game::Rumour::Text { row: 7 },
        h3_game::Rumour::Map { index: 2 },
        h3_game::Rumour::Leader {
            statistic: h3_game::LeaderStatistic::Obelisks,
            player: PlayerId::new(3),
        },
        h3_game::Rumour::Leader {
            statistic: h3_game::LeaderStatistic::Artifacts,
            player: PlayerId::new(0),
        },
        h3_game::Rumour::Leader {
            statistic: h3_game::LeaderStatistic::Army,
            player: PlayerId::new(1),
        },
        h3_game::Rumour::Leader {
            statistic: h3_game::LeaderStatistic::Income,
            player: PlayerId::new(2),
        },
        h3_game::Rumour::GrailRegion {
            region: h3_game::Region::SouthWest,
            underground: true,
        },
        h3_game::Rumour::GrailTerrain {
            terrain: h3_content::TerrainId::from_raw(4),
        },
    ];
    let wire = [
        Rumour::Text { row: 7 },
        Rumour::Map {
            index: 2,
            text: None,
        },
        Rumour::Leader {
            statistic: LeaderStatistic::Obelisks,
            player: 3,
        },
        Rumour::Leader {
            statistic: LeaderStatistic::Artifacts,
            player: 0,
        },
        Rumour::Leader {
            statistic: LeaderStatistic::Army,
            player: 1,
        },
        Rumour::Leader {
            statistic: LeaderStatistic::Income,
            player: 2,
        },
        Rumour::GrailRegion {
            region: 5,
            underground: true,
        },
        Rumour::GrailTerrain { terrain: 4 },
    ];
    assert_eq!(engine.map(rumour), wire);
}

#[test]
fn the_puzzle_is_the_engines_for_the_asking_player() {
    // E09 T81b1 (v125): the puzzle a seat asks for is `h3_game::puzzle` for its player, on the
    // wire by `puzzle`; none for a player not in the game; at the golden replays' starts.
    let (mut shown, mut none) = (0, 0);
    golden(|name, rules, setup, replay| {
        let state = replay.new_game(rules, setup).unwrap();
        for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
            let engine = h3_game::puzzle(&state, rules, player);
            shown += usize::from(engine.is_some());
            none += usize::from(engine.is_none());
            let expected = GameAnswer::Puzzle {
                puzzle: engine.as_ref().map(puzzle),
            };
            assert_eq!(
                answer(&state, rules, player, GameQuery::Puzzle),
                expected,
                "{name}"
            );
        }
    });
    assert!(shown > 0 && none > 0, "{shown} {none}");
}

// covers: GAM-SCN-001
#[test]
fn the_scenario_information_is_the_engines_for_every_player_of_the_game() {
    // E24 L8b (v173): the engine's facts on the wire by `scenario`, the same for every player and
    // for each of the conditions' names; none for a player not in the game; no header without a
    // session's; at the golden replays' starts and with a town, a hero, a monster and a loss named.
    let mut named = [false; 4];
    golden(|name, rules, setup, replay| {
        let state = replay.new_game(rules, setup).unwrap();
        let monster = (setup.map.objects.iter()).position(|object| object.monster.is_some());
        let monster = monster.and_then(|index| u32::try_from(index).ok());
        let town = (!setup.towns.is_empty()).then(|| TownId::new(0));
        let upgrade = |town| Goal::Upgrade {
            town,
            hall: 2,
            fort: 2,
        };
        let hero = (!setup.heroes.is_empty()).then(|| Goal::Hero(Some(HeroId::new(0))));
        let monster = monster.map(|m| Goal::Monster(Some(m)));
        // A hero to beat is a computer's, else the build drops the goal (GAM-VIC-002).
        let goals = [(monster, true), (town.map(upgrade), true), (hero, false)];
        let special = goals.into_iter().filter_map(|(goal, humans)| {
            let mut setup = GameSetup {
                victory: Victory::Special {
                    goal: goal?,
                    standard_also: true,
                    computers_too: false,
                },
                loss: town.map_or(Loss::Standard, Loss::Town),
                ..setup.clone()
            };
            (setup.players.iter_mut()).for_each(|player| player.human &= humans);
            GameState::new(rules, &setup, replay.seed).ok()
        });
        for state in core::iter::once(state).chain(special) {
            let engine = scenario(&h3_game::scenario(&state, rules));
            named[0] |= engine.victory_town.is_some();
            named[1] |= engine.loss_town.is_some();
            named[2] |= engine.monster.is_some();
            named[3] |= engine.victory_hero == Some(0);
            assert_eq!(
                (engine.players.len(), &engine.map),
                (state.players(), &None)
            );
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                let inside = player.index() < state.players();
                let expected = GameAnswer::Scenario {
                    scenario: inside.then(|| std::boxed::Box::new(engine.clone())),
                };
                let told = answer(&state, rules, player, GameQuery::Scenario);
                assert_eq!(told, expected, "{name}");
            }
        }
    });
    assert_eq!(named, [true; 4]);
}

// covers: GAM-SPL-002
#[test]
fn a_hero_s_book_is_the_engines_for_the_asking_player() {
    // E24 M6 T5b (v135): the book a seat asks for is `GameState::book_spells` for its player, on
    // the wire by `book_spell`; none for another's hero or one not in the game; before each of the
    // golden replays' first 30 commands, for every player and every hero.
    let (mut shown, mut none) = (0, 0);
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in replay.commands.iter().take(30) {
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                for hero in 0..=u16::try_from(setup.heroes.len()).unwrap() {
                    let engine = state.book_spells(rules, player, HeroId::new(hero));
                    shown += usize::from(engine.as_ref().is_some_and(|b| !b.is_empty()));
                    none += usize::from(engine.is_none());
                    let expected = GameAnswer::Book {
                        hero,
                        spells: engine.map(|b| b.iter().map(book_spell).collect()),
                    };
                    let asked = answer(
                        &state,
                        rules,
                        player,
                        GameQuery::Book {
                            hero,
                            moved: Vec::new(),
                        },
                    );
                    assert_eq!(asked, expected, "{name}");
                    // Its first worn artifact off it, its first carried one on that place (v166).
                    let from = ArtifactPlace::Worn { position: 0 };
                    let bag = ArtifactPlace::Backpack { index: 0 };
                    let asked = GameQuery::Book {
                        hero,
                        moved: vec![
                            MovedArtifact { from, to: None },
                            MovedArtifact {
                                from: bag,
                                to: Some(0),
                            },
                        ],
                    };
                    let first = h3_heroes::Position(0);
                    let places = [
                        (h3_heroes::ArtifactPlace::Worn(first), None),
                        (h3_heroes::ArtifactPlace::Backpack(0), Some(first)),
                    ];
                    let engine =
                        h3_game::book_with(&state, rules, player, HeroId::new(hero), &places);
                    let expected = GameAnswer::Book {
                        hero,
                        spells: engine.map(|b| b.iter().map(book_spell).collect()),
                    };
                    assert_eq!(answer(&state, rules, player, asked), expected, "{name}");
                }
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(shown > 0 && none > 0, "{shown} {none}");
}

// covers: TWN-VEW-008
#[test]
fn a_town_s_screen_is_the_engines_for_the_asking_player() {
    // E09 T90a (v139): the screen a seat asks for is `h3_game::town_screen` for its player, on the
    // wire by `town_screen`; none for another's town or one not in the game; before each of the
    // golden replays' first 30 commands, for every player and every town.
    let (mut shown, mut none) = (0, 0);
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        for (actor, command) in replay.commands.iter().take(30) {
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                for town in 0..=u16::try_from(setup.towns.len()).unwrap() {
                    let engine = h3_game::town_screen(&state, rules, player, TownId::new(town));
                    shown += usize::from(engine.is_some());
                    none += usize::from(engine.is_none());
                    let expected = GameAnswer::TownScreen {
                        town,
                        screen: engine.as_ref().map(town_screen),
                    };
                    let asked = answer(&state, rules, player, GameQuery::TownScreen { town });
                    assert_eq!(asked, expected, "{name}");
                }
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(shown > 0 && none > 0, "{shown} {none}");
}

// covers: GAM-SPL-001
#[test]
fn a_hero_s_cast_targets_are_the_engines_for_the_asking_player() {
    // E24 M6 T5f2 (v145): the targets a seat asks for are `h3_game::legal_cast_targets` for its
    // player, on the wire by `pos`, with `h3_game::cast_target_refusal` by `cast_reject`; before
    // each of the golden replays' first 30 commands, for every player, every hero and each spell
    // the adventure part binds with a target (Scuttle Boat, Dimension Door, Town Portal).
    let (mut listed, mut refused) = (0, 0);
    golden(|name, rules, setup, replay| {
        let mut state = replay.new_game(rules, setup).unwrap();
        let spells: Vec<u16> = (0..u16::try_from(rules.core().spells().len()).unwrap())
            .filter(|&spell| {
                let effect = rules.adventure().adventure_spell(SpellId::from_raw(spell));
                effect.is_some_and(|effect| effect.targets())
            })
            .collect();
        for (actor, command) in replay.commands.iter().take(30) {
            for player in (0..=u8::MAX).take(state.players() + 1).map(PlayerId::new) {
                for hero in 0..=u16::try_from(setup.heroes.len()).unwrap() {
                    for &spell in &spells {
                        let asked = (HeroId::new(hero), SpellId::from_raw(spell));
                        let by = Actor::Player(player);
                        let targets = h3_game::legal_cast_targets(&state, rules, by, asked);
                        let refusal = h3_game::cast_target_refusal(&state, rules, by, asked);
                        listed += usize::from(!targets.is_empty());
                        refused += usize::from(refusal.is_some());
                        let expected = GameAnswer::CastTargets {
                            hero,
                            spell,
                            targets: targets.into_iter().map(pos).collect(),
                            refused: refusal.map(cast_reject),
                        };
                        let query = GameQuery::CastTargets { hero, spell };
                        assert_eq!(answer(&state, rules, player, query), expected, "{name}");
                    }
                }
            }
            apply(&mut state, rules, *actor, command.clone(), &mut NoopSink).unwrap();
        }
    });
    assert!(listed > 0 && refused > 0, "{listed} {refused}");
}

#[test]
fn an_ally_s_hero_goes_with_what_its_screen_shows_alone() {
    // E24 M7 T9 (v165, TWN-VEW-009): a garrison hero with its screen's facts, without the levels
    // last offered, the base primary skills and the spells its details hold; a visitor with none.
    let artifact = |raw, spell| h3_heroes::ArtifactInstance {
        artifact: h3_content::ArtifactTypeId::from_raw(raw),
        spell,
    };
    let spell = SpellId::from_raw(15);
    let details = h3_heroes::HeroDetails {
        hero_type: h3_content::HeroTypeId::from_raw(17),
        level: 5,
        experience: 4_800,
        offered: h3_heroes::OfferLevels {
            wisdom: 3,
            school: 4,
        },
        primary: [1, 2, 3, 4],
        skills: vec![(h3_content::SkillId::from_raw(7), 2)],
        worn: vec![None, Some(artifact(40, None))],
        backpack: vec![artifact(1, Some(spell))],
        spells: vec![spell],
        mana: 12,
    };
    let stacks = vec![h3_game::StackFacts {
        slot: 2,
        attack: 9,
        defense: 8,
        damage: [2, 3],
        health: 10,
        speed: 5,
        morale: 1,
        luck: -1,
    }];
    let hero_type = details.hero_type;
    let army = vec![h3_contracts::ArmyStack {
        slot: 2,
        creature: CreatureTypeId::from_raw(12),
        count: 6,
    }];
    let hero = |seen| h3_game::AllyHeroView {
        id: HeroId::new(4),
        hero_type,
        army: army.clone(),
        seen,
    };
    let details = alloc::sync::Arc::new(details);
    let facts = h3_game::HeroFacts {
        primary: [3, 2, 3, 4],
        morale: 1,
        luck: -1,
        mana_max: 40,
        morale_luck: vec![],
        stacks: stacks.clone(),
        alliance: true,
    };
    let view = hero(h3_game::AllySeen::Held {
        details: details.clone(),
        facts: facts.clone(),
        formation: h3_content::Formation::Tight,
        tactics: true,
        quests: super::game::every_quest(),
    });
    let visitor = hero(h3_game::AllySeen::Visitor {
        stacks,
        book: true,
        screen: h3_game::AllyScreen {
            details,
            facts,
            formation: h3_content::Formation::Tight,
            tactics: true,
            quests: super::game::every_quest(),
        },
    });
    let screen = h3_game::TownScreenView {
        ship: false,
        growth: h3_game::Counts::from_fn(14, |_| 0),
        inputs: h3_game::GrowthInputs {
            owned: true,
            share_bp: 0,
            legion: h3_game::Counts::from_fn(7, |_| 0),
            dwellings: h3_game::Counts::from_fn(14, |_| 0),
        },
        upgrades: vec![],
        merchants: None,
        allies: vec![view, visitor],
    };
    let quests = map::game::observation(&super::game::every_game_part(
        None,
        h3_game::MonthKind::Normal,
    ))
    .quests;
    let artifact = |artifact, spell| Artifact { artifact, spell };
    let stacks = vec![StackFacts {
        slot: 2,
        attack: 9,
        defense: 8,
        damage: [2, 3],
        health: 10,
        speed: 5,
        morale: 1,
        luck: -1,
    }];
    let hero = |seen| AllyHero {
        hero: 4,
        hero_type: 17,
        army: vec![ArmyStack {
            slot: 2,
            creature: 12,
            count: 6,
        }],
        seen,
    };
    let screen_of = AllyScreen {
        level: 5,
        experience: 4_800,
        skills: vec![SkillLevel { skill: 7, level: 2 }],
        worn: vec![None, Some(artifact(40, None))],
        backpack: vec![artifact(1, Some(15))],
        mana: 12,
        facts: HeroFacts {
            primary: [3, 2, 3, 4],
            morale: 1,
            luck: -1,
            mana_max: 40,
            morale_luck: vec![],
            stacks: stacks.clone(),
            alliance: true,
        },
        formation: Formation::Tight,
        tactics: true,
        quests: quests.clone(),
    };
    // The owner's quest log (v171, E24 L5): each entry as the viewer's own log has it.
    assert_eq!(quests.len(), 11);
    let told = screen_of.clone();
    let held = hero(AllySeen::Held {
        level: told.level,
        experience: told.experience,
        skills: told.skills,
        worn: told.worn,
        backpack: told.backpack,
        mana: told.mana,
        facts: told.facts,
        formation: told.formation,
        tactics: told.tactics,
        quests,
    });
    let visitor = hero(AllySeen::Visitor {
        stacks,
        book: true,
        screen: screen_of,
    });
    assert_eq!(town_screen(&screen).allies, [held, visitor]);
}

#[test]
fn a_town_screen_goes_by_its_parts() {
    // E09 T90a (v139): the ship, the growth by index and the inputs' parts as the engine's.
    // E09 T91e: each list the part's length (SoD's 14 indexes, 7 levels; here a tree's 24 and 8).
    let counts =
        |len, at, count| h3_game::Counts::from_fn(len, |index| if index == at { count } else { 0 });
    let inputs = h3_game::GrowthInputs {
        owned: true,
        share_bp: 5_000,
        legion: counts(8, 0, 5),
        dwellings: counts(24, 7, 2),
    };
    // E24 M7 R6 (v158): an upgrade of each bar, its price's resources by handle.
    let creature = CreatureTypeId::from_raw;
    let offer = |army, slot, payable| h3_game::UpgradeOffer {
        army,
        slot,
        creature: creature(12),
        count: 6,
        target: creature(13),
        price: vec![(h3_content::ResourceId::from_raw(5), 12)],
        payable,
    };
    let view = h3_game::TownScreenView {
        ship: true,
        growth: counts(24, 0, 28),
        inputs,
        upgrades: vec![
            offer(h3_game::TownArmy::Garrison, 2, true),
            offer(h3_game::TownArmy::Visitor, 0, false),
        ],
        // v159 (MCL-Q315): the merchants, an entry bought.
        merchants: Some(h3_game::MerchantsView {
            hero: HeroId::new(3),
            stock: vec![
                h3_game::StockEntry {
                    artifact: Some(h3_content::ArtifactTypeId::from_raw(40)),
                    prices: vec![(h3_content::ResourceId::from_raw(6), 900)],
                },
                h3_game::StockEntry {
                    artifact: None,
                    prices: vec![],
                },
            ],
            artifacts: vec![h3_game::ArtifactSaleOffer {
                place: h3_game::ArtifactPlace::Backpack(1),
                artifact: h3_content::ArtifactTypeId::from_raw(41),
                prices: vec![(h3_content::ResourceId::from_raw(0), 2)],
            }],
        }),
        allies: vec![],
    };
    let wire = town_screen(&view);
    assert!(wire.ship);
    assert_eq!(wire.growth, view.growth.as_slice());
    assert_eq!((wire.growth.len(), wire.growth[0]), (24, 28));
    assert_eq!(wire.share_bp, 5_000);
    assert_eq!(wire.legion, [5, 0, 0, 0, 0, 0, 0, 0].to_vec());
    assert_eq!(wire.dwellings, inputs.dwellings.as_slice());
    let offer = |army, slot, payable| UpgradeOffer {
        army,
        slot,
        creature: 12,
        count: 6,
        target: 13,
        price: vec![Amount {
            resource: 5,
            amount: 12,
        }],
        payable,
    };
    assert_eq!(
        wire.upgrades,
        [
            offer(TownArmy::Garrison {}, 2, true),
            offer(TownArmy::Visitor {}, 0, false),
        ]
    );
    let of = |resource, amount| vec![Amount { resource, amount }];
    assert_eq!(
        wire.merchants,
        Some(Merchants {
            hero: 3,
            stock: vec![
                StockEntry {
                    artifact: Some(40),
                    prices: of(6, 900),
                },
                StockEntry {
                    artifact: None,
                    prices: vec![],
                },
            ],
            artifact_sales: vec![ArtifactSale {
                place: ArtifactPlace::Backpack { index: 1 },
                artifact: 41,
                prices: of(0, 2),
            }],
        })
    );
}

#[test]
fn a_book_s_spell_goes_by_its_handle() {
    // E24 M6 T5b (v135): the spell's handle, the mastery and the cost as the engine's; since
    // v138 (E24 M6 T5c1) its damage too.
    let engine = h3_game::BookSpell {
        spell: SpellId::from_raw(17),
        mastery: 2,
        cost: 9,
        damage: Some(120),
    };
    let wire = book_spell(&engine);
    let shown = (wire.spell, wire.mastery, wire.cost, wire.damage);
    assert_eq!(shown, (17, 2, 9, Some(120)));
}

#[test]
fn a_puzzle_s_tiles_go_by_their_place_as_codes() {
    // E09 T81b1 (v125): each tile covered (0), off the map (1) or its terrain's handle plus 2, in
    // the view's order; the count, faction and pieces as the engine's; a client reads each back.
    let view = h3_game::PuzzleView {
        obelisks: 5,
        visited: 2,
        faction: h3_content::FactionId::from_raw(3),
        pieces: (1 << 47) | 0b101,
        columns: 2,
        tiles: vec![
            h3_game::PuzzleTile::Covered,
            h3_game::PuzzleTile::Terrain(h3_content::TerrainId::from_raw(0)),
            h3_game::PuzzleTile::Outside,
            h3_game::PuzzleTile::Terrain(h3_content::TerrainId::from_raw(7)),
        ],
    };
    let wire = puzzle(&view);
    assert_eq!(
        wire,
        Puzzle {
            obelisks: 5,
            visited: 2,
            faction: 3,
            pieces: WireU64((1 << 47) | 0b101),
            columns: 2,
            tiles: vec![0, 2, 1, 9],
            // E09 T81b2: the session's to add.
            pictures: PuzzlePictures::default(),
        }
    );
    let read: Vec<_> = (0..5).map(|place| wire.tile(place)).collect();
    let expected = [
        Some(PuzzleTile::Covered),
        Some(PuzzleTile::Terrain(0)),
        Some(PuzzleTile::Outside),
        Some(PuzzleTile::Terrain(7)),
        None,
    ];
    assert_eq!(read, expected);
}

/// Connections of a test.
const A: ConnId = ConnId(1);
const B: ConnId = ConnId(2);
const C: ConnId = ConnId(3);

/// A numbered message's number.
fn number(message: &ServerMessage) -> u32 {
    match message {
        ServerMessage::GameSnapshot { n, .. }
        | ServerMessage::GameEvents { n, .. }
        | ServerMessage::GameStartEvents { n, .. }
        | ServerMessage::GameTurn { n, .. }
        | ServerMessage::GameRejected { n, .. } => *n,
        _ => 0,
    }
}

/// A query numbered `seq`.
const fn ask(seq: u32, query: GameQuery) -> ClientMessage {
    ClientMessage::GameQuery { seq, query }
}

#[test]
fn a_query_takes_no_number_and_is_rejected_outside_a_running_game() {
    let (rules, setup) = duel();
    let mut s = GameSession::new(rules, &setup, 1, manifest(rules, MAP), OPTIONS, token).unwrap();
    let red = PlayerId::new(0);
    let hero = (s.state().adventure().heroes().iter())
        .find(|h| h.owner == red)
        .unwrap()
        .id
        .raw();
    let moves_of = || GameQuery::Moves { hero };
    // Without a seat: rejected, numbered 0.
    let out = send(&mut s, C, ask(1, moves_of()));
    assert_eq!(
        to(&out, C),
        [ServerMessage::GameRejected {
            n: 0,
            seq: 1,
            code: GameReject::NotSeated {},
        }]
    );
    // Before the start: rejected as a command, numbered and recorded.
    send(&mut s, A, join(0, None));
    let out = send(&mut s, A, ask(2, moves_of()));
    assert_eq!(
        to(&out, A),
        [ServerMessage::GameRejected {
            n: 2,
            seq: 2,
            code: GameReject::NotStarted {},
        }]
    );
    assert_eq!(s.query(red, moves_of()), Err(GameReject::NotStarted {}));
    // Once started: answered with the number of the player's last message, unrecorded.
    let out = send(&mut s, B, join(1, None));
    let last = to(&out, A).iter().map(number).max().unwrap_or(2);
    let record = s.record(red);
    let out = send(&mut s, A, ask(3, moves_of()));
    let expected = answer(s.state(), rules, red, moves_of());
    assert!(matches!(
        &expected,
        GameAnswer::Moves { moves: Some(m), .. } if !m.steps.is_empty()
    ));
    assert_eq!(
        to(&out, A),
        [ServerMessage::GameAnswer {
            n: last,
            seq: 3,
            answer: expected.clone(),
        }]
    );
    assert!(to(&out, B).is_empty());
    assert_eq!(s.record(red), record);
    assert_eq!(s.query(red, moves_of()), Ok(expected));
    // All its ways, asked twice with nothing told between: the same answer (kept, one search).
    let ways = |s: &mut GameSession<'_>, seq| {
        let out = send(s, A, ask(seq, GameQuery::Ways { hero }));
        let [ServerMessage::GameAnswer { answer, .. }] = &to(&out, A)[..] else {
            panic!("no answer: {out:?}");
        };
        answer.clone()
    };
    let now = |s: &GameSession<'_>| answer(s.state(), rules, red, GameQuery::Ways { hero });
    let first = ways(&mut s, 3);
    assert!(matches!(&first, GameAnswer::Ways { ways: Some(w), .. } if !w.steps.is_empty()));
    assert_eq!((ways(&mut s, 3), now(&s)), (first.clone(), first));
    // Blue's question about red's hero is none of its.
    let blue = s.record(PlayerId::new(1)).unwrap();
    let out = send(&mut s, B, ask(1, moves_of()));
    assert_eq!(
        to(&out, B),
        [ServerMessage::GameAnswer {
            n: u32::try_from(blue.lines().count() - 1).unwrap(),
            seq: 1,
            answer: GameAnswer::Moves { hero, moves: None },
        }]
    );
    // Its turn not running, red's hero has no moves after its end.
    send(&mut s, A, end_turn(4));
    assert_eq!(
        s.query(red, moves_of()),
        Ok(GameAnswer::Moves { hero, moves: None })
    );
    // Nor ways, whatever was kept.
    let told = ways(&mut s, 5);
    assert_eq!(told, GameAnswer::Ways { hero, ways: None });
    assert_eq!(told, now(&s));
}

#[test]
fn the_start_tells_each_player_its_day_1_start_events_whole_once() {
    use h3_game::GameEvent as E;
    let (rules, mut setup, seed) = builds();
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    // E09 T92a (v143, MCL-Q311 (a)): a map's timed event for both on day 1 besides red's town
    // events; it fires at red's turn start inside the build, at blue's after red's turn.
    let gold = h3_content::ResourceId::from_raw(6);
    setup.events.push(h3_game::TimedEventSetup {
        players: vec![red, blue],
        human: true,
        computer: true,
        first_day: 1,
        interval: 0,
        resources: vec![(gold, 250)],
        message: 0,
    });
    let start: Vec<E> = {
        let state = GameState::new(&rules, &setup, seed).unwrap();
        state.start_events().to_vec()
    };
    // Whole: the map's event with its gain, the town events with their gains, builds and views.
    let has = |f: fn(&E) -> bool| start.iter().any(f);
    assert!(has(|e| matches!(e, E::TimedEventFired { .. })));
    assert!(has(|e| matches!(e, E::ResourceGained { .. })));
    assert!(has(|e| matches!(e, E::TownEventFired { .. })));
    assert!(has(|e| matches!(e, E::TownBuilt { event: Some(_), .. })));
    assert!(has(|e| matches!(e, E::TownChanged { .. })));
    // Each viewer its own: red's all, blue's none (its own fire at its turn start).
    let told = events(&start, h3_game::Viewer::Player(red));
    assert_eq!(told.len(), start.len());
    assert!(events(&start, h3_game::Viewer::Player(blue)).is_empty());
    let start = ServerMessage::GameStartEvents { n: 2, events: told };
    // In-process: red's snapshot, its start's events (told, not folded: the snapshot shows what
    // they made), its turn; blue's snapshot alone.
    let mut out = Vec::new();
    let manifest = manifest(&rules, MAP);
    GameSession::start(&rules, &setup, seed, manifest.clone(), OPTIONS, &mut out).unwrap();
    let decode = |out: &[GameOutbound], p: u8| -> Vec<ServerMessage> {
        (out.iter().filter(|o| o.to == PlayerId::new(p)))
            .map(|o| crate::codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap())
            .collect()
    };
    let reds = decode(&out, 0);
    assert_eq!(reds.len(), 3);
    let ServerMessage::GameSnapshot { observation, .. } = &reds[0] else {
        panic!("{:?}", reds[0]);
    };
    let state = GameState::new(&rules, &setup, seed).unwrap();
    assert_eq!(observation.treasury, state.treasury(red).unwrap());
    assert_eq!(observation.events_today, [0]);
    assert_eq!(reds[1], start);
    assert!(matches!(reds[2], ServerMessage::GameTurn { n: 3, .. }));
    let blues = decode(&out, 1);
    assert!(matches!(
        blues[..],
        [ServerMessage::GameSnapshot { n: 1, .. }]
    ));
    // Over the connections: at the last seat's join, before the turns, once; a re-taken seat
    // never hears them again.
    let told = |m: &ServerMessage| matches!(m, ServerMessage::GameStartEvents { .. });
    let mut s = GameSession::new(&rules, &setup, seed, manifest, OPTIONS, token).unwrap();
    let first = send(&mut s, A, join(0, None));
    assert!(!to(&first, A).iter().any(told));
    let out = send(&mut s, B, join(1, None));
    let reds = to(&out, A);
    assert_eq!(reds[0], start);
    assert!(matches!(reds[1], ServerMessage::GameTurn { n: 3, .. }));
    assert!(!to(&out, B).iter().any(told));
    // Blue's own timed event is told at its turn start, by red's end.
    let ended = send(&mut s, A, end_turn(1));
    assert!(to(&ended, B).iter().any(|m| matches!(
        m,
        ServerMessage::GameEvents { events, .. }
            if events.iter().any(|e| matches!(e, GameEvent::TimedEventFired { player: 1, .. }))
    )));
    s.disconnected(A);
    let again = send(&mut s, A, join(0, Some(&token(red))));
    assert!(!to(&again, A).iter().any(told));
}

// covers: GAM-HER-008, TWN-VEW-010
#[test]
fn a_hero_s_biography_and_the_defended_towns_are_answered_to_the_hero_s_owner() {
    // E24 L5 (v171): over the golden replays' starts, each player's own heroes' answers are the
    // engine's, another player's none; a hero's moves name the towns and garrisons an army
    // defends as the engine tells its owner.
    let (mut told, mut withheld, mut defended) = (0, 0, 0);
    golden(|name, rules, setup, replay| {
        let mut setup = setup.clone();
        let core = rules.core();
        let types = (0..core.hero_types().len()).filter_map(h3_content::HeroTypeId::from_index);
        setup.biographies = types.map(|ty| (ty, format!("{}", ty.raw()))).collect();
        let state = replay.new_game(rules, &setup).unwrap();
        for hero in state.adventure().heroes() {
            for player in (0..state.adventure().players()).map(PlayerId::new) {
                let query = GameQuery::Biography {
                    hero: hero.id.raw(),
                };
                let own = hero.owner == player;
                let ty = state.hero(hero.id).unwrap().hero_type;
                let text = h3_game::biography(&state, player, hero.id).map(String::from);
                assert!(own || text.is_none(), "{name}");
                assert!(!own || text.is_some(), "{name} {ty:?}");
                let expected = GameAnswer::Biography {
                    hero: hero.id.raw(),
                    text,
                };
                assert_eq!(answer(&state, rules, player, query), expected, "{name}");
                told += usize::from(own);
                withheld += usize::from(!own);
            }
            let actor = Actor::Player(hero.owner);
            if let Some(reach) = legal_moves(&state, rules, actor, hero.id) {
                let places = h3_game::defended(&state, hero.owner);
                defended += places.len();
                let places: Vec<_> = places.into_iter().map(pos).collect();
                assert_eq!(moves(&reach, &state, rules).defended, places, "{name}");
            }
        }
    });
    assert!(
        told > 0 && withheld > 0 && defended > 0,
        "{told} {defended}"
    );
}
