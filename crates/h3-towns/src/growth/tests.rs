//! Tests of a town's growth (E09 T25a) on the fixture's Keep: level 1 (handles 10 and 11) grows
//! 14 with a horde of 8, level 2 (20) 9, level 3 (30) 7 without a dwelling, level 4 (40) 4.

use alloc::vec::Vec;

use super::*;
use crate::fixture::{
    CASTLE, CITADEL, DWELLING_1, DWELLING_2, DWELLING_3, DWELLING_8, FORT, GRAIL, HORDE_1, KEEP,
    UPG_DWELLING_1, UPG_DWELLING_3, UPG_DWELLING_8, UPG_HORDE_1, UPG2_DWELLING_1, WILD, core,
    creature, part, part_eight_lines, part_three_steps, part_two_lines, part_with_keep, set, town,
    town_of,
};
use crate::record::Summoned;

/// The Legion's levels (`h3_content::TOWN_GROWTH_LEVELS`).
const LEGION: usize = TOWN_GROWTH_LEVELS as usize;

/// The fixture part's index of `line`'s step 1 (E09 T91d1: four lines of two steps, `line + 3`).
fn up(line: u8) -> usize {
    part().index_of(line, 1).unwrap()
}

/// An owned town's inputs: the Statue's share, the Legion's levels, the map's dwellings.
fn owned(share_bp: u16, legion: [u16; LEGION]) -> GrowthInputs {
    GrowthInputs {
        owned: true,
        share_bp,
        legion,
        ..GrowthInputs::NEUTRAL
    }
}

/// The growth at each index of `built`'s Keep town with `inputs` (the capacity's: none past the
/// part's eight).
fn growths(built: &[usize], inputs: &GrowthInputs) -> [u16; MAX_CREATURE_INDEXES] {
    let (part, core, town) = (part(), core(), town(built));
    core::array::from_fn(|index| growth(&town, &part, &core, index, inputs))
}

#[test]
fn the_neutral_inputs_are_the_default() {
    assert_eq!(GrowthInputs::NEUTRAL, GrowthInputs::default());
}

#[test]
fn an_index_s_creature_is_its_line_s_step_in_the_part() {
    // E09 T91d1: the part's index, `line − 1 + 4 × step` for the fixture's four lines.
    let part = part();
    let keep = part.town(KEEP).unwrap();
    let at = |index| part.index_creature(keep, index);
    assert_eq!((at(0), at(4)), (Some(creature(10)), Some(creature(11))));
    assert_eq!((at(3), at(7)), (Some(creature(40)), Some(creature(41))));
    // Line 3 has no step 1; past the part's eight indexes none.
    assert_eq!((at(2), at(6), at(8)), (Some(creature(30)), None, None));
    // The Marsh's one line: none at another line's index.
    let marsh = part.town(crate::fixture::MARSH).unwrap();
    assert_eq!(
        (part.index_creature(marsh, 0), part.index_creature(marsh, 1)),
        (Some(creature(50)), None)
    );
}

// covers: TWN-GRO-001
#[test]
fn a_dwelling_grows_its_creature_s_growth_while_its_upgrade_is_not_built() {
    let neutral = GrowthInputs::NEUTRAL;
    assert_eq!(growths(&[], &neutral), [0; MAX_CREATURE_INDEXES]);
    // The base dwelling alone: index 0; the upgrade's index only with the upgraded dwelling.
    let mut expected = [0; MAX_CREATURE_INDEXES];
    expected[0] = 14;
    assert_eq!(growths(&[DWELLING_1], &neutral), expected);
    expected[1] = 9;
    assert_eq!(growths(&[DWELLING_1, DWELLING_2], &neutral), expected);
    // The upgraded dwelling ever built: the upgrade's index grows, the base's none.
    let upgraded = growths(&[DWELLING_1, UPG_DWELLING_1, DWELLING_2], &neutral);
    assert_eq!((upgraded[0], upgraded[up(1)], upgraded[1]), (0, 14, 9));
    // An upgraded dwelling without its base still grows (a custom set's), at its index alone.
    let alone = growths(&[UPG_DWELLING_1], &neutral);
    assert_eq!((alone[0], alone[up(1)]), (0, 14));
}

#[test]
fn the_castle_adds_its_growth_the_citadel_half() {
    let neutral = GrowthInputs::NEUTRAL;
    let at = |built: &[usize]| {
        let g = growths(built, &neutral);
        (g[0], g[1])
    };
    let dwellings = [DWELLING_1, DWELLING_2];
    assert_eq!(at(&dwellings), (14, 9));
    assert_eq!(at(&[DWELLING_1, DWELLING_2, FORT]), (14, 9));
    // Level 2's 9 ÷ 2 truncated.
    assert_eq!(at(&[DWELLING_1, DWELLING_2, FORT, CITADEL]), (21, 13));
    assert_eq!(
        at(&[DWELLING_1, DWELLING_2, FORT, CITADEL, CASTLE]),
        (28, 18)
    );
}

#[test]
fn an_owned_town_adds_the_statue_s_share_and_the_legion() {
    let castle = [DWELLING_1, DWELLING_2, FORT, CITADEL, CASTLE];
    // The Statue's half of the base and the castle's, the Legion's level 2 piece.
    let mut legion = [0; LEGION];
    legion[1] = 5;
    let g = growths(&castle, &owned(5000, legion));
    assert_eq!((g[0], g[1]), (28 + 14, 18 + 9 + 5));
    // Truncated: a third of level 2's 18 is 5.
    let g = growths(&castle, &owned(3334, [0; LEGION]));
    assert_eq!((g[0], g[1]), (28 + 9, 18 + 6));
    // A neutral town reads neither.
    let neutral = GrowthInputs {
        owned: false,
        ..owned(5000, legion)
    };
    let g = growths(&castle, &neutral);
    assert_eq!((g[0], g[1]), (28, 18));
    // A share past the whole (no content gives one) is no overflow.
    let g = growths(&castle, &owned(u16::MAX, [0; LEGION]));
    assert_eq!(u32::from(g[0]), 28 + 28 * 65_535 / 10_000);
}

#[test]
fn the_legion_counts_by_the_line_s_level_within_its_capacity() {
    // E09 T91d1: a line's Legion is its level's (the base's core level), none past the Legion's
    // levels.
    let (core, town) = (core(), town(&[DWELLING_1, DWELLING_2]));
    let mut legion = [0; LEGION];
    legion[2] = 5;
    legion[LEGION - 1] = 7;
    let inputs = owned(0, legion);
    let grown = |part: &TownRuleset| {
        (
            growth(&town, part, &core, 0, &inputs),
            growth(&town, part, &core, 1, &inputs),
        )
    };
    assert_eq!(grown(&part()), (14, 9));
    let third = part_with_keep(|k| k.creatures[1].level = 3);
    assert_eq!(grown(&third), (14, 9 + 5));
    let last = part_with_keep(|k| k.creatures[0].level = TOWN_GROWTH_LEVELS);
    assert_eq!(grown(&last), (14 + 7, 9));
    let past = part_with_keep(|k| k.creatures[0].level = TOWN_GROWTH_LEVELS + 1);
    assert_eq!(grown(&past), (14, 9));
}

#[test]
fn a_horde_adds_its_creature_s_horde_growth_at_its_index() {
    let neutral = GrowthInputs::NEUTRAL;
    let g = growths(&[DWELLING_1, HORDE_1], &neutral);
    assert_eq!((g[0], g[up(1)]), (14 + 8, 0));
    // The upgraded horde grows at the upgrade's index; the base horde there adds nothing.
    let g = growths(
        &[DWELLING_1, UPG_DWELLING_1, HORDE_1, UPG_HORDE_1],
        &neutral,
    );
    assert_eq!((g[0], g[up(1)]), (0, 14 + 8));
    let g = growths(&[DWELLING_1, UPG_DWELLING_1, HORDE_1], &neutral);
    assert_eq!((g[0], g[up(1)]), (0, 14));
}

#[test]
fn the_map_s_dwellings_add_at_a_growing_index_only() {
    let mut inputs = GrowthInputs::NEUTRAL;
    inputs.dwellings[0] = 2;
    inputs.dwellings[up(1)] = 2;
    inputs.dwellings[2] = 3;
    // Line 1's step 1 without the upgraded dwelling and line 3 without a dwelling grow nothing.
    let g = growths(&[DWELLING_1], &inputs);
    assert_eq!((g[0], g[up(1)], g[2]), (16, 0, 0));
}

#[test]
fn the_grail_adds_half_of_the_sum() {
    // Batch TWN-3's row 2 (survey `E09-growth.md` §17): the Castle, the Grail, the Statue
    // elsewhere, Legs of Legion on the visitor and two flagged dwellings at index 0 give
    // (14 + 14 + 14 + 2) × 1.5 = 66 and (9 + 9 + 9 + 5) × 1.5 = 48.
    let built = [DWELLING_1, DWELLING_2, FORT, CITADEL, CASTLE, GRAIL];
    let mut legion = [0; LEGION];
    legion[1] = 5;
    let mut inputs = owned(5000, legion);
    inputs.dwellings[0] = 2;
    let g = growths(&built, &inputs);
    assert_eq!((g[0], g[1]), (66, 48));
    // Truncated: level 1's 15 + 7.
    let g = growths(&[DWELLING_1, GRAIL, HORDE_1], &GrowthInputs::NEUTRAL);
    assert_eq!(g[0], 22 + 11);
    let g = growths(&[DWELLING_2, GRAIL], &GrowthInputs::NEUTRAL);
    assert_eq!(g[1], 13);
}

// TWN-QUIRK-8: a growth saturates (T-10 fixed).
#[test]
fn a_growth_is_held_at_the_bound() {
    let mut inputs = GrowthInputs::NEUTRAL;
    inputs.dwellings[0] = 40_000;
    assert_eq!(growths(&[DWELLING_1], &inputs)[0], MAX_AVAILABLE);
    assert_eq!(growths(&[DWELLING_1, GRAIL], &inputs)[0], MAX_AVAILABLE);
}

#[test]
fn a_town_without_a_record_or_a_creature_the_core_lacks_grows_nothing() {
    let (part, core) = (part(), core());
    let inputs = GrowthInputs::NEUTRAL;
    let wild = town_of(WILD, &[DWELLING_1]);
    assert_eq!(growth(&wild, &part, &core, 0, &inputs), 0);
    let keep = town(&[DWELLING_1]);
    assert_eq!(growth(&keep, &part, &core, part.indexes(), &inputs), 0);
    let unknown = part_with_keep(|k| k.creatures[0].steps[0] = creature(99));
    assert_eq!(growth(&keep, &unknown, &core, 0, &inputs), 0);
}

/// `town` with the first creatures of the Keep's buildings `new`.
fn first(town: Town, new: &[usize]) -> Town {
    let (part, core) = (part(), core());
    first_creatures(town, &part, part.town(KEEP).unwrap(), &core, set(new))
}

// covers: TWN-GRO-005
#[test]
fn a_built_dwelling_gives_its_first_creatures() {
    let built = first(town(&[]), &[DWELLING_1, DWELLING_2]);
    assert_eq!((built.available(0), built.available(1)), (14, 9));
    // A base dwelling overwrites what its index held; a horde and other buildings add nothing.
    let held = town(&[]).with_available(0, 3).with_available(1, 5);
    let again = first(held, &[DWELLING_1, HORDE_1, GRAIL, FORT]);
    assert_eq!((again.available(0), again.available(1)), (14, 5));
    // The upgraded dwelling takes its base index's creatures, which it leaves empty.
    let upgraded = first(again, &[UPG_DWELLING_1]);
    assert_eq!((upgraded.available(0), upgraded.available(up(1))), (0, 14));
    // Both at once: the base first, then the upgrade.
    let both = first(town(&[]), &[UPG_DWELLING_1, DWELLING_1]);
    assert_eq!((both.available(0), both.available(up(1))), (0, 14));
    // Nothing new: nothing changes, the Portal and the rest kept.
    let imp = Summoned {
        creature: creature(4),
        count: 2,
    };
    let kept = upgraded.with_portal(Some(imp));
    assert_eq!(first(kept.clone(), &[]), kept);
    // A creature the core lacks gives none.
    let (core, unknown) = (
        core(),
        part_with_keep(|k| k.creatures[0].steps[0] = creature(99)),
    );
    let record = unknown.town(KEEP).unwrap();
    let none = first_creatures(
        town(&[]).with_available(0, 4),
        &unknown,
        record,
        &core,
        set(&[DWELLING_1]),
    );
    assert_eq!(none.available(0), 0);
}

// covers: TWN-EVT-004
#[test]
fn an_event_s_creatures_go_to_the_upgraded_dwelling_else_the_dwelling_else_nowhere() {
    let part = part();
    let creatures = [3, 4, 5, 6, 0, 0, 9];
    let counts = |built: &[usize], before: &[(usize, u16)]| {
        let town = before.iter().fold(town(built), |t, &(index, count)| {
            t.with_available(index, count)
        });
        *event_creatures(&town, &part, &creatures).counts()
    };
    // No dwelling: every level's lost; no creatures: the town as it was.
    assert_eq!(counts(&[], &[]), [0; MAX_CREATURE_INDEXES]);
    let kept = town(&[DWELLING_1]).with_available(0, 4);
    assert_eq!(event_creatures(&kept, &part, &[0; 7]), kept);
    // Level 1's dwelling and level 2's: added to the counts there (no week's growth); level 3
    // without a dwelling, level 4 without its, level 7 the Keep lacks: lost.
    let mut expected = [0; MAX_CREATURE_INDEXES];
    expected[0] = 10;
    expected[1] = 4;
    assert_eq!(counts(&[DWELLING_1, DWELLING_2], &[(0, 7)]), expected);
    // The upgraded dwelling ever built: level 1's go to its index, the base's count kept.
    let mut expected = [0; MAX_CREATURE_INDEXES];
    expected[0] = 2;
    expected[up(1)] = 4;
    assert_eq!(
        counts(&[DWELLING_1, UPG_DWELLING_1], &[(0, 2), (up(1), 1)]),
        expected
    );
    // Held at the bound (`TWN-QUIRK-8`).
    let held = counts(&[DWELLING_1], &[(0, MAX_AVAILABLE - 1)]);
    assert_eq!(held[0], MAX_AVAILABLE);
    // A faction without a record keeps its counts.
    let wild = town_of(WILD, &[DWELLING_1]).with_available(0, 5);
    assert_eq!(event_creatures(&wild, &part, &creatures), wild);
}

#[test]
fn an_event_s_added_creatures_are_told_by_line_as_the_counts_rose() {
    // E24 M7 R6 (TWN-EVT-004): each line's rise with the creature of the dwelling it went to, in
    // the record's order; nothing for a line lost, a count held at the bound or an event without
    // creatures; what the bound left of one near it; none for a faction without a record.
    let part = part();
    let record = part.town(KEEP).unwrap();
    let of = |index: usize| part.index_creature(record, index).unwrap();
    let added = |before: &Town, creatures: &[u16]| -> Vec<(CreatureTypeId, u16)> {
        let after = event_creatures(before, &part, creatures);
        added_creatures(&part, (before, &after)).collect()
    };
    let castle = town(&[DWELLING_1, UPG_DWELLING_1, DWELLING_2]);
    let castle = castle.with_available(0, 9).with_available(up(1), 2);
    assert_eq!(
        added(&castle, &[3, 4, 5, 6, 0, 0, 9]),
        [(of(up(1)), 3), (of(1), 4)]
    );
    assert!(added(&castle, &[0; 7]).is_empty());
    assert!(added(&town(&[]), &[3; 7]).is_empty());
    let near = castle.with_available(1, MAX_AVAILABLE - 1);
    assert_eq!(added(&near, &[0, 4]), [(of(1), 1)]);
    let full = castle.with_available(1, MAX_AVAILABLE);
    assert!(added(&full, &[0, 4]).is_empty());
    let wild = town_of(WILD, &[DWELLING_1]);
    let more = wild.with_available(0, 5);
    assert_eq!(added_creatures(&part, (&wild, &more)).count(), 0);
}

/// The three-step part's index of line 1's step 2 (E09 T91d2: four lines of three steps,
/// `line − 1 + 4 × step`).
const TOP: usize = 8;

/// The growth at each index of `built`'s Keep town in the three-step part (E09 T91d2).
fn three_growths(built: &[usize]) -> [u16; MAX_CREATURE_INDEXES] {
    let (part, core, town) = (part_three_steps(), core(), town(built));
    let inputs = GrowthInputs::NEUTRAL;
    core::array::from_fn(|index| growth(&town, &part, &core, index, &inputs))
}

// covers: TWN-GRO-001
#[test]
fn a_line_grows_at_its_highest_ever_built_step() {
    let part = part_three_steps();
    assert_eq!(
        (part.steps(), part.indexes(), part.index_of(1, 2)),
        (3, 12, Some(TOP))
    );
    let only = |index: usize, g: u16| {
        let mut expected = [0; MAX_CREATURE_INDEXES];
        expected[index] = g;
        expected
    };
    // The base dwelling: the base; the step-1 dwelling: the upgrade; the step-2 one: its own
    // creature (handle 12, 16), the lower steps none, whether step 1 was built or skipped.
    assert_eq!(three_growths(&[DWELLING_1]), only(0, 14));
    assert_eq!(three_growths(&[DWELLING_1, UPG_DWELLING_1]), only(4, 14));
    let top = only(TOP, 16);
    assert_eq!(
        three_growths(&[DWELLING_1, UPG_DWELLING_1, UPG2_DWELLING_1]),
        top
    );
    assert_eq!(three_growths(&[DWELLING_1, UPG2_DWELLING_1]), top);
    // The walks' growing set: the step-2 index alone, the other lines' as before.
    let town = town(&[DWELLING_1, UPG_DWELLING_1, UPG2_DWELLING_1, DWELLING_2]);
    let growths = TownGrowth::of(&town, &part).unwrap();
    assert_eq!(growths.growing(), 1 << TOP | 1 << 1);
}

// covers: TWN-GRO-005
#[test]
fn a_higher_step_s_dwelling_takes_its_line_s_lower_steps_creatures() {
    let (part, core) = (part_three_steps(), core());
    let record = part.town(KEEP).unwrap();
    let first = |town: Town, new: &[usize]| first_creatures(town, &part, record, &core, set(new));
    let counts = |town: &Town| [0, 4, TOP].map(|index| town.available(index));
    // The step-2 dwelling over the base and step 1: their counts summed at step 2, theirs 0.
    let held = town(&[DWELLING_1, UPG_DWELLING_1])
        .with_available(0, 3)
        .with_available(4, 5);
    assert_eq!(counts(&first(held, &[UPG2_DWELLING_1])), [0, 0, 8]);
    // Built from nothing in one step: the base's growth first, then each higher step in id
    // order, the step-1 dwelling taking the base's, the step-2 one step 1's.
    let all = first(town(&[]), &[DWELLING_1, UPG_DWELLING_1, UPG2_DWELLING_1]);
    assert_eq!(counts(&all), [0, 0, 14]);
    // Held at the bound.
    let full = town(&[])
        .with_available(0, MAX_AVAILABLE)
        .with_available(4, 2);
    assert_eq!(
        counts(&first(full, &[UPG2_DWELLING_1])),
        [0, 0, MAX_AVAILABLE]
    );
}

// covers: TWN-EVT-004
#[test]
fn an_event_s_creatures_go_to_the_line_s_highest_ever_built_step() {
    let part = part_three_steps();
    let creatures = [3, 0, 0, 0, 0, 0, 0];
    let added = |built: &[usize]| {
        let town = event_creatures(&town(built), &part, &creatures);
        [0, 4, TOP].map(|index| town.available(index))
    };
    assert_eq!(added(&[DWELLING_1]), [3, 0, 0]);
    assert_eq!(added(&[DWELLING_1, UPG_DWELLING_1]), [0, 3, 0]);
    assert_eq!(added(&[DWELLING_1, UPG2_DWELLING_1]), [0, 0, 3]);
    assert_eq!(
        added(&[DWELLING_1, UPG_DWELLING_1, UPG2_DWELLING_1]),
        [0, 0, 3]
    );
}

/// The growth at `indexes` of `built`'s Keep town in `part` with `inputs` (E09 T91d2b).
fn growths_in<const N: usize>(
    part: &TownRuleset,
    built: &[usize],
    inputs: &GrowthInputs,
    indexes: [usize; N],
) -> [u16; N] {
    let (core, town) = (core(), town(built));
    indexes.map(|index| growth(&town, part, &core, index, inputs))
}

#[test]
fn the_tree_s_counts_follow_the_records_lines() {
    // E09 T91d2b (design §169): lines, steps, levels and indexes of the eight-line Keep and of
    // the Keep with two lines of level 2; the levels' first lines.
    let eight = part_eight_lines();
    assert_eq!(
        (
            eight.lines(),
            eight.steps(),
            eight.levels(),
            eight.indexes()
        ),
        (8, 2, 8, 16)
    );
    assert_eq!(
        (eight.index_of(8, 0), eight.index_of(8, 1)),
        (Some(7), Some(15))
    );
    let keep = eight.town(KEEP).unwrap();
    assert_eq!(
        (
            eight.index_creature(keep, 7),
            eight.index_creature(keep, 15)
        ),
        (Some(creature(48)), Some(creature(49)))
    );
    assert_eq!(
        [1, 8, 9].map(|level| keep.first_line(level).map(|(line, _)| line)),
        [Some(1), Some(8), None]
    );
    let two = part_two_lines();
    assert_eq!(
        (two.lines(), two.steps(), two.levels(), two.indexes()),
        (5, 2, 4, 10)
    );
    let keep = two.town(KEEP).unwrap();
    let firsts = [1, 2, 3, 4, 5].map(|level| keep.first_line(level).map(|(line, _)| line));
    assert_eq!(firsts, [Some(1), Some(2), Some(4), Some(5), None]);
    assert_eq!(
        (two.index_creature(keep, 2), two.index_creature(keep, 7)),
        (Some(creature(22)), Some(creature(23)))
    );
}

// covers: TWN-GRO-001
#[test]
fn a_line_grows_by_its_own_index_and_the_legion_of_its_level() {
    // E09 T91d2b: the eight-line Keep's line 8 grows 6 at its base or its upgrade, the Legion's
    // level 8 more; two lines of level 2 each take level 2's Legion.
    let mut legion = [0; LEGION];
    legion[1] = 5;
    legion[7] = 3;
    let inputs = owned(0, legion);
    let eight = part_eight_lines();
    let at = [7, 15];
    assert_eq!(
        growths_in(&eight, &[DWELLING_8], &GrowthInputs::NEUTRAL, at),
        [6, 0]
    );
    assert_eq!(growths_in(&eight, &[DWELLING_8], &inputs, at), [9, 0]);
    let upgraded = [DWELLING_8, UPG_DWELLING_8];
    assert_eq!(growths_in(&eight, &upgraded, &inputs, at), [0, 9]);
    let two = part_two_lines();
    let built = [DWELLING_2, DWELLING_3];
    // Lines 2 and 3 (indexes 1 and 2): 9 and 5, each + level 2's 5.
    assert_eq!(
        growths_in(&two, &built, &GrowthInputs::NEUTRAL, [1, 2]),
        [9, 5]
    );
    assert_eq!(growths_in(&two, &built, &inputs, [1, 2]), [14, 10]);
    let upgraded = [DWELLING_2, DWELLING_3, UPG_DWELLING_3];
    assert_eq!(growths_in(&two, &upgraded, &inputs, [1, 2, 7]), [14, 0, 10]);
}

// covers: TWN-GRO-005
#[test]
fn a_dwelling_past_line_7_or_of_a_level_s_second_line_gives_its_first_creatures() {
    // E09 T91d2b: each line's own indexes.
    let (core, eight) = (core(), part_eight_lines());
    let record = eight.town(KEEP).unwrap();
    let first = |town: Town, new: &[usize]| first_creatures(town, &eight, record, &core, set(new));
    let base = first(town(&[]), &[DWELLING_8]);
    assert_eq!([7, 15].map(|i| base.available(i)), [6, 0]);
    let up = first(base, &[UPG_DWELLING_8]);
    assert_eq!([7, 15].map(|i| up.available(i)), [0, 6]);
    let two = part_two_lines();
    let record = two.town(KEEP).unwrap();
    let both = first_creatures(
        town(&[]),
        &two,
        record,
        &core,
        set(&[DWELLING_2, DWELLING_3, UPG_DWELLING_3]),
    );
    assert_eq!([1, 2, 7].map(|i| both.available(i)), [9, 0, 5]);
}

// covers: TWN-EVT-004
#[test]
fn an_event_s_creatures_are_by_line_the_eighth_s_too() {
    // E09 T91d2b: the event's counts by line; the eight-line Keep's line 8 takes the eighth, a
    // ninth (past the part's lines) is lost; two lines of level 2 each take their own.
    let eight = part_eight_lines();
    let counts = [1, 0, 0, 0, 0, 0, 0, 4, 9];
    let added = event_creatures(&town(&[DWELLING_1, DWELLING_8]), &eight, &counts);
    assert_eq!([0, 7, 15].map(|i| added.available(i)), [1, 4, 0]);
    let upgraded = town(&[DWELLING_8, UPG_DWELLING_8]);
    let added = event_creatures(&upgraded, &eight, &counts);
    assert_eq!([7, 15].map(|i| added.available(i)), [0, 4]);
    // Fewer counts than lines: the rest add nothing.
    let short = event_creatures(&upgraded, &eight, &[2]);
    assert_eq!(short, upgraded);
    let two = part_two_lines();
    let added = event_creatures(&town(&[DWELLING_2, DWELLING_3]), &two, &[0, 3, 5]);
    assert_eq!([1, 2].map(|i| added.available(i)), [3, 5]);
}
