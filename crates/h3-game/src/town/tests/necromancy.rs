//! Tests of the Necromancy's towns part (E09 T69a, design note `E09-design.md` §130, decisions 243,
//! 249; TWN-NEC-001): the game reads the Necromancy buildings ever built in the hero's owner's
//! towns, town by town in `TownId` order, and the share adds them only with the skill, at a
//! battle's end. On [`super::learn`]'s game with an Amplifier (+10 %, map slot 23) and a Soul
//! Prison (+20 %, map slot 24) in `t:town`'s record; the core's Dark is Necromancy (10/20/70 %,
//! imps of 4 hit points raised).

use alloc::vec;
use alloc::vec::Vec;

use h3_contracts::{
    Army, BattleOutcome, BattleResult, BattleSide, PlayerId, StackOrigin, StackRecord,
};
use h3_towns::{BuildingDef, BuildingRoles, BuildingsSetup, SlotSet, TownFaction};

use super::command::{BLUE, RED};
use super::learn::{BLUE_HERO, RED_HERO, game, rules_with, setup};
use crate::town::necromancy::points;
use crate::{GameEvent, GameRuleset, GameSetup, GameState, HeroDetailsSetup};

const AMPLIFIER_SLOT: u8 = 23;
const PRISON_SLOT: u8 = 24;

/// The learning tests' rules with the Amplifier and the Soul Prison in `t:town`'s record.
fn rules() -> GameRuleset {
    rules_with(
        |_| {},
        |buildings| {
            for (k, slot, bp) in [
                ("amplifier", AMPLIFIER_SLOT, 1000),
                ("prison", PRISON_SLOT, 2000),
            ] {
                buildings.push(BuildingDef {
                    key: k.into(),
                    name: "Building".into(),
                    slot: Some(slot),
                    original_id: None,
                    supersedes: Vec::new(),
                    forbidden_with: None,
                    auto_with: Vec::new(),
                    requires: Vec::new(),
                    cost: Vec::new(),
                    roles: BuildingRoles {
                        necromancy: Some(bp),
                        ..BuildingRoles::default()
                    },
                    war_machine: None,
                });
            }
        },
        |_| {},
    )
}

/// [`setup`] with red's T0 built by `t0` and T1 by `t1`; T1 of `t:town` and owned by `t1_owner`
/// (none: neutral, with an empty garrison) unless it stays blue's.
fn towns(
    rules: &GameRuleset,
    t0: &[u8],
    t1: &[u8],
    t1_owner: Option<Option<PlayerId>>,
) -> GameSetup {
    let mut setup = setup(rules, &[]);
    for (town, slots) in setup.towns.iter_mut().zip([t0, t1]) {
        town.buildings = BuildingsSetup::Custom {
            built: slots
                .iter()
                .fold(SlotSet::EMPTY, |set, &slot| set.with(slot)),
            forbidden: SlotSet::EMPTY,
        };
    }
    if let Some(owner) = t1_owner {
        setup.map.objects[1].owner = owner;
        let faction = rules.core().faction_by_key("t:town").unwrap();
        setup.towns[1].faction = TownFaction::Fixed(faction);
        setup.towns[1].garrison = Some(Vec::new());
    }
    setup
}

/// The towns' part of `owner`'s heroes.
fn of(rules: &GameRuleset, game: &GameState, owner: Option<PlayerId>) -> Vec<u16> {
    points(game, rules, owner).collect()
}

// covers: TWN-NEC-001
#[test]
fn the_part_is_the_owner_s_own_towns_buildings_town_by_town() {
    let rules = rules();
    let both = [AMPLIFIER_SLOT, PRISON_SLOT];
    // Each player its own towns' only, never another's.
    let state = game(&rules, &towns(&rules, &both, &[AMPLIFIER_SLOT], None));
    assert_eq!(of(&rules, &state, Some(RED)), [1000, 2000]);
    assert_eq!(of(&rules, &state, Some(BLUE)), [1000]);
    // Red holding both: town by town, in `TownId` order.
    let state = game(
        &rules,
        &towns(&rules, &both, &[AMPLIFIER_SLOT], Some(Some(RED))),
    );
    assert_eq!(of(&rules, &state, Some(RED)), [1000, 2000, 1000]);
    assert!(of(&rules, &state, Some(BLUE)).is_empty());
    // A neutral town's count for nobody, not even for no owner.
    let state = game(&rules, &towns(&rules, &[], &both, Some(None)));
    assert!(of(&rules, &state, Some(RED)).is_empty());
    assert!(of(&rules, &state, None).is_empty());
}

/// The creatures red's hero raises after its win over 10 of blue's imps (40 hit points), with
/// Dark at `dark` (none at 0) and red's T0 built by `t0`, blue's T1 by both buildings.
fn raised(rules: &GameRuleset, dark: u8, t0: &[u8]) -> Option<u32> {
    let mut setup = towns(rules, t0, &[AMPLIFIER_SLOT, PRISON_SLOT], None);
    if dark > 0 {
        let skill = rules.core().skill_by_key("t:dark").unwrap();
        setup.heroes[0].details = HeroDetailsSetup {
            skills: Some(vec![(skill, dark)]),
            ..HeroDetailsSetup::default()
        };
    }
    let mut game = game(rules, &setup);
    let imp = rules.core().creature_by_key("t:imp").unwrap();
    let army = game.adventure().hero(RED_HERO).unwrap().army.clone();
    let outcome = BattleOutcome {
        result: BattleResult::Victory(BattleSide::Attacker),
        survivors: [Army { stacks: army }, Army { stacks: vec![] }],
        war_machines: [vec![], vec![]],
        stacks: [
            vec![],
            vec![StackRecord {
                origin: StackOrigin::Army(0),
                creature: imp,
                start: 10,
                end: 0,
            }],
        ],
        surrender_cost: None,
        heroes: [None, None],
        rounds: 1,
    };
    let tile = game.adventure().hero(BLUE_HERO).unwrap().pos;
    let sides = (
        [Some(RED), Some(BLUE)],
        [Some(RED_HERO), Some(BLUE_HERO)],
        tile,
    );
    let mut events = Vec::new();
    game.end_battle(rules, sides, None, &outcome, &mut events);
    events.iter().find_map(|e| match *e {
        GameEvent::CreaturesRaised { count, .. } => Some(count),
        _ => None,
    })
}

// covers: TWN-NEC-001, GAM-BAT-006
#[test]
fn a_battle_s_end_raises_with_the_owner_s_towns_only_with_the_skill() {
    let rules = rules();
    let both = [AMPLIFIER_SLOT, PRISON_SLOT];
    // Basic Dark, 10 %: 4 hit points, one imp; with red's two buildings 40 %: 16, four imps.
    assert_eq!(raised(&rules, 1, &[]), Some(1));
    assert_eq!(raised(&rules, 1, &both), Some(4));
    assert_eq!(raised(&rules, 1, &[AMPLIFIER_SLOT]), Some(2));
    // Without the skill the towns raise nothing (TD-36): no share at all.
    assert_eq!(raised(&rules, 0, &both), None);
}
