//! The town screen's facts asked (TWN-VEW-008; E09 T90a, the town epic's design note §168.1,
//! §168.2, decision 327 (a); MCL-Q300, MCL-Q303): what the original's town screen draws beside
//! the town's view, computed at each ask, never kept or told: the ship at the Shipyard (the
//! original's `town_ship_update` 0x5BF210 at every `town_screen_load`) and the growth box's parts
//! (`town_dwelling_growth` 0x5BFB60 at every `RefreshScreen`), since E24 M7 R6 the upgrades its
//! creature dialogs offer (`creature_dialog` 0x4C6C50 with the town). A client asks at each load of its
//! town screen and after each command it sends from it; nothing it shows changes between (other
//! players act outside its turn).

use alloc::vec::Vec;

use h3_contracts::{PlayerId, TownId};
use h3_towns::Counts;

use super::command::access;
use super::growth::inputs_of;
use super::market::{MerchantsView, merchants};
use super::upgrade::{UpgradeOffer, offered};
use super::view::tells_buildings;
use crate::{GameRuleset, GameState};

/// What a town's screen shows beside its view (TWN-VEW-008; E09 T90a, design §168.1, §168.2):
/// the facts its owner (or since E24 M8 a player of its team) sees there and no view holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownScreenView {
    /// Whether the screen draws the ship (the original's building 20): a building of role
    /// `shipyard` standing and the town's spot taken (an empty boat on it, or any hero there,
    /// in a boat or by Water Walk; TWN-SHY-001's spot, [`h3_adventure::AdventureState::free_town_boat_spot`]
    /// none while the map gives the town a spot). Never stored (T-27, decision 207): at each ask
    /// it equals the original's at a load.
    pub ship: bool,
    /// Each creature index's growth a week as the town's cells show it ([`h3_towns::growth`] with
    /// the town's inputs; 0 at an index without its dwelling), by the part's
    /// [`h3_towns::TownRuleset::indexes`] (E09 T91e, design §169; SoD's 14).
    pub growth: Counts,
    /// The town's growth inputs (TWN-GRO-001): the owner's Statue share in basis points, the
    /// town's heroes' Legion by level, the owner's dwellings on the map by index; `owned` always
    /// set. The growth box's lines follow from them and the town (the Statue's is (g + the
    /// castle's) × `share_bp` ÷ 10 000, the Legion's `legion[level − 1]`, the dwellings'
    /// `dwellings[index]`, the Grail's the rest).
    pub inputs: GrowthInputs,
    /// The upgrades of the bars' stacks the asking player may give (E24 M7 R6; TWN-UPG-001), as
    /// `TownCommand::Upgrade` takes them in its turn: its own town's upper bar's and visitor's, at
    /// an ally's its visitor's alone; each with its price and whether its treasury holds it.
    pub upgrades: Vec<UpgradeOffer>,
    /// The Artifact Merchants as the asking player's market window there shows them (MCL-Q315
    /// (a)): the stock with its prices and what its hero sells there, on any turn; none where its
    /// `TownCommand::Market` would show no stock (no visitor of its, no merchants standing).
    pub merchants: Option<MerchantsView>,
}

/// A town's growth inputs as its screen lists them (TWN-GRO-001, TWN-VEW-008; E09 T90a): the
/// engine's [`h3_towns::GrowthInputs`] by the part's lengths (E09 T91e, design §169: the Legion
/// by [`h3_towns::TownRuleset::levels`], SoD's 7; the dwellings by
/// [`h3_towns::TownRuleset::indexes`], SoD's 14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GrowthInputs {
    /// Whether the town has an owner (the screen's: always).
    pub owned: bool,
    /// The owner's share a week more, in basis points of the base and the castle's.
    pub share_bp: u16,
    /// What each level grows more, from level 1 (the Legion's).
    pub legion: Counts,
    /// What each creature index grows more (the owner's dwellings on the map).
    pub dwellings: Counts,
}

impl GrowthInputs {
    /// The engine's `inputs` by `part`'s lengths.
    fn of(inputs: &h3_towns::GrowthInputs, part: &h3_towns::TownRuleset) -> Self {
        Self {
            owned: inputs.owned,
            share_bp: inputs.share_bp,
            legion: Counts::of(&inputs.legion, usize::from(part.levels())),
            dwellings: Counts::of(&inputs.dwellings, part.indexes()),
        }
    }
}

/// The facts of `town`'s screen as `player` sees them now (TWN-VEW-008; E09 T90a, design §168.1,
/// §168.2): `None` for a town the game does not have, and unless `player` owns the town or is of
/// its owner's team and sees the town (the town screen's viewers, TWN-VEW-004's buildings rule:
/// `view::tells_buildings`; at an ally's visit alone before E24 M8, MCL-Q195: the original opens
/// an ally's town from afar). In its turn or not, as [`GameState::town_offer`]; a pure function of
/// the state: nothing is drawn, kept or told. Every fact but the upgrades (E24 M7 R6) and the
/// merchants (MCL-Q315) is the town's, the same for every viewer; these two are the asking
/// player's bars' and hero's, so an ally without its hero there has none.
// rule: TWN-VEW-008, TWN-SHY-001, TWN-GRO-001, TWN-UPG-001, TWN-MKT-004
#[must_use]
pub fn town_screen(
    state: &GameState,
    rules: &GameRuleset,
    player: PlayerId,
    town: TownId,
) -> Option<TownScreenView> {
    let record = state.towns().get(town)?;
    let opens = access(state, town, player).is_ok() || tells_buildings(state, player, town);
    if !opens {
        return None;
    }
    let (part, core, adventure) = (rules.towns(), rules.core(), state.adventure());
    let engine = inputs_of(state, rules, town);
    let growth = Counts::from_fn(part.indexes(), |at| {
        h3_towns::growth(record, part, core, at, &engine)
    });
    let inputs = GrowthInputs::of(&engine, part);
    // rule: TWN-SHY-001
    let ship = h3_towns::check_boat(record, part).is_ok()
        && adventure.map().town_boat_spot(town).is_some()
        && adventure.free_town_boat_spot(town).is_none();
    Some(TownScreenView {
        ship,
        growth,
        inputs,
        upgrades: offered(state, rules, player, (town, record)),
        merchants: merchants(state, rules, (town, player)),
    })
}
