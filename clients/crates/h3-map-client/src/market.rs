//! `market`: the map's Trading Post's window drawn from the engine's view (E24 M6 T6d1,
//! `docs/epics/E24-design-m6.md` §6.37; since T6d2 a Freelancer's Guild's, §6.38; since T6d3a a
//! Black Market's, §6.39; since T6d3b a town's Marketplace with its Artifact Merchants, its
//! screen 3, §6.40), for its
//! recordings (`h3map.py market`, the runbook's "The market"): a situation's map begun by the
//! engine as the creature dialog's (`crate::creature::begin`), Red's hero stepped one tile onto the
//! market by the engine's `MoveHero` (`crate::army::stepped`) or, with `--town`, the town's market
//! opened by the engine's `TownCommand::Market` (its visitor the window's hero; screen 3's worn
//! positions through the hero screen's layout, `h3_map_view::hero::engine_worn`, in the original's
//! profile), then the engine's open market laid
//! out (`h3_map_view::market::open`, in Red's colours at the window's place, the creatures by
//! their original numbers), then the inputs in their order: the mouse over a point or an item (the
//! status line), a click (pressed and released there), a press and a release apart, the right
//! button pressed (on screen 4's slot the creature dialog of the hero's stack held over the
//! window: `h3_map_view::creature::open` unmodal at (119, 20); on screen 2's entry its artifact's
//! box, `h3_map_view::hero::artifact_box` as the hero screen lays it out; on screen 3's place the
//! artifact it names) and released, Enter, Escape, Left and Right (screen 3's arrows). Screen 3's
//! war machine or book pressed lays out GENRLTXT 22's OK box over the window, centred, as the
//! hero screen's boxes (`crate::hero::told_box`). Each input over a point moves the mouse there
//! first.
//!
//! The window's answers are the engine's, played in-process: Trade's `MarketAnswer::Trade` or
//! `Transfer`, `Sell`, `Buy`, OK's `Leave`, each listed (`command <Debug>`, `refused <text>`).
//! Drawn alone on a black screen, in the original's profile, while it is open: the boxes listed
//! (`box <x> <y> <width> <height>`: the window's, then the dialog held over it), the screen
//! (`screen <n>`), the picks (`picks <given|-> <wanted|->`), the bar (`amount <amount> <most>`)
//! and the status line (`status <text>`); closed: `answer closed`, each player's treasury after
//! (`treasury <colour> <seven amounts>`), for a window with screen 4 the hero's army after by slot
//! (`army` and seven `<creature>x<count>`, the original's numbers, or `-`) and for a window with
//! screen 2 (a town's with screen 3 too) the hero's artifacts after (`artifacts <worn>
//! <backpack>`: the worn ones' numbers in
//! ascending order, the backpack's in its order, each comma-separated or `-`); each player's
//! treasury before the inputs first (`before <colour> <seven amounts>`) and, with screen 2, the
//! engine's stock as it opened (`stock` and seven artifact numbers, -1 for an entry sold) for the
//! harness to write into the original's market.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_formats::lod::LodArchive;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::compose;
use h3_map_view::creature::{self as stack, At, HERO_SCREEN, Sources};
use h3_map_view::gained;
use h3_map_view::hero::{Told, engine_worn};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::market::{self, After, Answer, Held, Open, Sale};
use h3_map_view::scene::{Draw, Scene};
use h3_protocol::map::game::{command_to_engine, observe, reject};
use h3_protocol::wire::game::{GameCommand, HeroDetails, Manage, MarketScreen, TownCommand};
use h3_render::Bugs;
use h3_ui::edit::{self, Scan};
use h3_ui::market as ui;
use h3_ui::message::Style;
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::ui::Item;
use h3_view::tables::Tables;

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

/// Where an input points: a point on the screen, an item's centre, or one of the bar's arrows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id.
    Item(u16),
    /// The bar's left (false) or right (true) arrow's centre.
    Arrow(bool),
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    /// The step onto a map market, or the anchor of the town whose market opens.
    open: Opening,
    hero: usize,
    inputs: Vec<Input>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// How the market opens: Red's hero stepped onto a map market, or a town's market by its anchor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Opening {
    /// The step.
    Step([i8; 2]),
    /// The town's anchor.
    Town([u8; 2]),
}

/// An item by its name: `trade`, `max`, `ok`, the screens' buttons (`resources`, `transfer`,
/// `to-artifacts`, `to-sale`), `give:<r>` (the left panel's resource), `take:<r>` (screens 0's
/// and 4's right panel's), `player:<k>` (screen 1's recipient), `slot:<k>` (screen 4's army's
/// slot), `place:<p>` (screen 3's place's frame, 0 to 22), `backpack-left`, `backpack-right`
/// (screen 3's arrows), `background`.
fn item(name: &str) -> Option<u16> {
    let indexed = |prefix: &str, first: u16, count: u16| {
        let k = name
            .strip_prefix(prefix)?
            .parse::<u16>()
            .ok()
            .filter(|k| *k < count)?;
        Some(first + k)
    };
    indexed("give:", ui::GIVE, 7)
        .or_else(|| indexed("take:", ui::TAKE, 7))
        .or_else(|| indexed("player:", ui::RECIPIENTS, 7))
        .or_else(|| indexed("slot:", ui::SLOTS, 7))
        .or_else(|| indexed("place:", ui::SALE_FRAMES, 23))
        .or(match name {
            "trade" => Some(ui::TRADE),
            "max" => Some(ui::MAX),
            "ok" => Some(ui::OK),
            "resources" => Some(ui::TO_SCREEN),
            "transfer" => Some(ui::TO_SCREEN + 1),
            "to-artifacts" => Some(ui::TO_SCREEN + 2),
            "to-sale" => Some(ui::TO_SCREEN + 3),
            "backpack-left" => Some(ui::BACKPACK_LEFT),
            "backpack-right" => Some(ui::BACKPACK_RIGHT),
            "background" => Some(ui::BACKGROUND),
            _ => None,
        })
}

/// A spot by its text: an item's name, `bar-left`, `bar-right` or `<x>,<y>`.
fn spot(text: &str) -> Result<Spot, String> {
    match text {
        "bar-left" => return Ok(Spot::Arrow(false)),
        "bar-right" => return Ok(Spot::Arrow(true)),
        _ => {}
    }
    if let Some(id) = item(text) {
        return Ok(Spot::Item(id));
    }
    let number = |v: &str| {
        v.parse::<i32>()
            .map_err(|_| format!("market: `{text}` is no spot"))
    };
    match text.split(',').collect::<Vec<_>>()[..] {
        [x, y] => Ok(Spot::At([number(x)?, number(y)?])),
        _ => Err(format!("market: `{text}` is no spot")),
    }
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `rpress:<spot>`,
/// `release`, `rrelease`, `key:<enter|escape|left|right>`.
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
        .ok_or_else(|| format!("market: `{text}` is no input"))?;
    Ok(match verb {
        "hover" => Input::Hover(spot(arg)?),
        "click" => Input::Click(spot(arg)?),
        "press" => Input::Press(spot(arg)?),
        "rpress" => Input::RightPress(spot(arg)?),
        "key" => Input::Key(Scan::plain(match arg {
            "enter" => edit::RETURN,
            "escape" => edit::ESCAPE,
            "left" => edit::LEFT,
            "right" => edit::RIGHT,
            other => return Err(format!("market: no key `{other}`")),
        })),
        _ => return Err(format!("market: `{text}` is no input")),
    })
}

impl Options {
    /// Parses `<situation.toml> (--step <up|down|left|right> | --town <x>,<y>) --out <png>
    /// [--hero <k>] [--input <input>]... [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut open, mut hero, mut inputs) = (None, None, 0, Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("market: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--step" => {
                    let step = army::step(value).map_err(|e| e.replace("army", "market"))?;
                    open = Some(Opening::Step(step));
                }
                "--town" => {
                    let at = value
                        .split_once(',')
                        .and_then(|(x, y)| Some([x.parse().ok()?, y.parse().ok()?]))
                        .ok_or_else(|| format!("market: `--town {value}` is no <x>,<y>"))?;
                    open = Some(Opening::Town(at));
                }
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("market: `--hero {value}` is no number"))?;
                }
                "--input" => inputs.push(input(value)?),
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("market: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("market: which situation?")?,
            open: open.ok_or("market: --step or --town is required")?,
            hero,
            inputs,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("market: --out is required")?,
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
            eprintln!("market: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The point on the screen of `spot` in the open window.
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let window = &open.window.window;
    let [px, py] = window.dialog.place;
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(id) => window
            .dialog
            .item(id)
            .and_then(Item::area)
            .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
            .ok_or_else(|| format!("the window shows no item {id}")),
        Spot::Arrow(right) => {
            let look = open.window.bar().look();
            let [x, y] = look.at;
            let half = look.button / 2;
            let x = if right {
                x + look.size[0] - half
            } else {
                x + half
            };
            Ok([px + x, py + y + look.size[1] / 2])
        }
    }
}

/// Where the window runs: the engine's game, the report's lines and what a held creature dialog
/// is laid out with.
struct Run<'a> {
    begun: &'a mut Begun,
    lines: Vec<String>,
    kit: Kit<'a>,
    /// The combinations asked of (E24 M6 T6h, design-m6 §6.48; the situations' maps are SoD's),
    /// the one whose question is over the window and those to assemble at the close.
    remembered: BTreeSet<u32>,
    asked: Option<u32>,
    assembles: Vec<u32>,
}

/// What a right press's creature dialog or artifact's box is laid out with: the map client's
/// layout, the battle's asset tables, the map's art, the catalogue, the archives and the batch its
/// fonts and pictures go into.
struct Kit<'a> {
    layout: &'a AdventureLayout,
    tables: &'a Tables,
    art: &'a h3_map_view::tables::ViewArt,
    catalogue: &'a Catalogue,
    archives: &'a [LodArchive<'a>],
    batch: &'a mut Batch,
}

impl Run<'_> {
    /// `answer` played through: a command applied by the engine and the window given its view
    /// after it, a box laid out over the window (since E24 M6 T6h a purchase's combination
    /// question before the window shows the purchase, its yes' assembly the engine's at the
    /// close); whether the window closed.
    fn play(&mut self, open: &mut Open, answer: Answer) -> Result<bool, String> {
        let command = match answer {
            Answer::Command(command) => command,
            Answer::Told(text) => {
                self.tell(open, &Told::plain(text), Style::Ok)?;
                return Ok(false);
            }
            Answer::Asked(yes) => {
                let whole = self.asked.take().filter(|_| yes);
                self.assembles.extend(whole);
                open.after(self.kit.catalogue, &self.begun.view);
                return Ok(false);
            }
            Answer::Nothing | Answer::Changed => return Ok(false),
        };
        self.lines.push(format!("command {command:?}"));
        let before = self.details();
        if let Some(why) = self.apply(command)? {
            self.lines.push(format!("refused {why}"));
            return Ok(open.refused(self.kit.catalogue, &self.begun.view) == After::Closed);
        }
        let core = self.begun.rules.core();
        let gain = before.zip(self.details());
        let done = gain.map(|(b, a)| gained::completed(core, (&b, &a), &mut self.remembered));
        if let Some(done) = done.and_then(|mut done| done.pop()) {
            self.asked = Some(done.whole);
            let told = h3_map_view::hero::assembly(self.kit.catalogue, done.whole);
            self.tell(open, &told, Style::OkCancel)?;
            return Ok(false);
        }
        if open.after(self.kit.catalogue, &self.begun.view) != After::Closed {
            return Ok(false);
        }
        for whole in std::mem::take(&mut self.assembles) {
            let hero = self.begun.hero;
            let at = (self.details())
                .and_then(|d| gained::part_at(self.begun.rules.core(), &d, whole))
                .ok_or_else(|| format!("no part of {whole} worn"))?;
            let manage = Manage::Assemble { hero, at };
            if let Some(why) = self.apply(GameCommand::Manage { manage })? {
                self.lines.push(format!("refused {why}"));
            }
        }
        Ok(true)
    }

    /// The hero's details in the engine's view.
    fn details(&self) -> Option<HeroDetails> {
        gained::details(&self.begun.view, self.begun.hero).cloned()
    }

    /// The box `told` of `style` over `open`, in Red's colours, centred.
    fn tell(&self, open: &mut Open, told: &Told, style: Style) -> Result<(), String> {
        let kit = &self.kit;
        let laid = crate::hero::told_box(
            (kit.archives, &kit.layout.message, kit.art, kit.catalogue),
            (told, style),
            (0, Bugs::Original),
        )
        .ok_or("no box of the window's")?;
        open.tell(laid);
        Ok(())
    }

    /// The box of `artifact` (`artifact_box` 0x4D9A00, a popup at y 28, in Red's colours; a Spell
    /// Scroll's with its `spell`) held over `open`, laid out as the hero screen's
    /// (`crate::hero::told_box`).
    fn hold_artifact(
        &self,
        open: &mut Open,
        (artifact, spell): (u32, Option<u16>),
    ) -> Result<(), String> {
        let kit = &self.kit;
        let told = h3_map_view::hero::artifact_box(kit.catalogue, artifact, spell);
        let laid = crate::hero::told_box(
            (kit.archives, &kit.layout.message, kit.art, kit.catalogue),
            (&told, Style::Popup),
            (0, Bugs::Original),
        )
        .ok_or_else(|| format!("no box of the artifact {artifact}"))?;
        open.hold(laid);
        Ok(())
    }

    /// The creature dialog of `at` (the hero's stack, unmodal at (119, 20) without Dismiss, in
    /// Red's colours) held over `open`.
    fn hold(&mut self, open: &mut Open, at: At) -> Result<(), String> {
        let kit = &mut self.kit;
        let sources = Sources {
            manifest: &self.begun.manifest,
            rules: &self.begun.rules,
            tables: kit.tables,
            catalogue: kit.catalogue,
        };
        let (sizes, question) = crate::hero::parts(
            kit.batch,
            kit.archives,
            kit.layout,
            (kit.catalogue, Bugs::Original),
        )?;
        let mut memory = Memory::new(Bugs::Original);
        let dialog = stack::open(
            &sources,
            &self.begun.view,
            (at, false, (false, None)),
            (&kit.layout.stats, HERO_SCREEN, 0, sizes),
            question,
            &mut memory,
        )
        .ok_or_else(|| format!("no creature dialog of {at:?}"))?;
        open.hold(dialog.modal.open.message);
        Ok(())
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
                match open.right_press(at) {
                    Some(Held::Creature(held)) => run.hold(open, held)?,
                    Some(Held::Artifact { artifact, spell }) => {
                        let core = run.begun.rules.core();
                        let spell = spell.map(|n| h3_map_view::spells::number(core, n));
                        run.hold_artifact(open, (artifact, spell))?;
                    }
                    None => {}
                }
                Answer::Nothing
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

/// Each player's treasury in the engine's game, by its colour: `<word> <colour> <seven amounts>`.
fn treasuries(begun: &Begun, word: &str) -> Vec<String> {
    (begun.view.players.iter().zip(0_u8..))
        .filter_map(|(p, id)| {
            let treasury = begun.state.treasury(PlayerId::new(id))?;
            let amounts = treasury.iter().map(u32::to_string).collect::<Vec<_>>();
            Some(format!("{word} {} {}", p.colour, amounts.join(" ")))
        })
        .collect()
}

/// The hero's army in the engine's game by slot, the creatures by their original numbers
/// (`numbers`): `army` and seven `<creature>x<count>` or `-`.
fn army_line(begun: &Begun, numbers: &dyn Fn(u16) -> Option<u16>) -> String {
    let stacks = (begun.view.adventure.heroes.iter())
        .find(|h| h.id == begun.hero)
        .and_then(|h| h.own.as_ref())
        .map(|own| own.army.clone())
        .unwrap_or_default();
    let slots: Vec<String> = (0..7_u8)
        .map(|slot| {
            stacks.iter().find(|s| s.slot == slot).map_or_else(
                || "-".to_string(),
                |s| {
                    let number = numbers(s.creature).map_or(-1, i32::from);
                    format!("{number}x{}", s.count)
                },
            )
        })
        .collect();
    format!("army {}", slots.join(" "))
}

/// The hero's artifacts in the engine's game: `artifacts`, the worn ones' numbers in ascending
/// order (the base pack's handles are the original's numbers), then the backpack's in its order,
/// each comma-separated or `-`.
fn artifacts_line(begun: &Begun) -> String {
    let details = (begun.view.heroes.iter())
        .find(|h| h.id == begun.hero)
        .and_then(|h| h.details.clone());
    let (mut worn, backpack): (Vec<u16>, Vec<u16>) = details.map_or_else(Default::default, |d| {
        (
            d.worn.iter().flatten().map(|a| a.artifact).collect(),
            d.backpack.iter().map(|a| a.artifact).collect(),
        )
    });
    worn.sort_unstable();
    let list = |ids: &[u16]| {
        if ids.is_empty() {
            "-".to_string()
        } else {
            ids.iter().map(u16::to_string).collect::<Vec<_>>().join(",")
        }
    };
    format!("artifacts {} {}", list(&worn), list(&backpack))
}

/// The engine's stock of the open Black Market as it opened: `stock` and seven artifact numbers,
/// -1 for an entry sold or past the stock.
fn stock_line(window: &h3_protocol::wire::game::MarketWindow) -> String {
    let stock = market::stock(window).map(|a| a.map_or(-1, i32::from).to_string());
    format!("stock {}", stock.join(" "))
}

/// A pick as the report writes it.
fn pick(pick: Option<usize>) -> String {
    pick.map_or_else(|| "-".to_string(), |p| p.to_string())
}

/// The market of the town anchored at `anchor` opened for Red by the engine's
/// `TownCommand::Market` (its visitor the window's hero), the view taken again.
fn town_market(begun: &mut Begun, [x, y]: [u8; 2]) -> Result<(), String> {
    let town = (begun.view.towns.iter())
        .find(|t| t.anchor.x == u16::from(x) && t.anchor.y == u16::from(y) && t.anchor.level == 0)
        .map(|t| t.town)
        .ok_or_else(|| format!("no town anchored at ({x}, {y})"))?;
    let command = GameCommand::Town {
        command: TownCommand::Market { town },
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
    .map_err(|e| format!("the town's market refused: {:?}", reject(e)))?;
    begun.view = observe(&begun.state, &begun.rules, h3_game::Viewer::Player(red));
    Ok(())
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    match options.open {
        Opening::Step(step) => {
            army::stepped(&mut begun, step)?;
        }
        Opening::Town(anchor) => town_market(&mut begun, anchor)?,
    }
    let layout = files::load_layout(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let keys = begun.manifest.keys.creatures.clone();
    let numbers = |handle: u16| {
        let key = keys.get(usize::from(handle))?;
        tables.creatures.get(key).map(|e| e.original)
    };
    let mut batch = Batch::default();
    let bugs = Bugs::Original;
    let sale = Sale {
        positions: engine_worn(&begun.rules, &layout.hero.positions).unwrap_or_default(),
        bugs,
    };
    let mut open = market::open(
        (&catalogue, &numbers, &sale),
        &begun.view,
        (&layout.market, 0),
    )
    .ok_or_else(|| format!("no market drawn open: {:?}", begun.view.decision))?;
    let window = market::market(&begun.view);
    let sells = window.is_some_and(|w| w.screens.contains(&MarketScreen::Sell));
    let buys = window.filter(|w| w.screens.contains(&MarketScreen::Buy));
    let mut lines = treasuries(&begun, "before");
    lines.extend(buys.map(stock_line));
    let buys = buys.is_some();
    let map_tables = files::load_tables(&options.map)?;
    let mut run = Run {
        begun: &mut begun,
        lines: Vec::new(),
        kit: Kit {
            layout: &layout,
            tables: &tables,
            art: &map_tables.map,
            catalogue: &catalogue,
            archives: &archives,
            batch: &mut batch,
        },
        remembered: BTreeSet::new(),
        asked: None,
        assembles: Vec::new(),
    };
    let closed = play(&mut open, &mut run, &options.inputs)?;
    lines.append(&mut run.lines);
    let mut draws = Vec::new();
    if closed {
        lines.push("answer closed".into());
        lines.extend(treasuries(&begun, "treasury"));
        if sells {
            lines.push(army_line(&begun, &numbers));
        }
        if buys {
            lines.push(artifacts_line(&begun));
        }
    } else {
        for [x, y, w, h] in open.boxes() {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        let window = &open.window;
        lines.push(format!("screen {}", window.screen().number()));
        lines.push(format!(
            "picks {} {}",
            pick(window.given()),
            pick(window.wanted())
        ));
        lines.push(format!("amount {} {}", window.amount(), window.most()));
        lines.push(format!("status {}", window.status()));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn the_options_parse() {
        let o = Options::parse(&args(
            "a.toml --step up --out x.png --hero 1 --input click:give:2 --input rpress:trade \
             --input key:escape --input release --input hover:10,20 --input press:bar-right \
             --input rrelease --input click:player:1 --input key:enter --input hover:bar-left \
             --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.open, Opening::Step([0, -1]));
        assert_eq!(o.hero, 1);
        assert_eq!(o.inputs.len(), 10);
        assert_eq!(o.inputs[0], Input::Click(Spot::Item(ui::GIVE + 2)));
        assert_eq!(o.inputs[2], Input::Key(Scan::plain(edit::ESCAPE)));
        assert_eq!(o.inputs[5], Input::Press(Spot::Arrow(true)));
        assert_eq!(o.inputs[7], Input::Click(Spot::Item(ui::RECIPIENTS + 1)));
        for bad in [
            "a.toml --out x.png",
            "a.toml --step up",
            "--step up --out x.png",
            "a.toml --step north --out x.png",
            "a.toml --step up --out x.png --hero x",
            "a.toml --step up --out x.png --input fly:1",
            "a.toml --step up --out x.png --input click:give:7",
            "a.toml --step up --out x.png --input click:give:x",
            "a.toml --step up --out x.png --input click:1,2,3",
            "a.toml --step up --out x.png --input key:f1",
            "a.toml --step up --out x.png --input clickok",
            "a.toml --step up --out x.png --what 1",
            "a.toml --step",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
        for name in [
            "trade",
            "max",
            "ok",
            "resources",
            "transfer",
            "background",
            "take:6",
            "slot:6",
        ] {
            assert!(spot(name).is_ok(), "{name}");
        }
        assert_eq!(pick(None), "-");
        assert_eq!(pick(Some(3)), "3");
    }
}
