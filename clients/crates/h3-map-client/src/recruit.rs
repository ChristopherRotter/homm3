//! `recruit`: the map's recruit dialog drawn from the engine's view (E24 M6 T2a,
//! `docs/epics/E24-design-m6.md` §6.4), for its recordings (`h3map.py recruit`, the runbook's
//! "The recruit dialog"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero stepped one tile onto a source (a dwelling, a Refugee
//! Camp, a War Machine Factory) by the engine's `MoveHero` (`crate::army::stepped`), its hire
//! question accepted (the engine's `Consent::Accept`), then the engine's open hire laid out
//! (`h3_map_view::recruit::open`, in Red's colours at the dialog's own place), each card's
//! creature at the group and frame `--shown` gives it (the original's, read at its capture), then
//! the inputs in their order: the mouse over a point or an item (the status line), a click
//! (pressed and released there), a press, a move and a release apart (the bar dragged), the right
//! button pressed and released, typed digits and keys by the original's scan codes. Each input
//! over a point moves the mouse there first, as the original's moves come before its press.
//!
//! Since E24 M6 T2b the dialog's answers are the engine's, played in-process: Recruit's purchase
//! (`HireAnswer::Buy`; the engine's no-room refusal opens its box over the dialog), Cancel's close
//! (`HireAnswer::Close`), a card's creature dialog laid out over it
//! (`h3_map_view::recruit::child`: `creature_type_dialog_create`, modal or held; its picture at
//! the group and frame `--type-shown` gives it), each listed (`command <Debug>`, `refused
//! <text>`, `opened <Debug>`). Drawn alone on a black screen (the host's masked), in the
//! original's profile, while it is open: the boxes listed (`box <x> <y> <width> <height>`, the
//! dialog's first), what it holds (`recruit <card> <amount> <most>`) and the status line's text
//! (`status <text>`); closed (the engine's decision closed): `answer closed`, the hero's army
//! (`army hero <slot>:<number>:<count> ...`) and the treasury (`treasury <seven amounts>`) after.
//! Each card's creature's original number and count first (`card <i> <number> <count>`: the
//! harness writes a Refugee Camp's into the original's game).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::recruit::{self, After, Answer, Child, Kit, Open};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::map::game::{command_to_engine, observe, reject};
use h3_protocol::wire::game::{Answer as WireAnswer, Consent, Decision, GameCommand, OfferKind};
use h3_render::Bugs;
use h3_ui::edit::{self, Scan};
use h3_ui::message::{self, MessageBox};
use h3_ui::recruit as ui;
use h3_ui::stats::{self, Memory};
use h3_ui::ui::Item;

use crate::army;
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
    /// The right button pressed at a point, the mouse moved there first.
    RightPress(Spot),
    /// The mouse moved to a point (with the button held, a drag).
    Move(Spot),
    /// The left button released.
    Release,
    /// The right button released.
    RightRelease,
    /// Keys pressed and released, by the original's scan codes.
    Keys(Vec<Scan>),
}

/// Where an input points: a point on the screen, or an item's centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id, the topmost box's that has it (the bar's arrows:
    /// [`LEFT_ARROW`], [`RIGHT_ARROW`]).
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
    step: [i8; 2],
    hero: usize,
    shown: Vec<[u32; 2]>,
    type_shown: Option<[u32; 2]>,
    inputs: Vec<Input>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// An item by its name in an input: a button (`ok` the box's over the dialog, else Recruit's),
/// the edit, the bar's arrows, a card (`card:<i>`).
fn item(name: &str) -> Option<u16> {
    if let Some(card) = name.strip_prefix("card:") {
        let card = card.parse::<u16>().ok().filter(|c| *c < 4)?;
        return Some(ui::CARDS + card);
    }
    Some(match name {
        "max" => ui::MAX,
        "recruit" => ui::RECRUIT,
        "ok" => message::OK,
        "cancel" => ui::CANCEL,
        "amount" => ui::AMOUNT,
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
            .map_err(|_| format!("recruit: `{text}` is no spot"))
    };
    match parts[..] {
        [x, y] => Ok(Spot::At([number(x)?, number(y)?])),
        _ => Err(format!("recruit: `{text}` is no spot")),
    }
}

/// A key by its name: the original's scan code.
fn key(name: &str) -> Result<Scan, String> {
    let code = match name {
        "backspace" => edit::BACKSPACE,
        "home" => edit::HOME,
        "end" => edit::END,
        "enter" => edit::RETURN,
        "escape" => edit::ESCAPE,
        "m" => ui::MAX_KEY,
        other => return Err(format!("recruit: no key `{other}`")),
    };
    Ok(Scan::plain(code))
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `rpress:<spot>`,
/// `move:<spot>`, `release`, `rrelease`, `type:<characters>` (by the US layout's keys),
/// `key:<name>`.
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
        .ok_or_else(|| format!("recruit: `{text}` is no input"))?;
    Ok(match verb {
        "hover" => Input::Hover(spot(arg)?),
        "click" => Input::Click(spot(arg)?),
        "press" => Input::Press(spot(arg)?),
        "rpress" => Input::RightPress(spot(arg)?),
        "move" => Input::Move(spot(arg)?),
        "type" => Input::Keys(
            arg.bytes()
                .map(|c| edit::scan_of(c).ok_or_else(|| format!("recruit: no key types `{c}`")))
                .collect::<Result<_, _>>()?,
        ),
        "key" => Input::Keys(vec![key(arg)?]),
        _ => return Err(format!("recruit: `{text}` is no input")),
    })
}

/// A `<group>,<frame>` pair.
fn pair(value: &str, what: &str) -> Result<[u32; 2], String> {
    value
        .split_once(',')
        .and_then(|(g, f)| Some([g.parse().ok()?, f.parse().ok()?]))
        .ok_or_else(|| format!("recruit: `{what} {value}` is no <group>,<frame>"))
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--shown
    /// <group>,<frame>]... [--type-shown <group>,<frame>] [--input <input>]... [--install <dir>]
    /// [--map <dir>] [--packs <dir>]` (`--shown` once per card, in their order; `--type-shown`
    /// the creature type's dialog's picture).
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step, mut hero, mut shown, mut inputs) =
            (None, None, 0, Vec::new(), Vec::new());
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
                .ok_or_else(|| format!("recruit: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--step" => {
                    step = Some(army::step(value).map_err(|e| e.replace("army", "recruit"))?)
                }
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("recruit: `--hero {value}` is no number"))?;
                }
                "--shown" => shown.push(pair(value, "--shown")?),
                "--type-shown" => type_shown = Some(pair(value, "--type-shown")?),
                "--input" => inputs.push(input(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("recruit: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("recruit: which situation?")?,
            step: step.ok_or("recruit: --step is required")?,
            hero,
            shown,
            type_shown,
            inputs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("recruit: --out is required")?,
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
            eprintln!("recruit: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The point on the screen of `spot` in the open dialog: an item of the topmost box that has it
/// (what shows over the dialog first).
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let centre = |message: &MessageBox, id: u16| {
        let [px, py] = message.dialog.place;
        message
            .dialog
            .item(id)
            .and_then(Item::area)
            .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
    };
    let message = &open.dialog.window.message;
    let [px, py] = message.dialog.place;
    let bar = open.dialog.bar().look();
    let [bx, by] = [px + bar.at[0], py + bar.at[1]];
    let half = bar.button / 2;
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(LEFT_ARROW) => Ok([bx + half, by + bar.size[1] / 2]),
        Spot::Item(RIGHT_ARROW) => Ok([bx + bar.size[0] - half, by + bar.size[1] / 2]),
        Spot::Item(id) => {
            let over = match open.child() {
                Some(Child::Creature(m) | Child::Held(m)) => centre(&m.open.message, id),
                Some(Child::Box(b)) => centre(&b.message, id),
                None => None,
            };
            over.or_else(|| centre(message, id))
                .ok_or_else(|| format!("no box shows item {id}"))
        }
    }
}

/// Where the dialog runs: the engine's game, what its windows are laid out with, and the
/// report's lines.
struct Run<'a> {
    begun: &'a mut Begun,
    kit: Kit<'a>,
    batch: &'a Batch,
    lines: Vec<String>,
}

impl Run<'_> {
    /// `answer` played through: a window laid out and given, a command applied by the engine and
    /// the dialog given its view after it (a no-room box opened over it); whether the dialog
    /// closed (the engine's decision closed).
    fn play(&mut self, open: &mut Open, mut answer: Answer) -> Result<bool, String> {
        loop {
            answer = match answer {
                Answer::Nothing | Answer::Changed => return Ok(false),
                Answer::Open(opening) => {
                    self.lines.push(format!("opened {opening:?}"));
                    let child = recruit::child(open, &self.kit, opening);
                    open.give(child)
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
                    let refused = self.apply(command)?;
                    if let Some(why) = &refused {
                        self.lines.push(format!("refused {why}"));
                    }
                    match open.after(self.kit.sources, &self.begun.view, refused.as_deref()) {
                        After::Shown => return Ok(false),
                        After::Closed => return Ok(true),
                        After::NoRoom => Answer::Open(recruit::Opening::NoRoom),
                    }
                }
            };
        }
    }

    /// `command` played by Red in the engine, its view taken again: the engine's refusal as the
    /// wire's `GameReject` reads (`h3_protocol::map::game::reject`), none when it took it.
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
/// dialog closed (the inputs after it then fail).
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
            Input::Move(spot) => {
                open.moved(point(open, *spot)?);
                Answer::Nothing
            }
            Input::Release => open.release(),
            Input::RightRelease => open.right_release(),
            Input::Keys(scans) => {
                for scan in scans {
                    let by = format!("{:#x}", scan.code);
                    let down = open.key(*scan, &by);
                    if run.play(open, down)? {
                        return Ok(true);
                    }
                    let up = open.key_up(&by);
                    if run.play(open, up)? {
                        return Ok(true);
                    }
                }
                Answer::Nothing
            }
        };
        if run.play(open, answer)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The hire question the engine asks at the source accepted (a dwelling's ADVEVENT 35, a
/// Refugee Camp's 112, a War Machine Factory's 157).
fn accepted(begun: &mut Begun) -> Result<(), String> {
    let Some(Decision::Offer { offer }) = &begun.view.decision else {
        return Ok(());
    };
    if !matches!(offer.kind, OfferKind::Hire { .. }) {
        return Ok(());
    }
    let accept = GameCommand::Answer {
        answer: WireAnswer::Offer {
            consent: Consent::Accept,
        },
    };
    let engine = command_to_engine(accept).map_err(|e| format!("{e:?}"))?;
    let red = PlayerId::new(0);
    h3_game::apply(
        &mut begun.state,
        &begun.rules,
        Actor::Player(red),
        engine,
        &mut NoopSink,
    )
    .map_err(|e| format!("the engine refused the hire's question: {e:?}"))?;
    begun.view = observe(&begun.state, &begun.rules, h3_game::Viewer::Player(red));
    Ok(())
}

/// Each card's creature's original number and count (`card <i> <number> <count>`).
fn cards(open: &Open, sources: &Sources<'_>) -> Vec<String> {
    (open.hire.creatures.iter().enumerate())
        .map(|(i, sold)| {
            let number = (sources.manifest.keys.creatures)
                .get(usize::from(sold.creature))
                .and_then(|k| sources.tables.creatures.get(k))
                .map_or(-1, |e| i32::from(e.original));
            format!("card {i} {number} {}", sold.count)
        })
        .collect()
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    army::stepped(&mut begun, options.step)?;
    accepted(&mut begun)?;
    let layout = files::load_layout(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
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
    let sizes = described.clone().map(|d| {
        batch.sprite(&d.to_ascii_uppercase()).map_or([0, 0], |s| {
            [s.def.width, s.def.height].map(|v| i32::try_from(v).unwrap_or(i32::MAX))
        })
    });
    let fonts = {
        let font = |n: &str| {
            batch
                .font(&n.to_ascii_uppercase())
                .cloned()
                .ok_or_else(|| format!("{n}: not decoded"))
        };
        (
            font(&layout.message.font)?,
            font(&layout.message.caption_font)?,
        )
    };
    let manifest = begun.manifest.clone();
    let rules = begun.rules.clone();
    let sources = Sources {
        manifest: &manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let bugs = Bugs::Original;
    let mut open = recruit::open(
        &sources,
        &begun.view,
        (&layout.recruit, 0),
        Memory::new(bugs),
    )
    .ok_or_else(|| format!("no hire open: {:?}", begun.view.decision))?;
    for (card, &shown) in options.shown.iter().enumerate() {
        open.dialog.show(card, shown);
    }
    let mut lines = cards(&open, &sources);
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
        lines: Vec::new(),
    };
    let closed = play(&mut open, &mut run, &options.inputs)?;
    lines.append(&mut run.lines);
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
        lines.push(format!(
            "recruit {} {} {}",
            open.dialog.selected(),
            open.dialog.amount(),
            open.dialog.most()
        ));
        lines.push(format!("status {}", recruit::status(&open)));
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
            "a.toml --step up --out x.png --hero 1 --shown 2,3 --shown 0,1 --input click:max \
             --input rpress:card:2 --input type:12 --input key:m --input release --input \
             hover:10,20 --input move:right --input press:left --input rrelease --input click:ok \
             --type-shown 4,5 --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.step, [0, -1]);
        assert_eq!(o.hero, 1);
        assert_eq!(o.shown, [[2, 3], [0, 1]]);
        assert_eq!(o.inputs.len(), 10);
        assert_eq!(o.type_shown, Some([4, 5]));
        assert_eq!(o.inputs[8], Input::RightRelease);
        assert_eq!(o.inputs[1], Input::RightPress(Spot::Item(ui::CARDS + 2)));
        assert_eq!(o.inputs[3], Input::Keys(vec![Scan::plain(ui::MAX_KEY)]));
        for bad in [
            "a.toml --out x.png",
            "a.toml --step up",
            "--step up --out x.png",
            "a.toml --step north --out x.png",
            "a.toml --step up --out x.png --shown 2",
            "a.toml --step up --out x.png --type-shown 2",
            "a.toml --step up --out x.png --hero x",
            "a.toml --step up --out x.png --input fly:1",
            "a.toml --step up --out x.png --input click:card:7",
            "a.toml --step up --out x.png --input click:1,2,3",
            "a.toml --step up --out x.png --input key:f1",
            "a.toml --step up --out x.png --input type:\u{e9}",
            "a.toml --step up --out x.png --input clickmax",
            "a.toml --step up --out x.png --what 1",
            "a.toml --step",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
        for name in [
            "recruit",
            "cancel",
            "amount",
            "background",
            "home",
            "end",
            "backspace",
        ] {
            assert!(spot(name).is_ok() || key(name).is_ok(), "{name}");
        }
        assert!(key("enter").is_ok() && key("escape").is_ok());
    }
}
