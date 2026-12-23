//! A trade over connections (GAM-TEM-005, v161; E24 M6 T9, `docs/epics/E24-design-m6.md` §6.61):
//! allied humans' heroes meet, both seats are told it and what either moves, the seat that acts
//! alone moves, whosever turn it is; the commands of the seat out of its turn are numbered,
//! journaled, counted and re-run as any. What the acting seat says it holds on its cursor (v166) is
//! told to the other alone, checked, and is nothing of the game's.

use std::vec;
use std::vec::Vec;

use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_game::{GameHeroSetup, GameSetup, HeroArmy, HeroArtifactsSetup, PlayerSetup};
use h3_heroes::{ArtifactInstance, wearing};
use h3_kernel::handle::Handle;

use super::game_seats::{MAP, OPTIONS, join, send, to, token};
use super::game_session::duel;
use crate::map::game::manifest;
use crate::session::game::{CommandBounds, GameEntry, GameOptions, GameSession, Spectators};
use crate::session::{ConnId, Outbound};
use crate::wire::game::{
    AdventureCommand, Answer, ArmyCommand, ArmyRef, ArmyReject, ArmySlot, ArtifactAt,
    ArtifactPlace, GameCommand, GameEvent, GameReject, HeldStep, HeroChange, Manage, ManageReject,
    Pos, Trade,
};
use crate::wire::{ClientMessage, ServerMessage};

const RED: ConnId = ConnId(1);
const BLUE: ConnId = ConnId(2);
const PASS: GameCommand = GameCommand::Manage {
    manage: Manage::Pass {},
};

const fn stack(slot: u8, creature: u16, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature: Handle::from_raw(creature),
        count,
    }
}

const fn pikemen(slot: u8, count: u32) -> ArmyStack {
    stack(slot, 0, count)
}

const fn archers(slot: u8, count: u32) -> ArmyStack {
    stack(slot, 2, count)
}

/// The duel's two on one team, blue's hero, a sword worn, two artifacts in its backpack and three Pikemen and two
/// Archers in its army, beside red's, of seven Archers, at `by`, and a computer's far hero, so that
/// the game goes on.
fn allies(setup: &GameSetup, by: (i32, i32)) -> GameSetup {
    let mut setup = setup.clone();
    let at = setup.heroes[0].pos;
    let near = |v: u16, d: i32| u16::try_from(i32::from(v) + d).unwrap();
    let far = setup.heroes[1].clone();
    setup.players[1].team = setup.players[0].team;
    setup.players.push(PlayerSetup {
        colour: 7,
        team: setup.players[0].team + 1,
        human: false,
        ..setup.players[0]
    });
    let [sword, axe, other] =
        [8, 7, 37].map(|artifact| ArtifactInstance::from(Handle::from_raw(artifact)));
    setup.heroes[1].details.artifacts = Some(HeroArtifactsSetup {
        worn: wearing(duel().0.core(), &[sword]),
        backpack: vec![axe, other],
    });
    setup.heroes[0].army = HeroArmy::Custom(vec![archers(0, 7)]);
    setup.heroes[1].army = HeroArmy::Custom(vec![pikemen(0, 3), archers(1, 2)]);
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
                x: at.x,
                y: at.y,
                level: at.level,
            }],
        },
    }
}

/// The events `conn` is told in `out`.
fn events(out: &[Outbound], conn: ConnId) -> Vec<GameEvent> {
    to(out, conn)
        .into_iter()
        .filter_map(|message| match message {
            ServerMessage::GameEvents { events, .. } => Some(events),
            _ => None,
        })
        .flatten()
        .collect()
}

/// How many slots changed of the two heroes' armies `conn` is told in `out`.
fn stacks(out: &[Outbound], conn: ConnId) -> usize {
    let told = events(out, conn).into_iter();
    told.filter(|event| matches!(event, GameEvent::StackChanged { .. }))
        .count()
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
            to: at(1),
        },
    }
}

#[test]
fn a_trade_is_told_both_seats_and_moved_by_the_one_that_acts() {
    let (mut s, setup) = seated(OPTIONS);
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
    assert_eq!(refusal(&out, BLUE), Some(not_acting));
    let out = send(&mut s, RED, command(2, PASS));
    for (conn, player) in [(RED, 0), (BLUE, 1)] {
        let passed = GameEvent::TradePassed {
            player,
            visited: true,
        };
        assert_eq!(events(&out, conn), [passed]);
    }
    let out = send(&mut s, RED, command(3, PASS));
    assert_eq!(refusal(&out, RED), Some(not_acting));
    let out = send(&mut s, BLUE, command(1, moved()));
    assert_eq!(refusal(&out, BLUE), None);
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

/// The refusal `conn` is told in `out`, if any.
fn refusal(out: &[Outbound], conn: ConnId) -> Option<GameReject> {
    to(out, conn).into_iter().find_map(|message| match message {
        ServerMessage::GameRejected { code, .. } => Some(code),
        _ => None,
    })
}

const fn slot((hero, slot): (u16, u8)) -> ArmySlot {
    ArmySlot {
        army: ArmyRef::Hero { hero },
        slot,
    }
}

/// A stack moved from a hero's slot to a hero's slot.
const fn moves(from: (u16, u8), to: (u16, u8)) -> GameCommand {
    GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Move {
                from: slot(from),
                to: slot(to),
            },
        },
    }
}

/// `count` of a stack split from a hero's slot onto another's.
const fn split(from: (u16, u8), to: (u16, u8), count: u32) -> GameCommand {
    GameCommand::Manage {
        manage: Manage::Army {
            command: ArmyCommand::Split {
                from: slot(from),
                to: slot(to),
                count,
            },
        },
    }
}

#[test]
fn the_visited_seat_gives_its_stacks_and_hands_the_action_back() {
    let (mut s, setup) = seated(OPTIONS);
    let army = |s: &GameSession<'_>, hero| {
        let hero = s.state().adventure().hero(HeroId::new(hero)).unwrap();
        hero.army.to_vec()
    };
    // `command` by `conn`, refused, the state untouched and the other seat told nothing.
    let refused = |s: &mut GameSession<'_>, (conn, seq): (ConnId, u32), given: GameCommand| {
        let before = s.state().state_hash();
        let out = send(s, conn, command(seq, given));
        let other = if conn == RED { BLUE } else { RED };
        assert_eq!((events(&out, other), events(&out, conn)), (vec![], vec![]));
        assert_eq!(s.state().state_hash(), before);
        refusal(&out, conn).unwrap()
    };
    let taken = |s: &mut GameSession<'_>, (conn, seq): (ConnId, u32), given: GameCommand| {
        let out = send(s, conn, command(seq, given));
        assert_eq!(refusal(&out, conn), None);
        out
    };
    let (red, blue) = (0, 1);
    let not_acting = GameReject::Manage {
        error: ManageReject::NotActing {},
    };
    let ally = GameReject::AllyHero { hero: red };
    taken(&mut s, (RED, 1), step(&setup));
    // Blue without the action.
    let merge = moves((blue, 1), (red, 0));
    let why = refused(&mut s, (BLUE, 1), merge.clone());
    assert_eq!(why, not_acting);
    // With it: its Archers onto red's, its Pikemen in part, never its last stack, nothing taken.
    taken(&mut s, (RED, 2), PASS);
    let out = taken(&mut s, (BLUE, 1), merge);
    assert_eq!([RED, BLUE].map(|conn| stacks(&out, conn)), [2, 2]);
    assert_eq!(army(&s, red), [archers(0, 9)]);
    assert_eq!(army(&s, blue), [pikemen(0, 3)]);
    let why = refused(&mut s, (BLUE, 2), moves((blue, 0), (red, 5)));
    let last = GameReject::Manage {
        error: ManageReject::Army {
            error: ArmyReject::LastStack {},
        },
    };
    assert_eq!(why, last);
    let why = refused(&mut s, (BLUE, 2), moves((red, 0), (blue, 4)));
    assert_eq!(why, ally);
    taken(&mut s, (BLUE, 2), split((blue, 0), (red, 6), 1));
    assert_eq!(army(&s, red), [archers(0, 9), pikemen(6, 1)]);
    // Handed back, red fills its army; blue finds no room in it.
    taken(&mut s, (BLUE, 3), PASS);
    for at in 1..=5 {
        taken(
            &mut s,
            (RED, 2 + u32::from(at)),
            split((red, 0), (red, at), 1),
        );
    }
    taken(&mut s, (RED, 8), PASS);
    for at in 0..=5 {
        let why = refused(&mut s, (BLUE, 4), split((blue, 0), (red, at), 1));
        assert_eq!(why, ally);
    }
    // Blue's OK: its client hands the action back first (MCL-Q257); red moves on, its meeting open.
    taken(&mut s, (BLUE, 4), PASS);
    let trade = s.state().trade(PlayerId::new(0)).unwrap();
    assert_eq!(trade.acts(), PlayerId::new(0));
    let why = refused(&mut s, (BLUE, 5), moves((blue, 0), (blue, 3)));
    assert_eq!(why, not_acting);
    let out = taken(&mut s, (RED, 9), moves((red, 1), (blue, 5)));
    assert_eq!(stacks(&out, BLUE), 2);
    // Red's OK closes it for both.
    let close = GameCommand::Answer {
        answer: Answer::Close {},
    };
    let out = taken(&mut s, (RED, 10), close);
    for (conn, player) in [(RED, 0), (BLUE, 1)] {
        assert!(events(&out, conn).contains(&GameEvent::TradeClosed { player }));
        assert_eq!(s.state().trade(PlayerId::new(player)), None);
    }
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

/// The artifact at `index` of the seat's trade's hero's backpack on its cursor.
const fn holds(index: u16) -> ClientMessage {
    ClientMessage::TradeHeld {
        place: Some(ArtifactPlace::Backpack { index }),
        steps: Vec::new(),
    }
}

const NOTHING: ClientMessage = ClientMessage::TradeHeld {
    place: None,
    steps: Vec::new(),
};

/// `conn` sends `message`: the host's step, what is held told after its frames.
fn stepped(s: &mut GameSession<'_>, conn: ConnId, message: ClientMessage) -> Vec<Outbound> {
    let mut out = send(s, conn, message);
    s.tell_held(&mut out);
    out
}

/// The backpacks of the heroes `conn` is told in `out` as held from, by hero, none for nothing
/// held.
fn held(out: &[Outbound], conn: ConnId) -> Vec<Option<(u16, Vec<u32>)>> {
    let told = to(out, conn)
        .into_iter()
        .filter_map(|message| match message {
            ServerMessage::TradeHeld { held } => Some(held),
            _ => None,
        });
    told.map(|held| {
        held.map(|held| {
            let bag = held.details.backpack.iter().map(|a| a.artifact.into());
            (held.hero, bag.collect())
        })
    })
    .collect()
}

#[test]
fn what_the_acting_seat_holds_is_told_the_other_alone_and_changes_nothing() {
    let (mut s, setup) = seated(GameOptions {
        spectators: Spectators {
            limit: 1,
            open: true,
        },
        ..OPTIONS
    });
    let watcher = ConnId(750);
    send(&mut s, watcher, ClientMessage::GameWatch { game: 9 });
    // No trade: nobody is told anything.
    assert_eq!(stepped(&mut s, BLUE, holds(0)), []);
    stepped(&mut s, RED, command(1, step(&setup)));
    // Blue waits: what it says it holds is nothing, then neither, once it acts.
    assert_eq!(stepped(&mut s, BLUE, holds(0)), []);
    let out = stepped(&mut s, RED, command(2, PASS));
    assert_eq!([held(&out, RED), held(&out, BLUE)], [vec![], vec![]]);
    s.drain_entries().for_each(drop);
    let records = |s: &GameSession<'_>| [0, 1].map(|p| s.record(PlayerId::new(p)));
    let before = (s.state().state_hash(), records(&s));
    // Blue picks its first up: red alone is told, once; then its second; then an empty place.
    let without = |bag: &[u32]| vec![Some((1, bag.to_vec()))];
    let out = stepped(&mut s, BLUE, holds(0));
    assert_eq!((held(&out, RED), out.len()), (without(&[37]), 1));
    assert_eq!(stepped(&mut s, BLUE, holds(0)), []);
    assert_eq!(held(&stepped(&mut s, BLUE, holds(1)), RED), without(&[7]));
    let out = stepped(&mut s, BLUE, holds(2));
    assert_eq!((held(&out, RED), out.len()), (vec![None], 1));
    assert_eq!(stepped(&mut s, BLUE, NOTHING), []);
    // The first put on the sword's position, the sword in hand (v167): the hero so; back into the
    // backpack nothing is.
    let blue = s.state().hero(HeroId::new(1)).unwrap();
    let at = blue.worn.iter().position(Option::is_some).unwrap();
    let position = u16::try_from(at).unwrap();
    let at = |place| HeldStep::Drop {
        to: ArtifactAt { hero: 1, place },
    };
    let on = at(ArtifactPlace::Worn { position });
    let after = |steps: &[HeldStep]| ClientMessage::TradeHeld {
        place: Some(ArtifactPlace::Backpack { index: 0 }),
        steps: steps.to_vec(),
    };
    let out = stepped(&mut s, BLUE, after(&[on]));
    let [ServerMessage::TradeHeld { held: Some(told) }] = &to(&out, RED)[..] else {
        panic!("{out:?}");
    };
    let worn = told.details.worn[usize::from(position)].as_ref();
    let worn = worn.map(|artifact| u32::from(artifact.artifact));
    assert_eq!((worn, told.details.backpack.len()), (Some(7), 1));
    let end = at(ArtifactPlace::Backpack { index: 1 });
    assert_eq!(held(&stepped(&mut s, BLUE, after(&[on, end])), RED), [None]);
    // Red waits: its hero's is nobody's to hear.
    assert_eq!(stepped(&mut s, RED, holds(0)), []);
    assert_eq!((s.state().state_hash(), records(&s)), before);
    assert_eq!(s.drain_entries().count(), 0);
    // A connection without a seat is no viewer.
    let stranger = ConnId(9);
    let code = GameReject::NotSeated {};
    let unseated = ServerMessage::GameRejected { n: 0, seq: 0, code };
    let out = stepped(&mut s, stranger, holds(0));
    assert_eq!(to(&out, stranger), [unseated]);
}

#[test]
fn a_held_artifact_ends_with_its_drop_the_action_the_trade_and_a_lost_connection() {
    let (mut s, setup) = seated(OPTIONS);
    let without = || vec![Some((1, vec![37]))];
    stepped(&mut s, RED, command(1, step(&setup)));
    stepped(&mut s, RED, command(2, PASS));
    // Dropped: the move's own messages first, then nothing held.
    assert_eq!(held(&stepped(&mut s, BLUE, holds(0)), RED), without());
    let out = stepped(&mut s, BLUE, command(1, moved()));
    assert!(!events(&out, RED).is_empty());
    let last = to(&out, RED).pop();
    assert_eq!(last, Some(ServerMessage::TradeHeld { held: None }));
    // A command refused ends it too: the seat says it again if it holds it still.
    let bag = || vec![Some((1, vec![7]))];
    assert_eq!(held(&stepped(&mut s, BLUE, holds(0)), RED), bag());
    let out = stepped(&mut s, BLUE, command(2, step(&setup)));
    assert!(refusal(&out, BLUE).is_some());
    assert_eq!(held(&out, RED), [None]);
    // Red's connection replaced: told again as it joins, after its snapshot.
    stepped(&mut s, BLUE, holds(0));
    let again = ConnId(11);
    let back = token(PlayerId::new(0));
    let out = stepped(&mut s, again, join(0, Some(&back)));
    assert_eq!(held(&out, again), bag());
    let told = to(&out, again);
    assert!(matches!(told.last(), Some(ServerMessage::TradeHeld { .. })));
    // Blue's lost: nothing held; back, it holds nothing until it says so.
    s.disconnected(BLUE);
    let mut out = Vec::new();
    s.tell_held(&mut out);
    assert_eq!(held(&out, again), [None]);
    let back = token(PlayerId::new(1));
    let out = stepped(&mut s, BLUE, join(1, Some(&back)));
    assert_eq!([held(&out, again), held(&out, BLUE)], [vec![], vec![]]);
    // The action handed back; red's OK.
    assert_eq!(held(&stepped(&mut s, BLUE, holds(0)), again), bag());
    let out = stepped(&mut s, BLUE, command(2, PASS));
    assert_eq!(held(&out, again), [None]);
    stepped(&mut s, again, command(3, PASS));
    assert_eq!(held(&stepped(&mut s, BLUE, holds(0)), again), bag());
    let close = GameCommand::Answer {
        answer: Answer::Close {},
    };
    let out = stepped(&mut s, again, command(4, close));
    assert_eq!(held(&out, again), [None]);
    assert_eq!(stepped(&mut s, BLUE, holds(0)), []);
}
