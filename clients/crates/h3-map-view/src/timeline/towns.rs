//! The town list in a running view (E24 M8 T10, `docs/epics/E24-design-m8.md` §8.57,
//! *provisional*).
//!
//! - **A town the viewer takes** is in its list and chosen by its slot at once
//!   (`town_change_owner` 0x4C61E0 appends it to its new owner's list, +0x3E and +0x40; then
//!   `town_visit`'s `minimap_redraw`, `hero_list_update` and `town_list_update`: 0x4AB39E to
//!   0x4AB3BA after a battle, 0x4AB1F5 to 0x4AB211 before an undefended one's town screen): its
//!   row and its choice as the record told them ([`super::Start::took`]).
//! - **An ally's town** clicked is selected on any turn, as one of the viewer's is
//!   (`tile_click_path` 0x40AAED to 0x40AB53 on the map with no hero selected on its level,
//!   `hero_move_loop`'s mode 5 on its body with one: `town_select` 0x417830 with the town's
//!   number): the view on it, the town list at its first town with no slot marked (0x4178C2 finds
//!   it at none of the list's places: 0), on the viewer's own turn its status window. What it shows
//!   is asked of the host at the click ([`Loop::ally_asked`]), the view's then. Clicked again its
//!   town screen, as the selected town's (`hero_move_loop`'s mode 3).
//! - **A town screen's facts** come by the towns' entrances: the engine's view lists the viewer's
//!   towns by their tiles (`crate::engine::viewer_towns`), the running list a taken one last.

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;

use super::{Loop, TownAfter, TownListed, Unplayable};
use crate::live::{ChosenTown, KingdomTown, Selected};

/// The Village Hall's, Town Hall's, City Hall's and Capitol's bits of a town's buildings.
const HALLS: [u32; 4] = [10, 11, 12, 13];

/// What the viewer's visits took, each by its find's walk ([`super::Found::walk`]): the towns
/// (E24 M8 T10) and since E24 L1 (design §9.16, §9.17) the heroes freed from a Prison and the heroes'
/// own jumps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Took {
    /// The towns.
    pub towns: Vec<(usize, TownListed)>,
    /// What each Prison's visit changed: the hero come and the kingdom's heroes after it.
    pub freed: Vec<(usize, Arc<TownAfter>)>,
    /// Where each teleporter's visit put its hero (design §9.17).
    pub leaps: Vec<(usize, Pos)>,
}

impl Loop {
    /// What the Prison's visit of find `find` changed (E24 L1), by the find's walk.
    pub(super) fn freed(&self, find: usize) -> Option<Arc<TownAfter>> {
        let walk = self.finds.get(find).and_then(|f| f.walk)?;
        let freed = self.took.freed.iter().find(|(w, _)| *w == walk);
        freed.map(|(_, after)| Arc::clone(after))
    }

    /// The hero a Prison's visit freed, `after` it, on the map at `t` as the Prison leaves it (E24
    /// L1, design §9.16; `visit_prison` 0x4A3EB0: after `remove_map_object` its place the entrance,
    /// facing 2, last in the player's list, `hero_show` 0x4D75D0, then the view drawn again into the
    /// dissolve): drawn in it, the kingdom's list memory's until the dissolve's end draws it.
    pub(super) fn let_out(&mut self, t: u32, after: &TownAfter) {
        for seen in &after.came {
            self.see(seen);
        }
        self.relist(after, &[]);
        self.draw(t);
    }

    /// The town find `find`'s visit took ([`super::Start::took`]), by the find's walk.
    fn town_took(&self, find: usize) -> Option<TownListed> {
        let walk = self.finds.get(find).and_then(|f| f.walk)?;
        let took = self.took.towns.iter().find(|(w, _)| *w == walk);
        took.map(|(_, town)| town.clone())
    }

    /// Find `find`'s town taken at `t` in a battle (E24 M5 T6c, design §5.34; [`Loop::won`]): its
    /// flag in `colour`, `town` at the end of the kingdom's list with what its choice shows, both
    /// lists and the minimap drawn, the view with it; then the visit's end.
    pub(super) fn captured(&mut self, t: u32, find: usize, town: KingdomTown, colour: u8) {
        let object = self.finds.get(find).and_then(|f| f.blocks);
        self.raise(object.map(|o| (o, colour)));
        let chosen = self.town_took(find).map(|took| took.chosen);
        self.list_town(town, chosen);
        self.draw(t);
        self.visited(t, find);
    }

    /// The undefended town the entry of find `find` took, if it took one: the viewer's before its
    /// town screen opens over the map (`town_visit` 0x4AB1B3 to 0x4AB211), nothing of the view
    /// drawn.
    pub(super) fn walked_in(&mut self, find: usize) {
        let entered = self.finds.get(find).and_then(|f| f.town);
        let Some((object, took)) = entered.zip(self.town_took(find)) else {
            return;
        };
        self.raise(Some((object, self.player)));
        self.list_town(took.row, Some(took.chosen));
    }

    /// The ally's town asked of the host (E24 M8 T10, [`crate::reach::Hosted::allies`]): its
    /// click's millisecond and its entrance; none since [`Loop::add_ally`].
    #[must_use]
    pub const fn ally_asked(&self) -> Option<(u32, Pos)> {
        self.ally_asked
    }

    /// Whether an ally's town is the selected one, whose town screen the host opens apart.
    #[must_use]
    pub const fn ally_selected(&self) -> bool {
        matches!(self.kingdom.selected, Selected::Ally(..))
    }

    /// The ally's town `asked` as the host's view has it; none where it shows none there.
    pub fn add_ally(&mut self, asked: (u32, Pos), town: Option<TownListed>) {
        let host = self.host.get_or_insert_with(Arc::default);
        Arc::make_mut(host).allies.push((asked, town));
        self.ally_asked = None;
    }

    /// The ally's town whose entrance is `door` clicked at `t`: selected as the host told it, asked
    /// of it first; refused in a recording, whose facts hold none.
    pub(super) fn choose_ally(&mut self, t: u32, door: Pos) -> Result<(), Unplayable> {
        let Some(host) = &self.host else {
            let door = [door.x, door.y, door.z].map(i32::from);
            return self.refused(Unplayable::NoPath(door));
        };
        let told = host.allies.iter().find(|(asked, _)| *asked == (t, door));
        let Some((_, told)) = told.cloned() else {
            self.ally_asked.get_or_insert((t, door));
            return Ok(());
        };
        if let Some(TownListed { row, chosen }) = told {
            let selected = Selected::Ally(row, chosen.at);
            if self.drawn.waiting {
                self.wait_choose(t, selected, (1, 0), Some(chosen.at));
            } else {
                self.keep_path();
                self.choose_town_as(t, (selected, 0), chosen);
            }
        }
        Ok(())
    }

    /// `town` at the end of the kingdom's list with what its choice shows, both lists and the
    /// minimap drawn.
    fn list_town(&mut self, town: KingdomTown, chosen: Option<ChosenTown>) {
        self.kingdom.towns.push(town);
        self.chosen.towns.push(chosen);
        self.count_halls();
        self.draw_lists();
        self.draw_minimap();
    }

    /// The kingdom's towns as a screen's moves left them (`towns`: [`crate::reach::TownAfter`]),
    /// each at its place in the running list by its entrance; one the list does not hold yet at its
    /// end.
    pub(super) fn towns_after(&mut self, towns: &[TownListed]) {
        for TownListed { row, chosen } in towns {
            let mut held = self.chosen.towns.iter();
            let place = held.position(|c| c.as_ref().is_some_and(|c| c.at == chosen.at));
            let place = place.unwrap_or_else(|| {
                self.kingdom.towns.push(*row);
                self.chosen.towns.push(None);
                self.chosen.towns.len() - 1
            });
            (self.kingdom.towns.get_mut(place).into_iter()).for_each(|held| *held = *row);
            self.chosen.towns[place] = Some(chosen.clone());
        }
        self.count_halls();
    }

    /// The kingdom's window's towns by their halls (`status_kingdom_create` 0x452B80 counts them
    /// as it is built) as the list's choices have them now; as it was while one is not known.
    fn count_halls(&mut self) {
        let towns: Option<Vec<_>> = self.chosen.towns.iter().map(Option::as_ref).collect();
        if let (Some(realm), Some(towns)) = (&mut self.realm, towns) {
            realm.halls = [0; 4];
            for town in towns {
                let hall = HALLS
                    .iter()
                    .rposition(|b| town.status.buildings >> b & 1 == 1);
                realm.halls[hall.unwrap_or(0)] += 1;
            }
        }
    }
}
