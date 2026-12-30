//! Play that plays itself (E24's last task, the soak): `h3-map-view soak`. A game of a shipped map is
//! played as `play` plays it, the client's own path and nothing beside it: the session, the map's
//! timeline and the window's loop, the hosted windows and battles, in a window with no display
//! ([`h3_sdl::Window::headless`]) whose clock moves only in its waits. A seeded player gives the window
//! its mouse and keys (`hand`: what it does on the map, `player`): walks by clicks and by keys, visits,
//! pickups, battles, the windows opened, pressed at and closed, End Turn, against the computers or in a
//! hot seat. At rest what the map shows is held against the seat's view drawn afresh and that against
//! the engine (`truth`); a line of the view's report that tells of a refusal, a pass that took long, a
//! window that does not close, an error and a panic are findings too, each written with the map, the
//! seed and the steps to it. The game is the seed's to its end, so a finding is found again by its seed.
//!
//! It found what no list held: see the runbook in `clients/capture/README.md`.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use h3_battle_client::writes;
use h3_game::GameRuleset;
use h3_sdl::Window;

use crate::computers::Computers;
use crate::host::Threads;
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::{self, Folders, Game};
use crate::window::{self, watch::Watcher};

mod hand;
mod player;
pub(crate) mod truth;

use hand::Hand;
use player::Soak;

/// The command's options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The maps, in order.
    pub maps: Vec<PathBuf>,
    /// The first of them played, and every how many.
    pub from: usize,
    pub every: usize,
    /// The days each is played.
    pub days: u32,
    /// The seed; each map's is this and its place.
    pub seed: u64,
    /// How many humans share the machine.
    pub humans: usize,
    /// Who plays the other colours.
    pub computers: Computers,
    /// Every battle by Quick Combat, or none; none: by the map's seed.
    pub quick: Option<bool>,
    /// The rarer keys too: New Game's and Load Game's questions, the tavern, the puzzle map, the
    /// scenario's information, a dig, and Escape in another player's turn.
    pub wide: bool,
    /// The computers' turns on a thread of their own, as the program plays them: the human's view waits
    /// and shows them as they come. A game is then not its seed's alone.
    pub apart: bool,
    /// A human's turn's time (`h3_game::turn_duration_minutes`' index), unlimited by default.
    pub duration: u8,
    /// Where the findings are written.
    pub out: PathBuf,
    /// The installation copy.
    pub install: PathBuf,
    /// No map begun after so many seconds.
    pub seconds: Option<u64>,
}

impl Options {
    /// `args` read: maps (files or folders of them), then the options of the usage.
    ///
    /// # Errors
    /// What does not read.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let install = crate::files::default_install();
        let mut o = Self {
            maps: Vec::new(),
            from: 0,
            every: 1,
            days: 28,
            seed: 1,
            humans: 1,
            computers: Computers::default(),
            quick: None,
            wide: false,
            apart: false,
            duration: UNLIMITED,
            out: PathBuf::from("clients/out/soak"),
            install,
            seconds: None,
        };
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{arg}: no value"));
            let number =
                |text: &String| (text.parse::<u64>()).map_err(|e| format!("{arg} {text}: {e}"));
            let small = |n: u64| usize::try_from(n).unwrap_or(usize::MAX);
            match arg.as_str() {
                "--from" => o.from = small(number(value()?)?),
                "--every" => o.every = small(number(value()?)?).max(1),
                "--days" => o.days = u32::try_from(number(value()?)?).unwrap_or(u32::MAX),
                "--seed" => o.seed = number(value()?)?,
                "--humans" => o.humans = small(number(value()?)?).max(1),
                "--computers" => o.computers = Computers::told(value()?)?,
                "--quick" => o.quick = Some(value()? == "yes"),
                "--wide" => o.wide = true,
                "--apart" => o.apart = true,
                "--duration" => o.duration = u8::try_from(number(value()?)?).unwrap_or(u8::MAX),
                "--out" => o.out = PathBuf::from(value()?),
                "--install" => o.install = PathBuf::from(value()?),
                "--seconds" => o.seconds = Some(number(value()?)?),
                _ if arg.starts_with("--") => return Err(format!("soak: no option {arg}")),
                _ => o.maps.append(&mut maps(Path::new(arg))?),
            }
        }
        if o.maps.is_empty() {
            o.maps = maps(&o.install.join("Maps"))?;
        }
        Ok(o)
    }
}

/// The maps `path` holds, by their names: a folder's, or the file it is.
fn maps(path: &Path) -> Result<Vec<PathBuf>, String> {
    if !path.is_dir() {
        return Ok(vec![path.to_path_buf()]);
    }
    let failed = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut maps = Vec::new();
    for entry in std::fs::read_dir(path).map_err(failed)? {
        let file = entry.map_err(failed)?.path();
        if (file.extension()).is_some_and(|e| e.eq_ignore_ascii_case("h3m")) {
            maps.push(file);
        }
    }
    maps.sort();
    Ok(maps)
}

/// What a game showed amiss.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Finding {
    /// What, one line or more.
    pub(crate) what: String,
    /// The day, and how many steps the player had done.
    pub(crate) at: (u32, usize),
    /// The last lines of play's report by then.
    pub(crate) tail: Vec<String>,
}

/// A game played by the seeded player.
#[derive(Debug, Default)]
pub(crate) struct Played {
    /// The findings, each once.
    pub(crate) found: Vec<Finding>,
    /// What the player did, a line each.
    pub(crate) steps: Vec<String>,
    /// The day it ended on and the window's clock then, ms.
    pub(crate) ended: (u32, u64),
    /// The checks made at rest.
    pub(crate) checks: usize,
    /// The kinds of the report's lines, and how many of each.
    pub(crate) kinds: BTreeMap<String, usize>,
    /// The engine's replay of it.
    pub(crate) replay: Option<String>,
    /// Each human's record, by its colour (`h3-map-view record`).
    pub(crate) records: Vec<(u8, String)>,
}

/// The map `map` played for `days` days by the player of `seed`.
///
/// # Errors
/// The game does not begin (a map this build does not read).
pub(crate) fn played(
    (map, humans, seed): (&Path, usize, u64),
    (days, wide, apart): (u32, bool, bool),
    (quick, duration, computers): (Option<bool>, u8, &Computers),
    install: &Path,
    rules: &GameRuleset,
) -> Result<Played, String> {
    let all = play::begin(map, None, (seed, duration), rules)?;
    let players = all.setup.players.iter().filter(|p| p.human);
    let colours: Vec<u8> = players.map(|p| p.colour).take(humans).collect();
    if colours.is_empty() {
        return Err("no player a human may play".to_owned());
    }
    let mut game = play::begin(map, Some(&colours), (seed, duration), rules)?;
    game.computers = computers.clone();
    std::thread::scope(|scope| {
        let threads: Threads<'_> = Box::new(move |job| {
            scope.spawn(job);
        });
        let quick = quick.unwrap_or(seed % 2 == 0);
        let hot = HotSeat::start_on(&game, rules, (apart.then_some(threads), Some(quick)))?;
        let options = (map, install, (days, wide, apart));
        hosted(hot, (&game, rules), options)
    })
}

/// The game `hot` hosts played by the player of its seed, as [`played`] says.
fn hosted(
    mut hot: HotSeat<'_>,
    (game, rules): (&Game, &GameRuleset),
    (map, install, (days, wide, apart)): (&Path, &Path, (u32, bool, bool)),
) -> Result<Played, String> {
    let soak = Rc::new(RefCell::new(Soak::new(game.seed, days, wide, apart)));
    let folders = Folders::new(install.to_path_buf());
    let mut options = window::Options::for_play(map, &folders, None, true);
    options.watch = Some(Watcher::new(soak.clone()));
    let mut win = Window::headless(800, 600, 0, Box::new(Hand::new(soak.clone())));
    let ended = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        play::played(game, rules, &mut hot, (&mut win, &mut None, None), &options)
    }));
    // The panic's own borrow is let go as it unwinds.
    let mut soak = soak.borrow_mut();
    match ended {
        Ok(Ok((lines, _, end))) => {
            soak.report(&lines);
            for line in &lines {
                *soak
                    .played
                    .kinds
                    .entry(kind(line.trim_start()))
                    .or_default() += 1;
            }
            soak.did(format!("play ended: {end:?}").chars().take(200).collect());
        }
        Ok(Err(why)) => soak.finds(format!("play stopped: {why}")),
        Err(_) => {
            let why = PANIC.with(|p| p.borrow_mut().take());
            soak.finds(format!("a panic: {}", why.unwrap_or_default()));
        }
    }
    let mut played = std::mem::take(&mut soak.played);
    played.ended = (soak.day(), win.ticks_ns() / 1_000_000);
    let kept = std::panic::AssertUnwindSafe(|| hot.replay(game));
    if !played.found.is_empty()
        && let Ok(Ok(replay)) = std::panic::catch_unwind(kept)
    {
        played.replay = h3_files::adventure::replay_to_toml(&replay).ok();
        let humans = hot.seats().iter().filter(|s| s.human);
        let of = humans.filter_map(|s| Some((s.colour, hot.record(s.player)?)));
        played.records = of.collect();
    }
    Ok(played)
}

thread_local! {
    /// The last panic of this thread, as its hook read it.
    static PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The kind of a line: its numbers left out, so that a fault met again is known again.
pub(crate) fn kind(line: &str) -> String {
    let mut kind = String::with_capacity(line.len());
    for c in line.chars() {
        if !c.is_ascii_digit() {
            kind.push(c);
        } else if !kind.ends_with('#') {
            kind.push('#');
        }
    }
    kind
}

/// Runs the command.
pub fn run(options: &Options) -> ExitCode {
    match soak(options) {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::FAILURE,
        Err(why) => {
            eprintln!("soak: {why}");
            ExitCode::from(2)
        }
    }
}

/// The maps played in turn: how many kinds of findings.
#[expect(
    clippy::disallowed_types,
    reason = "a command's own time, told in its report (no game's)"
)]
fn soak(o: &Options) -> Result<usize, String> {
    let rules = h3_battle_client::maps::rules()?;
    writes::create_dir_all(&o.out).map_err(|e| format!("{}: {e}", o.out.display()))?;
    std::panic::set_hook(Box::new(|info| {
        let trace = std::backtrace::Backtrace::force_capture().to_string();
        let ours = trace
            .lines()
            .filter(|l| l.contains("h3_") || l.contains("/crates/"));
        let ours: Vec<&str> = ours.take(40).collect();
        let why = format!("{info}\n{}", ours.join("\n"));
        PANIC.with(|p| *p.borrow_mut() = Some(why));
    }));
    let began = std::time::Instant::now();
    let mut kinds: BTreeSet<String> = BTreeSet::new();
    let mut lines: BTreeMap<String, usize> = BTreeMap::new();
    let maps = o.maps.iter().enumerate().skip(o.from).step_by(o.every);
    for (i, map) in maps {
        if o.seconds.is_some_and(|s| began.elapsed().as_secs() >= s) {
            println!("the time is spent before map {i}");
            break;
        }
        let seed = o.seed.wrapping_add(u64::try_from(i).unwrap_or(0));
        let started = std::time::Instant::now();
        let of = (o.quick, o.duration, &o.computers);
        let name = map
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let played = match played(
            (map, o.humans, seed),
            (o.days, o.wide, o.apart),
            of,
            &o.install,
            &rules,
        ) {
            Ok(played) => played,
            Err(why) => {
                println!("{i} {name}: not begun: {why}");
                continue;
            }
        };
        for (kind, n) in &played.kinds {
            *lines.entry(kind.clone()).or_default() += n;
        }
        println!(
            "{i} {name} seed {seed}: day {}, {} steps, {} checks, {} s played in {} s, {} findings",
            played.ended.0,
            played.steps.len(),
            played.checks,
            played.ended.1 / 1000,
            started.elapsed().as_secs(),
            played.found.len()
        );
        for finding in &played.found {
            if kinds.insert(kind(player::first(&finding.what))) {
                println!(
                    "  NEW day {} step {}: {}",
                    finding.at.0,
                    finding.at.1,
                    player::first(&finding.what)
                );
            }
        }
        let file = o.out.join(format!("{name}-h{}-s{seed}", o.humans));
        let failed = |e: std::io::Error| format!("{}: {e}", file.display());
        if !played.found.is_empty() {
            let text = told(o, map, seed, &played);
            writes::write(file.with_extension("txt"), text).map_err(failed)?;
            if let Some(replay) = &played.replay {
                writes::write(file.with_extension("toml"), replay).map_err(failed)?;
            }
            for (colour, record) in &played.records {
                let extension = format!("{colour}.jsonl");
                writes::write(file.with_extension(extension), record).map_err(failed)?;
            }
        }
    }
    let mut text = String::new();
    for (kind, n) in &lines {
        let _ = writeln!(text, "{n:7} {kind}");
    }
    let file = o
        .out
        .join(format!("lines-h{}-s{}-f{}.txt", o.humans, o.seed, o.from));
    writes::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    println!(
        "{} kinds of findings in {} s",
        kinds.len(),
        began.elapsed().as_secs()
    );
    Ok(kinds.len())
}

/// A game's findings and its steps as a text.
fn told(o: &Options, map: &Path, seed: u64, played: &Played) -> String {
    let mut text = format!(
        "h3-map-view soak {:?} --seed {seed} --days {} --humans {} --computers {} --duration {}{}{}\n\n",
        map,
        o.days,
        o.humans,
        o.computers.name(),
        o.duration,
        match o.quick {
            None => "",
            Some(true) => " --quick yes",
            Some(false) => " --quick no",
        },
        if o.wide { " --wide" } else { "" }
    );
    for finding in &played.found {
        let (day, step) = finding.at;
        let _ = writeln!(text, "day {day}, step {step}: {}", finding.what);
        for line in &finding.tail {
            let line: String = line.chars().take(300).collect();
            let _ = writeln!(text, "      | {line}");
        }
    }
    text.push('\n');
    for (n, step) in played.steps.iter().enumerate() {
        let _ = writeln!(text, "{n:5} {step}");
    }
    text
}

#[cfg(test)]
mod tests;
