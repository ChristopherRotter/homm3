//! `quest-log`: the quest log drawn from the engine's (E24 L9, `docs/epics/E24-design-last.md`
//! §9.94), for its recordings (`h3map.py quest-log`, the runbook's "The quest log"): a situation's
//! map begun by the engine as the creature dialog's (`crate::creature::begin_with`), each quest
//! object its `visits` name visited in their order by the engine's `MoveHero` of a hero of Red's
//! that stands beside its entrance (a question declined, the hero back on its tile after a hut's),
//! then the log of Red's view laid out (`h3_map_view::quest_log::rows`, `h3_ui::quest_log`), then
//! the inputs in their order: the mouse over a point or an item, a click (pressed and released
//! there), a press and a release apart, either button, Enter, Escape and Q.
//!
//! The engine's own draws first (`quest <x> <y> <variant> <seer or ->`, a line an entry of the
//! log, by its anchor): the harness writes them into the original's game, whose own differ. Drawn
//! alone on a black screen, in the original's profile, while it is open: its box (`box <x> <y>
//! <width> <height>`), the first quest shown and their count (`first <n> of <count>`); closed:
//! `answer closed`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::engine::Creatures;
use h3_map_view::quest_log::rows;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{command_to_engine, observe, reject};
use h3_protocol::wire::game::{
    AdventureCommand, Answer as WireAnswer, Consent, Decision, GameCommand, Pos,
};
use h3_render::Bugs;
use h3_ui::message::Key;
use h3_ui::quest_log::{self as ui, Answer, Open};
use h3_ui::ui::Item;

use crate::creature::{Begun, SEED, begin_with};
use crate::files;
use h3_battle_client::writes;

/// One input, in the order given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// The mouse over a point.
    Hover(Spot),
    /// The left button pressed and released at a point.
    Click(Spot),
    /// The left button pressed at a point.
    Press(Spot),
    /// The right button pressed at a point: nothing (the log has no right press's text).
    RightPress(Spot),
    /// The left button released.
    Release,
    /// The right button released.
    RightRelease,
    /// A key pressed and released: Enter, Escape or another, which does nothing.
    Key(Option<Key>),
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
    inputs: Vec<Input>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// A spot by its text: `ok`, `row:<0 to 15>` or `<x>,<y>`.
fn spot(text: &str) -> Result<Spot, String> {
    let wrong = || format!("quest-log: `{text}` is no spot");
    if text == "ok" {
        return Ok(Spot::Item(ui::OK));
    }
    if let Some(row) = text.strip_prefix("row:") {
        let row = row.parse::<usize>().ok().filter(|row| *row < ui::ROWS);
        return row.map(|row| Spot::Item(ui::row_id(row))).ok_or_else(wrong);
    }
    let (x, y) = text.split_once(',').ok_or_else(wrong)?;
    let number = |v: &str| v.parse::<i32>().map_err(|_| wrong());
    Ok(Spot::At([number(x)?, number(y)?]))
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `rpress:<spot>`,
/// `release`, `rrelease`, `key:<enter|escape|q>`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    match text {
        "release" => return Ok(Input::Release),
        "rrelease" => return Ok(Input::RightRelease),
        _ => {}
    }
    let wrong = || format!("quest-log: `{text}` is no input");
    let (verb, arg) = text.split_once(':').ok_or_else(wrong)?;
    Ok(match verb {
        "hover" => Input::Hover(spot(arg)?),
        "click" => Input::Click(spot(arg)?),
        "press" => Input::Press(spot(arg)?),
        "rpress" => Input::RightPress(spot(arg)?),
        "key" => Input::Key(match arg {
            "enter" => Some(Key::Ok),
            "escape" => Some(Key::Cancel),
            "q" => None,
            _ => return Err(wrong()),
        }),
        _ => return Err(wrong()),
    })
}

impl Options {
    /// Parses `<situation.toml> --out <png> [--input <input>]... [--install <dir>] [--map <dir>]
    /// [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut inputs) = (None, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("quest-log: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--input" => inputs.push(input(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("quest-log: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("quest-log: which situation?")?,
            inputs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("quest-log: --out is required")?,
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
            eprintln!("quest-log: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The entrance of the quest object anchored on `at` with the DEF `def`: a Quest Guard's own
/// tile, a Seer's Hut's the one west of it (`Objects.txt`'s masks).
fn entrance(def: &str, at: [u8; 2]) -> Result<[i32; 2], String> {
    let [x, y] = at.map(i32::from);
    let def = def.to_ascii_lowercase();
    if def.starts_with("avxbor") {
        Ok([x, y])
    } else if def.starts_with("avxsee") {
        Ok([x - 1, y])
    } else {
        Err(format!("{def} at {at:?} holds no quest"))
    }
}

/// `command` played by Red in the engine, its view taken again.
fn play(begun: &mut Begun, command: GameCommand) -> Result<(), String> {
    let red = PlayerId::new(0);
    let engine = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
    let actor = Actor::Player(red);
    h3_game::apply(&mut begun.state, &begun.rules, actor, engine, &mut NoopSink)
        .map_err(|e| format!("the engine refused {:?}", reject(e)))?;
    begun.view = observe(&begun.state, &begun.rules, h3_game::Viewer::Player(red));
    Ok(())
}

/// The quest object at `to` visited by a hero of Red's beside it, which goes back to its tile when
/// it stepped onto it; a question the quest's check opened declined.
fn visit(begun: &mut Begun, to: [i32; 2]) -> Result<(), String> {
    let far = |p: Pos| {
        let [dx, dy] = [i32::from(p.x) - to[0], i32::from(p.y) - to[1]];
        dx.abs().max(dy.abs())
    };
    let own = |begun: &Begun| {
        let heroes = begun.view.adventure.heroes.iter();
        (heroes.filter(|h| h.own.is_some()))
            .map(|h| (h.id, h.pos))
            .find(|&(_, pos)| far(pos) == 1)
    };
    let (hero, home) = own(begun).ok_or_else(|| format!("no hero of Red's beside {to:?}"))?;
    let tile = |[x, y]: [i32; 2]| -> Result<Pos, String> {
        let on = |v: i32| u16::try_from(v).map_err(|_| format!("{to:?} is off the map"));
        Ok(Pos {
            x: on(x)?,
            y: on(y)?,
            level: home.level,
        })
    };
    let walk = |path: Vec<Pos>| GameCommand::Adventure {
        command: AdventureCommand::MoveHero { hero, path },
    };
    play(begun, walk(vec![tile(to)?]))?;
    if matches!(begun.view.decision, Some(Decision::Offer { .. })) {
        let consent = Consent::Decline;
        let answer = WireAnswer::Offer { consent };
        play(begun, GameCommand::Answer { answer })?;
    }
    let moved = (begun.view.adventure.heroes.iter()).any(|h| h.id == hero && h.pos != home);
    if moved {
        play(begun, walk(vec![home]))?;
    }
    Ok(())
}

/// The point on the screen of `spot` in the open log.
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(id) => {
            let dialog = &open.window.message.dialog;
            let ([x, y], [w, h]) = (dialog.item(id).and_then(Item::area))
                .ok_or_else(|| format!("the log has no item {id}"))?;
            let [px, py] = dialog.place;
            Ok([px + x + w / 2, py + y + h / 2])
        }
    }
}

/// The inputs given to `open` in their order: whether it closed.
fn given(open: &mut Open, inputs: &[Input]) -> Result<bool, String> {
    for input in inputs {
        let answer = match *input {
            Input::Hover(spot) => {
                let at = point(open, spot)?;
                open.moved(at)
            }
            Input::Click(spot) => {
                let at = point(open, spot)?;
                open.moved(at);
                open.press(at);
                open.release()
            }
            Input::Press(spot) => {
                let at = point(open, spot)?;
                open.moved(at);
                open.press(at)
            }
            Input::RightPress(spot) => {
                let at = point(open, spot)?;
                open.moved(at)
            }
            Input::Release => open.release(),
            Input::RightRelease if open.holds_mouse() => open.release(),
            Input::RightRelease | Input::Key(None) => Answer::Nothing,
            Input::Key(Some(key)) => {
                open.key(key, "key");
                open.key_up("key")
            }
        };
        if answer == Answer::Closed {
            return Ok(true);
        }
    }
    Ok(false)
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(&options.file)
        .map_err(|e| format!("{}: {e}", options.file.display()))?;
    let situation = Situation::parse(&text).map_err(|e| e.to_string())?;
    let (install, packs) = (&options.install, &options.packs);
    let mut begun = begin_with(&options.file, (install, packs), (0, SEED), &|_, _| {})?;
    for visited in (situation.visits.iter()).filter(|v| v.visited == Some(true)) {
        let object = (situation.objects.iter())
            .find(|o| o.at == visited.at)
            .ok_or_else(|| format!("no object at {:?}", visited.at))?;
        visit(&mut begun, entrance(&object.def, object.at)?)?;
    }
    let layout = files::load_layout(&options.map)?;
    let lods = files::read_archives(install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(install, &options.map, &archives)?;
    let view = &begun.view;
    let mut lines: Vec<String> = (view.quests.iter())
        .map(|q| {
            let seer = q.seer.map_or_else(|| "-".to_string(), |s| s.to_string());
            format!("quest {} {} {} {seer}", q.anchor.x, q.anchor.y, q.variant)
        })
        .collect();
    let creatures = Creatures::new(&begun.rules);
    let quests = rows(&catalogue, &view.quests, &view.hero_looks, &creatures);
    let bugs = Bugs::Original;
    let mut open = Open::new(&layout.quest_log, quests, bugs);
    let mut draws = Vec::new();
    if given(&mut open, &options.inputs)? {
        lines.push("answer closed".into());
    } else {
        let ([x, y], [w, h]) = (ui::PLACE, ui::SIZE);
        lines.push(format!("box {x} {y} {w} {h}"));
        lines.push(format!("first {} of {}", open.first(), open.quests().len()));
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
    let mut batch = Batch::default();
    for name in batch::names(&scene) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_options_parse() {
        let o = Options::parse(&args(
            "a.toml --out x.png --input click:ok --input rpress:row:3 --input key:enter \
             --input key:escape --input key:q --input release --input rrelease \
             --input hover:10,20 --input press:5,6 --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.inputs.len(), 9);
        assert_eq!(o.inputs[0], Input::Click(Spot::Item(ui::OK)));
        assert_eq!(o.inputs[1], Input::RightPress(Spot::Item(4)));
        assert_eq!(
            o.inputs[2..5],
            [
                Input::Key(Some(Key::Ok)),
                Input::Key(Some(Key::Cancel)),
                Input::Key(None),
            ]
        );
        assert_eq!(o.inputs[7], Input::Hover(Spot::At([10, 20])));
        for bad in [
            "a.toml",
            "--out x.png",
            "a.toml --out",
            "a.toml --out x.png --step up",
            "a.toml --out x.png --input fly:1",
            "a.toml --out x.png --input ok",
            "a.toml --out x.png --input click:row:16",
            "a.toml --out x.png --input click:x,1",
            "a.toml --out x.png --input click:cancel",
            "a.toml --out x.png --input key:f1",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_quest_object_s_entrance() {
        assert_eq!(entrance("AVXseer0.def", [3, 4]), Ok([2, 4]));
        assert_eq!(entrance("avxbor80.def", [3, 4]), Ok([3, 4]));
        assert!(entrance("AVWpikx0.def", [3, 4]).is_err());
    }
}
