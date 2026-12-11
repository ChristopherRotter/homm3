//! The passage of the computer's search past a stop (CPU-PTH-005): `pathfinder_pass_through`
//! 0x56AB40, by the class of the stop's tile.

use super::marks::{BOAT, FLY, WATER_WALK};
use super::{Class, Frame, Search, SearchAsks, SearchMode, SearchNode};

impl<A: SearchAsks> Search<'_, A> {
    /// Whether the search goes on from `node`, a stop popped from `cell` (`pathfinder_pass_through`
    /// 0x56AB40, from `pathfinder_run` 0x56BB7C), by its tile's class; in mode 0, the human's mouse
    /// (F4's route), no stop goes on but a garrison and a border gate (the test before the switch,
    /// 0x56AB61), which then take their cases:
    ///
    /// - 8, an empty boat (`pathfinder_boat_case` 0x56AD01): from mode 4 and not already in a
    ///   boat, the boarding: the node's points, the day's rest, added to its cost, its points the
    ///   sea's maximum, its flying and water walking cleared, it and its stored cell in a boat
    ///   (0x56AD6F; the cell keeps its cost and points);
    /// - 9, a border guard (0x56ABA1): from mode 4, as 212;
    /// - 212, a border gate (`pathfinder_key_case` 0x56ABB1): the current player holds its key,
    ///   in every mode (not the hero owner's: a mode-3 search of an enemy hero tests the
    ///   computer's keys; survey §5.5 #78, a slip behind AI-QUIRK-1, without which the hero
    ///   owner's keys, for the border guard too);
    /// - 33, a garrison (`pathfinder_garrison_case` 0x56ACAE): one of the hero's team, in every
    ///   mode; any other from mode 4;
    /// - 34, another hero (`pathfinder_hero_case` 0x56AC5F): one of another team, from mode 3;
    /// - 54, a monster (`pathfinder_monster_case` 0x56ACF2): from mode 4;
    /// - 215, a Quest Guard (`pathfinder_quest_guard_case` 0x56ABD3; E12 T18a): from mode 4, as
    ///   the caller answers ([`SearchAsks::quest_guard`]: no quest, its deadline passed, or its
    ///   check failing for a guard the hero's player has visited, no; else yes, the quest's price
    ///   taken from the node's key, 0x56AC50, nothing for one not yet visited: E31 quirk candidate
    ///   (d), ported as read);
    /// - 98, a town (`pathfinder_town_case` 0x56AEDB): from mode 3 unless a guard stops the node
    ///   (`pathfinder_entrance_guarded` 0x56A360), whatever its owner or the node's cost, after
    ///   its Castle Gate's passage from the node (0x56AF17; [`Self::castle_gate`], CPU-PTH-008);
    /// - 43, 45, 111 and 103, the teleporters (0x56AE14, 0x56AE59, 0x56AE9F,
    ///   `pathfinder_gate_case` 0x56ADCB): no, from mode 3 after their exits are relaxed
    ///   (CPU-PTH-006);
    /// - any other (`pathfinder_not_entered_default` 0x56AF27): a class entered, not visited from
    ///   the neighbouring tile (the settings' byte `+0` whole, 0x56AF37), a one-way exit (44) and
    ///   an empty Sanctuary (80) among them.
    ///
    /// A hero in refuge on a Sanctuary (0x4B2842) is class 34's stop: only flown over, without a
    /// place, it gets no flying copy (E12 T8b); since E12 decision 43 its stop is a leaf in every
    /// mode, an enemy's as an ally's, so no flight and no leg goes past it (a recorded deviation:
    /// the original goes past an enemy's from mode 3, as any other hero's).
    // rule: CPU-PTH-005, CPU-PTH-006
    pub(super) fn pass_through(
        &self,
        frame: &mut Frame,
        cell: usize,
        node: &mut SearchNode,
    ) -> bool {
        let mode = self.start.mode;
        let keys = if self.slips {
            self.start.player
        } else {
            self.owner
        };
        let entrance = self.read(node.pos).entrance;
        // Mode 0, the mouse (0x56AB61, F4): no stop but a garrison's and a border gate's goes on.
        if mode == SearchMode::Mouse
            && !entrance.is_some_and(|e| matches!(e.class, Class::Garrison(_) | Class::Gate(_)))
        {
            return false;
        }
        match entrance.map_or(Class::Other, |entrance| entrance.class) {
            Class::Boat => {
                if node.marks & BOAT != 0 || mode < SearchMode::Plan {
                    return false;
                }
                node.cost = node.cost.wrapping_add(node.points);
                node.points = self.sea as u16;
                node.marks = node.marks & !(FLY | WATER_WALK) | BOAT;
                frame.cells[cell].marks |= BOAT;
                true
            }
            Class::Guard(key) => mode >= SearchMode::Plan && self.state.has_key(keys, key),
            Class::Gate(key) => self.state.has_key(keys, key),
            Class::Garrison(owner) => {
                owner.is_some_and(|owner| self.state.allied(owner, self.owner))
                    || mode >= SearchMode::Plan
            }
            // rule: ADV-OBJ-011
            Class::Hero { owner, refuge } => {
                !refuge && !self.state.allied(owner, self.owner) && mode >= SearchMode::Threat
            }
            Class::Monster => mode >= SearchMode::Plan,
            Class::QuestGuard(index) => {
                let price = (mode >= SearchMode::Plan)
                    .then(|| self.asks.quest_guard(index))
                    .flatten();
                // The price taken from the node's key, a 32-bit `sub` (0x56AC50).
                if let Some(price) = price {
                    node.key = node.key.wrapping_sub(price);
                }
                price.is_some()
            }
            // rule: CPU-PTH-008
            Class::Town(index) => {
                let open = mode >= SearchMode::Threat && !self.entrance_guarded(node);
                // Then the Castle Gate from the town (0x56AF17), and yes.
                if open {
                    (self.map.town_id(index).into_iter())
                        .for_each(|town| self.castle_gate(frame, town, node));
                }
                open
            }
            Class::Teleporter(teleporter) => {
                if mode >= SearchMode::Threat {
                    self.teleport(frame, node, teleporter);
                }
                false
            }
            Class::Exit | Class::Coast | Class::Sanctuary | Class::Other => {
                !entrance.is_some_and(|entrance| entrance.not_entered)
            }
        }
    }
}
