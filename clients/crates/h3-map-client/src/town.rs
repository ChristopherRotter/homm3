//! `town`: the town screen drawn at a still of the original's (E24 M7 T2a, T2b;
//! `docs/epics/E24-design-m7.md` §7.1, §7.2, §7.6, §7.7, §7.15), for the comparison with the
//! recorded stills (`h3map.py drawn`, the runbook's "The town screen's stills"): a kept live part
//! (`clients/map/town/kept/<id>.toml`, `h3_map_view::town::still::Still`) and its still's town in
//! its situation (the set beside `kept/`: `set.toml`, `situations/`). The view loaded from the
//! town tables (`<map>/town/base.toml`, `ab.toml`) and the archives' DEFs
//! (`h3_map_view::town::View`), its pieces checked against the ones the original held (their
//! order, places, shown flags, frame counts and counters before the still's step, the counters
//! after it); the panel (`h3_map_view::town::panel`, the layout `<map>/layouts/town.toml`) from
//! the still's facts, its items checked against the original's (shown, disabled, a DEF's frame, a
//! text); a difference is a failure. Then the still's step drawn, the panel over it and the
//! resource bar (the adventure layout's), in the original's profile, and the map's arrow cursor
//! at the still's pointer. *Provisional* (the agent's): the command's form.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::panels;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::situation::{Situation, TownSpec};
use h3_map_view::town::panel::{self, TownLayout};
use h3_map_view::town::still::Still;
use h3_map_view::town::{Table, View, step_index};
use h3_render::Bugs;
use h3_ui::cursor::Cursor;
use serde::Deserialize;

use crate::files;
use h3_battle_client::writes;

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

/// A still of the set (`<map>/town/set.toml`): its situation and its town's anchor.
#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    situation: String,
    town: [u8; 2],
}

/// The set's file beside the stills' `kept/`.
#[derive(Debug, Deserialize)]
struct Set {
    still: Vec<Entry>,
}

/// The still's town in its situation and the screen player's (Red's) towns: the set's entry of
/// the kept part's name (`<set>/kept/<id>.toml`, the set `<set>/set.toml`), its situation
/// (`<set>/situations/<situation>.toml`).
fn situation_town(kept: &Path) -> Result<(TownSpec, Vec<TownSpec>), String> {
    let set_dir = kept
        .parent()
        .and_then(Path::parent)
        .ok_or_else(|| format!("{}: not in a set's kept/", kept.display()))?;
    let id = kept
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("{}: no still's id", kept.display()))?;
    let read =
        |path: PathBuf| fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()));
    let set: Set = toml::from_str(&read(set_dir.join("set.toml"))?).map_err(|e| e.to_string())?;
    let entry = set
        .still
        .iter()
        .find(|e| e.id == id)
        .ok_or_else(|| format!("no still `{id}` in the set"))?;
    let path = set_dir
        .join("situations")
        .join(format!("{}.toml", entry.situation));
    let situation =
        Situation::parse(&read(path.clone())?).map_err(|e| format!("{}: {e}", path.display()))?;
    let red = situation
        .towns
        .iter()
        .filter(|t| t.owner == Some(0))
        .cloned()
        .collect();
    let town = situation
        .towns
        .into_iter()
        .find(|t| t.at == entry.town)
        .ok_or_else(|| format!("{}: no town at {:?}", path.display(), entry.town))?;
    Ok((town, red))
}

/// The town screen's layout (`<map>/layouts/town.toml`).
pub(crate) fn load_town_layout(map: &Path) -> Result<TownLayout, String> {
    let path = map.join("layouts/town.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    TownLayout::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The town tables of `<map>/town`.
pub(crate) fn load_table(map: &Path) -> Result<Table, String> {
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
    let kept = Still::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let (town_spec, towns) = situation_town(path)?;
    let still = step_index(kept.at)
        .ok_or_else(|| format!("no frame step of the opening at {} ms", kept.at))?;
    let table = load_table(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let mut batch = Batch::default();
    let load = |batch: &mut Batch, name: &str| -> Result<(), String> {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some()
            || batch.picture(&name).is_some()
            || batch.font(&name).is_some()
        {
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
    let town = kept.buildings();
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
    let tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let town_layout = load_town_layout(&options.map)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let towns: Vec<&TownSpec> = towns.iter().collect();
    let facts = kept.panel(&town_spec, &towns, &tables.map)?;
    let (dialog, shown) = panel::panel(&town_layout, &facts.facts(), &catalogue);
    let differences = kept.differences(&dialog, &shown);
    if !differences.is_empty() {
        return Err(format!(
            "the panel's items are not the original's:\n  {}",
            differences.join("\n  ")
        ));
    }
    let date = kept.date().ok_or("no date kept")?;
    let bar = panels::resource_bar_of(
        &layout,
        0,
        kept.resources().as_ref(),
        date,
        &catalogue,
        Bugs::Original,
    );
    let draws = draws
        .into_iter()
        .chain(dialog.draws(&shown, &town_layout.player_palette))
        .chain(layout.resource_bar.draws(&bar, &layout.player_palette));
    let scene = Scene {
        draws: draws.map(Draw::Dialog).collect(),
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs: Bugs::Original,
    };
    for name in batch::names(&scene) {
        load(&mut batch, &name)?;
    }
    let mut screen = compose(&scene, &batch, SCREEN).map_err(|e| e.to_string())?;
    // The cursor over it: the map's arrow, as the town screen's opening leaves it, at the
    // still's pointer.
    let art = &layout.cursor;
    load(&mut batch, &art.def)?;
    let hot = art
        .hot
        .get(usize::try_from(art.arrow).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or_default()
        .map(|h| u32::try_from(h).unwrap_or(0));
    let cursor = batch
        .sprite(&art.def.to_ascii_uppercase())
        .and_then(|s| Cursor::read(s, art.arrow, (hot[0], hot[1]), FORMAT))
        .ok_or_else(|| format!("{}: no frame {}", art.def, art.arrow))?;
    cursor.draw(&mut screen, kept.pointer[0], kept.pointer[1]);
    let out = &options.out;
    if let Some(dir) = out.parent() {
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    writes::write(out, h3_render::png::encode(&screen))
        .map_err(|e| format!("{}: {e}", out.display()))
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
