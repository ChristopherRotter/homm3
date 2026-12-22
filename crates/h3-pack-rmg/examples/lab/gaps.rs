//! A search over the obstacles of a finished map (`--obstacles gaps`): local moves on what step 13
//! grew, each judged by the balance's own floods, the objects, the guards and the roads as they are.
//!
//! A move takes the obstacles on a small window off and grows them again from the plan's own marks, by
//! step 13's own score and draws, so what comes looks like what went; or it leaves a gap where a wall
//! was, or a wall where a gap was. It is refused when a site a start reached is reached no more, when a
//! cell the plan keeps free is cut off, or when a wall that holds a guard's way shut opens
//! ([`Marks::shut`]).

use h3_rmg::{
    BalanceMeasure, Cells, Crossing, Fairness, GeneratedMap, NEVER, ObstacleFill, Pace, PlanMark,
    TravelFrame, Travels,
};

use crate::model::Rng;
use crate::obstacles;
use crate::shape::Grid;

/// How the search works (`--gaps name=value,…`).
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// The moves tried, each judged once.
    pub moves: f64,
    /// The share of moves whose middle lies by a guard, where a gap or a wall decides what is fought.
    pub near: f64,
    /// The share of moves on all cells left to chance round one guard ([`Search::rings`]).
    pub ring: f64,
    /// A window's reach, from its middle, at most.
    pub reach: f64,
    /// The chances of a gap and of a wall in place of a window grown again.
    pub open: f64,
    pub close: f64,
    /// The heat at the start, in per cent of the total; it falls to a twentieth.
    pub heat: f64,
    /// What a move without heat must win at least: moves that win nothing only wear the look.
    pub least: f64,
    /// Whether every move told to change nothing is flooded all the same, to check it.
    pub check: f64,
    /// Whether [`holes`] settles every cell left to chance, the rest as chance had it, or its rings alone.
    pub exact: f64,
    /// What a cell of land blocked more or less than at the start costs, in per cent of the total per
    /// per cent of the land.
    pub dense: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            moves: 300.0,
            near: 0.5,
            ring: 0.5,
            reach: 2.0,
            open: 0.25,
            close: 0.25,
            heat: 0.0,
            least: 0.0,
            check: 0.0,
            exact: 0.0,
            dense: 0.0,
        }
    }
}

impl Options {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "moves" => &mut self.moves,
            "near" => &mut self.near,
            "ring" => &mut self.ring,
            "reach" => &mut self.reach,
            "open" => &mut self.open,
            "close" => &mut self.close,
            "heat" => &mut self.heat,
            "least" => &mut self.least,
            "check" => &mut self.check,
            "exact" => &mut self.exact,
            "dense" => &mut self.dense,
            _ => return None,
        } = value;
        Some(())
    }
}

/// The plan as step 10 left it, for the search.
#[derive(Default, Clone)]
pub struct Marks {
    pub side: i32,
    pub mark: Vec<Option<PlanMark>>,
    /// Per cell whether it is a wall that holds a guard's way shut: a zone's border or the ring round a
    /// pile, marked for obstacles.
    pub shut: Vec<bool>,
    /// Whether a cell lies by an object, a passage or water: what is kept free there stays free.
    pub held: Vec<bool>,
    /// Whether the cell is one of [`bypasses`]' or [`holes`]', closed: it stays closed.
    pub closed: Vec<bool>,
    /// The first obstacle among the placed objects.
    pub first: usize,
}

/// What a search did.
#[derive(Clone, Copy, Debug, Default)]
pub struct Did {
    pub before: f64,
    pub after: f64,
    pub taken: u32,
    pub refused: u32,
    /// The moves judged by a flood, and those dropped without one: they change no time but their cells'.
    pub judged: u32,
    pub idle: u32,
    /// The floods that found anew only the times that change ([`Crossing::update`]).
    pub light: u32,
    /// The times the floods found changed, and all they found.
    pub moved: f64,
    pub all: f64,
    /// The cells blocked at the end that were not, and the other way round.
    pub closed: u32,
    pub opened: u32,
}

/// Whether nothing walks on the cell.
fn blocked(fill: &ObstacleFill<'_>, i: usize) -> bool {
    let c = &fill.cells().cells()[i];
    c.tile_data & obstacles::FREE == 0 || c.land() == obstacles::ROCK
}

/// Whether a wall may be grown on the free cell where the plan has none: no road, no way to an object.
fn closes(fill: &ObstacleFill<'_>, marks: &Marks, i: usize) -> bool {
    let c = &fill.cells().cells()[i];
    let kept = marks.mark[i].is_none_or(|m| m == PlanMark::Kept);
    !blocked(fill, i)
        && c.tile >> 26 & 0xF == 0
        && c.land() != obstacles::WATER
        && !(kept && marks.held[i])
}

/// The pace of heroes who walk for nothing: a place's time is when an army beats the strongest guard on
/// the way there that is least guarded.
pub fn guarded_pace() -> Pace {
    Pace {
        land: [0; 8],
        water: 0,
        roads: [0; 3],
        native: 0,
        ..Pace::default()
    }
}

/// The map with every cell the plan leaves to chance closed, or open.
pub fn loose(cells: &Cells, marks: &Marks, closed: bool) -> Cells {
    let mut cells = cells.clone();
    for (i, mark) in marks.mark.iter().enumerate() {
        if *mark == Some(PlanMark::Loose) {
            cells.close(i, closed);
        }
    }
    cells
}

/// The cells to close so that no way over the cells left to chance leads round a guard: each such cell
/// takes the guards of the nearest of the plan's own ways, and where two meet of which one asks for less,
/// the cell of the other is closed. A landing from the sea is none.
pub fn bypasses(map: &GeneratedMap, frame: &TravelFrame, marks: &Marks) -> Vec<usize> {
    let pace = guarded_pace();
    let shut = loose(&map.cells, marks, true);
    let opens = frame.opens(&shut, &map.objects, &pace);
    let mut level = frame.flood(&shut, &map.objects, &pace).times;
    let cells = map.cells.cells();
    let (grid, n) = (Grid(marks.side), (marks.side * marks.side) as usize);
    let near = |i: usize| {
        let steps = (-1..=1).flat_map(|b| (-1..=1).map(move |a| [a, b]));
        let base = i / n * n;
        let to = steps.filter_map(move |d| grid.step(i - base, d).map(|j| base + j));
        let sea = cells[i].land() == obstacles::WATER;
        to.filter(move |&j| j != i && (cells[j].land() == obstacles::WATER) == sea)
    };
    let free = |i: usize| marks.mark[i] == Some(PlanMark::Loose);
    let mut known: Vec<bool> = (0..cells.len())
        .map(|i| level.iter().any(|l| l[i] != NEVER))
        .collect();
    let mut edge: Vec<usize> = (0..cells.len()).filter(|&i| known[i]).collect();
    while !edge.is_empty() {
        let mut next = Vec::new();
        for i in edge {
            for j in near(i).filter(|&j| free(j)) {
                if !known[j] {
                    known[j] = true;
                    level.iter_mut().for_each(|l| l[j] = l[i].max(opens[j]));
                    next.push(j);
                }
            }
        }
        edge = next;
    }
    let mut closed = vec![false; cells.len()];
    let less = |a: usize, b: usize| {
        let less = |l: &Vec<u32>| l[b] != NEVER && l[a].max(opens[b]) < l[b];
        level.iter().any(less)
    };
    for i in (0..cells.len()).filter(|&i| known[i] && free(i)) {
        for j in near(i).filter(|&j| known[j]) {
            if closed[i] || closed[j] {
                continue;
            }
            // The cell of the way that asks for more, or the one of the two the plan leaves open.
            if less(j, i) {
                closed[i] = true;
            } else if less(i, j) {
                closed[if free(j) { j } else { i }] = true;
            }
        }
    }
    // What chance opens and no way of the plan reaches, land behind a shore, stays open: the closed cells
    // by the water are given up first, then all.
    let seen = frame.flood(&map.cells, &map.objects, &pace);
    let shore = |i: usize| {
        let steps = (-2..=2).flat_map(|b| (-2..=2).map(move |a| [a, b]));
        let base = i / n * n;
        let mut to = steps.filter_map(|d| grid.step(i - base, d));
        to.any(|j| cells[base + j].land() == obstacles::WATER)
    };
    let all: Vec<usize> = (0..cells.len()).filter(|&i| closed[i]).collect();
    let dry: Vec<usize> = all.iter().copied().filter(|&i| !shore(i)).collect();
    let keeps = |closed: &Vec<usize>| {
        let mut cells = map.cells.clone();
        closed.iter().for_each(|&i| cells.close(i, true));
        all_reached(&seen, &frame.flood(&cells, &map.objects, &pace))
    };
    [all, dry].into_iter().find(keeps).unwrap_or_default()
}

/// The cells to keep free so that chance cuts nothing off: the plan alone leads nowhere near some sites, a
/// start reaches them over cells left to chance, and another fill may close those. The shortest way over
/// what is free on `map`, from what the plan reaches.
pub fn lifelines(map: &GeneratedMap, frame: &TravelFrame, marks: &Marks) -> Vec<usize> {
    let pace = guarded_pace();
    let seen = frame.flood(&map.cells, &map.objects, &pace);
    let shut = frame.flood(&loose(&map.cells, marks, true), &map.objects, &pace);
    let (grid, n) = (Grid(marks.side), (marks.side * marks.side) as usize);
    let cells = map.cells.cells();
    let near = |i: usize| {
        let steps = (-1..=1).flat_map(|b| (-1..=1).map(move |a| [a, b]));
        let base = i / n * n;
        steps.filter_map(move |d| grid.step(i - base, d).map(|j| base + j))
    };
    let mut out = Vec::new();
    for (s, known) in shut.times.iter().enumerate() {
        let lost = seen.sites.iter().zip(&shut.sites);
        let lost: Vec<usize> = lost
            .filter(|(a, b)| a.times[s] != NEVER && b.times[s] == NEVER)
            .map(|(a, _)| a.cell)
            .collect();
        if lost.is_empty() {
            continue;
        }
        let mut from: Vec<Option<usize>> = (0..cells.len())
            .map(|i| (known[i] != NEVER).then_some(i))
            .collect();
        let mut queue: std::collections::VecDeque<usize> =
            (0..cells.len()).filter(|&i| from[i].is_some()).collect();
        while let Some(i) = queue.pop_front() {
            for j in near(i).filter(|&j| cells[j].tile_data & obstacles::FREE != 0) {
                if from[j].is_none() && cells[j].land() != obstacles::ROCK {
                    from[j] = Some(i);
                    queue.push_back(j);
                }
            }
        }
        for site in lost {
            let mut at = near(site).find(|&i| from[i].is_some());
            while let Some(i) = at {
                if marks.mark[i] == Some(PlanMark::Loose) {
                    out.push(i);
                }
                at = from[i].filter(|&back| back != i);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Union-find by the least index.
fn root(of: &mut [usize], mut i: usize) -> usize {
    while of[i] != i {
        of[i] = of[of[i]];
        i = of[i];
    }
    i
}

fn join(of: &mut [usize], a: usize, b: usize) -> bool {
    let (a, b) = (root(of, a), root(of, b));
    of[a.max(b)] = a.min(b);
    a != b
}

/// The cells to keep free so that the plan's ways lead past the guards of piles and mines: where a guard
/// that holds no passage stands on a way, the shortest way round it over the cells left to chance.
pub fn detours(map: &GeneratedMap, frame: &TravelFrame, marks: &Marks) -> Vec<usize> {
    let pace = Pace {
        beats: [0, 1, 1_000_000_000, 2_000_000_000, 3_000_000_000],
        ..guarded_pace()
    };
    let every = frame.opens(&map.cells, &map.objects, &pace);
    let passage = (frame.clone().passages(map)).opens(&map.cells, &map.objects, &pace);
    let n = (marks.side * marks.side) as usize;
    let grid = Grid(marks.side);
    let cells = map.cells.cells();
    let count = cells.len();
    let near = |i: usize| {
        let steps = (-1..=1).flat_map(|b| (-1..=1).map(move |a| [a, b]));
        let base = i / n * n;
        let to = steps.filter_map(move |d| grid.step(i - base, d).map(|j| base + j));
        let sea = cells[i].land() == obstacles::WATER;
        to.filter(move |&j| j != i && (cells[j].land() == obstacles::WATER) == sea)
    };
    let kept = |i: usize| marks.mark[i] == Some(PlanMark::Kept) && passage[i] == 0;
    // The ways as the plan leaves them, and what is left of them without the guards on them.
    let mut whole: Vec<usize> = (0..count).collect();
    let mut left = whole.clone();
    for i in (0..count).filter(|&i| kept(i)) {
        for j in near(i).filter(|&j| j < i && kept(j)) {
            join(&mut whole, i, j);
            if every[i] == 0 && every[j] == 0 {
                join(&mut left, i, j);
            }
        }
    }
    let free = |i: usize| marks.mark[i] == Some(PlanMark::Loose) && every[i] == 0;
    // Each cell left to chance with the nearest of the plan's cells, and the way there.
    let mut from: Vec<Option<(usize, usize)>> = (0..count)
        .map(|i| (kept(i) && every[i] == 0).then_some((i, i)))
        .collect();
    let mut edge: Vec<usize> = (0..count).filter(|&i| from[i].is_some()).collect();
    let mut meet: Vec<(usize, usize, usize)> = Vec::new();
    let mut steps = vec![0usize; count];
    while !edge.is_empty() {
        let mut next = Vec::new();
        for i in edge {
            let Some((source, _)) = from[i] else { continue };
            for j in near(i) {
                match from[j] {
                    None if free(j) => {
                        from[j] = Some((source, i));
                        steps[j] = steps[i] + 1;
                        next.push(j);
                    }
                    Some(_) if free(i) => meet.push((steps[i] + steps[j], i, j)),
                    _ => {}
                }
            }
        }
        edge = next;
    }
    meet.sort_unstable();
    let mut out = Vec::new();
    for (_, i, j) in meet {
        let ends = [i, j].map(|c| from[c].map_or(c, |f| f.0));
        if root(&mut whole, ends[0]) != root(&mut whole, ends[1])
            || !join(&mut left, ends[0], ends[1])
        {
            continue;
        }
        for mut c in [i, j] {
            while let Some((_, back)) = from[c].filter(|_| free(c)) {
                out.push(c);
                c = back;
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The cells round a guard, by how the plan may settle them: closed, and who comes by fights; kept free,
/// and it is walked round.
struct Ring {
    cells: Vec<usize>,
    open: bool,
}

/// What [`holes`] settles: the cells to close, those to keep free, and the total it saw at the start and
/// at the end.
pub struct Settled {
    pub closed: Vec<usize>,
    pub freed: Vec<usize>,
    pub did: Did,
}

/// A search over the plan: for every guard that stands on one of the plan's ways, whether the cells left
/// to chance round it are closed or kept free, settled by the balance's own floods. `map` is the map as
/// chance made it, for the ground, the guards and the rest of the cells left to chance; `closed` are cells
/// closed whatever comes. A guard of a passage is always closed in.
pub fn holes(
    map: &GeneratedMap,
    marks: &Marks,
    closed: &[usize],
    fairness: &Fairness,
    options: &Options,
    rng: &mut Rng,
) -> Settled {
    let grid = Grid(marks.side);
    let n = (marks.side * marks.side) as usize;
    let pace = &fairness.pace;
    let frame = TravelFrame::new(map, pace);
    let mut cells = map.cells.clone();
    closed.iter().for_each(|&i| cells.close(i, true));
    let always: std::collections::BTreeSet<usize> = closed.iter().copied().collect();
    let place = |object: usize| {
        let o = map.objects.placed()[object];
        let shape = map.objects.prototypes()[o.prototype].shape;
        let [x, y, z] = o.position;
        let (x, y) = (x - shape.entrance[0], y - shape.entrance[1]);
        grid.at(x, y).map(|i| z as usize * n + i)
    };
    let ring = |object: usize| {
        let at = place(object)?;
        let base = at / n * n;
        let near = |reach: i32| {
            let steps = (-reach..=reach).flat_map(move |b| (-reach..=reach).map(move |a| [a, b]));
            steps.filter_map(move |d| Some((d, base + grid.step(at - base, d)?)))
        };
        // Only where a way leads by it is there anything to settle.
        near(1)
            .any(|(_, i)| marks.mark[i] == Some(PlanMark::Kept))
            .then_some(())?;
        let outer = near(2).filter(|(d, _)| d[0].abs().max(d[1].abs()) == 2);
        let loose = outer
            .map(|(_, i)| i)
            .filter(|i| marks.mark[*i] == Some(PlanMark::Loose) && !always.contains(i));
        let cells: Vec<usize> = loose.collect();
        (!cells.is_empty()).then_some(Ring { cells, open: true })
    };
    let guards = map.mined.monsters.iter().chain(&map.treasured.monsters);
    let mut rings: Vec<Ring> = guards.filter_map(|m| ring(m.object)).collect();
    let judge = |cells: &Cells| {
        let travels = frame.flood(cells, &map.objects, pace);
        let measure = BalanceMeasure::of(&travels, fairness);
        f64::from(measure.total(&fairness.weights)) / 100.0
    };
    let mut count = vec![0u32; cells.cells().len()];
    let mut set = |cells: &mut Cells, ring: &Ring, first: bool| {
        // A cell of two rings is closed when either closes it.
        for &i in &ring.cells {
            if ring.open {
                count[i] -= u32::from(!first);
            } else {
                count[i] += 1;
            }
            cells.close(i, count[i] > 0);
        }
    };
    rings.iter().for_each(|r| set(&mut cells, r, true));
    let mut now = judge(&cells);
    let mut did = Did {
        before: now,
        ..Did::default()
    };
    let moves = if rings.is_empty() {
        0
    } else {
        options.moves as u32
    };
    for k in 0..moves {
        let r = rng.below(rings.len());
        rings[r].open ^= true;
        set(&mut cells, &rings[r], false);
        let new = judge(&cells);
        let heat = options.heat * 0.05f64.powf(f64::from(k) / f64::from(moves));
        if new <= now || (heat > 0.0 && rng.unit() < ((now - new) / heat).exp()) {
            now = new;
            did.taken += 1;
        } else {
            rings[r].open ^= true;
            set(&mut cells, &rings[r], false);
        }
    }
    did.after = now;
    did.closed = rings.iter().filter(|r| !r.open).count() as u32;
    did.opened = rings.iter().filter(|r| r.open).count() as u32;
    let all = |shut: bool| -> Vec<usize> {
        let of = rings.iter().flat_map(|r| &r.cells).copied();
        let mut of: Vec<usize> = of.filter(|&i| (count[i] > 0) == shut).collect();
        of.sort_unstable();
        of.dedup();
        of
    };
    let (mut closed, mut freed) = (closed.to_vec(), all(false));
    closed.extend(all(true));
    if options.exact > 0.0 {
        // Every other cell left to chance as chance had it: the map is the one judged here.
        let decided: std::collections::BTreeSet<usize> =
            closed.iter().chain(&freed).copied().collect();
        for i in (0..marks.mark.len()).filter(|i| !decided.contains(i)) {
            if marks.mark[i] == Some(PlanMark::Loose) {
                let shut = cells.cells()[i].tile_data & obstacles::FREE == 0;
                if shut { &mut closed } else { &mut freed }.push(i);
            }
        }
    }
    Settled { closed, freed, did }
}

/// Whether every site a start reaches in `from` it reaches in `to`.
fn all_reached(from: &Travels, to: &Travels) -> bool {
    let sites = from.sites.iter().zip(&to.sites);
    let lost = |a: &[u32], b: &[u32]| a.iter().zip(b).any(|(&a, &b)| a != NEVER && b == NEVER);
    !sites.clone().any(|(a, b)| lost(&a.times, &b.times))
}

/// The wandering monsters' class.
const MONSTERS: u32 = 54;

struct State {
    travels: Travels,
    total: f64,
}

pub struct Search<'a> {
    pub frame: &'a TravelFrame,
    /// The same with the passages' guards alone.
    pub passages: &'a TravelFrame,
    pub marks: &'a Marks,
    pub fairness: &'a Fairness,
    pub options: Options,
}

impl Search<'_> {
    fn judge(&self, travels: Travels) -> State {
        let measure = BalanceMeasure::of(&travels, self.fairness);
        State {
            total: f64::from(measure.total(&self.fairness.weights)) / 100.0,
            travels,
        }
    }

    /// Whether everything `from` reached is reached in `to`: the sites by the same starts, the plan's
    /// free cells by some start where they are not blocked.
    fn reaches(&self, fill: &ObstacleFill<'_>, from: &Travels, to: &Travels) -> bool {
        if !all_reached(from, to) {
            return false;
        }
        let any = |t: &Travels, i: usize| t.times.iter().any(|t| t[i] != NEVER);
        (0..self.marks.mark.len())
            .filter(|&i| self.marks.mark[i] == Some(PlanMark::Kept))
            .all(|i| !any(from, i) || any(to, i) || blocked(fill, i))
    }

    /// Per guard that stands on a way its cell and the cells left to chance two steps from it: open, and it
    /// is walked round.
    fn rings(&self, fill: &ObstacleFill<'_>) -> Vec<(usize, Vec<usize>)> {
        let grid = Grid(self.marks.side);
        let n = (self.marks.side * self.marks.side) as usize;
        let mark = &self.marks.mark;
        let objects = fill.objects().placed().iter().take(self.marks.first);
        let guards = objects.filter(|o| o.class == MONSTERS);
        let ring = |o: &h3_rmg::Object| {
            let shape = fill.objects().prototypes()[o.prototype].shape;
            let [x, y, z] = o.position;
            let at = grid.at(x - shape.entrance[0], y - shape.entrance[1])?;
            let base = z as usize * n;
            let near = |reach: i32| {
                let steps =
                    (-reach..=reach).flat_map(move |b| (-reach..=reach).map(move |a| [a, b]));
                steps.filter_map(move |d| Some((d, base + grid.step(at, d)?)))
            };
            let way = near(1).any(|(_, i)| mark[i] == Some(PlanMark::Kept));
            let outer = near(2).filter(|(d, _)| d[0].abs().max(d[1].abs()) == 2);
            let loose = outer
                .map(|(_, i)| i)
                .filter(|&i| mark[i] == Some(PlanMark::Loose));
            let loose: Vec<usize> = loose.filter(|_| way).collect();
            (!loose.is_empty()).then_some((base + at, loose))
        };
        guards.filter_map(ring).collect()
    }

    pub fn run(&self, fill: &mut ObstacleFill<'_>, rng: &mut Rng) -> Did {
        let marks = self.marks;
        let grid = Grid(marks.side);
        let n = (marks.side * marks.side) as usize;
        let o = &self.options;
        let (cells, objects) = (fill.cells().clone(), fill.objects().clone());
        let mut crossing = Crossing::new(self.frame, &cells, &objects, &self.fairness.pace);
        let start = self.judge(crossing.flood());
        let mut did = Did {
            before: start.total,
            ..Did::default()
        };
        let was: Vec<bool> = (0..marks.mark.len()).map(|i| blocked(fill, i)).collect();
        let land = marks.mark.iter().filter(|m| m.is_some()).count().max(1) as f64;
        let (mut now, mut more) = (start.total, 0i64);
        let first = start.travels;
        let mut seen = first.clone();
        let guarded_at = |fill: &ObstacleFill<'_>| {
            self.passages
                .flood(fill.cells(), fill.objects(), &guarded_pace())
        };
        let kept = guarded_at(fill);
        // No site is reached past less of the passages' guards than on the map as it came.
        let holds = |fill: &ObstacleFill<'_>| {
            let now = guarded_at(fill);
            let pairs = kept.sites.iter().zip(&now.sites);
            pairs
                .flat_map(|(a, b)| a.times.iter().zip(&b.times))
                .all(|(a, b)| b >= a)
        };
        let places: Vec<usize> = (0..marks.mark.len())
            .filter(|&i| marks.mark[i].is_some())
            .filter(|&i| {
                ![obstacles::WATER, obstacles::ROCK].contains(&fill.cells().cells()[i].land())
            })
            .collect();
        if places.is_empty() {
            return did;
        }
        let opens = self
            .frame
            .opens(fill.cells(), fill.objects(), &self.fairness.pace);
        let by_guard = |&i: &usize| {
            let steps = (-2..=2).flat_map(|b| (-2..=2).map(move |a| [a, b]));
            let mut to = steps.filter_map(|d| grid.step(i % n, d));
            marks.mark[i] == Some(PlanMark::Loose) && to.any(|j| opens[i / n * n + j] > 0)
        };
        let mut guarded: Vec<usize> = places.iter().copied().filter(by_guard).collect();
        if guarded.is_empty() {
            guarded.clone_from(&places);
        }
        let rings = self.rings(fill);
        let moves = o.moves as u32;
        for k in 0..moves {
            let ring = (!rings.is_empty() && rng.unit() < o.ring).then(|| rng.below(rings.len()));
            let of = if rng.unit() < o.near {
                &guarded
            } else {
                &places
            };
            let middle = ring.map_or_else(|| of[rng.below(of.len())], |r| rings[r].0);
            let reach = ring.map_or_else(|| 1 + rng.below(o.reach as usize) as i32, |_| 2);
            let base = middle / n * n;
            let window = |reach: i32| {
                let steps =
                    (-reach..=reach).flat_map(move |b| (-reach..=reach).map(move |a| [a, b]));
                steps.filter_map(move |d| grid.step(middle - base, d).map(|i| base + i))
            };
            let kind = rng.unit();
            let (open, close) = (kind < o.open, kind >= o.open && kind < o.open + o.close);
            // What is cleared and stays clear, and what is walled.
            let (mut clear, mut wall): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
            let targets = ring.map_or_else(|| vec![middle], |r| rings[r].1.clone());
            if open {
                clear.extend(targets.iter().filter(|&&i| {
                    let stays = marks.shut[i] || marks.closed[i];
                    marks.mark[i].is_some() && !stays && blocked(fill, i)
                }));
            } else if close {
                wall.extend(targets.iter().filter(|&&i| closes(fill, marks, i)));
            }
            if (open && clear.is_empty()) || (close && wall.is_empty()) {
                continue;
            }
            fill.mark();
            let near: Vec<usize> = window(reach + 6).collect();
            let old: Vec<bool> = near.iter().map(|&i| blocked(fill, i)).collect();
            let shut: Vec<usize> = (near.iter().copied())
                .filter(|&i| (marks.shut[i] || marks.closed[i]) && blocked(fill, i))
                .collect();
            let lift: Vec<usize> = match (open, close) {
                (true, _) => clear.clone(),
                (_, true) => Vec::new(),
                _ => window(reach).collect(),
            };
            let on = |&i: &usize| fill.on(i).iter().map(|&o| o as usize);
            let mut gone: Vec<usize> = lift.iter().flat_map(on).collect();
            gone.retain(|&o| o >= marks.first);
            gone.sort_unstable();
            gone.dedup();
            gone.into_iter().for_each(|o| fill.lift(o));
            // Told before anything grows: whether what is opened, or would be walled, changes any time.
            let bared = near
                .iter()
                .zip(&old)
                .filter(|&(&i, &old)| old != blocked(fill, i));
            let first_changed: Vec<usize> = bared.map(|(&i, _)| i).chain(wall.clone()).collect();
            let set = |crossing: &mut Crossing<'_>, cells: &[usize], closed: bool| {
                cells.iter().for_each(|&i| crossing.close(i, closed));
            };
            set(&mut crossing, &first_changed, close);
            let stirs = crossing.stirs(&seen, &first_changed);
            set(&mut crossing, &first_changed, !close);
            if !stirs {
                did.idle += 1;
                fill.undo();
                continue;
            }
            // What stood there but for the clear grows again.
            let (mut from, mut loose) = (Vec::new(), Vec::new());
            for (&i, &old) in near.iter().zip(&old) {
                let bare = !blocked(fill, i) && (old || lift.contains(&i)) && !clear.contains(&i);
                match marks.mark[i].filter(|_| bare) {
                    Some(PlanMark::Obstacle) => from.push(i),
                    Some(PlanMark::Loose) => loose.push(i),
                    _ => {}
                }
            }
            if close {
                from.clone_from(&wall);
                loose.extend(
                    window(reach).filter(|&i| {
                        !wall.contains(&i) && ring.is_none() && closes(fill, marks, i)
                    }),
                );
            }
            if !from.is_empty() || !loose.is_empty() {
                fill.grow(&from, &loose, (rng.next() >> 33) as u32);
            }
            let mut change = 0i64;
            for (&i, &old) in near.iter().zip(&old) {
                change += i64::from(blocked(fill, i)) - i64::from(old);
            }
            let changed: Vec<usize> = (near.iter().zip(&old))
                .filter(|&(&i, &old)| old != blocked(fill, i))
                .map(|(&i, _)| i)
                .collect();
            if shut.iter().any(|&i| !blocked(fill, i)) {
                did.refused += 1;
                fill.undo();
                continue;
            }
            changed
                .iter()
                .for_each(|&i| crossing.close(i, blocked(fill, i)));
            let back = |crossing: &mut Crossing<'_>| {
                let mut old = near.iter().zip(&old).filter(|(i, _)| changed.contains(i));
                old.by_ref().for_each(|(&i, &old)| crossing.close(i, old));
            };
            let stirs = crossing.stirs(&seen, &changed);
            if !stirs && o.check == 0.0 {
                did.idle += 1;
                back(&mut crossing);
                fill.undo();
                continue;
            }
            let (travels, light) = crossing.update(&seen, &changed);
            if o.check > 0.0 {
                let whole = crossing.flood();
                let sites = travels.sites.iter().zip(&whole.sites);
                assert!(sites.into_iter().all(|(a, b)| a.times == b.times), "sites");
                assert_eq!(travels.times, whole.times, "an update is the flood");
            }
            let new = self.judge(travels);
            did.judged += 1;
            did.light += u32::from(light);
            let pairs = seen
                .times
                .iter()
                .flatten()
                .zip(new.travels.times.iter().flatten());
            did.moved += pairs.clone().filter(|(a, b)| a != b).count() as f64;
            did.all += pairs.filter(|(a, _)| **a != NEVER).count() as f64;
            if !stirs {
                let same = |(a, b): (&Vec<u32>, &Vec<u32>)| {
                    let mut pairs = a.iter().zip(b).enumerate();
                    pairs.all(|(i, (a, b))| a == b || changed.contains(&i))
                };
                let times = seen.times.iter().zip(&new.travels.times);
                assert!(times.into_iter().all(same), "a change that stirs nothing");
            }
            let density = |more: i64| o.dense * 100.0 * (more as f64 / land).abs();
            let heat = o.heat * 0.05f64.powf(f64::from(k) / f64::from(moves));
            let worse = new.total + density(more + change) - now - density(more);
            // A move that changes nothing would only wear the look.
            let warm = heat > 0.0 && worse > 0.0 && rng.unit() < (-worse / heat).exp();
            let take = worse < -o.least || warm;
            if take && self.reaches(fill, &first, &new.travels) && holds(fill) {
                seen = new.travels;
                (now, more) = (new.total, more + change);
                did.taken += 1;
            } else {
                if take {
                    did.refused += 1;
                }
                back(&mut crossing);
                fill.undo();
            }
        }
        for (i, &was) in was.iter().enumerate() {
            did.closed += u32::from(!was && blocked(fill, i));
            did.opened += u32::from(was && !blocked(fill, i));
        }
        did.after = now;
        did
    }
}
