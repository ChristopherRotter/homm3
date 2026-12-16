//! `h3 ai sweep`: the original's computer player (E31; ADR-0030 point 3) over the shipped maps
//! (E31 T5e1, AI-Q64): every map of the folders or files named, at each difficulty and profile
//! asked, every player the computer (`h3_sim::computer::Host::every` in the variant `--variant`
//! names, the faithful original by default or the fair one since E31 T6f2; since E31 T5f1 every
//! colour also counts as a computer in the game, [`computers`]), each game to the end of a day
//! limit, one game per worker thread at a time, in release.
//!
//! **Resumable.** Each game's result is a file of its own, written whole once the game is done
//! (`<out>/<profile>/d<difficulty>/<map>.toml`, the profile's `:` a `-`); a run plays only the
//! games without one, so a stopped run (the VM's restart, the user's stop) goes on where it was. A
//! game's marker (`<map>.toml.started`, its starts counted) is written before it plays and removed
//! with its result: a game started twice without a result is recorded `lost` (it took its process
//! down twice). A folder holds one variant's games (each result names its variant): a run refuses
//! a folder that holds the other's. A game still playing after `--hang-s` seconds is recorded `hung` and ends the run
//! (its thread cannot be stopped; the next run goes on, the other started games again).
//!
//! **What a game counts** (increment 5's exit, the epic file): the commands the engine refused,
//! the stalls (no seat had a command), the turns past their bound
//! (`h3_sim::computer::turn_bound`), with `--checked` the commands that differ when asked again on
//! copies (ADR-0030 point 2), the decisions left to the default by kind and the errands dropped
//! (`h3_game::computer::Census`: `AI-STUB-6`, `AI-STUB-28`), and the wall time of each computer
//! turn (from the moment its player acts to its turn's end: its battles and answers in it; its
//! mean and worst per game). Where `h3_sim::computer::play` stops, the sweep falls back as the
//! server's host does (`h3_protocol::session::game`'s `drive`): the system's step for the player
//! (its open decision's default answer, else its turn's end), counted, and plays on; a turn past
//! its bound is ended so. A refused battle command or system step ends the game (`stuck`); so does
//! a battle still fought past `--battle-rounds` (`endless`, counted: E31 T5e2's finding 2, T5f1),
//! so that a battle neither side can end costs its game, not the run. With no fallback its games
//! are `play`'s (the test checks the hashes).
//!
//! **The summary** (`<out>/summary.md`, printed): the results by map (its games' problems,
//! defaults, drops and turn times) and by map size (the budget's input, ADR-0030 point 13).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use h3_contracts::PlayerId;
use h3_game::computer::Census;
use h3_game::{
    Actor, GameCommand, GameEvent, GameRuleset, GameSetup, GameState, OpenBattle, Sink,
    SystemCommand, apply,
};
use h3_sim::computer::{Host, Variant, turn_bound};
use serde::{Deserialize, Serialize};

/// The profiles a sweep plays by default: the original's slips kept, and fixed (ADR-0030 point
/// 10).
pub const PROFILES: [&str; 2] = ["base:faithful", "base:strict-fixed"];

/// What `h3 ai sweep` plays.
#[derive(Debug, Clone)]
pub struct SweepOptions {
    /// The map files, in order.
    pub maps: Vec<PathBuf>,
    /// The day limit: each game is played to the end of this day.
    pub days: u32,
    /// The profiles, each compiled over the original packs.
    pub profiles: Vec<String>,
    /// The difficulties, 0 (Easy) to 4 (Impossible).
    pub difficulties: Vec<u8>,
    /// A game's seed is this plus its difficulty (`h3-sim`'s original-data check's with 1).
    pub seed: u64,
    /// The games played at once (at least one).
    pub threads: usize,
    /// The results' folder.
    pub out: PathBuf,
    /// Whether each command is asked again on a copy of the host (doubles the time).
    pub checked: bool,
    /// A game playing longer than this many seconds is `hung` and ends the run.
    pub hang_s: u64,
    /// A battle command in a later round than this ends its game, `endless` (a hidden battle ends
    /// by the simulation after its 30th, `h3_battle::HIDDEN_ROUNDS`, BAT-END-004).
    pub battle_rounds: u16,
    /// The computer player's variant (E31 T6f2): every seat's, its battles' too.
    pub variant: Variant,
}

/// How a game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// To its day limit (its problems counted, each fallen back from).
    Played,
    /// A refused battle command, or a stall or refusal the system's step did not resolve.
    Stuck,
    /// The map does not read or import, or its game does not start.
    Unplayable,
    /// The game panicked.
    Panicked,
    /// The game played past `--hang-s` seconds: its run ended.
    Hung,
    /// A battle was still fought past `--battle-rounds`: the game ended there.
    Endless,
    /// The game started twice without a result: its process stopped both times.
    Lost,
}

/// One game's result, its file's content.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameResult {
    /// The map's file name.
    pub map: String,
    /// The profile.
    pub profile: String,
    /// The difficulty.
    pub difficulty: u8,
    /// The game's seed.
    pub seed: u64,
    /// The computer player's variant (`super::variant_name`; E31 T6f2: a result before it the
    /// faithful's).
    #[serde(default = "faithful")]
    pub variant: String,
    /// The day limit.
    pub days: u32,
    /// The map's side in tiles (0 when it does not import).
    pub size: u16,
    /// Its players.
    pub players: u8,
    /// How it ended.
    pub outcome: Outcome,
    /// Why, when not played (the error, the panic's message).
    pub note: String,
    /// The day it stopped on (the first past the limit when played).
    pub day: u32,
    /// The turns ended.
    pub turns: u64,
    /// The commands applied, the system's fallbacks too.
    pub commands: u64,
    /// The answers among them.
    pub answers: u64,
    /// The battle commands among them.
    pub battle_commands: u64,
    /// The most commands one turn took in its frame (its answers and battles not counted).
    pub longest_turn: u32,
    /// The commands the engine refused.
    pub refusals: u64,
    /// The stalls: no seat had a command.
    pub stalls: u64,
    /// The turns past their bound.
    pub too_long: u64,
    /// The battles fought past `--battle-rounds` (at most one: it ends the game).
    #[serde(default)]
    pub long_battles: u64,
    /// The battles that ended past their 30th round: hidden ones, by the simulation (BAT-END-004).
    #[serde(default)]
    pub simulated: u64,
    /// With `--checked`, the commands that differed when asked again.
    pub unequal: u64,
    /// The first problem's description (its day, player and what), if any.
    pub first_problem: String,
    /// The computer's level-ups answered by the default (`AI-STUB-6`).
    pub level_ups_defaulted: u64,
    /// The errands dropped (`AI-STUB-28`).
    pub dropped: u64,
    /// The computer turns timed.
    pub timed_turns: u64,
    /// Their wall time summed, in milliseconds.
    pub turn_ms_total: f64,
    /// The longest one, in milliseconds.
    pub turn_ms_worst: f64,
    /// The longest one's day and player.
    pub worst_turn: String,
    /// The game's wall time, in seconds.
    pub game_s: f64,
    /// The state's hash at the end (`GameState::state_hash`), as `0x` and 16 hex digits.
    pub hash: String,
    /// The computer's other decisions answered by the default (`AI-STUB-6`), by the decision's
    /// kind (`h3_game::DecisionView`'s variant).
    pub decisions_defaulted: BTreeMap<String, u64>,
}

/// The faithful variant's name: a result's `variant` before E31 T6f2.
fn faithful() -> String {
    String::from(super::variant_name(Variant::Faithful))
}

/// One game of a sweep: its map, profile and difficulty.
#[derive(Debug, Clone)]
struct Job {
    map: PathBuf,
    profile: usize,
    difficulty: u8,
    /// Its result's file.
    path: PathBuf,
}

/// What a run did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SweepReport {
    /// The games played now.
    pub played: usize,
    /// The games skipped: their result was there.
    pub skipped: usize,
}

/// A worker's word to the run.
enum Word {
    Started(usize),
    Done(usize, Box<GameResult>),
}

/// Plays the games of `options` that have no result yet.
///
/// # Errors
///
/// A profile that does not compile, a folder or file that cannot be written, or a game that hung
/// (the run then ends with its other games unfinished).
pub fn run(options: &SweepOptions) -> Result<SweepReport, String> {
    let variant = super::variant_name(options.variant);
    if let Some(other) = (results(&options.out)?.iter()).find(|result| result.variant != variant) {
        return Err(format!(
            "{} holds the {} variant's games ({} {} d{}): sweep the {variant} one into another \
             folder",
            options.out.display(),
            other.variant,
            other.map,
            other.profile,
            other.difficulty
        ));
    }
    let rules = (options.profiles.iter())
        .map(|profile| super::census::original_rules_of(profile).map(Arc::new))
        .collect::<Result<Vec<_>, _>>()?;
    let mut jobs = Vec::new();
    let mut report = SweepReport::default();
    for (profile, name) in options.profiles.iter().enumerate() {
        for &difficulty in &options.difficulties {
            let dir = (options.out.join(name.replace(':', "-"))).join(format!("d{difficulty}"));
            fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            for map in &options.maps {
                let file = map.file_name().map(|n| n.to_string_lossy().into_owned());
                let path = dir.join(format!("{}.toml", file.unwrap_or_default()));
                if path.exists() {
                    report.skipped += 1;
                    continue;
                }
                jobs.push(Job {
                    map: map.clone(),
                    profile,
                    difficulty,
                    path,
                });
            }
        }
    }
    let jobs = Arc::new(jobs);
    let next = Arc::new(AtomicUsize::new(0));
    let (to_run, words) = mpsc::channel();
    for _ in 0..options.threads.max(1) {
        let (jobs, next, rules, to_run) = (
            Arc::clone(&jobs),
            Arc::clone(&next),
            rules.clone(),
            to_run.clone(),
        );
        let options = options.clone();
        thread::spawn(move || {
            loop {
                let index = next.fetch_add(1, Ordering::Relaxed);
                let Some(job) = jobs.get(index) else {
                    break;
                };
                if to_run.send(Word::Started(index)).is_err() {
                    break;
                }
                let result = start_and_play(job, &rules[job.profile], &options);
                if to_run.send(Word::Done(index, Box::new(result))).is_err() {
                    break;
                }
            }
        });
    }
    drop(to_run);
    let mut running = BTreeMap::new();
    let hang = Duration::from_secs(options.hang_s);
    loop {
        match words.recv_timeout(Duration::from_secs(1)) {
            Ok(Word::Started(index)) => {
                running.insert(index, Instant::now());
            }
            Ok(Word::Done(index, result)) => {
                running.remove(&index);
                let job = &jobs[index];
                write_result(&job.path, &result)?;
                report.played += 1;
                eprintln!(
                    "sweep: {} {} d{}: {:?}, day {}, {} turns, mean turn {:.1} ms ({}/{})",
                    result.map,
                    result.profile,
                    result.difficulty,
                    result.outcome,
                    result.day,
                    result.turns,
                    mean_ms(&result),
                    report.played,
                    jobs.len()
                );
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
        if let Some((&index, _)) = running.iter().find(|(_, at)| at.elapsed() > hang) {
            let job = &jobs[index];
            let mut result = unplayed(job, &options.profiles[job.profile], options);
            result.outcome = Outcome::Hung;
            result.note = format!("still playing after {} s", options.hang_s);
            write_result(&job.path, &result)?;
            return Err(format!(
                "{}: hung (recorded; run again to go on with the other games)",
                job.path.display()
            ));
        }
    }
    Ok(report)
}

/// The game of `job` played after its marker, or recorded `lost` when it was started twice
/// already; a panic recorded as the game's result.
fn start_and_play(job: &Job, rules: &GameRuleset, options: &SweepOptions) -> GameResult {
    let profile = &options.profiles[job.profile];
    let marker = marker(&job.path);
    let starts: u32 = (fs::read_to_string(&marker).ok())
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0);
    if starts >= 2 {
        let mut result = unplayed(job, profile, options);
        result.outcome = Outcome::Lost;
        result.note = format!("started {starts} times without a result");
        return result;
    }
    if let Err(e) = fs::write(&marker, format!("{}\n", starts + 1)) {
        let mut result = unplayed(job, profile, options);
        result.outcome = Outcome::Unplayable;
        result.note = format!("{}: {e}", marker.display());
        return result;
    }
    let played = catch_unwind(AssertUnwindSafe(|| play_job(job, rules, options)));
    played.unwrap_or_else(|panic| {
        let message = (panic.downcast_ref::<String>().cloned())
            .or_else(|| panic.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_default();
        let mut result = unplayed(job, profile, options);
        result.outcome = Outcome::Panicked;
        result.note = message;
        result
    })
}

/// A game's marker, beside its result's file.
fn marker(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".started");
    PathBuf::from(name)
}

/// `result` written whole as `path` (a temporary file renamed), its marker removed.
fn write_result(path: &Path, result: &GameResult) -> Result<(), String> {
    let text = toml::to_string(result).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, text).map_err(|e| format!("{}: {e}", path.display()))?;
    fs::rename(&temporary, path).map_err(|e| format!("{}: {e}", path.display()))?;
    // A marker left behind only makes the next run count one start more.
    let _ = fs::remove_file(marker(path));
    Ok(())
}

/// The result of `job`'s game before it plays: its identity, nothing counted.
fn unplayed(job: &Job, profile: &str, options: &SweepOptions) -> GameResult {
    let map = job
        .map
        .file_name()
        .map(|n| n.to_string_lossy().into_owned());
    GameResult {
        map: map.unwrap_or_default(),
        profile: profile.to_owned(),
        difficulty: job.difficulty,
        seed: options.seed + u64::from(job.difficulty),
        variant: String::from(super::variant_name(options.variant)),
        days: options.days,
        size: 0,
        players: 0,
        outcome: Outcome::Unplayable,
        note: String::new(),
        day: 0,
        turns: 0,
        commands: 0,
        answers: 0,
        battle_commands: 0,
        longest_turn: 0,
        refusals: 0,
        stalls: 0,
        too_long: 0,
        long_battles: 0,
        simulated: 0,
        unequal: 0,
        first_problem: String::new(),
        level_ups_defaulted: 0,
        dropped: 0,
        timed_turns: 0,
        turn_ms_total: 0.0,
        turn_ms_worst: 0.0,
        worst_turn: String::new(),
        game_s: 0.0,
        hash: String::new(),
        decisions_defaulted: BTreeMap::new(),
    }
}

/// `job`'s game: its map imported under `rules` at its difficulty, then played.
fn play_job(job: &Job, rules: &GameRuleset, options: &SweepOptions) -> GameResult {
    let mut result = unplayed(job, &options.profiles[job.profile], options);
    let setup = fs::read(&job.map)
        .map_err(|e| format!("{}: {e}", job.map.display()))
        .and_then(|bytes| {
            let raw = h3_map::read(&bytes, &h3_map::Limits::default())
                .map_err(|e| format!("read: {e}"))?;
            let mut setup = h3_map::import(&raw, rules).map_err(|e| format!("import: {e}"))?;
            setup.difficulty = job.difficulty;
            computers(&mut setup);
            Ok(setup)
        });
    match setup {
        Ok(setup) => play(rules, &setup, options, &mut result),
        Err(note) => result.note = note,
    }
    result
}

/// Every colour of `setup` the computer's (E31 T5f1, AI-Q66): the import counts a colour a human
/// may play as human (GAM-BAT-010), but the sweep's computer plays them all, so its game reads
/// every player as a computer: its battles with no human side are hidden (GAM-BAT-016, ended by
/// the simulation past their 30th round, BAT-END-004), and the rules only a human's colour meets
/// (the special loss conditions, the estimate's human factor, the battle's let-offs) stay off.
pub fn computers(setup: &mut GameSetup) {
    for player in &mut setup.players {
        player.human = false;
    }
}

/// The game of `setup` played under `rules` to the day limit, counted into `result`.
fn play(rules: &GameRuleset, setup: &GameSetup, options: &SweepOptions, result: &mut GameResult) {
    let began = Instant::now();
    result.size = setup.map.width;
    // E10 T4 (decisions 26, 27): the sweep checks the computer's commands to its day limit, not
    // the game's end (a map whose players start without a town would end on day 7).
    let mut state = match GameState::new(rules, setup, result.seed) {
        Ok(state) => state.endless(),
        Err(e) => {
            result.note = format!("build: {e:?}");
            return;
        }
    };
    result.players = u8::try_from(state.players()).unwrap_or(u8::MAX);
    result.outcome = Outcome::Played;
    let mut game = Game {
        host: Host::every(result.seed, state.players(), options.variant),
        turns: vec![(0, 0); state.players()],
        clock: None,
        forced: None,
        ends: Ends::default(),
    };
    while state.day() <= options.days {
        if !game.step(&mut state, rules, options, result) {
            if result.outcome == Outcome::Played {
                result.outcome = Outcome::Stuck;
            }
            break;
        }
    }
    result.day = state.day();
    result.simulated = game.ends.simulated;
    result.hash = format!("{:#018x}", state.state_hash());
    result.game_s = began.elapsed().as_secs_f64();
}

/// A game in play: its host, each player's frame commands in its turn with the turn's bound, the
/// running turn's clock, a turn past its bound.
struct Game {
    host: Host,
    turns: Vec<(u32, u32)>,
    clock: Option<(PlayerId, Instant)>,
    forced: Option<PlayerId>,
    ends: Ends,
}

/// The game's sink: it keeps nothing but the battles that ended past their 30th round.
#[derive(Debug, Default)]
struct Ends {
    simulated: u64,
}

impl Sink for Ends {
    const RECORDS: bool = false;

    fn emit(&mut self, _: GameEvent) {}

    fn battle_ended(&mut self, battle: &OpenBattle) {
        if battle.state().round() > h3_battle::HIDDEN_ROUNDS {
            self.simulated += 1;
        }
    }
}

impl Game {
    /// One command applied: the host's, or the system's fallback, each counted into `result`.
    /// Whether the game goes on.
    fn step(
        &mut self,
        state: &mut GameState,
        rules: &GameRuleset,
        options: &SweepOptions,
        result: &mut GameResult,
    ) -> bool {
        let day = state.day();
        if self.clock.is_none() {
            self.clock = acting(state).map(|player| (player, Instant::now()));
        }
        if let Some(player) = self.forced {
            return self.system(state, rules, player, result);
        }
        let copy = options.checked.then(|| self.host.clone());
        let Some((actor, command)) = self.host.next(state, rules) else {
            result.stalls += 1;
            let player = state.waiting_for().or_else(|| acting(state));
            problem(result, day, player, "a stall");
            return player.is_some_and(|player| self.system(state, rules, player, result));
        };
        if let Some(mut copy) = copy {
            let again = copy.next(state, rules);
            if again.as_ref() != Some(&(actor, command.clone())) || copy != self.host {
                result.unequal += 1;
                problem(
                    result,
                    day,
                    actor_player(actor),
                    "a command asked again differed",
                );
            }
        }
        self.census(state, rules, actor, result);
        if matches!(command, GameCommand::Battle(_))
            && let Some(round) = battle_round(state)
            && round > options.battle_rounds
        {
            result.long_battles += 1;
            result.outcome = Outcome::Endless;
            let what = format!("a battle past its bound (round {round})");
            problem(result, day, actor_player(actor), &what);
            return false;
        }
        if let Actor::Player(player) = actor
            && !matches!(command, GameCommand::Battle(_) | GameCommand::Answer(_))
        {
            let (count, bound) = &mut self.turns[player.index()];
            if *count == 0 {
                *bound = turn_bound(state, player);
            }
            *count += 1;
            if *count > *bound {
                result.too_long += 1;
                problem(result, day, Some(player), "a turn past its bound");
                self.forced = Some(player);
                return self.system(state, rules, player, result);
            }
            result.longest_turn = result.longest_turn.max(*count);
        }
        match apply(state, rules, actor, command.clone(), &mut self.ends) {
            Ok(_) => {
                self.applied(day, actor, &command, result);
                true
            }
            Err(error) => {
                result.refusals += 1;
                let what = format!("{command:?} refused: {error:?}");
                problem(result, day, actor_player(actor), &what);
                match (actor, command) {
                    (_, GameCommand::Battle(_)) | (Actor::System, _) => false,
                    (Actor::Player(player), _) => self.system(state, rules, player, result),
                }
            }
        }
    }

    /// The system's step for `player` (`h3_game::SystemCommand`): its open decision's default
    /// answer, else its turn's end. Whether the engine took it.
    fn system(
        &mut self,
        state: &mut GameState,
        rules: &GameRuleset,
        player: PlayerId,
        result: &mut GameResult,
    ) -> bool {
        let open = state.waiting_for() == Some(player) || state.has_decision(player);
        let command = GameCommand::System(if open {
            SystemCommand::Answer { player }
        } else {
            SystemCommand::EndTurn { player }
        });
        let day = state.day();
        let taken = apply(state, rules, Actor::System, command.clone(), &mut self.ends).is_ok();
        if taken {
            self.applied(day, Actor::System, &command, result);
        } else {
            problem(
                result,
                state.day(),
                Some(player),
                "the system's step refused",
            );
        }
        taken
    }

    /// The counts of a command applied on `day`: a battle's, an answer, a turn's end (its clock
    /// read).
    fn applied(&mut self, day: u32, actor: Actor, command: &GameCommand, result: &mut GameResult) {
        result.commands += 1;
        let ended = match (actor, command) {
            (_, GameCommand::Battle(_)) => {
                result.battle_commands += 1;
                None
            }
            (_, GameCommand::Answer(_) | GameCommand::System(SystemCommand::Answer { .. })) => {
                result.answers += 1;
                None
            }
            (Actor::Player(player), GameCommand::EndTurn) => Some(player),
            (_, GameCommand::System(SystemCommand::EndTurn { player })) => Some(*player),
            _ => None,
        };
        let Some(player) = ended else {
            return;
        };
        result.turns += 1;
        self.turns[player.index()].0 = 0;
        if self.forced == Some(player) {
            self.forced = None;
        }
        if let Some((timed, at)) = self.clock.take() {
            let ms = at.elapsed().as_secs_f64() * 1000.0;
            result.timed_turns += 1;
            result.turn_ms_total += ms;
            if ms > result.turn_ms_worst {
                result.turn_ms_worst = ms;
                result.worst_turn = format!("day {day}, player {}", timed.raw());
            }
        }
    }

    /// The census of every hosted player's fallbacks since the last command, into `result`: a
    /// default of `actor`'s by its open decision's kind.
    fn census(
        &mut self,
        state: &GameState,
        rules: &GameRuleset,
        actor: Actor,
        result: &mut GameResult,
    ) {
        for index in 0..=u8::MAX {
            let player = PlayerId::new(index);
            let Some(census) = self.host.take_census(player) else {
                break;
            };
            if census == Census::default() {
                continue;
            }
            result.level_ups_defaulted += u64::from(census.level_ups);
            result.dropped += u64::from(census.dropped);
            if census.decisions > 0 {
                let kind = if actor == Actor::Player(player) {
                    decision_kind(state, rules, player)
                } else {
                    String::from("another player's")
                };
                *result.decisions_defaulted.entry(kind).or_default() += u64::from(census.decisions);
            }
        }
    }
}

/// The round of the battle open in `state`, if one (each battle has an owner: the visitor's).
fn battle_round(state: &GameState) -> Option<u16> {
    (0..=u8::MAX)
        .take(state.players())
        .find_map(|index| state.battle(PlayerId::new(index)))
        .map(|battle| battle.state().round())
}

/// The player that acts now, if one (sequential play: the first in id order).
fn acting(state: &GameState) -> Option<PlayerId> {
    (0..=u8::MAX)
        .take(state.players())
        .map(PlayerId::new)
        .find(|player| state.is_acting(*player))
}

/// The player an actor is, if one.
const fn actor_player(actor: Actor) -> Option<PlayerId> {
    match actor {
        Actor::Player(player) => Some(player),
        Actor::System => None,
    }
}

/// `what` on `day` for `player` kept as the game's first problem, if it has none yet.
fn problem(result: &mut GameResult, day: u32, player: Option<PlayerId>, what: &str) {
    if result.first_problem.is_empty() {
        let player = player.map_or_else(|| String::from("the system"), |p| p.raw().to_string());
        result.first_problem = format!("day {day}, player {player}: {what}");
    }
}

/// The kind of `player`'s open decision: its view's variant (`h3_game::decision`), `none` without
/// one.
fn decision_kind(state: &GameState, rules: &GameRuleset, player: PlayerId) -> String {
    h3_game::decision(state, rules, player).map_or_else(
        || String::from("none"),
        |view| {
            let text = format!("{view:?}");
            text.chars()
                .take_while(char::is_ascii_alphanumeric)
                .collect()
        },
    )
}

/// A result's mean computer turn in milliseconds (0 without one).
fn mean_ms(result: &GameResult) -> f64 {
    if result.timed_turns == 0 {
        0.0
    } else {
        result.turn_ms_total / result.timed_turns as f64
    }
}

/// The results under `out`, every profile's and difficulty's, in path order.
///
/// # Errors
///
/// A result file that cannot be read or does not parse.
pub fn results(out: &Path) -> Result<Vec<GameResult>, String> {
    let mut files = Vec::new();
    let mut folders = vec![out.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };
        for path in entries.flatten().map(|e| e.path()) {
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "toml") {
                files.push(path);
            }
        }
    }
    files.sort();
    (files.iter())
        .map(|path| {
            let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
            toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
        })
        .collect()
}

/// A group's sums for the summary.
#[derive(Debug, Clone, Default)]
struct Sums {
    games: u64,
    not_played: u64,
    problems: u64,
    level_ups: u64,
    decisions: u64,
    dropped: u64,
    simulated: u64,
    turns: u64,
    ms: f64,
    worst: f64,
    worst_at: String,
    size: u16,
    players: u8,
}

impl Sums {
    fn add(&mut self, result: &GameResult) {
        self.games += 1;
        self.not_played += u64::from(result.outcome != Outcome::Played);
        self.problems += result.refusals
            + result.stalls
            + result.too_long
            + result.long_battles
            + result.unequal;
        self.level_ups += result.level_ups_defaulted;
        self.decisions += result.decisions_defaulted.values().sum::<u64>();
        self.dropped += result.dropped;
        self.simulated += result.simulated;
        self.turns += result.timed_turns;
        self.ms += result.turn_ms_total;
        if result.turn_ms_worst > self.worst {
            self.worst = result.turn_ms_worst;
            self.worst_at = format!(
                "{} {} d{}, {}",
                result.map, result.profile, result.difficulty, result.worst_turn
            );
        }
        self.size = self.size.max(result.size);
        self.players = self.players.max(result.players);
    }

    fn mean(&self) -> f64 {
        if self.turns == 0 {
            0.0
        } else {
            self.ms / self.turns as f64
        }
    }
}

/// The summary of `results` as Markdown: its variants (E31 T6f2), the totals, the problems' and
/// defaults' first lines, the turn times by map size, then by map.
pub fn summary(results: &[GameResult]) -> String {
    let mut total = Sums::default();
    let mut outcomes: BTreeMap<Outcome, u64> = BTreeMap::new();
    let mut kinds: BTreeMap<&str, u64> = BTreeMap::new();
    let mut by_map: BTreeMap<&str, Sums> = BTreeMap::new();
    let mut by_size: BTreeMap<u16, Sums> = BTreeMap::new();
    for result in results {
        total.add(result);
        *outcomes.entry(result.outcome).or_default() += 1;
        for (kind, n) in &result.decisions_defaulted {
            *kinds.entry(kind).or_default() += n;
        }
        by_map.entry(&result.map).or_default().add(result);
        if result.size > 0 {
            by_size.entry(result.size).or_default().add(result);
        }
    }
    let mut variants: Vec<&str> = results.iter().map(|r| r.variant.as_str()).collect();
    variants.sort_unstable();
    variants.dedup();
    let mut text = format!(
        "# The computer player's sweep (`h3 ai sweep`, {})\n\n",
        if variants.is_empty() {
            String::from("no games")
        } else {
            format!("the {} variant", variants.join(" and "))
        }
    );
    let outcomes: Vec<String> = (outcomes.iter())
        .map(|(outcome, n)| format!("{outcome:?} {n}"))
        .collect();
    let _ = writeln!(
        text,
        "{} games ({}); problems {} (refusals, stalls, turns past the bound, battles past theirs, \
         unequal); defaults: \
         level-ups {}, decisions {}; errands dropped {}; battles ended by the simulation {}; {} \
         computer turns, mean {:.1} ms, worst {:.1} ms ({}).\n",
        total.games,
        outcomes.join(", "),
        total.problems,
        total.level_ups,
        total.decisions,
        total.dropped,
        total.simulated,
        total.turns,
        total.mean(),
        total.worst,
        total.worst_at
    );
    if !kinds.is_empty() {
        let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
        let _ = writeln!(
            text,
            "Decisions left to the default: {}.\n",
            kinds.join(", ")
        );
    }
    let problems: Vec<&GameResult> = (results.iter())
        .filter(|r| r.outcome != Outcome::Played || !r.first_problem.is_empty())
        .collect();
    if !problems.is_empty() {
        text.push_str("## Games with a problem\n\n| map | profile | d | outcome | first problem / note |\n|---|---|---|---|---|\n");
        for r in problems {
            let what = if r.first_problem.is_empty() {
                &r.note
            } else {
                &r.first_problem
            };
            let _ = writeln!(
                text,
                "| {} | {} | {} | {:?} | {} |",
                r.map,
                r.profile,
                r.difficulty,
                r.outcome,
                what.replace('|', "/")
            );
        }
        text.push('\n');
    }
    text.push_str("## Computer turns by map size\n\n| size | games | turns | mean ms | worst ms | worst at |\n|---|---|---|---|---|---|\n");
    for (size, sums) in &by_size {
        let _ = writeln!(
            text,
            "| {size} | {} | {} | {:.1} | {:.1} | {} |",
            sums.games,
            sums.turns,
            sums.mean(),
            sums.worst,
            sums.worst_at
        );
    }
    text.push_str("\n## By map\n\n| map | size | players | games | not played | problems | level-ups def. | decisions def. | dropped | mean ms | worst ms |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for (map, sums) in &by_map {
        let _ = writeln!(
            text,
            "| {map} | {} | {} | {} | {} | {} | {} | {} | {} | {:.1} | {:.1} |",
            sums.size,
            sums.players,
            sums.games,
            sums.not_played,
            sums.problems,
            sums.level_ups,
            sums.decisions,
            sums.dropped,
            sums.mean(),
            sums.worst
        );
    }
    text
}

/// The map files among `paths`: a file as given, a folder's `.h3m` and `.tut` files (not its
/// subfolders), each folder's sorted by name.
///
/// # Errors
///
/// A path that cannot be read.
pub fn map_files(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for path in paths {
        if path.is_dir() {
            let entries = fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut found: Vec<PathBuf> = (entries.flatten().map(|e| e.path()))
                .filter(|p| {
                    p.is_file()
                        && p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                            e.eq_ignore_ascii_case("h3m") || e.eq_ignore_ascii_case("tut")
                        })
                })
                .collect();
            found.sort();
            files.extend(found);
        } else if path.is_file() {
            files.push(path.clone());
        } else {
            return Err(format!("{}: no such file or folder", path.display()));
        }
    }
    Ok(files)
}
