//! The objective maps' borders repaired (E30 decision 16, ADR-0032 point 2): once a try's layout is
//! chosen, step 2's zones are brought to the sizes their template asks for, with the sea at its
//! target, and zones a gate is to join get ground one above the other; with islands step 3's coasts
//! move instead, since it draws them from step 2's polygons. The original's maps never come here, nor
//! do the maps the search tries out ([`crate::probe`]).
//!
//! It draws nothing from the original's stream: its noise comes from a seed of the try's own.

use alloc::vec::Vec;

use crate::cells::{Cell, Cells};
use crate::layout::ZoneGenerator;
use crate::objective::{WORST, of_template};
use crate::part::Zone;
use crate::settings::Water;
use crate::template::KeptTemplate;

mod regions;

use regions::{Regions, share_ground};

/// The border a connection keeps between two of the template's zones, in cell sides, and between a
/// zone and a water zone, whose shipyard needs a coast.
const CONTACT: i64 = 6;
const COAST: i64 = 12;

/// How far the land an island takes stays from another zone, in cells: the repair makes no two
/// islands touch. Where step 3 drew their coasts that near they stay as they are.
const SHALLOWS: usize = 2;

/// What repairs a try's map.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Repair {
    /// The noise's seed.
    pub seed: u64,
    /// The sea's target of this map, level 0's share of water in ten-thousandths: 0 with water on a
    /// map meant dry; none without water.
    pub sea: Option<u16>,
    /// The cells two zones a gate is to join share ([`crate::Objectives::gate_room`]).
    pub gate_room: u16,
}

/// The template's zones on one level, by region: the square of each one's base size, its share of the
/// land (RMG-AIM-006), 0 for every other region.
fn shares(zones: &[Zone], gens: &[ZoneGenerator], z: i32) -> Vec<i128> {
    let share = |g: &ZoneGenerator| {
        let base = zones.get(g.zone).map_or(0, |zone| zone.base_size.max(1));
        i128::from(base) * i128::from(base)
    };
    let here = |g: &ZoneGenerator| of_template(g) && g.position[2] == z;
    let gens = gens.iter().map(|g| if here(g) { share(g) } else { 0 });
    // The last region: no zone.
    gens.chain([0]).collect()
}

/// `whole` cells shared out by `parts`, each share half up with the rounding carried on, so that they
/// sum to it; none with no part above 0.
fn shared_out(whole: i64, parts: &[i128]) -> Vec<i64> {
    let of: i128 = parts.iter().sum();
    let (mut before, mut taken) = (0, 0);
    let share = |part: &i128| {
        before += part;
        let upto = (2 * i128::from(whole) * before + of).checked_div(2 * of);
        let upto = upto.unwrap_or(0) as i64;
        upto - core::mem::replace(&mut taken, upto)
    };
    parts.iter().map(share).collect()
}

/// The regions' target sizes: the zones of `shares` share out `land` cells (none, or a level all
/// theirs or without them: what they have), the others the rest in the parts they have now.
fn targets(sizes: &[i64], shares: &[i128], land: Option<i64>) -> Vec<i64> {
    let sizes_of = |zones: bool| {
        let of = sizes.iter().zip(shares);
        of.map(move |(&size, &share)| if (share > 0) == zones { size } else { 0 })
    };
    let (now, all): (i64, i64) = (sizes_of(true).sum(), sizes.iter().sum());
    let land = land.filter(|_| 0 < now && now < all);
    let land = land.map_or(now, |land| land.min(all));
    let others: Vec<i128> = sizes_of(false).map(i128::from).collect();
    let of_others = shared_out(all - land, &others);
    let zones = shared_out(land, shares).into_iter();
    zones.zip(of_others).map(|(a, b)| a + b).collect()
}

impl Repair {
    /// The cells of level 0 the sea leaves to its zones, those of `shares`: at least half of what they
    /// have of its `sizes`, whatever sea is asked for; none without a target.
    fn land(&self, sizes: &[i64], shares: &[i128]) -> Option<i64> {
        let whole = i64::from(WORST);
        let left = whole - i64::from(self.sea?);
        let zones = sizes.iter().zip(shares).filter(|&(_, &share)| share > 0);
        let now: i64 = zones.map(|(size, _)| size).sum();
        Some((sizes.iter().sum::<i64>() * left / whole).max(now / 2))
    }

    /// Step 2's zones repaired, level by level: every region made whole, the zones brought to their
    /// sizes, and with two levels the ground for the gates made and the sizes mended once more. The
    /// borders of the connections step 6 makes a way for stay. `rock`: the underground's points of no
    /// zone. On the islands' level 0 the zones only take the pockets no fill reached and the ground for
    /// the gates: their coasts face each other as step 2 left them, and shipyards need that.
    // rule: RMG-ZON-015, RMG-ZON-017
    pub(crate) fn zones(
        &self,
        water: Water,
        template: &KeptTemplate,
        gens: &[ZoneGenerator],
        rock: &[[i32; 2]],
        cells: &mut Cells,
    ) {
        let (side, _, levels) = cells.size();
        let area = side.pow(2).cast_unsigned() as usize;
        let mut levels: Vec<Regions> = (cells.cells().chunks(area).zip(0..levels))
            .map(|(level, z)| {
                let seed = self.seed ^ u64::from(z.cast_unsigned()) << 48;
                let bytes = level.iter().map(Cell::zone_byte);
                let mut regions = Regions::new(side, gens.len(), bytes, seed);
                let centres: Vec<(usize, [i32; 2])> = (gens.iter().enumerate())
                    .filter(|(_, g)| of_template(g) && g.position[2] == z)
                    .map(|(k, g)| (k, [g.position[0], g.position[1]]))
                    .collect();
                regions.tidy(if z == 1 { rock } else { &[] }, &centres);
                regions
            })
            .collect();
        let level = |k: usize| gens[k].position[2].cast_unsigned() as usize;
        // The connections step 6 makes a way for, the template's first.
        let links = || {
            let all = template.connections.iter().filter(|c| !c.created);
            all.map(|c| c.zones).filter(|[a, b]| a != b)
        };
        for [a, b] in links().filter(|&[a, b]| level(a) == level(b)) {
            let lands = of_template(&gens[a]) && of_template(&gens[b]);
            levels[level(a)].hold(a, b, if lands { CONTACT } else { COAST });
        }
        let shares = [0, 1].map(|z| shares(&template.zones, gens, z));
        let land = [self.land(levels[0].sizes(), &shares[0]), None];
        let balance = |levels: &mut Vec<Regions>| {
            for (z, regions) in levels.iter_mut().enumerate() {
                if z == 0 && water == Water::Islands {
                    continue;
                }
                let shares = &shares[z];
                let target = targets(regions.sizes(), shares, land[z]);
                let free: Vec<bool> = shares.iter().map(|&s| s > 0).collect();
                regions.balance(&target, &free);
            }
        };
        balance(&mut levels);
        if let [above, below] = &mut levels[..]
            && self.gate_room > 0
        {
            for [a, b] in links().filter(|&[a, b]| level(a) != level(b)) {
                let [a, b] = if level(a) == 0 { [a, b] } else { [b, a] };
                share_ground((above, a), (below, b), self.gate_room.into());
            }
        }
        balance(&mut levels);
        let levels = levels.iter().zip(0..).flat_map(|(regions, z)| {
            let land = z == 1 || water != Water::Islands;
            regions.bytes().map(move |byte| (byte, land))
        });
        for (cell, (byte, land)) in cells.cells_mut().iter_mut().zip(levels) {
            if cell.zone_byte() != byte {
                cell.remark(byte, land && byte != Cell::NO_ZONE);
            }
        }
    }

    /// Step 3's islands repaired, after their coasts are drawn and before they are painted: each keeps
    /// its largest piece of land, grown or worn down to its share within its own zone. What it grows by
    /// lies [`SHALLOWS`] off the next zone; coasts step 3 drew nearer to each other, or together, stay
    /// so. Cells change their land bit alone.
    // rule: RMG-ZON-016
    pub(crate) fn coasts(&self, zones: &[Zone], gens: &[ZoneGenerator], cells: &mut Cells) {
        let (side, ..) = cells.size();
        let area = side.pow(2).cast_unsigned() as usize;
        let shares = shares(zones, gens, 0);
        let free: Vec<bool> = shares.iter().map(|&s| s > 0).collect();
        let of_zone = |c: &Cell| free.get(usize::from(c.zone_byte())).is_some_and(|&f| f);
        let surface = &cells.cells()[..area];
        let bytes = surface.iter().map(|c| match c.is_land() && of_zone(c) {
            true => c.zone_byte(),
            false => Cell::NO_ZONE,
        });
        let mut regions = Regions::new(side, gens.len(), bytes, self.seed);
        // The cells with their own zone alone around them. The zones' borders run straight here: every
        // second cell keeps one more off them, or the coasts that reach the fence would too.
        let mut fence: Vec<u8> = surface.iter().map(Cell::zone_byte).collect();
        wear(&mut fence, side, SHALLOWS);
        let mut wider = fence.clone();
        wear(&mut wider, side, 1);
        for (cell, own) in fence.iter_mut().enumerate() {
            if regions.odd(cell) {
                *own = wider[cell];
            }
        }
        regions.keep_within(fence);
        regions.drown_islets();
        let land = self.land(regions.sizes(), &shares);
        let target = targets(regions.sizes(), &shares, land);
        regions.balance_coasts(&target, &free);
        for (cell, byte) in cells.cells_mut().iter_mut().zip(regions.bytes()) {
            if of_zone(cell) {
                cell.remark(cell.zone_byte(), byte != Cell::NO_ZONE);
            }
        }
    }
}

/// Leaves the cells of a level of `side` their zones where no other lies within `reach` of them, in
/// rows and in columns; the others get none.
fn wear(zones: &mut [u8], side: i32, reach: usize) {
    let n = side.cast_unsigned() as usize;
    for by_columns in [false, true] {
        let before = zones.to_vec();
        for (cell, own) in zones.iter_mut().enumerate() {
            let (at, step) = if by_columns {
                (cell / n, n)
            } else {
                (cell % n, 1)
            };
            let mut near = at.saturating_sub(reach)..=(at + reach).min(n - 1);
            if near.any(|other| before[cell - at * step + other * step] != *own) {
                *own = Cell::NO_ZONE;
            }
        }
    }
}

#[cfg(test)]
mod tests;
