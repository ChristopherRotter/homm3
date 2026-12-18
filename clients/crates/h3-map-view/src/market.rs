//! The market window (E24 M6 T6d1, `docs/epics/E24-design-m6.md` §6.37: `market_window_run`
//! 0x5EA130, which `h3_ui::market` draws and runs): what it shows of the engine's open market
//! (`Decision::Market`, GAM-DEC-011; [`of`]: the title by its place, the screens' buttons by the
//! view's screens, the treasury, each pair's lot, the transfer's recipients by their colours, its
//! texts through the catalogue) and the window open ([`open`], at the window's place in the
//! viewing player's colours). Drawn so far: screens 0 and 1 ([`drawn`]: a window whose screens
//! are all built, a Trading Post's), screens 2 to 4 with E24 M6 T6d2, T6d3 and M7's town.
//!
//! The window's answers are the engine's: [`Open`] runs it, each input answering what its host
//! does next ([`Answer`]):
//!
//! - **Trade** on screen 0: the engine's `MarketAnswer::Trade` of the pair's lots (the bar's
//!   amount: the original's slider counts the wanted units when a lot gives one and the given
//!   units when it takes one, a lot either way); on screen 1 its `Transfer` of the amount to the
//!   recipient. The host sends it and gives the window the engine's view after it
//!   ([`Open::after`]): the picks cleared, the treasury the view tells, the trader's bargain.
//! - **OK** (Enter, Escape): the engine's `MarketAnswer::Leave`: the decision closed, the window
//!   with it.
//! - **The rates and the most are the engine's:** the labels and the amounts lay out the view's
//!   lots (no price computed here); the bar's most is the treasury over a lot's given count, the
//!   range the engine checks again (ADV-MKT-003, -004).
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
use h3_ui::market::{self as ui, Hints, Lot, Market, MarketLayout, Screen, Texts};
use h3_ui::message::Key;
use h3_ui::text::{Args, Catalogue};

/// The string catalogue's keys the window shows texts by (`clients/text/keys.toml`).
pub const KEYS: [&str; 26] = [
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
        MarketScreen::Sell | MarketScreen::Buy | MarketScreen::SellArtifact => None,
    }
}

/// The screen the client opens `window` on: its first, when every screen of it is built (E24 M6
/// T6d1: a Trading Post's two; a Black Market, a Freelancer's Guild and a town with its merchants
/// or guild later), none else.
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

/// What the window shows of `window` in `view`, its texts through `texts`: the title by the
/// place (a town's Marketplace, a Trading Post), each screen's buttons to the window's other
/// screens, the viewer's treasury, the pairs' lots and their offers, the recipients by colour
/// with their names (`player_colour_names`' as loaded, the first letter upper-cased:
/// `crate::finds::colour`), hints and gifts.
#[must_use]
pub fn of(texts: &Catalogue, view: &GameObservation, window: &MarketWindow) -> (Market, Texts) {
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
    ]);
    let title = match window.place {
        MarketSeen::Town { .. } => plain(TITLE_TOWN),
        MarketSeen::Object { .. } => plain(TITLE_POST),
    };
    let market = Market {
        title,
        buttons,
        treasury: treasury(view),
        lots,
        recipients,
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

/// What the engine's view after a command left of the window ([`Open::after`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum After {
    /// Still open.
    Shown,
    /// Closed (the engine's decision closed).
    Closed,
}

/// The market window open: the window, the screen the engine's answer was sent from, and the
/// mouse as the inputs left it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The window, its host's to drive (`h3_ui::market::Open`).
    pub window: ui::Open,
    /// A trade or a transfer sent, its answer not given yet.
    sent: bool,
    /// The transfer's recipients by the engine's players, in the window's order.
    players: Vec<u8>,
    mouse: [i32; 2],
}

/// The window of the engine's open market in `view` laid out with `layout`, its texts through
/// `texts`, at the window's place in the colours of `player` (the viewing player's), on the
/// window's first screen. None without an open market the client draws ([`drawn`]).
#[must_use]
pub fn open(
    texts: &Catalogue,
    view: &GameObservation,
    (layout, player): (&MarketLayout, u8),
) -> Option<Open> {
    let window = market(view)?;
    let first = first_screen(window)?;
    let (market, shown) = of(texts, view, window);
    Some(Open {
        window: ui::Open::new(layout, (&market, &shown), first, (ui::PLACE, player)),
        sent: false,
        players: window.recipients.clone(),
        mouse: [0, 0],
    })
}

impl Open {
    /// The engine's view `view` after the host sent the [`Answer::Command`] (taken or refused
    /// alike): the market still open shows the treasury the view tells, a trade's or a transfer's
    /// picks cleared; closed, the window closes.
    pub fn after(&mut self, view: &GameObservation) -> After {
        if market(view).is_none() {
            return After::Closed;
        }
        if core::mem::take(&mut self.sent) {
            self.window.traded(treasury(view));
        } else {
            self.window.treasury(treasury(view));
        }
        After::Shown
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
    /// button held follows it. Whether anything changed.
    pub fn moved(&mut self, point: [i32; 2]) -> bool {
        self.mouse = point;
        let hovered = self.window.hover(point);
        let answer = self.window.moved(point);
        hovered || answer != ui::Answer::Nothing
    }

    /// The left button pressed at `point`: a pick, the bar, a button down; its event a move there
    /// too after it.
    pub fn press(&mut self, point: [i32; 2]) -> Answer {
        self.mouse = point;
        let answer = self.window.press(point);
        let answer = self.answer(answer);
        let hovered = self.window.hover(point);
        Self::or_changed(answer, hovered)
    }

    /// The left button released: the bar's step, a button's click (Trade's trade or transfer,
    /// Max, a screen, OK's leave); its event a move at the mouse too after it.
    pub fn release(&mut self) -> Answer {
        let answer = self.window.release();
        let answer = self.answer(answer);
        let hovered = self.window.hover(self.mouse);
        Self::or_changed(answer, hovered)
    }

    /// The right button released: a button the mouse holds clicks as by the left one (the right
    /// press itself does nothing: no item has a right-click text).
    pub fn right_release(&mut self) -> Answer {
        let answer = self.window.right_release();
        self.answer(answer)
    }

    /// A key down by the original's scan code `scan` (`by` the key whose release clicks): Enter
    /// and Escape OK's.
    pub fn key(&mut self, scan: Scan, by: &str) -> Answer {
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

    /// The draw list (in `players`' colours).
    #[must_use]
    pub fn draws(&self, players: &str) -> Vec<h3_ui::ui::Draw> {
        self.window.draws(players)
    }

    /// The boxes shown: the window's.
    #[must_use]
    pub fn boxes(&self) -> Vec<[i32; 4]> {
        let [x, y] = self.window.window.dialog.place;
        let [w, h] = ui::SIZE;
        alloc::vec![[x, y, w, h]]
    }
}
