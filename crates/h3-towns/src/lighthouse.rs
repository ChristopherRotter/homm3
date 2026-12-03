//! The Castle's Lighthouse, the town's part (TWN-LHT-001; E09 T68c, the town epic's design note
//! §127, §121 call 4; survey `E09-hero-buildings.md` §5, the original's `hero_max_land_movement`
//! 0x4E4A81 to 0x4E4B03): a town with a **standing** building of role `lighthouse` adds the
//! adventure part's Lighthouse's sea points to heroes' sea maximum, every player's under
//! `faithful` (`TWN-QUIRK-24`), its owner's alone under `strict-fixed`. The town context says
//! which towns have one; the game counts them into the adventure's towns' sea points.

use crate::derive::Roles;
use crate::record::Town;
use crate::ruleset::TownRuleset;

/// Whether `town` has a standing building of role `lighthouse` (TWN-LHT-001; E09 T68c): the
/// game counts the map's towns with one at the new game, a build, a capture and a defeat. An
/// ever-built one of the part's derived set is looked for first (most factions have none, and the
/// standing set's derivation is the cost, as [`crate::has_portal`]'s).
// rule: TWN-LHT-001
pub fn has_lighthouse(town: &Town, part: &TownRuleset) -> bool {
    town.built().intersects(part.lighthouses(town.faction()))
        && Roles::of(town, part)
            .standing_roles()
            .any(|(_, r)| r.lighthouse)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::*;

    #[test]
    fn a_standing_lighthouse_counts_a_superseded_one_does_not() {
        // covers: TWN-LHT-001
        // The fixture's Mystic Pond given the role; the Fountain supersedes it.
        let lit = part_changed(
            |_| {},
            |keep| keep.buildings[MYSTIC_POND].roles.lighthouse = true,
        );
        assert!(has_lighthouse(&town(&[MYSTIC_POND]), &lit));
        assert!(has_lighthouse(&town(&[VILLAGE_HALL, MYSTIC_POND]), &lit));
        // Ever built but superseded: not standing, so no Lighthouse (read standing).
        assert!(!has_lighthouse(&town(&[MYSTIC_POND, FOUNTAIN]), &lit));
        // A town without it, a faction without a record, the fixture's part without the role.
        assert!(!has_lighthouse(&town(&[VILLAGE_HALL]), &lit));
        assert!(!has_lighthouse(&town_of(WILD, &[MYSTIC_POND]), &lit));
        assert!(!has_lighthouse(&town(&[MYSTIC_POND]), &part()));
        assert!(!has_lighthouse(&town(&[MYSTIC_POND]), &empty_part()));
    }
}
