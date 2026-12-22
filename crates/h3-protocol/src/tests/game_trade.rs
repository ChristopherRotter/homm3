//! A trade over connections (GAM-TEM-005, v159; E24 M6 T9, `docs/epics/E24-design-m6.md` §6.61):
//! allied humans' heroes meet, both seats are told it and what either moves, the seat that acts
//! alone moves, whosever turn it is; the commands of the seat out of its turn are numbered,
//! journaled, counted and re-run as any.

use std::vec;
use std::vec::Vec;

use h3_contracts::PlayerId;
use h3_game::{GameHeroSetup, GameSetup, HeroArmy, HeroArtifactsSetup, PlayerSetup};
use h3_heroes::{ArtifactInstance, wearing};
use h3_kernel::handle::Handle;

use super::game_seats::{MAP, OPTIONS, join, send, to, token};
use super::game_session::duel;
use crate::map::game::manifest;
use crate::session::ConnId;
use crate::session::game::{CommandBounds, GameEntry, GameOptions, GameSession};
use crate::wire::game::{
    AdventureCommand, Answer, ArtifactAt, ArtifactPlace, GameCommand, GameEvent, GameReject,
    HeroChange, Manage, ManageReject, Pos, Trade,
};
use crate::wire::{ClientMessage, ServerMessage};

const RED: ConnId = ConnId(1);
const BLUE: ConnId = ConnId(2);
const PASS: GameCommand = GameCommand::Manage {
    manage: Manage::Pass {},
};

/// The duel's two on one team, blue's hero, two artifacts in its backpack, beside red's at `by`, and a computer's far hero, so
/// that the game goes on.
fn allies(setup: &GameSetup, by: (i32, i32)) -> GameSetup {
    let mut setup = setup.clone();
    let at = setup.heroes[0].pos;
    let near = |v: u8, d: i32| u8::try_from(i32::from(v) + d).unwrap();
    let far = setup.heroes[1].clone();
    setup.players[1].team = setup.players[0].team;
    setup.players.push(PlayerSetup {
        colour: 7,
        team: setup.players[0].team + 1,
        human: false,
        ..setup.players[0]
    });
    let carried = [7, 37].map(|artifact| ArtifactInstance::from(Handle::from_raw(artifact)));
    setup.heroes[1].details.artifacts = Some(HeroArtifactsSetup {
        worn: wearing(duel().0.core(), &[]),
        backpack: carried.to_vec(),
    });
    setup.heroes[1].pos = h3_adventure::Pos::new(near(at.x, by.0), near(at.y, by.1), at.level);
    setup.heroes.push(GameHeroSetup {
        hero_type: None,
        owner: PlayerId::new(2),
        army: HeroArmy::Starting,
        ..far
    });
    setup
}

/// A game of `options` on [`allies`]' setup, both seats held, and the tile of blue's hero.
fn seated(options: GameOptions) -> (GameSession<'static>, GameSetup) {
    let (rules, setup) = duel();
    let around = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1)];
    let (mut session, setup) = around
        .into_iter()
        .find_map(|by| {
            let setup = allies(&setup, by);
            GameSession::new(rules, &setup, 3, manifest(rules, MAP), options, token)
                .ok()
                .map(|session| (session, setup))
        })
        .unwrap();
    send(&mut session, RED, join(0, None));
    send(&mut session, BLUE, join(1, None));
    assert!(session.started() && session.state().is_networked());
    (session, setup)
}

const fn command(seq: u32, command: GameCommand) -> ClientMessage {
    ClientMessage::GameCommand { seq, command }
}

/// Red's hero steps onto blue's.
fn step(setup: &GameSetup) -> GameCommand {
    let at = setup.heroes[1].pos;
    GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: 0,
            path: vec![Pos {
                x: at.x.into(),
                y: at.y.into(),
                level: at.level,
            }],
        },
    }
}

/// The events `conn` is told in `out`.
fn events(out: &[crate::session::Outbound], conn: ConnId) -> Vec<GameEvent> {
    to(out, conn)
        .into_iter()
        .filter_map(|message| match message {
            ServerMessage::GameEvents { events, .. } => Some(events),
            _ => None,
        })
        .flatten()
        .collect()
}

/// Blue's hero's first carried artifact to its backpack's end.
const fn moved() -> GameCommand {
    const fn at(index: u16) -> ArtifactAt {
        ArtifactAt {
            hero: 1,
            place: ArtifactPlace::Backpack { index },
        }
    }
    GameCommand::Manage {
        manage: Manage::Artifact {
            from: at(0),
            to: at(2),
        },
    }
}

#[test]
fn a_trade_is_told_both_seats_and_moved_by_the_one_that_acts() {
    let (mut s, setup) = seated(OPTIONS);
    let rejected = |out: &[crate::session::Outbound], conn| {
        to(out, conn).into_iter().find_map(|message| match message {
            ServerMessage::GameRejected { code, .. } => Some(code),
            _ => None,
        })
    };
    let not_acting = GameReject::Manage {
        error: ManageReject::NotActing {},
    };
    let out = send(&mut s, RED, command(1, step(&setup)));
    let trade = |visited| Trade {
        heroes: [0, 1],
        players: [0, 1],
        visited,
    };
    let opened = |player| GameEvent::TradeOpened {
        player,
        trade: trade(false),
    };
    for (conn, player, other) in [(RED, 0, 1), (BLUE, 1, 0)] {
        let told = events(&out, conn);
        assert!(told.contains(&opened(player)), "{told:?}");
        assert!(told.iter().any(|event| matches!(event,
            GameEvent::MeetingPartSeen { hero, .. } if *hero == other)));
        // The other's hero's facts follow.
        assert!(to(&out, conn).iter().any(|message| matches!(message,
            ServerMessage::GameFacts { facts, .. } if facts.iter().any(|f| f.hero == other))));
    }
    // Blue, whose turn it is not, waits; the action passed, it moves its own and red waits.
    let out = send(&mut s, BLUE, command(1, PASS));
    assert_eq!(rejected(&out, BLUE), Some(not_acting.clone()));
    let out = send(&mut s, RED, command(2, PASS));
    for (conn, player) in [(RED, 0), (BLUE, 1)] {
        let passed = GameEvent::TradePassed {
            player,
            visited: true,
        };
        assert_eq!(events(&out, conn), [passed]);
    }
    let out = send(&mut s, RED, command(3, PASS));
    assert_eq!(rejected(&out, RED), Some(not_acting));
    let out = send(&mut s, BLUE, command(1, moved()));
    assert_eq!(rejected(&out, BLUE), None);
    let changes = |conn| -> Vec<(u16, HeroChange)> {
        (events(&out, conn).into_iter())
            .filter_map(|event| match event {
                GameEvent::HeroChanged { hero, change, .. } => Some((hero, change)),
                _ => None,
            })
            .collect()
    };
    assert!(!changes(BLUE).is_empty());
    assert_eq!(changes(RED), changes(BLUE));
    // Red closes it: both told.
    let close = GameCommand::Answer {
        answer: Answer::Close {},
    };
    let out = send(&mut s, RED, command(3, close));
    for (conn, player) in [(RED, 0), (BLUE, 1)] {
        assert!(events(&out, conn).contains(&GameEvent::TradeClosed { player }));
    }
    // Restored from its journal: the same game, blue's numbered commands among red's.
    let entries: Vec<GameEntry> = s.drain_entries().collect();
    let blues = entries.iter().filter(
        |entry| matches!(entry, GameEntry::Numbered(player, 1, _) if *player == PlayerId::new(1)),
    );
    assert_eq!(blues.count(), 1);
    let (rules, _) = duel();
    let back = GameSession::reopen(
        rules,
        &setup,
        3,
        manifest(rules, MAP),
        OPTIONS,
        token,
        &entries,
    )
    .unwrap();
    assert_eq!(back.state().state_hash(), s.state().state_hash());
}

#[test]
fn a_seat_out_of_its_turn_gives_a_bounded_number_of_commands_in_a_trade() {
    let commands = CommandBounds {
        per_turn: 3,
        ..CommandBounds::NONE
    };
    let (mut s, setup) = seated(GameOptions {
        commands,
        ..OPTIONS
    });
    send(&mut s, RED, command(1, step(&setup)));
    send(&mut s, RED, command(2, PASS));
    for seq in 1..=3 {
        send(&mut s, BLUE, command(seq, moved()));
    }
    let out = send(&mut s, BLUE, command(4, PASS));
    let limited = to(&out, BLUE).into_iter().any(|message| {
        matches!(
            message,
            ServerMessage::GameRejected {
                code: GameReject::TurnLimit {},
                ..
            }
        )
    });
    assert!(limited, "{out:?}");
}
