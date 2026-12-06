//! Tests of the picture layer (E24 M8 T2b1, [`crate::pictures`]): what it holds of a map, the
//! objects it leaves out, the hero types' names, each refusal, and its objects paired with the
//! import's static layer on every committed fixture map and on the play tests' laid-out maps.

use std::path::PathBuf;

use proptest::prelude::*;

use super::import::SOD;
use super::play::{lay_out, plan};
use super::sample;
use super::strategy::raw_map;
use crate::model::{
    Body, DisposedHero, HeroBody, Object, Pos, RawMap, Template, Text, Tile, Version,
};
use crate::pictures::{ObjectPicture, PicturesError, TemplatePicture};
use crate::{Limits, Pictures, import_map, pictures, read};

fn template(def: &[u8], class: u32) -> Template {
    Template {
        def: Text(def.to_vec()),
        class,
        ..Template::default()
    }
}

fn object(x: u8, template: u32, body: Body) -> Object {
    Object {
        pos: Pos { x, y: 1, z: 0 },
        template,
        body,
    }
}

fn hero(hero_type: u8, name: Option<&[u8]>) -> Body {
    Body::Hero(Box::new(HeroBody {
        hero_type,
        name: name.map(|n| Text(n.to_vec())),
        ..HeroBody::default()
    }))
}

fn names(p: &Pictures) -> Vec<(u8, &[u8])> {
    p.hero_names
        .iter()
        .map(|(&t, n)| (t, n.as_bytes()))
        .collect()
}

#[test]
fn the_layer_holds_the_tiles_the_templates_and_the_static_objects() {
    let mut m = sample(Version::Sod);
    m.terrain.tiles[1] = Tile {
        terrain: 2,
        view: 7,
        river: 1,
        river_dir: 3,
        road: 2,
        road_dir: 4,
        flags: 0x41,
    };
    m.templates = vec![
        Template {
            def: Text(b"AVLtree0.def".to_vec()),
            passable: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F],
            visitable: [0, 0, 0, 0, 0, 1],
            class: 155,
            subclass: 2,
            priority: 1,
            ..Template::default()
        },
        template(b"AH00_.def", 34),
        template(b"AVXboat0.def", 8),
        template(b"AVXprsn0.def", 62),
        template(b"AVXamhp0.def", 214),
        template(b"AVHrandm.def", 70),
    ];
    m.objects = vec![
        object(0, 0, Body::None),
        object(1, 1, hero(1, None)),
        object(2, 2, Body::None),
        object(3, 3, hero(2, None)),
        object(4, 4, Body::None),
        object(5, 5, hero(3, None)),
        object(6, 0, Body::None),
    ];
    let p = pictures(&m).unwrap();
    assert_eq!((p.size, p.levels), (m.terrain.size, m.terrain.levels));
    assert_eq!(p.tiles, m.terrain.tiles);
    assert_eq!(
        p.templates[0],
        TemplatePicture {
            def: "AVLtree0.def".into(),
            passable: [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F],
            visitable: [0, 0, 0, 0, 0, 1],
            class: 155,
            subclass: 2,
            priority: 1,
        }
    );
    let defs: Vec<&str> = p.templates.iter().map(|t| t.def.as_str()).collect();
    assert_eq!(
        defs,
        [
            "AVLtree0.def",
            "AH00_.def",
            "AVXboat0.def",
            "AVXprsn0.def",
            "AVXamhp0.def",
            "AVHrandm.def"
        ]
    );
    // The heroes, the random hero, the placeholder and the boat are not the static layer's: the
    // tree, the prison and the second tree are, in the file's order.
    let at = |x, template| ObjectPicture {
        anchor: Pos { x, y: 1, z: 0 },
        template,
    };
    assert_eq!(p.objects, [at(0, 0), at(3, 3), at(6, 0)]);
    assert!(p.hero_names.is_empty());
    assert!(p.templates.iter().all(TemplatePicture::shown));
    for (class, shown) in [(26, false), (36, false), (25, true), (155, true)] {
        let t = TemplatePicture {
            class,
            ..p.templates[0].clone()
        };
        assert_eq!(t.shown(), shown, "class {class}");
    }
}

#[test]
fn a_hero_type_takes_the_first_object_s_name_else_a_disposed_hero_s() {
    let mut m = sample(Version::Sod);
    m.templates = vec![template(b"AH00_.def", 34), template(b"AVXprsn0.def", 62)];
    m.objects = vec![
        object(0, 1, hero(5, Some(b"Ana"))),
        object(1, 0, hero(5, Some(b"Bob"))),
        object(2, 0, hero(6, Some(b""))),
        object(3, 0, hero(7, None)),
        object(4, 0, hero(9, Some(b"Eve"))),
    ];
    let disposed = |hero_type, name: &[u8]| DisposedHero {
        hero_type,
        name: Text(name.to_vec()),
        ..DisposedHero::default()
    };
    m.disposed_heroes = vec![
        disposed(6, b"Cid"),
        disposed(7, b""),
        disposed(8, b"Dee"),
        disposed(9, b"Fay"),
    ];
    let p = pictures(&m).unwrap();
    assert_eq!(
        names(&p),
        [
            (5, &b"Ana"[..]),
            (6, &b"Cid"[..]),
            (8, &b"Dee"[..]),
            (9, &b"Eve"[..])
        ]
    );
    // A prisoner's object is the static layer's; the heroes' are not.
    assert_eq!(p.objects.len(), 1);
}

#[test]
fn a_map_whose_tiles_templates_or_objects_do_not_hold_has_no_layer() {
    let mut short = sample(Version::Sod);
    let expected = short.terrain.tiles.len();
    short.terrain.tiles.pop();
    let e = pictures(&short).unwrap_err();
    assert_eq!(
        e,
        PicturesError::Tiles {
            expected,
            found: expected - 1
        }
    );
    assert_eq!(
        e.to_string(),
        format!("the terrain has {} tiles, not {expected}", expected - 1)
    );

    for def in [&b""[..], b"a b.def", b"\x80.def", b"tab\t"] {
        let mut m = sample(Version::Sod);
        m.templates = vec![template(b"ok.def", 155), template(def, 155)];
        let e = pictures(&m).unwrap_err();
        assert_eq!(e, PicturesError::Name(1), "{def:?}");
        assert_eq!(
            e.to_string(),
            "template 1: its DEF's name is not printable ASCII"
        );
    }

    let mut m = sample(Version::Sod);
    m.templates = vec![template(b"ok.def", 155)];
    m.objects = vec![object(0, 0, Body::None), object(1, 1, Body::None)];
    let e: Box<dyn std::error::Error> = Box::new(pictures(&m).unwrap_err());
    assert_eq!(
        e.to_string(),
        "object 1 names a template the map does not have"
    );
    m.objects[1].template = u32::MAX;
    assert_eq!(pictures(&m), Err(PicturesError::Template(1)));
}

/// The layer's objects are the import's static objects, one for one in order, at the same
/// anchors.
fn assert_pairs(name: &str, m: &RawMap, p: &Pictures) {
    let setup = import_map(m, &SOD).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(p.objects.len(), setup.objects.len(), "{name}");
    for (i, (picture, object)) in p.objects.iter().zip(&setup.objects).enumerate() {
        let a = picture.anchor;
        assert_eq!(
            (u16::from(a.x), u16::from(a.y), a.z),
            (object.anchor.x, object.anchor.y, object.anchor.level),
            "{name}: object {i}"
        );
    }
}

#[test]
fn every_fixture_map_s_layer_pairs_with_its_static_layer() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/maps");
    let mut maps: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "h3m"))
        .collect();
    maps.sort();
    assert!(maps.len() >= 40, "{} maps", maps.len());
    for path in maps {
        let name = path.display().to_string();
        let m = read(&std::fs::read(&path).unwrap(), &Limits::default()).unwrap();
        let p = pictures(&m).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(p.tiles.len(), p.size * p.size * p.levels, "{name}");
        assert_eq!(p.templates.len(), m.templates.len(), "{name}");
        assert_pairs(&name, &m, &p);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// On the play tests' laid-out maps (every kind of object, heroes and boats among them), the
    /// layer pairs with the static layer.
    #[test]
    fn a_laid_out_map_s_layer_pairs_with_its_static_layer(plan in plan()) {
        let m = lay_out(&plan);
        let p = pictures(&m).unwrap();
        assert_pairs("laid out", &m, &p);
    }

    /// On arbitrary maps the layer refuses or holds, and never panics.
    #[test]
    fn an_arbitrary_map_s_layer_never_panics(m in raw_map()) {
        if let Ok(p) = pictures(&m) {
            prop_assert_eq!(p.templates.len(), m.templates.len());
            prop_assert!(p.objects.len() <= m.objects.len());
        }
    }
}
