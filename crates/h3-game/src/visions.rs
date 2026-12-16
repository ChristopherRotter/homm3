//! Visions' reach in the game (ADV-INF-005; E12 T29a, increment 3's design note §43, E12
//! decisions 20 and 70): the reaches of a viewer's heroes ([`seers`]) and the best level among
//! those that hold a tile ([`best`]), the popups' rule. The town and garrison popups read them
//! since E12 T29b (TWN-VEW-003, ADV-GAR-006: [`top`], [`best`] at Expert; design note §47), the
//! hero popups from E12 T31 (ADV-INF-006). The reach itself is the adventure's
//! ([`VisionsReach`]).
//!
//! Public since T29a (*agent's call*): a client's or the computer's reading of the popups' rule.

use alloc::vec::Vec;

use h3_adventure::{Pos, VisionsReach};
use h3_contracts::PlayerId;

use crate::{GameRuleset, GameState};

/// The reaches of `viewer`'s heroes on the map that see by Visions (ADV-INF-005), in the heroes'
/// order ([`VisionsReach::of`]: a level from the day's cast or a Visions creature, the hero's
/// Power from the game's store). Only the viewer's own heroes, as the original's popups ask
/// (`town_popup` 0x4167A0, `garrison_popup` 0x416F80): an ally's hero sees nothing for it.
// rule: ADV-INF-005
pub fn seers(state: &GameState, rules: &GameRuleset, viewer: PlayerId) -> Vec<VisionsReach> {
    let adventure = state.adventure();
    let rules = (rules.core(), rules.adventure());
    adventure
        .heroes()
        .iter()
        .filter(|hero| hero.owner == viewer)
        .filter_map(|hero| VisionsReach::of(rules, adventure, state.heroes(), hero))
        .collect()
}

/// The best Visions level among `seers` whose reach holds `at` ([`VisionsReach::holds`]), none
/// when none does (ADV-INF-005; the hero, town and garrison popups' rule, increment 3's design
/// note §43).
// rule: ADV-INF-005
pub fn best(seers: &[VisionsReach], at: Pos) -> Option<u8> {
    seers
        .iter()
        .filter(|reach| reach.holds(at))
        .map(|reach| reach.level)
        .max()
}

/// The level of [`best`] that shows a town or a map garrison at the popup's top level: Expert.
const TOP: u8 = 3;

/// Whether `seers` show the town or map garrison whose entrance is `at` at the popup's top level
/// (TWN-VEW-003, ADV-GAR-006; E12 T29b, increment 3's design note §47; `town_popup` 0x4167A0 at
/// 0x416E63, `garrison_popup` 0x416F80, both from the entrance): the best level among those that
/// hold it ([`best`]) is Expert, an Expert cast's or a Visions creature's (AB's Rogue); a Basic or
/// Advanced cast reaches no town or garrison.
// rule: TWN-VEW-003, ADV-GAR-006
pub(crate) fn top(seers: &[VisionsReach], at: Pos) -> bool {
    best(seers, at) == Some(TOP)
}
