//! The heroes' destinations and the paths made to them (E24 M8, MCL-Q88 (a), MCL-Q37 (a)'s days,
//! MCL-Q92 (a); `docs/epics/E24-design-m8.md` §8.62). In the original a hero's record keeps its
//! destination (+0x35, +0x39, +0x3D; −1 none), and whatever shows a path makes it again from there
//! (`make_hero_path` 0x418DD0: the mouse's search from the hero's tile with its points left, each
//! step red once the points are below 0): a click on a tile (0x40AA17), a walk's end short of it
//! (0x4080C9), a hero left with no points (0x4081A6, 0x409153), and every choice of a hero
//! (`hero_select` 0x417FE2: the lists, the map, Next Hero, Space, a new day). So a path past today's
//! reach is walked as far as the day's points go and stands there the next day.
//!
//! | The destination | |
//! |---|---|
//! | set | a click on a tile the search reaches (0x40A9E7, 0x407BF0), a key's step its neighbour (0x409029) |
//! | gone | the hero on it (0x408040); a visit from beside (`visit_from_neighbour` 0x48031D) and a guard's attack (`guard_attack` 0x481A1D), whatever was left of the way; a walk stopped by a message with Show Route off; a jump (`path_cancel` 0x419300 from `hero_relocate`); the hero off the map (`hero_leave_game` 0x4DA2BC); no path there any more (0x418EB7) |
//! | kept | a turn's end, an event on the way, another hero's choice, a town's screen and garrison, a save (`hero_read` 0x4D7C76) |
//!
//! With the host's ways ([`Hosted::routes`]) the paths are the engine's: today's tiles by its
//! reach, the rest and the cursor's days by its ways from where the hero stands, asked once for each
//! stand as soon as the map waits (§8.70, the user, 2026-12-29: the cursor never shows that a server
//! is asked). Before the answer is there the arrows known last show, and the cursor its tile's kind
//! with the days known last; the map never waits for it.

use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_map::model::Pos;

use super::{Direction, Loop, Reached, in_order};
use crate::hover::{self, Hover};
use crate::live::Arrow;
use crate::reach::{Hosted, Reach, Stand, Ways, WaysAsked};

/// The heroes' destinations and what of their paths the host is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Goals {
    /// Each hero's destination, by its record's index (its type).
    of: Vec<(u8, Pos)>,
    /// The ways the host gave ([`crate::replay::Replay::add_ways`]).
    ways: Arc<Ways>,
    /// Those asked of it ([`Loop::ways_asked`]).
    asked: Option<WaysAsked>,
    /// The days of the cursor over the last tile a path leads to: shown until the right ones are
    /// known.
    days: u32,
    /// The tiles whose ways were looked at since the last call of [`Loop::take_looks`], each from
    /// its stand.
    looks: Vec<(Stand, (u8, u8))>,
    /// The selected hero's path is to be made again once the map waits: its way not known yet, or
    /// the game still in the walk's visit.
    due: bool,
    /// The tile of a click whose way is not known yet: its path shows once it is.
    clicked: Option<Pos>,
    /// What the last walk's visit changed ([`super::Move::points`], with them whether the hero can
    /// still move, and [`super::Move::revealed`] past its steps), to show once its box closed.
    owed: Option<(Option<Left>, Vec<Pos>)>,
}

impl Goals {
    /// The destinations and the ways a view starts with, its `host`'s.
    pub(super) fn new(host: &Hosted) -> Self {
        Self {
            of: host.goals.clone(),
            ways: Arc::new(host.ways.clone()),
            due: host.routes && !host.goals.is_empty(),
            ..Self::default()
        }
    }
}

/// The points a visit leaves its hero and, as the engine tells it, whether it can still move.
type Left = (i32, Option<bool>);

/// No map's column, row or level.
const OFF: u8 = u8::MAX;

/// Where a path to a tile leads.
pub(super) enum Led {
    /// No host: the recording's own paths.
    Unhosted,
    /// Asked of the host.
    Asked,
    /// None: the hero's search does not reach it.
    Nowhere,
    /// The path.
    Path(Vec<(Direction, Arrow)>),
}

impl Loop {
    /// The destinations of the viewer's heroes, each by its record's index: the host keeps them
    /// from view to view and with a save ([`crate::reach::Hosted::goals`]).
    #[must_use]
    pub fn goals(&self) -> &[(u8, Pos)] {
        &self.goals.of
    }

    /// The ways asked of the host: the selected hero's from where it stands; another stand's replace
    /// them before they are answered.
    #[must_use]
    pub const fn ways_asked(&self) -> Option<WaysAsked> {
        self.goals.asked
    }

    /// The ways the host gave so far.
    pub(crate) fn ways(&self) -> &Arc<Ways> {
        &self.goals.ways
    }

    /// The host's ways with another stand's: known from their millisecond on.
    pub(crate) fn set_ways(&mut self, ways: &Arc<Ways>) {
        self.goals.ways = Arc::clone(ways);
    }

    /// Whether the host answers ways.
    pub(super) fn routed(&self) -> bool {
        self.host.as_ref().is_some_and(|h| h.routes)
    }

    /// The selected hero's stand, with a host.
    pub(super) fn stand_now(&self) -> Option<Stand> {
        let host = self.host.as_ref();
        host.zip(self.index).map(|(h, i)| self.stand_of(i, h))
    }

    /// The selected hero's destination.
    fn goal(&self) -> Option<Pos> {
        let selected = |g: &&(u8, Pos)| Some(g.0) == self.selected_id;
        self.goals.of.iter().find(selected).map(|g| g.1)
    }

    /// The selected hero's destination `to`, none.
    pub(super) fn aim(&mut self, to: Option<Pos>) {
        (self.goals.due, self.goals.clicked) = (false, None);
        if let Some(id) = self.selected_id {
            self.goals.of.retain(|(h, _)| *h != id);
            self.goals.of.extend(to.map(|to| (id, to)));
        }
    }

    /// The path of the selected hero to `to` as the host gives it, its ways asked at `t` when it did
    /// not yet.
    pub(super) fn led(&mut self, t: u32, to: Pos) -> Led {
        let reached = self.hosted_reach(t);
        let (Some(hero), Some(stand)) = (self.hero, self.stand_now()) else {
            return Led::Unhosted;
        };
        let Reached::Given(reach) = reached else {
            return Led::Asked;
        };
        if let Some(path) = today(&reach, hero.at, to) {
            return Led::Path(path);
        }
        if !self.routed() || to == hero.at {
            return Led::Nowhere;
        }
        self.look(stand, to);
        match self.goals.ways.known(t, stand) {
            Some(Some(ways)) => ways.way(to).map_or(Led::Asked, |way| {
                way.and_then(|way| in_order(hero.at, &way.arrows))
                    .map_or(Led::Nowhere, Led::Path)
            }),
            Some(None) => Led::Nowhere,
            None => {
                self.ask_ways(t, stand);
                Led::Asked
            }
        }
    }

    /// The way from `stand` to `to` is looked at.
    fn look(&mut self, stand: Stand, to: Pos) {
        let look = (stand, (to.x, to.y));
        if self.goals.looks.last() != Some(&look) {
            self.goals.looks.push(look);
        }
    }

    /// The tiles whose ways were looked at since the last call, each from its stand
    /// ([`crate::reach::Looks`]).
    pub(crate) fn take_looks(&mut self) -> Vec<(Stand, (u8, u8))> {
        core::mem::take(&mut self.goals.looks)
    }

    /// The ways from `stand` asked of the host at `t`, in place of another stand's.
    fn ask_ways(&mut self, t: u32, stand: Stand) {
        if self.goals.asked.is_none_or(|a| a.stand != stand) {
            self.goals.asked = Some(WaysAsked { at: t, stand });
        }
    }

    /// The end of the millisecond `t`: with the map waiting for the viewer, what the host tells of
    /// where the selected hero stands asked, before the mouse needs it (E24 M8, design-m8 §8.70).
    pub(super) fn ways_due(&mut self, t: u32) {
        if !self.routed() || !self.idle() || self.drawn.waiting || self.under_dialog(t) {
            return;
        }
        if let Some(stand) = self.stand_now()
            && self.goals.ways.known(t, stand).is_none()
        {
            self.hosted_reach(t);
            self.ask_ways(t, stand);
        }
    }

    /// The selected hero's path made again from its destination (`make_hero_path`): the host's; the
    /// arrows it had until that is told; none, and no destination, where none leads there any more.
    /// A recording's, and a hero the mouse-over does not know, stay as they are.
    pub(super) fn make_path(&mut self, t: u32) {
        self.goals.due = false;
        if self.host.is_none() || self.selected_id.is_none() {
            return;
        }
        let Some(to) = self.goal() else {
            if self.routed() {
                self.path.clear();
                self.buttons.move_hero = false;
            }
            return;
        };
        // The engine answers nothing with its visit or battle open: made once the map waits.
        let led = if self.idle() {
            self.led(t, to)
        } else {
            Led::Asked
        };
        match led {
            Led::Path(path) => self.path = path,
            Led::Nowhere => {
                self.path.clear();
                self.aim(None);
            }
            Led::Asked | Led::Unhosted => self.goals.due = true,
        }
        self.buttons.move_hero = self.green();
    }

    /// The path shown to be made again once the map waits (a window closed over it:
    /// `adventure_view_enter` 0x419A48's `mobilize_hero`; what it changed may open or close a way).
    pub(super) fn path_due(&mut self) {
        self.goals.due |= self.routed() && !self.path.is_empty();
    }

    /// The rest of a path left unshown (Show Route off): nothing to make until the hero is chosen.
    pub(super) fn unshown(&mut self) {
        self.goals.due = false;
    }

    /// What the host told of ways at `t` taken: a click's path that waited for them, and the cursor
    /// of the tile the mouse is still over.
    pub(super) fn ways_came(&mut self, t: u32) {
        let known = |a: &WaysAsked| self.goals.ways.known(t, a.stand).is_some();
        if self.goals.asked.take_if(|a| known(a)).is_none() {
            return;
        }
        if let Some(to) = self.goals.clicked.take()
            && let Led::Path(path) = self.led(t, to)
        {
            self.show_path(t, to, path);
        }
        if self.idle() && !self.drawn.waiting && self.rules.over_view(self.pointer) {
            let hover = self.hover.clone();
            let tile = self.rules.tile_at(self.view, self.pointer);
            if let Some(hover) = hover.filter(|h| h.explored(tile)) {
                self.tile_cursor(t, &hover, tile);
            }
        }
    }

    /// The end of the millisecond `t`: with the map waiting, what the last visit left to show and
    /// the path still to be made.
    pub(super) fn goals_due(&mut self, t: u32) {
        if !(self.goals.due || self.goals.owed.is_some())
            || !self.idle()
            || self.drawn.waiting
            || self.under_dialog(t)
        {
            return;
        }
        if self.settle(t) {
            self.draw_slot();
            if !self.can_move_on() {
                self.buttons.move_hero = false;
                self.cannot_move_on();
            }
        }
        if self.goals.due {
            let before = self.path.clone();
            self.make_path(t);
            if self.path != before {
                self.draw(t);
            }
        }
    }

    /// The path `path` of a click on `to` shown (`make_hero_path` 0x418DD0 from 0x40AA17, which
    /// draws the view), `to` the hero's destination; Move Hero by its green arrows (0x4191A2;
    /// design §4.1). With Show Route off (E24 M8 T10) the walk at once; so too where arrows laid
    /// from another tile stand and `to` is the selected hero's own destination ([`Loop::strayed`],
    /// E24 L11: 0x40A9AE to 0x40A9CE compares the tile with its +0x35 and +0x39 and takes the click as
    /// the second, and the walk makes its path from the hero's tile; the arrows may be another's).
    pub(super) fn show_path(&mut self, t: u32, to: Pos, path: Vec<(Direction, Arrow)>) {
        if self.walks_at_once() {
            self.walk_at_once(t, to, path);
            return;
        }
        let walks = self.strayed() && self.goal() == Some(to);
        self.aim(Some(to));
        self.path = path;
        self.draw(t);
        self.buttons.move_hero = self.green();
        if walks && self.walks_again() {
            self.walk_path(t);
        }
    }

    /// Move Hero with arrows on the map laid from another tile (E24 L11, R-l11-1 and R-l11-5): the
    /// walk to the selected hero's destination by the path made from its tile, once the host tells it
    /// ([`Loop::show_path`]); without a destination nothing (`hero_move_loop` 0x407C22 to 0x407C30).
    pub(super) fn move_strayed(&mut self, t: u32) {
        let Some(to) = self.goal() else {
            return;
        };
        match self.led(t, to) {
            Led::Path(path) => self.show_path(t, to, path),
            Led::Asked => self.click_waits(to),
            // None leads there any more: the destination gone.
            Led::Nowhere | Led::Unhosted => self.make_path(t),
        }
    }

    /// A click on `to` whose path the host was asked for: shown once it is told.
    pub(super) fn click_waits(&mut self, to: Pos) {
        self.goals.clicked = Some(to);
    }

    /// The player did something else: a click still waiting for its path is no more.
    pub(super) fn clicked_away(&mut self) {
        self.goals.clicked = None;
    }

    /// The green arrows' steps that the engine takes in one move: up to the last tile the hero may
    /// stand on today, a monster's guarded one its last (the host's reach; a flyer's day may end
    /// over water, a way to a monster goes on from the tile it guards onto its own).
    pub(super) fn todays(
        &self,
        mut steps: VecDeque<(Direction, Pos)>,
    ) -> VecDeque<(Direction, Pos)> {
        let host = self.host.as_ref().filter(|h| h.routes);
        let Some(reach) = host
            .zip(self.stand_now())
            .and_then(|(h, stand)| h.reach(stand))
        else {
            return steps;
        };
        let key = |at: Pos| (i32::from(at.x), i32::from(at.y));
        let guarded = |&(_, at): &(Direction, Pos)| reach.guarded.contains(&key(at));
        if let Some(k) = steps.iter().position(guarded) {
            steps.truncate(k + 1);
        }
        while (steps.back()).is_some_and(|&(_, at)| !reach.costs.contains_key(&key(at))) {
            steps.pop_back();
        }
        steps
    }

    /// The selected hero's walk's visit's own change of its points and of the explored tiles kept
    /// for its end ([`Loop::settle`]).
    pub(super) fn owe(&mut self) {
        let walk = (self.moves.as_ref().zip(self.walking)).and_then(|(all, (m, _))| all.get(m));
        self.goals.owed = walk.and_then(|walk| {
            let n = walk.tiles.len();
            let points = walk.points.get(n).copied().flatten();
            let points = points.map(|points| (points, walk.can_move));
            let tiles = walk.revealed.get(n).cloned().unwrap_or_default();
            (points.is_some() || !tiles.is_empty()).then_some((points, tiles))
        });
    }

    /// The visit's change shown, once its box closed (MCL-Q92 (a): every such place's `message_box`
    /// is over before the hero list is drawn again; an observatory's tiles, 0x4A9AC6): the points
    /// and the tiles; whether there was one.
    pub(super) fn settle(&mut self, t: u32) -> bool {
        let Some((points, tiles)) = self.goals.owed.take() else {
            return false;
        };
        if let Some((points, can_move)) = points {
            self.left_with(points, can_move);
        }
        if self.explore(&tiles) {
            self.draw(t);
            self.draw_minimap();
        }
        true
    }

    /// The tiles the visit's change shows, taken from it: shown before its end (E24 L1: a
    /// teleporter's jump's).
    pub(super) fn owed_tiles(&mut self) -> Vec<Pos> {
        let owed = self.goals.owed.as_mut();
        owed.map(|(_, tiles)| core::mem::take(tiles))
            .unwrap_or_default()
    }

    /// The change a visit left is told otherwise (a town screen's close, a turn's start).
    pub(super) fn owe_nothing(&mut self) {
        self.goals.owed = None;
    }

    /// A walk ended (`hero_move_loop` 0x40800D to 0x4080C9): on the hero's destination
    /// (`arrived`: a visit from beside too), or on a tile whose guard attacked, none any more; short
    /// of it otherwise the path is to be made again from where the hero stands. A flyer his player
    /// stopped beside a monster is short of it: over such a tile he is not attacked (0x4801D1).
    pub(super) fn walked_to(&mut self, arrived: bool) {
        let at = self.hero.map(|h| [h.at.x, h.at.y, h.at.z].map(i32::from));
        let guarded = !self.stopped()
            && (self.hover.as_ref().zip(at))
                .is_some_and(|(hover, at)| hover.guarded(at, self.selection()));
        if arrived || guarded {
            self.aim(None);
        }
        self.goals.due = !arrived && self.routed();
    }

    /// The map hero `index` off the map for good: no destination (`hero_leave_game` 0x4DA2BC).
    pub(super) fn aim_lost(&mut self, index: usize) {
        if let Some(id) = self.record_index(index) {
            self.goals.of.retain(|(h, _)| *h != id);
        }
    }

    /// The tile a click on `tile` may lead to: on the map, and with the host's ways one the mouse
    /// shows a path's cursor over (0x40A979: the search run for it reached it).
    pub(super) fn walkable(&self, tile: [i32; 3]) -> Option<Pos> {
        let [x, y, z] = tile.map(|v| u8::try_from(v).unwrap_or(OFF));
        let on = ![x, y, z].contains(&OFF);
        let shut = |hover: &Arc<Hover>| {
            hover
                .cursor_in(tile, self.selection(), Some(0), false)
                .action
                != 1
        };
        let host = self.host.as_ref().filter(|h| h.routes);
        let reach = host
            .zip(self.stand_now())
            .and_then(|(h, stand)| h.reach(stand));
        let near = reach.is_none_or(|r| r.costs.contains_key(&(tile[0], tile[1])));
        (on && (near || !self.hover.as_ref().is_some_and(shut))).then_some(Pos { x, y, z })
    }

    /// The cursor over the explored tile `tile` (`adventure_mouse_move` from 0x40E570): with a host
    /// by the selected hero's reach and, for its days, the way there, the mouse's search's own
    /// (MCL-Q19 (a)). Until the host tells them, or where it tells none (another's turn), the tile's
    /// kind at once with the days known last, a tile past today's reach at least a day away.
    pub(super) fn tile_cursor(&mut self, t: u32, hover: &Hover, tile: [i32; 3]) {
        let selection = self.selection();
        let reach = match self.hosted_reach(t) {
            Reached::Given(reach) => Some(reach),
            // Of a host that tells ways alone: without them the mouse's move waits (`over_map`).
            Reached::Asked => None,
            Reached::Unhosted => {
                let cursor = hover.cursor(tile, selection, !self.walked);
                return self.point_with(cursor);
            }
        };
        let at = (tile[0], tile[1]);
        let today = reach.as_ref().map(|r| r.costs.contains_key(&at));
        let mut days = (today == Some(true)).then_some(0_u32);
        if self.routed()
            && hover.cursor_in(tile, selection, Some(0), false).action == 1
            && let Some((to, stand)) = self.walkable(tile).zip(self.stand_now())
        {
            self.look(stand, to);
            let last = self.goals.days;
            let known = self.goals.ways.known(t, stand);
            days = match known.map(|ways| ways.and_then(|ways| ways.days(to))) {
                Some(Some(told)) => told.or(days),
                Some(None) => days.or(Some(last.max(1))),
                None => {
                    self.ask_ways(t, stand);
                    days.or(Some(last.max(u32::from(today.is_some()))))
                }
            };
            self.goals.days = days.unwrap_or(last);
        }
        // Today's guarded tiles are the engine's, the rest by the monsters the map shows; a
        // defended town's or garrison's entrance the engine's any day (0x40EA1F's `town_defended`).
        let known = |r: &Arc<Reach>| r.guarded.contains(&at) || r.defended.contains(&at);
        let guarded = reach.as_ref().is_some_and(known)
            || (reach.is_none() || days.is_some_and(|d| d > 0)) && hover.guarded(tile, selection);
        self.point_with(hover.cursor_in(tile, selection, days, guarded));
    }

    /// `cursor` shown, its action the click's.
    fn point_with(&mut self, cursor: hover::Cursor) {
        self.map_cursor(cursor.frame);
        self.action = cursor.action;
    }
}

/// The path to `to` among today's `reach` from the hero's tile `from`.
fn today(reach: &Reach, from: Pos, to: Pos) -> Option<Vec<(Direction, Arrow)>> {
    reach
        .paths
        .iter()
        .filter(|p| p.last().is_some_and(|a| a.at == to))
        .find_map(|p| in_order(from, p))
}
