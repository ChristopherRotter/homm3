//! The statistics of a finished map, level by level, and its histograms (the wall's local patterns,
//! the obstacles' mix): what the look's score compares with the originals'. Everything is a count or
//! a share of counts, so `h3-rmg` could take any of them over in integers.

use std::collections::{BTreeMap, BTreeSet};

use crate::borders;
use crate::canvas::{Canvas, Cover, Kind, NO_ZONE, ROCK, WATER};
use crate::shape::{Grid, components, distances, largest_squares, thinned};

/// What a statistic is of: the score is read by family.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Family {
    /// The walls and the space they leave.
    Mask,
    /// The walls' local patterns.
    Pattern,
    /// The zones' borders and the terrains'.
    Border,
    /// The objects' density and spacing.
    Object,
    /// The obstacles' kinds.
    Kind,
    Road,
    /// The sea and its coast.
    Coast,
}

impl Family {
    pub const ALL: [Self; 7] = [
        Self::Mask,
        Self::Pattern,
        Self::Border,
        Self::Object,
        Self::Kind,
        Self::Road,
        Self::Coast,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Mask => "mask",
            Self::Pattern => "pattern",
            Self::Border => "border",
            Self::Object => "object",
            Self::Kind => "kind",
            Self::Road => "road",
            Self::Coast => "coast",
        }
    }
}

/// The histograms compared with the originals' pooled ones, in [`Features::histograms`]'s order.
pub const HISTOGRAMS: [(&str, Family); 4] = [
    // 3 × 3 cells, wall or not.
    ("pattern_3", Family::Pattern),
    // The same on blocks of 2 × 2 cells, a wall where half of them are.
    ("pattern_6", Family::Pattern),
    // 2 × 2 cells: open, wall, object, sea.
    ("pattern_mixed", Family::Pattern),
    // Per land the obstacles' classes.
    ("mix", Family::Kind),
];

/// The obstacle classes' room in the mix's histogram.
const CLASSES: usize = 256;

/// A level's statistics and histograms.
#[derive(Clone, Debug, Default)]
pub struct Features {
    /// By name (`<family>.<statistic>`); not there where the level has nothing to measure it on.
    pub stats: BTreeMap<String, f64>,
    pub histograms: Vec<BTreeMap<u32, u32>>,
}

struct Out(BTreeMap<String, f64>);

impl Out {
    fn put(&mut self, family: Family, name: &str, value: Option<f64>) {
        if let Some(v) = value.filter(|v| v.is_finite()) {
            self.0.insert(format!("{}.{name}", family.name()), v);
        }
    }
}

fn share(part: usize, of: usize) -> Option<f64> {
    (of > 0).then(|| part as f64 / of as f64)
}

/// The share of `values` at least each of `least`, named `<name>_<least>`.
fn at_least(out: &mut Out, family: Family, name: &str, values: &[i32], least: &[i32]) {
    for &n in least {
        let part = values.iter().filter(|&&v| v >= n).count();
        out.put(family, &format!("{name}_{n}"), share(part, values.len()));
    }
}

fn mean(values: &[f64]) -> Option<f64> {
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn quantile(values: &mut [f64], q: f64) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let last = values.len().checked_sub(1)?;
    Some(values[(q * last as f64).round() as usize])
}

/// The level `z` of `map` measured.
pub fn features(map: &Canvas, z: i32) -> Features {
    let mut out = Out(BTreeMap::new());
    let level = map.level(z);
    let cover = &map.cover()[level.clone()];
    let land = &map.land[level.clone()];
    let grid = Grid(map.side);
    let cells = land.len();
    let is_land: Vec<bool> = land.iter().map(|&l| l != WATER && l != ROCK).collect();
    let lands = is_land.iter().filter(|&&l| l).count();
    let sea = land.iter().filter(|&&l| l == WATER).count();
    let wall: Vec<bool> = (0..cells)
        .map(|i| cover[i] == Cover::Wall && land[i] != WATER)
        .collect();
    let open: Vec<bool> = (0..cells).map(|i| is_land[i] && !wall[i]).collect();
    let opens = open.iter().filter(|&&o| o).count();
    let per_land = |n: usize| (lands > 0).then(|| 1000.0 * n as f64 / lands as f64);

    walls(&mut out, grid, &wall, &open, land, per_land);
    windows(&mut out, grid, &wall, &open, &is_land);
    grain(&mut out, grid, &wall, &is_land);

    // The borders.
    let zone = &map.zone[level.clone()];
    let zoned = zone.iter().any(|&z| z != NO_ZONE);
    let outlines = borders::outlines(map.side, zone, land);
    for (kind, lines) in &outlines {
        let family = if *kind == "coast" {
            Family::Coast
        } else {
            Family::Border
        };
        // A pond's coast says nothing.
        if family == Family::Coast && 100 * sea <= cells {
            continue;
        }
        for (name, value) in borders::course(kind, lines) {
            out.put(family, &name, Some(value));
        }
    }
    let [_, (_, terrains), (_, coast)] = &outlines;
    let length: usize = terrains.iter().map(|l| l.len() - 1).sum();
    out.put(Family::Border, "terrains_length", per_land(length));
    if zoned {
        let far = distances(grid, |i| {
            // Beside a cell of another zone.
            (grid.around4(i)).any(|k| zone[k] != zone[i])
        });
        for (from, to) in [(0, 0), (1, 1), (2, 3), (4, 6), (7, i32::MAX)] {
            let at: Vec<usize> = (0..cells)
                .filter(|&i| land[i] != WATER && (from..=to).contains(&far[i]))
                .collect();
            let walls = at.iter().filter(|&&i| wall[i]).count();
            let name = format!("density_at_{from}");
            out.put(Family::Border, &name, share(walls, at.len()));
        }
        // Per zone its cells, its walls and its outline's sides.
        let mut by_zone: BTreeMap<u8, [usize; 3]> = BTreeMap::new();
        for i in (0..cells).filter(|&i| land[i] != WATER) {
            let n = by_zone.entry(zone[i]).or_default();
            n[0] += 1;
            n[1] += usize::from(wall[i]);
            n[2] += 4
                - (grid.around4(i))
                    .filter(|&k| zone[k] == zone[i] && land[k] != WATER)
                    .count();
        }
        let shapes: Vec<f64> = (by_zone.values())
            .filter(|n| n[0] >= 40)
            .map(|n| (n[2] * n[2]) as f64 / (16 * n[0]) as f64)
            .collect();
        out.put(Family::Border, "zones_shape", mean(&shapes));
        let mut dense: Vec<f64> = (by_zone.values())
            .filter(|n| n[0] >= 40)
            .map(|n| n[1] as f64 / n[0] as f64)
            .collect();
        for (name, q) in [("least", 0.0), ("median", 0.5), ("most", 1.0)] {
            let name = format!("zone_density_{name}");
            out.put(Family::Mask, &name, quantile(&mut dense, q));
        }
    }

    objects(&mut out, map, z, grid, &wall, &open, per_land);
    kinds(&mut out, map, z, per_land);
    roads(&mut out, map, z, grid, per_land);

    // The sea.
    out.put(Family::Coast, "sea", share(sea, cells));
    if 100 * sea > cells {
        let (labels, sizes) = components(grid, |i| land[i] == WATER);
        let largest = sizes.iter().copied().max().unwrap_or(0);
        out.put(Family::Coast, "sea_largest", share(largest, sea));
        out.put(Family::Coast, "sea_parts", Some(sizes.len() as f64));
        let length: usize = coast.iter().map(|l| l.len() - 1).sum();
        out.put(Family::Coast, "coast_length", per_land(length));
        let reefs = (labels.iter().zip(cover))
            .filter(|(l, c)| l.is_some() && **c == Cover::Wall)
            .count();
        out.put(Family::Coast, "reefs", share(reefs, sea));
        let shore: Vec<usize> = (0..cells)
            .filter(|&i| is_land[i] && grid.around4(i).any(|k| land[k] == WATER))
            .collect();
        let walled = shore.iter().filter(|&&i| wall[i]).count();
        out.put(Family::Coast, "shore_walled", share(walled, shore.len()));
        let (_, sizes) = components(grid, |i| is_land[i]);
        let largest = sizes.iter().copied().max().unwrap_or(0);
        out.put(Family::Coast, "land_largest", share(largest, lands));
        out.put(Family::Coast, "land_parts", per_land(sizes.len()));
    }
    let rock = land.iter().filter(|&&l| l == ROCK).count();
    if rock > 0 {
        out.put(Family::Mask, "rock", share(rock, cells));
    }
    out.put(Family::Mask, "open", share(opens, cells - sea));
    Features {
        stats: out.0,
        histograms: histograms(map, z, grid, &wall, cover, land),
    }
}

/// The walls' density, thickness and blobs, the open ground's width and skeleton.
fn walls(
    out: &mut Out,
    grid: Grid,
    wall: &[bool],
    open: &[bool],
    land: &[u8],
    per_land: impl Fn(usize) -> Option<f64>,
) {
    let family = Family::Mask;
    let is_land = |i: usize| land[i] != WATER && land[i] != ROCK;
    let walls = wall.iter().filter(|&&w| w).count();
    let opens = open.iter().filter(|&&o| o).count();
    let obstacles = (0..wall.len()).filter(|&i| wall[i] && is_land(i)).count();
    out.put(family, "density", per_land(obstacles).map(|v| v / 1000.0));
    let of = |mask: &[bool], squares: &[i32]| -> Vec<i32> {
        (0..mask.len())
            .filter(|&i| mask[i])
            .map(|i| squares[i])
            .collect()
    };
    let width = of(open, &largest_squares(grid, open));
    at_least(out, family, "width", &width, &[2, 3, 4, 5, 7, 10]);
    let most = width.iter().copied().max();
    out.put(family, "width_most", most.map(f64::from));
    let obstacle: Vec<bool> = (0..wall.len()).map(|i| wall[i] && is_land(i)).collect();
    let thick = of(&obstacle, &largest_squares(grid, &obstacle));
    at_least(out, family, "thickness", &thick, &[2, 3, 4, 6]);
    let most = thick.iter().copied().max();
    out.put(family, "thickness_most", most.map(f64::from));

    // The skeleton of the open ground: its length, ends and junctions.
    let bones = thinned(grid, open);
    let (mut length, mut ends, mut forks) = (0, 0, 0);
    for i in (0..bones.len()).filter(|&i| bones[i]) {
        length += 1;
        let ring = grid.ring(i).map(|k| k.is_some_and(|k| bones[k]));
        let arms = (0..8).filter(|&k| !ring[k] && ring[(k + 1) % 8]).count();
        let near = ring.iter().filter(|&&b| b).count();
        ends += usize::from(near == 1);
        forks += usize::from(arms >= 3);
    }
    out.put(family, "bones", share(length, opens));
    out.put(family, "ends", per_land(ends));
    out.put(family, "forks", per_land(forks));

    // The walls' blobs (cells touching by a side or a corner).
    let (_, sizes) = components(grid, |i| wall[i]);
    out.put(family, "blobs", per_land(sizes.len()));
    for (name, most) in [("blobs_3", 3), ("blobs_12", 12), ("blobs_60", 60)] {
        let cells: usize = sizes.iter().filter(|&&s| s <= most).sum();
        out.put(family, name, share(cells, walls));
    }
    let sides: usize = (0..wall.len())
        .filter(|&i| wall[i])
        .map(|i| grid.around4(i).filter(|&k| !wall[k]).count())
        .sum();
    out.put(family, "sides", share(sides, walls));
    // The open ground cut off from the rest.
    let (labels, sizes) = components(grid, |i| open[i]);
    let small = (labels.iter().flatten())
        .filter(|&&l| sizes[l] < 40)
        .count();
    out.put(family, "pockets", share(small, opens));
    // Runs of walls along the rows and the columns: the obstacles are wider than high.
    for (name, step) in [("run_across", [1, 0]), ("run_down", [0, 1])] {
        let ends = (0..wall.len())
            .filter(|&i| wall[i] && !grid.step(i, step).is_some_and(|k| wall[k]))
            .count();
        out.put(family, name, share(walls, ends));
    }
}

/// The walls' grain: how alike two cells are so many apart along the rows, the columns and the two
/// diagonals (0 as chance has it, 1 always), and how much that hangs on the direction. The original
/// draws one direction a level for its lanes.
fn grain(out: &mut Out, grid: Grid, wall: &[bool], is_land: &[bool]) {
    for apart in [2, 5] {
        let steps = [
            [apart, 0],
            [apart * 3 / 4, apart * 3 / 4],
            [0, apart],
            [apart * 3 / 4, -(apart * 3 / 4)],
        ];
        let mut alike: Vec<f64> = (steps.iter())
            .filter_map(|&step| {
                let (mut both, mut walls, mut of) = (0, 0, 0);
                for i in (0..wall.len()).filter(|&i| is_land[i]) {
                    if let Some(k) = grid.step(i, step).filter(|&k| is_land[k]) {
                        of += 1;
                        walls += usize::from(wall[i]) + usize::from(wall[k]);
                        both += usize::from(wall[i] && wall[k]);
                    }
                }
                let p = share(walls, 2 * of)?;
                Some((share(both, of)? - p * p) / (p - p * p))
            })
            .collect();
        out.put(Family::Mask, &format!("alike_{apart}"), mean(&alike));
        let (least, most) = (quantile(&mut alike, 0.0), quantile(&mut alike, 1.0));
        let grain = most.zip(least).map(|(m, l)| m - l);
        out.put(Family::Mask, &format!("grain_{apart}"), grain);
    }
}

/// How unevenly the walls lie: over windows of 12 × 12 cells their density and how broken they are
/// (their sides against open ground per land cell). A map spoiled in one place shows in its extremes.
fn windows(out: &mut Out, grid: Grid, wall: &[bool], open: &[bool], is_land: &[bool]) {
    let (mut dense, mut broken) = (Vec::new(), Vec::new());
    for y in (0..grid.0).step_by(12) {
        for x in (0..grid.0).step_by(12) {
            let (mut lands, mut walls, mut sides) = (0, 0, 0);
            for i in (y..y + 12).flat_map(|v| (x..x + 12).filter_map(move |u| grid.at(u, v))) {
                lands += usize::from(is_land[i]);
                walls += usize::from(wall[i] && is_land[i]);
                if wall[i] {
                    sides += grid.around4(i).filter(|&k| open[k]).count();
                }
            }
            if lands >= 72 {
                dense.push(walls as f64 / lands as f64);
                broken.push(sides as f64 / lands as f64);
            }
        }
    }
    for (name, values) in [("window", &mut dense), ("broken", &mut broken)] {
        for (end, q) in [
            ("least", 0.0),
            ("10", 0.1),
            ("50", 0.5),
            ("90", 0.9),
            ("most", 1.0),
        ] {
            let name = format!("{name}_{end}");
            out.put(Family::Mask, &name, quantile(values, q));
        }
    }
}

fn objects(
    out: &mut Out,
    map: &Canvas,
    z: i32,
    grid: Grid,
    wall: &[bool],
    open: &[bool],
    per_land: impl Fn(usize) -> Option<f64>,
) {
    let family = Family::Object;
    let things: Vec<_> = (map.things.iter())
        .filter(|t| t.z == z && t.kind != Kind::Obstacle)
        .collect();
    let places: Vec<[i32; 2]> = things.iter().map(|t| t.place()).collect();
    for kind in Kind::OBJECTS {
        let n = things.iter().filter(|t| t.kind == kind).count();
        let name = format!("{kind:?}").to_lowercase();
        out.put(family, &format!("{name}s"), per_land(n));
    }
    let apart = |a: [i32; 2], b: [i32; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
    let nearest = |of: &dyn Fn(usize, usize) -> bool| -> Vec<f64> {
        (0..places.len())
            .filter(|&i| of(i, i))
            .filter_map(|i| {
                (0..places.len())
                    .filter(|&j| i != j && of(i, j))
                    .map(|j| apart(places[i], places[j]))
                    .min()
            })
            .map(f64::from)
            .collect()
    };
    let any = nearest(&|_, _| true);
    let near = |v: &[f64], n: f64| share(v.iter().filter(|&&d| d <= n).count(), v.len());
    out.put(family, "near_1", near(&any, 1.0));
    out.put(family, "near_2", near(&any, 2.0));
    out.put(family, "near_4", near(&any, 4.0));
    // Per kind the mean distance to its nearest, against what as many at random would have.
    let opens = open.iter().filter(|&&o| o).count() as f64;
    for kind in [
        Kind::Mine,
        Kind::Monster,
        Kind::Treasure,
        Kind::Building,
        Kind::Dwelling,
    ] {
        let near = nearest(&|_, j| things[j].kind == kind);
        let random = 0.5 * (opens / near.len().max(1) as f64).sqrt();
        let name = format!("spacing_{kind:?}").to_lowercase();
        let value = mean(&near).filter(|_| near.len() >= 3).map(|m| m / random);
        out.put(family, &name, value);
    }
    let same = nearest(&|i, j| things[i].class == things[j].class);
    out.put(family, "same_4", near(&same, 4.0));
    // The piles: objects whose cells touch, the guards with them.
    let mut on: Vec<Option<usize>> = vec![None; wall.len()];
    for (k, t) in things.iter().enumerate() {
        for d in t.body.iter().chain(&t.entrance) {
            if let Some(i) = grid.at(t.at[0] + d[0], t.at[1] + d[1]) {
                on[i] = Some(k);
            }
        }
    }
    let (labels, sizes) = components(grid, |i| on[i].is_some());
    let mut piles = vec![Vec::new(); sizes.len()];
    for (i, k) in on.iter().enumerate() {
        if let (Some(k), Some(l)) = (k, labels[i])
            && !piles[l].contains(k)
        {
            piles[l].push(*k);
        }
    }
    let all: usize = piles.iter().map(Vec::len).sum();
    for (name, most) in [("piles_1", 1), ("piles_3", 3), ("piles_6", 6)] {
        let n: usize = piles.iter().map(Vec::len).filter(|&n| n <= most).sum();
        out.put(family, name, share(n, all));
    }
    // Against the walls, and guards that stand alone.
    let touching = |i: usize| grid.ring(i).iter().flatten().any(|&k| wall[k]);
    let mut backed = vec![false; things.len()];
    for (i, k) in on.iter().enumerate() {
        if let Some(k) = k {
            backed[*k] |= touching(i);
        }
    }
    out.put(
        family,
        "backed",
        share(backed.iter().filter(|&&b| b).count(), backed.len()),
    );
    let guards = things.iter().filter(|t| t.kind == Kind::Monster).count();
    let alone = (piles.iter())
        .filter(|p| p.len() == 1 && things[p[0]].kind == Kind::Monster)
        .count();
    out.put(family, "guards_alone", share(alone, guards));
    // The empty ground: how far an open cell is from an object.
    let far = distances(grid, |i| on[i].is_some());
    let mut far: Vec<f64> = (0..open.len())
        .filter(|&i| open[i])
        .map(|i| f64::from(far[i].min(99)))
        .collect();
    out.put(family, "empty_50", quantile(&mut far, 0.5));
    out.put(family, "empty_90", quantile(&mut far, 0.9));
    // The distance to a road.
    let road = &map.road[map.level(z)];
    if road.iter().any(|&r| r > 0) {
        let far = distances(grid, |i| road[i] > 0);
        for (name, kinds) in [
            ("mines_road", [Kind::Mine, Kind::Mine]),
            ("treasures_road", [Kind::Treasure, Kind::Building]),
        ] {
            let mut of: Vec<f64> = (things.iter().zip(&places))
                .filter(|(t, _)| kinds.contains(&t.kind))
                .filter_map(|(_, p)| grid.at(p[0], p[1]))
                .map(|i| f64::from(far[i]))
                .collect();
            out.put(Family::Road, name, quantile(&mut of, 0.5));
        }
    }
}

/// The obstacles' number, size and kinds.
fn kinds(out: &mut Out, map: &Canvas, z: i32, per_land: impl Fn(usize) -> Option<f64>) {
    let family = Family::Kind;
    // On land, those with a body.
    let things: Vec<_> = (map.things.iter())
        .filter(|t| t.z == z && t.kind == Kind::Obstacle && !t.body.is_empty())
        .map(|t| (t, t.place()))
        .filter_map(|(t, p)| {
            let at = |v: i32| v.clamp(0, map.side - 1);
            let land = map.land[map.index(at(p[0]), at(p[1]), z)?];
            (land != WATER).then_some((t, p, land))
        })
        .collect();
    out.put(family, "obstacles", per_land(things.len()));
    let cells: usize = things.iter().map(|t| t.0.body.len()).sum();
    for (name, most) in [("size_1", 1), ("size_3", 3), ("size_6", 6)] {
        let n = things.iter().map(|t| t.0.body.len()).filter(|&n| n <= most);
        out.put(family, name, share(n.sum(), cells));
    }
    // On one land, how often two obstacles share their class or their picture.
    let mut classes: BTreeMap<(u8, u32), usize> = BTreeMap::new();
    let mut pictures: BTreeMap<(u8, usize), usize> = BTreeMap::new();
    let mut lands: BTreeMap<u8, usize> = BTreeMap::new();
    for (t, _, land) in &things {
        *classes.entry((*land, t.class)).or_default() += 1;
        *pictures.entry((*land, t.template)).or_default() += 1;
        *lands.entry(*land).or_default() += 1;
    }
    let pairs = |n: &usize| n * n.saturating_sub(1);
    let all: usize = lands.values().map(pairs).sum();
    let anywhere = share(classes.values().map(pairs).sum(), all);
    out.put(family, "class_same", anywhere);
    out.put(
        family,
        "picture_same",
        share(pictures.values().map(pairs).sum(), all),
    );
    // Among those that touch, how much oftener their class.
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); (map.side * map.side) as usize];
    let grid = Grid(map.side);
    let mut touching = BTreeSet::new();
    for (k, (t, _, land)) in things.iter().enumerate() {
        for d in &t.body {
            let Some(i) = grid.at(t.at[0] + d[0], t.at[1] + d[1]) else {
                continue;
            };
            for c in grid.ring(i).into_iter().flatten().chain([i]) {
                let others = on[c].iter().filter(|&&o| o != k && things[o].2 == *land);
                touching.extend(others.map(|&o| (o, k)));
            }
            on[i].push(k);
        }
    }
    let same = (touching.iter())
        .filter(|(a, b)| things[*a].0.class == things[*b].0.class)
        .count();
    let near = share(same, touching.len()).filter(|_| touching.len() >= 30);
    out.put(family, "class_touching", near);
    out.put(
        family,
        "class_clusters",
        near.zip(anywhere).map(|(n, a)| n / a),
    );
}

fn roads(out: &mut Out, map: &Canvas, z: i32, grid: Grid, per_land: impl Fn(usize) -> Option<f64>) {
    let road = &map.road[map.level(z)];
    let river = &map.river[map.level(z)];
    for (name, of) in [("roads", road), ("rivers", river)] {
        let n = of.iter().filter(|&&r| r > 0).count();
        out.put(Family::Road, name, per_land(n));
        if name == "rivers" || n == 0 {
            continue;
        }
        let (mut ends, mut forks, mut bends) = (0, 0, 0);
        for i in (0..of.len()).filter(|&i| of[i] > 0) {
            let ring = grid.ring(i).map(|k| k.is_some_and(|k| of[k] > 0));
            let arms = (0..8).filter(|&k| !ring[k] && ring[(k + 1) % 8]).count();
            ends += usize::from(ring.iter().filter(|&&r| r).count() <= 1);
            bends += usize::from(arms == 2 && !(0..4).any(|k| ring[k] && ring[k + 4]));
            forks += usize::from(arms >= 3);
        }
        out.put(Family::Road, "road_ends", share(ends, n));
        out.put(Family::Road, "road_bends", share(bends, n));
        out.put(Family::Road, "road_forks", share(forks, n));
    }
}

fn histograms(
    map: &Canvas,
    z: i32,
    grid: Grid,
    wall: &[bool],
    cover: &[Cover],
    land: &[u8],
) -> Vec<BTreeMap<u32, u32>> {
    let mut out = vec![BTreeMap::new(); HISTOGRAMS.len()];
    let mut patterns = |k: usize, grid: Grid, wall: &[bool], sea: &[bool], rock: &[bool]| {
        for y in 1..grid.0 - 1 {
            for x in 1..grid.0 - 1 {
                let block = |d: i32| grid.at(x - 1 + d % 3, y - 1 + d / 3).expect("inside");
                if (0..9).any(|d| sea[block(d)]) || (0..9).all(|d| rock[block(d)]) {
                    continue;
                }
                let bits = (0..9).fold(0, |b, d| b | u32::from(wall[block(d)]) << d);
                *out[k].entry(bits).or_default() += 1;
            }
        }
    };
    let sea: Vec<bool> = land.iter().map(|&l| l == WATER).collect();
    let rock: Vec<bool> = land.iter().map(|&l| l == ROCK).collect();
    patterns(0, grid, wall, &sea, &rock);
    let half = Grid(grid.0 / 2);
    let of = |mask: &[bool], least: usize| -> Vec<bool> {
        (0..half.0 * half.0)
            .map(|i| {
                let (x, y) = (2 * (i % half.0), 2 * (i / half.0));
                let four = [[0, 0], [1, 0], [0, 1], [1, 1]];
                let in_it = |d: &&[i32; 2]| mask[grid.at(x + d[0], y + d[1]).expect("inside")];
                four.iter().filter(in_it).count() >= least
            })
            .collect()
    };
    patterns(1, half, &of(wall, 2), &of(&sea, 3), &of(&rock, 4));
    for y in 0..grid.0 - 1 {
        for x in 0..grid.0 - 1 {
            let mut rocks = 0;
            let mut kind = |d: [i32; 2]| {
                let i = grid.at(x + d[0], y + d[1]).expect("inside");
                rocks += usize::from(land[i] == ROCK);
                match cover[i] {
                    _ if land[i] == WATER => 3,
                    Cover::Open => 0,
                    Cover::Wall => 1,
                    Cover::Object => 2,
                }
            };
            let bits = [[0, 0], [1, 0], [0, 1], [1, 1]]
                .iter()
                .fold(0, |b, &d| b << 2 | kind(d));
            if bits != 0xFF && rocks < 4 {
                *out[2].entry(bits).or_default() += 1;
            }
        }
    }
    for t in &map.things {
        if t.z != z || t.kind != Kind::Obstacle || t.body.is_empty() {
            continue;
        }
        let p = t.place().map(|v| v.clamp(0, map.side - 1));
        let i = grid.at(p[0], p[1]).expect("clamped");
        let key = usize::from(land[i]) * CLASSES + t.class as usize % CLASSES;
        *out[3].entry(key as u32).or_default() += 1;
    }
    out
}
