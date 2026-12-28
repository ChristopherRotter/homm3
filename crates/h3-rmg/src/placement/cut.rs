//! A zone's Voronoi cell cut as a polygon in integers: what step 2 fills from the zone's centre
//! before its borders are jagged (RMG-ZON-012, -013), measured.
//!
//! A side of a cell is the line halfway to a neighbour, a corner where two such lines meet. Whether
//! a site cuts a corner off is decided on the exact corner, a ratio of integers, so a cell hangs on
//! the sites alone, never on the order they are tried in: a model that cuts only the cells a move
//! touches says what a fresh one does. A corner is rounded once, to the nearest unit of the map,
//! so the cells of a level share their corners and tile the map without a gap. The map's edges are
//! the lines halfway to the centre's mirror images.
//!
//! The bounds (S the side in units, under 2^15.2): a centre stands on the map and a site less than
//! S off it (step 2's points), so a difference is under 2 S = 2^16.2, a squared distance or a cross
//! product under 2^33.4, an exact corner's numerators under 2^50.6. Only the test of a corner
//! (2^67) needs `i128`. A finished cell's corners lie on the map, under S from the centre; until its
//! edges are cut one may lie far off ([`FAR`]).

use alloc::vec::Vec;
use core::cmp::Ordering;

use super::problem::UNIT;
use crate::settings::Water;

/// A whole of a share or a score in the model's fixed point, a hundred times finer than a
/// ten-thousandth.
pub const ONE: i64 = 1 << 20;
/// A cell of the map in the unit of [`Shape::area`]: areas are kept doubled.
pub const AREA_CELL: i64 = 2 * square(1);
/// Further off a centre than any point of the map, in units.
const FAR: i64 = 1 << 17;
/// The least side, in cells, of any common border at all (RMG-AIM-004).
const TOUCH: i64 = 1;

/// The land step 3 makes of a cell on level 0, in fifths of a square unit doubled per unit of
/// length: with normal water it grows by 1.6 cells over its coast with step 2's points, as the
/// border's jags and the painter fill the water between them. An island (RMG-TER-002) keeps 9 / 16
/// of its cell, more where the corners are near: 2.9 cells per cell of its perimeter, less 150 (the
/// lab's fits, E30 T2a).
const GROWTH: i64 = 5 * 2 * UNIT as i64 * 16 / 10;
const ISLAND: i64 = 5 * 2 * UNIT as i64 * 29 / 10;
const ISLAND_LESS: i64 = 150;

/// The square of a length in cells, in square units.
const fn square(cells: i64) -> i64 {
    let units = cells * UNIT as i64;
    units * units
}

/// `a` · `b`. Products of `i32` fit, and so does the sum of two.
fn dot(a: [i32; 2], b: [i32; 2]) -> i64 {
    let by = |k: usize| i64::from(a[k]) * i64::from(b[k]);
    by(0).wrapping_add(by(1))
}

/// `a` × `b`, above 0 when `b` lies left of `a`.
fn cross(a: [i32; 2], b: [i32; 2]) -> i64 {
    let by = |k: usize, l: usize| i64::from(a[k]) * i64::from(b[l]);
    by(0, 1).wrapping_sub(by(1, 0))
}

fn minus(a: [i32; 2], b: [i32; 2]) -> [i32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

/// A point cells are cut between: a zone, one of step 2's points, or a map edge as the centre's
/// mirror image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site {
    /// The zones by their index, then the points, then the edges.
    pub id: u16,
    /// Where it stands, in units.
    pub at: [i32; 2],
}

/// Edge `k` of a map of `side` units, counterclockwise from the right one, as a site seen from a
/// centre at `at`: the centre's mirror image and its distance squared. A centre on an edge is its
/// own image; the way out stands for it.
fn edge(k: u16, side: i32, [x, y]: [i32; 2]) -> ([i32; 2], i64) {
    let off = match k {
        0 => side - x,
        1 => side - y,
        2 => x,
        _ => y,
    };
    let out = (2 * off).max(1);
    let to = match k {
        0 => [out, 0],
        1 => [0, out],
        2 => [-out, 0],
        _ => [0, -out],
    };
    (to, 4 * i64::from(off) * i64::from(off))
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

impl Side {
    /// `site`'s side of the cell around `at`.
    fn new(site: Site, at: [i32; 2]) -> Self {
        let to = minus(site.at, at);
        Self::at(site.id, to, dot(to, to))
    }

    /// The side of a site at `to`, `far` its distance squared.
    fn at(site: u16, to: [i32; 2], far: i64) -> Self {
        Self {
            to,
            far,
            corner: [0; 2],
            over: 1,
            near: [0; 2],
            rounded: false,
            site,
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

    /// Its corner against the side of `site`: greater when it is nearer to `site` than to the
    /// centre, equal on the line between them.
    fn against(&self, site: &Self) -> Ordering {
        let product = |a: i64, b: i64| i128::from(a) * i128::from(b);
        let along = product(self.corner[0], site.to[0].into());
        let up = product(self.corner[1], site.to[1].into());
        (along + up).cmp(&product(site.far, self.over))
    }

    /// Whether the side of `site` cuts its corner off or runs through it. A side that would end
    /// where it begins goes, so three lines through one point leave the same cell in any order.
    fn ends_at(&self, site: &Self) -> bool {
        self.against(site).is_ge()
    }
}

/// What the objectives see of a zone, on the model's cells or on a map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Shape {
    /// Its cells, one of the map [`AREA_CELL`].
    pub area: i64,
    /// The land step 3 makes of them, in the same unit: on the model's cells about, more than its
    /// cells with normal water, less with islands ([`Level::water`]).
    pub land: i64,
    /// Its spread, 1 − A² / (2 π I) with I the second moment about its centroid (RMG-AIM-008), of
    /// [`ONE`].
    pub spread: i64,
    /// How likely step 2 leaves it empty since a border's jags reach its centre (RMG-QUIRK-25), of
    /// [`ONE`]: 0 while they reach at most half the way, a whole once they can reach all of it; 0
    /// on a map, which shows it.
    pub risk: i64,
    /// Where its centroid is, in units.
    pub middle: [i32; 2],
}

/// A corner of a finished cell, and the site across the side that ends in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Corner {
    site: u16,
    /// Seen from the centre, in units.
    at: [i32; 2],
}

/// A zone's cell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cell {
    /// What the objectives see of it.
    pub shape: Shape,
    /// Its box on the map, in units: least x, y, greatest x, y.
    pub bounds: [i32; 4],
    /// The zones it has any border with, of a cell or more, a bit each.
    pub touches: u128,
    /// All zones across its sides.
    zones: u128,
    /// The greatest distance squared of a corner from the centre.
    reach: i64,
    corners: Vec<Corner>,
}

/// The least distance squared of a site that no corner within `reach` can be nearer to than to the
/// centre: twice the corner's, whose rounding is less than a unit, 2 cells² more than made up for.
const fn horizon(reach: i64) -> i64 {
    4 * (reach + AREA_CELL)
}

/// Whether a site at `to` from the centre, `far` its distance squared, may be as near to one of the
/// rounded corners as the centre is; no only when it is nearer to none and on no neighbour's spot
/// ([`Cutter::cut`]): a corner is half a unit off at most on both axes. The centre itself, and a site on it, cut nothing.
fn may_cut(mut corners: impl Iterator<Item = [i32; 2]>, to: [i32; 2], far: i64) -> bool {
    let half = (far - i64::from(to[0].abs() + to[1].abs())) >> 1;
    corners.any(|near| dot(near, to) >= half)
}

impl Cell {
    /// Whether one of the zones in `gone` is across a side.
    pub fn loses(&self, gone: u128) -> bool {
        self.zones & gone != 0
    }

    /// Whether one of the sites across its sides is among the `gone`.
    pub fn loses_site(&self, gone: impl Fn(u16) -> bool) -> bool {
        self.corners.iter().any(|c| gone(c.site))
    }

    /// Whether a site at `to` from the centre may cut the cell; no only when it does not.
    pub fn may_lose_to(&self, to: [i32; 2]) -> bool {
        let far = dot(to, to);
        far < horizon(self.reach) && may_cut(self.corners.iter().map(|c| c.at), to, far)
    }

    /// The length of its side with `zone`, in units; 0 without one.
    pub fn border(&self, zone: u8) -> i64 {
        let Some(k) = self.corners.iter().position(|c| c.site == zone.into()) else {
            return 0;
        };
        let before = k.checked_sub(1).unwrap_or(self.corners.len() - 1);
        let along = minus(self.corners[k].at, self.corners[before].at);
        dot(along, along).isqrt()
    }

    /// The area both boxes cover, in square units; 0 when they do not overlap.
    pub fn common_box(&self, other: &Self) -> i64 {
        let (p, q) = (self.bounds, other.bounds);
        let [w, h] = [0, 1].map(|k| i64::from(p[k + 2].min(q[k + 2]) - p[k].max(q[k])));
        w.max(0) * h.max(0)
    }
}

/// What a level's cells are cut from.
#[derive(Debug, Clone, Copy)]
pub struct Level<'a> {
    /// The map's side, in units.
    pub side: i32,
    /// The level's zones and points.
    pub sites: &'a [Site],
    /// Every zone's size, in cells.
    pub sizes: &'a [i32],
    /// The map's water on level 0, none on level 1.
    pub water: Water,
}

/// Cuts cells, its buffers kept.
#[derive(Debug, Clone, Default)]
pub struct Cutter {
    /// The map's edges' ids from here on, counterclockwise from the right one.
    edges: u16,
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
    /// For zones and points of ids below `ids`.
    pub fn new(ids: usize) -> Self {
        Self {
            edges: ids as u16,
            tried: alloc::vec![0; ids + 4],
            ..Self::default()
        }
    }

    /// Makes the polygon of the sides in `ring`, when they go around the centre in order, once;
    /// whether they do. A side the later ones cut off goes from the end or the start, as the sides
    /// come sorted.
    fn close(&mut self) -> bool {
        let lower = |s: &Side| s.to[1] < 0 || (s.to[1] == 0 && s.to[0] < 0);
        let mut turns = 0;
        for (k, side) in self.ring.iter().enumerate() {
            let before = &self.ring[k.checked_sub(1).unwrap_or(self.ring.len() - 1)];
            if cross(before.to, side.to) <= 0 {
                return false;
            }
            turns += u32::from(lower(before) && !lower(side));
        }
        if turns != 1 {
            return false;
        }
        self.polygon.clear();
        let mut start = 0;
        for side in &self.ring {
            while let [.., last, _] = &self.polygon[start..]
                && last.ends_at(side)
            {
                self.polygon.pop();
            }
            while let [first, _, ..] = &self.polygon[start..]
                && first.ends_at(side)
            {
                start += 1;
            }
            if let Some(last) = self.polygon.last_mut() {
                last.end_at(side);
            }
            self.polygon.push(*side);
        }
        while let [first, .., last, _] = &self.polygon[start..]
            && last.ends_at(first)
        {
            self.polygon.pop();
        }
        // No side after the first is cut off by the last: it would have been when that came.
        self.polygon.drain(..start);
        let (first, last) = (self.polygon[0], self.polygon.len() - 1);
        self.polygon[last].end_at(&first);
        true
    }

    /// Cuts the polygon by `site`'s side; whether it lost anything. Of two sites on one spot the
    /// one of the lesser id has the side, whichever came first.
    fn cut(&mut self, mut site: Side) -> bool {
        let n = self.polygon.len();
        let is_beyond = |s: &Side| s.against(&site).is_gt();
        let Some(first) = self.polygon.iter().position(is_beyond) else {
            for side in &mut self.polygon {
                if side.to == site.to {
                    side.site = side.site.min(site.site);
                }
            }
            return false;
        };
        // The corners cut off are neighbours, some before `first`, some after it, around the end.
        let around = |k: usize| if k < n { k } else { k - n };
        let goes = |k: &usize| self.polygon[around(*k)].ends_at(&site);
        let before = (first + 1..first + n).rev().take_while(goes).count();
        let after = (first + 1..first + n).take_while(goes).count();
        // The sides kept: from the one whose end is the first corner kept, around to the one whose
        // end is the first cut off, which keeps its beginning.
        self.cut.clear();
        let kept = first + after + 1..=first + n - before;
        (self.cut).extend(kept.map(|k| self.polygon[around(k)]));
        let last = self.cut.len() - 1;
        self.cut[last].end_at(&site);
        site.end_at(&self.cut[0]);
        self.cut.push(site);
        core::mem::swap(&mut self.polygon, &mut self.cut);
        true
    }

    /// Rounds the corners not rounded yet; the greatest distance squared of all. Until the map's
    /// edges are tried, two sides almost opposite each other may meet anywhere up to 2^50 units
    /// off: such a corner is kept [`FAR`] along each axis, still beyond the same edges.
    fn round_corners(&mut self) -> i64 {
        let mut reach = 0;
        for side in &mut self.polygon {
            if !side.rounded {
                let nearest = |v: i64| {
                    let whole = (v + side.over).div_euclid(2 * side.over);
                    whole.clamp(-FAR, FAR) as i32
                };
                side.near = [nearest(side.corner[0]), nearest(side.corner[1])];
                side.rounded = true;
            }
            reach = reach.max(dot(side.near, side.near));
        }
        reach
    }

    /// The cell of the zone `centre` on `level`, where `site` finds a site by its id. `former`: a
    /// cell whose neighbours are tried first; it changes the time, not the cell.
    pub fn cell(
        &mut self,
        level: Level<'_>,
        centre: Site,
        former: &Cell,
        site: impl Fn(u16) -> Option<Site>,
        out: &mut Cell,
    ) {
        let at = centre.at;
        let edge = |k: u16| edge(k, level.side, at);
        self.round += 1;
        self.ring.clear();
        for id in former.corners.iter().map(|c| c.site) {
            let seen = match id.checked_sub(self.edges) {
                Some(k) => Some(edge(k)),
                None => site(id).map(|s| {
                    let to = minus(s.at, at);
                    (to, dot(to, to))
                }),
            };
            // The centre has a cell of its own, and a site on it no side.
            if let Some((to, far)) = seen.filter(|(to, _)| *to != [0; 2])
                && let Some(tried) = self.tried.get_mut(usize::from(id))
            {
                *tried = self.round;
                self.ring.push(Side::at(id, to, far));
            }
        }
        if !self.close() {
            // From the whole map on.
            let ring = core::mem::take(&mut self.ring);
            let first = self.edges;
            self.ring.extend((0..4).map(|k| {
                let (to, far) = edge(k);
                Side::at(first + k, to, far)
            }));
            self.close();
            for side in &ring {
                self.cut(*side);
            }
            self.ring = ring;
        }
        let mut reach = self.round_corners();
        for k in 0..4 {
            let id = self.edges + k;
            if self.tried[usize::from(id)] != self.round {
                let (to, far) = edge(k);
                if may_cut(self.polygon.iter().map(|c| c.near), to, far)
                    && self.cut(Side::at(id, to, far))
                {
                    reach = self.round_corners();
                }
            }
        }
        for s in level.sites {
            let to = minus(s.at, at);
            let far = dot(to, to);
            if far < horizon(reach)
                && self.tried[usize::from(s.id)] != self.round
                && may_cut(self.polygon.iter().map(|c| c.near), to, far)
                && self.cut(Side::new(*s, at))
            {
                reach = self.round_corners();
            }
        }
        out.reach = reach;
        self.measure(centre, level, out);
    }

    /// The finished polygon's measures.
    // rule: RMG-AIM-008
    fn measure(&self, centre: Site, level: Level<'_>, out: &mut Cell) {
        let sizes = level.sizes;
        let own = square(sizes[usize::from(centre.id)].into());
        // The sides that count for the land, in units: a cell's are under 2^17.2 together.
        let mut coast = 0;
        // Twice the area (at most 2^31.4), six times its integrals of x and y (2^48.2), twelve
        // times that of x² + y² by 16 (2^59.7).
        let (mut area, mut first, mut second) = (0, [0; 2], 0);
        // The greatest reach of a border's jags over the way to the centre, squared, of 2^30.
        let mut jag = 0;
        let mut bounds = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        (out.touches, out.zones) = (0, 0);
        out.corners.clear();
        let mut a = self.polygon.last().map_or([0; 2], |s| s.near);
        for s in &self.polygon {
            let b = s.near;
            let along = minus(b, a);
            let length = dot(along, along);
            // A border's middle moves by up to half its length or half the lesser size
            // (RMG-ZON-012; a point's does not count); the way to it is half the way to the site,
            // half a cell at least.
            let mut moves = length.min(own);
            let is_coast = match level.water {
                Water::Islands => true,
                Water::Normal => (sizes.len()..self.edges.into()).contains(&s.site.into()),
                Water::None | Water::Random => false,
            };
            if is_coast {
                coast += length.isqrt();
            }
            if let Some(&size) = sizes.get(usize::from(s.site)) {
                let bit = 1 << s.site;
                out.zones |= bit;
                if length >= square(TOUCH) {
                    out.touches |= bit;
                }
                moves = moves.min(square(size.into()));
            }
            let way = s.far.max(square(1));
            if 4 * moves > way && s.site < self.edges {
                // Under 2^31.4 while less than a whole.
                let share = if moves < way {
                    (moves << 30) / way
                } else {
                    1 << 30
                };
                jag = jag.max(share);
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
        // From the site of the least id on, so that equal cells are written alike.
        let least = self.polygon.iter().enumerate().min_by_key(|(_, s)| s.site);
        let (end, start) = self.polygon.split_at(least.map_or(0, |(k, _)| k));
        for part in [start, end] {
            out.corners.extend(part.iter().map(|s| Corner {
                site: s.site,
                at: s.near,
            }));
        }
        let ([x, y], [x0, y0, x1, y1]) = (centre.at, bounds);
        out.bounds = [x + x0, y + y0, x + x1, y + y1];
        // Two zones a unit apart can leave a sliver whose rounded corners hold nothing.
        let area = area.max(1);
        let land = if level.water == Water::Islands {
            (area * 9 / 16 + coast * ISLAND / 5 - ISLAND_LESS * AREA_CELL).clamp(0, area)
        } else {
            area + coast * GROWTH / 5
        };
        // Twelve times the moment about the centroid, over 16 and twice the area.
        let about = |v: i64| (v >> 12) * ((v << 8) / area);
        let moment = (second - (about(first[0]) + about(first[1])) * 2 / 3) / area;
        // A² / (2 π I), π being 355 / 113.
        let round = 339 * ONE * area / (11_360 * moment.max(1));
        out.shape = Shape {
            area,
            land,
            spread: (ONE - round).max(0),
            risk: (((jag.isqrt() << 1) - (1 << 15)) << 5).clamp(0, ONE),
            middle: [0, 1].map(|v| centre.at[v] + (first[v] / (3 * area)) as i32),
        };
    }

    /// The area two cells on two levels share, each with its centre, in [`Shape::area`]'s unit.
    pub fn common(&mut self, [(p, at), (q, there)]: [(&Cell, [i32; 2]); 2]) -> i64 {
        // Seen from the second's centre: under 2^16.2, the products below under 2^34.4 and 2^51.6.
        let [left, cut] = &mut self.ground;
        let off = minus(at, there);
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
            let side = minus(to, from);
            let inside = |v: [i32; 2]| cross(side, minus(v, from));
            cut.clear();
            let mut u = left.last().copied().unwrap_or_default();
            let mut fu = inside(u);
            for &v in left.iter() {
                let fv = inside(v);
                if (fu >= 0) != (fv >= 0) {
                    let way = |k: usize| (i64::from(v[k] - u[k]) * fu / (fu - fv)) as i32;
                    cut.push([u[0] + way(0), u[1] + way(1)]);
                }
                if fv >= 0 {
                    cut.push(v);
                }
                (u, fu) = (v, fv);
            }
            core::mem::swap(left, cut);
            from = to;
        }
        let mut twice = 0;
        let mut a = left.last().copied().unwrap_or_default();
        for &b in left.iter() {
            twice += cross(a, b);
            a = b;
        }
        twice
    }
}

#[cfg(test)]
mod tests;
