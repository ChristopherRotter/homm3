//! The market at a town in the game (TWN-MKT-001 to -005; E09 T58a1, the town epic's design note
//! §103 to §107, decision 209; survey `E09-trades.md` §2, §3.3): `TownCommand::Market` opens E08's
//! market decision with the town as its place (GAM-DEC-011 amended), its hero the town's; every
//! answer and view of that decision reads the town's window as [`window`] resolves it (the
//! screens the town's buildings and the window's hero allow, the trader's count of Marketplaces),
//! the adventure's checks (`h3_adventure`'s `state/markets.rs`) the rest: E08's trades, transfer
//! and creature sale at the trader's count (TWN-MKT-003), the Artifact Merchants' stock for the
//! purchase (TWN-MKT-004, `AdventureState::merchants_stock`) and since E09 T58b the window's
//! hero's artifacts for the sale (TWN-MKT-005). Since E09 T89b2 the window's trader
//! ([`trader`]): a computer player's trades and merchants' purchases at the original computer's
//! own lot, gain and price (TWN-MKT-006, `TWN-QUIRK-38`). Since MCL-Q315 the merchants' screens
//! told on any turn with the town screen's facts ([`merchants`]).

use alloc::vec::Vec;

use h3_adventure::{
    ArtifactSaleOffer, HeroOnMap, MarketError, MarketParams, MarketPlace, MarketScreen,
    MarketVisit, MarketWindow, StockEntry, Trader,
};
use h3_content::{ORIGINAL_COMPUTER_SLIPS, VISITOR_ONLY_TRADES};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_towns::{TownCommandError, TownMarket};

use super::command::{Access, access};
use super::guild::heroes;
use crate::command::{GameCommandError, Sink};
use crate::{GameRuleset, GameState};

/// A town window's screens by what it offers beside the trades and the transfer (the original's
/// screens 0 to 4 in its order; survey §2.2): indexed by the merchants' purchase and sale (screens
/// 2 and 3, since E09 T58b the sale too, TWN-MKT-005) plus twice the Freelancer's Guild's sale.
const SCREENS: [&[MarketScreen]; 4] = [
    &[MarketScreen::Trade, MarketScreen::Transfer],
    &[
        MarketScreen::Trade,
        MarketScreen::Transfer,
        MarketScreen::Buy,
        MarketScreen::SellArtifact,
    ],
    &[
        MarketScreen::Trade,
        MarketScreen::Transfer,
        MarketScreen::Sell,
    ],
    &[
        MarketScreen::Trade,
        MarketScreen::Transfer,
        MarketScreen::Buy,
        MarketScreen::SellArtifact,
        MarketScreen::Sell,
    ],
];

/// Opens `player`'s market window at `town` (TWN-MKT-002; E09 T58a1, design §104, decision 209,
/// as `Recruit` opens the hire dialog), `player`'s turn without an open decision checked by
/// `GameState::check_ready`, in this order, each refusal changing nothing:
///
/// 1. the town in the store of towns, else [`TownCommandError::UnknownTown`];
/// 2. its owner `player` or, since E10 T3c2, an ally's visit (`command::access`: the owner
///    `player`'s ally and the town's visitor `player`'s hero), else
///    [`TownCommandError::NotOwner`];
/// 3. the window's hero (at an own town [`window_hero`], at an ally's visit the visitor), then
///    [`h3_towns::check_market`]'s tests with it: a Marketplace standing, or the Artifact
///    Merchants or the Freelancer's Guild with a hero, else [`TownCommandError::NoMarket`] or
///    [`TownCommandError::NoVisitor`];
/// 4. at an ally's visit the Artifact Merchants or the Freelancer's Guild standing, else
///    [`TownCommandError::NoMarket`] (E10 T3c2, E10's design note §7; survey `E09-trades.md`
///    §2.2: the Marketplace's own click tests the owner, 0x5D388A, the merchants' and the guild's
///    entries none, and their window reaches the trades and the transfer too).
///
/// Then the window is `player`'s open decision (`GameState::open_market`, `MarketOpened` to it),
/// its place the town, its hero the window's (none possible at an own town), at any treasury and
/// army (the original's window opens and disables what it cannot trade); its trades are an own
/// town's window's with that hero, at `player`'s count ([`count`]) and treasury. No movement
/// points, no mark: any number a turn.
///
/// # Errors
///
/// [`GameCommandError::Town`] with the refusal.
// rule: TWN-MKT-002, GAM-DEC-011, TWN-VEW-005
pub(crate) fn open<S: Sink>(
    state: &mut GameState,
    rules: &GameRuleset,
    player: PlayerId,
    town: TownId,
    sink: &mut S,
) -> Result<(), GameCommandError> {
    let visit = visit_at(state, rules, (town, player)).map_err(GameCommandError::Town)?;
    state.open_market(player, visit, sink);
    Ok(())
}

/// The window `player`'s `TownCommand::Market` opens at `town` ([`open`]'s steps 1 to 4), the turn
/// not asked: one derivation with [`merchants`] (MCL-Q315).
fn visit_at(
    state: &GameState,
    rules: &GameRuleset,
    (town, player): (TownId, PlayerId),
) -> Result<MarketVisit, TownCommandError> {
    let record = state
        .towns()
        .get(town)
        .ok_or(TownCommandError::UnknownTown)?;
    let access = access(state, town, player)?;
    let hero = match access {
        Access::Own => window_hero(state, rules, (town, player)),
        Access::Visit(visitor) => Some(visitor),
    };
    let offer = h3_towns::check_market(record, rules.towns(), hero.is_some())?;
    // E10 T3c2: an ally's Marketplace alone opens nothing to a visitor.
    if access != Access::Own && !(offer.merchants || offer.freelancers) {
        return Err(TownCommandError::NoMarket);
    }
    Ok(MarketVisit {
        hero,
        place: MarketPlace::Town(town),
    })
}

/// What a town's Artifact Merchants show the asking player's hero there (TWN-VEW-008, TWN-MKT-004,
/// -005; MCL-Q315 (a)): the merchants' two screens of the market window its `TownCommand::Market`
/// opens in its turn ([`crate::MarketView`]'s `offers`), told on any turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MerchantsView {
    /// The window's hero: the visitor (with `TWN-QUIRK-15`'s flag off the garrison hero without
    /// one).
    pub hero: HeroId,
    /// The stock, each entry's artifact (none once bought) and price per resource.
    pub stock: Vec<StockEntry>,
    /// Each place of the hero's that sells, its artifact and price per resource.
    pub artifacts: Vec<ArtifactSaleOffer>,
}

/// The Artifact Merchants of `town` as `player`'s window there shows them (MCL-Q315 (a)): the
/// offers of the window [`open`] would open ([`visit_at`], `GameState::market_view`: the decision's
/// own view) where it has the merchants' screens; none where it would open none but for the turn,
/// and none for a window without them.
// rule: TWN-VEW-008, TWN-MKT-002, TWN-MKT-004, TWN-MKT-005
pub(super) fn merchants(
    state: &GameState,
    rules: &GameRuleset,
    (town, player): (TownId, PlayerId),
) -> Option<MerchantsView> {
    let visit = visit_at(state, rules, (town, player)).ok()?;
    let offers = state.market_view(rules, player, &visit).offers;
    let hero = (visit.hero).filter(|_| offers.screens.contains(&MarketScreen::Buy));
    hero.map(|hero| MerchantsView {
        hero,
        stock: offers.stock,
        artifacts: offers.artifacts,
    })
}

/// The window's hero at `player`'s `town` (TWN-MKT-002; design §101 call 2, ADR-0028 point 6, T-28,
/// `TWN-QUIRK-15`): the town's visitor when it is `player`'s; with the flag
/// `quirk.town.visitor_only_trades` off (`strict-fixed`) the town's garrison hero when no visitor
/// of `player`'s stands there (the original's merchants and guild serve the visitor alone, batch
/// TWN-6's TWN-6-5; its spell book, University, Transformer and Grail take the garrison hero);
/// none else (a Marketplace's window opens without one). An ally's visitor is never it (E10
/// decision 24, E10's design note §7: the original's service of any visitor is fixed, no flag).
// rule: TWN-MKT-002
pub(super) fn window_hero(
    state: &GameState,
    rules: &GameRuleset,
    (town, player): (TownId, PlayerId),
) -> Option<HeroId> {
    hero_of(rules, player, heroes(state, town))
}

/// [`window_hero`] of the town's visitor and garrison hero, each with its owner (the adventure's
/// records, `guild::heroes`; the listing's from the town's entrance, [`listed`]; since E09 T59a
/// also the Blacksmith's and the Ballista Yard's hero, TWN-SMT-001, `smith`).
pub(super) fn hero_of(
    rules: &GameRuleset,
    player: PlayerId,
    [visitor, garrison]: [Option<(HeroId, PlayerId)>; 2],
) -> Option<HeroId> {
    let own = |hero: Option<(HeroId, PlayerId)>| {
        hero.filter(|&(_, owner)| owner == player)
            .map(|(hero, _)| hero)
    };
    // E10 decision 24: an ally's visitor at an own town is never the window's hero.
    let visitor = own(visitor);
    if rules.core().quirks().is_enabled(VISITOR_ONLY_TRADES) {
        visitor
    } else {
        visitor.or_else(|| own(garrison))
    }
}

/// Whether [`crate::legal_commands`] lists `player`'s `TownCommand::Market` at its own `town`
/// (TWN-MKT-002; E09 T58a2, design §104, §115, ADR-0017 point 6; `town::offer::legal_builds`
/// asks it in `player`'s turn without a decision): the window [`open`] would open
/// ([`h3_towns::check_market`] with the window's hero, [`hero_of`] of the town's visitor and
/// garrison hero as the listing found them, read only where the merchants or the guild stand: a
/// Marketplace's window alone offers the same with a hero or without) offers an answer the listing
/// gives inside it: a trade whose lot the treasury pays at every count
/// (`MarketParams::cheapest_at_every_count`, no count needed), else at `player`'s count
/// (`GameState::offers_an_answer`: such a trade, else a sale, a purchase or since E09 T58b an
/// artifact's sale). `counted` is that
/// count of Marketplaces ([`count`]), computed at the listing's first window that needs it and
/// kept for the rest (one walk over the player's towns a listing at most). Since E10 T3c2 at an
/// ally's visit too (`visit`, `town::offer::legal_builds`' allies' towns): only where the
/// merchants or the guild stand ([`open`]'s fourth test), the visitor the window's hero.
// rule: TWN-MKT-002
pub(crate) fn listed(
    state: &GameState,
    rules: &GameRuleset,
    (town, player, visit): (TownId, PlayerId, bool),
    (visitor, garrison): (Option<&HeroOnMap>, Option<&HeroOnMap>),
    counted: &mut Option<u8>,
) -> bool {
    // The town's market buildings first, as if a hero stood there (a town without one lists
    // none, whoever stands there; a town the store lacks neither: no game holds one).
    let market = |hero: bool| {
        let record = state.towns().get(town);
        record.and_then(|record| h3_towns::check_market(record, rules.towns(), hero).ok())
    };
    let Some(with) = market(true) else {
        return false;
    };
    // Only the merchants' and the guild's screens read the window's hero: a Marketplace's
    // window alone offers the same without one.
    let reads = with.merchants || with.freelancers;
    // E10 T3c2: an ally's Marketplace alone opens nothing to a visitor.
    if visit && !reads {
        return false;
    }
    let heroes = [visitor, garrison].map(|on| on.map(|on| (on.id, on.owner)));
    let hero = reads.then(|| hero_of(rules, player, heroes)).flatten();
    let offer = if reads && hero.is_none() {
        market(false)
    } else {
        Some(with)
    };
    let Some(offer) = offer else {
        return false;
    };
    // A trade's lot the treasury pays at every count: listed without the count (every town's
    // window shows the trades). E09 T89b2: the trader's lots.
    let trader = trader(state, rules, player);
    let pays = |rates: &MarketParams, give| rates.trader_cheapest_at_every_count(trader, give);
    if state.pays_a_lot(rules, player, pays) {
        return true;
    }
    let count = *counted.get_or_insert_with(|| count(state, rules, player));
    let window = MarketWindow {
        visit: MarketVisit {
            hero,
            place: MarketPlace::Town(town),
        },
        screens: screens(offer),
        count,
        trader,
    };
    state.offers_an_answer(rules, player, &window)
}

/// The screens of a town's window offering `offer` ([`SCREENS`]' order).
fn screens(offer: TownMarket) -> &'static [MarketScreen] {
    SCREENS[usize::from(offer.merchants) + 2 * usize::from(offer.freelancers)]
}

/// The window of `player`'s open market `visit` at `town` (TWN-MKT-001 to -005; design §103,
/// §104): the screens [`h3_towns::check_market`] allows with the visit's hero (the trades and the
/// transfer, with a hero the merchants' purchase and sale and the guild's sale where their
/// building stands; [`SCREENS`]' order), the trader's count ([`count`]) and since E09 T89b2 the
/// trader ([`trader`], TWN-MKT-006). The town cannot
/// change while the window is open (a decision refuses every other command), so
/// [`MarketError::Visit`] for a town the store lost or a window it no longer opens is defensive
/// only.
// rule: TWN-MKT-001, TWN-MKT-002, TWN-MKT-006
pub(crate) fn window<'r>(
    state: &GameState,
    rules: &'r GameRuleset,
    player: PlayerId,
    (town, visit): (TownId, &MarketVisit),
) -> Result<MarketWindow<'r>, MarketError> {
    state
        .towns()
        .get(town)
        .and_then(|record| h3_towns::check_market(record, rules.towns(), visit.hero.is_some()).ok())
        .map(|offer| MarketWindow {
            visit: *visit,
            screens: screens(offer),
            count: count(state, rules, player),
            trader: trader(state, rules, player),
        })
        .ok_or(MarketError::Visit)
}

/// Who `player` trades as at a town's window (TWN-MKT-006; E09 T89b2, design §165): the original
/// computer ([`Trader::Computer`]: its lot, its gain on a sale for the cost resource, its
/// merchants' price; `TWN-QUIRK-38`) when `player`'s setup is not human ([`GameState::human`])
/// and AI-QUIRK-1's `quirk.computer.original_ai_slips` is on (`faithful`; decision 323: no flag of
/// its own); else the human ([`Trader::Human`], ADV-MKT-002). Read at every window and listing,
/// never kept: the trades are the town's window's only. Since E12 T41 a Black Market's window has it
/// too (`GameState::market_window`, ADV-MKT-007, `ADV-QUIRK-92`); a Trading Post's stays the human's.
// rule: TWN-MKT-006
pub(crate) fn trader(state: &GameState, rules: &GameRuleset, player: PlayerId) -> Trader {
    let slips = || rules.core().quirks().is_enabled(ORIGINAL_COMPUTER_SLIPS);
    if state.human(player) == Some(false) && slips() {
        Trader::Computer
    } else {
        Trader::Human
    }
}

/// The Marketplaces `player` trades as (TWN-MKT-001; design §103, D-70, TD-29): its own towns with
/// a Marketplace ever built ([`h3_towns::marketplaces`], whoever owns the town traded at, a
/// capture moving a town's Marketplace to its new owner's count at once), at most the market
/// parameters' counts (10) and **at least 1** (E09 decision 203: a trader without one trades as
/// with one, so the merchants never give an artifact for nothing; T-19 fixed, `TWN-QUIRK-17`).
// rule: TWN-MKT-001
pub(crate) fn count(state: &GameState, rules: &GameRuleset, player: PlayerId) -> u8 {
    let adventure = state.adventure();
    let map = adventure.map();
    let own = map
        .towns()
        .iter()
        .filter(|&&index| adventure.owner(index) == Some(player))
        .filter_map(|&index| map.town_id(index));
    let counted = h3_towns::marketplaces(state.towns(), rules.towns(), own);
    let most = rules
        .adventure()
        .params()
        .market()
        .map_or(1, MarketParams::counts);
    u8::try_from(counted)
        .unwrap_or(u8::MAX)
        .clamp(1, most.max(1))
}
