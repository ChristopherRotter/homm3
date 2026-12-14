//! The Hut of the Magi's visit (ADV-INF-002; E12 T24b, E12's increment 3 design note §38): every
//! visit, by either player kind, reveals the tiles within the kind's radius of every Eye of the
//! Magi on the map, both levels, for the visitor's team; one event tells the visitor's owner how
//! many tiles its team had not explored. The Eye's own visit is a message, as the Sign's
//! (ADV-INF-001, `AdventureState::visit`); the Eyes are only the Hut's targets here and the
//! computer's (E12 T26). The Cover of Darkness's hide (ADV-INF-003; E12 T25, §39): its visit's
//! disk hidden from every team but the visitor's, then every player's re-reveal, in one body with
//! the Necropolis building's day (TWN-COV-001, `town/cover.rs`; E12 decision 59).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::PlayerId;
use h3_heroes::HeroDetails;

use super::AdventureState;
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::fog::{self, reveal};
use crate::ruleset::{AdventureRuleset, ObjectKind, ObjectTypeId};
use crate::setup::Pos;
use crate::town::TownReveal;

/// A disk a Cover of Darkness hides ([`AdventureState::hide_around`]): the player whose team keeps
/// it (none for a neutral town's), its centre, its radius.
pub(crate) type Disk = (Option<PlayerId>, Pos, u8);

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

    /// The visit of a Cover of Darkness at `at` with the radius `radius` by `player`'s hero, as the
    /// game applies it from [`crate::AdventureOutcome::cover`] (ADV-INF-003; E12 T25, E12's
    /// increment 3 design note §39; `visit_hide_area` 0x4A14B0, case 13 at 0x4A8CAC: `hide_disk`
    /// 0x49D3D0 for the current player, then `reveal_owned` 0x4C7C50): the tiles of `at`'s level
    /// within the radius leave the explored tiles of every team but `player`'s, then every
    /// player's heroes and owned objects re-reveal around themselves for its team, a town by its
    /// reveal in `towns` by `TownId`; each team that lost tiles is told how many
    /// ([`Self::hide_around`]). Every visit alike: no mark, no owner, no limit of days. The
    /// visitor's team loses nothing and is never told; its re-reveal adds what the day's adds.
    // rule: ADV-INF-003, ADV-OWN-002
    pub fn hide_visited<S: Sink>(
        &mut self,
        (core, part): (&Ruleset, &AdventureRuleset),
        heroes: &[Arc<HeroDetails>],
        (player, at, radius): (PlayerId, Pos, u8),
        towns: &[TownReveal],
        sink: &mut S,
    ) {
        let disk = [(Some(player), at, radius)];
        self.hide_around((core, part), heroes, (&disk, towns), sink);
    }

    /// The Cover of Darkness's hide, the building's day's (TWN-COV-001) and the object's visit's
    /// (ADV-INF-003) alike (E12 decision 59; the original's `hide_disk` 0x49D3D0, then
    /// `reveal_owned` 0x4C7C50): for each disk of `disks` (the player whose team keeps it, none
    /// for a neutral town's; its centre; its radius), in order, the tiles of the centre's level
    /// within the radius (ADV-FOG-002's disk) leave the explored tiles of every team but the
    /// keeper's (no owner test: `hide_disk` keeps only the given player's team's bits); then, once,
    /// every player's heroes and owned objects re-reveal around themselves for its team
    /// ([`Self::reveal_all_owned`]: a hero by its radius, a town by its reveal in `towns` by
    /// `TownId`, the other owned objects by the flag radius). Each team that has explored fewer
    /// tiles than before is told how many it lost ([`AdventureEventKind::TilesHidden`], to its
    /// players alone), in team order.
    // rule: TWN-COV-001, ADV-INF-003, ADV-OWN-002
    pub(crate) fn hide_around<S: Sink>(
        &mut self,
        (core, part): (&Ruleset, &AdventureRuleset),
        heroes: &[Arc<HeroDetails>],
        (disks, towns): (&[Disk], &[TownReveal]),
        sink: &mut S,
    ) {
        let teams: Vec<Option<usize>> = (0..self.players())
            .map(|p| self.map.team(PlayerId::new(p)).map(usize::from))
            .collect();
        let team_of =
            |owner: Option<PlayerId>| owner.and_then(|o| teams.get(o.index()).copied().flatten());
        let before = self.explored.clone();
        for &(keeper, at, radius) in disks {
            let keep = team_of(keeper);
            for (team, grid) in self.explored.iter_mut().enumerate() {
                if keep != Some(team) {
                    fog::hide(grid, at, radius);
                }
            }
        }
        self.reveal_all_owned(core, part, heroes, towns);
        for (team, (was, now)) in before.iter().zip(self.explored.iter()).enumerate() {
            let count = was.lost_in(now);
            if count == 0 {
                continue;
            }
            let seen_by = (teams.iter().zip(0..=u8::MAX))
                .filter(|&(&t, _)| t == Some(team))
                .fold(Viewers::NONE, |seen, (_, p)| seen.with(PlayerId::new(p)));
            sink.emit(AdventureEvent {
                kind: AdventureEventKind::TilesHidden { count },
                seen_by,
            });
        }
    }
}
