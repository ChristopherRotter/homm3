//! The scenery in the ruleset part (E12 T9; E12's increment 1 design note §8; ADV-OBJ-012): each
//! pack's class ranges added, a range running backwards or a class named twice in the enabled
//! packs refused, the union kept as merged ranges and hashed last (part v31).

use super::*;

/// [`packs`] with these scenery ranges in `t` and `u`.
fn scenery_packs(t: &[[u32; 2]], u: &[[u32; 2]]) -> Vec<AdventurePack> {
    edit(|p| {
        pack(p, "t").scenery = t.to_vec();
        pack(p, "u").scenery = u.to_vec();
    })
}

// covers: ADV-OBJ-012
#[test]
fn the_scenery_is_each_pack_s_ranges_merged() {
    let part = compile(&scenery_packs(
        &[[165, 211], [114, 161]],
        &[[162, 162], [300, 300]],
    ))
    .unwrap();
    // Adjacent ranges merge, whichever pack names them, so one set has one form.
    assert_eq!(
        part.scenery_ranges(),
        [[114, 162], [165, 211], [300, 300]].as_slice()
    );
    for (class, scenery) in [
        (0, false),
        (113, false),
        (114, true),
        (124, true),
        (162, true),
        (163, false),
        (164, false),
        (165, true),
        (211, true),
        (212, false),
        (299, false),
        (300, true),
        (301, false),
        (u32::MAX, false),
    ] {
        assert_eq!(part.scenery(class), scenery, "class {class}");
    }
    // Without any range no class is scenery; the whole range of classes is one range.
    let none = compile(&packs()).unwrap();
    assert!(none.scenery_ranges().is_empty());
    assert!(!none.scenery(0) && !none.scenery(u32::MAX));
    let all = compile(&scenery_packs(&[[0, u32::MAX]], &[])).unwrap();
    assert_eq!(all.scenery_ranges(), [[0, u32::MAX]].as_slice());
    assert!(all.scenery(0) && all.scenery(u32::MAX));
    let ends = compile(&scenery_packs(&[[u32::MAX, u32::MAX]], &[[0, 0]])).unwrap();
    assert_eq!(
        ends.scenery_ranges(),
        [[0, 0], [u32::MAX, u32::MAX]].as_slice()
    );
}

// covers: ADV-OBJ-012
#[test]
fn a_class_named_twice_or_a_backward_range_is_refused() {
    let refused = |t: &[[u32; 2]], u: &[[u32; 2]], pack: &str, class, reason| {
        let error = compile_err(&scenery_packs(t, u));
        assert_eq!(
            error,
            AdventureCompileError::Scenery {
                pack: pack.into(),
                class,
                reason,
            }
        );
        assert_eq!(
            error.to_string(),
            format!("scenery of `{pack}`, class {class}: {reason}")
        );
    };
    let backward = "the range runs from a higher class to a lower";
    let twice = "the class is named twice";
    refused(&[[161, 114]], &[], "t", 161, backward);
    refused(&[], &[[5, 4]], "u", 5, backward);
    // `t` loads before `u` (its dependency).
    refused(&[[114, 161]], &[[161, 165]], "u", 161, twice);
    refused(&[[114, 161]], &[[100, 114]], "u", 114, twice);
    refused(&[[114, 161]], &[[120, 130]], "u", 120, twice);
    refused(&[[114, 161]], &[[100, 200]], "u", 114, twice);
    refused(&[[114, 161], [130, 130]], &[], "t", 130, twice);
    refused(&[[7, 7], [7, 7]], &[], "t", 7, twice);
    refused(&[[10, 20], [30, 40]], &[[0, 50]], "u", 30, twice);
}

#[test]
fn the_hash_sees_the_scenery_as_a_set() {
    let base = compile(&scenery_packs(&[[114, 161], [165, 211]], &[])).unwrap();
    assert_ne!(
        base.content_hash(),
        compile(&packs()).unwrap().content_hash()
    );
    // The same classes in other ranges or packs hash alike; another class does not.
    for (t, u) in [
        (&[[165, 211], [114, 161]][..], &[][..]),
        (&[[114, 140]][..], &[[141, 161], [165, 211]][..]),
    ] {
        assert_eq!(
            compile(&scenery_packs(t, u)).unwrap().content_hash(),
            base.content_hash()
        );
    }
    for (t, u) in [
        (&[[114, 161], [165, 212]][..], &[][..]),
        (&[[114, 161], [166, 211]][..], &[][..]),
        (&[[114, 161]][..], &[[165, 211], [300, 300]][..]),
        (&[[114, 211]][..], &[][..]),
    ] {
        assert_ne!(
            compile(&scenery_packs(t, u)).unwrap().content_hash(),
            base.content_hash()
        );
    }
}
