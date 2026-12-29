//! Terrain: the native-terrain bonus (BAT-TER-001) and random obstacles (BAT-GEO-004), both as a
//! special battlefield changes them (E04c: BAT-TER-002, BAT-TER-006).
//!
//! Obstacle generation runs *before* the battle starts (the caller puts the hexes into
//! `BattleSetup::obstacles`, 03-domain "Seams"), with the draws the caller chooses: a random stream
//! of the engine's (`StreamId::OBSTACLES` in the tools, [`generate_setup_obstacles`]) or the
//! original's own generator ([`generate_original_obstacles`]), which gives the original's obstacles
//! for the seed it takes from a battle's map tile (`installation.md` §7.66). The algorithm is the
//! original's (0x466290, §7.26), first ported from VCMI (`BattleInfo::setupBattle`, 1.7.5), which
//! differs from it in the anchor's row and in drawing a type again (BAT-Q50).

use alloc::vec::Vec;

use h3_content::{CreatureTypeId, TerrainId};
use h3_content_battle::{BattleRuleset, BattlefieldId, ObstacleType};
use h3_contracts::{BattleSetup, FortLevel, Obstacle};
use h3_kernel::Rng;
use h3_kernel::rng::CrtRand;

use crate::geometry::{Field, Hex, HexSet};

/// Whether creatures of type `creature` fight on their native terrain: their faction's native
/// terrain is the battle's (neutral creatures have none) (BAT-TER-001).
// rule: BAT-TER-001
pub(crate) fn is_native(
    ruleset: &BattleRuleset,
    creature: CreatureTypeId,
    terrain: Option<TerrainId>,
) -> bool {
    let native = ruleset
        .creature_info(creature)
        .and_then(|i| i.faction)
        .and_then(|f| ruleset.factions().get(f.index()))
        .and_then(|f| f.native_terrain);
    native.is_some() && native == terrain
}

/// The terrain whose natives get the native bonus in a battle of `setup`: its terrain, none on a
/// battlefield with `no_native` (BAT-TER-006; the original's 0x43D7C1: no stack is native on
/// Cursed Ground). An unknown battlefield key counts as none (the setup refuses it).
// rule: BAT-TER-006
pub(crate) fn native_terrain(ruleset: &BattleRuleset, setup: &BattleSetup) -> Option<TerrainId> {
    let no_native = setup
        .battlefield
        .as_ref()
        .and_then(|k| ruleset.battlefield_by_key(k.as_str()))
        .and_then(|b| ruleset.battlefield(b))
        .is_some_and(|b| b.no_native);
    setup.terrain.filter(|_| !no_native)
}

/// The obstacle generator's draws (BAT-GEO-004): the engine's, or the original's one by one.
trait Draws {
    /// A number in `low..=high`, uniformly.
    fn range(&mut self, low: u32, high: u32) -> u32;

    /// Takes one of the candidates in `pool` that `fits` accepts, uniformly, out of it and gives
    /// what `fits` made of it, or `None` if it accepts none. What becomes of the candidates it
    /// refuses is open: no later take of the same `fits` would give them.
    fn take<T, R>(&mut self, pool: &mut Vec<T>, fits: impl Fn(&T) -> Option<R>) -> Option<R>;
}

/// The engine's stream: one draw among the candidates that fit.
impl Draws for Rng {
    fn range(&mut self, low: u32, high: u32) -> u32 {
        self.range_inclusive(low, high)
    }

    fn take<T, R>(&mut self, pool: &mut Vec<T>, fits: impl Fn(&T) -> Option<R>) -> Option<R> {
        let mut fitting: Vec<(usize, R)> = pool
            .iter()
            .enumerate()
            .filter_map(|(at, candidate)| fits(candidate).map(|found| (at, found)))
            .collect();
        let count = u32::try_from(fitting.len()).ok().filter(|&n| n > 0)?;
        let (at, found) = fitting.swap_remove(self.below(count) as usize);
        pool.remove(at);
        Some(found)
    }
}

/// The original's generator: its `random_between` (0x50B230), and its sampler without repetition
/// (0x50C6E0, 0x50C740), which draws a candidate among all those not drawn yet until one fits, the
/// refused ones gone too, and the last one left without a draw.
impl Draws for CrtRand {
    fn range(&mut self, low: u32, high: u32) -> u32 {
        low + self.rand() % (high - low + 1)
    }

    fn take<T, R>(&mut self, pool: &mut Vec<T>, fits: impl Fn(&T) -> Option<R>) -> Option<R> {
        while !pool.is_empty() {
            let at = if pool.len() > 1 {
                self.rand() as usize % pool.len()
            } else {
                0
            };
            if let Some(found) = fits(&pool.remove(at)) {
                return Some(found);
            }
        }
        None
    }
}

/// The hexes obstacle `o` blocks with its anchor at `(x, y)` (bottom-left hex), or `None` if the
/// placement is not allowed: the anchor needs `height` rows above it (the original's 0x46608D:
/// its row is at least the height; VCMI wants one more), a standable hex (column ≥ 1
/// with the original's one side column) that is not `taken` and `width` columns to its right
/// within the first `field width − 2` columns; every blocked hex must be
/// on the field, not `taken`, and in columns 3 to `field width − 4` (the two columns next to each
/// army's starting column stay free). `taken` holds the hexes blocked so far and the earlier
/// usual obstacles' anchors (the original's flags `0x3F`, 0x4660BD and 0x46612B, which hold the
/// anchor bit `0x1` also where a type does not block its anchor; `installation.md` §7.66). From
/// an odd row, blocked hexes in even rows shift one column left, so that `(1, -1)` is always the
/// top-right neighbour.
fn placement(
    field: Field,
    width: i32,
    o: &ObstacleType,
    anchor: Hex,
    taken: HexSet,
) -> Option<HexSet> {
    let (x, y) = field.coords(anchor);
    if y < i32::from(o.height)
        || !field.is_standable(anchor)
        || x + i32::from(o.width) > width - 2
        || taken.contains(anchor)
    {
        return None;
    }
    let mut hexes = HexSet::new();
    for &(dx, dy) in &o.blocked {
        let ty = y + i32::from(dy);
        let shift = i32::from(y % 2 == 1 && ty % 2 == 0);
        let tx = x + i32::from(dx) - shift;
        let hex = field
            .hex(tx, ty)
            .filter(|h| !taken.contains(*h) && (3..=width - 4).contains(&tx))?;
        hexes.insert(hex);
    }
    Some(hexes)
}

/// Generates the obstacles of a battle on `terrain` without a special battlefield (BAT-GEO-004):
/// [`generate_battlefield_obstacles`] with none.
pub fn generate_obstacles(
    ruleset: &BattleRuleset,
    terrain: TerrainId,
    rng: &mut Rng,
) -> Vec<Obstacle> {
    generate_battlefield_obstacles(ruleset, terrain, None, rng)
}

/// Generates the obstacles of a battle of `setup` on its terrain and its special battlefield
/// (BAT-GEO-004), or none without a terrain, at a town with a fort (BAT-SIE-001: none in a
/// siege under SoD rules; the usual ones a Stronghold with a Citadel gets under older rules,
/// survey S-29, are for whoever derives the siege) or in a creature bank's battle (the original's
/// `battle_obstacles` 0x4662B3, before the boats' hexes too; ADR-0022 point 8). An unknown
/// battlefield key counts as none (the setup refuses it when the battle starts).
pub fn generate_setup_obstacles(
    ruleset: &BattleRuleset,
    setup: &BattleSetup,
    rng: &mut Rng,
) -> Vec<Obstacle> {
    setup_obstacles(ruleset, setup, rng)
}

/// [`generate_setup_obstacles`] with the original's own draws, in its order: the obstacles the
/// original places in the battle, given its C runtime's `rand` as it stands when its
/// `battle_obstacles` (0x466290) begins. The order of the ruleset's obstacle types is the
/// sampler's, so it must be the original's tables' (91 usual types, 34 absolute ones: the packs'
/// with `sod`; without it the draws among the types differ, `BAT-STUB-25`).
// rule: BAT-GEO-004
// stub: BAT-STUB-25
pub fn generate_original_obstacles(
    ruleset: &BattleRuleset,
    setup: &BattleSetup,
    rand: &mut CrtRand,
) -> Vec<Obstacle> {
    setup_obstacles(ruleset, setup, rand)
}

/// The obstacles of a battle of `setup` with `draws` ([`generate_setup_obstacles`]).
fn setup_obstacles(
    ruleset: &BattleRuleset,
    setup: &BattleSetup,
    draws: &mut impl Draws,
) -> Vec<Obstacle> {
    let battlefield = setup
        .battlefield
        .as_ref()
        .and_then(|k| ruleset.battlefield_by_key(k.as_str()));
    let walled = setup.siege.is_some_and(|s| s.fort >= FortLevel::Fort);
    setup
        .terrain
        .filter(|_| !walled && !setup.creature_bank)
        .map_or_else(Vec::new, |t| {
            battlefield_obstacles(ruleset, t, battlefield, draws)
        })
}

/// Generates the obstacles of a battle on `terrain` and `battlefield` (BAT-GEO-004), in the order
/// placed, each with its hexes in hex order and its type's key. A battlefield with fixed blocked
/// hexes (two boats) gets them as one absolute obstacle without a type, and nothing else. Otherwise
/// the obstacle types are the battlefield's own when it has them, else the terrain's (the
/// original's 0x466290, `installation.md` §7.26), and: block 5–12 hexes; with 40 % chance first
/// place one absolute obstacle of those types (it counts half its hexes; no anchor); then, while
/// hexes remain to be blocked, draw a usual obstacle type uniformly among those not drawn yet
/// (each at most once a battle: the original's sampler over the types, set up once at
/// 0x4667F8) and place it at a uniformly chosen allowed anchor (rows 1 to `height − 2`; the
/// obstacle keeps it; neither it nor a hex it blocks is blocked or an earlier obstacle's anchor),
/// or pass over it if it has none (0x466858); stop when no type is left.
/// An unknown battlefield counts as none.
// Derived from VCMI lib/battle/BattleInfo.cpp @ 1.7.5, GPL-2.0-or-later, (c) VCMI authors
// rule: BAT-GEO-004
pub fn generate_battlefield_obstacles(
    ruleset: &BattleRuleset,
    terrain: TerrainId,
    battlefield: Option<BattlefieldId>,
    rng: &mut Rng,
) -> Vec<Obstacle> {
    battlefield_obstacles(ruleset, terrain, battlefield, rng)
}

/// The obstacles on `terrain` and `battlefield` with `draws` ([`generate_battlefield_obstacles`]).
fn battlefield_obstacles<'r>(
    ruleset: &'r BattleRuleset,
    terrain: TerrainId,
    battlefield: Option<BattlefieldId>,
    draws: &mut impl Draws,
) -> Vec<Obstacle> {
    let params = ruleset.battle().field;
    let field = Field::new(params);
    let (width, height) = (i32::from(params.width), i32::from(params.height));
    let battlefield = battlefield.and_then(|b| ruleset.battlefield(b).map(|f| (b, f)));
    if let Some((_, f)) = battlefield.filter(|(_, f)| !f.blocked.is_empty()) {
        // The compiler checked that they are distinct standable hexes of the field.
        let hexes = f.blocked.iter().fold(HexSet::new(), |mut set, &h| {
            set.insert(Hex(h));
            set
        });
        return alloc::vec![Obstacle {
            hexes: hexes.iter().map(|h| h.0).collect(),
            anchor: None,
            kind: None,
        }];
    }
    let own = battlefield.filter(|(_, f)| f.own_obstacles).map(|(b, _)| b);
    // Every absolute or every usual type, in the ruleset's order (the original's samplers'), and
    // whether one belongs on this ground.
    let types = |absolute: bool| -> Vec<&'r ObstacleType> {
        ruleset
            .obstacles()
            .iter()
            .filter(|o| o.absolute == absolute)
            .collect()
    };
    let belongs = |&o: &&'r ObstacleType| {
        own.map_or(o.terrains.contains(&terrain), |b| {
            o.battlefields.contains(&b)
        })
        .then_some(o)
    };
    let mut blocked = HexSet::new();
    // The usual obstacles' anchors placed so far (the absolute obstacle has none).
    let mut anchored = HexSet::new();
    let mut out = Vec::new();
    let piece = |o: &ObstacleType, hexes: HexSet, anchor: Option<Hex>| Obstacle {
        hexes: hexes.iter().map(|h| h.0).collect(),
        anchor: anchor.map(|a| a.0),
        kind: Some(o.key.clone()),
    };
    // 5..=12 always fits in an i32.
    let mut to_block = i32::try_from(draws.range(5, 12)).unwrap_or(0);
    if draws.range(1, 100) <= 40
        && let Some(o) = draws.take(&mut types(true), belongs)
    {
        // The compiler checked that absolute obstacles block hexes of the field.
        let hexes = o
            .blocked
            .iter()
            .filter_map(|&(x, y)| field.hex(i32::from(x), i32::from(y)))
            .fold(HexSet::new(), |mut set, h| {
                set.insert(h);
                set
            });
        blocked = blocked.union(hexes);
        out.push(piece(o, hexes, None));
        to_block -= i32::try_from(o.blocked.len() / 2).unwrap_or(i32::MAX);
    }
    // The types not drawn yet.
    let mut usual = types(false);
    // Anchors from row 1, column 1 to row `height − 2`, column `width − 2`, in hex order.
    let first = u8::try_from(width + 1).unwrap_or(u8::MAX);
    let last = u8::try_from((height - 1) * width - 2).unwrap_or(0);
    while to_block > 0 {
        let Some(o) = draws.take(&mut usual, belongs) else {
            break;
        };
        let taken = blocked.union(anchored);
        let at =
            |&anchor: &Hex| placement(field, width, o, anchor, taken).map(|hexes| (anchor, hexes));
        let mut anchors = (first..=last).map(Hex).collect();
        let Some((anchor, hexes)) = draws.take(&mut anchors, at) else {
            continue;
        };
        blocked = blocked.union(hexes);
        anchored.insert(anchor);
        out.push(piece(o, hexes, Some(anchor)));
        to_block -= i32::try_from(o.blocked.len()).unwrap_or(i32::MAX);
    }
    out
}

/// The hexes obstacle `o` blocks at `anchor` on an empty field (tests only).
#[cfg(test)]
pub(crate) fn placement_for_tests(field: Field, o: &ObstacleType, anchor: Hex) -> Option<Vec<u8>> {
    placement(field, 17, o, anchor, HexSet::new()).map(|s| s.iter().map(|h| h.0).collect())
}
