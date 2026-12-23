//! A player's world of the towns (E31 T6e3; ADR-0030 point 14 as amended at T6d,
//! `docs/epics/E31-design.md` §5, survey §5.2's rows 17, 18, 24, 29 and 38): a copy of the town
//! store in which everything the player may not know of a town (`docs/06-security.md`, "Towns";
//! `h3_game`'s town views, TWN-VEW-001 to -004) is what the player is shown or a plain guess from
//! it. Trusted tooling beside the views, as `h3_adventure`'s `state/world.rs`: **a change of what
//! a viewer is shown of a town changes this file in the same change** (the town lane's
//! `TRAPS.md`).
//!
//! What it keeps, by what the viewer is shown ([`TownShown`], the caller's: `h3_game` passes the
//! levels of its views, E31 T6e4):
//! - **The towns' slots** (AI-Q82 (3)): every `TownId` up to the highest the viewer is shown keeps
//!   its place; one below it that it is not shown is a placeholder (the part's first record's
//!   faction, its standard set of a neutral town without a fort: [`standard`]); none past it.
//! - **A town shown its buildings** (its owner's team, TWN-VEW-004; the owner and an ally's
//!   visitor's player alone before E24 M8, MCL-Q195): its record as the view shows it: its ever-built and forbidden sets, the day's mark, the view's
//!   available counts (the part's [`TownRuleset::indexes`], E09 T91e; the rest none), its Portal,
//!   its guild's shown slots ([`crate::shown_slots`]: nothing above its guild level), its Mystic
//!   Pond's week, and its Mana Vortex's flag where it is shown (its owner's and an ally's
//!   visitor's player's; else none).
//! - **Every other town shown** a guessed record of its faction: its ever-built set the
//!   [`standard`] set of an owned or a neutral town, with the chains (each building with what it
//!   supersedes) of the facts it is shown, so that they read the same: from its view (a tile
//!   explored, TWN-VEW-001) its fort level and Capitol, from the popup's top level (its owner's
//!   team, a Visions, TWN-VEW-003) also its hall level and the Grail building and Silo its day's
//!   income implies; with its day's mark from its view; nothing forbidden, nothing available, no
//!   Portal, no guild spells, no Pond. A town shown by its object alone (on the fringe under
//!   `ADV-QUIRK-1`, or known and hidden again) is the standard set of its fort as none.
//! - **The static parts:** a town's name where it is shown its view; its Aurora set where it is
//!   shown its buildings (no other town of the world has an Aurora); no town's events.
//!
//! So another team's Castle Gate is never in a world (row 29: an ally's is), nor another team's
//! buildings, dwellings or guild beyond the facts shown (rows 17, 24,
//! 38); a siege's fort level is the shown one (row 18).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::FactionId;
use h3_contracts::{FortLevel, TownId};

use crate::building::BuildingSet;
use crate::capture::standing_capitol;
use crate::guild::shown_slots;
use crate::income::{daily_income, hall_level};
use crate::record::{Town, TownStatic};
use crate::ruleset::{Building, Dwelling, TownRecord, TownRuleset};
use crate::setup::{closed, first, tavern};
use crate::siege::fort_level;
use crate::store::Towns;

#[cfg(test)]
mod tests;

/// What a viewer is shown of a town (TWN-VEW-001 to -004; `h3_game`'s town views), which its
/// world keeps ([`Towns::world`]); each level shows what the one before it does and more. The
/// owner's flag (`owned`) is public: the map shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TownShown {
    /// Its object alone: a town its viewer sees only on the fringe (`ADV-QUIRK-1`) or knows but
    /// sees no tile of (a Cover of Darkness): its faction and whether a player owns it.
    Object {
        /// Whether a player owns it.
        owned: bool,
    },
    /// Its view (a tile explored, TWN-VEW-001): its name, fort level, Capitol and day's mark.
    Seen {
        /// Whether a player owns it.
        owned: bool,
    },
    /// The popup's top level (TWN-VEW-003: its owner's team, a hero's Visions): also its hall
    /// level and its day's income.
    Top {
        /// Whether a player owns it.
        owned: bool,
    },
    /// Its buildings (TWN-VEW-004: its owner's team): its record as the view shows it.
    Buildings {
        /// Whether its Mana Vortex's flag is shown (its owner, the player of an ally's visitor
        /// while it stays).
        vortex: bool,
    },
}

impl Towns {
    /// A viewer's world of the towns (the module's documentation): each town it is shown
    /// (`shown`, none for a town it is not) as it is shown it or a guessed record of what it is
    /// shown, the `TownId`s up to the highest it is shown, placeholders below it. Every guessed
    /// town reads the facts the viewer is shown of it as the game's does; two stores whose towns
    /// show the viewer the same give one world; the world of a world, shown the same, is that
    /// world. No town shown: an empty store.
    #[must_use]
    pub fn world(&self, part: &TownRuleset, shown: &dyn Fn(TownId) -> Option<TownShown>) -> Self {
        let (towns, statics) = self.parts();
        let id = |at: usize| TownId::new(u16::try_from(at).unwrap_or(u16::MAX));
        let last = (0..towns.len()).rev().find(|&at| shown(id(at)).is_some());
        let count = last.map_or(0, |last| last + 1);
        let blank = Arc::new(placeholder(part));
        let named = |kept: &TownStatic| TownStatic {
            name: kept.name.clone(),
            ..TownStatic::default()
        };
        let (towns, statics): (Vec<_>, Vec<_>) = towns
            .iter()
            .zip(statics)
            .take(count)
            .enumerate()
            .map(|(at, (town, kept))| match shown(id(at)) {
                Some(TownShown::Buildings { vortex }) => {
                    let world = as_shown(town, part, vortex);
                    // An own town's record is mostly as shown already: keep it shared then.
                    let world = if world == **town {
                        Arc::clone(town)
                    } else {
                        Arc::new(world)
                    };
                    let kept = TownStatic {
                        aurora: kept.aurora,
                        ..named(kept)
                    };
                    (world, kept)
                }
                Some(TownShown::Top { owned }) => (
                    Arc::new(guessed(town, part, (owned, true, true))),
                    named(kept),
                ),
                Some(TownShown::Seen { owned }) => (
                    Arc::new(guessed(town, part, (owned, true, false))),
                    named(kept),
                ),
                Some(TownShown::Object { owned }) => (
                    Arc::new(guessed(town, part, (owned, false, false))),
                    TownStatic::default(),
                ),
                None => (Arc::clone(&blank), TownStatic::default()),
            })
            .unzip();
        Self::of_parts(towns, statics.into(), self.indexes())
    }
}

/// `town` as its buildings' view shows it, its Mana Vortex's flag where `vortex` (TWN-VEW-004; the
/// module's documentation).
fn as_shown(town: &Town, part: &TownRuleset, vortex: bool) -> Town {
    let mut world = Town::new(town.faction(), town.built(), town.forbidden())
        .rebuilt(town.built(), town.built_today())
        .with_portal(town.portal())
        .with_guild(shown_slots(town.guild(), town, part))
        .with_vortex(vortex && town.vortex())
        .with_pond(town.pond());
    for (index, &count) in town.counts().iter().take(part.indexes()).enumerate() {
        world.set_available(index, count);
    }
    world
}

/// The guessed record of `town` (the module's documentation), shown whether a player owns it,
/// its view and the popup's top level: its faction's [`standard`] set with the chains of the
/// facts shown, its day's mark where its view shows it.
fn guessed(town: &Town, part: &TownRuleset, (owned, view, top): (bool, bool, bool)) -> Town {
    let faction = town.faction();
    let built = part.town(faction).map_or(BuildingSet::EMPTY, |record| {
        let fort = if view {
            fort_level(town, part)
        } else {
            FortLevel::None
        };
        let fort_chain = fort_number(fort).map_or(BuildingSet::EMPTY, |n| {
            chain(record, |b| b.roles.fort == Some(n))
        });
        let mut built = standard(record, owned, fort != FortLevel::None).union(fort_chain);
        if view && standing_capitol(town, part).is_some() {
            built = built.union(chain(record, |b| b.roles.hall == Some(4)));
        }
        if top {
            let hall = hall_level(town, part);
            built = built.union(chain(record, |b| b.roles.hall == Some(hall)));
            // The Grail building and the Silo its income implies: the first of the four sets
            // that reads the same income (a part's Silo may pay gold, so neither is read alone).
            let income = daily_income(town, part);
            let (grail, silo) = (
                chain(record, |b| b.roles.grail),
                chain(record, |b| b.roles.silo),
            );
            let reads =
                |set| daily_income(&Town::new(faction, set, BuildingSet::EMPTY), part) == income;
            // The first of the four that reads it (the last unread: nothing else can).
            built = [
                built.union(grail),
                built.union(silo),
                built.union(grail).union(silo),
            ]
            .into_iter()
            .fold(built, |found, next| if reads(found) { found } else { next });
        }
        built
    });
    Town::new(faction, built, BuildingSet::EMPTY).rebuilt(built, view && town.built_today())
}

/// A town's place below the highest one a viewer is shown (AI-Q82 (3)): of the part's first
/// record's faction (none: the first faction, with nothing built), its standard set of a neutral
/// town without a fort.
fn placeholder(part: &TownRuleset) -> Town {
    let record = part.towns().first();
    let faction = record.map_or(FactionId::from_raw(0), |record| record.faction);
    let built = record.map_or(BuildingSet::EMPTY, |record| standard(record, false, false));
    Town::new(faction, built, BuildingSet::EMPTY).rebuilt(built, false)
}

/// The standard set a world guesses for a town of `record` (`crate::town_buildings_setup`'s
/// standard set without its draw): the Village Hall; an owned town's (`owned`) Tavern and, with a
/// Fort (`fort`; the Fort itself is the caller's chain), its level-1 dwelling; a neutral town's
/// level-1 and level-2 dwellings; each with what it supersedes.
fn standard(record: &TownRecord, owned: bool, fort: bool) -> BuildingSet {
    let dwelling = |line| {
        first(record, |b| {
            b.roles.dwelling == Some(Dwelling { line, step: 0 })
        })
    };
    let picked = if owned {
        [tavern(record), dwelling(1).filter(|_| fort)]
    } else {
        [dwelling(1), dwelling(2)]
    };
    [first(record, |b| b.roles.hall == Some(1))]
        .into_iter()
        .chain(picked)
        .flatten()
        .fold(BuildingSet::EMPTY, |set, id| set.union(closed(record, id)))
}

/// The record's first building for which `pick` holds, with what it supersedes; none: empty.
fn chain(record: &TownRecord, pick: impl Fn(&Building) -> bool) -> BuildingSet {
    first(record, pick).map_or(BuildingSet::EMPTY, |id| closed(record, id))
}

/// The `fort` role of a fort level's building: none for no fort.
const fn fort_number(fort: FortLevel) -> Option<u8> {
    match fort {
        FortLevel::None => None,
        FortLevel::Fort => Some(1),
        FortLevel::Citadel => Some(2),
        FortLevel::Castle => Some(3),
    }
}
