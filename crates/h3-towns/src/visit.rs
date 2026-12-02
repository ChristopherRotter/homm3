//! The buildings a hero visits but the Mana Vortex (E09 increment 7, T67a; design note
//! `E09-design.md` §121 call 1, §123, §124; survey `E09-hero-buildings.md` §2, §3: the original's
//! `town_visit_buildings` 0x5BD8E0): what a town's standing Stables and its standing building
//! visited once give a hero at the town's visit, read through the part's derived roles. The marks
//! (the Stables' week mark, the town's once-per-hero mark) are the adventure's, the gains the
//! game's: `h3-game`'s `town::buildings` composes them.

use crate::guild::GuildRead;
use crate::record::Town;
use crate::ruleset::{BuildingRoles, TownRuleset, VisitPrimary};

/// What a town's buildings a hero visits give at its visit, but the Mana Vortex
/// ([`crate::vortex`]): its standing Stables and its standing building visited once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuildingVisit {
    /// A building of role `stables` stands (TWN-STB-001): the adventure part's Stables' points
    /// to a hero without the week's Stables mark.
    pub stables: bool,
    /// The building visited once that stands (TWN-ONC-001), as its gain: given to a hero not
    /// marked for the town, with the mark.
    pub once: Option<VisitGain>,
}

impl BuildingVisit {
    /// Nothing stands to visit.
    pub const NONE: Self = Self {
        stables: false,
        once: None,
    };
}

/// The gain of a building visited once (TWN-ONC-001; its visit role, TWN-HBL-001).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisitGain {
    /// A primary skill raised by an amount (`visit_primary`: the Wall of Knowledge, the Order of
    /// Fire, the Hall of Valhalla, the Cage of Warlords).
    Primary(VisitPrimary),
    /// An amount of experience, times the hero's Learning (`visit_experience`: the Academy of
    /// Battle Scholars' 1 000).
    Experience(u32),
}

impl VisitGain {
    /// The gain of a building of these roles; none without a visit role.
    pub(crate) fn of(roles: &BuildingRoles) -> Option<Self> {
        roles
            .visit_primary
            .map(Self::Primary)
            .or(roles.visit_experience.map(Self::Experience))
    }
}

/// What `town`'s buildings a hero visits give at its visit, but the Mana Vortex (TWN-STB-001,
/// TWN-ONC-001; E09 T67a, design §123, §124; survey `E09-hero-buildings.md` §2, §3: the original's
/// `town_visit_buildings` 0x5BD8E0, its Stables' branch and its five branches of a building
/// visited once, each on a building of the **standing** set): whether a building of role
/// `stables` stands, and the standing building with a visit role with its gain. No owner, team or
/// day is tested (§2: none in the original's function); the hero's marks are the game's to test.
/// Nothing for a town whose faction has no record in `part`.
// rule: TWN-STB-001, TWN-ONC-001
pub fn building_visit(town: &Town, part: &TownRuleset) -> BuildingVisit {
    GuildRead::of(town, part).map_or(BuildingVisit::NONE, |read| BuildingVisit {
        stables: read.visit_stands(town).0,
        once: read.once(town),
    })
}

#[cfg(test)]
mod tests;
