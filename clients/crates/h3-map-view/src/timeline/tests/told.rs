//! What a record or the host tells of the map apart from the walks (E24 M8 T9, the review's R3-1
//! to R3-8; design-m8 §8.51): [`Sighted`]'s facts laid over the map, on another's turn at their
//! place, in the viewer's own once the map waits ([`Loop::learn`]).

use super::*;

use super::waiting::{waiting, waiting_start};
use crate::live::{Boat, ChosenHero, Drawn, Facing, LiveBoat, LiveHero};
use crate::reach::Hosted;
use crate::replay::Replay;
use crate::timeline::{Added, End, SeenHero, Steps};

fn at(x: u8, y: u8) -> Pos {
    Pos { x, y, z: 0 }
}

/// A hero of type `id` on `at`, in a boat of Blue's of kind `boat`.
fn seen(id: u8, at: Pos, boat: Option<u8>) -> SeenHero {
    SeenHero {
        hero: LiveHero {
            at,
            class: 3,
            owner: 1,
            facing: Facing::Right,
            boat: boat.map(|kind| Boat { kind, colour: 1 }),
        },
        id,
        own_name: false,
    }
}

/// [`hovering`]'s map with the mouse-over's three heroes standing on it.
pub(super) fn standing() -> Loop {
    let mut start = hovering_start(true);
    start.heroes = [(4, 3), (7, 3), (3, 2)]
        .map(|(x, y)| Hero {
            at: at(x, y),
            facing: Direction::South,
        })
        .to_vec();
    start.boats.sailed = vec![None; 3];
    start.index = Some(0);
    Loop::start(rules(Bugs::Fixed), &start).unwrap()
}

fn explored(l: &Loop, at: Pos) -> bool {
    let at = [i32::from(at.x), i32::from(at.y), i32::from(at.z)];
    l.hover.as_ref().unwrap().explored(at)
}

/// The map's hero `index`'s tile, none for one off it.
fn stands(l: &Loop, index: usize) -> Option<Pos> {
    (!l.left.contains(&index)).then(|| l.heroes[index].at)
}

#[test]
fn a_beaten_hero_leaves_the_mouse_over_s_list_with_the_kingdom_s() {
    // E24's soak: the first of three lost in a battle, the slots after his named the hero before them
    // until the next day: the first opened no screen, the second the first's.
    let mut l = standing();
    let facts = l.hover.as_ref().unwrap().facts();
    let ids: Vec<u8> = facts.heroes.iter().map(|h| h.0).collect();
    let list: Vec<(u8, Option<usize>)> = ids.iter().copied().zip((0..).map(Some)).collect();
    Arc::make_mut(l.hover.as_mut().unwrap()).relist(&list);
    let (lists, ..) = choosing("choose-lists");
    let chosen = lists.chosen.heroes[0].clone().unwrap();
    l.chosen.heroes = (0..3)
        .map(|hero| {
            Some(ChosenHero {
                hero,
                ..chosen.clone()
            })
        })
        .collect();
    l.kingdom.heroes = vec![lists.kingdom.heroes[0]; 3];
    // (A recording's next day is chosen by the start's list: kept.)
    l.live = false;
    l.unlisted(0);
    assert_eq!(l.map_hero(0), Some(0));
    l.live = true;
    l.leave_list(0);
    let listed = &l.hover.as_ref().unwrap().facts().hero_list;
    assert_eq!(listed.iter().map(|h| h.0).collect::<Vec<_>>(), ids[1..]);
    assert_eq!(
        (l.map_hero(0), l.map_hero(1), l.map_hero(2)),
        (Some(1), Some(2), None)
    );
    // A slot the list does not hold changes nothing.
    l.unlisted(2);
    assert_eq!(l.map_hero(1), Some(2));
}

#[test]
fn a_hero_gone_out_of_sight_and_told_again_stays_as_more_is_explored() {
    // E24's soak: a hero that walked out of the viewer's sight, told again within a walk of the
    // viewer's, left the map as its next step explored his tile. One not told again does (E24 L6).
    let mut l = standing();
    let fog = [at(0, 6), at(1, 6)];
    l.hide(&fog);
    let id = l.hover.as_ref().unwrap().facts().heroes[1].0;
    l.strayed = vec![1, 2];
    assert_eq!(l.see(&seen(id, fog[0], None)), 1);
    l.heroes[2].at = fog[1];
    assert!(l.explore(&fog));
    assert_eq!((stands(&l, 1), stands(&l, 2)), (Some(fog[0]), None));
    assert!(l.strayed.is_empty());
}

#[test]
fn a_hero_sighted_again_or_where_another_stood_is_its_own() {
    // R3-5: a hero told on the tile another was last seen on is added, the stale one off the map
    // and the mouse-over; R3-6: one told again elsewhere is taken there, in its boat; told twice
    // nothing changes.
    let mut l = standing();
    let count = l.heroes.len();
    let first = l.see(&seen(40, at(0, 6), None));
    assert_eq!(first, count);
    let second = l.see(&seen(41, at(0, 6), Some(2)));
    assert_eq!((second, stands(&l, first)), (count + 1, None));
    assert_eq!(l.hover.as_ref().unwrap().hero_at(at(0, 6)), Some(41));
    assert_eq!(l.boats.sailed[second], Some(Boat { kind: 2, colour: 1 }));
    // The first told again: added anew, its old place left.
    let third = l.see(&seen(40, at(1, 6), None));
    assert_eq!(third, count + 2);
    // The second told on another tile, on land: the same figure.
    let again = seen(41, at(2, 6), None);
    assert!(l.shown_at(&again));
    assert_eq!(l.see(&again), second);
    assert_eq!(
        (stands(&l, second), l.boats.sailed[second]),
        (Some(at(2, 6)), None)
    );
    assert!(!l.shown_at(&again));
    let heroes = l.heroes.clone();
    assert_eq!(l.see(&again), second);
    assert_eq!(l.heroes, heroes);
    // It turns where it stands (E24 M8 T10, `HeroTurned`): its look told again.
    let mut turned = again;
    turned.hero.facing = Facing::Up;
    assert!(l.shown_at(&turned));
    assert_eq!(l.see(&turned), second);
    assert!(!l.shown_at(&turned) && l.heroes[second].facing == Direction::North);
    // A start without its heroes' boats (a recording's): its tile alone.
    l.boats.sailed.clear();
    assert_eq!(l.see(&seen(41, at(3, 6), None)), second);
    assert_eq!(stands(&l, second), Some(at(3, 6)));
}

#[test]
fn every_told_fact_changes_the_map_once() {
    // R3-1, R3-2, R3-7, R3-8: tiles explored and hidden again, an owner freed, a monster and a
    // Hole come onto the map, a word, a town's picture, a hero gone, boats put and gone; the same
    // told twice changes nothing.
    let mut l = standing();
    let picture = |def: &str| Drawn {
        def: def.into(),
        own: None,
        class: 98,
        subclass: 0,
    };
    let monster = Added {
        object: 20,
        at: at(4, 5),
        class: 54,
        subclass: 139,
    };
    let hole = Added {
        object: 21,
        at: at(4, 4),
        class: 124,
        subclass: 0,
    };
    let boat = LiveBoat {
        at: at(1, 1),
        kind: 0,
        facing: Facing::Right,
    };
    l.boats.empty = vec![LiveBoat {
        at: at(2, 1),
        ..boat
    }];
    let told = Sighted {
        explored: vec![at(0, 6)],
        owners: vec![(2, None)],
        pictures: vec![(0, picture("AVCcast0.def"))],
        words: vec![(3, 100)],
        added: vec![monster, hole],
        lost: vec![20],
        heroes: vec![seen(40, at(0, 6), None)],
        boats: vec![boat],
        sunk: vec![at(2, 1)],
        gone: vec![4],
        ..Sighted::default()
    };
    assert!(l.sight(&told));
    let h = l.hover.clone().unwrap();
    assert!(explored(&l, at(0, 6)) && l.walked_tiles.contains(&at(0, 6)));
    assert_eq!((h.owner(2), h.base([3, 4, 0]).unwrap().owner), (None, None));
    assert_eq!(*l.owners, [(2, None)]);
    assert_eq!(h.facts().words[3], Some(100));
    let tile = |x| h.base([4, x, 0]).map(|t| (t.object, t.class, t.entrance));
    assert_eq!(tile(5), Some((Some(20), 54, true)));
    assert_eq!(tile(4), Some((Some(21), 124, false)));
    assert_eq!(*l.drawn.added, [20, 21]);
    assert_eq!(h.hero_at(at(7, 3)), None);
    assert_eq!(l.boats.empty, [boat]);
    assert!(l.drawn.gone.contains(&4));
    let before = l.clone();
    assert!(!l.sight(&told));
    assert!(l == before);
    // A later picture of the town, and the tile hidden again: explored no more, told again.
    let later = Sighted {
        pictures: vec![(0, picture("AVCcasx0.def"))],
        hidden: vec![at(0, 6)],
        ..Sighted::default()
    };
    assert!(l.sight(&later) && !explored(&l, at(0, 6)));
    assert_eq!(
        (l.drawn.pictures.len(), &l.fogged[..]),
        (2, &[at(0, 6)][..])
    );
    assert!(!l.hide(&[at(0, 6)]) && !l.walked_tiles.contains(&at(0, 6)));
    assert!(l.explore(&[at(0, 6)]) && l.fogged.is_empty());
    // An owner the map does not know, and one its start gives.
    assert!(l.own(3, Some(4)) && !l.own(3, Some(4)) && !l.own(1, h.owner(1)));
    // Without the mouse-over's facts: the owners, the pictures and what comes, no fog.
    l.hover = None;
    assert!(l.own(6, None) && !l.own(6, None) && !l.hide(&[at(0, 6)]));
    let bare = Sighted {
        pictures: vec![(1, picture("AVCcasx0.def"))],
        added: vec![Added {
            object: 22,
            ..monster
        }],
        ..Sighted::default()
    };
    assert!(l.sight(&bare) && !l.sight(&bare));
    assert_eq!(*l.drawn.added, [20, 21, 22]);
}

#[test]
fn facts_told_one_after_another_leave_the_later() {
    let boat = LiveBoat {
        at: at(1, 1),
        kind: 0,
        facing: Facing::Right,
    };
    let mut told = Sighted {
        explored: vec![at(0, 0), at(0, 1)],
        lost: vec![40],
        boats: vec![boat],
        ..Sighted::default()
    };
    assert!(!told.is_empty() && Sighted::default().is_empty());
    told.add(Sighted {
        hidden: vec![at(0, 1)],
        heroes: vec![seen(40, at(0, 0), None)],
        sunk: vec![at(1, 1)],
        ..Sighted::default()
    });
    assert_eq!(
        (&told.explored[..], &told.hidden[..]),
        (&[at(0, 0)][..], &[at(0, 1)][..])
    );
    assert!(told.lost.is_empty() && told.boats.is_empty());
    told.add(Sighted {
        explored: vec![at(0, 1)],
        lost: vec![40],
        boats: vec![boat],
        ..Sighted::default()
    });
    assert!(told.hidden.is_empty() && told.heroes.is_empty() && told.sunk.is_empty());
    assert_eq!(
        (told.explored.len(), &told.lost[..], told.boats.len()),
        (2, &[40][..], 1)
    );
}

#[test]
fn the_host_s_facts_show_once_the_viewer_s_map_waits() {
    // R3-1: told at 40 while the hero steps, shown at the step's end, the view and the minimap
    // drawn; a turn's start takes what was told before it, and nothing of it again after.
    let mut start = hovering_start(true);
    start.moves = Some(vec![Move {
        tiles: vec![at(4, 4)],
        points: vec![Some(0)],
        revealed: vec![Vec::new()],
        ..director::east_walk()
    }]);
    let told = Sighted {
        explored: vec![at(0, 6)],
        ..Sighted::default()
    };
    let mut replay = Replay::new(rules(Bugs::Fixed), &start, BTreeMap::new()).unwrap();
    replay.give(10, Action::Step(Direction::South));
    replay.learn(40, &told);
    let before = replay.at(40).unwrap();
    assert!(before.drawn.walked.is_empty() && !replay.map().idle());
    replay.at(1_000).unwrap();
    let l = replay.map();
    assert_eq!(
        (&l.drawn.walked[..], &l.drawn.minimap.walked[..]),
        (&told.explored[..], &told.explored[..])
    );
    assert_eq!(l.learnt, 1);
    // Left where a turn's start came first.
    let mut l = hovering(true, Bugs::Fixed);
    assert_eq!(l.hover(), l.hover.as_deref());
    l.learn(5, told.clone());
    l.learn(500, told.clone());
    l.learn(500, told);
    l.now = 6;
    l.learnt_since();
    assert_eq!(l.learnt, 1);
    l.learn_now(400);
    assert!(l.walked_tiles.is_empty());
    l.learn_now(500);
    // The same told twice: the second changes nothing.
    assert_eq!((l.learnt, l.walked_tiles.len()), (3, 1));
}

#[test]
fn another_s_turn_tells_its_facts_at_their_place_without_a_hero() {
    // A turn under way that tells a hire before any step in sight: a walk of none, no hero chosen,
    // its end's facts shown and the view drawn; the hero hired then walks as the one added.
    let mut start = waiting_start();
    start.heroes.push(Hero {
        at: at(3, 2),
        facing: Direction::South,
    });
    start.boats.sailed = vec![None; 3];
    let hired = seen(40, at(0, 6), None);
    let bare = Steps {
        hero: usize::MAX,
        came: None,
        slot: 0,
        steps: Vec::new(),
        unseen: Vec::new(),
        out: Vec::new(),
        sea: Vec::new(),
        ends: vec![
            End {
                told: Sighted {
                    heroes: vec![hired],
                    ..Sighted::default()
                },
                ..End::default()
            },
            End::default(),
        ],
        seen: Some(false),
        defends: Vec::new(),
        glass: Vec::new(),
    };
    assert!(bare.bare());
    let south = Hero {
        at: at(1, 6),
        facing: Direction::East,
    };
    let walk = Steps {
        came: Some(hired),
        steps: vec![south],
        unseen: vec![0],
        out: Vec::new(),
        sea: vec![(0, Sea::Seen(Some(1)))],
        ends: Vec::new(),
        ..bare.clone()
    };
    start.turns[0].walks = vec![bare, walk];
    let count = start.heroes.len();
    let mut l = waiting(&start);
    for t in 3..=10 {
        l.run(t, &[]).unwrap();
    }
    assert_eq!(l.heroes.len(), count + 1);
    assert_eq!(l.index, Some(count));
    assert_eq!(l.hero.map(|h| h.at), Some(at(1, 6)));
    assert_eq!(l.boats.sailed[count], Some(Boat { kind: 1, colour: 1 }));
    // Told already: the turn's start with the same nothing more, its other facts taken.
    let mut start = waiting_start();
    start.turns[0].told = Sighted {
        explored: vec![at(0, 6)],
        ..Sighted::default()
    };
    assert!(explored(&waiting(&start), at(0, 6)));
    // A host kept by the start.
    let hosted = start.host.get_or_insert_with(Hosted::default);
    assert!(hosted.learnt.is_empty());
}
