//! The hero quick view (ADV-INF-007; E12 T32, increment 3's design note §45, E12 decisions 21 and
//! 65; GAM-TEM-004 amended): what a viewer sees of another player's hero on the map, the
//! original's hero popup (`hero_popup` 0x416590, `hero_displayed_army` 0x52EAD0). At
//! [`QUICK_TOP`] for the owner's team or a viewer one of whose own heroes sees the hero's tile by
//! Visions at Advanced or better ([`crate::visions::best`]: an Advanced or Expert cast, a Visions
//! creature), else at level 1 ([`HeroQuickView`]); at level 0, nothing, on a tile the viewer has
//! not explored (the fringe, where `ADV-QUIRK-1` draws the hero: `tile_click_path`'s explored
//! test at 0x40A6A8 sends the right-click to `object_popup_text` 0x4137C0, never `hero_popup`;
//! the slice read at E12 T32). The owner's own views are the hero screen's
//! (`h3_adventure::OwnHeroView`, [`crate::HeroInfo::details`] and `facts`).
//!
//! Told after a command ([`Glances`]): each viewer's view of each hero it sees that the command
//! changed, or of a hero it newly sees, as [`GameEvent::HeroGlanced`] and its stacks
//! ([`GameEvent::HeroStackGlanced`]), replacing E10's `HeroStackSeen` and `TeamArmies` (decision
//! 65: the team's army by slot is the quick view's, [`HeroQuickView::army`]).
//!
//! Since E12 T33 (ADV-INF-008; increment 3's design note §46, E12 decision 16) a disguised hero's
//! view shows its stacks disguised ([`shown_stacks`]) to every viewer of another team and, under
//! `ADV-QUIRK-83` (the original's: `hero_displayed_army` has no viewer test), to its owner's
//! allies, who then lose its army by slot; never to its owner, whose views stay true
//! (`ADV-QUIRK-85`). A cast and the new day's clear change the views: [`Glances`] tells them.

use alloc::vec::Vec;
use core::iter;

use h3_adventure::{
    AdventureEvent, AdventureEventKind, AdventureRuleset, HeroOnMap, Viewers, VisionsReach,
};
use h3_content::{CreatureFlag, CreatureTypeId, DISGUISE_TO_ALLIES, FactionId, Ruleset};
use h3_contracts::{ArmyStack, HeroId, PlayerId};

use crate::command::{GameEvent, Sink};
use crate::{GameRuleset, GameState, GarrisonStackView};

/// The hero quick view's top level (ADV-INF-007; the original's level 2, `hero_popup` 0x416590
/// at 0x4166BB): each stack's count, the primary skills, the spell points, morale and luck.
pub const QUICK_TOP: u8 = 2;

/// The Visions level from which a viewer's hero shows another player's hero at [`QUICK_TOP`]:
/// Advanced's (a Basic cast's level 1 shows level 1; an Expert cast's or a Rogue's 3 shows
/// [`QUICK_TOP`]).
const VISIONS_TOP: u8 = 2;

/// The Disguise level from which a disguised hero's stacks show the count 0 (ADV-INF-008;
/// `hero_displayed_army` 0x52EAD0 at 0x52F12A: the hero's +0x10E against 2): Advanced's.
const DISGUISE_COUNTS: u8 = 2;

/// The Disguise level at which a disguised hero's stacks show its owner's faction's most valuable
/// creature (ADV-INF-008; 0x52EFDF: +0x10E against 3): Expert's.
const DISGUISE_FACTION: u8 = 3;

/// Another player's hero as a viewer sees it on the map (ADV-INF-007; E12 T32, increment 3's design
/// note §45; [`crate::HeroInfo::quick`]): by the viewer's level, from level 1 its stacks packed in
/// slot order (how many and of which creatures, never their slots: `hero_displayed_army`
/// 0x52EAD0's seven places) with each one's size word (`creature_quantity_word` 0x44ADE0), at
/// [`QUICK_TOP`] also its count and the hero's [`QuickFacts`]; nothing at level 0, not even whether
/// its army is empty; for the owner's team its army by slot too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroQuickView {
    /// The viewer's level: 0 on a tile it has not explored (the fringe, `ADV-QUIRK-1`); else
    /// [`QUICK_TOP`] for the owner's team or a viewer one of whose own heroes sees the hero's tile
    /// by Visions at Advanced or better (`crate::visions::best`), else 1.
    pub level: u8,
    /// The stacks as the level shows them, in slot order, none at level 0: each its creature and
    /// its count's word (`h3_adventure::MonsterParams::count_word`, the monsters' words), at
    /// [`QUICK_TOP`] its count too (*agent's call:* the word kept there, as a town's garrison's top
    /// level keeps it); disguised where the hero is disguised to the viewer (ADV-INF-008,
    /// [`shown_stacks`]).
    pub stacks: Vec<GarrisonStackView>,
    /// The hero's facts at [`QUICK_TOP`] (GAM-TEM-004 amended: the team's too); none at level 1,
    /// and for a hero whose details break the hero model ([`crate::hero_facts_of`]).
    pub facts: Option<QuickFacts>,
    /// The hero's army by slot, exact, for a viewer of its owner's team (GAM-TEM-004, E12
    /// decision 65; E10 T3b2's `HeroInfo::army`; GAM-TEM-003's meeting's ally's hero among them);
    /// none for every other viewer, and since E12 T33 none for an ally the hero is disguised to
    /// (ADV-INF-008, under `ADV-QUIRK-83`).
    pub army: Option<Vec<ArmyStack>>,
}

/// A hero's facts on its quick view's top level (ADV-INF-007, `hero_popup` 0x416590's level 2:
/// the hero's +0x476 to +0x479 and +0x18; GAM-TEM-004 amended): what the popup shows, never the
/// hero's details (experience, secondary skills, artifacts, spells).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuickFacts {
    /// Its primary skills as the map reads them, attack, defense, power and knowledge
    /// ([`crate::HeroFacts::primary`]).
    pub primary: [u8; 4],
    /// Its spell points now.
    pub mana: u16,
    /// Its own morale, not clamped ([`crate::HeroFacts::morale`]: the hero screen's sum; the
    /// display's clamp the client's).
    pub morale: i8,
    /// Its own luck, not clamped ([`crate::HeroFacts::luck`]).
    pub luck: i8,
}

/// `hero`'s quick view to `viewer`, a player that sees it and is not its owner (ADV-INF-007), with
/// `seers` the viewer's own heroes' Visions reaches ([`crate::visions::seers`]). `facts` holds the
/// hero's [`QuickFacts`] once a view at [`QUICK_TOP`] derived them, for the hero's other viewers.
/// Since E12 T33 its stacks disguised where the hero is disguised to the viewer
/// ([`disguise_to`], ADV-INF-008), the facts untouched, an ally's army by slot then withheld.
// rule: ADV-INF-007, GAM-TEM-004, ADV-INF-008
pub(crate) fn quick_view(
    (state, rules): (&GameState, &GameRuleset),
    hero: &HeroOnMap,
    (viewer, seers): (PlayerId, &[VisionsReach]),
    facts: &mut Option<Option<QuickFacts>>,
) -> HeroQuickView {
    let adventure = state.adventure();
    let ours = adventure.allied(hero.owner, viewer);
    let seen = crate::visions::best(seers, hero.pos).is_some_and(|level| level >= VISIONS_TOP);
    let level = if !adventure.is_explored(viewer, hero.pos) {
        0
    } else if ours || seen {
        QUICK_TOP
    } else {
        1
    };
    let disguise = disguise_to(state, rules, hero, (viewer, ours));
    // The owner's chosen faction (TWN-SET-001), read at Expert alone.
    let faction = (disguise == Some(DISGUISE_FACTION))
        .then(|| state.player_tavern(hero.owner))
        .flatten()
        .and_then(|tavern| tavern.faction);
    HeroQuickView {
        level,
        stacks: shown_stacks(
            (rules.core(), rules.adventure()),
            (&hero.army, disguise, faction),
            level,
        ),
        facts: (level == QUICK_TOP)
            .then(|| *facts.get_or_insert_with(|| quick_facts(state, rules, hero.id)))
            .flatten(),
        army: (ours && level > 0 && disguise.is_none()).then(|| hero.army.clone()),
    }
}

/// `hero`'s Disguise level as `viewer`, not its owner, sees it (ADV-INF-008; E12 T33, increment
/// 3's design note §46): its day's level (`h3_adventure::DaySpells::disguise`) for a viewer of
/// another team, and for one of its owner's team (`ours`) under `ADV-QUIRK-83` (the original's
/// `hero_displayed_army` 0x52EAD0 tests no viewer) but while the viewer's open meeting holds it
/// (GAM-TEM-003: the exchange screen shows the army as it is; *agent's call*, E12 T33: the view is
/// true then, since a viewer's fold builds the army by slot from the view's stacks, and the
/// original opens no popup over its exchange screen); none otherwise.
// rule: ADV-INF-008
// quirk: ADV-QUIRK-83
pub(crate) fn disguise_to(
    state: &GameState,
    rules: &GameRuleset,
    hero: &HeroOnMap,
    (viewer, ours): (PlayerId, bool),
) -> Option<u8> {
    let level = state.adventure().day_spells(hero.id).disguise?;
    let shown = !ours
        || (rules.core().quirks().is_enabled(DISGUISE_TO_ALLIES)
            && state.meeting_ally_of(viewer) != Some(hero.id));
    shown.then_some(level)
}

/// The stacks a hero quick view at `level` shows of `army`, a hero's army by slot (ADV-INF-007,
/// ADV-INF-008; `hero_displayed_army` 0x52EAD0 from 0x52EF5C; E12 T33, increment 3's design note
/// §46), in slot order, none at level 0: each its creature and its count's word, at
/// [`QUICK_TOP`] its count too. Disguised at `disguise` (the hero's Disguise level, none where the
/// viewer sees it true): every stack shows the army's most valuable type below Expert and the
/// most valuable creature of `faction`, the owner's chosen faction, at Expert
/// ([`disguised_type`]); from Advanced every count shows 0 (at level 1 the word of 0, the first).
/// The core's creatures are the game's (an RoE ruleset's are the RoE game's). Public for a client
/// that draws its own hero's quick view as the original does (A-72, `ADV-QUIRK-85`: the engine's
/// own views stay true).
// rule: ADV-INF-007, ADV-INF-008
#[must_use]
pub fn shown_stacks(
    (core, part): (&Ruleset, &AdventureRuleset),
    (army, disguise, faction): (&[ArmyStack], Option<u8>, Option<FactionId>),
    level: u8,
) -> Vec<GarrisonStackView> {
    if level == 0 || army.is_empty() {
        return Vec::new();
    }
    let shown = disguise.and_then(|disguise| disguised_type(core, army, disguise, faction));
    let hidden = disguise.is_some_and(|disguise| disguise >= DISGUISE_COUNTS);
    let words = part.params().monsters();
    (army.iter())
        .map(|stack| {
            let count = if hidden { 0 } else { stack.count };
            GarrisonStackView {
                creature: shown.unwrap_or(stack.creature),
                count_word: Some(words.map_or(0, |w| w.count_word(count))),
                count: (level == QUICK_TOP).then_some(count),
            }
        })
        .collect()
}

/// The creature every stack of a non-empty `army` shows as under Disguise at `level`
/// (ADV-INF-008), by the core's AI value (creature +0x40): below Expert the army's most valuable
/// type, the first in slot order on a tie (0x52EF91's loop: a strict comparison, read at E12 T33;
/// its empty slot weighed at creature −1's 12, `ADV-QUIRK-84`, preserve: the result is the
/// non-empty stacks' while every creature is worth more); at Expert the most valuable creature
/// of `faction` but the war machines, ids from the highest down and the first on a tie, so the
/// highest id (0x52EFDF: the original's ids 144 down, 117 in an RoE game; the engine's order the
/// original's with the war machines apart). A `faction` of none matches the factionless
/// creatures (the owner's faction −1 against each creature's −1, read at E12 T33: the neutrals',
/// not the army's). None where nothing matches: the true types (0x52F0C4).
// quirk: ADV-QUIRK-84
fn disguised_type(
    core: &Ruleset,
    army: &[ArmyStack],
    level: u8,
    faction: Option<FactionId>,
) -> Option<CreatureTypeId> {
    let value = |creature| core.creature(creature).map_or(0, |info| info.ai_value);
    let better = |best, next| {
        if value(next) > value(best) {
            next
        } else {
            best
        }
    };
    if level < DISGUISE_FACTION {
        return (army.iter()).map(|stack| stack.creature).reduce(better);
    }
    let of_faction = |creature: &CreatureTypeId| {
        core.creature(*creature).is_some_and(|info| {
            info.faction == faction && !info.flags.contains(CreatureFlag::WarMachine)
        })
    };
    (0..core.creature_count())
        .rev()
        .filter_map(CreatureTypeId::from_index)
        .filter(of_faction)
        .reduce(better)
}

/// `hero`'s [`QuickFacts`], a hero on the map: its owner's derivation ([`crate::hero_facts_of`])
/// and its spell points; none where its details break the hero model.
fn quick_facts(state: &GameState, rules: &GameRuleset, hero: HeroId) -> Option<QuickFacts> {
    crate::hero_facts_of(state, rules, hero).map(|facts| QuickFacts {
        primary: facts.primary,
        mana: state.hero(hero).map_or(0, |details| details.mana),
        morale: facts.morale,
        luck: facts.luck,
    })
}

/// Every viewer's quick view of every hero on the map it sees and does not own, by hero id then
/// player (ADV-INF-007): the viewers as [`h3_adventure::AdventureState::viewers_of`] (explored, or
/// the fringe under `ADV-QUIRK-1`: the heroes their observations show).
fn every(state: &GameState, rules: &GameRuleset) -> Vec<(HeroId, PlayerId, HeroQuickView)> {
    let adventure = state.adventure();
    let seers = crate::visions::every(state, rules);
    let mut every = Vec::new();
    for hero in adventure.heroes() {
        let seen_by = adventure.viewers_of(rules.core(), hero);
        let mut facts = None;
        let viewers = (0..adventure.players()).map(PlayerId::new);
        for (viewer, seers) in viewers.zip(&seers) {
            if viewer != hero.owner && seen_by.contains(viewer) {
                let view = quick_view((state, rules), hero, (viewer, seers), &mut facts);
                every.push((hero.id, viewer, view));
            }
        }
    }
    // A hero's id is unique on the map (ADR-0003 §9), a viewer once a hero.
    let _ = h3_kernel::order::sort_by_unique_key(&mut every, |&(hero, viewer, _)| (hero, viewer));
    every
}

/// Every viewer's quick views before a command ([`Self::of`]), kept to tell each viewer the views
/// the command changed ([`Self::tell`]; E12 T32, increment 3's design note §45; SRV-Q26: a server
/// keeps a viewer's views by events alone). The changes: an army (a battle's losses, a join, a
/// hire, a gift), level 2's facts (a level, an artifact, a cast, the day), the viewer's level (a
/// Visions reach, ADV-INF-005) and its sight (a hero newly seen: hired, freed, out of a garrison,
/// stepped or jumped into sight, or explored). Taken and told by `crate::command::apply` for a sink
/// that keeps events only.
#[derive(Debug)]
pub(crate) struct Glances(Vec<(HeroId, PlayerId, HeroQuickView)>);

impl Glances {
    /// Every viewer's quick views now.
    pub(crate) fn of(state: &GameState, rules: &GameRuleset) -> Self {
        Self(every(state, rules))
    }

    /// Tells each viewer each quick view it has now that differs from these or that it did not
    /// have (a hero it newly sees), or of a hero whose coming into its sight the command told
    /// (`sighted`: its fold made the hero's view anew), by hero id then player
    /// ([`GameEvent::HeroGlanced`] and its stacks). A hero the viewer no longer sees is told
    /// nothing: its view went with the hero's.
    // rule: ADV-INF-007, GAM-TEM-004
    pub(crate) fn tell<S: Sink>(
        self,
        state: &GameState,
        rules: &GameRuleset,
        sighted: &Sighted,
        sink: &mut S,
    ) {
        for (hero, viewer, view) in every(state, rules) {
            let was = (self.0)
                .binary_search_by_key(&(hero, viewer), |&(hero, viewer, _)| (hero, viewer))
                .ok()
                .map(|at| &self.0[at].2);
            if was != Some(&view) || sighted.saw(hero, viewer) {
                tell(viewer, hero, &view, sink);
            }
        }
    }
}

/// Tells `viewer` its quick view `view` of `hero`: [`GameEvent::HeroGlanced`], then a
/// [`GameEvent::HeroStackGlanced`] for each of its stacks in order, with its slot for a viewer
/// that sees the army by slot (the army's stacks are the view's, in its order).
fn tell<S: Sink>(viewer: PlayerId, hero: HeroId, view: &HeroQuickView, sink: &mut S) {
    sink.emit(GameEvent::HeroGlanced {
        player: viewer,
        hero,
        level: view.level,
        facts: view.facts,
        slots: view.army.is_some(),
    });
    let slots = (view.army.iter().flatten()).map(|stack| Some(stack.slot));
    for (&stack, slot) in view.stacks.iter().zip(slots.chain(iter::repeat(None))) {
        sink.emit(GameEvent::HeroStackGlanced {
            player: viewer,
            hero,
            stack,
            slot,
        });
    }
}

/// The heroes a command told coming into players' sight while it ran (`HeroSighted`, with the
/// players told), noted by `crate::command`'s watch: a viewer's fold made each such hero's view
/// anew, without its quick view, so [`Glances::tell`] tells it whatever it was before.
#[derive(Debug, Default)]
pub(crate) struct Sighted(Vec<(HeroId, Viewers)>);

impl Sighted {
    /// Notes `event` where it tells a hero coming into players' sight.
    pub(crate) fn note(&mut self, event: &GameEvent) {
        if let GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::HeroSighted { hero, .. },
            seen_by,
        }) = *event
        {
            self.0.push((hero, seen_by));
        }
    }

    /// Whether the command told `viewer` that `hero` came into its sight.
    fn saw(&self, hero: HeroId, viewer: PlayerId) -> bool {
        (self.0.iter()).any(|&(seen, by)| seen == hero && by.contains(viewer))
    }
}
