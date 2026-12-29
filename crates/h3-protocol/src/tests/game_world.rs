//! View Earth's and View Air's world views through the whole game's session (E12 T34b, v147;
//! ADV-INF-010, ADV-INF-011, E12 decision 76): the engine's `WorldViewed` names the view, the
//! session builds it after the command for the caster's owner alone, its ground packed over the
//! map's tiles, with the map's pictures of that ground when the host gave them (each tile's
//! record whole, the decoration standing there and the flat objects of the file) and none
//! without; every other player told nothing.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::vec::Vec;

use h3_adventure::{AdventureSpell, Holds, ObjectSetup, Pos as EnginePos, Scenery, TileMask};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{GameCommand as EngineCommand, GameSetup, HeroArtifactsSetup};
use h3_heroes::ArtifactInstance;
use h3_sim::adventure::replay::Replay;

use super::game_fold::one;
use super::game_pictures::{map_pictures, raw};
use super::game_session::{MAP, options};
use crate::codec;
use crate::map::game::{command, manifest, world_view};
use crate::session::game::{GameOutbound, GameSession, MapPictures};
use crate::wire::ServerMessage;
use crate::wire::game::{
    AdventureEvent, GameEvent, Pos, SightKind, WorldObject, WorldPictures, WorldSpell, WorldView,
};

/// The world views `out` tells `player`, with their spell and mastery.
fn views(out: &[GameOutbound], player: PlayerId) -> Vec<(WorldSpell, u8, WorldView)> {
    let mut views = Vec::new();
    for GameOutbound { frame, .. } in out.iter().filter(|o| o.to == player) {
        let Ok(ServerMessage::GameEvents { events, .. }) =
            codec::decode_server(frame.as_bytes(), usize::MAX)
        else {
            continue;
        };
        for event in events {
            if let GameEvent::Adventure {
                event:
                    AdventureEvent::WorldViewed {
                        spell,
                        mastery,
                        view,
                        ..
                    },
            } = event
            {
                views.push((spell, mastery, view));
            }
        }
    }
    views
}

/// The duel with every hero holding a spell book, View Earth and View Air at Expert (Earth and Air
/// Magic) and 200 spell points, and a Magic Plains of the file (a flat type of the base pack) on
/// the far corner, out of Red's sight; the map's pictures with the plains' template.
fn casters() -> (h3_game::GameRuleset, GameSetup, Replay, MapPictures) {
    let (rules, mut setup, replay) = one("duel-s3560-d28");
    let core = rules.core();
    let book = ArtifactInstance::from(core.artifact_by_key("base:spell_book").unwrap());
    let spells = ["base:view_earth", "base:view_air"].map(|k| core.spell_by_key(k).unwrap());
    let skills = ["base:earth_magic", "base:air_magic"].map(|k| (core.skill_by_key(k).unwrap(), 3));
    for hero in &mut setup.heroes {
        hero.details.spells = Some(spells.to_vec());
        hero.details.skills = Some(skills.to_vec());
        hero.details.primary = Some([1, 1, 1, 20]);
        hero.details.artifacts = Some(HeroArtifactsSetup {
            worn: h3_heroes::wearing(core, &[book]),
            backpack: Vec::new(),
        });
    }
    let raw = raw(&replay.map.path);
    let mut pictures = (*map_pictures(&raw)).clone();
    let plains = rules.adventure().object_type_by_key("base:magic_plains");
    assert!(plains.is_some_and(|ty| rules.adventure().is_flat(ty)));
    let anchor = EnginePos::new(34, 34, 0);
    // Two on one anchor, in two pictures (E08 T113b: the shipped maps hold nine such pairs).
    for (at, bit) in [(0, 47), (1, 46)] {
        setup.map.objects.push(ObjectSetup {
            anchor,
            blocked: TileMask::default(),
            visitable: TileMask::default(),
            object_type: plains,
            amount: None,
            drawn: TileMask::from_bits(1 << bit),
            monster: None,
            guards: None,
            scenery: Scenery::Other,
            class: 0,
            holds: Holds::Nothing,
            owner: None,
        });
        let template = u32::try_from(pictures.templates.len()).unwrap();
        pictures.templates.push(pictures.templates[at].clone());
        pictures.objects.push(Some(template));
    }
    assert_ne!(pictures.templates[0], pictures.templates[1]);
    (rules, setup, replay, pictures)
}

/// `player`'s hero 0 or 1's cast of `key` (no target).
fn cast(rules: &h3_game::GameRuleset, hero: u16, key: &str) -> crate::wire::game::GameCommand {
    command(&EngineCommand::Cast {
        hero: HeroId::new(hero),
        spell: rules.core().spell_by_key(key).unwrap(),
        target: None,
    })
}

// E24 M8 T9 (R3-4): each of the two is told with its own picture, where the view shows both.
#[test]
fn two_grounds_on_one_anchor_are_each_told_with_their_picture() {
    let (rules, mut setup, replay, pictures) = casters();
    let start = replay.new_game(&rules, &setup).unwrap();
    let hero = start.adventure().hero(HeroId::new(0)).unwrap();
    let count = setup.map.objects.len();
    // On the hero's tile, the second on the one left of it too.
    for (ground, drawn) in setup.map.objects[count - 2..].iter_mut().zip([0b1, 0b11]) {
        ground.anchor = hero.pos;
        ground.drawn = TileMask::from_bits(drawn);
    }
    let mut out = Vec::new();
    let prepared = GameSession::prepare(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options(0),
        replay.endless,
    );
    let session = prepared.unwrap().pictured(Arc::new(pictures.clone()));
    let _ = session.unwrap().launch(&mut out);
    let view =
        (out.iter().filter(|o| o.to == hero.owner)).find_map(|o| {
            match codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap() {
                ServerMessage::GameSnapshot { observation, .. } => Some(observation.adventure),
                _ => None,
            }
        });
    let view = view.unwrap();
    let here = crate::map::game::pos(hero.pos);
    let plains = rules.adventure().object_type_by_key("base:magic_plains");
    let plains = plains.map(|ty| ty.raw());
    let shown = |o: &&crate::wire::game::Object| o.anchor == here && Some(o.object_type) == plains;
    assert_eq!(view.objects.iter().filter(shown).count(), 2);
    let told: Vec<_> = (view.pictures.objects.iter())
        .filter(|o| o.anchor() == here && o.object_type() == plains)
        .map(|o| view.pictures.templates[o.template() as usize].clone())
        .collect();
    assert_eq!(told, pictures.templates[..2]);
}

// covers: ADV-INF-010, ADV-INF-011
#[test]
fn a_world_view_is_told_its_caster_s_owner_with_the_map_s_pictures_of_its_ground() {
    let (rules, setup, replay, pictures) = casters();
    let prepare = || {
        GameSession::prepare(
            &rules,
            &setup,
            replay.seed,
            manifest(&rules, MAP),
            options(0),
            replay.endless,
        )
        .unwrap()
    };
    let mut out = Vec::new();
    let pictured = prepare().pictured(Arc::new(pictures.clone())).unwrap();
    let mut session = pictured.launch(&mut out);
    let red = session.state().turn_group()[0];
    let hero = (0..2)
        .find(|&h| {
            session
                .state()
                .adventure()
                .hero(HeroId::new(h))
                .unwrap()
                .owner
                == red
        })
        .unwrap();
    let blue = PlayerId::new(1 - red.raw());
    out.clear();
    session
        .play(red, 0, cast(&rules, hero, "base:view_earth"), &mut out)
        .unwrap();
    assert!(views(&out, blue).is_empty());
    let [(spell, mastery, view)] = views(&out, red).try_into().unwrap();
    assert_eq!((spell, mastery), (WorldSpell::Earth, 3));
    // The engine's view of Red after the command, packed; the pictures apart.
    let state = session.state();
    let adventure = state.adventure();
    let map = adventure.map();
    let parts = (rules.core(), rules.adventure());
    let built = adventure.world_view(parts, red, (AdventureSpell::ViewEarth, 3));
    let packed = WorldView {
        pictures: WorldPictures::default(),
        ..view.clone()
    };
    assert_eq!(packed, world_view(&built, map));
    // Every tile Red has not explored, and only those, with its own ground.
    let explored = adventure.explored(red).unwrap();
    let (width, height) = (usize::from(map.width()), usize::from(map.height()));
    let tiles = width * height * usize::from(map.levels());
    let mut shown = BTreeSet::new();
    for i in 0..tiles {
        let (x, y) = ((i % width) as u16, ((i / width) % height) as u16);
        let p = EnginePos::new(x, y, (i / (width * height)) as u8);
        let n = view.ground.get(i).copied().unwrap_or(0);
        assert_eq!(n == 0, explored.get(p), "{p:?}");
        if n != 0 {
            let ground = view.grounds[n as usize - 1];
            assert_eq!(ground.terrain, map.tile(p).unwrap().terrain.raw());
            shown.insert(i);
        }
    }
    assert!(!shown.is_empty() && shown.len() < tiles);
    assert!(view.sights.iter().all(|s| matches!(
        s.kind,
        SightKind::Pile { .. } | SightKind::Mine { .. } | SightKind::AbandonedMine
    )));
    // The plains, two on one anchor, flat and out of sight.
    let corner = Pos {
        x: 34,
        y: 34,
        level: 0,
    };
    let flat = view.flat.iter().filter(|f| f.anchor == corner);
    assert_eq!(flat.count(), 2);
    let plains = (map.objects().iter()).position(|o| o.anchor == anchor_of(corner));
    assert_eq!(plains, Some(map.objects().len() - 2));
    // The pictures: each shown tile's record whole, nothing elsewhere.
    let told = &view.pictures;
    for i in 0..tiles {
        let n = told.tiles.get(i).copied().unwrap_or(0);
        assert_eq!(n != 0, shown.contains(&i), "tile {i}");
        if n != 0 {
            assert_eq!(told.palette[n as usize - 1], pictures.tiles[i], "tile {i}");
        }
    }
    // The decoration drawing on a tile shown, as a snapshot's scenery, and the flat objects (the plains among them), in the map's order, each with the map's
    // template; nothing else.
    let index = |p: EnginePos| {
        (usize::from(p.level) * height + usize::from(p.y)) * width + usize::from(p.x)
    };
    let expected: Vec<(Pos, u32)> = (map.objects().iter().enumerate())
        .filter(|&(i, object)| {
            let scenery = object.object_type.is_none() && pictures.objects[i].is_some();
            let on_shown = || {
                let template = pictures.objects[i].unwrap_or(u32::MAX);
                (super::game_pictures::drawn_on(&pictures, template, object, map).iter())
                    .any(|&p| shown.contains(&index(p)))
            };
            let flat = || {
                (built.flat.iter())
                    .any(|f| Some(f.object_type) == object.object_type && f.anchor == object.anchor)
            };
            (scenery && on_shown()) || flat()
        })
        .map(|(i, object)| {
            (
                crate::map::game::pos(object.anchor),
                pictures.objects[i].unwrap(),
            )
        })
        .collect();
    let objects: Vec<(Pos, u32)> = (told.objects.iter())
        .map(|o: &WorldObject| {
            let template = &told.templates[o.template() as usize];
            let at = pictures
                .templates
                .iter()
                .position(|t| t == template)
                .unwrap();
            (o.anchor(), u32::try_from(at).unwrap())
        })
        .collect();
    assert!(expected.len() > 1, "{}", expected.len());
    assert_eq!(objects.len(), expected.len());
    for ((at, template), (want_at, want)) in objects.iter().zip(&expected) {
        assert_eq!(at, want_at);
        // Two alike templates tell one picture (the plains' is a copy of the map's first).
        assert_eq!(
            pictures.templates[*template as usize],
            pictures.templates[*want as usize]
        );
    }
    let used: BTreeSet<u32> = told.objects.iter().map(WorldObject::template).collect();
    assert_eq!(used.len(), told.templates.len());
    // View Air at Expert: sights alone, no ground and no pictures; again on a second cast.
    for seq in [1, 2] {
        out.clear();
        session
            .play(red, seq, cast(&rules, hero, "base:view_air"), &mut out)
            .unwrap();
        assert!(views(&out, blue).is_empty());
        let [(spell, mastery, view)] = views(&out, red).try_into().unwrap();
        assert_eq!((spell, mastery), (WorldSpell::Air, 3));
        assert!(view.ground.is_empty() && view.flat.is_empty());
        assert_eq!(view.pictures, WorldPictures::default());
        assert!(view.sights.iter().all(|s| matches!(
            s.kind,
            SightKind::Artifact | SightKind::Hero | SightKind::Town
        )));
    }
    // A session without the map's pictures tells the view without them.
    let mut out = Vec::new();
    let mut bare = prepare().launch(&mut out);
    out.clear();
    bare.play(red, 0, cast(&rules, hero, "base:view_earth"), &mut out)
        .unwrap();
    let [(_, _, view)] = views(&out, red).try_into().unwrap();
    assert_eq!(view.pictures, WorldPictures::default());
    assert_eq!(view.ground, packed.ground);
}

/// The engine's tile of a wire one.
const fn anchor_of(p: Pos) -> EnginePos {
    EnginePos::new(p.x, p.y, p.level)
}

// covers: ADV-INF-010, ADV-INF-011
#[test]
fn every_sight_kind_and_owner_maps_to_the_wire() {
    use h3_adventure::{
        SightKind as Kind, WorldMark as Mark, WorldSight as Sight, WorldView as View,
    };
    let (rules, setup, replay) = one("duel-s3560-d28");
    let state = replay.new_game(&rules, &setup).unwrap();
    let ore = h3_kernel::handle::Handle::from_raw(2);
    let kinds = [
        Kind::Pile(ore),
        Kind::Mine(ore),
        Kind::AbandonedMine,
        Kind::Artifact,
        Kind::Hero,
        Kind::Town,
    ];
    let sights = (0u16..).zip(kinds).map(|(x, kind)| Sight {
        pos: EnginePos::new(x, 0, 0),
        kind,
        owner: (x % 2 == 0).then(|| PlayerId::new(1)),
    });
    let engine = View {
        sights: sights.collect(),
        ground: Vec::new(),
        flat: Vec::new(),
        marks: [Some(PlayerId::new(1)), None]
            .into_iter()
            .zip(7u16..)
            .map(|(owner, x)| Mark {
                pos: EnginePos::new(x, 2, 1),
                owner,
            })
            .collect(),
    };
    let view = world_view(&engine, state.adventure().map());
    let told: Vec<(u16, SightKind, Option<u8>)> = (view.sights.iter())
        .map(|s| (s.pos.x, s.kind, s.owner))
        .collect();
    let expected = [
        (0, SightKind::Pile { resource: 2 }, Some(1)),
        (1, SightKind::Mine { resource: 2 }, None),
        (2, SightKind::AbandonedMine, Some(1)),
        (3, SightKind::Artifact, None),
        (4, SightKind::Hero, Some(1)),
        (5, SightKind::Town, None),
    ];
    assert_eq!(told, expected);
    let marks: Vec<_> = (view.marks.iter())
        .map(|m| ([m.pos.x, m.pos.y], m.pos.level, m.owner))
        .collect();
    assert_eq!(marks, [([7, 2], 1, Some(1)), ([8, 2], 1, None)]);
    assert!(view.grounds.is_empty() && view.ground.is_empty() && view.flat.is_empty());
}
