//! The quests map committed under `fixtures/maps/` (E12 T19; E12's increment 2 design note §28,
//! §31): the writer's Seer's Huts and Quest Guard, each mission kind and each reward kind, typed by
//! the import (ADV-QST-012) with its defeat missions' targets (ADV-QST-009). On the map Red's
//! Orrin finds a hut asking for the Centaur's Axe, picks the axe up, declines and then completes
//! it; he beats a Gnoll that another hut asks him to defeat and completes that one too; Red's
//! Valeska passes the Quest Guard on the only road through a wall of rock (ADV-QST-004 to -008).
//! Written by [`crate::writer`] (its quests and laid-out rewards, as the generator writes a Seer);
//! the golden replays `quests-hut-s1`, `quests-monster-s1` and `quests-guard-s1` play it
//! (`crates/h3-cli/tests/adventure_replays.rs`). The test checks that the committed file reads to
//! the map written here, imports every quest as written, and plays the hut's and the guard's
//! commands with their events. It rewrites the file when `H3_WRITE_FIXTURES` is set (a change
//! invalidates the replays that name the map by content hash, ADV-Q2).

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::play::FAITHFUL;
use super::sea_map::hero;
use crate::import::codes;
use crate::model::{Mission, RawMap, Reward, Stack};
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{AdventureCommand, AdventureEvent, AdventureEventKind, Holds, Pos, QuestText};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{Actor, Answer, Consent, GameCommand, GameEvent, GameState, apply};

/// The committed file's name.
const NAME: &str = "e12-quests-36.h3m";

/// The game's `Objects.txt` lines: the Seer's Hut's first look (its anchor's west neighbour
/// blocked and entered), the Quest Guard (its anchor blocked and visited), the Centaur's Axe and a
/// Gnoll.
const SEER: &str = "AVXseer0.def 101111111111111111111111111111111111111111111111 \
                    010000000000000000000000000000000000000000000000 111111111 011111111 \
                    83 0 0 0";
const GUARD: &str = "avxbor80.def 011111111111111111111111111111111111111111111111 \
                     100000000000000000000000000000000000000000000000 111111111 011111111 \
                     215 0 0 0";
const AXE: &str = "AVA0007.def 011111111111111111111111111111111111111111111111 \
                   100000000000000000000000000000000000000000000000 111111111 000000001 5 7 4 0";
const GNOLLS: &str = "AVWgnll0.def 011111111111111111111111111111111111111111111111 \
                      100000000000000000000000000000000000000000000000 111111111 000000001 \
                      54 98 2 0";

/// The heroes' tiles, owners and types by hero id (the map's order): Red's Orrin and Valeska,
/// Blue's Adela.
const HEROES: [((u8, u8), u8, u8); 3] = [((8, 10), 0, 0), ((16, 20), 0, 1), ((30, 30), 1, 9)];
/// The Centaur's Axe's tile, its code.
const AXE_TILE: (u8, u8) = (10, 13);
const AXE_CODE: u16 = 7;
/// The Gnoll's tile.
const GNOLL: (u8, u8) = (8, 14);
/// The Quest Guard's tile, in the one gap of the wall of rock down column 20.
const GUARD_TILE: (u8, u8) = (20, 20);
/// The rock's column.
const WALL: u8 = 20;
/// Written identifiers (an object's index in the written list plus one): Adela's, the Gnoll's.
const ADELA_ID: u32 = 3;
const GNOLL_ID: u32 = 5;

/// The huts' anchors (each entered on its west neighbour), missions and rewards: the axe's, the
/// Gnoll's, then one of each other mission and reward kind on row 6.
fn huts() -> Vec<((u8, u8), Mission, Reward)> {
    let pikemen = |count| Stack { creature: 0, count };
    vec![
        (
            (13, 10),
            Mission::Artifacts(vec![AXE_CODE]),
            Reward::Experience(1_000),
        ),
        (
            (5, 11),
            Mission::KillCreature(GNOLL_ID),
            Reward::Resource {
                resource: 6,
                amount: 2_000,
            },
        ),
        ((6, 6), Mission::Level(2), Reward::Nothing),
        (
            (9, 6),
            Mission::PrimarySkills([1, 1, 0, 0]),
            Reward::Mana(10),
        ),
        ((12, 6), Mission::KillHero(ADELA_ID), Reward::Morale(1)),
        ((15, 6), Mission::Army(vec![pikemen(5)]), Reward::Luck(1)),
        (
            (18, 6),
            Mission::Resources([0, 0, 0, 0, 0, 0, 500]),
            Reward::PrimarySkill {
                skill: 0,
                amount: 2,
            },
        ),
        (
            (21, 6),
            Mission::Hero(0),
            Reward::SecondarySkill { skill: 7, level: 1 },
        ),
        ((24, 6), Mission::Player(0), Reward::Artifact(8)),
        ((27, 6), Mission::Level(1), Reward::Spell(10)),
        ((30, 6), Mission::Level(1), Reward::Creatures(pikemen(10))),
    ]
}

/// The map: SoD, 36 × 36 of grass with a wall of rock down column 20 but for the guard's tile, no
/// underground, no towns.
///
/// - Red (human) and Blue (human), each without a town.
/// - Red's Orrin (hero 0) on (8, 10), Valeska (hero 1) on (16, 20) west of the wall; Blue's Adela
///   (hero 2) on (30, 30) east of it. Each hero its type's own army.
/// - The Centaur's Axe on (10, 13); a savage Gnoll that never flees on (8, 14).
/// - The Seer's Huts of [`huts`]; the Quest Guard on (20, 20) asks for a hero of Red's.
fn written() -> (w::Map, w::Extras, w::Layout) {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for player in &mut players[..2] {
        *player = Some(w::Player {
            human: true,
            computer: true,
            towns: 1,
        });
    }
    let mut objects: Vec<w::MapObject> = (HEROES.iter())
        .map(|&(tile, owner, hero_type)| w::MapObject::Hero(hero(tile, owner, hero_type)))
        .collect();
    objects.push(w::MapObject::Reward(w::RewardObject {
        tile: AXE_TILE,
        template: w::ObjectTemplate::from_objects_txt(AXE).unwrap(),
        body: w::RewardBody::Artifact(None),
    }));
    objects.push(w::MapObject::Monster(w::Monster {
        tile: GNOLL,
        template: w::ObjectTemplate::from_objects_txt(GNOLLS).unwrap(),
        count: 1,
        disposition: 4,
        never_flees: true,
        fixed_count: true,
        treasure: None,
    }));
    let map = w::Map {
        name: "Quests".into(),
        description: "E12 T19: Seer's Huts and a Quest Guard".into(),
        size: 36,
        terrain: w::Terrain::Grass,
        patches: vec![
            w::Patch {
                terrain: w::Terrain::Rock,
                from: (WALL, 0),
                to: (WALL, GUARD_TILE.1 - 1),
            },
            w::Patch {
                terrain: w::Terrain::Rock,
                from: (WALL, GUARD_TILE.1 + 1),
                to: (WALL, 35),
            },
        ],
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
    };
    let seer = w::ObjectTemplate::from_objects_txt(SEER).unwrap();
    let mut extras = w::Extras::default();
    let mut layout = w::Layout::default();
    for (index, (tile, mission, reward)) in huts().into_iter().enumerate() {
        extras.objects.push(w::AnyObject {
            level: 0,
            tile,
            template: seer.clone(),
            owner: None,
        });
        extras.quests.insert(index, mission);
        layout.rewards.insert(index, reward);
    }
    extras.objects.push(w::AnyObject {
        level: 0,
        tile: GUARD_TILE,
        template: w::ObjectTemplate::from_objects_txt(GUARD).unwrap(),
        owner: None,
    });
    extras.quests.insert(huts().len(), Mission::Player(0));
    (map, extras, layout)
}

fn at((x, y): (u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), 0)
}

fn committed() -> RawMap {
    let (map, extras, layout) = written();
    let bytes = w::write_laid_out(&map, &extras, &layout, w::Format::Sod).unwrap();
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

// covers: ADV-QST-009, ADV-QST-012
#[test]
fn the_quests_map_is_committed_as_written_and_imports_every_quest() {
    let rules = &*FAITHFUL;
    let (core, part) = (rules.core(), rules.adventure());
    let setup = import(&committed(), rules).unwrap();
    setup.validate(rules).unwrap();
    // The static map: the axe, the Gnoll, the huts, the guard.
    let objects = &setup.map.objects;
    assert_eq!(objects.len(), 2 + huts().len() + 1);
    let key = |index: usize| {
        let ty = objects[index].object_type.and_then(|t| part.object_type(t));
        ty.map(|ty| ty.key.as_str())
    };
    let gnoll = 1;
    assert!(objects[gnoll].monster.is_some());
    let mut missions = BTreeMap::new();
    let mut rewards = Vec::new();
    for (place, (tile, _, _)) in huts().into_iter().enumerate() {
        let object = &objects[2 + place];
        assert_eq!(
            (key(2 + place), object.anchor),
            (Some("base:seer_hut"), at(tile))
        );
        let Holds::Quest(quest) = &object.holds else {
            panic!("hut {place}: {:?}", object.holds)
        };
        let kind = format!("{:?}", std::mem::discriminant(&quest.mission));
        missions.entry(kind).or_insert(place);
        rewards.push(quest.reward.as_ref().map(|r| r.parts()));
    }
    // Every mission kind (three level missions), every reward kind as one part but nothing's
    // (the third hut's).
    assert_eq!(missions.len(), 9);
    let mut expected = vec![Some(1); huts().len()];
    expected[2] = None;
    assert_eq!(rewards, expected);
    // The defeat missions' targets: the Gnoll's object and Adela (hero 2).
    let quest = |place: usize| match &objects[2 + place].holds {
        Holds::Quest(quest) => quest.mission.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        quest(1),
        h3_adventure::Mission::DefeatMonster(Some(u32::try_from(gnoll).unwrap()))
    );
    assert_eq!(
        quest(4),
        h3_adventure::Mission::DefeatHero(Some(HeroId::new(2)))
    );
    // The guard, asking for a hero of Red's; the axe banned from the random draws.
    let guard = objects.last().unwrap();
    assert_eq!(
        (key(objects.len() - 1), guard.anchor),
        (Some("base:quest_guard"), at(GUARD_TILE))
    );
    let Holds::Quest(asked) = &guard.holds else {
        panic!("the guard: {:?}", guard.holds)
    };
    assert_eq!(
        asked.mission,
        h3_adventure::Mission::Player(PlayerId::new(0))
    );
    let axe = core.artifact_by_key(codes::ARTIFACTS[usize::from(AXE_CODE)]);
    assert!(setup.banned_artifacts.contains(&axe.unwrap()));
    GameState::new(rules, &setup, 1).unwrap();
}

/// `player` moves `hero` along `path`: the events.
fn moved(state: &mut GameState, player: u8, hero: u16, path: &[(u8, u8)]) -> Vec<GameEvent> {
    let command = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: path.iter().map(|&tile| at(tile)).collect(),
    });
    played(state, player, command)
}

fn played(state: &mut GameState, player: u8, command: GameCommand) -> Vec<GameEvent> {
    let mut events = Vec::new();
    let actor = Actor::Player(PlayerId::new(player));
    apply(state, &FAITHFUL, actor, command, &mut events).unwrap();
    events
}

fn answered(state: &mut GameState, player: u8, consent: Consent) -> Vec<GameEvent> {
    played(state, player, GameCommand::Answer(Answer::Offer(consent)))
}

/// What the quest objects told in `events`: (hero, anchor, what), and whether a question opened.
fn shown(events: &[GameEvent]) -> (Vec<(HeroId, Pos, Option<QuestText>)>, bool) {
    let told = (events.iter())
        .filter_map(|event| match *event {
            GameEvent::Adventure(AdventureEvent {
                kind:
                    AdventureEventKind::QuestShown {
                        hero,
                        anchor,
                        shown,
                        ..
                    },
                ..
            }) => Some((hero, anchor, Some(shown))),
            GameEvent::Adventure(AdventureEvent {
                kind: AdventureEventKind::QuestCompleted { hero, anchor, .. },
                ..
            }) => Some((hero, anchor, None)),
            _ => None,
        })
        .collect();
    let asked = (events.iter()).any(|e| matches!(e, GameEvent::OfferOpened { .. }));
    (told, asked)
}

// covers: ADV-QST-004, ADV-QST-007
#[test]
fn the_replays_propose_refuse_and_complete_a_hut_and_pass_the_guard() {
    let rules = &*FAITHFUL;
    let setup = import(&committed(), rules).unwrap();
    let mut state = GameState::new(rules, &setup, 1).unwrap();
    let (orrin, valeska) = (HeroId::new(0), HeroId::new(1));
    let hut = at(huts()[0].0);
    // `quests-hut-s1`: Orrin's first visit tells the proposal and asks nothing (no axe).
    let events = moved(&mut state, 0, 0, &[(9, 10), (10, 10), (11, 10), (12, 10)]);
    assert_eq!(
        shown(&events),
        (vec![(orrin, hut, Some(QuestText::Proposal))], false)
    );
    // With the axe a visit asks at once (no text: the bit is set and the check passes);
    // declined, nothing.
    moved(&mut state, 0, 0, &[(12, 11), (11, 12), AXE_TILE]);
    let events = moved(&mut state, 0, 0, &[(11, 11), (12, 10)]);
    assert_eq!(shown(&events), (vec![], true));
    let before = state.adventure().hero(orrin).unwrap().clone();
    assert_eq!(
        shown(&answered(&mut state, 0, Consent::Decline)),
        (vec![], false)
    );
    assert_eq!(state.adventure().hero(orrin).unwrap(), &before);
    // Asked again at a revisit, accepted: the completion, the axe taken, the experience given.
    let revisit = GameCommand::Adventure(AdventureCommand::Revisit { hero: orrin });
    assert_eq!(shown(&played(&mut state, 0, revisit)), (vec![], true));
    let events = answered(&mut state, 0, Consent::Accept);
    assert_eq!(shown(&events), (vec![(orrin, hut, None)], false));
    assert!(
        (events.iter()).any(|e| matches!(e, GameEvent::HeroChanged { change, .. }
            if *change == h3_game::HeroChange::GainExperience(1_000))),
        "{events:?}"
    );
    played(
        &mut state,
        0,
        GameCommand::Answer(Answer::LevelUp(h3_game::SkillOffer::First)),
    );
    // `quests-guard-s1`: Valeska, of Red's, is asked at the guard on the only road; accepted, the
    // guard leaves the map and she walks on through its gap.
    let events = moved(
        &mut state,
        0,
        1,
        &[(17, 20), (18, 20), (19, 20), GUARD_TILE],
    );
    assert_eq!(
        shown(&events),
        (
            vec![(valeska, at(GUARD_TILE), Some(QuestText::Proposal))],
            true
        )
    );
    let events = answered(&mut state, 0, Consent::Accept);
    assert_eq!(shown(&events).0, [(valeska, at(GUARD_TILE), None)]);
    assert!(
        (events.iter()).any(|e| matches!(e, GameEvent::Adventure(AdventureEvent {
            kind: AdventureEventKind::ObjectRemoved { anchor, .. }, ..
        }) if *anchor == at(GUARD_TILE))),
        "{events:?}"
    );
    moved(&mut state, 0, 1, &[GUARD_TILE, (21, 20), (22, 20)]);
    assert_eq!(state.adventure().hero(valeska).unwrap().pos, at((22, 20)));
}
