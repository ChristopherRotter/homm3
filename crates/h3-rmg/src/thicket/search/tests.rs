//! The search on maps drawn at random: every move that stays is fairer, every other leaves the map
//! as it was, and what the plan asks for stands at the end.

use alloc::vec::Vec;

use super::*;
use crate::balance::tests::crossings::map;
use crate::balance::tests::floods::Numbers;
use crate::balance::tests::{a_map, lines};
use crate::cells::FREE;
use crate::generate::{NoTrace, Stream};
use crate::objects::Object;
use crate::obstacles::obstacles;
use crate::obstacles::rows;
use crate::part::{ObjectTemplate, Obstacle};
use crate::thicket::Thicket;

/// What step 13 and the search read of the pack.
struct Pack {
    lines: Vec<ObjectTemplate>,
    rows: Vec<Obstacle>,
}

impl Pack {
    fn new() -> Self {
        Self {
            lines: lines(),
            rows: rows(),
        }
    }

    fn input(&self) -> ObstacleInput<'_> {
        ObstacleInput {
            templates: &self.lines,
            rows: &self.rows,
            cosmetic: false,
        }
    }
}

/// `map` with the plan `mark` gives its free cells, and step 13's obstacles by it.
fn grown(map: &mut GeneratedMap, pack: &Pack, seed: u32, mut mark: impl FnMut(usize) -> PlanMark) {
    let placed = map.objects.placed().len();
    for i in 0..map.cells.cells().len() {
        if map.cells.objects_of(i).is_empty() {
            // On a finished map nothing is closed but by an object.
            map.cells.cells_mut()[i].tile_data |= FREE;
            mark(i).set(&mut map.cells.cells_mut()[i]);
        }
    }
    map.thicket = Some(Thicket {
        marks: map.cells.cells().iter().map(PlanMark::of).collect(),
        walled: 0,
        kept: 0,
        sought: None,
        placed,
        #[cfg(feature = "lab")]
        round: Default::default(),
    });
    let mut trace = NoTrace;
    let mut stream = Stream::new(seed, &mut trace);
    let (cells, objects) = (&mut map.cells, &mut map.objects);
    obstacles(&mut stream, &pack.input(), cells, objects).unwrap();
}

/// A finished map drawn at random with a plan of patches, here and there a river and one's end.
fn drawn(rng: &mut Numbers, pack: &Pack) -> GeneratedMap {
    let mut map = map(rng);
    let (side, _, _) = map.cells.size();
    let patches: Vec<usize> = (0..400).map(|_| rng.below(4)).collect();
    let seed = rng.below(1 << 31) as u32;
    grown(&mut map, pack, seed, |i| {
        let (x, y) = (i as i32 % side, i as i32 / side);
        match patches[(y / 3 * 14 + x / 3) as usize % patches.len()] {
            0 => PlanMark::Kept,
            1 => PlanMark::Obstacle,
            _ => PlanMark::Loose,
        }
    });
    let count = map.cells.cells().len();
    for _ in 0..rng.below(count / 20) {
        map.cells.cells_mut()[rng.below(count)].tile |= 1 << 14;
    }
    let mut prototypes = map.objects.prototypes().iter();
    let delta = prototypes.position(|p| p.shape.class == DELTA as u32);
    let at = [
        rng.below(side as usize) as i32,
        rng.below(side as usize) as i32,
        0,
    ];
    map.objects.add(&mut map.cells, delta.unwrap(), at);
    map
}

/// The way to judge: the default, or one with bounds.
fn fairness(rng: &mut Numbers) -> Fairness {
    let mut out = Fairness::default();
    if rng.below(2) == 0 {
        out.bounds = core::array::from_fn(|_| (rng.below(2) == 0).then(|| rng.below(9_000) as u16));
    }
    out
}

// covers: RMG-AIM-061
/// Move by move: one that stays is fairer and cuts no start off from a place, the others leave the
/// map as it was; the travels are those of the map as it is.
#[test]
fn a_move_stays_only_if_the_map_is_fairer() {
    let (mut rng, pack) = (Numbers(11), Pack::new());
    let (mut stayed, mut left, mut others) = (0, 0, 0);
    for seed in 0..100 {
        let map = drawn(&mut rng, &pack);
        let fairness = fairness(&mut rng);
        let frame = TravelFrame::new(&map, &fairness.pace);
        let thicket = map.thicket.as_ref().unwrap();
        let search = Search {
            frame: &frame,
            fairness: &fairness,
            marks: &thicket.marks,
            placed: thicket.placed,
            moves: 0,
        };
        let (mut cells, mut objects) = (map.cells.clone(), map.objects.clone());
        let crossing = Crossing::new(&frame, &map.cells, &map.objects, &fairness.pace);
        let first = search.reached(&crossing, &map.cells, &map.objects);
        let sites = &crossing.travels().sites;
        let site = |door: usize| sites.iter().any(|site| site.cell == door);
        others += first.iter().filter(|&&(_, door)| !site(door)).count();
        let mut board = Board {
            now: search.unfair(crossing.travels()),
            reached: first.clone(),
            crossing,
            refill: Refill::new(&pack.input(), &mut cells, &mut objects),
        };
        let spots = search.spots(&map.cells, &map.objects);
        if spots.all.is_empty() {
            continue;
        }
        let mut draws = Rng::from_seed(seed);
        for _ in 0..40 {
            let was = (board.refill.cells().clone(), board.refill.objects().clone());
            let (now, travels) = (board.now, board.crossing.travels().clone());
            if search.step(&mut board, &spots, &mut draws) {
                assert!(board.now < now);
                assert_eq!(board.now, search.unfair(board.crossing.travels()));
                let (cells, objects) = (board.refill.cells(), board.refill.objects());
                let now = Crossing::new(&frame, cells, objects, &fairness.pace);
                assert!(first.iter().all(|&(start, door)| now.gets_to(start, door)));
                stayed += 1;
            } else {
                assert!(board.now == now && board.crossing.travels() == &travels);
                assert!(board.refill.cells() == &was.0);
                assert!(board.refill.objects() == &was.1);
                left += 1;
            }
            // Those of a move taken back are as they were.
            let (cells, objects) = (board.refill.cells(), board.refill.objects());
            if board.now != now {
                let whole = frame.flood(cells, objects, &fairness.pace);
                assert!(board.crossing.travels() == &whole);
            }
        }
    }
    // Among the entrances are some the balance does not ask for.
    assert!(
        stayed > 40 && left > 2_000 && others > 100,
        "{stayed} {left} {others}"
    );
}

/// The objects of `map` before the first obstacle, the rivers' ends and the obstacles they touch.
fn standing(map: &GeneratedMap) -> Vec<(u32, [i32; 3])> {
    let placed = map.thicket.as_ref().unwrap().placed;
    let all = map.objects.placed().iter().enumerate();
    let touched = |o: &Object| {
        let shape = &map.objects.prototypes()[o.prototype].shape;
        let [x, y, z] = o.position;
        let cells = (0..shape.height).flat_map(|r| (0..shape.width).map(move |c| (c, r)));
        cells
            .filter_map(|(c, r)| map.cells.get(x - c, y - r, z))
            .any(|cell| cell.river() != 0)
    };
    all.filter(|(k, o)| *k < placed || o.class == DELTA as u32 || touched(o))
        .map(|(_, o)| (o.class, o.position))
        .collect()
}

// covers: RMG-AIM-061
/// What the plan keeps free stays open and what it asks for stays closed, roads, rivers and water
/// are as they were, and so is every object but the obstacles; the report says what was done, and
/// the same draws do the same.
#[test]
fn the_search_keeps_to_the_plan() {
    let (mut rng, pack) = (Numbers(23), Pack::new());
    let (mut fairer, mut opened, mut closed) = (0, 0, 0);
    for seed in 0..100 {
        let map = drawn(&mut rng, &pack);
        let mut objectives = crate::attempts::tests::objectives(1);
        (objectives.fairness, objectives.moves) = (fairness(&mut rng), 60);
        // With large obstacles alone not every one taken away can be replaced.
        let input = ObstacleInput {
            rows: &pack.rows[seed as usize % 2..],
            ..pack.input()
        };
        let sought = |moves| {
            let mut out = map.clone();
            let objectives = Objectives {
                moves,
                ..objectives
            };
            seek(&mut out, &objectives, &input, &mut Rng::from_seed(seed));
            out
        };
        let moved = sought(60);
        assert!(moved == sought(60));
        let did = moved.thicket.as_ref().unwrap().sought.unwrap();
        let total = |map| {
            let measure = BalanceMeasure::new(map, &objectives.fairness);
            measure.total(&objectives.fairness.weights)
        };
        assert_eq!(did.before, total(&map));
        if objectives.fairness.bounds == Fairness::default().bounds {
            assert!(total(&moved) <= did.before);
            assert_eq!(total(&moved) < did.before, did.taken > 0);
        }
        assert!(did.taken <= did.moves && did.moves <= 60);
        assert_eq!(standing(&map), standing(&moved));
        let mut changed = [0; 2];
        let cells = map.cells.cells().iter().zip(moved.cells.cells());
        let marks = &map.thicket.as_ref().unwrap().marks;
        for (i, ((was, is), mark)) in cells.zip(marks).enumerate() {
            let [before, after] = [&map, &moved].map(|map| map.cells.shut(i));
            changed[0] += u32::from(before && !after);
            changed[1] += u32::from(!before && after);
            assert_eq!((was.tile, was.zone), (is.tile, is.zone));
            if before != after {
                assert_eq!(*mark, Some(PlanMark::Loose));
                assert!(before || was.road() == 0 && was.river() == 0);
            }
            assert!(is.tile_data & FREE != 0 || !moved.cells.objects_of(i).is_empty());
        }
        assert_eq!([did.opened, did.closed], changed);
        // No move leaves the map as it was, but for the report.
        let mut still = sought(0);
        let report = still.thicket.as_mut().unwrap().sought.take().unwrap();
        assert!(still == map && (report.moves, report.taken) == (0, 0));
        fairer += u32::from(did.taken > 0);
        opened += did.opened;
        closed += did.closed;
    }
    assert!(
        fairer > 30 && opened > 50 && closed > 50,
        "{fairer} {opened} {closed}"
    );
}

// covers: RMG-AIM-061
/// A map nothing on which is left to chance is left alone, and so is one that could not be fairer;
/// one without a plan too.
#[test]
fn a_map_without_room_or_need_is_left_alone() {
    let pack = Pack::new();
    let mut objectives = crate::attempts::tests::objectives(1);
    objectives.moves = 50;
    let seek = |map: &mut GeneratedMap, objectives: &Objectives| {
        seek(map, objectives, &pack.input(), &mut Rng::from_seed(3));
        map.thicket.as_ref().and_then(|t| t.sought)
    };
    let mut planned = a_map(Some(6));
    grown(&mut planned, &pack, 1, |_| PlanMark::Kept);
    assert_eq!(
        seek(&mut planned, &objectives).map(|did| did.moves),
        Some(0)
    );
    let mut fair = a_map(Some(6));
    grown(&mut fair, &pack, 1, |_| PlanMark::Loose);
    objectives.fairness.weights = [0; 7];
    assert_eq!(seek(&mut fair, &objectives), Some(Sought::default()));
    let mut bare = a_map(Some(6));
    assert_eq!(seek(&mut bare, &objectives), None);
}
