//! The switches (E18 T5, ADR-0031 point 4) on synthetic registries and packs: the edition packs
//! `base`, `ab` and `sod` (a chain of dependencies) providing variants without toggles, and the
//! independent packs `ext-a` and `ext-b` on `base` providing `hota` and `era` variants of one
//! switch, ranked by the setup.

extern crate std;

use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;

use super::{
    CORE_SWITCHES, SWITCH_CONTEXTS, SwitchEntry, SwitchId, SwitchRegistry, VariantEntry, VariantId,
};
use crate::error::CompileError;
use crate::options::{OptionDecl, OptionKind, OptionValue};
use crate::pack::{ContentPack, ProfileDef, SwitchDef};
use crate::quirks::{NO_LUCK_WITHOUT_HERO, SINGLE_PRECISION_RATES};
use crate::ruleset::Ruleset;
use crate::ruleset::tests::{key, manifest};
use crate::setup::RulesetSetup;

const RULE: SwitchId = SwitchId::at(1);
const LUCK: SwitchId = SwitchId::at(2);
const SOD: VariantId = VariantId::at(2);
const HOTA: VariantId = VariantId::at(1);
const ERA: VariantId = VariantId::at(2);

/// A battle registry: `battle.other` (never provided), `battle.rule` with the editions'
/// variants and `hota`, and `battle.luck_without_hero`, whose `hota` variant subsumes the quirk flag
/// (HotA's luck without a hero, Q-0003).
const BATTLE: SwitchRegistry = SwitchRegistry::new(
    "battle",
    &[
        SwitchEntry::new(
            "battle.other",
            &[
                VariantEntry::new("base", &[SINGLE_PRECISION_RATES]),
                VariantEntry::new("hota", &[]),
            ],
        ),
        SwitchEntry::new(
            "battle.rule",
            &[
                VariantEntry::new("base", &[]),
                VariantEntry::new("ab", &[]),
                VariantEntry::new("sod", &[]),
                VariantEntry::new("hota", &[]),
            ],
        ),
        SwitchEntry::new(
            "battle.luck_without_hero",
            &[
                VariantEntry::new("sod", &[]),
                VariantEntry::new("hota", &[NO_LUCK_WITHOUT_HERO]),
                VariantEntry::new("era", &[]),
            ],
        ),
    ],
);

fn row(switch: &str, variant: &str, toggle: Option<&str>) -> SwitchDef {
    SwitchDef {
        switch: switch.into(),
        variant: variant.into(),
        toggle: toggle.map(Into::into),
    }
}

/// A pack `id` on `depends` providing `rows`.
fn pack(id: &str, depends: &[&str], rows: Vec<SwitchDef>) -> ContentPack {
    ContentPack {
        switches: rows,
        ..ContentPack::new(manifest(id, depends))
    }
}

/// The pack `base` with the profiles `base:faithful` (no flag) and `base:luckless` (no luck
/// without a hero), providing `rows`.
fn base(rows: Vec<SwitchDef>) -> ContentPack {
    let mut base = pack("base", &[], rows);
    base.profiles = vec![
        ProfileDef {
            key: key("base:faithful"),
            quirks: vec![],
        },
        ProfileDef {
            key: key("base:luckless"),
            quirks: vec![("quirk.battle.no_luck_without_hero".into(), true)],
        },
    ];
    base
}

/// The edition packs: `base`, `ab` on it and `sod` on `ab`, each providing its variant of
/// `battle.rule` without a toggle.
fn editions() -> [ContentPack; 3] {
    [
        base(vec![row("battle.rule", "base", None)]),
        pack("ab", &["base"], vec![row("battle.rule", "ab", None)]),
        pack("sod", &["ab"], vec![row("battle.rule", "sod", None)]),
    ]
}

/// `base` and the independent `ext-a` and `ext-b` on it, providing `hota` and `era` variants of
/// `battle.luck_without_hero`.
fn extensions() -> [ContentPack; 3] {
    [
        base(vec![]),
        pack(
            "ext-a",
            &["base"],
            vec![row("battle.luck_without_hero", "hota", None)],
        ),
        pack(
            "ext-b",
            &["base"],
            vec![row("battle.luck_without_hero", "era", None)],
        ),
    ]
}

fn compile(packs: &[ContentPack]) -> Ruleset {
    Ruleset::compile(packs, "base:faithful").unwrap()
}

fn ranked(packs: &[ContentPack], profile: &str, ranking: &[&str]) -> Ruleset {
    let setup = RulesetSetup::new(profile).with_ranking(ranking.iter().copied());
    Ruleset::compile_setup(packs, &setup).unwrap()
}

fn rows(r: &Ruleset) -> Vec<(&str, &str)> {
    r.switches().rows().collect()
}

#[test]
fn the_registry_finds_switches_and_variants_by_name() {
    assert_eq!(BATTLE.context(), "battle");
    assert_eq!((BATTLE.len(), BATTLE.is_empty()), (3, false));
    assert_eq!(BATTLE.lookup("battle.luck_without_hero"), Some(LUCK));
    assert_eq!(BATTLE.lookup("battle.missing"), None);
    let luck = &BATTLE.switches()[2];
    assert_eq!(luck.key(), "battle.luck_without_hero");
    assert_eq!(
        luck.variants()
            .iter()
            .map(VariantEntry::name)
            .collect::<Vec<_>>(),
        ["sod", "hota", "era"]
    );
    assert_eq!(luck.variants()[1].subsumes(), &[NO_LUCK_WITHOUT_HERO]);
    assert_eq!(
        [
            luck.variant("sod"),
            luck.variant("era"),
            luck.variant("wog")
        ],
        [Some(VariantId::DEFAULT), Some(ERA), None]
    );
    assert_eq!(
        (LUCK.index(), ERA.index(), VariantId::default()),
        (2, 2, VariantId::at(0))
    );
    // The core's own registry: the context `content`, no switch yet; every known context.
    assert_eq!(CORE_SWITCHES.context(), "content");
    assert!(CORE_SWITCHES.is_empty());
    assert_eq!(
        SWITCH_CONTEXTS,
        ["content", "battle", "adventure", "town", "rmg"]
    );
}

#[test]
fn editions_follow_the_last_loaded_pack() {
    let [b, ab, sod] = editions();
    let cases: [(Vec<ContentPack>, &str, VariantId); 3] = [
        (vec![b.clone()], "base", VariantId::DEFAULT),
        (vec![ab.clone(), b.clone()], "ab", VariantId::at(1)),
        (vec![sod, b, ab], "sod", SOD),
    ];
    for (packs, variant, id) in cases {
        let r = compile(&packs);
        assert_eq!(rows(&r), [("battle.rule", variant)]);
        assert_eq!(r.switches().variant("battle.rule"), Some(variant));
        assert_eq!(r.switches().variant("battle.other"), None);
        let values = r.switches().for_registry(&BATTLE).unwrap();
        assert_eq!(values.variant(RULE), id);
        // The switches no pack provides keep their defaults.
        assert_eq!(values.variant(SwitchId::at(0)), VariantId::DEFAULT);
        assert_eq!(values.variant(LUCK), VariantId::DEFAULT);
        // An id outside the registry reads as the default.
        assert_eq!(values.variant(SwitchId::at(9)), VariantId::DEFAULT);
    }
}

#[test]
fn the_ranking_decides_between_independent_packs() {
    let packs = extensions();
    // Without a ranking the tie-break by id loads `ext-a` first, so `ext-b`'s `era` wins.
    for (ranking, variant, id) in [
        (&[][..], "era", ERA),
        (&["ext-a", "ext-b"][..], "era", ERA),
        (&["ext-b", "ext-a"][..], "hota", HOTA),
    ] {
        let r = ranked(&packs, "base:faithful", ranking);
        assert_eq!(rows(&r), [("battle.luck_without_hero", variant)]);
        assert_eq!(
            r.switches().for_registry(&BATTLE).unwrap().variant(LUCK),
            id
        );
    }
    // One extension alone decides by itself.
    let r = compile(&packs[..2]);
    assert_eq!(rows(&r), [("battle.luck_without_hero", "hota")]);
}

#[test]
fn a_subsumed_flag_reads_off_under_its_variant() {
    let packs = extensions();
    let read = |r: &Ruleset| {
        r.switches()
            .for_registry(&BATTLE)
            .unwrap()
            .effective_quirks(r.quirks())
    };
    // Under `hota` the flag reads off; the profile's bits stay as they are.
    let hota = ranked(&packs, "base:luckless", &["ext-b", "ext-a"]);
    assert!(hota.quirks().is_enabled(NO_LUCK_WITHOUT_HERO));
    assert!(!read(&hota).is_enabled(NO_LUCK_WITHOUT_HERO));
    // Under `era`, and with the switch at its default, it reads as the profile sets it.
    let era = ranked(&packs, "base:luckless", &["ext-a", "ext-b"]);
    assert!(read(&era).is_enabled(NO_LUCK_WITHOUT_HERO));
    let plain = Ruleset::compile(&packs[..1], "base:luckless").unwrap();
    assert!(plain.switches().is_empty());
    assert!(read(&plain).is_enabled(NO_LUCK_WITHOUT_HERO));
    // A default variant's subsumed flags read off too (`battle.other`'s `base`), whatever the
    // profile; a flag no variant subsumes is the profile's.
    let quirks = plain
        .quirks()
        .with(SINGLE_PRECISION_RATES, true)
        .with(NO_LUCK_WITHOUT_HERO, true);
    let values = plain.switches().for_registry(&BATTLE).unwrap();
    let effective = values.effective_quirks(quirks);
    assert!(!effective.is_enabled(SINGLE_PRECISION_RATES));
    assert!(effective.is_enabled(NO_LUCK_WITHOUT_HERO));
}

/// An option `name` of `kind` with `default` and no requirement.
fn option(name: &str, kind: OptionKind, default: OptionValue) -> OptionDecl {
    OptionDecl {
        name: name.into(),
        kind,
        default,
        requires: vec![],
    }
}

/// The edition packs with `ext-a` on `sod` providing `hota` of `battle.rule` behind its bool
/// option `option.ext-a.rule` (off by default), and `ext-b` on `base` providing `era` of
/// `battle.luck_without_hero` behind `option.ext-b.luck` (on by default).
fn toggled() -> Vec<ContentPack> {
    let mut ext_a = pack(
        "ext-a",
        &["sod"],
        vec![row("battle.rule", "hota", Some("option.ext-a.rule"))],
    );
    ext_a.options = vec![option("rule", OptionKind::Bool, OptionValue::Bool(false))];
    let mut ext_b = pack(
        "ext-b",
        &["base"],
        vec![row(
            "battle.luck_without_hero",
            "era",
            Some("option.ext-b.luck"),
        )],
    );
    ext_b.options = vec![option("luck", OptionKind::Bool, OptionValue::Bool(true))];
    let mut packs = Vec::from(editions());
    packs.extend([ext_a, ext_b]);
    packs
}

fn chosen(packs: &[ContentPack], options: &[(&str, bool)]) -> Ruleset {
    let setup = RulesetSetup::new("base:faithful").with_options(
        options
            .iter()
            .map(|&(key, on)| (key, OptionValue::Bool(on))),
    );
    Ruleset::compile_setup(packs, &setup).unwrap()
}

#[test]
fn a_toggle_off_leaves_the_switch_to_a_lower_pack_or_the_default() {
    let packs = toggled();
    // By the defaults: `ext-a`'s toggle is off, so `sod` (loaded before it) keeps `battle.rule`;
    // `ext-b`'s is on.
    let plain = compile(&packs);
    assert_eq!(
        rows(&plain),
        [("battle.luck_without_hero", "era"), ("battle.rule", "sod")]
    );
    // Turned on by the setup, `ext-a`'s variant wins; turning `ext-b`'s off leaves its switch
    // at its default: no row, the default's dense value, and an empty winner in the hash.
    let on = chosen(&packs, &[("option.ext-a.rule", true)]);
    assert_eq!(on.switches().variant("battle.rule"), Some("hota"));
    let off = chosen(&packs, &[("option.ext-b.luck", false)]);
    assert_eq!(rows(&off), [("battle.rule", "sod")]);
    assert_eq!(off.switches().variant("battle.luck_without_hero"), None);
    assert!(!off.switches().is_empty());
    let values = off.switches().for_registry(&BATTLE).unwrap();
    assert_eq!(
        (values.variant(LUCK), values.variant(RULE)),
        (VariantId::DEFAULT, SOD)
    );
    // Choosing the defaults is the plain game; each toggle moved moves the hash.
    let defaults = chosen(
        &packs,
        &[("option.ext-a.rule", false), ("option.ext-b.luck", true)],
    );
    assert_eq!(defaults.content_hash(), plain.content_hash());
    let hashes = [&plain, &on, &off].map(Ruleset::content_hash);
    assert!(hashes[0] != hashes[1] && hashes[0] != hashes[2] && hashes[1] != hashes[2]);
    // A variant behind a toggle that is off is still checked by its part.
    let mut typo = toggled();
    typo[3].switches[0].variant = "hotta".into();
    assert_eq!(
        compile(&typo).switches().for_registry(&BATTLE).unwrap_err(),
        CompileError::UnknownSwitchVariant {
            pack: "ext-a".into(),
            switch: "battle.rule".into(),
            variant: "hotta".into(),
        }
    );
}

#[test]
fn a_toggle_must_be_a_bool_option_of_the_pack_s_own() {
    let refused = |options: Vec<OptionDecl>, toggle: &str| {
        let mut ext = pack(
            "ext-a",
            &["base"],
            vec![row("battle.rule", "hota", Some(toggle))],
        );
        ext.options = options;
        let mut other = pack("ext-b", &["base"], vec![]);
        other.options = vec![option("luck", OptionKind::Bool, OptionValue::Bool(true))];
        Ruleset::compile(&[base(vec![]), ext, other], "base:faithful").unwrap_err()
    };
    let error = |toggle: &str| CompileError::ToggleNotBool {
        pack: "ext-a".into(),
        switch: "battle.rule".into(),
        toggle: toggle.into(),
    };
    let choice = OptionKind::Choice(vec!["a".into(), "b".into()]);
    assert_eq!(
        refused(
            vec![option("pick", choice, OptionValue::Choice("b".into()))],
            "option.ext-a.pick"
        ),
        error("option.ext-a.pick")
    );
    let int = OptionKind::Int { min: 0, max: 1 };
    assert_eq!(
        refused(
            vec![option("count", int, OptionValue::Int(1))],
            "option.ext-a.count"
        ),
        error("option.ext-a.count")
    );
    assert_eq!(
        refused(vec![], "option.ext-a.missing"),
        CompileError::UnknownReference {
            kind: "option",
            key: "option.ext-a.missing".into(),
        }
    );
    // Another enabled pack's bool option is no toggle of this pack's.
    assert_eq!(
        refused(vec![], "option.ext-b.luck"),
        CompileError::ToggleOutsidePack {
            pack: "ext-a".into(),
            switch: "battle.rule".into(),
            toggle: "option.ext-b.luck".into(),
        }
    );
}

#[test]
fn the_rows_are_checked_at_compile() {
    let refused =
        |rows: Vec<SwitchDef>| Ruleset::compile(&[base(rows)], "base:faithful").unwrap_err();
    let bad_key = |switch: &str| CompileError::InvalidSwitchKey {
        pack: "base".into(),
        switch: switch.into(),
    };
    for switch in [
        "luck",
        "game.luck",
        "battle.Luck",
        "battle.",
        "battle.a.b",
        ".luck",
    ] {
        assert_eq!(refused(vec![row(switch, "hota", None)]), bad_key(switch));
    }
    assert_eq!(
        refused(vec![
            row("battle.rule", "base", None),
            row("town.rule", "base", None),
            row("battle.rule", "sod", Some("option.base.x")),
        ]),
        CompileError::SwitchProvidedTwice {
            pack: "base".into(),
            switch: "battle.rule".into(),
        }
    );
    for toggle in [
        "option.ext-a.x",
        "option.base",
        "option.base.",
        "option.basex.y",
        "option.base.X",
        "base.x",
    ] {
        assert_eq!(
            refused(vec![row("battle.rule", "base", Some(toggle))]),
            CompileError::ToggleOutsidePack {
                pack: "base".into(),
                switch: "battle.rule".into(),
                toggle: toggle.into(),
            }
        );
    }
    // The core's own registry has no switch yet: a `content` switch is refused at compile.
    assert_eq!(
        Ruleset::compile(
            &[
                base(vec![]),
                pack("ab", &["base"], vec![row("content.rule", "ab", None)]),
                pack("sod", &["ab"], vec![row("content.rule", "sod", None)]),
            ],
            "base:faithful"
        )
        .unwrap_err(),
        CompileError::UnknownSwitch {
            pack: "ab".into(),
            switch: "content.rule".into(),
        }
    );
}

#[test]
fn a_part_refuses_unknown_switches_and_variants() {
    // Each provision is checked (not only the one that won), in load order; the rows of other
    // contexts are left to their parts.
    let r = compile(&[
        base(vec![
            row("battle.rule", "base", None),
            row("town.rule", "nonsense", None),
        ]),
        pack("ab", &["base"], vec![row("battle.rule", "abx", None)]),
        pack("sod", &["ab"], vec![row("battle.rule", "sod", None)]),
    ]);
    assert_eq!(
        rows(&r),
        [("battle.rule", "sod"), ("town.rule", "nonsense")]
    );
    assert_eq!(
        r.switches().for_registry(&BATTLE).unwrap_err(),
        CompileError::UnknownSwitchVariant {
            pack: "ab".into(),
            switch: "battle.rule".into(),
            variant: "abx".into(),
        }
    );
    // A registry built at run time (a context's is a constant).
    let variants = vec![VariantEntry::new("hota", &[])].leak();
    let town = SwitchRegistry::new(
        "town",
        vec![SwitchEntry::new("town.other", variants)].leak(),
    );
    assert_eq!(
        r.switches().for_registry(&town).unwrap_err(),
        CompileError::UnknownSwitch {
            pack: "base".into(),
            switch: "town.rule".into(),
        }
    );
    // A registry of a context no pack provides for maps every switch to its default.
    const RMG: SwitchRegistry = SwitchRegistry::new(
        "rmg",
        &[SwitchEntry::new(
            "rmg.rule",
            &[VariantEntry::new("ab", &[])],
        )],
    );
    let values = r.switches().for_registry(&RMG).unwrap();
    assert_eq!(values.variant(SwitchId::at(0)), VariantId::DEFAULT);
}

#[test]
fn the_hash_has_a_switch_section_only_with_switches() {
    // Without switches the hash is the one before switches existed (the golden value of
    // `ruleset::tests::hash_is_stable_and_sensitive` pins it); with them it moves.
    let plain = compile(&[base(vec![])]);
    let ruled = compile(&[base(vec![row("battle.rule", "base", None)])]);
    let other = compile(&[base(vec![row("battle.rule", "sod", None)])]);
    let again = compile(&[base(vec![row("battle.rule", "sod", None)])]);
    assert!(plain.switches().is_empty());
    assert!(!ruled.switches().is_empty());
    assert_ne!(plain.content_hash(), ruled.content_hash());
    assert_ne!(ruled.content_hash(), other.content_hash());
    assert_eq!(other.content_hash(), again.content_hash());
    assert_eq!(other, again);
    // The hash names the variant that won: the same rows in another order of the packs (by
    // the ranking) give another variant and another hash.
    let packs = extensions();
    let era = ranked(&packs, "base:faithful", &["ext-a", "ext-b"]);
    let hota = ranked(&packs, "base:faithful", &["ext-b", "ext-a"]);
    assert_ne!(era.content_hash(), hota.content_hash());
}

#[test]
fn the_switch_errors_say_what_is_wrong() {
    let s = |e: CompileError| e.to_string();
    let p = || String::from("p");
    let w = || String::from("battle.x");
    assert_eq!(
        s(CompileError::InvalidSwitchKey {
            pack: p(),
            switch: w()
        }),
        "pack `p` provides `battle.x`, which is no `<context>.<name>` switch key"
    );
    assert_eq!(
        s(CompileError::SwitchProvidedTwice {
            pack: p(),
            switch: w()
        }),
        "pack `p` provides switch `battle.x` twice"
    );
    assert_eq!(
        s(CompileError::ToggleOutsidePack {
            pack: p(),
            switch: w(),
            toggle: "option.q.y".into(),
        }),
        "pack `p` toggles switch `battle.x` with `option.q.y`, which is no option of its own"
    );
    assert_eq!(
        s(CompileError::UnknownSwitch {
            pack: p(),
            switch: w()
        }),
        "pack `p` provides unknown switch `battle.x`"
    );
    assert_eq!(
        s(CompileError::UnknownSwitchVariant {
            pack: p(),
            switch: w(),
            variant: "v".into(),
        }),
        "pack `p` provides unknown variant `v` of switch `battle.x`"
    );
    assert_eq!(
        s(CompileError::ToggleNotBool {
            pack: p(),
            switch: w(),
            toggle: "option.p.y".into(),
        }),
        "pack `p` toggles switch `battle.x` with `option.p.y`, which is no bool option"
    );
}
