//! The Necromancy's towns part (TWN-NEC-001; E09 T69a, design note `E09-design.md` §130; survey
//! `E09-hero-buildings.md` §7): the Necropolis's Necromancy Amplifier and Soul Prison add to their
//! owner's Necromancers' share. The town context says what each town adds; the game passes the
//! owner's towns' parts to `h3_heroes::necromancy`, which adds them only with the skill.

use crate::record::Town;
use crate::ruleset::TownRuleset;

/// The basis points `town`'s buildings of role `necromancy` **ever built** add to its owner's
/// heroes' Necromancy, one value a building in the record's order (the original's
/// `hero_necromancy_power` 0x4E3E41 to 0x4E3EBC tests the every-built set: +0.10 for the Necromancy
/// Amplifier, 21, then +0.20 for the Soul Prison, 26). None in a town without one: the part's
/// derived set of them is tested first (most factions have none, and the record's lookup is the
/// cost, as [`crate::has_lighthouse`]'s).
// rule: TWN-NEC-001
pub fn necromancy_points<'a>(
    town: &Town,
    part: &'a TownRuleset,
) -> impl Iterator<Item = u16> + use<'a> {
    let set = town.built().intersection(part.necromancers(town.faction()));
    let record = (!set.is_empty())
        .then(|| part.town(town.faction()))
        .flatten();
    let buildings = record.map_or(&[][..], |r| r.buildings.as_slice());
    set.iter()
        .filter_map(move |id| buildings.get(id.index()).and_then(|b| b.roles.necromancy))
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;
    use crate::fixture::*;

    #[test]
    fn each_necromancy_building_ever_built_adds_in_the_records_order() {
        // covers: TWN-NEC-001
        // The fixture's Mystic Pond and Fountain given the role; the Fountain supersedes the Pond.
        let amplified = part_changed(
            |_| {},
            |keep| {
                keep.buildings[MYSTIC_POND].roles.necromancy = Some(1000);
                keep.buildings[FOUNTAIN].roles.necromancy = Some(2000);
            },
        );
        let points = |built: &[usize], part: &TownRuleset| -> Vec<u16> {
            necromancy_points(&town(built), part).collect()
        };
        assert_eq!(points(&[MYSTIC_POND], &amplified), [1000]);
        // Ever built: the superseded Pond still adds; the record's order, the Fountain's index
        // first.
        assert_eq!(points(&[MYSTIC_POND, FOUNTAIN], &amplified), [2000, 1000]);
        // A town without one, a faction without a record, the fixture's part without the role.
        assert!(points(&[VILLAGE_HALL], &amplified).is_empty());
        let wild: Vec<u16> =
            necromancy_points(&town_of(WILD, &[MYSTIC_POND]), &amplified).collect();
        assert!(wild.is_empty());
        assert!(points(&[MYSTIC_POND], &part()).is_empty());
    }
}
