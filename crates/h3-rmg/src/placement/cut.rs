//! A zone's Voronoi cell cut as a polygon in integers: what step 2 fills from the zone's centre
//! before its borders are jagged (RMG-ZON-012, -013), measured.
//!
//! A side of a cell is the line halfway to a neighbour, a corner where two such lines meet. Whether
//! a site cuts a corner off is decided on the exact corner, a ratio of integers, so a cell depends
//! on the sites alone, never on the order they are tried in: an incremental model gives what a
//! fresh one does. A corner is rounded once, to the nearest unit of the map, so the cells of a
//! level share their corners and tile the map without a gap. The map's edges are the lines halfway
//! to the centre's mirror images.
//!
//! The bounds (S the side in units, under 2^15.2): a centre stands on the map and a site less than
//! S off it (step 2's points), so a difference is under 2 S = 2^16.2, a squared distance under
//! 2^33.4, a cross product too, an exact corner's numerators under 2^50.6; only the test of a corner
//! (2^67) needs `i128`. Rounded corners lie on the map: under S from the centre.

use alloc::vec::Vec;

use super::problem::UNIT;

/// A whole of a share or a score, in the model's fixed point: finer than a ten-thousandth by a
/// hundred.
pub const ONE: i64 = 1 << 20;
/// A cell of the map in the unit of [`Cell::area`].
pub const AREA_CELL: i64 = 2 * (UNIT as i64) * (UNIT as i64);
/// The least side, in cells, taken for a common border: step 2's lines are jagged (the lab's
/// tuning).
const BORDER: i64 = 6;
/// The least side, in cells, of any common border at all (RMG-AIM-004).
const TOUCH: i64 = 1;

/// The sites' ids from here on are the map's edges, counterclockwise from the right one.
const EDGES: u16 = u16::MAX - 3;

/// A point cells are cut between: a zone, or one of step 2's points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    /// The zone's index, or from the number of zones on a point's.
    pub id: u16,
    /// Where it stands, in units.
    pub at: [i32; 2],
}

/// The site whose side of the cell around `at` is edge `id` of a map of `side` units: the centre's
/// mirror image. None for another site.
pub fn edge(id: u16, side: i32, at: [i32; 2]) -> Option<Site> {
    let [x, y] = at;
    let at = match id.checked_sub(EDGES)? {
        0 => [2 * side - x, y],
        1 => [x, 2 * side - y],
        2 => [-x, y],
        _ => [x, -y],
    };
    Some(Site { id, at })
}

/// A side of the polygon under the knife, and the corner it ends in, counterclockwise.
#[derive(Debug, Clone, Copy)]
struct Side {
    /// The site seen from the centre, and its distance squared.
    to: [i32; 2],
    far: i64,
    /// The exact corner with the next side: `corner / (2 over)`, `over` above 0.
    corner: [i64; 2],
    over: i64,
    /// The corner to the nearest unit, once `rounded`.
    near: [i32; 2],
    rounded: bool,
    site: u16,
}

/// `a` · `b`: under 2^33.4 for what stands on the map or a site away from it.
fn dot(a: [i32; 2], b: [i32; 2]) -> i64 {
    i64::from(a[0]) * i64::from(b[0]) + i64::from(a[1]) * i64::from(b[1])
}

/// `a` × `b`, above 0 when `b` lies left of `a`.
fn cross(a: [i32; 2], b: [i32; 2]) -> i64 {
    i64::from(a[0]) * i64::from(b[1]) - i64::from(a[1]) * i64::from(b[0])
}

impl Side {
    /// `site`'s side of the cell around `at`.
    fn new(site: &Site, at: [i32; 2]) -> Self {
        let to = [site.at[0] - at[0], site.at[1] - at[1]];
        Self {
            to,
            far: dot(to, to),
            corner: [0; 2],
            over: 1,
            near: [0; 2],
            rounded: false,
            site: site.id,
        }
    }

    /// Ends the side where `next` begins (`next` turns left of it, by less than a half).
    fn end_at(&mut self, next: &Self) {
        let ([ax, ay], [bx, by]) = (self.to, next.to);
        self.corner = [
            self.far * i64::from(by) - next.far * i64::from(ay),
            next.far * i64::from(ax) - self.far * i64::from(bx),
        ];
        self.over = cross(self.to, next.to);
        self.rounded = false;
    }

    /// Whether its corner is nearer to `site` than to the centre.
    fn beyond(&self, site: &Self) -> bool {
        let product = |a: i64, b: i64| i128::from(a) * i128::from(b);
        product(self.corner[0], site.to[0].into()) + product(self.corner[1], site.to[1].into())
            > product(site.far, self.over)
    }
}

/// A corner of a finished cell, and the site across the side that ends in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Corner {
    site: u16,
    /// Seen from the centre, in units.
    at: [i32; 2],
}

/// What the objectives see of a zone, on the model's cells or on a map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shape {
    /// Its land, a cell of the map [`AREA_CELL`].
    pub area: i64,
    /// Its spread, 1 − A² / (2 π I) with I the second moment about its centroid (RMG-AIM-008), of
    /// [`ONE`].
    pub spread: i64,
    /// How likely step 2 leaves it empty since a border's jags reach its centre (RMG-QUIRK-25), of
    /// [`ONE`]: 0 while they reach at most half the way, a whole once they can reach all of it; 0
    /// on a map, which shows it.
    pub risk: i64,
}

/// A zone's cell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cell {
    /// What the objectives see of it.
    pub shape: Shape,
    /// Its box on the map, in units: least x, y, greatest x, y.
    pub bounds: [i32; 4],
    /// The zones it has a border with, of [`BORDER`] cells or more, a bit each.
    pub borders: u128,
    /// Those it has any border with, of [`TOUCH`] or more.
    pub touches: u128,
    /// All zones across its sides.
    zones: u128,
    /// The greatest distance squared of a corner from the centre.
    reach: i64,
    corners: Vec<Corner>,
}

/// Whether a site at `to` from the centre, `far` its distance squared, may be nearer to one of the
/// rounded corners than the centre is; no only when it is nearer to none: a corner is half a unit
/// off at most on both axes. The centre itself, and a site on it, cut nothing.
fn may_cut(mut corners: impl Iterator<Item = [i32; 2]>, to: [i32; 2], far: i64) -> bool {
    let half = (far - i64::from(to[0].abs() + to[1].abs())) >> 1;
    corners.any(|near| dot(near, to) > half)
}

/// The least distance squared of a site that no corner within `reach` can be cut off at: a rounded corner
/// is less than a unit nearer than the exact one, so 2 cells² more than make up for it.
const fn horizon(reach: i64) -> i64 {
    4 * (reach + AREA_CELL)
}

impl Cell {
    /// Whether one of the zones in `gone` is across a side.
    pub fn loses(&self, gone: u128) -> bool {
        self.zones & gone != 0
    }

    /// The sites across its sides, in order, the map's edges among them ([`edge`]).
    pub fn sites(&self) -> impl Iterator<Item = u16> + '_ {
        self.corners.iter().map(|c| c.site)
    }

    /// Whether a site at `to` from the centre may cut the cell; no only when it does not.
    pub fn may_lose_to(&self, to: [i32; 2]) -> bool {
        let far = dot(to, to);
        far < horizon(self.reach) && may_cut(self.corners.iter().map(|c| c.at), to, far)
    }
}

impl Cell {
    /// The area both boxes cover, in square units; 0 or less when they do not overlap.
    pub fn common_box(&self, other: &Self) -> i64 {
        let (p, q) = (self.bounds, other.bounds);
        let [w, h] = [0, 1].map(|k| i64::from(p[k + 2].min(q[k + 2]) - p[k].max(q[k])));
        if w > 0 && h > 0 { w * h } else { 0 }
    }
}

/// Cuts cells, its buffers kept.
#[derive(Debug, Clone, Default)]
pub struct Cutter {
    polygon: Vec<Side>,
    cut: Vec<Side>,
    ring: Vec<Side>,
    /// The common ground of two cells under the knife.
    ground: [Vec<[i32; 2]>; 2],
    /// Per site the round it was last tried in.
    tried: Vec<u32>,
    round: u32,
}

impl Cutter {
    /// For sites below `ids`.
    pub fn new(ids: usize) -> Self {
        Self {
            tried: alloc::vec![0; ids],
            ..Self::default()
        }
    }

    /// Makes the polygon of the sides in `ring`, when they go around the centre in order, once: a
    /// side that others have cut off is dropped from the end or the start, as the sides come sorted.
    /// Whether they do, and close.
    fn close(&mut self) -> bool {
        self.polygon.clear();
        let mut start = 0;
        let lower = |s: &Side| s.to[1] < 0 || (s.to[1] == 0 && s.to[0] < 0);
        let mut turns = 0;
        let Some(mut before) = self.ring.last() else {
            return false;
        };
        for side in &self.ring {
            if cross(before.to, side.to) <= 0 {
                return false;
            }
            turns += u32::from(lower(before) && !lower(side));
            before = side;
        }
        if turns != 1 {
            return false;
        }
        for side in &self.ring {
            while let [.., one, _] = &self.polygon[start..]
                && one.beyond(side)
            {
                self.polygon.pop();
            }
            while let [one, _, ..] = &self.polygon[start..]
                && one.beyond(side)
            {
                start += 1;
            }
            if let Some(last) = self.polygon.last_mut() {
                last.end_at(side);
            }
            self.polygon.push(*side);
        }
        while let [first, _, .., one, _] = &self.polygon[start..]
            && one.beyond(first)
        {
            self.polygon.pop();
        }
        while let [one, _, .., last] = &self.polygon[start..]
            && one.beyond(last)
        {
            start += 1;
        }
        self.polygon.drain(..start);
        let first = self.polygon[0];
        if let Some(last) = self.polygon.last_mut() {
            last.end_at(&first);
        }
        self.polygon.len() > 2 && self.polygon.iter().all(|s| s.over > 0)
    }

    /// Cuts the polygon by `site`'s side; whether it lost anything.
    fn cut(&mut self, site: Side) -> bool {
        let n = self.polygon.len();
        let Some(first) = self.polygon.iter().position(|s| s.beyond(&site)) else {
            return false;
        };
        // The corners cut off are neighbours: from `first` to before `end`, or, when the very first
        // is among them, from `back` before the last around to `end`.
        let more = self.polygon[first + 1..].iter();
        let end = first + 1 + more.take_while(|s| s.beyond(&site)).count();
        let back = if first == 0 {
            let last = self.polygon[end..].iter().rev();
            last.take_while(|s| s.beyond(&site)).count()
        } else {
            0
        };
        // The sides kept: from the one whose end is the first corner kept, around to the one whose
        // end is the first cut off, which keeps its beginning.
        self.cut.clear();
        if back > 0 {
            self.cut.extend_from_slice(&self.polygon[end..=n - back]);
        } else {
            self.cut.extend_from_slice(&self.polygon[end..]);
            self.cut.extend_from_slice(&self.polygon[..=first]);
        }
        let next = self.cut[0];
        if let Some(last) = self.cut.last_mut() {
            last.end_at(&site);
        }
        self.cut.push(site);
        if let Some(last) = self.cut.last_mut() {
            last.end_at(&next);
        }
        core::mem::swap(&mut self.polygon, &mut self.cut);
        true
    }

    /// Rounds the corners not rounded yet; the greatest distance squared of all.
    fn round_corners(&mut self) -> i64 {
        let mut reach = 0;
        for side in &mut self.polygon {
            if !side.rounded {
                let (twice, [x, y]) = (2 * side.over, side.corner);
                side.near = [
                    (x + side.over).div_euclid(twice) as i32,
                    (y + side.over).div_euclid(twice) as i32,
                ];
                side.rounded = true;
            }
            reach = reach.max(dot(side.near, side.near));
        }
        reach
    }

    /// The cell of the centre `at` among `sites` on a map of `side` units, `sizes` the zones' sizes
    /// in cells, `size` the centre's own. `ring`: sites tried first, at best the cell's neighbours
    /// in order, the map's edges ([`edge`]) among them; it changes the time, not the cell. The
    /// centre itself may be among both.
    pub fn cell(
        &mut self,
        side: i32,
        at: [i32; 2],
        size: i32,
        ring: impl Iterator<Item = Site>,
        sites: &[Site],
        sizes: &[i32],
        out: &mut Cell,
    ) {
        self.round += 1;
        let mut edges = [true; 4];
        self.ring.clear();
        for s in ring.filter(|s| s.at != at) {
            match s.id.checked_sub(EDGES) {
                Some(k) => edges[usize::from(k)] = false,
                None => self.tried[usize::from(s.id)] = self.round,
            }
            self.ring.push(Side::new(&s, at));
        }
        if !self.close() {
            // From the whole map on.
            let ring = core::mem::take(&mut self.ring);
            self.ring.extend(
                (EDGES..=u16::MAX)
                    .filter_map(|id| edge(id, side, at))
                    .map(|s| Side::new(&s, at)),
            );
            self.close();
            ring.iter().for_each(|s| {
                self.cut(*s);
            });
            self.ring = ring;
            edges = [false; 4];
        }
        let mut reach = self.round_corners();
        let left = (EDGES..=u16::MAX).zip(edges).filter(|(_, left)| *left);
        let left = left.filter_map(|(id, _)| edge(id, side, at));
        for s in left {
            let s = Side::new(&s, at);
            if s.far < horizon(reach) && self.cut(s) {
                reach = self.round_corners();
            }
        }
        for s in sites {
            let to = [s.at[0] - at[0], s.at[1] - at[1]];
            let far = dot(to, to);
            if far >= horizon(reach) || self.tried[usize::from(s.id)] == self.round {
                continue;
            }
            if may_cut(self.polygon.iter().map(|c| c.near), to, far) && self.cut(Side::new(s, at)) {
                reach = self.round_corners();
            }
        }
        out.reach = reach;
        self.measure(at, size, sizes, out);
    }

    /// The finished polygon's measures.
    // rule: RMG-AIM-008
    fn measure(&self, at: [i32; 2], size: i32, sizes: &[i32], out: &mut Cell) {
        let unit = i64::from(UNIT);
        let square = |cells: i64| (cells * unit) * (cells * unit);
        out.corners.clear();
        (out.borders, out.touches, out.zones) = (0, 0, 0);
        // Twice the area (at most 2^31.4), six times the area's integrals of x and y (2^48.2),
        // twelve times that of x² + y² by 16 (2^61.2).
        let (mut area, mut first, mut second) = (0, [0; 2], 0);
        // The greatest of the borders' reach over the way to the centre, squared, of 2^30.
        let mut jag = 0;
        let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        let own = square(size.into());
        let mut a = self.polygon.last().map_or([0; 2], |s| s.near);
        for s in &self.polygon {
            let b = s.near;
            out.corners.push(Corner {
                site: s.site,
                at: b,
            });
            let along = [b[0] - a[0], b[1] - a[1]];
            let length = dot(along, along);
            if s.site < EDGES {
                let across = sizes.get(usize::from(s.site));
                if across.is_some() {
                    let bit = 1 << s.site;
                    out.zones |= bit;
                    if length >= square(TOUCH) {
                        out.touches |= bit;
                    }
                    if length >= square(BORDER) {
                        out.borders |= bit;
                    }
                }
                // A border's middle moves by up to half its length or half the lesser size (RMG-ZON-012);
                // the way to it is half the way to the site, half a cell at least.
                let other = across.map_or(i64::MAX, |&s| square(s.into()));
                let (moves, way) = (length.min(own).min(other), s.far.max(unit * unit));
                if 4 * moves > way {
                    let share = if moves < way {
                        (moves << 30) / way
                    } else {
                        1 << 30
                    };
                    jag = jag.max(share);
                }
            }
            bounds = [
                bounds[0].min(b[0]),
                bounds[1].min(b[1]),
                bounds[2].max(b[0]),
                bounds[3].max(b[1]),
            ];
            let twice = cross(a, b);
            area += twice;
            first[0] += i64::from(a[0] + b[0]) * twice;
            first[1] += i64::from(a[1] + b[1]) * twice;
            second += (twice >> 4) * (dot(a, a) + dot(a, b) + dot(b, b));
            a = b;
        }
        // A corner's rounding can turn a sliver over; a whole cell of nothing is still nothing.
        let area = area.max(1);
        let [x0, y0, x1, y1] = bounds;
        let [x, y] = at;
        out.bounds = [x + x0, y + y0, x + x1, y + y1];
        // The moment about the centroid, over twice the area: 12 I / (16 × 2 A).
        let about = |v: i64| (v >> 12) * ((v << 8) / area);
        let moment = (second - (about(first[0]) + about(first[1])) * 2 / 3) / area;
        // A² / (2 π I), π being 355 / 113.
        let round = 339 * ONE * area / (11_360 * moment.max(1));
        out.shape = Shape {
            area,
            spread: (ONE - round).max(0),
            risk: (((jag.isqrt() << 1) - (1 << 15)) << 5).clamp(0, ONE),
        };
    }
    /// The area two cells on two levels share, each with its centre, in [`Cell::shape`]'s unit.
    pub fn common(&mut self, [(p, at), (q, there)]: [(&Cell, [i32; 2]); 2]) -> i64 {
        // Seen from the second's centre: under 2^16.2, the products below under 2^34.4 and 2^51.6.
        let [left, cut] = &mut self.ground;
        let off = [at[0] - there[0], at[1] - there[1]];
        left.clear();
        left.extend(
            p.corners
                .iter()
                .map(|c| [c.at[0] + off[0], c.at[1] + off[1]]),
        );
        let mut from = q.corners.last().map_or([0; 2], |c| c.at);
        for corner in &q.corners {
            // What lies left of the side.
            let to = corner.at;
            let side = [to[0] - from[0], to[1] - from[1]];
            let inside = |v: [i32; 2]| cross(side, [v[0] - from[0], v[1] - from[1]]);
            cut.clear();
            let mut u = left.last().copied().unwrap_or_default();
            let mut fu = inside(u);
            for &v in left.iter() {
                let fv = inside(v);
                if (fu >= 0) != (fv >= 0) {
                    let way = |k: usize| i64::from(v[k] - u[k]) * fu / (fu - fv);
                    cut.push([u[0] + way(0) as i32, u[1] + way(1) as i32]);
                }
                if fv >= 0 {
                    cut.push(v);
                }
                (u, fu) = (v, fv);
            }
            core::mem::swap(left, cut);
            from = to;
        }
        let mut a = left.last().copied().unwrap_or_default();
        let twice = |&b: &[i32; 2]| {
            let twice = cross(a, b);
            a = b;
            twice
        };
        left.iter().map(twice).sum()
    }
}
