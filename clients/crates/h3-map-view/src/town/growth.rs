//! A creature cell's growth box (E24 M7 T2c2a; `docs/epics/E24-design-m7.md` §7.6, §7.17): the
//! right-click text `town_creature_panel` 0x5C5B40 gives each cell, GENRLTXT 590 ("Weekly %s
//! growth is %d") and, when the week's growth exceeds the creature's own, GENRLTXT 591 ("Basic
//! growth %d") with a line per bonus, each taken off the rest in the original's order: the castle's
//! (`town_castle_growth` 0x5BF570, named by the Castle, the Citadel or the Fort standing), for an
//! owned town the Statue of Legion's (`town_statue_growth` 0x5BF810) and the level's Legion piece's
//! (`town_legion_growth` 0x5BF900), the horde's (`town_horde_growth` 0x5BF770, named by
//! `town_horde_building` 0x5BF6D0), the owner's dwellings' (the town's +0x118, GENRLTXT 592), and
//! with the Grail ever built what is left under its name.
//!
//! [`Growth`] holds a cell's numbers, [`of`] takes them from the engine's ruleset (the creature's
//! growth and horde growth, the faction's hordes and Grail building) with the town's buildings and
//! the week's total, [`text`] writes the box's text. The Statue's and the Legion's shares are the
//! game's (its heroes' artifacts, `h3_towns::GrowthInputs`): none in the stills' facts; in play
//! since E24 M7's T90 read-in (design-m7 §7.56) the town screen's answer's
//! (`GameQuery::TownScreen`, [`Growth::with_map`]).

use alloc::format;
use alloc::string::String;

use h3_game::GameRuleset;
use h3_ui::text::{Args, Catalogue};

use super::Buildings;

/// The string catalogue's keys the growth box shows texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 6] = [
    "map.town.growth-help",
    "map.town.growth-basic",
    "map.town.growth-line",
    "map.town.growth-plus",
    "map.town.growth-external",
    "map.town.fort-name",
];

/// The factions' keys in the packs by the original's town codes (`h3_map`'s import).
pub(crate) const FACTION_KEYS: [&str; 9] = [
    "base:castle",
    "base:rampart",
    "base:tower",
    "base:inferno",
    "base:necropolis",
    "base:dungeon",
    "base:stronghold",
    "base:fortress",
    "ab:conflux",
];

/// The first of the Legion's pieces by level, from level 2 (artifacts 118 to 122: the Legion's
/// Legs to its Head, `town_creature_panel`'s switch 0x5C5E9C).
const LEGION: u32 = 118;
/// The Statue of Legion (artifact 133).
const STATUE: u32 = 133;
/// The most a creature's name is taken for (`town_creature_panel` 0x5C5C5C: past 150 the empty
/// name).
const LAST_NAMED: u32 = 150;

/// A cell's week of growth as its box tells it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Growth {
    /// The creature (the original's number).
    pub creature: u32,
    /// Its level, from 0 (the Legion's pieces are by level).
    pub level: u8,
    /// The week's growth with every bonus (`town_dwelling_growth` 0x5BFB60: the cell's "+%d").
    pub total: i32,
    /// The creature's own growth (the record's +0x44).
    pub base: i32,
    /// The castle's share and the fort building standing (7 to 9) that names it.
    pub castle: Option<(u8, i32)>,
    /// The Statue of Legion's share (an owned town's).
    pub statue: i32,
    /// The level's Legion piece's share (an owned town's).
    pub legion: i32,
    /// The horde's share and its building.
    pub horde: Option<(u8, i32)>,
    /// The owner's dwellings' share.
    pub external: i32,
    /// Whether the Grail's building was ever built (26).
    pub grail: bool,
}

/// A cell's growth from the engine's `rules`: the faction `faction`'s (the original's code)
/// creature of `level` (from 0), upgraded or not, in a town of `town`'s buildings whose week's
/// growth is `total`; the creature's own growth and horde growth the core's, the castle's share
/// by the fort standing (the Castle the whole, the Citadel half, rounded down: TWN-GRO-001's step
/// 3), the horde the faction's horde building of the level ever built, the Grail the faction's
/// `grail` building ever built; `external` the owner's dwellings'. None for a faction or a
/// level the rules lack.
#[must_use]
pub fn of(
    rules: &GameRuleset,
    (faction, level, upgraded): (u8, u8, bool),
    town: Buildings<'_>,
    (creature, total, external): (u32, i32, i32),
) -> Option<Growth> {
    let record = FACTION_KEYS
        .get(usize::from(faction))
        .and_then(|key| rules.core().faction_by_key(key))
        .and_then(|f| rules.towns().town(f))?;
    let info = record
        .creatures
        .get(usize::from(level))
        .map(|at| {
            if upgraded {
                at.step(1).unwrap_or(at.base())
            } else {
                at.base()
            }
        })
        .and_then(|id| rules.core().creature(id))?;
    let base = i32::from(info.growth);
    let castle = if town.standing.contains(&9) {
        Some((9, base))
    } else if town.standing.contains(&8) {
        Some((8, base / 2))
    } else {
        None
    };
    let ever = |original: Option<u8>| original.is_some_and(|b| town.every_built.contains(&b));
    let horde = record
        .buildings
        .iter()
        .filter(|b| ever(b.original_id))
        .find(|b| {
            b.roles
                .horde
                .is_some_and(|h| h.line == level + 1 && (h.step != 0) == upgraded)
        })
        .and_then(|b| b.original_id.map(|id| (id, i32::from(info.horde_growth))));
    let grail = record
        .buildings
        .iter()
        .any(|b| b.roles.grail && ever(b.original_id));
    Some(Growth {
        creature,
        level,
        total,
        base,
        castle,
        statue: 0,
        legion: 0,
        horde,
        external,
        grail,
    })
}

impl Growth {
    /// The growth with the owner's Statue share `share_bp` (basis points) and the level's Legion
    /// `legion` (E24 M7's T90 read-in, design-m7 §7.56; E09 design §168.2: the town screen's
    /// answer, `TownScreen::share_bp` and `legion[level − 1]`): the Statue's line the base and the
    /// castle's share together times the share ÷ 10 000 (TWN-GRO-001, `h3_towns::growth`'s order),
    /// the Legion's as told; the Grail's line keeps the rest ([`text`]).
    #[must_use]
    pub fn with_map(self, share_bp: u16, legion: i32) -> Self {
        let castle = self.castle.unwrap_or_default().1;
        Self {
            statue: (self.base + castle) * i32::from(share_bp) / 10_000,
            legion,
            ..self
        }
    }
}

/// `n` with its sign, as `%+d` writes it.
fn signed(n: i32) -> String {
    format!("{n:+}")
}

/// The growth box's text of `growth` in a town of `faction` (`town_creature_panel`'s right-click
/// text): GENRLTXT 590 with the creature's singular and the week's total; then, when the total
/// exceeds the creature's own growth, GENRLTXT 591 with it and each bonus present in the original's
/// order, each taken off the rest: the castle's ("\n%s %+d", the fort's name of BLDGNEUT), the
/// Statue's and the Legion piece's ("\n%s +%d", the artifacts' names), the horde's ("\n%s +%d",
/// its building's name), the owner's dwellings' (GENRLTXT 592), and with the Grail ever built
/// what is left under the Grail's name ("\n%s %+d").
#[must_use]
pub fn text(growth: &Growth, faction: u8, texts: &Catalogue) -> String {
    let name = if growth.creature <= LAST_NAMED {
        texts.text(
            &format!("creature.{}", growth.creature),
            &Args::new().count(1),
        )
    } else {
        String::new()
    };
    let mut out = texts.text(
        KEYS[0],
        &Args::new()
            .text("creature", &name)
            .number("count", i64::from(growth.total)),
    );
    let mut rest = growth.total - growth.base;
    if rest <= 0 {
        return out;
    }
    out.push_str(&texts.text(
        KEYS[1],
        &Args::new().number("count", i64::from(growth.base)),
    ));
    let line = |name: &str, n: i32| {
        texts.text(
            KEYS[2],
            &Args::new().text("name", name).text("count", &signed(n)),
        )
    };
    let plus = |name: &str, n: i32| {
        texts.text(
            KEYS[3],
            &Args::new().text("name", name).number("count", i64::from(n)),
        )
    };
    if let Some((fort, share)) = growth.castle.filter(|&(_, share)| share > 0) {
        let context = match fort {
            9 => "castle",
            8 => "citadel",
            _ => "fort",
        };
        let fort_name = texts.text(KEYS[5], &Args::new().context(context));
        out.push_str(&line(&fort_name, share));
        rest -= share;
    }
    if growth.statue > 0 {
        out.push_str(&plus(&artifact(STATUE, texts), growth.statue));
        rest -= growth.statue;
    }
    if growth.legion > 0 {
        let piece = LEGION + u32::from(growth.level.saturating_sub(1));
        out.push_str(&plus(&artifact(piece, texts), growth.legion));
        rest -= growth.legion;
    }
    if let Some((building, share)) = growth.horde.filter(|&(_, share)| share > 0) {
        out.push_str(&plus(
            &super::hover::special_name(faction, building, texts),
            share,
        ));
        rest -= share;
    }
    if growth.external > 0 {
        out.push_str(&texts.text(
            KEYS[4],
            &Args::new().text("count", &signed(growth.external)),
        ));
        rest -= growth.external;
    }
    if rest > 0 && growth.grail {
        out.push_str(&line(&super::hover::special_name(faction, 26, texts), rest));
    }
    out
}

/// An artifact's name (`artifact.<n>`).
fn artifact(n: u32, texts: &Catalogue) -> String {
    texts.text(&format!("artifact.{n}"), &Args::new())
}

#[cfg(test)]
mod tests;
