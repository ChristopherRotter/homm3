//! `university`: the map's University dialog drawn from the engine's view (E24 M6 T6b,
//! `docs/epics/E24-design-m6.md` §6.32), for its recordings (`h3map.py university`, the runbook's
//! "The University"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero stepped one tile onto a University by the engine's
//! `MoveHero` (`crate::army::stepped`), then the engine's open University laid out
//! (`h3_map_view::university::open`, in Red's colours at the map's place), then the inputs in
//! their order: the mouse over a point or an item (the status line), a click (pressed and
//! released there), a press and a release apart, the right button pressed and released (its
//! popup held), Enter and Escape. Each input over a point moves the mouse there first.
//!
//! The dialog's answers are the engine's, played in-process: Buy's `UniversityAnswer::Buy`, OK's
//! `Leave`, each listed (`command <Debug>`, `refused <text>`, `opened <Debug>`). The engine's
//! four skills by their numbers first (`university <n> ...`: the harness writes them into the
//! original's game, whose own draw differs). Drawn alone on a black screen, in the original's
//! profile, while it is open: the boxes listed (`box <x> <y> <width> <height>`, the dialog's
//! first), the page (`page -` the skills', `page <slot>` a purchase's) and the status line
//! (`status <text>`); closed: `answer closed`, the hero's skills (`skills hero
//! <number>:<level> ...`) and the treasury (`treasury <seven amounts>`) after.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::university::{self, After, Answer, Child, Kit, Open};
use h3_protocol::map::game::{command_to_engine, observe, reject};
use h3_protocol::wire::game::GameCommand;
use h3_render::Bugs;
use h3_ui::edit::{self, Scan};
use h3_ui::message::{self, MessageBox};
use h3_ui::ui::Item;
use h3_ui::university as ui;

use crate::army;
use crate::creature::{Begun, begin};
use crate::files;
use h3_battle_client::writes;

/// One input, in the order given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    /// The mouse over a point.
    Hover(Spot),
    /// The left button pressed and released at a point.
    Click(Spot),
    /// The left button pressed at a point.
    Press(Spot),
    /// The right button pressed at a point.
    RightPress(Spot),
    /// The left button released.
    Release,
    /// The right button released.
    RightRelease,
    /// A key pressed and released, by the original's scan code.
    Key(Scan),
}

/// Where an input points: a point on the screen, or an item's centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id, the topmost box's that has it.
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

/// An item by its name: the dialog's buttons (`ok`, `buy`, `cancel`), `gold`, `chosen` (the
/// purchase's icon), `icon:<i>` (a slot's), `background`, `box` (the OK of a box over it).
fn item(name: &str) -> Option<u16> {
    if let Some(slot) = name.strip_prefix("icon:") {
        let slot = slot.parse::<u16>().ok().filter(|s| *s < 4)?;
        return Some(ui::ICONS + 3 * slot);
    }
    Some(match name {
        "ok" => ui::OK,
        "buy" => ui::BUY,
        "cancel" => ui::CANCEL,
        "gold" => ui::GOLD,
        "chosen" => ui::ICON,
        "background" => ui::BACKGROUND,
        "box" => message::OK,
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
            .map_err(|_| format!("university: `{text}` is no spot"))
    };
    match text.split(',').collect::<Vec<_>>()[..] {
        [x, y] => Ok(Spot::At([number(x)?, number(y)?])),
        _ => Err(format!("university: `{text}` is no spot")),
    }
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `rpress:<spot>`,
/// `release`, `rrelease`, `key:<enter|escape>`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    match text {
        "release" => return Ok(Input::Release),
        "rrelease" => return Ok(Input::RightRelease),
        _ => {}
    }
    let (verb, arg) = text
        .split_once(':')
        .ok_or_else(|| format!("university: `{text}` is no input"))?;
    Ok(match verb {
        "hover" => Input::Hover(spot(arg)?),
        "click" => Input::Click(spot(arg)?),
        "press" => Input::Press(spot(arg)?),
        "rpress" => Input::RightPress(spot(arg)?),
        "key" => Input::Key(Scan::plain(match arg {
            "enter" => edit::RETURN,
            "escape" => edit::ESCAPE,
            other => return Err(format!("university: no key `{other}`")),
        })),
        _ => return Err(format!("university: `{text}` is no input")),
    })
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--input
    /// <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step, mut hero, mut inputs) = (None, None, 0, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("university: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--step" => {
                    step = Some(army::step(value).map_err(|e| e.replace("army", "university"))?);
                }
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("university: `--hero {value}` is no number"))?;
                }
                "--input" => inputs.push(input(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("university: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("university: which situation?")?,
            step: step.ok_or("university: --step is required")?,
            hero,
            inputs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("university: --out is required")?,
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
            eprintln!("university: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The point on the screen of `spot` in the open dialog: an item of the topmost box that has it.
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let centre = |message: &MessageBox, id: u16| {
        let [px, py] = message.dialog.place;
        message
            .dialog
            .item(id)
            .and_then(Item::area)
            .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
    };
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(id) => {
            let over = match open.child() {
                Some(Child::Box(b)) => centre(&b.message, id),
                Some(Child::Held(m)) => centre(m, id),
                None => None,
            };
            over.or_else(|| centre(&open.dialog.window, id))
                .ok_or_else(|| format!("no box shows item {id}"))
        }
    }
}

/// Where the dialog runs: the engine's game, what its boxes are laid out with, and the report's
/// lines.
struct Run<'a> {
    begun: &'a mut Begun,
    kit: Kit<'a>,
    lines: Vec<String>,
}

impl Run<'_> {
    /// `answer` played through: a box laid out and given, a command applied by the engine and
    /// the dialog given its view after it; whether the dialog closed.
    fn play(&mut self, open: &mut Open, mut answer: Answer) -> Result<bool, String> {
        loop {
            answer = match answer {
                Answer::Nothing | Answer::Changed => return Ok(false),
                Answer::Open(opening) => {
                    self.lines.push(format!("opened {opening:?}"));
                    let child = university::child(open, &self.kit, &opening);
                    open.give(child)
                }
                Answer::Command(command) => {
                    self.lines.push(format!("command {command:?}"));
                    if let Some(why) = self.apply(command)? {
                        self.lines.push(format!("refused {why}"));
                    }
                    return Ok(open.after(&self.begun.view) == After::Closed);
                }
            };
        }
    }

    /// `command` played by Red in the engine, its view taken again: the engine's refusal as the
    /// wire's `GameReject` reads, none when it took it.
    fn apply(&mut self, command: GameCommand) -> Result<Option<String>, String> {
        let engine = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
        let red = PlayerId::new(0);
        let begun = &mut *self.begun;
        let done = h3_game::apply(
            &mut begun.state,
            &begun.rules,
            Actor::Player(red),
            engine,
            &mut NoopSink,
        );
        begun.view = observe(&begun.state, &begun.rules, h3_game::Viewer::Player(red));
        Ok(done.err().map(|e| format!("{:?}", reject(e))))
    }
}

/// The inputs given to `open` in their order, each answer played through `run`: whether the
/// dialog closed.
fn play(open: &mut Open, run: &mut Run<'_>, inputs: &[Input]) -> Result<bool, String> {
    for input in inputs {
        let answer = match input {
            Input::Hover(spot) => {
                open.moved(point(open, *spot)?);
                Answer::Nothing
            }
            Input::Click(spot) => {
                let at = point(open, *spot)?;
                open.moved(at);
                let pressed = open.press(at);
                if run.play(open, pressed)? {
                    return Ok(true);
                }
                open.release()
            }
            Input::Press(spot) => {
                let at = point(open, *spot)?;
                open.moved(at);
                open.press(at)
            }
            Input::RightPress(spot) => {
                let at = point(open, *spot)?;
                open.moved(at);
                open.right_press(at)
            }
            Input::Release => open.release(),
            Input::RightRelease => open.right_release(),
            Input::Key(scan) => {
                let by = format!("{:#x}", scan.code);
                let down = open.key(*scan, &by);
                if run.play(open, down)? {
                    return Ok(true);
                }
                open.key_up(&by)
            }
        };
        if run.play(open, answer)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    army::stepped(&mut begun, options.step)?;
    let layout = files::load_layout(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let mut batch = Batch::default();
    let load = |batch: &mut Batch, name: &str| -> Result<(), String> {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some() || batch.font(&name).is_some() {
            return Ok(());
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())
    };
    let pictures = &layout.university.pictures;
    for name in [&layout.message.font, &layout.message.caption_font, pictures] {
        load(&mut batch, name)?;
    }
    let size = batch
        .sprite(&pictures.to_ascii_uppercase())
        .map_or([0, 0], |s| {
            [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
        });
    let font = |n: &str| {
        batch
            .font(&n.to_ascii_uppercase())
            .cloned()
            .ok_or_else(|| format!("{n}: not decoded"))
    };
    let fonts = (
        font(&layout.message.font)?,
        font(&layout.message.caption_font)?,
    );
    let bugs = Bugs::Original;
    let shown = (&begun.view, university::gold_of(&begun.rules));
    let mut open = university::open(&catalogue, shown, (&layout.university, 0))
        .ok_or_else(|| format!("no University open: {:?}", begun.view.decision))?;
    let mut lines = vec![format!(
        "university {}",
        (open.visit.skills.iter())
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    )];
    let mut run = Run {
        begun: &mut begun,
        kit: Kit {
            message: &layout.message,
            fonts: (&fonts.0, &fonts.1),
            picture: (pictures, size),
            player: 0,
            bugs,
        },
        lines: Vec::new(),
    };
    let closed = play(&mut open, &mut run, &options.inputs)?;
    lines.append(&mut run.lines);
    let mut draws = Vec::new();
    if closed {
        lines.push("answer closed".into());
        let skills = (begun.view.heroes.iter())
            .find(|h| h.id == begun.hero)
            .and_then(|h| h.details.as_ref())
            .map(|d| {
                (d.skills.iter())
                    .map(|s| format!("{}:{}", s.skill, s.level))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        lines.push(format!("skills hero {skills}"));
        let treasury = begun.view.treasury.iter().map(u32::to_string);
        lines.push(format!(
            "treasury {}",
            treasury.collect::<Vec<_>>().join(" ")
        ));
    } else {
        for [x, y, w, h] in open.boxes() {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        lines.push(format!(
            "page {}",
            open.dialog
                .chosen()
                .map_or_else(|| "-".to_string(), |s| s.to_string())
        ));
        lines.push(format!("status {}", open.dialog.status()));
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
        bugs,
    };
    for name in batch::names(&scene) {
        load(&mut batch, &name)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_options_parse() {
        let o = Options::parse(&args(
            "a.toml --step up --out x.png --hero 1 --input click:icon:2 --input rpress:buy \
             --input key:escape --input release --input hover:10,20 --input press:ok \
             --input rrelease --input click:box --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.step, [0, -1]);
        assert_eq!(o.hero, 1);
        assert_eq!(o.inputs.len(), 8);
        assert_eq!(o.inputs[0], Input::Click(Spot::Item(ui::ICONS + 6)));
        assert_eq!(o.inputs[2], Input::Key(Scan::plain(edit::ESCAPE)));
        for bad in [
            "a.toml --out x.png",
            "a.toml --step up",
            "--step up --out x.png",
            "a.toml --step north --out x.png",
            "a.toml --step up --out x.png --hero x",
            "a.toml --step up --out x.png --input fly:1",
            "a.toml --step up --out x.png --input click:icon:7",
            "a.toml --step up --out x.png --input click:1,2,3",
            "a.toml --step up --out x.png --input key:f1",
            "a.toml --step up --out x.png --input clickok",
            "a.toml --step up --out x.png --what 1",
            "a.toml --step",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
        for name in ["cancel", "gold", "chosen", "background"] {
            assert!(spot(name).is_ok(), "{name}");
        }
    }
}
