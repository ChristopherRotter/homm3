//! A server's battles in a row and a view whose connection is lost, through the view's session on
//! the loopback host (E24 M8 T8a, `docs/epics/E24-design-m8.md` §8.50 steps 1 and 2).

use std::path::PathBuf;
use std::time::Duration;

use h3_battle_client::battle::Remote as _;
use h3_battle_client::game_seat::GameSeat;
use h3_contracts::PlayerId;
use h3_map_view::clock::{Linked, Said};
use h3_protocol::wire::Outcome;
use h3_protocol::wire::game::Pos as WirePos;

use super::{CASTLE, MapFile, attacked, fought_online, online_view, played_now, waited_on};
use crate::hot_seat::tests::{SIEGE, hero};
use crate::play::link::AWAY;
use crate::play::{Kept, Viewed};
use crate::remote::tests::faults::{Cut, bounded_alone};
use crate::remote::tests::{rules as host_rules, uploaded_alone};
use crate::window::{Ended, Session as _};

const RED: PlayerId = PlayerId::new(0);

/// Red's two heroes, fifty Pikemen each, a few steps from Blue's five Angels, the computer's: it
/// beats one and attacks the other in the same turn; each player's town far off.
const TWICE: &str = "size = 36\nterrain = \"grass\"\n\
     heroes = [{ at = [5, 5], class = 2, map_army = [[0, 50]] }, \
     { at = [8, 5], owner = 1, map_army = [[12, 5]] }, \
     { at = [5, 8], class = 2, map_army = [[0, 50]] }]\n\
     towns = [{ at = [25, 30], faction = 0, owner = 0, buildings = \"fort\" }, \
     { at = [31, 12], faction = 0, owner = 1, buildings = \"fort\" }]\n\
     view = [0, 0, 0]\n";

/// The seat's record is the server's.
fn whole(online: &mut crate::remote::Online) {
    let mut lines = Vec::new();
    crate::connect::checked(online, &mut lines).unwrap();
    assert!(
        lines[0].starts_with("the seat's record: the server's, messages 1 to "),
        "{lines:?}"
    );
}

/// The battles `viewed`'s record defends begun so far: each one's start and its winner.
fn defended(viewed: &Viewed<'_, crate::remote::Remote>) -> Vec<(u32, Option<i32>)> {
    let played = played_now(viewed);
    let of = |d: &h3_map_view::engine::Defended| (d.started, d.winner);
    played.defended.iter().map(of).collect()
}

/// `viewed` waits on at `now` until its record's defended battles are `n`.
fn begun(viewed: &mut Viewed<'_, crate::remote::Remote>, now: u64, n: usize) {
    for _ in 0..1_000 {
        assert_ne!(viewed.waited(now).unwrap(), Ended::Again);
        if defended(viewed).len() >= n {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("{:?}", defended(viewed));
}

#[test]
fn a_second_attack_before_the_first_battle_s_return_is_fought_after_it() {
    // The review's R6-1: Blue's computer beats Red's first hero and attacks its second in the same
    // turn, while Red's window still shows the first battle's result. Each battle is handed over by
    // its own start, fought to its own end, and Red's turn comes after.
    let file = MapFile::with("fights-twice", TWICE, &[CASTLE]);
    let (mut online, _host) = uploaded_alone("fights-twice", &file.0);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    let first = attacked(&mut viewed, 1_000).started;
    let mut seat = viewed.battle(2_000, first).unwrap();
    fought_online(&mut viewed, &mut seat, 2_000);
    // The second told while the first's result shows.
    begun(&mut viewed, 2_500, 2);
    let second = defended(&viewed)[1].0;
    assert!(second > first);
    assert!(!viewed.returned(3_000).unwrap());
    let mut seat = viewed.battle(4_000, second).unwrap();
    assert!(!seat.over());
    fought_online(&mut viewed, &mut seat, 4_000);
    assert!(!viewed.returned(5_000).unwrap());
    let lost = [(first, Some(0)), (second, Some(0))];
    assert_eq!(defended(&viewed), lost);
    waited_on(&mut viewed, 6_000);
    assert_eq!(viewed.hot.fighting(), None);
    whole(&mut online);
}

#[test]
fn two_hidden_battles_in_one_turn_each_end() {
    // The same with Red's Quick Combat on: both over before the view reaches the first. Each pass
    // sees the battle it is at over, the second's too (it was the map's end before E24 M8 T8a).
    let file = MapFile::with("fights-hidden", TWICE, &[CASTLE]);
    let (mut online, _host) = uploaded_alone("fights-hidden", &file.0);
    assert_eq!(online.quick_combat(true), Ok((1, None)));
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    assert_eq!(viewed.end_turn(1_000).unwrap(), Ended::Waits);
    for _ in 0..1_000 {
        viewed.tick(1_500).unwrap();
        if viewed.hot.turn() == Some(RED) {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(viewed.hot.turn(), Some(RED));
    for _ in 0..2 {
        assert!(viewed.fight_over());
        viewed.returned(2_000).unwrap();
    }
    assert!(!viewed.fight_over() && viewed.hot.fighting().is_none());
    waited_on(&mut viewed, 3_000);
    whole(&mut online);
}

#[test]
fn a_siege_over_before_its_first_command_is_handed_over_and_the_turn_runs_on() {
    // The review's R1-2 over the wire: the walk that begins the siege ends it (the Castle's towers
    // on one Peasant). The view's walk comes back, the battle is held, over; its return gives the
    // turn on.
    let file = MapFile::with("fights-online-siege", SIEGE, &[CASTLE]);
    let (mut online, _host) = uploaded_alone("fights-online-siege", &file.0);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (ours, at) = hero(&online, RED);
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(viewed.walk(2_000, ours, vec![north]).unwrap(), None);
    let mut seat: GameSeat = viewed.shown_battle(2_000).unwrap();
    assert_eq!(viewed.serve(&mut seat).unwrap(), Vec::<String>::new());
    seat.poll(0).unwrap();
    assert!(seat.over());
    assert!(viewed.returned(3_000).unwrap());
    let text = viewed.hot.record(RED).unwrap();
    let battles = h3_view::game_record::parse(&text).unwrap().battles();
    let won = Outcome::Victory {
        side: h3_protocol::wire::Side::Defender,
    };
    assert_eq!(battles[0].at.ended.map(|(_, r)| r), Some(won));
    assert_eq!(viewed.end_turn(4_000).unwrap(), Ended::Waits);
    whole(&mut online);
}

#[test]
fn a_view_whose_connection_is_lost_lives_on_and_says_so() {
    // Red's connection is cut in its turn and the server deaf: the view runs on, says so once, each
    // command refused where it is given; back, it says so, the turn plays on.
    let file = MapFile::with("fights-lost", TWICE, &[CASTLE]);
    let (mut online, host) = uploaded_alone("fights-lost", &file.0);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (ours, at) = hero(&online, RED);
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert_eq!(viewed.dropped(900).unwrap(), Vec::<String>::new());
    assert!(viewed.tick(1_000).unwrap());
    host.faults(|f| f.deaf = true);
    host.cut(host.seats()[0]);
    for _ in 0..600 {
        assert!(viewed.tick(1_100).unwrap());
        if viewed.hot.down() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let lines = viewed.dropped(1_200).unwrap();
    assert!(
        matches!(&lines[..], [l] if l.starts_with("the connection was lost: ")),
        "{lines:?}"
    );
    assert_eq!(viewed.heard(), [Said::Link(Linked::Lost)]);
    let west = WirePos { x: at.x - 1, ..at };
    let refused = Some(AWAY.to_owned());
    assert_eq!(viewed.walk(1_300, ours, vec![west]).unwrap(), refused);
    let ended = viewed.end_turn(1_300).unwrap();
    assert_eq!(ended, Ended::Refused(AWAY.to_owned()));
    host.faults(|f| f.deaf = false);
    for _ in 0..600 {
        assert!(viewed.tick(2_000).unwrap());
        if !viewed.hot.down() {
            break;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    // In a battle the host takes the line into its log.
    assert_eq!(viewed.link_said(), [Linked::Back]);
    assert_eq!(viewed.heard(), []);
    let lines = viewed.dropped(2_100).unwrap();
    assert!(
        lines
            .last()
            .unwrap()
            .starts_with("re-joined after message "),
        "{lines:?}"
    );
    assert_eq!(viewed.walk(2_200, ours, vec![west]).unwrap(), None);
    whole(&mut online);
}

#[test]
fn a_command_lost_with_its_connection_is_refused_and_the_view_told_once_it_is_known() {
    // The connection goes under Red's walk and does not come back in time: the walk is refused in
    // the view. The server had it: the view, which laid nothing out for it, opens again.
    let file = MapFile::with("fights-left", TWICE, &[CASTLE]);
    let (mut online, host) = uploaded_alone("fights-left", &file.0);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (ours, at) = hero(&online, RED);
    online
        .host()
        .times(crate::remote::SILENCE, Duration::from_millis(50));
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    let red = host.seats()[0];
    host.faults(|f| (f.trap, f.deaf) = (Some((red, Cut::After)), true));
    let west = WirePos { x: at.x - 1, ..at };
    let refused = Some(AWAY.to_owned());
    assert_eq!(viewed.walk(1_300, ours, vec![west]).unwrap(), refused);
    viewed.dropped(1_400).unwrap();
    host.faults(|f| f.deaf = false);
    let why = (0..600).find_map(|_| {
        std::thread::sleep(Duration::from_millis(5));
        assert!(viewed.tick(2_000).unwrap());
        viewed.anew()
    });
    let taken = "the server took a command given up at the connection's loss";
    assert_eq!(why.as_deref(), Some(taken));
    viewed.leave(Vec::new());
    let left = viewed.left.take().unwrap();
    let moved = (left.view.adventure.heroes.iter()).any(|h| h.id == ours && h.pos == west);
    assert!(moved, "{:?}", left.view.adventure.heroes);
    whole(&mut online);
}

#[test]
fn a_setting_the_game_refuses_is_told_and_harms_nothing() {
    // The review's R6-7: the server refuses the machine's Quick Combat (over, paused; here a day's
    // bound of settings): a line of the report, play goes on, the setting sent again later.
    let (mut online, _host) = bounded_alone("fights-setting", 1);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    viewed.quick_combat(true).unwrap();
    viewed.quick_combat(false).unwrap();
    assert_eq!(
        viewed.dropped(1_100).unwrap(),
        ["Quick Combat not changed: TurnLimit"]
    );
    assert!(viewed.tick(1_200).unwrap());
    let on = |v: &Viewed<'_, crate::remote::Remote>| v.view().unwrap().quick_combat;
    assert!(on(&viewed));
}

#[test]
fn a_connection_cut_inside_a_battle_comes_back_and_the_battle_is_fought_on() {
    // The client that keeps its frames: Red's battle against monsters, its connection cut before
    // its first command. The missed frames and the fresh snapshot, which holds the battle, go to
    // the battle's seat; its turn told again is played, the battle won, one snapshot more in the
    // record, which is the server's.
    use crate::hot_seat::tests::walk;
    use crate::play::tests::{PEASANTS, peasants};
    use crate::remote::tests::uploaded_pair;
    let map = peasants("[[13, 20]]", 1_000);
    let file = MapFile::with("fights-cut", &map, &[PEASANTS]);
    let (mut online, _blue, host) = uploaded_pair("fights-cut", &file.0, None);
    let rules = host_rules();
    let map = PathBuf::from("game 1");
    let (ours, at) = hero(&online, RED);
    let north = WirePos { y: at.y - 1, ..at };
    assert_eq!(online.play(RED, walk(ours, vec![north])).unwrap(), None);
    let mut kept = Kept::default();
    let mut viewed = online_view(&mut online, (&map, &rules), (RED, 0), &mut kept);
    assert!(viewed.tick(1_000).unwrap());
    let mut seat = viewed.shown_battle(1_000).unwrap();
    host.cut(host.seats()[0]);
    fought_online(&mut viewed, &mut seat, 1_000);
    assert!(seat.over());
    assert_eq!(viewed.link_said(), [Linked::Lost, Linked::Back]);
    assert!(viewed.returned(2_000).unwrap());
    let lines = viewed.dropped(2_000).unwrap();
    assert!(
        lines[0].starts_with("the connection was lost: "),
        "{lines:?}"
    );
    whole(&mut online);
    let record = online.record(RED).unwrap();
    assert_eq!(record.matches("\"GameSnapshot\"").count(), 2);
}
