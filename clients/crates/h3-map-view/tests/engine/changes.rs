//! What a record's frames tell of the map besides walks and visits (E24 M8 T9, the review's R3-1
//! to R3-8; design-m8 §8.51): each told fact where the turn has it, on play's told objects.

use h3_adventure::{ObjectKind, ObjectTypeId};
use h3_map::model::Pos;
use h3_map::writer::ObjectTemplate;
use h3_map_view::art::told::ToldArt;
use h3_map_view::engine::{self, Art, OtherEnd, Played};
use h3_map_view::live::{Boat, Facing, LiveBoat};
use h3_map_view::timeline::{Sea, Sighted};
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::WireU64;
use h3_protocol::wire::game::{
    AdventureCommand, AdventureEvent, AdventureReveal, Answer, Boat as WireBoat, Consent, Decision,
    DetailsTold, GameCommand, GameEvent, GameObservation, GameReveal, HeroInfo, LevelUp, LostView,
    MapHero, Object, Offer, OfferKind, Pos as WirePos, PrimarySkill, RevealedArea, RevealedView,
    SkillOffer, StepEnd, Tile,
};

use super::{
    Game, accepted, events, game_on, half_seen, handle, hosted_records, map_file, records, rules,
    snapshot, templates, text, town_art,
};

/// Red's hero beside its sawmill and a guarded pile's monster, Blue's town in its sight, Blue's and
/// Purple's heroes far off, an empty boat.
pub(super) const MAP: &str = r#"
size = 36
terrain = "grass"
heroes = [
    { at = [10, 10], class = 2 },
    { at = [30, 10], owner = 1, class = 9 },
    { at = [34, 34], owner = 2 },
]
towns = [{ at = [16, 9], faction = 0, owner = 1, buildings = "village" }]
tiles = [{ at = [8, 12], terrain = "water", picture = 21 }]
boats = [{ at = [8, 12], kind = 1 }]
view = [0, 0, 0]

[[objects]]
def = "AVMsawg0.def"
at = [6, 10]
owner = 0

[[objects]]
def = "AVWmrnd0.def"
at = [10, 13]
"#;

/// The game's templates: the tests' and a Hole's of each of two terrains.
fn holed() -> Vec<ObjectTemplate> {
    let hole = |def: &str, terrain: usize| {
        let mut on = String::from("000000000");
        on.replace_range(8 - terrain..=8 - terrain, "1");
        let line = format!(
            "{def} {} {} 111111111 {on} 124 0 0 1",
            "1".repeat(48),
            "0".repeat(48)
        );
        ObjectTemplate::from_objects_txt(&line).unwrap()
    };
    let mut all = templates();
    all.extend([hole("Hdirt.def", 0), hole("Hgrass.def", 2)]);
    all
}

/// The game's first view as its session told it, pictured.
pub(super) fn first(g: &Game) -> GameObservation {
    let record = engine::parse(&hosted_records(g, 0, true)[0]).unwrap();
    let live = engine::live(record, rules(), engine::Live::default()).unwrap();
    live.first().unwrap().clone()
}

/// `messages` after `view` read as play reads its record, on what `view` was told: the record's
/// walks and turns, and the art told at its start.
pub(super) fn read(
    g: &Game,
    view: &GameObservation,
    messages: Vec<ServerMessage>,
) -> (Played, ToldArt) {
    let mut all = vec![snapshot(view)];
    all.extend(messages);
    let record = engine::parse(&text(&g.header, &all)).unwrap();
    let live = engine::live(record, rules(), engine::Live::default()).unwrap();
    let holes = holed();
    let numbered = (rules(), &live.creatures, &holes[..]);
    let told = engine::told(view, numbered).unwrap();
    let art = town_art();
    let drawn = (&holes[..], Some(&art));
    let played = engine::played_drawn(&live, Art::Told(&told), rules(), drawn).unwrap();
    (played, told)
}

fn pos(x: u16, y: u16) -> WirePos {
    WirePos { x, y, level: 0 }
}

fn tile(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

fn event(event: AdventureEvent) -> GameEvent {
    GameEvent::Adventure { event }
}

/// Red's End Turn, Blue's turn begun.
fn blue_s_turn() -> Vec<ServerMessage> {
    vec![
        accepted(GameCommand::EndTurn {}),
        events(vec![
            GameEvent::TurnEnded { player: 0 },
            GameEvent::TurnStarted { player: 1 },
        ]),
    ]
}

#[test]
fn a_new_day_s_spell_points_are_told_after_its_turn_s_start() {
    // The soak's find (E24, 2026-12-30): the hero list's mana bars stood a day behind for a hero
    // that had cast.
    let g = game_on(map_file(MAP));
    let view = &g.observation;
    let hero = view.heroes.iter().find(|h| h.details.is_some()).unwrap();
    let mut rested = hero.details.clone().unwrap();
    rested.mana += 3;
    let details = |mana: u16| {
        let mut details = rested.clone();
        details.mana = mana;
        ServerMessage::GameDetails {
            n: 60,
            details: vec![DetailsTold {
                hero: hero.id,
                details,
            }],
        }
    };
    let day = |day: u32| {
        events(vec![
            GameEvent::TurnEnded { player: 1 },
            GameEvent::DayStarted { day },
            GameEvent::TurnStarted { player: 0 },
        ])
    };
    let mut messages = blue_s_turn();
    messages.extend([day(2), details(rested.mana)]);
    // One told in the turn is not its start's.
    messages.push(accepted(GameCommand::EndTurn {}));
    messages.push(details(1));
    messages.extend(blue_s_turn().split_off(1));
    messages.push(day(3));
    let (played, _) = read(&g, view, messages);
    let mana = |turn: usize| {
        let rows = played.turns[turn]["kingdom"]["heroes"].as_array();
        rows.unwrap()[0].as_array().unwrap()[4].as_integer()
    };
    assert_eq!(played.turns.len(), 2);
    assert_eq!((mana(0), mana(1)), (Some(i64::from(rested.mana)), Some(1)));
}

/// A reveal of the rectangle of `width` by `height` at (`x`, `y`), explored or hidden again.
pub(super) fn reveal(
    (x, y): (u16, u16),
    (width, height): (u16, usize),
    explored: bool,
) -> GameReveal {
    let view = if explored {
        Tile::Seen {
            terrain: 2,
            road: None,
            river: None,
            blocked: false,
            visitable: false,
            no_native: false,
            winds: false,
            hole: false,
        }
    } else {
        Tile::Hidden {}
    };
    GameReveal {
        adventure: AdventureReveal {
            pictures: Default::default(),
            viewer: 0,
            palette: vec![RevealedView { explored, view }],
            areas: vec![RevealedArea {
                corner: pos(x, y),
                width,
                tiles: vec![1; usize::from(width) * height],
            }],
            heroes: Vec::new(),
            objects: Vec::new(),
            boats: Vec::new(),
            towns: Vec::new(),
        },
        heroes: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        lost: LostView::default(),
    }
}

pub(super) fn revealed(reveal: GameReveal) -> ServerMessage {
    ServerMessage::GameReveal { n: 52, reveal }
}

/// The view's object with a word `word`: the sawmill (an owned one), the monster or the town.
fn object(view: &GameObservation, of: fn(&Object) -> bool) -> Object {
    let mut objects = view.adventure.objects.iter();
    objects.find(|o| of(o)).unwrap().clone()
}

fn sawmill(view: &GameObservation) -> Object {
    object(view, |o| o.owner.is_some() && o.town.is_none())
}

fn monster(view: &GameObservation) -> Object {
    object(view, |o| o.monster.is_some())
}

fn town(view: &GameObservation) -> Object {
    object(view, |o| o.town.is_some())
}

#[test]
fn another_s_turn_tells_its_captures_hires_and_reveals_at_their_place() {
    // R3-1 to R3-3, R3-6: Blue's turn frees Red's sawmill and hires a hero before any step in
    // sight (a walk of no hero, each command's an end); the hired hero's step, then a town taken
    // with it at its move's end; a reveal (an ally's walk's) an end of its own after it; the hero
    // jumps, goes into a garrison and a boat is summoned, made and sunk aside.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let (mill, castle) = (sawmill(&view), town(&view));
    let hero_type = view.heroes[0].hero_type + 1;
    let id = u8::try_from(hero_type).unwrap();
    let step = |from: Option<WirePos>, to: WirePos| {
        event(AdventureEvent::HeroStepped {
            hero: 90,
            from,
            to: Some(to),
            points: None,
            unseen: None,
        })
    };
    let mut messages = blue_s_turn();
    messages.extend([
        events(vec![event(AdventureEvent::ObjectFreed {
            object_type: mill.object_type,
            anchor: mill.anchor,
        })]),
        events(vec![GameEvent::HeroHired {
            player: 1,
            hero: 90,
            hero_type,
            slot: None,
            pos: pos(14, 9),
        }]),
        events(vec![
            step(Some(pos(14, 9)), pos(13, 9)),
            event(AdventureEvent::TownCaptured {
                town: castle.town.unwrap(),
                anchor: castle.anchor,
                owner: 2,
            }),
        ]),
        revealed(reveal((20, 20), (2, 2), true)),
        events(vec![event(AdventureEvent::HeroTeleported {
            hero: 90,
            from: Some(pos(13, 9)),
            to: Some(pos(12, 11)),
        })]),
        events(vec![
            event(AdventureEvent::BoatSummoned {
                boat: 1,
                from: Some(pos(8, 12)),
                to: Some(pos(9, 12)),
                facing: 2,
            }),
            event(AdventureEvent::BoatCreated {
                tile: pos(7, 12),
                boat_type: 0,
            }),
            event(AdventureEvent::BoatScuttled {
                tile: pos(9, 12),
                boat: 1,
            }),
        ]),
        events(vec![event(AdventureEvent::GarrisonEntered {
            hero: 90,
            town: castle.town.unwrap(),
            pos: pos(12, 11),
        })]),
        // A prisoner of its freed, then told out of a garrison by name: where the view holds it.
        events(vec![GameEvent::PrisonerFreed {
            player: 1,
            hero: 91,
            hero_type: hero_type + 1,
            pos: pos(13, 11),
            view: None,
        }]),
        events(vec![event(AdventureEvent::GarrisonLeft {
            hero: 91,
            town: castle.town.unwrap(),
            pos: pos(13, 11),
        })]),
        events(vec![
            GameEvent::TurnEnded { player: 1 },
            GameEvent::TurnStarted { player: 0 },
        ]),
    ]);
    let (played, told) = read(&g, &view, messages);
    let of = |o: &Object| told.find(o, &[]).unwrap();
    let [turn] = &played.others[..] else {
        panic!("one other turn: {:?}", played.others);
    };
    let [bare, walk] = &turn.walks[..] else {
        panic!("a walk of none and one: {:?}", turn.walks);
    };
    assert!(bare.bare() && !walk.bare());
    let [freed, hired] = &bare.ends[..] else {
        panic!("two commands' ends: {:?}", bare.ends);
    };
    assert_eq!(freed.told.owners, [(of(&mill), None)]);
    let [look] = hired.told.heroes[..] else {
        panic!("one hero hired: {:?}", hired.told);
    };
    assert_eq!((look.id, look.hero.at), (id, tile(14, 9)));
    assert_eq!((walk.hero, walk.came), (90, Some(look)));
    let ends: Vec<&OtherEnd> = walk.ends.iter().collect();
    let [taken, opened, jumped, boats, entered, freed, left] = ends[..] else {
        panic!("its move's end and six aside: {ends:?}");
    };
    let purple = view.players[2].colour;
    assert_eq!(taken.told.owners, [(of(&castle), Some(purple))]);
    assert!(ends.iter().all(|e| e.after == 1));
    assert_eq!(opened.told.explored.len(), 4);
    assert_eq!(jumped.told.heroes[0].hero.at, tile(12, 11));
    // Of a boat told twice the later: the summoned one sunk again.
    assert_eq!(boats.told.sunk, [tile(8, 12), tile(9, 12)]);
    assert_eq!(boats.told.boats.len(), 1);
    assert_eq!(boats.told.boats[0].at, tile(7, 12));
    assert_eq!(entered.told.lost, [id]);
    assert_eq!(freed.told.heroes[0].hero.at, tile(13, 11));
    assert_eq!(left.told, freed.told);
    assert!(played.between.is_empty() && played.loose.is_empty());
}

#[test]
fn a_new_day_and_the_viewer_s_own_turn_tell_what_no_walk_shows() {
    // R3-1, R3-7, R3-8: the day's growth, a creature month's monster and a Hole at the turn's
    // start, with what the reveal after it hides (a Cover of Darkness); in the viewer's own turn
    // what its commands tell apart, given to a live view and carried by the next table.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let (mill, group, castle) = (sawmill(&view), monster(&view), town(&view));
    let holes = rules().adventure().object_types();
    let hole = holes
        .iter()
        .position(|t| matches!(t.kind, ObjectKind::Hole))
        .unwrap();
    let hole = ObjectTypeId::from_raw(u16::try_from(hole).unwrap()).raw();
    let changed = |count_word| {
        event(AdventureEvent::MonsterChanged {
            object_type: group.object_type,
            anchor: group.anchor,
            count_word,
        })
    };
    let mut hidden = reveal((9, 9), (1, 1), false);
    hidden.lost.boats = vec![pos(8, 12)];
    hidden.lost.heroes = vec![view.heroes[0].id];
    let built = |fort| GameEvent::TownChanged {
        player: 0,
        town: castle.town.unwrap(),
        owner: Some(1),
        fort,
        capitol: false,
        built_today: false,
        level: 0,
        slots: false,
        hall: None,
        garrison_hero: false,
        buildings: Default::default(),
    };
    let mut messages = blue_s_turn();
    messages.extend([
        events(vec![
            GameEvent::TurnEnded { player: 1 },
            GameEvent::DayStarted { day: 2 },
            changed(3),
            event(AdventureEvent::MonsterAdded {
                object_type: group.object_type,
                anchor: pos(12, 12),
                creature: handle("ab:peasant"),
                count_word: 4,
            }),
            GameEvent::TurnStarted { player: 0 },
            event(AdventureEvent::Dug {
                hero: view.heroes[0].id,
                hole: Some(hole),
                at: pos(11, 11),
                found: Some(false),
            }),
        ]),
        revealed(hidden),
        accepted(GameCommand::Adventure {
            command: AdventureCommand::Dig {
                hero: view.heroes[0].id,
            },
        }),
        events(vec![
            event(AdventureEvent::ObjectFreed {
                object_type: mill.object_type,
                anchor: mill.anchor,
            }),
            built(0),
            built(1),
        ]),
        revealed(reveal((20, 20), (3, 1), true)),
        accepted(GameCommand::EndTurn {}),
        events(vec![
            GameEvent::TurnEnded { player: 0 },
            GameEvent::TurnStarted { player: 1 },
        ]),
    ]);
    let (played, told) = read(&g, &view, messages);
    let of = |o: &Object| told.find(o, &[]).unwrap();
    let [(0, start), (1, next)] = &played.between[..] else {
        panic!("two tables' changes: {:?}", played.between);
    };
    let grown = played.told.as_ref().unwrap();
    let held = told.art.objects.len();
    assert_eq!(start.told.added, grown.added);
    let [beast, pit] = grown.added[..] else {
        panic!("two added: {:?}", start.told.added);
    };
    assert_eq!((beast.object, beast.at), (held, tile(12, 12)));
    assert_eq!((beast.class, beast.subclass), (54, 139));
    assert_eq!(
        (pit.object, pit.at, pit.class),
        (held + 1, tile(11, 11), 124)
    );
    let template = &grown.art.templates[grown.art.objects[held + 1].template];
    assert_eq!(template.def, "Hgrass.def");
    assert_eq!(start.told.words, [(of(&group), 20), (held, 50)]);
    assert_eq!(start.told.hidden, [tile(9, 9)]);
    assert_eq!(start.told.sunk, [tile(8, 12)]);
    // Every told object's place in the map's order, those added after them.
    assert_eq!(
        grown.art.in_order().skip(held).collect::<Vec<_>>(),
        [held, held + 1]
    );
    // The viewer's own turn's, apart, then all with the next table.
    let [own, tower] = &played.loose[..] else {
        panic!("two messages apart: {:?}", played.loose);
    };
    assert_eq!(own.owners, [(of(&mill), None)]);
    let [(object, drawn)] = &own.pictures[..] else {
        panic!("one town pictured: {:?}", own.pictures);
    };
    assert_eq!((*object, drawn.def.as_str()), (of(&castle), "fort0.def"));
    assert_eq!(tower.explored.len(), 3);
    let mut both = own.clone();
    both.add(tower.clone());
    assert_eq!(next.told, both);
}

#[test]
fn a_view_that_starts_with_an_object_added_in_play_shows_it() {
    // R3-7: a creature month's monster in a view's first snapshot (a hot seat's next turn, a seat
    // taken again), of which no picture was told: drawn from the game's templates, a monster of
    // its type beaten there before gone; one the templates lack is left out, not refused.
    let g = game_on(map_file(MAP));
    let mut view = first(&g);
    let group = monster(&view);
    let mut beast = group.clone();
    beast.anchor = pos(12, 12);
    beast.monster.as_mut().unwrap().creature = handle("ab:peasant");
    view.adventure.objects.push(beast.clone());
    let mut unknown = sawmill(&view);
    unknown.anchor = pos(13, 13);
    view.adventure.objects.push(unknown);
    let (played, told) = read(&g, &view, Vec::new());
    let index = told.find(&beast, &[]).unwrap();
    assert!(told.added.len() == 1 && told.added[0].object == index);
    assert!(played.told.unwrap() == told);
    let record = engine::parse(&text(&g.header, &[snapshot(&view)])).unwrap();
    let live = engine::live(record, rules(), engine::Live::default()).unwrap();
    let start = engine::start(
        &live,
        Art::Told(&told),
        &holed(),
        &town_art(),
        records(),
        rules(),
    )
    .unwrap();
    assert!(start.seen[index]);
    assert_eq!(start.table["defs"][index].as_str(), Some("M139.def"));
    // One of its type added where the first stood: the later found.
    let mut twice = told.clone();
    let template = told.art.templates[told.art.objects[index].template].clone();
    let again = twice.add(beast.object_type, tile(12, 12), &template);
    assert_eq!(twice.find(&beast, &[]), Some(again.object));
    // Off the map's bytes: none; pictures that do not read: refused.
    beast.anchor.x = 300;
    view.adventure.objects.push(beast);
    let holes = holed();
    let numbered = (rules(), &live.creatures, &holes[..]);
    assert_eq!(engine::told(&view, numbered).unwrap(), told);
    view.adventure.pictures.templates.clear();
    assert!(engine::told(&view, numbered).is_err());
}

#[test]
fn a_told_random_dwelling_takes_the_game_s_template_of_what_it_became() {
    // E24 M6 T9 (design-m6 §6.59): `random_dwellings_resolve` 0x502B60 gives a random dwelling the
    // game's last template of the dwelling it became before the map's objects are placed, so its one
    // entrance is that template's: at a view's start and where a later snapshot tells it first.
    let random = "\n[[objects]]\ndef = \"avrcgen0.def\"\nat = [8, 15]\n";
    let g = game_on(map_file(&format!("{MAP}{random}")));
    let view = first(&g);
    let dwelling = (view.adventure.objects.iter())
        .find(|o| o.anchor == pos(8, 15))
        .unwrap();
    let id = ObjectTypeId::from_raw(dwelling.object_type);
    let key = &rules().adventure().object_type(id).unwrap().key;
    let (class, subclass) = engine::dwelling_class(key.as_str()).unwrap();
    let record = engine::parse(&text(&g.header, &[snapshot(&view)])).unwrap();
    let live = engine::live(record, rules(), engine::Live::default()).unwrap();
    // The game's two templates of it, the last with its entrance a column left of its corner.
    let mut game = holed();
    for (def, entrance) in [("DWold.def", 0), ("DW.def", 1)] {
        let mut cells = "0".repeat(48);
        cells.replace_range(entrance..=entrance, "1");
        let line = format!(
            "{def} {} {cells} 111111111 011111111 {class} {subclass} 0 0",
            "1".repeat(48)
        );
        game.push(ObjectTemplate::from_objects_txt(&line).unwrap());
    }
    let told_by = |templates: &[ObjectTemplate]| {
        engine::told(&view, (rules(), &live.creatures, templates)).unwrap()
    };
    let told = told_by(&game);
    let index = told.find(dwelling, &[]).unwrap();
    let template = &told.art.templates[told.art.objects[index].template];
    assert_eq!(
        (template.def.as_str(), template.class, template.subclass),
        ("DW.def", class, subclass)
    );
    let entrance = h3_map_view::objects::entrance(&told.art, index);
    let cells = [template.visitable(0, 0), template.visitable(1, 0)];
    assert_eq!(cells.iter().filter(|&&c| c).count(), 1);
    assert_eq!(entrance, Some((if cells[0] { 8 } else { 7 }, 15)));
    // The templates told keep their numbers; without the game's the map's own stays.
    let bare = told_by(&holed());
    let held = bare.art.templates.len();
    assert_eq!(told.art.templates[..held], bare.art.templates[..]);
    let own = &bare.art.templates[bare.art.objects[index].template];
    assert_eq!(own.def, "avrcgen0.def");
    // Its start draws it as it is, no picture of its own.
    let art = town_art();
    let start = engine::start(&live, Art::Told(&told), &game, &art, records(), rules()).unwrap();
    assert_eq!(start.table["defs"][index].as_str(), Some("DW.def"));
}

#[test]
fn a_hero_comes_into_sight_in_the_boat_it_is_told_in() {
    // R3-5, R3-6: Blue's hero told in a boat at its second sighting; a reveal of the viewer's own
    // shows a hero seen before where it stands now.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let hero_type = view.heroes[0].hero_type + 1;
    let sighted = |boat, facing| {
        event(AdventureEvent::HeroSighted {
            hero: 90,
            hero_type: Some(hero_type),
            owner: 1,
            pos: pos(12, 9),
            boat,
            facing,
        })
    };
    let step = |from: Option<WirePos>, to: Option<WirePos>| {
        event(AdventureEvent::HeroStepped {
            hero: 90,
            from,
            to,
            points: None,
            unseen: None,
        })
    };
    let mut messages = blue_s_turn();
    messages.extend([
        events(vec![
            sighted(None, 6),
            half_seen(step(Some(pos(12, 10)), Some(pos(12, 9))), StepEnd::From),
            half_seen(step(Some(pos(12, 9)), Some(pos(12, 10))), StepEnd::To),
        ]),
        events(vec![
            sighted(Some(2), 3),
            half_seen(step(Some(pos(12, 10)), Some(pos(12, 9))), StepEnd::From),
        ]),
        // It turns where it stands (E24 M8 T10): its look told again.
        events(vec![event(AdventureEvent::HeroTurned {
            hero: 90,
            facing: 0,
        })]),
        events(vec![
            GameEvent::TurnEnded { player: 1 },
            GameEvent::TurnStarted { player: 0 },
        ]),
        // What the turn's start opened: its table's, which nothing else changes.
        revealed(reveal((2, 30), (1, 1), true)),
    ]);
    let mut shown = reveal((20, 20), (1, 1), true);
    shown.adventure.heroes = vec![MapHero {
        id: 90,
        owner: 1,
        pos: pos(20, 20),
        boat: Some(1),
        facing: 5,
        own: None,
    }];
    shown.heroes = vec![HeroInfo {
        id: 90,
        hero_type,
        details: None,
        quick: None,
        facts: None,
    }];
    shown.adventure.boats = vec![WireBoat {
        tile: pos(20, 20),
        kind: 0,
        facing: 1,
    }];
    messages.extend([
        accepted(GameCommand::Adventure {
            command: AdventureCommand::Dig {
                hero: view.heroes[0].id,
            },
        }),
        revealed(shown),
    ]);
    let (played, _) = read(&g, &view, messages);
    // Each step into sight with its boat and the way it faces there.
    let walk = &played.others[0].walks[0];
    let steps: Vec<_> = walk.steps.iter().map(|s| (s.sea, s.facing)).collect();
    assert_eq!(
        steps,
        [
            (Some(Sea::Seen(None)), Some(Facing::ALL[6])),
            (None, None),
            (Some(Sea::Seen(Some(2))), Some(Facing::ALL[3])),
        ]
    );
    // The turn at its place, after its steps.
    let turned = walk.ends.last().unwrap();
    let [seen] = turned.told.heroes[..] else {
        panic!("its look: {turned:?}");
    };
    assert_eq!(
        (turned.after, seen.hero.at, seen.hero.facing),
        (3, tile(12, 9), Facing::Up)
    );
    let [(1, start)] = &played.between[..] else {
        panic!("the start's reveal: {:?}", played.between);
    };
    assert_eq!(start.told.explored, [tile(2, 30)]);
    let blue = view.players[1].colour;
    let [told] = &played.loose[..] else {
        panic!("one reveal apart: {:?}", played.loose);
    };
    let [seen] = told.heroes[..] else {
        panic!("one hero: {told:?}");
    };
    let boat = Boat {
        kind: 1,
        colour: blue,
    };
    assert_eq!((seen.hero.at, seen.hero.boat), (tile(20, 20), Some(boat)));
    assert_eq!(seen.hero.facing, Facing::ALL[5]);
    let boats: Vec<Pos> = told.boats.iter().map(|b: &LiveBoat| b.at).collect();
    assert_eq!(boats, [tile(20, 20)]);
}

#[test]
fn two_grounds_on_one_anchor_are_both_in_view() {
    // R3-4's client half: two objects of one type told on one anchor (the shipped maps' special
    // grounds, alike but for what they draw), shown by one reveal: each its own told one, neither
    // gone.
    let g = game_on(map_file(MAP));
    let mut view = first(&g);
    let mill = sawmill(&view);
    let pictures = &mut view.adventure.pictures.objects;
    let of = |p: &h3_protocol::wire::game::ObjectPicture| {
        p.object_type() == Some(mill.object_type) && p.anchor() == mill.anchor
    };
    let twin = *pictures.iter().find(|p| of(p)).unwrap();
    pictures.retain(|p| !of(p));
    // The tiles about the mill under the fog, the mill not in view.
    let a = &mut view.adventure;
    a.objects.retain(|o| o.anchor != mill.anchor);
    for y in 7..=10usize {
        let word = y * usize::from(a.stride);
        a.explored[word].0 &= !0x7F;
    }
    let mut shown = reveal((1, 7), (6, 4), true);
    let mut other = mill.clone();
    other.drawn = WireU64(1);
    shown.adventure.objects = vec![mill.clone(), other];
    shown.adventure.pictures.objects = vec![twin, twin];
    let held = view.adventure.pictures.objects.len();
    shown.adventure.pictures.places = vec![0, 1];
    let messages = vec![
        accepted(GameCommand::Adventure {
            command: AdventureCommand::Dig {
                hero: view.heroes[0].id,
            },
        }),
        revealed(shown),
    ];
    let (played, _) = read(&g, &view, messages);
    let [told] = &played.loose[..] else {
        panic!("one reveal apart: {:?}", played.loose);
    };
    assert_eq!(told.gone, [0; 0]);
    let red = view.players[0].colour;
    assert_eq!(told.owners, [(held, Some(red)), (held + 1, Some(red))]);
}

#[test]
fn a_town_a_reveal_shows_first_is_drawn_by_its_view() {
    // Its Fort's picture as a start's, not its template's; an object the reveal shows and tells no
    // picture of left out.
    let g = game_on(map_file(MAP));
    let mut view = first(&g);
    let castle = town(&view);
    let mut fort = view.towns[0].clone();
    assert_eq!(Some(fort.town), castle.town);
    fort.fort = 1;
    view.towns.clear();
    let of = |p: &h3_protocol::wire::game::ObjectPicture| {
        p.object_type() == Some(castle.object_type) && p.anchor() == castle.anchor
    };
    let pictures = &mut view.adventure.pictures.objects;
    let picture = *pictures.iter().find(|p| of(p)).unwrap();
    pictures.retain(|p| !of(p));
    let held = pictures.len();
    let a = &mut view.adventure;
    a.objects.retain(|o| o.anchor != castle.anchor);
    for y in 4..=9usize {
        let word = y * usize::from(a.stride);
        a.explored[word].0 &= !(0x3F << 11);
    }
    let mut unknown = castle.clone();
    (unknown.anchor, unknown.town) = (pos(13, 6), None);
    let mut shown = reveal((11, 4), (6, 6), true);
    shown.adventure.objects = vec![castle, unknown];
    shown.adventure.pictures.objects = vec![picture];
    shown.adventure.pictures.places = vec![0];
    shown.towns = vec![fort];
    let messages = vec![
        accepted(GameCommand::Adventure {
            command: AdventureCommand::Dig {
                hero: view.heroes[0].id,
            },
        }),
        revealed(shown),
    ];
    let (played, _) = read(&g, &view, messages);
    let [told] = &played.loose[..] else {
        panic!("one reveal apart: {:?}", played.loose);
    };
    assert_eq!(told.owners, [(held, Some(view.players[1].colour))]);
    assert!(!told.pictures.is_empty());
    let forts = told.pictures.iter();
    assert!(
        forts
            .into_iter()
            .all(|(o, d)| *o == held && d.def == "fort0.def")
    );
}

#[test]
fn a_record_on_its_map_s_file_takes_the_told_changes_by_their_anchors() {
    // The test tooling's records (`Art::File`): an owner freed and a monster's word by the file's
    // object; an object added in play grown on the file's (E24 L12), one the view shows only later
    // with the reveal that shows it, changed and removed as any other; a town's picture no towns'
    // art given.
    let g = game_on(map_file(MAP));
    let view = g.observation.clone();
    let (mill, group) = (sawmill(&view), monster(&view));
    let mut messages = vec![snapshot(&view)];
    messages.extend(blue_s_turn());
    let object = |o: &Object| (o.object_type, o.anchor);
    let ((mill_type, mill_at), (group_type, group_at)) = (object(&mill), object(&group));
    messages.push(events(vec![
        GameEvent::TurnEnded { player: 1 },
        event(AdventureEvent::ObjectFlagged {
            object_type: mill_type,
            anchor: mill_at,
            owner: 2,
        }),
        event(AdventureEvent::ObjectFreed {
            object_type: mill_type,
            anchor: mill_at,
        }),
        event(AdventureEvent::ObjectFreed {
            object_type: mill_type,
            anchor: pos(1, 1),
        }),
        event(AdventureEvent::MonsterChanged {
            object_type: group_type,
            anchor: group_at,
            count_word: 1,
        }),
        event(AdventureEvent::ObjectRemoved {
            object_type: group_type,
            anchor: group_at,
        }),
        event(AdventureEvent::MonsterAdded {
            object_type: group_type,
            anchor: pos(12, 12),
            creature: handle("ab:peasant"),
            count_word: 1,
        }),
        event(AdventureEvent::MonsterChanged {
            object_type: group_type,
            anchor: pos(12, 12),
            count_word: 3,
        }),
        GameEvent::TurnStarted { player: 0 },
    ]));
    // A reveal shows the mill anew and a monster added under the shroud meanwhile, twice.
    let mut beast = group.clone();
    beast.anchor = pos(21, 20);
    let kind = beast.monster.as_mut().unwrap();
    (kind.creature, kind.count_word) = (handle("ab:peasant"), 4);
    let mut shown = reveal((20, 20), (3, 1), true);
    // One the game has no template for, one off the map's bytes: left out.
    let (mut unknown, mut far) = (mill.clone(), beast.clone());
    (unknown.anchor, far.anchor) = (pos(22, 20), pos(300, 20));
    shown.adventure.objects = vec![mill.clone(), beast, unknown, far];
    messages.extend([revealed(shown.clone()), revealed(shown)]);
    messages.push(events(vec![event(AdventureEvent::ObjectRemoved {
        object_type: group_type,
        anchor: pos(21, 20),
    })]));
    let record = text(&g.header, &messages);
    let loaded = engine::load(&record, &g.bytes, rules()).unwrap();
    let played = engine::played(&loaded, Art::File(&g.art), rules(), &templates()).unwrap();
    let index = |o: &Object| {
        let at = |a: Pos| (u16::from(a.x), u16::from(a.y)) == (o.anchor.x, o.anchor.y);
        g.art.objects.iter().position(|p| at(p.anchor)).unwrap()
    };
    let held = g.art.objects.len();
    let [(0, end)] = &played.between[..] else {
        panic!("one table's changes: {:?}", played.between);
    };
    let purple = view.players[2].colour;
    assert_eq!(
        end.told,
        Sighted {
            gone: vec![index(&group)],
            owners: vec![(index(&mill), Some(purple)), (index(&mill), None)],
            words: vec![(index(&group), 5), (held, 5), (held, 20), (held + 1, 50)],
            explored: vec![tile(20, 20), tile(21, 20), tile(22, 20)],
            added: played.grown.iter().map(|g| g.added).collect(),
            ..Sighted::default()
        }
    );
    let [came, later] = &played.grown[..] else {
        panic!("two objects grown: {:?}", played.grown);
    };
    assert_eq!((came.object_type, came.anchor), (group_type, pos(12, 12)));
    assert_eq!((came.added.object, came.added.at), (held, tile(12, 12)));
    assert_eq!((came.added.class, came.added.subclass), (54, 139));
    assert_eq!(came.template.def, "M139.def");
    assert_eq!(
        (later.added.object, later.added.at),
        (held + 1, tile(21, 20))
    );
    // Told again it is known; then taken.
    assert!(played.loose.iter().all(|told| told.added.is_empty()));
    assert_eq!(played.loose.last().unwrap().gone, [held + 1]);
}

#[test]
fn a_record_s_last_town_s_loss_is_told_by_its_place() {
    // E24 L12 (`MCL-STUB-4` lifted): the viewer's own, on its own turn: the next table's, after how
    // many of its walks; another's, or one another's turn tells, not here.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let lost = |player| GameEvent::LastTownLost { player };
    let command = accepted(GameCommand::Adventure {
        command: AdventureCommand::Dig {
            hero: view.heroes[0].id,
        },
    });
    let mut messages = vec![command.clone(), events(vec![lost(0), lost(1)])];
    messages.extend(blue_s_turn());
    messages.extend([
        events(vec![lost(0)]),
        events(vec![
            GameEvent::TurnEnded { player: 1 },
            GameEvent::TurnStarted { player: 0 },
        ]),
        command,
        events(vec![lost(0)]),
    ]);
    let (played, _) = read(&g, &view, messages);
    let [(first, 0), (second, 0)] = played.lost[..] else {
        panic!("two of the viewer's own: {:?}", played.lost);
    };
    assert_eq!((first, second), (0, played.turns.len()));
}

#[test]
fn a_sign_a_bottle_and_an_event_tell_their_texts() {
    // The review list's item 5 (design-m8 §8.12): a Sign's and an Ocean Bottle's message as the
    // server tells it, the map's or none (the default by the object's column), the bottle then
    // taken; an event's text with what it gave after its firing, one that tells nothing no box.
    use h3_map_view::engine::visits::{self, Told};
    use h3_map_view::finds::{Find, Gain};
    let visit = |events| engine::Visit {
        at: tile(5, 4),
        walk: 0,
        hero: 0,
        hero_type: None,
        held: engine::Held::default(),
        levels: Vec::new(),
        events,
        answers: Vec::new(),
        revealed: Vec::new(),
        battle: None,
        flag: None,
        decision: None,
        scholar: None,
        errand: None,
    };
    let read = |text: Option<&str>| {
        event(AdventureEvent::MessageRead {
            hero: 0,
            object_type: 3,
            anchor: pos(6, 4),
            text: text.map(Into::into),
        })
    };
    let removed = event(AdventureEvent::ObjectRemoved {
        object_type: 3,
        anchor: pos(6, 4),
    });
    let told = |class, events| visits::told(&visit(events), [class, 0], "Orrin");
    let sign = |text: Option<&str>, taken| {
        Some(Told::Find {
            find: Find::Sign {
                text: text.map(Into::into),
                column: 6,
            },
            gain: Gain::default(),
            taken,
            flag: None,
        })
    };
    assert_eq!(
        told(91, vec![read(Some("Go back."))]),
        sign(Some("Go back."), false)
    );
    assert_eq!(told(91, vec![read(None)]), sign(None, false));
    assert_eq!(told(91, Vec::new()), None);
    assert_eq!(
        told(59, vec![read(Some("")), removed.clone()]),
        sign(None, true)
    );
    // The event: gold found before it fired (a pile's) is none of its own.
    let gold = |amount| GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount,
    };
    let fired = |text: Option<&str>| {
        event(AdventureEvent::EventFired {
            hero: 0,
            tile: pos(5, 4),
            text: text.map(Into::into),
        })
    };
    let events = vec![gold(7), fired(Some("A gift.")), gold(500), removed.clone()];
    assert_eq!(visits::fired(&events), Some((tile(5, 4), Some("A gift."))));
    let Some(Told::Event {
        text,
        rewards,
        hero,
    }) = told(26, events)
    else {
        panic!("the event told");
    };
    assert_eq!((text.as_str(), hero.as_str()), ("A gift.", "Orrin"));
    assert_eq!(rewards.resources, [0, 0, 0, 0, 0, 0, 500]);
    assert!(matches!(
        told(26, vec![fired(Some("Hush."))]),
        Some(Told::Event { .. })
    ));
    assert!(matches!(
        told(26, vec![fired(None), gold(1)]),
        Some(Told::Event { .. })
    ));
    assert_eq!(told(26, vec![fired(None), removed]), None);
    assert_eq!(told(26, Vec::new()), None);
}

#[test]
fn a_visit_tells_the_town_it_took_as_its_new_owner_s_list_shows_it() {
    // E24 M8 T10: Red's hero walks two tiles north into Blue's undefended town, a day ends after
    // it; the visit's town as Red's view has it once taken, its choice's window with it. Blue's
    // record, whose turn takes none, tells none.
    let g = game_on(map_file(
        &MAP.replace("{ at = [16, 9],", "{ at = [12, 8], garrison = [[-1, 0]],"),
    ));
    let records = hosted_records(&g, 1, true);
    let took = |record: &str| {
        let record = engine::parse(record).unwrap();
        let live = engine::live(record, rules(), engine::Live::default()).unwrap();
        let numbered = (rules(), &live.creatures, &templates()[..]);
        let told = engine::told(live.first().unwrap(), numbered).unwrap();
        let all = templates();
        let art = town_art();
        let drawn = (&all[..], Some(&art));
        let played = engine::played_drawn(&live, Art::Told(&told), rules(), drawn).unwrap();
        (played.took, played.towns)
    };
    let (mine, days) = took(&records[0]);
    let [(walk, town)] = &mine[..] else {
        panic!("one town taken: {mine:?}");
    };
    assert_eq!((*walk, town.chosen.at), (0, tile(10, 8)));
    assert_eq!(
        (town.row.faction, town.row.fort, town.row.built),
        (0, false, false)
    );
    let status = &town.chosen.status;
    assert_eq!((status.buildings, status.income), (1 << 10, 500));
    assert!(!status.garrison && status.army.iter().all(Option::is_none));
    // The next day's list holds it the same.
    assert_eq!(days.last(), Some(&vec![Some(town.chosen.clone())]));
    assert_eq!(took(&records[1]).0, []);
}

/// `view` with `decision` open.
fn deciding(view: &GameObservation, decision: Decision) -> GameObservation {
    GameObservation {
        decision: Some(decision),
        ..view.clone()
    }
}

/// An offer of passage to `hero`, and its acceptance.
fn passage(hero: u16) -> (Decision, Answer) {
    let offer = Offer {
        hero,
        object_type: 0,
        anchor: pos(6, 10),
        kind: OfferKind::Pass {},
    };
    let consent = Consent::Accept;
    (Decision::Offer { offer }, Answer::Offer { consent })
}

#[test]
fn a_decision_open_at_a_record_s_start_is_a_visit_on_its_hero_s_tile() {
    // E24 M8 T10, design-m8 §8.57: its answers and what they tell are the visit's; a decision of a
    // hero the view does not show, or of no visit, is none.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let gold = GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount: 500,
    };
    let (offer, accept) = passage(red.id);
    let answer = |answer| accepted(GameCommand::Answer { answer });
    let taken = vec![answer(accept), events(vec![gold.clone()])];
    let (played, _) = read(&g, &deciding(&view, offer), taken);
    let [visit] = &played.visits[..] else {
        panic!("one visit: {:?}", played.visits);
    };
    assert_eq!(
        (visit.at, visit.walk, visit.hero),
        (tile(10, 10), engine::OPENED, red.id)
    );
    assert!(visit.levels.is_empty() && visit.events.is_empty());
    assert_eq!(visit.answers, [(accept, vec![gold.clone()])]);

    // A level-up: its dialog, then the offer taken.
    let up = LevelUp {
        hero: red.id,
        level: 2,
        primary: PrimarySkill::Attack,
        offers: [20, 21],
        levels: [1, 1],
    };
    let second = Answer::LevelUp {
        offer: SkillOffer::Second,
    };
    let gained = GameEvent::LevelGained {
        player: 0,
        hero: red.id,
        level: 2,
        primary: PrimarySkill::Attack,
        skill: Some(21),
    };
    let asked = deciding(&view, Decision::LevelUp { level_up: up });
    let (played, _) = read(&g, &asked, vec![answer(second), events(vec![gained])]);
    assert_eq!(played.visits[0].levels, [0]);
    assert_eq!(played.levels.len(), 1);
    assert_eq!(played.levels[0].chosen, Some(1));

    // An army dialog's own commands keep its visit.
    let joined = Decision::ArmyDialog {
        hero: red.id,
        group: Vec::new(),
        mine: None,
    };
    let close = Answer::Close {};
    let closed = vec![answer(close), events(vec![gold.clone()])];
    let (played, _) = read(&g, &deciding(&view, joined), closed);
    assert_eq!(played.visits[0].answers, [(close, vec![gold])]);

    for none in [passage(999).0, Decision::Walk { hero: red.id }] {
        let (played, _) = read(&g, &deciding(&view, none), Vec::new());
        assert_eq!(played.visits, []);
    }
}

#[test]
fn a_decision_open_in_another_s_turn_ends_its_visit_as_it_closes() {
    // A level-up of a battle the viewer defended: what the other's turn tells after it is not its
    // visit's.
    let g = game_on(map_file(MAP));
    let mut view = first(&g);
    view.turn_group = vec![1];
    view.players[0].acting = false;
    view.players[1].acting = true;
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0))
        .unwrap()
        .id;
    let (offer, accept) = passage(red);
    let gold = |amount| GameEvent::ResourceGained {
        player: 0,
        resource: 6,
        amount,
    };
    let closed = GameEvent::OfferAnswered {
        player: 0,
        object_type: 0,
        anchor: pos(6, 10),
        accepted: true,
    };
    let messages = vec![
        accepted(GameCommand::Answer { answer: accept }),
        events(vec![gold(1)]),
        events(vec![closed.clone(), gold(2)]),
        events(vec![gold(3)]),
    ];
    let (played, _) = read(&g, &deciding(&view, offer), messages);
    assert!(played.waits);
    let told = vec![gold(1), closed, gold(2)];
    assert_eq!(played.visits[0].answers, [(accept, told)]);
}

#[test]
fn the_view_s_start_selects_the_hero_its_open_decision_asks() {
    let g = game_on(map_file(&MAP.replace(
        "    { at = [10, 10], class = 2 },\n",
        "    { at = [10, 10], class = 2 },\n    { at = [12, 12], class = 2 },\n",
    )));
    let view = first(&g);
    let heroes = view.adventure.heroes.iter().filter(|h| h.owner == 0);
    let [one, two] = heroes.map(|h| h.id).collect::<Vec<_>>()[..] else {
        panic!("two heroes of Red's");
    };
    let start = |view: &GameObservation| {
        let record = engine::parse(&text(&g.header, &[snapshot(view)])).unwrap();
        let live = engine::live(record, rules(), engine::Live::default()).unwrap();
        let holes = holed();
        let told = engine::told(view, (rules(), &live.creatures, &holes[..])).unwrap();
        let art = Art::Told(&told);
        let start = engine::start(&live, art, &holes, &town_art(), records(), rules()).unwrap();
        start.table["kingdom"]["selected"].clone()
    };
    let hero = |place: i64| toml::Value::from(vec![1, place]);
    assert_eq!(start(&view), hero(0));
    assert_eq!(start(&deciding(&view, passage(one).0)), hero(0));
    assert_eq!(start(&deciding(&view, passage(two).0)), hero(1));
}

#[test]
fn a_town_of_the_view_s_by_its_entrance() {
    // E24 M8 T10: as the town's list and choice show it, whoever owns it; none on another tile.
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let record = engine::parse(&hosted_records(&g, 0, true)[0]).unwrap();
    let live = engine::live(record, rules(), engine::Live::default()).unwrap();
    let holes = holed();
    let told = engine::told(&view, (rules(), &live.creatures, &holes[..])).unwrap();
    let at = |door| engine::town_at(&view, door, &told.art, None, &live.creatures);
    let found = (0..36).filter_map(|x| at(tile(x, 9))).collect::<Vec<_>>();
    let [town] = &found[..] else {
        panic!("Blue's town: {found:?}");
    };
    assert_eq!((town.row.faction, town.row.fort), (0, false));
    assert_eq!(at(tile(0, 0)), None);
}

#[test]
fn the_game_s_first_human_s_first_turn_after_computers_begins_as_the_game() {
    // E24 L6 (`opt-blue`; `MCL-QUIRK-126`): the first turn of a human whom only computers played before,
    // on the first day: `Played::first_day`, whose boxes open as the game's start's. Not a later day's,
    // nor one's whose record begins in its own turn.
    let g = game_on(map_file(MAP));
    let begins = |player| {
        events(vec![
            GameEvent::TurnEnded { player: 1 },
            GameEvent::TurnStarted { player },
        ])
    };
    let of = |day, waits: bool| {
        let mut view = first(&g);
        view.day = day;
        view.players[0].acting = !waits;
        view.players[1].acting = waits;
        (view.players[0].human, view.players[1].human) = (true, false);
        let messages = vec![begins(0), begins(0)];
        read(&g, &view, messages).0.first_day
    };
    assert_eq!(of(1, true), Some(0));
    assert_eq!((of(2, true), of(1, false)), (None, None));
}
