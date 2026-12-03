//! The generated map's writer input: the parts that need no generation (the description's
//! `sprintf`, the templates' masks and terrains, the cells' fields, a town's entrance).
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

/// RMG-WRT-006's masks and terrains (the template table comes with E14 T7c2).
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
        GeneratedError::MainTown(4),
        GeneratedError::from(WriteError::OutOfRange {
            what: "x",
            value: 5,
        }),
    ] {
        assert!(!e.to_string().is_empty());
    }
}
