//! The sanctuaries map committed under `fixtures/maps/` (E12 T8c; E12's increment 1 design note
//! §2, §3, §13): the writer's Sanctuary (class 80) reads back without a body in SoD and RoE, and
//! since map import v36 the import types it as the base pack's `sanctuary` (a subclass past 0
//! refused, by the writer and by the import). On the map Red's walker reads a Sign and then a
//! Sanctuary (ADV-OBJ-009, -010); Blue's hero stands on the other Sanctuary, where neither Red's
//! walker nor Red's flyer may step, the flyer not even over her (ADV-OBJ-011; E12 decision 43,
//! batch MOB-1's row 7), but flies around her. Written by [`crate::writer`]; the golden
//! replays `sanctuaries-visit-s1` and `sanctuaries-flight-s1` play it
//! (`crates/h3-cli/tests/adventure_replays.rs`). The test checks that the committed file reads to
//! the map written here and imports its objects typed, and plays the replays' commands with the
//! refusals a script cannot hold. It rewrites the file when `H3_WRITE_FIXTURES` is set (a change
//! invalidates the replays that name the map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::import::{ROE, SOD};
use super::play::FAITHFUL;
use super::sea_map::{hero, plain, wearing};
use super::signs::sign;
use crate::model::{Body, RawMap};
use crate::writer as w;
use crate::{ImportError, Limits, import, read};
use h3_adventure::{
    AdventureCommand, AdventureCommandError, AdventureEvent, AdventureEventKind, Holds, Pos,
    StandError, Viewers,
};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{Actor, GameCommand, GameCommandError, GameEvent, GameState, apply};

/// The committed file's name.
const NAME: &str = "e12-sanctuaries-36.h3m";

/// The game's `Objects.txt` line of the Sanctuary (its one template): the anchor and the tile
/// west of it blocked, the anchor its entrance.
const SANCTUARY: &str = "AVXsanc0.def 001111111111111111111111111111111111111111111111 \
                         100000000000000000000000000000000000000000000000 111111111 011111111 \
                         80 0 0 0";

/// Angel Wings (`ARTRAITS.TXT` order) and its slot, the shoulders (`ArtSlots.txt` order).
const WINGS: u16 = 72;
const SHOULDERS: usize = 1;

/// The heroes' tiles by hero id (the map's order): Red's walker Orrin, Red's flyer Tyris,
/// Blue's Adela.
const HEROES: [(u8, u8); 3] = [(8, 10), (19, 10), (25, 10)];
/// The heroes' owners and types (`HOTRAITS.TXT` order), by hero id.
const HERO_TYPES: [(u8, u8); 3] = [(0, 0), (0, 6), (1, 9)];
/// The Sign's tile.
const SIGN: (u8, u8) = (10, 10);
/// The Sanctuaries' anchors, each its entrance: Red's walker reads the first, Blue's Adela
/// stands on the second.
const SANCTUARIES: [(u8, u8); 2] = [(14, 10), (22, 10)];

/// The map: SoD (or `format`'s), 36 × 36 of grass, no underground, no towns.
///
/// - Red (human) and Blue (human), each without a town.
/// - Red's Orrin (hero 0) on (8, 10), two tiles west of the Sign (10, 10); the first Sanctuary
///   at (14, 10) (it blocks (13, 10)), entered from (13, 11) below its west tile.
/// - Red's Tyris (hero 1) on (19, 10), wearing Angel Wings: west of the second Sanctuary at
///   (22, 10) (it blocks (21, 10)); Blue's Adela (hero 2) on (25, 10), three tiles east of its
///   entrance. Each hero its type's own army.
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for player in &mut players[..2] {
        *player = Some(w::Player {
            human: true,
            computer: true,
            towns: 1,
        });
    }
    let mut objects: Vec<w::MapObject> = (HEROES.iter().zip(HERO_TYPES).enumerate())
        .map(|(id, (&tile, (owner, hero_type)))| {
            let mut h = hero(tile, owner, hero_type);
            if id == 1 {
                wearing(&mut h, SHOULDERS, WINGS, Vec::new());
            }
            w::MapObject::Hero(h)
        })
        .collect();
    objects.push(sign(SIGN, "Sanctuary ahead"));
    for at in SANCTUARIES {
        objects.push(plain(SANCTUARY, at));
    }
    w::Map {
        name: "Sanctuaries".into(),
        description: "E12 T8c: a Sign and two Sanctuaries".into(),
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

fn at((x, y): (u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), 0)
}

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

// covers: ADV-OBJ-010
#[test]
fn the_sanctuaries_map_is_committed_as_written_and_imports_its_objects_typed() {
    let rules = &*FAITHFUL;
    let setup = import(&committed(), rules).unwrap();
    setup.validate(rules).unwrap();
    let heroes: Vec<(Pos, usize)> = (setup.heroes.iter())
        .map(|h| (h.pos, h.owner.index()))
        .collect();
    let expected: Vec<(Pos, usize)> = (HEROES.iter().zip(HERO_TYPES))
        .map(|(&tile, (owner, _))| (at(tile), usize::from(owner)))
        .collect();
    assert_eq!(heroes, expected);
    let part = rules.adventure();
    let placed: Vec<_> = (setup.map.objects.iter())
        .map(|o| {
            let ty = part.object_type(o.object_type.unwrap()).unwrap();
            (ty.key.as_str(), o.anchor, &o.holds)
        })
        .collect();
    let [first, second] = SANCTUARIES;
    assert_eq!(
        placed,
        [
            ("base:sign", at(SIGN), &Holds::Nothing),
            ("base:sanctuary", at(first), &Holds::Nothing),
            ("base:sanctuary", at(second), &Holds::Nothing),
        ]
    );
    GameState::new(rules, &setup, 1).unwrap();
}

// covers: ADV-OBJ-010
#[test]
fn the_writer_s_sanctuary_reads_back_and_imports_as_the_base_pack_s_sanctuary() {
    assert!(w::PLAIN_OBJECTS.contains(&w::SANCTUARY_OBJECT));
    for (format, rules) in [(w::Format::Sod, &*SOD), (w::Format::RoE, &*ROE)] {
        let raw = read(
            &w::gzip(&w::write_in(&map(), format).unwrap()),
            &Limits::default(),
        )
        .unwrap();
        for (object, anchor) in raw.objects[4..].iter().zip(SANCTUARIES) {
            assert_eq!((object.pos.x, object.pos.y), anchor, "{format:?}");
            assert_eq!(object.body, Body::None, "{format:?}");
            let t = &raw.templates[usize::try_from(object.template).unwrap()];
            assert_eq!((t.class, t.subclass), (80, 0));
            assert_eq!(t.def.as_bytes(), b"AVXsanc0.def");
            // The anchor and the tile west of it blocked, the anchor entered.
            assert_eq!((t.passable[5], t.visitable[5]), (0x3f, 0x80));
        }
        let setup = import(&raw, rules).unwrap();
        setup.validate(rules).unwrap();
        let sanctuary = rules.adventure().object_type_by_key("base:sanctuary");
        assert!(sanctuary.is_some());
        for object in &setup.map.objects[1..] {
            assert_eq!(
                (object.object_type, &object.holds),
                (sanctuary, &Holds::Nothing),
                "{format:?}"
            );
        }
        // A subclass past 0 is one the class does not define.
        let mut wrong = raw.clone();
        let index = usize::try_from(wrong.objects[4].template).unwrap();
        let mut template = wrong.templates[index].clone();
        template.subclass = 1;
        wrong.objects[4].template = u32::try_from(wrong.templates.len()).unwrap();
        wrong.templates.push(template);
        assert_eq!(import(&wrong, rules).err(), Some(ImportError::Subclass(4)));
    }
    // The writer refuses it.
    let mut map = map();
    let w::MapObject::Plain(sanctuary) = &mut map.objects[4] else {
        panic!("not the Sanctuary")
    };
    sanctuary.template.subclass = 1;
    assert_eq!(
        w::write(&map),
        Err(w::WriteError::OutOfRange {
            what: "Sanctuary subclass",
            value: 1
        })
    );
}

/// `player` moves `hero` along `path`: the events, or the refusal.
fn moved(
    state: &mut GameState,
    player: u8,
    hero: u16,
    path: &[(u8, u8)],
) -> Result<Vec<GameEvent>, GameCommandError> {
    let command = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: path.iter().map(|&tile| at(tile)).collect(),
    });
    let mut events = Vec::new();
    let actor = Actor::Player(PlayerId::new(player));
    apply(state, &FAITHFUL, actor, command, &mut events).map(|()| events)
}

/// The messages read in `events`: (object type's key, hero, anchor), each told its hero's owner
/// alone.
fn reads(state: &GameState, events: &[GameEvent]) -> Vec<(String, HeroId, Pos)> {
    let part = FAITHFUL.adventure();
    (events.iter())
        .filter_map(|event| match *event {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::MessageRead {
                        hero,
                        object_type,
                        anchor,
                    },
                seen_by,
            }) => {
                let owner = state.adventure().hero(hero).unwrap().owner;
                assert_eq!(seen_by, Viewers::NONE.with(owner));
                let key = part.object_type(object_type).unwrap().key.as_str();
                Some((key.to_owned(), hero, anchor))
            }
            _ => None,
        })
        .collect()
}

fn end_turn(state: &mut GameState, player: u8) {
    let actor = Actor::Player(PlayerId::new(player));
    apply(
        state,
        &FAITHFUL,
        actor,
        GameCommand::EndTurn,
        &mut Vec::new(),
    )
    .unwrap();
}

/// A step refused at `step` of a path, a walker's or (since E12 decision 43) a flyer's: another
/// owner's hero on a Sanctuary (ADV-OBJ-011), as a blocked tile.
fn refused(step: usize) -> Result<Vec<GameEvent>, GameCommandError> {
    Err(GameCommandError::Adventure(
        AdventureCommandError::Blocked {
            step,
            error: StandError::Blocked,
        },
    ))
}

// covers: ADV-OBJ-009, ADV-OBJ-010, ADV-OBJ-011
#[test]
fn the_replays_read_a_sign_and_a_sanctuary_and_fly_around_a_hero_on_one() {
    let setup = import(&committed(), &FAITHFUL).unwrap();
    let mut state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    let (orrin, tyris, adela) = (HeroId::new(0), HeroId::new(1), HeroId::new(2));
    let [first, second] = SANCTUARIES;
    // `sanctuaries-visit-s1`: Orrin reads the Sign, then the first Sanctuary from below its west
    // tile, and again at a revisit; nothing else happens there.
    let events = moved(&mut state, 0, 0, &[(9, 10), SIGN]).unwrap();
    assert_eq!(
        reads(&state, &events),
        [("base:sign".into(), orrin, at(SIGN))]
    );
    let events = moved(&mut state, 0, 0, &[(11, 11), (12, 11), (13, 11), first]).unwrap();
    let read = ("base:sanctuary".to_owned(), orrin, at(first));
    assert_eq!(reads(&state, &events), std::slice::from_ref(&read));
    assert_eq!(state.adventure().hero(orrin).unwrap().pos, at(first));
    let revisit = GameCommand::Adventure(AdventureCommand::Revisit { hero: orrin });
    let mut events = Vec::new();
    let red = Actor::Player(PlayerId::new(0));
    apply(&mut state, &FAITHFUL, red, revisit, &mut events).unwrap();
    assert_eq!(reads(&state, &events), [read]);
    end_turn(&mut state, 0);
    // `sanctuaries-flight-s1`: Adela steps onto the second Sanctuary from beside it.
    let events = moved(&mut state, 1, 2, &[(24, 10), (23, 10), second]).unwrap();
    let read = ("base:sanctuary".to_owned(), adela, at(second));
    assert_eq!(reads(&state, &events), [read]);
    end_turn(&mut state, 1);
    // Day 2: Red's walker may not step onto her (no battle, no meeting), from below or beside,
    // and the state is untouched.
    let walk = [
        (15, 11),
        (16, 11),
        (17, 11),
        (18, 11),
        (19, 11),
        (20, 11),
        (21, 11),
    ];
    let before = state.clone();
    let mut path = walk.to_vec();
    path.push(second);
    assert_eq!(moved(&mut state, 0, 0, &path), refused(7));
    assert!(state == before);
    // Tyris may not end a flight on her either, nor fly over her (E12 decision 43, batch MOB-1's
    // row 7): each refused as onto a blocked tile, the state untouched.
    for path in [
        &[(20, 10), (21, 10), second][..],
        &[(20, 10), (21, 10), second, (23, 10)],
    ] {
        assert_eq!(moved(&mut state, 0, 1, path), refused(2));
        assert!(state == before);
    }
    // He flies around her, over the tile her Sanctuary blocks, to the tile beyond, meeting
    // nobody (`sanctuaries-flight-s1`).
    let events = moved(&mut state, 0, 1, &[(20, 10), (21, 10), (22, 9), (23, 10)]).unwrap();
    assert!(
        !(events.iter()).any(|e| matches!(
            e,
            GameEvent::MeetingOpened { .. } | GameEvent::BattleStarted { .. }
        )),
        "{events:?}"
    );
    assert!(reads(&state, &events).is_empty());
    let adventure = state.adventure();
    assert_eq!(adventure.hero(tyris).unwrap().pos, at((23, 10)));
    assert_eq!(adventure.hero(adela).unwrap().pos, at(second));
    // Orrin walks to the tile beside her: her neighbour, not her tile.
    moved(&mut state, 0, 0, &walk).unwrap();
}
