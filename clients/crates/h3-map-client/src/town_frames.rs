//! `town-frames`: the town screen's recorded sequences replayed without the original (E24 M7
//! T2c1; `docs/epics/E24-design-m7.md` §7.13, §7.16), for the comparison with their timelines
//! (`h3map.py drawn`, the runbook's "The town screen's sequences"). A sequence of
//! `<map>/town/sequences.toml`: its live part at the opening's first frame step
//! (`timelines/<id>-live.toml`, a still's kept part) gives the town, its panel and the mouse's
//! point; its situation (`situations/`) the town's name, the screen player's towns and the
//! heroes' names and pictures; since E24 M7 T2c2a the engine's rules (the repository's packs)
//! the growth boxes' parts. Its inputs are played by `h3_map_view::town::sequence` millisecond by
//! millisecond, and the numbers its timeline holds (the frame steps, the counters, the hovered
//! building, the list, the cursor, the topmost dialog, Exit's state) are compared with the
//! recorded `timelines/<id>.txt`: a difference fails. Then the whole screen (the view's last draw,
//! the panel with the status bar's text, the list as scrolled, a pressed button, the resource bar,
//! a box over them, the fade, the cursor: none while a box is held) is written as
//! `<out>/ours/t<ms>.png` at every millisecond from the load on where ours changed or the
//! timeline holds a screen, until the screen's end. Since E24 M7 T2c2b (§7.18) the battle's asset
//! tables and the engine's rules give the town's creatures (a dwelling's popup and hover), and the
//! popups drawn are the description boxes, the kept town's quick view and a dwelling's popup.
//! *Provisional* (the agent's): the command's form.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::{PlayerId, TownId};
use h3_game::{Actor, BuildingSet, GameSetup, Viewer};
use h3_map::Limits;
use h3_map_view::art::MapArt;
use h3_map_view::layout::AdventureLayout;
use h3_map_view::panels;
use h3_map_view::reach::TownOpened;
use h3_map_view::situation::TownSpec;
use h3_map_view::situation::{Situation, hero_type};
use h3_map_view::status::hero_key;
use h3_map_view::tables::ViewArt;
use h3_map_view::town::build::Record;
use h3_map_view::town::dwelling::TownCreatures;
use h3_map_view::town::panel;
use h3_map_view::town::played;
use h3_map_view::town::quick;
use h3_map_view::town::sequence::{
    self, Ask, Given, HallFacts, HallKit, Input, Key, Opening, Screen, Timed, Town, Visit, Window,
    WindowKit,
};
use h3_map_view::town::shown::TownShown;
use h3_map_view::town::still::Still;
use h3_map_view::town::visit::{Visited, VisitedTown};
use h3_protocol::map::game::{answer, command_to_engine, events, observe};
use h3_protocol::wire::game::{
    Answer as WireAnswer, GameAnswer, GameCommand, GameEvent, GameObservation, GameQuery,
    SkillOffer, TownCommand,
};
use h3_render::Bugs;
use h3_ui::stats::{Memory, Steps};
use h3_ui::text::{Args, Catalogue};
use h3_ui::ui::Draw;
use serde::Deserialize;

use crate::creature::KeptSetup;
use crate::files;
use crate::tavern_play::{self, Place, Tavern};
use crate::town::{load_table, load_town_layout};
use crate::town_play;
use crate::town_play::levels::{Done, Level, Shown};
use crate::town_screen::Kit;
use crate::university_play::{self, University};
use h3_battle_client::writes;

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    id: String,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
    /// Play's facts and boxes in place of the kept ones (E24 M7 T3a2, `--engine`).
    engine: bool,
    /// A still drawn by the sequence's replay in place of its frames (E24 M7 T5c2: the guild's
    /// book offer over the town screen, [`book_still`]).
    still: Option<Shot>,
}

/// A still the replay draws (E24 M7 T5c2): its sequence's inputs replaced by a click at `click`
/// in `at` (the screen as the sequence's first frame step left it), the screen then drawn with the
/// cursor at `pointer` into `png`.
#[derive(Debug, PartialEq, Eq)]
struct Shot {
    at: u32,
    click: [i32; 2],
    pointer: [i32; 2],
    png: PathBuf,
}

/// The millisecond a still's click comes in its sequence's replay: after the opening's first
/// frame step (250: `town_open` stops the clock once it ran).
const STILL_CLICK: u32 = sequence::SHOWN + 1;

/// The guild's book offer's still of `situation`'s town at `town` with the new game's `seed`
/// (E24 M7 T5c2, design §7.34): the town screen as a town still's opening leaves it is the town
/// sequence's of the same situation, town and seed at its first frame step (its first live part:
/// `town_open` stops there), the click its first input's (the guild's; the sequence `named` where
/// the situation's first with a click is another's); the offer's box over it,
/// the default cursor at the kept `pointer`, drawn into `out` from `install`, `map` and `packs`.
///
/// # Errors
/// No such sequence, or its replay's.
pub(crate) fn book_still(
    (install, map, packs): (&Path, &Path, &Path),
    (situation, town, seed, named): (&str, [u16; 2], u32, Option<&str>),
    pointer: [i32; 2],
    out: &Path,
) -> Result<(), String> {
    let set = map.join("town");
    let sequences: Sequences =
        toml::from_str(&read(&set.join("sequences.toml"))?).map_err(|e| e.to_string())?;
    let (entry, click) = sequences
        .sequence
        .iter()
        .filter(|e| e.situation == situation && e.seed == seed)
        .filter(|e| e.town.map(u16::from) == town && named.is_none_or(|id| e.id == id))
        .find_map(|e| e.inputs.first().and_then(|i| i.click).map(|c| (e, c)))
        .ok_or_else(|| format!("no town sequence of `{situation}` with a click to replay"))?;
    let options = Options {
        id: entry.id.clone(),
        install: install.to_path_buf(),
        map: map.to_path_buf(),
        packs: packs.to_path_buf(),
        out: out.with_extension("frames"),
        engine: false,
        still: Some(Shot {
            at: STILL_CLICK,
            click,
            pointer,
            png: out.to_path_buf(),
        }),
    };
    replay(&options).map(|_| ())
}

impl Options {
    /// Parses `<id> --out <dir> [--install <dir>] [--map <dir>] [--packs <dir>] [--engine]`.
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut ident, mut install, mut map, mut packs, mut out) = (None, None, None, None, None);
        let mut engine = false;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && ident.is_none() {
                ident = Some(arg.clone());
                continue;
            }
            if arg == "--engine" {
                engine = true;
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("town-frames: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("town-frames: unexpected `{other}`")),
            }
        }
        Ok(Self {
            id: ident.ok_or("town-frames: which sequence?")?,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("town-frames: --out is required")?,
            engine,
            still: None,
        })
    }
}

/// Runs the command.
#[must_use]
pub fn run(options: &Options) -> ExitCode {
    match replay(options) {
        Ok(summary) => {
            println!("town-frames {}: {summary}", options.id);
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("town-frames {}: {message}", options.id);
            ExitCode::FAILURE
        }
    }
}

/// An input as `sequences.toml` writes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct InputEntry {
    at: u32,
    pointer: Option<[i32; 2]>,
    click: Option<[i32; 2]>,
    press: Option<[i32; 2]>,
    release: Option<[i32; 2]>,
    rpress: Option<[i32; 2]>,
    rrelease: Option<[i32; 2]>,
    keydown: Option<String>,
    keyup: Option<String>,
}

/// A sequence of `sequences.toml` (the fields the replay reads; the harness's own pass by).
#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    situation: String,
    town: [u8; 2],
    ms: u32,
    #[serde(default)]
    inputs: Vec<InputEntry>,
    outlines: Option<u8>,
    /// The music asked for recorded (E24 M7 T1b2b; compared since T2c3).
    #[serde(default)]
    music: bool,
    /// The visit's boxes the opening shows (E24 M7 T3a2, design §7.21): in play the engine's
    /// events give them (`h3_map_view::town::visit::boxes`), here the recording's facts, by kind.
    #[serde(default)]
    visit: Vec<VisitEntry>,
    /// The visit's boxes and level-ups a build from the hall shows (E24 M7 T7c1, design-m7
    /// §7.59), as `visit` writes them: the recording's (the replay's engine game holds no
    /// garrison hero without `--engine`). With `--engine` play's, from the build's events (E24
    /// M7's leftovers, §7.83, `MCL-STUB-207` lifted).
    #[serde(default)]
    build_visit: Vec<VisitEntry>,
    /// The heroes' moves the original refused (E24 M7 T3b, design §7.22): in play the engine's
    /// refusal gives the box, here the recording's, by its kind.
    #[serde(default)]
    refused: Vec<RefusedEntry>,
    /// The new game's seed (E24 M7 T5b): the guild's spells' kept still's.
    #[serde(default)]
    seed: u32,
    /// The original's generator's state at the sequence's windows (E24 M7 T5c2, design §7.34:
    /// searched from the fort's recorded draws; the start's draws are the original's own).
    #[serde(default)]
    generator: u32,
    /// The engine game's seed with `--engine` (E24 M7's leftovers, design-m7 §7.83): one whose
    /// heroes' level seeds give the recorded level-ups' draws (searched, as `generator` is; the
    /// original's new game's draws are its own); none: every situation's
    /// ([`crate::creature::SEED`]).
    engine_seed: Option<u64>,
}

/// A heroes' move refused as `sequences.toml` writes it: the click's millisecond and its box's
/// kind (`no-room` GENRLTXT 276, `heroes` 19 with the heroes' `count`, `empty` 20).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RefusedEntry {
    at: u32,
    #[serde(rename = "box")]
    kind: String,
    count: Option<i64>,
}

/// The text of the refusal's box `entry` writes.
fn refused_text(entry: &RefusedEntry, texts: &Catalogue) -> Result<String, String> {
    let [no_room, heroes, empty] = town_play::REFUSALS;
    Ok(match entry.kind.as_str() {
        "no-room" => texts.text(no_room, &Args::new()),
        "heroes" => {
            let count = entry.count.ok_or("the heroes' refusal without its count")?;
            texts.text(heroes, &Args::new().number("count", count))
        }
        "empty" => texts.text(empty, &Args::new()),
        other => return Err(format!("no refusal's box `{other}`")),
    })
}

/// A visit's box as `sequences.toml` writes it: its kind (`vortex`, `stables`, `attack`,
/// `defense`, `power`, `knowledge`, `scholars`) and the Academy's experience `points`; since E24
/// M7 T6d3 a level-up's dialog after the box before it (`level`: the `hero` by type as the kept
/// parts name it, its new `level`; its primary skill and offers the kept timeline's).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct VisitEntry {
    kind: String,
    points: Option<u32>,
    hero: Option<u8>,
    level: Option<u8>,
}

/// A level-up `entry` writes (E24 M7 T6d3): its hero's type and its new level; none for a box.
fn level_of(entry: &VisitEntry) -> Result<Option<(u8, u8)>, String> {
    if entry.kind != "level" {
        return Ok(None);
    }
    let hero = entry.hero.ok_or("a level-up without its hero")?;
    let level = entry.level.ok_or("a level-up without its level")?;
    Ok(Some((hero, level)))
}

/// The visit's box `entry` writes.
fn visited(entry: &VisitEntry) -> Result<Visited, String> {
    Ok(match entry.kind.as_str() {
        "vortex" => Visited::Vortex,
        "stables" => Visited::Stables,
        "attack" => Visited::Primary(0),
        "defense" => Visited::Primary(1),
        "power" => Visited::Primary(2),
        "knowledge" => Visited::Primary(3),
        "scholars" => Visited::Scholars(entry.points.ok_or("the Academy's box without points")?),
        other => return Err(format!("no visit's box `{other}`")),
    })
}

/// The visit's steps `entries` write (the opening's `visit`, a build's `build_visit`), each
/// level-up's hero and level queued on `ups`.
fn visit_steps(
    entries: &[VisitEntry],
    ups: &mut VecDeque<(u8, u8)>,
    texts: &Catalogue,
) -> Result<Vec<Visit>, String> {
    let mut steps = Vec::new();
    for entry in entries {
        match level_of(entry)? {
            Some(up) => {
                ups.push_back(up);
                steps.push(Visit::LevelUp);
            }
            None => steps.extend(town_play::boxes(&[visited(entry)?], texts)),
        }
    }
    Ok(steps)
}

/// The sequences' file.
#[derive(Debug, Deserialize)]
struct Sequences {
    sequence: Vec<Entry>,
}

/// A key's xdotool name as the harness writes it.
fn key(name: &str) -> Result<Key, String> {
    match name {
        "Up" => Ok(Key::Up),
        "Down" => Ok(Key::Down),
        "space" => Ok(Key::Space),
        "Return" => Ok(Key::Return),
        "Escape" => Ok(Key::Escape),
        other => Err(format!("no key `{other}`")),
    }
}

/// An entry's input.
fn input(entry: &InputEntry) -> Result<Timed, String> {
    let given = [
        entry.pointer.map(Input::Pointer),
        entry.click.map(Input::Click),
        entry.press.map(Input::Press),
        entry.release.map(Input::Release),
        entry.rpress.map(Input::RightPress),
        entry.rrelease.map(Input::RightRelease),
        entry
            .keydown
            .as_deref()
            .map(key)
            .transpose()?
            .map(Input::KeyDown),
        entry
            .keyup
            .as_deref()
            .map(key)
            .transpose()?
            .map(Input::KeyUp),
    ];
    let mut inputs = given.into_iter().flatten();
    match (inputs.next(), inputs.next()) {
        (Some(input), None) => Ok(Timed {
            at: entry.at,
            input,
        }),
        _ => Err(format!("the input at {} ms is not one input", entry.at)),
    }
}

/// The names of a situation's heroes by hero type: the map's own, else the type's (the `hero`
/// family's), the type the class's first not taken by an earlier hero, or the one it names.
fn hero_names(situation: &Situation, texts: &Catalogue) -> BTreeMap<u8, String> {
    let mut taken: BTreeMap<u8, usize> = BTreeMap::new();
    let mut names = BTreeMap::new();
    for hero in &situation.heroes {
        let nth = taken.entry(hero.class).or_default();
        if let Some(kind) = hero.hero_type.or_else(|| hero_type(hero.class, *nth)) {
            let name = hero
                .name
                .clone()
                .unwrap_or_else(|| texts.text(&hero_key(kind), &Args::new()));
            names.insert(kind, name);
        }
        *nth += usize::from(hero.hero_type.is_none());
    }
    names
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Whether the sequence `id`'s town has a boat spot (E24 M7 T4c2: its first kept live part's
/// `spot`, [255, 255] none), the original's (since E24 M7 T4d1 the hall's is the view's, checked
/// against it: MCL-Q305).
fn water(timelines: &Path, id: &str) -> Result<bool, String> {
    #[derive(Deserialize)]
    struct Spot {
        #[serde(default)]
        spot: Option<[u8; 2]>,
    }
    let path = timelines.join(format!("{id}-live.toml"));
    let kept: Spot =
        toml::from_str(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(kept.spot.is_some_and(|s| s != [255, 255]))
}

/// The sequence's kept live parts: at the opening's first frame step (`<id>-live.toml`), then
/// after each change of the town or its heroes (`<id>-live-<n>.toml`, n from 2; E24 M7 T2c3).
fn stills(timelines: &Path, id: &str) -> Result<Vec<Still>, String> {
    let mut stills = Vec::new();
    for n in 1.. {
        let path = if n == 1 {
            timelines.join(format!("{id}-live.toml"))
        } else {
            timelines.join(format!("{id}-live-{n}.toml"))
        };
        if n > 1 && !path.exists() {
            break;
        }
        let still = Still::parse(&read(&path)?).map_err(|e| format!("{}: {e}", path.display()))?;
        stills.push(still);
    }
    Ok(stills)
}

/// A sequence's game begun by the engine (E24 M7 T3a2, `--engine`; design §7.21): the situation
/// begun as the dialogs' are (`crate::creature::begin`), Red's `TownCommand::Open` of the town at
/// `place` of its list played, the visit's boxes from the events Red was told
/// (`h3_map_view::town::visit::boxes`); since E24 M7 T3b (§7.22) its moves played after it, the
/// bars' windows laid out from its view (both modes) and, with `--engine`, each move's facts
/// play's.
struct Engine {
    begun: crate::creature::Begun,
    map: MapArt,
    town: (h3_map_view::town::Table, panel::TownLayout),
    place: usize,
    /// The visit's boxes and, since E24 M7 T6d4 part b (design-m7 §7.55), its level-ups from the
    /// opening's events (`town_play::levels::visiting`).
    visiting: town_play::levels::Visiting,
    /// The ally's heroes the harness wrote into Red's towns as their garrison heroes (E24 M7 T9,
    /// [`Self::holding`]).
    written: Vec<heroes::Written>,
    /// The towns whose garrison hero went in by play, the hero shown there where the engine's map
    /// keeps it (E24 M7 T9).
    entered: Vec<heroes::Staged>,
}

impl Engine {
    /// The game with the ally's heroes the harness writes into Red's towns of `situation`, and
    /// Red's own that went into a garrison by play, shown there ([`Self::told`]; E24 M7 T9) while
    /// the engine's map keeps them where the map has them.
    fn holding(self, situation: &Situation) -> Self {
        Self {
            written: heroes::written(situation),
            entered: heroes::entered(situation),
            ..self
        }
    }

    /// The game of the situation `path` begun, the `kept` facts written into its setup first
    /// (E24 M7 T6d3, [`heroes::kept_setup`]), the garrison heroes of `staged` and their visitors
    /// brought into their towns by Red's own commands (E24 M7's leftovers, design-m7 §7.83; none
    /// without `--engine`; `seed` the game's), and Red's `Open` played: unless the opened town's visitor's walk in is
    /// the opening's visit ([`heroes::Staged::visits`]: a hero's entry sends no `Open`).
    fn begin(
        options: &Options,
        (path, kept, staged, seed): (&Path, &KeptSetup<'_>, &[heroes::Staged], u64),
        place: usize,
        given: (&AdventureLayout, &ViewArt, &Catalogue),
        battle: &h3_view::tables::Tables,
    ) -> Result<Self, String> {
        let install = (options.install.as_path(), options.packs.as_path());
        let begun = crate::creature::begin_with(path, install, (0, seed), kept)?;
        let raw = h3_map::read(&begun.bytes, &Limits::default()).map_err(|e| e.to_string())?;
        let map = MapArt::from_raw(&raw).map_err(|e| e.to_string())?;
        let town = (load_table(&options.map)?, load_town_layout(&options.map)?);
        let mut engine = Self {
            begun,
            map,
            town,
            place,
            visiting: town_play::levels::Visiting::default(),
            written: Vec::new(),
            entered: Vec::new(),
        };
        let mut entered = None;
        for town in staged {
            let id = engine.town_at(town.town)?;
            let mut told = Vec::new();
            for command in town.commands(&engine.view(), id) {
                let events = (engine.played(command)?)
                    .map_err(|why| format!("a staged hero's move refused: {why}"))?;
                told.extend(events);
            }
            if town.visits {
                entered = Some((id, told));
            }
        }
        // The view as the opening finds it (the heroes staged).
        engine.begun.view = engine.view();
        let sources = engine.sources(given, battle);
        let opened = TownOpened::Listed(place);
        let id = town_play::opened_town(&engine.begun.view, opened, &sources)
            .ok_or("no town of Red's at the opening's place")?;
        let events = match entered.filter(|(town, _)| *town == id) {
            Some((_, events)) => events,
            None => (engine.played(GameCommand::Town {
                command: TownCommand::Open { town: id },
            })?)
            .map_err(|why| format!("the opening refused: {why}"))?,
        };
        let facts = engine.facts(given, battle)?;
        let view = engine.view();
        engine.visiting = town_play::levels::visiting(
            &events,
            (
                facts.heroes,
                VisitedTown::of(&view, id, &[0]),
                &[None, None],
            ),
            (Some(&view), &engine.begun.rules),
            given.2,
        );
        Ok(engine)
    }

    /// Red's open level-up answered with `offer` (E24 M7 T6d4 part b, design-m7 §7.55: the
    /// visit's level-up over the town screen with `--engine`): the hero's next level-ups the
    /// answer's events tell (`town_play::levels::levels_of`).
    fn answer_level(&mut self, offer: SkillOffer, hero: u16) -> Result<Vec<Level>, String> {
        let events = (self.played(GameCommand::Answer {
            answer: WireAnswer::LevelUp { offer },
        })?)
        .map_err(|why| format!("the level-up's answer refused: {why}"))?;
        let view = self.view();
        Ok(town_play::levels::levels_of(
            &events,
            hero,
            (&view, &self.begun.rules),
            true,
        ))
    }

    /// Play's sources of the game.
    fn sources<'a>(
        &'a self,
        (layout, tables, texts): (&'a AdventureLayout, &'a ViewArt, &'a Catalogue),
        battle: &'a h3_view::tables::Tables,
    ) -> town_play::Sources<'a> {
        town_play::Sources {
            layout,
            tables,
            texts,
            town: &self.town,
            battle,
            map: &self.map,
            rules: &self.begun.rules,
            picks: None,
            bugs: Bugs::Original,
            screens: &[],
        }
    }

    /// The town screen's facts of Red's towns in the game now (E24 M7's T90 read-in, design-m7
    /// §7.56: play's `GameQuery::TownScreen`, the engine's `h3_game::town_screen` on the wire), so
    /// that play's facts stay comparable with the recordings.
    fn screens(&self) -> Vec<(u16, h3_protocol::wire::game::TownScreen)> {
        let (state, rules) = (&self.begun.state, &self.begun.rules);
        (self.view().towns.iter())
            .filter_map(|t| {
                h3_game::town_screen(state, rules, RED, TownId::new(t.town))
                    .map(|view| (t.town, h3_protocol::map::game::town_screen(&view)))
            })
            .collect()
    }

    /// Red's view now with its ally's heroes its towns' answers tell laid in (E24 M7 T9, design-m7
    /// §7.93: `played::with_allies`, as play's bars' dialogs read it), those the harness wrote
    /// into a garrison as their own player's view holds them ([`heroes::Written::lay_in`]).
    fn told(&self) -> GameObservation {
        let mut view = played::with_allies(&self.view(), &self.screens()).into_owned();
        for hero in &self.written {
            hero.lay_in(&mut view, &self.begun);
        }
        for staged in &self.entered {
            if let Ok(town) = self.town_at(staged.town) {
                staged.go_in(&mut view, town);
            }
        }
        view
    }

    /// Red's `TownCommand::Switch` to the town at `place` of its list played (E24 M7's T90
    /// read-in, design-m7 §7.56: play's at each switch, MCL-Q304; this game sends the opening's
    /// `Open`): the engine's refusal (its error's name), none when taken.
    fn switch(
        &mut self,
        place: usize,
        given: (&AdventureLayout, &ViewArt, &Catalogue),
        battle: &h3_view::tables::Tables,
    ) -> Result<Option<String>, String> {
        let town = {
            let sources = self.sources(given, battle);
            town_play::opened_town(&self.view(), TownOpened::Listed(place), &sources)
                .ok_or("no town of Red's at the switch's place")?
        };
        self.apply(GameCommand::Town {
            command: TownCommand::Switch { town },
        })
    }

    /// Red's view now.
    fn view(&self) -> GameObservation {
        observe(&self.begun.state, &self.begun.rules, Viewer::Player(RED))
    }

    /// The facts of Red's view now as play builds them (`town_play::Facts::of`, since E24 M7's T90
    /// read-in with the town screen's facts of Red's towns, [`Self::screens`]), the opened town's
    /// place shown.
    fn facts(
        &self,
        given: (&AdventureLayout, &ViewArt, &Catalogue),
        battle: &h3_view::tables::Tables,
    ) -> Result<town_play::Facts, String> {
        let screens = self.screens();
        let sources = town_play::Sources {
            screens: &screens,
            ..self.sources(given, battle)
        };
        town_play::Facts::of(&self.view(), TownOpened::Listed(self.place), &sources, 0)
    }

    /// The hall's facts of the opened town (E24 M7 T4c2, as `hall`'s stills take them, design
    /// §7.27): its buildings and the hall's offer the engine's (each by original id), nothing
    /// buildable once built today, what is paid by the kept `treasury` (the original's own test
    /// 0x46177A: the engine starts from a difficulty's row), the owner's Capitol and since E24 M7
    /// T4d1 the boat spot the view's (MCL-Q305), checked against the original's `water` for a
    /// faction with a Shipyard (the original keeps no spot for the others); the town of `faction`
    /// (the original's code).
    fn hall(
        &self,
        (anchor, faction): ([u8; 2], u8),
        treasury: &[i32; 7],
        water: bool,
        record: &Record,
    ) -> Result<HallFacts, String> {
        let (state, rules) = (&self.begun.state, &self.begun.rules);
        let raw = self.town_at(anchor)?;
        let id = TownId::new(raw);
        let town = state.towns().get(id).ok_or("the engine has no such town")?;
        let town_record = rules
            .towns()
            .town(town.faction())
            .ok_or("the rules have no record of the town's faction")?;
        let originals = |set: BuildingSet| -> Vec<u8> {
            let mut ids: Vec<u8> = set
                .iter()
                .filter_map(|b| town_record.building(b).and_then(|b| b.original_id))
                .collect();
            ids.sort_unstable();
            ids
        };
        let offer = state
            .town_offer(rules, RED, id)
            .ok_or("Red has no offer of the town")?;
        let view = self.view();
        let built_today = view.towns.iter().any(|t| t.town == raw && t.built_today);
        let seen = (view.towns.iter().find(|t| t.town == raw))
            .and_then(|t| t.buildings.as_ref())
            .is_some_and(|b| b.water);
        // The original keeps a spot only for a faction with a Shipyard, the engine the map's.
        let shipyard = record.entry(h3_map_view::town::hall::SHIPYARD).is_some();
        if shipyard && seen != water {
            return Err(format!(
                "the engine's boat spot is not the original's: water {seen} (kept {water})"
            ));
        }
        let buildable = if built_today {
            Vec::new()
        } else {
            originals(offer.buildable)
        };
        let pays = |b: &u8| {
            record.entry(*b).is_some_and(|e| {
                e.cost.iter().all(|&(r, amount)| {
                    treasury
                        .get(usize::from(r))
                        .is_some_and(|&have| i64::from(have) >= i64::from(amount))
                })
            })
        };
        Ok(HallFacts {
            faction,
            viewer: 0,
            standing: originals(played::standing(town, town_record)),
            every_built: originals(town.built()),
            built_today,
            possible: originals(offer.possible),
            payable: buildable.iter().copied().filter(pays).collect(),
            buildable,
            holds_capitol: view.towns.iter().any(|t| t.owner == Some(0) && t.capitol),
            water: seen,
            own: true,
        })
    }

    /// The hall's facts of the town at `anchor` as play builds them (E24 M7 T8, R4-3, `--engine`:
    /// `played::hall` on Red's view with the engine's offer as play's `Session::offer` asks it,
    /// `GameQuery::TownOffer`, its paid marks the view's treasury's).
    fn played_hall(&self, anchor: [u8; 2]) -> Result<HallFacts, String> {
        let (state, rules) = (&self.begun.state, &self.begun.rules);
        let raw = self.town_at(anchor)?;
        let offer = match answer(state, rules, RED, GameQuery::TownOffer { town: raw }) {
            GameAnswer::TownOffer { offer, .. } => offer,
            _ => None,
        };
        played::hall(&self.view(), (raw, offer.as_ref()), rules, 0)
    }

    /// The engine's command building `building` (an original id) in the opened town (E24 M7 T4c2:
    /// `TownCommand::Build` with the building's index in its faction's record).
    fn build(&self, anchor: [u8; 2], building: u8) -> Result<GameCommand, String> {
        let (state, rules) = (&self.begun.state, &self.begun.rules);
        let raw = self.town_at(anchor)?;
        let town = state
            .towns()
            .get(TownId::new(raw))
            .ok_or("the engine has no such town")?;
        let record = rules
            .towns()
            .town(town.faction())
            .ok_or("the rules have no record of the town's faction")?;
        let index = record
            .buildings
            .iter()
            .position(|b| b.original_id == Some(building))
            .and_then(|at| u8::try_from(at).ok())
            .ok_or_else(|| format!("no building {building} in the town's record"))?;
        Ok(GameCommand::Town {
            command: TownCommand::Build {
                town: raw,
                building: index,
            },
        })
    }

    /// The id of the town anchored at `anchor` (on the surface), the sequence's.
    fn town_at(&self, [x, y]: [u8; 2]) -> Result<u16, String> {
        self.view()
            .towns
            .iter()
            .find(|t| {
                t.anchor.x == u16::from(x) && t.anchor.y == u16::from(y) && t.anchor.level == 0
            })
            .map(|t| t.town)
            .ok_or_else(|| format!("no town anchored at ({x}, {y})"))
    }

    /// `command` played as Red's: the engine's refusal (its error's name), none when taken.
    fn apply(&mut self, command: GameCommand) -> Result<Option<String>, String> {
        Ok(self.played(command)?.err())
    }

    /// `command` played as Red's: the events Red was told, or the engine's refusal (its error's
    /// name).
    fn played(&mut self, command: GameCommand) -> Result<Result<Vec<GameEvent>, String>, String> {
        let command = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
        let begun = &mut self.begun;
        let mut told = Vec::new();
        let taken = h3_game::apply(
            &mut begun.state,
            &begun.rules,
            Actor::Player(RED),
            command,
            &mut told,
        );
        Ok(match taken {
            Ok(_) => Ok(events(&told, Viewer::Player(RED))),
            Err(why) => Err(format!("{why:?}")),
        })
    }
}

/// Red, the screen player.
const RED: PlayerId = PlayerId::new(0);

/// The mouse's point the `timeline` records at the town's load (its last `cursor` line by
/// `sequence::LOAD`: the drawn point, the harness's park), none without one.
fn parked(timeline: &str) -> Option<[i32; 2]> {
    let (_, _, value) = sequence::recorded(timeline)
        .into_iter()
        .rfind(|(at, kind, _)| kind == "cursor" && *at <= sequence::LOAD)?;
    let mut numbers = value.split(' ').skip(2).map(str::parse::<i32>);
    Some([numbers.next()?.ok()?, numbers.next()?.ok()?])
}

/// The model's town of a town's `shown` facts and its `music` (their view and click map decoded
/// by `kit`), the list's names `towns`.
fn town_of<'f>(
    kit: &mut Kit<'_>,
    (shown, music): &'f (TownShown, String),
    towns: &'f [String],
) -> Result<Town<'f>, String> {
    let (view, map) = kit.view(shown)?;
    Ok(Town {
        view,
        buildings: shown.buildings(),
        map,
        place: shown.place,
        facts: shown.hover(towns),
        growths: &shown.growths,
        pond: shown.pond,
        music,
    })
}

/// The facts of `ours` that are not `kept`'s, by name; since E24 M7 T8 (R4-2) the facts a kept
/// part holds alone: the creatures available and the Mystic Pond's draw where it has them (a part
/// kept before T2c2b has neither, its `recruits` empty), the panel without the status bar's text
/// (the kept moment's hover, no fact of the town's) and the list's top at the `opening` alone (a
/// switch's top is the screen's own, `sequence::Screen`'s, never the facts' given).
fn differing(ours: &TownShown, kept: &TownShown, opening: bool) -> Vec<&'static str> {
    let mut names = Vec::new();
    macro_rules! compare {
        ($($field:ident),*) => {
            $(if ours.$field != kept.$field {
                names.push(stringify!($field));
            })*
        };
    }
    compare!(faction, standing, every_built, place);
    if opening {
        compare!(top);
    }
    if !kept.recruits.is_empty() {
        compare!(pond, recruits);
    }
    compare!(cells, upper, lower, garrison_hero, visitor);
    fn compared(shown: &TownShown, opening: bool) -> panel::Facts<'_> {
        let facts = shown.panel.facts();
        let top = if opening { facts.list.top } else { 0 };
        panel::Facts {
            status: "",
            // The town's own place (E24 M7 T6e4: a kept part's list's is the screen's after a
            // Castle Gate's jump).
            list: panel::List {
                top,
                place: shown.place,
                ..facts.list
            },
            ..facts
        }
    }
    if compared(ours, opening) != compared(kept, opening) {
        names.push("panel");
    }
    compare!(growths, creatures, quick);
    names
}

/// The replay of `options`' sequence: its summary, its notes in it (with `--engine` play's facts
/// not the kept ones, the visit's boxes, the engine's refusals); since E24 M7 T8 (R4-2) its error
/// with the notes so far on a last line (`notes: `), so that a failed comparison tells them too.
fn replay(options: &Options) -> Result<String, String> {
    let mut notes = Vec::new();
    replay_noted(options, &mut notes).map_err(|e| {
        if notes.is_empty() {
            e
        } else {
            format!("{e}\n  notes: {}", notes.join("; "))
        }
    })
}

#[expect(
    clippy::too_many_lines,
    reason = "the replay's set-up, one step after another"
)]
fn replay_noted(options: &Options, notes: &mut Vec<String>) -> Result<String, String> {
    let set = options.map.join("town");
    let sequences: Sequences =
        toml::from_str(&read(&set.join("sequences.toml"))?).map_err(|e| e.to_string())?;
    let entry = sequences
        .sequence
        .iter()
        .find(|e| e.id == options.id)
        .ok_or_else(|| format!("no sequence `{}`", options.id))?;
    let mut inputs = entry
        .inputs
        .iter()
        .map(input)
        .collect::<Result<Vec<_>, _>>()?;
    // A still's replay (E24 M7 T5c2): its click alone, to its millisecond.
    let ms = match &options.still {
        Some(shot) => {
            inputs = vec![Timed {
                at: shot.at,
                input: Input::Click(shot.click),
            }];
            shot.at
        }
        None => entry.ms,
    };
    let timelines = set.join("timelines");
    let stills = stills(&timelines, &entry.id)?;
    let timeline = read(&timelines.join(format!("{}.txt", entry.id)))?;
    let situation_path = set
        .join("situations")
        .join(format!("{}.toml", entry.situation));
    let situation = Situation::parse(&read(&situation_path)?)
        .map_err(|e| format!("{}: {e}", situation_path.display()))?;
    let red: Vec<&TownSpec> = situation
        .towns
        .iter()
        .filter(|t| t.owner == Some(0))
        .collect();
    let town_spec = situation
        .towns
        .iter()
        .find(|t| t.at == entry.town)
        .ok_or_else(|| format!("no town at {:?}", entry.town))?;

    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let tables = files::load_tables(&options.map)?;
    let layout = files::load_layout(&options.map)?;
    let texts = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let mut kit = Kit::new(
        (load_table(&options.map)?, load_town_layout(&options.map)?),
        (&layout, &tables.map, &texts),
        &archives,
    )?;
    let rules = crate::creature::rules(&options.packs)?;
    // The town's creatures (a dwelling's popup and hover) by the battle's asset tables, the kept
    // town's quick view (E24 M7 T2c2b).
    let battle_tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let names = hero_names(&situation, &texts);
    // A hero not the situation's (a tavern's hire) by its type's name.
    let name_of = |hero: i32| {
        let ty = u8::try_from(hero).ok()?;
        let own = names.get(&ty).cloned();
        Some(own.unwrap_or_else(|| texts.text(&hero_key(ty), &Args::new())))
    };
    // Each kept town (E24 M7 T2c3: a switch's new town by its place in Red's list), as the screen
    // shows it (E24 M7 T3a: the facts play takes from the engine's view the same way).
    // The place in Red's list of each kept part's town: the list's own, but after a Castle Gate's
    // jump (another town under the same place of the list's, E24 M7 T6e4: the list keeps the town
    // left) the town's by the game's index, the situation's order there.
    let mut places: Vec<Option<usize>> = Vec::new();
    for (n, still) in stills.iter().enumerate() {
        let listed = usize::try_from(still.place).ok();
        let before = n
            .checked_sub(1)
            .and_then(|p| stills.get(p).zip(places.last()));
        places.push(match before {
            Some((last, _)) if last.place == still.place && last.town != still.town => still
                .town
                .and_then(|i| situation.towns.get(i))
                .and_then(|spec| red.iter().position(|t| t.at == spec.at)),
            Some((last, place)) if last.place == still.place => *place,
            _ => listed,
        });
    }
    let kept = stills
        .iter()
        .enumerate()
        .map(|(n, still)| {
            let spec = if n == 0 {
                town_spec
            } else {
                places[n]
                    .and_then(|place| red.get(place).copied())
                    .ok_or_else(|| format!("live part {}: its town is not Red's", n + 1))?
            };
            let creatures =
                TownCreatures::of(&rules, &battle_tables, still.faction).unwrap_or_default();
            let panel = still.panel(spec, &red, &tables.map)?;
            let quick = still.quick_view(&panel, quick::silo(&rules, still.faction));
            let shown = still.shown(
                panel,
                (still.growths(&rules), quick),
                creatures,
                [name_of(still.garrison_hero), name_of(still.visitor)],
            );
            Ok(TownShown {
                place: places[n],
                visitor_ally: still.visitor >= 0 && heroes::ally_on(&situation, spec.at),
                ..shown
            })
        })
        .collect::<Result<Vec<TownShown>, String>>()?;
    // With `--engine` (E24 M7 T3a2) play's facts in place of each kept town's, what differs told;
    // since E24 M7 T3b (design §7.22) given as play gives them: the opening's, then a switch's
    // town and each move's facts from the engine's view at the input.
    writes::create_dir_all(&options.out).map_err(|e| format!("{}: {e}", options.out.display()))?;
    let given = (&layout, &tables.map, &texts);
    let first = stills.first().ok_or("no live part kept")?;
    // The facts the harness wrote into the original's game, kept, for the engine's game a
    // window's ask begins (E24 M7 T6d3: the bars' heroes' armies, the experience of the heroes
    // whose screens show); with `--engine` where the situation puts a hero into a garrison alone
    // (E24 M7's leftovers, design-m7 §7.83), with the heroes' places.
    let experience = heroes::kept_experience(&timeline);
    let kept_facts = |setup: &mut GameSetup, keys: &[String]| {
        heroes::kept_setup(setup, keys, (first, &battle_tables, &experience));
    };
    let staged = heroes::staged(&situation);
    let engine_seed = entry.engine_seed.unwrap_or(crate::creature::SEED);
    let mut engine = if options.engine {
        let place = kept.first().and_then(|k| k.place).unwrap_or(0);
        let written = |setup: &mut GameSetup, keys: &[String]| {
            if !staged.is_empty() {
                kept_facts(setup, keys);
            }
            for town in &staged {
                town.place(setup);
            }
        };
        let begun = Engine::begin(
            options,
            (&situation_path, &written, &staged, engine_seed),
            place,
            given,
            &battle_tables,
        )?;
        Some(begun.holding(&situation))
    } else {
        None
    };
    // Play's town at `place` of `facts`, what differs from the kept town `n` told and both written
    // whole beside the frames, to compare by hand.
    let played =
        |facts: &town_play::Facts, place: Option<usize>, n: usize, notes: &mut Vec<String>| {
            let ours = place
                .and_then(|p| facts.towns.get(p))
                .ok_or("a kept town not in play's list")?
                .clone();
            if let Some(k) = kept.get(n) {
                let names = differing(&ours, k, n == 0);
                for (whose, facts) in [("play", &ours), ("kept", k)] {
                    let path = options
                        .out
                        .join(format!("facts-{whose}-{:?}-{n}.txt", k.place));
                    writes::write(&path, format!("{facts:#?}\n"))
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                }
                if !names.is_empty() {
                    notes.push(format!(
                        "facts {n} (place {:?}): play's {} not the kept",
                        k.place,
                        names.join(", ")
                    ));
                }
            }
            Ok::<_, String>(ours)
        };
    let opening = match &engine {
        Some(engine) => {
            let facts = engine.facts(given, &battle_tables)?;
            played(&facts, kept[0].place, 0, notes)?
        }
        None => kept[0].clone(),
    };
    // The treasury and the date the resource bars show (since E24 M7 T8, R4-3): with `--engine`
    // the view's as play's (`town_play::kingdom_bar`, its `Facts::of`'s bars), else the kept live
    // part's.
    let (treasury, date) = match &engine {
        Some(engine) => {
            let (amounts, date) = town_play::kingdom_bar(&engine.view(), &engine.begun.rules);
            (Some(amounts), date)
        }
        None => (first.resources(), first.date().ok_or("no date kept")?),
    };
    let resources =
        panels::resource_bar_of(&layout, 0, treasury.as_ref(), date, &texts, Bugs::Original);
    let mut bar_draws = layout
        .resource_bar
        .draws(&resources, &layout.player_palette);
    let towns: Vec<String> = red
        .iter()
        .map(|t| t.name.clone().unwrap_or_default())
        .collect();
    let music = kit.music(opening.faction).to_owned();
    // The facts the screen shows, one after another (E24 M7 T3b): the opening's, then with
    // `--engine` each given; else the kept towns after the first, given at the opening.
    let chain = town_play::Chain::new((opening, music));
    let (dialog, _) = panel::panel(&kit.town, &chain.item.0.panel.facts(), &texts);
    let musics: Vec<String> = kept
        .iter()
        .map(|k| kit.music(k.faction).to_owned())
        .collect();
    let pairs: Vec<(TownShown, String)> = if engine.is_some() {
        Vec::new()
    } else {
        kept.iter().cloned().zip(musics).skip(1).collect()
    };
    let mut after = Vec::new();
    for pair in &pairs {
        after.push(town_of(&mut kit, pair, &towns)?);
    }
    let town = town_of(&mut kit, &chain.item, &towns)?;
    // The hall's art (E24 M7 T4c2): the opened town's faction's, its record the engine's rules',
    // the pieces' sizes (a build's show's rectangle); the kingdom's resource bar over the hall
    // with the treasury shown (the kept, with `--engine` the view's); the boat spot the kept
    // part's (MCL-Q305).
    let faction = chain.item.0.faction;
    let hall_table = load_table(&options.map)?;
    let hall_layout = load_town_layout(&options.map)?;
    let record = Record::of(&rules, faction);
    kit.load(crate::hall::REQUIREMENTS_FONT)?;
    let font = kit.batch.font(crate::hall::REQUIREMENTS_FONT).cloned();
    let sizes = kit.sizes(faction)?;
    let hall_kit = match (
        hall_table.faction(faction).and_then(|f| f.hall.as_ref()),
        hall_layout.hall_icons.get(usize::from(faction)),
        record.as_ref(),
        font.as_ref(),
    ) {
        (Some(art), Some(icons), Some(record), Some(font)) => Some(HallKit {
            layout: &hall_layout.hall,
            art,
            icons,
            build: &hall_layout.build,
            font,
            record,
            kingdom: &hall_layout.kingdom_bar,
            sizes: &sizes,
        }),
        _ => None,
    };
    let kingdom_shown = panels::resource_bar_shown(
        &hall_layout.kingdom_bar,
        0,
        (treasury.as_ref(), date),
        &texts,
        Bugs::Original,
    );
    let mut kingdom = hall_layout
        .kingdom_bar
        .draws(&kingdom_shown, &hall_layout.player_palette);
    // The fort's and the guild's art (E24 M7 T5c2), the faction's hall icons.
    let icons = hall_layout
        .hall_icons
        .get(usize::from(faction))
        .cloned()
        .unwrap_or_default();
    let windows_kit = WindowKit {
        fort: &hall_layout.fort,
        guild: &hall_layout.guild,
        icons: &icons,
        kingdom: &hall_layout.kingdom_bar,
        smith: &hall_layout.smith,
        transformer: &hall_layout.transformer,
        creature_frame: hall_layout.creature_frame,
    };
    let water = water(&timelines, &entry.id)?;
    // The mouse at the opening (E24 M7 T6d3): the recorded cursor's at the load (the harness's
    // park), else the first kept part's (`dungeon-levels`' first is kept after its clicks).
    let pointer = parked(&timeline).unwrap_or(first.pointer);
    let mut screen = Screen::open(Opening {
        town,
        after,
        outlines: entry.outlines != Some(0),
        pointer,
        poll_ms: tables.map.poll_ms,
        bugs: Bugs::Original,
        panel: &dialog,
        bar: &layout.resource_bar,
        towns: towns.len(),
        music: entry.music,
        texts: &texts,
        hall: hall_kit,
        windows: Some(windows_kit),
    });
    screen.seed(entry.generator);
    // The treasury as the screen shows it (the kept one, then each purchase's charge: E24 M7
    // T5c2; with `--engine` the view's).
    let mut treasury_now = treasury;
    // The treasury shown after the engine's charge from `before` to `after` (E24 M7 T5c2: the kept
    // one less the charge; since T8, R4-3, with `--engine` the view's, play's own).
    let charged = |shown: Option<[i32; 7]>, (before, after): ([i32; 7], [i32; 7])| {
        let shown = shown.ok_or("no treasury kept")?;
        Ok::<_, String>(if options.engine {
            after
        } else {
            windows::paid(shown, (before, after))
        })
    };
    // The resource bar to draw again at the purchase's box's close (E24 M7 T6a3).
    let mut bar_after_box = false;
    let mut shown: Vec<&TownShown> = core::iter::once(&chain.item.0)
        .chain(pairs.iter().map(|(k, _)| k))
        .collect();
    // The visit's boxes and its level-ups (E24 M7 T6d3: each hero's by type and level, its
    // primary skill and offers the kept timeline's dialogs', in order); with `--engine` since E24
    // M7 T6d4 part b (design-m7 §7.55) the engine game's (its decisions', play's way).
    let mut steps = Vec::new();
    let mut ups = VecDeque::new();
    let mut engine_ups = VecDeque::new();
    match &engine {
        Some(engine) => {
            let visiting = &engine.visiting;
            notes.push(format!("play's boxes {:?}", visiting.boxes));
            if !visiting.levels.is_empty() {
                notes.push(format!("play's level-ups {}", visiting.levels.len()));
            }
            steps.clone_from(&visiting.steps);
            engine_ups.clone_from(&visiting.levels);
        }
        None => steps = visit_steps(&entry.visit, &mut ups, &texts)?,
    }
    screen.visit(steps);
    let mut kept_ups = levels::kept_levels(&timeline).into_iter();
    let mut level_up: Option<Shown> = None;
    // With `--engine` the level-up over the screen (its hero and whether its OK answers the
    // engine's decision).
    let mut engine_up: Option<Level> = None;

    let recorded_screens: BTreeSet<u32> = sequence::screens(&timeline)
        .into_iter()
        .filter(|(at, digest)| *at >= sequence::LOAD && digest != "-")
        .map(|(at, _)| at)
        .collect();
    let ours_dir = options.out.join("ours");
    writes::create_dir_all(&ours_dir).map_err(|e| format!("{}: {e}", ours_dir.display()))?;
    let mut written = 0;
    // The last screen composed, without the cursor: a switch's fade out shows it (E24 M7 T2c3).
    let mut last: Option<h3_render::screen::Screen> = None;
    // The quick view of the first kept town alone (no still keeps another's).
    let first_place = kept[0].place;
    let first_quick = kept[0].quick.clone();
    let quick = move |place: usize| (Some(place) == first_place).then(|| first_quick.clone());
    // The windows' memory (the creature dialog's hover: the original's profile), the window over
    // the screen and the one laid out for the click that asked it (E24 M7 T3b).
    let mut memory = Memory::new(Bugs::Original);
    let mut over: Option<town_play::Over> = None;
    let mut pending: Option<Option<town_play::Over>> = None;
    // The modal creature dialog's creature's steps and the deadline it last stepped at (E24 M7
    // T6d3).
    let mut creature: Option<(Steps, u32)> = None;
    // What a closed window left on the screen and the frames' deadline it stays to (E24 M7 T6d3).
    let mut remains: Option<(Vec<Draw>, u32)> = None;
    // What the Castle Gate's list left on the screen at its OK, until the screen took this many
    // facts (E24 M7 T6e4: the new town's load).
    let mut gate_left: Option<(Vec<Draw>, usize)> = None;
    // The portrait's hero screen over the screen (E24 M7 T6d3) and the one laid out for the click
    // that asked it.
    let hero_fixed = heroes::Fixed {
        layout: &layout,
        art: &tables.map,
        battle: &battle_tables,
        texts: &texts,
        archives: &archives,
    };
    let mut hero_screen: Option<heroes::Screen> = None;
    let mut pending_hero: Option<heroes::Screen> = None;
    // A hire over the screen (E24 M7 T5c2) and the one laid out for the click that asked it.
    let mut hire: Option<windows::Hire> = None;
    let mut pending_hire: Option<windows::Hire> = None;
    // The Magic University's dialog over the screen (E24 M7 T6e1) with the treasury at its
    // opening, and the one laid out for the click that asked it.
    let mut university: Option<(University<'_>, [i32; 7])> = None;
    let mut pending_university: Option<(University<'_>, [i32; 7])> = None;
    // The treasury the Shipyard's boat left, shown once the ship's show ended (E24 M7 T6e1).
    let mut bar_after_show: Option<[i32; 7]> = None;
    // The tavern dialog over the screen (E24 M7 T6e2), the one laid out for the click that asked
    // it, and the engine's manifest it is laid out with (kept once the engine began).
    let manifest = std::cell::OnceCell::new();
    let mut tavern: Option<Tavern<'_>> = None;
    let mut pending_tavern: Option<Tavern<'_>> = None;
    // The market's window over the screen (E24 M7 T6e3), and the one laid out for the click that
    // asked it.
    let mut market: Option<market::Shown<'_>> = None;
    let mut pending_market: Option<market::Shown<'_>> = None;
    // What came during a switch or a show (E24 M7 T9, design-m7 §7.89: the game's input queue),
    // taken at the millisecond it ends, up to the next one's.
    let mut queued: Vec<Timed> = Vec::new();
    for t in 1..=ms {
        let mut here: Vec<Timed> = inputs.iter().filter(|i| i.at == t).copied().collect();
        let mut late = false;
        if screen.holds() {
            // The mouse's cursor at once, its move's message in its order.
            queued.extend(&here);
            here.retain(|i| matches!(i.input, Input::Pointer(_)));
            if screen.frees_at() == Some(t) && !queued.is_empty() {
                screen.play(&here, t).map_err(|e| e.to_string())?;
                late = true;
                here.clear();
                if screen.covered() {
                    queued.clear();
                }
            }
        } else if !queued.is_empty() {
            queued.extend(here);
            here = Vec::new();
        }
        if !screen.holds() && !queued.is_empty() {
            let next = queued.iter().position(|i| {
                screen.switch_place(i.input).is_some() || screen.ask(i.input).is_some()
            });
            let taken = next.map_or(queued.len(), |k| k + 1);
            here.extend(queued.drain(..taken).map(|i| Timed { at: t, ..i }));
        }
        // A hire over the screen takes the millisecond's inputs, the screen the mouse's point and
        // its tick (its cards stepped as the deadline moves).
        if hire.is_some() {
            screen.play(&here, t).map_err(|e| e.to_string())?;
            if let Some(open) = hire.as_mut() {
                open.tick(screen.deadline());
            }
            for timed in &here {
                let Some(open) = hire.as_mut() else {
                    break;
                };
                let command = match open.drive(timed.input) {
                    windows::Done::Nothing => continue,
                    windows::Done::Changed => {
                        screen.window_changed(t);
                        continue;
                    }
                    windows::Done::Command(command) => command,
                };
                let engine = engine.as_mut().ok_or("a hire without the engine")?;
                let closing = windows::closes(&command);
                let before = engine.treasury();
                let (refused, closed) = engine.answered(open, command, (&battle_tables, &texts))?;
                if let Some(why) = &refused {
                    notes.push(format!("at {t} ms the engine refused the hire's: {why}"));
                }
                if !closed {
                    screen.window_changed(t);
                    continue;
                }
                let took = refused.is_none() && !closing;
                if took {
                    let paid = charged(treasury_now, (before, engine.treasury()))?;
                    treasury_now = Some(paid);
                    let shown_bar = panels::resource_bar_of(
                        &layout,
                        0,
                        Some(&paid),
                        date,
                        &texts,
                        Bugs::Original,
                    );
                    bar_draws = layout
                        .resource_bar
                        .draws(&shown_bar, &layout.player_palette);
                    let shown_kingdom = panels::resource_bar_shown(
                        &hall_layout.kingdom_bar,
                        0,
                        (Some(&paid), date),
                        &texts,
                        Bugs::Original,
                    );
                    kingdom = hall_layout
                        .kingdom_bar
                        .draws(&shown_kingdom, &hall_layout.player_palette);
                    if screen.window_open().is_some() {
                        let facts = if options.engine {
                            engine.played_fort(entry.town, &battle_tables, &mut kit)?
                        } else {
                            engine.fort((entry.town, faction), &battle_tables, &mut kit)?
                        };
                        screen.give_window(Given::Fort(facts));
                    }
                    if options.engine {
                        let after = engine.facts(given, &battle_tables)?;
                        let ours = played(&after, Some(engine.place), shown.len(), notes)?;
                        let music = kit.music(ours.faction).to_owned();
                        let link = chain.push((ours, music));
                        shown.push(&link.item.0);
                        screen.give(town_of(&mut kit, &link.item, &towns)?);
                    }
                }
                hire = None;
                screen.window_closed(t, took).map_err(|e| e.to_string())?;
            }
        } else if let Some(open) = tavern.as_mut() {
            // The tavern dialog (E24 M7 T6e2) takes the millisecond's inputs, the screen the
            // mouse's point; its clip on the replay's clock, its rumour and guild the engine's;
            // what shows topmost told to the screen; at its close its Recruit the engine's hire,
            // the facts after it given for the hire's dissolve.
            screen.play(&here, t).map_err(|e| e.to_string())?;
            let engine = engine.as_mut().ok_or("a tavern without the engine")?;
            let now = u64::from(t);
            let top = open.top();
            for timed in &here {
                for given in university_inputs(timed.input) {
                    open.input(engine, &given, now);
                }
            }
            open.tick(engine, now);
            // Its lines are play's report's; a refusal shows in the frames.
            let _ = open.report();
            let (changed, shown_top) = (open.changed(), open.top());
            if open.closed().is_some() {
                let hired = open.hired();
                tavern = None;
                let took = match hired {
                    Some(slot) => {
                        let before = engine.treasury();
                        let command = GameCommand::Town {
                            command: TownCommand::Hire {
                                town: engine.town_at(entry.town)?,
                                slot: u8::try_from(slot).unwrap_or(u8::MAX),
                            },
                        };
                        match engine.played(command)? {
                            Err(why) => {
                                notes.push(format!("at {t} ms the engine refused the hire: {why}"));
                                false
                            }
                            Ok(events) => {
                                // The price on the resource bar at once (`town_tavern_click`'s
                                // `town_screen_refresh` 0x5D8301 before the dissolve: recorded).
                                let paid = charged(treasury_now, (before, engine.treasury()))?;
                                treasury_now = Some(paid);
                                let shown_bar = panels::resource_bar_of(
                                    &layout,
                                    0,
                                    Some(&paid),
                                    date,
                                    &texts,
                                    Bugs::Original,
                                );
                                bar_draws = layout
                                    .resource_bar
                                    .draws(&shown_bar, &layout.player_palette);
                                let after = engine.facts(given, &battle_tables)?;
                                let mut ours =
                                    played(&after, Some(engine.place), shown.len(), notes)?;
                                let before = shown.last().ok_or("no facts shown")?;
                                ours.keep_panel(before);
                                let music = kit.music(ours.faction).to_owned();
                                let link = chain.push((ours, music));
                                shown.push(&link.item.0);
                                screen.give(town_of(&mut kit, &link.item, &towns)?);
                                // The hired hero's visit (`town_tavern_click` 0x5D846C), its events'
                                // boxes as play's (`Hosted::hire_hero`; E24 M7 T9, `tavern-hire-visit`).
                                let (view, id) = (engine.view(), engine.town_at(entry.town)?);
                                let hired = town_play::Bars::of(&view, &after, engine.place)
                                    .and_then(|bars| bars.heroes[1]);
                                let place = VisitedTown::of(&view, id, &[0]);
                                let visited = ([None, hired], place, &[None, None]);
                                let rules = &engine.begun.rules;
                                let visiting = town_play::levels::visiting(
                                    &events,
                                    visited,
                                    (Some(&view), rules),
                                    &texts,
                                );
                                engine_ups.extend(visiting.levels);
                                screen.build_visit(visiting.steps);
                                true
                            }
                        }
                    }
                    None => false,
                };
                screen.window_closed(t, took).map_err(|e| e.to_string())?;
            } else if shown_top != top {
                screen.window_top(t, shown_top);
            } else if changed {
                screen.window_changed(t);
            }
        } else if let Some(open) = market.as_mut() {
            // The market's window (E24 M7 T6e3) takes the millisecond's inputs, the screen the
            // mouse's point; its answers the engine game's; at its close the resource bar from the
            // engine's treasury and, after a sale of the visitor's army, the facts after it (the
            // next kept part's, with `--engine` play's).
            screen.play(&here, t).map_err(|e| e.to_string())?;
            let engine = engine.as_mut().ok_or("a market without the engine")?;
            if let market::Did::Closed { sent, army } =
                open.step(engine, (&here, t), &mut screen, notes)
            {
                let before = open.before;
                market = None;
                if sent {
                    let paid = charged(treasury_now, (before, engine.treasury()))?;
                    treasury_now = Some(paid);
                    let shown_bar = panels::resource_bar_of(
                        &layout,
                        0,
                        Some(&paid),
                        date,
                        &texts,
                        Bugs::Original,
                    );
                    bar_draws = layout
                        .resource_bar
                        .draws(&shown_bar, &layout.player_palette);
                }
                let took = if options.engine { sent } else { army };
                if took && options.engine {
                    let after = engine.facts(given, &battle_tables)?;
                    let mut ours = played(&after, Some(engine.place), shown.len(), notes)?;
                    ours.keep_panel(shown.last().ok_or("no facts shown")?);
                    let music = kit.music(ours.faction).to_owned();
                    let link = chain.push((ours, music));
                    shown.push(&link.item.0);
                    screen.give(town_of(&mut kit, &link.item, &towns)?);
                }
                screen.window_closed(t, took).map_err(|e| e.to_string())?;
            }
        } else if let Some((open, before)) = university.as_mut() {
            // The Magic University's dialog (E24 M7 T6e1) takes the millisecond's inputs, the
            // screen the mouse's point; its answers the engine game's; what shows topmost told
            // to the screen; at its close the resource bar from the engine's treasury.
            screen.play(&here, t).map_err(|e| e.to_string())?;
            let engine = engine.as_mut().ok_or("a University without the engine")?;
            let mut closed = false;
            for timed in &here {
                let top = open.top();
                for given in university_inputs(timed.input) {
                    open.input(engine, &given, u64::from(t));
                }
                // Its lines are play's report's; a refusal shows in the frames.
                let _ = open.report();
                let (changed, shown) = (open.changed(), open.top());
                closed = open.closed().is_some();
                if closed {
                    break;
                }
                if shown != top {
                    screen.window_top(t, shown);
                } else if changed {
                    screen.window_changed(t);
                }
            }
            if closed {
                if open.bought() {
                    let paid = charged(treasury_now, (*before, engine.treasury()))?;
                    treasury_now = Some(paid);
                    let shown_bar = panels::resource_bar_of(
                        &layout,
                        0,
                        Some(&paid),
                        date,
                        &texts,
                        Bugs::Original,
                    );
                    bar_draws = layout
                        .resource_bar
                        .draws(&shown_bar, &layout.player_palette);
                }
                university = None;
                screen.window_closed(t, false).map_err(|e| e.to_string())?;
            }
        } else if let Some(shown_hero) = hero_screen.as_mut() {
            // The hero screen over the screen (E24 M7 T6d3) takes the millisecond's inputs, the
            // screen the mouse's point; at its close the facts after the moves made in it.
            screen.play(&here, t).map_err(|e| e.to_string())?;
            let mut closed = false;
            for timed in &here {
                let engine = engine.as_mut().ok_or("a hero screen without the engine")?;
                let top = shown_hero.top();
                closed = shown_hero.step(engine, hero_fixed, timed.input)?;
                if closed {
                    screen.window_changed(t);
                    break;
                }
                // What a press holds over it (E24 M7 T9, `ally-garrison`'s stack).
                if shown_hero.top() == top {
                    screen.window_changed(t);
                } else {
                    screen.window_top(t, shown_hero.top());
                }
            }
            if closed {
                let took = shown_hero.moved();
                hero_screen = None;
                if took && let Some(engine) = engine.as_ref().filter(|_| options.engine) {
                    let after = engine.facts(given, &battle_tables)?;
                    let ours = played(&after, Some(engine.place), shown.len(), notes)?;
                    let music = kit.music(ours.faction).to_owned();
                    let link = chain.push((ours, music));
                    shown.push(&link.item.0);
                    screen.give(town_of(&mut kit, &link.item, &towns)?);
                }
                screen.window_closed(t, took).map_err(|e| e.to_string())?;
            }
        } else if let Some(open) = level_up.as_mut() {
            // A level-up's dialog over the screen (E24 M7 T6d3) takes the millisecond's inputs,
            // the screen the mouse's point; at its OK the visit's next step. With `--engine` (E24
            // M7 T6d4 part b) its OK answers the engine game's decision with the offer chosen,
            // and the hero's next level the answer tells shows at once, the window kept.
            screen.play(&here, t).map_err(|e| e.to_string())?;
            for timed in &here {
                let described = open.describes();
                match open.step(timed.input) {
                    Done::Nothing => {}
                    Done::Changed if described => screen.window_top(t, "level_up"),
                    Done::Changed => screen.window_changed(t),
                    Done::Described(offer) => {
                        open.describe(&kit, offer, (0, Bugs::Original))?;
                        screen.window_top(t, "message");
                    }
                    Done::Closed => {
                        let offer = open.offer();
                        level_up = None;
                        if let (Some(up), Some(engine)) = (engine_up.take(), engine.as_mut())
                            && up.asks
                        {
                            let next = engine.answer_level(offer, up.hero)?;
                            for level in next.into_iter().rev() {
                                engine_ups.push_front(level);
                            }
                            if engine_ups.front().is_some_and(|l| l.hero == up.hero) {
                                let view = engine.view();
                                let next = engine_ups.pop_front().ok_or("no next level-up")?;
                                let names = (&view, &engine.map.hero_names);
                                level_up = Some(Shown::lay(&mut kit, names, &next, 0)?);
                                engine_up = Some(next);
                                screen.window_changed(t);
                                break;
                            }
                        }
                        screen.window_closed(t, false).map_err(|e| e.to_string())?;
                        break;
                    }
                }
            }
        } else if over.is_some() {
            // A window over the screen takes the millisecond's inputs, the screen the mouse's point.
            // The screen keeps the mouse's point of each (its poll's cursor).
            screen.play(&here, t).map_err(|e| e.to_string())?;
            for timed in &here {
                let Some(window) = over.as_mut() else {
                    break;
                };
                let took = match town_play::drive(
                    window,
                    &mut screen,
                    (&mut memory, &kit),
                    (0, Bugs::Original),
                    (t, timed.input),
                )? {
                    town_play::Driven::Shows => continue,
                    town_play::Driven::Closed => false,
                    // The Castle Gate's OK (E24 M7 T6e4): the engine's jump, the arrival's
                    // boxes its events', the facts after it play's (`--engine`), else the kept
                    // live part's.
                    town_play::Driven::Command(
                        command @ GameCommand::Town {
                            command: TownCommand::CastleGate { target, .. },
                        },
                    ) => {
                        let engine = engine.as_mut().ok_or("a window without the engine")?;
                        match engine.jump(command, target, given, &battle_tables)? {
                            Ok(visiting) => {
                                if let town_play::Over::Gate(gate) = &*window {
                                    let left = gate.left(&layout.player_palette);
                                    gate_left = Some((left, screen.taken() + 1));
                                }
                                if options.engine {
                                    let after = engine.facts(given, &battle_tables)?;
                                    let ours =
                                        played(&after, Some(engine.place), shown.len(), notes)?;
                                    let music = kit.music(ours.faction).to_owned();
                                    let link = chain.push((ours, music));
                                    shown.push(&link.item.0);
                                    screen.give(town_of(&mut kit, &link.item, &towns)?);
                                }
                                notes.push(format!("the arrival's boxes {:?}", visiting.boxes));
                                engine_ups.extend(visiting.levels);
                                screen.visit(visiting.steps);
                                true
                            }
                            Err(why) => {
                                notes.push(format!("at {t} ms the engine refused it: {why}"));
                                false
                            }
                        }
                    }
                    town_play::Driven::Command(command) => {
                        let engine = engine.as_mut().ok_or("a window without the engine")?;
                        let before = engine.treasury();
                        let upgrade = matches!(
                            command,
                            GameCommand::Town {
                                command: TownCommand::Upgrade { .. }
                            }
                        );
                        let boat = matches!(
                            command,
                            GameCommand::Town {
                                command: TownCommand::BuildBoat { .. }
                            }
                        );
                        let refused = engine.apply(command)?;
                        // The Shipyard's Build (E24 M7 T6e1): the ship's show over the facts
                        // after it (play's, the panel as the load drew it; without `--engine`
                        // the bars as before, a build's), its price on the resource bar at
                        // the show's end; refused, closed as by Cancel.
                        if boat {
                            if let Some(why) = refused {
                                notes.push(format!("at {t} ms the engine refused the boat: {why}"));
                                false
                            } else {
                                let paid = charged(treasury_now, (before, engine.treasury()))?;
                                treasury_now = Some(paid);
                                bar_after_show = Some(paid);
                                let after = engine.facts(given, &battle_tables)?;
                                let mut ours =
                                    played(&after, Some(engine.place), shown.len(), notes)?;
                                let before = shown.last().ok_or("no facts shown")?;
                                ours.keep_panel(before);
                                if !options.engine {
                                    ours.keep_bars(before);
                                }
                                let music = kit.music(ours.faction).to_owned();
                                let link = chain.push((ours, music));
                                shown.push(&link.item.0);
                                screen.give(town_of(&mut kit, &link.item, &towns)?);
                                true
                            }
                        } else {
                            // The Upgrade's price paid on the treasury shown, the resource bar
                            // drawn again (E24 M7 T6d3: `resource_bar_redraw` before the click's
                            // end, 0x5F4DFB's caller).
                            if upgrade {
                                if let Some(why) = &refused {
                                    notes.push(format!(
                                        "at {t} ms the engine refused the upgrade: {why}"
                                    ));
                                }
                                let paid = charged(treasury_now, (before, engine.treasury()))?;
                                treasury_now = Some(paid);
                                let shown_bar = panels::resource_bar_of(
                                    &layout,
                                    0,
                                    Some(&paid),
                                    date,
                                    &texts,
                                    Bugs::Original,
                                );
                                bar_draws = layout
                                    .resource_bar
                                    .draws(&shown_bar, &layout.player_palette);
                            }
                            if options.engine {
                                if let Some(why) = refused {
                                    notes.push(format!(
                                        "at {t} ms the engine refused the window's: {why}"
                                    ));
                                }
                                let after = engine.facts(given, &battle_tables)?;
                                let ours = played(&after, Some(engine.place), shown.len(), notes)?;
                                let music = kit.music(ours.faction).to_owned();
                                let link = chain.push((ours, music));
                                shown.push(&link.item.0);
                                screen.give(town_of(&mut kit, &link.item, &towns)?);
                            }
                            true
                        }
                    }
                };
                // A disabled Upgrade left on the screen at the close (E24 M7 T6d3) until the
                // town's next frame step, none where the close runs one.
                let left = over
                    .take()
                    .map(|w| town_play::remnant(&w, &layout.player_palette))
                    .unwrap_or_default();
                let deadline = screen.deadline();
                screen.window_closed(t, took).map_err(|e| e.to_string())?;
                remains =
                    (!left.is_empty() && screen.deadline() == deadline).then_some((left, deadline));
            }
            // The Shipyard's boat stepped as the deadline moves (E24 M7 T6e1).
            if let Some(window) = over.as_mut()
                && window.tick(screen.deadline())
            {
                screen.window_changed(t);
            }
            // The dialog's creature stepped at its tick (E24 M7 T6d3).
            if let (Some(window), Some((steps, seen))) = (over.as_mut(), creature.as_mut())
                && screen.deadline() != *seen
            {
                *seen = screen.deadline();
                town_play::step_creature(window, steps);
            }
        } else {
            // What each input of the millisecond asks first (design §7.22), as play's host
            // answers it: a switch's town and a move's facts the engine's (`--engine`), a
            // refusal's box the engine's or the recording's, a window laid out from the engine's
            // view. The box over the screen's buttons laid out first (E24 M7 T9).
            if !here.is_empty() && screen.box_asked() {
                let facts = shown.get(screen.taken()).ok_or("no facts shown")?;
                let (buttons, picture) = kit.popup_buttons(&screen, facts)?;
                screen.give_box(buttons);
                picture
                    .into_iter()
                    .for_each(|frame| screen.give_help(frame));
            }
            for timed in &here {
                if let Some(engine) = engine.as_mut()
                    && let Some(place) = screen.switch_place(timed.input)
                {
                    // Play's `Switch` first (E24 M7's T90 read-in), a refusal told.
                    if let Some(why) = engine.switch(place, given, &battle_tables)? {
                        notes.push(format!("the switch to place {place} refused: {why}"));
                    }
                    engine.place = place;
                    let facts = engine.facts(given, &battle_tables)?;
                    let ours = played(&facts, Some(place), shown.len(), notes)?;
                    let music = kit.music(ours.faction).to_owned();
                    let link = chain.push((ours, music));
                    shown.push(&link.item.0);
                    screen.give(town_of(&mut kit, &link.item, &towns)?);
                }
                let Some(ask) = screen.ask(timed.input) else {
                    continue;
                };
                if engine.is_none() {
                    let place = kept.first().and_then(|k| k.place).unwrap_or(0);
                    let begun = Engine::begin(
                        options,
                        (&situation_path, &kept_facts, &[], crate::creature::SEED),
                        place,
                        given,
                        &battle_tables,
                    )?;
                    engine = Some(begun.holding(&situation));
                }
                let Some(engine) = engine.as_mut() else {
                    continue;
                };
                // The hall (E24 M7 T4c2): its facts the engine's; a build the engine's command,
                // the treasury paid on the resource bar at once and the facts after it play's
                // (no live part is kept after a build), the panel's picture as the load drew it.
                // The fort's window, the guild, a hire (E24 M7 T5c2): their facts the engine's, the
                // guild's spells the kept still's, the book's offer by the kept gold; the book's
                // purchase the engine's. Since E24 M7 T8 (R4-3) with `--engine` the fort's, the
                // guild's (its book's offer) and the Blacksmith's facts play's own on the engine's
                // view, as the Transformer's.
                match ask {
                    Ask::Fort => {
                        let facts = if options.engine {
                            engine.played_fort(entry.town, &battle_tables, &mut kit)?
                        } else {
                            engine.fort((entry.town, faction), &battle_tables, &mut kit)?
                        };
                        screen.give_window(Given::Fort(facts));
                        continue;
                    }
                    Ask::Guild => {
                        let (counts, spells) =
                            windows::kept_spells(&set, (&entry.situation, entry.seed))?;
                        let (facts, book) = if options.engine {
                            let heroes = engine.heroes(entry.town, given, &battle_tables)?;
                            engine.played_guild(entry.town, (&counts, spells), heroes)?
                        } else {
                            let gold = treasury_now.as_ref().map_or(0, windows::gold);
                            engine.guild((entry.town, faction), (&counts, spells), gold)?
                        };
                        screen.give_window(Given::Guild(facts, book));
                        continue;
                    }
                    Ask::Hire(building) => {
                        let opened = engine.hire(
                            (entry.town, building),
                            (&layout, &mut kit, &battle_tables, &texts),
                            screen.generator(),
                        )?;
                        pending_hire = Some(opened);
                        continue;
                    }
                    // The Blacksmith (E24 M7 T6a3): its facts the engine's; Buy the engine's
                    // purchase, the town's resource bar drawn again at the purchase's box's close.
                    Ask::Smith(building) => {
                        let facts = if options.engine {
                            let [_, visitor] = engine.heroes(entry.town, given, &battle_tables)?;
                            let sold = (entry.town, building);
                            engine.played_smith(sold, visitor, (&battle_tables, &mut kit))?
                        } else {
                            engine.smith(entry.town, building, (&battle_tables, &mut kit))?
                        };
                        screen.give_window(Given::Smith(facts));
                        continue;
                    }
                    // The Castle Gate's town list (E24 M7 T6e4): play's on Red's view.
                    Ask::Gate => {
                        pending = Some(Some(engine.gate(given, &battle_tables)?));
                        continue;
                    }
                    Ask::Transformer(_) => {
                        let facts = engine.transformer(&battle_tables)?;
                        screen.give_window(Given::Transformer(facts));
                        continue;
                    }
                    // The Shipyard's boat dialog (E24 M7 T6e1): M6's with the town's faction, Build
                    // by the treasury as the screen shows it.
                    Ask::Shipyard => {
                        let treasury = treasury_now.ok_or("no treasury kept")?;
                        let town = engine.town_at(entry.town)?;
                        let price = h3_map_view::shipyard::town_price(&engine.begun.rules);
                        let laid = (&treasury, price, false);
                        pending = Some(Some(town_play::shipyard(
                            &mut kit,
                            (faction, town),
                            laid,
                            0,
                        )?));
                        continue;
                    }
                    // The Transformer's work at its Cancel (E24 M7 T6a4): play's engine commands
                    // ([`town_play::Bars::transform`]); the facts after them play's (`--engine`),
                    // else the kept live part's.
                    Ask::Transform { bar, steps } => {
                        let view = engine.view();
                        let facts = engine.facts(given, &battle_tables)?;
                        let bars = town_play::Bars::of(&view, &facts, engine.place)
                            .ok_or("the opened town not in Red's list")?;
                        let commands = (bars.transform(bar, &steps))
                            .ok_or("no army given to the Transformer")?;
                        for command in commands {
                            if let Some(why) = engine.apply(command)? {
                                notes.push(format!(
                                    "at {t} ms the engine refused the Transformer's work: {why}"
                                ));
                                break;
                            }
                        }
                        if options.engine {
                            let after = engine.facts(given, &battle_tables)?;
                            let ours = played(&after, Some(engine.place), shown.len(), notes)?;
                            let music = kit.music(ours.faction).to_owned();
                            let link = chain.push((ours, music));
                            shown.push(&link.item.0);
                            screen.give(town_of(&mut kit, &link.item, &towns)?);
                        }
                        continue;
                    }
                    Ask::BuyMachine(building) => {
                        let before = engine.treasury();
                        if let Some(why) = engine.buy_machine(entry.town, building)? {
                            notes.push(format!("at {t} ms the engine refused the machine: {why}"));
                        }
                        let paid = charged(treasury_now, (before, engine.treasury()))?;
                        treasury_now = Some(paid);
                        bar_after_box = true;
                        continue;
                    }
                    Ask::BuyBook => {
                        let before = engine.treasury();
                        if let Some(why) = engine.buy_book(entry.town)? {
                            notes.push(format!("at {t} ms the engine refused the book: {why}"));
                        }
                        let paid = charged(treasury_now, (before, engine.treasury()))?;
                        treasury_now = Some(paid);
                        let shown_kingdom = panels::resource_bar_shown(
                            &hall_layout.kingdom_bar,
                            0,
                            (Some(&paid), date),
                            &texts,
                            Bugs::Original,
                        );
                        kingdom = hall_layout
                            .kingdom_bar
                            .draws(&shown_kingdom, &hall_layout.player_palette);
                        let shown_bar = panels::resource_bar_of(
                            &layout,
                            0,
                            Some(&paid),
                            date,
                            &texts,
                            Bugs::Original,
                        );
                        bar_draws = layout
                            .resource_bar
                            .draws(&shown_bar, &layout.player_palette);
                        continue;
                    }
                    _ => {}
                }
                // The hall's marks and Build's charge on the treasury as the screen shows it, each
                // purchase's charge in (E24 M7 T8, R4-5).
                // With `--engine` (E24 M7 T8, R4-3) the hall's facts play's own (`played::hall`, the
                // engine's offer paid by the view's treasury).
                if let Ask::Hall = ask
                    && options.engine
                {
                    screen.give_hall(engine.played_hall(entry.town)?);
                    continue;
                }
                if let Ask::Hall = ask {
                    let record = record.as_ref().ok_or("no record of the town's faction")?;
                    let treasury = treasury_now.ok_or("no treasury kept")?;
                    let town = (entry.town, faction);
                    screen.give_hall(engine.hall(town, &treasury, water, record)?);
                    continue;
                }
                if let Ask::Build(building) = ask {
                    let command = engine.build(entry.town, building)?;
                    let before = engine.treasury();
                    let events = match engine.played(command)? {
                        Ok(events) => events,
                        Err(why) => {
                            notes.push(format!("at {t} ms the engine refused the build: {why}"));
                            continue;
                        }
                    };
                    let paid = charged(treasury_now, (before, engine.treasury()))?;
                    treasury_now = Some(paid);
                    let paid_shown = panels::resource_bar_of(
                        &layout,
                        0,
                        Some(&paid),
                        date,
                        &texts,
                        Bugs::Original,
                    );
                    bar_draws = layout
                        .resource_bar
                        .draws(&paid_shown, &layout.player_palette);
                    let after = engine.facts(given, &battle_tables)?;
                    let id = engine.town_at(entry.town)?;
                    let place = after.list.iter().position(|l| l.town == id);
                    let mut ours = played(&after, place, shown.len(), notes)?;
                    let before = shown.last().ok_or("no facts shown")?;
                    ours.keep_panel(before);
                    // The bars as before (E24 M7 T7c1): the engine's game holds no garrison hero
                    // (the harness's write); with `--engine` play's.
                    if !options.engine {
                        ours.keep_bars(before);
                    }
                    let music = kit.music(ours.faction).to_owned();
                    let link = chain.push((ours, music));
                    shown.push(&link.item.0);
                    screen.give(town_of(&mut kit, &link.item, &towns)?);
                    // The build's visit (E24 M7 T7c1, design-m7 §7.59): the recording's boxes and
                    // level-ups (its offers the kept dialogs'), as the opening's. With `--engine`
                    // play's (E24 M7's leftovers, §7.83; `Hosted::build`): the build's events'
                    // for the town's heroes in the view after it.
                    if !options.engine {
                        screen.build_visit(visit_steps(&entry.build_visit, &mut ups, &texts)?);
                        continue;
                    }
                    let view = engine.view();
                    let heroes = town_play::Bars::of(&view, &after, engine.place)
                        .map_or([None, None], |bars| bars.heroes);
                    let rules = &engine.begun.rules;
                    let visited = (heroes, VisitedTown::of(&view, id, &[0]), &[None, None]);
                    let visiting =
                        town_play::levels::visiting(&events, visited, (Some(&view), rules), &texts);
                    notes.push(format!("play's build's boxes {:?}", visiting.boxes));
                    if !visiting.levels.is_empty() {
                        let levels = visiting.levels.len();
                        notes.push(format!("play's build's level-ups {levels}"));
                    }
                    engine_ups.extend(visiting.levels);
                    screen.build_visit(visiting.steps);
                    continue;
                }
                let view = engine.told();
                let facts = engine.facts(given, &battle_tables)?;
                let mut bars = town_play::Bars::of(&view, &facts, engine.place)
                    .ok_or("the opened town not in Red's list")?;
                // The bars' heroes the kept part's (E24 M7 T6d3): a situation's garrison hero is
                // the harness's write, on the map in the engine's game; with `--engine` play's.
                if !options.engine {
                    let still = stills.get(screen.taken()).ok_or("no kept part shown")?;
                    bars.heroes = heroes::bar_heroes(&view, still);
                }
                // The tavern dialog (E24 M7 T6e2): M6's at the town's place with its visitor's
                // refusal, its rumour and Thieves' Guild the engine's queries, opened with the
                // click's point hovered.
                if let Ask::Tavern = ask {
                    let manifest = manifest.get_or_init(|| engine.begun.manifest.clone());
                    let fixed = tavern_play::Fixed {
                        layout: &layout,
                        town: &hall_layout,
                        archives: &archives,
                        tables: &battle_tables,
                        art: &tables.map,
                        catalogue: &texts,
                        manifest,
                        videos: crate::tavern::archives_of(&options.install),
                        sod: true,
                        player: 0,
                        bugs: Bugs::Original,
                        place: Place::Town {
                            visitor: bars.heroes[1].is_some(),
                            waiting: false,
                            ally: false,
                        },
                    };
                    let mut opened = Tavern::new(fixed);
                    if let Input::Click(point) | Input::Press(point) | Input::Release(point) =
                        timed.input
                    {
                        for given in university_inputs(Input::Pointer(point)) {
                            opened.input(engine, &given, u64::from(t));
                        }
                    }
                    opened.ask(engine, u64::from(t))?;
                    pending_tavern = Some(opened);
                    continue;
                }
                // The market's window (E24 M7 T6e3): the engine's `Market` of the town, play's
                // window of its decision on the screen the building opens.
                if let Ask::Market(first) = ask {
                    let manifest = manifest.get_or_init(|| engine.begun.manifest.clone());
                    let fixed = crate::market_play::Fixed {
                        layout: &layout,
                        archives: &archives,
                        tables: &battle_tables,
                        art: &tables.map,
                        manifest,
                        catalogue: &texts,
                        player: 0,
                        bugs: Bugs::Original,
                    };
                    let town = (bars.town, faction, bars.heroes[1]);
                    let mut opened = market::Shown::open(engine, town, first, fixed)?;
                    if let Input::Click(point) | Input::Press(point) = timed.input {
                        opened.pointed(point);
                    }
                    pending_market = Some(opened);
                    continue;
                }
                // The Magic University (E24 M7 T6e1): the engine's `University` for the bar's
                // hero, M6's dialog of its decision.
                if let Ask::University(bar) = ask {
                    let hero = heroes::of_bar(bars.heroes, bar).ok_or("no student")?;
                    let command = GameCommand::Town {
                        command: TownCommand::University {
                            town: bars.town,
                            hero,
                        },
                    };
                    if let Some(why) = engine.apply(command)? {
                        notes.push(format!(
                            "at {t} ms the engine refused the University: {why}"
                        ));
                        continue;
                    }
                    let fixed = university_play::Fixed {
                        layout: &layout,
                        archives: &archives,
                        catalogue: &texts,
                        player: 0,
                        bugs: Bugs::Original,
                    };
                    let before = engine.treasury();
                    pending_university = Some((University::open(&*engine, fixed)?, before));
                    continue;
                }
                // The portrait's hero screen (E24 M7 T6d3), laid out from the engine's view.
                if let Ask::Hero(bar) = ask {
                    let hero = heroes::of_bar(bars.heroes, bar);
                    pending_hero = Some(heroes::Screen::open(engine, hero_fixed, hero, &mut kit)?);
                    continue;
                }
                let sources = h3_map_view::creature::Sources {
                    manifest: &engine.begun.manifest,
                    rules: &engine.begun.rules,
                    tables: &battle_tables,
                    catalogue: &texts,
                };
                // A bar's hero's held quick view (E24 M7 T6d3).
                if let Ask::Quick(bar) = ask {
                    let art = &tables.map.status;
                    let laid = (&layout.hero_quick_view, art, art.portraits.as_slice());
                    let quick = bars.quick(bar, &view, &sources, laid);
                    pending = Some(quick.map(town_play::Over::Quick));
                    continue;
                }
                if matches!(
                    ask,
                    Ask::View { .. } | Ask::Split { .. } | Ask::CreatureType { .. } | Ask::Held(_)
                ) {
                    let offers = engine.upgrades(bars.town, treasury_now.as_ref());
                    let child = bars.child(
                        &ask,
                        &view,
                        (&sources, 0, Bugs::Original, &offers),
                        &mut kit,
                        &mut memory,
                    )?;
                    pending = Some(child.map(|c| town_play::Over::Child(Box::new(c))));
                    continue;
                }
                let Some(command) = bars.command(&ask) else {
                    continue;
                };
                let refused = engine.apply(command)?;
                if !options.engine {
                    if let Some(entry) = entry.refused.iter().find(|r| r.at == t) {
                        screen.refuse(refused_text(entry, &texts)?);
                    }
                    continue;
                }
                // Play's: the engine's refusal's box, else its facts after the move.
                if let Some(why) = &refused {
                    if let Some(text) = town_play::refusal(why, &view, &texts) {
                        screen.refuse(text);
                        continue;
                    }
                    notes.push(format!("at {t} ms the engine refused {ask:?}: {why}"));
                }
                let after = engine.facts(given, &battle_tables)?;
                let ours = played(&after, Some(engine.place), shown.len(), notes)?;
                let music = kit.music(ours.faction).to_owned();
                let link = chain.push((ours, music));
                shown.push(&link.item.0);
                screen.give(town_of(&mut kit, &link.item, &towns)?);
            }
            if late {
                for timed in &here {
                    screen.late(timed.input).map_err(|e| e.to_string())?;
                }
            }
            screen.play(&here, t).map_err(|e| e.to_string())?;
            // The resource bar after the Shipyard's boat, at the ship's show's end (E24 M7 T6e1:
            // its price taken then, 0x5D37C9 to 0x5D3813).
            if !screen.shows()
                && let Some(paid) = bar_after_show.take()
            {
                let shown_bar =
                    panels::resource_bar_of(&layout, 0, Some(&paid), date, &texts, Bugs::Original);
                bar_draws = layout
                    .resource_bar
                    .draws(&shown_bar, &layout.player_palette);
            }
            // The resource bar after the Blacksmith's purchase, at its box's close (0x5D394F).
            if bar_after_box && screen.popup.is_none() && screen.window_open().is_none() {
                bar_after_box = false;
                let shown_bar = panels::resource_bar_of(
                    &layout,
                    0,
                    treasury_now.as_ref(),
                    date,
                    &texts,
                    Bugs::Original,
                );
                bar_draws = layout
                    .resource_bar
                    .draws(&shown_bar, &layout.player_palette);
            }
            // The window the click opened, as its ask laid it out (none: closed at once).
            if screen.window() == Some(Window::Hire) && hire.is_none() {
                match pending_hire.take() {
                    Some(mut opened) => {
                        opened.start(screen.deadline());
                        hire = Some(opened);
                    }
                    None => screen.window_closed(t, false).map_err(|e| e.to_string())?,
                }
            } else if screen.window() == Some(Window::LevelUp)
                && level_up.is_none()
                && options.engine
            {
                // With `--engine` (E24 M7 T6d4 part b) the engine game's next level-up, its facts
                // the engine's (its decision's, else a level it gave at once).
                let engine = engine.as_ref().ok_or("a level-up without the engine")?;
                let next = engine_ups
                    .pop_front()
                    .ok_or("a level-up without its entry")?;
                let view = engine.view();
                let names = (&view, &engine.map.hero_names);
                level_up = Some(Shown::lay(&mut kit, names, &next, 0)?);
                engine_up = Some(next);
            } else if screen.window() == Some(Window::LevelUp) && level_up.is_none() {
                // The visit's next level-up (E24 M7 T6d3): its hero's, the kept dialog's draws.
                let (hero, level) = ups.pop_front().ok_or("a level-up without its entry")?;
                let (primary, offers) =
                    kept_ups.next().ok_or("a level-up the timeline keeps not")?;
                let up = h3_map_view::levels::LevelUp {
                    hero,
                    level,
                    primary,
                    offers,
                };
                let name = name_of(i32::from(hero)).ok_or("a level-up's hero without its name")?;
                let class = levels::class_of(hero).ok_or("a level-up's hero without its class")?;
                let portrait = (tables.map.status.portraits.get(usize::from(hero)))
                    .ok_or("a level-up's hero past the portraits")?;
                let given = (&layout, &texts);
                let laid = (name.as_str(), class, portrait.as_str());
                level_up = Some(Shown::open(&mut kit, given, &up, laid, 0)?);
            } else if screen.window() == Some(Window::Tavern) && tavern.is_none() {
                match pending_tavern.take() {
                    Some(opened) => tavern = Some(opened),
                    None => screen.window_closed(t, false).map_err(|e| e.to_string())?,
                }
            } else if screen.window() == Some(Window::Market) && market.is_none() {
                match pending_market.take() {
                    Some(opened) => market = Some(opened),
                    None => screen.window_closed(t, false).map_err(|e| e.to_string())?,
                }
            } else if screen.window() == Some(Window::University) && university.is_none() {
                match pending_university.take() {
                    Some(opened) => university = Some(opened),
                    None => screen.window_closed(t, false).map_err(|e| e.to_string())?,
                }
            } else if screen.window() == Some(Window::Hero) && hero_screen.is_none() {
                match pending_hero.take() {
                    Some(opened) => hero_screen = Some(opened),
                    None => screen.window_closed(t, false).map_err(|e| e.to_string())?,
                }
            } else if screen.window().is_some()
                && over.is_none()
                && hire.is_none()
                && university.is_none()
                && tavern.is_none()
                && market.is_none()
            {
                match pending.take().flatten() {
                    Some(mut window) => {
                        // The Shipyard's boat's steps from the deadline as it opens (E24 M7 T6e1).
                        window.tick(screen.deadline());
                        let at = (screen.generator(), screen.deadline());
                        creature = town_play::creature_steps(&window, &mut kit, at)?;
                        over = Some(window);
                    }
                    None => screen.window_closed(t, false).map_err(|e| e.to_string())?,
                }
            }
        }
        if screen.closed.is_some() {
            break;
        }
        if options.still.is_none()
            && !(recorded_screens.contains(&t) || screen.changes().last() == Some(&t))
        {
            continue;
        }
        if options.still.as_ref().is_some_and(|shot| t < shot.at) {
            continue;
        }
        let k = *shown
            .get(screen.taken())
            .ok_or("the screen took more facts than were given")?;
        gate_left.take_if(|(_, at)| screen.taken() >= *at);
        // The remnant gone at the town's frame step (its view drawn again).
        if remains
            .as_ref()
            .is_some_and(|(_, d)| *d != screen.deadline())
        {
            remains = None;
        }
        let window = match (&over, &hire, &hero_screen, &level_up) {
            // The Magic University's (E24 M7 T6e1).
            (None, None, None, None) if university.is_some() => (university.as_mut())
                .map(|(open, _)| open.draws())
                .unwrap_or_default(),
            (Some(o), ..) => o.draws(&layout.player_palette),
            (None, Some(h), ..) => h.draws(&layout.player_palette),
            (None, None, Some(h), _) => h.draws(&layout.player_palette),
            (None, None, None, Some(up)) => {
                up.draws(&layout.player_palette, &layout.message.font_palette)
            }
            (None, None, None, None) if gate_left.is_some() => gate_left
                .as_ref()
                .map(|(d, _)| d.clone())
                .unwrap_or_default(),
            (None, None, None, None) => {
                remains.as_ref().map(|(d, _)| d.clone()).unwrap_or_default()
            }
        };
        // The hall over the screen (E24 M7 T4c2), the fort's window or the guild (T5c2), else the
        // town screen.
        let mut pixels = match kit.compose_hall(&screen, (k, &kingdom), &mut last)? {
            Some(pixels) => pixels,
            None => match kit.compose_window(&screen, (k, &kingdom, &window), &mut last)? {
                Some(pixels) => pixels,
                None => kit.compose(&screen, (k, &quick), (&bar_draws, &window), &mut last)?,
            },
        };
        // A still's cursor at its kept pointer (the box's own: the mouse moved over it).
        let at = options.still.as_ref().map(|shot| shot.pointer);
        // The tavern dialog over it (E24 M7 T6e2), its clip's frame and its guild's window.
        if let Some(open) = tavern.as_mut() {
            open.draw(&mut pixels)?;
        }
        // The market's window (E24 M7 T6e3).
        if let Some(open) = market.as_mut() {
            open.draw(&mut pixels)?;
        }
        // None under the University's held popup (E24 M7 T6e1: a held box hides the mouse), nor
        // under the tavern's held hero screen or its guild's held boxes (E24 M7 T6e2), nor what a
        // hero screen's right press holds (E24 M7 T9).
        let held = (university.as_ref()).is_some_and(|(open, _)| open.hides_cursor())
            || tavern.as_ref().is_some_and(Tavern::hides_cursor)
            || market.as_ref().is_some_and(market::Shown::hides_cursor)
            || hero_screen
                .as_ref()
                .is_some_and(heroes::Screen::hides_cursor)
            || over.as_ref().is_some_and(town_play::Over::describes)
            || level_up.as_ref().is_some_and(Shown::describes);
        if let Some((cursor, [cx, cy])) = kit.cursor(&screen).filter(|_| !held) {
            let [cx, cy] = at.unwrap_or([cx, cy]);
            cursor.draw(&mut pixels, cx, cy);
        }
        if let Some(shot) = &options.still {
            writes::write(&shot.png, h3_render::png::encode(&pixels))
                .map_err(|e| format!("{}: {e}", shot.png.display()))?;
            return Ok(String::from("the still drawn"));
        }
        let path = ours_dir.join(format!("t{t:05}.png"));
        writes::write(&path, h3_render::png::encode(&pixels))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        written += 1;
    }
    let until = screen.closed.unwrap_or(entry.ms);
    let lines: Vec<String> = screen
        .lines()
        .iter()
        .map(|(at, kind, value)| format!("{at} {kind} {value}"))
        .collect();
    let path = options.out.join("ours.txt");
    writes::write(&path, lines.join("\n") + "\n")
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let differences = sequence::differences(&sequence::recorded(&timeline), screen.lines(), until);
    if !differences.is_empty() {
        return Err(format!(
            "the timeline is not the recorded one:\n  {}",
            differences.join("\n  ")
        ));
    }
    let notes: String = notes.iter().map(|n| format!("; {n}")).collect();
    Ok(format!(
        "as recorded to {until} ms; {written} frames{notes}"
    ))
}

/// The window's inputs of a sequence's `input` for the Magic University's dialog (E24 M7 T6e1,
/// `university_play::University::input`'s): a click the left button's press then release, a
/// right press the move then the right button's.
fn university_inputs(input: Input) -> Vec<crate::dialogs::Input> {
    use h3_sdl::{Event, Key as SdlKey};
    let event = |e: Event| crate::dialogs::Input::Event(e, None);
    let click = |down: bool, [x, y]: [i32; 2]| event(Event::Click { down, at: (x, y) });
    let pointer = |[x, y]: [i32; 2]| event(Event::Pointer(Some((x, y))));
    let key = |k: Key| match k {
        Key::Return => Some(SdlKey::Return),
        Key::Escape => Some(SdlKey::Escape),
        _ => None,
    };
    match input {
        Input::Pointer(point) => vec![pointer(point)],
        Input::Click(point) => vec![click(true, point), click(false, point)],
        Input::Press(point) => vec![click(true, point)],
        Input::Release(point) => vec![click(false, point)],
        Input::RightPress(point) => vec![pointer(point), event(Event::Key(SdlKey::RightButton))],
        Input::RightRelease(point) => {
            vec![pointer(point), event(Event::KeyUp(SdlKey::RightButton))]
        }
        Input::KeyDown(k) => key(k).map(|k| event(Event::Key(k))).into_iter().collect(),
        Input::KeyUp(k) => key(k).map(|k| event(Event::KeyUp(k))).into_iter().collect(),
    }
}

mod gate;
pub(crate) mod heroes;
mod levels;
mod market;
mod windows;

#[cfg(test)]
mod tests;
