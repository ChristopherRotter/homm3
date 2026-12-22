//! The market's window over play's town screen (E24 M7 T6e3, design-m7 §7.75) through play's
//! session, on the installation's archives (skipped without them): the Marketplace's trade and
//! transfer, the merchants' purchase and sale, the guild's sale, the refusals' boxes, another
//! player's turn (each on a game of its own), the window dropped by a kept message.

use h3_protocol::wire::game::{GameObservation, MarketScreen};
use h3_sdl::{Event, Key};

use super::{AT, Drawn, Late, Plan, click, key, open_first, point, told, with_town};
use crate::dialogs::{Dialog, Input};
use crate::town_play::{Fixed, Hosted};
use crate::window::{Ended, Session};

const DUNGEON: &str = include_str!("../../../../../../map/town/situations/dungeon-market.toml");
const DUNGEON_NONE: &str =
    include_str!("../../../../../../map/town/situations/dungeon-market-none.toml");
const STRONGHOLD: &str =
    include_str!("../../../../../../map/town/situations/stronghold-market.toml");

/// The buildings' points (the sequences'): the Dungeon's Marketplace and merchants, the
/// Stronghold's Marketplace and guild.
const MARKETPLACE: (i32, i32) = (714, 354);
const MERCHANTS: (i32, i32) = (771, 312);
const STRONGHOLD_MARKETPLACE: (i32, i32) = (463, 323);
const GUILD: (i32, i32) = (511, 306);
/// The window's: gold in each panel, Max, Trade, OK, the buttons to screens 0 or 4, 1 and 2 or 3.
const GOLD_GIVEN: (i32, i32) = (257, 376);
const GOLD_WANTED: (i32, i32) = (545, 376);
const MAX: (i32, i32) = (360, 539);
const TRADE: (i32, i32) = (438, 539);
const TRADE_ARTIFACT: (i32, i32) = (400, 539);
const OK: (i32, i32) = (647, 539);
const TO_RESOURCES: (i32, i32) = (647, 470);
const TO_TRANSFER: (i32, i32) = (150, 540);
const TO_ARTIFACTS: (i32, i32) = (150, 470);

/// `test` on Red's first town's screen opened over `s` with its screen's facts asked first, as
/// play asks them (`waiting`: on another player's turn), drawn after it.
fn on_screen(
    drawn: &Drawn<'_>,
    s: &mut dyn Session,
    waiting: bool,
    test: impl FnOnce(&mut Hosted<'_, '_>),
) {
    let first = s.view().unwrap().towns[0].town;
    let answer = s.town_screen(first).unwrap().unwrap();
    let screens: Vec<_> = answer.into_iter().map(|answer| (first, answer)).collect();
    let (chain, kit, halls) = drawn.opened(&*s, &screens);
    let fixed = Fixed {
        waiting,
        ..drawn.fixed(&halls)
    };
    let bugs = h3_render::Bugs::Original;
    let mut town = Hosted::open(&chain, kit, (s, fixed), AT, (true, bugs), &[]).unwrap();
    town.tick(400);
    test(&mut town);
    let mut pixels =
        h3_render::screen::Screen::new(800, 600, h3_map_view::compose::FORMAT).unwrap();
    town.draw(&mut pixels).unwrap();
}

/// A right press at `at` held at the host's `now`, or its release.
fn right(town: &mut dyn Dialog, now: u64, at: Option<(i32, i32)>) {
    if let Some(at) = at {
        town.input(&point(at), now);
        town.input(&Input::Event(Event::Key(Key::RightButton), None), now);
    } else {
        town.input(&Input::Event(Event::KeyUp(Key::RightButton), None), now);
    }
}

/// Red's visitor's army in `view`, its counts by slot.
fn army(view: &GameObservation) -> Vec<(u8, u32)> {
    (view.adventure.heroes.iter())
        .filter(|h| (h.pos.x, h.pos.y) == (18, 20))
        .filter_map(|h| h.own.as_ref())
        .flat_map(|own| own.army.iter().map(|s| (s.slot, s.count)))
        .collect()
}

#[test]
fn the_marketplace_trades_gives_and_sells_through_the_session() {
    with_town(DUNGEON, "market-dungeon", |drawn, s| {
        open_first(drawn, s);
        let before = s.view().unwrap().treasury;
        on_screen(drawn, s, false, |town| {
            click(town, 500, MARKETPLACE);
            let lines = town.report();
            assert!(told(&lines, "opened on Resources"), "{lines:?}");
            // Wood for gold, all of it; then ore to Blue.
            click(town, 600, (174, 218));
            click(town, 700, GOLD_WANTED);
            click(town, 800, MAX);
            click(town, 900, TRADE);
            click(town, 1_000, TO_TRANSFER);
            click(town, 1_100, (340, 218));
            click(town, 1_200, (462, 129));
            click(town, 1_300, MAX);
            click(town, 1_400, TRADE);
            let lines = town.report();
            assert!(told(&lines, "Trade { give: 0"), "{lines:?}");
            assert!(told(&lines, "Transfer {"), "{lines:?}");
            assert!(!told(&lines, "refused"), "{lines:?}");
            assert!(!town.sounds().is_empty(), "the presses");
            // The merchants' screens by its button: an artifact bought, the Helm sold.
            click(town, 1_500, TO_ARTIFACTS);
            click(town, 1_600, GOLD_GIVEN);
            click(town, 1_700, (462, 218));
            click(town, 1_800, TRADE_ARTIFACT);
            right(town, 1_900, Some((545, 218)));
            assert!(town.hides_cursor(), "an entry's box held");
            right(town, 1_950, None);
            assert!(!town.hides_cursor());
            click(town, 2_000, TO_ARTIFACTS);
            click(town, 2_100, (270, 101));
            click(town, 2_200, GOLD_WANTED);
            click(town, 2_300, TRADE_ARTIFACT);
            let lines = town.report();
            assert!(told(&lines, "Buy {"), "{lines:?}");
            assert!(told(&lines, "SellArtifact {"), "{lines:?}");
            click(town, 2_400, OK);
            let lines = town.report();
            assert!(told(&lines, "closed after a trade"), "{lines:?}");
            // The mouse where OK's click left it: a right press without a move is the bar's (an
            // empty slot: nothing), not the Marketplace's.
            town.input(&Input::Event(Event::Key(Key::RightButton), None), 2_500);
            assert!(!town.hides_cursor(), "no building's box");
        });
        let after = s.view().unwrap();
        assert!(after.decision.is_none(), "left");
        assert_eq!((after.treasury[0], after.treasury[2]), (0, 0));
        assert_ne!(after.treasury[6], before[6]);
    });
}

#[test]
fn a_purchase_that_completes_a_combination_asks_and_assembles_it_at_the_close() {
    // E24 M6 T6h's question (design-m6 §6.48) over the town's window (design-m7 §7.87): the
    // visitor wearing the Collar and the Cape of Conjuring (76, 78) buys the merchants' Ring (77):
    // the Ring of the Magi's (139) question over the window; its yes the engine's assembly once
    // OK left the market, the bars' facts after it.
    let worn = "worn = [[0, 19], [1, 78], [2, 76]]";
    let text = DUNGEON.replace("worn = [[0, 19]]", worn);
    assert_ne!(text, DUNGEON);
    with_town(&text, "market-combination", |drawn, s| {
        open_first(drawn, s);
        on_screen(drawn, s, false, |town| {
            click(town, 500, MERCHANTS);
            click(town, 600, GOLD_GIVEN);
            click(town, 700, (462, 218));
            click(town, 800, TRADE_ARTIFACT);
            let lines = town.report();
            assert!(told(&lines, "Buy { entry: 0"), "{lines:?}");
            assert!(told(&lines, "box told: OkCancel"), "{lines:?}");
            key(town, 900, Key::Return);
            let lines = town.report();
            assert!(told(&lines, "139's question answered yes"), "{lines:?}");
            assert!(!told(&lines, "assembled"), "{lines:?}");
            click(town, 1_000, OK);
            let lines = town.report();
            assert!(told(&lines, "the combination 139 assembled"), "{lines:?}");
            assert!(told(&lines, "closed after a trade"), "{lines:?}");
        });
        let after = s.view().unwrap();
        assert!(after.decision.is_none());
        let hero = (after.adventure.heroes.iter())
            .find(|h| (h.pos.x, h.pos.y) == (18, 20))
            .unwrap();
        let details = h3_map_view::gained::details(&after, hero.id).unwrap();
        let worn: Vec<u16> = (details.worn.iter().flatten().map(|a| a.artifact)).collect();
        assert!(worn.contains(&139) && !worn.contains(&77), "{worn:?}");
    });
}

#[test]
fn the_guild_sells_the_visitor_s_stacks_and_the_bar_shows_it() {
    with_town(STRONGHOLD, "market-stronghold", |drawn, s| {
        open_first(drawn, s);
        let before = s.view().unwrap();
        assert_eq!(army(&before), [(0, 20), (1, 12), (2, 5)]);
        on_screen(drawn, s, false, |town| {
            click(town, 500, GUILD);
            let lines = town.report();
            assert!(told(&lines, "opened on Sell"), "{lines:?}");
            right(town, 600, Some((257, 158)));
            assert!(town.hides_cursor(), "a slot's creature dialog held");
            right(town, 650, None);
            click(town, 700, (174, 158));
            click(town, 800, GOLD_WANTED);
            click(town, 900, MAX);
            click(town, 1_000, TRADE);
            // To screen 0 and back by its own button to the guild.
            click(town, 1_100, TO_RESOURCES);
            click(town, 1_200, TO_RESOURCES);
            click(town, 1_300, (257, 158));
            assert!(!town.report().is_empty());
            key(town, 1_400, Key::Escape);
            let lines = town.report();
            assert!(told(&lines, "closed after a trade"), "{lines:?}");
            assert!(!town.boxed());
        });
        let after = s.view().unwrap();
        assert_eq!(army(&after), [(1, 12), (2, 5)]);
        assert!(after.treasury[6] > before.treasury[6]);
    });
}

#[test]
fn without_a_visitor_the_merchants_click_shows_a_box_and_sends_nothing() {
    with_town(DUNGEON_NONE, "market-none", |drawn, s| {
        open_first(drawn, s);
        on_screen(drawn, s, false, |town| {
            click(town, 500, MERCHANTS);
            assert!(town.boxed(), "GENRLTXT 274");
            key(town, 600, Key::Return);
            assert!(!town.boxed());
            assert!(!told(&town.report(), "market"));
            // The Marketplace opens without a hero: its two screens alone.
            click(town, 700, MARKETPLACE);
            assert!(told(&town.report(), "opened on Resources"));
            click(town, 800, TO_ARTIFACTS);
            click(town, 900, OK);
            let lines = town.report();
            assert!(told(&lines, "the market's window closed"), "{lines:?}");
            assert!(!told(&lines, "after a trade"), "{lines:?}");
        });
        assert!(s.view().unwrap().decision.is_none());
    });
}

#[test]
fn on_another_players_turn_the_guild_and_the_merchants_are_read_only() {
    // Each on a game of its own: nothing sold before (T6E-9).
    with_town(STRONGHOLD, "market-waiting", |drawn, s| {
        assert_eq!(s.end_turn(0).unwrap(), Ended::Left);
        let before = s.view().unwrap();
        on_screen(drawn, s, true, |town| {
            click(town, 500, STRONGHOLD_MARKETPLACE);
            assert!(!told(&town.report(), "market"), "the Marketplace's click");
            click(town, 600, GUILD);
            let lines = town.report();
            assert!(told(&lines, "opened on Sell"), "{lines:?}");
            assert!(!told(&lines, "Market {"), "no command: {lines:?}");
            click(town, 700, (174, 158));
            click(town, 800, GOLD_WANTED);
            click(town, 900, MAX);
            click(town, 1_000, TRADE);
            let lines = town.report();
            assert!(!told(&lines, "Sell {"), "its Trade disabled: {lines:?}");
            click(town, 1_100, OK);
            let lines = town.report();
            assert!(told(&lines, "the market's window closed"), "{lines:?}");
            assert!(!told(&lines, "after a trade"), "{lines:?}");
        });
        let after = s.view().unwrap();
        assert_eq!(
            (army(&after), &after.treasury),
            (army(&before), &before.treasury)
        );
    });
    // MCL-Q315 (a): the merchants' window from the engine's told stock; a purchase the treasury
    // pays (the picks of the turn's own test) sends nothing.
    with_town(DUNGEON, "market-waiting-merchants", |drawn, s| {
        assert_eq!(s.end_turn(0).unwrap(), Ended::Left);
        let before = s.view().unwrap();
        on_screen(drawn, s, true, |town| {
            click(town, 400, MARKETPLACE);
            assert!(!told(&town.report(), "market"), "the Marketplace's click");
            click(town, 500, MERCHANTS);
            let lines = town.report();
            assert!(told(&lines, "opened on Buy"), "{lines:?}");
            assert!(!told(&lines, "Market {"), "no command: {lines:?}");
            click(town, 600, GOLD_GIVEN);
            click(town, 700, (462, 218));
            click(town, 800, TRADE_ARTIFACT);
            click(town, 900, TO_ARTIFACTS);
            click(town, 920, (270, 101));
            click(town, 940, GOLD_WANTED);
            click(town, 960, TRADE_ARTIFACT);
            let lines = town.report();
            assert!(!told(&lines, "Buy {"), "its Trade disabled: {lines:?}");
            assert!(!told(&lines, "SellArtifact {"), "{lines:?}");
            key(town, 1_000, Key::Escape);
            let lines = town.report();
            assert!(told(&lines, "the market's window closed"), "{lines:?}");
            assert!(!told(&lines, "after a trade"), "{lines:?}");
            // Open again and dropped by a kept message.
            click(town, 1_100, MERCHANTS);
            assert!(told(&town.report(), "opened on Buy"));
            town.cancel(1_200, "the test's message");
        });
        let after = s.view().unwrap();
        assert_eq!(after.treasury, before.treasury);
        assert!(after.decision.is_none());
    });
}

#[test]
fn the_merchants_not_told_open_no_window_on_another_players_turn() {
    // MCL-Q315: a server's answer not come yet: the click told and no window, the town at once
    // again; once it came the next click opens it.
    with_town(DUNGEON, "market-waiting-untold", |drawn, s| {
        assert_eq!(s.end_turn(0).unwrap(), Ended::Left);
        let (chain, kit, halls) = drawn.opened(&*s, &[]);
        let plan = Plan::default();
        plan.screens.set(u32::MAX);
        let mut late = Late {
            inner: s,
            plan: &plan,
        };
        let fixed = Fixed {
            waiting: true,
            ..drawn.fixed(&halls)
        };
        let given = (&mut late as &mut dyn Session, fixed);
        let bugs = h3_render::Bugs::Original;
        let mut town = Hosted::open(&chain, kit, given, AT, (true, bugs), &[]).unwrap();
        town.tick(400);
        click(&mut town, 500, MERCHANTS);
        let lines = town.report();
        assert!(told(&lines, "stock is not told"), "{lines:?}");
        plan.screens.set(0);
        town.tick(600);
        click(&mut town, 700, MERCHANTS);
        let lines = town.report();
        assert!(told(&lines, "opened on Buy"), "{lines:?}");
    });
}

#[test]
fn the_engine_s_window_is_the_one_shown() {
    // The merchants' screens are the engine's decision's while it shows.
    with_town(DUNGEON, "market-engine", |drawn, s| {
        open_first(drawn, s);
        on_screen(drawn, s, false, |town| {
            click(town, 500, MERCHANTS);
            assert!(told(&town.report(), "opened on Buy"));
        });
        // Left open by the test: the decision with its screens, the visitor's.
        let view = s.view().unwrap();
        let window = h3_map_view::market::market(&view).unwrap();
        assert!(window.screens.contains(&MarketScreen::Buy) && window.hero.is_some());
    });
}
