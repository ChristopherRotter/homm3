//! Tests of a player's world of the adventure map (E31 T6e1, `world.rs`; ADR-0030 point 14,
//! `docs/epics/E31-design.md` §5): its three properties (the viewer's observation of its world is
//! its observation of the game; two states with one observation give one world; the world of a
//! world is that world) and what it keeps: the fog, the objects numbered anew with their tables,
//! the towns' slots, the heroes and their guessed armies, the boats, what players know.

use std::string::String;

use h3_content::{
    FactionId, Formation, HeroClassDef, HeroTypeDef, HeroTypeId, Ruleset, StartingStackDef,
};
use h3_contracts::TownId;

use super::*;
use crate::command::{AdventureCommand, bit};
use crate::observe::TileView;
use crate::persistent::BitGrid;
use crate::ruleset::{AdventurePack, AdventureRuleset, ObjectKindDef, ObjectTypeDef, Visit};
use crate::setup::{
    AdventureSetup, EventSetup, GrailSetup, HUMAN_KIND, HeroSetup, Holds, ObjectSetup,
    RewardRecord, Scenery, TileMask,
};
use crate::testing::{
    GNOLL, GRASS, MONSTER, PEASANT, PIKEMAN, WOLF, WOOD_PILE, coasted, hero_at, key,
    movement_rules_with, started, stream, world,
};

type Rules = (Ruleset, AdventureRuleset);

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
/// A viewer that is not a player of the game.
const NOBODY: PlayerId = PlayerId::new(2);
/// The hero type of [`world_rules`]: a pikeman stack of 10 to 20 and a peasant stack of 30 to 40.
const SIR: HeroTypeId = HeroTypeId::from_raw(0);

fn p(x: u16, y: u16) -> Pos {
    Pos::new(x, y, 0)
}

/// Every hero is of [`SIR`].
fn sir(_: HeroId) -> Option<HeroTypeId> {
    Some(SIR)
}

/// No other player's army shown.
const fn no_army(_: HeroId) -> Option<Vec<ArmyStack>> {
    None
}

/// No map garrison's army shown.
const fn no_garrison(_: usize) -> u8 {
    0
}

/// What the game shows a viewer in these tests: every hero of [`SIR`], no other player's army, no
/// garrison's army, no window or question open.
pub(super) const SHOWN: WorldShown<'static> = WorldShown {
    hero_type: &sir,
    army: &no_army,
    garrison_level: &no_garrison,
    window: None,
    merchants: false,
    offer: None,
    grail: None,
};

/// The movement rules (under `ADV-QUIRK-1` when `faithful`) on maps up to 32 tiles, with the hero
/// type [`SIR`] and the object types `t:town`, `t:sawmill`, `t:obelisk` (four numbered), `t:seer`,
/// `t:lighthouse` (500 sea points, a town's Lighthouse's too), each entered, and `t:event`.
pub(super) fn world_rules(faithful: bool) -> Rules {
    movement_rules_with(
        faithful,
        32,
        |core| {
            for (creature, growth) in [(PIKEMAN, 14), (GNOLL, 12), (WOLF, 8)] {
                core.creatures[usize::from(creature.raw())].info.growth = growth;
            }
            core.hero_classes = vec![HeroClassDef {
                key: key("t:knight"),
                name: "Class".into(),
                faction: key("t:castle"),
                primary: [1, 1, 1, 1],
                primary_gain: [[25, 25, 25, 25], [25, 25, 25, 25]],
                skill_weights: vec![],
                offer_intervals: [4, 4],
            }];
            core.heroes = vec![HeroTypeDef {
                key: key("t:sir"),
                name: "Hero".into(),
                class: key("t:knight"),
                skills: vec![],
                spell_book: false,
                spells: vec![],
                army: vec![
                    StartingStackDef {
                        creature: key("t:pikeman"),
                        count: [10, 20],
                    },
                    StartingStackDef {
                        creature: key("t:peasant"),
                        count: [30, 40],
                    },
                ],
                war_machines: vec![],
                specialty: vec![],
            }];
        },
        |part: &mut AdventurePack| {
            let ty = |k: &str, kind| ObjectTypeDef {
                key: key(k),
                name: "Object".into(),
                visit: Visit::Enter,
                from_above: false,
                kind_mark: false,
                kind,
            };
            part.object_types.extend([
                ty(
                    "t:town",
                    ObjectKindDef::Town {
                        boat_offsets: vec![],
                    },
                ),
                ty(
                    "t:sawmill",
                    ObjectKindDef::Mine {
                        resource: key("t:wood"),
                        daily: 2,
                        battle_terrain: None,
                    },
                ),
                ty("t:obelisk", ObjectKindDef::Obelisk),
                ty("t:seer", ObjectKindDef::SeerHut),
                ty(
                    "t:lighthouse",
                    ObjectKindDef::Lighthouse { sea_points: 500 },
                ),
                ty("t:event", ObjectKindDef::Event),
            ]);
            part.params.as_mut().unwrap().obelisks = core::num::NonZeroU8::new(4);
        },
    )
}

/// An object of type `k` (none: a blocker) anchored on `(x, y)`, blocking the tiles of `blocked`
/// and visited from `visitable`'s, neutral.
pub(super) fn object(
    rules: &Rules,
    k: Option<&str>,
    (x, y): (u16, u16),
    masks: (u64, u64),
) -> ObjectSetup {
    ObjectSetup {
        scenery: Scenery::Other,
        class: 0,
        anchor: p(x, y),
        blocked: TileMask::from_bits(masks.0),
        visitable: TileMask::from_bits(masks.1),
        object_type: k.and_then(|k| rules.1.object_type_by_key(k)),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        holds: if k == Some("t:town") {
            Holds::Town {
                formation: Formation::Loose,
            }
        } else {
            Holds::Nothing
        },
        owner: None,
    }
}

/// The object indices of [`objects`] after the rows' four, which the rows give in row order: a
/// wood pile in red's deep fog (20, 2) (0), a monster on its fringe (2, 8) (1), a wood pile on its
/// fringe (3, 8) (2) and a blocker in its deep fog (25, 12) (3).
const FAR_PILE: usize = 0;
const MONSTER_AT: usize = 1;
const TOWN_A: usize = 4;
const SAWMILL: usize = 5;
pub(super) const TOWN_B: usize = 6;
const TOWN_C: usize = 7;
const SEER: usize = 8;
const FAR_OBELISK: usize = 10;
const OBELISK: usize = 11;
const BLOCKER: usize = 12;

/// Blue's town A on (20, 10), unseen by red (`TownId` 0); a sawmill on (6, 2) and red's town B
/// on (5, 5), both explored by red (B `TownId` 1); a neutral town C on (28, 3), unseen (2); a
/// Seer's Hut on (1, 6), explored, and one on (22, 6), unseen; an Obelisk on (20, 0), unseen and
/// numbered first, and one on (8, 1), on red's fringe with its left tile (7, 1) explored; a
/// blocker on (8, 3), on red's fringe, its left tile (7, 3) explored. Each two-tile object blocks
/// its anchor and the tile left of it and is visited from its anchor.
fn objects(rules: &Rules) -> Vec<ObjectSetup> {
    let two = (0b11, 0b01);
    vec![
        object(rules, Some("t:town"), (20, 10), two),
        object(rules, Some("t:sawmill"), (6, 2), two),
        object(rules, Some("t:town"), (5, 5), two),
        object(rules, Some("t:town"), (28, 3), two),
        object(rules, Some("t:seer"), (1, 6), (1, 1)),
        object(rules, Some("t:seer"), (22, 6), (1, 1)),
        object(rules, Some("t:obelisk"), (20, 0), two),
        object(rules, Some("t:obelisk"), (8, 1), two),
        object(rules, None, (8, 3), (0b11, 0)),
    ]
}

/// Red's hero 1 on (2, 2) (exploring the tiles within √30 of it); blue's hero 2 on (4, 4),
/// explored by red; blue's hero 3 on (30, 14), unseen; blue's hero 4 on (0, 8), on red's fringe.
pub(super) fn heroes() -> Vec<HeroSetup> {
    vec![
        hero_at(1, 0, p(2, 2), &[PIKEMAN]),
        hero_at(2, 1, p(4, 4), &[PEASANT]),
        hero_at(3, 1, p(30, 14), &[PEASANT, GNOLL]),
        hero_at(4, 1, p(0, 8), &[GNOLL]),
    ]
}

/// The grass map of 32 × 16 with `marks` (column, row, character of [`world`]) set over the
/// rows' monster, piles and blocker.
pub(super) fn setup_with(
    rules: &Rules,
    marks: &[(usize, usize, char)],
    heroes: Vec<HeroSetup>,
    extra: Vec<ObjectSetup>,
) -> AdventureSetup {
    let mut rows: Vec<Vec<char>> = vec![vec!['g'; 32]; 16];
    for &(x, y, c) in [(2, 8, 'M'), (3, 8, 'P'), (20, 2, 'P'), (25, 12, 'B')]
        .iter()
        .chain(marks)
    {
        rows[y][x] = c;
    }
    let rows: Vec<String> = rows
        .into_iter()
        .map(|row| row.into_iter().collect())
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut setup = world(&rows, 1, heroes);
    setup.map.objects.extend(objects(rules));
    setup.map.objects.extend(extra);
    setup.town_factions = vec![FactionId::from_raw(0); 3];
    setup.garrisons = vec![vec![], vec![stack(0, PEASANT, 3)], vec![]];
    setup
}

/// The started state of [`setup_with`], blue owning town A and red the sawmill and town B.
fn state_with(
    rules: &Rules,
    marks: &[(usize, usize, char)],
    heroes: Vec<HeroSetup>,
    extra: Vec<ObjectSetup>,
) -> AdventureState {
    owned(rules, &setup_with(rules, marks, heroes, extra))
}

/// The started state of `setup`, blue owning town A and red the sawmill and town B.
pub(super) fn owned(rules: &Rules, setup: &AdventureSetup) -> AdventureState {
    let mut state = started(rules, setup).unwrap();
    state.set_owner(TOWN_A, BLUE);
    state.set_owner(SAWMILL, RED);
    state.set_owner(TOWN_B, RED);
    state
}

fn base(rules: &Rules) -> AdventureState {
    state_with(rules, &[], heroes(), vec![])
}

fn world_of(rules: &Rules, state: &AdventureState, viewer: PlayerId) -> AdventureState {
    state.world(&rules.0, &rules.1, viewer, &SHOWN)
}

/// The three properties for each viewer: `state`'s world for it is invisible and idempotent.
fn check_properties(rules: &Rules, state: &AdventureState) {
    for viewer in [RED, BLUE, NOBODY] {
        let world = world_of(rules, state, viewer);
        assert_eq!(
            world.observe(&rules.0, &rules.1, &[], viewer),
            state.observe(&rules.0, &rules.1, &[], viewer),
            "{viewer:?}"
        );
        assert!(world_of(rules, &world, viewer) == world, "{viewer:?}");
    }
}

// covers: ADV-FOG-004, ADV-FOG-005, ADV-FOG-006
#[test]
fn a_world_shows_its_viewer_the_game_and_is_its_own_world() {
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        let mut state = base(&rules);
        check_properties(&rules, &state);
        // After red's hero walks east (more explored, the pile on (3, 8) still on the fringe) and
        // the far pile leaves the map.
        let command = AdventureCommand::MoveHero {
            hero: HeroId::new(1),
            path: vec![p(3, 2), p(4, 2)],
        };
        let rng = &mut stream();
        let moved = state.apply(
            &rules.0,
            &rules.1,
            &[],
            (RED, Weekday::FIRST, rng),
            &command,
            &mut Vec::new(),
        );
        assert!(moved.is_ok(), "{moved:?}");
        state.remove_object(FAR_PILE);
        check_properties(&rules, &state);
    }
}

// covers: ADV-FOG-006
#[test]
fn a_worlds_static_map_is_hashed_only_when_asked() {
    let rules = world_rules(true);
    let state = base(&rules);
    // A game's map keeps the hash its build computed, and every copy of it does.
    assert_eq!(state.map.hash, Some(hash_of(&*state.map)));
    for viewer in [RED, BLUE, NOBODY] {
        let world = world_of(&rules, &state, viewer);
        assert_eq!(world.map.hash, None);
        assert_eq!(world.map.content_hash(), hash_of(&*world.map));
        // Its state hash is that of the world whose map keeps the hash, and stays so when both are
        // played on: a world taken for a game's state would only be slower to hash.
        let mut played = [world.clone(), world];
        let map = Arc::make_mut(&mut played[1].map);
        map.hash = Some(hash_of(&*map));
        let [asked, kept] = played.each_ref().map(AdventureState::state_hash);
        assert_eq!(asked, kept, "{viewer:?}");
        for state in &mut played {
            state.remove_object(0);
        }
        let [asked, kept] = played.each_ref().map(AdventureState::state_hash);
        assert_eq!(asked, kept, "{viewer:?}");
    }
}

/// `state` and each of `others` show red one observation, and give red one world.
fn one_world(rules: &Rules, state: &AdventureState, others: &[AdventureState]) {
    let seen = state.observe(&rules.0, &rules.1, &[], RED);
    let world = world_of(rules, state, RED);
    for (n, other) in others.iter().enumerate() {
        assert_eq!(other.observe(&rules.0, &rules.1, &[], RED), seen, "{n}");
        assert!(world_of(rules, other, RED) == world, "{n}");
    }
}

// covers: ADV-FOG-004, ADV-FOG-006
#[test]
fn what_its_viewer_may_not_know_never_changes_a_world() {
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        let state = base(&rules);
        let mut others = vec![
            // The terrain under the deep fog; a pile there, after every town.
            state_with(&rules, &[(26, 12, 's')], heroes(), vec![]),
            state_with(
                &rules,
                &[],
                heroes(),
                vec![object(&rules, Some("t:seer"), (24, 9), (1, 1))],
            ),
        ];
        // An unseen hero elsewhere with another army (so another explored layer of blue's), and
        // another army for the hero red sees, of the same speed (its points are the game's part,
        // T6e4).
        let mut moved = heroes();
        moved[2] = hero_at(3, 1, p(28, 12), &[PIKEMAN]);
        moved[1] = hero_at(2, 1, p(4, 4), &[PEASANT, PEASANT]);
        others.push(state_with(&rules, &[], moved, vec![]));
        // What blue owns, knows and marks: another sawmill of its, a purchase, a key, its
        // knowledge of the far pile, its heroes' marks and day spells.
        let mut known = base(&rules);
        known.set_owner(TOWN_C, BLUE);
        let mut flags = Flags::NONE;
        flags.buy(BLUE, WOOD_PILE);
        flags.give_key(BLUE, 1);
        known.flags = Some(Arc::new(flags));
        let mut visits = Visits::new(known.map().objects().len(), 2);
        visits.learn(BLUE, FAR_PILE);
        visits.mark(HeroId::new(3), FAR_OBELISK);
        known.visits = Some(Arc::new(visits));
        known.visited = Some(Arc::new(HeldMarks {
            marks: vec![(HeroId::new(2), VisitMarks::default())],
            ..HeldMarks::default()
        }));
        known.day_spells = Some(Arc::new(vec![(HeroId::new(3), DaySpells::default())]));
        others.push(known);
        if !faithful {
            // The blocker's tile on the fringe, which shows only its ground without the quirk.
            let mut setup = setup_with(&rules, &[], heroes(), vec![]);
            setup.map.objects[BLOCKER].blocked = TileMask::from_bits(0b10);
            others.push(owned(&rules, &setup));
        }
        one_world(&rules, &state, &others);
    }
}

// covers: ADV-FOG-004, ADV-FOG-005
#[test]
fn a_viewer_knows_the_ground_its_observation_shows() {
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        let state = base(&rules);
        for viewer in [RED, BLUE, NOBODY] {
            let seen = state.observe(&rules.0, &rules.1, &[], viewer);
            let known = state.ground_known(viewer);
            let mut tiles = 0;
            for pos in (0..16).flat_map(|y| (0..32).map(move |x| p(x, y))) {
                let shown = seen.tile(pos).is_some_and(|tile| *tile != TileView::Hidden);
                assert_eq!(known(pos), shown, "{viewer:?} {pos:?}");
                tiles += usize::from(shown);
            }
            assert_eq!(tiles == 0, viewer == NOBODY);
            // No tile off the map.
            assert!(
                ![p(32, 0), p(0, 16), Pos::new(0, 0, 1)]
                    .into_iter()
                    .any(&known)
            );
        }
    }
}

// covers: ADV-FOG-004
#[test]
fn an_object_past_the_maps_edges_marks_its_tiles_on_the_map_in_a_world() {
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        // Each blocks and is visited from its anchor and the tiles left of and above it, past the
        // map's edges but its anchor: a Seer's Hut on (0, 0); nothing's, on (0, 1), its anchor and
        // the tile above it on the map.
        let past = (0b1_0000_0011, 0b1_0000_0011);
        let extra = vec![
            object(&rules, Some("t:seer"), (0, 0), past),
            object(&rules, None, (0, 1), past),
        ];
        let state = state_with(&rules, &[], heroes(), extra);
        check_properties(&rules, &state);
        let world = world_of(&rules, &state, RED);
        for pos in [p(0, 0), p(0, 1), p(1, 0), p(1, 1)] {
            let marks = |map: &StaticMap| (map.at(pos).blocked, map.at(pos).visitable);
            assert_eq!(marks(state.map()), (pos.x == 0, pos.x == 0), "{pos:?}");
            assert_eq!(marks(world.map()), marks(state.map()), "{pos:?}");
        }
    }
}

// covers: GAM-SET-005, ADV-MOV-002
#[test]
fn another_computers_kind_is_its_seats_start_in_a_world() {
    let rules = world_rules(false);
    // Blue a computer, its kind drawn 2 (the original's best bonus) or left at the start.
    let mut setup = setup_with(&rules, &[], heroes(), vec![]);
    setup.seats[1].human = false;
    let start = owned(&rules, &setup);
    let mut drawn = start.clone();
    drawn.set_kind(BLUE, 2);
    one_world(&rules, &start, &[drawn.clone()]);
    let world = world_of(&rules, &drawn, RED);
    assert_eq!(
        (world.kind(RED), world.kind(BLUE)),
        (Some(HUMAN_KIND), Some(0))
    );
    // Its own world keeps its own.
    assert_eq!(world_of(&rules, &drawn, BLUE).kind(BLUE), Some(2));
}

// covers: ADV-FOG-004, ADV-FOG-005
#[test]
fn a_world_keeps_the_tiles_and_objects_its_viewer_sees() {
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        let state = base(&rules);
        let world = world_of(&rules, &state, RED);
        let map = world.map();
        // The deep fog, the fringe's ground, an explored tile's marks.
        assert_eq!(map.tile(p(26, 12)), Some(&StaticTile::HIDDEN));
        assert_eq!(map.tile(p(8, 2)).map(|tile| tile.terrain), Some(GRASS));
        assert!(
            map.tile(p(6, 2))
                .is_some_and(|tile| tile.blocked && tile.visitable)
        );
        // The objects: the monster, the fringe's pile under the quirk only, the sawmill, a
        // placeholder for town A right before town B, the near Seer's Hut, the near Obelisk whole,
        // the blocker cut to its explored tile without the quirk; nothing past town B's slot.
        let types: Vec<Option<ObjectTypeId>> = map
            .objects()
            .iter()
            .map(|object| object.object_type)
            .collect();
        let key = |k: &str| rules.1.object_type_by_key(k);
        let mut expected = vec![Some(MONSTER)];
        if faithful {
            expected.push(Some(WOOD_PILE));
        }
        expected.extend([
            key("t:sawmill"),
            key("t:town"),
            key("t:town"),
            key("t:seer"),
            key("t:obelisk"),
            None,
        ]);
        assert_eq!(types, expected);
        let at = usize::from(faithful);
        let placeholder = &map.objects()[at + 2];
        assert_eq!((placeholder.tiles(map).count(), map.towns().len()), (0, 2));
        assert_eq!(map.town_entrance(TownId::new(0)), None);
        assert_eq!(map.town_entrance(TownId::new(1)), Some(p(5, 5)));
        assert_eq!(map.town_object(TownId::new(1)), Some(at + 3));
        assert_eq!(world.owner(at + 1), Some(RED));
        assert_eq!(world.owner(at + 2), None);
        assert_eq!(
            world.town_garrison(at + 3),
            Some(&[stack(0, PEASANT, 3)][..])
        );
        assert_eq!(map.objects()[at + 5].tiles(map).count(), 2);
        assert_eq!(map.obelisks(), [at + 5]);
        assert_eq!(
            map.objects()[at + 6].tiles(map).count(),
            if faithful { 2 } else { 1 }
        );
        assert_eq!(world.quest(at + 4), state.quest(SEER));
        // The guard flags around the monster on (2, 8).
        assert!(map.near_monster(p(3, 7)));
        // Blue's explored layer is empty in red's world.
        assert_eq!(world.explored(BLUE).map(BitGrid::count), Some(0));
        assert_eq!(world.explored(RED), state.explored(RED));
        // The obelisk numbered first in the game is not in red's world, but it counts there (the
        // puzzle's n is public, E31 T6e4b2), after the world's own, in its world's world too.
        assert_eq!(state.map().obelisks(), [FAR_OBELISK, OBELISK]);
        assert_eq!((map.obelisk_count(), state.map().obelisk_count()), (2, 2));
        let again = world_of(&rules, &world, RED);
        assert_eq!(
            (again.map().obelisks(), again.map().obelisk_count()),
            (map.obelisks(), 2)
        );
    }
}

// covers: TWN-GRL-001
#[test]
fn a_worlds_grail_is_the_callers_guess_never_the_games() {
    let rules = world_rules(false);
    let mut state = base(&rules);
    let grail = Some(GrailSetup {
        anchor: p(3, 3),
        radius: 0,
    });
    let mut draws = Rng::for_stream(1, StreamId::SETUP);
    state.place_grail(&rules.1, grail, &mut draws);
    assert_eq!(
        (state.map().grail(), state.grail_buried()),
        (Some(p(3, 3)), true)
    );
    // None shown: none in the world.
    let world = world_of(&rules, &state, RED);
    assert_eq!((world.map().grail(), world.grail_buried()), (None, false));
    for buried in [false, true] {
        let shown = WorldShown {
            grail: Some((p(7, 1), buried)),
            ..SHOWN
        };
        let world = state.world(&rules.0, &rules.1, RED, &shown);
        assert_eq!(
            (world.map().grail(), world.grail_buried()),
            (Some(p(7, 1)), buried)
        );
        assert_eq!(world.world(&rules.0, &rules.1, RED, &shown), world);
    }
}

// covers: ADV-FOG-006, GAM-TEM-004
#[test]
fn another_players_hero_has_its_types_starting_army_in_a_world() {
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        let mut state = base(&rules);
        state.heroes[1].formation = Formation::Tight;
        state.heroes[1].tactics = true;
        let world = world_of(&rules, &state, RED);
        let ids: Vec<u16> = world.heroes().iter().map(|hero| hero.id.raw()).collect();
        assert_eq!(ids, if faithful { vec![1, 2, 4] } else { vec![1, 2] });
        let own = world.hero(HeroId::new(1)).unwrap();
        assert_eq!(own, state.hero(HeroId::new(1)).unwrap());
        let blue = world.hero(HeroId::new(2)).unwrap();
        assert_eq!(blue.army, [stack(0, PIKEMAN, 10), stack(1, PEASANT, 30)]);
        assert_eq!(
            (blue.formation, blue.tactics, blue.listed),
            (Formation::Loose, false, 0)
        );
        if faithful {
            assert_eq!(world.hero(HeroId::new(4)).unwrap().listed, 1);
        }
        // A hero of no known type: no army.
        let typeless = state.world(
            &rules.0,
            &rules.1,
            RED,
            &WorldShown {
                hero_type: &|_| None,
                ..SHOWN
            },
        );
        assert!(typeless.hero(HeroId::new(2)).unwrap().army.is_empty());
        // An army the game shows (an ally's, a meeting's; since E12 T32 its quick view's) is
        // kept; its formation is not.
        let army = vec![stack(0, PEASANT, 50)];
        let shown = state.world(
            &rules.0,
            &rules.1,
            RED,
            &WorldShown {
                army: &|hero| (hero == HeroId::new(2)).then(|| army.clone()),
                ..SHOWN
            },
        );
        let blue = shown.hero(HeroId::new(2)).unwrap();
        assert_eq!(blue.army, army);
        assert_eq!((blue.formation, blue.tactics), (Formation::Loose, false));
    }
}

// covers: ADV-VIS-001, ADV-VIS-003, ADV-VIS-006
#[test]
fn a_world_moves_the_objects_tables_and_keeps_its_viewers_knowledge() {
    let rules = world_rules(false);
    let mut state = base(&rules);
    let objects = state.map().objects().len();
    // Red's and blue's purchases, keys and Obelisks' marks (red's of the near Obelisk, number 1
    // of 2 in the game), red's and blue's knowledge (of objects they see, as in a game), red's
    // and blue's heroes' marks, an emptied and a sold entry on a seen and an unseen object.
    let mut flags = Flags::NONE;
    flags.buy(RED, WOOD_PILE);
    flags.buy(BLUE, MONSTER);
    flags.give_key(RED, 2);
    flags.give_key(BLUE, 1);
    flags.mark_obelisk(bit(RED), 1, 2);
    flags.mark_obelisk(bit(BLUE), 0, 2);
    state.flags = Some(Arc::new(flags));
    let mut visits = Visits::new(objects, 2);
    visits.learn(RED, SEER);
    visits.learn(BLUE, SEER);
    visits.mark(HeroId::new(1), OBELISK);
    visits.mark(HeroId::new(2), OBELISK);
    visits.empty(SEER);
    visits.see_emptied(RED, SEER);
    visits.empty(FAR_PILE);
    visits.sell(SEER, 1);
    visits.sell(FAR_PILE, 0);
    state.visits = Some(Arc::new(visits));
    // A monster's fraction; the heroes' marks and day spells; red's garrison hero in town B.
    state.fractions.set(MONSTER_AT, Some(3));
    let marks = [1, 2, 9].map(|hero| (HeroId::new(hero), VisitMarks::default()));
    state.visited = Some(Arc::new(HeldMarks {
        marks: marks.to_vec(),
        ..HeldMarks::default()
    }));
    // Every hero on the map turned down (ADV-MOV-017).
    for hero in state.heroes.clone() {
        assert!(state.face(hero.id, (p(0, 0), p(0, 1))));
    }
    state.day_spells = Some(Arc::new(vec![(HeroId::new(9), DaySpells::default())]));
    let mut garrisoned = state.heroes[2].clone();
    garrisoned.id = HeroId::new(9);
    garrisoned.owner = RED;
    state.town_heroes = Some(Arc::new(vec![(TownId::new(1), garrisoned)]));
    check_properties(&rules, &state);
    let world = world_of(&rules, &state, RED);
    // Without the quirk red's world holds: the monster (0), the sawmill (1), town A's placeholder
    // (2), town B (3), the Seer's Hut (4), the Obelisk (5), the blocker (6).
    let (seer, obelisk) = (4, 5);
    // The fraction is hidden (E31 T6e2); the emptied mark red knows is kept, the sold entry of a
    // window not open is not.
    assert_eq!(world.fractions.get(0), None);
    let visits = world.visits().unwrap();
    assert!(visits.knows(RED, seer) && !visits.knows(BLUE, seer));
    assert!(visits.is_marked(HeroId::new(1), obelisk));
    assert!(!visits.is_marked(HeroId::new(2), obelisk));
    assert!(visits.is_emptied(seer) && !visits.is_sold(seer, 1));
    let open = state.world(
        &rules.0,
        &rules.1,
        RED,
        &WorldShown {
            window: Some(SEER),
            ..SHOWN
        },
    );
    assert!(open.visits().unwrap().is_sold(seer, 1));
    let flags = world.flags.as_deref().unwrap();
    assert_eq!(flags.bought(RED).collect::<Vec<_>>(), [WOOD_PILE]);
    assert_eq!(flags.bought(BLUE).count(), 0);
    assert_eq!((flags.keys(RED), flags.keys(BLUE)), (1 << 2, 0));
    assert_eq!(world.map().obelisks(), [obelisk]);
    assert!(flags.has_obelisk(RED, 0) && !flags.has_obelisk(BLUE, 0));
    let marks: Vec<u16> = world
        .visited
        .as_deref()
        .unwrap()
        .marks
        .iter()
        .map(|(h, _)| h.raw())
        .collect();
    assert_eq!(marks, [1, 9]);
    // The heroes on its map face as they do, another's too; one red does not see has none.
    for hero in &state.heroes {
        let seen = world.hero(hero.id).is_some();
        assert_eq!(world.facing(hero.id), if seen { 4 } else { 2 });
    }
    assert!(world.day_spells.is_some());
    let garrisons: Vec<u16> = world.town_heroes().iter().map(|(t, _)| t.raw()).collect();
    assert_eq!(garrisons, [1]);
    // Blue's world: its key alone (no mark of a seen Obelisk), none of red's marks or spells.
    let blue = world_of(&rules, &state, BLUE);
    let flags = blue.flags.as_deref().unwrap();
    assert_eq!((flags.keys(BLUE), flags.obelisks(BLUE)), (1 << 1, 0));
    assert!(blue.day_spells.is_none());
    // A viewer that is not a player knows nothing.
    let nobody = world_of(&rules, &state, NOBODY);
    assert!(nobody.flags.is_none() && nobody.visits.is_none() && nobody.visited.is_none());
}

/// A grass map of 12 × 12 with the sea on columns 6 and on: boats, in row order, on (6, 0) (0),
/// (6, 1) (1), (7, 1) (2), (6, 3) (3), (7, 3) (4), (6, 4) (5), each explored by red, and (11, 11)
/// (6, unseen); red's hero 1 on (3, 2), blue's 2 on (5, 3).
fn sea_state(rules: &Rules) -> AdventureState {
    let mut rows = vec![String::from("gggggg~~~~~~"); 12];
    for (x, y) in [(6, 0), (6, 1), (7, 1), (6, 3), (7, 3), (6, 4), (11, 11)] {
        rows[y].replace_range(x..=x, "b");
    }
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let setup = world(
        &rows,
        1,
        vec![
            hero_at(1, 0, p(3, 2), &[PIKEMAN]),
            hero_at(2, 1, p(5, 3), &[PEASANT]),
        ],
    );
    let mut state = started(rules, &setup).unwrap();
    let records = &mut state.boats.as_mut().unwrap().records;
    let mut set = |index: usize, edit: &dyn Fn(&mut Boat)| {
        let mut boat = *records.get(index).unwrap();
        edit(&mut boat);
        records.set(index, Some(boat));
    };
    // Red's hero 1 is in boat 0; boat 2 left the map; blue's hero 2 is in boat 3, boarded
    // elsewhere; boat 4 is empty, red's last; boat 5 is empty, blue's last.
    set(0, &|boat| boat.aboard = true);
    set(2, &|boat| boat.gone = true);
    set(3, &|boat| {
        boat.aboard = true;
        boat.tile = p(11, 0);
    });
    set(4, &|boat| {
        boat.owner = Some(RED);
        boat.captain = Some(HeroId::new(1));
    });
    set(5, &|boat| {
        boat.owner = Some(BLUE);
        boat.captain = Some(HeroId::new(2));
    });
    state.heroes[0].boat = Some(0);
    state.heroes[1].boat = Some(3);
    state
}

// covers: ADV-FOG-008
#[test]
fn a_world_keeps_the_boats_its_viewer_sees_numbered_anew() {
    let rules = world_rules(false);
    let state = sea_state(&rules);
    check_properties(&rules, &state);
    let world = world_of(&rules, &state, RED);
    let boats: Vec<(usize, Boat)> = world.boats().map(|(n, boat)| (n, *boat)).collect();
    let boat = |n: usize| *state.boat(n).unwrap();
    // Kept in index order: red's hero's 0 as it is; 1; 3 on blue's hero's tile; 4 with red's
    // flag; 5 without blue's (2 left the map, 6 is unseen).
    let expected = [
        boat(0),
        boat(1),
        Boat {
            tile: p(5, 3),
            ..boat(3)
        },
        boat(4),
        Boat {
            owner: None,
            captain: None,
            ..boat(5)
        },
    ];
    assert_eq!(boats, expected.into_iter().enumerate().collect::<Vec<_>>());
    assert_eq!(world.hero(HeroId::new(1)).unwrap().boat, Some(0));
    assert_eq!(world.hero(HeroId::new(2)).unwrap().boat, Some(2));
    // A viewer that sees no boat: none.
    assert!(world_of(&rules, &state, NOBODY).boats.is_none());
}

/// An event on `(x, y)` firing for every colour, computers too, leaving the map after it fires,
/// giving `experience`.
fn event_on(rules: &Rules, (x, y): (u16, u16), experience: u32) -> ObjectSetup {
    let mut record = RewardRecord::default();
    record.hero.experience = experience;
    ObjectSetup {
        holds: Holds::Event(std::boxed::Box::new(EventSetup {
            record,
            colours: 0xFF,
            computer: true,
            remove: true,
        })),
        ..object(rules, Some("t:event"), (x, y), (1, 1))
    }
}

/// A grass map of 16 × 12 with the sea from column 6 on, the coast on column 5 (the map editor's
/// flag); red's hero 1 on (2, 2), blue's 2 on (0, 7); events on `events` (each giving
/// `experience`).
fn coast_state(rules: &Rules, events: &[(u16, u16)], experience: u32) -> AdventureState {
    let rows = vec!["gggggg~~~~~~~~~~"; 12];
    let mut setup = coasted(
        &rows,
        vec![
            hero_at(1, 0, p(2, 2), &[PIKEMAN]),
            hero_at(2, 1, p(0, 7), &[PEASANT]),
        ],
    );
    (setup.map.objects).extend(events.iter().map(|&at| event_on(rules, at, experience)));
    started(rules, &setup).unwrap()
}

// covers: ADV-SEA-003, ADV-FOG-007
#[test]
fn a_world_keeps_the_landings_its_viewers_explored_coast_refuses() {
    // AI-STUB-45 lifted (E31 T7a, AI-Q94): an event on the explored coast's (5, 2) refuses a
    // landing there in red's world as in the game (the path's fact), as an event that fires for
    // nobody and gives nothing; the one on the coast's (5, 11), unexplored, and the one on the
    // explored land's (3, 3), off the coast, are not kept.
    for faithful in [false, true] {
        let rules = world_rules(faithful);
        let events = [(5, 2), (5, 11), (3, 3)];
        let state = coast_state(&rules, &events, 100);
        let explored = |pos| state.explored(RED).is_some_and(|grid| grid.get(pos));
        assert!(explored(p(5, 2)) && explored(p(3, 3)) && !explored(p(5, 11)));
        check_properties(&rules, &state);
        let world = world_of(&rules, &state, RED);
        let free =
            |state: &AdventureState, at: Pos| state.free_coast(at, state.map().tile(at).unwrap());
        assert!(!free(&state, p(5, 2)) && !free(&world, p(5, 2)));
        assert!(free(&state, p(5, 3)) && free(&world, p(5, 3)));
        let kept = world.event_at(p(5, 2)).unwrap();
        let blank = EventSetup {
            record: RewardRecord::default(),
            colours: 0,
            computer: false,
            remove: false,
        };
        assert_eq!(world.map().objects()[kept].event(), Some(&blank));
        assert_eq!(world.firing_event(RED, p(5, 2)), None);
        assert!(world.map().events_at(p(3, 3)).is_empty());
        assert!(world.map().events_at(p(5, 11)).is_empty());
        // Red may not know what the events hold, nor the unexplored and the inland ones.
        let others = [
            coast_state(&rules, &events, 500),
            coast_state(&rules, &[(5, 2)], 100),
            coast_state(&rules, &[(5, 2), (5, 10)], 100),
        ];
        one_world(&rules, &state, &others);
        // Blue's world keeps those on the coast blue explored.
        let blue = world_of(&rules, &state, BLUE);
        for (x, y) in events {
            let ours = x == 5 && state.explored(BLUE).is_some_and(|grid| grid.get(p(x, y)));
            assert_eq!(blue.event_at(p(x, y)).is_some(), ours, "{x}, {y}");
        }
    }
}
