//! The towns' part of the day's income as the game composes it (TWN-INC-001, TWN-INC-002; E09
//! T8c1, the town epic's design note §16, ADR-0017's amendment): each town a player owns pays it
//! `h3_towns::daily_income` beside its mines and heroes, in the day's advance (E08 T85b's,
//! GAM-RES-004).

use h3_contracts::{PlayerId, TownId};
use h3_towns::TownRuleset;

use crate::GameState;

/// Adds the day's income of every town `player` owns (the adventure's owners, by `TownId`) to
/// `income`, its amounts by resource in the core's order, saturating: each town's
/// [`h3_towns::daily_income`] (its hall's gold, a Grail building's, its silo's resources), and on a
/// week's first day (`week_start`) its Treasury's gold (TWN-TRS-001; E09 T68a, design §125:
/// [`h3_towns::treasury_gold`] of `player`'s gold now, before the day's income, each Treasury of
/// the same gold, in the part's gold; `TWN-QUIRK-27`). A neutral town pays nobody, an ally's
/// Treasury nobody but its owner; a town captured today pays its new owner from the next day's
/// start, as a mine flagged today; several Capitols each pay theirs (the limit comes with a
/// capture, TWN-CAP-002). A town the store lacks pays nothing (the store holds every town of the
/// map).
// rule: TWN-INC-001, TWN-INC-002, TWN-TRS-001
// stub: TWN-STUB-24
pub(crate) fn add_income(
    state: &GameState,
    part: &TownRuleset,
    (player, week_start): (PlayerId, bool),
    income: &mut [u32],
) {
    let adventure = state.adventure();
    let owned = adventure
        .map()
        .towns()
        .iter()
        .zip((0..=u16::MAX).map(TownId::new))
        .filter(|&(&index, _)| adventure.owner(index) == Some(player))
        .filter_map(|(_, town)| state.towns().get(town));
    // The gold before the day's income (survey `E09-hero-buildings.md` §4.1: as day 7 left it).
    let gold = part.params().filter(|_| week_start).map(|p| {
        let held = state.treasury(player).unwrap_or_default();
        (
            p.gold.index(),
            held.get(p.gold.index()).copied().unwrap_or(0),
        )
    });
    for town in owned {
        let daily = h3_towns::daily_income(town, part);
        for (resource, entry) in income.iter_mut().enumerate() {
            let amount = daily
                .iter()
                .find(|(r, _)| r.index() == resource)
                .map_or(0, |&(_, amount)| amount);
            *entry = entry.saturating_add(amount);
        }
        if let Some((at, held)) = gold {
            let entry = &mut income[at];
            *entry = entry.saturating_add(h3_towns::treasury_gold(town, part, held));
        }
    }
}
