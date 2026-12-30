//! The game fold over the golden replays (E16 M5 T3c1, T3c2, T5c; SRV-Q26, SRV-Q27): each
//! viewer's view, folded with its projected events after every command, then with what it
//! newly sees when its explored tiles grew (`h3_game::reveal` against its grid as it was last
//! told it, as the session sends it), its decision when it is not what it was last told (E24
//! M8 T3a, `GameDecision`), its own heroes' facts that changed (E24 M8 T3c, `GameFacts`; since
//! E24 M6 T4b3a its open meeting's ally's hero's too), their armies (E24 M8 T3d, `GameArmies`) and
//! their details that changed (E24 M8 T3e1, `GameDetails`), against `observe`, part by part. A battle's snapshot
//! replaces the view's battle when it opens (SRV-Q27 (1)); after each command the view is
//! `observe`'s again, so each difference is that command's own. The gate: a part differs only
//! where a stub of its own lets it (`PARTS`), and a stubbed part still differs somewhere.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::string::{String, ToString};
use std::vec;
use std::vec::Vec;
use std::{eprintln, format, fs};

use h3_contracts::{HeroId, PlayerId};
use h3_game::{BitGrid, FactsInputs, GameRuleset, GameSetup, GameState, Viewer, apply};
use h3_sim::adventure::replay::Replay;

use crate::map::game::{
    armies_changed, decision, details_changed, ended, events, facts, met_facts, observe, quests,
    reveal,
};
use crate::wire::WireU64;
use crate::wire::game::*;

/// A part of a view: its name, the stubs that let the fold differ from `observe` on it (none: the
/// events carry it whole), and whether two views agree on it.
struct Part {
    name: &'static str,
    stubs: &'static [&'static str],
    agree: fn(&GameObservation, &GameObservation) -> bool,
}

/// The entries of `a` and `b` with one key, in `b`'s order: a part compares what both views hold,
/// which entries they hold being another part.
fn pairs<'a, T, K: PartialEq>(
    a: &'a [T],
    b: &'a [T],
    key: impl Fn(&T) -> K + Copy + 'a,
) -> impl Iterator<Item = (&'a T, &'a T)> + 'a {
    b.iter()
        .filter_map(move |y| a.iter().find(|x| key(x) == key(y)).map(|x| (x, y)))
}

/// Whether the viewer's own heroes agree on what `f` reads of them.
fn own<T: PartialEq>(
    a: &GameObservation,
    b: &GameObservation,
    f: impl Fn(&OwnMapHero) -> T + Copy,
) -> bool {
    pairs(&a.adventure.heroes, &b.adventure.heroes, |h| h.id)
        .all(|(x, y)| x.own.as_ref().map(f) == y.own.as_ref().map(f))
}

/// Whether the objects both views see agree on what `f` reads of them.
fn objects<T: PartialEq>(
    a: &GameObservation,
    b: &GameObservation,
    f: impl Fn(&Object) -> T + Copy,
) -> bool {
    pairs(&a.adventure.objects, &b.adventure.objects, |o| {
        (o.object_type, o.anchor)
    })
    .all(|(x, y)| f(x) == f(y))
}

/// Whether the towns both views see agree on what `f` reads of them.
fn towns<T: PartialEq>(
    a: &GameObservation,
    b: &GameObservation,
    f: impl Fn(&Town) -> T + Copy,
) -> bool {
    pairs(&a.towns, &b.towns, |t| t.town).all(|(x, y)| f(x) == f(y))
}

/// The hero's details but for the parts of their own (spell points, artifacts, offered levels).
fn rest(details: &HeroDetails) -> HeroDetails {
    HeroDetails {
        offered: OfferLevels {
            wisdom: 0,
            school: 0,
        },
        worn: Vec::new(),
        backpack: Vec::new(),
        mana: 0,
        ..details.clone()
    }
}

/// Whether the details of the heroes both views hold agree on what `f` reads of them.
fn details<T: PartialEq>(
    a: &GameObservation,
    b: &GameObservation,
    f: impl Fn(&HeroDetails) -> T + Copy,
) -> bool {
    pairs(&a.heroes, &b.heroes, |h| h.id)
        .all(|(x, y)| x.details.as_ref().map(f) == y.details.as_ref().map(f))
}

/// Whether both views' tavern heroes agree on what `f` reads of them, slot by slot.
fn tavern<T: PartialEq>(
    a: &GameObservation,
    b: &GameObservation,
    f: impl Fn(&TavernHero) -> T + Copy,
) -> bool {
    a.tavern
        .iter()
        .zip(&b.tavern)
        .all(|(x, y)| x.as_ref().map(f) == y.as_ref().map(f))
}

/// A hero's once-per-hero marks by object, whatever the order they were told in.
fn marks(marks: &[ObjectRef]) -> BTreeSet<(u16, u8, u16, u16)> {
    let key = |at: &ObjectRef| (at.object_type, at.anchor.level, at.anchor.y, at.anchor.x);
    marks.iter().map(key).collect()
}

/// What a view's player knows of the objects, by object, whatever the order it learned it in.
fn known(view: &GameObservation) -> BTreeMap<(u16, u8, u16, u16), &Known> {
    (view.adventure.known.iter())
        .map(|k| {
            let at = k.anchor;
            ((k.object_type, at.level, at.y, at.x), &k.known)
        })
        .collect()
}

/// `view` with its known objects and its heroes' marks in one order, by object: a fold keeps them as
/// they were told, `observe` in the map's order (E24 L5).
fn ordered(view: &GameObservation) -> GameObservation {
    let mut view = view.clone();
    let place = |object_type, at: Pos| (object_type, at.level, at.y, at.x);
    let known = &mut view.adventure.known;
    known.sort_by_key(|k| place(k.object_type, k.anchor));
    for own in view
        .adventure
        .heroes
        .iter_mut()
        .filter_map(|h| h.own.as_mut())
    {
        own.marks.sort_by_key(|at| place(at.object_type, at.anchor));
    }
    view
}

/// The parts, every field of the view in one of them, each with the stubs (`docs/stubs.toml`) of
/// the gaps that let the fold differ there (SRV-Q26, SRV-Q27 (2)): the gate (E16 M5 T3c2).
const PARTS: &[Part] = &[
    Part {
        name: "day, week and month",
        stubs: &[],
        agree: |a, b| (a.day, &a.week, a.month) == (b.day, &b.week, b.month),
    },
    // E24 L5 (v171, GAM-CAL-005).
    Part {
        name: "the week's and the month's names",
        stubs: &[],
        agree: |a, b| (a.week_name, a.month_name) == (b.week_name, b.month_name),
    },
    // TWN-LST-001 (v169): the order of a town taken, the fold's own.
    Part {
        name: "the list of towns",
        stubs: &[],
        agree: |a, b| a.town_list == b.town_list,
    },
    Part {
        name: "turns",
        stubs: &[],
        agree: |a, b| (&a.players, &a.turn_group) == (&b.players, &b.turn_group),
    },
    // E10 T4 (v92): the viewer's days without a town and the game's result (each player's defeat
    // is among the turns'); E10 T10c (v100): the viewer's score, told with the result.
    Part {
        name: "the end",
        stubs: &[],
        agree: |a, b| {
            (a.days_without_town, a.result, a.score) == (b.days_without_town, b.result, b.score)
        },
    },
    // E09 T81b1 (v125, TWN-VEW-007): the viewer's count of the Obelisks, a marking visit's.
    Part {
        name: "obelisks",
        stubs: &[],
        agree: |a, b| a.obelisks == b.obelisks,
    },
    // E12 T17 (v136, ADV-QST-011): the viewer's quest log, which no event changes, told by the
    // session's `GameQuests`.
    Part {
        name: "quests",
        stubs: &[],
        agree: |a, b| a.quests == b.quests,
    },
    // E10 T10a2b (v95): the scenario's conditions, which no command changes.
    Part {
        name: "the conditions",
        stubs: &[],
        agree: |a, b| a.conditions == b.conditions,
    },
    Part {
        name: "treasury",
        stubs: &[],
        agree: |a, b| a.treasury == b.treasury,
    },
    Part {
        name: "timed events",
        stubs: &[],
        agree: |a, b| a.events_today == b.events_today,
    },
    Part {
        // E24 M8 T3a (v123): `SRV-STUB-5` lifted, the views no event carries (an offer's, a
        // choice's, a University's, a hire's, a market's, an Altar's, a Hill Fort's) told by the
        // session's `GameDecision`.
        name: "decision",
        stubs: &[],
        agree: |a, b| a.decision == b.decision,
    },
    Part {
        name: "battle open",
        stubs: &[],
        agree: |a, b| a.battle.is_some() == b.battle.is_some(),
    },
    Part {
        name: "heroes in sight",
        // E24 M5 T11b (v104): `SRV-STUB-3` lifted, a hero coming into sight told by `HeroSighted`.
        stubs: &[],
        agree: |a, b| {
            let ids = |o: &GameObservation| {
                let map: Vec<_> = o.adventure.heroes.iter().map(|h| (h.id, h.owner)).collect();
                let info: Vec<_> = o.heroes.iter().map(|h| (h.id, h.hero_type)).collect();
                (map, info)
            };
            ids(a) == ids(b)
        },
    },
    Part {
        name: "hero tiles and boats",
        stubs: &[],
        agree: |a, b| {
            pairs(&a.adventure.heroes, &b.adventure.heroes, |h| h.id)
                .all(|(x, y)| (x.pos, x.boat) == (y.pos, y.boat))
        },
    },
    Part {
        name: "hero details",
        stubs: &[],
        agree: |a, b| details(a, b, rest),
    },
    // E24 M6 T1b1 (v108): an own hero's facts; since E24 M8 T3c (v127) told by the session's
    // `GameFacts` (`MCL-STUB-100` lifted).
    Part {
        name: "hero facts",
        stubs: &[],
        agree: |a, b| pairs(&a.heroes, &b.heroes, |h| h.id).all(|(x, y)| x.facts == y.facts),
    },
    // E24 M8 T3e1 (v130): an own hero's told by the session's `GameDetails` (`SRV-STUB-6` an own
    // hero's part lifted).
    Part {
        name: "spell points",
        stubs: &[],
        agree: |a, b| details(a, b, |d| d.mana),
    },
    // E09 T37a (v70): the tavern heroes, their spell points among them since E24 M8 T3e1: a day's
    // regain tells nothing of a tavern's hero's (`SRV-STUB-6`, the fold's), but a pool's hero
    // stays at its maximum from its fill, and no golden replay holds one back in a tavern below
    // it (E09 T38b's return), so this part meets no difference.
    Part {
        name: "tavern heroes",
        stubs: &[],
        agree: |a, b| tavern(a, b, Clone::clone),
    },
    // E24 M8 T3e1 (v130): told by the session's `GameDetails` (`SRV-STUB-7`, `-8` lifted).
    Part {
        name: "artifacts",
        stubs: &[],
        agree: |a, b| details(a, b, |d| (d.worn.clone(), d.backpack.clone())),
    },
    Part {
        name: "offered levels",
        stubs: &[],
        agree: |a, b| details(a, b, |d| d.offered),
    },
    // E24 M8 T3d (v129): told by the session's `GameArmies` (`SRV-STUB-9` lifted).
    Part {
        name: "armies",
        stubs: &[],
        agree: |a, b| own(a, b, |o| o.army.clone()),
    },
    Part {
        name: "movement",
        stubs: &[],
        agree: |a, b| own(a, b, |o| (o.movement, o.max_movement, o.can_move)),
    },
    Part {
        name: "formation and tactics",
        stubs: &[],
        agree: |a, b| own(a, b, |o| (o.formation, o.tactics)),
    },
    // E08 T115a (v57): the hero on the map's battle bonuses and timed marks.
    Part {
        name: "battle bonuses and timed marks",
        stubs: &[],
        agree: |a, b| own(a, b, |o| (o.bonuses.clone(), o.timed.clone())),
    },
    Part {
        // E24 L5 (v171): `SRV-STUB-4` lifted, told by `HeroMarked`; in the order they came, not
        // the map's.
        name: "once-marks",
        stubs: &[],
        agree: |a, b| own(a, b, |o| marks(&o.marks)),
    },
    Part {
        name: "explored tiles",
        stubs: &[],
        agree: |a, b| {
            let planes =
                |o: &GameObservation| (o.adventure.explored.clone(), o.adventure.fringe.clone());
            planes(a) == planes(b)
        },
    },
    Part {
        name: "tile views",
        stubs: &[],
        agree: |a, b| {
            (&a.adventure.palette, &a.adventure.tiles) == (&b.adventure.palette, &b.adventure.tiles)
        },
    },
    Part {
        name: "objects in sight",
        stubs: &[],
        agree: |a, b| {
            let ids = |o: &GameObservation| {
                o.adventure
                    .objects
                    .iter()
                    .map(|o| {
                        (
                            o.object_type,
                            o.anchor,
                            o.blocked,
                            o.visitable,
                            o.drawn,
                            o.town,
                        )
                    })
                    .collect::<Vec<_>>()
            };
            ids(a) == ids(b)
        },
    },
    Part {
        name: "monsters",
        stubs: &[],
        agree: |a, b| objects(a, b, |o| o.monster),
    },
    Part {
        name: "object owners",
        stubs: &[],
        agree: |a, b| objects(a, b, |o| o.owner),
    },
    Part {
        // E24 L5 (v171): `SRV-STUB-10` lifted, told by `ObjectOwned`; the Shipyards' tiles too.
        name: "mine production",
        stubs: &[],
        agree: |a, b| objects(a, b, |o| o.production),
    },
    Part {
        name: "mine guards",
        stubs: &[],
        agree: |a, b| objects(a, b, |o| o.guards.clone()),
    },
    Part {
        name: "visited marks",
        stubs: &[],
        agree: |a, b| objects(a, b, |o| o.visited),
    },
    Part {
        name: "shipyard tiles",
        stubs: &[],
        agree: |a, b| objects(a, b, |o| o.boat_tile),
    },
    Part {
        // E24 L5 (v171): `SRV-STUB-4` lifted, told by `ObjectKnown` to the visitor's owner too;
        // in the order they were learned, not the map's.
        name: "known objects",
        stubs: &[],
        agree: |a, b| known(a) == known(b),
    },
    Part {
        name: "bought",
        stubs: &["SRV-STUB-11"],
        agree: |a, b| a.adventure.bought == b.adventure.bought,
    },
    Part {
        name: "keys",
        stubs: &[],
        agree: |a, b| a.adventure.keys == b.adventure.keys,
    },
    Part {
        name: "empty boats",
        stubs: &[],
        agree: |a, b| a.adventure.boats == b.adventure.boats,
    },
    Part {
        name: "towns in sight",
        stubs: &[],
        agree: |a, b| {
            let ids = |o: &GameObservation| o.towns.iter().map(|t| t.town).collect::<Vec<_>>();
            ids(a) == ids(b)
        },
    },
    Part {
        name: "town owners",
        stubs: &[],
        agree: |a, b| towns(a, b, |t| t.owner),
    },
    Part {
        name: "town pictures",
        stubs: &[],
        agree: |a, b| {
            towns(a, b, |t| {
                (
                    t.anchor,
                    t.faction,
                    t.name.clone(),
                    t.listed,
                    t.fort,
                    t.capitol,
                    t.built_today,
                )
            })
        },
    },
    Part {
        name: "town buildings",
        stubs: &[],
        agree: |a, b| towns(a, b, |t| t.buildings.clone()),
    },
    Part {
        name: "garrisons",
        stubs: &[],
        agree: |a, b| towns(a, b, |t| t.garrison.clone()),
    },
    Part {
        name: "town owner facts",
        stubs: &[],
        agree: |a, b| towns(a, b, |t| t.owner_facts.clone()),
    },
    // E08 T114b, T116a (ADV-GAR-006): the garrisons replays hold map garrisons, and both parts
    // agree over them; a Visions holder's reach too since E12 T30 (`TWN-STUB-13` lifted: a view
    // whose top level it flips is told).
    Part {
        name: "map garrisons in sight",
        stubs: &[],
        agree: |a, b| {
            let places = |o: &GameObservation| {
                o.garrisons
                    .iter()
                    .map(MapGarrison::place)
                    .collect::<Vec<_>>()
            };
            places(a) == places(b)
        },
    },
    Part {
        name: "map garrisons",
        stubs: &[],
        agree: |a, b| pairs(&a.garrisons, &b.garrisons, MapGarrison::place).all(|(x, y)| x == y),
    },
    // E08 T115b (v61): the types whose kind mark the viewer's team holds (E16 M5 T24: gated in a
    // part of their own, not only where every other part agrees).
    Part {
        name: "kind marks",
        stubs: &[],
        agree: |a, b| a.adventure.kinds == b.adventure.kinds,
    },
    // E09 T28a (v64): the viewer's own heroes in its towns' garrisons (E16 M5 T24, as the kind
    // marks).
    Part {
        name: "garrison heroes in sight",
        stubs: &[],
        agree: |a, b| {
            let ids = |o: &GameObservation| {
                let ids = o.adventure.garrison_heroes.iter().map(|h| (h.town, h.id));
                ids.collect::<Vec<_>>()
            };
            ids(a) == ids(b)
        },
    },
    Part {
        name: "garrison heroes",
        stubs: &[],
        agree: |a, b| {
            let (x, y) = (&a.adventure.garrison_heroes, &b.adventure.garrison_heroes);
            pairs(x, y, |h| (h.town, h.id)).all(|(x, y)| x.own == y.own)
        },
    },
];

/// Where a part differed.
#[derive(Default)]
struct Differences {
    /// The viewer-commands it differed after.
    count: usize,
    /// Those of them whose explored tiles grew (a reveal folded).
    with_reveal: usize,
    /// The replays it differed in.
    replays: BTreeSet<String>,
    /// The first: its replay, command, viewer and the kinds of the events it was told.
    first: Option<String>,
}

/// The workspace's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// An event's kind: its variant's name, an adventure event's within it.
fn kind(event: &GameEvent) -> String {
    let text = match event {
        GameEvent::Adventure { event } => format!("{event:?}"),
        _ => format!("{event:?}"),
    };
    text.split([' ', '{', '('])
        .next()
        .unwrap_or_default()
        .to_string()
}

/// What the session tells of a viewer's open meeting's ally's hero's facts `met` when they
/// changed (E24 M6 T4b3a): the hero with them, nothing once the meeting closed.
pub(super) fn met_told(met: Option<&(u16, HeroFacts)>) -> Vec<FactsTold> {
    (met.iter())
        .map(|(hero, facts)| FactsTold {
            hero: *hero,
            facts: Some(facts.clone()),
        })
        .collect()
}

/// Calls `each` with every golden adventure replay, by name: its name, its rules, its map's setup
/// at its difficulty with its players' choices (`Replay::setup`) and the replay (also the game session's test, E16 M5 T5a).
pub(super) fn golden(mut each: impl FnMut(&str, &GameRuleset, &GameSetup, &Replay)) {
    let root = root();
    let dir = root.join("fixtures/replays/adventure");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 186, "the golden adventure replays");
    let mut rules: BTreeMap<(Vec<String>, String), GameRuleset> = BTreeMap::new();
    for file in &files {
        let name = file.file_stem().unwrap().to_string_lossy().into_owned();
        let replay = h3_files::adventure::parse_replay(&fs::read_to_string(file).unwrap()).unwrap();
        let ids: Vec<String> = replay
            .header
            .packs
            .iter()
            .map(|(id, _)| id.clone())
            .collect();
        let key = (ids, replay.header.profile.clone());
        let rules = rules.entry(key).or_insert_with_key(|(ids, profile)| {
            h3_files::adventure::load_rules(&root.join("packs"), ids, profile).unwrap()
        });
        let (_, import) = h3_files::adventure::load_map(&root, &replay.map.path, rules).unwrap();
        // E10 T15c: the replay's difficulty and its players' choices over the import (the
        // `start-*` replays choose bonuses and handicaps).
        let setup = replay.setup(&import).unwrap();
        each(&name, rules, &setup, &replay);
    }
}

/// The golden adventure replay `name` (E16 M5 T7a1): its rules, its map's setup at its difficulty
/// with its players' choices and the replay.
pub(super) fn one(name: &str) -> (GameRuleset, GameSetup, Replay) {
    let root = root();
    let file = root.join(format!("fixtures/replays/adventure/{name}.toml"));
    let replay = h3_files::adventure::parse_replay(&fs::read_to_string(file).unwrap()).unwrap();
    let ids: Vec<String> = (replay.header.packs.iter())
        .map(|(id, _)| id.clone())
        .collect();
    let rules =
        h3_files::adventure::load_rules(&root.join("packs"), &ids, &replay.header.profile).unwrap();
    let (_, import) = h3_files::adventure::load_map(&root, &replay.map.path, &rules).unwrap();
    let setup = replay.setup(&import).unwrap();
    (rules, setup, replay)
}

/// Runs every golden adventure replay and compares each viewer's folded view with `observe`
/// after every command; returns each part's differences and the viewer-commands run.
fn run() -> (BTreeMap<&'static str, Differences>, usize) {
    let mut differences: BTreeMap<&'static str, Differences> = BTreeMap::new();
    let mut runs = 0;
    golden(|name, rules, setup, replay| {
        let name = name.to_string();
        let mut state = replay.new_game(rules, setup).unwrap();
        let viewers: Vec<Viewer> = (0..=u8::MAX)
            .take(state.players())
            .map(|p| Viewer::Player(PlayerId::new(p)))
            .collect();
        let mut views: Vec<GameObservation> =
            viewers.iter().map(|&v| observe(&state, rules, v)).collect();
        let explored = |state: &GameState, Viewer::Player(player)| {
            state.adventure().explored(player).unwrap().clone()
        };
        let mut grids: Vec<BitGrid> = viewers.iter().map(|&v| explored(&state, v)).collect();
        // Each viewer's decision as it was last told it (E24 M8 T3a, as the session keeps it).
        let mut decisions: Vec<Option<Decision>> =
            views.iter().map(|v| v.decision.clone()).collect();
        // Each viewer's own heroes' facts as it was last told them (E24 M8 T3c, as the session).
        let mut told_facts: Vec<Vec<(u16, HeroFacts)>> =
            viewers.iter().map(|&v| facts(&state, rules, v)).collect();
        // And its open meeting's ally's hero's (E24 M6 T4b3a, as the session keeps them).
        let mut told_met: Vec<Option<(u16, HeroFacts)>> = viewers
            .iter()
            .map(|&v| met_facts(&state, rules, v))
            .collect();
        // What each viewer's own heroes' armies (E24 M8 T3d) and details (T3e1) were when it was
        // last told them, as the session keeps them.
        let inputs =
            |state: &GameState, Viewer::Player(player)| FactsInputs::of(state, rules, player);
        let mut told_armies: Vec<FactsInputs> =
            viewers.iter().map(|&v| inputs(&state, v)).collect();
        for (step, (actor, command)) in replay.commands.iter().enumerate() {
            let mut told = Vec::new();
            apply(&mut state, rules, *actor, command.clone(), &mut told).unwrap();
            for ((((((&viewer, view), grid), last), last_facts), last_met), last_armies) in viewers
                .iter()
                .zip(&mut views)
                .zip(&mut grids)
                .zip(&mut decisions)
                .zip(&mut told_facts)
                .zip(&mut told_met)
                .zip(&mut told_armies)
            {
                // E10 T10c (v100): the viewer's score with the end, and the town it names (E24 M8
                // T10, v163), as the session tells them.
                let Viewer::Player(player) = viewer;
                let own = (state.score(player), state.end_town(rules, player));
                let told = ended(events(&told, viewer), own);
                for event in &told {
                    view.fold(event);
                }
                // What it newly sees, after the events (E16 M5 T5c).
                let now = explored(&state, viewer);
                let revealed = now != *grid;
                if revealed {
                    view.reveal(&reveal(&state, rules, viewer, grid));
                    *grid = now;
                }
                // Its decision when it is not what it was last told (E24 M8 T3a).
                let now = decision(&state, rules, viewer);
                if now != *last {
                    view.decision_told(now.as_ref());
                    *last = now;
                }
                // Its own heroes' facts that changed (E24 M8 T3c).
                let now = facts(&state, rules, viewer);
                view.facts_told(&facts_changed(last_facts, &now));
                *last_facts = now;
                // Its open meeting's ally's hero's when they changed (E24 M6 T4b3a); its close
                // ends them in the fold.
                let now = met_facts(&state, rules, viewer);
                if now != *last_met {
                    view.facts_told(&met_told(now.as_ref()));
                    *last_met = now;
                }
                // Its own heroes' armies that changed (E24 M8 T3d).
                let now = inputs(&state, viewer);
                view.armies_told(&armies_changed(last_armies, &now));
                // And their details that changed (E24 M8 T3e1), from the same kept inputs.
                view.details_told(&details_changed(last_armies, &now));
                *last_armies = now;
                // Its quest log when it is not what it was last told (E12 T17): no event's fold
                // touches it, so the view's is the one last told.
                let now = quests(&state, rules, viewer);
                if now != view.quests {
                    view.quests_told(&now);
                }
                let observed = observe(&state, rules, viewer);
                // The battle's snapshot when it opens (SRV-Q27 (1)).
                if told
                    .iter()
                    .any(|e| matches!(e, GameEvent::BattleStarted { .. }))
                {
                    view.battle.clone_from(&observed.battle);
                }
                let mut any = false;
                for &Part {
                    name: part, agree, ..
                } in PARTS
                {
                    if agree(view, &observed) {
                        continue;
                    }
                    any = true;
                    let at = differences.entry(part).or_default();
                    at.count += 1;
                    at.replays.insert(name.clone());
                    at.with_reveal += usize::from(revealed);
                    at.first.get_or_insert_with(|| {
                        let kinds: BTreeSet<String> = told.iter().map(kind).collect();
                        format!("{name} command {step} viewer {}: {kinds:?}", view.viewer)
                    });
                }
                // The views' battles agree between its snapshots only by its own events.
                view.battle.clone_from(&observed.battle);
                assert!(
                    any || *view == observed || ordered(view) == ordered(&observed),
                    "{name} command {step}: a part misses a field"
                );
                *view = observed;
                runs += 1;
            }
        }
    });
    (differences, runs)
}

#[test]
fn the_fold_against_observe_over_the_golden_replays() {
    let (differences, runs) = run();
    // The report: `cargo test -p h3-protocol fold_against -- --nocapture`.
    #[allow(clippy::print_stderr)] // a test's report
    {
        eprintln!("{runs} viewer-commands; the parts that differed:");
        for (part, at) in &differences {
            eprintln!(
                "- {part}: {} viewer-commands ({} with a reveal) in {} replays; first {}",
                at.count,
                at.with_reveal,
                at.replays.len(),
                at.first.as_deref().unwrap_or_default(),
            );
        }
    }
    // The gate (E16 M5 T3c2): a part the events and the reveals carry whole equals `observe` after
    // every command for every viewer; a stubbed part still differs somewhere, else its stubs are
    // lifted from it (and from the registry once no part and no fold names them).
    let registry = fs::read_to_string(root().join("docs/stubs.toml")).unwrap();
    for part in PARTS {
        for stub in part.stubs {
            assert!(
                registry.contains(&format!("\"{stub}\"")),
                "{}: {stub} is not in docs/stubs.toml",
                part.name
            );
        }
        let at = differences.get(part.name);
        match (part.stubs, at) {
            ([], Some(at)) => panic!(
                "{}: the fold differs from `observe` in {} viewer-commands, first {}",
                part.name,
                at.count,
                at.first.as_deref().unwrap_or_default()
            ),
            ([_, ..], None) => panic!(
                "{}: the fold equals `observe` everywhere now: lift {:?} from it",
                part.name, part.stubs
            ),
            _ => {}
        }
    }
}

/// A hand-built view (`super::game::every_game_part`) with its towns numbered 0 to 3.
fn view() -> GameObservation {
    let o = super::game::every_game_part(None, h3_game::MonthKind::Normal);
    let mut view = crate::map::game::observation(&o);
    for (id, town) in (0..).zip(&mut view.towns) {
        town.town = id;
    }
    let owned = |town: &&Town| town.owner == Some(view.viewer);
    view.town_list = (view.towns.iter().filter(owned)).map(|t| t.town).collect();
    view
}

/// Folds `events` in order.
fn fold(view: &mut GameObservation, events: &[GameEvent]) {
    for event in events {
        view.fold(event);
    }
}

/// A tile of the map at `x`, `y` on the surface.
const fn at(x: u16, y: u16) -> Pos {
    Pos { x, y, level: 0 }
}

/// A seen tile of the hand-built map with these flags.
const fn seen(blocked: bool, visitable: bool) -> Tile {
    Tile::Seen {
        terrain: 2,
        road: Some(1),
        river: Some(3),
        blocked,
        visitable,
        no_native: true,
        winds: false,
        hole: true,
    }
}

/// An object of no kind but its type, anchor and masks.
const fn object(object_type: u16, anchor: Pos, blocked: u64, visitable: u64) -> Object {
    Object {
        object_type,
        anchor,
        blocked: WireU64(blocked),
        visitable: WireU64(visitable),
        drawn: WireU64(0),
        monster: None,
        owner: None,
        production: None,
        guards: None,
        visited: false,
        boat_tile: None,
        artifact: None,
        town: None,
    }
}

/// A stack of creature 30.
const fn stack(slot: u8, count: u32) -> ArmyStack {
    ArmyStack {
        slot,
        creature: 30,
        count,
    }
}

/// An adventure event.
const fn adventure(event: AdventureEvent) -> GameEvent {
    GameEvent::Adventure { event }
}

#[test]
fn the_fold_keeps_the_calendar_the_turns_and_the_treasury() {
    let mut v = view();
    fold(
        &mut v,
        &[
            GameEvent::TurnEnded { player: 1 },
            GameEvent::TurnEnded { player: 9 },
            GameEvent::DayStarted { day: 31 },
            GameEvent::WeekStarted {
                week: 5,
                kind: Week::Of {
                    creatures: vec![Some(42), Some(43)],
                    bonus: 15,
                },
                name: None,
            },
            GameEvent::MonthStarted {
                month: 2,
                kind: Month::Plague {},
                name: None,
            },
            GameEvent::TurnStarted { player: 0 },
            GameEvent::TurnStarted { player: 1 },
            GameEvent::TurnStarted { player: 1 },
            GameEvent::TimedEventFired {
                player: 0,
                event: 4,
                text: None,
            },
            GameEvent::ResourceGained {
                player: 1,
                resource: 6,
                amount: 100,
            },
            GameEvent::ResourceGained {
                player: 1,
                resource: 9,
                amount: 100,
            },
            GameEvent::ResourceLost {
                player: 1,
                resource: 0,
                amount: 30,
            },
            GameEvent::ResourcePaid {
                player: 1,
                resource: 1,
                amount: 2,
            },
            GameEvent::ResourcePaid {
                player: 1,
                resource: 9,
                amount: 2,
            },
        ],
    );
    assert_eq!((v.day, v.month), (31, Month::Plague {}));
    let deity = Week::Of {
        creatures: vec![Some(42), Some(43)],
        bonus: 15,
    };
    assert_eq!(v.week, deity);
    let acting: Vec<bool> = v.players.iter().map(|p| p.acting).collect();
    assert_eq!(acting, [true, true]);
    assert_eq!(v.turn_group, [0, 1]);
    assert_eq!(v.events_today, [4]);
    assert_eq!(v.treasury, [0, 3, 10, 5, 5, 5, 7600]);
}

/// The host's hand-over (E10 T6a, v94, GAM-END-008): the player a computer from then, nothing
/// else changed; a player out of the view's changes nothing (E10 T7: CI's coverage of the fold).
#[test]
fn the_fold_keeps_a_hand_over() {
    let mut v = view();
    assert!(v.players[1].human);
    let before = v.clone();
    fold(&mut v, &[GameEvent::PlayerHandedOver { player: 9 }]);
    assert_eq!(v, before);
    fold(&mut v, &[GameEvent::PlayerHandedOver { player: 1 }]);
    let mut handed = before;
    handed.players[1].human = false;
    assert_eq!(v, handed);
}

/// The host's take-over (E12 T9b, v124, GAM-END-009), the hand-over's reverse: the player a human
/// from then, nothing else changed; a player out of the view's changes nothing.
#[test]
fn the_fold_keeps_a_take_over() {
    let mut v = view();
    fold(&mut v, &[GameEvent::PlayerHandedOver { player: 1 }]);
    assert!(!v.players[1].human);
    let before = v.clone();
    fold(&mut v, &[GameEvent::PlayerTakenOver { player: 9 }]);
    assert_eq!(v, before);
    fold(&mut v, &[GameEvent::PlayerTakenOver { player: 1 }]);
    let mut taken = before;
    taken.players[1].human = true;
    assert_eq!(v, taken);
    assert_eq!(v, view());
}

/// The viewer's Quick Combat (E24 M8 T6c, v148, GAM-BAT-017): its `QuickCombatSet` sets the view's
/// setting, on and off, nothing else changed.
#[test]
fn the_fold_keeps_the_viewers_quick_combat() {
    let mut v = view();
    v.quick_combat = false;
    let before = v.clone();
    let set = |on| GameEvent::QuickCombatSet { player: 1, on };
    fold(&mut v, &[set(true)]);
    let mut on = before.clone();
    on.quick_combat = true;
    assert_eq!(v, on);
    fold(&mut v, &[set(false)]);
    assert_eq!(v, before);
}

/// The game's end (E10 T4, v92): the viewer's days without a town (GAM-END-002) set by
/// `LastTownLost` and `DaysLeft`, counted down at its turn's end and ended by its capture of a
/// town; a defeat (GAM-END-003) at the fold's day, after which its turn's end counts nothing down;
/// an ownable freed, its map garrison's view too; the result (GAM-END-007), which ends the turns
/// and drops the decisions.
#[test]
fn the_fold_keeps_the_days_the_defeats_and_the_result() {
    // The hand-built view: player 1's, acting alone in its group, on day 30.
    let mut v = view();
    v.days_without_town = None;
    v.result = None;
    assert_eq!((v.viewer, v.day, &v.turn_group), (1, 30, &vec![1]));
    // Lost in its own turn: 7, 6 after its turn's end; another's turn end counts nothing down.
    let days = |v: &mut GameObservation, events: &[GameEvent]| {
        fold(v, events);
        v.days_without_town
    };
    assert_eq!(
        days(&mut v, &[GameEvent::LastTownLost { player: 1 }]),
        Some(7)
    );
    let ended = [GameEvent::TurnEnded { player: 1 }];
    assert_eq!(days(&mut v, &ended), Some(6));
    let other = [
        GameEvent::TurnStarted { player: 0 },
        GameEvent::TurnEnded { player: 0 },
    ];
    assert_eq!(days(&mut v, &other), Some(6));
    // Its turn start tells its days; at 0 its turn's end leaves them.
    let start = |days| {
        [
            GameEvent::TurnStarted { player: 1 },
            GameEvent::DaysLeft { player: 1, days },
        ]
    };
    assert_eq!(days(&mut v, &start(1)), Some(1));
    assert_eq!(days(&mut v, &ended), Some(0));
    assert_eq!(days(&mut v, &start(0)), Some(0));
    assert_eq!(days(&mut v, &ended), Some(0));
    // The game's first turn end's check (no check before it), told after the viewer ended its
    // turn in its group's running turn: the count-down follows at once.
    v.days_without_town = None;
    assert_eq!(v.turn_group, [1]);
    assert_eq!(
        days(&mut v, &[GameEvent::LastTownLost { player: 1 }]),
        Some(6)
    );
    // Lost in another group's turn: 7, shown at its turn start.
    v.days_without_town = None;
    fold(&mut v, &[GameEvent::TurnStarted { player: 0 }]);
    assert_eq!(
        days(&mut v, &[GameEvent::LastTownLost { player: 1 }]),
        Some(7)
    );
    // Another's capture leaves them; the viewer's own ends them.
    let captured = |owner| {
        adventure(AdventureEvent::TownCaptured {
            town: 1,
            anchor: at(2, 1),
            owner,
        })
    };
    assert_eq!(days(&mut v, &[captured(0)]), Some(7));
    assert_eq!(days(&mut v, &[captured(1)]), None);
    // A defeat at the fold's day, a player out of the view's changing nothing; the defeated
    // viewer's turn's end counts nothing down.
    let next = [
        GameEvent::DayStarted { day: 31 },
        GameEvent::TurnStarted { player: 1 },
    ];
    fold(&mut v, &next);
    v.days_without_town = Some(2);
    let defeated = |player, why| GameEvent::PlayerDefeated { player, why };
    let before = v.clone();
    fold(&mut v, &[defeated(9, DefeatReason::NoHeroNoTown)]);
    assert_eq!(v, before);
    fold(&mut v, &[defeated(1, DefeatReason::DaysOut)]);
    let out = Defeat {
        day: 31,
        why: DefeatReason::DaysOut,
    };
    assert_eq!(v.players[1].defeated, Some(out));
    assert_eq!(days(&mut v, &ended), Some(2));
    assert!(!v.players[1].acting);
    fold(&mut v, &[defeated(0, DefeatReason::NoHeroNoTown)]);
    let gone = Defeat {
        day: 31,
        why: DefeatReason::NoHeroNoTown,
    };
    assert_eq!(v.players[0].defeated, Some(gone));
    // Its ownables freed: a guarded mine with what its owner's team sees of it, a Shipyard and a
    // map garrison (the viewer's, type 33 at (9, 4, 0)): no team's now, their guards' hint kept;
    // one the view does not hold changes nothing.
    let anchor = at(9, 4);
    let hint = |army| Guards {
        creature: Some(8),
        count_word: 2,
        army,
    };
    v.adventure.objects = vec![
        Object {
            owner: Some(1),
            production: Some(Amount {
                resource: 0,
                amount: 2,
            }),
            guards: Some(hint(Some(vec![stack(0, 9)]))),
            ..object(5, at(1, 0), 0, 0)
        },
        Object {
            owner: Some(1),
            boat_tile: Some(at(2, 2)),
            ..object(6, at(2, 0), 0, 0)
        },
        Object {
            owner: Some(1),
            ..object(33, anchor, 0, 0)
        },
    ];
    let freed = |object_type, anchor| {
        adventure(AdventureEvent::ObjectFreed {
            object_type,
            anchor,
        })
    };
    let before = v.clone();
    fold(&mut v, &[freed(5, at(3, 3))]);
    assert_eq!(v, before);
    fold(
        &mut v,
        &[freed(5, at(1, 0)), freed(6, at(2, 0)), freed(33, anchor)],
    );
    let neutral = |o: &Object| (o.owner, o.production, o.boat_tile);
    let objects = &v.adventure.objects;
    assert!(objects.iter().all(|o| neutral(o) == (None, None, None)));
    assert_eq!(objects[0].guards, Some(hint(None)));
    let garrison = v
        .garrisons
        .iter()
        .find(|g| (g.object_type, g.anchor) == (33, anchor));
    assert_eq!(garrison.map(|g| g.owner), Some(None));
    // The result: the turns ended, the decisions and the battle dropped, the group kept.
    v.players.iter_mut().for_each(|p| p.acting = true);
    v.decision = Some(Decision::Meeting { heroes: [4, 7] });
    assert!(v.battle.is_some());
    let group = v.turn_group.clone();
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    let score = Some(Score {
        base: 223,
        total: 178,
    });
    let town = Some(EndTown {
        name: "Dorn".into(),
        listed: None,
    });
    let over = GameEvent::GameOver {
        result,
        score,
        town: town.clone(),
    };
    fold(&mut v, &[over]);
    assert_eq!(
        (v.result, v.score, &v.end_town),
        (Some(result), score, &town)
    );
    assert!(v.players.iter().all(|p| !p.acting));
    assert_eq!(
        (&v.decision, &v.battle, &v.turn_group),
        (&None, &None, &group)
    );
}

#[test]
fn a_marking_obelisk_visit_adds_one_to_the_team_s_count() {
    // E09 T81b1 (v125, TWN-VEW-007): the hand-built view's 2 of 5; a repeat visit leaves the view,
    // a marking one adds one to v and changes nothing else.
    let before = view();
    assert_eq!(
        before.obelisks,
        ObeliskCount {
            visited: 2,
            numbered: 5
        }
    );
    let visit = |first| {
        adventure(AdventureEvent::ObeliskVisited {
            hero: 4,
            object_type: 57,
            anchor: at(3, 4),
            first,
        })
    };
    let mut v = before.clone();
    fold(&mut v, &[visit(false)]);
    assert_eq!(v, before);
    fold(&mut v, &[visit(true), visit(false), visit(true)]);
    let counted = ObeliskCount {
        visited: 4,
        numbered: 5,
    };
    assert_eq!(
        v,
        GameObservation {
            obelisks: counted,
            ..before
        }
    );
}

#[test]
fn a_dig_s_hole_lies_on_its_tile_and_makes_it_a_hole() {
    // E09 T82a (v128, TWN-DIG-001): a dig's Hole an object of its type drawn on its one tile,
    // the tile's hole set where the viewer sees it; a dig without a Hole type changes nothing.
    let mut v = view();
    // (0, 0) hidden, (1, 0) ground, the rest seen without a hole or an object.
    let ground = v.adventure.palette[1];
    let seen = |hole| Tile::Seen {
        terrain: 2,
        road: None,
        river: None,
        blocked: false,
        visitable: false,
        no_native: false,
        winds: false,
        hole,
    };
    let open = seen(false);
    v.adventure.palette = vec![Tile::Hidden {}, ground, open];
    v.adventure.tiles = vec![0, 1, 2, 2, 2, 2];
    v.adventure.objects = Vec::new();
    let tiles = |v: &GameObservation| -> Vec<Tile> {
        (0..6).map(|i| *v.adventure.tile(i).unwrap()).collect()
    };
    let dug = |hole, at| {
        adventure(AdventureEvent::Dug {
            hero: 4,
            hole,
            at,
            found: None,
        })
    };
    let before = v.clone();
    fold(&mut v, &[dug(None, at(1, 1))]);
    assert_eq!(v, before);
    // A Hole on the seen (1, 1) and one on the hidden (0, 0): both objects, in tile order, the
    // seen tile alone a hole.
    fold(&mut v, &[dug(Some(9), at(1, 1)), dug(Some(9), at(0, 0))]);
    let holed = seen(true);
    assert_eq!(
        tiles(&v),
        [Tile::Hidden {}, ground, open, open, holed, open]
    );
    let hole = |anchor| Object {
        drawn: WireU64(1),
        ..object(9, anchor, 0, 0)
    };
    assert_eq!(v.adventure.objects, [hole(at(0, 0)), hole(at(1, 1))]);
}

#[test]
fn the_fold_leaves_the_view_for_messages_and_what_no_event_carries() {
    let before = view();
    let mut v = before.clone();
    let (ty, a) = (7, at(1, 1));
    let unknown = 77;
    fold(
        &mut v,
        &[
            GameEvent::OfferOpened {
                player: 1,
                hero: 4,
                object_type: ty,
                anchor: a,
            },
            GameEvent::OfferRefused {
                player: 1,
                hero: 4,
                object_type: ty,
                anchor: a,
            },
            GameEvent::ChoiceOpened {
                player: 1,
                hero: 4,
                object_type: ty,
                anchor: a,
            },
            GameEvent::UniversityOpened {
                player: 1,
                hero: 4,
                place: UniversitySeen::Object {
                    object: ObjectRef {
                        object_type: ty,
                        anchor: a,
                    },
                },
            },
            GameEvent::MarketOpened {
                player: 1,
                hero: Some(4),
                place: MarketSeen::Object {
                    object: ObjectRef {
                        object_type: ty,
                        anchor: a,
                    },
                },
            },
            GameEvent::AltarOpened {
                player: 1,
                hero: 4,
                object_type: ty,
                anchor: a,
            },
            GameEvent::HillFortOpened {
                player: 1,
                hero: 4,
                object_type: ty,
                anchor: a,
            },
            GameEvent::HireOpened {
                player: 1,
                target: HireTarget::Hero { hero: 4 },
                source: HireSeen::Object {
                    object_type: ty,
                    anchor: a,
                },
            },
            GameEvent::BattleStarted {
                heroes: [Some(4), None],
                tile: a,
                hidden: false,
            },
            GameEvent::Battle {
                event: crate::wire::Event::RoundStarted { round: 2 },
            },
            GameEvent::CreaturesRaised {
                player: 1,
                hero: 4,
                creature: 3,
                count: 2,
            },
            GameEvent::VisitResumed {
                player: 1,
                hero: 4,
                rest: VisitRest::Won,
            },
            GameEvent::GroupLost {
                player: 1,
                hero: 4,
                stack: stack(0, 2),
            },
            GameEvent::DecisionClosed { player: 1 },
            GameEvent::TownBuilt {
                player: 1,
                town: 1,
                building: 4,
                event: None,
            },
            GameEvent::TownEventFired {
                player: 1,
                town: 1,
                event: 0,
                text: Some("A town's event".into()),
            },
            GameEvent::TownCreaturesAdded {
                player: 1,
                town: 1,
                event: 0,
                creature: 3,
                count: 5,
            },
            // E24 M6 T9: an ally's hero's lesson.
            GameEvent::MeetingTaught {
                player: 1,
                hero: 4,
                spell: 5,
            },
            // Heroes without details or own view, an unknown one, a town not in sight.
            GameEvent::HeroChanged {
                player: 1,
                hero: 9,
                change: HeroChange::SetSpellPoints { points: 1 },
            },
            GameEvent::LevelGained {
                player: 1,
                hero: unknown,
                level: 2,
                primary: PrimarySkill::Attack,
                skill: None,
            },
            GameEvent::FormationSet {
                player: 1,
                hero: 9,
                formation: Formation::Loose,
            },
            GameEvent::TacticsSet {
                player: 1,
                hero: unknown,
                on: false,
            },
            GameEvent::StackChanged {
                player: 1,
                at: ArmySlot {
                    army: ArmyRef::Hero { hero: 9 },
                    slot: 0,
                },
                stack: None,
            },
            GameEvent::StackChanged {
                player: 1,
                at: ArmySlot {
                    army: ArmyRef::Group {},
                    slot: 0,
                },
                stack: None,
            },
            GameEvent::StackChanged {
                player: 1,
                at: ArmySlot {
                    army: ArmyRef::Garrison { town: 0 },
                    slot: 0,
                },
                stack: None,
            },
            GameEvent::StackChanged {
                player: 1,
                at: ArmySlot {
                    army: ArmyRef::Garrison { town: 8 },
                    slot: 0,
                },
                stack: None,
            },
            town_changed(8, Some(1)),
            GameEvent::TownStackSeen {
                player: 1,
                town: 8,
                stack: shown(3, Some(5)),
                slot: Some(0),
            },
            GameEvent::TownIncomeSeen {
                player: 1,
                town: 8,
                resource: 6,
                amount: 1000,
            },
            // E09 T39b2: a Den of Thieves' Thieves' Guild is not in the observation.
            GameEvent::ThievesGuildSeen {
                player: 1,
                level: 5,
            },
            GameEvent::GuildPartSeen {
                player: 1,
                part: GuildPart::Place {
                    row: GuildRow::Army,
                    of: 0,
                    place: 1,
                },
            },
            GameEvent::GuildPartSeen {
                player: 1,
                part: GuildPart::Player {
                    of: 1,
                    shown: GuildPlayer {
                        hero: Some(GuildHero {
                            hero: Some(2),
                            hero_type: 4,
                            skills: Some([1, 2, 3, 4]),
                        }),
                        kind: Some(PlayerKind::Warrior),
                        creature: Some(3),
                    },
                },
            },
            adventure(AdventureEvent::TilesRevealed {
                object_type: ty,
                count: 3,
            }),
            adventure(AdventureEvent::CreaturesJoined {
                hero: 4,
                creature: 3,
                count: 2,
            }),
            adventure(AdventureEvent::EventFired {
                hero: 4,
                tile: a,
                text: None,
            }),
            adventure(AdventureEvent::MessageRead {
                hero: 4,
                object_type: ty,
                anchor: a,
                text: Some("A sign's".into()),
            }),
            // E12 T15a (v134).
            adventure(AdventureEvent::QuestShown {
                hero: 4,
                object_type: ty,
                anchor: a,
                shown: QuestText::Progress { missing: 1 },
                text: Some("Its map's".into()),
            }),
            adventure(AdventureEvent::QuestCompleted {
                hero: 4,
                object_type: ty,
                anchor: a,
            }),
            adventure(AdventureEvent::ObjectEmpty {
                object_type: ty,
                anchor: a,
            }),
            adventure(AdventureEvent::ShipyardBlocked {
                object_type: ty,
                anchor: a,
                reason: ShipyardBlock::Taken,
            }),
            adventure(AdventureEvent::NoneToRecruit {
                object_type: ty,
                anchor: a,
                creature: 3,
            }),
            adventure(AdventureEvent::JoinRefused {
                hero: 4,
                creature: 3,
                count: 2,
            }),
            adventure(AdventureEvent::LeadsNowhere {
                hero: 4,
                object_type: ty,
                anchor: a,
            }),
            adventure(AdventureEvent::BoatRemoved {
                hero: 4,
                boat: 1,
                at: a,
            }),
            // A hero coming into sight is not carried (SRV-Q26 (c)).
            adventure(AdventureEvent::HeroStepped {
                hero: unknown,
                from: None,
                to: Some(a),
                points: None,
                unseen: None,
            }),
            // Objects not in sight.
            adventure(AdventureEvent::ObjectRemoved {
                object_type: ty,
                anchor: a,
            }),
            adventure(AdventureEvent::MonsterChanged {
                object_type: ty,
                anchor: a,
                count_word: 1,
            }),
            adventure(AdventureEvent::ObjectFlagged {
                object_type: ty,
                anchor: a,
                owner: 0,
            }),
            adventure(AdventureEvent::GuardsChanged {
                object_type: ty,
                anchor: a,
                creature: None,
                count_word: None,
            }),
            adventure(AdventureEvent::ObjectMarked {
                object_type: ty,
                anchor: a,
            }),
            adventure(AdventureEvent::TownCaptured {
                town: 8,
                anchor: a,
                owner: 0,
            }),
            adventure(AdventureEvent::KeyGained { key: 9 }),
            adventure(AdventureEvent::WhirlpoolLoss {
                hero: 9,
                slot: 0,
                creature: 3,
                count: 1,
            }),
            // A hero the view does not hold as its own (SRV-Q26 (b)).
            adventure(AdventureEvent::MovementChanged {
                hero: 9,
                movement: 100,
                max_movement: 1_500,
                can_move: true,
            }),
            adventure(AdventureEvent::WhirlpoolLoss {
                hero: 4,
                slot: 7,
                creature: 3,
                count: 1,
            }),
        ],
    );
    assert_eq!(v, before);
}

/// A meeting with an ally's hero (E10 T3b1, GAM-TEM-003, v89) folds into the visitor's view as
/// `observe` shows it while it is open: the hero's parts make its details and army, a gift's
/// slot and a change of its details follow, the meeting's close ends the view of them; since v133
/// (E24 M6 T4b3a) its facts the session tells, which the close ends too.
#[test]
fn a_meeting_s_ally_hero_folds_its_parts_until_the_meeting_closes() {
    use alloc::sync::Arc;
    use h3_kernel::handle::Handle;

    let mut v = view();
    // Hero 9 (type 70) is not the viewer's: no details, its quick view without an army (an
    // enemy's in `every_game_part`; since v146 the meeting's army is the quick view's).
    let at = v.heroes.iter().position(|info| info.id == 9).unwrap();
    let held = |info: &HeroInfo| info.quick.as_ref().map(|quick| quick.army.clone());
    assert_eq!(
        (&v.heroes[at].details, held(&v.heroes[at])),
        (&None, Some(None))
    );
    let details = h3_heroes::HeroDetails {
        hero_type: Handle::from_raw(70),
        level: 3,
        experience: 1200,
        offered: h3_heroes::OfferLevels {
            wisdom: 2,
            school: 3,
        },
        primary: [1, 2, 1, 1],
        skills: vec![(Handle::from_raw(7), 1)],
        worn: vec![None, Some(Handle::from_raw(40).into()), None],
        backpack: vec![Handle::from_raw(55).into(), Handle::from_raw(56).into()],
        spells: vec![Handle::from_raw(10)],
        mana: 8,
    };
    let army = vec![h3_contracts::ArmyStack {
        slot: 1,
        creature: Handle::from_raw(5),
        count: 4,
    }];
    let viewer = PlayerId::new(1);
    let (hero, heroes) = (HeroId::new(9), [HeroId::new(4), HeroId::new(9)]);
    let told: Vec<h3_game::GameEvent> = core::iter::once(h3_game::GameEvent::MeetingOpened {
        player: viewer,
        heroes,
    })
    .chain(h3_game::MeetingPart::of(&army, &details).map(|part| {
        h3_game::GameEvent::MeetingPartSeen {
            player: viewer,
            hero,
            part,
        }
    }))
    .collect();
    fold(&mut v, &events(&told, Viewer::Player(viewer)));
    // As `observe` shows it: the engine's view with hero 9's details and army, on the wire.
    let mut shown = super::game::every_game_part(None, h3_game::MonthKind::Normal);
    let info = shown
        .heroes
        .iter_mut()
        .find(|info| info.id == hero)
        .unwrap();
    info.details = Some(Arc::new(details));
    info.quick.as_mut().unwrap().army = Some(army);
    let expected = crate::map::game::observation(&shown).heroes[at].clone();
    assert_eq!(v.heroes[at], expected);
    assert_eq!(v.decision, Some(Decision::Meeting { heroes: [4, 9] }));
    // A gift's slot, a change of its details.
    let stack = ArmyStack {
        slot: 2,
        creature: 6,
        count: 3,
    };
    fold(
        &mut v,
        &[
            GameEvent::StackChanged {
                player: 1,
                at: ArmySlot {
                    army: ArmyRef::Hero { hero: 9 },
                    slot: 2,
                },
                stack: Some(stack),
            },
            GameEvent::HeroChanged {
                player: 1,
                hero: 9,
                change: HeroChange::LearnSpell { spell: 12 },
            },
        ],
    );
    let met = &v.heroes[at];
    assert_eq!(held(met).flatten().unwrap().last(), Some(&stack));
    assert_eq!(met.details.as_ref().unwrap().spells, [10, 12]);
    // Its facts as the session tells them (v133).
    let facts = HeroFacts {
        primary: [1, 2, 1, 1],
        morale: 1,
        luck: 0,
        mana_max: 10,
        morale_luck: Vec::new(),
        alliance: false,
        stacks: Vec::new(),
    };
    v.facts_told(&met_told(Some(&(9, facts.clone()))));
    assert_eq!(v.heroes[at].facts, Some(facts));
    // A stray part for a hero the viewer does not see changes nothing.
    let before = v.clone();
    fold(
        &mut v,
        &[GameEvent::MeetingPartSeen {
            player: 1,
            hero: 77,
            part: MeetingPart::Spell { spell: 3 },
        }],
    );
    assert_eq!(v, before);
    // The game's end drops the met hero's details as the close does (E16 M7 T1, the review).
    let mut ended = v.clone();
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    fold(
        &mut ended,
        &[GameEvent::GameOver {
            result,
            score: None,
            town: None,
        }],
    );
    assert_eq!((&ended.heroes[at].details, &ended.decision), (&None, &None));
    assert_eq!(ended.heroes[at].facts, None);
    assert!(held(&ended.heroes[at]).flatten().is_some());
    // Closed: no details; its army stays, an ally's (v91, GAM-TEM-004; since v146 in its quick
    // view); the viewer's own hero keeps its details.
    fold(&mut v, &[GameEvent::DecisionClosed { player: 1 }]);
    let shown = held(&v.heroes[at]).flatten();
    assert_eq!(
        (&v.heroes[at].details, shown.as_deref().map(<[_]>::len)),
        (&None, Some(2))
    );
    assert_eq!(v.heroes[at].facts, None);
    assert!(v.decision.is_none());
    assert!(
        v.heroes
            .iter()
            .any(|info| info.id == 4 && info.details.is_some())
    );
    // An own heroes' meeting's close drops no details.
    let before = v.clone();
    v.decision = Some(Decision::Meeting { heroes: [4, 4] });
    fold(&mut v, &[GameEvent::DecisionClosed { player: 1 }]);
    assert_eq!(v, before);
}

/// Another player's hero's quick view (E12 T32, ADV-INF-007, v146) folds as `observe` shows it: its
/// head replaces the view, each stack follows, with its slot into the army by slot for the team
/// (GAM-TEM-004, E10 T3b2's `HeroStackSeen` replaced); a hero the viewer does not see, or one
/// without a quick view (its own), changes nothing.
#[test]
fn another_player_s_hero_s_quick_view_folds_head_then_stacks() {
    let mut v = view();
    let at = v.heroes.iter().position(|info| info.id == 9).unwrap();
    let stack = |count_word, count| GarrisonStack {
        creature: 5,
        count_word: Some(count_word),
        count,
    };
    let head = |level, facts, slots| GameEvent::HeroGlanced {
        player: 1,
        hero: 9,
        level,
        facts,
        slots,
    };
    let glanced = |stack, slot| GameEvent::HeroStackGlanced {
        player: 1,
        hero: 9,
        stack,
        slot,
    };
    let facts = QuickFacts {
        primary: [2, 2, 1, 3],
        mana: 12,
        morale: 1,
        luck: -1,
    };
    // The team's view: level 2, its facts, two stacks with their slots and counts.
    fold(
        &mut v,
        &[
            head(2, Some(facts), true),
            glanced(stack(1, Some(5)), Some(1)),
            glanced(stack(3, Some(25)), Some(4)),
        ],
    );
    let army = |slot, count| ArmyStack {
        slot,
        creature: 5,
        count,
    };
    let team = HeroQuickView {
        level: 2,
        stacks: vec![stack(1, Some(5)), stack(3, Some(25))],
        facts: Some(facts),
        army: Some(vec![army(1, 5), army(4, 25)]),
    };
    assert_eq!(v.heroes[at].quick.as_ref(), Some(&team));
    // An enemy's: level 1, the words alone, the view replaced whole.
    fold(
        &mut v,
        &[head(1, None, false), glanced(stack(0, None), None)],
    );
    let enemy = HeroQuickView {
        level: 1,
        stacks: vec![stack(0, None)],
        facts: None,
        army: None,
    };
    assert_eq!(v.heroes[at].quick.as_ref(), Some(&enemy));
    // As the engine's events map and fold, to their viewer alone.
    let told = [
        h3_game::GameEvent::HeroGlanced {
            player: PlayerId::new(1),
            hero: HeroId::new(9),
            level: 2,
            facts: None,
            slots: true,
        },
        h3_game::GameEvent::HeroStackGlanced {
            player: PlayerId::new(1),
            hero: HeroId::new(9),
            stack: h3_game::GarrisonStackView {
                creature: h3_kernel::handle::Handle::from_raw(5),
                count_word: Some(1),
                count: Some(7),
            },
            slot: Some(0),
        },
    ];
    fold(&mut v, &events(&told, Viewer::Player(PlayerId::new(1))));
    let quick = v.heroes[at].quick.as_ref().unwrap();
    assert_eq!(
        (quick.level, quick.army.as_deref()),
        (2, Some(&[army(0, 7)][..]))
    );
    assert_eq!(events(&told, Viewer::Player(PlayerId::new(0))), []);
    // A hero the viewer does not see, and its own hero 4 without a quick view: nothing.
    let before = v.clone();
    let unseen = [
        GameEvent::HeroGlanced {
            player: 1,
            hero: 77,
            level: 1,
            facts: None,
            slots: false,
        },
        GameEvent::HeroStackGlanced {
            player: 1,
            hero: 77,
            stack: stack(0, None),
            slot: None,
        },
        GameEvent::HeroStackGlanced {
            player: 1,
            hero: 4,
            stack: stack(0, None),
            slot: None,
        },
    ];
    fold(&mut v, &unseen);
    assert_eq!(v, before);
}

#[test]
fn the_fold_opens_and_closes_the_decisions_whose_events_hold_their_view() {
    let mut v = view();
    let group = |slot| ArmySlot {
        army: ArmyRef::Group {},
        slot,
    };
    fold(
        &mut v,
        &[GameEvent::MeetingOpened {
            player: 1,
            heroes: [4, 5],
        }],
    );
    assert_eq!(v.decision, Some(Decision::Meeting { heroes: [4, 5] }));
    // F5 (v112): a walk in progress, its hero alone, closed after its last step or its stop.
    fold(&mut v, &[GameEvent::DecisionClosed { player: 1 }]);
    fold(&mut v, &[GameEvent::WalkOpened { player: 1, hero: 4 }]);
    assert_eq!(v.decision, Some(Decision::Walk { hero: 4 }));
    fold(&mut v, &[GameEvent::DecisionClosed { player: 1 }]);
    assert_eq!(v.decision, None);
    fold(
        &mut v,
        &[GameEvent::MeetingOpened {
            player: 1,
            heroes: [4, 5],
        }],
    );
    fold(
        &mut v,
        &[GameEvent::OfferAnswered {
            player: 1,
            object_type: 7,
            anchor: at(1, 1),
            accepted: true,
        }],
    );
    assert_eq!(v.decision, None);
    let level_up = LevelUp {
        hero: 4,
        level: 7,
        primary: PrimarySkill::Power,
        offers: [7, 99],
        levels: [3, 1],
    };
    fold(
        &mut v,
        &[
            GameEvent::LevelUpOpened {
                player: 1,
                hero: 4,
                level: 7,
                primary: PrimarySkill::Power,
                offers: [7, 99],
                levels: [3, 1],
            },
            // Another hero's level: the dialog stays open.
            GameEvent::LevelGained {
                player: 1,
                hero: 9,
                level: 3,
                primary: PrimarySkill::Attack,
                skill: None,
            },
        ],
    );
    assert_eq!(v.decision, Some(Decision::LevelUp { level_up }));
    let gained = |level, primary, skill| GameEvent::LevelGained {
        player: 1,
        hero: 4,
        level,
        primary,
        skill,
    };
    fold(
        &mut v,
        &[
            gained(7, PrimarySkill::Power, Some(7)),
            gained(8, PrimarySkill::Attack, Some(99)),
            gained(9, PrimarySkill::Defense, None),
            gained(10, PrimarySkill::Knowledge, None),
        ],
    );
    assert_eq!(v.decision, None);
    let details = v.heroes[0].details.clone().unwrap();
    assert_eq!((details.level, details.primary), (10, [3, 2, 4, 5]));
    let skills: Vec<(u16, u8)> = details.skills.iter().map(|s| (s.skill, s.level)).collect();
    assert_eq!(skills, [(7, 3), (21, 1), (99, 1)]);
    // An army dialog: its stacks by slot, the group managed, a second hero's opening anew.
    fold(
        &mut v,
        &[
            GameEvent::ArmyDialogOpened {
                player: 1,
                hero: 4,
                stack: stack(3, 5),
            },
            GameEvent::ArmyDialogOpened {
                player: 1,
                hero: 4,
                stack: stack(1, 2),
            },
            GameEvent::StackChanged {
                player: 1,
                at: group(0),
                stack: Some(stack(9, 4)),
            },
            GameEvent::StackChanged {
                player: 1,
                at: group(3),
                stack: None,
            },
        ],
    );
    let dialog = |hero, group| {
        Some(Decision::ArmyDialog {
            hero,
            group,
            mine: None,
        })
    };
    assert_eq!(v.decision, dialog(4, vec![stack(0, 4), stack(1, 2)]));
    fold(
        &mut v,
        &[GameEvent::ArmyDialogOpened {
            player: 1,
            hero: 5,
            stack: stack(0, 1),
        }],
    );
    assert_eq!(v.decision, dialog(5, vec![stack(0, 1)]));
    fold(&mut v, &[GameEvent::DecisionClosed { player: 1 }]);
    assert_eq!(v.decision, None);
    // Leave Guards dialogs: a mine with guards, one without, one left without, one not in
    // sight.
    let guarded = Object {
        guards: Some(Guards {
            creature: Some(30),
            count_word: 1,
            army: Some(vec![stack(0, 9)]),
        }),
        ..object(60, at(2, 0), 0, 0)
    };
    v.adventure.objects = vec![
        guarded,
        object(61, at(1, 0), 0, 0),
        object(63, at(0, 0), 0, 0),
    ];
    let leave = |object_type, anchor| GameEvent::LeaveGuardsOpened {
        player: 1,
        hero: 4,
        object_type,
        anchor,
    };
    fold(&mut v, &[leave(60, at(2, 0))]);
    let mine = ObjectRef {
        object_type: 60,
        anchor: at(2, 0),
    };
    assert_eq!(
        v.decision,
        Some(Decision::ArmyDialog {
            hero: 4,
            group: Vec::new(),
            mine: Some(mine),
        })
    );
    fold(
        &mut v,
        &[
            GameEvent::ArmyDialogOpened {
                player: 1,
                hero: 4,
                stack: stack(0, 9),
            },
            GameEvent::StackChanged {
                player: 1,
                at: group(0),
                stack: None,
            },
            GameEvent::DecisionClosed { player: 1 },
            leave(61, at(1, 0)),
            GameEvent::StackChanged {
                player: 1,
                at: group(2),
                stack: Some(stack(2, 5)),
            },
            GameEvent::DecisionClosed { player: 1 },
            leave(63, at(0, 0)),
            GameEvent::DecisionClosed { player: 1 },
            leave(62, at(0, 0)),
            GameEvent::DecisionClosed { player: 1 },
        ],
    );
    assert_eq!(v.decision, None);
    let guards: Vec<Option<Guards>> = v
        .adventure
        .objects
        .iter()
        .map(|o| o.guards.clone())
        .collect();
    let left = |creature, count_word, army| {
        Some(Guards {
            creature,
            count_word,
            army: Some(army),
        })
    };
    assert_eq!(
        guards,
        [
            left(Some(30), 1, Vec::new()),
            left(None, 0, vec![stack(2, 5)]),
            None
        ]
    );
    // E08 T114a2: a map garrison's exchange opens empty, its stacks told after it and by its
    // commands (one told with no exchange open changes nothing), and closes leaving nothing behind.
    let garrison = |slot| ArmySlot {
        army: ArmyRef::MapGarrison {},
        slot,
    };
    fold(
        &mut v,
        &[
            GameEvent::StackChanged {
                player: 1,
                at: garrison(1),
                stack: Some(stack(1, 2)),
            },
            GameEvent::ExchangeOpened {
                player: 1,
                hero: 4,
                object_type: 33,
                anchor: at(1, 0),
                removable: false,
            },
            GameEvent::StackChanged {
                player: 1,
                at: garrison(3),
                stack: Some(stack(3, 8)),
            },
            GameEvent::StackChanged {
                player: 1,
                at: garrison(0),
                stack: Some(stack(0, 2)),
            },
        ],
    );
    assert_eq!(
        v.decision,
        Some(Decision::Exchange {
            hero: 4,
            object: ObjectRef {
                object_type: 33,
                anchor: at(1, 0),
            },
            removable: false,
            army: vec![stack(0, 2), stack(3, 8)],
        })
    );
    fold(&mut v, &[GameEvent::DecisionClosed { player: 1 }]);
    assert_eq!(v.decision, None);
    // A battle ends with its result; its snapshot is the session's.
    assert!(v.battle.is_some());
    fold(
        &mut v,
        &[GameEvent::BattleEnded {
            heroes: [Some(4), None],
            result: crate::wire::Outcome::Draw {},
        }],
    );
    assert_eq!(v.battle, None);
}

#[test]
fn the_fold_applies_a_heros_changes() {
    let mut v = view();
    let artifact = |artifact| Artifact {
        artifact,
        spell: None,
    };
    let change = |change| GameEvent::HeroChanged {
        player: 1,
        hero: 4,
        change,
    };
    let worn = |position| ArtifactPlace::Worn { position };
    let carried = |index| ArtifactPlace::Backpack { index };
    let offered = OfferLevels {
        wisdom: 7,
        school: 7,
    };
    fold(
        &mut v,
        &[
            change(HeroChange::GainExperience { amount: 500 }),
            change(HeroChange::SetSpellPoints { points: 12 }),
            // Where it lands is the rules' (SRV-Q27 (2)).
            change(HeroChange::AddArtifact {
                artifact: artifact(70),
            }),
            change(HeroChange::RemoveArtifact { place: worn(1) }),
            change(HeroChange::RemoveArtifact { place: worn(9) }),
            change(HeroChange::RemoveArtifact { place: carried(0) }),
            change(HeroChange::RemoveArtifact { place: carried(3) }),
            change(HeroChange::PlaceArtifact {
                artifact: artifact(60),
                at: worn(0),
            }),
            change(HeroChange::PlaceArtifact {
                artifact: artifact(61),
                at: worn(9),
            }),
            change(HeroChange::PlaceArtifact {
                artifact: artifact(62),
                at: carried(5),
            }),
            change(HeroChange::PlaceArtifact {
                artifact: artifact(63),
                at: carried(0),
            }),
            change(HeroChange::LearnSpell { spell: 20 }),
            change(HeroChange::GainLevel {
                primary: PrimarySkill::Defense,
                learned: Some(21),
                offered,
            }),
            change(HeroChange::GainLevel {
                primary: PrimarySkill::Attack,
                learned: Some(30),
                offered,
            }),
            change(HeroChange::GainPrimary {
                primary: [1, 0, 0, 252],
            }),
            change(HeroChange::RaiseSkill { skill: 7, level: 1 }),
            change(HeroChange::RaiseSkill { skill: 7, level: 3 }),
            change(HeroChange::RaiseSkill {
                skill: 40,
                level: 2,
            }),
        ],
    );
    let d = v.heroes[0].details.clone().unwrap();
    assert_eq!((d.level, d.experience, d.mana), (8, 5000, 12));
    assert_eq!((d.offered, d.primary), (offered, [4, 2, 3, 255]));
    let skills: Vec<(u16, u8)> = d.skills.iter().map(|s| (s.skill, s.level)).collect();
    assert_eq!(skills, [(7, 3), (21, 2), (30, 1), (40, 2)]);
    let scroll = Artifact {
        artifact: 1,
        spell: Some(15),
    };
    assert_eq!(d.worn, [Some(artifact(60)), None, Some(scroll)]);
    assert_eq!(d.backpack, [artifact(63), artifact(62)]);
    assert_eq!(d.spells, [10, 12, 20]);
}

#[test]
fn the_fold_keeps_the_own_heroes_battle_bonuses_and_timed_marks() {
    // E08 T115a (v57): hero 4's own view holds −3 morale and +2 luck, the once-marks 0 (−3
    // morale) and 13, the timed marks 48 and 94 (`every_game_part`'s).
    let mut v = view();
    let hero = 4;
    let bonus = |mark, morale, luck| VisitBonus { mark, morale, luck };
    let once = |b, held| {
        adventure(AdventureEvent::OnceMarkChanged {
            hero,
            bonus: b,
            held,
        })
    };
    let timed = |object_type, held| {
        adventure(AdventureEvent::TimedMarkChanged {
            hero,
            object_type,
            held,
        })
    };
    let own = |v: &GameObservation| {
        let seen = v.adventure.heroes.iter().find(|h| h.id == hero).unwrap();
        seen.own.clone().unwrap()
    };
    assert_eq!(own(&v).bonuses.once, [bonus(0, -3, 0), bonus(13, 0, 0)]);
    fold(
        &mut v,
        &[
            once(bonus(0, -3, 0), false),
            timed(48, false),
            adventure(AdventureEvent::BonusChanged {
                hero,
                morale: 1,
                luck: 0,
            }),
            once(bonus(2, 1, 0), true),
            // Held already, or not held: nothing.
            once(bonus(13, 0, 0), true),
            once(bonus(5, 0, 3), false),
            timed(49, true),
            timed(94, true),
            timed(50, false),
            // A hero the view does not hold as its own.
            adventure(AdventureEvent::BonusChanged {
                hero: 9,
                morale: 5,
                luck: 5,
            }),
            adventure(AdventureEvent::OnceMarkChanged {
                hero: 9,
                bonus: bonus(1, 0, 1),
                held: true,
            }),
            adventure(AdventureEvent::TimedMarkChanged {
                hero: 9,
                object_type: 1,
                held: true,
            }),
        ],
    );
    let own = own(&v);
    assert_eq!(
        own.bonuses,
        Bonuses {
            morale: 1,
            luck: 0,
            once: vec![bonus(2, 1, 0), bonus(13, 0, 0)],
        }
    );
    assert_eq!(own.timed, [49, 94]);
}

#[test]
fn the_fold_keeps_the_own_heroes_day_spells() {
    // E08 T142a (v82): hero 4's own view holds Fly at Expert and a door cast
    // (`every_game_part`'s); a cast's own event changes nothing, the command's
    // `DaySpellsChanged` sets them; another hero's change nothing.
    let mut v = view();
    let hero = 4;
    let own = |v: &GameObservation| {
        let seen = v.adventure.heroes.iter().find(|h| h.id == hero).unwrap();
        seen.own.clone().unwrap().spells
    };
    let held = DaySpells {
        fly: Some(3),
        water_walk: None,
        doors: 1,
        visions: None,
        disguise: Some(2),
    };
    assert_eq!(own(&v), held);
    let before = v.clone();
    fold(
        &mut v,
        &[
            GameEvent::SpellCast {
                player: 1,
                hero,
                spell: 7,
                mastery: 2,
                cost: 8,
            },
            adventure(AdventureEvent::DaySpellsChanged {
                hero: 9,
                spells: DaySpells::default(),
            }),
        ],
    );
    assert_eq!(v, before);
    // E12 T28b (v142): the Visions and Disguise levels folded as Fly's.
    let now = DaySpells {
        water_walk: Some(2),
        visions: Some(0),
        disguise: Some(1),
        ..held
    };
    fold(
        &mut v,
        &[adventure(AdventureEvent::DaySpellsChanged {
            hero,
            spells: now,
        })],
    );
    assert_eq!(own(&v), now);
}

#[test]
fn the_fold_keeps_the_own_heroes_armies_and_the_towns() {
    let mut v = view();
    let slot = |army, slot| ArmySlot { army, slot };
    let hero = ArmyRef::Hero { hero: 4 };
    let garrison = ArmyRef::Garrison { town: 1 };
    let changed = |at, stack| GameEvent::StackChanged {
        player: 1,
        at,
        stack,
    };
    let loss = |count| {
        adventure(AdventureEvent::WhirlpoolLoss {
            hero: 4,
            slot: 2,
            creature: 12,
            count,
        })
    };
    fold(
        &mut v,
        &[
            GameEvent::FormationSet {
                player: 1,
                hero: 4,
                formation: Formation::Loose,
            },
            GameEvent::TacticsSet {
                player: 1,
                hero: 4,
                on: true,
            },
            changed(slot(hero, 1), None),
            changed(slot(hero, 5), Some(stack(9, 3))),
            changed(slot(hero, 0), Some(stack(0, 2))),
            loss(5),
        ],
    );
    let own = v.adventure.heroes[0].own.clone().unwrap();
    assert_eq!((own.formation, own.tactics), (Formation::Loose, true));
    let wounded = ArmyStack {
        slot: 2,
        creature: 12,
        count: 6,
    };
    assert_eq!(own.army, [stack(0, 2), wounded, stack(5, 3)]);
    fold(
        &mut v,
        &[
            loss(6),
            changed(slot(garrison, 0), None),
            changed(slot(garrison, 3), Some(stack(3, 8))),
        ],
    );
    let own = v.adventure.heroes[0].own.clone().unwrap();
    assert_eq!(own.army, [stack(0, 2), stack(5, 3)]);
    assert_eq!(v.towns[1].garrison.army, Some(vec![stack(3, 8)]));
    // E24 M8 T3d (v129): an army the session told replaces the own hero's whole; one of a hero
    // the view does not hold as its own changes nothing.
    let before = v.clone();
    v.armies_told(&[ArmyTold {
        hero: 9,
        army: vec![stack(1, 1)],
    }]);
    assert_eq!(v, before);
    v.armies_told(&[ArmyTold {
        hero: 4,
        army: vec![stack(6, 40)],
    }]);
    let own = v.adventure.heroes[0].own.clone().unwrap();
    assert_eq!(own.army, [stack(6, 40)]);
}

#[test]
fn the_fold_takes_an_own_hero_s_details_whole() {
    // E24 M8 T3e1 (v130): details the session told replace the hero's whole, given to a hero the
    // view holds without them too; one of a hero the view does not hold changes nothing.
    let mut v = view();
    let told = |hero, mana| DetailsTold {
        hero,
        details: HeroDetails {
            hero_type: 7,
            level: 5,
            experience: 4000,
            offered: OfferLevels {
                wisdom: 4,
                school: 5,
            },
            primary: [2, 2, 1, 1],
            skills: vec![SkillLevel { skill: 5, level: 1 }],
            worn: vec![
                None,
                Some(Artifact {
                    artifact: 9,
                    spell: None,
                }),
            ],
            backpack: vec![],
            spells: vec![],
            mana,
        },
    };
    let before = v.clone();
    v.details_told(&[told(999, 1)]);
    assert_eq!(v, before);
    let held = v.heroes.iter().position(|h| h.details.is_some()).unwrap();
    let hero = v.heroes[held].id;
    v.details_told(&[told(hero, 12)]);
    assert_eq!(v.heroes[held].details, Some(told(hero, 12).details));
    let bare = v.heroes.iter().position(|h| h.details.is_none()).unwrap();
    let hero = v.heroes[bare].id;
    v.details_told(&[told(hero, 3)]);
    assert_eq!(v.heroes[bare].details, Some(told(hero, 3).details));
}

#[test]
fn the_fold_takes_the_quest_log_whole() {
    // E12 T17 (v136, ADV-QST-011): the log the session told replaces the view's whole, an empty
    // one too (another player's completion, told by no event); a quest's events change nothing.
    let mut v = view();
    let log = crate::map::game::observation(&super::game::every_game_part(
        None,
        h3_game::MonthKind::Normal,
    ))
    .quests;
    assert!(log.len() > 2);
    v.quests_told(&log[1..]);
    assert_eq!(v.quests, log[1..]);
    v.quests_told(&log[..1]);
    assert_eq!(v.quests, log[..1]);
    let before = v.clone();
    let QuestLogEntry {
        object_type,
        anchor,
        ..
    } = log[0].clone();
    v.fold(&adventure(AdventureEvent::QuestCompleted {
        hero: 4,
        object_type,
        anchor,
    }));
    assert_eq!(v, before);
    v.quests_told(&[]);
    assert_eq!(v.quests, []);
}

#[test]
fn the_fold_keeps_the_bonus_visitables_army_changes_and_the_kind_marks() {
    // E08 T115b (v61): the Sirens' loss as the Whirlpool's, the Stables' upgrade of a slot's
    // creature, the team's kind marks in type order; another player's hero and a held mark
    // change nothing; a visit that gave nothing is a message.
    let mut v = view();
    let before = v.adventure.heroes[0].own.clone().unwrap().army;
    let i = before.iter().position(|stack| stack.count > 1).unwrap();
    let at = before[i].slot;
    let kinds = v.adventure.kinds.clone();
    fold(
        &mut v,
        &[
            adventure(AdventureEvent::SirensLoss {
                hero: 4,
                slot: at,
                creature: before[i].creature,
                count: 1,
            }),
            adventure(AdventureEvent::CreaturesUpgraded {
                hero: 4,
                slot: at,
                from: before[i].creature,
                to: 77,
            }),
            adventure(AdventureEvent::CreaturesUpgraded {
                hero: 9,
                slot: at,
                from: 1,
                to: 2,
            }),
            adventure(AdventureEvent::KindKnown { object_type: 3 }),
            adventure(AdventureEvent::KindKnown { object_type: 50 }),
            adventure(AdventureEvent::KindKnown { object_type: 3 }),
            adventure(AdventureEvent::NothingGained {
                hero: 4,
                object_type: 3,
                anchor: Pos {
                    x: 1,
                    y: 1,
                    level: 0,
                },
                why: NothingWhy::Full,
            }),
        ],
    );
    let mut expected_army = before.clone();
    expected_army[i] = ArmyStack {
        slot: at,
        creature: 77,
        count: before[i].count - 1,
    };
    assert_eq!(
        v.adventure.heroes[0].own.clone().unwrap().army,
        expected_army
    );
    let mut expected = kinds;
    for ty in [3, 50] {
        if let Err(i) = expected.binary_search(&ty) {
            expected.insert(i, ty);
        }
    }
    assert_eq!(v.adventure.kinds, expected);
}

#[test]
fn what_an_ally_s_visit_teaches_folds_part_by_part() {
    // E10 T3b2 (v91; ADV-VIS-006): each part sets the viewer's entry of its object, a new one
    // last; a price gathers its entries (one of a resource held replaced), a free one is empty.
    let mut v = view();
    let entry = |object_type, anchor, known| KnownObject {
        object_type,
        anchor,
        known,
    };
    v.adventure.known = vec![entry(1, at(1, 1), Known::Emptied { emptied: false })];
    let known = |object_type, anchor, part| {
        adventure(AdventureEvent::ObjectKnown {
            object_type,
            anchor,
            part,
        })
    };
    let price = |resource, amount| KnownPart::Price {
        entry: Some(Amount { resource, amount }),
    };
    fold(
        &mut v,
        &[
            known(1, at(1, 1), KnownPart::Emptied { emptied: true }),
            known(2, at(2, 0), KnownPart::Spell { spell: Some(4) }),
            known(3, at(0, 1), KnownPart::Skill { skill: None }),
            known(4, at(2, 1), price(6, 10)),
            known(4, at(2, 1), price(1, 2000)),
            known(4, at(2, 1), price(6, 12)),
            known(5, at(0, 0), KnownPart::Price { entry: None }),
            known(6, at(1, 0), KnownPart::Visited),
            known(2, at(2, 0), KnownPart::Spell { spell: None }),
            // v173 (E24 L9b): a hut's seer.
            known(7, at(3, 0), KnownPart::Seer { seer: 47 }),
        ],
    );
    let amount = |resource, amount| Amount { resource, amount };
    assert_eq!(
        v.adventure.known,
        [
            entry(1, at(1, 1), Known::Emptied { emptied: true }),
            entry(2, at(2, 0), Known::Spell { spell: None }),
            entry(3, at(0, 1), Known::Skill { skill: None }),
            entry(
                4,
                at(2, 1),
                Known::Price {
                    price: vec![amount(6, 12), amount(1, 2000)],
                },
            ),
            entry(5, at(0, 0), Known::Price { price: vec![] }),
            entry(6, at(1, 0), Known::Visited),
            entry(7, at(3, 0), Known::Seer { seer: 47 }),
        ]
    );
    // A price's entry on an entry of another kind replaces it.
    fold(&mut v, &[known(6, at(1, 0), price(2, 1))]);
    assert_eq!(
        v.adventure.known[5],
        entry(
            6,
            at(1, 0),
            Known::Price {
                price: vec![amount(2, 1)],
            },
        )
    );
}

/// A viewer's whole view of town `town` told (`TownChanged`): its owner's, with a hall, unless
/// `hall` is none.
fn town_changed(town: u16, hall: Option<u8>) -> GameEvent {
    GameEvent::TownChanged {
        player: 1,
        town,
        owner: hall.map(|_| 1),
        fort: 2,
        capitol: hall == Some(4),
        built_today: true,
        level: if hall.is_some() { 3 } else { 1 },
        slots: hall.is_some(),
        hall,
        garrison_hero: false,
        buildings: hall.map(|_| TownBuildings {
            built: WireU64(0b101),
            forbidden: WireU64(1 << 40),
            available: vec![5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2],
            portal: Some(Summoned {
                creature: 12,
                count: 3,
            }),
            // E09 T47b: the guild folds as the rest of the buildings.
            guild: [vec![4, 1], vec![], vec![], vec![], vec![]],
            aurora: false,
            vortex: true,
            // E09 T68b: the Pond's week folds as the rest of the buildings.
            pond: Some(Amount {
                resource: 2,
                amount: 4,
            }),
            // E24 M7 T4d1: the boat spot folds as the rest of the buildings.
            water: true,
        }),
    }
}

/// A garrison's stack of creature `creature` as a level shows it.
fn shown(creature: u16, count: Option<u32>) -> GarrisonStack {
    GarrisonStack {
        creature,
        count_word: count.map(|_| 1),
        count,
    }
}

#[test]
fn the_fold_replaces_a_towns_view_by_its_told_one() {
    let mut v = view();
    let (anchor, faction, name, listed) = (
        v.towns[0].anchor,
        v.towns[0].faction,
        v.towns[0].name.clone(),
        v.towns[0].listed,
    );
    let stack_seen = |town, stack, slot| GameEvent::TownStackSeen {
        player: 1,
        town,
        stack,
        slot,
    };
    let income = |town, resource, amount| GameEvent::TownIncomeSeen {
        player: 1,
        town,
        resource,
        amount,
    };
    fold(
        &mut v,
        &[
            // The owner's view: its stacks by slot, its income.
            town_changed(0, Some(4)),
            stack_seen(0, shown(30, Some(8)), Some(1)),
            stack_seen(0, shown(30, Some(2)), Some(6)),
            income(0, 0, 2),
            income(0, 6, 4000),
            // Another's: its stacks in slot order alone, no income.
            town_changed(1, None),
            stack_seen(1, shown(9, None), None),
            income(1, 6, 500),
        ],
    );
    assert_eq!(
        v.towns[0],
        Town {
            town: 0,
            anchor,
            owner: Some(1),
            faction,
            name,
            listed,
            fort: 2,
            capitol: true,
            built_today: true,
            garrison: Garrison {
                level: 3,
                stacks: vec![shown(30, Some(8)), shown(30, Some(2))],
                army: Some(vec![stack(1, 8), stack(6, 2)]),
            },
            owner_facts: Some(TownOwnerFacts {
                hall: 4,
                garrison_hero: false,
                income: vec![
                    Amount {
                        resource: 0,
                        amount: 2,
                    },
                    Amount {
                        resource: 6,
                        amount: 4000,
                    },
                ],
            }),
            buildings: Some(TownBuildings {
                built: WireU64(0b101),
                forbidden: WireU64(1 << 40),
                available: vec![5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2],
                portal: Some(Summoned {
                    creature: 12,
                    count: 3,
                }),
                guild: [vec![4, 1], vec![], vec![], vec![], vec![]],
                aurora: false,
                vortex: true,
                pond: Some(Amount {
                    resource: 2,
                    amount: 4,
                }),
                water: true,
            }),
        }
    );
    let other = &v.towns[1];
    assert_eq!(
        (other.owner, other.capitol, other.buildings.clone()),
        (None, false, None)
    );
    assert_eq!(
        other.garrison,
        Garrison {
            level: 1,
            stacks: vec![shown(9, None)],
            army: None,
        }
    );
    assert_eq!(other.owner_facts, None);
}

/// A viewer's whole view of the map garrison of type `object_type` at `anchor` told
/// (`GarrisonChanged`, E08 T114b): its owner's team's, by slot with its removable flag, or
/// another viewer's at `level`.
fn garrison_changed(object_type: u16, anchor: Pos, owner: Option<u8>, level: u8) -> GameEvent {
    let ours = owner == Some(1);
    GameEvent::GarrisonChanged {
        player: 1,
        object_type,
        anchor,
        owner,
        level,
        slots: ours,
        removable: ours.then_some(true),
    }
}

#[test]
fn the_fold_replaces_a_map_garrisons_view_by_its_told_one() {
    // E08 T114b (ADV-GAR-006): the view's garrisons in their places' order: (3, 4, 0) another's
    // at level 2, (9, 4, 0) the viewer's own, (3, 2, 1) a neutral one at level 0.
    let mut v = view();
    let p = |x, y, level| Pos { x, y, level };
    let seen = |object_type, anchor, stack, slot| GameEvent::GarrisonStackSeen {
        player: 1,
        object_type,
        anchor,
        stack,
        slot,
    };
    let before = v.garrisons.clone();
    fold(
        &mut v,
        &[
            // The viewer's own one captured by another: at its taverns' level, packed.
            garrison_changed(33, p(9, 4, 0), Some(0), 1),
            seen(33, p(9, 4, 0), shown(9, None), None),
            // One it did not see yet (a reveal in the same command comes after): put in its
            // place, by slot with its flag.
            garrison_changed(33, p(5, 0, 0), Some(1), 3),
            seen(33, p(5, 0, 0), shown(30, Some(8)), Some(1)),
            seen(33, p(5, 0, 0), shown(31, Some(2)), Some(6)),
            // A stack of a garrison of another type there: nothing.
            seen(219, p(5, 0, 0), shown(9, None), None),
        ],
    );
    let garrison = |object_type, anchor, owner, garrison, removable| MapGarrison {
        object_type,
        anchor,
        owner,
        garrison,
        removable,
    };
    assert_eq!(
        v.garrisons,
        [
            garrison(
                33,
                p(5, 0, 0),
                Some(1),
                Garrison {
                    level: 3,
                    stacks: vec![shown(30, Some(8)), shown(31, Some(2))],
                    army: Some(vec![
                        stack(1, 8),
                        ArmyStack {
                            slot: 6,
                            creature: 31,
                            count: 2
                        }
                    ]),
                },
                Some(true)
            ),
            before[0].clone(),
            garrison(
                33,
                p(9, 4, 0),
                Some(0),
                Garrison {
                    level: 1,
                    stacks: vec![shown(9, None)],
                    army: None,
                },
                None
            ),
            before[2].clone(),
        ]
    );
}

/// E09 T28a (v64): a hero's move between a town's bars. The owner moves its own view between the
/// heroes on the map and its garrison heroes, a garrison hero's army changes as a hero's, and its
/// leaving the game at its town's capture removes it; another viewer sees a hero leave the map,
/// and a garrison exit of a hero it does not hold changes nothing (one coming into its sight is
/// told by `HeroSighted` first, E24 M5 T11b).
#[test]
fn the_fold_moves_a_garrison_hero_between_the_map_and_its_town() {
    let mut v = view();
    assert_eq!(v.adventure.viewer, 1);
    let held = |v: &GameObservation| -> Vec<(u16, u16)> {
        v.adventure
            .garrison_heroes
            .iter()
            .map(|g| (g.town, g.id))
            .collect()
    };
    assert_eq!(held(&v), [(3, 7)]);
    let army = v.adventure.heroes[0].own.clone().unwrap().army;
    fold(
        &mut v,
        &[
            adventure(AdventureEvent::GarrisonEntered {
                hero: 4,
                town: 1,
                pos: at(0, 0),
            }),
            adventure(AdventureEvent::GarrisonEntered {
                hero: 9,
                town: 2,
                pos: at(1, 0),
            }),
            GameEvent::StackChanged {
                player: 1,
                at: ArmySlot {
                    army: ArmyRef::Hero { hero: 4 },
                    slot: 6,
                },
                stack: Some(stack(6, 3)),
            },
        ],
    );
    assert!(!v.adventure.heroes.iter().any(|h| h.id == 4 || h.id == 9));
    assert!(!v.heroes.iter().any(|info| info.id == 9));
    assert_eq!(held(&v), [(1, 4), (3, 7)]);
    let mut grown = army;
    grown.push(stack(6, 3));
    assert_eq!(v.adventure.garrison_heroes[0].own.army, grown);
    fold(
        &mut v,
        &[
            adventure(AdventureEvent::GarrisonLeft {
                hero: 7,
                town: 3,
                pos: at(2, 2),
            }),
            adventure(AdventureEvent::GarrisonLeft {
                hero: 12,
                town: 0,
                pos: at(1, 1),
            }),
            adventure(AdventureEvent::HeroRemoved {
                hero: 4,
                pos: at(0, 0),
            }),
        ],
    );
    assert_eq!(held(&v), []);
    let seen: Vec<(u16, u8, Pos, Option<u8>, bool)> = v
        .adventure
        .heroes
        .iter()
        .map(|h| (h.id, h.owner, h.pos, h.boat, h.own.is_some()))
        .collect();
    assert_eq!(
        seen,
        [
            (5, 1, at(0, 1), Some(2), true),
            (7, 1, at(2, 2), None, true)
        ]
    );
}

/// E24 M5 T11b (v104; SRV-Q26 (c)): a hero coming into sight is told first, its view and its type
/// put in their places in id order as `observe` gives them; a second sighting replaces them, never
/// duplicates; one without a type adds no info. The step that follows moves it as any other.
#[test]
fn the_fold_adds_a_hero_come_into_sight_in_id_order() {
    let mut v = view();
    let before = v.clone();
    let map_ids: Vec<u16> = before.adventure.heroes.iter().map(|h| h.id).collect();
    let info_ids: Vec<u16> = before.heroes.iter().map(|info| info.id).collect();
    assert_eq!(map_ids, [4, 5, 9]);
    assert!(!info_ids.contains(&6) && !info_ids.contains(&12));
    let sighted = |hero, hero_type, pos| {
        adventure(AdventureEvent::HeroSighted {
            hero,
            hero_type,
            owner: 2,
            pos,
            boat: Some(1),
            facing: 5,
        })
    };
    let step = |hero, from, to| {
        adventure(AdventureEvent::HeroStepped {
            hero,
            from: Some(from),
            to: Some(to),
            points: None,
            unseen: None,
        })
    };
    fold(
        &mut v,
        &[
            sighted(6, Some(30), at(3, 3)),
            adventure(AdventureEvent::HeroStepped {
                hero: 6,
                from: Some(at(2, 2)),
                to: Some(at(3, 3)),
                points: None,
                unseen: Some(StepEnd::From),
            }),
            sighted(12, None, at(4, 4)),
            // Told again (as no server does): replaced, not duplicated.
            sighted(6, Some(30), at(3, 3)),
            step(6, at(3, 3), at(3, 4)),
            // Turned where it stands (v163); one the viewer does not see: nothing.
            adventure(AdventureEvent::HeroTurned {
                hero: 12,
                facing: 0,
            }),
            adventure(AdventureEvent::HeroTurned {
                hero: 77,
                facing: 1,
            }),
        ],
    );
    // Facing its step's way, down, and as turned (v163).
    let seen = |id, pos, facing| MapHero {
        id,
        owner: 2,
        pos,
        boat: Some(1),
        facing,
        own: None,
    };
    let mut heroes = before.adventure.heroes.clone();
    heroes.insert(2, seen(6, at(3, 4), 4));
    heroes.push(seen(12, at(4, 4), 0));
    assert_eq!(v.adventure.heroes, heroes);
    let mut info = before.heroes.clone();
    let place = info.partition_point(|info| info.id < 6);
    info.insert(
        place,
        HeroInfo {
            id: 6,
            hero_type: 30,
            details: None,
            quick: None,
            facts: None,
        },
    );
    assert_eq!(v.heroes, info);
    // Out of sight again, it leaves both.
    fold(
        &mut v,
        &[adventure(AdventureEvent::HeroStepped {
            hero: 6,
            from: Some(at(3, 4)),
            to: Some(at(3, 5)),
            points: None,
            unseen: Some(StepEnd::To),
        })],
    );
    assert!(!v.adventure.heroes.iter().any(|h| h.id == 6));
    assert_eq!(v.heroes, before.heroes);
}

#[test]
fn the_fold_moves_the_heroes_and_the_boats() {
    let mut v = view();
    let step = |hero, to| AdventureEvent::HeroStepped {
        hero,
        from: Some(at(0, 0)),
        to,
        points: None,
        unseen: None,
    };
    fold(
        &mut v,
        &[
            adventure(step(4, Some(at(1, 1)))),
            adventure(AdventureEvent::HeroTeleported {
                hero: 9,
                from: None,
                to: Some(at(0, 0)),
            }),
            adventure(AdventureEvent::Boarded {
                hero: 5,
                boat: 1,
                at: at(1, 1),
            }),
            adventure(AdventureEvent::Boarded {
                hero: 77,
                boat: 1,
                at: at(2, 2),
            }),
        ],
    );
    let seen: Vec<(u16, Pos, Option<u8>)> = v
        .adventure
        .heroes
        .iter()
        .map(|h| (h.id, h.pos, h.boat))
        .collect();
    assert_eq!(
        seen,
        [
            (4, at(1, 1), None),
            (5, at(0, 1), Some(1)),
            (9, at(0, 0), None)
        ]
    );
    assert_eq!(v.adventure.boats, []);
    fold(
        &mut v,
        &[
            adventure(AdventureEvent::Landed {
                hero: 5,
                boat: 1,
                at: at(2, 0),
                facing: 3,
            }),
            adventure(AdventureEvent::Landed {
                hero: 77,
                boat: 2,
                at: at(0, 1),
                facing: 4,
            }),
            adventure(AdventureEvent::BoatBuilt {
                tile: at(0, 0),
                boat_type: 4,
            }),
            adventure(AdventureEvent::BoatBuilt {
                tile: at(2, 0),
                boat_type: 5,
            }),
            adventure(AdventureEvent::KeyGained { key: 3 }),
            adventure(step(9, None)),
            adventure(AdventureEvent::HeroRemoved {
                hero: 4,
                pos: at(1, 1),
            }),
        ],
    );
    let boat = |tile, kind, facing| Boat { tile, kind, facing };
    assert_eq!(
        v.adventure.boats,
        [
            boat(at(0, 0), 4, 2),
            boat(at(2, 0), 5, 2),
            boat(at(0, 1), 2, 4)
        ]
    );
    assert_eq!(v.adventure.heroes.len(), 1);
    assert_eq!(v.adventure.heroes[0].boat, None);
    assert_eq!(v.heroes, []);
    assert_eq!(v.adventure.keys, 0b1000_1001);
}

#[test]
fn the_fold_follows_the_boat_spells_boats() {
    // E08 T143a (v83): a summoned boat leaves the tile the viewer saw it on and lies where it
    // sees it now (an end it does not see `None`), its facing kept; a made one faces 2 as a
    // built one; a sunk one goes; a charged failure changes nothing.
    let mut v = view();
    v.adventure.boats.clear();
    let boat = |tile, kind, facing| Boat { tile, kind, facing };
    fold(
        &mut v,
        &[
            adventure(AdventureEvent::BoatBuilt {
                tile: at(0, 0),
                boat_type: 1,
            }),
            adventure(AdventureEvent::BoatBuilt {
                tile: at(2, 2),
                boat_type: 2,
            }),
        ],
    );
    let before = v.clone();
    fold(
        &mut v,
        &[GameEvent::CastFailed {
            player: 1,
            hero: 4,
            spell: 0,
            reason: CastFailure::Chance,
        }],
    );
    assert_eq!(v, before);
    let summoned = |boat, from, to, facing| {
        adventure(AdventureEvent::BoatSummoned {
            boat,
            from,
            to,
            facing,
        })
    };
    fold(
        &mut v,
        &[
            summoned(1, Some(at(0, 0)), Some(at(1, 0)), 6),
            summoned(2, Some(at(2, 2)), None, 2),
            summoned(0, None, Some(at(0, 2)), 3),
            adventure(AdventureEvent::BoatCreated {
                tile: at(2, 1),
                boat_type: 0,
            }),
        ],
    );
    assert_eq!(
        v.adventure.boats,
        [
            boat(at(1, 0), 1, 6),
            boat(at(2, 1), 0, 2),
            boat(at(0, 2), 0, 3)
        ]
    );
    fold(
        &mut v,
        &[
            adventure(AdventureEvent::BoatScuttled {
                tile: at(2, 1),
                boat: 0,
            }),
            adventure(AdventureEvent::BoatScuttled {
                tile: at(2, 2),
                boat: 2,
            }),
        ],
    );
    assert_eq!(
        v.adventure.boats,
        [boat(at(1, 0), 1, 6), boat(at(0, 2), 0, 3)]
    );
}

#[test]
fn the_fold_keeps_the_objects_and_the_tiles_they_cover() {
    let mut v = view();
    // A over (1, 1), (0, 1) and (0, 0), a bit off the map, visited from (1, 1); B over (0, 1);
    // C visited from (1, 1) underground; a mine and a town.
    let a = object(1, at(1, 1), 1 | 1 << 1 | 1 << 9 | 1 << 7, 1);
    let b = object(2, at(0, 1), 1, 0);
    let c = object(
        3,
        Pos {
            level: 1,
            ..at(1, 1)
        },
        0,
        1,
    );
    let mine = Object {
        guards: Some(Guards {
            creature: None,
            count_word: 2,
            army: Some(vec![stack(0, 9)]),
        }),
        ..object(4, at(2, 0), 0, 0)
    };
    let town = Object {
        town: Some(1),
        owner: Some(1),
        ..object(6, at(2, 1), 0, 0)
    };
    // In tile order (`Object::place`).
    v.adventure.objects = vec![mine.clone(), b.clone(), a, town.clone(), c.clone()];
    let known = |object_type, anchor, emptied| KnownObject {
        object_type,
        anchor,
        known: Known::Emptied { emptied },
    };
    v.adventure.known = vec![known(1, at(1, 1), true), known(2, at(0, 1), false)];
    // (0, 0) hidden, (1, 0) ground, (2, 0) and (0, 1) blocked, (1, 1) blocked and visited from,
    // (2, 1) hidden.
    let ground = v.adventure.palette[1];
    v.adventure.palette = vec![Tile::Hidden {}, ground, seen(true, false), seen(true, true)];
    v.adventure.tiles = vec![0, 1, 2, 2, 3, 0];
    let tiles = |v: &GameObservation| -> Vec<Tile> {
        (0..6).map(|i| *v.adventure.tile(i).unwrap()).collect()
    };
    let removed = adventure(AdventureEvent::ObjectRemoved {
        object_type: 1,
        anchor: at(1, 1),
    });
    fold(&mut v, &[removed]);
    // (1, 1) is free; (0, 1) stays blocked by B.
    let (hidden, blocked) = (Tile::Hidden {}, seen(true, false));
    assert_eq!(
        tiles(&v),
        [hidden, ground, blocked, blocked, seen(false, false), hidden]
    );
    assert_eq!(v.adventure.palette.len(), 4);
    assert_eq!(v.adventure.known, [known(2, at(0, 1), false)]);
    assert_eq!(v.adventure.objects, [mine, b, town, c]);
    // A month's monster on the seen tile, another on the ground of the fringe: each in its
    // place.
    let added = |anchor| {
        adventure(AdventureEvent::MonsterAdded {
            object_type: 5,
            anchor,
            creature: 9,
            count_word: 2,
        })
    };
    fold(&mut v, &[added(at(1, 1)), added(at(1, 0))]);
    assert_eq!(
        tiles(&v),
        [hidden, ground, blocked, blocked, seen(true, true), hidden]
    );
    let monster = Object {
        monster: Some(Monster {
            creature: 9,
            count_word: 2,
        }),
        ..object(5, at(1, 1), 1, 1)
    };
    assert_eq!(v.adventure.objects[3], monster);
    assert_eq!(v.adventure.objects[0].anchor, at(1, 0));
    let guards = |creature, count_word| {
        adventure(AdventureEvent::GuardsChanged {
            object_type: 4,
            anchor: at(2, 0),
            creature,
            count_word,
        })
    };
    fold(
        &mut v,
        &[
            adventure(AdventureEvent::MonsterChanged {
                object_type: 5,
                anchor: at(1, 0),
                count_word: 3,
            }),
            // B holds no monster.
            adventure(AdventureEvent::MonsterChanged {
                object_type: 2,
                anchor: at(0, 1),
                count_word: 3,
            }),
            adventure(AdventureEvent::ObjectFlagged {
                object_type: 2,
                anchor: at(0, 1),
                owner: 1,
            }),
            adventure(AdventureEvent::ObjectMarked {
                object_type: 2,
                anchor: at(0, 1),
            }),
            guards(Some(8), Some(1)),
        ],
    );
    let objects = &v.adventure.objects;
    assert_eq!(objects[0].monster.map(|m| m.count_word), Some(3));
    assert_eq!(objects[3].monster.map(|m| m.count_word), Some(2));
    assert_eq!((objects[2].owner, objects[2].visited), (Some(1), true));
    let kept = Guards {
        creature: Some(8),
        count_word: 1,
        army: Some(vec![stack(0, 9)]),
    };
    assert_eq!(objects[1].guards, Some(kept));
    fold(&mut v, &[guards(None, None)]);
    assert_eq!(v.adventure.objects[1].guards, None);
    fold(&mut v, &[guards(Some(8), Some(0))]);
    let hint = Guards {
        creature: Some(8),
        count_word: 0,
        army: None,
    };
    assert_eq!(v.adventure.objects[1].guards, Some(hint));
    fold(
        &mut v,
        &[adventure(AdventureEvent::TownCaptured {
            town: 1,
            anchor: at(2, 1),
            owner: 0,
        })],
    );
    assert_eq!(v.adventure.objects[4].owner, Some(0));
    assert_eq!(v.towns[1].owner, Some(0));
}

#[test]
fn a_reveal_puts_what_the_viewer_newly_sees_in_its_place() {
    let mut v = view();
    // The hand-built map: three columns, two rows; (0, 0) explored, (1, 0) on the fringe.
    v.adventure.explored = vec![WireU64(0b001), WireU64(0)];
    v.adventure.fringe = vec![WireU64(0b010), WireU64(0)];
    let nothing = GameReveal {
        adventure: AdventureReveal {
            pictures: Default::default(),
            viewer: v.viewer,
            palette: Vec::new(),
            areas: Vec::new(),
            heroes: Vec::new(),
            objects: Vec::new(),
            boats: Vec::new(),
            towns: Vec::new(),
        },
        heroes: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        lost: LostView::default(),
    };
    let before = v.clone();
    v.reveal(&nothing);
    assert_eq!(v, before);
    let ground = Tile::Ground {
        terrain: 7,
        road: None,
        river: Some(1),
    };
    let tile = |explored, view| RevealedView { explored, view };
    let area = |x, y, width, tiles: &[u32]| RevealedArea {
        corner: at(x, y),
        width,
        tiles: tiles.to_vec(),
    };
    // Hero 4 is seen already (of heroes 4, 5 and 9), hero 6 is new; town 1 is seen already, town
    // 7 is new.
    let hero = |id, x| MapHero {
        id,
        owner: 1,
        pos: at(x, 0),
        boat: Some(0),
        facing: 1,
        own: None,
    };
    let info = |id, hero_type| HeroInfo {
        id,
        hero_type,
        details: None,
        quick: None,
        facts: None,
    };
    let town = |id: u16| Town {
        town: id,
        name: String::from("Newly"),
        ..v.towns[0].clone()
    };
    let seen_already = v.adventure.objects[1].clone();
    let flagged = Object {
        owner: Some(0),
        ..seen_already.clone()
    };
    let new = object(8, at(0, 1), 1, 0);
    let boat = Boat {
        tile: at(2, 1),
        kind: 2,
        facing: 4,
    };
    let garrisons = v.garrisons.clone();
    let flag = |g: usize| MapGarrison {
        owner: Some(0),
        ..garrisons[g].clone()
    };
    let garrison = |anchor, object_type| MapGarrison {
        object_type,
        anchor,
        ..garrisons[2].clone()
    };
    v.reveal(&GameReveal {
        adventure: AdventureReveal {
            pictures: Default::default(),
            viewer: v.viewer,
            // Neither now, explored now, on the fringe now; off the map.
            palette: vec![
                tile(false, Tile::Hidden {}),
                tile(true, seen(true, false)),
                tile(false, ground),
                tile(true, seen(false, false)),
            ],
            areas: vec![
                // (0, 1)'s index names no view: it stays as it was.
                area(0, 0, 3, &[1, 2, 0, 9, 0, 3]),
                area(3, 0, 1, &[4]),
                // Beyond the sides a position holds: the second tile's column, the third's row.
                area(u16::MAX, u16::MAX, 2, &[4, 4, 4]),
                // No columns: no tiles.
                area(0, 0, 0, &[4]),
            ],
            heroes: vec![hero(4, 0), hero(6, 1)],
            objects: vec![new.clone(), flagged.clone()],
            boats: vec![boat],
            towns: vec![1, 7],
        },
        heroes: vec![info(4, 40), info(6, 60)],
        towns: vec![town(1), town(7)],
        // E08 T114b: a map garrison seen already replaced, a new one in its place.
        garrisons: vec![flag(1), garrison(at(1, 0), 219)],
        lost: LostView::default(),
    });
    assert_eq!(v.adventure.explored, [WireU64(0b010), WireU64(0)]);
    assert_eq!(v.adventure.fringe, [WireU64(0), WireU64(0b100)]);
    let views = views_of(&v);
    assert_eq!(views[..2], [Tile::Hidden {}, seen(true, false)]);
    assert_eq!(views[5], ground);
    assert_eq!(views[2..5], views_of(&before)[2..5]);
    let ids: Vec<u16> = v.adventure.heroes.iter().map(|h| h.id).collect();
    assert_eq!(ids, [4, 5, 6, 9]);
    assert_eq!(v.adventure.heroes[0], hero(4, 0));
    let infos: Vec<(u16, u16)> = v.heroes.iter().map(|h| (h.id, h.hero_type)).collect();
    assert_eq!(infos, [(4, 40), (6, 60), (9, before.heroes[1].hero_type)]);
    // The new object in its place, the one seen already replaced by its view now.
    assert_eq!(v.adventure.objects[0], new);
    assert_eq!(v.adventure.objects[2], flagged);
    assert_eq!(
        v.adventure.objects.len(),
        before.adventure.objects.len() + 1
    );
    assert!(v.adventure.boats.contains(&boat));
    let towns: Vec<(u16, &str)> = (v.towns.iter())
        .map(|t| (t.town, t.name.as_str()))
        .collect();
    let name = |t: usize| before.towns[t].name.as_str();
    let newly = "Newly";
    assert_eq!(
        towns,
        [
            (0, name(0)),
            (1, newly),
            (2, name(2)),
            (3, name(3)),
            (7, newly)
        ]
    );
    assert_eq!(
        v.garrisons,
        [
            garrison(at(1, 0), 219),
            garrisons[0].clone(),
            flag(1),
            garrisons[2].clone()
        ]
    );
}

#[test]
fn a_view_of_the_largest_sides_folds_its_far_corner_without_a_panic() {
    // A hostile or corrupt snapshot (E16 M5 T7b's review): sides whose tile count is beyond a
    // 32-bit `usize`, no tiles, an object in the far corner of the second level.
    let mut v = view();
    let corner = Pos {
        x: u16::MAX - 1,
        y: u16::MAX - 1,
        level: 1,
    };
    (v.adventure.width, v.adventure.height, v.adventure.levels) = (u16::MAX, u16::MAX, 2);
    v.adventure.tiles.clear();
    v.adventure.objects = vec![object(1, corner, 1, 1)];
    let mut far = v.clone();
    far.reveal(&GameReveal {
        adventure: AdventureReveal {
            pictures: Default::default(),
            viewer: v.viewer,
            palette: vec![RevealedView {
                explored: true,
                view: Tile::Hidden {},
            }],
            areas: vec![RevealedArea {
                corner,
                width: 1,
                tiles: vec![1],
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
    });
    let removed = adventure(AdventureEvent::ObjectRemoved {
        object_type: 1,
        anchor: corner,
    });
    far.fold(&removed);
    // Beyond the view's tiles and planes: nothing to change there but the object.
    assert!(far.adventure.objects.is_empty());
    assert_eq!(far.adventure.explored, v.adventure.explored);
    assert_eq!(far.adventure.tiles.len(), 0);
}

/// What a Cover of Darkness's hide takes from a viewer (E09 T69b, TWN-COV-001; protocol v99):
/// after the reveal's tiles, the heroes, objects, empty boats, towns' and map garrisons' views
/// named lost go; what the viewer learned by visits stays, and a name the view does not hold
/// changes nothing. `TilesHidden` itself folds as nothing.
#[test]
fn a_reveal_drops_what_the_viewer_lost() {
    let mut v = view();
    v.adventure.boats.push(Boat {
        tile: at(2, 1),
        kind: 2,
        facing: 4,
    });
    let before = v.clone();
    fold(
        &mut v,
        &[adventure(AdventureEvent::TilesHidden { count: 3 })],
    );
    assert_eq!(v, before);
    let place = |o: &Object| ObjectRef {
        object_type: o.object_type,
        anchor: o.anchor,
    };
    let lost_object = place(&v.adventure.objects[1]);
    let garrison = &v.garrisons[0];
    let lost_garrison = ObjectRef {
        object_type: garrison.object_type,
        anchor: garrison.anchor,
    };
    let (hero, town) = (v.adventure.heroes[0].id, v.towns[1].town);
    v.reveal(&GameReveal {
        adventure: AdventureReveal {
            pictures: Default::default(),
            viewer: v.viewer,
            palette: Vec::new(),
            areas: Vec::new(),
            heroes: Vec::new(),
            objects: Vec::new(),
            boats: Vec::new(),
            towns: Vec::new(),
        },
        heroes: Vec::new(),
        towns: Vec::new(),
        garrisons: Vec::new(),
        lost: LostView {
            heroes: vec![hero, 999],
            objects: vec![
                lost_object,
                ObjectRef {
                    object_type: 999,
                    anchor: at(0, 0),
                },
            ],
            boats: vec![at(2, 1), at(9, 9)],
            towns: vec![town, 999],
            garrisons: vec![lost_garrison],
        },
    });
    assert!(!v.adventure.heroes.iter().any(|h| h.id == hero));
    assert!(!v.heroes.iter().any(|h| h.id == hero));
    assert_eq!(v.adventure.heroes.len() + 1, before.adventure.heroes.len());
    assert!(!v.adventure.objects.iter().any(|o| place(o) == lost_object));
    assert_eq!(
        v.adventure.objects.len() + 1,
        before.adventure.objects.len()
    );
    assert_eq!(v.adventure.known, before.adventure.known);
    assert_eq!(v.adventure.boats.len() + 1, before.adventure.boats.len());
    assert!(!v.towns.iter().any(|t| t.town == town));
    assert_eq!(v.towns.len() + 1, before.towns.len());
    assert_eq!(v.garrisons[..], before.garrisons[1..]);
    assert_eq!(v.adventure.tiles, before.adventure.tiles);
}

/// The tile views of `v` in tile order.
fn views_of(v: &GameObservation) -> Vec<Tile> {
    (0..6).map(|i| *v.adventure.tile(i).unwrap()).collect()
}

/// A hire (E09 T38a1, TWN-TAV-003) folds into every viewer's view as `observe` shows it after:
/// the hero on the map for the players that see its tile, its owner's view of it whole (the slot's
/// view with the parts it lacked, its points), the price and the slot's refill. On the golden
/// replays of the towns and builds maps, the first state in each where the actor hires at a town of
/// its own (none of them hires: the hire is not listed before E09 T38a2).
#[test]
fn a_hire_folds_as_observe_shows_it() {
    let names = ["towns-s173-d21", "builds-s262-d14", "towns-visitor-s1"];
    let mut hired = 0;
    for name in names {
        let (rules, setup, replay) = one(name);
        let mut state = replay.new_game(&rules, &setup).unwrap();
        for (actor, command) in &replay.commands {
            let h3_game::Actor::Player(player) = *actor else {
                apply(&mut state, &rules, *actor, command.clone(), &mut Vec::new()).unwrap();
                continue;
            };
            let towns = u16::try_from(state.towns().len()).unwrap();
            let hire = (0..towns).find_map(|town| {
                let mut trial = state.clone();
                let mut told = Vec::new();
                let command = h3_game::GameCommand::Town(h3_game::TownCommand::Hire {
                    town: h3_contracts::TownId::new(town),
                    slot: 0,
                });
                let viewers: Vec<Viewer> = (0..=u8::MAX)
                    .take(state.players())
                    .map(|p| Viewer::Player(PlayerId::new(p)))
                    .collect();
                let before: Vec<GameObservation> = viewers
                    .iter()
                    .map(|&v| observe(&state, &rules, v))
                    .collect();
                apply(&mut trial, &rules, *actor, command, &mut told).ok()?;
                Some((trial, told, viewers, before))
            });
            if let Some((trial, told, viewers, before)) = hire {
                for (viewer, mut view) in viewers.into_iter().zip(before) {
                    let wire = events(&told, viewer);
                    let own = viewer == Viewer::Player(player);
                    let slot = wire.iter().find_map(|e| match e {
                        GameEvent::HeroHired { slot, .. } => Some(slot.is_some()),
                        _ => None,
                    });
                    // The owner is told it with its slot; another viewer without.
                    assert!(!own || slot == Some(true), "{name}: {viewer:?}");
                    assert!(own || slot != Some(true), "{name}: {viewer:?}");
                    for event in &wire {
                        view.fold(event);
                    }
                    // The hired hero's facts come with the session's `GameFacts` (E24 M8 T3c).
                    let was = facts(&state, &rules, viewer);
                    view.facts_told(&facts_changed(&was, &facts(&trial, &rules, viewer)));
                    assert_eq!(view, observe(&trial, &rules, viewer), "{name}: {viewer:?}");
                }
                hired += 1;
                break;
            }
            apply(&mut state, &rules, *actor, command.clone(), &mut Vec::new()).unwrap();
        }
    }
    assert!(hired >= 2, "{hired} of the replays met a hire");
}

/// A hero into its town's garrison and out again (TWN-ROW-002, -003) folds into every viewer's view
/// as `observe` shows it after each: an ally, told both by name, sees it leave the map and stand
/// on the entrance again, facing right (E24 M8 T10: before, off its view until something showed it
/// anew). On golden games with their players in teams of two and no end, the first states where
/// the actor's hero does both.
#[test]
fn a_hero_out_of_its_garrison_folds_as_observe_shows_it_to_an_ally_too() {
    use h3_game::{TownCommand, TownHeroChange};
    let mut allies = 0;
    for name in ["builds-rows-s1", "towns-visitor-s1", "towns-s173-d21"] {
        let (rules, mut setup, replay) = one(name);
        for (index, player) in (0_u8..).zip(&mut setup.players) {
            player.team = index / 2;
        }
        let mut state = replay.new_game(&rules, &setup).unwrap().endless();
        for (actor, command) in &replay.commands {
            let towns = u16::try_from(state.towns().len()).unwrap();
            let both = (0..towns).find_map(|town| {
                let town = h3_contracts::TownId::new(town);
                let mut state = state.clone();
                let mut moves = Vec::new();
                for change in [TownHeroChange::Enter, TownHeroChange::Leave] {
                    let command = h3_game::GameCommand::Town(TownCommand::Heroes { town, change });
                    let (before, mut told) = (state.clone(), Vec::new());
                    apply(&mut state, &rules, *actor, command, &mut told).ok()?;
                    moves.push((before, told, state.clone()));
                }
                Some(moves)
            });
            if let Some(moves) = both {
                for player in (0..=u8::MAX).take(state.players()).map(PlayerId::new) {
                    let viewer = Viewer::Player(player);
                    for (before, told, after) in &moves {
                        let mut view = observe(before, &rules, viewer);
                        let wire = events(told, viewer);
                        for event in &wire {
                            view.fold(event);
                        }
                        let was = facts(before, &rules, viewer);
                        view.facts_told(&facts_changed(&was, &facts(after, &rules, viewer)));
                        let inputs = |state| FactsInputs::of(state, &rules, player);
                        let (was, now) = (inputs(before), inputs(after));
                        view.armies_told(&armies_changed(&was, &now));
                        assert_eq!(view, observe(after, &rules, viewer), "{name}: {viewer:?}");
                        let left = |e: &GameEvent| match e {
                            GameEvent::Adventure {
                                event: AdventureEvent::GarrisonLeft { hero, .. },
                            } => Some(*hero),
                            _ => None,
                        };
                        let out = wire.iter().find_map(left);
                        allies +=
                            usize::from(out.is_some() && *actor != h3_game::Actor::Player(player));
                        let seen = |hero| view.adventure.heroes.iter().find(|h| h.id == hero);
                        assert!(out.is_none_or(|hero| seen(hero).is_some_and(|h| h.facing == 2)));
                    }
                }
                break;
            }
            // Its own game's commands as far as they go in teams.
            let _ = apply(&mut state, &rules, *actor, command.clone(), &mut Vec::new());
        }
    }
    assert!(allies > 0, "no ally told a hero out of its garrison");
}

/// A town's buildings are its owner's whole team's (TWN-VEW-004; E24 M8, MCL-Q195) and fold into
/// each player's views of the towns as `observe` shows them: builds, recruits and weeks told to an
/// ally as to the owner, to nobody else. On golden games with their players in teams of
/// two and no end, their own commands as far as they go in teams, and one of teams as it is.
#[test]
fn an_ally_s_town_folds_as_observe_shows_it() {
    let mut changed = 0;
    for name in ["builds-rows-s1", "towns-s173-d21", "teams-conquest-s1"] {
        let (rules, mut setup, replay) = one(name);
        for (index, player) in (0_u8..).zip(&mut setup.players) {
            if !name.starts_with("teams") {
                player.team = index / 2;
            }
        }
        let mut state = replay.new_game(&rules, &setup).unwrap().endless();
        let players: Vec<PlayerId> = (0..=u8::MAX)
            .take(state.players())
            .map(PlayerId::new)
            .collect();
        let observed = |state: &GameState| -> Vec<GameObservation> {
            (players.iter())
                .map(|&player| observe(state, &rules, Viewer::Player(player)))
                .collect()
        };
        let mut views = observed(&state);
        for (actor, command) in &replay.commands {
            let mut events = Vec::new();
            if apply(&mut state, &rules, *actor, command.clone(), &mut events).is_err() {
                continue;
            }
            for ((&player, view), after) in players.iter().zip(&mut views).zip(observed(&state)) {
                let was = view.clone();
                for event in self::events(&events, Viewer::Player(player)) {
                    view.fold(&event);
                }
                // The towns both views hold: one newly seen comes with the reveal.
                for (town, now) in pairs(&view.towns, &after.towns, |t| t.town) {
                    assert_eq!(town, now, "{name}: {player:?} {command:?}");
                    let owner = now.owner.map(PlayerId::new);
                    let team = |player| state.team(player);
                    let ours = owner.is_some_and(|owner| team(owner) == team(player));
                    assert_eq!(now.buildings.is_some(), ours, "{name}: {player:?}");
                    let held = was.towns.iter().find(|t| t.town == now.town);
                    let moved = held.is_some_and(|t| t.buildings != now.buildings);
                    changed += usize::from(ours && owner != Some(player) && moved);
                }
                *view = after;
            }
        }
    }
    assert!(
        changed > 5,
        "{changed} changes of an ally's town's buildings told"
    );
}

/// A dismissal (E09 T38b2, GAM-MAN-003) folds into every viewer's view as `observe` shows it
/// after: the hero (and its boat) off the map for its owner and the players that see its tile,
/// nothing else. On golden replays, the first state in each where the actor dismisses one of its
/// heroes on the map (the first that passes, by id).
#[test]
fn a_dismissal_folds_as_observe_shows_it() {
    let names = ["towns-s173-d21", "duel-s1308-strict-d28", "sea-flyer-s1"];
    let mut dismissed = 0;
    for name in names {
        let (rules, setup, replay) = one(name);
        let mut state = replay.new_game(&rules, &setup).unwrap();
        for (actor, command) in &replay.commands {
            let h3_game::Actor::Player(player) = *actor else {
                apply(&mut state, &rules, *actor, command.clone(), &mut Vec::new()).unwrap();
                continue;
            };
            let own: Vec<HeroId> = (state.adventure().heroes().iter())
                .filter(|h| h.owner == player)
                .map(|h| h.id)
                .collect();
            let dismissal = own.into_iter().find_map(|hero| {
                let mut trial = state.clone();
                let mut told = Vec::new();
                let command = h3_game::GameCommand::Manage(h3_game::Manage::Dismiss { hero });
                apply(&mut trial, &rules, *actor, command, &mut told).ok()?;
                Some((trial, told))
            });
            if let Some((trial, told)) = dismissal {
                for p in (0..=u8::MAX).take(state.players()) {
                    let viewer = Viewer::Player(PlayerId::new(p));
                    let mut view = observe(&state, &rules, viewer);
                    for event in &events(&told, viewer) {
                        view.fold(event);
                    }
                    assert_eq!(view, observe(&trial, &rules, viewer), "{name}: {viewer:?}");
                }
                dismissed += 1;
                break;
            }
            apply(&mut state, &rules, *actor, command.clone(), &mut Vec::new()).unwrap();
        }
    }
    assert_eq!(dismissed, 3, "{dismissed} of the replays met a dismissal");
}

/// A garrison hero's dismissal (E24 L10, GAM-MAN-003; R-l10-1) folds into every viewer's view as
/// `observe` shows it after: the hero gone for its owner, the town's bar without its army for each
/// player that sees the garrison, an ally among them. On golden games with their players in teams of
/// two and no end, the first state in each where a hero of the actor's enters its town's garrison.
#[test]
fn a_garrison_hero_s_dismissal_folds_as_observe_shows_it() {
    use h3_game::{GameCommand, Manage, TownCommand, TownHeroChange};
    let (mut dismissed, mut allies) = (0, 0);
    for name in ["builds-rows-s1", "towns-visitor-s1", "towns-s173-d21"] {
        let (rules, mut setup, replay) = one(name);
        for (index, player) in (0_u8..).zip(&mut setup.players) {
            player.team = index / 2;
        }
        let mut state = replay.new_game(&rules, &setup).unwrap().endless();
        for (actor, command) in &replay.commands {
            let towns = u16::try_from(state.towns().len()).unwrap();
            let gone = (0..towns).find_map(|town| {
                let town = h3_contracts::TownId::new(town);
                let mut before = state.clone();
                let change = TownHeroChange::Enter;
                let enter = GameCommand::Town(TownCommand::Heroes { town, change });
                apply(&mut before, &rules, *actor, enter, &mut Vec::new()).ok()?;
                let hero = before.adventure().town_hero(town)?.id;
                let (mut after, mut told) = (before.clone(), Vec::new());
                let dismissal = GameCommand::Manage(Manage::Dismiss { hero });
                apply(&mut after, &rules, *actor, dismissal, &mut told).ok()?;
                Some((town.raw(), before, told, after))
            });
            if let Some((town, before, told, after)) = gone {
                for player in (0..=u8::MAX).take(state.players()).map(PlayerId::new) {
                    let viewer = Viewer::Player(player);
                    let mut view = observe(&before, &rules, viewer);
                    let army = |view: &GameObservation| {
                        let seen = view.towns.iter().find(|t| t.town == town)?;
                        seen.garrison.army.clone()
                    };
                    let stood = army(&view).is_some_and(|army| !army.is_empty());
                    for event in &events(&told, viewer) {
                        view.fold(event);
                    }
                    let was = facts(&before, &rules, viewer);
                    view.facts_told(&facts_changed(&was, &facts(&after, &rules, viewer)));
                    let inputs = |state| FactsInputs::of(state, &rules, player);
                    let (was, now) = (inputs(&before), inputs(&after));
                    view.armies_told(&armies_changed(&was, &now));
                    assert_eq!(view, observe(&after, &rules, viewer), "{name}: {viewer:?}");
                    if stood {
                        assert_eq!(army(&view), Some(Vec::new()), "{name}: {viewer:?}");
                        allies += usize::from(*actor != h3_game::Actor::Player(player));
                    }
                }
                dismissed += 1;
                break;
            }
            // Its own game's commands as far as they go in teams.
            let _ = apply(&mut state, &rules, *actor, command.clone(), &mut Vec::new());
        }
    }
    assert!(
        dismissed > 0 && allies > 0,
        "{dismissed} dismissals, {allies} told an ally"
    );
}

/// A hire's fold by hand (E09 T38a1, TWN-TAV-003): the owner's slot view moves into its heroes, a
/// worn artifact by its position and the backpack's first places in order, its parts completing
/// the details (the positions to their count, the backpack's rest, the spells, the offered
/// levels); another viewer adds the hero alone, its slot untold.
#[test]
fn a_hire_moves_the_owners_slot_view_into_its_heroes() {
    let ring = Artifact {
        artifact: 4,
        spell: None,
    };
    let scroll = Artifact {
        artifact: 1,
        spell: Some(9),
    };
    let offer = TavernHero {
        hero: TavernHeroHead {
            id: 40,
            hero_type: 7,
            level: 3,
            experience: 2000,
            primary: [1, 2, 3, 4],
            mana: 30,
            carried: 3,
            formation: Formation::Tight,
            tactics: false,
        },
        army: vec![stack(0, 1)],
        skills: vec![SkillLevel { skill: 5, level: 2 }],
        artifacts: vec![
            (ArtifactPlace::Worn { position: 2 }, ring),
            (ArtifactPlace::Backpack { index: 0 }, scroll),
        ],
    };
    let hired = |slot| GameEvent::HeroHired {
        player: 0,
        hero: 40,
        hero_type: 7,
        slot,
        pos: at(1, 1),
    };
    let part = |part| GameEvent::HiredPartSeen {
        player: 0,
        hero: 40,
        part,
    };
    let patrol = Patrol {
        centre: at(5, 2),
        radius: 3,
    };
    let mut own = view();
    own.viewer = 0;
    own.adventure.viewer = 0;
    own.tavern[1] = Some(offer.clone());
    let heroes = own.heroes.len();
    fold(
        &mut own,
        &[
            hired(Some(1)),
            part(HiredPart::Details {
                offered: OfferLevels {
                    wisdom: 2,
                    school: 3,
                },
                positions: 4,
            }),
            part(HiredPart::Carried { artifact: ring }),
            part(HiredPart::Spell { spell: 12 }),
            // E12 T40 (v154): the patrol it kept from the map, its own view's.
            part(HiredPart::Patrol { patrol }),
        ],
    );
    assert_eq!(own.tavern[1], None);
    assert_eq!(own.heroes.len(), heroes + 1);
    let info = own.heroes.iter().find(|h| h.id == 40).unwrap();
    assert_eq!(
        info.details,
        Some(HeroDetails {
            hero_type: 7,
            level: 3,
            experience: 2000,
            offered: OfferLevels {
                wisdom: 2,
                school: 3,
            },
            primary: [1, 2, 3, 4],
            skills: vec![SkillLevel { skill: 5, level: 2 }],
            worn: vec![None, None, Some(ring), None],
            backpack: vec![scroll, ring],
            spells: vec![12],
            mana: 30,
        })
    );
    let seen = own.adventure.heroes.iter().find(|h| h.id == 40).unwrap();
    let mine = seen.own.as_ref().unwrap();
    assert_eq!((seen.owner, seen.pos, seen.boat), (0, at(1, 1), None));
    assert_eq!(
        (
            mine.army.clone(),
            mine.formation,
            mine.tactics,
            mine.movement
        ),
        (vec![stack(0, 1)], Formation::Tight, false, 0)
    );
    assert_eq!(mine.patrol, Some(patrol));
    // Another viewer: the hero on the map with its type, nothing of its own.
    let mut other = view();
    other.viewer = 1;
    other.adventure.viewer = 1;
    let slots = other.tavern.clone();
    fold(&mut other, &[hired(None)]);
    assert_eq!(other.tavern, slots);
    let info = other.heroes.iter().find(|h| h.id == 40).unwrap();
    assert_eq!((info.hero_type, info.details.is_none()), (7, true));
    let seen = other.adventure.heroes.iter().find(|h| h.id == 40).unwrap();
    assert!(seen.own.is_none());
    // In id order among the heroes.
    assert!(other.heroes.windows(2).all(|w| w[0].id < w[1].id));
}

#[test]
fn a_map_taverns_decision_folds_whole_and_a_stray_part_changes_nothing() {
    // E09 T39a (v73): `TavernOpened` is the decision's view whole, `DecisionClosed` closes it;
    // a tavern part for a slot without a hero, or past the two, folds into nothing.
    let mut v = view();
    v.decision = None;
    v.tavern = [None, None];
    let before = v.clone();
    let part = TavernPart::Skill {
        skill: SkillLevel { skill: 3, level: 2 },
    };
    for slot in [0, 1, 7] {
        v.fold(&GameEvent::TavernPartSeen {
            player: v.viewer,
            slot,
            part,
        });
    }
    assert_eq!(v, before);
    let anchor = Pos {
        x: 4,
        y: 2,
        level: 0,
    };
    v.fold(&GameEvent::TavernOpened {
        player: v.viewer,
        hero: 3,
        object_type: 17,
        anchor,
    });
    assert_eq!(
        v.decision,
        Some(Decision::Tavern {
            hero: 3,
            object: ObjectRef {
                object_type: 17,
                anchor,
            },
        })
    );
    v.fold(&GameEvent::DecisionClosed { player: v.viewer });
    assert_eq!(v, before);
}

#[test]
fn a_freed_prisoner_folds_as_a_hire_and_joins_the_end_of_its_owners_list() {
    // E08 T141a (v81; ADV-PRI-002, -003, GAM-HER-003): the owner's view from the event's head,
    // its lists from `PrisonerPartSeen`, its other parts from `HiredPartSeen`; another viewer
    // sees the hero without its own; a full or emptied Prison folds into nothing; a hero that
    // leaves the map leaves the viewer's list.
    let ring = Artifact {
        artifact: 4,
        spell: None,
    };
    let head = TavernHeroHead {
        id: 30,
        hero_type: 8,
        level: 5,
        experience: 5000,
        primary: [2, 2, 1, 1],
        mana: 10,
        carried: 0,
        formation: Formation::Tight,
        tactics: true,
    };
    let freed = |player, view| GameEvent::PrisonerFreed {
        player,
        hero: 30,
        hero_type: 8,
        pos: at(3, 2),
        view,
    };
    let part = |part| GameEvent::PrisonerPartSeen {
        player: 1,
        hero: 30,
        part,
    };
    let mut own = view();
    let list = own.hero_list.clone();
    let before = own.clone();
    fold(
        &mut own,
        &[
            GameEvent::PrisonFull { player: 1, hero: 4 },
            GameEvent::PrisonEmptied { player: 1, hero: 4 },
        ],
    );
    assert_eq!(own, before);
    fold(
        &mut own,
        &[
            freed(1, Some(head)),
            part(TavernPart::Stack { stack: stack(4, 7) }),
            part(TavernPart::Stack { stack: stack(1, 2) }),
            part(TavernPart::Skill {
                skill: SkillLevel { skill: 5, level: 2 },
            }),
            part(TavernPart::Artifact {
                place: ArtifactPlace::Worn { position: 1 },
                artifact: ring,
            }),
            part(TavernPart::Artifact {
                place: ArtifactPlace::Backpack { index: 0 },
                artifact: ring,
            }),
            GameEvent::HiredPartSeen {
                player: 1,
                hero: 30,
                part: HiredPart::Spell { spell: 12 },
            },
        ],
    );
    let mut joined = list.clone();
    joined.push(30);
    assert_eq!(own.hero_list, joined);
    let info = own.heroes.iter().find(|h| h.id == 30).unwrap();
    let details = info.details.as_ref().unwrap();
    assert_eq!((details.level, details.experience), (5, 5000));
    assert_eq!(details.skills, [SkillLevel { skill: 5, level: 2 }]);
    assert_eq!(
        (details.worn.clone(), details.backpack.clone()),
        (vec![None, Some(ring)], vec![ring])
    );
    assert_eq!(details.spells, [12]);
    let seen = own.adventure.heroes.iter().find(|h| h.id == 30).unwrap();
    let mine = seen.own.as_ref().unwrap();
    assert_eq!((seen.owner, seen.pos), (1, at(3, 2)));
    assert_eq!(mine.army, [stack(4, 7), stack(1, 2)]);
    assert_eq!((mine.formation, mine.tactics), (Formation::Tight, true));
    // No patrol told, none held (E12 T40).
    assert_eq!(mine.patrol, None);
    // A part for a hero the view does not hold changes nothing.
    let held = own.clone();
    fold(
        &mut own,
        &[
            GameEvent::PrisonerPartSeen {
                player: 1,
                hero: 99,
                part: TavernPart::Stack { stack: stack(0, 1) },
            },
            GameEvent::PrisonerPartSeen {
                player: 1,
                hero: 99,
                part: TavernPart::Skill {
                    skill: SkillLevel { skill: 5, level: 2 },
                },
            },
            GameEvent::PrisonerPartSeen {
                player: 1,
                hero: 99,
                part: TavernPart::Artifact {
                    place: ArtifactPlace::Worn { position: 1 },
                    artifact: ring,
                },
            },
            GameEvent::HiredPartSeen {
                player: 1,
                hero: 99,
                part: HiredPart::Patrol {
                    patrol: Patrol {
                        centre: at(0, 0),
                        radius: 1,
                    },
                },
            },
        ],
    );
    assert_eq!(own, held);
    // The first hero of the list leaves the map: the rest move up.
    let first = own.hero_list[0];
    fold(
        &mut own,
        &[adventure(AdventureEvent::HeroRemoved {
            hero: first,
            pos: at(0, 0),
        })],
    );
    assert_eq!(own.hero_list, joined[1..]);
    // Another viewer: the hero with its type alone, its list unchanged.
    let mut other = view();
    other.viewer = 0;
    other.adventure.viewer = 0;
    other.hero_list = Vec::new();
    fold(&mut other, &[freed(1, None)]);
    let info = other.heroes.iter().find(|h| h.id == 30).unwrap();
    assert_eq!((info.hero_type, info.details.is_none()), (8, true));
    assert!(
        other
            .adventure
            .heroes
            .iter()
            .find(|h| h.id == 30)
            .unwrap()
            .own
            .is_none()
    );
    let others: Vec<u16> = other
        .adventure
        .heroes
        .iter()
        .filter(|h| h.owner == 0)
        .map(|h| h.id)
        .collect();
    assert_eq!(other.hero_list, others);
}

/// v169 (TWN-LST-001): a town the viewer takes joins the end of its list, one it loses leaves it, the
/// rest closing up; another player's capture from another leaves it.
// covers: TWN-LST-001
#[test]
fn the_viewers_list_of_towns_follows_the_captures() {
    let captured = |town, owner| {
        adventure(AdventureEvent::TownCaptured {
            town,
            anchor: at(2, 1),
            owner,
        })
    };
    let mut v = view();
    let first = v.towns[0].clone();
    v.towns = (0..4)
        .map(|town| Town {
            town,
            owner: [Some(1), Some(0), None, Some(1)][usize::from(town)],
            ..first.clone()
        })
        .collect();
    v.town_list = vec![3, 0];
    let mut after = |town, owner| {
        fold(&mut v, &[captured(town, owner)]);
        v.town_list.clone()
    };
    assert_eq!(after(2, 0), [3, 0]);
    assert_eq!(after(1, 1), [3, 0, 1]);
    assert_eq!(after(3, 0), [0, 1]);
    assert_eq!(after(3, 1), [0, 1, 3]);
    // A town out of the view changes nothing.
    assert_eq!(after(9, 1), [0, 1, 3]);
}

/// E24 M6 T9 (v161, GAM-TEM-005): a trade: the visited hero's owner sees the visitor whole from its
/// opening to its close, or the game's end; the visitor's owner's view of the visited hero is its
/// decision's.
#[test]
fn a_trade_shows_the_visited_hero_s_owner_the_visitor_until_it_closes() {
    let trade = |heroes, players, visited| Trade {
        heroes,
        players,
        visited,
    };
    let part = |part| GameEvent::MeetingPartSeen {
        player: 1,
        hero: 9,
        part,
    };
    let head = part(MeetingPart::Head {
        level: 3,
        experience: 2_000,
        primary: [1, 2, 1, 1],
        mana: 8,
        offered: OfferLevels {
            wisdom: 1,
            school: 1,
        },
        positions: 19,
    });
    let facts = HeroFacts {
        primary: [1, 2, 1, 1],
        morale: 1,
        luck: 0,
        mana_max: 10,
        morale_luck: Vec::new(),
        alliance: false,
        stacks: Vec::new(),
    };
    let known = |v: &GameObservation| {
        let info = v.heroes.iter().find(|info| info.id == 9).unwrap();
        (info.details.is_some(), info.facts.is_some())
    };
    // The viewer's hero 4 visited by the ally's hero 9.
    let mut met = view();
    met.trade = None;
    let opened = GameEvent::TradeOpened {
        player: 1,
        trade: trade([9, 4], [0, 1], false),
    };
    fold(&mut met, &[opened, head.clone()]);
    met.facts_told(&met_told(Some(&(9, facts.clone()))));
    assert_eq!(met.trade, Some(trade([9, 4], [0, 1], false)));
    assert_eq!((known(&met), met.decision.is_none()), ((true, true), true));
    let passed = |visited| GameEvent::TradePassed { player: 1, visited };
    fold(&mut met, &[passed(true)]);
    assert_eq!(met.trade, Some(trade([9, 4], [0, 1], true)));
    let mut ended = met.clone();
    fold(&mut met, &[GameEvent::TradeClosed { player: 1 }]);
    assert_eq!((met.trade, known(&met)), (None, (false, false)));
    // Nothing open: nothing passed, nothing closed.
    let before = met.clone();
    let stray = [passed(true), GameEvent::TradeClosed { player: 1 }];
    fold(&mut met, &stray);
    assert_eq!(met, before);
    let result = GameResult {
        winner: Some(0),
        why: EndReason::Conquest,
    };
    let over = GameEvent::GameOver {
        result,
        score: None,
        town: None,
    };
    fold(&mut ended, &[over]);
    assert_eq!((ended.trade, known(&ended)), (None, (false, false)));
    // The viewer's own meeting: the visited hero is seen until the decision closes.
    let mut own = view();
    let opened = [
        GameEvent::MeetingOpened {
            player: 1,
            heroes: [4, 9],
        },
        head,
        GameEvent::TradeOpened {
            player: 1,
            trade: trade([4, 9], [1, 0], false),
        },
    ];
    fold(&mut own, &opened);
    let mut left = own.clone();
    fold(&mut left, &[GameEvent::TradeClosed { player: 1 }]);
    assert_eq!((left.trade, known(&left).0), (None, true));
    let close = [
        GameEvent::DecisionClosed { player: 1 },
        GameEvent::TradeClosed { player: 1 },
    ];
    fold(&mut own, &close);
    assert_eq!((own.trade, own.decision.is_none()), (None, true));
    assert_eq!(known(&own), (false, false));
}

/// E24 L5 (v171): the week's and month's names, the once-per-hero marks, a University's skills and
/// what a flagged object's owner's team sees.
#[test]
fn the_fold_keeps_the_names_the_marks_and_a_flagged_object_s_facts() {
    let mut v = view();
    fold(
        &mut v,
        &[
            GameEvent::WeekStarted {
                week: 6,
                kind: Week::Normal {},
                name: Some(14),
            },
            GameEvent::MonthStarted {
                month: 3,
                kind: Month::Normal {},
                name: Some(0),
            },
        ],
    );
    assert_eq!((v.week_name, v.month_name), (Some(14), Some(0)));
    // A mark once; another player's hero's, which no view holds, nothing.
    let marked = |hero| {
        adventure(AdventureEvent::HeroMarked {
            hero,
            object_type: 100,
            anchor: at(2, 2),
        })
    };
    let own = v.adventure.heroes.iter().find(|h| h.own.is_some());
    let own = own.unwrap().id;
    let held = |v: &GameObservation| {
        let hero = v.adventure.heroes.iter().find(|h| h.id == own).unwrap();
        hero.own.clone().unwrap().marks
    };
    let before = held(&v).len();
    fold(&mut v, &[marked(own), marked(own), marked(999)]);
    assert_eq!(held(&v).len(), before + 1);
    // A University's skills one by one, each once.
    let offered = |skill| {
        adventure(AdventureEvent::ObjectKnown {
            object_type: 104,
            anchor: at(1, 2),
            part: KnownPart::Offered { skill },
        })
    };
    fold(&mut v, &[offered(7), offered(2), offered(7)]);
    let skills = Known::Skills { skills: vec![7, 2] };
    assert_eq!(v.adventure.known.last().map(|k| &k.known), Some(&skills));
    // A mine the viewer's team flags: its production after the flag; another team's flag takes
    // what only the owner's team saw, the guards' hint kept.
    let mine = Object {
        guards: Some(Guards {
            creature: Some(8),
            count_word: 2,
            army: Some(vec![stack(0, 9)]),
        }),
        ..object(53, at(3, 0), 0, 0)
    };
    v.adventure.objects = vec![mine];
    let flagged = |owner| {
        adventure(AdventureEvent::ObjectFlagged {
            object_type: 53,
            anchor: at(3, 0),
            owner,
        })
    };
    let owned = |anchor| {
        adventure(AdventureEvent::ObjectOwned {
            object_type: 53,
            anchor,
            production: Some(Amount {
                resource: 5,
                amount: 1,
            }),
            boat_tile: Some(at(4, 0)),
        })
    };
    fold(&mut v, &[flagged(1), owned(at(3, 0)), owned(at(9, 9))]);
    let mine = &v.adventure.objects[0];
    assert_eq!(
        mine.production.map(|p| (p.resource, p.amount)),
        Some((5, 1))
    );
    assert_eq!((mine.owner, mine.boat_tile), (Some(1), Some(at(4, 0))));
    assert!(mine.guards.as_ref().unwrap().army.is_some());
    fold(&mut v, &[flagged(0)]);
    let mine = &v.adventure.objects[0];
    assert_eq!((mine.production, mine.boat_tile), (None, None));
    let guards = mine.guards.as_ref().unwrap();
    assert_eq!((guards.count_word, &guards.army), (2, &None));
}
