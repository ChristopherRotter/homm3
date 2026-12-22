//! A computer player's movement bonus (ADV-MOV-014; E31 T5h, AI-Q72): each player's kind, which
//! the game's build draws (GAM-SET-005) and the static map keeps beside the teams, the seats'
//! human flag as the game's hand-over and take-over leave it, and the bonus they give a player's
//! heroes on every day's maximum (`hero_max_land_movement` 0x4E4990 at 0x4E4B55 to 0x4E4BA4, after
//! every other term, land and sea alike). Since E12 T38 also what the original lets its computer
//! alone do on the map, by the same flag: the move into the fog (ADV-MOV-015) and the free
//! Dimension Door (ADV-SPL-007).

use alloc::sync::Arc;

use h3_content::{
    COMPUTER_BONUS_FIRST_SIX_COLOURS, COMPUTER_MOVES_INTO_THE_FOG, ORIGINAL_COMPUTER_SLIPS,
    QuirkFlag, Ruleset,
};
use h3_contracts::PlayerId;

use super::AdventureState;
use crate::ruleset::AdventureRuleset;
use crate::setup::HUMAN_KIND;

/// The colours the original gives the bonus under `AI-QUIRK-6` (0x4E4B5F to 0x4E4B63: an owner
/// below 0 or from 6 skips it): red to purple.
const FIRST_SIX_COLOURS: u8 = 6;

impl AdventureState {
    /// `player`'s kind (GAM-SET-005, E31 T5h; the original's player record +0x34), if it is a
    /// player of the game: a computer's drawn by the game's build ([`Self::set_kind`]), 0 to
    /// [`crate::COMPUTER_KINDS`] − 1; a human's [`HUMAN_KIND`]. A state built without the game
    /// keeps its seats' start: [`HUMAN_KIND`] for a human seat, 0 for a computer's.
    pub fn kind(&self, player: PlayerId) -> Option<u8> {
        (player.raw() < self.players).then(|| self.map.kinds[player.index()])
    }

    /// Sets `player`'s kind (GAM-SET-005, E31 T5h): the game's build, right after its draw, before
    /// any fork (a write copies the static map while another state shares it). A kind above
    /// [`HUMAN_KIND`], or a player not in the game, changes nothing.
    pub fn set_kind(&mut self, player: PlayerId, kind: u8) {
        if player.raw() < self.players && kind <= HUMAN_KIND {
            Arc::make_mut(&mut self.map).kinds[player.index()] = kind;
        }
    }

    /// Sets whether `player`'s seat counts as human (GAM-END-008, -009; E31 T5h): the game's
    /// hand-over clears it and its take-over sets it, so that what reads the seat takes the
    /// colour as a computer's or a human's from then (a map event's computer flag, ADV-OBJ-007;
    /// the day's movement bonus, ADV-MOV-014), as the original reads its record's flag at each
    /// test. Its kind stays. A player not in the game changes nothing.
    pub fn set_human(&mut self, player: PlayerId, human: bool) {
        if player.raw() < self.players {
            self.seats[player.index()].human = human;
        }
    }

    /// The day's movement bonus of `owner`'s heroes (ADV-MOV-014, E31 T5h; survey
    /// `E08-hero-movement.md` §1.1 point 7): none for a human owner, else the game's difficulty
    /// row's [`crate::StartingResources::computer_movement`] for its kind (the base pack: +75 on
    /// Expert and Impossible, +50 more for kind 2; none below Expert); with `AI-QUIRK-6`
    /// (`faithful`) none for the colours from teal on. Every day's maximum adds it last, on land
    /// and at sea, wherever the original reads `hero_max_land_movement` 0x4E4990 for an owned
    /// hero: the turn start's and the game's start (its heroes on the map and in its towns), a
    /// freed prisoner's, a boarding's and a landing's conversion, the reachable tiles' and the
    /// computer's search. A player not in the game none.
    // rule: ADV-MOV-014
    pub fn computer_points(&self, core: &Ruleset, part: &AdventureRuleset, owner: PlayerId) -> u32 {
        let Some(seat) = self.seats[..usize::from(self.players)].get(owner.index()) else {
            return 0;
        };
        let limited = core.quirks().is_enabled(COMPUTER_BONUS_FIRST_SIX_COLOURS);
        if seat.human || (limited && seat.colour >= FIRST_SIX_COLOURS) {
            return 0;
        }
        (part.starting_resources().get(usize::from(self.difficulty))).map_or(0, |row| {
            row.computer_movement(self.map.kinds[owner.index()])
        })
    }

    /// Whether a move of `player`'s that the explored rule refuses is checked as if every tile
    /// were explored (ADV-MOV-015, E12 T38; `ADV-QUIRK-89`, design note `E12-design.md` §55): its
    /// seat no human's now and the flag on.
    /// The original's fog lives in its computer's search alone: its step (`ai_hero_step` 0x42FC50,
    /// `hero_move_step` 0x4805E0, `hero_step_allowed` 0x481BE0) asks no tile whether it is
    /// explored. `MoveHero`, a walk and [`Self::move_points`] take it; the reachable tiles, the
    /// route and every listing keep the explored tiles, so that whoever plays such a seat is
    /// offered none of these moves (`docs/06-security.md`). A player not in the game never.
    // rule: ADV-MOV-015
    pub fn computer_moves_into_the_fog(&self, core: &Ruleset, player: PlayerId) -> bool {
        self.computer_alone(core, player, COMPUTER_MOVES_INTO_THE_FOG)
    }

    /// Whether `player`'s Dimension Door takes the original computer's form (ADV-SPL-007, E12
    /// T38; `ADV-QUIRK-92`, design note §58): its seat no human's now and AI-QUIRK-1's flag on (no
    /// flag of its own, as Town Portal's form, TWN-TPT-004). The original's walk
    /// (`ai_walk_dimension_door` 0x430AB0) relocates the hero, spends the spell points and counts
    /// the day's cast, and neither asks for movement points nor takes any, nor asks for an
    /// anti-magic garrison under the hero (the game's test, GAM-SPL-001). Everything else is the
    /// human's. A player not in the game never.
    // rule: ADV-SPL-007
    pub fn computer_door(&self, core: &Ruleset, player: PlayerId) -> bool {
        self.computer_alone(core, player, ORIGINAL_COMPUTER_SLIPS)
    }

    /// Whether `player`'s flights pass over the water tile an object is entered from and, from a tile
    /// the hero may stand on, a monster's (ADV-MOV-009, E12 T47; E12 decisions 94, 95,
    /// `ADV-QUIRK-92`): its seat no human's now and AI-QUIRK-1's flag on. The original closes such a
    /// tile to a flight in a human's mouse path alone (D-46): its computer's search goes past any
    /// object entered from its own tile (0x56AF27) and past a monster (0x56ACF2), and the step
    /// lets a flying hero through without asking whose it is (`hero_step_allowed` 0x481C44). As
    /// the moves into the fog, only a move that is asked for: no query and no listing offers one.
    /// A player not in the game never.
    // rule: ADV-MOV-009
    pub(crate) fn computer_flies_over_entrances(&self, core: &Ruleset, player: PlayerId) -> bool {
        self.computer_alone(core, player, ORIGINAL_COMPUTER_SLIPS)
    }

    /// Whether `player` may do what `flag` gives the original's computer alone: its seat in the
    /// game and no human's as it stands now ([`crate::Seat::human`], the game's own mark, never
    /// a payload's: [`Self::set_human`]), and the flag on.
    fn computer_alone(&self, core: &Ruleset, player: PlayerId, flag: QuirkFlag) -> bool {
        self.seats[..usize::from(self.players)]
            .get(player.index())
            .is_some_and(|seat| !seat.human)
            && core.quirks().is_enabled(flag)
    }
}

/// Each seat's kind at the build (E31 T5h): a human's [`HUMAN_KIND`], a computer's 0 until the
/// game's draw sets it ([`AdventureState::set_kind`]).
pub(super) fn kinds_at_start(seats: &[crate::Seat]) -> [u8; crate::MAX_PLAYERS as usize] {
    let mut kinds = [0; crate::MAX_PLAYERS as usize];
    for (kind, seat) in kinds.iter_mut().zip(seats) {
        if seat.human {
            *kind = HUMAN_KIND;
        }
    }
    kinds
}
