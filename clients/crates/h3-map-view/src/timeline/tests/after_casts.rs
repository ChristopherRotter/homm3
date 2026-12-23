//! The map after a cast or a hosted window (E24 M6 T8, design-m6 §6.51): the reach asked of the
//! host again where the hero stands, what a landing's reveal tells laid over the map's, the
//! mouse-over's boats, whether the hero can still move after a jump, Fly's step sound, a charged
//! miss that shows no box.

use super::*;

use crate::casts::SCUTTLE_BOAT;
use crate::live::{BOAT_CLASS, Cast, HERO_CLASS, HeroStatus, KingdomHero, LiveBoat, LiveHero};
use crate::reach::{Closing, Reach, Stand, TownAfter};
use crate::sound::Cue;
use crate::timeline::CastSeen;

use super::casts::{casting, run_with, tile};
use super::computers::hover_of;
use super::director::east_walk;
use super::played::{closing, hosted};
use super::played_targets::{door, replayed_under};

/// Live parts of the recorded casts, whose facts the mouse-over reads.
const PORTAL: &str = include_str!("../../../../../map/timelines/cast-portal-lands-live.toml");
const BOAT: &str = include_str!("../../../../../map/timelines/cast-boat-live.toml");

/// The kingdom's selected hero's stand after `answers` of the host's answers (a window's close
/// one of them), nothing walked.
fn stand(l: &Loop, answers: usize) -> Stand {
    Stand {
        hero: l.index.unwrap(),
        walks: 0,
        turns: 0,
        answers,
        battles: 0,
    }
}

/// The stand the loop would ask the reach of now.
fn standing(l: &Loop) -> Stand {
    l.stand_of(l.index.unwrap(), l.host.as_ref().unwrap())
}

/// A reach of one step of 100 points onto `to`.
fn step_reach(to: Pos) -> Arc<Reach> {
    Arc::new(Reach {
        paths: vec![vec![Arrow {
            at: to,
            arrow: DESTINATION,
        }]],
        costs: BTreeMap::from([((i32::from(to.x), i32::from(to.y)), 100)]),
        ..Reach::default()
    })
}

/// The middle of the tile `to` on the screen of `l`'s view.
fn point(l: &Loop, to: Pos) -> [i32; 2] {
    let [x, y] = [i32::from(to.x) - l.view.x, i32::from(to.y) - l.view.y];
    let [left, top, ..] = l.rules.view;
    [left + 16 + 32 * x, top + 16 + 32 * y]
}

/// `id`'s recorded cast as the engine's answer.
fn engine(id: &str) -> Cast {
    let (start, ..) = casting(id);
    Cast {
        played: true,
        ..start.casts[0].clone()
    }
}

/// `id` played live to `until`, its start changed by `change`: its book asked at 160 and closed
/// by the host at `cast`'s millisecond with it.
fn cast_at(id: &str, cast: Cast, until: u32, change: impl FnOnce(&mut Loop, &mut Start)) -> Loop {
    let (mut start, actions) = hosted(id);
    let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
    change(&mut l, &mut start);
    for t in 1..=160 {
        l.run(t, actions.get(&t).map_or(&[][..], Vec::as_slice))
            .unwrap();
    }
    assert_eq!(l.book_asked().map(|a| a.at), Some(160));
    let at = cast.at;
    l.add_cast(cast, None, None);
    l.close_book(160, Some(closing(at)));
    for t in 161..=until {
        l.run(t, &[]).unwrap();
    }
    l
}

#[test]
fn a_landing_asks_the_reach_again_where_the_hero_stands() {
    // R4-1: the reach asked before the book opened is the old tile's; Town Portal's landing at
    // the dissolve's end (564) stands the hero elsewhere: a click beside it there asks the reach
    // of the new stand, and given shows its path.
    let id = "cast-portal-lands";
    let mut l = cast_at(id, engine(id), 700, |l, _| {
        let old = stand(l, 0);
        l.add_reach(old, &step_reach(tile(1, 1)));
    });
    let now = l.hero.unwrap().at;
    assert_eq!(Some(now), l.casts[0].to);
    let beside = Pos {
        x: now.x + 1,
        ..now
    };
    let click = Action::Click(point(&l, beside));
    let mut asked = l.clone();
    asked.run(701, &[click]).unwrap();
    let new = stand(&l, 1);
    assert_eq!(asked.reach_asked(), Some((701, new)));
    assert!(asked.state(701).arrows.is_empty());
    l.add_reach(new, &step_reach(beside));
    l.run(701, &[click]).unwrap();
    assert_eq!(l.state(701).arrows.len(), 1);
}

#[test]
fn fly_and_a_screen_s_close_ask_the_reach_again() {
    // R4-1: Fly's level opens the water and the obstacles without a step, worn wings alike at a
    // hero screen's close: each a new stand, one mechanism for every hosted window's close.
    let id = "cast-fly";
    let mut l = cast_at(id, engine(id), 299, |_, _| {});
    assert_eq!(standing(&l), stand(&l, 0));
    l.run(300, &[]).unwrap();
    assert_eq!(standing(&l), stand(&l, 1));
    l.close_hero(350, Some(closing(400)));
    for t in 301..400 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(standing(&l), stand(&l, 1));
    l.run(400, &[]).unwrap();
    assert_eq!(standing(&l), stand(&l, 2));
}

#[test]
fn after_a_jump_the_engine_says_whether_the_hero_can_still_move() {
    // E24 M6 T9 (ADV-MOV-017, `hero_can_move` 0x4E5F30): the view's word with the points the
    // landing left, no reach asked: 100 left in a closed pocket, whose reach holds no tile, it
    // can (End Turn's reminder, Next Hero); 50 left below the cheapest step it cannot.
    let id = "cast-portal-lands";
    let cast = |points, can_move| Cast {
        points: Some(points),
        can_move,
        ..engine(id)
    };
    let mover = |l: &Loop| l.kingdom.heroes[l.selected_hero().unwrap()].movable;
    let landed = |points, can_move, reach: Option<Arc<Reach>>| {
        cast_at(id, cast(points, can_move), 564, |l, start| {
            if let Some(reach) = reach {
                let new = stand(l, 1);
                l.add_reach(new, &reach);
            }
            // The mouse-over's facts (the lists' heroes by their records).
            start.hover = Some(hover_of(PORTAL));
            l.hover.clone_from(&start.hover);
        })
    };
    let pocket = landed(100, true, Some(Arc::default()));
    assert!(mover(&pocket) && pocket.kingdom.next_hero());
    assert_eq!(landed(100, true, None).reach_asked(), None);
    assert!(!mover(&landed(50, false, Some(step_reach(tile(9, 9))))));
    let mut stuck = landed(50, false, None);
    assert!(!mover(&stuck) && !stuck.kingdom.next_hero());
    // A screen's close tells the lists again as the view has them (`crate::engine::panels`).
    let id = stuck.hover.as_ref().unwrap().facts().heroes[stuck.index.unwrap()].0;
    for (at, points, moves) in [(600, 50, false), (700, 300, true)] {
        let status = HeroStatus {
            hero: id,
            own_name: false,
            skills: [0; 4],
            morale: 0,
            luck: 0,
            army: [None; 7],
            mana: None,
        };
        let row = KingdomHero {
            movable: moves,
            points,
            ..KingdomHero::default()
        };
        let after = TownAfter {
            heroes: vec![(id, row, status)],
            ..TownAfter::default()
        };
        let closing = Closing {
            after: Some(Arc::new(after)),
            ..closing(at)
        };
        stuck.close_hero(at - 10, Some(closing));
        for t in at - 35..=at {
            stuck.run(t, &[]).unwrap();
        }
        assert_eq!(mover(&stuck), moves, "{at}");
        if moves {
            break;
        }
        for t in at + 1..at + 65 {
            stuck.run(t, &[]).unwrap();
        }
    }
}

/// What a landing's reveal tells: an empty boat at (20, 20), Blue's hero at (21, 21), object 0
/// gone and object 1 Blue's.
fn told() -> CastSeen {
    let hero = LiveHero {
        at: tile(21, 21),
        class: 5,
        owner: 1,
        facing: Facing::Right,
        boat: None,
    };
    CastSeen {
        boats: vec![LiveBoat {
            at: tile(20, 20),
            kind: 1,
            facing: Facing::Right,
        }],
        sighted: Sighted {
            gone: vec![0],
            owners: vec![(1, Some(1))],
            heroes: vec![SeenHero {
                hero,
                id: 77,
                own_name: false,
            }],
            ..Sighted::default()
        },
    }
}

#[test]
fn a_landing_s_reveal_shows_what_the_engine_told_with_its_tiles() {
    // R4-3: the boats, the heroes, the objects gone and the owners a landing's reveal tells lie
    // on the map from its dissolve's start on, not at the next walk's first step.
    let id = "cast-portal-lands";
    let cast = Cast {
        revealed: vec![tile(20, 20), tile(21, 21)],
        seen: told(),
        ..engine(id)
    };
    let l = cast_at(id, cast, 300, |l, start| {
        start.hover = Some(hover_of(PORTAL));
        l.hover.clone_from(&start.hover);
    });
    assert!(l.dissolving.is_some());
    assert_eq!(l.boats.empty.last().map(|b| b.at), Some(tile(20, 20)));
    assert_eq!(l.heroes.last().map(|h| h.at), Some(tile(21, 21)));
    assert_eq!(l.drawn().seen.len(), 1);
    assert_eq!(*l.drawn().gone, [0]);
    let hover = l.hover.as_ref().unwrap();
    let there = hover.current([21, 21, 0], None).unwrap();
    assert_eq!((there.class, there.owner), (HERO_CLASS, Some(1)));
}

/// The class the mouse-over reads at `at` once the mouse moved onto it at `t`.
fn class_under(l: &mut Loop, t: u32, at: Pos) -> Option<u32> {
    let over = Action::Pointer(point(l, at));
    l.run(t, &[over]).unwrap();
    let at = [i32::from(at.x), i32::from(at.y), i32::from(at.z)];
    l.hover
        .as_ref()?
        .current(at, l.selection())
        .map(|t| t.class)
}

#[test]
fn the_mouse_over_follows_the_boats_summoned_sunk_and_sailed() {
    // R4-4: Summon Boat's boat beside the hero after its dissolve (828): the boat's class under
    // the mouse there, its old tile's no longer; the hero's own boat with it.
    let (from, to) = (tile(14, 8), tile(9, 11));
    let mut l = run_with("cast-boat", 900, Bugs::Original, |start| {
        start.hover = Some(hover_of(BOAT));
    });
    assert_eq!(class_under(&mut l, 901, to), Some(BOAT_CLASS));
    assert_ne!(class_under(&mut l, 902, from), Some(BOAT_CLASS));
    let index = l.index.unwrap();
    l.boats.sailed[index] = Some(Boat { kind: 0, colour: 0 });
    class_under(&mut l, 903, from);
    let hover = l.hover.as_ref().unwrap();
    assert!(hover.moored(&l.boats));
    let mut ashore = l.boats.clone();
    ashore.sailed[index] = None;
    assert!(!hover.moored(&ashore));
    // Scuttle Boat's boat at (18, 13) gone from under the mouse after its dissolve.
    let sunk = tile(18, 13);
    let mut l = run_with("cast-scuttle", 250, Bugs::Original, |_| {});
    assert_eq!(
        l.boats.empty.iter().map(|b| b.at).collect::<Vec<_>>(),
        [sunk]
    );
    let hover = Arc::make_mut(l.hover.as_mut().unwrap());
    hover.moor(&l.boats);
    assert_eq!(hover.current([18, 13, 0], None).unwrap().class, BOAT_CLASS);
    let mut l = run_with("cast-scuttle", 1000, Bugs::Original, |_| {});
    assert!(l.boats.empty.is_empty());
    assert_ne!(class_under(&mut l, 1001, sunk), Some(BOAT_CLASS));
}

#[test]
fn a_flying_hero_walks_with_its_own_step_sound() {
    // R4-5: the walk's start's sound (0x407D03): the flying hero's `horse10.wav`, the terrain's
    // for one that does not.
    let steps = |flying| {
        let mut start = walking_start(3, vec![east()]);
        let tiles = crate::sound::tests::tiles(36, |_, _| 1, |_, _| None);
        start.sound = Some(crate::sound::tests::sound(tiles));
        start.moves = Some(vec![Move {
            flying,
            ..east_walk()
        }]);
        let mut l = Loop::start(rules(Bugs::Fixed), &start).unwrap();
        let click = Action::Click(super::tile(21, 17));
        l.run(1, &[click]).unwrap();
        l.run(2, &[click]).unwrap();
        l.take_cues()
            .into_iter()
            .filter_map(|(t, cue)| match cue {
                Cue::Step(name) => Some((t, name)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(steps(true), [(2, String::from("horse10.wav"))]);
    assert_eq!(steps(false).len(), 1);
    assert_ne!(steps(false), steps(true));
}

#[test]
fn a_charged_miss_with_no_box_spends_and_shows_its_tile() {
    // R4-7: `strict-fixed`'s Scuttle Boat on a hidden tile without a boat, answered charged with
    // the tile it revealed: the dialog closed at the click, the spell points spent, the tile
    // explored.
    let id = "cast-door-lands";
    let mut given = door(id, vec![tile(13, 10)]);
    given.spell = SCUTTLE_BOAT;
    let mut replay = replayed_under(Bugs::Fixed, id, &given, (None, None));
    assert!(replay.at(700).is_ok());
    let asked = replay.target_asked().unwrap();
    let missed = Cast {
        spent: Some(300),
        mana: given.mana - 3,
        revealed: vec![tile(30, 30)],
        answered: true,
        ..given
    };
    replay.add_target(&asked, &missed, None);
    let shown = replay.at(800).unwrap();
    assert!(shown.drawn.message.is_none());
    let kingdom = &shown.drawn.kingdom;
    let Selected::Hero(i) = kingdom.selected else {
        panic!("{:?}", kingdom.selected);
    };
    assert_eq!(kingdom.heroes[i].mana, missed.mana);
    assert!(shown.drawn.walked.contains(&tile(30, 30)));
}
