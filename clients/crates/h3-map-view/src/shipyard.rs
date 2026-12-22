//! A map Shipyard's visit and its boat dialog (E24 M6 T6a, *provisional*;
//! `docs/epics/E24-design-m6.md` §6.31): what `visit_shipyard` 0x49E2E0 shows a human after the
//! Shipyard is flagged the visitor's (`set_shipyard_owner` 0x4C6A30, an owner not of the
//! visitor's team): GENRLTXT 135 with the selected hero's name without a boat tile, 52 with a
//! boat or a hero on it, 330 below the price, else the boat dialog (`h3_ui::shipyard`, the
//! faction 0's boat whatever the Shipyard), whose Build builds a boat of kind 1 facing right on
//! the boat tile and takes the price.
//!
//! - **The facts** ([`visit`]): the boat tile in the Shipyard tile's word (bytes 1 and 2, 0xFF
//!   none: `shipyard_boat_tiles` 0x500DE0 found no water at the load), whether a boat or a hero
//!   stands there, the visitor's treasury against the price ([`PRICE`], the original's fixed
//!   1 000 gold and 10 wood).
//! - **The boxes** ([`refusal`]): OK boxes with no picture, their texts through the catalogue.
//! - **The dialog** ([`texts`], [`dialog`]): its texts through the catalogue, its facts for
//!   `h3_ui::shipyard`.
//!
//! *Not built:* the 64 boats' test (`boats_in_use` 0x4CCDD0, reached only with another object's
//! entrance on the boat tile, which the map never has: ADV-SHY-002), ADVEVENT 189 (no selected
//! hero: a click on the Shipyard from the map with none, not drawn), the click on an own
//! Shipyard from the map (click mode 8, `shipyard_use_case` 0x4085A8).

use alloc::string::String;

use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_ui::shipyard::{Shipyard, ShipyardLayout, Texts};
use h3_ui::text::{Args, Catalogue};

use crate::live::{Facing, LiveBoat};

/// The string catalogue's keys the dialog and the visit's boxes show texts by
/// (`clients/text/keys.toml`): the title, the cost's label, Build's and Cancel's status lines,
/// the boxes of no boat tile, the tile taken and the treasury short.
pub const KEYS: [&str; 7] = [
    "map.shipyard.title",
    "map.shipyard.cost",
    "map.shipyard.build",
    "map.shipyard.cancel",
    "map.shipyard.blocked",
    "map.shipyard.taken",
    "map.shipyard.poor",
];

/// A boat's price in gold and in wood (the dialog's fixed texts 0x5D20E0 and 0x5D2135, the
/// visit's test 0x49E567 and its payment 0x49E5F0).
pub const PRICE: [u32; 2] = [1000, 10];
/// The faction whose boat the map's dialog shows (`visit_shipyard` 0x49E582: 0).
pub const FACTION: u8 = 0;
/// The kind of boat a Shipyard builds (`create_boat`'s type 1 at 0x49E5A4).
pub const BOAT_KIND: u8 = 1;
/// A built boat's facing (`create_boat` 0x4BB250: 2).
pub const BOAT_FACING: Facing = Facing::Right;
/// The resources' places of wood and gold in a treasury (the original's order).
const WOOD: usize = 0;
const GOLD: usize = 6;
/// A word's byte that holds no boat tile.
const NONE: u8 = 0xFF;

/// What a Shipyard's visit shows a human after its flag (`visit_shipyard` 0x49E34D on).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visit {
    /// The boat dialog, its boat built on `tile`.
    Dialog {
        /// The boat tile; none where the viewer does not know it (live, before the engine's
        /// answer tells where the boat was built).
        tile: Option<Pos>,
    },
    /// No boat tile: GENRLTXT 135 with the selected hero's name (0x49E423).
    Blocked,
    /// A boat or a hero on the boat tile: GENRLTXT 52 (0x49E520).
    Taken,
    /// The treasury short of the price: GENRLTXT 330 (0x49E62C).
    Poor,
}

/// The boat tile a Shipyard tile's `word` holds (bytes 1 and 2, its column and its row), on
/// `level`; none for 0xFF.
#[must_use]
pub fn boat_tile(word: u32, level: u8) -> Option<Pos> {
    let [_, x, y, _] = word.to_le_bytes();
    (x != NONE && y != NONE).then_some(Pos { x, y, z: level })
}

/// What the visit shows by its facts (`visit_shipyard` 0x49E3A3 on): without a boat `tile`
/// [`Visit::Blocked`], with it `taken` (a boat or a hero there) [`Visit::Taken`], with
/// `resources` (the visitor's treasury, the original's order) short of [`PRICE`]
/// [`Visit::Poor`], else the dialog.
#[must_use]
pub fn visit(tile: Option<Pos>, taken: bool, resources: &[i32; 7]) -> Visit {
    let has = |place: usize, price: u32| i64::from(resources[place]) >= i64::from(price);
    match tile {
        None => Visit::Blocked,
        Some(_) if taken => Visit::Taken,
        Some(_) if !has(GOLD, PRICE[0]) || !has(WOOD, PRICE[1]) => Visit::Poor,
        Some(tile) => Visit::Dialog { tile: Some(tile) },
    }
}

/// Where a refusal's box stands (`visit_shipyard` 0x49E53E: GENRLTXT 52's at (208, 40), the
/// message box's corner; recorded, `shipyard-taken`); none: centred, as every other.
#[must_use]
pub const fn placed(visit: Visit) -> Option<[i32; 2]> {
    match visit {
        Visit::Taken => Some([208, 40]),
        _ => None,
    }
}

/// The boat Build puts on `tile` (`create_boat` 0x4BB250: kind 1, facing 2, no captain).
#[must_use]
pub const fn boat(tile: Pos) -> LiveBoat {
    LiveBoat {
        at: tile,
        kind: BOAT_KIND,
        facing: BOAT_FACING,
    }
}

/// The treasury's change Build makes, `price` (gold, wood) taken (0x49E5F0), in the original's
/// order.
#[must_use]
pub fn paid([gold, wood]: [u32; 2]) -> [i32; 7] {
    let mut change = [0; 7];
    change[GOLD] = -i32::try_from(gold).unwrap_or(i32::MAX);
    change[WOOD] = -i32::try_from(wood).unwrap_or(i32::MAX);
    change
}

/// The box's text of a visit that opens no dialog, the hero named `hero` (135's); none for the
/// dialog.
#[must_use]
pub fn refusal(visit: Visit, hero: &str, texts: &Catalogue) -> Option<String> {
    Some(match visit {
        Visit::Dialog { .. } => return None,
        Visit::Blocked => texts.text(KEYS[4], &Args::new().text("name", hero)),
        Visit::Taken => texts.text(KEYS[5], &Args::new()),
        Visit::Poor => texts.text(KEYS[6], &Args::new()),
    })
}

/// The dialog's texts (the title, the cost's label, the status lines).
#[must_use]
pub fn texts(texts: &Catalogue) -> Texts {
    let text = |key: &str| texts.text(key, &Args::new());
    Texts {
        title: text(KEYS[0]),
        cost: text(KEYS[1]),
        build: text(KEYS[2]),
        cancel: text(KEYS[3]),
    }
}

/// The map's dialog's facts: the faction 0's boat with its `frames` in its group (its DEF's,
/// the caller's), the `price` (gold, wood: a recording's [`PRICE`], play's the engine's offer's),
/// Build enabled (the visit opens it only when the treasury pays, so always).
#[must_use]
pub fn dialog(layout: &ShipyardLayout, frames: u32, price: [u32; 2]) -> Shipyard {
    Shipyard {
        boat: layout.boat(FACTION).map(String::from),
        frames,
        price,
        build: true,
    }
}

/// A town's dialog's facts (E24 M7 T6e1, design-m7 §7.65: `town_screen_proc` 0x5D36F4 passes the
/// town's faction): the faction's boat (none for a faction without a Shipyard) with its `frames`
/// in its group, the `price` (gold, wood: the rules', [`town_price`]; the original's its code's
/// and the dialog's fixed strings, [`PRICE`]), Build
/// enabled while the viewer's `treasury` (wood to gold) holds the price (0x5D2473, 0x5D2491: the
/// town's own test, no treasury test before the dialog) and the turn is the viewer's (`waiting`
/// another player's: the original's 0x5D2433, a current player not human; E24 M8 T5b2c3b).
#[must_use]
pub fn town(
    layout: &ShipyardLayout,
    (faction, frames): (u8, u32),
    (treasury, price): (&[i32; 7], [u32; 2]),
    waiting: bool,
) -> Shipyard {
    let holds = |resource: usize, price: u32| {
        treasury
            .get(resource)
            .is_some_and(|&have| i64::from(have) >= i64::from(price))
    };
    Shipyard {
        boat: layout.boat(faction).map(String::from),
        frames,
        price,
        build: !waiting && holds(GOLD, price[0]) && holds(WOOD, price[1]),
    }
}

/// The price of a town's boat in `rules` (gold, wood), as the engine charges it (TWN-SHY-001:
/// the town part's `boat_price`; T6E-10); the original's without a town part. Another resource's
/// amount has no place in the dialog (none in the original's packs).
#[must_use]
pub fn town_price(rules: &GameRuleset) -> [u32; 2] {
    rules.towns().params().map_or(PRICE, |params| {
        [GOLD, WOOD].map(|resource| {
            (params.boat_price.iter())
                .filter(|(of, _)| usize::from(of.raw()) == resource)
                .map(|&(_, amount)| amount)
                .sum()
        })
    })
}

#[cfg(test)]
mod tests;
