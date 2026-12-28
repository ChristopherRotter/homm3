//! The sea a map is meant to have (E30 decisions 15 and 26; RMG-AIM-012). The original makes two kinds
//! of maps with normal water, next to dry ones and ones that are a third sea or more, few between, and
//! its islands lie in a sixth to four fifths of sea. So an objective map with water first draws its kind
//! and how much ([`Objectives::meant`]) and is then made and measured by it: against the sea's target, or,
//! meant dry, against no sea at all, which its zones' sizes keep with normal water ([`bare_size`]).

use h3_kernel::Rng;

use crate::objective::WORST;
use crate::objectives::Objectives;
use crate::placement::PlacementInput;
use crate::settings::Water;
use crate::starts::Starts;

/// Level 0's share of water, in ten-thousandths, from which on a map meant dry is wholly wrong: a
/// fifth of it, the original's mean over both kinds. Under it the error is the share's part of
/// this, so that it falls all the way to no sea, where 1 − min / max would not fall at all.
pub const DRY_WORST: u16 = 2_000;

/// The least part of their base sizes that the map gives its zones, squared (16 of 25: four fifths),
/// from which on it has room for a sea. Under two thirds step 2 keeps no point of theirs off level 0
/// (RMG-QUIRK-14), up to here too few for more than a small sea; the original's such maps are dry
/// nearly all (E30 T3c).
const ROOM: [u128; 2] = [16, 25];

/// The land a start's zone needs for its town, in cells, with normal water and with islands: with less
/// the town finds no place on many maps, and a map without a player's town is none (E30 T3c). With
/// normal water a small start is a thin shore round a wide sea; an island is round and needs less.
const START_LAND: [u128; 2] = [84, 48];

impl Objectives {
    /// These objectives for one map, its sea drawn: with water it is meant to have one by its water's
    /// chance [`Objectives::sea_chance`] and, with normal water, where it has room for one, else to be
    /// dry, which its target 0 says from here on. Where every map is meant to have one there is nothing to
    /// draw nor to ask. How much of a sea is drawn next, evenly from [`Objectives::sea_least`] on, if that
    /// leaves anything to draw, and never more than its starts leave room for ([`most_sea`]). `layouts` is
    /// the map's layout stream before its first try ([`h3_kernel::StreamId::MAP_LAYOUT`]), of which it
    /// takes two draws at most.
    // rule: RMG-AIM-012
    pub(crate) fn meant(&self, map: &PlacementInput<'_>, layouts: &mut Rng) -> Self {
        let mut out = *self;
        let water = match map.water {
            Water::None | Water::Random => return out,
            Water::Normal => 0,
            Water::Islands => 1,
        };
        let chance = u32::from(self.sea_chance[water]);
        if chance < WORST {
            let drawn = layouts.below(WORST) < chance;
            if !(drawn && (map.water == Water::Islands || has_room(map))) {
                out.sea[water] = 0;
            }
            out.sea_chance[water] = WORST as u16;
        }
        let [least, most] = [self.sea_least[water], out.sea[water]].map(u32::from);
        if least < most {
            out.sea[water] = layouts.range_inclusive(least, most) as u16;
        }
        out.sea[water] = out.sea[water].min(most_sea(map, START_LAND[water]));
        out.sea_least[water] = out.sea[water];
        out
    }
}

/// The most sea at which the smallest zone a player starts in has `land` cells, in ten-thousandths of
/// level 0. The zones share out what the sea leaves by the squares of their bases (RMG-ZON-015, -016),
/// as many of them on one level as on the other.
fn most_sea(map: &PlacementInput<'_>, land: u128) -> u16 {
    let Some(start) = Starts::new(map.zones, map.connections, map.positions).least_demand() else {
        return WORST as u16;
    };
    let whole = u128::from(WORST);
    let least = (land * whole * squares(map)).div_ceil(cells(map) * start);
    whole.saturating_sub(least) as u16
}

/// The map's cells, of all its levels.
fn cells(map: &PlacementInput<'_>) -> u128 {
    u128::from(map.side.unsigned_abs()).pow(2) * u128::from(map.levels.unsigned_abs())
}

/// The squares of the zones' bases together.
fn squares(map: &PlacementInput<'_>) -> u128 {
    let square = |base: i32| u128::from(base.max(1).unsigned_abs()).pow(2);
    map.zones.iter().map(|z| square(z.base_size)).sum()
}

/// Whether the zones' shares of the map, the discs of their bases' proportions that cover it
/// together, are at least [`ROOM`] of their bases.
fn has_room(map: &PlacementInput<'_>) -> bool {
    // π is 355 / 113, as in the zones' spread (RMG-AIM-008).
    let [part, of] = ROOM;
    cells(map) * 113 * of >= squares(map) * 355 * part
}

/// The greatest size word at which a zone of base size `base`, 1 to 1 024, keeps its own added
/// points off where step 2 compares with the base in template units (RMG-QUIRK-14): a point two sizes
/// off stays from 2 × size ≥ 0.8 × (base + size) on, two thirds of the base. At least 1, which a base
/// of 1 is too small for.
// rule: RMG-ZON-010
pub(crate) const fn bare_size(base: i32) -> i32 {
    let size = (2 * base - 1) / 3;
    if size > 1 && 10 * farthest(size) >= 8 * (base + size) {
        size - 1
    } else if size > 1 {
        size
    } else {
        1
    }
}

/// How far a zone's farthest point stands off, in whole cells as step 2 counts them: two sizes, or
/// one cell more on a diagonal towards 0, whose x and y the whole cells push out.
const fn farthest(size: i32) -> i32 {
    let along = (2 * size * size).isqrt() + 1;
    let diagonal = (2 * along * along).isqrt();
    if diagonal > 2 * size {
        diagonal
    } else {
        2 * size
    }
}

#[cfg(test)]
mod tests;
