//! The market window (E24 M6 T6d1, `docs/epics/E24-design-m6.md` §6.37: `market_window_run`
//! 0x5EA130, which `h3_ui::market` draws and runs): what it shows of the engine's open market
//! (`Decision::Market`, GAM-DEC-011; [`of`]: the title by its place, the screens' buttons by the
//! view's screens, the treasury, each pair's lot, the transfer's recipients by their colours, its
//! texts through the catalogue) and the window open ([`open`], at the window's place in the
//! viewing player's colours). Drawn so far: screens 0 and 1 ([`drawn`]: a window whose screens
//! are all built, a Trading Post's), since E24 M6 T6d2 screen 4 (a Freelancer's Guild's, §6.38:
//! the hero's army by its creatures' original numbers, the lots by slot, the guild's title, the
//! hero's creatures' header, the sales' offers), since E24 M6 T6d3a screen 2 (a Black Market's,
//! §6.39: the stock by its artifacts' numbers, each entry's price per resource, the title by the
//! place, the purchases' offers, the entries' names) and since E24 M6 T6d3b screen 3 (a town's
//! artifacts sold, §6.40: the hero's worn artifacts by the original's positions ([`Sale`]: the
//! engine's position of each), its backpack, each artifact's price per resource, the offers, the
//! names, the hero's artifacts' header; hosted by M7's town screen).
//!
//! The window's answers are the engine's: [`Open`] runs it, each input answering what its host
//! does next ([`Answer`]):
//!
//! - **Trade** on screen 0: the engine's `MarketAnswer::Trade` of the pair's lots (the bar's
//!   amount: the original's slider counts the wanted units when a lot gives one and the given
//!   units when it takes one, a lot either way); on screen 1 its `Transfer` of the amount to the
//!   recipient; on screen 4 its `Sell` of the slot's lots for the resource (the slider counts
//!   creatures when a lot is one creature and units when it is several: a lot either way); on
//!   screen 2 its `Buy` of the entry in the resource (one artifact, the price held); on screen 3
//!   its `SellArtifact` of the place (a worn position by the engine's position, a backpack's
//!   index) for the resource. The host sends it and gives the window the engine's view after it
//!   ([`Open::after`]): the picks cleared, the treasury, the army, the stock and the hero's
//!   artifacts the view tells (a slot sold whole empty, an entry bought sold, an artifact sold
//!   gone), the trader's bargain; a refused answer the view as it is, the picks kept
//!   ([`Open::refused`]: MCL-Q227, the engine's purchase refused for a hero without room).
//! - **A war machine or the book pressed on screen 3** ([`Answer::Told`]): GENRLTXT 22 in an OK
//!   box over the window, modal (`message_box` 0x4F6570 from 0x5EE572): the host lays it out
//!   (`crate::hero::Told::plain`, centred) and gives it back ([`Open::tell`]); its OK or Enter
//!   closes it (Escape presses a box's Cancel alone, and it has none).
//! - **A right press on screen 4's slot** ([`Open::right_press`]: [`Held::Creature`]): the host
//!   holds the map's creature dialog of the hero's stack over the window while the button is
//!   (`creature_dialog` 0x4C6C50 at (119, 20) without Dismiss: `crate::creature::open` unmodal;
//!   [`Open::hold`]), its release drops it; **on screen 2's entry** ([`Held::Artifact`]) the
//!   artifact's box (`artifact_box` 0x4D9A00: `crate::hero::artifact_box`, a popup at y 28)
//!   the same way, **on screen 3's place** (the book's none) the artifact the place names with
//!   its scroll's spell.
//! - **OK** (Enter, Escape): the engine's `MarketAnswer::Leave`: the decision closed, the window
//!   with it. **Left and Right** screen 3's backpack's arrows.
//! - **The rates and the most are the engine's:** the labels and the amounts lay out the view's
//!   lots (no price computed here); the bar's most is the treasury over a lot's given count, on
//!   screen 4 the stack's count (less one for the army's lone stack) over the lot's creatures, the
//!   range the engine checks again (ADV-MKT-003, -004, -005).
//! - **Over a town's screen** (E24 M7 T6e3, design-m7 §7.73): [`open_at`] opens it on the screen
//!   the clicked building's entry does (`market_screen` 0x6AAAA4), with the original's test of the
//!   button to the merchants (screens 0 and 1: 0x5EAAE1, 0x5EB2D3: a Tower's and a Dungeon's
//!   alone; in the client's profile a Conflux's too: MCL-Q314 (b)); on another player's turn the
//!   Freelancer's Guild's and (MCL-Q315 (a)) the Artifact Merchants' are laid out from the view and
//!   the engine's told stock with no engine's decision ([`waiting`], [`open_waiting`]: MCL-Q103
//!   (a)), its Trade disabled on every screen, its OK the host's close.
//! - **The press sample** (`h3_ui::press`): Trade's, Max's, the screens' buttons' and OK's
//!   ([`Open::sounds`]); none for a disabled one, a pick or the bar.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_game::GameRuleset;
use h3_kernel::Handle;
use h3_protocol::wire::game::{
    Answer as WireAnswer, Artifact, ArtifactPlace, Decision, GameCommand, GameObservation,
    Lot as WireLot, MarketAnswer, MarketScreen, MarketSeen, MarketWindow, Merchants, ResourceLot,
    SaleLots, TradeLot,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, LEFT, RETURN, RIGHT, Scan};
use h3_ui::market::{self as ui, Hints, Lot, Market, MarketLayout, Place, Screen, Stack, Texts};
use h3_ui::message::{self, Key, MessageBox, NO, Outcome, YES};
use h3_ui::text::{Args, Catalogue};

use crate::creature::{At, Whose};

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 50] = [
    TITLE_TOWN,
    TITLE_POST,
    OFFER,
    UNITS,
    UNIT,
    BARGAIN,
    WELCOME,
    NONE,
    GIFT,
    MORE,
    GIVE_AWAY,
    AVAILABLE,
    PLAYERS,
    PLAYER,
    KINGDOM,
    HINT_TRADE,
    HINT_MAX,
    HINT_TRANSFER,
    HINT_ARTIFACTS,
    HINT_CREATURES,
    HINT_EXIT,
    GIFT_TRADE,
    GIFT_MAX,
    GIFT_RESOURCES,
    GIFT_ARTIFACTS,
    GIFT_EXIT,
    TITLE_GUILD,
    SALE,
    CREATURES,
    SALE_TRADE,
    SALE_MAX,
    SALE_RESOURCES,
    SALE_TRANSFER,
    SALE_EXIT,
    TITLE_BLACK,
    TITLE_MERCHANTS,
    PURCHASE,
    BUY_TRADE,
    BUY_RESOURCES,
    BUY_TRANSFER,
    BUY_SALE,
    BUY_EXIT,
    SALE_OFFER,
    HERO_ARTIFACTS,
    UNTRADABLE,
    SELL_TRADE,
    SELL_RESOURCES,
    SELL_TRANSFER,
    SELL_ARTIFACTS,
    SELL_EXIT,
];
const TITLE_TOWN: &str = "map.market.title.town";
const TITLE_POST: &str = "map.market.title.post";
const OFFER: &str = "map.market.offer";
const UNITS: &str = "map.market.units";
const UNIT: &str = "map.market.unit";
const BARGAIN: &str = "map.market.bargain";
const WELCOME: &str = "map.market.welcome";
const NONE: &str = "map.market.none";
const GIFT: &str = "map.market.gift";
const MORE: &str = "map.market.more";
const GIVE_AWAY: &str = "map.market.give-away";
const AVAILABLE: &str = "map.market.available";
const PLAYERS: &str = "map.market.players";
const PLAYER: &str = "map.market.player";
const KINGDOM: &str = "map.market.kingdom";
const HINT_TRADE: &str = "map.market.hint.trade";
const HINT_MAX: &str = "map.market.hint.max";
const HINT_TRANSFER: &str = "map.market.hint.transfer";
const HINT_ARTIFACTS: &str = "map.market.hint.artifacts";
const HINT_CREATURES: &str = "map.market.hint.creatures";
const HINT_EXIT: &str = "map.market.hint.exit";
const GIFT_TRADE: &str = "map.market.gift-hint.trade";
const GIFT_MAX: &str = "map.market.gift-hint.max";
const GIFT_RESOURCES: &str = "map.market.gift-hint.resources";
const GIFT_ARTIFACTS: &str = "map.market.gift-hint.artifacts";
const GIFT_EXIT: &str = "map.market.gift-hint.exit";
const TITLE_GUILD: &str = "map.market.title.guild";
const SALE: &str = "map.market.sale";
const CREATURES: &str = "map.market.creatures";
const SALE_TRADE: &str = "map.market.sale-hint.trade";
const SALE_MAX: &str = "map.market.sale-hint.max";
const SALE_RESOURCES: &str = "map.market.sale-hint.resources";
const SALE_TRANSFER: &str = "map.market.sale-hint.transfer";
const SALE_EXIT: &str = "map.market.sale-hint.exit";
const TITLE_BLACK: &str = "map.market.title.black";
const TITLE_MERCHANTS: &str = "map.market.title.merchants";
const PURCHASE: &str = "map.market.purchase";
const BUY_TRADE: &str = "map.market.buy-hint.trade";
const BUY_RESOURCES: &str = "map.market.buy-hint.resources";
const BUY_TRANSFER: &str = "map.market.buy-hint.transfer";
const BUY_SALE: &str = "map.market.buy-hint.sale";
const BUY_EXIT: &str = "map.market.buy-hint.exit";
const SALE_OFFER: &str = "map.market.sale-offer";
const HERO_ARTIFACTS: &str = "map.market.hero-artifacts";
const UNTRADABLE: &str = "map.market.untradable";
const SELL_TRADE: &str = "map.market.sell-hint.trade";
const SELL_RESOURCES: &str = "map.market.sell-hint.resources";
const SELL_TRANSFER: &str = "map.market.sell-hint.transfer";
const SELL_ARTIFACTS: &str = "map.market.sell-hint.artifacts";
const SELL_EXIT: &str = "map.market.sell-hint.exit";

/// The engine's open market in `view`.
#[must_use]
pub fn market(view: &GameObservation) -> Option<&MarketWindow> {
    match &view.decision {
        Some(Decision::Market { market }) => Some(market),
        _ => None,
    }
}

/// The window's screen of the engine's `screen`, none for a screen not built yet.
#[must_use]
pub const fn screen(screen: MarketScreen) -> Option<Screen> {
    match screen {
        MarketScreen::Trade => Some(Screen::Resources),
        MarketScreen::Transfer => Some(Screen::Transfer),
        MarketScreen::Sell => Some(Screen::Sell),
        MarketScreen::Buy => Some(Screen::Buy),
        MarketScreen::SellArtifact => Some(Screen::SellArtifact),
    }
}

/// The screen the client opens `window` on: its first (since E24 M6 T6d3b every screen is
/// built: a town's with its merchants too), none for a window of no screen.
#[must_use]
pub fn first_screen(window: &MarketWindow) -> Option<Screen> {
    window.screens.iter().find_map(|&s| screen(s))
}

/// Whether the client draws `window` ([`first_screen`]).
#[must_use]
pub fn drawn(window: &MarketWindow) -> bool {
    first_screen(window).is_some()
}

/// A count's unit word (0x5EA749: GENRLTXT 161 above 1, 162 else).
fn unit(texts: &Catalogue, count: u32) -> String {
    texts.text(if count > 1 { UNITS } else { UNIT }, &Args::new())
}

/// The viewer's treasury in `view`, by resource.
#[must_use]
pub fn treasury(view: &GameObservation) -> [u32; ui::RESOURCES] {
    core::array::from_fn(|r| view.treasury.get(r).copied().unwrap_or(0))
}

/// The original number of a creature by its handle (the battle's asset tables' `original`
/// through the game's manifest: `crate::creature::Sources`' tables), none for one they lack.
pub type Numbers<'a> = &'a dyn Fn(u16) -> Option<u16>;

/// The army of `window`'s hero in `view` by slot (screen 4), each stack's creature by its original
/// number (`numbers`); a stack whose creature has none left out.
#[must_use]
pub fn army(
    view: &GameObservation,
    window: &MarketWindow,
    numbers: Numbers<'_>,
) -> [Option<Stack>; ui::ARMY_SLOTS] {
    let mut army = [None; ui::ARMY_SLOTS];
    let stacks = window
        .hero
        .and_then(|hero| crate::creature::own_army(view, hero))
        .unwrap_or_default();
    for s in stacks {
        if let (Some(slot), Some(creature)) =
            (army.get_mut(usize::from(s.slot)), numbers(s.creature))
        {
            *slot = Some(Stack {
                creature,
                count: s.count,
            });
        }
    }
    army
}

/// The name of `window`'s hero in `view` (its look's own, else its type's), none without one.
fn hero_name(texts: &Catalogue, view: &GameObservation, window: &MarketWindow) -> String {
    let Some(info) = window
        .hero
        .and_then(|hero| view.heroes.iter().find(|h| h.id == hero))
    else {
        return String::new();
    };
    let look = view.hero_looks.of(info.id, info.hero_type);
    look.name
        .unwrap_or_else(|| texts.text(&format!("hero.{}", info.hero_type), &Args::new()))
}

/// Screen 4's texts of `window`'s hero's `army` (§6.38): each pair's offer (GENRLTXT 270: the
/// lot's units and their word, the resource's name, the lot's creatures and the creature's
/// singular for one, its plural for more) and each slot's plural (its hint).
fn sales_texts(
    texts: &Catalogue,
    army: &[Option<Stack>; ui::ARMY_SLOTS],
    sales: &BTreeMap<(usize, usize), Lot>,
    names: &[String; ui::RESOURCES],
) -> (BTreeMap<(usize, usize), String>, BTreeMap<usize, String>) {
    let plural = |n: u16| crate::creature::plural(texts, n);
    let singular = |n: u16| texts.text(&format!("creature.{n}"), &Args::new().count(1));
    let offers = (sales.iter())
        .filter_map(|(&(slot, r), lot)| {
            let creature = army.get(slot).copied().flatten()?.creature;
            let name = if lot.give > 1 {
                plural(creature)
            } else {
                singular(creature)
            };
            let args = Args::new()
                .number("take", i64::from(lot.take))
                .text("take_unit", &unit(texts, lot.take))
                .text("wanted", names.get(r).map_or("", String::as_str))
                .number("give", i64::from(lot.give))
                .text("creature", &name);
            Some(((slot, r), texts.text(SALE, &args)))
        })
        .collect();
    let plurals = (army.iter().enumerate())
        .filter_map(|(slot, s)| s.map(|s| (slot, plural(s.creature))))
        .collect();
    (offers, plurals)
}

/// Screen 3's sources (E24 M6 T6d3b, design-m6 §6.40): the engine's position of each of the
/// original's worn positions in its order (`crate::hero::engine_worn` of the hero screen's
/// layout's `positions`; the window shows the first 18: SoD's fifth misc position, the original's
/// 18, never, MCL-Q228 (a)), and the profile (T-20's price after a scroll,
/// `h3_ui::market::Market::bugs`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sale {
    /// The engine's position of each of the original's worn positions.
    pub positions: Vec<usize>,
    /// The profile.
    pub bugs: Bugs,
}

/// The hero's artifacts screen 3 shows: its worn ones by the original's position, its backpack
/// in order (each with its scroll's spell).
type Carried = ([Option<Artifact>; ui::WORN], Vec<Artifact>);

/// What screen 3 shows of `window`'s hero in `view` ([`Carried`]): its details' worn artifacts
/// by the original's positions through `sale`, its backpack; none and empty without the screen,
/// the hero or its details.
fn carried(view: &GameObservation, window: &MarketWindow, sale: &Sale) -> Carried {
    let details = (window.screens.contains(&MarketScreen::SellArtifact))
        .then_some(window.hero)
        .flatten()
        .and_then(|hero| view.heroes.iter().find(|h| h.id == hero))
        .and_then(|h| h.details.as_ref());
    let Some(details) = details else {
        return ([None; ui::WORN], Vec::new());
    };
    let worn = core::array::from_fn(|p| {
        let at = sale.positions.get(p)?;
        details.worn.get(*at).copied().flatten()
    });
    (worn, details.backpack.clone())
}

/// The artifacts' numbers of `carried` (the base pack's handles are the original's numbers).
fn numbered(carried: &Carried) -> ([Option<u16>; ui::WORN], Vec<u16>) {
    let worn = carried.0.map(|a| a.map(|a| a.artifact));
    (worn, carried.1.iter().map(|a| a.artifact).collect())
}

/// Screen 3's offers by (artifact, resource, price) and the artifacts' names ([`sale_texts`]).
type SaleTexts = (BTreeMap<(u16, usize, u32), String>, BTreeMap<u16, String>);

/// Screen 3's texts (§6.40) of the hero's artifacts `worn` and `backpack` and their `prices`:
/// each offer (GENRLTXT 269: the price, its unit word, the resource's name, the artifact's) by
/// (artifact, resource, price), an artifact at its own price and, in the original's profile, at
/// any backpack artifact's (T-20: the price of the unscrolled place), and each artifact's name.
fn sale_texts(
    texts: &Catalogue,
    (worn, backpack): (&[Option<u16>; ui::WORN], &[u16]),
    prices: &BTreeMap<(u16, usize), u32>,
    (names, bugs): (&[String; ui::RESOURCES], Bugs),
) -> SaleTexts {
    let held: BTreeSet<u16> = worn.iter().flatten().chain(backpack).copied().collect();
    let artifacts: BTreeMap<u16, String> = (held.iter())
        .map(|&a| {
            let name = texts.known(&format!("artifact.{a}"), &Args::new());
            (a, name.unwrap_or_default())
        })
        .collect();
    let mut offers = BTreeMap::new();
    for (&(a, r), &own) in prices.iter().filter(|((a, _), _)| held.contains(a)) {
        let mut shown = alloc::vec![own];
        if bugs == Bugs::Original {
            shown.extend(
                backpack
                    .iter()
                    .filter_map(|b| prices.get(&(*b, r)).copied()),
            );
        }
        for price in shown {
            let args = Args::new()
                .number("price", i64::from(price))
                .text("unit", &unit(texts, price))
                .text("resource", names.get(r).map_or("", String::as_str))
                .text("artifact", artifacts.get(&a).map_or("", String::as_str));
            offers.insert((a, r, price), texts.text(SALE_OFFER, &args));
        }
    }
    (offers, artifacts)
}

/// The resources' names.
fn resources(texts: &Catalogue) -> [String; ui::RESOURCES] {
    core::array::from_fn(|r| texts.text(&format!("resource.{r}"), &Args::new()))
}

/// The price of each artifact `window` buys by resource, and screen 3's texts ([`sale_texts`]) of
/// the hero's `worn` artifacts and `backpack` in the profile `bugs`.
fn sale_facts(
    texts: &Catalogue,
    window: &MarketWindow,
    (worn, backpack): (&[Option<u16>; ui::WORN], &[u16]),
    bugs: Bugs,
) -> (BTreeMap<(u16, usize), u32>, SaleTexts) {
    let prices: BTreeMap<(u16, usize), u32> = (window.artifact_sales.iter())
        .flat_map(|s| (s.prices.iter()).map(|p| ((s.artifact, usize::from(p.resource)), p.amount)))
        .collect();
    let shown = sale_texts(texts, (worn, backpack), &prices, (&resources(texts), bugs));
    (prices, shown)
}

/// The stock of `window` by entry (screen 2), each artifact's number (its handle: the base pack's
/// artifacts are the original's numbers), none for an entry sold or past the stock.
#[must_use]
pub fn stock(window: &MarketWindow) -> [Option<u16>; ui::ROWS] {
    core::array::from_fn(|k| window.stock.get(k).and_then(|e| e.artifact))
}

/// Screen 2's texts of `window`'s `stock` (§6.39): each pair's offer (GENRLTXT 268: the
/// artifact's name, the price, its unit word (162 for one, 161 above) and the resource's name)
/// and each entry's artifact's name (its hint).
fn purchases_texts(
    texts: &Catalogue,
    stock: &[Option<u16>; ui::ROWS],
    prices: &BTreeMap<(usize, usize), u32>,
    names: &[String; ui::RESOURCES],
) -> (BTreeMap<(usize, usize), String>, BTreeMap<usize, String>) {
    let name = |n: u16| {
        texts
            .known(&format!("artifact.{n}"), &Args::new())
            .unwrap_or_default()
    };
    let offers = (prices.iter())
        .filter_map(|(&(entry, r), &price)| {
            (stock.get(entry).copied().flatten()).map(|artifact| {
                let args = Args::new()
                    .text("artifact", &name(artifact))
                    .number("price", i64::from(price))
                    .text("unit", &unit(texts, price))
                    .text("resource", names.get(r).map_or("", String::as_str));
                ((entry, r), texts.text(PURCHASE, &args))
            })
        })
        .collect();
    let artifacts = (stock.iter().enumerate())
        .filter_map(|(entry, a)| a.map(|a| (entry, name(a))))
        .collect();
    (offers, artifacts)
}

/// What the window shows of `window` in `view`, its texts through `texts` and its creatures by
/// their original numbers (`numbers`): the title by the place (a town's Marketplace, a Trading
/// Post; screen 4's the guild's whatever the place), each screen's buttons to the window's other
/// screens, the viewer's treasury, the pairs' lots and their offers, the recipients by colour
/// with their names (`player_colour_names`' as loaded, the first letter upper-cased:
/// `crate::finds::colour`), hints and gifts; since E24 M6 T6d2 the hero's army ([`army`]), each
/// stack's lots by resource, their offers, the slots' plurals and the hero's creatures' header;
/// since E24 M6 T6d3a the stock ([`stock`]), each entry's price by resource, screen 2's title by
/// the place (a Black Market's GENRLTXT 350, a town's BLDGSPEC's Artifact Merchants), the
/// purchases' offers and the entries' names; since E24 M6 T6d3b screen 3's (`sale`: the hero's
/// worn artifacts by the original's positions and its backpack, each artifact's price by
/// resource, the offers and names, the hero's artifacts' header, the merchants' title, GENRLTXT
/// 22, the profile).
#[must_use]
pub fn of(
    (texts, numbers, sale): (&Catalogue, Numbers<'_>, &Sale),
    view: &GameObservation,
    window: &MarketWindow,
) -> (Market, Texts) {
    let plain = |key: &str| texts.text(key, &Args::new());
    let screens: Vec<Screen> = window.screens.iter().filter_map(|&s| screen(s)).collect();
    let buttons = (screens.iter())
        .flat_map(|&on| {
            (on.buttons().iter())
                .filter(|(to, _)| screens.iter().any(|s| s.number() == *to))
                .map(move |&(to, _)| (on, to))
        })
        .collect();
    let names = resources(texts);
    let lots: BTreeMap<(usize, usize), Lot> = (window.trades.iter())
        .map(|t| {
            let lot = Lot {
                give: t.lot.give,
                take: t.lot.take,
            };
            ((usize::from(t.give), usize::from(t.take)), lot)
        })
        .collect();
    let offers = (lots.iter())
        .map(|(&(g, w), lot)| {
            let name = |r: usize| names.get(r).cloned().unwrap_or_default();
            let args = Args::new()
                .number("take", i64::from(lot.take))
                .text("take_unit", &unit(texts, lot.take))
                .text("wanted", &name(w))
                .number("give", i64::from(lot.give))
                .text("give_unit", &unit(texts, lot.give))
                .text("given", &name(g));
            ((g, w), texts.text(OFFER, &args))
        })
        .collect();
    let recipients: Vec<u8> = (window.recipients.iter())
        .filter_map(|&p| view.players.get(usize::from(p)).map(|p| p.colour))
        .collect();
    let colours: BTreeMap<u8, String> = (recipients.iter())
        .map(|&c| (c, crate::finds::colour(texts, i32::from(c))))
        .collect();
    let recipient = (colours.iter())
        .map(|(&c, name)| (c, texts.text(PLAYER, &Args::new().text("colour", name))))
        .collect();
    let gifts = (colours.iter())
        .flat_map(|(&c, colour)| {
            (names.iter().enumerate()).map(move |(r, name)| {
                let args = Args::new().text("resource", name).text("colour", colour);
                ((r, c), texts.text(GIFT, &args))
            })
        })
        .collect();
    let to = |pairs: &[(u16, &str)]| -> BTreeMap<u16, String> {
        pairs.iter().map(|&(n, key)| (n, plain(key))).collect()
    };
    let army = army(view, window, numbers);
    let sales: BTreeMap<(usize, usize), Lot> = (window.sales.iter())
        .flat_map(|s| {
            (s.lots.iter()).map(move |l| {
                let lot = Lot {
                    give: l.lot.give,
                    take: l.lot.take,
                };
                ((usize::from(s.slot), usize::from(l.resource)), lot)
            })
        })
        .collect();
    let (sale_offers, plurals) = sales_texts(texts, &army, &sales, &names);
    let stock = stock(window);
    let prices: BTreeMap<(usize, usize), u32> = (window.stock.iter().enumerate())
        .flat_map(|(k, e)| (e.prices.iter()).map(move |p| ((k, usize::from(p.resource)), p.amount)))
        .collect();
    let (purchases, artifacts) = purchases_texts(texts, &stock, &prices, &names);
    let hero = Args::new().text("hero", &hero_name(texts, view, window));
    let creatures = texts.text(CREATURES, &hero);
    let (worn, backpack) = numbered(&carried(view, window, sale));
    let (sale_prices, (artifact_offers, artifact_names)) =
        sale_facts(texts, window, (&worn, &backpack), sale.bugs);
    let hints = BTreeMap::from([
        (
            Screen::Resources.number(),
            Hints {
                trade: plain(HINT_TRADE),
                max: plain(HINT_MAX),
                ok: plain(HINT_EXIT),
                to: to(&[(1, HINT_TRANSFER), (2, HINT_ARTIFACTS), (4, HINT_CREATURES)]),
            },
        ),
        (
            Screen::Transfer.number(),
            Hints {
                trade: plain(GIFT_TRADE),
                max: plain(GIFT_MAX),
                ok: plain(GIFT_EXIT),
                to: to(&[(0, GIFT_RESOURCES), (2, GIFT_ARTIFACTS)]),
            },
        ),
        (
            Screen::Sell.number(),
            Hints {
                trade: plain(SALE_TRADE),
                max: plain(SALE_MAX),
                ok: plain(SALE_EXIT),
                to: to(&[(0, SALE_RESOURCES), (1, SALE_TRANSFER)]),
            },
        ),
        (
            Screen::Buy.number(),
            Hints {
                trade: plain(BUY_TRADE),
                max: String::new(),
                ok: plain(BUY_EXIT),
                to: to(&[(0, BUY_RESOURCES), (1, BUY_TRANSFER), (3, BUY_SALE)]),
            },
        ),
        (
            Screen::SellArtifact.number(),
            Hints {
                trade: plain(SELL_TRADE),
                max: String::new(),
                ok: plain(SELL_EXIT),
                to: to(&[(0, SELL_RESOURCES), (1, SELL_TRANSFER), (2, SELL_ARTIFACTS)]),
            },
        ),
    ]);
    let (title, stock_title) = match window.place {
        MarketSeen::Town { .. } => (plain(TITLE_TOWN), plain(TITLE_MERCHANTS)),
        MarketSeen::Object { .. } => (plain(TITLE_POST), plain(TITLE_BLACK)),
    };
    let market = Market {
        title,
        buttons,
        treasury: treasury(view),
        lots,
        recipients,
        army,
        sales,
        stock,
        prices,
        worn,
        backpack,
        sale_prices,
        bugs: sale.bugs,
    };
    let shown = Texts {
        kingdom: plain(KINGDOM),
        available: plain(AVAILABLE),
        players: plain(PLAYERS),
        welcome: plain(WELCOME),
        bargain: plain(BARGAIN),
        give_away: plain(GIVE_AWAY),
        more: plain(MORE),
        none: plain(NONE),
        names,
        colours,
        recipient,
        offers,
        gifts,
        hints,
        guild: plain(TITLE_GUILD),
        creatures,
        sales: sale_offers,
        plurals,
        stock_title,
        purchases,
        artifacts,
        merchants: plain(TITLE_MERCHANTS),
        hero_artifacts: texts.text(HERO_ARTIFACTS, &hero),
        sale_offers: artifact_offers,
        artifact_names,
        untradable: plain(UNTRADABLE),
    };
    (market, shown)
}

/// What an input did to the window, for its host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// Nothing.
    Nothing,
    /// The window changed: draw it again.
    Changed,
    /// The engine's answer the host sends (a trade, a transfer, the leave), then gives the window
    /// the engine's view ([`Open::after`]).
    Command(GameCommand),
    /// An OK box of this text over the window, modal (screen 3's war machine or book: GENRLTXT
    /// 22): the host lays it out (centred) and gives it back ([`Open::tell`]).
    Told(String),
    /// A purchase's combination question over the window ([`Open::tell`]'s yes/no box, E24 M6
    /// T6h, design-m6 §6.48) answered: whether by its yes. The window shows the purchase only
    /// now: the host gives it the engine's view ([`Open::after`]).
    Asked(bool),
}

/// What a right press holds over the window ([`Open::right_press`]), the host's to lay out and
/// give back ([`Open::hold`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// Screen 4's slot: the map's creature dialog of the hero's stack (`creature_dialog`
    /// 0x4C6C50 at (119, 20) without Dismiss).
    Creature(At),
    /// Screen 2's entry or screen 3's place: its artifact's box by the artifact's number and a
    /// scroll's spell (`artifact_box` 0x4D9A00: `crate::hero::artifact_box`, a popup).
    Artifact {
        /// The artifact's number.
        artifact: u32,
        /// A Spell Scroll's spell.
        spell: Option<u16>,
    },
}

/// What the engine's view after a command left of the window ([`Open::after`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// Still open.
    Shown,
    /// Closed (the engine's decision closed).
    Closed,
}

/// The market window open: the window, the screen the engine's answer was sent from, the mouse
/// as the inputs left it, and since E24 M6 T6d2 the hero, its army's creatures' original numbers
/// and the creature dialog a right press holds over it (since E24 M6 T6d3a an artifact's box);
/// since E24 M6 T6d3b screen 3's sources, the hero's artifacts it shows and the OK box over it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window, its host's to drive (`h3_ui::market::Open`).
    pub window: ui::Open,
    /// A trade, a transfer or a sale sent, its answer not given yet.
    sent: bool,
    /// The transfer's recipients by the engine's players, in the window's order.
    players: Vec<u8>,
    mouse: [i32; 2],
    /// The window's hero (screen 4's army's).
    hero: Option<u16>,
    /// The army's creatures' original numbers by handle, as it opened (a sale changes no
    /// creature).
    numbers: BTreeMap<u16, u16>,
    /// The creature dialog or the artifact's box a right press holds ([`Open::hold`]).
    held: Option<MessageBox>,
    /// Screen 3's sources.
    sale: Sale,
    /// The hero's artifacts screen 3 shows, their scrolls' spells with them.
    carried: Carried,
    /// The OK box over the window ([`Open::tell`]).
    told: Option<message::Open>,
}

/// The window of the engine's open market in `view` laid out with `layout`, its texts through
/// `texts` and its creatures by their original numbers (`numbers`), at the window's place in the
/// colours of `player` (the viewing player's), on the window's first screen. None without an open
/// market the client draws ([`drawn`]).
#[must_use]
pub fn open(
    (texts, numbers, sale): (&Catalogue, Numbers<'_>, &Sale),
    view: &GameObservation,
    (layout, player): (&MarketLayout, u8),
) -> Option<Open> {
    let window = market(view)?;
    let first = first_screen(window)?;
    let (market, shown) = of((texts, numbers, sale), view, window);
    let shown = (market, shown);
    Some(laid(
        (numbers, sale),
        (view, window),
        shown,
        (layout, player, first),
    ))
}

/// The factions whose market's screens 0 and 1 have the button to the Artifact Merchants (the
/// Tower and the Dungeon, the original's codes: `market_resources_redraw` 0x5EAAE1,
/// `market_transfer_redraw` 0x5EB2D3).
const ARTIFACTS_BUTTON: [u8; 2] = [2, 5];

/// `market`'s buttons as the original shows them in a town of `faction` (the original's code):
/// screens 0's and 1's button to the merchants only where the faction test passes
/// ([`ARTIFACTS_BUTTON`]; a Conflux's never), every other the window's screens'; the client shows
/// it wherever the engine's window has the merchants, a Conflux's too (MCL-Q314 (b), the user,
/// 2026-12-22), the original's for the comparisons alone ([`Bugs::Original`]).
fn town_buttons(market: &mut Market, faction: u8, bugs: Bugs) {
    if bugs == Bugs::Original && !ARTIFACTS_BUTTON.contains(&faction) {
        market
            .buttons
            .retain(|&(on, to)| to != 2 || !matches!(on, Screen::Resources | Screen::Transfer));
    }
}

/// The engine's open market in `view` over a town's screen (E24 M7 T6e3, design-m7 §7.73): as
/// [`open`], on the screen `first` the clicked building's entry opens (the Marketplace's 0, the
/// Artifact Merchants' 2, the Freelancer's Guild's 4), its buttons as in a town of `faction`
/// ([`town_buttons`]). None without an open market, or one without that screen (the engine serves
/// no hero of the town's there).
#[must_use]
pub fn open_at(
    (texts, numbers, sale): (&Catalogue, Numbers<'_>, &Sale),
    view: &GameObservation,
    (layout, player): (&MarketLayout, u8),
    (first, faction): (Screen, u8),
) -> Option<Open> {
    let window = market(view)?;
    let (mut market, shown) = of((texts, numbers, sale), view, window);
    town_buttons(&mut market, faction, sale.bugs);
    let reaches = window.screens.iter().any(|&s| screen(s) == Some(first));
    reaches.then(|| {
        laid(
            (numbers, sale),
            (view, window),
            (market, shown),
            (layout, player, first),
        )
    })
}

/// The Marketplaces the viewer of `view` trades as (TWN-MKT-001, `h3_game`'s town market's count):
/// its own towns with a building of role marketplace ever built, from 1 to `most`.
fn marketplaces(view: &GameObservation, rules: &GameRuleset, most: u8) -> u8 {
    let own = (view.towns.iter()).filter(|t| t.owner == Some(view.adventure.viewer));
    let count = own
        .filter(|t| {
            let record = rules.towns().town(Handle::from_raw(t.faction));
            (record.zip(t.buildings.as_ref())).is_some_and(|(record, shown)| {
                (record.buildings.iter().zip(0_u32..)).any(|(b, at)| {
                    b.roles.marketplace && shown.built.0.checked_shr(at).unwrap_or(0) & 1 == 1
                })
            })
        })
        .count();
    u8::try_from(count).unwrap_or(u8::MAX).clamp(1, most.max(1))
}

/// The market window of the town `town` for its visitor `hero` as play lays it out on another
/// player's turn (E24 M7 T6e3, design-m7 §7.73; MCL-Q103 (a)): no engine's decision (a server
/// refuses `TownCommand::Market` off the player's turn), its screens the trades, the transfer and
/// the Freelancer's Guild's creatures' sale, the count, the pairs' and the stacks' lots by the
/// engine's own rates (`h3_adventure::MarketParams`) on the view's facts; with `merchants`, the
/// Artifact Merchants' in place of the guild's (MCL-Q315 (a), §7.88): their stock and what the hero
/// sells there as the engine told them with the town screen's facts. None without the rates or the
/// hero's army.
#[must_use]
pub fn waiting(
    view: &GameObservation,
    rules: &GameRuleset,
    (town, hero): (u16, u16),
    merchants: Option<&Merchants>,
) -> Option<MarketWindow> {
    let army = crate::creature::own_army(view, hero);
    let (rates, army) = rules.adventure().params().market().zip(army)?;
    let count = marketplaces(view, rules, rates.counts());
    let core = rules.core();
    let resources = || (0_u16..).take(core.resources().len());
    let wire = |lot: h3_adventure::Lot| WireLot {
        give: lot.give,
        take: lot.take,
    };
    let trades = resources()
        .flat_map(|give| resources().map(move |take| (give, take)))
        .filter_map(|(give, take)| {
            let (from, to) = (Handle::from_raw(give), Handle::from_raw(take));
            let lot = rates.resource_lot(count, from, to).map(wire);
            lot.map(|lot| TradeLot { give, take, lot })
        })
        .collect();
    let guild = if merchants.is_none() { army } else { &[] };
    let sales = (guild.iter())
        .map(|stack| {
            let cost = core
                .creature(Handle::from_raw(stack.creature))
                .map_or(0, |c| {
                    (c.cost.iter().filter(|(r, _)| *r == rates.cost()))
                        .map(|&(_, n)| n)
                        .sum()
                });
            let lots = resources()
                .filter_map(|resource| {
                    let lot = rates.creature_lot(count, cost, Handle::from_raw(resource));
                    lot.map(wire).map(|lot| ResourceLot { resource, lot })
                })
                .collect();
            SaleLots {
                slot: stack.slot,
                lots,
            }
        })
        .collect();
    let recipients = (view.players.iter().zip(0_u8..))
        .filter(|(p, id)| *id != view.adventure.viewer && p.defeated.is_none())
        .map(|(_, id)| id)
        .collect();
    let own: &[MarketScreen] = match merchants {
        Some(_) => &[MarketScreen::Buy, MarketScreen::SellArtifact],
        None => &[MarketScreen::Sell],
    };
    let screens = [MarketScreen::Trade, MarketScreen::Transfer];
    Some(MarketWindow {
        hero: Some(hero),
        place: MarketSeen::Town { town },
        screens: screens.iter().chain(own).copied().collect(),
        count,
        trades,
        sales,
        stock: merchants.map_or_else(Vec::new, |m| m.stock.clone()),
        artifact_sales: merchants.map_or_else(Vec::new, |m| m.artifact_sales.clone()),
        recipients,
    })
}

/// `window` ([`waiting`]'s) in `view` open on the screen `first`, read-only: its Trade disabled on
/// every screen (`h3_ui::market::Open::wait`), the rest as [`open_at`]'s in a town of `faction`.
#[must_use]
pub fn open_waiting(
    (texts, numbers, sale): (&Catalogue, Numbers<'_>, &Sale),
    (view, window): (&GameObservation, &MarketWindow),
    (layout, player): (&MarketLayout, u8),
    (first, faction): (Screen, u8),
) -> Open {
    let (mut market, shown) = of((texts, numbers, sale), view, window);
    town_buttons(&mut market, faction, sale.bugs);
    let mut open = laid(
        (numbers, sale),
        (view, window),
        (market, shown),
        (layout, player, first),
    );
    open.window.wait();
    open
}

/// The window of `window` in `view` as `market` and `texts` show it, laid out with `layout` in the
/// colours of `player` on the screen `first`.
fn laid(
    (numbers, sale): (Numbers<'_>, &Sale),
    (view, window): (&GameObservation, &MarketWindow),
    (market, shown): (Market, Texts),
    (layout, player, first): (&MarketLayout, u8, Screen),
) -> Open {
    let kept = (window.hero)
        .and_then(|hero| crate::creature::own_army(view, hero))
        .unwrap_or_default()
        .iter()
        .filter_map(|s| numbers(s.creature).map(|n| (s.creature, n)))
        .collect();
    Open {
        window: ui::Open::new(layout, (&market, &shown), first, (ui::PLACE, player)),
        sent: false,
        players: window.recipients.clone(),
        mouse: [0, 0],
        hero: window.hero,
        numbers: kept,
        held: None,
        sale: sale.clone(),
        carried: carried(view, window, sale),
        told: None,
    }
}

impl Open {
    /// The engine's view `view` after the host sent the [`Answer::Command`] the engine took: the
    /// market still open shows the treasury, the army and the stock the view tells, a trade's, a
    /// transfer's, a purchase's or a sale's picks cleared; closed, the window closes. The hero's
    /// artifacts with their prices, offers and names through `texts` (E24 M6 T8, R6-2: one
    /// bought on screen 2 sells on screen 3).
    pub fn after(&mut self, texts: &Catalogue, view: &GameObservation) -> After {
        let Some(window) = market(view) else {
            return After::Closed;
        };
        let numbers = |handle: u16| self.numbers.get(&handle).copied();
        self.window.army(army(view, window, &numbers));
        self.window.stock(stock(window));
        self.carried = carried(view, window, &self.sale);
        let (worn, backpack) = numbered(&self.carried);
        let (prices, (offers, names)) =
            sale_facts(texts, window, (&worn, &backpack), self.sale.bugs);
        self.window.artifacts(worn, backpack);
        self.window.sales(prices, offers, names);
        if core::mem::take(&mut self.sent) {
            self.window.traded(treasury(view));
        } else {
            self.window.treasury(treasury(view));
        }
        After::Shown
    }

    /// The engine's view `view` after it refused the [`Answer::Command`] the host sent (MCL-Q227:
    /// a purchase for a hero without room, `ADV-QUIRK-48`, refused before paying): the view as
    /// it is, the picks kept (nothing was traded); closed, the window closes.
    pub fn refused(&mut self, texts: &Catalogue, view: &GameObservation) -> After {
        self.sent = false;
        self.after(texts, view)
    }

    /// The window's answer `answer` as the host's.
    fn answer(&mut self, answer: ui::Answer) -> Answer {
        let command = |answer: MarketAnswer| {
            Answer::Command(GameCommand::Answer {
                answer: WireAnswer::Market { answer },
            })
        };
        let wide = |v: usize| u16::try_from(v).unwrap_or(u16::MAX);
        match answer {
            ui::Answer::Nothing => Answer::Nothing,
            ui::Answer::Changed => Answer::Changed,
            ui::Answer::Trade { give, take, lots } => {
                self.sent = true;
                command(MarketAnswer::Trade {
                    give: wide(give),
                    take: wide(take),
                    lots,
                })
            }
            ui::Answer::Transfer {
                resource,
                amount,
                to,
            } => {
                self.sent = true;
                let to = self.players.get(to).copied();
                command(MarketAnswer::Transfer {
                    resource: wide(resource),
                    amount,
                    to: to.unwrap_or(u8::MAX),
                })
            }
            ui::Answer::Sell { slot, take, lots } => {
                self.sent = true;
                command(MarketAnswer::Sell {
                    slot: u8::try_from(slot).unwrap_or(u8::MAX),
                    take: wide(take),
                    lots,
                })
            }
            ui::Answer::Buy { entry, pay } => {
                self.sent = true;
                command(MarketAnswer::Buy {
                    entry: u8::try_from(entry).unwrap_or(u8::MAX),
                    pay: wide(pay),
                })
            }
            ui::Answer::SellArtifact { place, take } => {
                self.sent = true;
                let place = match place {
                    Place::Worn(p) => ArtifactPlace::Worn {
                        position: wide(self.sale.positions.get(p).copied().unwrap_or(usize::MAX)),
                    },
                    Place::Backpack(i) => ArtifactPlace::Backpack { index: wide(i) },
                };
                command(MarketAnswer::SellArtifact {
                    place,
                    take: wide(take),
                })
            }
            ui::Answer::Untradable => Answer::Told(self.window.texts().untradable.clone()),
            ui::Answer::Leave => command(MarketAnswer::Leave {}),
        }
    }

    /// `answer`, or a change when it is nothing and the status line was written.
    fn or_changed(answer: Answer, hovered: bool) -> Answer {
        match answer {
            Answer::Nothing if hovered => Answer::Changed,
            other => other,
        }
    }

    /// What `outcome` of the box over the window did: closed, the box dropped (a yes/no box's
    /// answer given).
    fn boxed(&mut self, outcome: Outcome) -> Answer {
        match outcome {
            Outcome::Nothing => Answer::Nothing,
            Outcome::Changed => Answer::Changed,
            Outcome::Closed(id) => {
                self.told = None;
                match id {
                    YES => Answer::Asked(true),
                    NO => Answer::Asked(false),
                    _ => Answer::Changed,
                }
            }
        }
    }

    /// The mouse is at `point` as the window opens over a town's screen (E24 M7 T6e3): its next
    /// press's place, no item entered yet (recorded, `market-trade`: the status line empty until
    /// the mouse moves).
    pub const fn pointed(&mut self, point: [i32; 2]) {
        self.mouse = point;
    }

    /// The mouse moved to `point`: the status line names the item under it, the bar or the
    /// button held follows it (nothing while a dialog is held; the OK box's button held follows
    /// it while the box is over the window). Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2]) -> bool {
        self.mouse = point;
        if let Some(told) = &mut self.told {
            return told.moved(point) != Outcome::Nothing;
        }
        // A held dialog's own loop (`popup_run_held`) takes the mouse until its release.
        if self.held.is_some() {
            return false;
        }
        let hovered = self.window.hover(point);
        let answer = self.window.moved(point);
        hovered || answer != ui::Answer::Nothing
    }

    /// The left button pressed at `point`: a pick, the bar, a button down (a held dialog closed
    /// and the press dropped, [`Self::right_release`]; the OK box's button while it is over the
    /// window); its event a move there too after it.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        self.mouse = point;
        if let Some(told) = &mut self.told {
            let outcome = told.press(point);
            return self.boxed(outcome);
        }
        if self.held.is_some() {
            return self.right_release();
        }
        let answer = self.window.press(point);
        let answer = self.answer(answer);
        let hovered = self.window.hover(point);
        Self::or_changed(answer, hovered)
    }

    /// The left button released: the bar's step, a button's click (Trade's trade, transfer or
    /// sale, Max, a screen, an arrow, OK's leave; a held dialog closed and the release dropped;
    /// the OK box's click closes it); its event a move at the mouse too after it.
    pub fn release(&mut self) -> Answer {
        if let Some(told) = &mut self.told {
            let outcome = told.release();
            return self.boxed(outcome);
        }
        if self.held.is_some() {
            return self.right_release();
        }
        let screen = self.window.screen();
        let answer = self.window.release();
        let answer = self.answer(answer);
        // Another screen's dialog has had no message yet: its status line empty until the mouse
        // moves (E24 M7 T6e3: recorded, `guild-sale`'s screens).
        if self.window.screen() != screen {
            return answer;
        }
        let hovered = self.window.hover(self.mouse);
        Self::or_changed(answer, hovered)
    }

    /// The right button pressed at `point`: on screen 4's slot with a stack the hero's stack whose
    /// creature dialog the host holds over the window ([`Self::hold`]), on screen 2's entry with
    /// an artifact that artifact, on screen 3's place with an artifact (the book's none) the
    /// artifact the place names, whose box the host holds; none elsewhere (no item has a
    /// right-click text) or while a dialog or the OK box is over the window.
    #[must_use]
    pub fn right_press(&self, point: [i32; 2]) -> Option<Held> {
        if self.held.is_some() || self.told.is_some() {
            return None;
        }
        let k = self.window.right_press(point)?;
        match self.window.screen() {
            Screen::Buy => {
                let stock = &self.window.market().stock;
                (stock.get(k).copied().flatten()).map(|a| Held::Artifact {
                    artifact: u32::from(a),
                    spell: None,
                })
            }
            Screen::SellArtifact => (self.window.place(k))
                .and_then(|place| match place {
                    Place::Worn(p) => self.carried.0.get(p).copied().flatten(),
                    Place::Backpack(i) => self.carried.1.get(i).copied(),
                })
                .map(|held| Held::Artifact {
                    artifact: u32::from(held.artifact),
                    spell: held.spell,
                }),
            Screen::Resources | Screen::Transfer | Screen::Sell => self.hero.map(|hero| {
                Held::Creature(At {
                    whose: Whose::Hero(hero),
                    slot: u8::try_from(k).unwrap_or(u8::MAX),
                })
            }),
        }
    }

    /// The creature dialog or the artifact's box `held` over the window (laid out by the host:
    /// `crate::creature::open` unmodal at `crate::creature::HERO_SCREEN` in the hero's owner's
    /// colours; `crate::hero::artifact_box` as a popup) until the right button's release.
    pub fn hold(&mut self, held: MessageBox) {
        self.held = Some(held);
    }

    /// Whether a right press holds a dialog over the window.
    #[must_use]
    pub const fn holds(&self) -> bool {
        self.held.is_some()
    }

    /// The OK box `told` over the window ([`Answer::Told`], laid out by the host: centred, in the
    /// viewing player's colours), modal until its OK closes it; since E24 M6 T6h a purchase's
    /// combination question ([`Answer::Asked`]).
    pub fn tell(&mut self, told: MessageBox) {
        self.told = Some(message::Open::new(told));
    }

    /// Whether the OK box is over the window.
    #[must_use]
    pub const fn tells(&self) -> bool {
        self.told.is_some()
    }

    /// The right button released: the dialog it held dropped (so by a left press or release under
    /// it: `popup_run_held` 0x602A40, design §6.52), or a button the mouse holds clicks as by the
    /// left one, the OK box's while it is over the window (design §6.63).
    pub fn right_release(&mut self) -> Answer {
        if self.held.take().is_some() {
            return Answer::Changed;
        }
        if let Some(told) = &self.told {
            if told.holds_mouse() {
                return self.release();
            }
            return Answer::Nothing;
        }
        let answer = self.window.right_release();
        self.answer(answer)
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): Enter
    /// and Escape OK's, Left and Right screen 3's backpack's arrows (nothing while a dialog is
    /// held); while the OK box is over the window Enter its OK.
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        if self.held.is_some() {
            return Answer::Nothing;
        }
        let key = match scan.code {
            RETURN => Key::Ok,
            ESCAPE => Key::Cancel,
            LEFT | RIGHT if self.told.is_none() => {
                let answer = self.window.arrow_key(scan.code == RIGHT, by);
                return self.answer(answer);
            }
            _ => return Answer::Nothing,
        };
        if let Some(told) = &mut self.told {
            let outcome = told.key(key, by);
            return self.boxed(outcome);
        }
        let answer = self.window.key(key, by);
        self.answer(answer)
    }

    /// A key up (`by`): the button its key held clicks (the OK box's while it is over the window).
    pub fn key_up(&mut self, by: &str) -> Answer {
        if let Some(told) = &mut self.told {
            let outcome = told.key_up(by);
            return self.boxed(outcome);
        }
        let answer = self.window.key_up(by);
        self.answer(answer)
    }

    /// The press samples its buttons started since they were last taken (`h3_ui::press`), the OK
    /// box's after the window's, taken.
    pub fn sounds(&mut self) -> Vec<String> {
        let mut sounds = self.window.sounds();
        if let Some(told) = &mut self.told {
            sounds.extend(told.sounds());
        }
        sounds
    }

    /// The draw list (in `players`' colours): the window's, then the dialog held over it or the
    /// OK box.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<h3_ui::ui::Draw> {
        let mut draws = self.window.draws(players);
        let over = (self.held.iter()).chain(self.told.iter().map(|t| &t.message));
        for over in over {
            draws.extend(over.dialog.draws(&over.shown, players));
        }
        draws
    }

    /// The boxes shown: the window's, then the dialog held over it or the OK box.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.window.window.dialog.place;
        let [w, h] = ui::SIZE;
        let mut boxes = alloc::vec![[x, y, w, h]];
        let over = (self.held.iter()).chain(self.told.iter().map(|t| &t.message));
        for over in over {
            let [x, y] = over.dialog.place;
            let [w, h] = over.dialog.shadow.unwrap_or_default();
            boxes.push([x, y, w, h]);
        }
        boxes
    }
}
