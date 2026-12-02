//! The town's buildings a hero visits (E09 increment 7, T67a; design note `E09-design.md` §121
//! call 1, §123, §124; survey `E09-hero-buildings.md` §2, §3: the original's
//! `town_visit_buildings` 0x5BD8E0 and its callers): for each hero in the caller's order, the
//! Mana Vortex (TWN-GLD-009, [`guild::vortex_to`]), the Stables (TWN-STB-001) and the building
//! visited once (TWN-ONC-001), the original's branch order; then, at the visit's end and the
//! opening, the guild's learning (TWN-GLD-005). The town context says what stands
//! ([`h3_towns::building_visit`]), the adventure holds the marks (the Stables' week mark, the
//! town's once-per-hero mark: E08's), the game gives the gains.

use h3_contracts::{HeroId, PlayerId, TownId};
use h3_heroes::HeroChange;
use h3_towns::{VisitGain, VisitPrimary};

use super::guild;
use crate::command::Sink;
use crate::{GameRuleset, GameState};

/// The town's visit (TWN-GLD-005, TWN-GLD-009, TWN-STB-001, TWN-ONC-001; design §121 call 1;
/// survey `E09-hero-buildings.md` §2.3: the original's `town_screen_init` 0x5C63C0, its garrison
/// hero, then its visitor, each visiting the buildings, then the learning): [`by_both`], then the
/// visitor's, then the garrison hero's learning ([`guild::learn`]). Called at the visit's end (a
/// step or a `Revisit` entering a town of the team, an undefended capture:
/// `GameState::settle_outcome`'s `town_entered`, after the capture's effects) and by the opening
/// ([`guild::open`]). Not at a siege's end (it teaches alone) nor a turn's start (decision 239: a
/// capturing hero gains at the next opening or visit).
// rule: TWN-GLD-005, TWN-GLD-009, TWN-STB-001, TWN-ONC-001
pub(crate) fn visit<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    town: TownId,
    sink: &mut S,
) {
    by_both(state, rules, town, sink);
    guild::learn(state, rules, town, sink);
}

/// The town's garrison hero, then its visitor, visit its buildings ([`by`]): the visit's and the
/// opening's ([`visit`]) and every build's after its learning (the original's `town_build_effects`
/// 0x5BEDE0 with its argument "visit", 0x5BF17F to 0x5BF1F6: a command's and a town event's,
/// [`super::command::build_told`]), so a building's own build gives it at once.
// rule: TWN-GLD-009, TWN-STB-001, TWN-ONC-001
pub(crate) fn by_both<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    town: TownId,
    sink: &mut S,
) {
    let [visitor, garrison] = guild::heroes(state, town);
    by(state, rules, town, [garrison, visitor], sink);
}

/// Each of `heroes` in order, with its owner, visits `town`'s buildings (TWN-GLD-009,
/// TWN-STB-001, TWN-ONC-001; design §121 call 1, §123, §124; survey `E09-hero-buildings.md` §2,
/// §3: the original's `town_visit_buildings` 0x5BD8E0, its branches in order, none returning
/// early): the Mana Vortex where it raises the hero's points ([`guild::vortex_to`], the town's
/// week flag taken, so a later hero gets none); the Stables where a building of role `stables`
/// stands, the adventure part's Stables' points under its week mark
/// ([`h3_adventure::AdventureState::give_town_stables`]: told by the command's `MovementChanged`
/// and `TimedMarkChanged`); the building visited once where one stands and the hero is not marked
/// for the town ([`once`]). No owner, team or day is tested (survey §2: an ally's visitor and an
/// ally's garrison hero take them too). Called by [`by_both`] and a town's hire (the hired hero
/// alone: [`super::hire::hire`], the original's `town_tavern_click` 0x5D846C).
// rule: TWN-GLD-009, TWN-STB-001, TWN-ONC-001
pub(crate) fn by<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    town: TownId,
    heroes: [Option<(HeroId, PlayerId)>; 2],
    sink: &mut S,
) {
    if heroes.iter().all(Option::is_none) {
        return;
    }
    // A town the store lacks visits nothing (no game holds one: every map town has a record).
    let stands = state
        .towns()
        .get(town)
        .map_or(h3_towns::BuildingVisit::NONE, |record| {
            h3_towns::building_visit(record, rules.towns())
        });
    for hero in heroes.into_iter().flatten() {
        guild::vortex_to(state, rules, town, [Some(hero), None], sink);
        // rule: TWN-STB-001
        if stands.stables {
            let (adventure, _) = state.adventure_with_heroes();
            adventure.give_town_stables(rules.adventure(), hero.0);
        }
        if let Some(gain) = stands.once {
            once(state, rules, (town, gain), hero, sink);
        }
    }
}

/// The building visited once of `town` to `hero` (TWN-ONC-001; design §123; survey
/// `E09-hero-buildings.md` §2, §2.1, §2.2): when the hero is not marked for the town, the mark set
/// (E08's once-per-hero mark of the town's object, decision 246:
/// [`h3_adventure::AdventureState::mark_town`]), then the gain told to the hero's `owner`
/// (`HeroChanged`): a primary skill raised by the role's amount (`HeroChange::GainPrimary`, at most
/// the core's `primary_max`: ADV-QUIRK-13's fix), or the role's experience times the hero's
/// Learning (`h3_heroes::learning_experience`, HER-EXP-001's truncation: the Learning Stone's
/// rule, 1 000, 1 050, 1 100, 1 150) under the scenario's level limit (HER-EXP-003: the mark set
/// at the limit too), then its levels ([`GameState::give_levels`], GAM-DEC-002: one with two
/// offers opens the owner's decision). A marked hero gets nothing.
// rule: TWN-ONC-001
fn once<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    (town, gain): (TownId, VisitGain),
    (hero, owner): (HeroId, PlayerId),
    sink: &mut S,
) {
    let (adventure, _) = state.adventure_with_heroes();
    if !adventure.mark_town(town, hero) {
        return;
    }
    let core = rules.core();
    match gain {
        VisitGain::Primary(VisitPrimary { skill, amount }) => {
            let mut gains = [0; 4];
            gains[skill.index()] = amount;
            let change = HeroChange::GainPrimary(gains);
            state.change_hero(core, hero, Some(owner), change, sink);
        }
        VisitGain::Experience(amount) => {
            let experience = state.hero(hero).map_or(0, |details| {
                h3_heroes::learning_experience(details, core, amount)
            });
            let change = HeroChange::GainExperience(experience);
            state.change_hero(core, hero, Some(owner), change, sink);
            state.give_levels(rules, (hero, owner), sink);
        }
    }
}
