//! Increment 3's borders: what the lab changes in steps 2 and 3 once a layout is chosen. A variant's
//! name takes them with a `+` (`hybrid+bias+repair`): `input` and `bias` bend the borders on their
//! way toward the zone short of land, by its own shortage or by a flow over all of them; `repair`
//! moves the drawn borders' cells ([`crate::repair`]), `meet` first joins the connected zones that
//! nearly meet, `gate` gives those on two levels common ground; `coast` sizes the islands' land.

use h3_rmg::{LabCell, LabPartition, LabSite, StepState, Water};

use crate::model::Point;
use crate::power;
use crate::repair::{self, Regions};

/// Water's terrain, as a zone generator holds it.
const WATER: i32 = 8;

/// How a border bends on its way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bias {
    #[default]
    None,
    /// The input's: by the two zones' own shortages.
    Input,
    /// By the flow that settles every zone's.
    Flow,
}

/// What a variant changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bias: Bias,
    pub repair: bool,
    pub meet: bool,
    pub gate: bool,
    pub coast: bool,
    /// The underground's rock and the sea brought to a share of their own.
    pub level: bool,
    pub sea: bool,
    /// Step 2's cells a power diagram's ([`crate::power`]).
    pub power: bool,
}

impl Style {
    /// One of the names after a `+`.
    pub fn with(mut self, name: &str) -> Option<Self> {
        match name {
            "input" => self.bias = Bias::Input,
            "bias" => self.bias = Bias::Flow,
            "repair" => self.repair = true,
            "meet" => self.meet = true,
            "gate" => self.gate = true,
            "coast" => self.coast = true,
            "level" => self.level = true,
            "sea" => self.sea = true,
            "power" => self.power = true,
            // All of the drawn cells' own.
            "all" => {
                (self.repair, self.meet, self.gate) = (true, true, true);
                (self.coast, self.level) = (true, true);
            }
            _ => return None,
        }
        Some(self)
    }
}

/// What the borders tune (`--tune b.name=value`).
#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    /// The farthest a bent border's middle goes, a share of its length.
    pub bend: f64,
    /// The sea's share of level 0 to reach, with normal water and with islands, and the most of
    /// the underground left rock.
    pub sea: [f64; 2],
    pub rock: f64,
    pub repair: repair::Tuning,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            bend: 0.25,
            sea: [0.2, 0.5],
            rock: 0.25,
            repair: repair::Tuning::default(),
        }
    }
}

impl Tuning {
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        let r = &mut self.repair;
        *match name {
            "bend" | "rock" | "sea" | "islands" => {
                *match name {
                    "bend" => &mut self.bend,
                    "rock" => &mut self.rock,
                    "sea" => &mut self.sea[0],
                    _ => &mut self.sea[1],
                } = value;
                return Some(());
            }
            "contact" => &mut r.contact,
            "gap" => &mut r.gap,
            "ground" => &mut r.ground,
            "shift" => &mut r.shift,
            "noise" => &mut r.noise,
            "lattice" => &mut r.lattice,
            "tension" => &mut r.tension,
            "rounds" => &mut r.rounds,
            _ => return None,
        } = value as i64;
        Some(())
    }
}

/// A connection's zones after step 2, for the tables: whether on two levels, and their common
/// border in cell sides or their common ground in cells.
pub type Contact = (bool, i64);

/// The hooks' state over one map.
#[derive(Default)]
pub struct Borders {
    pub style: Style,
    pub tuning: Tuning,
    pub seed: u64,
    /// The level's flow: per pair of zone generators (the last the points without zone) how many
    /// cells deep the first gives to the second.
    depth: Vec<f64>,
    regions: usize,
    /// What level 0's zones ask for and have, for level 1's land.
    level_0: [i64; 2],
    /// The site pairs the power diagram looked at.
    pub pairs: u64,
    /// The underground's points without zone on the map.
    points: Vec<[i32; 2]>,
    /// Step 2's connections of the template on one level, for step 3.
    pub contacts: Vec<Contact>,
    /// The work, in cells looked at, and the cells moved.
    pub looked: u64,
    pub moved: u64,
}

/// Whether zone generator `k` is the template's.
fn own(input: &LabPartition<'_>, k: usize) -> bool {
    input.gens.get(k).is_some_and(|g| g.terrain != WATER)
}

/// The template's zones on level `z`: what they ask for in all, and the cells they have.
fn asked(input: &LabPartition<'_>, z: i32, size: &[i64]) -> [i64; 2] {
    let here = |k: &usize| own(input, *k) && input.gens[*k].position[2] == z;
    let share = |k: usize| i64::from(input.zones[input.gens[k].zone].base_size.max(1)).pow(2);
    (0..size.len())
        .filter(here)
        .fold([0; 2], |[s, l], k| [s + share(k), l + size[k]])
}

/// Each region's cells on level `z`: the template's zones their shares of `land` (none: of what
/// they have), the others what they have, in the same parts of the rest.
fn targets(input: &LabPartition<'_>, z: i32, size: &[i64], land: Option<i64>) -> Vec<i64> {
    let here = |k: usize| own(input, k) && input.gens[k].position[2] == z;
    let share = |k: usize| i64::from(input.zones[input.gens[k].zone].base_size.max(1)).pow(2);
    let zones: Vec<usize> = (0..size.len()).filter(|&k| here(k)).collect();
    let now: i64 = zones.iter().map(|&k| size[k]).sum();
    let all: i64 = size.iter().sum();
    let land = land.filter(|_| all > now).unwrap_or(now);
    let of: i64 = zones.iter().map(|&k| share(k)).sum();
    let mut out = size.to_vec();
    // The rounding carried on, so the shares sum to the land.
    let (mut before, mut taken) = (0, 0);
    for &k in &zones {
        before += share(k);
        let upto = (2 * land * before + of) / (2 * of);
        out[k] = upto - taken;
        taken = upto;
    }
    let (mut before, mut taken) = (0, 0);
    for k in (0..size.len()).filter(|&k| !here(k)) {
        before += size[k];
        let upto = before * (all - land) / (all - now).max(1);
        out[k] = upto - taken;
        taken = upto;
    }
    out
}

impl Borders {
    pub fn new(style: Style, tuning: Tuning, seed: u64) -> Self {
        Self {
            style,
            tuning,
            seed,
            ..Self::default()
        }
    }

    /// The level's flow, from the cells nearest each site.
    pub fn sites(&mut self, input: &LabPartition<'_>, sites: &[LabSite]) -> Vec<i64> {
        self.depth.clear();
        let first = sites.iter().find_map(|s| s.zone);
        let Some(z) = first.map(|k| input.gens[k].position[2]) else {
            return Vec::new();
        };
        let on = |p: [i32; 2]| p.iter().all(|v| (0..input.side).contains(v));
        if z == 1 {
            let none = sites.iter().filter(|s| s.zone.is_none() && on(s.at));
            self.points = none.map(|s| s.at).collect();
        }
        if self.style.power {
            return self.weigh(input, z, sites);
        }
        if self.style.bias == Bias::None {
            return Vec::new();
        }
        let side = i64::from(input.side);
        let mut owner = Vec::with_capacity((side * side) as usize);
        for y in 0..input.side {
            for x in 0..input.side {
                let far = |s: &LabSite| (s.at[0] - x).pow(2) + (s.at[1] - y).pow(2);
                let nearest = sites.iter().min_by_key(|s| (far(s), s.zone, s.at));
                let zone = nearest.and_then(|s| s.zone);
                owner.push(zone.map_or(0xFF, |k| k as u8));
            }
        }
        let regions = Regions::new(side, input.gens.len(), owner, self.seed);
        let target = targets(input, z, &regions.size, None);
        let n = regions.n;
        self.regions = n;
        self.depth = vec![0.0; n * n];
        match self.style.bias {
            Bias::None => {}
            Bias::Input => {
                let short: Vec<f64> = (0..n)
                    .map(|k| (target[k] - regions.size[k]) as f64 / target[k].max(1) as f64)
                    .map(|v| v.clamp(-1.0, 1.0))
                    .collect();
                for a in 0..n {
                    for b in 0..n {
                        self.depth[a * n + b] = short[b] - short[a];
                    }
                }
            }
            Bias::Flow => {
                let open = |a: usize, b: usize| own(input, a) || own(input, b);
                for (a, b, f) in regions.flow(&target, open) {
                    let deep = f as f64 / regions.common(a, b) as f64;
                    self.depth[a * n + b] = deep;
                    self.depth[b * n + a] = -deep;
                }
            }
        }
        Vec::new()
    }

    /// The weights that give the level's zones their targets, the sites without zone and the
    /// water's the same part of the rest each.
    fn weigh(&mut self, input: &LabPartition<'_>, z: i32, sites: &[LabSite]) -> Vec<i64> {
        let side = f64::from(input.side);
        let at: Vec<Point> = sites
            .iter()
            .map(|s| s.at.map(|v| f64::from(v) + 0.5))
            .collect();
        let mut weights = vec![0.0; at.len()];
        let now = power::cells(side, &at, &weights, &mut self.pairs);
        // As regions: the zone generators', then the points without zone together.
        let n = input.gens.len() + 1;
        let region = |s: &LabSite| s.zone.unwrap_or(n - 1);
        let mut size = vec![0.0; n];
        for (s, c) in sites.iter().zip(&now) {
            size[region(s)] += c.area;
        }
        let whole = i64::from(input.side * input.side);
        let mut cells: Vec<i64> = size.iter().map(|v| v.round() as i64).collect();
        cells[n - 1] += whole - cells.iter().sum::<i64>();
        if z == 0 {
            self.level_0 = asked(input, 0, &cells);
        }
        let below = (z == 1).then(|| asked(input, 1, &cells));
        let lands = self.lands(input, whole, self.level_0, below);
        let land = lands[z as usize];
        let target = targets(input, z, &cells, land);
        let want: Vec<f64> = (sites.iter().zip(&now))
            .map(|(s, c)| {
                let k = region(s);
                target[k] as f64 * c.area / size[k].max(1e-9)
            })
            .collect();
        power::solve(side, &at, &want, &mut weights, 20, &mut self.pairs);
        weights.iter().map(|w| w.round() as i64).collect()
    }

    pub fn bend(&self, (a, b): (usize, Option<usize>), ends: [[i32; 2]; 2]) -> i32 {
        if self.depth.is_empty() {
            return 0;
        }
        let n = self.regions;
        let depth = self.depth[a * n + b.map_or(n - 1, |b| b.min(n - 1))];
        let [dx, dy] = [0, 1].map(|k| f64::from(ends[1][k] - ends[0][k]));
        let length = (dx * dx + dy * dy).sqrt();
        let bend = match self.style.bias {
            Bias::None => 0.0,
            // The input's: 0.67 of the net shortage, at most half, of half the length.
            Bias::Input => -(depth * 0.67).clamp(-0.5, 0.5) * length / 2.0,
            // A parabola holds two thirds of its sagitta times its chord.
            Bias::Flow => {
                let sagitta = -1.5 * depth * (dx.abs() + dy.abs()) / length.max(1.0);
                sagitta.clamp(-self.tuning.bend * length, self.tuning.bend * length)
            }
        };
        (16.0 * bend).round() as i32
    }

    pub fn redraw(&mut self, input: &LabPartition<'_>, cells: &mut [LabCell]) {
        match input.step {
            2 => self.partition(input, cells),
            _ if self.style.coast => self.coast(input, cells),
            _ => {}
        }
    }

    /// Step 2's cells, level by level.
    fn partition(&mut self, input: &LabPartition<'_>, cells: &mut [LabCell]) {
        let area = (input.side * input.side) as usize;
        let level = |z: usize| z * area..(z + 1) * area;
        let mut levels: Vec<Regions> = (0..input.levels as usize)
            .map(|z| {
                let owner = cells[level(z)].iter().map(|c| c.zone).collect();
                let seed = self.seed ^ (z as u64) << 48;
                Regions::new(i64::from(input.side), input.gens.len(), owner, seed)
            })
            .collect();
        let of = |k: usize| input.gens[k].position[2] as usize;
        let tuning = self.tuning.repair;
        // The connections step 6 makes a way for, the template's first.
        let links: Vec<[usize; 2]> = (input.connections.iter())
            .filter(|c| !c.created && c.zones[0] != c.zones[1])
            .map(|c| c.zones)
            .collect();
        let hold = |levels: &mut Vec<Regions>, [a, b]: [usize; 2]| {
            if of(a) == of(b) {
                let r = &mut levels[of(a)];
                let need = if own(input, a) && own(input, b) {
                    tuning.contact
                } else {
                    2 * tuning.contact
                };
                r.ask(a, b, need.min(r.common(a, b)));
            }
        };
        let any = self.style
            != Style {
                bias: self.style.bias,
                ..Style::default()
            };
        if any {
            for (z, r) in levels.iter_mut().enumerate() {
                let points: Vec<usize> = (self.points.iter())
                    .filter(|_| z == 1)
                    .map(|p| (p[1] * input.side + p[0]) as usize)
                    .collect();
                let centres: Vec<(usize, [i64; 2])> = (0..input.gens.len())
                    .filter(|&k| own(input, k) && of(k) == z)
                    .map(|k| (k, [0, 1].map(|i| i64::from(input.gens[k].position[i]))))
                    .collect();
                r.tidy(&points, &centres);
            }
            links.iter().for_each(|&l| hold(&mut levels, l));
        }
        let template = |&&[a, b]: &&[usize; 2]| own(input, a) && own(input, b);
        // The sizes first, so what a connection takes after it moves little back.
        self.balance(input, &mut levels);
        if self.style.meet {
            for &[a, b] in links.iter().filter(template) {
                if of(a) == of(b) {
                    levels[of(a)].join(&tuning, a, b);
                    hold(&mut levels, [a, b]);
                }
            }
        }
        if self.style.gate
            && let [p, q] = &mut levels[..]
        {
            for &[a, b] in links.iter().filter(template) {
                match (of(a), of(b)) {
                    (0, 1) => repair::overlap(p, q, &tuning, a, b),
                    (1, 0) => repair::overlap(p, q, &tuning, b, a),
                    _ => true,
                };
            }
        }
        if self.style.meet || self.style.gate {
            self.balance(input, &mut levels);
        }
        self.contacts = (links.iter().filter(template))
            .map(|&[a, b]| {
                if of(a) == of(b) {
                    return (false, levels[of(a)].common(a, b));
                }
                let (p, q) = (&levels[of(a)].owner, &levels[of(b)].owner);
                let both = |c: &usize| usize::from(p[*c]) == a && usize::from(q[*c]) == b;
                (true, (0..area).filter(both).count() as i64)
            })
            .collect();
        for (z, r) in levels.iter().enumerate() {
            self.looked += r.looked;
            self.moved += r.moved;
            for (cell, &owner) in cells[level(z)].iter_mut().zip(&r.owner) {
                if cell.zone != owner {
                    cell.zone = owner;
                    cell.land = owner != 0xFF && (z == 1 || input.water != Water::Islands);
                }
            }
        }
    }

    /// Every level's zones brought to their targets.
    fn balance(&self, input: &LabPartition<'_>, levels: &mut [Regions]) {
        if !self.style.repair {
            return;
        }
        let whole = i64::from(input.side * input.side);
        let level_0 = asked(input, 0, &levels[0].size);
        let below = levels.get(1).map(|r| asked(input, 1, &r.size));
        let lands = self.lands(input, whole, level_0, below);
        for (z, r) in levels.iter_mut().enumerate() {
            let target = targets(input, z as i32, &r.size, lands[z]);
            let open = |a: usize, b: usize| own(input, a) || own(input, b);
            r.balance(&self.tuning.repair, &target, open);
        }
    }

    /// The land each level's zones are to have together (none: what they have), of `whole` cells,
    /// from what they ask for and have.
    fn lands(
        &self,
        input: &LabPartition<'_>,
        whole: i64,
        [asked_0, land_0]: [i64; 2],
        below: Option<[i64; 2]>,
    ) -> [Option<i64>; 2] {
        let part = |share: f64| (whole as f64 * share) as i64;
        let [sea, isles] = self.tuning.sea;
        let first = (self.style.sea && input.water == Water::Normal).then(|| part(1.0 - sea));
        // What level 0 ends with; the islands' coasts come later.
        let land_0 = match input.water {
            Water::Islands if self.style.sea => part(1.0 - isles),
            Water::Islands => land_0 * 2 / 3,
            _ => first.unwrap_or(land_0),
        };
        let second = below.filter(|_| self.style.level).map(|[asked_1, _]| {
            let even = asked_1 * land_0 / asked_0.max(1);
            even.clamp(part(1.0 - self.tuning.rock), whole - whole / 200)
        });
        [first, second]
    }

    /// Step 3's islands, each grown or worn down to its share of their land within its zone.
    fn coast(&mut self, input: &LabPartition<'_>, cells: &mut [LabCell]) {
        let area = (input.side * input.side) as usize;
        let cells = &mut cells[..area];
        let lands = |c: &LabCell| if c.land { c.zone } else { 0xFF };
        let owner: Vec<u8> = cells.iter().map(lands).collect();
        let mut r = Regions::new(i64::from(input.side), input.gens.len(), owner, self.seed);
        // A cell two or more from another zone is its zone's to make land of.
        let side = i64::from(input.side);
        let fence = (0..area as i64).map(|c| {
            let zone = cells[c as usize].zone;
            let (x, y) = (c % side, c / side);
            let inside = (y - 2..=y + 2).all(|v| {
                (x - 2..=x + 2).all(|u| {
                    let on = (0..side).contains(&u) && (0..side).contains(&v);
                    !on || cells[(v * side + u) as usize].zone == zone
                })
            });
            if inside { zone } else { 0xFF }
        });
        r.fence = Some(fence.collect());
        let land = (area as f64 * (1.0 - self.tuning.sea[1])) as i64;
        let target = targets(input, 0, &r.size, self.style.sea.then_some(land));
        let sea = r.n - 1;
        let tuning = self.tuning.repair;
        for _ in 0..2 {
            let lines = r.lines();
            for k in (0..sea).filter(|&k| own(input, k) && input.gens[k].position[2] == 0) {
                let more = target[k] - r.size[k];
                let pair = if more > 0 { (sea, k) } else { (k, sea) };
                if let Some(line) = lines.get(&pair) {
                    r.shift(&tuning, pair, more.abs(), line);
                }
            }
        }
        self.looked += r.looked;
        self.moved += r.moved;
        for (cell, &owner) in cells.iter_mut().zip(&r.owner) {
            cell.land = owner != 0xFF;
        }
    }
}

/// How rough a map's zone borders are: their length in cell sides over the length read on each
/// fourth and each eighth cell, the share of corners on them (0 a straight line, 1 a staircase),
/// the zones' cells in % that no 3 × 3 of their zone holds (strands and spikes), and those of them
/// in runs of eight and more (strands).
pub fn roughness(state: &StepState<'_>) -> [f64; 5] {
    let (w, h, levels) = state.cells.size();
    let zone = |x: i32, y: i32, z: i32| state.cells.get(x, y, z).map(|c| c.zone_byte());
    let length = |step: i32| {
        let mut sum = 0;
        for z in 0..levels {
            for y in (step / 2..h).step_by(step as usize) {
                for x in (step / 2..w).step_by(step as usize) {
                    for near in [zone(x + step, y, z), zone(x, y + step, z)] {
                        sum += i32::from(near.is_some_and(|n| Some(n) != zone(x, y, z)));
                    }
                }
            }
        }
        f64::from(sum * step)
    };
    let (mut turns, mut sides) = (0, 0);
    for z in 0..levels {
        for y in 0..h - 1 {
            for x in 0..w - 1 {
                let [a, b, c, d] =
                    [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(u, v)| zone(x + u, y + v, z));
                let cut = [a != b, b != c, c != d, d != a];
                if cut.iter().filter(|&&c| c).count() == 2 {
                    sides += 1;
                    turns += i32::from(cut[0] != cut[2]);
                }
            }
        }
    }
    let mut thin: Vec<[i32; 3]> = Vec::new();
    let mut all = 0;
    for z in 0..levels {
        for y in 0..h {
            for x in 0..w {
                let own = zone(x, y, z);
                if own == Some(0xFF) {
                    continue;
                }
                all += 1;
                // Off the map counts as the zone's.
                let full = |cx: i32, cy: i32| {
                    (cy - 1..=cy + 1).all(|v| {
                        (cx - 1..=cx + 1).all(|u| zone(u, v, z).is_none_or(|o| Some(o) == own))
                    })
                };
                let held = (y - 1..=y + 1).any(|v| (x - 1..=x + 1).any(|u| full(u, v)));
                if !held {
                    thin.push([z, y, x]);
                }
            }
        }
    }
    let (spikes, mut strands) = (thin.len() as f64, 0);
    let mut left: std::collections::BTreeSet<[i32; 3]> = thin.into_iter().collect();
    while let Some(first) = left.pop_first() {
        let (own, mut run) = (zone(first[2], first[1], first[0]), vec![first]);
        let mut k = 0;
        while k < run.len() {
            let [z, y, x] = run[k];
            k += 1;
            for v in y - 1..=y + 1 {
                for u in x - 1..=x + 1 {
                    if zone(u, v, z) == own && left.remove(&[z, v, u]) {
                        run.push([z, v, u]);
                    }
                }
            }
        }
        strands += if run.len() >= 8 { run.len() } else { 0 };
    }
    let one = length(1).max(1.0);
    [
        one / length(4).max(1.0),
        one / length(8).max(1.0),
        f64::from(turns) / f64::from(sides.max(1)),
        100.0 * spikes / f64::from(all.max(1)),
        100.0 * strands as f64 / f64::from(all.max(1)),
    ]
}
