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

/// A wire object of `object_type` at (`x`, 1) on the surface, of template `template`.
fn at(x: u16, object_type: Option<u16>, template: u32) -> ObjectPicture {
    ObjectPicture(x, 1, 0, object_type, template)
}

#[test]
fn a_reveal_s_objects_go_after_those_told_each_at_its_place() {
    let mut first = told();
    first.objects = vec![at(0, None, 0), at(1, Some(79), 1)];
    let mut told_art = ToldArt::of(&view(first)).unwrap();
    assert!(told_art.art.order.is_empty());
    // A reveal telling a template and two objects: one before both held, one between them.
    let revealed = Pictures {
        templates: vec![template("AVCgems0", 79)],
        objects: vec![at(0, Some(80), 2), at(1, None, 0)],
        places: vec![0, 2],
        ..Pictures::default()
    };
    // The tiles the view shows now: the hidden one too.
    let mut folded = view(told());
    folded.tiles = vec![0, 0, 0, 0];
    folded.pictures.tiles = vec![1, 2, 2, 1];
    let new = told_art.reveal(&revealed, &folded).unwrap();
    assert_eq!(new, 2..4);
    assert_eq!(told_art.types, [None, Some(79), Some(80), None]);
    assert_eq!(told_art.art.order, [2, 0, 3, 1]);
    assert_eq!(told_art.art.in_order().collect::<Vec<_>>(), [2, 0, 3, 1]);
    assert_eq!(told_art.art.templates[2].def, "AVCgems0");
    assert_eq!(told_art.art.objects[2].template, 2);
    assert_eq!(told_art.told, [true; 4]);
    // A place past those held, or none, goes after them.
    let revealed = Pictures {
        objects: vec![at(1, Some(81), 1), at(0, Some(82), 1)],
        places: vec![9],
        ..Pictures::default()
    };
    assert_eq!(told_art.reveal(&revealed, &folded).unwrap(), 4..6);
    assert_eq!(told_art.art.order, [2, 0, 3, 1, 4, 5]);
    // A tile the view no longer shows keeps its pictures.
    let tiles = told_art.art.tiles.clone();
    let hidden = view(Pictures::default());
    told_art.reveal(&Pictures::default(), &hidden).unwrap();
    assert_eq!(told_art.art.tiles, tiles);
    // A template past those told, or an anchor off any map, refused.
    let bad = Pictures {
        objects: vec![at(0, None, 9)],
        ..Pictures::default()
    };
    assert_eq!(told_art.reveal(&bad, &folded), Err(ArtError::Template(0)));
    let bad = Pictures {
        objects: vec![at(300, None, 0)],
        ..Pictures::default()
    };
    assert_eq!(told_art.reveal(&bad, &folded), Err(ArtError::Anchor(0)));
}

#[test]
fn a_later_view_s_new_objects_go_after_those_told() {
    let mut first = told();
    first.objects = vec![at(0, None, 0), at(1, Some(79), 1)];
    let mut told_art = ToldArt::of(&view(first)).unwrap();
    // A snapshot later: an object before both, one after; its templates past those held added.
    let mut later = told();
    later.templates.push(template("AVCgems0", 79));
    later.objects = vec![
        at(1, Some(80), 2),
        at(0, None, 0),
        at(1, Some(79), 1),
        at(0, Some(81), 0),
    ];
    assert_eq!(told_art.view(&view(later.clone())).unwrap(), 2..4);
    assert_eq!(told_art.art.order, [2, 0, 1, 3]);
    assert_eq!(told_art.art.templates.len(), 3);
    // Told again: nothing new.
    assert_eq!(told_art.view(&view(later)).unwrap(), 4..4);
    // A view told no pictures (a battle's end's projection) tells nothing.
    assert_eq!(told_art.view(&view(Pictures::default())).unwrap(), 4..4);
    // A view whose objects do not hold those told before is refused.
    let mut fewer = told();
    fewer.objects = vec![at(0, None, 0)];
    let e = told_art.view(&view(fewer)).unwrap_err();
    assert_eq!(e, ArtError::Told);
    assert_eq!(
        e.to_string(),
        "the view's objects do not hold those it was told before"
    );
    // Another map's view is refused.
    let mut other = view(told());
    other.width = 3;
    other.height = 3;
    other.tiles = vec![0; 9];
    assert_eq!(told_art.view(&other), Err(ArtError::Sides(3, 3)));
}

#[test]
fn a_view_s_object_is_the_told_one_of_its_type_on_its_anchor() {
    use h3_protocol::wire::game::Pos as WirePos;
    let mut first = told();
    first.objects = vec![
        at(0, None, 0),
        at(1, Some(79), 1),
        at(1, Some(79), 1),
        at(1, Some(80), 1),
    ];
    let told_art = ToldArt::of(&view(first)).unwrap();
    let object = |object_type: u16, x: u16| Object {
        object_type,
        anchor: WirePos { x, y: 1, level: 0 },
        blocked: WireU64(0),
        visitable: WireU64(0),
        drawn: WireU64(0),
        monster: None,
        owner: None,
        production: None,
        guards: None,
        visited: false,
        boat_tile: None,
        artifact: None,
        town: None,
    };
    let none = [false; 4];
    assert_eq!(told_art.find(&object(79, 1), &none), Some(1));
    // Of alike objects on one anchor the first not taken.
    assert_eq!(
        told_art.find(&object(79, 1), &[false, true, false, false]),
        Some(2)
    );
    assert_eq!(told_art.find(&object(80, 1), &none), Some(3));
    // Scenery is never one; another anchor or type none.
    assert_eq!(told_art.find(&object(79, 0), &none), None);
    assert_eq!(told_art.find(&object(81, 1), &none), None);
}

#[test]
fn a_reveal_of_another_map_or_a_bad_template_is_refused() {
    let mut told_art = ToldArt::of(&view(told())).unwrap();
    let mut wide = view(told());
    wide.width = 3;
    assert_eq!(
        told_art.reveal(&Pictures::default(), &wide),
        Err(ArtError::Sides(3, 2))
    );
    assert_eq!(told_art.view(&wide), Err(ArtError::Sides(3, 2)));
    let named = Pictures {
        templates: vec![template("", 79)],
        ..Pictures::default()
    };
    assert_eq!(
        told_art.reveal(&named, &view(told())),
        Err(ArtError::Name(2))
    );
}
