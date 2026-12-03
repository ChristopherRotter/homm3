//! Tests of the towns' sea points the game counts (E09 T68c, design note `E09-design.md` §127;
//! TWN-LHT-001, `TWN-QUIRK-24`): at the new game, a build and a capture the game counts the towns
//! with a standing Lighthouse into the adventure's towns' sea points, every town of the map for
//! every player with the quirk's flag on (`faithful`, a neutral's and an enemy's too), each
//! player's own with it off (`strict-fixed`); nothing is told. On [`super::learn`]'s game with a
//! Lighthouse (map slot 17) in `t:town`'s record and, unless left out, a Lighthouse
//! `t:lighthouse` (500 sea points) in the adventure part.

use alloc::vec::Vec;

use h3_adventure::{AdventureEventKind, AdventurePack, ObjectKindDef, ObjectTypeDef, Visit};
use h3_contracts::PlayerId;
use h3_towns::{BuildingDef, BuildingRoles, BuildingsSetup, SlotSet, TownCommand, TownFaction};

use super::command::{BLUE, RED, T0, run};
use super::learn::{BESIDE_T1, T1_ENTRANCE, building, game, rules_with, setup, step, town_command};
use crate::tests::key;
use crate::{GameEvent, GameRuleset, GameSetup, GameState};

const LIGHTHOUSE_SLOT: u8 = 17;

/// The learning tests' rules with a Lighthouse in `t:town`'s record, the adventure part's
/// Lighthouse (500 sea points) when `part`, and `TWN-QUIRK-24`'s flag on in the test profile when
/// `every`.
fn rules(every: bool, part: bool) -> GameRuleset {
    rules_with(
        |core| {
            if every {
                let profile = core
                    .profiles
                    .iter_mut()
                    .find(|p| p.key == key("t:faithful"));
                let flag = ("quirk.town.lighthouse_every_owner".into(), true);
                profile.unwrap().quirks.push(flag);
            }
        },
        |buildings| {
            buildings.push(BuildingDef {
                key: "lighthouse".into(),
                name: "Building".into(),
                slot: Some(LIGHTHOUSE_SLOT),
                original_id: None,
                supersedes: Vec::new(),
                forbidden_with: None,
                auto_with: Vec::new(),
                requires: Vec::new(),
                cost: Vec::new(),
                roles: BuildingRoles {
                    lighthouse: true,
                    ..BuildingRoles::default()
                },
                war_machine: None,
            });
        },
        |pack: &mut AdventurePack| {
            if part {
                pack.object_types.push(ObjectTypeDef {
                    key: key("t:lighthouse"),
                    name: "Lighthouse".into(),
                    visit: Visit::Enter,
                    from_above: false,
                    kind_mark: false,
                    kind: ObjectKindDef::Lighthouse { sea_points: 500 },
                });
            }
        },
    )
}

/// [`setup`] with T0 built by nothing and T1 with its Lighthouse; T1 neutral when `neutral`.
fn lit_t1(rules: &GameRuleset, neutral: bool) -> GameSetup {
    let mut setup = setup(rules, &[]);
    if neutral {
        setup.map.objects[1].owner = None;
        let faction = rules.core().faction_by_key("t:town").unwrap();
        setup.towns[1].faction = TownFaction::Fixed(faction);
        setup.towns[1].garrison = Some(Vec::new());
    }
    setup.towns[1].buildings = BuildingsSetup::Custom {
        built: SlotSet::EMPTY.with(LIGHTHOUSE_SLOT),
        forbidden: SlotSet::EMPTY,
    };
    setup
}

/// Red's and blue's towns' sea points.
fn sea(game: &GameState) -> [u32; 2] {
    [RED, BLUE].map(|player: PlayerId| game.adventure().town_sea_points(player))
}

/// Whether `events` tell a hero's movement.
fn moves(events: &[GameEvent]) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            GameEvent::Adventure(e) if matches!(e.kind, AdventureEventKind::MovementChanged { .. })
        )
    })
}

// covers: TWN-LHT-001
#[test]
fn the_new_game_counts_each_town_s_lighthouse_by_the_profile() {
    for (every, neutral, counted) in [
        // `faithful`: blue's for both players, a neutral's too.
        (true, false, [500, 500]),
        (true, true, [500, 500]),
        // `strict-fixed`: blue's for blue alone, a neutral's for nobody.
        (false, false, [0, 500]),
        (false, true, [0, 0]),
    ] {
        let rules = rules(every, true);
        let game = game(&rules, &lit_t1(&rules, neutral));
        assert_eq!(sea(&game), counted, "{every} {neutral}");
    }
    // Without the part's Lighthouse the town's add nothing.
    let dark = rules(true, false);
    assert_eq!(sea(&game(&dark, &lit_t1(&dark, false))), [0, 0]);
    // Without one built nothing counts.
    let unlit = rules(true, true);
    assert_eq!(sea(&game(&unlit, &setup(&unlit, &[]))), [0, 0]);
}

// covers: TWN-LHT-001
#[test]
fn a_build_counts_the_new_lighthouse_untold() {
    for (every, counted) in [(true, [1000, 1000]), (false, [500, 500])] {
        let rules = rules(every, true);
        let mut game = game(&rules, &lit_t1(&rules, false));
        let build = town_command(TownCommand::Build {
            town: T0,
            building: building(&rules, "lighthouse"),
        });
        let events = run(&rules, &mut game, RED, build).unwrap();
        assert_eq!(sea(&game), counted, "{every}");
        // A hero takes them at its next maximum: nothing is told now.
        assert!(!moves(&events), "{events:?}");
    }
}

// covers: TWN-LHT-001, TWN-CAP-001
#[test]
fn a_capture_moves_the_lighthouse_to_its_new_owner_only_when_owners_count() {
    for (every, neutral, before, after) in [
        (true, false, [500, 500], [500, 500]),
        (true, true, [500, 500], [500, 500]),
        (false, false, [0, 500], [500, 0]),
        (false, true, [0, 0], [500, 0]),
    ] {
        let rules = rules(every, true);
        let mut setup = lit_t1(&rules, neutral);
        setup.heroes[0].pos = BESIDE_T1;
        let mut game = game(&rules, &setup);
        assert_eq!(sea(&game), before, "{every} {neutral}");
        let events = step(&rules, &mut game, T1_ENTRANCE);
        assert_eq!(game.adventure().owner(1), Some(RED), "{events:?}");
        assert_eq!(sea(&game), after, "{every} {neutral}");
    }
}
