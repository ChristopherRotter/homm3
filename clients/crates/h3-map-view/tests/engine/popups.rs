//! What the engine's view tells of a right press's popup (E24 L3, `h3_map_view::engine::popups`;
//! `docs/epics/E24-design-last.md` §9.32): a town's and a garrison's facts at the view's level, the
//! kinds of a tile's guards, and a tile's hint as the view stands at the press.

use h3_map_view::engine::Creatures;
use h3_map_view::engine::popups::{
    garrison, garrison_of, hint, kinds, met, town, town_listed, town_of,
};
use h3_map_view::hover::contents::Mission;
use h3_map_view::hover::{Hint, Hover, Tile};
use h3_map_view::lists::TownFrames;
use h3_map_view::live::{Live, Stack};
use h3_map_view::objects::{DrawLists, Shapes, entrance};
use h3_map_view::popup::towns::WHOLE;
use h3_map_view::status::StatusArt;
use h3_protocol::wire::game::{
    Amount, CreatureCount, GameObservation, GuardKind, HeroLook, Known, KnownObject, OwnLook,
    QuestLogEntry, QuestMission,
};

use super::{
    Facts, Game, Path, handle, hover_game, object_at, records, rules, start, tables, town_art,
    view_of,
};

/// The committed tables' town list and status window.
fn art() -> (TownFrames, StatusArt) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../map/assets/base.toml");
    let text = std::fs::read_to_string(path).unwrap();
    let map = tables::load(&[tables::parse(&text).unwrap()], "base")
        .unwrap()
        .map;
    (map.lists.towns, map.status)
}

/// The view's town of the map's object `object`.
fn town_in(g: &Game, o: &mut GameObservation, object: usize) -> usize {
    let found = town_of(o, &g.art, object).unwrap().town;
    o.towns.iter().position(|t| t.town == found).unwrap()
}

#[test]
fn a_town_s_popup_shows_the_view_s_level() {
    let g = hover_game();
    let (frames, status) = art();
    let creatures = Creatures::new(rules());
    let mut o = g.observation.clone();
    let (own, neutral) = (
        object_at(&g, "AVCcasx0.def", [12, 7]),
        object_at(&g, "AVCramx0.def", [18, 7]),
    );
    let (pikeman, archer) = (handle("base:pikeman"), handle("base:archer"));
    let stack = |creature, count_word, count| h3_protocol::wire::game::GarrisonStack {
        creature,
        count_word,
        count,
    };
    // Red's own whole, with its counts, in its colour, its picture its fort's.
    let at = town_in(&g, &mut o, own);
    o.towns[at].garrison.stacks = vec![
        stack(pikeman, Some(1), Some(7)),
        stack(archer, Some(0), Some(u32::MAX)),
    ];
    let shown = |o: &GameObservation, object| {
        let of = town_of(o, &g.art, object).unwrap();
        town(o, of, (&frames, &status), Some(3), &creatures)
    };
    let facts = shown(&o, own).unwrap();
    assert_eq!((facts.level, facts.quick.owner), (WHOLE, 0));
    let army = |creature, count| Some(Stack { creature, count });
    assert_eq!(
        facts.quick.status.army[..2],
        [army(0, 7), army(2, i32::MAX)]
    );
    assert_eq!(facts.quick.status.army[2], None);
    let with_fort = facts.quick.picture;
    o.towns[at].fort = 0;
    assert_ne!(shown(&o, own).unwrap().quick.picture, with_fort);
    // A neutral one's in the viewer's colour, its counts the first of their words, or one.
    let at = town_in(&g, &mut o, neutral);
    o.towns[at].garrison.level = 2;
    o.towns[at].garrison.stacks = vec![stack(pikeman, Some(3), None), stack(archer, None, None)];
    let facts = shown(&o, neutral).unwrap();
    assert_eq!((facts.level, facts.quick.owner), (2, 0));
    assert_eq!(facts.quick.status.army[..2], [army(0, 20), army(2, 1)]);
    // A town of a faction past the frames' and an owner past the players.
    o.towns[at].faction = u16::MAX;
    o.towns[at].owner = Some(200);
    assert_eq!(shown(&o, neutral).unwrap().quick.owner, 0);
    // A yield no window shows.
    let at = town_in(&g, &mut o, own);
    let facts = o.towns[at].owner_facts.as_mut().unwrap();
    facts.income = vec![Amount {
        resource: 6,
        amount: u32::MAX,
    }];
    assert_eq!(shown(&o, own), None);
    // An object that is no town, one past the map's.
    let mine = object_at(&g, "hv53.def", [10, 16]);
    assert!(town_of(&o, &g.art, mine).is_none());
    assert!(town_of(&o, &g.art, usize::MAX).is_none());
}

#[test]
fn a_town_list_s_row_is_its_entrance_s_town() {
    // R-l3-1: the list shown is behind the view, whose own is in another order, or has a town less.
    let g = hover_game();
    let mut o = g.observation.clone();
    let objects = [
        object_at(&g, "AVCramx0.def", [18, 7]),
        object_at(&g, "AVCcasx0.def", [12, 7]),
    ];
    let doors = objects.map(|object| {
        let (x, y) = entrance(&g.art, object).unwrap();
        let [x, y] = [x, y].map(|n| u8::try_from(n).unwrap());
        h3_map::model::Pos { x, y, z: 0 }
    });
    let ids = objects.map(|object| town_of(&o, &g.art, object).unwrap().town);
    let listed = |o: &GameObservation, place, door| {
        town_listed(o, &g.art, (place, door)).map(|town| town.town)
    };
    for id in ids {
        let town = o.towns.iter_mut().find(|t| t.town == id).unwrap();
        town.owner = Some(0);
    }
    o.town_list = vec![ids[1], ids[0]];
    assert_eq!(listed(&o, 0, None), Some(ids[1]));
    assert_eq!(listed(&o, 0, Some(doors[0])), Some(ids[0]));
    assert_eq!(listed(&o, 1, Some(doors[1])), Some(ids[1]));
    let lost = o.towns.iter_mut().find(|t| t.town == ids[1]).unwrap();
    lost.owner = Some(1);
    o.town_list = vec![ids[0]];
    assert_eq!(listed(&o, 0, None), Some(ids[0]));
    assert_eq!(listed(&o, 0, Some(doors[1])), Some(ids[1]));
    assert_eq!(listed(&o, 1, Some(doors[0])), Some(ids[0]));
    // No such row, no town there.
    assert_eq!(listed(&o, 5, None), None);
    let nowhere = h3_map::model::Pos { x: 0, y: 0, z: 0 };
    assert_eq!(listed(&o, 0, Some(nowhere)), None);
}

#[test]
fn a_garrison_s_popup_shows_the_view_s_level_and_a_tile_s_guards_their_kinds() {
    let g = hover_game();
    let creatures = Creatures::new(rules());
    let mut o = g.observation.clone();
    let object = object_at(&g, "hv33.def", [9, 10]);
    let shown = garrison_of(&o, &g.art, object).unwrap();
    let level = shown.garrison.level;
    assert_eq!(garrison(shown, &creatures, Some(2)).level, level);
    let at = o.garrisons.iter().position(|g| g.anchor == shown.anchor);
    o.garrisons[at.unwrap()].garrison.level = 0;
    o.garrisons[at.unwrap()].garrison.stacks = Vec::new();
    let shown = garrison_of(&o, &g.art, object).unwrap();
    let facts = garrison(shown, &creatures, Some(2));
    assert_eq!(facts.colours, Some(2));
    assert_eq!((facts.level, facts.army), (0, [None; 7]));
    let mine = object_at(&g, "hv53.def", [10, 16]);
    assert!(garrison_of(&o, &g.art, mine).is_none());
    assert!(garrison_of(&o, &g.art, usize::MAX).is_none());

    let kind = |key, count_word| GuardKind {
        creature: handle(key),
        count_word,
    };
    let told = [kind("base:archer", 5), kind("base:pikeman", 0)];
    assert_eq!(kinds(&told, &creatures), [(2, 100), (0, 1)]);
}

#[test]
fn a_tile_s_hint_is_the_view_s_at_the_press() {
    let g = hover_game();
    let begun = start(&g, &g.observation).unwrap();
    let heroes = begun.table["heroes"].as_array().unwrap().len();
    let mut live = Live::at_start(None, &g.art, 0, &town_art());
    let count = g.art.objects.len();
    live.hover = Facts::read(&begun.table["hover"], count, heroes, 36, 1);
    // The tiles pressed are given below, so an empty level's lists do (no picture's shape).
    let lists = [DrawLists::build(&g.art, &live, &Shapes::default(), 1).unwrap()];
    let hover = Hover::new(&g.art, &live, records(), &lists).unwrap();
    let creatures = Creatures::new(rules());
    let mine = object_at(&g, "hv53.def", [11, 16]);
    let tile = Tile {
        class: 53,
        subclass: 2,
        object: Some(mine),
        entrance: true,
        ..Tile::default()
    };
    let told = |o: &GameObservation, tile: &Tile, at| {
        let art = (&g.art, &*hover);
        hint(o, (rules(), &creatures, None), art, (tile, at), Some(2))
    };
    // Red's at the start; taken by Blue since, by the view at the press.
    let mut o = g.observation.clone();
    let red = told(&o, &tile, [11, 16, 0]);
    view_of(&g, &mut o, mine).owner = Some(1);
    let blue = told(&o, &tile, [11, 16, 0]);
    assert_ne!(red, blue);
    // From a tile it is not entered from, the anchor's object all the same.
    assert_eq!(told(&o, &tile, [30, 20, 0]), blue);
    // An object the view does not show, one past the map's and no object: the start's.
    let far = object_at(&g, "hv35.def", [30, 30]);
    for object in [Some(far), Some(usize::MAX), None] {
        let tile = Tile { object, ..tile };
        assert_eq!(told(&o, &tile, [11, 16, 0]), hover.hint_of(&tile));
    }
    let land = Tile {
        ground: 46,
        ..Tile::default()
    };
    assert_eq!(told(&o, &land, [1, 1, 0]), Hint::Object(46));
}

/// E24 L3 with L9's facts (ADV-QST-011, ADV-QST-014): a visited hut's seer and quest, a visited
/// guard's, from the viewer's quest log, each mission by the original's numbers; one in no log its
/// name, with the seer the engine told of a hut whose quest is done.
#[test]
fn a_visited_quest_s_hint_is_the_quest_log_s() {
    let g = hover_game();
    let begun = start(&g, &g.observation).unwrap();
    let heroes = begun.table["heroes"].as_array().unwrap().len();
    let mut live = Live::at_start(None, &g.art, 0, &town_art());
    live.hover = Facts::read(&begun.table["hover"], g.art.objects.len(), heroes, 36, 1);
    let lists = [DrawLists::build(&g.art, &live, &Shapes::default(), 1).unwrap()];
    let hover = Hover::new(&g.art, &live, records(), &lists).unwrap();
    let creatures = Creatures::new(rules());
    // An object of the view's, taken for a hut and for a guard.
    let object = object_at(&g, "hv53.def", [11, 16]);
    let mut o = g.observation.clone();
    let (object_type, anchor) = {
        let shown = view_of(&g, &mut o, object);
        (shown.object_type, shown.anchor)
    };
    let told = |o: &GameObservation, class| {
        let tile = Tile {
            class,
            object: Some(object),
            entrance: true,
            ..Tile::default()
        };
        let art = (&g.art, &*hover);
        hint(
            o,
            (rules(), &creatures, None),
            art,
            (&tile, [11, 16, 0]),
            Some(2),
        )
    };
    assert_eq!(told(&o, 83), Hint::Object(83));
    assert_eq!(told(&o, 215), Hint::Object(215));

    let archer = handle("base:archer");
    let amount = |resource, amount| Amount { resource, amount };
    let missions = [
        (QuestMission::Level { level: 9 }, Mission::Level(9)),
        (
            QuestMission::Primary {
                primary: [1, 0, 2, 3],
            },
            Mission::Skills([1, 0, 2, 3]),
        ),
        (
            QuestMission::DefeatHero { hero_type: None },
            Mission::DefeatHero(None),
        ),
        (
            QuestMission::DefeatMonster { monster: None },
            Mission::DefeatMonster(u32::MAX),
        ),
        (
            QuestMission::Artifacts {
                artifacts: vec![7, 8],
            },
            Mission::Artifacts(vec![7, 8]),
        ),
        (
            QuestMission::Creatures {
                creatures: vec![CreatureCount {
                    creature: archer,
                    count: 12,
                }],
            },
            Mission::Creatures(vec![(2, 12)]),
        ),
        (
            QuestMission::Resources {
                resources: vec![amount(1, 5), amount(6, 3000)],
            },
            Mission::Resources([0, 5, 0, 0, 0, 0, 3000]),
        ),
        (
            QuestMission::Hero { hero_type: 20 },
            Mission::BeHero(Some((20, true))),
        ),
        (QuestMission::Player { player: 3 }, Mission::BePlayer(3)),
    ];
    // The hero of the type 20, which the viewer never saw, has a name of the map's.
    o.hero_looks.heroes.push(OwnLook {
        hero: 5,
        look: HeroLook {
            name: Some("Nym".into()),
            ..HeroLook::default()
        },
    });
    for (mission, expected) in missions {
        for (class, seer) in [(83, Some(31)), (215, None)] {
            let entry = QuestLogEntry {
                object_type,
                anchor,
                mission: mission.clone(),
                deadline: None,
                reward: None,
                variant: 2,
                seer,
                hero: Some(5),
            };
            o.quests = vec![entry];
            let Hint::Quest {
                class: of,
                seer: named,
                quest: Some(quest),
            } = told(&o, class)
            else {
                panic!("{:?}", told(&o, class));
            };
            assert_eq!((of, named), (class, seer));
            assert_eq!((quest.variant, &quest.mission), (2, &expected));
            // Told already, whatever the engine adds.
            assert_eq!(met(told(&o, class), Some(1)), told(&o, class));
        }
        let names = h3_map_view::engine::hero_names(&o);
        let named = matches!(o.quests[0].mission, QuestMission::Hero { .. });
        assert_eq!(names.get(&20).is_some_and(|name| name == "Nym"), named);
    }
    // Another object's quest is not this one's.
    o.quests[0].anchor.x += 1;
    assert_eq!(told(&o, 83), Hint::Object(83));
    // Done: the seer alone; nothing told, or no hut.
    let done = Hint::Quest {
        class: 83,
        seer: Some(4),
        quest: None,
    };
    assert_eq!(met(Hint::Object(83), Some(4)), done);
    // E24 L9b: the view knows its seer (ADV-VIS-006), so the hint names it without the popup's query.
    o.adventure.known.push(KnownObject {
        object_type,
        anchor,
        known: Known::Seer { seer: 4 },
    });
    assert_eq!(told(&o, 83), done);
    assert_eq!(met(Hint::Object(83), None), Hint::Object(83));
    assert_eq!(met(Hint::Object(215), Some(4)), Hint::Object(215));
}
