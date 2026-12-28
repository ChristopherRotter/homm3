//! `split`: the map's split dialog drawn from the engine's view (E24 M6 T1b2,
//! `docs/epics/E24-design-m6.md` §6.2), for its recordings over the original's hero screen
//! (`h3map.py split`, the runbook's "The split dialog"): a situation's map begun by the engine as
//! the creature dialog's (`crate::creature::begin`), Red's hero's stack in slot `--from` shared
//! with slot `--to` (`h3_map_view::split::open`, in Red's colours at the dialog's own place), then
//! the inputs in their order: the mouse over a point or an item (the status line), a click
//! (pressed and released there), a press, a move and a release apart (the bar dragged), typed
//! digits and keys by the original's scan codes. Each input over a point moves the mouse there
//! first, as the original's moves come before its press. Drawn alone on a black screen (the
//! host's masked), in the original's profile, while it is open: the box listed (`box <x> <y>
//! <width> <height>`) and the counts it shows (`counts <source> <target>`). Closed by its OK or
//! Cancel: `answer ok <source> <target>` or `answer cancel`, the engine's command for the OK
//! (`command <its Debug form>`, applied to the game) and the hero's army after (`army
//! <slot>:<creature's original number>:<count> ...`, in slot order). *Provisional* (the agent's):
//! the command's form.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::split::{self, Open};
use h3_protocol::map::game::{command_to_engine, observe};
use h3_render::Bugs;
use h3_ui::edit::{self, Scan};
use h3_ui::split::{self as ui, Answer};
use h3_ui::ui::Item;

use crate::creature::{Begun, begin};
use crate::files;
use h3_battle_client::writes;

/// One input, in the order given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// The mouse over a point (on the screen).
    Hover(Spot),
    /// The left button pressed and released at a point, the mouse moved there first.
    Click(Spot),
    /// The left button pressed at a point, the mouse moved there first.
    Press(Spot),
    /// The mouse moved to a point (with the button held, a drag).
    Move(Spot),
    /// The left button released.
    Release,
    /// Keys pressed and released, by the original's scan codes.
    Keys(Vec<Scan>),
}

/// Where an input points: a point on the screen, or an item's centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id (the bar's arrows: [`LEFT_ARROW`], [`RIGHT_ARROW`]).
    Item(u16),
}

/// The bar's left arrow (no item of its own: the bar's first 16 pixels).
pub const LEFT_ARROW: u16 = 0xFF00;
/// The bar's right arrow (its last 16 pixels).
pub const RIGHT_ARROW: u16 = 0xFF01;

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    from: u8,
    to: u8,
    hero: usize,
    inputs: Vec<Input>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// An item by its name in an input.
fn item(name: &str) -> Option<u16> {
    Some(match name {
        "source" => ui::SOURCE,
        "target" => ui::TARGET,
        "ok" => ui::OK,
        "cancel" => ui::CANCEL,
        "left" => LEFT_ARROW,
        "right" => RIGHT_ARROW,
        "background" => ui::BACKGROUND,
        _ => return None,
    })
}

/// A spot by its text: an item's name or `<x>,<y>`.
fn spot(text: &str) -> Result<Spot, String> {
    if let Some(id) = item(text) {
        return Ok(Spot::Item(id));
    }
    let parts: Vec<&str> = text.split(',').collect();
    let number = |v: &str| {
        v.parse::<i32>()
            .map_err(|_| format!("split: `{text}` is no spot"))
    };
    match parts[..] {
        [x, y] => Ok(Spot::At([number(x)?, number(y)?])),
        _ => Err(format!("split: `{text}` is no spot")),
    }
}

/// A key by its name: the original's scan code.
fn key(name: &str) -> Result<Scan, String> {
    let code = match name {
        "backspace" => edit::BACKSPACE,
        "home" => edit::HOME,
        "end" => edit::END,
        "left" => edit::LEFT,
        "right" => edit::RIGHT,
        "delete" => edit::DELETE,
        "enter" => edit::RETURN,
        "escape" => edit::ESCAPE,
        other => return Err(format!("split: no key `{other}`")),
    };
    Ok(Scan::plain(code))
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `move:<spot>`,
/// `release`, `type:<characters>` (by the US layout's keys), `key:<name>`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    if text == "release" {
        return Ok(Input::Release);
    }
    let (verb, arg) = text
        .split_once(':')
        .ok_or_else(|| format!("split: `{text}` is no input"))?;
    Ok(match verb {
        "hover" => Input::Hover(spot(arg)?),
        "click" => Input::Click(spot(arg)?),
        "press" => Input::Press(spot(arg)?),
        "move" => Input::Move(spot(arg)?),
        "type" => Input::Keys(
            arg.bytes()
                .map(|c| edit::scan_of(c).ok_or_else(|| format!("split: no key types `{c}`")))
                .collect::<Result<_, _>>()?,
        ),
        "key" => Input::Keys(vec![key(arg)?]),
        _ => return Err(format!("split: `{text}` is no input")),
    })
}

impl Options {
    /// Parses `<situation.toml> --from <n> --to <n> --out <png> [--hero <k>] [--input <input>]...
    /// [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut from, mut to, mut hero, mut inputs) = (None, None, None, 0, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("split: `{arg}` needs a value"))?;
            let slot = || {
                value
                    .parse::<u8>()
                    .ok()
                    .filter(|s| *s < 7)
                    .ok_or_else(|| format!("split: `{arg}` is 0 to 6"))
            };
            match arg.as_str() {
                "--from" => from = Some(slot()?),
                "--to" => to = Some(slot()?),
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("split: `--hero {value}` is no number"))?;
                }
                "--input" => inputs.push(input(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("split: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("split: which situation?")?,
            from: from.ok_or("split: --from is required")?,
            to: to.ok_or("split: --to is required")?,
            hero,
            inputs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("split: --out is required")?,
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
            eprintln!("split: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The point on the screen of `spot` in the open dialog.
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let message = &open.dialog.window.message;
    let [px, py] = message.dialog.place;
    let bar = open.dialog.bar().look();
    let [bx, by] = [px + bar.at[0], py + bar.at[1]];
    let half = bar.button / 2;
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(LEFT_ARROW) => Ok([bx + half, by + bar.size[1] / 2]),
        Spot::Item(RIGHT_ARROW) => Ok([bx + bar.size[0] - half, by + bar.size[1] / 2]),
        Spot::Item(id) => message
            .dialog
            .items
            .iter()
            .find(|i| i.id() == id)
            .and_then(Item::area)
            .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
            .ok_or_else(|| format!("the dialog has no item {id}")),
    }
}

/// The inputs given to `open` until one closes it: its answer then, else none.
fn play(open: &mut Open, inputs: &[Input]) -> Result<Option<Answer>, String> {
    for input in inputs {
        let answer = match input {
            Input::Hover(spot) => {
                open.dialog.hover(point(open, *spot)?);
                Answer::Nothing
            }
            Input::Click(spot) => {
                let at = point(open, *spot)?;
                open.dialog.hover(at);
                open.dialog.press(at);
                open.dialog.release()
            }
            Input::Press(spot) => {
                let at = point(open, *spot)?;
                open.dialog.hover(at);
                open.dialog.press(at)
            }
            Input::Move(spot) => {
                let at = point(open, *spot)?;
                open.dialog.hover(at);
                open.dialog.moved(at)
            }
            Input::Release => open.dialog.release(),
            Input::Keys(scans) => {
                let mut last = Answer::Nothing;
                for scan in scans {
                    let by = format!("{:#x}", scan.code);
                    open.dialog.key(*scan, &by);
                    last = open.dialog.key_up(&by);
                    if matches!(last, Answer::Ok(_) | Answer::Cancel) {
                        break;
                    }
                }
                last
            }
        };
        if matches!(answer, Answer::Ok(_) | Answer::Cancel) {
            return Ok(Some(answer));
        }
    }
    Ok(None)
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let Begun {
        rules,
        mut state,
        view,
        manifest,
        hero,
        ..
    } = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    let layout = files::load_layout(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let sources = Sources {
        manifest: &manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let at = (hero, options.from, options.to).into();
    let mut open = split::open(&sources, &view, at, (&layout.split, 0, Bugs::Original))
        .ok_or_else(|| {
            format!(
                "no split of slot {} onto slot {} of Red's hero {hero}",
                options.from, options.to
            )
        })?;
    let mut lines = Vec::new();
    let mut draws = Vec::new();
    match play(&mut open, &options.inputs)? {
        None => {
            let [x, y] = open.dialog.window.message.dialog.place;
            let [w, h] = ui::SIZE;
            let [source, target] = open.dialog.counts();
            lines.push(format!("box {x} {y} {w} {h}"));
            lines.push(format!("counts {source} {target}"));
            draws = open
                .dialog
                .draws(&layout.player_palette)
                .into_iter()
                .map(Draw::Dialog)
                .collect();
        }
        Some(Answer::Ok([source, target])) => {
            lines.push(format!("answer ok {source} {target}"));
            if let Some(command) = open.command([source, target]) {
                lines.push(format!("command {command:?}"));
                let engine = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
                h3_game::apply(
                    &mut state,
                    &rules,
                    Actor::Player(PlayerId::new(0)),
                    engine,
                    &mut NoopSink,
                )
                .map_err(|e| format!("the engine refused the command: {e:?}"))?;
            }
        }
        Some(_) => lines.push("answer cancel".into()),
    }
    if lines[0].starts_with("answer") {
        let after = observe(&state, &rules, h3_game::Viewer::Player(PlayerId::new(0)));
        let army = after
            .adventure
            .heroes
            .iter()
            .find(|h| h.id == hero)
            .and_then(|h| h.own.as_ref())
            .map(|own| {
                own.army
                    .iter()
                    .map(|s| {
                        let number = manifest
                            .keys
                            .creatures
                            .get(usize::from(s.creature))
                            .and_then(|k| tables.creatures.get(k))
                            .map_or(-1, |e| i32::from(e.original));
                        format!("{}:{number}:{}", s.slot, s.count)
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .ok_or("the hero has no army after")?;
        lines.push(format!("army {army}"));
    }
    let bugs = Bugs::Original;
    let scene = Scene {
        draws,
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
        writes::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    writes::write(out, png).map_err(|e| format!("{}: {e}", out.display()))
}
