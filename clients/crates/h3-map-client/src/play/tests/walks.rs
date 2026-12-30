//! A walk of the viewer's streamed step by step in play (E24's last task, L7, `MCL-STUB-24` lifted;
//! `docs/epics/E24-design-last.md` §9.73): on this machine each step taken as it is asked, the turn's
//! clock standing meanwhile; over a server by its clock, looked for and stopped without a wait.

use std::path::PathBuf;
use std::time::Duration;

use h3_contracts::PlayerId;
use h3_protocol::wire::ServerMessage;
use h3_protocol::wire::game::{AdventureCommand, Answer, GameCommand, Pos as WirePos, SkillOffer};

use super::graft::{View, row, waited_for};
use super::{CASTLE, MapFile, PEASANTS, online_view, viewed};
use crate::host::Host;
use crate::hot_seat::tests::hero;
use crate::hot_seat::{HotSeat, UNLIMITED};
use crate::play::{Hosting, Kept, Strode, Viewed, begin};
use crate::remote::tests::{rules as host_rules, uploaded_pair};
use crate::window::Session as _;

/// Red's hero with a clear way east, Blue's out of its sight.
const TWO: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [5, 5], class = 2 }, { at = [30, 30], owner = 1 }]\n\
    view = [0, 0, 0]\n";

/// The tiles east of `at` up to the column `x`.
fn east(at: WirePos, x: u16) -> Vec<WirePos> {
    (at.x + 1..=x).map(|x| WirePos { x, ..at }).collect()
}

fn column<H: Host>(viewed: &Viewed<'_, H>) -> u16
where
    crate::hot_seat::Seats<H>: Hosting,
{
    hero(viewed.hot, viewed.player).1.x
}

#[test]
fn a_walk_on_this_machine_takes_each_step_as_it_is_asked() {
    let file = MapFile::new("walks-here", TWO);
    let rules = h3_battle_client::maps::rules().unwrap();
    let red = PlayerId::new(0);
    // Its turn a minute long, or unlimited.
    for duration in [0, UNLIMITED] {
        let game = begin(&file.0, None, (0, duration), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, at) = hero(&hot, red);
        let mut kept = Kept::default();
        let limit = (duration != UNLIMITED).then_some(60_000);
        let mut viewed = viewed(&mut hot, (&game, &rules), red, limit, &mut kept);
        assert!(viewed.tick(0).unwrap());
        let refused = viewed.walk_off(100, (ours, east(at, 10)), 150).unwrap();
        assert_eq!((refused, column(&viewed)), (None, 6));
        // Nothing of it comes by itself, whatever the clock.
        let read = viewed.last_told();
        assert_eq!(viewed.stride(read, None).unwrap(), Strode::Waits);
        assert!(viewed.tick(70_000).unwrap());
        assert_eq!((viewed.last_told(), column(&viewed)), (read, 6));
        // Asked: one step, whole.
        let Strode::On(told) = viewed.stride(read, Some(false)).unwrap() else {
            panic!("a step");
        };
        assert_eq!(column(&viewed), 7);
        assert!(matches!(told.last(), Some(ServerMessage::GameTurn { .. })));
        // Its stop: over where it stands.
        let read = viewed.last_told();
        assert_eq!(viewed.stride(read, Some(true)).unwrap(), Strode::Over);
        assert_eq!((column(&viewed), viewed.decision()), (7, None));
        // The turn whose time ran out in it ends after it, as the original's loop reads no clock.
        assert_eq!(viewed.tick(70_010).unwrap(), limit.is_none());
        if limit.is_some() {
            continue;
        }
        // On from there, to its end.
        let way = east(hero(viewed.hot, red).1, 9);
        assert_eq!(viewed.walk_off(70_100, (ours, way), 20).unwrap(), None);
        let read = viewed.last_told();
        assert_eq!(viewed.stride(read, Some(false)).unwrap(), Strode::Over);
        assert_eq!(column(&viewed), 9);
        // One step is the whole move: nothing to stop.
        let way = east(hero(viewed.hot, red).1, 10);
        assert_eq!(viewed.walk_off(70_200, (ours, way), 150).unwrap(), None);
        assert_eq!((column(&viewed), viewed.decision()), (10, None));
        // A step no walk waits for is refused.
        assert!(viewed.stride(read, Some(false)).is_err());
    }
}

/// `viewed`'s walk looked for until something is told past `read`.
fn looked(viewed: &mut Viewed<'_, crate::remote::Remote>, read: u32) -> Strode {
    for _ in 0..1_000 {
        let strode = viewed.stride(read, None).unwrap();
        if strode != Strode::Waits {
            return strode;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("nothing told");
}

#[test]
fn a_server_steps_a_walk_on_its_clock_and_its_stop_is_not_waited_for() {
    let file = MapFile::new("walks-there", TWO);
    let (mut online, _blue, host) = uploaded_pair("walks-there", &file.0, None);
    let red = PlayerId::new(0);
    let (ours, at) = hero(&online, red);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    host.elapse(1, 0);
    let refused = viewed.walk_off(0, (ours, east(at, 10)), 150).unwrap();
    assert_eq!((refused, column(&viewed)), (None, 6));
    // Not before its pace.
    let read = viewed.last_told();
    host.elapse(1, 149);
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(viewed.stride(read, None).unwrap(), Strode::Waits);
    host.elapse(1, 150);
    assert!(matches!(looked(&mut viewed, read), Strode::On(_)));
    assert_eq!(column(&viewed), 7);
    // A step taken before the stop reached the server is walked: told, then the stop's end.
    let read = viewed.last_told();
    host.elapse(1, 300);
    let first = viewed.stride(read, Some(true)).unwrap();
    let mut strode = first;
    let mut read = read;
    while strode != Strode::Over {
        if matches!(strode, Strode::On(_)) {
            read = viewed.last_told();
        }
        strode = looked(&mut viewed, read);
    }
    assert_eq!((column(&viewed), viewed.decision()), (8, None));
    host.elapse(1, 10_000);
    std::thread::sleep(Duration::from_millis(30));
    // A stop come late is refused, nothing changed: the seat plays on.
    let read = viewed.last_told();
    viewed.stride(read, Some(true)).unwrap();
    let way = east(hero(viewed.hot, red).1, 9);
    assert_eq!(viewed.walk_off(20_000, (ours, way), 150).unwrap(), None);
    assert_eq!(column(&viewed), 9);
    let refused = viewed.hot.play(red, GameCommand::EndTurn {}).unwrap();
    assert_eq!(refused, None);
}

#[test]
fn a_server_s_turn_that_runs_out_in_a_walk_ends_once_he_arrived() {
    let file = MapFile::new("walks-late", TWO);
    let (mut online, _blue, host) = uploaded_pair("walks-late", &file.0, Some(60_000));
    let red = PlayerId::new(0);
    let (ours, at) = hero(&online, red);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    host.elapse(1, 0);
    host.elapse(1, 59_800);
    let refused = viewed.walk_off(59_800, (ours, east(at, 10)), 150).unwrap();
    assert_eq!(refused, None);
    let read = viewed.last_told();
    host.elapse(1, 59_950);
    assert!(matches!(looked(&mut viewed, read), Strode::On(_)));
    // The rest of his way at once, then the turn's end (R-l7-4).
    let read = viewed.last_told();
    host.elapse(1, 60_100);
    assert_eq!(looked(&mut viewed, read), Strode::Over);
    assert_eq!((column(&viewed), viewed.decision()), (10, None));
    // Its turn is over: the view's.
    assert!(!viewed.tick(60_110).unwrap());
}

#[test]
fn another_player_s_walk_shows_step_by_step_as_a_server_takes_it() {
    // Red waits; Blue's hero comes into its sight in the middle of a walk the server steps, is stopped
    // and walks on: each step grafted on as it is told, the hero standing where it was told last. On
    // the installation; skipped without it.
    let text = "size = 36\nterrain = \"grass\"\n\
        heroes = [{ at = [5, 5], class = 2 }, { at = [12, 5], owner = 1 }]\n\
        towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
        { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n\
        view = [0, 0, 0]\n";
    crate::script::tests::with_assets(|assets| {
        let file = MapFile::with("walks-seen", text, &[CASTLE]);
        let (mut online, blue, host) = uploaded_pair("walks-seen", &file.0, None);
        let (red_p, blue_p) = (PlayerId::new(0), PlayerId::new(1));
        let mut blue = blue.seated();
        let rules = host_rules();
        let map = PathBuf::from("game 1");
        let mut kept = Kept::default();
        let mut viewed = online_view(&mut online, (&map, &rules), (red_p, 0), &mut kept);
        host.elapse(1, 0);
        assert!(viewed.tick(0).unwrap());
        let mut view = View::new(assets, &viewed);
        view.show(200);
        view.end_turn(&mut viewed);
        for _ in 0..1_000 {
            blue.listen().unwrap();
            if blue.turn() == Some(blue_p) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let theirs = hero(&blue, blue_p).0;
        let walks = |path| GameCommand::Adventure {
            command: AdventureCommand::Walk {
                hero: theirs,
                path,
                step_ms: Some(150),
            },
        };
        // The steps told so far, and where the hero stands once they showed.
        let mut shown = |viewed: &mut Viewed<'_, _>, steps: usize| {
            waited_for(viewed, |p| {
                p.others.last().is_some_and(|o| {
                    let told = o.walks.iter().flat_map(|w| &w.steps);
                    told.filter(|s| s.to.is_some()).count() >= steps
                })
            });
            view.graft(viewed).unwrap();
            view.show(view.t + 2_000);
            let drawn = view.replay.at(view.t).unwrap().drawn;
            assert_eq!(drawn.offset, [0, 0]);
            drawn.heroes.iter().map(|h| h.at.x).collect::<Vec<_>>()
        };
        // (Its picture reaches a tile west of it: seen from (11, 5) on.)
        assert_eq!(blue.play(blue_p, walks(row(12, 7, 5))).unwrap(), None);
        assert_eq!(shown(&mut viewed, 1), [5, 11]);
        for (now, steps, x) in [(150, 2, 10), (300, 3, 9)] {
            host.elapse(1, now);
            assert_eq!(shown(&mut viewed, steps), [5, x]);
        }
        let stop = GameCommand::Answer {
            answer: Answer::Stop {},
        };
        assert_eq!(blue.play(blue_p, stop).unwrap(), None);
        host.elapse(1, 5_000);
        assert_eq!(blue.play(blue_p, walks(row(9, 7, 5))).unwrap(), None);
        assert_eq!(shown(&mut viewed, 4), [5, 8]);
        host.elapse(1, 5_150);
        assert_eq!(shown(&mut viewed, 5), [5, 7]);
    });
}

/// The tiles to and fro between `at` and the next one east, one step more than the day's points pay on
/// grass (a hundred a step).
fn past_the_day<H: Host>(viewed: &Viewed<'_, H>, hero: u16, at: WirePos) -> Vec<WirePos>
where
    crate::hot_seat::Seats<H>: Hosting,
{
    let steps = points(viewed, hero) / 100;
    let ends = [WirePos { x: at.x + 1, ..at }, at];
    (0..=steps).map(|n| ends[(n % 2) as usize]).collect()
}

fn points<H: Host>(viewed: &Viewed<'_, H>, hero: u16) -> u32
where
    crate::hot_seat::Seats<H>: Hosting,
{
    let seat = viewed.hot.seat(viewed.player).unwrap();
    let heroes = &seat.view.as_ref().unwrap().adventure.heroes;
    let own = heroes.iter().find(|h| h.id == hero).unwrap().own.as_ref();
    own.unwrap().movement
}

#[test]
fn a_walk_past_the_day_s_points_tries_its_last_step_by_a_step_of_its_own() {
    // MCL-Q189 (a), and L7's: the input read before it, so a stop there keeps the points left.
    let file = MapFile::new("walks-unpaid", TWO);
    let rules = h3_battle_client::maps::rules().unwrap();
    let red = PlayerId::new(0);
    let game = begin(&file.0, None, (0, UNLIMITED), &rules).unwrap();
    for stop in [false, true] {
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        let (ours, at) = hero(&hot, red);
        let mut kept = Kept::default();
        let mut viewed = viewed(&mut hot, (&game, &rules), red, None, &mut kept);
        let way = past_the_day(&viewed, ours, at);
        let (steps, first) = (way.len() - 1, points(&viewed, ours));
        assert_eq!(viewed.walk_off(0, (ours, way), 150).unwrap(), None);
        for _ in 1..steps {
            let read = viewed.last_told();
            assert!(matches!(
                viewed.stride(read, Some(false)).unwrap(),
                Strode::On(_)
            ));
        }
        let left = points(&viewed, ours);
        let stands = hero(viewed.hot, red).1;
        assert!(left < 100 && first >= 100);
        let read = viewed.last_told();
        assert_eq!(viewed.stride(read, Some(stop)).unwrap(), Strode::Over);
        assert_eq!(points(&viewed, ours), if stop { left } else { 0 });
        assert_eq!(hero(viewed.hot, red).1, stands);
        assert_eq!(viewed.decision(), None);
    }
}

#[test]
fn a_server_tries_the_step_the_points_do_not_pay_on_its_clock() {
    let file = MapFile::new("walks-unpaid-there", TWO);
    let (mut online, _blue, host) = uploaded_pair("walks-unpaid-there", &file.0, None);
    let red = PlayerId::new(0);
    let (ours, at) = hero(&online, red);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (red, 0), &mut kept);
    host.elapse(1, 0);
    let way = past_the_day(&viewed, ours, at);
    let steps = u64::try_from(way.len() - 1).unwrap();
    assert_eq!(viewed.walk_off(0, (ours, way), 150).unwrap(), None);
    // Its last paid step told, the walk still open.
    let mut read = viewed.last_told();
    for n in 1..steps {
        host.elapse(1, 150 * n);
        assert!(matches!(looked(&mut viewed, read), Strode::On(_)), "{n}");
        read = viewed.last_told();
    }
    assert!(viewed.decision().is_some());
    host.elapse(1, 150 * steps);
    assert_eq!(looked(&mut viewed, read), Strode::Over);
    assert_eq!((points(&viewed, ours), viewed.decision()), (0, None));
}

/// Red's hero four tiles before three peasants that attack him.
const GUARDED: &str = "size = 36\nterrain = \"grass\"\n\
    heroes = [{ at = [5, 5], class = 2, map_army = [[13, 20]] }, \
    { at = [30, 30], owner = 1 }]\n\
    objects = [{ def = \"AVWpeas.def\", at = [9, 5], \
    monster = { count = 3, disposition = 4, never_flees = true } }]\n\
    view = [0, 0, 0]\n";

/// Its walk to its last tile, in the monster's zone, which attacks: each step taken at once.
fn attacked(viewed: &mut Viewed<'_, crate::host::Local<'_>>) {
    let (ours, at) = hero(viewed.hot, viewed.player);
    let refused = viewed.walk_off(100, (ours, east(at, 8)), 150).unwrap();
    assert_eq!(refused, None);
    let mut read = viewed.last_told();
    while matches!(viewed.stride(read, Some(false)).unwrap(), Strode::On(_)) {
        read = viewed.last_told();
    }
}

/// The hidden battle fought to its end, its question answered with its Cancel, the clock read at `now`.
fn fought_hidden(viewed: &mut Viewed<'_, crate::host::Local<'_>>, now: u64) {
    assert!(viewed.hot.unseen(viewed.player));
    for _ in 0..100 {
        if viewed.hidden_question().is_some() {
            viewed.answer_hidden(false).unwrap();
        }
        if viewed.fight_over() {
            break;
        }
        assert!(viewed.tick(now).unwrap());
    }
    assert!(viewed.fight_over());
}

#[test]
fn a_walk_s_last_step_into_a_hidden_battle_has_it_fought() {
    // The soak's find (2026-12-30): under Quick Combat the battle a streamed walk's step began was
    // never fought, the host taking itself for idle since the walk's first command: the map waited for
    // ever.
    let file = MapFile::with("walks-hidden", GUARDED, &[PEASANTS]);
    let rules = h3_battle_client::maps::rules().unwrap();
    let red = PlayerId::new(0);
    let game = begin(&file.0, None, (0, UNLIMITED), &rules).unwrap();
    let mut hot = HotSeat::start(&game, &rules).unwrap();
    hot.quick_combat(true).unwrap();
    let mut kept = Kept::default();
    let mut viewed = viewed(&mut hot, (&game, &rules), red, None, &mut kept);
    attacked(&mut viewed);
    fought_hidden(&mut viewed, 100);
    viewed.returned(200).unwrap();
    assert_eq!(viewed.decision(), None);
}

#[test]
fn a_turn_s_time_out_in_a_walk_ends_after_the_battle_the_walk_began() {
    // R-join-2: the walk's whole time fell due between the battle's start and its hand-over, so that
    // the session ended the turn there: it played the human's side of a shown battle (Defend at each
    // turn) before its first frame, and a hidden one's result never showed.
    let file = MapFile::with("walks-timed", GUARDED, &[PEASANTS]);
    let rules = h3_battle_client::maps::rules().unwrap();
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    for quick in [false, true] {
        // A minute's turn.
        let game = begin(&file.0, None, (0, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        hot.quick_combat(quick).unwrap();
        let mut kept = Kept::default();
        let limit = Some(60_000);
        let mut viewed = viewed(&mut hot, (&game, &rules), red, limit, &mut kept);
        assert!(viewed.tick(0).unwrap());
        attacked(&mut viewed);
        // The walk took over the minute: the turn runs on, the battle its player's.
        assert!(viewed.tick(70_000).unwrap());
        assert_eq!(viewed.hot.turn(), Some(red));
        if !quick {
            assert!(viewed.hot.fights_on(red));
            let began = viewed.hot.began(red).unwrap();
            let seat = viewed.battle(70_010, began);
            assert!(seat.is_some_and(|seat| seat.opened()));
            continue;
        }
        let began = viewed.hot.began(red).unwrap();
        assert!(viewed.hidden_battle(70_010, began));
        fought_hidden(&mut viewed, 70_020);
        // Back from it, still in turn; the next reading ends the turn.
        assert!(viewed.returned(80_000).unwrap());
        assert!(!viewed.tick(80_010).unwrap());
        assert_eq!(viewed.hot.turn(), Some(blue));
    }
}

#[test]
fn a_walk_into_a_battle_that_raises_a_level_is_counted_once_that_is_answered() {
    // R-last-2: the reading at the level-up's answer came with it still open, when no turn's timer runs,
    // and dropped the walk's whole time: the turn went on with what it had before the walk.
    let raised = GUARDED.replacen("class = 2,", "class = 2, experience = 999,", 1);
    let file = MapFile::with("walks-raised", &raised, &[PEASANTS]);
    let rules = h3_battle_client::maps::rules().unwrap();
    let (red, blue) = (PlayerId::new(0), PlayerId::new(1));
    // The walk took over the minute, or half of it: the level-up's own time is no turn's.
    for (walked, over) in [(70_000, true), (30_000, false)] {
        let game = begin(&file.0, None, (0, 0), &rules).unwrap();
        let mut hot = HotSeat::start(&game, &rules).unwrap();
        hot.quick_combat(true).unwrap();
        let mut kept = Kept::default();
        let mut viewed = viewed(&mut hot, (&game, &rules), red, Some(60_000), &mut kept);
        assert!(viewed.tick(0).unwrap());
        attacked(&mut viewed);
        assert!(viewed.tick(walked).unwrap());
        let began = viewed.hot.began(red).unwrap();
        assert!(viewed.hidden_battle(walked, began));
        fought_hidden(&mut viewed, walked);
        assert!(viewed.returned(walked + 10_000).unwrap());
        assert_eq!(viewed.hot.held(), Some(red));
        assert!(viewed.tick(walked + 100_000).unwrap());
        let offer = SkillOffer::First;
        let answer = Answer::LevelUp { offer };
        let refused = viewed.answer(walked + 100_000, answer).unwrap();
        assert_eq!((refused, viewed.hot.held()), (None, None));
        assert_eq!(viewed.tick(walked + 100_010).unwrap(), !over);
        assert_eq!(viewed.hot.turn(), Some(if over { blue } else { red }));
        // What was left runs from the answer on.
        assert_eq!(viewed.tick(walked + 129_000).unwrap(), !over);
        assert!(!viewed.tick(walked + 131_000).unwrap());
    }
}
