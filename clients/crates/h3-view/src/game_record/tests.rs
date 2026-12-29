use super::*;
use alloc::string::{String, ToString};
use alloc::vec;
use h3_protocol::codec;

use h3_protocol::wire::game::{
    AdventureCommand, Artifact, GameKeyTables, MapIdentity, ObeliskCount,
};
use h3_protocol::wire::{Command, KeyTables, RejectCode, WireU64};

use crate::record::tests::{manifest as battle_manifest, observation};

/// A whole game's manifest with the battle's `battle_manifest` part.
fn game_manifest() -> GameManifest {
    let b = battle_manifest(KeyTables {
        creatures: vec!["base:pikeman".to_string()],
        ..KeyTables::default()
    });
    GameManifest {
        protocol: b.protocol,
        engine: b.engine,
        packs: b.packs,
        profile: b.profile,
        options: b.options,
        ruleset_hash: WireU64(3),
        battle_ruleset_hash: WireU64(4),
        adventure_ruleset_hash: WireU64(5),
        town_ruleset_hash: WireU64(6),
        rng: b.rng,
        hash: b.hash,
        battle_state_hash_version: 7,
        adventure_state_hash_version: 8,
        game_state_hash_version: 9,
        map: MapIdentity {
            content_hash: WireU64(10),
            import_version: 11,
        },
        field: b.field,
        keys: b.keys,
        game_keys: GameKeyTables::default(),
    }
}

fn header() -> GameRecordHeader {
    GameRecordHeader {
        format: RECORD_FORMAT_VERSION,
        game: 4,
        player: 0,
        manifest: game_manifest(),
        first: 1,
    }
}

fn game(messages: Vec<ServerMessage>) -> GameRecord {
    GameRecord {
        header: header(),
        messages,
    }
}

fn text(header: &GameRecordHeader, messages: &[ServerMessage]) -> String {
    let mut lines = vec![codec::encode_text(header)];
    lines.extend(messages.iter().map(codec::encode_text));
    lines.join("\n")
}

fn events(n: u32, events: Vec<GameEvent>) -> ServerMessage {
    ServerMessage::GameEvents { n, events }
}

fn battle(event: Event) -> GameEvent {
    GameEvent::Battle { event }
}

fn snapshot(n: u32, observation: Observation) -> ServerMessage {
    ServerMessage::Snapshot { n, observation }
}

/// The attacker's view of a battle.
fn attacker() -> Observation {
    Observation {
        spectator: false,
        ..observation()
    }
}

const TILE: Pos = Pos {
    x: 15,
    y: 4,
    level: 0,
};

const WON: Outcome = Outcome::Victory {
    side: Side::Attacker,
};

#[test]
fn a_game_s_record_reads_and_is_told_from_a_battle_s() {
    let messages = [ServerMessage::GameEvents {
        n: 1,
        events: Vec::new(),
    }];
    let good = text(&header(), &messages);
    assert!(is_game(&good));
    assert_eq!(parse(&good), Ok(game(messages.to_vec())));
    // A battle's own record, no text and a line that is no message are not a game's.
    let battle = codec::encode_text(&RecordHeader {
        format: RECORD_FORMAT_VERSION,
        game: 1,
        seat: Seat::Spectator,
        manifest: battle_manifest(KeyTables::default()),
        first: 1,
    });
    assert!(!is_game(&battle));
    assert!(matches!(parse(&battle), Err(RecordError::Line(1, _))));
    assert!(!is_game("\n \n"));
    assert_eq!(parse(" \n"), Err(RecordError::Empty));
    assert!(matches!(
        parse(&alloc::format!("{good}\n{{\"Nonsense\":{{}}}}")),
        Err(RecordError::Line(3, _))
    ));
    // Another format or protocol version is refused.
    let mut old = header();
    old.format = 3;
    assert_eq!(parse(&text(&old, &[])), Err(RecordError::Format(3)));
    let mut other = header();
    other.manifest.protocol = 1;
    assert_eq!(parse(&text(&other, &[])), Err(RecordError::Protocol(1)));
}

#[test]
fn the_battle_s_manifest_is_the_game_s_battle_part() {
    let game = game_manifest();
    let m = manifest(&game);
    assert_eq!(
        (
            m.ruleset_hash,
            m.battle_ruleset_hash,
            m.battle_state_hash_version
        ),
        (WireU64(3), WireU64(4), 7)
    );
    assert_eq!(
        (m.keys, m.field, m.profile),
        (game.keys, game.field, game.profile)
    );
}

/// The shape of a golden replay's (`sea-deck-monster-s1`, player 0): the adventure before, the
/// battle's start in the command's events, its snapshot, its turns, commands and events, its end
/// with the adventure's events after it, and the adventure again.
#[test]
fn a_battle_comes_out_as_a_seat_s_record_of_it() {
    let turn = Event::TurnStarted { stack: 0 };
    let wait = Event::Waited { stack: 0 };
    let end = Event::BattleEnded { result: WON };
    let wait_command = Command::Wait {};
    let mut later = attacker();
    later.round = 2;
    let adventure = GameEvent::TurnEnded { player: 0 };
    let messages = vec![
        ServerMessage::GameTurn {
            n: 1,
            legal: vec![GameCommand::EndTurn {}],
            castable: Vec::new(),
        },
        // Before the battle: no battle's.
        events(2, vec![battle(wait.clone()), adventure.clone()]),
        events(
            3,
            vec![
                adventure.clone(),
                GameEvent::BattleStarted {
                    heroes: [Some(0), None],
                    tile: TILE,
                    hidden: false,
                },
                battle(turn.clone()),
            ],
        ),
        snapshot(4, attacker()),
        ServerMessage::GameTurn {
            n: 5,
            legal: vec![
                GameCommand::Battle {
                    command: wait_command,
                },
                GameCommand::EndTurn {},
            ],
            castable: vec![7],
        },
        ServerMessage::GameRejected {
            n: 6,
            seq: 1,
            code: GameReject::Battle {
                code: RejectCode::NotYourTurn,
            },
        },
        // Not the battle's: left out.
        ServerMessage::GameRejected {
            n: 7,
            seq: 2,
            code: GameReject::NoBattle {},
        },
        ServerMessage::GameAccepted {
            n: 8,
            seq: 3,
            command: GameCommand::Battle {
                command: wait_command,
            },
        },
        events(9, vec![battle(wait.clone()), battle(turn.clone())]),
        // A turn without a battle command, a message without the battle's events, an adventure
        // command's acceptance: none in the battle's record.
        ServerMessage::GameTurn {
            n: 10,
            legal: vec![GameCommand::EndTurn {}],
            castable: Vec::new(),
        },
        events(11, vec![adventure.clone()]),
        ServerMessage::GameAccepted {
            n: 12,
            seq: 4,
            command: GameCommand::EndTurn {},
        },
        snapshot(13, later.clone()),
        events(
            14,
            vec![
                battle(wait.clone()),
                battle(end.clone()),
                GameEvent::BattleEnded {
                    heroes: [Some(0), None],
                    result: WON,
                },
                adventure.clone(),
            ],
        ),
        // After it: the adventure's, and a turn's battle command (none open) left out.
        ServerMessage::GameTurn {
            n: 15,
            legal: vec![GameCommand::Battle {
                command: wait_command,
            }],
            castable: Vec::new(),
        },
        ServerMessage::GameAccepted {
            n: 16,
            seq: 5,
            command: GameCommand::Battle {
                command: wait_command,
            },
        },
        ServerMessage::GameRejected {
            n: 17,
            seq: 6,
            code: GameReject::Battle {
                code: RejectCode::BattleOver,
            },
        },
        ServerMessage::GameAccepted {
            n: 18,
            seq: 7,
            command: GameCommand::Adventure {
                command: AdventureCommand::Revisit { hero: 0 },
            },
        },
    ];
    let battles = game(messages).battles();
    assert_eq!(battles.len(), 1);
    let GameBattle { record, at, .. } = &battles[0];
    assert_eq!(
        *at,
        InGame {
            heroes: [Some(0), None],
            tile: Some(TILE),
            opened: 4,
            ended: Some((14, WON)),
        }
    );
    assert_eq!(
        record.header,
        RecordHeader {
            format: RECORD_FORMAT_VERSION,
            game: 4,
            seat: Seat::Attacker,
            manifest: manifest(&game_manifest()),
            first: 1,
        }
    );
    let expected = vec![
        snapshot(1, attacker()),
        ServerMessage::Events {
            n: 2,
            events: vec![turn.clone()],
        },
        ServerMessage::YourTurn {
            n: 3,
            legal: vec![wait_command],
            castable: vec![7],
        },
        ServerMessage::Rejected {
            n: 4,
            seq: 1,
            code: RejectCode::NotYourTurn,
        },
        ServerMessage::Accepted {
            n: 5,
            seq: 3,
            command: wait_command,
        },
        ServerMessage::Events {
            n: 6,
            events: vec![wait.clone(), turn.clone()],
        },
        snapshot(7, later),
        ServerMessage::Events {
            n: 8,
            events: vec![wait, end],
        },
        ServerMessage::GameEnded { n: 9, result: WON },
    ];
    assert_eq!(record.messages, expected);
    // As a record of its own: the start's events are its opening, one command after it.
    assert_eq!(record.opening(), Some(&[turn][..]));
    assert_eq!(record.commands().count(), 2);
}

#[test]
fn a_start_is_its_snapshot_s_only_when_right_before_it() {
    // A start the next message is not a snapshot of (another player's battle) is dropped: the
    // later snapshot's battle has no start known. Its viewer the defender.
    let mut defender = attacker();
    defender.viewer = Side::Defender;
    let started = GameEvent::BattleStarted {
        heroes: [Some(1), Some(2)],
        tile: TILE,
        hidden: false,
    };
    let battles = game(vec![
        events(1, vec![started.clone(), battle(Event::Waited { stack: 1 })]),
        events(2, Vec::new()),
        snapshot(3, defender),
    ])
    .battles();
    assert_eq!(battles.len(), 1);
    assert_eq!(battles[0].record.header.seat, Seat::Defender);
    assert_eq!(
        battles[0].at,
        InGame {
            heroes: [None, None],
            tile: None,
            opened: 3,
            ended: None,
        }
    );
    // Its snapshot alone: a battle the record ends in.
    assert_eq!(battles[0].record.messages.len(), 1);
}

#[test]
fn a_battle_may_end_in_the_message_that_starts_it() {
    // Its end in its start's message: the snapshot after it opens and ends the battle; a
    // spectator's snapshot makes the record a spectator's. An end with no battle (another's)
    // changes nothing.
    let other = GameEvent::BattleEnded {
        heroes: [None, None],
        result: Outcome::Draw {},
    };
    let battles = game(vec![
        events(1, vec![other]),
        events(
            2,
            vec![
                GameEvent::BattleStarted {
                    heroes: [Some(0), None],
                    tile: TILE,
                    hidden: false,
                },
                battle(Event::TurnStarted { stack: 0 }),
                GameEvent::BattleEnded {
                    heroes: [Some(0), None],
                    result: WON,
                },
            ],
        ),
        snapshot(3, observation()),
    ])
    .battles();
    assert_eq!(battles.len(), 1);
    let GameBattle { record, at, .. } = &battles[0];
    assert_eq!(record.header.seat, Seat::Spectator);
    assert_eq!((at.opened, at.ended), (3, Some((2, WON))));
    assert_eq!(record.messages.len(), 3);
    assert!(matches!(
        record.messages[2],
        ServerMessage::GameEnded { n: 3, result: WON }
    ));
}

#[test]
fn a_start_while_a_battle_is_open_ends_that_one_unended() {
    let started = |hero| GameEvent::BattleStarted {
        heroes: [Some(hero), None],
        tile: TILE,
        hidden: false,
    };
    let battles = game(vec![
        events(1, vec![started(0)]),
        snapshot(2, attacker()),
        events(3, vec![started(1), battle(Event::TurnStarted { stack: 4 })]),
        snapshot(4, attacker()),
    ])
    .battles();
    assert_eq!(battles.len(), 2);
    assert_eq!(
        (battles[0].at.heroes, battles[0].at.ended),
        ([Some(0), None], None)
    );
    assert_eq!(battles[0].record.messages.len(), 1);
    assert_eq!(
        (battles[1].at.heroes, battles[1].at.opened),
        ([Some(1), None], 4)
    );
    assert_eq!(
        battles[1].record.opening(),
        Some(&[Event::TurnStarted { stack: 4 }][..])
    );
}

/// The whole game as the player sees it (`GameSnapshot`), its battle `battle`.
fn game_snapshot(n: u32, battle: Option<Observation>) -> ServerMessage {
    use h3_protocol::wire::game::{
        Adventure, Conditions, GameObservation, HeroLooks, Loss, Month, Victory, Week,
    };
    let adventure = Adventure {
        pictures: Default::default(),
        viewer: 0,
        width: 0,
        height: 0,
        levels: 1,
        stride: 0,
        explored: Vec::new(),
        fringe: Vec::new(),
        palette: Vec::new(),
        tiles: Vec::new(),
        heroes: Vec::new(),
        objects: Vec::new(),
        bought: Vec::new(),
        keys: 0,
        known: Vec::new(),
        boats: Vec::new(),
        kinds: Vec::new(),
        garrison_heroes: Vec::new(),
    };
    ServerMessage::GameSnapshot {
        n,
        observation: GameObservation {
            trade: None,
            viewer: 0,
            day: 1,
            month: Month::Normal {},
            week: Week::Normal {},
            month_name: None,
            week_name: None,
            players: Vec::new(),
            turn_group: vec![0],
            treasury: Vec::new(),
            events_today: Vec::new(),
            decision: None,
            heroes: Vec::new(),
            hero_looks: HeroLooks::default(),
            hero_list: Vec::new(),
            town_list: Vec::new(),
            adventure,
            towns: Vec::new(),
            town_list: Vec::new(),
            garrisons: Vec::new(),
            tavern: [None, None],
            battle,
            days_without_town: None,
            quick_combat: false,
            bonus_artifact: None,
            result: None,
            conditions: Conditions {
                victory: Victory::Standard {},
                loss: Loss::Standard {},
            },
            score: None,
            end_town: None,
            obelisks: ObeliskCount::default(),
            quests: Vec::new(),
        },
    }
}

#[test]
fn a_battle_open_when_the_messages_begin_opens_at_the_game_s_snapshot() {
    // E17 M7 T4 (R3-1): a game restored mid-battle (`GameSession::restore`, its record begun
    // again): the game's snapshot holds the player's battle, whose own snapshot the game holds
    // back until it ends; then its turn, its events, its end. The battle opens at the game's
    // snapshot, its start unknown. A game's snapshot without a battle opens none.
    let wait = Command::Wait {};
    let waited = Event::Waited { stack: 0 };
    let end = Event::BattleEnded { result: WON };
    let messages = vec![
        game_snapshot(1, Some(attacker())),
        ServerMessage::GameTurn {
            n: 2,
            legal: vec![GameCommand::Battle { command: wait }],
            castable: Vec::new(),
        },
        events(
            3,
            vec![
                battle(waited.clone()),
                battle(end.clone()),
                GameEvent::BattleEnded {
                    heroes: [Some(0), None],
                    result: WON,
                },
            ],
        ),
        game_snapshot(4, None),
    ];
    let battles = game(messages).battles();
    assert_eq!(battles.len(), 1);
    assert_eq!(
        battles[0].at,
        InGame {
            heroes: [None, None],
            tile: None,
            opened: 1,
            ended: Some((3, WON)),
        }
    );
    assert_eq!(
        battles[0].record.messages,
        vec![
            snapshot(1, attacker()),
            ServerMessage::YourTurn {
                n: 2,
                legal: vec![wait],
                castable: Vec::new(),
            },
            ServerMessage::Events {
                n: 3,
                events: vec![waited, end],
            },
            ServerMessage::GameEnded { n: 4, result: WON },
        ]
    );
    // A game's snapshot while a battle is open is a later snapshot of it.
    let mut later = attacker();
    later.round = 2;
    let battles = game(vec![
        game_snapshot(1, Some(attacker())),
        game_snapshot(2, Some(later.clone())),
    ])
    .battles();
    assert_eq!(battles.len(), 1);
    assert_eq!(
        battles[0].record.messages,
        vec![snapshot(1, attacker()), snapshot(2, later)]
    );
}

#[test]
fn a_snapshot_right_after_a_battle_s_end_is_that_battle_s_last() {
    // E17 M7 T4 (R3-6; protocol v43): the game sends the battle as it ended after the
    // message that ended it: it goes before the battle's `GameEnded`, as a seat's record holds
    // it, so the record's end shows it (Eagle Eye's picks). A snapshot after another start, or
    // later than right after the end, opens a battle as before.
    let started = |hero| GameEvent::BattleStarted {
        heroes: [Some(hero), None],
        tile: TILE,
        hidden: false,
    };
    let ended = GameEvent::BattleEnded {
        heroes: [Some(0), None],
        result: WON,
    };
    let end = Event::BattleEnded { result: WON };
    let mut last = attacker();
    last.round = 3;
    let battles = game(vec![
        events(1, vec![started(0)]),
        snapshot(2, attacker()),
        events(3, vec![battle(end.clone()), ended.clone()]),
        snapshot(4, last.clone()),
        events(5, vec![started(1)]),
        snapshot(6, attacker()),
        // An end and another start in one message: the snapshot is the next battle's opening.
        events(7, vec![ended.clone(), started(2)]),
        snapshot(8, attacker()),
        events(9, vec![ended]),
        events(10, Vec::new()),
        snapshot(11, last.clone()),
    ])
    .battles();
    assert_eq!(battles.len(), 4);
    assert_eq!(
        battles[0].record.messages,
        vec![
            snapshot(1, attacker()),
            ServerMessage::Events {
                n: 2,
                events: vec![end],
            },
            snapshot(3, last.clone()),
            ServerMessage::GameEnded { n: 4, result: WON },
        ]
    );
    assert_eq!(battles[0].at.ended, Some((3, WON)));
    assert_eq!(battles[0].record.ended(), Some(&last));
    assert_eq!(battles[1].record.messages.len(), 2);
    assert_eq!(
        (battles[2].at.heroes, battles[2].at.opened),
        ([Some(2), None], 8)
    );
    assert_eq!(
        (battles[3].at.heroes, battles[3].at.opened),
        ([None, None], 11)
    );
}

#[test]
fn the_battles_done_before_the_one_opened_last_may_be_dropped() {
    // E17 M7 T4 (R3-3): a live seat follows the battle opened last alone; the battles done before
    // it go, their count kept.
    let started = GameEvent::BattleStarted {
        heroes: [Some(2), None],
        tile: TILE,
        hidden: false,
    };
    let ended = GameEvent::BattleEnded {
        heroes: [Some(2), None],
        result: WON,
    };
    let mut battles = Battles::new(&header());
    battles.keep_last();
    assert_eq!((battles.opened(), battles.last()), (0, None));
    // A battle opened from the game's message `n`, ended in `n + 2` if `end`.
    let battle = |battles: &mut Battles, n: u32, end: bool| {
        let mut messages = vec![
            events(n, vec![started.clone()]),
            snapshot(n + 1, attacker()),
        ];
        if end {
            messages.push(events(n + 2, vec![ended.clone()]));
        }
        for message in &messages {
            battles.read(message);
        }
    };
    // One done, the last opened: kept.
    battle(&mut battles, 1, true);
    battles.keep_last();
    assert_eq!(battles.opened(), 1);
    assert_eq!(battles.last().map(|b| b.at.opened), Some(2));
    // One open: the one done goes.
    battle(&mut battles, 4, false);
    assert_eq!(battles.last(), battles.open());
    battles.keep_last();
    assert_eq!(battles.opened(), 2);
    assert_eq!(battles.get(0), None);
    assert_eq!(battles.get(1).map(|b| b.at.opened), Some(5));
    // Two done: the earlier goes.
    battles.read(&events(6, vec![ended.clone()]));
    battle(&mut battles, 7, true);
    battles.keep_last();
    assert_eq!((battles.opened(), battles.get(1)), (3, None));
    assert_eq!(battles.last().map(|b| b.at.opened), Some(8));
    assert_eq!(battles.finish().len(), 1);
}

#[test]
fn the_battles_read_one_message_at_a_time_as_a_record_s_all() {
    // E17 M7 T3b2: a host's game hands its player's messages over as they come; the battle
    // opened `k`-th is the one the record's battles give, open until it ends.
    let started = GameEvent::BattleStarted {
        heroes: [Some(2), None],
        tile: TILE,
        hidden: false,
    };
    let ended = GameEvent::BattleEnded {
        heroes: [Some(2), None],
        result: WON,
    };
    let messages = vec![
        events(1, vec![started.clone()]),
        snapshot(2, attacker()),
        events(3, vec![battle(Event::Waited { stack: 0 }), ended]),
        events(4, vec![started]),
        snapshot(5, attacker()),
    ];
    let mut battles = Battles::new(&header());
    assert_eq!(
        (battles.opened(), battles.get(0), battles.open()),
        (0, None, None)
    );
    battles.read(&messages[0]);
    assert_eq!(battles.opened(), 0);
    battles.read(&messages[1]);
    assert_eq!(battles.opened(), 1);
    assert_eq!(battles.get(0), battles.open());
    assert_eq!(battles.get(0).map(|b| b.at.opened), Some(2));
    battles.read(&messages[2]);
    assert_eq!((battles.opened(), battles.open()), (1, None));
    assert_eq!(battles.get(0).and_then(|b| b.at.ended), Some((3, WON)));
    for message in &messages[3..] {
        battles.read(message);
    }
    assert_eq!(battles.opened(), 2);
    assert_eq!(battles.get(1).map(|b| b.at.opened), Some(5));
    assert_eq!(battles.get(2), None);
    assert_eq!(battles.clone().finish(), game(messages).battles());
}

#[test]
fn the_winner_s_hero_s_artifacts_told_after_the_end_are_the_captured() {
    // GAM-BAT-004, HER-ART-004: after the battle's end the winner's owner is told each artifact its
    // hero took of the hero it beat, in the message that ended it.
    let gained = |hero, artifact| GameEvent::HeroChanged {
        player: 0,
        hero,
        change: HeroChange::AddArtifact {
            artifact: Artifact {
                artifact,
                spell: None,
            },
        },
    };
    let after = vec![
        gained(0, 3),
        GameEvent::HeroChanged {
            player: 0,
            hero: 0,
            change: HeroChange::GainExperience { amount: 500 },
        },
        gained(0, 93),
        gained(5, 7),
        gained(0, 12),
    ];
    let started = |heroes| GameEvent::BattleStarted {
        heroes,
        tile: TILE,
        hidden: false,
    };
    let captured = |heroes, result, within: bool| {
        let mut end = vec![gained(0, 1), GameEvent::BattleEnded { heroes, result }];
        end.extend(after.clone());
        let messages = if within {
            end.insert(0, started(heroes));
            vec![events(1, end), snapshot(2, attacker())]
        } else {
            let start = events(1, vec![started(heroes)]);
            vec![start, snapshot(2, attacker()), events(3, end)]
        };
        game(messages).battles()[0].captured.clone()
    };
    let heroes = [Some(0), Some(5)];
    for within in [false, true] {
        assert_eq!(captured(heroes, WON, within), [3, 93, 12]);
        let lost = Outcome::Victory {
            side: Side::Defender,
        };
        assert_eq!(captured(heroes, lost, within), [7]);
        // A side without a hero (a bank's reward), a retreat: nothing captured.
        assert!(captured([Some(0), None], WON, within).is_empty());
        let left = Outcome::Retreat {
            side: Side::Defender,
        };
        assert!(captured(heroes, left, within).is_empty());
    }
}
