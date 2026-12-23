//! How far a map is from the original's look (E30 T4a; `docs/rules/surveys/E30-look.md`): the
//! statistics of finished maps, their distance from the original's own maps, and what the distance is
//! worth: damaged maps, a blind sheet for the eye, a learned critic. Port-only, `base:faithful`, the
//! SoD format.
//!
//! ```text
//! look="cargo run --release -p h3-pack-rmg --features lab --example look --"
//! $look pictures --out DIR [--size M] [--maps 3] [--ways original,hybrid:1]
//! $look measure --out FILE [--seeds 1] [--again 0] [--every 1] [--water normal] [--players 2] \
//!     [--ways original,noise:0.5]
//! $look same --out - [--every 40]
//! $look files --out FILE --maps DIR
//! $look report REFERENCE SCALE TEST MAPS...
//! $look parts REFERENCE SCALE MAPS
//! $look seas REFERENCE SCALE MAPS...
//! $look table REFERENCE SCALE
//! $look borders --out - [--every 8]
//! $look cost --out - [--every 40]
//! $look critic REFERENCE SCALE TEST MAPS...
//! $look patches --out - [--again 4] [--every 2] [--ways ...]
//! $look blind --out DIR [--maps 24] [--ways ...]
//! $look eye REFERENCE SCALE KEY MARKS
//! $look moved --out - [--again 3] [--every 8] [--profile base:strict-fixed] [--flip cosmetic]
//! $look quantiles REFERENCE SCALE REFERENCE SCALE packs/sod/rmg-look.toml
//! $look verdicts [--profile base:strict-fixed] REFERENCE SCALE TEST MAPS...
//! $look refused [--profile base:strict-fixed] MAPS...
//! $look places [--profile base:strict-fixed] STATISTIC MAPS...
//! $look attempts --out FILE [--again 9] [--every 1] [--players 2] [--profile base:strict-fixed]
//! $look missed FILE...
//! $look scores --out FILE [--of original,layout,custom,custom:3500] [--seeds 60] [--size S] [--levels 1] [--players 2]
//! ```
//!
//! `measure` makes the baseline's cases (the example `layouts`) each `way` and writes their
//! statistics; `--again` takes other seeds of the same templates and settings, `--every` each
//! so-many-th case, `--players` those of so many players. `files` measures the map files of a folder in their place (a second corpus).
//! `report` compares the measured maps of its files with the originals of REFERENCE, the score's scale
//! set by the originals of SCALE and the false alarms counted on those of TEST. `moved` says which quirk
//! flag of the rmg context moves the look; every command that makes maps takes a profile and flags that
//! are not as it has them (`rules.rs`). `quantiles` writes the tables of the short form in integers, of
//! `faithful`'s maps and then of `strict-fixed`'s, `verdicts` compares that form, on its table, with the one in
//! floats, `refused` says which maps it refuses and why. `places` shows where one statistic stands. `attempts` makes the cases' custom maps as play
//! does, by the default preset with its gates, and writes how each attempt was judged; `missed` counts
//! the maps that no attempt of the first one to four gave. `damage.rs` has the ways, `stats.rs` the
//! statistics, `score.rs` the distance, `guise.rs` the integer form's part.
// An adapter's tool: threads and floats, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write as _;
use std::process::ExitCode;
use std::sync::Mutex;

use h3_map::Limits;
use h3_rmg::{NoTrace, StepState, Trace, generate};

mod canvas;
#[path = "../cases/mod.rs"]
mod cases;
#[path = "borders.rs"]
mod course; // The lab's name for it: `stats.rs` is read there too, beside borders of the lab's own.
mod critic;
mod damage;
mod guise;
mod hybrid;
#[path = "../lab/input.rs"]
#[allow(dead_code)] // The lab's variants use the rest.
mod input;
#[path = "../lab/model.rs"]
#[allow(dead_code)]
mod model;
#[path = "../lab/options.rs"]
#[allow(dead_code)]
mod options;
mod patches;
mod picture;
mod record;
#[path = "../lab/refine.rs"]
mod refine;
mod rules;
mod score;
mod shape;
mod stats;
#[path = "../../src/tests/look/witness.rs"]
mod witness; // The test of the pack's table makes the same maps.

use canvas::Canvas;
use cases::{Case, SIZES, WATERS, cases, mix, shared_out};
use damage::Treatment;
use guise::Maker;
use record::Record;
use rules::Rules;
use score::{BLOCKS, ORDINARY, Reference, Score};
use stats::Family;

/// What is noted of a map beside its statistics.
const FACTOR: &str = "aside.factor";
const RIM: &str = "aside.rim";

struct Args {
    seeds: u64,
    every: usize,
    again: u64,
    ways: Vec<Treatment>,
    out: String,
    size: Option<usize>,
    levels: Option<usize>,
    water: Option<usize>,
    players: Option<u8>,
    maps: String,
    of: String,
    profile: String,
    flips: Vec<String>,
}

fn args(rest: &[String]) -> Option<Args> {
    let mut out = Args {
        seeds: 1,
        every: 1,
        again: 0,
        ways: vec![Treatment::ORIGINAL],
        out: String::new(),
        size: None,
        levels: None,
        water: None,
        players: None,
        maps: String::new(),
        of: "original".to_owned(),
        profile: "base:faithful".to_owned(),
        flips: Vec::new(),
    };
    for pair in rest.chunks(2) {
        let [name, value] = pair else { return None };
        match name.as_str() {
            "--seeds" => out.seeds = value.parse().ok()?,
            "--every" => out.every = value.parse().ok().filter(|&n| n > 0)?,
            "--again" => out.again = value.parse().ok()?,
            "--out" => out.out = value.clone(),
            "--ways" => {
                out.ways = (value.split(','))
                    .map(Treatment::parse)
                    .collect::<Option<_>>()?;
            }
            "--size" => out.size = Some(SIZES.iter().position(|s| s.1 == value)?),
            "--levels" => out.levels = Some(["1", "2"].iter().position(|l| l == value)?),
            "--water" => out.water = Some(WATERS.iter().position(|w| w.1 == value)?),
            "--players" => out.players = Some(value.parse().ok()?),
            "--of" => out.of = value.clone(),
            "--maps" => out.maps = value.clone(),
            "--profile" => out.profile = value.clone(),
            "--flip" => out.flips = value.split(',').map(str::to_owned).collect(),
            _ => return None,
        }
    }
    (!out.out.is_empty()).then_some(out)
}

/// The cases asked for, in an order that spreads the large maps over the threads.
fn chosen(rules: &Rules, args: &Args) -> Vec<Case> {
    let all = cases(&rules.part, args.seeds, args.players);
    let count = all.len() / args.every;
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|&k| (mix(k as u64), k));
    order.truncate(count);
    let mut out: Vec<Case> = (order.into_iter().map(|k| all[k]))
        .filter(|c| args.size.is_none_or(|s| s == c.size))
        .filter(|c| args.levels.is_none_or(|l| l == c.levels))
        .filter(|c| args.water.is_none_or(|w| w == c.water))
        .collect();
    if args.again > 0 {
        for c in &mut out {
            c.seed = c.again(&rules.part, args.again);
        }
    }
    out
}

/// A case's maps, one a way; those that change the finished original share it.
fn made(rules: &Rules, ways: &[Treatment], case: &Case) -> Vec<Option<Canvas>> {
    let original = OnceCell::new();
    let make = |way: &Treatment| way.make(&rules.core, &rules.part, case);
    (ways.iter())
        .map(|way| {
            if way.changes() {
                let map: &Option<Canvas> = original.get_or_init(|| make(&Treatment::ORIGINAL));
                Some(way.changed(map.clone()?, case))
            } else {
                make(way)
            }
        })
        .collect()
}

/// The levels' statistics; with the first's what is noted aside, which the score does not take.
fn features(map: &Canvas) -> Vec<stats::Features> {
    let mut out: Vec<_> = (0..map.levels).map(|z| stats::features(map, z)).collect();
    out[0].stats.insert(RIM.to_owned(), map.rim());
    if let Some(factor) = map.factor {
        out[0].stats.insert(FACTOR.to_owned(), factor);
    }
    guise::note(map, &mut out);
    out
}

/// The score and the statistics of each case's map by each of `--of`'s makers, a line a map
/// ([`guise::scored`]).
fn scores(rules: &Rules, args: &Args) {
    let cases = chosen(rules, args);
    let makers: Vec<(&str, Maker)> = (args.of.split(','))
        .map(|of| (of, Maker::parse(of).expect("a maker")))
        .collect();
    let lines = shared_out(&cases, |case| {
        let line = |&maker: &(&str, Maker)| guise::scored(rules, case, maker);
        makers.iter().filter_map(line).collect::<String>()
    });
    std::fs::write(&args.out, lines.concat()).expect("written");
    println!("{} cases, {}", cases.len(), args.out);
}

/// How the attempts at each case's custom map were judged, a line a map as they are done.
fn attempts(rules: &Rules, args: &Args) {
    let cases = chosen(rules, args);
    let file = Mutex::new(File::create(&args.out).expect("written"));
    shared_out(&cases, |case| {
        let line = guise::attempts(&rules.core, &rules.part, case);
        let mut file = file.lock().expect("no panic");
        file.write_all(line.as_bytes()).expect("written");
    });
    println!("{} maps: {}", cases.len(), args.out);
}

/// The statistics of each case's map made each way.
///
/// The maps are kept as they are done, in `OUT.part`, readable as `OUT` is, which has them in the cases'
/// order: a stopped run loses little.
fn measure(rules: &Rules, args: &Args) {
    let cases = chosen(rules, args);
    let part = format!("{}.part", args.out);
    let file = Mutex::new(File::create(&part).expect("written"));
    let records = shared_out(&cases, |case| {
        let of: Vec<_> = (args.ways.iter().zip(made(rules, &args.ways, case)))
            .map(|(way, map)| {
                Some(Record {
                    way: way.name(),
                    case: *case,
                    levels: features(&map?),
                })
            })
            .collect();
        let lines: String = of.iter().flatten().map(|r| r.line() + "\n").collect();
        let mut file = file.lock().expect("no panic");
        file.write_all(lines.as_bytes()).expect("written");
        of
    });
    let records: Vec<Option<Record>> = records.into_iter().flatten().collect();
    let refused = records.iter().filter(|m| m.is_none()).count();
    let records: Vec<Record> = records.into_iter().flatten().collect();
    record::save(&args.out, &records).expect("written");
    let _ = std::fs::remove_file(part);
    println!("{} maps, {refused} refused: {}", records.len(), args.out);
}

/// The map files of a folder measured, each in its size's, levels' and water's group.
fn files(rules: &Rules, args: &Args) {
    let mut paths: Vec<_> = (std::fs::read_dir(&args.maps).expect("a folder"))
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("h3m")))
        .collect();
    paths.sort();
    let records = shared_out(&paths, |path| {
        let bytes = std::fs::read(path).expect("read");
        let map = h3_map::read(&bytes, &Limits::default()).ok()?;
        let map = Canvas::file(&map, &rules.part);
        let size = SIZES.iter().position(|s| s.0.side() == map.side)?;
        Some(Record {
            way: format!("file:{}", path.file_stem()?.to_string_lossy()),
            case: Case {
                template: 0,
                size,
                levels: map.levels as usize - 1,
                water: map.water,
                players: (0, 0),
                seed: 0,
            },
            levels: features(&map),
        })
    });
    let refused = records.iter().filter(|m| m.is_none()).count();
    let records: Vec<Record> = records.into_iter().flatten().collect();
    record::save(&args.out, &records).expect("written");
    println!("{} maps, {refused} refused: {}", records.len(), args.out);
}

/// What the statistics cost beside the generation, one thread, by size: only the ratio means anything
/// on a shared machine.
fn cost(rules: &Rules, args: &Args) {
    println!(
        "| size | maps | generation, ms a map | statistics, % of it | the patches' answers, % |"
    );
    println!("|---|---:|---:|---:|---:|");
    for (size, (_, name)) in SIZES.iter().enumerate() {
        let (mut maps, mut making, mut measuring, mut patching) = (0, 0.0, 0.0, 0.0);
        for case in chosen(rules, args).iter().filter(|c| c.size == size) {
            let start = std::time::Instant::now();
            let Some(map) = Treatment::ORIGINAL.make(&rules.core, &rules.part, case) else {
                continue;
            };
            let made = start.elapsed().as_secs_f64();
            let _ = features(&map);
            let measured = start.elapsed().as_secs_f64();
            let _ = patches::answers(&map);
            maps += 1;
            making += made;
            measuring += measured - made;
            patching += start.elapsed().as_secs_f64() - measured;
        }
        println!(
            "| {name} | {maps} | {:.0} | {:.0} | {:.0} |",
            1e3 * making / f64::from(maps.max(1)),
            100.0 * measuring / making,
            100.0 * patching / making
        );
    }
}

/// A generated map written as the original's file and read again measures the same, but for what the
/// file has not (the zones).
fn same_from_file(rules: &Rules, args: &Args) {
    let cases = chosen(rules, args);
    let apart = shared_out(&cases, |case| {
        let map = generate(
            &rules.core,
            &rules.part,
            &case.settings(),
            case.seed,
            &mut NoTrace,
        );
        let map = map.ok()?;
        let file = h3_map::generated::write(&map, &rules.core, &rules.part).ok()?;
        let read = h3_map::parse(&file, &Limits::default()).ok()?;
        let (whole, read) = (Canvas::generated(&map), Canvas::file(&read, &rules.part));
        let mut apart: BTreeMap<String, f64> = BTreeMap::new();
        for name in guise::apart(&map, &whole) {
            apart.insert(
                format!("the short form's {name}, by this lab's canvas"),
                f64::NAN,
            );
        }
        for (a, b) in features(&whole).iter().zip(features(&read)) {
            for (name, v) in &a.stats {
                let w = b.stats.get(name).copied().unwrap_or(f64::NAN);
                if (v - w).abs() > 1e-9 || w.is_nan() {
                    apart.insert(name.clone(), v - w);
                }
            }
            for (k, (p, q)) in a.histograms.iter().zip(&b.histograms).enumerate() {
                if p != q {
                    apart.insert(stats::HISTOGRAMS[k].0.to_owned(), f64::NAN);
                }
            }
        }
        Some(apart)
    });
    let mut names: BTreeMap<String, usize> = BTreeMap::new();
    for name in apart.iter().flatten().flat_map(BTreeMap::keys) {
        *names.entry(name.clone()).or_default() += 1;
    }
    println!("{} maps read from their files; apart in:", cases.len());
    for (name, n) in names {
        println!("- {name}: {n}");
    }
}

/// The surface's borders' statistics as step 6 leaves them.
#[derive(Default)]
struct AtStep6(BTreeMap<String, f64>);

impl Trace for AtStep6 {
    fn draw(&mut self, _site: u32, _value: u32) {}

    fn step_end(&mut self, step: u8, state: StepState<'_>) {
        if step == 6 {
            self.0 = course::of_cells(state.cells, 0);
        }
    }
}

/// The borders' statistics of the originals after step 6 beside those of the same maps finished.
fn borders_early(rules: &Rules, args: &Args) {
    let cases = chosen(rules, args);
    let pairs = shared_out(&cases, |case| {
        let mut early = AtStep6::default();
        let map = generate(
            &rules.core,
            &rules.part,
            &case.settings(),
            case.seed,
            &mut early,
        );
        Some((early.0, course::of_cells(&map.ok()?.cells, 0)))
    });
    let mut of: BTreeMap<&String, Vec<(f64, f64)>> = BTreeMap::new();
    for (early, late) in pairs.iter().flatten() {
        for (name, &v) in late {
            if let Some(&w) = early.get(name) {
                of.entry(name).or_default().push((w, v));
            }
        }
    }
    println!("| statistic | maps | median after step 6 | after step 15 | alike |");
    println!("|---|---:|---:|---:|---:|");
    for (name, pairs) in of {
        let median = |pick: &dyn Fn(&(f64, f64)) -> f64| {
            let mut v: Vec<f64> = pairs.iter().map(pick).collect();
            v.sort_by(f64::total_cmp);
            v[v.len() / 2]
        };
        let alike = pairs.iter().filter(|p| (p.0 - p.1).abs() < 1e-9).count();
        println!(
            "| {name} | {} | {:.3} | {:.3} | {:.0} % |",
            pairs.len(),
            median(&|p| p.0),
            median(&|p| p.1),
            100.0 * alike as f64 / pairs.len() as f64
        );
    }
}

fn pictures(rules: &Rules, args: &Args) {
    let maps = args.maps.parse().unwrap_or(3);
    for (size, levels, water) in (0..24).map(|k| (k / 6, k / 3 % 2, k % 3)) {
        let mut of = chosen(rules, args);
        of.retain(|c| (c.size, c.water, c.levels) == (size, water, levels));
        of.truncate(maps);
        if of.is_empty() {
            continue;
        }
        let scale = [9, 6, 5, 4][size];
        let drawn = shared_out(&of, |case| {
            (made(rules, &args.ways, case).iter().flatten())
                .map(|m| picture::draw(m, scale))
                .collect::<Vec<_>>()
        });
        let drawn: Vec<_> = drawn.into_iter().flatten().collect();
        let (name, water) = (SIZES[size].1, WATERS[water].1);
        let path = format!("{}/{name}{}-{water}.png", args.out, levels + 1);
        let columns = match args.ways.len() {
            1 => 3,
            n => n,
        };
        (picture::sheet(&drawn, columns).save(&path)).expect("written");
        println!("{path}");
    }
}

/// The patches' critic: each way's maps against the originals of the other seeds.
fn patches_critic(rules: &Rules, args: &Args) {
    let made_of = |cases: &[Case], ways: &[Treatment]| {
        shared_out(cases, |case| {
            (made(rules, ways, case).iter())
                .map(|m| Some((case.template % critic::FOLDS, patches::answers(m.as_ref()?))))
                .collect::<Vec<_>>()
        })
    };
    let cases = chosen(rules, args);
    let mut others = cases.clone();
    for c in &mut others {
        c.seed = c.again(&rules.part, args.again + 100);
    }
    let originals: Vec<_> = (made_of(&others, &[Treatment::ORIGINAL])
        .into_iter()
        .flatten())
    .flatten()
    .collect();
    let maps = made_of(&cases, &args.ways);
    println!("| maps made | maps | the patches' critic's AUC |\n|---|---:|---:|");
    for (k, way) in args.ways.iter().enumerate() {
        let of: Vec<_> = maps.iter().filter_map(|m| m[k].clone()).collect();
        let (a, b, _) = critic::judged(&originals, &of);
        println!("| {} | {} | {:.3} |", way.name(), of.len(), auc(&a, &b));
    }
}

/// Maps of a mix of ways drawn one a file, numbered in a mixed order, their records (`key.txt`)
/// beside them: for the eye before the score.
fn blind(rules: &Rules, args: &Args) {
    let maps: usize = args.maps.parse().unwrap_or(24);
    let cases = chosen(rules, args);
    let mut todo: Vec<(Case, Treatment)> = (0..maps)
        .map(|k| (cases[k % cases.len()], args.ways[k % args.ways.len()]))
        .collect();
    todo.sort_by_key(|(c, w)| mix(u64::from(c.seed) ^ w.way as u64));
    let drawn = shared_out(&todo, |(case, way)| {
        let map = made(rules, &[*way], case).pop()??;
        let record = Record {
            way: way.name(),
            case: *case,
            levels: features(&map),
        };
        Some((
            picture::draw(&map, [12, 9, 6, 5][case.size] / map.levels as usize),
            record,
        ))
    });
    let mut key = Vec::new();
    for (k, (picture, record)) in drawn.into_iter().flatten().enumerate() {
        (picture.save(&format!("{}/{k:02}.png", args.out))).expect("written");
        key.push(record);
    }
    record::save(&format!("{}/key.txt", args.out), &key).expect("written");
    println!("{} pictures in {}", key.len(), args.out);
}

fn load(path: &str) -> Vec<Record> {
    record::load(path).expect("a file of `measure`")
}

/// The chance that one of `b` lies above one of `a`.
pub fn auc(a: &[f64], b: &[f64]) -> f64 {
    let mut below = 0.0;
    for x in a {
        for y in b {
            below += match y.total_cmp(x) {
                std::cmp::Ordering::Greater => 1.0,
                std::cmp::Ordering::Equal => 0.5,
                std::cmp::Ordering::Less => 0.0,
            };
        }
    }
    below / (a.len() * b.len()) as f64
}

fn by_way(maps: Vec<Record>) -> Vec<(String, Vec<Record>)> {
    let mut out: Vec<(String, Vec<Record>)> = Vec::new();
    for r in maps {
        match out.iter_mut().find(|(way, _)| *way == r.way) {
            Some((_, of)) => of.push(r),
            None => out.push((r.way.clone(), vec![r])),
        }
    }
    out
}

fn report(files: &[String]) {
    let [reference, scale, test, maps @ ..] = files else {
        panic!("REFERENCE SCALE TEST MAPS...")
    };
    let reference = Reference::new(&load(reference), &load(scale));
    let test = load(test);
    let raw =
        |maps: &[Record]| -> Vec<f64> { maps.iter().map(|r| reference.score(r).raw).collect() };
    let short =
        |maps: &[Record]| -> Vec<f64> { maps.iter().map(|r| reference.score(r).short).collect() };
    let (base, base_short) = (raw(&test), short(&test));
    println!(
        "{} statistics of the surface, {} of the underground",
        reference.size(0),
        reference.size(1)
    );
    let families = Family::ALL.map(Family::name).join(" | ");
    println!(
        "\n| maps made | maps | score: 10 % | median | 90 % | above {ORDINARY} | AUC | none / normal / islands | short: above | AUC | {families} | all |"
    );
    println!("|---|{}", "---:|".repeat(9 + BLOCKS));
    let row = |way: &str, maps: &[Record]| {
        let mut raws = raw(maps);
        let shorts = short(maps);
        let share = |of: &[f64]| {
            100.0 * of.iter().filter(|&&v| v > ORDINARY).count() as f64 / of.len() as f64
        };
        let auc = auc(&base, &raws);
        let waters: [String; 3] = std::array::from_fn(|w| {
            let of = maps.iter().zip(&raws).filter(|(r, _)| r.case.water == w);
            format!("{:.0} %", share(&of.map(|(_, v)| *v).collect::<Vec<_>>()))
        });
        let waters = waters.join(" / ");
        raws.sort_by(f64::total_cmp);
        let at = |q: f64| raws[((raws.len() - 1) as f64 * q) as usize].clamp(0.0, score::WORST);
        // How often each block alone is above the ordinary.
        let mut parts = [0.0; BLOCKS];
        for r in maps {
            for (part, block) in parts.iter_mut().zip(reference.score(r).blocks) {
                *part += f64::from(u8::from(block > ORDINARY)) / maps.len() as f64;
            }
        }
        let parts = parts.map(|p| format!("{:.0} %", 100.0 * p)).join(" | ");
        println!(
            "| {way} | {} | {:.0} | {:.0} | {:.0} | {:.0} % | {auc:.3} | {waters} | {:.0} % | {:.3} | {parts} |",
            maps.len(),
            at(0.1),
            at(0.5),
            at(0.9),
            share(&raws),
            share(&shorts),
            self::auc(&base_short, &shorts),
        );
    };
    row("test originals", &test);
    for file in maps {
        for (way, maps) in by_way(load(file)) {
            row(&way, &maps);
        }
    }
    println!("\n| test originals | maps | above {ORDINARY} |\n|---|---:|---:|");
    for (size, (_, name)) in SIZES.iter().enumerate() {
        for levels in 0..2 {
            let of: Vec<f64> = (test.iter().zip(&base))
                .filter(|(r, _)| (r.case.size, r.case.levels) == (size, levels))
                .map(|(_, v)| *v)
                .collect();
            let above = of.iter().filter(|&&v| v > ORDINARY).count();
            println!(
                "| {}, {} | {} | {:.1} % |",
                name,
                levels + 1,
                of.len(),
                100.0 * above as f64 / of.len() as f64
            );
        }
    }
}

/// The bands of a map's sea, a share of the surface. The original leaves the middle nearly empty; under
/// the first there is no coast to measure.
const SEAS: [(f64, &str); 4] = [
    (0.01, "under 1 %"),
    (0.15, "1 to 15 %"),
    (0.3, "15 to 30 %"),
    (f64::INFINITY, "over 30 %"),
];

/// What a layout makes of the sea, by way, water, levels and band of the sea; the maps off by their
/// coast's block and by any other.
fn seas(files: &[String]) {
    let [reference, scale, maps @ ..] = files else {
        panic!("REFERENCE SCALE MAPS...")
    };
    let reference = Reference::new(&load(reference), &load(scale));
    println!(
        "| maps made | water, levels | sea | maps | of all | above {ORDINARY} | by the coast | by another | score, median | sea % | \
         coast per 1 000 land cells | lands per 1 000 | separate lands | rim, % of the edge, mean | factor, mean |"
    );
    println!("|---|---|---|{}", "---:|".repeat(12));
    for (way, maps) in maps.iter().flat_map(|f| by_way(load(f))) {
        for (water, levels) in [(1, 0), (1, 1), (2, 0), (2, 1)] {
            let group: Vec<&Record> = (maps.iter())
                .filter(|r| (r.case.water, r.case.levels) == (water, levels))
                .collect();
            for (k, (most, sea)) in SEAS.iter().enumerate() {
                let least = k.checked_sub(1).map_or(-1.0, |k| SEAS[k].0);
                let value = |r: &Record, name: &str| r.levels[0].stats.get(name).copied();
                let share = |r: &Record| value(r, "coast.sea").unwrap_or(0.0);
                let of: Vec<&&Record> = (group.iter())
                    .filter(|r| (least < share(r)) && (share(r) <= *most))
                    .collect();
                if of.is_empty() {
                    continue;
                }
                let scores: Vec<_> = of.iter().map(|r| reference.score(r)).collect();
                let raws: Vec<f64> = scores.iter().map(|s| s.raw).collect();
                let off = raws.iter().filter(|&&v| v > ORDINARY).count();
                let by = |coast: bool| {
                    let of = |k: usize| (BLOCKS - 2 == k) == coast;
                    let far = |s: &&Score| {
                        (s.blocks.iter().enumerate()).any(|(k, &b)| of(k) && b > ORDINARY)
                    };
                    scores.iter().filter(far).count()
                };
                let median = |mut v: Vec<f64>| {
                    v.sort_by(f64::total_cmp);
                    v.get(v.len() / 2)
                        .map_or("–".to_owned(), |v| format!("{v:.1}"))
                };
                let column =
                    |name: &str| median(of.iter().filter_map(|r| value(r, name)).collect());
                let lands = |r: &Record| {
                    let cells = SIZES[r.case.size].0.side().pow(2);
                    let land = f64::from(cells) * (1.0 - share(r));
                    Some(value(r, "coast.land_parts")? * land / 1000.0)
                };
                let rims = of.iter().filter_map(|r| value(r, RIM));
                let rim = 100.0 * rims.sum::<f64>() / of.len() as f64;
                let factors: Vec<f64> = of.iter().filter_map(|r| value(r, FACTOR)).collect();
                let factor = match factors.len() {
                    0 => "–".to_owned(),
                    n => format!("{:.2}", factors.iter().sum::<f64>() / n as f64),
                };
                println!(
                    "| {way} | {}, {} | {} | {} | {:.0} % | {off} ({:.0} %) | {} | {} | {:.0} | {} | {} | {} | {} | {rim:.0} | {factor} |",
                    WATERS[water].1,
                    levels + 1,
                    sea,
                    of.len(),
                    100.0 * of.len() as f64 / group.len() as f64,
                    100.0 * off as f64 / of.len() as f64,
                    by(true),
                    by(false),
                    median(raws.clone())
                        .parse::<f64>()
                        .expect("a number")
                        .max(0.0),
                    median(of.iter().map(|r| 100.0 * share(r)).collect()),
                    column("coast.coast_length"),
                    column("coast.land_parts"),
                    median(of.iter().filter_map(|r| lands(r)).collect()),
                );
            }
        }
    }
}

/// The statistics that make each way's score: their mean part and place.
fn parts(files: &[String]) {
    let [reference, scale, maps] = files else {
        panic!("REFERENCE SCALE MAPS")
    };
    let reference = Reference::new(&load(reference), &load(scale));
    for (way, maps) in by_way(load(maps)) {
        let mut of: BTreeMap<String, [f64; 3]> = BTreeMap::new();
        for r in &maps {
            for (name, part, place) in reference.score(r).parts {
                let sum = of.entry(name).or_default();
                sum[0] += part;
                // One that is missing has no place.
                if !place.is_nan() {
                    (sum[1], sum[2]) = (sum[1] + place, sum[2] + 1.0);
                }
            }
        }
        let mut of: Vec<_> = of.into_iter().collect();
        of.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]));
        println!(
            "\n{way}, {} maps: part of the score, place in deviations",
            maps.len()
        );
        for (name, [part, place, n]) in of.iter().take(12) {
            let part = part / maps.len() as f64;
            println!("- {name}: {part:.0}, {:+.1}", place / n.max(1.0));
        }
    }
}

/// The ranks of `values`, equal ones their mean.
fn ranks(values: &[f64]) -> Vec<f64> {
    (values.iter())
        .map(|v| {
            let below = values.iter().filter(|w| *w < v).count();
            let same = values.iter().filter(|w| *w == v).count();
            below as f64 + (same as f64 - 1.0) / 2.0
        })
        .collect()
}

/// How alike two lists order the same maps (Spearman).
pub fn alike(a: &[f64], b: &[f64]) -> f64 {
    let (a, b) = (ranks(a), ranks(b));
    let mean = (a.len() - 1) as f64 / 2.0;
    let sum = |a: &[f64], b: &[f64]| -> f64 {
        a.iter().zip(b).map(|(x, y)| (x - mean) * (y - mean)).sum()
    };
    sum(&a, &b) / (sum(&a, &a) * sum(&b, &b)).sqrt()
}

/// The eye's marks (lines `<picture> <mark>`, 0 the original's look, 10 far from it) beside the score
/// of `blind`'s key, and how alike the two orders are (Spearman).
fn eye(files: &[String]) {
    let reference = Reference::new(&load(&files[0]), &load(&files[1]));
    let key = load(&files[2]);
    let marks = std::fs::read_to_string(&files[3]).expect("the marks");
    let marks: Vec<f64> = (marks.lines())
        .map(|l| l.split(' ').nth(1).and_then(|v| v.parse().ok()))
        .map(|v| v.expect("a mark"))
        .collect();
    let scores: Vec<f64> = key.iter().map(|r| reference.score(r).raw).collect();
    println!("| picture | made | the eye | the score |\n|---|---|---:|---:|");
    for (k, ((r, mark), score)) in key.iter().zip(&marks).zip(&scores).enumerate() {
        println!("| {k:02} | {} | {mark} | {:.0} |", r.way, score.max(0.0));
    }
    println!("\nrank correlation {:.2}", alike(&marks, &scores));
    let of = |values: &[f64], original: bool| -> Vec<f64> {
        (key.iter().zip(values))
            .filter(|(r, _)| (r.way == "original") == original)
            .map(|(_, v)| *v)
            .collect()
    };
    for (name, values) in [("the eye", &marks), ("the score", &scores)] {
        println!(
            "{name} tells the originals: AUC {:.2}",
            auc(&of(values, true), &of(values, false))
        );
    }
}

/// The statistics' names and, by group, the originals' quantiles.
fn table(files: &[String]) {
    let reference = Reference::new(&load(&files[0]), &load(&files[1]));
    for (size, (_, name)) in SIZES.iter().enumerate() {
        for (levels, water) in [(0, 0), (0, 1), (0, 2), (1, 1)] {
            println!(
                "\n{}, {} level(s), {}:\n",
                name,
                levels + 1,
                WATERS[water].1
            );
            println!("| statistic | 10 % | median | 90 % |\n|---|---:|---:|---:|");
            print!("{}", reference.table([size, levels, water]));
        }
    }
}

fn main() -> ExitCode {
    let line: Vec<String> = std::env::args().skip(1).collect();
    let usage = || {
        eprintln!("usage: see the example's head");
        ExitCode::FAILURE
    };
    let Some((what, rest)) = line.split_first() else {
        return usage();
    };
    match what.as_str() {
        "report" if rest.len() > 3 => report(rest),
        "parts" if rest.len() == 3 => parts(rest),
        "eye" if rest.len() == 4 => eye(rest),
        "table" if rest.len() == 2 => table(rest),
        "seas" if rest.len() > 2 => seas(rest),
        "critic" if rest.len() > 3 => critic::critic(rest),
        "verdicts" if rest.len() > 2 => guise::verdicts(rest),
        "refused" if !rest.is_empty() => guise::refused(rest),
        "places" if rest.len() > 1 => guise::places(rest),
        "quantiles" if rest.len() == 5 => guise::quantiles(rest),
        "missed" if !rest.is_empty() => guise::missed(rest),
        _ => {
            let Some(args) = args(rest) else {
                return usage();
            };
            if what == "moved" {
                rules::moved(&args);
                return ExitCode::SUCCESS;
            }
            let rules = match Rules::new(&args.profile, &args.flips) {
                Ok(rules) => rules,
                Err(e) => {
                    eprintln!("{e}");
                    return ExitCode::FAILURE;
                }
            };
            match what.as_str() {
                "measure" => measure(&rules, &args),
                "scores" => scores(&rules, &args),
                "attempts" => attempts(&rules, &args),
                "files" => files(&rules, &args),
                "borders" => borders_early(&rules, &args),
                "cost" => cost(&rules, &args),
                "same" => same_from_file(&rules, &args),
                "pictures" => pictures(&rules, &args),
                "blind" => blind(&rules, &args),
                "patches" => patches_critic(&rules, &args),
                _ => return usage(),
            }
        }
    }
    ExitCode::SUCCESS
}
