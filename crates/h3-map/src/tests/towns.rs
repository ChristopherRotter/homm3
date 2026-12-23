//! Tests of the import of the towns, the players' starts, the random heroes, the heroes moved onto
//! a town's entrance and the hero pool's inputs (E09 T7a1, map import v16; design note
//! `docs/epics/E09-design.md` §7); since E09 T8a1 (map import v18, §8) the towns' type, owners and
//! formations.

use std::collections::BTreeSet;

use h3_adventure::{COMPUTER_KINDS, HUMAN_KIND, Holds, Patrol, Pos as TilePos, TileMask};
use h3_content::{FactionId, Formation, HeroTypeId, SpellId};
use h3_contracts::{HeroId, PlayerId, TownId};
use h3_game::{
    BuildingsSetup, ComputerKind, FactionChoice, FactionSet, GameRuleset, GameSetup, GameState,
    GarrisonCreature, GarrisonStack, MainTown, SlotSet, TownEventSetup, TownFaction, TownSetup,
};

use super::import::{ROE, SOD, object, template};
use super::{limits, read, sample};
use crate::import::codes;
use crate::model::{
    Bits, Body, Buildings, CustomHero, DisposedHero, HeroBody, MainTown as MapMainTown, Player,
    PlayerDetails, Pos, RawMap, Stack, Teams, Text, Tile, TimedEvent, TownBody, TownEvent, Version,
};
use crate::{ImportError, Unsupported, import};

/// A town's template: its picture blocks five tiles of its row and three of the row above, its
/// entrance two columns left of its anchor is blocked and visited (the shipped towns' masks); the
/// property plans' towns too (E09 T9b1, [`super::play::TownPlan`]).
pub(super) fn town_template(class: u32, subclass: u32) -> crate::model::Template {
    crate::model::Template {
        subclass,
        ..template(
            class,
            &[
                (0, 0),
                (1, 0),
                (2, 0),
                (3, 0),
                (4, 0),
                (1, 1),
                (2, 1),
                (3, 1),
            ],
            &[(2, 0)],
        )
    }
}

/// A town's body owned by `owner` (`0xFF` neutral), standard without a Fort, no alignment.
pub(super) fn town_body(owner: u8) -> Body {
    Body::Town(Box::new(TownBody {
        owner,
        alignment: 0xFF,
        ..TownBody::default()
    }))
}

/// A hero's body of `owner` and type code `hero_type`, its sex the type's.
pub(super) fn hero_body(owner: u8, hero_type: u8) -> Body {
    Body::Hero(Box::new(HeroBody {
        owner,
        hero_type,
        sex: 0xFF,
        ..HeroBody::default()
    }))
}

/// An 8 × 8 map of `v` (red plays, the sample's eight factions allowed): templates 0 a Castle
/// (class 98), 1 a random town (77), 2 a hero (34), 3 a random hero (70), 4 a prison (62), each
/// hero visited one column left of its anchor; a red Castle anchored at (6, 4), its entrance
/// (4, 4).
pub(super) fn town_map(v: Version) -> RawMap {
    let mut m = sample(v);
    m.header.size = 8;
    m.terrain.size = 8;
    m.terrain.tiles = vec![Tile::default(); 64];
    m.templates = vec![
        town_template(98, 0),
        town_template(77, 0),
        template(34, &[(1, 0)], &[(1, 0)]),
        template(70, &[(1, 0)], &[(1, 0)]),
        template(62, &[(1, 0)], &[(1, 0)]),
    ];
    m.objects = vec![object(6, 4, 0, town_body(0))];
    m
}

/// The import of `m` with the original packs' rules.
fn imported(m: &RawMap) -> GameSetup {
    import(m, &SOD).unwrap()
}

fn faction(rules: &GameRuleset, key: &str) -> FactionId {
    rules.core().faction_by_key(key).unwrap()
}

fn details(m: &mut RawMap) -> &mut PlayerDetails {
    m.players[0].details.as_mut().unwrap()
}

// covers: ADV-OBJ-002, ADV-OWN-002
#[test]
fn a_town_is_typed_with_its_owner_and_formation() {
    // E09 T8a1: the classes 98 and 77 the type `town`, the template's footprint (the entrance
    // blocked and visited), the owner the player of its colour (none for neutral), the garrison's
    // formation the map's byte (0 loose, any other tight).
    let mut m = town_map(Version::Sod);
    let tight = TownBody {
        owner: 0xFF,
        alignment: 0xFF,
        formation: 2,
        ..TownBody::default()
    };
    m.objects.push(object(6, 7, 1, Body::Town(Box::new(tight))));
    let setup = imported(&m);
    let town = SOD.adventure().object_type_by_key("base:town");
    let objects = &setup.map.objects;
    assert!(town.is_some());
    assert_eq!(
        (objects[0].object_type, objects[1].object_type),
        (town, town)
    );
    assert_eq!(objects[0].visitable, TileMask::from_bits(1 << 2));
    assert_eq!(
        objects[0].blocked,
        TileMask::from_bits(0b1_1111 | 0b1110 << 8)
    );
    assert_eq!(objects[0].owner, Some(PlayerId::new(0)));
    assert_eq!(
        objects[0].holds,
        Holds::Town {
            formation: Formation::Loose
        }
    );
    assert_eq!(objects[1].owner, None);
    assert_eq!(
        objects[1].holds,
        Holds::Town {
            formation: Formation::Tight
        }
    );
    // The game builds them: one record per town of the static map, red's main town its own.
    let rules = &*SOD;
    let state = h3_game::GameState::new(rules, &setup, 3).unwrap();
    assert_eq!(state.adventure().map().towns(), [0, 1]);
    // A town of a colour nobody plays is refused, as every ownable object's.
    m.objects[1] = object(6, 7, 1, town_body(3));
    assert_eq!(import(&m, &SOD), Err(ImportError::ObjectOwner(1)));
}

// covers: TWN-SET-001
#[test]
fn a_players_factions_are_its_allowed_towns_the_rules_have() {
    let keys = [
        "base:castle",
        "base:rampart",
        "base:tower",
        "base:inferno",
        "base:necropolis",
        "base:dungeon",
        "base:stronghold",
        "base:fortress",
        "ab:conflux",
    ];
    let set = |rules: &GameRuleset, keys: &[&str]| {
        keys.iter()
            .map(|key| faction(rules, key))
            .fold(FactionSet::EMPTY, FactionSet::with)
    };
    let start = |v, allowed, rules: &GameRuleset| {
        let mut m = town_map(v);
        details(&mut m).allowed_towns = allowed;
        import(&m, rules).unwrap().players[0].start
    };
    // Several: Random; an SoD map's eight bits are eight factions (decision 14: only an
    // RoE-format map's add Conflux).
    let eight = start(Version::Sod, 0xFF, &SOD);
    assert_eq!(eight.factions, set(&SOD, &keys[..8]));
    assert_eq!(eight.choice, Some(FactionChoice::Random));
    assert_eq!(
        (eight.pick, eight.main_town, eight.random_hero),
        (None, None, false)
    );
    assert_eq!(start(Version::Ab, 0x1FF, &SOD).factions, set(&SOD, &keys));
    // An RoE-format map's player with all eight: Conflux too when the rules have it.
    assert_eq!(start(Version::RoE, 0xFF, &SOD).factions, set(&SOD, &keys));
    assert_eq!(
        start(Version::RoE, 0xFF, &ROE).factions,
        set(&ROE, &keys[..8])
    );
    assert_eq!(
        start(Version::RoE, 0x7F, &SOD).factions,
        set(&SOD, &keys[..7])
    );
    // Exactly one: Fixed.
    let castle = faction(&SOD, "base:castle");
    let one = start(Version::Sod, 0x01, &SOD);
    assert_eq!(
        (one.factions, one.choice),
        (set(&SOD, &keys[..1]), Some(FactionChoice::Fixed(castle)))
    );
    let conflux = start(Version::Sod, 0x100, &SOD);
    assert_eq!(
        conflux.choice,
        Some(FactionChoice::Fixed(faction(&SOD, "ab:conflux")))
    );
    // None (Conflux without its rules, no bit, bits past the factions): Random, which the game
    // refuses (E09 T7a2).
    for (allowed, rules) in [(0x100, &*ROE), (0, &*SOD), (0xFE00, &*SOD)] {
        let none = start(Version::Sod, allowed, rules);
        assert_eq!(
            (none.factions, none.choice),
            (FactionSet::EMPTY, Some(FactionChoice::Random))
        );
    }
    // The random-hero flag is the map's; a playing colour without details starts with none.
    let mut m = town_map(Version::Sod);
    details(&mut m).random_hero = true;
    m.players[1] = Player {
        human: false,
        computer: true,
        details: None,
    };
    let setup = imported(&m);
    assert!(setup.players[0].start.random_hero);
    assert_eq!(setup.players[1].start, h3_game::PlayerStart::default());
}

// covers: TWN-SET-001
/// E14 T7e (RMG-QUIRK-32), narrowed by E09 T87 (design note §163, decision 326): an RoE-format
/// map's player none of whose eight bits is set and whose main town is a Conflux town, which those
/// bits cannot name (the original random map generator writes one from a colour's Conflux choice),
/// has Conflux alone; a player with bits keeps them (the original's mask: a Castle bit beside a
/// Conflux main town is Castle), all eight also Conflux (decision 14); a Castle or a random main
/// town adds nothing (no bit: an empty set, Random, which the setup refuses), nor an AB or SoD
/// map's Conflux (its ninth bit names it).
#[test]
fn an_roe_maps_conflux_main_town_without_a_bit_has_conflux_alone() {
    let conflux = faction(&SOD, "ab:conflux");
    let castle = faction(&SOD, "base:castle");
    let start = |v, subclass: (u32, u32), allowed| {
        let mut m = town_map(v);
        m.templates[0] = town_template(subclass.0, subclass.1);
        let d = details(&mut m);
        d.allowed_towns = allowed;
        d.main_town = Some(MapMainTown {
            generate_hero: true,
            town_type: 0xFF,
            pos: Pos { x: 4, y: 4, z: 0 },
        });
        let start = imported(&m).players[0].start;
        (start.factions, start.choice)
    };
    let set = |factions: &[FactionId]| factions.iter().fold(FactionSet::EMPTY, |s, &f| s.with(f));
    assert_eq!(
        start(Version::RoE, (98, 8), 0),
        (set(&[conflux]), Some(FactionChoice::Fixed(conflux)))
    );
    let nine = start(Version::RoE, (98, 8), 0xFF);
    assert_eq!(nine.1, Some(FactionChoice::Random));
    assert_eq!(nine.0.iter().count(), 9);
    assert!(nine.0.contains(conflux));
    for (v, town) in [
        (Version::RoE, (98, 8)),
        (Version::RoE, (98, 0)),
        (Version::RoE, (77, 0)),
        (Version::Sod, (98, 8)),
    ] {
        assert_eq!(
            start(v, town, 0x01),
            (set(&[castle]), Some(FactionChoice::Fixed(castle)))
        );
    }
    for town in [(98, 0), (77, 0)] {
        assert_eq!(
            start(Version::RoE, town, 0),
            (FactionSet::EMPTY, Some(FactionChoice::Random))
        );
    }
}

// covers: TWN-SET-001
/// TD-49 (E09 T87, design note §163): the map's random-town flag adds nothing beside a player's
/// bits in an RoE-format map (decision 14's trigger, all eight bits, kept; the original adds
/// Conflux's bit for the flag on an edition that plays AB, which no shipped or generated map sets
/// apart from a full set).
#[test]
fn an_roe_maps_random_town_flag_adds_nothing_beside_its_bits() {
    let castle = faction(&SOD, "base:castle");
    let mut m = town_map(Version::RoE);
    let d = details(&mut m);
    d.allowed_towns = 0x01;
    d.random_town = true;
    let start = imported(&m).players[0].start;
    assert_eq!(
        (start.factions, start.choice),
        (
            FactionSet::EMPTY.with(castle),
            Some(FactionChoice::Fixed(castle))
        )
    );
}

// covers: GAM-SET-005
#[test]
fn adv_quirk_95_a_colour_s_ai_tactic_is_its_computer_s_kind() {
    let kinds = [
        (1, Some(ComputerKind::Warrior)),
        (2, Some(ComputerKind::Builder)),
        (3, Some(ComputerKind::Explorer)),
        (0, None),
        (-1, None),
        (4, None),
        (i8::MIN, None),
        (i8::MAX, None),
    ];
    for v in [Version::RoE, Version::Ab, Version::Sod] {
        let mut m = town_map(v);
        for (code, kind) in kinds {
            details(&mut m).ai_tactic = code;
            // The map's setting whoever plays the colour: who does is not the map's to say.
            for human in [true, false] {
                m.players[0].human = human;
                m.players[0].computer = !human;
                let mut setup = imported(&m);
                assert_eq!(setup.players[0].start.kind, kind, "{v:?}, {code}, {human}");
                assert_eq!(setup.players[0].human, human);
                // A human's seat has the human's kind; made a computer's before the build, the
                // map's, or a drawn one where the map sets none.
                let played = |setup: &GameSetup, seed| {
                    let state = GameState::new(&SOD, setup, seed).unwrap();
                    state.adventure().kind(PlayerId::new(0)).unwrap()
                };
                if human {
                    assert_eq!(played(&setup, 1), HUMAN_KIND);
                    setup.players[0].human = false;
                }
                let seen: BTreeSet<u8> = (0..12).map(|seed| played(&setup, seed)).collect();
                let expected =
                    kind.map_or(0..COMPUTER_KINDS, |kind| kind.number()..kind.number() + 1);
                assert_eq!(seen, expected.collect());
            }
        }
    }
}

// covers: TWN-SET-001
#[test]
fn a_main_town_is_the_town_whose_entrance_the_header_names() {
    let mut m = town_map(Version::Sod);
    // A second town, random, anchored at (6, 7): its entrance (4, 7).
    m.objects.push(object(6, 7, 1, town_body(0)));
    for (pos, town) in [((4, 4), 0), ((4, 7), 1)] {
        for generate_hero in [false, true] {
            details(&mut m).main_town = Some(MapMainTown {
                generate_hero,
                town_type: 0xFF,
                pos: Pos {
                    x: pos.0,
                    y: pos.1,
                    z: 0,
                },
            });
            assert_eq!(
                imported(&m).players[0].start.main_town,
                Some(MainTown {
                    town: TownId::new(town),
                    generates_hero: generate_hero,
                })
            );
        }
    }
    // A position that is no town's entrance (the anchor, a blocked tile): typed (T-4).
    for pos in [(6, 4), (5, 4), (4, 5)] {
        details(&mut m).main_town = Some(MapMainTown {
            generate_hero: true,
            town_type: 0,
            pos: Pos {
                x: pos.0,
                y: pos.1,
                z: 0,
            },
        });
        assert_eq!(import(&m, &SOD), Err(ImportError::MainTown(0)));
    }
}

#[test]
fn a_fixed_towns_faction_is_its_subclasss() {
    let keys = [
        "base:castle",
        "base:rampart",
        "base:tower",
        "base:inferno",
        "base:necropolis",
        "base:dungeon",
        "base:stronghold",
        "base:fortress",
        "ab:conflux",
    ];
    let mut m = town_map(Version::Sod);
    for (subclass, key) in (0..).zip(keys) {
        m.templates[0].subclass = subclass;
        assert_eq!(
            imported(&m).towns[0].faction,
            TownFaction::Fixed(faction(&SOD, key))
        );
    }
    m.templates[0].subclass = 9;
    assert_eq!(import(&m, &SOD), Err(ImportError::Subclass(0)));
    m.templates[0].subclass = 8;
    assert_eq!(
        import(&m, &ROE),
        Err(ImportError::MissingContent("ab:conflux"))
    );
}

#[test]
fn a_random_towns_alignment_is_a_colour_or_none() {
    let mut m = town_map(Version::Sod);
    m.objects.push(object(6, 7, 1, town_body(0xFF)));
    let alignment = |m: &mut RawMap, byte| {
        if let Body::Town(town) = &mut m.objects[1].body {
            town.alignment = byte;
        }
        import(m, &SOD).map(|setup| setup.towns[1].faction)
    };
    assert_eq!(
        alignment(&mut m, 0xFF),
        Ok(TownFaction::Random { alignment: None })
    );
    for colour in [0, 3, 7] {
        assert_eq!(
            alignment(&mut m, colour),
            Ok(TownFaction::Random {
                alignment: Some(colour)
            })
        );
    }
    // T-1: refused (TWN-QUIRK-1).
    for byte in [8, 127, 128, 254] {
        assert_eq!(alignment(&mut m, byte), Err(ImportError::Alignment(1)));
    }
}

#[test]
fn a_towns_buildings_garrison_name_and_events_are_the_maps() {
    let mut m = town_map(Version::Sod);
    let mut army = vec![None; 7];
    army[0] = Some(Stack {
        creature: 0,
        count: 5,
    });
    // Random stacks: −2 (level 1), −3 (level 1 upgraded), −15 (level 7 upgraded).
    army[1] = Some(Stack {
        creature: u16::MAX - 1,
        count: 3,
    });
    army[2] = Some(Stack {
        creature: u16::MAX - 2,
        count: 2,
    });
    army[4] = Some(Stack {
        creature: u16::MAX - 14,
        count: 1,
    });
    // A count of 0 is an empty slot, whatever its code.
    army[6] = Some(Stack {
        creature: 9999,
        count: 0,
    });
    let event = TownEvent {
        event: TimedEvent {
            resources: [0, 0, 0, 0, 0, 0, 500],
            players: 0b101,
            human: true,
            computer: false,
            first_day: 4,
            interval: 7,
            ..TimedEvent::default()
        },
        buildings: [0x01, 0, 0, 0, 0, 0x01],
        creatures: [1, 2, 3, 4, 5, 6, 7],
    };
    m.objects[0].body = Body::Town(Box::new(TownBody {
        owner: 0,
        name: Some(Text(b"Caf\xe9 \x80\x81".to_vec())),
        garrison: Some(army),
        buildings: Buildings::Custom {
            built: [0x58, 0, 0x04, 0, 0, 0x01],
            forbidden: [0, 0x80, 0, 0, 0, 0xFF],
        },
        events: vec![event],
        alignment: 0xFF,
        ..TownBody::default()
    }));
    let town = imported(&m).towns.remove(0);
    let core = SOD.core();
    let gold = core
        .resources()
        .iter()
        .position(|r| r.key.as_str() == "base:gold")
        .and_then(h3_content::ResourceId::from_index)
        .unwrap();
    let stack = |slot, creature, count| GarrisonStack {
        slot,
        creature,
        count,
    };
    let random = |level, upgraded| GarrisonCreature::Random { level, upgraded };
    assert_eq!(
        town,
        TownSetup {
            faction: TownFaction::Fixed(faction(&SOD, "base:castle")),
            buildings: BuildingsSetup::Custom {
                built: SlotSet::from_bits(0x58 | 0x04 << 16 | 1 << 40),
                forbidden: SlotSet::from_bits(0x80 << 8 | 0x01 << 40),
            },
            garrison: Some(vec![
                stack(
                    0,
                    GarrisonCreature::Creature(core.creature_by_key("base:pikeman").unwrap()),
                    5
                ),
                stack(1, random(1, false), 3),
                stack(2, random(1, true), 2),
                stack(4, random(7, true), 1),
            ]),
            name: Some("Caf\u{e9} \u{20ac}\u{81}".to_owned()),
            events: vec![TownEventSetup {
                players: vec![PlayerId::new(0)],
                human: true,
                computer: false,
                first_day: 5,
                interval: 7,
                resources: vec![(gold, 500)],
                buildings: SlotSet::from_bits(1 | 1 << 40),
                creatures: vec![1, 2, 3, 4, 5, 6, 7],
            }],
            required_spells: Vec::new(),
            banned_spells: Vec::new(),
        }
    );
    // RoE's one-byte codes: 0xFE level 1, 0xF1 level 7 upgraded.
    let mut m = town_map(Version::RoE);
    let mut army = vec![None; 7];
    army[3] = Some(Stack {
        creature: 0xFE,
        count: 1,
    });
    army[5] = Some(Stack {
        creature: 0xF1,
        count: 1,
    });
    m.objects[0].body = Body::Town(Box::new(TownBody {
        garrison: Some(army),
        buildings: Buildings::Standard { fort: true },
        alignment: 0xFF,
        ..TownBody::default()
    }));
    let town = imported(&m).towns.remove(0);
    assert_eq!(town.buildings, BuildingsSetup::Standard { fort: true });
    assert_eq!(
        town.garrison,
        Some(vec![
            stack(3, random(1, false), 1),
            stack(5, random(7, true), 1)
        ])
    );
    // An empty custom garrison stays one; an unknown code with a count is refused.
    for (army, expected) in [
        (vec![None; 7], Ok(Some(vec![]))),
        (
            vec![Some(Stack {
                creature: 9999,
                count: 1,
            })],
            Err(ImportError::UnknownCode {
                what: "creature",
                code: 9999,
            }),
        ),
    ] {
        let mut m = town_map(Version::Sod);
        if let Body::Town(town) = &mut m.objects[0].body {
            town.garrison = Some(army);
        }
        assert_eq!(
            import(&m, &SOD).map(|mut s| s.towns.remove(0).garrison),
            expected
        );
    }
    // An event's resource the rules lack is refused (an AB map's with RoE's rules has none: the
    // resources are RoE's), as the map's timed events' are; a town without a town's body (never
    // the reader's) is a neutral town's defaults.
    let mut m = town_map(Version::Sod);
    m.objects[0].body = Body::None;
    m.objects.push(object(6, 7, 1, Body::None));
    let setup = imported(&m);
    assert_eq!(
        setup.towns,
        [
            TownSetup {
                faction: TownFaction::Fixed(faction(&SOD, "base:castle")),
                buildings: BuildingsSetup::Standard { fort: false },
                garrison: None,
                name: None,
                events: vec![],
                required_spells: Vec::new(),
                banned_spells: Vec::new(),
            },
            TownSetup {
                faction: TownFaction::Random { alignment: None },
                buildings: BuildingsSetup::Standard { fort: false },
                garrison: None,
                name: None,
                events: vec![],
                required_spells: Vec::new(),
                banned_spells: Vec::new(),
            },
        ]
    );
}

/// E09 T47a2 (map import v28, design §84): a town's required and banned spells, the spell of each
/// set bit 0 to 69 in spell order, bits 70 and 71 dropped; an RoE map's required set empty.
// covers: TWN-SET-012
#[test]
fn a_towns_required_and_banned_spells_are_the_maps() {
    let bits = |codes: &[usize]| {
        let mut bytes = vec![0u8; 9];
        for &code in codes {
            bytes[code / 8] |= 1 << (code % 8);
        }
        Bits(bytes)
    };
    let spells = |codes: &[usize]| -> Vec<SpellId> {
        let mut spells: Vec<SpellId> = codes
            .iter()
            .map(|&code| SOD.core().spell_by_key(codes::SPELLS[code]).unwrap())
            .collect();
        spells.sort_unstable();
        spells
    };
    for version in [Version::Ab, Version::Sod] {
        let mut m = town_map(version);
        m.objects[0].body = Body::Town(Box::new(TownBody {
            owner: 0,
            alignment: 0xFF,
            // Magic Arrow (15), Dimension Door (8), Titan's Lightning Bolt (57) and Armageddon (69)
            // required, Dimension Door also banned (TD-25: the draw leaves it out); 70 and 71 dropped.
            required_spells: Some(bits(&[69, 15, 8, 57, 70])),
            banned_spells: bits(&[8, 0, 71]),
            ..TownBody::default()
        }));
        let town = imported(&m).towns.remove(0);
        assert_eq!(town.required_spells, spells(&[8, 15, 57, 69]));
        assert_eq!(town.banned_spells, spells(&[0, 8]));
        assert_eq!(imported(&m).validate(&SOD), Ok(()));
    }
    // An RoE map reads no required set; its banned set as any map's; a town without its body, none.
    let mut m = town_map(Version::RoE);
    m.objects[0].body = Body::Town(Box::new(TownBody {
        owner: 0,
        alignment: 0xFF,
        banned_spells: bits(&[2]),
        ..TownBody::default()
    }));
    m.objects.push(object(6, 7, 1, Body::None));
    let setup = import(&m, &ROE).unwrap();
    assert_eq!(
        (
            &setup.towns[0].required_spells,
            &setup.towns[0].banned_spells
        ),
        (
            &vec![],
            &vec![ROE.core().spell_by_key("base:visions").unwrap()]
        )
    );
    assert!(setup.towns[1].required_spells.is_empty() && setup.towns[1].banned_spells.is_empty());
}

// covers: TWN-SET-010
#[test]
fn a_hero_right_of_a_towns_entrance_moves_onto_it() {
    // A placed hero and a random hero right of the entrances (5, 4) and (5, 7); a hero right of
    // an entrance it stands on stays (left of it the town's blocked tile).
    let mut m = town_map(Version::Sod);
    m.objects.push(object(6, 7, 1, town_body(0)));
    m.objects.push(object(6, 4, 2, hero_body(0, 0)));
    m.objects.push(object(6, 7, 3, hero_body(0, 0xFF)));
    let setup = imported(&m);
    let tiles: Vec<TilePos> = setup.heroes.iter().map(|h| h.pos).collect();
    assert_eq!(tiles, [TilePos::new(4, 4, 0), TilePos::new(4, 7, 0)]);
    // On the entrance itself: stays there (a town's visitor).
    let mut m = town_map(Version::Sod);
    m.objects.push(object(5, 4, 2, hero_body(0, 0)));
    assert_eq!(imported(&m).heroes[0].pos, TilePos::new(4, 4, 0));
    // Any other blocked tile of a town: unsupported (the original keeps it there; none on the
    // shipped maps).
    for (x, y) in [(7, 4), (4, 3), (5, 3)] {
        let mut m = town_map(Version::Sod);
        m.objects.push(object(x, y, 2, hero_body(0, 0)));
        assert_eq!(
            import(&m, &SOD),
            Err(ImportError::Unsupported(Unsupported::HeroInTown(1)))
        );
    }
    // A prisoner right of an entrance stays a blocker where it is, out of the pool.
    let mut m = town_map(Version::Sod);
    m.objects.push(object(6, 4, 4, hero_body(0xFF, 7)));
    let setup = imported(&m);
    assert!(setup.heroes.is_empty());
    assert_eq!(setup.map.objects[1].anchor, TilePos::new(6, 4, 0));
    let hero_type = |code: usize| {
        SOD.core()
            .hero_type_by_key(codes::HERO_TYPES[code])
            .unwrap()
    };
    let prisoners: Vec<HeroTypeId> = setup.prisoners.iter().map(|p| p.hero_type).collect();
    assert_eq!(prisoners, [hero_type(7)]);
}

// covers: GAM-HER-007
#[test]
fn a_hero_s_patrol_is_the_map_s_radius_around_the_tile_it_starts_on() {
    let patrolling = |owner, hero_type, patrol| {
        let mut body = hero_body(owner, hero_type);
        if let Body::Hero(hero) = &mut body {
            hero.patrol = patrol;
        }
        body
    };
    let around = |x, y, radius| {
        Some(Patrol {
            centre: TilePos::new(x, y, 0),
            radius,
        })
    };
    for version in [Version::RoE, Version::Ab, Version::Sod] {
        let of = |[placed, moved, random, held]: [u8; 4]| {
            let mut m = town_map(version);
            m.objects.push(object(6, 7, 1, town_body(0)));
            m.objects.push(object(3, 1, 2, patrolling(0, 1, placed)));
            // Right of the entrances (4, 4) and (4, 7): moved onto them first (TWN-SET-010).
            m.objects.push(object(6, 4, 2, patrolling(0, 0, moved)));
            m.objects.push(object(6, 7, 3, patrolling(0, 0xFF, random)));
            // A prisoner's centre is its Prison's entrance.
            m.objects.push(object(7, 1, 4, patrolling(0xFF, 7, held)));
            let setup = imported(&m);
            assert_eq!((setup.heroes.len(), setup.prisoners.len()), (3, 1));
            let heroes = setup.heroes.iter().map(|hero| hero.patrol);
            let held = setup.prisoners.iter().map(|hero| hero.patrol);
            heroes.chain(held).collect::<Vec<_>>()
        };
        assert_eq!(
            of([5, 0, 127, 1]),
            [
                around(2, 1, 5),
                around(4, 4, 0),
                around(4, 7, 127),
                around(6, 1, 1)
            ]
        );
        // None with the byte's top bit set: 0xFF in the maps, any other as the original reads it.
        assert_eq!(of([0xFF, 0x80, 0xC8, 0xFF]), [None; 4]);
    }
}

// covers: TWN-SET-010
#[test]
fn a_hero_on_another_team_s_town_s_entrance_is_refused() {
    // E09 T67b (T-29, `TWN-QUIRK-25`): blue plays; blue's hero on red's Castle's entrance (4, 4),
    // or right of it (moved onto it), refused; a random hero too.
    let two = || {
        let mut m = town_map(Version::Sod);
        m.players[1] = Player {
            human: false,
            computer: true,
            details: None,
        };
        m
    };
    for (x, template, hero_type) in [(4, 2, 0), (5, 2, 0), (5, 3, 0xFF)] {
        let mut m = two();
        m.objects
            .push(object(x + 1, 4, template, hero_body(1, hero_type)));
        assert_eq!(
            import(&m, &SOD),
            Err(ImportError::Unsupported(Unsupported::HeroAtEnemyTown(1)))
        );
    }
    // On red's team (the map's teams): an ally's visitor, supported.
    let mut m = two();
    m.teams = Some(Teams {
        count: 1,
        of_player: [0; 8],
    });
    m.objects.push(object(6, 4, 2, hero_body(1, 0)));
    let setup = imported(&m);
    assert_eq!(setup.heroes[0].pos, TilePos::new(4, 4, 0));
    // A neutral town's entrance (the siege against it, as today) and red's own: supported.
    let mut m = two();
    m.objects[0].body = town_body(0xFF);
    m.objects.push(object(6, 4, 2, hero_body(1, 0)));
    assert_eq!(imported(&m).heroes[0].owner, PlayerId::new(1));
    let mut m = two();
    m.objects.push(object(5, 4, 2, hero_body(0, 0)));
    assert_eq!(imported(&m).heroes[0].pos, TilePos::new(4, 4, 0));
}

#[test]
fn a_random_hero_is_a_placed_hero_without_its_type() {
    let mut m = town_map(Version::Sod);
    // The map-wide entry of type 0 is not a random hero's.
    m.custom_heroes = vec![CustomHero {
        hero_type: 0,
        experience: Some(5000),
        sex: 0xFF,
        ..CustomHero::default()
    }];
    let mut army = vec![None; 7];
    army[1] = Some(Stack {
        creature: 0,
        count: 12,
    });
    m.objects.push(object(
        2,
        1,
        3,
        Body::Hero(Box::new(HeroBody {
            owner: 0,
            hero_type: 0,
            experience: Some(1234),
            army: Some(army),
            formation: 1,
            sex: 0xFF,
            ..HeroBody::default()
        })),
    ));
    let setup = imported(&m);
    let [hero] = setup.heroes.as_slice() else {
        panic!("one hero expected");
    };
    assert_eq!(hero.hero_type, None);
    assert_eq!(hero.owner, PlayerId::new(0));
    assert_eq!(hero.pos, TilePos::new(1, 1, 0));
    assert_eq!(hero.formation, Formation::Tight);
    assert_eq!(hero.details.experience, Some(1234));
    assert!(matches!(&hero.army, h3_game::HeroArmy::Custom(stacks) if stacks.len() == 1));
    // The build draws its type (TWN-SET-008, E09 T7b1): one the map allows, taken by its owner.
    let game = h3_game::GameState::new(&SOD, &setup, 1).unwrap();
    let drawn = game.hero(HeroId::new(0)).unwrap().hero_type;
    assert!(setup.allowed_heroes.contains(&drawn));
    // AB's spell byte beside a random hero's type: the spell alone (the type's own unknown).
    let mut m = town_map(Version::Ab);
    m.objects.push(object(
        2,
        1,
        3,
        Body::Hero(Box::new(HeroBody {
            owner: 0,
            hero_type: 0xFF,
            spell: Some(0),
            sex: 0xFF,
            ..HeroBody::default()
        })),
    ));
    let spells = imported(&m).heroes[0].details.spells.clone();
    assert_eq!(spells.map(|s| s.len()), Some(1));
}

// covers: TWN-SET-009
#[test]
fn a_main_town_generating_a_hero_gets_one_on_its_entrance() {
    let mut m = town_map(Version::Sod);
    details(&mut m).main_town = Some(MapMainTown {
        generate_hero: false,
        town_type: 0,
        pos: Pos { x: 4, y: 4, z: 0 },
    });
    assert_eq!(imported(&m).validate(&SOD), Ok(()));
    // E09 T7b2b: the build draws the hero's type over the player's faction and stands it on the
    // town's entrance, its id after the map's heroes.
    details(&mut m).main_town.as_mut().unwrap().generate_hero = true;
    let setup = imported(&m);
    let game = h3_game::GameState::new(&SOD, &setup, 1).unwrap();
    let id = HeroId::new(u16::try_from(setup.heroes.len()).unwrap());
    let hero = game.adventure().hero(id).unwrap();
    assert_eq!(
        (hero.owner, hero.pos),
        (PlayerId::new(0), TilePos::new(4, 4, 0))
    );
    assert!(
        setup
            .allowed_heroes
            .contains(&game.hero(id).unwrap().hero_type)
    );
}

#[test]
fn the_pools_inputs_are_the_maps_allowed_heroes_masks_and_prisoners() {
    let types = |rules: &GameRuleset, codes: &mut dyn Iterator<Item = usize>| -> Vec<HeroTypeId> {
        codes
            .map(|code| {
                rules
                    .core()
                    .hero_type_by_key(codes::HERO_TYPES[code])
                    .unwrap()
            })
            .collect()
    };
    // An SoD map's 156 bits (the four past them unread); with RoE's rules the 128 RoE heroes.
    let m = town_map(Version::Sod);
    assert_eq!(imported(&m).allowed_heroes, types(&SOD, &mut (0..156)));
    assert_eq!(
        import(&m, &ROE).unwrap().allowed_heroes,
        types(&ROE, &mut (0..128))
    );
    // An RoE map's 128 bits and the 16 Conflux heroes when the rules have them, never the 12
    // campaign heroes.
    let mut m = town_map(Version::RoE);
    m.allowed_heroes.0[0] = 0b1111_1110;
    assert_eq!(imported(&m).allowed_heroes, types(&SOD, &mut (1..144)));
    assert_eq!(
        import(&m, &ROE).unwrap().allowed_heroes,
        types(&ROE, &mut (1..128))
    );
    // SoD's disposed heroes: each type with its mask in the map's order, a type the rules lack
    // left out; an unknown code refused.
    let mut m = town_map(Version::Sod);
    let disposed = |hero_type, players| DisposedHero {
        hero_type,
        players,
        ..DisposedHero::default()
    };
    m.disposed_heroes = vec![disposed(9, 0b11), disposed(130, 0x80), disposed(2, 0xFF)];
    let masks = |rules: &GameRuleset, entries: &[(usize, u8)]| -> Vec<(HeroTypeId, u8)> {
        entries
            .iter()
            .map(|&(code, mask)| (types(rules, &mut [code].into_iter())[0], mask))
            .collect()
    };
    assert_eq!(
        imported(&m).hero_masks,
        masks(&SOD, &[(9, 0b11), (130, 0x80), (2, 0xFF)])
    );
    assert_eq!(
        import(&m, &ROE).unwrap().hero_masks,
        masks(&ROE, &[(9, 0b11), (2, 0xFF)])
    );
    m.disposed_heroes.push(disposed(200, 1));
    let unknown = Err(ImportError::UnknownCode {
        what: "hero type",
        code: 200,
    });
    assert_eq!(import(&m, &SOD).map(|s| s.hero_masks), unknown);
    // The prisoners in the map's order, each of its body's type (E08 T141a: its body a placed
    // hero's); a type the rules lack, an unknown code and a Prison without a hero's body refused.
    let mut m = town_map(Version::Sod);
    m.objects.push(object(2, 1, 4, hero_body(0xFF, 140)));
    m.objects.push(object(2, 6, 4, hero_body(0xFF, 3)));
    let of = |setup: GameSetup| -> Vec<HeroTypeId> {
        setup.prisoners.iter().map(|p| p.hero_type).collect()
    };
    assert_eq!(of(imported(&m)), types(&SOD, &mut [140, 3].into_iter()));
    assert_eq!(
        import(&m, &ROE).map(of),
        Err(ImportError::MissingContent(codes::HERO_TYPES[140]))
    );
    let mut bodiless = m.clone();
    bodiless.objects.push(object(2, 3, 4, Body::None));
    assert_eq!(
        import(&bodiless, &SOD).map(of),
        Err(ImportError::PrisonBody(bodiless.objects.len() - 1))
    );
    m.objects.push(object(4, 1, 4, hero_body(0xFF, 200)));
    assert_eq!(import(&m, &SOD).map(of), unknown.map(|_: Vec<_>| vec![]));
}

/// The experiment writer's town (E04c T5b), read back: its faction, buildings and garrison, and a
/// hero of its owner right of its entrance moved onto it (TWN-SET-010).
#[test]
fn a_town_from_the_writer_imports_with_its_visitor() {
    use crate::writer as w;
    let mut players: [Option<w::Player>; w::PLAYERS] = Default::default();
    players[0] = Some(w::Player {
        human: true,
        computer: true,
        towns: 1 << 6,
    });
    let town = w::Town {
        tile: (12, 9),
        template: w::ObjectTemplate::from_objects_txt(
            "AVCstrx0.def 000001110000011110001111111111111111111111111111 \
             001000000000000000000000000000000000000000000000 011111111 011111111 98 6 1 0",
        )
        .unwrap(),
        owner: Some(0),
        garrison: Some([Some((86, 30)), None, None, None, None, None, None]),
        tight_formation: false,
        buildings: w::TownBuildings::Custom {
            built: [0x58, 0, 0, 0, 0, 0],
            forbidden: [0, 0, 0, 0, 0, 0x01],
        },
    };
    let map = w::Map {
        name: "Visitor".to_owned(),
        description: String::new(),
        size: 36,
        terrain: w::Terrain::Rough,
        patches: vec![],
        roads: vec![],
        players,
        objects: vec![
            w::MapObject::Town(town),
            w::MapObject::Hero(w::Hero {
                tile: (11, 9),
                owner: 0,
                hero_type: 0,
                class: 0,
                name: None,
                experience: None,
                skills: None,
                army: None,
                tight_formation: false,
                artifacts: None,
                spells: None,
                primary: None,
            }),
        ],
        underground: None,
        level_limit: 0,
        banned_skills: Vec::new(),
        banned_artifacts: Vec::new(),
        banned_spells: Vec::new(),
        events: Vec::new(),
        teams: None,
    };
    let m = read(&w::gzip(&w::write(&map).unwrap()), &limits()).unwrap();
    let setup = imported(&m);
    let stronghold = faction(&SOD, "base:stronghold");
    assert_eq!(
        setup.players[0].start.choice,
        Some(FactionChoice::Fixed(stronghold))
    );
    let [town] = setup.towns.as_slice() else {
        panic!("one town expected");
    };
    assert_eq!(town.faction, TownFaction::Fixed(stronghold));
    assert_eq!(
        town.buildings,
        BuildingsSetup::Custom {
            built: SlotSet::from_bits(0x58),
            forbidden: SlotSet::from_bits(1 << 40),
        }
    );
    let wolf_rider = SOD.core().creature_by_key("base:wolf_rider").unwrap();
    assert_eq!(
        town.garrison,
        Some(vec![GarrisonStack {
            slot: 0,
            creature: GarrisonCreature::Creature(wolf_rider),
            count: 30,
        }])
    );
    assert_eq!(setup.heroes[0].pos, TilePos::new(10, 9, 0));
    assert_eq!(setup.validate(&SOD), Ok(()));
}
