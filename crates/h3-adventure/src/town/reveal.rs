//! A town's reveal for a player, told as an object's (TWN-CAP-001, TWN-SGT-001): what the
//! capture's reveal shows its new owner ([`AdventureState::capture_town`]) and, since E09 T69a,
//! what a building with a `reveal` role shows the town's owner at its build
//! ([`AdventureState::reveal_town`]). The start's reveal is `reveal_owned`'s, untold.

use h3_contracts::{PlayerId, TownId};

use super::TownReveal;
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::ruleset::ObjectTypeId;
use crate::setup::Pos;
use crate::state::AdventureState;

impl AdventureState {
    /// The reveal of a town's build (TWN-SGT-001; E09 T69a, the town epic's design note §128;
    /// survey `E09-hero-buildings.md` §6.1, the original's `town_build_effects` 0x5BF0E3 to
    /// 0x5BF10C: the Tower's Lookout Tower reveals 20 at its build): what `reveal` shows around
    /// `town`'s entrance (its anchor for a town visited from no tile of the map) explored for
    /// `player`'s team, told to `player` alone with the number its team had not explored
    /// ([`AdventureEventKind::TilesRevealed`]), as the capture's reveal. The game composes it: a
    /// build's building's own reveal, for the town's owner. Infallible: a `TownId` the map does
    /// not have changes nothing.
    // rule: TWN-SGT-001
    pub fn reveal_town<S: Sink>(
        &mut self,
        town: TownId,
        player: PlayerId,
        reveal: TownReveal,
        sink: &mut S,
    ) {
        let map = self.map();
        let Some((index, object_type)) = map.town_object(town).and_then(|index| {
            map.objects()[index]
                .object_type
                .map(|object_type| (index, object_type))
        }) else {
            return;
        };
        let object = self.object_at(index);
        let entrance = object.entrance(self.map()).unwrap_or(object.anchor);
        self.reveal_around(player, object_type, entrance, reveal, sink);
    }

    /// What `reveal` shows around `at` explored for `player`'s team, told to `player` alone with
    /// the number it had not explored, as an object of type `object_type`'s
    /// ([`AdventureEventKind::TilesRevealed`]): a capture's and a build's (TWN-CAP-001,
    /// TWN-SGT-001).
    pub(super) fn reveal_around<S: Sink>(
        &mut self,
        player: PlayerId,
        object_type: ObjectTypeId,
        at: Pos,
        reveal: TownReveal,
        sink: &mut S,
    ) {
        let (grid, map) = self.explored_mut(player);
        let before = grid.count();
        reveal.reveal(grid, map, at);
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::TilesRevealed {
                object_type,
                count: grid.count() - before,
            },
            seen_by: Viewers::NONE.with(player),
        });
    }
}
