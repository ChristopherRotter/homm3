//! A hero's way past today's reach in play (E24 M8, MCL-Q88 (a), design-m8 §8.62): the engine's
//! `GameQuery::Route` asked of a hot seat's session, which answers at once, and of a server's
//! without waiting; the day's part walked, the rest there the next day; the destinations kept from
//! view to view, each human's own.

use std::path::Path;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_map::model::Pos;
use h3_map_view::art::told::ToldArt;
use h3_map_view::engine;
use h3_map_view::reach::{Stand, WalkAsked, Way};
use h3_map_view::timeline::Halt;
use h3_protocol::wire::game::{GameCommand, Pos as WirePos, Route};

use super::{MapFile, TWO, online_view, red_view};
use crate::host::Host as _;
use crate::hot_seat::HotSeat;
use crate::hot_seat::tests::hero;
use crate::play::{Goal, Kept, begin, view_ready};
use crate::remote::SILENCE;
use crate::remote::tests::{rules as host_rules, timed_pair};
use crate::window::Session;

/// What `ask` answers of `s`, asked again until it does; how often it did not.
fn told<T>(
    s: &mut dyn Session,
    mut ask: impl FnMut(&mut dyn Session) -> Result<Option<T>, String>,
) -> (T, usize) {
    for asked in 0..500 {
        if let Some(answer) = ask(s).unwrap() {
            return (answer, asked);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("no answer");
}

/// `s`'s hero `hero` walked away from `from`, each time as far as it sees, until the way back takes
/// a day more; that way.
fn a_day_away(s: &mut dyn Session, hero: u16, from: WirePos) -> Route {
    for ms in 1..=8 {
        let moves = told(s, |s| s.moves(hero)).0.unwrap();
        let far = |p: WirePos| p.x.abs_diff(from.x).max(p.y.abs_diff(from.y));
        let (to, _) = (moves.tiles().into_iter())
            .max_by_key(|&(p, left)| (far(p), left))
            .unwrap();
        assert_eq!(s.walk(ms, hero, moves.path(to).unwrap()), Ok(None));
        assert!(s.tick(ms).unwrap());
        let way = told(s, |s| s.route(hero, from)).0;
        if let Some(way) = way.filter(|w| w.days.last().is_some_and(|&d| d > 0)) {
            return way;
        }
    }
    panic!("{from:?} never a day away");
}

/// The steps of `way` a day `day` pays.
fn part(way: &Route, day: u32) -> Vec<WirePos> {
    let tiles = way.tiles().unwrap();
    let days = way.days.iter();
    (tiles.into_iter().zip(days))
        .filter_map(|(tile, &d)| (d == day).then_some(tile))
        .collect()
}

/// Today's part of `way` walked by `s`'s hero `hero` with the step after it (MCL-Q189 (a)): the
/// hero at the part's end without points, its walk read so; two steps after it refused.
fn tried(s: &mut dyn Session, hero: u16, way: &Route) {
    let mut path = part(way, 0);
    let (steps, last) = (path.len(), *path.last().unwrap());
    let rest = part(way, 1);
    let far = [&path[..], &rest[..2]].concat();
    let refused = s.walk(9, hero, far).unwrap().unwrap();
    assert!(refused.contains("TooFewPoints"), "{refused}");
    path.push(rest[0]);
    // A flyer's and a water walker's walk is cut to the steps its points pay.
    if engine::cut(&s.view().unwrap(), hero, s.rules()) {
        let refused = s.walk(10, hero, path).unwrap().unwrap();
        assert!(refused.contains("TooFewPoints"), "{refused}");
        return;
    }
    assert_eq!(s.walk(10, hero, path.clone()), Ok(None));
    assert!(s.tick(10).unwrap());
    let view = s.view().unwrap();
    let on_map = view.adventure.heroes.iter().find(|h| h.id == hero).unwrap();
    let own = on_map.own.as_ref().unwrap();
    assert_eq!((on_map.pos, own.movement, own.can_move), (last, 0, false));
    let (record, live) = s.record().unwrap();
    let loaded = engine::live(record, s.rules(), live).unwrap();
    let told = ToldArt::of(&loaded.first().unwrap().adventure).unwrap();
    let played = engine::played(&loaded, engine::Art::Told(&told), s.rules(), &[]).unwrap();
    let walk = played.moves.last().unwrap();
    assert_eq!((walk.tiles.len(), walk.stops), (steps + 1, Some(steps)));
    let asked = WalkAsked {
        at: 10,
        stand: Stand {
            hero: 0,
            walks: 0,
            turns: 0,
            answers: 0,
            battles: 0,
        },
        tiles: walk.tiles.clone(),
        tried: true,
    };
    assert_eq!(asked.path(), path);
    let mut walk = walk.clone();
    assert_ne!(walk.halt == Some(Halt::Unpaid), asked.settle(&mut walk));
    assert_eq!(walk.halt, Some(Halt::Unpaid));
    assert_eq!(walk.points.last(), Some(&Some(0)));
}

#[test]
fn a_hot_seat_s_way_past_today_is_walked_a_day_at_a_time() {
    let rules = h3_battle_client::maps::rules().unwrap();
    let file = MapFile::new("ways", TWO);
    let game = begin(&file.0, None, (4, 3), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    let (ours, from) = hero(&hot, red);
    let mut kept = Kept::default();
    let mut viewed = red_view(&mut hot, (&game.map, &rules), &mut kept);
    let way = a_day_away(&mut viewed, ours, from);
    assert_eq!(*way.days.last().unwrap(), 1);
    // Green today, the rest red, a cross at its end.
    let shown = Way::of(&way, &[0; 64]).unwrap();
    let red_from = part(&way, 0).len();
    assert!(red_from > 0 && shown.days == 1);
    let arrows: Vec<bool> = shown.arrows.iter().map(|a| a.arrow > 25).collect();
    assert!(!arrows[red_from - 1] && arrows[red_from..].iter().all(|&red| red));
    // Not a way: a tile under the fog, and nothing for another's hero.
    let fog = WirePos {
        x: 35,
        y: 0,
        level: 0,
    };
    assert_eq!(viewed.route(ours, fog), Ok(Some(None)));
    assert_eq!(viewed.route(99, from), Ok(Some(None)));
    // Today's part with the step after it, which the points left do not pay, then the destination
    // kept over Blue's turn: the rest tomorrow.
    tried(&mut viewed, ours, &way);
    let id = |s: &dyn Session| {
        let view = s.view().unwrap();
        let info = view.heroes.iter().find(|h| h.id == ours).unwrap();
        u8::try_from(info.details.as_ref().unwrap().hero_type).unwrap()
    };
    let (hero_type, to) = (id(&viewed), Pos { x: 3, y: 3, z: 0 });
    viewed.keep_goals(&[(hero_type, to)]);
    viewed.keep_goals(&[(hero_type, to)]);
    assert_eq!(viewed.goals(), [(hero_type, to)]);
    let goal = Goal {
        colour: 0,
        hero: hero_type,
        to: [3, 3, 0],
    };
    assert_eq!(kept.goals, [goal]);
    // A hero the player has no more keeps none.
    kept.goals.push(Goal { hero: 250, ..goal });
    hot.end_turn().unwrap();
    assert_eq!(hot.turn(), Some(blue));
    hot.end_turn().unwrap();
    let mut viewed = red_view(&mut hot, (&game.map, &rules), &mut kept);
    assert_eq!(viewed.goals(), [(hero_type, to)]);
    let rest = viewed.route(ours, from).unwrap().unwrap().unwrap();
    assert_eq!(rest.tiles().unwrap(), part(&way, 1));
    assert!(rest.days.iter().all(|&d| d == 0));
}

#[test]
fn a_server_s_way_is_not_waited_for() {
    let (mut online, blue) = timed_pair("ways", None);
    let rules = host_rules();
    let red = PlayerId::new(0);
    let (ours, from) = hero(&online, red);
    let mut kept = Kept::default();
    let map = Path::new("game 1");
    let mut viewed = online_view(&mut online, (map, &rules), (red, 0), &mut kept);
    let way = a_day_away(&mut viewed, ours, from);
    assert_eq!(viewed.route(ours, from), Ok(None));
    let (again, _) = told(&mut viewed, |s| s.route(ours, from));
    assert_eq!(again.unwrap(), way);
    // Red's hero walks on water, Blue's does not.
    assert!(engine::cut(&viewed.view().unwrap(), ours, &rules));
    tried(&mut viewed, ours, &way);
    assert_eq!(online.play(red, GameCommand::EndTurn {}), Ok(None));
    let (mut blue, theirs) = (blue.seated(), PlayerId::new(1));
    while !(view_ready(&mut blue).unwrap() && blue.turn() == Some(theirs)) {
        blue.host().wait(SILENCE).unwrap();
    }
    let (other, from) = hero(&blue, theirs);
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut blue, (map, &rules), (theirs, 1), &mut kept);
    assert!(!engine::cut(&viewed.view().unwrap(), other, &rules));
    let way = a_day_away(&mut viewed, other, from);
    tried(&mut viewed, other, &way);
}
