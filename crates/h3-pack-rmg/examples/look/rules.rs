//! The rules the maps are made by: the original packs under a profile, some of its quirk flags the other
//! way; and which of these flags move the look.

use h3_content::Ruleset;
use h3_pack_rmg::{ORIGINAL_PACKS, RmgPackError, compile_with_core};
use h3_rmg::{LOOK_STATISTICS, LookMeasure, LookStatistic, NoTrace, RmgRuleset, generate};

use crate::cases::{Case, SIZES, shared_out};
use crate::{auc, chosen};

pub struct Rules {
    pub core: Ruleset,
    pub part: RmgRuleset,
}

/// The game's profiles, and how they have all flags of the rmg context.
pub const PROFILES: [(&str, bool); 2] = [("base:faithful", true), ("base:strict-fixed", false)];

/// The flags that move the look (`moved` says which): what a table names as its maps' rules.
pub const MOVERS: [&str; 2] = ["cosmetic", "partition_units"];

/// The rmg context's flags, as the profile names them, without `quirk.rmg.`.
pub fn flags() -> Vec<String> {
    let core = ORIGINAL_PACKS[0].core;
    let names = core.split("\"quirk.rmg.").skip(1);
    let mut names: Vec<String> = names
        .filter_map(|t| Some(t.split_once('"')?.0.to_owned()))
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

impl Rules {
    /// The packs under `profile`, each flag of `flips` not as it has it.
    pub fn new(profile: &str, flips: &[String]) -> Result<Self, RmgPackError> {
        let known = PROFILES.iter().find(|p| p.0 == profile);
        let &(_, value) = known.expect("a profile whose flags are all one way");
        let mut base = ORIGINAL_PACKS[0].core.to_owned();
        for flag in flips {
            // Each profile has every flag, all on or all off, so its value says whose it is.
            let of = |value: bool| format!("\"quirk.rmg.{flag}\" = {value}");
            assert_eq!(base.matches(&of(value)).count(), 1, "{flag}");
            base = base.replace(&of(value), &of(!value));
        }
        let mut packs = ORIGINAL_PACKS;
        packs[0].core = &base;
        let (core, part) = compile_with_core(&packs, profile)?;
        Ok(Self { core, part })
    }

    /// The original's map of a case.
    fn look(&self, case: &Case) -> Option<LookMeasure> {
        let settings = case.settings();
        let map = generate(&self.core, &self.part, &settings, case.seed, &mut NoTrace);
        Some(LookMeasure::new(&map.ok()?))
    }
}

/// Per flag of the rmg context, alone not as `args`' profile has it: how many of the original's maps
/// look otherwise, how many are above the limit by the table of `args`' rules, and the statistics that
/// moved farthest, by the AUC of their places against those without it.
pub fn moved(args: &crate::Args) {
    let rules = |flips: &[String]| Rules::new(&args.profile, flips).expect("the packs");
    let base = rules(&args.flips);
    let table = base.part.look().expect("a table").clone();
    let cases = chosen(&base, args);
    let before = shared_out(&cases, |case| base.look(case));
    println!(
        "| flag | maps | look otherwise | above 1 000: S | M | L | XL | moved farthest: AUC |"
    );
    println!("|---|{}---|", "---:|".repeat(6));
    let row = |name: &str, after: &[Option<LookMeasure>]| {
        let pairs: Vec<_> = (cases.iter().zip(before.iter().zip(after)))
            .filter_map(|(c, (a, b))| Some((c, a.as_ref()?, b.as_ref()?)))
            .collect();
        let otherwise = pairs.iter().filter(|p| p.1 != p.2).count();
        let above: Vec<String> = (0..SIZES.len())
            .map(|size| {
                let of = pairs.iter().filter(|p| p.0.size == size);
                let off = of.clone().filter(|p| table.score(p.2).score > 1_000);
                format!("{} / {}", off.count(), of.count())
            })
            .collect();
        let mut far: Vec<(f64, String)> = (0..2 * LOOK_STATISTICS)
            .map(|k| {
                let (level, k) = (k / LOOK_STATISTICS, k % LOOK_STATISTICS);
                let of = |m: &LookMeasure| {
                    let level = (level < m.levels.len()).then(|| table.places(m, level));
                    Some(f64::from(level?[k].place?))
                };
                let a: Vec<f64> = pairs.iter().filter_map(|p| of(p.1)).collect();
                let b: Vec<f64> = pairs.iter().filter_map(|p| of(p.2)).collect();
                let auc = if a.is_empty() || b.is_empty() {
                    0.5
                } else {
                    auc(&a, &b)
                };
                let under = ["", "underground "][level];
                (
                    auc,
                    format!("{under}{} {auc:.2}", LookStatistic::ALL[k].name()),
                )
            })
            .collect();
        far.sort_by(|a, b| (b.0 - 0.5).abs().total_cmp(&(a.0 - 0.5).abs()));
        let far: Vec<String> = far.into_iter().take(5).map(|f| f.1).collect();
        println!(
            "| {name} | {} | {otherwise} | {} | {} |",
            pairs.len(),
            above.join(" | "),
            far.join(", ")
        );
    };
    row("none", &before);
    let mut all = flags();
    for flag in &all {
        let mut flips = args.flips.clone();
        flips.push(flag.clone());
        let other = rules(&flips);
        row(flag, &shared_out(&cases, |case| other.look(case)));
    }
    all.retain(|f| !args.flips.contains(f));
    let other = rules(&all);
    row("all", &shared_out(&cases, |case| other.look(case)));
}
