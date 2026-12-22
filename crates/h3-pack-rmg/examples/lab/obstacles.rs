//! Increment 5's research: the obstacles of a finished layout drawn again, planned and searched for a
//! fairer map (`--obstacles WAYS --draws N`). A case's layout is the first variant's; per way and draw one
//! whole map is made and judged ([`crate::judge`]), a line each to the standard output as soon as it is
//! done, by tabs: the case, its template and settings, the way, the draw, the balance's total and its
//! seven objectives, the look, what the way did ([`Did`]).
//!
//! The ways:
//! - `plain`: the map as it is; `original` the original's own layout with it.
//! - `after:N`: every step after step `N` drawn again (2 all after the layout, 5 the lanes and what
//!   follows, 12 the fill, the roads and the rivers).
//! - `plan`: step 6's lanes drawn again round the objects as placed ([`replan`]), steps 11 to 15 after
//!   them.
//!
//! - `plain+tight`: as it is, but no way over the cells left to chance leads round a passage's guard
//!   ([`gaps::bypasses`]): what would is marked for obstacles before step 13; and what only chance leads
//!   to stays reached ([`gaps::lifelines`]).
//! - `plain+free`: as it is, but the plan's ways lead past the guards of piles and mines
//!   ([`gaps::detours`]): the shortest way round each is kept free.
//! - `plain+holes`: for each such guard the search [`gaps::holes`] settles which, set by `--gaps`.
//! - `plain+search`: a search over the finished obstacles ([`gaps`]), set by `--gaps name=value,…`.
//! - `plain+rd`: a reaction–diffusion field ([`turing`], `--rd`) settles the cells left to chance.
//! - `plain+maze`: such a field in place of the lanes: all but the zones' walls and what is by an object, a
//!   passage or water; joined as step 9 joins the lanes.
//!
//! After any other way they do the same. After the look a line has the guards' part:
//! the cells closed and kept free; the share in per cent of the starts' sites whose way is held by less of
//! a passage's guard than with every cell left to chance closed; the share held by less than on the
//! `plain` map, and by more; the sites no more reached.

use h3_content::Ruleset;
use h3_rmg::{
    Fairness, GeneratedMap, LabCell, LabInput, LabPartition, LabSite, NEVER, ObstacleFill,
    ObstaclePlan, PlanMark, RmgRuleset, StepState, Trace, TravelFrame, ZoneGenerator, generate,
};

use crate::borders::Borders;
use crate::canvas::Canvas;
use crate::cases::{Case, mix, shared_out};
use crate::gaps::{self, Did, Marks};
use crate::judge::Judged;
use crate::model::{Layout, Problem, Rng};
use crate::picture;
use crate::shape::Grid;
use crate::turing;
use crate::{Laid, Plan, Style, Variant, run};

/// Water's and rock's lands, as the cells hold them.
pub const WATER: u32 = 8;
pub const ROCK: u32 = 9;
/// +0x28 bit 22: an object's entrance; bit 25: no object's body.
const ENTRANCE: u32 = 1 << 22;
pub const FREE: u32 = 1 << 25;

/// How a map's obstacles are made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Plain,
    Original,
    After(u8),
    Plan,
}

/// What is done to a plan before step 13.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mend {
    tight: bool,
    free: bool,
    holes: bool,
    rd: bool,
    maze: bool,
    search: bool,
}

impl Mend {
    fn name(self) -> String {
        let parts = [
            (self.tight, "+tight"),
            (self.free, "+free"),
            (self.holes, "+holes"),
            (self.rd, "+rd"),
            (self.maze, "+maze"),
            (self.search, "+search"),
        ];
        parts.iter().filter(|p| p.0).map(|p| p.1).collect()
    }
}

impl Way {
    /// A way and what is done to its plan (`+tight`).
    fn both(text: &str) -> Option<(Self, Mend)> {
        let mut parts = text.split('+');
        let way = Self::parse(parts.next()?)?;
        let mut mend = Mend::default();
        for part in parts {
            *match part {
                "tight" => &mut mend.tight,
                "free" => &mut mend.free,
                "holes" => &mut mend.holes,
                "rd" => &mut mend.rd,
                "maze" => &mut mend.maze,
                "search" => &mut mend.search,
                _ => return None,
            } = true;
        }
        Some((way, mend))
    }

    fn parse(text: &str) -> Option<Self> {
        let (name, value) = text.split_once(':').unwrap_or((text, "0"));
        let value: u8 = value.parse().ok()?;
        Some(match name {
            "plain" => Self::Plain,
            "original" => Self::Original,
            "after" => Self::After(value),
            "plan" => Self::Plan,
            _ => return None,
        })
    }

    /// Whether it has one map a case.
    const fn once(self) -> bool {
        matches!(self, Self::Plain | Self::Original)
    }
}

/// The seed of a case's draw `k` of the steps after `step`: the objects' worker draws by the same.
fn seed(case: &Case, step: u8, k: u64) -> u32 {
    (mix(u64::from(case.seed) ^ u64::from(step) << 40 ^ k << 48) & 0x7FFF_FFFF) as u32
}

/// The trace that puts the layout in place and redraws the obstacles.
struct Maker {
    layout: Option<Layout>,
    plan: Plan,
    /// The share of sea the map is meant to have ([`crate::target`]): one meant dry gets there by its
    /// zones' sizes, which its layout is written with.
    sea: Option<f64>,
    borders: Borders,
    reseed: Option<(u8, u32)>,
    lanes: Option<u32>,
    ground: Ground,
    search: Option<Gaps>,
    /// The cells to close and to keep free before step 13.
    closed: Vec<usize>,
    freed: Vec<usize>,
    /// The pattern's fields by level, its numbers, whether it replaces the lanes, and per zone byte the
    /// share of its cells that become obstacles.
    pattern: Option<Pattern>,
    settled: Option<Did>,
    marks: Marks,
}

/// A reaction–diffusion field for the plan.
#[derive(Clone)]
struct Pattern {
    fields: Vec<Vec<f64>>,
    options: turing::Options,
    maze: bool,
    /// Per cell whether step 13 left it blocked on the map as it is.
    filled: Vec<bool>,
}

/// What a search over the gaps is given and what it leaves.
struct Gaps {
    frame: TravelFrame,
    passages: TravelFrame,
    options: gaps::Options,
    seed: u64,
    did: Did,
}

impl Maker {
    fn new(case: &Case, plan: Plan, layout: Option<Layout>, style: Style) -> Self {
        let borders = mix(plan.salt << 48 | u64::from(case.seed));
        Self {
            layout,
            plan,
            sea: crate::target(case, &plan.tuning),
            borders: Borders::new(style, plan.borders, borders),
            reseed: None,
            lanes: None,
            ground: Ground::default(),
            search: None,
            closed: Vec::new(),
            freed: Vec::new(),
            pattern: None,
            settled: None,
            marks: Marks::default(),
        }
    }

    /// Another for the same map, without a search.
    fn again(&self, plan: &impl Fn(Option<Layout>) -> Self) -> Self {
        Self {
            reseed: self.reseed,
            lanes: self.lanes,
            pattern: self.pattern.clone(),
            ..plan(self.layout.clone())
        }
    }
}

impl Trace for Maker {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(&mut self, input: LabInput<'_>, zones: &mut [ZoneGenerator]) {
        if let Some(layout) = &self.layout {
            let mut problem = Problem::new(&input, zones, self.plan.tuning);
            problem.sea = self.sea;
            layout.write(&problem, zones);
        }
    }

    fn redraws(&self) -> bool {
        true
    }

    fn sites(&mut self, input: LabPartition<'_>, sites: &[LabSite]) -> Vec<i64> {
        self.borders.sites(&input, sites)
    }

    fn bend(&mut self, zones: (usize, Option<usize>), ends: [[i32; 2]; 2]) -> i32 {
        self.borders.bend(zones, ends)
    }

    fn redraw(&mut self, input: LabPartition<'_>, cells: &mut [LabCell]) {
        self.borders.redraw(&input, cells);
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 10 {
            self.ground = Ground::new(&state);
            self.marks.first = state.objects.len();
        }
    }

    fn reseed(&mut self, step: u8) -> Option<u32> {
        self.reseed.filter(|r| r.0 == step).map(|r| r.1)
    }

    fn plan_obstacles(&mut self, plan: &mut ObstaclePlan<'_>) {
        if let Some(seed) = self.lanes {
            self.ground.replan(plan, seed);
        }
        if let Some(pattern) = &self.pattern {
            self.ground.pattern(plan, pattern);
        }
        for &i in &self.closed {
            plan.set(i, PlanMark::Obstacle);
        }
        for &i in &self.freed {
            plan.set(i, PlanMark::Kept);
        }
        self.marks = self.ground.marks(plan, &self.closed, self.marks.first);
    }

    fn refines(&self) -> bool {
        self.search.is_some()
    }

    fn refine_obstacles(&mut self, step: u8, fill: &mut ObstacleFill<'_>) {
        if let (14, Some(gaps)) = (step, &mut self.search) {
            let search = gaps::Search {
                frame: &gaps.frame,
                passages: &gaps.passages,
                marks: &self.marks,
                fairness: &Fairness::default(),
                options: gaps.options,
            };
            gaps.did = search.run(fill, &mut Rng(gaps.seed));
        }
    }
}

/// Per start and site when an army beats the passages' guards on the way there, with every cell left to chance
/// closed and as it is.
fn guarded(map: &GeneratedMap, marks: &Marks) -> [Vec<Vec<u32>>; 2] {
    let pace = gaps::guarded_pace();
    let frame = TravelFrame::new(map, &pace).passages(map);
    let shut = gaps::loose(&map.cells, marks, true);
    [&shut, &map.cells].map(|cells| {
        let travels = frame.flood(cells, &map.objects, &pace);
        travels.sites.into_iter().map(|s| s.times).collect()
    })
}

/// The guards' part of a line.
type Guards = [f64; 6];

/// The guards' part of `map` against the plain map's `plain`, none where the sites are others.
fn guards(plain: Option<&Vec<Vec<u32>>>, map: &GeneratedMap, maker: &Maker) -> Guards {
    let [meant, is] = guarded(map, &maker.marks);
    let share = |a: &[Vec<u32>], b: &[Vec<u32>], of: &dyn Fn(u32, u32) -> bool| {
        let pairs = || a.iter().flatten().zip(b.iter().flatten());
        let hit = pairs().filter(|&(&a, &b)| of(a, b)).count();
        100.0 * hit as f64 / pairs().count().max(1) as f64
    };
    let [closed, freed] = [&maker.closed, &maker.freed].map(|c| c.len() as f64);
    let leaky = share(&meant, &is, &|a, b| b < a);
    let Some(plain) = plain else {
        return [closed, freed, leaky, 0.0, 0.0, 0.0];
    };
    let lost = (plain.iter().flatten().zip(is.iter().flatten()))
        .filter(|&(&a, &b)| a != NEVER && b == NEVER)
        .count();
    [
        closed,
        freed,
        leaky,
        share(plain, &is, &|a, b| b < a),
        share(plain, &is, &|a, b| b > a),
        lost as f64,
    ]
}

/// What of a map's plan another one keeps: found at step 10's end.
#[derive(Default)]
pub struct Ground {
    side: i32,
    /// Per cell whether step 6 walls it: a zone's border no wide connection crosses, land of no zone.
    wall: Vec<bool>,
    /// Whether its mark stays: beside an object, a passage or water.
    held: Vec<bool>,
    zone: Vec<i32>,
    sea: Vec<bool>,
}

impl Ground {
    /// The plan as it stands for a search, `closed` what [`tight`] closed in it, `first` the objects
    /// placed so far.
    pub fn marks(&self, plan: &ObstaclePlan<'_>, closed: &[usize], first: usize) -> Marks {
        let mark: Vec<Option<PlanMark>> = (0..self.wall.len()).map(|i| plan.mark(i)).collect();
        let shut = |i: usize| {
            let shuts = self.wall[i] || self.held[i];
            shuts && !self.sea[i] && mark[i] == Some(PlanMark::Obstacle)
        };
        let mut marks = Marks {
            side: self.side,
            shut: (0..mark.len()).map(shut).collect(),
            held: self.held.clone(),
            closed: vec![false; mark.len()],
            mark,
            first,
        };
        for &i in closed {
            marks.closed[i] = true;
        }
        marks
    }

    pub fn new(state: &StepState<'_>) -> Self {
        let (side, _, levels) = state.cells.size();
        let grid = Grid(side);
        let n = (side * side) as usize;
        let all = state.cells.cells();
        let zone: Vec<i32> = all.iter().map(|c| i32::from(c.zone_byte() as i8)).collect();
        let sea = |i: usize| all[i].land() == WATER;
        // By zone generator its zone, by zone its connections: far end and wide, in order.
        let of = |g: i32| state.zones.get(g as usize).map(|g| g.zone);
        let first = |a: usize, b: usize| {
            state.template.connections.iter().find_map(|c| {
                let [p, q] = c.zones;
                ((p == a && q == b) || (p == b && q == a)).then_some(c.row.wide)
            })
        };
        let mut wall = vec![false; all.len()];
        let mut held = vec![false; all.len()];
        for z in 0..levels {
            let base = z as usize * n;
            for i in 0..n {
                let at = base + i;
                let own = zone[at];
                if sea(at) || all[at].land() == ROCK {
                    continue;
                }
                let mut ring = grid.ring(i).into_iter().flatten().map(|k| base + k);
                wall[at] = own < 0
                    || ring.any(|k| match zone[k] {
                        ..0 => sea(k),
                        other if other == own => false,
                        other => match (of(own), of(other)) {
                            (Some(a), Some(b)) => first(a, b).is_none_or(|wide| !wide || z == 1),
                            _ => false,
                        },
                    });
            }
            let mut hold = |i: usize, reach: i32| {
                for (dx, dy) in (-reach..=reach).flat_map(|b| (-reach..=reach).map(move |a| (a, b)))
                {
                    if let Some(k) = grid.step(i, [dx, dy]) {
                        held[base + k] = true;
                    }
                }
            };
            for i in 0..n {
                let c = &all[base + i];
                let object = c.tile_data & ENTRANCE != 0 || c.tile_data & FREE == 0;
                if object || sea(base + i) {
                    hold(i, 2);
                }
            }
            let ends = state.connected.map_or(&[][..], |c| &c.passages);
            for (g, ends) in state.zones.iter().zip(ends) {
                for &[x, y] in ends.iter().filter(|_| g.position[2] == z) {
                    if let Some(i) = grid.at(x, y) {
                        hold(i, 2);
                    }
                }
            }
        }
        Self {
            side,
            wall,
            held,
            sea: all.iter().map(|c| c.land() == WATER).collect(),
            zone,
        }
    }

    /// Other lanes from `seed` round the objects: the zones' walls and what is held stay, the rest is
    /// step 6's again, joined as step 9 joins it.
    fn replan(&self, plan: &mut ObstaclePlan<'_>, seed: u32) {
        let lanes = plan.lanes(seed);
        let n = (self.side * self.side) as usize;
        let mut marks: Vec<Option<PlanMark>> = (0..lanes.len())
            .map(|i| {
                let old = plan.mark(i)?;
                Some(match lanes[i].filter(|_| !self.held[i]) {
                    None => old,
                    Some(_) if self.wall[i] => PlanMark::Obstacle,
                    Some(PlanMark::Kept) if self.by_wall(i) => PlanMark::Loose,
                    Some(new) => new,
                })
            })
            .collect();
        for z in 0..lanes.len() / n {
            self.join(plan, z * n, &mut marks);
        }
        for (i, mark) in marks.into_iter().enumerate() {
            if let Some(mark) = mark {
                plan.set(i, mark);
            }
        }
    }

    /// The field's hills for obstacles, zone by zone as many cells as step 13 filled there, the rest kept
    /// free: of the cells left to chance, or, a maze, of all but the walls and what is held.
    fn pattern(&self, plan: &mut ObstaclePlan<'_>, p: &Pattern) {
        let n = (self.side * self.side) as usize;
        let mut marks: Vec<Option<PlanMark>> = (0..self.wall.len()).map(|i| plan.mark(i)).collect();
        let land = |i: usize| plan.cells().cells()[i].land() < WATER;
        for z in 0..marks.len() / n {
            for zone in 0..256 {
                let mine = |i: &usize| {
                    let open = marks[*i] == Some(PlanMark::Loose);
                    let lanes = p.maze && marks[*i].is_some() && !self.held[*i] && !self.wall[*i];
                    self.zone[*i] == zone && land(*i) && (open || lanes)
                };
                let mut cells: Vec<usize> = (z * n..(z + 1) * n).filter(mine).collect();
                let filled = cells.iter().filter(|&&i| p.filled[i]).count() as f64;
                let height = |i: usize| p.fields[z][i - z * n];
                cells.sort_by(|&a, &b| height(b).total_cmp(&height(a)).then(a.cmp(&b)));
                let hills = (filled * p.options.amount) as usize;
                let soft = (cells.len() as f64 * p.options.soft) as usize;
                for (k, i) in cells.into_iter().enumerate() {
                    marks[i] = Some(match k {
                        k if k + soft / 2 < hills => PlanMark::Obstacle,
                        k if k < hills + soft / 2 => PlanMark::Loose,
                        _ => PlanMark::Kept,
                    });
                }
            }
            if p.maze {
                self.join(plan, z * n, &mut marks);
            }
        }
        for (i, mark) in marks.into_iter().enumerate() {
            if let Some(mark) = mark {
                plan.set(i, mark);
            }
        }
    }

    fn by_wall(&self, i: usize) -> bool {
        let n = (self.side * self.side) as usize;
        let base = i / n * n;
        let ring = Grid(self.side).ring(i - base);
        ring.into_iter().flatten().any(|k| self.wall[base + k])
    }

    /// Each zone's kept cells and entrances joined through its other cells: the way through the fewest
    /// opened, the cells beside it left to the fill.
    fn join(&self, plan: &ObstaclePlan<'_>, base: usize, marks: &mut [Option<PlanMark>]) {
        let grid = Grid(self.side);
        let n = (self.side * self.side) as usize;
        let cells = plan.cells().cells();
        let entrance = |i: usize| cells[base + i].tile_data & ENTRANCE != 0;
        // What a step onto a cell opens; none where nothing leads.
        let price = |marks: &[Option<PlanMark>], i: usize| match marks[base + i] {
            Some(PlanMark::Kept) => Some(0),
            Some(PlanMark::Loose) => Some(1),
            Some(PlanMark::Obstacle) if self.held[base + i] || self.wall[base + i] => None,
            Some(PlanMark::Obstacle) => Some(1),
            None => entrance(i).then_some(0),
        };
        let (mut cost, mut from) = (vec![u32::MAX; n], vec![usize::MAX; n]);
        let mut done = vec![false; self.zone.len().min(256)];
        for start in 0..n {
            let zone = self.zone[base + start];
            let sea = cells[base + start].land() == WATER;
            if zone < 0 || sea || done[zone as usize] || price(marks, start) != Some(0) {
                continue;
            }
            done[zone as usize] = true;
            cost[start] = 0;
            let mut queue = std::collections::VecDeque::from([start]);
            while let Some(i) = queue.pop_front() {
                if cost[i] > 0 && price(marks, i) == Some(0) {
                    let mut k = i;
                    while cost[k] > 0 {
                        cost[k] = 0;
                        if marks[base + k].is_some() {
                            marks[base + k] = Some(PlanMark::Kept);
                        }
                        for r in grid.ring(k).into_iter().flatten().map(|r| base + r) {
                            let free = !self.held[r] && !self.wall[r] && self.zone[r] == zone;
                            if free && marks[r] == Some(PlanMark::Obstacle) {
                                marks[r] = Some(PlanMark::Loose);
                            }
                        }
                        queue.push_front(k);
                        k = from[k];
                    }
                }
                for k in grid.ring(i).into_iter().flatten() {
                    if self.zone[base + k] != zone || cells[base + k].land() == WATER {
                        continue;
                    }
                    let Some(step) = price(marks, k) else {
                        continue;
                    };
                    let next = cost[i] + step;
                    if next < cost[k] {
                        cost[k] = next;
                        from[k] = i;
                        if step == 0 {
                            queue.push_front(k);
                        } else {
                            queue.push_back(k);
                        }
                    }
                }
            }
        }
    }
}

/// The cells to close and to keep free so that no way over the cells left to chance leads round a guard
/// of a passage, and nothing is cut off: read off `map`, finished with the plan `marks`.
pub fn tight(map: &GeneratedMap, marks: &Marks) -> [Vec<usize>; 2] {
    let frame = TravelFrame::new(map, &gaps::guarded_pace()).passages(map);
    let mut closed = gaps::bypasses(map, &frame, marks);
    let freed = gaps::lifelines(map, &frame, marks);
    closed.retain(|i| !freed.contains(i));
    [closed, freed]
}

/// What the driver is asked for.
pub struct Ask {
    pub ways: Vec<(Way, Mend)>,
    pub draws: u64,
    pub gaps: gaps::Options,
    pub rd: turing::Options,
    /// Where the ways' first maps go as pictures, a sheet per case.
    pub pictures: Option<String>,
}

impl Ask {
    pub fn parse(ways: &str, draws: u64, tuned: &str, field: &str) -> Option<Self> {
        let ways = ways.split(',').map(Way::both).collect::<Option<_>>()?;
        let mut gaps = gaps::Options::default();
        for pair in tuned.split(',').filter(|p| !p.is_empty()) {
            let (name, value) = pair.split_once('=')?;
            gaps.set(name, value.parse().ok()?)?;
        }
        let mut rd = turing::Options::default();
        for pair in field.split(',').filter(|p| !p.is_empty()) {
            let (name, value) = pair.split_once('=')?;
            rd.set(name, value.parse().ok()?)?;
        }
        Some(Self {
            ways,
            draws,
            gaps,
            rd,
            pictures: None,
        })
    }
}

/// The layout the variant finds for the case, as the lab's own run finds it.
fn layout(
    (core, part): (&Ruleset, &RmgRuleset),
    case: &Case,
    variant: (Variant, Style),
    plan: Plan,
) -> Result<Option<Layout>, String> {
    if variant.0 == Variant::Original {
        return Ok(None);
    }
    let laid = Laid::default();
    let plan = Plan {
        whole: false,
        tries: 1,
        ..plan
    };
    run(core, part, case, variant, plan, None, &laid)?;
    let layout = laid.borrow().values().next().map(|l| l.0.clone());
    layout.map(Some).ok_or("no layout".to_owned())
}

type Made = (Judged, Guards, Option<Did>);

fn row(head: &str, way: &str, k: u64, made: Result<Made, String>) {
    match made {
        Ok((j, guards, did)) => {
            let aims: Vec<String> = j.aims.iter().map(|a| format!("{a:.2}")).collect();
            let did = did.map_or("-".to_owned(), |d| {
                format!(
                    "{:.2} {:.2} {} {} {} {} {} {} {:.1} {}",
                    d.before,
                    d.after,
                    d.taken,
                    d.refused,
                    d.closed,
                    d.opened,
                    d.judged,
                    d.idle,
                    100.0 * d.moved / d.all.max(1.0),
                    d.light
                )
            });
            let guards = guards.map(|g| format!("{g:.1}")).join("\t");
            println!(
                "{head}\t{way}\t{k}\t{:.2}\t{}\t{:.0}\t{guards}\t{did}",
                j.balance,
                aims.join("\t"),
                j.look
            );
        }
        Err(e) => println!("{head}\t{way}\t{k}\trefused: {e}"),
    }
}

/// The map's picture; where obstacles stand or are gone against `plain`, framed.
fn drawing(plain: &GeneratedMap, map: &GeneratedMap, framed: bool) -> picture::Picture {
    const FRAME: u8 = 30;
    let canvas = Canvas::generated(map);
    let scale = [14, 9, 7, 5][(canvas.side as usize / 36 - 1).min(3)];
    let mut drawn = picture::draw(&canvas, scale);
    let side = canvas.side as usize;
    let [a, b] = [plain, map].map(|m| m.cells.cells());
    let moved = |i: &usize| (a[*i].tile_data ^ b[*i].tile_data) & FREE != 0;
    for i in (0..a.len()).filter(moved).filter(|_| framed) {
        let (z, y, x) = (i / (side * side), i / side % side, i % side);
        let left = z * (side * scale + 6) + x * scale;
        for (v, u) in (0..scale).flat_map(|v| (0..scale).map(move |u| (v, u))) {
            if [u, v].iter().any(|&e| e == 0 || e == scale - 1) {
                drawn.pixels[(y * scale + v) * drawn.width + left + u] = FRAME;
            }
        }
    }
    drawn
}

/// Every way's maps of every case, a line each.
pub fn report(
    (core, part): (&Ruleset, &RmgRuleset),
    taken: &[(usize, Case)],
    variant: (Variant, Style),
    plan: Plan,
    ask: &Ask,
) {
    let judge = plan.judge.expect("--judge");
    shared_out(taken, |(number, case)| {
        let head = format!(
            "{number}\t{}\t{},{},{}",
            case.template, case.size, case.levels, case.water
        );
        let layout = match layout((core, part), case, variant, plan) {
            Ok(layout) => layout,
            Err(e) => {
                println!("{head}\tlayout\t0\trefused: {e}");
                return;
            }
        };
        let make = |maker: &mut Maker| {
            generate(core, part, &case.settings(), case.seed, maker).map_err(|e| e.to_string())
        };
        let mut first = Maker::new(case, plan, layout.clone(), variant.1);
        let plain = match make(&mut first) {
            Ok(map) => map,
            Err(e) => {
                println!("{head}\tPlain\t0\trefused: {e}");
                return;
            }
        };
        let [_, held] = guarded(&plain, &first.marks);
        let mut drawn: Vec<picture::Picture> = Vec::new();
        for &(way, mend) in &ask.ways {
            for k in 0..if way.once() { 1 } else { ask.draws } {
                let layout = layout.clone().filter(|_| way != Way::Original);
                let style = if way == Way::Original {
                    Style::default()
                } else {
                    variant.1
                };
                let draw = mix(u64::from(case.seed) << 8 | k);
                let mut maker = Maker::new(case, plan, layout, style);
                match way {
                    Way::Plain | Way::Original => {}
                    Way::After(step) => maker.reseed = Some((step, seed(case, step, k))),
                    Way::Plan => {
                        maker.lanes = Some(seed(case, 64, k));
                        maker.reseed = Some((10, seed(case, 10, k)));
                    }
                }
                // The original's own map, and one drawn before the objects, has other sites.
                let same = !matches!(way, Way::Original | Way::After(..10));
                if mend.rd || mend.maze {
                    let free = |c: &h3_rmg::Cell| c.tile_data & FREE == 0;
                    let side = first.ground.side as usize;
                    let mut rng = Rng(draw ^ 1 << 50);
                    let levels = plain.cells.cells().len() / (side * side);
                    maker.pattern = Some(Pattern {
                        fields: (0..levels)
                            .map(|_| turing::field(side, &ask.rd, &mut rng))
                            .collect(),
                        options: ask.rd,
                        maze: mend.maze,
                        filled: plain.cells.cells().iter().map(free).collect(),
                    });
                }
                if mend.tight || mend.free || mend.holes || mend.search {
                    // The guards are read off the map it would be.
                    let mut open = maker.again(&|layout| Maker::new(case, plan, layout, style));
                    if let Ok(map) = make(&mut open) {
                        let frame = TravelFrame::new(&map, &gaps::guarded_pace());
                        if mend.search {
                            maker.search = Some(Gaps {
                                frame: TravelFrame::new(&map, &Fairness::default().pace),
                                passages: frame.clone().passages(&map),
                                options: ask.gaps,
                                seed: draw,
                                did: Did::default(),
                            });
                        }
                        if mend.free {
                            maker.freed = gaps::detours(&map, &frame, &open.marks);
                        }
                        if mend.tight {
                            let [closed, freed] = tight(&map, &open.marks);
                            maker.freed.extend(freed);
                            maker.closed = closed;
                            maker.closed.retain(|i| !maker.freed.contains(i));
                        }
                        if mend.holes {
                            let settled = gaps::holes(
                                &map,
                                &open.marks,
                                &maker.closed,
                                &Fairness::default(),
                                &ask.gaps,
                                &mut Rng(draw),
                            );
                            maker.closed = settled.closed;
                            maker.freed = settled.freed;
                            maker.settled = Some(settled.did);
                        }
                    }
                }
                let made = make(&mut maker).map(|map| {
                    if k == 0 && ask.pictures.is_some() {
                        drawn.push(drawing(&plain, &map, way != Way::Original));
                    }
                    let guards = guards(same.then_some(&held), &map, &maker);
                    let did = maker.search.as_ref().map(|s| s.did).or(maker.settled);
                    (judge.judge(case, &map), guards, did)
                });
                let name = format!("{way:?}{}", mend.name());
                row(&head, &name, k, made);
            }
        }
        if let Some(dir) = &ask.pictures {
            let path = format!("{dir}/{number}.png");
            let sheet = picture::sheet(&drawn, drawn.len().max(1));
            sheet.save(&path).expect("written");
        }
    });
}
