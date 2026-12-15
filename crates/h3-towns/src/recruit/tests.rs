//! Tests of recruitment at a town (E09 T27) on the fixture's Keep: level 1's creature 10 and its
//! upgrade 11 (the dwelling 17, its upgrade 18, the horde 20 and the upgraded horde 21), level 2's
//! 20 (the dwelling 19), level 3's 30 without an upgrade, the Shrine 22 its Portal; the Marsh's
//! one level, 50.

extern crate std;

use std::string::ToString;
use std::vec;
use std::vec::Vec;

use super::*;
use crate::fixture::{
    DWELLING_1, DWELLING_2, DWELLING_3, DWELLING_8, HORDE_1, MARSH, SHRINE, TAVERN, UPG_DWELLING_1,
    UPG_DWELLING_3, UPG_DWELLING_8, UPG_HORDE_1, UPG2_DWELLING_1, WILD, creature, empty_part,
    index, part, part_eight_lines, part_three_steps, part_two_lines, part_with_keep, town, town_of,
};
use crate::record::Summoned;

/// The Keep's building at `index`.
fn b(index: usize) -> BuildingId {
    BuildingId::from_index(index).unwrap()
}

/// The source of the part's index of `line` and `step` ([`index`]).
fn source(line: u8, step: u8) -> RecruitSource {
    RecruitSource::Index(u8::try_from(index(line, step)).unwrap())
}

/// `town` with `count` available at each of `indexes`.
fn with_counts(mut town: Town, indexes: &[usize], count: u16) -> Town {
    for &index in indexes {
        town = town.with_available(index, count);
    }
    town
}

/// A Portal holding `count` of creature `raw`.
fn held(raw: u16, count: u16) -> Option<Summoned> {
    Some(Summoned {
        creature: creature(raw),
        count,
    })
}

#[test]
fn a_standing_dwelling_or_horde_sells_its_index() {
    // covers: TWN-REC-001
    let cases = [
        (vec![DWELLING_1], DWELLING_1, 0),
        (vec![DWELLING_1, DWELLING_2], DWELLING_2, 0),
        (vec![DWELLING_1, UPG_DWELLING_1], UPG_DWELLING_1, 1),
        // The horde supersedes its dwelling and sells the dwelling's index.
        (vec![DWELLING_1, HORDE_1], HORDE_1, 0),
        (
            vec![DWELLING_1, HORDE_1, UPG_DWELLING_1, UPG_HORDE_1],
            UPG_HORDE_1,
            1,
        ),
    ];
    for (built, building, step) in cases {
        assert_eq!(
            recruit_source(&town(&built), &part(), b(building)),
            Ok(source(if building == DWELLING_2 { 2 } else { 1 }, step)),
            "{built:?} {building}"
        );
    }
}

#[test]
fn a_building_that_sells_nothing_is_refused() {
    // covers: TWN-REC-001
    let keep = town(&[DWELLING_1, TAVERN, UPG_DWELLING_1, HORDE_1]);
    let refused = [
        (b(TAVERN), TownCommandError::NotRecruiting),
        (b(63), TownCommandError::UnknownBuilding),
        // Never built, or superseded by its upgrade.
        (b(DWELLING_2), TownCommandError::NotStanding),
        (b(DWELLING_1), TownCommandError::NotStanding),
        // A base horde standing beside the upgraded dwelling: its count was moved.
        (b(HORDE_1), TownCommandError::NotStanding),
    ];
    for (building, error) in refused {
        assert_eq!(recruit_source(&keep, &part(), building), Err(error));
    }
    assert_eq!(
        recruit_source(&keep, &part(), b(UPG_DWELLING_1)),
        Ok(source(1, 1))
    );
    // A town without a record in the part has no building.
    assert_eq!(
        recruit_source(&keep, &empty_part(), b(DWELLING_1)),
        Err(TownCommandError::UnknownBuilding)
    );
}

#[test]
fn the_recruiting_buildings_are_those_the_source_accepts() {
    // covers: TWN-REC-001, TWN-REC-002
    let towns = [
        town(&[
            DWELLING_1,
            TAVERN,
            UPG_DWELLING_1,
            HORDE_1,
            DWELLING_2,
            SHRINE,
        ]),
        town(&[DWELLING_1, HORDE_1, SHRINE]).with_portal(held(50, 1)),
        town(&[DWELLING_1, HORDE_1, UPG_DWELLING_1, UPG_HORDE_1]),
        town(&[]),
    ];
    for keep in towns {
        let sells: Vec<usize> = recruiting(&keep, &part())
            .iter()
            .map(BuildingId::index)
            .collect();
        let accepted: Vec<usize> = (0..64)
            .filter(|&i| recruit_source(&keep, &part(), b(i)).is_ok())
            .collect();
        assert_eq!(sells, accepted, "{keep:?}");
    }
    assert_eq!(
        recruiting(
            &town(&[DWELLING_1, TAVERN, UPG_DWELLING_1, HORDE_1, DWELLING_2]),
            &part()
        )
        .iter()
        .map(BuildingId::index)
        .collect::<Vec<_>>(),
        vec![UPG_DWELLING_1, DWELLING_2]
    );
    assert!(recruiting(&town(&[DWELLING_1]), &empty_part()).is_empty());
}

#[test]
fn a_dwelling_of_no_level_sells_nothing() {
    // covers: TWN-REC-001
    for level in [0, 8] {
        let part = part_with_keep(|keep| {
            let dwelling = keep.buildings[DWELLING_2].roles.dwelling.as_mut().unwrap();
            dwelling.line = level;
        });
        assert_eq!(
            recruit_source(&town(&[DWELLING_1, DWELLING_2]), &part, b(DWELLING_2)),
            Err(TownCommandError::NotStanding),
            "level {level}"
        );
    }
}

#[test]
fn the_portal_sells_only_what_it_holds() {
    // covers: TWN-REC-002
    let empty = town(&[DWELLING_1, SHRINE]);
    assert_eq!(
        recruit_source(&empty, &part(), b(SHRINE)),
        Err(TownCommandError::NothingSummoned)
    );
    let full = empty.with_portal(held(50, 6));
    assert_eq!(
        recruit_source(&full, &part(), b(SHRINE)),
        Ok(RecruitSource::Portal)
    );
    assert_eq!(
        recruit_source(&town(&[DWELLING_1]), &part(), b(SHRINE)),
        Err(TownCommandError::NotStanding)
    );
    // Even an empty Portal holding a count of 0 is a source: the dialog opens.
    let zero = empty.with_portal(held(50, 0));
    assert_eq!(
        recruit_source(&zero, &part(), b(SHRINE)),
        Ok(RecruitSource::Portal)
    );
}

#[test]
fn an_upgraded_index_sells_both_creatures_from_one_count() {
    // covers: TWN-REC-001
    let keep = with_counts(town(&[DWELLING_1, UPG_DWELLING_1]), &[0, index(1, 1)], 5);
    let keep = keep.with_available(index(1, 1), 12);
    assert_eq!(
        recruit_stock(&keep, &part(), source(1, 1)),
        vec![(creature(11), 12), (creature(10), 12)]
    );
    assert_eq!(
        recruit_stock(&keep, &part(), RecruitSource::Index(0)),
        vec![(creature(10), 5)]
    );
    assert_eq!(
        recruit_stock(&keep, &part(), RecruitSource::Index(1)),
        vec![(creature(20), 0)]
    );
    // Line 3 has no step 1; past the part's eight indexes nothing.
    let past = u8::try_from(part().indexes()).unwrap();
    for at in [
        source(3, 1),
        RecruitSource::Index(past),
        RecruitSource::Index(20),
    ] {
        assert_eq!(recruit_stock(&keep, &part(), at), vec![], "{at:?}");
    }
    // The Marsh's one line, none at another line's index; the Wild has no record.
    let marsh = town_of(MARSH, &[])
        .with_available(0, 3)
        .with_available(1, 3);
    assert_eq!(
        recruit_stock(&marsh, &part(), RecruitSource::Index(0)),
        vec![(creature(50), 3)]
    );
    assert_eq!(recruit_stock(&marsh, &part(), source(2, 0)), vec![]);
    let wild = town_of(WILD, &[]).with_available(0, 3);
    assert_eq!(
        recruit_stock(&wild, &part(), RecruitSource::Index(0)),
        vec![]
    );
}

#[test]
fn the_portals_stock_is_its_creature() {
    // covers: TWN-REC-002
    let keep = town(&[SHRINE]);
    assert_eq!(recruit_stock(&keep, &part(), RecruitSource::Portal), vec![]);
    assert_eq!(
        recruit_stock(
            &keep.with_portal(held(20, 9)),
            &part(),
            RecruitSource::Portal
        ),
        vec![(creature(20), 9)]
    );
}

#[test]
fn a_purchase_is_of_a_creature_sold_within_its_count() {
    // covers: TWN-REC-001
    let keep = town(&[DWELLING_1, UPG_DWELLING_1]).with_available(index(1, 1), 4);
    let at = source(1, 1);
    for raw in [10, 11] {
        for amount in 1..=4 {
            assert_eq!(
                check_recruit(&keep, &part(), at, (creature(raw), amount)),
                Ok(())
            );
        }
    }
    assert_eq!(
        check_recruit(&keep, &part(), at, (creature(20), 1)),
        Err(RecruitError::NotOffered(creature(20)))
    );
    for amount in [0, 5, u32::MAX] {
        assert_eq!(
            check_recruit(&keep, &part(), at, (creature(11), amount)),
            Err(RecruitError::Amount(amount))
        );
    }
    let portal = town(&[SHRINE]).with_portal(held(50, 2));
    assert_eq!(
        check_recruit(&portal, &part(), RecruitSource::Portal, (creature(50), 2)),
        Ok(())
    );
    assert_eq!(
        check_recruit(&portal, &part(), RecruitSource::Portal, (creature(50), 3)),
        Err(RecruitError::Amount(3))
    );
}

#[test]
fn a_purchase_lowers_the_one_count_and_never_below_zero() {
    // covers: TWN-REC-001
    let up = index(1, 1);
    let keep = with_counts(town(&[DWELLING_1, UPG_DWELLING_1]), &[0, up, 1], 10);
    let bought = recruit(&keep, source(1, 1), 3);
    assert_eq!(bought, keep.with_available(up, 7));
    // Either creature of the index is bought from the one count; the rest of the town is kept.
    assert_eq!(
        recruit_stock(&bought, &part(), source(1, 1)),
        vec![(creature(11), 7), (creature(10), 7)]
    );
    assert_eq!(bought.available(0), 10);
    assert_eq!(
        recruit(&keep, RecruitSource::Index(1), 70_000).available(1),
        0
    );
    assert_eq!(recruit(&keep, RecruitSource::Index(1), 11).available(1), 0);
}

#[test]
fn a_portals_purchase_keeps_its_creature() {
    // covers: TWN-REC-002
    let keep = town(&[SHRINE]).with_portal(held(50, 6));
    assert_eq!(
        recruit(&keep, RecruitSource::Portal, 6).portal(),
        held(50, 0)
    );
    assert_eq!(
        recruit(&keep, RecruitSource::Portal, 2).portal(),
        held(50, 4)
    );
    let empty = town(&[SHRINE]);
    assert_eq!(recruit(&empty, RecruitSource::Portal, 1), empty);
}

#[test]
fn every_refusal_has_a_message() {
    assert_eq!(
        RecruitError::NotOffered(creature(20)).to_string(),
        "creature 20 is not the source's"
    );
    assert_eq!(
        RecruitError::Amount(7).to_string(),
        "7 is not an amount the source holds"
    );
}

#[test]
fn a_line_s_highest_built_step_sells_every_step_down_to_the_base_from_one_count() {
    // covers: TWN-REC-001, TWN-REC-002
    // E09 T91d2: line 1 of three steps (10, 11, 12), its step 2 at index 8.
    let part = part_three_steps();
    let top = RecruitSource::Index(8);
    let keep = town(&[DWELLING_1, UPG_DWELLING_1, UPG2_DWELLING_1]).with_available(8, 6);
    assert_eq!(
        recruit_stock(&keep, &part, top),
        vec![(creature(12), 6), (creature(11), 6), (creature(10), 6)]
    );
    assert_eq!(recruit_source(&keep, &part, b(UPG2_DWELLING_1)), Ok(top));
    // The lower steps' dwellings are superseded: not standing.
    for building in [DWELLING_1, UPG_DWELLING_1] {
        assert_eq!(
            recruit_source(&keep, &part, b(building)),
            Err(TownCommandError::NotStanding)
        );
    }
    // The upgraded horde stands beside step 2's dwelling, but its step-1 count was moved up: not
    // standing either (in the two-step part it sells step 1).
    let horde = town(&[
        DWELLING_1,
        UPG_DWELLING_1,
        HORDE_1,
        UPG_HORDE_1,
        UPG2_DWELLING_1,
    ]);
    assert_eq!(
        recruit_source(&horde, &part, b(UPG_HORDE_1)),
        Err(TownCommandError::NotStanding)
    );
    assert_eq!(
        recruit_source(&horde, &crate::fixture::part(), b(UPG_HORDE_1)),
        Ok(source(1, 1))
    );
    // Step 1's dwelling standing alone sells step 1 and the base; the listing's buildings.
    let step_1 = town(&[DWELLING_1, UPG_DWELLING_1]).with_available(4, 2);
    assert_eq!(
        recruit_stock(&step_1, &part, RecruitSource::Index(4)),
        vec![(creature(11), 2), (creature(10), 2)]
    );
    assert!(recruiting(&keep, &part).contains(b(UPG2_DWELLING_1)));
    assert!(!recruiting(&keep, &part).contains(b(UPG_DWELLING_1)));
}

#[test]
fn a_line_past_seven_and_a_level_s_second_line_sell_at_their_own_indexes() {
    // covers: TWN-REC-001, TWN-REC-002
    // E09 T91d2b: the eight-line Keep's line 8 (48, 49) at indexes 7 and 15.
    let eight = part_eight_lines();
    let base = town(&[DWELLING_8]).with_available(7, 5);
    assert_eq!(
        recruit_source(&base, &eight, b(DWELLING_8)),
        Ok(RecruitSource::Index(7))
    );
    let stock = recruit_stock(&base, &eight, RecruitSource::Index(7));
    assert_eq!(stock, vec![(creature(48), 5)]);
    let upgraded = town(&[DWELLING_8, UPG_DWELLING_8]).with_available(15, 3);
    let top = RecruitSource::Index(15);
    assert_eq!(
        recruit_source(&upgraded, &eight, b(UPG_DWELLING_8)),
        Ok(top)
    );
    assert_eq!(
        recruit_stock(&upgraded, &eight, top),
        vec![(creature(49), 3), (creature(48), 3)]
    );
    assert_eq!(recruit(&upgraded, top, 2).available(15), 1);
    // Two lines of level 2: line 3 (22, 23) at indexes 2 and 7, line 2 its own.
    let two = part_two_lines();
    let both = town(&[DWELLING_2, DWELLING_3, UPG_DWELLING_3])
        .with_available(1, 4)
        .with_available(7, 6);
    assert_eq!(
        recruit_source(&both, &two, b(DWELLING_2)),
        Ok(RecruitSource::Index(1))
    );
    assert_eq!(
        recruit_source(&both, &two, b(UPG_DWELLING_3)),
        Ok(RecruitSource::Index(7))
    );
    assert_eq!(
        recruit_source(&both, &two, b(DWELLING_3)),
        Err(TownCommandError::NotStanding)
    );
    assert_eq!(
        recruit_stock(&both, &two, RecruitSource::Index(7)),
        vec![(creature(23), 6), (creature(22), 6)]
    );
    assert_eq!(
        recruit_stock(&both, &two, RecruitSource::Index(1)),
        vec![(creature(20), 4)]
    );
}
