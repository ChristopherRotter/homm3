//! The Grail's place (E09 T80b; TWN-GRL-001, `TWN-QUIRK-31`; the town epic's design note §148):
//! a Grail object of radius 0 its tile, no test and no draw; no object and no Obelisk no Grail;
//! else the box of the radius round the place (the map's centre and 127 without an object),
//! clipped to the margins, column outer, row inner, its diggable tiles the candidates, the other
//! level when the first has none, one drawn uniformly; no candidate no Grail. Here 24 × 24 maps
//! (the box round the centre: columns 10 to 14, rows 9 to 15).

extern crate std;

use std::boxed::Box;
use std::string::String;
use std::vec;
use std::vec::Vec;

use h3_kernel::{Rng, StreamId};

use super::{candidates, diggable};
use crate::ruleset::{AdventureRuleset, ObjectKindDef, ObjectTypeDef, Visit};
use crate::setup::{
    AdventureSetup, EventSetup, GrailSetup, Holds, ObjectSetup, Pos, RewardRecord, TileMask,
};
use crate::state::AdventureState;
use crate::testing::{PEASANT, hero_at, key, movement_rules_with, started, world};

type Rules = (h3_content::Ruleset, AdventureRuleset);

fn p(x: u16, y: u16, level: u8) -> Pos {
    Pos::new(x, y, level)
}

/// The movement rules with the base pack's Obelisk (entered, the cap 48) and an event's type.
fn rules() -> Rules {
    movement_rules_with(
        true,
        32,
        |_| {},
        |part| {
            let ty = |k: &str, kind| ObjectTypeDef {
                key: key(k),
                name: "Object".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind,
            };
            part.object_types.extend([
                ty("t:obelisk", ObjectKindDef::Obelisk),
                ty("t:event", ObjectKindDef::Event),
            ]);
            part.params.as_mut().unwrap().obelisks = core::num::NonZeroU8::new(48);
        },
    )
}

/// An object of the type `name` on `anchor`, its masks the anchor's bit where set.
fn object(
    rules: &Rules,
    name: &str,
    anchor: Pos,
    (blocked, visitable, drawn): (u64, u64, u64),
) -> ObjectSetup {
    ObjectSetup {
        scenery: Default::default(),
        class: 0,
        anchor,
        blocked: TileMask::from_bits(blocked),
        visitable: TileMask::from_bits(visitable),
        object_type: rules.1.object_type_by_key(name),
        amount: None,
        drawn: TileMask::from_bits(drawn),
        monster: None,
        guards: None,
        holds: Holds::Nothing,
        owner: None,
    }
}

/// An Obelisk visited from (1, 1, 0), outside every box here.
fn obelisk(rules: &Rules) -> ObjectSetup {
    object(rules, "t:obelisk", p(1, 1, 0), (0b11, 0b01, 0))
}

/// A grass map of `levels` levels of 24 columns and `height` rows, the characters of `marks`
/// on their tiles ([`world`]'s), red's hero 1 on (0, 0, 0), the Grail object `grail`.
fn setup(
    levels: u8,
    height: usize,
    marks: &[(Pos, char)],
    grail: Option<GrailSetup>,
) -> AdventureSetup {
    let mut rows: Vec<Vec<char>> = vec![vec!['g'; 24]; height * usize::from(levels)];
    for &(at, c) in marks {
        rows[usize::from(at.level) * height + usize::from(at.y)][usize::from(at.x)] = c;
    }
    let rows: Vec<String> = rows
        .into_iter()
        .map(|row| row.into_iter().collect())
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut setup = world(&rows, levels, vec![hero_at(1, 0, p(0, 0, 0), &[PEASANT])]);
    setup.map.grail = grail;
    setup
}

/// Every tile of `level` of 24 × 24 marked `c` (rock, say) but (0, 0), the hero's on level 0.
fn all(level: u8, c: char) -> Vec<(Pos, char)> {
    (0..24)
        .flat_map(|x| (0..24).map(move |y| (p(x, y, level), c)))
        .filter(|&(at, _)| (at.x, at.y) != (0, 0))
        .collect()
}

/// The state of `setup` with the Grail's place drawn from `draws`.
fn placed(rules: &Rules, setup: &AdventureSetup, draws: &mut Rng) -> AdventureState {
    let mut state = started(rules, setup).unwrap();
    state.place_grail(&rules.1, setup.map.grail, draws);
    state
}

/// The new game's stream in these tests.
fn draws() -> Rng {
    Rng::for_stream(11, StreamId::SETUP)
}

#[test]
fn a_grail_of_radius_0_lies_at_its_tile_without_a_test_or_a_draw() {
    // covers: TWN-GRL-001
    let rules = rules();
    let grail = GrailSetup {
        anchor: p(3, 3, 0),
        radius: 0,
    };
    // On the sea, no Obelisk: no test.
    let setup = setup(1, 24, &[(p(3, 3, 0), '~')], Some(grail));
    let mut rng = draws();
    let state = placed(&rules, &setup, &mut rng);
    assert_eq!(state.map().grail(), Some(p(3, 3, 0)));
    assert!(state.grail_buried());
    assert_eq!(rng, draws());
}

#[test]
fn without_a_grail_object_or_an_obelisk_no_grail() {
    // covers: TWN-GRL-001
    let rules = rules();
    let setup = setup(2, 24, &[], None);
    let mut rng = draws();
    let state = placed(&rules, &setup, &mut rng);
    assert_eq!(state.map().grail(), None);
    assert!(!state.grail_buried());
    assert_eq!(rng, draws());
}

#[test]
fn the_box_is_clipped_to_the_margins_by_the_width_column_outer_row_inner() {
    // covers: TWN-GRL-001
    let rules = rules();
    let state = started(&rules, &setup(1, 24, &[], None)).unwrap();
    let tiles: Vec<Pos> = candidates(state.map(), &rules.1, p(12, 12, 0), 127).collect();
    assert_eq!(tiles.len(), 35);
    assert_eq!(&tiles[..2], &[p(10, 9, 0), p(10, 10, 0)]);
    assert_eq!(tiles[7], p(11, 9, 0));
    assert_eq!(tiles.last(), Some(&p(14, 15, 0)));
    // The radius bounds it inside the margins.
    let tiles: Vec<Pos> = candidates(state.map(), &rules.1, p(13, 13, 0), 1).collect();
    assert_eq!(tiles.first(), Some(&p(12, 12, 0)));
    assert_eq!(tiles.len(), 9);
    // The rows by the width as well: on a map of 12 rows, rows 9 to 11 alone are on it.
    let state = started(&rules, &setup(1, 12, &[], None)).unwrap();
    let tiles: Vec<Pos> = candidates(state.map(), &rules.1, p(12, 6, 0), 127).collect();
    assert_eq!(tiles.len(), 15);
    assert_eq!(tiles.last(), Some(&p(14, 11, 0)));
}

#[test]
fn with_obelisks_the_place_is_drawn_round_the_centre() {
    // covers: TWN-GRL-001
    let rules = rules();
    let mut one = setup(1, 24, &[], None);
    one.map.objects.push(obelisk(&rules));
    let mut rng = draws();
    let state = placed(&rules, &one, &mut rng);
    // One level: no level drawn, the candidate k of 35, column outer, row inner.
    let mut expected = draws();
    let k = u16::try_from(expected.below(35)).unwrap();
    assert_eq!(state.map().grail(), Some(p(10 + k / 7, 9 + k % 7, 0)));
    assert!(state.grail_buried());
    assert_eq!(rng, expected);
    // Two levels: the level drawn first.
    let mut two = setup(2, 24, &[], None);
    two.map.objects.push(obelisk(&rules));
    let mut rng = draws();
    let state = placed(&rules, &two, &mut rng);
    let mut expected = draws();
    let level = u8::try_from(expected.below(2)).unwrap();
    let k = u16::try_from(expected.below(35)).unwrap();
    assert_eq!(state.map().grail(), Some(p(10 + k / 7, 9 + k % 7, level)));
    assert_eq!(rng, expected);
}

#[test]
fn none_on_the_object_s_level_the_other_level() {
    // covers: TWN-GRL-001
    let rules = rules();
    let grail = GrailSetup {
        anchor: p(12, 12, 0),
        radius: 2,
    };
    let setup = setup(2, 24, &all(0, '#'), Some(grail));
    let mut rng = draws();
    let state = placed(&rules, &setup, &mut rng);
    // Columns and rows 10 to 14 underground: 25 candidates.
    let mut expected = draws();
    let k = u16::try_from(expected.below(25)).unwrap();
    assert_eq!(state.map().grail(), Some(p(10 + k / 5, 10 + k % 5, 1)));
    assert_eq!(rng, expected);
}

#[test]
fn twn_quirk_31_no_candidate_on_one_level_is_no_grail() {
    // covers: TWN-GRL-001
    // TWN-QUIRK-31: the original's second pass reads a level 1 past the tiles; here none.
    let rules = rules();
    let grail = GrailSetup {
        anchor: p(12, 12, 0),
        radius: 3,
    };
    let setup = setup(1, 24, &all(0, '#'), Some(grail));
    let mut rng = draws();
    let state = placed(&rules, &setup, &mut rng);
    assert_eq!(state.map().grail(), None);
    assert!(!state.grail_buried());
    assert_eq!(rng, draws());
    // Nor on two levels with neither holding one: no Grail, no draw.
    let mut both = all(0, '#');
    both.extend(all(1, '~'));
    let setup = self::setup(2, 24, &both, Some(grail));
    let mut rng = draws();
    let state = placed(&rules, &setup, &mut rng);
    assert_eq!(state.map().grail(), None);
    assert_eq!(rng, draws());
}

#[test]
fn only_a_diggable_tile_is_a_candidate() {
    // covers: TWN-GRL-001
    let rules = rules();
    let grail = GrailSetup {
        anchor: p(12, 12, 0),
        radius: 1,
    };
    // Round (12, 12): rock, sea, a blocked tile, a visited one, both, a wood pile; an event and
    // a hole; red's hero on grass in the middle, the one candidate (what lies under it counts).
    let marks = [
        (p(11, 11, 0), '#'),
        (p(11, 12, 0), '~'),
        (p(11, 13, 0), 'B'),
        (p(12, 11, 0), 'V'),
        (p(13, 12, 0), 'T'),
        (p(13, 13, 0), 'P'),
    ];
    let mut setup = setup(1, 24, &marks, Some(grail));
    setup.heroes.push(hero_at(2, 1, p(12, 12, 0), &[PEASANT]));
    let event = Holds::Event(Box::new(EventSetup {
        record: RewardRecord::default(),
        colours: 0xFF,
        computer: true,
        remove: false,
    }));
    setup.map.objects.push(ObjectSetup {
        holds: event,
        ..object(&rules, "t:event", p(12, 13, 0), (0b1, 0b1, 0b1))
    });
    setup
        .map
        .objects
        .push(object(&rules, "t:hole", p(13, 11, 0), (0, 0, 0b1)));
    let mut rng = draws();
    let state = placed(&rules, &setup, &mut rng);
    assert_eq!(state.map().grail(), Some(p(12, 12, 0)));
    assert_eq!(rng, draws(), "one candidate: no draw");
    let map = state.map();
    for (at, _) in marks {
        assert!(!diggable(map, &rules.1, at), "{at:?}");
    }
    assert!(!diggable(map, &rules.1, p(12, 13, 0)), "the event's tile");
    assert!(!diggable(map, &rules.1, p(13, 11, 0)), "the hole's tile");
    assert!(diggable(map, &rules.1, p(12, 12, 0)));
    assert!(!diggable(map, &rules.1, p(24, 0, 0)), "off the map");
}

#[test]
fn the_state_hash_writes_the_place_and_the_presence() {
    // covers: TWN-GRL-001
    let rules = rules();
    let grail = GrailSetup {
        anchor: p(3, 3, 0),
        radius: 0,
    };
    let setup = setup(1, 24, &[], Some(grail));
    let before = started(&rules, &setup).unwrap();
    let state = placed(&rules, &setup, &mut draws());
    assert_ne!(before.state_hash(), state.state_hash());
    let mut elsewhere = setup.clone();
    elsewhere.map.grail = Some(GrailSetup {
        anchor: p(4, 3, 0),
        ..grail
    });
    assert_ne!(
        placed(&rules, &elsewhere, &mut draws()).state_hash(),
        state.state_hash()
    );
    let mut dug = state.clone();
    std::sync::Arc::make_mut(dug.merchants_mut()).grail = false;
    assert_ne!(dug.state_hash(), state.state_hash());
}
