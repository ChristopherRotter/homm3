//! `hero`: the map's hero screen drawn from the engine's view as it opens (E24 M6 T3b1,
//! `docs/epics/E24-design-m6.md` §6.6), for its recordings (`h3map.py hero`, the runbook's "The
//! hero screen"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero `--hero <k>`'s screen laid out from Red's view
//! (`h3_map_view::hero::of` and `layout`, in Red's colours at its own place; the map a SoD map,
//! as the situations' writer writes them), drawn alone on a black screen (the host's masked) in
//! the original's profile: its box printed (`box <x> <y> <width> <height>`) and the facts it shows
//! (`hero <id>`, `place <k>` in the list, `primary <four>`, `morale <m>`, `luck <l>`, `mana
//! <points>/<most>`, `worn <p>:<frame> ...`, `backpack <frames> ...`, `dismiss <on|off>`). Since
//! T3b2a the mouse moved over it first (`--input hover:<x>,<y>`, a point on the screen, in order:
//! `h3_map_view::hero::Open::moved`), the status line's text printed after the facts (`status
//! <text>`).
//! *Provisional* (the agent's): the hero is on the map, not a town's visitor (the situations put
//! none in a town).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::hero::{self, Portraits};
use h3_map_view::scene::{Draw, Scene};
use h3_render::Bugs;

use crate::creature::begin;
use crate::files;

/// The command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The situation (`clients/map/hero/<id>.toml`).
    pub file: PathBuf,
    /// Red's hero, by its place among Red's heroes in the situation (0 the first).
    pub hero: usize,
    /// The installation (the archives, the text tables).
    pub install: PathBuf,
    /// The map client's data folder (the layouts and tables).
    pub map: PathBuf,
    /// The repository's packs.
    pub packs: PathBuf,
    /// The picture written.
    pub out: PathBuf,
    /// The mouse's moves in order, each a point on the screen (`--input hover:<x>,<y>`).
    pub inputs: Vec<[i32; 2]>,
}

/// An input's point (`hover:<x>,<y>`).
fn hover(input: &str) -> Option<[i32; 2]> {
    let (x, y) = input.strip_prefix("hover:")?.split_once(',')?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

impl Options {
    /// Parses `<situation.toml> --out <png> [--hero <k>] [--input hover:<x>,<y>]...
    /// [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut hero) = (None, 0);
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut inputs = Vec::new();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("hero: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("hero: `--hero {value}` is no number"))?;
                }
                "--input" => inputs.push(
                    hover(value).ok_or_else(|| format!("hero: `--input {value}` is no input"))?,
                ),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("hero: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("hero: which situation?")?,
            hero,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("hero: --out is required")?,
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
            eprintln!("hero: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The facts `screen` shows, as printed.
fn facts(screen: &hero::Screen) -> Vec<String> {
    let worn: Vec<String> = screen
        .worn
        .iter()
        .enumerate()
        .filter_map(|(p, f)| f.map(|f| format!("{p}:{f}")))
        .collect();
    let backpack: Vec<String> = screen.backpack.iter().map(u32::to_string).collect();
    let [mana, most] = screen.mana;
    let p = screen.primary;
    vec![
        format!("hero {}", screen.hero),
        format!("place {}", screen.place),
        format!("primary {} {} {} {}", p[0], p[1], p[2], p[3]),
        format!("morale {}", screen.morale),
        format!("luck {}", screen.luck),
        format!("mana {mana}/{most}"),
        format!("worn {}", worn.join(" ")),
        format!("backpack {}", backpack.join(" ")),
        format!("dismiss {}", if screen.dismiss { "on" } else { "off" }),
    ]
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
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
    let screen = hero::of(
        &sources,
        &begun.view,
        begun.hero,
        (&layout.hero, portraits, false),
    )
    .ok_or_else(|| format!("no hero screen of hero {}", begun.hero))?;
    // Red's colours, the viewer's (the situations' human); the situations' maps are SoD's.
    let window = hero::layout(&layout.hero, &screen, (0, true), &catalogue);
    let [x, y] = window.dialog.place;
    let [w, h] = hero::SIZE;
    let mut lines = vec![format!("box {x} {y} {w} {h}")];
    lines.extend(facts(&screen));
    let mut open = hero::Open::new(window, screen);
    for &point in &options.inputs {
        open.moved(point, &catalogue);
    }
    lines.push(format!("status {}", open.status()));
    let window = open.window;
    let bugs = Bugs::Original;
    let scene = Scene {
        draws: window
            .dialog
            .draws(&window.shown, &layout.player_palette)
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
    let shown = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    write_png(&options.out, &h3_render::png::encode(&shown))?;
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
            "s.toml --out o.png --hero 1 --input hover:100,20 --install i --map m --packs p \
             --input hover:-3,4",
        ))
        .unwrap();
        assert_eq!(
            (o.file, o.hero, o.install, o.map, o.packs, o.out, o.inputs),
            (
                PathBuf::from("s.toml"),
                1,
                PathBuf::from("i"),
                PathBuf::from("m"),
                PathBuf::from("p"),
                PathBuf::from("o.png"),
                vec![[100, 20], [-3, 4]]
            )
        );
        for wrong in ["click:1,2", "hover:1", "hover:x,2", "hover:1,y"] {
            assert!(Options::parse(&args(&format!("s.toml --out o.png --input {wrong}"))).is_err());
        }
        assert!(Options::parse(&args("s.toml")).is_err());
        assert!(Options::parse(&args("--out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --out")).is_err());
        assert!(Options::parse(&args("s.toml --out o.png --hero x")).is_err());
        assert!(Options::parse(&args("s.toml --out o.png --wrong 1")).is_err());
    }
}
