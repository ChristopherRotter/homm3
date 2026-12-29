//! A hero's levels in the game (E08 T29): what they read that never changes after the build (the
//! scenario's level limit and banned skills, each hero's level seed; GAM-HER-002), where a level's
//! draws come from by the profile (`ADV-QUIRK-9`), and the levels at load (GAM-SET-002). Since E08
//! T30 the levels in play: given one at a time, a level with two offers a pending decision of the
//! hero's owner (GAM-DEC-002). Design: increment 4's note, §11 to §13 (`docs/epics/E08-log.md`,
//! "Increment 4's design note at its closure"); survey `docs/rules/surveys/E08-progression.md`
//! §2.2, §3.2, §4.1.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::{HeroTypeId, LEVEL_UP_FROM_SEED, Ruleset, SkillId};
use h3_contracts::{HeroId, HeroSex, PlayerId};
use h3_heroes::{
    ArmyWorth, Choice, HeroChange, HeroDetails, LevelUp, OfferLevels, Offers, OriginalDraws,
    TerrainShares, apply_change_limited, draw_level_up, max_mana, original_choice, pending_levels,
};
use h3_kernel::{CanonicalHash, Rng, StateHasher};

use super::{Decision, GameState};
use crate::command::{GameEvent, Sink};
use crate::looks::{Biographies, HeroLooks};
use crate::observe::LevelUpView;
use crate::{BonusArtifact, GameRuleset};

/// The lowest and the highest level seed: the original's `random_between(1, 255)` (0x4BFEC2).
const SEEDS: (u32, u32) = (1, 255);

/// What a hero's levels read that never changes after the build (E08 T29), and since E08 T54 each
/// hero's sex the map gave (GAM-BAT-012) and since E24 M6 T3a the heroes' looks (GAM-HER-006),
/// which never change either: kept once per game, so a fork shares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Progression {
    /// The scenario's level limit, 0 none (HER-EXP-003).
    level_limit: u8,
    /// Whether the map is a Restoration of Erathia one ([`crate::GameSetup::roe`], E09 T26a2):
    /// read only by the week's draw. Here since E24 L5 (hashed where it stood in the game's).
    roe: bool,
    /// The skills the scenario bans, in id order, each once (HER-LVL-003).
    banned: Box<[SkillId]>,
    /// Each hero's level seed, by id (GAM-HER-002): server-only state (ADR-0017 point 5), never
    /// in an observation or event. Since E09 T37a a list, which a tavern's new record grows.
    seeds: Vec<u8>,
    /// Each hero's sex the map gave, by id (`None`: its type's own; GAM-BAT-012).
    sexes: Vec<Option<HeroSex>>,
    /// The heroes' looks the map gives (GAM-HER-006), shared with every observation.
    looks: Arc<HeroLooks>,
    /// The biographies the map gives its heroes (GAM-HER-008; E24 L5). Not hashed: the setup gives
    /// them, nothing changes them and no rule reads them. Shared: a new hero record's level seed
    /// copies the block, not the map's texts.
    biographies: Arc<Biographies>,
    /// The artifact each player's starting bonus gave (GAM-BON-004; E24 M6 T9), its owner's alone. Not
    /// hashed: the setup and the seed draw it, the hero's details hold it, and no rule reads it.
    gifts: Vec<(PlayerId, BonusArtifact)>,
    /// Each player's first hero as the game was begun, with its type (E24 L8: the original's game
    /// +0x1F844, which its scenario information shows every player). Not hashed: the setup and the
    /// seed give it, and no rule reads it.
    first: Vec<Option<(HeroId, HeroTypeId)>>,
}

impl Progression {
    /// The progression of a game whose scenario has `level_limit` and bans `banned` (in any order,
    /// repeats allowed), with each hero's sex of `sexes` (by hero id), the heroes' `looks`, their
    /// `biographies` and each hero's level seed drawn from `draws` in hero id order (GAM-HER-002).
    pub(crate) fn new(
        (level_limit, roe): (u8, bool),
        banned: &[SkillId],
        (sexes, looks): (Box<[Option<HeroSex>]>, HeroLooks),
        biographies: Biographies,
        draws: &mut Rng,
    ) -> Self {
        // rule: GAM-HER-002
        let seeds = (0..sexes.len())
            .map(|_| {
                let (low, high) = SEEDS;
                u8::try_from(draws.range_inclusive(low, high)).unwrap_or(u8::MAX)
            })
            .collect();
        // In id order, each once.
        let banned: BTreeSet<SkillId> = banned.iter().copied().collect();
        Self {
            level_limit,
            roe,
            banned: banned.into_iter().collect(),
            seeds,
            sexes: sexes.into_vec(),
            looks: Arc::new(looks),
            biographies: Arc::new(biographies),
            gifts: Vec::new(),
            first: Vec::new(),
        }
    }

    /// What the players began with, once the build gave it: the artifacts their starting bonuses
    /// gave and their first heroes.
    pub(crate) fn give(
        &mut self,
        gifts: Vec<(PlayerId, BonusArtifact)>,
        first: Vec<Option<(HeroId, HeroTypeId)>>,
    ) {
        self.gifts = gifts;
        self.first = first;
    }

    /// `player`'s first hero as the game was begun.
    pub(crate) fn first(&self, player: PlayerId) -> Option<(HeroId, HeroTypeId)> {
        self.first.get(player.index()).copied().flatten()
    }

    /// The artifact `player`'s starting bonus gave.
    pub(crate) fn gift(&self, player: PlayerId) -> Option<BonusArtifact> {
        let gift = self.gifts.iter().find(|(owner, _)| *owner == player);
        gift.map(|(_, given)| *given)
    }

    /// A new hero record's level seed drawn from `draws` (GAM-HER-002; E09 T37a, a tavern hero's
    /// first draw, design note §61): the next hero id's, with its type's own sex.
    // rule: GAM-HER-002
    pub(crate) fn record(&mut self, draws: &mut Rng) {
        let (low, high) = SEEDS;
        let seed = u8::try_from(draws.range_inclusive(low, high)).unwrap_or(u8::MAX);
        self.seeds.push(seed);
        self.sexes.push(None);
    }

    /// A player's world of the progression (E31 T6e4a; `super::world`): `count` heroes' level
    /// seeds drawn anew from `draws` in hero id order (server-only, GAM-HER-002), each one's sex
    /// the map gave as it is (map text, public as the looks), the scenario's limit, bans and
    /// looks as they are, and of the starting bonuses' artifacts the `viewer`'s own.
    pub(crate) fn world(&self, viewer: PlayerId, count: usize, draws: &mut Rng) -> Self {
        let (low, high) = SEEDS;
        Self {
            level_limit: self.level_limit,
            roe: self.roe,
            banned: self.banned.clone(),
            seeds: (0..count)
                .map(|_| u8::try_from(draws.range_inclusive(low, high)).unwrap_or(u8::MAX))
                .collect(),
            sexes: (0..count)
                .map(|at| self.sexes.get(at).copied().flatten())
                .collect(),
            looks: Arc::clone(&self.looks),
            // Told one by one, when asked: a world keeps none.
            biographies: Arc::default(),
            gifts: (self.gifts.iter().copied())
                .filter(|(owner, _)| *owner == viewer)
                .collect(),
            // The scenario information is asked of the game itself.
            first: Vec::new(),
        }
    }

    /// The sex the map gave `hero`, if any (GAM-BAT-012).
    pub(crate) fn sex(&self, hero: HeroId) -> Option<HeroSex> {
        self.sexes.get(usize::from(hero.raw())).copied().flatten()
    }

    /// The biographies the map gives its heroes (GAM-HER-008).
    pub(crate) fn biographies(&self) -> &Biographies {
        &self.biographies
    }

    /// The heroes' looks the map gives (GAM-HER-006).
    pub(crate) const fn looks(&self) -> &Arc<HeroLooks> {
        &self.looks
    }

    /// Whether the map is a Restoration of Erathia one.
    pub(crate) const fn is_roe(&self) -> bool {
        self.roe
    }

    /// The scenario's level limit, 0 none.
    pub(crate) const fn level_limit(&self) -> u8 {
        self.level_limit
    }

    /// The skills the scenario bans, in id order.
    pub(crate) fn banned(&self) -> &[SkillId] {
        &self.banned
    }

    /// The level seed of `hero` (1 to 255; 1 for a hero the game does not have).
    pub(crate) fn seed(&self, hero: HeroId) -> u8 {
        self.seeds
            .get(usize::from(hero.raw()))
            .copied()
            .unwrap_or(1)
    }

    /// The next level of `hero` with `details`, if one is pending (HER-LVL-001 to HER-LVL-004):
    /// with `ADV-QUIRK-9` on (`quirk.adventure.level_up_from_seed`, `faithful`) drawn by the
    /// original's generator from the hero's level seed and the new level, the same whenever it is
    /// drawn; off (`strict-fixed`) from `stream`, the setup stream at load and the owner's in play
    /// (E08 T30).
    pub(crate) fn draw(
        &self,
        core: &Ruleset,
        hero: HeroId,
        details: &HeroDetails,
        stream: &mut Rng,
    ) -> Option<LevelUp> {
        // rule: GAM-HER-002
        if core.quirks().is_enabled(LEVEL_UP_FROM_SEED) {
            let mut draws = OriginalDraws::new(self.seed(hero), details.level.saturating_add(1));
            draw_level_up(details, core, &self.banned, &mut draws)
        } else {
            draw_level_up(details, core, &self.banned, stream)
        }
    }

    /// A hero's levels at load (GAM-SET-002; the original's `placed_hero_setup` 0x4D8B30 from
    /// 0x4D8E02): the custom `experience` gained by `details` (built at level 1 and experience 0)
    /// under the level limit, then each pending level drawn ([`Self::draw`]) and given, a choice
    /// between two offers made by the original's choice with the setup's army worth and the
    /// map's `shares` (HER-LVL-006; one offer is learned, none raises the primary skill only),
    /// last the spell points full (HER-MAN-001). No events: building a game emits none.
    pub(crate) fn levels_at_load(
        &self,
        core: &Ruleset,
        (hero, details): (HeroId, &mut HeroDetails),
        experience: u32,
        shares: TerrainShares,
        stream: &mut Rng,
    ) {
        // rule: GAM-SET-002
        let limit = self.level_limit;
        apply_change_limited(details, core, limit, HeroChange::GainExperience(experience));
        // Validated details: the parameters are there, and every drawn level is given (so the
        // levels end with the pending ones).
        let pending = core
            .hero_params()
            .map_or(0, |params| pending_levels(details, params));
        for _ in 0..pending {
            let drawn = self.draw(core, hero, details, stream);
            drawn.into_iter().for_each(|level_up| {
                let choice = original_choice(details, core, &level_up, ArmyWorth::SETUP, shares);
                apply_change_limited(details, core, limit, level_up.change(choice));
            });
        }
        details.mana = max_mana(details, core);
    }
}

impl CanonicalHash for Progression {
    /// The level limit; the banned skills (length, then each); the level seeds (length, then
    /// each); since game state hash v14 (E08 T54) the heroes' sexes (length, then each: 0 the
    /// type's own, 1 male, 2 female); since v47 (E24 M6 T3a) the heroes' looks ([`HeroLooks`]'
    /// encoding).
    fn hash_into(&self, h: &mut StateHasher) {
        h.write_u8(self.level_limit);
        h.write_len(self.banned.len());
        for skill in &self.banned {
            skill.hash_into(h);
        }
        h.write_len(self.seeds.len());
        h.write_bytes(&self.seeds);
        h.write_len(self.sexes.len());
        for sex in &self.sexes {
            h.write_u8(match sex {
                None => 0,
                Some(HeroSex::Male) => 1,
                Some(HeroSex::Female) => 2,
            });
        }
        self.looks.hash_into(h);
    }
}

/// The level-up decision of `owner`'s level `view` with its offers' levels `offered`, told to it
/// alone (`LevelUpOpened`).
pub(super) fn open_level_up<S: Sink>(
    owner: PlayerId,
    view: LevelUpView,
    offered: OfferLevels,
    sink: &mut S,
) -> Decision {
    sink.emit(GameEvent::LevelUpOpened {
        player: owner,
        hero: view.hero,
        level: view.level,
        primary: view.primary,
        offers: view.offers,
        levels: view.levels,
    });
    Decision::LevelUp {
        owner,
        view,
        offered,
    }
}

impl GameState {
    /// Gives `hero`'s pending levels in play (GAM-DEC-002, E08 T30; ADR-0017 point 6), one at a
    /// time, in order: each is drawn when it is given or its decision opens ([`Progression::draw`]:
    /// from the hero's level seed in `faithful`, from the owner's stream in `strict-fixed`;
    /// GAM-HER-002). A level with two offers opens a pending decision of the hero's `owner` after
    /// its open ones, told to it alone (`LevelUpOpened`), and the next level waits for its answer
    /// ([`Self::answer_level_up`]); one with one offer learns it and one with none raises the
    /// primary skill only, at once (`LevelGained`), and the next is drawn. The decision holds
    /// the game until its answer ([`Self::check_held`]), so no other gain reaches the hero
    /// meanwhile. While the hero's level-up is open nothing is given here: its answer gives the
    /// next pending levels, the experience gained since among them, so no level is drawn twice
    /// (E08 T62b1: a won Pandora's Box's record came before the battle's levels; since E08 T63b's
    /// rests, GAM-DEC-007, no gain reaches a hero while its level-up is open).
    // rule: GAM-DEC-002
    pub(crate) fn give_levels<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        hero: (HeroId, PlayerId),
        sink: &mut S,
    ) {
        let open = self.decisions.as_deref().unwrap_or_default().iter().any(
            |decision| matches!(decision, Decision::LevelUp { view, .. } if view.hero == hero.0),
        );
        if open {
            return;
        }
        let open = self.next_level_up(rules, hero, sink);
        open.into_iter()
            .for_each(|decision| self.push_decision(decision));
    }

    /// A level-up's answer (GAM-DEC-002, E08 T30): the drawn `level_up` given with the `choice`n
    /// offer, then the hero's next pending levels as [`Self::give_levels`] gives them; a next one
    /// with two offers takes the answered decision's place `at`, else the decision closes.
    pub(super) fn answer_level_up<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (hero, at): ((HeroId, PlayerId), usize),
        (level_up, choice): (&LevelUp, Choice),
        sink: &mut S,
    ) {
        self.gain_level(rules.core(), hero, level_up, choice, sink);
        match self.next_level_up(rules, hero, sink) {
            Some(decision) => self.replace(at, decision),
            None => self.close(at),
        }
    }

    /// Gives `hero`'s pending levels with one offer or none at once, until one with two offers,
    /// whose decision is returned, told to the owner (`LevelUpOpened`); none when no level is
    /// pending.
    fn next_level_up<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        hero: (HeroId, PlayerId),
        sink: &mut S,
    ) -> Option<Decision> {
        let (view, offered) = self.give_plain_levels(rules, hero, sink)?;
        Some(open_level_up(hero.1, view, offered, sink))
    }

    /// Gives `hero`'s pending levels with one offer or none at once (`LevelGained`), until one
    /// with two offers, drawn and returned as its owner sees it with its offers' levels, not yet
    /// told; none when no level is pending. The Altar's sacrifice (GAM-DEC-012, E08 T134a) closes
    /// its decision between the two (increment 14's design note §14, decision 371).
    pub(super) fn give_plain_levels<S: Sink>(
        &mut self,
        rules: &GameRuleset,
        (hero, owner): (HeroId, PlayerId),
        sink: &mut S,
    ) -> Option<(LevelUpView, OfferLevels)> {
        let core = rules.core();
        while let Some(level_up) = self.draw_level(core, hero, owner) {
            if let Offers::Two(first, second) = level_up.offers {
                // rule: HER-LVL-005
                let levels = self
                    .heroes
                    .get(usize::from(hero.raw()))
                    .map_or([1; 2], |d| {
                        [first, second].map(|skill| h3_heroes::offered_level(d, skill))
                    });
                let view = LevelUpView {
                    hero,
                    level: level_up.level,
                    primary: level_up.primary,
                    offers: [first, second],
                    levels,
                };
                return Some((view, level_up.offered));
            }
            self.gain_level(core, (hero, owner), &level_up, Choice::First, sink);
        }
        None
    }

    /// The next pending level of `hero`, drawn ([`Progression::draw`]) with `owner`'s stream.
    fn draw_level(&mut self, core: &Ruleset, hero: HeroId, owner: PlayerId) -> Option<LevelUp> {
        let stream = &mut self.players[owner.index()].rng;
        let progression = &self.progression;
        self.heroes
            .get(usize::from(hero.raw()))
            .and_then(|details| progression.draw(core, hero, details, stream))
    }

    /// Gives `level_up` to `hero` with the `choice`n offer (HER-LVL-005: `GainLevel`) and tells its
    /// `owner` (`LevelGained`).
    fn gain_level<S: Sink>(
        &mut self,
        core: &Ruleset,
        (hero, owner): (HeroId, PlayerId),
        level_up: &LevelUp,
        choice: Choice,
        sink: &mut S,
    ) {
        self.update_hero(core, hero, level_up.change(choice));
        sink.emit(GameEvent::LevelGained {
            player: owner,
            hero,
            level: level_up.level,
            primary: level_up.primary,
            skill: level_up.learned(choice),
        });
    }

    /// Applies `change` to the details of `hero` in the store (copied on its first write when a
    /// fork shares it), experience under the scenario's level limit (HER-EXP-003, E08 T29).
    pub(super) fn update_hero(&mut self, core: &Ruleset, hero: HeroId, change: HeroChange) {
        let limit = self.progression.level_limit();
        let store = Arc::make_mut(&mut self.heroes);
        // Every hero of a battle or a level-up is in the store (GAM-HER-001).
        store
            .get_mut(usize::from(hero.raw()))
            .into_iter()
            .for_each(|details| apply_change_limited(Arc::make_mut(details), core, limit, change));
    }
}
