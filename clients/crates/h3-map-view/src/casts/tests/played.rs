//! `crate::casts::played` (E24 M6 T5f1, `docs/epics/E24-design-m6.md` §6.29): the engine's answer
//! to play's cast without a target turned into the loop's cast as a recording's `[[cast]]` table
//! gives it, on a game the engine builds on a writer's map with the repository's packs. Unit tests
//! (not integration ones): the casts' functions are then measured in one build of the library
//! alone (the coverage gate counts the library's test build and the one integration tests link
//! apart).

#[cfg(test)]
extern crate std;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use std::path::Path;
use std::sync::OnceLock;

use h3_contracts::PlayerId;
use h3_game::{Actor, GameRuleset, GameState, Viewer};
use h3_map::model::Pos;
use h3_map::writer::ObjectTemplate;
use h3_map::{Limits, writer};
use h3_protocol::map::game::{command_to_engine, events, observe, reject};
use h3_protocol::wire::game::{
    AdventureEvent, CastFailure, CastReject, GameCommand, GameEvent, GameObservation, GameReject,
    Pos as WirePos, SpellReject,
};

use crate::casts::{self, Answered, CastBox, DISGUISE, FLY, SUMMON_BOAT, TOWN_PORTAL, VISIONS};
use crate::live::{Cast, Facing, LiveBoat, Summoned};
use crate::situation::Situation;

/// Red's Elementalist at (10, 10) with 100 spell points, Water Magic and Scouting at Expert (its
/// sight past the town's), the book of Summon
/// Boat, Visions, View Earth, Disguise, Fly, Water Walk and Town Portal, a water tile beside it;
/// Red's second hero at (10, 20) with no water about it; Red's town at (20, 26), its entrance
/// (18, 26), out of sight; Blue's hero far off.
const MAP: &str = r#"
size = 36
terrain = "grass"
tiles = [{ at = [11, 10], terrain = "water", picture = 21 }]
heroes = [
    { at = [10, 10], class = 17, map_primary = [1, 1, 1, 10], spells = [0, 2, 3, 4, 6, 7, 9], map_secondary = [[16, 3], [3, 3]] },
    { at = [10, 20], class = 17, map_primary = [1, 1, 1, 10], spells = [0] },
    { at = [32, 32], owner = 1, class = 9 },
]
towns = [{ at = [20, 33], faction = 0, owner = 0, buildings = "fort" }]
hidden = [[12, 26, 35, 35]]
view = [0, 0, 0]
"#;

fn rules() -> &'static GameRuleset {
    static RULES: OnceLock<GameRuleset> = OnceLock::new();
    RULES.get_or_init(|| {
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../packs");
        let ids = ["base", "ab", "sod"].map(String::from);
        h3_files::adventure::load_rules(&packs, &ids, "base:faithful").unwrap()
    })
}

/// The town's template (`Objects.txt`'s Castle line, as `tests/recruit.rs`'s).
fn templates() -> Vec<ObjectTemplate> {
    let castle = "AVCcasx0.def 000001110000011110001111111111111111111111111111 \
                  001000000000000000000000000000000000000000000000 011111111 011111111 98 0 1 0";
    vec![ObjectTemplate::from_objects_txt(castle).unwrap()]
}

/// The engine's game on `MAP` and Red's view.
fn game() -> (GameState, GameObservation) {
    let rules = rules();
    let (map, extras) = Situation::parse(MAP)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules).unwrap();
    let state = GameState::new(rules, &setup, 7).unwrap();
    let view = red(&state);
    (state, view)
}

fn red(state: &GameState) -> GameObservation {
    observe(state, rules(), Viewer::Player(PlayerId::new(0)))
}

/// The hero standing at `(x, y)`.
fn at(view: &GameObservation, x: u16, y: u16) -> u16 {
    view.adventure
        .heroes
        .iter()
        .find(|h| (h.pos.x, h.pos.y) == (x, y))
        .unwrap()
        .id
}

/// Red's hero `hero` casting `spell` with no target in the engine: Red's view before and after
/// and the engine's answer as play's session gives it (the events Red was told, or the refusal).
fn casting(
    state: &mut GameState,
    hero: u16,
    spell: u16,
) -> (
    GameObservation,
    Result<Vec<GameEvent>, GameReject>,
    GameObservation,
) {
    let before = red(state);
    let command = GameCommand::Cast {
        hero,
        spell,
        target: None,
    };
    let mut told = Vec::new();
    let done = h3_game::apply(
        state,
        rules(),
        Actor::Player(PlayerId::new(0)),
        command_to_engine(command).unwrap(),
        &mut told,
    );
    let answer = match done {
        Ok(()) => Ok(events(&told, Viewer::Player(PlayerId::new(0)))),
        Err(error) => Err(reject(error)),
    };
    (before, answer, red(state))
}

/// The engine's answer turned into the loop's cast at 300.
fn played(
    (before, answer, after): &(
        GameObservation,
        Result<Vec<GameEvent>, GameReject>,
        GameObservation,
    ),
    hero: u16,
    spell: u8,
) -> Option<Cast> {
    let answered = match answer {
        Ok(events) => Answered::Taken(events),
        Err(GameReject::Cast { error }) => Answered::Refused(error),
        Err(other) => panic!("{other:?}"),
    };
    casts::played((spell, 300, hero), answered, (before, after))
}

fn mana(view: &GameObservation, hero: u16) -> i32 {
    let info = view.heroes.iter().find(|h| h.id == hero).unwrap();
    i32::from(info.details.as_ref().unwrap().mana)
}

#[test]
fn fly_visions_and_disguise_are_charged_visions_with_its_box() {
    let (mut state, view) = game();
    let hero = at(&view, 10, 10);
    let fly = casting(&mut state, hero, u16::from(FLY));
    let cast = played(&fly, hero, FLY).unwrap();
    assert_eq!(
        (cast.at, cast.spell, cast.spent, cast.told, cast.played),
        (300, FLY, Some(300), None, true)
    );
    assert!(cast.mana < mana(&fly.0, hero));
    assert_eq!(cast.mana, mana(&fly.2, hero));
    assert!(cast.boats.is_empty() && cast.to.is_none() && cast.revealed.is_empty());
    assert_eq!(cast.points, None);
    // Its played cost spent at whatever millisecond the drawing reaches.
    assert!(cast.spends_at(300) && cast.spends_at(564));
    // Fly on already: nothing at all, free (`ADV-QUIRK-54` on under `faithful`).
    let again = cast_again(&mut state, hero, FLY);
    assert_eq!((again.spent, again.told), (None, None));
    assert!(!again.spends_at(300));
    let visions = casting(&mut state, hero, u16::from(VISIONS));
    let cast = played(&visions, hero, VISIONS).unwrap();
    assert_eq!((cast.spent, cast.told), (Some(300), Some(66)));
    assert_eq!(CastBox::of_record(66), Some(CastBox::Visions));
    let disguise = casting(&mut state, hero, u16::from(DISGUISE));
    let cast = played(&disguise, hero, DISGUISE).unwrap();
    assert_eq!((cast.spent, cast.told), (Some(300), None));
}

/// `spell` cast again by `hero`: the engine's refusal played.
fn cast_again(state: &mut GameState, hero: u16, spell: u8) -> Cast {
    let again = casting(state, hero, u16::from(spell));
    assert!(matches!(
        again.1,
        Err(GameReject::Cast {
            error: CastReject::Adventure {
                error: SpellReject::AlreadyOn {}
            }
        })
    ));
    played(&again, hero, spell).unwrap()
}

#[test]
fn summon_boat_makes_a_boat_at_expert_and_refuses_without_water() {
    let (mut state, view) = game();
    let hero = at(&view, 10, 10);
    let summoned = casting(&mut state, hero, u16::from(SUMMON_BOAT));
    let cast = played(&summoned, hero, SUMMON_BOAT).unwrap();
    assert_eq!((cast.spent, cast.told), (Some(300), None));
    let &[Summoned { from: None, to }] = cast.boats.as_slice() else {
        panic!("{:?}", cast.boats);
    };
    assert_eq!(to.at, Pos { x: 11, y: 10, z: 0 });
    assert_eq!(to.facing, Facing::Right);
    // Without water about the hero: GENRLTXT 335, free.
    let inland = at(&view, 10, 20);
    let refused = casting(&mut state, inland, u16::from(SUMMON_BOAT));
    let cast = played(&refused, inland, SUMMON_BOAT).unwrap();
    assert_eq!((cast.spent, cast.told), (None, Some(335)));
    assert_eq!(cast.mana, mana(&refused.0, inland));
}

#[test]
fn town_portal_lands_on_the_nearest_town_with_its_reveal_and_points() {
    let (mut state, view) = game();
    let hero = at(&view, 10, 10);
    let portal = casting(&mut state, hero, u16::from(TOWN_PORTAL));
    let cast = played(&portal, hero, TOWN_PORTAL).unwrap();
    let to = cast.to.unwrap();
    assert_eq!((to.x, to.y, to.z), (18, 33, 0));
    assert_eq!((cast.spent, cast.told), (Some(300), None));
    assert!(cast.revealed.iter().all(|t| t.z == 0));
    assert!(!cast.revealed.is_empty());
    assert!(!portal.0.adventure.explored.is_empty());
    let mut sorted = cast.revealed.clone();
    sorted.sort_by_key(|t| (t.z, t.y, t.x));
    assert_eq!(sorted, cast.revealed);
    let moved = portal.2.adventure.heroes.iter().find(|h| h.id == hero);
    let points = moved.and_then(|h| h.own.as_ref()).map(|o| o.movement);
    assert_eq!(cast.points, points);
    assert!(
        cast.points
            < portal.0.adventure.heroes[0]
                .own
                .as_ref()
                .map(|o| o.movement)
    );
}

#[test]
fn a_refusal_the_original_shows_no_box_for_and_a_hero_the_view_lacks_play_nothing() {
    let (mut state, view) = game();
    let hero = at(&view, 10, 10);
    let (before, _, after) = casting(&mut state, hero, u16::from(FLY));
    let points = CastReject::SpellPoints {};
    let none = casts::played(
        (FLY, 300, hero),
        Answered::Refused(&points),
        (&before, &after),
    );
    assert_eq!(none, None);
    let lacking = casts::played((FLY, 300, 999), Answered::Taken(&[]), (&before, &after));
    assert_eq!(lacking, None);
    // A view without the hero's details.
    let mut bare = after.clone();
    for info in &mut bare.heroes {
        info.details = None;
    }
    let bare = casts::played((FLY, 300, hero), Answered::Taken(&[]), (&before, &bare));
    assert_eq!(bare, None);
}

/// A taken cast's events as the engine tells them, built by hand.
fn taken(
    (before, after): (&GameObservation, &GameObservation),
    hero: u16,
    spell: u8,
    rest: Vec<GameEvent>,
) -> Option<Cast> {
    let mut told = vec![GameEvent::SpellCast {
        player: 0,
        hero,
        spell: u16::from(spell),
        mastery: 0,
        cost: 10,
    }];
    told.extend(rest);
    casts::played((spell, 300, hero), Answered::Taken(&told), (before, after))
}

fn adventure(event: AdventureEvent) -> GameEvent {
    GameEvent::Adventure { event }
}

fn wire(x: u16, y: u16) -> WirePos {
    WirePos { x, y, level: 0 }
}

#[test]
fn the_failures_and_the_boats_read_from_the_events() {
    let (state, view) = game();
    let hero = at(&view, 10, 10);
    let after = red(&state);
    let views = (&view, &after);
    let failed = |reason| GameEvent::CastFailed {
        player: 0,
        hero,
        spell: 0,
        reason,
    };
    // The draw failed: 337, charged; no boat to bring: 336, free.
    let chance = taken(views, hero, SUMMON_BOAT, vec![failed(CastFailure::Chance)]).unwrap();
    assert_eq!((chance.spent, chance.told), (Some(300), Some(337)));
    let none = taken(views, hero, SUMMON_BOAT, vec![failed(CastFailure::NoBoat)]).unwrap();
    assert_eq!((none.spent, none.told), (None, Some(336)));
    // A failure no box shows: nothing played.
    assert_eq!(
        taken(views, hero, SUMMON_BOAT, vec![failed(CastFailure::Target)]),
        None
    );
    // Scuttle Boat's under `strict-fixed` (a hidden target without a boat): charged, no box, its
    // spell points the engine's and the tile it revealed kept (R4-7).
    let mut poorer = after.clone();
    let info = poorer.heroes.iter_mut().find(|h| h.id == hero).unwrap();
    info.details.as_mut().unwrap().mana -= 8;
    let word = 30 * usize::from(poorer.adventure.stride);
    assert_eq!(view.adventure.explored[word].0 & 1, 0);
    poorer.adventure.explored[word].0 |= 1;
    let missed = vec![failed(CastFailure::Target)];
    let missed = taken((&view, &poorer), hero, casts::SCUTTLE_BOAT, missed).unwrap();
    assert_eq!((missed.spent, missed.told), (Some(300), None));
    assert_eq!(missed.mana, mana(&view, hero) - 8);
    assert_eq!(missed.revealed, [Pos { x: 0, y: 30, z: 0 }]);
    assert!(missed.scuttled.is_empty() && missed.points.is_none());
    // Another hero's failure is not the caster's; Visions' box is its failure's when it has one
    // (none in the engine: its own box otherwise).
    let theirs = GameEvent::CastFailed {
        player: 0,
        hero: hero + 1,
        spell: 0,
        reason: CastFailure::Chance,
    };
    let cast = taken(views, hero, SUMMON_BOAT, vec![theirs]).unwrap();
    assert_eq!((cast.spent, cast.told), (Some(300), None));
    let cast = taken(views, hero, VISIONS, vec![failed(CastFailure::Chance)]).unwrap();
    assert_eq!(cast.told, Some(337));
    // Another hero's events are not the caster's: no `SpellCast` of the hero, nothing played.
    let other = GameEvent::SpellCast {
        player: 0,
        hero: hero + 1,
        spell: 0,
        mastery: 0,
        cost: 10,
    };
    let told = [other, failed(CastFailure::Chance)];
    let answered = Answered::Taken(&told);
    assert_eq!(
        casts::played((SUMMON_BOAT, 300, hero), answered, views),
        None
    );
    // A boat brought from a tile the viewer saw, one whose new tile it does not see (left out),
    // an unrelated event, a teleport of another hero.
    let brought = taken(
        views,
        hero,
        SUMMON_BOAT,
        vec![
            adventure(AdventureEvent::BoatSummoned {
                boat: 1,
                from: Some(wire(20, 3)),
                to: Some(wire(11, 10)),
                facing: 6,
            }),
            adventure(AdventureEvent::BoatSummoned {
                boat: 2,
                from: None,
                to: None,
                facing: 2,
            }),
            adventure(AdventureEvent::KeyGained { key: 0 }),
            adventure(AdventureEvent::HeroTeleported {
                hero: hero + 1,
                from: None,
                to: Some(wire(1, 1)),
            }),
            GameEvent::DayStarted { day: 2 },
        ],
    )
    .unwrap();
    let boat = LiveBoat {
        at: Pos { x: 11, y: 10, z: 0 },
        kind: 1,
        facing: Facing::Left,
    };
    let from = Some(Pos { x: 20, y: 3, z: 0 });
    assert_eq!(brought.boats, [Summoned { from, to: boat }]);
    assert_eq!((brought.to, brought.points), (None, None));
    // A facing past the eight, a tile past a byte: nothing played.
    let summoned = |from, to, facing| {
        adventure(AdventureEvent::BoatSummoned {
            boat: 0,
            from,
            to: Some(to),
            facing,
        })
    };
    for bad in [
        summoned(None, wire(11, 10), 8),
        summoned(None, wire(256, 10), 2),
        summoned(Some(wire(11, 256)), wire(11, 10), 2),
        adventure(AdventureEvent::BoatCreated {
            tile: wire(300, 0),
            boat_type: 0,
        }),
        adventure(AdventureEvent::HeroTeleported {
            hero,
            from: None,
            to: Some(wire(0, 999)),
        }),
    ] {
        assert_eq!(taken(views, hero, SUMMON_BOAT, vec![bad]), None);
    }
}

#[test]
fn the_book_s_close_with_no_spell_is_a_closed_cast() {
    let closed = Cast::closed(450);
    assert_eq!(
        (
            closed.at,
            closed.spell,
            closed.spent,
            closed.told,
            closed.played
        ),
        (450, casts::CLOSED, None, None, true)
    );
    assert!(!closed.spends_at(450));
}

/// Red's hero at (10, 10) knowing Scuttle Boat, Dimension Door and Town Portal, Air and Earth
/// Magic at Expert, 100 spell points, the lake's tile (11, 10) beside it, Red's town as `MAP`'s
/// (E24 M6 T5f2).
const DOORS: &str = r#"
size = 36
terrain = "grass"
tiles = [{ at = [11, 10], terrain = "water", picture = 21 }]
heroes = [
    { at = [10, 10], class = 17, map_primary = [1, 1, 1, 10], spells = [1, 8, 9], map_secondary = [[15, 3], [17, 3]] },
    { at = [32, 32], owner = 1, class = 9 },
]
towns = [{ at = [20, 33], faction = 0, owner = 0, buildings = "fort" }]
hidden = [[12, 26, 35, 35]]
view = [0, 0, 0]
"#;

/// The engine's game on `DOORS` and Red's view.
fn doors() -> (GameState, GameObservation) {
    doors_of(DOORS)
}

/// The engine's game on the situation `text` and Red's view.
fn doors_of(text: &str) -> (GameState, GameObservation) {
    let (map, extras) = Situation::parse(text)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    let bytes = writer::gzip(&writer::write_with(&map, &extras).unwrap());
    let raw = h3_map::read(&bytes, &Limits::default()).unwrap();
    let setup = h3_map::import(&raw, rules()).unwrap();
    let state = GameState::new(rules(), &setup, 7).unwrap();
    let view = red(&state);
    (state, view)
}

/// Red's hero `hero` casting the door at `(x, y)` from the dialog's cast given at 300
/// ([`casts::targeting`]), answered as play's session answers it ([`casts::answered`]).
fn door_at(state: &mut GameState, hero: u16, (x, y): (u16, u16)) -> Cast {
    let before = red(state);
    let asked = casts::targeting(
        (casts::DIMENSION_DOOR, 300, mana(&before, hero)),
        Some(vec![Pos { x: 1, y: 2, z: 0 }]),
        None,
    );
    let command = GameCommand::Cast {
        hero,
        spell: u16::from(casts::DIMENSION_DOOR),
        target: Some(wire(x, y)),
    };
    let mut told = Vec::new();
    let done = h3_game::apply(
        state,
        rules(),
        Actor::Player(PlayerId::new(0)),
        command_to_engine(command).unwrap(),
        &mut told,
    );
    let after = red(state);
    match done {
        Ok(()) => {
            let told = events(&told, Viewer::Player(PlayerId::new(0)));
            casts::answered(&asked, hero, Answered::Taken(&told), (&before, &after))
        }
        Err(error) => {
            let GameReject::Cast { error } = reject(error) else {
                panic!("{error:?}");
            };
            casts::answered(&asked, hero, Answered::Refused(&error), (&before, &after))
        }
    }
}

#[test]
fn the_door_s_target_answers_its_landing_its_failure_or_nothing() {
    // E24 M6 T5f2 (design-m6 §6.30): the dialog's cast carries the engine's targets and no fact;
    // the door at a free tile lands there (`to`, the reveal, the engine's points after), onto the
    // caster's own tile in place (`ADV-QUIRK-86` under `faithful`), on the lake fails (71,
    // charged, its points too), and a cast the engine refuses with no box (the spell points)
    // closes the dialog free; each answered with the dialog's targets.
    let (mut state, view) = doors();
    let hero = at(&view, 10, 10);
    let asked = casts::targeting((casts::SCUTTLE_BOAT, 300, 7), Some(Vec::new()), None);
    assert_eq!(
        (asked.spell, asked.mana, asked.played, asked.answered),
        (casts::SCUTTLE_BOAT, 7, true, false)
    );
    assert_eq!(
        (asked.told, asked.to, asked.spent, asked.gate),
        (None, None, None, None)
    );
    let landed = door_at(&mut state, hero, (14, 12));
    assert!(landed.answered && landed.targets == Some(vec![Pos { x: 1, y: 2, z: 0 }]));
    assert_eq!(landed.to, Some(Pos { x: 14, y: 12, z: 0 }));
    assert_eq!((landed.told, landed.spent), (None, Some(300)));
    assert!(landed.points.is_some() && !landed.revealed.is_empty());
    let own = door_at(&mut state, hero, (14, 12));
    assert_eq!(own.to, Some(Pos { x: 14, y: 12, z: 0 }));
    let (mut state, _) = doors();
    let failed = door_at(&mut state, hero, (11, 10));
    assert_eq!(
        (failed.told, failed.spent, failed.to),
        (Some(71), Some(300), None)
    );
    assert!(failed.points.is_some());
    let poor = DOORS.replace("[1, 1, 1, 10], spells", "[1, 1, 1, 0], spells");
    let (mut poor, poor_view) = doors_of(&poor);
    assert!(mana(&poor_view, hero) < 20);
    let nothing = door_at(&mut poor, hero, (14, 12));
    assert!(nothing.answered && nothing.targets.is_some());
    assert_eq!(
        (nothing.told, nothing.to, nothing.spent),
        (None, None, None)
    );
    assert_eq!(nothing.spell, casts::DIMENSION_DOOR);
}

#[test]
fn the_scuttled_boat_and_the_wire_s_targets_read_as_the_map_s() {
    // E24 M6 T5f2: Scuttle Boat's sunk boat its tile; the engine's targets as the map's tiles,
    // none past a byte.
    let (state, view) = game();
    let hero = at(&view, 10, 10);
    let after = red(&state);
    let sunk = adventure(AdventureEvent::BoatScuttled {
        tile: wire(11, 10),
        boat: 0,
    });
    let cast = taken((&view, &after), hero, casts::SCUTTLE_BOAT, vec![sunk]).unwrap();
    assert_eq!(cast.scuttled, [Pos { x: 11, y: 10, z: 0 }]);
    let bad = adventure(AdventureEvent::BoatScuttled {
        tile: wire(11, 300),
        boat: 0,
    });
    assert_eq!(
        taken((&view, &after), hero, casts::SCUTTLE_BOAT, vec![bad]),
        None
    );
    assert_eq!(
        casts::tiles(&[wire(3, 4), wire(5, 6)]),
        Some(vec![Pos { x: 3, y: 4, z: 0 }, Pos { x: 5, y: 6, z: 0 }])
    );
    assert_eq!(casts::tiles(&[wire(3, 400)]), None);
}

#[test]
fn town_portal_s_list_names_the_view_s_towns_by_their_entrances() {
    // E24 M6 T5f2 (design-m6 §6.30): `engine::portal_towns`: the view's Castle by its file's
    // entrance (its anchor (20, 33) less two columns) and its listed name's record, as the
    // list's destinations name them (`casts::portal_list`); a map's own name; no name, the
    // client's pick; a town the file lacks at its anchor at that anchor; one past a byte left out.
    let (map, extras) = Situation::parse(DOORS)
        .unwrap()
        .build(&BTreeMap::new(), &templates())
        .unwrap();
    let bytes = writer::write_with(&map, &extras).unwrap();
    let art =
        crate::art::MapArt::from_raw(&h3_map::parse(&bytes, &Limits::default()).unwrap()).unwrap();
    let (_, mut view) = doors();
    let towns = crate::engine::portal_towns(&view, &art, None);
    let listed = view.towns[0].listed.unwrap();
    let record = crate::status::listed_town(&listed);
    let entrance = Pos { x: 18, y: 33, z: 0 };
    assert_eq!(towns, [(entrance, crate::live::TownName::Record(record))]);
    let named = casts::portal_list(&[entrance], &towns).unwrap();
    assert_eq!(named[0].entrance, entrance);
    let mut own = view.towns[0].clone();
    own.listed = None;
    own.name = String::from("Here");
    let mut unnamed = own.clone();
    unnamed.name = String::new();
    unnamed.anchor = WirePos {
        x: 5,
        y: 6,
        level: 0,
    };
    let mut far = unnamed.clone();
    far.anchor.x = 300;
    view.towns = vec![own, unnamed.clone(), far];
    let towns = crate::engine::portal_towns(&view, &art, Some(7));
    let pick = crate::picks::town_name(unnamed.faction, unnamed.town, Some(7));
    assert_eq!(
        towns,
        [
            (entrance, crate::live::TownName::Own(String::from("Here"))),
            (
                Pos { x: 5, y: 6, z: 0 },
                crate::live::TownName::Record(pick)
            ),
        ]
    );
}
