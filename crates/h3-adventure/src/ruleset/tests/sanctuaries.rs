//! The Sanctuary in the ruleset part (E12 T8a; E12's increment 1 design note §2): a kind without a
//! parameter, entered and not visited from above, whose visit is its own effect; in the hash (part
//! v30, tag 54).

use super::*;

/// [`packs`] with `t`'s type `t:sanctuary` of the Sanctuary's kind, visited as `visit`, from
/// above as `from_above`.
fn sanctuary_packs(visit: Visit, from_above: bool) -> Vec<AdventurePack> {
    edit(|p| {
        pack(p, "t").object_types.push(object(
            "t:sanctuary",
            visit,
            from_above,
            ObjectKindDef::Sanctuary,
        ));
    })
}

// covers: ADV-OBJ-010
#[test]
fn the_sanctuary_is_entered_not_from_above_and_visited_by_its_own_effect() {
    let part = compile(&sanctuary_packs(Visit::Enter, false)).unwrap();
    let ty = part
        .object_type(part.object_type_by_key("t:sanctuary").unwrap())
        .unwrap();
    assert_eq!(ty.kind, ObjectKind::Sanctuary);
    assert_eq!(ty.kind.effect(), Some(Effect::Sanctuary));
    assert!(!ty.kind.ownable() && !ty.kind.weekly());
    assert_eq!(ty.kind.timed_mark(), None);
    assert_eq!(ty.kind.battle_terrain(), None);
    let reason = "a sanctuary is not entered or is visited from above";
    for (visit, from_above) in [
        (Visit::Neighbour, false),
        (Visit::Enter, true),
        (Visit::Neighbour, true),
    ] {
        assert_eq!(
            compile_err(&sanctuary_packs(visit, from_above)),
            AdventureCompileError::InvalidObjectType {
                key: "t:sanctuary".into(),
                reason,
            },
            "{visit:?} {from_above}"
        );
    }
}

// covers: ADV-OBJ-010
#[test]
fn the_sanctuary_s_kind_is_in_the_hash() {
    let hash = |kind| {
        compile(&edit(|p| {
            pack(p, "t")
                .object_types
                .push(object("t:sanctuary", Visit::Enter, false, kind));
        }))
        .unwrap()
        .content_hash()
    };
    let (sanctuary, empty) = (hash(ObjectKindDef::Sanctuary), hash(ObjectKindDef::Empty));
    assert_ne!(sanctuary, empty);
    assert_ne!(sanctuary, compile(&packs()).unwrap().content_hash());
}
