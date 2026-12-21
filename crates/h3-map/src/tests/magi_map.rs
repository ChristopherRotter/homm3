//! The magi map committed under `fixtures/maps/` (E12 T27b; E12's increment 3 design note §37 to
//! §40, §49): the writer's Eyes of the Magi on both levels, a Hut of the Magi and a Cover of
//! Darkness, typed by the import (ADV-INF-012), with three teams: Red and Blue allied, Tan, Green.
//! On the map Red's Orrin reads the Eye near his start (ADV-INF-001), visits the Hut, which
//! reveals the disk around every Eye of both levels for his team, Blue's too (ADV-INF-002), and
//! on day 2 visits the Cover, after Tan's Rashka has walked away from Blue's Adela: Tan loses the
//! disk and with it the sight of Adela (ADV-INF-003, the views of §40). Since E12 T34c (§42 to
//! §48) three of the heroes are casters, each with a Spell Book, its spells and Expert in their
//! school: Tan's Rashka casts Visions (his level told, Adela and a pack of Gnolls shown whole,
//! ADV-INF-004 to -007), Blue's Adela Disguise (her army shown disguised to Tan and, under
//! `ADV-QUIRK-83`, to Red, ADV-INF-008), Green's Alamar View Earth and View Air over the piles, a
//! mine, an artifact, a Spell Scroll and the Magic Plains Green has not explored (ADV-INF-010,
//! -011). Written by [`crate::writer`]; the golden replays `magi-eye-s1`, `magi-hut-s1`,
//! `magi-cover-s1`, `magi-visions-s1`, `magi-disguise-s1` and `magi-world-s1` play it
//! (`crates/h3-cli/tests/adventure_replays.rs`). The test checks that the committed file reads to
//! the map written here, imports the kinds where they are written, and plays the replays'
//! commands with their events and views. It rewrites the file when `H3_WRITE_FIXTURES` is set (a
//! change invalidates the replays that name the map by content hash, ADV-Q2).

use std::path::PathBuf;

use super::play::FAITHFUL;
use super::sea_map::hero;
use crate::model::RawMap;
use crate::writer as w;
use crate::{Limits, import, read};
use h3_adventure::{
    AdventureCommand, AdventureEvent, AdventureEventKind, AdventureSpell, GlanceAnswer,
    MonsterGlance, ObjectTypeId, Pos, SightKind, Viewers, WorldSight,
};
use h3_content::{ResourceId, SpellId};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{
    Actor, GameCommand, GameEvent, GameState, HeroQuickView, QUICK_TOP, Viewer, apply,
    monster_glance, observe, reveal, shown_stacks,
};

/// The committed file's name.
const NAME: &str = "e12-magi-36.h3m";

/// The map's side.
const SIDE: u8 = 36;

/// The game's `Objects.txt` lines: the Eye of the Magi (its anchor blocked and entered, not from
/// above), the Hut of the Magi and the Cover of Darkness (each entered on its anchor's west
/// neighbour, which its mask blocks).
const EYE: &str = "AVXeyem0.def 011111111111111111111111111111111111111111111111 \
                   100000000000000000000000000000000000000000000000 111111111 011111111 \
                   27 0 0 0";
const HUT: &str = "AVXhutm0.def 101111111111111111111111111111111111111111111111 \
                   010000000000000000000000000000000000000000000000 111111111 011111111 \
                   37 0 0 0";
const COVER: &str = "AVXcovr0.def 001111111111111111111111111111111111111111111111 \
                     010000000000000000000000000000000000000000000000 111111111 011111111 \
                     15 0 0 0";

/// The world views' and Visions' targets' lines (E12 T34c): Gnolls (54.98), the gold and wood
/// piles (79.6, 79.0), a grass sawmill (53.0, entered on its anchor's west neighbour), the
/// Centaur's Axe (5.7), a Spell Scroll (93) and SoD's Magic Plains (230, its picture over the two
/// columns left of its anchor and the two rows above).
mod lines {
    pub(super) const GNOLLS: &str = "AVWgnll0.def \
        011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 54 98 2 0";
    pub(super) const GOLD: &str = "AVTgold0.def \
        011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 79 6 5 0";
    pub(super) const WOOD: &str = "AVTwood0.def \
        011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 79 0 5 0";
    pub(super) const SAWMILL: &str = "AVMsawg0.def \
        000011110011111111111111111111111111111111111111 \
        010000000000000000000000000000000000000000000000 111111111 000010100 53 0 0 0";
    pub(super) const AXE: &str = "AVA0007.def \
        011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 5 7 4 0";
    pub(super) const SCROLL: &str = "AVA0001.def \
        011111111111111111111111111111111111111111111111 \
        100000000000000000000000000000000000000000000000 111111111 000000001 93 0 4 0";
    pub(super) const MAGIC_PLAINS: &str = "AVXmp5.def \
        111111111111111111111111111111111111111111111111 \
        000000000000000000000000000000000000000000000000 111111111 011111111 230 0 0 1";
}

/// The teams: Red and Blue the first, Tan the second, Green and the colours nobody plays the
/// third.
const TEAMS: w::Teams = w::Teams {
    count: 3,
    of_player: [0, 0, 1, 2, 2, 2, 2, 2],
};

/// The players by colour: Red, Blue, Tan, Green.
const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const TAN: PlayerId = PlayerId::new(2);
const GREEN: PlayerId = PlayerId::new(3);

/// The heroes' tiles, owners and types by hero id (the map's order): Red's Orrin, Blue's Adela,
/// Tan's Rashka (four tiles east of Adela: each sees the other at the start), Green's Alamar.
const HEROES: [((u8, u8), u8, u8); 4] = [
    ((4, 4), 0, 0),
    ((14, 12), 1, 9),
    ((18, 12), 2, 49),
    ((30, 24), 3, 88),
];
/// The Hut's anchor; its entrance is the tile west of it.
const HUT_TILE: (u8, u8) = (8, 4);
/// The Cover's anchor; its entrance is the tile west of it.
const COVER_TILE: (u8, u8) = (8, 2);
/// The Eyes' entrances (their anchors) by level, in the map's order: two on the surface (one
/// inside Orrin's start disk), one underground.
const EYES: [(u8, u8, u8); 3] = [(4, 8, 0), (30, 30, 0), (20, 8, 1)];
/// The Hut's radius around each Eye, the Cover's around its entrance (the base pack's), a hero's
/// scouting radius without Scouting (ADV-FOG-001; none of the four heroes has the skill).
const HUT_RADIUS: u32 = 10;
const COVER_RADIUS: u32 = 20;
const SCOUTING: u32 = 5;

/// The four information spells' codes (the original's, the core's order) and the mastery the
/// casters cast them at.
const VISIONS: u16 = 2;
const VIEW_EARTH: u16 = 3;
const DISGUISE: u16 = 4;
const VIEW_AIR: u16 = 5;
const EXPERT: u8 = 3;
/// Skill codes (`SSTRAITS.TXT` order): Air Magic, Earth Magic.
const AIR_MAGIC: u8 = 15;
const EARTH_MAGIC: u8 = 17;
/// The Spell Book's code and its worn position (`ArtSlots.txt` order).
const SPELL_BOOK: u16 = 0;
const BOOK: usize = 17;
/// Rashka's primary skills: his type's, but Power 2, so that his Expert Visions reaches 3 × 2
/// tiles (ADV-INF-005: dx² + dy² below 36), Adela's four tiles west and the Gnolls' (3, 4) away.
const RASHKA_PRIMARY: [u8; 4] = [2, 2, 2, 1];

/// The Gnolls' tile, inside Rashka's start disk and Visions' reach, off every replay's path
/// (their guarded tiles too), and their count.
const GNOLLS_TILE: (u8, u8) = (21, 16);
const GNOLLS: u16 = 20;
/// The world views' targets on the surface, none of them in Green's sight but [`SEEN_GOLD`]: a
/// gold pile, Blue's sawmill (its anchor; entered on (23, 4)), the Centaur's Axe, a Spell Scroll
/// and the Magic Plains (its anchor); a wood pile underground.
const GOLD_TILE: (u8, u8) = (12, 28);
const SEEN_GOLD: (u8, u8) = (28, 22);
const SAWMILL_TILE: (u8, u8) = (24, 4);
const AXE_TILE: (u8, u8) = (16, 30);
const SCROLL_TILE: (u8, u8) = (18, 30);
const PLAINS_TILE: (u8, u8) = (8, 32);
const WOOD_UNDER: (u8, u8) = (10, 20);

/// A caster: `hero` with the Spell Book, `spells` (the original's codes) and Expert in `school`,
/// its only skill (none of the four types gains Scouting so).
fn caster(mut hero: w::Hero, spells: &[u16], school: u8) -> w::Hero {
    let mut worn = [None; w::ARTIFACT_SLOTS];
    worn[BOOK] = Some(SPELL_BOOK);
    hero.artifacts = Some(w::HeroArtifacts {
        worn,
        backpack: Vec::new(),
    });
    let mut bits = [0; 9];
    for &spell in spells {
        bits[usize::from(spell / 8)] |= 1 << (spell % 8);
    }
    hero.spells = Some(bits);
    hero.skills = Some(vec![(school, EXPERT)]);
    hero
}

/// The heroes of [`HEROES`], each with its type's army: Orrin as his type has him; Adela casting
/// Disguise by Air Magic, Rashka Visions by Earth Magic at [`RASHKA_PRIMARY`], Alamar View Earth
/// and View Air by both schools.
fn heroes() -> Vec<w::MapObject> {
    let [orrin, adela, rashka, alamar] =
        HEROES.map(|(tile, owner, hero_type)| hero(tile, owner, hero_type));
    let adela = caster(adela, &[DISGUISE], AIR_MAGIC);
    let mut rashka = caster(rashka, &[VISIONS], EARTH_MAGIC);
    rashka.primary = Some(RASHKA_PRIMARY);
    let mut alamar = caster(alamar, &[VIEW_EARTH, VIEW_AIR], EARTH_MAGIC);
    alamar.skills = Some(vec![(EARTH_MAGIC, EXPERT), (AIR_MAGIC, EXPERT)]);
    [orrin, adela, rashka, alamar]
        .into_iter()
        .map(w::MapObject::Hero)
        .collect()
}

/// The Gnolls and the world views' targets on the surface, in the map's order.
fn targets() -> Vec<w::MapObject> {
    let template = |line| w::ObjectTemplate::from_objects_txt(line).unwrap();
    let pile = |tile, line, amount| {
        w::MapObject::Pile(w::Pile {
            tile,
            template: template(line),
            amount,
            guards: None,
        })
    };
    let reward = |tile, line, body| {
        w::MapObject::Reward(w::RewardObject {
            tile,
            template: template(line),
            body,
        })
    };
    vec![
        w::MapObject::Monster(w::Monster {
            tile: GNOLLS_TILE,
            template: template(lines::GNOLLS),
            count: GNOLLS,
            disposition: 4,
            never_flees: true,
            fixed_count: true,
            treasure: None,
        }),
        pile(GOLD_TILE, lines::GOLD, 500),
        pile(SEEN_GOLD, lines::GOLD, 500),
        w::MapObject::Owned(w::OwnedObject {
            tile: SAWMILL_TILE,
            template: template(lines::SAWMILL),
            body: w::OwnedBody::Owner(Some(1)),
        }),
        reward(AXE_TILE, lines::AXE, w::RewardBody::Artifact(None)),
        reward(
            SCROLL_TILE,
            lines::SCROLL,
            w::RewardBody::Scroll {
                message: None,
                spell: 15,
            },
        ),
        w::MapObject::Ground(w::Ground {
            tile: PLAINS_TILE,
            template: template(lines::MAGIC_PLAINS),
        }),
    ]
}

/// The map: SoD, 36 × 36 of grass over an underground of subterranean ground, no towns.
///
/// - Red and Blue (team 0), Tan (team 1) and Green (team 2), all human, each without a town.
/// - The heroes of [`heroes`].
/// - The Hut of the Magi on (8, 4) and the Cover of Darkness on (8, 2), entered on (7, 4) and
///   (7, 2); the Eyes of the Magi of [`EYES`].
/// - The [`targets`] (since E12 T34c) and a wood pile underground on [`WOOD_UNDER`].
fn map() -> w::Map {
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    for player in &mut players[..4] {
        *player = Some(w::Player {
            human: true,
            computer: true,
            towns: 1,
        });
    }
    let plain = |tile, line| {
        w::MapObject::Plain(w::Plain {
            tile,
            template: w::ObjectTemplate::from_objects_txt(line).unwrap(),
        })
    };
    let mut objects = heroes();
    objects.push(plain(HUT_TILE, HUT));
    objects.push(plain(COVER_TILE, COVER));
    let eyes = |level| {
        (EYES.iter())
            .filter(move |&&(_, _, l)| l == level)
            .map(|&(x, y, _)| plain((x, y), EYE))
    };
    objects.extend(eyes(0));
    objects.extend(targets());
    let mut underground: Vec<w::MapObject> = eyes(1).collect();
    underground.push(w::MapObject::Pile(w::Pile {
        tile: WOOD_UNDER,
        template: w::ObjectTemplate::from_objects_txt(lines::WOOD).unwrap(),
        amount: 5,
        guards: None,
    }));
    w::Map {
        name: "Magi".into(),
        description: "E12 T27b, T34c: Eyes and a Hut of the Magi, a Cover of Darkness, three \
                      teams; casters of Visions, Disguise, View Earth and View Air"
            .into(),
        size: SIDE,
        terrain: w::Terrain::Grass,
        patches: Vec::new(),
        roads: Vec::new(),
        players,
        objects,
        underground: Some(w::Underground {
            terrain: w::Terrain::Subterranean,
            patches: Vec::new(),
            objects: underground,
        }),
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: Some(TEAMS),
    }
}

fn at((x, y): (u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), 0)
}

/// The tile west of `tile`: an object's entrance.
fn west((x, y): (u8, u8)) -> (u8, u8) {
    (x - 1, y)
}

fn eye((x, y, level): (u8, u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), level)
}

fn under((x, y): (u8, u8)) -> Pos {
    Pos::new(u16::from(x), u16::from(y), 1)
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

/// The game on the committed map, seed 1 (the replays').
fn game() -> GameState {
    let setup = import(&committed(), &FAITHFUL).unwrap();
    GameState::new(&FAITHFUL, &setup, 1).unwrap()
}

fn object_type(key: &str) -> ObjectTypeId {
    FAITHFUL.adventure().object_type_by_key(key).unwrap()
}

// covers: ADV-INF-012, GAM-TEM-001
#[test]
fn the_magi_map_is_committed_as_written_and_imports_the_three_kinds() {
    let committed = committed();
    assert_eq!(committed.teams, Some(TEAMS));
    let setup = import(&committed, &FAITHFUL).unwrap();
    setup.validate(&FAITHFUL).unwrap();
    let players: Vec<_> = (setup.players.iter())
        .map(|p| (p.colour, p.human, p.team))
        .collect();
    assert_eq!(
        players,
        [(0, true, 0), (1, true, 0), (2, true, 1), (3, true, 2)]
    );
    // The objects in the map's order: the Hut, the Cover, the surface's Eyes and the targets,
    // the underground's Eye and pile.
    let part = FAITHFUL.adventure();
    let typed: Vec<_> = (setup.map.objects.iter())
        .map(|o| {
            let ty = o.object_type.and_then(|t| part.object_type(t));
            (ty.map(|ty| ty.key.as_str()), o.anchor)
        })
        .collect();
    let magi = "base:eye_of_the_magi";
    let expected = [
        (Some("base:hut_of_the_magi"), at(HUT_TILE)),
        (Some("base:cover_of_darkness"), at(COVER_TILE)),
        (Some(magi), eye(EYES[0])),
        (Some(magi), eye(EYES[1])),
        (Some("base:monster"), at(GNOLLS_TILE)),
        (Some("base:pile_gold"), at(GOLD_TILE)),
        (Some("base:pile_gold"), at(SEEN_GOLD)),
        (Some("base:sawmill"), at(SAWMILL_TILE)),
        (Some("base:artifact"), at(AXE_TILE)),
        (Some("base:spell_scroll"), at(SCROLL_TILE)),
        (Some("sod:magic_plains"), at(PLAINS_TILE)),
        (Some(magi), eye(EYES[2])),
        (Some("base:pile_wood"), under(WOOD_UNDER)),
    ];
    assert_eq!(typed, expected);
    let state = GameState::new(&FAITHFUL, &setup, 1).unwrap();
    let eyes: Vec<Pos> = state.adventure().magi_eyes(part).collect();
    assert_eq!(eyes, EYES.map(eye));
    // The start's sight: Orrin's disk holds the first Eye; Tan sees Adela and Blue sees Rashka.
    let adventure = state.adventure();
    assert!(adventure.is_explored(RED, eye(EYES[0])));
    assert!(!adventure.is_explored(RED, eye(EYES[1])));
    assert!(adventure.is_explored(TAN, at(HEROES[1].0)));
    assert!(adventure.is_explored(BLUE, at(HEROES[2].0)));
}

fn played(state: &mut GameState, player: PlayerId, command: GameCommand) -> Vec<GameEvent> {
    let mut events = Vec::new();
    apply(
        state,
        &FAITHFUL,
        Actor::Player(player),
        command,
        &mut events,
    )
    .unwrap();
    events
}

/// `player` moves `hero` along `path` (surface tiles): the events.
fn moved(state: &mut GameState, player: PlayerId, hero: u16, path: &[(u8, u8)]) -> Vec<GameEvent> {
    let command = GameCommand::Adventure(AdventureCommand::MoveHero {
        hero: HeroId::new(hero),
        path: path.iter().map(|&tile| at(tile)).collect(),
    });
    played(state, player, command)
}

fn revisited(state: &mut GameState, player: PlayerId, hero: u16) -> Vec<GameEvent> {
    let command = GameCommand::Adventure(AdventureCommand::Revisit {
        hero: HeroId::new(hero),
    });
    played(state, player, command)
}

/// `player`'s hero `hero` casts the spell of code `spell`, which names no target: the events.
fn cast(state: &mut GameState, player: PlayerId, hero: u16, spell: u16) -> Vec<GameEvent> {
    let command = GameCommand::Cast {
        hero: HeroId::new(hero),
        spell: SpellId::from_raw(spell),
        target: None,
    };
    played(state, player, command)
}

/// `viewer`'s quick view of `hero` now (ADV-INF-007).
fn quick(state: &GameState, viewer: PlayerId, hero: HeroId) -> HeroQuickView {
    let seen = observe(state, &FAITHFUL, Viewer::Player(viewer)).heroes;
    let info = seen.into_iter().find(|info| info.id == hero).unwrap();
    info.quick.unwrap()
}

/// The quick views `events` tell, by viewer, hero and level, in order.
fn glanced(events: &[GameEvent]) -> Vec<(PlayerId, HeroId, u8)> {
    (events.iter())
        .filter_map(|event| match *event {
            GameEvent::HeroGlanced {
                player,
                hero,
                level,
                ..
            } => Some((player, hero, level)),
            _ => None,
        })
        .collect()
}

/// The adventure events of `events` the shape `kind` picks, with their viewers.
fn told(
    events: &[GameEvent],
    kind: impl Fn(&AdventureEventKind) -> bool,
) -> Vec<(AdventureEventKind, Viewers)> {
    (events.iter())
        .filter_map(|event| match event {
            GameEvent::Adventure(AdventureEvent { kind: k, seen_by }) if kind(k) => {
                Some((*k, *seen_by))
            }
            _ => None,
        })
        .collect()
}

/// Every tile of both levels, in tile order.
fn tiles() -> impl Iterator<Item = Pos> {
    let side = u16::from(SIDE);
    (0..2).flat_map(move |level| {
        (0..side).flat_map(move |y| (0..side).map(move |x| Pos::new(x, y, level)))
    })
}

/// Whether `pos` is on `center`'s level within the disk of `radius` around it (ADV-FOG-002's,
/// r² + r).
fn in_disc(pos: Pos, center: Pos, radius: u32) -> bool {
    let (dx, dy) = (
        u32::from(pos.x.abs_diff(center.x)),
        u32::from(pos.y.abs_diff(center.y)),
    );
    pos.level == center.level && dx * dx + dy * dy <= radius * radius + radius
}

/// The tiles `player`'s team has explored, in tile order.
fn explored(state: &GameState, player: PlayerId) -> Vec<bool> {
    tiles()
        .map(|pos| state.adventure().is_explored(player, pos))
        .collect()
}

// covers: ADV-INF-001
#[test]
fn the_eye_s_replay_reads_it_to_its_visitor_s_owner_alone() {
    let mut state = game();
    let read = AdventureEventKind::MessageRead {
        hero: HeroId::new(0),
        object_type: object_type("base:eye_of_the_magi"),
        anchor: eye(EYES[0]),
    };
    let messages = |e: &AdventureEventKind| matches!(e, AdventureEventKind::MessageRead { .. });
    // `magi-eye-s1`: Orrin walks south and onto the Eye from the west (not from above), ends
    // there, told the message alone; a revisit tells it again and changes nothing.
    let path = [(4, 5), (4, 6), (4, 7), (3, 8), (4, 8)];
    let events = moved(&mut state, RED, 0, &path);
    assert_eq!(told(&events, messages), [(read, Viewers::NONE.with(RED))]);
    assert_eq!(
        state.adventure().hero(HeroId::new(0)).unwrap().pos,
        eye(EYES[0])
    );
    let before = state.adventure().clone();
    let events = revisited(&mut state, RED, 0);
    assert_eq!(told(&events, messages), [(read, Viewers::NONE.with(RED))]);
    assert_eq!(state.adventure(), &before);
}

// covers: ADV-INF-002
#[test]
fn the_hut_s_replay_reveals_every_eye_s_disk_to_the_visitor_s_team() {
    let mut state = game();
    let (red, tan, green) = (
        explored(&state, RED),
        explored(&state, TAN),
        explored(&state, GREEN),
    );
    let reveals = |e: &AdventureEventKind| matches!(e, AdventureEventKind::TilesRevealed { .. });
    let hut = object_type("base:hut_of_the_magi");
    // `magi-hut-s1`: Orrin walks east onto the Hut's entrance; his steps reveal around them,
    // then the visit the three disks, both levels, for Red's team (Blue's too), told to Red alone
    // with the disks' new tiles; Tan and Green nothing.
    let steps = [(4, 4), (5, 4), (6, 4), west(HUT_TILE)];
    let events = moved(&mut state, RED, 0, &[(5, 4), (6, 4), west(HUT_TILE)]);
    assert_eq!(
        state.adventure().hero(HeroId::new(0)).unwrap().pos,
        at(west(HUT_TILE))
    );
    let now = explored(&state, RED);
    let mut count = 0;
    for ((pos, &was), &is) in tiles().zip(&red).zip(&now) {
        let walked = steps.iter().any(|&s| in_disc(pos, at(s), SCOUTING));
        let disc = EYES.iter().any(|&e| in_disc(pos, eye(e), HUT_RADIUS));
        assert_eq!(is, was || walked || disc, "{pos:?}");
        count += u32::from(is && !was && !walked);
    }
    assert!(count > 0);
    let shown = AdventureEventKind::TilesRevealed {
        object_type: hut,
        count,
    };
    assert_eq!(told(&events, reveals), [(shown, Viewers::NONE.with(RED))]);
    assert_eq!(explored(&state, BLUE), now);
    assert_eq!(
        (explored(&state, TAN), explored(&state, GREEN)),
        (tan, green)
    );
    // A revisit reveals nothing new: the event comes with 0.
    let events = revisited(&mut state, RED, 0);
    let none = AdventureEventKind::TilesRevealed {
        object_type: hut,
        count: 0,
    };
    assert_eq!(told(&events, reveals), [(none, Viewers::NONE.with(RED))]);
}

// covers: ADV-INF-003
#[test]
fn the_cover_s_replay_hides_its_disk_from_the_enemy_that_saw_blue_s_hero() {
    let mut state = game();
    let adela = HeroId::new(1);
    // `magi-cover-s1`: day 1, Rashka walks east in two legs (no reach into tiles Tan has not
    // explored), out of sight of Adela; the others end their turns.
    for player in [RED, BLUE] {
        played(&mut state, player, GameCommand::EndTurn);
    }
    moved(
        &mut state,
        TAN,
        2,
        &[(19, 12), (20, 12), (21, 12), (22, 12), (23, 12)],
    );
    moved(
        &mut state,
        TAN,
        2,
        &[(24, 12), (25, 12), (26, 12), (27, 12)],
    );
    for player in [TAN, GREEN] {
        played(&mut state, player, GameCommand::EndTurn);
    }
    let since = state.adventure().explored(TAN).unwrap().clone();
    assert!(since.get(at(HEROES[1].0)));
    let (red, tan, green) = (
        explored(&state, RED),
        explored(&state, TAN),
        explored(&state, GREEN),
    );
    let blue = state.adventure().explored(BLUE).unwrap().clone();
    // Day 2: Orrin walks onto the Cover's entrance. Tan loses the disk but around Rashka, told to
    // Tan alone; Red's team keeps every tile and Green (whose tiles lie outside the disk) too.
    let events = moved(&mut state, RED, 0, &[(5, 3), (6, 3), west(COVER_TILE)]);
    let center = at(west(COVER_TILE));
    assert_eq!(state.adventure().hero(HeroId::new(0)).unwrap().pos, center);
    let rashka = state.adventure().hero(HeroId::new(2)).unwrap().pos;
    assert_eq!(rashka, at((27, 12)));
    let mut lost = 0;
    for ((pos, &was), is) in tiles().zip(&tan).zip(explored(&state, TAN)) {
        let seen = in_disc(pos, rashka, SCOUTING);
        assert_eq!(
            is,
            was && (!in_disc(pos, center, COVER_RADIUS) || seen),
            "{pos:?}"
        );
        lost += u32::from(was && !is);
    }
    assert!(lost > 0);
    let now = explored(&state, RED);
    assert!(red.iter().zip(&now).all(|(&was, &is)| is || !was));
    assert_eq!(explored(&state, GREEN), green);
    let hides = |e: &AdventureEventKind| matches!(e, AdventureEventKind::TilesHidden { .. });
    let hidden = AdventureEventKind::TilesHidden { count: lost };
    assert_eq!(told(&events, hides), [(hidden, Viewers::NONE.with(TAN))]);
    // The server's reveal tells Tan it lost Adela, and Blue nothing.
    let seen = reveal(&state, &FAITHFUL, Viewer::Player(TAN), &since);
    assert_eq!(seen.adventure.lost.heroes, [adela]);
    let seen = reveal(&state, &FAITHFUL, Viewer::Player(BLUE), &blue);
    assert!(seen.adventure.lost.heroes.is_empty());
}

/// Whether `event` is a hero's day spells told.
fn day_spells(event: &AdventureEventKind) -> bool {
    matches!(event, AdventureEventKind::DaySpellsChanged { .. })
}

// covers: ADV-INF-004, ADV-INF-005, ADV-INF-006, ADV-INF-007
#[test]
fn the_visions_replay_tells_rashka_s_level_and_shows_adela_and_the_gnolls_whole() {
    let mut state = game();
    let (adela, rashka) = (HeroId::new(1), HeroId::new(2));
    let gnolls = (rashka, at(GNOLLS_TILE));
    let glance = |state: &GameState| monster_glance(state, &FAITHFUL, Actor::Player(TAN), gnolls);
    // `magi-visions-s1`: Red and Blue end their turns; Tan's Rashka casts Visions at Expert,
    // then ends his. Before the cast Tan sees Adela at level 1 and Visions shows it no monster.
    for player in [RED, BLUE] {
        played(&mut state, player, GameCommand::EndTurn);
    }
    assert_eq!(quick(&state, TAN, adela).level, 1);
    assert_eq!(glance(&state), None);
    let events = cast(&mut state, TAN, 2, VISIONS);
    // The day's level, Expert's, told to Tan alone.
    let spells = state.adventure().day_spells(rashka);
    assert_eq!((spells.visions, spells.disguise), (Some(EXPERT), None));
    let changed = AdventureEventKind::DaySpellsChanged {
        hero: rashka,
        spells,
    };
    assert_eq!(
        told(&events, day_spells),
        [(changed, Viewers::NONE.with(TAN))]
    );
    // Adela, four tiles away, is now shown at the top, her counts and facts, told to Tan alone.
    let view = quick(&state, TAN, adela);
    assert_eq!(view.level, QUICK_TOP);
    assert!(view.facts.is_some());
    let army = &state.adventure().hero(adela).unwrap().army;
    assert!(view.stacks.iter().zip(army).all(|(shown, stack)| {
        (shown.creature, shown.count) == (stack.creature, Some(stack.count))
    }));
    assert_eq!(glanced(&events), [(TAN, adela, QUICK_TOP)]);
    // The Gnolls, (3, 4) from Rashka, inside the reach of 3 × Power 2: their count as it stands.
    let shown = MonsterGlance {
        count: u32::from(GNOLLS),
        answer: GlanceAnswer::Fight,
    };
    assert_eq!(glance(&state), Some(shown));
}

// covers: ADV-INF-004, ADV-INF-007, ADV-INF-008
#[test]
fn the_disguise_replay_shows_adela_disguised_to_tan_and_to_her_ally() {
    let mut state = game();
    let adela = HeroId::new(1);
    let army = state.adventure().hero(adela).unwrap().army.clone();
    let shown = |state: &GameState, level| {
        let faction = (state.player_tavern(BLUE)).and_then(|tavern| tavern.faction);
        let part = (FAITHFUL.core(), FAITHFUL.adventure());
        shown_stacks(part, (&army, Some(EXPERT), faction), level)
    };
    // Before: Red, her ally, sees her army by slot, Tan her true stacks at level 1.
    assert!(quick(&state, RED, adela).army.is_some());
    assert_eq!(
        quick(&state, TAN, adela).stacks[0].creature,
        army[0].creature
    );
    // `magi-disguise-s1`: Red ends its turn; Blue's Adela casts Disguise at Expert, her level
    // told to Blue alone; then every stack shows one creature not hers, its owner's faction's
    // best, to Tan at level 1 and, under `ADV-QUIRK-83`, to Red at the top, whose army by slot is
    // withheld. Blue's own views stay true (`ADV-QUIRK-85`): it is told no view.
    played(&mut state, RED, GameCommand::EndTurn);
    let events = cast(&mut state, BLUE, 1, DISGUISE);
    let spells = state.adventure().day_spells(adela);
    assert_eq!((spells.visions, spells.disguise), (None, Some(EXPERT)));
    let changed = AdventureEventKind::DaySpellsChanged {
        hero: adela,
        spells,
    };
    assert_eq!(
        told(&events, day_spells),
        [(changed, Viewers::NONE.with(BLUE))]
    );
    let disguised = shown(&state, 1);
    let creature = disguised[0].creature;
    assert!(disguised.iter().all(|stack| stack.creature == creature));
    assert!(army.iter().all(|stack| stack.creature != creature));
    let red = quick(&state, RED, adela);
    assert_eq!(
        (red.level, &red.stacks, red.army.is_none()),
        (QUICK_TOP, &shown(&state, QUICK_TOP), true)
    );
    assert!(red.stacks.iter().all(|stack| stack.count == Some(0)));
    let tan = quick(&state, TAN, adela);
    assert_eq!((tan.level, &tan.stacks), (1, &disguised));
    assert_eq!(glanced(&events), [(RED, adela, QUICK_TOP), (TAN, adela, 1)]);
    // Blue ends its turn; Tan's Rashka casts Visions at Expert: Tan sees her at the top, still
    // disguised, every count 0 (from Advanced).
    played(&mut state, BLUE, GameCommand::EndTurn);
    let events = cast(&mut state, TAN, 2, VISIONS);
    let tan = quick(&state, TAN, adela);
    assert_eq!(
        (tan.level, &tan.stacks),
        (QUICK_TOP, &shown(&state, QUICK_TOP))
    );
    assert!(tan.stacks.iter().all(|stack| stack.count == Some(0)));
    assert_eq!(glanced(&events), [(TAN, adela, QUICK_TOP)]);
}

// covers: ADV-INF-010, ADV-INF-011
#[test]
fn the_world_replay_shows_green_what_lies_where_it_has_not_explored() {
    let mut state = game();
    let alamar = HeroId::new(3);
    let rules = (FAITHFUL.core(), FAITHFUL.adventure());
    let viewed = |e: &AdventureEventKind| matches!(e, AdventureEventKind::WorldViewed { .. });
    let sight = |pos, kind, owner| WorldSight { pos, kind, owner };
    let (wood, gold) = (ResourceId::from_raw(0), ResourceId::from_raw(6));
    // `magi-world-s1`: Red, Blue and Tan end their turns; Green's Alamar casts View Earth and
    // View Air at Expert, then ends his turn. Each cast tells Green alone; nothing lasts.
    for player in [RED, BLUE, TAN] {
        played(&mut state, player, GameCommand::EndTurn);
    }
    let unexplored: Vec<Pos> = tiles()
        .filter(|&pos| !state.adventure().is_explored(GREEN, pos))
        .collect();
    let before = explored(&state, GREEN);
    for (code, effect) in [
        (VIEW_EARTH, AdventureSpell::ViewEarth),
        (VIEW_AIR, AdventureSpell::ViewAir),
    ] {
        let events = cast(&mut state, GREEN, 3, code);
        let shown = AdventureEventKind::WorldViewed {
            hero: alamar,
            effect,
            mastery: EXPERT,
        };
        assert_eq!(told(&events, viewed), [(shown, Viewers::NONE.with(GREEN))]);
    }
    assert_eq!(explored(&state, GREEN), before);
    // View Earth: Blue's sawmill on its entrance, the gold pile and the wood pile underground,
    // in tile order; not the gold pile in Alamar's sight. Expert's ground: every tile Green has
    // not explored, grass above and subterranean ground below; the Magic Plains, flat.
    let view = state
        .adventure()
        .world_view(rules, GREEN, (AdventureSpell::ViewEarth, EXPERT));
    assert_eq!(
        view.sights,
        [
            sight(at(west(SAWMILL_TILE)), SightKind::Mine(wood), Some(BLUE)),
            sight(at(GOLD_TILE), SightKind::Pile(gold), None),
            sight(under(WOOD_UNDER), SightKind::Pile(wood), None),
        ]
    );
    let ground: Vec<Pos> = view.ground.iter().map(|tile| tile.pos).collect();
    assert_eq!(ground, unexplored);
    let terrain = |level| (view.ground.iter()).find(|tile| tile.pos.level == level);
    let (grass, rock) = (terrain(0).unwrap().terrain, terrain(1).unwrap().terrain);
    assert_ne!(grass, rock);
    assert!(view.ground.iter().all(|tile| {
        tile.terrain == if tile.pos.level == 0 { grass } else { rock } && tile.road.is_none()
    }));
    let flat: Vec<_> = (view.flat.iter())
        .map(|object| (object.object_type, object.anchor))
        .collect();
    assert_eq!(flat, [(object_type("sod:magic_plains"), at(PLAINS_TILE))]);
    // View Air: the three heroes Green has not seen with their owners and the Centaur's Axe, in
    // tile order; never the Spell Scroll; no ground.
    let view = state
        .adventure()
        .world_view(rules, GREEN, (AdventureSpell::ViewAir, EXPERT));
    let hero = |(tile, owner): ((u8, u8), PlayerId)| sight(at(tile), SightKind::Hero, Some(owner));
    assert_eq!(
        view.sights,
        [
            hero((HEROES[0].0, RED)),
            hero((HEROES[1].0, BLUE)),
            hero((HEROES[2].0, TAN)),
            sight(at(AXE_TILE), SightKind::Artifact, None),
        ]
    );
    assert!(view.ground.is_empty() && view.flat.is_empty());
}
