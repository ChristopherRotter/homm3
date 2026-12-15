//! The computer's scouting value of a circle (E31 T2h; survey
//! `docs/rules/surveys/E31-computer-player.md` §2.4): `ai_vision_area_value` 0x432220 and its
//! class values (`ai_class_scout_values` 0x6925AC, filled at start-up by `ai_class_tables_init`
//! 0x428070 from `ai_class_scout_value_list` 0x6605D8). The object value asks it for the Redwood
//! Observatory and the Pillar of Fire (radius 20); since E12 T26 the Eye value ([`eyes`]) asks it
//! for each Eye of the Magi (radius 10; E12's increment 3 design note §41). It reads the objects
//! under the fog (survey §5.2's hidden reads). Its tests are the object value's
//! (`objects/tests.rs`).

use h3_adventure::Pos;
use h3_contracts::{HeroId, PlayerId};

use super::objects::at;
use crate::{GameRuleset, GameState};

/// The scouting value of an unexplored entrance by its class (`ai_class_scout_value_list`
/// 0x6605D8: 75 pairs of a class and its value, in the list's order; a class it does not list
/// 0). Among them a class the engine does not have: the Grail (36); the Obelisk (57) since E31
/// T5g, the Seer's Hut (83) since E12 T18b, the Cover of Darkness (15) and the Hut of the Magi
/// (37) since E12 T26 (the Eye of the Magi, 27, is not listed).
pub(super) const SCOUT: [(u8, i32); 75] = [
    (2, 1),
    (4, 100),
    (5, 200),
    (6, 400),
    (8, 100),
    (10, 500),
    (11, 1),
    (12, 10),
    (13, 1000),
    (14, 1),
    (15, 1),
    (16, 10),
    (17, 10),
    (20, 10),
    (22, 1),
    (23, 100),
    (24, 10),
    (25, 10),
    (28, 1),
    (29, 5),
    (30, 1),
    (31, 1),
    (32, 100),
    (35, 1),
    (36, 1000),
    (37, 200),
    (38, 1),
    (39, 1),
    (41, 400),
    (42, 10),
    (43, 50),
    (45, 100),
    (47, 50),
    (48, 10),
    (49, 10),
    (51, 100),
    (52, 1),
    (53, 20),
    (55, 10),
    (56, 1),
    (57, 10),
    (58, 100),
    (60, 100),
    (61, 100),
    (62, 200),
    (63, 10),
    (64, 1),
    (78, 10),
    (79, 10),
    (81, 20),
    (82, 10),
    (83, 10),
    (84, 10),
    (85, 10),
    (86, 10),
    (88, 10),
    (89, 10),
    (90, 10),
    (93, 10),
    (94, 10),
    (96, 1),
    (98, 200),
    (100, 50),
    (101, 20),
    (102, 100),
    (104, 50),
    (105, 1),
    (106, 1),
    (107, 50),
    (108, 10),
    (109, 10),
    (110, 1),
    (111, 50),
    (112, 10),
    (113, 50),
];

/// The scouting value of an unexplored entrance of class number `class` ([`SCOUT`], 0 for a class
/// it does not list).
fn scout(class: u8) -> i32 {
    SCOUT
        .iter()
        .find(|&&(c, _)| c == class)
        .map_or(0, |&(_, value)| value)
}

/// `player`'s scouting value of the circle of radius `radius` around `pos`
/// (`ai_vision_area_value` 0x432220; CPU-OBJ-012): over the tiles of `pos`'s level within
/// `radius` columns and rows (clipped to the map) whose distance from it is at most `radius` +
/// 0.5 (the original's `sqrt(dx² + dy²)` in double precision against `r + 0.5`: exactly
/// `dx² + dy² ≤ r² + r`), each tile `player` has not explored counts 1, plus its class's scouting
/// value ([`SCOUT`]) when it is an entrance (`super::objects::at`: a hero's tile the class 34, an
/// empty boat's 8).
// rule: CPU-OBJ-012
pub(super) fn value(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    radius: i32,
    pos: Pos,
) -> i32 {
    let adventure = state.adventure();
    let map = adventure.map();
    let (width, height) = (i32::from(map.width()), i32::from(map.height()));
    let (x, y) = (i32::from(pos.x), i32::from(pos.y));
    let within = radius.wrapping_mul(radius).wrapping_add(radius);
    let mut value = 0_i32;
    for row in (y - radius).max(0)..(y + radius + 1).min(height) {
        for column in (x - radius).max(0)..(x + radius + 1).min(width) {
            let (dx, dy) = (column - x, row - y);
            if dx * dx + dy * dy > within {
                continue;
            }
            let tile = Pos::new(
                u16::try_from(column).unwrap_or(0),
                u16::try_from(row).unwrap_or(0),
                pos.level,
            );
            if adventure.is_explored(player, tile) {
                continue;
            }
            let class = at(state, rules, tile).map_or(0, |at| at.class().number());
            value = value.wrapping_add(1).wrapping_add(scout(class));
        }
    }
    value
}

/// The radius of the Eye value's circles (`ai_eyes_value` 0x429910's argument 10 to
/// `ai_vision_area_value`): the computer's own constant, not the Hut's data (E12's increment 3
/// design note §41, the agent's call).
const EYE_RADIUS: i32 = 10;

/// The Eye value with the flag set and a sum above 0 (`ai_eyes_value` 0x429A9C: 1 000 000).
const EYES_FLAGGED: i32 = 1_000_000;

/// `player`'s Eye value (`ai_eyes_value` 0x429910; CPU-STA-001, E12 T26): the sum, in 32 bits
/// wrapping, of the scouting value ([`value`], radius 10) around the entrance of every Eye of
/// the Magi on the map (`AdventureState::magi_eyes`: every level, explored or not, a hidden
/// read), but one whose entrance a hero stands on other than `lifted` (the original reads the
/// tile's class +0x1E, a standing hero's 34: `hero_hide` 0x4D76E0 restores the class under it,
/// so a lifted hero's tile reads the Eye); with `flag` set and a sum above 0, 1 000 000. The turn
/// start asks it with the turn's flag and no hero lifted (`ai_turn_start` 0x4297C0 at 0x4298B8),
/// the walk's refresh with the flag clear and its hero lifted (`ai_eyes_value_refresh` 0x429AB0,
/// CPU-WLK-009; CPU-PLN-006: the walking hero stands lifted through its walk).
// rule: CPU-STA-001, CPU-WLK-009
pub(super) fn eyes(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    flag: bool,
    lifted: Option<HeroId>,
) -> i32 {
    let adventure = state.adventure();
    let standing = |pos: &Pos| {
        (adventure.heroes().iter()).any(|hero| hero.pos == *pos && Some(hero.id) != lifted)
    };
    let sum = (adventure.magi_eyes(rules.adventure()))
        .filter(|pos| !standing(pos))
        .fold(0_i32, |sum, pos| {
            sum.wrapping_add(value(state, rules, player, EYE_RADIUS, pos))
        });
    if flag && sum > 0 { EYES_FLAGGED } else { sum }
}
