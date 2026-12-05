//! `recruit`: the map's recruit dialog drawn from the engine's view (E24 M6 T2a,
//! `docs/epics/E24-design-m6.md` §6.4), for its recordings (`h3map.py recruit`, the runbook's
//! "The recruit dialog"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero stepped one tile onto a source (a dwelling, a Refugee
//! Camp) by the engine's `MoveHero` (`crate::army::stepped`), its hire question accepted (the
//! engine's `Consent::Accept`), then the engine's open hire laid out
//! (`h3_map_view::recruit::open`, in Red's colours at the dialog's own place), each card's
//! creature at the group and frame `--shown` gives it (the original's, read at its capture), then
//! the inputs in their order: the mouse over a point or an item (the status line), a click
//! (pressed and released there), a press, a move and a release apart (the bar dragged), a right
//! press, typed digits and keys by the original's scan codes. Each input over a point moves the
//! mouse there first, as the original's moves come before its press. Drawn alone on a black
//! screen (the host's masked), in the original's profile, while it is open: the box listed
//! (`box <x> <y> <width> <height>`) and what it holds (`recruit <card> <amount> <most>`). An
//! answer ends the inputs: `answer recruit <card> <amount>`, `answer cancel` or `answer creature
//! <card> <held>` (*provisional*: T2b plays them).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::Sources;
use h3_map_view::recruit::{self, Open};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::map::game::{command_to_engine, observe};
use h3_protocol::wire::game::{Answer as WireAnswer, Consent, Decision, GameCommand, OfferKind};
use h3_render::Bugs;
use h3_ui::edit::{self, Scan};
use h3_ui::recruit::{self as ui, Answer};
use h3_ui::ui::Item;

use crate::army;
use crate::creature::begin;
use crate::files;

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
    step: [i8; 2],
    hero: usize,
    shown: Vec<[u32; 2]>,
    inputs: Vec<Input>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// An item by its name in an input: a button, the edit, the bar's arrows, a card (`card:<i>`).
fn item(name: &str) -> Option<u16> {
    if let Some(card) = name.strip_prefix("card:") {
        let card = card.parse::<u16>().ok().filter(|c| *c < 4)?;
        return Some(ui::CARDS + card);
    }
    Some(match name {
        "max" => ui::MAX,
        "recruit" => ui::RECRUIT,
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
/// `move:<spot>`, `release`, `type:<characters>` (by the US layout's keys), `key:<name>`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    if text == "release" {
        return Ok(Input::Release);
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

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--shown
    /// <group>,<frame>]... [--input <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]`
    /// (`--shown` once per card, in their order).
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step, mut hero, mut shown, mut inputs) =
            (None, None, 0, Vec::new(), Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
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
                "--shown" => {
                    let pair = value
                        .split_once(',')
                        .and_then(|(g, f)| Some([g.parse().ok()?, f.parse().ok()?]))
                        .ok_or_else(|| {
                            format!("recruit: `--shown {value}` is no <group>,<frame>")
                        })?;
                    shown.push(pair);
                }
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

/// Whether `answer` ends the inputs (the host's to play).
const fn ends(answer: Answer) -> bool {
    matches!(
        answer,
        Answer::Recruit { .. } | Answer::Cancel | Answer::Creature { .. }
    )
}

/// The inputs given to `open` until one answers its host: that answer, else none.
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
                match open.dialog.press(at) {
                    answer if ends(answer) => answer,
                    _ => open.dialog.release(),
                }
            }
            Input::Press(spot) => {
                let at = point(open, *spot)?;
                open.dialog.hover(at);
                open.dialog.press(at)
            }
            Input::RightPress(spot) => {
                let at = point(open, *spot)?;
                open.dialog.hover(at);
                open.dialog.right_press(at)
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
                    if ends(last) {
                        break;
                    }
                }
                last
            }
        };
        if ends(answer) {
            return Ok(Some(answer));
        }
    }
    Ok(None)
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    army::stepped(&mut begun, options.step)?;
    // The source's question accepted (a dwelling's ADVEVENT 35, a Refugee Camp's 112).
    if let Some(Decision::Offer { offer }) = &begun.view.decision
        && matches!(offer.kind, OfferKind::Hire { .. })
    {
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
    }
    let layout = files::load_layout(&options.map)?;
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
    let mut open = recruit::open(&sources, &begun.view, (&layout.recruit, 0))
        .ok_or_else(|| format!("no hire open: {:?}", begun.view.decision))?;
    for (card, &shown) in options.shown.iter().enumerate() {
        open.dialog.show(card, shown);
    }
    let mut lines = Vec::new();
    let mut draws = Vec::new();
    match play(&mut open, &options.inputs)? {
        None => {
            let [x, y] = open.dialog.window.message.dialog.place;
            let [w, h] = ui::SIZE;
            lines.push(format!("box {x} {y} {w} {h}"));
            lines.push(format!(
                "recruit {} {} {}",
                open.dialog.selected(),
                open.dialog.amount(),
                open.dialog.most()
            ));
            draws = open
                .dialog
                .draws(&layout.player_palette)
                .into_iter()
                .map(Draw::Dialog)
                .collect();
        }
        Some(Answer::Recruit { card, amount }) => {
            lines.push(format!("answer recruit {card} {amount}"));
        }
        Some(Answer::Creature { card, held }) => {
            lines.push(format!("answer creature {card} {held}"));
        }
        Some(_) => lines.push("answer cancel".into()),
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

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_options_parse() {
        let o = Options::parse(&args(
            "a.toml --step up --out x.png --hero 1 --shown 2,3 --shown 0,1 --input click:max \
             --input rpress:card:2 --input type:12 --input key:m --input release --input \
             hover:10,20 --input move:right --input press:left --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.step, [0, -1]);
        assert_eq!(o.hero, 1);
        assert_eq!(o.shown, [[2, 3], [0, 1]]);
        assert_eq!(o.inputs.len(), 8);
        assert_eq!(o.inputs[1], Input::RightPress(Spot::Item(ui::CARDS + 2)));
        assert_eq!(o.inputs[3], Input::Keys(vec![Scan::plain(ui::MAX_KEY)]));
        for bad in [
            "a.toml --out x.png",
            "a.toml --step up",
            "--step up --out x.png",
            "a.toml --step north --out x.png",
            "a.toml --step up --out x.png --shown 2",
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
