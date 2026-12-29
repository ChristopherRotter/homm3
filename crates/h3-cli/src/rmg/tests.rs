use std::path::{Path, PathBuf};

use h3_content::{Quirks, RMG_PARTITION_UNITS};
use h3_game::DEFAULT_DIFFICULTY;
use h3_rmg::{
    BalanceObjective, GenerateError, LayoutObjective, LookPlace, LookScore, LookStatistic,
    Objectives, Redrawn, Refusal, Start, StartMeasure, Thrown,
};
use h3_sim::adventure::replay::RecordOptions;

use super::*;
use crate::adventure::{DEFAULT_PROFILE, RunOptions, run_random};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|&w| w.to_owned()).collect()
}

/// A fresh scratch directory of this test process.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("h3-rmg-cli-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `kept.txt`'s fields of a corpus case (the oracle's map: `template=`, `bytes=`).
fn kept(case: &str, field: &str) -> String {
    let text = std::fs::read_to_string(root().join("clients/capture/rmg/kept.txt")).unwrap();
    let line = text
        .lines()
        .find(|l| l.split(' ').next() == Some(case))
        .unwrap();
    let start = line.find(&format!(" {field}=")).unwrap() + field.len() + 2;
    let value = line[start..].split(' ').next().unwrap();
    value.trim_matches('"').to_owned()
}

/// The corpus case `s1-2p`'s choices as `generate`'s options (E14 T7c2: its whole map the
/// oracle's), the packs and the output in `dir`.
fn s1_2p(dir: &Path) -> Vec<String> {
    let packs = root().join("packs");
    let out = dir.join("s1-2p.h3m");
    let mut args = strings(&["--out", "", "--packs-dir", ""]);
    args[1] = out.display().to_string();
    args[3] = packs.display().to_string();
    args.extend(strings(&[
        "--seed",
        "1000000000",
        "--size",
        "s",
        "--levels",
        "1",
        "--humans",
        "0",
        "--players",
        "2",
        "--teams",
        "0",
        "--computers",
        "0",
        "--computer-teams",
        "0",
        "--water",
        "normal",
        "--monsters",
        "normal",
        "--format",
        "sod",
    ]));
    args
}

fn generated(args: &[String]) -> Result<Generated, String> {
    let (_, options, objective) = generate_options(&Args::parse(args)?)?;
    generate_with(&options, objective.as_ref())
}

/// A corpus case's choices and seed give the oracle's map (its template and length, `kept.txt`;
/// `h3-pack-rmg`'s phase oracle tests compare the whole bytes on the same path), its provenance
/// names the settings as options that give the same map again, and `h3 adventure run` plays the
/// file written (decision 35: the game reads the bytes as any map file).
#[test]
fn a_corpus_case_is_written_as_the_oracles_map_and_played() {
    let dir = scratch("s1-2p");
    let args = s1_2p(&dir);
    let map = generated(&args).unwrap();
    assert_eq!(map.template, kept("s1-2p", "template"));
    assert_eq!(map.bytes.to_string(), kept("s1-2p", "bytes"));
    let lines: Vec<&str> = map.provenance.lines().collect();
    assert_eq!(lines.len(), 6);
    assert_eq!(lines[0], "template:   3SB0b");
    assert!(
        lines[1].starts_with("generator:  2 (rmg part 0x"),
        "{}",
        lines[1]
    );
    assert!(
        lines[1].contains(", hash version 8; core 0x"),
        "{}",
        lines[1]
    );
    assert_eq!(lines[2], "profile:    base:faithful");
    assert_eq!(
        lines[3],
        "settings:   --size s --levels 1 --humans 0 --towns \
         random,random,random,random,random,random,random,random --players 2 --teams 2 \
         --computers 0 --computer-teams 0 --water normal --monsters normal --format sod"
    );
    assert_eq!(lines[4], "seed:       1000000000");
    assert_eq!(lines[5], "bytes:      26057 (uncompressed)");
    // The settings line's options with the seed give the same map.
    let mut again: Vec<String> = s1_2p(&dir)[..4].to_vec();
    again.extend(
        lines[3]["settings:".len()..]
            .split_whitespace()
            .map(str::to_owned),
    );
    again.extend(strings(&["--seed", "1000000000"]));
    assert_eq!(generated(&again).unwrap(), map);
    // Written and played: the command writes the file, the adventure's runner reads, imports and
    // plays it for two days.
    main(&[&strings(&["generate"])[..], &args[..]].concat()).unwrap();
    assert_eq!(std::fs::read(dir.join("s1-2p.h3m")).unwrap(), map.file);
    let options = RunOptions {
        map: "s1-2p.h3m".to_owned(),
        profile: DEFAULT_PROFILE.to_owned(),
        difficulty: DEFAULT_DIFFICULTY,
        record: RecordOptions {
            seed: 1,
            agent_seed: 2,
            max_days: 2,
            max_steps: 0,
            checkpoint_every: 0,
            endless: false,
        },
    };
    let (replay, _) = run_random(&root().join("packs"), &dir, &options).unwrap();
    assert!(!replay.commands.is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The tab's Random choices are drawn from `--choices-seed` (the seed by default; RMG-SET-001):
/// the same options give the same map, the resolved settings in the provenance; water's Random is
/// drawn by the generation and named on a line of its own.
#[test]
fn random_choices_are_drawn_from_the_choices_seed() {
    let packs = root().join("packs").display().to_string();
    let args = |choices_seed: &str| {
        strings(&[
            "--out",
            "unused.h3m",
            "--packs-dir",
            &packs,
            "--size",
            "s",
            "--players",
            "random",
            "--computers",
            "random",
            "--monsters",
            "random",
            "--water",
            "random",
            "--seed",
            "7",
            "--choices-seed",
            choices_seed,
        ])
    };
    let first = generated(&args("7")).unwrap();
    assert_eq!(generated(&args("7")).unwrap(), first);
    // `--choices-seed` defaults to the seed.
    let mut defaulted = args("7");
    defaulted.truncate(defaulted.len() - 2);
    assert_eq!(generated(&defaulted).unwrap(), first);
    let settings = first.settings;
    assert!((1..=8).contains(&settings.players));
    assert_eq!(settings.water, Water::Random);
    assert!(
        first
            .provenance
            .lines()
            .any(|l| l.starts_with("water:      ") && l.ends_with(" (drawn)")),
        "{}",
        first.provenance
    );
    // Another stream may resolve other counts; each run is checked as the first.
    let other = generated(&args("8")).unwrap();
    assert!((1..=8).contains(&other.settings.players));
}

/// Every argument error and refusal is a message, nothing written.
#[test]
fn bad_arguments_are_refused_with_a_message() {
    let dir = scratch("bad");
    let base = s1_2p(&dir);
    let with = |extra: &[&str]| {
        let mut args = base.clone();
        args.extend(strings(extra));
        match generated(&args) {
            Ok(map) => panic!("{extra:?} generated {}", map.template),
            Err(e) => e,
        }
    };
    assert_eq!(main(&[]), Err(USAGE.to_owned()));
    assert_eq!(
        main(&strings(&["draw"])),
        Err(format!("unknown rmg command `draw`\n{USAGE}"))
    );
    assert_eq!(
        main(&strings(&["generate", "out.h3m"])),
        Err("unexpected argument `out.h3m`".to_owned())
    );
    assert_eq!(
        main(&strings(&["generate", "--out"])),
        Err("--out needs a value".to_owned())
    );
    assert_eq!(
        main(&strings(&["generate", "--size", "s"])),
        Err("--out is required".to_owned())
    );
    assert_eq!(with(&["--theme", "x"]), "unknown option --theme");
    for (option, value, text) in [
        ("--seed", "-1", "--seed: `-1` is not a number in range"),
        ("--size", "huge", "--size: `huge` is not s, m, l or xl"),
        ("--levels", "3", "--levels: `3` is not 1 or 2"),
        ("--humans", "8", "--humans: `8` is not a colour 0 to 7"),
        (
            "--towns",
            "9",
            "--towns: `9` is neither a town type 0 to 8 nor `random`",
        ),
        (
            "--towns",
            "0,0,0,0,0,0,0,0,0",
            "--towns: 9 entries for 8 colours",
        ),
        (
            "--players",
            "many",
            "--players: `many` is neither a count nor `random`",
        ),
        (
            "--water",
            "lots",
            "--water: `lots` is not none, normal, islands or random",
        ),
        (
            "--monsters",
            "mean",
            "--monsters: `mean` is not weak, normal, strong or random",
        ),
        ("--format", "hota", "--format: `hota` is not roe, ab or sod"),
        ("--packs", "../x", "invalid pack id `../x`"),
    ] {
        assert_eq!(with(&[option, value]), text);
    }
    assert!(with(&["--players", "0"]).starts_with("the choices: "));
    assert!(with(&["--packs", "nosuch"]).contains("core.toml"));
    assert!(with(&["--profile", "base:nosuch"]).contains("packs"));
    // The generation's refusal: `base` alone has no generator's tables.
    assert_eq!(
        with(&["--packs", "base"]),
        "the generation: the rmg part has no generator's tables"
    );
    // The output's directory missing: the write's error.
    let mut args = strings(&["generate"]);
    args.extend(base.clone());
    args[2] = dir.join("no/such/dir.h3m").display().to_string();
    assert!(main(&args).unwrap_err().contains("dir.h3m"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A colour list and town types as given; `--humans none` marks none.
#[test]
fn humans_and_towns_are_read_by_colour() {
    let args = Args::parse(&strings(&[
        "--humans",
        "1,3",
        "--towns",
        "random,8,0",
        "--levels",
        "2",
    ]))
    .unwrap();
    let c = choices(&args).unwrap();
    assert_eq!(
        c.humans,
        [false, true, false, true, false, false, false, false]
    );
    assert_eq!(c.towns[..3], [None, Some(8), Some(0)]);
    assert!(c.towns[3..].iter().all(Option::is_none));
    assert!(c.two_levels);
    let none = choices(&Args::parse(&strings(&["--humans", "none"])).unwrap()).unwrap();
    assert_eq!(none.humans, [false; 8]);
    assert_eq!(none.size, MapSize::Medium);
    assert_eq!(none.format, MapFormat::SoD);
}

/// `bench` (E14 T7e, the lane's bench workload): `generate`'s options but `--out`, and `--maps`;
/// the k-th map is `generate`'s with the seed and the choices seed plus k, nothing written.
#[test]
fn bench_generates_the_maps_of_the_following_seeds() {
    let dir = scratch("bench");
    let mut args = s1_2p(&dir);
    args.drain(..2);
    let options = options(&Args::parse(&args).unwrap()).unwrap();
    let report = bench::run(&options, None, 2).unwrap();
    let lines: Vec<&str> = report.lines().collect();
    assert_eq!(lines.len(), 3, "{report}");
    for (k, line) in (0..).zip(&lines[..2]) {
        let mut next = options.clone();
        next.seed += k;
        next.choices_seed += k;
        let map = generate(&next).unwrap();
        let head = format!("seed {}: {} (2 players), ", next.seed, map.template);
        assert!(line.starts_with(&head), "{line}");
    }
    assert!(lines[2].starts_with("maps: 2, generation "), "{report}");
    assert!(!dir.join("s1-2p.h3m").exists());
    let mut once = strings(&["bench", "--maps", "1"]);
    once.extend(args);
    assert_eq!(main(&once), Ok(()));
    for (extra, error) in [
        (&["--out", "x.h3m"][..], "unknown option --out"),
        (&["--maps", "x"][..], "--maps: `x` is not a number in range"),
        (&["--size", "x"][..], "--size: `x` is not s, m, l or xl"),
    ] {
        let mut bad = strings(&["bench"]);
        bad.extend(strings(extra));
        assert_eq!(main(&bad), Err(error.to_owned()));
    }
    let mut missing = options;
    missing.packs_dir = dir.join("none");
    let error = bench::run(&missing, None, 1).unwrap_err();
    assert!(error.contains("core.toml"));
}

/// `s1_2p`'s arguments with others after them.
fn s1_2p_with(dir: &Path, more: &[&str]) -> Vec<String> {
    [s1_2p(dir), strings(more)].concat()
}

/// The line of a provenance after `name:`.
fn line<'a>(map: &'a Generated, name: &str) -> &'a str {
    let head = format!("{name}:");
    let line = map.provenance.lines().find_map(|l| l.strip_prefix(&head));
    line.unwrap_or_else(|| panic!("no `{name}`: {}", map.provenance))
        .trim_start()
}

/// The map of nothing but a provenance's options and seed.
fn again(map: &Generated, dir: &Path) -> Generated {
    let mut args = s1_2p(dir)[..4].to_vec();
    for name in ["settings", "objectives", "fairness"] {
        args.extend(line(map, name).split_whitespace().map(str::to_owned));
    }
    args.extend(strings(&["--seed", line(map, "seed")]));
    generated(&args).unwrap()
}

/// A preset alone turns the objective generator on (E30 T2e): its version, the resolved values and
/// the report join the original's lines, and the options printed give the same map again without
/// the preset. The original's own map and output do not change.
#[test]
fn a_preset_gives_an_objective_map_its_provenance_and_report() {
    let dir = scratch("preset");
    let original = generated(&s1_2p(&dir)).unwrap();
    assert_eq!(original.report, None);
    // With moves, of which a small map has none by the preset.
    let args = ["--preset", "sod:default", "--moves", "300"];
    let map = generated(&s1_2p_with(&dir, &args)).unwrap();
    assert_ne!(map.file, original.file);
    let names: Vec<&str> = (map.provenance.lines())
        .map(|l| l.split_once(':').map_or(l, |(name, _)| name))
        .collect();
    assert_eq!(
        names[..10],
        [
            "template",
            "generator",
            "objective",
            "profile",
            "settings",
            "objectives",
            "fairness",
            "seed",
            "bytes",
            "layout"
        ]
    );
    for name in ["template", "generator", "profile", "settings", "seed"] {
        assert_eq!(line(&map, name), line(&original, name));
    }
    assert_eq!(line(&map, "objective"), "5");
    // The preset's values, whatever they are tuned to.
    let packs =
        [("base", ""), ("ab", ""), ("sod", h3_pack_rmg::SOD_PRESETS)].map(|(id, presets)| {
            let core = root().join("packs").join(id).join("core.toml");
            (std::fs::read_to_string(core).unwrap(), presets)
        });
    let packs = packs
        .each_ref()
        .map(|(core, presets)| (core.as_str(), *presets));
    let known = h3_pack_rmg::presets(&packs).unwrap();
    let preset = known.iter().find(|p| p.key == h3_pack_rmg::DEFAULT_PRESET);
    // By the rules of the profile, `base:faithful`: a sea in four small maps of ten.
    let faithful = Quirks::default().with(RMG_PARTITION_UNITS, true);
    let objectives = Objectives {
        moves: 300,
        ..preset.unwrap().objectives(faithful, MapSize::Small, false)
    };
    assert_eq!(map.settings.generator, Generator::Objective(objectives));
    let text = objective::options_line(&objectives);
    assert_eq!(format!("objectives: {}\n", line(&map, "objectives")), text);
    assert!(
        text.contains(" --sea 3600:300-1500,2900-4100 --gate-room 60 --work "),
        "{text}"
    );
    assert_eq!(again(&map, &dir), map);
    // By the other's a sea on every map, and the options printed are these.
    let args = ["--preset", "sod:default", "--profile", "base:strict-fixed"];
    let fixed = generated(&s1_2p_with(&dir, &args)).unwrap();
    let text = line(&fixed, "objectives");
    assert!(
        text.contains(" --sea 2100-4100,5500-7400 --gate-room 60 --work "),
        "{text}"
    );
    // The report: every objective on a line, one level's `levels` without a score.
    let report = map.report.as_ref().unwrap();
    assert!(line(&map, "layout").starts_with(&format!(
        "try {} of {} ({} lost), cost ",
        report.number + 1,
        objectives.tries,
        report.lost
    )));
    // Then the finished map: the attempts, a line per map of its layout and the recounts, the
    // balance's scores and a line per start, what its obstacles were asked.
    let layout = 10 + LayoutObjective::ALL.len();
    let finished = map.finished.as_ref().unwrap();
    assert_eq!(names[layout..layout + 2], ["attempts", "redraws"]);
    let balance = layout + 3 + finished.redraws.len();
    assert_eq!(names[balance - 1..=balance], ["recounts", "balance"]);
    let kept = format!("{} of {} kept, ", finished.recounts, objectives.recounts);
    assert!(line(&map, "recounts").starts_with(&kept));
    let looks = balance + 1 + BalanceObjective::ALL.len() + 5;
    let thicket = map.thicket.as_ref().unwrap();
    assert_eq!(names[looks - 2..looks], ["passages", "obstacles"]);
    assert_eq!(
        line(&map, "passages"),
        format!(
            "they hold: {} cells left to chance closed, {} kept free",
            thicket.walled, thicket.kept
        )
    );
    let did = thicket.sought.unwrap();
    assert!(did.taken > 0 && did.moves == 300);
    assert_eq!(
        line(&map, "obstacles"),
        format!(
            "{} of 300 moves kept: {} cells opened, {} closed; the balance was {}.{:02} %",
            did.taken,
            did.opened,
            did.closed,
            did.before / 100,
            did.before % 100
        )
    );
    // Past the look's limit none is moved.
    let mut left = thicket.clone();
    left.sought = None;
    let text = finished::thicket_text(&objectives, Some(&left));
    assert!(
        text.ends_with("\nobstacles:  not moved: the map would have been past the look's limit\n")
    );
    let made = finished.thrown.len() + 1;
    assert!(line(&map, "attempts").starts_with(&format!("{made} of {}", objectives.attempts)));
    let total = finished.balance.as_ref().unwrap().total;
    assert_eq!(
        line(&map, "balance"),
        format!("{}.{:02} % (0 % is fair)", total / 100, total % 100)
    );
    let fairness = objective::fairness_line(&objectives.fairness);
    assert_eq!(
        format!("fairness:   {}\n", line(&map, "fairness")),
        fairness
    );
    assert_eq!(
        fairness,
        "fairness:   --weight treasure=3,mines=2,towns=2,basics=2,rush=2,close=1,shut=4 --bound \
         shut=0 --judge horizon=28,contest=1,basics=7,apart=4,mines=500/500/500/500/500/500/1000,day=1560,\
         boats=1,armies=1500/6000/15000/30000/50000\n"
    );
    // Then the look's line, with the table it was judged by, and what is farthest out.
    let look = finished.look.unwrap();
    let far = look.farthest.iter().flatten().count();
    assert_eq!((names[looks], names.len()), ("look", looks + 1 + far));
    let looks = h3_pack_rmg::parse_look(h3_pack_rmg::SOD_LOOK).unwrap();
    // `faithful` has every quirk.
    let table = looks.iter().find(|look| look.rules.values().all(|&on| on));
    let table = &table.unwrap().table;
    let judged = format!(
        "{} of at most 1000, table {:#018x}",
        look.score,
        table.content_hash()
    );
    assert_eq!(line(&map, "look"), judged);
    assert!(
        names.contains(&"  levels             -  weight 1"),
        "{names:?}"
    );
    // The sea's line says what the map was meant to have.
    for (sea, end) in [
        (None, "weight 1"),
        (Some(0), "weight 1  meant dry"),
        (Some(4_500), "weight 1  meant 45.00 %"),
    ] {
        let mut report = report.clone();
        report.sea = sea;
        let text = objective::report_text(&objectives, &report);
        let sea = text.lines().find(|l| l.starts_with("  sea "));
        assert!(sea.unwrap().ends_with(end), "{text}");
    }
    // A map kept above its limit, whatever is farthest on it.
    let args = Args::parse(&s1_2p(&dir)).unwrap();
    let part = compile(&options(&args).unwrap()).unwrap().1;
    let place = |statistic, level, place| {
        Some(LookPlace {
            level,
            statistic,
            place,
            far: 1_000,
        })
    };
    let finished = FinishedReport {
        look: Some(LookScore {
            score: 1_230,
            farthest: [
                place(LookStatistic::Density, 0, Some(-3_190)),
                place(LookStatistic::Sea, 1, Some(2_049)),
                place(LookStatistic::Sea, 0, None),
            ],
        }),
        ..FinishedReport::default()
    };
    assert_eq!(part.look(), Some(table), "the pack's table is attached");
    let text = objective::look_text(&part, &objectives, &finished);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        format!(
            "look:       1230 of at most 1000, table {:#018x}, MISSED by 230",
            table.content_hash()
        )
    );
    assert_eq!(
        lines[1..],
        [
            "  density          -3.1  surface",
            "  sea              +2.0  underground",
            "  sea              none  surface",
        ]
    );
    let free = Objectives {
        look: None,
        ..objectives
    };
    assert_eq!(objective::look_text(&part, &free, &finished), "");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The balance judged otherwise by hand: weights and bounds beside the layout's, the judge's numbers;
/// a bound no map keeps takes every attempt, and the map is the same again from what is printed.
#[test]
fn the_balance_is_judged_as_asked() {
    let dir = scratch("judge");
    let map = generated(&s1_2p_with(
        &dir,
        &[
            "--weight",
            "size=1,treasure=0,rush=9",
            "--bound",
            "treasure=0,shut=10000",
            "--judge",
            "horizon=14,contest=2,mines=1/2/3/4/5/6/7,boats=0",
            "--judge",
            "basics=8,apart=9,day=1500,armies=1/2/3/4/5,boats=1",
            "--work",
            "0",
            "--tries",
            "1",
            "--attempts",
            "2",
        ],
    ))
    .unwrap();
    assert_eq!(
        line(&map, "fairness"),
        "--weight treasure=0,mines=2,towns=2,basics=2,rush=9,close=1,shut=4 --bound \
         treasure=0,shut=10000 --judge horizon=14,contest=2,basics=8,apart=9,mines=1/2/3/4/5/6/7,\
         day=1500,boats=1,armies=1/2/3/4/5"
    );
    assert_eq!(again(&map, &dir), map);
    let finished = map.finished.as_ref().unwrap();
    assert_eq!((finished.thrown.len(), finished.refusals.len()), (1, 1));
    assert_eq!(
        line(&map, "attempts"),
        format!(
            "2 of 2, none passed: the least bad, attempt {}, is kept",
            finished.attempt + 1
        )
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What is printed of a finished map: each refusal in words, each start's shares, allies by their
/// side, an enemy that never comes.
#[test]
fn a_finished_map_is_reported_for_a_player() {
    let start = |colour, side, treasure, enemy| StartMeasure {
        start: Start {
            colour,
            side,
            zone: 0,
            cell: 0,
            home: 0,
        },
        treasure,
        mines: 0,
        towns: 1_000,
        basics: 7_550,
        enemy,
        shut: false,
    };
    let mut fairness = Fairness::default();
    fairness.bounds[0] = Some(3_000);
    fairness.bounds[1] = Some(0);
    fairness.weights[5] = 0;
    let balance = BalanceReport {
        measure: BalanceMeasure {
            scores: [4_510, 0, 0, 0, 25, 10_000, 0],
            starts: vec![
                start(0, 0, 200, 4 * 1_560 + 1_000),
                start(1, 1, 100, 28 * 1_560),
                start(7, 1, 0, 0),
            ],
        },
        total: 1_234,
    };
    let report = FinishedReport {
        attempt: 1,
        refusals: vec![Refusal::Unfair {
            objective: BalanceObjective::Treasure,
            bound: 3_000,
            score: 4_510,
        }],
        thrown: vec![
            Thrown {
                number: 0,
                refusals: vec![Refusal::NoStart { players: 1 }],
            },
            Thrown {
                number: 2,
                refusals: vec![
                    Refusal::NoStart { players: 2 },
                    Refusal::Look {
                        limit: 1_000,
                        look: LookScore {
                            score: 1_230,
                            farthest: [None; 3],
                        },
                    },
                ],
            },
            Thrown {
                number: 3,
                refusals: vec![Refusal::Failed(GenerateError::Stopped { step: 3 })],
            },
        ],
        balance: Some(balance),
        ..FinishedReport::default()
    };
    let preset = h3_pack_rmg::presets(&h3_pack_rmg::ORIGINAL_PRESETS).unwrap();
    let mut o = preset[0].objectives(Quirks::default(), MapSize::Small, false);
    o.fairness = fairness;
    // What was tried on a layout has a test of its own.
    (o.redraws, o.recounts) = (0, 0);
    assert_eq!(
        finished::report_text(&o, &report, None),
        "attempts:   4 of 4, none passed: the least bad, attempt 2, is kept
  attempt 1: no start for a player
  attempt 2: treasure 45.10 %, its bound 30.00 %
  attempt 3: no start for 2 players; look 1230, its limit 1000
  attempt 4: stopped by the trace after step 3
balance:    12.34 % (0 % is fair)
  treasure     45.10 %  weight 3  bound 30.00 %  MISSED by 15.10 %
  mines         0.00 %  weight 2  bound 0.00 %
  towns         0.00 %  weight 2
  basics        0.00 %  weight 2
  rush          0.25 %  weight 2
  close       100.00 %
  shut          0.00 %  weight 4
  start           treasure     mines     towns wood and ore  first enemy
  red              66.66 %    0.00 %   33.33 %      75.50 %  after 4.6 days
  blue, side 2     33.33 %    0.00 %   33.33 %      75.50 %  none in 28 days
  pink, side 2      0.00 %    0.00 %   33.33 %      75.50 %  after 0.0 days
"
    );
    // A run that ended before its last attempt.
    o.attempts = 6;
    let early = "attempts:   4 of 6, none passed, as many starts shut in twice running: the least bad, \
                 attempt 2, is kept\n";
    assert!(finished::report_text(&o, &report, None).starts_with(early));
    o.attempts = 4;
    // A map every gate passed after one was thrown away.
    let passed = FinishedReport {
        attempt: 1,
        thrown: report.thrown[..1].to_vec(),
        ..FinishedReport::default()
    };
    assert_eq!(
        finished::report_text(&o, &passed, None),
        "attempts:   2 of 4, 1 thrown away\n  attempt 1: no start for a player\n"
    );
}

/// What was tried on the layout and what it won, the balance before and after; nothing of what was not
/// asked for.
#[test]
fn the_redraws_and_recounts_say_what_they_won() {
    let far = Refusal::Look {
        limit: 1_000,
        look: LookScore {
            score: 1_230,
            farthest: [None; 3],
        },
    };
    let map = |refusals: &[Refusal], balance| Redrawn {
        refusals: refusals.to_vec(),
        balance,
    };
    let report = |total: u32| FinishedReport {
        redraws: vec![
            map(&[], Some(2_130)),
            map(std::slice::from_ref(&far), Some(905)),
            map(&[Refusal::NoStart { players: 1 }], None),
            map(&[], Some(1_410)),
        ],
        redraw: 3,
        recounts: 6,
        balance: Some(BalanceReport {
            measure: BalanceMeasure {
                scores: [0; 7],
                starts: vec![],
            },
            total,
        }),
        ..FinishedReport::default()
    };
    let preset = h3_pack_rmg::presets(&h3_pack_rmg::ORIGINAL_PRESETS).unwrap();
    let text = |redraws, recounts| {
        let mut o = preset[0].objectives(Quirks::default(), MapSize::Small, false);
        (o.redraws, o.recounts) = (redraws, recounts);
        let text = finished::report_text(&o, &report(1_140), None);
        let end = text.find("balance:    ").unwrap();
        text[..end].to_owned()
    };
    let redraws = "redraws:    3 asked for, 3 made, the fairest map kept
  as first drawn 21.30 %
  redraw 1       9.05 %; look 1230, its limit 1000
  redraw 2       no start for a player
  redraw 3       14.10 %, kept
";
    let recounts = "recounts:   6 of 30 kept, balance 14.10 % to 11.40 %\n";
    assert_eq!(
        text(3, 30),
        format!("attempts:   1 of 4\n{redraws}{recounts}")
    );
    assert_eq!(text(3, 0), format!("attempts:   1 of 4\n{redraws}"));
    assert_eq!(text(0, 30), format!("attempts:   1 of 4\n{recounts}"));
    assert_eq!(text(0, 0), "attempts:   1 of 4\n");
}

/// An original's map measured when asked: its lines after the provenance, nothing else changed.
#[test]
fn an_originals_balance_is_measured_when_asked() {
    let dir = scratch("measure");
    let args = Args::parse(&s1_2p(&dir)).unwrap();
    let options = options(&args).unwrap();
    let plain = generate(&options).unwrap();
    let measured = generate_measured(&options, None, true).unwrap();
    assert_eq!((&measured.finished, &measured.file), (&None, &plain.file));
    let more = measured.provenance.strip_prefix(&plain.provenance).unwrap();
    assert!(more.starts_with("balance:    "), "{more}");
    assert_eq!(more.lines().count(), 1 + BalanceObjective::ALL.len() + 3);
    let with = |value| {
        let mut args = s1_2p(&dir);
        args.insert(0, "generate".to_owned());
        args.extend(strings(&["--measure", value]));
        main(&args)
    };
    assert_eq!(with("balance"), Ok(()));
    assert_eq!(
        with("look"),
        Err("--measure: `look` is not `balance`".to_owned())
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Values set by hand, without a preset and over one, a template named in each form; a missed bound
/// is marked and no error.
#[test]
fn values_by_hand_and_a_named_template_are_taken() {
    let dir = scratch("by-hand");
    let map = generated(&s1_2p_with(
        &dir,
        &[
            "--template",
            "2SM2a",
            "--weight",
            "size=2,sea=1",
            "--bound",
            "spread=0,size=10000",
            "--weight",
            "teleports=4,sea=3",
            "--work",
            "1000",
            "--tries",
            "2",
            "--sea",
            "3000",
            "--passages",
            "chance",
            "--look",
            "10000",
        ],
    ))
    .unwrap();
    assert_eq!(map.template, "2SM2a");
    let Generator::Objective(o) = map.settings.generator else {
        panic!("{:?}", map.settings);
    };
    let index = o.template.unwrap();
    assert_eq!(
        line(&map, "objectives"),
        format!(
            "--weight teleports=4,size=2,sea=3 --bound size=10000,spread=0 --sea 3000,3000 \
             --gate-room 0 --work 1000 --tries 2 --attempts 1 --redraws 0 \
             --recounts 0 --look 10000 --template {index}"
        )
    );
    assert_eq!(again(&map, &dir), map);
    let missed = &map.report.as_ref().unwrap().missed;
    assert_eq!(missed.len(), 1);
    assert!(line(&map, "layout").ends_with(", 1 of 2 bounds missed"));
    let of = |name: &str| {
        let line = map
            .provenance
            .lines()
            .find(|l| l.trim_start().starts_with(name));
        line.unwrap().to_owned()
    };
    let score = format!("{}.{:02} %", missed[0].score / 100, missed[0].score % 100);
    assert_eq!(
        of("spread "),
        format!("  spread     {score:>9}  bound 0.00 %  MISSED by {score}")
    );
    assert!(of("size ").ends_with("  weight 2  bound 100.00 %"));
    // Over a preset: a bound of its own taken back, a sea of its own for each water.
    let args = Args::parse(&strings(&[
        "--preset",
        "synthetic:plain",
        "--weight",
        "size=5",
        "--bound",
        "size=none",
        "--sea",
        "7:1-3,9:2-4",
        "--gate-room",
        "7",
        "--passages",
        "hold",
        "--moves",
        "9",
        "--look",
        "none",
    ]))
    .unwrap();
    let options = GenerateOptions {
        packs_dir: root().join("packs"),
        packs: strings(&["synthetic"]),
        ..options(&args).unwrap()
    };
    let (core, part) = compile(&GenerateOptions {
        packs: strings(&["base", "ab", "sod"]),
        ..options.clone()
    })
    .unwrap();
    let asked = ObjectiveOptions::parse(&args).unwrap().unwrap();
    let settings = map.settings;
    let o = asked.resolve(&options, (&core, &part), &settings).unwrap();
    assert_eq!(
        objective::options_line(&o),
        "objectives: --weight teleports=3,size=5 --sea 7:1-3,9:2-4 --gate-room 7 --work 1000 --tries 2 \
         --attempts 3 --redraws 2 --recounts 5 --passages hold --moves 9\n"
    );
    // A template by its index, `#` before it or not, one of two of a name, and one whose name has
    // a line break in the table.
    let broken = part.templates().iter().position(|t| t.name.contains('\n'));
    let broken = u16::try_from(broken.unwrap()).unwrap();
    let words: Vec<&str> = (part.templates()[usize::from(broken)].name)
        .split_whitespace()
        .collect();
    let words = words.join(" ");
    for (asked, index) in [
        ("0", 0),
        ("#7", 7),
        ("2SM2a", index),
        ("6LM10#2", 41),
        ("2SM2a#1", index),
        (&words, broken),
    ] {
        let args = ["--template", asked, "--work", "0", "--tries", "1"];
        let args = Args::parse(&strings(&args)).unwrap();
        let named = ObjectiveOptions::parse(&args).unwrap().unwrap();
        let o = named.resolve(&super::options(&args).unwrap(), (&core, &part), &settings);
        assert_eq!(o.unwrap().template, Some(index), "{asked}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// What the objective generator's options refuse, each with a message.
#[test]
fn bad_objective_arguments_are_refused_with_a_message() {
    let dir = scratch("bad-objective");
    let with = |extra: &[&str]| match generated(&s1_2p_with(&dir, extra)) {
        Ok(map) => panic!("{extra:?} generated {}", map.template),
        Err(e) => e,
    };
    let preset = ["--preset", "sod:default"];
    for (option, value, text) in [
        (
            "--weight",
            "size",
            "--weight: `size` is not `objective=value`",
        ),
        (
            "--weight",
            "size=-1",
            "--weight: `-1` is not a number in range",
        ),
        (
            "--bound",
            "size=much",
            "--bound: `much` is not a number in range",
        ),
        (
            "--sea",
            "1,2,3",
            "--sea: `1,2,3` is neither a target nor normal water's and islands' with a comma \
             between, each with or without a `chance:` and a `least-` before it",
        ),
        (
            "--sea",
            "x:1",
            "--sea: `x:1` is neither a target nor normal water's and islands' with a comma \
             between, each with or without a `chance:` and a `least-` before it",
        ),
        (
            "--sea",
            "x-1",
            "--sea: `x-1` is neither a target nor normal water's and islands' with a comma \
             between, each with or without a `chance:` and a `least-` before it",
        ),
        (
            "--sea",
            "1,x",
            "--sea: `1,x` is neither a target nor normal water's and islands' with a comma \
             between, each with or without a `chance:` and a `least-` before it",
        ),
        (
            "--sea",
            "10001:1",
            "the generation: settings: the chance of a sea 10001: 0 to 10000 ten-thousandths",
        ),
        (
            "--gate-room",
            "x",
            "--gate-room: `x` is not a number in range",
        ),
        (
            "--gate-room",
            "401",
            "the generation: settings: the gates' room 401: at most 400 cells",
        ),
        (
            "--passages",
            "open",
            "--passages: `open` is not hold or chance",
        ),
        ("--moves", "x", "--moves: `x` is not a number in range"),
        (
            "--moves",
            "65536",
            "--moves: `65536` is not a number in range",
        ),
        ("--work", "x", "--work: `x` is not a number in range"),
        ("--judge", "day", "--judge: `day` is not `name=number`"),
        (
            "--judge",
            "day=-1",
            "--judge: `-1` is not a number in range",
        ),
        (
            "--judge",
            "week=7",
            "--judge: no number `week` (known: horizon, contest, basics, apart, mines, day, boats, \
             armies)",
        ),
        (
            "--judge",
            "armies=1/2",
            "--judge: `armies` takes 5 numbers, not 2",
        ),
        ("--judge", "boats=2", "--judge: `boats` is 0 or 1"),
        (
            "--judge",
            "apart=0",
            "the generation: settings: the balance's `apart` 0: 1 to 112",
        ),
        (
            "--weight",
            "shut=1001",
            "the generation: settings: the weight 1001 of `shut`: at most 1000",
        ),
        (
            "--attempts",
            "9",
            "the generation: settings: 9 attempts: 1 to 8",
        ),
        ("--redraws", "x", "--redraws: `x` is not a number in range"),
        (
            "--redraws",
            "256",
            "--redraws: `256` is not a number in range",
        ),
        (
            "--recounts",
            "65536",
            "--recounts: `65536` is not a number in range",
        ),
        (
            "--recounts",
            "65535",
            "the generation: settings: the attempts, tries, redraws, recounts, moves and work come to 5484007040 \
             site pairs: at most 4800000000",
        ),
        ("--look", "x", "--look: `x` is not a number in range"),
        (
            "--look",
            "10001",
            "the generation: settings: the look's limit 10001: at most 10000",
        ),
        ("--tries", "256", "--tries: `256` is not a number in range"),
        (
            "--tries",
            "17",
            "the generation: settings: 17 tries: 1 to 16",
        ),
        (
            "--template",
            "6LM10",
            "--template: 2 templates are named `6LM10`: `6LM10#1` (index 40), `6LM10#2` (index 41)",
        ),
        ("--template", "6LM10#3", "--template: no template `6LM10#3`"),
        ("--template", "2SM2a#0", "--template: no template `2SM2a#0`"),
        ("--template", "#900", "--template: no template `#900`"),
        ("--template", "2SM", "--template: no template `2SM`"),
        (
            "--template",
            "41",
            "--template: `6LM10` (index 41) does not fit the settings",
        ),
    ] {
        assert_eq!(with(&[&preset[..], &[option, value]].concat()), text);
    }
    assert!(
        with(&["--weight", "portals=1"])
            .starts_with("--weight: no objective `portals` (known: teleports, shipyards, ")
    );
    assert_eq!(
        with(&["--preset", "sod:best"]),
        "--preset: no preset `sod:best` (known: sod:default, sod:fair)"
    );
    // By hand: how long to search is asked for, and something to search for.
    assert_eq!(
        with(&["--weight", "size=1"]),
        "--work is needed without --preset"
    );
    assert_eq!(with(&["--work", "0"]), "--tries is needed without --preset");
    assert_eq!(
        with(&["--work", "0", "--tries", "1"]),
        "the generation: settings: no objective has a weight"
    );
    // A pack whose presets' file is no such file.
    let pack = dir.join("packs/base");
    std::fs::create_dir_all(&pack).unwrap();
    std::fs::copy(root().join("packs/base/core.toml"), pack.join("core.toml")).unwrap();
    std::fs::write(pack.join("rmg-presets.toml"), "[[preset]]\n").unwrap();
    let packs = dir.join("packs").display().to_string();
    let error = with(&[
        "--packs-dir",
        &packs,
        "--packs",
        "base",
        "--preset",
        "base:x",
    ]);
    assert!(error.contains("missing field `key`"), "{error}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `bench` takes the same options (the workload `rmg/objective-xl`): the k-th map is `generate`'s
/// with the seed and the choices seed plus k, its cost beside it.
#[test]
fn bench_generates_objective_maps_too() {
    let dir = scratch("bench-objective");
    let mut args = s1_2p_with(&dir, &["--preset", "sod:default", "--work", "0"]);
    args.drain(..2);
    let args = Args::parse(&args).unwrap();
    let asked = ObjectiveOptions::parse(&args).unwrap();
    let mut options = options(&args).unwrap();
    let report = bench::run(&options, asked.as_ref(), 2).unwrap();
    options.seed += 1;
    options.choices_seed += 1;
    let map = generate_with(&options, asked.as_ref()).unwrap();
    let line = report.lines().nth(1).unwrap();
    let head = format!("seed {}: {} (2 players), ", options.seed, map.template);
    assert!(line.starts_with(&head), "{line}");
    let cost = f64::from(map.report.unwrap().cost) / f64::from(h3_rmg::COST_WHOLE);
    assert!(
        line.ends_with(&format!(", cost {:.2} %", 100.0 * cost)),
        "{line}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// E30 T7b: a twin is the same map for both its players: with its levels exchanged and its colours swapped it is
/// itself again, whichever start it keeps and whichever level comes first in the file; the game builds it.
#[test]
fn a_twin_is_the_same_for_both_its_players() {
    use h3_map::model::Body;
    let packs = root().join("packs");
    let map = |levels: &str| {
        let mut args = strings(&["--out", "none", "--packs-dir", packs.to_str().unwrap()]);
        args.extend(strings(&["--seed", "8", "--size", "s", "--humans", "none"]));
        args.extend(strings(&["--players", "2", "--computers", "0"]));
        args.extend(strings(&["--water", "none", "--levels", levels]));
        let file = generated(&args).unwrap().file;
        h3_map::read(&file, &h3_map::Limits::default()).unwrap()
    };
    let raw = map("1");
    let rules = crate::ai::census::original_rules_of("base:faithful").unwrap();
    for (kept, turned) in [(0, false), (0, true), (1, false)] {
        let twin = twin::twin(&raw, kept, turned).unwrap();
        let mut other = twin.clone();
        games::swap_colours(&mut other).unwrap();
        for player in &mut other.players {
            if let Some(town) = player.details.as_mut().and_then(|d| d.main_town.as_mut()) {
                town.pos.z = 1 - town.pos.z;
            }
        }
        let half = other.objects.len() / 2;
        other.objects.rotate_left(half);
        for object in &mut other.objects {
            object.pos.z = 1 - object.pos.z;
            // The copies' identifiers are their own.
            if let Body::Monster(monster) = &mut object.body {
                monster.identifier = monster.identifier.map(|i| i ^ (1 << 24));
            }
            if let Body::Town(town) = &mut object.body {
                town.identifier = town.identifier.map(|i| i ^ (1 << 24));
            }
        }
        assert!(twin == other, "start {kept}, turned {turned}");
        let first = usize::from(twin.objects[0].pos.z);
        assert_eq!(first, usize::from(turned));
        let owners: Vec<u8> = (twin.objects.iter())
            .filter_map(|o| match &o.body {
                Body::Town(town) if town.owner != 0xFF => Some(town.owner),
                _ => None,
            })
            .collect();
        assert_eq!(owners.len(), 2);
        let setup = h3_map::import(&twin, &rules).unwrap();
        h3_game::GameState::new(&rules, &setup, 1).unwrap();
    }
    assert!(twin::twin(&map("2"), 0, false).is_err());
}

/// E30 increment 7: a pair of games on a map by each generator asked for, once as made and once with the
/// colours swapped, each the game a host of fair players plays by a plain loop; it resumes, keeps one
/// measurement a folder and prints a line a game.
#[test]
fn games_are_played_in_pairs_with_the_colours_swapped() {
    use crate::ai::sweep::Outcome;
    use games::{Pair, rows};
    use h3_sim::computer::{Host, Variant};
    let out = scratch("games").join("results");
    let packs = root().join("packs");
    let words = |more: &[&str]| {
        let (out, packs) = (out.to_str().unwrap(), packs.to_str().unwrap());
        let given = ["--out", out, "--packs-dir", packs, "--size", "s"];
        Args::parse(&strings(&[&given[..], more].concat())).unwrap()
    };
    let asked = ["--generators", "original,sod:default/0+0", "--maps", "1"];
    let short = [&asked[..], &["--seed", "8", "--days", "2"]].concat();
    games::main(&words(&short)).unwrap();
    let found: Vec<Pair> = crate::ai::games::results(&out).unwrap();
    assert_eq!(found.len(), 2);
    for pair in &found {
        assert_eq!((pair.note.as_str(), pair.games.len()), ("", 2), "{pair:?}");
        assert_eq!((pair.levels, pair.water.as_str()), (1, "normal"));
        assert_eq!(pair.factions.len(), 2);
        assert_eq!(pair.judged.as_ref().unwrap().starts.len(), 2);
        for (game, swapped) in pair.games.iter().zip([false, true]) {
            assert_eq!((game.swapped, game.outcome), (swapped, Outcome::Played));
            // Both start alike: one town each, whoever's it is.
            assert_eq!(game.held.last().unwrap().day, game.day);
        }
        assert!(pair.games[0] != pair.games[1]);
    }
    // The original's map, its games by a plain loop, the colours swapped in the file's bytes.
    let generated = {
        let mut args = strings(&["--out", "none", "--packs-dir", packs.to_str().unwrap()]);
        args.extend(strings(&["--seed", "8", "--size", "s", "--humans", "none"]));
        args.extend(strings(&["--players", "2", "--computers", "0"]));
        generated(&args).unwrap()
    };
    let rules = crate::ai::census::original_rules_of("base:faithful").unwrap();
    let raw = h3_map::read(&generated.file, &h3_map::Limits::default()).unwrap();
    let mut other = raw.clone();
    games::swap_colours(&mut other).unwrap();
    assert!(raw != other);
    let mut again = other.clone();
    games::swap_colours(&mut again).unwrap();
    assert_eq!(raw, again);
    let setups = [&raw, &other].map(|raw| format!("{:#?}", h3_map::import(raw, &rules).unwrap()));
    let changed = (setups[0].lines().zip(setups[1].lines())).filter(|(a, b)| a != b);
    let (mut made, mut swapped): (Vec<&str>, Vec<&str>) = changed.unzip();
    // Both players' town types (as a mask and by name) and main towns, both towns' owners.
    assert_eq!(made.len(), 8);
    made.sort_unstable();
    swapped.sort_unstable();
    assert_eq!(made, swapped);
    for (raw, game) in [&raw, &other].into_iter().zip(&found[0].games) {
        let mut setup = h3_map::import(raw, &rules).unwrap();
        setup.difficulty = 1;
        crate::ai::sweep::computers(&mut setup);
        let mut state = h3_game::GameState::new(&rules, &setup, 8000).unwrap();
        let mut host = Host::every(8000, 2, Variant::Fair);
        let mut commands = 0;
        while !state.is_over() && state.day() <= 2 {
            let (actor, command) = host.next(&state, &rules).unwrap();
            h3_game::apply(&mut state, &rules, actor, command, &mut h3_game::NoopSink).unwrap();
            commands += 1;
        }
        assert_eq!((game.day, game.commands), (state.day(), commands));
    }
    // Again: nothing left to play; another day limit is another measurement.
    let before = std::fs::metadata(out.join("original/s-00008-g0.toml")).unwrap();
    games::main(&words(&short)).unwrap();
    let after = std::fs::metadata(out.join("original/s-00008-g0.toml")).unwrap();
    assert_eq!(before.modified().unwrap(), after.modified().unwrap());
    let longer = [&asked[..], &["--seed", "8", "--days", "3"]].concat();
    assert!(
        games::main(&words(&longer))
            .unwrap_err()
            .contains("to day 2")
    );
    // A seed whose original's map has one start only is no game's; the same games by another build are none.
    let alone = ["--generators", "original", "--maps", "1", "--seed", "202"];
    games::main(&words(&[&alone[..], &["--days", "2"]].concat())).unwrap();
    let file = out.join("original/s-00202-g0.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    let pair: Pair = toml::from_str(&text).unwrap();
    assert_eq!(
        (pair.unfit, pair.note.as_str(), pair.games.len()),
        (true, "1 players", 0)
    );
    assert_eq!(pair.build, found[0].build);
    std::fs::write(&file, text.replace(&pair.build, "other")).unwrap();
    let refused = games::main(&words(&short)).unwrap_err();
    assert!(refused.contains("of the build `other`"), "{refused}");
    std::fs::remove_file(&file).unwrap();
    let text = rows(&out).unwrap();
    let columns: Vec<usize> = text.lines().map(|l| l.split('\t').count()).collect();
    assert_eq!(columns, [columns[0]; 5]);
    for wrong in [
        ["--generators", "sod:default/3"],
        ["--generators", "sod:none"],
        ["--bogus", "1"],
    ] {
        let fresh = ["--days", "2", "--seed", "9", "--maps", "1"];
        let args = words(&[&fresh[..], &wrong].concat());
        assert!(games::main(&args).is_err(), "{wrong:?}");
    }
    let _ = std::fs::remove_dir_all(out.parent().unwrap());
}

/// E30 increment 7: the summary's numbers on four maps made up: how often the start won that the measure
/// calls the better, the spread from the products of two games of a map, who moves first, the ranks.
#[test]
fn the_games_summary_counts_the_better_start_s_wins() {
    use crate::ai::sweep::Outcome;
    use games::{Judged, Pair, Played, summary};
    let game = |swapped, winner: Option<u8>, day| Played {
        swapped,
        outcome: Outcome::Played,
        problems: 0,
        note: String::new(),
        winner,
        standing: [true; 2],
        day,
        commands: 1,
        seconds: 2.0,
        held: Vec::new(),
    };
    // The first start has more treasure, by `score`; on the last map the second has.
    let pair = |seed, score, starts: [u64; 2], winners: [Option<u8>; 2]| Pair {
        generator: "original".to_owned(),
        size: "s".to_owned(),
        levels: 1,
        water: "none".to_owned(),
        template: "T".to_owned(),
        seed,
        game: 0,
        game_seed: games::game_seed(seed, 0),
        profile: "base:faithful".to_owned(),
        difficulty: 1,
        days: 112,
        policy: 1,
        build: String::new(),
        unfit: false,
        note: String::new(),
        generation: 0.1,
        factions: vec![0, 1],
        judged: Some(Judged {
            total: score * 3 / 16,
            scores: [score, 0, 0, 0, 0, 0, 0],
            starts: starts.map(|t| [t, 5, 1, 9, 9]).to_vec(),
        }),
        games: vec![
            game(false, winners[0], 10 * seed),
            game(true, winners[1], 10 * seed + 5),
        ],
    };
    let results = [
        pair(1, 1_600, [6, 5], [Some(0), Some(1)]),
        pair(2, 3_200, [8, 5], [Some(0), None]),
        pair(3, 4_800, [9, 5], [Some(0), Some(0)]),
        pair(4, 6_400, [3, 9], [Some(1), Some(1)]),
        Pair {
            game: 1,
            ..pair(3, 4_800, [9, 5], [Some(0), None])
        },
        Pair {
            game: 1,
            ..pair(4, 6_400, [3, 9], [Some(1), Some(1)])
        },
        // No map was made: left out.
        Pair {
            judged: None,
            games: Vec::new(),
            ..pair(5, 0, [0, 0], [None, None])
        },
    ];
    let text = summary(&results);
    let row = text.lines().last().unwrap();
    let cells: Vec<&str> = row.split('|').map(str::trim).collect();
    assert_eq!(
        cells[1..9],
        ["s", "original", "4", "12", "17", "35", "2.0", "7.5"],
        "{text}"
    );
    // The first start won 6 of 12, who moves first 8.
    assert!(cells[9].starts_with("0.500 ±"), "{text}");
    assert!(cells[10].starts_with("0.667 ±"), "{text}");
    // Two maps have two pairs: the products 0.5 by 0.25 and -0.5 by -0.5, their mean's root.
    assert_eq!(cells[11], "0.43", "{text}");
    // The better start's shares 0.5, 0.75, 0.875 and 1.
    assert!(cells[12].starts_with("0.781 ±"), "{text}");
    assert_eq!(cells[13], "0.50 0.75 0.94", "{text}");
    assert_eq!(cells[14], "+1.00", "{text}");
    assert_eq!(cells[15], "+1.00 - - - -", "{text}");
}

/// Made-up games of the verdict's sample of `size`: `maps` seeds from 10 000 on by the three generators, `pairs`
/// pairs each, in which either start won one game of every pair, on day 40.
fn verdict_games(size: &str, maps: u32, pairs: u32) -> Vec<games::Pair> {
    let game = |swapped| games::Played {
        swapped,
        outcome: crate::ai::sweep::Outcome::Played,
        problems: 0,
        note: String::new(),
        winner: Some(u8::from(swapped)),
        standing: [true; 2],
        day: 40,
        commands: 1,
        seconds: 1.0,
        held: Vec::new(),
    };
    let mut all = Vec::new();
    for seed in 10_000..10_000 + maps {
        let (levels, water, town) = games::by_seed(seed);
        for generator in ["original", "sod:default", "sod:fair"] {
            all.extend((0..pairs).map(|k| games::Pair {
                generator: generator.to_owned(),
                size: size.to_owned(),
                levels,
                water: water_text(water).to_owned(),
                template: "T".to_owned(),
                seed,
                game: k,
                game_seed: games::game_seed(seed, k),
                profile: "base:faithful".to_owned(),
                difficulty: 1,
                days: if size.ends_with('l') { 224 } else { 112 },
                policy: 1,
                build: "b".to_owned(),
                unfit: false,
                note: String::new(),
                generation: 0.1,
                factions: vec![town.into(); 2],
                judged: None,
                games: vec![game(false), game(true)],
            }));
        }
    }
    all
}

/// The first start wins every game of `generator`'s first `maps` maps, whose square is then a quarter.
fn lopsided(all: &mut [games::Pair], generator: &str, maps: u32) {
    let of = |p: &&mut games::Pair| p.generator == generator && p.seed < 10_000 + maps;
    for game in all.iter_mut().filter(of).flat_map(|p| &mut p.games) {
        game.winner = Some(0);
    }
}

/// `undecided` of `generator`'s games without a winner and `early` others over on day 14, none of them on the
/// first maps, which [`lopsided`] takes. At most one map gets a pair with one game undecided, whose square stays 0.
fn ends(all: &mut [games::Pair], generator: &str, undecided: usize, early: usize) {
    let of = |p: &&mut games::Pair| p.generator == generator && p.seed >= 10_050;
    let mut games = all.iter_mut().filter(of).flat_map(|p| &mut p.games);
    for game in games.by_ref().take(undecided) {
        (game.winner, game.day) = (None, 113);
    }
    games.take(early).for_each(|game| game.day = 14);
}

/// The cells of `text`'s table by a generator, its size first, without the heading's.
fn verdict_rows(text: &str, size: &str, generator: &str) -> Vec<Vec<String>> {
    (text.lines())
        .map(|l| l.split('|').map(|c| c.trim().to_owned()).collect())
        .filter(|cells: &Vec<String>| cells.len() == 9 && cells[1] == size && cells[2] == generator)
        .collect()
}

/// E30, decision 28: S's and M's goals, each met with the last number that is and missed with the next, and
/// what is said beside them.
#[test]
fn the_verdict_holds_the_games_to_the_users_goals() {
    let words = |text: &str, size: &str, generator: &str| -> Vec<String> {
        let rows = verdict_rows(text, size, generator);
        rows.into_iter().map(|mut cells| cells.remove(7)).collect()
    };
    // S: a mean square of 18 quarters over 200 maps is 0.15's; 100 and 500 of 2 000 games are 5 and 25 %.
    let mut small = verdict_games("s", 200, 5);
    lopsided(&mut small, "sod:default", 18);
    ends(&mut small, "sod:default", 100, 500);
    lopsided(&mut small, "sod:fair", 19);
    ends(&mut small, "sod:fair", 101, 501);
    let text = verdict::judge(&small).unwrap();
    assert_eq!(words(&text, "s", "original"), ["-"; 3], "{text}");
    assert_eq!(words(&text, "s", "sod:default"), ["met"; 3], "{text}");
    assert_eq!(words(&text, "s", "sod:fair"), ["**missed**"; 3], "{text}");
    let rows = verdict_rows(&text, "s", "sod:default");
    // By hand: 18 of 200 at a quarter vary by 0.25² · 0.09 · 0.91 · 200/199, the root over √200 the error.
    assert_eq!(
        rows[0][4..7],
        ["0.150 (square 0.02250)", "0.00507 of the square", "0.15"]
    );
    assert_eq!(
        (rows[1][4].as_str(), rows[1][6].as_str()),
        ("5.00 %", "5 %")
    );
    assert_eq!(
        (rows[2][4].as_str(), rows[2][6].as_str()),
        ("25.00 %", "25 %")
    );
    // The games of 10 maps undecided: the shares' error is that of 10 of 200.
    assert_eq!(rows[1][5], "1.54 %");
    assert!(text.contains(
        "- s: 200 maps, seeds 10000 to 10199, 10 games each. Left out, no map for two: none."
    ));
    assert!(
        text.contains("- **sod:default: all 3 goals met.**\n"),
        "{text}"
    );
    assert!(
        text.contains(
            "- **sod:fair: 3 of 3 goals missed:** s, spread; s, undecided after day 112; s, over by day 14.\n"
        ),
        "{text}"
    );
    assert!(text.contains("- No games of size m, l, xl.\n"), "{text}");
    assert!(!text.contains("may be said"), "{text}");

    // M: over an original's 0, k quarters are k/200 with an error of about √k/200: 3 are within two, 4 not.
    let mut medium = verdict_games("m", 200, 5);
    lopsided(&mut medium, "sod:default", 3);
    ends(&mut medium, "sod:default", 500, 100);
    lopsided(&mut medium, "sod:fair", 4);
    ends(&mut medium, "sod:fair", 501, 101);
    let text = verdict::judge(&medium).unwrap();
    assert_eq!(words(&text, "m", "sod:default"), ["met"; 3], "{text}");
    assert_eq!(words(&text, "m", "sod:fair"), ["**missed**"; 3], "{text}");
    let rows = verdict_rows(&text, "m", "sod:default");
    assert_eq!(
        rows[0][4..7],
        ["+0.00375", "0.00215", "two errors, 0.00431"]
    );
    assert_eq!((rows[1][6].as_str(), rows[2][6].as_str()), ("25 %", "5 %"));
    // Of an error of 0.00215 a true difference of 2.84 is seen: 0.0061, a spread of 0.08.
    assert!(
        text.contains(
            "a true difference of 0.00612 four times in five: a spread of 0.08; one more even"
        ),
        "{text}"
    );

    // "More even" by the same measure the other way, and by the maps' differences: a lopsided map that both
    // have takes nothing from it.
    for size in ["s", "m"] {
        for (more, may) in [(3, "may not be said"), (4, "may be said")] {
            let mut games = verdict_games(size, 200, 5);
            lopsided(&mut games, "original", more);
            let text = verdict::judge(&games).unwrap();
            assert_eq!(text.matches(may).count(), 2, "{text}");
            assert_eq!(words(&text, size, "sod:fair"), ["met"; 3], "{text}");
        }
        let mut games = verdict_games(size, 200, 5);
        for generator in ["original", "sod:default"] {
            lopsided(&mut games, generator, 10);
        }
        let text = verdict::judge(&games).unwrap();
        assert!(
            text.contains("the square is 0.00000 below, two standard errors are 0.00000"),
            "{text}"
        );
        assert!(
            text.contains(&format!("{size}, sod:default, spread 0.112 against")),
            "{text}"
        );
    }

    // Both sizes and the two that are only reported, a game of which needed the system's step.
    let mut all = [small, medium].concat();
    for size in ["l", "xl"] {
        all.extend(verdict_games(size, 20, 1));
    }
    let last = all.last_mut().unwrap();
    last.games[1].problems = 2;
    last.games[0].winner = None;
    let text = verdict::judge(&all).unwrap();
    assert!(
        text.contains("- **sod:default: all 6 goals met.**"),
        "{text}"
    );
    assert!(
        text.contains("- **sod:fair: 6 of 6 goals missed:**"),
        "{text}"
    );
    assert!(
        text.contains("- xl, sod:fair: games with a refused command or a stall: 1."),
        "{text}"
    );
    assert!(
        text.contains(
            "- xl, sod:fair (no goal): 40 games to day 224, undecided 2 %, over by day 14 0 %, the decided \
             games' median end day 40."
        ),
        "{text}"
    );
    assert!(!text.contains("No games of size"), "{text}");
    assert!(verdict_rows(&text, "xl", "original").is_empty());
}

/// What is not the goals' sample is refused; more of it changes nothing.
#[test]
fn the_verdict_refuses_another_sample() {
    use crate::ai::sweep::Outcome;
    let whole = verdict_games("s", 200, 5);
    // The last pair of the last map: `sod:fair`, seed 10 199.
    let changed = |change: &dyn Fn(&mut games::Pair)| {
        let mut all = whole.clone();
        change(all.last_mut().unwrap());
        verdict::judge(&all).unwrap_err()
    };
    let is = |refused: String, why: &str| assert!(refused.contains(why), "{why}: {refused}");
    is(verdict::judge(&[]).unwrap_err(), "no games");
    is(
        changed(&|p| (p.seed, p.game_seed) = (9_999, games::game_seed(9_999, 4))),
        "a map seed below 10000",
    );
    is(
        changed(&|p| p.game_seed = 4),
        "a game seed that the maps share",
    );
    is(changed(&|p| p.build.clear()), "does not name its build");
    is(
        changed(&|p| p.build = "c".to_owned()),
        "of the build c, others of b",
    );
    is(
        changed(&|p| p.generator = "twin:original".to_owned()),
        "a generator the goals",
    );
    is(changed(&|p| p.size = "g".to_owned()), "an unknown size");
    is(changed(&|p| p.levels = 1), "levels or water");
    is(
        changed(&|p| p.water = "random".to_owned()),
        "levels or water",
    );
    is(
        changed(&|p| p.difficulty = 4),
        "not base:faithful at difficulty Normal",
    );
    is(
        changed(&|p| p.profile = "base:fixed".to_owned()),
        "not base:faithful",
    );
    is(changed(&|p| p.days = 224), "to day 224, not 112");
    is(
        changed(&|p| p.factions[1] += 1),
        "one town type on both sides",
    );
    is(
        changed(&|p| p.factions = vec![0; 2]),
        "not the seed's one town type",
    );
    is(
        changed(&|p| (p.game, p.game_seed) = (3, 10_199_003)),
        "there twice",
    );
    // A game that did not play out has no score, whoever's fault it was.
    is(
        changed(&|p| (p.games[1].outcome, p.games[1].note) = (Outcome::Stuck, "why".to_owned())),
        "without a score, which the goals do not say how to count: s seed 10199 by sod:fair, pair 4: why",
    );
    is(
        changed(&|p| (p.games, p.note) = (Vec::new(), "Hung: long".to_owned())),
        "pair 4: Hung: long",
    );
    // Too few maps or pairs, and a gap.
    let without = |gone: &dyn Fn(&games::Pair) -> bool| {
        let all: Vec<games::Pair> = whole.iter().filter(|p| !gone(p)).cloned().collect();
        verdict::judge(&all).unwrap_err()
    };
    is(
        without(&|p| p.seed == 10_199),
        "s: 199 of 200 maps with 5 pairs: seed 10199 by original has 0",
    );
    is(
        without(&|p| p.game == 4),
        "s: 0 of 200 maps with 5 pairs: seed 10000 by original has 4",
    );
    is(
        without(&|p| p.seed == 10_070 && p.generator == "sod:default" && p.game == 2),
        "s: 70 of 200 maps with 5 pairs: seed 10070 by sod:default has 4",
    );
    // More maps and pairs are not judged, however they went.
    let judged = verdict::judge(&whole).unwrap();
    let mut more = verdict_games("s", 210, 7);
    for pair in more.iter_mut().filter(|p| p.seed >= 10_200 || p.game >= 5) {
        pair.games.iter_mut().for_each(|g| g.winner = Some(0));
    }
    let beside =
        "- Not judged, of maps left out or beyond the goals' sample: 1410 pairs of games.\n";
    let text = verdict::judge(&more).unwrap();
    assert!(text.contains(beside), "{text}");
    assert_eq!(text.replace(beside, ""), judged);
    // A seed of which one generator gave no map for two is left out for all, and the next one after the last
    // is needed for it.
    let mut other = verdict_games("s", 201, 5);
    for pair in other
        .iter_mut()
        .filter(|p| p.seed == 10_007 && p.generator == "original")
    {
        (pair.unfit, pair.note, pair.games) = (true, "1 players".to_owned(), Vec::new());
    }
    let text = verdict::judge(&other).unwrap();
    assert!(
        text.contains(
            "200 maps, seeds 10000 to 10200, 10 games each. Left out, no map for two: 10007 (original: 1 players)."
        ),
        "{text}"
    );
    other.retain(|p| p.seed < 10_200);
    is(verdict::judge(&other).unwrap_err(), "s: 199 of 200 maps");
}
