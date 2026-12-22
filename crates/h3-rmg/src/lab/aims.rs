//! The objects placed for balance (feature `lab`; E30 increment 6's research), in ways of different
//! kinds, each on a map under way ([`LabMap`]):
//!
//! - **tries** of steps 4 to 9 (towns, connections, mines), judged on the plan before the treasure;
//! - **zones**: a zone's mines or treasure drawn several times, the draws of all zones chosen
//!   together. Each draw is the original's own step, so nothing it promises is touched;
//! - **places**: each pile put where it helps the start that has least, among the places the
//!   original's rule finds good ([`LabAims::reach`]), in place of the farthest alone;
//! - **swaps**: on the finished map, treasures of one zone and one footprint exchanged, the guards
//!   counted again for what they now guard;
//! - **guards**: their counts set within the quarter up or down the original draws.
//!
//! Integers only, every tie broken by an index: what a port would do.

use alloc::collections::BTreeSet;
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;
use core::ops::Range;

use h3_content::{RMG_PILE_GUARD_SHIFT, RMG_PILE_UNGUARDED, RMG_PILE_WAY_IN_OTHER_ZONE};
use h3_kernel::rng::CrtRand;

use super::made::{Counts, LabMap};
use crate::balance::{
    BalanceMeasure, BalanceObjective, Fairness, NEVER, Prize, Travels, gains, worth,
};
use crate::choose::ChooseInput;
use crate::generate::{GenerateError, GeneratedMap, NoTrace, Stream};
use crate::generators::Content;
use crate::hooks::quest_artifacts;
use crate::layout::trunc_sqrt;
use crate::mines::{MineInput, Mined, Mining};
use crate::objective::{WORST, error};
use crate::objects::{NEIGHBOURS, Objects};
use crate::obstacles::{ObstacleFill, PlanMark};
use crate::painter::WATER;
use crate::pile::{Pile, from_above};
use crate::treasures::{
    BAND_LEAST_HIGH, BANDS, Band, PileInput, PileZone, SPACING, TreasureInput, Treasuring,
    WATER_SPACING,
};

/// How a map's objects are placed for balance; all zero: as the original does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LabAims {
    /// The tries of steps 4 to 9.
    pub tries: u32,
    /// The draws of a zone's mines, of its treasure.
    pub mines: u32,
    /// The draws of a zone's treasure.
    pub treasures: u32,
    /// The least share of the farthest place's distance, in per cent, at which a place is good
    /// enough for a pile; 0: the original's rule.
    pub reach: u32,
    /// Whether treasures are exchanged on the finished map.
    pub swaps: bool,
    /// Whether the guards' counts are set.
    pub guards: bool,
}

/// A stage of [`LabMap::searched`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabStage {
    /// Everything after this step made again.
    After(u8),
    /// One in so many of the guards' counts drawn again.
    Counts(u32),
    /// Two treasures exchanged.
    Swap,
    /// The caller's moves on the obstacles, in one go ([`LabHooks::moves`]).
    Moves,
}

/// What a search asks of its caller.
pub trait LabHooks {
    /// What the finished map `map` costs.
    fn cost(&mut self, map: &GeneratedMap) -> u64;
    /// What its look costs with it.
    fn look(&mut self, map: &GeneratedMap) -> u64;
    /// The marks to set before step 11 in place of what `plan`, the map at step 10's end, has, read
    /// off `map`, finished as the original would have it; empty: it stays.
    fn mend(&mut self, _plan: &mut LabMap<'_>, _map: &GeneratedMap) -> Vec<(usize, PlanMark)> {
        Vec::new()
    }
    /// `moves` moves on the obstacles `fill` after the roads of the finished map `map`, whose plan
    /// was `plan` with the marks `mended` set.
    fn moves(
        &mut self,
        _plan: (&mut LabMap<'_>, &[(usize, PlanMark)]),
        _map: &GeneratedMap,
        _fill: &mut ObstacleFill<'_>,
        _moves: u32,
    ) {
    }
}

/// A search on a layout under way: the best map so far and what its next stage starts from.
#[derive(Clone)]
#[allow(missing_debug_implementations)] // As [`LabMap`].
pub struct LabSearch<'a> {
    best: LabMap<'a>,
    /// The best map after each step a stage may start from.
    at: Vec<(u8, Rc<LabMap<'a>>)>,
    /// The marks [`LabHooks::mend`] set in it.
    mended: Vec<(usize, PlanMark)>,
    least: u64,
    looks: u64,
}

/// A map made whole with its snapshots and the marks set in its plan.
type Whole<'a> = (Vec<(u8, Rc<LabMap<'a>>)>, Vec<(usize, PlanMark)>);

impl<'a> LabSearch<'a> {
    /// `map` finished, `keep` the steps some stage starts from: 10 and 14 for [`LabStage::Moves`].
    ///
    /// # Errors
    ///
    /// A step's own.
    pub fn new(
        mut map: LabMap<'a>,
        keep: &BTreeSet<u8>,
        how: (&LabAims, &Fairness),
        hooks: &mut dyn LabHooks,
    ) -> Result<Self, GenerateError> {
        let first = keep.contains(&map.step).then(|| Rc::new(map.clone()));
        let first = first.map(|m| (m.step, m));
        let (kept, mended) = Self::make(&mut map, keep, how, hooks)?;
        let looks = hooks.look(&map.map);
        Ok(Self {
            least: hooks.cost(&map.map) + looks,
            looks,
            best: map,
            at: first.into_iter().chain(kept).collect(),
            mended,
        })
    }

    /// The best map so far.
    pub const fn best(&self) -> &LabMap<'a> {
        &self.best
    }

    /// `one` finished: what it was after each step of `keep` still to come. Where the caller mends
    /// the plan, the steps from 11 on are made again with it, from the same draws.
    fn make(
        one: &mut LabMap<'a>,
        keep: &BTreeSet<u8>,
        (aims, fairness): (&LabAims, &Fairness),
        hooks: &mut dyn LabHooks,
    ) -> Result<Whole<'a>, GenerateError> {
        let (mut kept, from) = (Vec::new(), one.step);
        for &step in keep.iter().filter(|&&s| s > from) {
            one.on(aims, fairness, step)?;
            kept.push((step, Rc::new(one.clone())));
        }
        one.on(aims, fairness, 15)?;
        let Some(ten) = kept.iter().find(|k| k.0 == 10) else {
            return Ok((kept, Vec::new()));
        };
        let mut plan = LabMap::clone(&ten.1);
        let mended = hooks.mend(&mut plan, &one.map);
        if mended.is_empty() {
            return Ok((kept, mended));
        }
        kept.retain(|k| k.0 < 10);
        let mut again = plan;
        let mut marks = again.obstacle_plan();
        mended.iter().for_each(|&(i, mark)| marks.set(i, mark));
        kept.push((10, Rc::new(again.clone())));
        for &step in keep.iter().filter(|&&s| s > 10) {
            again.to(step)?;
            kept.push((step, Rc::new(again.clone())));
        }
        again.to(15)?;
        *one = again;
        Ok((kept, mended))
    }

    fn at(&self, step: u8) -> Option<Rc<LabMap<'a>>> {
        let at = self.at.iter().find(|a| a.0 == step)?;
        Some(Rc::clone(&at.1))
    }

    /// The tries `tries` of the stage `k`, each from the best map so far: everything after a step
    /// made again from other draws ([`LabStage::After`]), or the finished map changed a little; what
    /// costs least is kept: its cost and, where more than the guards' counts changed, its look's.
    /// A stage may be run in parts. Of [`LabStage::Moves`] the tries are the moves of one run.
    pub fn stage(
        &mut self,
        (k, stage): (usize, LabStage),
        tries: Range<u32>,
        keep: &BTreeSet<u8>,
        how: (&LabAims, &Fairness),
        seed: u32,
        hooks: &mut dyn LabHooks,
    ) {
        if stage == LabStage::Moves {
            self.moved(tries.end, hooks);
            return;
        }
        for t in tries {
            let seed = mixed(seed, k, t);
            let (mut one, mut kept) = match stage {
                LabStage::After(step) => match self.at(step) {
                    Some(map) => (LabMap::clone(&map), None),
                    None => continue,
                },
                _ => (self.best.clone(), None),
            };
            match stage {
                LabStage::After(_) => {
                    one.reseed(seed);
                    match Self::make(&mut one, keep, how, hooks) {
                        Ok(whole) => kept = Some(whole),
                        Err(_) => continue,
                    }
                }
                LabStage::Counts(part) => one.redraw_some_guards(seed, part),
                LabStage::Swap | LabStage::Moves => {
                    if !one.swap_one(seed) {
                        continue;
                    }
                }
            }
            let look = match stage {
                LabStage::Counts(_) => self.looks,
                _ => hooks.look(&one.map),
            };
            if self.take(one, look, hooks)
                && let Some((kept, mended)) = kept
            {
                for (step, map) in kept {
                    self.at.retain(|a| a.0 != step);
                    self.at.push((step, map));
                }
                self.mended = mended;
            }
        }
    }

    /// The caller's moves on the obstacles once the roads lie, the rivers after them; the guards'
    /// counts are the best map's.
    fn moved(&mut self, moves: u32, hooks: &mut dyn LabHooks) {
        let (Some(ten), Some(roads)) = (self.at(10), self.at(14)) else {
            return;
        };
        let mut plan = LabMap::clone(&ten);
        let mut one = LabMap::clone(&roads);
        one.count_as(&self.best);
        let (best, mended) = (&self.best.map, &self.mended);
        one.obstacle_fill(&mut |fill| {
            hooks.moves((&mut plan, mended), best, fill, moves);
        });
        let roads = Rc::new(one.clone());
        if one.to(15).is_ok() {
            let look = hooks.look(&one.map);
            if self.take(one, look, hooks) {
                self.at.retain(|a| a.0 != 14);
                self.at.push((14, roads));
            }
        }
    }

    /// `one` the best map if it costs less.
    fn take(&mut self, one: LabMap<'a>, look: u64, hooks: &mut dyn LabHooks) -> bool {
        let now = hooks.cost(&one.map) + look;
        let less = now < self.least;
        if less {
            (self.least, self.looks, self.best) = (now, look, one);
        }
        less
    }
}

/// The seed of draw `t` of zone `g` (splitmix64's mixing).
fn mixed(seed: u32, g: usize, t: u32) -> u32 {
    let mut z = u64::from(seed) << 32 ^ (g as u64) << 16 ^ u64::from(t);
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) & 0x7FFF_FFFF) as u32
}

/// 1 − the least / the greatest.
fn spread(of: &[u64]) -> u32 {
    let least = of.iter().min().copied().unwrap_or(0);
    let most = of.iter().max().copied().unwrap_or(0);
    error(least.into(), most.into())
}

/// Per zone one of its `options`, `cost` (of the chosen's indices) least: from the first of each,
/// one zone changed at a time, then two, until nothing gains.
fn chosen(options: &[usize], from: Vec<usize>, cost: impl Fn(&[usize]) -> u64) -> Vec<usize> {
    let mut at = from;
    let mut best = cost(&at);
    loop {
        let before = best;
        for g in 0..options.len() {
            for t in 0..options[g] {
                let was = core::mem::replace(&mut at[g], t);
                let now = cost(&at);
                if now < best {
                    best = now;
                } else {
                    at[g] = was;
                }
            }
        }
        if best < before {
            continue;
        }
        'pairs: for g in 0..options.len() {
            for h in g + 1..options.len() {
                for (t, u) in (0..options[g]).flat_map(|t| (0..options[h]).map(move |u| (t, u))) {
                    let was = (at[g], at[h]);
                    (at[g], at[h]) = (t, u);
                    let now = cost(&at);
                    if now < best {
                        best = now;
                        break 'pairs;
                    }
                    (at[g], at[h]) = was;
                }
            }
        }
        if best == before {
            return at;
        }
    }
}

/// When each start first stands beside the entrance (x, y, z) of an object to come, by the flood
/// `travels` made before it was placed.
fn beside(map: &LabMap<'_>, travels: &Travels, [x, y, z]: [i32; 3], above: bool) -> Vec<u32> {
    let cells = &map.map.cells;
    let near = |times: &Vec<u32>| {
        let ways = (0..NEIGHBOURS.len()).filter(|k| above || !(5..8).contains(k));
        let on = ways.filter_map(|k| {
            let [dx, dy] = NEIGHBOURS[k];
            cells.index(x + dx, y + dy, z).map(|i| times[i])
        });
        on.min().unwrap_or(NEVER)
    };
    travels.times.iter().map(near).collect()
}

/// The entrance of the placed object `object`, and whether it is entered from above.
fn entrance(objects: &Objects, object: usize) -> Option<([i32; 3], bool)> {
    let o = objects.placed().get(object)?;
    let shape = objects.prototypes()[o.prototype].shape;
    let [x, y, z] = o.position;
    let at = [x - shape.entrance[0], y - shape.entrance[1], z];
    Some((at, from_above(objects, shape.class)))
}

impl LabMap<'_> {
    /// The map from step 3's end to step 15's as `aims` places its objects, judged by `fairness`,
    /// every draw from `seed`.
    ///
    /// # Errors
    ///
    /// A step's own, where no other try is left.
    pub fn aimed(
        &mut self,
        aims: &LabAims,
        fairness: &Fairness,
        seed: u32,
    ) -> Result<(), GenerateError> {
        if aims.tries > 0 {
            self.tried(aims.tries, fairness, seed)?;
        }
        if aims.mines > 0 && self.step < 8 {
            self.to(7)?;
            self.mines_by_zone(aims.mines, fairness, mixed(seed, 0, 8))?;
        }
        self.on(aims, fairness, 15)?;
        if aims.swaps || aims.guards {
            self.polished(aims, fairness);
        }
        Ok(())
    }

    /// The steps up to `last`, step 10 as `aims` places the treasure.
    fn on(&mut self, aims: &LabAims, fairness: &Fairness, last: u8) -> Result<(), GenerateError> {
        self.to(last.min(9))?;
        if self.step == 9 && last > 9 && (aims.reach > 0 || aims.treasures > 0) {
            // As the stream stands: other draws before it, other draws here.
            let seed = self.rand.rand() << 15 | self.rand.rand();
            if aims.reach > 0 {
                self.treasures_by_place(aims.reach, fairness, seed)?;
            } else {
                self.treasures_by_zone(aims.treasures, fairness, seed)?;
            }
        }
        self.to(last)
    }

    /// Two treasures of one zone and one footprint, drawn from `seed`, exchanged, their piles'
    /// guards counted for what they guard then; whether two were found.
    fn swap_one(&mut self, seed: u32) -> bool {
        let mut rand = CrtRand::new(seed);
        let lying = self.lying(None);
        let watch = self.watches();
        let mut draw = |of: usize| {
            let wide = rand.rand() << 15 | rand.rand();
            wide as usize % of.max(1)
        };
        for _ in 0..200 {
            let i = draw(lying.len());
            let Some(a) = lying.get(i).filter(|a| a.free) else {
                continue;
            };
            let like = |b: &&Lying| {
                b.free
                    && b.pile != a.pile
                    && b.zone == a.zone
                    && b.form == a.form
                    && b.value != a.value
            };
            let others: Vec<&Lying> = lying.iter().filter(like).collect();
            let Some(b) = others.get(draw(others.len())) else {
                continue;
            };
            let (p, q) = (a.pile, b.pile);
            let [x, y] = [a, *b].map(|l| self.pile_value(l.pile, l.object));
            let piles = self.map.treasured.groups.piles();
            let (to_p, to_q) = (piles[p].value() - x + y, piles[q].value() - y + x);
            let (Some(at_p), Some(at_q)) = (
                self.watched(&watch[p], to_p, a.zone),
                self.watched(&watch[q], to_q, b.zone),
            ) else {
                continue;
            };
            for w in [at_p, at_q].into_iter().flatten() {
                self.count(w.object, w.count);
            }
            self.exchange(a.object, b.object);
            return true;
        }
        false
    }

    /// Steps 4 to 9, or to 7 where the mines are drawn by zone after them, `tries` times from here;
    /// the fairest plan is kept. The first try is the run's own.
    fn tried(&mut self, tries: u32, fairness: &Fairness, seed: u32) -> Result<(), GenerateError> {
        let mut weights = fairness.weights;
        weights[BalanceObjective::Treasure as usize] = 0;
        let mut best: Option<(u32, Self)> = None;
        let mut failed = None;
        for t in 0..tries {
            let mut one = self.clone();
            if t > 0 {
                one.reseed(mixed(seed, 1, t));
            }
            if let Err(e) = one.to(9) {
                failed = failed.or(Some(e));
                continue;
            }
            let travels = Travels::planned(&one.map, &fairness.pace);
            let total = BalanceMeasure::of(&travels, fairness).total(&weights);
            if best.as_ref().is_none_or(|b| total < b.0) {
                best = Some((total, one));
            }
        }
        match (best, failed) {
            (Some((_, one)), _) => *self = one,
            (None, Some(e)) => return Err(e),
            (None, None) => {}
        }
        Ok(())
    }

    /// Step 8 with every zone's mines drawn `tries` times.
    fn mines_by_zone(
        &mut self,
        tries: u32,
        fairness: &Fairness,
        seed: u32,
    ) -> Result<(), GenerateError> {
        let travels = Travels::planned(&self.map, &fairness.pace);
        let zones = self.map.zones.len();
        let (starts, half) = (travels.starts.len(), WORST / 2);
        let basics = fairness.pace.days(fairness.basics);
        // A draw's worth: each start's income, then when it has its first wood and ore.
        let measure = |map: &Self, from: usize| {
            let mut out = (vec![0u64; starts], vec![[basics; 2]; starts]);
            for (object, times) in map.mine_times(&travels, from, fairness) {
                let kind = map.map.objects.placed()[object].subclass as usize;
                let value = fairness.mines[kind % fairness.mines.len()];
                for (s, gain) in gains(&times, value, fairness).enumerate() {
                    out.0[s] += gain;
                }
                if let Some(k) = [0, 2].iter().position(|&k| k == kind) {
                    for (first, &time) in out.1.iter_mut().zip(&times) {
                        first[k] = first[k].min(time);
                    }
                }
            }
            out
        };
        let mut draws = Vec::with_capacity(zones);
        for g in 0..zones {
            let mut of = Vec::new();
            for t in 0..tries {
                let mut one = self.clone();
                one.zone_mines(g, mixed(seed, g, t))?;
                of.push(measure(&one, 0));
            }
            draws.push(of);
        }
        let options: Vec<usize> = draws.iter().map(Vec::len).collect();
        let weight = |o: BalanceObjective| u64::from(fairness.weights[o as usize]);
        let at = chosen(&options, vec![0; zones], |at| {
            let mut income = vec![0u64; starts];
            let mut first = vec![[basics; 2]; starts];
            for (g, &t) in at.iter().enumerate() {
                let (gain, firsts) = &draws[g][t];
                for s in 0..starts {
                    income[s] += gain[s];
                    for k in 0..2 {
                        first[s][k] = first[s][k].min(firsts[s][k]);
                    }
                }
            }
            let soon: Vec<u64> = (first.iter())
                .map(|f| {
                    let part = |t: u32| u64::from(basics - t) * u64::from(half);
                    (part(f[0]) + part(f[1])) / u64::from(basics.max(1))
                })
                .collect();
            weight(BalanceObjective::Mines) * u64::from(spread(&income))
                + weight(BalanceObjective::Basics) * u64::from(spread(&soon))
        });
        for (g, &t) in at.iter().enumerate() {
            self.zone_mines(g, mixed(seed, g, t as u32))?;
        }
        self.count_towns();
        self.step = 8;
        self.reseed(mixed(seed, zones, 0));
        Ok(())
    }

    /// Zone generator `g`'s mines, drawn from `seed`.
    fn zone_mines(&mut self, g: usize, seed: u32) -> Result<(), GenerateError> {
        let m = &mut self.map;
        let mut trace = NoTrace;
        let mut mining = Mining {
            stream: &mut Stream::from(CrtRand::new(seed), &mut trace),
            input: &MineInput {
                zones: &m.template.zones,
                gens: &m.zones,
                guards: self.frame.guards,
            },
            cells: &mut m.cells,
            objects: &mut m.objects,
            out: core::mem::take(&mut m.mined),
        };
        mining.zone_mines(g);
        let out: Mined = mining.out;
        m.mined = out;
        m.objects.take_fault().map_or(Ok(()), |fault| {
            Err(GenerateError::Objects { step: 8, fault })
        })
    }

    /// The mines from the `from`-th on, each with the times the starts take it: the way to it by
    /// `travels`, then its guard. A mine's guard is the monster below its entrance.
    fn mine_times(
        &self,
        travels: &Travels,
        from: usize,
        fairness: &Fairness,
    ) -> Vec<(usize, Vec<u32>)> {
        let m = &self.map;
        let time = |&object: &usize| {
            let ([x, y, z], above) = entrance(&m.objects, object)?;
            let below = m.cells.objects_at(x, y + 1, z);
            let guard = m.mined.monsters.iter();
            let guard = guard.rev().find(|g| below.contains(&(g.object as u32)));
            let opens = guard.map_or(0, |g| self.beaten(g.object, g.count, fairness));
            let mut times = beside(self, travels, [x, y, z], above);
            times.iter_mut().for_each(|t| *t = (*t).max(opens));
            Some((object, times))
        };
        m.mined.mines.iter().skip(from).filter_map(time).collect()
    }

    /// When armies beat `count` of the monster `object`.
    fn beaten(&self, object: usize, count: i32, fairness: &Fairness) -> u32 {
        let creature = self.map.objects.placed()[object].subclass;
        let strength = self.map.generators.worth(creature, count);
        fairness.pace.beaten(strength)
    }

    /// Step 10 with every zone's treasure drawn `tries` times.
    fn treasures_by_zone(
        &mut self,
        tries: u32,
        fairness: &Fairness,
        seed: u32,
    ) -> Result<(), GenerateError> {
        let travels = Travels::planned(&self.map, &fairness.pace);
        let zones = self.map.zones.len();
        let mut draws: Vec<Vec<Vec<u64>>> = Vec::with_capacity(zones);
        for g in 0..zones {
            let bands = self.map.template.zones[self.map.zones[g].zone].treasure;
            let bare = !bands.iter().any(|b| b[1] >= BAND_LEAST_HIGH && b[2] > 0);
            let mut of = Vec::new();
            for t in 0..if bare { 1 } else { tries } {
                let mut one = self.clone();
                one.treasuring(mixed(seed, g, t), |step| {
                    step.zone_treasures(&step.input.zone(g), &mut Pile::new());
                })?;
                of.push(one.treasure_gains(&travels, fairness));
            }
            draws.push(of);
        }
        let options: Vec<usize> = draws.iter().map(Vec::len).collect();
        let mut at = vec![0; zones];
        for g in 0..zones {
            // What is placed already, then the draws to come.
            let base = self.treasure_gains(&travels, fairness);
            let rest = chosen(&options[g..], at[g..].to_vec(), |at| {
                let mut sums = base.clone();
                for (of, &t) in draws[g..].iter().zip(at) {
                    sums.iter_mut().zip(&of[t]).for_each(|(s, v)| *s += v);
                }
                spread(&sums).into()
            });
            at[g..].copy_from_slice(&rest);
            self.treasuring(mixed(seed, g, at[g] as u32), |step| {
                step.zone_treasures(&step.input.zone(g), &mut Pile::new());
            })?;
        }
        self.step = 10;
        self.reseed(mixed(seed, zones, 0));
        Ok(())
    }

    /// What each start gains of the treasures placed, by the way to them as `travels` has it and
    /// their piles' guards.
    fn treasure_gains(&self, travels: &Travels, fairness: &Fairness) -> Vec<u64> {
        let m = &self.map;
        let mut out = vec![0; travels.starts.len()];
        let opens: Vec<(usize, u32)> = (m.treasured.groups.piles().iter())
            .flat_map(|p| {
                let opens = self.opens(p.guard, fairness);
                p.treasures.iter().map(move |t| (t.0, opens))
            })
            .collect();
        for t in &m.treasured.treasures {
            let Some((at, above)) = entrance(&m.objects, t.object) else {
                continue;
            };
            let guard = opens.iter().find(|o| o.0 == t.object).map_or(0, |o| o.1);
            let mut times = beside(self, travels, at, above);
            times.iter_mut().for_each(|t| *t = (*t).max(guard));
            let class = m.objects.placed()[t.object].subclass;
            let value = worth(m, &t.content, t.generator, class);
            let gain = gains(&times, value, fairness);
            out.iter_mut().zip(gain).for_each(|(s, g)| *s += g);
        }
        out
    }

    /// When armies beat the pile's guard `guard`, a monster's object.
    fn opens(&self, guard: Option<usize>, fairness: &Fairness) -> u32 {
        let monsters = self.map.treasured.monsters.iter();
        let count = guard.and_then(|g| monsters.rev().find(|m| m.object == g));
        count.map_or(0, |m| self.beaten(m.object, m.count, fairness))
    }

    /// `work` on step 10's state, its draws from `seed`.
    fn treasuring<R>(
        &mut self,
        seed: u32,
        work: impl FnOnce(&mut Treasuring<'_, '_, '_, NoTrace>) -> R,
    ) -> Result<R, GenerateError> {
        let frame = self.frame;
        let (limits, quests) = (frame.tables.type_limits(), quest_artifacts(frame.core));
        let m = &mut self.map;
        let mut trace = NoTrace;
        let mut step = Treasuring {
            stream: &mut Stream::from(CrtRand::new(seed), &mut trace),
            input: TreasureInput {
                zones: &m.template.zones,
                connections: &m.template.connections,
                gens: &m.zones,
                pile: PileInput {
                    choose: ChooseInput {
                        generators: &m.generators,
                        limits: &limits,
                        towns: &m.town_counts,
                    },
                    guards: frame.guards,
                    pile_unguarded: frame.quirks.is_enabled(RMG_PILE_UNGUARDED),
                    pile_guard_shift: frame.quirks.is_enabled(RMG_PILE_GUARD_SHIFT),
                    pile_way_in_other_zone: frame.quirks.is_enabled(RMG_PILE_WAY_IN_OTHER_ZONE),
                },
                quests: &quests,
            },
            cells: &mut m.cells,
            objects: &mut m.objects,
            banned: &mut m.banned_heroes,
            out: core::mem::take(&mut m.treasured),
        };
        let out = work(&mut step);
        m.treasured = step.out;
        m.objects.take_fault().map_or(Ok(out), |fault| {
            Err(GenerateError::Objects { step: 10, fault })
        })
    }

    /// Step 10 with every pile put, among the places of at least `reach` per cent of the farthest
    /// one's distance, where the starts' shares come out most alike.
    fn treasures_by_place(
        &mut self,
        reach: u32,
        fairness: &Fairness,
        seed: u32,
    ) -> Result<(), GenerateError> {
        let travels = Travels::planned(&self.map, &fairness.pace);
        let before = self.clone();
        let mut sums = vec![0u64; travels.starts.len()];
        let zones = self.map.zones.len();
        self.treasuring(seed, |step| {
            for g in 0..zones {
                let zone = step.input.zone(g);
                let good = Good {
                    map: &before,
                    travels: &travels,
                    fairness,
                    reach,
                };
                good.zone(step, &zone, &mut sums);
            }
        })?;
        self.step = 10;
        self.reseed(mixed(seed, zones, 0));
        Ok(())
    }
}

/// How a pile finds its place by the starts' ways to it.
struct Good<'a> {
    map: &'a LabMap<'a>,
    travels: &'a Travels,
    fairness: &'a Fairness,
    reach: u32,
}

impl Good<'_> {
    /// `Treasuring::zone_treasures` with [`Good::place`] for the pile's place.
    fn zone(
        &self,
        step: &mut Treasuring<'_, '_, '_, NoTrace>,
        zone: &PileZone<'_>,
        sums: &mut [u64],
    ) {
        let bands = zone.zone.treasure;
        let counts = |b: &[i32; 3]| b[1] >= BAND_LEAST_HIGH && b[2] > 0;
        let sum: i32 = bands.iter().filter(|b| counts(b)).map(|b| b[2]).sum();
        let product = (bands.iter().filter(|b| counts(b))).fold(1i32, |p, b| p.wrapping_mul(b[2]));
        if sum == 0 {
            return;
        }
        let wet = zone.generator.terrain == i32::from(WATER);
        let spacing = trunc_sqrt(if wet { WATER_SPACING } else { SPACING } / sum);
        let mut open: [bool; BANDS] = bands.map(|b| counts(&b));
        let mut key = [0i32; BANDS];
        let mut pile = Pile::new();
        while let Some(k) = (0..BANDS)
            .filter(|&k| open[k])
            .reduce(|a, b| if key[b] < key[a] { b } else { a })
        {
            key[k] = key[k].wrapping_add(product.wrapping_div(bands[k][2]));
            let [low, high, _] = bands[k];
            open[k] = [false, true].into_iter().any(|density| {
                (0..3).any(|_| {
                    let band = Band { low, high, density };
                    self.pile(step, zone, &mut pile, (band, spacing), sums)
                })
            });
        }
    }

    /// `Treasuring::pile` with [`Good::place`].
    fn pile(
        &self,
        step: &mut Treasuring<'_, '_, '_, NoTrace>,
        zone: &PileZone<'_>,
        pile: &mut Pile,
        (band, spacing): (Band, i32),
        sums: &mut [u64],
    ) -> bool {
        let input = step.input.pile;
        if !pile.build(step.stream, &input, zone, band, step.objects, step.banned) {
            return false;
        }
        let Some((at, now)) = self.place(step, zone, pile, spacing, sums) else {
            pile.release(step.objects, step.banned);
            return false;
        };
        sums.copy_from_slice(&now);
        let placement = pile.commit(step.cells, step.objects, at);
        step.out.piles += 1;
        step.committed(placement);
        true
    }

    /// The place of `pile`: the fairest of the good ones, the farthest of those, the first; with the
    /// starts' sums it leaves.
    fn place(
        &self,
        step: &mut Treasuring<'_, '_, '_, NoTrace>,
        zone: &PileZone<'_>,
        pile: &Pile,
        spacing: i32,
        sums: &[u64],
    ) -> Option<([i32; 3], Vec<u64>)> {
        let [zx0, zy0, zx1, zy1] = zone.generator.bounds;
        let [bx0, by0, bx1, by1] = pile.bounds;
        let z = zone.generator.position[2];
        let centre = [(bx0 + bx1) / 2, (by0 + by1) / 2];
        let place = zone.place();
        let floor = spacing.cast_unsigned();
        let least = |far: u32| floor.max(far * self.reach / 100);
        let mut far = 0;
        let mut good = Vec::new();
        for y in zy0 - by0..zy1 + 1 - by1 {
            for x in zx0 - bx0..zx1 + 1 - bx1 {
                let c = step.cells.get(x + centre[0], y + centre[1], z);
                let Some(d) = c
                    .filter(|c| c.zone_index() == place.id)
                    .map(|c| c.zone & 0xFFFF)
                else {
                    continue;
                };
                let other = step.input.pile.pile_way_in_other_zone;
                if d >= least(far)
                    && pile.fits_at(step.cells, step.objects, [x, y, z], place, other)
                {
                    far = far.max(d);
                    good.push(([x, y, z], d));
                }
            }
        }
        good.retain(|g| g.1 >= least(far));
        let guard = pile.objects.iter().find_map(|o| match &o.item {
            crate::pile::Item::Guard(m) => Some((o.item.prototype(), m.count)),
            _ => None,
        });
        let opens = guard.map_or(0, |(p, count)| {
            let creature = step.objects.prototypes()[p].shape.subclass;
            let strength = self.map.map.generators.worth(creature, count);
            self.fairness.pace.beaten(strength)
        });
        let after = |at: [i32; 3]| -> Vec<u64> {
            let mut sums = sums.to_vec();
            for o in &pile.objects {
                let crate::pile::Item::Treasure(chosen) = &o.item else {
                    continue;
                };
                let shape = step.objects.prototypes()[o.prototype()].shape;
                let [x, y] = o.entrance(step.objects);
                let above = from_above(step.objects, shape.class);
                let at = [x + at[0], y + at[1], at[2]];
                let mut times = beside(self.map, self.travels, at, above);
                times.iter_mut().for_each(|t| *t = (*t).max(opens));
                let content = &chosen.object.content;
                let value = worth(&self.map.map, content, chosen.generator, shape.subclass);
                let gain = gains(&times, value, self.fairness);
                sums.iter_mut().zip(gain).for_each(|(s, g)| *s += g);
            }
            sums
        };
        let judged = good.into_iter().map(|(at, d)| (at, d, after(at)));
        judged
            .min_by_key(|(_, d, sums)| (spread(sums), u32::MAX - d))
            .map(|(at, _, sums)| (at, sums))
    }
}

/// A treasure on the finished map, as [`LabMap::polished`] moves it.
struct Lying {
    object: usize,
    /// Its pile and its place in the pile's list.
    pile: usize,
    /// Its zone and what must be alike in who takes its place.
    zone: u8,
    form: (u64, u64, [i32; 2], [bool; 3]),
    value: u32,
    /// Whether it may be exchanged.
    free: bool,
    /// When the starts stand beside it, its guard gone.
    times: Vec<u32>,
}

/// A guard whose count may be set.
struct Watch {
    object: usize,
    counts: Counts,
    ai: i32,
    count: i32,
}

impl LabMap<'_> {
    /// The finished map polished: treasures exchanged, guards' counts set. Kept only where the
    /// measure on the map itself says it is fairer.
    fn polished(&mut self, aims: &LabAims, fairness: &Fairness) {
        let total = |map: &Self| BalanceMeasure::new(&map.map, fairness).total(&fairness.weights);
        // The ways change with the guards: again while it helps.
        for _ in 0..3 {
            let before = self.clone();
            let was = total(self);
            self.polish(aims, fairness);
            if total(self) >= was {
                *self = before;
                break;
            }
        }
    }

    fn polish(&mut self, aims: &LabAims, fairness: &Fairness) {
        let travels = Travels::unguarded(&self.map, &fairness.pace);
        if aims.guards {
            self.set_mine_guards(&travels, fairness);
        }
        let mut lying = self.lying(Some(&travels));
        let guards = self.watches();
        let starts = travels.starts.len();
        let mut piles: Vec<i32> = (self.map.treasured.groups.piles().iter())
            .map(super::piles::LabPile::value)
            .collect();
        // Per pile its guard as it stands.
        let mut watch: Vec<Option<Watch>> = guards;
        let opens = |w: &Option<Watch>| {
            w.as_ref().map_or(0, |w| {
                let strength =
                    w.ai.cast_unsigned()
                        .saturating_mul(w.count.max(0).cast_unsigned());
                fairness.pace.beaten(strength)
            })
        };
        let gain = |l: &Lying, value: u32, opens: u32| -> Vec<u64> {
            let times: Vec<u32> = l.times.iter().map(|&t| t.max(opens)).collect();
            gains(&times, value, fairness).collect()
        };
        // Who lies in each pile: places are the piles', only what lies there changes.
        let members: Vec<Vec<usize>> = (0..piles.len())
            .map(|p| (0..lying.len()).filter(|&i| lying[i].pile == p).collect())
            .collect();
        let of_pile = |lying: &[Lying], p: usize, opens: u32| -> Vec<u64> {
            let mut out = vec![0u64; starts];
            for l in members[p].iter().map(|&i| &lying[i]) {
                let g = gain(l, l.value, opens);
                out.iter_mut().zip(g).for_each(|(s, g)| *s += g);
            }
            out
        };
        // Each pile's gains; the sums are theirs and the rest's.
        let mut parts: Vec<Vec<u64>> = (0..piles.len())
            .map(|p| of_pile(&lying, p, opens(&watch[p])))
            .collect();
        let mut sums = vec![0u64; starts];
        for part in &parts {
            sums.iter_mut().zip(part).for_each(|(s, v)| *s += v);
        }
        for l in lying.iter().filter(|l| l.pile == usize::MAX) {
            let g = gain(l, l.value, 0);
            sums.iter_mut().zip(g).for_each(|(s, g)| *s += g);
        }
        let mut done = 0;
        while done < lying.len() && spread(&sums) > 50 {
            // (the spread after, a move)
            let mut best: Option<(u32, Move)> = None;
            let mut offer = |after: u32, what: Move| {
                if best.as_ref().is_none_or(|b| after < b.0) {
                    best = Some((after, what));
                }
            };
            let less = |parts: &[(usize, Vec<u64>)], all: &[Vec<u64>]| -> u32 {
                let mut sums = sums.clone();
                for (p, now) in parts {
                    for s in 0..starts {
                        sums[s] = sums[s] - all[*p][s] + now[s];
                    }
                }
                spread(&sums)
            };
            if aims.guards {
                for (p, w) in watch.iter().enumerate() {
                    let Some(w) = w else { continue };
                    for step in [-2, -1, 0, 1, 2] {
                        let count = w.counts.middle + w.counts.spread * step / 2;
                        if count == w.count || count <= 0 {
                            continue;
                        }
                        let other = Some(Watch { count, ..*w });
                        let now = of_pile(&lying, p, opens(&other));
                        offer(less(&[(p, now)], &parts), Move::Count(p, count));
                    }
                }
            }
            if aims.swaps {
                for i in 0..lying.len() {
                    for j in i + 1..lying.len() {
                        let (a, b) = (&lying[i], &lying[j]);
                        if !a.free
                            || !b.free
                            || a.pile == b.pile
                            || a.zone != b.zone
                            || a.form != b.form
                            || a.value == b.value
                        {
                            continue;
                        }
                        let (p, q) = (a.pile, b.pile);
                        let [x, y] = [a, b].map(|l| self.pile_value(l.pile, l.object));
                        let (to_p, to_q) = (piles[p] - x + y, piles[q] - y + x);
                        let (Some(at_p), Some(at_q)) = (
                            self.watched(&watch[p], to_p, a.zone),
                            self.watched(&watch[q], to_q, b.zone),
                        ) else {
                            continue;
                        };
                        let (open_p, open_q) = (opens(&at_p), opens(&at_q));
                        let mut now = [of_pile(&lying, p, open_p), of_pile(&lying, q, open_q)];
                        for (k, l, open, value) in
                            [(0, a, open_p, b.value), (1, b, open_q, a.value)]
                        {
                            let (out, into) = (gain(l, l.value, open), gain(l, value, open));
                            for s in 0..starts {
                                now[k][s] = now[k][s] - out[s] + into[s];
                            }
                        }
                        let [first, second] = now;
                        offer(less(&[(p, first), (q, second)], &parts), Move::Swap(i, j));
                    }
                }
            }
            let Some((after, what)) = best else { break };
            if after + 20 > spread(&sums) {
                break;
            }
            done += 1;
            let touched = match what {
                Move::Count(p, count) => {
                    if let Some(w) = &mut watch[p] {
                        w.count = count;
                        self.count(w.object, count);
                    }
                    vec![p]
                }
                Move::Swap(i, j) => {
                    let (p, q) = (lying[i].pile, lying[j].pile);
                    let [x, y] = [i, j].map(|k| self.pile_value(lying[k].pile, lying[k].object));
                    piles[p] += y - x;
                    piles[q] += x - y;
                    let zone = lying[i].zone;
                    for k in [p, q] {
                        watch[k] = self.watched(&watch[k], piles[k], zone).flatten();
                        if let Some(w) = &watch[k] {
                            self.count(w.object, w.count);
                        }
                    }
                    self.exchange(lying[i].object, lying[j].object);
                    let (a, b) = (lying[i].object, lying[j].object);
                    (lying[i].object, lying[j].object) = (b, a);
                    let (a, b) = (lying[i].value, lying[j].value);
                    (lying[i].value, lying[j].value) = (b, a);
                    vec![p, q]
                }
            };
            for p in touched {
                let now = of_pile(&lying, p, opens(&watch[p]));
                for s in 0..starts {
                    sums[s] = sums[s] - parts[p][s] + now[s];
                }
                parts[p] = now;
            }
        }
    }

    /// The treasures on the finished map.
    fn lying(&self, travels: Option<&Travels>) -> Vec<Lying> {
        let m = &self.map;
        let piles = m.treasured.groups.piles();
        let one = |t: &crate::treasures::Treasure| {
            let o = m.objects.placed()[t.object];
            let shape = m.objects.prototypes()[o.prototype].shape;
            let settings = m.objects.settings_of(o.class as usize)?;
            let (at, above) = entrance(&m.objects, t.object)?;
            let cell = m.cells.get(at[0], at[1], at[2])?;
            let pile = (piles.iter()).position(|p| p.treasures.iter().any(|x| x.0 == t.object));
            let plain = !matches!(t.content, Content::Seer { .. } | Content::Tent { .. });
            Some(Lying {
                object: t.object,
                pile: pile.unwrap_or(usize::MAX),
                zone: cell.zone_byte(),
                form: (
                    shape.passable,
                    shape.entrances,
                    [shape.width, shape.height],
                    [
                        settings.from_above,
                        settings.not_entered,
                        settings.removable,
                    ],
                ),
                value: worth(m, &t.content, t.generator, o.subclass),
                free: plain && pile.is_some(),
                times: travels.map_or_else(Vec::new, |t| beside(self, t, at, above)),
            })
        };
        m.treasured.treasures.iter().filter_map(one).collect()
    }

    /// Per pile its guard, what counts it may have.
    fn watches(&self) -> Vec<Option<Watch>> {
        let m = &self.map;
        let one = |p: &super::piles::LabPile| {
            let guard = p.guard?;
            let monster = m.treasured.monsters.iter().find(|x| x.object == guard)?;
            let creature = m.objects.placed()[guard].subclass as usize;
            let ai = self.frame.guards.creatures.get(creature)?.ai_value;
            let value = m.objects.guard_value(monster.serial)?;
            Some(Watch {
                object: guard,
                counts: Counts::of(value, ai)?,
                ai,
                count: monster.count,
            })
        };
        m.treasured.groups.piles().iter().map(one).collect()
    }

    /// The pile's guard once the pile is worth `value`: none (outer) where the original's rule asks
    /// for a guard and there is none, or for none, or for more or fewer than its creature may be.
    fn watched(&self, watch: &Option<Watch>, value: i32, zone: u8) -> Option<Option<Watch>> {
        let zone = usize::from(zone);
        self.map.zones.get(zone)?;
        let asked = self.asked(value, zone);
        let guards = &self.frame.guards;
        match watch {
            None if asked == 0 => Some(None),
            Some(w) if asked > 0 => {
                let creature = self.map.objects.placed()[w.object].subclass as usize;
                let counts = guards.creatures.get(creature)?.counts;
                let middle = (counts[0] + counts[1]) / 2;
                let fits = w.ai.wrapping_mul(middle) <= asked && asked <= w.ai.wrapping_mul(100);
                let now = Counts::of(asked, w.ai).filter(|_| fits)?;
                // As far up or down as it stood.
                let off = (w.count - w.counts.middle) * now.spread / w.counts.spread.max(1);
                Some(Some(Watch {
                    counts: now,
                    count: now.middle + off.clamp(-now.spread, now.spread),
                    ..*w
                }))
            }
            _ => None,
        }
    }

    /// The value the pile `p` counts its treasure `object` for.
    fn pile_value(&self, p: usize, object: usize) -> i32 {
        let pile = &self.map.treasured.groups.piles()[p];
        let found = pile.treasures.iter().find(|t| t.0 == object);
        found.map_or(0, |t| t.1)
    }

    /// The guard monster `object` given `count`.
    fn count(&mut self, object: usize, count: i32) {
        let monsters = &mut self.map.treasured.monsters;
        if let Some(m) = monsters.iter_mut().find(|m| m.object == object) {
            m.count = count;
        }
    }

    /// Two objects of one footprint in each other's place, on the map and in their piles.
    fn exchange(&mut self, a: usize, b: usize) {
        let m = &mut self.map;
        m.objects.exchange(&mut m.cells, a, b);
        let mut values = [0; 2];
        let mut slots = [None; 2];
        for (p, pile) in m.treasured.groups.piles().iter().enumerate() {
            for (k, &(object, value)) in pile.treasures.iter().enumerate() {
                if let Some(which) = [a, b].iter().position(|&o| o == object) {
                    (values[which], slots[which]) = (value, Some((p, k)));
                }
            }
        }
        if let [Some((p, k)), Some((q, l))] = slots {
            let piles = m.treasured.groups.piles_mut();
            piles[p].treasures[k] = (b, values[1]);
            piles[q].treasures[l] = (a, values[0]);
            for p in [p, q] {
                self.revalue(p);
            }
        }
    }

    /// Pile `p`'s guard's value set to what the pile asks for now.
    fn revalue(&mut self, p: usize) {
        let m = &self.map;
        let pile = &m.treasured.groups.piles()[p];
        let guard = (m.treasured.monsters.iter()).find(|m| Some(m.object) == pile.guard);
        let zone = guard.and_then(|g| {
            let [x, y, z] = entrance(&m.objects, g.object)?.0;
            m.cells.get(x, y, z).map(|c| usize::from(c.zone_byte()))
        });
        let Some((serial, zone)) = guard.map(|g| g.serial).zip(zone) else {
            return;
        };
        if zone < m.zones.len() {
            let asked = self.asked(pile.value(), zone);
            self.map.objects.guards_value(serial, asked);
        }
    }

    /// The mines' guards' counts set for the income's balance and the first wood and ore.
    fn set_mine_guards(&mut self, travels: &Travels, fairness: &Fairness) {
        let starts = travels.starts.len();
        let m = &self.map;
        let mines: Vec<(usize, Vec<u32>, usize)> = (travels.sites.iter())
            .filter_map(|s| match s.prize {
                Prize::Mine(kind) => {
                    let ([x, y, z], above) = entrance(&m.objects, s.object)?;
                    let below = m.cells.objects_at(x, y + 1, z);
                    let guard =
                        (m.mined.monsters.iter()).position(|g| below.contains(&(g.object as u32)));
                    let times = beside(self, travels, [x, y, z], above);
                    Some((kind as usize, times, guard.unwrap_or(usize::MAX)))
                }
                _ => None,
            })
            .collect();
        let choices: Vec<Vec<i32>> = (m.mined.monsters.iter())
            .map(|g| {
                let creature = m.objects.placed()[g.object].subclass as usize;
                let ai = (self.frame.guards.creatures.get(creature)).map_or(0, |c| c.ai_value);
                let value = m.objects.guard_value(g.serial);
                let counts = value.and_then(|v| Counts::of(v, ai));
                let mut all = vec![g.count];
                if let Some(c) = counts {
                    all.extend([-2, -1, 1, 2].map(|k| (c.middle + c.spread * k / 2).max(1)));
                }
                all
            })
            .collect();
        let opens: Vec<Vec<u32>> = (choices.iter().zip(&m.mined.monsters))
            .map(|(all, g)| (all.iter()).map(|&n| self.beaten(g.object, n, fairness)))
            .map(Iterator::collect)
            .collect();
        let basics = fairness.pace.days(fairness.basics);
        let weight = |o: BalanceObjective| u64::from(fairness.weights[o as usize]);
        let options: Vec<usize> = choices.iter().map(Vec::len).collect();
        let at = chosen(&options, vec![0; options.len()], |at| {
            let mut income = vec![0u64; starts];
            let mut first = vec![[basics; 2]; starts];
            for (kind, times, guard) in &mines {
                let open = opens.get(*guard).map_or(0, |o| o[at[*guard]]);
                let times: Vec<u32> = times.iter().map(|&t| t.max(open)).collect();
                let value = fairness.mines[kind % fairness.mines.len()];
                let gain = gains(&times, value, fairness);
                income.iter_mut().zip(gain).for_each(|(s, g)| *s += g);
                if let Some(k) = [0, 2].iter().position(|k| k == kind) {
                    for (f, &t) in first.iter_mut().zip(&times) {
                        f[k] = f[k].min(t);
                    }
                }
            }
            let soon: Vec<u64> = (first.iter())
                .map(|f| u64::from(basics - f[0]) + u64::from(basics - f[1]))
                .collect();
            weight(BalanceObjective::Mines) * u64::from(spread(&income))
                + weight(BalanceObjective::Basics) * u64::from(spread(&soon))
        });
        for (k, &c) in at.iter().enumerate() {
            self.map.mined.monsters[k].count = choices[k][c];
        }
    }
}

/// A change to the finished map: a pile's guard's count, or two treasures exchanged.
#[derive(Clone, Copy)]
enum Move {
    Count(usize, i32),
    Swap(usize, usize),
}
