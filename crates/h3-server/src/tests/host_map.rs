//! A host's own map on the server (E24 M8 T2c1; ADR-0018 points 11 and 12 as amended at E24 M8
//! T2): refused whole with nothing touched (each bound, a hostile file, rules not allowed, a map the
//! rules do not import, a game that does not start); a whole game created from it, the map stored
//! by its digest before the journal that names it; restored from its stored file after a
//! restart on a server that offers no map; void when the file is missing or another, or its rules
//! are gone. The tests call the registry; the upload over the wire is `upload.rs`' (T2c2a).

use std::collections::BTreeMap;
use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_protocol::session::ConnId;
use h3_protocol::wire::{ClientMessage, Phase, ServerMessage};
use h3_sim::adventure::replay::map_content_hash;

use super::whole::{listed_until, map_listed, map_listed_as, next, voided};
use super::{fast, greeted, root};
use crate::client::Client;
use crate::config::{self, Config, Limits};
use crate::game::{ToGame, os_u64, outbox};
use crate::journal::whole as journal;
use crate::registry::{self, lock};
use crate::whole::host::{self, HostRules, Key, Refused};
use crate::{Running, start};

/// The duel map of the golden adventure replays: two players, AB's and SoD's content.
fn duel() -> Vec<u8> {
    fs::read(root().join("fixtures/maps/e08-duel-36.h3m")).unwrap()
}

/// Rules for hosts' maps on the duel map's packs and profile, their games without saves
/// (`loads.rs` has those with them).
pub(super) fn custom() -> config::HostRules {
    config::HostRules {
        id: String::from("custom"),
        packs: ["base", "ab", "sod"].map(String::from).to_vec(),
        profile: String::from("base:faithful"),
        ranking: vec![],
        options: BTreeMap::new(),
        difficulty: 1,
        computer: config::Computer::Fair,
        turn_minutes: None,
        level_up_ms: 60_000,
        battle_ms: 0,
        battle_increment_ms: 10_000,
        saves: false,
        seeds: None,
        test_clock: None,
    }
}

/// The test servers' configuration (two battle offers, no map offer) with [`custom`].
fn with_host_rules() -> Config {
    Config {
        host_rules: vec![custom()],
        ..super::config(fast())
    }
}

#[test]
fn a_hosts_map_is_refused_whole_and_touches_nothing() {
    let packs = root().join("packs");
    let compiled = |rules: &config::HostRules| Arc::new(HostRules::load(rules, &packs).unwrap());
    let rules = [compiled(&custom())];
    let data = std::env::temp_dir().join(format!("h3-server-host-{:016x}", os_u64().unwrap()));
    let limits = Limits::default();
    let bytes = duel();
    // Accepted: an offer under the rules' id, the map's own name and players, every one a seat;
    // a replay's file named by its content hash; nothing written.
    let file = (bytes.clone(), &[][..]);
    let map = host::accept(&rules, "custom", file, (&limits, &data)).unwrap();
    let hash = map_content_hash(&bytes);
    assert_eq!(
        (map.offer.id.as_str(), map.offer.info.players.len()),
        ("custom", 2)
    );
    assert!(!map.offer.info.name.is_empty(), "the map's own name");
    assert!(map.offer.setup.players.iter().all(|p| p.human));
    assert_eq!(map.offer.map.content_hash, hash);
    assert_eq!(map.offer.map.path, format!("{hash:016x}.h3m"));
    assert_eq!(map.offer.info.map.content_hash.0, hash);
    assert_eq!(*map.bytes, *bytes);
    // Each refusal is the whole answer.
    let accept = |rules: &[Arc<HostRules>], named: &str, bytes: &[u8], limits: &Limits| {
        host::accept(rules, named, (bytes.to_vec(), &[]), (limits, &data)).map(|_| ())
    };
    let unreadable = |r: Result<(), Refused>| matches!(r, Err(Refused::Unreadable(_)));
    assert_eq!(
        accept(&[], "custom", &bytes, &limits),
        Err(Refused::NoSuchRules),
        "a server without host rules takes no host's map"
    );
    assert_eq!(
        accept(&rules, "duel-map", &bytes, &limits),
        Err(Refused::NoSuchRules)
    );
    let file = Limits {
        host_map_file_bytes: bytes.len() - 1,
        ..limits
    };
    assert_eq!(
        accept(&rules, "custom", &bytes, &file),
        Err(Refused::TooLarge)
    );
    let inflated = Limits {
        host_map_bytes: 4096,
        ..limits
    };
    assert_eq!(
        accept(&rules, "custom", &bytes, &inflated),
        Err(Refused::TooLarge)
    );
    // Hostile files: none, not gzip, cut short, a byte of its deflate stream changed.
    let mut mutated = bytes.clone();
    mutated[bytes.len() / 2] ^= 0x5a;
    for hostile in [
        &[][..],
        b"not a map at all",
        &bytes[..bytes.len() / 2],
        &mutated,
    ] {
        assert!(unreadable(accept(&rules, "custom", hostile, &limits)));
    }
    // RoE's rules lack the map's AB and SoD content: its import refuses it.
    let roe = config::HostRules {
        packs: vec![String::from("base")],
        ..custom()
    };
    let refused = accept(&[compiled(&roe)], "custom", &bytes, &limits);
    assert!(
        matches!(&refused, Err(Refused::Unimportable(why)) if why.contains("lacks")),
        "{refused:?}"
    );
    // A difficulty the game does not have: its game does not start.
    let impossible = config::HostRules {
        difficulty: 9,
        ..custom()
    };
    let refused = accept(&[compiled(&impossible)], "custom", &bytes, &limits);
    assert!(
        matches!(refused, Err(Refused::CannotStart(_))),
        "{refused:?}"
    );
    assert!(!data.exists(), "no refusal wrote anything");
}

/// `client`'s `GameJoined` for `player`'s seat, the messages before it skipped.
async fn joined(client: &mut Client, player: u8) {
    next(client, |m| {
        matches!(m, ServerMessage::GameJoined { player: p, .. } if p == player).then_some(())
    })
    .await;
}

/// A client's join of `player`'s seat of game `game` with `token`.
fn join(game: u32, player: u8, token: Option<String>) -> ClientMessage {
    ClientMessage::GameJoin {
        game,
        player,
        token,
    }
}

/// A copy of the data directory `data` (its stored maps, its whole games' journals and the files
/// beside them), as a crash leaves it.
fn copied(data: &Path, name: &str) -> PathBuf {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let path = entry.unwrap().path();
            let target = to.join(path.file_name().unwrap());
            if path.is_dir() {
                copy(&path, &target);
            } else {
                fs::copy(&path, &target).unwrap();
            }
        }
    }
    let to = data.with_extension(name);
    copy(data, &to);
    to
}

/// Starts a server of `config` on the data directory `data`: whether it lists whole game `game`
/// again, and the void journals' names.
async fn restored_in(config: &Config, data: PathBuf, game: u32) -> (bool, Vec<String>) {
    let config = Config {
        server: config::Server {
            data: data.clone(),
            ..config.server.clone()
        },
        ..config.clone()
    };
    let running: Running = start(&config).await.unwrap();
    let listed = map_listed(&running).await.1.iter().any(|g| g.game == game);
    running.shutdown().await;
    (listed, voided(&data))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_game_of_a_hosts_map_is_stored_journaled_and_restored_from_its_file() {
    let config = with_host_rules();
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let bytes = duel();
    let map = registry::accept_host_map(&running.registry, ("custom", &[]), bytes.clone()).unwrap();
    let hash = map.offer.map.content_hash;
    assert!(!host::dir(&data).exists(), "accepted, nothing stored yet");
    assert_eq!(
        registry::accept_host_map(&running.registry, ("other", &[]), bytes.clone()).map(|_| ()),
        Err(Refused::NoSuchRules)
    );
    // Its creator (a connection of the test's own) takes the first seat: the game's thread
    // stores the map, then creates its journal, which names it.
    let creator = ConnId(u64::MAX);
    let (to, _from) = outbox(64, 1 << 20);
    let localhost = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let asked = (map, (0, Vec::new()), false);
    let (game, to_game) =
        registry::create_host_map(&running.registry, localhost, asked, (creator, to, None))
            .unwrap();
    listed_until(&running, |games| {
        games
            .iter()
            .any(|g| g.game == game && g.offer == "custom" && g.open == [1])
    })
    .await;
    let key = Key::of(&bytes);
    assert_eq!(fs::read(host::file(&data, key)).unwrap(), bytes);
    let path = journal::dir(&data).join(format!("{game}.journal"));
    let read = journal::read(&path).unwrap();
    assert_eq!(
        (read.start.format, read.start.offer.as_str()),
        (journal::GAME_JOURNAL_FORMAT_VERSION, "custom")
    );
    assert_eq!(read.start.map, Some(key.text()));
    let replay = h3_files::adventure::parse_replay(&read.start.replay).unwrap();
    assert_eq!(
        (replay.map.content_hash, replay.map.path.as_str()),
        (hash, format!("{hash:016x}.h3m").as_str())
    );
    // A client takes the other seat and the game starts; the creator leaves, and another client
    // re-takes its seat with its token (from the operator's copy in the journal).
    let mut b = greeted(&running).await;
    b.send(&join(game, 1, None)).await.unwrap();
    joined(&mut b, 1).await;
    map_listed_as(&running, game, Some(Phase::Running)).await;
    to_game
        .send(ToGame::Closed { conn: creator })
        .await
        .unwrap();
    lock(&running.registry).unbind(game, &to_game);
    let t0 = read.start.tokens[0].clone();
    let mut a = greeted(&running).await;
    a.send(&join(game, 0, Some(t0.clone()))).await.unwrap();
    joined(&mut a, 0).await;
    // A second game of the same map shares its file.
    let again =
        registry::accept_host_map(&running.registry, ("custom", &[]), bytes.clone()).unwrap();
    let (to, _from_second) = outbox(64, 1 << 20);
    let asked = (again, (1, Vec::new()), false);
    let (second, _) = registry::create_host_map(
        &running.registry,
        localhost,
        asked,
        (ConnId(7 << 40), to, None),
    )
    .unwrap();
    listed_until(&running, |games| games.iter().any(|g| g.game == second)).await;
    let stored: Vec<_> = fs::read_dir(host::dir(&data)).unwrap().collect();
    assert_eq!(stored.len(), 1, "one file per map");
    running.shutdown().await;
    // A restart restores the started game from its stored map, on a server that offers no map at
    // all; a seat re-takes it with its token.
    let crashed = copied(&data, "crashed");
    let restarted = start(&config).await.unwrap();
    map_listed_as(&restarted, game, Some(Phase::Running)).await;
    let mut a = greeted(&restarted).await;
    a.send(&join(game, 0, Some(t0))).await.unwrap();
    joined(&mut a, 0).await;
    restarted.shutdown().await;
    // A stored map that is missing, or whose bytes are another's, voids the game at a restart; so
    // do rules the server no longer has.
    let missing = copied(&crashed, "missing");
    fs::remove_file(host::file(&missing, key)).unwrap();
    let changed = copied(&crashed, "changed");
    let mut other = bytes.clone();
    other.push(0);
    fs::write(host::file(&changed, key), other).unwrap();
    let ruleless = Config {
        host_rules: vec![],
        ..config.clone()
    };
    for (config, data) in [
        (&config, missing),
        (&config, changed),
        (&ruleless, copied(&crashed, "ruleless")),
    ] {
        let (listed, void) = restored_in(config, data.clone(), game).await;
        assert!(!listed, "{}", data.display());
        assert!(
            void.iter()
                .any(|name| name.starts_with(&format!("{game}-"))),
            "{}: {void:?}",
            data.display()
        );
    }
    // The crash's copy itself restores, as the first restart did.
    let (listed, void) = restored_in(&config, crashed, game).await;
    assert!(listed && void.is_empty(), "{void:?}");
}

#[test]
fn rules_for_hosts_maps_and_their_bounds_are_configured() {
    let base = root();
    let parse = |text: &str| Config::parse(&format!("[content]\npacks = \"p\"\n{text}"), &base);
    let rules = "[[host_rules]]\nid = \"h\"\npacks = [\"base\"]\nprofile = \"p\"\n";
    let parsed = parse(rules).unwrap();
    assert!(
        parsed.offers.is_empty() && parsed.maps.is_empty(),
        "host rules alone offer a game"
    );
    let h = &parsed.host_rules[0];
    assert_eq!(
        (
            h.id.as_str(),
            h.difficulty,
            h.computer,
            h.turn_minutes,
            h.seeds
        ),
        ("h", 1, config::Computer::Fair, None, None)
    );
    // The operator's seeds for a test or kit server (E24 M8 T4b), the game's and its computer's,
    // carried into a stored map's offer; a `[[map]]`'s alike.
    let pinned = parse(&format!("{rules}seeds = [5, 6]\n")).unwrap();
    let pinned = &pinned.host_rules[0];
    assert_eq!(pinned.seeds, Some((5, 6)));
    assert_eq!(pinned.offer(base.join("x.h3m"), 1).seeds, Some((5, 6)));
    let map =
        "[[map]]\nid = \"m\"\nfile = \"m.h3m\"\nhash = \"0x0\"\npacks = []\nprofile = \"p\"\n";
    assert_eq!(
        parse(&format!("{map}seeds = [0, 7]\n")).unwrap().maps[0].seeds,
        Some((0, 7))
    );
    // As a stored map's `[[map]]`: its id, the map's own name, the file and hash it names.
    let offer = h.offer(base.join("maps/x.h3m"), 0xab);
    assert_eq!(
        (offer.id.as_str(), offer.name.clone(), offer.hash.as_str()),
        ("h", None, "0x00000000000000ab")
    );
    assert_eq!(
        (offer.packs.clone(), offer.clock()),
        (h.packs.clone(), {
            let map = "[[map]]\nid = \"m\"\nfile = \"m.h3m\"\nhash = \"0x0\"\npacks = []\nprofile = \"p\"\n";
            parse(map).unwrap().maps[0].clock()
        })
    );
    let map =
        "[[map]]\nid = \"h\"\nfile = \"m.h3m\"\nhash = \"0x0\"\npacks = []\nprofile = \"p\"\n";
    let offer = "[[offer]]\nid = \"h\"\nscenario = \"s.toml\"\n";
    for (text, why) in [
        (format!("{rules}{rules}"), "a taken id"),
        (format!("{map}{rules}"), "a map's id"),
        (format!("{offer}{rules}"), "an offer's id"),
        (rules.replace("id = \"h\"", "id = \"\""), "an empty id"),
        (
            format!("{rules}turn_minutes = 3\n"),
            "not the original's turn",
        ),
        (
            format!("{rules}file = \"m.h3m\"\n"),
            "the host provides the file",
        ),
        (String::new(), "no offer, map or host rules"),
    ] {
        assert!(parse(&text).is_err(), "{why}");
    }
    // The bounds of a host's map: `h3_map::Limits`' by default but for the file's, 1 MiB (E24 M8
    // T2c3b: its fetch in one frame within `outbound_bytes`), and the inflated map's, 4 MiB (E24 M8
    // T9: a game keeps its texts); lower ones allowed, higher not.
    let defaults = h3_map::Limits::default();
    let limits = Limits::default();
    assert_eq!(
        limits.host_map(),
        h3_map::Limits {
            max_file_bytes: 1 << 20,
            max_map_bytes: 4 << 20,
            ..defaults
        }
    );
    // The parser's own bound fits only with a larger queue for a slow client: the file's fetch,
    // base64 in one frame, must fit it.
    let whole = format!("host_map_file_bytes = {}", defaults.max_file_bytes);
    assert!(parse(&format!("{rules}[limits]\n{whole}\n")).is_err());
    let room = format!(
        "{whole}\nhost_map_bytes = {}\noutbound_bytes = {}",
        defaults.max_map_bytes,
        6 << 20
    );
    let room = parse(&format!("{rules}[limits]\n{room}\n")).unwrap();
    assert_eq!(room.limits.host_map(), defaults);
    let lower = parse(&format!(
        "{rules}[limits]\nhost_map_file_bytes = 65536\nhost_map_bytes = 262144\n"
    ));
    let lower = lower.unwrap().limits.host_map();
    assert_eq!(
        (lower.max_file_bytes, lower.max_map_bytes, lower.max_objects),
        (65_536, 262_144, defaults.max_objects)
    );
    for bound in [
        format!("host_map_file_bytes = {}", defaults.max_file_bytes + 1),
        format!("host_map_bytes = {}", defaults.max_map_bytes + 1),
        String::from("host_map_file_bytes = 0"),
        String::from("host_map_bytes = 0"),
        String::from("host_map_piece_ms = 999"),
        // A file of 1 MiB fits its minute at the pace in full pieces, each a whole frame (E24 M8
        // T9): 346 frames of 4 KiB here, not the file's bytes alone.
        String::from("host_map_upload_rate = 20000"),
    ] {
        assert!(
            parse(&format!("{rules}[limits]\n{bound}\n")).is_err(),
            "{bound}"
        );
    }
}
