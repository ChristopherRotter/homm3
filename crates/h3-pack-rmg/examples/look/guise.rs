//! The look's short form in integers, as `h3-rmg` holds it (E30 T4d): its table written from the
//! original's maps (`packs/sod/rmg-look.toml`) and its verdicts beside this lab's own in floats.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use h3_content::Ruleset;
use h3_rmg::scene::{LookKind, LookLevel, LookScene, LookThing};
use h3_rmg::{
    GeneratedMap, Generator, LOOK_BLOCKS, LOOK_STATISTICS, LOOK_VERSION, LabInput, LabProbe,
    LookColumn, LookMeasure, LookRow, LookScale, LookScales, LookScore, LookStatistic, LookTable,
    NoTrace, Objectives, Placement, Probe, Refusal, RmgRuleset, Settings, StepState, Trace,
    ZoneGenerator, generate,
};

use crate::canvas::Canvas;
use crate::cases::{Case, SIZES, WATERS};
use crate::damage::preset;
use crate::record::Record;
use crate::rules::{MOVERS, PROFILES, Rules};
use crate::score::Reference;
use crate::stats::Features;
use crate::witness::witness;
use crate::{auc, by_way, load};

/// The integer statistics' place among a level's.
const PREFIX: &str = "aside.look.";
/// The quantiles of a row.
const QUANTILES: [f64; 7] = [0.025, 0.1, 0.25, 0.5, 0.75, 0.9, 0.975];
/// A group's scale is at least this much of the statistic's deviation over all the originals.
const FLOOR: f64 = 0.3;
/// The least limit, in thousandths of a deviation.
const LEAST_LIMIT: f64 = 2_000.0;
/// The score that is refused.
const LIMIT: u32 = 1_000;

/// A canvas as `h3-rmg` measures it.
pub fn scene(map: &Canvas) -> LookScene {
    let level = |z: i32| {
        let cells = map.level(z);
        let (mut things, mut on) = (Vec::new(), Vec::new());
        for t in map.things.iter().filter(|t| t.z == z) {
            let cell = |d: &[i32; 2]| {
                let i = map.index(t.at[0] + d[0], t.at[1] + d[1], z)?;
                Some((i - cells.start) as u32)
            };
            let number = things.len() as u32;
            on.extend(
                (t.body.iter().chain(&t.entrance))
                    .filter_map(cell)
                    .map(|i| (i, number)),
            );
            things.push(LookThing {
                kind: LookKind::of(t.class),
                picture: t.template as u32,
                entrance: t.entrance.as_ref().and_then(cell),
            });
        }
        on.sort_unstable();
        LookLevel {
            land: map.land[cells.clone()].to_vec(),
            zone: map.zone[cells.clone()].to_vec(),
            road: map.road[cells].iter().map(|&r| r > 0).collect(),
            things,
            on,
        }
    };
    let size = SIZES.iter().find(|s| s.0.side() == map.side);
    LookScene {
        size: size.expect("a map's size").0,
        water: WATERS[map.water].0,
        levels: (0..map.levels).map(level).collect(),
    }
}

/// The integer statistics in which a map differs from its canvas.
pub fn apart(map: &GeneratedMap, canvas: &Canvas) -> Vec<&'static str> {
    let (whole, drawn) = (LookMeasure::new(map), LookMeasure::of(&scene(canvas)));
    let levels = whole.levels.iter().zip(&drawn.levels);
    let pairs = levels.flat_map(|(a, b)| LookStatistic::ALL.iter().zip(a.iter().zip(b)));
    (pairs.filter(|(_, (a, b))| a != b))
        .map(|(s, _)| s.name())
        .collect()
}

/// The integer statistics noted with a map's others.
pub fn note(map: &Canvas, out: &mut [Features]) {
    let measure = LookMeasure::of(&scene(map));
    for (values, f) in measure.levels.iter().zip(out) {
        for (statistic, value) in LookStatistic::ALL.iter().zip(values) {
            if let Some(v) = value {
                let name = format!("{PREFIX}{}", statistic.name());
                f.stats.insert(name, f64::from(*v));
            }
        }
    }
}

/// The integer measure of a map noted.
fn measure(r: &Record) -> LookMeasure {
    let values = |f: &Features| {
        LookStatistic::ALL.map(|s| {
            let value = f.stats.get(&format!("{PREFIX}{}", s.name()));
            value.map(|&v| v as u32)
        })
    };
    LookMeasure {
        size: SIZES[r.case.size].0,
        water: WATERS[r.case.water].0,
        levels: r.levels.iter().map(values).collect(),
    }
}

/// The value `q` of the way up `values`, the nearest one.
fn quantile<T: Copy>(sorted: &[T], q: f64) -> T {
    sorted[(q * (sorted.len() - 1) as f64).round() as usize]
}

/// What is ordinary of `values`: the median and the way from there to the 95th percentile.
fn ordinary(mut values: Vec<i64>) -> LookScale {
    values.sort_unstable();
    let median = quantile(&values, 0.5);
    LookScale {
        median: median as i32,
        way: (quantile(&values, 0.95) - median).max(1) as u32,
    }
}

type Columns = [[Option<LookColumn>; LOOK_STATISTICS]; 2];

/// The statistics' columns from the originals.
fn columns(maps: &[LookMeasure]) -> Columns {
    std::array::from_fn(|level| {
        let of: Vec<&LookMeasure> = maps.iter().filter(|m| m.levels.len() > level).collect();
        std::array::from_fn(|k| {
            let value = |m: &&LookMeasure| m.levels[level][k];
            let all: Vec<f64> = of.iter().filter_map(value).map(f64::from).collect();
            if all.is_empty() {
                return None;
            }
            let mean = all.iter().sum::<f64>() / all.len() as f64;
            let square = all.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / all.len() as f64;
            let groups = [12, 4][level];
            let row = |g: usize| {
                let of: Vec<Option<u32>> = (of.iter())
                    .filter(|m| {
                        let water = WATERS.iter().position(|w| w.0 == m.water);
                        let size = m.size as usize;
                        [size * 3 + water.expect("drawn"), size][level] == g
                    })
                    .map(value)
                    .collect();
                let mut has: Vec<u32> = of.iter().flatten().copied().collect();
                has.sort_unstable();
                (2 * has.len() > of.len()).then(|| LookRow {
                    quantiles: QUANTILES.map(|q| quantile(&has, q)),
                    always: 100 * has.len() >= 99 * of.len(),
                })
            };
            Some(LookColumn {
                floor: (FLOOR * square.sqrt()).round().max(1.0) as u32,
                limit: 1_000,
                rows: (0..groups).map(row).collect(),
            })
        })
    })
}

const PLAIN: LookScales = LookScales {
    blocks: [[LookScale::PLAIN; LOOK_BLOCKS]; 2],
    parts: [LookScale::PLAIN; 2],
    sizes: [LookScale::PLAIN; 4],
};

/// The table: the rows and limits from `maps`, the scales from the originals `others`.
fn learn(maps: &[LookMeasure], others: &[LookMeasure]) -> (Columns, [LookScales; 2]) {
    let mut columns = columns(maps);
    let mut scales = [PLAIN; 2];
    let table = |columns: &Columns, scales: [LookScales; 2]| {
        LookTable::new(LOOK_VERSION, columns.clone(), scales).expect("a table")
    };
    let plain = table(&columns, scales);
    for (level, columns) in columns.iter_mut().enumerate() {
        let places: Vec<_> = (maps.iter())
            .filter(|m| m.levels.len() > level)
            .map(|m| plain.places(m, level))
            .collect();
        for (k, column) in columns.iter_mut().enumerate() {
            let place =
                |p: &[h3_rmg::LookPlace; LOOK_STATISTICS]| p[k].place.map(i32::unsigned_abs);
            let mut far: Vec<u32> = places.iter().filter_map(place).collect();
            far.sort_unstable();
            if let Some(column) = column {
                column.limit = f64::from(quantile(&far, 0.99)).max(LEAST_LIMIT) as u32;
            }
        }
    }
    for (two, scale) in scales.iter_mut().enumerate() {
        let of = || others.iter().filter(move |m| m.levels.len() == two + 1);
        let far: Vec<_> = of().map(|m| table(&columns, [PLAIN; 2]).far(m)).collect();
        for level in 0..=two {
            for block in 0..LOOK_BLOCKS {
                let of: Vec<i64> = far.iter().filter_map(|f| f[level][block]).collect();
                if !of.is_empty() {
                    scale.blocks[level][block] = ordinary(of);
                }
            }
        }
        let blocks = table(&columns, [*scale; 2]);
        let parts: Vec<_> = of().map(|m| blocks.parts(m)).collect();
        for (part, scale) in scale.parts.iter_mut().enumerate() {
            *scale = ordinary(parts.iter().map(|p| p[part]).collect());
        }
        let both = table(&columns, [*scale; 2]);
        for (size, scale) in scale.sizes.iter_mut().enumerate() {
            let of = of().filter(|m| m.size as usize == size);
            *scale = ordinary(of.map(|m| both.farther(m)).collect());
        }
    }
    (columns, scales)
}

fn list(items: impl IntoIterator<Item = String>) -> String {
    format!("[{}]", items.into_iter().collect::<Vec<_>>().join(", "))
}

const HEAD: &str = "\
# The look of the original generator's maps (E30 T4d, RMG-AIM-047; format:
# crates/h3-pack-rmg/src/look.rs), a table for each profile whose rules make them look otherwise.
# Written by the example `look`, `quantiles`, from its maps, never by hand (the command:
# docs/epics/E30-log-guise.md). A change of a statistic in crates/h3-rmg/src/look/ or of a flag the
# rules name needs it written again.
";

/// A table as text: the maps' `rules`, the flags that move the look with `value`.
fn written(value: bool, columns: &Columns, scales: &[LookScales; 2], witness: u64) -> String {
    let rules = MOVERS
        .iter()
        .map(|f| format!("\"quirk.rmg.{f}\" = {value}"));
    let rules = rules.collect::<Vec<_>>().join(", ");
    let mut out = format!(
        "\n[[table]]\nrules = {{ {rules} }}\nversion = {LOOK_VERSION}\nwitness = \"{witness:016x}\"\n"
    );
    for (name, scales) in ["one_level", "two_levels"].iter().zip(scales) {
        let pair = |s: &LookScale| format!("[{}, {}]", s.median, s.way);
        let _ = writeln!(out, "\n[table.{name}]");
        let blocks = |level: usize| list(scales.blocks[level].iter().map(pair));
        let _ = writeln!(out, "surface = {}", blocks(0));
        if *name == "two_levels" {
            let _ = writeln!(out, "underground = {}", blocks(1));
        }
        let _ = writeln!(out, "parts = {}", list(scales.parts.iter().map(pair)));
        let _ = writeln!(out, "sizes = {}", list(scales.sizes.iter().map(pair)));
    }
    for (columns, level) in columns.iter().zip(["surface", "underground"]) {
        for (statistic, column) in LookStatistic::ALL.iter().zip(columns) {
            let Some(c) = column else { continue };
            let rarely = c.rows.iter().enumerate();
            let rarely = rarely.filter(|(_, r)| r.is_some_and(|r| !r.always));
            let _ = write!(
                out,
                "\n[[table.statistic]]\nname = \"{}\"\nlevel = \"{level}\"\nfloor = {}\nlimit = {}\n\
                 rarely = {}\nquantiles = [\n",
                statistic.name(),
                c.floor,
                c.limit,
                list(rarely.map(|(k, _)| k.to_string()))
            );
            for row in &c.rows {
                let row = row.iter().flat_map(|r| r.quantiles);
                let _ = writeln!(out, "    {},", list(row.map(|q| q.to_string())));
            }
            out += "]\n";
        }
    }
    out
}

/// Writes the tables to OUT: per profile, in [`PROFILES`]' order, of the originals of a REFERENCE and
/// a SCALE.
pub fn quantiles(files: &[String]) {
    let (out, maps) = files.split_last().expect("OUT");
    let of = |path: &str| -> Vec<LookMeasure> { load(path).iter().map(measure).collect() };
    let mut text = HEAD.to_owned();
    for ((profile, value), maps) in PROFILES.iter().zip(maps.chunks(2)) {
        let (columns, scales) = learn(&of(&maps[0]), &of(&maps[1]));
        let rules = Rules::new(profile, &[]).expect("the packs");
        let witness = witness(&rules.core, &rules.part);
        text += &written(*value, &columns, &scales, witness);
    }
    std::fs::write(out, text).expect("written");
    println!("{out}");
}

/// The table the maps of `args` are judged by, that of `--profile NAME` or else `faithful`'s, and the
/// other arguments.
fn judged(args: &[String]) -> (LookTable, &[String]) {
    let (profile, rest) = match args {
        [flag, profile, rest @ ..] if flag == "--profile" => (profile.as_str(), rest),
        _ => (PROFILES[0].0, args),
    };
    let rules = Rules::new(profile, &[]).expect("the packs");
    (rules.part.look().expect("a table").clone(), rest)
}

/// The pack's table's verdicts on the maps of files of `measure`, beside the lab's short form in
/// floats, learnt from REFERENCE and SCALE; and which statistics refuse them.
pub fn verdicts(args: &[String]) {
    let (table, files) = judged(args);
    let [reference, scale, test, maps @ ..] = files else {
        panic!("REFERENCE SCALE TEST MAPS...")
    };
    let floats = Reference::new(&load(reference), &load(scale));
    let of = |maps: &[Record]| -> Vec<[f64; 2]> {
        (maps.iter())
            .map(|r| {
                [
                    f64::from(table.score(&measure(r)).score),
                    floats.score(r).short,
                ]
            })
            .collect()
    };
    let base = of(&load(test));
    let column = |of: &[[f64; 2]], k: usize| of.iter().map(|v| v[k]).collect::<Vec<_>>();
    println!(
        "| maps made | maps | off | in floats | off in one alone | rank correlation | AUC | in floats |"
    );
    println!("|---|{}", "---:|".repeat(7));
    for file in [test].into_iter().chain(maps) {
        for (way, maps) in by_way(load(file)) {
            let scores = of(&maps);
            let off = |v: f64| v > f64::from(LIMIT);
            let share = |k: usize| {
                let n = scores.iter().filter(|v| off(v[k])).count();
                format!("{n} ({:.1} %)", 100.0 * n as f64 / maps.len() as f64)
            };
            let differ = scores.iter().filter(|v| off(v[0]) != off(v[1])).count();
            let rank = crate::alike(&column(&scores, 0), &column(&scores, 1));
            println!(
                "| {way} | {} | {} | {} | {differ} | {rank:.2} | {:.3} | {:.3} |",
                maps.len(),
                share(0),
                share(1),
                auc(&column(&base, 0), &column(&scores, 0)),
                auc(&column(&base, 1), &column(&scores, 1)),
            );
        }
    }
}

/// The pack's table on measured maps by way, water and size: how many are off, and by which
/// statistics.
pub fn refused(args: &[String]) {
    let (table, files) = judged(args);
    for (way, maps) in files.iter().flat_map(|f| by_way(load(f))) {
        println!(
            "\n{way}, off / all:\n\n| water | S | M | L | XL | all |\n|---|---:|---:|---:|---:|---:|"
        );
        let scores: Vec<_> = maps.iter().map(|r| table.score(&measure(r))).collect();
        let count = |water: Option<usize>, size: Option<usize>| {
            let of = maps.iter().zip(&scores).filter(|(r, _)| {
                water.is_none_or(|w| w == r.case.water) && size.is_none_or(|s| s == r.case.size)
            });
            let (all, off) = of.fold((0, 0), |(all, off), (_, s)| {
                (all + 1, off + u32::from(s.score > LIMIT))
            });
            format!("{off} / {all}")
        };
        for (water, name) in [
            (Some(0), "none"),
            (Some(1), "normal"),
            (Some(2), "islands"),
            (None, "all"),
        ] {
            let cells: Vec<String> = (0..4)
                .map(Some)
                .chain([None])
                .map(|size| count(water, size))
                .collect();
            println!("| {name} | {} |", cells.join(" | "));
        }
        // Of the maps refused, each statistic among the three farthest out.
        let mut why: BTreeMap<(usize, LookStatistic), Vec<Option<i32>>> = BTreeMap::new();
        for score in scores.iter().filter(|s| s.score > LIMIT) {
            for p in score.farthest.iter().flatten() {
                why.entry((p.level, p.statistic)).or_default().push(p.place);
            }
        }
        let mut why: Vec<_> = why.into_iter().collect();
        why.sort_by_key(|(k, of)| (std::cmp::Reverse(of.len()), *k));
        println!("\n| among the three farthest | maps refused | place, median |\n|---|---:|---:|");
        for ((level, statistic), mut of) in why {
            of.sort_unstable();
            println!(
                "| {}{} | {} | {} |",
                ["", "underground "][level],
                statistic.name(),
                of.len(),
                match of[of.len() / 2] {
                    Some(p) => format!("{:+.1}", f64::from(p) / 1_000.0),
                    None => "missing".to_owned(),
                }
            );
        }
    }
}

/// The places of the statistic `name` on the measured maps by level, water and size: the median in
/// deviations, and how many of how many maps lie beyond its limit.
pub fn places(args: &[String]) {
    let (table, args) = judged(args);
    let (name, files) = args.split_first().expect("a statistic's name");
    let all = LookStatistic::ALL.iter();
    let k = (all.map(|s| s.name()).position(|n| n == name)).expect("a statistic's name");
    for (way, maps) in files.iter().flat_map(|f| by_way(load(f))) {
        println!("\n{way}, {name}:\n\n| | S | M | L | XL |\n|---|---:|---:|---:|---:|");
        let rows = [
            ("dry", 0, Some(0)),
            ("a sea", 0, Some(1)),
            ("islands", 0, Some(2)),
            ("surface", 0, None),
            ("underground", 1, None),
        ];
        for (row, level, water) in rows {
            let cells = [0, 1, 2, 3].map(|size| {
                let of = |r: &&Record| {
                    let water = water.is_none_or(|w| w == r.case.water);
                    r.case.size == size && water && r.levels.len() > level
                };
                let places = maps.iter().filter(of);
                let places = places.map(|r| table.places(&measure(r), level)[k]);
                let mut of: Vec<_> = places.filter_map(|p| Some((p.place?, p.far))).collect();
                of.sort_unstable();
                let Some(&(median, _)) = of.get(of.len() / 2) else {
                    return "-".to_owned();
                };
                let beyond = of.iter().filter(|p| p.1 > LIMIT).count();
                let median = f64::from(median) / 1_000.0;
                format!("{median:+.2}, {beyond} / {}", of.len())
            });
            println!("| {row} | {} |", cells.join(" | "));
        }
    }
}

/// Why an attempt at `case`'s custom map was not taken, in one word a reason, and how it looks where
/// that is known.
fn verdict(refusals: &[Refusal], mut look: Option<LookScore>) -> String {
    let mut why = Vec::new();
    for refusal in refusals {
        why.push(match refusal {
            Refusal::Look { look: score, .. } => {
                look = Some(*score);
                "look"
            }
            Refusal::NoStart { .. } => "start",
            Refusal::Unfair { .. } => "unfair",
            Refusal::Failed(_) => "failed",
        });
    }
    if why.is_empty() {
        why.push("taken");
    }
    let look = look.map_or("-".to_owned(), |l| l.score.to_string());
    format!("{}:{look}", why.join("+"))
}

/// Whose map [`scored`] judges.
#[derive(Clone, Copy)]
pub enum Maker {
    Original,
    /// The original's generator on the default preset's layout, its borders not repaired.
    Layout,
    /// The default preset's first attempt, with this target for the islands' sea if one is given.
    Custom(Option<u16>),
}

impl Maker {
    /// `original`, `layout`, `custom` or `custom:4000`.
    pub fn parse(text: &str) -> Option<Self> {
        match text.split_once(':') {
            None if text == "original" => Some(Self::Original),
            None if text == "layout" => Some(Self::Layout),
            None if text == "custom" => Some(Self::Custom(None)),
            Some(("custom", sea)) => Some(Self::Custom(Some(sea.parse().ok()?))),
            _ => None,
        }
    }
}

/// The trace that takes a run's layout, or lays the zones out by one.
#[derive(Default)]
struct Layouts {
    found: Vec<([i32; 3], i32)>,
    given: Vec<([i32; 3], i32)>,
}

impl Trace for Layouts {
    fn draw(&mut self, _site: u32, _value: u32) {}
    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}

    fn try_begins(&mut self, _number: u8, layout: &[Placement], _probe: &mut dyn Probe) {
        self.found = layout.iter().map(|p| (p.position, p.size)).collect();
    }

    fn lay_out(
        &mut self,
        _input: LabInput<'_>,
        zones: &mut [ZoneGenerator],
        _probe: &mut LabProbe<'_>,
    ) {
        for (g, &(position, size)) in zones.iter_mut().zip(&self.given) {
            (g.position, g.size) = (position, size);
        }
    }

    fn stop_after(&self) -> Option<u8> {
        self.given.is_empty().then_some(6)
    }
}

/// The map `maker` makes of `case`: its template, settings and seed, its score by the pack's table and its
/// statistics, a level a word, one it lacks as `-`.
pub fn scored(rules: &Rules, case: &Case, maker: (&str, Maker)) -> Option<String> {
    let settings = case.settings();
    let mut objectives = Objectives {
        attempts: 1,
        look: None,
        ..preset(&rules.core, &settings)
    };
    if let Maker::Custom(Some(sea)) = maker.1 {
        (objectives.sea_least[1], objectives.sea[1]) = (sea, sea);
    }
    let custom = Settings {
        generator: Generator::Objective(objectives),
        ..settings
    };
    let run = |settings: &Settings, trace: &mut Layouts| {
        generate(&rules.core, &rules.part, settings, case.seed, trace)
    };
    let plain = |settings| generate(&rules.core, &rules.part, settings, case.seed, &mut NoTrace);
    let map = match maker.1 {
        Maker::Original => plain(&settings),
        Maker::Custom(_) => plain(&custom),
        Maker::Layout => {
            let mut layouts = Layouts::default();
            let _ = run(&custom, &mut layouts);
            layouts.given = std::mem::take(&mut layouts.found);
            run(&settings, &mut layouts)
        }
    };
    let map = map.ok()?;
    let look = LookMeasure::new(&map);
    let score = rules.part.look().expect("a table").score(&look).score;
    let level = |of: &[Option<u32>; LOOK_STATISTICS]| {
        let of = of.map(|v| v.map_or_else(|| "-".to_owned(), |v| v.to_string()));
        of.join(",")
    };
    let levels: Vec<String> = look.levels.iter().map(level).collect();
    Some(format!(
        "{} {} {} {} {} {} {} {score} {}\n",
        maker.0,
        rules.part.templates()[case.template].name.replace(' ', "_"),
        SIZES[case.size].1,
        1 + u8::from(settings.two_levels),
        WATERS[case.water].1,
        settings.players + settings.computers,
        case.seed,
        levels.join(" ")
    ))
}

/// The attempts at `case`'s map by the default preset, each a word of [`verdict`]'s.
pub fn attempts(core: &Ruleset, part: &RmgRuleset, case: &Case) -> String {
    let mut settings = case.settings();
    settings.generator = Generator::Objective(preset(core, &settings));
    let words: Vec<String> = match generate(core, part, &settings, case.seed, &mut NoTrace) {
        Ok(map) => {
            let kept = map.finished.expect("an objective map's");
            let mut all: Vec<(u8, String)> = (kept.thrown.iter())
                .map(|t| (t.number, verdict(&t.refusals, None)))
                .collect();
            all.push((kept.attempt, verdict(&kept.refusals, kept.look)));
            all.sort();
            all.into_iter().map(|(_, word)| word).collect()
        }
        Err(e) => vec![format!("none:{}", e.to_string().replace(' ', "_"))],
    };
    let players = settings.players + settings.computers;
    format!(
        "{} {} {} {} {players} {} {}\n",
        case.template,
        SIZES[case.size].1,
        WATERS[case.water].1,
        1 + u8::from(settings.two_levels),
        case.seed,
        words.join(" ")
    )
}

/// What [`attempts`] wrote: of the maps of each water and size, those no attempt gave by the limits
/// after one to four of them, and the attempts made in the mean.
pub fn missed(files: &[String]) {
    let lines: Vec<String> = (files.iter())
        .flat_map(|f| {
            let text = std::fs::read_to_string(f).expect("read");
            text.lines().map(str::to_owned).collect::<Vec<_>>()
        })
        .collect();
    let maps: Vec<Vec<&str>> = lines.iter().map(|l| l.split(' ').collect()).collect();
    println!(
        "| maps | of them | no start | unfair | look | failed | after 1 | after 2 | after 3 | after 4 | attempts, mean |"
    );
    println!("|---|{}", "---:|".repeat(10));
    let row = |name: &str, of: &dyn Fn(&[&str]) -> bool| {
        let of: Vec<&[&str]> = maps.iter().map(|m| &m[..]).filter(|m| of(m)).collect();
        if of.is_empty() {
            return;
        }
        let share = |n: usize| format!("{n} ({:.1} %)", 100.0 * n as f64 / of.len() as f64);
        // The attempts' words begin after the six of the case.
        let first = |what: &str| share(of.iter().filter(|m| m[6].contains(what)).count());
        let after = |n: usize| {
            let taken = |m: &&&[&str]| !m[6..].iter().take(n).any(|w| w.starts_with("taken"));
            share(of.iter().filter(taken).count())
        };
        let made: usize = of.iter().map(|m| m.len() - 6).sum();
        println!(
            "| {name} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {:.3} |",
            of.len(),
            first("start"),
            first("unfair"),
            first("look"),
            first("failed"),
            after(1),
            after(2),
            after(3),
            after(4),
            made as f64 / of.len() as f64
        );
    };
    for size in SIZES {
        row(size.1, &|m| m[1] == size.1);
    }
    for water in WATERS {
        row(water.1, &|m| m[2] == water.1);
    }
    for players in 2..=8 {
        row(&format!("{players} players"), &|m| {
            m[4] == players.to_string()
        });
    }
    row("all", &|_| true);
}
