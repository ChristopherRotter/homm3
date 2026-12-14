//! The information objects in the ruleset part (E12 T24a; E12's increment 3 design note §36): the
//! Eye of the Magi without a parameter, the Hut of the Magi and the Cover of Darkness with a
//! radius of at least 1, each entered and not visited from above; in the hash (part v34, tags 57
//! to 59). Since E12 T24b the Eye's visit is a message's effect (the Sign's) and the Hut's its
//! own; since E12 T25 the Cover's (its message, then the game's hide).

use super::*;

/// [`packs`] with `t`'s type `t:info` of `kind`, visited as `visit`, from above as `from_above`.
fn info_packs(kind: ObjectKindDef, visit: Visit, from_above: bool) -> Vec<AdventurePack> {
    edit(|p| {
        pack(p, "t")
            .object_types
            .push(object("t:info", visit, from_above, kind));
    })
}

/// The three kinds' definitions with the radii given.
fn kinds(radius: u8) -> [ObjectKindDef; 3] {
    [
        ObjectKindDef::EyeOfTheMagi,
        ObjectKindDef::HutOfTheMagi { radius },
        ObjectKindDef::CoverOfDarkness { radius },
    ]
}

// covers: ADV-INF-012
#[test]
fn the_information_objects_are_entered_not_from_above_with_their_effects() {
    let expected = [
        (ObjectKind::EyeOfTheMagi, Some(Effect::Message(false))),
        (
            ObjectKind::HutOfTheMagi { radius: 10 },
            Some(Effect::RevealEyes(10)),
        ),
        (
            ObjectKind::CoverOfDarkness { radius: 10 },
            Some(Effect::Hide(10)),
        ),
    ];
    for (def, (kind, effect)) in kinds(10).into_iter().zip(expected) {
        let part = compile(&info_packs(def.clone(), Visit::Enter, false)).unwrap();
        let ty = part
            .object_type(part.object_type_by_key("t:info").unwrap())
            .unwrap();
        assert_eq!(ty.kind, kind);
        assert_eq!(ty.kind.effect(), effect, "{kind:?}");
        assert!(!ty.kind.ownable() && !ty.kind.weekly());
        assert_eq!(ty.kind.timed_mark(), None);
        assert_eq!(ty.kind.battle_terrain(), None);
        let reason = "an information object is not entered or is visited from above";
        for (visit, from_above) in [
            (Visit::Neighbour, false),
            (Visit::Enter, true),
            (Visit::Neighbour, true),
        ] {
            assert_eq!(
                compile_err(&info_packs(def.clone(), visit, from_above)),
                AdventureCompileError::InvalidObjectType {
                    key: "t:info".into(),
                    reason,
                },
                "{kind:?} {visit:?} {from_above}"
            );
        }
    }
}

// covers: ADV-INF-012
#[test]
fn a_radius_of_0_is_refused() {
    for def in kinds(0).into_iter().skip(1) {
        assert_eq!(
            compile_err(&info_packs(def, Visit::Enter, false)),
            AdventureCompileError::InvalidObjectType {
                key: "t:info".into(),
                reason: "radius is 0",
            }
        );
    }
    // The largest radius is fine.
    for def in kinds(u8::MAX) {
        compile(&info_packs(def, Visit::Enter, false)).unwrap();
    }
}

// covers: ADV-INF-012
#[test]
fn the_information_objects_kinds_and_radii_are_in_the_hash() {
    let hash = |kind| {
        compile(&info_packs(kind, Visit::Enter, false))
            .unwrap()
            .content_hash()
    };
    let mut hashes = vec![
        hash(ObjectKindDef::Empty),
        compile(&packs()).unwrap().content_hash(),
    ];
    hashes.extend(kinds(10).into_iter().map(hash));
    hashes.extend(kinds(11).into_iter().skip(1).map(hash));
    for (i, a) in hashes.iter().enumerate() {
        for b in &hashes[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
