//! Exploring (E30 increment 4).
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]
use std::process::ExitCode;
use h3_pack_rmg::{ORIGINAL_PACKS, compile_with_core};
use h3_rmg::{NEVER, NoTrace, Pace, Prize, Travels, generate};
#[allow(dead_code)]
mod cases;
use cases::{SIZES, WATERS, cases, shared_out};

fn claims(when: &[u32], horizon: u32, contest: u32) -> Vec<f64> {
    let first = *when.iter().min().unwrap();
    if first == NEVER { return vec![0.0; when.len()]; }
    let w: Vec<f64> = when.iter().map(|&t| if t == NEVER { 0.0 } else { f64::from((contest + first).saturating_sub(t)) }).collect();
    let s: f64 = w.iter().sum();
    when.iter().zip(w).map(|(&t, w)| if t >= horizon { 0.0 } else { w / s * f64::from(horizon - t) / f64::from(horizon) }).collect()
}
fn js(v: &[f64]) -> String { let s: Vec<String> = v.iter().map(|x| format!("{x:.4}")).collect(); format!("[{}]", s.join(",")) }

fn main() -> ExitCode {
    let a: Vec<u64> = std::env::args().skip(1).map(|v| v.parse().unwrap()).collect();
    let (seeds, players, every, scale) = (a[0], a[1], a[2] as usize, a[3] as u32);
    let (core, part) = compile_with_core(&ORIGINAL_PACKS, "base:faithful").unwrap();
    let all: Vec<_> = cases(&part, seeds, (players > 0).then_some(players as u8)).into_iter().enumerate().filter(|(k, _)| (k / seeds as usize) % every == 0).collect();
    let mut pace = Pace::default();
    for b in &mut pace.beats { *b = *b * scale / 100; }
    eprintln!("{} cases", all.len());
    let out = shared_out(&all, |(id, case)| {
        let map = match generate(&core, &part, &case.settings(), case.seed, &mut NoTrace) { Ok(m) => m, Err(e) => return format!("{{\"id\":{id},\"err\":\"{e}\"}}") };
        let t = Travels::new(&map, &pace);
        let n = t.starts.len();
        let day = pace.day;
        let mut o = format!("{{\"id\":{id},\"template\":{},\"name\":{:?},\"size\":\"{}\",\"levels\":{},\"water\":\"{}\",\"n\":{n},\"set\":{}",
            case.template, map.template_name, SIZES[case.size].1, case.levels + 1, WATERS[case.water].1, id / seeds as usize);
        let mut put = |name: &str, v: Vec<f64>| { o += &format!(",\"{name}\":{}", js(&v)); };
        put("zone", t.starts.iter().map(|s| s.zone as f64).collect());
        for w in [1u32, 2, 4] {
            let h = w * 7 * day;
            let contests = [day];
            for (c, contest) in contests.iter().enumerate() {
                let mut sums = vec![vec![0.0; n]; 8];
                for s in &t.sites {
                    let share = claims(&s.when, h, *contest);
                    let (k, v) = match s.prize { Prize::Treasure => (0, f64::from(s.value)), Prize::Mine(_) => (1, f64::from(s.value)), Prize::Town(_) => (2, 1.0) };
                    for i in 0..n {
                        sums[k][i] += v * share[i];
                        let own = if s.when[i] < h { f64::from(h - s.when[i]) / f64::from(h) } else { 0.0 };
                        sums[k + 3][i] += v * own;
                    }
                    // hard: whole value by the first within h
                    if matches!(s.prize, Prize::Treasure) {
                        let f = *s.when.iter().min().unwrap();
                        if f < h { for i in 0..n { if s.when[i] == f { sums[7][i] += v; } } }
                    }
                }
                for (i, w) in t.walked.iter().enumerate() {
                    if *w {
                        let when: Vec<u32> = t.times.iter().map(|t| t[i]).collect();
                        if when.iter().all(|&t| t == NEVER) { continue; }
                        for (i, s) in claims(&when, h, *contest).into_iter().enumerate() { sums[6][i] += s; }
                    }
                }
                let _ = c;
                for (name, v) in ["ct", "cm", "cw", "pt", "pm", "pw", "land", "ft"].iter().zip(sums) { put(&format!("{name}{w}"), v); }
            }
        }
        let d = |t: u32| if t == NEVER { 999.0 } else { f64::from(t) / f64::from(day) };
        for (name, kinds) in [("wood", vec![0u32]), ("ore", vec![2]), ("gold", vec![6]), ("rare", vec![1, 3, 4, 5])] {
            put(name, (0..n).map(|i| t.sites.iter().filter(|s| matches!(s.prize, Prize::Mine(k) if kinds.contains(&k))).map(|s| d(s.when[i])).fold(999.0, f64::min)).collect());
        }
        for (name, kinds) in [("wood", vec![0u32]), ("ore", vec![2]), ("gold", vec![6]), ("rare", vec![1, 3, 4, 5])] {
            put(&format!("n{name}"), vec![t.sites.iter().filter(|s| matches!(s.prize, Prize::Mine(k) if kinds.contains(&k))).count() as f64]);
        }
        let to = |a: usize, b: usize| d(t.times[a][t.starts[b].cell]);
        put("rush", (0..n).map(|b| (0..n).filter(|&a| a != b).map(|a| to(a, b)).fold(999.0, f64::min)).collect());
        put("out", (0..n).map(|b| (0..n).filter(|&a| a != b).map(|a| to(b, a)).fold(999.0, f64::min)).collect());
        put("pairs", (0..n).flat_map(|a| (0..n).map(move |b| (a, b))).map(|(a, b)| to(a, b)).collect());
        put("zt", t.starts.iter().map(|s| t.sites.iter().filter(|p| usize::from(p.zone) == s.zone && p.prize == Prize::Treasure).map(|p| f64::from(p.value)).sum()).collect());
        put("zm", t.starts.iter().map(|s| t.sites.iter().filter(|p| usize::from(p.zone) == s.zone && matches!(p.prize, Prize::Mine(_))).count() as f64).collect());
        put("zl", t.starts.iter().map(|s| map.cells.cells().iter().zip(&t.walked).filter(|(c, w)| **w && usize::from(c.zone_byte()) == s.zone).count() as f64).collect());
        put("break", t.starts.iter().zip(&t.times).map(|(s, time)| map.cells.cells().iter().zip(time).zip(&t.walked).filter(|((c, _), w)| **w && usize::from(c.zone_byte()) != s.zone && c.zone_byte() != 255).map(|((_, t), _)| d(*t)).fold(999.0, f64::min)).collect());
        put("reach4", t.times.iter().map(|time| time.iter().zip(&t.walked).filter(|(t, w)| **w && **t < 28 * day).count() as f64).collect());
        put("ever", t.times.iter().map(|time| time.iter().zip(&t.walked).filter(|(t, w)| **w && **t < NEVER).count() as f64).collect());
        put("walk", vec![t.walked.iter().filter(|w| **w).count() as f64]);
        let sum = |k: usize| t.sites.iter().filter(|s| match (k, s.prize) { (0, Prize::Treasure) | (1, Prize::Mine(_)) => true, (2, Prize::Town(o)) => o < 0, _ => false }).count() as f64;
        put("sites", (0..3).map(sum).collect());
        put("never", (0..3).map(|k| t.sites.iter().filter(|s| s.when.iter().all(|&t| t == NEVER) && matches!((k, s.prize), (0, Prize::Treasure) | (1, Prize::Mine(_)) | (2, Prize::Town(_)))).count() as f64).collect());
        o + "}"
    });
    for l in out { println!("{l}"); }
    ExitCode::SUCCESS
}
