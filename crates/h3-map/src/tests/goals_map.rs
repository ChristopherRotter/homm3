//! The goal maps committed under `fixtures/maps/` (E10 T10b1a, T10b1b, T10b2; increment 2's design
//! note `E10-design.md` §35): one map, written by [`crate::writer`] with a special condition each
//! (`write_with_conditions`), for a golden replay ended by its goal at the turn's moments
//! (GAM-VIC-004 to -008), at a moment inside play (a build, a flag, a visit's end; GAM-VIC-007,
//! -012, -013, -006), at an event (a hero's defeat, a capture, a monster gone, a town entered;
//! GAM-VIC-009, -010, -011, -014), by a town or a hero lost (GAM-LOS-001, -002) or by the time
//! (GAM-LOS-003). Red (human, Castle) holds a town and Orrin,
//! Blue (the computer's, Rampart) a town and a hero, each on its own team. The test checks that each committed file reads to the
//! map written here, imports with its conditions, and that the replay's commands end the game as
//! the replay does. It rewrites the files when `H3_WRITE_FIXTURES` is set (a change invalidates
//! the replays that name a map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::dwellings::LINES as DWELLINGS;
use super::economy_map::lines::MINES;
use super::play::FAITHFUL;
use super::towns_map::{entrance, town, with_army};
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{AdventureCommand, Pos};
use h3_battle::Command as BattleCommand;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::{
    Actor, Answer, Consent, EndReason, GameCommand, GameResult, GameState, Goal, GoalKind, Loss,
    LossKind, Victory, apply,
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
/// The tile north-east of Orrin where the visit fixtures' object is visited (its entrance, or a
/// pile's tile).
const VISITED: (u8, u8) = (8, 9);
/// Gnolls' template (`Objects.txt`, class 54, subclass 98).
const GNOLLS: &str = "AVWgnll0.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 54 98 2 0";
/// Pikemen (creature 0).
const PIKEMAN: u16 = 0;
/// Blue's Rampart moved so that its entrance is [`VISITED`] (the capture's map).
const BLUES_NEAR: (u8, u8) = (10, 9);
/// The tile below red's Castle's entrance (7, 5), where blue's hero waits (the town's loss).
const BELOW_REDS: (u8, u8) = (7, 6);
/// Orrin's walk north from (7, 10) into red's Castle's entrance (7, 5).
const INTO_REDS: &[(u8, u8)] = &[(7, 9), (7, 8), (7, 7), (7, 6), (7, 5)];
/// A gold pile's template (`Objects.txt`).
const GOLD_PILE: &str = "AVTgold0.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";

/// A step of a fixture's replay.
#[derive(Debug, Clone, Copy)]
enum Step {
    /// The player's End Turn.
    EndTurn(u8),
    /// Red's build of the Town Hall in its Castle (`0 town build 0 10`).
    Build,
    /// Orrin's step onto [`VISITED`] (`0 move 0 8,9,0`), visiting the object there.
    Visit,
    /// A player's hero's walk along a path (`<player> move <hero> <path>`).
    Move {
        player: u8,
        hero: u16,
        path: &'static [(u8, u8)],
    },
    /// A player's battle command (`<player> battle <command>`).
    Battle(u8, BattleCommand),
    /// Red's answer to an offer (`0 answer offer accept|decline`).
    Offer(Consent),
}

/// A goal map: its file, the map's victory and loss, what it changes in [`map`], and its
/// replay's end.
struct Fixture {
    name: &'static str,
    victory: w::Victory,
    loss: w::Loss,
    edit: fn(&mut w::Map),
    /// The commands in turn.
    commands: &'static [Step],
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

fn lost(loss: LossKind) -> EndReason {
    EndReason::Lost { loss, player: RED }
}

/// A condition's position of `tile`, on the surface.
fn pos((x, y): (u8, u8)) -> w::Pos {
    w::Pos { x, y, z: 0 }
}

/// Blue's Adela (object 1) moved to `tile`, with `army` (her type's when empty).
fn adela_to(map: &mut w::Map, tile: (u8, u8), army: &[(u16, u16)]) {
    map.objects[1] = w::MapObject::Hero(with_army(tile, 1, 9, army));
}

/// The fifteen maps and replays (`fixtures/replays/adventure/goal-*-s1`, `loss-*-s1`).
fn fixtures() -> [Fixture; 15] {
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
            commands: &[Step::EndTurn(0)],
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
            commands: &[Step::EndTurn(0)],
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
            commands: &[Step::EndTurn(0), Step::EndTurn(1)],
            end: (2, goal(GoalKind::Resources)),
        },
        // The Town Hall and the Fort: Red's build of the Town Hall meets it (T10b1b: at the
        // build, `town_build_effects` 0x5BF0C9; T10b1a's replay ended at the End Turn after it).
        Fixture {
            name: "e10-goal-upgrade-36.h3m",
            victory: special(w::VictoryGoal::UpgradeTown {
                pos: reds_town(),
                hall: 0,
                castle: 0,
            }),
            loss: w::Loss::Standard,
            edit: |_| (),
            commands: &[Step::Build],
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
            commands: &[Step::EndTurn(0)],
            end: (1, goal(GoalKind::Grail)),
        },
        // One day: Red's day-2 turn start, past it.
        Fixture {
            name: "e10-loss-time-36.h3m",
            victory: w::Victory::Standard,
            loss: w::Loss::TimeExpires { days: 1 },
            edit: |_| (),
            commands: &[Step::EndTurn(0), Step::EndTurn(1)],
            end: (2, EndReason::TimeOut),
        },
        // Red's Guardhouse far off, a neutral one entered north-east of Orrin: its flag meets the
        // goal (T10b1b: `set_dwelling_owner` 0x4C693B).
        Fixture {
            name: "e10-goal-dwellings-36.h3m",
            victory: special(w::VictoryGoal::FlagDwellings),
            loss: w::Loss::Standard,
            edit: |map| {
                let guardhouse = DWELLINGS[0];
                map.objects.push(owned(guardhouse, (20, 20), Some(0)));
                map.objects.push(owned(guardhouse, VISITED, None));
            },
            commands: &[Step::Visit],
            end: (1, goal(GoalKind::Dwellings)),
        },
        // Red's Sawmill far off, a neutral one entered north-east of Orrin: its flag meets the
        // goal (T10b1b: `set_mine_owner` 0x4C6792).
        Fixture {
            name: "e10-goal-mines-36.h3m",
            victory: special(w::VictoryGoal::FlagMines),
            loss: w::Loss::Standard,
            edit: |map| {
                let sawmill = MINES[0];
                map.objects.push(owned(sawmill, (21, 20), Some(0)));
                // A mine is entered one column left of its position.
                let (x, y) = VISITED;
                map.objects.push(owned(sawmill, (x + 1, y), None));
            },
            commands: &[Step::Visit],
            end: (1, goal(GoalKind::Mines)),
        },
        // A pile of 500 gold north-east of Orrin: its visit's end meets the goal on day 1
        // (T10b1b: `visit_and_update` 0x4AAB9C), no End Turn.
        Fixture {
            name: "e10-goal-pickup-36.h3m",
            victory: special(w::VictoryGoal::AccumulateResources {
                resource: 6,
                amount: START_GOLD + 500,
            }),
            loss: w::Loss::Standard,
            edit: |map| {
                map.objects.push(w::MapObject::Pile(w::Pile {
                    tile: VISITED,
                    template: w::ObjectTemplate::from_objects_txt(GOLD_PILE).unwrap(),
                    amount: 500,
                    guards: None,
                }));
            },
            commands: &[Step::Visit],
            end: (1, goal(GoalKind::Resources)),
        },
        // E10 T10b2, the goals and losses of an event. Adela with a Pikeman north-east of Orrin:
        // Orrin attacks, Adela retreats: blue's hero defeated by red (`victory_hero_defeat_test`
        // 0x5F2100).
        Fixture {
            name: "e10-goal-hero-36.h3m",
            victory: special(w::VictoryGoal::DefeatHero { pos: pos(VISITED) }),
            loss: w::Loss::Standard,
            edit: |map| adela_to(map, VISITED, &[(PIKEMAN, 1)]),
            commands: &[
                Step::Visit,
                Step::Battle(0, BattleCommand::Defend),
                Step::Battle(1, BattleCommand::Retreat),
            ],
            end: (1, goal(GoalKind::Hero)),
        },
        // Blue's Rampart, its garrison empty and no visitor, entered north-east of Orrin
        // (`victory_capture_town_met` 0x5F22A0).
        Fixture {
            name: "e10-goal-capture-36.h3m",
            victory: special(w::VictoryGoal::CaptureTown { pos: pos(VISITED) }),
            loss: w::Loss::Standard,
            edit: |map| {
                map.objects[3] = w::MapObject::AnyTown(town(BLUES_NEAR, Some(RAMPART), Some(1)))
            },
            commands: &[Step::Visit],
            end: (1, goal(GoalKind::Capture)),
        },
        // Five Gnolls north-east of Orrin flee from his Archangels: red lets them go
        // (`monster_victory_test` 0x5F2390 from `monster_flee_offer`).
        Fixture {
            name: "e10-goal-monster-36.h3m",
            victory: special(w::VictoryGoal::DefeatMonster { pos: pos(VISITED) }),
            loss: w::Loss::Standard,
            edit: |map| {
                map.objects.push(w::MapObject::Monster(w::Monster {
                    tile: VISITED,
                    template: w::ObjectTemplate::from_objects_txt(GNOLLS).unwrap(),
                    count: 5,
                    disposition: 2,
                    never_flees: false,
                    fixed_count: true,
                    treasure: None,
                }));
            },
            commands: &[Step::Visit, Step::Offer(Consent::Decline)],
            end: (1, goal(GoalKind::Monster)),
        },
        // Orrin carries the Centaur's Axe north into red's Castle (`victory_town_visit_test`
        // 0x5F2860 at the own town's visit).
        Fixture {
            name: "e10-goal-transport-36.h3m",
            victory: special(w::VictoryGoal::TransportArtifact {
                artifact: u8::try_from(AXE).unwrap(),
                pos: reds_town(),
            }),
            loss: w::Loss::Standard,
            edit: |map| {
                if let w::MapObject::Hero(orrin) = &mut map.objects[0] {
                    orrin.artifacts = Some(w::HeroArtifacts {
                        worn: [None; w::ARTIFACT_SLOTS],
                        backpack: vec![AXE],
                    });
                }
            },
            commands: &[Step::Move {
                player: 0,
                hero: 0,
                path: INTO_REDS,
            }],
            end: (1, goal(GoalKind::Transport)),
        },
        // Adela below red's undefended Castle enters it on blue's first turn (`loss_town_test`
        // 0x5F2E40).
        Fixture {
            name: "e10-loss-town-36.h3m",
            victory: w::Victory::Standard,
            loss: w::Loss::LoseTown { pos: reds_town() },
            edit: |map| adela_to(map, BELOW_REDS, &[]),
            commands: &[
                Step::EndTurn(0),
                Step::Move {
                    player: 1,
                    hero: 1,
                    path: &[(7, 5)],
                },
            ],
            end: (1, lost(LossKind::Town)),
        },
        // Orrin attacks Adela north-east of him and retreats: red's hero gone (`loss_hero_test`
        // 0x5F2E10 after the battle).
        Fixture {
            name: "e10-loss-hero-36.h3m",
            victory: w::Victory::Standard,
            loss: w::Loss::LoseHero { pos: pos((7, 10)) },
            edit: |map| adela_to(map, VISITED, &[(PIKEMAN, 1)]),
            commands: &[Step::Visit, Step::Battle(0, BattleCommand::Retreat)],
            end: (1, lost(LossKind::Hero)),
        },
    ]
}

/// An ownable object of the template `line` at `tile`, `owner`'s or neutral.
fn owned(line: &str, tile: (u8, u8), owner: Option<u8>) -> w::MapObject {
    w::MapObject::Owned(w::OwnedObject {
        tile,
        template: w::ObjectTemplate::from_objects_txt(line).unwrap(),
        body: w::OwnedBody::Owner(owner),
    })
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
// covers: GAM-VIC-012, GAM-VIC-013, GAM-VIC-009, GAM-VIC-010, GAM-VIC-011, GAM-VIC-014
// covers: GAM-LOS-001, GAM-LOS-002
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
        let kept = match (state.loss(), fixture.loss) {
            (Loss::Time { days }, w::Loss::TimeExpires { .. }) => days == 1,
            (Loss::Town(town), w::Loss::LoseTown { .. }) => town == TownId::new(0),
            (Loss::Hero(hero), w::Loss::LoseHero { .. }) => hero == Some(HeroId::new(0)),
            (Loss::Standard, w::Loss::Standard) => true,
            _ => false,
        };
        assert!(kept, "{name}: {:?}", state.loss());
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
        // Orrin, the replay's `move 0`.
        let orrin = (state.adventure().heroes().iter())
            .find(|hero| hero.owner == RED)
            .map(|hero| hero.id);
        assert_eq!(orrin, Some(HeroId::new(0)), "{name}");
        let last = fixture.commands.len() - 1;
        for (i, &step) in fixture.commands.iter().enumerate() {
            let (player, command) = match step {
                Step::EndTurn(player) => (player, GameCommand::EndTurn),
                Step::Build => {
                    let building = town_hall;
                    let town = TownId::new(0);
                    (0, GameCommand::Town(TownCommand::Build { town, building }))
                }
                Step::Visit => {
                    let (x, y) = VISITED;
                    let path = vec![Pos::new(x.into(), y.into(), 0)];
                    let hero = HeroId::new(0);
                    (
                        0,
                        GameCommand::Adventure(AdventureCommand::MoveHero { hero, path }),
                    )
                }
                Step::Move { player, hero, path } => {
                    let path = (path.iter())
                        .map(|&(x, y)| Pos::new(x.into(), y.into(), 0))
                        .collect();
                    let hero = HeroId::new(hero);
                    let command = AdventureCommand::MoveHero { hero, path };
                    (player, GameCommand::Adventure(command))
                }
                Step::Battle(player, command) => (player, GameCommand::Battle(command)),
                Step::Offer(consent) => (0, GameCommand::Answer(Answer::Offer(consent))),
            };
            let mut events = Vec::new();
            let actor = Actor::Player(PlayerId::new(player));
            let applied = apply(&mut state, &FAITHFUL, actor, command, &mut events);
            applied.unwrap_or_else(|e| panic!("{name}: command {i}: {e:?}"));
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
