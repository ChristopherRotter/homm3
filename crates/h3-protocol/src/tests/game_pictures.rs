//! The map's pictures through the whole game's session (E24 M8 T2b2; ADR-0020 point 8 and
//! ADR-0018 point 8 as amended): golden replays played through a session given their map's
//! pictures, each player's frames folded, every fresh snapshot's pictures equal to the view its
//! stream folded to, every picture told the map's own (a shown tile's record, an object's
//! template at its anchor), none of an event's or the Grail's, each template told once; and the
//! session's refusals of pictures that are not its map's. A puzzle's pictures (E09 T81b2): the
//! map's at the tiles the puzzle shows, by their place in the view.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::string::{String, ToString};
use std::sync::Arc;
use std::vec::Vec;
use std::{format, vec};

use h3_adventure::{AdventureCommand, GrailSetup, Holds, ObjectSetup, Scenery, TileMask};
use h3_contracts::{HeroId, PlayerId};
use h3_game::{Actor, GameCommand};

use super::game_fold::one;
use super::game_seats::{OPTIONS, end_turn, join, send, token};
use super::game_session::{MAP, duel, options};
use crate::codec;
use crate::map::game::{command, manifest};
use crate::session::game::{
    GameOptions, GameOutbound, GameSession, MapPictures, MapTexts, ObjectText, PicturesError,
    Spectators, TextKind,
};
use crate::session::{ConnId, Outbound};
use crate::wire::game::{
    Adventure, GameAnswer, GameObservation, GameQuery, Pictures, PuzzlePictures, PuzzleTile,
    TemplatePicture, Tile, TilePicture,
};
use crate::wire::{ClientMessage, ServerMessage};

/// A map's pictures as a host gives them (the server's `whole::map_pictures`; a refactoring
/// target, E24 M8 T2b3a: one conversion once a crate may read both), shared as a host shares them.
pub(super) fn map_pictures(raw: &h3_map::RawMap) -> Arc<MapPictures> {
    let layer = h3_map::pictures(raw).unwrap();
    Arc::new(MapPictures {
        tiles: (layer.tiles.iter())
            .map(|t| {
                TilePicture([
                    t.terrain,
                    t.view,
                    t.river,
                    t.river_dir,
                    t.road,
                    t.road_dir,
                    t.flags,
                ])
            })
            .collect(),
        objects: (layer.objects.iter())
            .map(|o| {
                layer.templates[o.template as usize]
                    .shown()
                    .then_some(o.template)
            })
            .collect(),
        cells: layer.templates.iter().map(|t| t.cells).collect(),
        templates: (layer.templates.into_iter())
            .map(|t| TemplatePicture {
                def: t.def,
                passable: t.passable,
                visitable: t.visitable,
                class: t.class,
                subclass: t.subclass,
                priority: t.priority,
            })
            .collect(),
        texts: map_texts(raw),
        summary: None,
    })
}

/// A map's texts as a host gives them (the server's `whole::map_texts`, E24 M8 T3b).
pub(super) fn map_texts(raw: &h3_map::RawMap) -> MapTexts {
    use h3_map::texts::TextKind as Kind;
    let texts = h3_map::texts(raw).unwrap();
    MapTexts {
        objects: (texts.objects.into_iter())
            .map(|o| ObjectText {
                index: o.index,
                kind: match o.kind {
                    Kind::Pandora => TextKind::Pandora,
                    Kind::Guards => TextKind::Guards,
                    Kind::Sign => TextKind::Sign,
                    Kind::Event => TextKind::Event,
                    Kind::QuestFirst => TextKind::QuestFirst,
                    Kind::QuestNext => TextKind::QuestNext,
                    Kind::QuestDone => TextKind::QuestDone,
                },
                text: o.text,
            })
            .collect(),
        timed: texts.timed,
        towns: texts.towns,
        rumours: texts.rumours,
    }
}

/// The golden replay `name`'s map file, read.
pub(super) fn raw(path: &str) -> h3_map::RawMap {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let bytes = fs::read(root.join(path)).unwrap();
    h3_map::read(&bytes, &h3_map::Limits::default()).unwrap()
}

/// What the replays met.
#[derive(Debug, Default)]
struct Met {
    fresh: usize,
    reveals: usize,
    tiles: usize,
    templates: usize,
    typed: usize,
    scenery: usize,
    snapshot_scenery: usize,
    hidden_again: usize,
    /// A reveal's objects put before one the viewer held (E24 M8 T2b3b1: not only appended).
    inserted: usize,
}

/// Checks that `pictures`, all a view `view` was told, are the map's: each shown tile's picture
/// its record, each object's template a template of the map's file at its anchor (scenery an
/// untyped one's, a typed object's a typed one's), never an event's or the Grail's, every template
/// told once and used.
fn the_map_s(view: &Adventure, m: &MapPictures, raw: &h3_map::RawMap, at: &str) {
    let pictures = &view.pictures;
    let mut told = pictures.tiles.iter();
    for i in 0..view.tiles.len() {
        if matches!(view.tile(i), Some(Tile::Hidden {})) {
            continue;
        }
        let Some(&n) = told.next() else { break };
        assert_ne!(n, 0, "{at}: a shown tile without a picture");
        let picture = pictures.palette[n as usize - 1];
        assert_eq!(picture, m.tiles[i], "{at}: tile {i}");
    }
    assert!(
        told.next().is_none(),
        "{at}: more pictures than tiles shown"
    );
    // A client's reading of them (E24 M8 T2b3a): every shown tile's own, none for a hidden one.
    for (i, picture) in view.tile_pictures().into_iter().enumerate() {
        let hidden = matches!(view.tile(i), Some(Tile::Hidden {}));
        assert_eq!(
            picture,
            (!hidden).then_some(m.tiles[i]),
            "{at}: tile {i} read"
        );
    }
    // Each of the map's templates told at most once (a map may hold two alike).
    let mut left: BTreeMap<String, usize> = BTreeMap::new();
    for t in &m.templates {
        *left.entry(format!("{t:?}")).or_default() += 1;
    }
    for t in &pictures.templates {
        let n = left.get_mut(&format!("{t:?}")).unwrap();
        assert!(*n > 0, "{at}: {t:?} told more often than the map holds it");
        *n -= 1;
    }
    let mut used = vec![false; pictures.templates.len()];
    for object in &pictures.objects {
        let (anchor, object_type, template) =
            (object.anchor(), object.object_type(), object.template());
        let told = &pictures.templates[template as usize];
        used[template as usize] = true;
        assert!(!matches!(told.class, 26 | 36), "{at}: {told:?}");
        let found = raw.objects.iter().any(|o| {
            let t = &m.templates[o.template as usize];
            (u16::from(o.pos.x), u16::from(o.pos.y), o.pos.z) == (anchor.x, anchor.y, anchor.level)
                && t == told
        });
        assert!(found, "{at}: {told:?} at {anchor:?} ({object_type:?})");
    }
    assert!(used.iter().all(|&u| u), "{at}: a template no object uses");
    // In the map's order among themselves (E24 M8 T2b3b1, MCL-Q99 (a)): each one an object of the
    // file after the one before it, at its anchor with its template (the first such: two alike
    // on one anchor either way).
    let mut next = 0;
    for object in &pictures.objects {
        let (anchor, told) = (
            object.anchor(),
            &pictures.templates[object.template() as usize],
        );
        let found = (raw.objects.iter().enumerate().skip(next)).find(|(_, o)| {
            (u16::from(o.pos.x), u16::from(o.pos.y), o.pos.z) == (anchor.x, anchor.y, anchor.level)
                && &m.templates[o.template as usize] == told
        });
        let Some((index, _)) = found else {
            panic!("{at}: {told:?} at {anchor:?} out of the map's order");
        };
        next = index + 1;
    }
    assert!(pictures.places.is_empty(), "{at}: a view's places");
}

/// Plays the golden replay `name` through a session given its map's pictures, each record cut
/// at `record_bytes`, and checks every player's frames.
fn play(name: &str, record_bytes: usize, met: &mut Met) {
    let (rules, setup, replay) = one(name);
    let raw = raw(&replay.map.path);
    let pictures = map_pictures(&raw);
    let options = GameOptions {
        record_bytes,
        ..options(replay.checkpoint_every)
    };
    let mut out = Vec::new();
    let session = GameSession::prepare(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options,
        replay.endless,
    )
    .unwrap();
    let mut session = (session.pictured(Arc::clone(&pictures)).unwrap()).launch(&mut out);
    let players = session.state().players();
    let mut views: Vec<Option<GameObservation>> = vec![None; players];
    let mut check = |out: &[GameOutbound], at: &str, met: &mut Met| {
        for GameOutbound { to, frame, .. } in out {
            let view = &mut views[to.index()];
            match codec::decode_server(frame.as_bytes(), usize::MAX).unwrap() {
                ServerMessage::GameSnapshot { observation, .. } => {
                    if let Some(folded) = view.as_ref() {
                        assert_eq!(
                            folded.adventure.pictures,
                            observation.adventure.pictures,
                            "{at}: player {}'s fresh snapshot",
                            to.index()
                        );
                        met.fresh += 1;
                    }
                    the_map_s(&observation.adventure, &pictures, &raw, at);
                    let told = &observation.adventure.pictures.objects;
                    met.snapshot_scenery = met
                        .snapshot_scenery
                        .max(told.iter().filter(|o| o.object_type().is_none()).count());
                    *view = Some(observation);
                }
                ServerMessage::GameEvents { events, .. } => {
                    let view = view.as_mut().unwrap();
                    events.iter().for_each(|event| view.fold(event));
                }
                ServerMessage::GameReveal { reveal, .. } => {
                    let view = view.as_mut().unwrap();
                    let before = view.adventure.clone();
                    view.reveal(&reveal);
                    let told = &reveal.adventure.pictures;
                    let held = before.pictures.objects.len();
                    met.inserted += (told.places.iter().enumerate())
                        .filter(|&(k, &place)| (place as usize) < held + k)
                        .count();
                    // Each object told with its place, in the map's order (E24 M8 T2b3b1).
                    assert_eq!(told.places.len(), told.objects.len(), "{at}: the places");
                    assert!(told.places.is_sorted(), "{at}: the places' order");
                    met.reveals += 1;
                    met.tiles += told.tiles.len();
                    met.templates += told.templates.len();
                    met.typed += told
                        .objects
                        .iter()
                        .filter(|o| o.object_type().is_some())
                        .count();
                    met.scenery += told
                        .objects
                        .iter()
                        .filter(|o| o.object_type().is_none())
                        .count();
                    let shown = |a: &Adventure| {
                        (0..a.tiles.len())
                            .filter(|&i| !matches!(a.tile(i), Some(Tile::Hidden {})))
                            .count()
                    };
                    if shown(&view.adventure) < shown(&before) {
                        met.hidden_again += 1;
                    }
                    the_map_s(&view.adventure, &pictures, &raw, at);
                }
                _ => {}
            }
        }
    };
    check(&out, &format!("{name} start"), met);
    for (seq, (actor, engine)) in replay.commands.iter().enumerate() {
        let seq = u32::try_from(seq).unwrap();
        out.clear();
        match *actor {
            Actor::Player(player) => session.play(player, seq, command(engine), &mut out),
            Actor::System => session.system(command(engine), &mut out),
        }
        .unwrap();
        check(&out, &format!("{name} command {seq}"), met);
    }
}

#[test]
fn the_pictures_fold_to_every_fresh_snapshot_and_are_the_maps() {
    let mut met = Met::default();
    // The duel's map (its scenery), the sea's, the towns', the Grail's (its object never told), a
    // Cover of Darkness's hide (tiles hidden again lose their pictures) and a strict game's.
    for name in [
        "duel-s3560-d28",
        "sea-s103-d28",
        "towns-s173-d21",
        "goal-grail-s1",
        "town-heroes-cover-s1",
        // Under `strict-fixed` the fringe shows no objects: a shown tile that is not `Seen`.
        "duel-s5-strict-d7",
    ] {
        play(name, 24 << 10, &mut met);
    }
    // Measured 321, 186, 4 646, 48, 101, 64, 38, 1 and 154 (2026-12-06, E24 M8 T2b3b1).
    assert!(met.fresh > 200, "{met:?}");
    assert!(met.reveals > 100 && met.tiles > 2_000, "{met:?}");
    assert!(met.templates > 20 && met.typed > 50, "{met:?}");
    assert!(met.scenery > 30 && met.snapshot_scenery > 20, "{met:?}");
    assert!(met.hidden_again > 0, "{met:?}");
    assert!(met.inserted > 0, "{met:?}");
}

#[test]
fn a_session_takes_only_its_maps_pictures_before_it_tells() {
    let (rules, setup, replay) = one("towns-s173-d21");
    let good = map_pictures(&raw(&replay.map.path));
    let prepared = || {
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
    let refused = |pictures: &MapPictures| prepared().pictured(Arc::new(pictures.clone())).err();
    let mut out = Vec::new();
    let launched = prepared().launch(&mut out);
    assert_eq!(
        launched.pictured(Arc::clone(&good)).err(),
        Some(PicturesError::Told)
    );
    let tiles = good.tiles.len();
    let mut short = (*good).clone();
    short.tiles.pop();
    assert_eq!(
        refused(&short),
        Some(PicturesError::Tiles {
            found: tiles - 1,
            expected: tiles
        })
    );
    let objects = good.objects.len();
    let mut more = (*good).clone();
    more.objects.push(None);
    assert_eq!(
        refused(&more),
        Some(PicturesError::Objects {
            found: objects + 1,
            expected: objects
        })
    );
    let mut beyond = (*good).clone();
    let at = beyond.objects.iter().position(Option::is_some).unwrap();
    beyond.objects[at] = Some(u32::try_from(good.templates.len()).unwrap());
    assert_eq!(refused(&beyond), Some(PicturesError::Template(at)));
    let texts: Vec<String> = [
        PicturesError::Told,
        PicturesError::Tiles {
            found: 1,
            expected: 2,
        },
        PicturesError::Objects {
            found: 3,
            expected: 4,
        },
        PicturesError::Template(5),
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    assert_eq!(
        texts,
        [
            "the session told its viewers already",
            "1 tiles' pictures for a map of 2 tiles",
            "3 objects' pictures for 4 static objects",
            "object 5 names a template the pictures lack",
        ]
    );
    // Without pictures a view tells none.
    let snapshot = out.iter().find_map(|o| {
        match codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap() {
            ServerMessage::GameSnapshot { observation, .. } => Some(observation),
            _ => None,
        }
    });
    assert_eq!(snapshot.unwrap().adventure.pictures, Pictures::default());
}

#[test]
fn a_late_spectator_is_shown_each_players_pictures_as_it_was_told_them() {
    let (rules, setup) = duel();
    let map = include_bytes!("../../../../fixtures/maps/e08-duel-36.h3m");
    let pictures = map_pictures(&h3_map::read(map, &h3_map::Limits::default()).unwrap());
    let watched = GameOptions {
        spectators: Spectators {
            limit: 1,
            open: true,
        },
        ..OPTIONS
    };
    let session = GameSession::new(rules, &setup, 3, manifest(rules, MAP), watched, token);
    let mut s = session.unwrap().pictured(pictures).unwrap();
    let acting = s.state().turn_group()[0];
    let waiting = PlayerId::new(u8::from(acting.raw() == 0));
    let seats = [(ConnId(100), acting), (ConnId(101), waiting)];
    let mut views: BTreeMap<u8, GameObservation> = BTreeMap::new();
    let mut fold = |out: Vec<Outbound>| {
        for o in out {
            let Some(&(_, player)) = seats.iter().find(|(conn, _)| *conn == o.to) else {
                continue;
            };
            match codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap() {
                ServerMessage::GameSnapshot { observation, .. } => {
                    views.insert(player.raw(), observation);
                }
                ServerMessage::GameEvents { events, .. } => {
                    let view = views.get_mut(&player.raw()).unwrap();
                    events.iter().for_each(|event| view.fold(event));
                }
                ServerMessage::GameReveal { reveal, .. } => {
                    views.get_mut(&player.raw()).unwrap().reveal(&reveal);
                }
                _ => {}
            }
        }
    };
    fold(send(&mut s, seats[0].0, join(acting.raw(), None)));
    fold(send(&mut s, seats[1].0, join(waiting.raw(), None)));
    fold(send(&mut s, seats[0].0, end_turn(1)));
    let spectator = ConnId(50);
    let out = send(
        &mut s,
        spectator,
        ClientMessage::GameWatch { game: OPTIONS.game },
    );
    let mut shown = 0;
    for o in out.iter().filter(|o| o.to == spectator) {
        let decoded = codec::decode_server(o.frame.as_bytes(), usize::MAX).unwrap();
        if let ServerMessage::GameWatched {
            player, message, ..
        } = decoded
            && let ServerMessage::GameSnapshot { observation, .. } = *message
        {
            let told = &views[&player].adventure.pictures;
            assert!(!told.tiles.is_empty() && !told.objects.is_empty());
            assert_eq!(observation.adventure.pictures, *told, "player {player}");
            shown += 1;
        }
    }
    assert_eq!(shown, 2);
}

/// Whether the original's puzzle map draws an object of `template` (E09 T81b2, decision 306:
/// the decoration's classes 114 to 161 but the Hole's and 139 to 146, not flat), read again.
fn decoration(template: &TemplatePicture) -> bool {
    let class = template.class;
    template.priority == 0
        && (114..=161).contains(&class)
        && class != 124
        && !(139..=146).contains(&class)
}

/// The tiles an object of the map draws on: its picture's cells where `pictures` holds them (E24
/// L8), else its masks' tiles and its anchor's.
pub(super) fn drawn_on(
    pictures: &MapPictures,
    template: u32,
    object: &h3_adventure::MapObject,
    map: &h3_adventure::StaticMap,
) -> Vec<h3_adventure::Pos> {
    let cells = pictures.cells.get(template as usize).copied().unwrap_or(0);
    if cells == 0 {
        return object.tiles(map).chain([object.anchor]).collect();
    }
    let a = object.anchor;
    (0..48)
        .filter(|k| cells >> k & 1 == 1)
        .filter_map(|k: u16| {
            let (x, y) = (a.x.checked_sub(k % 8)?, a.y.checked_sub(k / 8)?);
            Some(h3_adventure::Pos::new(x, y, a.level))
        })
        .collect()
}

#[test]
fn a_puzzle_shows_the_maps_terrain_and_decoration_where_it_is_in_sight() {
    // By the cells the pictures draw (E24 L8), and by the masks where the host knows none.
    puzzled(true);
    puzzled(false);
}

fn puzzled(known: bool) {
    // E09 T81b2 (decision 306): the duel's map with two Obelisks, one on each player's first
    // hero's tile (entered there), and the Grail on its first drawn decoration's anchor. Red's
    // hero revisits its Obelisk: 1 of 2, 18 of the 48 pieces. Red's puzzle then carries the map's
    // pictures of the tiles it shows by their place in the view: each one's terrain (no river,
    // road or coast) and the decoration with a tile there, never another object.
    let (rules, mut setup, replay) = one("duel-s3560-d28");
    let raw = raw(&replay.map.path);
    let mut pictures = (*map_pictures(&raw)).clone();
    // The map's pictures are made up, their cells here too: three columns by three rows without
    // the anchor's own.
    assert!(pictures.cells.iter().all(|&cells| cells == 0));
    let cells = |t: &TemplatePicture| if decoration(t) { 0x0007_0706 } else { 0 };
    pictures.cells = if known {
        pictures.templates.iter().map(cells).collect()
    } else {
        Vec::new()
    };
    let start = replay.new_game(&rules, &setup).unwrap();
    let hero = |id| start.adventure().hero(HeroId::new(id)).unwrap();
    let obelisk = |anchor| ObjectSetup {
        anchor,
        blocked: TileMask::default(),
        visitable: TileMask::from_bits(1),
        object_type: rules.adventure().object_type_by_key("base:obelisk"),
        amount: None,
        drawn: TileMask::default(),
        monster: None,
        guards: None,
        scenery: Scenery::Other,
        class: 0,
        holds: Holds::Nothing,
        owner: None,
    };
    assert!(
        rules
            .adventure()
            .object_type_by_key("base:obelisk")
            .is_some()
    );
    setup
        .map
        .objects
        .extend([obelisk(hero(0).pos), obelisk(hero(1).pos)]);
    // Objects of the map's file: the Obelisks are the setup's, never told.
    pictures.objects.extend([None, None]);
    let statics = start.adventure().map().objects();
    let drawn =
        |i: usize| pictures.objects[i].is_some_and(|t| decoration(&pictures.templates[t as usize]));
    let grail = (0..statics.len())
        .find(|&i| statics[i].anchor.level == 0 && drawn(i))
        .map(|i| statics[i].anchor)
        .unwrap();
    setup.map.grail = Some(GrailSetup {
        anchor: grail,
        radius: 0,
    });
    let (red, blue) = (hero(0).owner, hero(1).owner);
    let mut out = Vec::new();
    let session = GameSession::prepare(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options(0),
        replay.endless,
    )
    .unwrap();
    let mut session = (session.pictured(Arc::new(pictures.clone())).unwrap()).launch(&mut out);
    assert_eq!(session.state().turn_group()[0], red);
    let revisit = GameCommand::Adventure(AdventureCommand::Revisit {
        hero: HeroId::new(0),
    });
    session.play(red, 0, command(&revisit), &mut out).unwrap();
    let asked = |player| match session.query(player, GameQuery::Puzzle).unwrap() {
        GameAnswer::Puzzle { puzzle } => puzzle.unwrap(),
        other => panic!("{other:?}"),
    };
    let puzzle = asked(red);
    assert_eq!((puzzle.obelisks, puzzle.visited), (2, 1));
    assert_eq!(puzzle.pieces.0.count_ones(), 18);
    // The view's place on the map, the server's alone: no field of the answer holds it.
    let state = session.state();
    let origin = h3_game::puzzle_origin(state, &rules).unwrap();
    let map = state.adventure().map();
    let (width, height) = (usize::from(map.width()), usize::from(map.height()));
    let columns = usize::from(puzzle.columns);
    let told = &puzzle.pictures;
    let faction = h3_content::FactionId::from_raw(puzzle.faction);
    let opened = h3_game::puzzle_opened(&rules, faction, puzzle.pieces.0);
    assert_eq!(opened.len(), puzzle.tiles.len());
    let mut shown = BTreeSet::new();
    let (mut covered, mut parts) = (0, 0);
    for (at, &open) in opened.iter().enumerate() {
        let n = told.tiles.get(at).copied().unwrap_or(0);
        let code = puzzle.tile(at).unwrap();
        // Every tile whose centre shows lies open; more do at the openings' edges (E24 L8).
        assert!(open || code == PuzzleTile::Covered, "place {at}: {code:?}");
        let on = origin
            .tile(at, columns)
            .filter(|&(x, y)| x < map.width() && y < map.height());
        let Some((x, y)) = on.filter(|_| open) else {
            assert_eq!(n, 0, "place {at}");
            covered += usize::from(!open);
            continue;
        };
        let i = (usize::from(origin.level) * height + usize::from(y)) * width + usize::from(x);
        let TilePicture(m) = pictures.tiles[i];
        let only = TilePicture([m[0], m[1], 0, 0, 0, 0, m[6] & 0b11]);
        assert_eq!(told.palette[n as usize - 1], only, "place {at}");
        match code {
            PuzzleTile::Terrain(terrain) => assert_eq!(u16::from(m[0]), terrain, "place {at}"),
            _ => parts += 1,
        }
        shown.insert(h3_adventure::Pos::new(x, y, origin.level));
    }
    assert!(
        !shown.is_empty() && covered > 0 && parts > 0,
        "{covered} covered, {parts} in part"
    );
    // The tiles open but off the map, each with the original's edge's picture, by place.
    let off: Vec<u16> = (told.edges.iter()).map(|e| e.0).collect();
    let expected: Vec<u16> = (0..puzzle.tiles.len())
        .filter(|&at| opened[at])
        .filter(|&at| {
            let on = origin.tile(at, columns);
            on.is_none_or(|(x, y)| x >= map.width() || y >= map.height())
        })
        .map(|at| u16::try_from(at).unwrap())
        .collect();
    assert_eq!(off, expected);
    // The decoration drawing on a tile in sight, as a snapshot's scenery, in the map's order, by
    // its anchor's place in the view; nothing else.
    let place = |at: u16, from: i32| u16::try_from(i32::from(at) - from).unwrap();
    let in_sight = |i: usize, object: &h3_adventure::MapObject| {
        let template = pictures.objects[i].unwrap_or(u32::MAX);
        drawn_on(&pictures, template, object, map)
            .iter()
            .any(|pos| shown.contains(pos))
    };
    let mut skipped = 0;
    let expected: Vec<(u16, u16, &TemplatePicture)> = (map.objects().iter().enumerate())
        .filter(|&(i, object)| in_sight(i, object))
        .filter_map(|(i, object)| {
            let template = &pictures.templates[pictures.objects[i]? as usize];
            let told = object.object_type.is_none() && decoration(template);
            skipped += usize::from(!told);
            told.then(|| {
                let (x, y) = (object.anchor.x, object.anchor.y);
                (place(x, origin.column), place(y, origin.row), template)
            })
        })
        .collect();
    let objects: Vec<(u16, u16, &TemplatePicture)> = (told.objects.iter())
        .map(|o| {
            let (column, row) = o.place();
            (column, row, &told.templates[o.template() as usize])
        })
        .collect();
    assert_eq!(objects, expected);
    assert!(objects.len() > 2, "{objects:?}");
    // Each template told once, numbered by its first use.
    let mut first = Vec::new();
    for o in &told.objects {
        if !first.contains(&o.template()) {
            first.push(o.template());
        }
    }
    assert_eq!(first, (0..told.templates.len() as u32).collect::<Vec<_>>());
    // Measured 51 tiles shown and 272 covered, 3 objects told of 2 templates and 2 objects in
    // sight not drawn (2026-12-08).
    assert!(skipped > 0 && told.templates.len() > 1, "{skipped}");
    // Blue holds no mark: every tile covered, no picture.
    let blues = asked(blue);
    assert_eq!((blues.visited, blues.pieces.0), (0, 0));
    assert_eq!(blues.pictures, PuzzlePictures::default());
    // A session without the map's pictures answers the engine's projection alone.
    let bare = GameSession::prepare(
        &rules,
        &setup,
        replay.seed,
        manifest(&rules, MAP),
        options(0),
        replay.endless,
    )
    .unwrap()
    .launch(&mut out);
    let GameAnswer::Puzzle { puzzle: Some(bare) } = bare.query(blue, GameQuery::Puzzle).unwrap()
    else {
        panic!("no puzzle");
    };
    assert_eq!(bare.pictures, PuzzlePictures::default());
    // Without Obelisks (the replay's own map) the puzzle has no map and no pictures.
    let (_, plain, _) = one("duel-s3560-d28");
    let session = GameSession::prepare(
        &rules,
        &plain,
        replay.seed,
        manifest(&rules, MAP),
        options(0),
        replay.endless,
    )
    .unwrap();
    let session = (session.pictured(map_pictures(&raw)).unwrap()).launch(&mut out);
    let GameAnswer::Puzzle { puzzle: Some(none) } = session.query(red, GameQuery::Puzzle).unwrap()
    else {
        panic!("no puzzle");
    };
    assert!(none.tiles.is_empty());
    assert_eq!(none.pictures, PuzzlePictures::default());
}
