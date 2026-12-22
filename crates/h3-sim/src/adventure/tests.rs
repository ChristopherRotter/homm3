//! Tests of the adventure environment on the committed generated map `fixtures/maps/e08-duel-36.h3m`
//! (`h3-map`'s `tests/fixtures.rs` lays it out): the masks against the game's legal commands and
//! moves, steps against `apply`, refused actions, forks, determinism, the day limit (since E08
//! T16a on the duel's typed objects too); with a land Cartographer beside each hero (built here on
//! the nearest tile, also for the underground heroes: the duel's own two are farther), the open decisions ([`decisions`]);
//! with blue's hero two steps from red's, the battles (E08 T19b1, [`battles`]); with a monster
//! beside red's hero, its battle and the neutral seat (E08 T20b3a, [`monsters`]); with a
//! Shipyard of each player's beside its hero, `BuildBoat` (E08 T85b2b, [`shipyards`]). On the
//! committed town map `fixtures/maps/e09-towns-36.h3m`, the towns (E09 T9c, [`towns`]) and their
//! builds (E09 T19c1, encoding v9).

use std::sync::{Arc, LazyLock};

use h3_adventure::AdventureCommand;
use h3_adventure::{ObjectSetup, TileMask};
use h3_battle::LegalCommands;
use h3_contracts::PlayerId;
use h3_game::{
    Actor, GameCommand, GameCommandError, GameRuleset, GameSetup, GameState, apply, legal_commands,
    legal_moves, observe,
};
use h3_kernel::{Rng, StreamId};
use h3_towns::TownCommand;
use proptest::prelude::*;

use super::action::{self, hero_in_slot, tile_index, tile_pos, town_tile};
use super::rollout::choose;
use super::*;
use crate::action as battle;

mod battles;
mod casts;
mod computers;
mod decisions;
mod digs;
mod end;
mod gates;
mod hiring;
mod monsters;
mod revisits;
mod shipyards;
mod towns;

const DUEL: &[u8] = include_bytes!("../../../../fixtures/maps/e08-duel-36.h3m");

fn rules(profile: &str) -> GameRuleset {
    let (core, part) =
        h3_pack_adventure::compile(&h3_pack_adventure::ORIGINAL_PACKS, profile).unwrap();
    let battle = h3_pack_battle::compile(
        &[
            h3_pack_battle::BASE_PACK,
            h3_pack_battle::AB_PACK,
            h3_pack_battle::SOD_PACK,
        ],
        profile,
    )
    .unwrap();
    let towns = h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS, profile).unwrap();
    GameRuleset::new(
        Arc::new(core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(towns),
    )
    .unwrap()
}

static FAITHFUL: LazyLock<GameRuleset> = LazyLock::new(|| rules("base:faithful"));
static STRICT: LazyLock<GameRuleset> = LazyLock::new(|| rules("base:strict-fixed"));

fn setup(rules: &GameRuleset) -> Arc<GameSetup> {
    let m = h3_map::read(DUEL, &h3_map::Limits::default()).unwrap();
    Arc::new(h3_map::import(&m, rules).unwrap())
}

static DUEL_SETUP: LazyLock<Arc<GameSetup>> = LazyLock::new(|| setup(&FAITHFUL));

/// The duel at `difficulty` with a land Cartographer near each hero: on the nearest tile it
/// reaches on day 1 by a last step not from above (a Cartographer is not entered from above,
/// ADV-OBJ-004).
fn chart_setup(rules: &GameRuleset, difficulty: u8) -> Arc<GameSetup> {
    beside(rules, difficulty, "base:cartographer_land")
}

/// The duel at `difficulty` with an object of the original packs' type `key` near each hero, as
/// [`chart_setup`]'s Cartographers (E08 T63a: a University's, an Arena's).
fn beside(rules: &GameRuleset, difficulty: u8, key: &str) -> Arc<GameSetup> {
    let mut setup = GameSetup::clone(&setup(rules));
    setup.difficulty = difficulty;
    let chart = rules.adventure().object_type_by_key(key);
    assert!(chart.is_some(), "the original packs' {key}");
    let state = GameState::new(rules, &setup, 0).unwrap();
    for hero in state.adventure().heroes() {
        let reach = state
            .adventure()
            .reach(rules.core(), rules.adventure(), state.heroes(), hero.id)
            .unwrap();
        let (_, anchor) = reach
            .tiles()
            .filter_map(|(pos, _)| {
                let path = reach.path(pos)?;
                let before = path.len().checked_sub(2).map_or(hero.pos, |i| path[i]);
                (before.y >= pos.y).then_some((path.len(), pos))
            })
            .min_by_key(|&(steps, _)| steps)
            .unwrap();
        setup.map.objects.push(ObjectSetup {
            scenery: Default::default(),
            anchor,
            blocked: TileMask::from_bits(1),
            visitable: TileMask::from_bits(1),
            object_type: chart,
            amount: None,
            drawn: TileMask::default(),
            monster: None,
            guards: None,
            holds: Default::default(),
            owner: None,
        });
    }
    Arc::new(setup)
}

/// The tiles of [`chart_setup`]'s Cartographers.
fn charts(setup: &GameSetup) -> Vec<h3_adventure::Pos> {
    let n = setup.map.objects.len() - setup.heroes.len();
    setup.map.objects[n..].iter().map(|o| o.anchor).collect()
}

fn env(seed: u64, max_days: u32) -> AdventureEnv {
    AdventureEnv::new(FAITHFUL.clone(), Arc::clone(&DUEL_SETUP), seed, max_days)
        .unwrap()
        .endless()
}

fn acting(env: &AdventureEnv) -> PlayerId {
    env.to_move().next().and_then(Seat::player).unwrap()
}

#[test]
fn the_duel_starts_with_red_to_move_and_both_its_heroes_free() {
    let env = env(1, 28);
    assert_eq!(env.tile_count(), 36 * 36 * 2);
    assert_eq!(
        env.to_move().collect::<Vec<_>>(),
        [Seat::Player(PlayerId::new(0))]
    );
    assert_eq!((env.day(), env.steps(), env.is_done()), (1, 0, false));
    assert_eq!(env.phase(PlayerId::new(0)), Phase::Adventure);
    let mut mask = [true; ENTRY_COUNT];
    env.legal_mask(PlayerId::new(0), &mut mask);
    // `EndTurn`, the two heroes' moves and their digs (E09 T82b: each with all its day's points
    // on land) alone.
    let mut expected = [false; ENTRY_COUNT];
    expected[..3].fill(true);
    expected[DIG_BASE..DIG_BASE + 2].fill(true);
    assert_eq!(mask, expected);
    env.legal_mask(PlayerId::new(1), &mut mask);
    assert_eq!(mask, [false; ENTRY_COUNT]);
    // After a legal `EndTurn` the tile head allows 0 alone; after an illegal one nothing.
    let mut tiles = Vec::new();
    env.tile_mask(PlayerId::new(0), END_TURN, &mut tiles);
    assert_eq!(tiles.len(), env.tile_count());
    assert_eq!(tiles.iter().filter(|&&t| t).count(), 1);
    assert!(tiles[0]);
    env.tile_mask(PlayerId::new(1), END_TURN, &mut tiles);
    assert!(!tiles.iter().any(|&t| t));
    assert_eq!(
        env.observation(PlayerId::new(1)),
        observe(
            env.state(),
            env.rules(),
            h3_game::Viewer::Player(PlayerId::new(1))
        )
    );
    // E09 T81b1: the puzzle on request, the engine's projection; none for a player not of the game.
    for player in (0..3).map(PlayerId::new) {
        let puzzle = h3_game::puzzle(env.state(), env.rules(), player);
        assert_eq!(env.puzzle(player), puzzle);
    }
    assert!(env.puzzle(PlayerId::new(0)).is_some());
    assert_eq!(env.puzzle(PlayerId::new(2)), None);
}

#[test]
fn tiles_and_actions_encode_as_documented() {
    let env = env(1, 0);
    let state = env.state();
    let pos = h3_adventure::Pos::new(5, 7, 1);
    assert_eq!(tile_index(state, pos), Some((36 + 7) * 36 + 5));
    assert_eq!(tile_pos(state, (36 + 7) * 36 + 5), Some(pos));
    assert_eq!(tile_index(state, h3_adventure::Pos::new(36, 0, 0)), None);
    assert_eq!(tile_index(state, h3_adventure::Pos::new(0, 36, 0)), None);
    assert_eq!(tile_index(state, h3_adventure::Pos::new(0, 0, 2)), None);
    assert_eq!(tile_pos(state, 36 * 36 * 2), None);
    assert_eq!(ACTION_ENCODING_VERSION, 31);
    assert_eq!((ACCEPT, DECLINE, BUILD_BOAT, ENTRY_COUNT), (9, 10, 17, 257));
    // E09 T79b (v29): the Castle Gate's eight by the visitor's slot, after the upgrades.
    assert_eq!(CASTLE_GATE_BASE, 241);
    assert_eq!(
        [Action::castle_gate(0, 9), Action::castle_gate(7, 9)],
        [Action::map(241, 9), Action::map(248, 9)]
    );
    // E09 T82b (v30): the dig's eight by the hero's slot, after the gates, tile 0.
    assert_eq!(DIG_BASE, 249);
    assert_eq!(
        [Action::dig(0), Action::dig(7)],
        [Action::map(249, 0), Action::map(256, 0)]
    );
    // E09 T78b (v28): every entry from the town's market window on moved by 8 (the casts' stride
    // 5 → 6, below).
    // E09 T59a (v24): a town's two war machines' purchases by their buildings' places, then its
    // boat, after the artifact sale.
    assert_eq!((WAR_MACHINE, WAR_MACHINES, TOWN_BOAT), (208, 2, 210));
    assert_eq!(
        [
            Action::war_machine(9, 0),
            Action::war_machine(9, 1),
            Action::town_boat(9)
        ],
        [
            Action::map(208, 9),
            Action::map(209, 9),
            Action::map(210, 9)
        ]
    );
    // E09 T59b1 (v25): a town's University opened for its visitor, then its garrison hero, after
    // the boat.
    assert_eq!((TOWN_UNIVERSITY, TOWN_STUDENTS), (211, 2));
    assert_eq!(
        [Action::town_university(9, 0), Action::town_university(9, 1)],
        [Action::map(211, 9), Action::map(212, 9)]
    );
    // E09 T59b2 (v26): a town's transformations, the visitor's army's seven slots, then the upper
    // bar's, after the University.
    assert_eq!((TOWN_TRANSFORM, TOWN_ARMIES, ARMY_SLOTS), (213, 2, 7));
    assert_eq!(
        [
            Action::town_transform(9, 0, 0),
            Action::town_transform(9, 0, 6),
            Action::town_transform(9, 1, 0),
            Action::town_transform(9, 1, 6)
        ],
        [
            Action::map(213, 9),
            Action::map(219, 9),
            Action::map(220, 9),
            Action::map(226, 9)
        ]
    );
    // E09 T70 (v27): a town's upgrades, the visitor's army's seven slots, then the upper bar's,
    // after the transformations.
    assert_eq!(TOWN_UPGRADE, 227);
    assert_eq!(
        [
            Action::town_upgrade(9, 0, 0),
            Action::town_upgrade(9, 0, 6),
            Action::town_upgrade(9, 1, 0),
            Action::town_upgrade(9, 1, 6)
        ],
        [
            Action::map(227, 9),
            Action::map(233, 9),
            Action::map(234, 9),
            Action::map(240, 9)
        ]
    );
    // E09 T58b (v23): a town's artifact sale after the window, the worn positions 0 to 13, then
    // the backpack's 0 to 7, each by its place, none past them, whatever the resource.
    assert_eq!(
        (MARKET_SELL_ARTIFACT, SALE_WORN, SALE_BACKPACK),
        (186, 14, 8)
    );
    let sale = |place| {
        answer_entry(h3_game::Answer::Market(
            h3_game::MarketAnswer::SellArtifact {
                place,
                take: h3_content::ResourceId::from_raw(3),
            },
        ))
    };
    let (worn, carried) = (
        |at| h3_game::ArtifactPlace::Worn(h3_game::Position(at)),
        h3_game::ArtifactPlace::Backpack,
    );
    assert_eq!(
        [
            worn(0),
            worn(13),
            worn(14),
            carried(0),
            carried(7),
            carried(8)
        ]
        .map(sale),
        [Some(186), Some(199), None, Some(200), Some(207), None]
    );
    // E09 T58a2 (v22): a town's market window after the casts.
    assert_eq!(
        (TOWN_MARKET, Action::town_market(9)),
        (185, Action::map(185, 9))
    );
    // E08 T144a2 (v21): five casts per hero slot after the spell book's purchase; since E09 T78b
    // (v28) six, Town Portal's the sixth; since E12 T28a (v31) ten, the four information spells'
    // the last four.
    assert_eq!(
        (TOWN_OPEN, SPELL_BOOK, CAST_BASE, CAST_SPELLS),
        (103, 104, 105, 10)
    );
    assert_eq!(
        h3_adventure::AdventureSpell::ALL.map(|spell| Action::cast(7, spell, 9)),
        [175, 176, 177, 178, 179, 180, 181, 182, 183, 184].map(|entry| Action::map(entry, 9))
    );
    assert_eq!((FIRST, SECOND, BUY_BASE, UNIVERSITY_SLOTS), (11, 12, 13, 4));
    assert_eq!((HIRE_BASE, HIRE_SLOTS, REVISIT_BASE), (18, 4, 22));
    assert_eq!((BUILD, RECRUIT, BUILDING_COUNT), (30, 31, 64));
    // E09 T28a (v11): the three hero moves between a town's bars.
    assert_eq!(TOWN_HEROES, 32);
    assert_eq!(
        TOWN_HERO_MOVES.map(|change| Action::town_heroes(9, change)),
        [Action::map(32, 9), Action::map(33, 9), Action::map(34, 9)]
    );
    // E09 T39a (v13): a map Tavern's answers by role, no new entry.
    let tavern = |answer| answer_entry(h3_game::Answer::Tavern(answer));
    assert_eq!(
        [
            tavern(h3_game::TavernAnswer::Hire { slot: 0 }),
            tavern(h3_game::TavernAnswer::Hire { slot: 1 }),
            tavern(h3_game::TavernAnswer::Hire { slot: 2 }),
            tavern(h3_game::TavernAnswer::Close),
        ],
        [Some(FIRST), Some(SECOND), None, Some(DECLINE)]
    );
    // E08 T133b (v14): a market's `Leave` the closing role; E08 T135a (v17): a trade of one lot
    // by its pair, a sale of one lot by its slot, a purchase by its entry; no transfer, no other
    // lot, nothing past the entries.
    assert_eq!((MARKET_TRADE, MARKET_PAIRS, MARKET_RESOURCES), (37, 42, 7));
    assert_eq!(
        (MARKET_SELL, ARMY_SLOTS, MARKET_BUY, MARKET_STOCK),
        (79, 7, 86, 7)
    );
    let market = |answer| answer_entry(h3_game::Answer::Market(answer));
    let resource = h3_content::ResourceId::from_raw;
    let (wood, mercury, gold, eighth) = (resource(0), resource(1), resource(6), resource(7));
    let trade = |give, take, lots| h3_game::MarketAnswer::Trade { give, take, lots };
    let sell = |slot, lots| h3_game::MarketAnswer::Sell {
        slot,
        take: gold,
        lots,
    };
    let buy = |entry| h3_game::MarketAnswer::Buy { entry, pay: wood };
    let transfer = h3_game::MarketAnswer::Transfer {
        resource: gold,
        amount: 1,
        to: PlayerId::new(1),
    };
    assert_eq!(
        [
            market(h3_game::MarketAnswer::Leave),
            market(trade(wood, mercury, 1)),
            market(trade(mercury, wood, 1)),
            market(trade(gold, wood, 1)),
            market(trade(gold, mercury, 2)),
            market(trade(gold, gold, 1)),
            market(trade(gold, eighth, 1)),
            market(trade(eighth, gold, 1)),
            market(sell(6, 1)),
            market(sell(7, 1)),
            market(sell(0, 2)),
            market(buy(6)),
            market(buy(7)),
            market(transfer),
        ],
        [
            Some(DECLINE),
            Some(37),
            Some(43),
            Some(73),
            None,
            None,
            None,
            None,
            Some(85),
            None,
            None,
            Some(92),
            None,
            None
        ]
    );
    // The pairs in their entries' order, given then wanted.
    let pairs: Vec<_> = (0..=MARKET_PAIRS).map(market_pair).collect();
    assert_eq!(pairs[0], Some((wood, mercury)));
    assert_eq!(pairs[41], Some((gold, resource(5))));
    assert_eq!(pairs[42], None);
    for (index, pair) in pairs.iter().enumerate().take(MARKET_PAIRS) {
        let (give, take) = pair.unwrap();
        assert_eq!(trade_entry(give, take), Some(MARKET_TRADE + index));
    }
    // E08 T134a (v15): an Altar's `Leave` the closing role; E08 T135a (v17): its two sacrifices,
    // whatever their sets (the listed ones are the alls).
    assert_eq!((ALTAR_ARTIFACTS, ALTAR_CREATURES), (93, 94));
    let altar = |answer| answer_entry(h3_game::Answer::Altar(answer));
    assert_eq!(
        [
            altar(h3_game::AltarAnswer::Leave),
            altar(h3_game::AltarAnswer::Artifacts(h3_game::AltarPlaces::NONE)),
            altar(h3_game::AltarAnswer::Creatures([1, 0, 0, 0, 0, 0, 0])),
        ],
        [Some(DECLINE), Some(93), Some(94)]
    );
    // E08 T134b1 (v16): a Hill Fort's `Leave` the closing role; E08 T135a (v17): its upgrades by
    // slot and its `All`.
    assert_eq!((HILL_FORT_UPGRADE, HILL_FORT_ALL), (95, 102));
    let fort = |answer| answer_entry(h3_game::Answer::HillFort(answer));
    assert_eq!(
        [
            fort(h3_game::HillFortAnswer::Leave),
            fort(h3_game::HillFortAnswer::Upgrade(0)),
            fort(h3_game::HillFortAnswer::Upgrade(6)),
            fort(h3_game::HillFortAnswer::Upgrade(7)),
            fort(h3_game::HillFortAnswer::All),
        ],
        [Some(DECLINE), Some(95), Some(101), None, Some(102)]
    );
    // E09 T38a2 (v12): a hire of each of the two tavern slots.
    assert_eq!((TAVERN_HIRE, TAVERN_SLOTS), (35, 2));
    assert_eq!(
        [Action::tavern_hire(9, 0), Action::tavern_hire(9, 1)],
        [Action::map(35, 9), Action::map(36, 9)]
    );
    // E09 T49a2 (v18): a town screen's opening, appended after the trades' and services'.
    assert_eq!(TOWN_OPEN, 103);
    assert_eq!(Action::town_open(9), Action::map(103, 9));
    // E09 T49b (v19): a spell book's purchase, after the opening.
    assert_eq!(SPELL_BOOK, 104);
    assert_eq!(Action::spell_book(9), Action::map(104, 9));
    assert_eq!(
        Action::recruit(7, 19),
        Action::Adventure(MapAction {
            entry: RECRUIT,
            tile: 7,
            building: 19
        })
    );
    assert_eq!(Action::revisit(3), Action::map(25, 0));
    assert_eq!(Action::end_turn(), Action::Adventure(MapAction::default()));
    assert_eq!(
        Action::build(40, 5),
        Action::Adventure(MapAction {
            entry: 30,
            tile: 40,
            building: 5
        })
    );
    // The duel has no town: no entrance, no build decodes.
    assert_eq!(town_tile(state, h3_contracts::TownId::new(0)), None);
    let red = PlayerId::new(0);
    assert_eq!(
        action::decode(state, env.rules(), red, Action::build(0, 0)),
        None
    );
    let map = |entry, tile| {
        Action::Adventure(MapAction {
            entry,
            tile,
            building: 0,
        })
    };
    assert_eq!(Action::move_to(2, 9), map(3, 9));
    assert_eq!(Action::accept(), map(9, 0));
    assert_eq!(Action::decline(), map(10, 0));
    assert_eq!(
        (Action::first(), Action::second(), Action::buy(3)),
        (map(11, 0), map(12, 0), map(16, 0))
    );
    assert_eq!(Action::build_boat(40), map(17, 40));
    assert_eq!((Action::hire(0), Action::hire(3)), (map(18, 0), map(21, 0)));
    assert_eq!(hero_in_slot(state, PlayerId::new(0), HERO_SLOTS), None);
    assert_eq!(hero_in_slot(state, PlayerId::new(1), 2), None);
    assert!(hero_in_slot(state, PlayerId::new(1), 1).is_some());
    // Version 19 (E08 T141a, GAM-HER-003): each player's slots are its list of heroes.
    for player in [PlayerId::new(0), PlayerId::new(1)] {
        let slots: Vec<_> = (0..HERO_SLOTS)
            .map_while(|slot| hero_in_slot(state, player, slot))
            .collect();
        assert_eq!(slots, state.adventure().hero_list(player));
    }
    for (error, text) in [
        (StepError::InvalidAction, "invalid action"),
        (StepError::EpisodeOver, "the episode is over"),
        (StepError::Hosted, "a computer seat of the env"),
        (StepError::Computer, "the env's computer could not go on"),
        (
            StepError::Rejected(GameCommandError::NotYourTurn(PlayerId::new(1))),
            "rejected: it is not player 1's turn",
        ),
    ] {
        assert_eq!(error.to_string(), text);
    }
}

/// One step of the property test's play.
#[derive(Debug, Clone)]
enum Pick {
    /// The acting seat's legal action, as the random agent picks it from this stream.
    Legal(u64),
    /// The acting player's first hero that can enter a Cartographer of [`chart_setup`] (or step
    /// toward the monster of [`monsters::monster_setup`]) does so; else as `Legal(0)`.
    Chart,
    /// The acting player's first hero that can reach another player's hero moves onto it (a
    /// battle, E08 T19b1); else as `Legal(0)`.
    Attack,
    /// An arbitrary map action of the acting seat (`None`) or of a player of the game, the one
    /// after the last or the neutral seat: the entry, tile and building modulo one more than their
    /// counts.
    Free {
        player: Option<u8>,
        entry: u8,
        tile: u32,
        building: u8,
    },
    /// An arbitrary battle action of a seat as `Free`'s, the entry and heads modulo one more than
    /// their counts.
    FreeBattle {
        player: Option<u8>,
        entry: u16,
        heads: (u16, u16, u16),
    },
}

fn pick() -> impl Strategy<Value = Pick> {
    prop_oneof![
        6 => any::<u64>().prop_map(Pick::Legal),
        1 => Just(Pick::Chart),
        1 => Just(Pick::Attack),
        1 => (proptest::option::of(any::<u8>()), any::<u8>(), any::<u32>(), any::<u8>())
            .prop_map(|(player, entry, tile, building)| Pick::Free { player, entry, tile, building }),
        1 => (proptest::option::of(any::<u8>()), any::<u16>(), any::<(u16, u16, u16)>())
            .prop_map(|(player, entry, heads)| Pick::FreeBattle { player, entry, heads }),
    ]
}

/// Whether `entry` is a hero's move, the only entry that reads the tile head.
fn is_move(entry: usize) -> bool {
    (MOVE_BASE..ACCEPT).contains(&entry)
}

/// The masks of `seat` agree with the game. In the map phase: an entry is legal exactly when its
/// tile mask has a tile; the entries without a tile are the commands [`legal_commands`] lists
/// (with an open decision its answers alone: `Decline`, and `Accept` while the offer stands; a
/// level-up's `First` and `Second`, E08 T30), tile
/// 0 alone their tile mask and the only tile they decode with; a move's tiles are the hero's legal
/// moves but its own tile (since encoding v3 other players' heroes' too, E08 T19b1), each decoding
/// to the query's path; [`BUILD_BOAT`]'s tiles are the anchors of the listed `BuildBoat`s'
/// Shipyards ([`check_build_boat`], E08 T85b2b); a revisit entry decodes to the `Revisit` of the
/// hero in its slot, none with no hero there (E08 T105b2), and a [`DIG_BASE`] entry to its `Dig`
/// (E09 T82b); [`BUILD`]'s tiles are the entrances of
/// the towns of the listed builds and its buildings theirs ([`check_build`], E09 T19c1), and
/// [`RECRUIT`]'s those of the listed recruitments (E09 T27); a [`TOWN_HEROES`] entry's the
/// entrances of the towns of the listed hero moves of its kind, each decoding to that move
/// ([`check_town_heroes`], E09 T28a), a [`TAVERN_HIRE`] entry's those of the listed hires of
/// its slot (E09 T38a2), [`TOWN_OPEN`]'s those of the listed openings (E09 T49a2),
/// [`SPELL_BOOK`]'s those of the listed spell books' purchases (E09 T49b) and [`TOWN_MARKET`]'s
/// those of the listed market windows (E09 T58a2); a cast entry's 0 alone
/// for its hero's listed cast without a target, the targets of its hero's query for Scuttle Boat
/// and Dimension Door, each decoding to that cast ([`casts::check_cast`], E08 T144a2); a
/// [`CASTLE_GATE_BASE`] entry's the entrances of the destinations of its hero's listed gates, each
/// decoding to that gate ([`gates::check_gate`], E09 T79b); after another entry the building head allows 0 alone at its first legal tile, nothing after an
/// illegal entry, and a building other than 0 decodes to nothing. In the battle phase (the neutral
/// seat's only phase) every map mask is empty. The battle masks: [`check_battle_masks`].
fn check_masks(env: &AdventureEnv, seat: impl Into<Seat>) -> Result<(), TestCaseError> {
    let seat = seat.into();
    let (state, rules) = (env.state(), env.rules());
    check_battle_masks(env, seat)?;
    let mut entries = [true; ENTRY_COUNT];
    env.legal_mask(seat, &mut entries);
    let mut tiles = Vec::new();
    let mut buildings = [true; BUILDING_COUNT];
    if env.phase(seat) == Phase::Battle {
        prop_assert_eq!(entries, [false; ENTRY_COUNT]);
        for entry in 0..=ENTRY_COUNT {
            env.tile_mask(seat, entry, &mut tiles);
            prop_assert!(!tiles.contains(&true), "entry {}", entry);
        }
        env.building_mask(seat, BUILD, 0, &mut buildings);
        prop_assert_eq!(buildings, [false; BUILDING_COUNT]);
        return Ok(());
    }
    let player = seat.player().unwrap();
    let commands = legal_commands(state, rules, Actor::Player(player));
    if state.decision(player).is_some() {
        let legal: Vec<usize> = (0..ENTRY_COUNT).filter(|&e| entries[e]).collect();
        prop_assert!(
            legal.contains(&DECLINE) && legal.iter().all(|&e| e == ACCEPT || e == DECLINE),
            "{:?}",
            legal
        );
    }
    // E08 T30: a level-up's answers alone.
    if state.level_up(player).is_some() {
        let legal: Vec<usize> = (0..ENTRY_COUNT).filter(|&e| entries[e]).collect();
        prop_assert_eq!(legal, [FIRST, SECOND]);
    }
    for (entry, &legal) in entries.iter().enumerate() {
        env.tile_mask(player, entry, &mut tiles);
        prop_assert_eq!(tiles.len(), env.tile_count());
        prop_assert_eq!(legal, tiles.iter().any(|&t| t), "entry {}", entry);
        if entry == BUILD || entry == RECRUIT {
            check_build(env, (player, entry), &commands, &tiles)?;
            continue;
        }
        // The building head after another entry (E09 T19c1): 0 alone at its first legal tile;
        // a building there names no command.
        let first = tiles
            .iter()
            .position(|&t| t)
            .map_or(0, |t| u32::try_from(t).unwrap());
        env.building_mask(player, entry, first, &mut buildings);
        let allowed: Vec<usize> = (0..BUILDING_COUNT).filter(|&b| buildings[b]).collect();
        prop_assert_eq!(
            allowed,
            if legal { vec![0] } else { vec![] },
            "entry {}",
            entry
        );
        let built = Action::Adventure(MapAction {
            entry,
            tile: first,
            building: 1,
        });
        prop_assert_eq!(action::decode(state, rules, player, built), None);
        if entry == BUILD_BOAT {
            check_build_boat(env, player, &commands, &tiles)?;
            continue;
        }
        if (TOWN_HEROES..MARKET_TRADE).contains(&entry)
            || entry == TOWN_OPEN
            || entry == SPELL_BOOK
            || entry == TOWN_MARKET
            || (WAR_MACHINE..CASTLE_GATE_BASE).contains(&entry)
        {
            check_town_heroes(env, (player, entry), &commands, &tiles)?;
            continue;
        }
        if (CASTLE_GATE_BASE..DIG_BASE).contains(&entry) {
            gates::check_gate(env, (player, entry), &commands, &tiles)?;
            continue;
        }
        if (CAST_BASE..TOWN_MARKET).contains(&entry) {
            casts::check_cast(env, (player, entry), &commands, &tiles)?;
            continue;
        }
        if !is_move(entry) {
            prop_assert_eq!(tiles.iter().filter(|&&t| t).count(), usize::from(legal));
            let command = action::decode(state, rules, player, Action::map(entry, 0));
            let revisits = REVISIT_BASE..REVISIT_BASE + HERO_SLOTS;
            if let Some(slot) = entry
                .checked_sub(REVISIT_BASE)
                .filter(|_| revisits.contains(&entry))
            {
                let revisit = hero_in_slot(state, player, slot)
                    .map(|hero| GameCommand::Adventure(AdventureCommand::Revisit { hero }));
                prop_assert_eq!(&command, &revisit);
            }
            // E09 T82b: a dig entry names its slot's hero's dig, legal where it is listed.
            let digs = DIG_BASE..ENTRY_COUNT;
            if let Some(slot) = entry.checked_sub(DIG_BASE) {
                let dig = hero_in_slot(state, player, slot)
                    .map(|hero| GameCommand::Adventure(AdventureCommand::Dig { hero }));
                prop_assert_eq!(&command, &dig);
            }
            prop_assert_eq!(
                legal,
                command
                    .as_ref()
                    .is_some_and(|command| commands.contains(command)),
                "entry {}",
                entry
            );
            // E08 T135a: a trade's or service's entry names an answer too.
            prop_assert!(
                revisits.contains(&entry) || digs.contains(&entry) || command.is_some(),
                "entry {}",
                entry
            );
            let off = Action::map(entry, 1);
            prop_assert_eq!(action::decode(state, rules, player, off), None);
            continue;
        }
        let Some(hero) = hero_in_slot(state, player, entry - MOVE_BASE) else {
            continue;
        };
        let reach = legal_moves(state, rules, Actor::Player(player), hero);
        let listed: Vec<u32> = reach
            .iter()
            .flat_map(|r| r.tiles())
            .map(|(pos, _)| tile_index(state, pos).unwrap())
            .collect();
        let masked: Vec<u32> = (0u32..)
            .zip(&tiles)
            .filter(|&(_, &t)| t)
            .map(|(i, _)| i)
            .collect();
        prop_assert_eq!(&masked, &listed);
        for &tile in masked.iter().step_by(17) {
            let action = Action::move_to(entry - MOVE_BASE, tile);
            let command = action::decode(state, rules, player, action);
            let path = reach
                .as_ref()
                .and_then(|r| r.path(tile_pos(state, tile).unwrap()));
            prop_assert_eq!(
                &command,
                &path.map(|path| GameCommand::Adventure(AdventureCommand::MoveHero { hero, path }))
            );
            prop_assert_eq!(
                action::encode(state, rules, player, &command.unwrap()),
                Some(action)
            );
        }
    }
    Ok(())
}

/// [`BUILD_BOAT`]'s `tiles` for `player` agree with the listed `commands` (E08 T85b2b): the
/// anchors of their `BuildBoat`s' Shipyards, each decoding to its command, which encodes back to
/// the action.
fn check_build_boat(
    env: &AdventureEnv,
    player: PlayerId,
    commands: &[GameCommand],
    tiles: &[bool],
) -> Result<(), TestCaseError> {
    let (state, rules) = (env.state(), env.rules());
    let mut listed: Vec<(u32, &GameCommand)> = commands
        .iter()
        .filter_map(|command| match command {
            GameCommand::Adventure(AdventureCommand::BuildBoat { anchor, .. }) => {
                Some((tile_index(state, *anchor).unwrap(), command))
            }
            _ => None,
        })
        .collect();
    listed.sort_by_key(|&(tile, _)| tile);
    let masked: Vec<u32> = (0u32..)
        .zip(tiles)
        .filter(|&(_, &t)| t)
        .map(|(i, _)| i)
        .collect();
    prop_assert_eq!(&masked, &listed.iter().map(|&(t, _)| t).collect::<Vec<_>>());
    for (tile, command) in listed {
        let action = Action::build_boat(tile);
        let decoded = action::decode(state, rules, player, action);
        prop_assert_eq!(decoded.as_ref(), Some(command));
        prop_assert_eq!(action::encode(state, rules, player, command), Some(action));
    }
    Ok(())
}

/// [`BUILD`]'s `tiles` for `player` agree with the listed `commands` (E09 T19c1): the entrances
/// of the towns of their builds; at each the building mask is the buildings of that town's listed
/// builds, each build decoding to its command, which encodes back to the action; at a tile with no
/// such town the building mask is empty. [`RECRUIT`]'s the same with the listed recruitments (E09
/// T27).
/// A [`TOWN_HEROES`] entry's tiles (E09 T28a): the entrances of the towns of the listed hero
/// moves of its kind, each decoding to its move, which encodes back to it; a [`TAVERN_HIRE`]
/// entry's the same with the listed hires of its slot (E09 T38a2), [`TOWN_OPEN`]'s with the listed
/// openings (E09 T49a2), [`SPELL_BOOK`]'s with the listed spell books' purchases (E09 T49b),
/// [`TOWN_MARKET`]'s with the listed market windows (E09 T58a2), a [`WAR_MACHINE`] entry's with the
/// listed purchases of its building's place ([`machine_place`]) and [`TOWN_BOAT`]'s with the
/// listed boats (E09 T59a), a [`TOWN_UNIVERSITY`] entry's with the listed openings for its
/// student, the town's visitor or garrison hero (E09 T59b1), a [`TOWN_TRANSFORM`] entry's with the
/// listed transformations of its army and slot (E09 T59b2), a [`TOWN_UPGRADE`] entry's with the
/// listed upgrades of its army and slot (E09 T70).
fn check_town_heroes(
    env: &AdventureEnv,
    (player, entry): (PlayerId, usize),
    commands: &[GameCommand],
    tiles: &[bool],
) -> Result<(), TestCaseError> {
    let (state, rules) = (env.state(), env.rules());
    let kind = TOWN_HERO_MOVES.get(entry - TOWN_HEROES).copied();
    let slot = entry.checked_sub(TAVERN_HIRE);
    let mut gates: Vec<u32> = commands
        .iter()
        .filter_map(|command| match *command {
            GameCommand::Town(TownCommand::Heroes { town, change }) if Some(change) == kind => {
                town_tile(state, town)
            }
            GameCommand::Town(TownCommand::Hire { town, slot: s })
                if Some(usize::from(s)) == slot =>
            {
                town_tile(state, town)
            }
            GameCommand::Town(TownCommand::Open { town }) if entry == TOWN_OPEN => {
                town_tile(state, town)
            }
            GameCommand::Town(TownCommand::BuySpellBook { town }) if entry == SPELL_BOOK => {
                town_tile(state, town)
            }
            GameCommand::Town(TownCommand::Market { town }) if entry == TOWN_MARKET => {
                town_tile(state, town)
            }
            GameCommand::Town(TownCommand::BuyWarMachine { town, building })
                if machine_place(env, town, building).map(|k| WAR_MACHINE + k) == Some(entry) =>
            {
                town_tile(state, town)
            }
            GameCommand::Town(TownCommand::BuildBoat { town }) if entry == TOWN_BOAT => {
                town_tile(state, town)
            }
            GameCommand::Town(TownCommand::University { town, hero }) => {
                let adventure = state.adventure();
                let students = [
                    adventure.town_visitor(town),
                    adventure.town_hero(town).map(|on| on.id),
                ];
                let k = students.iter().position(|&s| s == Some(hero))?;
                (TOWN_UNIVERSITY + k == entry).then(|| town_tile(state, town))?
            }
            GameCommand::Town(TownCommand::Transform { town, army, slot }) => {
                let a = match army {
                    h3_towns::TownArmy::Visitor => 0,
                    h3_towns::TownArmy::Garrison => 1,
                };
                let k = TOWN_TRANSFORM + a * ARMY_SLOTS + usize::from(slot);
                (k == entry).then(|| town_tile(state, town))?
            }
            GameCommand::Town(TownCommand::Upgrade {
                town, army, slot, ..
            }) => {
                let a = match army {
                    h3_towns::TownArmy::Visitor => 0,
                    h3_towns::TownArmy::Garrison => 1,
                };
                let k = TOWN_UPGRADE + a * ARMY_SLOTS + usize::from(slot);
                (k == entry).then(|| town_tile(state, town))?
            }
            _ => None,
        })
        .collect();
    gates.sort_unstable();
    let masked: Vec<u32> = (0u32..)
        .zip(tiles)
        .filter(|&(_, &t)| t)
        .map(|(i, _)| i)
        .collect();
    prop_assert_eq!(&masked, &gates);
    for gate in gates {
        let action = Action::map(entry, gate);
        let command = action::decode(state, rules, player, action);
        prop_assert!(
            command.as_ref().is_some_and(|c| commands.contains(c)),
            "{:?}",
            command
        );
        let back = action::encode(state, rules, player, command.as_ref().unwrap());
        prop_assert_eq!(back, Some(action));
    }
    Ok(())
}

/// The place of `building` among the buildings of `town`'s record that sell a war machine, in its
/// order (E09 T59a: the [`WAR_MACHINE`] entries' places).
fn machine_place(
    env: &AdventureEnv,
    town: h3_contracts::TownId,
    building: h3_towns::BuildingId,
) -> Option<usize> {
    let faction = env.state().towns().get(town)?.faction();
    let record = env.rules().towns().town(faction)?;
    record
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, b)| b.war_machine.is_some())
        .position(|(i, _)| i == building.index())
}

fn check_build(
    env: &AdventureEnv,
    (player, entry): (PlayerId, usize),
    commands: &[GameCommand],
    tiles: &[bool],
) -> Result<(), TestCaseError> {
    let (state, rules) = (env.state(), env.rules());
    let listed: Vec<(u32, usize, &GameCommand)> = commands
        .iter()
        .filter_map(|command| match command {
            GameCommand::Town(TownCommand::Build { town, building }) if entry == BUILD => {
                Some((town_tile(state, *town).unwrap(), building.index(), command))
            }
            GameCommand::Town(TownCommand::Recruit { town, building }) if entry == RECRUIT => {
                Some((town_tile(state, *town).unwrap(), building.index(), command))
            }
            _ => None,
        })
        .collect();
    let mut gates: Vec<u32> = listed.iter().map(|&(tile, ..)| tile).collect();
    gates.sort_unstable();
    gates.dedup();
    let masked: Vec<u32> = (0u32..)
        .zip(tiles)
        .filter(|&(_, &t)| t)
        .map(|(i, _)| i)
        .collect();
    prop_assert_eq!(&masked, &gates);
    let mut buildings = [true; BUILDING_COUNT];
    for &gate in &gates {
        env.building_mask(player, entry, gate, &mut buildings);
        let allowed: Vec<usize> = (0..BUILDING_COUNT).filter(|&b| buildings[b]).collect();
        let mut want: Vec<usize> = listed
            .iter()
            .filter(|&&(tile, ..)| tile == gate)
            .map(|&(_, building, _)| building)
            .collect();
        want.sort_unstable();
        prop_assert_eq!(allowed, want, "gate {}", gate);
    }
    for (tile, building, command) in listed {
        let building = u8::try_from(building).unwrap();
        let action = if entry == BUILD {
            Action::build(tile, building)
        } else {
            Action::recruit(tile, building)
        };
        let decoded = action::decode(state, rules, player, action);
        prop_assert_eq!(decoded.as_ref(), Some(command));
        prop_assert_eq!(action::encode(state, rules, player, command), Some(action));
    }
    if let Some(other) = (0u32..).find(|tile| !gates.contains(tile)) {
        env.building_mask(player, entry, other, &mut buildings);
        prop_assert_eq!(buildings, [false; BUILDING_COUNT]);
    }
    Ok(())
}

/// The battle masks of `seat` agree with its battle (E08 T19b1): outside a battle they are
/// empty and a battle action decodes to nothing, a battle command encodes to nothing; in one they
/// are the battle encoding's for the side it owns (empty while the other side is to act; the
/// neutral seat's battle is one whose unowned side is to act, E08 T20b3a), and each legal entry
/// with its first legal heads decodes to the battle's command, which encodes back to an action
/// that decodes to it again.
fn check_battle_masks(env: &AdventureEnv, seat: impl Into<Seat>) -> Result<(), TestCaseError> {
    let seat = seat.into();
    let (state, rules) = (env.state(), env.rules());
    let mut legal = LegalCommands::new();
    let (mut entries, mut spells, mut targets, mut seconds) = (
        [true; battle::ACTION_COUNT],
        [true; battle::SPELL_COUNT],
        [true; battle::TARGET_COUNT],
        [true; battle::TARGET_COUNT],
    );
    env.battle_mask(seat, &mut legal, &mut entries);
    let Some((fight, side)) = action::battle_of(state, seat) else {
        env.spell_mask(seat, battle::HERO_CAST, &mut legal, &mut spells);
        env.target_mask(seat, (battle::HERO_CAST, 0), &mut legal, &mut targets);
        let prefix = (battle::HERO_CAST, 0, 0);
        env.second_mask(seat, prefix, &mut legal, &mut seconds);
        prop_assert!(!entries.contains(&true) && !spells.contains(&true));
        prop_assert!(!targets.contains(&true) && !seconds.contains(&true));
        let wait = GameCommand::Battle(h3_battle::Command::Wait);
        prop_assert_eq!(action::encode(state, rules, seat, &wait), None);
        let wait = Action::Battle(battle::Action::entry(0));
        prop_assert_eq!(action::decode(state, rules, seat, wait), None);
        return Ok(());
    };
    let to_act = match seat {
        Seat::Player(player) => state.battle(player).unwrap().owner_to_act() == Some(player),
        Seat::Neutral => true,
    };
    let mut expected = [false; battle::ACTION_COUNT];
    battle::legal_mask(fight, rules.battle(), side, &mut legal, &mut expected);
    prop_assert_eq!(entries, expected);
    prop_assert_eq!(entries.contains(&true), to_act);
    let first = |mask: &[bool]| mask.iter().position(|&m| m);
    // Every ninth legal entry and the casts: each head's mask builds the battle's legal commands.
    let listed: Vec<usize> = (0..battle::ACTION_COUNT).filter(|&e| entries[e]).collect();
    let casts = [battle::HERO_CAST, battle::CREATURE_CAST];
    let some = listed
        .iter()
        .step_by(9)
        .chain(listed.iter().filter(|e| casts.contains(e)));
    for &entry in some {
        env.spell_mask(seat, entry, &mut legal, &mut spells);
        let spell = u16::try_from(first(&spells).unwrap()).unwrap();
        env.target_mask(seat, (entry, spell), &mut legal, &mut targets);
        let target = u16::try_from(first(&targets).unwrap()).unwrap();
        env.second_mask(seat, (entry, spell, target), &mut legal, &mut seconds);
        let second = u16::try_from(first(&seconds).unwrap()).unwrap();
        let chosen = battle::Action {
            entry: u32::try_from(entry).unwrap(),
            spell,
            target,
            second,
        };
        let command = action::decode(state, rules, seat, Action::Battle(chosen));
        let own = battle::decode(fight, rules.battle(), chosen).map(GameCommand::Battle);
        prop_assert!(command.is_some(), "entry {}", entry);
        prop_assert_eq!(&command, &own);
        let back = action::encode(state, rules, seat, &command.clone().unwrap());
        prop_assert!(matches!(back, Some(Action::Battle(_))));
        prop_assert_eq!(action::decode(state, rules, seat, back.unwrap()), command);
    }
    Ok(())
}

/// Whether `action` is legal for `seat` by its masks: a map action's entry, tile and building
/// (E09 T19c1), a battle action's entry and three heads.
fn legal_by_masks(env: &AdventureEnv, seat: Seat, action: Action) -> bool {
    match action {
        Action::Adventure(action) => {
            let mut entries = [false; ENTRY_COUNT];
            env.legal_mask(seat, &mut entries);
            let mut tiles = Vec::new();
            env.tile_mask(seat, action.entry, &mut tiles);
            let mut buildings = [false; BUILDING_COUNT];
            env.building_mask(seat, action.entry, action.tile, &mut buildings);
            entries.get(action.entry) == Some(&true)
                && tiles.get(action.tile as usize) == Some(&true)
                && buildings.get(usize::from(action.building)) == Some(&true)
        }
        Action::Battle(action) => {
            let mut legal = LegalCommands::new();
            let (mut entries, mut spells, mut targets) = (
                [false; battle::ACTION_COUNT],
                [false; battle::SPELL_COUNT],
                [false; battle::TARGET_COUNT],
            );
            let entry = action.entry as usize;
            env.battle_mask(seat, &mut legal, &mut entries);
            env.spell_mask(seat, entry, &mut legal, &mut spells);
            let heads = entries.get(entry) == Some(&true)
                && spells.get(usize::from(action.spell)) == Some(&true);
            env.target_mask(seat, (entry, action.spell), &mut legal, &mut targets);
            let heads = heads && targets.get(usize::from(action.target)) == Some(&true);
            let prefix = (entry, action.spell, action.target);
            env.second_mask(seat, prefix, &mut legal, &mut targets);
            heads && targets.get(usize::from(action.second)) == Some(&true)
        }
    }
}

/// The acting seat's move onto another player's hero, if one of its heroes can make it.
fn attack(env: &AdventureEnv, seat: Seat) -> Option<Action> {
    let heroes = env.state().adventure().heroes();
    let others: Vec<_> = heroes
        .iter()
        .filter(|h| Some(h.owner) != seat.player())
        .collect();
    enter_chart(env, seat, &others.iter().map(|h| h.pos).collect::<Vec<_>>())
}

/// The acting seat's move onto one of `charts`, if one of its heroes can make it.
fn enter_chart(env: &AdventureEnv, seat: Seat, charts: &[h3_adventure::Pos]) -> Option<Action> {
    let mut tiles = Vec::new();
    (0..HERO_SLOTS).find_map(|slot| {
        env.tile_mask(seat, MOVE_BASE + slot, &mut tiles);
        charts
            .iter()
            .filter_map(|&pos| tile_index(env.state(), pos))
            .find(|&tile| tiles[tile as usize])
            .map(|tile| Action::move_to(slot, tile))
    })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 16, ..ProptestConfig::default() })]

    /// Random play of legal and arbitrary actions on the duel with a Cartographer beside each
    /// hero, or (E08 T19b1) with blue's hero two steps from red's ([`battles::battle_setup`]), or
    /// (E08 T20b3a) with a monster beside red's hero ([`monsters::monster_setup`], aimed at by
    /// `Chart`), or (E08 T85b2b) with a Shipyard of each player's beside its hero
    /// ([`shipyards::shipyard_setup`], aimed at by `Chart`), or (E09 T9c) on the town map
    /// ([`towns::town_setup`], `Chart` aimed at the towns' entrances: captures and sieges), or (E08
    /// T144a2) with those Shipyards and every hero a caster of the five adventure spells
    /// ([`casts::caster_setup`], `Chart` aimed at the Shipyards), at any
    /// difficulty (4, impossible, cannot pay an offer): the masks of both phases
    /// agree with the game for every seat, the neutral one included; a legal action is accepted
    /// and does what `apply` does with its command under the seat's actor; an action outside the
    /// masks is refused and leaves the environment as it was.
    #[test]
    fn steps_agree_with_the_masks_and_the_game(
        seed in any::<u64>(),
        strict in any::<bool>(),
        kind in 0u8..6,
        difficulty in 0u8..5,
        picks in proptest::collection::vec(pick(), 1..60),
    ) {
        let rules = if strict { &*STRICT } else { &*FAITHFUL };
        let (setup, charts) = match kind {
            4 => (towns::town_setup(rules, difficulty), Vec::new()),
            0 => {
                let setup = chart_setup(rules, difficulty);
                let charts = charts(&setup);
                (setup, charts)
            }
            1 => (battles::battle_setup(rules, difficulty).0, Vec::new()),
            3 => {
                let setup = shipyards::shipyard_setup(rules, difficulty);
                let anchors = shipyards::shipyards(&setup);
                (setup, anchors)
            }
            5 => {
                let setup = casts::caster_setup(rules, difficulty);
                let anchors = shipyards::shipyards(&setup);
                (setup, anchors)
            }
            _ => {
                let (setup, monster) = monsters::monster_setup(rules, difficulty);
                (setup, vec![monster])
            }
        };
        let mut env = AdventureEnv::new(rules.clone(), setup, seed, 0).unwrap().endless();
        let charts = if kind == 4 { towns::entrances(env.state()) } else { charts };
        let players = u8::try_from(env.state().players()).unwrap();
        let seats: Vec<Seat> = (0..players)
            .map(|p| Seat::Player(PlayerId::new(p)))
            .chain([Seat::Neutral])
            .collect();
        // The seat of a free pick: a player of the game, the one after the last, or the neutral
        // seat.
        let seat_of = |p: u8| match p % (players + 2) {
            n if n == players + 1 => Seat::Neutral,
            n => Seat::Player(PlayerId::new(n)),
        };
        for pick in &picks {
            let movers: Vec<Seat> = env.to_move().collect();
            for &seat in &seats {
                check_masks(&env, seat)?;
                // A seat to move has a legal action in its phase, any other none (E08 T19b1:
                // in a battle the owner of the side to act moves; T20b3a: the neutral seat for
                // an unowned side).
                let mut entries = [false; ENTRY_COUNT];
                env.legal_mask(seat, &mut entries);
                let mut fights = [false; battle::ACTION_COUNT];
                env.battle_mask(seat, &mut LegalCommands::new(), &mut fights);
                let any = entries.contains(&true) || fights.contains(&true);
                prop_assert_eq!(any, movers.contains(&seat), "{:?}", seat);
                if seat == Seat::Neutral {
                    prop_assert_eq!(env.neutral_observation().is_some(), any);
                }
            }
            let actor = env.to_move().next().unwrap();
            let (seat, action) = match *pick {
                Pick::Legal(stream) => {
                    let mut rng = Rng::for_stream(stream, StreamId::AGENT);
                    (actor, choose(&env, actor, &mut rng))
                }
                Pick::Chart | Pick::Attack => {
                    let mut rng = Rng::for_stream(0, StreamId::AGENT);
                    let aimed = if matches!(pick, Pick::Chart) {
                        enter_chart(&env, actor, &charts)
                    } else {
                        attack(&env, actor)
                    };
                    (actor, aimed.unwrap_or_else(|| choose(&env, actor, &mut rng)))
                }
                Pick::Free { player, entry, tile, building } => {
                    let seat = player.map_or(actor, seat_of);
                    let entry = usize::from(entry) % (ENTRY_COUNT + 1);
                    let tile = tile % (u32::try_from(env.tile_count()).unwrap() + 1);
                    let building = building % (u8::try_from(BUILDING_COUNT).unwrap() + 1);
                    (seat, Action::Adventure(MapAction { entry, tile, building }))
                }
                Pick::FreeBattle { player, entry, heads: (spell, target, second) } => {
                    let seat = player.map_or(actor, seat_of);
                    let heads = |head: u16, count: usize| head % (u16::try_from(count).unwrap() + 1);
                    (seat, Action::Battle(battle::Action {
                        entry: u32::from(entry) % (u32::try_from(battle::ACTION_COUNT).unwrap() + 1),
                        spell: heads(spell, battle::SPELL_COUNT),
                        target: heads(target, battle::TARGET_COUNT),
                        second: heads(second, battle::TARGET_COUNT),
                    }))
                }
            };
            let legal = legal_by_masks(&env, seat, action);
            let command = action::decode(env.state(), env.rules(), seat, action);
            let mut expected = env.state().clone();
            let applied = command.clone().map(|command| {
                apply(&mut expected, env.rules(), seat.actor(), command, &mut Vec::new())
            });
            let (hash, steps) = (env.state_hash(), env.steps());
            let mut events = Vec::new();
            let result = env.step_with(seat, action, &mut events);
            if legal {
                prop_assert_eq!(
                    result,
                    Ok(StepResult {
                        done: false,
                        truncated: false,
                        result: None,
                        defeated: Players::NONE,
                    })
                );
            }
            match result {
                Ok(_) => {
                    prop_assert!(legal, "{:?} {:?} accepted outside the masks", seat, action);
                    prop_assert_eq!(applied, Some(Ok(())));
                    prop_assert_eq!(env.state(), &expected);
                    prop_assert_eq!(env.steps(), steps + 1);
                    // A command tells something, but a one-step visit that does nothing (a
                    // border guard's or gate's without the key, E08 T15a, T15b) and a revisit of
                    // one (a Keymaster's tent whose key the player holds, E08 T105b2).
                    let silent = matches!(
                        &command,
                        Some(GameCommand::Adventure(AdventureCommand::MoveHero { path, .. }))
                            if path.len() == 1
                                && expected.adventure().map().tile(path[0]).is_some_and(|t| t.visitable)
                    ) || matches!(
                        &command,
                        Some(GameCommand::Adventure(AdventureCommand::Revisit { .. }))
                    );
                    prop_assert!(!events.is_empty() || silent);
                }
                Err(error) => {
                    prop_assert!(!legal);
                    prop_assert_eq!((env.state_hash(), env.steps()), (hash, steps));
                    prop_assert!(events.is_empty());
                    match error {
                        StepError::InvalidAction => prop_assert_eq!(command, None),
                        StepError::Rejected(e) => prop_assert_eq!(applied, Some(Err(e))),
                        StepError::EpisodeOver => prop_assert!(false, "no day limit"),
                        StepError::Hosted | StepError::Computer => {
                            prop_assert!(false, "no computer seat");
                        }
                    }
                }
            }
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 12, ..ProptestConfig::default() })]

    /// Clone equivalence: a fork playing on leaves its parent as it was, and a fork and its
    /// parent evolve identically under the same agent.
    #[test]
    fn forks_evolve_as_their_parent(seed in any::<u64>(), agent in any::<u64>(), prefix in 1u32..80) {
        let mut parent = env(seed, 0);
        random_rollout(&mut parent, agent, prefix);
        let hash = parent.state_hash();
        let mut wild = parent.fork();
        random_rollout(&mut wild, agent ^ 1, 40);
        prop_assert_eq!(parent.state_hash(), hash);
        let mut fork = parent.fork();
        let a = random_rollout(&mut parent, agent, 40);
        let b = random_rollout(&mut fork, agent, 40);
        prop_assert_eq!(a, b);
        prop_assert_eq!(parent.state(), fork.state());
        prop_assert_eq!(parent.state_hash(), fork.state_hash());
    }
}

#[test]
fn rollouts_are_deterministic_and_end_at_the_day_limit() {
    let mut a = env(7, 4);
    let mut b = env(7, 4);
    let ra = random_rollout(&mut a, 11, 0);
    assert_eq!(ra, random_rollout(&mut b, 11, 0));
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(ra.day, 5);
    assert!(ra.steps > 8, "{ra:?}");
    assert!(a.is_done());
    assert_eq!(a.to_move().count(), 0);
    let mut mask = [true; ENTRY_COUNT];
    a.legal_mask(PlayerId::new(0), &mut mask);
    assert_eq!(mask, [false; ENTRY_COUNT]);
    let mut tiles = vec![true];
    a.tile_mask(PlayerId::new(0), END_TURN, &mut tiles);
    assert!(!tiles.iter().any(|&t| t));
    battles::assert_no_battle_masks(&a, PlayerId::new(0));
    assert_eq!(
        a.step(PlayerId::new(0), Action::end_turn()),
        Err(StepError::EpisodeOver)
    );
    // The heroes moved: random play is not only ending turns.
    let start = env(7, 4);
    let moved = a
        .state()
        .adventure()
        .heroes()
        .iter()
        .zip(start.state().adventure().heroes())
        .filter(|(now, then)| now.pos != then.pos)
        .count();
    assert!(moved >= 2, "{moved} heroes moved");
    a.reset(7).unwrap();
    assert_eq!((a.day(), a.steps(), a.is_done()), (1, 0, false));
    assert_eq!(a.state(), start.state());
    // A step limit stops a rollout early.
    let mut c = env(7, 4);
    assert_eq!(random_rollout(&mut c, 11, 5).steps, 5);
}

/// Counts the moves `player`'s flyers (`passed[0]`) and water walkers (`passed[1]`) may make that
/// pass over water or, for a flyer, over a tile an object blocks, and checks that each tile their
/// move heads allow is one a hero may stop on: land no live object blocks but where one is visited
/// (an entered object, a neighbour's visit; another player's hero stands on land).
fn check_lifted(env: &AdventureEnv, player: PlayerId, passed: &mut [usize; 2]) {
    let (state, rules) = (env.state(), env.rules());
    let adventure = state.adventure();
    let live = |pos: h3_adventure::Pos| {
        let objects = adventure.map().objects().iter().enumerate();
        objects
            .filter(|&(i, _)| !adventure.is_removed(i))
            .map(|(_, o)| o.covers(pos))
            .fold((false, false), |(b, v), (ob, ov)| (b || ob, v || ov))
    };
    let water = |pos| {
        let tile = adventure.map().tile(pos).unwrap();
        matches!(
            rules.adventure().passage(tile.terrain),
            Some(h3_adventure::Passage::Water(_))
        )
    };
    let mut tiles = Vec::new();
    for slot in 0..HERO_SLOTS {
        let Some(hero) = hero_in_slot(state, player, slot) else {
            continue;
        };
        let movement = h3_heroes::movement(state.hero(hero).unwrap(), rules.core());
        let kind = match (movement.flying, movement.water_walking) {
            (Some(_), _) => 0,
            (None, Some(_)) => 1,
            (None, None) => continue,
        };
        env.tile_mask(player, MOVE_BASE + slot, &mut tiles);
        let reach = legal_moves(state, rules, Actor::Player(player), hero);
        for tile in (0u32..).zip(&tiles).filter(|&(_, &t)| t).map(|(i, _)| i) {
            let pos = tile_pos(state, tile).unwrap();
            let (blocked, visited) = live(pos);
            assert!(
                !water(pos) && (!blocked || visited),
                "{hero:?} may stop on {pos:?}"
            );
            let path = reach.as_ref().and_then(|r| r.path(pos)).unwrap();
            let over = &path[..path.len() - 1];
            let lifted = over.iter().any(|&p| {
                let (blocked, visited) = live(p);
                water(p) || (kind == 0 && blocked && !visited)
            });
            passed[kind] += usize::from(lifted);
        }
    }
}

/// The env plays flyers and water walkers (E08 T42, increment 5's design note §8 in `E08-log.md`:
/// no encoding change): on the duel (red's surface hero flies, its underground hero walks on water,
/// `fixtures.rs`' kits), over five random games of two weeks (four before E09 T82b, whose digs
/// left the water walker's on land), their move heads allow only tiles a hero
/// may stop on, the reach's stop tiles (`steps_agree_with_the_masks_and_the_game` checks them
/// against the reach), and some of those tiles are reached over water or (the flyer) over tiles
/// objects block.
// covers: ADV-MOV-007, ADV-MOV-009, ADV-MOV-010
#[test]
fn a_flyer_and_a_water_walker_are_masked_by_their_stop_tiles() {
    let mut passed = [0; 2];
    for seed in 0..5 {
        let mut env = env(seed, 14);
        let mut rng = Rng::for_stream(seed, StreamId::AGENT);
        loop {
            let Some(seat) = env.to_move().next() else {
                break;
            };
            if let (Seat::Player(player), Phase::Adventure) = (seat, env.phase(seat)) {
                check_lifted(&env, player, &mut passed);
            }
            let action = choose(&env, seat, &mut rng);
            env.step(seat, action).unwrap();
        }
    }
    assert!(passed.iter().all(|&n| n > 0), "{passed:?}");
}

fn duel_map() -> replay::MapRef {
    replay::MapRef {
        path: "fixtures/maps/e08-duel-36.h3m".to_owned(),
        content_hash: replay::map_content_hash(DUEL),
        import_version: h3_map::MAP_IMPORT_VERSION,
    }
}

fn record(seed: u64, agent_seed: u64, max_days: u32) -> replay::Replay {
    networked: false,
    let options = replay::RecordOptions {
        seed,
        agent_seed,
        max_days,
        max_steps: 0,
        checkpoint_every: 10,
        endless: true,
    };
    replay::Replay::record_random(&FAITHFUL, Arc::clone(&DUEL_SETUP), duel_map(), options).unwrap()
}

/// A replay records the commands the random rollout plays and verifies against the game.
#[test]
fn a_recorded_game_is_the_rollout_and_verifies() {
    let r = record(3, 5, 3);
    let mut e = env(3, 3);
    let played = random_rollout(&mut e, 5, 0);
    assert_eq!(r.commands.len(), played.steps as usize);
    assert_eq!((r.final_hash, r.final_day), (e.state_hash(), 4));
    assert_eq!(r.checkpoints.len(), r.commands.len() / 10);
    assert!(
        r.commands
            .iter()
            .any(|(_, c)| matches!(c, GameCommand::Adventure(_)))
    );
    assert_eq!(r.verify(&FAITHFUL, &duel_map(), &DUEL_SETUP), Ok(()));
    // A step limit stops the record early; no checkpoints without an interval.
    let short = replay::Replay::record_random(
        &FAITHFUL,
        Arc::clone(&DUEL_SETUP),
        duel_map(),
        replay::RecordOptions {
            seed: 3,
            agent_seed: 5,
            max_days: 0,
            max_steps: 4,
            checkpoint_every: 0,
            endless: true,
        },
    )
    .unwrap();
    assert_eq!((short.commands.len(), short.checkpoints.len()), (4, 0));
    assert_eq!(short.verify(&FAITHFUL, &duel_map(), &DUEL_SETUP), Ok(()));
}

/// E10 decision 26, the fixtures' switch: an endless env's games are endless, and so are the
/// replays it records ([`replay::RecordOptions::endless`], E10 T6b); a scripted game recorded
/// endless says so and verifies as endless alone (the flag is in the state's hash), one recorded
/// plainly as plain alone.
#[test]
fn an_endless_replay_verifies_as_endless_alone() {
    assert!(env(1, 0).state().is_endless());
    assert!(record(3, 5, 1).endless);
    let first = env(1, 0).to_move().next().unwrap();
    let commands = vec![(first.actor(), GameCommand::EndTurn)];
    let game = (&**DUEL_SETUP, duel_map());
    let endless =
        replay::Replay::record_endless_commands(&FAITHFUL, game.clone(), 1, commands.clone(), 1)
            .unwrap();
    let plain = replay::Replay::record_commands(&FAITHFUL, game, 1, commands, 1).unwrap();
    assert!(endless.endless && !plain.endless);
    assert_ne!(endless.final_hash, plain.final_hash);
    for replay in [&endless, &plain] {
        assert_eq!(replay.verify(&FAITHFUL, &duel_map(), &DUEL_SETUP), Ok(()));
        let state = replay.new_game(&FAITHFUL, &DUEL_SETUP).unwrap();
        assert_eq!(state.is_endless(), replay.endless);
        let flipped = replay::Replay {
            networked: false,
            endless: !replay.endless,
            ..replay.clone()
        };
        assert!(matches!(
            flipped.verify(&FAITHFUL, &duel_map(), &DUEL_SETUP),
            Err(replay::ReplayError::HashMismatch { step: 1, .. })
        ));
    }
    // A network game's (format v45, GAM-TEM-005): kept so only with allies.
    let networked = replay::Replay {
        networked: false,
        networked: true,
        ..plain
    };
    let mut allied = (**DUEL_SETUP).clone();
    for player in &mut allied.players {
        player.team = 0;
    }
    for (setup, kept) in [(&**DUEL_SETUP, false), (&allied, true)] {
        let state = networked.new_game(&FAITHFUL, setup).unwrap();
        assert_eq!(state.is_networked(), kept);
    }
}

/// Every way a replay can go wrong is reported, the first one found.
#[test]
fn a_tampered_replay_is_refused_with_its_reason() {
    use replay::ReplayError as E;
    let good = record(2, 9, 2);
    let verify = |r: &replay::Replay| r.verify(&FAITHFUL, &duel_map(), &DUEL_SETUP);
    let mut r = good.clone();
    r.header.profile = "base:strict-fixed".to_owned();
    assert_eq!(verify(&r), Err(E::Incompatible("profile")));
    // The strict rules are other rules: the header says so before any command runs.
    assert_eq!(
        good.verify(&STRICT, &duel_map(), &DUEL_SETUP),
        Err(E::Incompatible("profile"))
    );
    for (field, edit) in [
        (
            "format_version",
            (|r| r.header.format_version += 1) as fn(&mut replay::Replay),
        ),
        ("packs", |r| r.header.packs.pop().map_or((), drop)),
        ("options", |r| {
            r.header
                .options
                .push(("option.base.x".into(), h3_content::OptionValue::Int(1)))
        }),
        ("ruleset_hash", |r| r.header.ruleset_hash ^= 1),
        ("adventure_ruleset_hash", |r| {
            r.header.adventure_ruleset_hash ^= 1
        }),
        // Format v9 (E09 T5a2).
        ("town_ruleset_hash", |r| r.header.town_ruleset_hash ^= 1),
        ("rng", |r| r.header.rng_version += 1),
        ("hash", |r| r.header.hash_algorithm.push('x')),
        ("state_hash_versions", |r| {
            r.header.adventure_state_hash_version += 1
        }),
        ("map.hash", |r| r.map.content_hash ^= 1),
        ("map.import_version", |r| r.map.import_version += 1),
    ] {
        let mut r = good.clone();
        edit(&mut r);
        assert_eq!(verify(&r), Err(E::Incompatible(field)), "{field}");
    }
    // The engine version is informational, the path too (the hash names the file).
    let mut r = good.clone();
    r.header.engine_version.push('x');
    r.map.path.push('x');
    assert_eq!(verify(&r), Ok(()));
    let mut r = good.clone();
    r.checkpoints.pop();
    assert_eq!(verify(&r), Err(E::CheckpointCount));
    let mut r = good.clone();
    r.checkpoints[0] ^= 1;
    assert!(matches!(verify(&r), Err(E::HashMismatch { step: 10, .. })));
    let mut r = good.clone();
    r.final_hash ^= 1;
    let n = r.commands.len();
    assert!(matches!(verify(&r), Err(E::HashMismatch { step, .. }) if step == n));
    let mut r = good.clone();
    r.final_day += 1;
    assert_eq!(
        verify(&r),
        Err(E::DayMismatch {
            expected: good.final_day + 1,
            actual: good.final_day
        })
    );
    // A command of the player not acting, then the game's own seed changed.
    let mut r = good.clone();
    let first = match r.commands[0].0 {
        Actor::Player(player) => player.raw(),
        Actor::System => 1,
    };
    r.commands[0].0 = Actor::Player(PlayerId::new(1 - first));
    assert!(matches!(
        verify(&r),
        Err(E::Rejected {
            step: 0,
            error: GameCommandError::NotYourTurn(_)
        })
    ));
    let mut r = good.clone();
    r.seed ^= 1;
    let changed = verify(&r);
    assert!(
        matches!(changed, Err(E::HashMismatch { .. })),
        "{changed:?}"
    );
    // Each error explains itself.
    for e in [
        E::Incompatible("profile"),
        E::Setup(h3_game::GameSetupError::Players(9)),
        E::Rejected {
            step: 0,
            error: GameCommandError::NotYourTurn(PlayerId::new(1)),
        },
        E::HashMismatch {
            step: 1,
            expected: 1,
            actual: 2,
        },
        E::CheckpointCount,
        E::DayMismatch {
            expected: 2,
            actual: 3,
        },
    ] {
        assert!(!e.to_string().is_empty());
    }
}

/// A command whose path the env's action could not name (a client's own path) steps the env and
/// replays: the replay holds commands, not actions (the user, T9b).
#[test]
fn a_path_of_the_players_own_choice_steps_and_replays() {
    let mut e = env(1, 0);
    let player = acting(&e);
    let hero = hero_in_slot(e.state(), player, 0).unwrap();
    let reach = legal_moves(e.state(), e.rules(), Actor::Player(player), hero).unwrap();
    // A reachable tile two steps away, reached through a neighbour other than the query's.
    let (target, detour) = reach
        .tiles()
        .filter_map(|(pos, _)| {
            let path = reach.path(pos)?;
            let [first, second] = path.as_slice() else {
                return None;
            };
            let other = reach.tiles().map(|(p, _)| p).find(|&p| {
                p != *first
                    && neighbours(p, *second)
                    && neighbours(p, e.state().adventure().hero(hero).unwrap().pos)
            })?;
            Some((*second, vec![other, *second]))
        })
        .next()
        .expect("the duel has a tile with two two-step paths");
    let canonical = action::decode(
        e.state(),
        e.rules(),
        player,
        Action::move_to(0, tile_index(e.state(), target).unwrap()),
    )
    .unwrap();
    let own = GameCommand::Adventure(AdventureCommand::MoveHero { hero, path: detour });
    assert_ne!(own, canonical);
    // The action names the destination: the own path encodes to the query's.
    assert_eq!(
        action::encode(e.state(), e.rules(), player, &own),
        action::encode(e.state(), e.rules(), player, &canonical)
    );
    e.step_command(player, own.clone(), &mut h3_game::NoopSink)
        .unwrap();
    let replay = replay::Replay {
        networked: false,
        header: replay::ReplayHeader::current(&FAITHFUL),
        map: duel_map(),
        seed: 1,
        difficulty: h3_game::DEFAULT_DIFFICULTY,
        players: Vec::new(),
        endless: true, // the env's fixtures' switch (E10 decision 26)
        commands: vec![(Actor::Player(player), own)],
        checkpoint_every: 0,
        checkpoints: Vec::new(),
        final_day: 1,
        final_hash: e.state_hash(),
    };
    assert_eq!(replay.verify(&FAITHFUL, &duel_map(), &DUEL_SETUP), Ok(()));
}

fn neighbours(a: h3_adventure::Pos, b: h3_adventure::Pos) -> bool {
    a.level == b.level && a != b && a.x.abs_diff(b.x) <= 1 && a.y.abs_diff(b.y) <= 1
}

/// A refused command of the player's own leaves the env as it was and emits nothing; after the
/// episode no command steps.
#[test]
fn a_refused_command_changes_nothing() {
    #[derive(Default)]
    struct Count(usize);
    impl h3_game::Sink for Count {
        fn emit(&mut self, _: h3_game::GameEvent) {
            self.0 += 1;
        }
    }
    let mut e = env(1, 1);
    let player = acting(&e);
    let hero = hero_in_slot(e.state(), player, 0).unwrap();
    let at = e.state().adventure().hero(hero).unwrap().pos;
    let far = h3_adventure::Pos::new(at.x + 3, at.y, at.level);
    let (hash, steps) = (e.state_hash(), e.steps());
    for path in [Vec::new(), vec![far], vec![at]] {
        let mut sink = Count::default();
        let move_hero = GameCommand::Adventure(AdventureCommand::MoveHero { hero, path });
        let refused = e.step_command(player, move_hero, &mut sink);
        assert!(
            matches!(refused, Err(StepError::Rejected(_))),
            "{refused:?}"
        );
        assert_eq!((e.state_hash(), e.steps(), sink.0), (hash, steps, 0));
    }
    let other = PlayerId::new(1 - player.raw());
    let mut sink = Count::default();
    assert_eq!(
        e.step_command(other, GameCommand::EndTurn, &mut sink),
        Err(StepError::Rejected(GameCommandError::NotYourTurn(other)))
    );
    assert_eq!((e.state_hash(), sink.0), (hash, 0));
    random_rollout(&mut e, 3, 0);
    assert!(e.is_done());
    let hash = e.state_hash();
    assert_eq!(
        e.step_command(PlayerId::new(0), GameCommand::EndTurn, &mut sink),
        Err(StepError::EpisodeOver)
    );
    assert_eq!((e.state_hash(), sink.0), (hash, 0));
}

#[test]
fn a_record_needs_a_limit() {
    let options = replay::RecordOptions {
        seed: 1,
        agent_seed: 1,
        max_days: 0,
        max_steps: 0,
        checkpoint_every: 0,
        endless: true,
    };
    let none =
        replay::Replay::record_random(&FAITHFUL, Arc::clone(&DUEL_SETUP), duel_map(), options);
    assert_eq!(none, Err(replay::RecordError::NoLimit));
    for e in [
        replay::RecordError::NoLimit,
        replay::RecordError::Setup(h3_game::GameSetupError::Players(9)),
        replay::RecordError::Refused {
            step: 3,
            error: StepError::InvalidAction,
        },
    ] {
        assert!(!e.to_string().is_empty());
    }
}
