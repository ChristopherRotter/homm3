//! Game options: the declarations' checks, the registry, the setup's checks, the text form and
//! the hash section (E18 T4), on synthetic packs `base`, `ext-a` (on `base`) and `ext-b`
//! (independent).

extern crate std;

use std::string::ToString;
use std::vec;
use std::vec::Vec;

use super::*;
use crate::pack::ProfileDef;
use crate::ruleset::Ruleset;
use crate::ruleset::tests::{key, manifest};
use crate::setup::RulesetSetup;

fn bool_opt(name: &str, default: bool) -> OptionDecl {
    OptionDecl {
        name: name.into(),
        kind: OptionKind::Bool,
        default: OptionValue::Bool(default),
        requires: vec![],
    }
}

fn choice_opt(name: &str, choices: &[&str], default: &str) -> OptionDecl {
    OptionDecl {
        name: name.into(),
        kind: OptionKind::Choice(choices.iter().map(|c| (*c).into()).collect()),
        default: OptionValue::Choice(default.into()),
        requires: vec![],
    }
}

fn int_opt(name: &str, min: i32, max: i32, default: i64) -> OptionDecl {
    OptionDecl {
        name: name.into(),
        kind: OptionKind::Int { min, max },
        default: OptionValue::Int(default),
        requires: vec![],
    }
}

fn requires(mut decl: OptionDecl, option: &str, is: OptionValue) -> OptionDecl {
    decl.requires.push(OptionRequirement {
        option: option.into(),
        is,
    });
    decl
}

fn pack(id: &str, depends: &[&str], options: Vec<OptionDecl>) -> ContentPack {
    ContentPack {
        options,
        ..ContentPack::new(manifest(id, depends))
    }
}

/// `base` with the profile and three options, one of each kind.
fn base() -> ContentPack {
    let mut p = pack(
        "base",
        &[],
        vec![
            bool_opt("commanders", false),
            choice_opt("growth", &["none", "weekly", "daily"], "weekly"),
            int_opt("bank_guard", 50, 200, 100),
        ],
    );
    p.profiles.push(ProfileDef {
        key: key("base:p"),
        quirks: vec![],
    });
    p
}

/// `ext-a` on `base`: one option requiring `base`'s commanders, one requiring a later option of
/// its own pack.
fn ext_a() -> ContentPack {
    pack(
        "ext-a",
        &["base"],
        vec![
            requires(
                bool_opt("stack_experience", false),
                "option.base.commanders",
                OptionValue::Bool(true),
            ),
            requires(
                int_opt("pace", 1, 3, 1),
                "option.ext-a.mode",
                OptionValue::Choice("fast".into()),
            ),
            choice_opt("mode", &["slow", "fast"], "slow"),
        ],
    )
}

fn ext_b() -> ContentPack {
    pack("ext-b", &[], vec![bool_opt("x", true)])
}

fn compile(packs: &[ContentPack]) -> Result<Ruleset, CompileError> {
    Ruleset::compile(packs, "base:p")
}

fn registry(packs: &[ContentPack]) -> Result<OptionRegistry, CompileError> {
    let refs: Vec<&ContentPack> = packs.iter().collect();
    let closures: Vec<BTreeSet<String>> = packs
        .iter()
        .map(|p| {
            let mut c: BTreeSet<String> = p.manifest.depends.iter().cloned().collect();
            c.insert(p.manifest.id.clone());
            c
        })
        .collect();
    OptionRegistry::compile(&refs, &closures)
}

#[test]
fn the_registry_is_in_load_order_with_dense_handles_at_the_defaults() {
    let r = compile(&[ext_a(), ext_b(), base()]).unwrap();
    let keys: Vec<&str> = r.options().iter().map(|o| o.key.as_str()).collect();
    assert_eq!(
        keys,
        [
            "option.base.commanders",
            "option.base.growth",
            "option.base.bank_guard",
            "option.ext-a.stack_experience",
            "option.ext-a.pace",
            "option.ext-a.mode",
            "option.ext-b.x",
        ]
    );
    for (i, k) in keys.iter().enumerate() {
        assert_eq!(r.option(k).unwrap().index(), i);
    }
    let value = |k: &str| r.option_value(r.option(k).unwrap()).unwrap();
    assert_eq!(value("option.base.commanders"), 0);
    assert_eq!(value("option.base.growth"), 1);
    assert_eq!(value("option.base.bank_guard"), 100);
    assert_eq!(value("option.ext-b.x"), 1);
    let stack = &r.options()[3];
    assert_eq!(
        stack.requires,
        [(r.option("option.base.commanders").unwrap(), 1)]
    );
    // A requirement on a later option of the same pack resolves.
    let pace = &r.options()[4];
    assert_eq!(pace.requires, [(r.option("option.ext-a.mode").unwrap(), 1)]);
    assert_eq!(pace.kind, OptionKind::Int { min: 1, max: 3 });
    assert!(r.options_differing().is_empty());
    // A pack not enabled: the rule's absence; a handle of another ruleset reads nothing.
    let only_base = compile(&[base()]).unwrap();
    assert_eq!(only_base.option("option.ext-b.x"), None);
    assert_eq!(
        only_base.option_value(r.option("option.ext-b.x").unwrap()),
        None
    );
}

#[test]
fn declarations_are_checked_at_compile() {
    let fails = |decls: Vec<OptionDecl>| registry(&[pack("base", &[], decls)]).unwrap_err();
    let invalid = |reason| CompileError::InvalidOption {
        key: "option.base.o".into(),
        reason,
    };
    let cases = [
        (
            bool_opt("Bad.name", false),
            CompileError::InvalidOption {
                key: "option.base.Bad.name".into(),
                reason: "the name is not a valid key part",
            },
        ),
        (
            choice_opt("o", &[], "a"),
            invalid("the choice list is empty"),
        ),
        (
            choice_opt("o", &["a", "B"], "a"),
            invalid("a choice is not a valid key part"),
        ),
        (
            choice_opt("o", &["a", "b", "a"], "a"),
            invalid("a choice is listed twice"),
        ),
        (int_opt("o", 5, 4, 5), invalid("min is above max")),
        (
            OptionDecl {
                default: OptionValue::Int(1),
                ..bool_opt("o", false)
            },
            CompileError::OptionDefaultMisfit {
                key: "option.base.o".into(),
                reason: "of the wrong kind",
            },
        ),
        (
            int_opt("o", 1, 3, 4),
            CompileError::OptionDefaultMisfit {
                key: "option.base.o".into(),
                reason: "out of range",
            },
        ),
        (
            choice_opt("o", &["a"], "b"),
            CompileError::OptionDefaultMisfit {
                key: "option.base.o".into(),
                reason: "not among the choices",
            },
        ),
    ];
    for (decl, err) in cases {
        assert_eq!(fails(vec![decl]), err);
    }
    // A value beyond `i32` is out of range too.
    assert_eq!(
        fails(vec![int_opt("o", i32::MIN, i32::MAX, i64::MAX)]),
        CompileError::OptionDefaultMisfit {
            key: "option.base.o".into(),
            reason: "out of range",
        }
    );
    assert_eq!(
        fails(vec![bool_opt("o", false), int_opt("o", 0, 1, 0)]),
        CompileError::DuplicateKey("option.base.o".into())
    );
    let many: Vec<OptionDecl> = (0..=usize::from(u16::MAX) + 1)
        .map(|i| bool_opt(&std::format!("o{i}"), false))
        .collect();
    assert_eq!(fails(many), CompileError::TooManyEntries("option"));
}

#[test]
fn requirements_are_checked_at_compile() {
    let with = |option: &str, is: OptionValue| {
        let mut a = ext_a();
        a.options = vec![requires(bool_opt("o", false), option, is)];
        a
    };
    // Unknown: no enabled pack declares it (or its pack is not enabled).
    for missing in ["option.base.nope", "option.ext-c.x", "nonsense"] {
        assert_eq!(
            registry(&[base(), with(missing, OptionValue::Bool(true))]).unwrap_err(),
            CompileError::UnknownReference {
                kind: "option",
                key: missing.into(),
            }
        );
    }
    // Outside the closure: `ext-b` is enabled but `ext-a` does not depend on it.
    assert_eq!(
        registry(&[
            base(),
            ext_b(),
            with("option.ext-b.x", OptionValue::Bool(true))
        ])
        .unwrap_err(),
        CompileError::ReferenceOutsideDependencies {
            key: "option.ext-b.x".into(),
            pack: "ext-a".into(),
        }
    );
    let misfit = |option: &str, is: OptionValue, reason| {
        assert_eq!(
            registry(&[base(), with(option, is)]).unwrap_err(),
            CompileError::OptionRequirementMisfit {
                key: "option.ext-a.o".into(),
                requires: option.into(),
                reason,
            }
        );
    };
    misfit(
        "option.base.commanders",
        OptionValue::Int(1),
        "of the wrong kind",
    );
    misfit(
        "option.base.bank_guard",
        OptionValue::Int(201),
        "out of range",
    );
    misfit(
        "option.base.growth",
        OptionValue::Choice("hourly".into()),
        "not among the choices",
    );
    // Through the ruleset's compile, which gives the real closures.
    assert!(matches!(
        compile(&[
            base(),
            ext_b(),
            with("option.ext-b.x", OptionValue::Bool(true))
        ]),
        Err(CompileError::ReferenceOutsideDependencies { .. })
    ));
}

fn chosen(pairs: &[(&str, OptionValue)]) -> Vec<(String, OptionValue)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).into(), v.clone()))
        .collect()
}

#[test]
fn the_setup_checks_the_choices_and_gives_the_dense_values() {
    let packs = [base(), ext_a()];
    let reg = registry(&packs).unwrap();
    let enabled: Vec<(String, String)> =
        vec![("base".into(), "1".into()), ("ext-a".into(), "1".into())];
    let choose = |pairs: &[(&str, OptionValue)]| reg.choose(&enabled, &chosen(pairs));
    assert_eq!(choose(&[]).unwrap(), reg.defaults());
    assert_eq!(
        choose(&[
            ("option.base.growth", OptionValue::Choice("daily".into())),
            ("option.base.bank_guard", OptionValue::Int(150)),
            ("option.base.commanders", OptionValue::Bool(true)),
            ("option.ext-a.stack_experience", OptionValue::Bool(true)),
            ("option.ext-a.mode", OptionValue::Choice("fast".into())),
            ("option.ext-a.pace", OptionValue::Int(3)),
        ])
        .unwrap(),
        [1, 2, 150, 1, 3, 1]
    );
    let err = |pairs: &[(&str, OptionValue)]| choose(pairs).unwrap_err();
    for unknown in ["option.base.nope", "nonsense", "option.base"] {
        assert_eq!(
            err(&[(unknown, OptionValue::Bool(true))]),
            CompileError::UnknownOption(unknown.into())
        );
    }
    assert_eq!(
        err(&[("option.ext-b.x", OptionValue::Bool(true))]),
        CompileError::OptionPackNotEnabled("option.ext-b.x".into())
    );
    assert_eq!(
        err(&[
            ("option.base.commanders", OptionValue::Bool(true)),
            ("option.base.commanders", OptionValue::Bool(true)),
        ]),
        CompileError::DuplicateOption("option.base.commanders".into())
    );
    let misfit = |key: &str, value: OptionValue, reason| {
        assert_eq!(
            err(&[(key, value)]),
            CompileError::OptionValueMisfit {
                key: key.into(),
                reason,
            }
        );
    };
    misfit(
        "option.base.commanders",
        OptionValue::Choice("on".into()),
        "of the wrong kind",
    );
    misfit(
        "option.base.bank_guard",
        OptionValue::Int(49),
        "out of range",
    );
    misfit(
        "option.base.bank_guard",
        OptionValue::Int(i64::MIN),
        "out of range",
    );
    misfit(
        "option.base.growth",
        OptionValue::Choice("hourly".into()),
        "not among the choices",
    );
    // A dependency: set away from its default, the option needs its requirement, chosen or by
    // default.
    let broken = CompileError::BrokenOptionRequirement {
        key: "option.ext-a.stack_experience".into(),
        requires: "option.base.commanders".into(),
    };
    assert_eq!(
        err(&[("option.ext-a.stack_experience", OptionValue::Bool(true))]),
        broken
    );
    assert_eq!(
        err(&[
            ("option.base.commanders", OptionValue::Bool(false)),
            ("option.ext-a.stack_experience", OptionValue::Bool(true)),
        ]),
        broken
    );
    // At its default the requirement does not matter, also when chosen explicitly.
    assert!(choose(&[("option.ext-a.stack_experience", OptionValue::Bool(false))]).is_ok());
    assert_eq!(
        err(&[("option.ext-a.pace", OptionValue::Int(2))]),
        CompileError::BrokenOptionRequirement {
            key: "option.ext-a.pace".into(),
            requires: "option.ext-a.mode".into(),
        }
    );
}

#[test]
fn the_differing_options_are_in_key_order() {
    let reg = registry(&[base()]).unwrap();
    let enabled: [(String, String); 1] = [("base".into(), "1".into())];
    let values = reg
        .choose(
            &enabled,
            &chosen(&[
                ("option.base.growth", OptionValue::Choice("daily".into())),
                ("option.base.bank_guard", OptionValue::Int(150)),
                // Chosen at its default: not recorded.
                ("option.base.commanders", OptionValue::Bool(false)),
            ]),
        )
        .unwrap();
    assert_eq!(
        reg.differing(&values),
        [
            ("option.base.bank_guard".to_string(), OptionValue::Int(150)),
            (
                "option.base.growth".to_string(),
                OptionValue::Choice("daily".into())
            ),
        ]
    );
    assert!(reg.differing(&reg.defaults()).is_empty());
}

#[test]
fn dense_values_read_back_typed() {
    let r = compile(&[base()]).unwrap();
    let (commanders, growth, guard) = (&r.options()[0], &r.options()[1], &r.options()[2]);
    assert_eq!(commanders.value(0), Some(OptionValue::Bool(false)));
    assert_eq!(commanders.value(1), Some(OptionValue::Bool(true)));
    assert_eq!(commanders.value(2), None);
    assert_eq!(growth.value(2), Some(OptionValue::Choice("daily".into())));
    assert_eq!(growth.value(3), None);
    assert_eq!(growth.value(-1), None);
    assert_eq!(guard.value(200), Some(OptionValue::Int(200)));
    assert_eq!(guard.value(201), None);
    assert_eq!(OptionValue::Bool(true).to_string(), "true");
    assert_eq!(OptionValue::Bool(false).to_string(), "false");
    assert_eq!(OptionValue::Choice("daily".into()).to_string(), "daily");
    assert_eq!(OptionValue::Int(-12).to_string(), "-12");
}

#[test]
fn the_setup_chooses_the_game_options() {
    let packs = [ext_a(), base()];
    let setup = |pairs: &[(&str, OptionValue)]| {
        RulesetSetup::new("base:p").with_options(pairs.iter().map(|(k, v)| (*k, v.clone())))
    };
    let plain = Ruleset::compile(&packs, "base:p").unwrap();
    assert_eq!(Ruleset::compile_setup(&packs, &setup(&[])).unwrap(), plain);
    let chosen = setup(&[
        ("option.ext-a.stack_experience", OptionValue::Bool(true)),
        ("option.base.commanders", OptionValue::Bool(true)),
        ("option.base.bank_guard", OptionValue::Int(100)),
    ]);
    assert_eq!(chosen.options().len(), 3);
    let r = Ruleset::compile_setup(&packs, &chosen).unwrap();
    assert_eq!(
        r.option_value(r.option("option.ext-a.stack_experience").unwrap()),
        Some(1)
    );
    assert_eq!(
        r.options_differing(),
        [
            (
                "option.base.commanders".to_string(),
                OptionValue::Bool(true)
            ),
            (
                "option.ext-a.stack_experience".to_string(),
                OptionValue::Bool(true)
            ),
        ]
    );
    // The game's values are in the hash: a setup giving the differing options back rebuilds it.
    assert_ne!(r.content_hash(), plain.content_hash());
    let again = Ruleset::compile_setup(
        &packs,
        &RulesetSetup::new("base:p").with_options(r.options_differing()),
    )
    .unwrap();
    assert_eq!(again.content_hash(), r.content_hash());
    // A later call replaces the options; the setup's checks are the compile's errors.
    assert_eq!(
        Ruleset::compile_setup(
            &packs,
            &chosen.with_options([("option.ext-a.stack_experience", OptionValue::Bool(true))])
        )
        .unwrap_err(),
        CompileError::BrokenOptionRequirement {
            key: "option.ext-a.stack_experience".into(),
            requires: "option.base.commanders".into(),
        }
    );
    assert_eq!(
        Ruleset::compile_setup(
            &packs,
            &setup(&[("option.ext-b.x", OptionValue::Bool(false))])
        )
        .unwrap_err(),
        CompileError::OptionPackNotEnabled("option.ext-b.x".into())
    );
}

fn section(reg: &OptionRegistry, values: &[i32]) -> u64 {
    let mut h = StateHasher::new();
    reg.hash_section(values, &mut h);
    h.finish()
}

#[test]
fn the_hash_section_is_written_only_with_options_and_follows_them() {
    // Without options nothing is written: a ruleset without them keeps its hash (the golden
    // value of `ruleset::tests::hash_is_stable_and_sensitive` pins it).
    assert_eq!(
        section(&OptionRegistry::default(), &[]),
        StateHasher::new().finish()
    );
    let plain = {
        let mut p = base();
        p.options.clear();
        compile(&[p]).unwrap()
    };
    let with = compile(&[base()]).unwrap();
    assert_ne!(plain.content_hash(), with.content_hash());
    assert_eq!(
        with.content_hash(),
        compile(&[base()]).unwrap().content_hash()
    );
    // Every part of a declaration and the game's value count.
    let reg = registry(&[base(), ext_a()]).unwrap();
    let defaults = reg.defaults();
    let base_hash = section(&reg, &defaults);
    let mut other = defaults.clone();
    other[2] = 150;
    assert_ne!(section(&reg, &other), base_hash);
    let variants: [fn(&mut [ContentPack]); 8] = [
        |p| p[0].options[2].name = "guard".into(),
        |p| p[0].options[2] = bool_opt("bank_guard", false),
        |p| {
            p[0].options[1] = choice_opt("growth", &["none", "weekly", "hourly"], "weekly");
        },
        |p| p[0].options[1].default = OptionValue::Choice("none".into()),
        |p| p[0].options[2] = int_opt("bank_guard", 50, 201, 100),
        |p| p[0].options[2] = int_opt("bank_guard", 49, 200, 100),
        |p| p[1].options[0].requires.clear(),
        |p| p[1].options[0].requires[0].is = OptionValue::Bool(false),
    ];
    for change in variants {
        let mut packs = vec![base(), ext_a()];
        change(&mut packs);
        let changed = registry(&packs).unwrap();
        assert_ne!(section(&changed, &changed.defaults()), base_hash);
    }
}

#[test]
fn errors_display() {
    let cases = [
        (
            CompileError::InvalidOption {
                key: "option.a.o".into(),
                reason: "bad",
            },
            "option `option.a.o`: bad",
        ),
        (
            CompileError::OptionDefaultMisfit {
                key: "option.a.o".into(),
                reason: "out of range",
            },
            "option `option.a.o`: the default is out of range",
        ),
        (
            CompileError::OptionRequirementMisfit {
                key: "option.a.o".into(),
                requires: "option.a.p".into(),
                reason: "of the wrong kind",
            },
            "option `option.a.o` requires a value of `option.a.p` that is of the wrong kind",
        ),
        (
            CompileError::UnknownOption("option.a.o".into()),
            "unknown option `option.a.o`",
        ),
        (
            CompileError::OptionPackNotEnabled("option.a.o".into()),
            "option `option.a.o` belongs to a pack that is not enabled",
        ),
        (
            CompileError::OptionValueMisfit {
                key: "option.a.o".into(),
                reason: "not among the choices",
            },
            "option `option.a.o`: the chosen value is not among the choices",
        ),
        (
            CompileError::DuplicateOption("option.a.o".into()),
            "option `option.a.o` is chosen twice",
        ),
        (
            CompileError::BrokenOptionRequirement {
                key: "option.a.o".into(),
                requires: "option.a.p".into(),
            },
            "option `option.a.o` is set away from its default while its requirement on \
             `option.a.p` does not hold",
        ),
    ];
    for (err, text) in cases {
        assert_eq!(err.to_string(), text);
    }
}
