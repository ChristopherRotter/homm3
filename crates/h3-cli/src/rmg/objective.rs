//! The objective generator on the command line (E30 T2e; ADR-0032 points 7 to 9): the options of
//! `h3 rmg generate` and `h3 rmg bench` that ask for it, resolved for the map, and what is printed
//! of it: its version, the resolved values as these options again, the report.
//!
//! Any of these options turns it on. `--preset` takes a pack's preset
//! (`<packs-dir>/<id>/rmg-presets.toml`), its values for the map's size and the profile's rules, and the
//! others override them. Without one, a weight not given is 0, nothing is bounded, every map is meant to
//! have the original's mean sea, gates get no room, one attempt is made and its map kept as first drawn,
//! the obstacles are left to chance as the original leaves them, the finished map is judged as
//! [`Fairness`] does by default, and `--work` and `--tries` are needed: nothing else says how long the
//! search may take.
//!
//! - `--template`: a template's name, its words with one space between; `name#k`, the k-th of that
//!   name from 1 (two are both named 6LM10); or its index in the part's table, `41` or `#41`.
//! - `--weight name=n,…` and `--bound name=n|none,…`: per objective, the layout's
//!   ([`LayoutObjective`]) or the finished map's balance's ([`BalanceObjective`]), each as often as
//!   wanted, a later value over an earlier one. A map above a bound of the balance is made again.
//! - `--judge name=n,…`: how the balance is judged: `horizon`, `contest`, `basics` and `apart` in days,
//!   `day` in movement points, `boats=1` or `0`, `mines` (seven of them, wood, mercury, ore, sulfur,
//!   crystal, gems, gold) and `armies` (five) with `/` between ([`Fairness`]).
//! - `--sea [chance:][least-]n`: the sea's target; the chance that a map is meant to have one, else to be
//!   dry; the least of the targets it draws its own from. Without a chance every map is meant to have a
//!   sea and without a least one it is the target itself, whatever the preset says. Two of them with a
//!   comma between are normal water's and islands', one is both's.
//! - `--gate-room n`: the cells two connected zones on two levels get one above the other for a gate.
//! - `--passages hold|chance`: whether the obstacles are planned so that no guard between two zones
//!   can be walked round.
//! - `--moves n`: how often the search over the finished map's obstacles moves some near a guard,
//!   each time to stay if the balance is fairer for it; 0 without a preset.
//! - `--attempts n`: whole maps, each with the work and the tries, made at most until one passes the
//!   gates (every player has a start, no bound of the balance is missed, the look is within its limit).
//! - `--redraws n`: how often an attempt makes the map again on its layout, from the towns on; the
//!   fairest is kept, one a gate refuses only if they refuse them all.
//! - `--recounts n`: how often an attempt then counts one guard in six again, as the original draws
//!   their counts, and keeps the counts that make the map fairer.
//! - `--look n|none`: the farthest the map may be from the look of the original's (0 an ordinary one of
//!   them, 1000 what one in twenty of them is beyond, 10000 the worst), judged by the packs'
//!   `rmg-look.toml`, the last pack's that has one.
//!
//! Bounds, targets and the chance are in ten-thousandths, as in the presets' file; the report is in
//! per cent.

use std::fmt::Write as _;

use h3_content::Ruleset;
use h3_rmg::{
    AIMS, BalanceObjective, COST_WHOLE, Fairness, FinishedReport, GenerateError, LayoutObjective,
    LayoutReport, Objectives, RMG_OBJECTIVE_VERSION, RmgRuleset, SEA_TARGETS, Settings,
};

use super::{Args, GenerateOptions, pack_texts};

/// The options that ask for the objective generator.
pub(super) const OPTIONS: [&str; 15] = [
    "preset",
    "template",
    "weight",
    "bound",
    "sea",
    "gate-room",
    "passages",
    "moves",
    "work",
    "tries",
    "attempts",
    "redraws",
    "recounts",
    "judge",
    "look",
];

/// The chance of a sea on every map.
const SURE: u16 = 10_000;

/// What the options ask of the objective generator, before the packs are read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ObjectiveOptions {
    preset: Option<String>,
    template: Option<String>,
    /// By the objective's place in [`names`], in the order given.
    weights: Vec<(usize, u16)>,
    bounds: Vec<(usize, Option<u16>)>,
    /// The chance of a sea, its least target and its targets.
    sea: Option<[[u16; 2]; 3]>,
    gate_room: Option<u16>,
    /// Whether the passages hold.
    passages: Option<bool>,
    /// The search's moves over the finished map's obstacles.
    moves: Option<u16>,
    work: Option<u64>,
    tries: Option<u8>,
    attempts: Option<u8>,
    redraws: Option<u8>,
    recounts: Option<u16>,
    /// The balance's numbers by their names, in the order given.
    judge: Vec<(String, Vec<u32>)>,
    /// The look's limit, or none at all.
    look: Option<Option<u16>>,
}

impl ObjectiveOptions {
    /// The arguments' objective options; none without any, when the original's generator runs.
    pub(super) fn parse(args: &Args) -> Result<Option<Self>, String> {
        if OPTIONS.iter().all(|name| args.get(name).is_none()) {
            return Ok(None);
        }
        let number = |name: &str| args.get(name).map(|_| args.number(name, 0)).transpose();
        Ok(Some(Self {
            preset: args.get("preset").map(str::to_owned),
            template: args.get("template").map(str::to_owned),
            weights: by_objective(args, "weight", |v| v.parse().ok())?,
            bounds: by_objective(args, "bound", |v| match v {
                "none" => Some(None),
                _ => v.parse().ok().map(Some),
            })?,
            sea: args.get("sea").map(sea).transpose()?,
            gate_room: args
                .get("gate-room")
                .map(|_| args.number("gate-room", 0))
                .transpose()?,
            passages: match args.get("passages") {
                Some("hold") => Some(true),
                Some("chance") => Some(false),
                Some(other) => return Err(format!("--passages: `{other}` is not hold or chance")),
                None => None,
            },
            moves: args
                .get("moves")
                .map(|_| args.number("moves", 0))
                .transpose()?,
            work: number("work")?,
            tries: args
                .get("tries")
                .map(|_| args.number("tries", 0))
                .transpose()?,
            attempts: args
                .get("attempts")
                .map(|_| args.number("attempts", 0))
                .transpose()?,
            redraws: args
                .get("redraws")
                .map(|_| args.number("redraws", 0))
                .transpose()?,
            recounts: args
                .get("recounts")
                .map(|_| args.number("recounts", 0))
                .transpose()?,
            judge: judge(args)?,
            look: match args.get("look") {
                Some("none") => Some(None),
                Some(_) => Some(Some(args.number("look", 0)?)),
                None => None,
            },
        }))
    }

    /// The configuration for a map of `settings`: the preset's for its size by the rules of `core`,
    /// then the values given. The generation checks the values ([`Objectives::check`]) and the template's fit.
    pub(super) fn resolve(
        &self,
        options: &GenerateOptions,
        (core, part): (&Ruleset, &RmgRuleset),
        settings: &Settings,
    ) -> Result<Objectives, String> {
        let mut out = match &self.preset {
            Some(key) => {
                let texts = pack_texts(options, "rmg-presets.toml")?;
                let packs: Vec<(&str, &str)> = texts
                    .iter()
                    .map(|(c, p)| (c.as_str(), p.as_str()))
                    .collect();
                let known = h3_pack_rmg::presets(&packs)
                    .map_err(|e| format!("{}: {e}", options.packs_dir.display()))?;
                let preset = known.iter().find(|p| p.key == *key).ok_or_else(|| {
                    let keys: Vec<&str> = known.iter().map(|p| p.key.as_str()).collect();
                    format!("--preset: no preset `{key}` (known: {})", keys.join(", "))
                })?;
                preset.objectives(core.quirks(), settings.size, settings.two_levels)
            }
            None => Objectives {
                template: None,
                weights: [0; AIMS],
                bounds: [None; AIMS],
                sea_chance: [SURE; 2],
                sea_least: SEA_TARGETS,
                sea: SEA_TARGETS,
                gate_room: 0,
                work: self.work.ok_or("--work is needed without --preset")?,
                tries: self.tries.ok_or("--tries is needed without --preset")?,
                attempts: 1,
                redraws: 0,
                recounts: 0,
                passages_hold: false,
                moves: 0,
                fairness: Fairness::of(settings.size),
                look: None,
            },
        };
        if let Some(asked) = &self.template {
            out.template = Some(template(part, asked)?);
        }
        // The layout's objectives come first.
        for &(k, weight) in &self.weights {
            match k.checked_sub(AIMS) {
                None => out.weights[k] = weight,
                Some(k) => out.fairness.weights[k] = weight.into(),
            }
        }
        for &(k, bound) in &self.bounds {
            match k.checked_sub(AIMS) {
                None => out.bounds[k] = bound,
                Some(k) => out.fairness.bounds[k] = bound,
            }
        }
        for (name, values) in &self.judge {
            judged(&mut out.fairness, name, values)?;
        }
        if let Some(sea) = self.sea {
            [out.sea_chance, out.sea_least, out.sea] = sea;
        }
        out.gate_room = self.gate_room.unwrap_or(out.gate_room);
        out.passages_hold = self.passages.unwrap_or(out.passages_hold);
        out.moves = self.moves.unwrap_or(out.moves);
        out.work = self.work.unwrap_or(out.work);
        out.tries = self.tries.unwrap_or(out.tries);
        out.attempts = self.attempts.unwrap_or(out.attempts);
        out.redraws = self.redraws.unwrap_or(out.redraws);
        out.recounts = self.recounts.unwrap_or(out.recounts);
        out.look = self.look.unwrap_or(out.look);
        Ok(out)
    }
}

/// Every objective's name: the layout's, then the balance's. None is in both.
fn names() -> Vec<&'static str> {
    let layout = LayoutObjective::ALL.map(LayoutObjective::name);
    [
        &layout[..],
        &BalanceObjective::ALL.map(BalanceObjective::name),
    ]
    .concat()
}

/// `--judge`'s numbers, by their names.
fn judge(args: &Args) -> Result<Vec<(String, Vec<u32>)>, String> {
    args.all("judge")
        .flat_map(|list| list.split(','))
        .map(|pair| {
            let (name, values) = (pair.split_once('='))
                .ok_or_else(|| format!("--judge: `{pair}` is not `name=number`"))?;
            let numbers: Option<Vec<u32>> = values.split('/').map(|v| v.parse().ok()).collect();
            let numbers =
                numbers.ok_or_else(|| format!("--judge: `{values}` is not a number in range"))?;
            Ok((name.to_owned(), numbers))
        })
        .collect()
}

/// Sets the number `name` of `fairness`.
fn judged(fairness: &mut Fairness, name: &str, values: &[u32]) -> Result<(), String> {
    let pace = &mut fairness.pace;
    let place: &mut [u32] = match name {
        "horizon" => std::slice::from_mut(&mut fairness.horizon),
        "contest" => std::slice::from_mut(&mut fairness.contest),
        "basics" => std::slice::from_mut(&mut fairness.basics),
        "apart" => std::slice::from_mut(&mut fairness.apart),
        "mines" => &mut fairness.mines,
        "day" => std::slice::from_mut(&mut pace.day),
        "armies" => &mut pace.beats,
        "boats" => {
            pace.boats = match values {
                [0] => false,
                [1] => true,
                _ => return Err("--judge: `boats` is 0 or 1".to_owned()),
            };
            return Ok(());
        }
        _ => {
            return Err(format!(
                "--judge: no number `{name}` (known: horizon, contest, basics, apart, mines, day, \
                 boats, armies)"
            ));
        }
    };
    if place.len() != values.len() {
        return Err(format!(
            "--judge: `{name}` takes {} numbers, not {}",
            place.len(),
            values.len()
        ));
    }
    place.copy_from_slice(values);
    Ok(())
}

/// The `name=value,…` lists of every `--<option>` given, in order, the names as their places.
fn by_objective<T>(
    args: &Args,
    option: &str,
    read: impl Fn(&str) -> Option<T>,
) -> Result<Vec<(usize, T)>, String> {
    args.all(option)
        .flat_map(|list| list.split(','))
        .map(|pair| {
            let (name, value) = (pair.split_once('='))
                .ok_or_else(|| format!("--{option}: `{pair}` is not `objective=value`"))?;
            let index = names().iter().position(|n| *n == name).ok_or_else(|| {
                let known = names().join(", ");
                format!("--{option}: no objective `{name}` (known: {known})")
            })?;
            let value = read(value)
                .ok_or_else(|| format!("--{option}: `{value}` is not a number in range"))?;
            Ok((index, value))
        })
        .collect()
}

/// `--sea`'s chances, least targets and targets, each with normal water and with islands.
fn sea(value: &str) -> Result<[[u16; 2]; 3], String> {
    let one = |text: &str| -> Option<[u16; 3]> {
        let (chance, targets) = match text.split_once(':') {
            Some((chance, targets)) => (chance.parse().ok()?, targets),
            None => (SURE, text),
        };
        let (least, target) = match targets.split_once('-') {
            Some((least, target)) => (Some(least.parse().ok()?), target),
            None => (None, targets),
        };
        let target = target.parse().ok()?;
        Some([chance, least.unwrap_or(target), target])
    };
    let each: Option<Vec<[u16; 3]>> = value.split(',').map(one).collect();
    let (normal, islands) = match each.as_deref() {
        Some(&[both]) => (both, both),
        Some(&[normal, islands]) => (normal, islands),
        _ => {
            return Err(format!(
                "--sea: `{value}` is neither a target nor normal water's and islands' with a comma \
                 between, each with or without a `chance:` and a `least-` before it"
            ));
        }
    };
    Ok([0, 1, 2].map(|k| [normal[k], islands[k]]))
}

/// The index in `part`'s table of the template `asked` for (the forms in the module's docs).
fn template(part: &RmgRuleset, asked: &str) -> Result<u16, String> {
    let all = part.templates();
    let number = |text: &str| text.parse::<usize>().ok();
    let found = if let Some(index) = number(asked.strip_prefix('#').unwrap_or(asked)) {
        Some(index).filter(|&index| index < all.len())
    } else {
        let of = |name: &str| -> Vec<usize> {
            let name = words(name);
            let named = all.iter().enumerate();
            let named = named.filter(|(_, t)| words(&t.name) == name);
            named.map(|(k, _)| k).collect()
        };
        match of(asked)[..] {
            [only] => Some(only),
            [] => asked.rsplit_once('#').and_then(|(name, k)| {
                let k = number(k)?.checked_sub(1)?;
                of(name).get(k).copied()
            }),
            ref several => {
                let each: Vec<String> = (several.iter().zip(1..))
                    .map(|(index, k)| format!("`{asked}#{k}` (index {index})"))
                    .collect();
                return Err(format!(
                    "--template: {} templates are named `{asked}`: {}",
                    several.len(),
                    each.join(", ")
                ));
            }
        }
    };
    found
        .and_then(|index| u16::try_from(index).ok())
        .ok_or_else(|| format!("--template: no template `{asked}`"))
}

/// A template's name on one line: some of the table's have a line break ("Ready or Not").
fn words(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A generation's error for the user: a named template the settings refuse by its name.
pub(super) fn refusal(part: &RmgRuleset, error: &GenerateError) -> String {
    match error {
        GenerateError::TemplateNotKept { template } => {
            let named = part.templates().get(usize::from(*template));
            format!(
                "--template: `{}` (index {template}) does not fit the settings",
                named.map_or(String::new(), |t| words(&t.name))
            )
        }
        e => format!("the generation: {e}"),
    }
}

/// The provenance's line of the generator's version (ADR-0032 point 8).
pub(super) fn version_line() -> String {
    format!("objective:  {RMG_OBJECTIVE_VERSION}\n")
}

/// The provenance's line of the resolved values, as these options: with the settings' line and the
/// seed they give the same map, whatever becomes of the preset.
pub(super) fn options_line(o: &Objectives) -> String {
    let list = |values: Vec<(LayoutObjective, u16)>| {
        let each = values.iter().map(|(o, v)| format!("{}={v}", o.name()));
        each.collect::<Vec<_>>().join(",")
    };
    let all = || LayoutObjective::ALL.into_iter();
    let weights = all().zip(o.weights).filter(|&(_, w)| w > 0).collect();
    let bounds: Vec<_> = all()
        .zip(o.bounds)
        .filter_map(|(aim, bound)| Some((aim, bound?)))
        .collect();
    let mut out = format!("objectives: --weight {}", list(weights));
    if !bounds.is_empty() {
        let _ = write!(out, " --bound {}", list(bounds));
    }
    for (water, before) in [" --sea ", ","].into_iter().enumerate() {
        out.push_str(before);
        let [chance, least, target] = [o.sea_chance, o.sea_least, o.sea].map(|of| of[water]);
        if chance != SURE {
            let _ = write!(out, "{chance}:");
        }
        if least < target {
            let _ = write!(out, "{least}-");
        }
        let _ = write!(out, "{target}");
    }
    let _ = write!(
        out,
        " --gate-room {} --work {} --tries {} --attempts {} --redraws {} \
         --recounts {}",
        o.gate_room, o.work, o.tries, o.attempts, o.redraws, o.recounts
    );
    if o.passages_hold {
        out.push_str(" --passages hold");
    }
    if o.moves > 0 {
        let _ = write!(out, " --moves {}", o.moves);
    }
    if let Some(limit) = o.look {
        let _ = write!(out, " --look {limit}");
    }
    // By its index: the only form that needs no quotes in a shell for every template.
    if let Some(index) = o.template {
        let _ = write!(out, " --template {index}");
    }
    out.push('\n');
    out
}

/// The provenance's line of how the finished map is judged, as these options too: its bounds decide
/// which attempt is the map. What a step costs is the game's and no option's.
pub(super) fn fairness_line(f: &Fairness) -> String {
    let all = || BalanceObjective::ALL.into_iter();
    let each = |values: Vec<String>| values.join(",");
    let weights = all().zip(f.weights);
    let weights = weights.map(|(o, w)| format!("{}={w}", o.name())).collect();
    let bounds: Vec<String> = all()
        .zip(f.bounds)
        .filter_map(|(o, bound)| Some(format!("{}={}", o.name(), bound?)))
        .collect();
    let list = |values: &[u32]| {
        let each: Vec<String> = values.iter().map(u32::to_string).collect();
        each.join("/")
    };
    let mut out = format!("fairness:   --weight {}", each(weights));
    if !bounds.is_empty() {
        let _ = write!(out, " --bound {}", each(bounds));
    }
    let _ = writeln!(
        out,
        " --judge horizon={},contest={},basics={},apart={},mines={},day={},boats={},armies={}",
        f.horizon,
        f.contest,
        f.basics,
        f.apart,
        list(&f.mines),
        f.pace.day,
        u8::from(f.pace.boats),
        list(&f.pace.beats)
    );
    out
}

/// The report (ADR-0032 point 9): the kept try, its cost, then each objective's score with its
/// weight and bound, the sea's with what the map was meant to have. A missed bound is marked, no
/// error: the user decides.
pub(super) fn report_text(o: &Objectives, report: &LayoutReport) -> String {
    let percent = |score: u32| format!("{}.{:02} %", score / 100, score % 100);
    let whole = COST_WHOLE / 100;
    let bounds = o.bounds.iter().flatten().count();
    let mut out = format!(
        "layout:     try {} of {} ({} lost), cost {}.{:06} %",
        report.number + 1,
        o.tries,
        report.lost,
        report.cost / whole,
        report.cost % whole,
    );
    if bounds > 0 {
        let _ = write!(out, ", {} of {bounds} bounds missed", report.missed.len());
    }
    out.push('\n');
    for (k, aim) in LayoutObjective::ALL.into_iter().enumerate() {
        let measured = report.layout.get(aim);
        let score = match measured.of {
            0 => "-".to_owned(),
            _ => percent(measured.score()),
        };
        let _ = write!(out, "  {:<10} {score:>9}", aim.name());
        if o.weights[k] > 0 {
            let _ = write!(out, "  weight {}", o.weights[k]);
        }
        if let Some(bound) = o.bounds[k] {
            let _ = write!(out, "  bound {}", percent(bound.into()));
        }
        if let Some(missed) = report.missed.iter().find(|m| m.objective == aim) {
            let above = missed.score.saturating_sub(missed.bound.into());
            let _ = write!(out, "  MISSED by {}", percent(above));
        }
        match report.sea.filter(|_| aim == LayoutObjective::Sea) {
            None => {}
            Some(0) => out.push_str("  meant dry"),
            Some(target) => {
                let _ = write!(out, "  meant {}", percent(target.into()));
            }
        }
        out.push('\n');
    }
    out
}

/// The look's line: the kept map's score, the limit, the table it was judged by (a map made with
/// another table may be another attempt) and what is farthest from the original's maps, in standard
/// deviations of theirs. None where no limit or no table asked for it.
pub(super) fn look_text(part: &RmgRuleset, o: &Objectives, report: &FinishedReport) -> String {
    let Some(((look, limit), table)) = report.look.zip(o.look).zip(part.look()) else {
        return String::new();
    };
    let mut out = format!(
        "look:       {} of at most {limit}, table {:#018x}",
        look.score,
        table.content_hash()
    );
    let above = look.score.saturating_sub(limit.into());
    if above > 0 {
        let _ = write!(out, ", MISSED by {above}");
    }
    out.push('\n');
    for far in look.farthest.into_iter().flatten() {
        let level = ["surface", "underground"][far.level.min(1)];
        let name = far.statistic.name();
        let _ = match far.place {
            Some(place) => {
                let sign = if place < 0 { '-' } else { '+' };
                let place = place.unsigned_abs();
                let (whole, tenth) = (place / 1_000, place % 1_000 / 100);
                writeln!(out, "  {name:<16} {sign}{whole}.{tenth}  {level}")
            }
            None => writeln!(out, "  {name:<16} none  {level}"),
        };
    }
    out
}
