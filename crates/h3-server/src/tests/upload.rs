//! A host's map uploaded over the wire (E24 M8 T2c2a; ADR-0018 point 11 as amended at E24 M8 T2):
//! a game created from the uploaded file and played to its end, its replay verifying against the
//! stored map; each refusal of an opening (rules, size, a second upload, the places), of a piece
//! (out of order, not base64, empty, past the size; none open) and of the whole file (a hostile
//! one, rules that do not import it, a game that does not start, a seat the map lacks), with
//! nothing stored; the pieces outside the message rates but paced, and an upload's time; the
//! lobby's list of the rules for hosts' maps, by which an upload names its rules (E24 M8 T2c2b).

use std::fs;
use std::time::Duration;

use h3_protocol::upload::{self, piece_bytes};
use h3_protocol::wire::game::{Computer, HostRules, OfferClock};
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, Refusal, ServerMessage};
use h3_sim::adventure::replay::map_content_hash;
use tokio::time::Instant;

use super::host_map::custom;
use super::whole::{game_joined, map_listed_as, next};
use super::whole_end::{ends, goal_map, golden};
use super::{config, fast, greeted, root};
use crate::client::Client;
use crate::config::{self, Config, Limits};
use crate::start;
use crate::whole::host;

/// The duel map of the golden adventure replays: two players, AB's and SoD's content.
fn duel() -> Vec<u8> {
    fs::read(root().join("fixtures/maps/e08-duel-36.h3m")).unwrap()
}

/// The refusal `client` hears next.
async fn refusal(client: &mut Client) -> Refusal {
    match client.recv().await {
        Some(ServerMessage::Refused { reason }) => reason,
        other => panic!("not refused: {other:?}"),
    }
}

/// `client`'s opening numbered `seq` of an upload under `rules` of a file of `size` bytes, for
/// player 0: the server's answer.
async fn opened(client: &mut Client, seq: u32, rules: &str, size: u32) -> ServerMessage {
    let opening = ClientMessage::UploadMap {
        seq,
        rules: String::from(rules),
        size,
        player: 0,
        spectators: None,
        computers: Vec::new(),
    };
    client.send(&opening).await.unwrap();
    client.recv().await.expect("the connection closed")
}

/// `client`'s piece numbered `index` of base64 text `data`.
async fn piece(client: &mut Client, index: u32, data: String) {
    let piece = ClientMessage::MapPiece { index, data };
    client.send(&piece).await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hosts_map_uploaded_over_the_wire_is_played_to_its_end() {
    let (seed, command) = golden();
    let rules = config::HostRules {
        seeds: Some((seed, 0)),
        ..custom()
    };
    let config = Config {
        host_rules: vec![rules],
        ..config(fast())
    };
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    // The goal map's file, uploaded: its game created, its creator in the first seat.
    let bytes = fs::read(goal_map(seed).file).unwrap();
    let mut a = greeted(&running).await;
    assert_eq!(
        a.upload_map(7, ("custom", 0, &[]), &bytes).await.unwrap(),
        None
    );
    let Some(ServerMessage::GameCreated { seq: 7, game }) = a.recv().await else {
        panic!("not created")
    };
    game_joined(&mut a, game, 0).await;
    let hash = map_content_hash(&bytes);
    let key = host::Key::of(&bytes);
    assert_eq!(fs::read(host::file(&data, key)).unwrap(), bytes);
    // Another client takes the other seat; the game starts.
    let mut b = greeted(&running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 1,
        token: None,
    };
    b.send(&join).await.unwrap();
    game_joined(&mut b, game, 1).await;
    next(&mut a, |m| {
        matches!(m, ServerMessage::GameTurn { .. }).then_some(())
    })
    .await;
    map_listed_as(&running, game, Some(Phase::Running)).await;
    // The first player's move ends it: both seats hear it.
    let command = h3_protocol::map::game::command(&command);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    for client in [&mut a, &mut b] {
        next(client, |m| ends(&m).then_some(())).await;
    }
    // Archived under the rules' id (closed to spectators: unlisted), its replay verifying against
    // the map archived beside it alone (E24 M8 T2c3a: the stored file went with the journal).
    let marker = format!("custom-game{game}-");
    let archived = fs::read_dir(data.join("replays/closed"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.extension().is_some_and(|e| e == "toml")
                && path.to_string_lossy().contains(&marker)
        })
        .expect("no replay archived");
    assert!(!host::file(&data, key).exists());
    let maps = data.join("fetched");
    fs::create_dir_all(&maps).unwrap();
    let named = maps.join(format!("{hash:016x}.h3m"));
    fs::copy(archived.with_extension("h3m"), named).unwrap();
    let verified = h3_files::adventure::verify_file(&archived, &config.content.packs, &maps);
    assert_eq!(verified.unwrap().commands, 1);
    running.shutdown().await;
}

/// E24 M8 T2c2b: the lobby lists the rules for hosts' maps in their configured order, each with
/// its ruleset's identity, its games' difficulty, computer and clock; an upload under a listed id
/// creates its game, whose manifest names the rules as listed. A server without any lists none.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_lobby_lists_the_rules_for_hosts_maps_and_an_upload_takes_one() {
    let roe = config::HostRules {
        id: String::from("roe"),
        packs: vec![String::from("base")],
        difficulty: 3,
        computer: config::Computer::AllSeeing,
        turn_minutes: Some(4),
        ..custom()
    };
    let two = Config {
        host_rules: vec![custom(), roe],
        ..config(fast())
    };
    let running = start(&two).await.unwrap();
    let mut a = greeted(&running).await;
    let listed = a.host_rules(4).await.unwrap();
    let ids: Vec<&str> = listed.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["custom", "roe"]);
    let (custom, roe) = (&listed[0], &listed[1]);
    assert_eq!((custom.difficulty, custom.computer), (1, Computer::Fair));
    let unlimited = OfferClock {
        turn_ms: None,
        level_up_ms: Some(60_000),
        battle_ms: 180_000,
        increment_ms: 10_000,
    };
    assert_eq!(custom.clock, unlimited);
    assert_eq!((roe.difficulty, roe.computer), (3, Computer::AllSeeing));
    assert_eq!(roe.clock.turn_ms, Some(240_000));
    let packs = |rules: &HostRules| rules.packs.iter().map(|p| p.id.clone()).collect::<Vec<_>>();
    assert_eq!(packs(custom), ["base", "ab", "sod"]);
    assert_eq!(packs(roe), ["base"]);
    assert_ne!(
        custom.ruleset_hash, roe.ruleset_hash,
        "each its own ruleset's"
    );
    // An upload under a listed id: its game's manifest names the rules as listed.
    assert_eq!(
        a.upload_map(7, (&custom.id, 0, &[]), &duel())
            .await
            .unwrap(),
        None
    );
    let Some(ServerMessage::GameCreated { seq: 7, game }) = a.recv().await else {
        panic!("not created")
    };
    let Some(ServerMessage::GameJoined {
        game: joined,
        player: 0,
        manifest,
        ..
    }) = a.recv().await
    else {
        panic!("not joined")
    };
    assert_eq!(joined, game);
    let named = (manifest.packs, manifest.profile, manifest.options);
    assert_eq!(
        (named, manifest.ruleset_hash),
        (
            (
                custom.packs.clone(),
                custom.profile.clone(),
                custom.options.clone()
            ),
            custom.ruleset_hash
        )
    );
    a.close().await;
    running.shutdown().await;
    // A server that takes no host's map lists no rules for them.
    let running = start(&config(fast())).await.unwrap();
    let mut a = greeted(&running).await;
    assert_eq!(a.host_rules(5).await.unwrap(), []);
    a.close().await;
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_upload_is_refused_whole_at_each_bound_and_by_its_pieces() {
    // Rules RoE's content alone (the duel map lacks it) and a difficulty no game has, beside the
    // duel map's own; two uploads at once in total, one per address (the tests' clients share
    // theirs); a file of 64 KiB at most.
    let roe = config::HostRules {
        id: String::from("roe"),
        packs: vec![String::from("base")],
        ..custom()
    };
    let hard = config::HostRules {
        id: String::from("hard"),
        difficulty: 9,
        ..custom()
    };
    let limits = Limits {
        host_map_file_bytes: 65_536,
        host_map_uploads: 2,
        host_map_uploads_per_address: 1,
        ..fast()
    };
    let config = Config {
        host_rules: vec![custom(), roe, hard],
        ..config(limits)
    };
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let bytes = duel();
    let size = u32::try_from(bytes.len()).unwrap();
    let mut a = greeted(&running).await;
    // The opening: rules the server lacks, a file of nothing, one past the bound.
    for (rules, size, reason) in [
        ("nope", size, Refusal::NoSuchRules),
        ("custom", 0, Refusal::MapUnreadable),
        ("custom", 65_537, Refusal::MapTooLarge),
    ] {
        let answer = opened(&mut a, 1, rules, size).await;
        assert_eq!(answer, ServerMessage::Refused { reason }, "{rules} {size}");
    }
    // Opened: its pieces fill the frame bound; a second opening is refused, the first stays.
    let ready = ServerMessage::UploadReady {
        seq: 2,
        piece: u32::try_from(piece_bytes(4096)).unwrap(),
    };
    assert_eq!(opened(&mut a, 2, "custom", size).await, ready);
    let again = opened(&mut a, 3, "custom", size).await;
    let refused = |reason| ServerMessage::Refused { reason };
    assert_eq!(again, refused(Refusal::UploadOpen));
    // Its address has no other place.
    let mut b = greeted(&running).await;
    let other = opened(&mut b, 1, "custom", size).await;
    assert_eq!(other, refused(Refusal::TooManyUploads));
    // A piece out of order ends it; a piece with none open is refused, and the place is free.
    piece(&mut a, 1, upload::encode(&bytes[..10])).await;
    assert_eq!(refusal(&mut a).await, Refusal::BadPiece);
    piece(&mut a, 0, upload::encode(&bytes[..10])).await;
    assert_eq!(refusal(&mut a).await, Refusal::NoUpload);
    // Not base64, empty, past the size: each ends its upload.
    for data in [
        String::from("not base64!"),
        String::new(),
        upload::encode(&[0; 11]),
    ] {
        let answer = opened(&mut b, 4, "custom", 10).await;
        assert!(matches!(answer, ServerMessage::UploadReady { seq: 4, .. }));
        piece(&mut b, 0, data.clone()).await;
        assert_eq!(refusal(&mut b).await, Refusal::BadPiece, "{data}");
    }
    // Whole, the file is refused: a hostile one, rules that do not import it, a game that does
    // not start, a seat the map lacks.
    let mut mutated = bytes.clone();
    mutated[bytes.len() / 2] ^= 0x5a;
    for (file, rules, player, reason) in [
        (
            &b"not a map at all"[..],
            "custom",
            0,
            Refusal::MapUnreadable,
        ),
        (&mutated, "custom", 0, Refusal::MapUnreadable),
        (&bytes, "roe", 0, Refusal::MapUnimportable),
        (&bytes, "hard", 0, Refusal::MapCannotStart),
        (&bytes, "custom", 5, Refusal::NoSuchSeat),
    ] {
        assert_eq!(
            b.upload_map(5, (rules, player, &[]), file).await.unwrap(),
            None
        );
        assert_eq!(refusal(&mut b).await, reason, "{rules} {player}");
    }
    assert!(!host::dir(&data).exists(), "no refusal stored anything");
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_uploads_pieces_are_paced_outside_the_message_rates_and_its_time_runs_out() {
    // Three messages a second (the address's two clients ten), frames of 256 bytes (pieces of
    // 159), 8 KiB a second, two seconds for a file of at most 8 KiB.
    let limits = Limits {
        messages_per_second: 3,
        messages_per_address: 10,
        max_frame: 256,
        host_map_file_bytes: 8192,
        host_map_upload_rate: 8192,
        host_map_upload_ms: 2000,
        ..Limits::default()
    };
    let config = Config {
        host_rules: vec![custom()],
        ..config(limits)
    };
    let running = start(&config).await.unwrap();
    let bytes = duel();
    let most = piece_bytes(256);
    assert_eq!(most, 159);
    assert!(
        bytes.len().div_ceil(most) > 3,
        "more pieces than the rate's messages"
    );
    // The hello and the opening count; the pieces do not, and are read at 8 KiB a second, each a
    // whole frame (E24 M8 T9).
    let mut a = greeted(&running).await;
    let started = Instant::now();
    assert_eq!(
        a.upload_map(1, ("custom", 0, &[]), &bytes).await.unwrap(),
        None
    );
    let created = next(&mut a, |m| {
        matches!(m, ServerMessage::GameCreated { seq: 1, .. }).then_some(())
    });
    tokio::time::timeout(Duration::from_secs(10), created)
        .await
        .expect("created within the upload's pace");
    let paced = u64::try_from((bytes.len().div_ceil(most) - 1) * 256 * 1000 / 8192).unwrap();
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_millis(paced), "{elapsed:?}");
    // A file in pieces of one byte costs a frame each: 19 of them before the last is read (E24 M8
    // T9: counted by their bytes, 2 ms).
    let mut c = greeted(&running).await;
    let started = Instant::now();
    let answer = opened(&mut c, 3, "custom", 20).await;
    assert!(matches!(answer, ServerMessage::UploadReady { seq: 3, .. }));
    for index in 0..20 {
        piece(&mut c, index, upload::encode(&[0])).await;
    }
    assert_eq!(refusal(&mut c).await, Refusal::MapUnreadable);
    let elapsed = started.elapsed();
    assert!(elapsed >= Duration::from_micros(19 * 31_250), "{elapsed:?}");
    c.close().await;
    // An upload not whole within its time ends.
    let mut b = greeted(&running).await;
    let opening = Instant::now();
    let answer = opened(&mut b, 2, "custom", 100).await;
    assert!(matches!(answer, ServerMessage::UploadReady { seq: 2, .. }));
    assert_eq!(refusal(&mut b).await, Refusal::UploadExpired);
    assert!(opening.elapsed() >= Duration::from_secs(2));
    piece(&mut b, 0, upload::encode(&[1])).await;
    assert_eq!(refusal(&mut b).await, Refusal::NoUpload);
    running.shutdown().await;
}

/// E24 M8 T9 (review R2-5): an open upload keeps a place from the others, so one that brings no
/// piece ends long before its file's time, and neither it nor a refused one gives its connection
/// the lobby's time afresh.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_upload_that_brings_no_piece_ends_and_leaves_the_lobbys_deadline() {
    let limits = Limits {
        host_map_piece_ms: 1000,
        lobby_timeout_ms: 3000,
        ..fast()
    };
    let config = Config {
        host_rules: vec![custom()],
        ..config(limits)
    };
    let running = start(&config).await.unwrap();
    let mut a = greeted(&running).await;
    let started = Instant::now();
    // A piece at a time within the pieces' time each, past it in all: the upload goes on to its
    // whole file, here no map.
    let answer = opened(&mut a, 1, "custom", 3).await;
    assert!(matches!(answer, ServerMessage::UploadReady { seq: 1, .. }));
    for index in 0..3 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        piece(&mut a, index, upload::encode(&[1])).await;
    }
    assert_eq!(refusal(&mut a).await, Refusal::MapUnreadable);
    assert!(started.elapsed() >= Duration::from_millis(1500));
    // No piece at all: ended after the pieces' time, its minute not waited for.
    let opening = Instant::now();
    let answer = opened(&mut a, 2, "custom", 1).await;
    assert!(matches!(answer, ServerMessage::UploadReady { seq: 2, .. }));
    assert_eq!(refusal(&mut a).await, Refusal::UploadExpired);
    let waited = opening.elapsed();
    assert!(waited >= Duration::from_secs(1), "{waited:?}");
    // The connection meets its first deadline: 3 s after its hello, not after an upload's end.
    let reason = super::whole::goodbye_after(&mut a).await;
    assert_eq!(reason, GoodbyeReason::IdleTimeout);
    let closed = started.elapsed();
    assert!(closed < Duration::from_millis(4500), "{closed:?}");
    running.shutdown().await;
}
