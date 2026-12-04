//! The hero buildings map committed under `fixtures/maps/` (E09 T71c, decisions 268, 269; the town
//! epic's design note §136; increment 7's own map): red's Tower "Athenaeum" with the Wall of
//! Knowledge, Stronghold "Valhalla" with the Hall of Valhalla, Inferno "Pyre" with Mage Guild 1
//! (the Order of Fire to build), Dungeon "Scholarium" with a Tavern and the Battle Scholar Academy,
//! Castle "Paddock" with the Stables, Rampart "Vault" with the Treasury, the Mystic Pond and the
//! upgraded Centaur Stables, Necropolis "Gloom" with a Fort (the Cover of Darkness to build) and
//! Castle "Harbour" with a Shipyard on the lake (the Lighthouse to build); the neutral Rampart
//! "Spring" with a Mystic Pond; blue's Fortress "Warren" with the Cage of Warlords. A hero by each
//! of red's visit buildings, red's and blue's sailors beside a boat each, blue's scout by Gloom.
//! Written by [`crate::writer`] as the trades map (`town_trades_map.rs`); the golden replays
//! `town-heroes-*` play it (`crates/h3-cli/tests/adventure_replays.rs`), each with a test here
//! that plays its commands and checks what it shows. The tests check that the committed file reads
//! to the map written here and imports with its towns, heroes and boats. It rewrites the file when
//! `H3_WRITE_FIXTURES` is set (a change invalidates the replays that name the map by content hash,
//! ADV-Q2).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::sea_map::boat;
use super::towns_map::{at, town, with_army};
use crate::writer as w;
use crate::{Limits, RawMap, import, read};
use h3_adventure::{AdventureCommand, AdventureEventKind, Pos};
use h3_content::{CreatureTypeId, ResourceId};
use h3_contracts::{ArmyStack, HeroId, PlayerId, TownId};
use h3_game::{
    Actor, Answer, BuildingId, DecisionView, GameCommand, GameCommandError, GameEvent, GameState,
    SkillOffer, TownArmy, TownCommand, TownCommandError, Viewer, apply, observe,
};

/// The committed file's name.
const NAME: &str = "e09-heroes-36.h3m";

/// Faction codes (`TOWNTYPE.TXT`, the writer's subclasses).
const CASTLE: u32 = 0;
const RAMPART: u32 = 1;
const TOWER: u32 = 2;
const INFERNO: u32 = 3;
const NECROPOLIS: u32 = 4;
const DUNGEON: u32 = 5;
const STRONGHOLD: u32 = 6;
const FORTRESS: u32 = 7;

/// Creature codes (`CRTRAITS.TXT`'s order, the map's).
const PIKEMAN: u16 = 0;
const CENTAUR: u16 = 14;
const DWARF: u16 = 16;

/// Building slots (`docs/formats/h3m.md`, "Town buildings"; the faction's special buildings at the
/// base pack's `slot`s, the original's, which a map's custom set names): the requirements each
/// needs are built with it (`h3_towns`' custom sets).
const TOWN_HALL: u8 = 0;
const FORT: u8 = 3;
const TAVERN: u8 = 6;
const MAGE_GUILD_1: u8 = 11;
const SHIPYARD: u8 = 16;
/// The Tower's Wall of Knowledge, the Stronghold's Hall of Valhalla, the Dungeon's Battle Scholar
/// Academy, the Castle's Stables, the Rampart's Mystic Pond and Treasury, the Fortress's Cage of
/// Warlords (its Glyphs of Fear required).
const WALL_OF_KNOWLEDGE: u8 = 19;
const HALL_OF_VALHALLA: u8 = 21;
const ACADEMY: u8 = 20;
const STABLES: u8 = 20;
const MYSTIC_POND: u8 = 18;
const TREASURY: u8 = 20;
const CAGE_OF_WARLORDS: u8 = 18;
const GLYPHS_OF_FEAR: u8 = 19;
/// The Rampart's upgraded Centaur Stables (level 1) and its Dwarf Cottage (level 2, not upgraded).
const UPG_CENTAUR_STABLES: u8 = 23;
const DWARF_COTTAGE: u8 = 25;

/// The towns' positions by `TownId` (each entered two columns left of it): red's Tower
/// "Athenaeum", Stronghold "Valhalla", Inferno "Pyre", Dungeon "Scholarium", Castle "Paddock",
/// Rampart "Vault", the neutral Rampart "Spring", blue's Fortress "Warren", red's Necropolis
/// "Gloom" and Castle "Harbour".
const TOWNS: [(u8, u8); 10] = [
    (8, 5),
    (16, 5),
    (24, 5),
    (32, 5),
    (8, 12),
    (16, 12),
    (24, 12),
    (32, 12),
    (8, 19),
    (8, 26),
];
const ATHENAEUM: u16 = 0;
const VALHALLA: u16 = 1;
const PYRE: u16 = 2;
const SCHOLARIUM: u16 = 3;
const PADDOCK: u16 = 4;
const VAULT: u16 = 5;
const SPRING: u16 = 6;
const WARREN: u16 = 7;
const GLOOM: u16 = 8;
const HARBOUR: u16 = 9;

/// The heroes placed, by hero id (the map's order): tile, owner, type (`HOTRAITS.TXT`'s order).
/// Red's Alchemist below and left of the Athenaeum's entrance, red's Barbarian on Valhalla's, red's
/// Demoniac on the Pyre's, red's Knight below and left of the Paddock's, red's Ranger on the
/// Vault's, red's second Knight on the coast below the Harbour; blue's Beastmaster on the Warren's,
/// blue's Witch south-east of Gloom, blue's second Beastmaster on the coast in the east.
const HEROES: [((u8, u8), u8, u8); 9] = [
    ((5, 6), 0, 32),
    ((14, 5), 0, 96),
    ((22, 5), 0, 48),
    ((5, 13), 0, 1),
    ((14, 12), 0, 16),
    ((6, 27), 0, 2),
    ((30, 12), 1, 112),
    ((14, 22), 1, 120),
    ((28, 27), 1, 114),
];
const SCHOLAR: u16 = 0;
const BERSERKER: u16 = 1;
const PYROMANCER: u16 = 2;
const RIDER: u16 = 3;
const HERDER: u16 = 4;
const SAILOR: u16 = 5;
const WARDEN: u16 = 6;
const SCOUT: u16 = 7;
const CORSAIR: u16 = 8;

/// The lake along the map's south: the Harbour's boat spot (TWN-SET-011: two rows below its
/// entrance, one column left) on it, red's and blue's boats below and right of their sailors.
const LAKE: ((u8, u8), (u8, u8)) = ((1, 28), (34, 34));
const SPOT: (u8, u8) = (5, 28);
const BOATS: [(u8, u8); 2] = [(7, 28), (29, 28)];

/// The scout's walk on day 1, ten tiles east along its row in two moves (a path crosses only
/// explored tiles: the second starts where the first's end has shown).
const WALK: [[(u8, u8); 5]; 2] = [
    [(15, 22), (16, 22), (17, 22), (18, 22), (19, 22)],
    [(20, 22), (21, 22), (22, 22), (23, 22), (24, 22)],
];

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

/// Seven slots of `stacks`, in order.
fn slots(stacks: &[(u16, u16)]) -> Option<[Option<(u16, u16)>; w::ARMY_SLOTS]> {
    let mut army = [None; w::ARMY_SLOTS];
    for (slot, &stack) in army.iter_mut().zip(stacks) {
        *slot = Some(stack);
    }
    Some(army)
}

/// The map: SoD, 36 × 36 of grass with a lake along the south, no underground; red in the west,
/// blue in the east.
///
/// - The towns ([`TOWNS`]), each with the Town Hall and the Fort, every garrison empty but the
///   Vault's and the Spring's: red's Tower "Athenaeum" on (8, 5) with Mage Guild 1 and the Wall of
///   Knowledge (TWN-ONC-001's visit); red's Stronghold "Valhalla" on (16, 5) with the Hall of
///   Valhalla (its opening); red's Inferno "Pyre" on (24, 5) with Mage Guild 1 (the Order of
///   Fire's build); red's Dungeon "Scholarium" on (32, 5) with a Tavern and the Battle Scholar
///   Academy (a hire); red's Castle "Paddock" on (8, 12) with the Stables (TWN-STB-001); red's
///   Rampart "Vault" on (16, 12) with the Mystic Pond, the Treasury, the upgraded Centaur Stables
///   and the Dwarf Cottage, ten Centaurs and five Dwarves in its garrison (TWN-TRS-001,
///   TWN-PND-001, TWN-UPG-001); the neutral Rampart "Spring" on (24, 12) with the Mystic Pond and
///   ten Centaurs; blue's Fortress "Warren" on (32, 12) with the Cage of Warlords; red's Necropolis
///   "Gloom" on (8, 19) (the Cover of Darkness to build, TWN-COV-001); red's Castle "Harbour" on
///   (8, 26) with a Shipyard, its spot (5, 28) on the lake (the Lighthouse to build,
///   TWN-LHT-001).
/// - The heroes ([`HEROES`]), each with its type's army but the Ranger: red's Alchemist (the
///   scholar) below and left of the Athenaeum's entrance; red's Barbarian on Valhalla's entrance;
///   red's Demoniac on the Pyre's; red's Knight (the rider) below and left of the Paddock's; red's
///   Ranger on the Vault's with six Centaurs and four Pikemen; red's second Knight (the sailor) on
///   the coast below the Harbour's; blue's Beastmaster on the Warren's; blue's Witch (the scout) on
///   (14, 22), south-east of Gloom; blue's second Beastmaster (the corsair) on the coast at
///   (28, 27).
/// - An empty boat below and right of each sailor ([`BOATS`]).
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
        towns: 1 << FORTRESS,
    });
    let mut objects: Vec<w::MapObject> = (0..)
        .zip(HEROES)
        .map(|(id, (tile, owner, hero_type))| {
            let army: &[(u16, u16)] = match id {
                HERDER => &[(CENTAUR, 6), (PIKEMAN, 4)],
                _ => &[],
            };
            w::MapObject::Hero(with_army(tile, owner, hero_type, army))
        })
        .collect();
    let empty = Some([None; w::ARMY_SLOTS]);
    let base = [TOWN_HALL, FORT];
    let towns: [(&str, u32, Option<u8>, Vec<u8>, _); 10] = [
        (
            "Athenaeum",
            TOWER,
            Some(0),
            vec![MAGE_GUILD_1, WALL_OF_KNOWLEDGE],
            empty,
        ),
        (
            "Valhalla",
            STRONGHOLD,
            Some(0),
            vec![HALL_OF_VALHALLA],
            empty,
        ),
        ("Pyre", INFERNO, Some(0), vec![MAGE_GUILD_1], empty),
        ("Scholarium", DUNGEON, Some(0), vec![TAVERN, ACADEMY], empty),
        ("Paddock", CASTLE, Some(0), vec![STABLES], empty),
        (
            "Vault",
            RAMPART,
            Some(0),
            vec![MYSTIC_POND, TREASURY, UPG_CENTAUR_STABLES, DWARF_COTTAGE],
            slots(&[(CENTAUR, 10), (DWARF, 5)]),
        ),
        (
            "Spring",
            RAMPART,
            None,
            vec![MYSTIC_POND],
            slots(&[(CENTAUR, 10)]),
        ),
        (
            "Warren",
            FORTRESS,
            Some(1),
            vec![GLYPHS_OF_FEAR, CAGE_OF_WARLORDS],
            empty,
        ),
        ("Gloom", NECROPOLIS, Some(0), Vec::new(), empty),
        ("Harbour", CASTLE, Some(0), vec![SHIPYARD], empty),
    ];
    for ((name, faction, owner, built, garrison), tile) in towns.into_iter().zip(TOWNS) {
        objects.push(w::MapObject::AnyTown(w::AnyTown {
            name: Some(name.into()),
            garrison,
            buildings: custom(&[&base[..], &built].concat()),
            ..town(tile, Some(faction), owner)
        }));
    }
    objects.extend(BOATS.map(|tile| boat(0, tile)));
    w::Map {
        name: "Hero buildings".into(),
        description: "E09 T71c: the town's buildings for heroes: the buildings visited once, the \
                      Stables, the Treasury, the Mystic Pond, the Lighthouse, the Cover of \
                      Darkness and the creature upgrade"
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

/// A move of `hero` along `path`, each tile the last one's neighbour.
fn walk(hero: u16, path: &[(u8, u8)]) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: path.iter().copied().map(at).collect(),
    })
}

/// A move of `hero` onto `tile`, a neighbouring tile.
fn to(hero: u16, tile: (u8, u8)) -> GameCommand {
    walk(hero, &[tile])
}

/// A town's entrance: two columns left of its position.
fn entrance(town: u16) -> (u8, u8) {
    let (x, y) = TOWNS[usize::from(town)];
    (x - 2, y)
}

/// The build of `key` in `town`.
fn build(state: &GameState, town: u16, key: &str) -> GameCommand {
    GameCommand::Town(TownCommand::Build {
        town: TownId::new(town),
        building: building(state, town, key),
    })
}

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

/// The creature of key `key`.
fn creature(key: &str) -> CreatureTypeId {
    FAITHFUL.core().creature_by_key(key).unwrap()
}

/// The building of key `key` in `town`'s faction.
fn building(state: &GameState, town: u16, key: &str) -> BuildingId {
    let record = state.towns().get(TownId::new(town)).unwrap();
    let faction = FAITHFUL.towns().town(record.faction()).unwrap();
    faction.building_by_key(key).unwrap()
}

/// What `player` holds of every resource.
fn treasury(state: &GameState, player: PlayerId) -> Vec<u32> {
    state.treasury(player).unwrap().to_vec()
}

/// `hero`'s primary skills.
fn primary(state: &GameState, hero: u16) -> [u8; 4] {
    state.hero(HeroId::new(hero)).unwrap().primary
}

/// `hero`'s movement points left today and its day's maximum.
fn points(state: &GameState, hero: u16) -> (u32, u32) {
    let on_map = state.adventure().hero(HeroId::new(hero)).unwrap();
    (on_map.movement, on_map.max_movement)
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

/// A stack of `count` of `key` at `slot`.
fn stack(slot: u8, key: &str, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature: creature(key),
        count,
    }
}

// covers: TWN-SET-011
#[test]
fn the_hero_buildings_map_is_committed_as_written() {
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
    for town in 0..u16::try_from(TOWNS.len()).unwrap() {
        let visitor = match town {
            VALHALLA => Some(BERSERKER),
            PYRE => Some(PYROMANCER),
            VAULT => Some(HERDER),
            WARREN => Some(WARDEN),
            _ => None,
        };
        assert_eq!(
            state.adventure().town_visitor(TownId::new(town)),
            visitor.map(HeroId::new),
            "{town}"
        );
    }
    // The buildings for heroes standing (TWN-HBL-001's roles) and those to build.
    for (town, key, standing) in [
        (ATHENAEUM, "wall_of_knowledge", true),
        (VALHALLA, "hall_of_valhalla", true),
        (PYRE, "order_of_fire", false),
        (SCHOLARIUM, "battle_scholar_academy", true),
        (SCHOLARIUM, "tavern", true),
        (PADDOCK, "stables", true),
        (VAULT, "mystic_pond", true),
        (VAULT, "treasury", true),
        (VAULT, "upg_centaur_stables", true),
        (VAULT, "upg_dwarf_cottage", false),
        (SPRING, "mystic_pond", true),
        (WARREN, "cage_of_warlords", true),
        (GLOOM, "cover_of_darkness", false),
        (HARBOUR, "shipyard", true),
        (HARBOUR, "lighthouse", false),
    ] {
        let record = state.towns().get(TownId::new(town)).unwrap();
        assert_eq!(
            record.built().contains(building(&state, town, key)),
            standing,
            "{town} {key}"
        );
    }
    let spring = state.adventure().map().town_object(TownId::new(SPRING));
    assert_eq!(state.adventure().owner(spring.unwrap()), None);
    // The Harbour's spot on the lake (TWN-SET-011), the boats beside the sailors.
    assert_eq!(
        state.adventure().map().town_boat_spot(TownId::new(HARBOUR)),
        Some(at(SPOT))
    );
    for tile in BOATS {
        assert!(state.adventure().is_empty_boat(at(tile)), "{tile:?}");
    }
    // The Vault's garrison and the herder's army.
    assert_eq!(
        garrison(&state, VAULT),
        [stack(0, "base:centaur", 10), stack(1, "base:dwarf", 5)]
    );
    assert_eq!(
        army(&state, HERDER),
        [stack(0, "base:centaur", 6), stack(1, "base:pikeman", 4)]
    );
    // No Pond drawn before the first week's end (TWN-PND-001), no tower's sea points.
    for town in [VAULT, SPRING] {
        assert_eq!(state.towns().get(TownId::new(town)).unwrap().pond(), None);
    }
    for player in [RED, BLUE] {
        assert_eq!(state.adventure().town_sea_points(player), 0);
    }
}

/// The opening of `town` (TWN-GLD-006's trigger).
fn open(town: u16) -> GameCommand {
    GameCommand::Town(TownCommand::Open {
        town: TownId::new(town),
    })
}

/// The hire of `player`'s tavern slot `slot` at `town`.
fn hire(town: u16, slot: u8) -> GameCommand {
    GameCommand::Town(TownCommand::Hire {
        town: TownId::new(town),
        slot,
    })
}

/// `primary` with `amount` added to skill `skill` (attack, defence, power, knowledge).
fn plus(mut primary: [u8; 4], skill: usize, amount: u8) -> [u8; 4] {
    primary[skill] += amount;
    primary
}

/// The level-ups waiting for `player`'s answer, each answered with the first offer; how many.
fn level_ups(state: &mut GameState, player: PlayerId) -> usize {
    let mut answered = 0;
    while let Some(DecisionView::LevelUp(_)) =
        observe(state, &FAITHFUL, Viewer::Player(player)).decision
    {
        step(
            state,
            player,
            GameCommand::Answer(Answer::LevelUp(SkillOffer::First)),
        );
        answered += 1;
    }
    answered
}

// `town-heroes-gains-s1`: each of the four triggers gives a building's gain once.
// covers: TWN-ONC-001
#[test]
fn each_trigger_gives_its_town_s_gain_once() {
    let mut state = game(1);
    // The visit's end: the Wall of Knowledge's knowledge to the scholar, once; a second visit
    // finds the mark.
    let before = primary(&state, SCHOLAR);
    step(&mut state, RED, to(SCHOLAR, entrance(ATHENAEUM)));
    assert_eq!(primary(&state, SCHOLAR), plus(before, 3, 1));
    step(&mut state, RED, to(SCHOLAR, HEROES[0].0));
    step(&mut state, RED, to(SCHOLAR, entrance(ATHENAEUM)));
    assert_eq!(primary(&state, SCHOLAR), plus(before, 3, 1));
    // The opening: the Hall of Valhalla's attack to its visitor; a second opening gives nothing.
    let before = primary(&state, BERSERKER);
    step(&mut state, RED, open(VALHALLA));
    assert_eq!(primary(&state, BERSERKER), plus(before, 0, 1));
    // A build: the Order of Fire's power to the Pyre's visitor.
    let before = primary(&state, PYROMANCER);
    let order = build(&state, PYRE, "order_of_fire");
    step(&mut state, RED, order);
    assert_eq!(primary(&state, PYROMANCER), plus(before, 2, 1));
    // A hire: the Academy's 1 000 experience to the hired hero, raised by its Learning, and its
    // levels at once.
    let mut hired_state = state.clone();
    step(&mut hired_state, RED, hire(SCHOLARIUM, 0));
    let hired = hired_state
        .adventure()
        .town_visitor(TownId::new(SCHOLARIUM))
        .unwrap();
    let pooled = state.hero(hired).unwrap().clone();
    step(&mut state, RED, hire(SCHOLARIUM, 0));
    let gained = h3_heroes::learning_experience(&pooled, FAITHFUL.core(), 1_000);
    assert_eq!(
        state.hero(hired).unwrap().experience,
        pooled.experience + gained
    );
    assert_eq!(level_ups(&mut state, RED), 1);
    assert_eq!(state.hero(hired).unwrap().level, 2);
    step(&mut state, RED, GameCommand::EndTurn);
    // Blue's opening: the Cage of Warlords' defence to the Warren's visitor.
    let before = primary(&state, WARDEN);
    step(&mut state, BLUE, open(WARREN));
    assert_eq!(primary(&state, WARDEN), plus(before, 1, 1));
    step(&mut state, BLUE, GameCommand::EndTurn);
}

// `town-heroes-week-s1`: the Paddock's Stables through the week; the Vault's Treasury and both
// Ponds on day 8.
// covers: TWN-STB-001, TWN-TRS-001, TWN-PND-001
#[test]
fn the_week_runs_the_stables_the_treasury_and_the_ponds() {
    let mut state = game(1);
    let gold = resource("base:gold");
    // The Stables at the visit's end: today's points and the day's maximum raised, once a week.
    let (left, maximum) = points(&state, RIDER);
    step(&mut state, RED, to(RIDER, entrance(PADDOCK)));
    let (on, raised) = points(&state, RIDER);
    let stables = raised - maximum;
    assert!(stables > 0);
    step(&mut state, RED, to(RIDER, HEROES[usize::from(RIDER)].0));
    let off = points(&state, RIDER).0;
    let step_cost = on - off;
    assert_eq!(on, left - step_cost + stables);
    step(&mut state, RED, to(RIDER, entrance(PADDOCK)));
    assert_eq!(points(&state, RIDER), (off - step_cost, raised));
    // Days 2 to 7: the week's mark raises each turn's start on land; no Pond drawn in the first
    // week.
    let mut last = treasury(&state, RED);
    let mut income = Vec::new();
    for _ in 2..=7 {
        days(&mut state, 1);
        assert_eq!(points(&state, RIDER), (raised, raised));
        for town in [VAULT, SPRING] {
            assert_eq!(state.towns().get(TownId::new(town)).unwrap().pond(), None);
        }
        let now = treasury(&state, RED);
        income = now.iter().zip(&last).map(|(n, l)| n - l).collect();
        last = now;
    }
    // Day 8: the mark gone; the Treasury's tenth of the gold before the income; each Pond drawn,
    // the Vault's paid to red and shown in its view, the neutral Spring's paid to nobody.
    step(&mut state, RED, GameCommand::EndTurn);
    let held = treasury(&state, RED);
    step(&mut state, BLUE, GameCommand::EndTurn);
    assert_eq!(points(&state, RIDER), (maximum, maximum));
    let drawn = state
        .towns()
        .get(TownId::new(VAULT))
        .unwrap()
        .pond()
        .unwrap();
    assert!(
        state
            .towns()
            .get(TownId::new(SPRING))
            .unwrap()
            .pond()
            .is_some()
    );
    let now = treasury(&state, RED);
    for (index, (&now, (&held, &income))) in now.iter().zip(held.iter().zip(&income)).enumerate() {
        let resource = ResourceId::from_raw(u16::try_from(index).unwrap());
        let treasury = if resource == gold { held / 10 } else { 0 };
        let pond = if resource == drawn.resource {
            u32::from(drawn.amount)
        } else {
            0
        };
        assert_eq!(now, held + income + treasury + pond, "{index}");
    }
    let view = observe(&state, &FAITHFUL, Viewer::Player(RED));
    let vault = view.towns[usize::from(VAULT)].buildings.as_ref().unwrap();
    assert_eq!(vault.pond, Some(drawn));
}

// `town-heroes-lighthouse-s1`: the Harbour's Lighthouse built with red's sailor at sea; blue's
// corsair boards after it; each starts its turn on day 2 at sea with it.
// covers: TWN-LHT-001
#[test]
fn a_lighthouse_counts_for_every_sailor_from_its_next_boarding_or_turn() {
    let mut state = game(1);
    let (core, part) = (FAITHFUL.core(), FAITHFUL.adventure());
    let sea = |state: &GameState, hero: u16, towers: u32| {
        h3_adventure::sea_day_points(core, part, state.hero(HeroId::new(hero)), towers)
    };
    // Red's sailor boards before the build: its sea maximum without a tower.
    step(&mut state, RED, to(SAILOR, BOATS[0]));
    let boarded = points(&state, SAILOR);
    assert_eq!(boarded.1, sea(&state, SAILOR, 0));
    // The Lighthouse: every player's towns' sea points in `faithful` (`TWN-QUIRK-24`), the
    // sailor already at sea untouched.
    let lighthouse = build(&state, HARBOUR, "lighthouse");
    step(&mut state, RED, lighthouse);
    let towers = state.adventure().town_sea_points(RED);
    assert!(towers > 0);
    assert_eq!(state.adventure().town_sea_points(BLUE), towers);
    assert_eq!(points(&state, SAILOR), boarded);
    step(&mut state, RED, GameCommand::EndTurn);
    // Blue's corsair boards with red's tower counted.
    step(&mut state, BLUE, to(CORSAIR, BOATS[1]));
    assert_eq!(points(&state, CORSAIR).1, sea(&state, CORSAIR, towers));
    step(&mut state, BLUE, GameCommand::EndTurn);
    // Day 2: each player's turn starts its sailor in a boat with the tower.
    let full = sea(&state, SAILOR, towers);
    assert_eq!(points(&state, SAILOR), (full, full));
    step(&mut state, RED, GameCommand::EndTurn);
    let full = sea(&state, CORSAIR, towers);
    assert_eq!(points(&state, CORSAIR), (full, full));
}

/// The tiles of the map's surface, in tile order.
fn tiles() -> impl Iterator<Item = Pos> {
    (0..36).flat_map(|y| (0..36).map(move |x| Pos::new(x, y, 0)))
}

/// The tiles `player`'s team has explored, in tile order.
fn explored(state: &GameState, player: PlayerId) -> Vec<bool> {
    tiles()
        .map(|pos| state.adventure().is_explored(player, pos))
        .collect()
}

/// The `TilesHidden` counts in `events`, with their viewers.
fn hidden(events: &[GameEvent]) -> Vec<(u32, h3_adventure::Viewers)> {
    events
        .iter()
        .filter_map(|event| match event {
            GameEvent::Adventure(e) => match e.kind {
                AdventureEventKind::TilesHidden { count } => Some((count, e.seen_by)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

// `town-heroes-cover-s1`: Gloom's Cover built on day 1 hides the scout's first sight from blue on
// day 2, nothing more on day 3.
// covers: TWN-COV-001
#[test]
fn gloom_s_cover_hides_the_scout_s_first_sight_from_day_2() {
    let mut state = game(1);
    let cover = build(&state, GLOOM, "cover_of_darkness");
    step(&mut state, RED, cover);
    step(&mut state, RED, GameCommand::EndTurn);
    for path in WALK {
        step(&mut state, BLUE, walk(SCOUT, &path));
    }
    let walked = (explored(&state, RED), explored(&state, BLUE));
    let events = step(&mut state, BLUE, GameCommand::EndTurn);
    // Blue, not the Cover's owner, loses the tiles of the disc it saw on its walk's start and does
    // not see again around its objects; red loses nothing.
    let gate = state
        .adventure()
        .map()
        .town_entrance(TownId::new(GLOOM))
        .unwrap();
    let radius = u32::from(
        h3_towns::cover_radius(
            state.towns().get(TownId::new(GLOOM)).unwrap(),
            FAITHFUL.towns(),
        )
        .unwrap(),
    );
    assert_eq!(explored(&state, RED), walked.0);
    let now = explored(&state, BLUE);
    let mut lost = 0_u32;
    for ((pos, &before), &after) in tiles().zip(&walked.1).zip(&now) {
        assert!(after || !before || in_disc(pos, gate, radius), "{pos:?}");
        lost += u32::from(before && !after);
    }
    assert!(lost > 0);
    let (x, y) = HEROES[usize::from(SCOUT)].0;
    assert!(!now[usize::from(y) * 36 + usize::from(x)]);
    assert_eq!(
        hidden(&events),
        [(lost, h3_adventure::Viewers::NONE.with(BLUE))]
    );
    // Day 3: the disc hidden again and seen again around the same objects: nothing told.
    step(&mut state, RED, GameCommand::EndTurn);
    let events = step(&mut state, BLUE, GameCommand::EndTurn);
    assert!(hidden(&events).is_empty(), "{events:?}");
    assert_eq!(explored(&state, BLUE), now);
}

/// Whether `pos` is within the disc of `radius` around `center` (ADV-FOG-002's, r² + r).
fn in_disc(pos: Pos, center: Pos, radius: u32) -> bool {
    let (dx, dy) = (
        u32::from(pos.x.abs_diff(center.x)),
        u32::from(pos.y.abs_diff(center.y)),
    );
    dx * dx + dy * dy <= radius * radius + radius
}

// `town-heroes-upgrade-s1`: the Vault's Centaurs upgraded in its garrison and in its visitor's army.
// covers: TWN-UPG-001
#[test]
fn the_vault_upgrades_its_centaurs_in_both_armies() {
    let mut state = game(1);
    let captain = creature("base:centaur_captain");
    let upgrade = |army, slot| {
        GameCommand::Town(TownCommand::Upgrade {
            town: TownId::new(VAULT),
            army,
            slot,
            target: captain,
        })
    };
    // Refused: the Dwarves (their cottage not upgraded), the herder's Pikemen (not the town's),
    // an empty slot; blue's at red's town.
    let no_upgrade = GameCommandError::Town(TownCommandError::NoUpgrade);
    refused(
        &state,
        RED,
        upgrade(TownArmy::Garrison, 1),
        no_upgrade.clone(),
    );
    refused(&state, RED, upgrade(TownArmy::Visitor, 1), no_upgrade);
    refused(
        &state,
        RED,
        upgrade(TownArmy::Garrison, 2),
        GameCommandError::Town(TownCommandError::EmptySlot),
    );
    // Each army's Centaurs for the price's difference per creature.
    let price = |count: u32| -> Vec<u32> {
        let cost = |key| {
            FAITHFUL
                .core()
                .creature(creature(key))
                .unwrap()
                .cost
                .clone()
        };
        let (from, to) = (cost("base:centaur"), cost("base:centaur_captain"));
        let mut price = vec![0; FAITHFUL.core().resources().len()];
        for &(resource, amount) in &to {
            let paid = from
                .iter()
                .find(|&&(r, _)| r == resource)
                .map_or(0, |&(_, a)| a);
            price[resource.index()] += amount.saturating_sub(paid) * count;
        }
        price
    };
    for (army, count) in [(TownArmy::Garrison, 10), (TownArmy::Visitor, 6)] {
        let before = treasury(&state, RED);
        step(&mut state, RED, upgrade(army, 0));
        let paid: Vec<u32> = before
            .iter()
            .zip(treasury(&state, RED))
            .map(|(b, a)| b - a)
            .collect();
        assert_eq!(paid, price(count), "{army:?}");
    }
    assert_eq!(
        garrison(&state, VAULT),
        [
            stack(0, "base:centaur_captain", 10),
            stack(1, "base:dwarf", 5)
        ]
    );
    assert_eq!(
        army(&state, HERDER),
        [
            stack(0, "base:centaur_captain", 6),
            stack(1, "base:pikeman", 4)
        ]
    );
    step(&mut state, RED, GameCommand::EndTurn);
}
