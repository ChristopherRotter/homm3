use alloc::vec::Vec;

use super::*;
use crate::fixture::*;
use crate::ruleset::Dwelling;

#[test]
fn a_town_upgrades_a_level_s_base_creature_where_its_upgraded_dwelling_was_ever_built() {
    // covers: TWN-UPG-001
    let part = part();
    // The base dwelling alone: nothing.
    let base = town(&[VILLAGE_HALL, DWELLING_1, DWELLING_2]);
    let none = town_upgrades(&base, &part);
    assert!(none.is_empty());
    assert_eq!(none.target(creature(10)), None);
    // Level 1's upgraded dwelling: level 1's base creature into its upgrade, nothing else (level
    // 2 without its upgraded dwelling, the upgrade itself, another faction's creature).
    let upgraded = town(&[VILLAGE_HALL, DWELLING_1, UPG_DWELLING_1, DWELLING_2]);
    let upgrades = town_upgrades(&upgraded, &part);
    assert!(!upgrades.is_empty());
    assert_eq!(upgrades.target(creature(10)), Some(creature(11)));
    assert_eq!(upgrades.target(creature(11)), None);
    assert_eq!(upgrades.target(creature(20)), None);
    assert_eq!(upgrades.target(creature(50)), None);
    // The base dwelling is not tested: a custom set's upgraded dwelling alone upgrades.
    let alone = town_upgrades(&town(&[UPG_DWELLING_1]), &part);
    assert_eq!(alone.target(creature(10)), Some(creature(11)));
}

#[test]
fn a_level_without_an_upgrade_and_a_faction_without_upgraded_dwellings_upgrade_nothing() {
    // covers: TWN-UPG-001
    // Level 2's dwelling made level 3's upgraded one: level 3 has no upgrade in the record.
    let part = part_with_keep(|keep| {
        keep.buildings[DWELLING_2].roles.dwelling = Some(Dwelling {
            level: 3,
            upgraded: true,
        });
    });
    let upgrades = town_upgrades(&town(&[DWELLING_2]), &part);
    assert!(!upgrades.is_empty());
    assert_eq!(upgrades.target(creature(30)), None);
    // A level past the creature levels is none's (the compile keeps a record's levels within
    // them): nothing to upgrade there.
    let past = part_with_keep(|keep| {
        keep.buildings[DWELLING_2].roles.dwelling = Some(Dwelling {
            level: 8,
            upgraded: true,
        });
    });
    assert!(town_upgrades(&town(&[DWELLING_2]), &past).is_empty());
    // The Marsh's record has no upgraded dwelling; a faction without a record has nothing.
    assert!(town_upgrades(&town_of(MARSH, &[0, 1, 2]), &part).is_empty());
    assert!(town_upgrades(&town_of(WILD, &[UPG_DWELLING_1]), &part).is_empty());
    assert!(town_upgrades(&town(&[UPG_DWELLING_1]), &empty_part()).is_empty());
}

#[test]
fn the_price_is_the_cost_difference_times_the_count_in_64_bits() {
    // covers: TWN-UPG-001, TWN-QUIRK-26
    let core = upgrade_core();
    let price = |from: u16, to: u16, count: u32| -> Vec<(ResourceId, u32)> {
        upgrade_price(&core, (creature(from), creature(to)), count).collect()
    };
    // The survey's 10 Pikemen (60 to 75 gold): 150 gold; no gold factor.
    assert_eq!(price(10, 11, 10), [(GOLD, 150)]);
    // The survey's 2 Angels (1 gem and 3 000 gold to 3 and 5 000): 4 gems and 4 000 gold, in the
    // target's cost order.
    assert_eq!(price(20, 21, 2), [(ORE, 4), (GOLD, 4000)]);
    // A resource the upgrade costs less of is free, not a refund; one it costs anew is charged.
    assert_eq!(price(40, 41, 3), [(WOOD, 3)]);
    // T-31: the original's 32-bit product wraps negative past 2^31 (about 1.07 million Angels);
    // the 64-bit one does not, and saturates at u32::MAX above it, past any treasury.
    assert_eq!(
        price(20, 21, 1_073_742),
        [(ORE, 2_147_484), (GOLD, 2_147_484_000)]
    );
    assert_eq!(price(20, 21, u32::MAX), [(ORE, u32::MAX), (GOLD, u32::MAX)]);
    // An empty stack costs nothing; a creature the core lacks costs as nothing.
    assert_eq!(price(20, 21, 0), []);
    assert_eq!(price(10, 999, 5), []);
    assert_eq!(price(999, 11, 2), [(GOLD, 150)]);
}
