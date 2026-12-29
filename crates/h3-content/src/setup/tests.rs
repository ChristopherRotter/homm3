//! The packs' ranking and the overrides of independent packs (E18 T3, ADR-0031 points 2 and 3):
//! the synthetic hero pack `t` as the base, and `ext-a` and `ext-b`, which both depend on it and
//! not on each other, overriding the same creature, hero, class and slot.

extern crate std;

use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use super::RulesetSetup;
use crate::artifacts::ArtifactClass;
use crate::effect::HeroEffect;
use crate::error::CompileError;
use crate::overlap::Overlap;
use crate::pack::{
    ArtifactDef, ArtifactOverride, ArtifactPatch, ArtifactSlotDef, ArtifactSlotOverride,
    ContentPack, CreatureOverride, CreaturePatch, HeroClassOverride, HeroClassPatch, HeroOverride,
    HeroPatch, ProfileDef, SpellOverride, SpellPatch,
};
use crate::quirks::QuirkRegistry;
use crate::ruleset::Ruleset;
use crate::ruleset::tests::{key, manifest, resource};

/// The data quirk `ext-b`'s hero override fixes.
const REGISTRY: QuirkRegistry = QuirkRegistry::new(&["quirk.content.x"]);

/// The synthetic base: the hero pack `t` with an artifact slot, and a profile `t:quirky` that
/// keeps the data quirk (so the override fixing it does not apply there).
fn base() -> ContentPack {
    let mut t = crate::heroes::tests::pack();
    t.artifact_slots.push(ArtifactSlotDef {
        key: key("t:misc"),
        name: "Misc".into(),
        count: 4,
        backpack: false,
    });
    t.profiles.push(ProfileDef {
        key: key("t:quirky"),
        quirks: vec![("quirk.content.x".into(), true)],
    });
    t
}

fn creature_override(patch: CreaturePatch) -> CreatureOverride {
    CreatureOverride {
        target: key("t:farmer"),
        fixes: None,
        patch,
    }
}

fn specialty(bp_per_level: u16) -> HeroPatch {
    HeroPatch {
        specialty: Some(vec![HeroEffect::SkillSpecialty {
            skill: key("t:archery"),
            bp_per_level,
        }]),
        ..HeroPatch::default()
    }
}

fn intervals(target: &str, offer_intervals: [u8; 2]) -> HeroClassOverride {
    HeroClassOverride {
        target: key(target),
        fixes: None,
        patch: HeroClassPatch {
            offer_intervals: Some(offer_intervals),
            ..HeroClassPatch::default()
        },
    }
}

/// `ext-a`: the farmer's level (twice), cost, growth and flags; Orrin's specialty, the knight's
/// intervals and the slot's name.
fn ext_a() -> ContentPack {
    ContentPack {
        resources: vec![resource("ext-a:gem")],
        creature_overrides: vec![
            creature_override(CreaturePatch {
                level: Some(2),
                cost: Some(vec![(key("ext-a:gem"), 1)]),
                growth: Some(7),
                ..CreaturePatch::default()
            }),
            creature_override(CreaturePatch {
                level: Some(4),
                flags: Some(vec!["undead".into()]),
                ..CreaturePatch::default()
            }),
        ],
        hero_overrides: vec![HeroOverride {
            target: key("t:orrin"),
            fixes: None,
            patch: specialty(600),
        }],
        hero_class_overrides: vec![intervals("t:knight", [3, 3])],
        artifact_slot_overrides: vec![ArtifactSlotOverride {
            target: key("t:misc"),
            name: Some("Pocket".into()),
            count: None,
        }],
        ..ContentPack::new(manifest("ext-a", &["t"]))
    }
}

/// `ext-b`: the farmer's level and cost (overlapping `ext-a`), name and AI value (disjoint);
/// Orrin's specialty (gated by the data quirk), the knight's intervals and the slot's name and
/// count.
fn ext_b() -> ContentPack {
    ContentPack {
        resources: vec![resource("ext-b:ore")],
        creature_overrides: vec![creature_override(CreaturePatch {
            level: Some(3),
            cost: Some(vec![(key("ext-b:ore"), 2)]),
            name: Some("Bee".into()),
            ai_value: Some(99),
            ..CreaturePatch::default()
        })],
        hero_overrides: vec![HeroOverride {
            target: key("t:orrin"),
            fixes: Some("quirk.content.x".into()),
            patch: specialty(700),
        }],
        hero_class_overrides: vec![intervals("t:knight", [5, 5])],
        artifact_slot_overrides: vec![ArtifactSlotOverride {
            target: key("t:misc"),
            name: Some("Pouch".into()),
            count: Some(5),
        }],
        ..ContentPack::new(manifest("ext-b", &["t"]))
    }
}

fn packs() -> [ContentPack; 3] {
    [ext_b(), base(), ext_a()]
}

fn compile(setup: &RulesetSetup) -> Result<Ruleset, CompileError> {
    Ruleset::compile_setup_with(&packs(), setup, &REGISTRY)
}

fn ranked(ids: &[&str]) -> Ruleset {
    compile(&RulesetSetup::new("t:faithful").with_ranking(ids.iter().copied())).unwrap()
}

fn load_order(r: &Ruleset) -> Vec<&str> {
    r.packs().iter().map(|(id, _)| id.as_str()).collect()
}

#[test]
fn the_setup_is_built_by_its_builder() {
    let setup = RulesetSetup::new("t:faithful");
    assert_eq!(setup.profile(), "t:faithful");
    assert!(setup.ranking().is_empty());
    let setup = setup
        .with_ranking(["ext-b", "ext-a"])
        .with_ranking(vec![String::from("ext-a")]);
    assert_eq!(setup.ranking(), ["ext-a"]);
    assert_eq!(setup.profile(), "t:faithful");
}

#[test]
fn the_empty_ranking_is_the_compile() {
    let plain = Ruleset::compile_with(&packs(), "t:faithful", &REGISTRY).unwrap();
    let setup = compile(&RulesetSetup::new("t:faithful")).unwrap();
    assert_eq!(load_order(&plain), ["t", "ext-a", "ext-b"]);
    assert_eq!(setup, plain);
    assert_eq!(setup.content_hash(), plain.content_hash());
    // The engine's registry: `compile_setup` is `compile`.
    let light = [ContentPack::new(manifest("ext-a", &["t"])), light_base()];
    assert_eq!(
        Ruleset::compile_setup(&light, &RulesetSetup::new("t:faithful")),
        Ruleset::compile(&light, "t:faithful")
    );
}

#[test]
fn the_ranking_decides_between_independent_packs_field_by_field() {
    let by_id = ranked(&[]);
    let ab = ranked(&["ext-a", "ext-b"]);
    let ba = ranked(&["ext-b", "ext-a"]);
    assert_eq!(load_order(&ab), ["t", "ext-a", "ext-b"]);
    assert_eq!(load_order(&ba), ["t", "ext-b", "ext-a"]);
    // Ranking what the tie-break picks changes nothing; the other order changes the hash.
    assert_eq!(ab, by_id);
    assert_ne!(ba.content_hash(), ab.content_hash());

    let farmer = |r: &Ruleset| {
        r.creature_info(r.creature_by_key("t:farmer").unwrap())
            .cloned()
    };
    let (a_last, b_last) = (farmer(&ba).unwrap(), farmer(&ab).unwrap());
    // A field both set takes the later pack's value; a list field is one field.
    assert_eq!((b_last.level, a_last.level), (3, 4));
    let resource = |r: &Ruleset, k: &str| {
        r.resources()
            .iter()
            .position(|info| info.key.as_str() == k)
            .unwrap()
    };
    assert_eq!(b_last.cost.len(), 1);
    assert_eq!(b_last.cost[0].0.index(), resource(&ab, "ext-b:ore"));
    assert_eq!(a_last.cost.len(), 1);
    assert_eq!(a_last.cost[0].0.index(), resource(&ba, "ext-a:gem"));
    // A field one pack sets keeps its value in either order.
    for info in [&a_last, &b_last] {
        assert_eq!((info.growth, info.ai_value), (7, 99));
        assert_eq!(info.name, "Bee");
        assert!(info.flags.contains(crate::flags::CreatureFlag::Undead));
    }

    let bp = |r: &Ruleset| match r.hero_types()[0].specialty.as_slice() {
        [HeroEffect::SkillSpecialty { bp_per_level, .. }] => *bp_per_level,
        _ => 0,
    };
    assert_eq!((bp(&ab), bp(&ba)), (700, 600));
    let knight = |r: &Ruleset| r.hero_classes()[0].offer_intervals;
    assert_eq!((knight(&ab), knight(&ba)), ([5, 5], [3, 3]));
    let slot = |r: &Ruleset| {
        let s = r
            .artifact_slot(r.artifact_slot_by_key("t:misc").unwrap())
            .unwrap();
        (s.name.clone(), s.count)
    };
    assert_eq!(slot(&ab), ("Pouch".to_string(), 5));
    assert_eq!(slot(&ba), ("Pocket".to_string(), 5));
}

#[test]
fn a_ranking_of_the_whole_load_order_reproduces_it() {
    for ids in [
        vec![],
        vec!["ext-b"],
        vec!["ext-b", "ext-a"],
        vec!["t", "ext-b"],
    ] {
        let r = ranked(&ids);
        let again = ranked(&load_order(&r));
        assert_eq!(load_order(&again), load_order(&r));
        assert_eq!(again.content_hash(), r.content_hash());
    }
    // A pack ranked alone orders nothing: the unranked ones keep the tie-break by id.
    assert_eq!(load_order(&ranked(&["ext-b"])), ["t", "ext-a", "ext-b"]);
    assert_eq!(
        load_order(&ranked(&["ext-b", "ext-a"])),
        ["t", "ext-b", "ext-a"]
    );
}

#[test]
fn bad_rankings_are_setup_errors() {
    let err = |ids: &[&str]| {
        compile(&RulesetSetup::new("t:faithful").with_ranking(ids.iter().copied())).unwrap_err()
    };
    let contradicts = |pack: &str, depends: &str| CompileError::RankingContradictsDependencies {
        pack: pack.into(),
        depends: depends.into(),
    };
    assert_eq!(
        err(&["ext-c"]),
        CompileError::UnknownRankedPack("ext-c".into())
    );
    assert_eq!(err(&["Bad"]), CompileError::UnknownRankedPack("Bad".into()));
    assert_eq!(
        err(&["ext-a", "ext-b", "ext-a"]),
        CompileError::PackRankedTwice("ext-a".into())
    );
    // The first problem in the ranking's order is the one reported.
    assert_eq!(
        err(&["ext-a", "ext-a", "nope"]),
        CompileError::PackRankedTwice("ext-a".into())
    );
    assert_eq!(err(&["ext-a", "t"]), contradicts("ext-a", "t"));
    assert_eq!(err(&["ext-b", "ext-a", "t"]), contradicts("ext-b", "t"));

    // A dependency through another pack: `ext-c` needs `ext-a`, which needs `t`.
    let c = ContentPack::new(manifest("ext-c", &["ext-a"]));
    let with_c = [light_base(), ContentPack::new(manifest("ext-a", &["t"])), c];
    let setup = |ids: &[&str]| RulesetSetup::new("t:faithful").with_ranking(ids.iter().copied());
    assert_eq!(
        Ruleset::compile_setup(&with_c, &setup(&["ext-c", "t"])).unwrap_err(),
        contradicts("ext-c", "t")
    );

    // A dependency cycle stays a cycle, whatever the ranking.
    let cycle = [
        light_base(),
        ContentPack::new(manifest("p", &["q"])),
        ContentPack::new(manifest("q", &["p"])),
    ];
    for ids in [&[][..], &["q", "p"], &["t", "p"]] {
        assert_eq!(
            Ruleset::compile_setup(&cycle, &setup(ids)).unwrap_err(),
            CompileError::DependencyCycle("p".into())
        );
    }
}

#[test]
fn the_ranking_errors_say_what_is_wrong() {
    let cases = [
        (
            CompileError::UnknownRankedPack("x".into()),
            "the ranking names `x`, which is not enabled",
        ),
        (
            CompileError::PackRankedTwice("x".into()),
            "the ranking names `x` twice",
        ),
        (
            CompileError::RankingContradictsDependencies {
                pack: "a".into(),
                depends: "b".into(),
            },
            "the ranking puts `a` before `b`, which `a` depends on",
        ),
    ];
    for (err, text) in cases {
        assert_eq!(err.to_string(), text);
    }
}

#[test]
fn the_overlaps_list_the_fields_two_packs_set() {
    let row = |k: &str, field: &'static str, kind: &'static str, packs: &[&str]| Overlap {
        key: key(k),
        field,
        kind,
        packs: packs.iter().map(|p| String::from(*p)).collect(),
    };
    // `ext-a` sets the farmer's level twice: listed once. The disjoint fields are not listed.
    let ab = [
        row("t:farmer", "cost", "creature", &["ext-a", "ext-b"]),
        row("t:farmer", "level", "creature", &["ext-a", "ext-b"]),
        row(
            "t:knight",
            "offer_intervals",
            "hero class",
            &["ext-a", "ext-b"],
        ),
        row("t:misc", "name", "artifact slot", &["ext-a", "ext-b"]),
        row("t:orrin", "specialty", "hero type", &["ext-a", "ext-b"]),
    ];
    assert_eq!(ranked(&[]).overlaps(), ab);
    // The packs in load order.
    let ba = ab.clone().map(|mut o| {
        o.packs.reverse();
        o
    });
    assert_eq!(ranked(&["ext-b", "ext-a"]).overlaps(), ba);
    // An override that does not apply in the profile sets nothing.
    let quirky = compile(&RulesetSetup::new("t:quirky")).unwrap();
    assert_eq!(quirky.overlaps(), &ab[..4]);
    // One pack alone overlaps nothing, also where it sets a field twice.
    let alone = Ruleset::compile_with(&[base(), ext_a()], "t:faithful", &REGISTRY).unwrap();
    assert!(alone.overlaps().is_empty());
}

/// E34 M2 T2d2: the fields an extension sets of heroes, classes, spells and artifacts overlap by
/// their names, too.
#[test]
fn the_overlaps_list_the_extensions_other_fields() {
    let mut t = base();
    t.artifacts.push(ArtifactDef {
        key: key("t:charm"),
        name: "Charm".into(),
        class: ArtifactClass::Treasure,
        cost: vec![],
        slot: None,
        war_machine: None,
        needs_skill: None,
        effects: vec![],
        parts: vec![],
        grail: false,
    });
    let spell = t.spells[0].key.clone();
    let ext = |id: &str| ContentPack {
        hero_overrides: vec![HeroOverride {
            target: key("t:orrin"),
            fixes: None,
            patch: HeroPatch {
                name: Some("O".into()),
                army: Some(vec![]),
                ..HeroPatch::default()
            },
        }],
        hero_class_overrides: vec![HeroClassOverride {
            target: key("t:knight"),
            fixes: None,
            patch: HeroClassPatch {
                skill_weights: Some(vec![]),
                ..HeroClassPatch::default()
            },
        }],
        spell_overrides: vec![SpellOverride {
            target: spell.clone(),
            patch: SpellPatch {
                cost: Some([1; 4]),
                power: Some(1),
                effect: Some([1; 4]),
            },
        }],
        artifact_overrides: vec![ArtifactOverride {
            target: key("t:charm"),
            patch: ArtifactPatch {
                name: Some("C".into()),
                cost: Some(vec![]),
                effects: Some(vec![]),
            },
        }],
        ..ContentPack::new(manifest(id, &["t"]))
    };
    let packs = [t, ext("ext-a"), ext("ext-b")];
    let r = Ruleset::compile_with(&packs, "t:faithful", &REGISTRY).unwrap();
    let fields: Vec<(&str, &str)> = r.overlaps().iter().map(|o| (o.kind, o.field)).collect();
    let mut expected = vec![
        ("artifact", "cost"),
        ("artifact", "effects"),
        ("artifact", "name"),
        ("hero class", "skill_weights"),
        ("hero type", "army"),
        ("hero type", "name"),
        ("spell", "cost"),
        ("spell", "effect"),
        ("spell", "power"),
    ];
    let mut listed = fields.clone();
    listed.sort_unstable();
    expected.sort_unstable();
    assert_eq!(listed, expected);
}

/// A pack `t` with a profile and nothing else.
fn light_base() -> ContentPack {
    ContentPack {
        profiles: vec![ProfileDef {
            key: key("t:faithful"),
            quirks: vec![],
        }],
        ..ContentPack::new(manifest("t", &[]))
    }
}

/// Every sequence of distinct ids (the empty one included).
fn sequences<'a>(ids: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut out = vec![vec![]];
    for (i, id) in ids.iter().enumerate() {
        let mut rest = ids.to_vec();
        rest.remove(i);
        for mut tail in sequences(&rest) {
            tail.insert(0, *id);
            out.push(tail);
        }
    }
    out
}

/// Every ranking of five packs (326 of them): the load order respects every dependency and every
/// ranked pair, and reproduces itself as a ranking; a ranking is refused exactly when it puts a
/// pack before one in its closure, naming the first such pair.
#[test]
fn every_ranking_respects_the_dependencies_or_is_refused() {
    let graph: [(&str, &[&str]); 5] = [
        ("t", &[]),
        ("ext-a", &["t"]),
        ("ext-b", &["t"]),
        ("ext-c", &["ext-a"]),
        ("free", &[]),
    ];
    let packs: Vec<ContentPack> = graph
        .iter()
        .map(|(id, deps)| ContentPack {
            profiles: light_base()
                .profiles
                .into_iter()
                .filter(|_| *id == "t")
                .collect(),
            ..ContentPack::new(manifest(id, deps))
        })
        .collect();
    let closure = |id: &str| -> &[&str] {
        match id {
            "ext-a" => &["ext-a", "t"],
            "ext-b" => &["ext-b", "t"],
            "ext-c" => &["ext-c", "ext-a", "t"],
            "t" => &["t"],
            _ => &["free"],
        }
    };
    let ids: Vec<&str> = graph.iter().map(|(id, _)| *id).collect();
    let all = sequences(&ids);
    assert_eq!(all.len(), 326);
    let mut refused = 0;
    for ranking in all {
        let setup = RulesetSetup::new("t:faithful").with_ranking(ranking.iter().copied());
        let first_contradiction = ranking.iter().enumerate().find_map(|(i, pack)| {
            ranking[i + 1..]
                .iter()
                .find(|later| closure(pack).contains(*later))
                .map(|later| (pack.to_string(), later.to_string()))
        });
        match (Ruleset::compile_setup(&packs, &setup), first_contradiction) {
            (Ok(r), None) => {
                let order = load_order(&r);
                let at = |id: &str| order.iter().position(|o| *o == id).unwrap();
                for (id, deps) in graph {
                    assert!(
                        deps.iter().all(|d| at(d) < at(id)),
                        "{ranking:?}: {order:?}"
                    );
                }
                for pair in ranking.windows(2) {
                    assert!(at(pair[0]) < at(pair[1]), "{ranking:?}: {order:?}");
                }
                let again = Ruleset::compile_setup(
                    &packs,
                    &RulesetSetup::new("t:faithful").with_ranking(order.iter().copied()),
                )
                .unwrap();
                assert_eq!(again, r);
            }
            (Err(err), Some((pack, depends))) => {
                assert_eq!(
                    err,
                    CompileError::RankingContradictsDependencies { pack, depends }
                );
                refused += 1;
            }
            (result, expected) => panic!("{ranking:?}: {result:?}, expected {expected:?}"),
        }
    }
    assert!(refused > 0);
}
