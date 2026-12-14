//! The Hut of the Magi's visit (ADV-INF-002; E12 T24b, E12's increment 3 design note §38): every
//! visit, by either player kind, reveals the tiles within the kind's radius of every Eye of the
//! Magi on the map, both levels, for the visitor's team; one event tells the visitor's owner how
//! many tiles its team had not explored. The Eye's own visit is a message, as the Sign's
//! (ADV-INF-001, `AdventureState::visit`); the Eyes are only the Hut's targets here and the
//! computer's (E12 T26).

use alloc::vec::Vec;

use h3_contracts::PlayerId;

use super::AdventureState;
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::fog::reveal;
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};
use crate::setup::Pos;

impl AdventureState {
    /// The entrances of the Eyes of the Magi still on the map (ADV-INF-002; E12's increment 3
    /// design note §38): the static map's objects of the kind [`ObjectKind::EyeOfTheMagi`], in
    /// object order, each by its entrance ([`super::MapObject::entrance`]; one visited from no
    /// tile of the map has none and is left out). Found by a scan at each call, no list kept: a
    /// rare visit (1 to 11 Eyes on a shipped Hut map), and no rule places or removes an Eye (the
    /// objects added in play are monsters).
    pub fn magi_eyes<'a>(&'a self, part: &'a AdventureRuleset) -> impl Iterator<Item = Pos> + 'a {
        let map = &self.map;
        (map.objects().iter().enumerate())
            .filter(move |&(index, object)| {
                !self.is_removed(index)
                    && (object.object_type)
                        .and_then(|id| part.object_type(id))
                        .is_some_and(|ty| matches!(ty.kind, ObjectKind::EyeOfTheMagi))
            })
            .filter_map(move |(_, object)| object.entrance(map))
    }

    /// The visit of a Hut of the Magi of type `hut` and radius `radius` by `player`'s hero
    /// (ADV-INF-002; `visit_object` 0x4A84F0's case 29, 0x4A923A to 0x4A940B): for each Eye of the
    /// Magi ([`Self::magi_eyes`]) the tiles within the radius of its entrance on its level
    /// (`reveal_disk` 0x4A933B, ADV-FOG-002's disk) explored for the visitor's team, then one
    /// [`AdventureEventKind::TilesRevealed`] of the Hut's type to the visitor's owner alone, the
    /// number of tiles its team had not explored: 0 with no Eye or nothing new, and the event
    /// still comes (the message's carrier, as an observatory's later visit; E12 decision 60: one
    /// event per visit, the client tours the Eyes of its view). An ally learns the tiles through
    /// the server's reveal, as an observatory's. Every visit repeats it: no mark, no tile word.
    // rule: ADV-INF-002
    pub(super) fn visit_hut_of_the_magi<S: Sink>(
        &mut self,
        part: &AdventureRuleset,
        player: PlayerId,
        (hut, radius): (ObjectTypeId, u8),
        sink: &mut S,
    ) {
        let eyes: Vec<Pos> = self.magi_eyes(part).collect();
        let grid = &mut self.explored[self.map.layer(player)];
        let before = grid.count();
        for eye in eyes {
            reveal(grid, eye, radius);
        }
        sink.emit(AdventureEvent {
            kind: AdventureEventKind::TilesRevealed {
                object_type: hut,
                count: grid.count() - before,
            },
            seen_by: Viewers::NONE.with(player),
        });
    }
}
