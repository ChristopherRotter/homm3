//! The minimap's draws, and the shield a computer's turn puts in its place (E24 M4 T1b2, design
//! §5.2; in a server's view E24 M8 T10, `docs/epics/E24-design-m8.md` §8.57, *provisional*).
//!
//! - **The shield** (`ai_shield_draw` 0x4CA780, the manager's +0x38C set) is drawn at a computer's
//!   start on the machine that plays it (`covered_view_redraw` 0x4CA5B0 from `next_player_turn`
//!   0x4C756B); while it stands every `minimap_draw` returns at once (0x412D33 to 0x412D4A: +0x38C
//!   set, the current player no human), in a network game too. A whole update takes it down
//!   (`adventure_full_update` 0x417478 before its minimap draw: a town's selection, a hero's on the
//!   other level, a screen's or a battle's close), else the next human's turn.
//! - **In a network game** the last human's machine plays the computers (`no_human_above` 0x4CEC50;
//!   the humans' turns come first), every other machine is told of their turns (message 1016:
//!   0x405F16, no shield, the minimap drawn as ever). So in a server's view the shield stands
//!   through the computers' turns that follow the viewer's own with no other human's between.
//! - **On another's turn** the minimap marks the viewer's own selected hero (`game_screen_player`'s,
//!   0x412CCB), not the walker of the turn.

use alloc::sync::Arc;

use super::{Loop, Minimap, Selected};

impl Loop {
    /// The minimap drawn (`minimap_draw` 0x412C40) and shown: the view's corner, the selected
    /// hero's tile and (E24 M4 T2d1) the objects' owners now; under the shield nothing, which
    /// stands through a computer's turn that takes no input (E24 M4 T1b2) and in a server's view
    /// until a whole update ([`Loop::unshielded`]).
    pub(super) fn draw_minimap(&mut self) {
        let others = self.ai.is_some();
        if others && (!self.drawn.waiting || self.drawn.minimap.shield) {
            return;
        }
        let (index, hero) = if others {
            let index = self.selected_hero().and_then(|i| self.map_hero(i));
            (index, index.and_then(|j| self.heroes.get(j)).copied())
        } else {
            (self.index, self.hero)
        };
        self.drawn.minimap = Minimap {
            view: self.view,
            hero: hero.map(|h| h.at),
            index,
            owners: Arc::clone(&self.owners),
            walked: Arc::clone(&self.walked_tiles),
            fogged: Arc::clone(&self.fogged),
            shield: false,
        };
    }

    /// A whole update of the adventure screen (`adventure_full_update` 0x417420): the shield down,
    /// the minimap drawn.
    pub(super) fn unshielded(&mut self) {
        self.drawn.minimap.shield = false;
        self.draw_minimap();
    }

    /// The minimap at the start of the turn of `player`, another than the viewer, in a server's
    /// view: the shield over it at a computer's after the viewer's own turn, drawn at a human's
    /// (`next_player_turn` 0x4C76EC).
    pub(super) fn others_minimap(&mut self, player: u8) {
        if self.chat_humans.contains(&player) {
            self.passed = true;
            self.unshielded();
        } else if !self.passed {
            self.drawn.minimap.shield = true;
        }
    }

    /// Whether the selection of `selected`, the view then on the level `z`, updates the screen whole
    /// (`town_select` 0x4179CE; `hero_select` 0x417EAD where the underground's button changed).
    pub(super) fn updates_whole(&self, selected: Selected, z: u8) -> bool {
        matches!(selected, Selected::Town(_) | Selected::Ally(..)) || z != self.view.z
    }
}
