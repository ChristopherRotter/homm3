//! The quests' kinds in the ruleset part (E12 T14a; E12's increment 2 design note §18): the Seer's
//! Hut, entered and not visited from above, and the Quest Guard, visited from a neighbour and
//! from above, each a kind without a parameter whose visit is not built yet (E12 T15); in the
//! hash (part v32, tags 55 and 56).

use super::*;

/// [`packs`] with `t`'s type `t:quest` of `kind`, visited as `visit`, from above as `from_above`.
fn quest_packs(kind: ObjectKindDef, visit: Visit, from_above: bool) -> Vec<AdventurePack> {
    edit(|p| {
        pack(p, "t")
            .object_types
            .push(object("t:quest", visit, from_above, kind));
    })
}

// covers: ADV-QST-001
#[test]
fn the_seer_s_hut_is_entered_and_not_from_above_the_guard_a_neighbour_s_from_above() {
    for (def, kind, visit, from_above, reason) in [
        (
            ObjectKindDef::SeerHut,
            ObjectKind::SeerHut,
            Visit::Enter,
            false,
            "a seer's hut is not entered or is visited from above",
        ),
        (
            ObjectKindDef::QuestGuard,
            ObjectKind::QuestGuard,
            Visit::Neighbour,
            true,
            "a quest guard is not visited from a neighbour and from above",
        ),
    ] {
        let part = compile(&quest_packs(def.clone(), visit, from_above)).unwrap();
        let ty = part
            .object_type(part.object_type_by_key("t:quest").unwrap())
            .unwrap();
        assert_eq!(ty.kind, kind);
        // The Seer's Hut is visited since E12 T15a; the Quest Guard's visit comes with T15b, a
        // step toward one refused until then.
        let effect = matches!(kind, ObjectKind::SeerHut).then_some(Effect::Quest);
        assert_eq!(ty.kind.effect(), effect);
        assert!(!ty.kind.ownable() && !ty.kind.weekly());
        assert_eq!(ty.kind.timed_mark(), None);
        assert_eq!(ty.kind.battle_terrain(), None);
        for (other_visit, other_above) in [
            (Visit::Enter, false),
            (Visit::Enter, true),
            (Visit::Neighbour, false),
            (Visit::Neighbour, true),
        ] {
            if (other_visit, other_above) == (visit, from_above) {
                continue;
            }
            assert_eq!(
                compile_err(&quest_packs(def.clone(), other_visit, other_above)),
                AdventureCompileError::InvalidObjectType {
                    key: "t:quest".into(),
                    reason,
                },
                "{kind:?} {other_visit:?} {other_above}"
            );
        }
    }
}

// covers: ADV-QST-001
#[test]
fn the_quests_kinds_are_in_the_hash() {
    let hash = |kind, visit| {
        compile(&quest_packs(kind, visit, visit == Visit::Neighbour))
            .unwrap()
            .content_hash()
    };
    let hut = hash(ObjectKindDef::SeerHut, Visit::Enter);
    let guard = hash(ObjectKindDef::QuestGuard, Visit::Neighbour);
    let (sanctuary, prison) = (
        compile(&quest_packs(ObjectKindDef::Sanctuary, Visit::Enter, false))
            .unwrap()
            .content_hash(),
        compile(&quest_packs(ObjectKindDef::Prison, Visit::Neighbour, true))
            .unwrap()
            .content_hash(),
    );
    assert_ne!(hut, sanctuary);
    assert_ne!(guard, prison);
    assert_ne!(hut, compile(&packs()).unwrap().content_hash());
}
