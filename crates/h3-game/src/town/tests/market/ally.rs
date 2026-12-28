//! Tests of an ally's visit (E10 T3c2, the adventure lane's, `cross-lane`; E10's design note §7,
//! decisions 23, 24; survey `E09-trades.md` §2.1, §2.2): red on blue's team, red's hero on the
//! entrance of blue's T1. The market's window opens there where the Artifact Merchants or the
//! Freelancer's Guild stand, its hero the visitor, at red's count and treasury (TWN-MKT-002); a
//! Marketplace alone, a town without red's visitor and an enemy's town refuse it; an ally's
//! visitor at an own town is never the window's hero (decision 24). Red sees T1's buildings at any
//! time (TWN-VEW-004; E24 M8, MCL-Q195), the Mana Vortex's flag among them while its hero stays,
//! told at the entering step, at every change and at the leaving.

use h3_contracts::TownId;

use super::super::command::{FORT, TOWN_HALL, build, building, end_turn};
use super::super::learn::{BLUE_HERO, ENTRANCE, T1_ENTRANCE, step};
use super::*;
use crate::town::market::count;
use crate::{TownBuildingsView, TownView};

/// Below T1's entrance, off it.
const BESIDE: Pos = Pos::new(3, 1, 0);

/// The game of red's T0 built by `own` and blue's T1 by `ally`, red on blue's team (`team`) or
/// not, red's hero on T1's entrance (`visiting`) or beside it; red with 10 000 gold, blue with 3.
fn allied(
    rules: &GameRuleset,
    (own, ally): (&[u8], &[u8]),
    team: bool,
    visiting: bool,
) -> GameState {
    let mut setup = setup(rules, own);
    let theirs = super::super::learn::setup(rules, ally);
    setup.towns[1].buildings = theirs.towns[1].buildings;
    if team {
        setup.players[1].team = 0;
    }
    setup.heroes[0].pos = if visiting { T1_ENTRANCE } else { BESIDE };
    let mut game = game(rules, &setup);
    game.set_resource(BLUE, GOLD, 3);
    game
}

/// Red's `TownCommand::Market` at `town` refused with `error`, nothing changed.
fn refused_at(rules: &GameRuleset, game: &mut GameState, town: TownId, error: TownCommandError) {
    let result = run(rules, game, RED, market(town));
    assert_eq!(result, Err(GameCommandError::Town(error)));
}

// covers: TWN-MKT-002, TWN-MKT-001, TWN-MKT-004, GAM-TEM-001
#[test]
fn an_ally_s_visitor_buys_at_the_ally_s_merchants_at_its_own_count_and_treasury() {
    let rules = rules();
    let rates = rules.adventure().params().market().unwrap();
    let mut game = allied(&rules, (&[MARKET_SLOT], &[MERCHANTS_SLOT]), true, true);
    assert_eq!(game.adventure().town_visitor(T1), Some(RED_HERO));
    // Listed at the visit, after red's own town's commands.
    let window = TownCommand::Market { town: T1 };
    assert!(listed_at(&rules, &game, T1).contains(&window));
    let opened = run(&rules, &mut game, RED, market(T1)).unwrap();
    assert_eq!(
        opened,
        [GameEvent::MarketOpened {
            player: RED,
            hero: Some(RED_HERO),
            place: MarketSeen::Town(T1),
        }]
    );
    // An own town's window with the visitor: the trades, the transfer and the merchants' screens,
    // at red's count of Marketplaces.
    let seen = view(&rules, &game);
    assert_eq!(
        seen.offers.screens,
        [
            MarketScreen::Trade,
            MarketScreen::Transfer,
            MarketScreen::Buy,
            MarketScreen::SellArtifact,
        ]
    );
    let counted = count(&game, &rules, RED);
    assert_eq!(seen.offers.count, counted);
    // The purchase: red pays, red's hero receives; blue's treasury untouched.
    let stock = game.adventure().merchants_stock().to_vec();
    let price = rates.artifact_price(counted, 2000, GOLD).unwrap();
    let bought = run(
        &rules,
        &mut game,
        RED,
        answer(MarketAnswer::Buy {
            entry: 0,
            pay: GOLD,
        }),
    )
    .unwrap();
    assert_eq!(
        bought,
        [
            GameEvent::ResourcePaid {
                player: RED,
                resource: GOLD,
                amount: price,
            },
            GameEvent::HeroChanged {
                player: RED,
                hero: RED_HERO,
                change: HeroChange::AddArtifact(stock[0].unwrap().into()),
            },
        ]
    );
    assert_eq!(held(&game, GOLD), 10_000 - price);
    assert_eq!(game.treasury(BLUE).unwrap()[GOLD.index()], 3);
    // The Freelancer's Guild opens it too, its sale the visitor's army's.
    let mut guild = allied(&rules, (&[], &[GUILD_SLOT]), true, true);
    run(&rules, &mut guild, RED, market(T1)).unwrap();
    assert!(
        view(&rules, &guild)
            .offers
            .screens
            .contains(&MarketScreen::Sell)
    );
}

// covers: TWN-MKT-002, GAM-TEM-001
#[test]
fn an_ally_s_town_opens_no_window_at_a_marketplace_alone_nor_without_the_player_s_visitor() {
    let rules = rules();
    let window = TownCommand::Market { town: T1 };
    // A Marketplace alone: the Marketplace's click tests the owner.
    let mut game = allied(&rules, (&[], &[MARKET_SLOT]), true, true);
    refused_at(&rules, &mut game, T1, TownCommandError::NoMarket);
    assert!(!listed_at(&rules, &game, T1).contains(&window));
    // Every market building but without red's visitor: not red's to trade at.
    let every = [MARKET_SLOT, MERCHANTS_SLOT, GUILD_SLOT];
    let mut away = allied(&rules, (&[], &every), true, false);
    refused_at(&rules, &mut away, T1, TownCommandError::NotOwner);
    assert!(!listed_at(&rules, &away, T1).contains(&window));
    // An enemy's town, red's hero on its entrance (no visitor of it since E09 T67b,
    // `TWN-QUIRK-25`): refused, never listed.
    let mut enemy = allied(&rules, (&[], &every), false, true);
    assert_eq!(enemy.adventure().town_visitor(T1), None);
    refused_at(&rules, &mut enemy, T1, TownCommandError::NotOwner);
    assert!(!listed_at(&rules, &enemy, T1).contains(&window));
}

// covers: TWN-MKT-002, GAM-TEM-001
#[test]
fn an_ally_s_visitor_is_never_an_own_town_s_window_hero() {
    let rules = rules();
    // Blue's hero on red's T0's entrance, red's away: red's window has no hero (decision 24).
    let ally_at = |slots: &[u8]| {
        let mut setup = setup(&rules, slots);
        setup.players[1].team = 0;
        setup.heroes[0].pos = Pos::new(0, 0, 0);
        setup.heroes[1].pos = ENTRANCE;
        game(&rules, &setup)
    };
    let mut game = ally_at(&[MARKET_SLOT, MERCHANTS_SLOT, GUILD_SLOT]);
    assert_eq!(game.adventure().town_visitor(T0), Some(BLUE_HERO));
    let opened = run(&rules, &mut game, RED, market(T0)).unwrap();
    assert_eq!(
        opened,
        [GameEvent::MarketOpened {
            player: RED,
            hero: None,
            place: MarketSeen::Town(T0),
        }]
    );
    let seen = view(&rules, &game);
    assert_eq!(
        seen.offers.screens,
        [MarketScreen::Trade, MarketScreen::Transfer]
    );
    assert!(seen.offers.sales.is_empty());
    // The merchants alone: no hero, no window.
    let mut merchants = ally_at(&[MERCHANTS_SLOT]);
    refused(&rules, &mut merchants, RED, TownCommandError::NoVisitor);
}

/// Red's view of T1 in its observation.
fn seen_t1(rules: &GameRuleset, game: &GameState) -> TownView {
    let towns = observe(game, rules, Viewer::Player(RED)).towns;
    towns.into_iter().find(|view| view.town == T1).unwrap()
}

/// Blue's view of T1's buildings (the owner's).
fn blue_buildings(rules: &GameRuleset, game: &GameState) -> Option<TownBuildingsView> {
    let towns = observe(game, rules, Viewer::Player(BLUE)).towns;
    towns
        .into_iter()
        .find(|view| view.town == T1)
        .unwrap()
        .buildings
}

/// The buildings of the `TownChanged` events of T1 told to red.
fn told_to_red(events: &[GameEvent]) -> Vec<Option<TownBuildingsView>> {
    events
        .iter()
        .filter_map(|event| match *event {
            GameEvent::TownChanged {
                player: RED,
                town: T1,
                buildings,
                ..
            } => Some(buildings),
            _ => None,
        })
        .collect()
}

// covers: TWN-VEW-004, GAM-TEM-001
#[test]
fn an_ally_s_visiting_player_sees_the_vortex_s_flag_while_its_hero_stays() {
    let rules = rules();
    let mut game = allied(&rules, (&[], &[MERCHANTS_SLOT]), true, false);
    // The view from afar: the owner's without the flag (set in every town, TWN-GLD-009).
    let afar = |buildings: Option<TownBuildingsView>| {
        buildings.map(|view| TownBuildingsView {
            vortex: false,
            ..view
        })
    };
    let buildings = blue_buildings(&rules, &game);
    assert!(buildings.is_some_and(|view| view.vortex));
    assert_eq!(seen_t1(&rules, &game).buildings, afar(buildings));
    // The entering step tells red the owner's buildings whole.
    let entered = step(&rules, &mut game, T1_ENTRANCE);
    let buildings = blue_buildings(&rules, &game);
    assert_eq!(told_to_red(&entered).last(), Some(&buildings));
    assert_eq!(seen_t1(&rules, &game).buildings, buildings);
    // Blue's build while red's hero stays: told to red as to blue.
    end_turn(&rules, &mut game, RED);
    let built = run(&rules, &mut game, BLUE, build(T1, FORT)).unwrap();
    let buildings = blue_buildings(&rules, &game);
    assert_eq!(told_to_red(&built), [buildings]);
    assert_eq!(seen_t1(&rules, &game).buildings, buildings);
    // The leaving step takes the flag away, told.
    end_turn(&rules, &mut game, BLUE);
    let buildings = afar(blue_buildings(&rules, &game));
    let left = step(&rules, &mut game, BESIDE);
    assert_eq!(told_to_red(&left), [buildings]);
    assert_eq!(seen_t1(&rules, &game).buildings, buildings);
    // Blue's next build is told to red without it.
    end_turn(&rules, &mut game, RED);
    let later = run(&rules, &mut game, BLUE, build(T1, TOWN_HALL)).unwrap();
    let buildings = afar(blue_buildings(&rules, &game));
    assert_eq!(told_to_red(&later), [buildings]);
    // An enemy visiting sees none.
    let enemy = allied(&rules, (&[], &[MERCHANTS_SLOT]), false, true);
    assert_eq!(seen_t1(&rules, &enemy).buildings, None);
}

// covers: TWN-VEW-004, GAM-TEM-001
#[test]
fn neither_the_owner_s_own_visitor_nor_a_neutral_town_gives_an_ally_a_visit() {
    let rules = rules();
    // Blue's hero on its own T1's entrance, red's beside: red's view from afar, before and after a
    // command, no visit told.
    let mut setup = setup(&rules, &[MERCHANTS_SLOT]);
    setup.players[1].team = 0;
    setup.heroes[0].pos = BESIDE;
    setup.heroes[1].pos = T1_ENTRANCE;
    let mut owned = game(&rules, &setup);
    assert_eq!(owned.adventure().town_visitor(T1), Some(BLUE_HERO));
    let afar = seen_t1(&rules, &owned).buildings;
    assert!(afar.is_some_and(|view| !view.vortex));
    let stepped = step(&rules, &mut owned, Pos::new(2, 1, 0));
    assert_eq!(told_to_red(&stepped), []);
    assert_eq!(seen_t1(&rules, &owned).buildings, afar);
    // T1 neutral in a game with allies: nobody's visit.
    let mut setup = setup.clone();
    setup.map.objects[1].owner = None;
    let mut neutral = game(&rules, &setup);
    let stepped = step(&rules, &mut neutral, Pos::new(2, 1, 0));
    assert_eq!(told_to_red(&stepped), []);
    assert_eq!(seen_t1(&rules, &neutral).buildings, None);
}

/// E10 T7 (increment 1's exit criterion 3; design note §7): an ally's town is built and
/// recruited by its owner alone. Red's hero visiting blue's T1, red's build and recruitment there
/// are refused (`NotOwner`, nothing changed), while blue's own build at T1 stands.
// covers: TWN-BLD-001, TWN-REC-001, GAM-TEM-001
#[test]
fn an_ally_s_visitor_neither_builds_nor_recruits_at_the_ally_s_town() {
    let rules = rules();
    let mut game = allied(&rules, (&[], &[]), true, true);
    assert_eq!(game.adventure().town_visitor(T1), Some(RED_HERO));
    let recruit = GameCommand::Town(TownCommand::Recruit {
        town: T1,
        building: building(super::super::growth::DWELLING_1),
    });
    for command in [build(T1, FORT), recruit] {
        let refused = run(&rules, &mut game, RED, command.clone());
        let not_owner = GameCommandError::Town(TownCommandError::NotOwner);
        assert_eq!(refused, Err(not_owner), "{command:?}");
    }
    end_turn(&rules, &mut game, RED);
    run(&rules, &mut game, BLUE, build(T1, TOWN_HALL)).unwrap();
}
