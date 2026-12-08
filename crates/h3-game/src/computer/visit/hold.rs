//! The victory town's hold (E31 T5b; survey `docs/rules/surveys/E31-computer-player.md` §3.3,
//! "The victory town"; CPU-TWN-024): `ai_victory_town_hold` 0x525200, the visit's second step in
//! an own town. A lesser hero parks in the town the special goal is to capture, with the
//! garrison's best stacks: its points set to 0 ([`holds`], taken as the visit begins, where the
//! turn's points overlay is: `super::super::turn`), then the exchange with the upper bar and the
//! formation (the recruits' own, `super::Visit`), then without a garrison hero the garrison's
//! merge into its army ([`merge`]) and the garrison emptied ([`reset`]: what the merge left there
//! is lost, survey §5.5 #26, a slip of AI-QUIRK-1; without the flag it stays).

use alloc::vec::Vec;

use h3_contracts::{HeroId, PlayerId, TownId};

use super::super::armies::Army;
use super::super::conditions;
use super::super::errand::{At, Bar, Step};
use super::super::start::Record;
use super::super::towns::{signed_sum, strongest};
use crate::conditions::Goal;
use crate::{GameRuleset, GameState};

/// Whether `hero`'s visit of `town`, a town of `player`'s (the visit's callers': `town_visit`
/// 0x4AB0CE and `ai_hero_turn` 0x526262 test the owner), holds it (`ai_victory_town_hold`
/// 0x525200's tests, read again at E31 T5b; CPU-TWN-024): `player` has two heroes or more on its
/// list (player +0x1, a signed byte), the difficulty is above Easy (game +0x1F6D8), no enemy hero
/// would take the town (+0x3 0: the threat fold's count in `record`), a garrison hero's primary
/// sum is below the visitor's (signed words, 0x525280), the special goal is to capture this town
/// (kind 6 and its tile's town, 0x525291 to 0x5252C5) and the visitor is not the player's
/// strongest hero ([`strongest`]: from 0, a tie to the later, 0x5252FD to 0x525353). Nothing of
/// it is drawn.
// rule: CPU-TWN-024
pub(in crate::computer) fn holds(
    state: &GameState,
    rules: &GameRuleset,
    (player, record): (PlayerId, &Record),
    (hero, town): (HeroId, TownId),
) -> bool {
    let (adventure, core) = (state.adventure(), rules.core());
    let list = adventure.hero_list(player);
    let threatened = record
        .towns
        .binary_search_by_key(&town, |&(t, _)| t)
        .is_ok_and(|at| record.towns[at].1 > 0);
    if list.len() < 2 || adventure.difficulty() == 0 || threatened {
        return false;
    }
    let sum = |id| {
        state
            .hero(id)
            .map_or(0, |details| signed_sum(details, core))
    };
    let visitor = sum(hero);
    let stronger = adventure
        .town_hero(town)
        .is_some_and(|held| sum(held.id) >= visitor);
    !stronger
        && conditions::goal(state) == Some(Goal::Capture(town))
        && strongest(state, core, &list) != Some(hero)
}

/// The garrison's merge into the visitor's army after the hold's exchange, when no hero holds
/// the town (`garrison_merge` 0x44B820 at 0x5253B6; CPU-TWN-024): [`Army::merge`] on the game's
/// armies as they stand, each round the human's move of the garrison stack onto the army's slot.
/// None with a garrison hero (0x5253A4).
pub(super) fn merge(
    state: &GameState,
    rules: &GameRuleset,
    (hero, town): (HeroId, TownId),
) -> Vec<Step> {
    let adventure = state.adventure();
    if adventure.town_hero(town).is_some() {
        return Vec::new();
    }
    let mut army = Army::of(adventure.hero(hero).map_or(&[][..], |h| &h.army[..]));
    let mut garrison = Army::of(adventure.upper_bar(town));
    let slot = |at: usize| u8::try_from(at).unwrap_or(u8::MAX);
    army.merge(rules, &mut garrison)
        .into_iter()
        .map(|(from, to)| {
            Step::Move(
                At(Bar::Garrison(town), slot(from)),
                At(Bar::Hero(hero), slot(to)),
            )
        })
        .collect()
}

/// The garrison emptied after the merge (`army_reset` 0x44AB00 at 0x5253C4; CPU-TWN-024): with
/// AI-QUIRK-1's flag (`slips`, survey §5.5 #26, as read: the stacks the merge left are lost) each
/// of its stacks dismissed, the human's dismissal; without it none, the stacks kept (E31 T4d2).
/// None with a garrison hero.
pub(super) fn reset(state: &GameState, town: TownId, slips: bool) -> Vec<Step> {
    let adventure = state.adventure();
    let held = adventure.town_hero(town).is_some();
    if held || !slips {
        return Vec::new();
    }
    adventure
        .upper_bar(town)
        .iter()
        .map(|stack| Step::Dismiss(At(Bar::Garrison(town), stack.slot)))
        .collect()
}
