//! The town trades map committed under `fixtures/maps/` (E09 T60c, the town epic's design note
//! §117; increment 6's own map): red's Tower "Emporium" with the Marketplace and the Artifact
//! Merchants, red's Stronghold "Warcamp" with the Marketplace, the Freelancer's Guild, the
//! Blacksmith and the Ballista Yard, red's Necropolis "Ossuary" with the Skeleton Transformer and a
//! Shipyard on the coast, red's Conflux "Lyceum" with the Marketplace and the Magic University;
//! blue's Dungeon "Bazaar" with the Marketplace and the merchants and blue's Castle "Mart" with a
//! Marketplace (blue's two); a visitor in each but the Mart, red's Wizard beside the Emporium
//! wearing every body position but the war machines' (the fifth misc position too) with a full
//! backpack. Written by [`crate::writer`] as the guild map (`guild_map.rs`); the golden replays
//! `town-trades-*` play it (`crates/h3-cli/tests/adventure_replays.rs`), each with a test here
//! that plays its commands and checks what it shows. The tests check that the committed file reads
//! to the map written here and imports with its towns, heroes and spot. It rewrites the file when
//! `H3_WRITE_FIXTURES` is set (a change invalidates the replays that name the map by content hash,
//! ADV-Q2).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::towns_map::{at, town, with_army};
use crate::import::codes;
use crate::writer as w;
use crate::{Limits, RawMap, import, read};
use h3_adventure::{AdventureCommand, Lot, Pos};
use h3_content::{ArtifactTypeId, CreatureTypeId, ResourceId, SkillId};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_game::{
    Actor, Answer, ArtifactPlace, BuildingId, DecisionView, GameCommand, GameCommandError,
    GameEvent, GameState, MarketAnswer, MarketError, MarketScreen, MarketView, Position, TownArmy,
    TownCommand, TownCommandError, UniversityAnswer, Viewer, apply, observe,
};

/// The committed file's name.
const NAME: &str = "e09-trades-36.h3m";

/// Faction codes (`TOWNTYPE.TXT`, the writer's subclasses).
const CASTLE: u32 = 0;
const TOWER: u32 = 2;
const NECROPOLIS: u32 = 4;
const DUNGEON: u32 = 5;
const STRONGHOLD: u32 = 6;
const CONFLUX: u32 = 8;

/// Creature codes (`CRTRAITS.TXT`'s order, the map's).
const PIKEMAN: u16 = 0;
const GREEN_DRAGON: u16 = 26;
const SKELETON: u16 = 56;
const ZOMBIE: u16 = 59;
const BONE_DRAGON: u16 = 68;
const GOBLIN: u16 = 84;
const WOLF_RIDER: u16 = 86;
const AZURE_DRAGON: u16 = 132;

/// Building bits (`docs/formats/h3m.md`, "Town buildings").
const TOWN_HALL: u8 = 0;
const FORT: u8 = 3;
const BLACKSMITH: u8 = 7;
const MARKETPLACE: u8 = 8;
const ARTIFACT_MERCHANTS: u8 = 10;
const MAGE_GUILD_1: u8 = 11;
const SHIPYARD: u8 = 16;
/// The Conflux's Magic University, the Necropolis' Skeleton Transformer, the Stronghold's
/// Freelancer's Guild and Ballista Yard (their factions' special buildings).
const UNIVERSITY: u8 = 18;
const FREELANCERS_GUILD: u8 = 19;
const TRANSFORMER: u8 = 20;
const BALLISTA_YARD: u8 = 20;
/// The Necropolis' Cursed Temple (its level 1 dwelling; the Transformer requires it).
const CURSED_TEMPLE: u8 = 22;

/// Artifact codes (`ARTRAITS.TXT`'s order, the map's): the collector's body, by worn position
/// (`ArtSlots.txt`'s order, 0 to 12, then 13 the Ballista, 17 the spell book, 18 the fifth misc
/// position), and the backpack's four treasures.
const SPELL_BOOK: u16 = 0;
const BALLISTA: u16 = 4;
const CREST_OF_VALOR: u16 = 50;
const WORN: [u16; 13] = [19, 78, 76, 7, 13, 25, 37, 45, 41, 46, 47, 48, 49];
const CARRIED: [u16; 4] = [51, 52, 53, 63];
/// The map's worn positions of the Ballista, the spell book and the fifth misc artifact.
const BALLISTA_SLOT: usize = 13;
const BOOK_SLOT: usize = 17;
const MISC_5_SLOT: usize = 18;
/// Their positions in the engine (`h3_heroes::positions`: the core's slots in order, each by its
/// count, SoD's five misc positions together, 9 to 13, then the four machines and the book).
const MISC_5: usize = 13;
const BALLISTA_POSITION: usize = 14;
const BOOK_POSITION: usize = 18;
/// The most artifacts a backpack carries (the base pack's `backpack`, HER-ART-002).
const BACKPACK: usize = 64;

/// The towns' positions by `TownId` (each entered two columns left of it): red's Tower
/// "Emporium", Stronghold "Warcamp", Necropolis "Ossuary" and Conflux "Lyceum"; blue's Dungeon
/// "Bazaar" and Castle "Mart".
const TOWNS: [(u8, u8); 6] = [(8, 6), (8, 16), (8, 26), (20, 6), (28, 16), (28, 26)];
const EMPORIUM: u16 = 0;
const WARCAMP: u16 = 1;
const OSSUARY: u16 = 2;
const LYCEUM: u16 = 3;
const BAZAAR: u16 = 4;
const MART: u16 = 5;

/// The heroes placed, by hero id (the map's order): tile, owner, type (`HOTRAITS.TXT`'s order).
/// Red's Alchemist on the Emporium's entrance, red's Wizard below and left of it, red's Barbarian
/// on the Warcamp's entrance, red's Necromancer on the Ossuary's, red's Knight below it on the
/// coast, red's Planeswalker on the Lyceum's; blue's Warlock on the Bazaar's.
const HEROES: [((u8, u8), u8, u8); 7] = [
    ((6, 6), 0, 32),
    ((5, 7), 0, 40),
    ((6, 16), 0, 96),
    ((6, 26), 0, 72),
    ((6, 27), 0, 0),
    ((18, 6), 0, 128),
    ((26, 16), 1, 88),
];
const BUYER: u16 = 0;
const COLLECTOR: u16 = 1;
const WARRIOR: u16 = 2;
const NECROMANCER: u16 = 3;
const SAILOR: u16 = 4;
const SCHOLAR: u16 = 5;
const BLUE_BUYER: u16 = 6;

/// The water south of the Ossuary: its boat spot (TWN-SET-011: two rows below the entrance, one
/// column left) and the tiles around it.
const LAKE: ((u8, u8), (u8, u8)) = ((1, 28), (12, 34));
const SPOT: (u8, u8) = (5, 28);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);

/// A custom set of `built` built, none forbidden.
fn custom(built: &[u8]) -> w::TownBuildings {
    let mut set = [0; 6];
    for &bit in built {
        set[usize::from(bit / 8)] |= 1 << (bit % 8);
    }
    w::TownBuildings::Custom {
        built: set,
        forbidden: [0; 6],
    }
}

/// Artifacts with nothing worn and nothing carried.
fn bare() -> Option<w::HeroArtifacts> {
    Some(w::HeroArtifacts {
        worn: [None; w::ARTIFACT_SLOTS],
        backpack: Vec::new(),
    })
}

/// The collector's artifacts: [`WORN`] at positions 0 to 12, the Ballista, the spell book and the
/// Crest of Valor at the fifth misc position; [`CARRIED`] repeated to a full backpack.
fn collection() -> Option<w::HeroArtifacts> {
    let mut worn = [None; w::ARTIFACT_SLOTS];
    for (place, &artifact) in worn.iter_mut().zip(&WORN) {
        *place = Some(artifact);
    }
    worn[BALLISTA_SLOT] = Some(BALLISTA);
    worn[BOOK_SLOT] = Some(SPELL_BOOK);
    worn[MISC_5_SLOT] = Some(CREST_OF_VALOR);
    Some(w::HeroArtifacts {
        worn,
        backpack: CARRIED.iter().copied().cycle().take(BACKPACK).collect(),
    })
}

/// The map: SoD, 36 × 36 of grass with a lake south of the Ossuary, no underground; red in the
/// west, blue in the east.
///
/// - The towns ([`TOWNS`]), every garrison empty but the Ossuary's, each with the Town Hall and
///   the Fort: red's Tower "Emporium" on (8, 6) with the Marketplace and the Artifact Merchants;
///   red's Stronghold "Warcamp" on (8, 16) with the Blacksmith (the Ammo Cart), the Marketplace,
///   the Freelancer's Guild and the Ballista Yard; red's Necropolis "Ossuary" on (8, 26) with a
///   Shipyard, the Cursed Temple and the Skeleton Transformer, twelve Zombies in its garrison, its
///   boat spot (5, 28) on the lake; red's Conflux "Lyceum" on (20, 6) with the Marketplace, Mage
///   Guild 1 and the Magic University; blue's Dungeon "Bazaar" on (28, 16) with the Marketplace
///   and the merchants; blue's Castle "Mart" on (28, 26) with a Marketplace. Red trades at three
///   Marketplaces, blue at two (TWN-MKT-001).
/// - The heroes ([`HEROES`]): red's Alchemist on the Emporium's entrance with nothing worn;
///   red's Wizard (the collector) below and left of it with [`collection`]; red's Barbarian on
///   the Warcamp's entrance with forty Goblins and ten Wolf Riders, nothing worn; red's
///   Necromancer on the Ossuary's entrance with two Green Dragons, an Azure Dragon, twenty
///   Pikemen, three Bone Dragons and thirty Skeletons; red's Knight on the coast below it, its
///   type's army; red's Planeswalker on the Lyceum's entrance with basic Leadership alone; blue's
///   Warlock on the Bazaar's entrance with nothing worn.
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    players[0] = Some(w::Player {
        human: true,
        computer: true,
        towns: 1 << TOWER,
    });
    players[1] = Some(w::Player {
        human: true,
        computer: true,
        towns: 1 << DUNGEON,
    });
    let mut objects: Vec<w::MapObject> = (0..)
        .zip(HEROES)
        .map(|(id, (tile, owner, hero_type))| {
            let army: &[(u16, u16)] = match id {
                WARRIOR => &[(GOBLIN, 40), (WOLF_RIDER, 10)],
                NECROMANCER => &[
                    (GREEN_DRAGON, 2),
                    (AZURE_DRAGON, 1),
                    (PIKEMAN, 20),
                    (BONE_DRAGON, 3),
                    (SKELETON, 30),
                ],
                _ => &[],
            };
            let mut hero = with_army(tile, owner, hero_type, army);
            match id {
                BUYER | WARRIOR | BLUE_BUYER => hero.artifacts = bare(),
                COLLECTOR => hero.artifacts = collection(),
                SCHOLAR => hero.skills = Some(vec![(6, 1)]),
                _ => {}
            }
            w::MapObject::Hero(hero)
        })
        .collect();
    let empty = Some([None; w::ARMY_SLOTS]);
    let mut zombies = [None; w::ARMY_SLOTS];
    zombies[0] = Some((ZOMBIE, 12));
    let base = [TOWN_HALL, FORT];
    let towns: [(&str, u32, u8, Vec<u8>, _); 6] = [
        (
            "Emporium",
            TOWER,
            0,
            vec![MARKETPLACE, ARTIFACT_MERCHANTS],
            empty,
        ),
        (
            "Warcamp",
            STRONGHOLD,
            0,
            vec![BLACKSMITH, MARKETPLACE, FREELANCERS_GUILD, BALLISTA_YARD],
            empty,
        ),
        (
            "Ossuary",
            NECROPOLIS,
            0,
            vec![SHIPYARD, TRANSFORMER, CURSED_TEMPLE],
            Some(zombies),
        ),
        (
            "Lyceum",
            CONFLUX,
            0,
            vec![MARKETPLACE, MAGE_GUILD_1, UNIVERSITY],
            empty,
        ),
        (
            "Bazaar",
            DUNGEON,
            1,
            vec![MARKETPLACE, ARTIFACT_MERCHANTS],
            empty,
        ),
        ("Mart", CASTLE, 1, vec![MARKETPLACE], empty),
    ];
    for ((name, faction, owner, built, garrison), tile) in towns.into_iter().zip(TOWNS) {
        objects.push(w::MapObject::AnyTown(w::AnyTown {
            name: Some(name.into()),
            garrison,
            buildings: custom(&[&base[..], &built].concat()),
            ..town(tile, Some(faction), Some(owner))
        }));
    }
    w::Map {
        name: "Town trades".into(),
        description: "E09 T60c: the town's trades: the Marketplace's screens, the Artifact \
                      Merchants' stock, the Freelancer's Guild, the Blacksmith and the Ballista \
                      Yard, the Shipyard, the Magic University, the Skeleton Transformer"
            .into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: vec![w::Patch {
            terrain: w::Terrain::Water,
            from: LAKE.0,
            to: LAKE.1,
        }],
        roads: Vec::new(),
        players,
        objects,
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    }
}

/// The committed map, read.
fn committed() -> RawMap {
    let bytes = w::write(&map()).unwrap();
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/maps")
        .join(NAME);
    if std::env::var_os("H3_WRITE_FIXTURES").is_some() {
        std::fs::write(&path, w::gzip(&bytes)).unwrap();
    }
    let file = std::fs::read(&path).unwrap();
    let written = read(&w::gzip(&bytes), &Limits::default()).unwrap();
    let committed = read(&file, &Limits::default()).unwrap();
    assert!(
        committed == written,
        "{NAME} is not the map written here: H3_WRITE_FIXTURES=1 rewrites it"
    );
    committed
}

/// A game of the committed map at `seed`.
fn game(seed: u64) -> GameState {
    let setup = import(&committed(), &FAITHFUL).unwrap();
    GameState::new(&FAITHFUL, &setup, seed).unwrap()
}

/// `player`'s `command`, applied; its events.
fn step(state: &mut GameState, player: PlayerId, command: GameCommand) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let result = apply(
        state,
        &FAITHFUL,
        Actor::Player(player),
        command.clone(),
        &mut events,
    );
    assert!(result.is_ok(), "{command:?}: {result:?}");
    events
}

/// `player`'s `command`, refused with `error`: the state and its hash untouched.
fn refused(state: &GameState, player: PlayerId, command: GameCommand, error: GameCommandError) {
    let mut copy = state.clone();
    let mut events = Vec::new();
    let result = apply(
        &mut copy,
        &FAITHFUL,
        Actor::Player(player),
        command,
        &mut events,
    );
    assert_eq!(result, Err(error));
    assert!(events.is_empty());
    assert_eq!(copy.state_hash(), state.state_hash());
}

/// A move of `hero` onto `tile`, a neighbouring tile.
fn to(hero: u16, tile: (u8, u8)) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: vec![at(tile)],
    })
}

/// A town command.
fn town_command(command: TownCommand) -> GameCommand {
    GameCommand::Town(command)
}

/// The opening of `town`'s market window (TWN-MKT-002).
fn market(town: u16) -> GameCommand {
    town_command(TownCommand::Market {
        town: TownId::new(town),
    })
}

/// A market answer.
const fn answer(answer: MarketAnswer) -> GameCommand {
    GameCommand::Answer(Answer::Market(answer))
}

/// The window's leaving.
const LEAVE: GameCommand = answer(MarketAnswer::Leave);

/// Red's and then blue's turn ended, `days` times.
fn days(state: &mut GameState, days: usize) {
    for _ in 0..days {
        step(state, RED, GameCommand::EndTurn);
        step(state, BLUE, GameCommand::EndTurn);
    }
}

/// The resource of key `key`.
fn resource(key: &str) -> ResourceId {
    let index = FAITHFUL
        .core()
        .resources()
        .iter()
        .position(|r| r.key.as_str() == key)
        .unwrap();
    ResourceId::from_raw(u16::try_from(index).unwrap())
}

/// The skill of key `key`.
fn skill(key: &str) -> SkillId {
    FAITHFUL.core().skill_by_key(key).unwrap()
}

/// The creature of key `key`.
fn creature(key: &str) -> CreatureTypeId {
    FAITHFUL.core().creature_by_key(key).unwrap()
}

/// The artifact of the map's code `code`.
fn artifact(code: u16) -> ArtifactTypeId {
    let key = codes::ARTIFACTS[usize::from(code)];
    FAITHFUL.core().artifact_by_key(key).unwrap()
}

/// The building of key `key` in `town`'s faction.
fn building(state: &GameState, town: u16, key: &str) -> BuildingId {
    let record = state.towns().get(TownId::new(town)).unwrap();
    let faction = FAITHFUL.towns().town(record.faction()).unwrap();
    faction.building_by_key(key).unwrap()
}

/// What `player` holds of `resource`.
fn held(state: &GameState, player: PlayerId, resource: ResourceId) -> u32 {
    state.treasury(player).unwrap()[resource.index()]
}

/// The market window `player` sees.
fn window(state: &GameState, player: PlayerId) -> MarketView {
    match observe(state, &FAITHFUL, Viewer::Player(player)).decision {
        Some(DecisionView::Market(view)) => view,
        other => panic!("{other:?}"),
    }
}

/// The market's rates (ADV-MKT-002).
fn rates() -> &'static h3_adventure::MarketParams {
    FAITHFUL.adventure().params().market().unwrap()
}

/// An artifact's cost in gold, the market's cost resource.
fn gold_cost(artifact: ArtifactTypeId) -> u32 {
    let gold = resource("base:gold");
    let record = FAITHFUL.core().artifact(artifact).unwrap();
    record
        .cost
        .iter()
        .find(|&&(r, _)| r == gold)
        .map_or(0, |&(_, amount)| amount)
}

/// `hero`'s army on the map.
fn army(state: &GameState, hero: u16) -> Vec<ArmyStack> {
    state
        .adventure()
        .hero(HeroId::new(hero))
        .unwrap()
        .army
        .clone()
}

/// The army in `town`'s garrison.
fn garrison(state: &GameState, town: u16) -> Vec<ArmyStack> {
    let adventure = state.adventure();
    let index = adventure.map().town_object(TownId::new(town)).unwrap();
    adventure.town_garrison(index).unwrap().to_vec()
}

/// What `hero` wears at `position`.
fn worn(state: &GameState, hero: u16, position: usize) -> Option<ArtifactTypeId> {
    let details = state.hero(HeroId::new(hero)).unwrap();
    details
        .worn
        .get(position)
        .copied()
        .flatten()
        .map(|a| a.artifact)
}

/// `hero`'s backpack.
fn backpack(state: &GameState, hero: u16) -> Vec<ArtifactTypeId> {
    let details = state.hero(HeroId::new(hero)).unwrap();
    details.backpack.iter().map(|a| a.artifact).collect()
}

/// Every artifact `hero` holds, worn (in position order) then carried, but the Catapult every
/// hero wears (GAM-HER-001, E24 M6 T3b3).
fn holds(state: &GameState, hero: u16) -> Vec<ArtifactTypeId> {
    let details = state.hero(HeroId::new(hero)).unwrap();
    let catapult = FAITHFUL.core().artifact_by_key("base:catapult");
    let worn = details.worn.iter().flatten();
    worn.chain(&details.backpack)
        .map(|a| a.artifact)
        .filter(|&a| Some(a) != catapult)
        .collect()
}

// covers: TWN-MKT-001, TWN-STK-001, TWN-SET-011
#[test]
fn the_town_trades_map_is_committed_as_written() {
    let committed = committed();
    let setup = import(&committed, &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    // The heroes placed, the visitors on their towns' entrances.
    for (hero, &(tile, owner, _)) in HEROES.iter().enumerate() {
        let on_map = state
            .adventure()
            .hero(HeroId::new(u16::try_from(hero).unwrap()))
            .unwrap();
        assert_eq!((on_map.pos, on_map.owner.raw()), (at(tile), owner));
    }
    for (hero, town) in [
        (BUYER, EMPORIUM),
        (WARRIOR, WARCAMP),
        (NECROMANCER, OSSUARY),
        (SCHOLAR, LYCEUM),
        (BLUE_BUYER, BAZAAR),
    ] {
        let id = TownId::new(town);
        assert_eq!(
            state.adventure().town_visitor(id),
            Some(HeroId::new(hero)),
            "{town}"
        );
    }
    assert_eq!(state.adventure().town_visitor(TownId::new(MART)), None);
    // The collector: every body position worn, the fifth misc position's Crest of Valor among
    // them, and a full backpack.
    for (position, &code) in WORN.iter().enumerate() {
        assert_eq!(worn(&state, COLLECTOR, position), Some(artifact(code)));
    }
    assert_eq!(
        worn(&state, COLLECTOR, MISC_5),
        Some(artifact(CREST_OF_VALOR))
    );
    assert_eq!(backpack(&state, COLLECTOR).len(), BACKPACK);
    // The Ossuary's spot on the lake (TWN-SET-011), its garrison's Zombies.
    let ossuary = TownId::new(OSSUARY);
    assert_eq!(
        state.adventure().map().town_boat_spot(ossuary),
        Some(at(SPOT))
    );
    assert_eq!(
        garrison(&state, OSSUARY),
        [ArmyStack {
            slot: 0,
            creature: creature("base:zombie"),
            count: 12
        }]
    );
    // The stock (TWN-STK-001): seven entries, each filled at the new game.
    let stock = state.adventure().merchants_stock();
    assert_eq!(stock.len(), 7);
    assert!(stock.iter().all(Option::is_some), "{stock:?}");
    // The counts (TWN-MKT-001): red's three Marketplaces, blue's two.
    let mut state = state;
    step(&mut state, RED, market(LYCEUM));
    assert_eq!(window(&state, RED).offers.count, 3);
    step(&mut state, RED, LEAVE);
    step(&mut state, RED, GameCommand::EndTurn);
    step(&mut state, BLUE, market(MART));
    assert_eq!(window(&state, BLUE).offers.count, 2);
}

/// The resources the tests trade.
fn wood() -> ResourceId {
    resource("base:wood")
}
fn ore() -> ResourceId {
    resource("base:ore")
}
fn gems() -> ResourceId {
    resource("base:gems")
}
fn gold() -> ResourceId {
    resource("base:gold")
}

/// The purchase of the stock's `entry` for gold.
fn buy(entry: u8) -> GameCommand {
    answer(MarketAnswer::Buy { entry, pay: gold() })
}

/// The sale of the window's hero's artifact at `place` for `take`.
fn sell_artifact(place: ArtifactPlace, take: ResourceId) -> GameCommand {
    answer(MarketAnswer::SellArtifact { place, take })
}

/// A market error.
const fn market_error(error: MarketError) -> GameCommandError {
    GameCommandError::Market(error)
}

/// A town error.
const fn town_error(error: TownCommandError) -> GameCommandError {
    GameCommandError::Town(error)
}

/// The stock's `entry`'s price in gold at `count` Marketplaces (TWN-MKT-004).
fn price(state: &GameState, entry: u8, count: u8) -> u32 {
    let artifact = state.adventure().merchants_stock()[usize::from(entry)].unwrap();
    rates()
        .artifact_price(count, gold_cost(artifact), gold())
        .unwrap()
}

// covers: TWN-MKT-001, TWN-MKT-002, TWN-MKT-003
#[test]
fn each_window_trades_at_its_traders_count() {
    // The golden replay `town-trades-market-s1`. Day 1, red: the Emporium's window with its
    // visitor at red's three Marketplaces (a wood for 50 gold, TWN-MKT-001): five wood traded,
    // 1 000 gold transferred to blue, no creature sale (the town has no Freelancer's Guild); left.
    // The Warcamp's window, whose Freelancer's Guild buys the Barbarian's stacks (a Goblin for 20
    // gold at three): ten Goblins sold; left. Blue: the Bazaar's window at blue's two Marketplaces
    // (D-70: an ore for 37 gold), two ore traded; left. Each turn ends.
    let mut state = game(1);
    let start = state.treasury(RED).unwrap().to_vec();
    let blue_start = state.treasury(BLUE).unwrap().to_vec();
    step(&mut state, RED, market(EMPORIUM));
    let seen = window(&state, RED);
    assert_eq!(seen.hero, Some(HeroId::new(BUYER)));
    assert_eq!(seen.offers.count, 3);
    assert_eq!(
        seen.offers.screens,
        [
            MarketScreen::Trade,
            MarketScreen::Transfer,
            MarketScreen::Buy,
            MarketScreen::SellArtifact
        ]
    );
    assert_eq!(seen.recipients, [BLUE]);
    assert!(seen.offers.sales.is_empty() && seen.offers.artifacts.is_empty());
    let lot = rates().resource_lot(3, wood(), gold()).unwrap();
    assert_eq!(lot, Lot { give: 1, take: 50 });
    let offered = seen
        .offers
        .trades
        .iter()
        .find(|t| (t.give, t.take) == (wood(), gold()))
        .unwrap();
    assert_eq!(offered.lot, lot);
    let trade = answer(MarketAnswer::Trade {
        give: wood(),
        take: gold(),
        lots: 5,
    });
    step(&mut state, RED, trade);
    let (w, g) = (wood().index(), gold().index());
    assert_eq!(held(&state, RED, wood()), start[w] - 5);
    assert_eq!(held(&state, RED, gold()), start[g] + 250);
    let transfer = answer(MarketAnswer::Transfer {
        resource: gold(),
        amount: 1000,
        to: BLUE,
    });
    let events = step(&mut state, RED, transfer);
    assert!(events.contains(&GameEvent::ResourceGained {
        player: BLUE,
        resource: gold(),
        amount: 1000,
    }));
    assert_eq!(held(&state, RED, gold()), start[g] + 250 - 1000);
    assert_eq!(held(&state, BLUE, gold()), blue_start[g] + 1000);
    let sell = answer(MarketAnswer::Sell {
        slot: 0,
        take: gold(),
        lots: 1,
    });
    refused(&state, RED, sell, market_error(MarketError::Screen));
    step(&mut state, RED, LEAVE);
    assert!(state.market(RED).is_none());
    // The Warcamp's window: the Freelancer's Guild buys the visitor's two stacks.
    step(&mut state, RED, market(WARCAMP));
    let seen = window(&state, RED);
    assert_eq!(
        (seen.hero, seen.offers.count),
        (Some(HeroId::new(WARRIOR)), 3)
    );
    assert!(seen.offers.screens.contains(&MarketScreen::Sell));
    assert!(!seen.offers.screens.contains(&MarketScreen::Buy));
    assert_eq!(seen.offers.sales.len(), 2);
    let goblin = rates().creature_lot(3, 40, gold()).unwrap();
    assert_eq!(goblin, Lot { give: 1, take: 20 });
    assert!(seen.offers.sales[0].lots.contains(&(gold(), goblin)));
    let sell = answer(MarketAnswer::Sell {
        slot: 0,
        take: gold(),
        lots: 10,
    });
    step(&mut state, RED, sell);
    assert_eq!(army(&state, WARRIOR)[0].count, 30);
    assert_eq!(held(&state, RED, gold()), start[g] + 250 - 1000 + 200);
    step(&mut state, RED, LEAVE);
    step(&mut state, RED, GameCommand::EndTurn);
    // Blue's window at its two Marketplaces.
    step(&mut state, BLUE, market(BAZAAR));
    let seen = window(&state, BLUE);
    assert_eq!(
        (seen.hero, seen.offers.count),
        (Some(HeroId::new(BLUE_BUYER)), 2)
    );
    assert_eq!(seen.recipients, [RED]);
    let lot = rates().resource_lot(2, ore(), gold()).unwrap();
    assert_eq!(lot, Lot { give: 1, take: 37 });
    let trade = answer(MarketAnswer::Trade {
        give: ore(),
        take: gold(),
        lots: 2,
    });
    step(&mut state, BLUE, trade);
    let o = ore().index();
    assert_eq!(held(&state, BLUE, ore()), blue_start[o] - 2);
    assert_eq!(held(&state, BLUE, gold()), blue_start[g] + 1000 + 74);
    step(&mut state, BLUE, LEAVE);
    step(&mut state, BLUE, GameCommand::EndTurn);
}

// covers: TWN-MKT-005, TWN-MKT-004
#[test]
fn the_collector_sells_its_fifth_misc_artifact_and_buys_in_the_room_freed() {
    // The golden replay `town-trades-sale-s1`. Day 1, red: the Alchemist steps off the Emporium's
    // entrance and the Wizard onto it; its window: a purchase refused for no room (every body
    // position worn and the backpack full; A-46 fixed); the Ballista and the spell book not for
    // sale; the Crest of Valor sold from the fifth misc position for 300 gold (T-22 fixed: it sells
    // like the other worn ones, TWN-MKT-005), the purchase still refused (the stock's first entry,
    // the Collar of Conjuring, takes the neck, worn); the backpack's first artifact sold for a gem;
    // then the first entry bought into the backpack's last place. Left; the turn ends.
    let mut state = game(1);
    step(&mut state, RED, to(BUYER, (7, 7)));
    step(&mut state, RED, to(COLLECTOR, (6, 6)));
    let emporium = TownId::new(EMPORIUM);
    assert_eq!(
        state.adventure().town_visitor(emporium),
        Some(HeroId::new(COLLECTOR))
    );
    step(&mut state, RED, market(EMPORIUM));
    let start = state.treasury(RED).unwrap().to_vec();
    refused(&state, RED, buy(0), market_error(MarketError::NoRoom));
    // What sells: the fourteen body positions and the backpack's 64, never a machine or the book.
    let seen = window(&state, RED);
    let places: Vec<ArtifactPlace> = seen.offers.artifacts.iter().map(|o| o.place).collect();
    let body = (0..=MISC_5).map(|p| ArtifactPlace::Worn(Position(p)));
    let carried = (0..BACKPACK).map(ArtifactPlace::Backpack);
    assert_eq!(places, body.chain(carried).collect::<Vec<_>>());
    for position in [BALLISTA_POSITION, BOOK_POSITION] {
        let place = ArtifactPlace::Worn(Position(position));
        refused(
            &state,
            RED,
            sell_artifact(place, gold()),
            market_error(MarketError::NotTradable),
        );
    }
    // The fifth misc position's Crest of Valor (cost 1 000) for 300 gold at three Marketplaces.
    let crest = ArtifactPlace::Worn(Position(MISC_5));
    let sale = rates().artifact_sale(3, 1000, gold());
    assert_eq!(sale, Some(300));
    let offer = seen.offers.artifacts.iter().find(|o| o.place == crest);
    assert_eq!(offer.map(|o| o.artifact), Some(artifact(CREST_OF_VALOR)));
    assert!(offer.unwrap().prices.contains(&(gold(), 300)));
    step(&mut state, RED, sell_artifact(crest, gold()));
    assert_eq!(worn(&state, COLLECTOR, MISC_5), None);
    let g = gold().index();
    assert_eq!(held(&state, RED, gold()), start[g] + 300);
    refused(&state, RED, buy(0), market_error(MarketError::NoRoom));
    // The backpack's first artifact for gems.
    let first = backpack(&state, COLLECTOR)[0];
    let gem_price = rates().artifact_sale(3, gold_cost(first), gems()).unwrap();
    assert_eq!(gem_price, 1);
    step(
        &mut state,
        RED,
        sell_artifact(ArtifactPlace::Backpack(0), gems()),
    );
    assert_eq!(held(&state, RED, gems()), start[gems().index()] + 1);
    assert_eq!(backpack(&state, COLLECTOR).len(), BACKPACK - 1);
    // The first entry bought into the backpack's last place.
    let collar = state.adventure().merchants_stock()[0].unwrap();
    assert_eq!(collar, artifact(76));
    let cost = price(&state, 0, 3);
    step(&mut state, RED, buy(0));
    assert_eq!(held(&state, RED, gold()), start[g] + 300 - cost);
    let carried = backpack(&state, COLLECTOR);
    assert_eq!((carried.len(), carried.last()), (BACKPACK, Some(&collar)));
    assert_eq!(state.adventure().merchants_stock()[0], None);
    step(&mut state, RED, LEAVE);
    step(&mut state, RED, GameCommand::EndTurn);
}

// covers: TWN-MKT-004, TWN-STK-001
#[test]
fn a_purchase_empties_its_entry_for_the_other_player() {
    // The golden replay `town-trades-stock-s1`. Day 1, red's Alchemist buys the Emporium's entry 0
    // (the Collar of Conjuring, 1 667 gold at three Marketplaces); blue's window at the Bazaar
    // shows that entry empty and refuses it (`Entry`); blue's Warlock buys entry 1 (the Pendant of
    // Holiness, 4 000 gold at two). Day 2: red's window shows both empty.
    let mut state = game(1);
    let red_gold = held(&state, RED, gold());
    let blue_gold = held(&state, BLUE, gold());
    let stock = state.adventure().merchants_stock().to_vec();
    step(&mut state, RED, market(EMPORIUM));
    let cost = price(&state, 0, 3);
    assert_eq!(cost, 1667);
    step(&mut state, RED, buy(0));
    assert_eq!(held(&state, RED, gold()), red_gold - cost);
    assert_eq!(holds(&state, BUYER), [stock[0].unwrap()]);
    step(&mut state, RED, LEAVE);
    step(&mut state, RED, GameCommand::EndTurn);
    step(&mut state, BLUE, market(BAZAAR));
    let seen = window(&state, BLUE);
    assert_eq!(seen.offers.stock[0].artifact, None);
    assert!(seen.offers.stock[0].prices.is_empty());
    assert_eq!(seen.offers.stock[1].artifact, stock[1]);
    refused(&state, BLUE, buy(0), market_error(MarketError::Entry(0)));
    let cost = price(&state, 1, 2);
    assert_eq!(cost, 4000);
    assert!(seen.offers.stock[1].prices.contains(&(gold(), cost)));
    step(&mut state, BLUE, buy(1));
    assert_eq!(held(&state, BLUE, gold()), blue_gold - cost);
    assert_eq!(holds(&state, BLUE_BUYER), [stock[1].unwrap()]);
    step(&mut state, BLUE, LEAVE);
    step(&mut state, BLUE, GameCommand::EndTurn);
    step(&mut state, RED, market(EMPORIUM));
    let seen = window(&state, RED);
    let entries: Vec<Option<ArtifactTypeId>> =
        seen.offers.stock.iter().map(|e| e.artifact).collect();
    let mut expected = stock;
    expected[0] = None;
    expected[1] = None;
    assert_eq!(entries, expected);
    step(&mut state, RED, LEAVE);
}

// covers: TWN-STK-002, TWN-STK-001
#[test]
fn the_stock_is_drawn_again_on_day_29() {
    // The golden replay `town-trades-month-s1`. Day 1, red's Alchemist buys the Emporium's entry
    // 0; the entry stays empty through day 28, the others kept. Day 29's start (month 2) draws
    // the seven anew (TWN-STK-002: each of its entry's class, none empty while the pool lasts);
    // red buys entry 0 again.
    let mut state = game(1);
    let core = FAITHFUL.core();
    let first = state.adventure().merchants_stock().to_vec();
    step(&mut state, RED, market(EMPORIUM));
    step(&mut state, RED, buy(0));
    step(&mut state, RED, LEAVE);
    let mut bought = first.clone();
    bought[0] = None;
    days(&mut state, 27);
    assert_eq!(state.day(), 28);
    assert_eq!(state.adventure().merchants_stock(), bought);
    days(&mut state, 1);
    assert_eq!(state.day(), 29);
    let drawn = state.adventure().merchants_stock().to_vec();
    assert_ne!(drawn, first);
    let class = |a: ArtifactTypeId| core.artifact(a).unwrap().class;
    for (old, new) in first.iter().zip(&drawn) {
        assert_eq!(new.map(class), old.map(class));
    }
    let gold_before = held(&state, RED, gold());
    step(&mut state, RED, market(EMPORIUM));
    let cost = price(&state, 0, 3);
    step(&mut state, RED, buy(0));
    assert_eq!(held(&state, RED, gold()), gold_before - cost);
    let mut bought = holds(&state, BUYER);
    bought.sort();
    let mut expected = [first[0].unwrap(), drawn[0].unwrap()];
    expected.sort();
    assert_eq!(bought, expected);
    step(&mut state, RED, LEAVE);
    step(&mut state, RED, GameCommand::EndTurn);
}

// covers: TWN-SMT-001
#[test]
fn a_stronghold_sells_both_war_machines() {
    // The golden replay `town-trades-smith-s1`. Day 1, red: the Warcamp's Blacksmith sells its
    // Barbarian the Ammo Cart for 1 000 gold and its Ballista Yard the Ballista for 2 500 (each
    // its creature's cost), worn at their own positions; a second Ballista refused
    // (`HasWarMachine`). The turn ends.
    let mut state = game(1);
    let smith = building(&state, WARCAMP, "blacksmith");
    let yard = building(&state, WARCAMP, "ballista_yard");
    assert_eq!((smith.index(), yard.index()), (13, 18));
    let machine = |building| {
        town_command(TownCommand::BuyWarMachine {
            town: TownId::new(WARCAMP),
            building,
        })
    };
    let start = held(&state, RED, gold());
    let events = step(&mut state, RED, machine(smith));
    assert!(events.contains(&GameEvent::ResourcePaid {
        player: RED,
        resource: gold(),
        amount: 1000,
    }));
    step(&mut state, RED, machine(yard));
    assert_eq!(held(&state, RED, gold()), start - 3500);
    let core = FAITHFUL.core();
    let key =
        |a: Option<ArtifactTypeId>| a.map(|a| core.artifact(a).unwrap().key.as_str().to_owned());
    assert_eq!(
        key(worn(&state, WARRIOR, BALLISTA_POSITION)).as_deref(),
        Some("base:ballista")
    );
    assert_eq!(
        key(worn(&state, WARRIOR, BALLISTA_POSITION + 1)).as_deref(),
        Some("base:ammo_cart")
    );
    for building in [smith, yard] {
        refused(
            &state,
            RED,
            machine(building),
            town_error(TownCommandError::HasWarMachine),
        );
    }
    step(&mut state, RED, GameCommand::EndTurn);
}

// covers: TWN-SHY-001, TWN-SET-011
#[test]
fn a_boat_is_refused_while_its_spot_is_taken() {
    // The golden replay `town-trades-boat-s1`. Day 1, red: the Ossuary's Shipyard launches a boat
    // on its spot (5, 28) for 1 000 gold and 10 wood; a second refused while it lies there
    // (`BoatSpotTaken`; T-21 fixed); the Knight boards it from the coast (his points spent) and a
    // boat is refused while he stands there in it. Day 2: he sails off one tile and a second boat
    // is launched on the spot.
    let mut state = game(1);
    let boat = town_command(TownCommand::BuildBoat {
        town: TownId::new(OSSUARY),
    });
    let ossuary = TownId::new(OSSUARY);
    let free = |state: &GameState| state.adventure().free_town_boat_spot(ossuary);
    assert_eq!(free(&state), Some(at(SPOT)));
    let start = state.treasury(RED).unwrap().to_vec();
    step(&mut state, RED, boat.clone());
    assert_eq!(free(&state), None);
    let boats: Vec<Pos> = state.adventure().boats().map(|(_, b)| b.tile).collect();
    assert_eq!(boats, [at(SPOT)]);
    let (w, g) = (wood().index(), gold().index());
    let now = state.treasury(RED).unwrap();
    assert_eq!((now[w], now[g]), (start[w] - 10, start[g] - 1000));
    let taken = town_error(TownCommandError::BoatSpotTaken);
    refused(&state, RED, boat.clone(), taken);
    step(&mut state, RED, to(SAILOR, SPOT));
    let sailor = state.adventure().hero(HeroId::new(SAILOR)).unwrap();
    assert_eq!(sailor.pos, at(SPOT));
    refused(&state, RED, boat.clone(), taken);
    assert_eq!(free(&state), None);
    days(&mut state, 1);
    step(&mut state, RED, to(SAILOR, (4, 29)));
    assert_eq!(free(&state), Some(at(SPOT)));
    step(&mut state, RED, boat.clone());
    assert_eq!(free(&state), None);
    assert_eq!(state.adventure().boats().count(), 2);
    refused(&state, RED, boat, taken);
    step(&mut state, RED, GameCommand::EndTurn);
}

// covers: TWN-UNI-001, GAM-DEC-006
#[test]
fn the_university_teaches_two_schools_in_one_visit() {
    // The golden replay `town-trades-university-s1`. Day 1, red: the Lyceum's Magic University
    // opened for its Planeswalker (basic Leadership alone): the four schools for 2 000 gold each;
    // Fire Magic and Air Magic bought in one visit, each learned at Basic; left. Opened for a hero
    // neither its visitor nor its garrison hero: refused (`NotTownHero`). The turn ends.
    let mut state = game(1);
    let university = |hero| {
        town_command(TownCommand::University {
            town: TownId::new(LYCEUM),
            hero: HeroId::new(hero),
        })
    };
    refused(
        &state,
        RED,
        university(BUYER),
        town_error(TownCommandError::NotTownHero),
    );
    let start = held(&state, RED, gold());
    step(&mut state, RED, university(SCHOLAR));
    let visit = state.university(RED).unwrap();
    let schools = ["fire_magic", "air_magic", "water_magic", "earth_magic"]
        .map(|k| skill(&format!("base:{k}")));
    assert_eq!(visit.skills, schools);
    assert_eq!(visit.price, [(gold(), 2000)]);
    for slot in [0, 1] {
        let learn = GameCommand::Answer(Answer::University(UniversityAnswer::Buy(slot)));
        step(&mut state, RED, learn);
    }
    let leave = GameCommand::Answer(Answer::University(UniversityAnswer::Leave));
    step(&mut state, RED, leave);
    assert!(state.university(RED).is_none());
    assert_eq!(held(&state, RED, gold()), start - 4000);
    let skills = state.hero(HeroId::new(SCHOLAR)).unwrap().skills.clone();
    assert_eq!(
        skills,
        [
            (skill("base:leadership"), 1),
            (schools[0], 1),
            (schools[1], 1)
        ]
    );
    step(&mut state, RED, GameCommand::EndTurn);
}

// covers: TWN-TRF-001
#[test]
fn the_transformer_turns_every_stack_but_the_skeletons() {
    // The golden replay `town-trades-transformer-s1`. Day 1, red: the Ossuary's Skeleton
    // Transformer turns its Necromancer's two Green Dragons and the Azure Dragon (AB's) into Bone
    // Dragons, the twenty Pikemen and the three Bone Dragons (undead, not of the dragons' list)
    // into Skeletons, each count kept in its slot and nothing merged (two Skeleton stacks beside
    // the first); the garrison's twelve Zombies into Skeletons; every Skeleton stack refused
    // (`NothingToTransform`). Free; the turn ends.
    let mut state = game(1);
    let transform = |army, slot| {
        town_command(TownCommand::Transform {
            town: TownId::new(OSSUARY),
            army,
            slot,
        })
    };
    let treasury = state.treasury(RED).unwrap().to_vec();
    for slot in [0, 1, 2, 3] {
        step(&mut state, RED, transform(TownArmy::Visitor, slot));
    }
    step(&mut state, RED, transform(TownArmy::Garrison, 0));
    let (bone, skeleton) = (creature("base:bone_dragon"), creature("base:skeleton"));
    let stack = |slot, creature, count| ArmyStack {
        slot,
        creature,
        count,
    };
    assert_eq!(
        army(&state, NECROMANCER),
        [
            stack(0, bone, 2),
            stack(1, bone, 1),
            stack(2, skeleton, 20),
            stack(3, skeleton, 3),
            stack(4, skeleton, 30)
        ]
    );
    assert_eq!(garrison(&state, OSSUARY), [stack(0, skeleton, 12)]);
    for slot in [2, 3, 4] {
        refused(
            &state,
            RED,
            transform(TownArmy::Visitor, slot),
            town_error(TownCommandError::NothingToTransform),
        );
    }
    refused(
        &state,
        RED,
        transform(TownArmy::Garrison, 0),
        town_error(TownCommandError::NothingToTransform),
    );
    assert_eq!(state.treasury(RED).unwrap(), treasury);
    step(&mut state, RED, GameCommand::EndTurn);
}
