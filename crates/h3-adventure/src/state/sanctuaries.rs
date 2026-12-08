//! The Sanctuary's passage (ADV-OBJ-011; E12 T8a, E12's increment 1 design note §3, §4; E12
//! decision 43): a hero standing on a Sanctuary's entrance is met by no hero of another owner,
//! whose every step there is refused. Its visit, a message read, is the Sign's
//! (`AdventureState::visit`, ADV-OBJ-010).

use h3_contracts::PlayerId;

use super::{AdventureState, HeroOnMap};
use crate::ruleset::{AdventureRuleset, ObjectKind};
use crate::setup::Pos;

impl AdventureState {
    /// Whether `pos` is the entrance of a Sanctuary still on the map: the tile's object, the one a
    /// step onto it meets (as [`Self::visit_at`] reads it), of the kind [`ObjectKind::Sanctuary`].
    pub(crate) fn sanctuary_at(&self, part: &AdventureRuleset, pos: Pos) -> bool {
        self.tile_object(part, pos)
            .is_some_and(|(_, _, ty)| matches!(ty.kind, ObjectKind::Sanctuary))
    }

    /// Whether `other`, a hero on the map, is in refuge from the heroes of `owner` (ADV-OBJ-011;
    /// E12 decision 22, the design note §3): it is of another owner (an ally's too: the owner
    /// test, as `pathfinder_expand` 0x4B2842 compares the hero records' owners; batch MOB-1's row
    /// 6 kept it the owner's) and stands on a Sanctuary's entrance ([`Self::sanctuary_at`]). A
    /// step of `owner`'s hero toward it neither meets nor fights it: since E12 decision 43 (batch
    /// MOB-1's row 7: the original offers a flyer no path over it) every step there is refused as
    /// onto a blocked tile, neither a pass nor a stop: a walker's (`check_step`), a flight's and a
    /// water walk's (`passage`); the reachable tiles leave it out (`Reach`), and the computer's
    /// search goes past it in no mode (a recorded deviation from its reading). Asked only
    /// where a step meets another hero, which is rare, so no hot loop pays for it; out of line, and
    /// on a map without a Sanctuary ([`super::StaticMap::any_sanctuary`]) answered at once.
    // rule: ADV-OBJ-011
    #[inline(never)]
    pub(crate) fn refuge(
        &self,
        part: &AdventureRuleset,
        owner: PlayerId,
        other: &HeroOnMap,
    ) -> bool {
        self.map.any_sanctuary() && other.owner != owner && self.sanctuary_at(part, other.pos)
    }
}
