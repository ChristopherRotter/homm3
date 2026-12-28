//! `h3_map_view::market` (E24 M6 T6d1, `docs/epics/E24-design-m6.md` §6.37): the market window of
//! the engine's open market, on an observation the engine makes of a writer's map with the
//! repository's packs (no original data, an invented pack), its decision written: the title, the
//! screens' buttons, the treasury, the lots and offers, the recipients, the engine's answers;
//! since E24 M6 T6d2 (§6.38) a Freelancer's Guild's: the hero's army, its lots and offers, the
//! sale, the army after it, the right press's held dialog; since E24 M6 T6d3a (§6.39) a Black
//! Market's: the stock, its prices and offers, the purchase, the stock after it, a refusal, the
//! right press's artifact; since E24 M6 T6d3b (§6.40) a town's screen 3: the hero's artifacts by
//! the original's positions, their prices and offers, the sale by place, the artifacts after it,
//! the war machines' box, the right press's artifact with its spell, the arrows' keys.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, writer};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::market::{self, After, Answer, Held, Sale};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{
    Amount, Answer as WireAnswer, ArmyStack, Artifact as WornArtifact, ArtifactPlace, ArtifactSale,
    Decision, GameCommand, GameObservation, HeroLook, Lot, MarketAnswer, MarketScreen, MarketSeen,
    MarketWindow, ObjectRef, OwnLook, Pos, ResourceLot, SaleLots, StockEntry, TownCommand,
    TradeLot,
};
use h3_render::Bugs;
use h3_ui::edit::{ESCAPE, LEFT, RETURN, RIGHT, Scan};
use h3_ui::market::{self as ui, Screen};
use h3_ui::message::{self, MessageBox};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::{Button, Dialog, Frames, Item, Shown};

const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2 },
    { at = [30, 30], owner = 1, class = 9 },
    { at = [30, 4], owner = 3, class = 9 },
]
towns = [{ at = [16, 12], faction = 0, owner = 1, buildings = "fort" }]
view = [0, 0, 0]
"#;

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// An invented pack: the window's texts by their records, the names by their numbers.
fn catalogue() -> Catalogue {
    let json = r#"{ "map": { "market": { "title": { "town": "159", "post": "160", "guild": "Guild",
            "black": "350", "merchants": "Merchants" },
        "purchase": "the {{artifact}} for {{price}} {{unit}} of {{resource}}",
        "buy-hint": { "trade": "610", "resources": "611", "transfer": "612", "sale": "613",
            "exit": "614" },
        "offer": "{{take}} {{take_unit}} of {{wanted}} for {{give}} {{give_unit}} of {{given}}",
        "units": "units", "unit": "unit", "bargain": "163", "welcome": "164", "none": "165",
        "gift": "{{resource}} to {{colour}}", "more": "167", "give-away": "168",
        "available": "169", "players": "170", "player": "{{colour}} player", "kingdom": "271",
        "hint": { "trade": "595", "max": "596", "transfer": "597", "artifacts": "598",
            "creatures": "599", "exit": "600" },
        "gift-hint": { "trade": "603", "max": "604", "resources": "605", "artifacts": "606",
            "exit": "607" },
        "sale": "{{take}} {{take_unit}} of {{wanted}} for {{give}} {{creature}}",
        "creatures": "{{hero}}'s Creatures",
        "sale-hint": { "trade": "624", "max": "625", "resources": "626", "transfer": "627",
            "exit": "628" },
        "sale-offer": "{{price}} {{unit}} of {{resource}} for your {{artifact}}",
        "hero-artifacts": "{{hero}}'s Artifacts", "untradable": "22",
        "sell-hint": { "trade": "617", "resources": "618", "transfer": "619",
            "artifacts": "620", "exit": "621" } } },
        "creature": { "70_one": "Troglodyte", "70_other": "Troglodytes", "72_one": "Harpy",
            "72_other": "Harpies", "74_one": "Beholder", "74_other": "Beholders" },
        "resource": { "0": "Wood", "1": "Mercury", "6": "Gold" },
        "artifact": { "1": "Scroll", "4": "Ballista", "8": "Sword", "19": "Helm",
            "20": "Skull", "39": "Ring", "45": "Eye" },
        "player-colour": { "1": "blue", "3": "green" } }"#;
    Catalogue {
        packs: vec![Pack::from_json("en", json).unwrap()],
    }
}

fn templates() -> Vec<ObjectTemplate> {
    let castle = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                  001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";
    vec![ObjectTemplate::from_objects_txt(castle).unwrap()]
}

/// Red's first observation on [`MAP`].
fn game() -> GameObservation {
    let rules = rules();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    observe(&state, rules, Viewer::Player(PlayerId::new(0)))
}

fn layout() -> AdventureLayout {
    AdventureLayout::parse(include_str!("../../../map/layouts/adventure.toml")).unwrap()
}

fn lot(give: u16, take: u16, (g, t): (u32, u32)) -> TradeLot {
    TradeLot {
        give,
        take,
        lot: Lot { give: g, take: t },
    }
}

/// `view` with a market open at `place` showing `screens`, wood for gold one for 75 and gold for
/// mercury 1 667 for one, the recipients the players 1 and 2 (Blue and Green).
fn trading(view: &mut GameObservation, place: MarketSeen, screens: Vec<MarketScreen>) {
    view.decision = Some(Decision::Market {
        market: MarketWindow {
            hero: Some(view.hero_list[0]),
            place,
            screens,
            count: 5,
            trades: vec![lot(0, 6, (1, 75)), lot(6, 1, (1667, 1))],
            sales: Vec::new(),
            stock: Vec::new(),
            artifact_sales: Vec::new(),
            recipients: vec![1, 2],
        },
    });
    view.treasury = vec![20, 10, 20, 10, 10, 10, 20_000];
}

fn post() -> MarketSeen {
    MarketSeen::Object {
        object: ObjectRef {
            object_type: 99,
            anchor: Pos {
                x: 11,
                y: 9,
                level: 0,
            },
        },
    }
}

fn both() -> Vec<MarketScreen> {
    vec![MarketScreen::Trade, MarketScreen::Transfer]
}

/// The creatures' original numbers: their handles in these tests.
fn numbers(handle: u16) -> Option<u16> {
    Some(handle)
}

fn opened() -> (market::Open, GameObservation) {
    let mut view = game();
    trading(&mut view, post(), both());
    let open = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    (open, view)
}

/// The centre of item `id` on the screen.
fn centre(open: &market::Open, id: u16) -> [i32; 2] {
    let window = &open.window.window;
    let [px, py] = window.dialog.place;
    let ([x, y], [w, h]) = window.dialog.item(id).and_then(Item::area).unwrap();
    [px + x + w / 2, py + y + h / 2]
}

fn click(open: &mut market::Open, id: u16) -> Answer {
    let at = centre(open, id);
    open.moved(at);
    let pressed = open.press(at);
    match open.release() {
        Answer::Nothing => pressed,
        other => other,
    }
}

fn command(answer: MarketAnswer) -> Answer {
    Answer::Command(GameCommand::Answer {
        answer: WireAnswer::Market { answer },
    })
}

#[test]
fn the_view_s_market_is_laid_out_with_its_lots_and_recipients() {
    let mut view = game();
    assert!(market::market(&view).is_none());
    assert!(
        market::open(
            (&catalogue(), &numbers, &Sale::default()),
            &view,
            (&layout().market, 0)
        )
        .is_none()
    );
    trading(&mut view, post(), both());
    let window = market::market(&view).unwrap();
    assert!(market::drawn(window));
    let (shown, texts) = market::of((&catalogue(), &numbers, &Sale::default()), &view, window);
    assert_eq!(shown.title, "160");
    assert_eq!(
        shown.buttons,
        [(Screen::Resources, 1), (Screen::Transfer, 0)]
    );
    assert_eq!(shown.treasury[6], 20_000);
    assert_eq!(
        shown.lots.get(&(6, 1)),
        Some(&ui::Lot {
            give: 1667,
            take: 1
        })
    );
    assert_eq!(shown.recipients, [1, 3]);
    assert_eq!(
        texts.offers.get(&(0, 6)).unwrap(),
        "75 units of Gold for 1 unit of Wood"
    );
    assert_eq!(
        texts.offers.get(&(6, 1)).unwrap(),
        "1 unit of Mercury for 1667 units of Gold"
    );
    assert_eq!(texts.gifts.get(&(0, 3)).unwrap(), "Wood to Green");
    assert_eq!(texts.recipient.get(&1).unwrap(), "Blue player");
    assert_eq!(texts.hints.get(&1).unwrap().to.get(&0).unwrap(), "605");
    assert_eq!(texts.names[0], "Wood");
    // A town's is the Marketplace's.
    trading(&mut view, MarketSeen::Town { town: 0 }, both());
    let (town, _) = market::of(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        market::market(&view).unwrap(),
    );
    assert_eq!(town.title, "159");
    // An empty window is not drawn (since T6d3b every screen is built).
    trading(&mut view, post(), Vec::new());
    assert!(!market::drawn(market::market(&view).unwrap()));
    let none = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    );
    assert!(none.is_none());
    assert_eq!(
        market::screen(MarketScreen::SellArtifact),
        Some(Screen::SellArtifact)
    );
    assert_eq!(
        market::screen(MarketScreen::Transfer),
        Some(Screen::Transfer)
    );
}

#[test]
fn a_trade_is_the_engine_s_and_its_view_after_clears_the_picks() {
    let (mut open, mut view) = opened();
    assert_eq!(open.boxes(), [[100, 3, 601, 593]]);
    assert_eq!(click(&mut open, ui::GIVE), Answer::Changed);
    assert_eq!(click(&mut open, ui::TAKE + 6), Answer::Changed);
    assert_eq!(click(&mut open, ui::MAX), Answer::Changed);
    assert_eq!(open.sounds().len(), 1);
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::Trade {
            give: 0,
            take: 6,
            lots: 20
        })
    );
    view.treasury = vec![0, 10, 20, 10, 10, 10, 21_500];
    assert_eq!(open.after(&catalogue(), &view), After::Shown);
    assert_eq!(open.window.given(), None);
    assert_eq!(open.window.market().treasury[6], 21_500);
    // A view without a trade sent: the treasury alone.
    view.treasury[6] = 1;
    assert_eq!(open.after(&catalogue(), &view), After::Shown);
    assert_eq!(open.window.market().treasury[6], 1);
    // The leave: the decision closed.
    let by = format!("{RETURN:#x}");
    assert_eq!(open.key(Scan::plain(RETURN), &by), Answer::Changed);
    assert_eq!(open.key_up(&by), command(MarketAnswer::Leave {}));
    view.decision = None;
    assert_eq!(open.after(&catalogue(), &view), After::Closed);
    // Other keys nothing; Escape OK's too; the draws the window's.
    assert_eq!(open.key(Scan::plain(0x30), "b"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(ESCAPE), "esc"), Answer::Changed);
    assert!(!open.draws("players.pal").is_empty());
}

#[test]
fn a_transfer_names_the_engine_s_player() {
    let (mut open, _) = opened();
    assert_eq!(click(&mut open, ui::TO_SCREEN + 1), Answer::Changed);
    assert_eq!(open.window.screen(), Screen::Transfer);
    click(&mut open, ui::RECIPIENTS + 1);
    click(&mut open, ui::GIVE + 6);
    click(&mut open, ui::MAX);
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::Transfer {
            resource: 6,
            amount: 20_000,
            to: 2
        })
    );
    // The right button's release over nothing held: nothing; a hover over an item: changed.
    assert_eq!(open.right_release(), Answer::Nothing);
    assert!(open.moved(centre(&open, ui::GIVE)));
    assert!(!open.moved(centre(&open, ui::GIVE)));
    // A press that writes no line and does nothing: nothing.
    assert_eq!(open.press(centre(&open, ui::GIVE + 6)), Answer::Changed);
    assert_eq!(open.press(centre(&open, ui::GIVE + 6)), Answer::Nothing);
}

fn sale(slot: u8, lots: &[(u16, (u32, u32))]) -> SaleLots {
    SaleLots {
        slot,
        lots: (lots.iter())
            .map(|&(resource, (give, take))| ResourceLot {
                resource,
                lot: Lot { give, take },
            })
            .collect(),
    }
}

/// `view` with a Freelancer's Guild open (kind 3: screen 4 alone) for Red's hero, named Lorelei,
/// with Harpies (72) × 10, a Beholder (74) and Troglodytes (70) × 20; their lots for wood and
/// gold.
fn guild(view: &mut GameObservation) {
    let hero = view.hero_list[0];
    let own = (view.adventure.heroes.iter_mut())
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_mut())
        .unwrap();
    own.army = vec![
        ArmyStack {
            slot: 0,
            creature: 72,
            count: 10,
        },
        ArmyStack {
            slot: 1,
            creature: 74,
            count: 1,
        },
        ArmyStack {
            slot: 2,
            creature: 70,
            count: 20,
        },
    ];
    view.hero_looks.heroes.push(OwnLook {
        hero,
        look: HeroLook {
            name: Some("Lorelei".into()),
            portrait: None,
        },
    });
    view.decision = Some(Decision::Market {
        market: MarketWindow {
            hero: Some(hero),
            place: MarketSeen::Object {
                object: ObjectRef {
                    object_type: 213,
                    anchor: Pos {
                        x: 11,
                        y: 9,
                        level: 0,
                    },
                },
            },
            screens: vec![MarketScreen::Sell],
            count: 5,
            trades: Vec::new(),
            sales: vec![
                sale(0, &[(0, (3, 1)), (6, (1, 91))]),
                sale(1, &[(0, (1, 1)), (6, (1, 175))]),
                sale(2, &[(0, (7, 1)), (6, (1, 35))]),
            ],
            stock: Vec::new(),
            artifact_sales: Vec::new(),
            recipients: Vec::new(),
        },
    });
}

#[test]
fn a_guild_s_window_shows_the_hero_s_army_and_its_lots() {
    let mut view = game();
    guild(&mut view);
    let window = market::market(&view).unwrap();
    assert_eq!(market::first_screen(window), Some(Screen::Sell));
    let (shown, texts) = market::of((&catalogue(), &numbers, &Sale::default()), &view, window);
    assert!(shown.buttons.is_empty());
    assert_eq!(
        shown.army[1],
        Some(ui::Stack {
            creature: 74,
            count: 1
        })
    );
    assert_eq!(shown.army[3], None);
    assert_eq!(
        shown.sales.get(&(0, 0)),
        Some(&ui::Lot { give: 3, take: 1 })
    );
    assert_eq!(texts.guild, "Guild");
    assert_eq!(texts.creatures, "Lorelei's Creatures");
    // The offer: the creature's singular for one, its plural for more.
    assert_eq!(
        texts.sales.get(&(0, 0)).unwrap(),
        "1 unit of Wood for 3 Harpies"
    );
    assert_eq!(
        texts.sales.get(&(1, 6)).unwrap(),
        "175 units of Gold for 1 Beholder"
    );
    assert_eq!(texts.plurals.get(&2).unwrap(), "Troglodytes");
    assert_eq!(texts.hints.get(&4).unwrap().to.get(&1).unwrap(), "627");
    assert_eq!(market::screen(MarketScreen::Sell), Some(Screen::Sell));
    // A creature without an original number is left out.
    let none = |_: u16| None;
    let (shown, _) = market::of((&catalogue(), &none, &Sale::default()), &view, window);
    assert_eq!(shown.army, [None; 7]);
    // A window without a hero: no army, no hero's name.
    if let Some(Decision::Market { market }) = &mut view.decision {
        market.hero = None;
    }
    let (shown, texts) = market::of(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        market::market(&view).unwrap(),
    );
    assert_eq!(shown.army, [None; 7]);
    assert_eq!(texts.creatures, "'s Creatures");
    let open = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    assert_eq!(open.right_press(centre(&open, ui::SLOTS)), None);
}

#[test]
fn a_sale_is_the_engine_s_and_its_view_after_empties_a_slot() {
    let mut view = game();
    guild(&mut view);
    let mut open = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    assert_eq!(open.window.screen(), Screen::Sell);
    click(&mut open, ui::SLOTS + 1);
    click(&mut open, ui::TAKE + 6);
    assert_eq!(open.window.most(), 1);
    click(&mut open, ui::MAX);
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::Sell {
            slot: 1,
            take: 6,
            lots: 1
        })
    );
    // The engine's view after it: the Beholder sold, its slot empty.
    let hero = view.hero_list[0];
    let own = (view.adventure.heroes.iter_mut())
        .find(|h| h.id == hero)
        .and_then(|h| h.own.as_mut())
        .unwrap();
    own.army.retain(|s| s.slot != 1);
    view.treasury[6] += 175;
    assert_eq!(open.after(&catalogue(), &view), After::Shown);
    assert_eq!(open.window.market().army[1], None);
    assert_eq!(open.window.given(), None);
    assert!(
        open.window
            .window
            .shown
            .state(ui::SLOT_PORTRAITS + 1)
            .hidden
    );
}

#[test]
fn a_right_press_on_a_slot_holds_its_creature_dialog() {
    let mut view = game();
    guild(&mut view);
    let mut open = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    let hero = view.hero_list[0];
    let Some(Held::Creature(at)) = open.right_press(centre(&open, ui::SLOTS + 2)) else {
        panic!("no creature held");
    };
    assert_eq!(
        (at.slot, at.whose),
        (2, h3_map_view::creature::Whose::Hero(hero))
    );
    assert_eq!(open.right_press(centre(&open, ui::SLOTS + 4)), None);
    assert_eq!(open.right_press(centre(&open, ui::TAKE)), None);
    let held = MessageBox {
        dialog: Dialog {
            place: [119, 20],
            shadow: Some([300, 400]),
            items: Vec::new(),
        },
        shown: Shown::default(),
    };
    let drawn = open.draws("players.pal").len();
    open.hold(held.clone());
    assert!(open.holds());
    assert_eq!(open.boxes(), [[100, 3, 601, 593], [119, 20, 300, 400]]);
    assert!(open.draws("players.pal").len() > drawn);
    // While held the window takes no move and no key; a second right press holds nothing more.
    assert!(!open.moved(centre(&open, ui::TRADE)));
    assert_eq!(open.key(Scan::plain(ESCAPE), "esc"), Answer::Nothing);
    assert_eq!(open.right_press(centre(&open, ui::SLOTS)), None);
    // The release drops it; so does a left press or a left release, the click dropped
    // (`popup_run_held` 0x602A40, R6-5): Trade's button is not down after it.
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(!open.holds());
    assert_eq!(open.boxes().len(), 1);
    open.hold(held.clone());
    assert_eq!(open.press(centre(&open, ui::TRADE)), Answer::Changed);
    assert!(!open.holds() && !open.window.holds_mouse());
    open.hold(held);
    assert_eq!(open.release(), Answer::Changed);
    assert!(!open.holds());
}

/// `view` with a Black Market open (kind 2: screen 2 alone) for Red's hero: a Ring of Vitality
/// (39) for 2 250 gold or 18 wood, an entry sold, a Sword of Hellfire (8) for 25 000 gold.
fn black(view: &mut GameObservation) {
    let price = |resource: u16, amount: u32| Amount { resource, amount };
    view.decision = Some(Decision::Market {
        market: MarketWindow {
            hero: Some(view.hero_list[0]),
            place: MarketSeen::Object {
                object: ObjectRef {
                    object_type: 7,
                    anchor: Pos {
                        x: 11,
                        y: 9,
                        level: 0,
                    },
                },
            },
            screens: vec![MarketScreen::Buy],
            count: 5,
            trades: Vec::new(),
            sales: Vec::new(),
            stock: vec![
                StockEntry {
                    artifact: Some(39),
                    prices: vec![price(0, 18), price(6, 2_250)],
                },
                StockEntry {
                    artifact: None,
                    prices: Vec::new(),
                },
                StockEntry {
                    artifact: Some(8),
                    prices: vec![price(6, 25_000)],
                },
            ],
            artifact_sales: Vec::new(),
            recipients: Vec::new(),
        },
    });
    view.treasury = vec![20, 10, 20, 10, 10, 10, 20_000];
}

#[test]
fn a_black_market_s_window_shows_its_stock_and_prices() {
    let mut view = game();
    black(&mut view);
    let window = market::market(&view).unwrap();
    assert!(market::drawn(window));
    assert_eq!(market::first_screen(window), Some(Screen::Buy));
    assert_eq!(market::screen(MarketScreen::Buy), Some(Screen::Buy));
    let (shown, texts) = market::of((&catalogue(), &numbers, &Sale::default()), &view, window);
    assert!(shown.buttons.is_empty());
    assert_eq!(
        shown.stock,
        [Some(39), None, Some(8), None, None, None, None]
    );
    assert_eq!(shown.prices.get(&(0, 0)), Some(&18));
    assert_eq!(shown.prices.get(&(2, 6)), Some(&25_000));
    assert_eq!(shown.prices.len(), 3);
    assert_eq!(texts.stock_title, "350");
    assert_eq!(
        texts.purchases.get(&(0, 6)).unwrap(),
        "the Ring for 2250 units of Gold"
    );
    assert_eq!(texts.artifacts.get(&2).unwrap(), "Sword");
    assert_eq!(texts.artifacts.get(&1), None);
    // A sold entry with prices (defensive: the engine lists none) has no offer.
    if let Some(Decision::Market { market }) = &mut view.decision {
        market.stock[1].prices = vec![price_one()];
    }
    let (shown, texts) = market::of(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        market::market(&view).unwrap(),
    );
    assert_eq!(shown.prices.get(&(1, 1)), Some(&1));
    assert_eq!(texts.purchases.get(&(1, 1)), None);
    let hints = texts.hints.get(&2).unwrap();
    assert_eq!((hints.trade.as_str(), hints.ok.as_str()), ("610", "614"));
    assert_eq!(hints.to.get(&3).unwrap(), "613");
    // A town's screen 2: the merchants' title; a price of one its unit.
    if let Some(Decision::Market { market }) = &mut view.decision {
        market.place = MarketSeen::Town { town: 0 };
        market.stock[0].prices = vec![price_one()];
    }
    let (_, texts) = market::of(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        market::market(&view).unwrap(),
    );
    assert_eq!(texts.stock_title, "Merchants");
    assert_eq!(
        texts.purchases.get(&(0, 1)).unwrap(),
        "the Ring for 1 unit of Mercury"
    );
}

const fn price_one() -> Amount {
    Amount {
        resource: 1,
        amount: 1,
    }
}

#[test]
fn a_purchase_is_the_engine_s_and_its_view_after_sells_the_entry() {
    let mut view = game();
    black(&mut view);
    let mut open = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    assert_eq!(open.window.screen(), Screen::Buy);
    click(&mut open, ui::GIVE + 6);
    click(&mut open, ui::TAKE);
    assert_eq!(open.window.amount(), 1);
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::Buy { entry: 0, pay: 6 })
    );
    // Refused (a hero without room, MCL-Q227): the view as it is, the picks kept.
    assert_eq!(open.refused(&catalogue(), &view), After::Shown);
    assert_eq!(
        (open.window.given(), open.window.wanted()),
        (Some(6), Some(0))
    );
    assert_eq!(open.window.market().stock[0], Some(39));
    // Taken: the entry sold, the treasury paid, the picks cleared.
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::Buy { entry: 0, pay: 6 })
    );
    if let Some(Decision::Market { market }) = &mut view.decision {
        market.stock[0] = StockEntry {
            artifact: None,
            prices: Vec::new(),
        };
    }
    view.treasury[6] -= 2_250;
    assert_eq!(open.after(&catalogue(), &view), After::Shown);
    assert_eq!(open.window.market().stock[0], None);
    assert_eq!(open.window.market().treasury[6], 17_750);
    assert_eq!(open.window.given(), None);
    assert!(open.window.window.shown.state(ui::ARTIFACTS).hidden);
    // Closed by the engine's decision: the window closes, refused or not.
    view.decision = None;
    assert_eq!(open.refused(&catalogue(), &view), After::Closed);
}

#[test]
fn a_right_press_on_an_entry_holds_its_artifact() {
    let mut view = game();
    black(&mut view);
    let mut open = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    assert_eq!(
        open.right_press(centre(&open, ui::TAKE + 2)),
        Some(Held::Artifact {
            artifact: 8,
            spell: None
        })
    );
    assert_eq!(open.right_press(centre(&open, ui::TAKE + 1)), None);
    assert_eq!(open.right_press(centre(&open, ui::GIVE)), None);
    let held = MessageBox {
        dialog: Dialog {
            place: [200, 28],
            shadow: Some([400, 100]),
            items: Vec::new(),
        },
        shown: Shown::default(),
    };
    open.hold(held);
    assert_eq!(open.boxes(), [[100, 3, 601, 593], [200, 28, 400, 100]]);
    assert_eq!(open.right_press(centre(&open, ui::TAKE)), None);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(!open.holds());
}

/// The engine's position of each of the original's worn positions (the hero screen's layout's).
fn positions() -> Vec<usize> {
    h3_map_view::hero::engine_worn(rules(), &layout().hero.positions).unwrap()
}

fn worn(artifact: u16) -> Option<WornArtifact> {
    Some(WornArtifact {
        artifact,
        spell: None,
    })
}

/// `view` with a town's window open on every screen but 4, its hero wearing the Helm (19) on the
/// head, the Ballista (4) and the Eye (45) in SoD's fifth misc position (the original's 18, never
/// shown), carrying the Skull (20) and a Spell Scroll (1) of spell 5 and `more` after them; the
/// sales at the engine's places.
fn merchants(view: &mut GameObservation, more: &[u16]) {
    let at = positions();
    let hero = view.hero_list[0];
    let details = (view.heroes.iter_mut())
        .find(|h| h.id == hero)
        .and_then(|h| h.details.as_mut())
        .unwrap();
    details.worn = vec![None; details.worn.len()];
    details.worn[at[0]] = worn(19);
    details.worn[at[13]] = worn(4);
    details.worn[at[18]] = worn(45);
    details.backpack = vec![
        WornArtifact {
            artifact: 20,
            spell: None,
        },
        WornArtifact {
            artifact: 1,
            spell: Some(5),
        },
    ];
    details
        .backpack
        .extend(more.iter().map(|&a| worn(a).unwrap()));
    let price = |resource: u16, amount: u32| Amount { resource, amount };
    let gold = |amount| vec![price(6, amount)];
    let mut artifact_sales = vec![
        ArtifactSale {
            place: ArtifactPlace::Worn {
                position: u16::try_from(at[0]).unwrap(),
            },
            artifact: 19,
            prices: vec![price(6, 1_000), price_one()],
        },
        ArtifactSale {
            place: ArtifactPlace::Worn {
                position: u16::try_from(at[18]).unwrap(),
            },
            artifact: 45,
            prices: gold(4_500),
        },
        ArtifactSale {
            place: ArtifactPlace::Backpack { index: 0 },
            artifact: 20,
            prices: gold(2_000),
        },
        ArtifactSale {
            place: ArtifactPlace::Backpack { index: 1 },
            artifact: 1,
            prices: gold(1),
        },
    ];
    for (i, &a) in more.iter().enumerate() {
        artifact_sales.push(ArtifactSale {
            place: ArtifactPlace::Backpack {
                index: u16::try_from(i + 2).unwrap(),
            },
            artifact: a,
            prices: gold(u32::from(a) * 100),
        });
    }
    trading(
        view,
        MarketSeen::Town { town: 0 },
        vec![
            MarketScreen::Trade,
            MarketScreen::Transfer,
            MarketScreen::Buy,
            MarketScreen::SellArtifact,
        ],
    );
    if let Some(Decision::Market { market }) = &mut view.decision {
        market.artifact_sales = artifact_sales;
    }
}

fn sources(bugs: Bugs) -> Sale {
    Sale {
        positions: positions(),
        bugs,
    }
}

/// The window of `view` on screen 3 (through screens 0 and 2, as the town's Marketplace opens).
fn on_sale(view: &GameObservation, bugs: Bugs) -> market::Open {
    let mut open = market::open(
        (&catalogue(), &numbers, &sources(bugs)),
        view,
        (&layout().market, 0),
    )
    .unwrap();
    assert_eq!(open.window.screen(), Screen::Resources);
    click(&mut open, ui::TO_SCREEN + 2);
    click(&mut open, ui::TO_SCREEN + 3);
    assert_eq!(open.window.screen(), Screen::SellArtifact);
    open
}

#[test]
fn a_town_s_sale_shows_the_hero_s_artifacts_and_their_prices() {
    let mut view = game();
    merchants(&mut view, &[]);
    let window = market::market(&view).unwrap();
    assert!(market::drawn(window));
    let (shown, texts) = market::of(
        (&catalogue(), &numbers, &sources(Bugs::Fixed)),
        &view,
        window,
    );
    // The original's 18 worn positions (SoD's fifth misc never shown), the backpack in order.
    let mut want = [None; ui::WORN];
    want[0] = Some(19);
    want[13] = Some(4);
    assert_eq!(shown.worn, want);
    assert_eq!(shown.backpack, [20, 1]);
    assert_eq!(shown.sale_prices.get(&(19, 6)), Some(&1_000));
    assert_eq!(shown.sale_prices.get(&(19, 1)), Some(&1));
    assert_eq!(shown.sale_prices.get(&(20, 6)), Some(&2_000));
    assert_eq!(shown.bugs, Bugs::Fixed);
    assert_eq!(texts.merchants, "Merchants");
    assert_eq!(texts.untradable, "22");
    assert!(texts.hero_artifacts.ends_with("'s Artifacts"));
    assert_eq!(
        texts.sale_offers.get(&(19, 6, 1_000)).unwrap(),
        "1000 units of Gold for your Helm"
    );
    assert_eq!(
        texts.sale_offers.get(&(19, 1, 1)).unwrap(),
        "1 unit of Mercury for your Helm"
    );
    // The Eye (not shown) has no offer; an artifact at another's price only in the original's.
    assert!(!texts.sale_offers.contains_key(&(45, 6, 4_500)));
    assert!(!texts.sale_offers.contains_key(&(1, 6, 2_000)));
    assert_eq!(texts.artifact_names.get(&4).unwrap(), "Ballista");
    assert_eq!(texts.artifact_names.len(), 4);
    let hints = texts.hints.get(&3).unwrap();
    assert_eq!((hints.trade.as_str(), hints.ok.as_str()), ("617", "621"));
    assert_eq!(hints.to.get(&2).unwrap(), "620");
    let (original, texts) = market::of(
        (&catalogue(), &numbers, &sources(Bugs::Original)),
        &view,
        window,
    );
    assert_eq!(original.bugs, Bugs::Original);
    assert_eq!(
        texts.sale_offers.get(&(1, 6, 2_000)).unwrap(),
        "2000 units of Gold for your Scroll"
    );
    // Without screen 3 (a Black Market's), or without the hero's details: none shown.
    black(&mut view);
    let (none, _) = market::of(
        (&catalogue(), &numbers, &sources(Bugs::Fixed)),
        &view,
        market::market(&view).unwrap(),
    );
    assert!(none.worn.iter().all(Option::is_none) && none.backpack.is_empty());
}

#[test]
fn a_sale_is_the_engine_s_by_its_place_and_its_view_after_removes_it() {
    let mut view = game();
    merchants(&mut view, &[]);
    let mut open = on_sale(&view, Bugs::Fixed);
    click(&mut open, ui::SALE_FRAMES);
    click(&mut open, ui::TAKE + 6);
    let head = u16::try_from(positions()[0]).unwrap();
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::SellArtifact {
            place: ArtifactPlace::Worn { position: head },
            take: 6,
        })
    );
    // The view after it: the helm gone, the picks cleared, the bargain.
    let hero = view.hero_list[0];
    let details = (view.heroes.iter_mut())
        .find(|h| h.id == hero)
        .and_then(|h| h.details.as_mut())
        .unwrap();
    details.worn[usize::from(head)] = None;
    assert_eq!(open.after(&catalogue(), &view), After::Shown);
    assert_eq!(open.window.market().worn[0], None);
    assert_eq!(open.window.given(), None);
    // A backpack's place: its index.
    click(&mut open, ui::SALE_FRAMES + 18);
    click(&mut open, ui::TAKE + 6);
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::SellArtifact {
            place: ArtifactPlace::Backpack { index: 0 },
            take: 6,
        })
    );
    // A worn position the sources lack: the engine's refusal (its place past every position).
    let mut lacking = market::open(
        (&catalogue(), &numbers, &Sale::default()),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    click(&mut lacking, ui::TO_SCREEN + 2);
    click(&mut lacking, ui::TO_SCREEN + 3);
    assert!(lacking.window.market().worn.iter().all(Option::is_none));
}

#[test]
fn an_artifact_bought_on_screen_2_sells_on_screen_3() {
    // E24 M6 T8 (R6-2): the merchants' window stays open over a purchase, so the artifact bought
    // has its price, its offer and its name on screen 3 as those held at the opening.
    let mut view = game();
    merchants(&mut view, &[]);
    let mut open = market::open(
        (&catalogue(), &numbers, &sources(Bugs::Fixed)),
        &view,
        (&layout().market, 0),
    )
    .unwrap();
    click(&mut open, ui::TO_SCREEN + 2);
    let before = open.window.market().sale_prices.clone();
    assert!(!before.contains_key(&(8, 6)));
    // The view after the purchase: the sword the backpack's third, with the engine's price of it.
    merchants(&mut view, &[8]);
    assert_eq!(open.after(&catalogue(), &view), After::Shown);
    assert_eq!(open.window.market().sale_prices.get(&(8, 6)), Some(&800));
    click(&mut open, ui::TO_SCREEN + 3);
    assert_eq!(open.window.market().backpack, [20, 1, 8]);
    let place = ui::SALE_FRAMES + 20;
    let at = centre(&open, place);
    open.moved(at);
    let texts = |open: &market::Open| open.window.window.shown.texts.clone();
    assert_eq!(texts(&open)[&ui::STATUS], "Sword");
    click(&mut open, place);
    click(&mut open, ui::TAKE + 6);
    assert_eq!(
        texts(&open)[&ui::TRADER],
        "800 units of Gold for your Sword"
    );
    assert_eq!(texts(&open)[&ui::WANTED_AMOUNT], "800");
}

#[test]
fn a_war_machine_s_box_is_over_the_window_until_its_ok() {
    let mut view = game();
    merchants(&mut view, &[]);
    let mut open = on_sale(&view, Bugs::Fixed);
    // The screens' buttons' samples (to screens 2 and 3).
    assert_eq!(open.sounds().len(), 2);
    let ballista = centre(&open, ui::SALE_FRAMES + 13);
    open.moved(ballista);
    assert_eq!(open.press(ballista), Answer::Told("22".into()));
    let ok = [380, 300];
    let told = MessageBox {
        dialog: Dialog {
            place: [300, 250],
            shadow: Some([200, 100]),
            items: vec![Item::Button(Button {
                id: message::OK,
                def: "iOkay.def".into(),
                at: [60, 40],
                size: [64, 30],
                frames: Frames::default(),
                hint: None,
                caption: None,
            })],
        },
        shown: Shown::default(),
    };
    open.tell(told.clone());
    assert!(open.tells());
    assert_eq!(open.boxes(), [[100, 3, 601, 593], [300, 250, 200, 100]]);
    assert_eq!(open.draws("p").len(), {
        let mut window = open.window.draws("p");
        window.extend(told.dialog.draws(&told.shown, "p"));
        window.len()
    });
    // The window takes nothing meanwhile: the release of the press, a right press, the arrows.
    assert_eq!(open.release(), Answer::Nothing);
    assert_eq!(open.right_press(ballista), None);
    assert_eq!(open.right_release(), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(LEFT), "left"), Answer::Nothing);
    assert!(!open.moved(ballista));
    // Its OK by the mouse: down, its sample, up closes it.
    assert_eq!(open.press(ok), Answer::Changed);
    assert!(!open.moved([ok[0] + 1, ok[1]]));
    assert_eq!(open.sounds().len(), 1);
    assert_eq!(open.release(), Answer::Changed);
    assert!(!open.tells());
    // The OK the left button holds clicks at the right one's release too (§6.63).
    open.tell(told.clone());
    assert_eq!(open.press(ok), Answer::Changed);
    assert_eq!(open.right_release(), Answer::Changed);
    assert!(!open.tells());
    // By Enter: down, then its release closes it; Escape nothing (an OK box).
    open.tell(told.clone());
    assert_eq!(open.key(Scan::plain(ESCAPE), "escape"), Answer::Nothing);
    assert_eq!(open.key(Scan::plain(RETURN), "return"), Answer::Changed);
    assert_eq!(open.key_up("return"), Answer::Changed);
    assert!(!open.tells());
    assert_eq!(open.window.given(), None);
    // E24 M6 T6h (design §6.48): a purchase's combination question answers yes or no.
    for (id, yes) in [(message::YES, true), (message::NO, false)] {
        let mut asked = told.clone();
        let Item::Button(button) = &mut asked.dialog.items[0] else {
            panic!("a button");
        };
        button.id = id;
        open.tell(asked);
        assert_eq!(open.press(ok), Answer::Changed);
        assert_eq!(open.release(), Answer::Asked(yes));
        assert!(!open.tells());
    }
}

#[test]
fn a_right_press_on_a_place_holds_its_artifact_and_the_arrows_scroll() {
    let mut view = game();
    merchants(&mut view, &[]);
    let mut open = on_sale(&view, Bugs::Fixed);
    assert_eq!(
        open.right_press(centre(&open, ui::SALE_FRAMES + 19)),
        Some(Held::Artifact {
            artifact: 1,
            spell: Some(5)
        })
    );
    assert_eq!(
        open.right_press(centre(&open, ui::SALE_FRAMES + 13)),
        Some(Held::Artifact {
            artifact: 4,
            spell: None
        })
    );
    assert_eq!(open.right_press(centre(&open, ui::SALE_FRAMES + 2)), None);
    // Two in the backpack: the arrows and their keys nothing.
    assert_eq!(open.key(Scan::plain(RIGHT), "right"), Answer::Nothing);
    // Six: the keys scroll (the original's profile: the price unscrolled).
    merchants(&mut view, &[31, 37, 43, 50]);
    let mut open = on_sale(&view, Bugs::Original);
    assert_eq!(open.key(Scan::plain(RIGHT), "right"), Answer::Changed);
    assert_eq!(open.key_up("right"), Answer::Changed);
    assert_eq!(open.window.offset(), 1);
    assert_eq!(
        open.right_press(centre(&open, ui::SALE_FRAMES + 18)),
        Some(Held::Artifact {
            artifact: 1,
            spell: Some(5)
        })
    );
    click(&mut open, ui::SALE_FRAMES + 18);
    click(&mut open, ui::TAKE + 6);
    assert_eq!(text(&open, ui::WANTED_AMOUNT), "2000");
    assert_eq!(
        click(&mut open, ui::TRADE),
        command(MarketAnswer::SellArtifact {
            place: ArtifactPlace::Backpack { index: 1 },
            take: 6,
        })
    );
    assert_eq!(open.key(Scan::plain(LEFT), "left"), Answer::Changed);
}

fn text(open: &market::Open, id: u16) -> &str {
    open.window
        .window
        .shown
        .texts
        .get(&id)
        .map_or("", String::as_str)
}

/// Red's Stronghold at (16, 12) with its Marketplace and its Freelancer's Guild (the map's bits 8
/// and 19), Red's hero on its entrance with three stacks; Blue's and Green's heroes.
const GUILD_TOWN: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [14, 12], class = 2, map_army = [[0, 20], [2, 12], [4, 5]] },
    { at = [30, 30], owner = 1, class = 9 },
    { at = [30, 4], owner = 3, class = 9 },
]
towns = [
    { at = [16, 12], faction = 6, owner = 0, buildings = "fort", bits = [8, 19] },
    { at = [26, 12], faction = 6, owner = 0, buildings = "fort" },
]
view = [0, 0, 0]
"#;

/// The game of [`GUILD_TOWN`] with Red's view.
fn guild_town() -> (GameState, GameObservation) {
    town_of(GUILD_TOWN, ("AVCstrx0.def", 6))
}

/// The game of `text`'s towns, of the picture and faction `def` and `faction`, with Red's view.
fn town_of(text: &str, (def, faction): (&str, u8)) -> (GameState, GameObservation) {
    let rules = rules();
    let line = format!(
        "{def} 000001110000011110001111111111111111111111111111 \
         001000000000000000000000000000000000000000000000 011111111 011111111 98 {faction} 1 0"
    );
    let templates = vec![ObjectTemplate::from_objects_txt(&line).unwrap()];
    let (map, extras) = Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), &templates)
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    let view = observe(&state, rules, Viewer::Player(PlayerId::new(0)));
    (state, view)
}

#[test]
fn on_another_players_turn_a_guild_s_window_is_the_engine_s_own_read_only() {
    // E24 M7 T6e3 (MCL-Q103 (a)): the window laid out from the view is the engine's decision's,
    // field by field; its Trade stays disabled, everything else as ever.
    let rules = rules();
    let (mut state, view) = guild_town();
    let town = (view.towns.iter().find(|t| t.anchor.x == 16)).unwrap().town;
    let hero = view.hero_list[0];
    let ours = market::waiting(&view, rules, (town, hero), None).unwrap();
    let command = GameCommand::Town {
        command: TownCommand::Market { town },
    };
    let red = PlayerId::new(0);
    h3_game::apply(
        &mut state,
        rules,
        h3_game::Actor::Player(red),
        h3_protocol::map::game::command_to_engine(command).unwrap(),
        &mut h3_game::NoopSink,
    )
    .unwrap();
    let after = observe(&state, rules, Viewer::Player(red));
    assert_eq!(market::market(&after), Some(&ours));
    assert_eq!(ours.count, 1);
    // No hero of the view, no window.
    assert_eq!(market::waiting(&view, rules, (town, u16::MAX), None), None);
    let mut open = market::open_waiting(
        (&catalogue(), &numbers, &Sale::default()),
        (&view, &ours),
        (&layout().market, 0),
        (Screen::Sell, 6),
    );
    assert_eq!(open.window.screen(), Screen::Sell);
    click(&mut open, ui::TO_SCREEN);
    assert_eq!(open.window.screen(), Screen::Resources);
    click(&mut open, ui::GIVE);
    click(&mut open, ui::TAKE + 6);
    click(&mut open, ui::MAX);
    assert!(open.window.amount() > 0);
    assert!(open.window.window.shown.state(ui::TRADE).disabled);
    assert_eq!(click(&mut open, ui::TRADE), Answer::Nothing);
    assert_eq!(click(&mut open, ui::OK), command_leave());
}

#[test]
fn on_another_players_turn_the_merchants_window_is_the_engine_s_own_read_only() {
    // MCL-Q315 (a), design-m7 §7.88: on Blue's turn the merchants told with the town screen's
    // facts lay the window out as the engine's decision on Red's next, field by field, the stock
    // and the hero's artifacts' sales told; an entry picked, its Trade disabled.
    let rules = rules();
    let text = GUILD_TOWN
        .replace("faction = 6", "faction = 5")
        .replace("bits = [8, 19]", "bits = [8, 10]")
        .replace(
            "class = 2,",
            "class = 2, worn = [[0, 19]], backpack = [49],",
        );
    let (mut state, _) = town_of(&text, ("AVCdunx0.def", 5));
    let end = |state: &mut GameState, player: u8| {
        let actor = h3_game::Actor::Player(PlayerId::new(player));
        let command = h3_game::GameCommand::EndTurn;
        h3_game::apply(state, rules, actor, command, &mut h3_game::NoopSink).unwrap();
    };
    end(&mut state, 0);
    let red = PlayerId::new(0);
    let view = observe(&state, rules, Viewer::Player(red));
    assert!(view.decision.is_none());
    let town = (view.towns.iter().find(|t| t.anchor.x == 16)).unwrap().town;
    let hero = view.hero_list[0];
    let screen = h3_game::town_screen(&state, rules, red, h3_contracts::TownId::new(town));
    let told = h3_protocol::map::game::town_screen(&screen.unwrap());
    let merchants = told.merchants.unwrap();
    assert_eq!((merchants.hero, merchants.stock.len()), (hero, 7));
    assert_eq!(merchants.artifact_sales.len(), 2);
    let ours = market::waiting(&view, rules, (town, hero), Some(&merchants)).unwrap();
    for player in 1..4 {
        let actor = h3_game::Actor::Player(PlayerId::new(player));
        if !h3_game::legal_commands(&state, rules, actor).is_empty() {
            end(&mut state, player);
        }
    }
    let command = GameCommand::Town {
        command: TownCommand::Market { town },
    };
    let command = h3_protocol::map::game::command_to_engine(command).unwrap();
    let actor = h3_game::Actor::Player(red);
    h3_game::apply(&mut state, rules, actor, command, &mut h3_game::NoopSink).unwrap();
    let after = observe(&state, rules, Viewer::Player(red));
    assert_eq!(market::market(&after), Some(&ours));
    let mut open = market::open_waiting(
        (&catalogue(), &numbers, &Sale::default()),
        (&view, &ours),
        (&layout().market, 0),
        (Screen::Buy, 5),
    );
    assert_eq!(open.window.screen(), Screen::Buy);
    click(&mut open, ui::GIVE + 6);
    click(&mut open, ui::TAKE);
    assert!(open.window.window.shown.state(ui::TRADE).disabled);
    assert_eq!(click(&mut open, ui::TRADE), Answer::Nothing);
    // The hero's artifacts' screen and back, then OK.
    click(&mut open, ui::TO_SCREEN + 3);
    assert_eq!(open.window.screen(), Screen::SellArtifact);
    assert!(open.window.window.shown.state(ui::TRADE).disabled);
    click(&mut open, ui::TO_SCREEN + 2);
    assert_eq!(open.window.screen(), Screen::Buy);
    assert_eq!(click(&mut open, ui::OK), command_leave());
}

/// The leave.
fn command_leave() -> Answer {
    command(MarketAnswer::Leave {})
}

#[test]
fn a_town_s_window_opens_on_the_screen_asked_with_its_faction_s_buttons() {
    // E24 M7 T6e3: the merchants' entry on screen 2; the button to it on screens 0 and 1 a Tower's
    // and a Dungeon's alone in the original (0x5EAAE1, 0x5EB2D3), a Conflux's in the client's
    // profile too (MCL-Q314 (b)).
    let mut view = game();
    merchants(&mut view, &[]);
    let layout = layout();
    let (sale, fixed) = (sources(Bugs::Original), sources(Bugs::Fixed));
    let texts = catalogue();
    let with = |sale: &Sale, view: &GameObservation, first, faction| {
        market::open_at(
            (&texts, &numbers, sale),
            view,
            (&layout.market, 0),
            (first, faction),
        )
    };
    let at = |view: &GameObservation, first, faction| with(&sale, view, first, faction);
    for to in [0, 1] {
        let mut open = with(&fixed, &view, Screen::Buy, 8).unwrap();
        click(&mut open, ui::TO_SCREEN + to);
        assert!(!open.window.window.shown.state(ui::TO_SCREEN + 2).hidden);
        click(&mut open, ui::TO_SCREEN + 2);
        assert_eq!(open.window.screen(), Screen::Buy, "the way back");
    }
    for (faction, shown) in [(2, true), (5, true), (8, false)] {
        let mut open = at(&view, Screen::Buy, faction).unwrap();
        assert_eq!(open.window.screen(), Screen::Buy);
        for to in [0, 1] {
            click(&mut open, ui::TO_SCREEN + to);
            let button = open.window.window.shown.state(ui::TO_SCREEN + 2);
            assert_eq!(!button.hidden, shown, "{faction} {to}");
        }
        // Screen 3's button back is never tested.
        let mut open = at(&view, Screen::SellArtifact, faction).unwrap();
        click(&mut open, ui::TO_SCREEN + 2);
        assert_eq!(open.window.screen(), Screen::Buy);
    }
    // A window without the screen asked (the engine serves no hero there), or none open: none.
    assert!(at(&view, Screen::Sell, 5).is_none());
    view.decision = None;
    assert!(at(&view, Screen::Buy, 5).is_none());
}

#[test]
fn a_screen_names_no_item_until_the_mouse_moves() {
    // E24 M7 T6e3 (recorded `market-trade`, `guild-sale`): the window opens and a screen's button
    // shows another with the mouse over an item, the status line empty until it moves.
    let mut view = game();
    merchants(&mut view, &[]);
    let (layout, sale) = (layout(), sources(Bugs::Original));
    let mut open = market::open_at(
        (&catalogue(), &numbers, &sale),
        &view,
        (&layout.market, 0),
        (Screen::Resources, 5),
    )
    .unwrap();
    open.pointed(centre(&open, ui::GIVE));
    assert_eq!(open.window.status(), "");
    assert_eq!(open.release(), Answer::Changed);
    assert_eq!(open.window.status(), "Wood", "the mouse there");
    let button = centre(&open, ui::TO_SCREEN + 2);
    click(&mut open, ui::TO_SCREEN + 2);
    assert_eq!(open.window.screen(), Screen::Buy);
    assert_eq!(centre(&open, ui::TO_SCREEN + 3), button);
    assert_eq!(open.window.status(), "");
    assert!(open.moved(button));
    assert_eq!(open.window.status(), "613");
}
