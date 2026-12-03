//! The towns' part of the day's income as the game composes it (TWN-INC-001, TWN-INC-002; E09
//! T8c1, the town epic's design note §16, ADR-0017's amendment): each town a player owns pays it
//! `h3_towns::daily_income` beside its mines and heroes, in the day's advance (E08 T85b's,
//! GAM-RES-004). Since E09 T68a a Treasury's gold and since T68b a Mystic Pond's week on a week's
//! first day (TWN-TRS-001, TWN-PND-001), the Ponds drawn that day before the income
//! ([`draw_ponds`]).

use h3_contracts::{PlayerId, TownId};
use h3_towns::TownRuleset;

use super::portal::Draws;
use crate::{GameRuleset, GameState};

/// Adds the day's income of every town `player` owns (the adventure's owners, by `TownId`) to
/// `income`, its amounts by resource in the core's order, saturating: each town's
/// [`h3_towns::daily_income`] (its hall's gold, a Grail building's, its silo's resources), and on a
/// week's first day (`week_start`) its Treasury's gold (TWN-TRS-001; E09 T68a, design §125:
/// [`h3_towns::treasury_gold`] of `player`'s gold now, before the day's income, each Treasury of
/// the same gold, in the part's gold; `TWN-QUIRK-27`) and its Mystic Pond's week (TWN-PND-001; E09
/// T68b, design §126: [`h3_towns::Town::pond`], drawn that morning by [`draw_ponds`]; the
/// original's `player_daily_income` 0x4B8CA3 inside the Treasury's gate). A neutral town pays
/// nobody (its Pond's week drawn and kept, paid to no one), an ally's Treasury or Pond nobody but
/// its owner; a town captured today pays its new owner from the next day's
/// start, as a mine flagged today; several Capitols each pay theirs (the limit comes with a
/// capture, TWN-CAP-002). A town the store lacks pays nothing (the store holds every town of the
/// map).
// rule: TWN-INC-001, TWN-INC-002, TWN-TRS-001, TWN-PND-001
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
        let pond = town.pond().filter(|_| week_start);
        if let Some((entry, amount)) =
            pond.and_then(|p| income.get_mut(p.resource.index()).map(|e| (e, p.amount)))
        {
            *entry = entry.saturating_add(u32::from(amount));
        }
        if let Some((at, held)) = gold {
            let entry = &mut income[at];
            *entry = entry.saturating_add(h3_towns::treasury_gold(town, part, held));
        }
    }
}

/// The Mystic Ponds' week (TWN-PND-001; E09 T68b, design §126; survey `E09-hero-buildings.md`
/// §4.2): on a week's first day, after the towns' Vortex flags (`h3_towns::Towns::start_week`) and
/// before the day's income that pays them ([`add_income`]), every town's Pond drawn from the towns'
/// stream in `TownId` order, neutral ones too ([`h3_towns::Towns::draw_ponds`]); told with the
/// week's views (`super::start_day`, TWN-VEW-004: the owner's buildings view shows the week).
// rule: TWN-PND-001
pub(crate) fn draw_ponds(state: &mut GameState, rules: &GameRuleset) {
    let (_, towns, stream) = state.town_draws(Draws::Towns);
    towns.draw_ponds(rules.towns(), stream);
}
