//! `overview`: the Kingdom Overview drawn from the engine's view (E24 L10,
//! `docs/epics/E24-design-last.md` §9.106), for its recordings (`h3map.py overview`, the runbook's
//! "The Kingdom Overview"): a situation's map begun by the engine as the creature dialog's
//! (`crate::creature::begin_with`), the heroes it puts into Red's towns' garrisons brought in by
//! Red's own commands (`crate::town_frames`'s), then the window play hosts
//! (`crate::overview_play`) opened over that game lent as its session, then the inputs in their
//! order: the mouse over a point or an item (the status line), a click (pressed and released
//! there), a press and a release apart, the right button pressed and released, a key pressed and
//! released, the window opened again after its close with what it keeps (`reopen`), a shot taken
//! (`shot:<name>`). Each input over a point moves the mouse there first.
//!
//! The commands and queries are the engine's, played in-process. At each shot (`shot <name>`) what
//! the window told since the last is listed (its report's lines, each after `told`), then while it
//! is open its page and top rows (`page <heroes|towns> <heroes' top> <towns' top>`) and the status
//! line (`status <text>`), the screen drawn whole into `<out>/<name>.png` in the original's
//! profile, a creature's dialog's or the hire's picture at the group and frame `--shown` gives the
//! shot (the original's, read at its capture); closed `answer map` or `answer town <place>`,
//! nothing drawn.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, NoopSink, Viewer};
use h3_map::Limits;
use h3_map_view::art::MapArt;
use h3_map_view::compose::FORMAT;
use h3_map_view::engine::{GameRecord, Live};
use h3_map_view::keys::Keys;
use h3_map_view::overview::{Memory, Page};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::{answer, command_to_engine, observe};
use h3_protocol::wire::game::{
    Amount, Answer as WireAnswer, BookSpell, Decision, GameAnswer, GameCommand, GameObservation,
    GameQuery, MovedArtifact, Moves, Pos, TownScreen,
};
use h3_render::Bugs;
use h3_render::screen::Screen;
use h3_sdl::{Event, Key};

use crate::creature::{Begun, SEED, begin_with};
use crate::dialogs::Input;
use crate::files;
use crate::hero::write_png;
use crate::overview_play::{Fixed, Left, Overview};
use crate::town_frames::heroes::{Staged, staged};
use crate::window::{Ended, Session};

/// The host's milliseconds from one input to the next: past the window's fades and any clock of
/// what shows over it.
const STEP: u64 = 1000;

/// One input, in the order given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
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
    /// A key pressed and released.
    Key(Key),
    /// The closed window opened again.
    Reopen,
    /// The shot of this place among the options' taken.
    Shot(usize),
}

/// Where an input points: a point on the screen, or an item's centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    /// A point on the screen.
    At([i32; 2]),
    /// An item's centre by its id (the original's), the topmost box's that has it.
    Item(u16),
}

/// The command's options.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    file: PathBuf,
    steps: Vec<Step>,
    /// The shots' names, and what they show a creature at.
    shots: Vec<(String, Vec<[u32; 2]>)>,
    install: PathBuf,
    map: PathBuf,
    packs: PathBuf,
    out: PathBuf,
}

/// A spot by its text: `#<id>` or `<x>,<y>`.
fn spot(text: &str) -> Result<Spot, String> {
    let wrong = || format!("overview: `{text}` is no spot");
    if let Some(id) = text.strip_prefix('#') {
        return id.parse().map(Spot::Item).map_err(|_| wrong());
    }
    let (x, y) = text.split_once(',').ok_or_else(wrong)?;
    let number = |v: &str| v.parse::<i32>().map_err(|_| wrong());
    Ok(Spot::At([number(x)?, number(y)?]))
}

/// An input by its text: `hover:<spot>`, `click:<spot>`, `press:<spot>`, `rpress:<spot>` (a spot
/// `#<item>` or `<x>,<y>`), `release`, `rrelease`, `reopen`, `key:<name>` ([`Key::name`]'s).
fn step(text: &str) -> Result<Step, String> {
    match text {
        "release" => return Ok(Step::Release),
        "rrelease" => return Ok(Step::RightRelease),
        "reopen" => return Ok(Step::Reopen),
        _ => {}
    }
    let wrong = || format!("overview: `{text}` is no input");
    let (verb, arg) = text.split_once(':').ok_or_else(wrong)?;
    Ok(match verb {
        "hover" => Step::Hover(spot(arg)?),
        "click" => Step::Click(spot(arg)?),
        "press" => Step::Press(spot(arg)?),
        "rpress" => Step::RightPress(spot(arg)?),
        "key" => Step::Key(Key::from_name(arg).ok_or_else(wrong)?),
        _ => return Err(wrong()),
    })
}

impl Options {
    /// Parses `<situation.toml> --out <dir> [--input <input>]... [--shown
    /// <shot>:<group>,<frame>[;<group>,<frame>]...]... [--install <dir>] [--map <dir>] [--packs <dir>]` (`--shown` after
    /// its shot).
    ///
    /// # Errors
    /// An argument not understood.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let (mut file, mut steps, mut shots) = (None, Vec::new(), Vec::new());
        let (mut install, mut map, mut packs, mut out) = (None, None, None, None);
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            if !arg.starts_with("--") && file.is_none() {
                file = Some(PathBuf::from(arg));
                continue;
            }
            let value = rest
                .next()
                .ok_or_else(|| format!("overview: `{arg}` needs a value"))?;
            match arg.as_str() {
                "--input" => steps.push(match value.strip_prefix("shot:") {
                    Some(name) => {
                        shots.push((name.to_owned(), Vec::new()));
                        Step::Shot(shots.len() - 1)
                    }
                    None => step(value)?,
                }),
                "--shown" => {
                    let number = |v: &str| v.parse::<u32>().ok();
                    let pair = |pair: &str| {
                        let (group, frame) = pair.split_once(',')?;
                        Some([number(group)?, number(frame)?])
                    };
                    let (name, pairs) = (value.split_once(':'))
                        .and_then(|(name, pairs)| {
                            let pairs: Option<Vec<_>> = pairs.split(';').map(pair).collect();
                            Some((name, pairs?))
                        })
                        .ok_or_else(|| format!("overview: `{value}` is no shot's picture"))?;
                    let shot = (shots.iter_mut().find(|(shot, _)| shot == name))
                        .ok_or_else(|| format!("overview: no shot `{name}` before it"))?;
                    shot.1 = pairs;
                }
                "--install" => install = Some(PathBuf::from(value)),
                "--map" => map = Some(PathBuf::from(value)),
                "--packs" => packs = Some(PathBuf::from(value)),
                "--out" => out = Some(PathBuf::from(value)),
                other => return Err(format!("overview: unexpected `{other}`")),
            }
        }
        Ok(Self {
            file: file.ok_or("overview: which situation?")?,
            steps,
            shots,
            install: install.unwrap_or_else(files::default_install),
            map: map.unwrap_or_else(files::default_map),
            packs: packs.unwrap_or_else(files::default_packs),
            out: out.ok_or("overview: --out is required")?,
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
            eprintln!("overview: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Red, the recordings' player.
const RED: PlayerId = PlayerId::new(0);
/// Why [`Lent`] gives nothing of a turn.
const NO_TURN: &str = "the recordings' game plays no turn";

/// The engine game lent to the window as its session: the view, the rules, the queries it asks and
/// the commands and answers it gives; nothing of a turn (the window asks none).
struct Lent {
    begun: Begun,
    map: PathBuf,
}

impl Lent {
    /// `command` played as Red's: the engine's refusal (its error's name), none when taken.
    fn apply(&mut self, command: GameCommand) -> Result<Option<String>, String> {
        let command = command_to_engine(command).map_err(|e| format!("{e:?}"))?;
        let begun = &mut self.begun;
        let (state, rules) = (&mut begun.state, &begun.rules);
        let taken = h3_game::apply(state, rules, Actor::Player(RED), command, &mut NoopSink);
        Ok(taken.err().map(|why| format!("{why:?}")))
    }

    fn asked(&self, query: GameQuery) -> GameAnswer {
        answer(&self.begun.state, &self.begun.rules, RED, query)
    }

    fn seen(&self) -> GameObservation {
        observe(&self.begun.state, &self.begun.rules, Viewer::Player(RED))
    }

    /// The heroes the situation puts into garrisons, and the visitors beside them, brought in.
    fn staged(&mut self, towns: &[Staged]) -> Result<(), String> {
        for staged in towns {
            let view = self.seen();
            let [x, y] = staged.town.map(u16::from);
            let on = |at: Pos| (at.x, at.y, at.level) == (x, y, 0);
            let town = (view.towns.iter().find(|t| on(t.anchor)))
                .ok_or_else(|| format!("no town anchored at ({x}, {y})"))?;
            for command in staged.commands(&view, town.town) {
                if let Some(why) = self.apply(command)? {
                    return Err(format!("a staged hero's move refused: {why}"));
                }
            }
        }
        Ok(())
    }
}

impl Session for Lent {
    fn map(&self) -> &Path {
        &self.map
    }

    fn rules(&self) -> &GameRuleset {
        &self.begun.rules
    }

    fn colour(&self) -> u8 {
        0
    }

    fn record(&self) -> Result<(GameRecord, Live), String> {
        Err(NO_TURN.into())
    }

    fn end_turn(&mut self, _now: u64) -> Result<Ended, String> {
        Err(NO_TURN.into())
    }

    fn tick(&mut self, _now: u64) -> Result<bool, String> {
        Err(NO_TURN.into())
    }

    fn leave(&mut self) {}

    fn moves(&mut self, _hero: u16) -> Result<Option<Option<Moves>>, String> {
        Err(NO_TURN.into())
    }

    fn walk(&mut self, _now: u64, _hero: u16, _path: Vec<Pos>) -> Result<Option<String>, String> {
        Err(NO_TURN.into())
    }

    fn decision(&self) -> Option<Decision> {
        self.seen().decision
    }

    fn answer(&mut self, _now: u64, answer: WireAnswer) -> Result<Option<String>, String> {
        self.apply(GameCommand::Answer { answer })
    }

    fn revisit(&mut self, _now: u64, _hero: u16) -> Result<Option<String>, String> {
        Err(NO_TURN.into())
    }

    fn view(&self) -> Option<GameObservation> {
        Some(self.seen())
    }

    fn manage(&mut self, _now: u64, command: GameCommand) -> Result<Option<String>, String> {
        self.apply(command)
    }

    fn town_screen(&mut self, town: u16) -> Result<Option<Option<TownScreen>>, String> {
        Ok(Some(match self.asked(GameQuery::TownScreen { town }) {
            GameAnswer::TownScreen { screen, .. } => screen,
            _ => None,
        }))
    }

    fn book(
        &mut self,
        hero: u16,
        moved: &[MovedArtifact],
    ) -> Result<Option<Option<Vec<BookSpell>>>, String> {
        let moved = moved.to_vec();
        Ok(Some(match self.asked(GameQuery::Book { hero, moved }) {
            GameAnswer::Book { spells, .. } => spells,
            _ => None,
        }))
    }

    fn income(&mut self) -> Result<Option<Option<Vec<Amount>>>, String> {
        Ok(Some(match self.asked(GameQuery::Income) {
            GameAnswer::Income { income } => income,
            _ => None,
        }))
    }
}

/// The window's inputs of `step` at the point its spot is.
fn events(step: Step, at: impl Fn(Spot) -> Result<[i32; 2], String>) -> Result<Vec<Event>, String> {
    let over = |spot: Spot| at(spot).map(|[x, y]| (x, y));
    let moved = |at: (i32, i32)| Event::Pointer(Some(at));
    Ok(match step {
        Step::Hover(spot) => vec![moved(over(spot)?)],
        Step::Click(spot) => {
            let at = over(spot)?;
            let click = |down| Event::Click { down, at };
            vec![moved(at), click(true), click(false)]
        }
        Step::Press(spot) => {
            let at = over(spot)?;
            vec![moved(at), Event::Click { down: true, at }]
        }
        Step::RightPress(spot) => vec![moved(over(spot)?), Event::Key(Key::RightButton)],
        Step::RightRelease => vec![Event::KeyUp(Key::RightButton)],
        Step::Key(key) => vec![Event::Key(key), Event::KeyUp(key)],
        // The release's own point is the pointer's ([`draw`]).
        Step::Release | Step::Reopen | Step::Shot(_) => Vec::new(),
    })
}

fn draw(options: &Options) -> Result<Vec<String>, String> {
    let path = &options.file;
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let situation = Situation::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let towns = staged(&situation);
    let begun = begin_with(
        path,
        (&options.install, &options.packs),
        (0, SEED),
        &|setup, _| {
            for town in &towns {
                town.place(setup);
            }
        },
    )?;
    let raw = h3_map::read(&begun.bytes, &Limits::default()).map_err(|e| e.to_string())?;
    let art = MapArt::from_raw(&raw).map_err(|e| e.to_string())?;
    let manifest = begun.manifest.clone();
    let mut lent = Lent {
        begun,
        map: path.clone(),
    };
    lent.staged(&towns)?;

    let layout = files::load_layout(&options.map)?;
    let town = (
        crate::town::load_table(&options.map)?,
        crate::town::load_town_layout(&options.map)?,
    );
    let tables = h3_battle_client::assets::load(
        &options.map.join("../assets"),
        h3_battle_client::assets::ALL,
    )?;
    let map_tables = files::load_tables(&options.map)?;
    let lods = files::read_archives(&options.install)?;
    let archives = files::parse_archives(&lods)?;
    let catalogue = crate::texts::catalogue(&options.install, &options.map, &archives)?;
    let keys = Keys::original();
    let view = lent.view().ok_or("the session gives no view")?;
    let visitors = crate::hero_play::visitors(&view, &art);
    let fixed = Fixed {
        visitors: &visitors,
        layout: &layout,
        town: &town,
        archives: &archives,
        tables: &tables,
        art: &map_tables.map,
        map: &art,
        catalogue: &catalogue,
        manifest: &manifest,
        picks: None,
        sod: true,
        player: 0,
        bugs: Bugs::Original,
        waiting: false,
        keys: &keys,
    };
    let mut now = 0;
    let mut window = Overview::open(&mut lent, fixed, Memory::default(), now)?;
    let (mut lines, mut mouse) = (Vec::new(), (0, 0));
    for &step in &options.steps {
        now += STEP;
        window.tick(&mut lent, now);
        if let Step::Shot(shot) = step {
            let (name, shown) = &options.shots[shot];
            lines.push(format!("shot {name}"));
            let png = options.out.join(format!("{name}.png"));
            lines.extend(shot_of(&mut window, shown, (layout.frame, &png))?);
            continue;
        }
        if step == Step::Reopen {
            if window.left().is_none() {
                return Err("the window did not close before `reopen`".into());
            }
            let (memory, told) = (window.memory(), core::mem::take(&mut window.lines));
            window = Overview::open(&mut lent, fixed, memory, now)?;
            window.lines.splice(0..0, told);
            continue;
        }
        if window.left().is_some() {
            return Err(format!("{step:?}: the window closed before it"));
        }
        let at = |spot: Spot| match spot {
            Spot::At(at) => Ok(at),
            Spot::Item(id) => (window.model().centre(id)).ok_or(format!("no box shows item {id}")),
        };
        let mut given = events(step, at)?;
        if step == Step::Release {
            given.push(Event::Click {
                down: false,
                at: mouse,
            });
        }
        for event in given {
            if let Event::Pointer(Some(at)) = event {
                mouse = at;
            }
            window.input(&mut lent, &Input::Event(event, None), now);
        }
    }
    Ok(lines)
}

/// The shot of `window` as it is, a creature drawn at `shown`, into `png` on a screen of `frame`:
/// its lines.
fn shot_of(
    window: &mut Overview<'_>,
    shown: &[[u32; 2]],
    (frame, png): ([u32; 2], &Path),
) -> Result<Vec<String>, String> {
    let told = window.lines.drain(..);
    let mut lines: Vec<String> = told.map(|line| format!("told {line}")).collect();
    if let Some(left) = window.left() {
        lines.push(match left {
            Left::Map => "answer map".to_owned(),
            Left::Town(town) => format!("answer town {}", town.place),
        });
        return Ok(lines);
    }
    let Memory {
        page,
        tops: [heroes, towns],
    } = window.memory();
    let page = match page {
        Page::Heroes => "heroes",
        Page::Towns => "towns",
    };
    lines.push(format!("page {page} {heroes} {towns}"));
    lines.push(format!("status {}", window.model().status()));
    window.show(shown);
    let [width, height] = frame;
    let mut screen = Screen::new(width, height, FORMAT).ok_or("no screen")?;
    window.paint(&mut screen)?;
    write_png(png, &h3_render::png::encode(&screen))?;
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn options_and_inputs_parse() {
        let o = Options::parse(&args(
            "a.toml --out x.png --input hover:#1201 --input click:5,7 --input press:#3 --input \
             rpress:#4 --input release --input rrelease --input key:Home --input reopen --input \
             shot:one --input shot:two --shown two:2,1;3,4 \
             --install i --map m --packs p",
        ))
        .unwrap();
        assert_eq!(o.file, PathBuf::from("a.toml"));
        assert_eq!(
            o.shots,
            [
                ("one".to_owned(), vec![]),
                ("two".to_owned(), vec![[2, 1], [3, 4]])
            ]
        );
        assert_eq!(
            o.steps,
            [
                Step::Hover(Spot::Item(1201)),
                Step::Click(Spot::At([5, 7])),
                Step::Press(Spot::Item(3)),
                Step::RightPress(Spot::Item(4)),
                Step::Release,
                Step::RightRelease,
                Step::Key(Key::Home),
                Step::Reopen,
                Step::Shot(0),
                Step::Shot(1),
            ]
        );
        for bad in [
            "a.toml",
            "--out x.png",
            "a.toml --out",
            "a.toml --out x.png --what 1",
            "a.toml --out x.png --input shot:one --shown one:2",
            "a.toml --out x.png --input shot:one --shown one",
            "a.toml --out x.png --shown one:1,2",
            "a.toml --out x.png --input hover",
            "a.toml --out x.png --input hover:ok",
            "a.toml --out x.png --input hover:#x",
            "a.toml --out x.png --input hover:1,x",
            "a.toml --out x.png --input wink:1,1",
            "a.toml --out x.png --input key:nothing",
        ] {
            assert!(Options::parse(&args(bad)).is_err(), "{bad}");
        }
    }
}
