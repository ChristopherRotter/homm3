//! `h3_map_view::market` (E24 M6 T6d1, `docs/epics/E24-design-m6.md` §6.37): the market window of
//! the engine's open market, on an observation the engine makes of a writer's map with the
//! repository's packs (no original data, an invented pack), its decision written: the title, the
//! screens' buttons, the treasury, the lots and offers, the recipients, the engine's answers.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{GameRuleset, GameState, Viewer};
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, writer};
use h3_map_view::layout::AdventureLayout;
use h3_map_view::market::{self, After, Answer};
use h3_map_view::situation::Situation;
use h3_protocol::map::game::observe;
use h3_protocol::wire::game::{
    Answer as WireAnswer, Decision, GameCommand, GameObservation, Lot, MarketAnswer, MarketScreen,
    MarketSeen, MarketWindow, ObjectRef, Pos, TradeLot,
};
use h3_ui::edit::{ESCAPE, RETURN, Scan};
use h3_ui::market::{self as ui, Screen};
use h3_ui::text::Catalogue;
use h3_ui::text::pack::Pack;
use h3_ui::ui::Item;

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
    let json = r#"{ "map": { "market": { "title": { "town": "159", "post": "160" },
        "offer": "{{take}} {{take_unit}} of {{wanted}} for {{give}} {{give_unit}} of {{given}}",
        "units": "units", "unit": "unit", "bargain": "163", "welcome": "164", "none": "165",
        "gift": "{{resource}} to {{colour}}", "more": "167", "give-away": "168",
        "available": "169", "players": "170", "player": "{{colour}} player", "kingdom": "271",
        "hint": { "trade": "595", "max": "596", "transfer": "597", "artifacts": "598",
            "creatures": "599", "exit": "600" },
        "gift-hint": { "trade": "603", "max": "604", "resources": "605", "artifacts": "606",
            "exit": "607" } } },
        "resource": { "0": "Wood", "1": "Mercury", "6": "Gold" },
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

fn opened() -> (market::Open, GameObservation) {
    let mut view = game();
    trading(&mut view, post(), both());
    let open = market::open(&catalogue(), &view, (&layout().market, 0)).unwrap();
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
    assert!(market::open(&catalogue(), &view, (&layout().market, 0)).is_none());
    trading(&mut view, post(), both());
    let window = market::market(&view).unwrap();
    assert!(market::drawn(window));
    let (shown, texts) = market::of(&catalogue(), &view, window);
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
    assert_eq!(texts.gifts.get(&(0, 3)).unwrap(), "Wood to green");
    assert_eq!(texts.recipient.get(&1).unwrap(), "blue player");
    assert_eq!(texts.hints.get(&1).unwrap().to.get(&0).unwrap(), "605");
    assert_eq!(texts.names[0], "Wood");
    // A town's is the Marketplace's.
    trading(&mut view, MarketSeen::Town { town: 0 }, both());
    let (town, _) = market::of(&catalogue(), &view, market::market(&view).unwrap());
    assert_eq!(town.title, "159");
    // A window with a screen not built is not drawn: the Black Market's, an empty one.
    for screens in [
        vec![MarketScreen::Buy],
        Vec::new(),
        vec![MarketScreen::Trade, MarketScreen::Sell],
    ] {
        trading(&mut view, post(), screens);
        assert!(!market::drawn(market::market(&view).unwrap()));
        assert!(market::open(&catalogue(), &view, (&layout().market, 0)).is_none());
    }
    assert_eq!(market::screen(MarketScreen::SellArtifact), None);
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
    assert_eq!(open.after(&view), After::Shown);
    assert_eq!(open.window.given(), None);
    assert_eq!(open.window.market().treasury[6], 21_500);
    // A view without a trade sent: the treasury alone.
    view.treasury[6] = 1;
    assert_eq!(open.after(&view), After::Shown);
    assert_eq!(open.window.market().treasury[6], 1);
    // The leave: the decision closed.
    let by = format!("{RETURN:#x}");
    assert_eq!(open.key(Scan::plain(RETURN), &by), Answer::Changed);
    assert_eq!(open.key_up(&by), command(MarketAnswer::Leave {}));
    view.decision = None;
    assert_eq!(open.after(&view), After::Closed);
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
