//! View Earth's and View Air's world view (ADV-INF-010, ADV-INF-011; E12 T34a, E12's increment 3
//! design note §48, decisions 73 to 75): each spell at each mastery names exactly its kinds, on
//! the tiles the caster's team has not explored, both levels, in tile order, a sight a tile under
//! `ADV-QUIRK-88` (a hero standing for its tile, D-99) and without it the object's sight before
//! the hero's (E12 decision 79); the owners of mines and towns and heroes, none for piles and
//! artifacts; an abandoned mine its own kind (`ADV-QUIRK-87`); a Spell Scroll never; at Expert
//! Earth every unexplored tile's ground and the flat objects with an unexplored tile.

use h3_content::{
    ArtifactClass, ArtifactDef, ArtifactSlotDef, ArtifactTypeId, ContentPack, Formation,
    HeroEffect, SpellCategory, SpellDef, SpellId, SpellSchoolDef,
};
use h3_heroes::ArtifactInstance;

use super::economy::{Rules, object};
use super::*;
use crate::ruleset::{AdventurePack, AdventureSpell, ObjectKindDef, ObjectTypeDef, Visit};
use crate::state::{FlatObject, SightKind, WorldGround, WorldSight, WorldView};
use crate::testing::{PEASANT, hero_at, key, movement_rules_with, started, world};

const RED: PlayerId = PlayerId::new(0);
const BLUE: PlayerId = PlayerId::new(1);
const WOOD: ResourceId = ResourceId::from_raw(0);
const GOLD: ResourceId = ResourceId::from_raw(1);
const RING: ArtifactTypeId = ArtifactTypeId::from_raw(0);
const SCROLL: ArtifactTypeId = ArtifactTypeId::from_raw(1);
const GUST: SpellId = SpellId::from_raw(0);

/// [`rules_in`] faithful (`ADV-QUIRK-88` on).
fn rules() -> Rules {
    rules_in(true)
}

/// [`movement_rules_with`] (`faithful` or strict) with a ring and a scroll artifact, one spell,
/// and the types the world view shows or leaves out: a placed artifact, a Spell Scroll, a sawmill,
/// an abandoned mine guarded by Peasants, a town and a gold mine `t:pond` that the part marks
/// flat, each entered.
fn rules_in(faithful: bool) -> Rules {
    movement_rules_with(
        faithful,
        16,
        |core: &mut ContentPack| {
            core.artifact_slots = vec![ArtifactSlotDef {
                key: key("t:finger"),
                name: "Finger".into(),
                count: 1,
                backpack: true,
            }];
            let artifact = |k: &str, slot: Option<&str>, effects| ArtifactDef {
                key: key(k),
                name: "Artifact".into(),
                class: ArtifactClass::Treasure,
                cost: vec![],
                slot: slot.map(key),
                war_machine: None,
                needs_skill: None,
                effects,
                parts: vec![],
                grail: false,
            };
            core.artifacts = vec![
                artifact("t:ring", Some("t:finger"), vec![]),
                artifact("t:scroll", None, vec![HeroEffect::Scroll]),
            ];
            core.spell_schools = vec![SpellSchoolDef {
                key: key("t:air"),
                name: "Air".into(),
                protection_rank: 0,
            }];
            core.spells = vec![SpellDef {
                key: key("t:gust"),
                name: "Spell".into(),
                category: SpellCategory::Combat,
                level: 1,
                schools: vec![key("t:air")],
                cost: [5, 4, 4, 4],
                power: 10,
                effect: [10, 10, 20, 30],
                granted_by_name_only: false,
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
            let mine = |resource: &str| ObjectKindDef::Mine {
                resource: key(resource),
                daily: 1,
                battle_terrain: None,
            };
            part.object_types.extend([
                ty("t:artifact", ObjectKindDef::Artifact { classes: None }),
                ty("t:spell_scroll", ObjectKindDef::Scroll),
                ty("t:sawmill", mine("t:wood")),
                ty("t:pond", mine("t:gold")),
                ty(
                    "t:abandoned",
                    ObjectKindDef::AbandonedMine {
                        guards: key("t:peasant"),
                        count: [100, 200],
                        battle_terrain: None,
                    },
                ),
                ty(
                    "t:town",
                    ObjectKindDef::Town {
                        boat_offsets: Vec::new(),
                    },
                ),
            ]);
            part.flat = vec![key("t:pond")];
        },
    )
}

/// An object of type `k` at `at`, `owner`'s, holding `holds`.
fn placed(rules: &Rules, k: &str, at: Pos, owner: Option<PlayerId>, holds: Holds) -> ObjectSetup {
    ObjectSetup {
        anchor: at,
        owner,
        holds,
        ..object(rules, at.x, at.y, k)
    }
}

/// Red's hero 1 on [`RED_START`]; blue's hero 2 underground at (15, 0) and its hero 3 on its own
/// sawmill's entrance; a road on row 6 of the surface, a river at (5, 3), the underground swamp.
/// The objects by index: a wood pile beside red's hero (0, explored), a gold pile (1), blue's
/// sawmill under its hero 3 (2), a neutral sawmill (3), blue's abandoned mine (4), a ring (5), a
/// Spell Scroll (6), blue's town (7) and a neutral one (8) underground, a neutral flat `t:pond`
/// underground (9).
fn view_world(rules: &Rules) -> AdventureState {
    view_world_with(rules, Vec::new())
}

/// [`view_world`] with the `extra` heroes too.
fn view_world_with(rules: &Rules, extra: Vec<HeroSetup>) -> AdventureState {
    let mut rows = vec!["gggggggggggggggg"; 6];
    rows.extend(["dddddddddddddddd", "gggggggggggggggg"]);
    rows.extend(["wwwwwwwwwwwwwwww"; 8]);
    let at = |x, y, level| Pos::new(x, y, level);
    let mut heroes = vec![
        hero_at(1, 0, RED_START, &[PEASANT]),
        hero_at(2, 1, at(15, 0, 1), &[PEASANT]),
        hero_at(3, 1, BLUE_MINE, &[PEASANT]),
    ];
    heroes.extend(extra);
    let mut setup = world(&rows, 2, heroes);
    let river = rules.1.river_by_key("t:clear_river");
    setup.map.tiles[3 * 16 + 5].river = river;
    let none = Holds::Nothing;
    let town = || Holds::Town {
        formation: Formation::Loose,
    };
    setup.map.objects = vec![
        placed(rules, "t:wood_pile", at(1, 6, 0), None, none.clone()),
        placed(rules, "t:gold_pile", at(10, 5, 0), None, none.clone()),
        placed(rules, "t:sawmill", BLUE_MINE, Some(BLUE), none.clone()),
        placed(rules, "t:sawmill", at(14, 4, 0), None, none.clone()),
        placed(
            rules,
            "t:abandoned",
            ABANDONED,
            Some(BLUE),
            Holds::Resources(vec![GOLD]),
        ),
        placed(
            rules,
            "t:artifact",
            at(11, 6, 0),
            None,
            Holds::Artifact(RING.into()),
        ),
        placed(
            rules,
            "t:spell_scroll",
            at(13, 6, 0),
            None,
            Holds::Artifact(ArtifactInstance::scroll(SCROLL, GUST)),
        ),
        placed(rules, "t:town", BLUE_TOWN, Some(BLUE), town()),
        placed(rules, "t:town", at(2, 5, 1), None, town()),
        placed(rules, "t:pond", POND, None, none),
    ];
    let castle = rules.0.faction_by_key("t:castle").unwrap();
    setup.town_factions = vec![castle, castle];
    setup.garrisons = vec![Vec::new(), Vec::new()];
    started(rules, &setup).unwrap()
}

/// Red's hero's start, in the surface's bottom left corner.
const RED_START: Pos = Pos::new(0, 7, 0);

/// Blue's sawmill's entrance, where its hero 3 stands.
const BLUE_MINE: Pos = Pos::new(12, 2, 0);

/// Blue's abandoned mine's entrance.
const ABANDONED: Pos = Pos::new(9, 1, 0);

/// Blue's town's entrance, underground.
const BLUE_TOWN: Pos = Pos::new(6, 1, 1);

/// The flat `t:pond`'s entrance, underground.
const POND: Pos = Pos::new(8, 3, 1);

/// Red's view of `effect` at `mastery`.
fn red_view(
    rules: &Rules,
    state: &AdventureState,
    effect: AdventureSpell,
    mastery: u8,
) -> WorldView {
    state.world_view((&rules.0, &rules.1), RED, (effect, mastery))
}

/// The sights' tiles, kinds and owners.
fn sights(view: &WorldView) -> Vec<(Pos, SightKind, Option<PlayerId>)> {
    view.sights
        .iter()
        .map(|s| (s.pos, s.kind, s.owner))
        .collect()
}

// covers: ADV-INF-010
#[test]
fn view_earth_shows_the_piles_from_advanced_the_mines_and_at_expert_the_ground_and_flat() {
    let rules = rules();
    let state = view_world(&rules);
    let explored = state.explored(RED).unwrap();
    // The wood pile beside red's hero is explored, every other object is not.
    assert!(explored.get(Pos::new(1, 6, 0)) && !explored.get(Pos::new(9, 1, 0)));
    let at = |x, y, level| Pos::new(x, y, level);
    let piles = vec![(at(10, 5, 0), SightKind::Pile(GOLD), None)];
    for mastery in [0, 1] {
        let view = red_view(&rules, &state, AdventureSpell::ViewEarth, mastery);
        assert_eq!(sights(&view), piles, "{mastery}");
        assert!(view.ground.is_empty() && view.flat.is_empty());
    }
    // From Advanced the mines in tile order, their owners: blue's sawmill under its hero 3 left
    // out (the hero stands for the tile under `ADV-QUIRK-88`, D-99), the abandoned mine without
    // its resource.
    let mines = vec![
        (ABANDONED, SightKind::AbandonedMine, Some(BLUE)),
        (at(14, 4, 0), SightKind::Mine(WOOD), None),
        (at(10, 5, 0), SightKind::Pile(GOLD), None),
        (POND, SightKind::Mine(GOLD), None),
    ];
    let advanced = red_view(&rules, &state, AdventureSpell::ViewEarth, 2);
    assert_eq!(sights(&advanced), mines);
    assert!(advanced.ground.is_empty() && advanced.flat.is_empty());
    // At Expert the same, every unexplored tile's ground in tile order and the flat pond.
    let expert = red_view(&rules, &state, AdventureSpell::ViewEarth, 3);
    assert_eq!(sights(&expert), mines);
    let all = 16 * 8 * 2;
    assert_eq!(expert.ground.len(), all - explored.count() as usize);
    let map = state.map();
    for pair in expert.ground.windows(2) {
        let key = |g: &WorldGround| (g.pos.level, g.pos.y, g.pos.x);
        assert!(key(&pair[0]) < key(&pair[1]));
    }
    for ground in &expert.ground {
        let tile = map.tile(ground.pos).unwrap();
        assert!(!explored.get(ground.pos));
        assert_eq!(
            (ground.terrain, ground.road, ground.river),
            (tile.terrain, tile.road, tile.river)
        );
    }
    let find = |pos| expert.ground.iter().find(|g| g.pos == pos).copied();
    assert!(find(at(15, 6, 0)).unwrap().road.is_some());
    assert!(find(at(5, 3, 0)).unwrap().river.is_some());
    assert_ne!(
        find(at(0, 0, 1)).unwrap().terrain,
        find(at(0, 0, 0)).unwrap().terrain
    );
    assert_eq!(find(RED_START), None);
    let pond = &map.objects()[9];
    assert_eq!(
        expert.flat,
        [FlatObject {
            object_type: rules.1.object_type_by_key("t:pond").unwrap(),
            anchor: POND,
            blocked: pond.blocked,
            visitable: pond.visitable,
            drawn: pond.drawn,
        }]
    );
}

// covers: ADV-INF-011
#[test]
fn view_air_shows_the_artifacts_from_advanced_the_heroes_and_at_expert_the_towns() {
    let rules = rules();
    let state = view_world(&rules);
    let at = |x, y, level| Pos::new(x, y, level);
    // Never the Spell Scroll at (13, 6), never red's own explored hero, never ground.
    let artifact = (at(11, 6, 0), SightKind::Artifact, None);
    for mastery in [0, 1] {
        let view = red_view(&rules, &state, AdventureSpell::ViewAir, mastery);
        assert_eq!(sights(&view), [artifact], "{mastery}");
    }
    let heroes = vec![
        (BLUE_MINE, SightKind::Hero, Some(BLUE)),
        artifact,
        (at(15, 0, 1), SightKind::Hero, Some(BLUE)),
    ];
    assert_eq!(
        sights(&red_view(&rules, &state, AdventureSpell::ViewAir, 2)),
        heroes
    );
    let expert = red_view(&rules, &state, AdventureSpell::ViewAir, 3);
    assert_eq!(
        sights(&expert),
        [
            heroes[0],
            heroes[1],
            heroes[2],
            (BLUE_TOWN, SightKind::Town, Some(BLUE)),
            (at(2, 5, 1), SightKind::Town, None),
        ]
    );
    assert!(expert.ground.is_empty() && expert.flat.is_empty());
}

// covers: ADV-INF-010, ADV-INF-011
#[test]
fn another_effect_or_an_explored_tile_shows_nothing() {
    let rules = rules();
    let state = view_world(&rules);
    for effect in [AdventureSpell::Visions, AdventureSpell::Disguise] {
        assert_eq!(red_view(&rules, &state, effect, 3), WorldView::default());
    }
    // Blue's own view: its explored tiles hold its heroes and its sawmill; its view of the gold
    // pile is red's if it has not explored it.
    let blue = state.world_view((&rules.0, &rules.1), BLUE, (AdventureSpell::ViewAir, 2));
    let explored = state.explored(BLUE).unwrap();
    assert!(explored.get(BLUE_MINE));
    assert!(
        blue.sights
            .iter()
            .all(|s| s.pos != BLUE_MINE && !explored.get(s.pos))
    );
    assert!(blue.sights.contains(&WorldSight {
        pos: RED_START,
        kind: SightKind::Hero,
        owner: Some(RED),
    }));
}

// covers: ADV-INF-010
#[test]
fn an_abandoned_mine_is_a_sight_of_its_own_with_its_owner_never_its_resource() {
    // A-73, `ADV-QUIRK-87` (E12 decision 75): the original draws it with the wood pile's symbol;
    // the engine names it, never the gold it was drawn to produce.
    let rules = rules();
    let state = view_world(&rules);
    let view = red_view(&rules, &state, AdventureSpell::ViewEarth, 2);
    let sight = view.sights.iter().find(|s| s.pos == ABANDONED).unwrap();
    assert_eq!(
        (sight.kind, sight.owner),
        (SightKind::AbandonedMine, Some(BLUE))
    );
    assert_eq!(state.production(&rules.1, 4).map(|(r, _)| r), Some(GOLD));
}

// covers: ADV-INF-010
#[test]
fn a_flat_object_shows_while_a_tile_of_it_is_unexplored() {
    // The original draws each unexplored cell of a flat picture: an object half explored is
    // shown, one wholly explored is in the observation already; a sawmill is not flat.
    let rules = rules();
    let flat_world = |objects: Vec<ObjectSetup>| {
        let mut setup = world(
            &["gggggggggggggggg"; 16],
            2,
            vec![
                hero_at(1, 0, RED_START, &[PEASANT]),
                hero_at(2, 1, Pos::new(15, 0, 1), &[PEASANT]),
            ],
        );
        setup.map.objects = objects;
        started(&rules, &setup).unwrap()
    };
    let explored = flat_world(Vec::new()).explored(RED).unwrap().clone();
    let edge = (0..16).find(|&x| !explored.get(Pos::new(x, 7, 0))).unwrap();
    let (half, inside) = (Pos::new(edge, 7, 0), Pos::new(1, 5, 0));
    let left = |pos: Pos| Pos::new(pos.x - 1, pos.y, pos.level);
    assert!(explored.get(left(half)) && explored.get(inside) && explored.get(left(inside)));
    // Two tiles each: the anchor and its left neighbour.
    let two = |anchor| ObjectSetup {
        blocked: TileMask::from_bits(0b11),
        ..placed(&rules, "t:pond", anchor, None, Holds::Nothing)
    };
    let state = flat_world(vec![
        two(half),
        two(inside),
        placed(&rules, "t:sawmill", Pos::new(9, 1, 0), None, Holds::Nothing),
    ]);
    let view = red_view(&rules, &state, AdventureSpell::ViewEarth, 3);
    let pond = rules.1.object_type_by_key("t:pond").unwrap();
    let shown: Vec<_> = (view.flat.iter())
        .map(|f| (f.object_type, f.anchor, f.blocked))
        .collect();
    assert_eq!(shown, [(pond, half, TileMask::from_bits(0b11))]);
}

// covers: ADV-INF-010
#[test]
fn a_hero_on_a_mine_s_entrance_hides_it_under_adv_quirk_88_or_leaves_it_shown_without_it() {
    // D-99, E12 decision 79: the original's symbol reads the tile's class, the hero's, so under
    // `faithful` blue's sawmill under its hero 3 shows nothing to Advanced View Earth (no hero
    // there before Advanced Air); under `strict-fixed` the mine is shown with its owner, in tile
    // order (VCMI's object list).
    let mine = (BLUE_MINE, SightKind::Mine(WOOD), Some(BLUE));
    for faithful in [true, false] {
        let rules = rules_in(faithful);
        let state = view_world(&rules);
        let view = red_view(&rules, &state, AdventureSpell::ViewEarth, 2);
        let at_mine: Vec<_> = (sights(&view).into_iter())
            .filter(|&(pos, ..)| pos == BLUE_MINE)
            .collect();
        let expected = if faithful { vec![] } else { vec![mine] };
        assert_eq!(at_mine, expected, "{faithful}");
        if !faithful {
            assert_eq!(
                sights(&view),
                [
                    (ABANDONED, SightKind::AbandonedMine, Some(BLUE)),
                    mine,
                    (Pos::new(14, 4, 0), SightKind::Mine(WOOD), None),
                    (Pos::new(10, 5, 0), SightKind::Pile(GOLD), None),
                    (POND, SightKind::Mine(GOLD), None),
                ]
            );
        }
    }
}

// covers: ADV-INF-011
#[test]
fn a_hero_on_a_town_s_entrance_stands_for_it_under_adv_quirk_88_or_follows_it_without_it() {
    // Blue's hero 4 in its town's entrance: Expert View Air shows the hero alone there under
    // `faithful` (D-99), the town and then the hero under `strict-fixed` (E12 decision 79).
    let town = (BLUE_TOWN, SightKind::Town, Some(BLUE));
    let hero = (BLUE_TOWN, SightKind::Hero, Some(BLUE));
    for faithful in [true, false] {
        let rules = rules_in(faithful);
        let state = view_world_with(&rules, vec![hero_at(4, 1, BLUE_TOWN, &[PEASANT])]);
        let view = red_view(&rules, &state, AdventureSpell::ViewAir, 3);
        let at_town: Vec<_> = (sights(&view).into_iter())
            .filter(|&(pos, ..)| pos == BLUE_TOWN)
            .collect();
        let expected = if faithful {
            vec![hero]
        } else {
            vec![town, hero]
        };
        assert_eq!(at_town, expected, "{faithful}");
        // Tile order around it either way: blue's hero 2 before, the neutral town after.
        let around: Vec<_> = (view.sights.iter())
            .map(|s| s.pos)
            .filter(|pos| pos.level == 1)
            .collect();
        let mut tiles = vec![Pos::new(15, 0, 1), BLUE_TOWN, Pos::new(2, 5, 1)];
        if !faithful {
            tiles.insert(1, BLUE_TOWN);
        }
        assert_eq!(around, tiles, "{faithful}");
    }
}

/// The marks' tiles and owners.
fn marks(view: &WorldView) -> Vec<(Pos, Option<PlayerId>)> {
    view.marks.iter().map(|m| (m.pos, m.owner)).collect()
}

// covers: ADV-INF-010, ADV-INF-011
#[test]
fn the_world_view_s_minimap_marks_every_tile_a_shown_mine_or_town_is_recorded_on() {
    // `minimap_draw` 0x412C40 with the cast's flags reads each tile's class: the whole footprint of
    // a mine (Earth from Advanced) or a town (Air at Expert) in its owner's colour, a hero's tile
    // (Air from Advanced) in the hero's; a tile records one object (0x505610).
    let row = u32::from(TileMask::COLUMNS);
    // Three tiles wide and two high, entered in the middle of the front.
    let wide = 0b111 | 0b111 << row;
    let building = |rules: &Rules, k: &str, at: Pos, owner, holds| ObjectSetup {
        blocked: TileMask::from_bits(wide & !0b10),
        visitable: TileMask::from_bits(0b10),
        scenery: Scenery::Ownable,
        ..placed(rules, k, at, owner, holds)
    };
    let at = |x, y| Pos::new(x, y, 0);
    let mine = at(12, 4);
    let town = Pos::new(9, 4, 1);
    for faithful in [true, false] {
        let rules = rules_in(faithful);
        let nothing = Holds::Nothing;
        let mut setup = world(
            &["gggggggggggggggg"; 16],
            2,
            vec![
                hero_at(1, 0, RED_START, &[PEASANT]),
                hero_at(2, 1, at(11, 4), &[PEASANT]),
                hero_at(3, 1, Pos::new(8, 4, 1), &[PEASANT]),
            ],
        );
        // A rock over a back tile gives way to the mine, and on the next one, where only its picture
        // lies, no tile records it; a pile's entrance on another takes it; the neutral mine placed
        // later takes the one tile both block.
        setup.map.objects = vec![
            building(&rules, "t:sawmill", mine, Some(BLUE), nothing.clone()),
            ObjectSetup {
                object_type: None,
                visitable: TileMask::default(),
                drawn: TileMask::from_bits(0b10),
                scenery: Scenery::Mountain,
                ..placed(&rules, "t:sawmill", at(11, 3), None, nothing.clone())
            },
            placed(&rules, "t:gold_pile", at(12, 3), None, nothing.clone()),
            ObjectSetup {
                blocked: TileMask::from_bits(0b1101),
                visitable: TileMask::from_bits(0b10),
                scenery: Scenery::Ownable,
                ..placed(&rules, "t:sawmill", at(10, 4), None, nothing)
            },
            building(
                &rules,
                "t:town",
                town,
                Some(BLUE),
                Holds::Town {
                    formation: Formation::Loose,
                },
            ),
        ];
        setup.town_factions = vec![rules.0.faction_by_key("t:castle").unwrap()];
        setup.garrisons = vec![Vec::new()];
        let state = started(&rules, &setup).unwrap();
        let explored = state.explored(RED).unwrap();
        assert!(!explored.get(at(7, 4)), "the footprints lie in the dark");
        let view = |effect, mastery| marks(&red_view(&rules, &state, effect, mastery));
        let (earth, air) = (AdventureSpell::ViewEarth, AdventureSpell::ViewAir);
        assert_eq!((view(earth, 1), view(air, 1)), (vec![], vec![]));
        // Blue's mine: its back row's two tiles left, its front's; the hero in its entrance hides
        // that tile under `ADV-QUIRK-88`. The later mine: from (7, 4) to (10, 4).
        let blues = Some(BLUE);
        let mut want = vec![(at(10, 3), blues), (at(11, 3), blues)];
        want.extend([(7, None), (8, None), (9, None), (10, None)].map(|(x, o)| (at(x, 4), o)));
        want.extend((!faithful).then_some((at(11, 4), blues)));
        want.push((at(12, 4), blues));
        assert_eq!(view(earth, 2), want, "{faithful}");
        assert_eq!(view(earth, 3), want, "{faithful}");
        // The heroes alone, then the town's tiles too, the one in its entrance the hero's.
        let heroes = [(at(11, 4), blues), (Pos::new(8, 4, 1), blues)];
        assert_eq!(view(air, 2), heroes);
        let mut want = vec![heroes[0]];
        want.extend(
            [3, 4]
                .iter()
                .flat_map(|&y| [7, 8, 9].map(|x| (Pos::new(x, y, 1), blues))),
        );
        assert_eq!(view(air, 3), want);
    }
}

// covers: ADV-INF-010
#[test]
fn a_mine_half_explored_is_marked_where_it_is_not_though_its_entrance_is_seen() {
    let rules = rules();
    let world_of = |objects: Vec<ObjectSetup>| {
        let heroes = vec![
            hero_at(1, 0, RED_START, &[PEASANT]),
            hero_at(2, 1, Pos::new(15, 0, 1), &[PEASANT]),
        ];
        let mut setup = world(&["gggggggggggggggg"; 16], 2, heroes);
        setup.map.objects = objects;
        started(&rules, &setup).unwrap()
    };
    let explored = world_of(Vec::new()).explored(RED).unwrap().clone();
    let edge = (0..16).find(|&x| !explored.get(Pos::new(x, 7, 0))).unwrap();
    // The anchor in the dark, the entrance beside it explored.
    let state = world_of(vec![ObjectSetup {
        visitable: TileMask::from_bits(0b10),
        scenery: Scenery::Ownable,
        ..placed(
            &rules,
            "t:sawmill",
            Pos::new(edge, 7, 0),
            Some(BLUE),
            Holds::Nothing,
        )
    }]);
    let view = red_view(&rules, &state, AdventureSpell::ViewEarth, 2);
    assert_eq!(sights(&view), []);
    assert_eq!(marks(&view), [(Pos::new(edge, 7, 0), Some(BLUE))]);
}
