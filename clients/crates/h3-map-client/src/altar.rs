//! `altar`: the Altar of Sacrifice's window drawn from the engine's view (E24 M6 T6f,
//! `docs/epics/E24-design-m6.md` §6.43 to §6.45), for its recordings (`h3map.py altar`, the
//! runbook's "The Altar of Sacrifice"): a situation's map begun by the engine as the creature
//! dialog's (`crate::creature::begin`), Red's hero stepped one tile onto an Altar by the engine's
//! `MoveHero` (`crate::army::stepped`), then the engine's open Altar laid out
//! (`h3_map_view::altar::open`, in Red's colours), then the inputs in their order.
//!
//! The window's answers are the engine's, played in-process: Sacrifice's `AltarAnswer`, each
//! level-up's `Answer::LevelUp`, Done's `Leave` and the moves after it, each listed
//! (`command <Debug>`). A level-up's dialog shows the original's own draw where the recording gives
//! it (`--level-up <level>:<primary>:<left>,<right>`, one each dialog in order: the primary skill
//! and `secskill.def`'s frames, -1 none; the engine's else), the offer taken by its place; a
//! creature type's dialog's creature at `--shown <group>,<frame>`.
//!
//! Drawn alone on a black screen, in the original's profile, while it is open: the boxes listed
//! (`box <x> <y> <width> <height>`, the window's first); then, as `h3altar.py`'s `altar_facts`
//! gives the original's: what the window holds while nothing shows over it (`altar ...`, `places
//! ...`, `amounts ...`), the hero as it is left (`artifacts <position>:<number> ...` by the
//! original's positions, `bag ...`, `army <slot>:<number>:<count> ...`, `experience <e> level
//! <l>`, the level `-` under a level-up's dialog) and the cursor (`cursor artifact <number>` or
//! `cursor default`); once closed `answer closed` and the hero's lines alone, the engine's.
//!
//! [`Laying`] lays out what shows over the window, for this and for play's (`crate::altar_play`).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_battle_client::writes;
use h3_contracts::PlayerId;
use h3_formats::lod::LodArchive;
use h3_game::{Actor, GameRuleset, Viewer};
use h3_map_view::altar::{self as view, Answer, Child, LevelBox, Open, Opening};
use h3_map_view::batch::{self, Batch};
use h3_map_view::book::{self as spell_book, Book, Over};
use h3_map_view::compose::compose;
use h3_map_view::creature::{self, Sources};
use h3_map_view::engine::Leveled;
use h3_map_view::hero::{Told, engine_worn};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::levels::{self, Offer};
use h3_map_view::scene::{Draw, Scene};
use h3_map_view::spells;
use h3_map_view::tables::ViewArt;
use h3_protocol::map::game::{command_to_engine, events, observe, reject};
use h3_protocol::wire::game::{
    Answer as WireAnswer, GameCommand, GameEvent, GameManifest, GameObservation,
};
use h3_render::Bugs;
use h3_ui::book::Opener;
use h3_ui::edit::{self, Scan};
use h3_ui::message::{self, MessageBox, Style};
use h3_ui::stats::Memory;
use h3_ui::text::Catalogue;
use h3_ui::ui::Item;
use h3_view::tables::Tables;

use crate::creature::{Begun, begin};
use crate::town_play::levels::{Level, levels_of};
use crate::{army, files};

/// What shows over the window is laid out with: the map client's layout, the archives, the
/// battle's asset tables, the map's art, the catalogue, the game's manifest, the viewing player's
/// colour and the profile.
#[derive(Clone, Copy)]
pub(crate) struct Laying<'a> {
    pub layout: &'a AdventureLayout,
    pub archives: &'a [LodArchive<'a>],
    pub tables: &'a Tables,
    pub art: &'a ViewArt,
    pub catalogue: &'a Catalogue,
    pub manifest: &'a GameManifest,
    pub player: u8,
    pub bugs: Bugs,
}

impl Laying<'_> {
    /// The original number of the creature of `handle` (the battle's asset tables' `original`).
    pub fn number(&self, handle: u16) -> Option<u16> {
        let key = self.manifest.keys.creatures.get(usize::from(handle))?;
        self.tables.creatures.get(key).map(|e| e.original)
    }

    /// The window of the engine's open Altar in `observation` of a map of SoD or before (`sod`).
    pub fn open(
        &self,
        observation: &GameObservation,
        (rules, sod): (&GameRuleset, bool),
    ) -> Option<Open> {
        let mut positions = engine_worn(rules, &self.layout.hero.positions)?;
        if !sod {
            positions.truncate(view::POSITIONS - 1);
        }
        view::open(
            (self.catalogue, &|handle| self.number(handle)),
            (rules.core(), positions),
            observation,
            (&self.layout.altar, self.player, self.bugs),
        )
    }

    /// The box of `told` in `style` (`crate::hero::told_box`).
    fn told(&self, told: &Told, style: Style) -> Option<MessageBox> {
        crate::hero::told_box(
            (
                self.archives,
                &self.layout.message,
                self.art,
                self.catalogue,
            ),
            (told, style),
            (self.player, self.bugs),
        )
    }

    /// What `opening` shows over the window, laid out: a box, a held text, an artifact's box, a
    /// creature type's dialog centred (`dialog_place` 0x565334 with -1, -1), its hints' pictures
    /// decoded into `batch`; none for the Spell Book, whose book is its host's
    /// (`crate::altar_play`, [`Run::book`]), or what does not lay out.
    pub fn child(
        &self,
        opening: &Opening,
        rules: &GameRuleset,
        batch: &mut Batch,
    ) -> Option<Child> {
        let modal = |text: &str| {
            let laid = self.told(&Told::plain(text.to_owned()), Style::Ok)?;
            Some(Child::Box(message::Open::new(laid)))
        };
        match opening {
            Opening::Told(text) => modal(text),
            Opening::Popup(text) => {
                (self.told(&Told::plain(text.clone()), Style::Popup)).map(Child::Held)
            }
            Opening::Artifact { artifact, spell } => {
                let spell = spell.map(|s| spells::number(rules.core(), s));
                let told =
                    h3_map_view::hero::artifact_box(self.catalogue, u32::from(*artifact), spell);
                self.told(&told, Style::Popup).map(Child::Held)
            }
            Opening::Creature { creature, held } => {
                let sources = Sources {
                    manifest: self.manifest,
                    rules,
                    tables: self.tables,
                    catalogue: self.catalogue,
                };
                let parts = crate::hero::parts(
                    batch,
                    self.archives,
                    self.layout,
                    (self.catalogue, self.bugs),
                );
                let (sizes, _) = parts.ok()?;
                let modal = creature::open_type(
                    &sources,
                    (*creature, !held),
                    (&self.layout.stats, TYPE_AT, self.player, sizes),
                    &mut Memory::new(self.bugs),
                )?;
                Some(if *held {
                    Child::Held(modal.open.message)
                } else {
                    Child::Creature(Box::new(modal))
                })
            }
            Opening::Book => None,
        }
    }

    /// The description `described` a right press holds over a creature type's dialog
    /// (`crate::creature::popup`), its fonts decoded into `batch`.
    ///
    /// # Errors
    /// A font in no archive, or one that does not decode.
    pub fn popup(
        &self,
        batch: &mut Batch,
        described: (String, Option<message::Picture>),
    ) -> Result<MessageBox, String> {
        let layout = &self.layout.message;
        for name in [&layout.font, &layout.caption_font] {
            crate::hero::load(batch, self.archives, name)?;
        }
        crate::creature::popup(batch, layout, described, (self.player, self.bugs))
    }

    /// The level-up `level` over the window, its hero's facts in `observation` (its name, class and
    /// portrait as play's map gives them).
    pub fn level(&self, observation: &GameObservation, level: &Level) -> Option<LevelBox> {
        let Leveled {
            up,
            class,
            portrait,
            ..
        } = &level.leveled;
        let name = (h3_map_view::engine::hero_names(observation)
            .get(&up.hero)
            .cloned())
        .unwrap_or_else(|| {
            let key = h3_map_view::status::hero_key(up.hero);
            self.catalogue.text(&key, &h3_ui::text::Args::new())
        });
        let class = (self.catalogue)
            .known(&format!("hero-class.{class}"), &h3_ui::text::Args::new())
            .unwrap_or_default();
        let portrait = (self.art.status.portraits).get(usize::from(portrait.unwrap_or(up.hero)))?;
        let texts = up.texts(self.catalogue, &name, &class);
        let dialog = levels::dialog(&self.layout.level_up, up, texts, portrait, self.player);
        let offers = (up.offers.iter()).map(|offer| offer.description(self.catalogue));
        Some(LevelBox::new(dialog, offers.collect(), level.asks))
    }

    /// Everything `open` shows decoded into `batch` as it is drawn.
    ///
    /// # Errors
    /// An asset in no archive, or one that does not decode.
    pub fn decode(&self, open: &Open, batch: &mut Batch) -> Result<Scene, String> {
        self.scene(self.draws(open), batch)
    }

    /// The draw list of `open` ([`Open::draws`]).
    fn draws(&self, open: &Open) -> Vec<h3_ui::ui::Draw> {
        let layout = self.layout;
        open.draws(&layout.player_palette, &layout.message.font_palette)
    }

    /// `draws` alone as a scene, their assets decoded into `batch`.
    fn scene(&self, draws: Vec<h3_ui::ui::Draw>, batch: &mut Batch) -> Result<Scene, String> {
        let scene = Scene {
            draws: draws.into_iter().map(Draw::Dialog).collect(),
            view: None,
            cycles: Vec::new(),
            flags: String::new(),
            bugs: self.bugs,
        };
        for name in batch::names(&scene) {
            crate::hero::load(batch, self.archives, &name)?;
        }
        Ok(scene)
    }
}

/// The creature type's dialog's place centred on the screen (298 × 311).
const TYPE_AT: [i32; 2] = [251, 144];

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

/// Where an input points: a point on the screen, an item's centre by its id (the topmost box's
/// that has it), or an arrow of the bar (its right one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre.
    Item(u16),
    /// The bar's arrow.
    Arrow(bool),
}

/// The spots by name.
const ITEMS: [(&str, u16); 25] = [
    ("background", view::BACKGROUND),
    ("arrow-left", view::LEFT),
    ("arrow-right", view::RIGHT),
    ("held", view::HELD),
    ("held-text", view::HELD_TEXT),
    ("from-backpack", view::FROM_BACKPACK),
    ("all", view::ALL),
    ("to-creatures", view::TO_CREATURES),
    ("picked", view::PICKED),
    ("picked-text", view::PICKED_TEXT),
    ("given", view::GIVEN),
    ("given-text", view::GIVEN_TEXT),
    ("bar", view::BAR),
    ("max", view::MAX),
    ("all-creatures", view::ALL_CREATURES),
    ("to-artifacts", view::TO_ARTIFACTS),
    ("sacrifice", view::SACRIFICE),
    ("done", view::DONE),
    ("box", message::OK),
    ("offer-left", levels::PICTURES[0]),
    ("offer-right", levels::PICTURES[1]),
    ("next", view::NEXT),
    ("total", view::TOTAL),
    ("status", view::STATUS),
    ("book-close", h3_ui::book::CLOSE),
];

/// The spots by index: the first item, the step to the next, how many.
const INDEXED: [(&str, u16, u16, u16); 8] = [
    ("worn", view::WORN, 2, 19),
    ("backpack", view::BACKPACK, 1, 5),
    ("place", view::PLACE_PICTURES, 2, 22),
    ("place-text", view::PLACE_TEXTS, 2, 22),
    ("slot", view::SLOTS + 2, 3, 7),
    ("slot-text", view::SLOTS, 3, 7),
    ("side", view::GIVEN_SLOTS + 2, 3, 7),
    ("side-text", view::GIVEN_SLOTS, 3, 7),
];

/// A spot by its text: an item's name, `<part>:<index>`, `bar-left`, `bar-right` or `<x>,<y>`.
fn spot(text: &str) -> Result<Spot, String> {
    let no = || format!("altar: `{text}` is no spot");
    if let Some((_, id)) = ITEMS.iter().find(|(name, _)| *name == text) {
        return Ok(Spot::Item(*id));
    }
    match text {
        "bar-left" => return Ok(Spot::Arrow(false)),
        "bar-right" => return Ok(Spot::Arrow(true)),
        _ => {}
    }
    if let Some((part, index)) = text.split_once(':') {
        let index: u16 = index.parse().map_err(|_| no())?;
        return (INDEXED.iter())
            .find(|(name, _, _, count)| *name == part && index < *count)
            .map(|(_, first, step, _)| Spot::Item(first + step * index))
            .ok_or_else(no);
    }
    let numbers: Option<Vec<i32>> = text.split(',').map(|v| v.parse().ok()).collect();
    match numbers.as_deref() {
        Some([x, y]) => Ok(Spot::At([*x, *y])),
        _ => Err(no()),
    }
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `rpress:<spot>`,
/// `release`, `rrelease`, `key:<enter|escape|1|2|left|right>`.
///
/// # Errors
/// A text not understood.
pub fn input(text: &str) -> Result<Input, String> {
    match text {
        "release" => return Ok(Input::Release),
        "rrelease" => return Ok(Input::RightRelease),
        _ => {}
    }
    let no = || format!("altar: `{text}` is no input");
    let (verb, arg) = text.split_once(':').ok_or_else(no)?;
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
            "1" => 2,
            "2" => 3,
            _ => return Err(no()),
        })),
        _ => return Err(no()),
    })
}

/// A level-up's facts as the recording read them in the original: its level, the primary skill
/// raised and the offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawn {
    level: u8,
    primary: u8,
    offers: Vec<Offer>,
}

/// [`Drawn`] by its text `<level>:<primary>:<left>,<right>`.
fn drawn(text: &str) -> Option<Drawn> {
    let mut parts = text.split(':');
    let level = parts.next()?.parse().ok()?;
    let primary = parts.next()?.parse().ok().filter(|p| *p < 4)?;
    let (left, right) = parts.next()?.split_once(',')?;
    let frames = [left.parse::<i64>().ok()?, right.parse::<i64>().ok()?];
    let offers = (frames.into_iter().filter(|&f| f >= 0))
        .map(Offer::of_frame)
        .collect::<Option<Vec<_>>>()?;
    parts.next().is_none().then_some(Drawn {
        level,
        primary,
        offers,
    })
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    step: [i8; 2],
    hero: usize,
    inputs: Vec<Input>,
    levels: Vec<Drawn>,
    shown: Option<[u32; 2]>,
    before: bool,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

impl Options {
    /// Parses `<situation.toml> --step <up|down|left|right> --out <png> [--hero <k>] [--input
    /// <input>]... [--level-up <facts>]... [--shown <group>,<frame>] [--before-sod] [--install <dir>] [--map
    /// <dir>] [--packs <dir>]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut step, mut hero) = (None, None, 0);
        let (mut inputs, mut levels, mut before) = (Vec::new(), Vec::new(), false);
        let mut shown = None;
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            if arg == "--before-sod" {
                before = true;
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("altar: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--step" => {
                    step = Some(army::step(value).map_err(|e| e.replace("army", "altar"))?);
                }
                "--hero" => {
                    hero = value
                        .parse()
                        .map_err(|_| format!("altar: `--hero {value}` is no number"))?;
                }
                "--input" => inputs.push(input(value)?),
                "--level-up" => levels.push(
                    drawn(value)
                        .ok_or_else(|| format!("altar: `--level-up {value}` is no level-up"))?,
                ),
                "--shown" => {
                    let pair = value.split_once(',').map(|(g, f)| (g.parse(), f.parse()));
                    let Some((Ok(group), Ok(frame))) = pair else {
                        return Err(format!("altar: `--shown {value}` is no <group>,<frame>"));
                    };
                    shown = Some([group, frame]);
                }
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("altar: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("altar: which situation?")?,
            step: step.ok_or("altar: --step is required")?,
            hero,
            inputs,
            levels,
            shown,
            before,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("altar: --out is required")?,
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
            eprintln!("altar: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The point on the screen of `spot`: an item's centre of the topmost box that has it.
fn point(open: &Open, spot: Spot) -> Result<[i32; 2], String> {
    let centre = |message: &MessageBox, id: u16| {
        let [px, py] = message.dialog.place;
        (message.dialog.item(id))
            .and_then(Item::area)
            .map(|([x, y], [w, h])| [px + x + w / 2, py + y + h / 2])
    };
    match spot {
        Spot::At(at) => Ok(at),
        Spot::Item(id) => {
            let over = match open.child() {
                Some(Child::Box(b)) => centre(&b.message, id),
                Some(Child::Held(m)) => centre(m, id),
                Some(Child::Creature(modal)) => centre(&modal.open.message, id),
                None => open.level().and_then(|l| centre(l.message(), id)),
            };
            over.or_else(|| centre(&open.window, id))
                .ok_or_else(|| format!("no box shows item {id}"))
        }
        Spot::Arrow(right) => {
            let look = open.bar().look();
            let ([x, y], [w, h]) = (look.at, look.size);
            let x = if right { x + w - 8 } else { x + 8 };
            let [px, py] = open.window.dialog.place;
            Ok([px + x, py + y + h / 2])
        }
    }
}

/// Where the window runs: the engine's game, what is laid out over it, the report's lines and the
/// level-ups' facts the recording gives, not shown yet.
struct Run<'a> {
    begun: &'a mut Begun,
    laying: Laying<'a>,
    batch: Batch,
    lines: Vec<String>,
    drawn: VecDeque<Drawn>,
    /// The hero's spell book over the window while it shows (E24 M6 T9, design §6.64), its memory
    /// and the mouse's last point on it.
    book: Option<Book>,
    memory: h3_ui::book::Memory,
    mouse: [i32; 2],
}

impl Run<'_> {
    /// The spell book of the hero of the window `open` opened over it, its facts the engine's with
    /// the hero's artifacts as the window holds them.
    fn open_book(&mut self, open: &Open) -> Result<(), String> {
        let l = &self.laying;
        let sources = Sources {
            manifest: l.manifest,
            rules: &self.begun.rules,
            tables: l.tables,
            catalogue: l.catalogue,
        };
        let layout = &l.layout.book;
        let asked = (open.id, open.moved_artifacts());
        let facts = crate::book::facts(self.begun, &sources, asked, layout).ok_or("no book")?;
        let (texts, by) = ((layout, l.catalogue), (Opener::HeroScreen, l.player));
        self.book = Some(Book::open(&mut self.memory, facts, texts, by));
        Ok(())
    }

    /// The spell book's `answer` played through (a box laid out over it): whether it closed.
    fn booked(&self, book: &mut Book, answer: spell_book::Answer) -> bool {
        match answer {
            spell_book::Answer::Nothing | spell_book::Answer::Changed => false,
            spell_book::Answer::Open(told, style) => {
                book.give(self.laying.told(&told, style), style);
                false
            }
            spell_book::Answer::Closed | spell_book::Answer::Cast(_) => true,
        }
    }

    /// `input` given to the spell book over the window `open`, which takes the inputs again once
    /// it closed.
    fn book_input(&mut self, open: &mut Open, mut book: Book, input: &Input) -> Result<(), String> {
        let texts = self.laying.catalogue;
        if let Input::Hover(spot)
        | Input::Click(spot)
        | Input::Press(spot)
        | Input::RightPress(spot) = *input
        {
            self.mouse = match spot {
                Spot::At(at) => at,
                Spot::Item(id) => {
                    let dialog = match book.over() {
                        Some(Over::Told(told)) => &told.message.dialog,
                        Some(Over::Held(_)) | None => &book.layout.dialog,
                    };
                    let ([x, y], [w, h]) = (dialog.item(id).and_then(Item::area))
                        .ok_or_else(|| format!("no item {id} in the spell book"))?;
                    [dialog.place[0] + x + w / 2, dialog.place[1] + y + h / 2]
                }
                Spot::Arrow(_) => return Err("the spell book has no bar".into()),
            };
            book.moved(&mut self.memory, texts, self.mouse);
        }
        let first = match input {
            Input::Hover(_) => spell_book::Answer::Nothing,
            Input::Click(_) | Input::Press(_) => {
                book.press(&mut self.memory, texts, (self.mouse, false))
            }
            Input::RightPress(_) => book.press(&mut self.memory, texts, (self.mouse, true)),
            Input::Release => book.release(),
            Input::RightRelease => book.right_release(),
            Input::Key(scan) => book.key(&mut self.memory, texts, (scan.code, "key")),
        };
        let mut closed = self.booked(&mut book, first);
        if !closed {
            let then = match input {
                Input::Click(_) => book.release(),
                Input::Key(_) => book.key_up("key"),
                _ => spell_book::Answer::Nothing,
            };
            closed = self.booked(&mut book, then);
        }
        if closed {
            open.back(self.mouse, matches!(input, Input::Key(_)));
        } else {
            self.book = Some(book);
        }
        Ok(())
    }

    /// `command` played by Red in the engine, its view taken again: its events, or the refusal.
    fn apply(&mut self, command: GameCommand) -> Result<Vec<GameEvent>, String> {
        self.lines.push(format!("command {command:?}"));
        let engine = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
        let red = PlayerId::new(0);
        let begun = &mut *self.begun;
        let mut told = Vec::new();
        h3_game::apply(
            &mut begun.state,
            &begun.rules,
            Actor::Player(red),
            engine,
            &mut told,
        )
        .map_err(|e| format!("refused {:?}", reject(e)))?;
        begun.view = observe(&begun.state, &begun.rules, Viewer::Player(red));
        Ok(events(&told, Viewer::Player(red)))
    }

    /// The level-ups `events` tell of the window's hero laid out over it (`answered` the first
    /// told at its dialog's close: an answer's), each with the recording's facts where it gives
    /// them.
    fn level_up(&mut self, open: &mut Open, events: &[GameEvent], answered: bool) {
        let told = (&self.begun.view, &self.begun.rules);
        for mut level in levels_of(events, open.id, told, answered) {
            if let Some(drawn) = self.drawn.pop_front() {
                level.leveled.up.level = drawn.level;
                level.leveled.up.primary = drawn.primary;
                level.leveled.up.offers = drawn.offers;
            }
            if let Some(laid) = self.laying.level(&self.begun.view, &level) {
                open.level_up(laid);
            }
        }
    }

    /// The Altar again once no level-up shows.
    fn again(&mut self, open: &mut Open) -> Result<(), String> {
        let number = |handle| self.laying.number(handle);
        let kit = (
            self.laying.catalogue,
            &number as &dyn Fn(u16) -> Option<u16>,
        );
        let begun = &*self.begun;
        if open.level().is_none() && !open.again(kit, begun.rules.core(), &begun.view) {
            return Err(format!("no Altar again: {:?}", begun.view.decision));
        }
        Ok(())
    }

    /// `answer` played through: whether the window closed.
    fn play(&mut self, open: &mut Open, answer: Answer) -> Result<bool, String> {
        match answer {
            Answer::Nothing | Answer::Changed => {}
            Answer::Open(Opening::Book) => {
                self.lines.push("opened Book".into());
                self.open_book(open)?;
            }
            Answer::Open(opening) => {
                self.lines.push(format!("opened {opening:?}"));
                let child = (self.laying).child(&opening, &self.begun.rules, &mut self.batch);
                open.give(child);
            }
            Answer::Described(text, picture) => {
                self.lines.push("described".into());
                let popup = self.laying.popup(&mut self.batch, (text, picture))?;
                open.describe(popup);
            }
            Answer::Sacrifice(command) => match self.apply(command) {
                Ok(events) => {
                    let number = |handle| self.laying.number(handle);
                    let kit = (
                        self.laying.catalogue,
                        &number as &dyn Fn(u16) -> Option<u16>,
                    );
                    open.sacrificed(kit, self.begun.rules.core(), &self.begun.view);
                    self.level_up(open, &events, false);
                    self.again(open)?;
                }
                Err(why) => self.lines.push(why),
            },
            Answer::Level(offer) => {
                if let Some(offer) = offer {
                    let answer = WireAnswer::LevelUp { offer };
                    let events = self.apply(GameCommand::Answer { answer })?;
                    self.level_up(open, &events, true);
                }
                self.again(open)?;
            }
            Answer::Leave(leave, moves) => {
                self.apply(leave)?;
                for command in moves {
                    if let Err(why) = self.apply(command) {
                        self.lines.push(why);
                    }
                }
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// `input` given to `open`, its answers played through: whether the window closed.
    fn input(&mut self, open: &mut Open, input: &Input) -> Result<bool, String> {
        if let Some(book) = self.book.take() {
            return self.book_input(open, book, input).map(|()| false);
        }
        let answer = match input {
            Input::Hover(spot) => {
                open.moved(self.begun.rules.core(), point(open, *spot)?);
                Answer::Nothing
            }
            Input::Click(spot) => {
                let at = point(open, *spot)?;
                open.moved(self.begun.rules.core(), at);
                self.mouse = at;
                let pressed = open.press(self.begun.rules.core(), at);
                if self.play(open, pressed)? {
                    return Ok(true);
                }
                if let Some(book) = self.book.take() {
                    return self.book_input(open, book, &Input::Release).map(|()| false);
                }
                open.release(self.begun.rules.core())
            }
            Input::Press(spot) => {
                let at = point(open, *spot)?;
                open.moved(self.begun.rules.core(), at);
                open.press(self.begun.rules.core(), at)
            }
            Input::RightPress(spot) => {
                let at = point(open, *spot)?;
                open.moved(self.begun.rules.core(), at);
                open.right_press(at)
            }
            Input::Release => open.release(self.begun.rules.core()),
            Input::RightRelease => open.right_release(self.begun.rules.core()),
            Input::Key(scan) => {
                let by = format!("{:#x}", scan.code);
                let down = open.key(*scan, &by);
                if self.play(open, down)? {
                    return Ok(true);
                }
                open.key_up(self.begun.rules.core(), &by)
            }
        };
        self.play(open, answer)
    }
}

/// `head` and its parts, separated by spaces.
fn line(head: &str, parts: impl IntoIterator<Item = String>) -> String {
    let mut out = head.to_owned();
    for part in parts {
        out.push(' ');
        out.push_str(&part);
    }
    out
}

/// What the window holds, as `h3altar.py`'s `altar_facts` gives the original's.
fn window_lines(open: &Open) -> Vec<String> {
    let stage = open.stage();
    let number = |place| {
        stage
            .artifact(place)
            .map_or(-1, |a| i32::from(a.artifact.raw()))
    };
    let held = stage.held().map_or(-1, |t| number(t.from));
    let creatures = !open.shows_artifacts();
    let chosen = open.selected().filter(|_| creatures);
    let most = chosen.map_or_else(|| "-".into(), |_| (open.bar().ticks() - 1).to_string());
    let selected = match chosen {
        Some(s) => s.to_string(),
        None if creatures => "-1".into(),
        None => "-".into(),
    };
    let places = (0..view::stage::PLACES)
        .filter_map(|k| Some(format!("{k}:{}", number(stage.placed(k)?.from))));
    let screen = if creatures { "creatures" } else { "artifacts" };
    let altar = format!(
        "altar {screen} total {} held {held} selected {selected} most {most} status {}",
        open.total(),
        open.status(),
    );
    vec![
        altar.trim_end().to_owned(),
        line("places", places),
        line(
            "amounts",
            (open.amounts().iter())
                .filter(|_| creatures)
                .map(u32::to_string),
        ),
    ]
}

/// The hero `hero` as the original's record lists it: its worn artifacts by the original's
/// `positions`, its backpack.
fn hero_lines(hero: &h3_heroes::HeroDetails, positions: &[usize]) -> Vec<String> {
    let worn = (positions.iter().enumerate()).filter_map(|(p, &q)| {
        let a = hero.worn.get(q).copied().flatten()?;
        Some(format!("{p}:{}", a.artifact.raw()))
    });
    let bag = hero.backpack.iter().map(|a| a.artifact.raw().to_string());
    vec![line("artifacts", worn), line("bag", bag)]
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let paths = (options.install.as_path(), options.packs.as_path());
    let mut begun = begin(&options.file, paths, options.hero)?;
    army::stepped(&mut begun, options.step)?;
    let layout = files::load_layout(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let assets = options.map.join("../assets");
    let tables = h3_battle_client::assets::load(&assets, h3_battle_client::assets::ALL)?;
    let map_tables = files::load_tables(&options.map)?;
    let manifest = begun.manifest.clone();
    let bugs = Bugs::Original;
    let laying = Laying {
        layout: &layout,
        archives: &archives,
        tables: &tables,
        art: &map_tables.map,
        catalogue: &catalogue,
        manifest: &manifest,
        player: 0,
        bugs,
    };
    let mut open = laying
        .open(&begun.view, (&begun.rules, !options.before))
        .ok_or_else(|| format!("no Altar open: {:?}", begun.view.decision))?;
    let mut run = Run {
        begun: &mut begun,
        laying,
        batch: Batch::default(),
        lines: Vec::new(),
        drawn: options.levels.iter().cloned().collect(),
        book: None,
        memory: h3_ui::book::Memory::new(bugs),
        mouse: [0, 0],
    };
    let mut closed = false;
    for input in &options.inputs {
        match (closed, input) {
            // The pointer parked for a shot once it closed: nothing.
            (true, Input::Hover(_)) => {}
            (true, _) => return Err("an input after the window closed".into()),
            _ => closed = run.input(&mut open, input)?,
        }
    }
    let Run {
        mut batch,
        mut lines,
        book,
        ..
    } = run;
    let positions = engine_worn(&begun.rules, &layout.hero.positions).unwrap_or_default();
    let details = |id: u16| {
        (begun.state.hero(h3_contracts::HeroId::new(id)).cloned()).ok_or("the hero is gone")
    };
    if let (Some([group, frame]), Some(def)) = (options.shown, open.creature_mut()) {
        (def.group, def.frame) = (group, frame);
    }
    let mut draws = laying.draws(&open);
    if let Some(book) = &book {
        draws.extend(book.draws(&layout.player_palette));
    }
    let mut scene = laying.scene(draws, &mut batch)?;
    if closed {
        lines.push("answer closed".into());
        lines.extend(hero_lines(&details(open.id)?, &positions));
        scene.draws.clear();
    } else {
        let over = book.iter().flat_map(Book::boxes);
        for [x, y, w, h] in open.boxes().into_iter().chain(over) {
            lines.push(format!("box {x} {y} {w} {h}"));
        }
        if open.child().is_none() && open.level().is_none() && book.is_none() {
            lines.extend(window_lines(&open));
        }
        lines.extend(hero_lines(&open.stage().left(), &positions));
    }
    lines.push(
        format!("army {}", army::listed(&begun, &tables, open.id))
            .trim_end()
            .to_owned(),
    );
    let hero = details(open.id)?;
    // The original counts a level before its dialog, the engine at its answer.
    let level = match open.level() {
        Some(_) if !closed => "-".to_owned(),
        _ => hero.level.to_string(),
    };
    lines.push(format!("experience {} level {}", hero.experience, level));
    lines.push(match open.cursor().filter(|_| !closed) {
        Some(artifact) => format!("cursor artifact {artifact}"),
        None => "cursor default".into(),
    });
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
            "a.toml --step up --out x.png --hero 1 --input click:worn:2 --input rpress:sacrifice \
             --input key:escape --input release --input hover:10,20 --input press:bar-right \
             --input rrelease --input click:slot:1 --input key:1 --input hover:bar-left \
             --level-up 3:0:5,-1 --level-up 4:3:40,36 --shown 2,5 --before-sod --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!((o.step, o.hero, o.before), ([0, -1], 1, true));
        assert_eq!(o.shown, Some([2, 5]));
        assert_eq!(o.inputs.len(), 10);
        assert_eq!(o.inputs[0], Input::Click(Spot::Item(view::WORN + 4)));
        assert_eq!(o.inputs[1], Input::RightPress(Spot::Item(view::SACRIFICE)));
        assert_eq!(o.inputs[2], Input::Key(Scan::plain(edit::ESCAPE)));
        assert_eq!(o.inputs[4], Input::Hover(Spot::At([10, 20])));
        assert_eq!(o.inputs[5], Input::Press(Spot::Arrow(true)));
        assert_eq!(o.inputs[7], Input::Click(Spot::Item(view::SLOTS + 5)));
        assert_eq!(o.inputs[8], Input::Key(Scan::plain(2)));
        assert_eq!(o.levels.len(), 2);
        assert_eq!((o.levels[0].level, o.levels[0].primary), (3, 0));
        assert_eq!(
            o.levels[0].offers,
            Offer::of_frame(5).into_iter().collect::<Vec<_>>()
        );
        assert_eq!(o.levels[1].offers.len(), 2);
        for bad in [
            "a.toml --out x.png",
            "a.toml --step up",
            "--step up --out x.png",
            "a.toml --step north --out x.png",
            "a.toml --step up --out x.png --hero x",
            "a.toml --step up --out x.png --input fly:1",
            "a.toml --step up --out x.png --input click:worn:19",
            "a.toml --step up --out x.png --input click:worn:x",
            "a.toml --step up --out x.png --input click:1,2,3",
            "a.toml --step up --out x.png --input key:f1",
            "a.toml --step up --out x.png --input clickok",
            "a.toml --step up --out x.png --level-up 3:4:5,6",
            "a.toml --step up --out x.png --level-up 3:1:5",
            "a.toml --step up --out x.png --level-up 3:1:5,6:7",
            "a.toml --step up --out x.png --shown 2",
            "a.toml --step up --out x.png --what 1",
            "a.toml --step",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_spots_and_the_lines() {
        for (name, _) in ITEMS {
            assert!(matches!(spot(name), Ok(Spot::Item(_))), "{name}");
        }
        for (part, first, step, count) in INDEXED {
            let last = format!("{part}:{}", count - 1);
            assert_eq!(spot(&last), Ok(Spot::Item(first + step * (count - 1))));
            assert!(spot(&format!("{part}:{count}")).is_err(), "{part}");
        }
        assert_eq!(line("places", []), "places");
        let parts = ["0:7", "3:9"].map(String::from);
        assert_eq!(line("places", parts), "places 0:7 3:9");
    }
}
