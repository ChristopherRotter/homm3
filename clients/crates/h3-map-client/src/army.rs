//! `army`: the map's army dialog drawn from the engine's view (E24 M6 T1c1,
//! `docs/epics/E24-design-m6.md` §6.3), for its recordings (`h3map.py army`, the runbook's "The
//! army dialog"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero stepped by one tile (`--step`, the engine's `MoveHero`)
//! onto an own mine or an event whose creatures find no room, the engine's army dialog shown
//! (`h3_map_view::army::open`, in Red's colours at its own place), then the inputs in their
//! order: the mouse over a point or an item (the status line), a click (pressed and released
//! there), Shift held down or let go. Each input over a point moves the mouse there first, as the
//! original's moves come before its press. Drawn alone on a black screen (the host's masked), in
//! the original's profile, while it is open: the box listed (`box <x> <y> <width> <height>`),
//! the status line's text (`status <text>`) and the mode a press would click in (`mode
//! <Debug>`); closed by its OK: `answer ok`. *Provisional* (the agent's): the command's form.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::army::{self, Answer, Open};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::garrison::{Bar, SLOTS};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::map::game::{command_to_engine, observe};
use h3_protocol::wire::game::{AdventureCommand, GameCommand, Pos};
use h3_render::Bugs;
use h3_ui::ui::Item;

use crate::creature::{Begun, begin};
use crate::files;

/// One input, in the order given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// The mouse over a point (on the screen).
    Hover(Spot),
    /// The left button pressed and released at a point, the mouse moved there first.
    Click(Spot),
    /// Shift held down (`true`) or let go.
    Shift(bool),
}

/// Where an input points: a point on the screen, or an item's centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id.
    Item(u16),
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    step: [i8; 2],
    hero: usize,
    inputs: Vec<Input>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// An item by its name in an input: `upper:<slot>` and `lower:<slot>` (the slot's selection
/// frame, the hover's), `portrait`, `crest`, `split`, `ok`, `background`.
fn item(name: &str) -> Option<u16> {
    if let Some((bar, slot)) = name.split_once(':') {
        let bar = match bar {
            "upper" => Bar::Upper,
            "lower" => Bar::Lower,
            _ => return None,
        };
        let slot = slot.parse::<u16>().ok().filter(|s| *s < SLOTS)?;
        return Some(bar.ids().frames + slot);
    }
    Some(match name {
        "portrait" => army::PORTRAIT,
        "crest" => Bar::Upper.ids().crest?,
        "split" => army::SPLIT,
        "ok" => army::OK,
        "background" => army::BACKGROUND,
        _ => return None,
    })
}

/// A spot by its text: an item's name or `<x>,<y>`.
fn spot(text: &str) -> Result<Spot, String> {
    if let Some(id) = item(text) {
        return Ok(Spot::Item(id));
    }
    let number = |v: &str| {
        v.parse::<i32>()
            .map_err(|_| format!("army: `{text}` is no spot"))
    };
    match text.split_once(',') {
        Some((x, y)) => Ok(Spot::At([number(x)?, number(y)?])),
        None => Err(format!("army: `{text}` is no spot")),
    }
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `down:shift`, `up:shift`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    let (verb, arg) = text
        .split_once(':')
        .ok_or_else(|| format!("army: `{text}` is no input"))?;
    Ok(match (verb, arg) {
        ("hover", _) => Input::Hover(spot(arg)?),
        ("click", _) => Input::Click(spot(arg)?),
        ("down", "shift") => Input::Shift(true),
        ("up", "shift") => Input::Shift(false),
        _ => return Err(format!("army: `{text}` is no input")),
    })
}

/// A step by its name: the tile's offset.
fn step(name: &str) -> Result<[i8; 2], String> {
    Ok(match name {
        "up" => [0, -1],
        "down" => [0, 1],
        "left" => [-1, 0],
        "right" => [1, 0],
        other => return Err(format!("army: no step `{other}`")),
    })
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--input
    /// <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step_by, mut hero, mut inputs) = (None, None, 0, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("army: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--step" => step_by = Some(step(value)?),
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("army: `--hero {value}` is no number"))?;
                }
                "--input" => inputs.push(input(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("army: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("army: which situation?")?,
            step: step_by.ok_or("army: --step is required")?,
            hero,
            inputs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("army: --out is required")?,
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
            eprintln!("army: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The point on the screen of `spot` in the open dialog.
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let dialog = &open.window.message.dialog;
    let [px, py] = dialog.place;
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(id) => dialog
            .item(id)
            .and_then(Item::area)
            .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
            .ok_or_else(|| format!("the dialog has no item {id}")),
    }
}

/// The inputs given to `open` until one closes it: whether one did.
fn play(open: &mut Open, inputs: &[Input]) -> Result<bool, String> {
    let mut shift = false;
    for input in inputs {
        let answer = match *input {
            Input::Hover(spot) => {
                open.moved(point(open, spot)?, shift);
                Answer::Nothing
            }
            Input::Click(spot) => {
                let p = point(open, spot)?;
                open.moved(p, shift);
                open.press(p, shift);
                open.release()
            }
            // A key alone moves no mouse: the hover sees Shift at the next move.
            Input::Shift(down) => {
                shift = down;
                Answer::Nothing
            }
        };
        if answer == Answer::Ok {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Red's hero `hero` stepped by `by` in `begun`'s game (the engine's `MoveHero` to the next
/// tile): its view after.
fn stepped(begun: &mut Begun, by: [i8; 2]) -> Result<(), String> {
    let pos = begun
        .view
        .adventure
        .heroes
        .iter()
        .find(|h| h.id == begun.hero)
        .map(|h| h.pos)
        .ok_or("Red's hero is not on the map")?;
    let next = |v: u16, d: i8| {
        v.checked_add_signed(i16::from(d))
            .ok_or("a step off the map")
    };
    let to = Pos {
        x: next(pos.x, by[0])?,
        y: next(pos.y, by[1])?,
        level: pos.level,
    };
    let command = GameCommand::Adventure {
        command: AdventureCommand::MoveHero {
            hero: begun.hero,
            path: vec![to],
        },
    };
    let engine = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
    let red = PlayerId::new(0);
    h3_game::apply(
        &mut begun.state,
        &begun.rules,
        Actor::Player(red),
        engine,
        &mut NoopSink,
    )
    .map_err(|e| format!("the engine refused the step: {e:?}"))?;
    begun.view = observe(&begun.state, &begun.rules, h3_game::Viewer::Player(red));
    Ok(())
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
    let portraits = &map_tables.map.status.portraits;
    let mut open = army::open(&sources, &begun.view, (&layout.army, portraits, 0))
        .ok_or_else(|| format!("no army dialog after the step: {:?}", begun.view.decision))?;
    let mut lines = Vec::new();
    let mut draws = Vec::new();
    if play(&mut open, &options.inputs)? {
        lines.push("answer ok".into());
    } else {
        let [x, y] = open.window.message.dialog.place;
        let [w, h] = army::SIZE;
        lines.push(format!("box {x} {y} {w} {h}"));
        lines.push(format!("status {}", open.status()));
        lines.push(format!("mode {:?}", open.mode()));
        draws = open
            .draws(&layout.player_palette)
            .into_iter()
            .map(Draw::Dialog)
            .collect();
    }
    let scene = Scene {
        draws,
        view: None,
        cycles: Vec::new(),
        flags: String::new(),
        bugs: Bugs::Original,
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

    #[test]
    fn the_inputs_and_options_parse() {
        assert_eq!(
            input("hover:upper:3"),
            Ok(Input::Hover(Spot::Item(Bar::Upper.ids().frames + 3)))
        );
        assert_eq!(input("click:lower:0"), Ok(Input::Click(Spot::Item(0x8C))));
        assert_eq!(input("click:10,20"), Ok(Input::Click(Spot::At([10, 20]))));
        assert_eq!(input("down:shift"), Ok(Input::Shift(true)));
        assert_eq!(input("up:shift"), Ok(Input::Shift(false)));
        for name in ["portrait", "crest", "split", "ok", "background"] {
            assert!(matches!(
                input(&format!("hover:{name}")),
                Ok(Input::Hover(Spot::Item(_)))
            ));
        }
        assert!(input("hover:upper:7").is_err());
        assert!(input("hover:side:1").is_err());
        assert!(input("down:ctrl").is_err());
        assert!(input("press").is_err());
        let args: Vec<String> = ["a.toml", "--step", "up", "--out", "o.png", "--hero", "1"]
            .map(String::from)
            .into();
        let options = Options::parse(&args).unwrap();
        assert_eq!((options.step, options.hero), ([0, -1], 1));
        assert!(Options::parse(&["a.toml".into(), "--step".into(), "x".into()]).is_err());
        assert!(Options::parse(&["a.toml".into(), "--out".into(), "o.png".into()]).is_err());
    }
}
