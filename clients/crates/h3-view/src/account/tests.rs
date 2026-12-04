//! The shared sources' tests (E24 M6 T1b1): invented keys and effects; the battle client's own
//! tests run them over a battle's observation, the map's over a hero's facts.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use h3_protocol::wire::{Affects, KeyTables, MoraleLuck, Source};
use h3_ui::stats::{Building, HeroList};
use h3_ui::text::Catalogue;

use super::{
    ANGELS, DEVILS, HALFLINGS, Kind, MINOTAURS, Member, Ruled, alignments, cap_artifact, first_of,
    hero_list, joined, minimum, undead, with_grail,
};

/// Keys: the skills Leadership (0), Luck (1) and Archery (2); the artifacts the Spirit of
/// Oppression (0), the Hourglass (1), the Pendant of Courage (2), the Clover of Fortune (3) and a
/// sword (4).
fn keys() -> KeyTables {
    let strings = |keys: &[&str]| keys.iter().map(|&k| String::from(k)).collect();
    KeyTables {
        skills: strings(&["base:leadership", "base:luck", "base:archery"]),
        artifacts: strings(&[
            "base:spirit_of_oppression",
            "base:hourglass_of_the_evil_hour",
            "base:pendant_of_courage",
            "base:clover_of_fortune",
            "base:sword",
        ]),
        ..KeyTables::default()
    }
}

fn morale(amount: i8, affects: Affects, source: Source) -> MoraleLuck {
    MoraleLuck::Morale {
        amount,
        affects,
        source,
    }
}

fn luck(amount: i8, affects: Affects, source: Source) -> MoraleLuck {
    MoraleLuck::Luck {
        amount,
        affects,
        source,
    }
}

const fn artifact(artifact: u16) -> Source {
    Source::Artifact { artifact }
}

fn member(original: u32, faction: Option<usize>, undead: bool) -> Member {
    Member {
        original: Some(original),
        plural: Some(alloc::format!("plural {original}")),
        ruled: Some(Ruled { faction, undead }),
    }
}

#[test]
fn an_army_s_alignments_count_the_joined_factions_as_one() {
    let army = [
        member(1, Some(0), false),
        member(2, Some(1), false),
        member(3, Some(2), false),
        member(4, None, true),
        // Unknown to the rules: no alignment, not undead.
        Member {
            original: Some(5),
            ..Member::default()
        },
    ];
    assert_eq!(alignments(&army, &[]), 4);
    assert_eq!(alignments(&army, &[1, 0]), 3);
    assert_eq!(alignments(&army, &[5, 6]), 4);
    assert_eq!(alignments(&[], &[]), 0);
    assert!(undead(&army));
    assert!(!undead(&army[..3]));
    assert!(!undead(&army[4..]));
}

#[test]
fn the_creatures_named_are_the_first_kind_held() {
    let army = [member(12, Some(0), false), member(13, Some(0), false)];
    assert_eq!(first_of(&army, &ANGELS), Some("plural 13".into()));
    assert_eq!(first_of(&army[..1], &ANGELS), Some("plural 12".into()));
    assert_eq!(first_of(&army, &DEVILS), None);
    let nameless = [Member {
        original: Some(13),
        ..Member::default()
    }];
    assert_eq!(first_of(&nameless, &ANGELS), None);
    assert_eq!(
        minimum(&member(78, Some(4), false), &MINOTAURS),
        Some("plural 78".into())
    );
    assert_eq!(minimum(&member(78, Some(4), false), &HALFLINGS), None);
    assert_eq!(minimum(&Member::default(), &HALFLINGS), None);
}

#[test]
fn the_alliance_joins_its_group_s_factions() {
    let effects = [
        morale(1, Affects::Own, artifact(2)),
        MoraleLuck::AlignmentGroup {
            factions: vec![0, 2, 4],
            source: artifact(4),
        },
    ];
    assert_eq!(joined(&effects), vec![0, 2, 4]);
    assert_eq!(joined(&effects[..1]), Vec::<usize>::new());
}

#[test]
fn a_cap_names_its_artifact_where_it_reaches() {
    let (keys, catalogue) = (keys(), Catalogue::default());
    let cap = |lists: &[(&[MoraleLuck], bool)], kind| cap_artifact(lists, &keys, &catalogue, kind);
    let spirit = [MoraleLuck::MoraleAtMost {
        value: 0,
        affects: Affects::Own,
        source: artifact(0),
    }];
    let hourglass = [MoraleLuck::LuckAtMost {
        value: 0,
        affects: Affects::Both,
        source: artifact(1),
    }];
    assert_eq!(
        cap(&[(&spirit[..], true)], Kind::Morale),
        Some("artifact.84".into())
    );
    assert_eq!(cap(&[(&spirit[..], false)], Kind::Morale), None);
    assert_eq!(cap(&[(&spirit[..], true)], Kind::Luck), None);
    assert_eq!(
        cap(&[(&spirit[..], false), (&hourglass[..], false)], Kind::Luck),
        Some("artifact.85".into())
    );
    // The enemy's: it reaches the other side's stacks alone.
    let enemy = [MoraleLuck::LuckAtMost {
        value: 0,
        affects: Affects::Enemy,
        source: artifact(1),
    }];
    assert_eq!(cap(&[(&enemy[..], true)], Kind::Luck), None);
    assert_eq!(
        cap(&[(&enemy[..], false)], Kind::Luck),
        Some("artifact.85".into())
    );
    // A cap of another source, of an artifact not listed or of an unknown handle: none.
    let others = [
        MoraleLuck::LuckAtMost {
            value: 0,
            affects: Affects::Both,
            source: Source::Specialty,
        },
        MoraleLuck::LuckAtMost {
            value: 0,
            affects: Affects::Both,
            source: artifact(4),
        },
        MoraleLuck::LuckAtMost {
            value: 0,
            affects: Affects::Both,
            source: artifact(40),
        },
    ];
    assert_eq!(cap(&[(&others[..], true)], Kind::Luck), None);
}

#[test]
fn a_hero_s_list_names_its_artifacts_and_skill() {
    let keys = keys();
    let effects = [
        morale(3, Affects::Own, artifact(2)),
        morale(3, Affects::Both, artifact(2)),
        morale(2, Affects::Own, Source::Skill { skill: 0, level: 2 }),
        morale(1, Affects::Own, Source::Skill { skill: 2, level: 3 }),
        morale(-1, Affects::Enemy, artifact(4)),
        morale(1, Affects::Own, artifact(4)),
        morale(1, Affects::Own, artifact(40)),
        morale(1, Affects::Own, Source::Temporary),
        luck(1, Affects::Own, artifact(3)),
        luck(3, Affects::Own, Source::Skill { skill: 1, level: 3 }),
        MoraleLuck::MoraleAtMost {
            value: 0,
            affects: Affects::Own,
            source: artifact(0),
        },
    ];
    let list = hero_list(&effects, &keys, Kind::Morale);
    assert_eq!(
        list,
        HeroList {
            total: 12,
            artifacts: vec![108],
            skill: 2,
            grail: None,
        }
    );
    let list = hero_list(&effects, &keys, Kind::Luck);
    assert_eq!(
        list,
        HeroList {
            total: 4,
            artifacts: vec![46],
            skill: 3,
            grail: None,
        }
    );
    assert_eq!(hero_list(&[], &keys, Kind::Luck), HeroList::default());
}

#[test]
fn the_grail_s_building_is_named_by_its_key() {
    let building = |faction: u16, index: u8| match (faction, index) {
        (0, 26) => Some("colossus"),
        (1, 26) => Some("spirit_guardian"),
        (1, 5) => Some("tavern"),
        _ => None,
    };
    let at = |faction, index| Source::Building { faction, index };
    let effects = [
        morale(2, Affects::Own, at(0, 26)),
        luck(2, Affects::Own, at(1, 26)),
        luck(1, Affects::Own, at(1, 5)),
        luck(1, Affects::Own, Source::Specialty),
        MoraleLuck::LuckAtMost {
            value: 0,
            affects: Affects::Own,
            source: at(1, 26),
        },
    ];
    let grail = |effects: &[MoraleLuck], kind| {
        with_grail(HeroList::default(), effects, &building, kind).grail
    };
    assert_eq!(grail(&effects, Kind::Morale), Some(Building::Colossus));
    assert_eq!(grail(&effects, Kind::Luck), Some(Building::SpiritGuardian));
    assert_eq!(grail(&effects[2..], Kind::Luck), None);
    // A Castle's Colossus names no luck, a Rampart's Spirit Guardian no morale.
    let crossed = [
        luck(2, Affects::Own, at(0, 26)),
        morale(2, Affects::Own, at(1, 26)),
    ];
    assert_eq!(grail(&crossed, Kind::Luck), None);
    assert_eq!(grail(&crossed, Kind::Morale), None);
}
