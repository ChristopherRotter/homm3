//! The Cover of Darkness's new day on the adventure map (TWN-COV-001; E09 T69b, the town epic's
//! design note §129, decisions 242, 245 (7), 247; ADR-0016 point 5: the fog may lose tiles; survey
//! `E09-hero-buildings.md` §6.2, the original's `new_day` 0x4C8101 to 0x4C810C): every town with a
//! standing Cover hides the tiles around it from every team but its owner's, then every player's
//! heroes and owned objects re-reveal around themselves, and each team is told how many tiles it
//! lost. The town context says which towns hide (`h3_towns::cover_radius`) and how far each town
//! sees again (`h3_towns::sight_radius`); the game composes them.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_content::Ruleset;
use h3_contracts::{PlayerId, TownId};
use h3_heroes::HeroDetails;

use super::TownReveal;
use crate::command::{AdventureEvent, AdventureEventKind, Sink, Viewers};
use crate::fog;
use crate::ruleset::AdventureRuleset;
use crate::state::AdventureState;

impl AdventureState {
    /// The Cover of Darkness's hide and the re-reveal (TWN-COV-001; design note §129): for each
    /// town of `covers` (its `TownId` and its Cover's radius, in town order), the tiles of its
    /// level within the radius of its entrance (its anchor for a town visited from no tile) leave
    /// the explored tiles of every team but its owner's, of every team for a neutral town (the
    /// original's `hide_disk` 0x49D3D0: no owner test, the owner's team's bits kept); then, once
    /// and only after a hide, every player's heroes and owned objects re-reveal around
    /// themselves for its team ([`Self::reveal_all_owned`]: a hero by its radius, a town by its
    /// reveal in `towns` by `TownId`, the other owned objects by the flag radius). Each team that
    /// has explored fewer tiles than before is told how many it lost
    /// ([`AdventureEventKind::TilesHidden`], to its players alone), in team order. With no town in
    /// `covers` nothing changes. A `TownId` the map does not have hides nothing; the game names
    /// the towns of its store, which are the map's.
    // rule: TWN-COV-001, ADV-OWN-002
    pub fn hide_covered<S: Sink>(
        &mut self,
        (core, part): (&Ruleset, &AdventureRuleset),
        heroes: &[Arc<HeroDetails>],
        (covers, towns): (&[(TownId, u8)], &[TownReveal]),
        sink: &mut S,
    ) {
        if covers.is_empty() {
            return;
        }
        let owners: Vec<_> = covers
            .iter()
            .filter_map(|&(town, radius)| {
                let index = self.map().town_object(town)?;
                let anchor = self.object_at(index).anchor;
                let at = self.map().town_entrance(town).unwrap_or(anchor);
                Some((self.owner(index), at, radius))
            })
            .collect();
        let teams: Vec<Option<usize>> = (0..self.players())
            .map(|p| self.map().team(PlayerId::new(p)).map(usize::from))
            .collect();
        let owner_team =
            |owner: Option<PlayerId>| owner.and_then(|o| teams.get(o.index()).copied().flatten());
        let (layers, _) = self.explored_layers();
        let before: Vec<_> = layers.to_vec();
        for &(owner, at, radius) in &owners {
            let keep = owner_team(owner);
            for (team, grid) in layers.iter_mut().enumerate() {
                if keep != Some(team) {
                    fog::hide(grid, at, radius);
                }
            }
        }
        self.reveal_all_owned(core, part, heroes, towns);
        let (layers, _) = self.explored_layers();
        for (team, (was, now)) in before.iter().zip(layers.iter()).enumerate() {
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
