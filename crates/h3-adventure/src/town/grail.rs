//! The Grail's place (TWN-GRL-001; E09 T80b, the town epic's design note §148, decisions 283 and
//! 303; survey `E09-travel-grail.md` §6, the original's `grail_place` 0x4C0870 read whole): drawn
//! once at the new game, after every other draw of the setup stream (the game calls
//! [`AdventureState::place_grail`] after the Artifact Merchants' stock), written into the static
//! map ([`StaticMap::grail`]) with its presence in the town lane's block of the state (buried
//! until the dig, E09 T82). The place is never in a view, the owner's or a spectator's (decision
//! 284): no projection reads it. Since E24 M6 T6c1a the tavern's rumour tells its region of the
//! map's thirds and its level, or its tile's terrain, never the tile (GAM-RUM-004; MCL-Q223 (3)
//! amends decision 284).
//!
//! In the original's order: a Grail object of radius 0 places it at its tile, no test, no draw; a
//! map without a Grail object has none unless the static map numbered an Obelisk (TWN-OBL-001),
//! else the place is drawn round the map's centre with the radius 127 on a drawn level. The
//! candidates are the tiles of the square box of the radius round the centre, clipped to the
//! original's margins, column outer, row inner, each diggable as the new game finds it
//! ([`diggable`]); none on the level: the other level, at most the map's levels passes; then one
//! of them uniformly. No candidate: no Grail (`TWN-QUIRK-31`, fixed by construction: the
//! original's flip on a one-level map reads past the tiles).

use alloc::sync::Arc;

use h3_kernel::{CanonicalHash, Rng, StateHasher};

use crate::ruleset::AdventureRuleset;
use crate::setup::{GrailSetup, Pos};
use crate::state::{AdventureState, StaticMap, enterable_terrain};

/// The box's radius round the map's centre without a Grail object (`grail_place` 0x4C0870: the
/// field's reset value, game +0x1F695).
const CENTRE_RADIUS: u8 = 127;

/// The box's first column and row (the original's margins 10 and 9 on the left and the top).
const FIRST: (i32, i32) = (10, 9);

/// How far the box's last column and row stay from the map's width (the original's `w − 10` and
/// `w − 9`: the width for both, so 9 columns on the right and, on a square map, 8 rows at the
/// bottom stay out).
const LAST: (i32, i32) = (10, 9);

impl StaticMap {
    /// The Grail's place (TWN-GRL-001; E09 T80b): the tile it lies under, as the new game drew it
    /// ([`AdventureState::place_grail`]), whether or not it lies buried there still
    /// ([`AdventureState::grail_buried`]); none without a Grail. The engine's alone: never in a
    /// view (decision 284).
    pub const fn grail(&self) -> Option<Pos> {
        self.grail
    }
}

impl AdventureState {
    /// Draws the Grail's place at the new game (TWN-GRL-001; E09 T80b, the town epic's design note
    /// §148): from the map's Grail object `grail` (its anchor and the low byte of its radius;
    /// `crate::MapSetup::grail`) and the static map's Obelisks, drawing from the setup stream
    /// `draws` (none for a radius of 0, one for the level of a map of two levels without a Grail
    /// object, one for the candidate when there are several). Where it places one, the static map
    /// keeps the tile ([`StaticMap::grail`]) and the Grail lies buried there
    /// ([`Self::grail_buried`]). The game calls it once, after every other setup draw (call 6: no
    /// earlier draw moves); nothing is told.
    // rule: TWN-GRL-001
    pub fn place_grail(
        &mut self,
        part: &AdventureRuleset,
        grail: Option<GrailSetup>,
        draws: &mut Rng,
    ) {
        if let Some(place) = place(self.map(), part, grail, draws) {
            Arc::make_mut(self.map_mut()).grail = Some(place);
            Arc::make_mut(self.merchants_mut()).grail = true;
        }
    }

    /// Whether the Grail lies buried at its place (TWN-GRL-001; [`StaticMap::grail`]): from the
    /// new game's draw until the dig that finds it (E09 T82). The engine's alone, as the place.
    pub fn grail_buried(&self) -> bool {
        self.merchants().grail
    }

    /// The state hash's Grail (v33, last; E09 T80b): 0 for no place, else 1, the place and
    /// whether the Grail lies buried there.
    pub(crate) fn hash_grail(&self, h: &mut StateHasher) {
        match self.map().grail {
            None => h.write_u8(0),
            Some(place) => {
                h.write_u8(1);
                place.hash_into(h);
                h.write_bool(self.merchants().grail);
            }
        }
    }
}

/// The Grail's place at the new game (TWN-GRL-001; `grail_place` 0x4C0870), drawn from `draws`:
/// none without a Grail.
// rule: TWN-GRL-001
// E24 M6 T6c1a (`TWN-STUB-25` lifted): the tavern's rumour reads this place, telling its region
// and level or its tile's terrain, never the tile (GAM-RUM-004; MCL-Q223 (3) amends decision 284).
fn place(
    map: &StaticMap,
    part: &AdventureRuleset,
    grail: Option<GrailSetup>,
    draws: &mut Rng,
) -> Option<Pos> {
    let (centre, radius) = match grail {
        Some(GrailSetup { anchor, radius: 0 }) => return Some(anchor),
        Some(GrailSetup { anchor, radius }) => (anchor, radius),
        None if map.obelisk_count() == 0 => return None,
        None => {
            // `random_between(1, levels) − 1` (`grail_level_roll` 0x4C08E6): no draw on one level.
            let levels = map.levels();
            let level = if levels > 1 {
                draws.below(u32::from(levels))
            } else {
                0
            };
            let level = u8::try_from(level).unwrap_or(0);
            let centre = Pos::new(map.width() / 2, map.height() / 2, level);
            (centre, CENTRE_RADIUS)
        }
    };
    // TWN-QUIRK-31: at most the map's levels passes, the second on the other level (a level past
    // the map's has no tile, so none of its candidates).
    let mut level = centre.level;
    for _ in 0..map.levels() {
        let at = Pos { level, ..centre };
        let count = candidates(map, part, at, radius).count();
        if count > 0 {
            // `random_between(0, count − 1)` (`grail_tile_roll` 0x4C0A05): no draw for one.
            let k = if count > 1 {
                draws.below(u32::try_from(count).unwrap_or(u32::MAX))
            } else {
                0
            };
            let k = usize::try_from(k).unwrap_or(0);
            return candidates(map, part, at, radius).nth(k);
        }
        level ^= 1;
    }
    None
}

/// The tiles of the square box of `radius` round `centre` on its level, clipped to the margins
/// ([`FIRST`], [`LAST`]: the width for the rows too, as the original), column outer, row inner,
/// that are [`diggable`]; a tile off the map is not.
fn candidates<'a>(
    map: &'a StaticMap,
    part: &'a AdventureRuleset,
    centre: Pos,
    radius: u8,
) -> impl Iterator<Item = Pos> + 'a {
    let (x, y, r) = (i32::from(centre.x), i32::from(centre.y), i32::from(radius));
    let width = i32::from(map.width());
    let columns = (x - r).max(FIRST.0)..=(x + r).min(width - LAST.0);
    let rows = (y - r).max(FIRST.1)..=(y + r).min(width - LAST.1);
    // The box starts at (10, 9), so every coordinate fits; one past a `u16` would be off the map.
    let coordinate = |value: i32| u16::try_from(value).unwrap_or(u16::MAX);
    columns
        .flat_map(move |column| rows.clone().map(move |row| (column, row)))
        .map(move |(column, row)| Pos::new(coordinate(column), coordinate(row), centre.level))
        .filter(move |&pos| diggable(map, part, pos))
}

/// Whether the tile at `pos` may hold the Grail as the new game finds it (the town epic's design
/// note §149's test without the dug Holes; the original's `tile_diggable` 0x4FCCF0): land, so
/// neither water nor rock; no object blocks it; no object is visited from it, an event's tile
/// included (the original's tile class 0; the Grail object is none of the static map's); no Hole
/// lies on it (in its draw list; the map's, [`crate::StaticTile::hole`]). A hero or a boat leaves
/// the tile as what lies under it (neither is an object of the static map). A tile off the map is
/// not diggable.
// rule: TWN-GRL-001
pub(crate) fn diggable(map: &StaticMap, part: &AdventureRuleset, pos: Pos) -> bool {
    let tile = map.at(pos);
    enterable_terrain(part, &tile)
        && !tile.blocked
        && !tile.visitable
        && !tile.hole
        && map.events_at(pos).is_empty()
}

#[cfg(test)]
mod tests;
