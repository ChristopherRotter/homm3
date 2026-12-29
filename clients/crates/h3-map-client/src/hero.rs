//! `hero`: the map's hero screen drawn from the engine's view as it opens (E24 M6 T3b1,
//! `docs/epics/E24-design-m6.md` §6.6), for its recordings (`h3map.py hero`, the runbook's "The
//! hero screen"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin`), Red's hero `--hero <k>`'s screen laid out from Red's view
//! (`h3_map_view::hero::of` and `layout`, in Red's colours at its own place; the game's version
//! SoD's, whatever the map's format: E24 M6 T9), drawn alone on a black screen (the host's masked) in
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
//! the left button's Catapult box. Since T3c2b1 (§6.13) the right button pressed and released
//! (`rclick:<x>,<y>`: a combination's question stays, modal), its yes the engine's assembly or
//! disassembly, a drop's question (`h3_map_view::hero::dropped`) with its move and assembly
//! played at the answer; while a drop's question shows the hero's artifacts are printed with its
//! move applied to a copy (the original's hero wears the artifact then). Each run begins with no
//! combination asked (a new game's player record).
//! Since E24 M6 T5c1 (§6.21) a click on the worn Spell Book opens the spell book over the screen
//! (`h3_map_view::hero::Open::with_spell_book`: the kind 2, its facts the engine's,
//! `crate::book::facts`), the inputs after it the book's until it closes (its keys `key:a`, `c`,
//! `left`, `right`, `up`, `down` too); while it shows the book's lines are printed after the
//! screen's (`crate::book::lines`) and its boxes after the screen's.
//! *Provisional* (the agent's): the hero is on the map, not a town's visitor (the situations put
//! none in a town).

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::{HeroId, PlayerId};
use h3_formats::lod::LodArchive;
use h3_game::{Actor, NoopSink};
use h3_map_view::batch::{self, Batch};
use h3_map_view::compose::{FORMAT, compose};
use h3_map_view::creature::{self, Sources};
use h3_map_view::finds;
use h3_map_view::hero::{self, Answer, Child, Held, Kit, Open, Portraits};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::tables::ViewArt;
use h3_map_view::town::sequence::{Input as TownInput, Key as TownKey};
use h3_protocol::map::game::{command_to_engine, observe};
use h3_protocol::wire::game::{Formation, GameCommand, GameObservation, HeldStep, Manage};
use h3_render::Bugs;
use h3_ui::edit::{self, Scan};
use h3_ui::message::{self, MessageBox, Picture, Style};
use h3_ui::stats::{self, Memory};
use h3_ui::ui::Item;

use crate::army::listed;
use crate::creature::{Begun, begin, treasury};
use crate::{files, held};
use h3_battle_client::writes;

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
    /// The modal creature dialog's creature shown at this group and frame (`--shown`: the
    /// original's at its capture).
    pub shown: Option<[u32; 2]>,
    /// The mouse kept there after the inputs (`--pointer`, the harness's kept pointer; T3c2b2):
    /// an artifact held on the cursor drawn there, as the original's screen shows it.
    pub pointer: Option<[i32; 2]>,
    /// The step the hero takes before its screen opens (`--step <up|down|left|right>`, E24 M6 T9:
    /// onto an event, a Spell Scroll).
    pub step: Option<[i8; 2]>,
}

/// One input, a point on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// The mouse moved there (`hover:<x>,<y>`).
    Hover([i32; 2]),
    /// The left button pressed and released there, the mouse moved there first
    /// (`click:<x>,<y>`; since T3c1 Shift held through it: `sclick:<x>,<y>`).
    Click([i32; 2], bool),
    /// The right button pressed there and held, the mouse moved there first (`rpress:<x>,<y>`):
    /// the box it shows, without buttons.
    RightPress([i32; 2]),
    /// The right button pressed and released there, the mouse moved there first
    /// (`rclick:<x>,<y>`, T3c2b1): a question's box stays (modal), a held box goes.
    RightClick([i32; 2]),
    /// The left button pressed there and kept down, the mouse moved there first
    /// (`press:<x>,<y>`; E24 M6 T9: a press on one item released over another).
    Press([i32; 2]),
    /// The left button released there, the mouse moved there first (`release:<x>,<y>`).
    Release([i32; 2]),
    /// A key pressed and released (`key:<name>`, T3c1), by the original's scan code.
    Key(u8),
    /// A character typed (the meeting's `type:<text>`, one each; E24 M6 T9: its chat).
    Type(char),
    /// The clock on by so many milliseconds (the meeting's `wait:<ms>`; E24 M6 T9).
    Wait(u32),
}

/// Tab's scan code (the chat's, E24 M6 T9).
pub(crate) const TAB: u8 = 0x0F;
/// F1's, the colours' up to F8 after it.
pub(crate) const F1: u8 = 0x3B;

/// A key by its name: `enter`, `escape`, or the hotkeys' letters `l`, `t`, `b`, `d`, `q`; since
/// E24 M6 T5c1 the spell book's `a`, `c` and the arrows `left`, `right`, `up`, `down`, since T9 the chat's `tab`, `f1` and `f2`.
fn scan(name: &str) -> Option<u8> {
    Some(match name {
        "enter" => edit::RETURN,
        "escape" => edit::ESCAPE,
        "l" => 0x26,
        "t" => 0x14,
        "b" => 0x30,
        "d" => 0x20,
        "q" => 0x10,
        "a" => 0x1E,
        "c" => 0x2E,
        "left" => 0x4B,
        "right" => 0x4D,
        "up" => 0x48,
        "down" => 0x50,
        "tab" => TAB,
        "f1" => F1,
        "f2" => F1 + 1,
        _ => return None,
    })
}

/// An input (`hover:<x>,<y>`, `click:<x>,<y>`, `sclick:<x>,<y>`, `rpress:<x>,<y>`,
/// `rclick:<x>,<y>`, `press:<x>,<y>`, `release:<x>,<y>`, `key:<name>`; the meeting's too, T4b2a).
pub(crate) fn input(text: &str) -> Option<Input> {
    let (verb, spot) = text.split_once(':')?;
    if verb == "key" {
        return scan(spot).map(Input::Key);
    }
    let (x, y) = spot.split_once(',')?;
    let at = [x.parse().ok()?, y.parse().ok()?];
    match verb {
        "hover" => Some(Input::Hover(at)),
        "click" => Some(Input::Click(at, false)),
        "sclick" => Some(Input::Click(at, true)),
        "rpress" => Some(Input::RightPress(at)),
        "rclick" => Some(Input::RightClick(at)),
        "press" => Some(Input::Press(at)),
        "release" => Some(Input::Release(at)),
        _ => None,
    }
}

impl Options {
    /// Parses `<situation.toml> --out <png> [--hero <k>] [--step <up|down|left|right>] [--input
    /// <input>]... [--shown <group>,<frame>] [--pointer <x>,<y>] [--install <dir>] [--map <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut hero, mut shown, mut pointer) = (None, 0, None, None);
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let (mut inputs, mut step) = (Vec::new(), None);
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
                "--step" => {
                    step = Some(crate::army::step(value).map_err(|e| e.replace("army", "hero"))?);
                }
                "--input" => inputs.push(
                    input(value).ok_or_else(|| format!("hero: `--input {value}` is no input"))?,
                ),
                "--shown" => {
                    let pair = value
                        .split_once(',')
                        .and_then(|(g, f)| Some([g.parse().ok()?, f.parse().ok()?]));
                    shown = Some(pair.ok_or_else(|| format!("hero: `--shown {value}`"))?);
                }
                "--pointer" => {
                    let pair = value
                        .split_once(',')
                        .and_then(|(x, y)| Some([x.parse().ok()?, y.parse().ok()?]));
                    pointer = Some(pair.ok_or_else(|| format!("hero: `--pointer {value}`"))?);
                }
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
            shown,
            pointer,
            step,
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
        format!(
            "place {}",
            screen
                .place
                .map_or(-1, |p| i32::try_from(p).unwrap_or(i32::MAX))
        ),
        format!("primary {} {} {} {}", p[0], p[1], p[2], p[3]),
        format!("morale {}", screen.morale),
        format!("luck {}", screen.luck),
        format!("mana {mana}/{most}"),
        format!("worn {}", worn.join(" ")),
        format!("backpack {}", backpack.join(" ")),
        format!("dismiss {}", if screen.dismiss { "on" } else { "off" }),
    ]
}

/// The hero's after-state as printed (T3c1): its army (`<slot>:<number>:<count>`), its formation
/// and its tactics flag in the engine's view.
fn after(begun: &Begun, tables: &h3_view::tables::Tables, hero: u16) -> Vec<String> {
    let own = begun
        .view
        .adventure
        .heroes
        .iter()
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_ref());
    let formation = own.map_or("none", |o| match o.formation {
        Formation::Loose => "loose",
        Formation::Tight => "tight",
    });
    let tactics = own.is_some_and(|o| o.tactics);
    vec![
        format!("army {}", listed(begun, tables, hero)),
        format!("formation {formation}"),
        format!("tactics {}", if tactics { "on" } else { "off" }),
    ]
}

/// The hero's artifacts after the inputs as printed (T3c2a): `artifacts <p>:<number> ...` by worn
/// position in the original's order (`positions` the engine's of each), `bag <number> ...` the
/// backpack in its order, in `view` (the engine's, or its copy without the artifact held: the
/// original's hero holds it no more), and the cursor (`cursor artifact <number>` while `held`
/// shows on it, else `cursor default`).
pub(crate) fn artifacts_after(
    view: &GameObservation,
    hero: u16,
    positions: &[u16; hero::POSITIONS],
    held: Option<u32>,
) -> Vec<String> {
    let details = view
        .heroes
        .iter()
        .find(|h| h.id == hero)
        .and_then(|h| h.details.as_ref());
    let worn: Vec<String> = positions
        .iter()
        .enumerate()
        .filter_map(|(p, &e)| {
            let item = details?.worn.get(usize::from(e)).copied().flatten()?;
            Some(format!("{p}:{}", item.artifact))
        })
        .collect();
    let bag: Vec<String> = details
        .map(|d| d.backpack.iter().map(|a| a.artifact.to_string()).collect())
        .unwrap_or_default();
    vec![
        format!("artifacts {}", worn.join(" ")),
        format!("bag {}", bag.join(" ")),
        held.map_or_else(
            || "cursor default".into(),
            |n| format!("cursor artifact {n}"),
        ),
    ]
}

/// Where the screen runs: the engine's game, what the screen and its windows are laid out with,
/// the hero shown, whether its Dismiss is disabled by its opener (the meeting's portrait,
/// `hero_screen_show`'s edx 1: T4b2a) and the report's lines.
pub(crate) struct Run<'a> {
    pub(crate) begun: &'a mut Begun,
    pub(crate) sources: &'a Sources<'a>,
    pub(crate) kit: Kit<'a>,
    layout: &'a hero::HeroLayout,
    portraits: Portraits<'a>,
    hero: u16,
    no_dismiss: bool,
    book: Option<&'a h3_ui::book::BookLayout>,
    popups: Option<(&'a Batch, &'a message::MessageLayout)>,
    pub(crate) lines: Vec<String>,
}

impl<'a> Run<'a> {
    /// The run of `begun`'s hero screens laid out with `sources`, `kit`, `layout` and
    /// `portraits`, hero `hero` shown first; `no_dismiss` its opener disables Dismiss.
    pub(crate) const fn new(
        begun: &'a mut Begun,
        (sources, kit): (&'a Sources<'a>, Kit<'a>),
        (layout, portraits): (&'a hero::HeroLayout, Portraits<'a>),
        (hero, no_dismiss): (u16, bool),
    ) -> Self {
        Self {
            begun,
            sources,
            kit,
            layout,
            portraits,
            hero,
            no_dismiss,
            book: None,
            popups: None,
            lines: Vec::new(),
        }
    }

    /// The hero shown now (a kingdom row may have shown another).
    pub(crate) const fn hero(&self) -> u16 {
        self.hero
    }

    /// The run whose screens' Spell Book opens the spell book laid out by `layout` (E24 M6 T5c1:
    /// the viewer's `hero`).
    pub(crate) const fn with_book(mut self, layout: &'a h3_ui::book::BookLayout) -> Self {
        self.book = Some(layout);
        self
    }

    /// The run whose creature dialogs' descriptions are held (E24 M6 T6h, design §6.49), laid out
    /// by `layout` with its fonts decoded in `batch`.
    pub(crate) const fn with_popups(
        mut self,
        batch: &'a Batch,
        layout: &'a message::MessageLayout,
    ) -> Self {
        self.popups = Some((batch, layout));
        self
    }

    /// The creature dialog's description `described` (its text and picture) laid out as the popup
    /// a right press holds over it.
    pub(crate) fn popup(
        &mut self,
        described: (String, Option<Picture>),
    ) -> Result<MessageBox, String> {
        let (batch, layout) = self.popups.ok_or("no fonts for a held description")?;
        self.lines.push("described".into());
        crate::creature::popup(batch, layout, described, (self.kit.player, Bugs::Original))
    }

    /// Hero `hero`'s screen as it opens (`hero_screen_show` 0x4E1800), artifacts' moves and all
    /// (as play's), its creature dialogs remembering in `memory`; it is the run's shown hero then.
    pub(crate) fn show(&mut self, hero: u16, memory: Memory) -> Result<Open, String> {
        self.hero = hero;
        let (screen, window) = self.screen(hero, None)?;
        Ok(Open::new(window, screen, memory).with_artifact_moves())
    }

    /// The view the screen of hero `hero` shows with the artifact `held` on the cursor: the
    /// engine's without it (`held::read`), else the engine's view now.
    pub(crate) fn view(&self, hero: u16, held: Option<&Held>) -> Result<GameObservation, String> {
        let Some(held) = held else {
            return Ok(self.begun.view.clone());
        };
        self.read((hero, hero), (held, &[])).map(|read| read.view)
    }

    /// Red's reads of hero `.0` without the artifact `held`, dropped on hero `.1` (`held::read`),
    /// after the meeting's `steps`.
    pub(crate) fn read(
        &self,
        heroes: (u16, u16),
        (held, steps): (&Held, &[HeldStep]),
    ) -> Result<held::Read, String> {
        let begun = &*self.begun;
        let red = PlayerId::new(0);
        held::read(&begun.state, &begun.rules, red, heroes, (held, steps))
            .ok_or_else(|| format!("hero {} holds no artifact at {:?}", heroes.0, held.place))
    }

    /// [`Self::view`] on a copy of the engine's state after `commands` (a drop's moves a question
    /// waits for, T3c2b1).
    pub(crate) fn view_after(
        &self,
        commands: Vec<GameCommand>,
        hero: u16,
        held: Option<&Held>,
    ) -> Result<GameObservation, String> {
        let begun = &*self.begun;
        let mut state = begun.state.clone();
        let red = PlayerId::new(0);
        for command in commands {
            let engine = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
            h3_game::apply(
                &mut state,
                &begun.rules,
                Actor::Player(red),
                engine,
                &mut NoopSink,
            )
            .map_err(|e| format!("the drop's move refused: {e:?}"))?;
        }
        match held {
            Some(held) => held::read(&state, &begun.rules, red, (hero, hero), (held, &[]))
                .map(|read| read.view)
                .ok_or_else(|| format!("hero {hero} holds no artifact at {:?}", held.place)),
            None => Ok(observe(&state, &begun.rules, h3_game::Viewer::Player(red))),
        }
    }

    /// The screen and its window of hero `hero` in the engine's view now, with the artifact
    /// `held` on the cursor (T3c2a): the hero's without it, the positions that take it lit and
    /// the backpack's refusal (`held`'s reads).
    fn screen(&self, hero: u16, held: Option<&Held>) -> Result<(hero::Screen, MessageBox), String> {
        let view = self.view(hero, held)?;
        let mut screen = hero::of(
            self.sources,
            &view,
            hero,
            (self.layout, self.portraits, self.no_dismiss),
        )
        .ok_or_else(|| format!("no hero screen of hero {hero}"))?;
        // The map's own (E24 L5, GAM-HER-008), as play asks its session for it.
        let red = PlayerId::new(0);
        screen.map_biography =
            h3_game::biography(&self.begun.state, red, HeroId::new(hero)).map(String::from);
        if let Some(held) = held {
            let read = self.read((hero, hero), (held, &[]))?;
            screen.lit = held::lit(&read.takes, held, &screen.positions);
            screen.refusal = read.refusal;
            screen.dropped = hero::dropped(self.sources, &screen.artifacts, held.artifact);
        }
        // Red's colours, the viewer's (the situations' human); every single scenario is played by
        // SoD's version, whatever its map's format (`crate::window::Session::sod`).
        let window = hero::layout(self.layout, &screen, (0, true), self.sources.catalogue);
        Ok((screen, window))
    }

    /// `answer` played through: a window laid out and given, a command applied by the engine
    /// and the screen given its view again, another hero's screen shown; whether the screen
    /// closed (Exit, or Dismiss's yes with the dismissal played).
    fn play(&mut self, open: &mut Open, mut answer: Answer) -> Result<bool, String> {
        let texts = self.sources.catalogue;
        loop {
            answer = match answer {
                Answer::Nothing | Answer::Changed => return Ok(false),
                Answer::Open(hero::Opening::Book) => {
                    self.lines.push("opened book".into());
                    let Some(layout) = self.book else {
                        return Ok(false);
                    };
                    let facts = crate::book::facts(
                        self.begun,
                        self.sources,
                        (self.hero, Vec::new()),
                        layout,
                    );
                    open.open_book(facts, (layout, texts), 0)
                }
                Answer::Open(opening) => {
                    self.lines.push(format!("opened {opening:?}"));
                    let view = self.view(self.hero, open.held())?;
                    let child = hero::child(open, &self.kit, &view, opening);
                    open.give(child, texts)
                }
                Answer::Described(text, picture) => open.describe(self.popup((text, picture))?),
                Answer::Command(command) => {
                    self.commands(open, vec![command])?;
                    return Ok(false);
                }
                Answer::Commands(commands) => {
                    self.commands(open, commands)?;
                    return Ok(false);
                }
                Answer::Refresh => {
                    self.lines.push(format!("held {:?}", open.held()));
                    let (screen, window) = self.screen(self.hero, open.held())?;
                    open.refresh(window, screen, texts);
                    return Ok(false);
                }
                Answer::Hero(k) => {
                    let hero = *open.screen.heroes.get(k).ok_or("no hero listed there")?;
                    self.lines.push(format!("shown hero {hero}"));
                    self.hero = hero;
                    let (screen, window) = self.screen(hero, None)?;
                    open.show(window, screen);
                    return Ok(false);
                }
                Answer::Exit => {
                    self.lines.push("closed".into());
                    self.give_back(open)?;
                    return Ok(true);
                }
                Answer::Dismiss => {
                    self.lines.push("closed dismissing".into());
                    self.give_back(open)?;
                    let manage = Manage::Dismiss { hero: self.hero };
                    if let Some(why) = self.apply(GameCommand::Manage { manage })? {
                        self.lines.push(format!("refused {why}"));
                    }
                    return Ok(true);
                }
            };
        }
    }

    /// `commands` applied by the engine in order, then the screen given its view again.
    fn commands(&mut self, open: &mut Open, commands: Vec<GameCommand>) -> Result<(), String> {
        for command in commands {
            self.lines.push(format!("command {command:?}"));
            if let Some(why) = self.apply(command)? {
                self.lines.push(format!("refused {why}"));
            }
        }
        let (screen, window) = self.screen(self.hero, open.held())?;
        open.refresh(window, screen, self.sources.catalogue);
        Ok(())
    }

    /// The artifact held on `open`'s cursor given back at the close (`hero_screen_destroy`
    /// 0x4E1550: [`held::Read::back`]), when one is held.
    fn give_back(&mut self, open: &Open) -> Result<(), String> {
        let Some(held) = open.held() else {
            return Ok(());
        };
        let back = self.read((self.hero, self.hero), (held, &[]))?.back;
        if let Some(command) = held::give_back(self.hero, held, back) {
            self.lines.push(format!("given back {command:?}"));
            if let Some(why) = self.apply(command)? {
                self.lines.push(format!("refused {why}"));
            }
        }
        Ok(())
    }

    /// `command` played by Red in the engine, its view taken again: why the engine refused it,
    /// none when it took it.
    pub(crate) fn apply(&mut self, command: GameCommand) -> Result<Option<String>, String> {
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

/// `input` given to the screen shown (`last` the run's last: a right press comes last alone):
/// whether the screen closed.
pub(crate) fn step(
    open: &mut Open,
    run: &mut Run<'_>,
    input: Input,
    last: bool,
) -> Result<bool, String> {
    let texts = run.sources.catalogue;
    let answer = match input {
        // The exchange screen's chat's alone.
        Input::Type(_) | Input::Wait(_) => Answer::Nothing,
        Input::Hover(at) => {
            open.moved(at, texts);
            Answer::Nothing
        }
        Input::Click(at, shift) => {
            // The mouse comes over the item first: its hint in the status line.
            open.moved(at, texts);
            let pressed = open.press(at, (false, shift), texts);
            if run.play(open, pressed)? {
                return Ok(true);
            }
            open.release(texts)
        }
        Input::RightPress(at) => {
            if !last {
                return Err(format!("an input after the right press at {at:?}"));
            }
            open.moved(at, texts);
            open.press(at, (true, false), texts)
        }
        Input::RightClick(at) => {
            open.moved(at, texts);
            let pressed = open.press(at, (true, false), texts);
            if run.play(open, pressed)? {
                return Ok(true);
            }
            open.right_release(texts)
        }
        Input::Press(at) => {
            open.moved(at, texts);
            open.press(at, (false, false), texts)
        }
        Input::Release(at) => {
            open.moved(at, texts);
            open.release(texts)
        }
        Input::Key(code) => {
            let by = format!("{code:#x}");
            let down = open.key(Scan::plain(code), &by, texts);
            if run.play(open, down)? {
                return Ok(true);
            }
            open.key_up(&by, texts)
        }
    };
    run.play(open, answer)
}

/// `input` of a town sequence given to the screen shown (E24 M7 T6d3, design-m7 §7.52: the town
/// screen's portrait's hero screen in `crate::town_frames`): the mouse's moves its hover, a click
/// the move there, its press then its release, a press and a release apart, the right button's,
/// Enter's and Escape's down and up apart (Up, Down and Space nothing: the screen takes no such
/// key); whether the screen closed.
pub(crate) fn step_town(
    open: &mut Open,
    run: &mut Run<'_>,
    input: TownInput,
) -> Result<bool, String> {
    let texts = run.sources.catalogue;
    let scan = |key: TownKey| match key {
        TownKey::Return => Some(edit::RETURN),
        TownKey::Escape => Some(edit::ESCAPE),
        TownKey::Up | TownKey::Down | TownKey::Space => None,
    };
    let answer = match input {
        TownInput::Pointer(at) => {
            open.moved(at, texts);
            Answer::Nothing
        }
        TownInput::Click(at) => {
            open.moved(at, texts);
            let pressed = open.press(at, (false, false), texts);
            if run.play(open, pressed)? {
                return Ok(true);
            }
            open.release(texts)
        }
        TownInput::Press(at) | TownInput::RightPress(at) => {
            open.moved(at, texts);
            let right = matches!(input, TownInput::RightPress(_));
            open.press(at, (right, false), texts)
        }
        TownInput::Release(_) => open.release(texts),
        TownInput::RightRelease(_) => open.right_release(texts),
        TownInput::KeyDown(key) => scan(key).map_or(Answer::Nothing, |code| {
            open.key(Scan::plain(code), &format!("{code:#x}"), texts)
        }),
        TownInput::KeyUp(key) => scan(key).map_or(Answer::Nothing, |code| {
            open.key_up(&format!("{code:#x}"), texts)
        }),
    };
    run.play(open, answer)
}

/// The inputs given in order to the screen shown: the screen after them, none once it closed.
fn play(mut open: Open, run: &mut Run<'_>, inputs: &[Input]) -> Result<Option<Open>, String> {
    for (k, &input) in inputs.iter().enumerate() {
        if step(&mut open, run, input, k + 1 == inputs.len())? {
            return Ok(None);
        }
    }
    Ok(Some(open))
}

/// What the hero screen's children are laid out with beside the layouts (T4b2a: the meeting's
/// too): the pictures' sizes of morale's and luck's descriptions and the creature dialog's
/// Dismiss question laid out, their fonts and pictures decoded into `batch` from `archives`.
pub(crate) fn parts(
    batch: &mut Batch,
    archives: &[LodArchive<'_>],
    layout: &AdventureLayout,
    (catalogue, bugs): (&h3_ui::text::Catalogue, Bugs),
) -> Result<([[i32; 2]; 2], MessageBox), String> {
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
        load(batch, archives, name)?;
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
    let question = creature::question(&layout.message, fonts, catalogue, (0, bugs));
    Ok((sizes, question))
}

/// The sprite or font `name` decoded from `archives` into `batch`, unless it is there.
pub(crate) fn load(
    batch: &mut Batch,
    archives: &[LodArchive<'_>],
    name: &str,
) -> Result<(), String> {
    let name = name.to_ascii_uppercase();
    if batch.sprite(&name).is_some() || batch.font(&name).is_some() {
        return Ok(());
    }
    let (_, data) = files::find(archives, &name)?.ok_or(format!("{name}: in no archive"))?;
    batch.add(&name, &data).map_err(|e| e.to_string())
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let mut begun = begin(
        &options.file,
        (&options.install, &options.packs),
        options.hero,
    )?;
    if let Some(by) = options.step {
        crate::army::stepped(&mut begun, by)?;
    }
    let layout = files::load_layout(&options.map)?;
    let map_tables = files::load_tables(&options.map)?;
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let bugs = Bugs::Original;
    let mut batch = Batch::default();
    let (sizes, question) = parts(&mut batch, &archives, &layout, (&catalogue, bugs))?;
    let manifest = begun.manifest.clone();
    let rules = begun.rules.clone();
    let sources = Sources {
        manifest: &manifest,
        rules: &rules,
        tables: &tables,
        catalogue: &catalogue,
    };
    let portraits = Portraits {
        large: &map_tables.map.status.portraits,
        small: &map_tables.map.lists.portraits,
    };
    let parts = (&archives[..], &layout.message, &map_tables.map, &catalogue);
    let told = |told: &hero::Told, style: Style| told_box(parts, (told, style), (0, bugs));
    let asks = |upgrade: &creature::Upgrade| upgrade_box(parts, upgrade, (0, bugs)).ok();
    let hero_id = begun.hero;
    let kit = Kit {
        sources: &sources,
        stats: &layout.stats,
        sizes,
        question: &question,
        upgrade: &asks,
        split: &layout.split,
        quests: &layout.quest_log,
        quick: (&layout.hero_quick_view, &map_tables.map.status),
        told: &told,
        player: 0,
    };
    let mut run = Run::new(
        &mut begun,
        (&sources, kit),
        (&layout.hero, portraits),
        (hero_id, false),
    )
    .with_book(&layout.book)
    .with_popups(&batch, &layout.message);
    let (screen, window) = run.screen(hero_id, None)?;
    let positions = screen.positions;
    let mut lines = facts(&screen);
    let open = Open::new(window, screen, Memory::new(bugs))
        .with_artifact_moves()
        .with_spell_book(h3_ui::book::Memory::new(bugs));
    let shown = play(open, &mut run, &options.inputs)?;
    lines.append(&mut run.lines);
    // The first hero's, the recording's (a kingdom row's press shows another).
    lines.extend(after(run.begun, &tables, hero_id));
    let held = shown.as_ref().and_then(Open::held);
    // A drop's question shows (T3c2b1): the original's hero wears the artifact already.
    let pending = shown.as_ref().map(Open::pending).unwrap_or_default();
    let view = if pending.is_empty() {
        run.view(hero_id, held)?
    } else {
        run.view_after(pending, hero_id, held)?
    };
    let cursor = shown.as_ref().and_then(Open::cursor);
    lines.extend(artifacts_after(&view, hero_id, &positions, cursor));
    lines.push(treasury(run.begun));
    let mut draws = Vec::new();
    if let Some(mut open) = shown {
        for [x, y, w, h] in open.boxes() {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        lines.push(format!("status {}", open.status()));
        if let Some(book) = open.book() {
            lines.extend(crate::book::lines(book));
        }
        shown_at(open.child_mut(), options.shown);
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
        load(&mut batch, &archives, &name)?;
    }
    load(&mut batch, &archives, &layout.cursor.artifact_def)?;
    let mut shown = compose(&scene, &batch, layout.frame).map_err(|e| e.to_string())?;
    if let (Some(at), Some(frame)) = (options.pointer, cursor) {
        held_cursor(&batch, &layout, &mut shown, (at, frame), bugs)?;
    }
    write_png(&options.out, &h3_render::png::encode(&shown))?;
    Ok(lines)
}

/// The modal creature dialog's creature in `child` shown at `shown`'s group and frame (`--shown`,
/// the original's at its capture), if both are there (the meeting's too, T4b2b).
pub(crate) fn shown_at(child: Option<&mut Child>, shown: Option<[u32; 2]>) {
    if let (Some([group, frame]), Some(Child::Creature(c))) = (shown, child) {
        for item in &mut c.modal.open.message.dialog.items {
            if let Item::Def(d) = item
                && d.id == stats::CREATURE
            {
                (d.group, d.frame) = (group, frame);
            }
        }
    }
}

/// The artifact `frame` held on the cursor drawn onto `screen` at the kept pointer `at` (T3c2b2,
/// design §6.14; the meeting's too, T4b2b): its `artifact.def` frame (decoded in `batch`) centred
/// there, the x rounded down to even (the original's drawing bug, 0x50CE04), as play's window
/// draws it (`crate::dialogs`).
pub(crate) fn held_cursor(
    batch: &Batch,
    layout: &AdventureLayout,
    screen: &mut h3_render::screen::Screen,
    (at, frame): ([i32; 2], u32),
    bugs: Bugs,
) -> Result<(), String> {
    let def = &layout.cursor.artifact_def;
    let sprite = batch
        .sprite(&def.to_ascii_uppercase())
        .ok_or_else(|| format!("{def}: not decoded"))?;
    let [hx, hy] = layout
        .cursor
        .artifact_hot
        .map(|v| u32::try_from(v).unwrap_or(0));
    let cursor = h3_ui::cursor::Cursor::read(sprite, frame, (hx, hy), FORMAT)
        .ok_or_else(|| format!("{def}: no frame {frame}"))?;
    let [x, y] = crate::dialogs::drawn_at(at, bugs);
    cursor.draw(screen, x, y);
    Ok(())
}

/// What a box over a window is laid out from: the archives its fonts and pictures are decoded
/// from, its layout, the map's art and the catalogue.
pub(crate) type BoxParts<'a> = (
    &'a [LodArchive<'a>],
    &'a message::MessageLayout,
    &'a ViewArt,
    &'a h3_ui::text::Catalogue,
);

/// The hero screen's box `told` of `style` laid out (since E24 M6 T3c1b play's hosted screen's
/// too, `crate::hero_play`): its fonts and picture decoded ([`pictured`]), the box by the layout in
/// the colours of `player` ([`laid_out`]); none when its picture is not built or an asset does not
/// decode.
pub(crate) fn told_box(
    parts: BoxParts<'_>,
    (told, style): (&hero::Told, Style),
    (player, bugs): (u8, Bugs),
) -> Option<MessageBox> {
    let (own, pictures) = pictured(parts, told.picture.as_slice()).ok()?;
    laid_out(&own, parts.1, (told, style), &pictures, (player, bugs)).ok()
}

/// The question of `upgrade` (GENRLTXT 208 over its price's pictures: E24 M7 T6d3, design-m7
/// §7.53; the town screen's, and since E24 M6, design-m6 §6.71, the hero screen's, the meeting's
/// and the army dialog's: one box) laid out from `parts` in the colours of `player`.
///
/// # Errors
/// A picture is not built, a picture's DEF or a font does not decode.
pub(crate) fn upgrade_box(
    parts: BoxParts<'_>,
    upgrade: &creature::Upgrade,
    (player, bugs): (u8, Bugs),
) -> Result<MessageBox, String> {
    let (_, layout, _, catalogue) = parts;
    let (own, pictures) = pictured(parts, &upgrade.pictures())?;
    let fonts = (font(&own, &layout.font)?, font(&own, &layout.caption_font)?);
    let whose = (player, bugs);
    Ok(creature::upgrade_question(
        layout, fonts, catalogue, &pictures, whose,
    ))
}

/// The pictures `asked` (type and subtype each) by the map's art and the catalogue, decoded with
/// the box's fonts from the archives into a batch of their own.
fn pictured(
    (archives, layout, art, catalogue): BoxParts<'_>,
    asked: &[(u32, i32)],
) -> Result<(Batch, Vec<Picture>), String> {
    let mut own = Batch::default();
    for name in [&layout.font, &layout.caption_font] {
        load(&mut own, archives, name)?;
    }
    let mut pictures = Vec::new();
    for &(kind, subtype) in asked {
        let shown = finds::picture(&art.finds, catalogue, kind, subtype)
            .ok_or_else(|| format!("no picture of type {kind}"))?;
        load(&mut own, archives, &shown.def)?;
        let sprite = own
            .sprite(&shown.def.to_ascii_uppercase())
            .ok_or_else(|| format!("{}: not decoded", shown.def))?;
        let side = |v: u32| i32::try_from(v).unwrap_or(i32::MAX);
        pictures.push(Picture {
            size: [side(sprite.def.width), side(sprite.def.height)],
            def: shown.def,
            frame: shown.frame,
            caption: shown.caption,
        });
    }
    Ok((own, pictures))
}

/// The font `name` decoded in `batch`.
fn font<'a>(batch: &'a Batch, name: &str) -> Result<&'a h3_assets::fnt::Font, String> {
    batch
        .font(&name.to_ascii_uppercase())
        .ok_or_else(|| format!("{name}: not decoded"))
}

/// The box `told` of `style` laid out with the fonts decoded in `batch` and its `pictures`
/// ([`pictured`]), in the colours of `player` (the recordings' Red's), placed as `message_box_layout` 0x4F5D80
/// places it: centred across, at its top or centred down.
fn laid_out(
    batch: &Batch,
    layout: &message::MessageLayout,
    (told, style): (&hero::Told, Style),
    pictures: &[Picture],
    (player, bugs): (u8, Bugs),
) -> Result<MessageBox, String> {
    let mut laid = message::told(
        layout,
        (
            font(batch, &layout.font)?,
            font(batch, &layout.caption_font)?,
        ),
        &told.text,
        style,
        pictures,
        (player, bugs),
    );
    laid.place_at([-1, told.top.unwrap_or(-1)]);
    Ok(laid)
}

pub(crate) fn write_png(out: &Path, png: &[u8]) -> Result<(), String> {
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
            "s.toml --out o.png --hero 1 --step right --input hover:100,20 --install i --map m \
             --packs p --input hover:-3,4 --input click:5,6 --input rclick:9,10 --input press:1,2 \
             --input release:3,4 --input key:a --input key:c \
             --input key:left --input key:right --input key:up --input key:down --input rpress:7,8",
        ))
        .unwrap();
        assert_eq!(
            (
                o.file,
                (o.hero, o.step),
                o.install,
                o.map,
                o.packs,
                o.out,
                o.inputs
            ),
            (
                PathBuf::from("s.toml"),
                (1, Some([1, 0])),
                PathBuf::from("i"),
                PathBuf::from("m"),
                PathBuf::from("p"),
                PathBuf::from("o.png"),
                vec![
                    Input::Hover([100, 20]),
                    Input::Hover([-3, 4]),
                    Input::Click([5, 6], false),
                    Input::RightClick([9, 10]),
                    Input::Press([1, 2]),
                    Input::Release([3, 4]),
                    Input::Key(0x1E),
                    Input::Key(0x2E),
                    Input::Key(0x4B),
                    Input::Key(0x4D),
                    Input::Key(0x48),
                    Input::Key(0x50),
                    Input::RightPress([7, 8])
                ]
            )
        );
        for wrong in ["tap:1,2", "hover", "hover:1", "hover:x,2", "hover:1,y"] {
            assert!(Options::parse(&args(&format!("s.toml --out o.png --input {wrong}"))).is_err());
        }
        assert!(Options::parse(&args("s.toml")).is_err());
        assert!(Options::parse(&args("--out o.png")).is_err());
        assert!(Options::parse(&args("s.toml --out")).is_err());
        assert!(Options::parse(&args("s.toml --out o.png --hero x")).is_err());
        assert!(Options::parse(&args("s.toml --out o.png --step north")).is_err());
        assert!(Options::parse(&args("s.toml --out o.png --wrong 1")).is_err());
    }
}
