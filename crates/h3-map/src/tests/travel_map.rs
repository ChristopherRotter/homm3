//! The travel map committed under `fixtures/maps/` (E09 T84; the town epic's design note §156,
//! increment 8's own map, its exit criteria 2 to 9): red's Castle "Keep" (the Colossus to build)
//! and Rampart "Grove" (the Spirit Guardian standing) at the same distance from red's Town Portal
//! caster at Basic, red's Infernos "Pyre" and "Ember" with the Castle Gate (Ember with Mage Guild
//! 1, Pyre with a visitor), blue's Fortress "Warren"; red's caster at Expert, two of red's heroes
//! and blue's one beside three Obelisks, red's digger beside the Grail (a Grail object of radius 0:
//! its tile the object's), red's Barbarian carrying a Grail beside a stack of Gnolls. Written by
//! [`crate::writer`] as the hero buildings map (`town_heroes_map.rs`); the golden replays
//! `travel-*` play it (`crates/h3-cli/tests/adventure_replays.rs`), each with a test here that
//! plays its commands and checks what it shows. The tests check that the committed file reads to
//! the map written here and imports with its towns, heroes, Obelisks and Grail. It rewrites the
//! file when `H3_WRITE_FIXTURES` is set (a change invalidates the replays that name the map by
//! content hash, ADV-Q2).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::sea_map::{hero, plain};
use super::towns_map::{at, town};
use crate::writer as w;
use crate::{Limits, RawMap, import, read};
use h3_adventure::{AdventureCommand, AdventureCommandError, AdventureEventKind, CastError, Pos};
use h3_battle::Command as BattleCommand;
use h3_content::{Affects, SpellId};
use h3_contracts::{BattleEffect, EffectSource, HeroId, PlayerId, TownId};
use h3_game::{
    Actor, BuildingId, GameCommand, GameCommandError, GameEvent, GameState, HeroChange,
    MapCastError, ObeliskCount, TownCommand, TownCommandError, Viewer, apply, legal_cast_targets,
    observe, puzzle,
};

/// The committed file's name.
const NAME: &str = "e09-travel-36.h3m";

/// Faction codes (`TOWNTYPE.TXT`, the writer's subclasses).
const CASTLE: u32 = 0;
const RAMPART: u32 = 1;
const INFERNO: u32 = 3;
const FORTRESS: u32 = 7;

/// Building slots (`docs/formats/h3m.md`, "Town buildings"; the faction's special buildings at the
/// base pack's `slot`s): the Town Hall, the Fort, the Citadel, Mage Guild 1, the Grail's building
/// (the Rampart's Spirit Guardian) and the Inferno's Castle Gate (the Citadel required).
const TOWN_HALL: u8 = 0;
const FORT: u8 = 3;
const CITADEL: u8 = 4;
const MAGE_GUILD_1: u8 = 11;
const GRAIL_BUILDING: u8 = 17;
const CASTLE_GATE: u8 = 19;

/// Town Portal's spell code (TWN-TPT-001), Earth Magic's skill code (its school), the Spell
/// Book's and the Grail's artifact codes, the Spell Book's slot.
const TOWN_PORTAL: u8 = 9;
const EARTH_MAGIC: u8 = 17;
const SPELL_BOOK: u16 = 0;
const GRAIL_ARTIFACT: u16 = 2;
const BOOK_SLOT: usize = 17;

/// The towns' positions by `TownId` (each entered two columns left of it): red's Castle "Keep",
/// Rampart "Grove", Infernos "Pyre" and "Ember", blue's Fortress "Warren".
const TOWNS: [(u8, u8); 5] = [(8, 5), (16, 5), (8, 12), (24, 12), (32, 26)];
const KEEP: u16 = 0;
const GROVE: u16 = 1;
const PYRE: u16 = 2;
const EMBER: u16 = 3;
const WARREN: u16 = 4;

/// The heroes placed, by hero id (the map's order): tile, owner, type (`HOTRAITS.TXT`'s order).
/// Red's two Wizards (Town Portal at Basic, with Keep's and Grove's entrances at the same distance,
/// and at Expert), its Demoniac on Pyre's entrance, its two Rangers either side of the first
/// Obelisk, its Knight below the Grail, its Barbarian beside the Gnolls; blue's Beastmaster below
/// the first Obelisk (an Obelisk is not entered from above).
const HEROES: [((u8, u8), u8, u8); 8] = [
    ((10, 8), 0, 40),
    ((20, 20), 0, 41),
    ((6, 12), 0, 48),
    ((13, 24), 0, 16),
    ((15, 24), 0, 17),
    ((6, 9), 0, 1),
    ((31, 32), 0, 96),
    ((14, 25), 1, 112),
];
const NOVICE: u16 = 0;
const ADEPT: u16 = 1;
const GATEKEEPER: u16 = 2;
const PILGRIM: u16 = 3;
const PALMER: u16 = 4;
const DELVER: u16 = 5;
const BEARER: u16 = 6;
const WAYFARER: u16 = 7;

/// The Grail's tile (its object's position, radius 0), the Obelisks' and the Gnolls'.
const GRAIL: (u8, u8) = (6, 8);
const OBELISKS: [(u8, u8); 3] = [(14, 24), (16, 24), (26, 30)];
const GNOLLS: (u8, u8) = (32, 32);

/// The Grail's and the Obelisk's lines in the installation's `Objects.txt` (`prisons.rs`' test of
/// their bodies), and a stack of Gnolls' (`rewards_map.rs`').
const GRAIL_LINE: &str = "AVZgrail.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 011111111 000000001 36 0 4 0";
const OBELISK_LINE: &str = "AvXOblG.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 57 0 0 0";
const GNOLLS_LINE: &str = "AVWgnll0.def 011111111111111111111111111111111111111111111111 \
     100000000000000000000000000000000000000000000000 111111111 000000001 54 98 2 0";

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

/// A hero's artifacts: a Spell Book worn if `book`, `backpack` carried.
fn kit(book: bool, backpack: Vec<u16>) -> w::HeroArtifacts {
    let mut worn = [None; w::ARTIFACT_SLOTS];
    if book {
        worn[BOOK_SLOT] = Some(SPELL_BOOK);
    }
    w::HeroArtifacts { worn, backpack }
}

/// `placed` as a Town Portal caster: a Spell Book, the spell of its own, Earth Magic at `earth`
/// (1 Basic, 3 Expert) its one skill, knowledge `knowledge` (ten spell points each).
fn caster(placed: w::Hero, earth: u8, knowledge: u8) -> w::Hero {
    let mut spells = [0; 9];
    spells[usize::from(TOWN_PORTAL / 8)] |= 1 << (TOWN_PORTAL % 8);
    w::Hero {
        skills: Some(vec![(EARTH_MAGIC, earth)]),
        artifacts: Some(kit(true, Vec::new())),
        spells: Some(spells),
        primary: Some([1, 1, 1, knowledge]),
        ..placed
    }
}

/// The map: SoD, 36 × 36 of grass, no underground; red and blue human, no teams.
///
/// - The towns ([`TOWNS`]), each with the Town Hall and the Fort, every garrison empty: red's
///   Castle "Keep" on (8, 5) (the Colossus to build, TWN-GRB-001); red's Rampart "Grove" on
///   (16, 5) with the Spirit Guardian (TWN-GRB-002's luck from the start); red's Inferno "Pyre" on
///   (8, 12) with the Citadel and the Castle Gate; red's Inferno "Ember" on (24, 12) with the
///   Citadel, the Castle Gate and Mage Guild 1 (TWN-CGT-001); blue's Fortress "Warren" on
///   (32, 26).
/// - The heroes ([`HEROES`]), each with its type's army: red's Wizard (the novice) on (10, 8),
///   Keep's and Grove's entrances at dx² + dy² = 25 from it (Pyre's 32), with a Spell Book, Town
///   Portal, Basic Earth Magic and knowledge 3; red's Wizard (the adept) on (20, 20) with the same
///   at Expert and knowledge 2; red's Demoniac (the gatekeeper) on Pyre's entrance with a Spell
///   Book; red's Rangers (the pilgrim and the palmer) on (13, 24) and (15, 24), either side of the
///   first Obelisk; red's Knight (the delver) on (6, 9) below the Grail; red's Barbarian (the
///   bearer) on (31, 32) carrying a Grail, beside the Gnolls; blue's Beastmaster (the wayfarer)
///   on (14, 25), below the first Obelisk.
/// - The Grail's object on (6, 8), radius 0 (TWN-GRL-001: buried there, no draw); the Obelisks
///   ([`OBELISKS`]) on (14, 24), (16, 24) and (26, 30), numbered in that order (TWN-OBL-001);
///   thirty savage Gnolls that never flee on (32, 32).
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    players[0] = Some(w::Player {
        human: true,
        computer: true,
        towns: 1 << CASTLE,
    });
    players[1] = Some(w::Player {
        human: true,
        computer: true,
        towns: 1 << FORTRESS,
    });
    let mut objects: Vec<w::MapObject> = (0..)
        .zip(HEROES)
        .map(|(id, (tile, owner, hero_type))| {
            let placed = hero(tile, owner, hero_type);
            w::MapObject::Hero(match id {
                NOVICE => caster(placed, 1, 3),
                ADEPT => caster(placed, 3, 2),
                GATEKEEPER => w::Hero {
                    artifacts: Some(kit(true, Vec::new())),
                    ..placed
                },
                BEARER => w::Hero {
                    artifacts: Some(kit(false, vec![GRAIL_ARTIFACT])),
                    ..placed
                },
                _ => placed,
            })
        })
        .collect();
    let empty = Some([None; w::ARMY_SLOTS]);
    let base = [TOWN_HALL, FORT];
    let gated = [CITADEL, CASTLE_GATE];
    let towns: [(&str, u32, u8, Vec<u8>); 5] = [
        ("Keep", CASTLE, 0, Vec::new()),
        ("Grove", RAMPART, 0, vec![GRAIL_BUILDING]),
        ("Pyre", INFERNO, 0, gated.to_vec()),
        ("Ember", INFERNO, 0, [&gated[..], &[MAGE_GUILD_1]].concat()),
        ("Warren", FORTRESS, 1, Vec::new()),
    ];
    for ((name, faction, owner, built), tile) in towns.into_iter().zip(TOWNS) {
        objects.push(w::MapObject::AnyTown(w::AnyTown {
            name: Some(name.into()),
            garrison: empty,
            buildings: custom(&[&base[..], &built].concat()),
            ..town(tile, Some(faction), Some(owner))
        }));
    }
    objects.push(plain(GRAIL_LINE, GRAIL));
    objects.extend(OBELISKS.map(|tile| plain(OBELISK_LINE, tile)));
    objects.push(w::MapObject::Monster(w::Monster {
        tile: GNOLLS,
        template: w::ObjectTemplate::from_objects_txt(GNOLLS_LINE).unwrap(),
        count: 30,
        disposition: 4,
        never_flees: true,
        fixed_count: true,
        treasure: None,
    }));
    w::Map {
        name: "Travel and the Grail".into(),
        description: "E09 T84: travel and the Grail: Town Portal, the Castle Gate, the Obelisks, \
                      the dig, the Grail's building and the Grail lost at a battle's end"
            .into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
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

/// Red's and then blue's turn ended, `days` times.
fn days(state: &mut GameState, days: usize) {
    for _ in 0..days {
        step(state, RED, GameCommand::EndTurn);
        step(state, BLUE, GameCommand::EndTurn);
    }
}

/// The building of key `key` in `town`'s faction.
fn building(state: &GameState, town: u16, key: &str) -> BuildingId {
    let record = state.towns().get(TownId::new(town)).unwrap();
    let faction = FAITHFUL.towns().town(record.faction()).unwrap();
    faction.building_by_key(key).unwrap()
}

/// The build of `key` in `town`.
fn build(state: &GameState, town: u16, key: &str) -> GameCommand {
    GameCommand::Town(TownCommand::Build {
        town: TownId::new(town),
        building: building(state, town, key),
    })
}

/// Whether `key` stands in `town`.
fn standing(state: &GameState, town: u16, key: &str) -> bool {
    let record = state.towns().get(TownId::new(town)).unwrap();
    record.built().contains(building(state, town, key))
}

/// `hero`'s tile on the map.
fn tile_of(state: &GameState, hero: u16) -> Pos {
    state.adventure().hero(HeroId::new(hero)).unwrap().pos
}

/// `hero`'s movement points left today and its day's maximum.
fn points(state: &GameState, hero: u16) -> (u32, u32) {
    let on_map = state.adventure().hero(HeroId::new(hero)).unwrap();
    (on_map.movement, on_map.max_movement)
}

/// `hero`'s spell points.
fn mana(state: &GameState, hero: u16) -> u16 {
    state.hero(HeroId::new(hero)).unwrap().mana
}

/// The visitor of `town`.
fn visitor(state: &GameState, town: u16) -> Option<HeroId> {
    state.adventure().town_visitor(TownId::new(town))
}

/// Whether `hero`'s record carries a Grail.
fn carries_grail(state: &GameState, hero: u16) -> bool {
    let grail = FAITHFUL.core().grail_artifact().unwrap();
    let details = state.hero(HeroId::new(hero)).unwrap();
    details.backpack.iter().any(|item| item.artifact == grail)
}

/// The squared distance (dx² + dy²) from `hero`'s tile to `town`'s entrance (TWN-TPT-002).
fn distance(state: &GameState, hero: u16, town: u16) -> i64 {
    let pos = tile_of(state, hero);
    let (x, y) = entrance(town);
    let (dx, dy) = (
        i64::from(x) - i64::from(pos.x),
        i64::from(y) - i64::from(pos.y),
    );
    dx * dx + dy * dy
}

// covers: TWN-GRL-001
#[test]
fn the_travel_map_is_committed_as_written() {
    let committed = committed();
    let setup = import(&committed, &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    // The heroes placed, the gatekeeper Pyre's visitor.
    for (hero, &(tile, owner, _)) in HEROES.iter().enumerate() {
        let on_map = state
            .adventure()
            .hero(HeroId::new(u16::try_from(hero).unwrap()))
            .unwrap();
        assert_eq!((on_map.pos, on_map.owner.raw()), (at(tile), owner));
    }
    for town in 0..u16::try_from(TOWNS.len()).unwrap() {
        let expected = (town == PYRE).then(|| HeroId::new(GATEKEEPER));
        assert_eq!(visitor(&state, town), expected, "{town}");
    }
    // The buildings standing and those to build.
    for (town, key, stands) in [
        (KEEP, "colossus", false),
        (GROVE, "spirit_guardian", true),
        (PYRE, "castle_gate", true),
        (EMBER, "castle_gate", true),
        (EMBER, "mage_guild_level_1", true),
    ] {
        assert_eq!(standing(&state, town, key), stands, "{town} {key}");
    }
    // The Grail buried on its object's tile (radius 0: no draw).
    let adventure = state.adventure();
    assert_eq!(adventure.map().grail(), Some(at(GRAIL)));
    assert!(adventure.grail_buried());
    // The Obelisks numbered by their entrances (level, row, column), none visited.
    let map = adventure.map();
    let numbered: Vec<Pos> = (map.obelisks().iter())
        .map(|&object| map.objects()[object].anchor)
        .collect();
    assert_eq!(numbered, OBELISKS.map(at));
    for player in [RED, BLUE] {
        let count = observe(&state, &FAITHFUL, Viewer::Player(player)).obelisks;
        let none = ObeliskCount {
            visited: 0,
            numbered: 3,
        };
        assert_eq!(count, none, "{player:?}");
    }
    // The casters' Town Portal and full spell points; the bearer's Grail.
    let portal = SpellId::from_raw(TOWN_PORTAL.into());
    for (hero, points) in [(NOVICE, 30), (ADEPT, 20)] {
        let details = state.hero(HeroId::new(hero)).unwrap();
        assert!(details.spells.contains(&portal), "{hero}");
        assert_eq!(details.mana, points, "{hero}");
    }
    assert!(carries_grail(&state, BEARER));
    assert!(!carries_grail(&state, DELVER));
}

/// `hero`'s Town Portal, at `target` if any.
fn cast(hero: u16, target: Option<(u8, u8)>) -> GameCommand {
    GameCommand::Cast {
        hero: HeroId::new(hero),
        spell: SpellId::from_raw(TOWN_PORTAL.into()),
        target: target.map(at),
    }
}

/// The destinations of `hero`'s Town Portal (`legal_cast_targets`).
fn destinations(state: &GameState, hero: u16) -> Vec<Pos> {
    let spell = SpellId::from_raw(TOWN_PORTAL.into());
    legal_cast_targets(
        state,
        &FAITHFUL,
        Actor::Player(RED),
        (HeroId::new(hero), spell),
    )
}

/// A Town Portal cast's refusal of the adventure's.
fn cast_error(error: CastError) -> GameCommandError {
    GameCommandError::Cast(MapCastError::Adventure(error))
}

/// The mastery and cost told by `events`' `SpellCast`.
fn spell_cast(events: &[GameEvent]) -> Option<(u8, u16)> {
    events.iter().find_map(|e| match *e {
        GameEvent::SpellCast { mastery, cost, .. } => Some((mastery, cost)),
        _ => None,
    })
}

/// Whether `events` tell `hero` teleported from `from` to `to`.
fn teleported(events: &[GameEvent], hero: u16, from: Pos, to: Pos) -> bool {
    events.iter().any(|e| {
        matches!(e, GameEvent::Adventure(a) if matches!(
            a.kind,
            AdventureEventKind::HeroTeleported { hero: h, from: f, to: t, .. }
                if h == HeroId::new(hero) && f == Some(from) && t == Some(to)
        ))
    })
}

// `travel-portal-s1`: the novice's Town Portal below Advanced to the first in town order of the
// two nearest towns; the adept's at Expert to a town of its choice.
// covers: TWN-TPT-001, TWN-TPT-002, TWN-TPT-003
#[test]
fn town_portal_goes_to_the_nearest_town_below_advanced_and_to_a_chosen_one_at_expert() {
    let mut state = game(1);
    // Keep and Grove the novice's nearest towns, at the same distance; Pyre's entrance held by its
    // visitor, so the adept's destinations are the others in town order; blue's Warren no
    // destination.
    assert_eq!(distance(&state, NOVICE, KEEP), 25);
    assert_eq!(distance(&state, NOVICE, GROVE), 25);
    for town in [PYRE, EMBER, WARREN] {
        assert!(distance(&state, NOVICE, town) > 25, "{town}");
    }
    assert_eq!(destinations(&state, NOVICE), []);
    assert_eq!(
        destinations(&state, ADEPT),
        [KEEP, GROVE, EMBER].map(|t| at(entrance(t)))
    );
    // Below Advanced the cast names no target.
    let named = cast(NOVICE, Some(entrance(GROVE)));
    refused(
        &state,
        RED,
        named,
        GameCommandError::Cast(MapCastError::Target),
    );
    // The novice's cast: Keep, the tie's first; the points less 300, the mana less Basic's 12,
    // Keep's visitor without a visit.
    let (left, maximum) = points(&state, NOVICE);
    let from = tile_of(&state, NOVICE);
    let towns = state.towns().clone();
    let events = step(&mut state, RED, cast(NOVICE, None));
    assert_eq!(spell_cast(&events), Some((1, 12)));
    assert!(teleported(&events, NOVICE, from, at(entrance(KEEP))));
    assert_eq!(tile_of(&state, NOVICE), at(entrance(KEEP)));
    assert_eq!(visitor(&state, KEEP), Some(HeroId::new(NOVICE)));
    assert_eq!(points(&state, NOVICE), (left - 300, maximum));
    assert_eq!(mana(&state, NOVICE), 18);
    assert_eq!(state.towns(), &towns);
    // Its next cast: its own nearest town is the one it visits, the caster no obstacle
    // (MCL-Q218): it lands on the same entrance, the points and the mana spent again.
    let mut again = state.clone();
    let events = step(&mut again, RED, cast(NOVICE, None));
    let keep = at(entrance(KEEP));
    assert!(teleported(&events, NOVICE, keep, keep));
    assert_eq!(
        (points(&again, NOVICE), mana(&again, NOVICE)),
        ((left - 600, maximum), 6)
    );
    // The adept's choices: Keep held now; Pyre's entrance held, Warren's no team town's.
    assert_eq!(
        destinations(&state, ADEPT),
        [GROVE, EMBER].map(|t| at(entrance(t)))
    );
    refused(
        &state,
        RED,
        cast(ADEPT, Some(entrance(PYRE))),
        cast_error(CastError::Occupied),
    );
    refused(
        &state,
        RED,
        cast(ADEPT, Some(entrance(WARREN))),
        cast_error(CastError::NotDestination),
    );
    // The adept's cast to Grove, not its nearest town: the points less Expert's 200.
    assert!(distance(&state, ADEPT, EMBER) < distance(&state, ADEPT, GROVE));
    let (left, maximum) = points(&state, ADEPT);
    let from = tile_of(&state, ADEPT);
    let events = step(&mut state, RED, cast(ADEPT, Some(entrance(GROVE))));
    assert_eq!(spell_cast(&events), Some((3, 12)));
    assert!(teleported(&events, ADEPT, from, at(entrance(GROVE))));
    assert_eq!(visitor(&state, GROVE), Some(HeroId::new(ADEPT)));
    assert_eq!(points(&state, ADEPT), (left - 200, maximum));
    assert_eq!(mana(&state, ADEPT), 8);
    step(&mut state, RED, GameCommand::EndTurn);
}

/// `town`'s visitor sent through its Castle Gate to `target`.
fn gate(town: u16, target: u16) -> GameCommand {
    GameCommand::Town(TownCommand::CastleGate {
        town: TownId::new(town),
        target: TownId::new(target),
    })
}

/// The spells `events` tell `hero` learned, sorted.
fn learned(events: &[GameEvent], hero: u16) -> Vec<SpellId> {
    let mut spells: Vec<SpellId> = (events.iter())
        .filter_map(|e| match e {
            GameEvent::HeroChanged {
                hero: h,
                change: HeroChange::LearnSpell(spell),
                ..
            } if h.raw() == hero => Some(*spell),
            _ => None,
        })
        .collect();
    spells.sort_unstable();
    spells
}

// `travel-gate-s1`: Pyre's visitor through the Castle Gate to Ember, where it learns the guild's
// spells, and back.
// covers: TWN-CGT-001
#[test]
fn the_castle_gate_sends_pyre_s_visitor_to_ember_and_back() {
    let mut state = game(1);
    let town = |error| GameCommandError::Town(error);
    refused(
        &state,
        RED,
        gate(KEEP, EMBER),
        town(TownCommandError::NoGate),
    );
    refused(
        &state,
        RED,
        gate(EMBER, PYRE),
        town(TownCommandError::NoVisitor),
    );
    for target in [KEEP, PYRE, WARREN] {
        refused(
            &state,
            RED,
            gate(PYRE, target),
            town(TownCommandError::Target),
        );
    }
    // Free, as the visitor; Ember's guild teaches it its first level.
    let record = state.towns().get(TownId::new(EMBER)).unwrap();
    let mut shown: Vec<SpellId> =
        h3_towns::shown(record.guild(), record, FAITHFUL.towns(), 1).collect();
    shown.sort_unstable();
    assert!(!shown.is_empty());
    let before = points(&state, GATEKEEPER);
    let from = tile_of(&state, GATEKEEPER);
    let events = step(&mut state, RED, gate(PYRE, EMBER));
    assert!(teleported(&events, GATEKEEPER, from, at(entrance(EMBER))));
    assert_eq!(
        (visitor(&state, PYRE), visitor(&state, EMBER)),
        (None, Some(HeroId::new(GATEKEEPER)))
    );
    assert_eq!(points(&state, GATEKEEPER), before);
    assert_eq!(learned(&events, GATEKEEPER), shown);
    // Back through Ember's gate to Pyre, its entrance free again.
    let events = step(&mut state, RED, gate(EMBER, PYRE));
    assert!(teleported(
        &events,
        GATEKEEPER,
        at(entrance(EMBER)),
        at(entrance(PYRE))
    ));
    assert_eq!(visitor(&state, PYRE), Some(HeroId::new(GATEKEEPER)));
    assert_eq!(points(&state, GATEKEEPER), before);
    step(&mut state, RED, GameCommand::EndTurn);
}

/// The `first` of each `ObeliskVisited` in `events`.
fn visits(events: &[GameEvent]) -> Vec<bool> {
    (events.iter())
        .filter_map(|e| match e {
            GameEvent::Adventure(a) => match a.kind {
                AdventureEventKind::ObeliskVisited { first, .. } => Some(first),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// `player`'s count of the Obelisks in its observation and in its puzzle (TWN-VEW-007).
fn counted(state: &GameState, player: PlayerId) -> (ObeliskCount, Option<(u8, u8)>) {
    let shown = observe(state, &FAITHFUL, Viewer::Player(player)).obelisks;
    let pieces = puzzle(state, &FAITHFUL, player).map(|v| (v.visited, v.obelisks));
    (shown, pieces)
}

/// A count of `visited` of the map's three Obelisks, in the observation and the puzzle.
fn of_three(visited: u8) -> (ObeliskCount, Option<(u8, u8)>) {
    let count = ObeliskCount {
        visited,
        numbered: 3,
    };
    (count, Some((visited, 3)))
}

// `travel-obelisks-s1`: red's pilgrim visits the first Obelisk, the palmer finds it marked and
// visits the second; blue's wayfarer's first visit of the first.
// covers: TWN-OBL-001, TWN-VEW-007
#[test]
fn an_obelisk_marks_its_visitor_s_team_at_the_first_visit() {
    let mut state = game(1);
    let start = HEROES[usize::from(PILGRIM)].0;
    assert_eq!(
        visits(&step(&mut state, RED, to(PILGRIM, OBELISKS[0]))),
        [true]
    );
    assert_eq!(tile_of(&state, PILGRIM), at(OBELISKS[0]));
    assert_eq!(counted(&state, RED), of_three(1));
    assert_eq!(visits(&step(&mut state, RED, to(PILGRIM, start))), []);
    // A second hero of red's: a repeat, nothing marked.
    let palmer = HEROES[usize::from(PALMER)].0;
    assert_eq!(
        visits(&step(&mut state, RED, to(PALMER, OBELISKS[0]))),
        [false]
    );
    assert_eq!(counted(&state, RED), of_three(1));
    let second = walk(PALMER, &[palmer, OBELISKS[1]]);
    assert_eq!(visits(&step(&mut state, RED, second)), [true]);
    assert_eq!(counted(&state, RED), of_three(2));
    assert_eq!(counted(&state, BLUE), of_three(0));
    step(&mut state, RED, GameCommand::EndTurn);
    // Blue's first visit of the first: its own mark, red's count unchanged.
    let first = to(WAYFARER, OBELISKS[0]);
    assert_eq!(visits(&step(&mut state, BLUE, first)), [true]);
    assert_eq!(counted(&state, BLUE), of_three(1));
    assert_eq!(counted(&state, RED), of_three(2));
    step(&mut state, BLUE, GameCommand::EndTurn);
}

/// `hero`'s dig on its tile.
fn dig(hero: u16) -> GameCommand {
    GameCommand::Adventure(AdventureCommand::Dig {
        hero: HeroId::new(hero),
    })
}

/// The `found` of `events`' `Dug`.
fn found(events: &[GameEvent]) -> Option<Option<bool>> {
    events.iter().find_map(|e| match e {
        GameEvent::Adventure(a) => match a.kind {
            AdventureEventKind::Dug { found, .. } => Some(found),
            _ => None,
        },
        _ => None,
    })
}

/// The building-given morale and luck effects of `player`'s heroes, as their details show them
/// (the observation's facts), and each one's morale and luck.
fn given(state: &GameState, player: PlayerId) -> Vec<(HeroId, Vec<BattleEffect>, i8, i8)> {
    let view = observe(state, &FAITHFUL, Viewer::Player(player));
    (view.heroes.iter())
        .filter_map(|info| {
            let facts = info.facts.as_ref()?;
            let effects = (facts.morale_luck.iter())
                .filter(|e| {
                    matches!(
                        e,
                        BattleEffect::Morale {
                            source: EffectSource::Building { .. },
                            ..
                        } | BattleEffect::Luck {
                            source: EffectSource::Building { .. },
                            ..
                        }
                    )
                })
                .copied()
                .collect();
            Some((info.id, effects, facts.morale, facts.luck))
        })
        .collect()
}

/// The source of `town`'s building `key`.
fn source(state: &GameState, town: u16, key: &str) -> EffectSource {
    let record = state.towns().get(TownId::new(town)).unwrap();
    EffectSource::Building {
        faction: record.faction(),
        index: u8::try_from(building(state, town, key).index()).unwrap(),
    }
}

// `travel-grail-s1`: the delver steps onto the Grail's tile, digs it up on day 2 and carries it
// into Keep on day 3, whose hall builds the Colossus with it: +2 morale for every red hero, beside
// Grove's Spirit Guardian's +2 luck.
// covers: TWN-DIG-001, TWN-GRB-001, TWN-GRB-002
#[test]
fn the_delver_digs_up_the_grail_and_keep_builds_the_colossus_with_it() {
    let mut state = game(1);
    // The replay's word names the Colossus by its index in the Castle's record.
    assert_eq!(building(&state, KEEP, "colossus").index(), 21);
    let colossus = build(&state, KEEP, "colossus");
    let town = |error| GameCommandError::Town(error);
    refused(
        &state,
        RED,
        colossus.clone(),
        town(TownCommandError::NoGrail),
    );
    // Day 1: onto the Grail's tile; not a full day's points left.
    step(&mut state, RED, to(DELVER, GRAIL));
    let not_full = GameCommandError::Adventure(AdventureCommandError::NotFullDay);
    refused(&state, RED, dig(DELVER), not_full);
    days(&mut state, 1);
    // Day 2: the find; the points spent, the maximum kept; red the finder.
    let maximum = points(&state, DELVER).1;
    let events = step(&mut state, RED, dig(DELVER));
    assert_eq!(found(&events), Some(Some(true)));
    assert!(carries_grail(&state, DELVER));
    assert!(!state.adventure().grail_buried());
    assert_eq!(state.grail_finder(), Some(RED));
    assert_eq!(points(&state, DELVER), (0, maximum));
    days(&mut state, 1);
    // Day 3: into Keep; the Colossus with the visitor's Grail, no cost.
    step(
        &mut state,
        RED,
        walk(DELVER, &[(6, 7), (6, 6), entrance(KEEP)]),
    );
    assert_eq!(visitor(&state, KEEP), Some(HeroId::new(DELVER)));
    let luck = BattleEffect::Luck {
        amount: 2,
        affects: Affects::Own,
        source: source(&state, GROVE, "spirit_guardian"),
    };
    let before = given(&state, RED);
    assert!(!before.is_empty());
    for (hero, effects, ..) in &before {
        assert_eq!(effects, &[luck], "{hero:?}");
    }
    let treasury = state.treasury(RED).unwrap().to_vec();
    step(&mut state, RED, colossus);
    assert!(standing(&state, KEEP, "colossus"));
    assert!(!carries_grail(&state, DELVER));
    assert_eq!(state.treasury(RED).unwrap(), &treasury[..]);
    let morale = BattleEffect::Morale {
        amount: 2,
        affects: Affects::Own,
        source: source(&state, KEEP, "colossus"),
    };
    let after = given(&state, RED);
    assert_eq!(after.len(), before.len());
    for (was, is) in before.iter().zip(&after) {
        assert_eq!(is.0, was.0);
        assert_eq!(is.1, [morale, luck], "{:?}", is.0);
        assert_eq!((is.2, is.3), (was.2 + 2, was.3), "{:?}", is.0);
    }
    // The day's mark: no other build in Keep today.
    refused(
        &state,
        RED,
        build(&state, KEEP, "tavern"),
        town(TownCommandError::BuiltToday),
    );
}

// `travel-grail-lost-s1`: the bearer attacks the Gnolls and retreats: its Grail leaves the game.
// covers: TWN-GRB-003
#[test]
fn the_bearer_s_grail_leaves_the_game_at_its_retreat() {
    let mut state = game(1);
    assert!(carries_grail(&state, BEARER));
    step(&mut state, RED, to(BEARER, GNOLLS));
    assert!(state.battle(RED).is_some());
    step(&mut state, RED, GameCommand::Battle(BattleCommand::Retreat));
    assert!(state.battle(RED).is_none());
    assert!(state.adventure().hero(HeroId::new(BEARER)).is_none());
    assert!(!carries_grail(&state, BEARER));
    for hero in 0..u16::try_from(HEROES.len()).unwrap() {
        assert!(!carries_grail(&state, hero), "{hero}");
    }
    step(&mut state, RED, GameCommand::EndTurn);
}
