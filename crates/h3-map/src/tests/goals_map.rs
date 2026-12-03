//! The goal maps committed under `fixtures/maps/` (E10 T10b1a; increment 2's design note
//! `E10-design.md` §35): one map, written by [`crate::writer`] with a special condition each
//! (`write_with_conditions`), for
//! a golden replay ended by its goal at the turn's moments (GAM-VIC-004 to -008) or by the time
//! (GAM-LOS-003). Red (human, Castle) holds a town and Orrin, Blue (the computer's, Rampart) a
//! town and a hero, each on its own team. The test checks that each committed file reads to the
//! map written here, imports with its conditions, and that the replay's commands end the game as
//! the replay does. It rewrites the files when `H3_WRITE_FIXTURES` is set (a change invalidates
//! the replays that name a map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::towns_map::{entrance, town, with_army};
use crate::writer as w;
use crate::{Limits, import, read};
use h3_contracts::{PlayerId, TownId};
use h3_game::{
    Actor, EndReason, GameCommand, GameResult, GameState, Goal, GoalKind, Loss, Victory, apply,
};
use h3_towns::TownCommand;

/// Faction codes (`TOWNTYPE.TXT`, the writer's subclasses).
const CASTLE: u32 = 0;
const RAMPART: u32 = 1;
/// Archangels.
const ARCHANGEL: u16 = 13;
/// The Centaur's Axe.
const AXE: u16 = 7;
/// Red's Castle's and Blue's Rampart's positions (each entered two columns left of it).
const TOWNS: [(u8, u8); 2] = [(9, 5), (31, 5)];
/// The map's town building bits (`docs/formats/h3m.md`, "Town buildings"): the Fort, the
/// Tavern, the Grail.
const FORT: u8 = 3;
const TAVERN: u8 = 6;
const GRAIL: u8 = 17;
/// Red's starting gold at the normal difficulty (GAM-RES-002).
const START_GOLD: i32 = 20_000;

/// A goal map: its file, the map's victory and loss, what it changes in [`map`], and its
/// replay's end.
struct Fixture {
    name: &'static str,
    victory: w::Victory,
    loss: w::Loss,
    edit: fn(&mut w::Map),
    /// The commands in turn: each its player and whether it is red's build of the Town Hall in
    /// its Castle (else an End Turn).
    commands: &'static [(u8, bool)],
    /// The day it ends, and why.
    end: (u32, EndReason),
}

fn special(goal: w::VictoryGoal) -> w::Victory {
    w::Victory::Special {
        allow_standard: true,
        applies_to_ai: false,
        goal,
    }
}

/// Red's town's entrance as a condition names it.
fn reds_town() -> w::Pos {
    let pos = entrance(TOWNS[0]);
    w::Pos {
        x: u8::try_from(pos.x).unwrap(),
        y: u8::try_from(pos.y).unwrap(),
        z: 0,
    }
}

const RED: PlayerId = PlayerId::new(0);

fn goal(goal: GoalKind) -> EndReason {
    EndReason::Goal { goal, player: RED }
}

/// The six maps and replays (`fixtures/replays/adventure/goal-*-s1`, `loss-time-s1`).
fn fixtures() -> [Fixture; 6] {
    [
        // Orrin carries the Centaur's Axe: Red's first End Turn meets the goal.
        Fixture {
            name: "e10-goal-artifact-36.h3m",
            victory: special(w::VictoryGoal::AcquireArtifact { artifact: AXE }),
            loss: w::Loss::Standard,
            edit: |map| {
                if let w::MapObject::Hero(orrin) = &mut map.objects[0] {
                    orrin.artifacts = Some(w::HeroArtifacts {
                        worn: [None; w::ARTIFACT_SLOTS],
                        backpack: vec![AXE],
                    });
                }
            },
            commands: &[(0, false)],
            end: (1, goal(GoalKind::Artifact)),
        },
        // Orrin's ten Archangels and the Castle's five: fifteen at Red's first End Turn.
        Fixture {
            name: "e10-goal-creatures-36.h3m",
            victory: special(w::VictoryGoal::AccumulateCreatures {
                creature: ARCHANGEL,
                count: 15,
            }),
            loss: w::Loss::Standard,
            edit: |map| {
                if let w::MapObject::AnyTown(castle) = &mut map.objects[2] {
                    let mut garrison = [None; w::ARMY_SLOTS];
                    garrison[0] = Some((ARCHANGEL, 5));
                    castle.garrison = Some(garrison);
                }
            },
            commands: &[(0, false)],
            end: (1, goal(GoalKind::Creatures)),
        },
        // One gold more than the start: Red's day-2 turn start after its income.
        Fixture {
            name: "e10-goal-resources-36.h3m",
            victory: special(w::VictoryGoal::AccumulateResources {
                resource: 6,
                amount: START_GOLD + 1,
            }),
            loss: w::Loss::Standard,
            edit: |_| (),
            commands: &[(0, false), (1, false)],
            end: (2, goal(GoalKind::Resources)),
        },
        // The Town Hall and the Fort: Red builds the Town Hall, then ends its turn.
        Fixture {
            name: "e10-goal-upgrade-36.h3m",
            victory: special(w::VictoryGoal::UpgradeTown {
                pos: reds_town(),
                hall: 0,
                castle: 0,
            }),
            loss: w::Loss::Standard,
            edit: |_| (),
            commands: &[(0, true), (0, false)],
            end: (1, goal(GoalKind::Upgrade)),
        },
        // The Castle stands with the Grail's building: Red's first End Turn.
        Fixture {
            name: "e10-goal-grail-36.h3m",
            victory: special(w::VictoryGoal::BuildGrail {
                pos: w::Pos {
                    x: 0xff,
                    y: 0xff,
                    z: 0xff,
                },
            }),
            loss: w::Loss::Standard,
            edit: |map| {
                if let w::MapObject::AnyTown(castle) = &mut map.objects[2] {
                    castle.buildings = buildings(&[FORT, TAVERN, GRAIL]);
                }
            },
            commands: &[(0, false)],
            end: (1, goal(GoalKind::Grail)),
        },
        // One day: Red's day-2 turn start, past it.
        Fixture {
            name: "e10-loss-time-36.h3m",
            victory: w::Victory::Standard,
            loss: w::Loss::TimeExpires { days: 1 },
            edit: |_| (),
            commands: &[(0, false), (1, false)],
            end: (2, EndReason::TimeOut),
        },
    ]
}

/// A custom set of `bits` built, none forbidden.
fn buildings(bits: &[u8]) -> w::TownBuildings {
    let mut built = [0; 6];
    for &bit in bits {
        built[usize::from(bit / 8)] |= 1 << (bit % 8);
    }
    w::TownBuildings::Custom {
        built,
        forbidden: [0; 6],
    }
}

/// The map: SoD, 36 × 36 of grass, no underground, no sea.
///
/// - Red (human, Castle) and Blue (the computer's, Rampart), each its own team.
/// - Red's Orrin (hero 0) on (7, 10) with ten Archangels; Blue's Adela (hero 1) on (30, 30), her
///   type's army.
/// - Red's Castle on (9, 5) with a Fort and a Tavern (a custom set, no draw), Blue's Rampart on
///   (31, 5), the standard set with a Fort; no main town, no hero generated.
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for (colour, faction, human) in [(0, CASTLE, true), (1, RAMPART, false)] {
        players[colour] = Some(w::Player {
            human,
            computer: true,
            towns: 1 << faction,
        });
    }
    let [red, blue] = TOWNS;
    let mut castle = town(red, Some(CASTLE), Some(0));
    castle.buildings = buildings(&[FORT, TAVERN]);
    let objects = vec![
        w::MapObject::Hero(with_army((7, 10), 0, 0, &[(ARCHANGEL, 10)])),
        w::MapObject::Hero(with_army((30, 30), 1, 9, &[])),
        w::MapObject::AnyTown(castle),
        w::MapObject::AnyTown(town(blue, Some(RAMPART), Some(1))),
    ];
    w::Map {
        name: "Goals".into(),
        description: "E10 T10b1a: a scenario's goal or its days".into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects,
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    }
}

// covers: GAM-VIC-004, GAM-VIC-005, GAM-VIC-006, GAM-VIC-007, GAM-VIC-008, GAM-LOS-003, GAM-VIC-015
#[test]
fn the_goal_maps_are_committed_as_written_and_end_by_their_conditions() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/maps");
    for fixture in fixtures() {
        let name = fixture.name;
        let mut map = map();
        (fixture.edit)(&mut map);
        let conditions = w::Conditions {
            victory: fixture.victory,
            loss: fixture.loss,
        };
        let (extras, layout) = (w::Extras::default(), w::Layout::default());
        let written = w::write_with_conditions(&map, &extras, &layout, w::Format::Sod, conditions);
        let bytes = written.unwrap();
        let path = dir.join(name);
        if std::env::var_os("H3_WRITE_FIXTURES").is_some() {
            std::fs::write(&path, w::gzip(&bytes)).unwrap();
        }
        let file = std::fs::read(&path).unwrap();
        let written = read(&w::gzip(&bytes), &Limits::default()).unwrap();
        let committed = read(&file, &Limits::default()).unwrap();
        assert!(
            committed == written,
            "{name} is not the map written here: H3_WRITE_FIXTURES=1 rewrites it"
        );
        assert_eq!(
            (committed.victory, committed.loss),
            (conditions.victory, conditions.loss)
        );
        let setup = import(&committed, &FAITHFUL).unwrap();
        setup.validate(&FAITHFUL).unwrap();
        let mut state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
        // The import's conditions as the build settled them: red's town is the first.
        match (state.victory(), fixture.victory) {
            (Victory::Standard, w::Victory::Standard) => {}
            (Victory::Special { goal, .. }, w::Victory::Special { .. }) => {
                if let Goal::Upgrade { town, hall, fort } = goal {
                    assert_eq!((town, hall, fort), (TownId::new(0), 0, 0), "{name}");
                }
            }
            other => panic!("{name}: {other:?}"),
        }
        let days = matches!(state.loss(), Loss::Time { days: 1 });
        assert_eq!(
            days,
            matches!(fixture.loss, w::Loss::TimeExpires { .. }),
            "{name}"
        );
        // The Town Hall of the Castle's record.
        let record = (FAITHFUL.towns())
            .town(state.towns().get(TownId::new(0)).unwrap().faction())
            .unwrap();
        let town_hall = record.building_by_original_id(11).unwrap();
        assert_eq!(
            town_hall.index(),
            TOWN_HALL_INDEX,
            "the replay's `town build 0` index"
        );
        let last = fixture.commands.len() - 1;
        for (i, &(player, build)) in fixture.commands.iter().enumerate() {
            let command = if build {
                GameCommand::Town(TownCommand::Build {
                    town: TownId::new(0),
                    building: town_hall,
                })
            } else {
                GameCommand::EndTurn
            };
            let mut events = Vec::new();
            let actor = Actor::Player(PlayerId::new(player));
            apply(&mut state, &FAITHFUL, actor, command, &mut events).unwrap();
            assert_eq!(state.is_over(), i == last, "{name}: command {i}");
        }
        let (day, why) = fixture.end;
        let winner = matches!(why, EndReason::Goal { .. }).then_some(0);
        assert_eq!(state.day(), day, "{name}");
        assert_eq!(state.result(), Some(GameResult { winner, why }), "{name}");
    }
}

/// The Town Hall's index in the Castle's record: the upgrade replay's `0 town build 0 …`.
const TOWN_HALL_INDEX: usize = 10;
