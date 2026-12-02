//! Tests of what a town's buildings a hero visits give (E09 T67a; TWN-STB-001, TWN-ONC-001): the
//! standing Stables and the standing building visited once with its gain, nothing for one not
//! built or superseded, nothing for a faction without a record; the legal listing's
//! [`crate::guild_offers`] answering the same where a hero stands.

use super::*;
use crate::fixture::{
    KEEP, MARSH, WILD, building, guild_core, part_with_keep, roles, sage, town, town_of,
};
use crate::ruleset::TownRecord;
use crate::{GuildOffers, PrimarySkill, TownStatic, guild_offers};

/// The Keep with its Stables, a building visited once of `gain` and a building superseding both.
fn keep_with(gain: Option<VisitGain>) -> TownRuleset {
    part_with_keep(|keep: &mut TownRecord| {
        let (stables, once) = (keep.buildings.len(), keep.buildings.len() + 1);
        keep.buildings.extend([
            building("stables", &[], roles(|r| r.stables = true)),
            building(
                "once",
                &[],
                roles(|r| match gain {
                    Some(VisitGain::Primary(primary)) => r.visit_primary = Some(primary),
                    Some(VisitGain::Experience(amount)) => r.visit_experience = Some(amount),
                    None => {}
                }),
            ),
            building("over", &[stables, once], roles(|_| {})),
        ]);
    })
}

/// The index of the Keep's building `k` in `part`.
fn at(part: &TownRuleset, k: &str) -> usize {
    part.town(KEEP).unwrap().building_by_key(k).unwrap().index()
}

const WALL: VisitGain = VisitGain::Primary(VisitPrimary {
    skill: PrimarySkill::Knowledge,
    amount: 1,
});

// covers: TWN-STB-001, TWN-ONC-001
#[test]
fn a_town_s_standing_stables_and_building_visited_once_are_its_visit() {
    for gain in [WALL, VisitGain::Experience(1000)] {
        let part = keep_with(Some(gain));
        let (stables, once, over) = (at(&part, "stables"), at(&part, "once"), at(&part, "over"));
        assert_eq!(building_visit(&town(&[]), &part), BuildingVisit::NONE);
        assert_eq!(
            building_visit(&town(&[stables]), &part),
            BuildingVisit {
                stables: true,
                once: None
            }
        );
        assert_eq!(
            building_visit(&town(&[once]), &part),
            BuildingVisit {
                stables: false,
                once: Some(gain)
            }
        );
        assert_eq!(
            building_visit(&town(&[stables, once]), &part),
            BuildingVisit {
                stables: true,
                once: Some(gain)
            }
        );
        // Ever built but superseded: neither stands (the standing set, survey §2).
        assert_eq!(
            building_visit(&town(&[stables, once, over]), &part),
            BuildingVisit::NONE
        );
    }
}

// covers: TWN-ONC-001
#[test]
fn a_building_without_a_visit_role_gives_no_visit_and_a_faction_without_a_record_nothing() {
    let part = keep_with(None);
    let once = at(&part, "once");
    assert_eq!(building_visit(&town(&[once]), &part), BuildingVisit::NONE);
    let part = keep_with(Some(WALL));
    assert_eq!(
        building_visit(&town_of(WILD, &[0]), &part),
        BuildingVisit::NONE
    );
    // The Marsh's record has neither role.
    assert_eq!(
        building_visit(&town_of(MARSH, &[0]), &part),
        BuildingVisit::NONE
    );
}

// covers: TWN-GLD-006, TWN-STB-001, TWN-ONC-001
#[test]
fn the_listing_s_offers_tell_the_standing_visit_buildings_where_a_hero_stands() {
    let (core, part) = (guild_core(&[]), keep_with(Some(WALL)));
    let (stables, once, over) = (at(&part, "stables"), at(&part, "once"), at(&part, "over"));
    let statics = TownStatic::default();
    let hero = sage(&core, false, 0, &[]);
    let offers =
        |built: &[usize], heroes| guild_offers(&town(built), &statics, &part, &core, heroes);
    let shown = |offers: GuildOffers<'_>| (offers.stables, offers.once);
    for heroes in [(Some(&hero), None), (None, Some(&hero))] {
        assert_eq!(shown(offers(&[stables, once], heroes)), (true, true));
        assert_eq!(shown(offers(&[stables], heroes)), (true, false));
        assert_eq!(shown(offers(&[once], heroes)), (false, true));
        assert_eq!(
            shown(offers(&[stables, once, over], heroes)),
            (false, false)
        );
    }
    // No hero there: nothing asked.
    assert_eq!(
        shown(offers(&[stables, once], (None, None))),
        (false, false)
    );
    // A faction without a record.
    let wild = guild_offers(
        &town_of(WILD, &[]),
        &statics,
        &part,
        &core,
        (Some(&hero), None),
    );
    assert_eq!(shown(wild), (false, false));
}
