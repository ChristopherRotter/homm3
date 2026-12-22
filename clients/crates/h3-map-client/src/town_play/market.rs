//! The market's window over play's town screen (E24 M7 T6e3, `docs/epics/E24-design-m7.md` §7.75;
//! `MCL-STUB-7` narrowed): M6's `crate::market_play::Market` in place of the notice at the
//! Marketplace, the Artifact Merchants and the Freelancer's Guild ([`Ask::Market`]):
//!
//! - **The opening:** `TownCommand::Market` through the session (a refusal or an error told: the
//!   model's window closed at once), the window laid out from the engine's decision on the screen
//!   the building opens ([`Place::Town`], the original's buttons of the town's faction); one that
//!   does not lay out told, the decision left. On another player's turn (the guild and, since
//!   MCL-Q315 (a), the merchants with the stock the town screen's answer tells, design-m7 §7.88;
//!   the Marketplace's click nothing: the model's) laid out read-only, nothing sent
//!   ([`Place::Waiting`]); the merchants not told (a server's answer not come yet) opens none.
//! - **While it shows** every input is its own (its answers the session's), the model given the
//!   mouse's point; what shows topmost told to the model (`Screen::window_top`).
//! - **Its close:** after a trade, a transfer, a sale or a purchase the facts after it from the
//!   view (the resource bar, the visitor's bar: `resource_bar_redraw` and the click's end,
//!   0x5D38A1 to 0x5D3DE6), then the model's close.
//!
//! [`Ask::Market`]: h3_map_view::town::sequence::Ask::Market

use h3_protocol::wire::game::{Answer as WireAnswer, GameCommand, MarketAnswer, TownCommand};
use h3_sdl::{Event, Key as SdlKey};
use h3_ui::market::Screen as Page;

use h3_map_view::town::sequence::{Input, Key, Timed};

use super::{Bars, Hosted};
use crate::dialogs::Input as Given;
use crate::market_play::{Fixed, Market, Place};

/// The model's input of the window's `given`: the mouse's moves and buttons, Enter and Escape;
/// none for another.
fn model_input(given: &Given) -> Option<Input> {
    let Given::Event(event, _) = given else {
        return None;
    };
    match *event {
        Event::Pointer(Some((x, y))) => Some(Input::Pointer([x, y])),
        Event::Click { down, at: (x, y) } => Some(if down {
            Input::Press([x, y])
        } else {
            Input::Release([x, y])
        }),
        Event::Key(SdlKey::Return) => Some(Input::KeyDown(Key::Return)),
        Event::KeyUp(SdlKey::Return) => Some(Input::KeyUp(Key::Return)),
        Event::Key(SdlKey::Escape) => Some(Input::KeyDown(Key::Escape)),
        Event::KeyUp(SdlKey::Escape) => Some(Input::KeyUp(Key::Escape)),
        _ => None,
    }
}

impl<'f> Hosted<'f, '_> {
    /// The market's window of the town shown opened on the screen `first` at the model's `at` and
    /// the host's `now` (the module's documentation).
    pub(super) fn market_open(&mut self, at: u32, first: Page, now: u64) {
        match self.market_laid(first, now) {
            Ok(mut market) => {
                market.pointed(self.mouse);
                self.lines.push(format!(
                    "at {at} ms: the market's window opened on {first:?}"
                ));
                self.pending_market = Some(market);
            }
            Err(why) => self
                .lines
                .push(format!("at {at} ms: the market's window: {why}")),
        }
    }

    /// The window [`Self::market_open`] opens, or why none.
    fn market_laid(&mut self, first: Page, now: u64) -> Result<Market<'f>, String> {
        let place = self.shown();
        let view = self.s.view().ok_or("the session gives no view")?;
        let bars = Bars::of(&view, self.facts, place).ok_or("the town is not in the list")?;
        let faction = (self.facts.towns.get(place))
            .map(|t| t.faction)
            .ok_or("the town has no facts")?;
        let fixed = Fixed {
            layout: self.fixed.layout,
            archives: self.kit.archives(),
            tables: self.fixed.battle,
            art: self.fixed.tables,
            manifest: self.fixed.manifest,
            catalogue: self.fixed.texts,
            player: self.fixed.colour,
            bugs: self.fixed.bugs,
        };
        let town = bars.town;
        if self.fixed.waiting {
            let hero = bars.heroes[1].ok_or("no visitor in the view")?;
            // The merchants' stock is the engine's to tell, for the visitor in the view.
            let told = (self.facts.screens.iter())
                .find(|&&(t, _)| t == town)
                .and_then(|(_, screen)| screen.merchants.as_ref())
                .filter(|m| m.hero == hero);
            let merchants = match first {
                Page::Buy => Some(told.ok_or("the merchants' stock is not told")?),
                _ => None,
            };
            let place = Place::Waiting {
                first,
                faction,
                town,
                hero,
                merchants,
            };
            return Market::open_on(&*self.s, fixed, place);
        }
        let command = GameCommand::Town {
            command: TownCommand::Market { town },
        };
        if let Some(why) = self.s.manage(now, command)? {
            return Err(format!("refused: {why}"));
        }
        Market::open_on(&*self.s, fixed, Place::Town { first, faction }).or_else(|why| {
            // The engine's decision left: nothing shows it.
            let leave = WireAnswer::Market {
                answer: MarketAnswer::Leave {},
            };
            self.s.answer(now, leave)?;
            Err(why)
        })
    }

    /// The window's `given` input at the model's `t` and the host's `now` while the market's window
    /// shows (the module's documentation).
    pub(super) fn market_input(&mut self, t: u32, given: &Given, now: u64) {
        let at = t.max(self.screen.now() + 1);
        let inputs: Vec<Timed> = (model_input(given).into_iter())
            .map(|input| Timed { at, input })
            .collect();
        if let Err(why) = self.screen.play(&inputs, at) {
            self.lines.push(why.to_string());
        }
        let Some(market) = self.market.as_mut() else {
            return;
        };
        let top = market.top();
        market.input(&mut *self.s, given, now);
        let lines = market.report();
        let (changed, closed, shown) = (market.changed(), market.closed().is_some(), market.top());
        self.lines
            .extend(lines.into_iter().map(|l| format!("at {at} ms: {l}")));
        if closed {
            self.market_closed(at);
        } else if shown != top {
            self.screen.window_top(at, shown);
        } else if changed {
            self.screen.window_changed(at);
        }
        self.read();
    }

    /// The market's window closed at the model's `at` (the module's documentation).
    fn market_closed(&mut self, at: u32) {
        let took = self.market.take().is_some_and(|market| {
            // The press samples of the input that closed it (its OK's).
            let mut market = market;
            self.heard.extend(market.sounds());
            market.sent()
        });
        let place = self.shown();
        let took = took && self.give_after(at, place);
        self.lines.push(format!(
            "at {at} ms: the market's window closed{}",
            if took { " after a trade" } else { "" }
        ));
        if let Err(why) = self.screen.window_closed(at, took) {
            self.lines.push(why.to_string());
        }
    }
}
