//! The custom generator's objectives (E30), measured: phase 1's, the quality of a map's layout
//! ([`LayoutObjective`], RMG-AIM-001 to -013), over what the generation holds at step 6's end
//! ([`StepState`]): the zones laid out and drawn (steps 1 and 2), their land painted (step 3) and
//! the connections made (step 6). One definition for the original's own layouts (the baseline),
//! the lab's variants and the objective generator (E30's epic, decision 2 and the agent
//! decisions).
//!
//! Every objective is a ratio [`Measured`] with a unit of its own; its score is that ratio in
//! ten-thousandths, 0 the best and [`WORST`] the worst, so weights compare and a bound reads the
//! same on every map size. Integers only: a map's measure is the same on every platform
//! (ADR-0003).

use alloc::vec;
use alloc::vec::Vec;

use crate::cells::{Cell, Cells};
use crate::generate::StepState;
use crate::layout::ZoneGenerator;
use crate::painter::{ROCK, WATER};
use crate::plan::Way;
use crate::sea::DRY_WORST;
use crate::settings::Water;
use crate::starts::{Starts, centroid};

/// The worst score, a whole in ten-thousandths; the best is 0.
pub const WORST: u32 = 10_000;

/// The sea's targets the original's own layouts are measured against (RMG-AIM-012), whatever a
/// configuration asks of the objective maps: level 0's share of water in ten-thousandths with
/// normal water, with islands, the means of its maps (E30's epic, decision 13).
pub const SEA_TARGETS: [u16; 2] = [2_000, 5_000];

/// The sea's target for a map's `water` among `targets` (with normal water, with islands); none
/// without water, where there is no sea to aim at. ([`Water::Random`] is drawn before a map has
/// any.)
// rule: RMG-AIM-012
pub const fn sea_target(water: Water, targets: [u16; 2]) -> Option<u16> {
    match water {
        Water::Normal => Some(targets[0]),
        Water::Islands => Some(targets[1]),
        Water::None | Water::Random => None,
    }
}

/// Phase 1's objectives (E30): what a good layout has little of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LayoutObjective {
    /// RMG-AIM-001: template connections made by monoliths, the fallback teleports.
    Teleports,
    /// RMG-AIM-002: template connections made by a shipyard.
    Shipyards,
    /// RMG-AIM-003: template connections with no whole way.
    Unmade,
    /// RMG-AIM-004: connected zones of one level without a common border.
    Apart,
    /// RMG-AIM-005: connected zones of two levels whose boxes do not overlap.
    Ungated,
    /// RMG-AIM-006: the zones' mean error of size.
    Size,
    /// RMG-AIM-007: the worst zone's error of size.
    WorstSize,
    /// RMG-AIM-008: the zones' mean spread, 0 a disc.
    Spread,
    /// RMG-AIM-009: land outside its zone's largest piece.
    Pieces,
    /// RMG-AIM-010: the two levels' land for the same zones.
    Levels,
    /// RMG-AIM-011: cells of no zone.
    NoZone,
    /// RMG-AIM-012: the error of level 0's share of water against a target.
    Sea,
    /// RMG-AIM-013: how unlike the players' start zones are served.
    Starts,
}

impl LayoutObjective {
    /// Every objective, in the order of the ids ([`LayoutMeasure::measured`]'s).
    pub const ALL: [Self; 13] = [
        Self::Teleports,
        Self::Shipyards,
        Self::Unmade,
        Self::Apart,
        Self::Ungated,
        Self::Size,
        Self::WorstSize,
        Self::Spread,
        Self::Pieces,
        Self::Levels,
        Self::NoZone,
        Self::Sea,
        Self::Starts,
    ];

    /// Its name, as tables and presets give it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Teleports => "teleports",
            Self::Shipyards => "shipyards",
            Self::Unmade => "unmade",
            Self::Apart => "apart",
            Self::Ungated => "ungated",
            Self::Size => "size",
            Self::WorstSize => "worst_size",
            Self::Spread => "spread",
            Self::Pieces => "pieces",
            Self::Levels => "levels",
            Self::NoZone => "no_zone",
            Self::Sea => "sea",
            Self::Starts => "starts",
        }
    }
}

/// An objective's measure: `value` of `of`, in the objective's unit (connections, cells, or
/// ten-thousandths for an error, whose whole is [`WORST`] per zone or level compared).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Measured {
    /// What is wrong.
    pub value: u64,
    /// The most that could be; 0 when the map has nothing to measure (no connection of the kind,
    /// one level, no water, fewer than two players).
    pub of: u64,
}

impl Measured {
    /// The normalised score: `value / of` in ten-thousandths, half up, 0 the best, [`WORST`] the
    /// worst; 0 with nothing to measure.
    pub fn score(self) -> u32 {
        share(self.value.into(), self.of.into())
    }
}

/// `value / of` in ten-thousandths, half up, at most [`WORST`]; 0 of nothing.
pub(crate) fn share(value: u128, of: u128) -> u32 {
    let whole = u128::from(WORST);
    (value * whole + of / 2)
        .checked_div(of)
        .map_or(0, |s| s.min(whole) as u32)
}

/// How far `a` and `b` are apart, 1 − the lesser / the greater, in ten-thousandths; 0 for two
/// zeros.
pub(crate) fn error(a: u128, b: u128) -> u32 {
    let greater = a.max(b);
    share(greater - a.min(b), greater)
}

/// A template zone's part of the measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneMeasure {
    /// Its zone generator's index, its template zone's too.
    pub zone: usize,
    /// Its level.
    pub level: i32,
    /// Its land, in cells: neither water nor rock.
    pub land: u32,
    /// Its share of its level's zones' land by the square of its base size, in cells, half up
    /// (RMG-AIM-006).
    pub target: u32,
    /// The error of its size against that share, in ten-thousandths.
    pub size: u32,
    /// Its spread, in ten-thousandths (RMG-AIM-008).
    pub spread: u32,
    /// Its land outside its largest piece, in cells (RMG-AIM-009).
    pub outside: u32,
}

/// A connection of the template's in the measure: one between two different template zones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionMeasure {
    /// Its index among the kept template's connections.
    pub connection: usize,
    /// Whether its zones stand on two levels.
    pub across: bool,
    /// Whether its zones can meet: on one level they have a common border (RMG-AIM-004), on two
    /// their boxes overlap (RMG-AIM-005).
    pub meets: bool,
    /// The ways step 6 made for it, in order.
    pub ways: Vec<Way>,
}

impl ConnectionMeasure {
    /// Whether a way was made by monoliths, whole or not.
    // rule: RMG-AIM-001
    pub fn teleported(&self) -> bool {
        self.ways.contains(&Way::Monoliths) || self.ways.contains(&Way::BrokenMonoliths)
    }

    /// Whether no way is whole: none made, or only monoliths missing one.
    // rule: RMG-AIM-003
    pub fn unmade(&self) -> bool {
        self.ways.iter().all(|&w| w == Way::BrokenMonoliths)
    }
}

/// A map's layout measured.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LayoutMeasure {
    /// Per objective of [`LayoutObjective::ALL`], in its order.
    pub measured: [Measured; LayoutObjective::ALL.len()],
    /// Per template zone (step 2's water zones left out), in order.
    pub zones: Vec<ZoneMeasure>,
    /// The template's connections (those between two different template zones), in order.
    pub connections: Vec<ConnectionMeasure>,
    /// How unlike the players' start zones' land is, and their ways to the zones beside them, in
    /// ten-thousandths (RMG-AIM-013); none with nothing to compare.
    pub starts: [Option<u32>; 2],
}

/// What the cells give of one zone.
#[derive(Debug, Clone, Copy, Default)]
struct Region {
    /// Its land, the sums of its cells' x, y and x² + y².
    land: u64,
    sum: [u64; 2],
    squares: u64,
    /// The largest of its pieces, in cells.
    largest: u64,
}

impl Region {
    /// The region's compactness, A² / (2π I) in ten-thousandths, I its second moment about its
    /// centroid, taken from the worst: 0 a disc, about 450 a square, [`WORST`] nothing. With each
    /// cell a unit square, 6 A I = 6 (A Σ(x² + y²) − (Σx)² − (Σy)²) + A², and π is 355 / 113:
    /// 339 A³ / (355 × 6 A I).
    // rule: RMG-AIM-008
    fn spread(&self) -> u32 {
        let a = u128::from(self.land);
        let [sx, sy] = self.sum.map(u128::from);
        // Cauchy–Schwarz: never below 0.
        let about = a * u128::from(self.squares) - (sx * sx + sy * sy);
        WORST - share(339 * a * a * a, 355 * (6 * about + a * a))
    }
}

/// Whether zone generator `g` is the template's: step 2's water zones alone are water.
pub(crate) const fn of_template(g: &ZoneGenerator) -> bool {
    g.terrain != WATER as i32
}

/// The template zone of a land cell (neither water nor rock).
fn land_of(c: &Cell, zones: &[ZoneGenerator]) -> Option<usize> {
    let land = c.land();
    if land == u32::from(WATER) || land == u32::from(ROCK) {
        return None;
    }
    let k = usize::from(c.zone_byte());
    zones.get(k).is_some_and(of_template).then_some(k)
}

/// Per zone generator its [`Region`], each zone's land taken piece by piece (its cells joined in
/// the eight directions a hero walks in).
// rule: RMG-AIM-009
fn regions(cells: &Cells, zones: &[ZoneGenerator]) -> Vec<Region> {
    let (w, h, levels) = cells.size();
    let mut regions = vec![Region::default(); zones.len()];
    let mut left: Vec<Option<usize>> = cells.cells().iter().map(|c| land_of(c, zones)).collect();
    let index = |x: i32, y: i32, z: i32| ((z * h + y) * w + x) as usize;
    let mut stack = Vec::new();
    for z in 0..levels {
        for y in 0..h {
            for x in 0..w {
                let Some(zone) = left[index(x, y, z)].take() else {
                    continue;
                };
                let region = &mut regions[zone];
                let mut piece = 0;
                stack.push([x, y]);
                while let Some([x, y]) = stack.pop() {
                    piece += 1;
                    let (px, py) = (u64::from(x.unsigned_abs()), u64::from(y.unsigned_abs()));
                    region.sum[0] += px;
                    region.sum[1] += py;
                    region.squares += px * px + py * py;
                    for v in (y - 1).max(0)..(y + 2).min(h) {
                        for u in (x - 1).max(0)..(x + 2).min(w) {
                            let near = &mut left[index(u, v, z)];
                            if *near == Some(zone) {
                                *near = None;
                                stack.push([u, v]);
                            }
                        }
                    }
                }
                region.land += piece;
                region.largest = region.largest.max(piece);
            }
        }
    }
    regions
}

/// Per pair of zone generators (a × their number + b, both ways) whether a cell of a stands
/// beside, above or below one of b, water or not.
fn borders(cells: &Cells, n: usize) -> Vec<bool> {
    let (w, h, levels) = cells.size();
    let mut out = vec![false; n * n];
    for z in 0..levels {
        for y in 0..h {
            for x in 0..w {
                let zone = |x, y| cells.get(x, y, z).map(|c| usize::from(c.zone_byte()));
                for near in [zone(x + 1, y), zone(x, y + 1)] {
                    if let (Some(a), Some(b)) = (zone(x, y), near)
                        && a < n
                        && b < n
                    {
                        out[a * n + b] = true;
                        out[b * n + a] = true;
                    }
                }
            }
        }
    }
    out
}

/// How many of `all` are `wrong`, of how many.
fn count<T>(all: impl Iterator<Item = T>, wrong: impl Fn(T) -> bool) -> Measured {
    all.fold(Measured::default(), |m, t| Measured {
        value: m.value + u64::from(wrong(t)),
        of: m.of + 1,
    })
}

/// The ten-thousandths `errors` against the worst each could be.
fn errors(errors: impl Iterator<Item = u32>) -> Measured {
    errors.fold(Measured::default(), |m, error| Measured {
        value: m.value + u64::from(error),
        of: m.of + u64::from(WORST),
    })
}

/// The template's connections measured: step 2's, which all name a water zone, and a zone's
/// connection to itself, which only monoliths make whatever the layout, are left out.
// rule: RMG-AIM-004, RMG-AIM-005
fn connection_measures(state: &StepState<'_>, ways: &[Vec<Way>]) -> Vec<ConnectionMeasure> {
    let gens = state.zones;
    let n = gens.len();
    let borders = borders(state.cells, n);
    let of = |k: usize| gens.get(k).filter(|g| of_template(g));
    let all = state.template.connections.iter().zip(ways).enumerate();
    all.filter_map(|(connection, (c, ways))| {
        let [i, j] = c.zones;
        let (a, b) = of(i).zip(of(j)).filter(|_| i != j)?;
        let across = a.position[2] != b.position[2];
        let ([ax0, ay0, ax1, ay1], [bx0, by0, bx1, by1]) = (a.bounds, b.bounds);
        Some(ConnectionMeasure {
            connection,
            across,
            meets: if across {
                ax0.max(bx0) < ax1.min(bx1) && ay0.max(by0) < ay1.min(by1)
            } else {
                borders[i * n + j]
            },
            ways: ways.clone(),
        })
    })
    .collect()
}

impl LayoutMeasure {
    /// The layout of what step 6 (or a later step before 11, whose rock takes the underground's
    /// land) left; none before step 6, whose connections it measures. `sea` is the target of level
    /// 0's share of water in ten-thousandths ([`sea_target`]), 0 for a map meant dry, none with no
    /// water.
    // rule: RMG-AIM-002, RMG-AIM-011
    pub fn new(state: &StepState<'_>, sea: Option<u16>) -> Option<Self> {
        let regions = regions(state.cells, state.zones);
        let zones = zone_measures(state, &regions);
        let connections = connection_measures(state, &state.connected?.ways);
        let starts = starts(state, &regions);
        let all = || connections.iter();
        let land = |of: fn(&ZoneMeasure) -> u32| zones.iter().map(|z| u64::from(of(z))).sum();
        let measured = LayoutObjective::ALL.map(|objective| match objective {
            LayoutObjective::Teleports => count(all(), ConnectionMeasure::teleported),
            LayoutObjective::Shipyards => count(all(), |c| c.ways.contains(&Way::Shipyard)),
            LayoutObjective::Unmade => count(all(), ConnectionMeasure::unmade),
            LayoutObjective::Apart => count(all().filter(|c| !c.across), |c| !c.meets),
            LayoutObjective::Ungated => count(all().filter(|c| c.across), |c| !c.meets),
            LayoutObjective::Size => errors(zones.iter().map(|z| z.size)),
            LayoutObjective::WorstSize => errors(zones.iter().map(|z| z.size).max().into_iter()),
            LayoutObjective::Spread => errors(zones.iter().map(|z| z.spread)),
            LayoutObjective::Pieces => Measured {
                value: land(|z| z.outside),
                of: land(|z| z.land),
            },
            LayoutObjective::Levels => levels(state, &zones),
            LayoutObjective::NoZone => {
                // Not by the index's sign: a map may have more than 128 zones with the water's.
                count(state.cells.cells().iter(), |c| {
                    c.zone_byte() == Cell::NO_ZONE
                })
            }
            LayoutObjective::Sea => sea.map_or_else(Measured::default, |s| sea_error(state, s)),
            LayoutObjective::Starts => errors(starts.into_iter().flatten()),
        });
        Some(Self {
            measured,
            zones,
            connections,
            starts,
        })
    }

    /// `objective`'s measure.
    pub const fn get(&self, objective: LayoutObjective) -> Measured {
        self.measured[objective as usize]
    }
}

/// Zone generator `g`'s demand for land: its template zone's base size squared. The original
/// reads the base size as a length, a radius: zones are placed their bases' sum apart
/// (RMG-ZON-003), a base is scaled with the positions (RMG-ZON-006), so the area it asks for goes
/// with its square.
// rule: RMG-AIM-006
fn demand(state: &StepState<'_>, g: &ZoneGenerator) -> u128 {
    let zone = state.template.zones.get(g.zone);
    let base = zone.map_or(0, |z| u128::from(z.base_size.max(0).unsigned_abs()));
    base * base
}

/// The template zones' measures: each zone's land against its [`demand`]'s share of the land its
/// level's template zones have.
// rule: RMG-AIM-006, RMG-AIM-007
fn zone_measures(state: &StepState<'_>, regions: &[Region]) -> Vec<ZoneMeasure> {
    let own = || {
        let all = state.zones.iter().zip(regions).enumerate();
        all.filter(|(_, (g, _))| of_template(g))
    };
    own()
        .map(|(zone, (g, region))| {
            let level = g.position[2];
            let (mut land, mut asked) = (0, 0);
            for (_, (o, r)) in own().filter(|(_, (o, _))| o.position[2] == level) {
                land += u128::from(r.land);
                asked += demand(state, o);
            }
            let share = land * demand(state, g);
            ZoneMeasure {
                zone,
                level,
                land: region.land as u32,
                target: (share + asked / 2).checked_div(asked).unwrap_or(0) as u32,
                size: error(u128::from(region.land) * asked, share),
                spread: region.spread(),
                outside: (region.land - region.largest) as u32,
            }
        })
        .collect()
}

/// The two levels' land per unit of demand ([`demand`]) compared: the error between them, the
/// worst when a level has no template zone; nothing to measure on one level.
// rule: RMG-AIM-010
fn levels(state: &StepState<'_>, zones: &[ZoneMeasure]) -> Measured {
    if state.cells.size().2 < 2 {
        return Measured::default();
    }
    let [(land_0, asked_0), (land_1, asked_1)] = [0, 1].map(|level| {
        let on = || zones.iter().filter(move |z| z.level == level);
        let land: u128 = on().map(|z| u128::from(z.land)).sum();
        let asked: u128 = on().map(|z| demand(state, &state.zones[z.zone])).sum();
        (land, asked)
    });
    let error = if asked_0 == 0 || asked_1 == 0 {
        WORST
    } else {
        error(land_0 * asked_1, land_1 * asked_0)
    };
    errors([error].into_iter())
}

/// Level 0's water against `target` ten-thousandths of the level: the sea is one more region with a
/// size to meet, so its error is the zones' ([`error`]): the worst without any, half at half or at
/// twice the target. A target of 0, a map meant dry: the water's part of [`DRY_WORST`].
// rule: RMG-AIM-012
fn sea_error(state: &StepState<'_>, target: u16) -> Measured {
    let (w, h, _) = state.cells.size();
    let level = w.unsigned_abs() as usize * h.unsigned_abs() as usize;
    let surface = || state.cells.cells().iter().take(level);
    let water = surface().filter(|c| c.land() == u32::from(WATER)).count();
    let (water, cells) = (water as u128 * u128::from(WORST), surface().count() as u128);
    let error = match target {
        0 => share(water, cells * u128::from(DRY_WORST)),
        _ => error(water, cells * u128::from(target)),
    };
    errors([error].into_iter())
}

/// How unlike the players' start zones are served ([`Starts`]): by their land, and by the
/// ways to the template zones they are connected with. A zone without land has no middle, so none
/// leads to it, nor to step 2's water zones.
// rule: RMG-AIM-013
fn starts(state: &StepState<'_>, regions: &[Region]) -> [Option<u32>; 2] {
    let template = state.template;
    let starts = Starts::new(&template.zones, &template.connections, state.positions);
    let region = |k: usize| regions.get(k).copied().unwrap_or_default();
    [
        starts.land(WORST, |k| region(k).land),
        starts.ways(WORST, |k| centroid(region(k).land, region(k).sum)),
    ]
}

#[cfg(test)]
mod tests;
