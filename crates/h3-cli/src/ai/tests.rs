//! E05 T3c: `h3 ai bench` on the synthetic scenarios.

use std::path::PathBuf;

use super::bench::{BenchOptions, run};
use super::main;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn options(scenario: &str, threads: u32) -> BenchOptions {
    BenchOptions {
        scenario: root().join("packs/synthetic/scenarios").join(scenario),
        packs_dir: root().join("packs"),
        envs: 5,
        threads,
        calls: 60,
        seed: 3,
        max_steps: 0,
        encounters: None,
        preview: false,
    }
}

#[test]
fn every_chosen_action_applies_whatever_the_thread_count() {
    for scenario in ["full.toml", "siege.toml"] {
        let one = run(&options(scenario, 0)).unwrap();
        assert_eq!(one.steps, 5 * 60, "{scenario}");
        assert_eq!(one.refused, 0);
        for threads in [1, 3, 8] {
            let many = run(&options(scenario, threads)).unwrap();
            assert_eq!(
                (many.steps, many.episodes),
                (one.steps, one.episodes),
                "{scenario}, {threads} threads"
            );
        }
        // Writing the previews (AI-Q7 (b)) changes no play.
        let previewed = run(&BenchOptions {
            preview: true,
            ..options(scenario, 2)
        })
        .unwrap();
        assert_eq!(
            (previewed.steps, previewed.episodes),
            (one.steps, one.episodes)
        );
    }
    // A step limit ends episodes; the batch resets them in the same call.
    let limited = run(&BenchOptions {
        max_steps: 7,
        ..options("full.toml", 2)
    })
    .unwrap();
    assert!(limited.episodes >= 5 * (60 / 7), "{limited:?}");
}

#[test]
fn the_command_line() {
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let scenario = root().join("packs/synthetic/scenarios/duel.toml");
    let packs = root().join("packs");
    let ok = args(&[
        "bench",
        "--scenario",
        scenario.to_str().unwrap(),
        "--packs-dir",
        packs.to_str().unwrap(),
        "--envs",
        "3",
        "--threads",
        "2",
        "--calls",
        "5",
    ]);
    main(&ok).unwrap();
    main(&[ok.clone(), args(&["--preview", "true"])].concat()).unwrap();
    assert!(
        main(&[ok.clone(), args(&["--preview", "yes"])].concat())
            .unwrap_err()
            .contains("--preview")
    );
    assert!(main(&[]).unwrap_err().starts_with("usage"));
    assert!(
        main(&args(&["fly"]))
            .unwrap_err()
            .contains("unknown ai command")
    );
    assert!(
        main(&args(&["bench", "--envs"]))
            .unwrap_err()
            .contains("needs a value")
    );
    assert!(
        main(&args(&["bench", "--envs", "x"]))
            .unwrap_err()
            .contains("not a valid number")
    );
    assert!(
        main(&args(&["bench", "--fast", "1"]))
            .unwrap_err()
            .contains("unknown option --fast")
    );
    assert!(
        main(&args(&["bench", "now"]))
            .unwrap_err()
            .contains("unexpected argument")
    );
    let missing = args(&["bench", "--scenario", "nowhere.toml"]);
    assert!(main(&missing).is_err());
    let no_envs = [ok.clone(), args(&["--envs", "0"])].concat();
    assert!(main(&no_envs).unwrap_err().contains("at least one env"));
    // E05 T5b2: the encounter distribution, at its own weights or a curriculum's.
    let encounters = |w: &str| args(&["bench", "--encounters", w, "--envs", "2", "--calls", "5"]);
    main(&encounters("default")).unwrap();
    main(&encounters("0, 0, 1, 1, 0, 0")).unwrap();
    for bad in ["1,2", "a,b,c,d,e,f"] {
        assert!(
            main(&encounters(bad))
                .unwrap_err()
                .contains("not six weights")
        );
    }
    assert!(
        main(&encounters("0,0,0,0,0,0"))
            .unwrap_err()
            .contains("weights")
    );
}

/// E05 T5b2: the batch plays the encounter distribution, the neutral kinds' defender inside the
/// call, its episodes ending and restarting.
#[test]
fn the_bench_plays_the_encounters() {
    let report = run(&BenchOptions {
        encounters: Some([1, 1, 1, 1, 1, 1]),
        calls: 300,
        ..options("nowhere.toml", 2)
    })
    .unwrap();
    assert!(report.steps >= 5 * 300 && report.episodes > 0, "{report:?}");
}

/// E05 T5a: a map whose census is known, written with `h3-map`'s writer: grass with water along
/// the west edge (its coast the shore) and snow along the east edge; Pikemen (10) on the grass,
/// Griffins on the coast and Angels on a Clover Field, their counts drawn (the writer places
/// fixed creatures only); a Stronghold with a citadel among custom buildings and a Castle
/// without a fort.
fn census_map() -> Vec<u8> {
    use h3_map::writer as w;
    let template = |line: &str| w::ObjectTemplate::from_objects_txt(line).unwrap();
    let monster = |tile, line: &str, count| {
        w::MapObject::Monster(w::Monster {
            tile,
            template: template(line),
            count,
            disposition: 2,
            never_flees: false,
            fixed_count: false,
            treasure: None,
        })
    };
    let creature = |id: u16| {
        format!(
            "AvWPike.def 011111111111111111111111111111111111111111111111 \
             100000000000000000000000000000000000000000000000 111111111 000000100 54 {id} 2 0"
        )
    };
    let town = |faction: u32| {
        template(&format!(
            "AVCstrx0.def 000001110000011110001111111111111111111111111111 \
             001000000000000000000000000000000000000000000000 011111111 011111111 98 {faction} 1 0"
        ))
    };
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    players[0] = Some(w::Player {
        human: true,
        computer: true,
        towns: 0x1FF,
    });
    let map = w::Map {
        name: "Census".to_owned(),
        description: String::new(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: vec![
            w::Patch {
                terrain: w::Terrain::Water,
                from: (0, 0),
                to: (5, 35),
            },
            w::Patch {
                terrain: w::Terrain::Snow,
                from: (30, 0),
                to: (35, 35),
            },
        ],
        roads: Vec::new(),
        players,
        objects: vec![
            w::MapObject::Ground(w::Ground {
                tile: (20, 20),
                template: template(
                    "AVXcf0.def 111111111111111111111111111111111111111111111111 \
                     000000000000000000000000000000000000000000000000 111111111 011111111 222 0 0 1",
                ),
            }),
            monster((15, 15), &creature(0), 10),
            monster((6, 10), &creature(4), 0),
            monster((19, 19), &creature(12), 0),
            w::MapObject::Town(w::Town {
                tile: (14, 30),
                template: town(6),
                owner: None,
                garrison: None,
                tight_formation: false,
                buildings: w::TownBuildings::Custom {
                    built: [0x58, 0, 0, 0, 0, 0],
                    forbidden: [0; 6],
                },
            }),
            w::MapObject::Town(w::Town {
                tile: (26, 30),
                template: town(0),
                owner: None,
                garrison: None,
                tight_formation: false,
                buildings: w::TownBuildings::Standard { fort: false },
            }),
        ],
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    };
    w::gzip(&w::write(&map).unwrap())
}

#[test]
fn the_census_counts_a_known_map() {
    use super::census::{Census, original_rules, run, to_toml};

    let dir = std::env::temp_dir().join(format!("h3-ai-census-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (one, twin, broken) = (dir.join("a.h3m"), dir.join("b.h3m"), dir.join("c.h3m"));
    std::fs::write(&one, census_map()).unwrap();
    std::fs::write(&twin, census_map()).unwrap();
    std::fs::write(&broken, b"not a map").unwrap();
    std::fs::write(dir.join("notes.txt"), b"not read").unwrap();
    let rules = original_rules().unwrap();
    let files = super::census::map_files(std::slice::from_ref(&dir)).unwrap();
    assert_eq!(files, [one.clone(), twin.clone(), broken.clone()]);
    let (census, skipped): (Census, _) = run(&files, &rules).unwrap();
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0].path, broken);
    assert!(skipped[0].reason.starts_with("read:"), "{skipped:?}");

    assert_eq!(census.census.maps, 2);
    assert_eq!(
        (census.census.id.as_str(), census.census.version),
        ("census", 1)
    );
    let maps = &census.maps;
    assert_eq!((maps.roe, maps.ab, maps.sod, maps.two_levels), (0, 0, 2, 0));
    assert_eq!(maps.terrain_twins, 1);
    assert_eq!(
        (maps.size.s, maps.size.m + maps.size.l + maps.size.xl),
        (2, 0)
    );
    let tiles = &census.tiles;
    assert_eq!(tiles.total, 2 * 36 * 36);
    assert_eq!(tiles.water, 2 * 6 * 36);
    assert_eq!((tiles.land, tiles.impassable), (2 * 30 * 36, 0));
    assert_eq!((tiles.coast, tiles.underground_land), (2 * 36, 0));
    assert!(tiles.open_land < tiles.land && tiles.open_water == tiles.water);
    let open: u64 = census.place.iter().map(|p| p.open_land).sum();
    assert_eq!(open, tiles.open_land);

    let monsters = &census.monsters;
    assert_eq!((monsters.placements, monsters.fixed_count), (6, 2));
    let level = |l: &str| monsters.level.get(l).map(|c| (c.fixed, c.random));
    assert_eq!(
        (level("1"), level("3"), level("7"), level("2")),
        (Some((2, 0)), Some((2, 0)), Some((2, 0)), None)
    );
    let place = |terrain: &str, field: Option<&str>| {
        census
            .place
            .iter()
            .find(|p| p.terrain == terrain && p.battlefield.as_deref() == field)
            .map(|p| p.monsters)
    };
    assert_eq!(place("base:grass", None), Some(2));
    assert_eq!(place("base:desert", Some("base:shore")), Some(2));
    assert_eq!(place("base:grass", Some("sod:clover_field")), Some(2));
    assert_eq!(place("base:snow", None), Some(0));
    assert_eq!(census.objects.special_grounds, 2);
    assert_eq!(census.objects.guarded_piles, 0);
    let forts = |f: &str| {
        census
            .towns
            .get(f)
            .map(|t| (t.none, t.fort, t.citadel, t.castle))
    };
    assert_eq!(forts("base:stronghold"), Some((0, 0, 2, 0)));
    assert_eq!(forts("base:castle"), Some((2, 0, 0, 0)));

    // The file reads back as the census it was written from.
    let text = to_toml(&census).unwrap();
    assert!(text.starts_with("# The census"));
    let back: toml::Value = toml::from_str(&text).unwrap();
    assert_eq!(back["census"]["maps"].as_integer(), Some(2));
    assert_eq!(
        back["place"].as_array().map(Vec::len),
        Some(census.place.len())
    );

    // The command line: a folder, a file, `--out`; the errors.
    let args = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let out = dir.join("census.toml");
    main(&args(&[
        "census",
        one.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ]))
    .unwrap();
    let written: toml::Value = toml::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(written["census"]["maps"].as_integer(), Some(1));
    main(&args(&["census", one.to_str().unwrap()])).unwrap();
    assert!(
        main(&args(&["census"]))
            .unwrap_err()
            .contains("needs a maps folder")
    );
    assert!(
        main(&args(&["census", "x", "--fast", "1"]))
            .unwrap_err()
            .contains("unknown option --fast")
    );
    assert!(
        main(&args(&["census", "nowhere"]))
            .unwrap_err()
            .contains("no such file")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_towns_fort_is_its_highest_fort_building() {
    use super::census::fort_level;
    use h3_map::model::Buildings;
    let custom = |first: u8| Buildings::Custom {
        built: [first, 0, 0, 0, 0, 0],
        forbidden: [0; 6],
    };
    assert_eq!(fort_level(&Buildings::Standard { fort: false }), 0);
    assert_eq!(fort_level(&Buildings::Standard { fort: true }), 1);
    assert_eq!(fort_level(&custom(0x47)), 0); // a town hall, a city hall, a capitol, a tavern
    assert_eq!(fort_level(&custom(0x08)), 1);
    assert_eq!(fort_level(&custom(0x18)), 2);
    assert_eq!(fort_level(&custom(0x38)), 3);
}

/// E05 T9b, E06 T3a, T7c: `h3 ai eval`'s held-out sets are the Python evaluation's (the ladder's
/// row stands beside its table): the seeds and the report and neutral sets' sizes are one.
#[test]
fn the_eval_seeds_are_the_python_evaluations() {
    let python = include_str!("../../../../python/h3env/train/evaluate.py");
    let constant = |name: &str| {
        let prefix = format!("{name} = ");
        let value = python
            .lines()
            .find_map(|l| l.strip_prefix(prefix.as_str()))
            .unwrap()
            .replace('_', "");
        value.strip_prefix("0x").map_or_else(
            || value.parse().unwrap(),
            |hex| u64::from_str_radix(hex, 16).unwrap(),
        )
    };
    assert_eq!(constant("EVAL_SEED"), super::eval::EVAL_SEED);
    assert_eq!(constant("REPORT_V1_SEED"), super::eval::REPORT_V1_SEED);
    assert_eq!(
        constant("REPORT_V1_ENVS"),
        u64::from(super::eval::REPORT_V1_ENVS)
    );
    assert_eq!(constant("NEUTRAL_V1_SEED"), super::eval::NEUTRAL_V1_SEED);
    assert_eq!(
        constant("NEUTRAL_V1_ENVS"),
        u64::from(super::eval::NEUTRAL_V1_ENVS)
    );
}

/// E05 T7: `h3 ai eval` plays every ordered pair on the same episodes, the same way twice; the
/// bots win most games against Random; the ratings follow; its arguments are checked.
#[test]
fn the_eval_runner_rates_the_policies() {
    use super::eval::{self, EVAL_SEED, EvalOptions, Stratum};
    let options = EvalOptions {
        set: "v0".to_owned(),
        policies: eval::policies("random, greedy,aggressor").unwrap(),
        defender: None,
        strata: Stratum::v0(12, 4, EVAL_SEED, [0, 0, 1, 1, 1, 0]),
        max_steps: 2000,
    };
    let sampler = super::bench::sampler().unwrap();
    let report = eval::run(&sampler, &options).unwrap();
    assert_eq!(report, eval::run(&sampler, &options).unwrap());
    assert_eq!(report.names, ["random", "greedy", "aggressor"]);
    for a in 0..3 {
        for b in (0..3).filter(|&b| b != a) {
            assert_eq!(report.pairs[a][b][0].episodes, 12);
            let both = report.win_rate(a, b) + report.win_rate(b, a);
            assert!(both <= 1.0 + 1e-9, "{a} {b}: {both}");
            assert!(
                (report.value(a, b) + report.value(b, a)).abs() < 1e-6,
                "zero-sum"
            );
            assert!((0.0..0.5).contains(&report.interval(a, b)));
        }
    }
    assert!(report.win_rate(1, 0) > 0.5 && report.win_rate(2, 0) > 0.5);
    assert!(report.ratings[0].rating < report.ratings[1].rating.min(report.ratings[2].rating));
    let text = report.to_text();
    assert!(
        text.contains("win rate") && text.contains("Glicko-2") && !text.contains("win rate in"),
        "{text}"
    );
    assert!(eval::policies("random,minimax").is_err());
    let one = EvalOptions {
        policies: eval::policies("greedy").unwrap(),
        ..options
    };
    assert!(eval::run(&sampler, &one).is_err());
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert!(main(&words(&["eval", "--policies", "nobody"])).is_err());
    assert!(main(&words(&["eval", "--set", "v0", "--seed", "0xZZ"])).is_err());
    assert!(main(&words(&["eval", "--colour", "red"])).is_err());
    assert!(main(&words(&["eval", "--max-steps", "0"])).is_err());
    // E06 T7: the system actor is a policy the command names.
    let v0 = ["eval", "--set", "v0", "--policies", "random,system"];
    main(&words(
        &[&v0[..], &["--episodes", "2", "--envs", "2", "--seed", "7"]].concat(),
    ))
    .unwrap();
}

/// E06 T3a: the report set v1, one stratum per kind with a player on both sides, the first
/// episode of each env; the overall rate weighs the kinds as the distribution does (4 : 2 : 1),
/// its interval is the stratified one of design §5; the JSON table and the command line.
#[test]
fn the_report_set_is_stratified_by_kind() {
    use super::eval::{self, EvalOptions, EvalReport, PairResult, REPORT_V1_SEED, Stratum};
    let strata = Stratum::report_v1(2).unwrap();
    let described: Vec<_> = strata
        .iter()
        .map(|s| (s.name.as_str(), s.weight, s.seed, s.envs, s.per_env))
        .collect();
    assert_eq!(
        described,
        [
            ("hero", 100, REPORT_V1_SEED + 2, 2, 1),
            ("siege_hero", 50, REPORT_V1_SEED + 3, 2, 1),
            ("siege_garrison", 25, REPORT_V1_SEED + 4, 2, 1),
        ]
    );
    assert_eq!(strata[1].kinds, [0, 0, 0, 1, 0, 0]);
    assert!(Stratum::report_v1(0).is_err() && Stratum::report_v1(501).is_err());
    let options = EvalOptions {
        set: "report-v1".to_owned(),
        policies: eval::policies("random,aggressor").unwrap(),
        defender: None,
        strata,
        max_steps: 2000,
    };
    let report = eval::run(&super::bench::sampler().unwrap(), &options).unwrap();
    assert_eq!(report.episodes_per_pair(), 6);
    assert!((0..3).all(|s| report.pairs[0][1][s].episodes == 2));
    let by_kind: f64 = [4.0, 2.0, 1.0]
        .iter()
        .enumerate()
        .map(|(s, w)| w * report.stratum_rate(1, 0, s))
        .sum();
    assert!((report.win_rate(1, 0) - by_kind / 7.0).abs() < 1e-12);
    assert!(report.to_text().contains("win rate in siege_garrison"));
    let json = report.to_json();
    for key in [
        "\"set\": \"report-v1\"",
        "\"stratum\": \"siege_garrison\"",
        "\"seed\": \"0x5eede7a100010003\"",
        "\"engine\": {\"encounters\": 1",
        "\"by_stratum\": {\"hero\"",
        "\"defender\": null",
        "\"defender\": 0.",
    ] {
        assert!(json.contains(key), "{key}: {json}");
    }
    assert_eq!(json.matches('{').count(), json.matches('}').count());
    // Design §5: 0.75 on every kind and side, 500 games each, is ±1.8 points.
    let pair = |wins| PairResult {
        episodes: 500,
        wins,
        ..PairResult::default()
    };
    let known = EvalReport {
        strata: Stratum::report_v1(500).unwrap(),
        pairs: vec![
            vec![Vec::new(), vec![pair([375, 0]); 3]],
            vec![vec![pair([0, 375]); 3], Vec::new()],
        ],
        ..report
    };
    assert!((known.win_rate(0, 1) - 0.75).abs() < 1e-12);
    assert!(
        (known.interval(0, 1) - 0.0176).abs() < 1e-4,
        "{}",
        known.interval(0, 1)
    );
    // The command line: the set fixes its episodes; the table goes to a file.
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    for (bad, message) in [
        (&["--set", "v9"][..], "unknown set"),
        (&["--envs", "3"], "fixes its episodes"),
        (&["--encounters", "default"], "fixes its episodes"),
        (&["--episodes", "501"], "per kind"),
    ] {
        let error = main(&words(&[&["eval"][..], bad].concat())).unwrap_err();
        assert!(error.contains(message), "{error}");
    }
    let out = std::env::temp_dir().join(format!("h3-eval-{}.json", std::process::id()));
    let path = out.to_str().unwrap();
    let run = ["eval", "--episodes", "1", "--policies", "aggressor,greedy"];
    main(&words(&[&run[..], &["--json", path]].concat())).unwrap();
    let written = std::fs::read_to_string(&out).unwrap();
    std::fs::remove_file(&out).unwrap();
    assert!(written.starts_with("{\n  \"schema\": 3,") && written.contains("\"greedy\""));
    let nowhere = [&run[..], &["--json", "/nonexistent/dir/table.json"]].concat();
    assert!(main(&words(&nowhere)).is_err());
}

/// E06 T7c: the neutral set v1, one stratum per neutral kind at the census's shares, every policy
/// attacking the system actor (itself too): the attacker's rates alone, no ratings; its JSON and
/// the command line.
#[test]
fn the_neutral_set_attacks_the_system_actor() {
    use super::eval::{self, EvalOptions, EvalReport, NEUTRAL_V1_SEED, PairResult, Stratum};
    let strata = Stratum::neutral_v1(2).unwrap();
    let described: Vec<_> = strata
        .iter()
        .map(|s| (s.name.as_str(), s.weight, s.seed, s.envs, s.kinds))
        .collect();
    assert_eq!(
        described,
        [
            ("wandering", 780, NEUTRAL_V1_SEED, 2, [1, 0, 0, 0, 0, 0]),
            ("guards", 20, NEUTRAL_V1_SEED + 1, 2, [0, 1, 0, 0, 0, 0]),
            (
                "siege_neutral",
                25,
                NEUTRAL_V1_SEED + 5,
                2,
                [0, 0, 0, 0, 0, 1]
            ),
        ]
    );
    let error = Stratum::neutral_v1(501).unwrap_err();
    assert!(error.contains("neutral set v1"), "{error}");
    let (name, policy) = eval::NEUTRAL_DEFENDER;
    let options = EvalOptions {
        set: "neutral-v1".to_owned(),
        policies: eval::policies("random,greedy").unwrap(),
        defender: Some((name.to_owned(), policy)),
        strata,
        max_steps: 2000,
    };
    let report = eval::run(&super::bench::sampler().unwrap(), &options).unwrap();
    // The system actor joins the policies and attacks itself.
    assert_eq!(report.names, ["random", "greedy", "system"]);
    assert_eq!(report.defender, Some(2));
    assert_eq!(report.matchups(), [(0, 2), (1, 2), (2, 2)]);
    assert!(report.ratings.is_empty());
    for a in 0..3 {
        assert!((0..3).all(|s| report.pairs[a][2][s].episodes == 2));
        let by_kind: f64 = [780.0, 20.0, 25.0]
            .iter()
            .enumerate()
            .map(|(s, w)| w * report.side_rate(a, 2, s, 0))
            .sum();
        assert!((report.win_rate(a, 2) - by_kind / 825.0).abs() < 1e-12);
    }
    assert!((0..3).all(|s| report.pairs[2][0][s].episodes == 0));
    let text = report.to_text();
    assert!(
        text.contains("each attacking system") && !text.contains("Glicko-2"),
        "{text}"
    );
    let json = report.to_json();
    for key in [
        "\"set\": \"neutral-v1\"",
        "\"defender\": \"system\"",
        "\"system_policy\": ",
        "\"by_stratum\": {\"wandering\": {\"attacker\": ",
        "\"ratings\": []",
    ] {
        assert!(json.contains(key), "{key}: {json}");
    }
    assert!(!json.contains("\"defender\": 0."), "{json}");
    assert_eq!(json.matches('{').count(), json.matches('}').count());
    // One side: 0.75 on every kind, 500 games each, is ±3.6 points at these weights.
    let pair = PairResult {
        episodes: 500,
        wins: [375, 0],
        ..PairResult::default()
    };
    let known = EvalReport {
        strata: Stratum::neutral_v1(500).unwrap(),
        pairs: vec![
            vec![Vec::new(), vec![pair.clone(); 3]],
            vec![Vec::new(), vec![pair; 3]],
        ],
        names: vec!["greedy".to_owned(), "system".to_owned()],
        defender: Some(1),
        ..report
    };
    assert!((known.win_rate(0, 1) - 0.75).abs() < 1e-12);
    let shares: f64 = [780.0_f64, 20.0, 25.0]
        .iter()
        .map(|w| (w / 825.0).powi(2))
        .sum();
    let expected = 1.96 * (shares * 0.75 * 0.25 / 500.0).sqrt();
    assert!((known.interval(0, 1) - expected).abs() < 1e-12);
    // The command line: the set fixes its episodes; the system actor is in the default list.
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let neutral = ["eval", "--set", "neutral-v1"];
    let error = main(&words(&[&neutral[..], &["--seed", "1"]].concat())).unwrap_err();
    assert!(error.contains("neutral-v1 fixes its episodes"), "{error}");
    main(&words(&[&neutral[..], &["--episodes", "1"]].concat())).unwrap();
}

// covers: CPU-TRN-001
#[test]
fn the_computer_plays_the_town_maps_games_the_same_whether_checked_or_not() {
    use super::computer::{ComputerOptions, run};
    use h3_sim::computer::Variant;
    let options = ComputerOptions {
        map: root().join("fixtures/maps/e09-towns-36.h3m"),
        games: 2,
        days: 3,
        seed: 5,
        difficulty: 2,
        checked: true,
        worlds: false,
        variant: Variant::Faithful,
    };
    let checked = run(&options).unwrap();
    let unchecked = run(&ComputerOptions {
        checked: false,
        worlds: true,
        ..options.clone()
    })
    .unwrap();
    assert_eq!(checked.played, unchecked.played);
    assert_eq!((checked.played.day, checked.played.turns), (4, 12));
    // E31 T6e4b2: a world before each computer's command, the games unchanged.
    let commands = checked.played.commands - checked.played.battle_commands;
    assert_eq!((checked.worlds, unchecked.worlds), (0, commands));
    // E31 T6f2: the fair variant's games, checked, to the same day.
    let fair = run(&ComputerOptions {
        variant: Variant::Fair,
        ..options.clone()
    })
    .unwrap();
    assert_eq!(fair.played.day, 4);
    let map = root().join("fixtures/maps/e09-towns-36.h3m");
    let map = map.to_str().unwrap();
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    main(&words(&[
        "computer", "--map", map, "--games", "1", "--days", "1", "--worlds", "true",
    ]))
    .unwrap();
    let fair = ["computer", "--map", map, "--games", "1", "--days", "1"];
    main(&words(&[&fair[..], &["--variant", "fair"]].concat())).unwrap();
    let wrong = main(&words(&[&fair[..], &["--variant", "fairest"]].concat())).unwrap_err();
    assert!(wrong.contains("neither fair nor faithful"), "{wrong}");
    assert!(main(&words(&["computer", "--map", "nowhere.h3m"])).is_err());
    assert!(main(&words(&["computer", "--wrong", "1"])).is_err());
}

/// E31 T7e (AI-Q22, decision 3): without `--variant` the lane's commands play the fair variant, the
/// game's own computer player; the faithful original is named, as the gated workload names it, whose
/// count is `h3_game::computer::choose`'s.
#[test]
fn the_commands_play_the_fair_variant_unless_the_faithful_one_is_named() {
    use h3_sim::computer::Variant;
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let variant = |w: &[&str]| super::Args::parse(&words(w)).unwrap().variant();
    assert_eq!(variant(&[]), Ok(Variant::Fair));
    assert_eq!(variant(&["--variant", "fair"]), Ok(Variant::Fair));
    assert_eq!(variant(&["--variant", "faithful"]), Ok(Variant::Faithful));
    // A sweep's result names it.
    let out = std::env::temp_dir().join(format!("h3-ai-sweep-default-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let map = root().join("fixtures/maps/e09-towns-36.h3m");
    main(&words(&[
        "sweep",
        map.to_str().unwrap(),
        "--days",
        "1",
        "--profiles",
        "base:faithful",
        "--difficulties",
        "1",
        "--out",
        out.to_str().unwrap(),
    ]))
    .unwrap();
    let found = super::sweep::results(&out).unwrap();
    let variants: Vec<&str> = found.iter().map(|r| r.variant.as_str()).collect();
    assert_eq!(variants, ["fair"]);
    let _ = std::fs::remove_dir_all(&out);
    // The gated workload's arguments.
    let file = root().join("benches/ai/computer-turns-towns-36.toml");
    let baseline: toml::Table = std::fs::read_to_string(file).unwrap().parse().unwrap();
    let args: Vec<String> = baseline["workload"]["args"].clone().try_into().unwrap();
    assert_eq!(args[..2], ["ai", "computer"]);
    let named = super::Args::parse(&args[2..]).unwrap().variant();
    assert_eq!(named, Ok(Variant::Faithful));
    assert_eq!(
        baseline["workload"]["collect"].as_str(),
        Some("h3_game::computer::choose")
    );
}

/// E31 T5e1: the sweep plays `h3_sim::computer::play`'s games, resumes where its results stop,
/// records a game started twice without a result as lost and a map that does not read as
/// unplayable, and sums its results by map and size.
#[test]
fn the_sweep_plays_games_resumes_and_sums_them() {
    use super::sweep::{Outcome, SweepOptions, map_files, results, run, summary};
    use h3_sim::computer::Variant;
    let out = std::env::temp_dir().join(format!("h3-ai-sweep-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let map = root().join("fixtures/maps/e09-towns-36.h3m");
    let options = SweepOptions {
        maps: vec![map.clone()],
        days: 2,
        profiles: vec![String::from("base:faithful")],
        difficulties: vec![1],
        seed: 1,
        threads: 2,
        out: out.clone(),
        checked: true,
        hang_s: 600,
        battle_rounds: 100,
        variant: Variant::Faithful,
    };
    let report = run(&options).unwrap();
    assert_eq!((report.played, report.skipped), (1, 0));
    let found = results(&out).unwrap();
    assert_eq!(found.len(), 1);
    let game = &found[0];
    assert_eq!(game.variant, "faithful");
    assert_eq!(
        (game.outcome, game.day, game.size),
        (Outcome::Played, 3, 36)
    );
    assert_eq!(
        (game.refusals, game.stalls, game.too_long, game.unequal),
        (0, 0, 0, 0)
    );
    assert!(game.turns > 0 && game.timed_turns > 0, "{game:?}");
    // Its game is `play`'s: the seed 1 + the difficulty.
    let rules = super::census::original_rules().unwrap();
    let bytes = std::fs::read(&map).unwrap();
    let raw = h3_map::read(&bytes, &h3_map::Limits::default()).unwrap();
    let mut setup = h3_map::import(&raw, &rules).unwrap();
    setup.difficulty = 1;
    assert!(setup.players.iter().any(|p| p.human));
    super::sweep::computers(&mut setup);
    let state = h3_game::GameState::new(&rules, &setup, 2)
        .unwrap()
        .endless();
    let played = h3_sim::computer::play(&rules, state.clone(), 2, 2, false, Variant::Faithful);
    let played = played.unwrap();
    assert_eq!(game.hash, format!("{:#018x}", played.hash));
    assert_eq!((game.turns, game.commands), (played.turns, played.commands));
    // E31 T6f2: one variant a folder; the fair variant's sweep elsewhere plays the fair `play`'s
    // game, its result named so.
    let fair = SweepOptions {
        variant: Variant::Fair,
        ..options.clone()
    };
    assert!(
        run(&fair)
            .unwrap_err()
            .contains("holds the faithful variant's games")
    );
    let fair_out = std::env::temp_dir().join(format!("h3-ai-sweep-fair-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&fair_out);
    let fair = SweepOptions {
        out: fair_out.clone(),
        ..fair
    };
    assert_eq!(run(&fair).unwrap().played, 1);
    let fair_game = &results(&fair_out).unwrap()[0];
    let played = h3_sim::computer::play(&rules, state, 2, 2, false, Variant::Fair).unwrap();
    assert_eq!(fair_game.variant, "fair");
    assert_eq!(fair_game.hash, format!("{:#018x}", played.hash));
    let text = summary(std::slice::from_ref(fair_game));
    assert!(text.contains("(`h3 ai sweep`, the fair variant)"), "{text}");
    let _ = std::fs::remove_dir_all(&fair_out);
    // Again: nothing to play. A game started twice without a result is lost; a file that is no
    // map is unplayable.
    assert_eq!(run(&options).unwrap().skipped, 1);
    let dir = out.join("base-faithful/d0");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("e09-towns-36.h3m.toml.started"), "2\n").unwrap();
    let junk = out.join("junk.h3m");
    std::fs::write(&junk, b"no map").unwrap();
    let more = SweepOptions {
        maps: vec![map, junk],
        difficulties: vec![0, 1],
        checked: false,
        ..options
    };
    assert_eq!(
        run(&more).unwrap(),
        super::sweep::SweepReport {
            played: 3,
            skipped: 1
        }
    );
    let found = results(&out).unwrap();
    let outcome = |name: &str, d: u8| {
        let game = found
            .iter()
            .find(|g| g.map == name && g.difficulty == d)
            .unwrap();
        (game.outcome, game.note.is_empty())
    };
    assert_eq!(outcome("e09-towns-36.h3m", 0), (Outcome::Lost, false));
    assert_eq!(outcome("junk.h3m", 0), (Outcome::Unplayable, false));
    assert_eq!(outcome("junk.h3m", 1), (Outcome::Unplayable, false));
    assert!(!dir.join("e09-towns-36.h3m.toml.started").exists());
    let text = summary(&found);
    assert!(
        text.contains("4 games (Played 1, Unplayable 2, Lost 1)"),
        "{text}"
    );
    assert!(text.contains("| e09-towns-36.h3m | 36 |"), "{text}");
    assert!(text.contains("## Games with a problem"), "{text}");
    // The command line: the summary alone, written beside the results.
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let folder = out.to_str().unwrap();
    main(&words(&["sweep", "--summary", "true", "--out", folder])).unwrap();
    assert!(out.join("summary.md").exists());
    let folder_maps = root().join("fixtures/maps");
    assert!(map_files(&[folder_maps]).unwrap().len() > 1);
    assert!(
        main(&words(&["sweep"]))
            .unwrap_err()
            .contains("needs a maps folder")
    );
    assert!(
        main(&words(&["sweep", "x", "--bogus", "1"]))
            .unwrap_err()
            .contains("--bogus")
    );
    let bad = words(&["sweep", "x.h3m", "--difficulties", "7", "--out", folder]);
    assert!(main(&bad).unwrap_err().contains("not 0 to 4"));
    assert!(main(&words(&["sweep", "nowhere.h3m", "--out", folder])).is_err());
    let _ = std::fs::remove_dir_all(&out);
}

/// E31 T5f1 (T5e2's finding 2): a battle still fought past `--battle-rounds` ends its game,
/// `endless`, counted as a problem; the run goes on. With a bound of 0 the town map's first
/// battle command is past it. Under `strict-fixed`: `faithful` fights no battle between computers
/// (GAM-BAT-018).
#[test]
fn a_battle_past_the_sweeps_bound_ends_its_game() {
    use super::sweep::{Outcome, SweepOptions, results, run, summary};
    let out = std::env::temp_dir().join(format!("h3-ai-sweep-rounds-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let options = SweepOptions {
        maps: vec![root().join("fixtures/maps/e09-towns-36.h3m")],
        days: 2,
        profiles: vec![String::from("base:strict-fixed")],
        difficulties: vec![1],
        seed: 1,
        threads: 1,
        out: out.clone(),
        checked: false,
        hang_s: 600,
        battle_rounds: 0,
        variant: h3_sim::computer::Variant::Faithful,
    };
    assert_eq!(run(&options).unwrap().played, 1);
    let found = results(&out).unwrap();
    let game = &found[0];
    assert_eq!((game.outcome, game.long_battles), (Outcome::Endless, 1));
    assert!(
        game.first_problem
            .contains("a battle past its bound (round 1)"),
        "{game:?}"
    );
    assert!(
        summary(&found).contains("problems 1 "),
        "{}",
        summary(&found)
    );
    let _ = std::fs::remove_dir_all(&out);
}

/// E31 T7b2: the duel plays each map twice at each setting with the colours swapped, each game the
/// one a seated host plays by a plain loop (checked at one difficulty), its winner that game's; it resumes, keeps one
/// measurement a folder, leaves files that are no small map for two foes out, and plays a
/// generated map. The fixture's players hold no town, so every game is over within eight days
/// (GAM-END-002) whatever the policy chooses.
#[test]
fn the_duel_plays_swapped_pairs_to_the_games_end() {
    use super::duel::{DuelOptions, MapSet, results, run, summary};
    use super::sweep::{Outcome, SweepReport};
    use h3_contracts::PlayerId;
    use h3_game::{GameState, NoopSink, apply};
    use h3_sim::adventure::Seat;
    use h3_sim::computer::{Host, Variant};
    let out = std::env::temp_dir().join(format!("h3-ai-duel-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let map = root().join("fixtures/maps/e08-banks-36.h3m");
    let options = DuelOptions {
        // The second is no small map: left out.
        shipped: vec![map.clone(), root().join("fixtures/maps/e08-banks-144.h3m")],
        maps: 0,
        seed: 0,
        days: 8,
        threads: 2,
        out: out.clone(),
        packs_dir: root().join("packs"),
        hang_s: 600,
        battle_rounds: 100,
    };
    let report = |played, skipped| SweepReport { played, skipped };
    assert_eq!(run(&options).unwrap(), report(20, 0));
    let found = results(&out).unwrap();
    let raw = h3_map::read(&std::fs::read(&map).unwrap(), &h3_map::Limits::default()).unwrap();
    let rules = ["base:faithful", "base:strict-fixed"]
        .map(|profile| super::census::original_rules_of(profile).unwrap());
    let mut won = [0, 0];
    for result in &found {
        let game = &result.game;
        assert_eq!(
            (game.outcome, game.problems(), game.size),
            (Outcome::Played, 0, 36),
            "{game:?}"
        );
        assert_eq!(result.end, "conquest");
        let turns = result.fair_times.turns + result.faithful_times.turns;
        assert!(turns > 0 && turns == game.timed_turns, "{result:?}");
        won[usize::from(result.winner == Some(result.fair))] += 1;
        // The plain loop's game, at one difficulty of the five (a debug build's time).
        if game.difficulty != 1 {
            continue;
        }
        let faithful = game.profile == "base:faithful";
        let rules = &rules[usize::from(!faithful)];
        let mut setup = h3_map::import(&raw, rules).unwrap();
        setup.difficulty = game.difficulty;
        super::sweep::computers(&mut setup);
        let mut state = GameState::new(rules, &setup, game.seed).unwrap();
        let (fair, other) = (PlayerId::new(result.fair), PlayerId::new(1 - result.fair));
        let mut host = Host::seated(
            game.seed,
            2,
            &[
                (Seat::Player(fair), Variant::Fair),
                (Seat::Player(other), Variant::Faithful),
                (Seat::Neutral, Variant::Fair),
            ],
        );
        while !state.is_over() {
            let (actor, command) = host.next(&state, rules).unwrap();
            apply(&mut state, rules, actor, command, &mut NoopSink).unwrap();
        }
        assert_eq!(game.hash, format!("{:#018x}", state.state_hash()));
        assert_eq!(game.day, state.day());
        // The loser is the player defeated.
        let winner = result.winner.map(PlayerId::new).unwrap();
        assert!(state.defeated(winner).is_none(), "{result:?}");
        let loser = if winner == fair { other } else { fair };
        assert!(state.defeated(loser).is_some(), "{result:?}");
        let standing = [0, 1].map(|index| PlayerId::new(index) == winner);
        assert_eq!(result.standing, Some(standing), "{result:?}");
    }
    assert!(won[0] > 0 && won[1] > 0, "{won:?}");
    let text = summary(&found);
    assert!(
        text.contains("20 games, 20 of them scored, 10 pairs of 10 complete; the day limit 8;"),
        "{text}"
    );
    assert!(text.contains("| 8 | 0 of 0 | 20 of 20 |"), "{text}");
    assert!(!text.contains("## Games with a problem"), "{text}");
    // Again with a generated map: its pair alone is played.
    let more = DuelOptions { maps: 1, ..options };
    assert_eq!(run(&more).unwrap(), report(2, 20));
    let found = results(&out).unwrap();
    let pair: Vec<_> = (found.iter())
        .filter(|r| r.set == MapSet::Generated)
        .collect();
    assert_eq!((pair.len(), pair[0].fair, pair[1].fair), (2, 0, 1));
    for result in pair {
        assert_eq!(result.game.outcome, Outcome::Played, "{result:?}");
        assert_eq!((result.game.map.as_str(), result.game.size), ("0", 36));
        assert!(!result.template.is_empty());
    }
    let other_limit = DuelOptions { days: 9, ..more };
    assert!(run(&other_limit).unwrap_err().contains("to day 8"));
    // The command line.
    let words = |w: &[&str]| w.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let folder = out.to_str().unwrap();
    main(&words(&["duel", "--summary", "true", "--out", folder])).unwrap();
    assert!(out.join("summary.md").exists());
    assert!(
        main(&words(&["duel", "--bogus", "1"]))
            .unwrap_err()
            .contains("--bogus")
    );
    let _ = std::fs::remove_dir_all(&out);
    let large = root().join("fixtures/maps/e08-banks-144.h3m");
    let large = words(&[
        "duel",
        large.to_str().unwrap(),
        "--maps",
        "0",
        "--out",
        folder,
    ]);
    assert!(main(&large).unwrap_err().contains("no small map"));
    let last = words(&[
        "duel",
        "--seed",
        "4294967295",
        "--maps",
        "2",
        "--out",
        folder,
    ]);
    assert!(main(&last).unwrap_err().contains("past 32 bits"));
    let _ = std::fs::remove_dir_all(&out);
}

/// A small map for two foes whose victory excludes the conquest (GAM-VIC-015), blue with no town
/// and no hero: out at the first check (GAM-END-001), and the game goes on.
fn map_without_conquest() -> Vec<u8> {
    use h3_map::writer as w;
    let player = || {
        Some(w::Player {
            human: true,
            computer: true,
            towns: 0x1FF,
        })
    };
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    (players[0], players[1]) = (player(), player());
    let castle = w::ObjectTemplate::from_objects_txt(
        "AVCstrx0.def 000001110000011110001111111111111111111111111111 \
         001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0",
    );
    let map = w::Map {
        name: "No conquest".to_owned(),
        description: String::new(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects: vec![w::MapObject::Town(w::Town {
            tile: (14, 14),
            template: castle.unwrap(),
            owner: Some(0),
            garrison: None,
            tight_formation: false,
            buildings: w::TownBuildings::Standard { fort: true },
        })],
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    };
    let conditions = w::Conditions {
        victory: w::Victory::Special {
            allow_standard: false,
            applies_to_ai: false,
            goal: w::VictoryGoal::AccumulateResources {
                resource: 6,
                amount: 1_000_000,
            },
        },
        loss: w::Loss::default(),
    };
    let (extras, layout) = (w::Extras::default(), w::Layout::default());
    let bytes = w::write_with_conditions(&map, &extras, &layout, w::Format::Sod, conditions);
    w::gzip(&bytes.unwrap())
}

/// The duel's record of a player out of the game at the day limit: a draw in the agreed score
/// (AI-Q94), and counted by who was out.
#[test]
fn the_duel_records_a_player_out_at_the_limit() {
    use super::duel::{DuelOptions, results, run, summary};
    let out = std::env::temp_dir().join(format!("h3-ai-duel-out-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let map = out.join("no-conquest.h3m");
    std::fs::write(&map, map_without_conquest()).unwrap();
    let report = run(&DuelOptions {
        shipped: vec![map],
        maps: 0,
        seed: 0,
        days: 2,
        threads: 2,
        out: out.clone(),
        packs_dir: root().join("packs"),
        hang_s: 600,
        battle_rounds: 100,
    });
    assert_eq!(report.unwrap().played, 20);
    let found = results(&out).unwrap();
    for result in &found {
        assert_eq!((result.winner, result.end.as_str()), (None, "limit"));
        assert_eq!(result.standing, Some([true, false]), "{result:?}");
    }
    let text = summary(&found);
    let has = |line: &str| assert!(text.contains(line), "{line} in\n{text}");
    has("| all | – | 0.500 ± 0.000 (10) |");
    has("| draws | 0 | 20 |");
    has("| the fair player out | 0 | 10 |");
    has("| the faithful player out | 0 | 10 |");
    let _ = std::fs::remove_dir_all(&out);
}

/// E31 T7b2: the duel's summary: the score's mean and interval over the pairs, by set, profile and
/// difficulty; a game without a score takes its pair out and is listed; the turns over the budget;
/// beside the score, the draws with a player out counted as that player's loss.
#[test]
fn the_duels_summary_scores_pairs() {
    use super::duel::{DuelResult, MapSet, summary};
    use super::sweep::{GameResult, Outcome, Times};
    let game = |map: &str, set, fair, winner: Option<u8>, day| DuelResult {
        set,
        template: String::new(),
        fair,
        policy: 7,
        winner,
        end: String::from(if winner.is_some() {
            "conquest"
        } else {
            "limit"
        }),
        standing: Some(winner.map_or([true, true], |winner| [winner == 0, winner == 1])),
        fair_times: Times {
            turns: 10,
            ms_total: 100.0,
            ms_worst: 20.0,
            worst_day: 3,
        },
        faithful_times: Times {
            turns: 10,
            ms_total: 600.0,
            ms_worst: 1200.0,
            worst_day: 5,
        },
        game: GameResult {
            map: map.to_owned(),
            profile: String::from("base:faithful"),
            difficulty: 1,
            days: 56,
            outcome: Outcome::Played,
            day,
            ..GameResult::blank()
        },
    };
    let generated = MapSet::Generated;
    let mut stuck = game("c", generated, 1, None, 9);
    stuck.game.outcome = Outcome::Stuck;
    stuck.game.first_problem = String::from("day 9, player 1: a stall");
    let results = [
        // Both won; a win and a draw; a win (its pair stuck); on the one shipped map a loss each.
        game("a", generated, 0, Some(0), 20),
        game("a", generated, 1, Some(1), 28),
        game("b", generated, 0, Some(0), 29),
        game("b", generated, 1, None, 57),
        game("c", generated, 0, Some(0), 5),
        stuck,
        game("x.h3m", MapSet::Shipped, 0, Some(1), 30),
        game("x.h3m", MapSet::Shipped, 1, Some(0), 31),
    ];
    let text = summary(&results);
    let has = |line: &str| assert!(text.contains(line), "{line} in\n{text}");
    has("8 games, 7 of them scored, 3 pairs of 4 complete; the day limit 56; policy 7.");
    // The pairs 1 and 0.75: the mean 0.875, 1.96 × √(0.03125 / 2) = 0.245.
    has("| all | 0.875 ± 0.245 (2) | 0.000 (1) |");
    has("| base:faithful | 0.875 ± 0.245 (2) | 0.000 (1) |");
    has("| base:strict-fixed | – | – |");
    has("| difficulty 1 | 0.875 ± 0.245 (2) | 0.000 (1) |");
    has("| x.h3m | 0.000 (1) |");
    has("| Generated | first | 3 | 3 | 0 | 0 |");
    has("| Generated | second | 2 | 1 | 1 | 0 |");
    has("| Shipped | second | 1 | 0 | 0 | 1 |");
    has("Ends: conquest 6, limit 1.");
    has("| 28 | 3 of 5 | 0 of 2 |");
    has("| 56 | 4 of 5 | 2 of 2 |");
    has("| fair | Generated | 60 | 10.0 | 10.0 (a base:faithful d1 p0) | 0 | 20.0 ");
    has("| faithful | Shipped | 20 | 60.0 | 60.0 (x.h3m base:faithful d1 p0) | 2 | 1200.0 ");
    has("| c | base:faithful | 1 | 1 | Stuck | 0 | day 9, player 1: a stall |");
    assert!(summary(&[]).contains("0 games"));
    // No draw with a player out: the second mean is the score's.
    has("| all, such draws as losses | 0.875 ± 0.245 (2) | 0.000 (1) |");
    has("| draws | 1 | 0 |");
    has("| the fair player out | 0 | 0 |");
    assert!(!text.contains("not recorded"), "{text}");
    // Draws alone: the fair player out of both games of one pair; of the other the faithful one
    // out of a game, neither of the second. The score is a half; with those draws as losses the
    // pairs are 0 and 0.75: the mean 0.375, 1.96 × √(0.28125 / 2) = 0.735.
    let draw = |map: &str, fair, standing| DuelResult {
        standing,
        ..game(map, MapSet::Shipped, fair, None, 57)
    };
    let results = [
        draw("y.h3m", 0, Some([false, true])),
        draw("y.h3m", 1, Some([true, false])),
        draw("z.h3m", 0, Some([true, false])),
        draw("z.h3m", 1, Some([true, true])),
    ];
    let text = summary(&results);
    let has = |line: &str| assert!(text.contains(line), "{line} in\n{text}");
    has("| all | – | 0.500 ± 0.000 (2) |");
    has("| all, such draws as losses | – | 0.375 ± 0.735 (2) |");
    has("| draws | 0 | 4 |");
    has("| the fair player out | 0 | 2 |");
    has("| the faithful player out | 0 | 1 |");
    // Both out is a draw either way; so is a result written before the field, which still reads
    // and is counted apart.
    let old = draw("w.h3m", 0, None);
    let file = toml::to_string(&old).unwrap();
    assert!(!file.contains("standing"), "{file}");
    assert_eq!(toml::from_str::<DuelResult>(&file).unwrap(), old);
    let results = [old, draw("w.h3m", 1, Some([false, false]))];
    let text = summary(&results);
    let has = |line: &str| assert!(text.contains(line), "{line} in\n{text}");
    has("| all, such draws as losses | – | 0.500 (1) |");
    has("| the fair player out | 0 | 0 |");
    has("| the faithful player out | 0 | 0 |");
    has("| not recorded (an older result: half a point) | 0 | 1 |");
}
