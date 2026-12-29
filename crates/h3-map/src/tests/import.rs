//! Tests of the import (E08 T5a, T6a) with the original packs' rules: the static layer, the
//! players and placed heroes, each typed error and unsupported case, the code tables against the
//! packs, and parse, import and validation together on arbitrary bytes.

use std::sync::{Arc, LazyLock};

use h3_adventure::{
    ArtifactInstance, Guards, Holds, ObjectSetup, Pos as TilePos, PrimarySkill, Scenery,
    ScholarGift, TileMask,
};
use h3_content::{Formation, HeroEffect, ResourceId};
use h3_contracts::{ArmyStack, HeroSex, PlayerId};
use h3_game::{GameRuleset, HeroArmy, HeroDetailsSetup, HeroLook, PlayerSetup};
use h3_pack_adventure::{ORIGINAL_PACKS, compile};
use proptest::prelude::*;

use super::encode::encode;
use super::sample;
use super::strategy::{raw_map, version};
use crate::import::codes;
use crate::model::{
    Artifacts, Bits, Body, CustomHero, DisposedHero, EventBody, HeroBody, Message, MonsterBody,
    MonsterTreasure, Object, Player, Pos, RawMap, Rewards, Stack, Teams, Template, Text, Tile,
    Version,
};
use crate::{ImportError, Limits, Unsupported, import, import_map, parse};

/// The rules of RoE to SoD, or of RoE alone.
fn rules(packs: usize) -> GameRuleset {
    rules_of(&ORIGINAL_PACKS[..packs])
}

/// The rules of these adventure packs, the first of the original packs, with the original
/// battle and town packs beside them.
fn rules_of(adventure: &[(&str, &str)]) -> GameRuleset {
    let packs = adventure.len();
    let (core, part) = compile(adventure, "base:faithful").unwrap();
    let battle = h3_pack_battle::compile(
        &[
            h3_pack_battle::BASE_PACK,
            h3_pack_battle::AB_PACK,
            h3_pack_battle::SOD_PACK,
        ][..packs],
        "base:faithful",
    )
    .unwrap();
    let towns =
        h3_pack_towns::compile(&h3_pack_towns::ORIGINAL_PACKS[..packs], "base:faithful").unwrap();
    GameRuleset::new(
        Arc::new(core),
        Arc::new(part),
        Arc::new(battle),
        Arc::new(towns),
    )
    .unwrap()
}

pub(super) static SOD: LazyLock<GameRuleset> = LazyLock::new(|| rules(3));
/// RoE's rules alone (E08 T56: the writer's RoE maps).
pub(super) static ROE: LazyLock<GameRuleset> = LazyLock::new(|| rules(1));

/// A template mask in the file's encoding marking these `(column, row)` tiles of the anchor:
/// bit `j` of byte `i` is the tile `7 − j` columns left of and `5 − i` rows above it.
fn file_mask(tiles: &[(u8, u8)]) -> [u8; 6] {
    let mut mask = [0u8; 6];
    for &(column, row) in tiles {
        let bit = 47 - (8 * usize::from(row) + usize::from(column));
        mask[bit / 8] |= 1 << (bit % 8);
    }
    mask
}

/// A template of `class` blocking `blocked` and visited from `visitable`.
pub(super) fn template(class: u32, blocked: &[(u8, u8)], visitable: &[(u8, u8)]) -> Template {
    Template {
        def: Text(b"obj.def".to_vec()),
        passable: file_mask(blocked).map(|b| !b),
        visitable: file_mask(visitable),
        class,
        ..Template::default()
    }
}

pub(super) fn object(x: u8, y: u8, template: u32, body: Body) -> Object {
    Object {
        pos: Pos { x, y, z: 0 },
        template,
        body,
    }
}

/// A 3 × 3 SoD map: red plays, the tiles are dirt with grass and roads and rivers at (1, 0);
/// a blocker anchored at (2, 2) blocks it and the tile left of it and is visited from (2, 1);
/// a hero object anchored at (2, 0), so red's Orrin (type 0) stands on (1, 0), with
/// stone golems in slot 2 and obsidian gargoyles in slot 5; its template is the editor's
/// (visited one column left).
pub(super) fn map() -> RawMap {
    let mut m = sample(Version::Sod);
    m.header.size = 3;
    m.terrain.size = 3;
    m.terrain.tiles = vec![Tile::default(); 9];
    m.terrain.tiles[1] = Tile {
        terrain: 2,
        road: 3,
        river: 4,
        ..Tile::default()
    };
    m.templates = vec![
        template(118, &[(0, 0), (1, 0)], &[(0, 1)]),
        template(34, &[(1, 0)], &[(1, 0)]),
    ];
    let mut army = vec![None; 7];
    army[2] = Some(Stack {
        creature: 32,
        count: 9,
    });
    army[5] = Some(Stack {
        creature: 31,
        count: 4,
    });
    m.objects = vec![
        object(2, 2, 0, Body::None),
        object(
            2,
            0,
            1,
            Body::Hero(Box::new(HeroBody {
                owner: 0,
                hero_type: 0,
                army: Some(army),
                sex: 0xFF,
                ..HeroBody::default()
            })),
        ),
    ];
    m
}

fn import_err(edit: impl FnOnce(&mut RawMap)) -> ImportError {
    let mut m = map();
    edit(&mut m);
    import(&m, &SOD).unwrap_err()
}

// covers: ADV-OBJ-001
#[test]
fn imports_the_static_layer_players_and_a_placed_hero() {
    let core = SOD.core();
    let part = SOD.adventure();
    let setup = import(&map(), &SOD).unwrap();
    let kinds = |players: &[PlayerSetup]| -> Vec<(u8, bool)> {
        players.iter().map(|p| (p.colour, p.human)).collect()
    };
    assert_eq!(kinds(&setup.players), [(0, true)]);
    let s = &setup.map;
    assert_eq!((s.width, s.height, s.levels, s.tiles.len()), (3, 3, 1, 9));
    let dirt = core.terrain_by_key("base:dirt");
    assert!(
        s.tiles
            .iter()
            .enumerate()
            .all(|(i, t)| i == 1
                || (Some(t.terrain) == dirt && t.road.is_none() && t.river.is_none()))
    );
    assert_eq!(Some(s.tiles[1].terrain), core.terrain_by_key("base:grass"));
    assert_eq!(s.tiles[1].road, part.road_by_key("base:cobblestone_road"));
    assert_eq!(s.tiles[1].river, part.river_by_key("base:lava_river"));
    // The hero is not a static object.
    assert_eq!(s.objects.len(), 1);
    let blocker = s.objects[0].clone();
    assert_eq!(blocker.anchor, TilePos::new(2, 2, 0));
    assert_eq!(blocker.blocked, TileMask::from_bits(0b11));
    assert_eq!(blocker.visitable, TileMask::from_bits(1 << 8));
    assert_eq!((blocker.object_type, blocker.amount), (None, None));
    assert_eq!(blocker.scenery, Scenery::Other);
    assert_eq!(import_map(&map(), &SOD).unwrap(), setup.map);

    let [hero] = setup.heroes.as_slice() else {
        panic!("one hero expected");
    };
    assert_eq!(hero.hero_type, core.hero_type_by_key("base:orrin"));
    assert_eq!(hero.owner, PlayerId::new(0));
    assert_eq!(hero.pos, TilePos::new(1, 0, 0));
    let creature = |key| core.creature_by_key(key).unwrap();
    assert_eq!(
        hero.army,
        HeroArmy::Custom(vec![
            ArmyStack {
                slot: 2,
                creature: creature("base:stone_golem"),
                count: 9,
            },
            ArmyStack {
                slot: 5,
                creature: creature("base:obsidian_gargoyle"),
                count: 4,
            },
        ])
    );
    assert_eq!(setup.validate(&SOD), Ok(()));
}

#[test]
fn players_are_the_colours_that_play_in_order() {
    let mut m = map();
    m.players[0].human = false;
    m.players[3] = m.players[0].clone();
    m.players[6].human = true;
    let setup = import(&m, &SOD).unwrap();
    let colours: Vec<u8> = setup.players.iter().map(|p| p.colour).collect();
    assert_eq!(colours, [0, 3, 6]);
    // Owned by blue (colour 3), the second player.
    if let Body::Hero(h) = &mut m.objects[1].body {
        h.owner = 3;
    }
    assert_eq!(import(&m, &SOD).unwrap().heroes[0].owner, PlayerId::new(1));
}

#[test]
fn a_hero_without_stacks_of_its_own_takes_its_starting_army() {
    for army in [None, Some(vec![None; 7])] {
        let mut m = map();
        if let Body::Hero(h) = &mut m.objects[1].body {
            h.army = army;
        }
        let setup = import(&m, &SOD).unwrap();
        assert_eq!(setup.heroes[0].army, HeroArmy::Starting);
        assert_eq!(setup.validate(&SOD), Ok(()));
    }
}

#[test]
fn what_the_increment_cannot_represent_is_unsupported() {
    let unsupported = |edit: fn(&mut RawMap)| match import_err(edit) {
        ImportError::Unsupported(what) => what,
        other => panic!("expected an unsupported case, got {other:?}"),
    };
    assert_eq!(
        unsupported(|m| m.templates[1].class = 214),
        Unsupported::HeroPlaceholder(1)
    );
    for code in [u16::MAX - 1, u16::MAX - 14] {
        let mut m = map();
        if let Body::Hero(h) = &mut m.objects[1].body {
            h.army.as_mut().unwrap()[0] = Some(Stack {
                creature: code,
                count: 1,
            });
        }
        assert_eq!(
            import(&m, &SOD),
            Err(ImportError::Unsupported(Unsupported::RandomStack(1)))
        );
    }
    // RoE codes are one byte.
    let mut m = map();
    m.header.version = Version::RoE;
    if let Body::Hero(h) = &mut m.objects[1].body {
        h.army.as_mut().unwrap()[0] = Some(Stack {
            creature: 0xF1,
            count: 1,
        });
    }
    assert_eq!(
        import(&m, &SOD),
        Err(ImportError::Unsupported(Unsupported::RandomStack(1)))
    );
    // A town (of any kind) blocking the hero's tile at (1, 0).
    for class in [98, 77] {
        let mut m = map();
        m.templates.push(template(class, &[(0, 0)], &[]));
        m.objects.push(object(1, 0, 2, Body::None));
        assert_eq!(
            import(&m, &SOD),
            Err(ImportError::Unsupported(Unsupported::HeroInTown(1)))
        );
    }
}

/// [`map`] with its blocker (object 0) of this class and subclass and with this body.
pub(super) fn typed_map(class: u32, subclass: u32, body: Body) -> RawMap {
    let mut m = map();
    m.templates[0].class = class;
    m.templates[0].subclass = subclass;
    m.objects[0].body = body;
    m
}

fn pile_body(amount: u32, message: Option<Message>) -> Body {
    Body::Resource { message, amount }
}

// covers: ADV-OBJ-002, ADV-MIN-001, ADV-TEL-001, ADV-GAR-001, ADV-BON-001, ADV-VIS-007
// covers: ADV-VIS-008, ADV-MKT-001, ADV-ALT-001, ADV-HFT-001, ADV-WMF-001, ADV-INF-012
#[test]
fn the_typed_classes_import_as_their_object_types() {
    let colours = [
        "light_blue",
        "green",
        "red",
        "dark_blue",
        "brown",
        "purple",
        "white",
        "black",
    ];
    let resources = [
        "wood", "mercury", "ore", "sulfur", "crystal", "gems", "gold",
    ];
    let mut cases: Vec<(u32, u32, String)> = vec![
        (76, 0, "base:random_resource".into()),
        (12, 0, "base:campfire".into()),
        (58, 0, "base:redwood_observatory".into()),
        (60, 0, "base:pillar_of_fire".into()),
        (13, 0, "base:cartographer_water".into()),
        (13, 1, "base:cartographer_land".into()),
        (13, 2, "base:cartographer_subterranean".into()),
    ];
    for (subclass, resource) in (0..).zip(resources) {
        cases.push((79, subclass, format!("base:pile_{resource}")));
    }
    for (subclass, colour) in (0..).zip(colours) {
        cases.push((10, subclass, format!("base:keymaster_{colour}")));
        cases.push((9, subclass, format!("base:border_guard_{colour}")));
        cases.push((212, subclass, format!("ab:border_gate_{colour}")));
    }
    // E08 T20a2a: the monsters (class 54's subclass is the creature) and the special grounds.
    cases.push((54, 0, "base:monster".into()));
    cases.push((71, 0, "base:random_monster".into()));
    for (class, level) in [72, 73, 74, 75, 162, 163, 164].into_iter().zip(1..) {
        cases.push((class, 0, format!("base:random_monster_{level}")));
    }
    for (class, key) in [
        (21, "base:cursed_ground"),
        (46, "base:magic_plains"),
        (222, "sod:clover_field"),
        (223, "sod:cursed_ground"),
        (224, "sod:evil_fog"),
        (226, "sod:fiery_fields"),
        (227, "sod:holy_ground"),
        (228, "sod:lucid_pools"),
        (229, "sod:magic_clouds"),
        (230, "sod:magic_plains"),
        (231, "sod:rocklands"),
        // E08 T72: the sea's four pickups, a hole and Favorable Winds.
        (29, "base:flotsam"),
        (59, "base:ocean_bottle"),
        (82, "base:sea_chest"),
        (86, "base:shipwreck_survivor"),
        (124, "base:hole"),
        (225, "sod:favorable_winds"),
    ] {
        cases.push((class, 0, key.into()));
    }
    // E08 T61a: increment 7's classes (a placed artifact's subclass is its artifact).
    for (class, key) in [
        (4, "arena"),
        (5, "artifact"),
        (6, "pandoras_box"),
        (22, "corpse"),
        (23, "marletto_tower"),
        (26, "event"),
        (32, "garden_of_revelation"),
        (39, "lean_to"),
        (41, "library_of_enlightenment"),
        (47, "school_of_magic"),
        (51, "mercenary_camp"),
        (61, "star_axis"),
        (63, "pyramid"),
        (65, "random_artifact"),
        (66, "random_treasure_artifact"),
        (67, "random_minor_artifact"),
        (68, "random_major_artifact"),
        (69, "random_relic_artifact"),
        (81, "scholar"),
        (88, "shrine_of_magic_incantation"),
        (89, "shrine_of_magic_gesture"),
        (90, "shrine_of_magic_thought"),
        (93, "spell_scroll"),
        (100, "learning_stone"),
        (101, "treasure_chest"),
        (102, "tree_of_knowledge"),
        (104, "university"),
        (105, "wagon"),
        (107, "school_of_war"),
        (108, "warriors_tomb"),
        (113, "witch_hut"),
    ] {
        let subclass = if class == 5 { 7 } else { 0 };
        cases.push((class, subclass, format!("base:{key}")));
    }
    // E08 T83a: the mines by subclass, the abandoned mine (53.7; 220 below), the Lighthouse, the
    // Shipyard and the three weekly objects.
    for (subclass, key) in [
        "sawmill",
        "alchemists_lab",
        "ore_pit",
        "sulfur_dune",
        "crystal_cavern",
        "gem_pond",
        "gold_mine",
        "abandoned_mine",
    ]
    .iter()
    .enumerate()
    {
        let subclass = u32::try_from(subclass).unwrap();
        cases.push((53, subclass, format!("base:{key}")));
    }
    for (class, key) in [
        (42, "lighthouse"),
        (87, "shipyard"),
        (112, "windmill"),
        (109, "water_wheel"),
        (55, "mystical_garden"),
    ] {
        cases.push((class, 0, format!("base:{key}")));
    }
    // E09 T8a1: a town (here without a town's body, never the reader's: a neutral town's
    // defaults); the random town (77) below.
    cases.push((98, 0, "base:town".into()));
    // E08 T103b: the teleporters, the monoliths by subclass (the channel: 0 to 2 base's, 3 to 7
    // SoD's), the gate and the Whirlpool.
    for (class, way) in [(43, "entrance"), (44, "exit"), (45, "two_way")] {
        for channel in 0..8 {
            let pack = if channel < 3 { "base" } else { "sod" };
            cases.push((class, channel, format!("{pack}:monolith_{way}_{channel}")));
        }
    }
    cases.push((103, 0, "base:subterranean_gate".into()));
    cases.push((111, 0, "base:whirlpool".into()));
    // E08 T113b: the garrisons by subclass (1 the anti-magic one; 219 the AB pack's vertical
    // ones) and the fifteen bonus visitables.
    for (class, pack, way) in [(33, "base", ""), (219, "ab", "_vertical")] {
        cases.push((class, 0, format!("{pack}:garrison{way}")));
        cases.push((class, 1, format!("{pack}:anti_magic_garrison{way}")));
    }
    for (class, key) in [
        (11, "buoy"),
        (14, "swan_pond"),
        (28, "faerie_ring"),
        (30, "fountain_of_fortune"),
        (31, "fountain_of_youth"),
        (38, "idol_of_fortune"),
        (48, "magic_spring"),
        (49, "magic_well"),
        (52, "mermaids"),
        (56, "oasis"),
        (64, "rally_flag"),
        (92, "sirens"),
        (94, "stables"),
        (96, "temple"),
        (110, "watering_hole"),
    ] {
        cases.push((class, 0, format!("base:{key}")));
    }
    // E08 T123b: the creature banks, class 16 by subclass (the original's kinds 0 to 6), then
    // 85, 24, 84 and 25.
    for (subclass, key) in (0..).zip([
        "cyclops_stockpile",
        "dwarven_treasury",
        "griffin_conservatory",
        "imp_cache",
        "medusa_stores",
        "naga_bank",
        "dragon_fly_hive",
    ]) {
        cases.push((16, subclass, format!("base:{key}")));
    }
    for (class, key) in [
        (85, "shipwreck"),
        (24, "derelict_ship"),
        (84, "crypt"),
        (25, "dragon_utopia"),
    ] {
        cases.push((class, 0, format!("base:{key}")));
    }
    // E09 T39a: the map's Tavern and the Den of Thieves.
    cases.push((95, 0, "base:tavern".into()));
    cases.push((97, 0, "base:den_of_thieves".into()));
    // E08 T132b: the trades and services at subclass 0 (the snow Trading Post, 221, below).
    for (class, key) in [
        (2, "base:altar_of_sacrifice"),
        (7, "base:black_market"),
        (35, "base:hill_fort"),
        (99, "base:trading_post"),
        (106, "base:war_machine_factory"),
        (213, "ab:freelancers_guild"),
    ] {
        cases.push((class, 0, key.into()));
    }
    // E08 T141a: the Prison (its prisoner a hero's body) and the Market of Time.
    cases.push((62, 0, "base:prison".into()));
    cases.push((50, 0, "base:market_of_time".into()));
    // E09 T77b: the Obelisk; E12 T7: the Sign (its text the map's, not imported).
    cases.push((57, 0, "base:obelisk".into()));
    cases.push((91, 0, "base:sign".into()));
    // E12 T8c: the Sanctuary.
    cases.push((80, 0, "base:sanctuary".into()));
    // E12 T27: the Cover of Darkness, the Eye of the Magi and the Hut of the Magi.
    cases.push((15, 0, "base:cover_of_darkness".into()));
    cases.push((27, 0, "base:eye_of_the_magi".into()));
    cases.push((37, 0, "base:hut_of_the_magi".into()));
    let part = SOD.adventure();
    for (class, subclass, key) in &cases {
        let body = match class {
            62 => Body::Hero(Box::new(HeroBody {
                owner: 0xFF,
                hero_type: 0,
                sex: 0xFF,
                ..HeroBody::default()
            })),
            76 | 79 => pile_body(0, None),
            54 | 71..=75 | 162..=164 => Body::Monster(MonsterBody::default()),
            5 | 65..=69 => Body::Artifact(None),
            93 => Body::Scroll {
                message: None,
                spell: 15,
            },
            88..=90 => Body::Shrine { spell: 0xff },
            113 => Body::WitchHut(Bits::default()),
            81 => Body::Scholar { kind: -1, code: 0 },
            6 => Body::Pandora {
                message: None,
                rewards: Rewards::default(),
            },
            26 => Body::Event(EventBody::default()),
            91 => Body::Sign(Text(b"Turn back".to_vec())),
            53 if *subclass < 7 => Body::Mine { owner: 0xFF },
            53 => Body::AbandonedMine(Bits(vec![1, 0, 0, 0])),
            42 | 87 => Body::Owned { owner: 0xFF },
            33 | 219 => Body::Garrison {
                owner: 0xFF,
                army: vec![None; 7],
                removable: true,
            },
            _ => Body::None,
        };
        let setup = import(&typed_map(*class, *subclass, body), &SOD).unwrap();
        let object = setup.map.objects[0].clone();
        assert_eq!(object.object_type, part.object_type_by_key(key), "{key}");
        assert!(object.object_type.is_some(), "{key}");
        assert_eq!(object.amount, None);
        // The footprint is the template's, as for a blocker.
        assert_eq!(object.blocked, TileMask::from_bits(0b11));
    }
    // Every object type of the original packs has its class, but increment 10's dwellings, Refugee
    // Camp and random dwelling (E08 T93a's content), whose classes the import types from T93b
    // (`dwellings.rs`; since E08 T103b increment 11's teleporters, since E08 T113b increment 12's
    // garrisons and bonus visitables, since E08 T123b increment 13's creature banks, since E09
    // T39a the map's Tavern and the Den of Thieves, since E08 T132b increment 14's six trade
    // types, since E08 T141a the Prison and the Market of Time, since E09 T77b the Obelisk, since
    // E12 T7 the Sign, since E12 T8c the Sanctuary and since E12 T27 the Cover of Darkness, the Eye
    // and the Hut of the Magi are among the cases). The Seer's Hut and the Quest Guard (E12 T14a's
    // base types, typed by E12 T19 with their quests) are `quests.rs`'.
    let typed = part
        .object_types()
        .iter()
        .filter(|t| {
            !matches!(
                t.kind,
                h3_adventure::ObjectKind::Dwelling { .. }
                    | h3_adventure::ObjectKind::RandomDwelling
                    | h3_adventure::ObjectKind::RefugeeCamp { .. }
                    | h3_adventure::ObjectKind::SeerHut
                    | h3_adventure::ObjectKind::QuestGuard
            )
        })
        .count();
    assert_eq!(cases.len(), typed);
    assert_eq!(part.object_types().len() - typed, 82 + 2 + 2);
    let town = import(&typed_map(98, 0, Body::None), &SOD).unwrap();
    assert_eq!(
        (town.map.objects[0].owner, &town.map.objects[0].holds),
        (
            None,
            &Holds::Town {
                formation: Formation::Loose
            }
        )
    );
    let random = import(&typed_map(77, 3, Body::None), &SOD).unwrap();
    assert_eq!(
        random.map.objects[0].object_type,
        part.object_type_by_key("base:town")
    );
    // A typed class ignores the subclass where it has one type (E08 T103b: the gate's and the
    // Whirlpool's too, as the original's setup).
    for (class, key) in [
        (12, "base:campfire"),
        (103, "base:subterranean_gate"),
        (111, "base:whirlpool"),
    ] {
        let setup = import(&typed_map(class, 7, Body::None), &SOD).unwrap();
        assert_eq!(
            setup.map.objects[0].object_type,
            part.object_type_by_key(key)
        );
    }
    // A class without a type stays a blocker (since E08 T83a the Mystical Garden is typed, since
    // E08 T113b the Magic Spring: a crater, 118, here).
    let other = import(&typed_map(118, 0, Body::None), &SOD).unwrap();
    assert_eq!(other.map.objects[0].object_type, None);
    // E08 T83a: SoD's abandoned mine (220.7); since E08 T103b class 220 by the mines' table, as the
    // original loads it as 53 with its subclass (a crafted 220.0 a Sawmill with its owner; E08
    // T87b's audit). A mine's subclass past 7 is one its class does not define.
    let abandoned = part.object_type_by_key("base:abandoned_mine");
    let set = || Body::AbandonedMine(Bits(vec![1, 0, 0, 0]));
    let setup = import(&typed_map(220, 7, set()), &SOD).unwrap();
    assert_eq!(setup.map.objects[0].object_type, abandoned);
    let sawmill = import(&typed_map(220, 0, Body::Mine { owner: 0xFF }), &SOD).unwrap();
    assert_eq!(
        sawmill.map.objects[0].object_type,
        part.object_type_by_key("base:sawmill")
    );
    for class in [53, 220] {
        assert_eq!(
            import(&typed_map(class, 8, set()), &SOD).unwrap_err(),
            ImportError::Subclass(0)
        );
    }
    // E08 T132b: the snow Trading Post (221) is the Trading Post, as the original loads it as 99
    // (`object_class_values` 0x63A6E4); a trade's or service's subclass past 0 is one its class
    // does not define.
    let post = import(&typed_map(221, 0, Body::None), &SOD).unwrap();
    assert_eq!(
        post.map.objects[0].object_type,
        part.object_type_by_key("base:trading_post")
    );
    // E12 T27: so is an information object's (ADV-INF-012; none shipped).
    for class in [2, 7, 35, 99, 106, 213, 221, 15, 27, 37] {
        assert_eq!(
            import(&typed_map(class, 1, Body::None), &SOD).unwrap_err(),
            ImportError::Subclass(0),
            "{class}"
        );
    }
    // E08 T103b: a monolith past channel 7 (A-39, `ADV-QUIRK-41`: the original writes past its
    // eight lists).
    for class in [43, 44, 45] {
        assert_eq!(
            import(&typed_map(class, 8, Body::None), &SOD).unwrap_err(),
            ImportError::Subclass(0)
        );
    }
}

// covers: ADV-OBJ-002, ADV-PIK-004
#[test]
fn a_piles_fixed_amount_message_and_guards_carry_over() {
    let part = SOD.adventure();
    let amount = |class, amount, message| {
        let setup = import(&typed_map(class, 6, pile_body(amount, message)), &SOD).unwrap();
        (
            setup.map.objects[0].object_type,
            setup.map.objects[0].amount,
        )
    };
    let gold = part.object_type_by_key("base:pile_gold");
    let random = part.object_type_by_key("base:random_resource");
    // Gold counts in hundreds: the amount stays the file's, the type multiplies it.
    assert_eq!(amount(79, 10, None), (gold, Some(10)));
    assert_eq!(amount(79, 0, None), (gold, None));
    assert_eq!(amount(76, 3, None), (random, Some(3)));
    // A message without guards is presentation only.
    let note = Message {
        text: Text(b"Take it".to_vec()),
        guards: None,
    };
    assert_eq!(amount(79, 2, Some(note.clone())), (gold, Some(2)));
    // E08 T21a: a guards record's stacks are the pile's guards, by slot, the message's text a
    // question; an empty record is a plain pile, as the original's stack count reads it.
    let pikemen = SOD.core().creature_by_key("base:pikeman").unwrap();
    let archers = SOD.core().creature_by_key("base:archer").unwrap();
    let stack = |creature, count| Some(Stack { creature, count });
    let guarded = |class, text: &[u8], army: Vec<Option<Stack>>| {
        let message = Message {
            text: Text(text.to_vec()),
            guards: Some(army),
        };
        let setup = import(&typed_map(class, 6, pile_body(4, Some(message))), &SOD).unwrap();
        assert!(setup.validate(&SOD).is_ok());
        let object = setup.map.objects[0].clone();
        assert_eq!(object.amount, Some(4));
        object.guards
    };
    for class in [76, 79] {
        assert_eq!(guarded(class, b"", vec![None; 7]), None);
        assert_eq!(guarded(class, b"Fight?", vec![]), None);
        let mut army = vec![None; 7];
        army[2] = stack(0, 5);
        army[4] = stack(2, 3);
        let both = vec![
            ArmyStack {
                slot: 2,
                creature: pikemen,
                count: 5,
            },
            ArmyStack {
                slot: 4,
                creature: archers,
                count: 3,
            },
        ];
        assert_eq!(
            guarded(class, b"Fight?", army.clone()),
            Some(Guards {
                army: both.clone(),
                question: true
            })
        );
        assert_eq!(
            guarded(class, b"", army),
            Some(Guards {
                army: both,
                question: false
            })
        );
    }
    // A random stack among the guards makes the map unsupported; its static layer keeps the pile
    // unguarded.
    let message = Message {
        guards: Some(vec![stack(0, 5), stack(u16::MAX - 1, 1)]),
        ..note.clone()
    };
    let m = typed_map(79, 6, pile_body(4, Some(message)));
    assert_eq!(
        import(&m, &SOD),
        Err(ImportError::Unsupported(Unsupported::RandomStack(0)))
    );
    let layer = import_map(&m, &SOD).unwrap();
    assert_eq!(
        (
            layer.objects[0].object_type,
            layer.objects[0].amount,
            &layer.objects[0].guards
        ),
        (gold, Some(4), &None)
    );
    // An unknown creature among them is the map's error.
    let message = Message {
        guards: Some(vec![stack(500, 5)]),
        ..note
    };
    assert!(matches!(
        import_map(&typed_map(79, 6, pile_body(4, Some(message))), &SOD),
        Err(ImportError::UnknownCode {
            what: "creature",
            code: 500
        })
    ));
    // A fixed amount the setup rejects passes the import: validation refuses it.
    let m = typed_map(79, 0, pile_body(u32::MAX, None));
    let setup = import(&m, &SOD).unwrap();
    assert_eq!(setup.map.objects[0].amount, Some(u32::MAX));
    assert!(setup.validate(&SOD).is_err());
}

// covers: ADV-MON-001
#[test]
fn monsters_import_with_their_data() {
    let body = |count, treasure| {
        Body::Monster(MonsterBody {
            identifier: Some(7),
            count,
            disposition: 3,
            treasure,
            never_flees: true,
            no_growth: false,
        })
    };
    let rules = SOD.core();
    let resource = |key: &str| {
        let index = rules.resources().iter().position(|r| r.key.as_str() == key);
        ResourceId::from_index(index.unwrap()).unwrap()
    };
    // Class 54's subclass is the creature; the treasure keeps its resources above 0, in order.
    let treasure = MonsterTreasure {
        text: Text::default(),
        resources: [5, 0, -3, 0, 0, 0, 2500],
        artifact: None,
    };
    let setup = import(&typed_map(54, 13, body(20, Some(treasure.clone()))), &SOD).unwrap();
    let monster = setup.map.objects[0].monster.clone().unwrap();
    assert_eq!(monster.creature, rules.creature_by_key("base:archangel"));
    assert_eq!(
        (
            monster.count,
            monster.disposition,
            monster.never_flees,
            monster.no_growth
        ),
        (20, 3, true, false)
    );
    assert_eq!(
        monster.treasure,
        [(resource("base:wood"), 5), (resource("base:gold"), 2500)]
    );
    setup.validate(&SOD).unwrap();
    // A random monster names none; a count of 0 is drawn when the game is built.
    let setup = import(&typed_map(164, 0, body(0, None)), &SOD).unwrap();
    let monster = setup.map.objects[0].monster.clone().unwrap();
    assert_eq!((monster.creature, monster.count), (None, 0));
    assert!(monster.treasure.is_empty());
    setup.validate(&SOD).unwrap();
    // A count above the original's 12 bits passes the import; validation refuses it.
    let setup = import(&typed_map(54, 0, body(4096, None)), &SOD).unwrap();
    assert!(setup.validate(&SOD).is_err());
    // An unknown creature code.
    assert_eq!(
        import(&typed_map(54, 122, body(1, None)), &SOD),
        Err(ImportError::UnknownCode {
            what: "creature",
            code: 122
        })
    );
    // E08 T61a: a treasure with an artifact imports it (ADV-MON-011); an unknown code is an
    // error, the Spell Scroll (code 1, which holds no spell there) passes the import and
    // validation refuses it.
    let with = |artifact| {
        typed_map(
            54,
            0,
            body(
                9,
                Some(MonsterTreasure {
                    artifact: Some(artifact),
                    ..treasure.clone()
                }),
            ),
        )
    };
    let setup = import(&with(7), &SOD).unwrap();
    let monster = setup.map.objects[0].monster.as_ref().unwrap();
    assert_eq!(
        monster.artifact,
        SOD.core().artifact_by_key("base:centaurs_axe")
    );
    assert_eq!(monster.count, 9);
    setup.validate(&SOD).unwrap();
    assert_eq!(
        import(&with(999), &SOD),
        Err(ImportError::UnknownCode {
            what: "artifact",
            code: 999
        })
    );
    assert!(import(&with(1), &SOD).unwrap().validate(&SOD).is_err());
}

// covers: ADV-GRD-001
#[test]
fn a_special_ground_lies_on_its_pictures_tiles() {
    let drawn = |class: u32, picture: &str| {
        let mut m = typed_map(class, 0, Body::None);
        m.templates[0].def = Text(picture.as_bytes().to_vec());
        import(&m, &SOD).unwrap().map.objects[0].drawn
    };
    // 6 × 4, 3 × 3 and 2 × 5 tiles to the left of and above the anchor, by the picture's name
    // in any case; a picture the table lacks lies on its anchor alone (`default.msk`).
    let rect = |width: u8, height: u8| {
        let row = (1u64 << width) - 1;
        TileMask::from_bits((0..height).fold(0, |b, r| b | row << (8 * u32::from(r))))
    };
    assert_eq!(drawn(21, "AVXcrsd0.def"), rect(6, 4));
    assert_eq!(drawn(230, "avxmp5.DEF"), rect(3, 3));
    assert_eq!(drawn(223, "AVXcg6"), rect(2, 5));
    assert_eq!(drawn(227, "AVXhg1.def"), rect(8, 6));
    assert_eq!(drawn(46, "unknown.def"), rect(1, 1));
    // Other objects lie on no more than their masks.
    assert_eq!(drawn(58, "AVXcrsd0.def"), TileMask::default());
    // E08 T72: a ground of the sea and a hole lie on their pictures' tiles too (Favorable Winds'
    // eight pictures, every hole's 1 × 1).
    for (picture, (width, height)) in ["AVXfw0", "AVXfw1", "AVXfw2", "AVXfw3", "avxfw4.def"]
        .into_iter()
        .zip([(6, 4), (8, 6), (6, 6), (8, 3), (3, 6)])
    {
        assert_eq!(drawn(225, picture), rect(width, height), "{picture}");
    }
    for (picture, (width, height)) in
        ["AVXfw5.def", "AVXfw6", "AVXfw7"]
            .into_iter()
            .zip([(3, 3), (5, 2), (2, 5)])
    {
        assert_eq!(drawn(225, picture), rect(width, height), "{picture}");
    }
    for picture in [
        "AVLhlds0", "AVLhlsn0", "AVLhold0", "AVLholg0", "AVLholl0", "AVLholr0", "AVLhols0",
        "AVLholx0",
    ] {
        assert_eq!(drawn(124, picture), rect(1, 1), "{picture}");
    }
}

/// [`map`] with a boat (class 8) of `subclass` anchored at (2, 1), visited from `visitable`.
fn boat_map(subclass: u32, visitable: &[(u8, u8)]) -> RawMap {
    let mut m = map();
    m.templates.push(Template {
        subclass,
        ..template(8, &[(1, 0)], visitable)
    });
    m.objects.push(object(2, 1, 2, Body::None));
    m
}

// covers: ADV-SEA-001
#[test]
fn a_boat_imports_on_its_visitable_tile_with_its_type() {
    // The original's three types; the boat is no object of the static map (ADR-0016 point 1).
    for kind in 0..3 {
        let setup = import(&boat_map(kind, &[(1, 0)]), &SOD).unwrap();
        assert_eq!(
            setup.map.boats,
            [h3_adventure::BoatSetup {
                tile: TilePos::new(1, 1, 0),
                kind: u8::try_from(kind).unwrap(),
            }]
        );
        assert_eq!(setup.map.objects.len(), 1);
        assert_eq!(
            import_map(&boat_map(kind, &[(1, 0)]), &SOD).unwrap().boats,
            setup.map.boats
        );
    }
    // No other type, and exactly one visitable tile on the map.
    assert_eq!(
        import(&boat_map(3, &[(1, 0)]), &SOD),
        Err(ImportError::Subclass(2))
    );
    for visitable in [&[][..], &[(0, 0), (1, 0)], &[(3, 0)]] {
        assert_eq!(
            import(&boat_map(0, visitable), &SOD),
            Err(ImportError::BoatTile(2)),
            "{visitable:?}"
        );
    }
    // On dirt (the map's land) the setup's check refuses it (SetupError::Boat).
    let setup = import(&boat_map(0, &[(1, 0)]), &SOD).unwrap();
    assert_eq!(
        setup.validate(&SOD),
        Err(h3_game::GameSetupError::Adventure(
            h3_adventure::SetupError::Boat(0)
        ))
    );
    // On water it holds.
    let mut m = boat_map(0, &[(1, 0)]);
    m.terrain.tiles[4].terrain = 8;
    import(&m, &SOD).unwrap().validate(&SOD).unwrap();
}

// covers: ADV-SEA-007
#[test]
fn a_hero_placed_on_water_is_unsupported() {
    // D-44 (decisions 163, 178): the original keeps such a hero on foot without a boat.
    assert_eq!(
        import_err(|m| m.terrain.tiles[1].terrain = 8),
        ImportError::Unsupported(Unsupported::HeroOnWater(1))
    );
    // Any other terrain, or water elsewhere, does not.
    let mut m = map();
    m.terrain.tiles[2].terrain = 8;
    assert!(import(&m, &SOD).is_ok());
}

// covers: ADV-OBJ-001
#[test]
fn a_town_elsewhere_is_a_blocker() {
    let in_town = |x: u8, y: u8, z: u8, blocked: &[(u8, u8)]| {
        let mut m = map();
        m.header.two_levels = true;
        m.terrain.levels = 2;
        m.terrain.tiles = vec![Tile::default(); 18];
        m.templates.push(template(98, blocked, &[]));
        m.objects.push(object(x, y, 2, Body::None));
        m.objects[2].pos.z = z;
        match import(&m, &SOD) {
            Ok(setup) => {
                assert_eq!(setup.map.objects.len(), 2);
                false
            }
            Err(e) => {
                assert_eq!(e, ImportError::Unsupported(Unsupported::HeroInTown(1)));
                true
            }
        }
    };
    // The hero stands on (1, 0) of the surface.
    assert!(in_town(2, 0, 0, &[(1, 0)]));
    assert!(!in_town(2, 0, 0, &[(0, 0)]));
    assert!(!in_town(1, 0, 1, &[(0, 0)]));
    // Anchored left of the hero, or reaching only the row below it.
    assert!(!in_town(0, 0, 0, &[(0, 0)]));
    assert!(!in_town(1, 1, 0, &[(0, 0)]));
    assert!(!in_town(2, 0, 0, &[]));
    // Too far right or down for a mask's column or row to reach back.
    assert!(!in_town(255, 0, 0, &[(7, 0)]));
    assert!(!in_town(1, 255, 0, &[(0, 5)]));
}

#[test]
fn each_import_error_is_typed() {
    let mut m = map();
    m.terrain.size = usize::from(u16::MAX) + 1;
    assert_eq!(
        import_map(&m, &SOD),
        Err(ImportError::MapSize(usize::from(u16::MAX) + 1, 1))
    );
    m.terrain.size = 3;
    m.terrain.levels = 256;
    assert_eq!(import_map(&m, &SOD), Err(ImportError::MapSize(3, 256)));
    let code = |what, code| ImportError::UnknownCode { what, code };
    assert_eq!(
        import_err(|m| m.terrain.tiles[4].terrain = 10),
        code("terrain", 10)
    );
    assert_eq!(import_err(|m| m.terrain.tiles[4].road = 4), code("road", 4));
    assert_eq!(
        import_err(|m| m.terrain.tiles[4].river = 5),
        code("river", 5)
    );
    let set_army = |m: &mut RawMap, creature| {
        if let Body::Hero(h) = &mut m.objects[1].body {
            h.army.as_mut().unwrap()[2] = Some(Stack { creature, count: 1 });
        }
    };
    assert_eq!(import_err(|m| set_army(m, 122)), code("creature", 122));
    assert_eq!(
        import_err(|m| set_army(m, 0xFFF0)),
        code("creature", 0xFFF0)
    );
    assert_eq!(
        import_err(|m| {
            if let Body::Hero(h) = &mut m.objects[1].body {
                h.hero_type = 156;
            }
        }),
        code("hero type", 156)
    );
    assert_eq!(
        import_err(|m| m.objects[0].template = 2),
        ImportError::Template(0)
    );
    for (class, subclass) in [(79, 7), (13, 3), (10, 8), (9, 8), (212, u32::MAX)] {
        let m = typed_map(class, subclass, Body::None);
        assert_eq!(import(&m, &SOD), Err(ImportError::Subclass(0)));
        assert_eq!(import_map(&m, &SOD), Err(ImportError::Subclass(0)));
    }
    for owner in [1, 0xFF] {
        let mut m = map();
        if let Body::Hero(h) = &mut m.objects[1].body {
            h.owner = owner;
        }
        assert_eq!(import(&m, &SOD), Err(ImportError::HeroOwner(1)));
    }
    let tile = |visitable: &[(u8, u8)], x| {
        let mut m = map();
        m.templates[1].visitable = file_mask(visitable);
        m.objects[1].pos.x = x;
        import(&m, &SOD)
    };
    assert_eq!(tile(&[], 2), Err(ImportError::HeroTile(1)));
    assert_eq!(tile(&[(1, 0), (0, 0)], 2), Err(ImportError::HeroTile(1)));
    assert_eq!(tile(&[(1, 0)], 0), Err(ImportError::HeroTile(1)));
    assert_eq!(tile(&[(0, 1)], 0), Err(ImportError::HeroTile(1)));
    assert_eq!(
        tile(&[(0, 0)], 0).unwrap().heroes[0].pos,
        TilePos::new(0, 0, 0)
    );
}

#[test]
fn content_beyond_the_rules_is_missing() {
    let roe = rules(1);
    let mut m = map();
    // A Conflux creature and an AB hero type with RoE's rules.
    if let Body::Hero(h) = &mut m.objects[1].body {
        h.army.as_mut().unwrap()[2] = Some(Stack {
            creature: 118,
            count: 1,
        });
    }
    assert_eq!(
        import(&m, &roe),
        Err(ImportError::MissingContent("ab:pixie"))
    );
    if let Body::Hero(h) = &mut m.objects[1].body {
        h.hero_type = 128;
    }
    assert!(matches!(
        import(&m, &roe),
        Err(ImportError::MissingContent(key)) if key.starts_with("ab:")
    ));
    // Border gates came with AB.
    assert_eq!(
        import(&typed_map(212, 3, Body::None), &roe),
        Err(ImportError::MissingContent("ab:border_gate_dark_blue"))
    );
}

#[test]
fn the_errors_and_reasons_read_well() {
    let cases = [
        (
            ImportError::Unsupported(Unsupported::HeroPlaceholder(4)),
            "not supported yet: a campaign hero placeholder",
        ),
        (
            ImportError::MapSize(300, 2),
            "a map of side 300 on 2 levels is too large",
        ),
        (
            ImportError::UnknownCode {
                what: "road",
                code: 9,
            },
            "unknown road code 9",
        ),
        (
            ImportError::MissingContent("ab:pixie"),
            "the ruleset lacks `ab:pixie`",
        ),
        (ImportError::Template(3), "object 3 has no template"),
        (
            ImportError::Subclass(3),
            "object 3 has a subclass its class does not define",
        ),
        (
            ImportError::HeroOwner(3),
            "hero object 3 belongs to a colour nobody plays",
        ),
        (
            ImportError::HeroTile(3),
            "hero object 3 does not name one tile to stand on",
        ),
        (
            ImportError::BoatTile(3),
            "boat object 3 does not name one tile to lie on",
        ),
        (
            ImportError::ObjectOwner(3),
            "object 3 belongs to a colour nobody plays",
        ),
        (
            ImportError::MineResources(3),
            "abandoned mine 3 may draw no resource of the seven",
        ),
        (
            ImportError::Events(70_000),
            "70000 timed events are too many",
        ),
        (
            ImportError::DwellingClass(3),
            "object 3 is of a dwelling class no dwelling has",
        ),
        (
            ImportError::DwellingFactions(3),
            "random dwelling 3 may become no faction's",
        ),
        (
            ImportError::DwellingTown(3),
            "random dwelling 3 names a town the map does not have",
        ),
        (
            ImportError::DwellingLevels(3),
            "random dwelling 3 has levels past 7 or the wrong way round",
        ),
        (
            ImportError::MainTown(2),
            "colour 2's main town is no town's entrance",
        ),
        (
            ImportError::Alignment(3),
            "random town 3 has an alignment past the colours",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
    let reasons = [
        (
            Unsupported::HeroPlaceholder(0),
            "a campaign hero placeholder",
        ),
        (
            Unsupported::RandomStack(0),
            "a random stack in a hero's army, an object's guards or a reward's creatures",
        ),
        (Unsupported::HeroInTown(0), "a hero standing in a town"),
        (
            Unsupported::RewardArmy(0),
            "a reward of more creature stacks than an army's slots",
        ),
        (Unsupported::HeroOnWater(0), "a hero placed on water"),
        (
            Unsupported::OwnedOnWater(0),
            "an ownable object other than a dwelling entered from water",
        ),
    ];
    for (what, text) in reasons {
        assert_eq!(what.reason(), text);
    }
}

/// The ids the packs record beside each creature and hero type (`# original id N`).
fn pack_ids(kind: &str) -> Vec<(u16, String)> {
    let mut ids = Vec::new();
    for (pack, text) in [
        ("base", h3_pack::BASE_CORE),
        ("ab", h3_pack::AB_CORE),
        ("sod", h3_pack::SOD_CORE),
    ] {
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if line != format!("[[{kind}]]") {
                continue;
            }
            let entry = lines.next().unwrap();
            let (id, original) = entry
                .strip_prefix("id = \"")
                .and_then(|rest| rest.split_once("\"  # original id "))
                .unwrap();
            let number = original
                .split(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap();
            ids.push((number.parse().unwrap(), format!("{pack}:{id}")));
        }
    }
    ids.sort();
    ids
}

#[test]
fn the_code_tables_follow_the_packs() {
    let creatures: Vec<(u16, String)> = codes::CREATURES
        .iter()
        .map(|&(id, key)| (id, key.to_owned()))
        .collect();
    assert_eq!(creatures, pack_ids("creature"));
    let heroes: Vec<(u16, String)> = (0..)
        .zip(codes::HERO_TYPES)
        .map(|(id, key)| (id, key.to_owned()))
        .collect();
    assert_eq!(heroes, pack_ids("hero"));
    for (table, kind) in [
        (&codes::ARTIFACTS[..], "artifact"),
        (&codes::SPELLS[..], "spell"),
    ] {
        let ids: Vec<(u16, String)> = (0..)
            .zip(table)
            .map(|(id, k)| (id, (*k).to_owned()))
            .collect();
        assert_eq!(ids, pack_ids(kind), "{kind}");
    }
    let skills: Vec<&str> = SOD.core().skills().iter().map(|s| s.key.as_str()).collect();
    assert_eq!(skills, codes::SKILLS);
    let core = SOD.core();
    let part = SOD.adventure();
    assert!(
        codes::TERRAINS
            .iter()
            .all(|k| core.terrain_by_key(k).is_some())
    );
    assert!(codes::ROADS.iter().all(|k| part.road_by_key(k).is_some()));
    assert!(codes::RIVERS.iter().all(|k| part.river_by_key(k).is_some()));
    // The terrains in the .h3m code order are the core's first ten.
    let order: Vec<&str> = core.terrains().iter().map(|t| t.key.as_str()).collect();
    assert_eq!(order, codes::TERRAINS);
    // E08 T93b: the factions by code are the core's, in its order.
    let factions: Vec<&str> = core.factions().iter().map(|f| f.key.as_str()).collect();
    assert_eq!(factions, codes::FACTIONS);
    // The dwellings by subclass follow the subclasses the packs record beside each type.
    let dwellings = |class: u32| {
        let mut found = Vec::new();
        for (pack, text) in [
            ("base", h3_pack_adventure::BASE_ADVENTURE),
            ("ab", h3_pack_adventure::AB_ADVENTURE),
            ("sod", h3_pack_adventure::SOD_ADVENTURE),
        ] {
            let lines: Vec<&str> = text.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                let prefix = format!("# original class {class} subclass ");
                let Some(rest) = line.strip_prefix(prefix.as_str()) else {
                    continue;
                };
                let subclass: usize = rest.split(' ').next().unwrap().parse().unwrap();
                assert_eq!(lines[i + 1], "[[object_type]]");
                let id = lines[i + 2]
                    .strip_prefix("id = \"")
                    .and_then(|id| id.strip_suffix('"'))
                    .unwrap();
                found.push((subclass, format!("{pack}:{id}")));
            }
        }
        found.sort();
        found
    };
    let table = |keys: &[&str]| -> Vec<(usize, String)> {
        keys.iter().map(|&k| k.to_owned()).enumerate().collect()
    };
    assert_eq!(dwellings(17), table(&codes::DWELLINGS));
    assert_eq!(dwellings(20), table(&codes::DWELLINGS_4));
    assert!(
        codes::DWELLINGS
            .iter()
            .chain(&codes::DWELLINGS_4)
            .all(|k| SOD.adventure().object_type_by_key(k).is_some())
    );
}

proptest! {
    /// Parse, import and validation together never panic on arbitrary bytes (ADR-0015 point 4;
    /// `cargo-fuzz` later).
    #[test]
    fn arbitrary_bytes_never_panic_parse_import_or_validation(
        v in version(),
        rest in prop::collection::vec(any::<u8>(), 0..1500),
    ) {
        let mut bytes = v.code().to_le_bytes().to_vec();
        bytes.extend_from_slice(&rest);
        if let Ok(m) = parse(&bytes, &Limits::default())
            && let Ok(setup) = import(&m, &SOD)
        {
            let _ = setup.validate(&SOD);
        }
    }

    /// Every map the reader's model can hold, and every damaged encoding of one, goes through
    /// parse, import and validation without a panic.
    #[test]
    fn maps_and_damaged_maps_never_panic_the_import(
        m in raw_map(),
        edits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 0..8),
    ) {
        let mut bytes = encode(&m);
        for (at, value) in edits {
            let i = at.index(bytes.len());
            bytes[i] = value;
        }
        for m in [Ok(m), parse(&bytes, &Limits::default())].into_iter().flatten() {
            if let Ok(setup) = import(&m, &SOD) {
                let _ = setup.validate(&SOD);
            }
        }
    }
}

// covers: TWN-GRO-002
#[test]
fn a_setup_says_whether_its_map_is_a_restoration_of_erathia_one() {
    // E09 T26a2 (map import v23): the format alone; a creature's week then names only RoE's
    // town records' creatures.
    assert!(!import(&map(), &SOD).unwrap().roe);
    for (version, roe) in [(Version::RoE, true), (Version::Ab, false)] {
        let mut m = map();
        m.header.version = version;
        assert_eq!(import(&m, &SOD).unwrap().roe, roe, "{version:?}");
    }
}

/// The test map's hero body.
// covers: GAM-SET-002
#[test]
fn the_scenarios_level_limit_and_banned_skills_carry_over() {
    // E08 T29: the header's level limit (AB and SoD) and SoD's set of banned skills, each bit
    // the skill of its code (the original's ids).
    let core = SOD.core();
    let mut m = map();
    m.header.level_limit = 12;
    // Navigation (5), Eagle Eye (11) and First Aid (27).
    m.banned_skills = Bits(vec![1 << 5, 1 << 3, 0, 1 << 3]);
    let setup = import(&m, &SOD).unwrap();
    assert_eq!(setup.level_limit, 12);
    let skill = |k| core.skill_by_key(k).unwrap();
    assert_eq!(
        setup.banned_skills,
        [
            skill("base:navigation"),
            skill("base:eagle_eye"),
            skill("base:first_aid")
        ]
    );
    assert_eq!(setup.validate(&SOD), Ok(()));
    // The test map bans none and has no limit.
    let plain = import(&map(), &SOD).unwrap();
    assert_eq!((plain.level_limit, plain.banned_skills.len()), (0, 0));
    // A set bit past the 28 skills is an unknown code.
    assert_eq!(
        import_err(|m| m.banned_skills = Bits(vec![0, 0, 0, 1 << 4])),
        ImportError::UnknownCode {
            what: "secondary skill",
            code: 28
        }
    );
}

/// The scenario's banned spells and artifacts (E08 T61b, map import v13): each set bit the spell
/// or artifact of its code; an artifact's only among the edition's that the codes name.
// covers: GAM-SET-003
#[test]
fn the_scenarios_banned_spells_and_artifacts_carry_over() {
    let core = SOD.core();
    let spell = |k| core.spell_by_key(k).unwrap();
    let artifact = |k| core.artifact_by_key(k).unwrap();
    let mut m = map();
    // Fly (6) and Town Portal (9); Visions (2) twice over is one bit.
    m.banned_spells = Bits(vec![1 << 6 | 1 << 2, 1 << 1, 0, 0, 0, 0, 0, 0, 0]);
    // The spell book (0), the Vial of Dragon Blood (127), Cornucopia (140) and the three unused
    // records the editor bans by default (141 to 143), which no code names.
    let mut bits = vec![0u8; 18];
    bits[0] = 1;
    bits[15] = 0x80;
    bits[17] = 0x10 | 0xE0;
    m.banned_artifacts = Bits(bits);
    let setup = import(&m, &SOD).unwrap();
    assert_eq!(
        setup.banned_spells,
        [
            spell("base:visions"),
            spell("base:fly"),
            spell("base:town_portal")
        ]
    );
    assert_eq!(
        setup.banned_artifacts,
        [
            artifact("base:spell_book"),
            artifact("ab:vial_of_dragon_blood"),
            artifact("sod:cornucopia")
        ]
    );
    assert_eq!(setup.validate(&SOD), Ok(()));
    let plain = import(&map(), &SOD).unwrap();
    assert_eq!(
        (plain.banned_spells.len(), plain.banned_artifacts.len()),
        (0, 0)
    );
    // An AB map's set is 17 bytes, its last 7 bits past the edition's 129 artifacts: padding.
    let mut ab = map();
    ab.header.version = Version::Ab;
    ab.banned_spells = Bits(Vec::new());
    ab.banned_artifacts = Bits([vec![0; 16], vec![0xFE]].concat());
    assert_eq!(import(&ab, &SOD).map(|s| s.banned_artifacts.len()), Ok(0));
}

fn body(m: &mut RawMap) -> &mut HeroBody {
    match &mut m.objects[1].body {
        Body::Hero(h) => h,
        _ => unreachable!("the test map's second object is its hero"),
    }
}

/// The imported customisations of the test map's hero after `edit`.
fn customised(edit: impl FnOnce(&mut RawMap)) -> HeroDetailsSetup {
    let mut m = map();
    edit(&mut m);
    import(&m, &SOD).unwrap().heroes[0].details.clone()
}

#[test]
fn a_placed_heros_customisations_and_formation_carry_over() {
    let core = SOD.core();
    let artifact = |key: &str| core.artifact_by_key(key).unwrap();
    let none = customised(|_| {});
    assert_eq!(none, HeroDetailsSetup::default());
    let mut m = map();
    {
        let h = body(&mut m);
        h.experience = Some(999);
        h.primary_skills = Some([120, 0, 0, 3]);
        h.secondary_skills = Some(vec![(1, 2), (12, 3)]);
        // By position (E08 T49a): the axe in the right hand (3), the Ballista on the first
        // machine's (13), the book (17) and the Clover on SoD's fifth misc (18).
        let mut worn = vec![None; 19];
        worn[3] = Some(7);
        worn[13] = Some(4);
        worn[17] = Some(0);
        worn[18] = Some(46);
        h.artifacts = Some(Artifacts {
            worn,
            backpack: vec![Some(8), None],
        });
        // SoD's spells: bits 0 and 9.
        let mut spells = vec![0u8; 9];
        spells[0] = 1;
        spells[1] = 2;
        h.spells = Some(Bits(spells));
        h.formation = 1;
    }
    let setup = import(&m, &SOD).unwrap();
    let hero = &setup.heroes[0];
    assert_eq!(hero.formation, Formation::Tight);
    let d = &hero.details;
    assert_eq!(d.experience, Some(999));
    // Clamped as the original's load (0–99; Spell Power and Knowledge at least 1).
    assert_eq!(d.primary, Some([99, 0, 1, 3]));
    assert_eq!(
        d.skills,
        Some(vec![
            (core.skill_by_key("base:archery").unwrap(), 2),
            (core.skill_by_key("base:necromancy").unwrap(), 3),
        ])
    );
    let artifacts = d.artifacts.as_ref().unwrap();
    // The content's positions: the fifth misc (13) before the machines (14 to 17) and the book
    // (18).
    assert_eq!(artifacts.worn.len(), 19);
    let worn: Vec<_> = (0..)
        .zip(&artifacts.worn)
        .filter_map(|(at, a)| a.map(|a| (at, a.artifact, a.spell)))
        .collect();
    assert_eq!(
        worn,
        [
            (3, artifact("base:centaurs_axe"), None),
            (13, artifact("base:clover_of_fortune"), None),
            (14, artifact("base:ballista"), None),
            (18, artifact("base:spell_book"), None),
        ]
    );
    let backpack: Vec<_> = artifacts.backpack.iter().map(|a| a.artifact).collect();
    assert_eq!(backpack, [artifact("base:blackshard_of_the_dead_knight")]);
    assert_eq!(
        d.spells,
        Some(vec![
            core.spell_by_key("base:summon_boat").unwrap(),
            core.spell_by_key("base:town_portal").unwrap(),
        ])
    );
    assert_eq!(setup.validate(&SOD), Ok(()));
}

/// The test map's hero wearing these (map entry, artifact code) pairs.
fn wearing(m: &mut RawMap, entries: &[(usize, u16)]) {
    let mut worn = vec![None; 19];
    for &(at, code) in entries {
        worn[at] = Some(code);
    }
    body(m).artifacts = Some(Artifacts {
        worn,
        backpack: vec![],
    });
}

// covers: HER-ART-001, HER-ART-007
#[test]
fn a_placed_heros_artifacts_keep_the_maps_positions() {
    // Every entry to its position: the head to the feet, misc 1 to 4, the machines and the book
    // in the map's order; SoD's fifth misc (the map's 18) before the machines (the content's 13).
    let map_codes: [u16; 19] = [
        19, 42, 33, 7, 13, 25, 37, 45, 32, 46, 47, 48, 49, 4, 5, 6, 3, 0, 50,
    ];
    let entries: Vec<(usize, u16)> = (0..).zip(map_codes).collect();
    let artifacts = customised(|m| wearing(m, &entries)).artifacts.unwrap();
    let core = SOD.core();
    let keys: Vec<Option<String>> = artifacts
        .worn
        .iter()
        .map(|a| a.map(|a| core.artifact(a.artifact).unwrap().key.to_string()))
        .collect();
    let content: [u16; 19] = [
        19, 42, 33, 7, 13, 25, 37, 45, 32, 46, 47, 48, 49, 50, 4, 5, 6, 3, 0,
    ];
    let expected: Vec<Option<String>> = content
        .iter()
        .map(|&code| Some(codes::ARTIFACTS[usize::from(code)].to_string()))
        .collect();
    assert_eq!(keys, expected);
    let mut m = map();
    wearing(&mut m, &entries);
    assert_eq!(import(&m, &SOD).unwrap().validate(&SOD), Ok(()));
    // An entry its position does not take is left out, in the map's order, as the original's
    // loader: a misc artifact on the left hand (the Tutorial's second hero's Shackles of War, 125),
    // Angelic Alliance (129) on the right hand after a helm on the head it locks; RoE's rules have
    // no fifth misc position (the original refuses it before SoD).
    let left = |entries: &[(usize, u16)], rules: &GameRuleset| {
        let mut m = map();
        wearing(&mut m, entries);
        let setup = import(&m, rules).unwrap();
        assert_eq!(setup.validate(rules), Ok(()));
        let artifacts = setup.heroes[0].details.artifacts.clone().unwrap();
        (0..)
            .zip(artifacts.worn)
            .filter_map(|(at, a)| a.map(|a| (at, a.artifact)))
            .collect::<Vec<(usize, _)>>()
    };
    assert_eq!(
        left(&[(4, 125), (9, 125)], &SOD),
        [(9, artifact(core, 125))]
    );
    assert_eq!(left(&[(0, 19), (3, 129)], &SOD), [(0, artifact(core, 19))]);
    assert_eq!(left(&[(3, 129), (5, 25)], &SOD), [(3, artifact(core, 129))]);
    // Titan's Thunder (135) on the right hand equips a Spell Book (0) on the empty book position
    // (E08 T49b, HER-ART-007): the map's own book entry, later in its order, finds it taken; a
    // hero wearing the Thunder without a book entry gets one all the same.
    let book = artifact(core, 0);
    let thunder = artifact(core, 135);
    assert_eq!(left(&[(3, 135)], &SOD), [(3, thunder), (18, book)]);
    assert_eq!(left(&[(3, 135), (17, 0)], &SOD), [(3, thunder), (18, book)]);
    let roe = rules(1);
    assert_eq!(left(&[(18, 46)], &roe), []);
    assert_eq!(left(&[(17, 0)], &roe), [(17, artifact(roe.core(), 0))]);
    assert_eq!(
        roe.core()
            .artifact_slots()
            .iter()
            .map(|s| usize::from(s.count))
            .sum::<usize>(),
        18
    );
}

/// An artifact of `core` by its map code.
fn artifact(core: &h3_content::Ruleset, code: u16) -> h3_content::ArtifactTypeId {
    core.artifact_by_key(codes::ARTIFACTS[usize::from(code)])
        .unwrap()
}

// covers: GAM-TEM-001
#[test]
fn a_maps_teams_carry_over_else_each_colour_is_its_own() {
    let teams = |m: &RawMap| -> Vec<u8> {
        let setup = import(m, &SOD).unwrap();
        setup.players.iter().map(|p| p.team).collect()
    };
    // Red, and a blue a human may play.
    let mut m = map();
    m.players[1] = Player {
        human: true,
        computer: true,
        details: m.players[0].details.clone(),
    };
    assert_eq!(teams(&m), [0, 1]);
    m.teams = Some(Teams {
        count: 1,
        of_player: [0; 8],
    });
    assert_eq!(teams(&m), [0, 0]);
    m.teams = Some(Teams {
        count: 2,
        of_player: [1, 0, 0, 0, 0, 0, 0, 0],
    });
    assert_eq!(teams(&m), [1, 0]);
}

// covers: GAM-BAT-010, GAM-BAT-011
#[test]
fn a_maps_player_kinds_and_object_classes_carry_over() {
    // A computer-only blue beside red, whom a human may play.
    let mut m = map();
    m.players[1] = Player {
        human: false,
        computer: true,
        details: m.players[0].details.clone(),
    };
    let setup = import(&m, &SOD).unwrap();
    let kinds: Vec<(u8, bool)> = setup.players.iter().map(|p| (p.colour, p.human)).collect();
    assert_eq!(kinds, [(0, true), (1, false)]);
    // Each class's scenery (`codes::scenery`, 0x40FCA0's and 0x41ADB0's tables).
    let kinds = [
        (114, Scenery::Tree),
        (115, Scenery::Tree),
        (135, Scenery::Tree),
        (137, Scenery::Tree),
        (155, Scenery::Tree),
        (159, Scenery::Tree),
        (160, Scenery::Tree),
        (123, Scenery::Mountain),
        (133, Scenery::Mountain),
        (134, Scenery::Mountain),
        (136, Scenery::Mountain),
        (157, Scenery::Mountain),
        (158, Scenery::Mountain),
        (119, Scenery::DeadVegetation),
        (17, Scenery::Ownable),
        (20, Scenery::Ownable),
        (33, Scenery::Ownable),
        (42, Scenery::Ownable),
        (53, Scenery::Ownable),
        (77, Scenery::Ownable),
        (87, Scenery::Ownable),
        (116, Scenery::Other),
        (124, Scenery::Other),
        (161, Scenery::Other),
        // E08 T93b: the random dwellings are 17 or 20 from the load on.
        (216, Scenery::Ownable),
        (217, Scenery::Ownable),
        (218, Scenery::Ownable),
        (78, Scenery::Other),
        // The classes loaded as another count as that one: the vertical garrison as 33 (E08 T113b),
        // the AB mine as 53, the expansions' decorations as the base game's.
        (219, Scenery::Ownable),
        (220, Scenery::Ownable),
        (165, Scenery::Tree),
        (186, Scenery::Tree),
        (199, Scenery::Tree),
        (204, Scenery::Tree),
        (174, Scenery::Mountain),
        (184, Scenery::Mountain),
        (202, Scenery::Mountain),
        (170, Scenery::DeadVegetation),
        (167, Scenery::Other),
        (205, Scenery::Other),
        (221, Scenery::Other),
    ];
    for (class, scenery) in kinds {
        let mut m = map();
        m.templates[0].class = class;
        let objects = import_map(&m, &SOD).unwrap().objects;
        assert_eq!(objects[0].scenery, scenery, "class {class}");
    }
}

// covers: CPU-STA-009
#[test]
fn an_objects_class_is_the_originals_once_loaded_and_drawn() {
    // The classes the original loads as another, against their harvest (`object_class_groups`).
    let harvest = include_str!("../../../../packs/sod/rmg.toml");
    let groups = harvest
        .lines()
        .find_map(|line| line.strip_prefix("object_class_groups = "))
        .unwrap();
    let numbers: Vec<u32> = groups
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect();
    assert_eq!(numbers.len(), 92);
    let mut game: Vec<u32> = (0..232).collect();
    for pair in numbers.chunks(2) {
        game[usize::try_from(pair[0]).unwrap()] = pair[1];
    }
    // The random objects' at a new game (0x4C9DD0, 0x4CAA70).
    for (random, class) in [
        (65..70, 5),
        (71..76, 54),
        (162..165, 54),
        (76..77, 79),
        (77..78, 98),
    ] {
        game[random].fill(class);
    }
    for (class, expected) in (0..).zip(game) {
        assert_eq!(
            u32::from(codes::game_class(class)),
            expected,
            "class {class}"
        );
    }
    // One past every class the original knows: itself; past the state's u16: none.
    assert_eq!(codes::game_class(1_000), 1_000);
    assert_eq!(codes::game_class(70_000), 0);
    // The import gives an object its template's: a random monster's, a decoration's.
    let mut m = map();
    m.templates[0].class = 199;
    assert_eq!(import_map(&m, &SOD).unwrap().objects[0].class, 155);
}

// covers: GAM-BAT-012
#[test]
fn a_placed_heros_sex_is_the_bodys_else_the_map_wide_entrys() {
    let sex = |own: u8, entry: Option<u8>| {
        customised(|m| {
            body(m).sex = own;
            if let Some(code) = entry {
                m.custom_heroes = vec![CustomHero {
                    hero_type: 0,
                    sex: code,
                    ..CustomHero::default()
                }];
            }
        })
        .sex
    };
    assert_eq!(sex(0xFF, None), None);
    assert_eq!(sex(1, None), Some(HeroSex::Female));
    assert_eq!(sex(0, Some(1)), Some(HeroSex::Male));
    assert_eq!(sex(0xFF, Some(1)), Some(HeroSex::Female));
    assert_eq!(sex(0xFF, Some(0)), Some(HeroSex::Male));
    // Any other code is the type's own.
    assert_eq!(sex(2, Some(0xFF)), None);
}

// covers: GAM-HER-006
#[test]
fn a_placed_heros_look_is_its_bodys_and_the_disposed_heroes_are_the_setups_looks() {
    let look = |name: Option<&str>, portrait| HeroLook {
        name: name.map(String::from),
        portrait,
    };
    assert_eq!(customised(|_| {}).look, HeroLook::default());
    // Its name decoded as Windows-1252 (0x80 the euro sign), its portrait as stored.
    let own = customised(|m| {
        let h = body(m);
        h.name = Some(Text(b"Ser \x80ob".to_vec()));
        h.portrait = Some(12);
    });
    assert_eq!(own.look, look(Some("Ser \u{20AC}ob"), Some(12)));
    // An empty name is the type's.
    let empty = customised(|m| body(m).name = Some(Text(Vec::new())));
    assert_eq!(empty.look, HeroLook::default());
    // SoD's disposed heroes by type, in the map's order: an empty name and a portrait 0xFF the
    // type's; a type past the format's refused.
    let core = SOD.core();
    let id = |code: usize| core.hero_type_by_key(codes::HERO_TYPES[code]).unwrap();
    let disposed = |hero_type, portrait, name: &[u8]| DisposedHero {
        hero_type,
        portrait,
        name: Text(name.to_vec()),
        players: 0xFF,
    };
    let mut m = map();
    m.disposed_heroes = vec![
        disposed(5, 0xFF, b"Gunnar"),
        disposed(1, 7, b""),
        disposed(2, 0xFF, b""),
    ];
    let setup = import(&m, &SOD).unwrap();
    assert_eq!(
        setup.hero_looks,
        [
            (id(5), look(Some("Gunnar"), None)),
            (id(1), look(None, Some(7))),
            (id(2), HeroLook::default()),
        ]
    );
    m.disposed_heroes = vec![disposed(u8::MAX, 0, b"")];
    assert!(matches!(
        import(&m, &SOD),
        Err(ImportError::UnknownCode {
            what: "hero type",
            ..
        })
    ));
}

#[test]
fn the_body_wins_over_the_hero_types_map_wide_entry() {
    let core = SOD.core();
    let entry = CustomHero {
        hero_type: 0,
        experience: Some(500),
        secondary_skills: Some(vec![(0, 1)]),
        spells: Some(Bits(vec![1, 0, 0, 0, 0, 0, 0, 0, 0])),
        primary_skills: Some([1, 2, 3, 4]),
        sex: 0xFF,
        ..CustomHero::default()
    };
    let d = customised(|m| m.custom_heroes = vec![entry.clone()]);
    assert_eq!(d.experience, Some(500));
    assert_eq!(d.primary, Some([1, 2, 3, 4]));
    assert_eq!(
        d.skills,
        Some(vec![(core.skill_by_key("base:pathfinding").unwrap(), 1)])
    );
    assert_eq!(d.spells.map(|s| s.len()), Some(1));
    let d = customised(|m| {
        m.custom_heroes = vec![entry.clone()];
        let h = body(m);
        h.experience = Some(0);
        h.primary_skills = Some([5, 5, 5, 5]);
        h.spells = Some(Bits(vec![0; 9]));
    });
    assert_eq!(d.experience, Some(0), "SoD's flag makes 0 an experience");
    assert_eq!(d.primary, Some([5, 5, 5, 5]));
    assert_eq!(d.spells, Some(vec![]));
}

// covers: GAM-HER-001, TWN-SET-005
#[test]
fn the_map_wide_entries_that_set_a_field_are_the_setups_customised_types() {
    let core = SOD.core();
    let id = |code: usize| core.hero_type_by_key(codes::HERO_TYPES[code]).unwrap();
    let mut m = map();
    m.custom_heroes = vec![
        CustomHero {
            hero_type: 112,
            experience: Some(2000),
            sex: 0xFF,
            ..CustomHero::default()
        },
        // A biography alone: nothing of the entry (its text goes with the biographies), left out.
        CustomHero {
            hero_type: 113,
            biography: Some(Text(b"A life".to_vec())),
            sex: 0xFF,
            ..CustomHero::default()
        },
        CustomHero {
            hero_type: 26,
            sex: 1,
            ..CustomHero::default()
        },
    ];
    let setup = import(&m, &SOD).unwrap();
    let experience = HeroDetailsSetup {
        experience: Some(2000),
        ..HeroDetailsSetup::default()
    };
    let female = HeroDetailsSetup {
        sex: Some(HeroSex::Female),
        ..HeroDetailsSetup::default()
    };
    assert_eq!(
        setup.custom_types,
        vec![(id(112), experience), (id(26), female)]
    );
    // covers: GAM-HER-008
    assert_eq!(setup.biographies, [(id(113), "A life".to_string())]);
    // The placed hero's own type is not customised: its details stay the body's.
    assert_eq!(setup.heroes[0].details, HeroDetailsSetup::default());
    // An entry's field the import refuses as a placed hero's: a skill code past the table.
    m.custom_heroes = vec![CustomHero {
        hero_type: 112,
        secondary_skills: Some(vec![(200, 1)]),
        sex: 0xFF,
        ..CustomHero::default()
    }];
    assert_eq!(
        import(&m, &SOD).unwrap_err(),
        ImportError::UnknownCode {
            what: "secondary skill",
            code: 200
        }
    );
    // A type code past the table is refused.
    m.custom_heroes = vec![CustomHero {
        hero_type: 200,
        ..CustomHero::default()
    }];
    assert_eq!(
        import(&m, &SOD).unwrap_err(),
        ImportError::UnknownCode {
            what: "hero type",
            code: 200
        }
    );
}

#[test]
fn before_sod_experience_0_and_the_spell_byte_mean_the_types() {
    let roe = |experience| {
        customised(|m| {
            m.header.version = Version::Ab;
            body(m).experience = Some(experience);
        })
    };
    assert_eq!(roe(0).experience, None);
    assert_eq!(roe(40).experience, Some(40));
    let ab = |spell| {
        customised(|m| {
            m.header.version = Version::Ab;
            body(m).spell = Some(spell);
        })
        .spells
    };
    assert_eq!(ab(0xFE), None);
    assert_eq!(ab(0xFF), Some(vec![]));
    // Another spell beside the type's own (Orrin has none); a hero type with a spell keeps it.
    let core = SOD.core();
    assert_eq!(
        ab(9),
        Some(vec![core.spell_by_key("base:town_portal").unwrap()])
    );
    let (caster, own) = (0u8..)
        .zip(codes::HERO_TYPES)
        .find_map(|(code, key)| {
            let spells = &core.hero_type(core.hero_type_by_key(key)?)?.spells;
            (!spells.is_empty()).then(|| (code, spells.clone()))
        })
        .unwrap();
    let with = |spell| {
        customised(|m| {
            m.header.version = Version::Ab;
            let h = body(m);
            h.hero_type = caster;
            h.spell = Some(spell);
        })
        .spells
    };
    let mut expected = own.clone();
    expected.push(core.spell_by_key("base:town_portal").unwrap());
    assert_eq!(with(9), Some(expected));
    let code = codes::SPELLS
        .iter()
        .position(|k| core.spell_by_key(k) == Some(own[0]))
        .unwrap();
    assert_eq!(
        with(u8::try_from(code).unwrap()),
        Some(own),
        "the type's own spell once"
    );
}

#[test]
fn a_heros_experience_passes_as_it_is_and_unknown_codes_are_refused() {
    // E08 T29: a custom experience of a level above 1, the body's or the map-wide entry's,
    // imports as it is; the game gives its levels at load (GAM-SET-002).
    let experience = |edit: fn(&mut RawMap)| customised(edit).experience;
    assert_eq!(experience(|m| body(m).experience = Some(1000)), Some(1000));
    assert_eq!(
        experience(|m| {
            m.custom_heroes = vec![CustomHero {
                hero_type: 0,
                experience: Some(5_000_000),
                ..CustomHero::default()
            }];
        }),
        Some(5_000_000)
    );
    assert_eq!(
        import_err(|m| body(m).secondary_skills = Some(vec![(28, 1)])),
        ImportError::UnknownCode {
            what: "secondary skill",
            code: 28
        }
    );
    assert_eq!(
        import_err(|m| body(m).spells = Some(Bits(vec![0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x08]))),
        ImportError::UnknownCode {
            what: "spell",
            code: 83
        }
    );
    assert_eq!(
        import_err(|m| {
            body(m).artifacts = Some(Artifacts {
                worn: vec![Some(141)],
                backpack: vec![],
            });
        }),
        ImportError::UnknownCode {
            what: "artifact",
            code: 141
        }
    );
    // An AB artifact with RoE's rules.
    let mut m = map();
    body(&mut m).artifacts = Some(Artifacts {
        worn: vec![],
        backpack: vec![Some(128)],
    });
    assert_eq!(
        import(&m, &rules(1)),
        Err(ImportError::MissingContent("ab:armageddons_blade"))
    );
}

// covers: HER-ADV-002
/// The original packs' Diplomacy gives a join bonus of its level (E08 T20a1, the harvester's
/// gap-fill) beside its surrender discount: what the wandering monsters' answer will read.
#[test]
fn diplomacy_gives_a_join_bonus_of_its_level() {
    let core = SOD.core();
    let diplomacy = core
        .skill(core.skill_by_key("base:diplomacy").unwrap())
        .unwrap();
    for level in 1..=3u8 {
        let effects = diplomacy.effects(level);
        assert!(
            effects
                .iter()
                .any(|e| matches!(*e, HeroEffect::JoinBonus { level: l } if l == level)),
            "{effects:?}"
        );
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, HeroEffect::SurrenderDiscount { .. }))
        );
    }
}

// E08 T61a (increment 7's design note §7): what the map puts in increment 7's objects, their
// guards, the records and what makes a map unsupported or unknown. covers: ADV-OBJ-002
#[test]
fn increment_7_bodies_import_with_their_guards_and_records() {
    let core = SOD.core();
    let holds = |class: u32, body: Body| {
        import(&typed_map(class, 0, body), &SOD).map(|s| s.map.objects[0].clone())
    };
    let guards = |text: &[u8]| {
        let mut army = vec![None; 7];
        army[3] = Some(Stack {
            creature: 0,
            count: 6,
        });
        Some(Message {
            text: Text(text.to_vec()),
            guards: Some(army),
        })
    };
    // A scroll's guards ask only with a text; an artifact's always (D-29); a box's never.
    let scroll = |text: &[u8]| Body::Scroll {
        message: guards(text),
        spell: 0x0300_0000 | 15,
    };
    let asks = |object: ObjectSetup| object.guards.map(|g| (g.question, g.army.len()));
    assert_eq!(asks(holds(93, scroll(b"Q")).unwrap()), Some((true, 1)));
    assert_eq!(asks(holds(93, scroll(b"")).unwrap()), Some((false, 1)));
    let spell = |key: &str| core.spell_by_key(key).unwrap();
    // The scroll's spell is its u32's low byte.
    assert_eq!(
        holds(93, scroll(b"")).unwrap().holds,
        Holds::Artifact(ArtifactInstance::scroll(
            core.artifact_by_key("base:spell_scroll").unwrap(),
            spell("base:magic_arrow")
        ))
    );
    assert_eq!(
        asks(holds(66, Body::Artifact(guards(b""))).unwrap()),
        Some((true, 1))
    );
    let pandora = |message, rewards| Body::Pandora { message, rewards };
    assert_eq!(
        asks(holds(6, pandora(guards(b"Q"), Rewards::default())).unwrap()),
        Some((false, 1))
    );
    // A message without stacks guards nothing.
    let text_only = Some(Message {
        text: Text(b"Hello".to_vec()),
        guards: None,
    });
    assert_eq!(holds(66, Body::Artifact(text_only)).unwrap().guards, None);
    // A random stack among the guards: unsupported, the static layer unguarded.
    let mut random = guards(b"");
    random.as_mut().unwrap().guards.as_mut().unwrap()[0] = Some(Stack {
        creature: 0xFFFF - 3,
        count: 2,
    });
    let m = typed_map(5, 7, Body::Artifact(random));
    assert_eq!(
        import(&m, &SOD),
        Err(ImportError::Unsupported(Unsupported::RandomStack(0)))
    );
    assert_eq!(import_map(&m, &SOD).unwrap().objects[0].guards, None);
    // The Scholar's kinds: random, a primary skill, a skill, a spell; unknown codes.
    let scholar = |kind: i8, code: u8| holds(81, Body::Scholar { kind, code }).map(|o| o.holds);
    assert_eq!(scholar(-1, 9), Ok(Holds::Gift(None)));
    assert_eq!(
        scholar(0, 3),
        Ok(Holds::Gift(Some(ScholarGift::Primary(
            PrimarySkill::Knowledge
        ))))
    );
    assert_eq!(
        scholar(1, 7),
        Ok(Holds::Gift(Some(ScholarGift::Skill(
            core.skill_by_key("base:wisdom").unwrap()
        ))))
    );
    assert_eq!(
        scholar(2, 15),
        Ok(Holds::Gift(Some(ScholarGift::Spell(spell(
            "base:magic_arrow"
        )))))
    );
    let unknown = |what, code| Err(ImportError::UnknownCode { what, code });
    assert_eq!(scholar(0, 4), unknown("primary skill", 4));
    assert_eq!(scholar(1, 28), unknown("secondary skill", 28));
    assert_eq!(scholar(2, 200), unknown("spell", 200));
    assert_eq!(scholar(3, 0), unknown("scholar kind", 3));
    assert_eq!(scholar(-2, 0), unknown("scholar kind", 0xFE));
    // A Witch Hut's mask with a bit past the skills; a Shrine's unknown spell.
    assert_eq!(
        holds(113, Body::WitchHut(Bits(vec![0, 0, 0, 0x10]))).map(|o| o.holds),
        unknown("secondary skill", 28)
    );
    assert_eq!(
        holds(88, Body::Shrine { spell: 0x1_0000 }).map(|o| o.holds),
        unknown("spell", 0xFFFF)
    );
    // A record's codes: an unknown skill, artifact, spell or creature is an error.
    let record = |rewards: Rewards| holds(6, pandora(None, rewards)).map(|o| o.holds);
    for (rewards, what, code) in [
        (
            Rewards {
                skills: vec![(40, 1)],
                ..Rewards::default()
            },
            "secondary skill",
            40,
        ),
        (
            Rewards {
                artifacts: vec![999],
                ..Rewards::default()
            },
            "artifact",
            999,
        ),
        (
            Rewards {
                spells: vec![250],
                ..Rewards::default()
            },
            "spell",
            250,
        ),
        (
            Rewards {
                creatures: vec![Stack {
                    creature: 122,
                    count: 1,
                }],
                ..Rewards::default()
            },
            "creature",
            122,
        ),
    ] {
        assert_eq!(record(rewards), unknown(what, code));
    }
    // A negative primary byte and a resource loss stay as the map has them.
    let Ok(Holds::Record(read)) = record(Rewards {
        primary: [0xFF, 0, 5, 0],
        resources: [0, 0, 0, 0, 0, -10, 0],
        ..Rewards::default()
    }) else {
        panic!("not a record")
    };
    assert_eq!(read.hero.primary, [-1, 0, 5, 0]);
    assert_eq!(read.resources, [(ResourceId::from_index(5).unwrap(), -10)]);
    // A-24: more creature stacks than an army's slots, or a random one: unsupported, the static
    // layer keeps the box without its creatures.
    let pikemen = Stack {
        creature: 0,
        count: 1,
    };
    for (creatures, what) in [
        (vec![pikemen; 8], Unsupported::RewardArmy(0)),
        (
            vec![
                pikemen,
                Stack {
                    creature: 0xFFFF - 1,
                    count: 1,
                },
            ],
            Unsupported::RandomStack(0),
        ),
    ] {
        let m = typed_map(
            6,
            0,
            pandora(
                None,
                Rewards {
                    creatures,
                    ..Rewards::default()
                },
            ),
        );
        assert_eq!(import(&m, &SOD), Err(ImportError::Unsupported(what)));
        let Holds::Record(kept) = &import_map(&m, &SOD).unwrap().objects[0].holds else {
            panic!("not a record")
        };
        assert!(kept.creatures.is_empty());
    }
    // Seven stacks import; an event's flags and guards.
    let seven = record(Rewards {
        creatures: vec![pikemen; 7],
        ..Rewards::default()
    });
    assert!(matches!(seven, Ok(Holds::Record(r)) if r.creatures.len() == 7));
    let event = holds(
        26,
        Body::Event(EventBody {
            message: guards(b"Q"),
            players: 0x81,
            computer: true,
            remove_after_visit: false,
            ..EventBody::default()
        }),
    )
    .unwrap();
    assert_eq!(asks(event.clone()), Some((false, 1)));
    let Holds::Event(fired) = event.holds else {
        panic!("not an event")
    };
    assert_eq!(
        (fired.colours, fired.computer, fired.remove),
        (0x81, true, false)
    );
    // An event's or a box's random guards, or its record's: the first found.
    let m = typed_map(
        26,
        0,
        Body::Event(EventBody {
            rewards: Rewards {
                creatures: vec![pikemen; 9],
                ..Rewards::default()
            },
            ..EventBody::default()
        }),
    );
    assert_eq!(
        import(&m, &SOD),
        Err(ImportError::Unsupported(Unsupported::RewardArmy(0)))
    );
}

// covers: ADV-OBJ-012
#[test]
fn the_class_rule_sorts_every_class() {
    // E12 T9 (E12's increment 1 design note §7): each object is typed, out of the static layer,
    // refused as before, scenery or refused for its class (since E12 T27 no listed blocker:
    // `ADV-STUB-24` closed).
    let part = SOD.adventure();
    let blocker = |class: u32| {
        let setup = import(&typed_map(class, 0, Body::None), &SOD).unwrap();
        let o = setup.map.objects[0].clone();
        assert_eq!(
            import_map(&typed_map(class, 0, Body::None), &SOD).unwrap(),
            setup.map
        );
        (o.object_type, o.blocked, o.visitable)
    };
    let untyped = (None, TileMask::from_bits(0b11), TileMask::from_bits(1 << 8));
    // 1. Typed: the hole (124) is flagged scenery too, and the typed test comes first.
    assert!(part.scenery(124));
    assert_eq!(blocker(124).0, part.object_type_by_key("base:hole"));
    // 2. Out of the static layer: the hero (34), the boat (8) and the Grail (36) are no object.
    assert_eq!(import(&map(), &SOD).unwrap().map.objects.len(), 1);
    // 3. Refused as before: classes 18 and 19, the hero placeholder (214).
    assert_eq!(
        import(&typed_map(18, 0, Body::None), &SOD),
        Err(ImportError::DwellingClass(0))
    );
    assert_eq!(
        import_err(|m| m.templates[1].class = 214),
        ImportError::Unsupported(Unsupported::HeroPlaceholder(1))
    );
    // 4. Scenery: every class of the base pack's two ranges, a blocker without a type.
    for class in (114..=161).chain(165..=211).filter(|&c| c != 124) {
        assert_eq!(blocker(class), untyped, "class {class}");
    }
    // 5. E12's listed classes, blockers until E12 T19 and T27 typed them, none scenery: the last
    // three typed (the Seer's Hut and the Quest Guard hold a quest, `quests.rs`).
    for class in [15, 27, 37] {
        assert!(codes::object_type(class, 0).is_some() && !part.scenery(class));
        assert_ne!(blocker(class).0, None, "class {class}");
    }
    // 6. Refused: a class unknown to every table, or past them.
    for class in [0, 1, 3, 40, 232, 255, 1_000, u32::MAX] {
        assert_eq!(
            import(&typed_map(class, 0, Body::None), &SOD),
            Err(ImportError::Class(0)),
            "class {class}"
        );
        assert_eq!(
            import_map(&typed_map(class, 0, Body::None), &SOD),
            Err(ImportError::Class(0))
        );
    }
    // The index is the object's in the map's order.
    let mut m = map();
    m.templates.push(template(232, &[(0, 0)], &[]));
    m.objects.push(object(0, 2, 2, Body::None));
    assert_eq!(import(&m, &SOD), Err(ImportError::Class(2)));
    assert_eq!(
        ImportError::Class(2).to_string(),
        "object 2 is of a class the ruleset neither types nor knows as scenery"
    );
}

// covers: ADV-OBJ-012
#[test]
fn scenery_is_the_ruleset_s() {
    // E12 T9: the import asks the adventure part, so a pack's ranges decide; without base's
    // `scenery` a decoration class is refused like any unknown class.
    let base = h3_pack_adventure::BASE_ADVENTURE.replace("scenery = [[114, 161], [165, 211]]", "");
    assert_ne!(base, h3_pack_adventure::BASE_ADVENTURE);
    let mut packs = ORIGINAL_PACKS;
    packs[0].1 = &base;
    let bare = rules_of(&packs);
    assert!(bare.adventure().scenery_ranges().is_empty());
    assert_eq!(
        import(&typed_map(118, 0, Body::None), &bare),
        Err(ImportError::Class(0))
    );
    assert!(import(&typed_map(124, 0, Body::None), &bare).is_ok());
    assert!(import(&typed_map(15, 0, Body::None), &bare).is_ok());
}
