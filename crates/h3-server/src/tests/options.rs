//! E18's setup on the wire (E16 M7 T4; ADR-0031 points 2, 5 and 6): an offer's packs' ranking and
//! game options compile into its games' ruleset; the lobby and the manifest name the load order
//! and the options off their defaults; a game on an option off its default is played to its end
//! and its replay verifies (on the packs with the option, not without it); an offer whose setup
//! does not compile stops the start. On a fresh packs directory: the repository's packs copied,
//! `synthetic` with game options, and `extra`, a pack on `base` of nothing but options.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use h3_pack_battle::OptionEntry;
use h3_protocol::wire::{ClientMessage, GameOption, OptionValue, PackRef, Seat, ServerMessage};

use super::whole::{map_listed, next, started_with};
use super::whole_end::{archived, ends, goal_map, golden, verifies};
use super::{GAME_TIME, config, fast, fetched_replay, greeted, play, replay_file, root};
use crate::config::{BotSeat, Config, Content, MapOffer, Offer};
use crate::{game, start, whole};

/// The options a test pack declares: one of each kind.
const OPTIONS: &str = "[[option]]\nname = \"fast\"\nkind = \"bool\"\ndefault = false\n\n\
    [[option]]\nname = \"growth\"\nkind = \"choice\"\n\
    choices = [\"none\", \"weekly\", \"daily\"]\ndefault = \"weekly\"\n\n\
    [[option]]\nname = \"guard\"\nkind = \"int\"\nmin = 50\nmax = 200\ndefault = 100\n";

/// A fresh packs directory: the repository's `base`, `ab`, `sod` and `synthetic` copied, the
/// last with the options [`OPTIONS`], and `extra` (on `base`) with them alone.
fn packs() -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("h3-server-packs-{:016x}", game::os_u64().unwrap()));
    for id in ["base", "ab", "sod", "synthetic"] {
        copy(&root().join("packs").join(id), &dir.join(id));
    }
    fs::write(dir.join("synthetic/options.toml"), OPTIONS).unwrap();
    fs::create_dir_all(dir.join("extra")).unwrap();
    let extra = "[pack]\nid = \"extra\"\nversion = \"0.1.0\"\ndepends = [\"base\"]\n";
    fs::write(dir.join("extra/core.toml"), extra).unwrap();
    fs::write(dir.join("extra/options.toml"), OPTIONS).unwrap();
    dir
}

/// Copies the directory `from` to `to`, recursively.
fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let (path, name) = entry.map(|e| (e.path(), e.file_name())).unwrap();
        if path.is_dir() {
            copy(&path, &to.join(name));
        } else {
            fs::copy(&path, to.join(name)).unwrap();
        }
    }
}

/// An options table of a configuration.
fn chosen(pairs: &[(&str, OptionEntry)]) -> BTreeMap<String, OptionEntry> {
    (pairs.iter())
        .map(|(key, value)| (String::from(*key), value.clone()))
        .collect()
}

/// The wire's option `key` of `value`.
fn option(key: &str, value: OptionValue) -> GameOption {
    GameOption {
        key: String::from(key),
        value,
    }
}

/// The ids of `packs`, in their order.
fn ids(packs: &[PackRef]) -> Vec<&str> {
    packs.iter().map(|p| p.id.as_str()).collect()
}

/// The duel against the server's bot on the packs `packs`, its options `options` instead of the
/// scenario's (none).
fn duel(packs: &Path, options: Option<BTreeMap<String, OptionEntry>>) -> Offer {
    Offer {
        id: String::from("bot"),
        scenario: packs.join("synthetic/scenarios/duel.toml"),
        profile: None,
        ranking: None,
        options,
        bots: vec![BotSeat::Defender],
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_battle_on_a_game_option_is_played_and_its_replay_verifies() {
    let packs = packs();
    // `guard` at its default: not named.
    let options = chosen(&[
        (
            "option.synthetic.growth",
            OptionEntry::Choice(String::from("daily")),
        ),
        ("option.synthetic.guard", OptionEntry::Int(100)),
    ]);
    let config = Config {
        content: Content {
            packs: packs.clone(),
        },
        offers: vec![duel(&packs, Some(options))],
        ..config(fast())
    };
    let running = start(&config).await.unwrap();
    let named = [option(
        "option.synthetic.growth",
        OptionValue::Choice(String::from("daily")),
    )];
    // The lobby names the option off its default.
    let mut lobby = greeted(&running).await;
    let list = ClientMessage::ListGames { seq: 3 };
    lobby.send(&list).await.unwrap();
    let Some(ServerMessage::Games { offers, .. }) = lobby.recv().await else {
        panic!("no list")
    };
    lobby.close().await;
    assert_eq!(offers[0].options, named);
    // The seat's manifest too.
    let mut a = greeted(&running).await;
    a.create("bot", Seat::Attacker).await.unwrap();
    let Some(ServerMessage::GameCreated { game, .. }) = a.recv().await else {
        panic!("not created")
    };
    let Some(ServerMessage::Joined { manifest, .. }) = a.recv().await else {
        panic!("not joined")
    };
    assert_eq!(manifest.options, named);
    assert_eq!(manifest.ruleset_hash, offers[0].ruleset_hash);
    assert!(matches!(
        a.recv().await,
        Some(ServerMessage::Snapshot { .. })
    ));
    let (mut a, seen) = tokio::time::timeout(GAME_TIME, play(a, 3)).await.unwrap();
    assert!(matches!(seen.last(), Some(ServerMessage::GameEnded { .. })));
    // Its replay records the option and verifies on its packs, not on the packs without it.
    fetched_replay(&mut a, &config, game).await;
    let path = replay_file(&config.server.data, game);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("option.synthetic.growth"), "{text}");
    assert!(h3_files::verify_file(&path, &root().join("packs")).is_err());
    running.shutdown().await;
    fs::remove_dir_all(&packs).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_whole_game_on_a_ranking_and_an_option_ends_and_its_replay_verifies() {
    let packs = packs();
    let (seed, command) = golden();
    // `extra` ranked before `ab`: loaded second, where its id would put it third.
    let map = MapOffer {
        packs: ["base", "ab", "sod", "extra"].map(String::from).to_vec(),
        ranking: vec![String::from("extra"), String::from("ab")],
        options: chosen(&[("option.extra.fast", OptionEntry::Bool(true))]),
        ..goal_map(seed)
    };
    let config = Config {
        content: Content {
            packs: packs.clone(),
        },
        maps: vec![map],
        ..config(fast())
    };
    let data = &config.server.data;
    let running = start(&config).await.unwrap();
    let (maps, _) = map_listed(&running).await;
    assert_eq!(ids(&maps[0].packs), ["base", "extra", "ab", "sod"]);
    assert_eq!(
        maps[0].options,
        [option("option.extra.fast", OptionValue::Bool(true))]
    );
    // The first player's move ends the game.
    let (mut a, mut b, game, _) = started_with(&running, "goal-map", Some(true)).await;
    let command = h3_protocol::map::game::command(&command);
    a.send(&ClientMessage::GameCommand { seq: 0, command })
        .await
        .unwrap();
    for client in [&mut a, &mut b] {
        next(client, |m| ends(&m).then_some(())).await;
    }
    // Its archived replay records the load order and the option, and verifies on its packs.
    let (file, _) = archived(&data.join("replays"), game);
    let replay = h3_files::adventure::parse_replay(&fs::read_to_string(&file).unwrap()).unwrap();
    let order: Vec<&str> = (replay.header.packs.iter())
        .map(|(id, _)| id.as_str())
        .collect();
    assert_eq!(order, ["base", "extra", "ab", "sod"]);
    assert_eq!(replay.header.options.len(), 1);
    assert_eq!(verifies(&file, &config), 1);
    // `h3-server record` plays it on its header's setup too.
    let maps = root().join("fixtures/maps");
    assert!(crate::record::record_replay(&file, &packs, &maps, game).is_ok());
    a.close().await;
    b.close().await;
    running.shutdown().await;
    fs::remove_dir_all(&packs).unwrap();
}

#[tokio::test]
async fn an_offer_whose_setup_does_not_compile_stops_the_start() {
    let packs = packs();
    let (seed, _) = golden();
    // Each refused with the compile's error, naming the offer.
    let bad_options = [
        ("option.synthetic.nothing", OptionEntry::Bool(true)),
        ("option.synthetic.guard", OptionEntry::Int(500)),
        ("option.synthetic.growth", OptionEntry::Bool(true)),
        ("option.extra.fast", OptionEntry::Bool(true)),
    ];
    for (key, value) in bad_options.clone() {
        let offer = duel(&packs, Some(chosen(&[(key, value)])));
        let error = game::Offer::load(&offer, &packs).unwrap_err();
        assert!(error.to_string().contains("offer `bot`"), "{error}");
    }
    let ranked = Offer {
        ranking: Some(vec![String::from("sod")]),
        ..duel(&packs, None)
    };
    assert!(game::Offer::load(&ranked, &packs).is_err());
    for map in [
        MapOffer {
            ranking: vec![String::from("synthetic")],
            ..goal_map(seed)
        },
        MapOffer {
            options: chosen(&[("option.extra.fast", OptionEntry::Bool(true))]),
            ..goal_map(seed)
        },
    ] {
        let error = whole::MapOffer::load(&map, &packs).unwrap_err();
        assert!(error.to_string().contains("map `goal-map`"), "{error}");
    }
    // The setup chosen by the offer compiles: the scenario's otherwise.
    let on = duel(
        &packs,
        Some(chosen(&[(
            "option.synthetic.fast",
            OptionEntry::Bool(true),
        )])),
    );
    let loaded = game::Offer::load(&on, &packs).unwrap();
    assert_eq!(
        loaded.info.options,
        [option("option.synthetic.fast", OptionValue::Bool(true))]
    );
    assert!(
        game::Offer::load(&duel(&packs, None), &packs)
            .unwrap()
            .info
            .options
            .is_empty()
    );
    // A server with a refused offer does not start.
    let config = Config {
        content: Content {
            packs: packs.clone(),
        },
        offers: vec![duel(&packs, Some(chosen(&[bad_options[0].clone()])))],
        ..config(fast())
    };
    assert!(start(&config).await.is_err());
    fs::remove_dir_all(&packs).unwrap();
}

#[test]
fn an_offers_ranking_and_options_are_configured() {
    let base = root();
    let text = "[content]\npacks = \"p\"\n\
        [[offer]]\nid = \"a\"\nscenario = \"s.toml\"\nranking = [\"x\", \"y\"]\n\
        [offer.options]\n\"option.x.on\" = true\n\"option.x.n\" = 3\n\"option.x.c\" = \"c\"\n\
        [[map]]\nid = \"m\"\nfile = \"m.h3m\"\nhash = \"0x0\"\npacks = [\"base\"]\n\
        profile = \"p\"\nranking = [\"base\"]\n[map.options]\n\"option.base.on\" = false\n";
    let parsed = Config::parse(text, &base).unwrap();
    let offer = &parsed.offers[0];
    assert_eq!(
        offer.ranking.as_deref(),
        Some(&[String::from("x"), String::from("y")][..])
    );
    assert_eq!(
        offer.options,
        Some(chosen(&[
            ("option.x.c", OptionEntry::Choice(String::from("c"))),
            ("option.x.n", OptionEntry::Int(3)),
            ("option.x.on", OptionEntry::Bool(true)),
        ]))
    );
    let map = &parsed.maps[0];
    assert_eq!(map.ranking, ["base"]);
    assert_eq!(
        map.options,
        chosen(&[("option.base.on", OptionEntry::Bool(false))])
    );
    // The offer's choices replace the scenario's, each apart; its profile too.
    let scenario = h3_content::RulesetSetup::new("s:p")
        .with_ranking(["z"])
        .with_options([("option.z.on", h3_content::OptionValue::Bool(true))]);
    let setup = offer.setup(scenario.clone());
    assert_eq!(setup.profile(), "s:p");
    assert_eq!(setup.ranking(), ["x", "y"]);
    assert_eq!(setup.options().len(), 3);
    let kept = Offer {
        profile: Some(String::from("o:p")),
        ranking: None,
        options: None,
        ..offer.clone()
    };
    let setup = kept.setup(scenario.clone());
    assert_eq!(
        (setup.profile(), setup.ranking(), setup.options()),
        ("o:p", scenario.ranking(), scenario.options())
    );
    assert_eq!(map.setup().ranking(), ["base"]);
}
