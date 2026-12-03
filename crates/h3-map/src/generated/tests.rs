//! The generated map's writer input: the parts that need no generation (the description's
//! `sprintf`, the templates' masks and terrains, the cells' fields, a town's entrance; the
//! objects' bodies by kind, the extra objects' default bodies, the rewards, a guard's count).
//! `to_writer` over generated maps, the corpus's against the oracle's digests among them, is
//! `h3-pack-rmg`'s.

use super::*;

// covers: RMG-WRT-010
#[test]
fn sprintf_fills_texts_and_numbers_in_order() {
    assert_eq!(
        sprintf("%s was %i, %i%% of %s%x", &["a", "b"], &[-1, 42]),
        "a was -1, 42% of bx"
    );
    // Arguments missing are empty; a lone percent sign at the end is dropped.
    assert_eq!(sprintf("%s %i %s %i%", &["a"], &[]), "a   ");
}

/// `Objects.txt`'s line for a Castle (`AVCcasx0.def`), and the rmg part's harvest of it (its
/// `.msk`'s colour mask left whole).
const CASTLE: &str = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                      001000000000000000000000000000000000000000000000 011111111 001111111 98 0 \
                      1 0";

fn castle() -> RmgTemplate {
    let marks = |text: &str| {
        text.bytes()
            .enumerate()
            .fold(0u64, |bits, (k, c)| bits | u64::from(c == b'1') << k)
    };
    RmgTemplate {
        picture: "AVCcasx0.def".into(),
        passability: marks("000001110000011110001111111111111111111111111111"),
        actions: marks("001000000000000000000000000000000000000000000000"),
        editor_terrains: marks("011111111") as u16,
        terrains: marks("001111111") as u16,
        class: 98,
        subclass: 0,
        group: 1,
        overlay: 0,
        width: 6,
        height: 6,
        colour: (1 << 48) - 1,
    }
}

/// RMG-WRT-006's masks and terrains (the table's order: `h3-pack-rmg`'s corpus and synthetic tests).
#[test]
fn a_template_is_written_as_objects_txt_gives_it() {
    let written = template(&castle());
    assert_eq!(written, ObjectTemplate::from_objects_txt(CASTLE).unwrap());
    assert_eq!(entrance(&written), Some((2, 0)));
    // A cell without body pixels is passable and no entrance (`Shape::of`); the terrain columns
    // keep their own order.
    let bare = RmgTemplate {
        colour: 0,
        editor_terrains: 1,
        terrains: 1 << 8,
        ..castle()
    };
    let written = template(&bare);
    assert_eq!(written.passable, [0xff; 6]);
    assert_eq!(written.visitable, [0; 6]);
    assert_eq!((written.terrains, written.menu), (1 << 8, 1));
    assert_eq!(entrance(&written), None);
}

/// A cell of `land` with the tile word's and data word's other fields given.
fn cell(tile: u32, tile_data: u32) -> Cell {
    Cell {
        tile,
        tile_data,
        ..Cell::RESET
    }
}

// covers: RMG-WRT-005
#[test]
fn a_cells_fields_are_its_tiles() {
    // Grass, picture 49, an icy river of picture 7, a gravel road of picture 9; the land's, the
    // river's and the road's mirror bits and the shore.
    let tile = 2 | 49 << 6 | 2 << 14 | 7 << 18 | 2 << 26 | 3 << 30;
    let data = 9 | 0b11_1111 << 15 | 1 << 21 | 1 << 28;
    assert_eq!(
        super::tile(&cell(tile, data), [3, 4, 1]),
        Some(GivenTile {
            level: 1,
            tile: (3, 4),
            terrain: Terrain::Grass,
            picture: 49,
            river: Some((RiverKind::Icy, 7)),
            road: Some((RoadKind::Gravel, 9)),
            flags: 0x7F,
        })
    );
    // Every land, river and road; none of each.
    let terrains = [
        Terrain::Dirt,
        Terrain::Sand,
        Terrain::Grass,
        Terrain::Snow,
        Terrain::Swamp,
        Terrain::Rough,
        Terrain::Subterranean,
        Terrain::Lava,
        Terrain::Water,
        Terrain::Rock,
    ];
    for (land, terrain) in (0..).zip(terrains) {
        let t = super::tile(&cell(land, 0), [0, 0, 0]).unwrap();
        assert_eq!((t.terrain, t.river, t.road), (terrain, None, None));
    }
    let rivers = [
        RiverKind::Clear,
        RiverKind::Icy,
        RiverKind::Muddy,
        RiverKind::Lava,
    ];
    for (river, kind) in (1..).zip(rivers) {
        let t = super::tile(&cell(river << 14, 0), [0, 0, 0]).unwrap();
        assert_eq!(t.river, Some((kind, 0)));
    }
    let roads = [RoadKind::Dirt, RoadKind::Gravel, RoadKind::Cobblestone];
    for (road, kind) in (1..).zip(roads) {
        let t = super::tile(&cell(road << 26, 0), [0, 0, 0]).unwrap();
        assert_eq!(t.road, Some((kind, 0)));
    }
    // A land, river or road past the file's, a river's or road's picture or mirror bits without
    // its type, a position past a byte: none.
    for (tile, data, at) in [
        (10, 0, [0, 0, 0]),
        (5 << 14, 0, [0, 0, 0]),
        (1 << 18, 0, [0, 0, 0]),
        (0, 1 << 17, [0, 0, 0]),
        (4 << 26, 0, [0, 0, 0]),
        (0, 1, [0, 0, 0]),
        (0, 1 << 19, [0, 0, 0]),
        (0, 0, [256, 0, 0]),
        (0, 0, [0, 256, 0]),
        (0, 0, [0, 0, 256]),
    ] {
        assert_eq!(
            super::tile(&cell(tile, data), at),
            None,
            "{tile:#x} {data:#x}"
        );
    }
}

// covers: RMG-WRT-005
#[test]
fn the_cells_are_written_level_by_level_row_by_row() {
    let cells = Cells::new(2, 2);
    let written = tiles(&cells).unwrap();
    let order: Vec<(u8, (u8, u8))> = written.iter().map(|t| (t.level, t.tile)).collect();
    assert_eq!(
        order,
        [
            (0, (0, 0)),
            (0, (1, 0)),
            (0, (0, 1)),
            (0, (1, 1)),
            (1, (0, 0)),
            (1, (1, 0)),
            (1, (0, 1)),
            (1, (1, 1)),
        ]
    );
    // The reset cell is water, picture 21.
    assert_eq!(
        (written[0].terrain, written[0].picture),
        (Terrain::Water, 21)
    );
}

#[test]
fn every_error_has_a_message() {
    for e in [
        GeneratedError::NoGenerator,
        GeneratedError::Cell {
            level: 0,
            x: 1,
            y: 2,
        },
        GeneratedError::Object(3),
        GeneratedError::Templates,
        GeneratedError::MainTown(4),
        GeneratedError::from(WriteError::OutOfRange {
            what: "x",
            value: 5,
        }),
    ] {
        assert!(!e.to_string().is_empty());
    }
}

// covers: RMG-WRT-008
/// Step 10's treasures by their object's kind: a plain generator's the header alone, a seer
/// hut's quest artifact an artifact; a plain kind of a reward's or a looped generator none.
#[test]
fn a_treasures_body_is_its_kinds() {
    use GeneratorKind as K;
    for (kind, body) in [
        (K::Plain, Body::Header),
        (K::RandomArtifact, Body::Artifact),
        (K::Resource, Body::Resource),
        (K::Dwelling, Body::Owned),
        (K::Scholar, Body::Scholar),
        (K::Shrine, Body::Shrine),
        (K::WitchHut, Body::WitchHut),
    ] {
        assert_eq!(treasure_body(&Content::Plain(kind)), Some(body), "{kind:?}");
    }
    for kind in [
        K::Creature,
        K::Gold,
        K::Tent,
        K::Prison,
        K::SeerGold,
        K::Scroll,
    ] {
        assert_eq!(treasure_body(&Content::Plain(kind)), None, "{kind:?}");
    }
    let gold = Reward::Gold(500);
    assert_eq!(
        treasure_body(&Content::Pandora(gold.clone())),
        Some(Body::Pandora(&gold))
    );
    assert_eq!(
        treasure_body(&Content::Tent { value: 1 }),
        Some(Body::Header)
    );
    let prison = Content::Prison {
        hero: 3,
        serial: 40,
        experience: 0,
    };
    assert_eq!(
        treasure_body(&prison),
        Some(Body::Prison {
            hero: 3,
            serial: 40,
            experience: 0
        })
    );
    assert_eq!(
        treasure_body(&Content::Scroll { spell: 12 }),
        Some(Body::Scroll(12))
    );
    let seer = Content::Seer {
        hut: 0,
        reward: gold,
    };
    assert_eq!(treasure_body(&seer), Some(Body::Artifact));
}

/// A body is recorded once per object, within the placed objects.
#[test]
fn an_object_takes_one_record() {
    let mut bodies = vec![None; 2];
    assert_eq!(record(&mut bodies, 1, Body::Owned), Ok(()));
    assert_eq!(bodies, [None, Some(Body::Owned)]);
    assert_eq!(
        record(&mut bodies, 1, Body::Header),
        Err(GeneratedError::Object(1))
    );
    assert_eq!(
        record(&mut bodies, 2, Body::Header),
        Err(GeneratedError::Object(2))
    );
}

// covers: RMG-WRT-008
/// The map editor's default bodies the writer gives an extra object are the generator's for its
/// kind's classes only: the header alone for a class without a body; owner 0xFF for the
/// dwellings, a lighthouse, a shipyard and a mine but an abandoned one; no message for an
/// artifact; amount 0 for a resource; a random bonus or spell; a seer hut's quest and reward.
/// The typed kinds never go there.
#[test]
fn an_extra_objects_default_body_is_the_generators() {
    let reward = Reward::Experience(1);
    let fits = [
        (Body::Header, &[9, 43, 103, 124, 143, 155, 211][..]),
        (Body::Owned, &[17, 20, 42, 53, 87]),
        (Body::Artifact, &[5, 65, 69]),
        (Body::Resource, &[76, 79]),
        (Body::Scholar, &[81]),
        (Body::Shrine, &[88, 90]),
        (
            Body::Seer {
                quest: 1,
                reward: &reward,
            },
            &[83],
        ),
    ];
    for (body, classes) in fits {
        for &class in classes {
            assert!(editor_body_fits(body, class, 0), "{body:?} {class}");
        }
    }
    let refused = [
        (
            Body::Header,
            &[5, 6, 26, 33, 36, 53, 54, 62, 83, 98, 113, 162, 215, 220][..],
        ),
        (Body::Owned, &[16, 33, 216]),
        (Body::Artifact, &[4, 70]),
        (Body::Resource, &[75, 77]),
        (Body::Scholar, &[82]),
        (Body::Shrine, &[91]),
        (
            Body::Seer {
                quest: 1,
                reward: &reward,
            },
            &[215],
        ),
        (Body::WitchHut, &[113]),
        (Body::Scroll(1), &[93]),
        (Body::Pandora(&reward), &[6]),
    ];
    for (body, classes) in refused {
        for &class in classes {
            assert!(!editor_body_fits(body, class, 0), "{body:?} {class}");
        }
    }
    // An abandoned mine (subclass 7) writes its resources, not an owner.
    assert!(editor_body_fits(Body::Owned, 53, 6));
    assert!(!editor_body_fits(Body::Owned, 53, 7));
    assert!(!editor_body_fits(Body::Owned, 220, 7));
}

// covers: RMG-WRT-008
/// A Pandora's Box's one reward as its rewards record; a seer hut's as its reward: experience
/// when positive, a creature, gold as the seventh resource. Values past the fields, a negative
/// experience, a seer hut's spells or experience not positive are refused.
#[test]
fn the_rewards_are_written_as_the_generators_writers_write_them() {
    let creature = Reward::Creature {
        creature: 141,
        count: 7,
    };
    let stack = Stack {
        creature: 141,
        count: 7,
    };
    assert_eq!(
        pandora(&creature).map(|r| r.creatures),
        Some(vec![stack])
    );
    assert_eq!(
        pandora(&Reward::Experience(5000)).map(|r| r.experience),
        Some(5000)
    );
    assert_eq!(
        pandora(&Reward::Gold(1500)).map(|r| r.resources),
        Some([0, 0, 0, 0, 0, 0, 1500])
    );
    assert_eq!(
        pandora(&Reward::Spells(vec![17, 4])).map(|r| r.spells),
        Some(vec![17, 4])
    );
    assert_eq!(
        pandora(&Reward::Experience(1000)),
        Some(Rewards {
            experience: 1000,
            ..Rewards::default()
        })
    );
    for refused in [
        Reward::Creature {
            creature: -1,
            count: 1,
        },
        Reward::Creature {
            creature: 1,
            count: 65_536,
        },
        Reward::Experience(-1),
        Reward::Spells(vec![1, 256]),
    ] {
        assert_eq!(pandora(&refused), None, "{refused:?}");
    }
    assert_eq!(seer_reward(&creature), Some(SeerReward::Creatures(stack)));
    assert_eq!(
        seer_reward(&Reward::Experience(3000)),
        Some(SeerReward::Experience(3000))
    );
    assert_eq!(
        seer_reward(&Reward::Gold(2000)),
        Some(SeerReward::Resource {
            resource: 6,
            amount: 2000
        })
    );
    for refused in [
        Reward::Experience(0),
        Reward::Gold(-1),
        Reward::Spells(Vec::new()),
        Reward::Creature {
            creature: 1,
            count: -1,
        },
    ] {
        assert_eq!(seer_reward(&refused), None, "{refused:?}");
    }
}

/// A guard's count is written as its low 16 bits.
#[test]
fn a_guards_count_keeps_its_low_word() {
    assert_eq!(low_word(23), 23);
    assert_eq!(low_word(0x1_0005), 5);
    assert_eq!(low_word(-1), 0xFFFF);
}
