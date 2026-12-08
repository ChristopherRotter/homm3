//! The Sign (E12 T7; ADV-OBJ-009; E12's increment 1 design note §1): the writer's Sign (class 91)
//! reads back with its text, and since map import v35 the import types it as the base pack's
//! `sign` in every format (its text stays the map's; a subclass past 0 refused); in a game a hero
//! steps onto it from beside or below, never from above, and reads it, a revisit too, its owner
//! alone told.

use h3_adventure::{AdventureCommand, AdventureEvent, AdventureEventKind, Holds, Pos, Viewers};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{Actor, GameCommand, GameEvent, GameState, apply};

use super::import::{ROE, SOD};
use super::limits;
use super::play::endless_without_towns;
use crate::model::{Body, RawMap};
use crate::writer as w;
use crate::{ImportError, import, read};

/// The Sign's anchor, its one tile, blocked and visited (`Objects.txt`'s Signs).
const SIGN: (u8, u8) = (10, 10);

/// The game's `Objects.txt` line of the grass Sign.
const LINE: &str = "AVXsndg0.def 011111111111111111111111111111111111111111111111 \
                    100000000000000000000000000000000000000000000000 111111111 001000101 91 0 0 0";

pub(super) fn sign(tile: (u8, u8), text: &str) -> w::MapObject {
    w::MapObject::Reward(w::RewardObject {
        tile,
        template: w::ObjectTemplate::from_objects_txt(LINE).unwrap(),
        body: w::RewardBody::Sign(text.into()),
    })
}

/// A 36 × 36 grass map, Red and Blue playing: Red's hero at `hero`, a Sign with a text at
/// [`SIGN`] and one without at (20, 10).
fn signs_map(hero: (u8, u8)) -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for player in &mut players[..2] {
        *player = Some(w::Player {
            human: true,
            computer: true,
            towns: 1,
        });
    }
    w::Map {
        name: "Signs".into(),
        description: "E12 T7".into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: vec![],
        roads: vec![],
        players,
        objects: vec![
            super::economy::hero(hero, 0, 1),
            sign(SIGN, "Turn back"),
            sign((20, 10), ""),
        ],
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    }
}

fn written(hero: (u8, u8), format: w::Format) -> RawMap {
    read(
        &w::gzip(&w::write_in(&signs_map(hero), format).unwrap()),
        &limits(),
    )
    .unwrap()
}

// covers: ADV-OBJ-009
#[test]
fn the_writer_s_signs_read_back_and_import_as_the_base_pack_s_sign() {
    for (format, rules) in [(w::Format::Sod, &*SOD), (w::Format::RoE, &*ROE)] {
        let raw = written((10, 11), format);
        let texts: Vec<_> = (raw.objects[1..].iter())
            .map(|o| match &o.body {
                Body::Sign(text) => text.as_bytes().to_vec(),
                other => panic!("not a sign's body: {other:?}"),
            })
            .collect();
        assert_eq!(texts, [b"Turn back".to_vec(), Vec::new()], "{format:?}");
        let setup = import(&raw, rules).unwrap();
        setup.validate(rules).unwrap();
        let sign = rules.adventure().object_type_by_key("base:sign");
        assert!(sign.is_some());
        // Both typed, nothing held: the text stays the map's.
        for object in &setup.map.objects {
            assert_eq!(
                (object.object_type, &object.holds),
                (sign, &Holds::Nothing),
                "{format:?}"
            );
        }
        // A subclass past 0 is one the class does not define.
        let mut wrong = raw.clone();
        let index = usize::try_from(wrong.objects[1].template).unwrap();
        let mut template = wrong.templates[index].clone();
        assert_eq!((template.class, template.subclass), (91, 0));
        template.subclass = 1;
        wrong.objects[1].template = u32::try_from(wrong.templates.len()).unwrap();
        wrong.templates.push(template);
        assert_eq!(import(&wrong, rules).err(), Some(ImportError::Subclass(1)));
    }
}

/// Red's hero (the map's only one) moves along `path`: the events, or `None` when refused.
fn moved(state: &mut GameState, path: Vec<Pos>) -> Option<Vec<GameEvent>> {
    let hero = state.adventure().heroes()[0].id;
    let command = GameCommand::Adventure(AdventureCommand::MoveHero { hero, path });
    let mut events = Vec::new();
    let red = Actor::Player(PlayerId::new(0));
    apply(state, &SOD, red, command, &mut events)
        .ok()
        .map(|_| events)
}

/// The messages read in `events`: (hero, anchor, its audience is red alone).
fn reads(state: &GameState, events: &[GameEvent]) -> Vec<(HeroId, Pos, bool)> {
    let sign = SOD.adventure().object_type_by_key("base:sign").unwrap();
    let red = PlayerId::new(0);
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
                assert_eq!(object_type, sign);
                let alone = seen_by == Viewers::NONE.with(red);
                Some((
                    hero,
                    anchor,
                    alone && state.adventure().hero(hero).is_some(),
                ))
            }
            _ => None,
        })
        .collect()
}

// covers: ADV-OBJ-009
#[test]
fn a_hero_reads_a_sign_from_beside_or_below_never_from_above_and_again_at_a_revisit() {
    let at = Pos::new(u16::from(SIGN.0), u16::from(SIGN.1), 0);
    for (from, enters) in [
        ((9, 10), true),
        ((11, 11), true),
        ((10, 11), true),
        ((9, 9), false),
        ((10, 9), false),
        ((11, 9), false),
    ] {
        let setup = import(&written(from, w::Format::Sod), &SOD).unwrap();
        let mut state = endless_without_towns(GameState::new(&SOD, &setup, 1).unwrap());
        let Some(events) = moved(&mut state, vec![at]) else {
            assert!(!enters, "refused from {from:?}");
            continue;
        };
        assert!(enters, "entered from above, from {from:?}");
        let hero = state.adventure().heroes()[0].id;
        assert_eq!(reads(&state, &events), [(hero, at, true)], "from {from:?}");
        assert_eq!(state.adventure().hero(hero).unwrap().pos, at);
        assert!(!state.adventure().is_removed(0));
        // A revisit reads it again.
        let revisit = GameCommand::Adventure(AdventureCommand::Revisit { hero });
        let mut events = Vec::new();
        let red = Actor::Player(PlayerId::new(0));
        apply(&mut state, &SOD, red, revisit, &mut events).unwrap();
        assert_eq!(reads(&state, &events), [(hero, at, true)]);
    }
}
