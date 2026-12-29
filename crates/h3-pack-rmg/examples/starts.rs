//! E30 T7b: whether the start of the lower colour is another kind of start than the other's, without
//! games: two-player maps, and per thing that can be counted at a start how often the lower colour's has
//! more of it. Port-only, the SoD format, normal monsters.
//!
//! ```text
//! cargo run --release -p h3-pack-rmg --example starts -- [--generators original,sod:default,sod:fair]
//!     [--size S] [--from 0] [--maps 500] [--least 2.5] [--profile base:faithful]
//! ```
//!
//! The map's seed gives its levels and water as in `h3 rmg games`. For each thing the maps on which the
//! lower colour's start has more, those on which the other has, and z, (more - less) / root(more + less):
//! by chance 95 of 100 things stay within 2 either way. `--least` leaves out what stays below it. Many
//! things are compared: what stands out is to be seen again on other seeds (`--from`).
// An adapter's tool: reported numbers in floating point, never fed back.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::process::ExitCode;

use h3_pack_rmg::{ORIGINAL_PACKS, ORIGINAL_PRESETS, compile_with_core, presets};
use h3_rmg::{
    BalanceMeasure, Fairness, GeneratedMap, Generator, GuardCreature, NoTrace, Prize, Travels,
    generate, guard_creatures,
};

#[allow(dead_code)] // Its settings alone are wanted.
mod cases;

use cases::{SIZES, WATERS, settings};

/// What can be counted at a start, by its name.
type Things = BTreeMap<String, f64>;

/// The things at both starts of `map`, the lower colour's first; none without two starts.
fn things(
    map: &GeneratedMap,
    fairness: &Fairness,
    creatures: &[GuardCreature],
) -> Option<[Things; 2]> {
    let travels = Travels::new(map, &fairness.pace);
    let measure = BalanceMeasure::new(map, fairness);
    let day = f64::from(fairness.pace.day);
    let starts: Vec<_> = travels.starts.iter().enumerate().collect();
    let [_, _] = starts[..] else { return None };
    let mut out = [Things::new(), Things::new()];
    for (&(k, start), out) in starts.iter().zip(&mut out) {
        let side = map.settings.size.side();
        let mut add = |name: String, n: f64| *out.entry(name).or_default() += n;
        let cell = i32::try_from(start.cell).ok()?;
        let (x, y, z) = (cell % side, cell / side % side, cell / (side * side));
        let zone = map.zones.get(usize::from(start.zone))?;
        add("place: column".to_owned(), x.into());
        add("place: row".to_owned(), y.into());
        add("place: level".to_owned(), z.into());
        let edge = x.min(y).min(side - 1 - x).min(side - 1 - y);
        add("place: tiles to the map's edge".to_owned(), edge.into());
        add("zone: number".to_owned(), start.zone.into());
        let at_home = zone.terrain.cast_unsigned() == start.home;
        add("zone: the town's own ground".to_owned(), at_home.into());
        for cell in map.cells.cells() {
            if cell.zone_byte() == start.zone && cell.is_land() {
                add("zone: land".to_owned(), 1.0);
                add("zone: road".to_owned(), (cell.road() != 0).into());
            }
        }
        for object in map.objects.placed() {
            let [x, y, z] = object.position;
            let cell = map.cells.get(x, y, z);
            if cell.is_some_and(|c| c.zone_byte() == start.zone) {
                add(format!("zone: objects of class {:03}", object.class), 1.0);
            }
        }
        let guards = [
            &map.connected.monsters,
            &map.mined.monsters,
            &map.treasured.monsters,
        ];
        for guard in guards.into_iter().flatten() {
            let object = map.objects.placed().get(guard.object)?;
            let [x, y, z] = object.position;
            let cell = map.cells.get(x, y, z);
            if cell.is_some_and(|c| c.zone_byte() == start.zone) {
                let creature = creatures.get(object.subclass as usize)?;
                let strength = i64::from(creature.ai_value) * i64::from(guard.count);
                add("zone: guards' strength".to_owned(), strength as f64);
            }
        }
        for site in &travels.sites {
            let days = f64::from(site.times[k]) / day;
            for within in [2.0, 7.0, 14.0] {
                if days <= within {
                    match site.prize {
                        Prize::Mine(kind) => add(format!("mines of {kind} in {within} days"), 1.0),
                        Prize::Town => add(format!("towns in {within} days"), 1.0),
                        Prize::Treasure(worth) => {
                            add(format!("treasures in {within} days"), 1.0);
                            add(format!("treasure's worth in {within} days"), worth.into());
                        }
                    }
                }
            }
        }
        let of = measure
            .starts
            .iter()
            .find(|s| s.start.colour == start.colour)?;
        let parts = [of.treasure, of.mines, of.towns, of.basics, of.enemy];
        for (name, n) in ["treasure", "mines", "towns", "basics", "rush"]
            .iter()
            .zip(parts)
        {
            add(format!("measure: {name}"), n as f64);
        }
    }
    Some(out)
}

fn run() -> Result<(), String> {
    let mut given = std::env::args().skip(1);
    let (mut generators, mut size, mut profile) = (
        "original,sod:default,sod:fair".to_owned(),
        "S".to_owned(),
        "base:faithful".to_owned(),
    );
    let (mut from, mut maps, mut least) = (0_u32, 500_u32, 2.5_f64);
    while let Some(name) = given.next() {
        let value = given.next().ok_or(format!("{name}: no value"))?;
        let bad = |e: &dyn std::fmt::Display| format!("{name} {value}: {e}");
        match name.as_str() {
            "--generators" => generators = value,
            "--size" => size = value,
            "--from" => from = value.parse().map_err(|e| bad(&e))?,
            "--maps" => maps = value.parse().map_err(|e| bad(&e))?,
            "--least" => least = value.parse().map_err(|e| bad(&e))?,
            "--profile" => profile = value,
            _ => return Err(format!("unknown argument {name}")),
        }
    }
    let (core, part) = compile_with_core(&ORIGINAL_PACKS, &profile).map_err(|e| e.to_string())?;
    let known = presets(&ORIGINAL_PRESETS).map_err(|e| e.to_string())?;
    let size = SIZES.iter().find(|s| s.1 == size).ok_or("no such size")?.0;
    let fairness = Fairness::of(size);
    let creatures = guard_creatures(&core);
    for name in generators.split(',') {
        let preset = match name {
            "original" => None,
            _ => Some((known.iter().find(|p| p.key == name)).ok_or(format!("no preset {name}"))?),
        };
        let mut counts: BTreeMap<String, [u32; 2]> = BTreeMap::new();
        let mut made = 0;
        for seed in from..from + maps {
            let water = WATERS[(seed / 2 % 3) as usize].0;
            let mut settings = settings(size, seed % 2 == 1, water, (2, 0));
            if let Some(preset) = preset {
                let objectives = preset.objectives(core.quirks(), size, settings.two_levels);
                settings.generator = Generator::Objective(objectives);
            }
            let Ok(map) = generate(&core, &part, &settings, seed, &mut NoTrace) else {
                continue;
            };
            let Some([first, second]) = things(&map, &fairness, &creatures) else {
                continue;
            };
            made += 1;
            let mut names: Vec<&String> = first.keys().chain(second.keys()).collect();
            names.sort();
            names.dedup();
            for name in names {
                let [a, b] = [&first, &second].map(|t| t.get(name).copied().unwrap_or(0.0));
                let count = counts.entry(name.clone()).or_default();
                count[0] += u32::from(a > b);
                count[1] += u32::from(a < b);
            }
        }
        println!(
            "{name}: {made} maps, seeds from {from}, {} things",
            counts.len()
        );
        for (thing, [more, less]) in counts {
            let (a, b) = (f64::from(more), f64::from(less));
            let z = (a - b) / (a + b).max(1.0).sqrt();
            if z.abs() >= least {
                println!("  {z:+6.1}  {more:5} {less:5}  {thing}");
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("starts: {error}");
            ExitCode::FAILURE
        }
    }
}
