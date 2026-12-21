//! The market window (E24 M6 T6d1, `docs/epics/E24-design-m6.md` §6.37: `market_window_run`
//! 0x5EA130, which `h3_ui::market` draws and runs): what it shows of the engine's open market
//! (`Decision::Market`, GAM-DEC-011; [`of`]: the title by its place, the screens' buttons by the
//! view's screens, the treasury, each pair's lot, the transfer's recipients by their colours, its
//! texts through the catalogue) and the window open ([`open`], at the window's place in the
//! viewing player's colours). Drawn so far: screens 0 and 1 ([`drawn`]: a window whose screens
//! are all built, a Trading Post's), since E24 M6 T6d2 screen 4 (a Freelancer's Guild's, §6.38:
//! the hero's army by its creatures' original numbers, the lots by slot, the guild's title, the
//! hero's creatures' header, the sales' offers) and since E24 M6 T6d3a screen 2 (a Black
//! Market's, §6.39: the stock by its artifacts' numbers, each entry's price per resource, the
//! title by the place, the purchases' offers, the entries' names); screen 3 with E24 M6 T6d3b and
//! M7's town.
//!
//! The window's answers are the engine's: [`Open`] runs it, each input answering what its host
//! does next ([`Answer`]):
//!
//! - **Trade** on screen 0: the engine's `MarketAnswer::Trade` of the pair's lots (the bar's
//!   amount: the original's slider counts the wanted units when a lot gives one and the given
//!   units when it takes one, a lot either way); on screen 1 its `Transfer` of the amount to the
//!   recipient; on screen 4 its `Sell` of the slot's lots for the resource (the slider counts
//!   creatures when a lot is one creature and units when it is several: a lot either way); on
//!   screen 2 its `Buy` of the entry in the resource (one artifact, the price held). The host
//!   sends it and gives the window the engine's view after it ([`Open::after`]): the picks
//!   cleared, the treasury, the army and the stock the view tells (a slot sold whole empty, an
//!   entry bought sold), the trader's bargain; a refused answer the view as it is, the picks kept
//!   ([`Open::refused`]: MCL-Q227, the engine's purchase refused for a hero without room).
//! - **A right press on screen 4's slot** ([`Open::right_press`]: [`Held::Creature`]): the host
//!   holds the map's creature dialog of the hero's stack over the window while the button is
//!   (`creature_dialog` 0x4C6C50 at (119, 20) without Dismiss: `crate::creature::open` unmodal;
//!   [`Open::hold`]), its release drops it; **on screen 2's entry** ([`Held::Artifact`]) the
//!   artifact's box (`artifact_box` 0x4D9A00: `crate::hero::artifact_box`, a popup at y 28)
//!   the same way.
//! - **OK** (Enter, Escape): the engine's `MarketAnswer::Leave`: the decision closed, the window
//!   with it.
//! - **The rates and the most are the engine's:** the labels and the amounts lay out the view's
//!   lots (no price computed here); the bar's most is the treasury over a lot's given count, on
//!   screen 4 the stack's count (less one for the army's lone stack) over the lot's creatures, the
//!   range the engine checks again (ADV-MKT-003, -004, -005).
//! - **The press sample** (`h3_ui::press`): Trade's, Max's, the screens' buttons' and OK's
//!   ([`Open::sounds`]); none for a disabled one, a pick or the bar.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use h3_protocol::wire::game::{
    Answer as WireAnswer, Decision, GameCommand, GameObservation, MarketAnswer, MarketScreen,
    MarketSeen, MarketWindow,
};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::market::{self as ui, Hints, Lot, Market, MarketLayout, Screen, Stack, Texts};
use h3_ui::message::{Key, MessageBox};
use h3_ui::text::{Args, Catalogue};

use crate::creature::{At, Whose};

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 42] = [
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
        MarketScreen::SellArtifact => None,
    }
}

/// The screen the client opens `window` on: its first, when every screen of it is built (E24 M6
/// T6d1: a Trading Post's two; T6d2: a Freelancer's Guild's; T6d3a: a Black Market's; a town with
/// its merchants later, screen 3), none else.
#[must_use]
pub fn first_screen(window: &MarketWindow) -> Option<Screen> {
    let screens: Option<Vec<Screen>> = window.screens.iter().map(|&s| screen(s)).collect();
    screens?.first().copied()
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
/// purchases' offers and the entries' names.
#[must_use]
pub fn of(
    (texts, numbers): (&Catalogue, Numbers<'_>),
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
    let names: [String; ui::RESOURCES] =
        core::array::from_fn(|r| texts.text(&format!("resource.{r}"), &Args::new()));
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
    let creatures = texts.text(
        CREATURES,
        &Args::new().text("hero", &hero_name(texts, view, window)),
    );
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
}

/// What a right press holds over the window ([`Open::right_press`]), the host's to lay out and
/// give back ([`Open::hold`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// Screen 4's slot: the map's creature dialog of the hero's stack (`creature_dialog`
    /// 0x4C6C50 at (119, 20) without Dismiss).
    Creature(At),
    /// Screen 2's entry: its artifact's box by the artifact's number (`artifact_box` 0x4D9A00:
    /// `crate::hero::artifact_box`, a popup).
    Artifact(u32),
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
/// and the creature dialog a right press holds over it (since E24 M6 T6d3a an artifact's box).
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
}

/// The window of the engine's open market in `view` laid out with `layout`, its texts through
/// `texts` and its creatures by their original numbers (`numbers`), at the window's place in the
/// colours of `player` (the viewing player's), on the window's first screen. None without an open
/// market the client draws ([`drawn`]).
#[must_use]
pub fn open(
    (texts, numbers): (&Catalogue, Numbers<'_>),
    view: &GameObservation,
    (layout, player): (&MarketLayout, u8),
) -> Option<Open> {
    let window = market(view)?;
    let first = first_screen(window)?;
    let (market, shown) = of((texts, numbers), view, window);
    let kept = (window.hero)
        .and_then(|hero| crate::creature::own_army(view, hero))
        .unwrap_or_default()
        .iter()
        .filter_map(|s| numbers(s.creature).map(|n| (s.creature, n)))
        .collect();
    Some(Open {
        window: ui::Open::new(layout, (&market, &shown), first, (ui::PLACE, player)),
        sent: false,
        players: window.recipients.clone(),
        mouse: [0, 0],
        hero: window.hero,
        numbers: kept,
        held: None,
    })
}

impl Open {
    /// The engine's view `view` after the host sent the [`Answer::Command`] the engine took: the
    /// market still open shows the treasury, the army and the stock the view tells, a trade's, a
    /// transfer's, a purchase's or a sale's picks cleared; closed, the window closes.
    pub fn after(&mut self, view: &GameObservation) -> After {
        let Some(window) = market(view) else {
            return After::Closed;
        };
        let numbers = |handle: u16| self.numbers.get(&handle).copied();
        self.window.army(army(view, window, &numbers));
        self.window.stock(stock(window));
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
    pub fn refused(&mut self, view: &GameObservation) -> After {
        self.sent = false;
        self.after(view)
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

    /// The mouse moved to `point`: the status line names the item under it, the bar or the
    /// button held follows it (nothing while a dialog is held). Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2]) -> bool {
        self.mouse = point;
        // A held dialog's own loop (`popup_run_held`) takes the mouse until its release.
        if self.held.is_some() {
            return false;
        }
        let hovered = self.window.hover(point);
        let answer = self.window.moved(point);
        hovered || answer != ui::Answer::Nothing
    }

    /// The left button pressed at `point`: a pick, the bar, a button down (nothing while a
    /// dialog is held); its event a move there too after it.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        self.mouse = point;
        if self.held.is_some() {
            return Answer::Nothing;
        }
        let answer = self.window.press(point);
        let answer = self.answer(answer);
        let hovered = self.window.hover(point);
        Self::or_changed(answer, hovered)
    }

    /// The left button released: the bar's step, a button's click (Trade's trade, transfer or
    /// sale, Max, a screen, OK's leave; nothing while a dialog is held); its event a move at the
    /// mouse too after it.
    pub fn release(&mut self) -> Answer {
        if self.held.is_some() {
            return Answer::Nothing;
        }
        let answer = self.window.release();
        let answer = self.answer(answer);
        let hovered = self.window.hover(self.mouse);
        Self::or_changed(answer, hovered)
    }

    /// The right button pressed at `point`: on screen 4's slot with a stack the hero's stack whose
    /// creature dialog the host holds over the window ([`Self::hold`]), on screen 2's entry with
    /// an artifact that artifact, whose box the host holds; none elsewhere (no item has a
    /// right-click text) or while a dialog is held.
    #[must_use]
    pub fn right_press(&self, point: [i32; 2]) -> Option<Held> {
        if self.held.is_some() {
            return None;
        }
        let k = self.window.right_press(point)?;
        if self.window.screen() == Screen::Buy {
            let stock = &self.window.market().stock;
            return (stock.get(k).copied().flatten()).map(|a| Held::Artifact(u32::from(a)));
        }
        self.hero.map(|hero| {
            Held::Creature(At {
                whose: Whose::Hero(hero),
                slot: u8::try_from(k).unwrap_or(u8::MAX),
            })
        })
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

    /// The right button released: the dialog it held dropped, or a button the mouse holds clicks
    /// as by the left one.
    pub fn right_release(&mut self) -> Answer {
        if self.held.take().is_some() {
            return Answer::Changed;
        }
        let answer = self.window.right_release();
        self.answer(answer)
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): Enter
    /// and Escape OK's (nothing while a dialog is held).
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
        if self.held.is_some() {
            return Answer::Nothing;
        }
        let key = match scan.code {
            RETURN => Key::Ok,
            ESCAPE => Key::Cancel,
            _ => return Answer::Nothing,
        };
        let answer = self.window.key(key, by);
        self.answer(answer)
    }

    /// A key up (`by`): the button its key held clicks.
    pub fn key_up(&mut self, by: &str) -> Answer {
        let answer = self.window.key_up(by);
        self.answer(answer)
    }

    /// The press samples its buttons started since they were last taken (`h3_ui::press`), taken.
    pub fn sounds(&mut self) -> Vec<String> {
        self.window.sounds()
    }

    /// The draw list (in `players`' colours): the window's, then the dialog held over it.
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<h3_ui::ui::Draw> {
        let mut draws = self.window.draws(players);
        if let Some(held) = &self.held {
            draws.extend(held.dialog.draws(&held.shown, players));
        }
        draws
    }

    /// The boxes shown: the window's, then the dialog held over it.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.window.window.dialog.place;
        let [w, h] = ui::SIZE;
        let mut boxes = alloc::vec![[x, y, w, h]];
        if let Some(held) = &self.held {
            let [x, y] = held.dialog.place;
            let [w, h] = held.dialog.shadow.unwrap_or_default();
            boxes.push([x, y, w, h]);
        }
        boxes
    }
}
