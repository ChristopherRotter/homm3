//! Tests of the reachable-tiles query (E08 T7b): the points and paths it reports, the tiles it
//! leaves out, and a property: every path it reports is one `MoveHero` accepts, ending with the
//! points it reports, and every tile one step away that `MoveHero` accepts is among its tiles
//! (not the other way round: a tile next to the hero may be reachable only around a corner, from
//! a swamp road over the next road tile, say).

extern crate std;

use std::string::String;
use std::vec;
use std::vec::Vec;

use h3_content::{Formation, Ruleset, SecondarySkillDef};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use proptest::prelude::{any, prop_assert, prop_assert_eq, proptest};

use super::*;
use crate::command::{AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind};
use crate::movement::DIRECTIONS;
use crate::ruleset::{ObjectKindDef, ObjectTypeDef, TerrainWalkerDef, Visit};
use crate::setup::{Holds, ObjectSetup, Scenery, TileMask};
use crate::testing::{
    ADMIRAL, FLYING, GNOLL, PEASANT, PIKEMAN, WATER_WALKING, WINDS, WOLF, coasted, hero_at,
    hero_details, hero_rules_with, hero_skills, key, lying, movement_rules, movement_rules_with,
    sea_skills, started, stream, world, world_state,
};

const RED: PlayerId = PlayerId::new(0);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

fn reach(state: &AdventureState, rules: &(Ruleset, AdventureRuleset), hero: u16) -> Reach {
    reach_of(state, rules, &[], hero)
}

/// [`reach`] with the game's store of heroes' details (E08 T41: a flyer's, a water walker's).
fn reach_of(
    state: &AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
    hero: u16,
) -> Reach {
    state
        .reach(&rules.0, &rules.1, store, HeroId::new(hero))
        .unwrap()
}

/// Moves hero `hero` of red along `path`; the events, or the error.
fn walk(
    state: &mut AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    hero: u16,
    path: Vec<Pos>,
) -> Result<Vec<AdventureEvent>, AdventureCommandError> {
    walk_of(state, rules, &[], hero, path)
}

/// [`walk`] with the game's store of heroes' details.
fn walk_of(
    state: &mut AdventureState,
    rules: &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
    hero: u16,
    path: Vec<Pos>,
) -> Result<Vec<AdventureEvent>, AdventureCommandError> {
    let mut events = Vec::new();
    let command = AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path,
    };
    let result = state.apply(
        &rules.0,
        &rules.1,
        store,
        (RED, crate::Weekday::FIRST, &mut stream()),
        &command,
        &mut events,
    );
    assert!(
        result.is_ok() || events.is_empty(),
        "a rejected move emitted events"
    );
    result.map(|_| events)
}

// covers: ADV-MOV-003, ADV-MOV-005, ADV-MOV-007
#[test]
fn the_query_reports_each_tile_with_its_points_and_path() {
    let rules = movement_rules(false);
    let state = world_state(
        &rules,
        &["gggGGg", "gggGGg", "gggggg"],
        vec![hero_at(1, 0, p(0, 0), &[PEASANT])],
    );
    let reach = reach(&state, &rules, 1);
    assert_eq!(reach.origin(), p(0, 0));
    assert_eq!(reach.points_left(p(0, 0)), Some(1300));
    assert_eq!(reach.path(p(0, 0)), Some(vec![]));
    assert_eq!(reach.points_left(p(1, 0)), Some(1200));
    assert_eq!(reach.points_left(p(1, 1)), Some(1159));
    assert_eq!(reach.path(p(3, 0)), Some(vec![p(1, 0), p(2, 0), p(3, 0)]));
    assert_eq!(reach.points_left(p(3, 0)), Some(1000));
    // Along the road: onto it at grass's 100, then 50 a step.
    assert_eq!(reach.points_left(p(4, 0)), Some(950));
    // Every tile but the hero's own, row by row.
    let tiles: Vec<Pos> = reach.tiles().map(|(pos, _)| pos).collect();
    assert_eq!(tiles.len(), 17);
    assert_eq!(tiles[0], p(1, 0));
    assert_eq!(tiles[16], p(5, 2));
    assert_eq!(state.reach(&rules.0, &rules.1, &[], HeroId::new(9)), None);
}

// covers: ADV-MOV-007
#[test]
fn the_query_leaves_out_what_a_step_may_not_enter() {
    let rules = movement_rules(true);
    let state = world_state(
        &rules,
        &["g#~g", "BVTg", "gggg"],
        vec![
            hero_at(1, 0, p(0, 0), &[PEASANT]),
            hero_at(2, 1, p(1, 2), &[PEASANT]),
        ],
    );
    let reach = reach(&state, &rules, 1);
    // Rock, sea, an object's blocked and visitable tiles, a town's gate, another hero.
    for pos in [p(1, 0), p(2, 0), p(0, 1), p(1, 1), p(2, 1), p(1, 2)] {
        assert_eq!(reach.points_left(pos), None, "{pos:?}");
        assert_eq!(reach.path(pos), None);
    }
    // Hemmed in: the hero reaches nothing.
    assert_eq!(reach.tiles().count(), 0);
}

// covers: ADV-MOV-006
#[test]
fn a_better_path_found_later_replaces_the_first() {
    // From swamp (175 a step, 247 a diagonal): (2, 0) is first reached over the swamp at
    // (1, 0) with 1300 − 175 − 175 = 950 points, then from the road at (1, 1) by a road diagonal
    // with 1300 − 247 − 70 = 983.
    let rules = movement_rules(false);
    let state = world_state(
        &rules,
        &["wwG", "gGg"],
        vec![hero_at(1, 0, p(0, 0), &[PEASANT])],
    );
    let reach = reach(&state, &rules, 1);
    assert_eq!(reach.points_left(p(2, 0)), Some(983));
    assert_eq!(reach.path(p(2, 0)), Some(vec![p(1, 1), p(2, 0)]));
}

// covers: ADV-MOV-006
#[test]
fn the_query_searches_only_as_far_as_the_points_go() {
    let rules = movement_rules(false);
    let rows = ["gggggggggggggggg", "gggggggggggggggg"];
    let mut state = world_state(
        &rules,
        &rows,
        vec![
            hero_at(1, 0, p(0, 0), &[PEASANT]),
            hero_at(2, 0, p(0, 1), &[PEASANT]),
        ],
    );
    state.explore_all();
    // Twelve steps leave 100: two tiles at most (the cheapest step costs 50).
    walk(&mut state, &rules, 1, (1..=12).map(|x| p(x, 0)).collect()).unwrap();
    let reach = reach(&state, &rules, 1);
    assert_eq!(reach.points_left(p(12, 0)), Some(100));
    assert_eq!(reach.points_left(p(0, 0)), None);
    assert_eq!(reach.path(p(0, 0)), None);
    // One step on grass, or a diagonal by the exception, onto the five tiles around (the map's
    // top row is row 0): each leaves nothing.
    let tiles: Vec<(Pos, u32)> = reach.tiles().collect();
    assert_eq!(tiles.len(), 5);
    assert!(tiles.iter().all(|&(_, left)| left == 0));
    assert_eq!(reach.points_left(p(14, 0)), None);
    // E31 T2d (`cross-lane`): the day's maximum now, as the turn's start sets it, and a search with
    // the points a caller gives: the maximum takes the hero back to its start, which 100 do not.
    let most = state.day_maximum_of(&rules.0, &rules.1, &[], HeroId::new(1));
    assert_eq!(most, Some(state.hero(HeroId::new(1)).unwrap().max_movement));
    let given = |points| {
        state
            .reach_with(&rules.0, &rules.1, &[], (HeroId::new(1), points))
            .unwrap()
    };
    let far = given(most.unwrap());
    assert_eq!(far.points_left(p(12, 0)), most);
    assert!(far.points_left(p(0, 0)).is_some());
    assert_eq!(given(100), reach);
    let unknown = HeroId::new(9);
    assert_eq!(state.day_maximum_of(&rules.0, &rules.1, &[], unknown), None);
    assert_eq!(
        state.reach_with(&rules.0, &rules.1, &[], (unknown, 100)),
        None
    );
}

// covers: ADV-MOV-006
#[test]
fn more_points_on_a_tile_can_leave_fewer_after_the_next_diagonal() {
    // Strict-fixed: the clean diagonal exception alone. Peasants and gnolls have no native
    // terrain; 598 points on the grass at (4, 1).
    let rules = movement_rules(false);
    let mut state = world_state(
        &rules,
        &["GdwSS", "sgdgg", "GWGsS", "#wws#", "#Wsws"],
        vec![hero_at(1, 0, p(4, 1), &[PEASANT, GNOLL])],
    );
    state.set_movement(HeroId::new(1), 598);
    let query = reach(&state, &rules, 1);
    // The query keeps the most points on the swamp at (2, 3): 257, over grass and the grass road
    // (100 + 141 + 100). From there the diagonal onto the road at (1, 4) costs the full 247 (257 is
    // above ⌊175 × √2⌋ = 247): 10 left, below the road's 50, so none.
    assert_eq!(query.points_left(p(2, 3)), Some(257));
    assert_eq!(
        query.path(p(1, 4)),
        Some(vec![p(3, 1), p(2, 2), p(2, 3), p(1, 4)])
    );
    assert_eq!(query.points_left(p(1, 4)), Some(0));
    // Over the sand (141 + 212) the swamp is reached with 245, inside the exception's band (175 to
    // 247): the same diagonal costs 175 and leaves 70, one more road step.
    let mut moved = state.clone();
    walk(&mut moved, &rules, 1, vec![p(3, 2), p(2, 3), p(1, 4)]).unwrap();
    assert_eq!(moved.hero(HeroId::new(1)).unwrap().movement, 70);
    // With 50 points the window holds only the tiles around the hero: (4, 4) is in its columns
    // but below its rows.
    state.set_movement(HeroId::new(1), 50);
    assert_eq!(reach(&state, &rules, 1).points_left(p(4, 4)), None);
}

#[test]
fn the_query_stays_on_the_heros_level() {
    let rules = movement_rules(false);
    let setup = world(
        &["ggg", "ggg", "ggg", "ggg"],
        2,
        vec![
            hero_at(1, 0, Pos::new(0, 0, 1), &[PEASANT]),
            hero_at(2, 1, p(1, 1), &[PEASANT]),
        ],
    );
    let state = started(&rules, &setup).unwrap();
    let reach = reach(&state, &rules, 1);
    assert_eq!(reach.points_left(Pos::new(1, 1, 1)), Some(1159));
    assert_eq!(reach.points_left(p(1, 1)), None);
    assert_eq!(reach.points_left(p(1, 0)), None);
    // A monster on the other level guards nothing on the hero's (a fixed test for the fixture's
    // monster, which otherwise only the property below builds: E08 T21b).
    let setup = world(
        &["ggM", "ggg", "ggg", "ggg"],
        2,
        vec![
            hero_at(1, 0, Pos::new(0, 0, 1), &[PEASANT]),
            hero_at(2, 1, p(1, 1), &[PEASANT]),
        ],
    );
    let guarded = started(&rules, &setup).unwrap();
    assert_eq!(guarded.guard_of(&rules.1, p(1, 0)), Some(0));
    assert_eq!(guarded.guard_of(&rules.1, Pos::new(1, 0, 1)), None);
    assert_eq!(self::reach(&guarded, &rules, 1), reach);
}

/// The tiles of the property's maps, weighted toward walkable ones; since E08 T73b with an empty
/// boat (`b`), sea under Favorable Winds (`f`) and a monster on water (`m`).
const TILES: &[char] = &[
    'g', 'g', 'g', 'g', 's', 's', 'w', 'w', 'G', 'G', 'S', 'W', 'd', '~', '~', '#', 'B', 'V', 'T',
    'P', 'C', 'c', 'O', 'Y', 'K', 'X', 'M', 'b', 'f', 'm',
];
const CREATURES: [h3_content::CreatureTypeId; 4] = [PIKEMAN, GNOLL, PEASANT, WOLF];

/// Every tile one step from `at` on the map.
fn around(state: &AdventureState, at: Pos) -> Vec<Pos> {
    DIRECTIONS
        .iter()
        .filter_map(|&(dx, dy)| {
            let x = at.x.checked_add_signed(i16::from(dx))?;
            let y = at.y.checked_add_signed(i16::from(dy))?;
            Some(Pos::new(x, y, at.level)).filter(|&pos| state.map().tile(pos).is_some())
        })
        .collect()
}

// covers: ADV-MOV-008
#[test]
fn the_query_keeps_to_the_explored_tiles() {
    let rules = movement_rules(false);
    let mut state = world_state(
        &rules,
        &["gggggggggggggggg"],
        vec![hero_at(1, 0, p(0, 0), &[PEASANT])],
    );
    // 1300 points pay thirteen steps, but only (1, 0) to (5, 0) are explored.
    let tiles: Vec<Pos> = reach(&state, &rules, 1)
        .tiles()
        .map(|(pos, _)| pos)
        .collect();
    assert_eq!(tiles, (1..=5).map(|x| p(x, 0)).collect::<Vec<_>>());
    assert_eq!(reach(&state, &rules, 1).points_left(p(6, 0)), None);
    // Standing on (5, 0), the hero has explored up to (10, 0).
    walk(&mut state, &rules, 1, (1..=5).map(|x| p(x, 0)).collect()).unwrap();
    let reach = reach(&state, &rules, 1);
    assert_eq!(reach.points_left(p(10, 0)), Some(300));
    assert_eq!(reach.points_left(p(11, 0)), None);
}

/// The reach of a flying or water-walking hero with `points` by the passage alone, the oracle of
/// the search that knows its tiles' [`Ground`] (E12 T42): every step asked of
/// [`AdventureState::passage`] and priced by itself, as the search before it did.
fn by_passage(
    state: &AdventureState,
    (core, part): &(Ruleset, AdventureRuleset),
    store: &[Arc<HeroDetails>],
    (hero, points): (u16, u32),
) -> Reach {
    let hero = state.hero(HeroId::new(hero)).unwrap();
    let window = state.reach_with(core, part, store, (hero.id, points));
    let window = window.unwrap();
    let size = window.points.len();
    let mut reach = Reach {
        points: vec![None; size],
        via: vec![0; size],
        passing: vec![None; size],
        passing_via: vec![0; size],
        ..window
    };
    let details = details_of(store, hero.id);
    let spells = state.day_spells(hero.id);
    let movement = day_movement(core, details, spells);
    let mode = Mode::of(&movement, hero.boat, Fog::of(core));
    let search = Search {
        state,
        part,
        map: state.map(),
        pricing: Pricing::new(core, part, &hero.army, (&movement, spells)),
        hero: hero.id,
        side: state.side(hero.owner),
        occupied: Vec::new(),
        guards: true,
        added: None,
        surface: (
            core,
            details,
            hero.max_movement,
            &hero.army,
            state.visit_marks(hero.id),
        ),
    };
    let mover = (search.side, hero.id, mode);
    let mut queue = BinaryHeap::from([(points, Reverse(reach.start * 2))]);
    reach.points[reach.start] = Some(points);
    while let Some((points, Reverse(index))) = queue.pop() {
        let (slot, kind) = (index / 2, [Node::Stop, Node::Pass][index % 2]);
        if reach.node_points((slot, kind)) != Some(points) {
            continue;
        }
        let at = reach.pos(slot);
        let from = if kind == Node::Pass && mode == Mode::Fly(Fog::Assumed) {
            search.assumed(at)
        } else {
            state.live(at, state.map().at(at))
        };
        for (dir, &(dx, dy)) in DIRECTIONS.iter().enumerate() {
            let Some(next) = reach.neighbour(slot, dx, dy) else {
                continue;
            };
            let pos = reach.pos(next);
            let Ok(entry) = state.passage(part, mover, (at, kind), pos, dir, 0) else {
                continue;
            };
            let price = search
                .pricing
                .step(&from, &entry.tile, dir % 2 == 1, points);
            let Some(paid) = points.checked_sub(price) else {
                continue;
            };
            let left = search.pricing.left_after(&entry.tile, paid);
            let via = dir as u8 | if kind == Node::Pass { FROM_PASS } else { 0 };
            let ends = !mode.flies() && search.guarded(pos);
            if let Some(met) = entry.stop {
                let stop = match met {
                    Some(Meets::Board(_)) => search.boarded(&entry.tile, paid),
                    _ => left,
                };
                if reach.improve((next, Node::Stop), stop, via) && met.is_none() && !ends {
                    queue.push((left, Reverse(next * 2)));
                }
            }
            if entry.pass && reach.improve((next, Node::Pass), left, via) && !ends {
                queue.push((left, Reverse(next * 2 + 1)));
            }
        }
    }
    reach
}

/// `hero_rules_with`'s rules (the wolf walks sand as swamp) with `skills` and a town `t:town`,
/// entered and not from above (E09 T8a2); since E12 T8a a Sanctuary `t:sanctuary` after it, entered
/// and not from above.
fn town_hero_rules(faithful: bool, skills: Vec<SecondarySkillDef>) -> (Ruleset, AdventureRuleset) {
    movement_rules_with(
        faithful,
        16,
        |core| core.skills = skills,
        |part| {
            part.terrain_walkers = vec![TerrainWalkerDef {
                creature: key("t:wolf"),
                terrain: key("t:sand"),
                counts_as: key("t:swamp"),
            }];
            part.object_types.push(ObjectTypeDef {
                key: key("t:town"),
                name: "Town".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::Town {
                    boat_offsets: Vec::new(),
                },
            });
            part.object_types.push(ObjectTypeDef {
                key: key("t:sanctuary"),
                name: "Sanctuary".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::Sanctuary,
            });
        },
    )
}

proptest! {
    /// On random maps, armies and profiles, from the hero's tile and after up to three moves
    /// along reported paths: every reported path is accepted and ends with the reported points,
    /// on its last tile (a chart's, a tower's or a tent's entered, E08 T14a, T15a; a gate's
    /// crossed or stopped on by a holder of its key, T15b) or, for a pile's, a guard's or (without
    /// the key) a gate's visit or another hero's (a battle, E08 T19a; a meeting, T50), on the
    /// tile before; a
    /// monster's tile never, a tile it guards as the path's last (E08 T20a2b); one event per step
    /// and at most one for the
    /// visit; the tile of an accepted one-step move is reported with at least the points it
    /// leaves, unless the points do not pay it (MCL-Q189 (a): nothing told, no points left); a
    /// rejected move changes nothing; the query is deterministic. The hero's owner
    /// holds the gates' key from the start in half the cases, and takes it at a tent in others.
    /// E08 T41: the hero walks, flies or water-walks (its details' levels 1 to 3; a flyer
    /// sometimes water-walks too), over the two kinds of node. E08 T73b: the map's coast flagged,
    /// with empty boats and Favorable Winds; the hero starts in a boat in a quarter of the cases,
    /// another hero may be in one, and half the heroes board free (the Admiral's Hat's effect),
    /// so that boardings, sailing, landings and visits from and to a boat are walked. E09 T8a2:
    /// up to three towns on land tiles without an object, red's, blue's or neutral, with a
    /// garrison or none, a hero standing on one's entrance its visitor: an own or undefended town
    /// entered; since E09 T8b2a one its garrison defends visited from the tile before (the
    /// siege); since E09 T8b2b one another team's visitor defends the same, a step onto that
    /// visitor included. E12 T8a: a Sanctuary (one tile, entered, not from above) under each of
    /// some heroes on land without an object, the mover's, its owner's other heroes' or blue's,
    /// whose blue hero there no step of red's meets (ADV-OBJ-011) and, since E12 decision 43, no
    /// path enters, not even a flight's pass. E12 T42: an object blocks half of the plain water (a
    /// draw after the others, so that the persisted seeds draw their maps as before); a flight's and a water walk's reach, with the
    /// hero's points and with fewer, is the passage's alone to the node ([`by_passage`]: the
    /// points, the ways and the passes).
    #[test]
    fn the_query_and_move_hero_agree(
        cells in proptest::collection::vec(0usize..TILES.len(), 64),
        width in 3usize..=8,
        height in 3usize..=8,
        start in (0usize..8, 0usize..8),
        others in proptest::collection::vec((0usize..8, 0usize..8), 0..3),
        creatures in proptest::collection::vec(0usize..4, 1..4),
        faithful in any::<bool>(),
        picks in proptest::collection::vec(0usize..1000, 0..4),
        key in any::<bool>(),
        (mode, level, both, free) in (0usize..4, 1u8..=3, any::<bool>(), any::<bool>()),
        towns in proptest::collection::vec((0usize..8, 0usize..8, 0usize..6), 0..4),
        refuges in proptest::collection::vec(any::<bool>(), 4),
        reefs in any::<u64>(),
    ) {
        let rules = town_hero_rules(faithful, [hero_skills(), sea_skills()].concat());
        let mut skills: Vec<_> = match mode {
            1 if both => vec![(FLYING, level), (WATER_WALKING, 4 - level)],
            1 => vec![(FLYING, level)],
            2 => vec![(WATER_WALKING, level)],
            _ => vec![],
        };
        if free {
            skills.push((ADMIRAL, 1));
        }
        let store = [Arc::new(hero_details(&[])), Arc::new(hero_details(&skills))];
        let (hx, hy) = (start.0 % width, start.1 % height);
        let mut grid: Vec<Vec<char>> = (0..height)
            .map(|y| (0..width).map(|x| TILES[cells[y * 8 + x]]).collect())
            .collect();
        // No hero stands on a pile's, a guard's or a gate's tile (ADV-MAP-001); one may on a
        // chart's, a tower's or a tent's (E08 T14a); on water only in a boat (E08 T73b).
        let standable =
            |c: char| !matches!(c, '~' | 'f' | 'b' | 'm' | '#' | 'B' | 'P' | 'K' | 'X' | 'M');
        if mode == 3 {
            grid[hy][hx] = 'b';
        } else if !standable(grid[hy][hx]) {
            grid[hy][hx] = 'g';
        }
        let army: Vec<_> = creatures.iter().map(|&c| CREATURES[c]).collect();
        let mut heroes = vec![hero_at(1, 0, p(hx as u16, hy as u16), &army)];
        for (id, &(x, y)) in (2..).zip(&others) {
            let (x, y) = (x % width, y % height);
            let taken = heroes.iter().any(|h| h.pos == p(x as u16, y as u16));
            if (standable(grid[y][x]) || grid[y][x] == 'b') && !taken {
                heroes.push(hero_at(id, (id % 2) as u8, p(x as u16, y as u16), &[PEASANT]));
            }
        }
        // A hero on a boat's tile is put into the boat after the start (the setup places heroes
        // on land): it starts on the first free land tile, grass if there is none.
        let mut aboard = Vec::new();
        for index in 0..heroes.len() {
            let at = heroes[index].pos;
            if grid[usize::from(at.y)][usize::from(at.x)] != 'b' {
                continue;
            }
            let tiles = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
            let free = |(x, y): &(usize, usize)| {
                grid[*y][*x] != 'b' && !heroes.iter().any(|h| h.pos == p(*x as u16, *y as u16))
            };
            let mut land = tiles.clone().filter(free);
            let (x, y) = land
                .clone()
                .find(|&(x, y)| standable(grid[y][x]))
                .or_else(|| land.next())
                .unwrap();
            grid[y][x] = if standable(grid[y][x]) { grid[y][x] } else { 'g' };
            aboard.push((heroes[index].id, at));
            heroes[index].pos = p(x as u16, y as u16);
        }
        // Favorable Winds lie on the sea of `f` (one tile each), a monster on the sea of `m`.
        let on = |c: char| {
            (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .filter(|&(x, y)| grid[y][x] == c)
                .map(|(x, y)| p(x as u16, y as u16))
                .collect::<Vec<Pos>>()
        };
        let (winds, monsters) = (on('f'), on('m'));
        let rows: Vec<String> = grid
            .iter()
            .map(|row| row.iter().map(|&c| if matches!(c, 'f' | 'm') { '~' } else { c }).collect())
            .collect();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        let mut setup = coasted(&rows, heroes);
        setup.map.objects.extend(winds.iter().map(|&at| lying(WINDS, at, 1)));
        let monster = world(&["M"], 1, vec![]).map.objects.remove(0);
        setup.map.objects.extend(monsters.iter().map(|&anchor| ObjectSetup {
            anchor,
            ..monster.clone()
        }));
        let reef = |at: &Pos| reefs >> (at.y * 8 + at.x) & 1 == 1;
        setup.map.objects.extend(on('~').into_iter().filter(reef).map(obstacle));
        let plain = |c: char| matches!(c, 'g' | 's' | 'w' | 'G' | 'S' | 'W' | 'd');
        // A Sanctuary blocks and is entered on its one tile, under hero `k` when `refuges[k]` and
        // it stands on land without an object.
        let mut placed: Vec<Pos> = Vec::new();
        for (hero, _) in setup.heroes.iter().zip(&refuges).filter(|(_, refuge)| **refuge) {
            let at = hero.pos;
            if !plain(grid[usize::from(at.y)][usize::from(at.x)]) {
                continue;
            }
            placed.push(at);
            setup.map.objects.push(ObjectSetup {
                scenery: Scenery::default(),
                class: 0,
                anchor: at,
                blocked: TileMask::from_bits(1),
                visitable: TileMask::from_bits(1),
                object_type: rules.1.object_type_by_key("t:sanctuary"),
                amount: None,
                drawn: TileMask::default(),
                monster: None,
                guards: None,
                holds: Holds::Nothing,
                owner: None,
            });
        }
        // A town blocks and is entered on its one tile, of red, blue or none by `kind % 3`,
        // defended from `kind` 3 on.
        for &(x, y, kind) in &towns {
            let (x, y) = (x % width, y % height);
            let anchor = p(x as u16, y as u16);
            if !plain(grid[y][x]) || placed.contains(&anchor)
            {
                continue;
            }
            placed.push(anchor);
            setup.map.objects.push(ObjectSetup {
                scenery: Scenery::Ownable,
                class: 0,
                anchor,
                blocked: TileMask::from_bits(1),
                visitable: TileMask::from_bits(1),
                object_type: rules.1.object_type_by_key("t:town"),
                amount: None,
                drawn: TileMask::default(),
                monster: None,
                guards: None,
                holds: Holds::Town {
                    formation: Formation::Loose,
                },
                owner: [Some(RED), Some(PlayerId::new(1)), None][kind % 3],
            });
            setup.town_factions.push(h3_content::FactionId::from_raw(0));
            setup.garrisons.push(if kind >= 3 {
                vec![ArmyStack { slot: 0, creature: PEASANT, count: 1 }]
            } else {
                vec![]
            });
        }
        let mut state = started(&rules, &setup).unwrap();
        for (hero, at) in aboard {
            let boat = state.boats().position(|(_, b)| b.tile == at).unwrap();
            state.put_aboard(hero, boat);
        }
        if key {
            state.give_key(RED, 0);
        }
        for round in 0..=picks.len() {
            let reach = reach_of(&state, &rules, &store, 1);
            prop_assert_eq!(&reach, &state.reach(&rules.0, &rules.1, &store, HeroId::new(1)).unwrap());
            let hero = state.hero(HeroId::new(1)).unwrap();
            let origin = hero.pos;
            if hero.boat.is_none() && matches!(mode, 1 | 2) {
                let few = picks.get(round).map_or(100, |&pick| pick as u32);
                for points in [hero.movement, few.min(hero.movement)] {
                    let with = (HeroId::new(1), points);
                    let reach = state.reach_with(&rules.0, &rules.1, &store, with).unwrap();
                    prop_assert_eq!(&reach, &by_passage(&state, &rules, &store, (1, points)));
                }
            }
            for (pos, left) in reach.tiles() {
                let path = reach.path(pos).unwrap();
                // Over an explored tile: a hidden one is read without its heroes (a flight's pass,
                // ADV-QUIRK-15), its walk cut there under the compromise as above.
                let refuge = |tile: &Pos| {
                    state.is_explored(RED, *tile)
                        && (state.heroes().iter())
                            .any(|h| h.pos == *tile && state.refuge(&rules.1, RED, h))
                };
                prop_assert!(!path.iter().any(refuge), "{:?}", path);
                let mut moved = state.clone();
                let mut events = walk_of(&mut moved, &rules, &store, 1, path.clone()).unwrap();
                // E24 M5 T11b: a sighting comes with a step, before it; E24 M8 T10: a turn before a
                // visit from beside.
                events.retain(|e| {
                    !matches!(
                        e.kind,
                        AdventureEventKind::HeroSighted { .. } | AdventureEventKind::HeroTurned { .. }
                    )
                });
                let steps = events
                    .iter()
                    .filter(|e| matches!(e.kind, AdventureEventKind::HeroStepped { .. }))
                    .count();
                // A visit from the tile before steps one tile less; a gate the owner holds the
                // key of is no visit.
                let other = state
                    .heroes()
                    .iter()
                    .any(|h| h.pos == pos && h.id != HeroId::new(1));
                let visit = other
                    || state
                        .visit_at(&rules.1, RED, pos)
                        .is_some_and(|v| !v.pass && v.mode == Visit::Neighbour);
                // E08 T142b: under the compromise (`ADV-QUIRK-15` off, increment 15's design note
                // §11.1) a flight planned over a tile red had not explored stops on its last stop
                // node before a step the revealed tile forbids (the start if none), visiting
                // nothing and charged only the steps up to that node: the points the query reports
                // there, a node of the chosen path.
                let short = steps + usize::from(visit) < path.len();
                if short && !faithful && path[steps..].iter().any(|&tile| !state.is_explored(RED, tile)) {
                    let at = steps.checked_sub(1).map_or(origin, |last| path[last]);
                    let hero = moved.hero(HeroId::new(1)).unwrap();
                    prop_assert_eq!((hero.pos, Some(hero.movement)), (at, reach.points_left(at)));
                    prop_assert!(events.len() <= steps + 1);
                    continue;
                }
                prop_assert_eq!(steps + usize::from(visit), path.len());
                prop_assert!(events.len() <= steps + 1);
                let at = match path.len().checked_sub(2) {
                    _ if !visit => pos,
                    Some(before) => path[before],
                    None => origin,
                };
                let hero = moved.hero(HeroId::new(1)).unwrap();
                prop_assert_eq!((hero.pos, hero.movement), (at, left));
            }
            for next in around(&state, origin) {
                let mut moved = state.clone();
                let walked = walk_of(&mut moved, &rules, &store, 1, vec![next]);
                // The one step tried and not paid (ADV-MOV-006, MCL-Q189 (a)): no tile of the
                // query's by itself, the hero left there without points, nothing told.
                let (red, own) = ((RED, HeroId::new(1)), state.hero(HeroId::new(1)).unwrap().movement);
                let context = (&rules.0, &rules.1, &store[..]);
                let asked = state.move_points(context, red, &[next], own);
                if let Err(AdventureCommandError::TooFewPoints { cost, .. }) = asked {
                    prop_assert!(cost > own && walked.map_or(own == 0, |told| told.is_empty()));
                    let hero = moved.hero(HeroId::new(1)).unwrap();
                    prop_assert_eq!((hero.pos, hero.movement), (origin, 0));
                    continue;
                }
                match walked {
                    Ok(_) => {
                        let left = moved.hero(HeroId::new(1)).unwrap().movement;
                        prop_assert!(reach.points_left(next).is_some_and(|best| best >= left));
                    }
                    Err(_) => prop_assert_eq!(&moved, &state),
                }
            }
            let tiles: Vec<(Pos, u32)> = reach.tiles().collect();
            let Some(&pick) = picks.get(round) else { break };
            if tiles.is_empty() {
                break;
            }
            let (pos, _) = tiles[pick % tiles.len()];
            walk_of(&mut state, &rules, &store, 1, reach.path(pos).unwrap()).unwrap();
        }
    }
}

/// An object that blocks `at` alone (E12 T42: on water, an obstacle a flight passes over and a
/// water walk does not).
fn obstacle(at: Pos) -> ObjectSetup {
    ObjectSetup {
        blocked: TileMask::from_bits(1),
        object_type: None,
        ..lying(WINDS, at, 0)
    }
}

// covers: ADV-MOV-005, ADV-MOV-007, ADV-MOV-009, ADV-MOV-010, ADV-OBJ-004
#[test]
fn a_flight_s_and_a_water_walk_s_query_agree_with_the_passage_on_every_ground() {
    // Every ground of the layered search (E12 T42) from a hero on a chart, whose top a water walk
    // may not leave across: grass and roads, water with a boat and an obstacle on it, rock, a
    // blocker, a pile and another hero, the last column hidden, in both profiles, down to points
    // that pay no diagonal and no step at all.
    let rows = ["gggggB~~~", "gGCGGg~b~", "gdg#Bg~~~", "ggPgggg~~"];
    for faithful in [true, false] {
        let rules = hero_rules_with(faithful, [hero_skills(), sea_skills()].concat());
        let heroes = vec![
            hero_at(1, 0, p(2, 1), &[PEASANT]),
            hero_at(2, 1, p(0, 3), &[PEASANT]),
        ];
        let mut setup = coasted(&rows, heroes);
        setup.map.objects.push(obstacle(p(6, 1)));
        let state = started(&rules, &setup).unwrap();
        assert!(state.is_explored(RED, p(7, 3)) && !state.is_explored(RED, p(8, 1)));
        let reach_by = |skill, points| {
            let store = [
                Arc::new(hero_details(&[])),
                Arc::new(hero_details(&[(skill, 3)])),
            ];
            let with = (HeroId::new(1), points);
            let reach = state.reach_with(&rules.0, &rules.1, &store, with).unwrap();
            assert_eq!(reach, by_passage(&state, &rules, &store, (1, points)));
            reach
        };
        for points in [1300, 350, 120, 90, 40, 0] {
            reach_by(FLYING, points);
            reach_by(WATER_WALKING, points);
        }
        // A flight goes up off the chart, over the blocker, never onto the rock; a water walk
        // goes around the chart's top, onto neither.
        let flight = reach_by(FLYING, 1300);
        assert_eq!(flight.points_left(p(2, 0)), Some(1200));
        assert_eq!(flight.points_left(p(3, 2)), None);
        assert_eq!(flight.points_left(p(4, 2)), None);
        let walk = reach_by(WATER_WALKING, 1300);
        assert_eq!(walk.path(p(2, 0)).unwrap().len(), 2);
        assert_eq!(walk.points_left(p(4, 2)), None);
        // The road's price between two road tiles, the grass's off the road.
        assert_eq!(walk.points_left(p(4, 1)), Some(1300 - 100 - 50));
        // Only the flight passes over the obstacle on the water.
        let reef = walk.slot(p(6, 1)).unwrap();
        assert_eq!(
            (flight.passing[reef], walk.passing[reef]),
            (Some(950), None)
        );
    }
}

// covers: ADV-MOV-010, ADV-SEA-002
#[test]
fn a_boarding_that_leaves_more_than_its_step_replaces_an_earlier_one() {
    // The conversion to the sea's maximum (1500 for 1300) leaves a boarding more than its step
    // does, so the search never passes over a step onto a boat by the points it leaves (E12 T42,
    // `Ground::Met`): the swamp's diagonal boards first (1300 - 100 - 247 = 953, 1099 at sea);
    // the grass's step leaves 1300 - 141 - 100 = 1059, fewer than 1099, but 1221 at sea.
    for faithful in [true, false] {
        let rules = hero_rules_with(faithful, [hero_skills(), sea_skills()].concat());
        let heroes = vec![hero_at(1, 0, p(1, 2), &[PEASANT])];
        let state = started(&rules, &coasted(&["##b", "#wg", "#g#"], heroes)).unwrap();
        let store = [
            Arc::new(hero_details(&[])),
            Arc::new(hero_details(&[(WATER_WALKING, 3), (ADMIRAL, 1)])),
        ];
        let reach = reach_of(&state, &rules, &store, 1);
        assert_eq!(reach.points_left(p(2, 0)), Some(1059 * 1500 / 1300));
        assert_eq!(reach.path(p(2, 0)), Some(vec![p(2, 1), p(2, 0)]));
        assert_eq!(reach, by_passage(&state, &rules, &store, (1, 1300)));
    }
}

// covers: ADV-MOV-007, ADV-OBJ-003
#[test]
fn the_tiles_a_removed_object_frees_are_reached_and_walked() {
    // A wall of a blocker, a pile and a town-like gate at column 1; the hero at (0, 0).
    let rules = movement_rules(false);
    let mut state = world_state(
        &rules,
        &["gBg", "gPg", "gTg"],
        vec![hero_at(1, 0, p(0, 0), &[PEASANT])],
    );
    let walled = reach(&state, &rules, 1);
    // The blocker and the untyped gate stop the search; the pile is a destination, the visit's
    // (E08 T13b), a diagonal step paid from (0, 0), where the hero stays; nothing past it.
    assert_eq!(walled.points_left(p(1, 0)), None);
    assert_eq!(walled.points_left(p(1, 2)), None);
    assert_eq!(walled.points_left(p(1, 1)), Some(1300 - 141));
    assert_eq!(walled.path(p(1, 1)), Some(vec![p(1, 1)]));
    assert_eq!(walled.points_left(p(2, 1)), None);
    assert_eq!(
        walk(&mut state.clone(), &rules, 1, vec![p(1, 1), p(2, 1)]),
        Err(AdventureCommandError::PastVisit { step: 1 })
    );
    // The pile (object 1 in map order) leaves the map: its tile is reached and walked through.
    state.remove_object(1);
    let open = reach(&state, &rules, 1);
    assert!(open.points_left(p(1, 1)).is_some());
    assert!(open.points_left(p(2, 1)).is_some());
    assert_eq!(open.points_left(p(1, 0)), None);
    walk(&mut state, &rules, 1, vec![p(1, 1), p(2, 1)]).unwrap();
}

/// Red's hero at `at` on three rows of grass whose middle one holds `chart` at (2, 1).
fn chart_world(rules: &(Ruleset, AdventureRuleset), chart: char, at: Pos) -> AdventureState {
    let middle = std::format!("gg{chart}ggggggggggggg");
    world_state(
        rules,
        &["gggggggggggggggg", &middle, "gggggggggggggggg"],
        vec![hero_at(1, 0, at, &[PEASANT])],
    )
}

// covers: ADV-OBJ-003
#[test]
fn a_chart_is_a_destination_with_the_points_left_on_it() {
    let rules = movement_rules(false);
    let state = world_state(
        &rules,
        &["ggCggggg"],
        vec![hero_at(1, 0, p(0, 0), &[PEASANT])],
    );
    let reach = reach(&state, &rules, 1);
    assert_eq!(reach.points_left(p(2, 0)), Some(1300 - 200));
    assert_eq!(reach.path(p(2, 0)), Some(vec![p(1, 0), p(2, 0)]));
    // Nothing past it: the path ends at the visit.
    assert_eq!(reach.points_left(p(3, 0)), None);
    let mut moved = state.clone();
    walk(&mut moved, &rules, 1, reach.path(p(2, 0)).unwrap()).unwrap();
    assert_eq!(moved.hero(HeroId::new(1)).unwrap().movement, 1100);
}

// covers: ADV-OBJ-004
#[test]
fn the_query_keeps_off_a_chart_s_top() {
    let rules = movement_rules(false);
    // From above, the chart is reached around a corner: a diagonal and a step along the row.
    let reach_above = reach(&chart_world(&rules, 'C', p(2, 0)), &rules, 1);
    assert_eq!(reach_above.points_left(p(2, 1)), Some(1300 - 141 - 100));
    let path = reach_above.path(p(2, 1)).unwrap();
    assert_eq!((path.len(), path[0].y), (2, 1));
    // An open chart, straight down.
    let open = reach(&chart_world(&rules, 'c', p(2, 0)), &rules, 1);
    assert_eq!(open.path(p(2, 1)), Some(vec![p(2, 1)]));
    // Standing on a chart, the hero reaches the three tiles above only around a corner; on an
    // open chart, straight up.
    let on = reach(&chart_world(&rules, 'C', p(2, 1)), &rules, 1);
    for up in [p(1, 0), p(2, 0), p(3, 0)] {
        assert_eq!(on.path(up).map(|path| path.len()), Some(2), "{up:?}");
    }
    assert_eq!(on.points_left(p(2, 0)), Some(1300 - 100 - 141));
    assert_eq!(on.path(p(2, 2)), Some(vec![p(2, 2)]));
    let on_open = reach(&chart_world(&rules, 'c', p(2, 1)), &rules, 1);
    assert_eq!(on_open.path(p(2, 0)), Some(vec![p(2, 0)]));
}

// covers: ADV-VIS-005, ADV-OBJ-003
#[test]
fn a_gate_is_crossed_by_its_key_s_holders_only() {
    // A wall of rock at column 1 with a gate of key 0 in it; the hero at (0, 1).
    let rules = movement_rules(false);
    let mut state = world_state(
        &rules,
        &["g#ggg", "gXggg", "g#ggg"],
        vec![hero_at(1, 0, p(0, 1), &[PEASANT])],
    );
    state.explore_all();
    // Without the key the gate is a destination, the visit's from (0, 1): nothing past it.
    let shut = reach(&state, &rules, 1);
    assert_eq!(shut.points_left(p(1, 1)), Some(1300 - 100));
    assert_eq!(shut.path(p(1, 1)), Some(vec![p(1, 1)]));
    assert!((2..5).all(|x| shut.points_left(p(x, 1)).is_none()));
    // With it the gate's tile is one like any other: on the way, and an end too.
    state.give_key(RED, 0);
    let open = reach(&state, &rules, 1);
    assert_eq!(open.points_left(p(1, 1)), Some(1300 - 100));
    assert_eq!(open.points_left(p(4, 1)), Some(1300 - 400));
    let path = open.path(p(3, 0)).unwrap();
    assert_eq!((path.len(), path[0]), (3, p(1, 1)));
    for to in [p(1, 1), p(4, 1)] {
        let mut moved = state.clone();
        walk(&mut moved, &rules, 1, open.path(to).unwrap()).unwrap();
        let hero = moved.hero(HeroId::new(1)).unwrap();
        assert_eq!((hero.pos, Some(hero.movement)), (to, open.points_left(to)));
    }
    // A key of another colour opens nothing.
    let mut other = world_state(
        &rules,
        &["g#ggg", "gXggg", "g#ggg"],
        vec![hero_at(1, 0, p(0, 1), &[PEASANT])],
    );
    other.explore_all();
    other.give_key(RED, 1);
    assert_eq!(reach(&other, &rules, 1), shut);
}
