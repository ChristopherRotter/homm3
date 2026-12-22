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

use h3_content::Ruleset;
use h3_rmg::{
    LabCell, LabInput, LabPartition, LabSite, ObstaclePlan, PlanMark, RmgRuleset, StepState, Trace,
    ZoneGenerator, generate,
};

use crate::borders::Borders;
use crate::cases::{Case, mix, shared_out};
use crate::judge::Judged;
use crate::model::{Layout, Problem};
use crate::shape::Grid;
use crate::{Laid, Plan, Style, Variant, run};

/// Water's and rock's lands, as the cells hold them.
const WATER: u32 = 8;
const ROCK: u32 = 9;
/// +0x28 bit 22: an object's entrance; bit 25: no object's body.
const ENTRANCE: u32 = 1 << 22;
const FREE: u32 = 1 << 25;

/// How a map's obstacles are made.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    Plain,
    Original,
    After(u8),
    Plan,
}

impl Way {
    pub fn parse(text: &str) -> Option<Self> {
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
    borders: Borders,
    reseed: Option<(u8, u32)>,
    lanes: Option<u32>,
    ground: Ground,
}

impl Maker {
    fn new(case: &Case, plan: Plan, layout: Option<Layout>, style: Style) -> Self {
        let borders = mix(plan.salt << 48 | u64::from(case.seed));
        Self {
            layout,
            plan,
            borders: Borders::new(style, plan.borders, borders),
            reseed: None,
            lanes: None,
            ground: Ground::default(),
        }
    }
}

impl Trace for Maker {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(&mut self, input: LabInput<'_>, zones: &mut [ZoneGenerator]) {
        if let Some(layout) = &self.layout {
            let problem = Problem::new(&input, zones, self.plan.tuning);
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
        if step == 10 && self.lanes.is_some() {
            self.ground = Ground::new(&state);
        }
    }

    fn reseed(&mut self, step: u8) -> Option<u32> {
        self.reseed.filter(|r| r.0 == step).map(|r| r.1)
    }

    fn plan_obstacles(&mut self, plan: &mut ObstaclePlan<'_>) {
        if let Some(seed) = self.lanes {
            self.ground.replan(plan, seed);
        }
    }
}

/// What of a map's plan another one keeps: found at step 10's end.
#[derive(Default)]
struct Ground {
    side: i32,
    /// Per cell whether step 6 walls it: a zone's border no wide connection crosses, land of no zone.
    wall: Vec<bool>,
    /// Whether its mark stays: beside an object, a passage or water.
    held: Vec<bool>,
    zone: Vec<i32>,
}

impl Ground {
    fn new(state: &StepState<'_>) -> Self {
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

/// What the driver is asked for.
pub struct Ask {
    pub ways: Vec<Way>,
    pub draws: u64,
}

impl Ask {
    pub fn parse(ways: &str, draws: u64) -> Option<Self> {
        let ways = ways.split(',').map(Way::parse).collect::<Option<_>>()?;
        Some(Self { ways, draws })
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

fn row(head: &str, way: Way, k: u64, judged: Result<Judged, String>) {
    match judged {
        Ok(j) => {
            let aims: Vec<String> = j.aims.iter().map(|a| format!("{a:.2}")).collect();
            println!(
                "{head}\t{way:?}\t{k}\t{:.2}\t{}\t{:.0}",
                j.balance,
                aims.join("\t"),
                j.look
            );
        }
        Err(e) => println!("{head}\t{way:?}\t{k}\trefused: {e}"),
    }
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
        let make = |maker: &mut Maker| -> Result<Judged, String> {
            let map = generate(core, part, &case.settings(), case.seed, maker)
                .map_err(|e| e.to_string())?;
            Ok(judge.judge(case, &map))
        };
        for &way in &ask.ways {
            for k in 0..if way.once() { 1 } else { ask.draws } {
                let layout = layout.clone().filter(|_| way != Way::Original);
                let style = if way == Way::Original {
                    Style::default()
                } else {
                    variant.1
                };
                let mut maker = Maker::new(case, plan, layout, style);
                match way {
                    Way::Plain | Way::Original => {}
                    Way::After(step) => maker.reseed = Some((step, seed(case, step, k))),
                    Way::Plan => {
                        maker.lanes = Some(seed(case, 64, k));
                        maker.reseed = Some((10, seed(case, 10, k)));
                    }
                }
                row(&head, way, k, make(&mut maker));
            }
        }
    });
}
