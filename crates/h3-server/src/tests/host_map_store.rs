//! What E24 M8 T9 made of the hosts' maps' store and acceptance (review R2-1 to R2-3, R2-6,
//! R2-8): a map made to share another's content hash never takes its file; a journal and a store
//! of format 2 still restore; a journal whose game starts as another is void; a journal that does
//! not read keeps every stored map; a map of more heroes or towns than a game has is refused
//! before its import; a game's texts are kept as far as they are told; and a map is judged as the
//! game it then is, with its own seed and players.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_game::{GameSetup, GameState};
use h3_map::writer::{self, MapObject, RandomHero, Terrain};
use h3_protocol::session::game::TEXT_BYTES;
use h3_protocol::wire::{ClientMessage, GoodbyeReason, Phase, ServerMessage};
use h3_sim::adventure::replay::map_content_hash;

use super::begin::choices;
use super::check::{checked, line};
use super::host_map::custom;
use super::host_map_kept::{goal_bytes, hosted, played, replay_of, with_goal_rules};
use super::whole::{game_joined, goodbye_after, map_listed, map_listed_as, next, voided};
use super::whole_end::{GOAL_MAP, ends, golden};
use super::{greeted, root};
use crate::check::VOID_GAMES;
use crate::config::{self, Limits};
use crate::journal::whole as journal;
use crate::start;
use crate::whole::host::{self, HostMap, HostRules, Key, Refused};

/// Twenty-four bytes for a gzip header's extra field (RFC 1952) with which the duel map's file has
/// the goal map's content hash (FNV-1a over 64 bits): computed in half a second by a lattice's
/// reduction, no search.
const COLLIDING: [u8; 24] = [
    0x31, 0x41, 0x33, 0x01, 0x2b, 0x4d, 0x1c, 0xd0, 0x12, 0x6f, 0x46, 0x62, 0x79, 0x3a, 0x53, 0x51,
    0x26, 0x2b, 0x6c, 0x7b, 0x4f, 0x5b, 0x44, 0x17,
];

/// The duel map as a file with the goal map's content hash.
fn colliding() -> Vec<u8> {
    let duel = fs::read(root().join("fixtures/maps/e08-duel-36.h3m")).unwrap();
    let (head, deflated) = duel.split_at(10);
    let mut file = head.to_vec();
    // FEXTRA: the field's length, then its bytes.
    file[3] |= 4;
    file.extend([24, 0]);
    file.extend(COLLIDING);
    file.extend(deflated);
    file
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_map_of_the_same_content_hash_takes_no_other_games_file() {
    let config = with_goal_rules(10);
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    // The fixture's own goal map, whose second player no human plays: its game runs at once.
    let (goal, crafted) = (fixture(), colliding());
    assert_eq!(map_content_hash(&crafted), map_content_hash(&goal));
    // A game of the goal map; the crafted file, a map of its own, makes another, which waits for
    // its second seat.
    let (mut victim, game) = hosted(&running, &goal).await;
    let (mut other, second) = hosted(&running, &crafted).await;
    for bytes in [&goal, &crafted] {
        let file = host::file(&data, Key::of(bytes));
        assert_eq!(&fs::read(file).unwrap(), bytes);
    }
    // Each game's end or abandon takes its own file alone.
    other.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye_after(&mut other).await, GoodbyeReason::Left);
    map_listed_as(&running, second, None).await;
    assert!(!host::file(&data, Key::of(&crafted)).exists());
    assert_eq!(fs::read(host::file(&data, Key::of(&goal))).unwrap(), goal);
    let command = h3_protocol::map::game::command(&golden().1);
    let command = ClientMessage::GameCommand { seq: 0, command };
    victim.send(&command).await.unwrap();
    next(&mut victim, |m| ends(&m).then_some(())).await;
    victim.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye_after(&mut victim).await, GoodbyeReason::Left);
    map_listed_as(&running, game, None).await;
    running.shutdown().await;
}

/// The goal map's file as the fixtures have it, whose content hash [`colliding`]'s is.
fn fixture() -> Vec<u8> {
    fs::read(root().join("fixtures/maps").join(GOAL_MAP)).unwrap()
}

/// A running game of [`fixture`]'s map (its one human's) on a server of `config`, then the
/// server's stop: its id and its journal's file.
async fn stopped_alone(config: &config::Config) -> (u32, PathBuf) {
    let running = start(config).await.unwrap();
    let (a, game) = hosted(&running, &fixture()).await;
    map_listed_as(&running, game, Some(Phase::Running)).await;
    running.shutdown().await;
    drop(a);
    let journal = journal::dir(&config.server.data).join(format!("{game}.journal"));
    (game, journal)
}

/// A running game of the goal map on a server of `config`, then the server's stop: its id and its
/// journal's file.
async fn stopped(config: &config::Config) -> (u32, PathBuf) {
    let running = start(config).await.unwrap();
    let (a, game) = hosted(&running, &goal_bytes()).await;
    let mut b = greeted(&running).await;
    let join = ClientMessage::GameJoin {
        game,
        player: 1,
        token: None,
    };
    b.send(&join).await.unwrap();
    game_joined(&mut b, game, 1).await;
    map_listed_as(&running, game, Some(Phase::Running)).await;
    running.shutdown().await;
    drop((a, b));
    let journal = journal::dir(&config.server.data).join(format!("{game}.journal"));
    (game, journal)
}

/// The journal at `path` with `change` made to its first line.
pub(super) fn rewritten(path: &Path, change: impl FnOnce(&mut serde_json::Value)) {
    let text = fs::read_to_string(path).unwrap();
    let (first, rest) = text.split_once('\n').unwrap();
    let mut line = serde_json::from_str(first).unwrap();
    change(&mut line);
    fs::write(path, format!("{line}\n{rest}")).unwrap();
}

/// The journal at `path` and its stored map, the file `map`, as a server before E24 M8 T9 left them
/// in the data directory `data`: the format, the map named by its content hash alone and its file,
/// returned, by the hash's digits.
pub(super) fn as_format_2(data: &Path, path: &Path, map: &[u8]) -> PathBuf {
    let hash = map_content_hash(map);
    rewritten(path, |line| {
        line["format"] = 2.into();
        line["map"] = format!("{hash:#018x}").into();
    });
    let old = host::dir(data).join(format!("{hash:016x}.h3m"));
    fs::rename(host::file(data, Key::of(map)), &old).unwrap();
    old
}

/// A check of `config` says that game `game`'s start is another's, and so the game void.
fn starts_as_another(config: &config::Config, game: u32) {
    let report = checked(config);
    let why = "; void: its start is not the one its journal says";
    assert!(line(&report, game).ends_with(why), "{}", report.text);
    assert_eq!(report.code, VOID_GAMES);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_journal_and_a_store_of_format_2_restore_and_no_upload_takes_the_file() {
    let config = with_goal_rules(10);
    let data = config.server.data.clone();
    let (game, path) = stopped_alone(&config).await;
    let goal = fixture();
    assert_eq!(journal::read(&path).unwrap().start.format, 3);
    let old = as_format_2(&data, &path, &goal);
    // The game restores from it, as a check says beforehand.
    let report = checked(&config);
    assert!(line(&report, game).ends_with("; kept"), "{}", report.text);
    let running = start(&config).await.unwrap();
    map_listed_as(&running, game, Some(Phase::Running)).await;
    assert_eq!(voided(&data), Vec::<String>::new());
    // A crafted upload of the same content hash is stored beside it.
    let (mut other, second) = hosted(&running, &colliding()).await;
    assert_eq!(fs::read(&old).unwrap(), goal);
    other.send(&ClientMessage::Leave {}).await.unwrap();
    assert_eq!(goodbye_after(&mut other).await, GoodbyeReason::Left);
    map_listed_as(&running, second, None).await;
    running.shutdown().await;
    // Another map under the old name voids the game: here one of the same content hash passes the
    // name's check, and the game it starts is not the journal's.
    fs::write(&old, colliding()).unwrap();
    starts_as_another(&config, game);
    let running = start(&config).await.unwrap();
    assert!(map_listed(&running).await.1.iter().all(|g| g.game != game));
    assert_eq!(voided(&data).len(), 1);
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_journal_whose_game_starts_as_another_is_void() {
    let config = with_goal_rules(10);
    let data = config.server.data.clone();
    let (game, path) = stopped(&config).await;
    // Its start's state hash another's: no command and no checkpoint tells it.
    let replay = journal::read(&path).unwrap().start.replay;
    let hash = h3_files::adventure::parse_replay(&replay)
        .unwrap()
        .final_hash;
    let hex = |hash: u64| format!("{hash:016x}");
    assert_eq!(replay.matches(&hex(hash)).count(), 1);
    let replay = replay.replace(&hex(hash), &hex(hash ^ 1));
    rewritten(&path, |line| line["replay"] = replay.into());
    starts_as_another(&config, game);
    let running = start(&config).await.unwrap();
    assert!(map_listed(&running).await.1.iter().all(|g| g.game != game));
    assert_eq!(voided(&data).len(), 1);
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_journal_that_does_not_read_keeps_every_stored_map() {
    let config = with_goal_rules(10);
    let data = config.server.data.clone();
    let running = start(&config).await.unwrap();
    let goal = goal_bytes();
    let stored = host::file(&data, Key::of(&goal));
    // A directory in a journal's place opens and does not read (or does not open), as a journal of
    // a failing disk, or without a file descriptor left.
    let unread = journal::dir(&data).join("999.journal");
    fs::create_dir_all(&unread).unwrap();
    let game = played(&running, &goal).await;
    assert!(replay_of(&data, game).is_some());
    assert!(stored.exists(), "whether another journal names it: unknown");
    running.shutdown().await;
    // So does one that names its map as no version of this server does; the start removes
    // neither's, and once every journal reads, the file goes.
    fs::remove_dir(&unread).unwrap();
    let void = data.join("void");
    fs::create_dir_all(&void).unwrap();
    let later = void.join("7-0000000000000001.journal");
    fs::write(&later, "{\"format\":9,\"map\":\"blake3:00\"}\n").unwrap();
    start(&config).await.unwrap().shutdown().await;
    assert!(stored.exists());
    // A first line that is no journal's, or none, names no map.
    fs::write(&later, "\u{0}\u{0}").unwrap();
    fs::write(void.join("8-0000000000000001.journal"), "").unwrap();
    start(&config).await.unwrap().shutdown().await;
    assert!(!stored.exists());
}

/// A map of 36 tiles a side with `objects`, both players anyone's, any town allowed, as a file.
fn written(objects: Vec<MapObject>) -> Vec<u8> {
    written_for(&[(true, true); 2], objects)
}

/// [`written`] for the first colours, each whether a human and whether the computer may play it.
fn written_for(kinds: &[(bool, bool)], objects: Vec<MapObject>) -> Vec<u8> {
    let mut players = [const { None }; 8];
    for (player, &(human, computer)) in players.iter_mut().zip(kinds) {
        *player = Some(writer::Player {
            human,
            computer,
            towns: 0x1ff,
        });
    }
    let map = writer::Map {
        name: String::from("Host"),
        description: String::new(),
        size: 36,
        terrain: Terrain::Grass,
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
    };
    writer::write(&map).unwrap()
}

/// A random hero of `owner` at `tile`.
fn random_hero(owner: u8, tile: (u8, u8)) -> MapObject {
    MapObject::RandomHero(RandomHero {
        tile,
        owner,
        experience: None,
        army: None,
        tight_formation: false,
    })
}

/// [`custom`]'s rules compiled.
fn compiled() -> Arc<HostRules> {
    Arc::new(HostRules::load(&custom(), &root().join("packs")).unwrap())
}

/// The map file `bytes` accepted under `rules` with the default limits, or why not.
fn accepted(rules: &Arc<HostRules>, bytes: &[u8]) -> Result<HostMap, Refused> {
    let host = (&Limits::default(), Path::new("/nonexistent-h3-data"));
    let rules = std::slice::from_ref(rules);
    host::accept(rules, "custom", (bytes.to_vec(), &[]), host)
}

#[test]
fn a_colour_no_human_may_play_is_the_computers() {
    // E24 M8 T10 (MCL-Q100): red anyone's, blue a human's alone, tan the computer's alone.
    let rules = compiled();
    let heroes = || {
        let tiles = [(4, 4), (14, 14), (24, 24)];
        (0..3).zip(tiles).map(|(p, tile)| random_hero(p, tile))
    };
    let seated = |kinds: &[(bool, bool)]| {
        let map = writer::gzip(&written_for(kinds, heroes().collect()));
        let offer = accepted(&rules, &map).unwrap().offer;
        let humans: Vec<bool> = offer.setup.players.iter().map(|p| p.human).collect();
        (humans, offer.info.kinds.clone())
    };
    use h3_protocol::wire::game::SeatKind;
    assert_eq!(
        seated(&[(true, true), (true, false), (false, true)]),
        (
            vec![true, true, false],
            vec![SeatKind::Any, SeatKind::Human, SeatKind::Computer]
        )
    );
    // No colour for a human: the first is one's, as the original's single game's.
    let computer = SeatKind::Computer;
    assert_eq!(
        seated(&[(false, true); 3]),
        (
            vec![true, false, false],
            vec![SeatKind::Any, computer, computer]
        )
    );
}

#[test]
fn a_map_of_more_heroes_or_towns_than_a_game_has_is_refused_before_its_import() {
    let rules = compiled();
    let town = |k: u8| {
        MapObject::Town(writer::Town {
            tile: (5 + k % 30, 5 + k / 30),
            template: writer::ObjectTemplate {
                class: writer::TOWN_OBJECT,
                ..writer::ObjectTemplate::hero(0)
            },
            owner: Some(0),
            garrison: None,
            tight_formation: false,
            buildings: writer::TownBuildings::Standard { fort: true },
        })
    };
    let tile = |k: u8| (1 + k % 30, 1 + k / 30);
    let heroes = |n: u8| (0..n).map(|k| random_hero(1, tile(k))).collect::<Vec<_>>();
    let why = |objects: Vec<MapObject>| match accepted(&rules, &writer::gzip(&written(objects))) {
        Err(Refused::CannotStart(why)) => why,
        other => panic!("{other:?}"),
    };
    // One hero more than the hero types; one town more than the bound.
    assert_eq!(
        why(heroes(157)),
        "its 157 heroes are more than the 156 hero types"
    );
    let towns: Vec<MapObject> = (0..=256u16).map(|k| town((k % 250) as u8)).collect();
    assert_eq!(why(towns), "its 257 towns are more than 256");
}

#[test]
fn a_games_texts_are_kept_as_far_as_they_are_told() {
    // A text of 64 KiB of the code page's three-byte characters, as a host's map may write one, a
    // town's among them; a short one whole.
    let long = "\u{20ac}".repeat(1 << 16);
    let texts = crate::whole::map_texts(h3_map::Texts {
        objects: vec![h3_map::texts::ObjectText {
            index: 0,
            kind: h3_map::texts::TextKind::Sign,
            text: long.clone(),
        }],
        timed: vec![long.clone(), String::from("short")],
        towns: vec![vec![long.clone()]],
        rumours: vec![long.clone()],
    });
    let cut = &long[..TEXT_BYTES / 3 * 3];
    let told = [
        &texts.objects[0].text,
        &texts.timed[0],
        &texts.towns[0][0],
        &texts.rumours[0],
    ];
    for text in told {
        assert_eq!(text, cut);
        assert!(text.capacity() <= TEXT_BYTES);
    }
    assert_eq!(texts.timed[1], "short");
}

/// A map whose start hangs on its draws: a random hero each of red's and blue's, two heroes free,
/// both red's and `blue` alone blue's, so that red's draw of `blue` leaves blue none. As a file,
/// the writer's map with its free heroes and their colours put in its header.
fn two_heroes(blue: u8) -> Vec<u8> {
    let map = written(vec![random_hero(0, (5, 5)), random_hero(1, (20, 20))]);
    // The writer's allowed heroes, 156 bits with the campaign's out, then no placeholders (four
    // bytes) and no hero of a colour of its own (one).
    let mut allowed = [0xff; 20];
    (allowed[0], allowed[18], allowed[19]) = (0xef, 1, 0);
    let at = (map.windows(20).position(|w| w == allowed)).expect("the header's allowed heroes");
    let mut file = map[..at].to_vec();
    file.extend([3]);
    file.extend([0; 19]);
    file.extend([0; 4]);
    // Heroes 0 and 1: each its own portrait, no name, the colours that may have it.
    file.push(2);
    for hero in 0..2 {
        file.extend([hero, 0xff, 0, 0, 0, 0]);
        file.push(if hero == blue { 3 } else { 1 });
    }
    file.extend(&map[at + 25..]);
    writer::gzip(&file)
}

/// `offer`'s game at `seed` with `setup`: whether it starts.
fn starts(offer: &crate::whole::MapOffer, setup: &GameSetup, seed: u64) -> bool {
    GameState::new(&offer.rules, setup, seed).is_ok()
}

#[test]
fn a_map_is_judged_as_the_game_it_then_is() {
    let rules = compiled();
    let file = two_heroes(0);
    // Accepted or refused by the seed the game then has: over some uploads, both.
    let (mut good, mut refused) = (0, 0);
    while good == 0 || refused == 0 {
        assert!(good + refused < 100, "{good} accepted, {refused} refused");
        match accepted(&rules, &file) {
            Ok(map) => {
                let (seed, _) = map.offer.seeds.expect("its game's seeds drawn");
                assert!(starts(&map.offer, &map.offer.setup, seed));
                good += 1;
            }
            Err(Refused::CannotStart(why)) => {
                assert!(why.starts_with("NoFreeHero"), "{why}");
                refused += 1;
            }
            Err(other) => panic!("{other:?}"),
        }
    }
}

#[test]
fn a_stored_map_whose_start_fails_at_another_seed_still_gives_its_game_back() {
    let rules = compiled();
    let random = crate::game::os_u64().unwrap();
    let data = std::env::temp_dir().join(format!("h3-server-stored-{random:016x}"));
    fs::create_dir_all(host::dir(&data)).unwrap();
    // At the seed 0 blue is left without a hero in the one of the two maps whose blue needs the
    // hero that seed gives red; at the seed each begun game has, it is not.
    let mut failing = 0;
    for blue in 0..2 {
        let file = two_heroes(blue);
        let begun = choices(&file, ("Host", ""), &[0, 1]);
        let named = std::slice::from_ref(&rules);
        let map = (0..100).find_map(|_| {
            let host = (&Limits::default(), data.as_path());
            host::begin(named, "custom", (file.clone(), &begun), host).ok()
        });
        let map = map.expect("a seed at which it starts");
        fs::write(host::file(&data, map.key), &file).unwrap();
        let stored = host::stored(named, ("custom", &map.key.text()), &data).unwrap();
        failing += u8::from(!starts(&stored, &stored.setup, 0));
    }
    assert_eq!(failing, 1);
    fs::remove_dir_all(&data).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_offered_maps_game_that_does_not_start_is_told_and_gone() {
    // The operator's map offered at the seed 0, at which it starts; its games' seed another, at
    // which it does not.
    let rules = compiled();
    let map = |blue| (blue, accepted(&rules, &two_heroes(blue)));
    let (blue, seed) = [0, 1]
        .into_iter()
        .find_map(|blue| {
            let offer = loop {
                if let (_, Ok(map)) = map(blue) {
                    break map.offer;
                }
            };
            let bad = (1..64).find(|&seed| !starts(&offer, &offer.setup, seed));
            starts(&offer, &offer.setup, 0).then(|| (blue, bad.expect("a bad seed")))
        })
        .expect("a map that starts at 0");
    let random = crate::game::os_u64().unwrap();
    let file = std::env::temp_dir().join(format!("h3-two-heroes-{random:016x}.h3m"));
    let bytes = two_heroes(blue);
    fs::write(&file, &bytes).unwrap();
    let offer = config::MapOffer {
        id: String::from("two-heroes"),
        seeds: Some((seed, 0)),
        ..custom().offer(file.clone(), map_content_hash(&bytes))
    };
    let config = config::Config {
        maps: vec![offer],
        ..super::config(super::fast())
    };
    let running = start(&config).await.unwrap();
    let mut a = greeted(&running).await;
    let create = ClientMessage::CreateMapGame {
        seq: 1,
        offer: String::from("two-heroes"),
        player: 0,
        spectators: None,
        computers: Vec::new(),
    };
    a.send(&create).await.unwrap();
    let Some(ServerMessage::GameCreated { seq: 1, game }) = a.recv().await else {
        panic!("not created")
    };
    assert_eq!(goodbye_after(&mut a).await, GoodbyeReason::Shutdown);
    map_listed_as(&running, game, None).await;
    running.shutdown().await;
    fs::remove_file(&file).unwrap();
}
