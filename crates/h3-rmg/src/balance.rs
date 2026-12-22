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

use crate::cells::{Cells, FREE};
use crate::generate::GeneratedMap;
use crate::generators::{Content, Reward};
use crate::objective::{WORST, error, share};
use crate::objects::Objects;
use crate::part::GeneratorKind;
use crate::settings::COLOURS;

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

/// How a map is judged: every number of the measure a preset may set, with E30's proposals as the
/// default.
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
        let plays = colours.human[colour] || colours.computer[colour];
        let [x, y, z] = colours.main_towns[colour].filter(|_| plays)?;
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
pub(crate) fn worth(map: &GeneratedMap, content: &Content, generator: usize, subclass: u32) -> u32 {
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

/// What a map's obstacles do not change of its travels: its starts, its guards and its sites.
#[derive(Debug, Clone)]
pub struct TravelFrame {
    players: usize,
    starts: Vec<Start>,
    guards: Vec<(usize, u32)>,
    /// Each site's object and prize and, a town's, its owner's colour.
    sites: Vec<(usize, Prize, Option<usize>)>,
}

impl TravelFrame {
    /// `map`'s, its starts at home as `pace` has it.
    pub fn new(map: &GeneratedMap, pace: &Pace) -> Self {
        let objects = &map.objects;
        let class = |object: usize| objects.placed().get(object).map_or(0, |o| o.subclass);
        let mines = map.mined.mines.iter();
        let mines = mines.map(|&m| (m, Prize::Mine(class(m)), None));
        let treasures = map.treasured.treasures.iter().map(|t| {
            let value = worth(map, &t.content, t.generator, class(t.object));
            (t.object, Prize::Treasure(value), None)
        });
        let towns = map.placed.towns.iter();
        let towns = towns.map(|t| (t.object, Prize::Town, usize::try_from(t.owner).ok()));
        Self {
            players: usize::from(map.settings.players) + usize::from(map.settings.computers),
            starts: starts(map, pace),
            guards: guards(map),
            sites: mines.chain(treasures).chain(towns).collect(),
        }
    }

    /// The same with the guards of `map`'s passages between zones alone (feature `lab`).
    #[cfg(feature = "lab")]
    pub fn passages(mut self, map: &GeneratedMap) -> Self {
        let passage = |o: usize| map.connected.monsters.iter().any(|m| m.object == o);
        self.guards.retain(|&(o, _)| passage(o));
        self
    }

    /// Per cell the time its guards are beaten at `pace`, 0 unguarded (feature `lab`).
    #[cfg(feature = "lab")]
    pub fn opens(&self, cells: &Cells, objects: &Objects, pace: &Pace) -> Vec<u32> {
        Land::new(cells, objects, &self.guards, pace, FREE).opens()
    }

    /// Floods the map of `cells` and `objects` from every start at `pace`.
    // rule: RMG-AIM-020
    pub fn flood(&self, cells: &Cells, objects: &Objects, pace: &Pace) -> Travels {
        self.travels(
            &Land::new(cells, objects, &self.guards, pace, FREE),
            objects,
        )
    }

    /// The floods over `land`.
    fn travels(&self, land: &Land<'_>, objects: &Objects) -> Travels {
        let starts = &self.starts;
        let times: Vec<Vec<u32>> = starts.iter().map(|s| land.flood(s.cell, s.home)).collect();
        let site = |&(object, prize, owner): &(usize, Prize, Option<usize>)| {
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
        Travels {
            players: self.players,
            starts: starts.clone(),
            sites: self.sites.iter().filter_map(site).collect(),
            times,
        }
    }
}

/// A map whose obstacles change while its travels are watched (feature `lab`): a flood is needed only
/// where a change stirs one ([`Crossing::stirs`]).
#[cfg(feature = "lab")]
#[derive(Debug)]
pub struct Crossing<'a> {
    frame: &'a TravelFrame,
    objects: &'a Objects,
    land: Land<'a>,
}

#[cfg(feature = "lab")]
impl<'a> Crossing<'a> {
    /// The map of `cells` and `objects` as it is; what changes later is told ([`Crossing::close`]).
    pub fn new(
        frame: &'a TravelFrame,
        cells: &'a Cells,
        objects: &'a Objects,
        pace: &'a Pace,
    ) -> Self {
        let land = Land::new(cells, objects, &frame.guards, pace, FREE);
        Self {
            frame,
            objects,
            land,
        }
    }

    /// The cell of index `i` closed by an obstacle, or opened.
    pub fn close(&mut self, i: usize, closed: bool) {
        self.land.close(i, closed);
    }

    /// Whether the cells `changed` since `travels` may change more of them than their own times.
    pub fn stirs(&self, travels: &Travels, changed: &[usize]) -> bool {
        let floods = self.frame.starts.iter().zip(&travels.times);
        floods
            .into_iter()
            .any(|(s, t)| self.land.stirs(t, s.home, changed))
    }

    /// `travels` brought up to date with the cells `changed` since, and whether the times that change
    /// were enough or the whole map was flooded.
    pub fn update(&self, travels: &Travels, changed: &[usize]) -> (Travels, bool) {
        let mut new = travels.clone();
        let mut dirty = alloc::vec![false; travels.times.first().map_or(0, Vec::len)];
        for (start, times) in self.frame.starts.iter().zip(&mut new.times) {
            match self.land.update(times, start.home, changed) {
                Some(touched) => {
                    let round = touched.iter().flat_map(|&i| self.land.round(i));
                    round.for_each(|i| dirty[i] = true);
                }
                None => return (self.flood(), false),
            }
        }
        for site in new.sites.iter_mut().filter(|s| dirty[s.cell]) {
            let starts = self.frame.starts.iter().zip(&new.times);
            for (time, (start, times)) in site.times.iter_mut().zip(starts) {
                // A town is its owner's from the first day.
                if *time != 0 {
                    *time = self.land.visited(times, site.cell, start.home);
                }
            }
        }
        (new, true)
    }

    /// The travels as the map is now.
    pub fn flood(&self) -> Travels {
        self.frame.travels(&self.land, self.objects)
    }
}

impl Travels {
    /// Floods `map` from every start at `pace`.
    pub fn new(map: &GeneratedMap, pace: &Pace) -> Self {
        TravelFrame::new(map, pace).flood(&map.cells, &map.objects, pace)
    }

    /// Floods a map whose obstacles are planned, not yet built (feature `lab`): what the plan keeps
    /// free is walked, nothing else.
    #[cfg(feature = "lab")]
    pub fn planned(map: &GeneratedMap, pace: &Pace) -> Self {
        let (frame, open) = (TravelFrame::new(map, pace), FREE | crate::cells::KEPT);
        let land = Land::new(&map.cells, &map.objects, &frame.guards, pace, open);
        frame.travels(&land, &map.objects)
    }

    /// Floods `map` as if nobody guarded a mine or a treasure (feature `lab`).
    #[cfg(feature = "lab")]
    pub fn unguarded(map: &GeneratedMap, pace: &Pace) -> Self {
        let frame = TravelFrame::new(map, pace).passages(map);
        frame.flood(&map.cells, &map.objects, pace)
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

/// What each start gains of a place worth `worth` it takes at `times`, in thousandths: its share
/// ([`claims`]) for the days that are left of those that count.
// rule: RMG-AIM-021, RMG-AIM-022, RMG-AIM-023
pub(crate) fn gains(times: &[u32], worth: u32, fairness: &Fairness) -> impl Iterator<Item = u64> {
    let pace = &fairness.pace;
    let horizon = pace.days(fairness.horizon);
    let weights = claims(times, pace.days(fairness.contest));
    let all: u128 = weights.iter().map(|&w| u128::from(w)).sum();
    weights.into_iter().zip(times).map(move |(weight, &time)| {
        let whole = u128::from(worth) * SCALE * u128::from(weight);
        left(time, horizon, whole).checked_div(all).unwrap_or(0) as u64
    })
}

/// The part of `days` left at `time`, of `whole`.
fn left(time: u32, days: u32, whole: u128) -> u128 {
    u128::from(days.saturating_sub(time)) * whole / u128::from(days.max(1))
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
        let horizon = pace.days(fairness.horizon);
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
            let worth = match site.prize {
                Prize::Treasure(value) => value,
                Prize::Mine(kind) => fairness.mines[kind as usize % fairness.mines.len()],
                Prize::Town => 1,
            };
            for (s, gain) in starts.iter_mut().zip(gains(&site.times, worth, fairness)) {
                *match site.prize {
                    Prize::Treasure(_) => &mut s.treasure,
                    Prize::Mine(_) => &mut s.mines,
                    Prize::Town => &mut s.towns,
                } += gain;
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
mod tests;
