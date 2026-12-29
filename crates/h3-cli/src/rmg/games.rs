//! `h3 rmg games` (E30 increment 7, the pilot): games on generated maps for two players, both the fair
//! computer player, to see how even the maps' starts are in play and whether the balance measure
//! (RMG-AIM-020 to -028) says so.
//!
//! **The maps.** `--maps` of them by each of `--generators`, from map seed `--seed` on. A generator is
//! `original`, a preset (`sod:default`), or a preset with its redraws and recounts behind a slash
//! (`sod:default/0+0`). The seed names the map: it is the generator's, so its first draw, the template,
//! is the same by every generator, and unless `--levels` and `--water` say otherwise its parity the
//! levels and its half's remainder by three the water (none, normal, islands). Two players, none for the
//! computer alone, the SoD format, normal monsters.
//!
//! **The games.** `--games` *pairs* a map, each of a game seed no other pair of any map has ([`game_seed`]: with
//! one for all maps the players' heroes and taverns are the same on every map, and their luck looks like
//! a colour's or a start's advantage): once as the map is and once
//! with the two colours swapped in the file, so that each start moves first once. Every colour is a
//! computer's (`h3_sim::computer::Host::every`, the fair variant) at `--difficulty`, to the game's own
//! end or the day limit, a draw. A start's score in a game is 1, a half for a draw, or 0.
//!
//! **The control.** With `--twin first` each map, of one level, is first made one that is the same for both
//! its starts (`twin`): start 0 is level 0's. `last` names level 1's objects first in the file. Its generator is
//! named `twin:` or `twin-last:` before the generator's name.
//!
//! **What is kept.** A file a pair, `<out>/<generator>/<size>-<map seed>-g<game>.toml`: the map's
//! settings, template and balance as the default judges it, what each start gets, and per game its winner by start, its
//! end, day and seconds, and what each start held after some weeks ([`Held`]). Resumable
//! (`crate::ai::games`). `--rows <folder>` prints a tab-separated line a game of all its files, `--summary
//! <folder>` what they say ([`summary`]). `--judge <folder>,…` holds the verdict's games to its goals
//! (the module `verdict`).

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

use h3_adventure::army_value;
use h3_content::Ruleset;
use h3_contracts::PlayerId;
use h3_game::computer::POLICY_VERSION;
use h3_game::{Actor, GameCommand, GameRuleset, GameState, NoopSink, SystemCommand, apply};
use h3_kernel::StateHasher;
use h3_map::RawMap;
use h3_map::model::Body;
use h3_rmg::{BalanceMeasure, Fairness, MapSize, NoTrace, RmgRuleset, Water};
use h3_sim::computer::{Host, Variant, turn_bound};
use serde::{Deserialize, Serialize};

use super::objective::ObjectiveOptions;
use super::twin::twin;
use super::{
    Args, GenerateOptions, compile, generate_map, pack_texts, resolved, verdict, water_text,
};
use crate::ai::games::{self, Games};
use crate::ai::sweep::{Outcome, computers};

/// The days whose start is looked at ([`Held`]): after one, two, three, four, six, eight and twelve
/// weeks.
const LOOKS: [u32; 7] = [8, 15, 22, 29, 43, 57, 85];

/// A battle's last round: a command in a later one ends its game without a score, as the sweep's.
const BATTLE_ROUNDS: u16 = 100;

/// What `h3 rmg games` plays.
#[derive(Debug, Clone)]
pub struct GamesOptions {
    /// The map's options; its seed the first map's.
    pub generate: GenerateOptions,
    /// Whether the levels go by the map seed.
    pub levels_by_seed: bool,
    /// Whether the water goes by the map seed.
    pub water_by_seed: bool,
    /// Whether both starts of a map get one town type, by the map seed, in place of the draw's two.
    pub same_town: bool,
    /// Whether each map is made one that is the same for both starts ([`twin()`]), and then whether its
    /// second level's objects come first.
    pub twin: Option<bool>,
    /// The generators, as named.
    pub generators: Vec<String>,
    /// How many maps by each.
    pub maps: u32,
    /// How many pairs of games a map.
    pub games: u32,
    /// The first pair's number, so that a later run may add others.
    pub first_game: u32,
    /// The day limit.
    pub days: u32,
    /// The difficulty, 0 to 4.
    pub difficulty: u8,
    /// The pairs played at once.
    pub threads: usize,
    /// A pair playing longer than this many seconds is `hung` and ends the run.
    pub hang_s: u64,
    /// The results' folder.
    pub out: PathBuf,
}

/// What the balance measure says of a map (RMG-AIM-020 to -028).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Judged {
    /// The total and the seven scores, in ten-thousandths.
    pub total: u32,
    pub scores: [u32; 7],
    /// Per start, the lower colour's first: treasure, mines, towns, wood and ore, the first enemy's
    /// time.
    pub starts: Vec<[u64; 5]>,
}

/// What each start's player holds as a day begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    /// The day.
    pub day: u32,
    /// Its armies' value, its heroes' and its towns'.
    pub army: [u64; 2],
    /// Its towns.
    pub towns: [u32; 2],
    /// What else it owns: mines and dwellings.
    pub places: [u32; 2],
    /// Its heroes' experience.
    pub experience: [u64; 2],
}

/// One game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Played {
    /// Whether the colours were swapped.
    pub swapped: bool,
    /// How it ended.
    pub outcome: Outcome,
    /// The commands refused and the stalls, each fallen back from by the system's step, as the server's
    /// host and `h3 ai sweep` do.
    #[serde(default)]
    pub problems: u32,
    /// The first of them, or why it did not play out.
    pub note: String,
    /// The winner's start: 0 the lower colour's of the map as made, 1 the other's.
    pub winner: Option<u8>,
    /// Whether each start's player still stood at the end.
    pub standing: [bool; 2],
    /// The day it stopped on.
    pub day: u32,
    /// The commands applied.
    pub commands: u64,
    /// Its wall time in seconds.
    pub seconds: f64,
    /// What each start held.
    pub held: Vec<Held>,
}

/// A map's pair of games: a result file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pair {
    pub generator: String,
    pub size: String,
    pub levels: u8,
    pub water: String,
    /// Empty when no map was made.
    pub template: String,
    pub seed: u32,
    pub game: u32,
    /// The games' seed, [`game_seed`]'s.
    #[serde(default)]
    pub game_seed: u64,
    pub profile: String,
    pub difficulty: u8,
    pub days: u32,
    /// The computer player's `POLICY_VERSION`.
    pub policy: u32,
    /// What made the map and played the games ([`build`]).
    #[serde(default)]
    pub build: String,
    /// Whether the generator gave no map for two players of the seed (the original's draw leaves a start
    /// without its town now and then), so that no game of it can be played.
    #[serde(default)]
    pub unfit: bool,
    /// Why the pair was not played, if it was not.
    pub note: String,
    /// How long the map took, in seconds.
    pub generation: f64,
    /// The town type of each start, the lower colour's first.
    pub factions: Vec<u32>,
    pub judged: Option<Judged>,
    pub games: Vec<Played>,
}

struct Job {
    generator: usize,
    seed: u32,
    game: u32,
    path: PathBuf,
}

struct Run {
    options: GamesOptions,
    objectives: Vec<Option<ObjectiveOptions>>,
    /// The generator's packs.
    packs: (Ruleset, RmgRuleset),
    rules: GameRuleset,
    jobs: Vec<Job>,
    build: String,
}

/// The generator `name` asks for: none the original's.
fn generator(name: &str) -> Result<Option<ObjectiveOptions>, String> {
    if name == "original" {
        return Ok(None);
    }
    let (preset, tries) = match name.split_once('/') {
        Some((preset, tries)) => (preset, Some(tries)),
        None => (name, None),
    };
    let mut options = vec![("preset".to_owned(), preset.to_owned())];
    if let Some(tries) = tries {
        let (redraws, recounts) = (tries.split_once('+'))
            .ok_or_else(|| format!("--generators {name}: not redraws+recounts"))?;
        options.push(("redraws".to_owned(), redraws.to_owned()));
        options.push(("recounts".to_owned(), recounts.to_owned()));
    }
    ObjectiveOptions::parse(&Args { options })
}

/// The seed of the pair `game` of the map of seed `map`, one of its own while a map has fewer than 1 000.
pub(super) const fn game_seed(map: u32, game: u32) -> u64 {
    map as u64 * 1000 + game as u64
}

/// The levels, the water and the town type that the map seed `seed` names, where the options leave them to it.
pub(super) const fn by_seed(seed: u32) -> (u8, Water, u8) {
    let water = [Water::None, Water::Normal, Water::Islands][(seed / 2 % 3) as usize];
    ((1 + seed % 2) as u8, water, (seed / 6 % 9) as u8)
}

/// What makes the maps and plays the games, in a word: a hash of this program's file, and one of the texts it
/// reads of `options`' packs. Of two builds both the generator's and the computer player's versions may be the
/// same.
fn build(options: &GenerateOptions) -> Result<String, String> {
    static PROGRAM: OnceLock<Result<u64, String>> = OnceLock::new();
    let program = PROGRAM.get_or_init(|| {
        let path = std::env::current_exe().map_err(|e| format!("this program's file: {e}"))?;
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut hash = StateHasher::new();
        // Eight bytes at once: a program is long, and one that is not optimised slow.
        for word in bytes.chunks(8) {
            let mut whole = [0; 8];
            whole[..word.len()].copy_from_slice(word);
            hash.write_u64(u64::from_le_bytes(whole));
        }
        hash.write_len(bytes.len());
        Ok(hash.finish())
    });
    let mut packs = StateHasher::new();
    for name in ["rmg.toml", "rmg-look.toml", "rmg-presets.toml"] {
        for (core, text) in pack_texts(options, name)? {
            for text in [core, text] {
                packs.write_len(text.len());
                packs.write_bytes(text.as_bytes());
            }
        }
    }
    Ok(format!("{:016x}-{:016x}", program.clone()?, packs.finish()))
}

const fn size_text(size: MapSize) -> &'static str {
    match size {
        MapSize::Small => "s",
        MapSize::Medium => "m",
        MapSize::Large => "l",
        MapSize::ExtraLarge => "xl",
    }
}

impl GamesOptions {
    /// The name in the results of the generator `name`.
    fn label(&self, name: &str) -> String {
        match self.twin {
            None => name.to_owned(),
            Some(false) => format!("twin:{name}"),
            Some(true) => format!("twin-last:{name}"),
        }
    }

    /// The options of the map of `seed`.
    fn map(&self, seed: u32) -> GenerateOptions {
        let mut options = self.generate.clone();
        (options.seed, options.choices_seed) = (seed, seed);
        let (levels, water, town) = by_seed(seed);
        if self.levels_by_seed {
            options.choices.two_levels = levels == 2;
        }
        if self.water_by_seed {
            options.choices.water = water;
        }
        if self.same_town {
            options.choices.towns = [Some(town); 8];
        }
        options
    }
}

impl Run {
    fn blank(&self, job: &Job) -> Pair {
        let map = self.options.map(job.seed);
        Pair {
            generator: self.options.label(&self.options.generators[job.generator]),
            size: size_text(map.choices.size).to_owned(),
            levels: 1 + u8::from(map.choices.two_levels),
            water: water_text(map.choices.water).to_owned(),
            template: String::new(),
            seed: job.seed,
            game: job.game,
            game_seed: game_seed(job.seed, job.game),
            profile: map.profile,
            difficulty: self.options.difficulty,
            days: self.options.days,
            policy: POLICY_VERSION,
            build: self.build.clone(),
            unfit: false,
            note: String::new(),
            generation: 0.0,
            factions: Vec::new(),
            judged: None,
            games: Vec::new(),
        }
    }

    /// `job`'s map made and both its games played into `pair`.
    fn fill(&self, job: &Job, pair: &mut Pair) -> Result<(), String> {
        let options = self.options.map(job.seed);
        let began = Instant::now();
        let (core, part) = &self.packs;
        let objective = self.objectives[job.generator].as_ref();
        let settings = resolved(&options, objective, (core, part), 0)?;
        let map = generate_map(core, part, &settings, options.seed, &mut NoTrace).map_err(|e| {
            pair.unfit = true;
            super::objective::refusal(part, &e)
        })?;
        let bytes =
            h3_map::generated::write(&map, core, part).map_err(|e| format!("the writer: {e}"))?;
        pair.generation = began.elapsed().as_secs_f64();
        pair.template = map.template_name.replace('\n', " ");
        let fairness = Fairness::of(options.choices.size);
        let measure = BalanceMeasure::new(&map, &fairness);
        let mut starts = measure.starts.clone();
        starts.sort_by_key(|s| s.start.colour);
        pair.judged = Some(Judged {
            total: measure.total(&fairness.weights),
            scores: measure.scores,
            starts: (starts.iter())
                .map(|s| [s.treasure, s.mines, s.towns, s.basics, s.enemy])
                .collect(),
        });
        let mut raw =
            h3_map::parse(&bytes, &h3_map::Limits::default()).map_err(|e| format!("read: {e}"))?;
        if let Some(turned) = self.options.twin {
            raw = twin(&raw, job.seed as usize % 2, turned)?;
            pair.judged = None;
        }
        pair.factions = factions(&raw);
        let setup = h3_map::import(&raw, &self.rules).map_err(|e| format!("import: {e}"))?;
        if setup.players.len() != 2 {
            pair.unfit = true;
            return Err(format!("{} players", setup.players.len()));
        }
        for swapped in [false, true] {
            if swapped {
                swap_colours(&mut raw)?;
            }
            let game = self.play(&raw, pair.game_seed, swapped)?;
            pair.games.push(game);
        }
        Ok(())
    }

    fn play(&self, raw: &RawMap, seed: u64, swapped: bool) -> Result<Played, String> {
        let rules = &self.rules;
        let mut setup = h3_map::import(raw, rules).map_err(|e| format!("import: {e}"))?;
        setup.difficulty = self.options.difficulty;
        computers(&mut setup);
        let state = GameState::new(rules, &setup, seed).map_err(|e| format!("build: {e:?}"))?;
        Ok(play_out(rules, state, seed, swapped, self.options.days))
    }
}

/// The type of the first town each colour of `raw` owns, in colour order (a generated start has one).
fn factions(raw: &RawMap) -> Vec<u32> {
    let towns: Vec<(u8, u32)> = (raw.objects.iter())
        .filter_map(|object| match &object.body {
            Body::Town(town) => {
                Some((town.owner, raw.templates[object.template as usize].subclass))
            }
            _ => None,
        })
        .collect();
    (0..8)
        .filter_map(|colour| towns.iter().find(|t| t.0 == colour).map(|t| t.1))
        .collect()
}

/// The two colours of `raw` swapped: their entries in the header, with the main towns, and whatever they own on
/// the map. A generated map has no teams, no hero of a colour's and no other place that names a colour.
pub(super) fn swap_colours(raw: &mut RawMap) -> Result<(), String> {
    let played: Vec<usize> = (0..8)
        .filter(|&c| raw.players[c].details.is_some())
        .collect();
    let [a, b] = played[..] else {
        return Err(format!("{} colours", played.len()));
    };
    raw.players.swap(a, b);
    let other = |owner: u32| match owner as usize {
        o if o == a => b as u32,
        o if o == b => a as u32,
        _ => owner,
    };
    for object in &mut raw.objects {
        match &mut object.body {
            Body::Town(town) => town.owner = other(town.owner.into()) as u8,
            Body::Mine { owner } | Body::Owned { owner } | Body::Garrison { owner, .. } => {
                *owner = other(*owner);
            }
            _ => {}
        }
    }
    Ok(())
}

/// `state` played by the fair variant on every seat to its end or past `days`. A refused battle command,
/// or a step of the system's refused too, ends it, `stuck`.
fn play_out(
    rules: &GameRuleset,
    mut state: GameState,
    seed: u64,
    swapped: bool,
    days: u32,
) -> Played {
    let began = Instant::now();
    let mut host = Host::every(seed, state.players(), Variant::Fair);
    let mut game = Played {
        swapped,
        outcome: Outcome::Played,
        problems: 0,
        note: String::new(),
        winner: None,
        standing: [true; 2],
        day: 0,
        commands: 0,
        seconds: 0.0,
        held: Vec::new(),
    };
    let mut looks = LOOKS.iter().peekable();
    // The acting player's commands this turn, and the most they may be.
    let mut turn = (0, 0);
    let stopped = loop {
        if state.is_over() || state.day() > days {
            break None;
        }
        if looks.next_if(|&&day| day <= state.day()).is_some() {
            game.held.push(held(rules, &state, swapped));
        }
        let Some((actor, command)) = host.next(&state, rules) else {
            game.problem(state.day(), "a stall");
            if fall_back(&mut state, rules, None) {
                turn.0 = 0;
                continue;
            }
            break Some((Outcome::Stuck, "a stall".to_owned()));
        };
        if matches!(command, GameCommand::Battle(_)) {
            let mut battles = (0..2).filter_map(|p| state.battle(PlayerId::new(p)));
            if battles.any(|battle| battle.state().round() > BATTLE_ROUNDS) {
                break Some((Outcome::Endless, "a battle past its bound".to_owned()));
            }
        } else if let (Actor::Player(player), false) = (actor, is_answer(&command)) {
            if turn.0 == 0 {
                turn.1 = turn_bound(&state, player);
            }
            turn.0 += 1;
            if turn.0 > turn.1 {
                break Some((Outcome::Stuck, "a turn past its bound".to_owned()));
            }
            if command == GameCommand::EndTurn {
                turn.0 = 0;
            }
        }
        if let Err(error) = apply(&mut state, rules, actor, command.clone(), &mut NoopSink) {
            let what = format!("{actor:?}: {command:?} refused: {error:?}");
            game.problem(state.day(), &what);
            let of = match (actor, &command) {
                (Actor::Player(player), c) if !matches!(c, GameCommand::Battle(_)) => Some(player),
                _ => break Some((Outcome::Stuck, what)),
            };
            if !fall_back(&mut state, rules, of) {
                break Some((Outcome::Stuck, what));
            }
            turn.0 = 0;
        }
        game.commands += 1;
    };
    if let Some((outcome, note)) = stopped {
        game.outcome = outcome;
        game.problem(state.day(), &note);
    }
    game.held.push(held(rules, &state, swapped));
    game.day = state.day();
    let start = |player: u8| if swapped { 1 - player } else { player };
    let winner = state.result().and_then(|end| end.winner);
    game.winner = winner
        .and_then(|team| (0..2).find(|&p| state.team(PlayerId::new(p)) == Some(team)))
        .map(start);
    game.standing = [0, 1].map(|s| state.defeated(PlayerId::new(start(s))).is_none());
    game.seconds = began.elapsed().as_secs_f64();
    game
}

impl Played {
    /// `what` counted, and kept if it is the first.
    fn problem(&mut self, day: u32, what: &str) {
        self.problems += 1;
        if self.note.is_empty() {
            self.note = format!("day {day}: {what}");
        }
    }
}

/// The system's step for `player`, else for whoever is to act: its open decision's default answer, else
/// its turn's end. Whether the game took it.
fn fall_back(state: &mut GameState, rules: &GameRuleset, player: Option<PlayerId>) -> bool {
    let mut acting = (0..2).map(PlayerId::new).filter(|&p| state.is_acting(p));
    let Some(player) = (player.or_else(|| state.waiting_for())).or_else(|| acting.next()) else {
        return false;
    };
    let step = if state.waiting_for() == Some(player) || state.has_decision(player) {
        SystemCommand::Answer { player }
    } else {
        SystemCommand::EndTurn { player }
    };
    let step = GameCommand::System(step);
    apply(state, rules, Actor::System, step, &mut NoopSink).is_ok()
}

const fn is_answer(command: &GameCommand) -> bool {
    matches!(
        command,
        GameCommand::Answer(_) | GameCommand::System(SystemCommand::Answer { .. })
    )
}

/// What each start's player holds in `state`.
fn held(rules: &GameRuleset, state: &GameState, swapped: bool) -> Held {
    let mut held = Held {
        day: state.day(),
        army: [0; 2],
        towns: [0; 2],
        places: [0; 2],
        experience: [0; 2],
    };
    let start = |player: PlayerId| player.index() ^ usize::from(swapped);
    let world = state.adventure();
    let core = rules.core();
    let inside = world.town_heroes().iter().map(|(_, hero)| hero);
    for hero in world.heroes().iter().chain(inside) {
        let of = start(hero.owner);
        held.army[of] += army_value(core, &hero.army);
        held.experience[of] += state.hero(hero.id).map_or(0, |h| h.experience.into());
    }
    let map = world.map();
    for &index in map.ownables() {
        let Some(owner) = world.owner(index) else {
            continue;
        };
        if map.town_id(index).is_some() {
            held.towns[start(owner)] += 1;
            held.army[start(owner)] += army_value(core, world.town_garrison(index).unwrap_or(&[]));
        } else {
            held.places[start(owner)] += 1;
        }
    }
    held
}

impl Games for Run {
    type Result = Pair;

    fn count(&self) -> usize {
        self.jobs.len()
    }

    fn path(&self, index: usize) -> &Path {
        &self.jobs[index].path
    }

    fn play(&self, index: usize) -> Pair {
        let job = &self.jobs[index];
        let mut pair = self.blank(job);
        if let Err(note) = self.fill(job, &mut pair) {
            pair.note = note;
        }
        pair
    }

    fn unplayed(&self, index: usize, outcome: Outcome, note: String) -> Pair {
        let mut pair = self.blank(&self.jobs[index]);
        pair.note = format!("{outcome:?}: {note}");
        pair
    }

    fn line(&self, pair: &Pair) -> String {
        let mut line = format!(
            "{} {}{} {} {} seed {} game {}: {}",
            pair.generator,
            pair.size,
            pair.levels,
            pair.water,
            pair.template,
            pair.seed,
            pair.game,
            pair.note
        );
        for game in &pair.games {
            let won = game.winner.map_or("nobody".to_owned(), |w| w.to_string());
            let _ = write!(line, " {won} on day {}, {:.1} s;", game.day, game.seconds);
        }
        line
    }
}

/// The command's own options beside `generate`'s.
const OPTIONS: [&str; 14] = [
    "summary",
    "judge",
    "generators",
    "same-town",
    "twin",
    "maps",
    "games",
    "first-game",
    "days",
    "difficulty",
    "threads",
    "hang-s",
    "rows",
    "out",
];

/// `h3 rmg games`: plays, or with `--rows <folder>`, `--summary <folder>` or `--judge <folder>,…` prints.
///
/// # Errors
///
/// A wrong option, [`run`]'s errors, a result that cannot be read, a sample that is not the goals'.
pub(super) fn main(args: &Args) -> Result<(), String> {
    let map = [
        "packs-dir",
        "packs",
        "profile",
        "seed",
        "size",
        "levels",
        "water",
    ];
    args.check(&[&OPTIONS[..], &map].concat())?;
    if let Some(folder) = args.get("rows") {
        print!("{}", rows(Path::new(folder))?);
        return Ok(());
    }
    if let Some(folder) = args.get("summary") {
        print!("{}", summary(&games::results(Path::new(folder))?));
        return Ok(());
    }
    if let Some(folders) = args.get("judge") {
        let mut found = Vec::new();
        for folder in folders.split(',') {
            let pairs: Vec<Pair> = games::results(Path::new(folder))?;
            if pairs.is_empty() {
                return Err(format!("{folder}: no games"));
            }
            found.extend(pairs);
        }
        print!("{}", verdict::judge(&found)?);
        return Ok(());
    }
    let mut generate = super::options(args)?;
    generate.choices.humans = [false; 8];
    generate.choices.players = Some(2);
    generate.choices.computers = Some(0);
    let options = GamesOptions {
        generate,
        levels_by_seed: args.get("levels").is_none(),
        water_by_seed: args.get("water").is_none(),
        same_town: args.number("same-town", false)?,
        twin: match args.get("twin") {
            None => None,
            Some("first") => Some(false),
            Some("last") => Some(true),
            Some(other) => return Err(format!("--twin {other}: first or last")),
        },
        generators: (args.get("generators").unwrap_or("original,sod:default"))
            .split(',')
            .map(str::to_owned)
            .collect(),
        maps: args.number("maps", 6)?,
        games: args.number("games", 1)?,
        first_game: args.number("first-game", 0)?,
        days: args.number("days", 112)?,
        difficulty: args.number("difficulty", 1)?,
        threads: args.number("threads", 2)?,
        hang_s: args.number("hang-s", 1800)?,
        out: PathBuf::from(args.get("out").ok_or("--out is required")?),
    };
    println!("games: {} pairs played", run(&options)?);
    Ok(())
}

/// Plays the pairs of `options` that have no result yet; gives how many it played.
///
/// # Errors
///
/// An unknown generator or preset, a profile that does not compile, a folder with games of another build, policy,
/// day limit or difficulty, a file that cannot be written, a pair that hung.
pub fn run(options: &GamesOptions) -> Result<usize, String> {
    let wrong = |p: &&Pair| {
        (p.policy, p.days, p.difficulty) != (POLICY_VERSION, options.days, options.difficulty)
    };
    let found = games::results::<Pair>(&options.out)?;
    if found
        .iter()
        .any(|p| p.game_seed != game_seed(p.seed, p.game))
    {
        let out = options.out.display();
        return Err(format!("{out} holds games of seeds the maps share"));
    }
    if let Some(p) = found.iter().find(wrong) {
        return Err(format!(
            "{} holds games of policy {} to day {} at difficulty {}",
            options.out.display(),
            p.policy,
            p.days,
            p.difficulty
        ));
    }
    let build = build(&options.generate)?;
    if let Some(p) = found.iter().find(|p| p.build != build) {
        return Err(format!(
            "{} holds games of the build `{}`, this is {build}: play on with the program and the packs that began",
            options.out.display(),
            p.build
        ));
    }
    let objectives = (options.generators.iter())
        .map(|name| generator(name))
        .collect::<Result<Vec<_>, _>>()?;
    let packs = compile(&options.generate)?;
    // An unknown preset or a wrong number is the command's error, not every pair's.
    let first = options.map(options.generate.seed);
    for objective in &objectives {
        resolved(&first, objective.as_ref(), (&packs.0, &packs.1), 0)?;
    }
    let size = size_text(options.generate.choices.size);
    let mut jobs = Vec::new();
    // Every generator's map of a seed before the next seed: a run stopped early compares the same maps.
    for game in (0..options.games).map(|g| options.first_game + g) {
        for k in 0..options.maps {
            let seed = options.generate.seed.wrapping_add(k);
            for (generator, name) in options.generators.iter().enumerate() {
                let dir = options
                    .out
                    .join(options.label(name).replace([':', '/'], "-"));
                std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
                let path = dir.join(format!("{size}-{seed:05}-g{game}.toml"));
                if !path.exists() {
                    jobs.push(Job {
                        generator,
                        seed,
                        game,
                        path,
                    });
                }
            }
        }
    }
    let rules = crate::ai::census::original_rules_of(&options.generate.profile)?;
    let run = Run {
        options: options.clone(),
        objectives,
        packs,
        rules,
        jobs,
        build,
    };
    games::run(run, options.threads, options.hang_s)
}

/// The results under `out` as tab-separated lines, a game each, with a heading. What the map says
/// comes first, then the game; the held days one after the other, `day:army/army:towns/towns:…`.
///
/// # Errors
///
/// A result that cannot be read.
pub fn rows(out: &Path) -> Result<String, String> {
    let mut text = String::from(
        "generator\tsize\tlevels\twater\ttemplate\tseed\tgame\tdifficulty\tlimit\tgeneration\ttotal\
         \tscores\tfactions\tstart0\tstart1\tswapped\toutcome\twinner\tstanding\tday\tcommands\tseconds\tproblems\theld\
         \tnote\n",
    );
    let words = |numbers: &[u64]| {
        let words: Vec<String> = numbers.iter().map(u64::to_string).collect();
        words.join(" ")
    };
    for pair in games::results::<Pair>(out)? {
        let mut map = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.3}",
            pair.generator,
            pair.size,
            pair.levels,
            pair.water,
            pair.template,
            pair.seed,
            pair.game,
            pair.difficulty,
            pair.days,
            pair.generation,
        );
        let judged = pair.judged.as_ref();
        let _ = write!(
            map,
            "\t{}\t{}",
            judged.map_or(0, |j| j.total),
            judged.map_or(String::new(), |j| words(&j.scores.map(u64::from)))
        );
        let types: Vec<u64> = pair.factions.iter().map(|&f| f.into()).collect();
        let _ = write!(map, "\t{}", words(&types));
        for k in 0..2 {
            let start = judged.and_then(|j| j.starts.get(k));
            let _ = write!(map, "\t{}", start.map_or(String::new(), |s| words(s)));
        }
        if pair.games.is_empty() {
            let _ = writeln!(text, "{map}\t\tnone\t\t\t\t\t\t\t\t{}", pair.note);
        }
        for game in &pair.games {
            let two = |of: [u64; 2]| format!("{}/{}", of[0], of[1]);
            let held: Vec<String> = (game.held.iter())
                .map(|h| {
                    format!(
                        "{}:{}:{}:{}:{}",
                        h.day,
                        two(h.army),
                        two(h.towns.map(u64::from)),
                        two(h.places.map(u64::from)),
                        two(h.experience)
                    )
                })
                .collect();
            let _ = writeln!(
                text,
                "{map}\t{}\t{:?}\t{}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{}",
                u8::from(game.swapped),
                game.outcome,
                game.winner.map_or("-".to_owned(), |w| w.to_string()),
                two(game.standing.map(u64::from)),
                game.day,
                game.commands,
                game.seconds,
                game.problems,
                held.join(" "),
                game.note,
            );
        }
    }
    Ok(text)
}

/// A map's games together: how unlike its starts are by the measure, and how the games went.
struct Case {
    /// The parts that compare the two starts, `treasure` to `rush`, each its score with a minus where the
    /// second start is the better, and their weighted mean over all weights: how much better the first is.
    parts: [f64; 5],
    lead: f64,
    /// The measure's total.
    total: f64,
    /// The first start's score less a half, the mean of each pair's two games.
    won: Vec<f64>,
}

impl Case {
    fn new(judged: Option<&Judged>, won: Vec<f64>) -> Self {
        let weights = Fairness::default().weights.map(f64::from);
        let mut parts = [0.0; 5];
        for (k, part) in parts.iter_mut().enumerate() {
            let start = |s: usize| judged.and_then(|j| j.starts.get(s));
            let [a, b] = [0, 1].map(|s| start(s).map_or(0, |start| start[k]));
            let better = f64::from(i8::from(a > b) - i8::from(a < b));
            *part = better * judged.map_or(0.0, |j| f64::from(j.scores[k])) / 10_000.0;
        }
        let lead = parts.iter().zip(weights).map(|(p, w)| p * w).sum::<f64>();
        Self {
            parts,
            lead: lead / weights.iter().sum::<f64>(),
            total: judged.map_or(0.0, |j| f64::from(j.total)) / 10_000.0,
            won,
        }
    }

    /// The first start's mean score less a half.
    fn share(&self) -> f64 {
        mean(&self.won)
    }

    /// An estimate of the square of what [`Self::share`] would be over endless games: the mean product of two
    /// different pairs. The two games of a pair do not tell: the luck of their seed goes with the colour, so
    /// what it gives a start in one it takes in the other. None of one pair.
    fn square(&self) -> Option<f64> {
        square(&self.won)
    }
}

/// [`Case::square`] of a map's pairs, each the mean of its two games' scores less a half.
pub(super) fn square(won: &[f64]) -> Option<f64> {
    let n = won.len() as f64;
    let sum: f64 = won.iter().sum();
    let squares: f64 = won.iter().map(|x| x * x).sum();
    (n > 1.0).then(|| (sum * sum - squares) / (n * (n - 1.0)))
}

pub(super) fn mean(of: &[f64]) -> f64 {
    of.iter().sum::<f64>() / of.len().max(1) as f64
}

/// The mean's standard error.
pub(super) fn standard_error(of: &[f64]) -> f64 {
    let m = mean(of);
    let n = of.len() as f64;
    let variance = of.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0).max(1.0);
    (variance / n.max(1.0)).sqrt()
}

/// The half width of the mean's 95 % interval.
fn half_width(of: &[f64]) -> f64 {
    1.96 * standard_error(of)
}

/// The places of `of` in their order, equal ones the mean of theirs.
fn places(of: &[f64]) -> Vec<f64> {
    let place = |x: &f64| {
        let below = of.iter().filter(|y| *y < x).count() as f64;
        let same = of.iter().filter(|y| *y == x).count() as f64;
        below + (same - 1.0) / 2.0
    };
    of.iter().map(place).collect()
}

/// The rank correlation (Spearman's) of `x` and `y`; none where one of them never changes.
fn rank_correlation(x: &[f64], y: &[f64]) -> Option<f64> {
    let (x, y) = (places(x), places(y));
    let (mx, my) = (mean(&x), mean(&y));
    let sum = |a: &[f64], ma: f64, b: &[f64], mb: f64| {
        let products = a.iter().zip(b).map(|(p, q)| (p - ma) * (q - mb));
        products.sum::<f64>()
    };
    let whole = (sum(&x, mx, &x, mx) * sum(&y, my, &y, my)).sqrt();
    (whole > 0.0).then(|| sum(&x, mx, &y, my) / whole)
}

/// The pairs of each map, by its seed.
type Maps<'a> = BTreeMap<u32, Vec<&'a Pair>>;

/// What `results` say, by size and generator: the games' ends; how much a start is worth, as the spread of
/// the first start's true win share between the maps (its square the mean product of two games of a map);
/// how often the start won that the measure calls the better, over all maps and by thirds of how much
/// better it calls it; the rank correlation of that with the win share, and of each part.
pub fn summary(results: &[Pair]) -> String {
    let mut text = String::from(
        "| size | generator | maps | games | drawn % | median day | s a game | unfair % | the first start \
         | who moves first | spread | the better start | by thirds | rank correlation | treasure mines \
         towns basics rush |\n|---|---|",
    );
    text += &"---:|".repeat(13);
    text.push('\n');
    let mut groups: BTreeMap<(Option<usize>, &str), Maps<'_>> = BTreeMap::new();
    for pair in results.iter().filter(|p| !p.games.is_empty()) {
        let size = ["s", "m", "l", "xl"].iter().position(|s| *s == pair.size);
        let group = groups.entry((size, &pair.generator)).or_default();
        group.entry(pair.seed).or_default().push(pair);
    }
    for ((_, generator), maps) in groups {
        let size = &maps.values().next().expect("a group has a map")[0].size;
        let games: Vec<&Played> = (maps.values().flatten())
            .flat_map(|pair| &pair.games)
            .filter(|game| game.outcome == Outcome::Played)
            .collect();
        let won = |g: &Played| g.winner.map_or(0.0, |w| 0.5 - f64::from(w));
        let cases: Vec<Case> = (maps.values())
            .filter_map(|pairs| {
                let whole = |p: &&&Pair| p.games.iter().all(|g| g.outcome == Outcome::Played);
                let of = |pair: &&Pair| mean(&pair.games.iter().map(won).collect::<Vec<_>>());
                let won: Vec<f64> = pairs.iter().filter(whole).map(of).collect();
                (!won.is_empty()).then(|| Case::new(pairs[0].judged.as_ref(), won))
            })
            .collect();
        if cases.is_empty() {
            continue;
        }
        let mut days: Vec<u32> = (games.iter())
            .filter(|g| g.winner.is_some())
            .map(|g| g.day)
            .collect();
        days.sort_unstable();
        let drawn = 1.0 - days.len() as f64 / games.len() as f64;
        let seconds: Vec<f64> = games.iter().map(|g| g.seconds).collect();
        let all: Vec<f64> = games.iter().map(|g| won(g)).collect();
        let movers: Vec<f64> = (games.iter())
            .map(|g| if g.swapped { -won(g) } else { won(g) })
            .collect();
        let shares: Vec<f64> = cases.iter().map(Case::share).collect();
        let squares: Vec<f64> = cases.iter().filter_map(Case::square).collect();
        let spread = if squares.is_empty() {
            "-".to_owned()
        } else {
            format!("{:.2}", mean(&squares).max(0.0).sqrt())
        };
        let mut called: Vec<(f64, f64)> = (cases.iter())
            .filter(|c| c.lead != 0.0)
            .map(|c| (c.lead.abs(), 0.5 + c.share() * c.lead.signum()))
            .collect();
        called.sort_by(|a, b| a.0.total_cmp(&b.0));
        let better: Vec<f64> = called.iter().map(|c| c.1).collect();
        let third = |k: usize| {
            let of = &better[k * better.len() / 3..(k + 1) * better.len() / 3];
            format!("{:.2}", mean(of))
        };
        let correlation = |of: &dyn Fn(&Case) -> f64| {
            let of: Vec<f64> = cases.iter().map(of).collect();
            rank_correlation(&of, &shares).map_or("-".to_owned(), |r| format!("{r:+.2}"))
        };
        let parts: Vec<String> = (0..5).map(|k| correlation(&|c| c.parts[k])).collect();
        let of_measure = cases.iter().map(|c| 100.0 * c.total).collect::<Vec<_>>();
        let _ = writeln!(
            text,
            "| {size} | {generator} | {} | {} | {:.0} | {} | {:.1} | {:.1} | {:.3} ± {:.3} | {:.3} ± {:.3} \
             | {} | {:.3} ± {:.3} | {} | {} | {} |",
            cases.len(),
            games.len(),
            100.0 * drawn,
            days.get(days.len() / 2).copied().unwrap_or(0),
            mean(&seconds),
            mean(&of_measure),
            0.5 + mean(&all),
            half_width(&shares),
            0.5 + mean(&movers),
            half_width(&movers),
            spread,
            mean(&better),
            half_width(&better),
            [0, 1, 2].map(third).join(" "),
            correlation(&|c| c.lead),
            parts.join(" "),
        );
    }
    text
}
