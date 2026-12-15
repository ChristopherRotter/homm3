//! Tests of the adventure spells' data (E08 T142a; increment 15's design note §3, ADV-SPL-001):
//! the bindings of core spells to the ten behaviours (Town Portal's bound but not built, E09
//! T77b; the four information spells' since E12 T28a), their checks, `[params.spells]`, the
//! Visions creatures (E12 T28a) and the part's hash.

use h3_content::{SpellCategory, SpellDef, SpellSchoolDef};

use super::*;

/// [`super::core`]'s packs with an air school and three spells in `t`: two of the adventure
/// category, `t:wings` and `t:wade`, and a combat one, `t:bolt`; `u` adds `u:mist`, an adventure
/// spell.
fn spell_core() -> Ruleset {
    let spell = |k: &str, category| SpellDef {
        key: key(k),
        name: "Spell".into(),
        category,
        level: 1,
        schools: vec![key("t:air")],
        cost: [5, 4, 4, 4],
        power: 0,
        effect: [0; 4],
        granted_by_name_only: false,
    };
    let t = ContentPack {
        terrains: vec![terrain("t:grass"), terrain("t:sea"), terrain("t:rock")],
        resources: vec![resource("t:wood"), resource("t:gold")],
        creatures: vec![
            creature("t:imp", 1, false),
            creature("t:gog", 2, false),
            creature("t:cart", 1, true),
        ],
        spell_schools: vec![SpellSchoolDef {
            key: key("t:air"),
            name: "Air".into(),
            protection_rank: 0,
        }],
        spells: vec![
            spell("t:wings", SpellCategory::Adventure),
            spell("t:wade", SpellCategory::Adventure),
            spell("t:bolt", SpellCategory::Combat),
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
        creatures: vec![creature("u:wisp", 1, false)],
        spells: vec![spell("u:mist", SpellCategory::Adventure)],
        ..ContentPack::new(manifest("u", &["t"]))
    };
    let v = ContentPack::new(manifest("v", &[]));
    Ruleset::compile(&[t, u, v], "t:faithful").unwrap()
}

fn bind(spell: &str, effect: AdventureSpell) -> AdventureSpellDef {
    AdventureSpellDef {
        spell: key(spell),
        effect,
    }
}

const SPELLS: SpellParams = SpellParams {
    door_points: [300, 300, 300, 200],
    portal_points: [300, 300, 300, 200],
    target_range: [9, 8],
    boats_most: NonZeroU16::new(64).unwrap(),
    visions_min_radius: 3,
};

/// [`packs`] with `bindings` in `pack` and `params` as the spells' parameters.
fn with(
    id: &str,
    bindings: Vec<AdventureSpellDef>,
    params: Option<SpellParams>,
) -> Result<AdventureRuleset, AdventureCompileError> {
    let packs = edit(|p| {
        pack(p, id).spells = bindings;
        pack(p, "t").params.as_mut().unwrap().spells = params;
    });
    AdventureRuleset::compile(&spell_core(), &packs)
}

// covers: ADV-SPL-001
#[test]
fn compiles_the_spells_bindings_and_their_parameters() {
    let core = spell_core();
    let id = |k: &str| core.spell_by_key(k).unwrap();
    let part = with(
        "u",
        vec![
            bind("u:mist", AdventureSpell::DimensionDoor),
            bind("t:wings", AdventureSpell::Fly),
        ],
        Some(SPELLS),
    )
    .unwrap();
    // In spell order, whatever the packs' order.
    assert_eq!(
        part.spells(),
        [
            (id("t:wings"), AdventureSpell::Fly),
            (id("u:mist"), AdventureSpell::DimensionDoor),
        ]
    );
    assert_eq!(
        part.adventure_spell(id("t:wings")),
        Some(AdventureSpell::Fly)
    );
    assert_eq!(part.adventure_spell(id("t:wade")), None);
    assert_eq!(part.adventure_spell(id("t:bolt")), None);
    assert_eq!(part.params().spells(), Some(&SPELLS));
    // Fly and Water Walk need no parameters.
    let plain = with("t", vec![bind("t:wings", AdventureSpell::Fly)], None).unwrap();
    assert_eq!(plain.params().spells(), None);
    // The part's hash sees the bindings and the parameters.
    let hashes = [
        with("t", vec![], None),
        with("t", vec![], Some(SPELLS)),
        with("t", vec![bind("t:wings", AdventureSpell::Fly)], None),
        with("t", vec![bind("t:wings", AdventureSpell::WaterWalk)], None),
        with("t", vec![bind("t:wade", AdventureSpell::Fly)], None),
        with(
            "t",
            vec![],
            Some(SpellParams {
                door_points: [300, 300, 300, 100],
                portal_points: [300, 300, 300, 200],
                ..SPELLS
            }),
        ),
        with(
            "t",
            vec![],
            Some(SpellParams {
                portal_points: [300, 300, 300, 100],
                ..SPELLS
            }),
        ),
        with(
            "t",
            vec![],
            Some(SpellParams {
                target_range: [9, 9],
                ..SPELLS
            }),
        ),
        with(
            "t",
            vec![bind("t:wings", AdventureSpell::TownPortal)],
            Some(SPELLS),
        ),
        with(
            "t",
            vec![],
            Some(SpellParams {
                boats_most: NonZeroU16::new(63).unwrap(),
                ..SPELLS
            }),
        ),
    ]
    .map(|part| part.unwrap().content_hash());
    let distinct: BTreeSet<u64> = hashes.iter().copied().collect();
    assert_eq!(distinct.len(), hashes.len());
}

// covers: ADV-SPL-001
#[test]
fn each_binding_names_an_adventure_spell_of_the_closure_once() {
    let invalid = |key: &str, reason| AdventureCompileError::InvalidSpell {
        key: key.into(),
        reason,
    };
    let fly = || bind("t:wings", AdventureSpell::Fly);
    assert_eq!(
        with("t", vec![bind("t:ghost", AdventureSpell::Fly)], None),
        Err(AdventureCompileError::UnknownSpell("t:ghost".into()))
    );
    assert_eq!(
        with("t", vec![bind("u:mist", AdventureSpell::Fly)], None),
        Err(AdventureCompileError::ReferenceOutsideDependencies {
            key: "u:mist".into(),
            pack: "t".into(),
        })
    );
    assert_eq!(
        with("t", vec![bind("t:bolt", AdventureSpell::Fly)], None),
        Err(invalid("t:bolt", "not of the adventure category"))
    );
    assert_eq!(
        with(
            "t",
            vec![fly(), bind("t:wings", AdventureSpell::WaterWalk)],
            None
        ),
        Err(invalid("t:wings", "bound twice"))
    );
    assert_eq!(
        with("t", vec![fly(), bind("t:wade", AdventureSpell::Fly)], None),
        Err(invalid("t:wade", "its effect is bound to another spell"))
    );
    // A behaviour that reads the parameters needs them; a window of 0 is refused.
    for effect in [
        AdventureSpell::SummonBoat,
        AdventureSpell::ScuttleBoat,
        AdventureSpell::DimensionDoor,
        AdventureSpell::TownPortal,
        AdventureSpell::Visions,
    ] {
        assert_eq!(
            with("t", vec![bind("t:wade", effect)], None),
            Err(AdventureCompileError::InvalidParams(
                "a bound Summon Boat, Scuttle Boat, Dimension Door, Town Portal or Visions needs \
                 [params.spells]"
            ))
        );
    }
    for target_range in [[0, 8], [9, 0]] {
        assert_eq!(
            with(
                "t",
                vec![],
                Some(SpellParams {
                    target_range,
                    ..SPELLS
                })
            ),
            Err(AdventureCompileError::InvalidParams(
                "a spells target_range entry is 0"
            ))
        );
    }
    assert_eq!(
        AdventureCompileError::UnknownSpell("t:ghost".into()).to_string(),
        "unknown spell `t:ghost`"
    );
    assert_eq!(
        invalid("t:bolt", "bound twice").to_string(),
        "adventure spell `t:bolt`: bound twice"
    );
}

// covers: ADV-SPL-001
#[test]
fn the_ten_behaviours_have_their_keys_and_targets() {
    let keys = AdventureSpell::ALL.map(AdventureSpell::key);
    assert_eq!(
        keys,
        [
            "summon_boat",
            "scuttle_boat",
            "fly",
            "water_walk",
            "dimension_door",
            "town_portal",
            "visions",
            "view_earth",
            "disguise",
            "view_air"
        ]
    );
    for spell in AdventureSpell::ALL {
        assert_eq!(AdventureSpell::from_key(spell.key()), Some(spell));
    }
    // Every target but Town Portal's is the same at every mastery (Town Portal's: below).
    for spell in AdventureSpell::ALL
        .iter()
        .filter(|&&s| s != AdventureSpell::TownPortal)
    {
        for mastery in 0..=3 {
            assert_eq!(spell.targets_at(mastery), spell.targets());
        }
        assert_ne!(spell.targets(), spell.untargeted());
    }
    assert_eq!(AdventureSpell::from_key("view_water"), None);
    let targets = AdventureSpell::ALL.map(AdventureSpell::targets);
    assert_eq!(
        targets,
        [
            false, true, false, false, true, true, false, false, false, false
        ]
    );
    // The codes are the places in the original's order (E09 T78b: Town Portal's the sixth), the
    // four information spells' appended (E12 T28a, increment 3's design note §42).
    let codes = AdventureSpell::ALL.map(AdventureSpell::code);
    assert_eq!(codes, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]);
    // The four are bound (E12 T28a); Visions and Disguise cast since E12 T28b, View Earth and
    // View Air not until their views land (ADV-STUB-19).
    let cast = AdventureSpell::ALL.map(AdventureSpell::cast_on_map);
    assert_eq!(
        cast,
        [true, true, true, true, true, true, true, false, true, false]
    );
}

/// [`packs`] with Visions bound to `t:wings` (none: no binding), `creatures` in the packs'
/// `[adventure_visions]` (`t`'s, then `u`'s) and `radius` as Visions' least radius.
fn visions(
    bound: bool,
    creatures: [&[&str]; 2],
    radius: u8,
) -> Result<AdventureRuleset, AdventureCompileError> {
    let packs = edit(|p| {
        if bound {
            pack(p, "t").spells = vec![bind("t:wings", AdventureSpell::Visions)];
        }
        for (id, keys) in ["t", "u"].into_iter().zip(creatures) {
            pack(p, id).visions = keys.iter().map(|k| key(k)).collect();
        }
        pack(p, "t").params.as_mut().unwrap().spells = Some(SpellParams {
            visions_min_radius: radius,
            ..SPELLS
        });
    });
    AdventureRuleset::compile(&spell_core(), &packs)
}

// covers: ADV-SPL-001
#[test]
fn the_information_spells_are_bound_with_the_visions_creatures() {
    // E12 T28a (increment 3's design note §42, §43): the four bound, none a source of the
    // targets' query, View Air none of the listing either while its cast is refused
    // (ADV-STUB-19); since E12 T28b Visions and Disguise the listing's (in spell order); Visions'
    // least radius and the Visions creatures in handle order, each named once, a Visions binding
    // needed.
    let core = spell_core();
    let id = |k: &str| core.spell_by_key(k).unwrap();
    let part = with(
        "u",
        vec![
            bind("t:wings", AdventureSpell::Visions),
            bind("t:wade", AdventureSpell::Disguise),
            bind("u:mist", AdventureSpell::ViewAir),
        ],
        Some(SPELLS),
    )
    .unwrap();
    assert_eq!(
        part.adventure_spell(id("u:mist")),
        Some(AdventureSpell::ViewAir)
    );
    let mut listed = [id("t:wings"), id("t:wade")];
    listed.sort_unstable();
    assert_eq!(part.cast_sources().spells(), listed);
    assert!(part.target_sources().spells().is_empty());
    // View Earth, Disguise and View Air read no parameters.
    for effect in [
        AdventureSpell::ViewEarth,
        AdventureSpell::Disguise,
        AdventureSpell::ViewAir,
    ] {
        assert!(with("t", vec![bind("t:wade", effect)], None).is_ok());
    }
    let creature = |k: &str| core.creature_by_key(k).unwrap();
    let part = visions(true, [&["t:gog", "t:imp"], &["u:wisp"]], 3).unwrap();
    assert_eq!(
        part.visions_creatures(),
        [creature("t:imp"), creature("t:gog"), creature("u:wisp")]
    );
    assert_eq!(
        part.params().spells().map(|p| p.visions_min_radius),
        Some(3)
    );
    assert!(
        visions(false, [&[], &[]], 3)
            .unwrap()
            .visions_creatures()
            .is_empty()
    );
    // The refusals.
    let twice = Err(AdventureCompileError::InvalidParams(
        "a Visions creature is named twice",
    ));
    assert_eq!(visions(true, [&["t:imp", "t:imp"], &[]], 3), twice);
    assert_eq!(visions(true, [&["t:imp"], &["t:imp"]], 3), twice);
    assert_eq!(
        visions(false, [&["t:imp"], &[]], 3),
        Err(AdventureCompileError::VisionsUnbound)
    );
    assert_eq!(
        visions(true, [&["t:ghost"], &[]], 3),
        Err(AdventureCompileError::UnknownCreature("t:ghost".into()))
    );
    assert_eq!(
        visions(true, [&["u:wisp"], &[]], 3),
        Err(AdventureCompileError::ReferenceOutsideDependencies {
            key: "u:wisp".into(),
            pack: "t".into(),
        })
    );
    assert_eq!(
        AdventureCompileError::VisionsUnbound.to_string(),
        "[adventure_visions] names creatures but no spell is bound to Visions"
    );
    // The part's hash sees the four's codes, the radius and the creatures.
    let hashes = [
        visions(true, [&[], &[]], 3),
        visions(true, [&[], &[]], 4),
        visions(true, [&["t:imp"], &[]], 3),
        visions(true, [&["t:gog"], &[]], 3),
        visions(true, [&["t:imp", "t:gog"], &[]], 3),
        with("t", vec![bind("t:wings", AdventureSpell::ViewEarth)], None),
        with("t", vec![bind("t:wings", AdventureSpell::Disguise)], None),
        with("t", vec![bind("t:wings", AdventureSpell::ViewAir)], None),
    ]
    .map(|part| part.unwrap().content_hash());
    let distinct: BTreeSet<u64> = hashes.iter().copied().collect();
    assert_eq!(distinct.len(), hashes.len());
}

// covers: ADV-SPL-001, TWN-HBL-002, TWN-TPT-002
#[test]
fn town_portal_is_castable_with_a_target_from_advanced() {
    // E09 T77b, T78 (the town epic's design note §142, §144): the sixth behaviour, code 5, its key
    // and its parameters; without a target below Advanced, with its town's entrance from
    // Advanced; the env's sixth code since E09 T78b.
    let portal = AdventureSpell::TownPortal;
    assert_eq!(AdventureSpell::from_key("town_portal"), Some(portal));
    assert_eq!((portal.key(), portal.code()), ("town_portal", 5));
    assert!(portal.targets() && portal.untargeted());
    assert_eq!(PORTAL_CHOSEN_FROM, 2);
    assert_eq!(
        [0, 1, 2, 3].map(|m| portal.targets_at(m)),
        [false, false, true, true]
    );
    assert_eq!(AdventureSpell::ALL[5], portal);
    let core = spell_core();
    let id = |k: &str| core.spell_by_key(k).unwrap();
    let part = with(
        "t",
        vec![bind("t:wings", AdventureSpell::Fly), bind("t:wade", portal)],
        Some(SPELLS),
    )
    .unwrap();
    assert_eq!(part.adventure_spell(id("t:wade")), Some(portal));
    assert_eq!(
        part.adventure_spell(id("t:wings")),
        Some(AdventureSpell::Fly)
    );
    assert_eq!(part.adventure_spell(id("t:bolt")), None);
    assert_eq!(
        part.params().spells().map(|p| p.portal_points),
        Some([300, 300, 300, 200])
    );
    // Its spell is a source of both: the listing's casts below Advanced, the targets' query from
    // Advanced.
    let mut listed = vec![id("t:wings"), id("t:wade")];
    listed.sort_unstable();
    assert_eq!(part.cast_sources().spells(), listed);
    assert_eq!(part.target_sources().spells(), [id("t:wade")]);
}
