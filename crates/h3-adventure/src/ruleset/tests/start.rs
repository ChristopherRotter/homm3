//! The start's numbers in the ruleset part (E10 T15a; increment 3's design note §45, part v28):
//! each difficulty row's computer factors (GAM-DIF-001, -002), `[params.start]` (GAM-BON-002,
//! -004, GAM-HCP-001) and the bonus Resource by faction (GAM-BON-003): compiled, checked and
//! hashed. Beside them the hero classes' aggression (E31 T7d, part v38, CPU-SIM-014).

extern crate std;

use h3_content::{ArtifactClass, FactionDef, HeroClassDef, HeroClassId, ResourceId};

use super::*;
use crate::{BonusResourceDef, ClassAggressionDef, MAX_AGGRESSION, StartParamsDef};

fn faction(k: &str) -> FactionDef {
    FactionDef {
        key: key(k),
        name: "Faction".into(),
        native_terrain: None,
    }
}

fn class(k: &str, faction: &str) -> HeroClassDef {
    HeroClassDef {
        key: key(k),
        name: "Class".into(),
        faction: key(faction),
        primary: [1, 1, 1, 1],
        primary_gain: [[25, 25, 25, 25], [25, 25, 25, 25]],
        skill_weights: vec![],
        offer_intervals: [4, 4],
    }
}

fn aggression(k: &str, hundredths: u16) -> ClassAggressionDef {
    ClassAggressionDef {
        class: key(k),
        hundredths,
    }
}

/// [`core`] with the factions `t:castle` and `u:fen`, the classes `t:knight` and `t:cleric` of the
/// first and `u:witch` of the second.
fn start_core() -> Ruleset {
    let t = ContentPack {
        terrains: vec![terrain("t:grass"), terrain("t:sea"), terrain("t:rock")],
        resources: vec![resource("t:wood"), resource("t:gold")],
        factions: vec![faction("t:castle")],
        hero_classes: vec![class("t:knight", "t:castle"), class("t:cleric", "t:castle")],
        creatures: vec![
            creature("t:imp", 1, false),
            creature("t:gog", 2, false),
            creature("t:cart", 1, true),
        ],
        profiles: vec![ProfileDef {
            key: key("t:faithful"),
            quirks: vec![],
        }],
        ..ContentPack::new(manifest("t", &[]))
    };
    let u = ContentPack {
        terrains: vec![terrain("u:swamp")],
        resources: vec![resource("u:gem")],
        factions: vec![faction("u:fen")],
        hero_classes: vec![class("u:witch", "u:fen")],
        creatures: vec![creature("u:wisp", 1, false)],
        ..ContentPack::new(manifest("u", &["t"]))
    };
    let v = ContentPack::new(manifest("v", &[]));
    Ruleset::compile(&[t, u, v], "t:faithful").unwrap()
}

/// The base pack's start parameters on `t`.
fn start_def() -> StartParamsDef {
    StartParamsDef {
        gold: key("t:gold"),
        gold_unit: 100,
        gold_range: [5, 10],
        artifact: ArtifactClass::Treasure,
        handicaps: [85, 70],
    }
}

/// [`packs`] with the start's parameters, Castle's wood and `u:fen`'s gem, and the second row's
/// computer factors (Expert's; since E31 T5h its movement bonus by kind, ADV-MOV-014), and the
/// aggression of `t:cleric` and `u:witch`.
fn start_packs() -> Vec<AdventurePack> {
    let mut packs = packs();
    let t = pack(&mut packs, "t");
    t.params.as_mut().unwrap().start = Some(start_def());
    t.bonus_resources = vec![BonusResourceDef {
        faction: key("t:castle"),
        resources: vec![key("t:wood"), key("t:gold")],
        range: [5, 10],
    }];
    let row = &mut t.starting_resources[1];
    row.computer_gold = [5, 4];
    row.computer_quarter = vec![key("t:wood")];
    row.computer_sevenths = 1;
    row.computer_movement = vec![75, 75, 125, 75];
    t.class_aggression = vec![aggression("t:cleric", 80)];
    pack(&mut packs, "u").class_aggression = vec![aggression("u:witch", 110)];
    pack(&mut packs, "u").bonus_resources = vec![BonusResourceDef {
        faction: key("u:fen"),
        resources: vec![key("u:gem")],
        range: [3, 6],
    }];
    packs
}

fn start_compile(packs: &[AdventurePack]) -> Result<AdventureRuleset, AdventureCompileError> {
    AdventureRuleset::compile(&start_core(), packs)
}

/// The error of [`start_packs`] edited by `f`.
fn start_err(f: impl FnOnce(&mut Vec<AdventurePack>)) -> AdventureCompileError {
    let mut packs = start_packs();
    f(&mut packs);
    start_compile(&packs).unwrap_err()
}

// covers: GAM-BON-002, GAM-BON-003, GAM-BON-004, GAM-HCP-001, ADV-MOV-014
#[test]
fn the_starts_numbers_compile_into_the_part() {
    let core = start_core();
    let part = start_compile(&start_packs()).unwrap();
    let resource = |k: &str| {
        let index = core
            .resources()
            .iter()
            .position(|r| r.key == key(k))
            .unwrap();
        ResourceId::from_raw(u16::try_from(index).unwrap())
    };
    let faction = |k: &str| core.faction_by_key(k).unwrap();
    let start = part.params().start().unwrap();
    assert_eq!(start.gold, resource("t:gold"));
    assert_eq!((start.gold_unit, start.gold_range), (100, [5, 10]));
    assert_eq!(start.artifact, ArtifactClass::Treasure);
    assert_eq!(start.handicaps, [85, 70]);
    let castle = part.bonus_resource(faction("t:castle")).unwrap();
    assert_eq!(castle.resources, [resource("t:wood"), resource("t:gold")]);
    assert_eq!(castle.range, [5, 10]);
    let fen = part.bonus_resource(faction("u:fen")).unwrap();
    assert_eq!(
        (fen.resources.as_slice(), fen.range),
        (&[resource("u:gem")][..], [3, 6])
    );
    // A row without factors: none.
    let rows = part.starting_resources();
    assert_eq!(rows[0].computer_gold(), [1, 1]);
    assert!(rows[0].computer_quarter().is_empty());
    assert_eq!(rows[0].computer_sevenths(), 0);
    assert_eq!(rows[1].computer_gold(), [5, 4]);
    assert_eq!(rows[1].computer_quarter(), [resource("t:wood")]);
    assert_eq!(rows[1].computer_sevenths(), 1);
    // E31 T5h (ADV-MOV-014): the movement bonus by kind, none past the list or without one.
    let by_kind = |row: &StartingResources| [0, 1, 2, 3, 4].map(|kind| row.computer_movement(kind));
    assert_eq!(by_kind(&rows[0]), [0; 5]);
    assert_eq!(by_kind(&rows[1]), [75, 75, 125, 75, 0]);
    // Without them: none, and no entry.
    let plain = start_compile(&packs()).unwrap();
    assert!(plain.params().start().is_none());
    assert!(plain.bonus_resource(faction("t:castle")).is_none());
}

// covers: GAM-BON-002, GAM-BON-003, GAM-HCP-001, ADV-MOV-014
#[test]
fn every_start_number_moves_the_parts_hash() {
    let hash = |f: fn(&mut Vec<AdventurePack>)| {
        let mut packs = start_packs();
        f(&mut packs);
        start_compile(&packs).unwrap().content_hash()
    };
    let base = hash(|_| {});
    fn start(p: &mut [AdventurePack]) -> StartParamsDef {
        pack(p, "t").params.as_mut().unwrap().start.take().unwrap()
    }
    fn set(p: &mut [AdventurePack], def: Option<StartParamsDef>) {
        pack(p, "t").params.as_mut().unwrap().start = def;
    }
    let edits: [fn(&mut Vec<AdventurePack>); 16] = [
        |p| set(p, None),
        |p| {
            let def = start(p);
            set(
                p,
                Some(StartParamsDef {
                    gold: key("t:wood"),
                    ..def
                }),
            );
        },
        |p| {
            let def = start(p);
            set(
                p,
                Some(StartParamsDef {
                    gold_unit: 50,
                    ..def
                }),
            );
        },
        |p| {
            let def = start(p);
            set(
                p,
                Some(StartParamsDef {
                    gold_range: [5, 9],
                    ..def
                }),
            );
        },
        |p| {
            let def = start(p);
            set(
                p,
                Some(StartParamsDef {
                    artifact: ArtifactClass::Minor,
                    ..def
                }),
            );
        },
        |p| {
            let def = start(p);
            set(
                p,
                Some(StartParamsDef {
                    handicaps: [85, 71],
                    ..def
                }),
            );
        },
        |p| pack(p, "u").bonus_resources.clear(),
        |p| pack(p, "t").bonus_resources[0].range = [5, 11],
        |p| {
            pack(p, "t").bonus_resources[0]
                .resources
                .pop()
                .map_or((), drop)
        },
        |p| pack(p, "t").starting_resources[1].computer_gold = [3, 2],
        |p| pack(p, "t").starting_resources[1].computer_quarter.clear(),
        |p| pack(p, "t").starting_resources[1].computer_sevenths = 2,
        // E31 T5h (ADV-MOV-014): an entry's value, and the list's length.
        |p| pack(p, "t").starting_resources[1].computer_movement[2] = 124,
        |p| {
            (pack(p, "t").starting_resources[1].computer_movement)
                .pop()
                .map_or((), drop)
        },
        // E31 T7d (CPU-SIM-014): a class's aggression, and an entry's class.
        |p| pack(p, "t").class_aggression[0].hundredths = 81,
        |p| pack(p, "t").class_aggression[0].class = key("t:knight"),
    ];
    for (index, edit) in edits.into_iter().enumerate() {
        assert_ne!(hash(edit), base, "edit {index}");
    }
}

// covers: GAM-BON-002, GAM-BON-004, GAM-HCP-001
#[test]
fn the_start_parameters_are_checked() {
    let invalid = |f: fn(&mut StartParamsDef)| {
        start_err(|p| {
            f(pack(p, "t")
                .params
                .as_mut()
                .unwrap()
                .start
                .as_mut()
                .unwrap())
        })
    };
    for (edit, reason) in [
        (
            (|d: &mut StartParamsDef| d.gold_unit = 0) as fn(&mut StartParamsDef),
            "start.gold_unit is 0",
        ),
        (
            |d| d.gold_range = [6, 5],
            "start.gold_range's lower bound is above its upper",
        ),
        (
            |d| d.gold_unit = MAX_GAIN,
            "start.gold_unit times the upper bound is above 2^31 - 1",
        ),
        (
            |d| d.artifact = ArtifactClass::Special,
            "start.artifact is the special class",
        ),
        (
            |d| d.handicaps = [0, 70],
            "a start.handicaps share is not 1 to 100",
        ),
        (
            |d| d.handicaps = [85, 101],
            "a start.handicaps share is not 1 to 100",
        ),
    ] {
        assert_eq!(invalid(edit), AdventureCompileError::InvalidParams(reason));
    }
    assert_eq!(
        invalid(|d| d.gold = key("t:ore")),
        AdventureCompileError::UnknownResource("t:ore".into())
    );
    // The bounds' edges compile: a range of one value, the unit times the upper at the bound,
    // a share of 100.
    let mut packs = start_packs();
    let def = pack(&mut packs, "t")
        .params
        .as_mut()
        .unwrap()
        .start
        .as_mut()
        .unwrap();
    *def = StartParamsDef {
        gold_unit: MAX_GAIN,
        gold_range: [1, 1],
        handicaps: [100, 1],
        ..start_def()
    };
    assert!(start_compile(&packs).is_ok());
}

// covers: GAM-BON-003
#[test]
fn a_bonus_resource_entry_is_checked() {
    let entry_error =
        |f: fn(&mut BonusResourceDef)| match start_err(|p| f(&mut pack(p, "t").bonus_resources[0]))
        {
            AdventureCompileError::BonusResource { faction, reason } => (faction, reason),
            other => panic!("{other:?}"),
        };
    let castle = String::from("t:castle");
    assert_eq!(
        entry_error(|e| e.resources.push(key("t:wood"))),
        (castle.clone(), "a resource is named twice")
    );
    assert_eq!(
        entry_error(|e| e.resources.clear()),
        (castle.clone(), "it names no resource")
    );
    for range in [[0, 5], [6, 5], [1, MAX_GAIN + 1]] {
        let packs = {
            let mut packs = start_packs();
            pack(&mut packs, "t").bonus_resources[0].range = range;
            packs
        };
        assert_eq!(
            start_compile(&packs).unwrap_err(),
            AdventureCompileError::BonusResource {
                faction: castle.clone(),
                reason: "its range is not 1 <= lower <= upper <= 2^31 - 1",
            }
        );
    }
    assert_eq!(
        start_err(|p| {
            let again = pack(p, "t").bonus_resources[0].clone();
            pack(p, "t").bonus_resources.push(again);
        }),
        AdventureCompileError::BonusResource {
            faction: castle,
            reason: "it has a second entry",
        }
    );
    assert_eq!(
        start_err(|p| pack(p, "t").bonus_resources[0].faction = key("t:keep")),
        AdventureCompileError::UnknownFaction("t:keep".into())
    );
    assert_eq!(
        start_err(|p| pack(p, "t").bonus_resources[0].faction = key("u:fen")),
        AdventureCompileError::ReferenceOutsideDependencies {
            key: "u:fen".into(),
            pack: "t".into(),
        }
    );
    assert_eq!(
        start_err(|p| pack(p, "t").bonus_resources[0].resources[0] = key("t:ore")),
        AdventureCompileError::UnknownResource("t:ore".into())
    );
    assert_eq!(
        AdventureCompileError::BonusResource {
            faction: "t:castle".into(),
            reason: "why",
        }
        .to_string(),
        "bonus resource of `t:castle`: why"
    );
}

// covers: GAM-RES-002, ADV-MOV-014
#[test]
fn a_rows_computer_factors_are_checked() {
    let row = |f: fn(&mut StartingResourcesDef)| {
        start_err(|p| f(&mut pack(p, "t").starting_resources[1]))
    };
    let invalid = |reason| AdventureCompileError::InvalidDifficulty { row: 1, reason };
    assert_eq!(
        row(|r| r.computer_gold = [1, 0]),
        invalid("computer_gold's denominator is 0")
    );
    assert_eq!(
        row(|r| r.computer_sevenths = MAX_SEVENTHS + 1),
        invalid("computer_sevenths is above 7")
    );
    assert_eq!(
        row(|r| r.computer_quarter.push(key("t:wood"))),
        invalid("computer_quarter names a resource twice")
    );
    assert_eq!(
        row(|r| r.computer_quarter.push(key("t:ore"))),
        AdventureCompileError::UnknownResource("t:ore".into())
    );
    // E31 T5h (ADV-MOV-014): an entry per kind up to the human's, no more.
    assert_eq!(
        row(|r| r.computer_movement.push(0)),
        invalid("computer_movement has an entry past the human's kind")
    );
    // A zero factor, the most sevenths and the largest bonus compile.
    let mut packs = start_packs();
    let r = &mut pack(&mut packs, "t").starting_resources[1];
    r.computer_gold = [0, 1];
    r.computer_sevenths = MAX_SEVENTHS;
    r.computer_movement = vec![u16::MAX; 4];
    let part = start_compile(&packs).unwrap();
    assert_eq!(part.starting_resources()[1].computer_movement(3), 65_535);
}

// covers: CPU-SIM-014
#[test]
fn the_hero_classes_aggression_compiles_and_is_checked() {
    let part = start_compile(&start_packs()).unwrap();
    let of = |class| part.class_aggression(HeroClassId::from_raw(class));
    // By class whatever the packs' order; a class no pack names has none.
    assert_eq!(
        [0, 1, 2, 3].map(of),
        [None, Some(80), Some(110), None],
        "t:knight, t:cleric, u:witch, no class"
    );
    let entry = |k: &str, hundredths| {
        let mut packs = start_packs();
        pack(&mut packs, "t")
            .class_aggression
            .push(aggression(k, hundredths));
        start_compile(&packs).map(|_| ())
    };
    let invalid = |class: &str, reason| {
        Err(AdventureCompileError::ClassAggression {
            class: class.into(),
            reason,
        })
    };
    assert_eq!(entry("t:knight", 1), Ok(()));
    assert_eq!(entry("t:knight", MAX_AGGRESSION), Ok(()));
    for hundredths in [0, MAX_AGGRESSION + 1] {
        assert_eq!(
            entry("t:knight", hundredths),
            invalid("t:knight", "it is not 1 to 1000 hundredths")
        );
    }
    assert_eq!(
        entry("t:cleric", 80),
        invalid("t:cleric", "it has a second entry")
    );
    assert_eq!(
        entry("t:druid", 80),
        invalid("t:druid", "no such hero class")
    );
    assert_eq!(
        entry("u:witch", 80),
        Err(AdventureCompileError::ReferenceOutsideDependencies {
            key: "u:witch".into(),
            pack: "t".into(),
        })
    );
    assert_eq!(
        AdventureCompileError::ClassAggression {
            class: "t:knight".into(),
            reason: "why",
        }
        .to_string(),
        "aggression of `t:knight`: why"
    );
}
