//! Tests of the siege's merged visitor army read (E09 T87; TWN-SIE-002, the town epic's design
//! note §168.5, `AI-STUB-40`): [`AdventureState::merged_visitor`] equals the visitor's army after
//! [`AdventureState::merge_garrison`] on a copy in the merge's cases (a join, a swap, nothing
//! gaining, a stack worth 2³¹ or more, `TWN-QUIRK-41`) and changes nothing; none without a
//! visitor, beside a garrison hero or for a town the map does not have. On the rows' tests' map: red's town on (8, 3), red's visitor on its
//! entrance, red's hero 2 on (1, 1).

extern crate std;

use std::vec;
use std::vec::Vec;

use h3_content::{CreatureDef, CreatureInfoDef, CreatureTypeId};
use h3_contracts::{ArmyStack, HeroId, TownId};

use crate::ruleset::{AdventurePack, ObjectKindDef, ObjectTypeDef, Visit};
use crate::setup::Pos;
use crate::state::AdventureState;
use crate::testing::{PEASANT, key, movement_rules_with, started};
use crate::town::TownHeroMove;
use crate::town::rows::tests::{RED, Rules, TOWN, VISITOR, row, setup, stack};

/// Four creatures after [`movement_rules_with`]'s four, ids 4 to 7, with their AI values (the
/// merge's worth of a creature); the last past 2³¹, where the original's 32-bit value wraps.
const VALUED: [(&str, u32); 4] = [
    ("t:weak", 10),
    ("t:strong", 100),
    ("t:middle", 50),
    ("t:huge", 3_000_000_000),
];

const WEAK: CreatureTypeId = CreatureTypeId::from_raw(4);
const STRONG: CreatureTypeId = CreatureTypeId::from_raw(5);
const MIDDLE: CreatureTypeId = CreatureTypeId::from_raw(6);
const HUGE: CreatureTypeId = CreatureTypeId::from_raw(7);

/// [`movement_rules_with`] with a town type `t:town` and the creatures of [`VALUED`].
fn rules() -> Rules {
    movement_rules_with(
        true,
        16,
        |core| {
            core.creatures
                .extend(VALUED.map(|(k, ai_value)| CreatureDef {
                    key: key(k),
                    speed: 5,
                    info: CreatureInfoDef {
                        ai_value,
                        ..CreatureInfoDef::default()
                    },
                }));
        },
        |part: &mut AdventurePack| {
            part.object_types.push(ObjectTypeDef {
                key: key("t:town"),
                name: "Town".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind: ObjectKindDef::Town {
                    boat_offsets: Vec::new(),
                },
            });
        },
    )
}

/// Red's town holding `garrison`, red's visitor on its entrance (or on `away`) with `army`.
fn state(
    rules: &Rules,
    garrison: Vec<ArmyStack>,
    army: Vec<ArmyStack>,
    away: Option<Pos>,
) -> AdventureState {
    let entrance = Pos::new(8, 3, 0);
    let at = away.unwrap_or(entrance);
    started(rules, &setup(rules, Some(0), garrison, (at, army))).unwrap()
}

/// The visitor's army after [`AdventureState::merge_garrison`] on a copy of `state`.
fn merged_by_the_siege(rules: &Rules, state: &AdventureState) -> Vec<ArmyStack> {
    let mut copy = state.clone();
    copy.merge_garrison(&rules.0, &rules.1, TOWN);
    copy.hero(VISITOR).unwrap().army.clone()
}

// covers: TWN-SIE-002
#[test]
fn the_merged_visitor_is_the_sieges_merge_and_changes_nothing() {
    let rules = rules();
    let full = |creature| {
        (0..7)
            .map(|slot| stack(slot, creature, 1))
            .collect::<Vec<_>>()
    };
    let cases = [
        // A join: the strong stack into the first free slot.
        (
            vec![stack(0, STRONG, 2)],
            vec![stack(0, WEAK, 1)],
            vec![stack(0, WEAK, 1), stack(1, STRONG, 2)],
        ),
        // A swap: no room, the middle stack changes places with the last weak one, which then
        // joins the first weak stack.
        (vec![stack(0, MIDDLE, 1)], full(WEAK), {
            let mut army = vec![stack(0, WEAK, 2)];
            army.extend((1..6).map(|slot| stack(slot, WEAK, 1)));
            army.push(stack(6, MIDDLE, 1));
            army
        }),
        // Nothing gains: a creature worth nothing, without room.
        (vec![stack(0, PEASANT, 5)], full(STRONG), full(STRONG)),
        // `TWN-QUIRK-41` (fixed): a stack worth 3 000 000 000, negative in the original's 32 bits
        // (never joining), is the most valuable: it changes places with the last strong stack,
        // which then joins the first.
        (vec![stack(0, HUGE, 1)], full(STRONG), {
            let mut army = vec![stack(0, STRONG, 2)];
            army.extend((1..6).map(|slot| stack(slot, STRONG, 1)));
            army.push(stack(6, HUGE, 1));
            army
        }),
    ];
    for (garrison, army, expected) in cases {
        let state = state(&rules, garrison, army, None);
        let before = state.clone();
        let hash = state.state_hash();
        let merged = state.merged_visitor(&rules.0, &rules.1, TOWN);
        assert_eq!(merged.as_ref(), Some(&expected));
        assert_eq!(merged, Some(merged_by_the_siege(&rules, &state)));
        assert_eq!(state, before);
        assert_eq!(state.state_hash(), hash);
    }
}

// covers: TWN-SIE-002
#[test]
fn no_merged_visitor_without_a_visitor_or_beside_a_garrison_hero() {
    let rules = rules();
    let garrison = vec![stack(0, STRONG, 2)];
    let army = vec![stack(0, WEAK, 1)];
    // The visitor off the entrance; a town the map does not have.
    let away = state(
        &rules,
        garrison.clone(),
        army.clone(),
        Some(Pos::new(9, 4, 0)),
    );
    assert_eq!(away.merged_visitor(&rules.0, &rules.1, TOWN), None);
    let mut state = state(&rules, garrison, army, None);
    assert_eq!(
        state.merged_visitor(&rules.0, &rules.1, TownId::new(1)),
        None
    );
    assert!(state.merged_visitor(&rules.0, &rules.1, TOWN).is_some());
    // The visitor into the garrison: no visitor.
    row(&rules, &mut state, RED, (TOWN, TownHeroMove::Enter)).unwrap();
    assert!(state.town_hero(TOWN).is_some());
    assert_eq!(state.merged_visitor(&rules.0, &rules.1, TOWN), None);
    // Red's hero 2 onto the entrance beside the garrison hero: that battle is no siege.
    let other = HeroId::new(2);
    let mut events = Vec::new();
    state.castle_gate((&rules.0, &rules.1, &[]), (other, TOWN, 0), &mut events);
    assert_eq!(state.town_visitor(TOWN), Some(other));
    assert_eq!(state.merged_visitor(&rules.0, &rules.1, TOWN), None);
}
