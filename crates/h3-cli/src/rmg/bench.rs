//! `h3 rmg bench` (E14 T7e): the generation's bench workload (`benches/rmg/`). The packs are
//! compiled once, then each map is generated inside [`generation`], the function the workload's
//! callgrind count is collected in; nothing is written.

use std::fmt::Write as _;
use std::time::Instant;

use h3_content::Ruleset;
use h3_rmg::{
    CrtRand, GenerateError, GeneratedMap, NoTrace, RmgRuleset, Settings, generate, resolve_random,
};

use super::{GenerateOptions, compile};

/// Generates `maps` maps of `options`' choices, the k-th (from 0) with the seed plus k and its
/// Random choices drawn from the choices seed plus k: one line per map (its seed, template and
/// time) and the total.
///
/// # Errors
///
/// [`compile`]'s errors, a choice's refusal, a generation's error (with its seed).
pub fn run(options: &GenerateOptions, maps: u32) -> Result<String, String> {
    let (core, part) = compile(options)?;
    let mut text = String::new();
    let mut seconds = 0.0;
    for k in 0..maps {
        let seed = options.seed.wrapping_add(k);
        let mut choices = CrtRand::new(options.choices_seed.wrapping_add(k));
        let settings = resolve_random(&options.choices, &mut choices)
            .map_err(|e| format!("the choices: {e}"))?;
        let start = Instant::now();
        let map = generation(&core, &part, &settings, seed)
            .map_err(|e| format!("the generation of seed {seed}: {e}"))?;
        let elapsed = start.elapsed().as_secs_f64();
        seconds += elapsed;
        let _ = writeln!(
            text,
            "seed {seed}: {} ({} players), {:.1} ms",
            map.template_name,
            map.settings.players,
            elapsed * 1e3
        );
    }
    let _ = writeln!(text, "maps: {maps}, generation {:.1} ms", seconds * 1e3);
    Ok(text)
}

/// One map generated: the `rmg` lane's bench workloads count the instructions inside this
/// function, a call of [`h3_rmg::generate`] alone.
///
/// # Errors
///
/// The generation's.
#[inline(never)]
pub fn generation(
    core: &Ruleset,
    part: &RmgRuleset,
    settings: &Settings,
    seed: u32,
) -> Result<GeneratedMap, GenerateError> {
    generate(core, part, settings, seed, &mut NoTrace)
}
