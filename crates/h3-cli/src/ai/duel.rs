//! `h3 ai duel`: the computer player's fair variant against the faithful one, head to head (E31
//! T7b2; the epic's "Increment 7", AI-Q94, AI-Q95): games of two players on small maps, each map
//! played twice with the colours swapped, one player the fair variant and the other the faithful
//! one (`h3_sim::computer::Host::seated`; a battle's unowned side by the variant of the player it
//! fights), each to the game's own end or a day limit, one game per worker thread at a time.
//!
//! **The maps.** Two sets, reported apart:
//! - *generated*: the original's generator's (`crate::rmg::generate`, `base:faithful`), `--maps`
//!   of them from map seed `--seed` on: small, two players, no other computers, every town, the
//!   water and the monsters the generator's own draw. The map seed alone names the game: its
//!   last digit the profile and difficulty (0 to 9: [`Setting::of`]), its tens the levels (one or
//!   two, in turn), and it seeds the game too. So twenty maps in a row are even over every
//!   setting, and a later run with more maps only adds to an earlier one's. A few maps in a
//!   thousand give a colour no town, so one player alone (the original's generator does): their
//!   games are recorded `unplayable`.
//! - *shipped*: the small maps for two players that are not allies among the files and folders
//!   named, each at all ten settings (its game's seed the setting's number).
//!
//! **The score** is the fair variant's: 1 for a win, a half for a draw (no winner: the day limit,
//! or an end without one), 0 for a loss. The two games of a map at one setting are a *pair*, the
//! unit of the mean and of its 95 % interval (normal, over the pairs' means): a map that favours a
//! colour gives a win and a loss, which are not two independent results. A game that did not play
//! to its end or limit (stuck, hung, panicked) has no score, and its pair is left out and listed.
//! The shipped set's interval is over its few maps' pairs: it speaks for these maps, not for
//! others.
//!
//! That is the agreed score (AI-Q94). On a map whose victory condition excludes the conquest
//! (GAM-VIC-015) it hides eliminations: a game goes on to the day limit, a draw, with one player
//! long out of it (GAM-END-003). So the summary gives beside it, for reading only, the same mean
//! with such a draw counted as lost by the player out ([`DuelResult::standing`]), and how many
//! there were.
//!
//! **Resumable** as the sweep (`super::games`): a result file a game,
//! `<out>/generated/<map seed>-p<fair player>.toml` and
//! `<out>/shipped/<map>/<profile>-d<difficulty>-p<fair player>.toml`. A folder holds one
//! measurement: a run refuses one whose results have another day limit or `POLICY_VERSION`.
//!
//! **The summary** (`<out>/summary.md`, printed): the score by set, profile, difficulty and
//! shipped map, the draws with a player out, the score by the fair variant's seat, the days the decided games ended on (the day limit's
//! input), both variants' turn times (ADR-0030 point 13's budget on S), the games with a problem.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use h3_contracts::PlayerId;
use h3_game::computer::POLICY_VERSION;
use h3_game::{EndReason, GameRuleset, GameSetup, GameState};
use h3_rmg::{Choices, MapFormat, MapSize, Water};
use h3_sim::adventure::Seat;
use h3_sim::computer::{Host, Variant};
use serde::{Deserialize, Serialize};

use super::games::{self, Games};
use super::sweep::{self, Bounds, GameResult, Outcome, PROFILES, Times};

/// The settings a duel plays: both profiles at the five difficulties (AI-Q94).
const SETTINGS: u8 = 10;

/// A small map's side in tiles.
const SMALL: u32 = 36;

/// ADR-0030 point 13's budget on S: a game's mean turn and any turn, in milliseconds.
const MEAN_BUDGET_MS: f64 = 50.0;
const TURN_BUDGET_MS: f64 = 1000.0;

/// What `h3 ai duel` plays.
#[derive(Debug, Clone)]
pub struct DuelOptions {
    /// The files the shipped set is picked from (its small maps for two foes).
    pub shipped: Vec<PathBuf>,
    /// How many maps are generated.
    pub maps: u32,
    /// The first generated map's seed; each next one's is one more.
    pub seed: u32,
    /// The day limit: a game not over at the end of this day is a draw.
    pub days: u32,
    /// The games played at once (at least one).
    pub threads: usize,
    /// The results' folder.
    pub out: PathBuf,
    /// The packs' folder the generator reads.
    pub packs_dir: PathBuf,
    /// A game playing longer than this many seconds is `hung` and ends the run.
    pub hang_s: u64,
    /// A battle command in a later round than this ends its game, `endless`, without a score.
    pub battle_rounds: u16,
}

/// The set a map is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MapSet {
    /// Made by the original's generator.
    Generated,
    /// One of the files named.
    Shipped,
}

/// A profile ([`PROFILES`]' index) and a difficulty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Setting {
    profile: usize,
    difficulty: u8,
}

impl Setting {
    /// Setting `number` of the ten: the profile its parity, the difficulty its half.
    const fn of(number: u8) -> Self {
        Self {
            profile: (number % 2) as usize,
            difficulty: number % SETTINGS / 2,
        }
    }
}

/// One game's result, its file's content.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DuelResult {
    /// The map's set.
    pub set: MapSet,
    /// The generated map's template, empty for a shipped map.
    pub template: String,
    /// The index of the player the fair variant plays, the other the faithful one's.
    pub fair: u8,
    /// The computer player's `POLICY_VERSION`.
    pub policy: u32,
    /// The winner's index, if the game had one.
    pub winner: Option<u8>,
    /// Why the game ended (`h3_game::EndReason`'s variant), `limit` at the day limit, empty for a
    /// game not played out.
    pub end: String,
    /// Whether each player, by index, still stood at the end: not defeated (GAM-END-003, as
    /// [`GameState::defeated`] says). `None` for a game not played out, and in a result written
    /// before the field.
    #[serde(default)]
    pub standing: Option<[bool; 2]>,
    /// The fair variant's turn times.
    pub fair_times: Times,
    /// The faithful variant's turn times.
    pub faithful_times: Times,
    /// The game's identity and counts, as the sweep's.
    pub game: GameResult,
}

impl DuelResult {
    /// The fair variant's score, for a game played out.
    fn score(&self) -> Option<f64> {
        (self.game.outcome == Outcome::Played).then_some(match self.winner {
            None => 0.5,
            Some(winner) if winner == self.fair => 1.0,
            Some(_) => 0.0,
        })
    }

    /// Whether the game was a draw.
    fn drawn(&self) -> bool {
        self.score() == Some(0.5)
    }

    /// The variant of the player out of the game in a draw, if one of the two was.
    fn out(&self) -> Option<Variant> {
        let standing = self.standing.filter(|_| self.drawn())?;
        let fair = usize::from(self.fair);
        match (standing[fair], standing[1 - fair]) {
            (false, true) => Some(Variant::Fair),
            (true, false) => Some(Variant::Faithful),
            _ => None,
        }
    }

    /// [`Self::score`] with a draw lost by the player out of the game: not the agreed score (the
    /// module's documentation).
    fn score_by_standing(&self) -> Option<f64> {
        match self.out() {
            Some(Variant::Fair) => Some(0.0),
            Some(Variant::Faithful) => Some(1.0),
            None => self.score(),
        }
    }
}

/// Where a game's map comes from.
#[derive(Debug, Clone)]
enum Source {
    /// The generator, with this seed.
    Seed(u32),
    /// This file.
    File(PathBuf),
}

/// One game of a duel.
#[derive(Debug, Clone)]
struct Job {
    source: Source,
    setting: Setting,
    /// The game's seed.
    seed: u64,
    fair: u8,
    path: PathBuf,
}

/// The duel's games still to play.
struct Duel {
    options: DuelOptions,
    /// The profiles' rules, in [`PROFILES`]' order.
    rules: Vec<Arc<GameRuleset>>,
    jobs: Vec<Job>,
}

impl Games for Duel {
    type Result = DuelResult;

    fn count(&self) -> usize {
        self.jobs.len()
    }

    fn path(&self, index: usize) -> &Path {
        &self.jobs[index].path
    }

    fn play(&self, index: usize) -> DuelResult {
        let job = &self.jobs[index];
        let mut result = self.unplayed(index, Outcome::Unplayable, String::new());
        if let Err(note) = play(
            job,
            &self.rules[job.setting.profile],
            &self.options,
            &mut result,
        ) {
            result.game.note = note;
        }
        result
    }

    fn unplayed(&self, index: usize, outcome: Outcome, note: String) -> DuelResult {
        let job = &self.jobs[index];
        let (set, map) = match &job.source {
            Source::Seed(seed) => (MapSet::Generated, seed.to_string()),
            Source::File(file) => (MapSet::Shipped, file_name(file)),
        };
        DuelResult {
            set,
            template: String::new(),
            fair: job.fair,
            policy: POLICY_VERSION,
            winner: None,
            end: String::new(),
            standing: None,
            fair_times: Times::default(),
            faithful_times: Times::default(),
            game: GameResult {
                map,
                profile: PROFILES[job.setting.profile].to_owned(),
                difficulty: job.setting.difficulty,
                seed: job.seed,
                variant: String::from("duel"),
                days: self.options.days,
                outcome,
                note,
                ..GameResult::blank()
            },
        }
    }

    fn line(&self, result: &DuelResult) -> String {
        let game = &result.game;
        format!(
            "duel: {} {} d{}, fair p{}: {:?}, {} on day {}, score {}, {:.0} s",
            game.map,
            game.profile,
            game.difficulty,
            result.fair,
            game.outcome,
            if result.end.is_empty() {
                "stopped"
            } else {
                &result.end
            },
            game.day,
            result
                .score()
                .map_or_else(|| String::from("none"), |score| score.to_string()),
            game.game_s
        )
    }
}

/// A path's file name.
fn file_name(path: &Path) -> String {
    (path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned()))
    .unwrap_or_default()
}

/// Plays the games of `options` that have no result yet; gives how many it played and how many
/// had one.
///
/// # Errors
///
/// A folder with another measurement's results, a profile that does not compile, files named
/// without a small map for two foes among them, a folder or file that cannot be written, or a game
/// that hung (the run then ends with its other games unfinished).
pub fn run(options: &DuelOptions) -> Result<sweep::SweepReport, String> {
    if let Some(other) = (results(&options.out)?.iter())
        .find(|r| r.game.days != options.days || r.policy != POLICY_VERSION)
    {
        return Err(format!(
            "{} holds games of policy {} to day {} ({}): play policy {POLICY_VERSION} to day {} \
             into another folder",
            options.out.display(),
            other.policy,
            other.game.days,
            other.game.map,
            options.days
        ));
    }
    let rules = (PROFILES.iter())
        .map(|profile| super::census::original_rules_of(profile).map(Arc::new))
        .collect::<Result<Vec<_>, _>>()?;
    let shipped: Vec<&PathBuf> = (options.shipped.iter())
        .filter(|file| for_two_foes(file, &rules[0]))
        .collect();
    if shipped.is_empty() && !options.shipped.is_empty() {
        return Err(String::from(
            "no small map for two foes among the files named",
        ));
    }
    let mut jobs = Vec::new();
    let mut report = sweep::SweepReport::default();
    let mut add = |source: &Source, number: u8, seed: u64, stem: &str, dir: &Path| {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for fair in 0..2 {
            let path = dir.join(format!("{stem}-p{fair}.toml"));
            if path.exists() {
                report.skipped += 1;
                continue;
            }
            jobs.push(Job {
                source: source.clone(),
                setting: Setting::of(number),
                seed,
                fair,
                path,
            });
        }
        Ok::<(), String>(())
    };
    let generated = options.out.join("generated");
    for k in 0..options.maps {
        let seed =
            (options.seed.checked_add(k)).ok_or("--seed: the last map's seed is past 32 bits")?;
        let number = (seed % u32::from(SETTINGS)) as u8;
        let stem = format!("{seed:05}");
        add(&Source::Seed(seed), number, seed.into(), &stem, &generated)?;
    }
    for file in shipped {
        let dir = options.out.join("shipped").join(file_name(file));
        for number in 0..SETTINGS {
            let setting = Setting::of(number);
            let profile = PROFILES[setting.profile].replace(':', "-");
            let stem = format!("{profile}-d{}", setting.difficulty);
            add(
                &Source::File(file.clone()),
                number,
                number.into(),
                &stem,
                &dir,
            )?;
        }
    }
    let duel = Duel {
        options: options.clone(),
        rules,
        jobs,
    };
    report.played = games::run(duel, options.threads, options.hang_s)?;
    Ok(report)
}

/// Whether `file` is a small map (an `.h3m`: the tutorial, a `.tut`, is a lesson for one human)
/// that reads and imports for two players of two teams.
fn for_two_foes(file: &Path, rules: &GameRuleset) -> bool {
    let map = (file.extension()).is_some_and(|e| e.eq_ignore_ascii_case("h3m"));
    let raw = (map.then(|| fs::read(file).ok()).flatten())
        .and_then(|bytes| h3_map::read(&bytes, &h3_map::Limits::default()).ok())
        .filter(|raw| raw.header.size == SMALL);
    raw.and_then(|raw| h3_map::import(&raw, rules).ok())
        .is_some_and(|setup| two_foes(&setup))
}

/// Whether `setup` is for two players of two teams.
fn two_foes(setup: &GameSetup) -> bool {
    matches!(&setup.players[..], [one, other] if one.team != other.team)
}

/// The map file generated from `seed`, with its template's name.
fn generated(seed: u32, packs_dir: &Path) -> Result<(Vec<u8>, String), String> {
    let map = crate::rmg::generate(&crate::rmg::GenerateOptions {
        packs_dir: packs_dir.to_owned(),
        packs: ["base", "ab", "sod"].map(str::to_owned).to_vec(),
        profile: String::from("base:faithful"),
        seed,
        choices_seed: seed,
        choices: Choices {
            size: MapSize::Small,
            two_levels: seed / u32::from(SETTINGS) % 2 == 1,
            humans: [false; 8],
            towns: [None; 8],
            players: Some(2),
            teams: Some(0),
            computers: Some(0),
            computer_teams: Some(0),
            water: Water::Random,
            monsters: None,
            format: MapFormat::SoD,
        },
    })?;
    Ok((map.file, map.template))
}

/// `job`'s game played into `result`: every colour a computer's ([`sweep::computers`]), the fair
/// variant at its player, the faithful one at the other.
fn play(
    job: &Job,
    rules: &GameRuleset,
    options: &DuelOptions,
    result: &mut DuelResult,
) -> Result<(), String> {
    let bytes = match &job.source {
        Source::File(file) => fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?,
        Source::Seed(seed) => {
            let (bytes, template) = generated(*seed, &options.packs_dir)?;
            result.template = template;
            bytes
        }
    };
    let raw = h3_map::read(&bytes, &h3_map::Limits::default()).map_err(|e| format!("read: {e}"))?;
    let mut setup = h3_map::import(&raw, rules).map_err(|e| format!("import: {e}"))?;
    if !two_foes(&setup) {
        return Err(format!("not two foes: {} players", setup.players.len()));
    }
    setup.difficulty = job.setting.difficulty;
    sweep::computers(&mut setup);
    result.game.size = setup.map.width;
    let mut state = GameState::new(rules, &setup, job.seed).map_err(|e| format!("build: {e:?}"))?;
    let bounds = Bounds {
        checked: false,
        battle_rounds: options.battle_rounds,
    };
    let host = Host::seated(job.seed, state.players(), &seats(job.fair));
    let times = sweep::play_out(rules, &mut state, host, bounds, &mut result.game);
    let fair = usize::from(job.fair);
    result.fair_times = times[fair].clone();
    result.faithful_times = times[1 - fair].clone();
    if let Some(end) = state.result() {
        result.winner = end
            .winner
            .and_then(|team| (0..2).find(|&index| state.team(PlayerId::new(index)) == Some(team)));
        result.end = String::from(match end.why {
            EndReason::Conquest => "conquest",
            EndReason::NoHumanLeft => "nobody left",
            EndReason::Goal { .. } => "goal",
            EndReason::Lost { .. } => "loss condition",
            EndReason::TimeOut => "time out",
        });
    } else if result.game.outcome == Outcome::Played {
        result.end = String::from("limit");
    }
    if result.game.outcome == Outcome::Played {
        let stands = |index| state.defeated(PlayerId::new(index)).is_none();
        result.standing = Some([stands(0), stands(1)]);
    }
    Ok(())
}

/// The seats of a duel: `fair`'s player the fair variant's, the other the faithful one's; the
/// neutral seat, whose sides always fight one of the two, the faithful one's.
fn seats(fair: u8) -> [(Seat, Variant); 3] {
    [
        (Seat::Player(PlayerId::new(fair)), Variant::Fair),
        (Seat::Player(PlayerId::new(1 - fair)), Variant::Faithful),
        (Seat::Neutral, Variant::Faithful),
    ]
}

/// The results under `out`, in path order.
///
/// # Errors
///
/// A result file that cannot be read or does not parse.
pub fn results(out: &Path) -> Result<Vec<DuelResult>, String> {
    games::results(out)
}

/// A pair's identity: its map, profile, difficulty and seed.
type PairKey<'a> = (MapSet, &'a str, &'a str, u8, u64);

/// A pair with both games scored: its identity, mean score and mean
/// [`DuelResult::score_by_standing`].
struct Pair<'a> {
    key: PairKey<'a>,
    score: f64,
    by_standing: f64,
}

/// The mean score of `scores` (pairs' means) with its 95 % interval's half-width (from two pairs
/// on), as `0.512 ± 0.034 (120)`; a dash without a pair.
fn mean_text(scores: &[f64]) -> String {
    if scores.is_empty() {
        return String::from("–");
    }
    let n = scores.len() as f64;
    let mean = scores.iter().sum::<f64>() / n;
    if scores.len() < 2 {
        return format!("{mean:.3} (1)");
    }
    let variance = scores.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (n - 1.0);
    let half = 1.96 * (variance / n).sqrt();
    format!("{mean:.3} ± {half:.3} ({})", scores.len())
}

/// The summary of `results` as Markdown (the module's documentation).
pub fn summary(results: &[DuelResult]) -> String {
    let mut by_pair: BTreeMap<PairKey<'_>, Vec<&DuelResult>> = BTreeMap::new();
    for r in results {
        let g = &r.game;
        let key = (
            r.set,
            g.map.as_str(),
            g.profile.as_str(),
            g.difficulty,
            g.seed,
        );
        by_pair.entry(key).or_default().push(r);
    }
    let pairs: Vec<Pair<'_>> = (by_pair.iter())
        .filter_map(|(&key, games)| match games[..] {
            [one, other] => Some(Pair {
                key,
                score: f64::midpoint(one.score()?, other.score()?),
                by_standing: f64::midpoint(one.score_by_standing()?, other.score_by_standing()?),
            }),
            _ => None,
        })
        .collect();
    let scored: Vec<&DuelResult> = (results.iter()).filter(|r| r.score().is_some()).collect();
    let mut text =
        String::from("# The fair computer player against the faithful one (`h3 ai duel`)\n\n");
    let limit = results.first().map_or(0, |r| r.game.days);
    let _ = writeln!(
        text,
        "{} games, {} of them scored, {} pairs of {} complete; the day limit {limit}; policy {}.\n",
        results.len(),
        scored.len(),
        pairs.len(),
        by_pair.len(),
        results.first().map_or(POLICY_VERSION, |r| r.policy)
    );
    scores(&mut text, &pairs);
    eliminations(&mut text, &pairs, &scored);
    ends(&mut text, &scored, limit);
    turn_times(&mut text, results);
    problems(&mut text, results);
    text
}

/// The score tables.
fn scores(text: &mut String, pairs: &[Pair<'_>]) {
    text.push_str(
        "## The fair variant's score\n\nMean ± its 95 % interval (pairs of games, the colours \
         swapped).\n\n| | generated | shipped |\n|---|---|---|\n",
    );
    let mut row = |name: &str, keep: &dyn Fn(&PairKey<'_>) -> bool| {
        let cell = |set: MapSet| {
            let of_set = pairs.iter().filter(|p| p.key.0 == set && keep(&p.key));
            mean_text(&of_set.map(|p| p.score).collect::<Vec<_>>())
        };
        let _ = writeln!(
            text,
            "| {name} | {} | {} |",
            cell(MapSet::Generated),
            cell(MapSet::Shipped)
        );
    };
    row("all", &|_| true);
    for profile in PROFILES {
        row(profile, &|key| key.2 == profile);
    }
    for difficulty in 0..SETTINGS / 2 {
        row(&format!("difficulty {difficulty}"), &|key| {
            key.3 == difficulty
        });
    }
    let mut maps: BTreeMap<&str, Vec<f64>> = BTreeMap::new();
    for pair in pairs.iter().filter(|p| p.key.0 == MapSet::Shipped) {
        maps.entry(pair.key.1).or_default().push(pair.score);
    }
    if !maps.is_empty() {
        text.push_str("\n| shipped map | score |\n|---|---|\n");
        for (map, scores) in maps {
            let _ = writeln!(text, "| {map} | {} |", mean_text(&scores));
        }
    }
    text.push('\n');
}

/// The draws with one player out of the game: the score were they lost, and their number by who
/// was out.
fn eliminations(text: &mut String, pairs: &[Pair<'_>], scored: &[&DuelResult]) {
    text.push_str(
        "### Draws with a player already out\n\nThe score above is the agreed one: a draw is half a \
         point each. For reading beside it, the same mean with a draw counted as lost by a player \
         already out of the game (no town and no hero, or a week without a town).\n\n\
         | | generated | shipped |\n|---|---|---|\n",
    );
    let mut row = |name: &str, cell: &dyn Fn(MapSet) -> String| {
        let (generated, shipped) = (cell(MapSet::Generated), cell(MapSet::Shipped));
        let _ = writeln!(text, "| {name} | {generated} | {shipped} |");
    };
    let count = |set: MapSet, keep: &dyn Fn(&DuelResult) -> bool| {
        let of_set = scored.iter().filter(|r| r.set == set && r.drawn());
        of_set.filter(|r| keep(r)).count()
    };
    row("all, such draws as losses", &|set| {
        let of_set = pairs.iter().filter(|p| p.key.0 == set);
        mean_text(&of_set.map(|p| p.by_standing).collect::<Vec<_>>())
    });
    row("draws", &|set| count(set, &|_| true).to_string());
    for (name, variant) in [
        ("the fair player out", Variant::Fair),
        ("the faithful player out", Variant::Faithful),
    ] {
        row(name, &|set| {
            count(set, &|r| r.out() == Some(variant)).to_string()
        });
    }
    if scored.iter().any(|r| r.drawn() && r.standing.is_none()) {
        row("not recorded (an older result: half a point)", &|set| {
            count(set, &|r| r.standing.is_none()).to_string()
        });
    }
    text.push('\n');
}

/// How the scored games ended: wins, draws and losses by the fair variant's seat, the ends' kinds,
/// the share decided by every fourth week.
fn ends(text: &mut String, scored: &[&DuelResult], limit: u32) {
    text.push_str(
        "## The games' ends\n\n| set | the fair variant's seat | games | won | drawn | lost \
         |\n|---|---|---|---|---|---|\n",
    );
    for set in [MapSet::Generated, MapSet::Shipped] {
        for (fair, seat) in [(0, "first"), (1, "second")] {
            let count = |score: Option<f64>| {
                (scored.iter())
                    .filter(|r| r.set == set && r.fair == fair)
                    .filter(|r| score.is_none() || r.score() == score)
                    .count()
            };
            let _ = writeln!(
                text,
                "| {set:?} | {seat} | {} | {} | {} | {} |",
                count(None),
                count(Some(1.0)),
                count(Some(0.5)),
                count(Some(0.0))
            );
        }
    }
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for r in scored {
        *kinds.entry(&r.end).or_default() += 1;
    }
    let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
    let _ = writeln!(
        text,
        "\nEnds: {}.\n\n| over by day | generated | shipped |\n|---|---|---|",
        if kinds.is_empty() {
            String::from("none")
        } else {
            kinds.join(", ")
        }
    );
    let mut day = 0;
    while day < limit {
        day = limit.min(day + 28);
        let share = |set: MapSet| {
            let of_set = || scored.iter().filter(|r| r.set == set);
            let over = of_set().filter(|r| r.end != "limit" && r.game.day <= day);
            format!("{} of {}", over.count(), of_set().count())
        };
        let _ = writeln!(
            text,
            "| {day} | {} | {} |",
            share(MapSet::Generated),
            share(MapSet::Shipped)
        );
    }
    text.push('\n');
}

/// A variant's turn times in a game.
type TimesOf = fn(&DuelResult) -> &Times;

/// Both variants' turn times by set, with the games over ADR-0030 point 13's budget on S.
fn turn_times(text: &mut String, results: &[DuelResult]) {
    let _ = writeln!(
        text,
        "## Turn times\n\n| variant | set | turns | mean ms | slowest game's mean | games over \
         {MEAN_BUDGET_MS:.0} ms | worst turn | games with a turn over {TURN_BUDGET_MS:.0} ms \
         |\n|---|---|---|---|---|---|---|---|"
    );
    let variants: [(&str, TimesOf); 2] = [
        (super::variant_name(Variant::Fair), |r| &r.fair_times),
        (super::variant_name(Variant::Faithful), |r| {
            &r.faithful_times
        }),
    ];
    for (name, times) in variants {
        for set in [MapSet::Generated, MapSet::Shipped] {
            let mut sum = Times::default();
            let mut slowest = (0.0, String::from("none"));
            let mut worst = String::from("none");
            let (mut means_over, mut turns_over) = (0, 0);
            for r in results.iter().filter(|r| r.set == set) {
                let t = times(r);
                let game = || {
                    let g = &r.game;
                    format!("{} {} d{} p{}", g.map, g.profile, g.difficulty, r.fair)
                };
                sum.turns += t.turns;
                sum.ms_total += t.ms_total;
                if t.ms_worst > sum.ms_worst {
                    sum.ms_worst = t.ms_worst;
                    worst = format!("{}, day {}", game(), t.worst_day);
                }
                if t.mean() > slowest.0 {
                    slowest = (t.mean(), game());
                }
                means_over += u32::from(t.mean() > MEAN_BUDGET_MS);
                turns_over += u32::from(t.ms_worst > TURN_BUDGET_MS);
            }
            let _ = writeln!(
                text,
                "| {name} | {set:?} | {} | {:.1} | {:.1} ({}) | {means_over} | {:.1} ({worst}) | \
                 {turns_over} |",
                sum.turns,
                sum.mean(),
                slowest.0,
                slowest.1,
                sum.ms_worst
            );
        }
    }
    text.push('\n');
}

/// The games without a score or with a problem, if any.
fn problems(text: &mut String, results: &[DuelResult]) {
    let mut rows = (results.iter())
        .filter(|r| r.game.outcome != Outcome::Played || !r.game.first_problem.is_empty())
        .peekable();
    if rows.peek().is_none() {
        return;
    }
    text.push_str(
        "## Games with a problem\n\n| map | profile | d | fair player | outcome | problems | \
         first problem / note |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let g = &r.game;
        let what = if g.first_problem.is_empty() {
            &g.note
        } else {
            &g.first_problem
        };
        let _ = writeln!(
            text,
            "| {} | {} | {} | {} | {:?} | {} | {} |",
            g.map,
            g.profile,
            g.difficulty,
            r.fair,
            g.outcome,
            g.problems(),
            what.replace('|', "/")
        );
    }
}
