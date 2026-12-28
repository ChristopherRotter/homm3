//! `army`: the map's army dialog drawn from the engine's view (E24 M6 T1c1, `docs/epics/E24-design-m6.md`
//! §6.3), for its recordings (`h3map.py army`, the runbook's "The army dialog"): a situation's map
//! begun by the engine as the creature dialog's (`crate::creature::begin`), Red's hero stepped by
//! one tile (`--step`, the engine's `MoveHero`) onto an own mine or an event whose creatures find
//! no room (since E24 M6 T4a onto a garrison of its team: its exchange), the engine's army dialog
//! shown (`h3_map_view::army::open`, in Red's colours at its own place), then the inputs in their
//! order: the mouse over a point or an item (the status line), a
//! click (pressed and released there), a press, a move and a release apart (the split dialog's
//! bar), the right button pressed there and held (`rpress`) or released, Shift held down or let
//! go, keys and typed text. Each input over a point moves the mouse there first, as the
//! original's moves come before its press. Since E24 M6 T1c2 a click's moves are the engine's: a
//! merge, a move or a swap its `Move`, a window the dialog opens laid out over it
//! (`h3_map_view::army::child`: the creature dialog at (119, 20) with its Dismiss and question,
//! held by the right button, the split dialog; the hero screen none, its notice play's), each
//! command it answers applied in-process and the dialog given the engine's view again
//! (`army::again`); the OK the decision's `Close`. Drawn alone on a black screen (the host's
//! masked), in the original's profile, while it is open: the boxes listed (`box <x> <y> <width>
//! <height>`, the dialog's first), the status line's text (`status <text>`), the mode a press
//! would click in (`mode <Debug>`), each command (`command <Debug>`, `refused <Debug>`) and
//! window opened (`opened <Debug>`); closed by its OK: `answer ok`, the armies the engine held at
//! the OK (`upper` the group's, the mine's guards or the garrison's, `lower` the hero's: `army <bar>
//! <slot>:<number>:<count> ...`) and the hero's after the close (`army hero ...`). `--shown <g>,<f>`
//! the creature dialog's picture's group and frame (the original's at the capture).
//! *Provisional* (the agent's): the command's form.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, NoopSink};
use h3_map_view::army::{self, Answer, Child, Kit, Open};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::{self, Sources};
use h3_map_view::garrison::{Bar, SLOTS};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::map::game::{command_to_engine, events, observe};
use h3_protocol::wire::game::{
    AdventureCommand, Answer as WireAnswer, ArmyStack, Decision, GameCommand, GameEvent, Pos,
};
use h3_render::Bugs;
use h3_ui::edit::{self, Scan};
use h3_ui::stats::{self, Memory};
use h3_ui::ui::Item;
use h3_ui::{message, split as split_ui};

use crate::creature::{Begun, begin, popup, treasury};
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
    /// The right button pressed at a point, the mouse moved there first (held until
    /// [`Input::RightRelease`]).
    RightPress(Spot),
    /// The right button released.
    RightRelease,
    /// Shift held down (`true`) or let go.
    Shift(bool),
    /// Keys pressed and released, by the original's scan codes.
    Keys(Vec<Scan>),
    /// Red's hero stepped by one tile that way (the engine's `MoveHero`; after the OK: walked off
    /// the mine and on again), the army dialog its step opens shown.
    Step([i8; 2]),
}

/// Where an input points: a point on the screen, an item's centre (the topmost box's that has
/// it: a window over the dialog first), or an arrow of the split dialog's bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id.
    Item(u16),
    /// The split dialog's bar's left (`false`) or right arrow.
    Arrow(bool),
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    step: [i8; 2],
    hero: usize,
    inputs: Vec<Input>,
    shown: Option<[u32; 2]>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// An item by its name in an input: `upper:<slot>` and `lower:<slot>` (the slot's selection
/// frame, the hover's), `portrait`, `crest`, `split`, `background`; the topmost box's `ok`, a
/// creature dialog's `dismiss`, `morale` and `luck` (their descriptions' right presses, E24 M6
/// T6h), a question's `yes` and `no`, a split dialog's `cancel`, `source` and `target` (its
/// edits).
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
        "dismiss" => stats::DISMISS,
        "morale" => stats::MORALE,
        "luck" => stats::LUCK,
        "yes" => message::YES,
        "no" => message::NO,
        "cancel" => split_ui::CANCEL,
        "source" => split_ui::SOURCE,
        "target" => split_ui::TARGET,
        _ => return None,
    })
}

/// A key by its name: the original's scan code.
fn key(name: &str) -> Result<Scan, String> {
    let code = match name {
        "backspace" => edit::BACKSPACE,
        "d" => army::SPLIT_KEY,
        "enter" => edit::RETURN,
        "escape" => edit::ESCAPE,
        other => return Err(format!("army: no key `{other}`")),
    };
    Ok(Scan::plain(code))
}

/// A spot by its text: an item's name, `left` or `right` (the split dialog's bar's arrows) or
/// `<x>,<y>`.
fn spot(text: &str) -> Result<Spot, String> {
    if let Some(id) = item(text) {
        return Ok(Spot::Item(id));
    }
    match text {
        "left" => return Ok(Spot::Arrow(false)),
        "right" => return Ok(Spot::Arrow(true)),
        _ => {}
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

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `move:<spot>`,
/// `release`, `rpress:<spot>`, `rrelease`, `down:shift`, `up:shift`, `type:<characters>` (by the
/// US layout's keys), `key:<name>`, `step:<up|down|left|right>`.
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
        .ok_or_else(|| format!("army: `{text}` is no input"))?;
    Ok(match (verb, arg) {
        ("hover", _) => Input::Hover(spot(arg)?),
        ("click", _) => Input::Click(spot(arg)?),
        ("press", _) => Input::Press(spot(arg)?),
        ("move", _) => Input::Move(spot(arg)?),
        ("rpress", _) => Input::RightPress(spot(arg)?),
        ("down", "shift") => Input::Shift(true),
        ("up", "shift") => Input::Shift(false),
        ("type", _) => Input::Keys(
            arg.bytes()
                .map(|c| edit::scan_of(c).ok_or_else(|| format!("army: no key types `{c}`")))
                .collect::<Result<_, _>>()?,
        ),
        ("key", _) => Input::Keys(vec![key(arg)?]),
        ("step", _) => Input::Step(step(arg)?),
        _ => return Err(format!("army: `{text}` is no input")),
    })
}

/// A step by its name: the tile's offset.
pub(crate) fn step(name: &str) -> Result<[i8; 2], String> {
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
    /// <input>]... [--shown <group>,<frame>] [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step_by, mut hero, mut inputs) = (None, None, 0, Vec::new());
        let mut shown = None;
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
                "--shown" => {
                    let pair = value
                        .split_once(',')
                        .and_then(|(g, f)| g.parse().ok().zip(f.parse().ok()))
                        .ok_or_else(|| format!("army: `--shown {value}` is no <group>,<frame>"))?;
                    shown = Some([pair.0, pair.1]);
                }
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
            shown,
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

/// The point on the screen of `spot` over the open dialog: an item of the topmost box that has
/// it (the window over the dialog first).
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let centre = |message: &message::MessageBox, id: u16| {
        let [px, py] = message.dialog.place;
        message
            .dialog
            .item(id)
            .and_then(Item::area)
            .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
    };
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Arrow(right) => match open.child() {
            Some(Child::Split(s)) => {
                let [px, py] = s.dialog.window.message.dialog.place;
                let bar = s.dialog.bar().look();
                let [bx, by] = [px + bar.at[0], py + bar.at[1]];
                let half = bar.button / 2;
                let x = if right {
                    bx + bar.size[0] - half
                } else {
                    bx + half
                };
                Ok([x, by + bar.size[1] / 2])
            }
            _ => Err("no split dialog shows its bar".into()),
        },
        Spot::Item(id) => {
            let over = match open.child() {
                Some(Child::Creature(c) | Child::Held(c)) => {
                    let asked = c.asked.as_ref().and_then(|a| centre(&a.message, id));
                    asked.or_else(|| centre(&c.modal.open.message, id))
                }
                Some(Child::Split(s)) => centre(&s.dialog.window.message, id),
                Some(Child::Notice(n)) => centre(&n.message, id),
                None => None,
            };
            over.or_else(|| centre(&open.window.message, id))
                .ok_or_else(|| format!("no box shows item {id}"))
        }
    }
}

/// Where the dialog runs: the engine's game, what the dialog's windows are laid out with, and
/// the report's lines.
struct Run<'a> {
    begun: &'a mut Begun,
    sources: &'a Sources<'a>,
    kit: Kit<'a>,
    layout: &'a army::ArmyLayout,
    portraits: &'a [String],
    /// A held description's layout, and the batch its fonts are decoded in (E24 M6 T6h).
    message: &'a message::MessageLayout,
    fonts: &'a Batch,
    lines: Vec<String>,
}

impl Run<'_> {
    /// `answer` played through: a window laid out and given, a command applied by the engine and
    /// the dialog given its view again; whether the OK closed it (the decision's `Close` played).
    fn play(&mut self, open: &mut Open, mut answer: Answer) -> Result<bool, String> {
        loop {
            answer = match answer {
                Answer::Nothing | Answer::Changed => return Ok(false),
                Answer::Open(opening) => {
                    self.lines.push(format!("opened {opening:?}"));
                    let child = army::child(open, &self.kit, &self.begun.view, opening);
                    open.give(child)
                }
                Answer::Described(text, picture) => {
                    let popup = popup(
                        self.fonts,
                        self.message,
                        (text, picture),
                        (self.kit.player, Bugs::Original),
                    )?;
                    self.lines.push("described".into());
                    open.describe(popup)
                }
                Answer::Command(command) => {
                    self.lines.push(format!("command {command:?}"));
                    if let Some(why) = self.apply(command)? {
                        self.lines.push(format!("refused {why}"));
                    }
                    army::again(
                        open,
                        self.sources,
                        &self.begun.view,
                        (self.layout, self.portraits),
                    );
                    return Ok(false);
                }
                Answer::Ok => {
                    let army = open.army();
                    for (bar, stacks) in [("upper", &army.upper), ("lower", &army.lower)] {
                        let listed = stacks
                            .iter()
                            .zip(0..)
                            .filter_map(|(s, slot)| {
                                s.as_ref()
                                    .map(|s| format!("{slot}:{}:{}", s.creature, s.count))
                            })
                            .collect::<Vec<_>>();
                        self.lines.push(format!("army {bar} {}", listed.join(" ")));
                    }
                    let close = GameCommand::Answer {
                        answer: WireAnswer::Close {},
                    };
                    if let Some(why) = self.apply(close)? {
                        return Err(format!("the engine refused the close: {why}"));
                    }
                    let hero = listed(self.begun, self.sources.tables, self.begun.hero);
                    self.lines.push("answer ok".into());
                    self.lines.push(format!("army hero {hero}"));
                    self.lines.push(treasury(self.begun));
                    return Ok(true);
                }
            };
        }
    }

    /// The army dialog of the engine's view now, if it has one (a step's): since E24 M6 T4a a
    /// garrison's exchange too.
    fn open(&self) -> Result<Option<Open>, String> {
        if !matches!(
            self.begun.view.decision,
            Some(Decision::ArmyDialog { .. } | Decision::Exchange { .. })
        ) {
            return Ok(None);
        }
        let shown = army::open(
            self.sources,
            &self.begun.view,
            (self.layout, self.portraits, 0),
            Memory::new(Bugs::Original),
        );
        shown.map(Some).ok_or_else(|| {
            format!(
                "the army dialog does not show: {:?}",
                self.begun.view.decision
            )
        })
    }

    /// `command` played by Red in the engine, its view taken again: why the engine refused it,
    /// none when it took it.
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
        Ok(done.err().map(|e| format!("{e:?}")))
    }
}

/// The inputs given in order to the dialog shown (`open`: none once its OK closed it, until a
/// step opens another): the dialog shown after them, if any.
fn play(open: Option<Open>, run: &mut Run<'_>, inputs: &[Input]) -> Result<Option<Open>, String> {
    let mut shift = false;
    let mut shown = open;
    for input in inputs {
        if let Input::Step(by) = input {
            stepped(run.begun, *by)?;
            run.lines.push(format!("stepped {by:?}"));
            shown = run.open()?;
            continue;
        }
        if let Input::Shift(down) = input {
            // A key alone moves no mouse: the hover sees Shift at the next move.
            shift = *down;
            continue;
        }
        let Some(open) = shown.as_mut() else {
            return Err(format!("no army dialog shows for {input:?}"));
        };
        let answer = match input {
            Input::Hover(spot) => {
                open.moved(point(open, *spot)?, shift);
                Answer::Nothing
            }
            Input::Click(spot) => {
                let p = point(open, *spot)?;
                open.moved(p, shift);
                let pressed = open.press(p, shift);
                if run.play(open, pressed)? {
                    shown = None;
                    continue;
                }
                open.release()
            }
            Input::Press(spot) => {
                let p = point(open, *spot)?;
                open.moved(p, shift);
                open.press(p, shift)
            }
            Input::Move(spot) => {
                open.moved(point(open, *spot)?, shift);
                Answer::Nothing
            }
            Input::Release => open.release(),
            Input::RightPress(spot) => {
                let p = point(open, *spot)?;
                open.moved(p, shift);
                open.right_press(p, shift)
            }
            Input::RightRelease => open.right_release(),
            Input::Keys(scans) => {
                let mut last = Answer::Nothing;
                for scan in scans {
                    let by = format!("{:#x}", scan.code);
                    let down = open.key(*scan, &by);
                    if run.play(open, down)? {
                        break;
                    }
                    last = open.key_up(&by);
                    if !matches!(last, Answer::Nothing | Answer::Changed) {
                        break;
                    }
                }
                last
            }
            Input::Shift(_) | Input::Step(_) => Answer::Nothing,
        };
        if run.play(open, answer)? {
            shown = None;
        }
    }
    Ok(shown)
}

/// Red's hero `hero` stepped by `by` in `begun`'s game (the engine's `MoveHero` to the next
/// tile): its view after, and the events Red was told (a Den of Thieves' guild: E24 M7 T9).
pub(crate) fn stepped(begun: &mut Begun, by: [i8; 2]) -> Result<Vec<GameEvent>, String> {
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
    let mut told = Vec::new();
    h3_game::apply(
        &mut begun.state,
        &begun.rules,
        Actor::Player(red),
        engine,
        &mut told,
    )
    .map_err(|e| format!("the engine refused the step: {e:?}"))?;
    let red = h3_game::Viewer::Player(red);
    begun.view = observe(&begun.state, &begun.rules, red);
    Ok(events(&told, red))
}

/// Hero `hero`'s army in `begun`'s view as the report lists it (`<slot>:<number>:<count>`, the
/// creature's original number by the battle's asset tables): an own hero's, or since E24 M6
/// T4b3b an ally's as the view gives it (`HeroInfo::army`, GAM-TEM-004).
pub(crate) fn listed(begun: &Begun, tables: &h3_view::tables::Tables, hero: u16) -> String {
    let view = &begun.view;
    let allied = || {
        view.heroes
            .iter()
            .find(|h| h.id == hero)
            .and_then(|h| h.quick.as_ref())
            .and_then(|quick| quick.army.as_deref())
    };
    let army: &[ArmyStack] = view
        .adventure
        .heroes
        .iter()
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_ref())
        .map(|own| &own.army[..])
        .or_else(allied)
        .unwrap_or(&[]);
    army.iter()
        .map(|s| {
            let number = begun
                .manifest
                .keys
                .creatures
                .get(usize::from(s.creature))
                .and_then(|k| tables.creatures.get(k))
                .map_or(-1, |e| i32::from(e.original));
            format!("{}:{number}:{}", s.slot, s.count)
        })
        .collect::<Vec<_>>()
        .join(" ")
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
    let bugs = Bugs::Original;
    let question = {
        let font = |n: &str| {
            batch
                .font(&n.to_ascii_uppercase())
                .ok_or_else(|| format!("{n}: not decoded"))
        };
        let fonts = (
            font(&layout.message.font)?,
            font(&layout.message.caption_font)?,
        );
        creature::question(&layout.message, fonts, &catalogue, (0, bugs))
    };
    let manifest = begun.manifest.clone();
    let rules = begun.rules.clone();
    let sources = Sources {
        manifest: &manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let portraits = &map_tables.map.status.portraits;
    let parts = (&archives[..], &layout.message, &map_tables.map, &catalogue);
    let asks =
        |upgrade: &creature::Upgrade| crate::hero::upgrade_box(parts, upgrade, (0, bugs)).ok();
    let mut run = Run {
        begun: &mut begun,
        sources: &sources,
        kit: Kit {
            sources: &sources,
            stats: &layout.stats,
            sizes,
            question: &question,
            upgrade: &asks,
            split: &layout.split,
            hero: None,
            player: 0,
        },
        layout: &layout.army,
        portraits,
        message: &layout.message,
        fonts: &batch,
        lines: Vec::new(),
    };
    let open = run.open()?.ok_or_else(|| {
        format!(
            "no army dialog after the step: {:?}",
            run.begun.view.decision
        )
    })?;
    let shown = play(Some(open), &mut run, &options.inputs)?;
    let mut lines = core::mem::take(&mut run.lines);
    let mut draws = Vec::new();
    if let Some(open) = shown {
        for [x, y, w, h] in open.boxes() {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        lines.push(format!("status {}", open.status()));
        lines.push(format!("mode {:?}", open.mode()));
        let mut shown = open.clone();
        if let (Some([group, frame]), Some(Child::Creature(c) | Child::Held(c))) =
            (options.shown, shown.child_mut())
        {
            for item in &mut c.modal.open.message.dialog.items {
                if let Item::Def(d) = item
                    && d.id == stats::CREATURE
                {
                    (d.group, d.frame) = (group, frame);
                }
            }
        }
        draws = shown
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
