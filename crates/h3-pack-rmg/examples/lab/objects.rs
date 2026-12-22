//! Increment 6's research (`--objects WHAT`): the objects placed again and again on one layout, the
//! steps from the towns on made by [`h3_rmg::LabMap`] from draws of their own, each map judged by the
//! balance and, with `--judge`, the look.
//!
//! `--objects steps:32`: how far the balance moves when everything after a step is drawn again, up to 32
//! times a case, everything before it held; which measures move. The rows of `obstacles`' table are
//! the same draws.
//!
//! `--objects same`: whether a map made so from the run's own state is the run's.
//!
//! `--objects "original;own;swaps;tries=8,treasures=4,guards"`: maps made in several ways side by side, a
//! way each between semicolons ([`h3_rmg::LabAims`]): `original` the original's own map, `own` the
//! variant's layout with the original's objects, `search=3:8/9:8/counts:16` the staged search
//! ([`h3_rmg::LabSearch`]), a stage `moves:300` in it the moves on the obstacles ([`gaps`]), with `gate`
//! or `look=5` the look in its cost, `tight` the passages' guards held ([`obstacles::tight`]), `even`
//! the template's start zones made even first. With each what it holds of the template's promises,
//! less `own`'s. A way that goes on from another one's stages starts from its map.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use h3_content::Ruleset;
use h3_rmg::{
    BalanceMeasure, BalanceObjective, Fairness, GenerateError, GeneratedMap, LabAims, LabCell,
    LabHeld, LabHooks, LabInput, LabMap, LabPainted, LabPartition, LabSearch, LabSite, LabStage,
    NEVER, ObstacleFill, PlanMark, RmgRuleset, StepState, Trace, TravelFrame, Travels,
    ZoneGenerator, generate,
};

use crate::borders::Style;
use crate::canvas::Canvas;
use crate::cases::{Case, mix, shared_out};
use crate::gaps;
use crate::judge::{self, Judge, Judged};
use crate::model::Rng;
use crate::obstacles::{self, Ground};
use crate::picture::{self, Picture};
use crate::score::ORDINARY;
use crate::{Lab, Laid, ORIGINAL_MS, PAIRS_PER_MS, Variant, name};

const AIMS: usize = BalanceObjective::ALL.len();

/// What is asked for.
pub enum Plan {
    /// The steps' share in the balance, by so many draws a case.
    Steps(u64),
    /// How well the plan after steps 9 and 10 foretells the finished map, by so many draws a case.
    Foretold(u64),
    /// Whether the maps made step by step are the runs' own.
    Same,
    /// Maps made in several ways.
    Ways(Vec<(String, Way)>),
}

/// The ways `way` stands for: `own,salt=1..8` for eight.
fn many(way: &str) -> Vec<String> {
    let several = way.rsplit_once('=').and_then(|(head, range)| {
        let (from, to) = range.split_once("..")?;
        let range = from.parse::<u32>().ok()?..=to.parse().ok()?;
        Some(range.map(|n| format!("{head}={n}")).collect())
    });
    several.unwrap_or_else(|| vec![way.to_owned()])
}

/// How a map is made.
#[derive(Clone, Copy)]
pub enum Way {
    /// The original's own.
    Original,
    /// On the variant's layout, its objects placed so; from another state of the stream than the
    /// run's where a number is given.
    Aimed(LabAims, u32),
    /// The same searched on in stages, the look a part of the cost.
    Searched(Search),
    /// The first, the last after the template's start zones are made even
    /// ([`h3_rmg::LabMap::evened`]).
    Evened(LabAims),
    EvenedSearched(Search),
}

/// A search on a layout ([`h3_rmg::LabSearch`]).
#[derive(Clone, Copy)]
pub struct Search {
    aims: LabAims,
    stages: [Option<(LabStage, u32)>; 6],
    look: Look,
    /// Whether the balance it lowers is the mean by three paces of the armies' growth ([`PACES`]).
    robust: bool,
    /// Whether the passages' guards are held ([`obstacles::tight`]).
    tight: bool,
}

/// How the look counts in a search's cost.
#[derive(Clone, Copy, PartialEq)]
pub enum Look {
    /// Not at all.
    Free,
    /// A map within the gate before one past it, then the balance.
    Gate,
    /// So many points of balance for each 1 000 of the score above 0.
    Term(f64),
}

/// A balance point in a search's cost.
const POINT: f64 = 1_000.0;

impl Look {
    /// What a score costs.
    fn cost(self, look: impl FnOnce() -> f64) -> u64 {
        let points = match self {
            Self::Free => 0.0,
            Self::Gate => {
                let past = (look() - ORDINARY).max(0.0);
                if past > 0.0 { 1_000.0 + past } else { 0.0 }
            }
            Self::Term(weight) => weight * look().max(0.0) / 1_000.0,
        };
        (points * POINT) as u64
    }
}

/// The stages `3:8/9:8/counts:16/swaps:8` stands for: the step they start after, their tries.
fn stages(of: &str) -> Option<[Option<(LabStage, u32)>; 6]> {
    let mut out = [None; 6];
    for (stage, part) in out.iter_mut().zip(of.split('/')) {
        let (what, tries) = part.split_once(':')?;
        let what = match what {
            "counts" => LabStage::Counts(6),
            "few" => LabStage::Counts(24),
            "one" => LabStage::Counts(100),
            "swaps" => LabStage::Swap,
            "moves" => LabStage::Moves,
            step => LabStage::After(step.parse().ok()?),
        };
        *stage = Some((what, tries.parse().ok()?));
    }
    Some(out)
}

impl Way {
    fn new(name: &str) -> Option<Self> {
        if name == "original" {
            return Some(Self::Original);
        }
        let (mut aims, mut salt) = (LabAims::default(), 0);
        let (mut search, mut look, mut robust) = (None, Look::Free, false);
        let (mut even, mut tight) = (false, false);
        for part in name.split(',') {
            let (what, n) = part.split_once('=').unwrap_or((part, "1"));
            match what {
                "search" => {
                    search = Some(stages(n)?);
                    continue;
                }
                "gate" => look = Look::Gate,
                "look" => look = Look::Term(n.parse().ok()?),
                _ => {}
            }
            let n: u32 = n.parse().ok()?;
            match what {
                "own" | "gate" | "look" => {}
                "robust" => robust = true,
                "even" => even = true,
                "tight" => tight = true,
                "tries" => aims.tries = n,
                "mines" => aims.mines = n,
                "treasures" => aims.treasures = n,
                "reach" => aims.reach = n,
                "swaps" => aims.swaps = n > 0,
                "guards" => aims.guards = n > 0,
                "salt" => salt = n,
                _ => return None,
            }
        }
        let search = search.map(|stages| Search {
            aims,
            stages,
            look,
            robust,
            tight,
        });
        Some(match (search, even) {
            (Some(search), false) => Self::Searched(search),
            (Some(search), true) => Self::EvenedSearched(search),
            (None, false) => Self::Aimed(aims, salt),
            (None, true) => Self::Evened(aims),
        })
    }
}

impl Plan {
    pub fn new(what: &str) -> Option<Self> {
        if what.contains(';') {
            let each = what.split(';').flat_map(many);
            let ways = each.map(|w| Way::new(&w).map(|way| (w, way)));
            return ways.collect::<Option<_>>().map(Self::Ways);
        }
        let (what, n) = what.split_once(':').unwrap_or((what, "32"));
        match what {
            "steps" => Some(Self::Steps(n.parse().ok()?)),
            "same" => Some(Self::Same),
            "foretold" => Some(Self::Foretold(n.parse().ok()?)),
            _ => None,
        }
    }
}

/// A trace that lays the zones out as the lab's and hands on the map at step 3's end.
struct Handing<'a, F> {
    lab: Lab<'a>,
    then: F,
}

impl<F: FnMut(&LabPainted<'_>)> Trace for Handing<'_, F> {
    fn draw(&mut self, _site: u32, _value: u32) {}
    fn step_end(&mut self, _step: u8, _state: StepState<'_>) {}
    fn lay_out(&mut self, input: LabInput<'_>, zones: &mut [ZoneGenerator]) {
        self.lab.lay_out(input, zones);
    }
    fn redraws(&self) -> bool {
        self.lab.redraws()
    }
    fn sites(&mut self, input: LabPartition<'_>, sites: &[LabSite]) -> Vec<i64> {
        self.lab.sites(input, sites)
    }
    fn bend(&mut self, zones: (usize, Option<usize>), ends: [[i32; 2]; 2]) -> i32 {
        self.lab.bend(zones, ends)
    }
    fn redraw(&mut self, input: LabPartition<'_>, cells: &mut [LabCell]) {
        self.lab.redraw(input, cells);
    }
    fn painted(&mut self, map: &LabPainted<'_>) {
        (self.then)(map);
    }
    fn stop_after(&self) -> Option<u8> {
        Some(3)
    }
}

/// `then` on the case's map at step 3's end, laid out by the variant.
pub fn painted<R>(
    core: &Ruleset,
    part: &RmgRuleset,
    case: &Case,
    variant: (Variant, Style),
    plan: crate::Plan,
    mut then: impl FnMut(&LabPainted<'_>) -> R,
) -> Result<R, String> {
    let laid = Laid::default();
    let work = plan.work * ORIGINAL_MS[case.size][case.levels] * PAIRS_PER_MS;
    let out = RefCell::new(None);
    let mut trace = Handing {
        lab: Lab::new(case, variant, plan, (0, work as u64), Some(3), None, &laid),
        then: |map: &LabPainted<'_>| *out.borrow_mut() = Some(then(map)),
    };
    let end = generate(core, part, &case.settings(), case.seed, &mut trace);
    drop(trace);
    match end {
        Err(GenerateError::Stopped { .. }) => out.into_inner().ok_or("no map".to_owned()),
        Err(e) => Err(e.to_string()),
        Ok(_) => Err("not stopped".to_owned()),
    }
}

/// The seed of a case's draw `k` after `step`; the same in `obstacles`' table.
pub fn seed(case: &Case, step: u8, k: u64) -> u32 {
    (mix(u64::from(case.seed) ^ u64::from(step) << 40 ^ k << 48) & 0x7FFF_FFFF) as u32
}

/// A map's balance: the total and the objectives, in per cent.
#[derive(Clone, Copy, Debug)]
pub struct Balance {
    pub total: f64,
    pub aims: [f64; AIMS],
}

impl Balance {
    pub fn of(map: &GeneratedMap) -> Self {
        Self::by(map, &Fairness::default())
    }

    fn by(map: &GeneratedMap, fairness: &Fairness) -> Self {
        let measure = BalanceMeasure::new(map, fairness);
        Self {
            total: f64::from(measure.total(&fairness.weights)) / 100.0,
            aims: measure.scores.map(|s| f64::from(s) / 100.0),
        }
    }
}

/// The draws of one row: what is drawn again, and the step whose end it starts from (100: the
/// guards' counts on the finished map).
const ROWS: [(&str, u8); 7] = [
    ("everything after the terrain", 3),
    ("the towns held", 5),
    ("and the connections", 7),
    ("and the mines", 9),
    ("and the treasure", 10),
    ("and the obstacles", 13),
    ("the guards' counts alone", GUARDS),
];
const GUARDS: u8 = 100;

/// A case's row: its draws' maps.
type Row = Vec<Balance>;

fn steps(map: &LabPainted<'_>, case: &Case, draws: u64) -> Result<(Balance, Vec<Row>), String> {
    let mut at: BTreeMap<u8, LabMap<'_>> = BTreeMap::new();
    let mut run = map.map();
    at.insert(3, run.clone());
    for step in [5, 7, 9, 10, 13, 15] {
        run.to(step).map_err(|e| e.to_string())?;
        at.insert(step, run.clone());
    }
    let one = Balance::of(run.map());
    let row = |&(_, from): &(&str, u8)| -> Row {
        (0..draws)
            .filter_map(|k| {
                let seed = seed(case, from, k);
                let mut again = at[&from.min(15)].clone();
                if from == GUARDS {
                    again.redraw_guards(seed);
                } else {
                    again.reseed(seed);
                    again.to(15).ok()?;
                }
                Some(Balance::of(again.map()))
            })
            .collect()
    };
    Ok((one, ROWS.iter().map(row).collect()))
}

fn mean(of: impl Iterator<Item = f64> + Clone) -> f64 {
    of.clone().sum::<f64>() / of.count().max(1) as f64
}

fn aims(of: [f64; AIMS]) -> String {
    of.map(|v| format!("{v:.0}")).join(" | ")
}

fn print_steps(all: &[(usize, Case, Balance, Vec<Row>)], draws: u64) {
    let names = BalanceObjective::ALL
        .map(BalanceObjective::name)
        .join(" | ");
    let head = |what: &str| {
        println!(
            "\n| {what} | total | {names} |\n|---|{}",
            "---:|".repeat(1 + AIMS)
        );
    };
    println!("\n{} cases, {draws} draws each", all.len());
    let least = |row: &Row, n: usize| -> Balance {
        let first = row.iter().take(n);
        *first
            .min_by(|a, b| a.total.total_cmp(&b.total))
            .expect("a map")
    };
    let line = |name: &str, of: &[Balance]| {
        let part: [f64; AIMS] = std::array::from_fn(|k| mean(of.iter().map(|b| b.aims[k])));
        let total = mean(of.iter().map(|b| b.total));
        println!("| {name} | {total:.1} | {} |", aims(part));
    };
    head("the run's own map");
    line("one map", &all.iter().map(|a| a.2).collect::<Vec<_>>());
    for n in [8, 32] {
        head(&format!("the best of {n}, drawn again:"));
        for (r, (name, _)) in ROWS.iter().enumerate() {
            let of = all.iter().map(|a| least(&a.3[r], n));
            line(name, &of.collect::<Vec<_>>());
        }
    }
    head("the deviation within a case, drawn again:");
    for (r, (name, _)) in ROWS.iter().enumerate() {
        let sd = |value: &dyn Fn(&Balance) -> f64| {
            let of = all.iter().map(|a| {
                let m = mean(a.3[r].iter().map(value));
                mean(a.3[r].iter().map(|b| (value(b) - m).powi(2)))
            });
            mean(of).sqrt()
        };
        let part: [f64; AIMS] = std::array::from_fn(|k| sd(&|b| b.aims[k]));
        println!("| {name} | {:.1} | {} |", sd(&|b| b.total), aims(part));
    }
}

/// The balance total where armies grow otherwise than [`Fairness::default`] has them, by these per
/// cent: whether a map is fair or only fits the measure's thresholds.
const ARMIES: [u32; 4] = [70, 85, 120, 140];

/// The paces a robust search lowers the mean of; none of them in [`ARMIES`].
const PACES: [u32; 3] = [60, 100, 160];

/// The mean total by armies that beat so many per cent of what [`Fairness::default`]'s do.
fn by_armies(map: &GeneratedMap, armies: &[u32]) -> f64 {
    let by = |&percent: &u32| {
        let mut fairness = Fairness::default();
        for beats in &mut fairness.pace.beats {
            *beats = *beats * percent / 100;
        }
        Balance::by(map, &fairness).total
    };
    mean(armies.iter().map(by))
}

/// A map made: its balance, its look, what it holds.
struct Made {
    judged: Option<Judged>,
    balance: Balance,
    /// The balance by other armies.
    otherwise: f64,
    held: LabHeld,
}

/// The value of a zone's piles per hundred land cells, over the map.
fn density(held: &LabHeld) -> f64 {
    let value: i64 = held.value.iter().sum();
    let land: u32 = held.land.iter().sum();
    value as f64 / f64::from(land.max(1)) * 100.0
}

/// What a search asks the lab: the balance, the look, the moves on the obstacles.
struct Asked<'a> {
    case: &'a Case,
    judge: Option<&'a Judge>,
    search: Search,
}

impl LabHooks for Asked<'_> {
    fn cost(&mut self, map: &GeneratedMap) -> u64 {
        let total = if self.search.robust {
            by_armies(map, &PACES)
        } else {
            Balance::of(map).total
        };
        (total * POINT) as u64
    }

    fn look(&mut self, map: &GeneratedMap) -> u64 {
        let look = || self.judge.map_or(0.0, |j| j.judge(self.case, map).look);
        self.search.look.cost(look)
    }

    fn mend(&mut self, plan: &mut LabMap<'_>, map: &GeneratedMap) -> Vec<(usize, PlanMark)> {
        if !self.search.tight {
            return Vec::new();
        }
        let ground = Ground::new(&plan.state());
        let first = plan.map().objects.placed().len();
        let marks = ground.marks(&plan.obstacle_plan(), &[], first);
        let [closed, freed] = obstacles::tight(map, &marks);
        let closed = closed.into_iter().map(|i| (i, PlanMark::Obstacle));
        closed
            .chain(freed.into_iter().map(|i| (i, PlanMark::Kept)))
            .collect()
    }

    fn moves(
        &mut self,
        (plan, mended): (&mut LabMap<'_>, &[(usize, PlanMark)]),
        map: &GeneratedMap,
        fill: &mut ObstacleFill<'_>,
        moves: u32,
    ) {
        let ground = Ground::new(&plan.state());
        let first = plan.map().objects.placed().len();
        let closed = mended.iter().filter(|m| m.1 == PlanMark::Obstacle);
        let closed: Vec<usize> = closed.map(|m| m.0).collect();
        let marks = ground.marks(&plan.obstacle_plan(), &closed, first);
        let fairness = Fairness::default();
        let passages = TravelFrame::new(map, &gaps::guarded_pace()).passages(map);
        let search = gaps::Search {
            frame: &TravelFrame::new(map, &fairness.pace),
            passages: &passages,
            marks: &marks,
            fairness: &fairness,
            options: gaps::Options {
                moves: f64::from(moves),
                ..gaps::Options::default()
            },
        };
        // The draws of `--obstacles plain+search`.
        search.run(fill, &mut Rng(mix(u64::from(self.case.seed) << 8)));
    }
}

/// The searches a case's ways have run so far, for those that go on from them.
type Before<'a> = Vec<(Search, LabSearch<'a>)>;

impl Search {
    fn stages(&self) -> Vec<(LabStage, u32)> {
        self.stages.into_iter().flatten().collect()
    }

    /// How many stages of `self`'s are done with `done`'s map, and how many tries of the next; none
    /// where `done` is no start of it.
    fn after(&self, done: &Self) -> Option<(usize, u32)> {
        let how = |s: &Self| (s.aims, s.robust, s.tight);
        let (all, done_stages) = (self.stages(), done.stages());
        let (&(what, tries), first) = done_stages.split_last()?;
        let at = first.len();
        let &(next, asked) = all.get(at)?;
        let steps = |s: &(LabStage, u32)| matches!(s.0, LabStage::After(step) if step != 3);
        // Only a search from the same steps keeps their maps.
        let kept = !all.iter().chain(&done_stages).any(steps);
        let same = how(self) == how(done) && self.look == done.look && all[..at] == *first && kept;
        match (same && what == next, asked.cmp(&tries)) {
            (true, Ordering::Equal) => Some((at + 1, 0)),
            (true, Ordering::Greater) if what != LabStage::Moves => Some((at, tries)),
            _ => None,
        }
    }
}

/// `map` searched on as `search` says, from the furthest of `before` that leads there.
fn searched<'a>(
    map: LabMap<'a>,
    case: &Case,
    search: &Search,
    judge: Option<&Judge>,
    before: Option<&mut Before<'a>>,
) -> Result<LabMap<'a>, GenerateError> {
    let fairness = Fairness::default();
    let from = seed(case, 3, 999);
    let mut asked = Asked {
        case,
        judge,
        search: *search,
    };
    // The steps any way may start from, so that every way's search goes on from every other's.
    let keep = BTreeSet::from([3, 10, 14]);
    let keep = &(keep.into_iter())
        .chain(search.stages().iter().filter_map(|s| match s.0 {
            LabStage::After(step) => Some(step),
            _ => None,
        }))
        .collect();
    let how = (&search.aims, &fairness);
    let start = before.as_ref().and_then(|b| {
        let ways = b
            .iter()
            .filter_map(|(s, map)| Some((search.after(s)?, map)));
        ways.max_by_key(|w| w.0).map(|(at, map)| (at, map.clone()))
    });
    let ((mut at, mut done), mut best) = match start {
        Some(start) => start,
        None => ((0, 0), LabSearch::new(map, keep, how, &mut asked)?),
    };
    for (k, &(stage, tries)) in search.stages().iter().enumerate().skip(at) {
        if k > at {
            (at, done) = (k, 0);
        }
        best.stage((k, stage), done..tries, keep, how, from, &mut asked);
    }
    let out = best.best().clone();
    if let Some(before) = before {
        before.push((*search, best));
    }
    Ok(out)
}

fn make<'a>(
    map: &LabPainted<'a>,
    case: &Case,
    way: Way,
    judge: Option<&Judge>,
    pictures: bool,
    before: Option<&mut Before<'a>>,
) -> Result<(Made, Vec<Picture>), String> {
    let mut made = map.map();
    let fairness = Fairness::default();
    let from = seed(case, 3, 999);
    if matches!(way, Way::Evened(_) | Way::EvenedSearched(_)) {
        let before = made.promises().map_err(|e| e.to_string())?;
        made.evened().map_err(|e| e.to_string())?;
        eprintln!("promised\t{before:?}\tevened\t{:?}", made.promises());
    }
    match way {
        Way::Original => made.to(15),
        Way::Evened(aims) => made.aimed(&aims, &fairness, from),
        Way::Aimed(aims, salt) => {
            if salt > 0 {
                made.reseed(seed(case, 3, 1_000 + u64::from(salt)));
            }
            made.aimed(&aims, &fairness, from)
        }
        Way::Searched(search) | Way::EvenedSearched(search) => {
            let before = before.filter(|_| matches!(way, Way::Searched(_)));
            let found = searched(made.clone(), case, &search, judge, before);
            found.map(|found| made = found)
        }
    }
    .map_err(|e| e.to_string())?;
    let travels = Travels::new(made.map(), &Fairness::default().pace);
    let drawn = pictures.then(|| {
        let canvas = Canvas::generated(made.map());
        let scale = if canvas.side > 100 { 5 } else { 7 };
        [
            picture::draw(&canvas, scale),
            firsts(&canvas, &travels, scale),
        ]
    });
    let out = Made {
        judged: judge.map(|j| j.judge(case, made.map())),
        balance: Balance::of(made.map()),
        otherwise: by_armies(made.map(), &ARMIES),
        held: made.held(&travels),
    };
    Ok((out, drawn.into_iter().flatten().collect()))
}

/// Which start stands on a cell first: its colour, nearly white where another is there within a
/// day, black where none ever is; the mines and treasures dots, the starts squares.
fn firsts(canvas: &Canvas, travels: &Travels, scale: usize) -> Picture {
    // The picture's colours: blue, orange, teal, purple, yellow, red, green, pink.
    const OF: [u8; 8] = [8, 26, 27, 22, 23, 25, 2, 28];
    const NEVER_THERE: u8 = 19;
    const CONTESTED: u8 = 3;
    const DOT: u8 = 29;
    let day = Fairness::default().pace.days(1);
    let (side, levels) = (canvas.side as usize, canvas.levels as usize);
    let gap = 6;
    let width = levels * (side * scale + gap) - gap;
    let mut pixels = vec![30; width * side * scale];
    let mut fill = |cell: usize, inset: usize, colour: u8| {
        let (z, y, x) = (cell / (side * side), cell / side % side, cell % side);
        let left = z * (side * scale + gap) + x * scale;
        for v in inset..scale - inset {
            let at = (y * scale + v) * width + left;
            pixels[at + inset..at + scale - inset].fill(colour);
        }
    };
    for cell in 0..side * side * levels {
        let mut times: Vec<(u32, usize)> = (travels.times.iter().enumerate())
            .map(|(s, t)| (t[cell], s))
            .collect();
        times.sort_unstable();
        fill(
            cell,
            0,
            match times[..] {
                [(NEVER, _), ..] | [] => NEVER_THERE,
                [(a, _), (b, _), ..] if b.saturating_sub(a) <= day => CONTESTED,
                [(_, s), ..] => OF[s % OF.len()],
            },
        );
    }
    for site in &travels.sites {
        fill(site.cell, scale / 3, DOT);
    }
    for start in &travels.starts {
        fill(start.cell, 0, 25);
        fill(start.cell, 1, 9);
    }
    Picture {
        width,
        height: side * scale,
        pixels,
    }
}

impl Made {
    /// Its line, by tabs: the balance and its objectives, the look and its families, what it holds.
    fn line(&self) -> String {
        let list = |of: &[f64]| {
            (of.iter().map(|v| format!("{v:.1}")))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let look = self.judged.map_or_else(String::new, |j| {
            format!("{:.0}\t{}", j.look, list(&j.blocks))
        });
        let h = &self.held;
        let mines: Vec<u32> = h.mines.iter().map(|m| m.iter().sum()).collect();
        format!(
            "{:.2}\t{:.2}\t{}\t{look}\t{:?}\t{mines:?}\t{:?}\t{:?}\t{:?} {} {:?}",
            self.balance.total,
            self.otherwise,
            list(&self.balance.aims),
            h.towns,
            h.value,
            h.land,
            h.guards,
            h.bare,
            h.lost
        )
    }
}

fn print_ways(names: &[(String, Way)], all: &[(usize, Case, Vec<Option<Made>>)]) {
    let whole: Vec<&(usize, Case, Vec<Option<Made>>)> = all
        .iter()
        .filter(|a| a.2.iter().all(Option::is_some))
        .collect();
    let objectives = BalanceObjective::ALL
        .map(BalanceObjective::name)
        .join(" | ");
    println!(
        "\n{} cases, {} of them made in every way",
        all.len(),
        whole.len()
    );
    println!(
        "\n| way | balance | other armies | {objectives} | less `own` | look: median | 90 % | above 1 000 |"
    );
    println!("|---|{}", "---:|".repeat(6 + AIMS));
    let own = names.iter().position(|n| n.0 == "own");
    for (w, (name, _)) in names.iter().enumerate() {
        let of = |value: &dyn Fn(&Made) -> f64| -> Vec<f64> {
            whole
                .iter()
                .filter_map(|a| a.2[w].as_ref())
                .map(value)
                .collect()
        };
        let part: [f64; AIMS] =
            std::array::from_fn(|k| mean(of(&|m| m.balance.aims[k]).into_iter()));
        let less = own.map_or_else(String::new, |own| {
            let less = whole.iter().filter_map(|a| {
                Some(a.2[w].as_ref()?.balance.total - a.2[own].as_ref()?.balance.total)
            });
            judge::sure(&less.collect::<Vec<_>>())
        });
        let mut looks = of(&|m| m.judged.map_or(0.0, |j| j.look));
        looks.sort_by(f64::total_cmp);
        let at = |q: f64| looks[((looks.len() - 1) as f64 * q) as usize].max(0.0);
        let above = mean(looks.iter().map(|&l| f64::from(u8::from(l > ORDINARY))));
        println!(
            "| `{name}` | {:.1} | {:.1} | {} | {less} | {:.0} | {:.0} | {:.0} % |",
            mean(of(&|m| m.balance.total).into_iter()),
            mean(of(&|m| m.otherwise).into_iter()),
            aims(part),
            at(0.5),
            at(0.9),
            100.0 * above
        );
    }
    println!(
        "\n| way | towns | mines | piles' value per 100 land cells | guards | out of their range | made for another value | unguarded past the rule | sites | nobody reaches |"
    );
    println!("|---|{}", "---:|".repeat(9));
    for (w, (name, _)) in names.iter().enumerate() {
        let of = |value: &dyn Fn(&Made) -> f64| -> f64 {
            mean(
                (whole.iter().filter_map(|a| a.2[w].as_ref()).map(value))
                    .collect::<Vec<_>>()
                    .into_iter(),
            )
        };
        let mines = |m: &Made| f64::from(m.held.mines.iter().flatten().sum::<u32>());
        println!(
            "| `{name}` | {:.2} | {:.2} | {:.0} | {:.1} | {:.2} | {:.2} | {:.2} | {:.1} | {:.2} |",
            of(&|m| f64::from(m.held.towns.iter().sum::<u32>())),
            of(&mines),
            of(&|m| density(&m.held)),
            of(&|m| f64::from(m.held.guards[2])),
            of(&|m| f64::from(m.held.guards[0])),
            of(&|m| f64::from(m.held.guards[1])),
            of(&|m| f64::from(m.held.bare)),
            of(&|m| f64::from(m.held.lost[1])),
            of(&|m| f64::from(m.held.lost[0])),
        );
    }
}

/// How many of the maps made step by step from the runs' own state are the runs' maps, object by
/// object and guard by guard.
fn same(
    (core, part): (&Ruleset, &RmgRuleset),
    cases: &[(usize, Case)],
    how: (Variant, Style),
    plan: crate::Plan,
) {
    let out = shared_out(cases, |(k, case)| {
        let made = painted(core, part, case, how, plan, |map| {
            let mut map = map.map();
            map.to(15).map(|()| map.map().clone())
        });
        let laid = Laid::default();
        let work = plan.work * ORIGINAL_MS[case.size][case.levels] * PAIRS_PER_MS;
        let mut lab = Lab::new(case, how, plan, (0, work as u64), None, None, &laid);
        let run = generate(core, part, &case.settings(), case.seed, &mut lab);
        let alike = match (made, run) {
            (Ok(Ok(made)), Ok(run)) => {
                made == GeneratedMap {
                    report: None,
                    ..run
                }
            }
            _ => false,
        };
        eprintln!("{k}\t{}\t{alike}", name(part, case));
        alike
    });
    let alike = out.iter().filter(|&&a| a).count();
    println!("\n{alike} of {} maps are the runs' own", out.len());
}

/// The correlation of pairs.
fn together(of: &[(f64, f64)]) -> Option<f64> {
    let (a, b) = (mean(of.iter().map(|p| p.0)), mean(of.iter().map(|p| p.1)));
    let sum = |f: &dyn Fn(&(f64, f64)) -> f64| of.iter().map(f).sum::<f64>();
    let both = sum(&|p| (p.0 - a) * (p.1 - b));
    let (x, y) = (sum(&|p| (p.0 - a).powi(2)), sum(&|p| (p.1 - b).powi(2)));
    (x > 0.0 && y > 0.0).then(|| both / (x * y).sqrt())
}

/// Within each case, how the total on the plan goes with the finished map's: after step 9 without
/// the treasure's part, after step 10, and there with the obstacles not counted as closed.
fn foretold(
    (core, part): (&Ruleset, &RmgRuleset),
    cases: &[(usize, Case)],
    how: (Variant, Style),
    plan: crate::Plan,
    draws: u64,
) {
    let out = shared_out(cases, |(k, case)| {
        let made = painted(core, part, case, how, plan, |map| {
            let fairness = Fairness::default();
            let planned = |map: &GeneratedMap, treasure: bool| {
                let mut weights = fairness.weights;
                if !treasure {
                    weights[BalanceObjective::Treasure as usize] = 0;
                }
                let travels = Travels::planned(map, &fairness.pace);
                f64::from(BalanceMeasure::of(&travels, &fairness).total(&weights)) / 100.0
            };
            let one = |d: u64| -> Option<[f64; 4]> {
                let mut one = map.map();
                one.reseed(seed(case, 3, d));
                one.to(9).ok()?;
                let nine = planned(one.map(), false);
                one.to(10).ok()?;
                let ten = planned(one.map(), true);
                let open = Balance::of(one.map()).total;
                one.to(15).ok()?;
                Some([nine, ten, open, Balance::of(one.map()).total])
            };
            (0..draws).filter_map(one).collect::<Vec<_>>()
        });
        let made = made.ok()?;
        let of = |i: usize| together(&made.iter().map(|m| (m[i], m[3])).collect::<Vec<_>>());
        let all = [of(0), of(1), of(2)];
        eprintln!("{k}\t{}\t{all:.2?}", name(part, case));
        Some(all)
    });
    let all: Vec<_> = out.into_iter().flatten().collect();
    println!(
        "\n{} cases, {draws} draws each: the mean correlation with the finished map's total",
        all.len()
    );
    for (i, what) in [
        "after step 9",
        "after step 10",
        "the same, loose cells open",
    ]
    .iter()
    .enumerate()
    {
        let of: Vec<f64> = all.iter().filter_map(|a| a[i]).collect();
        println!(
            "- {what}: {:.2} ({} cases)",
            mean(of.iter().copied()),
            of.len()
        );
    }
}

/// Every case made in every way, the variant's layout found once.
fn ways(
    (core, part): (&Ruleset, &RmgRuleset),
    cases: &[(usize, Case)],
    how: (Variant, Style),
    plan: crate::Plan,
    ways: &[(String, Way)],
    pictures: Option<&str>,
) {
    let original = (Variant::Original, Style::default());
    let out = shared_out(cases, |(k, case)| {
        let made = |ours: bool| {
            let variant = if ours { how } else { original };
            painted(core, part, case, variant, plan, |map| {
                let mut before = Before::new();
                let one = |w: &(String, Way)| {
                    let mine = !matches!(w.1, Way::Original) == ours;
                    let before = Some(&mut before);
                    mine.then(|| make(map, case, w.1, plan.judge, pictures.is_some(), before))
                };
                ways.iter().map(one).collect::<Vec<_>>()
            })
        };
        // Neither layout is made where no way asks for it.
        let asked = |ours: bool| {
            let mut all = ways.iter();
            all.any(|w| !matches!(w.1, Way::Original) == ours)
        };
        let of = |ours: bool| {
            let made = asked(ours).then(|| made(ours))?;
            made.map_err(|e| eprintln!("{k}\trefused: {e}")).ok()
        };
        let (first, second) = (of(true), of(false));
        let mut row = Vec::new();
        let mut drawn = Vec::new();
        let none = || ways.iter().map(|_| None).collect::<Vec<_>>();
        let both = first
            .unwrap_or_else(none)
            .into_iter()
            .zip(second.unwrap_or_else(none));
        for ((a, b), (name, _)) in both.zip(ways) {
            let line = |what: &str| {
                eprintln!("{k}\t{}\t{name}\t{what}", crate::name(part, case));
            };
            row.push(match a.or(b) {
                Some(Ok((m, pictures))) => {
                    line(&m.line());
                    drawn.extend(pictures);
                    Some(m)
                }
                Some(Err(e)) => {
                    line(&format!("refused: {e}"));
                    None
                }
                None => None,
            });
        }
        if let Some(dir) = pictures {
            let to = format!("{dir}/{k}.png");
            if let Err(e) = picture::sheet(&drawn, 2).save(&to) {
                eprintln!("{to}: {e}");
            }
        }
        (*k, *case, row)
    });
    print_ways(ways, &out);
}

pub fn report(
    (core, part): (&Ruleset, &RmgRuleset),
    cases: &[(usize, Case)],
    variants: &[(String, (Variant, Style))],
    plan: crate::Plan,
    what: &Plan,
    pictures: Option<&str>,
) {
    for (variant, how) in variants {
        println!("\n{variant}");
        let draws = match what {
            Plan::Steps(draws) => *draws,
            Plan::Same => {
                same((core, part), cases, *how, plan);
                continue;
            }
            Plan::Foretold(draws) => {
                foretold((core, part), cases, *how, plan, *draws);
                continue;
            }
            Plan::Ways(all) => {
                ways((core, part), cases, *how, plan, all, pictures);
                continue;
            }
        };
        let out = shared_out(cases, |(k, case)| {
            let made = painted(core, part, case, *how, plan, |map| steps(map, case, draws));
            let made = made.and_then(|m| m);
            match &made {
                Ok((one, rows)) => {
                    let show = |b: &Balance| format!("{:.2}", b.total);
                    let rows = rows.iter().map(|r| {
                        let all = r.iter().map(show).collect::<Vec<_>>();
                        all.join(" ")
                    });
                    let rows = rows.collect::<Vec<_>>().join("\t");
                    eprintln!("{k}\t{}\t{}\t{rows}", name(part, case), show(one));
                }
                Err(why) => eprintln!("{k}\t{}\trefused: {why}", name(part, case)),
            }
            made.ok().map(|(one, rows)| (*k, *case, one, rows))
        });
        print_steps(&out.into_iter().flatten().collect::<Vec<_>>(), draws);
    }
}
