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
//! <text>`). Since T3b2b1 (§6.8) a button pressed there last, the mouse moved there first: the
//! left (`click:<x>,<y>`: its OK box) or the right held (`rpress:<x>,<y>`: the same box without
//! buttons), the box a press shows (`h3_map_view::hero::Open::press`) laid out over the screen
//! (`h3_ui::message::told`, its picture `h3_map_view::finds::picture`, placed as
//! `message_box_layout` places it) and its box printed after the screen's. Since T3b2b2 (§6.9) the
//! right button's too: an artifact's description or a combination's question (a yes/no box), a
//! button's text, the army's creature dialog held at the hero screen's place
//! (`h3_map_view::creature::open`) and a listed hero's quick view held at its place
//! (`h3_map_view::hero::quick_view` on the layout's `hero_quick_view`), each with its box printed;
//! the left button's Catapult box.
//! *Provisional* (the agent's): the hero is on the map, not a town's visitor (the situations put
//! none in a town).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::{self, HERO_SCREEN, Sources};
use h3_map_view::finds;
use h3_map_view::hero::{self, Portraits, Pressed};
use h3_map_view::scene::{Draw, Scene};
use h3_render::Bugs;
use h3_ui::message::{self, MessageBox, Picture, Style};
use h3_ui::stats::Memory;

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
    /// The inputs in order (`--input`).
    pub inputs: Vec<Input>,
}

/// One input, a point on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// The mouse moved there (`hover:<x>,<y>`).
    Hover([i32; 2]),
    /// The left button pressed and released there, the mouse moved there first
    /// (`click:<x>,<y>`): the box it shows, an OK box.
    Click([i32; 2]),
    /// The right button pressed there and held, the mouse moved there first (`rpress:<x>,<y>`):
    /// the box it shows, without buttons.
    RightPress([i32; 2]),
}

/// An input (`hover:<x>,<y>`, `click:<x>,<y>`, `rpress:<x>,<y>`).
fn input(text: &str) -> Option<Input> {
    let (verb, spot) = text.split_once(':')?;
    let (x, y) = spot.split_once(',')?;
    let at = [x.parse().ok()?, y.parse().ok()?];
    match verb {
        "hover" => Some(Input::Hover(at)),
        "click" => Some(Input::Click(at)),
        "rpress" => Some(Input::RightPress(at)),
        _ => None,
    }
}

impl Options {
    /// Parses `<situation.toml> --out <png> [--hero <k>] [--input <verb>:<x>,<y>]...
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
                    input(value).ok_or_else(|| format!("hero: `--input {value}` is no input"))?,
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
    let mut pressed = None;
    for (k, &input) in options.inputs.iter().enumerate() {
        let (at, right) = match input {
            Input::Hover(at) => {
                open.moved(at, &catalogue);
                continue;
            }
            Input::Click(at) => (at, false),
            Input::RightPress(at) => (at, true),
        };
        if k + 1 != options.inputs.len() {
            return Err(format!("an input after the press at {at:?}"));
        }
        // The mouse comes over the item first: its hint in the status line.
        open.moved(at, &catalogue);
        pressed = open.press(at, right, &catalogue).map(|p| (p, right));
    }
    lines.push(format!("status {}", open.status()));
    let bugs = Bugs::Original;
    let mut batch = Batch::default();
    let load = |batch: &mut Batch, name: &str| -> Result<(), String> {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some() || batch.font(&name).is_some() {
            return Ok(());
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())
    };
    let screen = open.screen.clone();
    let mut boxes = vec![open.window];
    let told = match pressed {
        Some((Pressed::Told(told), right)) => {
            let style = if told.asks {
                Style::OkCancel
            } else if right {
                Style::Popup
            } else {
                Style::Ok
            };
            Some((told, style))
        }
        Some((Pressed::Creature(slot), _)) => {
            // Held: neither button nor the Dismiss (0x4DDA3F with the right button's flag).
            let described = [
                layout.stats.morale_described.clone(),
                layout.stats.luck_described.clone(),
            ];
            for name in [
                &layout.message.font,
                &layout.message.caption_font,
                &described[0],
                &described[1],
            ] {
                load(&mut batch, name)?;
            }
            let sizes = described.map(|d| {
                batch.sprite(&d.to_ascii_uppercase()).map_or([0, 0], |s| {
                    [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
                })
            });
            let font = |n: &str| {
                batch
                    .font(&n.to_ascii_uppercase())
                    .ok_or_else(|| format!("{n}: not decoded"))
            };
            let fonts = (
                font(&layout.message.font)?,
                font(&layout.message.caption_font)?,
            );
            let question = creature::question(&layout.message, fonts, &catalogue, (0, bugs));
            let mut memory = Memory::new(bugs);
            let held = creature::open(
                &sources,
                &begun.view,
                ((begun.hero, slot).into(), false, (false, None)),
                (&layout.stats, HERO_SCREEN, 0, sizes),
                question,
                &mut memory,
            )
            .ok_or_else(|| format!("no stack in slot {slot}"))?;
            boxes.push(held.modal.open.message.clone());
            None
        }
        Some((Pressed::Quick(k), _)) => {
            let quick = screen.quick.get(k).ok_or("no quick view there")?;
            boxes.push(MessageBox {
                dialog: layout.hero_quick_view.clone(),
                shown: hero::quick_view(&map_tables.map.status, quick, &catalogue),
            });
            None
        }
        None => None,
    };
    if let Some(held) = boxes.get(1) {
        let [x, y] = held.dialog.place;
        let [w, h] = held.dialog.shadow.unwrap_or_default();
        lines.push(format!("box {x} {y} {w} {h}"));
    }
    if let Some((told, style)) = told {
        let shown = told
            .picture
            .map(|(kind, subtype)| {
                finds::picture(&map_tables.map.finds, &catalogue, kind, subtype)
                    .ok_or_else(|| format!("a picture of type {kind}: not built"))
            })
            .transpose()?;
        for name in [&layout.message.font, &layout.message.caption_font] {
            load(&mut batch, name)?;
        }
        if let Some(p) = &shown {
            load(&mut batch, &p.def)?;
        }
        let told_box = laid_out(&batch, &layout.message, (&told, style), shown, bugs)?;
        let [x, y] = told_box.dialog.place;
        let [w, h] = told_box.dialog.shadow.unwrap_or_default();
        lines.push(format!("box {x} {y} {w} {h}"));
        boxes.push(told_box);
    }
    let mut draws = Vec::new();
    for window in &boxes {
        draws.extend(
            window
                .dialog
                .draws(&window.shown, &layout.player_palette)
                .into_iter()
                .map(Draw::Dialog),
        );
    }
    let scene = Scene {
        draws,
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs,
    };
    for name in batch::names(&scene) {
        load(&mut batch, &name)?;
    }
    let shown = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    write_png(&options.out, &h3_render::png::encode(&shown))?;
    Ok(lines)
}

/// The box `told` of `style` laid out with the fonts and the picture `shown` decoded in `batch`,
/// in Red's colours, placed as `message_box_layout` 0x4F5D80 places it: centred across, at its
/// top or centred down.
fn laid_out(
    batch: &Batch,
    layout: &message::MessageLayout,
    (told, style): (&hero::Told, Style),
    shown: Option<finds::Shown>,
    bugs: Bugs,
) -> Result<MessageBox, String> {
    let font = |n: &str| {
        batch
            .font(&n.to_ascii_uppercase())
            .ok_or_else(|| format!("{n}: not decoded"))
    };
    let pictures = shown
        .map(|p| {
            let sprite = batch
                .sprite(&p.def.to_ascii_uppercase())
                .ok_or_else(|| format!("{}: not decoded", p.def))?;
            let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
            Ok::<_, String>(Picture {
                size: [side(sprite.def.width), side(sprite.def.height)],
                def: p.def,
                frame: p.frame,
                caption: p.caption,
            })
        })
        .transpose()?;
    let mut told_box = message::told(
        layout,
        (font(&layout.font)?, font(&layout.caption_font)?),
        &told.text,
        style,
        pictures.as_slice(),
        (0, bugs),
    );
    told_box.place_at([-1, told.top.unwrap_or(-1)]);
    Ok(told_box)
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
             --input hover:-3,4 --input click:5,6 --input rpress:7,8",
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
                vec![
                    Input::Hover([100, 20]),
                    Input::Hover([-3, 4]),
                    Input::Click([5, 6]),
                    Input::RightPress([7, 8])
                ]
            )
        );
        for wrong in ["press:1,2", "hover", "hover:1", "hover:x,2", "hover:1,y"] {
            assert!(Options::parse(&args(&format!("s.toml --out o.png --input {wrong}"))).is_err());
        }
        assert!(Options::parse(&args("s.toml")).is_err());
        assert!(Options::parse(&args("--out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --out")).is_err());
        assert!(Options::parse(&args("s.toml --out o.png --hero x")).is_err());
        assert!(Options::parse(&args("s.toml --out o.png --wrong 1")).is_err());
    }
}
