//! The specialist's map committed under `fixtures/maps/` (E12 T46; GAM-MAN-004, HER-ADV-010):
//! Red's Gelu, whose specialty turns Archers, Marksmen, Wood Elves and Grand Elves into
//! Sharpshooters, away from any town: beside Red's Orrin, whose Marksmen he takes in a meeting,
//! and north of Red's garrison, whose Grand Elves he takes in its exchange. Written by
//! [`crate::writer`]. The golden replay `specialist-upgrades-s1` plays it
//! (`crates/h3-cli/tests/adventure_replays.rs`). The tests check that the committed file reads to
//! the map written here and imports as written, and play the replay's day, each upgrade at the
//! wiki's prices (Gelu's page). They rewrite the file when `H3_WRITE_FIXTURES` is set (a change
//! invalidates the replays that name the map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::garrisons_bonuses::{GARRISONS, army, creature, garrison};
use super::play::{FAITHFUL, check_specialist};
use super::sea_map::hero;
use crate::model::RawMap;
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{AdventureCommand, ArmyCommand, ArmyRef, ArmySlot, Pos};
use h3_contracts::{ArmyStack, HeroId, PlayerId};
use h3_game::{
    Actor, Answer, GameCommand, GameCommandError, GameEvent, GameState, Manage, ManageError, apply,
    legal_management,
};

/// The committed file's name.
const NAME: &str = "e12-specialist-36.h3m";

/// The creatures' ids of the map (`CRTRAITS.TXT` order).
const PIKEMAN: u16 = 0;
const ARCHER: u16 = 2;
const MARKSMAN: u16 = 3;
const SWORDSMAN: u16 = 6;
const WOOD_ELF: u16 = 18;
const GRAND_ELF: u16 = 19;
const SHARPSHOOTER: u16 = 137;

/// Gelu's hero type and his class, the Ranger.
const GELU: (u8, u8) = (148, 2);

/// The heroes' tiles, by hero id: Red's Gelu and Orrin, Blue's Adela far away.
const HEROES: [(u8, u8); 3] = [(4, 4), (6, 4), (30, 30)];
/// Red's garrison's position; its entrance is one column west.
const GARRISON: (u8, u8) = (6, 8);

/// The map: SoD, 36 × 36 of grass, no underground, no towns, both players a human's or the
/// computer's: Gelu with ten Archers, four Wood Elves and three Pikemen, Orrin with five Marksmen
/// and two Swordsmen, Adela with her type's army; Red's removable garrison with six Grand Elves.
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for player in &mut players[..2] {
        *player = Some(w::Player {
            human: true,
            computer: true,
            towns: 1,
        });
    }
    let [gelu_tile, orrin_tile, adela_tile] = HEROES;
    let gelu = w::Hero {
        class: GELU.1,
        army: Some(army(&[(ARCHER, 10), (WOOD_ELF, 4), (PIKEMAN, 3)])),
        ..hero(gelu_tile, 0, GELU.0)
    };
    let orrin = w::Hero {
        army: Some(army(&[(MARKSMAN, 5), (SWORDSMAN, 2)])),
        ..hero(orrin_tile, 0, 0)
    };
    let mut objects = [gelu, orrin, hero(adela_tile, 1, 9)]
        .map(w::MapObject::Hero)
        .to_vec();
    let elves = [(GRAND_ELF, 6)];
    objects.push(garrison(GARRISON, GARRISONS[0], Some(0), &elves, true));
    w::Map {
        name: "Specialist".into(),
        description: "E12 T46: a specialist's upgrades away from a town".into(),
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

/// The committed file, checked to read to the map written here (rewritten first when
/// `H3_WRITE_FIXTURES` is set).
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

fn at((x, y): (u8, u8)) -> Pos {
    Pos::new(x.into(), y.into(), 0)
}

const RED: PlayerId = PlayerId::new(0);
const GELU_HERO: HeroId = HeroId::new(0);
const ORRIN: HeroId = HeroId::new(1);

fn stack(slot: u8, code: u16, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature: creature(code),
        count,
    }
}

/// The new game: the import's Gelu a specialist of the AB pack.
fn game() -> GameState {
    let setup = import(&committed(), &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let gelu = FAITHFUL.core().hero_type_by_key("ab:gelu");
    assert!(gelu.is_some() && setup.heroes[0].hero_type == gelu);
    assert_eq!(
        setup.heroes.iter().map(|h| h.pos).collect::<Vec<_>>(),
        HEROES.map(at)
    );
    GameState::new(&FAITHFUL, &setup, 1).unwrap()
}

/// Red's `command`, applied; its events.
fn step(state: &mut GameState, command: &GameCommand) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let actor = Actor::Player(RED);
    let result = apply(state, &FAITHFUL, actor, command.clone(), &mut events);
    assert_eq!(result, Ok(()), "{command:?}");
    events
}

fn upgrade(hero: HeroId, slot: u8) -> Manage {
    Manage::Upgrade {
        hero,
        slot,
        target: creature(SHARPSHOOTER),
    }
}

/// The slots of Gelu's stacks red may upgrade now, as listed.
fn listed(state: &GameState) -> Vec<u8> {
    legal_management(state, &FAITHFUL, Actor::Player(RED), GELU_HERO)
        .into_iter()
        .filter_map(|command| match command {
            Manage::Upgrade { slot, .. } => Some(slot),
            _ => None,
        })
        .collect()
}

fn army_of(state: &GameState, hero: HeroId) -> Vec<ArmyStack> {
    state.adventure().hero(hero).unwrap().army.clone()
}

fn gold(state: &GameState) -> u32 {
    let kinds = FAITHFUL.core().resources();
    let gold = kinds.iter().position(|r| r.key.as_str() == "base:gold");
    state.treasury(RED).unwrap()[gold.unwrap()]
}

/// The stack of Gelu's `slot` upgraded for `price` gold, by the random games' oracle too
/// ([`check_specialist`]).
fn upgraded(state: &mut GameState, slot: u8, price: u32) {
    let before = state.clone();
    let events = step(state, &GameCommand::Manage(upgrade(GELU_HERO, slot)));
    assert_eq!(gold(&before) - gold(state), price, "slot {slot}");
    let made = (GELU_HERO, slot, creature(SHARPSHOOTER));
    check_specialist(&FAITHFUL, (&before, state), RED, made, &events).unwrap();
}

// `specialist-upgrades-s1`: Gelu's upgrades alone, in a meeting and in a garrison's exchange.
// covers: GAM-MAN-004, HER-ADV-010
#[test]
fn gelu_makes_sharpshooters_alone_in_a_meeting_and_in_an_exchange() {
    let mut state = game();
    let walk = |path: &[(u8, u8)]| {
        GameCommand::Adventure(AdventureCommand::MoveHero {
            hero: GELU_HERO,
            path: path.iter().copied().map(at).collect(),
        })
    };
    let carry = |from: (ArmyRef, u8), to: (ArmyRef, u8)| {
        let slot = |(army, slot)| ArmySlot { army, slot };
        GameCommand::Manage(Manage::Army(ArmyCommand::Move {
            from: slot(from),
            to: slot(to),
        }))
    };
    let (gelu, orrin) = (ArmyRef::Hero(GELU_HERO), ArmyRef::Hero(ORRIN));
    let close = GameCommand::Answer(Answer::Close);
    // Alone: the Archers at 300 gold each and the Wood Elves at 200; the Pikemen never.
    assert_eq!(listed(&state), [0, 1]);
    upgraded(&mut state, 0, 3_000);
    upgraded(&mut state, 1, 800);
    assert_eq!(listed(&state), []);
    // The meeting: Orrin has no such specialty, his Marksmen are Gelu's first, at 250 each.
    step(&mut state, &walk(&[(5, 4), (6, 4)]));
    assert_eq!(state.meeting(RED), Some([GELU_HERO, ORRIN]));
    let (mut probe, mut events) = (state.clone(), Vec::new());
    let marksmen = GameCommand::Manage(upgrade(ORRIN, 0));
    assert_eq!(
        apply(
            &mut probe,
            &FAITHFUL,
            Actor::Player(RED),
            marksmen,
            &mut events
        ),
        Err(GameCommandError::Manage(ManageError::NoUpgrade))
    );
    step(&mut state, &carry((orrin, 0), (gelu, 3)));
    upgraded(&mut state, 3, 1_250);
    step(&mut state, &carry((gelu, 3), (orrin, 0)));
    step(&mut state, &close);
    assert_eq!(
        army_of(&state, ORRIN),
        [stack(0, SHARPSHOOTER, 5), stack(1, SWORDSMAN, 2)]
    );
    // The garrison's Grand Elves at 175 each, once they are his.
    step(&mut state, &walk(&[(5, 5), (5, 6), (5, 7), (5, 8)]));
    assert!(state.exchange(RED).is_some());
    assert_eq!(listed(&state), []);
    step(&mut state, &carry((ArmyRef::MapGarrison, 0), (gelu, 4)));
    upgraded(&mut state, 4, 1_050);
    step(&mut state, &close);
    assert_eq!(
        army_of(&state, GELU_HERO),
        [
            stack(0, SHARPSHOOTER, 10),
            stack(1, SHARPSHOOTER, 4),
            stack(2, PIKEMAN, 3),
            stack(4, SHARPSHOOTER, 6),
        ]
    );
    step(&mut state, &GameCommand::EndTurn);
}
