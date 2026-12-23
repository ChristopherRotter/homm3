//! `hill-fort`: a Hill Fort's window drawn from the engine's view (E24 M6 T6e,
//! `docs/epics/E24-design-m6.md` §6.41), for its recordings (`h3map.py hill-fort`, the runbook's
//! "The Hill Fort"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero stepped one tile onto a Hill Fort by the engine's
//! `MoveHero` (`crate::army::stepped`), then the engine's open Hill Fort laid out
//! (`h3_map_view::hill_fort::open`, in Red's colours, centred), then the inputs in their order:
//! the mouse over a point or an item (the status line), a click (pressed and released there), a
//! press and a release apart, the right button pressed and released (a popup or a creature's
//! dialog held), a key (Enter, Escape, 1 to 7, A). Each input over a point moves the mouse there
//! first.
//!
//! The window's answers are the engine's, played in-process: a row's `HillFortAnswer::Upgrade`,
//! All's `All`, OK's `Leave`, each listed (`command <Debug>`, `refused <text>`, `opened
//! <Debug>`), a creature's dialog's picture at the group and frame `--type-shown` gives it (the
//! original's, read at its capture). Drawn alone on a black screen, in the original's profile,
//! while it is open: the boxes listed (`box <x> <y> <width> <height>`, the window's first), its
//! rows' states (`rows <seven 0, 1, 2 or -> <the whole's>`) and the status line (`status <text>`);
//! closed: `answer closed`, the hero's army (`army hero <slot>:<number>:<count> ...`) and the
//! treasury (`treasury <seven amounts>`) after.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_battle_client::writes;
use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::hill_fort::{self, After, Answer, Child, Kit, Open};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::map::game::{command_to_engine, observe, reject};
use h3_protocol::wire::game::GameCommand;
use h3_render::Bugs;
use h3_ui::edit::Scan;
use h3_ui::hill_fort as ui;
use h3_ui::stats::{self, Memory};
use h3_ui::ui::Item;

use crate::army;
use crate::creature::{Begun, begin};
use crate::files;
use crate::university::{Input, Spot};

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    step: [i8; 2],
    hero: usize,
    inputs: Vec<Input>,
    type_shown: Option<[u32; 2]>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// An item by its name: `ok` (the OK of what shows topmost: a box's and the creature dialog's
/// have the window's id), `all`, `portrait`, `title`, `status`, or a slot's `row:<i>`,
/// `creature:<i>`, `count:<i>`, `gold:<i>`, `second:<i>`, the sum's `sum:<r>`.
fn item(name: &str) -> Option<u16> {
    if let Some((family, slot)) = name.split_once(':') {
        let slot = slot.parse::<u16>().ok().filter(|s| *s < 7)?;
        let family = match family {
            "row" => ui::ROWS,
            "creature" => ui::CREATURES,
            "count" => ui::COUNTS,
            "gold" => ui::GOLD,
            "second" => ui::SECOND,
            "sum" => ui::SUM,
            _ => return None,
        };
        return Some(family + slot);
    }
    Some(match name {
        "ok" => ui::OK,
        "all" => ui::ALL,
        "portrait" => ui::PORTRAIT,
        "title" => ui::TITLE,
        "status" => ui::STATUS,
        _ => return None,
    })
}

/// A key by its name: `1` to `7` (the slots' buttons), `a` (All); the others the University's.
fn key(name: &str) -> Option<Scan> {
    let code = match name.as_bytes() {
        [digit @ b'1'..=b'9'] => ui::FIRST_KEY + (digit - b'1'),
        [b'a'] => ui::ALL_KEY,
        _ => return None,
    };
    Some(Scan::plain(code))
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `rpress:<spot>` (a spot
/// an item's name or `<x>,<y>`), `release`, `rrelease`, `key:<enter|escape|1-9|a>`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    if let Some((verb, arg)) = text.split_once(':') {
        if let Some(scan) = key(arg).filter(|_| verb == "key") {
            return Ok(Input::Key(scan));
        }
        if let Some(spot) = item(arg).map(Spot::Item) {
            match verb {
                "hover" => return Ok(Input::Hover(spot)),
                "click" => return Ok(Input::Click(spot)),
                "press" => return Ok(Input::Press(spot)),
                "rpress" => return Ok(Input::RightPress(spot)),
                _ => {}
            }
        } else if !arg.contains(',') && verb != "key" {
            return Err(format!("hill-fort: `{arg}` is no spot"));
        }
    }
    crate::university::input(text).map_err(|e| e.replace("university", "hill-fort"))
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>]
    /// [--type-shown <group>,<frame>] [--input <input>]... [--install <dir>] [--map <dir>]
    /// [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step, mut hero, mut inputs) = (None, None, 0, Vec::new());
        let (mut install, mut map, mut packs, mut out, mut type_shown) =
            (None, None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("hill-fort: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--step" => {
                    step = Some(army::step(value).map_err(|e| e.replace("army", "hill-fort"))?);
                }
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("hill-fort: `--hero {value}` is no number"))?;
                }
                "--type-shown" => {
                    let number = |v: &str| v.parse::<u32>().ok();
                    let pair = (value.split_once(','))
                        .and_then(|(group, frame)| Some([number(group)?, number(frame)?]))
                        .ok_or_else(|| format!("hill-fort: `{value}` is no group and frame"))?;
                    type_shown = Some(pair);
                }
                "--input" => inputs.push(input(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("hill-fort: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("hill-fort: which situation?")?,
            step: step.ok_or("hill-fort: --step is required")?,
            hero,
            inputs,
            type_shown,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("hill-fort: --out is required")?,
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
            eprintln!("hill-fort: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The point on the screen of `spot` in the open window: an item of the topmost box that has it.
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let id = match spot {
        Spot::At(at) => return Ok(at),
        Spot::Item(id) => id,
    };
    let over = open.child().map(Child::message);
    (over.into_iter())
        .chain([&open.dialog.window])
        .find_map(|message| {
            let [px, py] = message.dialog.place;
            let ([x, y], [w, h]) = message.dialog.item(id)?.area()?;
            Some([px + x + w / 2, py + y + h / 2])
        })
        .ok_or_else(|| format!("no box shows item {id}"))
}

/// Where the window runs: the engine's game, what its boxes are laid out with, the heroes' large
/// portraits, and the report's lines.
struct Run<'a> {
    begun: &'a mut Begun,
    kit: Kit<'a>,
    batch: &'a Batch,
    portraits: &'a [String],
    lines: Vec<String>,
}

impl Run<'_> {
    /// `answer` played through: a box laid out and given, a command applied by the engine and
    /// the window given its view after it; whether the window closed.
    fn play(&mut self, open: &mut Open, mut answer: Answer) -> Result<bool, String> {
        loop {
            answer = match answer {
                Answer::Nothing | Answer::Changed => return Ok(false),
                Answer::Open(opening) => {
                    self.lines.push(format!("opened {opening:?}"));
                    let child = hill_fort::child(open, &self.kit, &opening)
                        .ok_or_else(|| format!("{opening:?} does not lay out"))?;
                    open.give(Some(child))
                }
                Answer::Described(text, picture) => {
                    self.lines.push("described".into());
                    let profile = (self.kit.player, Bugs::Original);
                    let described = (text, picture);
                    open.describe(crate::creature::popup(
                        self.batch,
                        self.kit.message,
                        described,
                        profile,
                    )?)
                }
                Answer::Command(command) => {
                    self.lines.push(format!("command {command:?}"));
                    if let Some(why) = self.apply(command)? {
                        self.lines.push(format!("refused {why}"));
                    }
                    let facts = (self.kit.sources, self.portraits);
                    return Ok(open.after(facts, &self.begun.view) == After::Closed);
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
/// window closed.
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

/// The rows' states and the whole's (`rows <seven> <whole>`: 0, 1, 2, `-` an empty slot).
fn rows(open: &Open) -> String {
    let fort = open.dialog.fort();
    let slots: Vec<String> = (fort.rows.iter())
        .map(|r| {
            r.as_ref()
                .map_or_else(|| "-".into(), |r| (r.standing as u8).to_string())
        })
        .collect();
    format!("rows {} {}", slots.join(" "), fort.standing as u8)
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    army::stepped(&mut begun, options.step)?;
    let layout = files::load_layout(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let map_tables = files::load_tables(&options.map)?;
    let portraits = &map_tables.map.status.portraits;
    let mut batch = Batch::default();
    let load = |batch: &mut Batch, name: &str| -> Result<(), String> {
        let name = name.to_ascii_uppercase();
        if batch.sprite(&name).is_some() || batch.font(&name).is_some() {
            return Ok(());
        }
        let (_, data) = files::find(&archives, &name)?.ok_or(format!("{name}: in no archive"))?;
        batch.add(&name, &data).map_err(|e| e.to_string())
    };
    let described = [&layout.stats.morale_described, &layout.stats.luck_described];
    for name in described
        .into_iter()
        .chain([&layout.message.font, &layout.message.caption_font])
    {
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
            .cloned()
            .ok_or_else(|| format!("{n}: not decoded"))
    };
    let fonts = (
        font(&layout.message.font)?,
        font(&layout.message.caption_font)?,
    );
    let (manifest, rules) = (begun.manifest.clone(), begun.rules.clone());
    let sources = Sources {
        manifest: &manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let bugs = Bugs::Original;
    let mut open = hill_fort::open(
        (&sources, portraits),
        &begun.view,
        (&layout.hill_fort, 0),
        (None, bugs),
        Memory::new(bugs),
    )
    .ok_or_else(|| format!("no Hill Fort open: {:?}", begun.view.decision))?;
    let mut run = Run {
        begun: &mut begun,
        kit: Kit {
            sources: &sources,
            stats: &layout.stats,
            sizes,
            message: &layout.message,
            fonts: (&fonts.0, &fonts.1),
            player: 0,
        },
        batch: &batch,
        portraits,
        lines: Vec::new(),
    };
    let closed = play(&mut open, &mut run, &options.inputs)?;
    let mut lines = run.lines;
    let mut draws = Vec::new();
    if closed {
        lines.push("answer closed".into());
        let hero = army::listed(&begun, &tables, begun.hero);
        lines.push(format!("army hero {hero}"));
        let treasury = begun.view.treasury.iter().map(u32::to_string);
        lines.push(format!(
            "treasury {}",
            treasury.collect::<Vec<_>>().join(" ")
        ));
    } else {
        for [x, y, w, h] in open.boxes() {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        lines.push(rows(&open));
        lines.push(format!("status {}", open.status()));
        if let (Some([group, frame]), Some(Child::Creature(m) | Child::Held(m))) =
            (options.type_shown, open.child_mut())
        {
            for item in &mut m.open.message.dialog.items {
                if let Item::Def(d) = item
                    && d.id == stats::CREATURE
                {
                    (d.group, d.frame) = (group, frame);
                }
            }
        }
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
            "a.toml --step up --out x.png --hero 1 --input click:row:2 --input rpress:creature:0 \
             --input key:escape --input release --input hover:10,20 --input press:all \
             --input rrelease --input click:ok --input key:3 --input key:a --type-shown 2,1 \
             --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.step, [0, -1]);
        assert_eq!((o.hero, o.type_shown), (1, Some([2, 1])));
        assert_eq!(o.inputs.len(), 10);
        assert_eq!(o.inputs[0], Input::Click(Spot::Item(ui::ROWS + 2)));
        assert_eq!(o.inputs[1], Input::RightPress(Spot::Item(ui::CREATURES)));
        assert_eq!(o.inputs[8], Input::Key(Scan::plain(4)));
        assert_eq!(o.inputs[9], Input::Key(Scan::plain(ui::ALL_KEY)));
        for bad in [
            "a.toml --out x.png",
            "a.toml --step up",
            "--step up --out x.png",
            "a.toml --step north --out x.png",
            "a.toml --step up --out x.png --hero x",
            "a.toml --step up --out x.png --type-shown 2",
            "a.toml --step up --out x.png --input fly:1",
            "a.toml --step up --out x.png --input fly:ok",
            "a.toml --step up --out x.png --input click:row:7",
            "a.toml --step up --out x.png --input click:icon:1",
            "a.toml --step up --out x.png --input click:buy",
            "a.toml --step up --out x.png --input click:1,2,3",
            "a.toml --step up --out x.png --input key:f1",
            "a.toml --step up --out x.png --input clickok",
            "a.toml --step up --out x.png --what 1",
            "a.toml --step",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
        for name in [
            "portrait", "title", "status", "count:1", "gold:6", "second:0", "sum:6",
        ] {
            assert!(input(&format!("hover:{name}")).is_ok(), "{name}");
        }
    }
}
