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
//! - **Used from afar** ([`own`]; E24 M6 T9, design-m6 §6.65: the click on a Shipyard of the player's
//!   team, `crate::timeline`'s mode 8): the same by the view, which tells the boat tile to the
//!   owner's team; ADVEVENT 189 in place of 135 with no hero selected (a player without one).
//!
//! *Not built:* the 64 boats' test (`boats_in_use` 0x4CCDD0, reached only with another object's
//! entrance on the boat tile, which the map never has: ADV-SHY-002).

use alloc::string::String;

use h3_adventure::{ObjectKind, ObjectTypeId, TileMask};
use h3_content::ResourceId;
use h3_game::GameRuleset;
use h3_map::model::Pos;
use h3_protocol::wire::game::{
    AdventureCommand, GameCommand, GameObservation, Object, Pos as WirePos,
};
use h3_ui::shipyard::{Shipyard, ShipyardLayout, Texts};
use h3_ui::text::{Args, Catalogue};

use crate::live::{Facing, LiveBoat};

/// The string catalogue's keys the dialog and the visit's boxes show texts by
/// (`clients/text/keys.toml`): the title, the cost's label, Build's and Cancel's status lines,
/// the boxes of no boat tile, the tile taken and the treasury short, and of no boat tile with no
/// hero selected.
pub const KEYS: [&str; 8] = [
    "map.shipyard.title",
    "map.shipyard.cost",
    "map.shipyard.build",
    "map.shipyard.cancel",
    "map.shipyard.blocked",
    "map.shipyard.taken",
    "map.shipyard.poor",
    "map.shipyard.blocked-alone",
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
    shown(tile, taken, has(GOLD, PRICE[0]) && has(WOOD, PRICE[1]))
}

/// [`visit`] of a treasury that `pays` or not.
const fn shown(tile: Option<Pos>, taken: bool, pays: bool) -> Visit {
    match tile {
        None => Visit::Blocked,
        Some(_) if taken => Visit::Taken,
        Some(_) if !pays => Visit::Poor,
        Some(_) => Visit::Dialog { tile },
    }
}

/// A Shipyard the viewer uses from afar ([`own`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Own {
    /// Its type and anchor, as the engine's `BuildBoat` names it.
    pub object: (u16, WirePos),
    /// What its use shows.
    pub visit: Visit,
    /// The engine's price, gold and wood.
    pub price: [u32; 2],
}

impl Own {
    /// The engine's command its Build sends (ADV-SHY-003).
    #[must_use]
    pub const fn build(&self) -> GameCommand {
        let (object_type, anchor) = self.object;
        GameCommand::Adventure {
            command: AdventureCommand::BuildBoat {
                object_type,
                anchor,
            },
        }
    }
}

/// The Shipyard of `view` one of whose blocked or visitable tiles is `at` (E24 M6 T9, design-m6
/// §6.65): what its use from afar shows by the view: its boat tile, told to its owner's team alone,
/// a boat or a hero seen there, the treasury against the price of `rules`; none without one there.
#[must_use]
pub fn own(view: &GameObservation, rules: &GameRuleset, at: [i32; 3]) -> Option<Own> {
    let covers = |o: &Object| {
        // Columns to the left of the anchor, rows above it.
        let off = |anchor: u16, at: i32| u8::try_from(i32::from(anchor) - at).ok();
        let tiles = TileMask::from_bits(o.blocked.0 | o.visitable.0);
        i32::from(o.anchor.level) == at[2]
            && (off(o.anchor.x, at[0]).zip(off(o.anchor.y, at[1])))
                .is_some_and(|(column, row)| tiles.contains(column, row))
    };
    (view.adventure.objects.iter())
        .filter(|o| covers(o))
        .find_map(|o| {
            let id = ObjectTypeId::from_raw(o.object_type);
            let Some(ObjectKind::Shipyard { price, .. }) =
                rules.adventure().object_type(id).map(|ty| &ty.kind)
            else {
                return None;
            };
            let amount = |place: usize| {
                let mut told = (price.iter()).filter(|p| usize::from(p.0.raw()) == place);
                told.next().map_or(0, |p| p.1)
            };
            let has = |place: usize| view.treasury.get(place).copied().unwrap_or(0);
            let price = [amount(GOLD), amount(WOOD)];
            let pays = has(GOLD) >= price[0] && has(WOOD) >= price[1];
            let taken = o.boat_tile.is_some_and(|tile| {
                view.adventure.boats.iter().any(|b| b.tile == tile)
                    || view.adventure.heroes.iter().any(|h| h.pos == tile)
            });
            let tile = o.boat_tile.and_then(|p| {
                Some(Pos {
                    x: u8::try_from(p.x).ok()?,
                    y: u8::try_from(p.y).ok()?,
                    z: p.level,
                })
            });
            Some(Own {
                object: (o.object_type, o.anchor),
                visit: shown(tile, taken, pays),
                price,
            })
        })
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

/// The box's text of a visit that opens no dialog, the hero named `hero` (135's; empty: none
/// selected, ADVEVENT 189 at 0x49E3DC); none for the dialog.
#[must_use]
pub fn refusal(visit: Visit, hero: &str, texts: &Catalogue) -> Option<String> {
    Some(match visit {
        Visit::Dialog { .. } => return None,
        Visit::Blocked if hero.is_empty() => texts.text(KEYS[7], &Args::new()),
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

/// A boat's price in a town as `rules` give it (`TownParams::boat_price`, what the engine
/// charges; E24 M6 T8, R5-5); nothing without the town part.
#[must_use]
pub fn town_price(rules: &GameRuleset) -> &[(ResourceId, u32)] {
    rules.towns().params().map_or(&[], |p| &p.boat_price)
}

/// A town's dialog's facts (E24 M7 T6e1, design-m7 §7.65: `town_screen_proc` 0x5D36F4 passes the
/// town's faction): the faction's boat (none for a faction without a Shipyard) with its `frames`
/// in its group, the rules' `price` ([`town_price`]; since E24 M6 T8, R5-5, no longer the
/// original's code's: its gold and its wood shown, the dialog's two places), Build enabled while
/// the viewer's `treasury` (wood to gold) holds all of the price (0x5D2473, 0x5D2491: the town's
/// own test, no treasury test before the dialog) and the turn is the viewer's (`waiting` another
/// player's: the original's 0x5D2433, a current player not human; E24 M8 T5b2c3b).
#[must_use]
pub fn town(
    layout: &ShipyardLayout,
    (faction, frames): (u8, u32),
    (treasury, price): (&[i32; 7], &[(ResourceId, u32)]),
    waiting: bool,
) -> Shipyard {
    let of = |place: usize| {
        (price.iter())
            .filter(|(resource, _)| resource.index() == place)
            .fold(0_u32, |sum, &(_, amount)| sum.saturating_add(amount))
    };
    let pays = price.iter().all(|&(resource, amount)| {
        (treasury.get(resource.index())).is_some_and(|&have| i64::from(have) >= i64::from(amount))
    });
    Shipyard {
        boat: layout.boat(faction).map(String::from),
        frames,
        price: [of(GOLD), of(WOOD)],
        build: !waiting && pays,
    }
}

#[cfg(test)]
mod tests;
