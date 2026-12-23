//! The minimap's draws, and the shield a computer's turn puts in its place (E24 M4 T1b2, design
//! §5.2; in a server's view E24 M8 T10, `docs/epics/E24-design-m8.md` §8.57).
//!
//! - **The shield** (`ai_shield_draw` 0x4CA780, the manager's +0x38C set) is drawn at a computer's
//!   start on the machine that plays it (`covered_view_redraw` 0x4CA5B0 from `next_player_turn`
//!   0x4C756B); while it stands every `minimap_draw` returns at once (0x412D33 to 0x412D4A: +0x38C
//!   set, the current player no human). So a hot seat's and a single game's.
//! - **In a server's view there is none** (MCL-Q194 (b), the user's exception): the original's
//!   stands in a network game too, on the last human's machine, which plays the computers
//!   (`no_human_above` 0x4CEC50) and takes no input meanwhile. Here the server plays them, and every
//!   seat's map takes its input, as the original's other machines do (message 1016: 0x405F16, no
//!   shield, the minimap drawn as ever).
//! - **On another's turn** the minimap marks the viewer's own selected hero (`game_screen_player`'s,
//!   0x412CCB), not the walker of the turn.

use alloc::sync::Arc;

use super::{Loop, Minimap};

impl Loop {
    /// The minimap drawn (`minimap_draw` 0x412C40) and shown: the view's corner, the selected
    /// hero's tile and (E24 M4 T2d1) the objects' owners now; nothing under the shield, which
    /// stands through a computer's turn that takes no input (E24 M4 T1b2).
    pub(super) fn draw_minimap(&mut self) {
        let others = self.ai.is_some();
        if others && !self.drawn.waiting {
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
        };
    }
}
