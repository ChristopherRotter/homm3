//! Increment 6's research (`--objects WHAT`): the objects placed again and again on one layout, the
//! steps from the towns on made by [`h3_rmg::LabMap`] from draws of their own, each map judged by the
//! balance and, with `--judge`, the look.
//!
//! `--objects steps:32`: how far the balance moves when everything after a step is drawn again, up to 32
//! times a case, everything before it held; which measures move. The rows of `obstacles`' table are
//! the same draws.

use std::cell::RefCell;
use std::collections::BTreeMap;

use h3_content::Ruleset;
use h3_rmg::{
    BalanceMeasure, BalanceObjective, Fairness, GenerateError, GeneratedMap, LabCell, LabInput, LabMap,
    LabPainted, LabPartition, LabSite, RmgRuleset, StepState, Trace, ZoneGenerator, generate,
};

use crate::borders::Style;
use crate::cases::{Case, mix, shared_out};
use crate::{Lab, Laid, ORIGINAL_MS, PAIRS_PER_MS, Variant, name};

const AIMS: usize = BalanceObjective::ALL.len();

/// What is asked for.
pub enum Plan {
    /// The steps' share in the balance, by so many draws a case.
    Steps(u64),
}

impl Plan {
    pub fn new(what: &str) -> Option<Self> {
        let (what, n) = what.split_once(':').unwrap_or((what, "32"));
        match what {
            "steps" => Some(Self::Steps(n.parse().ok()?)),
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
        let fairness = Fairness::default();
        let measure = BalanceMeasure::new(map, &fairness);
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
        println!("\n| {what} | total | {names} |\n|---|{}", "---:|".repeat(1 + AIMS));
    };
    println!("\n{} cases, {draws} draws each", all.len());
    let least = |row: &Row, n: usize| -> Balance {
        let first = row.iter().take(n);
        *first.min_by(|a, b| a.total.total_cmp(&b.total)).expect("a map")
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

pub fn report(
    core: &Ruleset,
    part: &RmgRuleset,
    cases: &[(usize, Case)],
    variants: &[(String, (Variant, Style))],
    plan: crate::Plan,
    what: &Plan,
) {
    let Plan::Steps(draws) = *what;
    for (variant, how) in variants {
        println!("\n{variant}");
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
