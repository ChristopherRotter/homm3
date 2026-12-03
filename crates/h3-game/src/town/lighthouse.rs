//! The towns' sea points as the game counts them (TWN-LHT-001; E09 T68c, the town epic's design
//! note §127 and §121 call 4; survey `E09-hero-buildings.md` §5, the original's
//! `hero_max_land_movement` 0x4E4A81 to 0x4E4B03, batch TWN-7's row TWN-7-6): the towns with a
//! standing Lighthouse ([`h3_towns::has_lighthouse`]) that count for each player, set in the
//! adventure's towns' sea points ([`AdventureState::set_town_lighthouses`]) whenever they can
//! change: the new game (before the adventure's start, whose heroes take them), a build (a
//! command's and a town event's, [`super::command::build_told`]) and a capture
//! ([`super::capture::capture`]). A defeated player owns no town, so its defeat changes none.

use h3_adventure::{AdventureState, MAX_PLAYERS};
use h3_content::LIGHTHOUSE_EVERY_OWNER;
use h3_towns::Towns;

use crate::{GameRuleset, GameState};

/// Counts, for each player, the towns of the map with a standing Lighthouse whose points its
/// heroes take, and sets them in `adventure` (TWN-LHT-001; design §127): with `TWN-QUIRK-24` on
/// (`faithful`, the original's: no owner test) every such town for every player, a neutral's and
/// an enemy's too; off (`strict-fixed`, VCMI's) each player's own. A town the store lacks counts
/// for nobody (the store holds every town of the map).
// rule: TWN-LHT-001
pub(crate) fn set_sea_points(adventure: &mut AdventureState, towns: &Towns, rules: &GameRuleset) {
    let part = rules.towns();
    let every = rules.core().quirks().is_enabled(LIGHTHOUSE_EVERY_OWNER);
    let mut counts = [0_u32; MAX_PLAYERS as usize];
    let map = adventure.map();
    for &index in map.towns() {
        let lit = map
            .town_id(index)
            .and_then(|town| towns.get(town))
            .is_some_and(|record| h3_towns::has_lighthouse(record, part));
        if !lit {
            continue;
        }
        if every {
            for count in &mut counts {
                *count = count.saturating_add(1);
            }
        } else if let Some(count) = adventure
            .owner(index)
            .and_then(|owner| counts.get_mut(owner.index()))
        {
            *count = count.saturating_add(1);
        }
    }
    adventure.set_town_lighthouses(rules.adventure(), counts);
}

/// [`set_sea_points`] on `state` after a change of its towns' buildings or owners (a build, a
/// capture).
pub(crate) fn changed(state: &mut GameState, rules: &GameRuleset) {
    let (adventure, towns) = state.adventure_and_towns();
    set_sea_points(adventure, towns, rules);
}
