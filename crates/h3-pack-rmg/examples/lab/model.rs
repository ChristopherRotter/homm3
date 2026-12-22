//! The lab's model of a layout: step 2's Voronoi cells in floats, so a variant scores a candidate
//! without running the ported steps. The cells are cut as polygons and hold what step 2 adds: the
//! points around the zones (RMG-ZON-010, -011) on the underground and, with water, on level 0.

use h3_rmg::{
    LabInput, LayoutMeasure, LayoutObjective, Measured, SEA_TARGETS, WORST, Water, Zone,
    ZoneGenerator, ZoneKind, sea_target,
};

use crate::cases::mix;

pub type Point = [f64; 2];

/// The town types a start zone on level 1 needs (RMG-ZON-004): Inferno, Necropolis, Dungeon.
const UNDERGROUND_TOWNS: std::ops::RangeInclusive<i32> = 3..=5;
/// How far a zone's centre keeps from the map's edge, in cells: step 2 draws a border along the
/// edge, and a fill that starts on it leaves the zone empty (RMG-QUIRK-25).
const EDGE_ROOM: f64 = 3.0;

/// What the lab tunes (`--tune name=value,...`).
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// The least common border, in cells, taken for one: step 2's lines are jagged.
    pub border: f64,
    /// The least common ground, in cells, of two zones a gate joins: it stands in both
    /// (RMG-CON-016).
    pub ground: f64,
    /// The least land, in cells, a zone's target is raised to.
    pub floor: f64,
    /// The factor of the zones' size words a layout starts from ([`Layout::factor`]). Without water
    /// it stays there.
    pub size: f64,
    /// With water the range the search keeps the factor in, and the share of its moves that change
    /// it.
    pub least: f64,
    pub most: f64,
    pub scale: f64,
    /// The sea's weight, the search's and the cost's.
    pub sea: f64,
    /// With normal water, two kinds of maps (0: one target for every map): the chance that a map is
    /// meant to have a sea, its share of water then, and the share that makes a map meant dry wholly
    /// wrong.
    pub kinds: f64,
    pub much: f64,
    pub dry: f64,
    /// 1: a map meant dry keeps its level-0 sizes under two thirds of their bases, so step 2 keeps
    /// no water point ([`Layout::size`]).
    pub bare: f64,
    /// `hybrid`'s share of the work for the input's stage 1.
    pub split: f64,
    /// The refinement's temperatures, in the score's unit, and its weight of the risk.
    pub hot: f64,
    pub cold: f64,
    pub risk: f64,
    /// The variant `drawn`'s own.
    pub search: crate::options::Options,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            border: 6.0,
            ground: 100.0,
            floor: 0.0,
            size: 1.0,
            least: 0.25,
            most: 1.25,
            scale: 0.1,
            sea: 1.0,
            kinds: 0.0,
            much: 0.45,
            dry: 0.2,
            bare: 0.0,
            split: 0.5,
            hot: 0.03,
            cold: 0.001,
            risk: 2.0,
            search: crate::options::Options::default(),
        }
    }
}

impl Tuning {
    /// The error of a share of water against its target: RMG-AIM-012's, or, for a map meant dry (the
    /// target 0), the share itself up to [`Tuning::dry`], so that it falls all the way to no sea.
    pub fn sea_error(&self, share: f64, target: f64) -> f64 {
        if target > 0.0 {
            1.0 - share.min(target) / share.max(target)
        } else {
            (share / self.dry).min(1.0)
        }
    }

    /// One `name=value`.
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        *match name {
            "border" => &mut self.border,
            "ground" => &mut self.ground,
            "floor" => &mut self.floor,
            "size" => &mut self.size,
            "least" => &mut self.least,
            "most" => &mut self.most,
            "scale" => &mut self.scale,
            "sea" => &mut self.sea,
            "kinds" => &mut self.kinds,
            "much" => &mut self.much,
            "dry" => &mut self.dry,
            "bare" => &mut self.bare,
            "split" => &mut self.split,
            "hot" => &mut self.hot,
            "cold" => &mut self.cold,
            "risk" => &mut self.risk,
            _ => return self.search.set(name, value),
        } = value;
        Some(())
    }
}

/// What a layout is made for.
pub struct Problem {
    pub tuning: Tuning,
    pub side: f64,
    pub levels: usize,
    pub water: Water,
    /// Per zone its base size, in template units.
    pub base: Vec<f64>,
    /// Per zone its part of the land: its base size's square, as the objective takes it, raised
    /// where the floor asks for more.
    pub share: Vec<f64>,
    /// The radius of the disc its share asks for: the discs together cover the map.
    pub radius: Vec<f64>,
    /// The size word its zone generator gets at the factor 1 ([`Layout::size`]), in cells.
    pub size: Vec<f64>,
    /// The sea's target, a share of level 0 (RMG-AIM-012), 0 for a map meant dry; none without water.
    pub sea: Option<f64>,
    /// The connections between two different zones.
    pub links: Vec<[usize; 2]>,
    /// Whether a zone may stand on level 1.
    pub anywhere: Vec<bool>,
    /// Whether it is a player's start.
    pub player: Vec<bool>,
}

impl Problem {
    /// Whether the map is meant dry and gets there by its sizes ([`Tuning::bare`]).
    pub fn bare(&self) -> bool {
        self.sea == Some(0.0) && self.tuning.bare > 0.0
    }

    pub fn new(input: &LabInput<'_>, zones: &[ZoneGenerator], tuning: Tuning) -> Self {
        let base: Vec<f64> = (input.zones.iter())
            .map(|z| f64::from(z.base_size.max(1)))
            .collect();
        let side = f64::from(input.side);
        let area = side * side * f64::from(input.levels);
        let mut share: Vec<f64> = base.iter().map(|b| b * b).collect();
        // A raised share takes land from the others: a few rounds settle it.
        for _ in 0..8 {
            let least = tuning.floor / area * share.iter().sum::<f64>();
            share.iter_mut().for_each(|s| *s = s.max(least));
        }
        let per = area / (std::f64::consts::PI * share.iter().sum::<f64>());
        let start = |z: &Zone| matches!(z.kind, ZoneKind::HumanStart | ZoneKind::ComputerStart);
        let radius: Vec<f64> = share.iter().map(|s| (s * per).sqrt()).collect();
        Self {
            tuning,
            side,
            levels: input.levels as usize,
            water: input.water,
            size: radius.clone(),
            sea: sea_target(input.water, SEA_TARGETS).map(|t| f64::from(t) / f64::from(WORST)),
            radius,
            share,
            base,
            links: (input.connections.iter())
                .map(|c| c.zones)
                .filter(|[a, b]| a != b)
                .collect(),
            player: (input.zones.iter())
                .map(|z| {
                    let position = usize::try_from(z.ownership.wrapping_sub(1)).ok();
                    let colour = position.and_then(|k| input.positions.get(k).copied().flatten());
                    start(z) && colour.is_some()
                })
                .collect(),
            anywhere: (zones.iter())
                .map(|g| {
                    input.levels > 1
                        && (!start(&input.zones[g.zone])
                            || UNDERGROUND_TOWNS.contains(&g.town_type))
                })
                .collect(),
        }
    }

    pub fn zones(&self) -> usize {
        self.base.len()
    }
}

/// Where the zones stand, and how large step 2 takes them.
#[derive(Clone)]
pub struct Layout {
    pub at: Vec<Point>,
    pub level: Vec<usize>,
    /// The common factor of the zones' size words. A size is how far step 2's points stand off (two
    /// sizes) and how far its borders jag, so a smaller factor puts the points nearer: more of
    /// level 0 is water zones' (the sea), more of level 1 no zone's.
    pub factor: f64,
}

impl Layout {
    /// Uniform positions, each zone on a drawn level it may stand on.
    pub fn random(problem: &Problem, rng: &mut Rng) -> Self {
        let n = problem.zones();
        Self {
            at: (0..n)
                .map(|_| [0, 1].map(|_| rng.unit() * problem.side))
                .collect(),
            level: (0..n)
                .map(|k| usize::from(problem.anywhere[k] && rng.unit() < 0.5))
                .collect(),
            factor: problem.tuning.size,
        }
    }

    /// Step 1's own.
    pub fn of(zones: &[ZoneGenerator], problem: &Problem) -> Self {
        let mut layout = Self {
            at: (zones.iter())
                .map(|g| [0, 1].map(|k| f64::from(g.position[k])))
                .collect(),
            level: zones.iter().map(|g| g.position[2] as usize).collect(),
            factor: problem.tuning.size,
        };
        layout.clamp(problem);
        layout
    }

    /// Zone `k`'s size word, in cells.
    pub fn size(&self, problem: &Problem, k: usize) -> f64 {
        let size = (problem.size[k] * self.factor).round();
        // Step 2 keeps a zone's own points from two thirds of its base on (RMG-ZON-010).
        let most = if problem.bare() && self.level[k] == 0 {
            ((2.0 * problem.base[k] - 1.0) / 3.0).floor()
        } else {
            size
        };
        size.min(most).max(1.0)
    }

    pub fn clamp(&mut self, problem: &Problem) {
        for v in self.at.iter_mut().flatten() {
            *v = v.clamp(EDGE_ROOM, problem.side - 1.0 - EDGE_ROOM);
        }
    }

    /// The layout into step 1's zone generators: whole cells, no two zones of a level on one.
    pub fn write(&self, problem: &Problem, zones: &mut [ZoneGenerator]) {
        let last = problem.side as i32 - 1;
        let mut taken: Vec<[i32; 3]> = Vec::new();
        for (k, g) in zones.iter_mut().enumerate() {
            let [x, y] = self.at[k].map(|v| (v.round() as i32).clamp(0, last));
            let z = self.level[k] as i32;
            let free = (0..=last)
                .flat_map(|r| (-r..=r).flat_map(move |dy| (-r..=r).map(move |dx| [dx, dy])))
                .map(|[dx, dy]| [x + dx, y + dy, z])
                .find(|p| {
                    (0..=last).contains(&p[0]) && (0..=last).contains(&p[1]) && !taken.contains(p)
                });
            g.position = free.expect("fewer zones than cells");
            g.size = self.size(problem, k) as i32;
            taken.push(g.position);
        }
    }
}

/// A zone's Voronoi cell.
#[derive(Clone, Default)]
pub struct Cell {
    pub area: f64,
    /// The land step 3 makes of it, about ([`GROWTH`], [`ISLAND`]).
    pub land: f64,
    pub perimeter: f64,
    /// 1 − A² / (2π I), I the second moment about the centroid (RMG-AIM-008).
    pub spread: f64,
    /// Its box: least x, y, greatest x, y.
    pub bounds: [f64; 4],
    /// The zones it has a border with, a bit each.
    pub near: u64,
    /// How far into the way from the centre to a border that border's jags can reach, at worst:
    /// from 1 on step 2's fill may start on it and leave the zone empty (RMG-QUIRK-25).
    pub risk: f64,
    pub corners: Vec<Point>,
    /// With weights: the zone across each border (none: a point of step 2's), and how much the
    /// cell grows there with its weight.
    pub gives: Vec<(Option<usize>, f64)>,
}

impl Cell {
    /// Its land and spread, from its area and perimeter, its first moments about its site and
    /// second one, the length of its border with step 2's points.
    pub fn close(&mut self, cx: f64, cy: f64, moment: f64, coast: f64, water: Water) {
        let area = self.area.max(1e-9);
        self.land = match water {
            Water::Normal => self.area + GROWTH * coast,
            Water::Islands => {
                let [part, border, less] = ISLAND;
                (part * self.area + border * self.perimeter - less).clamp(0.0, self.area)
            }
            _ => self.area,
        };
        let inertia = moment - (cx * cx + cy * cy) / area;
        self.spread = (1.0 - area * area / (std::f64::consts::TAU * inertia.max(1e-9))).max(0.0);
    }
}

/// The area two convex cells share.
pub fn shared(a: &Cell, b: &Cell) -> f64 {
    let mut left = a.corners.clone();
    let n = b.corners.len();
    for k in 0..n {
        let (p, q) = (b.corners[k], b.corners[(k + 1) % n]);
        let inside = |v: Point| (q[0] - p[0]) * (v[1] - p[1]) - (q[1] - p[1]) * (v[0] - p[0]);
        let mut cut = Vec::with_capacity(left.len() + 1);
        for i in 0..left.len() {
            let (u, v) = (left[i], left[(i + 1) % left.len()]);
            let (fu, fv) = (inside(u), inside(v));
            if fu >= 0.0 {
                cut.push(u);
            }
            if (fu >= 0.0) != (fv >= 0.0) {
                let t = fu / (fu - fv);
                cut.push([u[0] + t * (v[0] - u[0]), u[1] + t * (v[1] - u[1])]);
            }
        }
        left = cut;
    }
    let n = left.len();
    let cross = |k: usize| {
        let (u, v) = (left[k], left[(k + 1) % n]);
        u[0] * v[1] - v[0] * u[1]
    };
    (0..n).map(cross).sum::<f64>() / 2.0
}

/// The polygon's cutting, its buffers kept.
#[derive(Default)]
pub struct Cutter {
    /// Vertices, each with the site across the side that starts there (none: the map's edge).
    polygon: Vec<(Point, u32)>,
    cut: Vec<(Point, u32)>,
    /// A level's sites: its zones, then step 2's points.
    pub sites: Vec<Point>,
    ids: Vec<usize>,
    /// Per zone the weight its site has in a power diagram ([`crate::aimed`]), and per level the
    /// weight of step 2's points; none, a Voronoi diagram.
    pub weights: Option<(Vec<f64>, [f64; 2])>,
    /// The sites' weights of the level at hand.
    lifts: Vec<f64>,
    /// The zones' size words, by site.
    sizes: Vec<f64>,
    /// The pairs of sites looked at so far: the work a budget counts (decision 6).
    pub pairs: u64,
}

/// What a cell costs beside its pairs, about, in pairs.
const CELL_PAIRS: u64 = 16;
const EDGE: u32 = u32::MAX;
/// How far the land grows over its coast with step 2's points, in cells: the border's jags and the
/// painter fill the water between them. Fitted to the maps ([`Expected::water`]).
const GROWTH: f64 = 1.6;
/// An island's land (RMG-TER-002: the cell's corners moved a quarter of the way to its centre, which
/// leaves 9/16 of its area, more where the corners are near): the part of the cell's area, what its
/// jags and the painter add per cell of its perimeter, and what the corners take. Fitted likewise.
const ISLAND: [f64; 3] = [0.5625, 2.9, 150.0];

fn squared(a: Point, b: Point) -> f64 {
    let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
    dx * dx + dy * dy
}

impl Cutter {
    /// The level's zones, and step 2's points around them where it adds them.
    fn gather(&mut self, problem: &Problem, layout: &Layout, level: usize) {
        self.gather_sites(problem, layout, level);
        self.lifts.clear();
        if let Some((zones, points)) = &self.weights {
            self.lifts.extend(self.ids.iter().map(|&k| zones[k]));
            self.lifts.resize(self.sites.len(), points[level]);
        }
    }

    fn gather_sites(&mut self, problem: &Problem, layout: &Layout, level: usize) {
        self.sites.clear();
        self.ids.clear();
        self.sizes.clear();
        for k in 0..problem.zones() {
            if layout.level[k] == level {
                self.sites.push(layout.at[k]);
                self.ids.push(k);
                self.sizes.push(layout.size(problem, k));
            }
        }
        if level == 0 && problem.water == Water::None {
            return;
        }
        let half = std::f64::consts::FRAC_1_SQRT_2;
        let around = [
            [1.0, 0.0],
            [half, half],
            [0.0, 1.0],
            [-half, half],
            [-1.0, 0.0],
            [-half, -half],
            [0.0, -1.0],
            [half, -half],
        ];
        // Each site's base: a zone's in template units (RMG-QUIRK-14), a water zone's its size.
        let mut bases: Vec<f64> = self.ids.iter().map(|&k| problem.base[k]).collect();
        let side = problem.side;
        for i in 0..self.ids.len() {
            let [x, y] = self.sites[i];
            let s = self.sizes[i];
            for [c, d] in around {
                self.pairs += self.sites.len() as u64 / 4;
                let (half, p) = ([x + s * c, y + s * d], [x + 2.0 * s * c, y + 2.0 * s * d]);
                let on = |v: f64, h: f64| (v >= 0.0 || h >= 0.0) && (v < side || h < side);
                let fits = |(o, b): (&Point, &f64)| {
                    let apart = (0.8 * (b + s)).max(0.0);
                    squared(*o, p) >= apart * apart
                };
                if !on(p[0], half[0])
                    || !on(p[1], half[1])
                    || !self.sites.iter().zip(&bases).all(fits)
                {
                    continue;
                }
                self.sites.push(p);
                // The underground's points are no zones: the next ones do not keep off them.
                bases.push(if level == 0 { s } else { f64::NEG_INFINITY });
            }
        }
    }

    /// Site `i`'s cell.
    fn cell(&mut self, i: usize, problem: &Problem, level: usize) -> Cell {
        let (p, side) = (self.sites[i], problem.side);
        self.pairs += self.sites.len() as u64 + CELL_PAIRS;
        self.polygon.clear();
        for v in [[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]] {
            self.polygon.push((v, EDGE));
        }
        let mut reach = 2.0 * side * side;
        for (j, &q) in self.sites.iter().enumerate() {
            let d2 = squared(p, q);
            // Twice the bisector's way from the site is this over their distance.
            let lift = (self.lifts.get(i).copied().unwrap_or(0.0))
                - self.lifts.get(j).copied().unwrap_or(0.0);
            let twice = d2 + lift;
            // The bisector beyond the farthest vertex cuts nothing.
            if j == i || d2 < 1e-9 || twice > 0.0 && twice * twice >= 4.0 * reach * d2 {
                continue;
            }
            let (nx, ny) = (q[0] - p[0], q[1] - p[1]);
            let limit = (q[0] * q[0] + q[1] * q[1] - p[0] * p[0] - p[1] * p[1] + lift) / 2.0;
            let beyond = |v: Point| v[0] * nx + v[1] * ny - limit;
            self.cut.clear();
            let n = self.polygon.len();
            for k in 0..n {
                let (a, across) = self.polygon[k];
                let (b, _) = self.polygon[(k + 1) % n];
                let (fa, fb) = (beyond(a), beyond(b));
                let between = || {
                    let t = fa / (fa - fb);
                    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
                };
                if fa <= 0.0 {
                    self.cut.push((a, across));
                    if fb > 0.0 {
                        self.cut.push((between(), j as u32));
                    }
                } else if fb <= 0.0 {
                    self.cut.push((between(), across));
                }
            }
            std::mem::swap(&mut self.polygon, &mut self.cut);
            reach = (self.polygon.iter())
                .map(|(v, _)| squared(p, *v))
                .fold(0.0, f64::max);
        }
        let mut cell = Cell {
            bounds: [side, side, 0.0, 0.0],
            ..Cell::default()
        };
        // Area, centroid and second moment about the site by the shoelace sums.
        let (mut cx, mut cy, mut moment) = (0.0, 0.0, 0.0);
        // Its border with step 2's points.
        let mut coast = 0.0;
        let n = self.polygon.len();
        for k in 0..n {
            let (a, across) = self.polygon[k];
            let (b, _) = self.polygon[(k + 1) % n];
            let length = squared(a, b).sqrt();
            cell.perimeter += length;
            if across != EDGE
                && (across as usize) < self.ids.len()
                && length >= problem.tuning.border
            {
                cell.near |= 1 << self.ids[across as usize];
            }
            if across != EDGE && !self.lifts.is_empty() {
                let far = squared(p, self.sites[across as usize]).sqrt();
                let zone = self.ids.get(across as usize).copied();
                cell.gives.push((zone, length / (2.0 * far)));
            }
            if across != EDGE {
                // The border's middle moves by up to half its length or the lesser size's half.
                let size = |i: usize| self.sizes.get(i).copied().unwrap_or(f64::MAX);
                let jag = length.min(size(i)).min(size(across as usize)) / 2.0;
                if across as usize >= self.ids.len() {
                    coast += length;
                }
                let off = squared(p, self.sites[across as usize]).sqrt() / 2.0;
                cell.risk = cell.risk.max(jag / off.max(0.5));
            }
            let [x0, y0, x1, y1] = cell.bounds;
            cell.bounds = [x0.min(a[0]), y0.min(a[1]), x1.max(a[0]), y1.max(a[1])];
            let (ax, ay) = (a[0] - p[0], a[1] - p[1]);
            let (bx, by) = (b[0] - p[0], b[1] - p[1]);
            let cross = ax * by - bx * ay;
            cell.area += cross / 2.0;
            cx += (ax + bx) * cross / 6.0;
            cy += (ay + by) * cross / 6.0;
            moment += cross * (ax * ax + ax * bx + bx * bx + ay * ay + ay * by + by * by) / 12.0;
        }
        if problem.levels > 1 {
            cell.corners = self.polygon.iter().map(|(v, _)| *v).collect();
        }
        let water = if level == 0 {
            problem.water
        } else {
            Water::None
        };
        cell.close(cx, cy, moment, coast, water);
        cell
    }

    /// Every zone's cell; `only` one level's, the others' as `cells` holds them.
    pub fn cells(
        &mut self,
        problem: &Problem,
        layout: &Layout,
        only: Option<usize>,
        cells: &mut Vec<Cell>,
    ) {
        cells.resize(problem.zones(), Cell::default());
        for level in 0..problem.levels {
            if only.is_some_and(|l| l != level) {
                continue;
            }
            self.gather(problem, layout, level);
            for i in 0..self.ids.len() {
                cells[self.ids[i]] = self.cell(i, problem, level);
            }
        }
    }
}

/// Whether a connection's zones meet, by the model: a common border on one level, common ground on
/// two (the boxes' overlap RMG-AIM-005 asks for is not enough: the gate's cell is in both).
pub fn meets(ground: f64, layout: &Layout, cells: &[Cell], [a, b]: [usize; 2]) -> bool {
    if layout.level[a] == layout.level[b] {
        return cells[a].near >> b & 1 != 0;
    }
    let (p, q) = (cells[a].bounds, cells[b].bounds);
    let room = |k: usize| p[k + 2].min(q[k + 2]) - p[k].max(q[k]);
    room(0) > 0.0 && room(1) > 0.0 && shared(&cells[a], &cells[b]) >= ground
}

/// What the model expects of a layout, each a share of its worst.
#[derive(Clone, Copy, Default, Debug)]
pub struct Expected {
    /// The connections whose zones do not meet.
    pub miss: f64,
    /// How far apart those zones stand, in map sides: a slope for a search to follow.
    pub apart: f64,
    pub size: f64,
    pub worst: f64,
    pub spread: f64,
    pub levels: f64,
    pub no_zone: f64,
    /// Level 0's share of water, and its error against the target (RMG-AIM-012).
    pub water: f64,
    pub sea: f64,
    /// The zones' mean risk of an empty fill beyond a safe half ([`Cell::risk`]).
    pub risk: f64,
}

impl Expected {
    /// The estimate as the measure it stands for (`--fast`), without the zones and connections.
    pub fn measure(&self, second: usize, sea: bool) -> LayoutMeasure {
        let of = |v: f64| Measured {
            value: (v * 1e4).round() as u64,
            of: 10_000,
        };
        let mut measured = [Measured::default(); LayoutObjective::ALL.len()];
        for (objective, v) in [
            (LayoutObjective::Teleports, self.miss),
            (LayoutObjective::Unmade, 0.0),
            (LayoutObjective::Size, self.size),
            (LayoutObjective::WorstSize, self.worst),
            (LayoutObjective::Spread, self.spread),
            (LayoutObjective::NoZone, self.no_zone),
        ] {
            measured[objective as usize] = of(v);
        }
        if second > 0 {
            measured[LayoutObjective::Levels as usize] = of(self.levels);
        }
        if sea {
            measured[LayoutObjective::Sea as usize] = of(self.sea);
        }
        LayoutMeasure {
            measured,
            zones: Vec::new(),
            connections: Vec::new(),
            starts: [None; 2],
        }
    }
}

/// Per connection of [`Problem::links`] whether its zones stand on two levels, and whether they
/// meet.
pub fn meetings(problem: &Problem, layout: &Layout, cells: &[Cell]) -> Vec<[bool; 2]> {
    let of = |&l: &[usize; 2]| {
        [
            layout.level[l[0]] != layout.level[l[1]],
            meets(problem.tuning.ground, layout, cells, l),
        ]
    };
    problem.links.iter().map(of).collect()
}

pub fn expected(problem: &Problem, layout: &Layout, cells: &[Cell]) -> Expected {
    let (mut missed, mut slope) = (0.0, 0.0);
    for &link in &problem.links {
        if !meets(problem.tuning.ground, layout, cells, link) {
            let [p, q] = link.map(|k| layout.at[k]);
            missed += 1.0;
            slope += squared(p, q).sqrt() / problem.side;
        }
    }
    let links = problem.links.len().max(1) as f64;
    let (mut land, mut area, mut demand) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    for (k, cell) in cells.iter().enumerate() {
        land[layout.level[k]] += cell.land;
        area[layout.level[k]] += cell.area;
        demand[layout.level[k]] += problem.share[k];
    }
    let n = cells.len() as f64;
    let mut out = Expected {
        miss: missed / links,
        apart: slope / links,
        ..Expected::default()
    };
    for (k, cell) in cells.iter().enumerate() {
        let level = layout.level[k];
        let target = area[level] * problem.share[k] / demand[level];
        let error = 1.0 - cell.area.min(target) / cell.area.max(target).max(1e-9);
        out.size += error / n;
        out.worst = out.worst.max(error);
        out.spread += cell.spread / n;
        out.risk += (2.0 * cell.risk - 1.0).clamp(0.0, 1.0) / n;
    }
    let level = problem.side * problem.side;
    if let Some(target) = problem.sea {
        out.water = (1.0 - land[0] / level).max(0.0);
        out.sea = problem.tuning.sea_error(out.water, target);
    }
    if problem.levels > 1 {
        let per = [0, 1].map(|l| {
            if demand[l] > 0.0 {
                land[l] / demand[l]
            } else {
                0.0
            }
        });
        out.levels = 1.0 - per[0].min(per[1]) / per[0].max(per[1]).max(1e-9);
        // On level 0 step 2's points are water zones; the underground's are no zone.
        out.no_zone = (1.0 - area[1] / level) / 2.0;
    }
    out
}

/// splitmix64 as a stream.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        let v = mix(self.0);
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        v
    }

    /// Uniform in [0, 1).
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }

    pub fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f64) as usize).min(n - 1)
    }

    /// An index by its weight.
    pub fn weighted(&mut self, weights: impl Iterator<Item = f64> + Clone) -> usize {
        let sum: f64 = weights.clone().sum();
        let mut left = self.unit() * sum;
        let mut last = 0;
        for (k, w) in weights.enumerate() {
            last = k;
            left -= w;
            if left < 0.0 {
                break;
            }
        }
        last
    }
}
