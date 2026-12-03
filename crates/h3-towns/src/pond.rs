//! The Mystic Pond's week (TWN-PND-001; E09 T68b, the town epic's design note §126; survey
//! `E09-hero-buildings.md` §4.2, the original's `new_day` 0x4C8111 to 0x4C81D6 and
//! `player_daily_income` 0x4B8CA3 to 0x4B8CD4): on a week's first day every town with a building
//! of role `pond` **ever built** (neutral included) draws a resource of the part's list and an
//! amount, kept in its record for the week ([`crate::Town::pond`]); the game pays the owner's in
//! the same day's income. The draw happens on a week's first day only: a Pond built at the start or
//! during a week first pays on the next week's first day.

use h3_content::ResourceId;
use h3_kernel::Rng;

use crate::record::Town;
use crate::ruleset::TownRuleset;

/// What a Mystic Pond drew for the week (TWN-PND-001): the original's +0x38 (the resource, -1 for
/// none) and +0x34 (the amount, 0 for none) as one value, none before its first draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PondDraw {
    /// The resource, one of the part's `pond_resources`.
    pub resource: ResourceId,
    /// How much of it, within the part's `pond_amount` bounds.
    pub amount: u8,
}

/// Whether `town` has ever built a building of role `pond` (TWN-PND-001: the original tests the
/// every-built set, so the Fountain of Fortune superseding the Pond keeps it drawing); one test of
/// the part's derived set (the week's draw asks it of every town: `bench-check`'s day starts).
pub fn has_pond(town: &Town, part: &TownRuleset) -> bool {
    town.built().intersects(part.ponds(town.faction()))
}

/// `town`'s Pond's week (TWN-PND-001; design §126): for a town with a Pond ever built
/// ([`has_pond`]) the resource drawn uniformly over the part's `pond_resources` (the original's
/// `random_between(0, 3)` over table 0x63E668), then the amount uniformly within its `pond_amount`
/// bounds (`random_between(1, 4)`), two draws of `rng` in that order; none, and no draw, for any
/// other town or a part without the parameters.
// rule: TWN-PND-001
pub fn draw_pond(town: &Town, part: &TownRuleset, rng: &mut Rng) -> Option<PondDraw> {
    let params = part.params().filter(|_| has_pond(town, part))?;
    let resources = &params.pond_resources;
    // The part's compile keeps at least one resource (TWN-HBL-001).
    let last = u32::try_from(resources.len())
        .unwrap_or(u32::MAX)
        .saturating_sub(1);
    let pick = usize::try_from(rng.range_inclusive(0, last)).unwrap_or(usize::MAX);
    let [least, most] = params.pond_amount.map(u32::from);
    let amount = u8::try_from(rng.range_inclusive(least, most)).unwrap_or(u8::MAX);
    resources
        .get(pick)
        .map(|&resource| PondDraw { resource, amount })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::*;

    /// The fixture's part with its Mystic Pond of role `pond` (the fixture's has only luck) and
    /// its parameters changed by `change`.
    fn with_pond(change: impl FnOnce(&mut crate::TownParams)) -> TownRuleset {
        part_changed(change, |keep| keep.buildings[MYSTIC_POND].roles.pond = true)
    }

    #[test]
    fn a_pond_ever_built_draws_a_resource_then_an_amount() {
        // covers: TWN-PND-001
        let part = with_pond(|_| {});
        let mut rng = Rng::from_seed(7);
        let mut seen = [[false; 5]; 2];
        for _ in 0..200 {
            let drawn = draw_pond(&town(&[MYSTIC_POND]), &part, &mut rng);
            let PondDraw { resource, amount } = drawn.unwrap();
            assert!(resource == WOOD || resource == ORE, "{resource:?}");
            assert!((1..=4).contains(&amount), "{amount}");
            seen[usize::from(resource == ORE)][usize::from(amount)] = true;
        }
        // Every resource and amount comes up.
        assert_eq!(seen, [[false, true, true, true, true]; 2]);
        // The resource first, then the amount, each one draw of the stream.
        let (mut a, mut b) = (Rng::from_seed(3), Rng::from_seed(3));
        let first = draw_pond(&town(&[MYSTIC_POND]), &part, &mut a);
        let resource = [WOOD, ORE][usize::try_from(b.range_inclusive(0, 1)).unwrap_or(0)];
        let amount = u8::try_from(b.range_inclusive(1, 4)).unwrap_or(0);
        assert_eq!(first, Some(PondDraw { resource, amount }));
        assert_eq!(a, b);
        // Superseded by the Fountain, it goes on drawing (the every-built set).
        let superseded = town(&[MYSTIC_POND, FOUNTAIN]);
        assert!(has_pond(&superseded, &part));
        assert!(draw_pond(&superseded, &part, &mut rng).is_some());
    }

    #[test]
    fn no_pond_no_record_or_no_params_draws_nothing() {
        // covers: TWN-PND-001
        let mut rng = Rng::from_seed(5);
        let before = rng.clone();
        // The fixture's Pond without the role.
        assert_eq!(draw_pond(&town(&[MYSTIC_POND]), &part(), &mut rng), None);
        // A town without a Pond, a faction without a record.
        let part = with_pond(|_| {});
        assert!(!has_pond(&town(&[VILLAGE_HALL]), &part));
        assert_eq!(draw_pond(&town(&[VILLAGE_HALL]), &part, &mut rng), None);
        assert_eq!(draw_pond(&town_of(WILD, &[0]), &part, &mut rng), None);
        // A part without the parameters.
        assert_eq!(
            draw_pond(&town(&[MYSTIC_POND]), &empty_part(), &mut rng),
            None
        );
        assert_eq!(rng, before, "nothing drawn");
    }

    #[test]
    fn one_resource_and_equal_bounds_draw_alike() {
        // covers: TWN-PND-001
        let part = with_pond(|params| {
            params.pond_resources.truncate(1);
            params.pond_amount = [3, 3];
        });
        let mut rng = Rng::from_seed(11);
        let drawn = draw_pond(&town(&[MYSTIC_POND]), &part, &mut rng);
        let pond = PondDraw {
            resource: WOOD,
            amount: 3,
        };
        assert_eq!(drawn, Some(pond));
    }
}
