//! The Necropolis's Cover of Darkness, the town's part (TWN-COV-001; E09 T69b, the town epic's
//! design note §129, decisions 242, 245 (7), 247; survey `E09-hero-buildings.md` §6.2, the
//! original's `cover_of_darkness_hide` 0x4C7BA0 and `reveal_owned` 0x4C7C50): a town with a
//! **standing** building of role `cover` hides the tiles within its radius from every team but its
//! owner's on each new day; then every player's owned objects re-reveal around themselves, a town
//! by its sight radius. The town context says which towns hide and how far each town sees; the
//! game composes the adventure's hide and re-reveal.

use crate::derive::Roles;
use crate::record::Town;
use crate::ruleset::{Reveal, TownRuleset};

/// The radius of `town`'s standing building of role `cover`, if it has one (TWN-COV-001; E09
/// T69b): the game hides the tiles within it on each new day. An ever-built one of the part's
/// derived set is looked for first (most factions have none, and the standing set's derivation is
/// the cost, as [`crate::has_lighthouse`]'s).
// rule: TWN-COV-001
pub fn cover_radius(town: &Town, part: &TownRuleset) -> Option<u8> {
    if !town.built().intersects(part.covers(town.faction())) {
        return None;
    }
    Roles::of(town, part)
        .standing_roles()
        .find_map(|(_, r)| r.cover)
}

/// The radius `town` re-reveals around itself for its owner after a Cover's hide (TWN-COV-001;
/// E09 T69b; the original's `reveal_owned` 0x4C7CDF: 5, a Tower's Lookout Tower 20): the
/// largest radius of [`crate::reveal`], the part's `reveal_radius` or a building's ever built. A
/// building that reveals every tile (the Tower's Grail) counts only at the start and at a capture:
/// the original reveals the whole map from `reveal_owned` on the game's first day alone (0x4C7D44
/// to 0x4C7DFD), so on a later day its town sees by its radius.
// rule: TWN-COV-001
pub fn sight_radius(town: &Town, part: &TownRuleset) -> u8 {
    let radius = part.params().map_or(0, |p| p.reveal_radius);
    Roles::of(town, part)
        .built_roles()
        .filter_map(|(_, r)| match r.reveal {
            Some(Reveal::Radius(radius)) => Some(radius),
            Some(Reveal::All) | None => None,
        })
        .fold(radius, u8::max)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::*;

    #[test]
    fn a_standing_cover_hides_by_its_radius_a_superseded_one_does_not() {
        // covers: TWN-COV-001
        // The fixture's Mystic Pond given the role; the Fountain supersedes it.
        let covered = part_changed(
            |_| {},
            |keep| keep.buildings[MYSTIC_POND].roles.cover = Some(20),
        );
        assert_eq!(cover_radius(&town(&[MYSTIC_POND]), &covered), Some(20));
        assert_eq!(
            cover_radius(&town(&[VILLAGE_HALL, MYSTIC_POND]), &covered),
            Some(20)
        );
        // Ever built but superseded: not standing, so no Cover (read standing).
        assert_eq!(
            cover_radius(&town(&[MYSTIC_POND, FOUNTAIN]), &covered),
            None
        );
        // A town without it, a faction without a record, the fixture's part without the role.
        assert_eq!(cover_radius(&town(&[VILLAGE_HALL]), &covered), None);
        assert_eq!(cover_radius(&town_of(WILD, &[MYSTIC_POND]), &covered), None);
        assert_eq!(cover_radius(&town(&[MYSTIC_POND]), &part()), None);
        assert_eq!(cover_radius(&town(&[MYSTIC_POND]), &empty_part()), None);
    }

    #[test]
    fn a_towns_sight_is_its_largest_radius_never_the_whole_map() {
        // covers: TWN-COV-001
        let base = part().params().map_or(0, |p| p.reveal_radius);
        // The fixture's Mystic Pond sees 20, its Fountain every tile.
        let seeing = part_changed(
            |_| {},
            |keep| {
                keep.buildings[MYSTIC_POND].roles.reveal = Some(Reveal::Radius(20));
                keep.buildings[FOUNTAIN].roles.reveal = Some(Reveal::All);
            },
        );
        assert_eq!(sight_radius(&town(&[VILLAGE_HALL]), &seeing), base);
        assert_eq!(sight_radius(&town(&[MYSTIC_POND]), &seeing), 20);
        // Ever built counts (the Pond superseded by the Fountain); the whole map does not.
        assert_eq!(sight_radius(&town(&[MYSTIC_POND, FOUNTAIN]), &seeing), 20);
        assert_eq!(sight_radius(&town(&[VILLAGE_HALL]), &empty_part()), 0);
    }
}
