//! The town screen's facts asked (TWN-VEW-008; E09 T90a, the town epic's design note §168.1,
//! §168.2, decision 327 (a); MCL-Q300, MCL-Q303): what the original's town screen draws beside
//! the town's view, computed at each ask, never kept or told: the ship at the Shipyard (the
//! original's `town_ship_update` 0x5BF210 at every `town_screen_load`) and the growth box's parts
//! (`town_dwelling_growth` 0x5BFB60 at every `RefreshScreen`), since E24 M7 R6 the upgrades its
//! creature dialogs offer (`creature_dialog` 0x4C6C50 with the town), since E24 M7 T9 the hero
//! screens of an ally's heroes there (TWN-VEW-009: `hero_screen_show` 0x4E1800 from the bars'
//! portraits, whoever's hero stands there). A client asks at each load of its town screen and after
//! each command it sends from it; nothing it shows changes between (other players act outside its
//! turn).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_adventure::HeroOnMap;
use h3_content::Formation;
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_towns::Counts;

use super::command::access;
use super::growth::inputs_of;
use super::market::{MerchantsView, merchants};
use super::upgrade::{UpgradeOffer, offered};
use crate::facts::hero_facts_of;
use crate::{GameRuleset, GameState, HeroFacts};

/// What a town's screen shows beside its view (TWN-VEW-008; E09 T90a, design §168.1, §168.2):
/// the facts its owner (or an ally's visiting player) sees there and no view holds.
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
    /// Another player's heroes at the town, an ally's of the asking player, as their hero screens
    /// show them (TWN-VEW-009; E24 M7 T9): the garrison hero, then the visitor; none of the asking
    /// player's own, which its view holds whole.
    pub allies: Vec<AllyHeroView>,
}

/// An ally's hero at a town whose screen the asking player may open, as the original's hero screen
/// shows it from its portrait (TWN-VEW-009; E24 M7 T9): told with the town's screen, at the ask
/// alone, while the hero stands there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllyHeroView {
    /// The hero.
    pub id: HeroId,
    /// Its details. The levels last offered (HER-LVL-004) are no screen's: `h3-protocol` tells
    /// none of them, nor the base primary skills ([`HeroFacts::primary`]'s show) nor the spells
    /// (the book's own question, [`GameState::book_spells`]).
    pub details: Arc<HeroDetails>,
    /// Its facts as its owner has them (GAM-HER-004, [`crate::hero_facts_of`]).
    pub facts: HeroFacts,
    /// Its army by slot, exact, as the town's bar shows it.
    pub army: Vec<ArmyStack>,
    /// Its battle formation.
    pub formation: Formation,
    /// Its tactics flag.
    pub tactics: bool,
}

/// The heroes of `player`'s allies at `town`, the garrison hero, then the visitor (the bars'
/// order), where `player` may open its screen (`command::access`): in its own town its ally's
/// visitor, in an ally's, visited by a hero of its, the garrison hero.
fn allies_at(
    state: &GameState,
    player: PlayerId,
    town: TownId,
) -> impl Iterator<Item = &HeroOnMap> {
    let adventure = state.adventure();
    let open = access(state, town, player).is_ok();
    let visitor = adventure.town_visitor(town);
    [
        adventure.town_hero(town),
        visitor.and_then(|hero| adventure.hero(hero)),
    ]
    .into_iter()
    .flatten()
    .filter(move |on| open && on.owner != player && adventure.allied(on.owner, player))
}

/// The ally's hero `hero` where a town's screen shows it to `player` (TWN-VEW-009,
/// [`TownScreenView::allies`]): its spell book is opened from that screen (GAM-SPL-002).
// rule: TWN-VEW-009
pub(crate) fn shown_ally(state: &GameState, player: PlayerId, hero: HeroId) -> Option<&HeroOnMap> {
    (0..state.towns().len())
        .filter_map(|town| u16::try_from(town).ok())
        .flat_map(|town| allies_at(state, player, TownId::new(town)))
        .find(|on| on.id == hero)
}

/// The heroes of [`allies_at`] as their screens show them.
// rule: TWN-VEW-009
fn allies(
    state: &GameState,
    rules: &GameRuleset,
    (player, town): (PlayerId, TownId),
) -> Vec<AllyHeroView> {
    allies_at(state, player, town)
        .filter_map(|on| {
            Some(AllyHeroView {
                id: on.id,
                details: Arc::clone(state.heroes().get(usize::from(on.id.raw()))?),
                facts: hero_facts_of(state, rules, on.id)?,
                army: on.army.clone(),
                formation: on.formation,
                tactics: on.tactics,
            })
        })
        .collect()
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
/// §168.2): `None` for a town the game does not have, and unless `player` owns the town or plays
/// the ally's hero that is its visitor (the town screen's viewers, TWN-VEW-004's buildings rule:
/// `command::access`). In its turn or not, as [`GameState::town_offer`]; a pure function of the
/// state: nothing is drawn, kept or told. Every fact but the upgrades (E24 M7 R6), the
/// merchants (MCL-Q315) and the allies' heroes (E24 M7 T9) is the town's, the same for both
/// viewers.
// rule: TWN-VEW-008, TWN-SHY-001, TWN-GRO-001, TWN-UPG-001, TWN-MKT-004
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
        allies: allies(state, rules, (player, town)),
    })
}
