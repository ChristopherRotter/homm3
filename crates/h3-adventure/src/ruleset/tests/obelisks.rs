//! The Obelisk in the ruleset part (E09 T77b; the town epic's design note §142, §146): a kind
//! without a parameter, entered, typed but not visited until E09 T80, and the parameters' cap
//! `obelisks`, required with it; each in the hash (part v29).

use super::*;

/// [`packs`] with `t`'s type `t:obelisk` of the Obelisk's kind, visited as `visit`, and `cap` as
/// the parameters' `obelisks`.
fn obelisk_packs(visit: Visit, cap: Option<u8>) -> Vec<AdventurePack> {
    edit(|p| {
        let t = pack(p, "t");
        t.object_types
            .push(object("t:obelisk", visit, false, ObjectKindDef::Obelisk));
        t.params.as_mut().unwrap().obelisks = cap.and_then(NonZeroU8::new);
    })
}

/// [`packs`] with `cap` as the parameters' `obelisks`, no Obelisk.
fn cap_packs(cap: u8) -> Vec<AdventurePack> {
    edit(|p| pack(p, "t").params.as_mut().unwrap().obelisks = NonZeroU8::new(cap))
}

// covers: TWN-HBL-002
#[test]
fn the_obelisk_is_entered_with_its_cap_and_not_visited_yet() {
    let part = compile(&obelisk_packs(Visit::Enter, Some(48))).unwrap();
    let ty = part
        .object_type(part.object_type_by_key("t:obelisk").unwrap())
        .unwrap();
    assert_eq!(ty.kind, ObjectKind::Obelisk);
    // Its visit comes with E09 T80: until then a step onto it is refused as an unbuilt visit's.
    assert_eq!(ty.kind.effect(), None);
    assert!(!ty.kind.ownable() && !ty.kind.weekly());
    assert_eq!(ty.kind.timed_mark(), None);
    assert_eq!(ty.kind.battle_terrain(), None);
    assert_eq!(part.params().obelisks(), Some(48));
    let refused = |packs: Vec<AdventurePack>, reason| {
        assert_eq!(
            compile_err(&packs),
            AdventureCompileError::InvalidObjectType {
                key: "t:obelisk".into(),
                reason,
            }
        );
    };
    refused(
        obelisk_packs(Visit::Neighbour, Some(48)),
        "an obelisk is not entered",
    );
    refused(
        obelisk_packs(Visit::Enter, None),
        "an obelisk without the parameters' obelisks",
    );
    // The cap alone is kept; without it none.
    assert_eq!(
        compile(&cap_packs(48)).unwrap().params().obelisks(),
        Some(48)
    );
    assert_eq!(compile(&packs()).unwrap().params().obelisks(), None);
}

// covers: TWN-HBL-002
#[test]
fn the_obelisk_and_its_cap_are_in_the_hash() {
    let hash = |packs: Vec<AdventurePack>| compile(&packs).unwrap().content_hash();
    let hashes = [
        hash(packs()),
        hash(cap_packs(48)),
        hash(cap_packs(47)),
        hash(obelisk_packs(Visit::Enter, Some(48))),
        hash(edit(|p| {
            let t = pack(p, "t");
            t.object_types.push(object(
                "t:obelisk",
                Visit::Enter,
                false,
                ObjectKindDef::Empty,
            ));
            t.params.as_mut().unwrap().obelisks = NonZeroU8::new(48);
        })),
    ];
    assert_eq!(hashes.iter().collect::<BTreeSet<_>>().len(), hashes.len());
}
