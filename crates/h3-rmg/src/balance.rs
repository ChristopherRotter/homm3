//! The custom generator's strategic balance (E30, phase 2), measured on a finished map
//! ([`BalanceObjective`], RMG-AIM-020 to -028): how unequal the starts are in what a player
//! counts, the treasure, mines and towns it gets to first, its wood and ore, the enemy at its
//! door. One flood per start ([`travel`], RMG-AIM-020) says when its heroes stand where, the
//! guards on the way included; the measures only compare those times.
//!
//! They are proxies for who wins, few and each one a player would name, and never the verdict:
//! that is simulated games' (E30's epic, decision 2). Integers only, as the layout's measures
//! ([`crate::objective`]): a map's measure is the same on every platform (ADR-0003).

use alloc::vec::Vec;

use crate::generate::GeneratedMap;
use crate::generators::{Content, Reward};
use crate::objective::{WORST, error, share};
use crate::objectives::MAX_WEIGHT;
use crate::part::GeneratorKind;
use crate::settings::{COLOURS, MapSize, SettingsError};

mod travel;

use travel::{Land, WEEK};
pub use travel::{NEVER, Pace};

/// The worth of one, so that shares of it stay whole numbers.
const SCALE: u128 = 1_000;

/// Phase 2's strategic objectives (E30): what a fair map has little of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BalanceObjective {
    /// RMG-AIM-021: the treasure the starts get to first is unequal.
    Treasure,
    /// RMG-AIM-022: so is the mines' income.
    Mines,
    /// RMG-AIM-023: so are the towns, each start's own among them.
    Towns,
    /// RMG-AIM-024: the starts have wood and ore at different times.
    Basics,
    /// RMG-AIM-025: enemies reach the starts at different times.
    Rush,
    /// RMG-AIM-026: two enemies start close to each other.
    Close,
    /// RMG-AIM-027: starts no enemy fights, neither reaching the other, and players without one.
    Shut,
}

impl BalanceObjective {
    /// Every objective, in the order of the ids ([`BalanceMeasure::scores`]'s and
    /// [`Fairness::weights`]').
    pub const ALL: [Self; 7] = [
        Self::Treasure,
        Self::Mines,
        Self::Towns,
        Self::Basics,
        Self::Rush,
        Self::Close,
        Self::Shut,
    ];

    /// Its name, as tables and presets give it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Treasure => "treasure",
            Self::Mines => "mines",
            Self::Towns => "towns",
            Self::Basics => "basics",
            Self::Rush => "rush",
            Self::Close => "close",
            Self::Shut => "shut",
        }
    }
}

/// How a map is judged: the numbers of the measure, of the objective generator's configuration a
/// part ([`crate::Objectives::fairness`]). The default is E30's decision (2026-12-22), the armies'
/// growth an estimate until simulated games say more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fairness {
    /// How heroes travel and armies grow.
    pub pace: Pace,
    /// The days that count. A place taken on day `t` is worth its value times the rest of them: a
    /// mine's income until then, a treasure's use.
    pub horizon: u32,
    /// The days behind the first within which a start still contests a place.
    pub contest: u32,
    /// The days within which the first wood and ore mines count (RMG-AIM-024).
    pub basics: u32,
    /// The days two enemies should be apart (RMG-AIM-026).
    pub apart: u32,
    /// A mine's worth by its resource, wood 0 to gold 6: its day's income in gold.
    pub mines: [u32; 7],
    /// Each objective's weight in the total, in [`BalanceObjective::ALL`]'s order.
    pub weights: [u32; BalanceObjective::ALL.len()],
    /// Each objective's greatest score accepted, in ten-thousandths: a map above it is made again
    /// (RMG-AIM-029). None: unbounded. A bound holds without a weight too.
    pub bounds: [Option<u16>; BalanceObjective::ALL.len()],
}

/// The most days any part of the measure may ask for: 16 weeks, four times the default's horizon.
pub const MAX_DAYS: u32 = 112;

/// The ranges of a [`Fairness`]' numbers from outside, each with its name (ADR-0008). None of the
/// sums and products of the measure overflows inside them: an amount is a price below 2³² in
/// thousandths times a share of the days, in `u128`, and summed over fewer places than a map
/// has cells (41 472) below 2⁵⁸. A time past `u32` is [`NEVER`].
const DAY: [u32; 2] = [1, 100_000];
const PRICE: [u32; 2] = [1, 10_000];
const PICKUP: [u32; 2] = [1, 10];
const DAYS: [u32; 2] = [1, MAX_DAYS];
const HOME: [u32; 2] = [0, 7];
const INCOME: [u32; 2] = [0, 1_000_000];
const ARMY: [u32; 2] = [0, 1_000_000_000];

impl Fairness {
    /// Checks what comes from outside: the weights, the bounds, then every number's range and
    /// that no army shrinks from one week to the next.
    ///
    /// # Errors
    ///
    /// The first [`SettingsError`] in that order.
    pub fn check(&self) -> Result<(), SettingsError> {
        let objectives = || BalanceObjective::ALL.into_iter();
        let most = u32::from(MAX_WEIGHT);
        if let Some((objective, weight)) = objectives().zip(self.weights).find(|w| w.1 > most) {
            return Err(SettingsError::BalanceWeight { objective, weight });
        }
        let above = |bound: u16| u32::from(bound) > WORST;
        if let Some((objective, bound)) = (objectives().zip(self.bounds))
            .find_map(|(o, bound)| Some((o, bound.filter(|&b| above(b))?)))
        {
            return Err(SettingsError::BalanceBound { objective, bound });
        }
        let pace = &self.pace;
        let numbers: [(&'static str, &[u32], [u32; 2]); 13] = [
            ("horizon", &[self.horizon], DAYS),
            ("contest", &[self.contest], DAYS),
            ("basics", &[self.basics], DAYS),
            ("apart", &[self.apart], DAYS),
            ("mines", &self.mines, INCOME),
            ("day", &[pace.day], DAY),
            ("land", &pace.land, PRICE),
            ("water", &[pace.water], PRICE),
            ("roads", &pace.roads, PRICE),
            ("native", &[pace.native], PRICE),
            ("pickup", &[pace.pickup], PICKUP),
            ("homes", &pace.homes, HOME),
            ("armies", &pace.beats, ARMY),
        ];
        for (name, values, [least, most]) in numbers {
            if let Some(&value) = values.iter().find(|&&v| !(least..=most).contains(&v)) {
                return Err(SettingsError::Fairness {
                    name,
                    value,
                    least,
                    most,
                });
            }
        }
        if !pace.beats.is_sorted() {
            return Err(SettingsError::Armies(pace.beats));
        }
        Ok(())
    }
}

impl Fairness {
    /// The default for a map of `size`: two enemies four days apart are far enough on a small map,
    /// where by a week four maps in five would be too close (E30 decision 22).
    // rule: RMG-AIM-026
    pub fn of(size: MapSize) -> Self {
        let apart = match size {
            MapSize::Small => 4,
            MapSize::Medium | MapSize::Large | MapSize::ExtraLarge => WEEK,
        };
        Self {
            apart,
            ..Self::default()
        }
    }
}

impl Default for Fairness {
    fn default() -> Self {
        Self {
            pace: Pace::default(),
            horizon: 4 * WEEK,
            contest: 1,
            basics: WEEK,
            apart: WEEK,
            mines: [500, 500, 500, 500, 500, 500, 1_000],
            weights: [3, 2, 2, 2, 2, 1, 4],
            bounds: [None; BalanceObjective::ALL.len()],
        }
    }
}

/// A player's start: its main town, where its first hero stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Start {
    /// Its colour.
    pub colour: usize,
    /// Its side: its team on a map with teams, else its colour.
    pub side: usize,
    /// Its zone's byte: the zone generator's index.
    pub zone: u8,
    /// Its town's entrance, a cell's index ([`crate::Cells::cells`]).
    pub cell: usize,
    /// The terrain its town is at home on.
    pub home: u32,
}

/// What a place gives who takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prize {
    /// A mine of this resource (its subclass), wood 0 to gold 6.
    Mine(u32),
    /// A treasure worth so much: the generator's value or, for one the generator does not price,
    /// its creatures' AI value (a dwelling's of one week).
    Treasure(u32),
    /// A town.
    Town,
}

/// A place worth going to, and when each start takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// Its object.
    pub object: usize,
    /// What it gives.
    pub prize: Prize,
    /// Its entrance, a cell's index.
    pub cell: usize,
    /// Per start the time ([`Pace::day`]) a hero first visits it; [`NEVER`] where none can.
    pub times: Vec<u32>,
}

/// A map's starts and when their heroes stand where (RMG-AIM-020).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Travels {
    /// The players and computers asked for. The original starts one fewer where a start zone's
    /// town finds no place.
    pub players: usize,
    /// The starts, by colour.
    pub starts: Vec<Start>,
    /// Per start and cell the time a hero first stands there; [`NEVER`] where none can.
    pub times: Vec<Vec<u32>>,
    /// The mines, treasures and towns, in this order, each kind as placed.
    pub sites: Vec<Site>,
}

/// `map`'s starts: the colours that play, at their main towns.
fn starts(map: &GeneratedMap, pace: &Pace) -> Vec<Start> {
    let colours = &map.colours;
    let start = |colour: usize| {
        let [x, y, z] = colours.start(colour)?;
        let cell = map.cells.index(x, y, z)?;
        let town = map.cells.objects_of(cell).first();
        let town = town.and_then(|&o| map.objects.placed().get(o as usize));
        let kind = town.map_or(0, |o| o.subclass as usize);
        Some(Start {
            colour,
            side: match map.teams.count {
                0 => colour,
                _ => usize::from(map.teams.of[colour]),
            },
            zone: map.cells.cells()[cell].zone_byte(),
            cell,
            home: pace.homes[kind % pace.homes.len()],
        })
    };
    (0..COLOURS).filter_map(start).collect()
}

/// The wandering monsters of `map`, each its object and its strength: its count times its AI
/// value.
fn guards(map: &GeneratedMap) -> Vec<(usize, u32)> {
    [
        &map.connected.monsters,
        &map.mined.monsters,
        &map.treasured.monsters,
    ]
    .into_iter()
    .flatten()
    .filter_map(|m| {
        let creature = map.objects.placed().get(m.object)?.subclass;
        Some((m.object, map.generators.worth(creature, m.count)))
    })
    .collect()
}

/// What the treasure `content` of the generator `generator`, an object of `subclass`, is worth: the
/// generator's value, but where it prices none (a dwelling, creatures in Pandora's Box) or
/// halves it by hand (a Seer's creatures, two thirds) the creatures' AI value. A Keymaster's
/// Tent gives nothing: what it opens is counted where it stands.
// rule: RMG-AIM-021
fn worth(map: &GeneratedMap, content: &Content, generator: usize, subclass: u32) -> u32 {
    let generators = &map.generators;
    let creatures = |creature: i32, count| generators.worth(creature.cast_unsigned(), count);
    match *content {
        Content::Tent { .. } => 0,
        Content::Plain(GeneratorKind::Dwelling) => generators.dwelling_worth(subclass),
        Content::Pandora(Reward::Creature { creature, count }) => creatures(creature, count),
        Content::Seer {
            reward: Reward::Creature { creature, count },
            ..
        } => creatures(creature, count) / 3 * 2,
        _ => {
            let priced = generators.generators().get(generator);
            priced.map_or(0, |g| g.value.max(0).cast_unsigned())
        }
    }
}

impl Travels {
    /// Floods `map` from every start at `pace`.
    // rule: RMG-AIM-020
    pub fn new(map: &GeneratedMap, pace: &Pace) -> Self {
        let objects = &map.objects;
        let land = Land::new(&map.cells, objects, &guards(map), pace);
        let starts = starts(map, pace);
        let times: Vec<Vec<u32>> = starts.iter().map(|s| land.flood(s.cell, s.home)).collect();
        let class = |object: usize| objects.placed().get(object).map_or(0, |o| o.subclass);
        let site = |(object, prize, owner): (usize, Prize, Option<usize>)| {
            let cell = land.entrance(objects, object)?;
            let time = |(s, times): (&Start, &Vec<u32>)| {
                if owner == Some(s.colour) {
                    0
                } else {
                    land.visited(times, cell, s.home)
                }
            };
            Some(Site {
                object,
                prize,
                cell,
                times: starts.iter().zip(&times).map(time).collect(),
            })
        };
        let mines = map.mined.mines.iter();
        let mines = mines.map(|&m| (m, Prize::Mine(class(m)), None));
        let treasures = map.treasured.treasures.iter().map(|t| {
            let value = worth(map, &t.content, t.generator, class(t.object));
            (t.object, Prize::Treasure(value), None)
        });
        let towns = map.placed.towns.iter();
        let towns = towns.map(|t| (t.object, Prize::Town, usize::try_from(t.owner).ok()));
        let sites = mines.chain(treasures).chain(towns);
        let sites = sites.filter_map(site).collect();
        Self {
            players: usize::from(map.settings.players) + usize::from(map.settings.computers),
            starts,
            times,
            sites,
        }
    }

    /// The time the first of `start`'s enemies stands at its town; [`NEVER`] when none can.
    // rule: RMG-AIM-025
    pub fn enemy(&self, start: usize) -> u32 {
        let own = &self.starts[start];
        self.starts
            .iter()
            .zip(&self.times)
            .filter(|(s, _)| s.side != own.side)
            .map(|(_, times)| times[own.cell])
            .min()
            .unwrap_or(NEVER)
    }
}

/// What a start gets, what the measure compares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StartMeasure {
    /// The start.
    pub start: Start,
    /// Its share of the treasure, of the mines' income and of the towns (in thousandths; a treasure
    /// in its value, a mine in a day's gold, a town as one), each place weighed by the days
    /// it holds it of those that count ([`Fairness::horizon`]).
    pub treasure: u64,
    /// The same of the mines.
    pub mines: u64,
    /// The same of the towns.
    pub towns: u64,
    /// How soon it has wood and ore, in ten-thousandths: the whole at once, nothing after
    /// [`Fairness::basics`] days or never.
    pub basics: u64,
    /// The time of the first enemy at its town, at most the days that count.
    pub enemy: u64,
    /// Whether no enemy reaches it and it reaches none in the days that count.
    pub shut: bool,
}

/// A finished map's strategic balance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BalanceMeasure {
    /// Each objective's score, in [`BalanceObjective::ALL`]'s order: 0 fair, [`WORST`] the worst.
    pub scores: [u32; BalanceObjective::ALL.len()],
    /// What each start gets.
    pub starts: Vec<StartMeasure>,
}

/// Each start's share of a place it takes at `times`: the first's whole, but for the starts
/// less than `contest` behind it, which share it by how little they are behind. Its parts: the
/// weights, zero past the contest.
// rule: RMG-AIM-021, RMG-AIM-022, RMG-AIM-023
fn claims(times: &[u32], contest: u32) -> Vec<u32> {
    let first = times.iter().copied().min().unwrap_or(NEVER);
    let weight = |&t: &u32| match t {
        NEVER => 0,
        t => contest.max(1).saturating_sub(t - first),
    };
    times.iter().map(weight).collect()
}

impl BalanceMeasure {
    /// Measures `map` as `fairness` judges.
    pub fn new(map: &GeneratedMap, fairness: &Fairness) -> Self {
        Self::of(&Travels::new(map, &fairness.pace), fairness)
    }

    /// Measures `travels`, flooded at `fairness`' pace.
    // rule: RMG-AIM-021, RMG-AIM-022, RMG-AIM-023, RMG-AIM-024, RMG-AIM-025, RMG-AIM-026
    // rule: RMG-AIM-027, RMG-AIM-028
    pub fn of(travels: &Travels, fairness: &Fairness) -> Self {
        let pace = &fairness.pace;
        let (horizon, contest) = (pace.days(fairness.horizon), pace.days(fairness.contest));
        // The part of `days` left at `time`, of `whole`.
        let left = |time: u32, days: u32, whole: u128| {
            u128::from(days.saturating_sub(time)) * whole / u128::from(days.max(1))
        };
        let mut starts: Vec<StartMeasure> = (0..travels.starts.len())
            .map(|k| {
                let first = |kind: u32| {
                    let mines = travels.sites.iter();
                    let mines = mines.filter(|s| s.prize == Prize::Mine(kind));
                    let time = mines.map(|s| s.times[k]).min().unwrap_or(NEVER);
                    left(time, pace.days(fairness.basics), u128::from(WORST / 2))
                };
                let own = travels.starts[k];
                let enemy = travels.enemy(k);
                let foes = travels.starts.iter().filter(|s| s.side != own.side);
                let reached = foes.clone().any(|s| travels.times[k][s.cell] < horizon);
                StartMeasure {
                    start: own,
                    treasure: 0,
                    mines: 0,
                    towns: 0,
                    basics: (first(WOOD) + first(ORE)) as u64,
                    enemy: enemy.min(horizon).into(),
                    shut: foes.count() > 0 && enemy >= horizon && !reached,
                }
            })
            .collect();
        for site in &travels.sites {
            let weights = claims(&site.times, contest);
            let all: u128 = weights.iter().map(|&w| u128::from(w)).sum();
            for ((s, &weight), &time) in starts.iter_mut().zip(&weights).zip(&site.times) {
                let part = |worth: u32| {
                    let worth = u128::from(worth) * SCALE * u128::from(weight);
                    left(time, horizon, worth).checked_div(all).unwrap_or(0) as u64
                };
                match site.prize {
                    Prize::Treasure(value) => s.treasure += part(value),
                    Prize::Mine(kind) => {
                        s.mines += part(fairness.mines[kind as usize % fairness.mines.len()]);
                    }
                    Prize::Town => s.towns += part(1),
                }
            }
        }
        let apart = pace.days(fairness.apart);
        let near = (0..starts.len()).map(|k| travels.enemy(k)).min();
        let near = near.unwrap_or(NEVER);
        let shut = starts.iter().filter(|s| s.shut).count();
        let missing = travels.players.saturating_sub(starts.len());
        Self {
            scores: [
                spread(&starts, |s| s.treasure),
                spread(&starts, |s| s.mines),
                spread(&starts, |s| s.towns),
                spread(&starts, |s| s.basics),
                spread(&starts, |s| s.enemy),
                share(apart.saturating_sub(near).into(), apart.into()),
                share((shut + missing) as u128, (starts.len() + missing) as u128),
            ],
            starts,
        }
    }

    /// `objective`'s score.
    pub fn get(&self, objective: BalanceObjective) -> u32 {
        self.scores[objective as usize]
    }

    /// The scores' mean under `weights` ([`Fairness::weights`]), in ten-thousandths, half up; 0
    /// under none.
    // rule: RMG-AIM-028
    pub fn total(&self, weights: &[u32; BalanceObjective::ALL.len()]) -> u32 {
        let pairs = self.scores.iter().zip(weights);
        let sum: u128 = pairs.map(|(&s, &w)| u128::from(s) * u128::from(w)).sum();
        let all: u128 = weights.iter().map(|&w| u128::from(w)).sum();
        share(sum, all * u128::from(WORST))
    }
}

/// How unequal `what` is between the sides, 1 − the least side's / the greatest's: a side's is
/// its members' mean, so that allies pool what they get and a larger team is not a richer one. 0
/// with one side.
// rule: RMG-AIM-028
fn spread(starts: &[StartMeasure], what: impl Fn(&StartMeasure) -> u64) -> u32 {
    let mean = |side: usize| {
        let members = starts.iter().filter(|s| s.start.side == side);
        let count = members.clone().count() as u128;
        let sum: u128 = members.map(|s| u128::from(what(s))).sum();
        (sum * SCALE).checked_div(count).unwrap_or(0)
    };
    let sides = starts.iter().map(|s| mean(s.start.side));
    let least = sides.clone().min().unwrap_or(0);
    error(least, sides.max().unwrap_or(0))
}

/// The resources a start builds with first, by their mines' subclass.
const WOOD: u32 = 0;
const ORE: u32 = 2;

#[cfg(test)]
pub(crate) mod tests;
