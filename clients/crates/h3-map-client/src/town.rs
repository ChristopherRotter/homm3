//! `town`: the town screen's view drawn at a still of the original's (E24 M7 T2a,
//! `docs/epics/E24-design-m7.md` §7.1, §7.2), for the comparison with the recorded stills
//! (`h3map.py drawn`, the runbook's "The town screen's stills"): a kept live part
//! (`clients/map/town/kept/<id>.toml`) read for its town's faction, its buildings standing and
//! ever built and its moment; the view loaded from the town tables (`<map>/town/base.toml`,
//! `ab.toml`) and the archives' DEFs (`h3_map_view::town::View`), its pieces checked against the
//! ones the original held (their order, places, shown flags, frame counts and counters before the
//! still's step, the counters after it: a difference is a failure), and the still's step drawn on
//! a black screen, the panel left undrawn (T2b's). *Provisional* (the agent's): the command's
//! form.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::town::{Buildings, Table, View, step_index};
use h3_render::Bugs;
use serde::Deserialize;

use crate::files;

/// The town tables, dependencies first (`<map>/town/<id>.toml`).
const TABLES: [&str; 2] = ["base", "ab"];

/// The screen's size.
const SCREEN: [u32; 2] = [800, 600];

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    kept: PathBuf,
    install: PathBuf,
    map: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<kept.toml> --out <png> [--install <dir>] [--map <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut kept, mut install, mut map, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && kept.is_none() {
                kept = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("town: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("town: unexpected `{other}`")),
            }
        }
        Ok(Self {
            kept: kept.ok_or("town: which kept live part?")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            out: out.ok_or("town: --out is required")?,
        })
    }
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match draw(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("town: {message}");
            ExitCode::FAILURE
        }
    }
}

/// What the command reads of a kept live part (`h3map.py`'s `town_live`).
#[derive(Debug, Deserialize)]
struct Kept {
    /// The still's moment, ms after the opening's click.
    at: u32,
    /// The town's faction.
    faction: u8,
    /// The buildings standing (+0x150) once the screen was open.
    standing: Vec<u8>,
    /// The buildings ever built (+0x158).
    every_built: Vec<u8>,
    /// The pieces before the still's step: [building, shown, frames, counter, x, y].
    pieces: Vec<[i64; 6]>,
    /// Their counters after it.
    stepped: Vec<u32>,
}

/// The town tables of `<map>/town`.
fn load_table(map: &Path) -> Result<Table, String> {
    let dir = map.join("town");
    let mut texts = Vec::new();
    for id in TABLES {
        let path = dir.join(format!("{id}.toml"));
        texts.push(fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?);
    }
    let texts: Vec<&str> = texts.iter().map(String::as_str).collect();
    Table::parse(&texts).map_err(|e| format!("{}: {e}", dir.display()))
}

/// The pieces as the live part lists them.
fn listed(view: &View) -> Vec<[i64; 6]> {
    view.pieces
        .iter()
        .map(|p| {
            [
                i64::from(p.building),
                i64::from(p.shown),
                i64::from(p.frames),
                i64::from(p.counter),
                i64::from(p.x),
                i64::from(p.y),
            ]
        })
        .collect()
}

fn draw(options: &Options) -> Result<(), String> {
    let path = &options.kept;
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let kept: Kept = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let still = step_index(kept.at)
        .ok_or_else(|| format!("no frame step of the opening at {} ms", kept.at))?;
    let table = load_table(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let mut batch = Batch::default();
    let load = |batch: &mut Batch, name: &str| -> Result<(), String> {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some() || batch.picture(&name).is_some() {
            return Ok(());
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())
    };
    let art = table
        .faction(kept.faction)
        .ok_or_else(|| format!("no town table holds the faction {}", kept.faction))?;
    for piece in &art.pieces {
        load(&mut batch, &format!("{}.def", piece.def))?;
    }
    let frames = |def: &str| {
        let sprite = batch.sprite(&format!("{def}.def"))?;
        let group = sprite.def.groups.iter().find(|g| g.id == 0)?;
        u32::try_from(group.frames.len()).ok()
    };
    let town = Buildings {
        standing: &kept.standing,
        every_built: &kept.every_built,
    };
    let mut view = View::load(&table, kept.faction, town, &frames).map_err(|e| e.to_string())?;
    for _ in 0..still {
        view.step(town);
    }
    if listed(&view) != kept.pieces {
        return Err(format!(
            "the pieces before the still's step are not the original's:\n  ours {:?}\n  kept {:?}",
            listed(&view),
            kept.pieces
        ));
    }
    let draws = view.step(town);
    let stepped: Vec<u32> = view.pieces.iter().map(|p| p.counter).collect();
    if stepped != kept.stepped {
        return Err(format!(
            "the counters after the still's step are not the original's: ours {stepped:?}, kept {:?}",
            kept.stepped
        ));
    }
    let scene = Scene {
        draws: draws.into_iter().map(Draw::Dialog).collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs: Bugs::Original,
    };
    for name in batch::names(&scene) {
        load(&mut batch, &name)?;
    }
    let screen = compose(&scene, &batch, SCREEN).map_err(|e| e.to_string())?;
    let out = &options.out;
    if let Some(dir) = out.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    fs::write(out, h3_render::png::encode(&screen)).map_err(|e| format!("{}: {e}", out.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_options() {
        let o = Options::parse(&args(&[
            "k.toml",
            "--out",
            "o.png",
            "--install",
            "i",
            "--map",
            "m",
        ]))
        .unwrap();
        assert_eq!(
            o,
            Options {
                kept: "k.toml".into(),
                install: "i".into(),
                map: "m".into(),
                out: "o.png".into(),
            }
        );
        assert!(Options::parse(&args(&["--out", "o.png"])).is_err());
        assert!(Options::parse(&args(&["k.toml"])).is_err());
        assert!(Options::parse(&args(&["k.toml", "--out"])).is_err());
        assert!(Options::parse(&args(&["k.toml", "--size", "2"])).is_err());
    }

    #[test]
    fn the_tables_load_from_the_map_folder() {
        let table = load_table(&files::default_map()).unwrap();
        assert!(table.faction(8).is_some());
    }
}
