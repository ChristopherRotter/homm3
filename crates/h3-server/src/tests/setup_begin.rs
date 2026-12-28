//! A game in setup begun over the wire (E24 M8 T7b2b; `docs/epics/E24-design-m8.md` §8.44): the
//! host's request refused until the original's conditions hold, its map's file uploaded while the
//! setup holds still and takes no joiner, a file refused with the setup going on, then the setup
//! the whole game under its id with each coloured slot seated on its connection, the others gone;
//! the game journaled with the setup's choices and played, a seat re-taken with its token or by its
//! account, after a restart too; an upload that ends with its time, its host or a slot's leaving;
//! the request outside a setup; what waits in the setup's inbox behind the file, the whole game's
//! to answer (T9, R7-1, R7-8).

use std::time::Duration;

use h3_protocol::session::ConnId;
use h3_protocol::wire::game::GameCommand;
use h3_protocol::wire::setup::{
    BegunSetup, MapSummary, SetupBonus, SetupCause, SetupChoice, SetupHeroes, SetupView,
};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, Seat, ServerMessage};
use h3_protocol::{codec, upload};

use super::accounts::key;
use super::begin::{choices, description, fixture};
use super::host_map::custom;
use super::setup::setups_until;
use super::whole::{game_joined, map_listed, map_listed_as, next, rejoined};
use super::{config, fast, goodbye, greeted, listed_as};
use crate::client::Client;
use crate::config::{Config, Limits};
use crate::game::{self, Frame, FromGame, ToGame};
use crate::journal::whole as journal;
use crate::net::UploadPlace;
use crate::registry::{self, Opening};
use crate::upload::File;
use crate::whole::host;
use crate::{Running, start};

/// The test servers' configuration with [`custom`]'s rules and `limits`.
fn hosting(limits: Limits) -> Config {
    Config {
        host_rules: vec![custom()],
        ..config(limits)
    }
}

/// The start map's file (red and blue a human's, tan the computer's alone) and its summary.
pub(super) fn map() -> (Vec<u8>, MapSummary) {
    let bytes = fixture("e10-start-36.h3m");
    let summary = choices(&bytes, ("Start", &description(&bytes)), &[]).summary;
    (bytes, summary)
}

/// The next message of `client`, a state: its cause and the state.
pub(super) async fn state(client: &mut Client) -> (SetupCause, SetupView) {
    match client.setup_state().await.unwrap() {
        Ok(told) => told,
        Err(other) => panic!("no state: {other:?}"),
    }
}

/// The next message of each of `clients`, a state for `cause`: whether it begins.
pub(super) async fn told(clients: &mut [&mut Client], cause: SetupCause) -> bool {
    let mut beginning = None;
    for client in clients {
        let (told, view) = state(client).await;
        assert_eq!(told, cause);
        assert_eq!(*beginning.get_or_insert(view.beginning), view.beginning);
    }
    beginning.expect("no client")
}

/// The next message of `client`: a refusal for `reason`.
pub(super) async fn refused(client: &mut Client, reason: Refusal) {
    assert_eq!(client.recv().await, Some(ServerMessage::Refused { reason }));
}

/// `SetupBegin` numbered `seq` of a file of `size` bytes.
async fn asks(client: &mut Client, seq: u32, size: usize) {
    let size = u32::try_from(size).unwrap();
    let begin = ClientMessage::SetupBegin { seq, size };
    client.send(&begin).await.unwrap();
}

/// `client`'s Begin of a file of `size` bytes is taken: the server is ready for its pieces.
async fn ready(client: &mut Client, seq: u32, size: usize) {
    asks(client, seq, size).await;
    let answer = client.recv().await;
    assert!(
        matches!(answer, Some(ServerMessage::UploadReady { seq: s, .. }) if s == seq),
        "{answer:?}"
    );
}

/// A guest named `name` in the game in setup `game`, its join's state, list and heroes read;
/// `others` hear it.
pub(super) async fn joins(
    client: &mut Client,
    (game, name): (u32, &str),
    others: &mut [&mut Client],
) {
    client.join_setup(game, name).await.unwrap();
    let (cause, _) = state(client).await;
    assert!(matches!(cause, SetupCause::Joined { .. }), "{cause:?}");
    let list = client.recv().await;
    assert!(
        matches!(list, Some(ServerMessage::SetupList { .. })),
        "{list:?}"
    );
    let heroes = client.recv().await;
    assert!(
        matches!(heroes, Some(ServerMessage::SetupHeroes { first: true, .. })),
        "{heroes:?}"
    );
    told(others, cause).await;
}

/// `host` opened a game in setup as Ann with the start map selected: its id.
pub(super) async fn opened(host: &mut Client) -> u32 {
    host.open_setup(1, ("custom", "Duel night", "Ann"))
        .await
        .unwrap();
    let Some(ServerMessage::SetupOpened { game, .. }) = host.recv().await else {
        panic!("not opened")
    };
    state(host).await;
    host.setup_maps(0, vec![map().1]).await.unwrap();
    host.setup_select(Some(0), SetupHeroes::default())
        .await
        .unwrap();
    told(&mut [&mut *host], SetupCause::Changed {}).await;
    told(&mut [&mut *host], SetupCause::Changed {}).await;
    game
}

/// The host gives the first slots `slots` their colours, the others none; every one of the clients
/// hears it.
async fn coloured(host: &mut Client, slots: &[Option<u8>], guests: &mut [&mut Client]) {
    let mut colours = [None; 8];
    colours[..slots.len()].copy_from_slice(slots);
    host.setup_colours(colours).await.unwrap();
    told(&mut [&mut *host], SetupCause::Changed {}).await;
    told(guests, SetupCause::Changed {}).await;
}

/// `client` hears that it is its turn.
async fn turn(client: &mut Client) {
    next(client, |m| {
        matches!(m, ServerMessage::GameTurn { .. }).then_some(())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_in_setup_begins_and_its_slots_play_it() {
    let config = hosting(fast());
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let (bytes, _) = map();
    let [mut ann, mut bob, mut cy] = [
        greeted(&running).await,
        greeted(&running).await,
        greeted(&running).await,
    ];
    // Ann opens it logged in: her seat will be her account's.
    let logged = ann.login(1, "ann", &key(1), Some("Ann")).await.unwrap();
    assert!(
        matches!(logged, Some(ServerMessage::Account { .. })),
        "{logged:?}"
    );
    let game = opened(&mut ann).await;
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    joins(&mut cy, (game, "Cy"), &mut [&mut ann, &mut bob]).await;
    // Refused, nothing told to the others: a guest's, no colour of the host's, one alone; a file
    // of no byte, or past the bound.
    asks(&mut bob, 2, bytes.len()).await;
    refused(&mut bob, Refusal::NotSetupHost).await;
    coloured(&mut ann, &[None, Some(0)], &mut [&mut bob, &mut cy]).await;
    asks(&mut ann, 3, bytes.len()).await;
    refused(&mut ann, Refusal::NoColour).await;
    coloured(&mut ann, &[Some(1)], &mut [&mut bob, &mut cy]).await;
    asks(&mut ann, 4, bytes.len()).await;
    refused(&mut ann, Refusal::TooFewPlayers).await;
    coloured(&mut ann, &[Some(1), Some(0)], &mut [&mut bob, &mut cy]).await;
    asks(&mut ann, 5, 0).await;
    refused(&mut ann, Refusal::MapUnreadable).await;
    asks(&mut ann, 6, config.limits.host_map_file_bytes + 1).await;
    refused(&mut ann, Refusal::MapTooLarge).await;
    // The choices: Bob's red gets its bonus, Ann's game its difficulty and duration.
    bob.setup_set(0, SetupChoice::Bonus(SetupBonus::Gold))
        .await
        .unwrap();
    ann.setup_options(3, 9).await.unwrap();
    for _ in 0..2 {
        told(&mut [&mut ann, &mut bob, &mut cy], SetupCause::Changed {}).await;
    }
    // Taken: every slot waits, the lobby lists it closed, no joiner and no request but a line.
    ready(&mut ann, 7, bytes.len()).await;
    let beginning = SetupCause::Beginning {};
    assert!(told(&mut [&mut ann, &mut bob, &mut cy], beginning).await);
    let mut late = greeted(&running).await;
    late.join_setup(game, "Di").await.unwrap();
    refused(&mut late, Refusal::SetupBeginning).await;
    late.send(&ClientMessage::ListGames { seq: 9 })
        .await
        .unwrap();
    let setups = next(&mut late, |m| match m {
        ServerMessage::Games { setups, .. } => Some(setups),
        _ => None,
    });
    assert!(setups.await[0].full);
    bob.setup_set(0, SetupChoice::Town(None)).await.unwrap();
    refused(&mut bob, Refusal::SetupBeginning).await;
    asks(&mut ann, 8, bytes.len()).await;
    refused(&mut ann, Refusal::SetupBeginning).await;
    // A piece out of order ends it: the setup goes on.
    let data_of = |piece: &[u8]| upload::encode(piece);
    let (index, piece) = (1, data_of(&bytes[..9]));
    let stray = ClientMessage::MapPiece { index, data: piece };
    ann.send(&stray).await.unwrap();
    refused(&mut ann, Refusal::BadPiece).await;
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(!told(all, SetupCause::Changed {}).await);
    // Another map's file, uploaded whole: the host told, the setup goes on, nothing stored.
    let other = fixture("e10-goal-pickup-36.h3m");
    // Bob's line and change are on their way to Ann as she begins it: no answer of hers (R7-2).
    let text = String::from("Ready.");
    let line = ClientMessage::Say { to: None, text };
    bob.send(&line).await.unwrap();
    bob.setup_set(0, SetupChoice::Bonus(SetupBonus::Artifact))
        .await
        .unwrap();
    assert!(!told(&mut [&mut bob], SetupCause::Changed {}).await);
    let (before, answer) = ann.begin_setup(9, &other).await.unwrap();
    assert_eq!(answer, Ok(()));
    let mut heard = before.into_iter();
    let mut causes = Vec::new();
    while causes.last() != Some(&beginning) {
        let message = match heard.next() {
            Some(message) => message,
            None => ann.recv().await.expect("the connection closed"),
        };
        match message {
            ServerMessage::Said { from: 1, .. } => causes.push(SetupCause::Joined { slot: 1 }),
            ServerMessage::SetupState { cause, .. } => causes.push(cause),
            other => panic!("{other:?}"),
        }
    }
    let line = SetupCause::Joined { slot: 1 };
    assert_eq!(causes, [line, SetupCause::Changed {}, beginning]);
    assert!(matches!(
        cy.recv().await,
        Some(ServerMessage::Said { from: 1, .. })
    ));
    assert!(!told(&mut [&mut cy], SetupCause::Changed {}).await);
    assert!(told(&mut [&mut bob, &mut cy], beginning).await);
    refused(&mut ann, Refusal::OtherMap).await;
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(!told(all, SetupCause::Changed {}).await);
    assert!(!host::dir(&data).exists());
    assert!(map_listed(&running).await.1.is_empty());
    // The map itself: Ann and Bob seated under the game's id on their connections, Cy told that
    // its slot held no colour.
    bob.setup_set(0, SetupChoice::Bonus(SetupBonus::Gold))
        .await
        .unwrap();
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(!told(all, SetupCause::Changed {}).await);
    let taken = ann.begin_setup(10, &bytes).await.unwrap();
    assert_eq!(taken, (vec![], Ok(())));
    let all = &mut [&mut ann, &mut bob, &mut cy];
    assert!(told(all, beginning).await);
    assert_eq!(goodbye(&mut cy).await, GoodbyeReason::NoColour);
    let red = game_joined(&mut bob, game, 0).await;
    let blue = ann.recv().await;
    let Some(ServerMessage::GameJoined { player: 1, .. }) = blue else {
        panic!("{blue:?}")
    };
    turn(&mut bob).await;
    map_listed_as(&running, game, Some(Phase::Running)).await;
    // Its row as a setup stays, closed: its name, its host's, the slots seated.
    let row = BegunSetup {
        name: String::from("Duel night"),
        host: String::from("Ann"),
        slots: 2,
    };
    let listed = map_listed(&running).await.1.remove(0);
    assert_eq!((listed.setup, listed.open), (Some(row.clone()), vec![]));
    late.join_setup(game, "Di").await.unwrap();
    refused(&mut late, Refusal::NoSuchGame).await;
    // Journaled with the setup's choices, its host's seat the first taken, its account's.
    let path = journal::dir(&data).join(format!("{game}.journal"));
    let line = journal::read(&path).unwrap().start;
    let replay = h3_files::adventure::parse_replay(&line.replay).unwrap();
    let humans: Vec<_> = replay.players.iter().map(|p| p.human).collect();
    assert_eq!((humans, replay.difficulty), (vec![true, true, false], 3));
    let gold = Some(h3_game::BonusChoice::Gold);
    assert_eq!(replay.players[0].bonus, gold);
    assert_eq!(line.clock.turn_ms, Some(1_800_000));
    // Played on the connections the setup had: red ends its turn, blue's comes; a Begin now is no
    // setup's.
    let command = GameCommand::EndTurn {};
    bob.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    turn(&mut ann).await;
    asks(&mut ann, 11, bytes.len()).await;
    refused(&mut ann, Refusal::NoSuchGame).await;
    // Dropped, red comes back with its token, blue as its account; blue is told of red's going
    // as in any game (E24 M8 T8b).
    bob.close().await;
    let gone = |m| match m {
        ServerMessage::SeatAway { player, grace_ms } => Some((player, grace_ms)),
        _ => None,
    };
    let grace = u32::try_from(config.limits.whole_grace_ms).unwrap();
    assert_eq!(next(&mut ann, gone).await, (0, Some(grace)));
    ann.close().await;
    retaken(&running, (game, &red)).await;
    running.shutdown().await;
    // A restart lists it again, its row too, its seats empty: both re-taken, blue's turn still.
    let running = start(&config).await.unwrap();
    map_listed_as(&running, game, Some(Phase::Running)).await;
    assert_eq!(map_listed(&running).await.1[0].setup, Some(row));
    let [_bob, mut ann] = retaken(&running, (game, &red)).await;
    let command = GameCommand::EndTurn {};
    ann.send(&ClientMessage::GameCommand { seq: 9, command })
        .await
        .unwrap();
    let accepted = |m| matches!(m, ServerMessage::GameAccepted { seq: 9, .. }).then_some(());
    next(&mut ann, accepted).await;
    running.shutdown().await;
}

/// Red's seat of `game` re-taken with its token `red`, blue's as Ann's account: both clients.
async fn retaken(running: &Running, (game, red): (u32, &str)) -> [Client; 2] {
    let mut bob = greeted(running).await;
    rejoined(&mut bob, game, (0, red)).await;
    let mut ann = greeted(running).await;
    ann.login(1, "ann", &key(1), None).await.unwrap();
    let (player, token) = (1, None);
    let join = ClientMessage::GameJoin {
        game,
        player,
        token,
    };
    ann.send(&join).await.unwrap();
    next(&mut ann, |m| {
        matches!(m, ServerMessage::GameSnapshot { .. }).then_some(())
    })
    .await;
    [bob, ann]
}

/// A game in setup with Ann its host and Bob, each with a colour, and the start map selected.
async fn paired(running: &Running) -> (Client, Client, u32) {
    let mut ann = greeted(running).await;
    let game = opened(&mut ann).await;
    let mut bob = greeted(running).await;
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    (ann, bob, game)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_begin_whose_file_does_not_come_in_time_is_over() {
    // The one short time: nothing else of this server's waits for it.
    let limits = Limits {
        host_map_piece_ms: 1000,
        ..fast()
    };
    let running = start(&hosting(limits)).await.unwrap();
    let (mut ann, mut bob, _) = paired(&running).await;
    ready(&mut ann, 4, map().0.len()).await;
    let all = &mut [&mut ann, &mut bob];
    assert!(told(all, SetupCause::Beginning {}).await);
    // The host told, the setup goes on.
    refused(&mut ann, Refusal::UploadExpired).await;
    let all = &mut [&mut ann, &mut bob];
    assert!(!told(all, SetupCause::Changed {}).await);
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_begin_ends_with_a_slot_or_its_host() {
    let limits = fast();
    let running = start(&hosting(limits)).await.unwrap();
    let (bytes, _) = map();
    // In no setup, or in a battle: no Begin.
    let mut ann = greeted(&running).await;
    asks(&mut ann, 1, bytes.len()).await;
    refused(&mut ann, Refusal::NoSuchGame).await;
    let (mut battle, id, _) = super::created(&running, "pvp", Seat::Attacker).await;
    asks(&mut battle, 1, bytes.len()).await;
    refused(&mut battle, Refusal::NoSuchGame).await;
    battle.close().await;
    // No map selected, so no file either: the original's first condition, not the upload's (R7-4).
    ann.open_setup(2, ("custom", "None", "Ann")).await.unwrap();
    ann.recv().await.unwrap();
    state(&mut ann).await;
    asks(&mut ann, 3, 0).await;
    refused(&mut ann, Refusal::NoSelection).await;
    ann.close().await;
    // Both gone from the lobby first: an address has two games at most.
    listed_as(&running, id, None).await;
    setups_until(&running, <[_]>::is_empty).await;
    // Another upload of the host's open: the upload's own refusal, the setup as it was.
    let (mut ann, mut bob, game) = paired(&running).await;
    let opening = |seq| ClientMessage::UploadMap {
        seq,
        rules: String::from("custom"),
        size: 9,
        player: 0,
        spectators: None,
        computers: vec![],
    };
    ann.send(&opening(4)).await.unwrap();
    let answer = ann.recv().await;
    assert!(
        matches!(answer, Some(ServerMessage::UploadReady { seq: 4, .. })),
        "{answer:?}"
    );
    asks(&mut ann, 5, bytes.len()).await;
    refused(&mut ann, Refusal::UploadOpen).await;
    let (index, data) = (1, upload::encode(&bytes[..9]));
    let stray = ClientMessage::MapPiece { index, data };
    ann.send(&stray).await.unwrap();
    refused(&mut ann, Refusal::BadPiece).await;
    // A guest gone while the file comes: too few once it is there.
    ready(&mut ann, 5, bytes.len()).await;
    let beginning = SetupCause::Beginning {};
    assert!(told(&mut [&mut ann, &mut bob], beginning).await);
    bob.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye(&mut bob).await, GoodbyeReason::Left);
    assert!(told(&mut [&mut ann], SetupCause::Left { slot: 1 }).await);
    let piece = upload::piece_bytes(limits.max_frame);
    for (index, chunk) in (0u32..).zip(bytes.chunks(piece)) {
        let data = upload::encode(chunk);
        ann.send(&ClientMessage::MapPiece { index, data })
            .await
            .unwrap();
    }
    refused(&mut ann, Refusal::TooFewPlayers).await;
    assert!(!told(&mut [&mut ann], SetupCause::Changed {}).await);
    // The host gone: its Begin over, the next host's setup goes on, its own Begin taken.
    let mut bob = greeted(&running).await;
    joins(&mut bob, (game, "Bob"), &mut [&mut ann]).await;
    ready(&mut ann, 6, bytes.len()).await;
    assert!(told(&mut [&mut ann, &mut bob], beginning).await);
    ann.close().await;
    assert!(!told(&mut [&mut bob], SetupCause::HostLeft { slot: 0 }).await);
    asks(&mut bob, 7, bytes.len()).await;
    refused(&mut bob, Refusal::NoSelection).await;
    // Its place given back with the host: another upload opens at once.
    let mut cy = greeted(&running).await;
    cy.send(&opening(8)).await.unwrap();
    let ready = tokio::time::timeout(Duration::from_secs(5), cy.recv());
    let answer = ready.await.unwrap();
    assert!(
        matches!(answer, Some(ServerMessage::UploadReady { seq: 8, .. })),
        "{answer:?}"
    );
    running.shutdown().await;
}

/// The messages of `frames` up to and with the first `until` takes, and that frame.
async fn up_to(
    frames: &mut FromGame,
    until: impl Fn(&ServerMessage) -> bool,
) -> (Vec<ServerMessage>, Frame) {
    let mut messages = Vec::new();
    loop {
        let frame = frames.recv().await.expect("the queue dropped");
        let message = codec::decode_server(frame.text.as_bytes(), usize::MAX).unwrap();
        let last = until(&message);
        messages.push(message);
        if last {
            return (messages, frame);
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_waits_behind_the_file_is_the_whole_games_to_answer() {
    let running = start(&hosting(fast())).await.unwrap();
    let (bytes, summary) = map();
    let local = [127, 0, 0, 1].into();
    let [ann, bob, cy, di] = [901, 902, 903, 904].map(ConnId);
    // The setup's inbox filled as the connections' tasks fill it, in this order: nothing here
    // depends on how long the file is judged.
    let (to, mut to_ann) = game::outbox(64, 1 << 20);
    let rules = ("custom", false);
    let named = (rules, String::from("Duel night"), String::from("Ann"));
    let opened = registry::open_setup(&running.registry, local, named, (ann, to, None));
    let (game, inbox) = opened.unwrap();
    let says = |conn, message| ToGame::Message { conn, message };
    let maps = ClientMessage::SetupMaps {
        from: 0,
        entries: vec![summary],
        last: true,
    };
    inbox.send(says(ann, maps)).await.unwrap();
    // Each bound as its task binds it, while the lobby lists the setup.
    let binds = |conn, name: &str| {
        let (to, frames) = game::outbox(64, 1 << 20);
        let player = String::from(name);
        let opening = Opening {
            conn,
            to,
            login: None,
            join: ClientMessage::JoinSetup { game, player },
        };
        let (_, opening) = registry::bind_setup(&running.registry, game, opening).unwrap();
        let Opening {
            conn,
            to,
            login,
            join,
        } = opening;
        ([ToGame::Open { conn, to, login }, says(conn, join)], frames)
    };
    let (joins, mut to_bob) = binds(bob, "Bob");
    let (more, mut to_cy) = binds(cy, "Cy");
    let (late, mut to_di) = binds(di, "Di");
    for event in joins.into_iter().chain(more) {
        inbox.send(event).await.unwrap();
    }
    // Selected: red Ann's, blue Bob's, no colour left for Cy.
    let select = ClientMessage::SetupSelect {
        entry: Some(0),
        heroes: Box::default(),
    };
    inbox.send(says(ann, select)).await.unwrap();
    let (asked, answer) = tokio::sync::oneshot::channel();
    let (conn, file) = (ann, Ok(()));
    let begin = ToGame::Begin { conn, file, asked };
    inbox.send(begin).await.unwrap();
    assert_eq!(answer.await.unwrap(), Ok(()));
    let place = UploadPlace::alone();
    let file = Some(File { bytes, place });
    inbox.send(ToGame::File { conn, file }).await.unwrap();
    // Behind the file: Di's join, bound before the game began; a line of Bob's and one of Cy's,
    // whose slot goes with the setup; Bob gone; Ann leaving.
    let line = |text: &str| ClientMessage::Say {
        to: None,
        text: String::from(text),
    };
    let [open, join] = late;
    for event in [
        open,
        join,
        says(bob, line("Ready.")),
        says(cy, line("Wait!")),
        ToGame::Closed { conn: bob },
        says(ann, ClientMessage::Leave {}),
    ] {
        inbox.send(event).await.unwrap();
    }
    // Di hears that there is no such setup, and its task that it is in no game (R7-1).
    let reason = Refusal::NoSuchGame;
    let (told, frame) = up_to(&mut to_di, |_| true).await;
    assert_eq!(told, [ServerMessage::Refused { reason }]);
    assert_eq!(
        (frame.left, frame.held, frame.close),
        (Some(1), false, false)
    );
    // Cy: its slot held no colour, and nothing after.
    let last = |m: &ServerMessage| matches!(m, ServerMessage::Goodbye { .. });
    let (told, frame) = up_to(&mut to_cy, last).await;
    let reason = GoodbyeReason::NoColour;
    assert_eq!(told.last(), Some(&ServerMessage::Goodbye { reason }));
    assert!(frame.close && to_cy.recv().await.is_none());
    // Bob: seated, until it was gone.
    let seated = |m: &ServerMessage| matches!(m, ServerMessage::GameSnapshot { .. });
    up_to(&mut to_bob, seated).await;
    // Ann: seated, then Bob's line from its player, then her goodbye, her fourth message's answer
    // by the count the setup began.
    up_to(&mut to_ann, seated).await;
    let (told, frame) = up_to(&mut to_ann, last).await;
    let said = ServerMessage::Said {
        from: 1,
        whisper: false,
        text: String::from("Ready."),
    };
    assert!(told.contains(&said), "{told:?}");
    let reason = GoodbyeReason::Left;
    assert_eq!(told.last(), Some(&ServerMessage::Goodbye { reason }));
    assert_eq!((frame.left, frame.close), (Some(4), true));
    // Its seats empty, it plays on.
    map_listed_as(&running, game, Some(Phase::Running)).await;
    running.shutdown().await;
}
