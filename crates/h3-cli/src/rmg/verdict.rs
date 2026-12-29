//! `h3 rmg games --judge <folder>[,<folder>…]`: whether the custom generator's maps meet the goals the user set
//! for its verdict (E30, decision 28), read as the epic's "The verdict (refined 2026-12-28)" fixed it before any of
//! the games. The numbers in [`GOALS`] are those; a change of one is the user's.
//!
//! **The sample.** The maps are the first [`Goals::maps`] map seeds from [`FIRST_SEED`] on of which every
//! generator gave a map for two (what is left out is said), the games each one's pairs from 0 on. What a
//! folder holds beyond them is counted and not judged: more games never take the place of these. A sample
//! that is not the goals' is refused, and so is one with a game that did not play out, which has no score.
//!
//! **The numbers.** Evenness is the mean over the maps of [`square`], the square of the spread. Every
//! standard error is the maps', and that of the difference from the original's is by the maps' differences:
//! a seed is the same map for every generator, with the same town type and game seeds. A goal is met by the
//! number as it stands, its error beside it.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::games::{Pair, by_seed, game_seed, mean, square, standard_error};
use super::water_text;
use crate::ai::sweep::Outcome;

/// The generators the verdict is about, after the original's.
const CUSTOM: [&str; 2] = ["sod:default", "sod:fair"];
const ORIGINAL: &str = "original";
/// No pilot used a map seed from here on.
const FIRST_SEED: u32 = 10_000;
/// A game with a winner by the end of this day was over early.
const EARLY: u32 = 14;
/// How many standard errors make a difference.
const ERRORS: f64 = 2.0;
/// A true difference of so many standard errors comes out above [`ERRORS`] of them four times in five.
const SEEN: f64 = ERRORS + 0.84;
/// Below any difference that games can make in a square: rounding.
const ROUNDING: f64 = 1e-9;

/// What a size's evenness is held to.
#[derive(Clone, Copy)]
enum Even {
    /// A spread of at most this.
    Spread(f64),
    /// A square not above the original's by more than [`ERRORS`] standard errors of the difference.
    AsOriginal,
}

/// A size's sample and its goals; none where it is only reported.
struct Goals {
    size: &'static str,
    maps: usize,
    pairs: u32,
    days: u32,
    limits: Option<Limits>,
}

struct Limits {
    even: Even,
    /// The most games undecided after the day limit, in %.
    undecided: usize,
    /// The most games over by the day [`EARLY`], in %.
    early: usize,
}

const GOALS: [Goals; 4] = [
    Goals {
        size: "s",
        maps: 200,
        pairs: 5,
        days: 112,
        limits: Some(Limits {
            even: Even::Spread(0.15),
            undecided: 5,
            early: 25,
        }),
    },
    Goals {
        size: "m",
        maps: 200,
        pairs: 5,
        days: 112,
        limits: Some(Limits {
            even: Even::AsOriginal,
            undecided: 25,
            early: 5,
        }),
    },
    Goals {
        size: "l",
        maps: 20,
        pairs: 1,
        days: 224,
        limits: None,
    },
    Goals {
        size: "xl",
        maps: 20,
        pairs: 1,
        days: 224,
        limits: None,
    },
];

/// The results by size, map seed, generator and pair.
type Results<'a> = BTreeMap<(&'a str, u32, &'a str, u32), &'a Pair>;

/// A size's games that are judged.
struct Sample<'a> {
    /// The last map's seed.
    last: u32,
    /// The seeds without a map for two, by which generator and why.
    left_out: Vec<String>,
    /// By generator, the original's first, each map's pairs.
    maps: [Vec<Vec<&'a Pair>>; 3],
}

/// What a generator's games say: per map the square, and the shares of the undecided and the early games.
struct Figures {
    squares: Vec<f64>,
    undecided: Vec<f64>,
    early: Vec<f64>,
    games: usize,
    /// The counts of the undecided and the early games.
    counts: [usize; 2],
    /// The decided games' median day.
    median: u32,
    /// The games with a refused command or a stall, played on by the system's step.
    helped: usize,
}

/// The verdict over `pairs`: a table of the goals, each met or missed, and what else the sample can say.
///
/// # Errors
///
/// A sample that is not the goals', by its first fault.
pub(super) fn judge(pairs: &[Pair]) -> Result<String, String> {
    let results = checked(pairs)?;
    let mut table = String::from(
        "| size | generator | goal | number | ± one standard error | limit | |\n|---|---|---|---:|---:|---:|---|\n",
    );
    let (mut said, mut reported) = (String::new(), String::new());
    let mut verdicts = CUSTOM.map(|_| (0, Vec::new()));
    let (mut absent, mut judged) = (Vec::new(), 0);
    for goals in &GOALS {
        let size = goals.size;
        if !results.keys().any(|k| k.0 == size) {
            absent.push(size);
            continue;
        }
        let sample = goals.sample(&results)?;
        judged += goals.maps * 3 * goals.pairs as usize;
        let _ = writeln!(
            said,
            "- {size}: {} maps, seeds {FIRST_SEED} to {}, {} games each. Left out, no map for two: {}.",
            goals.maps,
            sample.last,
            2 * goals.pairs,
            if sample.left_out.is_empty() {
                "none".to_owned()
            } else {
                sample.left_out.join(", ")
            }
        );
        let figures = sample.maps.each_ref().map(|maps| Figures::new(maps));
        for (name, of) in [ORIGINAL].iter().chain(&CUSTOM).zip(&figures) {
            if of.helped > 0 {
                let _ = writeln!(
                    said,
                    "- {size}, {name}: games with a refused command or a stall: {}.",
                    of.helped
                );
            }
        }
        let Some(limits) = &goals.limits else {
            for (name, of) in [ORIGINAL].iter().chain(&CUSTOM).zip(&figures) {
                let _ = writeln!(
                    reported,
                    "- {size}, {name} (no goal): {} games to day {}, undecided {:.0} %, over by day {EARLY} \
                     {:.0} %, the decided games' median end day {}.",
                    of.games,
                    goals.days,
                    100.0 * mean(&of.undecided),
                    100.0 * mean(&of.early),
                    of.median
                );
            }
            continue;
        };
        let [original, customs @ ..] = &figures;
        original.rows(&mut table, (goals, limits), ORIGINAL, None);
        for ((name, custom), verdict) in CUSTOM.iter().zip(customs).zip(&mut verdicts) {
            let missed = custom.rows(&mut table, (goals, limits), name, Some(original));
            verdict.0 += 3;
            verdict.1.extend(missed);
            said += &custom.against(original, size, name);
        }
    }
    let mut text = format!("{table}\n{said}{reported}");
    if judged < pairs.len() {
        let _ = writeln!(
            text,
            "- Not judged, of maps left out or beyond the goals' sample: {} pairs of games.",
            pairs.len() - judged
        );
    }
    for (name, (goals, missed)) in CUSTOM.iter().zip(verdicts) {
        let _ = match missed.len() {
            0 => writeln!(text, "- **{name}: all {goals} goals met.**"),
            n => writeln!(
                text,
                "- **{name}: {n} of {goals} goals missed:** {}.",
                missed.join("; ")
            ),
        };
    }
    if !absent.is_empty() {
        let _ = writeln!(text, "- No games of size {}.", absent.join(", "));
    }
    Ok(text)
}

/// `pairs` by what they are, each one of the verdict's kind: new maps, the game seeds their own, one build,
/// the goals' settings, one town type a map.
fn checked(pairs: &[Pair]) -> Result<Results<'_>, String> {
    let Some(first) = pairs.first() else {
        return Err("no games".to_owned());
    };
    let mut results = Results::new();
    for pair in pairs {
        let what = format!(
            "{} {} seed {} pair {}",
            pair.generator, pair.size, pair.seed, pair.game
        );
        let refuse = |why: &str| Err(format!("not the goals' sample: {what}: {why}"));
        if pair.seed < FIRST_SEED {
            return refuse(&format!("a map seed below {FIRST_SEED}, the pilots'"));
        }
        if pair.game_seed != game_seed(pair.seed, pair.game) {
            return refuse("a game seed that the maps share");
        }
        if pair.build.is_empty() {
            return refuse("the file does not name its build");
        }
        if pair.build != first.build {
            let (a, b) = (&pair.build, &first.build);
            return refuse(&format!("of the build {a}, others of {b}"));
        }
        if pair.generator != ORIGINAL && !CUSTOM.contains(&pair.generator.as_str()) {
            return refuse("a generator the goals do not name");
        }
        let Some(goals) = GOALS.iter().find(|g| g.size == pair.size) else {
            return refuse("an unknown size");
        };
        let (levels, water, town) = by_seed(pair.seed);
        if (pair.levels, pair.water.as_str()) != (levels, water_text(water)) {
            return refuse("levels or water other than the seed's");
        }
        if (pair.profile.as_str(), pair.difficulty) != ("base:faithful", 1) {
            return refuse("not base:faithful at difficulty Normal");
        }
        if pair.days != goals.days {
            return refuse(&format!("to day {}, not {}", pair.days, goals.days));
        }
        if !pair.games.is_empty() && pair.factions != [u32::from(town); 2] {
            return refuse("not the seed's one town type on both sides");
        }
        let key = (
            pair.size.as_str(),
            pair.seed,
            pair.generator.as_str(),
            pair.game,
        );
        if results.insert(key, pair).is_some() {
            return refuse("there twice");
        }
    }
    Ok(results)
}

impl Goals {
    /// The games of this size that are judged.
    fn sample<'a>(&self, results: &Results<'a>) -> Result<Sample<'a>, String> {
        let mut sample = Sample {
            last: FIRST_SEED,
            left_out: Vec::new(),
            maps: Default::default(),
        };
        let names = [ORIGINAL, CUSTOM[0], CUSTOM[1]];
        let mut seed = FIRST_SEED;
        while sample.maps[0].len() < self.maps {
            let of = |name, game| results.get(&(self.size, seed, name, game)).copied();
            let pairs = |name| (0..self.pairs).filter_map(move |game| of(name, game));
            if let Some(pair) = names.iter().flat_map(|&n| pairs(n)).find(|p| p.unfit) {
                let (generator, note) = (&pair.generator, &pair.note);
                (sample.left_out).push(format!("{seed} ({generator}: {note})"));
                seed += 1;
                continue;
            }
            let done = sample.maps[0].len();
            for (name, maps) in names.into_iter().zip(&mut sample.maps) {
                let map: Vec<&Pair> = pairs(name).collect();
                if map.len() < self.pairs as usize {
                    return Err(format!(
                        "not the goals' sample: {}: {} of {} maps with {} pairs: seed {seed} by {name} has {}",
                        self.size,
                        done,
                        self.maps,
                        self.pairs,
                        map.len()
                    ));
                }
                for pair in &map {
                    let whole = pair.games.iter().all(|g| g.outcome == Outcome::Played);
                    if pair.games.len() != 2 || !whole {
                        let game = pair.games.iter().find(|g| g.outcome != Outcome::Played);
                        return Err(format!(
                            "a game without a score, which the goals do not say how to count: {} seed {seed} by \
                             {name}, pair {}: {}",
                            self.size,
                            pair.game,
                            game.map_or(&pair.note, |g| &g.note)
                        ));
                    }
                }
                maps.push(map);
            }
            sample.last = seed;
            seed += 1;
        }
        Ok(sample)
    }
}

impl Figures {
    fn new(maps: &[Vec<&Pair>]) -> Self {
        let mut of = Self {
            squares: Vec::new(),
            undecided: Vec::new(),
            early: Vec::new(),
            games: 0,
            counts: [0; 2],
            median: 0,
            helped: 0,
        };
        let mut days = Vec::new();
        for pairs in maps {
            let won: Vec<f64> = (pairs.iter())
                .map(|pair| {
                    let score = |winner: Option<u8>| winner.map_or(0.0, |w| 0.5 - f64::from(w));
                    mean(&[0, 1].map(|k| score(pair.games[k].winner)))
                })
                .collect();
            of.squares.extend(square(&won));
            let games = || pairs.iter().flat_map(|pair| &pair.games);
            let n = games().count();
            let undecided = games().filter(|g| g.winner.is_none()).count();
            let early = games()
                .filter(|g| g.winner.is_some() && g.day <= EARLY)
                .count();
            of.undecided.push(undecided as f64 / n as f64);
            of.early.push(early as f64 / n as f64);
            of.games += n;
            of.counts[0] += undecided;
            of.counts[1] += early;
            of.helped += games().filter(|g| g.problems > 0).count();
            days.extend(games().filter(|g| g.winner.is_some()).map(|g| g.day));
        }
        days.sort_unstable();
        of.median = days.get(days.len() / 2).copied().unwrap_or(0);
        of
    }

    fn spread(&self) -> f64 {
        mean(&self.squares).max(0.0).sqrt()
    }

    /// How much this one's square is above `original`'s, and the difference's standard error.
    fn above(&self, original: &Self) -> (f64, f64) {
        let of: Vec<f64> = (self.squares.iter().zip(&original.squares))
            .map(|(a, b)| a - b)
            .collect();
        (mean(&of), standard_error(&of))
    }

    /// The rows of the goals of a size by a generator, judged where `original` is given to compare with; the
    /// goals missed.
    fn rows(
        &self,
        table: &mut String,
        (goals, limits): (&Goals, &Limits),
        name: &str,
        original: Option<&Self>,
    ) -> Vec<String> {
        let Goals { size, days, .. } = goals;
        let mut missed = Vec::new();
        let mut row = |goal: &str, number: String, error: String, limit: String, met: bool| {
            let word = match (original, met) {
                (None, _) => "-",
                (_, true) => "met",
                (_, false) => "**missed**",
            };
            if original.is_some() && !met {
                missed.push(format!("{size}, {goal}"));
            }
            let limit = if original.is_some() { &limit } else { "-" };
            let _ = writeln!(
                table,
                "| {size} | {name} | {goal} | {number} | {error} | {limit} | {word} |"
            );
        };
        let (own, error) = (mean(&self.squares), standard_error(&self.squares));
        let spread = format!("{:.3} (square {own:.5})", self.spread());
        let of_square = format!("{error:.5} of the square");
        match (limits.even, original) {
            (Even::Spread(most), _) => row(
                "spread",
                spread,
                of_square,
                format!("{most}"),
                own <= most * most + ROUNDING,
            ),
            (Even::AsOriginal, None) => row("spread", spread, of_square, String::new(), true),
            (Even::AsOriginal, Some(original)) => {
                let (above, error) = self.above(original);
                row(
                    "square above the original's",
                    format!("{above:+.5}"),
                    format!("{error:.5}"),
                    format!("two errors, {:.5}", ERRORS * error),
                    above <= ERRORS * error + ROUNDING,
                );
            }
        }
        let shares = [
            (
                format!("undecided after day {days}"),
                &self.undecided,
                limits.undecided,
            ),
            (format!("over by day {EARLY}"), &self.early, limits.early),
        ];
        for ((goal, share, most), count) in shares.into_iter().zip(self.counts) {
            row(
                &goal,
                format!("{:.2} %", 100.0 * count as f64 / self.games as f64),
                format!("{:.2} %", 100.0 * standard_error(share)),
                format!("{most} %"),
                100 * count <= most * self.games,
            );
        }
        missed
    }

    /// What is said of this one's evenness beside `original`'s.
    fn against(&self, original: &Self, size: &str, name: &str) -> String {
        let (above, error) = self.above(original);
        let more_even = above < -ERRORS * error - ROUNDING;
        let base = mean(&original.squares).max(0.0);
        let mut text = format!(
            "- {size}, {name}, spread {:.3} against the original's {:.3}: the square is {:.5} {}, two standard \
             errors are {:.5}. \"More even than the original's\" may {}be said.",
            self.spread(),
            original.spread(),
            above.abs(),
            if above > 0.0 { "above" } else { "below" },
            ERRORS * error,
            if more_even { "" } else { "not " },
        );
        let seen = SEEN * error;
        let _ = write!(
            text,
            " The sample shows a true difference of {seen:.5} four times in five: a spread of {:.2}",
            (base + seen).sqrt()
        );
        let _ = if base > seen {
            writeln!(text, " or {:.2}.", (base - seen).sqrt())
        } else {
            writeln!(text, "; one more even could not be shown that surely.")
        };
        text
    }
}
