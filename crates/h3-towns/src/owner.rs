//! The owner's bonuses of a town's buildings (TWN-GRB-002; E09 T83b, design note `E09-design.md`
//! §150; survey `E09-travel-grail.md` §8.3): the Castle's Colossus gives every hero of the town's
//! owner +2 morale and the Rampart's Spirit Guardian +2 luck, anywhere, once however many such
//! towns. The town context says what each town gives; the game takes the largest over the owner's
//! towns and passes it to the hero model's morale and luck (`h3_heroes::BattleBonuses`).

use crate::building::BuildingId;
use crate::record::Town;
use crate::ruleset::TownRuleset;

/// What a town gives every hero of its owner: its largest `owner_morale` and its largest
/// `owner_luck` among its buildings ever built, each with its building.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OwnerBonuses {
    /// The morale and the building that gives it, if any.
    pub morale: Option<(BuildingId, u8)>,
    /// The luck and the building that gives it, if any.
    pub luck: Option<(BuildingId, u8)>,
}

/// What `town`'s buildings of role `owner_morale` or `owner_luck` **ever built** give every hero
/// of its owner (TWN-GRB-002): each kind's largest amount with its building, the first in the
/// record's order among the largest (the original's `morale_colossus_test` 0x4E3BBD and
/// `luck_spirit_guardian_test` 0x4E3936 test building 26 in the every-built set of a Castle and a
/// Rampart). None in a town without one: the part's derived set of them is tested first (most
/// factions have none, as [`crate::necromancy_points`]'s).
// rule: TWN-GRB-002
pub fn owner_bonuses(town: &Town, part: &TownRuleset) -> OwnerBonuses {
    let set = town.built().intersection(part.owners(town.faction()));
    let Some(record) = (!set.is_empty())
        .then(|| part.town(town.faction()))
        .flatten()
    else {
        return OwnerBonuses::default();
    };
    let largest =
        |best: Option<(BuildingId, u8)>, id: BuildingId, amount: Option<u8>| match (best, amount) {
            (Some((_, held)), Some(amount)) if amount <= held => best,
            (_, Some(amount)) => Some((id, amount)),
            (_, None) => best,
        };
    set.iter()
        .filter_map(|id| record.building(id).map(|building| (id, building)))
        .fold(OwnerBonuses::default(), |bonuses, (id, building)| {
            OwnerBonuses {
                morale: largest(bonuses.morale, id, building.roles.owner_morale),
                luck: largest(bonuses.luck, id, building.roles.owner_luck),
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::*;

    fn id(index: usize) -> BuildingId {
        BuildingId::from_index(index).unwrap()
    }

    #[test]
    fn a_town_gives_its_largest_owner_morale_and_luck_ever_built() {
        // covers: TWN-GRB-002
        // The fixture's Mystic Pond (morale 2), its Fountain (morale 2, luck 1) and the Grail
        // (luck 3) given the roles; the Fountain supersedes the Pond.
        let part = part_with_keep(|keep| {
            keep.buildings[MYSTIC_POND].roles.owner_morale = Some(2);
            keep.buildings[FOUNTAIN].roles.owner_morale = Some(2);
            keep.buildings[FOUNTAIN].roles.owner_luck = Some(1);
            keep.buildings[GRAIL].roles.owner_luck = Some(3);
        });
        assert_eq!(
            owner_bonuses(&town(&[VILLAGE_HALL]), &part),
            OwnerBonuses::default()
        );
        // The Pond ever built: its morale.
        let pond = town(&[VILLAGE_HALL, MYSTIC_POND]);
        let bonuses = owner_bonuses(&pond, &part);
        assert_eq!(bonuses.morale, Some((id(MYSTIC_POND), 2)));
        assert_eq!(bonuses.luck, None);
        // The Fountain built over it: the first of the equal morale in the record's order (the
        // Fountain, before the Pond, ever built), the Fountain's luck; the Grail's larger luck
        // replaces it.
        let fountain = town(&[VILLAGE_HALL, MYSTIC_POND, FOUNTAIN]);
        let bonuses = owner_bonuses(&fountain, &part);
        assert_eq!(bonuses.morale, Some((id(FOUNTAIN), 2)));
        assert_eq!(bonuses.luck, Some((id(FOUNTAIN), 1)));
        let grail = town(&[VILLAGE_HALL, MYSTIC_POND, FOUNTAIN, GRAIL]);
        assert_eq!(owner_bonuses(&grail, &part).luck, Some((id(GRAIL), 3)));
        // A part without the roles, a faction without a record: nothing.
        let plain = crate::fixture::part();
        assert_eq!(owner_bonuses(&grail, &plain), OwnerBonuses::default());
        assert_eq!(
            owner_bonuses(&town_of(WILD, &[]), &part),
            OwnerBonuses::default()
        );
    }
}
