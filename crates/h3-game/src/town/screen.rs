//! The town screen's facts asked (TWN-VEW-008; E09 T90a, the town epic's design note §168.1,
//! §168.2, decision 327 (a); MCL-Q300, MCL-Q303): what the original's town screen draws beside
//! the town's view, computed at each ask, never kept or told: the ship at the Shipyard (the
//! original's `town_ship_update` 0x5BF210 at every `town_screen_load`) and the growth box's parts
//! (`town_dwelling_growth` 0x5BFB60 at every `RefreshScreen`). A client asks at each load of its
//! town screen and after each command it sends from it; nothing it shows changes between (other
//! players act outside its turn).

use h3_contracts::{PlayerId, TownId};
use h3_towns::{CREATURE_INDEXES, MAX_CREATURE_LEVELS};

use super::command::access;
use super::growth::inputs_of;
use crate::{GameRuleset, GameState};

/// What a town's screen shows beside its view (TWN-VEW-008; E09 T90a, design §168.1, §168.2):
/// the facts its owner (or an ally's visiting player) sees there and no view holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TownScreenView {
    /// Whether the screen draws the ship (the original's building 20): a building of role
    /// `shipyard` standing and the town's spot taken (an empty boat on it, or any hero there,
    /// in a boat or by Water Walk; TWN-SHY-001's spot, [`h3_adventure::AdventureState::free_town_boat_spot`]
    /// none while the map gives the town a spot). Never stored (T-27, decision 207): at each ask
    /// it equals the original's at a load.
    pub ship: bool,
    /// Each creature index's growth a week as the town's cells show it ([`h3_towns::growth`] with
    /// the town's inputs; 0 at an index without its dwelling): the view's interim fourteen
    /// (`TWN-STUB-30`, lifted by E09 T91e), the part's first indexes.
    pub growth: [u16; CREATURE_INDEXES],
    /// The town's growth inputs (TWN-GRO-001): the owner's Statue share in basis points, the
    /// town's heroes' Legion by level, the owner's dwellings on the map by index; `owned` always
    /// set. The growth box's lines follow from them and the town (the Statue's is (g + the
    /// castle's) × `share_bp` ÷ 10 000, the Legion's `legion[level − 1]`, the dwellings'
    /// `dwellings[index]`, the Grail's the rest).
    pub inputs: GrowthInputs,
}

/// A town's growth inputs as its screen shows them (TWN-GRO-001, TWN-VEW-008; E09 T90a): the
/// engine's [`h3_towns::GrowthInputs`] on the view's interim sizes (`TWN-STUB-30`, lifted by E09
/// T91e: SoD's seven levels and fourteen creature indexes, their first ones).
// stub: TWN-STUB-30 (the view's and the wire's fourteen counts)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrowthInputs {
    /// Whether the town has an owner (the screen's: always).
    pub owned: bool,
    /// The owner's share a week more, in basis points of the base and the castle's.
    pub share_bp: u16,
    /// What each level grows more, from level 1 (the Legion's).
    pub legion: [u16; MAX_CREATURE_LEVELS],
    /// What each creature index grows more (the owner's dwellings on the map).
    pub dwellings: [u16; CREATURE_INDEXES],
}

impl GrowthInputs {
    /// A neutral town's inputs: no owner, nothing more.
    pub const NEUTRAL: Self = Self {
        owned: false,
        share_bp: 0,
        legion: [0; MAX_CREATURE_LEVELS],
        dwellings: [0; CREATURE_INDEXES],
    };

    /// The engine's `inputs`, their first levels and indexes.
    fn of(inputs: &h3_towns::GrowthInputs) -> Self {
        let first = |all: &[u16], at: usize| all.get(at).copied().unwrap_or(0);
        Self {
            owned: inputs.owned,
            share_bp: inputs.share_bp,
            legion: core::array::from_fn(|level| first(&inputs.legion, level)),
            dwellings: core::array::from_fn(|index| first(&inputs.dwellings, index)),
        }
    }
}

/// The facts of `town`'s screen as `player` sees them now (TWN-VEW-008; E09 T90a, design §168.1,
/// §168.2): `None` for a town the game does not have, and unless `player` owns the town or plays
/// the ally's hero that is its visitor (the town screen's viewers, TWN-VEW-004's buildings rule:
/// `command::access`). In its turn or not, as [`GameState::town_offer`]; a pure function of the
/// state: nothing is drawn, kept or told.
// rule: TWN-VEW-008, TWN-SHY-001, TWN-GRO-001
#[must_use]
pub fn town_screen(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    town: TownId,
) -> Option<TownScreenView> {
    let record = state.towns().get(town)?;
    access(state, town, player).ok()?;
    let (part, core, adventure) = (rules.towns(), rules.core(), state.adventure());
    let engine = inputs_of(state, rules, town);
    let growth = core::array::from_fn(|at| h3_towns::growth(record, part, core, at, &engine));
    let inputs = GrowthInputs::of(&engine);
    // rule: TWN-SHY-001
    let ship = h3_towns::check_boat(record, part).is_ok()
        && adventure.map().town_boat_spot(town).is_some()
        && adventure.free_town_boat_spot(town).is_none();
    Some(TownScreenView {
        ship,
        growth,
        inputs,
    })
}
