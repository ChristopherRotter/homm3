//! The Cover of Darkness's new day as the game composes it (TWN-COV-001; E09 T69b, the town
//! epic's design note §129, decisions 242, 245 (7), 247; survey `E09-hero-buildings.md` §6.2, the
//! original's `new_day` 0x4C8101 to 0x4C810C): the towns with a standing Cover and each one's
//! radius (`h3_towns::cover_radius`), and every town's sight for the re-reveal
//! (`h3_towns::sight_radius`), which the adventure's hide reads
//! (`h3_adventure::AdventureState::hide_covered`). Since E12 T25 every town's sight serves a
//! Cover of Darkness object's visit too ([`reveals`]; ADV-INF-003, E12 decision 59).

use alloc::vec::Vec;

use h3_adventure::TownReveal;
use h3_contracts::TownId;
use h3_towns::Towns;

use crate::GameRuleset;

/// The towns with a standing Cover, each with its radius, and every town's re-reveal by `TownId`.
pub(crate) type Covers = (Vec<(TownId, u8)>, Vec<TownReveal>);

/// The towns of `towns` with a standing Cover of Darkness, each with its radius, in town order,
/// and every town's re-reveal by `TownId` ([`reveals`]); none when no Cover stands, so that a new
/// day without one reads no town twice and changes no fog (TWN-COV-001).
// rule: TWN-COV-001
pub(crate) fn covers(towns: &Towns, rules: &GameRuleset) -> Option<Covers> {
    let part = rules.towns();
    let covers: Vec<(TownId, u8)> = ids(towns)
        .filter_map(|town| {
            let radius = towns
                .get(town)
                .and_then(|t| h3_towns::cover_radius(t, part));
            radius.map(|radius| (town, radius))
        })
        .collect();
    if covers.is_empty() {
        return None;
    }
    Some((covers, reveals(towns, rules)))
}

/// Every town's re-reveal after a Cover's hide, by `TownId` (TWN-COV-001; since E12 T25 a Cover
/// of Darkness object's visit's too, ADV-INF-003, E12 decision 59): its sight radius (5, a Lookout
/// Tower's 20; a Grail's whole map only at the start, the original's `reveal_owned` 0x4C7D44).
// rule: TWN-COV-001, ADV-INF-003
pub(crate) fn reveals(towns: &Towns, rules: &GameRuleset) -> Vec<TownReveal> {
    let part = rules.towns();
    ids(towns)
        .map(|town| {
            let sight = towns
                .get(town)
                .map(|record| h3_towns::sight_radius(record, part));
            TownReveal::Radius(sight.unwrap_or(0))
        })
        .collect()
}

/// The ids of `towns`, in order.
fn ids(towns: &Towns) -> impl Iterator<Item = TownId> {
    (0..towns.len())
        .map_while(|t| u16::try_from(t).ok())
        .map(TownId::new)
}
