//! What is done to a map before the look measures it: nothing, another layout (E30's lab), another
//! obstacle plan that the original's own steps 11 to 15 finish, or a change of the finished map. Each
//! has a strength; the damages are graded by it.

use std::collections::{BTreeMap, VecDeque};

use h3_content::Ruleset;
use h3_rmg::{
    Generator, LabInput, LabProbe, Objectives, ObstaclePlan, PlanMark, RmgRuleset, Settings,
    StepState, Trace, ZoneGenerator, generate,
};

use crate::canvas::{Canvas, Cover, Kind, ROCK, WATER};
use crate::cases::{Case, mix};
use crate::hybrid::{self, Rule};
use crate::model::Rng;
use crate::shape::{Grid, distances};

/// How a map is made.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Way {
    /// The original's generator.
    Original,
    /// The lab's `hybrid` layout; the strength its size factor, the sea no objective.
    Hybrid,
    /// The original's layout, step 2's size words times the strength.
    Size,
    // Another obstacle plan over a share of the land.
    /// Single cells at random, as dense.
    Noise,
    /// Discs, as dense.
    Blobs,
    /// The reaction and diffusion of `E30-design.md` §5, as dense.
    Labyrinth,
    /// The plan itself smoothed, as dense.
    Smooth,
    /// Without obstacles.
    Hole,
    /// Nothing but obstacles, the ways between the objects left.
    Solid,
    /// The free cells beside an obstacle's made obstacles at this rate.
    Thick,
    // The finished map changed.
    /// This share of the obstacles taken away.
    Thin,
    /// This share of the obstacles moved to anywhere on their terrain.
    Shuffle,
    /// This share of the obstacles drawn as their terrain's commonest.
    OneKind,
    /// This share of the obstacles' pictures exchanged among those as large on their terrain.
    MixKinds,
    /// This share of the objects moved to anywhere free.
    Scatter,
    /// This share of the roads taken away, in pieces.
    Roads,
    /// The zones' and terrains' borders smoothed over this many cells.
    Straight,
    /// The cells beside a border given to the zone across at this rate.
    Rough,
    // Last: a way's draws hang on its place here.
    /// The lab's `hybrid` with the sea an objective (T2a); the strength the factor its search starts
    /// from, under 1 also the greatest.
    Sea,
    /// The same with two kinds of maps with normal water; the strength the chance of a sea.
    Kinds,
    /// The same with the maps meant dry kept from any water point.
    Bare,
    /// The custom generator as it is played (`sod:default`); the strength means nothing.
    Custom,
}

pub const WAYS: [(&str, Way); 22] = [
    ("original", Way::Original),
    ("hybrid", Way::Hybrid),
    ("size", Way::Size),
    ("noise", Way::Noise),
    ("blobs", Way::Blobs),
    ("labyrinth", Way::Labyrinth),
    ("smooth", Way::Smooth),
    ("hole", Way::Hole),
    ("solid", Way::Solid),
    ("thick", Way::Thick),
    ("thin", Way::Thin),
    ("shuffle", Way::Shuffle),
    ("one_kind", Way::OneKind),
    ("mix_kinds", Way::MixKinds),
    ("scatter", Way::Scatter),
    ("roads", Way::Roads),
    ("straight", Way::Straight),
    ("rough", Way::Rough),
    ("sea", Way::Sea),
    ("kinds", Way::Kinds),
    ("bare", Way::Bare),
    ("custom", Way::Custom),
];

/// A way and its strength.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub struct Treatment {
    pub way: Way,
    pub strength: f64,
}

impl Treatment {
    pub const ORIGINAL: Self = Self {
        way: Way::Original,
        strength: 1.0,
    };

    /// `name:strength`, or `name` alone at 1.
    pub fn parse(text: &str) -> Option<Self> {
        let (name, strength) = text.split_once(':').unwrap_or((text, "1"));
        let way = WAYS.iter().find(|w| w.0 == name)?.1;
        let strength = strength.parse().ok()?;
        Some(Self { way, strength })
    }

    pub fn name(&self) -> String {
        let name = WAYS.iter().find(|w| w.1 == self.way).expect("listed").0;
        match self.way {
            Way::Original | Way::Custom => name.to_owned(),
            _ => format!("{name}:{}", self.strength),
        }
    }

    /// Whether it changes the original's finished map.
    pub const fn changes(&self) -> bool {
        matches!(
            self.way,
            Way::Original
                | Way::Thin
                | Way::Shuffle
                | Way::OneKind
                | Way::MixKinds
                | Way::Scatter
                | Way::Roads
                | Way::Straight
                | Way::Rough
        )
    }

    fn seed(&self, case: &Case) -> u64 {
        mix(u64::from(case.seed) << 8 | self.way as u64)
    }

    /// The case's `original` changed; its draws hang on the case alone.
    pub fn changed(&self, mut original: Canvas, case: &Case) -> Canvas {
        change(&mut original, self, &mut Rng(self.seed(case) ^ 1));
        original
    }

    /// The case's map made this way, before what [`Treatment::changed`] does.
    pub fn make(&self, core: &Ruleset, part: &RmgRuleset, case: &Case) -> Option<Canvas> {
        let layout = match self.way {
            Way::Hybrid => Some(hybrid::best(core, part, case, Rule::Fixed(self.strength))?),
            Way::Sea => Some(hybrid::best(core, part, case, Rule::Sea(self.strength))?),
            Way::Kinds => Some(hybrid::best(core, part, case, Rule::Kinds(self.strength))?),
            Way::Bare => Some(hybrid::best(core, part, case, Rule::Bare(self.strength))?),
            _ => None,
        };
        let (layout, factor) = layout.unzip();
        let mut maker = Maker {
            treatment: *self,
            layout,
            rng: Rng(self.seed(case)),
        };
        let mut settings = case.settings();
        if self.way == Way::Custom {
            // One attempt, whatever it looks like: what the limit is there to judge.
            settings.generator = Generator::Objective(Objectives {
                attempts: 1,
                redraws: 0,
                recounts: 0,
                look: None,
                ..preset(core, &settings)
            });
        }
        let map = generate(core, part, &settings, case.seed, &mut maker).ok()?;
        Some(Canvas {
            factor,
            ..Canvas::generated(&map)
        })
    }
}

/// The default preset for a map's settings by the rules of `core`.
pub fn preset(core: &Ruleset, settings: &Settings) -> Objectives {
    let presets = h3_pack_rmg::presets(&h3_pack_rmg::ORIGINAL_PRESETS).expect("the packs' own");
    let default = presets
        .iter()
        .find(|p| p.key == h3_pack_rmg::DEFAULT_PRESET);
    default.expect("the default preset").objectives(
        core.quirks(),
        settings.size,
        settings.two_levels,
    )
}

/// The trace that puts a layout or an obstacle plan in the original's place.
struct Maker {
    treatment: Treatment,
    layout: Option<Vec<([i32; 3], i32)>>,
    rng: Rng,
}

impl Trace for Maker {
    fn draw(&mut self, _site: u32, _value: u32) {}
    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}

    fn lay_out(
        &mut self,
        _input: LabInput<'_>,
        zones: &mut [ZoneGenerator],
        _probe: &mut LabProbe<'_>,
    ) {
        if self.treatment.way == Way::Size {
            for g in zones.iter_mut() {
                g.size = (f64::from(g.size) * self.treatment.strength).round() as i32;
            }
        }
        for (g, (position, size)) in zones.iter_mut().zip(self.layout.iter().flatten()) {
            (g.position, g.size) = (*position, *size);
        }
    }

    fn plan_obstacles(&mut self, plan: &mut ObstaclePlan<'_>) {
        let way = self.treatment.way;
        if !matches!(
            way,
            Way::Noise
                | Way::Blobs
                | Way::Labyrinth
                | Way::Smooth
                | Way::Hole
                | Way::Solid
                | Way::Thick
        ) {
            return;
        }
        let (side, _, levels) = plan.cells().size();
        for z in 0..levels {
            replan(plan, side, z, self.treatment, &mut self.rng);
        }
    }
}

/// Another obstacle plan for level `z`, the objects' entrances left free and joined.
fn replan(plan: &mut ObstaclePlan<'_>, side: i32, z: i32, t: Treatment, rng: &mut Rng) {
    let grid = Grid(side);
    let n = (side * side) as usize;
    let first = z as usize * n;
    let land = |i: usize| {
        let c = plan.cells().cells()[first + i];
        c.land() != u32::from(WATER) && c.land() != u32::from(ROCK)
    };
    let mark: Vec<Option<PlanMark>> = (0..n)
        .map(|i| plan.mark(first + i).filter(|_| land(i)))
        .collect();
    let old: Vec<bool> = mark
        .iter()
        .map(|m| *m == Some(PlanMark::Obstacle))
        .collect();
    let entrance: Vec<bool> = (0..n)
        .map(|i| plan.cells().cells()[first + i].tile_data >> 22 & 1 != 0)
        .collect();
    let region = match t.way {
        Way::Thick => vec![true; n],
        _ => region(grid, &|i| mark[i].is_some(), t.strength, rng),
    };
    let inside: Vec<usize> = (0..n).filter(|&i| region[i] && mark[i].is_some()).collect();
    if inside.is_empty() {
        return;
    }
    let loose = |i: usize| mark[i] == Some(PlanMark::Loose);
    // The land step 13 will cover, about.
    let covered = |walls: usize, loose: usize| walls + (LOOSE_COVERED * loose as f64) as usize;
    let most = covered(
        inside.iter().filter(|&&i| old[i]).count(),
        inside.iter().filter(|&&i| loose(i)).count(),
    );
    // A field whose greatest values are the walls: as many as the plan has there.
    let field: Vec<f64> = match t.way {
        Way::Noise => (0..n).map(|_| rng.unit()).collect(),
        Way::Blobs => discs(grid, most as f64 / inside.len() as f64, rng),
        Way::Labyrinth => labyrinth(side as usize, rng),
        Way::Smooth => {
            let value = |i: &usize| match mark[*i] {
                Some(PlanMark::Obstacle) => 1.0,
                Some(PlanMark::Loose) => 0.4,
                _ => 0.0,
            };
            let values: Vec<f64> = (0..n).map(|i| value(&i)).collect();
            smoothed(grid, &values, 2)
        }
        Way::Hole => vec![0.0; n],
        Way::Solid => vec![1.0; n],
        _ => (0..n)
            .map(|i| {
                let near = beside_wall(grid, &old, i);
                f64::from(u8::from(old[i] || (near && rng.unit() < t.strength)))
            })
            .collect(),
    };
    let mut wall = old.clone();
    match t.way {
        Way::Hole | Way::Solid | Way::Thick => {
            for &i in &inside {
                wall[i] = field[i] > 0.5;
            }
        }
        _ => {
            let mut order = inside.clone();
            order.sort_by(|&a, &b| field[b].total_cmp(&field[a]).then(a.cmp(&b)));
            // As many as cover as much with the cells beside them.
            let (mut least, mut above) = (0, most + 1);
            while least + 1 < above {
                let walls = usize::midpoint(least, above);
                for (k, &i) in order.iter().enumerate() {
                    wall[i] = k < walls;
                }
                let beside = |i: &&usize| !wall[**i] && beside_wall(grid, &wall, **i);
                let beside = match t.way {
                    Way::Noise => 0,
                    _ => inside.iter().filter(beside).count(),
                };
                if covered(walls, beside) <= most {
                    least = walls;
                } else {
                    above = walls;
                }
            }
            for (k, i) in order.into_iter().enumerate() {
                wall[i] = k < least;
            }
        }
    }
    // An entrance's surroundings stay as the plan had them.
    let guarded: Vec<bool> = (0..n)
        .map(|i| grid.ring(i).iter().flatten().any(|&k| entrance[k]))
        .collect();
    for &i in &inside {
        if guarded[i] && !old[i] {
            wall[i] = false;
        }
    }
    join(grid, &mut wall, &mark, &entrance);
    for i in inside {
        // Among single cells everything would be loose, and all of it covered.
        let near = t.way != Way::Noise && beside_wall(grid, &wall, i);
        let new = match (wall[i], near && !guarded[i]) {
            (true, _) => PlanMark::Obstacle,
            (_, true) => PlanMark::Loose,
            _ => PlanMark::Kept,
        };
        plan.set(first + i, new);
    }
}

/// The share of the loose cells step 13 covers, about.
const LOOSE_COVERED: f64 = 0.6;

fn beside_wall(grid: Grid, wall: &[bool], i: usize) -> bool {
    grid.ring(i).iter().flatten().any(|&k| wall[k])
}

/// A disc that holds `share` of the cells `of`; all of them at 1.
fn region(grid: Grid, of: &dyn Fn(usize) -> bool, share: f64, rng: &mut Rng) -> Vec<bool> {
    let n = (grid.0 * grid.0) as usize;
    let mut cells: Vec<usize> = (0..n).filter(|&i| of(i)).collect();
    let mut out = vec![share >= 1.0; n];
    if cells.is_empty() || share >= 1.0 {
        return out;
    }
    let middle = cells[rng.below(cells.len())] as i32;
    let far = |i: usize| {
        let i = i as i32;
        let (dx, dy) = (i % grid.0 - middle % grid.0, i / grid.0 - middle / grid.0);
        (dx * dx + dy * dy, i)
    };
    cells.sort_by_key(|&i| far(i));
    cells.truncate((share * cells.len() as f64) as usize);
    cells.into_iter().for_each(|i| out[i] = true);
    out
}

/// Walls opened so that every entrance with a free cell beside it reaches the others: each part not
/// yet reached is joined by the way through the fewest walls.
fn join(grid: Grid, wall: &mut [bool], mark: &[Option<PlanMark>], entrance: &[bool]) {
    let n = wall.len();
    let Some(first) = (0..n).find(|&i| entrance[i]) else {
        return;
    };
    let mut cost = vec![u32::MAX; n];
    let mut from = vec![usize::MAX; n];
    let mut queue = VecDeque::from([first]);
    cost[first] = 0;
    while let Some(i) = queue.pop_front() {
        // The whole way to an entrance reached through walls opened at once, its cells seeds.
        if entrance[i] && cost[i] > 0 {
            let mut k = i;
            while cost[k] > 0 {
                cost[k] = 0;
                wall[k] = false;
                queue.push_front(k);
                k = from[k];
            }
        }
        let c = cost[i];
        for k in grid.ring(i).into_iter().flatten() {
            if mark[k].is_none() && !entrance[k] {
                continue;
            }
            let step = c + u32::from(wall[k]);
            if step < cost[k] {
                cost[k] = step;
                from[k] = i;
                if wall[k] {
                    queue.push_back(k);
                } else {
                    queue.push_front(k);
                }
            }
        }
    }
}

/// Discs of 2 to 5 cells' radius until they cover `share`, the cells' values by when they came.
fn discs(grid: Grid, share: f64, rng: &mut Rng) -> Vec<f64> {
    let n = (grid.0 * grid.0) as usize;
    let mut out = vec![0.0; n];
    let (mut covered, mut k) = (0, 0.0);
    while (covered as f64) < 1.3 * share.min(0.7) * n as f64 {
        k += 1.0;
        let (x, y) = (rng.below(n) as i32 % grid.0, rng.below(n) as i32 % grid.0);
        let r = 2.0 + 3.0 * rng.unit();
        let reach = r as i32;
        for (dx, dy) in (-reach..=reach).flat_map(|b| (-reach..=reach).map(move |a| (a, b))) {
            if f64::from(dx * dx + dy * dy) <= r * r
                && let Some(i) = grid.at(x + dx, y + dy)
                && out[i] == 0.0
            {
                out[i] = 1e9 - k;
                covered += 1;
            }
        }
    }
    out
}

/// The mean of `values` over the square `reach` cells around each cell.
fn smoothed(grid: Grid, values: &[f64], reach: i32) -> Vec<f64> {
    (0..values.len() as i32)
        .map(|i| {
            let around = (-reach..=reach)
                .flat_map(|b| (-reach..=reach).map(move |a| (a, b)))
                .filter_map(|(a, b)| grid.at(i % grid.0 + a, i / grid.0 + b));
            let (sum, n) = around.fold((0.0, 0.0), |(s, n), k| (s + values[k], n + 1.0));
            sum / n
        })
        .collect()
}

/// The input's Gray–Scott labyrinth (`E30-design.md` §5): diffusion 1 and 0.55, feed 0.055, kill
/// 0.062, seeds of radius 1 at density 0.001, 3 000 steps at the side and at twice it, the two B
/// concentrations summed.
fn labyrinth(side: usize, rng: &mut Rng) -> Vec<f64> {
    let mut run = |n: usize| -> Vec<f32> {
        let (mut a, mut b) = (vec![1.0f32; n * n], vec![0.0f32; n * n]);
        for _ in 0..(n * n).div_ceil(1000).max(2) {
            let (x, y) = (rng.below(n), rng.below(n));
            for (dx, dy) in (0..3).flat_map(|v| (0..3).map(move |u| (u, v))) {
                b[(y + dy) % n * n + (x + dx) % n] = 1.0;
            }
        }
        let (mut a2, mut b2) = (a.clone(), b.clone());
        for _ in 0..3000 {
            for y in 0..n {
                let (up, down) = ((y + n - 1) % n * n, (y + 1) % n * n);
                let row = y * n;
                for x in 0..n {
                    let (l, r) = (if x == 0 { n - 1 } else { x - 1 }, (x + 1) % n);
                    let lap = |v: &[f32]| {
                        0.2 * (v[row + l] + v[row + r] + v[up + x] + v[down + x])
                            + 0.05 * (v[up + l] + v[up + r] + v[down + l] + v[down + r])
                            - v[row + x]
                    };
                    let (p, q) = (a[row + x], b[row + x]);
                    let react = p * q * q;
                    a2[row + x] = p + lap(&a) - react + 0.055 * (1.0 - p);
                    b2[row + x] = q + 0.55 * lap(&b) + react - (0.062 + 0.055) * q;
                }
            }
            std::mem::swap(&mut a, &mut a2);
            std::mem::swap(&mut b, &mut b2);
        }
        b
    };
    let (coarse, fine) = (run(side), run(2 * side));
    (0..side * side)
        .map(|i| {
            let (x, y) = (2 * (i % side), 2 * (i / side));
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)];
            let sum: f32 = (four.iter())
                .map(|&(u, v)| fine[(y + v) * 2 * side + x + u])
                .sum();
            f64::from(coarse[i] + sum / 4.0)
        })
        .collect()
}

/// The changes of a finished map.
fn change(map: &mut Canvas, t: &Treatment, rng: &mut Rng) {
    let share = t.strength;
    let land_of = |map: &Canvas, k: usize| {
        let t = &map.things[k];
        let p = t.place().map(|v| v.clamp(0, map.side - 1));
        map.land[map.index(p[0], p[1], t.z).expect("clamped")]
    };
    let mut drawn = |map: &Canvas, kinds: &dyn Fn(Kind) -> bool| -> Vec<usize> {
        (0..map.things.len())
            .filter(|&k| kinds(map.things[k].kind) && land_of(map, k) != WATER)
            .filter(|_| rng.unit() < share)
            .collect()
    };
    let obstacle = |k: Kind| k == Kind::Obstacle;
    match t.way {
        Way::Thin => {
            let mut gone = drawn(map, &obstacle);
            while let Some(k) = gone.pop() {
                map.things.remove(k);
            }
        }
        Way::Shuffle => {
            let who = drawn(map, &obstacle);
            scatter(map, &who, rng);
        }
        Way::Scatter => {
            let who = drawn(map, &|k| {
                !matches!(k, Kind::Obstacle | Kind::Town | Kind::Way)
            });
            scatter(map, &who, rng);
        }
        Way::OneKind => {
            let mut counts: BTreeMap<(u8, usize), usize> = BTreeMap::new();
            for k in (0..map.things.len()).filter(|&k| obstacle(map.things[k].kind)) {
                *counts.entry((land_of(map, k), k)).or_default() += 1;
            }
            // Per land its commonest template, by an obstacle that has it.
            let mut most: BTreeMap<u8, (usize, usize)> = BTreeMap::new();
            let mut of: BTreeMap<(u8, usize), (usize, usize)> = BTreeMap::new();
            for (land, k) in counts.into_keys() {
                let n = of.entry((land, map.things[k].template)).or_insert((0, k));
                n.0 += 1;
            }
            for ((land, _), (n, k)) in of {
                let best = most.entry(land).or_default();
                *best = (*best).max((n, k));
            }
            for k in drawn(map, &obstacle) {
                let like = most[&land_of(map, k)].1;
                let (class, template) = (map.things[like].class, map.things[like].template);
                (map.things[k].class, map.things[k].template) = (class, template);
            }
        }
        Way::MixKinds => {
            let mut groups: BTreeMap<(u8, usize), Vec<usize>> = BTreeMap::new();
            for k in drawn(map, &obstacle) {
                let key = (land_of(map, k), map.things[k].body.len());
                groups.entry(key).or_default().push(k);
            }
            for who in groups.into_values() {
                for i in (1..who.len()).rev() {
                    let (a, b) = (who[i], who[rng.below(i + 1)]);
                    let kind = |t: &crate::canvas::Thing| (t.class, t.template);
                    let (ka, kb) = (kind(&map.things[a]), kind(&map.things[b]));
                    (map.things[a].class, map.things[a].template) = kb;
                    (map.things[b].class, map.things[b].template) = ka;
                }
            }
        }
        Way::Roads => {
            let blocks: Vec<bool> = (0..map.road.len()).map(|_| rng.unit() < share).collect();
            let n = map.side as usize;
            for (i, road) in map.road.iter_mut().enumerate() {
                let (z, y, x) = (i / (n * n), i / n % n, i % n);
                if blocks[(z * n + y / 6) * n + x / 6] {
                    *road = 0;
                }
            }
        }
        Way::Straight => {
            let reach = share as i32;
            borders(map, |grid, zone, i| {
                let mut counts: BTreeMap<u8, i32> = BTreeMap::new();
                let (x, y) = (i as i32 % grid.0, i as i32 / grid.0);
                for (a, b) in (-reach..=reach).flat_map(|b| (-reach..=reach).map(move |a| (a, b))) {
                    if a * a + b * b <= reach * reach + 1
                        && let Some(k) = grid.at(x + a, y + b)
                    {
                        *counts.entry(zone[k]).or_default() += 1;
                    }
                }
                let most = counts
                    .into_iter()
                    .max_by_key(|&(z, n)| (n, z == zone[i], z));
                most.map_or(zone[i], |m| m.0)
            });
        }
        Way::Rough => borders(map, |grid, zone, i| {
            let other = grid.around4(i).find(|&k| zone[k] != zone[i]);
            match other {
                Some(k) if rng.unit() < share => zone[k],
                _ => zone[i],
            }
        }),
        _ => {}
    }
}

/// The things `who` moved to anywhere their cells fit: on open ground of the kind of theirs (an
/// obstacle on its own terrain), two objects never on one cell.
fn scatter(map: &mut Canvas, who: &[usize], rng: &mut Rng) {
    let mut cover = map.cover();
    let on = |map: &Canvas, k: usize, at: [i32; 2]| -> Vec<Option<usize>> {
        let t = &map.things[k];
        (t.body.iter().chain(&t.entrance))
            .map(|d| map.index(at[0] + d[0], at[1] + d[1], t.z))
            .collect()
    };
    for &k in who {
        for i in on(map, k, map.things[k].at).into_iter().flatten() {
            if map.land[i] != ROCK {
                cover[i] = Cover::Open;
            }
        }
    }
    for &k in who {
        let thing = &map.things[k];
        let p = thing.place().map(|v| v.clamp(0, map.side - 1));
        let land = map.land[map.index(p[0], p[1], thing.z).expect("clamped")];
        let mut at = thing.at;
        for _ in 0..200 {
            let to = [0; 2].map(|_| rng.below(map.side as usize + 6) as i32);
            let fits = on(map, k, to).into_iter().all(|i| {
                i.is_some_and(|i| {
                    cover[i] == Cover::Open
                        && if thing.kind == Kind::Obstacle {
                            map.land[i] == land
                        } else {
                            map.land[i] < WATER
                        }
                })
            });
            if fits {
                at = to;
                break;
            }
        }
        for i in on(map, k, at).into_iter().flatten() {
            cover[i] = match map.things[k].kind {
                Kind::Obstacle => Cover::Wall,
                _ => Cover::Object,
            };
        }
        map.things[k].at = at;
    }
}

/// The zones of the cells near a border between two lands given anew, their terrain with them.
fn borders(map: &mut Canvas, mut new: impl FnMut(Grid, &[u8], usize) -> u8) {
    let grid = Grid(map.side);
    for z in 0..map.levels {
        let level = map.level(z);
        let zone = map.zone[level.clone()].to_vec();
        let land = map.land[level.clone()].to_vec();
        let solid = |i: usize| land[i] != WATER && land[i] != ROCK;
        // Per zone its terrain.
        let of: BTreeMap<u8, u8> = (0..zone.len())
            .filter(|&i| solid(i))
            .map(|i| (zone[i], land[i]))
            .collect();
        let sea = distances(grid, |i| !solid(i));
        for i in (0..zone.len()).filter(|&i| sea[i] > 2) {
            let to = new(grid, &zone, i);
            if to != zone[i]
                && let Some(&terrain) = of.get(&to)
            {
                map.zone[level.start + i] = to;
                map.land[level.start + i] = terrain;
            }
        }
    }
}
