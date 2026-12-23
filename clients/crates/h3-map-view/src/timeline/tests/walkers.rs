//! Another player's walker in a server's waiting view (E24 M8, design-m8 §8.24, mended for the hand
//! kit `m6b`): back on its tile once its walk is over (`hero_move_step` 0x48113C, `adventure_hero_stop`
//! 0x417680), and whatever way the viewer moves the view meanwhile. Before, it stood at the view's
//! middle, over the viewer's own hero chosen in the list.

use super::*;

use crate::live::{Cast, ChosenTown, TownName, TownStatus};
use crate::reach::Hosted;

use super::computers::computing;
use super::defends::network;
use super::played::closing;
use super::waiting::item;

/// `ai-walk`'s computer's walk (160 to 1660) in a server's view, nothing told after it: the viewer's
/// hero and a town of its in the lists, two levels, the view of the world its host's. The map's
/// hero that walks, its steps' tiles, the actions up to the walk.
fn walk() -> (Start, usize, Vec<Hero>, BTreeMap<u32, Vec<Action>>) {
    let (mut start, actions, _) = network(None);
    start.turns.truncate(1);
    start.turns[0].open = true;
    let walk = &mut start.turns[0].walks[0];
    walk.defends.clear();
    let (hero, steps) = (walk.hero, walk.steps.clone());
    start.kingdom.towns.truncate(1);
    start.chosen.towns = vec![Some(ChosenTown {
        at: Pos { x: 3, y: 2, z: 0 },
        status: TownStatus {
            name: TownName::Record(0),
            buildings: 0,
            garrison: false,
            army: [None; 7],
            silo: Vec::new(),
            income: 0,
        },
    })];
    start.host = Some(Hosted {
        others: true,
        worlds: true,
        ..Hosted::default()
    });
    (start, hero, steps, actions)
}

/// The loop of `start` run from `from` to `to`, `given` at their milliseconds.
fn run(l: &mut Loop, given: &BTreeMap<u32, Vec<Action>>, from: u32, to: u32) {
    for t in from..=to {
        l.run(t, given.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
}

/// Each way the waiting viewer moves the view, by its name.
const WAYS: [&str; 7] = [
    "hero",
    "town",
    "minimap",
    "drag",
    "scroll",
    "underground",
    "world",
];

/// The view moved the way `way` at `t` and after it (its last millisecond returned).
fn moves(l: &mut Loop, way: &str, t: u32) -> u32 {
    let [hero, town, minimap] = [
        panels::id::PORTRAITS,
        panels::id::TOWN_PICTURES,
        panels::id::MINIMAP,
    ]
    .map(|id| item(l, id));
    let aside = [minimap[0] + 100, minimap[1] + 100];
    let given = match way {
        "hero" => vec![Action::Click(hero)],
        "town" => vec![Action::Click(town)],
        "minimap" => vec![Action::Press(minimap), Action::Release(minimap)],
        "drag" => vec![Action::Press(minimap), Action::Pointer(aside)],
        "scroll" => vec![Action::Scroll(Direction::North)],
        "underground" => vec![Action::Key(Hotkey::Underground)],
        _ => vec![Action::World],
    };
    l.run(t, &given).unwrap();
    match way {
        "underground" => {
            l.run(t + 1, &[Action::KeyUp(Hotkey::Underground)]).unwrap();
            t + 1
        }
        "world" => {
            assert_eq!(l.world_asked(), Some(t));
            l.add_cast(Cast::world(t + 1), None, None);
            l.close_world(t, Some(closing(t + 1)));
            l.run(t + 1, &[]).unwrap();
            t + 1
        }
        _ => t,
    }
}

/// The map as last drawn shows the hero `hero` on its tile `at`, none lifted, the view whole.
fn stands(l: &Loop, hero: usize, at: Pos) -> bool {
    let drawn = l.drawn();
    drawn.lifted.is_none()
        && !drawn.hidden
        && drawn.offset == [0, 0]
        && drawn.hero.map(|h| h.at) == Some(at)
        && l.heroes[hero].at == at
}

#[test]
fn another_s_walker_stands_on_its_tile_however_the_view_moves_after_its_walk() {
    let (start, hero, steps, actions) = walk();
    let end = steps.last().unwrap().at;
    for way in WAYS {
        let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
        l.levels = 2;
        run(&mut l, &actions, 1, 1659);
        assert!(l.lifted && l.ai_step.is_some(), "{way}");
        // The walk's end: on its tile in the same millisecond, the view on it as the step left it.
        run(&mut l, &actions, 1660, 1700);
        assert!(l.drawn.waiting && l.ai.is_some() && l.ai_step.is_none());
        assert!(stands(&l, hero, end), "{way}");
        let before = l.view;
        assert_eq!(l.centred(end), before);
        let t = moves(&mut l, way, 1701);
        assert!(stands(&l, hero, end), "{way}");
        assert_eq!(l.view == before, way == "world", "{way}");
        // The viewer's own hero is drawn where the view is centred on it, nothing over it.
        if way == "hero" {
            let own = l.map_hero(0).unwrap();
            assert_eq!(l.kingdom.selected, Selected::Hero(0));
            assert_eq!(l.centred(l.heroes[own].at), l.view);
        }
        run(&mut l, &BTreeMap::new(), t + 1, 2500);
        assert!(stands(&l, hero, end), "{way}");
    }
}

#[test]
fn a_step_of_another_s_under_way_ends_on_its_tile_as_the_view_moves_and_the_next_is_followed() {
    let (start, hero, steps, actions) = walk();
    // The walk undisturbed: where each millisecond has its hero.
    let mut quiet = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let mut tiles = BTreeMap::new();
    for t in 1..=1700 {
        run(&mut quiet, &actions, t, t);
        tiles.insert(t, quiet.hero.map(|h| h.at));
    }
    for way in WAYS {
        let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
        l.levels = 2;
        // Inside a step, a frame of it just shown.
        let mut t = 1;
        let shown = |l: &Loop, t| l.ai_step.is_some_and(|(_, _, until)| until > t + 40);
        while !(t > 400 && shown(&l, t) && l.walk.offset != [0, 0]) {
            run(&mut l, &actions, t, t);
            t += 1;
        }
        let at = l.hero.unwrap().at;
        assert!(l.lifted && !stands(&l, hero, at), "{way}");
        let held = moves(&mut l, way, t);
        assert!(stands(&l, hero, at), "{way}");
        let moved = l.view;
        // Until the step's time has passed; then the next step lifts it, the view on it again.
        let mut next = held + 1;
        while l.hero.map(|h| h.at) == Some(at) {
            assert!(stands(&l, hero, at) && l.view == moved, "{way}");
            run(&mut l, &actions, next, next);
            next += 1;
        }
        assert!(l.lifted && l.centred(l.hero.unwrap().at) == l.view, "{way}");
        // A minimap still held takes the view from it again at the mouse's next move.
        if way == "drag" {
            let minimap = item(&l, panels::id::MINIMAP);
            let on = l.hero.unwrap().at;
            l.run(next, &[Action::Pointer(minimap)]).unwrap();
            assert!(stands(&l, hero, on));
            l.run(next + 1, &[Action::Release(minimap)]).unwrap();
            next += 2;
        }
        // The walk no later nor sooner for it (the view of the world, its close within a frame).
        let mut late = 0;
        for t in next..=1700 {
            run(&mut l, &actions, t, t);
            late += u32::from(l.hero.map(|h| h.at) != tiles[&t]);
        }
        assert!(late <= if way == "world" { 30 } else { 0 }, "{way}: {late}");
        assert!(stands(&l, hero, steps.last().unwrap().at), "{way}");
    }
}

#[test]
fn another_s_walker_stands_in_the_boat_it_boarded_and_on_the_land_it_left_it_for() {
    let (mut start, hero, steps, actions) = walk();
    let boat = |at: Pos| LiveBoat {
        at,
        kind: 1,
        facing: Facing::ALL[0],
    };
    let sailed = Some(Boat { kind: 1, colour: 1 });
    start.boats.sailed = vec![None; start.heroes.len()];
    let walked = |start: &Start, steps: usize, sea: (usize, Sea)| {
        let mut start = start.clone();
        start.turns[0].walks[0].steps.truncate(steps);
        start.turns[0].walks[0].sea = vec![sea];
        let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
        run(&mut l, &actions, 1, 3000);
        assert!(l.dissolving.is_none() && l.ai_step.is_none() && l.ai.is_some());
        l
    };
    // Its walk's last step boards: before, nothing drew it until its next walk.
    let mut boards = start.clone();
    boards.boats.empty.push(boat(steps[1].at));
    let mut l = walked(&boards, 2, (1, Sea::Board(1)));
    assert!(stands(&l, hero, steps[1].at) && !l.hidden);
    assert_eq!((l.boats.sailed[hero], l.boats.empty.len()), (sailed, 0));
    let slot = item(&l, panels::id::PORTRAITS);
    l.run(3001, &[Action::Click(slot)]).unwrap();
    assert!(stands(&l, hero, steps[1].at));
    // Its walk's last step lands.
    let mut lands = start;
    lands.boats.sailed[hero] = sailed;
    let l = walked(&lands, 2, (1, Sea::Land(boat(steps[0].at))));
    assert!(stands(&l, hero, steps[1].at) && !l.hidden);
    assert_eq!((l.boats.sailed[hero], l.boats.empty.len()), (None, 1));
}

#[test]
fn a_computer_s_walker_on_one_machine_stays_lifted_to_its_next_choice() {
    // No server's view (`ai_hero_turn` 0x526337): the recorded turns' frames as they were.
    let (mut start, _, steps, actions) = walk();
    start.host = Some(Hosted::default());
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    run(&mut l, &actions, 1, 2500);
    assert!(l.ai.is_some() && l.ai_step.is_none() && !l.drawn.waiting);
    assert!(l.lifted && l.drawn().lifted.is_some());
    assert_eq!(l.hero.map(|h| h.at), steps.last().map(|h| h.at));
}
