//! The defence folds' recruits (E31 T3b; survey §1.5, §2.4, §3.3 "The other users"): at the
//! turn's start and again in its middle, `ai_enemy_reach_fold` 0x4280E0 runs twice, first with
//! `ai_town_defence_vtable` 0x63B67C, then with the threat functor (`super::start`'s threat fold).
//! The defence functor's third method, `ai_town_defence_recruit` 0x428580 (CPU-TWN-006), is called
//! for each of the computer's towns an enemy hero reaches and would take (`ai_reach_fold_towns`
//! 0x4282B0 with `ai_town_capture_sim` 0x428410): no value but an action, the army plan's run
//! (`ai_army_plan_run` 0x42D690; `super::armies::run`, CPU-ARM-006) on the town's upper bar with
//! its available creatures, which merges the bar's stacks and buys creatures into it with the
//! player's resources and trades.
//!
//! The fold ([`Fold`]) is the turn's memory while it runs (`super::memory::Turn::fold`): the
//! enemies' searches (`super::start::reaches`, shared with the threat fold that follows) and its
//! place in them. Each town's run is an errand (`super::errand`, CPU-TRN-006) spanning calls; the
//! next town is tested on the state the earlier runs made (an enemy that would have taken a town
//! may no longer, once an earlier run strengthened its garrison).

use alloc::vec::Vec;

use h3_battle::estimate::EstimateHero;
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_towns::{RecruitSource, Town, TownRuleset};

use super::armies::run::{Run, Site, Sold};
use super::errand::{Ctx, Errand, Routine};
use super::fight;
use super::memory::{Reader, write_count};
use super::start::{Reach, fighter, short};
use super::towns::wears_alliance;
use crate::{GameCommand, GameRuleset, GameState};

#[cfg(test)]
mod tests;

/// The hero's morale the defence recruit's run weighs with (0x428672: 3, the most a morale
/// reaches; not a mode).
const MORALE: i16 = 3;

/// A reach fold of the turn's start or middle in progress (CPU-TWN-006): the enemies' searches it
/// folds ([`super::start::reaches`]) and its place in them, the next search and the next of its
/// towns.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Fold {
    /// The searches, in the fold's order.
    pub(super) reaches: Vec<Reach>,
    /// The next search's index and the next of its towns' index.
    next: (u32, u32),
}

impl Fold {
    /// The fold of `reaches` at its first search.
    pub(super) const fn new(reaches: Vec<Reach>) -> Self {
        Self {
            reaches,
            next: (0, 0),
        }
    }

    /// The next search and town of the fold, the place moved past them; none at its end.
    fn advance(&mut self) -> Option<(HeroId, TownId)> {
        loop {
            let (search, town) = self.next;
            let at = |index: u32| usize::try_from(index).unwrap_or(usize::MAX);
            let (hero, towns) = self.reaches.get(at(search))?;
            if let Some(&reached) = towns.get(at(town)) {
                self.next = (search, town.wrapping_add(1));
                return Some((*hero, reached));
            }
            self.next = (search.wrapping_add(1), 0);
        }
    }

    /// The defence fold's next command (`ai_enemy_reach_fold` 0x4280E0 with
    /// `ai_town_defence_vtable` 0x63B67C, through `ai_reach_fold_towns` 0x4282B0; CPU-TWN-006): for
    /// each search in turn and each town it reached in turn, when the enemy hero would take the
    /// town ([`fight::captures`], on the state now: after the runs of the towns before it), the
    /// town's defence recruit ([`recruit`]) started as an errand; its errand and first command,
    /// else (the run gives none: nothing to merge, nothing that gains) on with the fold. None:
    /// the fold is over.
    // rule: CPU-TWN-006
    pub(super) fn defend(&mut self, ctx: &mut Ctx<'_>) -> Option<(Errand, GameCommand)> {
        while let Some((hero, town)) = self.advance() {
            let (state, rules) = (ctx.state, ctx.rules);
            let takes = fighter(state, hero).is_some_and(|enemy| {
                let (battle, spells) = fight::battle_hero(rules, enemy);
                let reads = EstimateHero {
                    hero: &battle,
                    spells: &spells,
                };
                fight::captures(state, rules, (&enemy.on_map.army, reads), town)
            });
            if takes {
                let run = recruit(state, rules, ctx.player, town);
                let mut errand = Errand::of(Routine::Run(run));
                if let Some(command) = errand.resume(ctx) {
                    return Some((errand, command));
                }
            }
        }
        None
    }

    /// The fold as [`super::memory::Memory::encode`] writes it: its searches (their number u32,
    /// each its hero's id u16, then its towns' number u32 and each town's id u16), then its place
    /// (the search's and the town's index, u32 each).
    pub(super) fn encode(&self, out: &mut Vec<u8>) {
        write_count(out, self.reaches.len());
        for (hero, towns) in &self.reaches {
            out.extend_from_slice(&hero.raw().to_le_bytes());
            write_count(out, towns.len());
            for town in towns {
                out.extend_from_slice(&town.raw().to_le_bytes());
            }
        }
        out.extend_from_slice(&self.next.0.to_le_bytes());
        out.extend_from_slice(&self.next.1.to_le_bytes());
    }

    /// The fold [`Self::encode`] wrote, if the bytes are one's.
    pub(super) fn decode(reader: &mut Reader<'_>) -> Option<Self> {
        let id = |reader: &mut Reader<'_>| reader.take().map(u16::from_le_bytes);
        let count = reader.word()?;
        let mut reaches = Vec::new();
        for _ in 0..count {
            let hero = HeroId::new(id(reader)?);
            let many = reader.word()?;
            let mut towns = Vec::new();
            for _ in 0..many {
                towns.push(TownId::new(id(reader)?));
            }
            reaches.push((hero, towns));
        }
        let next = (reader.word()?, reader.word()?);
        Some(Self { reaches, next })
    }
}

/// The defence recruit of `town` (`ai_town_defence_recruit` 0x428580; CPU-TWN-006): the army
/// plan's run ([`Run`], CPU-ARM-006) on the town's upper bar (`town_garrison_army` 0x5C1460: its
/// garrison hero's army, else its garrison), no spare army (a stack a purchase displaces is lost),
/// the hero's morale 3, the costs not weighed (+0x28 0), the trades on, the player's resources
/// (player +0x9C) and the Alliance's flag of `player` (`player_hero_wears_artifact` 0x4BACB0 with
/// 129), with the town's offers ([`offers`]). No formation after it.
// rule: CPU-TWN-006
fn recruit(state: &GameState, rules: &GameRuleset, player: PlayerId, town: TownId) -> Run {
    let part = rules.towns();
    let offers = state
        .towns()
        .get(town)
        .map_or(Vec::new(), |record| offers(part, record));
    let alliance = wears_alliance(state, player);
    Run::new(
        state,
        Site::Upper(town),
        offers,
        (alliance, MORALE),
        (false, true),
    )
}

/// The offers of `town`'s defence recruit (0x4285E2 to 0x42862E; `ai_army_offer_init` 0x4286B0,
/// CPU-TWN-006): for each of its creature indexes (the part's, SoD's fourteen; E09 T91d1) in order
/// with a count above 0 (the
/// count's 16 bits, signed), the index's creature (`town_creatures` 0x6747B4: an upgraded index
/// its upgrade alone) with that count, not free, sold by the town's first standing building
/// whose recruitment sells the index (`h3_towns::recruit_source`, the building the run's
/// recruit opens: the human's purchase; the index's one count, whichever building sells it).
pub(super) fn offers(part: &TownRuleset, town: &Town) -> Vec<Sold> {
    let record = part.town(town.faction());
    let sellers = h3_towns::recruiting(town, part);
    (0..part.indexes())
        .zip(0_u8..)
        .filter_map(|(index, raw)| {
            let count = short(town.available(index));
            let creature = record.and_then(|r| part.index_creature(r, index));
            let source = Ok(RecruitSource::Index(raw));
            let building = sellers
                .iter()
                .find(|&building| h3_towns::recruit_source(town, part, building) == source);
            creature
                .zip(building)
                .filter(|_| count > 0)
                .map(|(creature, building)| Sold {
                    creature,
                    count,
                    building,
                })
        })
        .collect()
}
