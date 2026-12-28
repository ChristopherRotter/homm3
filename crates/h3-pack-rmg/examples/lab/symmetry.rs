//! Layouts fair by construction: where the template's graph has an automorphism that takes the
//! players' start zones onto one another, the zones can stand so that a motion of the map (a half
//! turn, a mirror, a quarter turn, a change of levels) takes each to its image. The players then
//! have the same sizes, neighbours and distances, but for step 2's jags. The search moves a zone
//! with its images ([`Symmetry::settle`]), so everything else of it stays.

use h3_rmg::LabInput;

use crate::model::{Layout, Point, Problem, Rng};

/// A motion of the map onto itself: x and y exchanged, then either flipped, the levels exchanged.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Motion {
    turned: bool,
    flip: [bool; 2],
    under: bool,
}

const fn motion(turned: bool, x: bool, y: bool, under: bool) -> Motion {
    Motion {
        turned,
        flip: [x, y],
        under,
    }
}

const HALF: Motion = motion(false, true, true, false);
const MIRROR: Motion = motion(false, true, false, false);
const OTHER: Motion = motion(false, false, true, false);
const DIAGONAL: Motion = motion(true, false, false, false);
const ACROSS: Motion = motion(true, true, true, false);
const QUARTER: Motion = motion(true, true, false, false);
const UNDER: Motion = motion(false, false, false, true);
const UNDER_HALF: Motion = motion(false, true, true, true);
const UNDER_MIRROR: Motion = motion(false, true, false, true);

impl Motion {
    fn of(self, side: f64, [x, y]: Point, level: usize) -> (Point, usize) {
        let mut at = if self.turned { [y, x] } else { [x, y] };
        for (v, flip) in at.iter_mut().zip(self.flip) {
            if flip {
                *v = side - 1.0 - *v;
            }
        }
        (at, if self.under { 1 - level } else { level })
    }

    /// This one after `first`.
    fn after(self, first: Self) -> Self {
        // `first`'s flips pass through this one's exchange of the axes.
        let [x, y] = first.flip;
        let [x, y] = if self.turned { [y, x] } else { [x, y] };
        Self {
            turned: self.turned != first.turned,
            flip: [x != self.flip[0], y != self.flip[1]],
            under: self.under != first.under,
        }
    }

    /// How many zones of a level can be their own image: one at a turn's centre, any on an axis,
    /// none that would change levels.
    fn holds(self, levels: usize, own: usize) -> bool {
        match (self.under, self) {
            (true, _) => own == 0,
            (_, HALF | QUARTER) => own <= levels,
            _ => true,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            HALF => "half turn",
            MIRROR | OTHER => "mirror",
            DIAGONAL | ACROSS => "diagonal mirror",
            QUARTER => "quarter turn",
            UNDER => "levels",
            UNDER_HALF => "levels, half turn",
            UNDER_MIRROR => "levels, mirror",
            _ => "-",
        }
    }
}

type Images = Vec<usize>;

/// A group of the graph's automorphisms, each with its motion of the map; the identity left out.
#[derive(Clone, Debug)]
pub struct Symmetry {
    pub elements: Vec<(Images, Motion)>,
}

impl Symmetry {
    /// The group a few of its elements make.
    fn of(first: &[(Images, Motion)]) -> Self {
        let still = motion(false, false, false, false);
        let mut elements: Vec<(Images, Motion)> = Vec::new();
        let mut next = first.to_vec();
        while let Some(e) = next.pop() {
            if e.1 == still || elements.iter().any(|(_, m)| *m == e.1) {
                continue;
            }
            for (zones, m) in first {
                next.push((e.0.iter().map(|&k| zones[k]).collect(), m.after(e.1)));
            }
            elements.push(e);
        }
        Self { elements }
    }

    /// The zone's images, itself first.
    pub fn orbit(&self, k: usize) -> Vec<usize> {
        let mut out = vec![k];
        for (zones, _) in &self.elements {
            if !out.contains(&zones[k]) {
                out.push(zones[k]);
            }
        }
        out
    }

    /// Zone `k` onto the places its own images leave it (a turn's centre, an axis), its images
    /// where the motions take it.
    pub fn settle(&self, p: &Problem, layout: &mut Layout, k: usize) {
        let (at, level) = (layout.at[k], layout.level[k]);
        let (mut sum, mut n) = (at, 1.0);
        for (_, m) in self.elements.iter().filter(|(zones, _)| zones[k] == k) {
            let (q, _) = m.of(p.side, at, level);
            sum = [sum[0] + q[0], sum[1] + q[1]];
            n += 1.0;
        }
        layout.at[k] = sum.map(|v| v / n);
        for (zones, m) in self.elements.iter().filter(|(zones, _)| zones[k] != k) {
            let (at, level) = m.of(p.side, layout.at[k], level);
            (layout.at[zones[k]], layout.level[zones[k]]) = (at, level);
        }
    }

    /// Whether every zone of the layout may stand on its level.
    pub fn allows(p: &Problem, layout: &Layout) -> bool {
        (layout.level.iter().zip(&p.anywhere)).all(|(&l, &any)| l == 0 || any)
    }

    /// Uniform positions, each orbit on a drawn level it may stand on.
    pub fn random(&self, p: &Problem, rng: &mut Rng) -> Layout {
        let mut out = Layout::random(p, rng);
        for k in 0..p.zones() {
            if self.orbit(k).iter().any(|&o| o < k) {
                continue;
            }
            let first = usize::from(p.levels > 1 && rng.unit() < 0.5);
            for level in [first, 1 - first] {
                out.level[k] = level;
                self.settle(p, &mut out, k);
                if self
                    .orbit(k)
                    .iter()
                    .all(|&o| out.level[o] == 0 || p.anywhere[o])
                {
                    break;
                }
            }
        }
        out
    }

    /// Whether it exchanges the levels.
    pub fn under(&self) -> bool {
        self.elements.iter().any(|(_, m)| m.under)
    }

    /// The motions, for a table.
    pub fn name(&self) -> String {
        let mut names: Vec<&str> = self.elements.iter().map(|(_, m)| m.name()).collect();
        names.dedup();
        names.join(" + ")
    }
}

/// The graph as the automorphisms have to keep it.
struct Graph {
    /// Per zone what its images share: its kind, whether it is a player's, its base size.
    colour: Vec<(u8, i32)>,
    /// Per pair of zones whether a connection joins them.
    joined: Vec<bool>,
    degree: Vec<usize>,
    player: Vec<bool>,
    /// The zones, each connected with one before it where one is; the players' first.
    order: Vec<usize>,
}

impl Graph {
    fn new(p: &Problem, input: &LabInput<'_>) -> Self {
        let n = p.zones();
        let mut joined = vec![false; n * n];
        for &[a, b] in &p.links {
            (joined[a * n + b], joined[b * n + a]) = (true, true);
        }
        let degree = |k: usize| joined[k * n..(k + 1) * n].iter().filter(|j| **j).count();
        let kind = |k: usize| if p.player[k] { 1 } else { 0 };
        let mut order: Vec<usize> = Vec::new();
        let firsts = (0..n).filter(|&k| p.player[k]).chain(0..n);
        for first in firsts {
            if order.contains(&first) {
                continue;
            }
            let mut from = order.len();
            order.push(first);
            while from < order.len() {
                let k = order[from];
                from += 1;
                let more = (0..n).filter(|&o| joined[k * n + o] && !order.contains(&o));
                order.extend(more.collect::<Vec<_>>());
            }
        }
        Self {
            colour: (0..n)
                .map(|k| (kind(k), input.zones[k].base_size))
                .collect(),
            degree: (0..n).map(degree).collect(),
            joined,
            player: p.player.clone(),
            order,
        }
    }
}

/// The search for the automorphisms whose every cycle has one zone or `length`, a player's zone
/// always `length`.
struct Finder<'a> {
    graph: &'a Graph,
    length: usize,
    image: Vec<Option<usize>>,
    of: Vec<Option<usize>>,
    steps: usize,
    found: Vec<Images>,
}

/// The steps of one search and the automorphisms it stops at: a graph of many equal leaves has
/// more than anyone needs.
const STEPS: usize = 200_000;
const FOUND: usize = 64;

impl Finder<'_> {
    fn fits(&self, k: usize, to: usize) -> bool {
        let g = self.graph;
        let n = g.colour.len();
        g.colour[k] == g.colour[to]
            && g.degree[k] == g.degree[to]
            && self.of[to].is_none()
            && (0..n)
                .all(|o| self.image[o].is_none_or(|i| g.joined[k * n + o] == g.joined[to * n + i]))
    }

    /// The zones of the cycle still open that begins at `path[0]`, one more taken each time.
    fn cycle(&mut self, at: usize, path: &mut Vec<usize>) {
        self.steps += 1;
        if self.steps > STEPS || self.found.len() >= FOUND {
            return;
        }
        let last = path[path.len() - 1];
        if path.len() == self.length {
            self.set(last, path[0], |s| s.next(at + 1));
            return;
        }
        for to in 0..self.image.len() {
            if path.contains(&to) || self.image[to].is_some() {
                continue;
            }
            path.push(to);
            self.set(last, to, |s| s.cycle(at, path));
            path.pop();
        }
    }

    fn set(&mut self, k: usize, to: usize, go: impl FnOnce(&mut Self)) {
        if self.fits(k, to) {
            (self.image[k], self.of[to]) = (Some(to), Some(k));
            go(self);
            (self.image[k], self.of[to]) = (None, None);
        }
    }

    fn next(&mut self, mut at: usize) {
        let g = self.graph;
        while at < g.order.len() && self.image[g.order[at]].is_some() {
            at += 1;
        }
        let Some(&k) = g.order.get(at) else {
            let image = self.image.iter().map(|i| i.expect("every zone")).collect();
            self.found.push(image);
            return;
        };
        self.cycle(at, &mut vec![k]);
        if !g.player[k] {
            self.set(k, k, |s| s.next(at + 1));
        }
    }
}

fn automorphisms(graph: &Graph, length: usize) -> Vec<Images> {
    let n = graph.colour.len();
    let mut f = Finder {
        graph,
        length,
        image: vec![None; n],
        of: vec![None; n],
        steps: 0,
        found: Vec::new(),
    };
    f.next(0);
    f.found
}

/// Every symmetry of the case found, those of more elements first: the players in orbits of 4 or
/// of 2.
pub fn symmetries(p: &Problem, input: &LabInput<'_>) -> Vec<Symmetry> {
    let graph = Graph::new(p, input);
    let players = graph.player.iter().filter(|p| **p).count();
    if players < 2 || players % 2 > 0 {
        return Vec::new();
    }
    let holds = |first: &[(Images, Motion)]| {
        let s = Symmetry::of(first);
        let own = |zones: &Images| zones.iter().enumerate().filter(|(k, z)| k == *z).count();
        let fits = (s.elements.iter()).all(|(zones, m)| m.holds(p.levels, own(zones)));
        // Levels its zones may stand on: some start says so.
        let stands = s.elements.iter().all(|(zones, m)| {
            !m.under || (zones.iter().enumerate()).all(|(k, &z)| p.anywhere[k] || p.anywhere[z])
        });
        (fits && stands).then_some(s)
    };
    // The larger groups alone where there are some.
    let mut out = Vec::new();
    let twos = automorphisms(&graph, 2);
    if players % 4 == 0 {
        for z in automorphisms(&graph, 4) {
            out.extend(holds(&[(z, QUARTER)]));
        }
        for (k, a) in twos.iter().enumerate() {
            for b in &twos[k + 1..] {
                let both = |a: &Images, b: &Images| -> Images { a.iter().map(|&k| b[k]).collect() };
                let c = both(a, b);
                if c != both(b, a) || (0..c.len()).any(|k| graph.player[k] && c[k] == k) {
                    continue;
                }
                let mut pairs = vec![(MIRROR, OTHER), (DIAGONAL, ACROSS), (HALF, MIRROR)];
                pairs.push((MIRROR, HALF));
                if p.levels > 1 {
                    pairs.extend([(HALF, UNDER), (UNDER, HALF)]);
                }
                for (m, o) in pairs {
                    out.extend(holds(&[(a.clone(), m), (b.clone(), o)]));
                }
            }
        }
    }
    if !out.is_empty() {
        return out;
    }
    let mut motions = vec![HALF, MIRROR, DIAGONAL];
    if p.levels > 1 {
        motions.extend([UNDER, UNDER_HALF, UNDER_MIRROR]);
    }
    let pairs = twos
        .iter()
        .flat_map(|z| motions.iter().map(move |&m| (z, m)));
    pairs
        .filter_map(|(z, m)| holds(&[(z.clone(), m)]))
        .collect()
}
