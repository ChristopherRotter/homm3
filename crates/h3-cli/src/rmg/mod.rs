//! `h3 rmg …`: the map generator's commands (E14 T7d2, decision 35; ADR-0029 point 7). The binary
//! hands them everything after `rmg`; they parse their own arguments.
//!
//! ```text
//! h3 rmg generate --out <file.h3m> [--packs-dir packs] [--packs base,ab,sod]
//!                 [--profile base:faithful] [--seed N] [--choices-seed N] [--size s|m|l|xl]
//!                 [--levels 1|2] [--humans C,…|none] [--towns T|random,…] [--players N|random]
//!                 [--teams N|random] [--computers N|random] [--computer-teams N|random]
//!                 [--water none|normal|islands|random] [--monsters weak|normal|strong|random]
//!                 [--format roe|ab|sod]
//!                 [--preset pack:name] [--template name|name#k|index] [--weight objective=n,…]
//!                 [--bound objective=n|none,…] [--sea [chance:][least-]n,…] [--gate-room N]
//!                 [--work N] [--tries N] [--attempts N] [--redraws N] [--recounts N]
//!                 [--passages hold|chance] [--moves N]
//!                 [--judge name=n,…] [--look N|none] [--measure balance]
//! h3 rmg bench [--maps N] [generate's options but --out]
//! h3 rmg games --out <folder> …      (games on generated maps: `games`)
//! ```
//!
//! `generate` compiles the packs' core and rmg parts with the profile (`<packs-dir>/<id>/core.toml`
//! and, where it exists, `<id>/rmg.toml`), resolves the tab's Random choices from a stream seeded
//! with `--choices-seed` (the seed by default; RMG-SET-001: the original's is the game's state,
//! which no port reproduces), generates with `--seed` (the original's `srand`), writes the map
//! gzipped to `--out` and prints its provenance: the template, the generator's version, the part's
//! and core's hashes, the profile, the settings as this command's options (a run with them and the
//! seed gives the same map) and the seed. `h3 adventure run --map <file.h3m>` plays it: the game
//! reads the bytes as any map file (ADR-0029 point 2). `--humans` names the human colours by index
//! (0 red to 7 pink), `--towns` each colour's town type in colour order (0 Castle to 8 Conflux, or
//! `random`; fewer than eight leave the rest random). The defaults: size `m`, one level, red human,
//! every town random, the players and computers random, no teams, normal water and monsters, SoD.
//!
//! The options from `--preset` to `--judge`, any of them, ask for the objective generator (E30,
//! ADR-0032; [`objective`]): `--preset sod:default` alone will do. The provenance then names its version
//! and the resolved values too, and the layout kept and the finished map are reported ([`finished`]).
//! `--measure balance` reports the balance of an original's map as well, which it does not change.
//!
//! `bench` (E14 T7e, the lane's bench workload `benches/rmg/`) compiles the packs once and
//! generates `--maps` maps (1 by default) of the same choices, the k-th (from 0) with the seed
//! plus k and its Random choices from the choices seed plus k, writing nothing; it prints each
//! map's seed, template and time and the generations' total ([`bench::generation`] is the
//! workload's counted function).
// The CLI is an adapter: it reads and writes files.
#![allow(clippy::disallowed_types, clippy::disallowed_methods)]

use std::path::PathBuf;

use h3_content::Ruleset;
use h3_pack_rmg::PackTexts;
use h3_rmg::{
    BalanceMeasure, BalanceReport, Choices, CrtRand, Fairness, FinishedReport, Generator,
    LayoutReport, MapFormat, MapSize, Monsters, NoTrace, RMG_GENERATOR_VERSION,
    RMG_RULESET_HASH_VERSION, RmgRuleset, Settings, Thicket, Water, generate as generate_map,
    resolve_random,
};

pub mod bench;
mod finished;
pub mod games;
pub mod objective;
#[cfg(test)]
mod tests;
mod twin;
mod verdict;

use objective::ObjectiveOptions;

/// The generator commands' usage.
pub const USAGE: &str = "usage:
  h3 rmg generate --out <file.h3m> [--packs-dir packs] [--packs base,ab,sod]
                  [--profile base:faithful] [--seed N] [--choices-seed N] [--size s|m|l|xl]
                  [--levels 1|2] [--humans C,…|none] [--towns T|random,…] [--players N|random]
                  [--teams N|random] [--computers N|random] [--computer-teams N|random]
                  [--water none|normal|islands|random] [--monsters weak|normal|strong|random]
                  [--format roe|ab|sod]
                  [--preset pack:name] [--template name|name#k|index] [--weight objective=n,…]
                  [--bound objective=n|none,…] [--sea [chance:][least-]n,…] [--gate-room N]
                  [--work N] [--tries N] [--attempts N] [--redraws N] [--recounts N]
                  [--passages hold|chance] [--moves N]
                  [--judge name=n,…] [--look N|none] [--measure balance]
  h3 rmg bench [--maps N] [generate's options but --out]
  h3 rmg games --out <folder> [--generators original,sod:default,sod:default/0+0] [--maps N]
                  [--games N] [--first-game N] [--days 112] [--difficulty 0..4] [--threads 2]
                  [--hang-s 1800] [--seed N] [--size s|m|l|xl] [--levels 1|2]
                  [--water none|normal|islands|random] [--same-town true] [--twin first|last]
                  [--packs-dir packs] [--packs base,ab,sod] [--profile base:faithful]
  h3 rmg games --rows|--summary <folder>
  h3 rmg games --judge <folder>[,<folder>…]";

/// The options `generate` takes besides the objective generator's ([`objective`]).
const OPTIONS: [&str; 17] = [
    "out",
    "packs-dir",
    "packs",
    "profile",
    "seed",
    "choices-seed",
    "size",
    "levels",
    "humans",
    "towns",
    "players",
    "teams",
    "computers",
    "computer-teams",
    "water",
    "monsters",
    "format",
];

/// Parsed arguments: `--name value` options.
struct Args {
    options: Vec<(String, String)>,
}

impl Args {
    fn parse(raw: &[String]) -> Result<Self, String> {
        let mut options = Vec::new();
        let mut it = raw.iter();
        while let Some(a) = it.next() {
            let name = a
                .strip_prefix("--")
                .ok_or_else(|| format!("unexpected argument `{a}`"))?;
            let value = it.next().ok_or_else(|| format!("--{name} needs a value"))?;
            options.push((name.to_owned(), value.clone()));
        }
        Ok(Self { options })
    }

    fn check(&self, known: &[&str]) -> Result<(), String> {
        match self
            .options
            .iter()
            .find(|(n, _)| !known.contains(&n.as_str()))
        {
            Some((n, _)) => Err(format!("unknown option --{n}")),
            None => Ok(()),
        }
    }

    fn get(&self, name: &str) -> Option<&str> {
        self.options
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Every value of an option given several times, in order.
    fn all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a str> {
        (self.options.iter()).filter_map(move |(n, v)| (n == name).then_some(v.as_str()))
    }

    fn number<T: std::str::FromStr>(&self, name: &str, default: T) -> Result<T, String> {
        self.get(name).map_or(Ok(default), |v| {
            v.parse()
                .map_err(|_| format!("--{name}: `{v}` is not a number in range"))
        })
    }

    /// A count or `random` (`None`).
    fn count(&self, name: &str, default: Option<u8>) -> Result<Option<u8>, String> {
        match self.get(name) {
            None => Ok(default),
            Some("random") => Ok(None),
            Some(v) => v
                .parse()
                .map(Some)
                .map_err(|_| format!("--{name}: `{v}` is neither a count nor `random`")),
        }
    }
}

/// What [`generate`] makes.
#[derive(Debug, Clone)]
pub struct GenerateOptions {
    /// The packs' directory.
    pub packs_dir: PathBuf,
    /// The packs, in load order.
    pub packs: Vec<String>,
    /// The profile key.
    pub profile: String,
    /// The generator's seed (the original's `srand`).
    pub seed: u32,
    /// The seed of the stream the tab's Random choices are drawn from (RMG-SET-001).
    pub choices_seed: u32,
    /// The tab's choices.
    pub choices: Choices,
}

/// A generated map: its file and its provenance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// The drawn template's name.
    pub template: String,
    /// The map's settings, the tab's Random choices resolved (water's Random as given: the
    /// generation draws it).
    pub settings: Settings,
    /// The uncompressed `.h3m`'s length.
    pub bytes: usize,
    /// The map file: the `.h3m` gzipped.
    pub file: Vec<u8>,
    /// The provenance, one `name: value` line each (ADR-0029 point 7), with the objective
    /// generator its report's lines at the end (ADR-0032 points 8 and 9).
    pub provenance: String,
    /// The objective generator's report of its layout; none by the original's.
    pub report: Option<LayoutReport>,
    /// Its report of the finished map; none by the original's.
    pub finished: Option<FinishedReport>,
    /// What was asked of an objective map's obstacles.
    pub thicket: Option<Thicket>,
}

/// Runs `h3 rmg <command> …` with everything after `rmg`.
///
/// # Errors
///
/// A message for the user.
pub fn main(raw: &[String]) -> Result<(), String> {
    let Some((command, rest)) = raw.split_first() else {
        return Err(USAGE.to_owned());
    };
    match command.as_str() {
        "generate" => {
            let args = Args::parse(rest)?;
            let (out, options, objective) = generate_options(&args)?;
            let measure = match args.get("measure") {
                None => false,
                Some("balance") => true,
                Some(other) => return Err(format!("--measure: `{other}` is not `balance`")),
            };
            let generated = generate_measured(&options, objective.as_ref(), measure)?;
            std::fs::write(&out, &generated.file).map_err(|e| format!("{}: {e}", out.display()))?;
            print!("map:        {}\n{}", out.display(), generated.provenance);
            Ok(())
        }
        "bench" => {
            let args = Args::parse(rest)?;
            args.check(&[&OPTIONS[1..], &objective::OPTIONS, &["maps"]].concat())?;
            let maps = args.number("maps", 1)?;
            let objective = ObjectiveOptions::parse(&args)?;
            print!(
                "{}",
                bench::run(&options(&args)?, objective.as_ref(), maps)?
            );
            Ok(())
        }
        "games" => games::main(&Args::parse(rest)?),
        _ => Err(format!("unknown rmg command `{command}`\n{USAGE}")),
    }
}

/// The output path and the options of `generate`'s arguments, the objective generator's apart.
fn generate_options(
    args: &Args,
) -> Result<(PathBuf, GenerateOptions, Option<ObjectiveOptions>), String> {
    args.check(&[&OPTIONS[..], &objective::OPTIONS, &["measure"]].concat())?;
    let out = PathBuf::from(args.get("out").ok_or("--out is required")?);
    Ok((out, options(args)?, ObjectiveOptions::parse(args)?))
}

/// `generate`'s options but `--out` (`bench` takes them too).
fn options(args: &Args) -> Result<GenerateOptions, String> {
    let seed = args.number("seed", 0)?;
    Ok(GenerateOptions {
        packs_dir: PathBuf::from(args.get("packs-dir").unwrap_or("packs")),
        packs: args
            .get("packs")
            .unwrap_or("base,ab,sod")
            .split(',')
            .map(str::to_owned)
            .collect(),
        profile: args.get("profile").unwrap_or("base:faithful").to_owned(),
        seed,
        choices_seed: args.number("choices-seed", seed)?,
        choices: choices(args)?,
    })
}

/// The tab's choices of the arguments (the defaults in the module's docs).
fn choices(args: &Args) -> Result<Choices, String> {
    let size = match args.get("size").unwrap_or("m") {
        "s" => MapSize::Small,
        "m" => MapSize::Medium,
        "l" => MapSize::Large,
        "xl" => MapSize::ExtraLarge,
        other => return Err(format!("--size: `{other}` is not s, m, l or xl")),
    };
    let two_levels = match args.get("levels").unwrap_or("1") {
        "1" => false,
        "2" => true,
        other => return Err(format!("--levels: `{other}` is not 1 or 2")),
    };
    let mut humans = [false; 8];
    match args.get("humans").unwrap_or("0") {
        "none" => {}
        list => {
            for colour in list.split(',') {
                let index: usize = colour
                    .parse()
                    .ok()
                    .filter(|&c| c < 8)
                    .ok_or_else(|| format!("--humans: `{colour}` is not a colour 0 to 7"))?;
                humans[index] = true;
            }
        }
    }
    let mut towns = [None; 8];
    if let Some(list) = args.get("towns") {
        let entries: Vec<&str> = list.split(',').collect();
        if entries.len() > 8 {
            return Err(format!("--towns: {} entries for 8 colours", entries.len()));
        }
        for (town, entry) in towns.iter_mut().zip(entries) {
            *town = match entry {
                "random" => None,
                t => Some(t.parse().ok().filter(|&t| t <= 8).ok_or_else(|| {
                    format!("--towns: `{t}` is neither a town type 0 to 8 nor `random`")
                })?),
            };
        }
    }
    let water = match args.get("water").unwrap_or("normal") {
        "none" => Water::None,
        "normal" => Water::Normal,
        "islands" => Water::Islands,
        "random" => Water::Random,
        other => {
            return Err(format!(
                "--water: `{other}` is not none, normal, islands or random"
            ));
        }
    };
    let monsters = match args.get("monsters").unwrap_or("normal") {
        "weak" => Some(Monsters::Weak),
        "normal" => Some(Monsters::Normal),
        "strong" => Some(Monsters::Strong),
        "random" => None,
        other => {
            return Err(format!(
                "--monsters: `{other}` is not weak, normal, strong or random"
            ));
        }
    };
    let format = match args.get("format").unwrap_or("sod") {
        "roe" => MapFormat::RoE,
        "ab" => MapFormat::AB,
        "sod" => MapFormat::SoD,
        other => return Err(format!("--format: `{other}` is not roe, ab or sod")),
    };
    Ok(Choices {
        size,
        two_levels,
        humans,
        towns,
        players: args.count("players", None)?,
        teams: args.count("teams", Some(0))?,
        computers: args.count("computers", None)?,
        computer_teams: args.count("computer-teams", Some(0))?,
        water,
        monsters,
        format,
    })
}

/// Generates the map `options` describe by the original's generator and writes it (gzipped, as the
/// game's files are), with its provenance.
///
/// # Errors
///
/// [`generate_with`]'s.
pub fn generate(options: &GenerateOptions) -> Result<Generated, String> {
    generate_with(options, None)
}

/// [`generate`], by the objective generator where `objective` asks for it.
///
/// # Errors
///
/// An unreadable pack file, the packs' compile error, the choices' or settings' refusal
/// ([`h3_rmg::SettingsError`]), an unknown preset or template, the generation's or the writer's
/// error.
pub fn generate_with(
    options: &GenerateOptions,
    objective: Option<&ObjectiveOptions>,
) -> Result<Generated, String> {
    generate_measured(options, objective, false)
}

/// [`generate_with`], an original's map's balance in the provenance too if `measure`: as
/// [`Fairness`] judges by default. An objective map's is always there.
///
/// # Errors
///
/// [`generate_with`]'s.
pub fn generate_measured(
    options: &GenerateOptions,
    objective: Option<&ObjectiveOptions>,
    measure: bool,
) -> Result<Generated, String> {
    let (core, part) = compile(options)?;
    let settings = resolved(options, objective, (&core, &part), 0)?;
    let map = generate_map(&core, &part, &settings, options.seed, &mut NoTrace)
        .map_err(|e| objective::refusal(&part, &e))?;
    let bytes =
        h3_map::generated::write(&map, &core, &part).map_err(|e| format!("the writer: {e}"))?;
    // The objective generator's lines; the original's provenance has none.
    let (version, objectives) = match &settings.generator {
        Generator::Original => (String::new(), String::new()),
        Generator::Objective(o) => (
            objective::version_line(),
            objective::options_line(o) + &objective::fairness_line(&o.fairness),
        ),
    };
    let mut provenance = format!(
        "template:   {}\ngenerator:  {RMG_GENERATOR_VERSION} (rmg part {:#018x}, hash version \
         {RMG_RULESET_HASH_VERSION}; core {:#018x})\n{version}profile:    {}\nsettings:   {}\n\
         {objectives}seed:       {}\n",
        map.template_name,
        part.content_hash(),
        core.content_hash(),
        options.profile,
        options_text(&settings),
        options.seed,
    );
    if settings.water == Water::Random {
        provenance.push_str(&format!(
            "water:      {} (drawn)\n",
            water_text(map.settings.water)
        ));
    }
    provenance.push_str(&format!("bytes:      {} (uncompressed)\n", bytes.len()));
    if let (Generator::Objective(o), Some(report)) = (&settings.generator, &map.report) {
        provenance.push_str(&objective::report_text(o, report));
    }
    if let (Generator::Objective(o), Some(report)) = (&settings.generator, &map.finished) {
        provenance.push_str(&finished::report_text(o, report, map.thicket.as_ref()));
        provenance.push_str(&finished::thicket_text(o, map.thicket.as_ref()));
        provenance.push_str(&objective::look_text(&part, o, report));
    } else if measure {
        let fairness = Fairness::of(map.settings.size);
        let measure = BalanceMeasure::new(&map, &fairness);
        let total = measure.total(&fairness.weights);
        let balance = BalanceReport { measure, total };
        provenance.push_str(&finished::balance_text(&fairness, &balance));
    }
    Ok(Generated {
        template: map.template_name.clone(),
        settings,
        bytes: bytes.len(),
        file: h3_map::writer::gzip(&bytes),
        provenance,
        report: map.report,
        finished: map.finished,
        thicket: map.thicket,
    })
}

/// The settings of the `k`-th map of `options`' choices: the tab's Random choices drawn from the
/// choices seed plus `k`, then the generator `objective` asks for.
fn resolved(
    options: &GenerateOptions,
    objective: Option<&ObjectiveOptions>,
    packs: (&Ruleset, &RmgRuleset),
    k: u32,
) -> Result<Settings, String> {
    let mut choices = CrtRand::new(options.choices_seed.wrapping_add(k));
    let settings =
        resolve_random(&options.choices, &mut choices).map_err(|e| format!("the choices: {e}"))?;
    let generator = match objective {
        None => Generator::Original,
        Some(asked) => Generator::Objective(asked.resolve(options, packs, &settings)?),
    };
    Ok(Settings {
        generator,
        ..settings
    })
}

/// The core and rmg parts of `options`' packs (`<packs-dir>/<id>/core.toml` and, where it exists,
/// `<id>/rmg.toml`) with its profile.
///
/// # Errors
///
/// An invalid pack id, an unreadable pack file, the packs' compile error.
fn compile(options: &GenerateOptions) -> Result<(Ruleset, RmgRuleset), String> {
    let texts = pack_texts(options, "rmg.toml")?;
    let looks = pack_texts(options, "rmg-look.toml")?;
    let packs: Vec<PackTexts<'_>> = (texts.iter().zip(&looks))
        .map(|((core, rmg), (_, look))| PackTexts { core, rmg, look })
        .collect();
    h3_pack_rmg::compile_with_core(&packs, &options.profile)
        .map_err(|e| format!("{}: {e}", options.packs_dir.display()))
}

/// Per pack of `options` its `core.toml` and its file `name` (`""` for a pack without one).
///
/// # Errors
///
/// An invalid pack id, an unreadable file.
fn pack_texts(options: &GenerateOptions, name: &str) -> Result<Vec<(String, String)>, String> {
    let mut texts = Vec::new();
    for id in &options.packs {
        h3_content::ContentKey::new(id, "pack").map_err(|_| format!("invalid pack id `{id}`"))?;
        let dir = options.packs_dir.join(id);
        let read = |name: &str| {
            let path = dir.join(name);
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
        };
        let text = if dir.join(name).is_file() {
            read(name)?
        } else {
            String::new()
        };
        texts.push((read("core.toml")?, text));
    }
    Ok(texts)
}

/// `settings` as `generate`'s options: with the same seed they give the same map.
fn options_text(settings: &Settings) -> String {
    let size = match settings.size {
        MapSize::Small => "s",
        MapSize::Medium => "m",
        MapSize::Large => "l",
        MapSize::ExtraLarge => "xl",
    };
    let humans: Vec<String> = (0..8)
        .filter(|&c| settings.humans[c])
        .map(|c| c.to_string())
        .collect();
    let humans = if humans.is_empty() {
        "none".to_owned()
    } else {
        humans.join(",")
    };
    let towns: Vec<String> = settings
        .towns
        .iter()
        .map(|t| t.map_or_else(|| "random".to_owned(), |t| t.to_string()))
        .collect();
    let monsters = match settings.monsters {
        Monsters::Weak => "weak",
        Monsters::Normal => "normal",
        Monsters::Strong => "strong",
    };
    let format = match settings.format {
        MapFormat::RoE => "roe",
        MapFormat::AB => "ab",
        MapFormat::SoD => "sod",
    };
    format!(
        "--size {size} --levels {} --humans {humans} --towns {} --players {} --teams {} \
         --computers {} --computer-teams {} --water {} --monsters {monsters} --format {format}",
        1 + u8::from(settings.two_levels),
        towns.join(","),
        settings.players,
        settings.teams,
        settings.computers,
        settings.computer_teams,
        water_text(settings.water),
    )
}

const fn water_text(water: Water) -> &'static str {
    match water {
        Water::None => "none",
        Water::Normal => "normal",
        Water::Islands => "islands",
        Water::Random => "random",
    }
}
