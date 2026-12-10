//! The original computer's artifact exchange in its own town (TWN-ROW-006; `TWN-QUIRK-40`, E09
//! T89a; design note `E09-design.md` §167; AI-Q50): above Easy, with movement points left, the
//! original's computer moves artifacts between its town's visitor and the town's garrison hero
//! (`ai_heroes_artifact_exchange` 0x433FE0 both ways, from `ai_town_visit` 0x5258EC, 0x5258F5),
//! which the human's town screen cannot (`town_garrison_click` modes 7 to 9 swap the two heroes).
//! The engine admits the pair's `Manage::Artifact` (HER-ART-005's move, as a meeting's) for a
//! player that is not human while the flag is on; the moment and the order inside the visit are
//! the policy's.

use h3_content::COMPUTER_TOWN_EXCHANGE;
use h3_contracts::{HeroId, PlayerId};

use crate::{GameRuleset, GameState};

/// Whether `player` may move an artifact between the heroes `pair`, either way, outside a
/// decision as the original computer's town exchange (TWN-ROW-006), when all hold: (1) `player`
/// is not human ([`GameState::human`]); (2) `quirk.town.computer_town_exchange` is on
/// (`faithful`); (3) the difficulty is above Easy; (4) the two are one town's garrison hero and
/// visitor, both `player`'s (a garrison hero stands only in its owner's town: `Heroes` is the
/// owner's command and a capture takes the garrison hero out); (5) the visitor has movement
/// points left (the original's +0x4D test). The caller checks the turn and the decision. Out of
/// line: only a town's two heroes reach it.
// rule: TWN-ROW-006
#[cold]
#[inline(never)]
pub(crate) fn admits(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    (from, to): (HeroId, HeroId),
) -> bool {
    let adventure = state.adventure();
    if state.human(player) != Some(false)
        || !rules.core().quirks().is_enabled(COMPUTER_TOWN_EXCHANGE)
        || adventure.difficulty() == 0
    {
        return false;
    }
    // `garrison` the town's garrison hero and `visitor` its visitor, both `player`'s.
    let holds = |garrison: HeroId, visitor: HeroId| {
        let Some((town, held)) = adventure.garrisoned(garrison) else {
            return false;
        };
        held.owner == player
            && adventure.town_visitor(town) == Some(visitor)
            && adventure
                .hero(visitor)
                .is_some_and(|on| on.owner == player && on.movement > 0)
    };
    holds(from, to) || holds(to, from)
}
