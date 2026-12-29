//! A guard's visit and the visit that goes on after it (E24 L4, `docs/epics/E24-design-last.md`
//! §9.41; GAM-DEC-007, protocol v172's `VisitResumed`), as play reads its record.

use h3_map::model::Pos;
use h3_map_view::engine::{OPENED, REVISIT, Visit, follow, follows, rank};
use h3_protocol::wire::game::{
    AdventureCommand, AdventureEvent, Answer, Consent, Decision, GameCommand, GameEvent, LevelUp,
    Pos as WirePos, PrimarySkill, SkillOffer, VisitRest,
};
use h3_protocol::wire::{Outcome, ServerMessage, Side};

use super::changes::{MAP, first, read};
use super::{accepted, events, game_on, map_file};

const fn pos(x: u16, y: u16) -> WirePos {
    WirePos { x, y, level: 0 }
}

/// The tile walked onto: an entrance beside a monster.
const ENTRANCE: WirePos = pos(11, 10);

fn walk(hero: u16) -> ServerMessage {
    let command = AdventureCommand::MoveHero {
        hero,
        path: vec![ENTRANCE],
    };
    accepted(GameCommand::Adventure { command })
}

fn adventure(event: AdventureEvent) -> GameEvent {
    GameEvent::Adventure { event }
}

const fn resumed(hero: u16, rest: VisitRest) -> GameEvent {
    GameEvent::VisitResumed {
        player: 0,
        hero,
        rest,
    }
}

fn started(hero: u16, tile: WirePos) -> GameEvent {
    GameEvent::BattleStarted {
        heroes: [Some(hero), None],
        tile,
        hidden: false,
    }
}

fn won(hero: u16) -> GameEvent {
    GameEvent::BattleEnded {
        heroes: [Some(hero), None],
        result: Outcome::Victory {
            side: Side::Attacker,
        },
    }
}

fn removed(object_type: u16, anchor: WirePos) -> GameEvent {
    adventure(AdventureEvent::ObjectRemoved {
        object_type,
        anchor,
    })
}

fn flagged() -> GameEvent {
    adventure(AdventureEvent::ObjectFlagged {
        object_type: 30,
        anchor: ENTRANCE,
        owner: 0,
    })
}

fn jump(hero: u16) -> GameEvent {
    adventure(AdventureEvent::HeroTeleported {
        hero,
        from: Some(ENTRANCE),
        to: Some(pos(20, 4)),
    })
}

/// Each visit's walk key, its battle's start and whether it ended.
fn told(visits: &[Visit]) -> Vec<(usize, Option<bool>)> {
    let ended = |v: &Visit| v.battle.as_ref().map(|b| !b.ended.is_empty());
    visits.iter().map(|v| (v.walk, ended(v))).collect()
}

/// Red's hero of the map, walking to the entrance, the record's `messages` after it.
fn red_walks(
    messages: impl FnOnce(u16) -> Vec<ServerMessage>,
) -> (h3_map_view::engine::Played, u16) {
    let g = game_on(map_file(MAP));
    let view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let mut all = vec![walk(red.id)];
    all.extend(messages(red.id));
    (read(&g, &view, all).0, red.id)
}

#[test]
fn a_followed_visit_s_key_is_no_walk_s() {
    // A walk's, a revisit's and an opened screen's, each past every walk's place, and a second one
    // that goes on after the first.
    for walk in [0, 7, REVISIT, REVISIT + 3] {
        assert!(!follows(walk));
        assert!(follows(follow(walk)));
        assert!(follows(follow(follow(walk))));
        assert_ne!(follow(walk), follow(walk + 1));
        assert_eq!(rank(walk), (walk, 0));
        assert_eq!(rank(follow(follow(walk))), (walk, 2));
    }
    assert_eq!(
        (rank(OPENED), rank(follow(OPENED))),
        ((OPENED, 0), (OPENED, 1))
    );
    assert!(!follows(OPENED));
    assert_eq!(follow(OPENED), OPENED - 1);
    assert!(follows(OPENED - 1) && follows(OPENED - 3));
}

#[test]
fn a_mine_beside_a_monster_is_visited_after_its_battle() {
    // R-l1-5 (a): the monster's battle and its removal the walk's visit, the mine's flag the visit
    // that goes on, on the hero's tile.
    let zone = pos(10, 9);
    let (played, hero) = red_walks(|hero| {
        vec![
            events(vec![started(hero, zone)]),
            events(vec![
                won(hero),
                removed(54, zone),
                resumed(hero, VisitRest::Object),
                flagged(),
            ]),
        ]
    });
    assert_eq!(told(&played.visits), [(0, Some(true)), (follow(0), None)]);
    let [guard, mine] = &played.visits[..] else {
        panic!("two visits: {:?}", played.visits);
    };
    assert_eq!((guard.flag, mine.flag), (None, Some(0)));
    assert_eq!(mine.hero, hero);
    assert_eq!(
        guard.battle.as_ref().unwrap().tile,
        Some(Pos { x: 10, y: 9, z: 0 })
    );
    assert_eq!(
        guard.battle.as_ref().unwrap().ended,
        [won(hero), removed(54, zone)]
    );
}

#[test]
fn a_teleporter_s_jump_comes_after_a_guard_that_joins_or_is_let_go() {
    // R-l1-2: a monster on a teleporter's entrance offers to join, or flees and is let go: no battle;
    // the jump is the visit's that goes on, and the walk's hero ends on the exit.
    let zone = pos(12, 9);
    let answer = |consent| {
        accepted(GameCommand::Answer {
            answer: Answer::Offer { consent },
        })
    };
    let opened = |hero| GameEvent::OfferOpened {
        player: 0,
        hero,
        object_type: 54,
        anchor: zone,
    };
    for consent in [Consent::Accept, Consent::Decline] {
        let (played, _) = red_walks(|hero| {
            vec![
                events(vec![opened(hero)]),
                answer(consent),
                events(vec![
                    removed(54, zone),
                    resumed(hero, VisitRest::Object),
                    jump(hero),
                ]),
            ]
        });
        assert_eq!(told(&played.visits), [(0, None), (follow(0), None)]);
        let exit = Pos { x: 20, y: 4, z: 0 };
        let leaps: Vec<_> = played.leaps.iter().map(|(w, l)| (*w, l.to)).collect();
        assert_eq!(leaps, [(follow(0), exit)]);
        assert_eq!(played.ends, [Some(exit)]);
        // The guard's visit keeps its answer alone; the jump is no event of it.
        assert_eq!(played.visits[0].answers.len(), 1);
        assert!(played.visits[1].answers.is_empty());
    }
}

#[test]
fn a_visit_by_space_that_goes_on_is_no_revisit_of_its_own() {
    // The next visit by Space keeps its own count: the record player finds it by that key.
    let space = |hero| {
        let command = AdventureCommand::Revisit { hero };
        accepted(GameCommand::Adventure { command })
    };
    let (played, _) = red_walks(|hero| {
        let met = GameEvent::OfferOpened {
            player: 0,
            hero,
            object_type: 54,
            anchor: ENTRANCE,
        };
        vec![
            events(Vec::new()),
            space(hero),
            events(vec![met, resumed(hero, VisitRest::Object), jump(hero)]),
            space(hero),
            events(Vec::new()),
        ]
    });
    let keys: Vec<_> = played.visits.iter().map(|v| v.walk).collect();
    assert_eq!(keys, [0, REVISIT, follow(REVISIT), REVISIT + 1]);
    assert_eq!(played.leaps[0].0, follow(REVISIT));
    assert_eq!((played.sent.len(), &played.ends[..]), (1, &[None][..]));
}

#[test]
fn a_level_open_as_the_record_starts_was_a_guard_s_and_its_visit_goes_on() {
    // R-l4-6: a server's seat taken again between a guard's battle on a teleporter's entrance and the
    // jump: the level-up is the opened visit's, the jump the visit's that goes on.
    let g = game_on(map_file(MAP));
    let mut view = first(&g);
    let red = (view.adventure.heroes.iter().find(|h| h.owner == 0)).unwrap();
    let hero = red.id;
    view.decision = Some(Decision::LevelUp {
        level_up: LevelUp {
            hero,
            level: 2,
            primary: PrimarySkill::Attack,
            offers: [1, 2],
            levels: [0, 0],
        },
    });
    let answer = GameCommand::Answer {
        answer: Answer::LevelUp {
            offer: SkillOffer::First,
        },
    };
    let after = vec![resumed(hero, VisitRest::Object), jump(hero)];
    let (played, _) = read(&g, &view, vec![accepted(answer), events(after)]);
    let keys: Vec<_> = played.visits.iter().map(|v| v.walk).collect();
    assert_eq!(keys, [OPENED, follow(OPENED)]);
    let leaps: Vec<_> = played.leaps.iter().map(|(w, _)| *w).collect();
    assert_eq!(leaps, [follow(OPENED)]);
}

#[test]
fn a_guard_s_battle_and_an_exit_s_in_one_visit_are_two() {
    // R-l1-9: a monster on a teleporter's entrance fought, then the hero on its exit: two battles in
    // one walk, each its own visit's; the jump after the second (`VisitRest::Jump`: no visit).
    let (zone, exit) = (pos(12, 9), pos(20, 4));
    let (played, hero) = red_walks(|hero| {
        vec![
            events(vec![started(hero, zone)]),
            events(vec![
                won(hero),
                removed(54, zone),
                resumed(hero, VisitRest::Object),
                started(hero, exit),
            ]),
            events(vec![won(hero), resumed(hero, VisitRest::Jump), jump(hero)]),
        ]
    });
    assert_eq!(
        told(&played.visits),
        [(0, Some(true)), (follow(0), Some(true))]
    );
    let tiles: Vec<_> = (played.visits.iter())
        .map(|v| v.battle.as_ref().unwrap().tile)
        .collect();
    assert_eq!(
        tiles,
        [
            Some(Pos { x: 12, y: 9, z: 0 }),
            Some(Pos { x: 20, y: 4, z: 0 })
        ]
    );
    let second = played.visits[1].battle.as_ref().unwrap();
    assert_eq!(second.ended.first(), Some(&won(hero)));
    assert_eq!(played.leaps.len(), 1);
}

#[test]
fn a_visit_goes_on_after_a_guard_alone() {
    // An altar's return (its hero's level-ups over: no guard met) stays the same visit; another
    // hero's, or one off the map, begins none; an event on the tile after its guard's does.
    let (played, _) = red_walks(|hero| {
        vec![
            events(vec![flagged()]),
            events(vec![resumed(hero, VisitRest::Object), flagged()]),
        ]
    });
    assert_eq!(told(&played.visits), [(0, None)]);
    let zone = pos(10, 9);
    for (other, visits) in [(0, 2), (1, 1)] {
        let (played, _) = red_walks(|hero| {
            vec![
                events(vec![started(hero, zone)]),
                events(vec![won(hero)]),
                events(vec![resumed(hero + other, VisitRest::Event), flagged()]),
            ]
        });
        assert_eq!(played.visits.len(), visits);
    }
    // A declined offer (a guard refused): the visit goes on too.
    let (played, _) = red_walks(|hero| {
        vec![events(vec![
            GameEvent::OfferRefused {
                player: 0,
                hero,
                object_type: 54,
                anchor: zone,
            },
            resumed(hero, VisitRest::Object),
            flagged(),
        ])]
    });
    assert_eq!(told(&played.visits), [(0, None), (follow(0), None)]);
}
