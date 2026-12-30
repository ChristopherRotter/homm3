//! The hot seat's host in play (E24 M5 T4a, design §5.26): a live view asks it the selected
//! hero's reach where it stands (a click's path, the cursor over the view) and each walk past the
//! engine's known ones (a path's, a key's step); until it answers the action changes nothing, and
//! the loop run again from before it plays it with the answer. Since E24 M5 T4b (design §5.27) a
//! hosted question's answer and a hosted level-up's offer the same way.

use super::*;

use h3_ui::message::{Key, Style};

use super::director::east_in_order;
use super::turns::laid;
use crate::finds::HeroShown;
use crate::hover::frame;
use crate::levels::{self, LevelUp, Offer};
use crate::live::{Drawn, HeroStatus, KingdomHero, KingdomTown, Status, TOWN_CLASS, TownListed};
use crate::reach::{
    AnswerAsked, AnswerKey, Closing, Hosted, LevelAsked, Pick, Reach, RevisitAsked, Stand,
    TownAfter, WalkAsked,
};
use crate::replay::Replay;
use crate::timeline::Sighted;

fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

/// `walking`'s loop at hero speed 3, live with a host and no walk known, its hero selected.
fn hosted() -> Loop {
    Loop::start(rules(Bugs::Fixed), &asking()).unwrap()
}

/// [`hosted`]'s start.
pub(super) fn asking() -> Start {
    hosted_start(3)
}

/// [`hosted`]'s start at hero speed `speed`.
pub(super) fn hosted_start(speed: usize) -> Start {
    let mut start = walking_start(speed, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(Vec::new());
    start.host = Some(Hosted::default());
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    start
}

/// The stand of the selected hero after `walks` walks.
pub(super) fn stand(walks: usize) -> Stand {
    Stand {
        hero: 0,
        walks,
        turns: 0,
        answers: 0,
        battles: 0,
    }
}

/// A reach of [`east_in_order`]'s path (the engine's paths come in their order, `Reach::of`), each
/// tile at 100 points a step.
pub(super) fn east_reach() -> Arc<Reach> {
    Arc::new(Reach {
        paths: vec![east_in_order()],
        costs: (18..=21)
            .map(|x| ((x, 17), 100 * (x as u32 - 17)))
            .collect(),
        ..Reach::default()
    })
}

/// The engine's walk of [`east`]: its points at its last step.
pub(super) fn east_walk() -> Move {
    Move {
        tiles: vec![at(18, 17), at(19, 17), at(20, 17), at(21, 17)],
        points: vec![None, None, None, Some(1160)],
        can_move: None,
        revealed: vec![Vec::new(); 4],
        sea: None,
        battle: None,
        boats: Vec::new(),
        stops: None,
        halt: None,
        sighted: Sighted::default(),
        flying: false,
        stream: None,
    }
}

#[test]
fn a_click_asks_the_reach_where_the_hero_stands() {
    let click = Action::Click(tile(21, 17));
    let mut l = hosted();
    let before = l.clone();
    l.run(1, &[click]).unwrap();
    // Asked: nothing shown yet.
    assert_eq!(l.reach_asked(), Some((1, stand(0))));
    assert!(l.state(1).arrows.is_empty());
    // Given, the click played again: the engine's path.
    let mut l = before;
    l.add_reach(stand(0), &east_reach());
    assert_eq!(l.reach_asked(), None);
    l.run(1, &[click]).unwrap();
    assert_eq!(l.state(1).arrows.len(), 4);
    assert_eq!(l.reach_asked(), None);
    // A tile it does not reach: the pointer's move only.
    l.run(2, &[Action::Click(tile(10, 10))]).unwrap();
    assert_eq!(l.state(2).arrows.len(), 4);
}

/// A reach whose path to (17, 16) turns back beside the hero's tile (E24 M5 T7b): east, then
/// north-west onto the tile north of (17, 17), in the engine's order; and the path to (18, 17).
fn turning_reach() -> Arc<Reach> {
    Arc::new(Reach {
        paths: vec![
            vec![arrow(18, 17, 1)],
            vec![arrow(18, 17, 20), arrow(17, 16, 1)],
        ],
        costs: [((18, 17), 100), ((17, 16), 241)].into_iter().collect(),
        ..Reach::default()
    })
}

/// The engine's path to (17, 16) as [`turning_reach`] gives it, each arrow with its step.
fn turning_path() -> Vec<(Direction, Arrow)> {
    vec![
        (Direction::East, arrow(18, 17, 20)),
        (Direction::NorthWest, arrow(17, 16, 1)),
    ]
}

#[test]
fn a_click_shows_the_engine_s_path_turning_back_beside_the_hero() {
    // E24 M5 T8 (R2-4): the engine's paths are taken in their order, never `chain`'s (which
    // finds two neighbours of the hero's tile here).
    let mut l = hosted();
    l.add_reach(stand(0), &turning_reach());
    l.run(1, &[Action::Click(tile(17, 16))]).unwrap();
    assert_eq!(l.path, turning_path());
    assert_eq!(l.state(1).arrows.len(), 2);
}

#[test]
fn a_kept_path_keeps_the_engine_s_order_through_another_hero_s_choice() {
    // E24 M5 T8 (R2-3): the path the click showed is kept in its order while another hero is
    // chosen and made again from it when this one is chosen back (`hero_select` 0x417FE2).
    let mut l = hosted();
    let other = Hero {
        at: at(10, 12),
        facing: Direction::East,
    };
    l.heroes.push(other);
    let mover = KingdomHero {
        movable: true,
        points: 1560,
        ..KingdomHero::default()
    };
    l.kingdom.heroes = vec![mover; 2];
    let status = HeroStatus {
        mana: None,
        hero: 1,
        own_name: false,
        skills: [0; 4],
        morale: 0,
        luck: 0,
        army: [None; 7],
    };
    l.chosen.heroes = (0..2)
        .map(|hero| {
            Some(ChosenHero {
                hero,
                status: status.clone(),
                path: Vec::new(),
            })
        })
        .collect();
    l.add_reach(stand(0), &turning_reach());
    l.run(1, &[Action::Click(tile(17, 16))]).unwrap();
    l.next_hero(2).unwrap();
    assert_eq!((l.index, l.path.clone()), (Some(1), Vec::new()));
    l.next_hero(3).unwrap();
    assert_eq!((l.index, l.path.clone()), (Some(0), turning_path()));
    // A staged path, in memory's order, is still `chain`'s: none for this one.
    l.chosen.heroes[0].as_mut().unwrap().path = vec![arrow(17, 16, 1), arrow(18, 17, 20)];
    l.next_hero(4).unwrap();
    l.chosen.heroes[0].as_mut().unwrap().path = vec![arrow(17, 16, 1), arrow(18, 17, 20)];
    l.next_hero(5).unwrap();
    assert_eq!((l.index, l.path.clone()), (Some(0), Vec::new()));
}

#[test]
fn a_path_s_walk_asks_the_host_then_plays_its_facts() {
    let click = Action::Click(tile(21, 17));
    let mut l = hosted();
    l.add_reach(stand(0), &east_reach());
    l.run(1, &[click]).unwrap();
    let before = l.clone();
    // Its destination clicked again: the walk asked, the hero still standing, its path shown.
    l.run(2, &[click]).unwrap();
    let asked = WalkAsked {
        at: 2,
        stand: stand(0),
        tiles: vec![at(18, 17), at(19, 17), at(20, 17), at(21, 17)],
        tried: false,
    };
    assert_eq!(l.walk_asked(), Some(&asked));
    let s = l.state(2);
    assert_eq!((s.hero.unwrap().at, s.arrows.len()), (at(17, 17), 4));
    // The host's facts given: the walk played as a record's.
    let mut l = before;
    l.add_walks(&[east_walk()], &[]);
    l.run(2, &[click]).unwrap();
    assert_eq!(l.walk_asked(), None);
    for t in 3..=600 {
        l.run(t, &[]).unwrap();
    }
    let s = l.state(600);
    assert_eq!((s.hero.unwrap().at, s.points), (at(21, 17), Some(1160)));
    // Standing again: the next click asks the reach of its new stand.
    l.run(601, &[Action::Click(tile(22, 17))]).unwrap();
    assert_eq!(l.reach_asked(), Some((601, stand(1))));
}

#[test]
fn a_key_s_step_the_engine_refuses_is_nothing() {
    let step = Action::Step(Direction::North);
    let mut l = hosted();
    let before = l.clone();
    l.run(1, &[step]).unwrap();
    let tiles = vec![at(17, 16)];
    let asked = l.walk_asked().unwrap().clone();
    assert_eq!(asked.tiles, tiles);
    // Refused: played again, nothing is asked and nothing changes; again later from the same
    // stand, refused at once.
    let mut l = before.clone();
    l.refuse_walk(&asked);
    assert_eq!(l.walk_asked(), None);
    l.run(1, &[step]).unwrap();
    let mut quiet = before.clone();
    quiet.run(1, &[]).unwrap();
    assert_eq!(l.walk_asked(), None);
    assert_eq!(l.state(1), quiet.state(1));
    l.run(2, &[step]).unwrap();
    assert_eq!(l.walk_asked(), None);
    // Taken: a step as a record's.
    let mut l = before;
    let north = Move {
        tiles: tiles.clone(),
        points: vec![Some(1460)],
        revealed: vec![Vec::new()],
        ..east_walk()
    };
    l.add_walks(&[north], &[]);
    l.run(1, &[step]).unwrap();
    for t in 2..=300 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.state(300).hero.unwrap().at, at(17, 16));
}

#[test]
fn the_engine_s_points_left_tell_whether_its_hero_can_move_on() {
    // E24 M5 T9b (design §5.42): the engine drops a step's points below the cheapest step to 0
    // (ADV-MOV-006), so its points left are `hero_can_move`'s. A path's walk onto its destination
    // with none left: the hero unable to move, the lists drawn, Next Hero off and End Turn's
    // Move Reminder not asked (`next_hero_exists`); with some left, able, nothing drawn.
    let able = |l: &Loop, t: u32| {
        let s = l.state(t);
        (
            l.kingdom.heroes[0].movable,
            l.kingdom.next_hero(),
            s.buttons.next_hero,
            s.drawn.kingdom.heroes[0].movable,
        )
    };
    let movable = || {
        let mut l = hosted();
        l.kingdom.heroes[0].movable = true;
        l.buttons.next_hero = true;
        l
    };
    let click = Action::Click(tile(21, 17));
    // Since E24 M6 T9 the engine's own word with them (ADV-MOV-018): points a landing converted
    // below the cheapest step, unable.
    for (left, can_move, after) in [
        (0, None, (false, false, false, false)),
        (1160, None, (true, true, true, false)),
        (0, Some(false), (false, false, false, false)),
        (66, Some(false), (false, false, false, false)),
        (1160, Some(true), (true, true, true, false)),
    ] {
        let mut l = movable();
        l.add_reach(stand(0), &east_reach());
        let walk = Move {
            points: vec![None, None, None, Some(left)],
            can_move,
            ..east_walk()
        };
        l.add_walks(&[walk], &[]);
        l.run(1, &[click]).unwrap();
        l.run(2, &[click]).unwrap();
        for t in 3..=600 {
            l.run(t, &[]).unwrap();
        }
        assert_eq!(l.state(600).hero.unwrap().at, at(21, 17), "{left}");
        assert_eq!(able(&l, 600), after, "{left}");
    }
    // A key's step the same.
    let mut l = movable();
    let north = Move {
        tiles: vec![at(17, 16)],
        points: vec![Some(0)],
        revealed: vec![Vec::new()],
        ..east_walk()
    };
    l.add_walks(&[north], &[]);
    l.run(1, &[Action::Step(Direction::North)]).unwrap();
    for t in 2..=300 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.state(300).hero.unwrap().at, at(17, 16));
    assert_eq!(able(&l, 300), (false, false, false, false));
}

#[test]
fn the_cursor_over_the_view_by_the_host_s_reach() {
    let mut l = hovering(true, Bugs::Fixed);
    l.index = Some(0);
    l.moves = Some(Arc::new(Vec::new()));
    l.host = Some(Arc::new(Hosted::default()));
    let before = l.clone();
    // The monster's tile: the reach asked, the cursor not set yet.
    l.run(1, &[Action::Pointer(on(5, 4))]).unwrap();
    assert_eq!(l.reach_asked(), Some((1, stand(0))));
    let cursor = |reach: Reach| {
        let mut l = before.clone();
        l.add_reach(stand(0), &Arc::new(reach));
        l.run(1, &[Action::Pointer(on(5, 4))]).unwrap();
        l.state(1).cursor.frame
    };
    // Reached today: the attack's first day, the start's facts' second not read.
    let today = Reach {
        costs: [((5, 4), 50)].into_iter().collect(),
        ..Reach::default()
    };
    assert_eq!(cursor(today), frame::ATTACK);
    // Not reached today: the arrow (MCL-Q37: no later day's cost).
    assert_eq!(cursor(Reach::default()), rules(Bugs::Fixed).arrow);
}

#[test]
fn a_reach_asked_as_a_view_opens_is_shown_from_its_first_frame() {
    // E24 M8 T8a: the mouse over the map as a view opens (a view opened again, the host's window's
    // mouse): the reach is asked at 0. Its answer given to the loop would change nothing before 1;
    // the replay started again with it shows at 0 what a loop started with it shows, as the window's
    // headless check plays it. The actions given stay, the cues taken are not given again.
    let mut start = hovering_start(true);
    start.index = Some(0);
    start.moves = Some(Vec::new());
    start.host = Some(Hosted::default());
    start.pointer = on(5, 4);
    let tiles = crate::sound::tests::tiles(8, |_, _| 2, |_, _| None);
    start.sound = Some(crate::sound::tests::sound(tiles));
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    assert!(!replay.take_cues(0).unwrap().is_empty());
    replay.give(5, Action::Pointer(on(6, 6)));
    let (t, stand) = replay.reach_asked().unwrap();
    assert_eq!(t, 0);
    let reach = Arc::new(Reach {
        costs: [((5, 4), 50)].into_iter().collect(),
        ..Reach::default()
    });
    let mut late = replay.clone();
    late.add_reach(t, stand, &reach);
    assert_ne!(late.at(0).unwrap().cursor.frame, frame::ATTACK);
    let host = start.host.get_or_insert_default();
    host.reaches.push((stand, Arc::clone(&reach)));
    replay.start_again(rules(Bugs::Fixed), &start).unwrap();
    assert_eq!(replay.reach_asked(), None);
    let headless = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let shown = replay.at(0).unwrap();
    assert_eq!(shown.cursor.frame, frame::ATTACK);
    assert_eq!(shown.cursor, headless.cursor());
    assert_eq!(shown.drawn, *headless.drawn());
    assert_eq!(replay.take_cues(0).unwrap(), []);
    assert_ne!(replay.at(5).unwrap().cursor.frame, frame::ATTACK);
    // A start no loop begins from changes nothing.
    (start.live, start.hover) = (false, None);
    assert!(replay.start_again(rules(Bugs::Fixed), &start).is_err());
    assert_eq!(replay.at(0).unwrap(), shown);
}

#[test]
fn the_cursor_over_a_tile_a_monster_guards_is_the_attack_by_the_host_s_reach() {
    // E24 M5 T11d (the third hand test: no attack beside the Griffins): in play the tiles a
    // monster guards are the host's reach's (the engine's `Moves::guarded`, MCL-Q37 (a)), not
    // the start's facts' (a record's start writes none; this fixture's mark (4, 4)): a plain
    // tile reached today the attack where the reach says it is guarded, else the move.
    let mut l = hovering(true, Bugs::Fixed);
    l.index = Some(0);
    l.moves = Some(Arc::new(Vec::new()));
    l.host = Some(Arc::new(Hosted::default()));
    let over = |(x, y): (i32, i32), guarded: &[(i32, i32)], defended: &[(i32, i32)]| {
        let mut l = l.clone();
        let reach = Reach {
            costs: [((x, y), 50)].into_iter().collect(),
            guarded: guarded.iter().copied().collect(),
            defended: defended.iter().copied().collect(),
            ..Reach::default()
        };
        l.add_reach(stand(0), &Arc::new(reach));
        l.run(1, &[Action::Pointer(on(x, y))]).unwrap();
        l.state(1).cursor.frame
    };
    let cursor = |guarded: &[(i32, i32)]| over((4, 4), guarded, &[]);
    assert_eq!(cursor(&[(4, 4)]), frame::ATTACK);
    assert_eq!(cursor(&[(4, 5)]), frame::MOVE);
    assert_eq!(cursor(&[]), frame::MOVE);
    // E24 L5 (MCL-Q37 (a), the rest): another team's garrison's entrance the attack where the
    // engine says an army defends it, whatever the start's facts tell (this fixture's: armed).
    assert_eq!(over((3, 4), &[], &[(3, 4)]), frame::ATTACK);
    assert_eq!(over((3, 4), &[], &[]), frame::VISIT);
}

#[test]
fn a_walk_s_reveal_lays_the_engine_s_objects_over_the_map_s() {
    // E24 M5 T8 (R2-2, R2-10): a walk's first step explores its reveal for the mouse-over too and
    // lays what it shows of the map's objects over the map's: the monster another player beat
    // gone (off the view and the mouse-over), the garrison another player took flagged (its
    // flag and the mouse-over's owner). E24 M5 T9a (`MCL-STUB-18` lifted): an object drawn as
    // what it became (the draw's pictures, the mouse-over's class), a monster's word.
    let mut l = hovering(true, Bugs::Fixed);
    l.index = Some(0);
    let became = Drawn {
        def: "M007.def".into(),
        own: None,
        class: 54,
        subclass: 7,
    };
    let walk = Move {
        tiles: vec![at(4, 4)],
        points: vec![Some(0)],
        revealed: vec![vec![at(0, 6)]],
        sighted: Sighted {
            gone: vec![3],
            owners: vec![(2, Some(5))],
            pictures: vec![(4, became.clone())],
            words: vec![(4, 20)],
            ..Sighted::default()
        },
        ..east_walk()
    };
    l.moves = Some(Arc::new(vec![walk]));
    let hover = |l: &Loop| Arc::clone(l.hover.as_ref().unwrap());
    let before = hover(&l);
    assert!(!before.explored([0, 6, 0]));
    l.run(1, &[Action::Step(Direction::South)]).unwrap();
    for t in 2..=300 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.hero.unwrap().at, at(4, 4));
    let h = hover(&l);
    assert!(h.explored([0, 6, 0]));
    assert_eq!(before.base([5, 4, 0]).unwrap().object, Some(3));
    assert_eq!(h.base([5, 4, 0]).unwrap().object, None);
    assert_eq!(h.base([3, 4, 0]).unwrap().owner, Some(5));
    let drawn = l.drawn();
    assert!(drawn.gone.contains(&3) && drawn.owners.contains(&(2, Some(5))));
    assert_eq!(*drawn.pictures, [(4, became)]);
    let chest = |h: &Hover| h.base([6, 4, 0]).map(|t| (t.class, t.subclass, t.word));
    assert_eq!(chest(&before), Some((101, 0, Some(0))));
    assert_eq!(chest(&h), Some((54, 7, Some(20))));
    assert_eq!(h.facts().words[4], Some(20));
}

#[test]
fn a_hero_a_walk_s_reveal_brings_into_sight_is_drawn_and_hovered() {
    // E24 M5 T12a (MCL-Q94 (a)): a hero the walk's first step's reveal brings into sight stands
    // after the map's heroes from that step's draw on (its look the draw's `seen`), the
    // mouse-over's hero on its tile; one told again on a tile a hero stands on already is not
    // added twice.
    use crate::live::{Facing, LiveHero};
    use crate::timeline::SeenHero;
    let mut l = told::standing();
    let red = SeenHero {
        hero: LiveHero {
            at: at(0, 6),
            class: 3,
            owner: 0,
            facing: Facing::Right,
            boat: None,
        },
        id: 42,
        own_name: false,
    };
    let walk = Move {
        tiles: vec![at(4, 4)],
        points: vec![Some(0)],
        revealed: vec![vec![at(0, 6)]],
        sighted: Sighted {
            heroes: vec![red, red],
            ..Sighted::default()
        },
        ..east_walk()
    };
    l.moves = Some(Arc::new(vec![walk]));
    let heroes = l.heroes.len();
    let before = Arc::clone(l.hover.as_ref().unwrap());
    assert_eq!(before.hero_at(at(0, 6)), None);
    // Without the mouse-over's facts (a view that has none): drawn all the same.
    let mut bare = l.clone();
    bare.hover = None;
    let walked = |l: &mut Loop| {
        l.run(1, &[Action::Step(Direction::South)]).unwrap();
        for t in 2..=300 {
            l.run(t, &[]).unwrap();
        }
    };
    walked(&mut bare);
    assert_eq!(*bare.drawn().seen, [red.hero]);
    walked(&mut l);
    let drawn = l.drawn();
    assert_eq!(*drawn.seen, [red.hero]);
    assert_eq!(drawn.heroes.len(), heroes + 1);
    assert_eq!(drawn.heroes[heroes].at, at(0, 6));
    assert_eq!(drawn.boats.sailed.len(), heroes + 1);
    let h = l.hover.as_ref().unwrap();
    assert_eq!(h.hero_at(at(0, 6)), Some(42));
    assert_eq!(h.facts().heroes.last(), Some(&(42, false)));
}

#[test]
fn the_mouse_over_finds_the_map_s_heroes_where_the_loop_has_them() {
    // E24 M5 T8 (R2-2): a hero of the viewer's that walked and was chosen apart since stands
    // where the loop put it, not on its tile at the view's start.
    let mut l = hovering(true, Bugs::Fixed);
    let hero = |x, y| Hero {
        at: at(x, y),
        facing: Direction::East,
    };
    l.heroes = vec![hero(4, 3), hero(7, 4), hero(3, 2)];
    let before = Arc::clone(l.hover.as_ref().unwrap());
    assert_eq!(before.hero_at(at(7, 3)), Some(20));
    l.run(1, &[Action::Pointer(on(6, 6))]).unwrap();
    let h = l.hover.as_ref().unwrap();
    assert_eq!((h.hero_at(at(7, 3)), h.hero_at(at(7, 4))), (None, Some(20)));
}

#[test]
fn a_plain_cut_s_battle_given_makes_the_hero_s_stand_another() {
    // E24 M5 T8 (R2-1): a walk's battle no find tells (another player's garrison: a plain cut)
    // handed over with the pointer on the view: the mouse-over asks the reach where the walk
    // ended in that millisecond, while the engine holds the battle open (its answer none, an
    // empty reach). Once the battle's result is given the stand counts it: the reach is asked
    // again, not the empty one kept.
    let mut l = hovering(true, Bugs::Fixed);
    l.index = Some(0);
    let walk = Move {
        tiles: vec![at(4, 4)],
        points: vec![Some(0)],
        revealed: vec![Vec::new()],
        battle: Some(9),
        ..east_walk()
    };
    l.moves = Some(Arc::new(vec![walk]));
    l.host = Some(Arc::new(Hosted {
        reaches: vec![(stand(0), Arc::default())],
        ..Hosted::default()
    }));
    l.run(1, &[Action::Pointer(on(6, 6))]).unwrap();
    let before = l.clone();
    // To the battle's hand-over: its millisecond.
    let handed = |l: &mut Loop| {
        l.run(2, &[Action::Step(Direction::South)]).unwrap();
        (3..=600)
            .find(|&t| {
                l.run(t, &[]).unwrap();
                l.battle_asked().is_some() || l.battles().len() == 1
            })
            .unwrap()
    };
    let t = handed(&mut l);
    let ended = stand(1);
    assert_eq!(l.reach_asked(), Some((t, ended)));
    // The empty reach given (the battle open), then the battle's result: the stand after it is
    // asked.
    let mut l = before;
    l.add_reach(ended, &Arc::default());
    l.add_battle(9, None, None);
    let t = handed(&mut l);
    assert_eq!(l.battle_asked(), None);
    let after = Stand {
        battles: 1,
        ..ended
    };
    assert_eq!(l.reach_asked(), Some((t, after)));
}

#[test]
fn a_loop_without_a_host_keeps_no_answer() {
    // A recording's (no engine walks, no host): a walk's facts keep only the finds, a refusal
    // and a reach nothing.
    let mut l = walking(3, vec![east()]);
    let asked = WalkAsked {
        at: 1,
        stand: stand(0),
        tiles: vec![at(18, 17)],
        tried: false,
    };
    l.add_walks(&[east_walk()], &[]);
    l.refuse_walk(&asked);
    l.add_reach(stand(0), &east_reach());
    assert_eq!((l.moves.as_ref(), l.host.as_ref()), (None, None));
    assert_eq!((l.walk_asked(), l.reach_asked()), (None, None));
    // E24 M5 T4b: an answer and a level-up's next given to it keep nothing either (no find 7).
    let key = AnswerKey {
        find: 7,
        nth: 0,
        pick: Pick::No,
    };
    l.add_answer(key, &Answer::default(), &[]);
    let level = LevelAsked {
        at: 1,
        hero: 0,
        level: 2,
        offer: 0,
    };
    l.add_level(&level, &[], None);
    let revisit = RevisitAsked {
        at: 1,
        stand: stand(0),
    };
    l.add_revisit(&revisit, None);
    assert_eq!(
        (l.answer_asked(), l.level_asked(), l.host.as_ref()),
        (None, None, None)
    );
    assert_eq!(l.revisit_asked(), None);
}

/// A level-up to level 2 with one offer (chosen at once), its dialog laid out with the test
/// layout, the host's to answer.
pub(super) fn hosted_level() -> LevelBox {
    let layout =
        AdventureLayout::parse(include_str!("../../../../../map/layouts/adventure.toml")).unwrap();
    let up = LevelUp {
        hero: 16,
        level: 2,
        primary: 1,
        offers: vec![Offer { skill: 9, level: 1 }],
    };
    LevelBox {
        hosted: true,
        level: 2,
        dialog: Arc::new(levels::dialog(
            &layout.level_up,
            &up,
            BTreeMap::new(),
            "hpl016rn.pcx",
            0,
        )),
        offers: up.offers.clone(),
        primary: 1,
        chosen: None,
    }
}

#[test]
fn a_replay_asks_the_host_its_answers_and_plays_them_again_from_before() {
    // E24 M5 T4b (design §5.27): the engine's walk to (21, 17) known, its end's visit asking a
    // question whose answers are the host's; the answer's experience opens a level-up the host
    // answers too.
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(vec![east_walk()]);
    start.host = Some(Hosted {
        reaches: [(0, 0), (1, 0), (1, 1), (1, 2)]
            .map(|(walks, answers)| {
                let reach = if walks == 0 {
                    east_reach()
                } else {
                    Arc::default()
                };
                (
                    Stand {
                        answers,
                        ..stand(walks)
                    },
                    reach,
                )
            })
            .to_vec(),
        ..Hosted::default()
    });
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    start.finds = vec![Found {
        marked: None,
        at: at(21, 17),
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: Some(Question {
            window: false,
            shipyard: None,
            hosted: Some(0),
            asked: laid("OPEN?", Style::OkCancel),
            chooses: false,
            yes: None,
            no: None,
            attacker: None,
            second: None,
        }),
        flag: None,
        fight: None,
        walk: Some(0),
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    }];
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    let click = Action::Click(tile(21, 17));
    r.give(1, click);
    r.give(2, click);
    assert!(r.at(900).unwrap().drawn.message.is_some());
    // Its OK at 1000: asked, the box closed and nothing shown of the answer.
    let enter = [Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)];
    for action in enter {
        r.give(1000, action);
    }
    assert!(r.at(1000).unwrap().drawn.message.is_none());
    let key = AnswerKey {
        find: 0,
        nth: 0,
        pick: Pick::Yes,
    };
    let asked = r.answer_asked().unwrap();
    assert_eq!(
        asked,
        AnswerAsked {
            at: 1000,
            asked: key
        }
    );
    // Given with the level its experience opens: the answer's box at once.
    let shows = Gain {
        experience: 1000,
        ..Gain::default()
    };
    let answer = Answer {
        boxes: vec![(laid("FOUND.", Style::Ok), Gain::default())],
        gain: shows,
        ..Answer::default()
    };
    r.add_answer(asked, &answer, &[hosted_level()]);
    assert_eq!(r.answer_asked(), None);
    assert!(r.at(1000).unwrap().drawn.message.is_some());
    // Its close at 1100: the level-up's dialog (one offer, chosen at once); its OK at 1200 asked.
    for action in enter {
        r.give(1100, action);
    }
    assert!(r.at(1100).unwrap().drawn.message.is_some());
    for action in enter {
        r.give(1200, action);
    }
    r.at(1200).unwrap();
    let level = r.level_asked().unwrap();
    let want = LevelAsked {
        at: 1200,
        hero: 0,
        level: 2,
        offer: 0,
    };
    assert_eq!(level, want);
    // Given no level after it: closed, the visit over.
    r.add_level(&level, &[], None);
    assert_eq!(r.level_asked(), None);
    assert!(r.at(1300).unwrap().drawn.message.is_none());
    assert_eq!(r.answer_asked(), None);
}

#[test]
fn play_s_status_takes_the_engine_s_facts_after_its_replies() {
    // E24 M6 T3a (MCL-Q65, *provisional*): an answer whose experience opens a hosted level-up,
    // its gain with the hero's status after it (`Gain::shown`): kept while the level-up is due,
    // then the facts after the level-up's answer (a Luck's luck, the primary skill) at its close;
    // no client table (the offer is Luck, whose luck the tables' `[map.level_up]` would add).
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(vec![east_walk()]);
    start.host = Some(Hosted {
        reaches: [(0, 0), (1, 0), (1, 1), (1, 2)]
            .map(|(walks, answers)| {
                let reach = if walks == 0 {
                    east_reach()
                } else {
                    Arc::default()
                };
                (
                    Stand {
                        answers,
                        ..stand(walks)
                    },
                    reach,
                )
            })
            .to_vec(),
        ..Hosted::default()
    });
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    start.kingdom.status = Some(Status::Hero(HeroStatus {
        hero: 16,
        own_name: false,
        skills: [1; 4],
        morale: 0,
        luck: 0,
        army: [None; 7],
        mana: None,
    }));
    start.finds = vec![Found {
        marked: None,
        at: at(21, 17),
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: Some(Question {
            window: false,
            shipyard: None,
            hosted: Some(0),
            asked: laid("OPEN?", Style::OkCancel),
            chooses: false,
            yes: None,
            no: None,
            attacker: None,
            second: None,
        }),
        flag: None,
        fight: None,
        walk: Some(0),
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    }];
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    let status = |r: &mut Replay, t| match &r.at(t).unwrap().drawn.kingdom.status {
        Some(Status::Hero(h)) => (h.skills, h.morale, h.luck),
        other => panic!("{other:?}"),
    };
    let click = Action::Click(tile(21, 17));
    r.give(1, click);
    r.give(2, click);
    let enter = [Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)];
    for action in enter {
        r.give(1000, action);
    }
    r.at(1000).unwrap();
    let asked = r.answer_asked().unwrap();
    let after_answer = HeroShown {
        skills: [4, 3, 2, 1],
        morale: 1,
        luck: 0,
    };
    let answer = Answer {
        boxes: vec![(laid("FOUND.", Style::Ok), Gain::default())],
        gain: Gain {
            experience: 1000,
            shown: Some(after_answer),
            ..Gain::default()
        },
        ..Answer::default()
    };
    r.add_answer(asked, &answer, &[hosted_level()]);
    for action in enter {
        r.give(1100, action);
    }
    // The level-up's dialog open: the status as it was.
    assert!(r.at(1100).unwrap().drawn.message.is_some());
    assert_eq!(status(&mut r, 1100), ([1; 4], 0, 0));
    for action in enter {
        r.give(1200, action);
    }
    r.at(1200).unwrap();
    let level = r.level_asked().unwrap();
    let after_level = HeroShown {
        skills: [4, 4, 2, 1],
        morale: 1,
        luck: 1,
    };
    r.add_level(&level, &[], Some(after_level));
    assert!(r.at(1300).unwrap().drawn.message.is_none());
    assert_eq!(status(&mut r, 1300), ([4, 4, 2, 1], 1, 1));
}

/// The hero's walk east onto a find whose question is a window of the host's (E24 M6 T1c2).
fn windowed() -> Start {
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(vec![east_walk()]);
    start.host = Some(Hosted {
        reaches: [(0, 0), (1, 0), (1, 1), (1, 2)]
            .map(|(walks, answers)| {
                let reach = if walks == 0 {
                    east_reach()
                } else {
                    Arc::default()
                };
                (
                    Stand {
                        answers,
                        ..stand(walks)
                    },
                    reach,
                )
            })
            .to_vec(),
        ..Hosted::default()
    });
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    start.finds = vec![Found {
        marked: None,
        at: at(21, 17),
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: Some(Question {
            window: true,
            shipyard: None,
            hosted: Some(0),
            asked: laid("OPEN?", Style::OkCancel),
            chooses: false,
            yes: None,
            no: None,
            attacker: None,
            second: None,
        }),
        flag: None,
        fight: None,
        walk: Some(0),
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    }];
    start
}

#[test]
fn a_purchase_that_leaves_its_window_open_shows_the_hero_s_army_at_once() {
    // E24 M6 T9 (design-m6 §6.57; `recruit_dialog_proc` 0x550CDE): the status window alone, at
    // the purchase's millisecond, forced over the kind it shows; the resources wait for the close.
    let mut start = windowed();
    let status = Status::Hero(hero_status(1, false, 5));
    start.kingdom.status = Some(status.clone());
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.give(1, Action::Click(tile(21, 17)));
    r.give(2, Action::Click(tile(21, 17)));
    r.at(900).unwrap();
    let asked = r.answer_asked().unwrap();
    let before = r.at(asked.at + 1).unwrap();
    assert_eq!(before.drawn.kingdom.status, Some(status));
    let mut army = hero_status(1, false, 5).army;
    army[2] = Some(Stack {
        creature: 32,
        count: 4,
    });
    let gain = Gain {
        army,
        slotted: true,
        ..Gain::default()
    };
    r.at(2000).unwrap();
    r.enlist(1500, gain);
    let shown = r.at(1499).unwrap();
    assert_eq!(shown.drawn.kingdom.status, before.drawn.kingdom.status);
    let shown = r.at(1500).unwrap();
    assert_eq!(shown.t, 1500);
    let Some(Status::Hero(hero)) = &shown.drawn.kingdom.status else {
        panic!("{:?}", shown.drawn.kingdom.status);
    };
    assert_eq!(hero.army, army);
    assert_eq!(
        shown.drawn.kingdom.resources,
        before.drawn.kingdom.resources
    );
    assert_eq!(r.answer_asked(), Some(asked));
    // A gift told over the window (design-m6 §6.60): the resource bar alone.
    let gift = Gain {
        resources: [0, 0, 0, 0, 0, 0, 500],
        ..Gain::default()
    };
    r.enlist(1600, gift);
    let given = r.at(1600).unwrap().drawn;
    assert_eq!(given.kingdom.status, shown.drawn.kingdom.status);
    let gold = |drawn: &Draw| drawn.kingdom.resources[6];
    assert_eq!(gold(&given), gold(&shown.drawn) + 500);
    // A loop started afresh with it (the window's headless check) shows the same.
    if let Some(host) = &mut start.host {
        host.enlisted.push((1500, gain));
    }
    let mut again = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    again.give(1, Action::Click(tile(21, 17)));
    again.give(2, Action::Click(tile(21, 17)));
    assert_eq!(again.at(1500).unwrap().drawn, shown.drawn);
}

#[test]
fn a_window_s_question_asks_its_answer_at_once_with_no_box() {
    // E24 M6 T1c2 (design §6.3): the visit's question the host's window (the army dialog):
    // live and hosted, no box, its OK's answer asked at its opening; the map still until the
    // host closes its window and answers.
    let start = windowed();
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    let click = Action::Click(tile(21, 17));
    r.give(1, click);
    r.give(2, click);
    // At the walk's end: no box, the OK's answer asked.
    assert!(r.at(900).unwrap().drawn.message.is_none());
    let asked = r.answer_asked().unwrap();
    assert_eq!(
        asked.asked,
        AnswerKey {
            find: 0,
            nth: 0,
            pick: Pick::Yes,
        }
    );
    // The map stands still under the window: no change after the ask.
    let still = r.at(asked.at + 1).unwrap().t;
    assert_eq!(r.after(still, 2000).unwrap().map(|c| c.t), None);
    // Closed by the host at 2500, answered: the visit over, the map drawn whole there.
    let closing = Closing {
        at: 2500,
        point: [400, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    r.close_dialog(asked.at, Some(closing));
    r.add_answer(asked, &Answer::default(), &[]);
    assert_eq!(r.answer_asked(), None);
    assert!(r.at(2600).unwrap().drawn.message.is_none());
    // A window the host could not open (E24 M6 T8, design-m6 §6.50): the question's box in its
    // place, its OK then asking the answer as any hosted question's; given, the visit over. A
    // loop started afresh from the facts (the window's headless check) shows the same.
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.give(1, click);
    r.give(2, click);
    assert!(r.at(900).unwrap().drawn.message.is_none());
    let asked = r.answer_asked().unwrap();
    r.window_failed(asked);
    let boxed = r.at(900).unwrap().drawn.message;
    assert_eq!(boxed, Some(laid("OPEN?", Style::OkCancel)));
    assert_eq!(r.answer_asked(), None);
    r.give(1000, Action::BoxKey(Key::Ok));
    r.give(1010, Action::BoxKeyUp(Key::Ok));
    assert!(r.at(1100).is_ok());
    let again = r.answer_asked().unwrap();
    assert_eq!((again.at, again.asked), (1010, asked.asked));
    r.add_answer(again, &Answer::default(), &[]);
    assert!(r.at(1100).unwrap().drawn.message.is_none());
    assert_eq!(r.answer_asked(), None);
    let mut known = start.clone();
    if let Some(host) = &mut known.host {
        host.unopened.push((0, 0));
    }
    let mut afresh = Replay::new(rules(Bugs::Fixed), &known, BTreeMap::new()).unwrap();
    afresh.give(1, click);
    afresh.give(2, click);
    assert_eq!(afresh.at(900).unwrap().drawn.message, boxed);
    // Without a host's facts it changes nothing but the question.
    let mut bare = start.clone();
    bare.host = None;
    let mut l = Loop::start(rules(Bugs::Fixed), &bare).unwrap();
    l.window_failed(asked.asked);
    assert!(l.host.is_none());
    // A question not the host's opens its box as before.
    let mut start = start.clone();
    if let Some(question) = &mut start.finds[0].ask {
        question.hosted = None;
    }
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.give(1, click);
    r.give(2, click);
    assert!(r.at(900).unwrap().drawn.message.is_some());
}

#[test]
fn a_visit_s_level_ups_and_no_box_open_at_its_walk_s_end() {
    // E24 M5 T4b (design §5.27): the Tree of Knowledge's free level, live: no box, its level-up's
    // dialog at the walk's end, the visit over at its close.
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(vec![east_walk()]);
    start.host = Some(Hosted {
        reaches: [0, 1].map(|walks| (stand(walks), east_reach())).to_vec(),
        ..Hosted::default()
    });
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    start.finds = vec![Found {
        marked: None,
        at: at(21, 17),
        first: Vec::new(),
        again: None,
        gain: Gain {
            experience: 1000,
            ..Gain::default()
        },
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        fight: None,
        walk: Some(0),
        levels: vec![LevelBox {
            hosted: false,
            ..hosted_level()
        }],
        town: None,
        thieves: None,
        puzzle: false,
    }];
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let click = Action::Click(tile(21, 17));
    l.run(1, &[click]).unwrap();
    l.run(2, &[click]).unwrap();
    for t in 3..=900 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.boxed.is_some());
    l.run(901, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
        .unwrap();
    assert!(l.boxed.is_none());
    assert_eq!(l.level_asked(), None);
}

/// A walk's (`walk` of a record's) find: a hero's entry into the fixture's town, its first object.
pub(super) fn entry(walk: usize) -> Found {
    Found {
        marked: None,
        at: at(3, 2),
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        fight: None,
        walk: Some(walk),
        levels: Vec::new(),
        town: Some(0),
        thieves: None,
        puzzle: false,
    }
}

#[test]
fn a_heros_entry_into_a_town_asks_the_hosted_town_screen_its_close_ends_the_visit() {
    // E24 M7 T3a2 (design §7.21): a live walk ending on a town of the viewer's entrance, with a
    // host that takes the town screen: the screen asked at the walk's end in place of the notice
    // (no box), the visit's end at the close; a run again from the close given at the start asks
    // nothing and ends the visit there too; without the host's towns the notice shows.
    use crate::reach::{Closing, TownAsked, TownOpened};
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(vec![east_walk()]);
    let host = Hosted {
        reaches: [0, 1].map(|walks| (stand(walks), east_reach())).to_vec(),
        towns: true,
        ..Hosted::default()
    };
    start.host = Some(host.clone());
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    start.finds = vec![Found {
        marked: None,
        at: at(21, 17),
        first: vec![(laid("TOWN.", Style::Ok), Gain::default())],
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        fight: None,
        walk: Some(0),
        levels: Vec::new(),
        town: Some(7),
        thieves: None,
        puzzle: false,
    }];
    let walk = |l: &mut Loop| {
        let click = Action::Click(tile(21, 17));
        l.run(1, &[click]).unwrap();
        l.run(2, &[click]).unwrap();
        for t in 3..=900 {
            l.run(t, &[]).unwrap();
        }
    };
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    walk(&mut l);
    let asked = l.town_asked().unwrap();
    assert_eq!(asked.opened, TownOpened::Entered(7));
    assert!(l.boxed.is_none() && l.entered == Some((asked.at, 0)));
    let closing = Closing {
        at: 950,
        point: [700, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    l.close_town(asked.at, Some(closing.clone()));
    for t in 901..=950 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.entered.is_none() && l.boxed.is_none() && !l.under_dialog(951));
    // Again with the close given at the start: nothing asked, the visit ended at the close.
    start.host = Some(Hosted {
        closed: vec![asked.at],
        closes: vec![(asked.at, closing)],
        ..host
    });
    let mut again = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    walk(&mut again);
    assert_eq!(again.town_asked(), None::<TownAsked>);
    assert_eq!(again.entered, Some((asked.at, 0)));
    for t in 901..=950 {
        again.run(t, &[]).unwrap();
    }
    assert!(again.entered.is_none());
    // Without the host's towns: the notice's box at the walk's end.
    start.host = Some(Hosted {
        reaches: [0, 1].map(|walks| (stand(walks), east_reach())).to_vec(),
        ..Hosted::default()
    });
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    walk(&mut l);
    assert!(l.boxed.is_some() && l.town_asked().is_none() && l.entered.is_none());
}

#[test]
fn a_den_of_thieves_box_asks_the_hosted_guild_its_close_ends_the_visit() {
    // E24 M7 T6b4 (design-m7 §7.44): a live walk ending on a Den of Thieves with a host that takes
    // its window: ADVEVENT 142's box at the walk's end, the window asked at its close (the guild
    // the visit told), the visit's end at the window's close; a run again from the close given at
    // the start asks nothing and ends the visit there too; without the host's window the box's
    // close ends the visit; the replay asks and closes it as the loop does.
    use crate::reach::{Closing, ThievesAsked};
    use h3_protocol::wire::game::ThievesGuild;
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(vec![east_walk()]);
    let guild = Arc::new(ThievesGuild::at(5));
    let host = Hosted {
        reaches: [0, 1].map(|walks| (stand(walks), east_reach())).to_vec(),
        thieves: true,
        ..Hosted::default()
    };
    start.host = Some(host.clone());
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    start.finds = vec![Found {
        marked: None,
        at: at(21, 17),
        first: vec![(laid("DEN.", Style::Ok), Gain::default())],
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        fight: None,
        walk: Some(0),
        levels: Vec::new(),
        town: None,
        thieves: Some(Arc::clone(&guild)),
        puzzle: false,
    }];
    let walk = |l: &mut Loop| {
        let click = Action::Click(tile(21, 17));
        l.run(1, &[click]).unwrap();
        l.run(2, &[click]).unwrap();
        for t in 3..=900 {
            l.run(t, &[]).unwrap();
        }
        assert!(l.boxed.is_some());
        l.run(901, &[Action::BoxKey(Key::Ok), Action::BoxKeyUp(Key::Ok)])
            .unwrap();
    };
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    walk(&mut l);
    let asked = l.thieves_asked().cloned().unwrap();
    assert_eq!(
        asked,
        ThievesAsked {
            at: 901,
            guild: Arc::clone(&guild)
        }
    );
    assert!(l.boxed.is_none() && l.entered == Some((901, 0)) && l.under_dialog(902));
    // Another millisecond's close leaves it; its own clears it.
    l.close_thieves(900, None);
    assert!(l.thieves_asked().is_some());
    let closing = Closing {
        at: 950,
        point: [700, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    l.close_thieves(901, Some(closing.clone()));
    assert!(l.thieves_asked().is_none());
    for t in 902..=950 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.entered.is_none() && l.boxed.is_none() && !l.under_dialog(951));
    // Again with the close given at the start: nothing asked, the visit ended at the close.
    let closed = Hosted {
        closed: vec![901],
        closes: vec![(901, closing.clone())],
        ..host.clone()
    };
    start.host = Some(closed.clone());
    let mut again = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    walk(&mut again);
    assert!(again.thieves_asked().is_none());
    assert_eq!(again.entered, Some((901, 0)));
    for t in 902..=950 {
        again.run(t, &[]).unwrap();
    }
    assert!(again.entered.is_none());
    // Through the replay: asked as the loop asks it, closed by the host.
    start.host = Some(host);
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    let click = Action::Click(tile(21, 17));
    replay.give(1, click);
    replay.give(2, click);
    replay.give(901, Action::BoxKey(Key::Ok));
    replay.give(901, Action::BoxKeyUp(Key::Ok));
    assert!(replay.at(905).is_ok());
    assert_eq!(replay.thieves_asked().map(|a| a.at), Some(901));
    replay.close_thieves(901, None);
    assert!(replay.thieves_asked().is_none());
    replay.close_thieves(901, Some(closing));
    assert!(replay.at(960).is_ok());
    // Without the host's window: the box's close ends the visit, nothing asked.
    start.host = Some(Hosted {
        thieves: false,
        ..closed
    });
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    walk(&mut l);
    assert!(l.thieves_asked().is_none() && l.entered.is_none() && l.boxed.is_none());
}

#[test]
fn an_entrys_close_tells_what_its_visits_rest_cannot_play() {
    // E24 M7 T3a2: the find's rest after the town screen's close refuses as after its last box
    // (a recording's level its facts lack, `Unplayable::LevelUp`).
    use crate::reach::Closing;
    let (start, _, _, _) = choosing("choose-lists");
    let mut l = Loop::start(rules(Bugs::Original), &start).unwrap();
    let closing = Closing {
        at: 5,
        point: [700, 300],
        told: None,
        select: None,
        after: None,
        music: None,
    };
    l.host = Some(Arc::new(Hosted {
        towns: true,
        closes: vec![(3, closing)],
        ..Hosted::default()
    }));
    l.finds = Arc::new(vec![Found {
        marked: None,
        at: at(1, 1),
        first: Vec::new(),
        again: None,
        gain: Gain {
            experience: 5000,
            ..Gain::default()
        },
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        fight: None,
        walk: None,
        levels: Vec::new(),
        town: Some(7),
        thieves: None,
        puzzle: false,
    }]);
    l.entered = Some((3, 0));
    (l.experience, l.experienced) = (Some(0), l.index);
    l.run(4, &[]).unwrap();
    assert!(matches!(l.run(5, &[]), Err(Unplayable::LevelUp(_))));
}

#[test]
fn space_on_an_entrance_asks_the_host_its_revisit() {
    // E24 M5 T4b (design §5.27): the hero on the monster's entrance (`hovering`'s (5, 4)), live
    // with a host: Space asks the engine's revisit; given its find, told (its box); given none,
    // nothing; the next Space (a new stand) asks again.
    let mut l = hovering(true, Bugs::Fixed);
    l.index = Some(0);
    l.moves = Some(Arc::new(Vec::new()));
    let reaches = (0..3).map(|answers| {
        (
            Stand {
                answers,
                ..stand(0)
            },
            Arc::default(),
        )
    });
    l.host = Some(Arc::new(Hosted {
        reaches: reaches.collect(),
        ..Hosted::default()
    }));
    let hero = l.hero.as_mut().unwrap();
    hero.at = at(5, 4);
    let before = l.clone();
    l.run(1, &[Action::Visit]).unwrap();
    let asked = l.revisit_asked().unwrap();
    assert_eq!(
        asked,
        RevisitAsked {
            at: 1,
            stand: stand(0)
        }
    );
    assert!(l.boxed.is_none());
    // Given a find with a box: told at once.
    let found = Found {
        marked: None,
        at: at(5, 4),
        first: vec![(laid("AGAIN.", Style::Ok), Gain::default())],
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        fight: None,
        walk: Some(crate::engine::REVISIT),
        levels: Vec::new(),
        town: None,
        thieves: None,
        puzzle: false,
    };
    let mut told = before.clone();
    told.add_revisit(&asked, Some(&found));
    assert_eq!(told.revisit_asked(), None);
    told.run(1, &[Action::Visit]).unwrap();
    assert!(told.boxed.is_some());
    // Given none: no box, its end's quest log and resource bar the engine's all the same (R-l1-7,
    // R-l9-6); Space again, a new stand, asked again.
    let mut l = before;
    l.add_revisit(&asked, None);
    l.log_lit(1, true);
    l.treasury(1, [7, 0, 0, 0, 0, 0, 0]);
    l.run(1, &[Action::Visit]).unwrap();
    assert!((l.boxed.is_none(), l.revisit_asked()) == (true, None));
    assert!(l.drawn().kingdom.quests && l.drawn().kingdom.resources[0] == 7);
    l.run(2, &[Action::Visit]).unwrap();
    let again = Stand {
        answers: 1,
        ..stand(0)
    };
    assert_eq!(l.revisit_asked().map(|a| a.stand), Some(again));
}

#[test]
fn a_record_s_space_tells_its_own_visits_one_after_another() {
    // R-l1-8 (`MCL-STUB-156` lifted): a record shown without a host: each Space the record's next
    // revisit, told by its key; one that told nothing, nothing.
    let mut l = hovering(true, Bugs::Fixed);
    l.index = Some(0);
    l.moves = Some(Arc::new(Vec::new()));
    l.live = false;
    l.hero.as_mut().unwrap().at = at(5, 4);
    let found = |k: usize, text: &str| Found {
        first: vec![(laid(text, Style::Ok), Gain::default())],
        walk: Some(crate::engine::REVISIT + k),
        ..Found::bare(at(5, 4))
    };
    l.finds = Arc::new(vec![found(2, "THIRD."), found(0, "FIRST.")]);
    // The Quest Log's button by the logs the session told (E24 L9b): the first visit's, the second
    // told none, the third's.
    l.took = Arc::new(Took {
        logs: vec![
            (crate::engine::REVISIT, true),
            (crate::engine::REVISIT + 2, false),
        ],
        ..Took::default()
    });
    let mut lit = Vec::new();
    let mut shown = Vec::new();
    for t in [1, 10, 20] {
        l.run(t, &[Action::Visit]).unwrap();
        shown.push(l.drawn().message.clone());
        // (With no box open Enter is the map's own: E24 L11.)
        if l.drawn().message.is_some() {
            l.run(t + 1, &[Action::BoxKey(Key::Ok)]).unwrap();
            l.run(t + 2, &[Action::BoxKeyUp(Key::Ok)]).unwrap();
        }
        lit.push(l.drawn().kingdom.quests);
    }
    let told = |text: &str| Some(laid(text, Style::Ok));
    assert_eq!(shown, [told("FIRST."), None, told("THIRD.")]);
    assert_eq!(lit, [true, true, false]);
    // Without a hero it is taken all the same.
    l.hero = None;
    l.run(30, &[Action::Visit]).unwrap();
    assert_eq!(l.revisits, 4);
}

#[test]
fn a_replay_passes_a_revisit_to_its_loops() {
    // E24 M5 T4b: the replay's revisit is its loops' (the loop's own test: Space through the
    // host), the loop run again from before it.
    let mut start = hovering_start(true);
    start.index = Some(0);
    start.moves = Some(Vec::new());
    start.host = Some(Hosted::default());
    let mut r = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    r.at(5).unwrap();
    assert_eq!(r.revisit_asked(), None);
    let asked = RevisitAsked {
        at: 3,
        stand: stand(0),
    };
    r.add_revisit(&asked, None);
    assert_eq!(r.revisit_asked(), None);
    assert!(r.at(10).unwrap().drawn.message.is_none());
}

#[test]
fn a_message_during_a_whole_walk_of_the_engine_s_waits_for_its_end() {
    // A walk the engine took whole (a record's: E24 M5 T8's checkpoint) is walked whole, a message
    // given on the way waiting; one its last step finds with nothing to visit there is taken and not
    // handled, as the original's (0x407FA7; E24's last task, L7). A streamed one's: `streamed`.
    let click = Action::Click(tile(21, 17));
    let south = Action::Step(Direction::South);
    let mut l = hosted();
    l.add_reach(stand(0), &east_reach());
    l.run(1, &[click]).unwrap();
    l.add_walks(&[east_walk()], &[]);
    l.run(2, &[click]).unwrap();
    // Mouse moves before it are dropped, as a walk's other messages are.
    l.run(3, &[Action::Pointer(tile(20, 20)), south]).unwrap();
    assert_eq!(l.moving.as_ref().map(|m| m.queued.len()), Some(2));
    for t in 4..=401 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.moving.as_ref().map(|m| m.queued.len()), Some(1));
    for t in 402..=600 {
        l.run(t, &[]).unwrap();
    }
    let s = l.state(600);
    assert_eq!((s.hero.unwrap().at, s.points), (at(21, 17), Some(1160)));
    assert_eq!((l.walk_asked(), l.step_asked()), (None, None));
}

/// A hero's status window with `count` creatures of type 0 in its first slot.
pub(super) fn hero_status(hero: u8, own_name: bool, count: i32) -> HeroStatus {
    let mut army = [None; 7];
    army[0] = Some(Stack { creature: 0, count });
    HeroStatus {
        hero,
        own_name,
        skills: [0; 4],
        morale: 0,
        luck: 0,
        army,
        mana: None,
    }
}

/// Red's town's status window with `count` creatures of type 1 in its garrison's first slot.
pub(super) fn town_status(count: i32) -> crate::live::TownStatus {
    let mut army = [None; 7];
    army[0] = Some(Stack { creature: 1, count });
    crate::live::TownStatus {
        name: crate::live::TownName::Record(5),
        buildings: 0,
        garrison: false,
        army,
        silo: Vec::new(),
        income: 500,
    }
}

/// Red's town listed with [`town_status`]'s window of `count` creatures.
fn town_listed(count: i32) -> TownListed {
    TownListed {
        row: KingdomTown::default(),
        chosen: ChosenTown {
            at: at(3, 2),
            status: town_status(count),
        },
    }
}

/// `hovering`'s live start (E24 M7 T3b2a) with the mouse-over's three heroes among the loop's: Red's
/// A (record 16, at (4, 3), its path one arrow) and B (20, at (7, 3), its own name) in Red's list
/// with A selected, Blue's C (32, at (3, 2)); Red's town chosen at (3, 2).
pub(super) fn town_start() -> Start {
    let mut start = hovering_start(true);
    start.heroes = [(4, 3), (7, 3), (3, 2)]
        .map(|(x, y)| Hero {
            at: at(x, y),
            facing: Direction::South,
        })
        .to_vec();
    start.index = Some(0);
    start.hero = Some(start.heroes[0]);
    let path = vec![Arrow {
        at: at(5, 3),
        arrow: 1,
    }];
    start.chosen = Chosen {
        heroes: vec![
            Some(ChosenHero {
                hero: 0,
                status: hero_status(16, false, 10),
                path: path.clone(),
            }),
            Some(ChosenHero {
                hero: 1,
                status: hero_status(20, true, 20),
                path: Vec::new(),
            }),
        ],
        towns: vec![Some(ChosenTown {
            at: at(3, 2),
            status: town_status(30),
        })],
    };
    start.kingdom.status = Some(Status::Hero(hero_status(16, false, 10)));
    start.path = path;
    start
}

/// `start`'s loop with its town screen asked at 10 and closed at 20 with `after`, its visitor's
/// tile `select`, run to the close.
fn town_closed(start: &Start, after: TownAfter, select: Option<[i32; 3]>) -> Loop {
    town_closed_with(start, after, select, Vec::new())
}

/// [`town_closed`] with the `reaches` the host gave.
pub(super) fn town_closed_with(
    start: &Start,
    after: TownAfter,
    select: Option<[i32; 3]>,
    reaches: Vec<(Stand, Arc<Reach>)>,
) -> Loop {
    let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
    let closing = Closing {
        at: 20,
        point: PARK,
        told: None,
        select,
        after: Some(Arc::new(after)),
        music: None,
    };
    l.host = Some(Arc::new(Hosted {
        towns: true,
        closed: vec![10],
        closes: vec![(10, closing)],
        reaches,
        ..Hosted::default()
    }));
    for t in 1..=20 {
        l.run(t, &[]).unwrap();
    }
    l
}

/// `start`'s loop with its hero screen asked at 10 and closed at 20 with `after` (E24 M6 T3c1b),
/// run to `to`.
fn hero_closed(start: &Start, after: &TownAfter, to: u32) -> Loop {
    let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
    let closing = Closing {
        at: 20,
        point: PARK,
        told: None,
        select: None,
        after: Some(Arc::new(after.clone())),
        music: None,
    };
    l.host = Some(Arc::new(Hosted {
        heroes: true,
        closed: vec![10],
        closes: vec![(10, closing)],
        ..Hosted::default()
    }));
    for t in 1..=to {
        l.run(t, &[]).unwrap();
    }
    l
}

#[test]
fn the_dismissed_hero_dissolves_off_the_map_then_the_close_updates_the_map() {
    // E24 M6 T3c1b (design-m6 §6.11): the selected A dismissed at the hero screen's close: its
    // slot out of the list at once and off the map and the mouse-over, none selected, the view
    // dissolving (the cursor hidden); at the dissolve's end the minimap, the lists and the close's
    // whole update (the date's window, B's army after), the cursor shown.
    let start = town_start();
    let after = TownAfter {
        gone: vec![16],
        came: Vec::new(),
        heroes: vec![(20, row(700), hero_status(20, true, 25))],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: Some(16),
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = hero_closed(&start, &after, 20);
    assert_eq!(l.left, [0]);
    assert_eq!((l.index, l.hero, l.lifted), (None, None, false));
    assert_eq!(l.kingdom.selected, Selected::None);
    assert_eq!(l.kingdom.heroes, [row(700)]);
    assert!(l.dissolving.is_some() && !l.cursor.shown);
    assert_eq!(l.hover.as_ref().unwrap().hero_at(at(4, 3)), None);
    assert_eq!(l.drawn().kingdom.heroes, [row(700)]);
    let end = 20 + l.rules.finds.dissolve_ms * DISSOLVE_STEPS + 1;
    let l = hero_closed(&start, &after, end);
    assert!(l.dissolving.is_none() && l.cursor.shown);
    assert_eq!(l.left, [0]);
    assert!(matches!(l.kingdom.status, Some(Status::Date(_))));
    assert_eq!(
        l.chosen.heroes,
        [Some(ChosenHero {
            hero: 1,
            status: hero_status(20, true, 25),
            path: Vec::new(),
        })]
    );
    assert_eq!(l.asked, 0);
    assert_eq!(l.drawn().minimap.hero, None);
    // B dismissed from A's screen's list (a kingdom row's): A stays selected, its slot now the
    // first; B off the map.
    let after = TownAfter {
        gone: vec![20],
        came: Vec::new(),
        heroes: vec![(16, row(5), hero_status(16, false, 10))],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: Some(20),
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = hero_closed(&start, &after, end);
    assert_eq!(l.left, [1]);
    assert_eq!((l.index, l.kingdom.selected), (Some(0), Selected::Hero(0)));
    assert_eq!(l.kingdom.heroes, [row(5)]);
    // A lifted, its path no longer shown, kept for its next choice (`path_cancel` 0x419300).
    assert!(l.lifted && l.path.is_empty());
    assert_eq!(l.chosen.heroes[0].as_ref().unwrap().path.len(), 1);
    // A hero the map does not hold: nothing leaves, the dissolve runs over the view as it is.
    let after = TownAfter {
        heroes: vec![
            (16, row(5), hero_status(16, false, 10)),
            (20, row(6), hero_status(20, true, 20)),
        ],
        dismissed: Some(99),
        boats: Vec::new(),
        ..TownAfter::default()
    };
    let l = hero_closed(&start, &after, 20);
    assert!(l.left.is_empty() && l.dissolving.is_some());
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    // A hero leaving a loop without the mouse-over's facts: off the map and the selection alone.
    let mut bare = start;
    bare.hover = None;
    let mut l = Loop::start(rules(Bugs::Fixed), &bare).unwrap();
    l.leave(0);
    assert_eq!((l.left.as_slice(), l.index), (&[0][..], None));
}

fn row(points: i32) -> KingdomHero {
    KingdomHero {
        points,
        ..KingdomHero::default()
    }
}

#[test]
fn a_dismissed_hero_s_hint_leaves_with_it() {
    // E24 M6 T9 (design-m6 §6.59, recorded: `dismiss`): the status bar is empty while the hero
    // dissolves, not its hint of before the screen; then the mouse's item's hint again (MCL-Q22
    // (b)), over the view the tile's: none where the hero stood, another hero's. The original's
    // own bar stays empty there.
    let after = TownAfter {
        gone: vec![16],
        heroes: vec![(20, row(700), hero_status(20, true, 25))],
        towns: vec![town_listed(5)],
        dismissed: Some(16),
        ..TownAfter::default()
    };
    let end = 20 + rules(Bugs::Fixed).finds.dissolve_ms * DISSOLVE_STEPS + 1;
    // The view centred on the hero before it goes: its tile the view's middle (9, 8), the other
    // hero's three columns right of it.
    for (bugs, point, told) in [
        (Bugs::Fixed, PARK, true),
        (Bugs::Fixed, on(9, 8), false),
        (Bugs::Fixed, on(12, 8), true),
        (Bugs::Original, on(12, 8), false),
    ] {
        let mut l = Loop::start(rules(bugs), &town_start()).unwrap();
        l.run(1, &[Action::Pointer(on(4, 3))]).unwrap();
        // Lifted already in the first case (as after a walk): the view stays where it is.
        l.lifted = point == PARK;
        let before = l.drawn().hint.clone();
        assert_ne!(before, Hint::Empty);
        let closing = Closing {
            at: 20,
            point,
            told: None,
            select: None,
            after: Some(Arc::new(after.clone())),
            music: None,
        };
        l.host = Some(Arc::new(Hosted {
            heroes: true,
            closed: vec![10],
            closes: vec![(10, closing)],
            ..Hosted::default()
        }));
        for t in 2..=end {
            l.run(t, &[]).unwrap();
            if let Some(dissolving) = &l.dissolving {
                // The hero lifted in the picture dissolved, gone from the one below it.
                assert_eq!(dissolving.before.hint, Hint::Empty, "{t}");
                assert!(dissolving.before.lifted.is_some() && l.drawn().lifted.is_none());
            }
        }
        assert!(l.dissolving.is_none());
        assert_eq!(l.view.x == 0, point == PARK);
        assert_ne!(l.drawn().hint, before, "{bugs:?} {point:?}");
        assert_eq!(l.drawn().hint != Hint::Empty, told, "{bugs:?} {point:?}");
    }
}

#[test]
fn the_visitor_into_the_garrison_leaves_the_map_and_the_list_at_the_close() {
    // E24 M7 T3b2a (design-m7 §7.23): the selected visitor A gone into the garrison: off the map,
    // the mouse-over and the list, none selected (the date's window built), B's slot the first
    // with its army after and its path; the town's window the screen's after. A record index
    // that stands nowhere is passed over.
    let start = town_start();
    let after = TownAfter {
        gone: vec![16, 99],
        came: Vec::new(),
        heroes: vec![(20, row(700), hero_status(20, true, 25))],
        towns: vec![town_listed(5)],
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = town_closed(&start, after, None);
    assert_eq!(l.left, [0]);
    assert_eq!((l.index, l.hero, l.lifted), (None, None, false));
    assert!(l.path.is_empty());
    assert_eq!(l.kingdom.selected, Selected::None);
    assert!(l.buttons.left);
    assert_eq!(l.kingdom.heroes, [row(700)]);
    assert_eq!(
        l.chosen.heroes,
        [Some(ChosenHero {
            hero: 1,
            status: hero_status(20, true, 25),
            path: Vec::new(),
        })]
    );
    assert_eq!(l.chosen.towns[0].as_ref().unwrap().status, town_status(5));
    assert!(matches!(l.kingdom.status, Some(Status::Date(_))));
    assert_eq!(l.asked, 0);
    let hover = l.hover.as_ref().unwrap();
    assert_eq!(hover.hero_at(at(4, 3)), None);
    assert_eq!(hover.hero_at(at(7, 3)), Some(20));
    assert_eq!(hover.facts().hero_list, [(20, 3, true)]);
    let drawn = l.drawn();
    assert_eq!(drawn.left, [0]);
    assert_eq!(drawn.kingdom.heroes, [row(700)]);
    assert_eq!(drawn.minimap.hero, None);
}

#[test]
fn a_hero_the_castle_gate_sent_stands_at_the_other_entrance_from_the_close() {
    // E24 M7 T6e4 (design-m7 §7.81): the selected A sent from (4, 3) to (20, 20): the same map
    // hero there facing as it did, still selected, its path from the old tile gone and move hero
    // disabled, the mouse-over's hero with it, the tiles round it explored; chosen again by the
    // town's visitor's tile. One not on the map passed over.
    let start = town_start();
    let after = TownAfter {
        heroes: vec![
            (16, row(5), hero_status(16, false, 10)),
            (20, row(6), hero_status(20, true, 20)),
        ],
        moved: vec![(16, at(20, 20)), (99, at(1, 1))],
        revealed: vec![at(20, 21)],
        ..TownAfter::default()
    };
    for select in [None, Some([20, 20, 0])] {
        let l = town_closed(&start, after.clone(), select);
        assert_eq!((l.index, l.kingdom.selected), (Some(0), Selected::Hero(0)));
        let hero = l.hero.unwrap();
        assert_eq!((hero.at, hero.facing), (at(20, 20), Direction::South));
        assert_eq!(l.heroes[0].at, at(20, 20));
        assert!(l.path.is_empty() && !l.buttons.move_hero);
        assert!(l.left.is_empty());
        assert!(l.walked_tiles.contains(&at(20, 21)));
        assert_eq!(l.answers_taken, 1, "its reach asked again, by the close");
        let l = town_closed(&start, after.clone(), Some([4, 3, 0]));
        assert_eq!(l.index, Some(0), "no hero on the old tile");
    }
    // The other hero sent: the selected one and its path as they were.
    let other = TownAfter {
        moved: vec![(20, at(20, 20))],
        ..after
    };
    let l = town_closed(&start, other, None);
    assert_eq!((l.index, l.hero.unwrap().at), (Some(0), at(4, 3)));
    assert!(!l.path.is_empty());
    assert_eq!(l.heroes[1].at, at(20, 20));
}

/// A Castle Gate's close (E24 M7 T9): the hero of record `id` at (7, 5) now, both in Red's list.
pub(super) fn gate_after(id: u8) -> TownAfter {
    TownAfter {
        heroes: vec![
            (16, row(5), hero_status(16, false, 10)),
            (20, row(6), hero_status(20, true, 20)),
        ],
        moved: vec![(id, at(7, 5))],
        ..TownAfter::default()
    }
}

#[test]
fn a_hero_the_castle_gate_sent_has_its_path_laid_again_to_its_destination() {
    // E24 M7 T9 (design-m7 §7.98): `hero_relocate` keeps the destination (+0x35), so the close's
    // choice lays the path from the other entrance: the host's reach there asked at the close,
    // then the path shown with move hero by its arrows. A's path shown and B's kept one.
    // Since E24 M8 (design-m8 §8.62) from the destinations every choice makes its path from.
    let mut start = town_start();
    start.chosen.heroes[1].as_mut().unwrap().path = vec![arrow(8, 3, 26), arrow(9, 3, 1)];
    start.host = Some(Hosted {
        goals: vec![(16, at(5, 3)), (20, at(9, 3))],
        ..Hosted::default()
    });
    let select = Some([7, 5, 0]);
    for (id, hero, by, to) in [(16, 0, at(6, 4), at(5, 3)), (20, 1, at(8, 4), at(9, 3))] {
        let there = Stand {
            hero,
            answers: 1,
            ..stand(0)
        };
        let asking = town_closed(&start, gate_after(id), select);
        assert_eq!(asking.reach_asked(), Some((20, there)));
        assert!(asking.path.is_empty() && !asking.buttons.move_hero);
        let laid = |arrows: Vec<Arrow>| {
            let reach = Reach {
                paths: vec![vec![arrow(7, 6, 1)], arrows],
                ..Reach::default()
            };
            let reaches = vec![(there, Arc::new(reach))];
            town_closed_with(&start, gate_after(id), select, reaches)
        };
        let l = laid(vec![
            Arrow { at: by, arrow: 10 },
            Arrow { at: to, arrow: 1 },
        ]);
        assert_eq!(l.index, Some(hero));
        assert_eq!(
            l.path.iter().map(|(_, a)| a.at).collect::<Vec<_>>(),
            [by, to]
        );
        assert!(l.buttons.move_hero);
        // Its destination out of reach from there: none.
        let l = laid(Vec::new());
        assert!(l.path.is_empty() && !l.buttons.move_hero);
    }
}

#[test]
fn a_hero_the_castle_gate_alone_selected_is_shown_with_the_buttons_as_they_were() {
    // E24 M7 T9 (design-m7 §7.98): no visitor in the town shown last: the gate's `hero_select`
    // with its last flag clear draws no button, lays no path and asks no music, and the close
    // chooses none: Sleep and Cast a Spell stay disabled where a town was selected at the opening,
    // until the next choice; enabled where a hero was.
    let unshown = TownAfter {
        unshown: true,
        ..gate_after(20)
    };
    let select = Some([7, 5, 0]);
    let mut town = town_start();
    town.sound = Some(crate::sound::tests::sound(crate::sound::tests::tiles(
        8,
        |_, _| 2,
        |_, _| None,
    )));
    let hero = town_closed(&town, unshown.clone(), select);
    town.kingdom.selected = Selected::Town(0);
    (town.index, town.hero, town.path) = (None, None, Vec::new());
    let mut l = town_closed(&town, unshown.clone(), select);
    for (l, off) in [(&hero, false), (&l, true)] {
        assert_eq!((l.index, l.kingdom.selected), (Some(1), Selected::Hero(1)));
        assert_eq!((l.buttons.off, l.reach_asked()), (off, None));
        let disabled = panels::disabled(&l.kingdom, l.buttons, 1);
        assert_eq!((disabled[2].1, disabled[4].1), (off, off));
    }
    // The same without sound.
    town.sound = None;
    assert!(town_closed(&town, unshown.clone(), select).buttons.off);
    // The next choice draws them.
    let chosen = l.chosen_hero(0).cloned().unwrap();
    l.choose_hero(21, 0, chosen);
    assert!(!l.buttons.off);
    // With the visitor in the town shown last the choice draws them at once.
    let shown = town_closed(&town, gate_after(20), select);
    assert!(!shown.buttons.off);
}

#[test]
fn the_arrows_shown_before_a_castle_gate_stay_until_the_next_choice() {
    // E24 L11 (`MCL-STUB-212` lifted, design-m7 §7.98): A's path shown as the town opened, the gate
    // alone sent it: its arrows and Move Hero stay as they were, the hero standing on the other
    // entrance (not lifted), nothing asked of its reach.
    let mut start = town_start();
    start.host = Some(Hosted {
        goals: vec![(16, at(5, 3))],
        ..Hosted::default()
    });
    let shown = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let arrows = shown.state(0).arrows;
    assert!(!arrows.is_empty() && !shown.strayed());
    let unshown = TownAfter {
        unshown: true,
        ..gate_after(16)
    };
    let select = Some([7, 5, 0]);
    let there = Stand {
        hero: 0,
        answers: 1,
        ..stand(0)
    };
    let laid = |to: Pos| Reach {
        paths: vec![vec![
            Arrow {
                at: at(6, 4),
                arrow: 10,
            },
            Arrow { at: to, arrow: 1 },
        ]],
        costs: BTreeMap::from([((6, 4), 100), ((i32::from(to.x), i32::from(to.y)), 200)]),
        ..Reach::default()
    };
    let reaches = vec![(there, Arc::new(laid(at(5, 3))))];
    let sent = town_closed_with(&start, unshown, select, reaches);
    let s = sent.state(20);
    assert_eq!(
        (s.arrows, s.drawn.path.clone()),
        (arrows.clone(), arrows.clone())
    );
    assert_eq!(s.buttons.move_hero, shown.buttons.move_hero);
    assert!(sent.strayed() && !sent.lifted && sent.reach_asked().is_none());
    assert_eq!(sent.hero.unwrap().at, at(7, 5));
    assert!(sent.path_steps().is_empty(), "no walk along them from here");
    // Their end clicked: the path there from the hero's tile, walked at once (0x40A9CE,
    // 0x407D4E). Another tile's: its path shown.
    let end = arrows.iter().find(|a| a.arrow == 1).unwrap().at;
    let mut l = sent.clone();
    l.host.as_mut().map(Arc::make_mut).unwrap().routes = true;
    let path = laid(end).paths[0].clone();
    let path = in_order(at(7, 5), &path).unwrap();
    l.show_path(21, end, path.clone());
    assert!(!l.strayed() && l.walk_asked().is_some());
    let mut l = sent.clone();
    l.show_path(21, at(6, 4), path[..1].to_vec());
    assert!(!l.strayed() && l.walk_asked().is_none());
    // Move Hero's button: the path made again first, then walked.
    let mut l = sent.clone();
    l.host.as_mut().map(Arc::make_mut).unwrap().routes = true;
    l.command(21, panels::id::MOVE_HERO).unwrap();
    assert!(!l.strayed() && l.walk_asked().is_some());
    // The next choice: the path made again from where it stands.
    let mut l = sent;
    let chosen = l.chosen_hero(0).cloned().unwrap();
    l.choose_hero(21, 0, chosen);
    assert!(!l.strayed() && l.lifted);
}

#[test]
fn a_build_marks_the_towns_row_and_gives_its_object_a_new_picture_at_the_close() {
    // E24 M7 T4d2 (design-m7 §7.30): the town's row after the screen (its Fort and the day's
    // mark: its portrait in the list), its object drawn as a fortified town from the close's
    // draw on (the view's pictures: `object_template_redraw` at the build), the resource bar
    // with the cost spent. The heroes as they were.
    let mut start = town_start();
    let village = KingdomTown {
        faction: 0,
        fort: false,
        built: false,
    };
    start.kingdom.towns = vec![village];
    let fort = KingdomTown {
        fort: true,
        built: true,
        ..village
    };
    let picture = Drawn {
        def: String::from("AVCcasx0.def"),
        own: None,
        class: TOWN_CLASS,
        subclass: 0,
    };
    let after = TownAfter {
        heroes: vec![
            (16, row(5), hero_status(16, false, 10)),
            (20, row(6), hero_status(20, true, 20)),
        ],
        towns: vec![TownListed {
            row: fort,
            ..town_listed(30)
        }],
        pictures: vec![(2, picture.clone())],
        resources: Some([1, 2, 3, 4, 5, 6, 700]),
        ..TownAfter::default()
    };
    let l = town_closed(&start, after, None);
    assert_eq!(l.kingdom.towns, [fort]);
    let drawn = l.drawn();
    assert_eq!(drawn.kingdom.towns, [fort]);
    assert_eq!(*drawn.pictures, [(2, picture)]);
    assert_eq!(drawn.kingdom.resources, [1, 2, 3, 4, 5, 6, 700]);
    assert!(l.left.is_empty());
    // Nothing built: the rows, pictures and resources as they were.
    let after = TownAfter {
        heroes: vec![
            (16, row(5), hero_status(16, false, 10)),
            (20, row(6), hero_status(20, true, 20)),
        ],
        towns: Vec::new(),
        ..TownAfter::default()
    };
    let l = town_closed(&start, after, None);
    assert_eq!(l.kingdom.towns, [village]);
    assert!(l.drawn().pictures.is_empty());
    assert_eq!(l.kingdom.resources, start.kingdom.resources);
}

#[test]
fn the_selected_hero_keeps_its_choice_where_the_list_moved_it() {
    // E24 M7 T3b2a: B selected while the visitor A goes into the garrison: B's slot 0 now, its
    // window the one after (its army), its path kept; the town's window as it was (none told).
    let mut start = town_start();
    start.index = Some(1);
    start.hero = Some(start.heroes[1]);
    start.kingdom.selected = Selected::Hero(1);
    start.kingdom.status = Some(Status::Hero(hero_status(20, true, 20)));
    let path = vec![Arrow {
        at: at(7, 4),
        arrow: 1,
    }];
    start.chosen.heroes[1]
        .as_mut()
        .unwrap()
        .path
        .clone_from(&path);
    let after = TownAfter {
        gone: vec![16],
        came: Vec::new(),
        heroes: vec![(20, row(700), hero_status(20, true, 25))],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = town_closed(&start, after, None);
    assert_eq!(l.kingdom.selected, Selected::Hero(0));
    assert_eq!(l.index, Some(1));
    assert_eq!(l.chosen.heroes[0].as_ref().unwrap().path, path);
    assert_eq!(
        l.kingdom.status,
        Some(Status::Hero(hero_status(20, true, 25)))
    );
    assert_eq!(l.chosen.towns[0].as_ref().unwrap().status, town_status(30));
}

#[test]
fn the_garrison_hero_out_stands_after_the_map_s_heroes_and_is_chosen() {
    // E24 M7 T3b2a: a swap at A's tile (the entrance): A gone, record 42 come out there, after
    // the map's heroes (index 3) and at the list's end, chosen by the close's visitor (its window
    // built, lifted), the mouse-over's hero there 42; a hero of the list no map hero is known for
    // keeps its row, no choice, and its record index in the slot's hint.
    let start = town_start();
    let came = SeenHero {
        hero: LiveHero {
            at: at(4, 3),
            class: 7,
            owner: 0,
            facing: Facing::Right,
            boat: None,
        },
        id: 42,
        own_name: false,
    };
    let after = TownAfter {
        gone: vec![16],
        came: vec![came],
        heroes: vec![
            (20, row(700), hero_status(20, true, 20)),
            (77, row(0), hero_status(77, false, 1)),
            (42, row(1500), hero_status(42, false, 40)),
        ],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = town_closed(&start, after, Some([4, 3, 0]));
    assert_eq!(l.heroes.len(), 4);
    assert_eq!(l.heroes[3].at, at(4, 3));
    assert_eq!(l.left, [0]);
    assert_eq!(l.chosen.heroes.len(), 3);
    assert_eq!(l.chosen.heroes[1], None);
    assert_eq!(l.chosen.heroes[2].as_ref().unwrap().hero, 3);
    assert_eq!(l.kingdom.selected, Selected::Hero(2));
    assert_eq!((l.index, l.lifted, l.buttons.left), (Some(3), true, false));
    assert_eq!(
        l.kingdom.status,
        Some(Status::Hero(hero_status(42, false, 40)))
    );
    let hover = l.hover.as_ref().unwrap();
    assert_eq!(hover.hero_at(at(4, 3)), Some(42));
    assert_eq!(
        hover.facts().hero_list,
        [(20, 3, true), (77, 0, false), (42, 7, false)]
    );
    assert_eq!(*l.drawn().seen, [came.hero]);
}

#[test]
fn a_town_s_stacks_moves_alone_build_its_window_again() {
    // E24 M7 T3b2a: Red's town selected (the town list's opening), no heroes' move: the lists as
    // they were, the town's window built again with its garrison after, the selection kept.
    let mut start = town_start();
    start.index = None;
    start.hero = None;
    start.path = Vec::new();
    start.kingdom.selected = Selected::Town(0);
    start.kingdom.status = Some(Status::Town(town_status(30)));
    let after = TownAfter {
        gone: Vec::new(),
        came: Vec::new(),
        heroes: vec![
            (16, row(0), hero_status(16, false, 10)),
            (20, row(0), hero_status(20, true, 20)),
        ],
        towns: vec![town_listed(12)],
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = town_closed(&start, after, None);
    assert_eq!(l.kingdom.selected, Selected::Town(0));
    assert_eq!(l.kingdom.status, Some(Status::Town(town_status(12))));
    assert_eq!(l.chosen.heroes[0].as_ref().unwrap().path.len(), 1);
    assert!(l.left.is_empty());
}

#[test]
fn without_the_mouse_over_s_facts_a_town_s_moves_know_no_hero() {
    // E24 M7 T3b2a: a view with no mouse-over (none in play): no hero found by its record, so
    // none taken off and no choice, the rows the view's; the next day's choice by the list's slot
    // falls back to its choice.
    let mut start = town_start();
    start.hover = None;
    let after = TownAfter {
        gone: vec![16],
        came: Vec::new(),
        heroes: vec![(16, row(5), hero_status(16, false, 10))],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = town_closed(&start, after, None);
    assert!(l.left.is_empty());
    assert_eq!(l.kingdom.heroes, [row(5)]);
    assert_eq!(l.chosen.heroes, [None]);
    assert_eq!(l.kingdom.selected, Selected::None);
    assert_eq!(l.map_hero(0), None);
}

#[test]
fn a_sleeping_hero_stays_asleep_through_the_close() {
    // E24 M7 T3b2b: the engine keeps no sleep, so the view's rows after the screen are all awake:
    // B, asleep before and standing still, keeps its sleep; a hero come out this view never drew
    // go in has none.
    let mut start = town_start();
    start.kingdom.heroes = vec![
        row(0),
        KingdomHero {
            asleep: true,
            ..row(0)
        },
    ];
    let came = SeenHero {
        hero: LiveHero {
            at: at(5, 5),
            class: 7,
            owner: 0,
            facing: Facing::Right,
            boat: None,
        },
        id: 42,
        own_name: false,
    };
    let after = TownAfter {
        gone: Vec::new(),
        came: vec![came],
        heroes: vec![
            (16, row(5), hero_status(16, false, 10)),
            (20, row(6), hero_status(20, true, 20)),
            (42, row(7), hero_status(42, false, 40)),
        ],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = town_closed(&start, after, None);
    let asleep: Vec<bool> = l.kingdom.heroes.iter().map(|h| h.asleep).collect();
    assert_eq!(asleep, [false, true, false]);
    assert_eq!(l.kingdom.heroes[1].points, 6);
}

#[test]
fn a_hero_asleep_into_the_garrison_comes_out_asleep() {
    // E24 M7 T8b (readings R9 (b)): no garrison move writes the hero's sleep (+0x11C), so B
    // (record 20, asleep) into the garrison at one close and out again at the next comes out
    // asleep, A beside it awake.
    let mut start = town_start();
    start.kingdom.heroes = vec![
        row(5),
        KingdomHero {
            asleep: true,
            ..row(6)
        },
    ];
    let out = SeenHero {
        hero: LiveHero {
            at: at(3, 3),
            class: 7,
            owner: 0,
            facing: Facing::Right,
            boat: None,
        },
        id: 20,
        own_name: true,
    };
    let second = TownAfter {
        came: vec![out],
        heroes: vec![
            (16, row(5), hero_status(16, false, 10)),
            (20, row(6), hero_status(20, true, 20)),
        ],
        ..TownAfter::default()
    };
    let l = towns_closed(&start, b_in(), second);
    assert_eq!(l.left, [1]);
    assert_eq!(l.slept, [1]);
    assert_eq!(l.chosen.heroes[1].as_ref().unwrap().hero, 3);
    let asleep: Vec<bool> = l.kingdom.heroes.iter().map(|h| h.asleep).collect();
    assert_eq!(asleep, [false, true]);
    // The first close alone: B off the list, its sleep kept with it.
    let l = town_closed(&start, b_in(), None);
    assert_eq!(
        (l.left.as_slice(), l.slept.as_slice()),
        (&[1][..], &[1][..])
    );
    assert!(l.kingdom.heroes.iter().all(|h| !h.asleep));
}

/// [`a_hero_asleep_into_the_garrison_comes_out_asleep`]'s first close: B (record 20) gone in.
fn b_in() -> TownAfter {
    TownAfter {
        gone: vec![20],
        heroes: vec![(16, row(5), hero_status(16, false, 10))],
        ..TownAfter::default()
    }
}

/// `start`'s loop with two town screens closed: asked at 10 and closed at 20 with `first`, asked
/// at 30 and closed at 40 with `second`; run to the second close.
fn towns_closed(start: &Start, first: TownAfter, second: TownAfter) -> Loop {
    let mut l = Loop::start(rules(Bugs::Fixed), start).unwrap();
    let closing = |at, after| Closing {
        at,
        point: PARK,
        told: None,
        select: None,
        after: Some(Arc::new(after)),
        music: None,
    };
    l.host = Some(Arc::new(Hosted {
        towns: true,
        closed: vec![10, 30],
        closes: vec![(10, closing(20, first)), (30, closing(40, second))],
        ..Hosted::default()
    }));
    for t in 1..=40 {
        l.run(t, &[]).unwrap();
    }
    l
}

#[test]
fn a_hero_back_out_of_the_garrison_faces_right() {
    // E24 M7 T3b2b, since T8b (readings R9 (b)): A (record 16, selected, its walk's last step
    // north) into the garrison at one close and out again onto its entrance at the next: a new
    // map hero there facing right as the view tells (`hero_place` 0x4D7900 writes +0x47 = 2
    // unconditionally), not north as A last stood; one never drawn here faces as told too.
    let mut start = town_start();
    start.hero = Some(Hero {
        at: at(4, 3),
        facing: Direction::North,
    });
    let out = |id| SeenHero {
        hero: LiveHero {
            at: at(4, 3),
            class: 7,
            owner: 0,
            facing: Facing::Right,
            boat: None,
        },
        id,
        own_name: false,
    };
    let first = TownAfter {
        gone: vec![16],
        came: Vec::new(),
        heroes: vec![(20, row(0), hero_status(20, true, 20))],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let second = TownAfter {
        gone: Vec::new(),
        came: vec![out(16)],
        heroes: vec![
            (20, row(0), hero_status(20, true, 20)),
            (16, row(0), hero_status(16, false, 10)),
        ],
        towns: Vec::new(),
        pictures: Vec::new(),
        resources: None,
        dismissed: None,
        boats: Vec::new(),
        moved: Vec::new(),
        revealed: Vec::new(),
        unshown: false,
    };
    let l = towns_closed(&start, first, second);
    assert_eq!(l.left, [0]);
    assert_eq!(l.heroes.len(), 4);
    assert_eq!(l.heroes[0].facing, Direction::North);
    assert_eq!(l.heroes[3].facing, Direction::East);
    assert_eq!(l.chosen.heroes[1].as_ref().unwrap().hero, 3);
    // It went in awake: it comes out awake.
    assert!(l.kingdom.heroes.iter().all(|h| !h.asleep));
    // Without the mouse-over's facts no hero is known gone: the come one faces as told.
    let mut bare = town_start();
    bare.hover = None;
    let mut beside = out(16);
    beside.hero.at = at(5, 5);
    let second = TownAfter {
        came: vec![beside],
        ..TownAfter::default()
    };
    let l = towns_closed(&bare, TownAfter::default(), second);
    assert_eq!(l.heroes[3].facing, Direction::East);
}

#[test]
fn a_hero_in_and_out_of_the_garrison_on_one_screen_faces_right() {
    // E24 M7 T8c (design-m7 §7.64, the hand test of kit m7b): A (record 16, selected, its walk's
    // last step north) into the garrison and out again on one screen: gone and come at the one
    // close (`hero_hide` 0x4D76E0, then `hero_place` 0x4D7900): the old map hero left, a new one
    // on the entrance facing right, chosen in its row.
    let mut start = town_start();
    start.hero = Some(Hero {
        at: at(4, 3),
        facing: Direction::North,
    });
    let both = TownAfter {
        gone: vec![16],
        came: vec![SeenHero {
            hero: LiveHero {
                at: at(4, 3),
                class: 7,
                owner: 0,
                facing: Facing::Right,
                boat: None,
            },
            id: 16,
            own_name: false,
        }],
        heroes: vec![
            (20, row(0), hero_status(20, true, 20)),
            (16, row(0), hero_status(16, false, 10)),
        ],
        ..TownAfter::default()
    };
    let l = towns_closed(&start, TownAfter::default(), both);
    assert_eq!(l.left, [0]);
    assert_eq!(l.heroes.len(), 4);
    assert_eq!(l.heroes[3].facing, Direction::East);
    assert_eq!(l.chosen.heroes[1].as_ref().unwrap().hero, 3);
    assert!(l.kingdom.heroes.iter().all(|h| !h.asleep));
}

/// `walking_start`'s live start over all grass with sound, the host taking the town screen, a
/// click's walk east onto (21, 17), whose find is a town's entry with `town`.
pub(super) fn sounded_entry(town: bool) -> Start {
    let mut start = walking_start(3, Vec::new());
    start.live = true;
    start.heroes = start.hero.into_iter().collect();
    start.index = Some(0);
    start.moves = Some(vec![east_walk()]);
    start.host = Some(Hosted {
        reaches: [0, 1].map(|walks| (stand(walks), east_reach())).to_vec(),
        towns: true,
        ..Hosted::default()
    });
    start.kingdom.heroes = vec![KingdomHero {
        points: 1560,
        ..KingdomHero::default()
    }];
    start.kingdom.selected = Selected::Hero(0);
    let grass = crate::sound::tests::tiles(36, |_, _| 2, |_, _| None);
    start.sound = Some(crate::sound::tests::sound(grass));
    start.finds = vec![Found {
        marked: None,
        at: at(21, 17),
        first: Vec::new(),
        again: None,
        gain: Gain::default(),
        found: None,
        taken: None,
        event: false,
        lists: Lists::Kept,
        blocks: None,
        ask: None,
        flag: None,
        fight: None,
        walk: Some(0),
        levels: Vec::new(),
        town: town.then_some(7),
        thieves: None,
        puzzle: false,
    }];
    start
}

/// The music's cues of `l` taken (`Cue::Music`'s and `Cue::Again`'s lines).
pub(super) fn music_lines(l: &mut Loop) -> Vec<String> {
    (l.take_cues().iter())
        .filter(|(_, c)| matches!(c, Cue::Music(_) | Cue::Again(_)))
        .map(|(t, c)| crate::sound::line(*t, c))
        .collect()
}

#[test]
fn a_town_s_track_plays_on_after_its_close_until_the_map_asks_for_its_own() {
    // E24 M7 T8b (the hand test of kit m7a: the town's track cut at the close, silent a moment,
    // back, then the map's): the close asks no track (`town_screen_done`, `manager_run`). A
    // click's walk onto a town's entrance while a town's track plays (an earlier screen's):
    // nothing at the walk's end before the screen; the screen closed with its track
    // (`Closing::music`): the terrain's track asked again once, at the visit's end after the
    // close (0x408153), the visitor's selection on the same terrain none.
    let walk = |l: &mut Loop| {
        let click = Action::Click(tile(21, 17));
        l.run(1, &[click]).unwrap();
        l.run(2, &[click]).unwrap();
        for t in 3..=900 {
            l.run(t, &[]).unwrap();
        }
    };
    let mut l = Loop::start(rules(Bugs::Fixed), &sounded_entry(true)).unwrap();
    assert_eq!(music_lines(&mut l), ["0 music Grass"]);
    l.sound.as_mut().unwrap().window_music("Rampart");
    walk(&mut l);
    let asked = l.town_asked().unwrap();
    assert!(music_lines(&mut l).is_empty());
    let closing = Closing {
        at: 950,
        point: [700, 300],
        told: None,
        select: Some([21, 17, 0]),
        after: None,
        music: Some("CstleTown".into()),
    };
    l.close_town(asked.at, Some(closing));
    for t in 901..=1500 {
        l.run(t, &[]).unwrap();
    }
    assert!(l.entered.is_none());
    assert_eq!(music_lines(&mut l), ["950 music-again Grass"]);
    // The walk's end onto a plain tile while a town's track plays asks for the terrain's at once
    // (a key's step's too, 0x40908D); with the terrain's playing, a repeat: none.
    let mut l = Loop::start(rules(Bugs::Fixed), &sounded_entry(false)).unwrap();
    l.take_cues();
    l.sound.as_mut().unwrap().window_music("CstleTown");
    walk(&mut l);
    let asked: Vec<String> = music_lines(&mut l);
    assert_eq!(asked.len(), 1, "{asked:?}");
    assert!(asked[0].ends_with(" music-again Grass"), "{asked:?}");
    let mut l = Loop::start(rules(Bugs::Fixed), &sounded_entry(false)).unwrap();
    l.take_cues();
    walk(&mut l);
    assert!(music_lines(&mut l).is_empty());
}

#[test]
fn a_hero_back_in_the_town_he_set_out_from_faces_as_he_came() {
    // E24's soak: the visitor's selection at the town screen's close took the hero the map kept of
    // his last choice, there with his face to the way he stood then.
    let mut start = sounded_entry(true);
    let index = start.index.unwrap();
    let (lists, ..) = choosing("choose-lists");
    let mut chosen = lists.chosen.heroes[0].clone().unwrap();
    (chosen.hero, chosen.path) = (index, Vec::new());
    start.chosen.heroes = vec![Some(chosen)];
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    let click = Action::Click(tile(21, 17));
    l.run(1, &[click]).unwrap();
    l.run(2, &[click]).unwrap();
    for t in 3..=900 {
        l.run(t, &[]).unwrap();
    }
    let gate = Hero {
        at: at(21, 17),
        facing: Direction::East,
    };
    assert_eq!(l.hero, Some(gate));
    l.heroes[index] = Hero {
        facing: Direction::South,
        ..gate
    };
    let asked = l.town_asked().unwrap();
    let closing = Closing {
        at: 950,
        point: [700, 300],
        told: None,
        select: Some([21, 17, 0]),
        after: None,
        music: None,
    };
    l.close_town(asked.at, Some(closing));
    for t in 901..=960 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!((l.hero, l.heroes[index]), (Some(gate), gate));
}

#[test]
fn the_end_of_space_s_visit_asks_no_track() {
    // E24 M7 T8b (MCL-Q47: Space's visit never asks for the terrain's music, 0x408E65; a click's
    // walk's end and a key's step do): the step's end with the loop's last move Space's, a town's
    // track playing: no request.
    let mut l = Loop::start(rules(Bugs::Fixed), &sounded_entry(false)).unwrap();
    l.take_cues();
    l.sound.as_mut().unwrap().window_music("CstleTown");
    let click = Action::Click(tile(21, 17));
    l.run(1, &[click]).unwrap();
    l.run(2, &[click]).unwrap();
    l.by = By::Space;
    for t in 3..=900 {
        l.run(t, &[]).unwrap();
    }
    assert!(music_lines(&mut l).is_empty());
}

#[test]
fn a_town_screen_closed_without_an_entry_asks_no_track() {
    // E24 M7 T8b: a screen the list opened, closed with its track and no visitor: no request at
    // or after the close (the town's track plays on); the map's next walk's end asks the
    // terrain's.
    let mut start = sounded_entry(false);
    start.host = Some(Hosted {
        towns: true,
        closed: vec![10],
        closes: vec![(
            10,
            Closing {
                at: 20,
                point: PARK,
                told: None,
                select: None,
                after: None,
                music: Some("CstleTown".into()),
            },
        )],
        ..start.host.unwrap_or_default()
    });
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    for t in 1..=600 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(music_lines(&mut l), ["0 music Grass"]);
    l.sound.as_mut().unwrap().walk_music(601);
    assert_eq!(music_lines(&mut l), ["601 music-again Grass"]);
}
