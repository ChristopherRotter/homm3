//! The town's name's draw (E09 T88; design §162's tests).

extern crate std;

use std::string::{String, ToString};
use std::vec::Vec;

use h3_contracts::TownId;
use h3_kernel::Rng;

use super::*;
use crate::fixture::*;
use crate::record::TownStatic;
use crate::store::Towns;

/// Sixteen names of a list, `prefix` and a number.
fn sixteen(prefix: &str) -> Vec<String> {
    (0..16).map(|i| std::format!("{prefix}{i}")).collect()
}

/// The part with the Keep's and the Marsh's lists.
fn named(keep: &[String], marsh: &[String]) -> TownRuleset {
    fn refs(list: &[String]) -> Vec<&str> {
        list.iter().map(String::as_str).collect()
    }
    part_named(&refs(keep), &refs(marsh))
}

/// A store of towns of `factions`, each with `name`.
fn store(factions: &[FactionId], name: &TownName) -> Towns {
    let towns = factions
        .iter()
        .map(|&f| {
            let part = TownStatic {
                name: name.clone(),
                ..TownStatic::default()
            };
            (town_of(f, &[VILLAGE_HALL]), part)
        })
        .collect();
    Towns::new(towns, part().indexes()).unwrap()
}

/// Each town's name in `TownId` order.
fn names(towns: &Towns) -> Vec<TownName> {
    (0..towns.len())
        .map(|i| {
            let id = TownId::new(u16::try_from(i).unwrap());
            towns.town_static(id).unwrap().name.clone()
        })
        .collect()
}

fn listed(record: FactionId, index: u8) -> TownName {
    TownName::Listed { record, index }
}

// covers: TWN-NAM-001
#[test]
fn a_named_town_keeps_its_name_and_draws_nothing() {
    let part = named(&sixteen("Keep"), &sixteen("Marsh"));
    for name in [TownName::Map("Haven".into()), TownName::Map(String::new())] {
        let mut towns = store(&[KEEP, MARSH], &name);
        let mut rng = Rng::from_seed(3);
        towns.draw_names(&part, &mut rng);
        assert_eq!(names(&towns), [name.clone(), name.clone()]);
        assert_eq!(rng, Rng::from_seed(3), "nothing drawn");
    }
    // An empty store draws nothing either.
    let mut empty = Towns::default();
    let mut rng = Rng::from_seed(3);
    empty.draw_names(&part, &mut rng);
    assert!(empty.is_empty() && rng == Rng::from_seed(3));
}

// covers: TWN-NAM-001
#[test]
fn an_unnamed_town_takes_a_name_of_its_own_list() {
    let (keep, marsh) = (sixteen("Keep"), sixteen("Marsh"));
    let part = named(&keep, &marsh);
    let mut towns = store(&[MARSH, KEEP], &TownName::None);
    let (mut rng, mut expected) = (Rng::from_seed(11), Rng::from_seed(11));
    towns.draw_names(&part, &mut rng);
    // k uniform below the names left, the k-th of them in the list's order.
    let first = u8::try_from(expected.below(16)).unwrap();
    let second = u8::try_from(expected.below(16)).unwrap();
    assert_eq!(names(&towns), [listed(MARSH, first), listed(KEEP, second)]);
    assert_eq!(rng, expected);
    // Its text is the part's; the static parts' other fields stay.
    let drawn = &names(&towns)[0];
    assert_eq!(drawn.text(&part), marsh[usize::from(first)]);
    assert_eq!(drawn.listed(), Some((MARSH, first)));
    assert_eq!(towns.town_static(TownId::new(1)).unwrap().events, []);
}

// covers: TWN-NAM-001
#[test]
fn sixteen_towns_of_a_faction_take_sixteen_names_then_another_list() {
    let part = named(&sixteen("Keep"), &sixteen("Marsh"));
    let mut towns = store(&[KEEP; 17], &TownName::None);
    let mut rng = Rng::from_seed(7);
    towns.draw_names(&part, &mut rng);
    let drawn = names(&towns);
    let mut keep: Vec<u8> = drawn[..16]
        .iter()
        .map(|n| {
            let (record, index) = n.listed().unwrap();
            assert_eq!(record, KEEP);
            index
        })
        .collect();
    keep.sort_unstable();
    assert_eq!(keep, (0..16).collect::<Vec<u8>>(), "each name once");
    // The seventeenth: the Marsh's list, the one with names left (no record drawn for one).
    assert_eq!(drawn[16].listed().map(|(r, _)| r), Some(MARSH));
}

// covers: TWN-NAM-001
#[test]
fn one_name_left_draws_nothing() {
    let part = named(&["Lone".to_string()], &[]);
    let mut towns = store(&[KEEP], &TownName::None);
    let mut rng = Rng::from_seed(5);
    towns.draw_names(&part, &mut rng);
    assert_eq!(names(&towns), [listed(KEEP, 0)]);
    assert_eq!(rng, Rng::from_seed(5), "the stream untouched");
    // A record without a list (the Wild has none) takes another's: one record with names left,
    // one name: still nothing drawn.
    let mut wild = store(&[WILD], &TownName::None);
    wild.draw_names(&part, &mut rng);
    assert_eq!(names(&wild), [listed(KEEP, 0)]);
    assert_eq!(rng, Rng::from_seed(5));
}

// covers: TWN-NAM-001
#[test]
fn a_used_up_list_draws_a_record_among_those_with_names_left() {
    // Two lists with names left for the Wild's town: the record drawn first, then its name.
    let part = named(&sixteen("Keep"), &sixteen("Marsh"));
    let mut towns = store(&[WILD], &TownName::None);
    let (mut rng, mut expected) = (Rng::from_seed(21), Rng::from_seed(21));
    towns.draw_names(&part, &mut rng);
    let record = [KEEP, MARSH][usize::try_from(expected.below(2)).unwrap()];
    let index = u8::try_from(expected.below(16)).unwrap();
    assert_eq!(names(&towns), [listed(record, index)]);
    assert_eq!(rng, expected);
}

// covers: TWN-NAM-001
#[test]
fn every_list_used_up_starts_every_list_again() {
    let part = named(&["A".to_string(), "B".to_string()], &["C".to_string()]);
    let mut towns = store(&[KEEP; 5], &TownName::None);
    let mut rng = Rng::from_seed(13);
    towns.draw_names(&part, &mut rng);
    let drawn = names(&towns);
    let places: Vec<(FactionId, u8)> = drawn.iter().map(|n| n.listed().unwrap()).collect();
    // The Keep's two, then the Marsh's one, then every list again: the Keep's own first.
    let mut first: Vec<u8> = places[..2].iter().map(|&(_, i)| i).collect();
    first.sort_unstable();
    assert_eq!(first, [0, 1]);
    assert!(places[..2].iter().all(|&(r, _)| r == KEEP));
    assert_eq!(places[2], (MARSH, 0));
    assert!(places[3..].iter().all(|&(r, _)| r == KEEP));
    assert_ne!(places[3], places[4]);
}

// covers: TWN-NAM-001
#[test]
fn a_part_without_lists_names_nothing() {
    let mut towns = store(&[KEEP, MARSH], &TownName::None);
    let mut rng = Rng::from_seed(1);
    towns.draw_names(&part(), &mut rng);
    assert_eq!(names(&towns), [TownName::None, TownName::None]);
    assert_eq!(rng, Rng::from_seed(1));
    assert_eq!(TownName::None.text(&part()), "");
    assert_eq!(TownName::None.listed(), None);
    assert_eq!(TownName::Map("Haven".into()).text(&part()), "Haven");
    assert_eq!(TownName::Map("Haven".into()).listed(), None);
    // A place the part's lists do not hold reads as no text.
    assert_eq!(listed(KEEP, 0).text(&part()), "");
    assert_eq!(listed(WILD, 0).text(&part()), "");
    assert_eq!(TownName::default(), TownName::None);
}
