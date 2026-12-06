use super::*;
use alloc::string::ToString;
use alloc::vec;

use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{ObjectPicture, TemplatePicture, Tile};

/// A told template named `def`.
fn template(def: &str, class: u32) -> TemplatePicture {
    TemplatePicture {
        def: def.to_string(),
        passable: [0xff, 0xff, 0xff, 0xff, 0xff, 0x7f],
        visitable: [0, 0, 0, 0, 0, 0x40],
        class,
        subclass: 3,
        priority: 0,
    }
}

/// A 2 × 2 view of one level whose second tile is hidden, told `pictures`.
fn view(pictures: Pictures) -> Adventure {
    let ground = Tile::Ground {
        terrain: 2,
        road: None,
        river: None,
    };
    Adventure {
        viewer: 0,
        width: 2,
        height: 2,
        levels: 1,
        stride: 1,
        explored: vec![WireU64(0b1101)],
        fringe: vec![WireU64(0)],
        palette: vec![ground, Tile::Hidden {}],
        tiles: vec![0, 1, 0, 0],
        heroes: Vec::new(),
        objects: Vec::new(),
        bought: Vec::new(),
        keys: 0,
        known: Vec::new(),
        boats: Vec::new(),
        kinds: Vec::new(),
        garrison_heroes: Vec::new(),
        pictures,
    }
}

/// Grass, picture 7, mirrored left to right, a clear river (picture 2, mirrored top to bottom)
/// and the coast bit; dirt, picture 3, a cobblestone road (picture 1).
const GRASS: TilePicture = TilePicture([2, 7, 1, 2, 0, 0, 0b0100_1001]);
const DIRT: TilePicture = TilePicture([0, 3, 0, 0, 3, 1, 0]);

fn told() -> Pictures {
    Pictures {
        palette: vec![GRASS, DIRT],
        // The three shown tiles in tile order: grass, dirt, grass.
        tiles: vec![1, 2, 1],
        templates: vec![template("AVLtree0", 155), template("AVCgold0", 79)],
        objects: vec![
            ObjectPicture(1, 1, 0, None, 0),
            ObjectPicture(1, 1, 0, Some(79), 1),
        ],
        places: vec![],
    }
}

#[test]
fn a_view_s_told_pictures_are_its_art() {
    let told = ToldArt::of(&view(told())).unwrap();
    assert_eq!(told.told, [true, false, true, true]);
    let grass = TileArt {
        terrain: Piece {
            code: 2,
            picture: 7,
            mirror_x: true,
            mirror_y: false,
        },
        river: Some(Piece {
            code: 1,
            picture: 2,
            mirror_x: false,
            mirror_y: true,
        }),
        road: None,
        flags: 0b0100_1001,
    };
    let dirt = TileArt {
        terrain: Piece {
            code: 0,
            picture: 3,
            mirror_x: false,
            mirror_y: false,
        },
        river: None,
        road: Some(Piece {
            code: 3,
            picture: 1,
            mirror_x: false,
            mirror_y: false,
        }),
        flags: 0,
    };
    let art = &told.art;
    assert_eq!((art.size, art.levels), (2, 1));
    assert_eq!(art.tiles, [grass, UNTOLD, dirt, grass]);
    assert!(grass.coast());
    assert_eq!(art.tile(1, 0, 0), Some(&UNTOLD));
    let defs: Vec<_> = art
        .templates
        .iter()
        .map(|t| (t.def.as_str(), t.class))
        .collect();
    assert_eq!(defs, [("AVLtree0", 155), ("AVCgold0", 79)]);
    assert_eq!(art.templates[1].visitable, [0, 0, 0, 0, 0, 0x40]);
    let anchor = Pos { x: 1, y: 1, z: 0 };
    assert_eq!(
        art.objects,
        [
            ObjectArt {
                anchor,
                template: 0
            },
            ObjectArt {
                anchor,
                template: 1
            }
        ]
    );
    assert_eq!(told.types, [None, Some(79)]);
    assert!(art.hero_names.is_empty() && art.town_names.is_empty());
    // A view told nothing: every tile untold, no templates, no objects.
    let none = ToldArt::of(&view(Pictures::default())).unwrap();
    assert_eq!(none.told, [false; 4]);
    assert_eq!(none.art.tiles, [UNTOLD; 4]);
    assert!(none.art.templates.is_empty() && none.types.is_empty());
}

#[test]
fn a_view_that_is_no_map_s_has_no_art() {
    let refused = |change: fn(&mut Adventure)| {
        let mut v = view(told());
        change(&mut v);
        ToldArt::of(&v).unwrap_err()
    };
    let e = refused(|v| v.height = 3);
    assert_eq!(e, ArtError::Sides(2, 3));
    assert_eq!(e.to_string(), "the map is 2 wide and 3 high");
    let e = refused(|v| v.tiles.push(0));
    assert_eq!(
        e,
        ArtError::Tiles {
            expected: 4,
            found: 5
        }
    );
    assert_eq!(
        refused(|v| v.pictures.templates[1].def.clear()),
        ArtError::Name(1)
    );
    let e = refused(|v| v.pictures.templates[0].def = "AVL tree".to_string());
    assert_eq!(e, ArtError::Name(0));
    assert_eq!(
        refused(|v| v.pictures.objects[1].4 = 2),
        ArtError::Template(1)
    );
    let e = refused(|v| v.pictures.objects[0].0 = 256);
    assert_eq!(e, ArtError::Anchor(0));
    assert_eq!(
        e.to_string(),
        "object 0: its anchor lies past any map's edge"
    );
    assert_eq!(
        refused(|v| v.pictures.objects[1].1 = 300),
        ArtError::Anchor(1)
    );
}
