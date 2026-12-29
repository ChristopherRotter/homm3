//! The port's integer model (`h3_rmg::integer`, E30 T2c) beside the lab's float one: both read the
//! same layouts, the original's own and `hybrid`'s, on the cases of the census; the tables say how
//! far apart they are, and how each one's word on the connections holds on the map after step 6.
//! `--integer` prints them. `--integer-moves N` plays N moves of one zone on each case with one of
//! the models (`--variants original` the integer one, `input` the float one): for callgrind.

use std::collections::BTreeMap;

use h3_content::Ruleset;
use h3_rmg::integer::{AREA_CELL, Aims, Layout as Whole, Model, ONE, PlacementInput, UNIT};
use h3_rmg::{
    AIMS, GenerateError, LabInput, LabProbe, LayoutMeasure, Objectives, RmgRuleset, SEA_TARGETS,
    StepState, Trace, ZoneGenerator, generate, integer, sea_target,
};

use crate::cases::{Case, SIZES, WATERS, mix, shared_out};
use crate::model::{Cell, Cutter, Layout, Problem, Rng, Tuning, expected, meetings, shared};
use crate::{ORIGINAL_MS, PAIRS_PER_MS, Variant, input, refine};

/// What is compared, in the tables' order.
const NAMES: [&str; 15] = [
    "a cell's area (cells)",
    "a cell's land (cells)",
    "a cell's area (% of itself)",
    "a cell's spread",
    "a cell's risk",
    "a cell's box (cells)",
    "miss",
    "gap",
    "size",
    "worst",
    "spread",
    "levels",
    "no_zone",
    "sea",
    "cost",
];

/// A mean and a greatest distance.
#[derive(Clone, Copy, Default)]
struct Apart {
    n: f64,
    sum: f64,
    most: f64,
}

impl Apart {
    fn add(&mut self, a: f64, b: f64) {
        self.n += 1.0;
        self.sum += (a - b).abs();
        self.most = self.most.max((a - b).abs());
    }

    fn join(&mut self, o: &Self) {
        self.n += o.n;
        self.sum += o.sum;
        self.most = self.most.max(o.most);
    }
}

/// How the models compare on some layouts.
#[derive(Clone, Default)]
struct Row {
    layouts: u32,
    apart: [Apart; NAMES.len()],
    /// The borders and the meetings of the connections, and those the models differ on.
    links: u32,
    differ: u32,
    /// How near to the limit those are, a share of it: 6 cells of border, 100 of common ground.
    verge: Option<f64>,
    /// How near to a tie, in cells, the first point is that one model keeps alone: 0.8 of a
    /// zone's base and the point's size against how far they are apart, or its half-way point
    /// against the map's edge.
    tie: Option<f64>,
}

impl Row {
    fn join(&mut self, o: &Self) {
        self.layouts += o.layouts;
        self.links += o.links;
        self.differ += o.differ;
        self.verge = self.verge.into_iter().chain(o.verge).reduce(f64::max);
        self.tie = self.tie.into_iter().chain(o.tie).reduce(f64::max);
        (self.apart.iter_mut().zip(&o.apart)).for_each(|(a, b)| a.join(b));
    }

    fn print(&self, name: &str) {
        println!(
            "\n**{name}**: {} layouts, {} connections, {} of them met by one model alone\n",
            self.layouts, self.links, self.differ
        );
        if let Some(verge) = self.verge {
            println!("Those are at most {:.3} % from the limit.\n", 100.0 * verge);
        }
        if let Some(tie) = self.tie {
            println!("The points differ, each at most {tie:.5} cells from a tie.\n");
        }
        println!("| quantity | mean distance | greatest |\n|---|---:|---:|");
        for (name, a) in NAMES.iter().zip(&self.apart) {
            println!("| {name} | {:.5} | {:.5} |", a.sum / a.n.max(1.0), a.most);
        }
    }
}

/// The weights of the default preset (decisions 10 and 13), the sea by [`Tuning::kinds`].
pub fn objectives(tuning: &Tuning) -> Objectives {
    let mut weights = [0; AIMS];
    for (o, w) in crate::WEIGHTS {
        weights[o as usize] = w as u16;
    }
    let (sea_chance, normal) = match tuning.kinds > 0.0 {
        true => ((tuning.kinds * 1e4) as u16, (tuning.much * 1e4) as u16),
        false => (10_000, SEA_TARGETS[0]),
    };
    Objectives {
        template: None,
        weights,
        bounds: [None; AIMS],
        sea_chance: [sea_chance, 10_000],
        sea_least: [normal, SEA_TARGETS[1]],
        sea: [normal, SEA_TARGETS[1]],
        gate_room: 60,
        work: 0,
        tries: 1,
        attempts: 1,
        redraws: 0,
        recounts: 0,
        passages_hold: false,
        moves: 0,
        fairness: h3_rmg::Fairness::default(),
        look: None,
    }
}

/// The port's problem for a layout of the lab's.
fn whole(input: &LabInput<'_>, zones: &[ZoneGenerator]) -> integer::Problem {
    let town_types: Vec<i32> = zones.iter().map(|g| g.town_type).collect();
    let input = PlacementInput {
        zones: input.zones,
        connections: input.connections,
        positions: input.positions,
        town_types: &town_types,
        side: input.side,
        levels: input.levels,
        water: input.water,
        partition_units: true,
    };
    integer::Problem::new(&input, sea_target(input.water, SEA_TARGETS))
}

/// A layout as the port holds it, `factor` in 1/256.
fn rounded(layout: &Layout, factor: i32) -> Whole {
    let unit = f64::from(UNIT);
    Whole {
        at: (layout.at.iter())
            .map(|p| p.map(|v| (v * unit).round() as i32))
            .collect(),
        level: layout.level.iter().map(|&l| l as u8).collect(),
        factor,
    }
}

/// The first of `level`'s points that one model keeps alone, by how near to a tie it is
/// ([`Row::tie`]); none when both keep the same.
fn tie(problem: &Problem, floats: &Layout, model: &Model<'_>, level: usize) -> Option<f64> {
    let mut cutter = Cutter::default();
    cutter.cells(
        problem,
        floats,
        Some(level),
        &mut vec![Cell::default(); problem.zones()],
    );
    let unit = f64::from(UNIT);
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    let port: Vec<[f64; 2]> = (model.sites(level))
        .map(|p| p.map(|v| f64::from(v) / unit))
        .collect();
    let same = |(a, b): (&[f64; 2], &[f64; 2])| near(*a, *b) < 0.05;
    let k = cutter
        .sites
        .iter()
        .zip(&port)
        .take_while(|&p| same(p))
        .count();
    // The first difference is one of the two points both came to: the one on the nearer tie.
    let alone = |of: &[[f64; 2]], other: &[[f64; 2]]| {
        of.get(k)
            .copied()
            .filter(|p| !other[k..].iter().any(|q| near(*p, *q) < 0.05))
    };
    let zones = (0..problem.zones()).filter(|&z| floats.level[z] == level);
    // A point's zone is the one it stands two sizes off.
    let own = |p: [f64; 2]| {
        let off = |z: usize| (near(floats.at[z], p) - 2.0 * problem.size[z]).abs();
        zones.clone().min_by(|&a, &b| off(a).total_cmp(&off(b)))
    };
    let of = |p: [f64; 2]| {
        let mine = own(p)?;
        let size = problem.size[mine];
        let apart = |at: [f64; 2], base: f64| (near(at, p) - 0.8 * (base + size)).abs();
        let zone = zones.clone().map(|z| apart(floats.at[z], problem.base[z]));
        let points = if level == 0 {
            zones.clone().count()..k
        } else {
            0..0
        };
        let waters =
            (cutter.sites[points].iter()).filter_map(|&q| Some(apart(q, problem.size[own(q)?])));
        let edges = [0, 1].into_iter().flat_map(|v| {
            let half = (floats.at[mine][v] + p[v]) / 2.0;
            [half.abs(), (half - problem.side).abs()]
        });
        zone.chain(waters).chain(edges).reduce(f64::min)
    };
    [alone(&cutter.sites, &port), alone(&port, &cutter.sites)]
        .into_iter()
        .filter_map(|p| of(p?))
        .reduce(f64::min)
}

/// How much two zones have in common of what a way between them needs, by the floats' cells.
fn common(problem: &Problem, layout: &Layout, cells: &[Cell], [a, b]: [usize; 2]) -> f64 {
    if layout.level[a] != layout.level[b] {
        return shared(&cells[a], &cells[b]) / problem.tuning.ground;
    }
    let off = |v: &[f64; 2], k: usize| (v[0] - layout.at[k][0]).hypot(v[1] - layout.at[k][1]);
    let on: Vec<_> = (cells[a].corners.iter())
        .filter(|v| (off(v, a) - off(v, b)).abs() < 1e-6)
        .collect();
    let border = |p: &[f64; 2], q: &[f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
    on.windows(2).map(|w| border(w[0], w[1])).sum::<f64>() / problem.tuning.border
}

/// Both models on one layout, the float one given the integer one's positions and sizes.
fn compare(
    problem: &mut Problem,
    port: &integer::Problem,
    layout: &Whole,
) -> (Row, Vec<[bool; 2]>, Vec<[bool; 2]>) {
    let unit = f64::from(UNIT);
    let floats = Layout {
        at: layout
            .at
            .iter()
            .map(|p| p.map(|v| f64::from(v) / unit))
            .collect(),
        level: layout.level.iter().map(|&l| usize::from(l)).collect(),
        factor: 1.0,
    };
    let sizes = (0..port.zones())
        .map(|k| f64::from(port.size(k, layout.level[k], layout.factor)))
        .collect();
    let own = std::mem::replace(&mut problem.size, sizes);
    let mut cells: Vec<Cell> = Vec::new();
    // With two levels the cells keep their corners ([`common`]).
    let levels = std::mem::replace(&mut problem.levels, 2);
    Cutter::default().cells(problem, &floats, None, &mut cells);
    problem.levels = levels;
    let model = Model::new(port, layout);
    let tie = (0..problem.levels)
        .filter_map(|l| tie(problem, &floats, &model, l))
        .reduce(f64::max);
    let one = |v: i64| v as f64 / ONE as f64;
    let mut row = Row {
        layouts: 1,
        tie,
        ..Row::default()
    };
    for (a, b) in cells.iter().zip(model.cells()) {
        let area = b.shape.area as f64 / AREA_CELL as f64;
        row.apart[0].add(a.area, area);
        row.apart[1].add(a.land, b.shape.land as f64 / AREA_CELL as f64);
        row.apart[2].add(100.0, 100.0 * area / a.area.max(1e-9));
        row.apart[3].add(a.spread, one(b.shape.spread));
        row.apart[4].add((2.0 * a.risk - 1.0).clamp(0.0, 1.0), one(b.shape.risk));
        for (x, y) in a.bounds.iter().zip(b.bounds) {
            row.apart[5].add(*x, f64::from(y) / unit);
        }
    }
    let (mut e, m) = (expected(problem, &floats, &cells), model.estimate());
    // The port's misses are the square of what is lacking, its distances those of zones that have
    // nothing in common. From 12 cells of a border and 150 of ground on it calls a connection sure.
    let tuning = problem.tuning;
    (problem.tuning.border, problem.tuning.ground) = (12.0, 150.0);
    let links = problem.links.len().max(1) as f64;
    (e.miss, e.apart) = (0.0, 0.0);
    for &[a, b] in &problem.links {
        let part = common(problem, &floats, &cells, [a, b]);
        e.miss += (1.0 - part).max(0.0).powi(2) / links;
        if part == 0.0 {
            let (p, q) = (floats.at[a], floats.at[b]);
            e.apart += (p[0] - q[0]).hypot(p[1] - q[1]) / problem.side / links;
        }
    }
    let two = f64::from(u8::from(problem.levels > 1));
    let wet = f64::from(u8::from(problem.sea.is_some()));
    let cost = (4.0 * (e.miss + e.apart / 2.0)
        + 2.0 * e.size
        + e.worst
        + e.spread
        + two * e.levels
        + e.no_zone
        + e.sea)
        / (9.0 + two + wet)
        + e.risk / 5.0;
    let pairs = [
        (e.miss, one(m.miss.unwrap_or(0))),
        (e.apart, one(m.gap)),
        (e.size, one(m.size)),
        (e.worst, one(m.worst)),
        (e.spread, one(m.spread)),
        (e.levels, one(m.levels.unwrap_or(0))),
        (e.no_zone, one(m.no_zone)),
        (e.sea, one(m.sea.unwrap_or(0))),
        (
            cost,
            one(Aims::new(&objectives(&Tuning::default())).worth(m).cost),
        ),
    ];
    for (apart, (a, b)) in row.apart[6..].iter_mut().zip(pairs) {
        apart.add(a, b);
    }
    let words = meetings(problem, &floats, &cells);
    let port: Vec<[bool; 2]> = (model.meetings().iter())
        .map(|m| [m.across, m.missed == 0])
        .collect();
    row.links = words.len() as u32;
    row.verge = (words.iter().zip(&port).zip(&problem.links))
        .filter(|((a, b), _)| a != b)
        .map(|(_, &link)| (common(problem, &floats, &cells, link) - 1.0).abs())
        .reduce(f64::max);
    row.differ = words.iter().zip(&port).filter(|(a, b)| a != b).count() as u32;
    (problem.size, problem.tuning) = (own, tuning);
    (row, words, port)
}

/// The trace: a variant's layout, both models on it, the map measured at step 6's end.
struct Both {
    variant: Variant,
    work: u64,
    seed: u64,
    /// The layout as the zone generators hold it (whole cells), and as the search left it.
    rows: [Row; 2],
    words: [Vec<[bool; 2]>; 2],
    layout: Option<LayoutMeasure>,
}

impl Trace for Both {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(
        &mut self,
        input: LabInput<'_>,
        zones: &mut [ZoneGenerator],
        _probe: &mut LabProbe<'_>,
    ) {
        let mut problem = Problem::new(&input, zones, Tuning::default());
        let port = whole(&input, zones);
        let factor;
        if self.variant == Variant::Original {
            // Step 1's sizes go with the bases, as the port's do: the factor that gives them.
            let sum = |v: &mut dyn Iterator<Item = i32>| v.map(i64::from).sum::<i64>();
            let size = sum(&mut zones.iter().map(|g| g.size)) * i64::from(UNIT * UNIT);
            factor = (size / sum(&mut port.radius.iter().copied())) as i32;
        } else {
            let from = input::connected(&problem, self.work / 2, self.seed);
            let found = refine::refine(&problem, from, self.work / 2, self.seed);
            factor = (found.factor * f64::from(UNIT)).round() as i32;
            self.rows[1] = compare(&mut problem, &port, &rounded(&found, factor)).0;
            found.write(&problem, zones);
        }
        let layout = rounded(&Layout::of(zones, &problem), factor);
        let (row, floats, port) = compare(&mut problem, &port, &layout);
        self.rows[0] = row;
        self.words = [floats, port];
    }

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            self.layout = LayoutMeasure::new(&state, None);
        }
    }

    fn stop_after(&self) -> Option<u8> {
        Some(6)
    }
}

/// The tables over `cases`.
pub fn report(core: &Ruleset, part: &RmgRuleset, cases: &[(usize, Case)], work: f64) {
    let variants = [
        ("the original's", Variant::Original),
        ("`hybrid`'s", Variant::Hybrid),
    ];
    let outcomes = shared_out(cases, |(_, case)| {
        variants.map(|(_, variant)| {
            let mut both = Both {
                variant,
                work: (work * ORIGINAL_MS[case.size][case.levels] * PAIRS_PER_MS) as u64,
                seed: mix(u64::from(case.seed) << 8 | variant as u64),
                rows: Default::default(),
                words: Default::default(),
                layout: None,
            };
            let end = generate(core, part, &case.settings(), case.seed, &mut both);
            matches!(end, Err(GenerateError::Stopped { .. })).then_some(both)
        })
    });
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    // Per variant and model, one level or two, apart or meeting: all, met on the map, by monoliths.
    let mut ways = [[[[0_u32; 3]; 4]; 2]; 2];
    for ((_, case), outcome) in cases.iter().zip(&outcomes) {
        for (v, both) in outcome.iter().enumerate() {
            let Some(both) = both else { continue };
            let levels = case.levels + 1;
            let mut add = |name: String, row: &Row| {
                let ties = if row.tie.is_some() {
                    ", points on a tie"
                } else {
                    ""
                };
                rows.entry(name + ties).or_default().join(row);
            };
            add(
                format!("0 {} layouts, whole cells", variants[v].0),
                &both.rows[0],
            );
            if both.rows[1].layouts > 0 {
                add(
                    format!("0 {} layouts, as searched", variants[v].0),
                    &both.rows[1],
                );
            }
            add(
                format!("1 {}, {levels}", WATERS[case.water].1),
                &both.rows[0],
            );
            add(format!("2 {}, {levels}", SIZES[case.size].1), &both.rows[0]);
            let Some(layout) = &both.layout else { continue };
            for (words, ways) in both.words.iter().zip(&mut ways[v]) {
                for (c, &[across, meet]) in layout.connections.iter().zip(words) {
                    let way = &mut ways[usize::from(across) * 2 + usize::from(meet)];
                    way[0] += 1;
                    way[1] += u32::from(c.meets);
                    way[2] += u32::from(c.teleported());
                }
            }
        }
    }
    println!("{} cases, work {work}", cases.len());
    for (name, row) in &rows {
        row.print(&name[2..]);
    }
    println!("\n| layouts | model | its word | connections | meet on the map | by monoliths |");
    println!("|---|---|---|---:|---:|---:|");
    for (v, models) in ways.iter().enumerate() {
        for (name, ways) in ["floats", "integers"].iter().zip(models) {
            for (word, [n, meet, teleport]) in [
                "one level, no",
                "one level, yes",
                "two levels, no",
                "two levels, yes",
            ]
            .iter()
            .zip(ways)
            {
                let part = |m: &u32| 100.0 * f64::from(*m) / f64::from((*n).max(1));
                println!(
                    "| {} | {name} | {word} | {n} | {:.2} % | {:.2} % |",
                    variants[v].0,
                    part(meet),
                    part(teleport)
                );
            }
        }
    }
}

/// `moves` small moves of one zone each on every case, seen by one model alone: for callgrind.
struct Moves {
    moves: u32,
    integers: bool,
    seed: u64,
    cells: u64,
    pairs: u64,
}

impl Trace for Moves {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn lay_out(
        &mut self,
        input: LabInput<'_>,
        zones: &mut [ZoneGenerator],
        _probe: &mut LabProbe<'_>,
    ) {
        let mut problem = Problem::new(&input, zones, Tuning::default());
        let port = whole(&input, zones);
        problem.size = (0..port.zones())
            .map(|k| f64::from(port.size(k, 0, UNIT)))
            .collect();
        let mut rng = Rng(self.seed);
        let mut now = input::connected(&problem, 2_000_000, self.seed);
        // The moves, half of them kept, both models' alike.
        let mut walk = Vec::new();
        for _ in 0..self.moves {
            let mut next = now.clone();
            let k = rng.below(problem.zones());
            for v in &mut next.at[k] {
                *v += (rng.unit() + rng.unit() - 1.0) * 0.08 * problem.side;
            }
            next.clamp(&problem);
            let kept = rng.unit() < 0.3;
            walk.push((next.clone(), k, kept));
            if kept {
                now = next;
            }
        }
        let first = walk[0].0.clone();
        let n = problem.zones() as u64;
        self.cells = (walk.iter())
            .map(|(l, k, _)| l.level.iter().filter(|&&v| v == l.level[*k]).count() as u64)
            .sum::<u64>()
            + n;
        self.pairs = if self.integers {
            let first = rounded(&first, UNIT);
            let walk: Vec<(Whole, bool)> = (walk.iter())
                .map(|(l, _, kept)| (rounded(l, UNIT), *kept))
                .collect();
            integers(&port, &first, &walk)
        } else {
            floats(&problem, &first, &walk)
        };
    }

    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}

    fn stop_after(&self) -> Option<u8> {
        Some(1)
    }
}

/// The walk on the port's model.
#[inline(never)]
fn integers(port: &integer::Problem, first: &Whole, walk: &[(Whole, bool)]) -> u64 {
    let mut model = Model::new(port, first);
    let aims = Aims::new(&objectives(&Tuning::default()));
    let mut sum = 0;
    for (layout, kept) in walk {
        model.go(layout);
        sum += aims.worth(model.estimate()).cost;
        if !kept {
            model.back();
        }
    }
    std::hint::black_box(sum);
    model.pairs
}

/// The walk on the lab's, as [`refine`] does it.
#[inline(never)]
fn floats(problem: &Problem, first: &Layout, walk: &[(Layout, usize, bool)]) -> u64 {
    let mut cutter = Cutter::default();
    let mut cells = Vec::new();
    cutter.cells(problem, first, None, &mut cells);
    let mut next = cells.clone();
    let mut sum = 0.0;
    for (layout, k, kept) in walk {
        next.clone_from(&cells);
        cutter.cells(problem, layout, Some(layout.level[*k]), &mut next);
        sum += expected(problem, layout, &next).size;
        if *kept {
            std::mem::swap(&mut cells, &mut next);
        }
    }
    std::hint::black_box(sum);
    cutter.pairs
}

/// The walks over `cases`, one thread.
pub fn moves(
    core: &Ruleset,
    part: &RmgRuleset,
    cases: &[(usize, Case)],
    moves: u32,
    integers: bool,
) {
    let (mut cells, mut pairs) = (0, 0);
    for (_, case) in cases {
        let mut trace = Moves {
            moves,
            integers,
            seed: mix(u64::from(case.seed)),
            cells: 0,
            pairs: 0,
        };
        let _ = generate(core, part, &case.settings(), case.seed, &mut trace);
        cells += trace.cells;
        pairs += trace.pairs;
    }
    println!(
        "{} cases, {moves} moves each: {cells} cells of the levels moved on, {pairs} pairs",
        cases.len()
    );
}
