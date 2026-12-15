use alloc::vec::Vec;

use h3_heroes::HeroDetails;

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
        keep.buildings[DWELLING_2].roles.dwelling = Some(Dwelling { line: 3, step: 1 });
    });
    let upgrades = town_upgrades(&town(&[DWELLING_2]), &part);
    assert!(!upgrades.is_empty());
    assert_eq!(upgrades.target(creature(30)), None);
    // A line past the part's is none's (the compile keeps a record's lines within them):
    // nothing to upgrade there.
    let past = part_with_keep(|keep| {
        keep.buildings[DWELLING_2].roles.dwelling = Some(Dwelling { line: 8, step: 1 });
    });
    assert!(town_upgrades(&town(&[DWELLING_2]), &past).is_empty());
    // The Marsh's record has no upgraded dwelling; a faction without a record has nothing.
    assert!(town_upgrades(&town_of(MARSH, &[0, 1, 2]), &part).is_empty());
    assert!(town_upgrades(&town_of(WILD, &[UPG_DWELLING_1]), &part).is_empty());
    assert!(town_upgrades(&town(&[UPG_DWELLING_1]), &empty_part()).is_empty());
}

#[test]
fn a_specialists_stack_names_its_specialtys_target_first_then_the_towns() {
    // covers: TWN-UPG-001, HER-ADV-010
    let (core, part) = (specialist_core("t:c40"), part());
    let hero = sage(&core, false, 0, &[]);
    let upgraded = town_upgrades(&town(&[UPG_DWELLING_1]), &part);
    let targets = |upgrades: &TownUpgrades<'_>, hero: Option<&HeroDetails>, raw: u16| {
        upgrade_targets(upgrades, hero, &core, creature(raw))
    };
    let (c11, c40) = (Some(creature(11)), Some(creature(40)));
    // The level's base creature: the specialty's, then the town's.
    assert_eq!(targets(&upgraded, Some(&hero), 10), [c40, c11]);
    // Its direct upgrade (the town's target): the specialty's alone, whatever the town upgrades.
    assert_eq!(targets(&upgraded, Some(&hero), 11), [c40, None]);
    assert_eq!(targets(&TownUpgrades::NONE, Some(&hero), 10), [c40, None]);
    // No hero (the town's own garrison): the town's alone; another creature or the target itself:
    // none.
    assert_eq!(targets(&upgraded, None, 10), [None, c11]);
    for raw in [20, 40] {
        assert_eq!(targets(&upgraded, Some(&hero), raw), [None, None], "{raw}");
    }
    // A specialty into the town's own target names it once.
    let core = specialist_core("t:c11");
    let hero = sage(&core, false, 0, &[]);
    let once = upgrade_targets(&upgraded, Some(&hero), &core, creature(10));
    assert_eq!(once, [c11, None]);
}

#[test]
fn the_price_is_the_cost_difference_times_the_count_in_64_bits() {
    // covers: TWN-UPG-001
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

#[test]
fn a_line_s_lower_steps_upgrade_into_its_highest_ever_built_step() {
    // covers: TWN-UPG-001
    // E09 T91d2: line 1 of three steps (10, 11, 12) in the three-step part.
    let part = part_three_steps();
    let step_1 = town_upgrades(&town(&[DWELLING_1, UPG_DWELLING_1]), &part);
    assert_eq!(step_1.target(creature(10)), Some(creature(11)));
    assert_eq!(step_1.target(creature(11)), None);
    assert_eq!(
        (step_1.line_target(0), step_1.line_target(1)),
        (Some(creature(11)), None)
    );
    // The step-2 dwelling: both lower steps into step 2, whether step 1 was built or not; the
    // line's place 0 for the listing.
    for built in [
        &[DWELLING_1, UPG2_DWELLING_1][..],
        &[UPG_DWELLING_1, UPG2_DWELLING_1],
    ] {
        let upgrades = town_upgrades(&town(built), &part);
        assert_eq!(upgrades.level_target(creature(10)), Some((0, creature(12))));
        assert_eq!(upgrades.level_target(creature(11)), Some((0, creature(12))));
        assert_eq!(upgrades.target(creature(12)), None);
        assert_eq!(upgrades.line_target(0), Some(creature(12)));
    }
    // Another line's upgraded dwelling beside it: each line its own (line 2's upgrade, 21).
    let both = part_three_steps_with(|keep| {
        keep.buildings[DWELLING_2].roles.dwelling = Some(Dwelling { line: 2, step: 1 });
    });
    let upgrades = town_upgrades(&town(&[DWELLING_2, UPG2_DWELLING_1]), &both);
    assert_eq!(upgrades.target(creature(20)), Some(creature(21)));
    assert_eq!(upgrades.target(creature(10)), Some(creature(12)));
    assert_eq!(upgrades.line_target(1), Some(creature(21)));
    // A line past the record's, and a town of nothing, have no target.
    assert_eq!(
        (upgrades.line_target(7), TownUpgrades::NONE.line_target(0)),
        (None, None)
    );
}

#[test]
fn a_line_past_seven_and_a_level_s_second_line_upgrade_by_their_own_place() {
    // covers: TWN-UPG-001
    // E09 T91d2b: the eight-line Keep's line 8 at place 7 (the listing's nibble 8).
    let eight = part_eight_lines();
    let upgrades = town_upgrades(&town(&[DWELLING_8, UPG_DWELLING_8]), &eight);
    assert_eq!(upgrades.level_target(creature(48)), Some((7, creature(49))));
    assert_eq!(upgrades.line_target(7), Some(creature(49)));
    assert_eq!(upgrades.target(creature(10)), None);
    // Two lines of level 2: line 3's upgrade alone, line 2 none (its upgraded dwelling unbuilt).
    let two = part_two_lines();
    let upgrades = town_upgrades(&town(&[DWELLING_2, DWELLING_3, UPG_DWELLING_3]), &two);
    assert_eq!(upgrades.level_target(creature(22)), Some((2, creature(23))));
    assert_eq!(upgrades.target(creature(20)), None);
    assert_eq!(
        (upgrades.line_target(1), upgrades.line_target(2)),
        (None, Some(creature(23)))
    );
    // `MAX_LINES` lines: the fifteenth's place 14, the last of a `u64`'s lines of four bits.
    let fifteen = part_eight_lines_with(|keep| {
        let line = keep.creatures[7].clone();
        keep.creatures
            .extend(core::iter::repeat_n(line, MAX_LINES - 8));
        keep.buildings[UPG_DWELLING_8].roles.dwelling = Some(Dwelling { line: 15, step: 1 });
    });
    assert_eq!(usize::from(fifteen.lines()), MAX_LINES);
    let upgrades = town_upgrades(&town(&[UPG_DWELLING_8]), &fifteen);
    assert_eq!(
        upgrades.level_target(creature(48)),
        Some((14, creature(49)))
    );
    assert_eq!(upgrades.line_target(14), Some(creature(49)));
}
