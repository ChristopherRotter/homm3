//! A game in setup begun (E24 M8 T7b2a; design-m8 §8.43): the host's file refused unless it is the
//! map its summary shows and its game starts with the records' choices; the game that begins has
//! them, and keeps them through its journal, a restart and its archived replay. The tests call the
//! registry; Begin over the wire: `setup_begin`.

use std::fs;
use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;
use std::sync::Arc;

use h3_content::{FactionId, HeroTypeId};
use h3_game::{BonusChoice, FactionChoice, Handicap};
use h3_map::{Limits as MapLimits, RawMap};
use h3_protocol::session::ConnId;
use h3_protocol::wire::game::GameObservation;
use h3_protocol::wire::setup::{
    MainHero, MapFormat, MapSummary, SLOTS, SetupBonus, SetupRecord, SummarySeat,
};
use h3_protocol::wire::{ClientMessage, Phase, ServerMessage};
use h3_sim::adventure::replay::PlayerChoices;
use tokio::sync::mpsc;

use super::host_map::custom;
use super::whole::{map_listed, map_listed_as, next};
use super::whole_end::{ends, golden};
use super::{config, fast, greeted, root};
use crate::client::Client;
use crate::config::{self, Config, Limits};
use crate::game::{ToGame, outbox};
use crate::journal::whole as journal;
use crate::registry::{self, lock};
use crate::whole::begin::{self, Choices};
use crate::whole::host::{self, HostMap, HostRules, Refused};
use crate::{Running, start};

/// The map file `name` of the fixtures.
pub(super) fn fixture(name: &str) -> Vec<u8> {
    fs::read(root().join("fixtures/maps").join(name)).unwrap()
}

/// The raw map of `bytes`.
fn raw(bytes: &[u8]) -> RawMap {
    h3_map::read(bytes, &MapLimits::default()).unwrap()
}

/// The choices of a setup on the map `bytes`, its texts `name` and `description`: the colours
/// `held` held, every record Random, normal, an unlimited turn.
pub(super) fn choices(bytes: &[u8], (name, description): (&str, &str), held: &[usize]) -> Choices {
    let mut humans = [false; SLOTS];
    held.iter().for_each(|&colour| humans[colour] = true);
    Choices {
        summary: MapSummary {
            name: String::from(name),
            description: String::from(description),
            ..begin::read(&raw(bytes))
        },
        records: [SetupRecord::default(); SLOTS],
        humans,
        difficulty: 1,
        duration: 10,
    }
}

/// [`custom`]'s rules compiled.
fn compiled() -> [Arc<HostRules>; 1] {
    [Arc::new(
        HostRules::load(&custom(), &root().join("packs")).unwrap(),
    )]
}

/// The file `bytes` begun with `choices` under `rules`, or why not.
fn begun(rules: &[Arc<HostRules>], bytes: &[u8], choices: &Choices) -> Result<HostMap, Refused> {
    let host = (&Limits::default(), Path::new("/nonexistent-h3-data"));
    host::begin(rules, "custom", (bytes.to_vec(), choices), host)
}

/// The description of a fixture map.
pub(super) fn description(bytes: &[u8]) -> String {
    String::from_utf8(raw(bytes).header.description.as_bytes().to_vec()).unwrap()
}

#[test]
fn a_file_begins_only_as_the_map_its_summary_shows() {
    let rules = compiled();
    let bytes = fixture("e10-start-36.h3m");
    let text = description(&bytes);
    let good = choices(&bytes, ("Start", &text), &[0, 1]);
    // The summary the fixture's README gives: red a Castle
    // and Valeska, blue any faction by choice, tan the
    // computer's Tower.
    let seat = |human, factions| SummarySeat {
        human,
        computer: true,
        factions,
        ..SummarySeat::default()
    };
    let none = SummarySeat::default();
    let summary = MapSummary {
        name: String::from("Start"),
        description: text,
        size: 36,
        levels: 1,
        format: Some(MapFormat::SoD),
        difficulty: 1,
        victory: None,
        standard: false,
        loss: None,
        seats: [
            SummarySeat {
                main_hero: Some(MainHero {
                    hero_type: 1,
                    portrait: None,
                }),
                ..seat(true, 1)
            },
            seat(true, 0x1ff),
            seat(false, 4),
            none,
            none,
            none,
            none,
            none,
        ],
        teams: [0, 1, 2, 3, 4, 5, 6, 7],
        save: None,
    };
    assert_eq!(good.summary, summary);
    assert!(begun(&rules, &bytes, &good).is_ok());
    // Each field the file does not say: another map.
    let changes: [fn(&mut MapSummary); 13] = [
        |s| s.name.push('!'),
        |s| s.name = String::from("Stars"),
        |s| s.name = String::from("Star"),
        |s| s.description.push('!'),
        |s| s.size = 72,
        |s| s.levels = 2,
        |s| s.format = None,
        |s| s.difficulty ^= 1,
        |s| s.victory = Some(4),
        |s| s.standard = true,
        |s| s.loss = Some(2),
        |s| s.seats[2].human = true,
        |s| s.teams[1] = 0,
    ];
    for (i, change) in changes.iter().enumerate() {
        let mut other = good.clone();
        change(&mut other.summary);
        let refused = begun(&rules, &bytes, &other).map(|_| ());
        assert_eq!(refused, Err(Refused::OtherMap), "change {i}");
    }
    // Another file than the one shown.
    let refused = begun(&rules, &fixture("e10-teams-36.h3m"), &good).map(|_| ());
    assert_eq!(refused, Err(Refused::OtherMap));
    // The rules and the file are judged as any host's map's.
    let refused = begun(&[], &bytes, &good).map(|_| ());
    assert_eq!(refused, Err(Refused::NoSuchRules));
    let refused = begun(&rules, b"no map", &good);
    assert!(
        matches!(refused, Err(Refused::Unreadable(_))),
        "{refused:?}"
    );
    assert_eq!(
        crate::whole::Failed::OtherMap.to_string(),
        "the file is not the selected map"
    );
}

/// The special conditions' codes as `h3-battle-client`'s scenario list reads them, on the fixture
/// maps of each; the goals whose standard victory always counts do whatever the file's flag.
#[test]
fn a_summary_names_each_condition_by_its_code() {
    let conditions = |name: &str| {
        let read = begin::read(&raw(&fixture(&format!("e10-{name}-36.h3m"))));
        (read.victory, read.loss)
    };
    for (goal, code) in [
        ("artifact", 0),
        ("creatures", 1),
        ("resources", 2),
        ("upgrade", 3),
        ("grail", 4),
        ("hero", 5),
        ("capture", 6),
        ("monster", 7),
        ("dwellings", 8),
        ("mines", 9),
        ("transport", 10),
    ] {
        assert_eq!(conditions(&format!("goal-{goal}")), (Some(code), None));
    }
    for (loss, code) in [("town", 0), ("hero", 1), ("time", 2)] {
        assert_eq!(conditions(&format!("loss-{loss}")).1, Some(code));
    }
    let mut map = raw(&fixture("e10-goal-artifact-36.h3m"));
    let flagged = |map: &mut RawMap, on: bool| {
        if let h3_map::model::Victory::Special { allow_standard, .. } = &mut map.victory {
            *allow_standard = on;
        }
        begin::read(map).standard
    };
    assert!(flagged(&mut map, false), "an artifact's always");
    let mut map = raw(&fixture("e10-goal-capture-36.h3m"));
    assert!(!flagged(&mut map, false) && flagged(&mut map, true));
}

#[test]
fn a_begun_games_choices_are_the_engines_to_judge() {
    let rules = compiled();
    // Both players' main towns generate their hero: red a Tower, blue a Necropolis.
    let bytes = fixture("e09-guild-36.h3m");
    let mut good = choices(&bytes, ("Guild", &description(&bytes)), &[0, 1]);
    (good.difficulty, good.duration) = (3, 2);
    good.records[0] = SetupRecord {
        town: Some(2),
        hero: Some(33),
        bonus: SetupBonus::Artifact,
        handicap: 1,
    };
    good.records[1] = SetupRecord {
        hero: Some(65),
        bonus: SetupBonus::Resource,
        ..SetupRecord::default()
    };
    let map = begun(&rules, &bytes, &good).unwrap();
    let chosen = PlayerChoices::of(&map.offer.setup);
    let fixed = |faction| FactionId::from_index(faction).map(FactionChoice::Fixed);
    let player = |colour, faction, hero, bonus, handicap| PlayerChoices {
        colour,
        human: true,
        faction: fixed(faction),
        hero: HeroTypeId::from_index(hero),
        bonus: Some(bonus),
        handicap,
    };
    let red = player(0, 2, 33, BonusChoice::Artifact, Handicap::Mild);
    let blue = player(1, 4, 65, BonusChoice::Resource, Handicap::None);
    assert_eq!(chosen, [red, blue]);
    // The setup's difficulty and turn, the rules' other times; the lobby's entry says so too.
    let offer = &map.offer;
    assert_eq!((offer.setup.difficulty, offer.info.difficulty), (3, 3));
    assert_eq!(offer.clock.turn_ms, Some(240_000));
    assert_eq!(offer.clock.level_up_ms, Some(60_000));
    // A colour no slot holds is the computer's, its hero the draw's whatever its record says.
    let mut alone = good.clone();
    alone.humans[1] = false;
    alone.duration = 10;
    let map = begun(&rules, &bytes, &alone).unwrap();
    let blue = PlayerChoices::of(&map.offer.setup)[1];
    assert_eq!((blue.human, blue.hero), (false, None));
    assert_eq!(map.offer.clock.turn_ms, None, "unlimited");
    // What the engine does not start: a hero of another town's, a town not the colour's, a hero
    // two colours pick, a difficulty there is not.
    let changes: [fn(&mut Choices); 4] = [
        |c| c.records[0].hero = Some(0),
        |c| c.records[0].town = Some(0),
        |c| c.records[1].hero = Some(33),
        |c| c.difficulty = 9,
    ];
    for (i, change) in changes.iter().enumerate() {
        let mut bad = good.clone();
        change(&mut bad);
        let refused = begun(&rules, &bytes, &bad);
        assert!(
            matches!(refused, Err(Refused::CannotStart(_))),
            "change {i}: {refused:?}"
        );
    }
    // A colour the map gives the computer alone.
    let bytes = fixture("e10-start-36.h3m");
    let tan = choices(&bytes, ("Start", &description(&bytes)), &[0, 2]);
    let refused = begun(&rules, &bytes, &tan);
    assert!(
        matches!(&refused, Err(Refused::CannotStart(why)) if why.contains("no human")),
        "{refused:?}"
    );
}

/// The game of `map` created on `running` for a connection of the test's own, which holds
/// player 0's seat, the colours no slot holds the computer's; its id and inbox.
fn created(running: &Running, map: &HostMap) -> (u32, mpsc::Sender<ToGame>) {
    let computers = (0..).zip(&map.offer.setup.players);
    let computers = computers.filter_map(|(p, player)| (!player.human).then_some(p));
    let asked = (map.clone(), (0, computers.collect()), false);
    let (to, _from) = outbox(64, 1 << 20);
    let localhost = IpAddr::V4(Ipv4Addr::LOCALHOST);
    registry::create_host_map(&running.registry, localhost, asked, (CREATOR, to, None)).unwrap()
}

/// The test's own connection.
const CREATOR: ConnId = ConnId(u64::MAX);

/// The creator leaves player 0's seat of the started game `game`.
async fn left(running: &Running, game: u32, to_game: &mpsc::Sender<ToGame>) {
    map_listed_as(running, game, Some(Phase::Running)).await;
    let closed = ToGame::Closed { conn: CREATOR };
    to_game.send(closed).await.unwrap();
    lock(&running.registry).unbind(game, to_game);
}

/// `client` takes `player`'s seat of game `game` with `token`: what it first sees of the game.
async fn seen(
    client: &mut Client,
    (game, player): (u32, u8),
    token: Option<&str>,
) -> GameObservation {
    let token = token.map(String::from);
    let join = ClientMessage::GameJoin {
        game,
        player,
        token,
    };
    client.send(&join).await.unwrap();
    next(client, |m| match m {
        ServerMessage::GameSnapshot { observation, .. } => Some(observation),
        _ => None,
    })
    .await
}

/// The test servers' configuration with [`custom`]'s rules, their games' seed `seed`.
fn hosting(seed: u64) -> Config {
    let rules = config::HostRules {
        seeds: Some((seed, 0)),
        ..custom()
    };
    Config {
        host_rules: vec![rules],
        ..config(fast())
    }
}

/// The game `running` begins of `bytes` with `choices`.
fn accepted(running: &Running, bytes: &[u8], choices: &Choices) -> HostMap {
    let begun = (bytes.to_vec(), choices);
    registry::begin_host_map(&running.registry, "custom", begun).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_begun_game_keeps_its_choices_through_a_restart() {
    let config = hosting(5);
    let running = start(&config).await.unwrap();
    let bytes = fixture("e10-start-36.h3m");
    let mut chosen = choices(&bytes, ("Start", &description(&bytes)), &[0, 1]);
    (chosen.difficulty, chosen.duration) = (0, 9);
    chosen.records[0].bonus = SetupBonus::Gold;
    chosen.records[1] = SetupRecord {
        town: Some(3),
        bonus: SetupBonus::Resource,
        handicap: 2,
        ..SetupRecord::default()
    };
    chosen.records[2].handicap = 1;
    let map = accepted(&running, &bytes, &chosen);
    let (game, to_game) = created(&running, &map);
    let mut blue = greeted(&running).await;
    let before = seen(&mut blue, (game, 1), None).await;
    left(&running, game, &to_game).await;
    // Journaled: every player's choices, the difficulty and the clock.
    let path = journal::dir(&config.server.data).join(format!("{game}.journal"));
    let line = journal::read(&path).unwrap().start;
    let replay = h3_files::adventure::parse_replay(&line.replay).unwrap();
    assert_eq!(replay.players, PlayerChoices::of(&map.offer.setup));
    let flags: Vec<_> = (replay.players.iter())
        .map(|p| (p.human, p.bonus, p.handicap))
        .collect();
    let random = Some(BonusChoice::Random);
    assert_eq!(
        flags,
        [
            (true, Some(BonusChoice::Gold), Handicap::None),
            (true, Some(BonusChoice::Resource), Handicap::Severe),
            (false, random, Handicap::Mild),
        ]
    );
    let inferno = FactionId::from_index(3).map(FactionChoice::Fixed);
    assert_eq!((replay.difficulty, replay.players[1].faction), (0, inferno));
    assert_eq!(line.clock.turn_ms, Some(1_800_000));
    blue.close().await;
    running.shutdown().await;
    // Restored from the journal over the rules' own difficulty, clock and all-human offer: blue
    // sees the game it began.
    let running = start(&config).await.unwrap();
    map_listed_as(&running, game, Some(Phase::Running)).await;
    let mut blue = greeted(&running).await;
    let after = seen(&mut blue, (game, 1), Some(&line.tokens[1])).await;
    assert_eq!(after, before);
    let listed = map_listed(&running).await.1;
    let listed = listed.iter().find(|g| g.game == game).unwrap();
    assert_eq!(listed.clock.turn_ms, Some(1_800_000));
    assert!(listed.open.is_empty(), "the computer's colour is no seat");
    blue.close().await;
    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_begun_games_archived_replay_verifies_with_its_choices() {
    let (seed, command) = golden();
    let config = hosting(seed);
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    let bytes = fixture("e10-goal-pickup-36.h3m");
    let mut chosen = choices(&bytes, ("Goals", &description(&bytes)), &[0]);
    chosen.difficulty = 4;
    chosen.records[0].bonus = SetupBonus::Gold;
    chosen.records[0].handicap = 1;
    let map = accepted(&running, &bytes, &chosen);
    let (game, to_game) = created(&running, &map);
    left(&running, game, &to_game).await;
    let path = journal::dir(data).join(format!("{game}.journal"));
    let token = journal::read(&path).unwrap().start.tokens[0].clone();
    let mut red = greeted(&running).await;
    seen(&mut red, (game, 0), Some(&token)).await;
    // Red's move ends it: its journal re-run and archived before the end is told.
    let command = h3_protocol::map::game::command(&command);
    red.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    next(&mut red, |m| ends(&m).then_some(())).await;
    let archived = fs::read_dir(data.join("replays/closed")).unwrap();
    let mut archived = archived.map(|entry| entry.unwrap().path());
    let toml = |path: &std::path::PathBuf| path.extension().is_some_and(|e| e == "toml");
    let replay = archived.find(toml).expect("no replay archived");
    let text = fs::read_to_string(&replay).unwrap();
    let read = h3_files::adventure::parse_replay(&text).unwrap();
    assert_eq!(read.players, PlayerChoices::of(&map.offer.setup));
    assert_eq!(read.difficulty, 4);
    let maps = data.join("fetched");
    fs::create_dir_all(&maps).unwrap();
    fs::copy(replay.with_extension("h3m"), maps.join(&read.map.path)).unwrap();
    let verified = h3_files::adventure::verify_file(&replay, &config.content.packs, &maps);
    assert_eq!(verified.unwrap().commands, 1);
    red.close().await;
    running.shutdown().await;
}
