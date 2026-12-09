//! `meeting`: the meeting's exchange screen drawn from the engine's view as it opens (E24 M6 T4b1,
//! `docs/epics/E24-design-m6.md` §6.16), for its recordings (`h3map.py meeting`, the runbook's
//! "The meeting"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero `--hero <k>` stepped by one tile (`--step`, the engine's
//! `MoveHero`, `crate::army::stepped`) onto another of Red's heroes, the meeting's screen laid out
//! from Red's view (`h3_map_view::meeting::of` and `layout`, in Red's colours; the map a SoD map,
//! as the situations' writer writes them), drawn alone in the original's profile: its box printed
//! (`box <x> <y> <width> <height>`) and the facts it shows, a line per side (`left` the visitor,
//! `right` the visited: `<side> hero <id> primary <four> morale <m> luck <l> mana <points>
//! experience <n> worn <p>:<frame> ... backpack <frames> ...`). The mouse moved over it first
//! (`--input hover:<x>,<y>`, a point on the screen, in order: `h3_map_view::meeting::Open::moved`),
//! the status line's text printed after the facts (`status <text>`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::hero::Portraits;
use h3_map_view::meeting::{self, Open};
use h3_map_view::scene::{Draw, Scene};
use h3_render::Bugs;

use crate::army::{step, stepped};
use crate::creature::begin;
use crate::files;

/// The command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The situation (`clients/map/meeting/<id>.toml`).
    pub file: PathBuf,
    /// Red's visiting hero, by its place among Red's heroes in the situation (0 the first).
    pub hero: usize,
    /// The visitor stepped by one tile that way onto the visited hero (the engine's `MoveHero`).
    pub step: [i8; 2],
    /// The installation (the archives, the text tables).
    pub install: PathBuf,
    /// The map client's data folder (the layouts and tables).
    pub map: PathBuf,
    /// The repository's packs.
    pub packs: PathBuf,
    /// The picture written.
    pub out: PathBuf,
    /// The mouse moved to these points in order (`--input hover:<x>,<y>`).
    pub inputs: Vec<[i32; 2]>,
}

/// A mouse move (`hover:<x>,<y>`).
fn hover(text: &str) -> Option<[i32; 2]> {
    let (x, y) = text.strip_prefix("hover:")?.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--input
    /// hover:<x>,<y>]... [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut hero, mut step_by, mut inputs) = (None, 0, None, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("meeting: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("meeting: `--hero {value}` is no number"))?;
                }
                "--step" => step_by = Some(step(value)?),
                "--input" => inputs.push(
                    hover(value)
                        .ok_or_else(|| format!("meeting: `--input {value}` is no input"))?,
                ),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("meeting: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("meeting: which situation?")?,
            hero,
            step: step_by.ok_or("meeting: --step is required")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("meeting: --out is required")?,
            inputs,
        })
    }
}

/// Runs the command: what it printed, or the failure.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("meeting: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The facts the screen shows of `meeting`, a line per side.
fn facts(meeting: &meeting::Meeting) -> Vec<String> {
    ["left", "right"]
        .into_iter()
        .zip(&meeting.heroes)
        .map(|(side, screen)| {
            let worn: Vec<String> = screen
                .worn
                .iter()
                .enumerate()
                .filter_map(|(p, f)| f.map(|f| format!("{p}:{f}")))
                .collect();
            let backpack: Vec<String> = screen.backpack.iter().map(u32::to_string).collect();
            let p = screen.primary;
            format!(
                "{side} hero {} primary {} {} {} {} morale {} luck {} mana {} experience {} worn \
                 {} backpack {}",
                screen.hero,
                p[0],
                p[1],
                p[2],
                p[3],
                screen.morale,
                screen.luck,
                screen.mana[0],
                screen.experience,
                worn.join(" "),
                backpack.join(" "),
            )
        })
        .collect()
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    stepped(&mut begun, options.step)?;
    let layout = files::load_layout(&options.map)?;
    let map_tables = files::load_tables(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let sources = Sources {
        manifest: &begun.manifest,
        rules: &begun.rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let portraits = Portraits {
        large: &map_tables.map.status.portraits,
        small: &map_tables.map.lists.portraits,
    };
    let shown = meeting::of(&sources, &begun.view, (&layout.hero, portraits)).ok_or_else(|| {
        format!(
            "no meeting after the step: {:?}",
            begun.view.decision.as_ref()
        )
    })?;
    let mut lines = facts(&shown);
    // Red's colours, the viewer's (the situations' human); the situations' maps are SoD's.
    let window = meeting::layout(&layout.meeting, &shown, (0, true), &catalogue);
    let mut open = Open::new(window, shown, &catalogue);
    for &point in &options.inputs {
        open.moved(point, &catalogue);
    }
    for [x, y, w, h] in open.boxes() {
        lines.push(format!("box {x} {y} {w} {h}"));
    }
    lines.push(format!("status {}", open.status()));
    let bugs = Bugs::Original;
    let scene = Scene {
        draws: open
            .draws(&layout.player_palette)
            .into_iter()
            .map(Draw::Dialog)
            .collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs,
    };
    let mut batch = Batch::default();
    for name in batch::names(&scene) {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some() || batch.font(&name).is_some() {
            continue;
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())?;
    }
    let screen = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    write_png(&options.out, &h3_render::png::encode(&screen))?;
    Ok(lines)
}

fn write_png(out: &Path, png: &[u8]) -> Result<(), String> {
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(out, png).map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_options_parse() {
        let o = Options::parse(&args(
            "s.toml --step right --out o.png --hero 1 --input hover:100,20 --install i --map m \
             --packs p --input hover:-3,4",
        ))
        .unwrap();
        assert_eq!(
            (
                o.file, o.hero, o.step, o.install, o.map, o.packs, o.out, o.inputs
            ),
            (
                PathBuf::from("s.toml"),
                1,
                [1, 0],
                PathBuf::from("i"),
                PathBuf::from("m"),
                PathBuf::from("p"),
                PathBuf::from("o.png"),
                vec![[100, 20], [-3, 4]]
            )
        );
        for wrong in ["click:1,2", "hover", "hover:1", "hover:x,2", "hover:1,y"] {
            assert!(
                Options::parse(&args(&format!(
                    "s.toml --step up --out o.png --input {wrong}"
                )))
                .is_err()
            );
        }
        assert!(Options::parse(&args("s.toml --out o.png")).is_err());
        assert!(Options::parse(&args("--step up --out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --step up")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out o.png --hero x")).is_err());
        assert!(Options::parse(&args("s.toml --step x --out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out o.png --wrong 1")).is_err());
        assert!(Options::parse(&args("s.toml --step up --out")).is_err());
    }
}
