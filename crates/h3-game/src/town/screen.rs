//! The town screen's facts asked (TWN-VEW-008; E09 T90a, the town epic's design note §168.1,
//! §168.2, decision 327 (a); MCL-Q300, MCL-Q303): what the original's town screen draws beside
//! the town's view, computed at each ask, never kept or told: the ship at the Shipyard (the
//! original's `town_ship_update` 0x5BF210 at every `town_screen_load`) and the growth box's parts
//! (`town_dwelling_growth` 0x5BFB60 at every `RefreshScreen`), since E24 M7 R6 the upgrades its
//! creature dialogs offer (`creature_dialog` 0x4C6C50 with the town), since E24 M7 T9 the heroes
//! of an ally there, as the bars and their dialogs show them (TWN-VEW-009). A client asks at each
//! load of its town screen and after each command it sends from it; nothing it shows changes
//! between (other players act outside its turn).

use alloc::sync::Arc;
use alloc::vec::Vec;

use h3_adventure::HeroOnMap;
use h3_content::{Formation, HeroTypeId};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_heroes::HeroDetails;
use h3_towns::{Counts, Town};

use super::command::{Access, access};
use super::growth::inputs_of;
use super::market::{MerchantsView, merchants};
use super::upgrade::{UpgradeOffer, offered};
use crate::facts::{hero_facts_of, player_alliance};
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
    /// Another player's heroes at the town, an ally's of the asking player, as the bars and their
    /// dialogs show them (TWN-VEW-009; E24 M7 T9): the garrison hero, then the visitor; none of the
    /// asking player's own, which its view holds whole.
    pub allies: Vec<AllyHeroView>,
}

/// An ally's hero at a town whose screen the asking player may open, as the original's town screen
/// shows it (TWN-VEW-009; E24 M7 T9): told with the town's screen, at the ask alone, while the hero
/// stands there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllyHeroView {
    /// The hero.
    pub id: HeroId,
    /// Its hero type: its name, class and portrait.
    pub hero_type: HeroTypeId,
    /// Its facts as its owner has them (GAM-HER-004, [`crate::hero_facts_of`]): its stacks'
    /// dialogs'.
    pub facts: HeroFacts,
    /// Whether its owner's Angelic Alliance joins its army's factions (its stacks' dialogs' morale).
    pub alliance: bool,
    /// Its army by slot, exact, as the town's bar shows it.
    pub army: Vec<ArmyStack>,
    /// Whether the town's Mage Guild offers it a spell book for the asking player's gold
    /// (TWN-GLD-007: the visitor of its own town without one, the guild standing).
    pub book: bool,
    /// What its hero screen shows beside: an ally's garrison hero's, whose portrait opens it; none
    /// for a visitor, whose portrait the original only selects unless it is the viewing player's.
    pub screen: Option<AllyScreenView>,
}

/// What the hero screen of an ally's garrison hero shows beside its facts and army (TWN-VEW-009).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AllyScreenView {
    /// Its details. The levels last offered (HER-LVL-004) are no screen's: `h3-protocol` tells
    /// none of them, nor the base primary skills ([`HeroFacts::primary`]'s show) nor the spells
    /// (the book's own question, [`GameState::book_spells`]).
    pub details: Arc<HeroDetails>,
    /// Its battle formation.
    pub formation: Formation,
    /// Its tactics flag.
    pub tactics: bool,
}

/// The garrison hero of `player`'s ally in `town`, its owner's own, visited by a hero of
/// `player`'s ([`Access::Visit`]): its portrait opens its hero screen for the visitor's player.
fn held_ally(state: &GameState, player: PlayerId, town: TownId) -> Option<&HeroOnMap> {
    let visit = matches!(access(state, town, player), Ok(Access::Visit(_)));
    state.adventure().town_hero(town).filter(|_| visit)
}

/// The visitor of `player`'s own `town` that is its ally's.
fn visiting_ally(state: &GameState, player: PlayerId, town: TownId) -> Option<&HeroOnMap> {
    let own = matches!(access(state, town, player), Ok(Access::Own));
    let adventure = state.adventure();
    let visitor = adventure.town_visitor(town).filter(|_| own)?;
    let on = adventure.hero(visitor)?;
    (on.owner != player && adventure.allied(on.owner, player)).then_some(on)
}

/// The ally's hero `hero` where a town's screen opens its hero screen for `player` (TWN-VEW-009,
/// [`AllyHeroView::screen`]): its spell book is opened from it (GAM-SPL-002).
// rule: TWN-VEW-009
pub(crate) fn shown_ally(state: &GameState, player: PlayerId, hero: HeroId) -> Option<&HeroOnMap> {
    (0..state.towns().len())
        .filter_map(|town| u16::try_from(town).ok())
        .filter_map(|town| held_ally(state, player, TownId::new(town)))
        .find(|on| on.id == hero)
}

/// The ally's heroes at `player`'s screen of `town` ([`held_ally`], then [`visiting_ally`]).
// rule: TWN-VEW-009
fn allies(
    state: &GameState,
    rules: &GameRuleset,
    (player, town, record): (PlayerId, TownId, &Town),
) -> Vec<AllyHeroView> {
    let held = held_ally(state, player, town).map(|on| (on, true));
    let visitor = visiting_ally(state, player, town).map(|on| (on, false));
    let sold = h3_towns::check_spell_book(record, rules.towns()).is_ok()
        && h3_heroes::spell_book(rules.core()).is_some();
    held.into_iter()
        .chain(visitor)
        .filter_map(|(on, whole)| {
            // Every hero on the map or in a garrison has its details in the store (GAM-HER-001).
            let details = state.heroes().get(usize::from(on.id.raw()))?;
            Some(AllyHeroView {
                id: on.id,
                hero_type: details.hero_type,
                facts: hero_facts_of(state, rules, on.id)?,
                alliance: player_alliance(state, on.owner),
                army: on.army.clone(),
                // rule: TWN-GLD-007
                book: !whole && sold && !h3_heroes::wears_spell_book(details, rules.core()),
                screen: whole.then(|| AllyScreenView {
                    details: Arc::clone(details),
                    formation: on.formation,
                    tactics: on.tactics,
                }),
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
        allies: allies(state, rules, (player, town, record)),
    })
}
