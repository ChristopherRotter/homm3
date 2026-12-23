//! A hero's facts on the adventure map (E24 M6 T1b1; `docs/epics/E24-design-m6.md` §6.1): what the
//! original's creature dialog on the map (`creature_dialog_create` 0x5F3B50) shows of each stack of
//! a hero's army, its numbers with the hero (GAM-HER-004: `h3_battle::stack_stats`, the battle's own
//! derivation of `hero_bonuses_to_stack` 0x4E6120) and its morale and luck (GAM-HER-005), and the
//! hero's morale and luck effects with their sources (HER-BAT-003), which [`crate::observe`] gives
//! each own hero's owner.
//!
//! The stack's morale and luck on the map are the original's routines without a town, an enemy or
//! a special ground (`army_stack_morale` 0x44B100, `army_stack_luck` 0x44B3C0, the army's part of
//! `stack_base_morale` 0x44AE60, the hero's `hero_morale` 0x4E39B0 and `hero_luck` 0x4E36C0, the
//! Angelic Alliance's flag `player_hero_wears_artifact` 0x4BACB0): one derivation, which the
//! original's computer player values too (`computer::equip`, `computer::armies`: CPU-ART-012,
//! CPU-ARM-001; moved here from there at E24 M6 T1b1 with the user's consent of 2026-12-04, its
//! behaviour unchanged). The creatures and artifacts are told by the core's handles where the
//! original names them by id (the base pack's are the original's: the Angels 12 and 13, the Spirit
//! of Oppression 84, the Angelic Alliance 129).

use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;

use h3_adventure::{HeroBonuses, HeroOnMap};
use h3_content::{
    Affects, ArtifactTypeId, CreatureFlag, CreatureInfo, CreatureTypeId, FactionId, HeroEffect,
    Ruleset,
};
use h3_content_battle::Ability;
use h3_contracts::{ArmyStack, BattleEffect, BattleHero, HeroId, PlayerId};
use h3_heroes::{BattleBonuses, HeroDetails, TownBonus, derive_battle_hero};

use crate::{GameRuleset, GameState};

/// The Angelic Alliance (the original's artifact 129): its flag joins the alignments.
pub const ANGELIC_ALLIANCE: ArtifactTypeId = ArtifactTypeId::from_raw(129);

/// The Spirit of Oppression (the original's 84): a positive morale of the wearer's stacks is 0
/// (0x44B242).
pub const SPIRIT_OF_OPPRESSION: ArtifactTypeId = ArtifactTypeId::from_raw(84);

/// The Angel and the Archangel (12, 13): either in the army gives its base morale 1 more.
const ANGELS: [u16; 2] = [12, 13];

/// The most a stack's luck counts, either way (`army_stack_luck` 0x44B3C0's clamp, ±3).
const LUCK_RANGE: i32 = 3;

/// A hero's facts for its owner (GAM-HER-004): what the creature dialog on the map shows, and
/// since E24 M6 T3a (MCL-Q65) what the hero screen and the status window show of the hero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeroFacts {
    /// Its primary skills as the map reads them, attack, defense, power and knowledge (HER-ADV-001:
    /// the base values with its worn artifacts', between the ruleset's bounds;
    /// [`h3_heroes::primary_skills`]): the original's +0x476 to +0x479, which the hero screen and
    /// the status window show.
    pub primary: [u8; 4],
    /// Its own morale as `hero_morale` 0x4E39B0 computes it without its clamp (GAM-HER-005; the
    /// status window and the hero screen draw it held to -3..3), saturated to `i8`.
    pub morale: i8,
    /// Its own luck as `hero_luck` 0x4E36C0 computes it without its clamp (GAM-HER-005),
    /// saturated to `i8`.
    pub luck: i8,
    /// Its maximum spell points (HER-MAN-001, [`h3_heroes::max_mana`]): the hero screen's
    /// "points / maximum".
    pub mana_max: u16,
    /// Its morale and luck effects with their sources, as its battle hero carries them with its
    /// battle bonuses on the map (HER-BAT-003, HER-ADV-008: the `Morale`, `Luck`, `MoraleAtMost`
    /// and `LuckAtMost` effects, in their order): the right-click texts' lists.
    pub morale_luck: Vec<BattleEffect>,
    /// Whether any hero of its owner, itself or another, wears the Angelic Alliance (GAM-HER-005;
    /// E24 M6 T9): the flag the stacks' morale is summed with, which joins the army's alignments
    /// in the morale's description (`army_stack_morale` 0x44B100's `player_hero_wears_artifact`
    /// 0x4BACB0). No stack's morale tells it where a bound holds every one.
    pub alliance: bool,
    /// Each occupied slot of its army, in its army's order.
    pub stacks: Vec<StackFacts>,
}

/// A stack's facts with its hero (GAM-HER-004, GAM-HER-005).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackFacts {
    /// Its army slot.
    pub slot: u8,
    /// Attack with the hero's.
    pub attack: u16,
    /// Defense with the hero's.
    pub defense: u16,
    /// Damage, the low and the high end.
    pub damage: [u16; 2],
    /// A creature's health.
    pub health: u32,
    /// Speed.
    pub speed: u8,
    /// Morale, not clamped (the dialog's picture holds it to −3..3), saturated to `i8`.
    pub morale: i8,
    /// Luck, held to −3..3.
    pub luck: i8,
}

/// The facts of a hero (GAM-HER-004): `details` its details, `hero` its battle hero as
/// `h3_heroes::derive_battle_hero` derives it with its battle bonuses on the map, `army` its army
/// by slot and `alliance` whether any hero of its owner wears the Angelic Alliance
/// ([`alliance_worn`]). Each stack of a creature the battle part knows: its numbers with the hero
/// as a battle on no native terrain starts them (`h3_battle::stack_stats` with no native bonus:
/// the original's `hero_bonuses_to_stack` 0x4E6120, which the dialog asks of a copy of the
/// creature's record), its morale ([`stack_morale`] of the army's base, [`base_morale`], plus the
/// hero's own, [`hero_morale_and_luck`]; not clamped) and its luck ([`stack_luck`] of the hero's
/// own): `army_stack_morale` 0x44B100 and `army_stack_luck` 0x44B3C0 as the dialog asks them, with
/// no town and no special ground (E24 design §6.1). Since E24 M6 T3a the hero's own: its primary
/// skills as the map reads them, its own morale and luck ([`hero_morale_and_luck`]) and its most
/// spell points.
// rule: GAM-HER-004, GAM-HER-005
pub fn hero_facts(
    rules: &GameRuleset,
    details: &HeroDetails,
    hero: &BattleHero,
    army: &[ArmyStack],
    alliance: bool,
) -> HeroFacts {
    let battle = rules.battle();
    let (morale, luck) = hero_morale_and_luck(hero);
    let factions = alliance_factions(rules);
    let join = joined(&factions, alliance);
    let base = base_morale(rules, army.iter().map(|s| s.creature), join).wrapping_add(morale);
    let spirit = wears(rules.core(), details, SPIRIT_OF_OPPRESSION);
    let stacks = army
        .iter()
        .filter_map(|s| {
            battle.creature(s.creature).map(|creature| {
                let stats = h3_battle::stack_stats(battle, Some(hero), (s.creature, creature), 0);
                let morale = stack_morale(rules, s.creature, base, spirit);
                StackFacts {
                    slot: s.slot,
                    attack: stats.attack,
                    defense: stats.defense,
                    damage: [stats.damage_min, stats.damage_max],
                    health: stats.max_hp,
                    speed: stats.speed,
                    // Within `i8` after the clamp.
                    morale: i8::try_from(morale.clamp(-128, 127)).unwrap_or_default(),
                    // Within ±3.
                    luck: i8::try_from(stack_luck(rules, s.creature, luck)).unwrap_or_default(),
                }
            })
        })
        .collect();
    let morale_luck = hero
        .effects
        .iter()
        .filter(|e| {
            matches!(
                e,
                BattleEffect::Morale { .. }
                    | BattleEffect::Luck { .. }
                    | BattleEffect::MoraleAtMost { .. }
                    | BattleEffect::LuckAtMost { .. }
            )
        })
        .copied()
        .collect();
    let saturated = |value: i32| i8::try_from(value.clamp(-128, 127)).unwrap_or_default();
    HeroFacts {
        primary: h3_heroes::primary_skills(details, rules.core()),
        morale: saturated(morale),
        luck: saturated(luck),
        mana_max: h3_heroes::max_mana(details, rules.core()),
        morale_luck,
        alliance,
        stacks,
    }
}

/// What a player's own heroes' facts are made of (GAM-HER-004; E24 M8 T3c): each of its heroes on
/// the map, then in its towns' garrisons, with its details, its bonuses on the map and its army;
/// since E09 T83b what its towns give every hero of its (TWN-GRB-002).
/// The facts ([`facts_from`]) are a function of these and the rules alone, so a session that keeps
/// what it last derived them from derives them again only when these changed
/// ([`FactsInputs::is_of`]): derived anew for every player after every command, they cost five
/// times the commands' `apply` over the golden replays (E24 M8 T3c's measure, design-m8 §8.13).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FactsInputs {
    /// The heroes, in the state's order.
    heroes: Vec<HeroInputs>,
    /// What the player's towns give every hero of its (E09 T83b, TWN-GRB-002: the morale and luck
    /// of its Grail buildings).
    towns: TownsGiven,
}

/// A hero's part of [`FactsInputs`].
#[derive(Debug, Clone, PartialEq, Eq)]
struct HeroInputs {
    id: HeroId,
    /// Its details from the game's store (every hero on the map or in a garrison has them).
    details: Option<Arc<HeroDetails>>,
    /// Its bonuses on the map (`AdventureState::visit_marks`): its battle bonuses' source.
    bonuses: HeroBonuses,
    /// Its army by slot.
    army: Vec<ArmyStack>,
}

impl HeroInputs {
    /// Whether these are what `hero`'s part is made of in `state`.
    fn is_of(&self, state: &GameState, hero: &HeroOnMap) -> bool {
        self.id == hero.id
            && self.army == hero.army
            && self.details.as_ref() == state.heroes().get(usize::from(hero.id.raw()))
            && self.bonuses == *state.adventure().visit_marks(hero.id).bonuses()
    }
}

/// `player`'s own heroes in `state`: on the map, then in its towns' garrisons.
fn own_heroes(state: &GameState, player: PlayerId) -> impl Iterator<Item = &HeroOnMap> {
    let adventure = state.adventure();
    let held = adventure.town_heroes().iter().map(|(_, hero)| hero);
    (adventure.heroes().iter().chain(held)).filter(move |hero| hero.owner == player)
}

impl FactsInputs {
    /// What `player`'s own heroes' facts are made of in `state`.
    #[must_use]
    pub fn of(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Self {
        let heroes = own_heroes(state, player)
            .map(|hero| HeroInputs {
                id: hero.id,
                details: state.heroes().get(usize::from(hero.id.raw())).cloned(),
                bonuses: state.adventure().visit_marks(hero.id).bonuses().clone(),
                army: hero.army.clone(),
            })
            .collect();
        let towns = towns_given(state, rules, player);
        Self { heroes, towns }
    }

    /// Whether these are still what `player`'s own heroes' facts are made of in `state`: compared
    /// in place, nothing copied (a hero's details first by their place in the store).
    #[must_use]
    pub fn is_of(&self, state: &GameState, rules: &GameRuleset, player: PlayerId) -> bool {
        let mut kept = self.heroes.iter();
        own_heroes(state, player).all(|hero| kept.next().is_some_and(|k| k.is_of(state, hero)))
            && kept.next().is_none()
            && self.towns == towns_given(state, rules, player)
    }

    /// Each own hero's army in these, by slot, with the hero, in the state's order (E24 M8 T3d):
    /// what a session tells a player of its heroes' armies when they changed (`h3-protocol`'s
    /// `GameArmies`), since no event tells a battle's survivors or the slot creatures joined at.
    pub fn armies(&self) -> impl Iterator<Item = (HeroId, &[ArmyStack])> {
        (self.heroes.iter()).map(|hero| (hero.id, &hero.army[..]))
    }

    /// Each own hero's details in these, with the hero, in the state's order (E24 M8 T3e1): what a
    /// session tells a player of its heroes' details when they changed (`h3-protocol`'s
    /// `GameDetails`), since no event tells the spell points a new day restores, where an added
    /// artifact lands or the levels a level-up's answer last offered Wisdom and a school at; none
    /// for a hero whose details the store lacks.
    pub fn details(&self) -> impl Iterator<Item = (HeroId, Option<&HeroDetails>)> {
        (self.heroes.iter()).map(|hero| (hero.id, hero.details.as_deref()))
    }
}

/// The facts of `player`'s own heroes (GAM-HER-004), by id: what [`facts_from`] derives from
/// [`FactsInputs::of`], read in place. What [`crate::observe`] gives as each own hero's `facts`;
/// since E24 M8 T3c (`MCL-STUB-100`) what a session tells the player after a command whenever a
/// hero's changed (`h3-protocol`'s `GameFacts`), as [`crate::decision`] is.
// rule: GAM-HER-004
#[must_use]
pub fn own_facts(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
) -> Vec<(HeroId, HeroFacts)> {
    derive(
        rules,
        &own_parts(state, player),
        towns_given(state, rules, player),
    )
}

/// The facts of `hero`, a hero on the map or (since E24 M7 T9) in a town's garrison, as its owner
/// has them (GAM-HER-004): [`own_facts`]' derivation for it alone, with what its owner's towns give
/// and the Angelic Alliance's flag of all its owner's heroes; none for a hero in neither or whose
/// details break the hero model. What [`crate::observe`] gives the visitor's owner of its open
/// meeting's ally's hero (GAM-TEM-003; E24 M6 T4b3a: the exchange screen's other hero's primary
/// skills, morale, luck and most spell points, as the original's screen reads them off the hero),
/// and a town's screen of an ally's hero there (TWN-VEW-009, [`crate::AllyHeroView`]).
// rule: GAM-HER-004, GAM-TEM-003, TWN-VEW-009
#[must_use]
pub fn hero_facts_of(state: &GameState, rules: &GameRuleset, hero: HeroId) -> Option<HeroFacts> {
    let adventure = state.adventure();
    let held = || {
        let mut held = adventure.town_heroes().iter().map(|(_, on)| on);
        held.find(|on| on.id == hero)
    };
    let owner = adventure.hero(hero).or_else(held)?.owner;
    let parts = own_parts(state, owner);
    let alliance = alliance_of(&parts);
    let towns = towns_given(state, rules, owner);
    (parts.iter().find(|h| h.id == hero)).and_then(|h| derive_one(rules, h, towns, alliance))
}

/// The parts of `player`'s own heroes' facts, borrowed from `state`, in [`own_heroes`]' order.
fn own_parts(state: &GameState, player: PlayerId) -> Vec<Parts<'_>> {
    own_heroes(state, player)
        .map(|hero| Parts {
            id: hero.id,
            details: state.hero(hero.id),
            bonuses: state.adventure().visit_marks(hero.id).bonuses(),
            army: &hero.army,
        })
        .collect()
}

/// What `player`'s towns give every hero of its (TWN-GRB-002; E09 T83b): the morale and luck of
/// its Grail buildings ([`crate::town::grail::owner_bonuses`]).
fn towns_given(state: &GameState, rules: &GameRuleset, player: PlayerId) -> TownsGiven {
    crate::town::grail::owner_bonuses(state, rules.towns(), Some(player))
}

/// The morale and luck a player's towns give every hero of its, as [`towns_given`].
type TownsGiven = (Option<TownBonus>, Option<TownBonus>);

/// The facts of a player's own heroes made of `inputs` (GAM-HER-004), by id.
#[must_use]
pub fn facts_from(rules: &GameRuleset, inputs: &FactsInputs) -> Vec<(HeroId, HeroFacts)> {
    let parts: Vec<Parts<'_>> = (inputs.heroes.iter())
        .map(|h| Parts {
            id: h.id,
            details: h.details.as_deref(),
            bonuses: &h.bonuses,
            army: &h.army,
        })
        .collect();
    derive(rules, &parts, inputs.towns)
}

/// A hero's part of its facts' inputs, borrowed from the state or from [`FactsInputs`].
struct Parts<'a> {
    id: HeroId,
    details: Option<&'a HeroDetails>,
    bonuses: &'a HeroBonuses,
    army: &'a [ArmyStack],
}

/// The facts of a player's own heroes `heroes` (GAM-HER-004), by id: each hero's battle hero
/// derived from its details with its battle bonuses on the map and, since E09 T83b, what the
/// player's `towns` give (TWN-GRB-002), the Alliance's flag of all of them (the player's heroes on
/// the map and in its towns' garrisons, as [`alliance_worn`]). A hero whose details break the hero
/// model has none.
fn derive(
    rules: &GameRuleset,
    heroes: &[Parts<'_>],
    towns: TownsGiven,
) -> Vec<(HeroId, HeroFacts)> {
    let alliance = alliance_of(heroes);
    let mut facts: Vec<(HeroId, HeroFacts)> = (heroes.iter())
        .filter_map(|h| derive_one(rules, h, towns, alliance).map(|facts| (h.id, facts)))
        .collect();
    // A hero's id is unique (ADR-0003 §9).
    let _ = h3_kernel::order::sort_by_unique_key(&mut facts, |&(id, _)| id);
    facts
}

/// Whether any of a player's `heroes` wears the Angelic Alliance (as [`alliance_worn`]).
fn alliance_of(heroes: &[Parts<'_>]) -> bool {
    (heroes.iter()).any(|h| h.details.is_some_and(wears_alliance))
}

/// The numbers of the stacks of `on` as the town screen's creature dialogs show them (GAM-HER-004,
/// TWN-VEW-009; `creature_dialog` 0x4C6C50 with the hero and the town: `stack_base_morale` 0x44AE60,
/// `stack_base_luck` 0x44B2D0): its facts' ([`hero_facts_of`]) with the town's `given` morale and
/// luck added to the hero's, under each stack's own rules; none as [`hero_facts_of`].
// rule: GAM-HER-004, GAM-HER-005, TWN-VEW-009
pub(crate) fn stacks_in_town(
    state: &GameState,
    rules: &GameRuleset,
    on: &HeroOnMap,
    given: (i32, i32),
) -> Option<Vec<StackFacts>> {
    let spirit = (state.hero(on.id))
        .is_some_and(|details| wears(rules.core(), details, SPIRIT_OF_OPPRESSION));
    let factions = alliance_factions(rules);
    let join = joined(&factions, player_alliance(state, on.owner));
    let base = base_morale(rules, on.army.iter().map(|s| s.creature), join) + given.0;
    hero_facts_of(state, rules, on.id).map(|facts| {
        let base = base + i32::from(facts.morale);
        let luck = i32::from(facts.luck) + given.1;
        let numbers = |stack: &ArmyStack, now: &StackFacts| {
            let morale = stack_morale(rules, stack.creature, base, spirit).clamp(-128, 127);
            StackFacts {
                morale: i8::try_from(morale).unwrap_or_default(),
                luck: i8::try_from(stack_luck(rules, stack.creature, luck)).unwrap_or_default(),
                ..*now
            }
        };
        // A stack of a creature the battle part lacks has no numbers, as in the facts.
        let now = |stack: &ArmyStack| facts.stacks.iter().find(|now| now.slot == stack.slot);
        (on.army.iter())
            .filter_map(|stack| now(stack).map(|now| numbers(stack, now)))
            .collect()
    })
}

/// Whether any of `player`'s heroes, on the map or in its towns' garrisons, wears the Angelic
/// Alliance ([`alliance_of`]; TWN-VEW-009: an ally's, told with its hero's facts).
pub(crate) fn player_alliance(state: &GameState, player: PlayerId) -> bool {
    alliance_of(&own_parts(state, player))
}

/// The facts of one of a player's heroes `h` (GAM-HER-004), as [`derive`] gives them with what
/// the player's `towns` give and its heroes' Alliance flag `alliance`; none for a hero whose
/// details break the hero model.
fn derive_one(
    rules: &GameRuleset,
    h: &Parts<'_>,
    (town_morale, town_luck): TownsGiven,
    alliance: bool,
) -> Option<HeroFacts> {
    h.details.and_then(|details| {
        let bonuses = BattleBonuses {
            town_morale,
            town_luck,
            ..h.bonuses.battle()
        };
        derive_battle_hero(details, bonuses, rules.core())
            .ok()
            .map(|hero| hero_facts(rules, details, &hero, h.army, alliance))
    })
}

/// Whether a morale or luck effect on `affects` reaches the hero's own stacks.
fn own_side(affects: Affects) -> bool {
    affects != Affects::Enemy
}

/// The hero's own morale and luck as `hero_morale` 0x4E39B0 and `hero_luck` 0x4E36C0 compute them
/// without their clamp (GAM-HER-005): the morale and luck `hero`, its battle hero, carries to its
/// own side (`h3_heroes::derive_battle_hero` with its battle bonuses on the map: its skills,
/// artifacts, specialty and visits), summed; its luck 0 when it carries a luck cap (the Hourglass
/// of the Evil Hour: the original's test of artifact 85). Neither cap of the enemy's is read. Since
/// E09 T83b with the owner's Grail buildings' +2 (the Colossus', the Spirit Guardian's;
/// TWN-GRB-002), which the battle hero carries as its building's effects.
// rule: GAM-HER-005
pub fn hero_morale_and_luck(hero: &BattleHero) -> (i32, i32) {
    let (mut morale, mut luck, mut capped) = (0_i32, 0_i32, false);
    for effect in &hero.effects {
        match *effect {
            BattleEffect::Morale {
                amount, affects, ..
            } if own_side(affects) => morale += i32::from(amount),
            BattleEffect::Luck {
                amount, affects, ..
            } if own_side(affects) => luck += i32::from(amount),
            BattleEffect::LuckAtMost { affects, .. } if own_side(affects) => capped = true,
            _ => {}
        }
    }
    (morale, if capped { 0 } else { luck })
}

/// Whether any of `heroes` wears the Angelic Alliance, a worn one (`player_hero_wears_artifact`
/// 0x4BACB0 with 129 over a player's heroes on the map and in its towns' garrisons; GAM-HER-005):
/// the Alliance's flag of the player's stacks' morale.
pub fn alliance_worn(state: &GameState, heroes: impl IntoIterator<Item = HeroId>) -> bool {
    (heroes.into_iter()).any(|hero| state.hero(hero).is_some_and(wears_alliance))
}

/// Whether `details` wear the Angelic Alliance itself ([`alliance_worn`]'s test of a hero).
fn wears_alliance(details: &HeroDetails) -> bool {
    (details.worn.iter().flatten()).any(|i| i.artifact == ANGELIC_ALLIANCE)
}

/// Whether `details` wear `artifact`, alone or as a part of a worn combination
/// (`hero_wears_artifact` 0x4D91F0).
pub fn wears(core: &Ruleset, details: &HeroDetails, artifact: ArtifactTypeId) -> bool {
    details.worn.iter().flatten().any(|item| {
        item.artifact == artifact
            || core
                .artifact(item.artifact)
                .is_some_and(|a| a.parts.contains(&artifact))
    })
}

/// `creature`'s core info.
pub(crate) fn info(rules: &GameRuleset, creature: CreatureTypeId) -> Option<&CreatureInfo> {
    rules.core().creature(creature)
}

/// Whether `creature` has `flag`.
pub(crate) fn has(rules: &GameRuleset, creature: CreatureTypeId, flag: CreatureFlag) -> bool {
    info(rules, creature).is_some_and(|c| c.flags.contains(flag))
}

/// `creature`'s faction, none for a neutral one.
pub(crate) fn faction(rules: &GameRuleset, creature: CreatureTypeId) -> Option<FactionId> {
    info(rules, creature).and_then(|c| c.faction)
}

/// Whether `creature` is one of `ids`.
pub(crate) fn is_one_of(creature: CreatureTypeId, ids: [u16; 2]) -> bool {
    ids.contains(&creature.raw())
}

/// An army's alignments as `army_alignment_count` 0x44ABB0 counts them, `creatures` its stacks'
/// creatures: each stack but a war machine's by its faction (the neutral first), and how many
/// hold one.
pub(crate) fn raw_alignments(
    rules: &GameRuleset,
    creatures: impl Iterator<Item = CreatureTypeId>,
) -> (u16, Vec<u8>) {
    let mut counts = vec![0_u8; rules.core().factions().len() + 1];
    for c in creatures {
        if !has(rules, c, CreatureFlag::WarMachine) {
            let at = faction(rules, c).map_or(0, |f| f.index() + 1);
            counts
                .get_mut(at)
                .into_iter()
                .for_each(|n| *n = n.wrapping_add(1));
        }
    }
    let held = counts.iter().filter(|&&n| n > 0).count();
    (u16::try_from(held).unwrap_or(u16::MAX), counts)
}

/// An army's base morale without a hero, a town or an enemy (`stack_base_morale` 0x44AE60's army
/// part; GAM-HER-005), `creatures` its stacks' creatures, `join` the Alliance's factions when its
/// flag is set ([`joined`]): 2 less its raw alignments ([`raw_alignments`]), with the Alliance one
/// more for each faction it joins past the first present; 1 less with an undead stack; 1 more with
/// an Angel or an Archangel.
// rule: GAM-HER-005
pub fn base_morale(
    rules: &GameRuleset,
    mut creatures: impl Iterator<Item = CreatureTypeId> + Clone,
    join: &[FactionId],
) -> i32 {
    let (held, counts) = raw_alignments(rules, creatures.clone());
    let joined = (1..counts.len())
        .filter(|&at| counts[at] > 0)
        .filter(|&at| FactionId::from_index(at - 1).is_some_and(|f| join.contains(&f)))
        .count();
    let joined = i32::try_from(joined).unwrap_or(i32::MAX);
    let mut held = i32::from(held);
    if joined > 1 {
        held = held.wrapping_add(1 - joined);
    }
    let undead = creatures
        .clone()
        .any(|c| has(rules, c, CreatureFlag::Undead));
    let angels = creatures.any(|c| is_one_of(c, ANGELS));
    (2 - held) - i32::from(undead) + i32::from(angels)
}

/// The factions the Angelic Alliance joins (`alignment_join_towns` 0x44A460: Castle, Rampart,
/// Tower, Stronghold and Fortress): its own `alignment_group`, as the battle reads it
/// (BAT-HER-007), none without the artifact.
pub fn alliance_factions(rules: &GameRuleset) -> Vec<FactionId> {
    let core = rules.core();
    core.artifact(ANGELIC_ALLIANCE)
        .into_iter()
        .flat_map(|a| &a.effects)
        .filter_map(|e| match e {
            HeroEffect::AlignmentGroup { factions } => Some(factions),
            _ => None,
        })
        .flatten()
        .copied()
        .collect()
}

/// The factions an army joins (the Alliance's flag): the Alliance's `factions` when `on`, else
/// none.
pub fn joined(factions: &[FactionId], on: bool) -> &[FactionId] {
    if on { factions } else { &[] }
}

/// The least morale or luck `creature`'s battle abilities give it (the Minotaurs' morale 1, the
/// original's 78 and 79 at 0x44B227; the Halfling's luck 1, its 138 at 0x44B44B).
fn least(rules: &GameRuleset, creature: CreatureTypeId, morale: bool) -> Option<i32> {
    rules
        .battle()
        .abilities(creature)
        .iter()
        .find_map(|ability| match (morale, *ability) {
            (true, Ability::MinimumMorale { value }) | (false, Ability::MinimumLuck { value }) => {
                Some(i32::from(value))
            }
            _ => None,
        })
}

/// A stack's morale (`army_stack_morale` 0x44B100 with no special ground and without its clamp;
/// GAM-HER-005): 0 for a creature without morale (flag 0x20000); else `base` (the hero's own
/// morale and the army's base, `stack_base_morale` 0x44AE60: [`hero_morale_and_luck`],
/// [`base_morale`]), at least the creature's least morale, 0 when positive and the hero wears the
/// Spirit of Oppression (`spirit`). The creature dialog shows it as it is; the computer's
/// valuation holds it to −3..3 (its clamp, CPU-ART-012).
// rule: GAM-HER-005
pub fn stack_morale(rules: &GameRuleset, creature: CreatureTypeId, base: i32, spirit: bool) -> i32 {
    if has(rules, creature, CreatureFlag::NoMorale) {
        return 0;
    }
    let mut morale = least(rules, creature, true).map_or(base, |at_least| base.max(at_least));
    if spirit && morale > 0 {
        morale = 0;
    }
    morale
}

/// A stack's luck (`army_stack_luck` 0x44B3C0 with no special ground and its clamp; GAM-HER-005):
/// the hero's own luck (`stack_base_luck` 0x44B2D0 with no enemy: 0 with the Hourglass of the Evil
/// Hour, as [`hero_morale_and_luck`] holds it), at least the creature's least luck, held to
/// −3..3.
// rule: GAM-HER-005
pub fn stack_luck(rules: &GameRuleset, creature: CreatureTypeId, luck: i32) -> i32 {
    least(rules, creature, false)
        .map_or(luck, |at_least| luck.max(at_least))
        .clamp(-LUCK_RANGE, LUCK_RANGE)
}
